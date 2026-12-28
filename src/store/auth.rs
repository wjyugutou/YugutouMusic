use std::rc::Rc;
use std::time::Duration;

use yugutou_music_core::{
    ApmError, FavFolder, FolderSource, QrCodeSession, QrMatrix, QrPollStatus, encode_qr,
};
use nsh_core::prelude::*;

use super::{AppStore, format_apm_error};

/// Lifecycle state for Bilibili QR / App deep-link login, holding a pre-encoded
/// QR matrix so canvas repaints never re-encode the URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrLoginPhase {
    Idle,
    Generating {
        message: String,
    },
    Ready {
        session: QrCodeSession,
        matrix: Option<Rc<QrMatrix>>,
        message: String,
    },
    Scanned {
        session: QrCodeSession,
        matrix: Option<Rc<QrMatrix>>,
        message: String,
    },
    Expired {
        message: String,
    },
    Confirmed {
        message: String,
    },
    Failed {
        message: String,
    },
}

impl QrLoginPhase {
    pub const fn is_visible(&self) -> bool {
        !matches!(self, Self::Idle)
    }

    pub fn session(&self) -> Option<&QrCodeSession> {
        match self {
            Self::Ready { session, .. } | Self::Scanned { session, .. } => Some(session),
            _ => None,
        }
    }

    pub fn matrix(&self) -> Option<Rc<QrMatrix>> {
        match self {
            Self::Ready { matrix, .. } | Self::Scanned { matrix, .. } => matrix.clone(),
            _ => None,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Idle => "",
            Self::Generating { message }
            | Self::Ready { message, .. }
            | Self::Scanned { message, .. }
            | Self::Expired { message }
            | Self::Confirmed { message }
            | Self::Failed { message } => message.as_str(),
        }
    }
}

impl AppStore {
    /// Starts Bilibili Web QR code login and polls until scanned/confirmed/expired.
    pub fn start_qr_login(&self) {
        self.start_login(false);
    }

    /// Starts Bilibili login and immediately tries to launch the Bilibili mobile App
    /// (`bilibili://browser?url=...`, falling back to the HTTPS confirmation URL).
    pub fn start_app_login(&self) {
        self.start_login(true);
    }

    /// Cancels any active QR login polling and collapses the QR drawer.
    pub fn dismiss_qr_login(&self) {
        if let Some(prev) = self.qr_poll_task.borrow_mut().take() {
            prev.cancel();
        }
        self.auth_generation
            .set(self.auth_generation.get().wrapping_add(1));
        self.qr_phase.set(QrLoginPhase::Idle);
    }

    /// Opens the active QR login confirmation URL in the installed Bilibili mobile App.
    pub fn open_qr_in_bilibili_app(&self) {
        let Some(qr) = self
            .qr_phase
            .with_untracked(|phase| phase.session().cloned())
        else {
            self.start_app_login();
            return;
        };
        let store = self.clone();
        self.spawn_store(async move {
            Self::launch_bilibili_app_for_qr(&store, &qr).await;
        });
    }

    /// Copies the active QR login confirmation URL to the clipboard.
    pub fn copy_qr_login_url(&self) {
        let url = self
            .qr_phase
            .with_untracked(|phase| phase.session().map(|qr| qr.url.clone()));
        if let Some(url) = url {
            self.spawn_store(async move {
                let _ = set_clipboard_text(url).await;
            });
            self.status_message
                .set("已复制 B站登录链接，请用手机 B站打开确认".into());
        }
    }

    fn update_qr_message_if_matching(&self, qrcode_key: &str, message: String) {
        self.qr_phase.update(|phase| match phase {
            QrLoginPhase::Ready {
                session,
                message: cur,
                ..
            }
            | QrLoginPhase::Scanned {
                session,
                message: cur,
                ..
            } if session.qrcode_key == qrcode_key => {
                *cur = message;
            }
            _ => {}
        });
    }

