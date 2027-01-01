import type { TrackDto } from "yugutou-music-native";
import type { PlayMode } from "./config";
import {
  buildShuffleOrder,
  randomIntInclusive,
  remapHistoryIndices,
  remapShuffleState,
  resolveTrackMatchIndex,
} from "./queueHelpers";

/** 供 `prev()` 回溯保留的历史播放索引上限。 */
export const MAX_HISTORY_LEN = 200;

/**
 * 跨平台播放队列，支持 Sequential、LoopAll、LoopOne 及带有限历史回溯的
 * Fisher-Yates 洗牌袋。
 *
 * 与 `crates/yugutou-music-core/src/queue.rs` 保持 1:1 行为一致。
 */
export class PlayQueue {
  private trackList: TrackDto[] = [];
  private curIndex: number | null = null;
  private detachedNextIndex: number | null = null;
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
      this.rebuildShuffleOrder(null, this.curIndex !== null);
      if (this.curIndex === null) {
        this.shufflePos = -1;
      }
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
    this.detachedNextIndex = null;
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

  /**
   * 用刷新后的最新歌单同步当前播放队列（新增入列、取消收藏移出）：
   * - 若当前播放曲目仍存在，则保留其游标、历史记录与洗牌袋已播/未播边界；
   * - 若当前播放曲目已从歌单移除，则仅移除队列条目（不打断当前播放），
   *   并将下一次切歌锚定到原位置的下一首（顺序模式末尾则自然结束）。
   */
  syncTracks(newTracks: TrackDto[], currentTrackId: string | null): void {
    const oldTracks = this.trackList;
    const oldCurIndex = this.curIndex;
    const oldShufflePos = this.shufflePos;

    const deduped: TrackDto[] = [];
    const idToNewIdx = new Map<string, number>();
    for (const track of newTracks) {
      if (!idToNewIdx.has(track.id)) {
        idToNewIdx.set(track.id, deduped.length);
        deduped.push(track);
      }
    }

    this.trackList = deduped;
    if (deduped.length === 0) {
      this.curIndex = null;
      this.detachedNextIndex = null;
      this.history = [];
      this.shuffleOrder = [];
      this.shufflePos = 0;
      return;
    }

    const oldToNew: (number | null)[] = oldTracks.map((t) => idToNewIdx.get(t.id) ?? null);
    const targetId =
      currentTrackId ?? (oldCurIndex !== null ? oldTracks[oldCurIndex]?.id ?? null : null);
    const matchedIdx =
      targetId !== null ? resolveTrackMatchIndex(idToNewIdx, targetId) : null;

    if (matchedIdx !== null) {
      this.curIndex = matchedIdx;
      this.detachedNextIndex = null;
      this.remapHistory(oldToNew);
      this.remapShuffle(oldToNew, oldShufflePos, matchedIdx);
      return;
    }

    if (targetId !== null) {
      let nextIdx = deduped.length;
      if (oldCurIndex !== null) {
        for (let i = oldCurIndex + 1; i < oldToNew.length; i++) {
          const mapped = oldToNew[i];
          if (mapped !== null && mapped !== undefined) {
            nextIdx = mapped;
            break;
          }
        }
      } else {
        nextIdx = Math.min(this.detachedNextIndex ?? 0, deduped.length);
      }
      this.curIndex = null;
      this.detachedNextIndex = nextIdx;
      this.remapHistory(oldToNew);
      this.remapShuffle(oldToNew, oldShufflePos, null);
      return;
    }

    this.curIndex = 0;
    this.detachedNextIndex = null;
    this.history = [];
    if (this.playMode === "Shuffle") {
      this.rebuildShuffleOrder(null, true);
    } else {
      this.shuffleOrder = [];
      this.shufflePos = 0;
    }
  }

  /** 追加新拉取的曲目（按 `track.id` 去重），不重置当前游标与历史记录。 */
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
   * 原地使用 `pages` 展开或替换匹配 `bvid` 的条目，
   * 尽可能保留 `currentIndex`、播放历史与洗牌袋顺序。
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
    this.detachedNextIndex = null;

