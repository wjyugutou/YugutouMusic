pub(crate) mod bilibili;
pub(crate) mod cache;
pub(crate) mod error;
pub(crate) mod http;
pub(crate) mod lrclib;
pub(crate) mod lyrics;
pub(crate) mod lyrics_cache;
pub(crate) mod lyrics_service;
pub(crate) mod models;
pub(crate) mod qr;
pub(crate) mod queue;
pub(crate) mod release;
pub(crate) mod title_clean;
#[cfg(feature = "updater-transport")]
pub mod updater_http;
pub(crate) mod wbi;

pub use bilibili::{
    BiliClient, FolderTrackPage, MAX_FOLDER_PAGES, NavInfo, parse_fav_media_id,
};
pub use cache::{AudioCache, CacheStats, DEFAULT_MAX_CACHE_BYTES};
pub use error::{ApmError, Result};
pub use lyrics::{LyricLine, LyricSource, Lyrics};
pub use lyrics_cache::LyricsCache;
pub use lyrics_service::LyricsService;
pub use models::{
    AudioStream, BiliSession, FavFolder, FolderSource, PlayMode, QrCodeSession, QrPollStatus, Track,
};
pub use qr::{QrMatrix, encode_qr};
pub use queue::PlayQueue;
pub use release::{
    ReleaseAsset, ReleaseInfo, fetch_latest_github_release, is_newer_version, normalize_version,
};
pub use title_clean::clean_song_title;
