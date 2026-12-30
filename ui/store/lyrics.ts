import { untracked } from "nsh";
import type { LyricsDto, TrackDto } from "yugutou-music-native";
import type { AppStore } from "./index";

/** Minimum silence gap (ms) after `endMs` before clearing active highlight. */
const INTERLUDE_GAP_MS = 3000;

export type LyricsState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "ready" }
  | { kind: "notFound" }
  | { kind: "error"; message: string };

/**
 * Binary search matching `crates/yugutou-music-core/src/lyrics.rs::Lyrics::line_index_at`.
 * Positive `offsetMs` shifts lyrics earlier (displayed sooner).
 */
export function findLyricLineIndexAt(lyrics: LyricsDto, posMs: number): number | null {
  if (!lyrics.synced || lyrics.lines.length === 0) {
    return null;
  }
  const adjustedPos = Math.max(0, posMs + lyrics.offsetMs);

  // partition_point: first index where line.startMs > adjustedPos
  let lo = 0;
  let hi = lyrics.lines.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (lyrics.lines[mid]!.startMs <= adjustedPos) {
      lo = mid + 1;
    } else {
      hi = mid;
    }
  }
  if (lo === 0) {
    return null;
  }

  const activeIdx = lo - 1;
  const active = lyrics.lines[activeIdx]!;
  if (active.endMs !== null && active.endMs !== undefined && adjustedPos >= active.endMs) {
    const next = lyrics.lines[activeIdx + 1];
    if (!next) {
      return null;
    }
    if (next.startMs - active.endMs >= INTERLUDE_GAP_MS) {
      return null;
    }
  }
  return activeIdx;
}

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** Manages lyrics fetching, race cancellation, millisecond binary-search highlight, and seek. */
export class LyricsController {
  private lyricsGeneration = 0;

  constructor(private readonly store: AppStore) {}

  cancel(): void {
    this.lyricsGeneration += 1;
  }

  syncActiveLyricIndex(posMs: number): void {
    const doc = untracked(() => this.store.lyrics());
    const nextIdx = doc ? findLyricLineIndexAt(doc, posMs) : null;
    if (untracked(() => this.store.activeLyricIndex()) !== nextIdx) {
      this.store.activeLyricIndex.set(nextIdx);
    }
  }

  seekToLyric(idx: number): void {
    const doc = untracked(() => this.store.lyrics());
    if (!doc || !doc.synced) {
      return;
    }
    const line = doc.lines[idx];
    if (!line) {
      return;
    }
    const targetMs = Math.max(0, line.startMs - doc.offsetMs);
    this.store.playback.seekToMs(targetMs);
  }

  refreshLyrics(): void {
    const track = untracked(() => this.store.currentTrack());
    if (!track) {
      return;
    }
    this.loadLyrics(track, this.store.playback.currentPlayGeneration(), true);
  }

  loadLyrics(track: TrackDto, playGen: number, forceRefresh: boolean): void {
    const reqGen = ++this.lyricsGeneration;
    this.store.lyrics.set(null);
    this.store.activeLyricIndex.set(null);
    this.store.lyricsState.set({ kind: "loading" });

    void (async () => {
      try {
        const res = await this.store.engine.fetchLyrics(track, forceRefresh);
        if (
          this.lyricsGeneration !== reqGen ||
          this.store.playback.currentPlayGeneration() !== playGen
        ) {
          return;
        }
        if (res.found && res.lyrics) {
          this.store.lyrics.set(res.lyrics);
          this.syncActiveLyricIndex(untracked(() => this.store.positionMs()));
          this.store.lyricsState.set({ kind: "ready" });
        } else {
          this.store.lyrics.set(null);
          this.store.activeLyricIndex.set(null);
          this.store.lyricsState.set({ kind: "notFound" });
        }
      } catch (err) {
        if (
          this.lyricsGeneration !== reqGen ||
          this.store.playback.currentPlayGeneration() !== playGen
        ) {
          return;
        }
        this.store.lyrics.set(null);
        this.store.activeLyricIndex.set(null);
        this.store.lyricsState.set({ kind: "error", message: errorMessage(err) });
      }
    })();
  }
}
