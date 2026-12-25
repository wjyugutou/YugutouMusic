use crate::models::{PlayMode, Track};

/// 支持顺序、循环全部、循环一和洗牌模式的跨平台播放队列.
#[derive(Debug, Clone, Default)]
pub struct PlayQueue {
    tracks: Vec<Track>,
    current_index: Option<usize>,
    mode: PlayMode,
    history: Vec<usize>,
}

impl PlayQueue {
    pub fn new(tracks: Vec<Track>, mode: PlayMode) -> Self {
        let current_index = (!tracks.is_empty()).then_some(0);
        Self {
            tracks,
            current_index,
            mode,
            history: Vec::new(),
        }
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn mode(&self) -> PlayMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: PlayMode) {
        self.mode = mode;
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current_index
    }

    pub fn current(&self) -> Option<&Track> {
        self.current_index.and_then(|idx| self.tracks.get(idx))
    }

    pub fn replace_tracks(&mut self, tracks: Vec<Track>, select_id: Option<&str>) {
        self.history.clear();
        self.current_index = select_id
            .and_then(|id| tracks.iter().position(|t| t.id == id))
            .or_else(|| (!tracks.is_empty()).then_some(0));
        self.tracks = tracks;
    }

    /// Appends newly fetched tracks without resetting `current_index` or history.
    pub fn append_tracks(&mut self, new_tracks: Vec<Track>) {
        if new_tracks.is_empty() {
            return;
        }
        let was_empty = self.tracks.is_empty();
        self.tracks.extend(new_tracks);
        if was_empty {
            self.current_index = Some(0);
        }
    }

    pub fn select_index(&mut self, index: usize) -> Option<&Track> {
        if index >= self.tracks.len() {
            return None;
        }
        if let Some(prev) = self.current_index
            && prev != index
        {
            self.history.push(prev);
        }
        self.current_index = Some(index);
        self.tracks.get(index)
    }

    pub fn select_id(&mut self, track_id: &str) -> Option<&Track> {
        let idx = self.tracks.iter().position(|t| t.id == track_id)?;
        self.select_index(idx)
    }

    /// Advances to the next track. When `auto_advance` is true and mode is `LoopOne`,
    /// stays on the current track.
    pub fn next(&mut self, auto_advance: bool) -> Option<&Track> {
        let len = self.tracks.len();
        if len == 0 {
            return None;
        }
        let cur = self.current_index.unwrap_or(0);
        if auto_advance && self.mode == PlayMode::LoopOne {
            self.current_index = Some(cur);
            return self.tracks.get(cur);
        }

        let next_idx = match self.mode {
            PlayMode::Sequential => {
                if cur + 1 < len {
                    cur + 1
                } else {
                    return None;
                }
            }
            PlayMode::LoopAll | PlayMode::LoopOne => (cur + 1) % len,
            PlayMode::Shuffle => {
                if len == 1 {
                    0
                } else {
                    let mut pick = fastrand::usize(..len);
                    if pick == cur {
                        pick = (pick + 1) % len;
                    }
                    pick
                }
            }
        };

        self.history.push(cur);
        self.current_index = Some(next_idx);
        self.tracks.get(next_idx)
    }

    /// Moves to the previous track (uses shuffle history when available).
    pub fn prev(&mut self) -> Option<&Track> {
        let len = self.tracks.len();
        if len == 0 {
            return None;
        }
        if let Some(last) = self.history.pop()
            && last < len
        {
            self.current_index = Some(last);
            return self.tracks.get(last);
        }
        let cur = self.current_index.unwrap_or(0);
        let prev_idx = if cur == 0 { len - 1 } else { cur - 1 };
        self.current_index = Some(prev_idx);
        self.tracks.get(prev_idx)
    }

    /// Filters tracks by song title, raw title, artist, or BVID (case-insensitive).
    pub fn filter_indices(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return (0..self.tracks.len()).collect();
        }
        self.tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.title.to_lowercase().contains(&q)
                    || t.raw_title.to_lowercase().contains(&q)
                    || t.artist.to_lowercase().contains(&q)
                    || t.bvid.to_lowercase().contains(&q)
            })
            .map(|(idx, _)| idx)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tracks() -> Vec<Track> {
        (1..=3)
            .map(|i| Track {
                id: format!("BV{i}:{i}"),
                bvid: format!("BV{i}"),
                aid: i,
                cid: i,
                part_index: 1,
                part_title: String::new(),
                raw_title: format!("Raw Song {i}"),
                title: format!("Song {i}"),
                artist: format!("Artist {i}"),
                duration_secs: 180 + i * 10,
                cover: String::new(),
                folder_id: 100,
                page_count: 1,
            })
            .collect()
    }

    #[test]
    fn loops_and_steps_back() {
        let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
        assert_eq!(q.current().unwrap().title, "Song 1");
        assert_eq!(q.next(true).unwrap().title, "Song 2");
        assert_eq!(q.next(true).unwrap().title, "Song 3");
        assert_eq!(q.next(true).unwrap().title, "Song 1");
        assert_eq!(q.prev().unwrap().title, "Song 3");
    }

    #[test]
    fn loop_one_repeats_on_auto_advance_but_skips_on_manual_next() {
        let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopOne);
        assert_eq!(q.next(true).unwrap().title, "Song 1");
        assert_eq!(q.next(false).unwrap().title, "Song 2");
    }

    #[test]
    fn sequential_stops_at_end() {
        let mut q = PlayQueue::new(sample_tracks(), PlayMode::Sequential);
        assert_eq!(q.next(true).unwrap().title, "Song 2");
        assert_eq!(q.next(true).unwrap().title, "Song 3");
        assert!(q.next(true).is_none());
    }

    #[test]
    fn filters_by_title_artist_or_bvid() {
        let q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
        assert_eq!(q.filter_indices("artist 2"), vec![1]);
        assert_eq!(q.filter_indices("bv3"), vec![2]);
        assert_eq!(q.filter_indices(""), vec![0, 1, 2]);
    }

    #[test]
    fn append_tracks_preserves_current_selection_and_history() {
        let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
        assert_eq!(q.next(true).unwrap().title, "Song 2");
        let extra = Track {
            id: "BV4:4".into(),
            bvid: "BV4".into(),
            aid: 4,
            cid: 4,
            part_index: 1,
            part_title: String::new(),
            raw_title: "Raw Song 4".into(),
            title: "Song 4".into(),
            artist: "Artist 4".into(),
            duration_secs: 200,
            cover: String::new(),
            folder_id: 100,
            page_count: 1,
        };
        q.append_tracks(vec![extra]);
        assert_eq!(q.len(), 4);
        assert_eq!(q.current_index(), Some(1));
        assert_eq!(q.prev().unwrap().title, "Song 1");
    }
}
