import {
  AudioPlayer,
  MediaSession,
  untracked,
  type MediaSessionPlaybackState,
} from "nsh";
import type { TrackDto } from "yugutou-music-native";
import { formatBytes, trackDisplayTitle } from "../theme/format";
import type { AppStore } from "./index";

export type PlaybackPhase =
  | { kind: "idle" }
  | { kind: "preparing"; trackId: string; autoPlay: boolean }
  | { kind: "buffering"; trackId: string }
  | { kind: "playing"; trackId: string }
  | { kind: "paused"; trackId: string }
  | { kind: "failed"; trackId: string; reason: string };

export function isPhasePlaying(phase: PlaybackPhase): boolean {
  return phase.kind === "playing";
}

export function isPhaseBuffering(phase: PlaybackPhase): boolean {
  return phase.kind === "preparing" || phase.kind === "buffering";
}

function phaseToMediaState(phase: PlaybackPhase): MediaSessionPlaybackState {
  switch (phase.kind) {
    case "idle":
      return "none";
    case "playing":
    case "buffering":
      return "playing";
    case "preparing":
      return phase.autoPlay ? "playing" : "paused";
    case "paused":
    case "failed":
      return "paused";
  }
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** Coordinates `AudioPlayer`, `MediaSession`, `PlayQueue`, local cache, and lyrics sync. */
export class PlaybackController {
  private playGeneration = 0;
  private activePlayer: AudioPlayer | null = null;
  private detachListeners: (() => void)[] = [];

  constructor(private readonly store: AppStore) {}

  currentPlayGeneration(): number {
    return this.playGeneration;
  }

  installMediaSessionHandlers(): void {
    try {
      MediaSession.setActionHandler("play", () => this.resumeOrPlay());
      MediaSession.setActionHandler("pause", () => this.pause());
      MediaSession.setActionHandler("stop", () => this.stop());
    } catch {
      // Headless or platform without mediaSession capability.
    }
  }

  effectivePositionSecs(): number {
    const preview = this.store.ui.scrubPreviewSecs();
    return preview !== null ? preview : this.store.positionSecs();
  }

  setVolumeLive(volume: number): void {
    const next = clamp(Number.isFinite(volume) ? volume : 0.85, 0, 1);
    if (next > 0.001) {
      this.store.preMuteVolume.set(next);
    }
    this.store.volume.set(next);
    if (this.activePlayer) {
      try {
        this.activePlayer.volume = next;
      } catch {
        // Ignore if player already disposed.
      }
    }
  }

  setVolume(volume: number): void {
    this.setVolumeLive(volume);
    this.store.persist();
  }

  toggleMute(): void {
    const cur = untracked(() => this.store.volume());
    if (cur > 0.001) {
      this.store.preMuteVolume.set(cur);
      this.setVolume(0);
    } else {
      const restore = clamp(untracked(() => this.store.preMuteVolume()), 0.1, 1);
      this.setVolume(restore);
    }
  }

  adjustVolume(delta: number): void {
    this.setVolume(untracked(() => this.store.volume()) + delta);
  }

  seekTo(targetSecs: number): void {
    this.seekToMs(Math.max(0, Math.floor(targetSecs)) * 1000);
  }

  seekToMs(targetMs: number): void {
    const durMs = untracked(() => this.store.durationSecs()) * 1000;
    const target = durMs > 0 ? Math.min(Math.max(0, targetMs), durMs) : Math.max(0, targetMs);
    this.store.ui.clearScrubPreview();
    this.store.positionMs.set(target);
    this.store.positionSecs.set(Math.floor(target / 1000));
    this.store.lyricsCtrl.syncActiveLyricIndex(target);
    if (this.activePlayer) {
      try {
        this.activePlayer.seek(target / 1000);
      } catch {
        // Ignore seek error if player is not ready.
      }
    }
  }

  seekRelative(deltaSecs: number): void {
    const cur = untracked(() => this.store.positionSecs());
    const dur = untracked(() => this.store.durationSecs());
    const target = clamp(cur + deltaSecs, 0, Math.max(0, dur));
    this.seekTo(target);
  }

  playTrackById(trackId: string): void {
    const browseFolderId = untracked(() => this.store.selectedFolderId());
    const sameFolder = browseFolderId !== null && this.store.queueFolderId === browseFolderId;

    let track: TrackDto | null = null;
    if (sameFolder) {
      track = this.store.queue.selectTrackId(trackId);
    }
    if (!track) {
      const browseTracks = untracked(() => this.store.tracks());
      if (browseTracks.some((t) => t.id === trackId)) {
        this.store.queue.replaceTracks(browseTracks, trackId);
        this.store.queueFolderId = browseFolderId;
        track = this.store.queue.current();
      } else {
        track = this.store.queue.selectTrackId(trackId);
      }
    }

    this.store.library.syncHasTracks();
    if (track) {
      this.startPlayback(track);
    }
  }

  playAllFromStart(): void {
    const browseFolderId = untracked(() => this.store.selectedFolderId());
    const browseTracks = untracked(() => this.store.tracks());
    let first: TrackDto | null;
    if (browseTracks.length > 0) {
      this.store.queue.replaceTracks(browseTracks, null);
      this.store.queueFolderId = browseFolderId;
      first = this.store.queue.current();
    } else {
      first = this.store.queue.selectIndex(0);
    }
    this.store.library.syncHasTracks();
    if (first) {
      this.startPlayback(first);
    }
  }

  nextTrack(autoAdvance: boolean): void {
    const next = this.store.queue.next(autoAdvance);
    if (next) {
      this.startPlayback(next);
    } else {
      this.stop();
      this.store.statusMessage.set("播放列表已结束");
    }
  }

  prevTrack(): void {
    const prev = this.store.queue.prev();
    if (prev) {
      this.startPlayback(prev);
    }
  }

  togglePlayPause(): void {
    const phase = untracked(() => this.store.playbackPhase());
    if (
      phase.kind === "playing" ||
      phase.kind === "buffering" ||
      (phase.kind === "preparing" && phase.autoPlay)
    ) {
      this.pause();
    } else {
      this.resumeOrPlay();
    }
  }

  pause(): void {
    const phase = untracked(() => this.store.playbackPhase());
    if (phase.kind === "preparing") {
      if (phase.autoPlay) {
        this.applyPlaybackPhase({
          kind: "preparing",
          trackId: phase.trackId,
          autoPlay: false,
        });
        this.store.statusMessage.set("已暂停，音频准备好后将保持暂停");
      }
      return;
    }
    if (phase.kind === "idle") {
      return;
    }
    if (this.activePlayer) {
      try {
        this.activePlayer.pause();
      } catch {
        // Ignore if disposed.
      }
    }
    const trackId = untracked(() => this.store.currentTrackId());
    if (trackId) {
      this.applyPlaybackPhase({ kind: "paused", trackId });
    } else {
      this.applyPlaybackPhase({ kind: "idle" });
    }
  }

  resumeOrPlay(): void {
    const phase = untracked(() => this.store.playbackPhase());
    if (phase.kind === "preparing") {
      if (!phase.autoPlay) {
        this.applyPlaybackPhase({
          kind: "preparing",
          trackId: phase.trackId,
          autoPlay: true,
        });
        this.store.statusMessage.set("已恢复，音频准备好后将自动播放");
      }
      return;
    }

    if (this.activePlayer) {
      void this.activePlayer.play().catch(() => {});
      const trackId = untracked(() => this.store.currentTrackId());
      if (trackId) {
        this.applyPlaybackPhase({ kind: "playing", trackId });
      }
      return;
    }

    const cur = this.store.queue.current();
    if (cur) {
      this.startPlayback(cur);
    } else {
      this.playAllFromStart();
    }
  }

  stop(): void {
    this.playGeneration += 1;
    this.store.lyricsCtrl.cancel();
    this.disposeActivePlayer();
    this.store.positionSecs.set(0);
    this.store.positionMs.set(0);
    this.store.lyrics.set(null);
    this.store.activeLyricIndex.set(null);
    this.store.lyricsState.set({ kind: "idle" });
    this.applyPlaybackPhase({ kind: "idle" });
  }

  clearCache(): void {
    const res = this.store.engine.clearCache();
    this.store.cacheStats.set(res.stats);
    this.store.cachedKeys.set(new Set(res.cachedKeys));

    if (!res.audioError && !res.lyricsError) {
      this.store.statusMessage.set(
        `已清理 ${res.removedAudioFiles} 个音频缓存与 ${res.removedLyricsFiles} 条歌词缓存（剩余 ${formatBytes(res.stats.totalBytes)}）`,
      );
    } else if (res.audioError) {
      this.store.statusMessage.set(`清理音频缓存失败：${res.audioError}`);
    } else if (res.lyricsError) {
      this.store.statusMessage.set(`音频缓存已清理，但歌词缓存清理失败：${res.lyricsError}`);
    }
  }

  private applyPlaybackPhase(phase: PlaybackPhase): void {
    const playing = isPhasePlaying(phase);
    const buffering = isPhaseBuffering(phase);
    this.store.playbackPhase.set(phase);
    if (untracked(() => this.store.isPlaying()) !== playing) {
      this.store.isPlaying.set(playing);
    }
    if (untracked(() => this.store.isBuffering()) !== buffering) {
      this.store.isBuffering.set(buffering);
    }
    try {
      MediaSession.playbackState = phaseToMediaState(phase);
    } catch {
      // Ignore when mediaSession is unavailable.
    }
  }

  private disposeActivePlayer(): void {
    for (const off of this.detachListeners) {
      try {
        off();
      } catch {
        // Ignore cleanup errors.
      }
    }
    this.detachListeners = [];
    if (this.activePlayer) {
      try {
        this.activePlayer.dispose();
      } catch {
        // Ignore double-dispose.
      }
      this.activePlayer = null;
    }
  }

  private startPlayback(track: TrackDto): void {
    const playGen = ++this.playGeneration;
    this.disposeActivePlayer();

    const clean = untracked(() => this.store.cleanTitles());
    const displayName = trackDisplayTitle(track, clean);
    const trackId = track.id;
    const folders = untracked(() => this.store.folders());
    const selectedId = untracked(() => this.store.selectedFolderId());
    const album =
      folders.find((f) => f.id === track.folderId)?.title ??
      (selectedId !== null ? folders.find((f) => f.id === selectedId)?.title : undefined) ??
      "B站收藏夹";

    this.store.currentTrackId.set(trackId);
    this.store.currentTrack.set(track);
    this.store.positionSecs.set(0);
    this.store.positionMs.set(0);
    this.store.durationSecs.set(track.durationSecs);
    this.applyPlaybackPhase({ kind: "preparing", trackId, autoPlay: true });
    this.store.statusMessage.set(`正在准备音频：${displayName}...`);

    this.store.lyricsCtrl.loadLyrics(track, playGen, false);

    try {
      MediaSession.metadata = {
        title: displayName,
        artist: track.artist,
        album,
      };
    } catch {
      // Ignore when mediaSession is unavailable.
    }

    this.store.persist();

    void (async () => {
      let playable;
      try {
        playable = await this.store.engine.ensureTrackPlayable(track);
      } catch (err) {
        if (this.playGeneration !== playGen) {
          return;
        }
        const msg = errorMessage(err);
        this.applyPlaybackPhase({ kind: "failed", trackId, reason: msg });
        this.store.statusMessage.set(msg);
        return;
      }

      if (this.playGeneration !== playGen) {
        return;
      }

      const prevKeys = untracked(() => this.store.cachedKeys());
      if (
        !prevKeys.has(playable.cacheKey) ||
        (playable.stemKey && !prevKeys.has(playable.stemKey))
      ) {
        const nextKeys = new Set(prevKeys);
        nextKeys.add(playable.cacheKey);
        if (playable.stemKey) {
          nextKeys.add(playable.stemKey);
        }
        this.store.cachedKeys.set(nextKeys);
      }

      this.store.cacheStats.set(playable.cacheStats);
      this.store.qualityLabel.set(playable.qualityLabel);

      const curPhase = untracked(() => this.store.playbackPhase());
      const shouldAutoPlay = curPhase.kind === "preparing" && curPhase.autoPlay;

      let player: AudioPlayer;
      try {
        player = new AudioPlayer(playable.uri, {
          volume: untracked(() => this.store.volume()),
          rate: 1,
          loop: false,
        });
      } catch (err) {
        const msg = `播放器初始化失败：${errorMessage(err)}`;
        this.applyPlaybackPhase({ kind: "failed", trackId, reason: msg });
        this.store.statusMessage.set(msg);
        return;
      }

      this.activePlayer = player;
      this.detachListeners = [
        player.on("load", (ev) => {
          if (this.playGeneration !== playGen) {
            return;
          }
          if (Number.isFinite(ev.duration) && ev.duration > 0) {
            this.store.durationSecs.set(Math.floor(ev.duration));
          }
        }),
        player.on("progress", (ev) => {
          if (this.playGeneration !== playGen) {
            return;
          }
          const posMs = Math.max(0, Math.floor(ev.currentTime * 1000));
          this.store.positionMs.set(posMs);
          this.store.positionSecs.set(Math.floor(posMs / 1000));
          if (Number.isFinite(ev.duration) && ev.duration > 0) {
            this.store.durationSecs.set(Math.floor(ev.duration));
          }
          this.store.lyricsCtrl.syncActiveLyricIndex(posMs);
        }),
        player.on("buffer", (ev) => {
          if (this.playGeneration !== playGen) {
            return;
          }
          const p = untracked(() => this.store.playbackPhase());
          if (ev.buffering) {
            if (p.kind !== "paused") {
              this.applyPlaybackPhase({ kind: "buffering", trackId });
            }
          } else if (p.kind === "buffering") {
            this.applyPlaybackPhase({ kind: "playing", trackId });
          }
        }),
        player.on("end", () => {
          if (this.playGeneration !== playGen) {
            return;
          }
          this.applyPlaybackPhase({ kind: "paused", trackId });
          this.nextTrack(true);
        }),
        player.on("error", (ev) => {
          if (this.playGeneration !== playGen) {
            return;
          }
          this.applyPlaybackPhase({ kind: "failed", trackId, reason: ev.message });
          this.store.statusMessage.set(`播放失败：${ev.message}`);
        }),
      ];

      if (shouldAutoPlay) {
        this.applyPlaybackPhase({ kind: "playing", trackId });
        this.store.statusMessage.set(`正在播放：${displayName} [${playable.qualityLabel}]`);
        void player.play().catch((err) => {
          if (this.playGeneration !== playGen) {
            return;
          }
          const msg = `播放失败：${errorMessage(err)}`;
          this.applyPlaybackPhase({ kind: "failed", trackId, reason: msg });
          this.store.statusMessage.set(msg);
        });
      } else {
        player.preload();
        this.applyPlaybackPhase({ kind: "paused", trackId });
        this.store.statusMessage.set(
          `已准备就绪（已暂停）：${displayName} [${playable.qualityLabel}]`,
        );
      }
    })();
  }
}
