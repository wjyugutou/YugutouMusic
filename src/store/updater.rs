use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use apm_core::{ReleaseAsset, ReleaseInfo, fetch_latest_github_release, is_newer_version};
use nsh_core::prelude::*;
use nsh_core::runtime::{UpdatePrompt, UpdatePromptOptions, prompt_for_update};

use super::{AppStore, GITHUB_REPO, RELEASES_URL};
use crate::format::format_bytes;

/// Minimum interval between reactive download progress signal updates to keep UI hot paths smooth.
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(80);

/// Metadata for a detected newer release rendered inside the Cyber-HUD updater card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAvailableInfo {
    pub version: String,
    pub published_date: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub notes_lines: Vec<String>,
    pub download_url: String,
    pub can_install_in_app: bool,
}

/// Live download telemetry for an in-progress update package transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateDownloadProgress {
    pub version: String,
    pub asset_name: String,
    pub received: u64,
    pub total: Option<u64>,
    pub speed_bytes_per_sec: Option<u64>,
}

impl UpdateDownloadProgress {
    pub fn percent(&self) -> f32 {
        match self.total {
            Some(total) if total > 0 => ((self.received as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32,
            _ => 0.0,
        }
    }
}

/// Metadata for a verified update package ready to install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateReadyInfo {
    pub version: String,
}

/// Single state machine driving the inline Cyber-HUD updater panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdaterPhase {
    Idle,
    Checking,
    Available(UpdateAvailableInfo),
    Downloading(UpdateDownloadProgress),
    ReadyToInstall(UpdateReadyInfo),
    UpToDate,
    Error(String),
}

impl UpdaterPhase {
    pub const fn is_panel_visible(&self) -> bool {
        !matches!(self, Self::Idle)
    }

    pub const fn is_busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Downloading(_))
    }

    pub const fn has_actionable_update(&self) -> bool {
        matches!(self, Self::Available(_) | Self::ReadyToInstall(_))
    }
}

/// Parses Markdown release notes into clean display lines (up to `max_lines`).
pub(crate) fn parse_release_notes_lines(raw: &str, max_lines: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("<!--") || trimmed.starts_with("---") {
            continue;
        }
        let cleaned = trimmed
            .trim_start_matches('#')
            .trim()
            .trim_start_matches("- ")
            .trim_start_matches("* ")
            .trim_start_matches("• ")
            .trim();
        if cleaned.is_empty() {
            continue;
        }
        out.push(cleaned.to_owned());
        if out.len() >= max_lines {
            break;
        }
    }
    out
}

/// Picks the most relevant release asset for the current OS target.
pub(crate) fn pick_platform_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    let preferred_exts: &[&str] = if cfg!(target_os = "windows") {
        &[".exe", ".msi", ".zip"]
    } else if cfg!(target_os = "android") {
        &[".apk"]
    } else if cfg!(target_os = "macos") {
        &[".dmg", ".pkg", ".zip"]
    } else {
        &[".AppImage", ".deb", ".tar.gz", ".zip"]
    };

    for ext in preferred_exts {
        if let Some(asset) = assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with(&ext.to_ascii_lowercase()))
        {
            return Some(asset);
        }
    }
    assets.first()
}

fn normalize_display_version(raw: &str) -> String {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
        .to_owned()
}

fn build_available_info(
    prompt: Option<&UpdatePrompt>,
    release: Option<&ReleaseInfo>,
) -> UpdateAvailableInfo {
    let matched_asset = release.and_then(|r| pick_platform_asset(&r.assets));
    let version = prompt
        .map(|p| normalize_display_version(&p.version))
        .filter(|v| !v.is_empty())
        .or_else(|| release.map(|r| r.version.clone()))
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());

    let raw_notes = prompt
        .and_then(|p| p.notes.as_deref())
        .filter(|n| !n.trim().is_empty())
        .or_else(|| release.map(|r| r.body.as_str()).filter(|b| !b.trim().is_empty()));

    let notes_lines = raw_notes
        .map(|n| parse_release_notes_lines(n, 6))
        .unwrap_or_default();

    let download_url = matched_asset
        .map(|a| a.download_url.clone())
        .or_else(|| release.map(|r| r.html_url.clone()).filter(|u| !u.is_empty()))
        .unwrap_or_else(|| RELEASES_URL.to_owned());

    UpdateAvailableInfo {
        version,
        published_date: release.and_then(|r| r.published_date.clone()),
        asset_name: matched_asset.map(|a| a.name.clone()),
        asset_size: matched_asset.map(|a| a.size).filter(|s| *s > 0),
        notes_lines,
        download_url,
        can_install_in_app: prompt.is_some_and(|p| p.can_install),
    }
}

