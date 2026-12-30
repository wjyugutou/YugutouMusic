//! `#[class] MusicEngine` bridging `BiliClient`, `AudioCache`, and `LyricsService` to TSX.

use std::path::PathBuf;

use nsh_core::prelude::*;
use yugutou_music_core::{
    ApmError, AudioCache, BiliClient, BiliSession, LyricsCache, LyricsService, Track,
};

use crate::types::{
    BiliSessionDto, CacheClearResultDto, CacheStatsDto, FavFolderDto, FolderTrackPageDto,
    LyricsFetchResultDto, PlayableTrackDto, QrPollResultDto, QrSessionDto, TrackDto,
};

fn format_apm_error(action: &str, err: &ApmError) -> String {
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

/// Stateful native engine holding cloneable `BiliClient`, `AudioCache`, and `LyricsService` handles.
#[class]
pub struct MusicEngine {
    client: BiliClient,
    cache: AudioCache,
    lyrics_service: LyricsService,
}

#[class]
impl MusicEngine {
    /// Initializes the engine using `data_dir` (from `process.dataDir`) for `audio_cache` and `lyrics_cache`.
    pub fn new(session: Option<BiliSessionDto>, data_dir: Option<String>) -> Self {
        let base_dir = data_dir
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".apm-cache"));
        let cache = AudioCache::new(base_dir.join("audio_cache"));
        let lyrics_service = LyricsService::new(LyricsCache::new(base_dir.join("lyrics_cache")));
        let client = BiliClient::new(session.map(BiliSession::from));
        Self {
            client,
            cache,
            lyrics_service,
        }
    }

    /// Updates or clears the active Bilibili session on the HTTP client.
    pub async fn set_session(
        this: Instance<Self>,
        session: Option<BiliSessionDto>,
    ) -> Result<(), String> {
        let client = this.with(|e| e.client.clone());
        let next = session.map(BiliSession::from);
        background(async move {
            client.set_session(next).await;
        })
        .await
        .map_err(|e| format!("更新会话失败：{e}"))?;
        Ok(())
    }

    /// Generates a new Bilibili QR login session.
    pub async fn generate_qr_login(this: Instance<Self>) -> Result<QrSessionDto, String> {
        let client = this.with(|e| e.client.clone());
        let session = background(async move { client.qr_generate().await })
            .await
            .map_err(|e| format!("后台二维码任务失败：{e}"))?
            .map_err(|e| format_apm_error("获取登录二维码失败", &e))?;
        Ok(session.into())
    }

    /// Polls a previously generated Bilibili QR login session.
    pub async fn poll_qr_login(
        this: Instance<Self>,
        qrcode_key: String,
    ) -> Result<QrPollResultDto, String> {
        let client = this.with(|e| e.client.clone());
        let status = background(async move { client.qr_poll(&qrcode_key).await })
            .await
            .map_err(|e| format!("后台轮询任务失败：{e}"))?
            .map_err(|e| format_apm_error("轮询登录状态失败", &e))?;
        Ok(status.into())
    }

    /// Verifies the current Bilibili session against `/x/web-interface/nav` and returns
    /// the refreshed session with `mid`, `username`, and `face` populated.
    pub async fn verify_session(this: Instance<Self>) -> Result<BiliSessionDto, String> {
        let client = this.with(|e| e.client.clone());
        let updated = background(async move {
            let nav = client.fetch_nav().await?;
            if !nav.is_login || nav.mid == 0 {
                return Err(ApmError::LoginRequired);
            }
            let mut session = client.session().await.unwrap_or_default();
            session.mid = nav.mid;
            session.username = nav.uname;
            session.face = nav.face;
            if session.dede_user_id.is_empty() {
                session.dede_user_id = nav.mid.to_string();
            }
            client.set_session(Some(session.clone())).await;
            Ok(session)
        })
        .await
        .map_err(|e| format!("后台校验登录态失败：{e}"))?
        .map_err(|e| format_apm_error("校验登录态失败", &e))?;
        Ok(updated.into())
    }

    /// Fetches favorite folders created by the logged-in user (resolving `mid` via `nav` if 0).
    pub async fn fetch_created_folders(
        this: Instance<Self>,
        mid: u64,
    ) -> Result<Vec<FavFolderDto>, String> {
        let client = this.with(|e| e.client.clone());
        let folders = background(async move {
            let mut target_mid = mid;
            if target_mid == 0 {
                let nav = client.fetch_nav().await?;
                target_mid = nav.mid;
            }
            if target_mid == 0 {
                return Err(ApmError::LoginRequired);
            }
            client.fetch_created_folders(target_mid).await
        })
        .await
        .map_err(|e| format!("后台同步收藏夹失败：{e}"))?
        .map_err(|e| format_apm_error("同步收藏夹失败", &e))?;
        Ok(folders.into_iter().map(Into::into).collect())
    }

    /// Fetches a single page (`page >= 1`, `ps = 20`) from a Bilibili favorite folder.
    pub async fn fetch_folder_tracks_page(
        this: Instance<Self>,
        media_id: u64,
        page: u32,
    ) -> Result<FolderTrackPageDto, String> {
        let client = this.with(|e| e.client.clone());
        let res = background(async move { client.fetch_folder_tracks_page(media_id, page).await })
            .await
            .map_err(|e| format!("后台加载歌单失败：{e}"))?
            .map_err(|e| format_apm_error("加载收藏夹失败", &e))?;
        Ok(res.into())
    }

    /// Expands all parts of a multi-P Bilibili video into individual tracks.
    pub async fn expand_video_pages(
        this: Instance<Self>,
        bvid: String,
        folder_id: u64,
    ) -> Result<Vec<TrackDto>, String> {
        let client = this.with(|e| e.client.clone());
        let tracks = background(async move { client.fetch_video_pages(&bvid, folder_id).await })
            .await
            .map_err(|e| format!("后台展开多P失败：{e}"))?
            .map_err(|e| format_apm_error("展开多P失败", &e))?;
        Ok(tracks.into_iter().map(Into::into).collect())
    }

    /// Ensures the track's audio stream is cached locally and returns its `file://` URI,
    /// quality label, cache keys, and updated cache stats.
    pub async fn ensure_track_playable(
        this: Instance<Self>,
        track: TrackDto,
    ) -> Result<PlayableTrackDto, String> {
        let (client, cache) = this.with(|e| (e.client.clone(), e.cache.clone()));
        let core_track = Track::from(track);
        let cache_key = AudioCache::cache_key(&core_track.bvid, core_track.cid);

        let (path, uri, quality_label, stats) = background(async move {
            let (path, uri, quality) = cache.ensure_track_playable(&client, &core_track).await?;
            let stats = cache.stats();
            Ok::<_, ApmError>((path, uri, quality, stats))
        })
        .await
        .map_err(|e| format!("后台缓存任务失败：{e}"))?
        .map_err(|e| format_apm_error("音频获取失败", &e))?;

        let stem_key = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(str::to_owned);

        Ok(PlayableTrackDto {
            uri,
            quality_label,
            cache_key,
            stem_key,
            cache_stats: stats.into(),
        })
    }

    /// Returns current disk usage statistics for the local audio cache.
    pub fn get_cache_stats(&self) -> CacheStatsDto {
        self.cache.stats().into()
    }

    /// Returns all cached audio keys (`{bvid}_{cid}`) currently on disk.
    pub fn list_cached_keys(&self) -> Vec<String> {
        self.cache.list_cached_keys().into_iter().collect()
    }

    /// Clears both audio and lyrics disk caches and returns updated stats & remaining keys.
    pub fn clear_cache(&self) -> CacheClearResultDto {
        let audio_res = self.cache.clear();
        let lyrics_res = self.lyrics_service.clear_cache();
        let stats: CacheStatsDto = self.cache.stats().into();

        let (removed_audio_files, audio_error, cached_keys) = match audio_res {
            Ok(n) => (n as u32, None, Vec::new()),
            Err(err) => (
                0,
                Some(err.to_string()),
                self.cache.list_cached_keys().into_iter().collect(),
            ),
        };
        let (removed_lyrics_files, lyrics_error) = match lyrics_res {
            Ok(n) => (n as u32, None),
            Err(err) => (0, Some(err.to_string())),
        };

        CacheClearResultDto {
            removed_audio_files,
            removed_lyrics_files,
            audio_error,
            lyrics_error,
            stats,
            cached_keys,
        }
    }

    /// Resolves (or force-refreshes) synced/plain lyrics for a track.
    pub async fn fetch_lyrics(
        this: Instance<Self>,
        track: TrackDto,
        force_refresh: bool,
    ) -> Result<LyricsFetchResultDto, String> {
        let (client, service) = this.with(|e| (e.client.clone(), e.lyrics_service.clone()));
        let core_track = Track::from(track);
        let maybe_lyrics = background(async move {
            if force_refresh {
                service.refresh(&client, &core_track).await
            } else {
                service.resolve(&client, &core_track).await
            }
        })
        .await
        .map_err(|e| format!("后台歌词任务失败：{e}"))?
        .map_err(|e| format_apm_error("歌词加载失败", &e))?;

        Ok(LyricsFetchResultDto {
            found: maybe_lyrics.is_some(),
            lyrics: maybe_lyrics.map(Into::into),
        })
    }
}
