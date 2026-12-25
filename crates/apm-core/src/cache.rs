use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use reqwest::header::COOKIE;
use tokio::io::AsyncWriteExt;
use tokio::sync::Notify;
use url::Url;

use crate::bilibili::BiliClient;
use crate::error::{ApmError, Result};
use crate::http::MEDIA_CHUNK_IDLE_TIMEOUT;
use crate::models::Track;

/// Default maximum disk budget for cached audio files (2 GiB).
pub const DEFAULT_MAX_CACHE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

const AUDIO_EXTENSIONS: &[&str] = &["flac", "m4a", "mp4", "mp3"];

/// Statistics for the local audio cache directory.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub file_count: usize,
    pub total_bytes: u64,
}

struct PartFileGuard {
    path: PathBuf,
    active: bool,
}

impl PartFileGuard {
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

impl Drop for PartFileGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

struct InFlightGuard {
    map: Arc<Mutex<HashMap<String, Arc<Notify>>>>,
    key: String,
    notify: Arc<Notify>,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&self.key);
        self.notify.notify_waiters();
    }
}

/// 管理磁盘上缓存的Bilibili音频文件，因此平台为“AudioPlayer”
/// （Windows Media Foundation、Android MediaPlayer、Linux GStreamer）可以播放
/// 本地零Referer/anti-hotlink故障和无缝离线播放
/// 隧道/地下车库。
#[derive(Debug, Clone)]
pub struct AudioCache {
    root: PathBuf,
    max_bytes: Option<u64>,
    in_flight: Arc<Mutex<HashMap<String, Arc<Notify>>>>,
}

