use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::cache::{CacheStats, sanitize_stem};
use crate::error::Result;
use crate::lyrics::Lyrics;

/// Default TTL for negative `.none` cache markers (7 days).
pub const NONE_TTL_SECS: u64 = 7 * 24 * 60 * 60;

/// Result of looking up a track in the local lyrics cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LyricsCacheEntry {
    Hit(Lyrics),
    NoneMarker,
    Miss,
}

/// On-disk JSON cache for resolved lyrics and expiring `.none` negative markers.
///
/// Layout inside `root`:
/// - `{bvid}_{cid}.json` — serialized [`Lyrics`]
/// - `{bvid}_{cid}.none` — Unix timestamp seconds when no lyrics were found
#[derive(Debug, Clone)]
pub struct LyricsCache {
    root: PathBuf,
    none_ttl: Duration,
}

impl LyricsCache {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::with_none_ttl(root, Duration::from_secs(NONE_TTL_SECS))
    }

    pub fn with_none_ttl(root: impl Into<PathBuf>, none_ttl: Duration) -> Self {
        Self {
            root: root.into(),
            none_ttl,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn json_path(&self, bvid: &str, cid: u64) -> PathBuf {
        self.root.join(format!("{}.json", sanitize_stem(bvid, cid)))
    }

    fn none_path(&self, bvid: &str, cid: u64) -> PathBuf {
        self.root.join(format!("{}.none", sanitize_stem(bvid, cid)))
    }

    /// Reads a cached lyrics entry using the current wall-clock time.
    pub fn get(&self, bvid: &str, cid: u64) -> LyricsCacheEntry {
        self.get_at(bvid, cid, now_unix_secs())
    }

    /// Reads a cached lyrics entry evaluated at `now_secs` (Unix epoch seconds).
    pub fn get_at(&self, bvid: &str, cid: u64, now_secs: u64) -> LyricsCacheEntry {
        let json_path = self.json_path(bvid, cid);
        if let Ok(raw) = std::fs::read_to_string(&json_path)
            && let Ok(lyrics) = serde_json::from_str::<Lyrics>(&raw)
        {
            return LyricsCacheEntry::Hit(lyrics);
        }

        let none_path = self.none_path(bvid, cid);
        if let Ok(raw) = std::fs::read_to_string(&none_path) {
            if let Ok(saved_at) = raw.trim().parse::<u64>()
                && now_secs.saturating_sub(saved_at) < self.none_ttl.as_secs()
            {
                return LyricsCacheEntry::NoneMarker;
            }
            let _ = std::fs::remove_file(&none_path);
        }

        LyricsCacheEntry::Miss
    }

    /// Persists resolved lyrics as JSON and clears any stale `.none` marker.
    pub fn put(&self, bvid: &str, cid: u64, lyrics: &Lyrics) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        let final_path = self.json_path(bvid, cid);
        let tmp_path = final_path.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(lyrics)?;
        std::fs::write(&tmp_path, payload)?;
        std::fs::rename(&tmp_path, &final_path)?;
        let _ = std::fs::remove_file(self.none_path(bvid, cid));
        Ok(())
    }

    /// Writes a negative `.none` marker stamped with the current time.
    pub fn mark_none(&self, bvid: &str, cid: u64) -> Result<()> {
        self.mark_none_at(bvid, cid, now_unix_secs())
    }

    /// Writes a negative `.none` marker stamped with `ts_secs` (Unix epoch seconds).
    pub fn mark_none_at(&self, bvid: &str, cid: u64, ts_secs: u64) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        let none_path = self.none_path(bvid, cid);
        let tmp_path = none_path.with_extension("none.tmp");
        std::fs::write(&tmp_path, ts_secs.to_string())?;
        std::fs::rename(&tmp_path, &none_path)?;
        let _ = std::fs::remove_file(self.json_path(bvid, cid));
        Ok(())
    }

    /// Removes all cached lyrics files (`.json` and `.none`) and returns the number deleted.
    pub fn clear(&self) -> Result<usize> {
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return Ok(0);
        };
        let mut removed = 0;
        for entry in entries.flatten() {
            if entry.path().is_file() && std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Computes cached file count and total bytes on disk.
    pub fn stats(&self) -> CacheStats {
        let mut stats = CacheStats::default();
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return stats;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("tmp") {
                continue;
            }
            if let Ok(meta) = entry.metadata()
                && meta.is_file()
            {
                stats.file_count += 1;
                stats.total_bytes += meta.len();
            }
        }
        stats
    }
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::{LyricLine, LyricSource};

    #[test]
    fn cache_roundtrip_and_none_expiry() {
        let dir = std::env::temp_dir().join(format!("apm_lyrics_cache_test_{}", fastrand::u64(..)));
        let cache = LyricsCache::new(&dir);

        assert_eq!(cache.get_at("BV1abc", 101, 1_000), LyricsCacheEntry::Miss);

        let sample = Lyrics {
            source: LyricSource::BiliSubtitle {
                lan: "zh-CN".into(),
                ai: false,
            },
            synced: true,
            lines: vec![LyricLine {
                start_ms: 1_200,
                end_ms: Some(4_500),
                text: "测试歌词".into(),
            }],
            offset_ms: 0,
        };
        cache.put("BV1abc", 101, &sample).unwrap();
        assert_eq!(
            cache.get_at("BV1abc", 101, 1_000),
            LyricsCacheEntry::Hit(sample)
        );
        assert_eq!(cache.stats().file_count, 1);

        // Mark as none at t = 1_000 -> replaces json cache.
        cache.mark_none_at("BV1abc", 101, 1_000).unwrap();
        assert_eq!(
            cache.get_at("BV1abc", 101, 1_000 + NONE_TTL_SECS - 1),
            LyricsCacheEntry::NoneMarker
        );
        assert_eq!(
            cache.get_at("BV1abc", 101, 1_000 + NONE_TTL_SECS),
            LyricsCacheEntry::Miss
        );
        assert_eq!(cache.stats().file_count, 0);

        cache.mark_none_at("BV1def", 202, 2_000).unwrap();
        assert_eq!(cache.clear().unwrap(), 1);
        assert_eq!(cache.stats().file_count, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
