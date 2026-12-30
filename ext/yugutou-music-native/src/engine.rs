//! 将 `BiliClient`、`AudioCache` 和 `LyricsService` 桥接到 TSX 的 `#[class] MusicEngine`。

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

/// 持有可克隆的 `BiliClient`、`AudioCache` 和 `LyricsService` 句柄的有状态原生引擎。
#[class]
pub struct MusicEngine {
    client: BiliClient,
    cache: AudioCache,
    lyrics_service: LyricsService,
}

#[class]
impl MusicEngine {
    /// 使用 `data_dir`（来自 `process.dataDir`）初始化 `audio_cache` 与 `lyrics_cache` 引擎。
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

    /// 更新或清除 HTTP 客户端上当前的 Bilibili 会话。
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

    /// 生成新的 Bilibili 扫码登录会话。
    pub async fn generate_qr_login(this: Instance<Self>) -> Result<QrSessionDto, String> {
        let client = this.with(|e| e.client.clone());
        let session = background(async move { client.qr_generate().await })
            .await
            .map_err(|e| format!("后台二维码任务失败：{e}"))?
            .map_err(|e| format_apm_error("获取登录二维码失败", &e))?;
        Ok(session.into())
    }

    /// 轮询先前生成的 Bilibili 扫码登录会话状态。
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

    /// 通过 `/x/web-interface/nav` 校验当前 Bilibili 会话，
    /// 并返回已填充 `mid`、`username` 和 `face` 的最新会话。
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

    /// 拉取当前登录用户创建的收藏夹（`mid` 为 0 时通过 `nav` 解析）。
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

    /// 拉取 Bilibili 收藏夹的单页内容（`page >= 1`，`ps = 20`）。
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

    /// 将 Bilibili 多 P 视频的所有分 P 展开为独立曲目。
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

    /// 确保曲目音频流已缓存至本地，并返回其 `file://` URI、
    /// 音质标签、缓存键及更新后的缓存统计。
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

    /// 返回本地音频缓存当前的磁盘占用统计。
    pub fn get_cache_stats(&self) -> CacheStatsDto {
        self.cache.stats().into()
    }

    /// 返回当前磁盘上所有已缓存的音频键（`{bvid}_{cid}`）。
    pub fn list_cached_keys(&self) -> Vec<String> {
        self.cache.list_cached_keys().into_iter().collect()
    }

    /// 清空本地音频与歌词磁盘缓存，并返回更新后的统计与剩余键列表。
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

    /// 解析（或强制刷新）曲目的同步或纯文本歌词。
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
