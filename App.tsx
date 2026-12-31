import {
  cleanup,
  computed,
  effect,
  mount,
  platform,
  setColorScheme,
  setTheme,
  Storage,
  windowSize,
} from "nsh";
import { NavStack } from "nsh/base";
import { Window, type WindowRef } from "nsh/desktop";
import { BackHandler } from "nsh/mobile";
import { NativeRuntime } from "yugutou-music-native";
import { renderRoutePage } from "./ui/routes";
import { handleWindowClosePress, setupDesktopTray } from "./ui/desktop/tray";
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
  themeModeToColorScheme,
} from "./ui/theme/tokens";

// 1. 在发起任何网络请求前，安装支持系统代理的更新器 HTTP 传输层。
NativeRuntime.installUpdaterProxy();

// 2. 为 NSH 原生组件注册深色（Tactical Dark）与浅色（Daylight Light）CSS 变量。
setTheme(buildNshTheme());

// 3. 挂载前无闪烁预加载 v1.2.0+ 持久化状态。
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

  const effectiveLayout = computed<EffectiveLayout>(() => {
    const sz = windowSize();
    return resolveLayoutMode(store.layoutMode(), sz.width, sz.height, platform.desktop);
  });

  // 仅在主页对应布局存在页内局部态（车机大字歌词 / 移动端搜索栏）时按需挂载 BackHandler，
  // 其余场景完全交由原生 Sheet 与 NavStack 接管，保留 Android 14+ 预测性返回手势。
  effect(() => {
    if (platform.desktop) return;
    if (store.ui.currentRoute() !== "home") return;

    const layout = effectiveLayout();
    const needsBack =
      (layout === "Mobile" && store.ui.showMobileSearch()) ||
      (layout === "Car" && store.ui.showDrivingLyrics());
    if (!needsBack) return;

    try {
      const offBack = BackHandler.on("press", () => {
        if (store.ui.currentRoute() !== "home") return false;
        const currentLayout = effectiveLayout();
        if (currentLayout === "Mobile" && store.ui.showMobileSearch()) {
          store.ui.closeMobileSearch();
          return true;
        }
        if (currentLayout === "Car" && store.ui.showDrivingLyrics()) {
          store.ui.closeDrivingLyrics();
          return true;
        }
        return false;
      });
      return () => offBack();
    } catch {
      // 在不支持 BackHandler 的平台上忽略。
      return undefined;
    }
  });

  return (
    <NavStack state={store.ui.nav} testID="app-nav-stack" style={{ flex: 1 }}>
      {(route) => renderRoutePage(route, { store, layout: effectiveLayout })}
    </NavStack>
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
