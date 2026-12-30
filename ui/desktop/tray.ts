import { effect, platform } from "nsh";
import {
  Application,
  currentWindow,
  Tray,
  type CloseReason,
  type MenuItem,
  type WindowRef,
} from "nsh/desktop";
import type { AppStore } from "../store";
import { trackDisplayTitle } from "../theme/format";

/**
 * 系统托盘使用的单色负空间鱼骨播放徽标 SVG。
 * 采用 `data:image/svg+xml` 模板图标，便于操作系统任务栏/菜单栏自动着色。
 */
const TRAY_ICON_DATA_URL =
  "data:image/svg+xml," +
  encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="80 64 384 384">` +
      `<path fill="black" fill-rule="evenodd" d="` +
      `M 120 112 C 120 92 142 80 160 90 L 414 234 C 432 244 432 268 414 278 L 160 422 C 142 432 120 420 120 400 Z ` +
      `M 156 244 H 176 V 198 H 200 V 244 H 222 V 172 H 246 V 244 H 268 V 204 H 292 V 244 H 316 V 268 H 292 V 308 H 268 V 268 H 246 V 340 H 222 V 268 H 200 V 314 H 176 V 268 H 156 Z ` +
      `M 364 256 A 16 16 0 1 0 332 256 A 16 16 0 1 0 364 256 Z"/>` +
      `</svg>`,
  );

function menuIconDataUrl(path: string): string {
  return (
    "data:image/svg+xml," +
    encodeURIComponent(
      `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="black" d="${path}"/></svg>`,
    )
  );
}

const ICON_PLAY = menuIconDataUrl("M8 5v14l11-7z");
const ICON_PAUSE = menuIconDataUrl("M6 19h4V5H6v14zm8-14v14h4V5h-4z");
const ICON_PREV = menuIconDataUrl("M6 6h2v12H6zm3.5 6l8.5 6V6z");
const ICON_NEXT = menuIconDataUrl("M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z");
const ICON_CLOSE = menuIconDataUrl(
  "M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z",
);

/**
 * 处理 `<Window closeOnPress={false} onClosePress={...}>`：
 * 普通关闭时将主窗口隐藏至系统托盘，系统关机/注销时直接退出应用。
 */
export function handleWindowClosePress(reason: CloseReason, win: WindowRef | null): void {
  if (!platform.desktop) {
    return;
  }
  if (reason === "system") {
    Application.quit();
  } else {
    win?.hide();
  }
}

/**
 * 在 Windows/macOS/Linux 桌面端注册系统托盘菜单、显式退出模式及重开/退出监听。
 * 在 Android / 移动端上安全空操作。
 * 返回用于解绑监听器并移除托盘图标的清理回调。
 */
export function setupDesktopTray(store: AppStore, windowRef?: WindowRef | null): () => void {
  if (!platform.desktop) {
    return () => {};
  }

  const resolveWindow = (): WindowRef | null => {
    if (windowRef) {
      return windowRef;
    }
    try {
      return currentWindow();
    } catch {
      return null;
    }
  };

  Application.setQuitMode("explicit");

  const offReopen = Application.on("reopen", () => {
    resolveWindow()?.focus();
  });

  const offQuit = Application.on("quit", () => {
    store.playback.stop();
  });

  effect(() => {
    const clean = store.cleanTitles();
    const hasTracks = store.hasTracks();
    const playing = store.isPlaying();
    const track = store.currentTrack();
    const tooltip = track
      ? `鱼骨头播放器 - ${trackDisplayTitle(track, clean)}`
      : "鱼骨头播放器";

    const menu: MenuItem[] = [
      {
        label: playing ? "暂停" : "播放",
        icon: playing ? ICON_PAUSE : ICON_PLAY,
        disabled: !hasTracks,
        onSelect: () => store.playback.togglePlayPause(),
      },
      {
        label: "上一首",
        icon: ICON_PREV,
        disabled: !hasTracks,
        onSelect: () => store.playback.prevTrack(),
      },
      {
        label: "下一首",
        icon: ICON_NEXT,
        disabled: !hasTracks,
        onSelect: () => store.playback.nextTrack(false),
      },
      { type: "separator" },
      {
        label: "显示主窗口",
        onSelect: () => resolveWindow()?.focus(),
      },
      {
        label: "退出",
        icon: ICON_CLOSE,
        onSelect: () => {
          store.playback.stop();
          Application.quit();
        },
      },
    ];

    Tray.set({
      icon: TRAY_ICON_DATA_URL,
      tooltip,
      onClick: () => {
        resolveWindow()?.focus();
      },
      menu,
    });
  });

  return () => {
    offReopen();
    offQuit();
    try {
      Tray.set(null);
    } catch {
      // 销毁阶段忽略异常。
    }
  };
}