impl AppStore {
    /// Handles an `nsh/updater` prompt intercepted via `set_update_presenter`
    /// so packaged desktop builds render the Cyber-HUD inline updater instead of
    /// opening a separate default popup window.
    pub(super) fn on_nsh_update_prompt(&self, prompt: UpdatePrompt) {
        let info = build_available_info(Some(&prompt), None);
        let version = info.version.clone();
        *self.updater_prompt.borrow_mut() = Some(prompt);
        self.updater_last_checked.set(Some("刚刚".into()));
        self.updater_phase.set(UpdaterPhase::Available(info));
        self.status_message
            .set(format!("发现新版本 v{version}，可在设置页查看并更新"));
    }

    /// Checks GitHub Releases and `nsh/updater` for a newer version.
    pub fn check_for_updates(&self) {
        if self.updater_phase.with_untracked(|p| p.is_busy()) {
            return;
        }
        if let Some(prev) = self.updater_task.borrow_mut().take() {
            prev.cancel();
        }
        let upd_gen = self.updater_generation.get().wrapping_add(1);
        self.updater_generation.set(upd_gen);
        *self.updater_prompt.borrow_mut() = None;

        self.updater_phase.set(UpdaterPhase::Checking);
        self.status_message
            .set("正在连接 GitHub Releases 检索最新版本...".into());

        let lang = locale().as_str().to_owned();
        let store = self.clone();

        let task = self.spawn_store(async move {
            // 1. Quietly query `nsh/updater` on desktop so packaged builds populate `updater_prompt`
            //    via `set_update_presenter` without spawning native English alert dialogs.
            if is_desktop() {
                prompt_for_update(UpdatePromptOptions::default().quiet(true).locale(lang)).await;
                if store.updater_generation.get() != upd_gen {
                    return;
                }
            }

            // 2. Query GitHub Releases metadata for accurate version status, release notes,
            //    publication date, and installer size across both packaged and dev runs.
            let gh_res = background(async { fetch_latest_github_release(GITHUB_REPO).await }).await;
            if store.updater_generation.get() != upd_gen {
                return;
            }

            let release = match gh_res {
                Ok(Ok(info)) => Some(info),
                Ok(Err(err)) => {
                    if let Some(prompt) = store.updater_prompt.borrow().clone() {
                        let info = build_available_info(Some(&prompt), None);
                        let ver = info.version.clone();
                        store.updater_last_checked.set(Some("刚刚".into()));
                        store.updater_phase.set(UpdaterPhase::Available(info));
                        store
                            .status_message
                            .set(format!("发现新版本 v{ver}，可立即下载并更新"));
                    } else {
                        let msg = format!("无法连接 GitHub Releases：{err}");
                        store.updater_last_checked.set(Some("刚刚".into()));
                        store.updater_phase.set(UpdaterPhase::Error(msg.clone()));
                        store.status_message.set(msg);
                    }
                    return;
                }
                Err(err) => {
                    let msg = format!("更新检查任务异常：{err}");
                    store.updater_last_checked.set(Some("刚刚".into()));
                    store.updater_phase.set(UpdaterPhase::Error(msg.clone()));
                    store.status_message.set(msg);
                    return;
                }
            };

            store.updater_last_checked.set(Some("刚刚".into()));
            let prompt_opt = store.updater_prompt.borrow().clone();
            if let Some(prompt) = prompt_opt.as_ref() {
                let info = build_available_info(Some(prompt), release.as_ref());
                let ver = info.version.clone();
                store.updater_phase.set(UpdaterPhase::Available(info));
                store
                    .status_message
                    .set(format!("发现新版本 v{ver}，可立即下载并更新"));
                return;
            }

            if let Some(rel) = release.as_ref() {
                if is_newer_version(env!("CARGO_PKG_VERSION"), &rel.version) {
                    let info = build_available_info(None, Some(rel));
                    let ver = info.version.clone();
                    store.updater_phase.set(UpdaterPhase::Available(info));
                    store
                        .status_message
                        .set(format!("发现新版本 v{ver}，可前往下载更新"));
                } else {
                    store.updater_phase.set(UpdaterPhase::UpToDate);
                    store.status_message.set(format!(
                        "当前已是最新版本 (v{})",
                        env!("CARGO_PKG_VERSION")
                    ));
                }
            }
        });

        *self.updater_task.borrow_mut() = Some(task);
    }

