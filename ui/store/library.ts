import { untracked } from "nsh";
import { NativeRuntime, type FavFolderDto, type TrackDto } from "yugutou-music-native";
import type { AppStore } from "./index";

export const MAX_FOLDER_PAGES = 100;

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** 管理收藏夹、渐进式分页加载、搜索过滤以及多 P 合集展开。 */
export class LibraryController {
  private folderLoadGeneration = 0;

  constructor(private readonly store: AppStore) {}

  cancelActiveLoad(): void {
    this.folderLoadGeneration += 1;
  }

  syncHasTracks(): void {
    const next = !this.store.queue.isEmpty() || untracked(() => this.store.tracks().length > 0);
    if (untracked(() => this.store.hasTracks()) !== next) {
      this.store.hasTracks.set(next);
    }
  }

  selectedFolder(): FavFolderDto | null {
    const id = this.store.selectedFolderId();
    if (id === null) {
      return null;
    }
    return this.store.folders().find((f) => f.id === id) ?? null;
  }

  hasFilteredTracks(): boolean {
    const q = this.store.ui.searchQuery().trim().toLowerCase();
    const list = this.store.tracks();
    if (q.length === 0) {
      return list.length > 0;
    }
    return list.some(
      (t) =>
        t.title.toLowerCase().includes(q) ||
        t.rawTitle.toLowerCase().includes(q) ||
        t.artist.toLowerCase().includes(q) ||
        t.bvid.toLowerCase().includes(q),
    );
  }

  filteredTracks(): TrackDto[] {
    const q = this.store.ui.searchQuery().trim().toLowerCase();
    const all = this.store.tracks();
    if (q.length === 0) {
      return all;
    }
    return all.filter(
      (t) =>
        t.title.toLowerCase().includes(q) ||
        t.rawTitle.toLowerCase().includes(q) ||
        t.artist.toLowerCase().includes(q) ||
        t.bvid.toLowerCase().includes(q),
    );
  }

  removeFolder(mediaId: number): void {
    const target = untracked(() => this.store.folders().find((f) => f.id === mediaId));
    if (!target) {
      return;
    }
    this.store.folders.update((list) => list.filter((f) => f.id !== mediaId));

    if (untracked(() => this.store.selectedFolderId()) === mediaId) {
      this.folderLoadGeneration += 1;
      this.store.loadingFolder.set(false);
      this.store.selectedFolderId.set(null);
      this.store.tracks.set([]);
      if (
        untracked(() => this.store.playbackPhase().kind === "idle") &&
        this.store.queueFolderId === mediaId
      ) {
        this.store.queue.replaceTracks([], null);
        this.store.queueFolderId = null;
      }
      this.syncHasTracks();
    }

    this.store.statusMessage.set(`已从列表移除收藏夹「${target.title}」`);
    this.store.persist();
  }

  upsertFolder(folder: FavFolderDto): void {
    this.store.folders.update((list) => {
      const idx = list.findIndex((f) => f.id === folder.id);
      if (idx >= 0) {
        const next = [...list];
        next[idx] = folder;
        return next;
      }
      return [...list, folder];
    });
  }

  importFolderFromInput(): void {
    const raw = untracked(() => this.store.ui.folderInput());
    let mediaId: number;
    try {
      mediaId = NativeRuntime.parseFavMediaId(raw);
    } catch (err) {
      this.store.statusMessage.set(errorMessage(err));
      return;
    }
    this.store.ui.clearFolderInput();
    this.loadFolderTracks(mediaId, true);
  }

  selectFolder(mediaId: number): void {
    this.store.selectedFolderId.set(mediaId);
    this.store.ui.setMobileTab("Tracks");
    this.store.persist();
    this.loadFolderTracks(mediaId, false);
  }

  /** 重新拉取当前正在查看（选中）的收藏夹曲目列表。 */
  refreshSelectedFolder(): void {
    const mediaId = untracked(() => this.store.selectedFolderId());
    if (mediaId === null || untracked(() => this.store.loadingFolder())) {
      return;
    }
    this.loadFolderTracks(mediaId, false);
  }

