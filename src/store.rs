use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use apm_core::{
    AudioCache, BiliClient, BiliSession, CacheStats, DeviceLayout, FavFolder, FolderSource,
    PersistedState, PlayMode, PlayQueue, QrCodeSession, QrPollStatus, Track, format_bytes,
    parse_fav_media_id,
};
use nsh_core::audio::{AudioEvent, PlayerSettings};
use nsh_core::prelude::*;
use nsh_core::storage::Storage;

const STORAGE_KEY: &str = "apm_rust_state_v1";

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
    pub cookie_input: Signal<String>,
    pub qr_session: Signal<Option<QrCodeSession>>,
    pub qr_status: Signal<String>,

    pub play_mode: Signal<PlayMode>,
    pub layout_mode: Signal<DeviceLayout>,
    pub mobile_tab: Signal<MobileTab>,
    pub show_account_panel: Signal<bool>,

    pub is_playing: Signal<bool>,
    pub is_buffering: Signal<bool>,
    pub position_secs: Signal<u64>,
    pub duration_secs: Signal<u64>,
    pub volume: Signal<f32>,
    pub quality_label: Signal<String>,
    pub clean_titles: Signal<bool>,
    pub auto_cache: Signal<bool>,
    pub loading_folder: Signal<bool>,
    pub status_message: Signal<String>,
    pub cache_stats: Signal<CacheStats>,

    client: BiliClient,
    cache: AudioCache,
    queue: Rc<RefCell<PlayQueue>>,
    active_player: Rc<RefCell<Option<AudioPlayer>>>,
    playback_task: Rc<RefCell<Option<Spawned<()>>>>,
    qr_poll_task: Rc<RefCell<Option<Spawned<()>>>>,
    play_generation: Rc<Cell<u64>>,
}

impl AppStore {
    pub fn init() -> Self {
        let persisted = Storage::get_item(STORAGE_KEY)
            .and_then(|raw| PersistedState::from_json(&raw).ok())
            .unwrap_or_default();

        let cache_dir = data_dir()
            .unwrap_or_else(|| PathBuf::from(".apm-cache"))
            .join("audio_cache");
        let cache = AudioCache::new(cache_dir);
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
            cookie_input: signal(String::new()),
            qr_session: signal(None),
            qr_status: signal(String::new()),
            play_mode: signal(persisted.play_mode),
            layout_mode: signal(persisted.layout_mode),
            mobile_tab: signal(MobileTab::Favorites),
            show_account_panel: signal(false),
            is_playing: signal(false),
            is_buffering: signal(false),
            position_secs: signal(0),
            duration_secs: signal(0),
            volume: signal(persisted.volume.clamp(0.0, 1.0)),
            quality_label: signal(String::new()),
            clean_titles: signal(persisted.clean_titles),
            auto_cache: signal(persisted.auto_cache),
            loading_folder: signal(false),
            status_message: signal("就绪 · 可扫码登录、粘贴 Cookie 或直接输入公开收藏夹 ID".into()),
            cache_stats: signal(cache_stats_val),
            client,
            cache,
            queue: Rc::new(RefCell::new(queue)),
            active_player: Rc::new(RefCell::new(None)),
            playback_task: Rc::new(RefCell::new(None)),
            qr_poll_task: Rc::new(RefCell::new(None)),
            play_generation: Rc::new(Cell::new(0)),
        };

        store.install_media_session_handlers();

        // Automatically sync folders if a Bilibili session was restored.
        if let Some(sess) = persisted.session
            && sess.is_logged_in()
        {
            store.refresh_account_and_folders();
        }

        store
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
        let imported_folders: Vec<FavFolder> = self
            .folders
            .get_untracked()
            .into_iter()
            .filter(|f| f.source == FolderSource::Imported)
            .collect();

        let state = PersistedState {
            session: self.session.get_untracked(),
            imported_folders,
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
        self.status_message.set(format!("已切换视图：{}", next.label()));
        self.persist();
    }

    pub fn set_layout_mode(&self, mode: DeviceLayout) {
        self.layout_mode.set(mode);
        self.status_message.set(format!("已切换视图：{}", mode.label()));
        self.persist();
    }

