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

    /// Appends newly fetched tracks (deduplicated by `track.id`) without resetting `current_index` or history.
    pub fn append_tracks(&mut self, new_tracks: Vec<Track>) {
        if new_tracks.is_empty() {
            return;
        }
        let mut seen: HashSet<String> = self.tracks.iter().map(|t| t.id.clone()).collect();
        let deduped: Vec<Track> = new_tracks
            .into_iter()
            .filter(|t| seen.insert(t.id.clone()))
            .collect();
        if deduped.is_empty() {
            return;
        }
        let old_len = self.tracks.len();
        let was_empty = old_len == 0;
        self.tracks.extend(deduped);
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
mod tests;
