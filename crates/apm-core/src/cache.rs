use std::path::{Path, PathBuf};

use reqwest::header::{COOKIE, REFERER, USER_AGENT};
use tokio::io::AsyncWriteExt;
use url::Url;

use crate::bilibili::{BILI_REFERER, BILI_USER_AGENT, BiliClient};
use crate::error::{ApmError, Result};
use crate::models::Track;

/// Statistics for the local audio cache directory.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub file_count: usize,
    pub total_bytes: u64,
}

/// Manages cached Bilibili audio files on disk so platform `AudioPlayer`s
/// (Windows Media Foundation, Android MediaPlayer, Linux GStreamer) can play
/// locally with zero Referer/anti-hotlink failures and seamless offline playback
/// in tunnels / underground garages.
#[derive(Debug, Clone)]
pub struct AudioCache {
    root: PathBuf,
}

impl AudioCache {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns an existing non-empty cached audio file for `(bvid, cid)`, if present.
    pub fn cached_path(&self, bvid: &str, cid: u64) -> Option<PathBuf> {
        let stem = sanitize_stem(bvid, cid);
        for ext in ["flac", "m4a", "mp4", "mp3"] {
            let candidate = self.root.join(format!("{stem}.{ext}"));
            if let Ok(meta) = std::fs::metadata(&candidate)
                && meta.is_file()
                && meta.len() > 0
            {
                return Some(candidate);
            }
        }
        None
    }

    /// Ensures the track's audio stream is cached locally and returns its `file://` URI
    /// and quality label.
    pub async fn ensure_track_playable(
        &self,
        client: &BiliClient,
        track: &Track,
    ) -> Result<(PathBuf, String, String)> {
        if let Some(existing) = self.cached_path(&track.bvid, track.cid) {
            let uri = path_to_file_uri(&existing)?;
            let label = if existing.extension().and_then(|e| e.to_str()) == Some("flac") {
                "本地缓存 (FLAC)"
            } else {
                "本地缓存"
            };
            return Ok((existing, uri, label.to_owned()));
        }

        let stream = client.fetch_audio_stream(&track.bvid, track.cid).await?;
        tokio::fs::create_dir_all(&self.root).await?;

        let stem = sanitize_stem(&track.bvid, track.cid);
        let final_path = self.root.join(format!("{stem}.{}", stream.file_ext));
        let part_path = self.root.join(format!("{stem}.{}.part", stream.file_ext));

        let cookie = client
            .session()
            .await
            .map(|s| s.to_cookie_header())
            .unwrap_or_default();

        let mut last_err: Option<ApmError> = None;
        for candidate_url in stream.all_urls() {
            let mut req = client
                .http_client()
                .get(candidate_url)
                .header(REFERER, BILI_REFERER)
                .header(USER_AGENT, BILI_USER_AGENT);
            if !cookie.is_empty() {
                req = req.header(COOKIE, &cookie);
            }

            match req.send().await.and_then(|r| r.error_for_status()) {
                Ok(mut resp) => {
                    let mut file = tokio::fs::File::create(&part_path).await?;
                    let mut written = 0u64;
                    while let Some(chunk) = resp.chunk().await? {
                        file.write_all(&chunk).await?;
                        written += chunk.len() as u64;
                    }
                    file.flush().await?;
                    drop(file);

                    if written == 0 {
                        let _ = tokio::fs::remove_file(&part_path).await;
                        last_err = Some(ApmError::NoAudioStream("下载到的音频流为空".into()));
                        continue;
                    }

                    tokio::fs::rename(&part_path, &final_path).await?;
                    let uri = path_to_file_uri(&final_path)?;
                    return Ok((final_path, uri, stream.quality_label.clone()));
                }
                Err(err) => {
                    last_err = Some(ApmError::Http(err));
                }
            }
        }

        let _ = tokio::fs::remove_file(&part_path).await;
        Err(last_err.unwrap_or_else(|| ApmError::NoAudioStream("所有 CDN 节点均下载失败".into())))
    }

    /// Computes cached file count and total size in bytes.
    pub fn stats(&self) -> CacheStats {
        let mut stats = CacheStats::default();
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return stats;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("part") {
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

    /// Clears all cached audio files.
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
}

fn sanitize_stem(bvid: &str, cid: u64) -> String {
    let clean_bv: String = bvid
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    format!("{clean_bv}_{cid}")
}

/// Converts a local filesystem path into a canonical `file://` URI across Windows & Unix.
pub fn path_to_file_uri(path: &Path) -> Result<String> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    Url::from_file_path(&abs)
        .map(|u| u.to_string())
        .map_err(|_| ApmError::Other(format!("无法将路径转为 file URI: {}", abs.display())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cached_files_and_computes_stats() {
        let dir = std::env::temp_dir().join(format!("apm_cache_test_{}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let cache = AudioCache::new(&dir);

        assert!(cache.cached_path("BV1xx411c7mD", 1001).is_none());
        let file = dir.join("BV1xx411c7mD_1001.m4a");
        std::fs::write(&file, b"fake-m4a-data").unwrap();

        let found = cache.cached_path("BV1xx411c7mD", 1001).unwrap();
        assert_eq!(found, file);
        let uri = path_to_file_uri(&found).unwrap();
        assert!(uri.starts_with("file://"));

        let stats = cache.stats();
        assert_eq!(stats.file_count, 1);
        assert_eq!(stats.total_bytes, 13);

        assert_eq!(cache.clear().unwrap(), 1);
        assert_eq!(cache.stats().file_count, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
