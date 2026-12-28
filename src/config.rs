use serde::{Deserialize, Serialize};
use yugutou_music_core::{BiliSession, FavFolder, PlayMode};

use crate::layout::DeviceLayout;

/// Persisted cross-device application configuration (stored via NSH Storage and exportable as JSON).
///
/// JSON field names remain 100% backward-compatible with `yugutou_music_state_v1`.
/// Deprecated fields (`auto_cache`, `cached_tracks`) are silently ignored on deserialization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub session: Option<BiliSession>,
    #[serde(default)]
    pub imported_folders: Vec<FavFolder>,
    #[serde(default)]
    pub play_mode: PlayMode,
    #[serde(default)]
    pub layout_mode: DeviceLayout,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default = "default_true")]
    pub clean_titles: bool,
    #[serde(default)]
    pub last_folder_id: Option<u64>,
    #[serde(default)]
    pub last_track_id: Option<String>,
    #[serde(default)]
    pub skipped_update_version: Option<String>,
}

const fn default_volume() -> f32 {
    0.85
}

const fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            session: None,
            imported_folders: Vec::new(),
            play_mode: PlayMode::LoopAll,
            layout_mode: DeviceLayout::Auto,
            volume: default_volume(),
            clean_titles: true,
            last_folder_id: None,
            last_track_id: None,
            skipped_update_version: None,
        }
    }
}

impl AppConfig {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }

    /// Exports non-sensitive sync payload (folders & preferences, excluding `SESSDATA`).
    pub fn export_sync_json(&self) -> Result<String, serde_json::Error> {
        let mut sanitized = self.clone();
        sanitized.session = None;
        sanitized.skipped_update_version = None;
        serde_json::to_string_pretty(&sanitized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_session_on_sync_export_and_ignores_legacy_fields() {
        let sess = BiliSession::from_cookie_input(
            "buvid3=abc; SESSDATA=secret123; bili_jct=csrf; DedeUserID=42",
        )
        .unwrap();
        let state = AppConfig {
            session: Some(sess),
            play_mode: PlayMode::Shuffle,
            layout_mode: DeviceLayout::Car,
            ..Default::default()
        };
        let sync_json = state.export_sync_json().unwrap();
        assert!(!sync_json.contains("secret123"));
        let restored = AppConfig::from_json(&sync_json).unwrap();
        assert!(restored.session.is_none());
        assert_eq!(restored.play_mode, PlayMode::Shuffle);
        assert_eq!(restored.layout_mode, DeviceLayout::Car);

        let legacy_json = r#"{
            "play_mode": "LoopOne",
            "layout_mode": "Desktop",
            "auto_cache": false,
            "cached_tracks": [{"id":"BV1:1"}]
        }"#;
        let from_legacy = AppConfig::from_json(legacy_json).unwrap();
        assert_eq!(from_legacy.play_mode, PlayMode::LoopOne);
        assert_eq!(from_legacy.layout_mode, DeviceLayout::Desktop);
    }
}
