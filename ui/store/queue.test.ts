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

  // Expanding currently playing cid == 0 entry keeps cursor on its first expanded page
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
