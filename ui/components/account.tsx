import { colorScheme, Scroll, Text, View } from "nsh";
import { Toggle } from "nsh/base";
import type { AppStore } from "../store";
import { qrPhaseMatrix, qrPhaseMessage, qrPhaseSession } from "../store/auth";
import { formatBytes } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import {
  getLayoutMetrics,
  layoutModeLabel,
  surfaceSafeArea,
  type EffectiveLayout,
  type LayoutMode,
} from "../theme/layout";
import {
  activeSchemeLabel,
  CHAMFER_LG,
  palette,
  RADIUS_DEFAULT,
  themeModeLabel,
  type ThemeMode,
} from "../theme/tokens";
import { ChamferButton, ChamferCard, QrCodeCanvas, TacticalBadge } from "./primitives";
import { UpdaterCard } from "./updaterCard";

export interface AccountPanelProps {
  store: AppStore;
  layout: () => EffectiveLayout;
}

const THEME_MODES: readonly ThemeMode[] = ["System", "Dark", "Light"];
const LAYOUT_MODES: readonly LayoutMode[] = ["Auto", "Desktop", "Mobile", "Car"];

/**
 * Full-page Settings & Account Management view:
 * - Bilibili QR / App deep-link login (zero Cookie login)
 * - Dual-theme 3-way appearance switcher (System / Dark / Light)
 * - 3-device display mode switcher
 * - Offline cache stats & title cleaning
 * - Inline Cyber-HUD UpdaterCard
 */
