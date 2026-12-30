import type { TrackDto } from "yugutou-music-native";
import type { PlayMode } from "./config";

/** Maximum number of previously played track indices retained for `prev()` backtracking. */
export const MAX_HISTORY_LEN = 200;

function randomIntInclusive(maxInclusive: number): number {
  return Math.floor(Math.random() * (maxInclusive + 1));
}

/**
 * Cross-platform playback queue supporting Sequential, LoopAll, LoopOne,
 * and Fisher-Yates shuffle bag with bounded history backtracking.
 *
 * 1:1 behavioral port of `crates/yugutou-music-core/src/queue.rs`.
 */
export class PlayQueue {
  private trackList: TrackDto[] = [];
  private curIndex: number | null = null;
  private playMode: PlayMode;
  private history: number[] = [];
  private shuffleOrder: number[] = [];
  private shufflePos = 0;

  constructor(tracks: TrackDto[] = [], mode: PlayMode = "LoopAll") {
    this.trackList = [...tracks];
    this.curIndex = this.trackList.length > 0 ? 0 : null;
    this.playMode = mode;
    if (mode === "Shuffle" && this.trackList.length > 0) {
      this.rebuildShuffleOrder(null, true);
    }
  }

  tracks(): readonly TrackDto[] {
    return this.trackList;
  }

  isEmpty(): boolean {
    return this.trackList.length === 0;
  }

  len(): number {
    return this.trackList.length;
  }

  mode(): PlayMode {
    return this.playMode;
  }

  setMode(mode: PlayMode): void {
    const prevMode = this.playMode;
    this.playMode = mode;
    if (
      mode === "Shuffle" &&
      (prevMode !== "Shuffle" || this.shuffleOrder.length !== this.trackList.length) &&
      this.trackList.length > 0
    ) {
      this.rebuildShuffleOrder(null, true);
    }
  }

  currentIndex(): number | null {
    return this.curIndex;
  }

  current(): TrackDto | null {
    if (this.curIndex === null) {
      return null;
    }
    return this.trackList[this.curIndex] ?? null;
  }

  setTracks(tracks: TrackDto[], selectId: string | null = null): void {
    this.replaceTracks(tracks, selectId);
  }

  replaceTracks(tracks: TrackDto[], selectId: string | null = null): void {
    this.history = [];
    let matchedIdx: number | null = null;
    if (selectId !== null) {
      const found = tracks.findIndex((t) => t.id === selectId);
      if (found >= 0) {
        matchedIdx = found;
      }
    }
    this.curIndex = matchedIdx ?? (tracks.length > 0 ? 0 : null);
    this.trackList = [...tracks];
    if (this.playMode === "Shuffle" && this.trackList.length > 0) {
      this.rebuildShuffleOrder(null, true);
    } else {
      this.shuffleOrder = [];
      this.shufflePos = 0;
    }
  }

  /** Appends newly fetched tracks (deduplicated by `track.id`) without resetting cursor or history. */
  appendTracks(newTracks: TrackDto[]): void {
    if (newTracks.length === 0) {
      return;
    }
    const seen = new Set<string>(this.trackList.map((t) => t.id));
    const deduped: TrackDto[] = [];
    for (const track of newTracks) {
      if (!seen.has(track.id)) {
        seen.add(track.id);
        deduped.push(track);
      }
    }
    if (deduped.length === 0) {
      return;
    }

    const oldLen = this.trackList.length;
    const wasEmpty = oldLen === 0;
    this.trackList.push(...deduped);

    if (wasEmpty) {
      this.curIndex = 0;
      if (this.playMode === "Shuffle") {
        this.rebuildShuffleOrder(null, true);
      }
    } else if (this.playMode === "Shuffle") {
      if (this.shuffleOrder.length !== oldLen) {
        this.rebuildShuffleOrder(null, true);
      } else {
        for (let newIdx = oldLen; newIdx < this.trackList.length; newIdx++) {
          const insertMin = Math.min(this.shufflePos + 1, this.shuffleOrder.length);
          const span = this.shuffleOrder.length - insertMin;
          const insertPos = insertMin + randomIntInclusive(span);
          this.shuffleOrder.splice(insertPos, 0, newIdx);
        }
      }
    }
  }

