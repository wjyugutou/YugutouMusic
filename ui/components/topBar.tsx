import { appInfo, platform, Text, View } from "nsh";
import { Input } from "nsh/base";
import { windowState } from "nsh/desktop";
import type { AppStore } from "../store";
import { BrandLogo, VectorIcon } from "../theme/icons";
import {
  getLayoutMetrics,
  layoutModeLabel,
  surfaceSafeArea,
  type EffectiveLayout,
} from "../theme/layout";
import { palette, RADIUS_DEFAULT, RADIUS_SM, stateTransition } from "../theme/tokens";

export interface TopBarProps {
  store: AppStore;
  layout: () => EffectiveLayout;
}

/**
 * 自适应顶部标题栏：
 * - 桌面端：无边框可拖拽标题栏（`desktop={{ windowDrag: true }}`）+ 原生 `windowControl` 按钮
 * - 开发构建（`appInfo().development`）：三端布局切换器（`视图:自动适配` 等）
 * - 设置/账号面板切换（`登录/设置` <-> `返回播放器`）
 */
export function TopBar(props: TopBarProps) {
  const p = () => palette();
  const metrics = () => getLayoutMetrics(props.layout());
  const isDev = appInfo().development;
  const isDesktopHost = platform.desktop;
  const effLayout = () => props.layout();
  const isDesktopLayout = () => effLayout() === "Desktop";
  const isMobileLayout = () => effLayout() === "Mobile";
  const showSettings = () => props.store.ui.showAccountPanel();
  const insets = () => surfaceSafeArea();

  const isMaximized = () => {
    if (!isDesktopHost) return false;
    return windowState()?.mode === "maximized";
  };

  return (
    <View
      desktop={isDesktopHost ? { windowDrag: true } : undefined}
      style={{
        height: metrics().topBarHeight + insets().top,
        paddingTop: metrics().topBarPy + insets().top,
        paddingBottom: metrics().topBarPy,
        paddingLeft: metrics().topBarPx + insets().left,
        paddingRight: metrics().topBarPx + insets().right,
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "space-between",
        gap: metrics().topBarGap,
        backgroundColor: p().surfacePanel,
        borderBottomWidth: 1,
        borderBottomColor: p().outline,
        flexShrink: 0,
      }}
    >
      {/* 左侧：品牌 Logo + FISHBONE + 标题 + HUD 版本徽章 */}
      <View
        style={{
          flexDirection: "row",
          alignItems: "center",
          gap: metrics().topBarLeftGap,
          flexShrink: 1,
          minWidth: 0,
        }}
      >
        <BrandLogo size={() => metrics().brandLogoSize} />
        {isDesktopLayout() ? (
          <Text
            style={{
              fontSize: 13.5,
              fontWeight: "800",
              color: p().primary,
              letterSpacing: 1.2,
              numberOfLines: 1,
            }}
          >
            FISHBONE
          </Text>
        ) : null}
        <Text
          style={{
            fontSize: metrics().brandTitleSize,
            fontWeight: "700",
            color: p().onSurface,
            numberOfLines: 1,
            flexShrink: 1,
          }}
        >
          {metrics().brandTitle}
        </Text>
      </View>

      {/* 中间：桌面端全局搜索栏（CTRL+K） */}
      {isDesktopLayout() && !showSettings() ? (
        <View
          desktop={isDesktopHost ? { windowDrag: false } : undefined}
          style={{
            flex: 1,
            maxWidth: 420,
            height: 32,
            flexDirection: "row",
            alignItems: "center",
            gap: 8,
            paddingHorizontal: 10,
            borderRadius: RADIUS_DEFAULT,
            backgroundColor: p().surface,
            borderWidth: 1,
            borderColor: p().outline,
          }}
        >
          <VectorIcon name="Search" size={15} color={() => p().onSurfaceVariant} />
          <Input
            value={props.store.ui.searchQuery()}
            placeholder="搜索歌名、歌手、BV号..."
            onChange={(e) => props.store.ui.setSearchQuery(e.value)}
            style={{
              flex: 1,
              color: p().onSurface,
              placeholderColor: p().onSurfaceVariant,
              fontSize: 12.5,
            }}
          />
          <View
            style={{
              paddingHorizontal: 5,
              paddingVertical: 1,
              borderRadius: RADIUS_SM,
              borderWidth: 1,
              borderColor: p().outline,
            }}
          >
            <Text style={{ fontSize: 10, color: p().onSurfaceVariant }}>CTRL+K</Text>
          </View>
        </View>
      ) : null}

      {/* 右侧：快捷操作 + 开发态布局切换 + 设置/账号按钮 + 桌面端窗口控制按钮 */}
      <View
        desktop={isDesktopHost ? { windowDrag: false } : undefined}
        style={{
          flexDirection: "row",
          alignItems: "center",
          gap: 8,
          flexShrink: 0,
        }}
      >
        {isMobileLayout() && !showSettings() ? (
          <View
            accessible
            onPress={() => props.store.ui.toggleMobileSearch()}
            accessibilityLabel="搜索曲目"
            hoverStyle={{ backgroundColor: p().surfaceHover, borderColor: p().primary }}
            activeStyle={{ scale: 0.93, opacity: 0.82 }}
            style={{
              width: 32,
              height: 32,
              alignItems: "center",
              justifyContent: "center",
              borderRadius: RADIUS_DEFAULT,
              backgroundColor: props.store.ui.showMobileSearch()
                ? p().surfaceSelected
                : p().surfaceCard,
              borderWidth: 1,
              borderColor: props.store.ui.showMobileSearch() ? p().primary : p().outlineBright,
              ...stateTransition(140),
            }}
          >
            <VectorIcon
              name="Search"
              size={17}
              color={() => (props.store.ui.showMobileSearch() ? p().primary : p().onSurface)}
            />
          </View>
        ) : null}

        {isDev ? (
          <View
            accessible
            accessibilityLabel={`视图:${layoutModeLabel(props.store.layoutMode())}`}
            onPress={() => props.store.cycleLayoutMode()}
            hoverStyle={{ backgroundColor: p().surfaceHover, borderColor: p().primary }}
            activeStyle={{ scale: 0.95, opacity: 0.82 }}
            style={
              isMobileLayout()
                ? {
                  width: 32,
                  height: 32,
                  alignItems: "center",
                  justifyContent: "center",
                  borderRadius: RADIUS_DEFAULT,
                  backgroundColor: p().surfaceCard,
                  borderWidth: 1,
                  borderColor: p().outlineBright,
                  ...stateTransition(140),
                }
                : {
                  flexDirection: "row",
                  alignItems: "center",
                  gap: 6,
                  paddingHorizontal: metrics().modeBtnPx,
                  paddingVertical: metrics().modeBtnPy,
                  borderRadius: metrics().modeBtnRadius,
                  backgroundColor: p().surfaceCard,
                  borderWidth: 1,
                  borderColor: p().outlineBright,
                  ...stateTransition(140),
                }
            }
          >
            <VectorIcon
              name={() => {
                const eff = props.layout();
                return eff === "Car"
                  ? "DirectionsCar"
                  : eff === "Mobile"
                    ? "PhoneAndroid"
                    : "DesktopWindows";
              }}
              size={15}
              color={() => p().primary}
            />
            {!isMobileLayout() ? (
              <Text
                style={{
                  fontSize: metrics().modeBtnTextSize,
                  fontWeight: "600",
                  color: p().onSurface,
                }}
              >
                {`视图:${layoutModeLabel(props.store.layoutMode())}`}
              </Text>
            ) : null}
          </View>
        ) : null}

        <View
          accessible={isMobileLayout() && !props.store.ui.showAccountPanel() ? true : undefined}
          accessibilityLabel={
            isMobileLayout() && !props.store.ui.showAccountPanel()
              ? props.store.session()?.username
                ? `${props.store.session()!.username} · 设置`
                : "登录/设置"
              : undefined
          }
          onPress={() => props.store.ui.toggleAccountPanel()}
          hoverStyle={{ backgroundColor: p().surfaceHover, borderColor: p().primary }}
          activeStyle={{ scale: 0.95, opacity: 0.82 }}
          style={
            isMobileLayout() && !props.store.ui.showAccountPanel()
              ? {
                width: 32,
                height: 32,
                alignItems: "center",
                justifyContent: "center",
                borderRadius: RADIUS_DEFAULT,
                backgroundColor: p().surfaceCard,
                borderWidth: 1,
                borderColor: p().outlineBright,
                ...stateTransition(140),
              }
              : {
                flexDirection: "row",
                alignItems: "center",
                gap: 6,
                paddingHorizontal: metrics().acctBtnPx,
                paddingVertical: metrics().acctBtnPy,
                borderRadius: RADIUS_DEFAULT,
                backgroundColor: props.store.ui.showAccountPanel()
                  ? p().surfaceSelected
                  : p().surfaceCard,
                borderWidth: 1,
                borderColor: props.store.ui.showAccountPanel() ? p().primary : p().outlineBright,
                ...stateTransition(140),
              }
          }
        >
          <VectorIcon
            name={() =>
              props.store.ui.showAccountPanel()
                ? "ArrowBack"
                : isMobileLayout() && props.store.session()?.username
                  ? "CheckCircle"
                  : "Person"
            }
            size={15}
            color={() =>
              props.store.ui.showAccountPanel()
                ? p().primary
                : isMobileLayout() && props.store.session()?.username
                  ? p().primary
                  : p().onSurface
            }
          />
          {!isMobileLayout() || props.store.ui.showAccountPanel() ? (
            <Text
              style={{
                fontSize: metrics().acctBtnTextSize,
                fontWeight: "600",
                color: props.store.ui.showAccountPanel() ? p().primary : p().onSurface,
              }}
            >
              {props.store.ui.showAccountPanel()
                ? "返回播放器"
                : props.store.session()?.username
                  ? `${props.store.session()!.username} · 设置`
                  : "登录/设置"}
            </Text>
          ) : null}
        </View>

        {isDesktopHost ? (
          <View style={{ flexDirection: "row", alignItems: "center", gap: 4, marginLeft: 6 }}>
            <View
              desktop={{ windowControl: "minimize" }}
              accessibilityLabel="最小化"
              hoverStyle={{ backgroundColor: p().surfaceHover }}
              activeStyle={{ scale: 0.92, opacity: 0.8 }}
              style={{
                width: 30,
                height: 28,
                borderRadius: RADIUS_DEFAULT,
                alignItems: "center",
                justifyContent: "center",
                ...stateTransition(120),
              }}
            >
              <VectorIcon name="WindowMinimize" size={14} color={() => p().onSurfaceVariant} />
            </View>
            <View
              desktop={{ windowControl: "maximize" }}
              accessibilityLabel="最大化或还原"
              hoverStyle={{ backgroundColor: p().surfaceHover }}
              activeStyle={{ scale: 0.92, opacity: 0.8 }}
              style={{
                width: 30,
                height: 28,
                borderRadius: RADIUS_DEFAULT,
                alignItems: "center",
                justifyContent: "center",
                ...stateTransition(120),
              }}
            >
              <VectorIcon
                name={() => (isMaximized() ? "WindowRestore" : "WindowMaximize")}
                size={14}
                color={() => p().onSurfaceVariant}
              />
            </View>
            <View
              desktop={{ windowControl: "close" }}
              accessibilityLabel="关闭到托盘"
              hoverStyle={{ backgroundColor: p().error }}
              activeStyle={{ scale: 0.92, opacity: 0.85 }}
              style={{
                width: 30,
                height: 28,
                borderRadius: RADIUS_DEFAULT,
                alignItems: "center",
                justifyContent: "center",
                ...stateTransition(120),
              }}
            >
              <VectorIcon name="WindowClose" size={14} color={() => p().onSurfaceVariant} />
            </View>
          </View>
        ) : null}
      </View>
    </View>
  );
}
