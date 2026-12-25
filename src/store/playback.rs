use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use apm_core::{AudioCache, Track};
use nsh_core::audio::{AudioEvent, PlayerSettings};
use nsh_core::prelude::*;

use crate::format::format_bytes;

use super::{AppStore, LyricsState, format_apm_error};

/// Playback lifecycle state machine synchronized with `MediaSession`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaybackPhase {
    Idle,
    Preparing { track_id: String, auto_play: bool },
    Buffering { track_id: String },
    Playing { track_id: String },
    Paused { track_id: String },
    Failed { track_id: String, reason: String },
}

impl PlaybackPhase {
    pub const fn is_playing(&self) -> bool {
        matches!(self, Self::Playing { .. })
    }

    pub const fn is_buffering(&self) -> bool {
        matches!(self, Self::Preparing { .. } | Self::Buffering { .. })
    }

    pub const fn media_state(&self) -> MediaSessionPlaybackState {
        match self {
            Self::Idle => MediaSessionPlaybackState::None,
            Self::Playing { .. }
            | Self::Buffering { .. }
            | Self::Preparing {
                auto_play: true, ..
            } => MediaSessionPlaybackState::Playing,
            Self::Preparing {
                auto_play: false, ..
            }
            | Self::Paused { .. }
            | Self::Failed { .. } => MediaSessionPlaybackState::Paused,
        }
    }
}

impl AppStore {
    pub(super) fn install_media_session_handlers(&self) {
        let s_play = self.clone();
        set_media_action_handler(MediaSessionAction::Play, move || {
            s_play.resume_or_play();
        });

        let s_pause = self.clone();
        set_media_action_handler(MediaSessionAction::Pause, move || {
            s_pause.pause();
        });

        let s_stop = self.clone();
        set_media_action_handler(MediaSessionAction::Stop, move || {
            s_stop.stop();
        });
    }

    fn apply_playback_phase(&self, phase: PlaybackPhase) {
        let is_playing = phase.is_playing();
        let is_buffering = phase.is_buffering();
        let media_state = phase.media_state();
        self.playback_phase.set(phase);
        if self.is_playing.get_untracked() != is_playing {
            self.is_playing.set(is_playing);
        }
        if self.is_buffering.get_untracked() != is_buffering {
            self.is_buffering.set(is_buffering);
        }
        set_media_playback_state(media_state);
    }

    pub fn current_track(&self) -> Option<Rc<Track>> {
        self.current_track.get()
    }

    pub fn effective_position_secs(&self) -> u64 {
        self.ui
            .scrub_preview_secs
            .get()
            .unwrap_or_else(|| self.position_secs.get())
    }

    /// Updates in-memory volume and active player without persisting to disk (for slider dragging).
    pub fn set_volume_live(&self, volume: f32) {
        let next = volume.clamp(0.0, 1.0);
        if next > 0.001 {
            self.pre_mute_volume.set(next);
        }
        self.volume.set(next);
        if let Some(player) = self.active_player.borrow().as_ref() {
            let mut settings = player.settings();
            settings.volume = next;
            player.set_settings(settings);
        }
    }

    /// Updates volume and persists it to storage (for buttons and slider release).
    pub fn set_volume(&self, volume: f32) {
        self.set_volume_live(volume);
        self.persist();
    }

    pub fn toggle_mute(&self) {
        let cur = self.volume.get_untracked();
        if cur > 0.001 {
            self.pre_mute_volume.set(cur);
            self.set_volume(0.0);
        } else {
            let restore = self.pre_mute_volume.get_untracked().clamp(0.1, 1.0);
            self.set_volume(restore);
        }
    }

    pub fn adjust_volume(&self, delta: f32) {
        self.set_volume(self.volume.get_untracked() + delta);
    }

    pub fn seek_to(&self, target_secs: u64) {
        self.seek_to_ms(target_secs.saturating_mul(1000));
    }

