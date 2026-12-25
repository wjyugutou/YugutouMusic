use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use reqwest::header::COOKIE;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, RwLock};
use url::Url;

use crate::error::{ApmError, Result};
pub use crate::http::{BILI_ORIGIN, BILI_REFERER, BILI_USER_AGENT};
use crate::http::{build_bili_api_client, build_bili_media_client};
use crate::lyrics::{LyricLine, from_bili_subtitle};
use crate::models::{
    AudioStream, BiliSession, FavFolder, FolderSource, QrCodeSession, QrPollStatus, Track,
};
use crate::title_clean::clean_song_title;
use crate::wbi;

const DEFAULT_API_BASE: &str = "https://api.bilibili.com";
const DEFAULT_PASSPORT_BASE: &str = "https://passport.bilibili.com";
/// Safety cap for favorite folder pagination (`100 * 20 = 2000` tracks).
pub const MAX_FOLDER_PAGES: u32 = 100;

/// Result of fetching a single page from a Bilibili favorite folder.
#[derive(Debug, Clone)]
pub struct FolderTrackPage {
    pub folder: Option<FavFolder>,
    pub tracks: Vec<Track>,
    pub has_more: bool,
    pub skipped_count: usize,
    pub empty_raw: bool,
}

#[derive(Debug, Clone)]
struct CachedWbiKey {
    mixin_key: String,
    fetched_at: Instant,
}

#[derive(Debug, Clone)]
struct CachedSession {
    session: Arc<BiliSession>,
    cookie_header: Option<Arc<str>>,
}

impl CachedSession {
    fn new(session: BiliSession) -> Self {
        let cookie = session.to_cookie_header();
        let cookie_header = (!cookie.is_empty()).then(|| Arc::<str>::from(cookie));
        Self {
            session: Arc::new(session),
            cookie_header,
        }
    }
}

/// 异步Bilibili Web API客户端，带有会话Cookie、WBI签名、，
/// 例如音频流提取、收藏夹/P分辨率和DASH音频流提取。
#[derive(Clone)]
pub struct BiliClient {
    http: reqwest::Client,
    media_http: reqwest::Client,
    api_base: Arc<str>,
    passport_base: Arc<str>,
    session: Arc<RwLock<Option<CachedSession>>>,
    wbi_key: Arc<RwLock<Option<CachedWbiKey>>>,
    wbi_refresh_lock: Arc<Mutex<()>>,
}

impl Default for BiliClient {
    fn default() -> Self {
        Self::new(None)
    }
}

impl BiliClient {
    pub fn new(session: Option<BiliSession>) -> Self {
        Self::with_bases(session, DEFAULT_API_BASE, DEFAULT_PASSPORT_BASE)
    }

