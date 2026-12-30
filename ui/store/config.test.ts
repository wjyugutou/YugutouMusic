import { expect, test } from "nsh/test";
import {
  ConfigPersistenceLatch,
  defaultConfigState,
  exportSyncJson,
  importSyncJson,
  parsePersistedConfigJson,
  serializePersistedConfig,
  STORAGE_KEY,
  type AppConfigState,
  type StorageBackend,
} from "./config";
import { findLyricLineIndexAt } from "./lyrics";
import {
  formatUpdateVersionRange,
  parseReleaseNotesLines,
  pickPlatformAsset,
  shouldPromptShellUpdate,
  shouldSuppressSkippedVersion,
  updateSkipKey,
} from "./updater";
import { resolveLayoutMode } from "../theme/layout";

test("deserializes legacy v1.2.0 snake_case config without theme_mode and defaults to Dark", () => {
  const legacyV120Json = JSON.stringify({
    session: {
      sessdata: "secret_sess_123",
      bili_jct: "csrf_tok",
      dede_user_id: "42001",
      buvid3: "buvid_abc",
      username: "鱼骨头",
      mid: 42001,
      face: "https://i0.hdslb.com/face.jpg",
    },
    imported_folders: [
      {
        id: 123456,
        title: "深夜歌单",
        media_count: 88,
        cover: "https://i0.hdslb.com/cover.jpg",
        mid: 42001,
        source: "Created",
      },
    ],
    play_mode: "LoopOne",
    layout_mode: "Car",
    volume: 0.72,
    clean_titles: false,
    last_folder_id: 123456,
    last_track_id: "BV1xx:999",
    skipped_update_version: "1.2.1",
    // 已废弃的旧版字段应静默忽略：
    auto_cache: false,
    cached_tracks: [{ id: "BV1:1" }],
  });

  const cfg = parsePersistedConfigJson(legacyV120Json);
  expect(cfg.themeMode).toBe("Dark");
  expect(cfg.playMode).toBe("LoopOne");
  expect(cfg.layoutMode).toBe("Car");
  expect(cfg.volume).toBe(0.72);
  expect(cfg.cleanTitles).toBe(false);
  expect(cfg.lastFolderId).toBe(123456);
  expect(cfg.lastTrackId).toBe("BV1xx:999");
  expect(cfg.skippedUpdateVersion).toBe("1.2.1");

  // snake_case -> camelCase DTO 映射
  expect(cfg.session?.sessdata).toBe("secret_sess_123");
  expect(cfg.session?.biliJct).toBe("csrf_tok");
  expect(cfg.session?.dedeUserId).toBe("42001");
  expect(cfg.session?.mid).toBe(42001);
  expect(cfg.importedFolders.length).toBe(1);
  expect(cfg.importedFolders[0]?.mediaCount).toBe(88);

  // 往返序列化在磁盘上保留 snake_case 并补全 theme_mode
  const serialized = serializePersistedConfig(cfg);
  const rawObj = JSON.parse(serialized) as Record<string, unknown>;
  expect(rawObj.theme_mode).toBe("Dark");
  expect(rawObj.play_mode).toBe("LoopOne");
  expect(rawObj.clean_titles).toBe(false);
  expect((rawObj.session as Record<string, unknown>).bili_jct).toBe("csrf_tok");
  expect(
    ((rawObj.imported_folders as Record<string, unknown>[])[0] ?? {}).media_count,
  ).toBe(88);
});

test("exportSyncJson strips session and skipped_update_version while preserving theme_mode", () => {
  const state: AppConfigState = {
    ...defaultConfigState(),
    session: {
      sessdata: "top_secret_cookie",
      biliJct: "csrf_xyz",
      dedeUserId: "99",
      buvid3: "b3",
      username: "Tester",
      mid: 99,
      face: "",
    },
    importedFolders: [
      {
        id: 777,
        title: "通勤歌单",
        mediaCount: 25,
        cover: "",
        mid: 0,
        source: "Imported",
      },
    ],
    playMode: "Shuffle",
    layoutMode: "Desktop",
    themeMode: "Light",
    skippedUpdateVersion: "1.3.0",
  };

  const exported = exportSyncJson(state);
  expect(exported).not.toContain("top_secret_cookie");
  expect(exported).not.toContain("csrf_xyz");
  expect(exported).not.toContain("1.3.0");

  const restored = parsePersistedConfigJson(exported);
  expect(restored.session).toBe(null);
  expect(restored.skippedUpdateVersion).toBe(null);
  expect(restored.themeMode).toBe("Light");
  expect(restored.playMode).toBe("Shuffle");
  expect(restored.layoutMode).toBe("Desktop");
  expect(restored.importedFolders.length).toBe(1);

  // importSyncJson 保留当前设备的 session 与跳过更新版本号
  const target: AppConfigState = {
    ...defaultConfigState(),
    session: state.session,
    skippedUpdateVersion: "1.4.0",
  };
  const merged = importSyncJson(exported, target);
  expect(merged.session?.sessdata).toBe("top_secret_cookie");
  expect(merged.skippedUpdateVersion).toBe("1.4.0");
  expect(merged.themeMode).toBe("Light");
  expect(merged.importedFolders.length).toBe(1);
});

