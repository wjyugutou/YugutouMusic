use serde::{Deserialize, Serialize};

use crate::error::Result;

/// A single lyric line with millisecond timing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricLine {
    pub start_ms: u64,
    #[serde(default)]
    pub end_ms: Option<u64>,
    pub text: String,
}

/// Origin of a resolved lyrics payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricSource {
    BiliSubtitle { lan: String, ai: bool },
    Lrclib { id: u64 },
}

impl LyricSource {
    /// Human-readable Chinese label displayed in the UI footer.
    pub const fn label(&self) -> &'static str {
        match self {
            Self::BiliSubtitle { ai: false, .. } => "B站 CC 字幕",
            Self::BiliSubtitle { ai: true, .. } => "B站 AI 字幕",
            Self::Lrclib { .. } => "LRCLIB",
        }
    }
}

/// Complete lyrics document cached and consumed by the player store/UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lyrics {
    pub source: LyricSource,
    pub synced: bool,
    pub lines: Vec<LyricLine>,
    #[serde(default)]
    pub offset_ms: i64,
}

impl Lyrics {
    /// Returns the active lyric line index for `pos_ms` using binary search.
    ///
    /// Positive `offset_ms` shifts lyrics earlier (displayed sooner), matching standard LRC semantics.
    pub fn line_index_at(&self, pos_ms: u64) -> Option<usize> {
        if !self.synced || self.lines.is_empty() {
            return None;
        }
        let adjusted_pos = (i128::from(pos_ms) + i128::from(self.offset_ms)).max(0) as u64;
        let idx = self
            .lines
            .partition_point(|line| line.start_ms <= adjusted_pos);
        if idx == 0 { None } else { Some(idx - 1) }
    }

    pub const fn source_label(&self) -> &'static str {
        self.source.label()
    }
}

/// Parses an LRC string into sorted, end-time-filled lyric lines.
///
/// Supports:
/// - Multiple timestamps per line: `[00:12.34][01:02.00]歌词`
/// - `[mm:ss]`, `[mm:ss.x]`, `[mm:ss.xx]`, `[mm:ss.xxx]`, and `[mm:ss:xx]`
/// - `[offset:+/-ms]` (positive shifts lyrics earlier)
/// - Ignores metadata tags (`[ar:]`, `[ti:]`, etc.) and empty lyric lines
pub fn parse_lrc(input: &str) -> Vec<LyricLine> {
    let mut offset_ms: i64 = 0;
    let mut raw_entries: Vec<(u64, String)> = Vec::new();

    for raw_line in input.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }

        let mut rest = line;
        let mut timestamps = Vec::new();

        while rest.starts_with('[') {
            let Some(close_idx) = rest.find(']') else {
                break;
            };
            let tag = &rest[1..close_idx];
            rest = &rest[close_idx + 1..];

            if let Some(ts) = parse_lrc_timestamp(tag) {
                timestamps.push(ts);
            } else if let Some(offset) = parse_lrc_offset(tag) {
                offset_ms = offset;
            }
        }

        if timestamps.is_empty() {
            // Metadata or plain non-timed line.
            continue;
        }

        let text = rest.trim();
        if text.is_empty() {
            continue;
        }

        for ts in timestamps {
            raw_entries.push((ts, text.to_owned()));
        }
    }

    if raw_entries.is_empty() {
        return Vec::new();
    }

    let mut lines: Vec<LyricLine> = raw_entries
        .into_iter()
        .map(|(ts, text)| {
            let shifted = (i128::from(ts) - i128::from(offset_ms)).max(0) as u64;
            LyricLine {
                start_ms: shifted,
                end_ms: None,
                text,
            }
        })
        .collect();

    lines.sort_by_key(|l| l.start_ms);

    for i in 0..lines.len().saturating_sub(1) {
        let next_start = lines[i + 1].start_ms;
        lines[i].end_ms = Some(next_start);
    }

    lines
}

fn parse_lrc_offset(tag: &str) -> Option<i64> {
    let (key, val) = tag.split_once(':')?;
    if !key.trim().eq_ignore_ascii_case("offset") {
        return None;
    }
    val.trim().parse::<i64>().ok()
}

