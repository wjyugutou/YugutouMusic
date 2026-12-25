use serde::{Deserialize, Serialize};
use url::Url;

/// Logged-in Bilibili web session credentials.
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

    /// Formats a valid `Cookie` header value for Bilibili API requests.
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

    /// Parses either a raw browser `Cookie` string (`SESSDATA=...; bili_jct=...`)
    /// or a bare `SESSDATA` value pasted by the user.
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

    /// Extracts credentials from a QR login callback URL if present.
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

/// A Bilibili favorite folder (`media_id`).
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

/// A playable audio track derived from a Bilibili video or a specific video part (multi-P).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// Stable track ID: `"{bvid}:{cid}"` when `cid > 0`, otherwise `"{bvid}"`.
    pub id: String,
    pub bvid: String,
    pub aid: u64,
    pub cid: u64,
    pub part_index: u32,
    #[serde(default)]
    pub part_title: String,
    pub raw_title: String,
    /// Cleaned display song title (APM style).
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

/// Resolved audio stream candidate from Bilibili `playurl`.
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

/// QR login session generated by Bilibili passport API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrCodeSession {
    pub url: String,
    pub qrcode_key: String,
}

impl QrCodeSession {
    /// Constructs a Bilibili mobile App deep-link (`bilibili://browser?url=...`)
    /// so mobile devices can open the login confirmation page directly in the Bilibili App.
    pub fn bilibili_app_url(&self) -> String {
        let mut link =
            Url::parse("bilibili://browser").expect("static bilibili://browser URL is valid");
        link.query_pairs_mut().append_pair("url", &self.url);
        link.into()
    }
}

/// Polling result for a Bilibili QR login session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrPollStatus {
    Pending,
    Scanned,
    Expired,
    Confirmed(BiliSession),
}

/// Playback loop / shuffle mode.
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