    fn with_bases(
        session: Option<BiliSession>,
        api_base: impl Into<Arc<str>>,
        passport_base: impl Into<Arc<str>>,
    ) -> Self {
        Self {
            http: build_bili_api_client(),
            media_http: build_bili_media_client(),
            api_base: api_base.into(),
            passport_base: passport_base.into(),
            session: Arc::new(RwLock::new(session.map(CachedSession::new))),
            wbi_key: Arc::new(RwLock::new(None)),
            wbi_refresh_lock: Arc::new(Mutex::new(())),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_test_api_base(api_base: impl Into<Arc<str>>) -> Self {
        let base: Arc<str> = api_base.into();
        Self {
            http: crate::http::build_test_bili_api_client(),
            media_http: crate::http::build_test_bili_media_client(),
            api_base: Arc::clone(&base),
            passport_base: base,
            session: Arc::new(RwLock::new(None)),
            wbi_key: Arc::new(RwLock::new(None)),
            wbi_refresh_lock: Arc::new(Mutex::new(())),
        }
    }

    pub fn http_client(&self) -> &reqwest::Client {
        &self.http
    }

    /// Returns the dedicated media streaming HTTP client (no global total timeout).
    pub fn media_http_client(&self) -> &reqwest::Client {
        &self.media_http
    }

    pub async fn set_session(&self, session: Option<BiliSession>) {
        *self.session.write().await = session.map(CachedSession::new);
        self.invalidate_wbi_key().await;
    }

    pub async fn session(&self) -> Option<BiliSession> {
        self.session
            .read()
            .await
            .as_ref()
            .map(|cached| (*cached.session).clone())
    }

    pub(crate) async fn cookie_header(&self) -> Option<Arc<str>> {
        self.session
            .read()
            .await
            .as_ref()
            .and_then(|cached| cached.cookie_header.clone())
    }

    /// Clears the cached WBI mixin key so the next signed request re-fetches `/nav`.
    pub async fn invalidate_wbi_key(&self) {
        *self.wbi_key.write().await = None;
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(&self, url: &str) -> Result<T> {
        let mut req = self.http.get(url);
        if let Some(cookie) = self.cookie_header().await {
            req = req.header(COOKIE, cookie.as_ref());
        }
        let resp = req.send().await?.error_for_status()?;
        let body = resp.text().await?;
        let env: BiliEnvelope<T> = serde_json::from_str(&body)?;
        if env.code != 0 {
            return Err(ApmError::BiliApi {
                code: env.code,
                message: env.message,
            });
        }
        env.data
            .ok_or_else(|| ApmError::Other("B站接口未返回 data 字段".into()))
    }

    /// Executes a WBI-signed GET request, automatically invalidating and refreshing the
    /// WBI mixin key once if Bilibili rejects the signature (`-403` / `-352`).
    async fn get_wbi_json<T: for<'de> Deserialize<'de>>(
        &self,
        endpoint: &str,
        params: &[(&str, String)],
    ) -> Result<T> {
        for attempt in 0..2 {
            let mixin = self.ensure_wbi_key().await?;
            let wts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let query = wbi::sign_query(params, &mixin, wts);
            let url = format!("{endpoint}?{query}");
            match self.get_json::<T>(&url).await {
                Ok(data) => return Ok(data),
                Err(err) if attempt == 0 && err.is_wbi_rejected() => {
                    self.invalidate_wbi_key().await;
                    continue;
                }
                Err(err) => return Err(err),
            }
        }
        unreachable!("loop always returns on attempt 1")
    }

    /// Generates a new Bilibili Web QR login session.
    pub async fn qr_generate(&self) -> Result<QrCodeSession> {
        #[derive(Deserialize)]
        struct QrGenData {
            url: String,
            qrcode_key: String,
        }
        let url = format!("{}/x/passport-login/web/qrcode/generate", self.passport_base);
        let data: QrGenData = self.get_json(&url).await?;
        Ok(QrCodeSession {
            url: data.url,
            qrcode_key: data.qrcode_key,
        })
    }

    /// Polls QR login status and extracts credentials upon confirmation.
    pub async fn qr_poll(&self, qrcode_key: &str) -> Result<QrPollStatus> {
        #[derive(Deserialize)]
        struct PollData {
            code: i64,
            #[serde(default)]
            url: String,
        }
        let url = format!(
            "{}/x/passport-login/web/qrcode/poll?qrcode_key={qrcode_key}",
            self.passport_base
        );
        let resp = self.http.get(&url).send().await?.error_for_status()?;

        // Collect Set-Cookie headers before consuming body.
        let mut cookie_session = BiliSession::default();
        for hv in resp.headers().get_all(reqwest::header::SET_COOKIE) {
            if let Ok(raw) = hv.to_str()
                && let Some(first) = raw.split(';').next()
                && let Some((k, v)) = first.trim().split_once('=')
            {
                match k.trim() {
                    "SESSDATA" => cookie_session.sessdata = v.trim().to_owned(),
                    "bili_jct" => cookie_session.bili_jct = v.trim().to_owned(),
                    "DedeUserID" => {
                        let s = v.trim().to_owned();
                        if let Ok(mid) = s.parse::<u64>() {
                            cookie_session.mid = mid;
                        }
                        cookie_session.dede_user_id = s;
                    }
                    "buvid3" => cookie_session.buvid3 = v.trim().to_owned(),
                    _ => {}
                }
            }
        }

        let body = resp.text().await?;
        let env: BiliEnvelope<PollData> = serde_json::from_str(&body)?;
        if env.code != 0 {
            return Err(ApmError::BiliApi {
                code: env.code,
                message: env.message,
            });
        }
        let data = env
            .data
            .ok_or_else(|| ApmError::Other("扫码轮询未返回数据".into()))?;

        match data.code {
            0 => {
                let mut session = if cookie_session.is_logged_in() {
                    cookie_session
                } else {
                    BiliSession::from_redirect_url(&data.url).unwrap_or_default()
                };
                if !session.is_logged_in() {
                    return Err(ApmError::Other("扫码成功但未能提取 SESSDATA".into()));
                }
                self.set_session(Some(session.clone())).await;
                if let Ok(nav) = self.fetch_nav().await {
                    session.mid = nav.mid;
                    session.username = nav.uname;
                    session.face = nav.face;
                    self.set_session(Some(session.clone())).await;
                }
                Ok(QrPollStatus::Confirmed(session))
            }
            86038 => Ok(QrPollStatus::Expired),
            86090 => Ok(QrPollStatus::Scanned),
            _ => Ok(QrPollStatus::Pending),
        }
    }

    /// Fetches `/x/web-interface/nav`, caches WBI keys, and returns account profile info.
    pub async fn fetch_nav(&self) -> Result<NavInfo> {
        #[derive(Deserialize)]
        struct WbiImg {
            img_url: String,
            sub_url: String,
        }
        #[derive(Deserialize)]
        struct NavData {
            #[serde(default, rename = "isLogin")]
            is_login: bool,
            #[serde(default)]
            mid: u64,
            #[serde(default)]
            uname: String,
            #[serde(default)]
            face: String,
            wbi_img: WbiImg,
        }

        // `/nav` returns code=-101 when logged out, yet STILL provides `data.wbi_img`!
        let url = format!("{}/x/web-interface/nav", self.api_base);
        let mut req = self.http.get(&url);
        if let Some(cookie) = self.cookie_header().await {
            req = req.header(COOKIE, cookie.as_ref());
        }
        let body = req.send().await?.error_for_status()?.text().await?;
        let env: BiliEnvelope<NavData> = serde_json::from_str(&body)?;
        let data = env.data.ok_or_else(|| ApmError::BiliApi {
            code: env.code,
            message: env.message,
        })?;

        let img_key = wbi::extract_key_from_url(&data.wbi_img.img_url);
        let sub_key = wbi::extract_key_from_url(&data.wbi_img.sub_url);
        let mixin = wbi::mixin_key(&img_key, &sub_key);

        *self.wbi_key.write().await = Some(CachedWbiKey {
            mixin_key: mixin.clone(),
            fetched_at: Instant::now(),
        });

        Ok(NavInfo {
            is_login: data.is_login,
            mid: data.mid,
            uname: data.uname,
            face: data.face,
            mixin_key: mixin,
        })
    }

    /// Returns a fresh WBI `mixin_key`, re-fetching if absent or older than 2 hours.
    ///
    /// Uses double-checked locking to coalesce concurrent cold-start refreshes into a single `/nav` call.
    pub async fn ensure_wbi_key(&self) -> Result<String> {
        if let Some(cached) = self.wbi_key.read().await.as_ref()
            && cached.fetched_at.elapsed() < Duration::from_secs(7200)
        {
            return Ok(cached.mixin_key.clone());
        }

        let _refresh_guard = self.wbi_refresh_lock.lock().await;
        if let Some(cached) = self.wbi_key.read().await.as_ref()
            && cached.fetched_at.elapsed() < Duration::from_secs(7200)
        {
            return Ok(cached.mixin_key.clone());
        }

        Ok(self.fetch_nav().await?.mixin_key)
    }

    /// Returns `cid` directly if `cid > 0`, otherwise queries `/x/web-interface/view`
    /// and resolves the first valid part's `cid`.
    pub async fn resolve_cid(&self, bvid: &str, cid: u64) -> Result<u64> {
        if cid > 0 {
            return Ok(cid);
        }
        let pages = self.fetch_video_pages(bvid, 0).await?;
        pages
            .first()
            .map(|p| p.cid)
            .filter(|&c| c > 0)
            .ok_or_else(|| ApmError::NoAudioStream(format!("无法获取 {bvid} 的 cid")))
    }

    /// Fetches all favorite folders created by user `mid`.
    pub async fn fetch_created_folders(&self, mid: u64) -> Result<Vec<FavFolder>> {
        #[derive(Deserialize)]
        struct RawFolder {
            id: u64,
            title: String,
            #[serde(default)]
            media_count: u32,
            #[serde(default)]
            mid: u64,
        }
        #[derive(Deserialize)]
        struct ListData {
            #[serde(default)]
            list: Option<Vec<RawFolder>>,
        }
        let url = format!(
            "{}/x/v3/fav/folder/created/list-all?up_mid={mid}",
            self.api_base
        );
        let data: ListData = self.get_json(&url).await?;
        Ok(data
            .list
            .unwrap_or_default()
            .into_iter()
            .map(|f| FavFolder {
                id: f.id,
                title: f.title,
                media_count: f.media_count,
                cover: String::new(),
                mid: f.mid,
                source: FolderSource::Created,
            })
            .collect())
    }

    /// Fetches favorite folders subscribed/collected by user `mid`.
    pub async fn fetch_collected_folders(&self, mid: u64) -> Result<Vec<FavFolder>> {
        #[derive(Deserialize)]
        struct RawFolder {
            id: u64,
            title: String,
            #[serde(default)]
            media_count: u32,
            #[serde(default)]
            cover: String,
            #[serde(default)]
            mid: u64,
        }
        #[derive(Deserialize)]
        struct ListData {
            #[serde(default)]
            list: Option<Vec<RawFolder>>,
        }
        let url = format!(
            "{}/x/v3/fav/folder/collected/list?up_mid={mid}&pn=1&ps=40&platform=web",
            self.api_base
        );
        let data: ListData = self.get_json(&url).await?;
        Ok(data
            .list
            .unwrap_or_default()
            .into_iter()
            .map(|f| FavFolder {
                id: f.id,
                title: f.title,
                media_count: f.media_count,
                cover: normalize_cover_url(&f.cover),
                mid: f.mid,
                source: FolderSource::Collected,
            })
            .collect())
    }

    /// Fetches a single page (`pn` starting at 1, `ps=20`) from a Bilibili favorite folder.
    /// Works for any public folder even without login, and for private folders when logged in.
    pub async fn fetch_folder_tracks_page(
        &self,
        media_id: u64,
        pn: u32,
    ) -> Result<FolderTrackPage> {
        #[derive(Deserialize)]
        struct Upper {
            #[serde(default)]
            name: String,
        }
        #[derive(Deserialize)]
        struct FolderInfo {
            id: u64,
            title: String,
            #[serde(default)]
            media_count: u32,
            #[serde(default)]
            cover: String,
            #[serde(default)]
            mid: u64,
        }
        #[derive(Deserialize)]
        struct MediaItem {
            id: u64,
            #[serde(default)]
            bvid: String,
            #[serde(default)]
            title: String,
            #[serde(default)]
            cover: String,
            #[serde(default)]
            duration: u64,
            #[serde(default)]
            page: u32,
            #[serde(default)]
            attr: i32,
            #[serde(default)]
            upper: Option<Upper>,
            #[serde(default)]
            ugc: Option<UgcInfo>,
        }
        #[derive(Deserialize)]
        struct UgcInfo {
            #[serde(default)]
            first_cid: u64,
        }
        #[derive(Deserialize)]
        struct ResourceData {
            info: Option<FolderInfo>,
            #[serde(default)]
            medias: Option<Vec<MediaItem>>,
            #[serde(default)]
            has_more: bool,
        }

        let url = format!(
            "{}/x/v3/fav/resource/list?media_id={media_id}&pn={pn}&ps=20&platform=web",
            self.api_base
        );
        let data: ResourceData = self.get_json(&url).await?;

        let folder = data.info.map(|info| FavFolder {
            id: info.id,
            title: info.title,
            media_count: info.media_count,
            cover: normalize_cover_url(&info.cover),
            mid: info.mid,
            source: FolderSource::Imported,
        });

        let mut tracks = Vec::new();
        let mut skipped_count = 0;
        let empty_raw = match data.medias {
            Some(medias) => {
                let is_empty = medias.is_empty();
                for item in medias {
                    // Skip deleted / invalidated entries (`attr == 9` or placeholder title).
                    if item.bvid.is_empty() || item.attr == 9 || item.title == "已失效视频" {
                        skipped_count += 1;
                        continue;
                    }
                    let cid = item.ugc.map(|u| u.first_cid).unwrap_or(0);
                    let artist = item
                        .upper
                        .map(|u| u.name)
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "未知UP主".into());
                    let title = clean_song_title(&item.title);
                    tracks.push(Track {
                        id: Track::make_id(&item.bvid, cid),
                        bvid: item.bvid,
                        aid: item.id,
                        cid,
                        part_index: 1,
                        part_title: String::new(),
                        raw_title: item.title,
                        title,
                        artist,
                        duration_secs: item.duration,
                        cover: normalize_cover_url(&item.cover),
                        folder_id: media_id,
                        page_count: item.page.max(1),
                    });
                }
                is_empty
            }
            None => true,
        };

        Ok(FolderTrackPage {
            folder,
            tracks,
            has_more: data.has_more,
            skipped_count,
            empty_raw,
        })
    }

    /// Fetches folder metadata and paginated tracks from a Bilibili favorite folder (`media_id`).
    /// Works for any public folder even without login, and for private folders when logged in.
    pub async fn fetch_folder_tracks(
        &self,
        media_id: u64,
        max_pages: u32,
    ) -> Result<(FavFolder, Vec<Track>)> {
        let mut folder: Option<FavFolder> = None;
        let mut tracks = Vec::new();
        let page_limit = max_pages.clamp(1, MAX_FOLDER_PAGES);

        for pn in 1..=page_limit {
            let page = self.fetch_folder_tracks_page(media_id, pn).await?;
            if folder.is_none() {
                folder = page.folder;
            }
            tracks.extend(page.tracks);
            if !page.has_more || page.empty_raw {
                break;
            }
        }

        let folder = folder.unwrap_or(FavFolder {
            id: media_id,
            title: format!("收藏夹 {media_id}"),
            media_count: tracks.len() as u32,
            cover: String::new(),
            mid: 0,
            source: FolderSource::Imported,
        });

        Ok((folder, tracks))
    }

    /// Expands a multi-part (multi-P) video into individual playable tracks.
    pub async fn fetch_video_pages(&self, bvid: &str, folder_id: u64) -> Result<Vec<Track>> {
        #[derive(Deserialize)]
        struct Owner {
            #[serde(default)]
            name: String,
        }
        #[derive(Deserialize)]
        struct Page {
            cid: u64,
            page: u32,
            #[serde(default)]
            part: String,
            #[serde(default)]
            duration: u64,
        }
        #[derive(Deserialize)]
        struct ViewData {
            bvid: String,
            aid: u64,
            #[serde(default)]
            title: String,
            #[serde(default)]
            pic: String,
            #[serde(default)]
            owner: Option<Owner>,
            #[serde(default)]
            pages: Vec<Page>,
        }

        let url = format!("{}/x/web-interface/view?bvid={bvid}", self.api_base);
        let data: ViewData = self.get_json(&url).await?;
        let artist = data
            .owner
            .map(|o| o.name)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "未知UP主".into());
        let cover = normalize_cover_url(&data.pic);
        let total = data.pages.len().max(1) as u32;

        Ok(data
            .pages
            .into_iter()
            .map(|p| {
                let raw_title = if total > 1 && !p.part.is_empty() {
                    format!("{} - P{} {}", data.title, p.page, p.part)
                } else {
                    data.title.clone()
                };
                let display_source = if total > 1 && !p.part.is_empty() {
                    p.part.as_str()
                } else {
                    data.title.as_str()
                };
                let cleaned = clean_song_title(display_source);
                Track {
                    id: Track::make_id(&data.bvid, p.cid),
                    bvid: data.bvid.clone(),
                    aid: data.aid,
                    cid: p.cid,
                    part_index: p.page,
                    part_title: p.part,
                    title: cleaned,
                    raw_title,
                    artist: artist.clone(),
                    duration_secs: p.duration,
                    cover: cover.clone(),
                    folder_id,
                    page_count: total,
                }
            })
            .collect())
    }

    /// Resolves the highest-quality DASH audio stream for `(bvid, cid)` via WBI `playurl`.
    /// If `cid == 0`, automatically resolves the first part's `cid` via `/x/web-interface/view`.
    pub async fn fetch_audio_stream(&self, bvid: &str, cid: u64) -> Result<AudioStream> {
        let cid = self.resolve_cid(bvid, cid).await?;
        let endpoint = format!("{}/x/player/wbi/playurl", self.api_base);
        let params = [
            ("bvid", bvid.to_owned()),
            ("cid", cid.to_string()),
            ("qn", "80".into()),
            ("fnval", "4048".into()),
            ("fnver", "0".into()),
            ("fourk", "1".into()),
        ];

        let data: PlayUrlData = self.get_wbi_json(&endpoint, &params).await?;
        let dash = data
            .dash
            .ok_or_else(|| ApmError::NoAudioStream(format!("{bvid}:{cid} 未返回 DASH 音频")))?;

        // Prefer Hi-Res FLAC -> highest bitrate standard DASH audio (30280 / 30232 / 30216) -> Dolby.
        let picked = dash
            .flac
            .and_then(|f| f.audio)
            .or_else(|| {
                dash.audio
                    .unwrap_or_default()
                    .into_iter()
                    .max_by_key(|a| (a.id, a.bandwidth))
            })
            .or_else(|| {
                dash.dolby
                    .and_then(|d| d.audio)
                    .and_then(|v| v.into_iter().next())
            })
            .ok_or_else(|| ApmError::NoAudioStream(format!("{bvid}:{cid} 无可用音频轨道")))?;

        let stream_url = picked.primary_url();
        if stream_url.is_empty() {
            return Err(ApmError::NoAudioStream(format!(
                "{bvid}:{cid} 音频地址为空"
            )));
        }

        let (quality_label, file_ext) = match picked.id {
            30251 => ("Hi-Res FLAC", "flac"),
            30250 => ("杜比全景声", "m4a"),
            30280 => ("192K", "m4a"),
            30232 => ("132K", "m4a"),
            30216 => ("64K", "m4a"),
            _ => ("标准音质", "m4a"),
        };

        Ok(AudioStream {
            url: stream_url,
            backup_urls: picked.fallback_urls(),
            bandwidth: picked.bandwidth,
            mime_type: picked.resolved_mime_type(),
            codecs: picked.codecs,
            quality_id: picked.id,
            quality_label: quality_label.to_owned(),
            file_ext: file_ext.to_owned(),
        })
    }

    /// Fetches available subtitle tracks (manual CC & AI) for `(bvid, cid)` via WBI `player/wbi/v2`.
    /// If `cid == 0`, automatically resolves the first part's `cid` via `/x/web-interface/view`.
    pub async fn fetch_subtitle_tracks(&self, bvid: &str, cid: u64) -> Result<Vec<SubtitleTrack>> {
        let cid = self.resolve_cid(bvid, cid).await?;
        let endpoint = format!("{}/x/player/wbi/v2", self.api_base);
        let params = [("bvid", bvid.to_owned()), ("cid", cid.to_string())];
        let data: PlayerV2Data = self.get_wbi_json(&endpoint, &params).await?;
        Ok(extract_subtitle_tracks(data))
    }

    /// Downloads and parses a Bilibili subtitle JSON document into timed [`LyricLine`] entries.
    pub async fn fetch_subtitle_body(&self, url: &str) -> Result<Vec<LyricLine>> {
        let normalized = normalize_cover_url(url);
        if normalized.is_empty() {
            return Ok(Vec::new());
        }
        let body = self
            .http
            .get(&normalized)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        from_bili_subtitle(&body)
    }
}

/// Metadata for a Bilibili video subtitle track (CC or AI-generated).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub lan: String,
    pub lan_doc: String,
    pub subtitle_url: String,
    pub ai: bool,
}