impl AudioCache {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::with_max_bytes(root, Some(DEFAULT_MAX_CACHE_BYTES))
    }

    pub fn with_max_bytes(root: impl Into<PathBuf>, max_bytes: Option<u64>) -> Self {
        Self {
            root: root.into(),
            max_bytes,
            in_flight: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn max_bytes(&self) -> Option<u64> {
        self.max_bytes
    }

    /// Computes the canonical cache stem key for `(bvid, cid)`.
    pub fn cache_key(bvid: &str, cid: u64) -> String {
        sanitize_stem(bvid, cid)
    }

    /// Scans the cache directory once and returns all cached audio keys (`{bvid}_{cid}`),
    /// matching [`Self::cache_key`], for O(1) in-memory membership checks in the UI.
    pub fn list_cached_keys(&self) -> HashSet<String> {
        let mut keys = HashSet::new();
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return keys;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            if !AUDIO_EXTENSIONS.contains(&ext) {
                continue;
            }
            if let Ok(meta) = entry.metadata()
                && meta.is_file()
                && meta.len() > 0
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            {
                keys.insert(stem.to_owned());
            }
        }
        keys
    }

    /// Returns an existing non-empty cached audio file for `(bvid, cid)`, if present.
    pub fn cached_path(&self, bvid: &str, cid: u64) -> Option<PathBuf> {
        let stem = sanitize_stem(bvid, cid);
        for ext in AUDIO_EXTENSIONS {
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

    /// Evicts oldest cached audio files (by modification time) until total cache size is
    /// within `max_bytes`, never deleting `protected_stem`.
    pub fn evict_if_needed(&self, protected_stem: Option<&str>) -> usize {
        let Some(limit) = self.max_bytes else {
            return 0;
        };
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return 0;
        };

        struct CacheEntryInfo {
            path: PathBuf,
            stem: String,
            len: u64,
            modified: SystemTime,
        }

        let mut files = Vec::new();
        let mut total_bytes = 0u64;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("part") {
                continue;
            }
            if let Ok(meta) = entry.metadata()
                && meta.is_file()
            {
                let len = meta.len();
                total_bytes = total_bytes.saturating_add(len);
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_owned();
                let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                files.push(CacheEntryInfo {
                    path,
                    stem,
                    len,
                    modified,
                });
            }
        }

        if total_bytes <= limit {
            return 0;
        }

        files.sort_by(|a, b| a.modified.cmp(&b.modified).then_with(|| a.path.cmp(&b.path)));

        let mut evicted = 0usize;
        for file in files {
            if total_bytes <= limit {
                break;
            }
            if protected_stem.is_some_and(|p| p == file.stem) {
                continue;
            }
            if std::fs::remove_file(&file.path).is_ok() {
                total_bytes = total_bytes.saturating_sub(file.len);
                evicted += 1;
            }
        }

        evicted
    }

    /// Ensures the track's audio stream is cached locally and returns its `file://` URI
    /// and quality label.
    pub async fn ensure_track_playable(
        &self,
        client: &BiliClient,
        track: &Track,
    ) -> Result<(PathBuf, String, String)> {
        // Fast path: check existing cache, preserving backward compatibility for legacy `cid == 0` files.
        if let Some(existing) = self.cached_path(&track.bvid, track.cid) {
            return cached_hit_result(existing);
        }

        let resolved_cid = client.resolve_cid(&track.bvid, track.cid).await?;
        if resolved_cid != track.cid
            && let Some(existing) = self.cached_path(&track.bvid, resolved_cid)
        {
            return cached_hit_result(existing);
        }

        let stem = sanitize_stem(&track.bvid, resolved_cid);

        // Single-flight deduplication: concurrent callers for the same `(bvid, resolved_cid)`
        // wait for the active leader download and reuse the resulting cached file.
        let _flight_guard = loop {
            if let Some(existing) = self.cached_path(&track.bvid, resolved_cid) {
                return cached_hit_result(existing);
            }

            let wait_future = {
                let mut map = self.in_flight.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(notify) = map.get(&stem) {
                    Some(notify.clone().notified_owned())
                } else {
                    let notify = Arc::new(Notify::new());
                    map.insert(stem.clone(), Arc::clone(&notify));
                    break InFlightGuard {
                        map: Arc::clone(&self.in_flight),
                        key: stem.clone(),
                        notify,
                    };
                }
            };

            if let Some(notified) = wait_future {
                notified.await;
            }
        };

        let stream = client.fetch_audio_stream(&track.bvid, resolved_cid).await?;
        tokio::fs::create_dir_all(&self.root).await?;

        let final_path = self.root.join(format!("{stem}.{}", stream.file_ext));
        let cookie = client.cookie_header().await;

        let mut last_err: Option<ApmError> = None;
        for candidate_url in stream.all_urls() {
            let mut req = client.media_http_client().get(candidate_url);
            if let Some(cookie) = cookie.as_deref() {
                req = req.header(COOKIE, cookie);
            }

            let resp = match tokio::time::timeout(MEDIA_CHUNK_IDLE_TIMEOUT, req.send()).await {
                Ok(Ok(resp)) => match resp.error_for_status() {
                    Ok(ok_resp) => ok_resp,
                    Err(err) => {
                        last_err = Some(ApmError::Http(err));
                        continue;
                    }
                },
                Ok(Err(err)) => {
                    last_err = Some(ApmError::Http(err));
                    continue;
                }
                Err(_) => {
                    last_err = Some(ApmError::Other("音频流连接响应超时（30秒）".into()));
                    continue;
                }
            };

            let expected_len = resp.content_length();
            let nonce = fastrand::u64(..);
            let part_path = self
                .root
                .join(format!("{stem}.{}.{nonce:016x}.part", stream.file_ext));
            let mut part_guard = PartFileGuard::new(part_path);

            let mut file = tokio::fs::File::create(part_guard.path()).await?;
            let mut written = 0u64;
            let mut resp = resp;
            let mut stream_err: Option<ApmError> = None;

            loop {
                match tokio::time::timeout(MEDIA_CHUNK_IDLE_TIMEOUT, resp.chunk()).await {
                    Ok(Ok(Some(chunk))) => {
                        file.write_all(&chunk).await?;
                        written += chunk.len() as u64;
                    }
                    Ok(Ok(None)) => break,
                    Ok(Err(err)) => {
                        stream_err = Some(ApmError::Http(err));
                        break;
                    }
                    Err(_) => {
                        stream_err = Some(ApmError::Other("音频流下载超时（30秒无数据）".into()));
                        break;
                    }
                }
            }

            if let Some(err) = stream_err {
                drop(file);
                drop(part_guard);
                last_err = Some(err);
                continue;
            }

            file.flush().await?;
            drop(file);

            if written == 0 {
                drop(part_guard);
                last_err = Some(ApmError::NoAudioStream("下载到的音频流为空".into()));
                continue;
            }

            if let Some(expected) = expected_len
                && expected > 0
                && written < expected
            {
                drop(part_guard);
                last_err = Some(ApmError::NoAudioStream(format!(
                    "音频流下载不完整 ({written}/{expected} 字节)"
                )));
                continue;
            }

            tokio::fs::rename(part_guard.path(), &final_path).await?;
            part_guard.disarm();
            self.evict_if_needed(Some(&stem));

            let uri = path_to_file_uri(&final_path)?;
            return Ok((final_path, uri, stream.quality_label.clone()));
        }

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

fn cached_hit_result(existing: PathBuf) -> Result<(PathBuf, String, String)> {
    let uri = path_to_file_uri(&existing)?;
    let label = if existing.extension().and_then(|e| e.to_str()) == Some("flac") {
        "本地缓存 (FLAC)"
    } else {
        "本地缓存"
    };
    Ok((existing, uri, label.to_owned()))
}

pub(crate) fn sanitize_stem(bvid: &str, cid: u64) -> String {
    let clean_bv: String = bvid
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    format!("{clean_bv}_{cid}")
}

/// Converts a local filesystem path into a canonical `file://` URI across Windows & Unix.
pub(crate) fn path_to_file_uri(path: &Path) -> Result<String> {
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
    fn detects_cached_files_lists_keys_and_computes_stats() {
        let dir = std::env::temp_dir().join(format!("apm_cache_test_{}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let cache = AudioCache::new(&dir);

        assert!(cache.cached_path("BV1xx411c7mD", 1001).is_none());
        let file = dir.join("BV1xx411c7mD_1001.m4a");
        std::fs::write(&file, b"fake-m4a-data").unwrap();
        // Partial and empty files must be ignored by `list_cached_keys`.
        std::fs::write(dir.join("BV1partial_2.m4a.deadbeef.part"), b"partial").unwrap();
        std::fs::write(dir.join("BV1empty_3.flac"), b"").unwrap();

        let found = cache.cached_path("BV1xx411c7mD", 1001).unwrap();
        assert_eq!(found, file);
        let uri = path_to_file_uri(&found).unwrap();
        assert!(uri.starts_with("file://"));

        let keys = cache.list_cached_keys();
        assert_eq!(keys.len(), 1);
        assert!(keys.contains(&AudioCache::cache_key("BV1xx411c7mD", 1001)));

        let stats = cache.stats();
        assert_eq!(stats.file_count, 2);
        assert_eq!(stats.total_bytes, 13);

        assert_eq!(cache.clear().unwrap(), 3);
        assert_eq!(cache.stats().file_count, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn part_file_guard_removes_residual_file_on_drop() {
        let dir = std::env::temp_dir().join(format!("apm_part_guard_{}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let part = dir.join("BV1test_1.m4a.00112233.part");
        {
            let guard = PartFileGuard::new(part.clone());
            std::fs::write(guard.path(), b"incomplete").unwrap();
            assert!(part.exists());
        }
        assert!(!part.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn evicts_oldest_files_while_protecting_active_stem() {
        let dir = std::env::temp_dir().join(format!("apm_evict_test_{}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let cache = AudioCache::with_max_bytes(&dir, Some(25));

        let f1 = dir.join("BV1old_1.m4a");
        let f2 = dir.join("BV1mid_2.m4a");
        let f3 = dir.join("BV1new_3.m4a");
        std::fs::write(&f1, vec![1u8; 10]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(25));
        std::fs::write(&f2, vec![2u8; 10]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(25));
        std::fs::write(&f3, vec![3u8; 15]).unwrap();

        // Total = 35 > 25; protect `BV1old_1` so `BV1mid_2` is evicted instead.
        let evicted = cache.evict_if_needed(Some("BV1old_1"));
        assert_eq!(evicted, 1);
        assert!(f1.exists());
        assert!(!f2.exists());
        assert!(f3.exists());
        assert_eq!(cache.stats().total_bytes, 25);

        let _ = std::fs::remove_dir_all(&dir);
    }

    fn sample_track(bvid: &str, cid: u64) -> Track {
        Track {
            id: Track::make_id(bvid, cid),
            bvid: bvid.into(),
            aid: 1,
            cid,
            part_index: 1,
            part_title: String::new(),
            raw_title: "Test Song".into(),
            title: "Test Song".into(),
            artist: "Tester".into(),
            duration_secs: 180,
            cover: String::new(),
            folder_id: 1,
            page_count: 1,
        }
    }

    #[tokio::test]
    async fn single_flight_deduplicates_concurrent_downloads_and_falls_back_on_truncated_cdn() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let base_url = format!("http://{addr}");
        let base_for_srv = base_url.clone();

        let good_cdn_hits = Arc::new(AtomicUsize::new(0));
        let bad_cdn_hits = Arc::new(AtomicUsize::new(0));
        let good_srv = Arc::clone(&good_cdn_hits);
        let bad_srv = Arc::clone(&bad_cdn_hits);

        std::thread::spawn(move || {
            for _ in 0..8 {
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

                if path.starts_with("/x/web-interface/view") {
                    let body = r#"{"code":0,"message":"0","data":{"bvid":"BV1sf","aid":1,"title":"T","pic":"","pages":[{"cid":9001,"page":1,"part":"P1","duration":180}]}}"#;
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                } else if path.starts_with("/x/web-interface/nav") {
                    let body = r#"{"code":0,"message":"0","data":{"isLogin":false,"mid":0,"uname":"","face":"","wbi_img":{"img_url":"https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png","sub_url":"https://i0.hdslb.com/bfs/wbi/4932caff0ff746eab6f01bf08b70ac45.png"}}}"#;
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                } else if path.starts_with("/x/player/wbi/playurl") {
                    let body = format!(
                        r#"{{"code":0,"message":"0","data":{{"dash":{{"audio":[{{"id":30280,"base_url":"{base_for_srv}/cdn/truncated.m4s","backup_url":["{base_for_srv}/cdn/complete.m4s"],"bandwidth":192000,"mime_type":"audio/mp4","codecs":"mp4a.40.2"}}]}}}}"#
                    );
                    let body = format!("{body}}}");
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                } else if path == "/cdn/truncated.m4s" {
                    bad_srv.fetch_add(1, Ordering::SeqCst);
                    // Advertise 100 bytes but send only 20 bytes and close socket -> must reject & clean .part.
                    let resp = "HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\n12345678901234567890";
                    let _ = stream.write_all(resp.as_bytes());
                } else if path == "/cdn/complete.m4s" {
                    good_srv.fetch_add(1, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(40));
                    let payload = vec![b'A'; 64];
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(&payload);
                }
                let _ = stream.flush();
            }
        });

        let dir = std::env::temp_dir().join(format!("apm_sf_test_{}", fastrand::u64(..)));
        let cache = AudioCache::new(&dir);
        let client = BiliClient::with_test_api_base(base_url);
        let track = sample_track("BV1sf", 0);

        let (r1, r2, r3) = tokio::join!(
            cache.ensure_track_playable(&client, &track),
            cache.ensure_track_playable(&client, &track),
            cache.ensure_track_playable(&client, &track),
        );

        let (p1, _, _) = r1.unwrap();
        let (p2, _, _) = r2.unwrap();
        let (p3, _, _) = r3.unwrap();
        assert_eq!(p1, p2);
        assert_eq!(p2, p3);
        assert_eq!(p1.file_name().unwrap().to_str().unwrap(), "BV1sf_9001.m4a");
        assert_eq!(std::fs::metadata(&p1).unwrap().len(), 64);

        // Single-flight ensures only 1 leader ran through the truncated primary -> complete backup.
        assert_eq!(bad_cdn_hits.load(Ordering::SeqCst), 1);
        assert_eq!(good_cdn_hits.load(Ordering::SeqCst), 1);

        // No residual `.part` files left behind.
        let part_files: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("part"))
            .collect();
        assert!(part_files.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn legacy_cid_zero_cache_hit_works_without_network() {
        let dir = std::env::temp_dir().join(format!("apm_legacy_cid0_{}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let legacy = dir.join("BV1legacy_0.flac");
        std::fs::write(&legacy, b"legacy-flac-bytes").unwrap();

        let cache = AudioCache::new(&dir);
        // Unreachable base proves zero network requests occur on legacy hit.
        let client = BiliClient::with_test_api_base("http://127.0.0.1:1");
        let track = sample_track("BV1legacy", 0);
        let (path, uri, label) = cache.ensure_track_playable(&client, &track).await.unwrap();
        assert_eq!(path, legacy);
        assert!(uri.starts_with("file://"));
        assert_eq!(label, "本地缓存 (FLAC)");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
