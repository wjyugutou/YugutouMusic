use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use apm_core::{
    AudioCache, BiliClient, BiliSession, CacheStats, DeviceLayout, FavFolder, FolderSource,
    Lyrics, LyricsCache, LyricsService, MAX_FOLDER_PAGES, PersistedState, PlayMode, PlayQueue,
    QrCodeSession, QrPollStatus, Track, format_bytes, parse_fav_media_id,
};
use nsh_core::audio::{AudioEvent, PlayerSettings};
use nsh_core::prelude::*;
use nsh_core::runtime::{UpdatePromptOptions, prompt_for_update};
use nsh_core::storage::Storage;

const STORAGE_KEY: &str = "yugutou_music_state_v1";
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

/// Central reactive store connecting `apm-core` (Bilibili API, WBI, audio cache, queue)
/// to NSH reactive signals, `AudioPlayer`, `MediaSession`, and persistent `Storage`.
#[derive(Clone)]
pub struct AppStore {
    pub session: Signal<Option<BiliSession>>,
    pub folders: Signal<Vec<FavFolder>>,
    pub selected_folder_id: Signal<Option<u64>>,
    pub tracks: Signal<Vec<Track>>,
    pub current_track_id: Signal<Option<String>>,
    pub search_query: Signal<String>,
    pub folder_input: Signal<String>,
    pub qr_session: Signal<Option<QrCodeSession>>,
    pub qr_status: Signal<String>,

    pub play_mode: Signal<PlayMode>,
    pub layout_mode: Signal<DeviceLayout>,
    pub mobile_tab: Signal<MobileTab>,
    pub show_account_panel: Signal<bool>,
    pub show_lyrics_drawer: Signal<bool>,
    pub show_driving_lyrics: Signal<bool>,
    pub show_mobile_sheet: Signal<bool>,
    pub show_mobile_lyrics: Signal<bool>,
    pub scrub_preview_secs: Signal<Option<u64>>,
    pub pre_mute_volume: Signal<f32>,

    pub is_playing: Signal<bool>,
    pub is_buffering: Signal<bool>,
    pub position_secs: Signal<u64>,
    pub position_ms: Signal<u64>,
    pub duration_secs: Signal<u64>,
    pub lyrics: Signal<Option<Lyrics>>,
    pub lyrics_state: Signal<LyricsState>,
    pub volume: Signal<f32>,
    pub quality_label: Signal<String>,
    pub clean_titles: Signal<bool>,
    pub auto_cache: Signal<bool>,
    pub loading_folder: Signal<bool>,
    pub checking_update: Signal<bool>,
    pub status_message: Signal<String>,
    pub cache_stats: Signal<CacheStats>,

    app_owner: Owner,
    client: BiliClient,
    cache: AudioCache,
    lyrics_service: LyricsService,
    queue: Rc<RefCell<PlayQueue>>,
    active_player: Rc<RefCell<Option<AudioPlayer>>>,
    playback_task: Rc<RefCell<Option<Spawned<()>>>>,
    lyrics_task: Rc<RefCell<Option<Spawned<()>>>>,
    qr_poll_task: Rc<RefCell<Option<Spawned<()>>>>,
    folder_load_task: Rc<RefCell<Option<Spawned<()>>>>,
    play_generation: Rc<Cell<u64>>,
    folder_load_generation: Rc<Cell<u64>>,
}

