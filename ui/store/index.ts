import {
  Clipboard,
  openUrl,
  setColorScheme,
  signal,
  Storage,
  untracked,
  type Signal,
} from "nsh";
import process from "process";
import {
  MusicEngine,
  type BiliSessionDto,
  type CacheStatsDto,
  type FavFolderDto,
  type LyricsDto,
  type TrackDto,
} from "yugutou-music-native";
import { playModeLabel } from "../theme/format";
import { layoutModeLabel, nextLayoutMode, type LayoutMode } from "../theme/layout";
import {
  themeModeLabel,
  themeModeToColorScheme,
  type ThemeMode,
} from "../theme/tokens";
import { AuthController, type QrLoginPhase } from "./auth";
import {
  ConfigPersistenceLatch,
  defaultConfigState,
  exportSyncJson,
  importSyncJson,
  nextPlayMode,
  parsePersistedConfigJson,
  type AppConfigState,
  type PlayMode,
  type StorageBackend,
} from "./config";
import { LibraryController } from "./library";
import { LyricsController, type LyricsState } from "./lyrics";
import { PlaybackController, type PlaybackPhase } from "./playback";
import { PlayQueue } from "./queue";
import { UiState } from "./uiState";
import { RELEASES_URL, UpdaterController, type UpdaterPhase } from "./updater";

export type { StorageBackend };

export interface CreateStoreOptions {
  /** Pre-read JSON from top-level `await Storage.getItem(STORAGE_KEY)`. */
  preloadedRaw?: string | null;
  /** When true, starts unhydrated (`hydrated = false`) until `hydrateFromStorage()` finishes. */
  deferHydration?: boolean;
  /** Skip network/media startup side effects (useful in headless unit tests). */
  skipStartupSideEffects?: boolean;
  /** Skip initial `setColorScheme` call when already applied pre-mount in `App.tsx`. */
  skipInitialColorScheme?: boolean;
  /** Injectable storage backend (defaults to NSH `Storage`). */
  storage?: StorageBackend;
}

/** Central reactive store aggregating signals, `MusicEngine`, `PlayQueue`, and sub-controllers. */
export class AppStore {
  readonly ui = new UiState();
  readonly engine: MusicEngine;
  readonly queue: PlayQueue;
  queueFolderId: number | null = null;
  skippedUpdateVersion: string | null;

  readonly session: Signal<BiliSessionDto | null>;
  readonly folders: Signal<FavFolderDto[]>;
  readonly selectedFolderId: Signal<number | null>;
  readonly tracks: Signal<TrackDto[]> = signal<TrackDto[]>([]);
  readonly hasTracks: Signal<boolean> = signal(false);
  readonly currentTrack: Signal<TrackDto | null> = signal<TrackDto | null>(null);
  readonly currentTrackId: Signal<string | null>;
  readonly qrPhase: Signal<QrLoginPhase> = signal<QrLoginPhase>({ kind: "idle" });

  readonly playMode: Signal<PlayMode>;
  readonly layoutMode: Signal<LayoutMode>;
  readonly themeMode: Signal<ThemeMode>;
  readonly preMuteVolume: Signal<number>;

  readonly playbackPhase: Signal<PlaybackPhase> = signal<PlaybackPhase>({ kind: "idle" });
  readonly isPlaying: Signal<boolean> = signal(false);
  readonly isBuffering: Signal<boolean> = signal(false);
  readonly positionSecs: Signal<number> = signal(0);
  readonly positionMs: Signal<number> = signal(0);
  readonly durationSecs: Signal<number> = signal(0);
  readonly lyrics: Signal<LyricsDto | null> = signal<LyricsDto | null>(null);
  readonly activeLyricIndex: Signal<number | null> = signal<number | null>(null);
  readonly lyricsState: Signal<LyricsState> = signal<LyricsState>({ kind: "idle" });
  readonly volume: Signal<number>;
  readonly qualityLabel: Signal<string> = signal("");
  readonly cleanTitles: Signal<boolean>;
  readonly loadingFolder: Signal<boolean> = signal(false);
  readonly updaterPhase: Signal<UpdaterPhase> = signal<UpdaterPhase>({ kind: "idle" });
  readonly updaterLastChecked: Signal<string | null> = signal<string | null>(null);
  readonly statusMessage: Signal<string> = signal(
    "就绪 · 可登录 B站同步收藏夹，或直接输入公开收藏夹 ID",
  );
  readonly cacheStats: Signal<CacheStatsDto>;
  readonly cachedKeys: Signal<Set<string>>;