  /**
   * Expands or replaces all entries matching `bvid` in-place with `pages`,
   * preserving `currentIndex`, playback history, and shuffle bag wherever possible.
   */
  replaceBvidTracks(bvid: string, pages: TrackDto[]): void {
    if (pages.length === 0) {
      return;
    }
    if (!this.trackList.some((t) => t.bvid === bvid)) {
      return;
    }

    const oldTracks = this.trackList;
    const newTracks: TrackDto[] = [];
    const oldToNew: (number | null)[] = new Array<number | null>(oldTracks.length).fill(null);
    let insertedPages = false;
    let insertedStart = 0;

    for (let oldIdx = 0; oldIdx < oldTracks.length; oldIdx++) {
      const track = oldTracks[oldIdx]!;
      if (track.bvid === bvid) {
        if (!insertedPages) {
          insertedStart = newTracks.length;
          newTracks.push(...pages);
          insertedPages = true;
        }
        let mapped = insertedStart;
        if (track.cid > 0) {
          const offset = pages.findIndex((p) => p.cid === track.cid);
          if (offset >= 0) {
            mapped = insertedStart + offset;
          }
        }
        oldToNew[oldIdx] = mapped;
      } else {
        oldToNew[oldIdx] = newTracks.length;
        newTracks.push(track);
      }
    }

    this.trackList = newTracks;

    const mappedCur =
      this.curIndex !== null && this.curIndex < oldToNew.length ? oldToNew[this.curIndex] : null;
    this.curIndex = mappedCur ?? (this.trackList.length > 0 ? 0 : null);

    const remappedHistory: number[] = [];
    for (const oldIdx of this.history) {
      const mapped = oldIdx < oldToNew.length ? oldToNew[oldIdx] : null;
      if (mapped !== null && remappedHistory[remappedHistory.length - 1] !== mapped) {
        remappedHistory.push(mapped);
      }
    }
    this.history = remappedHistory;

    if (this.playMode === "Shuffle" && this.trackList.length > 0) {
      if (this.shuffleOrder.length === 0) {
        this.rebuildShuffleOrder(null, true);
      } else {
        const seen = new Set<number>();
        const newOrder: number[] = [];
        for (const oldIdx of this.shuffleOrder) {
          const mapped = oldIdx < oldToNew.length ? oldToNew[oldIdx] : null;
          if (mapped !== null && !seen.has(mapped)) {
            seen.add(mapped);
            newOrder.push(mapped);
          }
        }

        const curPos =
          this.curIndex !== null ? Math.max(0, newOrder.indexOf(this.curIndex)) : 0;

        for (let idx = 0; idx < this.trackList.length; idx++) {
          if (!seen.has(idx)) {
            seen.add(idx);
            const insertMin = Math.min(curPos + 1, newOrder.length);
            const span = newOrder.length - insertMin;
            const insertPos = insertMin + randomIntInclusive(span);
            newOrder.splice(insertPos, 0, idx);
          }
        }

        if (newOrder.length === this.trackList.length) {
          this.shuffleOrder = newOrder;
          const nextPos = this.curIndex !== null ? this.shuffleOrder.indexOf(this.curIndex) : 0;
          this.shufflePos = nextPos >= 0 ? nextPos : 0;
        } else {
          this.rebuildShuffleOrder(null, true);
        }
      }
    } else {
      this.shuffleOrder = [];
      this.shufflePos = 0;
    }
  }

  selectIndex(index: number): TrackDto | null {
    if (index < 0 || index >= this.trackList.length) {
      return null;
    }
    if (this.curIndex !== null && this.curIndex !== index) {
      this.pushHistory(this.curIndex);
    }
    this.curIndex = index;
    if (this.playMode === "Shuffle") {
      this.syncShufflePos(index);
    }
    return this.trackList[index] ?? null;
  }

  selectTrackId(trackId: string): TrackDto | null {
    const idx = this.trackList.findIndex((t) => t.id === trackId);
    if (idx < 0) {
      return null;
    }
    return this.selectIndex(idx);
  }