fn parse_lrc_timestamp(tag: &str) -> Option<u64> {
    let tag = tag.trim();
    let (mins_str, rest) = tag.split_once(':')?;
    if mins_str.is_empty() || !mins_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mins: u64 = mins_str.parse().ok()?;

    let (secs_str, frac_str) = match rest.split_once('.') {
        Some((s, f)) => (s, Some(f)),
        None => match rest.split_once(':') {
            Some((s, f)) => (s, Some(f)),
            None => (rest, None),
        },
    };

    if secs_str.is_empty() || !secs_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let secs: u64 = secs_str.parse().ok()?;
    if secs >= 60 {
        return None;
    }

    let millis = match frac_str {
        None => 0,
        Some(f) => {
            if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let bytes = f.as_bytes();
            match bytes.len() {
                1 => (bytes[0] - b'0') as u64 * 100,
                2 => (bytes[0] - b'0') as u64 * 100 + (bytes[1] - b'0') as u64 * 10,
                _ => {
                    (bytes[0] - b'0') as u64 * 100
                        + (bytes[1] - b'0') as u64 * 10
                        + (bytes[2] - b'0') as u64
                }
            }
        }
    };

    mins.checked_mul(60)?
        .checked_add(secs)?
        .checked_mul(1000)?
        .checked_add(millis)
}

/// Converts unsynced plain lyrics text into lines with `start_ms = 0`.
pub fn from_plain_text(input: &str) -> Vec<LyricLine> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| LyricLine {
            start_ms: 0,
            end_ms: None,
            text: line.to_owned(),
        })
        .collect()
}

/// Parses a Bilibili subtitle JSON body (`{ "body": [{ "from", "to", "content" }] }`).
pub fn from_bili_subtitle(json: &str) -> Result<Vec<LyricLine>> {
    #[derive(Deserialize)]
    struct RawSubtitleBody {
        #[serde(default)]
        body: Vec<RawSubtitleItem>,
    }

    #[derive(Deserialize)]
    struct RawSubtitleItem {
        #[serde(default)]
        from: f64,
        #[serde(default)]
        to: f64,
        #[serde(default)]
        content: String,
    }

    let parsed: RawSubtitleBody = serde_json::from_str(json)?;
    let mut lines: Vec<LyricLine> = parsed
        .body
        .into_iter()
        .filter_map(|item| {
            let text = item.content.trim();
            if text.is_empty() {
                return None;
            }
            let start_ms = secs_f64_to_ms(item.from);
            let raw_end_ms = secs_f64_to_ms(item.to);
            let end_ms = (raw_end_ms >= start_ms).then_some(raw_end_ms);
            Some(LyricLine {
                start_ms,
                end_ms,
                text: text.to_owned(),
            })
        })
        .collect();

    lines.sort_by_key(|l| l.start_ms);
    Ok(lines)
}

fn secs_f64_to_ms(secs: f64) -> u64 {
    if !secs.is_finite() || secs <= 0.0 {
        0
    } else {
        (secs * 1000.0).round() as u64
    }
}

