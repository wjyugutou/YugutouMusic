//! 跨 Rust <-> TSX 边界的强类型 `#[derive(JsObject)]` DTO。
//!
//! 注意：`nsh-macros 0.11` 会将 Rust 的 `snake_case` 字段导出为 TypeScript 的 `camelCase`。
//! 持久化存储（`Storage` 中的 `yugutou_music_state_v1`）保持 `snake_case`，并在
//! `ui/store/config.ts` 中显式映射。

use nsh_core::prelude::*;
use yugutou_music_core::{
    BiliSession, CacheStats, FavFolder, FolderSource, FolderTrackPage, LyricLine, LyricSource,
    Lyrics, QrCodeSession, QrMatrix, QrPollStatus, ReleaseAsset, ReleaseInfo, Track,
};

/// 已登录的 Bilibili 网页会话凭据。
#[derive(Debug, Clone, Default, JsObject)]
pub struct BiliSessionDto {
    pub sessdata: String,
    pub bili_jct: String,
    pub dede_user_id: String,
    pub buvid3: String,
    pub username: String,
    pub mid: u64,
    pub face: String,
}

impl From<BiliSession> for BiliSessionDto {
    fn from(s: BiliSession) -> Self {
        Self {
            sessdata: s.sessdata,
            bili_jct: s.bili_jct,
            dede_user_id: s.dede_user_id,
            buvid3: s.buvid3,
            username: s.username,
            mid: s.mid,
            face: s.face,
        }
    }
}

impl From<BiliSessionDto> for BiliSession {
    fn from(d: BiliSessionDto) -> Self {
        Self {
            sessdata: d.sessdata,
            bili_jct: d.bili_jct,
            dede_user_id: d.dede_user_id,
            buvid3: d.buvid3,
            username: d.username,
            mid: d.mid,
            face: d.face,
        }
    }
}

/// Bilibili 收藏夹（`media_id`）。
#[derive(Debug, Clone, JsObject)]
pub struct FavFolderDto {
    pub id: u64,
    pub title: String,
    pub media_count: u32,
    pub cover: String,
    pub mid: u64,
    /// 收藏夹来源：`"Created" | "Collected" | "Imported"`。
    pub source: String,
}

impl From<FavFolder> for FavFolderDto {
    fn from(f: FavFolder) -> Self {
        let source = match f.source {
            FolderSource::Created => "Created",
            FolderSource::Collected => "Collected",
            FolderSource::Imported => "Imported",
        };
        Self {
            id: f.id,
            title: f.title,
            media_count: f.media_count,
            cover: f.cover,
            mid: f.mid,
            source: source.to_owned(),
        }
    }
}

/// 源自 Bilibili 视频或多 P 分段的可播放音频曲目。
#[derive(Debug, Clone, JsObject)]
pub struct TrackDto {
    pub id: String,
    pub bvid: String,
    pub aid: u64,
    pub cid: u64,
    pub part_index: u32,
    pub part_title: String,
    pub raw_title: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: u64,
    pub cover: String,
    pub folder_id: u64,
    pub page_count: u32,
}

impl From<Track> for TrackDto {
    fn from(t: Track) -> Self {
        Self {
            id: t.id,
            bvid: t.bvid,
            aid: t.aid,
            cid: t.cid,
            part_index: t.part_index,
            part_title: t.part_title,
            raw_title: t.raw_title,
            title: t.title,
            artist: t.artist,
            duration_secs: t.duration_secs,
            cover: t.cover,
            folder_id: t.folder_id,
            page_count: t.page_count,
        }
    }
}

impl From<TrackDto> for Track {
    fn from(d: TrackDto) -> Self {
        Self {
            id: d.id,
            bvid: d.bvid,
            aid: d.aid,
            cid: d.cid,
            part_index: d.part_index,
            part_title: d.part_title,
            raw_title: d.raw_title,
            title: d.title,
            artist: d.artist,
            duration_secs: d.duration_secs,
            cover: d.cover,
            folder_id: d.folder_id,
            page_count: d.page_count,
        }
    }
}

