use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::cache::{CacheStats, sanitize_stem};
use crate::error::Result;
use crate::lyrics::Lyrics;

/// 负向 `.none` 缓存标记的默认有效期（7 天）。
pub(crate) const NONE_TTL_SECS: u64 = 7 * 24 * 60 * 60;

/// 在本地歌词缓存中查询曲目的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LyricsCacheEntry {
    Hit(Lyrics),
    NoneMarker,
    Miss,
}

struct TempFileGuard {
    path: PathBuf,
    active: bool,
}

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, active: true }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn disarm(&mut self) {
        self.active = false;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// 用于存储已解析歌词和带过期时间的 `.none` 负向标记的磁盘 JSON 缓存。
///
/// `root` 目录结构：
/// - `{bvid}_{cid}.json` — 序列化后的 [`Lyrics`]
/// - `{bvid}_{cid}.none` — 未找到歌词时的 Unix 时间戳（秒）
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

    fn unique_tmp_path(&self, bvid: &str, cid: u64, ext: &str) -> PathBuf {
        let stem = sanitize_stem(bvid, cid);
        let nonce = fastrand::u64(..);
        self.root.join(format!("{stem}.{ext}.{nonce:016x}.tmp"))
    }

    /// 按当前系统时间读取缓存的歌词条目。
    pub(crate) fn get(&self, bvid: &str, cid: u64) -> LyricsCacheEntry {
        self.get_at(bvid, cid, now_unix_secs())
    }

    /// 按指定时间 `now_secs`（Unix 时间戳秒数）读取缓存的歌词条目。
    pub(crate) fn get_at(&self, bvid: &str, cid: u64, now_secs: u64) -> LyricsCacheEntry {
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

    /// 将已解析的歌词持久化为 JSON，并清除过期的 `.none` 标记。
    pub fn put(&self, bvid: &str, cid: u64, lyrics: &Lyrics) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        let final_path = self.json_path(bvid, cid);
        let mut tmp_guard = TempFileGuard::new(self.unique_tmp_path(bvid, cid, "json"));
        let payload = serde_json::to_string_pretty(lyrics)?;
        std::fs::write(tmp_guard.path(), payload)?;
        std::fs::rename(tmp_guard.path(), &final_path)?;
        tmp_guard.disarm();
        let _ = std::fs::remove_file(self.none_path(bvid, cid));
        Ok(())
    }

    /// 写入带当前时间戳的负向 `.none` 标记。
    pub fn mark_none(&self, bvid: &str, cid: u64) -> Result<()> {
        self.mark_none_at(bvid, cid, now_unix_secs())
    }

    /// 写入带指定时间戳 `ts_secs`（Unix 时间戳秒数）的负向 `.none` 标记。
    pub fn mark_none_at(&self, bvid: &str, cid: u64, ts_secs: u64) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        let none_path = self.none_path(bvid, cid);
        let mut tmp_guard = TempFileGuard::new(self.unique_tmp_path(bvid, cid, "none"));
        std::fs::write(tmp_guard.path(), ts_secs.to_string())?;
        std::fs::rename(tmp_guard.path(), &none_path)?;
        tmp_guard.disarm();
        let _ = std::fs::remove_file(self.json_path(bvid, cid));
        Ok(())
    }

    /// 删除所有缓存的歌词文件（`.json` 和 `.none`），并返回删除数量。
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

    /// 统计磁盘上缓存的文件数量与总字节数。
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

        // 在 t = 1_000 处标记为无歌词，覆盖已有 json 缓存。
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

    #[test]
    fn temp_file_guard_cleans_up_on_drop_and_uses_unique_names() {
        let dir =
            std::env::temp_dir().join(format!("apm_lyrics_tmp_guard_{}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let cache = LyricsCache::new(&dir);

        let p1 = cache.unique_tmp_path("BV1abc", 101, "json");
        let p2 = cache.unique_tmp_path("BV1abc", 101, "json");
        assert_ne!(p1, p2);
        assert_eq!(p1.extension().and_then(|e| e.to_str()), Some("tmp"));

        {
            let guard = TempFileGuard::new(p1.clone());
            std::fs::write(guard.path(), b"partial").unwrap();
            assert!(p1.exists());
        }
        assert!(!p1.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
