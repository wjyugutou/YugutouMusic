//! `#[module] NativeRuntime` stateless runtime hooks and pure helpers.

use std::sync::Once;

use nsh_core::prelude::*;
use yugutou_music_core::{
    clean_song_title, encode_qr, fetch_latest_github_release, is_newer_version, normalize_version,
    parse_fav_media_id,
};

use crate::types::{QrMatrixDto, ReleaseInfoDto};

static UPDATER_PROXY_INIT: Once = Once::new();

/// Stateless native runtime hooks and pure utility functions.
#[module]
pub struct NativeRuntime;

#[module]
impl NativeRuntime {
    /// Installs the system-proxy-aware updater HTTP transport on Windows and Linux.
    ///
    /// Idempotent; safe to call on every platform (no-op on Android/macOS where the
    /// platform HTTP stack already honors system proxy settings).
    pub fn install_updater_proxy() {
        UPDATER_PROXY_INIT.call_once(|| {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            nsh_core::runtime::set_updater_transport(yugutou_music_core::updater_http::get);
        });
    }

    /// Cleans a raw Bilibili video title into a concise APM-style song title.
    pub fn clean_song_title(raw: String) -> String {
        clean_song_title(&raw)
    }

    /// Parses a Bilibili favorite folder `media_id` from a numeric ID or URL.
    pub fn parse_fav_media_id(input: String) -> Result<u64, String> {
        parse_fav_media_id(&input).map_err(|e| e.to_string())
    }

    /// Encodes arbitrary UTF-8 text into a compact row-run QR matrix for `<Canvas>`.
    pub fn generate_qr_matrix(text: String) -> Result<QrMatrixDto, String> {
        encode_qr(&text)
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Fetches the latest non-draft, non-prerelease GitHub release for `repo` (`"owner/name"`).
    pub async fn fetch_latest_github_release(repo: String) -> Result<ReleaseInfoDto, String> {
        let info = background(async move { fetch_latest_github_release(&repo).await })
            .await
            .map_err(|e| format!("后台版本检查任务失败：{e}"))?
            .map_err(|e| e.to_string())?;
        Ok(info.into())
    }

    /// Returns whether `candidate` is strictly newer than `current` by SemVer comparison.
    pub fn is_newer_version(candidate: String, current: String) -> bool {
        is_newer_version(&candidate, &current)
    }

    /// Strips an optional leading `v`/`V` and surrounding whitespace from a version string.
    pub fn normalize_version(raw: String) -> String {
        normalize_version(&raw).to_owned()
    }
}
