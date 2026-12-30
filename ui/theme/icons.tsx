import { Canvas, Path2D } from "nsh";
import type { PlayMode } from "../store/config";
import { BRAND_PLAY_PATH, ICON_PATHS, type IconName } from "./iconPaths";
import { palette } from "./tokens";

export type { IconName };

/** 将 `PlayMode` 映射为桌面端、车机端与移动端共用的 Material 图标名。 */
export function playModeIcon(mode: PlayMode): IconName {
  if (mode === "Shuffle") return "Shuffle";
  if (mode === "LoopOne") return "RepeatOne";
  if (mode === "Sequential") return "FormatListBulleted";
  return "Repeat";
}

/** 模块级缓存，确保每个图标的 SVG 路径数据仅在原生层解析一次。 */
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

/** 基于 `<Canvas>` 与缓存 `Path2D` 绘制的清晰矢量 Material 图标，随主题色板响应更新。 */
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

/** 负空间鱼骨播放品牌徽标，自动适配深浅色 Cyber-HUD 主题色板。 */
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

        // 工业风方形底板
        cx.fillStyle = p.surface;
        cx.fillRect(0, 0, 512, 512);

        // 渐变播放三角形
        const grad = cx.createLinearGradient(0, 0, 512, 512);
        grad.addColorStop(0, p.primary);
        grad.addColorStop(1, p.tertiary);
        cx.fillStyle = grad;
        cx.fill(getBrandPath());

        // 负空间鱼骨脊柱与鱼刺
        cx.fillStyle = p.surface;
        cx.fillRect(156, 246, 164, 20);
        cx.fillRect(176, 210, 18, 92);
        cx.fillRect(210, 180, 18, 152);
        cx.fillRect(244, 200, 18, 112);
        cx.fillRect(278, 222, 18, 68);

        // 鱼眼镂空
        cx.beginPath();
        cx.arc(348, 256, 14, 0, Math.PI * 2);
        cx.fill();
        cx.restore();
      }}
    />
  );
}
