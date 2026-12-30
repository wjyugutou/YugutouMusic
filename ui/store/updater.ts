import { appInfo, locale, openUrl, platform, untracked } from "nsh";
import {
  checkForPackage,
  checkForUpdate,
  downloadPackage,
  downloadUpdate,
  installAndRestart,
  installOnQuit,
  restartToPackage,
  shellInfo,
  type AppUpdate,
  type PackageUpdate,
} from "nsh/updater";
import { NativeRuntime, type ReleaseAssetDto, type ReleaseInfoDto } from "yugutou-music-native";
import { formatBytes } from "../theme/format";
import type { AppStore } from "./index";

export const GITHUB_REPO = "wjyugutou/YugutouMusic";
export const RELEASES_URL = "https://github.com/wjyugutou/YugutouMusic/releases";
const PROGRESS_EMIT_INTERVAL_MS = 80;

export type UpdateKind = "package" | "shell" | "github";

export interface UpdateAvailableInfo {
  readonly kind: UpdateKind;
  readonly version: string;
  readonly build: number | null;
  readonly publishedDate: string | null;
  readonly assetName: string | null;
  readonly assetSize: number | null;
  readonly notesLines: string[];
  readonly downloadUrl: string;
  readonly canInstallInApp: boolean;
  /** 当 `AppUpdate.shell === true` 时为 true（代码包已是最新，仅原生壳版本落后）。 */
  readonly shellOnly: boolean;
}

export interface UpdateDownloadProgress {
  readonly info: UpdateAvailableInfo;
  readonly kind: UpdateKind;
  readonly version: string;
  readonly build: number | null;
  readonly assetName: string;
  readonly received: number;
  readonly total: number | null;
  readonly speedBytesPerSec: number | null;
}

export interface UpdateReadyInfo {
  readonly kind: UpdateKind;
  readonly version: string;
  readonly build: number | null;
  readonly needsManualRestartOnMobile: boolean;
}

export type UpdaterPhase =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "available"; info: UpdateAvailableInfo }
  | { kind: "downloading"; progress: UpdateDownloadProgress }
  | { kind: "readyToInstall"; info: UpdateReadyInfo }
  | { kind: "installing"; info: UpdateReadyInfo }
  | { kind: "upToDate" }
  | { kind: "error"; message: string };

export function downloadProgressPercent(progress: UpdateDownloadProgress): number {
  if (!progress.total || progress.total <= 0) return 0;
  return Math.max(0, Math.min(100, (progress.received / progress.total) * 100));
}

export function isUpdaterPanelVisible(phase: UpdaterPhase): boolean {
  return phase.kind !== "idle";
}

export function isUpdaterBusy(phase: UpdaterPhase): boolean {
  return phase.kind === "checking" || phase.kind === "downloading" || phase.kind === "installing";
}

export function hasActionableUpdate(phase: UpdaterPhase): boolean {
  return phase.kind === "available" || phase.kind === "readyToInstall";
}

/** 将 Markdown 更新日志解析为简洁的展示行（最多 `maxLines` 行）。 */
export function parseReleaseNotesLines(raw: string, maxLines = 6): string[] {
  const out: string[] = [];
  for (const line of raw.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("<!--") || trimmed.startsWith("---")) continue;
    const cleaned = trimmed.replace(/^#+\s*/, "").replace(/^(-|\*|•)\s+/, "").trim();
    if (!cleaned) continue;
    out.push(cleaned);
    if (out.length >= maxLines) break;
  }
  return out;
}

/** 为当前操作系统挑选最匹配的 GitHub Release 产物。 */
export function pickPlatformAsset(
  assets: readonly ReleaseAssetDto[],
  osName: string = platform.os,
): ReleaseAssetDto | null {
  const preferredExts =
    osName === "windows"
      ? [".exe", ".msi", ".zip"]
      : osName === "android"
        ? [".apk"]
        : osName === "macos"
          ? [".dmg", ".pkg", ".zip"]
          : [".appimage", ".deb", ".tar.gz", ".zip"];
  for (const ext of preferredExts) {
    const matched = assets.find((a) => a.name.toLowerCase().endsWith(ext));
    if (matched) return matched;
  }
  return assets[0] ?? null;
}