  loadFolderTracks(mediaId: number, markImported: boolean): void {
    const loadGen = ++this.folderLoadGeneration;
    const existingTitle = untracked(
      () => this.store.folders().find((f) => f.id === mediaId)?.title ?? null,
    );
    this.store.loadingFolder.set(true);
    this.store.statusMessage.set(
      existingTitle
        ? `正在刷新「${existingTitle}」的歌曲...`
        : `正在拉取收藏夹 ${mediaId} 的歌曲...`,
    );

    void (async () => {
      let folderTitle = existingTitle ?? `收藏夹 ${mediaId}`;
      let totalHint = 0;
      let loadedCount = 0;
      let skippedTotal = 0;
      let streamIntoQueue = false;
      const seenIds = new Set<string>();
      const collectedTracks: TrackDto[] = [];

      for (let pn = 1; pn <= MAX_FOLDER_PAGES; pn++) {
        if (pn > 5) {
          await sleep(120);
          if (this.folderLoadGeneration !== loadGen) {
            return;
          }
        }

        let page;
        try {
          page = await this.store.engine.fetchFolderTracksPage(mediaId, pn);
        } catch (err) {
          if (this.folderLoadGeneration !== loadGen) {
            return;
          }
          this.store.loadingFolder.set(false);
          const detail = errorMessage(err);
          if (pn === 1) {
            this.store.statusMessage.set(detail);
          } else {
            this.store.statusMessage.set(
              `已加载「${folderTitle}」· ${loadedCount} 首（第 ${pn} 页失败：${detail}）`,
            );
          }
          return;
        }

        if (this.folderLoadGeneration !== loadGen) {
          return;
        }
        if (!markImported && untracked(() => this.store.selectedFolderId()) !== mediaId) {
          this.store.loadingFolder.set(false);
          return;
        }

        skippedTotal += page.skippedCount;
        const newTracks: TrackDto[] = [];
        for (const t of page.tracks) {
          if (!seenIds.has(t.id)) {
            seenIds.add(t.id);
            newTracks.push(t);
          }
        }
        loadedCount += newTracks.length;
        collectedTracks.push(...newTracks);

        if (pn === 1) {
          const existing = untracked(() =>
            this.store.folders().find((f) => f.id === (page.folder?.id ?? mediaId)),
          );
          const folder: FavFolderDto = page.folder
            ? {
                ...page.folder,
                source: !markImported && existing ? existing.source : page.folder.source,
              }
            : {
                id: mediaId,
                title: folderTitle,
                mediaCount: loadedCount,
                cover: "",
                mid: 0,
                source: !markImported && existing ? existing.source : "Imported",
              };

          folderTitle = folder.title;
          totalHint = folder.mediaCount;
          this.upsertFolder(folder);
          this.store.selectedFolderId.set(mediaId);
          this.store.tracks.set(newTracks);

          const shouldInitQueue =
            this.store.queue.isEmpty() &&
            untracked(() => this.store.playbackPhase().kind === "idle") &&
            untracked(() => this.store.currentTrack() === null);

          if (shouldInitQueue && newTracks.length > 0) {
            streamIntoQueue = true;
            const curId = untracked(() => this.store.currentTrackId());
            const matched = curId ? newTracks.find((t) => t.id === curId) ?? null : null;
            if (matched) {
              this.store.currentTrack.set(matched);
            }
            this.store.queue.replaceTracks(newTracks, curId);
            this.store.queueFolderId = mediaId;
          }

          this.syncHasTracks();
          this.store.ui.setMobileTab("Tracks");
          this.store.persist();
        } else if (newTracks.length > 0) {
          this.store.tracks.update((list) => [...list, ...newTracks]);
          if (streamIntoQueue && this.store.queueFolderId === mediaId) {
            if (untracked(() => this.store.currentTrack() === null)) {
              const curId = untracked(() => this.store.currentTrackId());
              const matched = curId ? newTracks.find((t) => t.id === curId) ?? null : null;
              if (matched) {
                this.store.currentTrack.set(matched);
              }
            }
            this.store.queue.appendTracks(newTracks);
          }
          this.syncHasTracks();
        }

        const hitCap = pn === MAX_FOLDER_PAGES && page.hasMore && !page.emptyRaw;
        if (!page.hasMore || page.emptyRaw || hitCap) {
          if (!streamIntoQueue && this.store.queueFolderId === mediaId) {
            this.store.queue.syncTracks(
              collectedTracks,
              untracked(() => this.store.currentTrackId()),
            );
            this.syncHasTracks();
          }
          this.store.loadingFolder.set(false);
          let status = `已加载「${folderTitle}」· 共 ${loadedCount} 首`;
          if (skippedTotal > 0) {
            status += `（跳过 ${skippedTotal} 个失效视频）`;
          } else if (hitCap) {
            status += "（已达拉取上限）";
          }
          this.store.statusMessage.set(status);
          return;
        }

        if (totalHint > 0) {
          this.store.statusMessage.set(
            `正在同步「${folderTitle}」· ${loadedCount}/${totalHint} 首...`,
          );
        } else {
          this.store.statusMessage.set(
            `正在同步「${folderTitle}」· 已加载 ${loadedCount} 首...`,
          );
        }
      }
    })();
  }

  expandTrackPages(bvid: string, folderId: number): void {
    const loadGen = this.folderLoadGeneration;
    this.store.statusMessage.set(`正在展开多 P 合集 ${bvid}...`);

    void (async () => {
      try {
        const pages = await this.store.engine.expandVideoPages(bvid, folderId);
        if (
          this.folderLoadGeneration !== loadGen ||
          untracked(() => this.store.selectedFolderId()) !== folderId
        ) {
          return;
        }
        if (pages.length <= 1) {
          this.store.statusMessage.set("该视频只有 1 个分 P");
          return;
        }
        this.store.tracks.update((list) => {
          const pos = list.findIndex((t) => t.bvid === bvid);
          if (pos < 0) {
            return list;
          }
          const filtered = list.filter((t) => t.bvid !== bvid);
          filtered.splice(pos, 0, ...pages);
          return filtered;
        });
        if (this.store.queue.tracks().some((t) => t.bvid === bvid)) {
          this.store.queue.replaceBvidTracks(bvid, pages);
        }
        this.store.statusMessage.set(`已展开 ${bvid} 的 ${pages.length} 个分 P`);
      } catch (err) {
        if (
          this.folderLoadGeneration !== loadGen ||
          untracked(() => this.store.selectedFolderId()) !== folderId
        ) {
          return;
        }
        this.store.statusMessage.set(errorMessage(err));
      }
    })();
  }
}
