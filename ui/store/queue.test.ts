import { expect, test } from "nsh/test";
import type { TrackDto } from "yugutou-music-native";
import { MAX_HISTORY_LEN, PlayQueue } from "./queue";

function makeTrack(bvid: string, cid: number, title: string, artist: string): TrackDto {
  return {
    id: cid > 0 ? `${bvid}:${cid}` : bvid,
    bvid,
    aid: cid,
    cid,
    partIndex: 1,
    partTitle: "",
    rawTitle: `Raw ${title}`,
    title,
    artist,
    durationSecs: 180,
    cover: "",
    folderId: 100,
    pageCount: 1,
  };
}

function sampleTracks(): TrackDto[] {
  return [1, 2, 3].map((i) => makeTrack(`BV${i}`, i, `Song ${i}`, `Artist ${i}`));
}

test("loops and steps back in LoopAll mode", () => {
  const q = new PlayQueue(sampleTracks(), "LoopAll");
  expect(q.current()?.title).toBe("Song 1");
  expect(q.next(true)?.title).toBe("Song 2");
  expect(q.next(true)?.title).toBe("Song 3");
  expect(q.next(true)?.title).toBe("Song 1");
  expect(q.prev()?.title).toBe("Song 3");
});

test("LoopOne repeats on autoAdvance but skips on manual next", () => {
  const q = new PlayQueue(sampleTracks(), "LoopOne");
  expect(q.next(true)?.title).toBe("Song 1");
  expect(q.next(false)?.title).toBe("Song 2");
});

test("Sequential stops at end of playlist", () => {
  const q = new PlayQueue(sampleTracks(), "Sequential");
  expect(q.next(true)?.title).toBe("Song 2");
  expect(q.next(true)?.title).toBe("Song 3");
  expect(q.next(true)).toBe(null);
});

test("filters by title, artist, or bvid", () => {
  const q = new PlayQueue(sampleTracks(), "LoopAll");
  expect(q.filterIndices("artist 2")).toEqual([1]);
  expect(q.filterIndices("bv3")).toEqual([2]);
  expect(q.filterIndices("")).toEqual([0, 1, 2]);
});

test("appendTracks preserves current selection and history", () => {
  const q = new PlayQueue(sampleTracks(), "LoopAll");
  expect(q.next(true)?.title).toBe("Song 2");
  q.appendTracks([makeTrack("BV4", 4, "Song 4", "Artist 4")]);
  expect(q.len()).toBe(4);
  expect(q.currentIndex()).toBe(1);
  expect(q.prev()?.title).toBe("Song 1");
});

test("appendTracks deduplicates existing and intra-batch tracks in Shuffle mode", () => {
  const q = new PlayQueue(sampleTracks(), "Shuffle");
  const dupExisting = makeTrack("BV2", 2, "Song 2", "Artist 2");
  const fresh = makeTrack("BV4", 4, "Song 4", "Artist 4");
  const dupBatch = makeTrack("BV4", 4, "Song 4", "Artist 4");

  q.appendTracks([dupExisting, fresh, dupBatch]);
  expect(q.len()).toBe(4);
  expect(q.getShuffleOrder().length).toBe(4);
  expect(new Set(q.getShuffleOrder()).size).toBe(4);
});

test("Fisher-Yates shuffle bag visits every track once per round without boundary repeat", () => {
  const tracks = [1, 2, 3, 4, 5, 6, 7, 8].map((i) =>
    makeTrack(`BV${i}`, i, `Song ${i}`, "Artist"),
  );
  const q = new PlayQueue(tracks, "Shuffle");

  const round1: number[] = [q.currentIndex()!];
  for (let i = 0; i < 7; i++) {
    q.next(true);
    round1.push(q.currentIndex()!);
  }
  expect(new Set(round1).size).toBe(8);
  const lastOfRound1 = round1[round1.length - 1]!;

  const round2: number[] = [];
  for (let i = 0; i < 8; i++) {
    q.next(true);
    round2.push(q.currentIndex()!);
  }
  expect(round2[0]).not.toBe(lastOfRound1);
  expect(new Set(round2).size).toBe(8);

  const prevTrack = q.prev();
  expect(prevTrack?.id).toBe(q.tracks()[round2[6]!]?.id);
});

test("history is bounded to MAX_HISTORY_LEN", () => {
  const q = new PlayQueue(sampleTracks(), "LoopAll");
  for (let i = 0; i < MAX_HISTORY_LEN + 50; i++) {
    q.next(true);
  }
  expect(q.getHistoryLen()).toBe(MAX_HISTORY_LEN);
});