impl AppStore {
    pub fn init() -> Self {
        let persisted = Storage::get_item(STORAGE_KEY)
            .and_then(|raw| PersistedState::from_json(&raw).ok())
            .unwrap_or_default();

        let base_dir = data_dir().unwrap_or_else(|| PathBuf::from(".apm-cache"));
        let cache = AudioCache::new(base_dir.join("audio_cache"));
        let lyrics_service = LyricsService::new(LyricsCache::new(base_dir.join("lyrics_cache")));
        let cache_stats_val = cache.stats();

        let client = BiliClient::new(persisted.session.clone());
        let initial_tracks = persisted.cached_tracks.clone();
        let queue = PlayQueue::new(initial_tracks.clone(), persisted.play_mode);

        let store = Self {
            session: signal(persisted.session.clone()),
            folders: signal(persisted.imported_folders.clone()),
            selected_folder_id: signal(persisted.last_folder_id),
            tracks: signal(initial_tracks),
            current_track_id: signal(persisted.last_track_id.clone()),
            search_query: signal(String::new()),
            folder_input: signal(String::new()),
            qr_session: signal(None),
            qr_status: signal(String::new()),
            play_mode: signal(persisted.play_mode),
            layout_mode: signal(persisted.layout_mode),
            mobile_tab: signal(MobileTab::Favorites),
            show_account_panel: signal(false),
            show_lyrics_drawer: signal(true),
            show_driving_lyrics: signal(false),
            show_mobile_sheet: signal(false),
            show_mobile_lyrics: signal(false),
            scrub_preview_secs: signal(None),
            pre_mute_volume: signal(persisted.volume.clamp(0.05, 1.0)),
            is_playing: signal(false),
            is_buffering: signal(false),
            position_secs: signal(0),
            position_ms: signal(0),
            duration_secs: signal(0),
            lyrics: signal(None),
            lyrics_state: signal(LyricsState::Idle),
            volume: signal(persisted.volume.clamp(0.0, 1.0)),
            quality_label: signal(String::new()),
            clean_titles: signal(persisted.clean_titles),
            auto_cache: signal(persisted.auto_cache),
            loading_folder: signal(false),
            checking_update: signal(false),
            status_message: signal("就绪 · 可登录 B站同步收藏夹，或直接输入公开收藏夹 ID".into()),
            cache_stats: signal(cache_stats_val),
            app_owner: Owner::current(),
            client,
            cache,
            lyrics_service,
            queue: Rc::new(RefCell::new(queue)),
            active_player: Rc::new(RefCell::new(None)),
            playback_task: Rc::new(RefCell::new(None)),
            lyrics_task: Rc::new(RefCell::new(None)),
            qr_poll_task: Rc::new(RefCell::new(None)),
            folder_load_task: Rc::new(RefCell::new(None)),
            play_generation: Rc::new(Cell::new(0)),
            folder_load_generation: Rc::new(Cell::new(0)),
        };

        store.install_media_session_handlers();

        // Automatically load tracks for the persisted (or first) folder on startup
        // because `cached_tracks` is intentionally not persisted in Storage.
        if store.tracks.get_untracked().is_empty() {
            let initial_folder_id = store
                .selected_folder_id
                .get_untracked()
                .filter(|id| persisted.imported_folders.iter().any(|f| f.id == *id))
                .or_else(|| persisted.imported_folders.first().map(|f| f.id));
            if let Some(fid) = initial_folder_id {
                store.selected_folder_id.set(Some(fid));
                store.load_folder_tracks(fid, false);
            }
        }

        // Windows/Linux NSH backends use ureq without `win-system-proxy`; route
        // updater requests through `apm-core`'s reqwest client (with `system-proxy`)
        // so OS proxy settings and env vars are honored. macOS uses NSURLSession.
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        nsh_core::runtime::set_updater_transport(apm_core::updater_http::get);

        // Quietly check for packaged app updates on startup via `nsh/updater`.
        let lang = locale().as_str().to_owned();
        spawn(prompt_for_update(
            UpdatePromptOptions::default().quiet(true).locale(lang),
        ));

        store
    }

