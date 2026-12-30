import type { LyricsDto, TrackDto } from "yugutou-music-native";
import type { PlayMode } from "../store/config";

/** 将秒数格式化为 `MM:SS` 或 `H:MM:SS`。 */
export function formatDuration(totalSecs: number): string {
  const safe = Math.max(0, Math.floor(Number.isFinite(totalSecs) ? totalSecs : 0));
  const hours = Math.floor(safe / 3600);
  const mins = Math.floor((safe % 3600) / 60);
  const secs = safe % 60;
  const mm = String(mins).padStart(2, "0");
  const ss = String(secs).padStart(2, "0");
  return hours > 0 ? `${hours}:${mm}:${ss}` : `${mm}:${ss}`;
}

/** 将字节数格式化为易读的存储单位。 */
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

/** 播放模式对应的中文标签。 */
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

/** 歌词来源对应的中文标签。 */
export function lyricSourceLabel(lyrics: Pick<LyricsDto, "sourceKind" | "sourceAi">): string {
  if (lyrics.sourceKind === "bili_subtitle") {
    return lyrics.sourceAi ? "B站 AI 字幕" : "B站 CC 字幕";
  }
  return "LRCLIB";
}

/** 返回清洗后或原始曲目标题，与 `Track::display_title` 行为一致。 */
export function trackDisplayTitle(
  track: Pick<TrackDto, "title" | "rawTitle">,
  clean: boolean,
): string {
  return clean && track.title.length > 0 ? track.title : track.rawTitle;
}

/** 计算规范音频缓存键，与 `AudioCache::cache_key(bvid, cid)` 行为一致。 */
export function trackCacheKey(bvid: string, cid: number): string {
  const safeBvid = bvid.replace(/[^0-9A-Za-z_-]/g, "_");
  return `${safeBvid}_${cid}`;
}
