use serde::{Deserialize, Serialize};
use url::Url;

/// 已登录的 Bilibili 网页会话凭据。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BiliSession {
    pub sessdata: String,
    pub bili_jct: String,
    pub dede_user_id: String,
    #[serde(default)]
    pub buvid3: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub mid: u64,
    #[serde(default)]
    pub face: String,
}

impl BiliSession {
    pub fn is_logged_in(&self) -> bool {
        !self.sessdata.trim().is_empty()
    }

    /// 格式化用于 Bilibili API 请求的有效 `Cookie` 请求头值。
    pub fn to_cookie_header(&self) -> String {
        let mut parts = Vec::new();
        if !self.sessdata.is_empty() {
            parts.push(format!("SESSDATA={}", self.sessdata));
        }
        if !self.bili_jct.is_empty() {
            parts.push(format!("bili_jct={}", self.bili_jct));
        }
        if !self.dede_user_id.is_empty() {
            parts.push(format!("DedeUserID={}", self.dede_user_id));
        }
        if !self.buvid3.is_empty() {
            parts.push(format!("buvid3={}", self.buvid3));
        }
        parts.join("; ")
    }

    /// 解析原始浏览器 `Cookie` 字符串（`SESSDATA=...; bili_jct=...`）
    /// 或用户粘贴的纯 `SESSDATA` 值。
    pub fn from_cookie_input(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut session = Self::default();
        if !trimmed.contains('=') {
            session.sessdata = trimmed.to_owned();
            return Some(session);
        }
        for pair in trimmed.split(';') {
            let Some((k, v)) = pair.trim().split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            if key.eq_ignore_ascii_case("SESSDATA") {
                session.sessdata = val.to_owned();
            } else if key.eq_ignore_ascii_case("bili_jct") {
                session.bili_jct = val.to_owned();
            } else if key.eq_ignore_ascii_case("DedeUserID") {
                session.dede_user_id = val.to_owned();
                if let Ok(mid) = val.parse::<u64>() {
                    session.mid = mid;
                }
            } else if key.eq_ignore_ascii_case("buvid3") {
                session.buvid3 = val.to_owned();
            }
        }
        session.is_logged_in().then_some(session)
    }

    /// 从扫码登录回调 URL 中提取凭据（如果存在）。
    pub fn from_redirect_url(raw_url: &str) -> Option<Self> {
        let parsed = Url::parse(raw_url).ok()?;
        let mut session = Self::default();
        for (k, v) in parsed.query_pairs() {
            match k.as_ref() {
                "SESSDATA" => session.sessdata = v.into_owned(),
                "bili_jct" => session.bili_jct = v.into_owned(),
                "DedeUserID" => {
                    let s = v.into_owned();
                    if let Ok(mid) = s.parse::<u64>() {
                        session.mid = mid;
                    }
                    session.dede_user_id = s;
                }
                _ => {}
            }
        }
        session.is_logged_in().then_some(session)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FolderSource {
    Created,
    Collected,
    Imported,
}

/// Bilibili 收藏夹（`media_id`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavFolder {
    pub id: u64,
    pub title: String,
    pub media_count: u32,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub mid: u64,
    pub source: FolderSource,
}

/// 源自 Bilibili 视频或其指定分 P（多 P）的可播放音频曲目。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// 稳定的曲目 ID：当 `cid > 0` 时为 `"{bvid}:{cid}"`，否则为 `"{bvid}"`。
    pub id: String,
    pub bvid: String,
    pub aid: u64,
    pub cid: u64,
    pub part_index: u32,
    #[serde(default)]
    pub part_title: String,
    pub raw_title: String,
    /// 清理后的展示歌曲标题（APM 风格）。
    pub title: String,
    pub artist: String,
    pub duration_secs: u64,
    #[serde(default)]
    pub cover: String,
    pub folder_id: u64,
    pub page_count: u32,
}

impl Track {
    pub fn make_id(bvid: &str, cid: u64) -> String {
        if cid > 0 {
            format!("{bvid}:{cid}")
        } else {
            bvid.to_owned()
        }
    }

    pub fn display_title(&self, clean: bool) -> &str {
        if clean && !self.title.is_empty() {
            &self.title
        } else {
            &self.raw_title
        }
    }
}

/// 从 Bilibili `playurl` 解析出的候选音频流。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioStream {
    pub url: String,
    pub backup_urls: Vec<String>,
    pub bandwidth: u64,
    pub mime_type: String,
    pub codecs: String,
    pub quality_id: u32,
    pub quality_label: String,
    pub file_ext: String,
}

impl AudioStream {
    pub fn all_urls(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.url.as_str()).chain(self.backup_urls.iter().map(String::as_str))
    }
}

/// 由 Bilibili passport API 生成的扫码登录会话。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrCodeSession {
    pub url: String,
    pub qrcode_key: String,
}

impl QrCodeSession {
    /// 构造 Bilibili 移动客户端深链（`bilibili://browser?url=...`），
    /// 以便移动设备直接在 Bilibili App 中打开登录确认页。
    pub fn bilibili_app_url(&self) -> String {
        let mut link =
            Url::parse("bilibili://browser").expect("static bilibili://browser URL is valid");
        link.query_pairs_mut().append_pair("url", &self.url);
        link.into()
    }
}

/// Bilibili 扫码登录会话的轮询结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrPollStatus {
    Pending,
    Scanned,
    Expired,
    Confirmed(BiliSession),
}

/// 播放循环与随机模式。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayMode {
    #[default]
    LoopAll,
    Sequential,
    LoopOne,
    Shuffle,
}

impl PlayMode {
    pub const fn next(self) -> Self {
        match self {
            Self::LoopAll => Self::Shuffle,
            Self::Shuffle => Self::LoopOne,
            Self::LoopOne => Self::Sequential,
            Self::Sequential => Self::LoopAll,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cookie_string() {
        let sess = BiliSession::from_cookie_input(
            "buvid3=abc; SESSDATA=secret123; bili_jct=csrf; DedeUserID=42",
        )
        .unwrap();
        assert_eq!(sess.sessdata, "secret123");
        assert_eq!(sess.bili_jct, "csrf");
        assert_eq!(sess.mid, 42);
    }

    #[test]
    fn builds_bilibili_app_deep_link_with_encoded_qr_url() {
        let qr = QrCodeSession {
            url: "https://passport.bilibili.com/h5-app/passport/login/scan?navhide=1&qrcode_key=abc123".into(),
            qrcode_key: "abc123".into(),
        };
        let app_url = qr.bilibili_app_url();
        assert!(app_url.starts_with("bilibili://browser?url="));
        let parsed = Url::parse(&app_url).unwrap();
        let inner = parsed
            .query_pairs()
            .find(|(k, _)| k == "url")
            .map(|(_, v)| v.into_owned())
            .unwrap();
        assert_eq!(inner, qr.url);
    }
}
