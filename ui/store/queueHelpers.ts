/** 生成 `[0, maxInclusive]` 闭区间内的随机整数。 */
export function randomIntInclusive(maxInclusive: number): number {
  return Math.floor(Math.random() * (maxInclusive + 1));
}

/** 优先按完整 `track.id` 匹配，未命中时回退匹配未展开分 P 的 `bvid`。 */
export function resolveTrackMatchIndex(
  idToNewIdx: Map<string, number>,
  trackId: string,
): number | null {
  const exact = idToNewIdx.get(trackId);
  if (exact !== undefined) {
    return exact;
  }
  const sep = trackId.indexOf(":");
  if (sep > 0) {
    const base = idToNewIdx.get(trackId.slice(0, sep));
    if (base !== undefined) {
      return base;
    }
  }
  return null;
}

/** 按新旧索引映射表重算播放历史，剔除已删除项并去除相邻重复。 */
export function remapHistoryIndices(
  history: readonly number[],
  oldToNew: readonly (number | null)[],
): number[] {
  const remapped: number[] = [];
  for (const oldIdx of history) {
    const mapped = oldIdx < oldToNew.length ? oldToNew[oldIdx] ?? null : null;
    if (mapped !== null && remapped[remapped.length - 1] !== mapped) {
      remapped.push(mapped);
    }
  }
  return remapped;
}

/** 构建 Fisher-Yates 洗牌序列，支持将当前曲目置顶或避免轮次边界重复。 */
export function buildShuffleOrder(
  len: number,
  curIndex: number | null,
  avoidFirst: number | null,
  pinCurrentAtStart: boolean,
): number[] {
  if (len === 0) {
    return [];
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

  if (pinCurrentAtStart && curIndex !== null) {
    const pos = order.indexOf(curIndex);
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
  return order;
}

/** 在列表增删或分 P 展开后重映射洗牌袋，尽量保留已播/未播边界并将新增项插入未播区。 */
export function remapShuffleState(
  prevOrder: readonly number[],
  oldShufflePos: number,
  oldToNew: readonly (number | null)[],
  newLen: number,
  anchorCurIndex: number | null,
): { order: number[]; pos: number } {
  if (newLen === 0) {
    return { order: [], pos: 0 };
  }
  if (prevOrder.length === 0) {
    return {
      order: buildShuffleOrder(newLen, anchorCurIndex, null, anchorCurIndex !== null),
      pos: anchorCurIndex === null ? -1 : 0,
    };
  }

  const seen = new Set<number>();
  const newOrder: number[] = [];
  let playedSurviving = 0;
  for (let i = 0; i < prevOrder.length; i++) {
    const oldIdx = prevOrder[i]!;
    const mapped = oldIdx < oldToNew.length ? oldToNew[oldIdx] ?? null : null;
    if (mapped !== null && !seen.has(mapped)) {
      seen.add(mapped);
      newOrder.push(mapped);
      if (i <= oldShufflePos) {
        playedSurviving += 1;
      }
    }
  }

  const insertMin =
    anchorCurIndex !== null
      ? Math.min(Math.max(0, newOrder.indexOf(anchorCurIndex)) + 1, newOrder.length)
      : Math.min(playedSurviving, newOrder.length);

  for (let idx = 0; idx < newLen; idx++) {
    if (!seen.has(idx)) {
      seen.add(idx);
      const span = newOrder.length - insertMin;
      const insertPos = insertMin + randomIntInclusive(span);
      newOrder.splice(insertPos, 0, idx);
    }
  }

  if (newOrder.length !== newLen) {
    return {
      order: buildShuffleOrder(newLen, anchorCurIndex, null, anchorCurIndex !== null),
      pos: anchorCurIndex === null ? -1 : 0,
    };
  }

  if (anchorCurIndex !== null) {
    const nextPos = newOrder.indexOf(anchorCurIndex);
    return { order: newOrder, pos: nextPos >= 0 ? nextPos : 0 };
  }
  return { order: newOrder, pos: playedSurviving - 1 };
}