/// Guard against Bilibili `player/wbi/v2` occasionally returning subtitles from another video.
///
/// Rejects subtitles whose final timestamp exceeds the track duration by more than 30 seconds.
pub fn subtitle_duration_matches(lines: &[LyricLine], track_duration_secs: u64) -> bool {
    if track_duration_secs == 0 || lines.is_empty() {
        return true;
    }
    let max_ms = lines
        .iter()
        .map(|l| l.end_ms.unwrap_or(l.start_ms))
        .max()
        .unwrap_or(0);
    max_ms
        <= track_duration_secs
            .saturating_mul(1000)
            .saturating_add(30_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lrc_supports_multi_timestamps_precision_metadata_and_sorting() {
        let lrc = "\
[ar:YOASOBI]
[ti:夜に駆ける]
[al:THE BOOK]
[01:02.00][00:12.34]副歌第一句
[00:05]开头无毫秒
[00:20.125]三位数毫秒
[00:08.5]一位数毫秒
[00:30.00]
";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 5);

        assert_eq!(lines[0].start_ms, 5_000);
        assert_eq!(lines[0].end_ms, Some(8_500));
        assert_eq!(lines[0].text, "开头无毫秒");

        assert_eq!(lines[1].start_ms, 8_500);
        assert_eq!(lines[1].end_ms, Some(12_340));
        assert_eq!(lines[1].text, "一位数毫秒");

        assert_eq!(lines[2].start_ms, 12_340);
        assert_eq!(lines[2].end_ms, Some(20_125));
        assert_eq!(lines[2].text, "副歌第一句");

        assert_eq!(lines[3].start_ms, 20_125);
        assert_eq!(lines[3].end_ms, Some(62_000));
        assert_eq!(lines[3].text, "三位数毫秒");

        assert_eq!(lines[4].start_ms, 62_000);
        assert_eq!(lines[4].end_ms, None);
        assert_eq!(lines[4].text, "副歌第一句");
    }

    #[test]
    fn parse_lrc_applies_positive_and_negative_offset_and_clamps_zero() {
        let pos_offset = "\
[offset:+500]
[00:00.30]开头
[00:10.00]主歌
";
        let lines = parse_lrc(pos_offset);
        assert_eq!(lines[0].start_ms, 0);
        assert_eq!(lines[1].start_ms, 9_500);

        let neg_offset = "\
[00:10.00]延迟出现
[offset:-750]
";
        let lines = parse_lrc(neg_offset);
        assert_eq!(lines[0].start_ms, 10_750);
    }

    #[test]
    fn parses_bili_subtitle_json_and_validates_duration() {
        let fixture = r##"{
            "font_size": 0.4,
            "font_color": "#FFFFFF",
            "body": [
                { "from": 12.5, "to": 16.25, "content": "第二句" },
                { "from": 1.2, "to": 4.89, "content": "  第一句  " },
                { "from": 5.0, "to": 6.0, "content": "   " }
            ]
        }"##;
        let lines = from_bili_subtitle(fixture).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].start_ms, 1_200);
        assert_eq!(lines[0].end_ms, Some(4_890));
        assert_eq!(lines[0].text, "第一句");
        assert_eq!(lines[1].start_ms, 12_500);
        assert_eq!(lines[1].end_ms, Some(16_250));
        assert_eq!(lines[1].text, "第二句");

        assert!(subtitle_duration_matches(&lines, 20));
        assert!(!subtitle_duration_matches(
            &[LyricLine {
                start_ms: 500_000,
                end_ms: Some(505_000),
                text: "too long".into(),
            }],
            200
        ));
    }

    #[test]
    fn line_index_at_handles_boundaries_and_offset() {
        let mut lyrics = Lyrics {
            source: LyricSource::Lrclib { id: 1 },
            synced: true,
            lines: vec![
                LyricLine {
                    start_ms: 5_000,
                    end_ms: Some(10_000),
                    text: "A".into(),
                },
                LyricLine {
                    start_ms: 10_000,
                    end_ms: Some(18_000),
                    text: "B".into(),
                },
                LyricLine {
                    start_ms: 20_000,
                    end_ms: None,
                    text: "C".into(),
                },
            ],
            offset_ms: 0,
        };

        assert_eq!(lyrics.line_index_at(0), None);
        assert_eq!(lyrics.line_index_at(4_999), None);
        assert_eq!(lyrics.line_index_at(5_000), Some(0));
        assert_eq!(lyrics.line_index_at(9_999), Some(0));
        assert_eq!(lyrics.line_index_at(10_000), Some(1));
        assert_eq!(lyrics.line_index_at(19_000), Some(1));
        assert_eq!(lyrics.line_index_at(20_000), Some(2));
        assert_eq!(lyrics.line_index_at(99_000), Some(2));

        // Positive offset shifts lyrics earlier (appear 500ms sooner).
        lyrics.offset_ms = 500;
        assert_eq!(lyrics.line_index_at(4_499), None);
        assert_eq!(lyrics.line_index_at(4_500), Some(0));
        assert_eq!(lyrics.line_index_at(9_500), Some(1));

        // Negative offset delays lyrics by 500ms.
        lyrics.offset_ms = -500;
        assert_eq!(lyrics.line_index_at(5_499), None);
        assert_eq!(lyrics.line_index_at(5_500), Some(0));

        // Unsynced lyrics never return an active index.
        lyrics.synced = false;
        assert_eq!(lyrics.line_index_at(10_000), None);
    }
}
