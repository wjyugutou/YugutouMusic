mod auth;
mod library;
mod lyrics;
mod playback;
mod ui_state;
mod updater;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_core::runtime::{
    UpdatePrompt, UpdatePromptOptions, prompt_for_update, set_update_presenter,
};
use nsh_core::storage::Storage;
use yugutou_music_core::{
    ApmError, AudioCache, BiliClient, BiliSession, CacheStats, FavFolder, FolderSource, Lyrics,
    LyricsCache, LyricsService, PlayMode, PlayQueue, Track,
};

use crate::config::AppConfig;
use crate::format::play_mode_label;
use crate::layout::DeviceLayout;

pub use self::auth::QrLoginPhase;
pub use self::playback::PlaybackPhase;
pub use self::ui_state::UiState;
pub use self::updater::{
    UpdateAvailableInfo, UpdateDownloadProgress, UpdateReadyInfo, UpdaterPhase,
};

const STORAGE_KEY: &str = "yugutou_music_state_v1";
pub const GITHUB_REPO: &str = "wjyugutou/YugutouMusic";
pub const RELEASES_URL: &str = "https://github.com/wjyugutou/YugutouMusic/releases";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobileTab {
    Favorites,
    Tracks,
    NowPlaying,
    Account,
}

impl MobileTab {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Favorites => "收藏夹",
            Self::Tracks => "歌曲",
            Self::NowPlaying => "正在播放",
            Self::Account => "账号",
        }
    }
}

/// Loading lifecycle state for the currently playing track's lyrics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LyricsState {
    Idle,
    Loading,
    Ready,
    NotFound,
    Error(String),
}

pub(super) fn format_apm_error(action: &str, err: &ApmError) -> String {
    if err.is_auth_expired() {
        format!("{action}：B站登录态已过期，请重新扫码登录")
    } else if err.is_rate_limited() {
        format!("{action}：触发 B站请求限流，请稍后再试")
    } else if err.is_wbi_rejected() {
        format!("{action}：B站风控签名校验失败，请稍后重试或重新登录")
    } else {
        format!("{action}：{err}")
    }
}

/// Central reactive store connecting `yugutou-music-core` (Bilibili API, WBI, audio cache, queue)
/// to NSH reactive signals, `AudioPlayer`, `MediaSession`, and persistent `Storage`.
#[derive(Clone)]
pub struct AppStore {
    pub ui: UiState,

    pub session: Signal<Option<BiliSession>>,
    pub folders: Signal<Vec<FavFolder>>,
    pub selected_folder_id: Signal<Option<u64>>,
    pub tracks: Signal<Vec<Track>>,
    pub has_tracks: Signal<bool>,
    pub current_track: Signal<Option<Rc<Track>>>,
    pub current_track_id: Signal<Option<String>>,
    pub qr_phase: Signal<QrLoginPhase>,

    pub play_mode: Signal<PlayMode>,
    pub layout_mode: Signal<DeviceLayout>,
    pub pre_mute_volume: Signal<f32>,

    pub playback_phase: Signal<PlaybackPhase>,
    pub is_playing: Signal<bool>,
    pub is_buffering: Signal<bool>,
    pub position_secs: Signal<u64>,
    pub position_ms: Signal<u64>,
    pub duration_secs: Signal<u64>,
    pub lyrics: Signal<Option<Rc<Lyrics>>>,
    pub active_lyric_index: Signal<Option<usize>>,
    pub lyrics_state: Signal<LyricsState>,
    pub volume: Signal<f32>,
    pub quality_label: Signal<String>,
    pub clean_titles: Signal<bool>,
    pub loading_folder: Signal<bool>,
    pub updater_phase: Signal<UpdaterPhase>,
    pub updater_last_checked: Signal<Option<String>>,
    pub status_message: Signal<String>,
    pub cache_stats: Signal<CacheStats>,
    pub cached_keys: Signal<Rc<HashSet<String>>>,

    app_owner: Owner,
    client: BiliClient,
    cache: AudioCache,
    lyrics_service: LyricsService,
    queue: Rc<RefCell<PlayQueue>>,
    queue_folder_id: Rc<Cell<Option<u64>>>,
    active_player: Rc<RefCell<Option<AudioPlayer>>>,
    playback_task: Rc<RefCell<Option<Spawned<()>>>>,
    lyrics_task: Rc<RefCell<Option<Spawned<()>>>>,
    qr_poll_task: Rc<RefCell<Option<Spawned<()>>>>,
    folder_load_task: Rc<RefCell<Option<Spawned<()>>>>,
    folder_sync_task: Rc<RefCell<Option<Spawned<()>>>>,
    updater_task: Rc<RefCell<Option<Spawned<()>>>>,
    updater_prompt: Rc<RefCell<Option<UpdatePrompt>>>,
    skipped_update_version: Rc<RefCell<Option<String>>>,
    play_generation: Rc<Cell<u64>>,
    folder_load_generation: Rc<Cell<u64>>,
    auth_generation: Rc<Cell<u64>>,
    updater_generation: Rc<Cell<u64>>,
}

