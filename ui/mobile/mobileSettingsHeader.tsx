import { Canvas, colorScheme, platform, Text, View, type JSX } from "nsh";
import { windowState } from "nsh/desktop";
import { ChamferButton, drawChamferPolygon } from "../components/primitives";
import type { AppStore } from "../store";
import { VectorIcon, type IconName } from "../theme/icons";
import { surfaceSafeArea } from "../theme/layout";
import { CHAMFER_SM, palette, RADIUS_DEFAULT, RADIUS_SM, stateTransition } from "../theme/tokens";

export interface MobileSettingsHeaderProps {
  store: AppStore;
}

/**
 * Sticky Mobile Contextual Header (no window controls on Android, no duplicate back buttons).
 * On desktop hosts (dev preview), appends minimal window drag & control buttons.
 */
export function MobileSettingsHeader(props: MobileSettingsHeaderProps) {
  const p = () => palette();
  const isDesktopHost = platform.desktop;
  const isMaximized = () => (isDesktopHost ? windowState()?.mode === "maximized" : false);
  const insets = () => surfaceSafeArea();

  return (
    <View
      desktop={isDesktopHost ? { windowDrag: true } : undefined}
      style={{
        paddingTop: 10 + insets().top,
        paddingBottom: 10,
        paddingLeft: 16 + insets().left,
        paddingRight: 16 + insets().right,
        backgroundColor: p().surfacePanel,
        borderBottomWidth: 1,
        borderBottomColor: p().outline,
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "space-between",
        gap: 8,
        flexShrink: 0,
      }}
    >
      <View
        desktop={isDesktopHost ? { windowDrag: false } : undefined}
        style={{ flexDirection: "row", alignItems: "center", gap: 10, flex: 1, minWidth: 0 }}
      >
        <ChamferButton
          icon="ArrowBack"
          iconSize={20}
          width={36}
          height={36}
          size="sm"
          variant="secondary"
          accessibilityLabel="返回播放器"
          onPress={() => props.store.ui.closeAccountPanel()}
        />
        <View style={{ flex: 1, minWidth: 0, gap: 1 }}>
          <Text
            style={{
              fontSize: 10.5,
              fontWeight: "700",
              color: p().primary,
              letterSpacing: 0.6,
              numberOfLines: 1,
            }}
          >
            {colorScheme() === "light" ? "DAYLIGHT SETTINGS" : "SYSTEM SETTINGS"}
          </Text>
          <Text style={{ fontSize: 17, fontWeight: "700", color: p().onSurface, numberOfLines: 1 }}>
            系统设置与更新
          </Text>
        </View>
      </View>

      {isDesktopHost ? (
        <View
          desktop={{ windowDrag: false }}
          style={{ flexDirection: "row", alignItems: "center", gap: 2, flexShrink: 0 }}
        >
          <View
            desktop={{ windowControl: "minimize" }}
            accessibilityLabel="最小化"
            hoverStyle={{ backgroundColor: p().surfaceHover }}
            activeStyle={{ scale: 0.92, opacity: 0.8 }}
            style={{
              width: 28,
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
              width: 28,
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
              width: 28,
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
  );
}

/** Shared section header row inside mobile settings cards. */
export function MobileSectionHeader(props: { icon: IconName; title: string; right: JSX.Element }) {
  const p = () => palette();
  return (
    <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
      <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 1, minWidth: 0 }}>
        <VectorIcon name={props.icon} size={20} color={() => p().primary} />
        <Text style={{ fontSize: 15.5, fontWeight: "600", color: p().onSurface, numberOfLines: 1 }}>
          {props.title}
        </Text>
      </View>
      {props.right}
    </View>
  );
}

/** Chamfered selectable option chip for mobile theme & 2x2 display mode grids. */
export function MobileOptionChip(props: {
  label: string;
  icon?: IconName;
  active: () => boolean;
  onPress: () => void;
}) {
  const p = () => palette();
  const inactiveBg = () => (p().scheme === "light" ? p().surface : p().surfaceCard);

  return (
    <View
      accessible
      accessibilityLabel={props.label}
      onPress={props.onPress}
      hoverStyle={{ opacity: 0.92 }}
      activeStyle={{ scale: 0.96, opacity: 0.82 }}
      style={{
        flex: 1,
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "center",
        gap: 6,
        paddingHorizontal: props.icon ? 10 : 6,
        paddingVertical: 9,
        borderRadius: props.active() ? 0 : RADIUS_SM,
        backgroundColor: props.active() ? "transparent" : inactiveBg(),
        borderWidth: props.active() ? 0 : 1,
        borderColor: p().outline,
        ...stateTransition(140),
      }}
    >
      {props.active() ? (
        <Canvas
          style={{ position: "absolute", left: 0, top: 0, right: 0, bottom: 0, pointerEvents: "none" }}
          draw={(cx, size) => {
            if (size.width <= 0 || size.height <= 0) return;
            cx.clearRect(0, 0, size.width, size.height);
            drawChamferPolygon(cx, size.width, size.height, CHAMFER_SM, 0.5);
            cx.fillStyle = p().surfaceSelected;
            cx.fill();
            cx.strokeStyle = p().primary;
            cx.lineWidth = 1;
            cx.stroke();
          }}
        />
      ) : null}
      {props.icon ? (
        <VectorIcon
          name={props.icon}
          size={17}
          color={() => (props.active() ? p().primary : p().onSurfaceHud)}
        />
      ) : null}
      <Text
        style={{
          fontSize: 12.5,
          fontWeight: props.active() ? "700" : "600",
          color: props.active() ? p().primary : p().onSurfaceHud,
        }}
      >
        {props.label}
      </Text>
    </View>
  );
}
