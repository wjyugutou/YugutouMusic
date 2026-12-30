import {
  Animated,
  AnimatedValue,
  Canvas,
  cleanup,
  effect,
  Image,
  reduceMotion,
  Text,
  View,
  type CanvasRenderingContext2D,
  type CanvasSize,
  type JSX,
} from "nsh";
import type { QrMatrixDto } from "yugutou-music-native";
import { VectorIcon, type IconName } from "../theme/icons";
import {
  CHAMFER_LG,
  CHAMFER_MD,
  CHAMFER_SM,
  MOTION_DURATION_EQ_PULSE,
  MOTION_EASING_EQ,
  palette,
  RADIUS_DEFAULT,
  RADIUS_SM,
  stateTransition,
} from "../theme/tokens";

/** Traces a 6-sided diagonal-chamfered Cyber-HUD hexagon (top-left & bottom-right 45° cuts). */
export function drawChamferPolygon(
  cx: CanvasRenderingContext2D,
  width: number,
  height: number,
  cut: number,
  inset = 0.5,
): void {
  const x0 = inset;
  const y0 = inset;
  const x1 = width - inset;
  const y1 = height - inset;
  const innerW = Math.max(0, x1 - x0);
  const innerH = Math.max(0, y1 - y0);
  const c = Math.max(0, Math.min(cut, innerW / 3, innerH / 3));

  cx.beginPath();
  cx.moveTo(x0 + c, y0);
  cx.lineTo(x1, y0);
  cx.lineTo(x1, y1 - c);
  cx.lineTo(x1 - c, y1);
  cx.lineTo(x0, y1);
  cx.lineTo(x0, y0 + c);
  cx.closePath();
}

function paintChamferFrame(
  cx: CanvasRenderingContext2D,
  size: CanvasSize,
  cut: number,
  fill: string,
  stroke: string,
  lineWidth = 1,
): void {
  if (size.width <= 0 || size.height <= 0) return;
  cx.clearRect(0, 0, size.width, size.height);
  const hasStroke = Boolean(stroke && stroke !== "transparent" && lineWidth > 0);
  drawChamferPolygon(cx, size.width, size.height, cut, hasStroke ? lineWidth / 2 : 0);
  if (fill && fill !== "transparent") {
    cx.fillStyle = fill;
    cx.fill();
  }
  if (hasStroke) {
    cx.strokeStyle = stroke;
    cx.lineWidth = lineWidth;
    cx.lineJoin = "miter";
    cx.stroke();
  }
}

export interface TacticalBadgeProps {
  label: string;
  tone?: "primary" | "secondary" | "tertiary" | "neutral" | "error";
  onPress?: () => void;
}

/** Compact monospace Cyber-HUD badge (`多P`, `Hi-Res`, `NEW RELEASE`, `已缓存`). */
export function TacticalBadge(props: TacticalBadgeProps) {
  const p = () => palette();
  const colors = () => {
    const pal = p();
    switch (props.tone) {
      case "primary":
        return { bg: pal.surfaceSelected, fg: pal.primary, border: pal.primary };
      case "secondary":
        return { bg: pal.surfaceCard, fg: pal.secondary, border: pal.secondary };
      case "tertiary":
        return { bg: pal.tertiary, fg: pal.onTertiary, border: pal.tertiary };
      case "error":
        return { bg: pal.error, fg: pal.onError, border: pal.error };
      default:
        return { bg: pal.surfaceCard, fg: pal.onSurfaceVariant, border: pal.outline };
    }
  };

  return (
    <View
      onPress={props.onPress}
      hoverStyle={props.onPress ? { scale: 1.04, opacity: 0.92 } : undefined}
      activeStyle={props.onPress ? { scale: 0.94, opacity: 0.8 } : undefined}
      style={{
        paddingHorizontal: 6,
        paddingVertical: 2,
        borderRadius: RADIUS_SM,
        backgroundColor: colors().bg,
        borderWidth: 1,
        borderColor: colors().border,
        alignItems: "center",
        justifyContent: "center",
        flexShrink: 0,
        ...(props.onPress ? stateTransition(120) : {}),
      }}
    >
      <Text style={{ fontSize: 10.5, fontWeight: "700", color: colors().fg }}>
        {props.label}
      </Text>
    </View>
  );
}

