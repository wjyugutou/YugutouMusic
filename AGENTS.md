# APM Rust — 项目约定

- **架构**：Cargo workspace 结构，包含 `crates/apm-core`（纯 Rust，零 UI 依赖）和根目录的 `YugutouMusic`（纯 Rust NSH 0.11 UI）。
- **目标平台**：Windows 桌面端（`nsh-platform-windows`，启用 `media` 特性）、Android 手机端及比亚迪海豹 06 EV 12.8 寸 DiLink 100 车机端（`nsh package --target android`）。
- **Linux WSL 无头测试**：保持 `nsh-platform-linux` 作为可选依赖并放在 `linux-desktop` Cargo feature 下，使 `cargo test --workspace` 和 `nsh test` 在未安装 GTK4 开发库的情况下也能正常执行。
- **音频与防盗链**：始终通过 `apm_core::AudioCache`（会设置 `Referer: https://www.bilibili.com/` 和 `User-Agent`）下载/缓存 B站 DASH 音频流，再将本地 `file://` URI 传给 `nsh_core::prelude::audio_player`。
- **媒体控制**：在播放状态切换时保持 `set_media_metadata`、`set_media_playback_state` 和 `set_media_action_handler` 同步更新，以兼容 Windows SMTC 及 Android/车机 `MediaSession`。
- **计划目录**：编写或更新实现计划时，除了保留对话 Artifact（以便继续使用界面审阅与审批按钮）外，同时将一份副本保存/同步到本仓库的 `docs/plans/` 目录（例如 `docs/plans/YYYY-MM-DD-<topic>.md`）。