test("replaceBvidTracks expands in place and preserves cursor and shuffle bag", () => {
  const tracks = [
    makeTrack("BV1", 10, "Song 1", "A"),
    makeTrack("BV2", 0, "MultiP Album", "B"),
    makeTrack("BV3", 30, "Song 3", "C"),
  ];
  const q = new PlayQueue(tracks, "Shuffle");
  q.selectTrackId("BV3:30");
  expect(q.current()?.id).toBe("BV3:30");

  q.replaceBvidTracks("BV2", [
    makeTrack("BV2", 201, "Part 1", "B"),
    makeTrack("BV2", 202, "Part 2", "B"),
    makeTrack("BV2", 203, "Part 3", "B"),
  ]);

  expect(q.len()).toBe(5);
  expect(q.current()?.id).toBe("BV3:30");
  expect(q.currentIndex()).toBe(4);
  expect(q.getShuffleOrder().length).toBe(5);
  expect(new Set(q.getShuffleOrder()).size).toBe(5);
  expect(q.getShuffleOrder()[q.getShufflePos()]).toBe(4);

  // 展开当前正在播放的 cid == 0 条目时，游标应保持在首个展开分 P 上
  const q2 = new PlayQueue(
    [makeTrack("BV1", 10, "Song 1", "A"), makeTrack("BV2", 0, "MultiP Album", "B")],
    "LoopAll",
  );
  q2.selectIndex(1);
  q2.replaceBvidTracks("BV2", [
    makeTrack("BV2", 201, "Part 1", "B"),
    makeTrack("BV2", 202, "Part 2", "B"),
  ]);
  expect(q2.len()).toBe(3);
  expect(q2.current()?.id).toBe("BV2:201");
  expect(q2.currentIndex()).toBe(1);
});

test("syncTracks reflects additions and removals while anchoring current track", () => {
  const q = new PlayQueue(sampleTracks(), "LoopAll");
  expect(q.next(true)?.id).toBe("BV2:2");

  // 头部新增新收藏歌曲 BV0，同时取消收藏 BV3
  q.syncTracks(
    [
      makeTrack("BV0", 10, "Song 0", "Artist 0"),
      makeTrack("BV1", 1, "Song 1", "Artist 1"),
      makeTrack("BV2", 2, "Song 2", "Artist 2"),
    ],
    "BV2:2",
  );

  expect(q.len()).toBe(3);
  expect(q.current()?.id).toBe("BV2:2");
  expect(q.currentIndex()).toBe(2);
  // 历史记录仍应正确指向 Song 1（新下标 1）
  expect(q.prev()?.id).toBe("BV1:1");
  // 新增的 Song 0 也已进入队列
  expect(q.tracks().some((t) => t.id === "BV0:10")).toBe(true);
  expect(q.tracks().some((t) => t.id === "BV3:3")).toBe(false);
});

test("syncTracks detaches removed current track and advances smoothly in Sequential and LoopAll", () => {
  const seq = new PlayQueue(sampleTracks(), "Sequential");
  expect(seq.next(true)?.id).toBe("BV2:2");

  // 当前播放的 BV2 被取消收藏，剩余 [BV1, BV3]
  seq.syncTracks(
    [makeTrack("BV1", 1, "Song 1", "Artist 1"), makeTrack("BV3", 3, "Song 3", "Artist 3")],
    "BV2:2",
  );
  expect(seq.current()).toBe(null);
  expect(seq.next(true)?.id).toBe("BV3:3");
  expect(seq.next(true)).toBe(null);

  // 末尾正在播放的 BV3 被取消收藏：顺序模式结束，列表循环回到首曲
  const loop = new PlayQueue(sampleTracks(), "LoopAll");
  loop.selectTrackId("BV3:3");
  loop.syncTracks(
    [makeTrack("BV1", 1, "Song 1", "Artist 1"), makeTrack("BV2", 2, "Song 2", "Artist 2")],
    "BV3:3",
  );
  expect(loop.current()).toBe(null);
  expect(loop.next(true)?.id).toBe("BV1:1");
});

test("syncTracks updates Shuffle bag when current track is removed and new tracks are added", () => {
  const q = new PlayQueue(sampleTracks(), "Shuffle");
  const firstId = q.current()!.id;
  const secondId = q.next(true)!.id;

  const remaining = q.tracks().filter((t) => t.id !== secondId);
  const added = makeTrack("BV9", 9, "Song 9", "Artist 9");
  q.syncTracks([added, ...remaining], secondId);

  expect(q.current()).toBe(null);
  expect(q.len()).toBe(3);
  expect(q.getShuffleOrder().length).toBe(3);
  expect(new Set(q.getShuffleOrder()).size).toBe(3);

  // 剩下的两首未播曲目（含新增的 BV9）都应在本轮后续切歌中被播到，不重复已播的 firstId
  const next1 = q.next(true)!.id;
  const next2 = q.next(true)!.id;
  expect(next1).not.toBe(secondId);
  expect(next2).not.toBe(secondId);
  expect(new Set([firstId, next1, next2]).size).toBe(3);
});

test("syncTracks handles empty refreshed list and matches multi-P track to base bvid", () => {
  const q = new PlayQueue(
    [makeTrack("BV1", 10, "Song 1", "A"), makeTrack("BV2", 201, "Part 1", "B")],
    "LoopAll",
  );
  q.selectTrackId("BV2:201");
  q.syncTracks(
    [makeTrack("BV1", 0, "Song 1", "A"), makeTrack("BV2", 0, "MultiP", "B")],
    "BV2:201",
  );
  expect(q.current()?.id).toBe("BV2");

  q.syncTracks([], "BV2");
  expect(q.isEmpty()).toBe(true);
  expect(q.current()).toBe(null);
  expect(q.next(true)).toBe(null);
});