/// 由 Bilibili passport API 生成的扫码登录会话。
#[derive(Debug, Clone, JsObject)]
pub struct QrSessionDto {
    pub url: String,
    pub qrcode_key: String,
    pub bilibili_app_url: String,
}

impl From<QrCodeSession> for QrSessionDto {
    fn from(s: QrCodeSession) -> Self {
        let bilibili_app_url = s.bilibili_app_url();
        Self {
            url: s.url,
            qrcode_key: s.qrcode_key,
            bilibili_app_url,
        }
    }
}

/// Bilibili 扫码登录会话的轮询结果。
#[derive(Debug, Clone, JsObject)]
pub struct QrPollResultDto {
    /// 轮询状态：`"pending" | "scanned" | "expired" | "confirmed"`。
    pub status: String,
    pub session: Option<BiliSessionDto>,
}

impl From<QrPollStatus> for QrPollResultDto {
    fn from(s: QrPollStatus) -> Self {
        match s {
            QrPollStatus::Pending => Self {
                status: "pending".to_owned(),
                session: None,
            },
            QrPollStatus::Scanned => Self {
                status: "scanned".to_owned(),
                session: None,
            },
            QrPollStatus::Expired => Self {
                status: "expired".to_owned(),
                session: None,
            },
            QrPollStatus::Confirmed(session) => Self {
                status: "confirmed".to_owned(),
                session: Some(session.into()),
            },
        }
    }
}

/// 拉取 Bilibili 收藏夹单页内容的结果。
#[derive(Debug, Clone, JsObject)]
pub struct FolderTrackPageDto {
    pub folder: Option<FavFolderDto>,
    pub tracks: Vec<TrackDto>,
    pub has_more: bool,
    pub empty_raw: bool,
    pub skipped_count: u32,
}

impl From<FolderTrackPage> for FolderTrackPageDto {
    fn from(p: FolderTrackPage) -> Self {
        Self {
            folder: p.folder.map(Into::into),
            tracks: p.tracks.into_iter().map(Into::into).collect(),
            has_more: p.has_more,
            empty_raw: p.empty_raw,
            skipped_count: p.skipped_count as u32,
        }
    }
}

/// 本地音频缓存目录的统计信息。
#[derive(Debug, Clone, Copy, Default, JsObject)]
pub struct CacheStatsDto {
    pub file_count: u32,
    pub total_bytes: u64,
}

impl From<CacheStats> for CacheStatsDto {
    fn from(s: CacheStats) -> Self {
        Self {
            file_count: s.file_count as u32,
            total_bytes: s.total_bytes,
        }
    }
}

/// 清空本地音频与歌词缓存的结果。
#[derive(Debug, Clone, JsObject)]
pub struct CacheClearResultDto {
    pub removed_audio_files: u32,
    pub removed_lyrics_files: u32,
    pub audio_error: Option<String>,
    pub lyrics_error: Option<String>,
    pub stats: CacheStatsDto,
    pub cached_keys: Vec<String>,
}

/// 已解析的本地可播放音频流元数据。
#[derive(Debug, Clone, JsObject)]
pub struct PlayableTrackDto {
    /// 供 `AudioPlayer` 使用的本地 `file://` URI。
    pub uri: String,
    pub quality_label: String,
    /// 规范缓存键（`AudioCache::cache_key(bvid, cid)`）。
    pub cache_key: String,
    /// 实际落盘文件名主干键（当 `track.cid == 0` 时可能与规范键不同）。
    pub stem_key: Option<String>,
    pub cache_stats: CacheStatsDto,
}

/// 单条带时间戳的歌词行。
#[derive(Debug, Clone, JsObject)]
pub struct LyricLineDto {
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub text: String,
}

impl From<LyricLine> for LyricLineDto {
    fn from(l: LyricLine) -> Self {
        Self {
            start_ms: l.start_ms,
            end_ms: l.end_ms,
            text: l.text,
        }
    }
}

