use crate::bilibili::{BiliClient, pick_subtitle_tracks};
use crate::error::Result;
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

    pub fn cache(&self) -> &LyricsCache {
        &self.cache
    }

    pub fn clear_cache(&self) -> Result<usize> {
        self.cache.clear()
    }

    /// Resolves lyrics using local cache first, fetching online only on cache miss.
    pub async fn resolve(&self, client: &BiliClient, track: &Track) -> Result<Option<Lyrics>> {
        match self.cache.get(&track.bvid, track.cid) {
            LyricsCacheEntry::Hit(lyrics) => Ok(Some(lyrics)),
            LyricsCacheEntry::NoneMarker => Ok(None),
            LyricsCacheEntry::Miss => self.fetch_and_cache(client, track).await,
        }
    }

    /// Bypasses local cache and re-fetches lyrics from remote sources.
    pub async fn refresh(&self, client: &BiliClient, track: &Track) -> Result<Option<Lyrics>> {
        self.fetch_and_cache(client, track).await
    }

    async fn fetch_and_cache(&self, client: &BiliClient, track: &Track) -> Result<Option<Lyrics>> {
        let subtitle_tracks = match client.fetch_subtitle_tracks(&track.bvid, track.cid).await {
            Ok(list) => list,
            Err(err) => {
                eprintln!("[lyrics] 获取 B站字幕列表失败 ({}): {err}", track.bvid);
                Vec::new()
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
                    let _ = self.cache.put(&track.bvid, track.cid, &lyrics);
                    return Ok(Some(lyrics));
                }
                Ok(_) => {}
                Err(err) => {
                    eprintln!("[lyrics] 下载 B站 CC 字幕失败 ({}): {err}", sub.lan);
                }
            }
        }

        // Query LRCLIB once so plain-text fallback stays available after AI subtitle check.
        let (lrclib_synced, lrclib_plain) = match self.lrclib.search_pair(track).await {
            Ok(pair) => pair,
            Err(err) => {
                eprintln!("[lyrics] 查询 LRCLIB 失败 ({}): {err}", track.title);
                (None, None)
            }
        };

        // 2. LRCLIB synced lyrics
        if let Some(lyrics) = lrclib_synced {
            let _ = self.cache.put(&track.bvid, track.cid, &lyrics);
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
                    let _ = self.cache.put(&track.bvid, track.cid, &lyrics);
                    return Ok(Some(lyrics));
                }
                Ok(_) => {}
                Err(err) => {
                    eprintln!("[lyrics] 下载 B站 AI 字幕失败 ({}): {err}", sub.lan);
                }
            }
        }

        // 4. LRCLIB plain text lyrics
        if let Some(lyrics) = lrclib_plain {
            let _ = self.cache.put(&track.bvid, track.cid, &lyrics);
            return Ok(Some(lyrics));
        }

        let _ = self.cache.mark_none(&track.bvid, track.cid);
        Ok(None)
    }
}
