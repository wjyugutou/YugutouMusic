use std::sync::Arc;

use serde::Deserialize;

use crate::error::Result;
pub use crate::http::LRCLIB_USER_AGENT;
use crate::http::build_lrclib_client;
use crate::lyrics::{LyricSource, Lyrics, from_plain_text, parse_lrc};
use crate::models::Track;
use crate::title_clean::clean_song_title;

const LRCLIB_SEARCH_URL: &str = "https://lrclib.net/api/search";
const DURATION_TOLERANCE_SECS: f64 = 5.0;
const MAX_CANDIDATE_QUERIES: usize = 3;

/// A candidate search query derived from a Bilibili track title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LrclibCandidateQuery {
    pub track_name: String,
    pub artist_name: Option<String>,
}

/// Raw record returned by LRCLIB `/api/search`.
#[derive(Debug, Clone, Deserialize)]
pub struct LrclibRecord {
    pub id: u64,
    #[serde(default, rename = "trackName")]
    pub track_name: String,
    #[serde(default, rename = "artistName")]
    pub artist_name: String,
    #[serde(default)]
    pub duration: f64,
    #[serde(default)]
    pub instrumental: bool,
    #[serde(default, rename = "syncedLyrics")]
    pub synced_lyrics: Option<String>,
    #[serde(default, rename = "plainLyrics")]
    pub plain_lyrics: Option<String>,
}

impl LrclibRecord {
    fn has_synced(&self) -> bool {
        self.synced_lyrics
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    }

    fn has_plain(&self) -> bool {
        self.plain_lyrics
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    }
}

/// Standalone HTTP client for LRCLIB (intentionally separate from `BiliClient`,
/// without Bilibili `Referer`/`Origin` headers).
#[derive(Clone)]
pub struct LrclibClient {
    http: reqwest::Client,
    search_url: Arc<str>,
}

impl Default for LrclibClient {
    fn default() -> Self {
        Self::new()
    }
}