export interface ChamferButtonProps {
  label?: string;
  icon?: IconName | (() => IconName);
  iconSize?: number;
  iconColor?: () => string;
  width?: number;
  height?: number;
  flex?: number;
  fullWidth?: boolean;
  variant?: "primary" | "secondary" | "ghost" | "danger" | "dangerOutline";
  size?: "sm" | "md" | "lg";
  disabled?: boolean;
  onPress?: () => void;
  accessibilityLabel?: string;
}

/** Industrial 45-degree chamfered tactical action button with subtle primary glow. */
export function ChamferButton(props: ChamferButtonProps) {
  const variant = () => props.variant ?? "secondary";
  const sz = () => props.size ?? "md";
  const px = () => (sz() === "lg" ? 20 : sz() === "sm" ? 11 : 16);
  const py = () => (sz() === "lg" ? 12 : sz() === "sm" ? 6 : 8);
  const fontSize = () => (sz() === "lg" ? 15 : sz() === "sm" ? 12 : 13);
  const iconSz = () => props.iconSize ?? (sz() === "lg" ? 22 : sz() === "sm" ? 15 : 17);
  const chamfer = () => (sz() === "lg" ? CHAMFER_LG : sz() === "md" ? CHAMFER_MD : CHAMFER_SM);

  const colors = () => {
    const pal = palette();
    const v = variant();
    if (v === "primary") return { bg: pal.primary, fg: pal.onPrimary, border: "transparent" };
    if (v === "danger") return { bg: pal.error, fg: pal.onError, border: pal.error };
    if (v === "dangerOutline") {
      return { bg: pal.scheme === "light" ? pal.surface : pal.surfaceCard, fg: pal.error, border: pal.error };
    }
    if (v === "ghost") return { bg: "transparent", fg: pal.onSurfaceVariant, border: "transparent" };
    return { bg: pal.scheme === "light" ? pal.surface : pal.surfaceCard, fg: pal.onSurface, border: pal.outlineBright };
  };

  return (
    <View
      accessible
      accessibilityLabel={props.accessibilityLabel ?? props.label}
      onPress={props.disabled ? undefined : props.onPress}
      hoverStyle={
        props.disabled
          ? undefined
          : variant() === "primary"
            ? { scale: 1.02, opacity: 0.92 }
            : variant() === "ghost"
              ? { backgroundColor: palette().surfaceHover, scale: 1.04 }
              : { scale: 1.02, opacity: 0.92 }
      }
      activeStyle={props.disabled ? undefined : { scale: 0.95, opacity: 0.82 }}
      style={{
        flex: props.flex,
        width: props.fullWidth ? "100%" : props.width,
        height: props.height,
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "center",
        gap: 6,
        paddingHorizontal: props.width ? 0 : px(),
        paddingVertical: props.height ? 0 : py(),
        borderRadius: variant() === "ghost" ? RADIUS_DEFAULT : 0,
        borderWidth: 0,
        backgroundColor: "transparent",
        opacity: props.disabled ? 0.45 : 1,
        ...stateTransition(140),
      }}
    >
      {variant() !== "ghost" ? (
        <Canvas
          style={{
            position: "absolute",
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
            pointerEvents: "none",
          }}
          draw={(cx, size) => {
            const c = colors();
            paintChamferFrame(cx, size, chamfer(), c.bg, c.border, 1);
          }}
        />
      ) : null}
      {props.icon ? (
        <VectorIcon
          name={props.icon}
          size={iconSz()}
          color={() => (props.iconColor ? props.iconColor() : colors().fg)}
        />
      ) : null}
      {props.label ? (
        <Text style={{ fontSize: fontSize(), fontWeight: "600", color: colors().fg }}>
          {props.label}
        </Text>
      ) : null}
    </View>
  );
}

export interface ChamferCardProps {
  chamfer?: number;
  padding?: number;
  gap?: number;
  backgroundColor?: string;
  borderColor?: string;
  children?: JSX.Element;
}

