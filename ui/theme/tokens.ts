import { colorScheme, Easing, reduceMotion, type Theme } from "nsh";

/** User-selectable theme preference persisted in `yugutou_music_state_v1`. */
export type ThemeMode = "System" | "Dark" | "Light";

export const DEFAULT_THEME_MODE: ThemeMode = "Dark";

/** Radius & structural geometry tokens shared across both Cyber-HUD themes. */
export const RADIUS_SM = 2;
export const RADIUS_DEFAULT = 4;
export const RADIUS_MD = 6;
export const RADIUS_LG = 8;
export const RADIUS_FULL = 9999;

export const CHAMFER_SM = 6;
export const CHAMFER_MD = 8;
export const CHAMFER_LG = 11;

/** Cyber-HUD motion timing (ms) and easing curve tokens backed by NSH `Easing`. */
export const MOTION_DURATION_FAST = 150;
export const MOTION_DURATION_NORMAL = 260;
export const MOTION_DURATION_EQ_PULSE = 280;

export const MOTION_EASING_HUD: Easing = Easing.bezier(0.22, 1, 0.36, 1);
export const MOTION_EASING_EXIT: Easing = Easing.out(Easing.cubic);
export const MOTION_EASING_EQ: Easing = Easing.inOut(Easing.sin);

export const MOTION_TOKENS = {
  durationFast: MOTION_DURATION_FAST,
  durationNormal: MOTION_DURATION_NORMAL,
  durationEqPulse: MOTION_DURATION_EQ_PULSE,
  easingHud: MOTION_EASING_HUD,
  easingExit: MOTION_EASING_EXIT,
  easingEq: MOTION_EASING_EQ,
} as const;

export const MOTION_EASING_HUD_CSS = "cubic-bezier(0.22, 1, 0.36, 1)" as const;

/** Returns 0ms when OS reduced-motion preference is enabled. */
export function motionDuration(ms: number): number {
  return reduceMotion() ? 0 : ms;
}

/** Standard GPU state transition for hover/press/color micro-interactions. */
export function stateTransition(ms = MOTION_DURATION_FAST) {
  return {
    transitionProperty: "all",
    transitionDuration: motionDuration(ms),
    transitionTimingFunction: "ease-out" as const,
  };
}

/** Emphasized HUD curve for cover breathing, drawer & panel reveals. */
export function hudTransition(ms = MOTION_DURATION_NORMAL) {
  return {
    transitionProperty: "opacity, transform",
    transitionDuration: motionDuration(ms),
    transitionTimingFunction: MOTION_EASING_HUD_CSS,
  };
}

/** 19 semantic color & elevation tokens aligned with Stitch project `12619501898528857183`. */
export interface ThemePalette {
  readonly scheme: "dark" | "light";
  readonly surface: string;
  readonly surfacePanel: string;
  readonly surfaceCard: string;
  readonly surfaceHover: string;
  readonly surfaceSelected: string;
  readonly primary: string;
  readonly onPrimary: string;
  readonly secondary: string;
  readonly onSecondary: string;
  readonly tertiary: string;
  readonly onTertiary: string;
  readonly onSurface: string;
  readonly onSurfaceVariant: string;
  readonly onSurfaceHud: string;
  readonly outline: string;
  readonly outlineBright: string;
  readonly error: string;
  readonly onError: string;
  readonly primaryGlow: string;
  readonly primaryHoverGlow: string;
  readonly drawerGlass: string;
  readonly drawerScrim: string;
}

/** Stitch Design System `node_872588903132156236` — Tactical Cyber-HUD (Dark). */
export const TACTICAL_DARK_PALETTE: ThemePalette = {
  scheme: "dark",
  surface: "#0A0C10",
  surfacePanel: "#11151C",
  surfaceCard: "#181E29",
  surfaceHover: "#151D2A",
  surfaceSelected: "#0F2730",
  primary: "#06BCCB",
  onPrimary: "#0A0C10",
  secondary: "#E5C635",
  onSecondary: "#0A0C10",
  tertiary: "#FF2A85",
  onTertiary: "#0A0C10",
  onSurface: "#F0F4F8",
  onSurfaceVariant: "#94A3B8",
  onSurfaceHud: "#BCC8D8",
  outline: "#232C3D",
  outlineBright: "#384661",
  error: "#FF5449",
  onError: "#0A0C10",
  primaryGlow: "0 0 12px rgba(6, 188, 203, 0.32)",
  primaryHoverGlow: "0 0 16px rgba(6, 188, 203, 0.50)",
  drawerGlass: "rgba(17, 21, 28, 0.92)",
  drawerScrim: "rgba(5, 8, 12, 0.68)",
};