export function AccountPanel(props: AccountPanelProps) {
  const p = () => palette();
  const metrics = () => getLayoutMetrics(props.layout());
  const insets = () => surfaceSafeArea();

  return (
    <Scroll
      style={{ flex: 1, backgroundColor: p().surface }}
      contentStyle={{
        paddingTop: metrics().settingsPadding,
        paddingLeft: metrics().settingsPadding + insets().left,
        paddingRight: metrics().settingsPadding + insets().right,
        paddingBottom: 36 + insets().bottom,
        gap: 16,
      }}
    >
      {/* Page Title */}
      <View
        style={{
          flexDirection: "row",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
        }}
      >
        <View style={{ gap: 2 }}>
          <Text style={{ fontSize: 10.5, fontWeight: "700", color: p().primary }}>
            SYSTEM CONFIGURATION & UPDATER
          </Text>
          <Text style={{ fontSize: 20, fontWeight: "700", color: p().onSurface }}>
            系统设置与版本管理
          </Text>
        </View>
        <ChamferButton
          label="返回播放器"
          icon="ArrowBack"
          size="sm"
          variant="secondary"
          onPress={() => props.store.ui.closeAccountPanel()}
        />
      </View>

      {/* 1. Bilibili Account Login */}
      <ChamferCard chamfer={CHAMFER_LG} padding={16} gap={12}>
        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <VectorIcon name="QrCodeScanner" size={18} color={() => p().primary} />
            <Text style={{ fontSize: 14.5, fontWeight: "700", color: p().onSurface }}>
              B站账号登录
            </Text>
          </View>
          {props.store.session() ? (
            <TacticalBadge label={`AUTHORIZED · UID ${props.store.session()!.mid}`} tone="primary" />
          ) : (
            <TacticalBadge label="GUEST" tone="neutral" />
          )}
        </View>

        {props.store.session() ? (
          <View style={{ gap: 10 }} selectable>
            <Text style={{ fontSize: 13.5, color: p().onSurface }}>
              {`当前已登录：${props.store.session()!.username || "B站用户"}`}
            </Text>
            <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap" }}>
              <ChamferButton
                label="同步我创建的收藏夹"
                icon="Sync"
                size="sm"
                variant="primary"
                onPress={() => props.store.auth.refreshAccountAndFolders()}
              />
              <ChamferButton
                label="退出登录"
                icon="Logout"
                size="sm"
                variant="danger"
                onPress={() => props.store.auth.logout()}
              />
            </View>
          </View>
        ) : (
          <View style={{ gap: 10 }}>
            <Text style={{ fontSize: 12.5, color: p().onSurfaceVariant }}>
              支持 B站 App 扫码登录或一键拉起本机 B站 App 授权，无需手动粘贴敏感凭据。
            </Text>
            <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap" }}>
              <ChamferButton
                label="生成登录二维码"
                icon="QrCode2"
                size="sm"
                variant="primary"
                onPress={() => props.store.auth.startQrLogin()}
              />
              <ChamferButton
                label="拉起 B站 App 登录"
                icon="OpenInNew"
                size="sm"
                variant="secondary"
                onPress={() => props.store.auth.startAppLogin()}
              />
            </View>

            {(() => {
              const qr = props.store.qrPhase();
              if (qr.kind === "idle") return null;
              const matrix = qrPhaseMatrix(qr);
              const session = qrPhaseSession(qr);
              return (
                <View
                  style={{
                    padding: 12,
                    borderRadius: RADIUS_DEFAULT,
                    backgroundColor: p().surfaceCard,
                    borderWidth: 1,
                    borderColor: p().outlineBright,
                    gap: 10,
                    alignItems: "center",
                  }}
                >
                  {matrix ? <QrCodeCanvas matrix={matrix} size={168} /> : null}
                  <Text style={{ fontSize: 12.5, color: p().onSurface, textAlign: "center" }}>
                    {qrPhaseMessage(qr)}
                  </Text>
                  <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap" }}>
                    {session ? (
                      <ChamferButton
                        label="复制登录链接"
                        icon="ContentCopy"
                        size="sm"
                        variant="secondary"
                        onPress={() => props.store.auth.copyQrLoginUrl()}
                      />
                    ) : null}
                    <ChamferButton
                      label="关闭二维码"
                      size="sm"
                      variant="ghost"
                      onPress={() => props.store.auth.dismissQrLogin()}
                    />
                  </View>
                </View>
              );
            })()}
          </View>
        )}
      </ChamferCard>

      {/* 2. Theme Appearance Switcher (Tactical Dark / Daylight Light / System) */}
      <ChamferCard chamfer={CHAMFER_LG} padding={16} gap={12}>
        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <VectorIcon name="Sparkles" size={18} color={() => p().primary} />
            <Text style={{ fontSize: 14.5, fontWeight: "700", color: p().onSurface }}>
              主题外观
            </Text>
          </View>
          <TacticalBadge label={`当前生效：${activeSchemeLabel(colorScheme())}`} tone="primary" />
        </View>

        <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap" }}>
          {THEME_MODES.map((mode) => {
            const active = () => props.store.themeMode() === mode;
            return (
              <View
                onPress={() => props.store.setThemeMode(mode)}
                style={{
                  flex: 1,
                  minWidth: 88,
                  paddingHorizontal: 12,
                  paddingVertical: 10,
                  borderRadius: RADIUS_DEFAULT,
                  alignItems: "center",
                  justifyContent: "center",
                  backgroundColor: active() ? p().surfaceSelected : p().surfaceCard,
                  borderWidth: 1,
                  borderColor: active() ? p().primary : p().outlineBright,
                }}
              >
                <Text
                  style={{
                    fontSize: 13,
                    fontWeight: active() ? "700" : "500",
                    color: active() ? p().primary : p().onSurface,
                  }}
                >
                  {themeModeLabel(mode)}
                </Text>
              </View>
            );
          })}
        </View>
      </ChamferCard>

      {/* 3. Three-device Display Mode */}
      <ChamferCard chamfer={CHAMFER_LG} padding={16} gap={12}>
        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }} >
            <VectorIcon name="Devices" size={18} color={() => p().primary} />
            <Text style={{ fontSize: 14.5, fontWeight: "700", color: p().onSurface }}>
              三端显示模式
            </Text>
          </View>
          <TacticalBadge label={props.layout().toUpperCase()} tone="primary" />
        </View>
        <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap" }}>
          {LAYOUT_MODES.map((mode) => {
            const active = () => props.store.layoutMode() === mode;
            return (
              <View
                onPress={() => props.store.setLayoutMode(mode)}
                style={{
                  paddingHorizontal: 12,
                  paddingVertical: 8,
                  borderRadius: RADIUS_DEFAULT,
                  backgroundColor: active() ? p().surfaceSelected : p().surfaceCard,
                  borderWidth: 1,
                  borderColor: active() ? p().primary : p().outlineBright,
                }}
              >
                <Text
                  style={{
                    fontSize: 12.5,
                    fontWeight: active() ? "700" : "500",
                    color: active() ? p().primary : p().onSurface,
                  }}
                >
                  {layoutModeLabel(mode)}
                </Text>
              </View>
            );
          })}
        </View>
      </ChamferCard>

      {/* 4. Offline Cache */}
      <ChamferCard chamfer={CHAMFER_LG} padding={16} gap={12}>
        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <VectorIcon name="HardDrive" size={18} color={() => p().primary} />
            <Text style={{ fontSize: 14.5, fontWeight: "700", color: p().onSurface }}>
              离线缓存管理
            </Text>
          </View>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <Text style={{ fontSize: 12, color: p().onSurfaceVariant }}>
              {`${props.store.cacheStats().fileCount} 首 · ${formatBytes(props.store.cacheStats().totalBytes)}`}
            </Text>
            <TacticalBadge label="LOCAL STORAGE" tone="neutral" />
          </View>
        </View>

        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
          <Text style={{ fontSize: 13, color: p().onSurface }}>歌名智能清洗（APM 风格）</Text>
          <Toggle
            pressed={props.store.cleanTitles()}
            onChange={() => props.store.toggleCleanTitles()}
            style={{
              paddingHorizontal: 12,
              paddingVertical: 6,
              borderRadius: RADIUS_DEFAULT,
              backgroundColor: props.store.cleanTitles() ? p().surfaceSelected : p().surfaceCard,
              borderWidth: 1,
              borderColor: props.store.cleanTitles() ? p().primary : p().outlineBright,
            }}
          >
            <Text style={{ fontSize: 12, color: props.store.cleanTitles() ? p().primary : p().onSurface }}>
              {props.store.cleanTitles() ? "已开启" : "已关闭"}
            </Text>
          </Toggle>
        </View>

        <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap" }}>
          <ChamferButton
            label="清理本地缓存"
            icon="DeleteSweep"
            size="sm"
            variant="secondary"
            onPress={() => props.store.playback.clearCache()}
          />
        </View>
      </ChamferCard>

      {/* 5. Dual-Track Updater */}
      <UpdaterCard store={props.store} />
    </Scroll>
  );
}
