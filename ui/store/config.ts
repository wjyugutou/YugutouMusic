import type { BiliSessionDto, FavFolderDto } from "yugutou-music-native";
import type { LayoutMode } from "../theme/layout";
import { DEFAULT_THEME_MODE, type ThemeMode } from "../theme/tokens";

export const STORAGE_KEY = "yugutou_music_state_v1";
export const DEFAULT_VOLUME = 0.85;

/** Playback loop / shuffle mode matching `yugutou_music_core::PlayMode`. */
export type PlayMode = "LoopAll" | "Sequential" | "LoopOne" | "Shuffle";

export function nextPlayMode(mode: PlayMode): PlayMode {
  switch (mode) {
    case "LoopAll":
      return "Shuffle";
    case "Shuffle":
      return "LoopOne";
    case "LoopOne":
      return "Sequential";
    case "Sequential":
      return "LoopAll";
  }
}

/** Persisted `snake_case` Bilibili session schema (`v1.2.0` compatible). */
export interface PersistedSessionV1 {
  sessdata: string;
  bili_jct: string;
  dede_user_id: string;
  buvid3: string;
  username: string;
  mid: number;
  face: string;
}

/** Persisted `snake_case` favorite folder schema (`v1.2.0` compatible). */
export interface PersistedFolderV1 {
  id: number;
  title: string;
  media_count: number;
  cover: string;
  mid: number;
  source: "Created" | "Collected" | "Imported";
}

/**
 * Persisted `snake_case` JSON schema stored under `yugutou_music_state_v1`.
 *
 * Strictly decoupled from Rust `nshm` `camelCase` DTOs (`BiliSessionDto`, `FavFolderDto`).
 * Adds optional `theme_mode` which defaults to `"Dark"` when absent on legacy v1.2.0 payloads.
 */
export interface PersistedConfigV1 {
  session: PersistedSessionV1 | null;
  imported_folders: PersistedFolderV1[];
  play_mode: PlayMode;
  layout_mode: LayoutMode;
  theme_mode?: ThemeMode;
  volume: number;
  clean_titles: boolean;
  last_folder_id: number | null;
  last_track_id: string | null;
  skipped_update_version: string | null;
}

/** In-memory application configuration using `camelCase` native DTOs. */
export interface AppConfigState {
  session: BiliSessionDto | null;
  importedFolders: FavFolderDto[];
  playMode: PlayMode;
  layoutMode: LayoutMode;
  themeMode: ThemeMode;
  volume: number;
  cleanTitles: boolean;
  lastFolderId: number | null;
  lastTrackId: string | null;
  skippedUpdateVersion: string | null;
}

export function defaultConfigState(): AppConfigState {
  return {
    session: null,
    importedFolders: [],
    playMode: "LoopAll",
    layoutMode: "Auto",
    themeMode: DEFAULT_THEME_MODE,
    volume: DEFAULT_VOLUME,
    cleanTitles: true,
    lastFolderId: null,
    lastTrackId: null,
    skippedUpdateVersion: null,
  };
}

export function sessionDtoToPersisted(dto: BiliSessionDto): PersistedSessionV1 {
  return {
    sessdata: dto.sessdata,
    bili_jct: dto.biliJct,
    dede_user_id: dto.dedeUserId,
    buvid3: dto.buvid3,
    username: dto.username,
    mid: dto.mid,
    face: dto.face,
  };
}

export function persistedToSessionDto(raw: unknown): BiliSessionDto | null {
  if (!raw || typeof raw !== "object") {
    return null;
  }
  const obj = raw as Record<string, unknown>;
  const sessdata = typeof obj.sessdata === "string" ? obj.sessdata : "";
  if (sessdata.trim().length === 0) {
    return null;
  }
  return {
    sessdata,
    biliJct: typeof obj.bili_jct === "string" ? obj.bili_jct : "",
    dedeUserId: typeof obj.dede_user_id === "string" ? obj.dede_user_id : "",
    buvid3: typeof obj.buvid3 === "string" ? obj.buvid3 : "",
    username: typeof obj.username === "string" ? obj.username : "",
    mid: typeof obj.mid === "number" && Number.isFinite(obj.mid) ? obj.mid : 0,
    face: typeof obj.face === "string" ? obj.face : "",
  };
}

function normalizeFolderSource(raw: unknown): "Created" | "Collected" | "Imported" {
  if (raw === "Created" || raw === "Collected" || raw === "Imported") {
    return raw;
  }
  return "Imported";
}

export function folderDtoToPersisted(dto: FavFolderDto): PersistedFolderV1 {
  return {
    id: dto.id,
    title: dto.title,
    media_count: dto.mediaCount,
    cover: dto.cover,
    mid: dto.mid,
    source: normalizeFolderSource(dto.source),
  };
}

export function persistedToFolderDto(raw: unknown): FavFolderDto | null {
  if (!raw || typeof raw !== "object") {
    return null;
  }
  const obj = raw as Record<string, unknown>;
  if (typeof obj.id !== "number" || !Number.isFinite(obj.id) || obj.id <= 0) {
    return null;
  }
  const title = typeof obj.title === "string" ? obj.title : `收藏夹 ${obj.id}`;
  const mediaCount =
    typeof obj.media_count === "number" && Number.isFinite(obj.media_count)
      ? Math.max(0, Math.floor(obj.media_count))
      : 0;
  return {
    id: obj.id,
    title,
    mediaCount,
    cover: typeof obj.cover === "string" ? obj.cover : "",
    mid: typeof obj.mid === "number" && Number.isFinite(obj.mid) ? obj.mid : 0,
    source: normalizeFolderSource(obj.source),
  };
}