    async fn launch_bilibili_app_for_qr(store: &AppStore, qr: &QrCodeSession) {
        let app_url = qr.bilibili_app_url();
        if open_url(app_url).await {
            store.update_qr_message_if_matching(
                &qr.qrcode_key,
                "已尝试拉起 B站 App，请在 B站中点击确认登录（自动等待中）".into(),
            );
            store
                .status_message
                .set("已拉起 B站 App，请确认登录后返回播放器".into());
        } else if open_url(qr.url.clone()).await {
            store.update_qr_message_if_matching(
                &qr.qrcode_key,
                "未检测到 B站 App，已尝试在浏览器中打开登录确认页".into(),
            );
        } else {
            store.update_qr_message_if_matching(
                &qr.qrcode_key,
                "未能拉起 B站 App，请使用其他设备扫码或复制登录链接".into(),
            );
        }
    }

    fn start_login(&self, auto_launch_app: bool) {
        if let Some(prev) = self.qr_poll_task.borrow_mut().take() {
            prev.cancel();
        }
        let auth_gen = self.auth_generation.get();
        let store = self.clone();
        self.qr_phase.set(QrLoginPhase::Generating {
            message: if auto_launch_app {
                "正在向 B站申请登录授权并准备拉起 B站 App...".into()
            } else {
                "正在向 B站申请登录二维码...".into()
            },
        });

        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let generated = background(async move { client.qr_generate().await }).await;
            if store.auth_generation.get() != auth_gen {
                return;
            }

            let qr = match generated {
                Ok(Ok(qr)) => qr,
                Ok(Err(err)) => {
                    store.qr_phase.set(QrLoginPhase::Failed {
                        message: format!("生成失败：{err}"),
                    });
                    return;
                }
                Err(err) => {
                    store.qr_phase.set(QrLoginPhase::Failed {
                        message: format!("任务失败：{err}"),
                    });
                    return;
                }
            };

            let key = qr.qrcode_key.clone();
            let matrix = encode_qr(&qr.url).ok().map(Rc::new);
            store.qr_phase.set(QrLoginPhase::Ready {
                session: qr.clone(),
                matrix: matrix.clone(),
                message: if auto_launch_app {
                    "正在尝试拉起 B站 App...".into()
                } else {
                    "请使用手机 B站 App 扫码登录，或复制链接打开确认（每 3 秒自动轮询）".into()
                },
            });

            if auto_launch_app {
                Self::launch_bilibili_app_for_qr(&store, &qr).await;
                if store.auth_generation.get() != auth_gen {
                    return;
                }
            }

            for _ in 0..60 {
                let _ = background(async {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                })
                .await;

                if store.auth_generation.get() != auth_gen {
                    return;
                }

                let client_poll = store.client.clone();
                let key_poll = key.clone();
                let poll = background(async move { client_poll.qr_poll(&key_poll).await }).await;
                if store.auth_generation.get() != auth_gen {
                    return;
                }

                match poll {
                    Ok(Ok(QrPollStatus::Pending)) => {}
                    Ok(Ok(QrPollStatus::Scanned)) => {
                        store.qr_phase.set(QrLoginPhase::Scanned {
                            session: qr.clone(),
                            matrix: matrix.clone(),
                            message: "已识别登录请求，请在 B站 App 中点击确认登录".into(),
                        });
                    }
                    Ok(Ok(QrPollStatus::Expired)) => {
                        store.qr_phase.set(QrLoginPhase::Expired {
                            message: "登录二维码已过期，请重新发起登录".into(),
                        });
                        break;
                    }
                    Ok(Ok(QrPollStatus::Confirmed(sess))) => {
                        let uname = sess.username.clone();
                        store.session.set(Some(sess));
                        store.qr_phase.set(QrLoginPhase::Confirmed {
                            message: format!("登录成功：{uname}"),
                        });
                        store.status_message.set(format!("欢迎回来，{uname}"));
                        store.ui.close_account_panel();
                        store.persist();
                        store.refresh_account_and_folders();
                        break;
                    }
                    Ok(Err(err)) => {
                        store.qr_phase.set(QrLoginPhase::Failed {
                            message: format!("轮询出错：{err}"),
                        });
                        break;
                    }
                    Err(_) => break,
                }
            }
        });

        *self.qr_poll_task.borrow_mut() = Some(task);
    }

    pub fn logout(&self) {
        self.auth_generation
            .set(self.auth_generation.get().wrapping_add(1));
        self.folder_load_generation
            .set(self.folder_load_generation.get().wrapping_add(1));
        if let Some(prev) = self.qr_poll_task.borrow_mut().take() {
            prev.cancel();
        }
        if let Some(prev) = self.folder_sync_task.borrow_mut().take() {
            prev.cancel();
        }
        if let Some(prev) = self.folder_load_task.borrow_mut().take() {
            prev.cancel();
        }
        self.loading_folder.set(false);
        self.session.set(None);
        self.qr_phase.set(QrLoginPhase::Idle);
        self.folders
            .update(|list| list.retain(|f| f.source == FolderSource::Imported));
        let client = self.client.clone();
        self.spawn_store(async move {
            let _ = background(async move {
                client.set_session(None).await;
            })
            .await;
        });
        self.status_message.set("已退出 B站登录".into());
        self.persist();
    }

    /// Refreshes favorite folders created by the logged-in Bilibili user.
    pub fn refresh_account_and_folders(&self) {
        let Some(sess) = self.session.get_untracked() else {
            self.status_message
                .set("请先登录 B站，或直接输入公开收藏夹 ID".into());
            return;
        };

        if let Some(prev) = self.folder_sync_task.borrow_mut().take() {
            prev.cancel();
        }
        let auth_gen = self.auth_generation.get();
        let store = self.clone();
        self.loading_folder.set(true);
        self.status_message
            .set("正在同步我创建的收藏夹列表...".into());

        let task = self.spawn_store(async move {
            let client = store.client.clone();
            let res = background(async move {
                let mut mid = sess.mid;
                if mid == 0 {
                    let nav = client.fetch_nav().await?;
                    mid = nav.mid;
                }
                if mid == 0 {
                    return Err(ApmError::LoginRequired);
                }
                client.fetch_created_folders(mid).await
            })
            .await;

            if store.auth_generation.get() != auth_gen {
                return;
            }

            store.loading_folder.set(false);
            match res {
                Ok(Ok(remote_folders)) => {
                    let count = remote_folders.len();
                    let imported: Vec<FavFolder> = store
                        .folders
                        .get_untracked()
                        .into_iter()
                        .filter(|f| f.source == FolderSource::Imported)
                        .collect();
                    let mut merged = remote_folders;
                    for imp in imported {
                        if !merged.iter().any(|f| f.id == imp.id) {
                            merged.push(imp);
                        }
                    }
                    let first_id = store
                        .selected_folder_id
                        .get_untracked()
                        .filter(|id| merged.iter().any(|f| f.id == *id))
                        .or_else(|| merged.first().map(|f| f.id));

                    store.folders.set(merged);
                    store
                        .status_message
                        .set(format!("已同步 {count} 个我创建的收藏夹"));
                    store.persist();
                    if let Some(fid) = first_id {
                        store.select_folder(fid);
                    }
                }
                Ok(Err(err)) => {
                    store
                        .status_message
                        .set(format_apm_error("同步收藏夹失败", &err));
                }
                Err(err) => {
                    store.status_message.set(format!("同步任务异常：{err}"));
                }
            }
        });

        *self.folder_sync_task.borrow_mut() = Some(task);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_login_phase_exposes_cached_matrix_and_message() {
        assert!(!QrLoginPhase::Idle.is_visible());
        assert_eq!(QrLoginPhase::Idle.message(), "");
        assert!(QrLoginPhase::Idle.session().is_none());
        assert!(QrLoginPhase::Idle.matrix().is_none());

        let sess = QrCodeSession {
            url: "https://passport.bilibili.com/test".into(),
            qrcode_key: "abc123".into(),
        };
        let matrix = encode_qr(&sess.url).ok().map(Rc::new);
        let ready = QrLoginPhase::Ready {
            session: sess.clone(),
            matrix: matrix.clone(),
            message: "ready".into(),
        };
        assert!(ready.is_visible());
        assert_eq!(ready.message(), "ready");
        assert_eq!(ready.session(), Some(&sess));
        assert!(ready.matrix().is_some());
        assert!(Rc::ptr_eq(
            ready.matrix().as_ref().unwrap(),
            matrix.as_ref().unwrap()
        ));
    }
}