/// Picks the preferred `(manual_cc, ai_fallback)` subtitle tracks by language priority:
/// `zh-CN` / `zh-Hans` / `zh-Hant` > `ja` > `en` > other.
pub fn pick_subtitle_tracks(
    tracks: &[SubtitleTrack],
) -> (Option<&SubtitleTrack>, Option<&SubtitleTrack>) {
    let manual = tracks
        .iter()
        .filter(|t| !t.ai && !t.subtitle_url.is_empty())
        .min_by_key(|t| subtitle_lang_rank(&t.lan));
    let ai = tracks
        .iter()
        .filter(|t| t.ai && !t.subtitle_url.is_empty())
        .min_by_key(|t| subtitle_lang_rank(&t.lan));
    (manual, ai)
}

fn subtitle_lang_rank(lan: &str) -> u8 {
    let lower = lan.trim().to_ascii_lowercase();
    let base = lower.strip_prefix("ai-").unwrap_or(&lower);
    if base == "zh-cn" {
        0
    } else if base == "zh-hans" {
        1
    } else if matches!(base, "zh-hant" | "zh-tw" | "zh-hk") {
        2
    } else if base == "zh" || base.starts_with("zh-") {
        3
    } else if base == "ja" || base.starts_with("ja-") {
        4
    } else if base == "en" || base.starts_with("en-") {
        5
    } else {
        6
    }
}