  /**
   * Advances to the next track. When `autoAdvance` is true and mode is `LoopOne`,
   * stays on the current track; manual next (`autoAdvance = false`) advances to the next track.
   */
  next(autoAdvance: boolean): TrackDto | null {
    const len = this.trackList.length;
    if (len === 0) {
      return null;
    }
    const cur = this.curIndex ?? 0;
    if (autoAdvance && this.playMode === "LoopOne") {
      this.curIndex = cur;
      return this.trackList[cur] ?? null;
    }

    let nextIdx: number;
    if (this.playMode === "Sequential") {
      if (cur + 1 < len) {
        nextIdx = cur + 1;
      } else {
        return null;
      }
    } else if (this.playMode === "LoopAll" || this.playMode === "LoopOne") {
      nextIdx = (cur + 1) % len;
    } else {
      // Shuffle
      if (len === 1) {
        nextIdx = 0;
      } else {
        if (this.shuffleOrder.length !== len) {
          this.rebuildShuffleOrder(null, true);
        }
        if (this.shufflePos + 1 < this.shuffleOrder.length) {
          this.shufflePos += 1;
          nextIdx = this.shuffleOrder[this.shufflePos]!;
        } else {
          this.rebuildShuffleOrder(cur, false);
          this.shufflePos = 0;
          nextIdx = this.shuffleOrder[0]!;
        }
      }
    }

    this.pushHistory(cur);
    this.curIndex = nextIdx;
    return this.trackList[nextIdx] ?? null;
  }

  /** Moves to the previous track (uses bounded history first, then shuffle bag / sequential order). */
  prev(): TrackDto | null {
    const len = this.trackList.length;
    if (len === 0) {
      return null;
    }
    while (this.history.length > 0) {
      const last = this.history.pop()!;
      if (last >= 0 && last < len) {
        this.curIndex = last;
        if (this.playMode === "Shuffle") {
          this.syncShufflePos(last);
        }
        return this.trackList[last] ?? null;
      }
    }

    if (this.playMode === "Shuffle" && this.shuffleOrder.length === len) {
      this.shufflePos = this.shufflePos === 0 ? len - 1 : this.shufflePos - 1;
      const prevIdx = this.shuffleOrder[this.shufflePos]!;
      this.curIndex = prevIdx;
      return this.trackList[prevIdx] ?? null;
    }

    const cur = this.curIndex ?? 0;
    const prevIdx = cur === 0 ? len - 1 : cur - 1;
    this.curIndex = prevIdx;
    return this.trackList[prevIdx] ?? null;
  }

  /** Filters tracks by song title, raw title, artist, or BVID (case-insensitive). */
  filterIndices(query: string): number[] {
    const q = query.trim().toLowerCase();
    if (q.length === 0) {
      return this.trackList.map((_, i) => i);
    }
    const out: number[] = [];
    for (let i = 0; i < this.trackList.length; i++) {
      const t = this.trackList[i]!;
      if (
        t.title.toLowerCase().includes(q) ||
        t.rawTitle.toLowerCase().includes(q) ||
        t.artist.toLowerCase().includes(q) ||
        t.bvid.toLowerCase().includes(q)
      ) {
        out.push(i);
      }
    }
    return out;
  }

  /** Read-only shuffle state snapshots for unit tests. */
  getShuffleOrder(): readonly number[] {
    return this.shuffleOrder;
  }

  getShufflePos(): number {
    return this.shufflePos;
  }

  getHistoryLen(): number {
    return this.history.length;
  }

  private pushHistory(idx: number): void {
    this.history.push(idx);
    while (this.history.length > MAX_HISTORY_LEN) {
      this.history.shift();
    }
  }

  private syncShufflePos(trackIdx: number): void {
    if (this.shuffleOrder.length !== this.trackList.length) {
      this.rebuildShuffleOrder(null, true);
    } else {
      const pos = this.shuffleOrder.indexOf(trackIdx);
      if (pos >= 0) {
        this.shufflePos = pos;
      }
    }
  }

  private rebuildShuffleOrder(avoidFirst: number | null, pinCurrentAtStart: boolean): void {
    const len = this.trackList.length;
    if (len === 0) {
      this.shuffleOrder = [];
      this.shufflePos = 0;
      return;
    }

    const order: number[] = [];
    for (let i = 0; i < len; i++) {
      order.push(i);
    }
    for (let i = len - 1; i >= 1; i--) {
      const j = randomIntInclusive(i);
      const tmp = order[i]!;
      order[i] = order[j]!;
      order[j] = tmp;
    }

    if (pinCurrentAtStart && this.curIndex !== null) {
      const pos = order.indexOf(this.curIndex);
      if (pos >= 0) {
        const tmp = order[0]!;
        order[0] = order[pos]!;
        order[pos] = tmp;
      }
    } else if (!pinCurrentAtStart && len > 1 && avoidFirst !== null && order[0] === avoidFirst) {
      const swapIdx = 1 + randomIntInclusive(len - 2);
      const tmp = order[0]!;
      order[0] = order[swapIdx]!;
      order[swapIdx] = tmp;
    }

    this.shuffleOrder = order;
    this.shufflePos = 0;
  }
}
