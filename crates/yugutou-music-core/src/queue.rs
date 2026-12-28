use std::collections::{HashSet, VecDeque};

use crate::models::{PlayMode, Track};

/// Maximum number of previously played track indices retained for `prev()` backtracking.
pub const MAX_HISTORY_LEN: usize = 200;

/// 支持顺序、循环全部、循环一和 Fisher-Yates 洗牌袋模式的跨平台播放队列.
#[derive(Debug, Clone, Default)]
pub struct PlayQueue {
    tracks: Vec<Track>,
    current_index: Option<usize>,
    mode: PlayMode,
    history: VecDeque<usize>,
    shuffle_order: Vec<usize>,
    shuffle_pos: usize,
}

impl PlayQueue {
    pub fn new(tracks: Vec<Track>, mode: PlayMode) -> Self {
        let current_index = (!tracks.is_empty()).then_some(0);
        let mut queue = Self {
            tracks,
            current_index,
            mode,
            history: VecDeque::new(),
            shuffle_order: Vec::new(),
            shuffle_pos: 0,
        };
        if mode == PlayMode::Shuffle && !queue.tracks.is_empty() {
            queue.rebuild_shuffle_order(None, true);
        }
        queue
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
        let prev_mode = self.mode;
        self.mode = mode;
        if mode == PlayMode::Shuffle
            && (prev_mode != PlayMode::Shuffle || self.shuffle_order.len() != self.tracks.len())
            && !self.tracks.is_empty()
        {
            self.rebuild_shuffle_order(None, true);
        }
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
        if self.mode == PlayMode::Shuffle && !self.tracks.is_empty() {
            self.rebuild_shuffle_order(None, true);
        } else {
            self.shuffle_order.clear();
            self.shuffle_pos = 0;
        }
    }

    /// Appends newly fetched tracks without resetting `current_index` or history.
    pub fn append_tracks(&mut self, new_tracks: Vec<Track>) {
        if new_tracks.is_empty() {
            return;
        }
        let old_len = self.tracks.len();
        let was_empty = old_len == 0;
        self.tracks.extend(new_tracks);
        if was_empty {
            self.current_index = Some(0);
            if self.mode == PlayMode::Shuffle {
                self.rebuild_shuffle_order(None, true);
            }
        } else if self.mode == PlayMode::Shuffle {
            if self.shuffle_order.len() != old_len {
                self.rebuild_shuffle_order(None, true);
            } else {
                // Insert new indices randomly into the remaining unplayed portion of the bag.
                for new_idx in old_len..self.tracks.len() {
                    let insert_min = (self.shuffle_pos + 1).min(self.shuffle_order.len());
                    let insert_pos =
                        insert_min + fastrand::usize(..=(self.shuffle_order.len() - insert_min));
                    self.shuffle_order.insert(insert_pos, new_idx);
                }
            }
        }
    }

    /// Expands or replaces all entries matching `bvid` in-place with `pages` (e.g. multi-P expansion),
    /// preserving `current_index`, playback history, and the shuffle bag wherever possible.
    pub fn replace_bvid_tracks(&mut self, bvid: &str, pages: Vec<Track>) {
        if pages.is_empty() {
            return;
        }
        let Some(first_pos) = self.tracks.iter().position(|t| t.bvid == bvid) else {
            return;
        };

        let old_tracks = std::mem::take(&mut self.tracks);
        let page_count = pages.len();
        let mut new_tracks = Vec::with_capacity(old_tracks.len() + page_count);
        let mut old_to_new: Vec<Option<usize>> = vec![None; old_tracks.len()];
        let mut inserted_pages = false;
        let mut inserted_start = 0usize;

        for (old_idx, track) in old_tracks.into_iter().enumerate() {
            if track.bvid == bvid {
                if !inserted_pages {
                    inserted_start = new_tracks.len();
                    new_tracks.extend(pages.iter().cloned());
                    inserted_pages = true;
                }
                let mapped = if track.cid > 0 {
                    pages
                        .iter()
                        .position(|p| p.cid == track.cid)
                        .map(|offset| inserted_start + offset)
                        .unwrap_or(inserted_start)
                } else {
                    inserted_start
                };
                old_to_new[old_idx] = Some(mapped);
            } else {
                let new_idx = new_tracks.len();
                old_to_new[old_idx] = Some(new_idx);
                new_tracks.push(track);
            }
        }

        let _ = first_pos;
        self.tracks = new_tracks;

        // Remap `current_index`.
        self.current_index = self
            .current_index
            .and_then(|idx| old_to_new.get(idx).copied().flatten())
            .or_else(|| (!self.tracks.is_empty()).then_some(0));

        // Remap `history` without leaving stale/out-of-bounds indices.
        let mut remapped_history = VecDeque::with_capacity(self.history.len());
        for old_idx in self.history.drain(..) {
            if let Some(new_idx) = old_to_new.get(old_idx).copied().flatten()
                && remapped_history.back() != Some(&new_idx)
            {
                remapped_history.push_back(new_idx);
            }
        }
        self.history = remapped_history;

        // Remap `shuffle_order` if active, inserting additional multi-P pages into unplayed tail.
        if self.mode == PlayMode::Shuffle && !self.tracks.is_empty() {
            if self.shuffle_order.is_empty() {
                self.rebuild_shuffle_order(None, true);
            } else {
                let mut seen = HashSet::with_capacity(self.tracks.len());
                let mut new_order = Vec::with_capacity(self.tracks.len());
                for old_idx in self.shuffle_order.drain(..) {
                    if let Some(new_idx) = old_to_new.get(old_idx).copied().flatten()
                        && seen.insert(new_idx)
                    {
                        new_order.push(new_idx);
                    }
                }

                let cur_pos = self
                    .current_index
                    .and_then(|cur| new_order.iter().position(|&x| x == cur))
                    .unwrap_or(0);

                for idx in 0..self.tracks.len() {
                    if seen.insert(idx) {
                        let insert_min = (cur_pos + 1).min(new_order.len());
                        let insert_pos =
                            insert_min + fastrand::usize(..=(new_order.len() - insert_min));
                        new_order.insert(insert_pos, idx);
                    }
                }

                if new_order.len() == self.tracks.len() {
                    self.shuffle_order = new_order;
                    self.shuffle_pos = self
                        .current_index
                        .and_then(|cur| self.shuffle_order.iter().position(|&x| x == cur))
                        .unwrap_or(0);
                } else {
                    self.rebuild_shuffle_order(None, true);
                }
            }
        } else {
            self.shuffle_order.clear();
            self.shuffle_pos = 0;
        }
    }

