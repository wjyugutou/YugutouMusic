pub mod bilibili;
pub mod cache;
pub mod error;
pub mod models;
pub mod qr;
pub mod queue;
pub mod title_clean;
pub mod wbi;

pub use bilibili::{BiliClient, NavInfo, parse_fav_media_id};
pub use cache::{AudioCache, CacheStats, path_to_file_uri};
pub use error::{ApmError, Result};
pub use models::{
    AudioStream, BiliSession, DeviceLayout, FavFolder, FolderSource, PersistedState, PlayMode,
    QrCodeSession, QrPollStatus, Track,
};
pub use qr::{QrMatrix, encode_qr};
pub use queue::PlayQueue;
pub use title_clean::clean_song_title;

/// Formats seconds as `MM:SS` or `H:MM:SS`.
pub fn format_duration(total_secs: u64) -> String {
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

/// Formats byte sizes in human-readable units.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}