/** 用于在热更包与原生壳更新间统一匹配 `skipped_update_version` 的规范标识。 */
export function updateSkipKey(version: string, build: number | null, kind: UpdateKind): string {
  const norm = NativeRuntime.normalizeVersion(version);
  return kind === "package" && build !== null ? `${norm}+b${build}` : norm;
}

export function shouldSuppressSkippedVersion(
  quiet: boolean,
  skippedVersion: string | null,
  candidateKey: string,
): boolean {
  return quiet && skippedVersion !== null && skippedVersion === candidateKey;
}

/**
 * 判断 `checkForUpdate` 返回的原生壳更新是否需要提示用户安装：
 * 当 `upd.shell === true` 时，说明当前运行的代码包（通过 `.nshpkg` 热更）已是该版本或更新版本，
 * 仅底层原生壳版本号落后且当前壳能正常运行新代码，不应在热更后再次催促用户重装完整包。
 */
export function shouldPromptShellUpdate(upd: Pick<AppUpdate, "shell"> | null): boolean {
  return upd !== null && !upd.shell;
}

/** 格式化更新卡片中的版本变更区间，避免同版本热更或原生壳更新显示成 `vX → vX`。 */
export function formatUpdateVersionRange(
  currentVersion: string,
  currentBuild: number | null,
  info: Pick<UpdateAvailableInfo, "kind" | "version" | "build" | "shellOnly">,
  currentShellVersion: string | null = null,
): string {
  const normCurrent = NativeRuntime.normalizeVersion(currentVersion);
  const normTarget = NativeRuntime.normalizeVersion(info.version);
  if (info.kind === "package" && info.build !== null) {
    if (normCurrent === normTarget) {
      return currentBuild !== null
        ? `v${normTarget} (build ${currentBuild} → ${info.build})`
        : `v${normTarget} · build ${info.build}`;
    }
    return `v${normCurrent} → v${normTarget} (build ${info.build})`;
  }
  const fromVer =
    info.shellOnly && currentShellVersion
      ? NativeRuntime.normalizeVersion(currentShellVersion)
      : normCurrent;
  return `v${fromVer} → v${normTarget}`;
}

