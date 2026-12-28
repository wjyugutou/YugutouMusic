# APM Rust — 项目约定

- **架构**：Cargo workspace 结构，包含 `crates/yugutou-music-core`（纯 Rust，零 UI 依赖）和根目录的 `YugutouMusic`（纯 Rust NSH 0.11 UI）。
- **目标平台**：Windows 桌面端（`nsh-platform-windows`，启用 `media` 特性）、Android 手机端及比亚迪海豹 06 EV 12.8 寸 DiLink 100 车机端（`nsh package --target android`）。
- **Linux WSL 无头测试**：保持 `nsh-platform-linux` 作为可选依赖并放在 `linux-desktop` Cargo feature 下，使 `cargo test --workspace` 和 `nsh test` 在未安装 GTK4 开发库的情况下也能正常执行。
- **音频与防盗链**：始终通过 `yugutou_music_core::AudioCache`（会设置 `Referer: https://www.bilibili.com/` 和 `User-Agent`）下载/缓存 B站 DASH 音频流，再将本地 `file://` URI 传给 `nsh_core::prelude::audio_player`。
- **媒体控制**：在播放状态切换时保持 `set_media_metadata`、`set_media_playback_state` 和 `set_media_action_handler` 同步更新，以兼容 Windows SMTC 及 Android/车机 `MediaSession`。
- **计划目录**：编写或更新实现计划时，除了保留对话 Artifact（以便继续使用界面审阅与审批按钮）外，同时将一份副本保存/同步到本仓库的 `docs/plans/` 目录（例如 `docs/plans/YYYY-MM-DD-<topic>.md`）。

## 架构护栏与开发红线

- **`yugutou-music-core` 零 UI 纯净度**：禁止向 `crates/yugutou-music-core` 放入 UI 布局、中文展示文案、应用配置或 NSH 平台胶水（`updater_http` 等可选能力必须隔离在非默认 Cargo feature 下，禁止默认开启 `tokio/rt`）；内部子模块默认 `pub(crate)`，仅经 `lib.rs` 导出干净的领域门面，不外泄外部原始 JSON DTO。
- **单一事实与状态机**：当前浏览歌单（`tracks`）与生效播放队列（`queue`）严格分离；多阶段生命周期（播放、登录、下载等）优先使用单一 `enum` 状态机（如 `PlaybackPhase`、`QrLoginPhase`）配合单一副作用出口，禁止散落多个 `bool`/`Option` 组合；视图层瞬态归入 `store::UiState`，业务状态仅通过命令方法变更。
- **异步取消与异常安全**：所有异步网络/落盘任务必须绑定 `Spawned` 取消或 `generation` 代数校验，防止切歌/切收藏夹/退出登录时旧结果回写覆盖；大文件下载严禁使用全局总超时（改用建连超时 + chunk 空闲超时）、临时文件使用随机后缀 + Drop 清理；禁止吞掉网络错误后继续写入缓存或负缓存标记（如 `.none`）。
- **渲染热路径零阻塞**：UI 渲染闭包（`each`、`text(move || ...)`、`canvas`、`effect`）内禁止同步磁盘 I/O（如 `std::fs::metadata`）与整表 `Signal::get()` 深拷贝；高频共享数据优先使用 `Rc<T>`、`.with(...)` 或仅在值跳变时更新的派生信号（如 `active_lyric_index`、`has_tracks`），滑块拖动类高频事件延迟到 `on_change_end` 落盘。
- **跨端收敛与微审节奏**：三端尺寸与密度统一收口至 `src/layout.rs`（`ResolvedLayout` / `LayoutMetrics`），同类跨端交互出现第二次复制或单文件膨胀超过 ~500 行时优先抽取/拆分；新功能补充断网/截断与并发/乱序两类异常单测，避免破坏 `App.test.tsx` 文案锚点。
