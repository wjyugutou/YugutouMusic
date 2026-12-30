import type { LyricsDto, TrackDto } from "yugutou-music-native";
import type { PlayMode } from "../store/config";

/** Formats seconds as `MM:SS` or `H:MM:SS`. */
export function formatDuration(totalSecs: number): string {
  const safe = Math.max(0, Math.floor(Number.isFinite(totalSecs) ? totalSecs : 0));
  const hours = Math.floor(safe / 3600);
  const mins = Math.floor((safe % 3600) / 60);
  const secs = safe % 60;
  const mm = String(mins).padStart(2, "0");
  const ss = String(secs).padStart(2, "0");
  return hours > 0 ? `${hours}:${mm}:${ss}` : `${mm}:${ss}`;
}

/** Formats byte sizes in human-readable units. */
export function formatBytes(bytes: number): string {
  const safe = Math.max(0, Number.isFinite(bytes) ? bytes : 0);
  const KB = 1024;
  const MB = KB * 1024;
  const GB = MB * 1024;
  if (safe >= GB) {
    return `${(safe / GB).toFixed(2)} GB`;
  }
  if (safe >= MB) {
    return `${(safe / MB).toFixed(1)} MB`;
  }
  if (safe >= KB) {
    return `${(safe / KB).toFixed(1)} KB`;
  }
  return `${Math.floor(safe)} B`;
}

/** Human-readable Chinese label for playback mode. */
export function playModeLabel(mode: PlayMode): string {
  switch (mode) {
    case "LoopAll":
      return "列表循环";
    case "Sequential":
      return "顺序播放";
    case "LoopOne":
      return "单曲循环";
    case "Shuffle":
      return "随机播放";
  }
}

/** Human-readable Chinese label for lyric source. */
export function lyricSourceLabel(lyrics: Pick<LyricsDto, "sourceKind" | "sourceAi">): string {
  if (lyrics.sourceKind === "bili_subtitle") {
    return lyrics.sourceAi ? "B站 AI 字幕" : "B站 CC 字幕";
  }
  return "LRCLIB";
}

/** Returns cleaned or raw track title matching `Track::display_title`. */
export function trackDisplayTitle(
  track: Pick<TrackDto, "title" | "rawTitle">,
  clean: boolean,
): string {
  return clean && track.title.length > 0 ? track.title : track.rawTitle;
}

/** Computes canonical audio cache key matching `AudioCache::cache_key(bvid, cid)`. */
export function trackCacheKey(bvid: string, cid: number): string {
  const safeBvid = bvid.replace(/[^0-9A-Za-z_-]/g, "_");
  return `${safeBvid}_${cid}`;
}