#[derive(Deserialize)]
struct PlayerV2Data {
    #[serde(default)]
    subtitle: Option<SubtitleBlock>,
}

#[derive(Deserialize)]
struct SubtitleBlock {
    #[serde(default)]
    subtitles: Option<Vec<RawSubtitleTrack>>,
}

#[derive(Deserialize)]
struct RawSubtitleTrack {
    #[serde(default)]
    lan: String,
    #[serde(default)]
    lan_doc: String,
    #[serde(default)]
    subtitle_url: String,
    #[serde(default)]
    ai_status: Option<i64>,
    #[serde(default)]
    ai_type: Option<i64>,
    #[serde(default, rename = "type")]
    sub_type: Option<i64>,
}

fn extract_subtitle_tracks(data: PlayerV2Data) -> Vec<SubtitleTrack> {
    data.subtitle
        .and_then(|s| s.subtitles)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|raw| {
            let subtitle_url = normalize_cover_url(&raw.subtitle_url);
            if subtitle_url.is_empty() {
                return None;
            }
            let ai = raw.lan.to_ascii_lowercase().starts_with("ai-")
                || raw.sub_type.unwrap_or(0) == 1
                || raw.ai_type.unwrap_or(0) != 0
                || raw.ai_status.unwrap_or(0) == 2;
            Some(SubtitleTrack {
                lan: raw.lan,
                lan_doc: raw.lan_doc,
                subtitle_url,
                ai,
            })
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct NavInfo {
    pub is_login: bool,
    pub mid: u64,
    pub uname: String,
    pub face: String,
    pub mixin_key: String,
}

/// Raw DASH audio entry from Bilibili `playurl`.
/// Bilibili returns BOTH snake_case (`base_url`) and camelCase (`baseUrl`) keys
/// in the same JSON object, so using `serde(alias = ...)` fails with `duplicate field`.
#[derive(Deserialize)]
struct RawAudio {
    id: u32,
    #[serde(default)]
    base_url: Option<String>,
    #[serde(default, rename = "baseUrl")]
    base_url_camel: Option<String>,
    #[serde(default)]
    backup_url: Option<Vec<String>>,
    #[serde(default, rename = "backupUrl")]
    backup_url_camel: Option<Vec<String>>,
    #[serde(default)]
    bandwidth: u64,
    #[serde(default)]
    mime_type: Option<String>,
    #[serde(default, rename = "mimeType")]
    mime_type_camel: Option<String>,
    #[serde(default)]
    codecs: String,
}

impl RawAudio {
    fn primary_url(&self) -> String {
        self.base_url
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| self.base_url_camel.as_deref().filter(|s| !s.is_empty()))
            .unwrap_or_default()
            .to_owned()
    }

    fn fallback_urls(&self) -> Vec<String> {
        self.backup_url
            .as_ref()
            .filter(|v| !v.is_empty())
            .or_else(|| self.backup_url_camel.as_ref().filter(|v| !v.is_empty()))
            .cloned()
            .unwrap_or_default()
    }

    fn resolved_mime_type(&self) -> String {
        self.mime_type
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| self.mime_type_camel.as_deref().filter(|s| !s.is_empty()))
            .unwrap_or_default()
            .to_owned()
    }
}