/** Stitch Design System `node_1203106388343717134` — Daylight Cyber-HUD (Light). */
export const DAYLIGHT_LIGHT_PALETTE: ThemePalette = {
  scheme: "light",
  surface: "#EEF1F3",
  surfacePanel: "#F9FDFE",
  surfaceCard: "#DFE3E4",
  surfaceHover: "#E4ECEF",
  surfaceSelected: "#D8F6FF",
  primary: "#00687A",
  onPrimary: "#FFFFFF",
  secondary: "#FCEE0A",
  onSecondary: "#0A0C10",
  tertiary: "#B90B59",
  onTertiary: "#FFFFFF",
  onSurface: "#131D20",
  onSurfaceVariant: "#3E484C",
  onSurfaceHud: "#283235",
  outline: "#BEC8CC",
  outlineBright: "#889296",
  error: "#BA1A1A",
  onError: "#FFFFFF",
  primaryGlow: "0 4px 12px rgba(0, 104, 122, 0.22)",
  primaryHoverGlow: "0 6px 16px rgba(0, 104, 122, 0.36)",
  drawerGlass: "rgba(249, 253, 254, 0.92)",
  drawerScrim: "rgba(19, 29, 32, 0.42)",
};

/** Reactive palette accessor backed by NSH's native `colorScheme()` signal. */
export function palette(): ThemePalette {
  return colorScheme() === "light" ? DAYLIGHT_LIGHT_PALETTE : TACTICAL_DARK_PALETTE;
}

/** Builds the `Theme` object passed to `setTheme(...)` so `nsh/base` widgets follow both palettes. */
export function buildNshTheme(): Theme {
  return {
    cssVars: {
      light: {
        background: DAYLIGHT_LIGHT_PALETTE.surface,
        foreground: DAYLIGHT_LIGHT_PALETTE.onSurface,
        card: DAYLIGHT_LIGHT_PALETTE.surfacePanel,
        "card-foreground": DAYLIGHT_LIGHT_PALETTE.onSurface,
        popover: DAYLIGHT_LIGHT_PALETTE.surfacePanel,
        "popover-foreground": DAYLIGHT_LIGHT_PALETTE.onSurface,
        primary: DAYLIGHT_LIGHT_PALETTE.primary,
        "primary-foreground": DAYLIGHT_LIGHT_PALETTE.onPrimary,
        secondary: DAYLIGHT_LIGHT_PALETTE.surfaceCard,
        "secondary-foreground": DAYLIGHT_LIGHT_PALETTE.onSurface,
        muted: DAYLIGHT_LIGHT_PALETTE.surfaceCard,
        "muted-foreground": DAYLIGHT_LIGHT_PALETTE.onSurfaceVariant,
        accent: DAYLIGHT_LIGHT_PALETTE.surfaceSelected,
        "accent-foreground": DAYLIGHT_LIGHT_PALETTE.onSurface,
        destructive: DAYLIGHT_LIGHT_PALETTE.error,
        "destructive-foreground": DAYLIGHT_LIGHT_PALETTE.onError,
        border: DAYLIGHT_LIGHT_PALETTE.outline,
        input: DAYLIGHT_LIGHT_PALETTE.outline,
        ring: DAYLIGHT_LIGHT_PALETTE.primary,
      },
      dark: {
        background: TACTICAL_DARK_PALETTE.surface,
        foreground: TACTICAL_DARK_PALETTE.onSurface,
        card: TACTICAL_DARK_PALETTE.surfacePanel,
        "card-foreground": TACTICAL_DARK_PALETTE.onSurface,
        popover: TACTICAL_DARK_PALETTE.surfacePanel,
        "popover-foreground": TACTICAL_DARK_PALETTE.onSurface,
        primary: TACTICAL_DARK_PALETTE.primary,
        "primary-foreground": TACTICAL_DARK_PALETTE.onPrimary,
        secondary: TACTICAL_DARK_PALETTE.surfaceCard,
        "secondary-foreground": TACTICAL_DARK_PALETTE.onSurface,
        muted: TACTICAL_DARK_PALETTE.surfaceCard,
        "muted-foreground": TACTICAL_DARK_PALETTE.onSurfaceVariant,
        accent: TACTICAL_DARK_PALETTE.surfaceSelected,
        "accent-foreground": TACTICAL_DARK_PALETTE.onSurface,
        destructive: TACTICAL_DARK_PALETTE.error,
        "destructive-foreground": TACTICAL_DARK_PALETTE.onError,
        border: TACTICAL_DARK_PALETTE.outline,
        input: TACTICAL_DARK_PALETTE.outline,
        ring: TACTICAL_DARK_PALETTE.primary,
      },
      theme: {
        radius: `${RADIUS_DEFAULT}px`,
      },
    },
  };
}

/** Maps persisted `ThemeMode` to NSH's `setColorScheme` argument. */
export function themeModeToColorScheme(mode: ThemeMode): "system" | "dark" | "light" {
  switch (mode) {
    case "Light":
      return "light";
    case "System":
      return "system";
    case "Dark":
    default:
      return "dark";
  }
}

export function themeModeLabel(mode: ThemeMode): string {
  switch (mode) {
    case "System":
      return "跟随系统";
    case "Dark":
      return "深色";
    case "Light":
      return "浅色";
  }
}

export function activeSchemeLabel(scheme: "light" | "dark"): string {
  return scheme === "light" ? "Daylight 浅色" : "Tactical 深色";
}