impl AppStore {
    fn from_config(persisted: &AppConfig, base_dir: PathBuf) -> Self {
        let cache = AudioCache::new(base_dir.join("audio_cache"));
        let lyrics_service = LyricsService::new(LyricsCache::new(base_dir.join("lyrics_cache")));
        let cache_stats_val = cache.stats();
        let initial_cached_keys = Rc::new(cache.list_cached_keys());

        let client = BiliClient::new(persisted.session.clone());
        let queue = PlayQueue::new(Vec::new(), persisted.play_mode);

        Self {
            ui: UiState::new(),
            session: signal(persisted.session.clone()),
            folders: signal(persisted.imported_folders.clone()),
            selected_folder_id: signal(persisted.last_folder_id),
            tracks: signal(Vec::new()),
            has_tracks: signal(false),
            current_track: signal(None),
            current_track_id: signal(persisted.last_track_id.clone()),
            qr_phase: signal(QrLoginPhase::Idle),
            play_mode: signal(persisted.play_mode),
            layout_mode: signal(persisted.layout_mode),
            pre_mute_volume: signal(persisted.volume.clamp(0.05, 1.0)),
            playback_phase: signal(PlaybackPhase::Idle),
            is_playing: signal(false),
            is_buffering: signal(false),
            position_secs: signal(0),
            position_ms: signal(0),
            duration_secs: signal(0),
            lyrics: signal(None),
            active_lyric_index: signal(None),
            lyrics_state: signal(LyricsState::Idle),
            volume: signal(persisted.volume.clamp(0.0, 1.0)),
            quality_label: signal(String::new()),
            clean_titles: signal(persisted.clean_titles),
            loading_folder: signal(false),
            updater_phase: signal(UpdaterPhase::Idle),
            updater_last_checked: signal(None),
            status_message: signal("就绪 · 可登录 B站同步收藏夹，或直接输入公开收藏夹 ID".into()),
            cache_stats: signal(cache_stats_val),
            cached_keys: signal(initial_cached_keys),
            app_owner: Owner::current(),
            client,
            cache,
            lyrics_service,
            queue: Rc::new(RefCell::new(queue)),
            queue_folder_id: Rc::new(Cell::new(None)),
            active_player: Rc::new(RefCell::new(None)),
            playback_task: Rc::new(RefCell::new(None)),
            lyrics_task: Rc::new(RefCell::new(None)),
            qr_poll_task: Rc::new(RefCell::new(None)),
            folder_load_task: Rc::new(RefCell::new(None)),
            folder_sync_task: Rc::new(RefCell::new(None)),
            updater_task: Rc::new(RefCell::new(None)),
            updater_prompt: Rc::new(RefCell::new(None)),
            skipped_update_version: Rc::new(RefCell::new(persisted.skipped_update_version.clone())),
            play_generation: Rc::new(Cell::new(0)),
            folder_load_generation: Rc::new(Cell::new(0)),
            auth_generation: Rc::new(Cell::new(0)),
            updater_generation: Rc::new(Cell::new(0)),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_test_store(play_mode: PlayMode, f: impl FnOnce(AppStore)) {
        static TEST_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = TEST_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base_dir = std::env::temp_dir().join(format!(
            "yugutou-store-test-{}-{seq}",
            std::process::id()
        ));
        let runtime = nsh_core::element::reactive::Runtime::default();
        let _entered = runtime.enter();
        let (_owner, store) = nsh_core::element::reactive::create_root(|| {
            let cfg = AppConfig {
                play_mode,
                ..Default::default()
            };
            Self::from_config(&cfg, base_dir.clone())
        });
        f(store);
        let _ = std::fs::remove_dir_all(base_dir);
    }

    pub fn init() -> Self {
        let persisted = Storage::get_item(STORAGE_KEY)
            .and_then(|raw| AppConfig::from_json(&raw).ok())
            .unwrap_or_default();

        let base_dir = data_dir().unwrap_or_else(|| PathBuf::from(".apm-cache"));
        let store = Self::from_config(&persisted, base_dir);

        store.install_media_session_handlers();

        // Automatically load tracks for the persisted (or first) folder on startup
        // because track lists are intentionally not persisted in Storage.
        let initial_folder_id = store
            .selected_folder_id
            .get_untracked()
            .filter(|id| persisted.imported_folders.iter().any(|f| f.id == *id))
            .or_else(|| persisted.imported_folders.first().map(|f| f.id));
        if let Some(fid) = initial_folder_id {
            store.selected_folder_id.set(Some(fid));
            store.load_folder_tracks(fid, false);
        }

        // Windows/Linux NSH backends use ureq without `win-system-proxy`; route
        // updater requests through `yugutou-music-core`'s reqwest client (with `system-proxy`)
        // so OS proxy settings and env vars are honored.
        // Android uses Java's `HttpURLConnection` (`nsh-platform-android/src/net.rs`),
        // and macOS uses `NSURLSession`, both honoring system proxy settings natively.
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        nsh_core::runtime::set_updater_transport(yugutou_music_core::updater_http::get);

        // Intercept NSH's built-in desktop update window so updates surface inside
        // the Cyber-HUD Settings panel instead of an external popup.
        if is_desktop() {
            let presenter_store = store.clone();
            set_update_presenter(move |prompt: &UpdatePrompt| {
                presenter_store.on_nsh_update_prompt(prompt.clone());
                true
            });
        }

        // Quietly check for packaged app updates on startup via `nsh/updater`,
        // keeping the handle in `updater_task` so a manual check cancels it.
        let lang = locale().as_str().to_owned();
        let startup_task = store.spawn_store(prompt_for_update(
            UpdatePromptOptions::default().quiet(true).locale(lang),
        ));
        *store.updater_task.borrow_mut() = Some(startup_task);

        store
    }

    /// Spawns a store-scoped async task under the root `App` owner so closing
    /// transient views (e.g. account panel or favorites tab) never cancels it.
    pub(super) fn spawn_store<T: 'static>(
        &self,
        future: impl Future<Output = T> + 'static,
    ) -> Spawned<T> {
        self.app_owner.run(|| spawn(future))
    }

    pub(super) fn spawn_open_url(&self, url: impl Into<String>) {
        let url = url.into();
        self.spawn_store(async move {
            let _ = open_url(url).await;
        });
    }

    pub fn persist(&self) {
        let state = AppConfig {
            session: self.session.get_untracked(),
            imported_folders: self.folders.get_untracked(),
            play_mode: self.play_mode.get_untracked(),
            layout_mode: self.layout_mode.get_untracked(),
            volume: self.volume.get_untracked(),
            clean_titles: self.clean_titles.get_untracked(),
            last_folder_id: self.selected_folder_id.get_untracked(),
            last_track_id: self.current_track_id.get_untracked(),
            skipped_update_version: self.skipped_update_version.borrow().clone(),
        };

        if let Ok(json) = state.to_json() {
            let _ = Storage::set_item(STORAGE_KEY, json);
        }
    }

    pub fn cycle_layout_mode(&self) {
        let next = self.layout_mode.get_untracked().next();
        self.layout_mode.set(next);
        self.status_message
            .set(format!("已切换视图：{}", next.label()));
        self.persist();
    }

    pub fn set_layout_mode(&self, mode: DeviceLayout) {
        self.layout_mode.set(mode);
        self.status_message
            .set(format!("已切换视图：{}", mode.label()));
        self.persist();
    }

    pub fn cycle_play_mode(&self) {
        let next = self.play_mode.get_untracked().next();
        self.play_mode.set(next);
        self.queue.borrow_mut().set_mode(next);
        self.status_message
            .set(format!("播放模式：{}", play_mode_label(next)));
        self.persist();
    }

    pub fn toggle_clean_titles(&self) {
        let next = !self.clean_titles.get_untracked();
        self.clean_titles.set(next);
        self.status_message.set(if next {
            "已开启歌名智能清洗".into()
        } else {
            "已显示原始 B站标题".into()
        });
        self.persist();
    }

    pub fn open_releases_page(&self) {
        self.spawn_open_url(RELEASES_URL);
        self.status_message
            .set("已打开 GitHub Releases 发布页".into());
    }

    pub fn copy_sync_config(&self) {
        let imported_folders: Vec<FavFolder> = self
            .folders
            .get_untracked()
            .into_iter()
            .filter(|f| f.source == FolderSource::Imported)
            .collect();
        let state = AppConfig {
            imported_folders,
            play_mode: self.play_mode.get_untracked(),
            layout_mode: self.layout_mode.get_untracked(),
            volume: self.volume.get_untracked(),
            clean_titles: self.clean_titles.get_untracked(),
            ..Default::default()
        };
        if let Ok(json) = state.export_sync_json() {
            self.spawn_store(async move {
                let _ = set_clipboard_text(json).await;
            });
            self.status_message
                .set("已复制多端同步配置 JSON 到剪贴板（不含敏感 Cookie）".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_apm_error_maps_auth_and_rate_limit_errors() {
        let auth_msg = format_apm_error("同步收藏夹失败", &ApmError::LoginRequired);
        assert!(auth_msg.contains("登录态已过期"));

        let rl_msg = format_apm_error(
            "加载收藏夹失败",
            &ApmError::BiliApi {
                code: -412,
                message: "blocked".into(),
            },
        );
        assert!(rl_msg.contains("请求限流"));

        let wbi_msg = format_apm_error(
            "音频获取失败",
            &ApmError::BiliApi {
                code: -352,
                message: "risk".into(),
            },
        );
        assert!(wbi_msg.contains("风控签名校验失败"));
    }

    #[test]
    fn with_test_store_initializes_isolated_idle_store() {
        AppStore::with_test_store(PlayMode::LoopAll, |store| {
            assert_eq!(store.playback_phase.get_untracked(), PlaybackPhase::Idle);
            assert_eq!(store.play_mode.get_untracked(), PlayMode::LoopAll);
            assert!(!store.has_tracks.get_untracked());
            assert!(store.queue.borrow().is_empty());
        });
    }
}