    pub fn seek_to_ms(&self, target_ms: u64) {
        let dur_ms = self.duration_secs.get_untracked().saturating_mul(1000);
        let target = if dur_ms > 0 {
            target_ms.min(dur_ms)
        } else {
            target_ms
        };
        self.ui.clear_scrub_preview();
        self.position_ms.set(target);
        self.position_secs.set(target / 1000);
        self.sync_active_lyric_index(target);
        if let Some(player) = self.active_player.borrow().as_ref() {
            player.seek(Duration::from_millis(target));
        }
    }

    pub fn seek_relative(&self, delta_secs: i64) {
        let cur = self.position_secs.get_untracked() as i64;
        let dur = self.duration_secs.get_untracked() as i64;
        let target = (cur + delta_secs).clamp(0, dur.max(0)) as u64;
        self.seek_to(target);
    }

    /// Plays a specific track by ID: syncs the browsing folder into the playback queue if needed,
    /// resolves/caches the DASH audio stream via `apm-core`, hands the local `file://` URI to
    /// NSH's native `AudioPlayer`, and updates `MediaSession`.
    pub fn play_track_by_id(&self, track_id: &str) {
        let browse_folder_id = self.selected_folder_id.get_untracked();
        let same_folder =
            browse_folder_id.is_some() && self.queue_folder_id.get() == browse_folder_id;

        let track = {
            let mut q = self.queue.borrow_mut();
            if same_folder && let Some(t) = q.select_id(track_id).cloned() {
                Some(t)
            } else {
                let browse_tracks = self.tracks.get_untracked();
                if browse_tracks.iter().any(|t| t.id == track_id) {
                    q.replace_tracks(browse_tracks, Some(track_id));
                    self.queue_folder_id.set(browse_folder_id);
                    q.current().cloned()
                } else {
                    q.select_id(track_id).cloned()
                }
            }
        };
        self.sync_has_tracks();
        let Some(track) = track else {
            return;
        };
        self.start_playback(track);
    }

    pub fn play_all_from_start(&self) {
        let browse_folder_id = self.selected_folder_id.get_untracked();
        let browse_tracks = self.tracks.get_untracked();
        let first = {
            let mut q = self.queue.borrow_mut();
            if !browse_tracks.is_empty() {
                q.replace_tracks(browse_tracks, None);
                self.queue_folder_id.set(browse_folder_id);
                q.current().cloned()
            } else {
                q.select_index(0).cloned()
            }
        };
        self.sync_has_tracks();
        if let Some(track) = first {
            self.start_playback(track);
        }
    }

    pub fn next_track(&self, auto_advance: bool) {
        let next = self.queue.borrow_mut().next(auto_advance).cloned();
        if let Some(track) = next {
            self.start_playback(track);
        } else {
            self.stop();
            self.status_message.set("播放列表已结束".into());
        }
    }

    pub fn prev_track(&self) {
        let prev = self.queue.borrow_mut().prev().cloned();
        if let Some(track) = prev {
            self.start_playback(track);
        }
    }

    pub fn toggle_play_pause(&self) {
        match self.playback_phase.get_untracked() {
            PlaybackPhase::Playing { .. }
            | PlaybackPhase::Buffering { .. }
            | PlaybackPhase::Preparing {
                auto_play: true, ..
            } => {
                self.pause();
            }
            PlaybackPhase::Preparing {
                auto_play: false, ..
            }
            | PlaybackPhase::Paused { .. }
            | PlaybackPhase::Failed { .. }
            | PlaybackPhase::Idle => {
                self.resume_or_play();
            }
        }
    }

    pub fn pause(&self) {
        match self.playback_phase.get_untracked() {
            PlaybackPhase::Preparing {
                track_id,
                auto_play: true,
            } => {
                self.apply_playback_phase(PlaybackPhase::Preparing {
                    track_id,
                    auto_play: false,
                });
                self.status_message
                    .set("已暂停，音频准备好后将保持暂停".into());
                return;
            }
            PlaybackPhase::Preparing {
                auto_play: false, ..
            }
            | PlaybackPhase::Idle => {
                return;
            }
            _ => {}
        }
        if let Some(player) = self.active_player.borrow().as_ref() {
            player.pause();
        }
        if let Some(track_id) = self.current_track_id.get_untracked() {
            self.apply_playback_phase(PlaybackPhase::Paused { track_id });
        } else {
            self.apply_playback_phase(PlaybackPhase::Idle);
        }
    }

