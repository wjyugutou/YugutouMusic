import { Clipboard, openUrl, untracked } from "nsh";
import { NativeRuntime, type QrMatrixDto, type QrSessionDto } from "yugutou-music-native";
import type { AppStore } from "./index";

const QR_POLL_INTERVAL_MS = 2000;
const QR_POLL_MAX_ATTEMPTS = 90;

export type QrLoginPhase =
  | { kind: "idle" }
  | { kind: "generating"; message: string }
  | { kind: "ready"; session: QrSessionDto; matrix: QrMatrixDto | null; message: string }
  | { kind: "scanned"; session: QrSessionDto; matrix: QrMatrixDto | null; message: string }
  | { kind: "expired"; message: string }
  | { kind: "confirmed"; message: string }
  | { kind: "failed"; message: string };

export function isQrPhaseVisible(phase: QrLoginPhase): boolean {
  return phase.kind !== "idle";
}

export function qrPhaseSession(phase: QrLoginPhase): QrSessionDto | null {
  return phase.kind === "ready" || phase.kind === "scanned" ? phase.session : null;
}

export function qrPhaseMatrix(phase: QrLoginPhase): QrMatrixDto | null {
  return phase.kind === "ready" || phase.kind === "scanned" ? phase.matrix : null;
}

export function qrPhaseMessage(phase: QrLoginPhase): string {
  return phase.kind === "idle" ? "" : phase.message;
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** Manages Bilibili QR / App deep-link login, session verification, folder sync, and logout. */
export class AuthController {
  private authGeneration = 0;
  private folderSyncGeneration = 0;

  constructor(private readonly store: AppStore) {}

  startQrLogin(): void {
    void this.startLogin(false);
  }

  startAppLogin(): void {
    void this.startLogin(true);
  }

  dismissQrLogin(): void {
    this.authGeneration += 1;
    this.store.qrPhase.set({ kind: "idle" });
  }

  openQrInBilibiliApp(): void {
    const qr = untracked(() => qrPhaseSession(this.store.qrPhase()));
    if (!qr) {
      this.startAppLogin();
      return;
    }
    void this.launchBilibiliAppForQr(qr);
  }

  copyQrLoginUrl(): void {
    const qr = untracked(() => qrPhaseSession(this.store.qrPhase()));
    if (!qr) {
      return;
    }
    void Clipboard.writeText(qr.url).catch(() => {});
    this.store.statusMessage.set("已复制 B站登录链接，请用手机 B站打开确认");
  }

  async verifySession(): Promise<void> {
    const authGen = this.authGeneration;
    try {
      const updated = await this.store.engine.verifySession();
      if (this.authGeneration !== authGen) {
        return;
      }
      this.store.session.set(updated);
      this.store.persist();
    } catch (err) {
      if (this.authGeneration !== authGen) {
        return;
      }
      this.store.statusMessage.set(errorMessage(err));
    }
  }

  logout(): void {
    this.authGeneration += 1;
    this.folderSyncGeneration += 1;
    this.store.library.cancelActiveLoad();
    this.store.loadingFolder.set(false);
    this.store.session.set(null);
    this.store.qrPhase.set({ kind: "idle" });
    this.store.folders.update((list) => list.filter((f) => f.source === "Imported"));
    void this.store.engine.setSession(null).catch(() => {});
    this.store.statusMessage.set("已退出 B站登录");
    this.store.persist();
  }

  refreshAccountAndFolders(): void {
    const sess = untracked(() => this.store.session());
    if (!sess) {
      this.store.statusMessage.set("请先登录 B站，或直接输入公开收藏夹 ID");
      return;
    }

    const syncGen = ++this.folderSyncGeneration;
    const authGen = this.authGeneration;
    this.store.loadingFolder.set(true);
    this.store.statusMessage.set("正在同步我创建的收藏夹列表...");

    void (async () => {
      try {
        const created = await this.store.engine.fetchCreatedFolders(sess.mid);
        if (this.authGeneration !== authGen || this.folderSyncGeneration !== syncGen) {
          return;
        }
        this.store.loadingFolder.set(false);
        const imported = untracked(() =>
          this.store.folders().filter((f) => f.source === "Imported"),
        );
        const merged = [...created];
        for (const imp of imported) {
          if (!merged.some((f) => f.id === imp.id)) {
            merged.push(imp);
          }
        }
        this.store.folders.set(merged);
        this.store.statusMessage.set(`已同步 ${created.length} 个我创建的收藏夹`);
        this.store.persist();

        const selectedId = untracked(() => this.store.selectedFolderId());
        if (selectedId === null && merged.length > 0) {
          this.store.library.selectFolder(merged[0]!.id);
        }
      } catch (err) {
        if (this.authGeneration !== authGen || this.folderSyncGeneration !== syncGen) {
          return;
        }
        this.store.loadingFolder.set(false);
        this.store.statusMessage.set(errorMessage(err));
      }
    })();
  }

  private updateQrMessageIfMatching(qrcodeKey: string, message: string): void {
    this.store.qrPhase.update((phase) => {
      if (
        (phase.kind === "ready" || phase.kind === "scanned") &&
        phase.session.qrcodeKey === qrcodeKey
      ) {
        return { ...phase, message };
      }
      return phase;
    });
  }

  private async launchBilibiliAppForQr(qr: QrSessionDto): Promise<void> {
    try {
      const appRes = await openUrl(qr.bilibiliAppUrl);
      if (appRes.opened) {
        this.updateQrMessageIfMatching(
          qr.qrcodeKey,
          "已尝试拉起 B站 App，请在 B站中点击确认登录（自动等待中）",
        );
        this.store.statusMessage.set("已拉起 B站 App，请确认登录后返回播放器");
        return;
      }
    } catch {
      // Fallback to HTTPS confirmation URL below.
    }

    try {
      const webRes = await openUrl(qr.url);
      if (webRes.opened) {
        this.updateQrMessageIfMatching(
          qr.qrcodeKey,
          "未检测到 B站 App，已尝试在浏览器中打开登录确认页",
        );
        return;
      }
    } catch {
      // Fall through to manual guidance message.
    }

    this.updateQrMessageIfMatching(
      qr.qrcodeKey,
      "未能拉起 B站 App，请使用其他设备扫码或复制登录链接",
    );
  }

  private async startLogin(autoLaunchApp: boolean): Promise<void> {
    const authGen = ++this.authGeneration;
    this.store.qrPhase.set({
      kind: "generating",
      message: autoLaunchApp
        ? "正在向 B站申请登录授权并准备拉起 B站 App..."
        : "正在向 B站申请登录二维码...",
    });

    let qr: QrSessionDto;
    try {
      qr = await this.store.engine.generateQrLogin();
    } catch (err) {
      if (this.authGeneration !== authGen) {
        return;
      }
      this.store.qrPhase.set({ kind: "failed", message: `生成失败：${errorMessage(err)}` });
      return;
    }

    if (this.authGeneration !== authGen) {
      return;
    }

    let matrix: QrMatrixDto | null = null;
    try {
      matrix = NativeRuntime.generateQrMatrix(qr.url);
    } catch {
      matrix = null;
    }

    this.store.qrPhase.set({
      kind: "ready",
      session: qr,
      matrix,
      message: autoLaunchApp
        ? "正在拉起 B站 App，请在确认后返回播放器..."
        : "请使用 B站 App 扫描二维码登录",
    });

    if (autoLaunchApp) {
      void this.launchBilibiliAppForQr(qr);
    }

    for (let attempt = 0; attempt < QR_POLL_MAX_ATTEMPTS; attempt++) {
      await sleep(QR_POLL_INTERVAL_MS);
      if (this.authGeneration !== authGen) {
        return;
      }

      try {
        const poll = await this.store.engine.pollQrLogin(qr.qrcodeKey);
        if (this.authGeneration !== authGen) {
          return;
        }

        if (poll.status === "scanned") {
          this.store.qrPhase.set({
            kind: "scanned",
            session: qr,
            matrix,
            message: "已识别登录请求，请在 B站 App 中点击确认登录",
          });
        } else if (poll.status === "expired") {
          this.store.qrPhase.set({
            kind: "expired",
            message: "登录二维码已过期，请重新发起登录",
          });
          return;
        } else if (poll.status === "confirmed" && poll.session) {
          const confirmed = poll.session;
          this.store.session.set(confirmed);
          this.store.qrPhase.set({
            kind: "confirmed",
            message: `登录成功：${confirmed.username}`,
          });
          this.store.statusMessage.set(`欢迎回来，${confirmed.username}`);
          this.store.ui.closeAccountPanel();
          this.store.persist();
          this.refreshAccountAndFolders();
          return;
        }
      } catch (err) {
        if (this.authGeneration !== authGen) {
          return;
        }
        this.store.qrPhase.set({
          kind: "failed",
          message: `轮询出错：${errorMessage(err)}`,
        });
        return;
      }
    }

    if (this.authGeneration === authGen) {
      this.store.qrPhase.set({
        kind: "expired",
        message: "登录二维码已超时，请重新发起登录",
      });
    }
  }
}