    /// Spawns a store-scoped async task under the root `App` owner so closing
    /// transient views (e.g. account panel or favorites tab) never cancels it.
    fn spawn_store<T: 'static>(&self, future: impl Future<Output = T> + 'static) -> Spawned<T> {
        self.app_owner.run(|| spawn(future))
    }

    fn install_media_session_handlers(&self) {
        let s_play = self.clone();
        set_media_action_handler(MediaSessionAction::Play, move || {
            s_play.resume_or_play();
        });

        let s_pause = self.clone();
        set_media_action_handler(MediaSessionAction::Pause, move || {
            s_pause.pause();
        });

        let s_stop = self.clone();
        set_media_action_handler(MediaSessionAction::Stop, move || {
            s_stop.stop();
        });
    }

    pub fn persist(&self) {
        let folders = self.folders.get_untracked();

        let state = PersistedState {
            session: self.session.get_untracked(),
            imported_folders: folders,
            play_mode: self.play_mode.get_untracked(),
            layout_mode: self.layout_mode.get_untracked(),
            volume: self.volume.get_untracked(),
            clean_titles: self.clean_titles.get_untracked(),
            auto_cache: self.auto_cache.get_untracked(),
            last_folder_id: self.selected_folder_id.get_untracked(),
            last_track_id: self.current_track_id.get_untracked(),
            cached_tracks: Vec::new(),
        };

        if let Ok(json) = state.to_json() {
            let _ = Storage::set_item(STORAGE_KEY, json);
        }
    }

    pub fn current_track(&self) -> Option<Track> {
        let id = self.current_track_id.get()?;
        self.tracks.get().into_iter().find(|t| t.id == id)
    }

    pub fn selected_folder(&self) -> Option<FavFolder> {
        let id = self.selected_folder_id.get()?;
        self.folders.get().into_iter().find(|f| f.id == id)
    }

    pub fn filtered_tracks(&self) -> Vec<Track> {
        let all = self.tracks.get();
        let query = self.search_query.get();
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|t| {
                t.title.to_lowercase().contains(&q)
                    || t.raw_title.to_lowercase().contains(&q)
                    || t.artist.to_lowercase().contains(&q)
                    || t.bvid.to_lowercase().contains(&q)
            })
            .collect()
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
            .set(format!("播放模式：{}", next.label()));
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

    pub fn effective_position_secs(&self) -> u64 {
        self.scrub_preview_secs
            .get()
            .unwrap_or_else(|| self.position_secs.get())
    }

    pub fn set_volume(&self, volume: f32) {
        let next = volume.clamp(0.0, 1.0);
        if next > 0.001 {
            self.pre_mute_volume.set(next);
        }
        self.volume.set(next);
        if let Some(player) = self.active_player.borrow().as_ref() {
            let mut settings = player.settings();
            settings.volume = next;
            player.set_settings(settings);
        }
        self.persist();
    }

    pub fn toggle_mute(&self) {
        let cur = self.volume.get_untracked();
        if cur > 0.001 {
            self.pre_mute_volume.set(cur);
            self.set_volume(0.0);
        } else {
            let restore = self.pre_mute_volume.get_untracked().clamp(0.1, 1.0);
            self.set_volume(restore);
        }
    }

    pub fn adjust_volume(&self, delta: f32) {
        self.set_volume(self.volume.get_untracked() + delta);
    }

    pub fn seek_to(&self, target_secs: u64) {
        self.seek_to_ms(target_secs.saturating_mul(1000));
    }

    pub fn seek_to_ms(&self, target_ms: u64) {
        let dur_ms = self.duration_secs.get_untracked().saturating_mul(1000);
        let target = if dur_ms > 0 {
            target_ms.min(dur_ms)
        } else {
            target_ms
        };
        self.scrub_preview_secs.set(None);
        self.position_ms.set(target);
        self.position_secs.set(target / 1000);
        if let Some(player) = self.active_player.borrow().as_ref() {
            player.seek(Duration::from_millis(target));
        }
    }

    /// Returns the currently active synced lyric line index based on `position_ms`.
    pub fn current_lyric_index(&self) -> Option<usize> {
        let lyrics = self.lyrics.get()?;
        lyrics.line_index_at(self.position_ms.get())
    }

    /// Seeks playback to the timestamp of lyric line `idx` (accounting for `offset_ms`).
    pub fn seek_to_lyric(&self, idx: usize) {
        let Some(lyrics) = self.lyrics.get_untracked() else {
            return;
        };
        if !lyrics.synced {
            return;
        }
        let Some(line) = lyrics.lines.get(idx) else {
            return;
        };
        let target_ms = (i128::from(line.start_ms) - i128::from(lyrics.offset_ms)).max(0) as u64;
        self.seek_to_ms(target_ms);
    }

    /// Forces a fresh remote lyrics lookup for the current track, bypassing local cache.
    pub fn refresh_lyrics(&self) {
        let Some(track_id) = self.current_track_id.get_untracked() else {
            return;
        };
        let Some(track) = self
            .tracks
            .get_untracked()
            .into_iter()
            .find(|t| t.id == track_id)
        else {
            return;
        };
        let play_gen = self.play_generation.get();
        self.load_lyrics(track, play_gen, true);
    }

    fn load_lyrics(&self, track: Track, play_gen: u64, force_refresh: bool) {
        if let Some(prev) = self.lyrics_task.borrow_mut().take() {
            prev.cancel();
        }
        self.lyrics.set(None);
        self.lyrics_state.set(LyricsState::Loading);

        let store = self.clone();
        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let service = store.lyrics_service.clone();
            let res = background(async move {
                if force_refresh {
                    service.refresh(&client, &track).await
                } else {
                    service.resolve(&client, &track).await
                }
            })
            .await;

            if store.play_generation.get() != play_gen {
                return;
            }

            match res {
                Ok(Ok(Some(lyrics))) => {
                    store.lyrics.set(Some(lyrics));
                    store.lyrics_state.set(LyricsState::Ready);
                }
                Ok(Ok(None)) => {
                    store.lyrics.set(None);
                    store.lyrics_state.set(LyricsState::NotFound);
                }
                Ok(Err(err)) => {
                    store.lyrics.set(None);
                    store.lyrics_state.set(LyricsState::Error(err.to_string()));
                }
                Err(err) => {
                    store.lyrics.set(None);
                    store.lyrics_state.set(LyricsState::Error(err.to_string()));
                }
            }
        });

        *self.lyrics_task.borrow_mut() = Some(task);
    }

    pub fn seek_relative(&self, delta_secs: i64) {
        let cur = self.position_secs.get_untracked() as i64;
        let dur = self.duration_secs.get_untracked() as i64;
        let target = (cur + delta_secs).clamp(0, dur.max(0)) as u64;
        self.seek_to(target);
    }

    /// Removes a favorite folder from the local folder list and persists the change.
    pub fn remove_folder(&self, media_id: u64) {
        let removed_title = self
            .folders
            .get_untracked()
            .into_iter()
            .find(|f| f.id == media_id)
            .map(|f| f.title);
        let Some(title) = removed_title else {
            return;
        };

        self.folders
            .update(|list| list.retain(|f| f.id != media_id));

        if self.selected_folder_id.get_untracked() == Some(media_id) {
            if let Some(prev) = self.folder_load_task.borrow_mut().take() {
                prev.cancel();
            }
            self.folder_load_generation
                .set(self.folder_load_generation.get().wrapping_add(1));
            self.loading_folder.set(false);
            self.selected_folder_id.set(None);
            self.tracks.set(Vec::new());
            self.queue.borrow_mut().replace_tracks(Vec::new(), None);
        }

        self.status_message
            .set(format!("已从列表移除收藏夹「{title}」"));
        self.persist();
    }

    fn upsert_folder(&self, folder: FavFolder) {
        self.folders.update(|list| {
            if let Some(existing) = list.iter_mut().find(|f| f.id == folder.id) {
                *existing = folder;
            } else {
                list.push(folder);
            }
        });
    }

    /// Starts Bilibili Web QR code login and polls until scanned/confirmed/expired.
    pub fn start_qr_login(&self) {
        self.start_login(false);
    }

    /// Starts Bilibili login and immediately tries to launch the Bilibili mobile App
    /// (`bilibili://browser?url=...`, falling back to the HTTPS confirmation URL).
    pub fn start_app_login(&self) {
        self.start_login(true);
    }

    /// Opens the active QR login confirmation URL in the installed Bilibili mobile App.
    pub fn open_qr_in_bilibili_app(&self) {
        let Some(qr) = self.qr_session.get_untracked() else {
            self.start_app_login();
            return;
        };
        let store = self.clone();
        self.spawn_store(async move {
            Self::launch_bilibili_app_for_qr(&store, &qr).await;
        });
    }

    async fn launch_bilibili_app_for_qr(store: &AppStore, qr: &QrCodeSession) {
        let app_url = qr.bilibili_app_url();
        if open_url(app_url).await {
            store
                .qr_status
                .set("已尝试拉起 B站 App，请在 B站中点击确认登录（自动等待中）".into());
            store
                .status_message
                .set("已拉起 B站 App，请确认登录后返回播放器".into());
        } else if open_url(qr.url.clone()).await {
            store
                .qr_status
                .set("未检测到 B站 App，已尝试在浏览器中打开登录确认页".into());
        } else {
            store
                .qr_status
                .set("未能拉起 B站 App，请使用其他设备扫码或复制登录链接".into());
        }
    }

    fn start_login(&self, auto_launch_app: bool) {
        if let Some(prev) = self.qr_poll_task.borrow_mut().take() {
            prev.cancel();
        }
        let store = self.clone();
        self.qr_status.set(if auto_launch_app {
            "正在向 B站申请登录授权并准备拉起 B站 App...".into()
        } else {
            "正在向 B站申请登录二维码...".into()
        });

        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let generated = background(async move { client.qr_generate().await }).await;
            let qr = match generated {
                Ok(Ok(qr)) => qr,
                Ok(Err(err)) => {
                    store.qr_status.set(format!("生成失败：{err}"));
                    return;
                }
                Err(err) => {
                    store.qr_status.set(format!("任务失败：{err}"));
                    return;
                }
            };

            let key = qr.qrcode_key.clone();
            store.qr_session.set(Some(qr.clone()));
            if auto_launch_app {
                Self::launch_bilibili_app_for_qr(&store, &qr).await;
            } else {
                store.qr_status.set(
                    "请使用手机 B站 App 扫码登录，或复制链接打开确认（每 3 秒自动轮询）".into(),
                );
            }

            for _ in 0..60 {
                let _ = background(async {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                })
                .await;

                let client_poll = store.client.clone();
                let key_poll = key.clone();
                let poll = background(async move { client_poll.qr_poll(&key_poll).await }).await;
                match poll {
                    Ok(Ok(QrPollStatus::Pending)) => {}
                    Ok(Ok(QrPollStatus::Scanned)) => {
                        store
                            .qr_status
                            .set("已识别登录请求，请在 B站 App 中点击确认登录".into());
                    }
                    Ok(Ok(QrPollStatus::Expired)) => {
                        store.qr_status.set("登录二维码已过期，请重新发起登录".into());
                        break;
                    }
                    Ok(Ok(QrPollStatus::Confirmed(sess))) => {
                        let uname = sess.username.clone();
                        store.session.set(Some(sess));
                        store.qr_session.set(None);
                        store.qr_status.set(format!("登录成功：{uname}"));
                        store.status_message.set(format!("欢迎回来，{uname}"));
                        store.show_account_panel.set(false);
                        store.persist();
                        store.refresh_account_and_folders();
                        break;
                    }
                    Ok(Err(err)) => {
                        store.qr_status.set(format!("轮询出错：{err}"));
                        break;
                    }
                    Err(_) => break,
                }
            }
        });

        *self.qr_poll_task.borrow_mut() = Some(task);
    }

    pub fn logout(&self) {
        if let Some(prev) = self.qr_poll_task.borrow_mut().take() {
            prev.cancel();
        }
        self.session.set(None);
        self.qr_session.set(None);
        self.folders
            .update(|list| list.retain(|f| f.source == FolderSource::Imported));
        let client = self.client.clone();
        self.spawn_store(async move {
            let _ = background(async move {
                client.set_session(None).await;
            })
            .await;
        });
        self.status_message.set("已退出 B站登录".into());
        self.persist();
    }

    /// Refreshes favorite folders created by the logged-in Bilibili user.
    pub fn refresh_account_and_folders(&self) {
        let Some(sess) = self.session.get_untracked() else {
            self.status_message
                .set("请先登录 B站，或直接输入公开收藏夹 ID".into());
            return;
        };

        let store = self.clone();
        self.loading_folder.set(true);
        self.status_message
            .set("正在同步我创建的收藏夹列表...".into());

        self.spawn_store(async move {
            let client = store.client.clone();
            let res = background(async move {
                let mut mid = sess.mid;
                if mid == 0 {
                    let nav = client.fetch_nav().await?;
                    mid = nav.mid;
                }
                if mid == 0 {
                    return Err(apm_core::ApmError::LoginRequired);
                }
                client.fetch_created_folders(mid).await
            })
            .await;

            store.loading_folder.set(false);
            match res {
                Ok(Ok(remote_folders)) => {
                    let count = remote_folders.len();
                    let imported: Vec<FavFolder> = store
                        .folders
                        .get_untracked()
                        .into_iter()
                        .filter(|f| f.source == FolderSource::Imported)
                        .collect();
                    let mut merged = remote_folders;
                    for imp in imported {
                        if !merged.iter().any(|f| f.id == imp.id) {
                            merged.push(imp);
                        }
                    }
                    let first_id = store
                        .selected_folder_id
                        .get_untracked()
                        .filter(|id| merged.iter().any(|f| f.id == *id))
                        .or_else(|| merged.first().map(|f| f.id));

                    store.folders.set(merged);
                    store
                        .status_message
                        .set(format!("已同步 {count} 个我创建的收藏夹"));
                    store.persist();
                    if let Some(fid) = first_id {
                        store.select_folder(fid);
                    }
                }
                Ok(Err(err)) => {
                    store.status_message.set(format!("同步收藏夹失败：{err}"));
                }
                Err(err) => {
                    store.status_message.set(format!("同步任务异常：{err}"));
                }
            }
        });
    }

    /// Imports any public (or authorized private) Bilibili favorite folder by ID or URL.
    pub fn import_folder_from_input(&self) {
        let raw = self.folder_input.get_untracked();
        let media_id = match parse_fav_media_id(&raw) {
            Ok(id) => id,
            Err(err) => {
                self.status_message.set(err.to_string());
                return;
            }
        };
        self.folder_input.set(String::new());
        self.load_folder_tracks(media_id, true);
    }

    pub fn select_folder(&self, media_id: u64) {
        self.selected_folder_id.set(Some(media_id));
        self.mobile_tab.set(MobileTab::Tracks);
        self.persist();
        self.load_folder_tracks(media_id, false);
    }

    fn load_folder_tracks(&self, media_id: u64, mark_imported: bool) {
        if let Some(prev) = self.folder_load_task.borrow_mut().take() {
            prev.cancel();
        }
        let load_gen = self.folder_load_generation.get().wrapping_add(1);
        self.folder_load_generation.set(load_gen);

        let store = self.clone();
        self.loading_folder.set(true);
        self.status_message
            .set(format!("正在拉取收藏夹 {media_id} 的歌曲..."));

        let task = self.spawn_store(async move {
            let mut folder_title = format!("收藏夹 {media_id}");
            let mut total_hint: u32 = 0;
            let mut loaded_count: usize = 0;
            let mut skipped_total: usize = 0;
            let mut seen_ids = HashSet::new();

            for pn in 1..=MAX_FOLDER_PAGES {
                let client = store.client.clone();
                let res =
                    background(async move { client.fetch_folder_tracks_page(media_id, pn).await })
                        .await;

                if store.folder_load_generation.get() != load_gen {
                    return;
                }
                if !mark_imported && store.selected_folder_id.get_untracked() != Some(media_id) {
                    store.loading_folder.set(false);
                    return;
                }

                match res {
                    Ok(Ok(page)) => {
                        skipped_total += page.skipped_count;
                        let new_tracks: Vec<Track> = page
                            .tracks
                            .into_iter()
                            .filter(|t| seen_ids.insert(t.id.clone()))
                            .collect();
                        loaded_count += new_tracks.len();

                        if pn == 1 {
                            let mut folder = page.folder.unwrap_or(FavFolder {
                                id: media_id,
                                title: folder_title.clone(),
                                media_count: loaded_count as u32,
                                cover: String::new(),
                                mid: 0,
                                source: FolderSource::Imported,
                            });
                            if !mark_imported
                                && let Some(existing) = store
                                    .folders
                                    .get_untracked()
                                    .into_iter()
                                    .find(|f| f.id == folder.id)
                            {
                                folder.source = existing.source;
                            }
                            folder_title = folder.title.clone();
                            total_hint = folder.media_count;

                            store.upsert_folder(folder);
                            store.selected_folder_id.set(Some(media_id));
                            store.tracks.set(new_tracks.clone());
                            let cur_id = store.current_track_id.get_untracked();
                            store
                                .queue
                                .borrow_mut()
                                .replace_tracks(new_tracks, cur_id.as_deref());
                            store.mobile_tab.set(MobileTab::Tracks);
                            store.persist();
                        } else if !new_tracks.is_empty() {
                            store
                                .tracks
                                .update(|list| list.extend(new_tracks.iter().cloned()));
                            store.queue.borrow_mut().append_tracks(new_tracks);
                        }

                        let hit_cap = pn == MAX_FOLDER_PAGES && page.has_more && !page.empty_raw;
                        if !page.has_more || page.empty_raw || hit_cap {
                            store.loading_folder.set(false);
                            let mut status =
                                format!("已加载「{folder_title}」· 共 {loaded_count} 首");
                            if skipped_total > 0 {
                                status.push_str(&format!("（跳过 {skipped_total} 个失效视频）"));
                            } else if hit_cap {
                                status.push_str("（已达拉取上限）");
                            }
                            store.status_message.set(status);
                            break;
                        }

                        if total_hint > 0 {
                            store.status_message.set(format!(
                                "正在同步「{folder_title}」· {loaded_count}/{total_hint} 首..."
                            ));
                        } else {
                            store.status_message.set(format!(
                                "正在同步「{folder_title}」· 已加载 {loaded_count} 首..."
                            ));
                        }
                    }
                    Ok(Err(err)) => {
                        store.loading_folder.set(false);
                        if pn == 1 {
                            store.status_message.set(format!("加载收藏夹失败：{err}"));
                        } else {
                            store.status_message.set(format!(
                                "已加载「{folder_title}」· {loaded_count} 首（第 {pn} 页失败：{err}）"
                            ));
                        }
                        break;
                    }
                    Err(err) => {
                        store.loading_folder.set(false);
                        if pn == 1 {
                            store.status_message.set(format!("拉取任务异常：{err}"));
                        } else {
                            store.status_message.set(format!(
                                "已加载「{folder_title}」· {loaded_count} 首（第 {pn} 页异常：{err}）"
                            ));
                        }
                        break;
                    }
                }
            }
        });

        *self.folder_load_task.borrow_mut() = Some(task);
    }

    /// Expands a multi-part Bilibili video (e.g., singing stream cut / album) into all parts.
    pub fn expand_track_pages(&self, bvid: String, folder_id: u64) {
        let store = self.clone();
        self.status_message
            .set(format!("正在展开多 P 合集 {bvid}..."));

        self.spawn_store(async move {
            let client = store.client.clone();
            let bvid_clone = bvid.clone();
            let res =
                background(async move { client.fetch_video_pages(&bvid_clone, folder_id).await })
                    .await;

            match res {
                Ok(Ok(pages)) if pages.len() > 1 => {
                    let part_count = pages.len();
                    store.tracks.update(|list| {
                        if let Some(pos) = list.iter().position(|t| t.bvid == bvid) {
                            list.retain(|t| t.bvid != bvid);
                            for (offset, p) in pages.into_iter().enumerate() {
                                list.insert(pos + offset, p);
                            }
                        }
                    });
                    let updated = store.tracks.get_untracked();
                    let cur_id = store.current_track_id.get_untracked();
                    store
                        .queue
                        .borrow_mut()
                        .replace_tracks(updated, cur_id.as_deref());
                    store
                        .status_message
                        .set(format!("已展开 {bvid} 的 {part_count} 个分 P"));
                }
                Ok(Ok(_)) => {
                    store.status_message.set("该视频只有 1 个分 P".into());
                }
                Ok(Err(err)) => {
                    store.status_message.set(format!("展开分 P 失败：{err}"));
                }
                Err(err) => {
                    store.status_message.set(format!("任务异常：{err}"));
                }
            }
        });
    }

    /// Plays a specific track by ID: resolves/caches the DASH audio stream via `apm-core`,
    /// hands the local `file://` URI to NSH's native `AudioPlayer`, and updates `MediaSession`.
    pub fn play_track_by_id(&self, track_id: &str) {
        let track = {
            let mut q = self.queue.borrow_mut();
            q.select_id(track_id).cloned()
        };
        let Some(track) = track else {
            return;
        };
        self.start_playback(track);
    }

    pub fn play_all_from_start(&self) {
        let first = {
            let mut q = self.queue.borrow_mut();
            q.select_index(0).cloned()
        };
        if let Some(track) = first {
            self.start_playback(track);
        }
    }

    pub fn next_track(&self, auto_advance: bool) {
        let next = self.queue.borrow_mut().next(auto_advance).cloned();
        if let Some(track) = next {
            self.start_playback(track);
        } else {
            self.stop();
            self.status_message.set("播放列表已结束".into());
        }
    }

    pub fn prev_track(&self) {
        let prev = self.queue.borrow_mut().prev().cloned();
        if let Some(track) = prev {
            self.start_playback(track);
        }
    }

    pub fn toggle_play_pause(&self) {
        if self.is_playing.get_untracked() {
            self.pause();
        } else {
            self.resume_or_play();
        }
    }

    pub fn pause(&self) {
        if let Some(player) = self.active_player.borrow().as_ref() {
            player.pause();
        }
        self.is_playing.set(false);
        set_media_playback_state(MediaSessionPlaybackState::Paused);
    }

    pub fn resume_or_play(&self) {
        if let Some(player) = self.active_player.borrow().as_ref() {
            player.play();
            self.is_playing.set(true);
            set_media_playback_state(MediaSessionPlaybackState::Playing);
            return;
        }
        if let Some(cur) = self.queue.borrow().current().cloned() {
            self.start_playback(cur);
        } else {
            self.play_all_from_start();
        }
    }

    pub fn stop(&self) {
        self.play_generation.set(self.play_generation.get() + 1);
        if let Some(task) = self.playback_task.borrow_mut().take() {
            task.cancel();
        }
        if let Some(task) = self.lyrics_task.borrow_mut().take() {
            task.cancel();
        }
        if let Some(player) = self.active_player.borrow_mut().take() {
            player.close();
        }
        self.is_playing.set(false);
        self.is_buffering.set(false);
        self.position_secs.set(0);
        self.position_ms.set(0);
        self.lyrics.set(None);
        self.lyrics_state.set(LyricsState::Idle);
        set_media_playback_state(MediaSessionPlaybackState::None);
    }

    fn start_playback(&self, track: Track) {
        let play_gen = self.play_generation.get() + 1;
        self.play_generation.set(play_gen);

        if let Some(task) = self.playback_task.borrow_mut().take() {
            task.cancel();
        }
        if let Some(prev) = self.active_player.borrow_mut().take() {
            prev.close();
        }

        let clean = self.clean_titles.get_untracked();
        let display_name = track.display_title(clean).to_owned();
        let album = self
            .selected_folder()
            .map(|f| f.title)
            .unwrap_or_else(|| "B站收藏夹".into());

        self.current_track_id.set(Some(track.id.clone()));
        self.position_secs.set(0);
        self.position_ms.set(0);
        self.duration_secs.set(track.duration_secs);
        self.is_buffering.set(true);
        self.status_message
            .set(format!("正在准备音频：{display_name}..."));

        // Fetch lyrics in parallel with audio download; guarded by `play_gen`.
        self.load_lyrics(track.clone(), play_gen, false);

        set_media_metadata(
            MediaMetadata::new(display_name.clone())
                .artist(track.artist.clone())
                .album(album),
        );
        set_media_playback_state(MediaSessionPlaybackState::Playing);
        self.persist();

        let store = self.clone();
        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let cache = store.cache.clone();
            let track_clone = track.clone();

            let resolved =
                background(async move { cache.ensure_track_playable(&client, &track_clone).await })
                    .await;

            if store.play_generation.get() != play_gen {
                return;
            }

            let (_path, uri, quality) = match resolved {
                Ok(Ok(v)) => v,
                Ok(Err(err)) => {
                    store.is_buffering.set(false);
                    store.is_playing.set(false);
                    set_media_playback_state(MediaSessionPlaybackState::Paused);
                    store.status_message.set(format!("音频获取失败：{err}"));
                    return;
                }
                Err(err) => {
                    store.is_buffering.set(false);
                    store.is_playing.set(false);
                    store.status_message.set(format!("后台缓存任务失败：{err}"));
                    return;
                }
            };

            store.cache_stats.set(store.cache.stats());
            store.quality_label.set(quality.clone());

            let mut settings = PlayerSettings::default();
            settings.volume = store.volume.get_untracked();
            settings.rate = 1.0;
            settings.looped = false;
            let player = audio_player(&uri, settings);
            player.play();

            // Keep a control handle for pause/seek/volume while polling events on this task.
            // Note: AudioPlayer is not Clone; move it into event loop after cloning isn't needed,
            // or hold it in `active_player` and poll via `poll_next` — wait: let's poll safely via
            // `std::future::poll_fn` borrowing `active_player` so pause/seek work concurrently!
            *store.active_player.borrow_mut() = Some(player);
            store.is_buffering.set(false);
            store.is_playing.set(true);
            store
                .status_message
                .set(format!("正在播放：{display_name} [{quality}]"));

            loop {
                let next_ev = std::future::poll_fn(|cx| {
                    let mut guard = store.active_player.borrow_mut();
                    match guard.as_mut() {
                        Some(p) => p.poll_next(cx),
                        None => std::task::Poll::Ready(None),
                    }
                })
                .await;

                if store.play_generation.get() != play_gen {
                    break;
                }

                match next_ev {
                    Some(AudioEvent::Load { duration }) => {
                        if let Some(d) = duration {
                            store.duration_secs.set(d.as_secs());
                        }
                    }
                    Some(AudioEvent::Playing) => {
                        store.is_playing.set(true);
                        store.is_buffering.set(false);
                        set_media_playback_state(MediaSessionPlaybackState::Playing);
                    }
                    Some(AudioEvent::Paused) => {
                        store.is_playing.set(false);
                        set_media_playback_state(MediaSessionPlaybackState::Paused);
                    }
                    Some(AudioEvent::Progress { position, duration }) => {
                        store.position_ms.set(position.as_millis() as u64);
                        store.position_secs.set(position.as_secs());
                        if let Some(d) = duration {
                            store.duration_secs.set(d.as_secs());
                        }
                    }
                    Some(AudioEvent::Buffer { buffering }) => {
                        store.is_buffering.set(buffering);
                    }
                    Some(AudioEvent::Ended) => {
                        store.is_playing.set(false);
                        store.next_track(true);
                        break;
                    }
                    Some(AudioEvent::Failed { message, .. }) => {
                        store.is_playing.set(false);
                        store.is_buffering.set(false);
                        set_media_playback_state(MediaSessionPlaybackState::Paused);
                        store.status_message.set(format!("播放失败：{message}"));
                        break;
                    }
                    Some(_) => {}
                    None => break,
                }
            }
        });

        *self.playback_task.borrow_mut() = Some(task);
    }

    pub fn check_for_updates(&self) {
        if self.checking_update.get_untracked() {
            return;
        }
        self.checking_update.set(true);
        self.status_message
            .set("正在通过 nsh/updater 检查更新...".into());
        let lang = locale().as_str().to_owned();
        let store = self.clone();
        self.spawn_store(async move {
            prompt_for_update(UpdatePromptOptions::default().locale(lang)).await;
            store.checking_update.set(false);
            store
                .status_message
                .set("更新检查已完成（开发运行无打包配置时不会弹窗）".into());
        });
    }

    pub fn open_releases_page(&self) {
        let _ = open_url(RELEASES_URL);
        self.status_message
            .set("已打开 GitHub Releases 发布页".into());
    }

    pub fn clear_cache(&self) {
        let audio_res = self.cache.clear();
        let lyrics_res = self.lyrics_service.clear_cache();
        self.cache_stats.set(self.cache.stats());

        match (audio_res, lyrics_res) {
            (Ok(audio_removed), Ok(lyrics_removed)) => {
                self.status_message.set(format!(
                    "已清理 {audio_removed} 个音频缓存与 {lyrics_removed} 个歌词缓存"
                ));
            }
            (Err(err), _) | (_, Err(err)) => {
                self.status_message.set(format!("清理缓存失败：{err}"));
            }
        }
    }

    pub fn copy_sync_config(&self) {
        let imported_folders: Vec<FavFolder> = self
            .folders
            .get_untracked()
            .into_iter()
            .filter(|f| f.source == FolderSource::Imported)
            .collect();
        let state = PersistedState {
            imported_folders,
            play_mode: self.play_mode.get_untracked(),
            layout_mode: self.layout_mode.get_untracked(),
            volume: self.volume.get_untracked(),
            clean_titles: self.clean_titles.get_untracked(),
            auto_cache: self.auto_cache.get_untracked(),
            ..Default::default()
        };
        if let Ok(json) = state.export_sync_json() {
            let _ = set_clipboard_text(json);
            self.status_message
                .set("已复制多端同步配置 JSON 到剪贴板（不含敏感 Cookie）".into());
        }
    }

    pub fn cache_summary(&self) -> String {
        let stats = self.cache_stats.get();
        format!(
            "{} 首 · {}",
            stats.file_count,
            format_bytes(stats.total_bytes)
        )
    }

    pub fn is_track_cached(&self, track: &Track) -> bool {
        self.cache.cached_path(&track.bvid, track.cid).is_some()
    }
}