  readonly auth: AuthController;
  readonly library: LibraryController;
  readonly playback: PlaybackController;
  readonly lyricsCtrl: LyricsController;
  readonly updater: UpdaterController;

  private readonly persistence: ConfigPersistenceLatch;

  private constructor(persisted: AppConfigState, hydrated: boolean, storage: StorageBackend) {
    this.persistence = new ConfigPersistenceLatch(storage, hydrated);
    this.engine = new MusicEngine(persisted.session, process.dataDir);
    this.queue = new PlayQueue([], persisted.playMode);
    this.skippedUpdateVersion = persisted.skippedUpdateVersion;

    this.session = signal<BiliSessionDto | null>(persisted.session);
    this.folders = signal<FavFolderDto[]>(persisted.importedFolders);
    this.selectedFolderId = signal<number | null>(persisted.lastFolderId);
    this.currentTrackId = signal<string | null>(persisted.lastTrackId);
    this.playMode = signal<PlayMode>(persisted.playMode);
    this.layoutMode = signal<LayoutMode>(persisted.layoutMode);
    this.themeMode = signal<ThemeMode>(persisted.themeMode);
    this.preMuteVolume = signal<number>(Math.max(0.05, Math.min(1, persisted.volume)));
    this.volume = signal<number>(Math.max(0, Math.min(1, persisted.volume)));
    this.cleanTitles = signal<boolean>(persisted.cleanTitles);

    this.cacheStats = signal<CacheStatsDto>(this.engine.getCacheStats());
    this.cachedKeys = signal<Set<string>>(new Set(this.engine.listCachedKeys()));

    this.auth = new AuthController(this);
    this.library = new LibraryController(this);
    this.playback = new PlaybackController(this);
    this.lyricsCtrl = new LyricsController(this);
    this.updater = new UpdaterController(this);
  }

  static create(options: CreateStoreOptions = {}): AppStore {
    const storage = options.storage ?? Storage;
    let initial = defaultConfigState();
    let hydrated = !options.deferHydration;

    if (!options.deferHydration && options.preloadedRaw) {
      try {
        initial = parsePersistedConfigJson(options.preloadedRaw);
      } catch {
        initial = defaultConfigState();
      }
    }

    const store = new AppStore(initial, hydrated, storage);
    if (!options.skipInitialColorScheme) {
      store.applyColorScheme(initial.themeMode);
    }

    if (!options.skipStartupSideEffects) {
      store.playback.installMediaSessionHandlers();
      if (hydrated) {
        store.startInitialFolderLoad();
        store.updater.checkForUpdates(true);
      } else {
        void store.hydrateFromStorage();
      }
    }

    return store;
  }

  get hydrated(): boolean {
    return this.persistence.hydrated;
  }

  /** Asynchronously hydrates config from `Storage` and unlocks `persist()` afterwards. */
  async hydrateFromStorage(loadInitialFolder = true): Promise<void> {
    const cfg = await this.persistence.hydrate();
    if (cfg) {
      this.applyConfigState(cfg);
    }

    if (loadInitialFolder) {
      this.startInitialFolderLoad();
      this.updater.checkForUpdates(true);
    }
  }

  snapshotConfig(): AppConfigState {
    return untracked(() => ({
      session: this.session(),
      importedFolders: this.folders(),
      playMode: this.playMode(),
      layoutMode: this.layoutMode(),
      themeMode: this.themeMode(),
      volume: this.volume(),
      cleanTitles: this.cleanTitles(),
      lastFolderId: this.selectedFolderId(),
      lastTrackId: this.currentTrackId(),
      skippedUpdateVersion: this.skippedUpdateVersion,
    }));
  }

  /** Persists state to `Storage`. Strictly no-op until `hydrated === true`. */
  persist(): void {
    this.persistence.persist(this.snapshotConfig());
  }