/** Cyber-HUD panel card with real 45-degree chamfered fill and 1px border rendered via `<Canvas>`. */
export function ChamferCard(props: ChamferCardProps) {
  const cut = () => props.chamfer ?? CHAMFER_LG;

  return (
    <View
      style={{
        padding: props.padding ?? 16,
        gap: props.gap ?? 12,
        backgroundColor: "transparent",
        borderWidth: 0,
      }}
    >
      <Canvas
        style={{
          position: "absolute",
          left: 0,
          top: 0,
          right: 0,
          bottom: 0,
          pointerEvents: "none",
        }}
        draw={(cx, size) => {
          const pal = palette();
          paintChamferFrame(
            cx,
            size,
            cut(),
            props.backgroundColor ?? pal.surfacePanel,
            props.borderColor ?? pal.outline,
            1,
          );
        }}
      />
      {props.children}
    </View>
  );
}

export interface HudCoverFrameProps {
  src?: string | null;
  size: number;
  showCrosshairs?: boolean;
}

/** Album art container with optional Cyber-HUD corner crosshair brackets. */
export function HudCoverFrame(props: HudCoverFrameProps) {
  const p = () => palette();
  const hasImage = () => Boolean(props.src && props.src.length > 0);
  const cornerLen = Math.max(8, Math.floor(props.size * 0.12));

  return (
    <View
      style={{
        width: props.size,
        height: props.size,
        borderRadius: RADIUS_DEFAULT,
        backgroundColor: p().surfaceCard,
        borderWidth: 1,
        borderColor: props.showCrosshairs ? p().primary : p().outline,
        alignItems: "center",
        justifyContent: "center",
        overflow: "hidden",
        flexShrink: 0,
      }}
    >
      {hasImage() ? (
        <Image
          src={props.src!}
          style={{ width: props.size, height: props.size, objectFit: "cover" }}
        />
      ) : (
        <VectorIcon
          name="Album"
          size={Math.max(20, Math.floor(props.size * 0.42))}
          color={() => p().onSurfaceVariant}
        />
      )}
      {props.showCrosshairs ? (
        <Canvas
          style={{
            position: "absolute",
            left: 0,
            top: 0,
            width: props.size,
            height: props.size,
            pointerEvents: "none",
          }}
          draw={(cx) => {
            const s = props.size;
            cx.strokeStyle = p().primary;
            cx.lineWidth = 2;
            cx.beginPath();
            // Top-left
            cx.moveTo(2, cornerLen);
            cx.lineTo(2, 2);
            cx.lineTo(cornerLen, 2);
            // Top-right
            cx.moveTo(s - cornerLen, 2);
            cx.lineTo(s - 2, 2);
            cx.lineTo(s - 2, cornerLen);
            // Bottom-left
            cx.moveTo(2, s - cornerLen);
            cx.lineTo(2, s - 2);
            cx.lineTo(cornerLen, s - 2);
            // Bottom-right
            cx.moveTo(s - cornerLen, s - 2);
            cx.lineTo(s - 2, s - 2);
            cx.lineTo(s - 2, s - cornerLen);
            cx.stroke();
          }}
        />
      ) : null}
    </View>
  );
}

/**
 * 3-bar EQ spectrum indicator for Desktop & Mobile active tracks.
 * Respects OS `reduceMotion`; NEVER used in Car driving HUD.
 */