    pub fn select_index(&mut self, index: usize) -> Option<&Track> {
        if index >= self.tracks.len() {
            return None;
        }
        if let Some(prev) = self.current_index
            && prev != index
        {
            self.push_history(prev);
        }
        self.current_index = Some(index);
        if self.mode == PlayMode::Shuffle {
            self.sync_shuffle_pos(index);
        }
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
                    if self.shuffle_order.len() != len {
                        self.rebuild_shuffle_order(None, true);
                    }
                    if self.shuffle_pos + 1 < self.shuffle_order.len() {
                        self.shuffle_pos += 1;
                        self.shuffle_order[self.shuffle_pos]
                    } else {
                        // Finished one full round: reshuffle a fresh bag ensuring the first
                        // track of the new round differs from the last track of the previous round.
                        self.rebuild_shuffle_order(Some(cur), false);
                        self.shuffle_pos = 0;
                        self.shuffle_order[0]
                    }
                }
            }
        };

        self.push_history(cur);
        self.current_index = Some(next_idx);
        self.tracks.get(next_idx)
    }

    /// Moves to the previous track (uses bounded history first, then shuffle bag / sequential order).
    pub fn prev(&mut self) -> Option<&Track> {
        let len = self.tracks.len();
        if len == 0 {
            return None;
        }
        while let Some(last) = self.history.pop_back() {
            if last < len {
                self.current_index = Some(last);
                if self.mode == PlayMode::Shuffle {
                    self.sync_shuffle_pos(last);
                }
                return self.tracks.get(last);
            }
        }

        if self.mode == PlayMode::Shuffle && self.shuffle_order.len() == len {
            self.shuffle_pos = if self.shuffle_pos == 0 {
                len - 1
            } else {
                self.shuffle_pos - 1
            };
            let prev_idx = self.shuffle_order[self.shuffle_pos];
            self.current_index = Some(prev_idx);
            return self.tracks.get(prev_idx);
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

    fn push_history(&mut self, idx: usize) {
        self.history.push_back(idx);
        while self.history.len() > MAX_HISTORY_LEN {
            self.history.pop_front();
        }
    }

    fn sync_shuffle_pos(&mut self, track_idx: usize) {
        if self.shuffle_order.len() != self.tracks.len() {
            self.rebuild_shuffle_order(None, true);
        } else if let Some(pos) = self.shuffle_order.iter().position(|&x| x == track_idx) {
            self.shuffle_pos = pos;
        }
    }

    fn rebuild_shuffle_order(&mut self, avoid_first: Option<usize>, pin_current_at_start: bool) {
        let len = self.tracks.len();
        if len == 0 {
            self.shuffle_order.clear();
            self.shuffle_pos = 0;
            return;
        }

        let mut order: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            let j = fastrand::usize(..=i);
            order.swap(i, j);
        }

        if pin_current_at_start {
            if let Some(cur) = self.current_index
                && let Some(pos) = order.iter().position(|&x| x == cur)
            {
                order.swap(0, pos);
            }
        } else if len > 1
            && let Some(avoid) = avoid_first
            && order[0] == avoid
        {
            let swap_idx = 1 + fastrand::usize(..(len - 1));
            order.swap(0, swap_idx);
        }

        self.shuffle_order = order;
        self.shuffle_pos = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_track(bvid: &str, cid: u64, title: &str, artist: &str) -> Track {
        Track {
            id: Track::make_id(bvid, cid),
            bvid: bvid.into(),
            aid: cid,
            cid,
            part_index: 1,
            part_title: String::new(),
            raw_title: format!("Raw {title}"),
            title: title.into(),
            artist: artist.into(),
            duration_secs: 180,
            cover: String::new(),
            folder_id: 100,
            page_count: 1,
        }
    }

    fn sample_tracks() -> Vec<Track> {
        (1..=3)
            .map(|i| {
                make_track(
                    &format!("BV{i}"),
                    i,
                    &format!("Song {i}"),
                    &format!("Artist {i}"),
                )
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
        let extra = make_track("BV4", 4, "Song 4", "Artist 4");
        q.append_tracks(vec![extra]);
        assert_eq!(q.len(), 4);
        assert_eq!(q.current_index(), Some(1));
        assert_eq!(q.prev().unwrap().title, "Song 1");
    }

    #[test]
    fn fisher_yates_shuffle_bag_visits_every_track_once_per_round_without_boundary_repeat() {
        let tracks: Vec<Track> = (1..=8)
            .map(|i| make_track(&format!("BV{i}"), i, &format!("Song {i}"), "Artist"))
            .collect();
        let mut q = PlayQueue::new(tracks, PlayMode::Shuffle);

        // Round 1: initial current + 7 `next()` calls must cover all 8 unique indices.
        let mut round1 = vec![q.current_index().unwrap()];
        for _ in 0..7 {
            q.next(true).unwrap();
            round1.push(q.current_index().unwrap());
        }
        let unique1: HashSet<usize> = round1.iter().copied().collect();
        assert_eq!(unique1.len(), 8);

        let last_of_round1 = *round1.last().unwrap();

        // Round 2: first track must differ from last track of round 1, and cover all 8 unique indices.
        let mut round2 = Vec::new();
        for _ in 0..8 {
            q.next(true).unwrap();
            round2.push(q.current_index().unwrap());
        }
        assert_ne!(round2[0], last_of_round1);
        let unique2: HashSet<usize> = round2.iter().copied().collect();
        assert_eq!(unique2.len(), 8);

        // Stepping backward walks back through the played shuffle sequence.
        let prev_id = q.prev().unwrap().id.clone();
        assert_eq!(prev_id, q.tracks()[round2[6]].id);
    }

    #[test]
    fn history_is_bounded_to_max_len() {
        let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
        for _ in 0..(MAX_HISTORY_LEN + 50) {
            q.next(true);
        }
        assert_eq!(q.history.len(), MAX_HISTORY_LEN);
    }

    #[test]
    fn replace_bvid_tracks_expands_in_place_and_preserves_cursor_and_shuffle_bag() {
        let tracks = vec![
            make_track("BV1", 10, "Song 1", "A"),
            make_track("BV2", 0, "MultiP Album", "B"),
            make_track("BV3", 30, "Song 3", "C"),
        ];
        let mut q = PlayQueue::new(tracks, PlayMode::Shuffle);
        // Select BV3 (index 2) before expanding BV2 (index 1).
        q.select_id("BV3:30").unwrap();
        assert_eq!(q.current().unwrap().id, "BV3:30");

        let pages = vec![
            make_track("BV2", 201, "Part 1", "B"),
            make_track("BV2", 202, "Part 2", "B"),
            make_track("BV2", 203, "Part 3", "B"),
        ];
        q.replace_bvid_tracks("BV2", pages);

        assert_eq!(q.len(), 5);
        assert_eq!(q.current().unwrap().id, "BV3:30");
        assert_eq!(q.current_index(), Some(4));
        assert_eq!(q.shuffle_order.len(), 5);
        let shuffle_unique: HashSet<usize> = q.shuffle_order.iter().copied().collect();
        assert_eq!(shuffle_unique.len(), 5);
        assert_eq!(q.shuffle_order[q.shuffle_pos], 4);

        // Expanding the currently playing `cid == 0` entry keeps cursor on its first expanded page.
        let tracks2 = vec![
            make_track("BV1", 10, "Song 1", "A"),
            make_track("BV2", 0, "MultiP Album", "B"),
        ];
        let mut q2 = PlayQueue::new(tracks2, PlayMode::LoopAll);
        q2.select_index(1).unwrap();
        q2.replace_bvid_tracks(
            "BV2",
            vec![
                make_track("BV2", 201, "Part 1", "B"),
                make_track("BV2", 202, "Part 2", "B"),
            ],
        );
        assert_eq!(q2.len(), 3);
        assert_eq!(q2.current().unwrap().id, "BV2:201");
        assert_eq!(q2.current_index(), Some(1));
    }
}