  setThemeMode(mode: ThemeMode): void {
    this.themeMode.set(mode);
    this.applyColorScheme(mode);
    this.statusMessage.set(`已切换主题外观：${themeModeLabel(mode)}`);
    this.persist();
  }

  cycleLayoutMode(): void {
    const next = nextLayoutMode(untracked(() => this.layoutMode()));
    this.setLayoutMode(next);
  }

  setLayoutMode(mode: LayoutMode): void {
    this.layoutMode.set(mode);
    this.statusMessage.set(`已切换视图：${layoutModeLabel(mode)}`);
    this.persist();
  }

  setPlayMode(mode: PlayMode): void {
    this.playMode.set(mode);
    this.queue.setMode(mode);
    this.statusMessage.set(`播放模式：${playModeLabel(mode)}`);
    this.persist();
  }

  toggleShuffle(): void {
    const current = untracked(() => this.playMode());
    this.setPlayMode(current === "Shuffle" ? "LoopAll" : "Shuffle");
  }

  cycleRepeatMode(): void {
    const current = untracked(() => this.playMode());
    if (current === "LoopAll") {
      this.setPlayMode("LoopOne");
    } else if (current === "LoopOne") {
      this.setPlayMode("Sequential");
    } else {
      this.setPlayMode("LoopAll");
    }
  }

  cyclePlayMode(): void {
    const next = nextPlayMode(untracked(() => this.playMode()));
    this.setPlayMode(next);
  }

  toggleCleanTitles(): void {
    const next = !untracked(() => this.cleanTitles());
    this.cleanTitles.set(next);
    this.statusMessage.set(next ? "已开启歌名智能清洗" : "已显示原始 B站标题");
    this.persist();
  }

  openReleasesPage(): void {
    void openUrl(RELEASES_URL).catch(() => {});
    this.statusMessage.set("已打开 GitHub Releases 发布页");
  }

  copySyncConfig(): void {
    const snap = this.snapshotConfig();
    const syncPayload: AppConfigState = {
      ...snap,
      importedFolders: snap.importedFolders.filter((f) => f.source === "Imported"),
    };
    const json = exportSyncJson(syncPayload);
    void Clipboard.writeText(json).catch(() => {});
    this.statusMessage.set("已复制多端同步配置 JSON 到剪贴板（不含敏感 Cookie）");
  }

  importSyncConfigFromJson(raw: string): boolean {
    try {
      const merged = importSyncJson(raw, this.snapshotConfig());
      this.applyConfigState(merged);
      this.persist();
      this.statusMessage.set("已成功导入多端同步配置");
      return true;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      this.statusMessage.set(`导入配置失败：${msg}`);
      return false;
    }
  }

  private applyConfigState(cfg: AppConfigState): void {
    this.session.set(cfg.session);
    this.folders.set(cfg.importedFolders);
    this.selectedFolderId.set(cfg.lastFolderId);
    this.currentTrackId.set(cfg.lastTrackId);
    this.playMode.set(cfg.playMode);
    this.queue.setMode(cfg.playMode);
    this.layoutMode.set(cfg.layoutMode);
    this.themeMode.set(cfg.themeMode);
    this.volume.set(Math.max(0, Math.min(1, cfg.volume)));
    this.preMuteVolume.set(Math.max(0.05, Math.min(1, cfg.volume)));
    this.cleanTitles.set(cfg.cleanTitles);
    this.skippedUpdateVersion = cfg.skippedUpdateVersion;
    this.applyColorScheme(cfg.themeMode);
    void this.engine.setSession(cfg.session).catch(() => {});
  }

  private applyColorScheme(mode: ThemeMode): void {
    try {
      setColorScheme(themeModeToColorScheme(mode));
    } catch {
      // Safe fallback in environments where colorScheme cannot be set.
    }
  }

  private startInitialFolderLoad(): void {
    const folders = untracked(() => this.folders());
    const lastId = untracked(() => this.selectedFolderId());
    const initialId =
      (lastId !== null && folders.some((f) => f.id === lastId) ? lastId : null) ??
      folders[0]?.id ??
      null;
    if (initialId !== null) {
      this.selectedFolderId.set(initialId);
      this.library.loadFolderTracks(initialId, false);
    }
  }
}
