use std::rc::Rc;

use yugutou_music_core::Track;
use nsh_core::prelude::*;

use super::{AppStore, LyricsState};

impl AppStore {
    pub(super) fn sync_active_lyric_index(&self, pos_ms: u64) {
        let next_idx = self
            .lyrics
            .with_untracked(|opt| opt.as_ref().and_then(|l| l.line_index_at(pos_ms)));
        if self.active_lyric_index.get_untracked() != next_idx {
            self.active_lyric_index.set(next_idx);
        }
    }

    /// Returns the currently active synced lyric line index.
    pub fn current_lyric_index(&self) -> Option<usize> {
        self.active_lyric_index.get()
    }

    /// Seeks playback to the timestamp of lyric line `idx` (accounting for `offset_ms`).
    pub fn seek_to_lyric(&self, idx: usize) {
        let Some(lyrics) = self.lyrics.get_untracked() else {
            return;
        };
        if !lyrics.synced {
            return;
        }
        let Some(line) = lyrics.lines.get(idx) else {
            return;
        };
        let target_ms = (i128::from(line.start_ms) - i128::from(lyrics.offset_ms)).max(0) as u64;
        self.seek_to_ms(target_ms);
    }

    /// Forces a fresh remote lyrics lookup for the current track, bypassing local cache.
    pub fn refresh_lyrics(&self) {
        let Some(track) = self.current_track.get_untracked() else {
            return;
        };
        let play_gen = self.play_generation.get();
        self.load_lyrics((*track).clone(), play_gen, true);
    }

    pub(super) fn load_lyrics(&self, track: Track, play_gen: u64, force_refresh: bool) {
        if let Some(prev) = self.lyrics_task.borrow_mut().take() {
            prev.cancel();
        }
        self.lyrics.set(None);
        self.active_lyric_index.set(None);
        self.lyrics_state.set(LyricsState::Loading);

        let store = self.clone();
        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let service = store.lyrics_service.clone();
            let res = background(async move {
                if force_refresh {
                    service.refresh(&client, &track).await
                } else {
                    service.resolve(&client, &track).await
                }
            })
            .await;

            if store.play_generation.get() != play_gen {
                return;
            }

            match res {
                Ok(Ok(Some(lyrics))) => {
                    store.lyrics.set(Some(Rc::new(lyrics)));
                    store.sync_active_lyric_index(store.position_ms.get_untracked());
                    store.lyrics_state.set(LyricsState::Ready);
                }
                Ok(Ok(None)) => {
                    store.lyrics.set(None);
                    store.active_lyric_index.set(None);
                    store.lyrics_state.set(LyricsState::NotFound);
                }
                Ok(Err(err)) => {
                    store.lyrics.set(None);
                    store.active_lyric_index.set(None);
                    store.lyrics_state.set(LyricsState::Error(err.to_string()));
                }
                Err(err) => {
                    store.lyrics.set(None);
                    store.active_lyric_index.set(None);
                    store.lyrics_state.set(LyricsState::Error(err.to_string()));
                }
            }
        });

        *self.lyrics_task.borrow_mut() = Some(task);
    }
}