#[derive(Deserialize)]
struct FlacBlock {
    audio: Option<RawAudio>,
}

#[derive(Deserialize)]
struct DolbyBlock {
    #[serde(default)]
    audio: Option<Vec<RawAudio>>,
}

#[derive(Deserialize)]
struct DashBlock {
    #[serde(default)]
    audio: Option<Vec<RawAudio>>,
    #[serde(default)]
    flac: Option<FlacBlock>,
    #[serde(default)]
    dolby: Option<DolbyBlock>,
}

#[derive(Deserialize)]
struct PlayUrlData {
    dash: Option<DashBlock>,
}

#[derive(Deserialize)]
struct BiliEnvelope<T> {
    code: i64,
    #[serde(default)]
    message: String,
    data: Option<T>,
}

fn normalize_cover_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("http://") {
        if cfg!(test) && (rest.starts_with("127.0.0.1") || rest.starts_with("localhost")) {
            trimmed.to_owned()
        } else {
            format!("https://{rest}")
        }
    } else if trimmed.starts_with("//") {
        format!("https:{trimmed}")
    } else {
        trimmed.to_owned()
    }
}

/// Parses a Bilibili favorite folder `media_id` from raw digits, `ml<id>`,
/// or a Bilibili space/medialist URL.
pub fn parse_fav_media_id(input: &str) -> Result<u64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ApmError::InvalidFolderId("输入为空".into()));
    }
    if let Ok(id) = trimmed.parse::<u64>() {
        return Ok(id);
    }
    if let Some(rest) = trimmed
        .strip_prefix("ml")
        .or_else(|| trimmed.strip_prefix("ML"))
        && let Ok(id) = rest.parse::<u64>()
    {
        return Ok(id);
    }
    if let Ok(url) = Url::parse(trimmed) {
        for (k, v) in url.query_pairs() {
            if matches!(k.as_ref(), "fid" | "media_id")
                && let Ok(id) = v.parse::<u64>()
            {
                return Ok(id);
            }
        }
        if let Some(segments) = url.path_segments() {
            for seg in segments {
                if let Some(rest) = seg.strip_prefix("ml")
                    && let Ok(id) = rest.parse::<u64>()
                {
                    return Ok(id);
                }
            }
        }
    }
    Err(ApmError::InvalidFolderId(trimmed.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_various_fav_folder_inputs() {
        assert_eq!(parse_fav_media_id("12345678").unwrap(), 12345678);
        assert_eq!(parse_fav_media_id("ml987654").unwrap(), 987654);
        assert_eq!(
            parse_fav_media_id("https://space.bilibili.com/42/favlist?fid=55667788&ftype=create")
                .unwrap(),
            55667788
        );
        assert_eq!(
            parse_fav_media_id("https://www.bilibili.com/medialist/detail/ml11223344").unwrap(),
            11223344
        );
        assert!(parse_fav_media_id("not-a-folder").is_err());
    }

    #[test]
    fn normalizes_http_and_protocol_relative_covers() {
        assert_eq!(
            normalize_cover_url("http://i0.hdslb.com/bfs/archive/abc.jpg"),
            "https://i0.hdslb.com/bfs/archive/abc.jpg"
        );
        assert_eq!(
            normalize_cover_url("//i0.hdslb.com/bfs/archive/abc.jpg"),
            "https://i0.hdslb.com/bfs/archive/abc.jpg"
        );
    }

    #[test]
    fn deserializes_playurl_audio_with_both_snake_and_camel_case_fields() {
        let json = r#"{
            "dash": {
                "audio": [
                    {
                        "id": 30280,
                        "baseUrl": "https://cdn.example.com/audio-camel.m4s",
                        "base_url": "https://cdn.example.com/audio-snake.m4s",
                        "backupUrl": ["https://bak1.example.com/camel.m4s"],
                        "backup_url": ["https://bak1.example.com/snake.m4s"],
                        "bandwidth": 192000,
                        "mimeType": "audio/mp4",
                        "mime_type": "audio/mp4",
                        "codecs": "mp4a.40.2"
                    }
                ]
            }
        }"#;
        let parsed: PlayUrlData = serde_json::from_str(json).unwrap();
        let audio = parsed.dash.unwrap().audio.unwrap().pop().unwrap();
        assert_eq!(audio.id, 30280);
        assert_eq!(
            audio.primary_url(),
            "https://cdn.example.com/audio-snake.m4s"
        );
        assert_eq!(
            audio.fallback_urls(),
            vec!["https://bak1.example.com/snake.m4s"]
        );
        assert_eq!(audio.resolved_mime_type(), "audio/mp4");
    }

    #[test]
    fn parses_subtitle_tracks_and_picks_by_language_priority() {
        let json = r#"{
            "subtitle": {
                "subtitles": [
                    {
                        "lan": "en-US",
                        "lan_doc": "英语",
                        "subtitle_url": "//aisubtitle.hdslb.com/bfs/subtitle/en.json",
                        "ai_status": 0,
                        "ai_type": 0,
                        "type": 0
                    },
                    {
                        "lan": "ai-zh",
                        "lan_doc": "中文（自动生成）",
                        "subtitle_url": "//aisubtitle.hdslb.com/bfs/subtitle/ai-zh.json",
                        "ai_status": 2,
                        "ai_type": 1,
                        "type": 1
                    },
                    {
                        "lan": "ja",
                        "lan_doc": "日语",
                        "subtitle_url": "http://aisubtitle.hdslb.com/bfs/subtitle/ja.json",
                        "ai_status": 0,
                        "type": 0
                    },
                    {
                        "lan": "zh-Hant",
                        "lan_doc": "中文（繁体）",
                        "subtitle_url": "//aisubtitle.hdslb.com/bfs/subtitle/zh-hant.json",
                        "ai_status": 0,
                        "type": 0
                    },
                    {
                        "lan": "zh-CN",
                        "lan_doc": "中文（简体）",
                        "subtitle_url": "",
                        "ai_status": 0,
                        "type": 0
                    },
                    {
                        "lan": "ai-en",
                        "lan_doc": "英语（自动生成）",
                        "subtitle_url": "//aisubtitle.hdslb.com/bfs/subtitle/ai-en.json",
                        "ai_status": 2,
                        "type": 1
                    }
                ]
            }
        }"#;
        let data: PlayerV2Data = serde_json::from_str(json).unwrap();
        let tracks = extract_subtitle_tracks(data);
        // Entry with empty subtitle_url is skipped.
        assert_eq!(tracks.len(), 5);

        let (manual, ai) = pick_subtitle_tracks(&tracks);
        let manual = manual.unwrap();
        assert_eq!(manual.lan, "zh-Hant");
        assert_eq!(
            manual.subtitle_url,
            "https://aisubtitle.hdslb.com/bfs/subtitle/zh-hant.json"
        );
        assert!(!manual.ai);

        let ai = ai.unwrap();
        assert_eq!(ai.lan, "ai-zh");
        assert_eq!(
            ai.subtitle_url,
            "https://aisubtitle.hdslb.com/bfs/subtitle/ai-zh.json"
        );
        assert!(ai.ai);

        // Verify ja > en > other when Chinese manual subtitle is absent.
        let non_zh = vec![
            SubtitleTrack {
                lan: "ko".into(),
                lan_doc: "韩语".into(),
                subtitle_url: "https://example.com/ko.json".into(),
                ai: false,
            },
            SubtitleTrack {
                lan: "en".into(),
                lan_doc: "英语".into(),
                subtitle_url: "https://example.com/en.json".into(),
                ai: false,
            },
            SubtitleTrack {
                lan: "ja".into(),
                lan_doc: "日语".into(),
                subtitle_url: "https://example.com/ja.json".into(),
                ai: false,
            },
        ];
        assert_eq!(pick_subtitle_tracks(&non_zh).0.unwrap().lan, "ja");
    }

    fn spawn_mock_http_server<F>(max_requests: usize, handler: F) -> String
    where
        F: Fn(&str) -> (u16, String) + Send + 'static,
    {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for _ in 0..max_requests {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let (status, body) = handler(path);
                let reason = match status {
                    200 => "OK",
                    429 => "Too Many Requests",
                    500 => "Internal Server Error",
                    _ => "Status",
                };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn ensure_wbi_key_coalesces_concurrent_refreshes_and_caches_session_cookie() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let nav_calls = Arc::new(AtomicUsize::new(0));
        let nav_calls_srv = Arc::clone(&nav_calls);
        let base = spawn_mock_http_server(4, move |path| {
            if path.starts_with("/x/web-interface/nav") {
                nav_calls_srv.fetch_add(1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(40));
                (
                    200,
                    r#"{"code":0,"message":"0","data":{"isLogin":true,"mid":42,"uname":"tester","face":"","wbi_img":{"img_url":"https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png","sub_url":"https://i0.hdslb.com/bfs/wbi/4932caff0ff746eab6f01bf08b70ac45.png"}}}"#.to_owned(),
                )
            } else {
                (404, r#"{"code":-404,"message":"not found"}"#.to_owned())
            }
        });

        let client = BiliClient::with_test_api_base(base);
        let sess = BiliSession {
            sessdata: "abc".into(),
            bili_jct: "def".into(),
            dede_user_id: "42".into(),
            ..Default::default()
        };
        client.set_session(Some(sess.clone())).await;
        assert_eq!(client.session().await.as_ref(), Some(&sess));
        assert_eq!(
            client.cookie_header().await.as_deref(),
            Some("SESSDATA=abc; bili_jct=def; DedeUserID=42")
        );

        let (r1, r2, r3, r4) = tokio::join!(
            client.ensure_wbi_key(),
            client.ensure_wbi_key(),
            client.ensure_wbi_key(),
            client.ensure_wbi_key(),
        );
        let k1 = r1.unwrap();
        assert_eq!(k1, r2.unwrap());
        assert_eq!(k1, r3.unwrap());
        assert_eq!(k1, r4.unwrap());
        assert_eq!(nav_calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn wbi_rejection_invalidates_key_and_retries_once_and_resolves_cid() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let nav_calls = Arc::new(AtomicUsize::new(0));
        let playurl_calls = Arc::new(AtomicUsize::new(0));
        let view_calls = Arc::new(AtomicUsize::new(0));
        let nav_c = Arc::clone(&nav_calls);
        let play_c = Arc::clone(&playurl_calls);
        let view_c = Arc::clone(&view_calls);

        let base = spawn_mock_http_server(6, move |path| {
            if path.starts_with("/x/web-interface/view") {
                view_c.fetch_add(1, Ordering::SeqCst);
                (
                    200,
                    r#"{"code":0,"message":"0","data":{"bvid":"BV1retry","aid":10,"title":"T","pic":"","pages":[{"cid":7788,"page":1,"part":"P1","duration":120}]}}"#.to_owned(),
                )
            } else if path.starts_with("/x/web-interface/nav") {
                nav_c.fetch_add(1, Ordering::SeqCst);
                (
                    200,
                    r#"{"code":0,"message":"0","data":{"isLogin":false,"mid":0,"uname":"","face":"","wbi_img":{"img_url":"https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png","sub_url":"https://i0.hdslb.com/bfs/wbi/4932caff0ff746eab6f01bf08b70ac45.png"}}}"#.to_owned(),
                )
            } else if path.starts_with("/x/player/wbi/playurl") {
                let n = play_c.fetch_add(1, Ordering::SeqCst);
                if n == 0 {
                    (
                        200,
                        r#"{"code":-352,"message":"风控校验失败","data":null}"#.to_owned(),
                    )
                } else {
                    (
                        200,
                        r#"{"code":0,"message":"0","data":{"dash":{"audio":[{"id":30280,"base_url":"https://cdn.example/ok.m4s","bandwidth":192000,"mime_type":"audio/mp4","codecs":"mp4a.40.2"}]}}}"#.to_owned(),
                    )
                }
            } else {
                (404, r#"{"code":-404,"message":"not found"}"#.to_owned())
            }
        });

        let client = BiliClient::with_test_api_base(base);
        // `cid > 0` returns immediately without hitting `/view`.
        assert_eq!(client.resolve_cid("BV1retry", 555).await.unwrap(), 555);
        assert_eq!(view_calls.load(Ordering::SeqCst), 0);

        // `cid == 0` resolves via `/view`, then `playurl` retries once after `-352`.
        let stream = client.fetch_audio_stream("BV1retry", 0).await.unwrap();
        assert_eq!(stream.quality_id, 30280);
        assert_eq!(view_calls.load(Ordering::SeqCst), 1);
        assert_eq!(nav_calls.load(Ordering::SeqCst), 2);
        assert_eq!(playurl_calls.load(Ordering::SeqCst), 2);
    }
}