export function normalizePlayMode(raw: unknown): PlayMode {
  if (raw === "LoopAll" || raw === "Sequential" || raw === "LoopOne" || raw === "Shuffle") {
    return raw;
  }
  if (raw === "Sequence") {
    return "Sequential";
  }
  return "LoopAll";
}

export function normalizeLayoutMode(raw: unknown): LayoutMode {
  if (raw === "Auto" || raw === "Desktop" || raw === "Mobile" || raw === "Car") {
    return raw;
  }
  return "Auto";
}

export function normalizeThemeMode(raw: unknown): ThemeMode {
  if (raw === "System" || raw === "Dark" || raw === "Light") {
    return raw;
  }
  return DEFAULT_THEME_MODE;
}

export function configStateToPersisted(state: AppConfigState): PersistedConfigV1 {
  return {
    session: state.session ? sessionDtoToPersisted(state.session) : null,
    imported_folders: state.importedFolders.map(folderDtoToPersisted),
    play_mode: state.playMode,
    layout_mode: state.layoutMode,
    theme_mode: state.themeMode,
    volume: Math.max(0, Math.min(1, state.volume)),
    clean_titles: state.cleanTitles,
    last_folder_id: state.lastFolderId,
    last_track_id: state.lastTrackId,
    skipped_update_version: state.skippedUpdateVersion,
  };
}

/** Parses `yugutou_music_state_v1` JSON (tolerating legacy v1.2.0 fields & missing `theme_mode`). */
export function parsePersistedConfigJson(raw: string): AppConfigState {
  const parsed: unknown = JSON.parse(raw);
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("配置 JSON 根节点必须是对象");
  }
  const obj = parsed as Record<string, unknown>;
  const rawFolders = Array.isArray(obj.imported_folders) ? obj.imported_folders : [];
  const importedFolders: FavFolderDto[] = [];
  for (const item of rawFolders) {
    const folder = persistedToFolderDto(item);
    if (folder) {
      importedFolders.push(folder);
    }
  }

  const volume =
    typeof obj.volume === "number" && Number.isFinite(obj.volume)
      ? Math.max(0, Math.min(1, obj.volume))
      : DEFAULT_VOLUME;

  const lastFolderId =
    typeof obj.last_folder_id === "number" && Number.isFinite(obj.last_folder_id)
      ? obj.last_folder_id
      : null;

  const lastTrackId =
    typeof obj.last_track_id === "string" && obj.last_track_id.length > 0
      ? obj.last_track_id
      : null;

  const skippedUpdateVersion =
    typeof obj.skipped_update_version === "string" && obj.skipped_update_version.length > 0
      ? obj.skipped_update_version
      : null;

  return {
    session: persistedToSessionDto(obj.session),
    importedFolders,
    playMode: normalizePlayMode(obj.play_mode),
    layoutMode: normalizeLayoutMode(obj.layout_mode),
    themeMode: normalizeThemeMode(obj.theme_mode),
    volume,
    cleanTitles: typeof obj.clean_titles === "boolean" ? obj.clean_titles : true,
    lastFolderId,
    lastTrackId,
    skippedUpdateVersion,
  };
}

export function serializePersistedConfig(state: AppConfigState): string {
  return JSON.stringify(configStateToPersisted(state), null, 2);
}

/**
 * Exports non-sensitive multi-device sync JSON (`snake_case`):
 * preserves `theme_mode`, folders, and playback preferences while stripping
 * `session` (`SESSDATA` / `bili_jct`) and `skipped_update_version`.
 */
export function exportSyncJson(state: AppConfigState): string {
  const sanitized: AppConfigState = {
    ...state,
    session: null,
    skippedUpdateVersion: null,
    lastFolderId: null,
    lastTrackId: null,
  };
  return serializePersistedConfig(sanitized);
}

/**
 * Merges an imported sync JSON payload into `current`, always preserving the
 * active device's `session` and `skippedUpdateVersion`.
 */
export function importSyncJson(raw: string, current: AppConfigState): AppConfigState {
  const imported = parsePersistedConfigJson(raw);
  const mergedFolders: FavFolderDto[] = [...current.importedFolders];
  for (const folder of imported.importedFolders) {
    const idx = mergedFolders.findIndex((f) => f.id === folder.id);
    if (idx >= 0) {
      mergedFolders[idx] = folder;
    } else {
      mergedFolders.push(folder);
    }
  }
  return {
    ...current,
    importedFolders: mergedFolders,
    playMode: imported.playMode,
    layoutMode: imported.layoutMode,
    themeMode: imported.themeMode,
    volume: imported.volume,
    cleanTitles: imported.cleanTitles,
  };
}

export interface StorageBackend {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

/**
 * Hydration latch guarding `Storage.setItem(STORAGE_KEY, ...)`.
 * Prevents pre-hydration mutations from overwriting an existing user's persisted state.
 */
export class ConfigPersistenceLatch {
  private hydratedFlag: boolean;

  constructor(
    private readonly storage: StorageBackend,
    hydratedInitially: boolean,
  ) {
    this.hydratedFlag = hydratedInitially;
  }

  get hydrated(): boolean {
    return this.hydratedFlag;
  }

  async hydrate(): Promise<AppConfigState | null> {
    let loaded: AppConfigState | null = null;
    try {
      const raw = await this.storage.getItem(STORAGE_KEY);
      if (raw) {
        loaded = parsePersistedConfigJson(raw);
      }
    } catch {
      loaded = null;
    } finally {
      this.hydratedFlag = true;
    }
    return loaded;
  }

  persist(state: AppConfigState): boolean {
    if (!this.hydratedFlag) {
      return false;
    }
    const json = serializePersistedConfig(state);
    void this.storage.setItem(STORAGE_KEY, json).catch(() => {});
    return true;
  }
}