test("ConfigPersistenceLatch blocks Storage.setItem until hydration completes", async () => {
  const writes: { key: string; value: string }[] = [];
  const storedV120 = JSON.stringify({
    session: {
      sessdata: "existing_user_cookie",
      bili_jct: "jct",
      dede_user_id: "7",
      buvid3: "",
      username: "OldUser",
      mid: 7,
      face: "",
    },
    play_mode: "Shuffle",
    layout_mode: "Auto",
    volume: 0.6,
    clean_titles: true,
    imported_folders: [],
  });

  const mockStorage: StorageBackend = {
    async getItem(key: string): Promise<string | null> {
      return key === STORAGE_KEY ? storedV120 : null;
    },
    async setItem(key: string, value: string): Promise<void> {
      writes.push({ key, value });
    },
  };

  const latch = new ConfigPersistenceLatch(mockStorage, false);
  expect(latch.hydrated).toBe(false);

  // 水合完成前的写入必须被拦截，不得覆盖已有持久化存储
  const wroteBefore = latch.persist({ ...defaultConfigState(), themeMode: "Light" });
  expect(wroteBefore).toBe(false);
  expect(writes.length).toBe(0);

  // 从既有 v1.2.0 配置水合恢复
  const loaded = await latch.hydrate();
  expect(latch.hydrated).toBe(true);
  expect(loaded?.session?.sessdata).toBe("existing_user_cookie");
  expect(loaded?.themeMode).toBe("Dark");
  expect(loaded?.playMode).toBe("Shuffle");

  // 水合完成后的写入应正常持久化
  const updated: AppConfigState = { ...loaded!, themeMode: "Light" };
  const wroteAfter = latch.persist(updated);
  expect(wroteAfter).toBe(true);
  expect(writes.length).toBe(1);
  expect(writes[0]?.key).toBe(STORAGE_KEY);
  const saved = parsePersistedConfigJson(writes[0]!.value);
  expect(saved.themeMode).toBe("Light");
  expect(saved.session?.sessdata).toBe("existing_user_cookie");
});

test("updater helpers, lyrics binary search, and layout resolution match core behavior", () => {
  const notes = parseReleaseNotesLines("# v1.3.0\n\n- 双主题切换\n* OTA 热更新\n---\n<!-- ignore -->", 6);
  expect(notes).toEqual(["v1.3.0", "双主题切换", "OTA 热更新"]);

  const assets = [
    { name: "app-linux.AppImage", size: 100, downloadUrl: "https://example.com/a" },
    { name: "app-win.zip", size: 200, downloadUrl: "https://example.com/w" },
    { name: "app-android.apk", size: 300, downloadUrl: "https://example.com/apk" },
  ];
  expect(pickPlatformAsset(assets, "windows")?.name).toBe("app-win.zip");
  expect(pickPlatformAsset(assets, "android")?.name).toBe("app-android.apk");

  const pkgKey = updateSkipKey("v1.3.0", 8, "package");
  expect(pkgKey).toBe("1.3.0+b8");
  expect(shouldSuppressSkippedVersion(true, "1.3.0+b8", pkgKey)).toBe(true);
  expect(shouldSuppressSkippedVersion(false, "1.3.0+b8", pkgKey)).toBe(false);

  // 已通过热更运行最新代码时（shell === true），不再提示重复安装完整壳包
  expect(shouldPromptShellUpdate(null)).toBe(false);
  expect(shouldPromptShellUpdate({ shell: true })).toBe(false);
  expect(shouldPromptShellUpdate({ shell: false })).toBe(true);

  // 同版本热更仅递增 build、跨版本热更与原生壳更新的版本区间展示
  expect(
    formatUpdateVersionRange("2.2.0", 9, {
      kind: "package",
      version: "2.2.0",
      build: 10,
      shellOnly: false,
    }),
  ).toBe("v2.2.0 (build 9 → 10)");
  expect(
    formatUpdateVersionRange("2.0.0", 7, {
      kind: "package",
      version: "2.1.0",
      build: 8,
      shellOnly: false,
    }),
  ).toBe("v2.0.0 → v2.1.0 (build 8)");
  expect(
    formatUpdateVersionRange(
      "2.1.0",
      8,
      { kind: "shell", version: "2.1.0", build: null, shellOnly: true },
      "2.0.0",
    ),
  ).toBe("v2.0.0 → v2.1.0");
  expect(
    formatUpdateVersionRange(
      "2.2.0",
      9,
      { kind: "shell", version: "3.0.0", build: null, shellOnly: false },
      "2.0.0",
    ),
  ).toBe("v2.2.0 → v3.0.0");

  const lyrics = {
    sourceKind: "lrclib",
    sourceLabel: "LRCLIB",
    sourceLan: null,
    sourceAi: false,
    sourceLrclibId: 1,
    synced: true,
    offsetMs: 0,
    lines: [
      { startMs: 1000, endMs: 4000, text: "Line 1" },
      { startMs: 9000, endMs: 12000, text: "Line 2" },
    ],
  };
  expect(findLyricLineIndexAt(lyrics, 500)).toBe(null);
  expect(findLyricLineIndexAt(lyrics, 2000)).toBe(0);
  // endMs(4000) 与 next.startMs(9000) 间隔 5000ms >= 3000ms 间奏阈值 -> null
  expect(findLyricLineIndexAt(lyrics, 5000)).toBe(null);
  expect(findLyricLineIndexAt(lyrics, 9500)).toBe(1);
  // 超过最后一行 endMs -> null
  expect(findLyricLineIndexAt(lyrics, 12500)).toBe(null);

  expect(resolveLayoutMode("Auto", 1280, 800, true)).toBe("Desktop");
  expect(resolveLayoutMode("Auto", 412, 915, false)).toBe("Mobile");
  expect(resolveLayoutMode("Auto", 1280, 720, false)).toBe("Car");
  expect(resolveLayoutMode("Auto", 839, 600, false)).toBe("Mobile");
});
