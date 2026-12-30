import { platform, Text, View } from "nsh";
import { Progress } from "nsh/base";
import type { AppStore } from "../store";
import { downloadProgressPercent } from "../store/updater";
import { formatBytes } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import { CHAMFER_LG, CHAMFER_MD, palette, RADIUS_DEFAULT, RADIUS_SM } from "../theme/tokens";
import { ChamferButton, ChamferCard, TacticalBadge } from "./primitives";

export interface UpdaterCardProps {
  store: AppStore;
  /** Mobile vertical-stacked layout aligned with Stitch Android settings design. */
  compact?: boolean;
}

/** Inline Cyber-HUD dual-track updater card (OTA `.nshpkg` + native shell + GitHub fallback). */
export function UpdaterCard(props: UpdaterCardProps) {
  const p = () => palette();
  const phase = () => props.store.updaterPhase();
  const version = props.store.updater.currentVersion();
  const build = props.store.updater.currentBuild();
  const isCompact = () => Boolean(props.compact);
  const innerCardBg = () => (p().scheme === "light" ? p().surface : p().surfaceCard);

  const phaseBadge = () => {
    const st = phase();
    switch (st.kind) {
      case "checking":
        return "CHECKING...";
      case "available":
        return isCompact() ? "UPDATE READY" : "NEW RELEASE";
      case "downloading":
        return "DOWNLOADING";
      case "readyToInstall":
      case "installing":
        return isCompact() ? `READY // v${st.info.version}` : "READY";
      case "upToDate":
        return `UP TO DATE // v${version}`;
      case "error":
        return "ERROR";
      default:
        return `IDLE // v${version}`;
    }
  };

  const checkDisabled = () =>
    phase().kind === "checking" ||
    phase().kind === "downloading" ||
    phase().kind === "installing";

  return (
    <ChamferCard
      chamfer={isCompact() ? CHAMFER_MD : CHAMFER_LG}
      padding={16}
      gap={isCompact() ? 10 : 12}
      borderColor={isCompact() || phase().kind === "available" ? p().primary : p().outline}
    >
      {isCompact() ? (
        <>
          {/* Mobile Header row: Icon + Title + Status Badge */}
          <View
            style={{
              flexDirection: "row",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 8,
            }}
          >
            <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 1, minWidth: 0 }}>
              <VectorIcon name="SystemUpdateAlt" size={20} color={() => p().primary} />
              <Text style={{ fontSize: 15.5, fontWeight: "600", color: p().onSurface, numberOfLines: 1 }}>
                应用更新
              </Text>
            </View>
            <TacticalBadge
              label={phaseBadge()}
              tone={
                phase().kind === "error"
                  ? "error"
                  : phase().kind === "available"
                    ? "secondary"
                    : "primary"
              }
            />
          </View>

          {/* Mobile Version Info Sub-Card */}
          <View
            style={{
              paddingHorizontal: 10,
              paddingVertical: 8,
              borderRadius: RADIUS_SM,
              backgroundColor: innerCardBg(),
              borderWidth: 1,
              borderColor: p().outline,
              gap: 4,
            }}
          >
            <View
              style={{
                flexDirection: "row",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 8,
              }}
            >
              <Text style={{ fontSize: 12, fontWeight: "700", color: p().onSurface, numberOfLines: 1 }}>
                {`当前版本 v${version}${build !== null ? ` (build ${build})` : ""}`}
              </Text>
              {props.store.updaterLastChecked() ? (
                <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant, flexShrink: 0 }}>
                  {`上次检查 ${props.store.updaterLastChecked()}`}
                </Text>
              ) : null}
            </View>
            <Text style={{ fontSize: 12, color: p().onSurfaceVariant }}>
              支持 .nshpkg 签名增量热更新与完整安装包双轨升级
            </Text>
          </View>

          {/* Mobile Action Row: Check Update (flex: 1) + Releases */}
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <ChamferButton
              flex={1}
              label={phase().kind === "checking" ? "正在检查..." : "检查更新"}
              icon="Refresh"
              size="sm"
              variant="primary"
              disabled={checkDisabled()}
              onPress={() => props.store.updater.checkForUpdates(false)}
            />
            <ChamferButton
              label="发布页"
              icon="OpenInNew"
              iconColor={() => p().primary}
              size="sm"
              variant="secondary"
              onPress={() => props.store.openReleasesPage()}
            />
          </View>
        </>
      ) : (
        /* Desktop / Car Header row */
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 10,
          }}
        >
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 1 }}>
            <VectorIcon name="SystemUpdateAlt" size={18} color={() => p().primary} />
            <View style={{ gap: 2 }}>
              <Text style={{ fontSize: 14.5, fontWeight: "700", color: p().onSurface }}>
                应用更新（nsh/updater）
              </Text>
              <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant }}>
                {`当前版本 v${version}${build !== null ? ` (build ${build})` : ""}${
                  props.store.updaterLastChecked()
                    ? ` · 上次检查 ${props.store.updaterLastChecked()}`
                    : ""
                }`}
              </Text>
            </View>
          </View>

          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <TacticalBadge
              label={phaseBadge()}
              tone={
                phase().kind === "error"
                  ? "error"
                  : phase().kind === "available"
                    ? "secondary"
                    : "primary"
              }
            />
            <ChamferButton
              label="检查更新"
              icon="Refresh"
              size="sm"
              variant="primary"
              disabled={checkDisabled()}
              onPress={() => props.store.updater.checkForUpdates(false)}
            />
            <ChamferButton
              label="发布页"
              icon="OpenInNew"
              size="sm"
              variant="secondary"
              onPress={() => props.store.openReleasesPage()}
            />
          </View>
        </View>
      )}

      {/* Dynamic phase content */}
      {(() => {
        const st = phase();
        if (st.kind === "idle") {
          if (isCompact()) return null;
          return (
            <Text style={{ fontSize: 12.5, color: p().onSurfaceVariant }}>
              支持 .nshpkg 签名增量热更新与完整安装包双轨升级。
            </Text>
          );
        }

        if (st.kind === "checking") {
          return (
            <View
              style={
                isCompact()
                  ? {
                      padding: 10,
                      borderRadius: RADIUS_SM,
                      backgroundColor: innerCardBg(),
                      borderWidth: 1,
                      borderColor: p().outline,
                      gap: 8,
                    }
                  : { gap: 8 }
              }
            >
              <Text style={{ fontSize: 12.5, color: p().primary }}>
                正在串行检查轻量热更包与原生安装包...
              </Text>
              <Progress
                indeterminate
                trackStyle={{
                  height: 4,
                  borderRadius: 2,
                  backgroundColor: p().outline,
                }}
                indicatorStyle={{
                  height: 4,
                  borderRadius: 2,
                  backgroundColor: p().primary,
                }}
              />
            </View>
          );
        }

        if (st.kind === "upToDate") {
          return (
            <View
              style={
                isCompact()
                  ? {
                      flexDirection: "row",
                      alignItems: "center",
                      gap: 8,
                      padding: 10,
                      borderRadius: RADIUS_SM,
                      backgroundColor: innerCardBg(),
                      borderWidth: 1,
                      borderColor: p().outline,
                    }
                  : { flexDirection: "row", alignItems: "center", gap: 8 }
              }
            >
              <VectorIcon name="CheckCircle" size={16} color={() => p().primary} />
              <Text style={{ fontSize: 12.5, color: p().onSurface }}>
                {`当前已是最新版本 v${version}`}
              </Text>
            </View>
          );
        }

        if (st.kind === "error") {
          return (
            <View
              style={
                isCompact()
                  ? {
                      flexDirection: "row",
                      alignItems: "center",
                      gap: 8,
                      padding: 10,
                      borderRadius: RADIUS_SM,
                      backgroundColor: innerCardBg(),
                      borderWidth: 1,
                      borderColor: p().error,
                    }
                  : { flexDirection: "row", alignItems: "center", gap: 8 }
              }
            >
              <VectorIcon name="ErrorOutline" size={16} color={() => p().error} />
              <Text style={{ flex: 1, fontSize: 12.5, color: p().error }}>{st.message}</Text>
            </View>
          );
        }

        if (st.kind === "available" || st.kind === "downloading") {
          const info = st.kind === "available" ? st.info : st.progress.info;
          const isDownloading = st.kind === "downloading";
          const pct = isDownloading ? downloadProgressPercent(st.progress) : 0;
          const hasKnownTotal = isDownloading && Boolean(st.progress.total && st.progress.total > 0);
          const badgeLabel =
            info.kind === "package"
              ? "轻量热更 OTA"
              : info.shellOnly
                ? "原生壳可选更新"
                : "NEW RELEASE";
          return (
            <View
              style={{
                padding: isCompact() ? 10 : 12,
                borderRadius: isCompact() ? RADIUS_SM : RADIUS_DEFAULT,
                backgroundColor: innerCardBg(),
                borderWidth: 1,
                borderColor: info.shellOnly ? p().outlineBright : p().primary,
                gap: 10,
              }}
            >
              <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8, flexWrap: "wrap" }}>
                <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                  <TacticalBadge
                    label={badgeLabel}
                    tone={info.kind === "package" ? "primary" : "secondary"}
                  />
                  <Text style={{ fontSize: 13.5, fontWeight: "700", color: p().primary }}>
                    {`v${version} → v${info.version}${info.build !== null ? ` · build ${info.build}` : ""}`}
                  </Text>
                </View>
                {info.assetSize ? (
                  <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant }}>
                    {formatBytes(info.assetSize)}
                  </Text>
                ) : null}
              </View>

              {info.notesLines.length > 0 ? (
                <View style={{ gap: 4 }}>
                  <Text style={{ fontSize: 10.5, fontWeight: "700", color: p().onSurfaceVariant }}>
                    更新日志 (RELEASE NOTES)
                  </Text>
                  {info.notesLines.map((line) => (
                    <Text
                      style={{ fontSize: 12, color: p().onSurfaceHud }}
                    >
                      {`• ${line}`}
                    </Text>
                  ))}
                </View>
              ) : null}

              <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                <ChamferButton
                  flex={isCompact() ? 1 : undefined}
                  label={isDownloading ? "正在下载新版本..." : "下载新版本"}
                  icon={isDownloading || info.canInstallInApp ? "Download" : "OpenInNew"}
                  size="sm"
                  variant="primary"
                  disabled={isDownloading}
                  onPress={() => props.store.updater.downloadAvailableUpdate()}
                />
                {isDownloading ? (
                  <ChamferButton
                    label="取消"
                    size="sm"
                    variant="ghost"
                    onPress={() => props.store.updater.cancelDownload()}
                  />
                ) : (
                  <ChamferButton
                    label="忽略此版本"
                    size="sm"
                    variant="ghost"
                    onPress={() => props.store.updater.skipAvailableVersion()}
                  />
                )}
              </View>

              {isDownloading ? (
                <View style={{ gap: 6, paddingTop: 2 }}>
                  <View style={{ flexDirection: "row", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                    <Text style={{ fontSize: 12, color: p().onSurface, flex: 1, numberOfLines: 1 }}>
                      {`正在下载 ${st.progress.assetName}`}
                    </Text>
                    <Text style={{ fontSize: 12, fontWeight: "700", color: p().primary, flexShrink: 0 }}>
                      {hasKnownTotal ? `${Math.round(pct)}%` : "连接中..."}
                    </Text>
                  </View>
                  <Progress
                    value={hasKnownTotal ? pct : undefined}
                    indeterminate={!hasKnownTotal}
                    accessibilityLabel="更新下载进度"
                    trackStyle={{
                      height: 6,
                      borderRadius: 3,
                      backgroundColor: p().outline,
                      overflow: "hidden",
                    }}
                    indicatorStyle={{
                      height: 6,
                      borderRadius: 3,
                      backgroundColor: p().primary,
                    }}
                  />
                  <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant }}>
                    {props.store.updater.formatDownloadSummary(st.progress)}
                  </Text>
                </View>
              ) : null}
            </View>
          );
        }

        if (st.kind === "readyToInstall" || st.kind === "installing") {
          const info = st.info;
          return (
            <View
              style={
                isCompact()
                  ? {
                      padding: 10,
                      borderRadius: RADIUS_SM,
                      backgroundColor: innerCardBg(),
                      borderWidth: 1,
                      borderColor: p().primary,
                      gap: 10,
                    }
                  : { gap: 10 }
              }
            >
              <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
                <VectorIcon name="Verified" size={18} color={() => p().primary} />
                <Text style={{ flex: 1, fontSize: 12.5, color: p().primary }}>
                  {info.needsManualRestartOnMobile
                    ? "热更新包已验证就绪，下次启动应用自动生效"
                    : st.kind === "installing"
                      ? `正在应用更新 v${info.version}...`
                      : `更新包 v${info.version} 已验证就绪`}
                </Text>
              </View>
              {!info.needsManualRestartOnMobile ? (
                <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
                  <ChamferButton
                    flex={isCompact() ? 1 : undefined}
                    label={
                      info.kind === "package"
                        ? "立即重启生效"
                        : platform.desktop
                          ? "立即安装并重启"
                          : "立即安装"
                    }
                    icon="RestartAlt"
                    size="sm"
                    variant="primary"
                    disabled={st.kind === "installing"}
                    onPress={() => props.store.updater.installReadyUpdate(false)}
                  />
                  {info.kind === "shell" && platform.desktop ? (
                    <ChamferButton
                      label="退出时安装"
                      size="sm"
                      variant="secondary"
                      disabled={st.kind === "installing"}
                      onPress={() => props.store.updater.installReadyUpdate(true)}
                    />
                  ) : null}
                </View>
              ) : null}
            </View>
          );
        }

        return null;
      })()}
    </ChamferCard>
  );
}