    pub fn resume_or_play(&self) {
        match self.playback_phase.get_untracked() {
            PlaybackPhase::Preparing {
                track_id,
                auto_play: false,
            } => {
                self.apply_playback_phase(PlaybackPhase::Preparing {
                    track_id,
                    auto_play: true,
                });
                self.status_message
                    .set("已恢复，音频准备好后将自动播放".into());
                return;
            }
            PlaybackPhase::Preparing {
                auto_play: true, ..
            } => {
                return;
            }
            _ => {}
        }

        if let Some(player) = self.active_player.borrow().as_ref() {
            player.play();
            if let Some(track_id) = self.current_track_id.get_untracked() {
                self.apply_playback_phase(PlaybackPhase::Playing { track_id });
            }
            return;
        }
        if let Some(cur) = self.queue.borrow().current().cloned() {
            self.start_playback(cur);
        } else {
            self.play_all_from_start();
        }
    }

    pub fn stop(&self) {
        self.play_generation
            .set(self.play_generation.get().wrapping_add(1));
        if let Some(task) = self.playback_task.borrow_mut().take() {
            task.cancel();
        }
        if let Some(task) = self.lyrics_task.borrow_mut().take() {
            task.cancel();
        }
        if let Some(player) = self.active_player.borrow_mut().take() {
            player.close();
        }
        self.position_secs.set(0);
        self.position_ms.set(0);
        self.lyrics.set(None);
        self.active_lyric_index.set(None);
        self.lyrics_state.set(LyricsState::Idle);
        self.apply_playback_phase(PlaybackPhase::Idle);
    }