function formatNowHm(): string {
  const d = new Date();
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/**
 * 串行双轨更新控制器：
 * 1. `await checkForPackage({ locale })`（OTA `.nshpkg` 热更包）
 * 2. `await checkForUpdate({ locale })`（完整原生壳 / APK）
 * 仅 `NativeRuntime.fetchLatestGithubRelease` 并行执行以获取元信息与兜底。
 */
export class UpdaterController {
  private updaterGeneration = 0;
  private downloadAbort: AbortController | null = null;

  constructor(private readonly store: AppStore) {}

  currentVersion(): string {
    return appInfo().version ?? "1.2.0";
  }

  currentBuild(): number | null {
    return appInfo().build;
  }

  currentShellVersion(): string | null {
    try {
      const v = shellInfo().version;
      return v ? NativeRuntime.normalizeVersion(v) : null;
    } catch {
      return null;
    }
  }

  isDevelopment(): boolean {
    return appInfo().development;
  }

  checkForUpdates(quiet: boolean): void {
    const curPhase = untracked(() => this.store.updaterPhase());
    if (isUpdaterBusy(curPhase) || (quiet && curPhase.kind === "readyToInstall")) {
      return;
    }

    if (!quiet) {
      this.store.skippedUpdateVersion = null;
      this.store.persist();
      this.store.updaterPhase.set({ kind: "checking" });
      this.store.statusMessage.set("正在检查轻量热更与完整版本更新...");
    }

    const gen = ++this.updaterGeneration;
    const devMode = this.isDevelopment();
    const lang = untracked(() => locale());

    void (async () => {
      // GitHub release 元信息可并发拉取（独立 reqwest 网络栈）。
      const ghPromise = NativeRuntime.fetchLatestGithubRelease(GITHUB_REPO).catch(() => null);

      let pkgUpdate: PackageUpdate | null = null;
      let shellUpdate: AppUpdate | null = null;
      let nshError: string | null = null;

      if (!devMode) {
        // 第 1 步（严格串行）：先执行 checkForPackage。
        try {
          pkgUpdate = await checkForPackage({ locale: lang });
        } catch (err) {
          nshError = errorMessage(err);
        }

        if (this.updaterGeneration !== gen) {
          return;
        }

        // 第 2 步（严格串行）：待 checkForPackage 结束后再执行 checkForUpdate。
        if (!pkgUpdate) {
          try {
            shellUpdate = await checkForUpdate({ locale: lang });
            if (shellUpdate) {
              nshError = null;
            }
          } catch (err) {
            if (!nshError) {
              nshError = errorMessage(err);
            }
          }
        }
      }

      const ghRelease = await ghPromise;
      if (this.updaterGeneration !== gen) {
        return;
      }

      this.store.updaterLastChecked.set(formatNowHm());
      const skipped = this.store.skippedUpdateVersion;

      // 优先级 1：已签名的 OTA `.nshpkg` 热更包
      if (pkgUpdate) {
        const key = updateSkipKey(pkgUpdate.version, pkgUpdate.build, "package");
        if (shouldSuppressSkippedVersion(quiet, skipped, key)) {
          return;
        }
        const info = this.buildPackageInfo(pkgUpdate, ghRelease);
        this.store.updaterPhase.set({ kind: "available", info });
        this.store.statusMessage.set(
          `发现轻量热更新包 v${info.version} (build ${info.build ?? "?"})`,
        );
        return;
      }

      // 优先级 2：通过 NSH 更新器获取完整原生壳 / APK 更新
      // 仅在代码本身也需要通过原生壳升级（shell === false）时提示安装；
      // 若 shell === true，说明已通过热更运行最新代码且旧壳兼容，直接视为已是最新，避免热更后再次催促重装完整包。
      if (shouldPromptShellUpdate(shellUpdate)) {
        const upd = shellUpdate!;
        const key = updateSkipKey(upd.version, null, "shell");
        if (shouldSuppressSkippedVersion(quiet, skipped, key)) {
          return;
        }
        const info = this.buildShellInfo(upd, ghRelease);
        this.store.updaterPhase.set({ kind: "available", info });
        this.store.statusMessage.set(`发现完整新版本 v${info.version}`);
        return;
      }

      // 优先级 3：GitHub Releases 兜底（同样适用于开发版或 manifest 延迟场景）
      if (ghRelease && NativeRuntime.isNewerVersion(ghRelease.version, this.currentVersion())) {
        const key = updateSkipKey(ghRelease.version, null, "github");
        if (shouldSuppressSkippedVersion(quiet, skipped, key)) {
          return;
        }
        const info = this.buildGithubFallbackInfo(ghRelease);
        this.store.updaterPhase.set({ kind: "available", info });
        this.store.statusMessage.set(`发现 GitHub 新版本 v${info.version}`);
        return;
      }

      if (quiet) {
        return;
      }

      if (nshError && !ghRelease) {
        this.store.updaterPhase.set({ kind: "error", message: `检查更新失败：${nshError}` });
        this.store.statusMessage.set(`检查更新失败：${nshError}`);
      } else {
        this.store.updaterPhase.set({ kind: "upToDate" });
        this.store.statusMessage.set(`当前已是最新版本 v${this.currentVersion()}`);
      }
    })();
  }

  downloadAvailableUpdate(): void {
    const phase = untracked(() => this.store.updaterPhase());
    if (phase.kind !== "available") return;
    const info = phase.info;
    if (!info.canInstallInApp) {
      this.openDownloadPage();
      return;
    }

    const gen = ++this.updaterGeneration;
    this.downloadAbort?.abort();
    const abortCtrl = new AbortController();
    this.downloadAbort = abortCtrl;
    const assetName =
      info.assetName ?? (info.kind === "package" ? `v${info.version}-ota.nshpkg` : `v${info.version}`);

    this.store.updaterPhase.set({
      kind: "downloading",
      progress: {
        info,
        kind: info.kind,
        version: info.version,
        build: info.build,
        assetName,
        received: 0,
        total: info.assetSize,
        speedBytesPerSec: null,
      },
    });
    this.store.statusMessage.set(
      info.kind === "package"
        ? `正在下载轻量热更新包 v${info.version}...`
        : `正在下载完整安装包 v${info.version}...`,
    );

    const startedAt = Date.now();
    let lastEmitAt = 0;

    const onProgress = (prog: { received: number; total?: number | null }) => {
      if (this.updaterGeneration !== gen) return;
      const now = Date.now();
      const total = prog.total ?? info.assetSize ?? null;
      if (now - lastEmitAt < PROGRESS_EMIT_INTERVAL_MS && (total === null || prog.received < total)) {
        return;
      }
      lastEmitAt = now;
      const elapsedSec = Math.max(0.1, (now - startedAt) / 1000);
      this.store.updaterPhase.set({
        kind: "downloading",
        progress: {
          info,
          kind: info.kind,
          version: info.version,
          build: info.build,
          assetName,
          received: prog.received,
          total,
          speedBytesPerSec: Math.floor(prog.received / elapsedSec),
        },
      });
    };

    void (async () => {
      try {
        if (info.kind === "package") {
          await downloadPackage(onProgress);
        } else {
          await downloadUpdate(onProgress, { signal: abortCtrl.signal });
        }
        if (this.updaterGeneration !== gen) return;
        const needsManualRestartOnMobile = info.kind === "package" && !platform.desktop;
        this.store.updaterPhase.set({
          kind: "readyToInstall",
          info: { kind: info.kind, version: info.version, build: info.build, needsManualRestartOnMobile },
        });
        this.store.statusMessage.set(
          needsManualRestartOnMobile
            ? "热更新包已验证就绪，下次启动应用自动生效"
            : `更新包 v${info.version} 已验证就绪，点击即可安装`,
        );
      } catch (err) {
        if (this.updaterGeneration !== gen) return;
        const msg = errorMessage(err);
        this.store.updaterPhase.set({ kind: "error", message: `下载更新失败：${msg}` });
        this.store.statusMessage.set(`下载更新失败：${msg}`);
      }
    })();
  }

  cancelDownload(): void {
    const phase = untracked(() => this.store.updaterPhase());
    this.updaterGeneration += 1;
    this.downloadAbort?.abort();
    this.downloadAbort = null;
    if (phase.kind === "downloading") {
      this.store.updaterPhase.set({ kind: "available", info: phase.progress.info });
    } else {
      this.store.updaterPhase.set({ kind: "idle" });
    }
    this.store.statusMessage.set("已取消更新下载");
  }

  installReadyUpdate(deferUntilQuit = false): void {
    const phase = untracked(() => this.store.updaterPhase());
    if (phase.kind !== "readyToInstall") return;
    const info = phase.info;
    if (info.needsManualRestartOnMobile) {
      this.store.statusMessage.set("热更新包已验证就绪，下次启动应用自动生效");
      return;
    }

    const gen = ++this.updaterGeneration;
    this.store.updaterPhase.set({ kind: "installing", info });

    void (async () => {
      try {
        if (info.kind === "package") {
          await restartToPackage();
        } else if (deferUntilQuit && platform.desktop) {
          await installOnQuit();
          if (this.updaterGeneration === gen) {
            this.store.updaterPhase.set({ kind: "readyToInstall", info });
            this.store.statusMessage.set("已安排在退出应用时自动完成安装");
          }
        } else {
          await installAndRestart();
        }
      } catch (err) {
        if (this.updaterGeneration !== gen) return;
        const code =
          typeof err === "object" && err !== null && "code" in err
            ? String((err as { code?: unknown }).code)
            : "";
        if (code === "ERR_NSH_UPDATE_PERMISSION_REQUIRED") {
          this.store.updaterPhase.set({ kind: "readyToInstall", info });
          this.store.statusMessage.set("请在系统设置中允许安装未知来源应用后，再次点击立即安装");
          return;
        }
        const msg = errorMessage(err);
        this.store.updaterPhase.set({ kind: "error", message: `安装更新失败：${msg}` });
        this.store.statusMessage.set(`安装更新失败：${msg}`);
      }
    })();
  }

  skipAvailableVersion(): void {
    const phase = untracked(() => this.store.updaterPhase());
    if (phase.kind !== "available") {
      return;
    }
    const key = updateSkipKey(phase.info.version, phase.info.build, phase.info.kind);
    this.store.skippedUpdateVersion = key;
    this.store.updaterPhase.set({ kind: "idle" });
    this.store.statusMessage.set(`已忽略版本 ${key} 的启动提醒`);
    this.store.persist();
  }

  openDownloadPage(): void {
    const phase = untracked(() => this.store.updaterPhase());
    const url = phase.kind === "available" ? phase.info.downloadUrl : RELEASES_URL;
    void openUrl(url).catch(() => {});
    this.store.statusMessage.set("已在浏览器中打开更新下载页");
  }

  formatDownloadSummary(progress: UpdateDownloadProgress): string {
    const recv = formatBytes(progress.received);
    const total = progress.total ? formatBytes(progress.total) : "未知大小";
    const speed = progress.speedBytesPerSec ? ` · ${formatBytes(progress.speedBytesPerSec)}/s` : "";
    return `${recv} / ${total}${speed}`;
  }

  private buildPackageInfo(pkg: PackageUpdate, gh: ReleaseInfoDto | null): UpdateAvailableInfo {
    const norm = NativeRuntime.normalizeVersion(pkg.version);
    const rawNotes = pkg.notes?.trim() || gh?.body?.trim() || "";
    return {
      kind: "package",
      version: norm,
      build: pkg.build,
      publishedDate: gh?.publishedDate ?? null,
      assetName: `v${norm}-b${pkg.build}.nshpkg`,
      assetSize: pkg.size ?? null,
      notesLines: rawNotes ? parseReleaseNotesLines(rawNotes, 6) : [],
      downloadUrl: gh?.htmlUrl || RELEASES_URL,
      canInstallInApp: true,
      shellOnly: false,
    };
  }

  private buildShellInfo(upd: AppUpdate, gh: ReleaseInfoDto | null): UpdateAvailableInfo {
    const matchedAsset = gh ? pickPlatformAsset(gh.assets) : null;
    const rawNotes = upd.notes?.trim() || gh?.body?.trim() || "";
    return {
      kind: "shell",
      version: NativeRuntime.normalizeVersion(upd.version),
      build: null,
      publishedDate: gh?.publishedDate ?? null,
      assetName: matchedAsset?.name ?? null,
      assetSize: matchedAsset && matchedAsset.size > 0 ? matchedAsset.size : null,
      notesLines: rawNotes ? parseReleaseNotesLines(rawNotes, 6) : [],
      downloadUrl: upd.url || matchedAsset?.downloadUrl || gh?.htmlUrl || RELEASES_URL,
      canInstallInApp: upd.canInstall,
      shellOnly: upd.shell,
    };
  }

  private buildGithubFallbackInfo(gh: ReleaseInfoDto): UpdateAvailableInfo {
    const matchedAsset = pickPlatformAsset(gh.assets);
    return {
      kind: "github",
      version: gh.version,
      build: null,
      publishedDate: gh.publishedDate ?? null,
      assetName: matchedAsset?.name ?? null,
      assetSize: matchedAsset && matchedAsset.size > 0 ? matchedAsset.size : null,
      notesLines: gh.body ? parseReleaseNotesLines(gh.body, 6) : [],
      downloadUrl: matchedAsset?.downloadUrl || gh.htmlUrl || RELEASES_URL,
      canInstallInApp: false,
      shellOnly: false,
    };
  }
}