export function EqBarsIndicator(props: { active: () => boolean; size?: number }) {
  const sz = props.size ?? 14;
  const bar1 = new AnimatedValue(0.35);
  const bar2 = new AnimatedValue(0.85);
  const bar3 = new AnimatedValue(0.55);

  effect(() => {
    const running = props.active() && !reduceMotion();
    if (!running) {
      bar1.set(0.35);
      bar2.set(0.7);
      bar3.set(0.45);
      return;
    }
    const anim = Animated.parallel([
      Animated.loop(
        Animated.sequence([
          Animated.timing(bar1, {
            toValue: 1,
            duration: MOTION_DURATION_EQ_PULSE,
            easing: MOTION_EASING_EQ,
          }),
          Animated.timing(bar1, {
            toValue: 0.25,
            duration: MOTION_DURATION_EQ_PULSE + 40,
            easing: MOTION_EASING_EQ,
          }),
        ]),
      ),
      Animated.loop(
        Animated.sequence([
          Animated.timing(bar2, {
            toValue: 0.3,
            duration: MOTION_DURATION_EQ_PULSE - 40,
            easing: MOTION_EASING_EQ,
          }),
          Animated.timing(bar2, {
            toValue: 1,
            duration: MOTION_DURATION_EQ_PULSE + 20,
            easing: MOTION_EASING_EQ,
          }),
        ]),
      ),
      Animated.loop(
        Animated.sequence([
          Animated.timing(bar3, {
            toValue: 0.95,
            duration: MOTION_DURATION_EQ_PULSE + 60,
            easing: MOTION_EASING_EQ,
          }),
          Animated.timing(bar3, {
            toValue: 0.2,
            duration: MOTION_DURATION_EQ_PULSE - 20,
            easing: MOTION_EASING_EQ,
          }),
        ]),
      ),
    ]);
    anim.start();
    cleanup(() => anim.stop());
  });

  return (
    <Canvas
      style={{ width: sz, height: sz, flexShrink: 0, pointerEvents: "none" }}
      draw={(cx) => {
        const w = Math.max(2, Math.floor((sz - 4) / 3));
        const gap = 2;
        cx.fillStyle = palette().primary;
        const h1 = bar1.interpolate({ inputRange: [0, 1], outputRange: [3, sz] });
        const h2 = bar2.interpolate({ inputRange: [0, 1], outputRange: [3, sz] });
        const h3 = bar3.interpolate({ inputRange: [0, 1], outputRange: [3, sz] });
        const y1 = bar1.interpolate({ inputRange: [0, 1], outputRange: [sz - 3, 0] });
        const y2 = bar2.interpolate({ inputRange: [0, 1], outputRange: [sz - 3, 0] });
        const y3 = bar3.interpolate({ inputRange: [0, 1], outputRange: [sz - 3, 0] });
        cx.fillRect(0, y1, w, h1);
        cx.fillRect(w + gap, y2, w, h2);
        cx.fillRect((w + gap) * 2, y3, w, h3);
      }}
    />
  );
}

/** High-contrast QR code renderer driven directly by `QrMatrixDto` row dark-runs. */
export function QrCodeCanvas(props: { matrix: QrMatrixDto; size: number }) {
  return (
    <Canvas
      style={{ width: props.size, height: props.size, flexShrink: 0 }}
      draw={(cx) => {
        const p = palette();
        const quiet = 2;
        const totalModules = props.matrix.width + quiet * 2;
        const cell = props.size / totalModules;
        // High-contrast light backing for reliable camera scanning in both themes
        cx.fillStyle = p.scheme === "dark" ? p.onSurface : p.surfacePanel;
        cx.fillRect(0, 0, props.size, props.size);
        cx.fillStyle = p.scheme === "dark" ? p.surface : p.onSurface;
        for (const run of props.matrix.darkRuns) {
          cx.fillRect(
            (run.x0 + quiet) * cell,
            (run.y + quiet) * cell,
            (run.x1 - run.x0) * cell,
            cell + 0.25,
          );
        }
      }}
    />
  );
}

export function EmptyStateCard(props: { icon: IconName; title: string; subtitle?: string }) {
  const p = () => palette();
  return (
    <View
      style={{
        flex: 1,
        alignItems: "center",
        justifyContent: "center",
        padding: 24,
        gap: 10,
      }}
    >
      <VectorIcon name={props.icon} size={36} color={() => p().onSurfaceVariant} />
      <Text style={{ fontSize: 15, fontWeight: "600", color: p().onSurface }}>{props.title}</Text>
      {props.subtitle ? (
        <Text style={{ fontSize: 12.5, color: p().onSurfaceVariant, textAlign: "center" }}>
          {props.subtitle}
        </Text>
      ) : null}
    </View>
  );
}
