use crate::bilibili::{BiliClient, pick_subtitle_tracks};
use crate::error::{ApmError, Result};
use crate::lrclib::LrclibClient;
use crate::lyrics::{LyricSource, Lyrics, subtitle_duration_matches};
use crate::lyrics_cache::{LyricsCache, LyricsCacheEntry};
use crate::models::Track;

/// Coordinates local cache, Bilibili CC/AI subtitles, and LRCLIB search.
///
/// Resolution priority:
/// 1. Bilibili manual CC subtitle
/// 2. LRCLIB synced lyrics
/// 3. Bilibili AI subtitle
/// 4. LRCLIB plain text lyrics
#[derive(Clone)]
pub struct LyricsService {
    lrclib: LrclibClient,
    cache: LyricsCache,
}

impl LyricsService {
    pub fn new(cache: LyricsCache) -> Self {
        Self {
            lrclib: LrclibClient::new(),
            cache,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_lrclib(lrclib: LrclibClient, cache: LyricsCache) -> Self {
        Self { lrclib, cache }
    }

    pub fn cache(&self) -> &LyricsCache {
        &self.cache
    }

    pub fn clear_cache(&self) -> Result<usize> {
        self.cache.clear()
    }

    /// Resolves lyrics using local cache first, fetching online only on cache miss.
    ///
    /// When `track.cid == 0`, resolves the real `cid` first so cache keys never drift.
    pub async fn resolve(&self, client: &BiliClient, track: &Track) -> Result<Option<Lyrics>> {
        let resolved_cid = client.resolve_cid(&track.bvid, track.cid).await?;
        match self.cache.get(&track.bvid, resolved_cid) {
            LyricsCacheEntry::Hit(lyrics) => Ok(Some(lyrics)),
            LyricsCacheEntry::NoneMarker => Ok(None),
            LyricsCacheEntry::Miss => self.fetch_and_cache(client, track, resolved_cid).await,
        }
    }

    /// Bypasses local cache and re-fetches lyrics from remote sources.
    pub async fn refresh(&self, client: &BiliClient, track: &Track) -> Result<Option<Lyrics>> {
        let resolved_cid = client.resolve_cid(&track.bvid, track.cid).await?;
        self.fetch_and_cache(client, track, resolved_cid).await
    }

    async fn fetch_and_cache(
        &self,
        client: &BiliClient,
        track: &Track,
        resolved_cid: u64,
    ) -> Result<Option<Lyrics>> {
        // Fetch Bilibili subtitle metadata and LRCLIB search results concurrently,
        // then adjudicate strictly by priority.
        let (bili_res, lrclib_res) = tokio::join!(
            client.fetch_subtitle_tracks(&track.bvid, resolved_cid),
            self.lrclib.search_pair(track),
        );

        let mut remote_err: Option<ApmError> = None;

        let subtitle_tracks = match bili_res {
            Ok(list) => list,
            Err(err) => {
                log::warn!("[lyrics] 获取 B站字幕列表失败 ({}): {err}", track.bvid);
                remote_err = Some(err);
                Vec::new()
            }
        };

        let (lrclib_synced, lrclib_plain) = match lrclib_res {
            Ok(pair) => pair,
            Err(err) => {
                log::warn!("[lyrics] 查询 LRCLIB 失败 ({}): {err}", track.title);
                if remote_err.is_none() {
                    remote_err = Some(err);
                }
                (None, None)
            }
        };

        let (manual_sub, ai_sub) = pick_subtitle_tracks(&subtitle_tracks);

        // 1. Bilibili manual CC subtitle
        if let Some(sub) = manual_sub {
            match client.fetch_subtitle_body(&sub.subtitle_url).await {
                Ok(lines)
                    if !lines.is_empty()
                        && subtitle_duration_matches(&lines, track.duration_secs) =>
                {
                    let lyrics = Lyrics {
                        source: LyricSource::BiliSubtitle {
                            lan: sub.lan.clone(),
                            ai: false,
                        },
                        synced: true,
                        lines,
                        offset_ms: 0,
                    };
                    let _ = self.cache.put(&track.bvid, resolved_cid, &lyrics);
                    return Ok(Some(lyrics));
                }
                Ok(_) => {}
                Err(err) => {
                    log::warn!("[lyrics] 下载 B站 CC 字幕失败 ({}): {err}", sub.lan);
                    if remote_err.is_none() {
                        remote_err = Some(err);
                    }
                }
            }
        }

        // 2. LRCLIB synced lyrics
        if let Some(lyrics) = lrclib_synced {
            let _ = self.cache.put(&track.bvid, resolved_cid, &lyrics);
            return Ok(Some(lyrics));
        }

        // 3. Bilibili AI subtitle
        if let Some(sub) = ai_sub {
            match client.fetch_subtitle_body(&sub.subtitle_url).await {
                Ok(lines)
                    if !lines.is_empty()
                        && subtitle_duration_matches(&lines, track.duration_secs) =>
                {
                    let lyrics = Lyrics {
                        source: LyricSource::BiliSubtitle {
                            lan: sub.lan.clone(),
                            ai: true,
                        },
                        synced: true,
                        lines,
                        offset_ms: 0,
                    };
                    let _ = self.cache.put(&track.bvid, resolved_cid, &lyrics);
                    return Ok(Some(lyrics));
                }
                Ok(_) => {}
                Err(err) => {
                    log::warn!("[lyrics] 下载 B站 AI 字幕失败 ({}): {err}", sub.lan);
                    if remote_err.is_none() {
                        remote_err = Some(err);
                    }
                }
            }
        }

        // 4. LRCLIB plain text lyrics
        if let Some(lyrics) = lrclib_plain {
            let _ = self.cache.put(&track.bvid, resolved_cid, &lyrics);
            return Ok(Some(lyrics));
        }

        // Never poison the 7-day `.none` cache when any upstream source failed with a network/API error.
        if let Some(err) = remote_err {
            return Err(err);
        }

        let _ = self.cache.mark_none(&track.bvid, resolved_cid);
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_track(bvid: &str, cid: u64) -> Track {
        Track {
            id: Track::make_id(bvid, cid),
            bvid: bvid.into(),
            aid: 1,
            cid,
            part_index: 1,
            part_title: String::new(),
            raw_title: "周杰伦 - 晴天".into(),
            title: "周杰伦 - 晴天".into(),
            artist: "UP主".into(),
            duration_secs: 269,
            cover: String::new(),
            folder_id: 1,
            page_count: 1,
        }
    }

    fn spawn_server<F>(max_requests: usize, handler: F) -> String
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
                let reason = if status == 200 { "OK" } else { "Error" };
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
    async fn network_failure_does_not_write_none_marker_and_returns_err() {
        let dir = std::env::temp_dir().join(format!("apm_lyrics_err_{}", fastrand::u64(..)));
        let cache = LyricsCache::new(&dir);

        // Return 500 from both mock Bilibili and mock LRCLIB to simulate outage.
        let bili_base = spawn_server(4, |_| (500, r#"{"code":-500,"message":"err"}"#.into()));
        let lrc_base = spawn_server(4, |_| (500, "server error".into()));

        let bili = BiliClient::with_test_api_base(bili_base);
        let lrclib = LrclibClient::with_test_search_url(format!("{lrc_base}/api/search"));
        let svc = LyricsService::with_lrclib(lrclib, cache.clone());

        let track = sample_track("BV1err", 1001);
        let res = svc.resolve(&bili, &track).await;
        assert!(res.is_err());
        // Must remain Cache Miss (NOT NoneMarker)!
        assert_eq!(cache.get("BV1err", 1001), LyricsCacheEntry::Miss);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn empty_remote_responses_write_none_marker_under_resolved_cid() {
        let dir = std::env::temp_dir().join(format!("apm_lyrics_none_{}", fastrand::u64(..)));
        let cache = LyricsCache::new(&dir);

        let bili_base = spawn_server(6, |path| {
            if path.starts_with("/x/web-interface/view") {
                (
                    200,
                    r#"{"code":0,"message":"0","data":{"bvid":"BV1empty","aid":1,"title":"T","pic":"","pages":[{"cid":4242,"page":1,"part":"P1","duration":269}]}}"#.into(),
                )
            } else if path.starts_with("/x/web-interface/nav") {
                (
                    200,
                    r#"{"code":0,"message":"0","data":{"isLogin":false,"mid":0,"uname":"","face":"","wbi_img":{"img_url":"https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png","sub_url":"https://i0.hdslb.com/bfs/wbi/4932caff0ff746eab6f01bf08b70ac45.png"}}}"#.into(),
                )
            } else {
                (
                    200,
                    r#"{"code":0,"message":"0","data":{"subtitle":{"subtitles":[]}}}"#.into(),
                )
            }
        });
        let lrc_base = spawn_server(6, |_| (200, "[]".into()));

        let bili = BiliClient::with_test_api_base(bili_base);
        let lrclib = LrclibClient::with_test_search_url(format!("{lrc_base}/api/search"));
        let svc = LyricsService::with_lrclib(lrclib, cache.clone());

        let track = sample_track("BV1empty", 0);
        let res = svc.resolve(&bili, &track).await.unwrap();
        assert!(res.is_none());
        assert_eq!(cache.get("BV1empty", 4242), LyricsCacheEntry::NoneMarker);
        assert_eq!(cache.get("BV1empty", 0), LyricsCacheEntry::Miss);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn parallel_fetch_respects_priority_cc_over_lrclib_synced() {
        let dir = std::env::temp_dir().join(format!("apm_lyrics_prio_{}", fastrand::u64(..)));
        let cache = LyricsCache::new(&dir);

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let bili_base = format!("http://{addr}");
        let bili_base_srv = bili_base.clone();

        std::thread::spawn(move || {
            use std::io::{Read, Write};
            for _ in 0..6 {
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
                let body = if path.starts_with("/x/web-interface/nav") {
                    r#"{"code":0,"message":"0","data":{"isLogin":false,"mid":0,"uname":"","face":"","wbi_img":{"img_url":"https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png","sub_url":"https://i0.hdslb.com/bfs/wbi/4932caff0ff746eab6f01bf08b70ac45.png"}}}"#.to_owned()
                } else if path.starts_with("/x/player/wbi/v2") {
                    format!(
                        r#"{{"code":0,"message":"0","data":{{"subtitle":{{"subtitles":[{{"lan":"zh-CN","lan_doc":"中文","subtitle_url":"{bili_base_srv}/sub/cc.json","ai_status":0,"type":0}}]}}}}}}"#
                    )
                } else if path == "/sub/cc.json" {
                    r#"{"body":[{"from":1.0,"to":4.0,"content":"人工CC歌词"}]}"#.to_owned()
                } else {
                    r#"{"code":-404,"message":"not found"}"#.to_owned()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });

        let lrc_base = spawn_server(4, |_| {
            (
                200,
                r#"[{"id":77,"trackName":"晴天","artistName":"周杰伦","duration":269.0,"instrumental":false,"syncedLyrics":"[00:01.00]LRCLIB同步歌词","plainLyrics":"LRCLIB纯文本"}]"#.into(),
            )
        });

        let bili = BiliClient::with_test_api_base(bili_base);
        let lrclib = LrclibClient::with_test_search_url(format!("{lrc_base}/api/search"));
        let svc = LyricsService::with_lrclib(lrclib, cache.clone());

        let track = sample_track("BV1prio", 2020);
        let resolved = svc.resolve(&bili, &track).await.unwrap().unwrap();
        assert_eq!(
            resolved.source,
            LyricSource::BiliSubtitle {
                lan: "zh-CN".into(),
                ai: false
            }
        );
        assert_eq!(resolved.lines[0].text, "人工CC歌词");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