/// 供 TSX 二分查找同步使用的已解析歌词文档。
#[derive(Debug, Clone, JsObject)]
pub struct LyricsDto {
    /// 歌词来源类型：`"bili_subtitle" | "lrclib"`。
    pub source_kind: String,
    pub source_label: String,
    pub source_lan: Option<String>,
    pub source_ai: bool,
    pub source_lrclib_id: Option<u64>,
    pub synced: bool,
    pub offset_ms: i64,
    pub lines: Vec<LyricLineDto>,
}

impl From<Lyrics> for LyricsDto {
    fn from(l: Lyrics) -> Self {
        let (source_kind, source_label, source_lan, source_ai, source_lrclib_id) = match l.source {
            LyricSource::BiliSubtitle { lan, ai } => {
                let label = if ai {
                    format!("B站 AI 字幕 ({lan})")
                } else {
                    format!("B站字幕 ({lan})")
                };
                ("bili_subtitle".to_owned(), label, Some(lan), ai, None)
            }
            LyricSource::Lrclib { id } => (
                "lrclib".to_owned(),
                "LRCLIB".to_owned(),
                None,
                false,
                Some(id),
            ),
        };
        Self {
            source_kind,
            source_label,
            source_lan,
            source_ai,
            source_lrclib_id,
            synced: l.synced,
            offset_ms: l.offset_ms,
            lines: l.lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// 曲目歌词解析结果。
#[derive(Debug, Clone, JsObject)]
pub struct LyricsFetchResultDto {
    pub found: bool,
    pub lyrics: Option<LyricsDto>,
}

/// 二维码矩阵第 `y` 行上的水平深色游程 `[x0, x1)`。
#[derive(Debug, Clone, Copy, JsObject)]
pub struct QrDarkRunDto {
    pub y: u32,
    pub x0: u32,
    pub x1: u32,
}

/// 供 `<Canvas>` `fillRect` 渲染使用的紧凑行游程二维码表示。
#[derive(Debug, Clone, JsObject)]
pub struct QrMatrixDto {
    pub width: u32,
    pub dark_runs: Vec<QrDarkRunDto>,
}

impl From<QrMatrix> for QrMatrixDto {
    fn from(matrix: QrMatrix) -> Self {
        let mut dark_runs = Vec::new();
        for y in 0..matrix.width {
            let mut x = 0;
            while x < matrix.width {
                if !matrix.is_dark(x, y) {
                    x += 1;
                    continue;
                }
                let x0 = x;
                while x < matrix.width && matrix.is_dark(x, y) {
                    x += 1;
                }
                dark_runs.push(QrDarkRunDto {
                    y: y as u32,
                    x0: x0 as u32,
                    x1: x as u32,
                });
            }
        }
        Self {
            width: matrix.width as u32,
            dark_runs,
        }
    }
}

/// 附带在 GitHub Release 中的可下载资产。
#[derive(Debug, Clone, JsObject)]
pub struct ReleaseAssetDto {
    pub name: String,
    pub size: u64,
    pub download_url: String,
}

impl From<ReleaseAsset> for ReleaseAssetDto {
    fn from(a: ReleaseAsset) -> Self {
        Self {
            name: a.name,
            size: a.size,
            download_url: a.download_url,
        }
    }
}

/// GitHub Release 的领域摘要。
#[derive(Debug, Clone, JsObject)]
pub struct ReleaseInfoDto {
    pub tag_name: String,
    pub version: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub published_date: Option<String>,
    pub assets: Vec<ReleaseAssetDto>,
}

impl From<ReleaseInfo> for ReleaseInfoDto {
    fn from(r: ReleaseInfo) -> Self {
        Self {
            tag_name: r.tag_name,
            version: r.version,
            name: r.name,
            body: r.body,
            html_url: r.html_url,
            published_date: r.published_date,
            assets: r.assets.into_iter().map(Into::into).collect(),
        }
    }
}
