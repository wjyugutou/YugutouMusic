import { signal, type Signal } from "nsh";
import { createNavStack, type NavStackState } from "nsh/base";

export type AppRoute = "home" | "settings";
export type MobileTab = "Favorites" | "Tracks" | "NowPlaying" | "Account";

export function mobileTabLabel(tab: MobileTab): string {
  switch (tab) {
    case "Favorites":
      return "收藏夹";
    case "Tracks":
      return "歌曲";
    case "NowPlaying":
      return "正在播放";
    case "Account":
      return "账号";
  }
}

/** 纯视图层瞬态 UI signals（路由栈、抽屉/弹窗/标签显隐与输入草稿）。 */
export class UiState {
  readonly nav: NavStackState<AppRoute> = createNavStack<AppRoute>(["home"]);
  readonly mobileTab: Signal<MobileTab> = signal<MobileTab>("Favorites");
  readonly showLyricsDrawer: Signal<boolean> = signal(true);
  readonly showDrivingLyrics: Signal<boolean> = signal(false);
  readonly showMobileSheet: Signal<boolean> = signal(false);
  readonly showMobileLyrics: Signal<boolean> = signal(false);
  readonly showMobileFolderDrawer: Signal<boolean> = signal(false);
  readonly showMobileSearch: Signal<boolean> = signal(false);
  readonly scrubPreviewSecs: Signal<number | null> = signal<number | null>(null);
  readonly folderInput: Signal<string> = signal("");
  readonly searchQuery: Signal<string> = signal("");

  currentRoute(): AppRoute {
    const routes = this.nav.routes();
    return routes[routes.length - 1] ?? "home";
  }

  openSettings(): void {
    if (this.currentRoute() !== "settings") {
      this.nav.push("settings");
    }
  }

  closeSettings(): void {
    if (this.currentRoute() === "settings") {
      this.nav.pop();
    }
  }

  toggleLyricsDrawer(): void {
    this.showLyricsDrawer.update((v) => !v);
  }

  openLyricsDrawer(): void {
    this.showLyricsDrawer.set(true);
  }

  closeLyricsDrawer(): void {
    this.showLyricsDrawer.set(false);
  }

  toggleDrivingLyrics(): void {
    this.showDrivingLyrics.update((v) => !v);
  }

  closeDrivingLyrics(): void {
    this.showDrivingLyrics.set(false);
  }

  openMobileSheet(): void {
    this.showMobileSheet.set(true);
  }

  closeMobileSheet(): void {
    this.showMobileSheet.set(false);
  }

  toggleMobileLyrics(): void {
    this.showMobileLyrics.update((v) => !v);
  }

  openMobileFolderDrawer(): void {
    this.showMobileFolderDrawer.set(true);
  }

  closeMobileFolderDrawer(): void {
    this.showMobileFolderDrawer.set(false);
  }

  toggleMobileFolderDrawer(): void {
    this.showMobileFolderDrawer.update((v) => !v);
  }

  toggleMobileSearch(): void {
    let closing = false;
    this.showMobileSearch.update((open) => {
      closing = open;
      return !open;
    });
    if (closing) {
      this.searchQuery.set("");
    }
  }

  closeMobileSearch(): void {
    this.showMobileSearch.set(false);
    this.searchQuery.set("");
  }

  setMobileTab(tab: MobileTab): void {
    this.mobileTab.set(tab);
  }

  setScrubPreviewSecs(secs: number | null): void {
    this.scrubPreviewSecs.set(secs);
  }

  clearScrubPreview(): void {
    this.scrubPreviewSecs.set(null);
  }

  setSearchQuery(query: string): void {
    this.searchQuery.set(query);
  }

  setFolderInput(input: string): void {
    this.folderInput.set(input);
  }

  clearFolderInput(): void {
    this.folderInput.set("");
  }
}