impl LrclibClient {
    pub fn new() -> Self {
        Self {
            http: build_lrclib_client(),
            search_url: Arc::from(LRCLIB_SEARCH_URL),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_test_search_url(search_url: impl Into<Arc<str>>) -> Self {
        Self {
            http: crate::http::build_test_lrclib_client(),
            search_url: search_url.into(),
        }
    }

    /// Searches LRCLIB across generated candidates and returns `(best_synced, best_plain)`.
    ///
    /// Fetching both in a single search pass lets `LyricsService` check Bilibili AI subtitles
    /// between synced LRCLIB lyrics and plain-text LRCLIB fallback without duplicate requests.
    pub async fn search_pair(&self, track: &Track) -> Result<(Option<Lyrics>, Option<Lyrics>)> {
        let candidates = build_candidates(track);
        let mut best_synced: Option<(i64, Lyrics)> = None;
        let mut best_plain: Option<(i64, Lyrics)> = None;

        for query in candidates.into_iter().take(MAX_CANDIDATE_QUERIES) {
            let mut req = self
                .http
                .get(self.search_url.as_ref())
                .query(&[("track_name", query.track_name.as_str())]);
            if let Some(artist) = query.artist_name.as_deref() {
                req = req.query(&[("artist_name", artist)]);
            }

            let resp = req.send().await?.error_for_status()?;
            let body = resp.text().await?;
            let records: Vec<LrclibRecord> = serde_json::from_str(&body)?;

            let (cand_synced, cand_plain) = pick_best_pair_with_artist(
                &records,
                &query.track_name,
                query.artist_name.as_deref(),
                track.duration_secs,
            );

            if let Some((score, lyrics)) = cand_synced
                && best_synced.as_ref().is_none_or(|(best, _)| score > *best)
            {
                best_synced = Some((score, lyrics));
            }
            if let Some((score, lyrics)) = cand_plain
                && best_plain.as_ref().is_none_or(|(best, _)| score > *best)
            {
                best_plain = Some((score, lyrics));
            }

            // Early exit on a high-confidence synced match (exact normalized title + close duration).
            if best_synced.as_ref().is_some_and(|(score, _)| *score >= 380) {
                break;
            }
        }

        Ok((best_synced.map(|(_, l)| l), best_plain.map(|(_, l)| l)))
    }

    /// Searches LRCLIB and returns the single best lyrics candidate (preferring synced).
    pub async fn search(&self, track: &Track) -> Result<Option<Lyrics>> {
        let (synced, plain) = self.search_pair(track).await?;
        Ok(synced.or(plain))
    }
}

/// Generates deduplicated LRCLIB candidate queries from a track's title and multi-P part name.
///
/// Bilibili's `track.artist` is usually the uploader (UP主) rather than the original singer,
/// so artist hints are extracted solely from `A - B` title patterns.
pub fn build_candidates(track: &Track) -> Vec<LrclibCandidateQuery> {
    let mut out = Vec::new();

    push_candidates_from_raw(&mut out, &track.raw_title);

    if track.page_count > 1 && !track.part_title.trim().is_empty() {
        push_candidates_from_raw(&mut out, &track.part_title);
    }

    if out.is_empty() && !track.title.trim().is_empty() {
        push_unique(&mut out, track.title.trim(), None);
    }

    out
}

fn push_candidates_from_raw(out: &mut Vec<LrclibCandidateQuery>, raw: &str) {
    let cleaned = clean_song_title(raw);
    if cleaned.is_empty() {
        return;
    }

    if let Some((artist, song)) = split_artist_track(&cleaned) {
        push_unique(out, song, Some(artist));
        push_unique(out, song, None);
    } else {
        // When `clean_song_title` extracted a `《...》` book title, try recovering `artist`
        // from the left side of `A - 《B》` in the raw title.
        if let Some((raw_left, _)) = split_artist_track(raw) {
            let clean_artist = strip_decorative_prefix(raw_left);
            if !clean_artist.is_empty() && clean_artist != cleaned {
                push_unique(out, &cleaned, Some(&clean_artist));
            }
        }
        push_unique(out, &cleaned, None);
    }
}

fn push_unique(out: &mut Vec<LrclibCandidateQuery>, track_name: &str, artist_name: Option<&str>) {
    let t = track_name.trim();
    if t.is_empty() {
        return;
    }
    let a = artist_name.map(str::trim).filter(|s| !s.is_empty());
    let exists = out.iter().any(|item| {
        item.track_name.eq_ignore_ascii_case(t)
            && match (item.artist_name.as_deref(), a) {
                (Some(lhs), Some(rhs)) => lhs.eq_ignore_ascii_case(rhs),
                (None, None) => true,
                _ => false,
            }
    });
    if !exists {
        out.push(LrclibCandidateQuery {
            track_name: t.to_owned(),
            artist_name: a.map(str::to_owned),
        });
    }
}

fn split_artist_track(s: &str) -> Option<(&str, &str)> {
    for sep in [" - ", " – ", " — ", "－"] {
        if let Some((left, right)) = s.split_once(sep) {
            let a = left.trim();
            let b = right.trim();
            if !a.is_empty() && !b.is_empty() {
                return Some((a, b));
            }
        }
    }
    None
}

fn strip_decorative_prefix(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth_cn = 0usize;
    let mut depth_en = 0usize;
    for ch in s.chars() {
        match ch {
            '【' => depth_cn += 1,
            '】' if depth_cn > 0 => depth_cn -= 1,
            '[' => depth_en += 1,
            ']' if depth_en > 0 => depth_en -= 1,
            _ if depth_cn == 0 && depth_en == 0 => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_owned()
}

/// Scores a single LRCLIB record against the queried title and expected track duration.
///
/// Returns `None` if the record is instrumental, lacks lyrics, or falls outside ±5s duration.
pub fn score_record(
    record: &LrclibRecord,
    query_track_name: &str,
    track_duration_secs: u64,
) -> Option<i64> {
    score_record_with_artist(record, query_track_name, None, track_duration_secs)
}

/// Scores a single LRCLIB record with an optional artist bonus (+40 on normalized exact match,
/// +20 on substring match).
pub fn score_record_with_artist(
    record: &LrclibRecord,
    query_track_name: &str,
    query_artist: Option<&str>,
    track_duration_secs: u64,
) -> Option<i64> {
    if record.instrumental || (!record.has_synced() && !record.has_plain()) {
        return None;
    }

    let mut score = 0i64;

    if track_duration_secs > 0 {
        let diff = (record.duration - track_duration_secs as f64).abs();
        if diff > DURATION_TOLERANCE_SECS {
            return None;
        }
        score += ((DURATION_TOLERANCE_SECS - diff).max(0.0) * 20.0).round() as i64;
    }

    if record.has_synced() {
        score += 200;
    }

    let norm_rec = normalize_for_match(&record.track_name);
    let norm_query = normalize_for_match(query_track_name);
    if !norm_rec.is_empty() && !norm_query.is_empty() {
        if norm_rec == norm_query {
            score += 100;
        } else if norm_rec.contains(&norm_query) || norm_query.contains(&norm_rec) {
            score += 30;
        }
    }

    if let Some(artist) = query_artist {
        let norm_rec_artist = normalize_for_match(&record.artist_name);
        let norm_query_artist = normalize_for_match(artist);
        if !norm_rec_artist.is_empty() && !norm_query_artist.is_empty() {
            if norm_rec_artist == norm_query_artist {
                score += 40;
            } else if norm_rec_artist.contains(&norm_query_artist)
                || norm_query_artist.contains(&norm_rec_artist)
            {
                score += 20;
            }
        }
    }

    Some(score)
}

/// A scored LRCLIB lyrics match paired with its numeric relevance score.
pub type ScoredLyrics = (i64, Lyrics);

/// A `(best_synced, best_plain)` pair picked from LRCLIB search results.
pub type ScoredLyricsPair = (Option<ScoredLyrics>, Option<ScoredLyrics>);

/// Picks the highest-scoring synced lyrics and plain lyrics independently from `records`.
pub fn pick_best_pair(
    records: &[LrclibRecord],
    query_track_name: &str,
    track_duration_secs: u64,
) -> ScoredLyricsPair {
    pick_best_pair_with_artist(records, query_track_name, None, track_duration_secs)
}

/// Picks the highest-scoring synced lyrics and plain lyrics using optional artist matching.
pub fn pick_best_pair_with_artist(
    records: &[LrclibRecord],
    query_track_name: &str,
    query_artist: Option<&str>,
    track_duration_secs: u64,
) -> ScoredLyricsPair {
    let mut best_synced: Option<ScoredLyrics> = None;
    let mut best_plain: Option<ScoredLyrics> = None;

    for record in records {
        let Some(score) =
            score_record_with_artist(record, query_track_name, query_artist, track_duration_secs)
        else {
            continue;
        };

        let mut used_synced = false;
        if let Some(raw_synced) = record.synced_lyrics.as_deref()
            && !raw_synced.trim().is_empty()
        {
            let lines = parse_lrc(raw_synced);
            if !lines.is_empty() {
                used_synced = true;
                if best_synced.as_ref().is_none_or(|(best, _)| score > *best) {
                    best_synced = Some((
                        score,
                        Lyrics {
                            source: LyricSource::Lrclib { id: record.id },
                            synced: true,
                            lines,
                            offset_ms: 0,
                        },
                    ));
                }
            }
        }

        if !used_synced
            && let Some(raw_plain) = record.plain_lyrics.as_deref()
            && !raw_plain.trim().is_empty()
        {
            let lines = from_plain_text(raw_plain);
            if !lines.is_empty() && best_plain.as_ref().is_none_or(|(best, _)| score > *best) {
                best_plain = Some((
                    score,
                    Lyrics {
                        source: LyricSource::Lrclib { id: record.id },
                        synced: false,
                        lines,
                        offset_ms: 0,
                    },
                ));
            }
        }
    }

    (best_synced, best_plain)
}

fn normalize_for_match(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_track(
        raw_title: &str,
        duration_secs: u64,
        page_count: u32,
        part_title: &str,
    ) -> Track {
        Track {
            id: "BV1test:1".into(),
            bvid: "BV1test".into(),
            aid: 1,
            cid: 1,
            part_index: 1,
            part_title: part_title.into(),
            raw_title: raw_title.into(),
            title: clean_song_title(raw_title),
            artist: "某位搬运UP主".into(),
            duration_secs,
            cover: String::new(),
            folder_id: 1,
            page_count,
        }
    }

    #[test]
    fn builds_candidates_from_artist_split_book_title_and_multip() {
        let track = sample_track("周杰伦 - 晴天（无损音质）", 269, 1, "");
        let cands = build_candidates(&track);
        assert_eq!(
            cands,
            vec![
                LrclibCandidateQuery {
                    track_name: "晴天".into(),
                    artist_name: Some("周杰伦".into()),
                },
                LrclibCandidateQuery {
                    track_name: "晴天".into(),
                    artist_name: None,
                },
            ]
        );

        let book_track = sample_track("【Hi-Res】YOASOBI - 《夜に駆ける》Official MV", 261, 1, "");
        let book_cands = build_candidates(&book_track);
        assert_eq!(
            book_cands,
            vec![
                LrclibCandidateQuery {
                    track_name: "夜に駆ける".into(),
                    artist_name: Some("YOASOBI".into()),
                },
                LrclibCandidateQuery {
                    track_name: "夜に駆ける".into(),
                    artist_name: None,
                },
            ]
        );

        let multip = sample_track("精选歌切合集", 200, 3, "打上花火 (Live)");
        let multip_cands = build_candidates(&multip);
        assert!(multip_cands.iter().any(|q| q.track_name == "打上花火"));
    }

    #[test]
    fn scores_and_filters_lrclib_fixture_records() {
        let fixture = r#"[
            {
                "id": 10,
                "trackName": "晴天",
                "artistName": "周杰伦",
                "duration": 269.0,
                "instrumental": true,
                "syncedLyrics": "[00:01.00]inst",
                "plainLyrics": "inst"
            },
            {
                "id": 20,
                "trackName": "晴天",
                "artistName": "周杰伦",
                "duration": 276.0,
                "instrumental": false,
                "syncedLyrics": "[00:01.00]too far",
                "plainLyrics": "too far"
            },
            {
                "id": 30,
                "trackName": "晴天 (Live)",
                "artistName": "周杰伦",
                "duration": 272.0,
                "instrumental": false,
                "syncedLyrics": null,
                "plainLyrics": "纯文本第一行\n纯文本第二行"
            },
            {
                "id": 40,
                "trackName": "晴天",
                "artistName": "周杰伦",
                "duration": 268.5,
                "instrumental": false,
                "syncedLyrics": "[00:10.00]故事的小黄花\n[00:14.00]从出生那年就飘着",
                "plainLyrics": "故事的小黄花"
            }
        ]"#;

        let records: Vec<LrclibRecord> = serde_json::from_str(fixture).unwrap();
        assert_eq!(score_record(&records[0], "晴天", 269), None);
        assert_eq!(score_record(&records[1], "晴天", 269), None);

        let (best_synced, best_plain) = pick_best_pair(&records, "晴天", 269);
        let (synced_score, synced) = best_synced.unwrap();
        assert_eq!(synced.source, LyricSource::Lrclib { id: 40 });
        assert!(synced.synced);
        assert_eq!(synced.lines.len(), 2);
        assert_eq!(synced_score, 390);

        let (_, plain) = best_plain.unwrap();
        assert_eq!(plain.source, LyricSource::Lrclib { id: 30 });
        assert!(!plain.synced);
        assert_eq!(plain.lines.len(), 2);

        // Artist bonus (+40) distinguishes same-titled tracks by different artists.
        let with_artist = score_record_with_artist(&records[3], "晴天", Some("周杰伦"), 269).unwrap();
        let other_artist = score_record_with_artist(&records[3], "晴天", Some("其他人"), 269).unwrap();
        assert_eq!(with_artist, other_artist + 40);
    }
}
