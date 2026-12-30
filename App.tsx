import {
  cleanup,
  mount,
  platform,
  setColorScheme,
  setTheme,
  Storage,
  View,
  windowSize,
} from "nsh";
import { Window, type WindowRef } from "nsh/desktop";
import { BackHandler } from "nsh/mobile";
import { NativeRuntime } from "yugutou-music-native";
import { CarLayout } from "./ui/car/carLayout";
import { AccountPanel } from "./ui/components/account";
import { TopBar } from "./ui/components/topBar";
import { DesktopLayout } from "./ui/desktop/desktopLayout";
import { handleWindowClosePress, setupDesktopTray } from "./ui/desktop/tray";
import { MobileLayout } from "./ui/mobile/mobileLayout";
import { MobileSettingsPanel } from "./ui/mobile/mobileSettings";
import { AppStore } from "./ui/store";
import { parsePersistedConfigJson, STORAGE_KEY } from "./ui/store/config";
import {
  DEFAULT_WINDOW_HEIGHT,
  DEFAULT_WINDOW_WIDTH,
  getLayoutMetrics,
  resolveLayoutMode,
  type EffectiveLayout,
} from "./ui/theme/layout";
import {
  buildNshTheme,
  DEFAULT_THEME_MODE,
  palette,
  themeModeToColorScheme,
} from "./ui/theme/tokens";

// 1. Install system-proxy-aware updater HTTP transport before any network call.
NativeRuntime.installUpdaterProxy();

// 2. Register Tactical Dark & Daylight Light CSS vars for NSH native widgets.
setTheme(buildNshTheme());

// 3. Zero-flash pre-mount hydration of persisted v1.2.0+ state.
const preloadedRaw = await Storage.getItem(STORAGE_KEY).catch(() => null);
let initialThemeMode = DEFAULT_THEME_MODE;
if (preloadedRaw) {
  try {
    initialThemeMode = parsePersistedConfigJson(preloadedRaw).themeMode;
  } catch {
    initialThemeMode = DEFAULT_THEME_MODE;
  }
}
setColorScheme(themeModeToColorScheme(initialThemeMode));

let mainWindowRef: WindowRef | null = null;

function AppRoot() {
  const store = AppStore.create({ preloadedRaw, skipInitialColorScheme: true });
  const teardownTray = setupDesktopTray(store, mainWindowRef);
  cleanup(() => teardownTray());

  // Root-level Android back handler so closing AccountPanel works even when MobileLayout is unmounted.
  if (!platform.desktop) {
    try {
      const offBack = BackHandler.on("press", () => {
        if (store.ui.showAccountPanel()) {
          store.ui.closeAccountPanel();
          return true;
        }
        if (store.ui.showMobileSheet()) {
          store.ui.closeMobileSheet();
          return true;
        }
        if (store.ui.showMobileFolderDrawer()) {
          store.ui.closeMobileFolderDrawer();
          return true;
        }
        if (store.ui.showDrivingLyrics()) {
          store.ui.closeDrivingLyrics();
          return true;
        }
        return false;
      });
      cleanup(() => offBack());
    } catch {
      // Ignore on platforms without BackHandler.
    }
  }

  const effectiveLayout = (): EffectiveLayout => {
    const sz = windowSize();
    return resolveLayoutMode(store.layoutMode(), sz.width, sz.height, platform.desktop);
  };

  const isMobileSettings = () =>
    store.ui.showAccountPanel() && effectiveLayout() === "Mobile";

  return (
    <View style={{ flex: 1, backgroundColor: palette().surface }}>
      {isMobileSettings() ? null : <TopBar store={store} layout={effectiveLayout} />}
      {isMobileSettings() ? (
        <MobileSettingsPanel store={store} layout={effectiveLayout} />
      ) : store.ui.showAccountPanel() ? (
        <AccountPanel store={store} layout={effectiveLayout} />
      ) : effectiveLayout() === "Car" ? (
        <CarLayout store={store} />
      ) : effectiveLayout() === "Mobile" ? (
        <MobileLayout store={store} />
      ) : (
        <DesktopLayout store={store} />
      )}
    </View>
  );
}

mount(() => (
  <Window
    id="main"
    title="鱼骨头播放器"
    defaultSize={{ width: DEFAULT_WINDOW_WIDTH, height: DEFAULT_WINDOW_HEIGHT }}
    titleBar={{
      style: "hidden",
      controls: "app",
      height: getLayoutMetrics("Desktop").topBarHeight,
    }}
    closeOnPress={false}
    ref={(node) => {
      mainWindowRef = node;
    }}
    onClosePress={(e) => handleWindowClosePress(e.reason, mainWindowRef)}
  >
    {AppRoot}
  </Window>
));