    pub fn cycle_play_mode(&self) {
        let next = self.play_mode.get_untracked().next();
        self.play_mode.set(next);
        self.queue.borrow_mut().set_mode(next);
        self.status_message.set(format!("播放模式：{}", next.label()));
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

    pub fn adjust_volume(&self, delta: f32) {
        let next = (self.volume.get_untracked() + delta).clamp(0.0, 1.0);
        self.volume.set(next);
        if let Some(player) = self.active_player.borrow().as_ref() {
            let mut settings = player.settings();
            settings.volume = next;
            player.set_settings(settings);
        }
        self.persist();
    }

    pub fn seek_relative(&self, delta_secs: i64) {
        let cur = self.position_secs.get_untracked() as i64;
        let dur = self.duration_secs.get_untracked() as i64;
        let target = (cur + delta_secs).clamp(0, dur.max(0)) as u64;
        self.position_secs.set(target);
        if let Some(player) = self.active_player.borrow().as_ref() {
            player.seek(Duration::from_secs(target));
        }
    }

    /// Loads a built-in demo favorites playlist so all 3-device layouts, queue controls,
    /// search, and mode switching can be verified offline without Bilibili credentials.
    pub fn load_demo_playlist(&self) {
        let demo_folder = FavFolder {
            id: 20250606,
            title: "示例音乐收藏夹 (离线演示)".into(),
            media_count: 4,
            cover: String::new(),
            mid: 0,
            source: FolderSource::Imported,
        };
        let demo_tracks = vec![
            Track {
                id: "BV1demo0001:101".into(),
                bvid: "BV1demo0001".into(),
                aid: 10001,
                cid: 101,
                part_index: 1,
                part_title: String::new(),
                raw_title: "【Hi-Res】YOASOBI - 《夜に駆ける》Official MV".into(),
                title: "夜に駆ける".into(),
                artist: "YOASOBI".into(),
                duration_secs: 261,
                cover: String::new(),
                folder_id: demo_folder.id,
                page_count: 1,
            },
            Track {
                id: "BV1demo0002:102".into(),
                bvid: "BV1demo0002".into(),
                aid: 10002,
                cid: 102,
                part_index: 1,
                part_title: String::new(),
                raw_title: "【翻唱】打上花火 (Cover) [4K]".into(),
                title: "打上花火".into(),
                artist: "星尘音乐社".into(),
                duration_secs: 290,
                cover: String::new(),
                folder_id: demo_folder.id,
                page_count: 3,
            },
            Track {
                id: "BV1demo0003:103".into(),
                bvid: "BV1demo0003".into(),
                aid: 10003,
                cid: 103,
                part_index: 1,
                part_title: String::new(),
                raw_title: "周杰伦 - 晴天（无损音质）".into(),
                title: "周杰伦 - 晴天".into(),
                artist: "华语经典精选".into(),
                duration_secs: 269,
                cover: String::new(),
                folder_id: demo_folder.id,
                page_count: 1,
            },
            Track {
                id: "BV1demo0004:104".into(),
                bvid: "BV1demo0004".into(),
                aid: 10004,
                cid: 104,
                part_index: 1,
                part_title: String::new(),
                raw_title: "【车机夜间兜风】City Pop 城市轻音乐合集".into(),
                title: "City Pop 城市轻音乐合集".into(),
                artist: "海豹夜间电台".into(),
                duration_secs: 342,
                cover: String::new(),
                folder_id: demo_folder.id,
                page_count: 1,
            },
        ];

        self.upsert_folder(demo_folder.clone());
        self.selected_folder_id.set(Some(demo_folder.id));
        self.tracks.set(demo_tracks.clone());
        self.queue
            .borrow_mut()
            .replace_tracks(demo_tracks.clone(), Some(&demo_tracks[0].id));
        self.current_track_id.set(Some(demo_tracks[0].id.clone()));
        self.duration_secs.set(demo_tracks[0].duration_secs);
        self.position_secs.set(0);
        self.quality_label.set("演示模式".into());
        self.mobile_tab.set(MobileTab::Tracks);
        self.status_message
            .set("已加载示例收藏夹（4 首），可测试三端界面与切歌队列".into());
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

    /// Logs in by pasting a browser Cookie string or bare `SESSDATA`.
    pub fn login_with_cookie_input(&self) {
        let raw = self.cookie_input.get_untracked();
        let Some(sess) = BiliSession::from_cookie_input(&raw) else {
            self.status_message
                .set("Cookie 格式无效：请粘贴包含 SESSDATA 的 Cookie".into());
            return;
        };

        let store = self.clone();
        self.status_message.set("正在验证 B站 Cookie...".into());
        spawn(async move {
            let client = store.client.clone();
            let res = background(async move {
                client.set_session(Some(sess.clone())).await;
                let nav = client.fetch_nav().await?;
                if !nav.is_login {
                    return Err(apm_core::ApmError::LoginRequired);
                }
                let mut updated = sess;
                updated.mid = nav.mid;
                updated.username = nav.uname;
                updated.face = nav.face;
                client.set_session(Some(updated.clone())).await;
                Ok(updated)
            })
            .await;

            match res {
                Ok(Ok(verified)) => {
                    let uname = verified.username.clone();
                    store.session.set(Some(verified));
                    store.cookie_input.set(String::new());
                    store.show_account_panel.set(false);
                    store.status_message.set(format!("登录成功：{uname}"));
                    store.persist();
                    store.refresh_account_and_folders();
                }
                Ok(Err(err)) => {
                    store.status_message.set(format!("Cookie 验证失败：{err}"));
                }
                Err(err) => {
                    store.status_message.set(format!("任务异常：{err}"));
                }
            }
        });
    }

    /// Starts Bilibili Web QR code login and polls until scanned/confirmed/expired.
    pub fn start_qr_login(&self) {
        if let Some(prev) = self.qr_poll_task.borrow_mut().take() {
            prev.cancel();
        }
        let store = self.clone();
        self.qr_status.set("正在向 B站申请登录二维码...".into());

        let task = spawn(async move {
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
            store.qr_session.set(Some(qr));
            store
                .qr_status
                .set("请使用手机 B站 App 扫码登录，或复制链接打开确认（每 3 秒自动轮询）".into());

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
                        store.qr_status.set("已扫码，请在手机 B站上点击确认登录".into());
                    }
                    Ok(Ok(QrPollStatus::Expired)) => {
                        store.qr_status.set("二维码已过期，请重新生成".into());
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
        spawn(async move {
            let _ = background(async move {
                client.set_session(None).await;
            })
            .await;
        });
        self.status_message.set("已退出 B站登录".into());
        self.persist();
    }

    /// Refreshes user's created and collected Bilibili favorite folders.
    pub fn refresh_account_and_folders(&self) {
        let Some(sess) = self.session.get_untracked() else {
            self.status_message.set("请先登录 B站，或直接输入公开收藏夹 ID".into());
            return;
        };

        let store = self.clone();
        self.loading_folder.set(true);
        self.status_message.set("正在同步 B站收藏夹列表...".into());

        spawn(async move {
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
                let mut created = client.fetch_created_folders(mid).await.unwrap_or_default();
                let collected = client.fetch_collected_folders(mid).await.unwrap_or_default();
                created.extend(collected);
                Ok(created)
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
                    store.status_message.set(format!("已同步 {count} 个 B站收藏夹"));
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
        let store = self.clone();
        self.loading_folder.set(true);
        self.status_message
            .set(format!("正在拉取收藏夹 {media_id} 的歌曲..."));

        spawn(async move {
            let client = store.client.clone();
            let res = background(async move { client.fetch_folder_tracks(media_id, 10).await }).await;

            store.loading_folder.set(false);
            match res {
                Ok(Ok((mut folder, tracks))) => {
                    if !mark_imported
                        && let Some(existing) = store
                            .folders
                            .get_untracked()
                            .into_iter()
                            .find(|f| f.id == folder.id)
                    {
                        folder.source = existing.source;
                    }
                    let count = tracks.len();
                    let title = folder.title.clone();
                    store.upsert_folder(folder);
                    store.selected_folder_id.set(Some(media_id));
                    store.tracks.set(tracks.clone());
                    let cur_id = store.current_track_id.get_untracked();
                    store
                        .queue
                        .borrow_mut()
                        .replace_tracks(tracks, cur_id.as_deref());
                    store
                        .status_message
                        .set(format!("已加载「{title}」· 共 {count} 首"));
                    store.mobile_tab.set(MobileTab::Tracks);
                    store.persist();
                }
                Ok(Err(err)) => {
                    store.status_message.set(format!("加载收藏夹失败：{err}"));
                }
                Err(err) => {
                    store.status_message.set(format!("拉取任务异常：{err}"));
                }
            }
        });
    }

    /// Expands a multi-part Bilibili video (e.g., singing stream cut / album) into all parts.
    pub fn expand_track_pages(&self, bvid: String, folder_id: u64) {
        let store = self.clone();
        self.status_message.set(format!("正在展开多 P 合集 {bvid}..."));

        spawn(async move {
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
        if let Some(player) = self.active_player.borrow_mut().take() {
            player.close();
        }
        self.is_playing.set(false);
        self.is_buffering.set(false);
        self.position_secs.set(0);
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
        self.duration_secs.set(track.duration_secs);
        self.is_buffering.set(true);
        self.status_message
            .set(format!("正在准备音频：{display_name}..."));

        set_media_metadata(
            MediaMetadata::new(display_name.clone())
                .artist(track.artist.clone())
                .album(album),
        );
        set_media_playback_state(MediaSessionPlaybackState::Playing);
        self.persist();

        // Demo tracks have synthetic BV IDs and are used for offline UI/queue testing.
        if track.bvid.starts_with("BV1demo") {
            self.is_buffering.set(false);
            self.is_playing.set(true);
            self.quality_label.set("演示模式".into());
            self.status_message.set(format!(
                "演示播放：{display_name}（导入真实 B站收藏夹即可联网播放）"
            ));
            return;
        }

        let store = self.clone();
        let task = spawn(async move {
            let client = store.client.clone();
            let cache = store.cache.clone();
            let track_clone = track.clone();

            let resolved = background(async move {
                cache.ensure_track_playable(&client, &track_clone).await
            })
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
                        store
                            .status_message
                            .set(format!("播放失败：{message}"));
                        break;
                    }
                    Some(_) => {}
                    None => break,
                }
            }
        });

        *self.playback_task.borrow_mut() = Some(task);
    }

    pub fn clear_cache(&self) {
        match self.cache.clear() {
            Ok(removed) => {
                self.cache_stats.set(self.cache.stats());
                self.status_message
                    .set(format!("已清理 {removed} 个本地缓存音频文件"));
            }
            Err(err) => {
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
        format!("{} 首 · {}", stats.file_count, format_bytes(stats.total_bytes))
    }

    pub fn is_track_cached(&self, track: &Track) -> bool {
        self.cache.cached_path(&track.bvid, track.cid).is_some()
    }
}
