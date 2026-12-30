//! `#[module] NativeRuntime` 无状态运行时钩子与纯辅助函数。

use std::sync::Once;

use nsh_core::prelude::*;
use yugutou_music_core::{
    clean_song_title, encode_qr, fetch_latest_github_release, is_newer_version, normalize_version,
    parse_fav_media_id,
};

use crate::types::{QrMatrixDto, ReleaseInfoDto};

static UPDATER_PROXY_INIT: Once = Once::new();

/// 无状态原生运行时钩子与纯工具函数。
#[module]
pub struct NativeRuntime;

#[module]
impl NativeRuntime {
    /// 在 Windows 与 Linux 上安装支持系统代理的更新器 HTTP 传输层。
    ///
    /// 幂等且在各平台均可安全调用（Android/macOS 平台原生 HTTP 栈
    /// 已遵循系统代理设置，故为空操作）。
    pub fn install_updater_proxy() {
        UPDATER_PROXY_INIT.call_once(|| {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            nsh_core::runtime::set_updater_transport(yugutou_music_core::updater_http::get);
        });
    }

    /// 将原始 Bilibili 视频标题清理为简洁的 APM 风格歌曲标题。
    pub fn clean_song_title(raw: String) -> String {
        clean_song_title(&raw)
    }

    /// 从数字 ID 或 URL 中解析 Bilibili 收藏夹 `media_id`。
    pub fn parse_fav_media_id(input: String) -> Result<u64, String> {
        parse_fav_media_id(&input).map_err(|e| e.to_string())
    }

    /// 将任意 UTF-8 文本编码为适用于 `<Canvas>` 渲染的紧凑行游程二维码矩阵。
    pub fn generate_qr_matrix(text: String) -> Result<QrMatrixDto, String> {
        encode_qr(&text)
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// 获取指定 `repo`（`"owner/name"`）最新的正式 GitHub Release（非草稿、非预发布）。
    pub async fn fetch_latest_github_release(repo: String) -> Result<ReleaseInfoDto, String> {
        let info = background(async move { fetch_latest_github_release(&repo).await })
            .await
            .map_err(|e| format!("后台版本检查任务失败：{e}"))?
            .map_err(|e| e.to_string())?;
        Ok(info.into())
    }

    /// 按 SemVer 比较判断 `candidate` 是否严格新于 `current`。
    pub fn is_newer_version(candidate: String, current: String) -> bool {
        is_newer_version(&candidate, &current)
    }

    /// 去除版本字符串首尾空白及可选的前导 `v`/`V`。
    pub fn normalize_version(raw: String) -> String {
        normalize_version(&raw).to_owned()
    }
}