    /// Downloads the detected update via `nsh/updater`, or opens the release download URL when
    /// running outside a self-updatable package.
    pub fn download_available_update(&self) {
        let info = match self.updater_phase.get_untracked() {
            UpdaterPhase::Available(info) => info,
            _ => return,
        };

        let prompt = self.updater_prompt.borrow().clone();
        if let Some(prompt) = prompt.filter(|p| p.can_install) {
            if let Some(prev) = self.updater_task.borrow_mut().take() {
                prev.cancel();
            }
            let upd_gen = self.updater_generation.get().wrapping_add(1);
            self.updater_generation.set(upd_gen);

            let version = info.version.clone();
            let asset_name = info
                .asset_name
                .clone()
                .unwrap_or_else(|| format!("YugutouMusic-v{version}"));
            let initial_total = info.asset_size;

            self.updater_phase
                .set(UpdaterPhase::Downloading(UpdateDownloadProgress {
                    version: version.clone(),
                    asset_name: asset_name.clone(),
                    received: 0,
                    total: initial_total,
                    speed_bytes_per_sec: None,
                }));
            self.status_message
                .set(format!("正在下载 v{version} 更新包..."));

            let store = self.clone();
            let task = self.spawn_store(async move {
                let started_at = Instant::now();
                let last_emit = Rc::new(Cell::new(Instant::now() - PROGRESS_EMIT_INTERVAL));
                let s_prog = store.clone();
                let ver_prog = version.clone();
                let asset_prog = asset_name.clone();
                let last_emit_cb = last_emit.clone();

                let res = prompt
                    .download(move |received, total| {
                        if s_prog.updater_generation.get() != upd_gen {
                            return;
                        }
                        let effective_total = total.or(initial_total);
                        let now = Instant::now();
                        let is_complete = effective_total.is_some_and(|t| received >= t);
                        if !is_complete
                            && now.duration_since(last_emit_cb.get()) < PROGRESS_EMIT_INTERVAL
                        {
                            return;
                        }
                        last_emit_cb.set(now);

                        let elapsed_secs = now.duration_since(started_at).as_secs_f64();
                        let speed = if elapsed_secs > 0.15 {
                            Some((received as f64 / elapsed_secs) as u64)
                        } else {
                            None
                        };
                        s_prog
                            .updater_phase
                            .set(UpdaterPhase::Downloading(UpdateDownloadProgress {
                                version: ver_prog.clone(),
                                asset_name: asset_prog.clone(),
                                received,
                                total: effective_total,
                                speed_bytes_per_sec: speed,
                            }));
                    })
                    .await;

                if store.updater_generation.get() != upd_gen {
                    return;
                }

                match res {
                    Ok(()) => {
                        store
                            .updater_phase
                            .set(UpdaterPhase::ReadyToInstall(UpdateReadyInfo {
                                version: version.clone(),
                            }));
                        store
                            .status_message
                            .set(format!("v{version} 更新包下载完成且校验通过"));
                    }
                    Err(err) => {
                        let msg = format!("下载更新包失败：{err}");
                        store.updater_phase.set(UpdaterPhase::Error(msg.clone()));
                        store.status_message.set(msg);
                    }
                }
            });

            *self.updater_task.borrow_mut() = Some(task);
            return;
        }

        // On Android packaged builds without desktop presenter, let `nsh/updater` handle APK install
        // if configured; otherwise open the matched installer or GitHub Releases page directly.
        if cfg!(target_os = "android") {
            let lang = locale().as_str().to_owned();
            let fallback_url = info.download_url.clone();
            let store = self.clone();
            self.spawn_store(async move {
                prompt_for_update(UpdatePromptOptions::default().quiet(false).locale(lang)).await;
                let _ = open_url(fallback_url).await;
                store
                    .status_message
                    .set("已触发 Android 更新流程 / 打开发布下载页".into());
            });
            return;
        }

        let url = info.download_url;
        let version = info.version;
        let _ = open_url(url);
        self.status_message
            .set(format!("已在浏览器打开 v{version} 安装包下载页"));
    }

