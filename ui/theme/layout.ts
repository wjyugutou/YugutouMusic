import { platform, safeArea, type Edges } from "nsh";
import { RADIUS_DEFAULT, RADIUS_SM } from "./tokens";

const ZERO_EDGES: Edges = { top: 0, right: 0, bottom: 0, left: 0 };

/**
 * Returns system safe-area insets (status bar, notch, gesture bar) on mobile/car devices
 * and zero on desktop frameless windows.
 */
export function surfaceSafeArea(): Edges {
  return platform.desktop ? ZERO_EDGES : safeArea();
}

export const DEFAULT_WINDOW_WIDTH = 1280;
export const DEFAULT_WINDOW_HEIGHT = 800;
export const CAR_LANDSCAPE_MIN_WIDTH = 840;

export const DESKTOP_SIDEBAR_WIDTH = 240;
export const DESKTOP_LYRICS_WIDTH = 360;
export const DESKTOP_PLAYER_BAR_HEIGHT = 84;
export const CAR_BOTTOM_SAFE_AREA = 32;
export const MOBILE_MINI_BOTTOM_MARGIN = 16;

export type LayoutMode = "Auto" | "Desktop" | "Mobile" | "Car";
export type EffectiveLayout = "Desktop" | "Mobile" | "Car";

export interface LayoutMetrics {
  readonly rowMinHeight: number;
  readonly coverThumbSize: number;
  readonly titleSize: number;
  readonly subtitleSize: number;
  readonly trackListOuterGap: number;
  readonly trackListGap: number;
  readonly rowPx: number;
  readonly rowPy: number;
  readonly rowGap: number;
  readonly rowRadius: number;
  readonly coverGap: number;
  readonly coverRadius: number;
  readonly durationW: number;
  readonly durationSize: number;
  readonly toolbarTitleSize: number;
  readonly emptyTextSize: number;
  readonly accentBarWidth: number;
  readonly topBarHeight: number;
  readonly topBarPx: number;
  readonly topBarPy: number;
  readonly topBarGap: number;
  readonly topBarLeftGap: number;
  readonly brandLogoSize: number;
  readonly brandTitle: string;
  readonly brandTitleSize: number;
  readonly modeBtnPx: number;
  readonly modeBtnPy: number;
  readonly modeBtnRadius: number;
  readonly modeBtnTextSize: number;
  readonly acctBtnPx: number;
  readonly acctBtnPy: number;
  readonly acctBtnTextSize: number;
  readonly settingsPadding: number;
}

const DESKTOP_METRICS: LayoutMetrics = {
  rowMinHeight: 48,
  coverThumbSize: 36,
  titleSize: 14,
  subtitleSize: 12,
  trackListOuterGap: 6,
  trackListGap: 4,
  rowPx: 12,
  rowPy: 6,
  rowGap: 12,
  rowRadius: RADIUS_DEFAULT,
  coverGap: 10,
  coverRadius: RADIUS_SM,
  durationW: 54,
  durationSize: 12.5,
  toolbarTitleSize: 22,
  emptyTextSize: 14,
  accentBarWidth: 3,
  topBarHeight: 48,
  topBarPx: 18,
  topBarPy: 8,
  topBarGap: 10,
  topBarLeftGap: 10,
  brandLogoSize: 30,
  brandTitle: "鱼骨头播放器",
  brandTitleSize: 15,
  modeBtnPx: 10,
  modeBtnPy: 6,
  modeBtnRadius: RADIUS_DEFAULT,
  modeBtnTextSize: 12.5,
  acctBtnPx: 10,
  acctBtnPy: 6,
  acctBtnTextSize: 12.5,
  settingsPadding: 24,
};

const MOBILE_METRICS: LayoutMetrics = {
  rowMinHeight: 56,
  coverThumbSize: 44,
  titleSize: 15,
  subtitleSize: 12.5,
  trackListOuterGap: 6,
  trackListGap: 4,
  rowPx: 12,
  rowPy: 6,
  rowGap: 12,
  rowRadius: RADIUS_DEFAULT,
  coverGap: 10,
  coverRadius: RADIUS_SM,
  durationW: 54,
  durationSize: 12.5,
  toolbarTitleSize: 18,
  emptyTextSize: 14,
  accentBarWidth: 3,
  topBarHeight: 48,
  topBarPx: 12,
  topBarPy: 8,
  topBarGap: 8,
  topBarLeftGap: 8,
  brandLogoSize: 30,
  brandTitle: "鱼骨头播放器",
  brandTitleSize: 15,
  modeBtnPx: 10,
  modeBtnPy: 6,
  modeBtnRadius: RADIUS_DEFAULT,
  modeBtnTextSize: 12,
  acctBtnPx: 10,
  acctBtnPy: 6,
  acctBtnTextSize: 12,
  settingsPadding: 14,
};

const CAR_METRICS: LayoutMetrics = {
  rowMinHeight: 76,
  coverThumbSize: 54,
  titleSize: 18,
  subtitleSize: 14.5,
  trackListOuterGap: 10,
  trackListGap: 10,
  rowPx: 16,
  rowPy: 10,
  rowGap: 14,
  rowRadius: RADIUS_DEFAULT,
  coverGap: 14,
  coverRadius: RADIUS_DEFAULT,
  durationW: 64,
  durationSize: 15,
  toolbarTitleSize: 18,
  emptyTextSize: 18,
  accentBarWidth: 4,
  topBarHeight: 58,
  topBarPx: 24,
  topBarPy: 12,
  topBarGap: 12,
  topBarLeftGap: 12,
  brandLogoSize: 40,
  brandTitle: "车机模式",
  brandTitleSize: 19,
  modeBtnPx: 16,
  modeBtnPy: 12,
  modeBtnRadius: RADIUS_DEFAULT,
  modeBtnTextSize: 15,
  acctBtnPx: 16,
  acctBtnPy: 12,
  acctBtnTextSize: 15,
  settingsPadding: 24,
};

export function getLayoutMetrics(layout: EffectiveLayout): LayoutMetrics {
  switch (layout) {
    case "Desktop":
      return DESKTOP_METRICS;
    case "Mobile":
      return MOBILE_METRICS;
    case "Car":
      return CAR_METRICS;
  }
}

export function nextLayoutMode(mode: LayoutMode): LayoutMode {
  switch (mode) {
    case "Auto":
      return "Car";
    case "Car":
      return "Desktop";
    case "Desktop":
      return "Mobile";
    case "Mobile":
      return "Auto";
  }
}

export function layoutModeLabel(mode: LayoutMode): string {
  switch (mode) {
    case "Auto":
      return "自动适配";
    case "Desktop":
      return "桌面模式";
    case "Mobile":
      return "手机模式";
    case "Car":
      return "车机模式";
  }
}

/** Resolves `Auto` into a concrete `EffectiveLayout` given window dimensions and desktop flag. */
export function resolveLayoutMode(
  mode: LayoutMode,
  width: number,
  height: number,
  isDesktop: boolean,
): EffectiveLayout {
  switch (mode) {
    case "Desktop":
      return "Desktop";
    case "Mobile":
      return "Mobile";
    case "Car":
      return "Car";
    case "Auto":
      if (isDesktop) {
        return "Desktop";
      }
      if (width >= CAR_LANDSCAPE_MIN_WIDTH && width > height) {
        return "Car";
      }
      return "Mobile";
  }
}