    this.remapHistory(oldToNew);
    this.remapShuffle(oldToNew, this.shufflePos, this.curIndex);
  }

  selectIndex(index: number): TrackDto | null {
    if (index < 0 || index >= this.trackList.length) {
      return null;
    }
    if (this.curIndex !== null && this.curIndex !== index) {
      this.pushHistory(this.curIndex);
    }
    this.curIndex = index;
    this.detachedNextIndex = null;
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
   * 切到下一曲：当 `autoAdvance` 为 true 且处于 `LoopOne` 模式时停留在当前曲目，
   * 手动切歌（`autoAdvance = false`）则前进到下一曲。
   */
  next(autoAdvance: boolean): TrackDto | null {
    const len = this.trackList.length;
    if (len === 0) {
      return null;
    }
    const prevCur = this.curIndex;
    const detached = prevCur === null ? this.detachedNextIndex : null;
    const cur = prevCur ?? 0;
    if (autoAdvance && this.playMode === "LoopOne" && detached === null) {
      this.curIndex = cur;
      return this.trackList[cur] ?? null;
    }

    let nextIdx: number;
    if (this.playMode === "Sequential") {
      if (detached !== null) {
        if (detached < len) {
          nextIdx = detached;
        } else {
          return null;
        }
      } else if (cur + 1 < len) {
        nextIdx = cur + 1;
      } else {
        return null;
      }
    } else if (this.playMode === "LoopAll" || this.playMode === "LoopOne") {
      nextIdx = detached !== null ? (detached < len ? detached : 0) : (cur + 1) % len;
    } else {
      // 随机播放（Shuffle）
      if (len === 1) {
        nextIdx = 0;
      } else {
        if (this.shuffleOrder.length !== len) {
          this.rebuildShuffleOrder(null, prevCur !== null);
          if (prevCur === null) {
            this.shufflePos = -1;
          }
        }
        if (this.shufflePos + 1 < this.shuffleOrder.length) {
          this.shufflePos += 1;
          nextIdx = this.shuffleOrder[this.shufflePos]!;
        } else {
          this.rebuildShuffleOrder(prevCur, false);
          this.shufflePos = 0;
          nextIdx = this.shuffleOrder[0]!;
        }
      }
    }

    if (prevCur !== null) {
      this.pushHistory(prevCur);
    }
    this.curIndex = nextIdx;
    this.detachedNextIndex = null;
    return this.trackList[nextIdx] ?? null;
  }

  /** 切回上一曲（优先读取有限历史记录，否则按洗牌袋或顺序回退）。 */
  prev(): TrackDto | null {
    const len = this.trackList.length;
    if (len === 0) {
      return null;
    }
    while (this.history.length > 0) {
      const last = this.history.pop()!;
      if (last >= 0 && last < len) {
        this.curIndex = last;
        this.detachedNextIndex = null;
        if (this.playMode === "Shuffle") {
          this.syncShufflePos(last);
        }
        return this.trackList[last] ?? null;
      }
    }

    if (this.playMode === "Shuffle" && this.shuffleOrder.length === len) {
      this.shufflePos = this.shufflePos <= 0 ? len - 1 : this.shufflePos - 1;
      const prevIdx = this.shuffleOrder[this.shufflePos]!;
      this.curIndex = prevIdx;
      this.detachedNextIndex = null;
      return this.trackList[prevIdx] ?? null;
    }

    let prevIdx: number;
    if (this.curIndex === null && this.detachedNextIndex !== null) {
      prevIdx =
        this.detachedNextIndex > 0 ? Math.min(this.detachedNextIndex - 1, len - 1) : len - 1;
    } else {
      const cur = this.curIndex ?? 0;
      prevIdx = cur === 0 ? len - 1 : cur - 1;
    }
    this.curIndex = prevIdx;
    this.detachedNextIndex = null;
    return this.trackList[prevIdx] ?? null;
  }

  /** 按歌名、原始标题、UP 主或 BVID 过滤曲目索引（忽略大小写）。 */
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

  /** 仅供单元测试读取的只读洗牌状态快照。 */
  getShuffleOrder(): readonly number[] {
    return this.shuffleOrder;
  }

  getShufflePos(): number {
    return this.shufflePos;
  }

  getHistoryLen(): number {
    return this.history.length;
  }

  private remapHistory(oldToNew: (number | null)[]): void {
    this.history = remapHistoryIndices(this.history, oldToNew);
  }

  private remapShuffle(
    oldToNew: (number | null)[],
    oldShufflePos: number,
    anchorCurIndex: number | null,
  ): void {
    if (this.playMode !== "Shuffle" || this.trackList.length === 0) {
      this.shuffleOrder = [];
      this.shufflePos = 0;
      return;
    }
    const next = remapShuffleState(
      this.shuffleOrder,
      oldShufflePos,
      oldToNew,
      this.trackList.length,
      anchorCurIndex,
    );
    this.shuffleOrder = next.order;
    this.shufflePos = next.pos;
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
    this.shuffleOrder = buildShuffleOrder(
      this.trackList.length,
      this.curIndex,
      avoidFirst,
      pinCurrentAtStart,
    );
    this.shufflePos = 0;
  }
}
