import { colorScheme, Scroll, Text, View } from "nsh";
import { Toggle } from "nsh/base";
import { ChamferButton, ChamferCard, QrCodeCanvas, TacticalBadge } from "../components/primitives";
import { UpdaterCard } from "../components/updaterCard";
import type { AppStore } from "../store";
import { qrPhaseMatrix, qrPhaseMessage, qrPhaseSession } from "../store/auth";
import { formatBytes } from "../theme/format";
import type { IconName } from "../theme/icons";
import { layoutModeLabel, surfaceSafeArea, type EffectiveLayout, type LayoutMode } from "../theme/layout";
import { CHAMFER_MD, palette, RADIUS_SM, themeModeLabel, type ThemeMode } from "../theme/tokens";
import {
  MobileOptionChip,
  MobileSectionHeader,
  MobileSettingsHeader,
} from "./mobileSettingsHeader";

export interface MobileSettingsPanelProps {
  store: AppStore;
  layout: () => EffectiveLayout;
}

const THEME_MODES: readonly ThemeMode[] = ["System", "Dark", "Light"];

const MODE_ROWS: readonly (readonly { mode: LayoutMode; icon: IconName }[])[] = [
  [
    { mode: "Auto", icon: "Sparkles" },
    { mode: "Desktop", icon: "DesktopWindows" },
  ],
  [
    { mode: "Mobile", icon: "PhoneAndroid" },
    { mode: "Car", icon: "DirectionsCar" },
  ],
];

function mobileSchemeBadge(scheme: "light" | "dark"): string {
  return scheme === "light" ? "DAYLIGHT 浅色" : "TACTICAL 深色";
}

function mobileLayoutTag(mode: LayoutMode, effective: EffectiveLayout): string {
  if (mode === "Auto") {
    return effective === "Car" ? "CAR HUD" : effective.toUpperCase();
  }
  return mode === "Car" ? "CAR HUD" : mode.toUpperCase();
}

/**
 * Mobile-exclusive Settings & Version Management view aligned with Stitch design
 * (`Android 移动端 — 系统设置与版本管理`, dark & daylight cyber themes).
 */
