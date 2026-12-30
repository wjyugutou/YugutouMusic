import { platform } from "nsh";
import type { AppUpdate } from "nsh/updater";
import { NativeRuntime, type ReleaseAssetDto } from "yugutou-music-native";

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
