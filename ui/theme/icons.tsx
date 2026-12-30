import { Canvas, Path2D } from "nsh";
import type { PlayMode } from "../store/config";
import { BRAND_PLAY_PATH, ICON_PATHS, type IconName } from "./iconPaths";
import { palette } from "./tokens";

export type { IconName };

/** Maps `PlayMode` to its corresponding Material icon across Desktop, Car, and Mobile. */
export function playModeIcon(mode: PlayMode): IconName {
  if (mode === "Shuffle") return "Shuffle";
  if (mode === "LoopOne") return "RepeatOne";
  if (mode === "Sequential") return "FormatListBulleted";
  return "Repeat";
}

/** Module-level cache so SVG path data is parsed natively only once per glyph. */
const pathCache = new Map<IconName, Path2D>();
let cachedBrandPath: Path2D | null = null;

function getIconPath(name: IconName): Path2D {
  let cached = pathCache.get(name);
  if (!cached) {
    cached = new Path2D(ICON_PATHS[name]);
    pathCache.set(name, cached);
  }
  return cached;
}

function getBrandPath(): Path2D {
  if (!cachedBrandPath) {
    cachedBrandPath = new Path2D(BRAND_PLAY_PATH);
  }
  return cachedBrandPath;
}

export interface VectorIconProps {
  name: IconName | (() => IconName);
  size: number;
  color?: string | (() => string);
}

/** Crisp vector Material icon drawn via `<Canvas>` + cached `Path2D`, reactive to theme palette. */
export function VectorIcon(props: VectorIconProps) {
  return (
    <Canvas
      style={{
        width: props.size,
        height: props.size,
        flexShrink: 0,
        pointerEvents: "none",
      }}
      draw={(cx) => {
        const iconName = typeof props.name === "function" ? props.name() : props.name;
        const tint =
          typeof props.color === "function"
            ? props.color()
            : props.color ?? palette().onSurface;
        const scale = props.size / 24;
        cx.save();
        cx.scale(scale, scale);
        cx.fillStyle = tint;
        cx.fill(getIconPath(iconName));
        cx.restore();
      }}
    />
  );
}

export interface BrandLogoProps {
  size: number | (() => number);
}

/** Negative-space fishbone play emblem adapting automatically to Dark / Light Cyber-HUD palettes. */
export function BrandLogo(props: BrandLogoProps) {
  const readSize = () => (typeof props.size === "function" ? props.size() : props.size);
  return (
    <Canvas
      style={{
        width: readSize(),
        height: readSize(),
        flexShrink: 0,
        pointerEvents: "none",
      }}
      draw={(cx) => {
        const sz = readSize();
        const scale = sz / 512;
        const p = palette();
        cx.save();
        cx.scale(scale, scale);

        // Industrial square backdrop
        cx.fillStyle = p.surface;
        cx.fillRect(0, 0, 512, 512);

        // Gradient play triangle
        const grad = cx.createLinearGradient(0, 0, 512, 512);
        grad.addColorStop(0, p.primary);
        grad.addColorStop(1, p.tertiary);
        cx.fillStyle = grad;
        cx.fill(getBrandPath());

        // Negative-space fishbone ribs & spine
        cx.fillStyle = p.surface;
        cx.fillRect(156, 246, 164, 20);
        cx.fillRect(176, 210, 18, 92);
        cx.fillRect(210, 180, 18, 152);
        cx.fillRect(244, 200, 18, 112);
        cx.fillRect(278, 222, 18, 68);

        // Eye cutout
        cx.beginPath();
        cx.arc(348, 256, 14, 0, Math.PI * 2);
        cx.fill();
        cx.restore();
      }}
    />
  );
}