export function MobileSettingsPanel(props: MobileSettingsPanelProps) {
  const p = () => palette();
  const innerCardBg = () => (p().scheme === "light" ? p().surface : p().surfaceCard);
  const insets = () => surfaceSafeArea();

  return (
    <View style={{ flex: 1, backgroundColor: p().surface }}>
      <MobileSettingsHeader store={props.store} />

      <Scroll
        style={{ flex: 1, backgroundColor: p().surface }}
        contentStyle={{
          paddingTop: 16,
          paddingLeft: 16 + insets().left,
          paddingRight: 16 + insets().right,
          paddingBottom: 32 + insets().bottom,
          gap: 14,
        }}
      >
        {/* Section 1: B站账号登录 */}
        <ChamferCard chamfer={CHAMFER_MD} padding={16} gap={10}>
          <MobileSectionHeader
            icon="QrCodeScanner"
            title="B站账号登录"
            right={
              <TacticalBadge
                label={props.store.session() ? "AUTHORIZED" : "GUEST"}
                tone={props.store.session() ? "primary" : "neutral"}
              />
            }
          />

          {props.store.session() ? (
            <>
              <View
                style={{
                  backgroundColor: innerCardBg(),
                  borderWidth: 1,
                  borderColor: p().outline,
                  borderRadius: RADIUS_SM,
                  paddingHorizontal: 10,
                  paddingVertical: 8,
                  flexDirection: "row",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 8,
                }}
              >
                <View style={{ flex: 1, minWidth: 0, gap: 2 }}>
                  <Text style={{ fontSize: 13, fontWeight: "600", color: p().onSurface, numberOfLines: 1 }}>
                    {props.store.session()!.username || "B站用户"}
                  </Text>
                  <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant, numberOfLines: 1 }}>
                    {`UID: ${props.store.session()!.mid}`}
                  </Text>
                </View>
                <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p().primary, flexShrink: 0 }} />
              </View>

              <View style={{ flexDirection: "row", gap: 8 }}>
                <ChamferButton
                  flex={1}
                  label="同步收藏夹"
                  icon="Sync"
                  size="sm"
                  variant="primary"
                  onPress={() => props.store.auth.refreshAccountAndFolders()}
                />
                <ChamferButton
                  flex={1}
                  label="退出登录"
                  icon="Logout"
                  size="sm"
                  variant="dangerOutline"
                  onPress={() => props.store.auth.logout()}
                />
              </View>
            </>
          ) : (
            <>
              <Text style={{ fontSize: 12, color: p().onSurfaceVariant }}>
                支持 B站 App 扫码登录或一键拉起本机 B站 App 授权，无需手动粘贴敏感凭据。
              </Text>
              <View style={{ flexDirection: "row", gap: 8 }}>
                <ChamferButton
                  flex={1}
                  label="生成登录二维码"
                  icon="QrCode2"
                  size="sm"
                  variant="primary"
                  onPress={() => props.store.auth.startQrLogin()}
                />
                <ChamferButton
                  flex={1}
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
                      borderRadius: RADIUS_SM,
                      backgroundColor: innerCardBg(),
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
            </>
          )}
        </ChamferCard>

        {/* Section 2: 主题外观 */}
        <ChamferCard chamfer={CHAMFER_MD} padding={16} gap={10}>
          <MobileSectionHeader
            icon="Palette"
            title="主题外观"
            right={<TacticalBadge label={mobileSchemeBadge(colorScheme())} tone="primary" />}
          />

          <View style={{ flexDirection: "row", gap: 6 }}>
            {THEME_MODES.map((mode) => (
              <MobileOptionChip
                label={themeModeLabel(mode)}
                active={() => props.store.themeMode() === mode}
                onPress={() => props.store.setThemeMode(mode)}
              />
            ))}
          </View>
        </ChamferCard>

        {/* Section 3: 三端显示模式 (2x2 Grid) */}
        <ChamferCard chamfer={CHAMFER_MD} padding={16} gap={10}>
          <MobileSectionHeader
            icon="Devices"
            title="三端显示模式"
            right={
              <TacticalBadge
                label={mobileLayoutTag(props.store.layoutMode(), props.layout())}
                tone="primary"
              />
            }
          />

          <View style={{ gap: 8 }}>
            {MODE_ROWS.map((row) => (
              <View style={{ flexDirection: "row", gap: 8 }}>
                {row.map((item) => (
                  <MobileOptionChip
                    label={layoutModeLabel(item.mode)}
                    icon={item.icon}
                    active={() => props.store.layoutMode() === item.mode}
                    onPress={() => props.store.setLayoutMode(item.mode)}
                  />
                ))}
              </View>
            ))}
          </View>
        </ChamferCard>

        {/* Section 4: 离线缓存管理 */}
        <ChamferCard chamfer={CHAMFER_MD} padding={16} gap={10}>
          <MobileSectionHeader
            icon="HardDrive"
            title="离线缓存管理"
            right={
              <Text style={{ fontSize: 12, fontWeight: "700", color: p().primary, flexShrink: 0 }}>
                {`${props.store.cacheStats().fileCount} 首 · ${formatBytes(props.store.cacheStats().totalBytes)}`}
              </Text>
            }
          />

          <View
            style={{
              backgroundColor: innerCardBg(),
              borderWidth: 1,
              borderColor: p().outline,
              borderRadius: RADIUS_SM,
              paddingHorizontal: 10,
              paddingVertical: 8,
              flexDirection: "row",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 8,
            }}
          >
            <View style={{ flex: 1, minWidth: 0, gap: 2 }}>
              <Text style={{ fontSize: 13, fontWeight: "600", color: p().onSurface, numberOfLines: 1 }}>
                歌名智能清洗 (APM 风格)
              </Text>
              <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant, numberOfLines: 1 }}>
                自动去除括号后缀与冗余标签
              </Text>
            </View>
            <Toggle
              pressed={props.store.cleanTitles()}
              onChange={() => props.store.toggleCleanTitles()}
              style={{
                paddingHorizontal: 10,
                paddingVertical: 5,
                borderRadius: RADIUS_SM,
                backgroundColor: props.store.cleanTitles() ? p().surfaceSelected : p().surface,
                borderWidth: 1,
                borderColor: props.store.cleanTitles() ? p().primary : p().outline,
                flexShrink: 0,
              }}
            >
              <Text
                style={{
                  fontSize: 11.5,
                  fontWeight: "700",
                  color: props.store.cleanTitles() ? p().primary : p().onSurfaceVariant,
                }}
              >
                {props.store.cleanTitles() ? "已开启" : "已关闭"}
              </Text>
            </Toggle>
          </View>

          <ChamferButton
            fullWidth
            label="清理本地缓存 (含歌词)"
            icon="DeleteSweep"
            iconColor={() => p().error}
            size="sm"
            variant="secondary"
            onPress={() => props.store.playback.clearCache()}
          />
        </ChamferCard>

        {/* Section 5: 应用更新 (Compact Mobile UpdaterCard) */}
        <UpdaterCard store={props.store} compact />
      </Scroll>
    </View>
  );
}