    /// Installs the verified update package and restarts the application.
    pub fn install_and_restart_update(&self) {
        let Some(prompt) = self.updater_prompt.borrow().clone() else {
            self.open_releases_page();
            return;
        };
        let version = match self.updater_phase.get_untracked() {
            UpdaterPhase::ReadyToInstall(info) => info.version,
            _ => String::new(),
        };
        self.status_message
            .set(format!("正在重启应用并安装 v{version}..."));

        let store = self.clone();
        self.spawn_store(async move {
            if let Err(err) = prompt.install_and_restart().await {
                let msg = format!("启动更新安装失败：{err}");
                store.updater_phase.set(UpdaterPhase::Error(msg.clone()));
                store.status_message.set(msg);
            }
        });
    }

    /// Schedules the verified update package to install when the app exits.
    pub fn install_update_on_quit(&self) {
        let Some(prompt) = self.updater_prompt.borrow().clone() else {
            self.updater_phase.set(UpdaterPhase::Idle);
            return;
        };
        let store = self.clone();
        self.spawn_store(async move {
            match prompt.install_on_quit().await {
                Ok(()) => {
                    store.updater_phase.set(UpdaterPhase::Idle);
                    store
                        .status_message
                        .set("已保留更新包，将在下次退出应用时自动安装".into());
                }
                Err(err) => {
                    let msg = format!("排期退出安装失败：{err}");
                    store.updater_phase.set(UpdaterPhase::Error(msg.clone()));
                    store.status_message.set(msg);
                }
            }
        });
    }

    /// Dismisses the available update notice and persists the skipped version in `nsh/updater`.
    pub fn skip_available_update(&self) {
        let version = match self.updater_phase.get_untracked() {
            UpdaterPhase::Available(info) => info.version,
            _ => String::new(),
        };
        if let Some(prompt) = self.updater_prompt.borrow_mut().take() {
            prompt.skip();
        }
        self.updater_phase.set(UpdaterPhase::Idle);
        if version.is_empty() {
            self.status_message.set("已忽略本次更新提示".into());
        } else {
            self.status_message
                .set(format!("已忽略 v{version} 更新提示"));
        }
    }

    /// Formats a compact byte transfer summary for the download progress footer.
    pub fn format_download_bytes(received: u64, total: Option<u64>) -> String {
        match total {
            Some(t) if t > 0 => format!("{} / {}", format_bytes(received), format_bytes(t)),
            _ => format!("已下载 {}", format_bytes(received)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_markdown_release_notes_cleanly() {
        let md = "## Highlights\n\n- 新增车机大字歌词视图\n* 优化 B站音频解析\n<!-- comment -->\n• 修复长句截断\n";
        let lines = parse_release_notes_lines(md, 6);
        assert_eq!(
            lines,
            vec![
                "Highlights",
                "新增车机大字歌词视图",
                "优化 B站音频解析",
                "修复长句截断",
            ]
        );
    }

    #[test]
    fn download_progress_percent_clamps_safely() {
        let p = UpdateDownloadProgress {
            version: "0.4.0".into(),
            asset_name: "setup.exe".into(),
            received: 50,
            total: Some(100),
            speed_bytes_per_sec: Some(1024),
        };
        assert_eq!(p.percent(), 50.0);

        let unknown = UpdateDownloadProgress {
            total: None,
            ..p
        };
        assert_eq!(unknown.percent(), 0.0);
    }

    #[test]
    fn picks_best_asset_for_platform() {
        let assets = vec![
            ReleaseAsset {
                name: "YugutouMusic-v0.4.0.apk".into(),
                size: 20_000_000,
                download_url: "https://example.com/app.apk".into(),
            },
            ReleaseAsset {
                name: "YugutouMusic-Setup-v0.4.0.exe".into(),
                size: 40_000_000,
                download_url: "https://example.com/setup.exe".into(),
            },
        ];
        let picked = pick_platform_asset(&assets).unwrap();
        if cfg!(target_os = "windows") {
            assert!(picked.name.ends_with(".exe"));
        } else if cfg!(target_os = "android") {
            assert!(picked.name.ends_with(".apk"));
        } else {
            assert!(!picked.name.is_empty());
        }
    }
}