    fn start_playback(&self, track: Track) {
        let play_gen = self.play_generation.get().wrapping_add(1);
        self.play_generation.set(play_gen);

        if let Some(task) = self.playback_task.borrow_mut().take() {
            task.cancel();
        }
        if let Some(prev) = self.active_player.borrow_mut().take() {
            prev.close();
        }

        let clean = self.clean_titles.get_untracked();
        let display_name = track.display_title(clean).to_owned();
        let track_id = track.id.clone();
        let album = self
            .folders
            .with_untracked(|list| {
                list.iter()
                    .find(|f| f.id == track.folder_id)
                    .or_else(|| {
                        let fid = self.selected_folder_id.get_untracked()?;
                        list.iter().find(|f| f.id == fid)
                    })
                    .map(|f| f.title.clone())
            })
            .unwrap_or_else(|| "B站收藏夹".into());

        self.current_track_id.set(Some(track_id.clone()));
        self.current_track.set(Some(Rc::new(track.clone())));
        self.position_secs.set(0);
        self.position_ms.set(0);
        self.duration_secs.set(track.duration_secs);
        self.apply_playback_phase(PlaybackPhase::Preparing {
            track_id: track_id.clone(),
            auto_play: true,
        });
        self.status_message
            .set(format!("正在准备音频：{display_name}..."));

        // Fetch lyrics in parallel with audio download; guarded by `play_gen`.
        self.load_lyrics(track.clone(), play_gen, false);

        set_media_metadata(
            MediaMetadata::new(display_name.clone())
                .artist(track.artist.clone())
                .album(album),
        );
        self.persist();

        let store = self.clone();
        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let cache = store.cache.clone();
            let track_clone = track.clone();

            let resolved =
                background(async move { cache.ensure_track_playable(&client, &track_clone).await })
                    .await;

            if store.play_generation.get() != play_gen {
                return;
            }

            let (path, uri, quality) = match resolved {
                Ok(Ok(v)) => v,
                Ok(Err(err)) => {
                    let msg = format_apm_error("音频获取失败", &err);
                    store.apply_playback_phase(PlaybackPhase::Failed {
                        track_id: track_id.clone(),
                        reason: msg.clone(),
                    });
                    store.status_message.set(msg);
                    return;
                }
                Err(err) => {
                    let msg = format!("后台缓存任务失败：{err}");
                    store.apply_playback_phase(PlaybackPhase::Failed {
                        track_id: track_id.clone(),
                        reason: msg.clone(),
                    });
                    store.status_message.set(msg);
                    return;
                }
            };

            let track_key = AudioCache::cache_key(&track.bvid, track.cid);
            let stem_key = path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(str::to_owned);
            let needs_cache_update = store.cached_keys.with_untracked(|keys| {
                !keys.contains(&track_key)
                    || stem_key.as_ref().is_some_and(|k| !keys.contains(k))
            });
            if needs_cache_update {
                let mut next_keys = store.cached_keys.with_untracked(|k| (**k).clone());
                next_keys.insert(track_key);
                if let Some(stem) = stem_key {
                    next_keys.insert(stem);
                }
                store.cached_keys.set(Rc::new(next_keys));
            }

            store.cache_stats.set(store.cache.stats());
            store.quality_label.set(quality.clone());

            let should_auto_play = matches!(
                store.playback_phase.get_untracked(),
                PlaybackPhase::Preparing {
                    auto_play: true, ..
                }
            );

            let mut settings = PlayerSettings::default();
            settings.volume = store.volume.get_untracked();
            settings.rate = 1.0;
            settings.looped = false;
            let player = audio_player(&uri, settings);
            if should_auto_play {
                player.play();
            }

            // Keep a control handle for pause/seek/volume while polling events on this task.
            *store.active_player.borrow_mut() = Some(player);
            if should_auto_play {
                store.apply_playback_phase(PlaybackPhase::Playing {
                    track_id: track_id.clone(),
                });
                store
                    .status_message
                    .set(format!("正在播放：{display_name} [{quality}]"));
            } else {
                store.apply_playback_phase(PlaybackPhase::Paused {
                    track_id: track_id.clone(),
                });
                store
                    .status_message
                    .set(format!("已准备就绪（已暂停）：{display_name} [{quality}]"));
            }

            loop {
                let next_ev = std::future::poll_fn(|cx| {
                    let mut guard = store.active_player.borrow_mut();
                    match guard.as_mut() {
                        Some(p) => p.poll_next(cx),
                        None => std::task::Poll::Ready(None),
                    }
                })
                .await;

                if store.play_generation.get() != play_gen {
                    break;
                }

                match next_ev {
                    Some(AudioEvent::Load { duration }) => {
                        if let Some(d) = duration {
                            store.duration_secs.set(d.as_secs());
                        }
                    }
                    Some(AudioEvent::Playing) => {
                        store.apply_playback_phase(PlaybackPhase::Playing {
                            track_id: track_id.clone(),
                        });
                    }
                    Some(AudioEvent::Paused) => {
                        store.apply_playback_phase(PlaybackPhase::Paused {
                            track_id: track_id.clone(),
                        });
                    }
                    Some(AudioEvent::Progress { position, duration }) => {
                        let pos_ms = position.as_millis() as u64;
                        store.position_ms.set(pos_ms);
                        store.position_secs.set(position.as_secs());
                        if let Some(d) = duration {
                            store.duration_secs.set(d.as_secs());
                        }
                        store.sync_active_lyric_index(pos_ms);
                    }
                    Some(AudioEvent::Buffer { buffering }) => {
                        if buffering {
                            if !matches!(
                                store.playback_phase.get_untracked(),
                                PlaybackPhase::Paused { .. }
                            ) {
                                store.apply_playback_phase(PlaybackPhase::Buffering {
                                    track_id: track_id.clone(),
                                });
                            }
                        } else if matches!(
                            store.playback_phase.get_untracked(),
                            PlaybackPhase::Buffering { .. }
                        ) {
                            store.apply_playback_phase(PlaybackPhase::Playing {
                                track_id: track_id.clone(),
                            });
                        }
                    }
                    Some(AudioEvent::Ended) => {
                        store.apply_playback_phase(PlaybackPhase::Paused {
                            track_id: track_id.clone(),
                        });
                        store.next_track(true);
                        break;
                    }
                    Some(AudioEvent::Failed { message, .. }) => {
                        store.apply_playback_phase(PlaybackPhase::Failed {
                            track_id: track_id.clone(),
                            reason: message.clone(),
                        });
                        store.status_message.set(format!("播放失败：{message}"));
                        break;
                    }
                    Some(_) => {}
                    None => break,
                }
            }
        });

        *self.playback_task.borrow_mut() = Some(task);
    }

    pub fn clear_cache(&self) {
        let audio_res = self.cache.clear();
        let lyrics_res = self.lyrics_service.clear_cache();
        self.cache_stats.set(self.cache.stats());
        let next_keys = if audio_res.is_ok() {
            HashSet::new()
        } else {
            self.cache.list_cached_keys()
        };
        self.cached_keys.set(Rc::new(next_keys));

        match (audio_res, lyrics_res) {
            (Ok(audio_removed), Ok(lyrics_removed)) => {
                self.status_message.set(format!(
                    "已清理 {audio_removed} 个音频缓存与 {lyrics_removed} 个歌词缓存"
                ));
            }
            (Err(err), _) | (_, Err(err)) => {
                self.status_message.set(format!("清理缓存失败：{err}"));
            }
        }
    }

    pub fn cache_summary(&self) -> String {
        let stats = self.cache_stats.get();
        format!(
            "{} 首 · {}",
            stats.file_count,
            format_bytes(stats.total_bytes)
        )
    }

    pub fn is_track_cached(&self, track: &Track) -> bool {
        let exact = AudioCache::cache_key(&track.bvid, track.cid);
        let fallback = (track.cid > 0).then(|| AudioCache::cache_key(&track.bvid, 0));
        self.cached_keys.with(|keys| {
            keys.contains(&exact) || fallback.as_ref().is_some_and(|k| keys.contains(k))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_phase_derives_flags_and_media_session_state() {
        let idle = PlaybackPhase::Idle;
        assert!(!idle.is_playing());
        assert!(!idle.is_buffering());
        assert_eq!(idle.media_state(), MediaSessionPlaybackState::None);

        let prep_play = PlaybackPhase::Preparing {
            track_id: "BV1_1".into(),
            auto_play: true,
        };
        assert!(!prep_play.is_playing());
        assert!(prep_play.is_buffering());
        assert_eq!(prep_play.media_state(), MediaSessionPlaybackState::Playing);

        let prep_paused = PlaybackPhase::Preparing {
            track_id: "BV1_1".into(),
            auto_play: false,
        };
        assert!(!prep_paused.is_playing());
        assert!(prep_paused.is_buffering());
        assert_eq!(prep_paused.media_state(), MediaSessionPlaybackState::Paused);

        let buf = PlaybackPhase::Buffering {
            track_id: "BV1_1".into(),
        };
        assert!(!buf.is_playing());
        assert!(buf.is_buffering());
        assert_eq!(buf.media_state(), MediaSessionPlaybackState::Playing);

        let playing = PlaybackPhase::Playing {
            track_id: "BV1_1".into(),
        };
        assert!(playing.is_playing());
        assert!(!playing.is_buffering());
        assert_eq!(playing.media_state(), MediaSessionPlaybackState::Playing);

        let paused = PlaybackPhase::Paused {
            track_id: "BV1_1".into(),
        };
        assert!(!paused.is_playing());
        assert!(!paused.is_buffering());
        assert_eq!(paused.media_state(), MediaSessionPlaybackState::Paused);

        let failed = PlaybackPhase::Failed {
            track_id: "BV1_1".into(),
            reason: "err".into(),
        };
        assert!(!failed.is_playing());
        assert!(!failed.is_buffering());
        assert_eq!(failed.media_state(), MediaSessionPlaybackState::Paused);
    }
}
