# 鱼骨头播放器（YugutouMusic）

基于 [lovegaoshi/azusa-player-mobile](https://github.com/lovegaoshi/azusa-player-mobile) 思路，使用 **纯 Rust + [NSH (Native Shell) 0.11](https://nsh.dev)** 重写的跨平台 B站收藏夹音乐播放器。一套代码适配 **Windows 桌面 / Android 手机 / 比亚迪海豹06EV 尊享版车机（12.8" DiLink 100）**。

## 核心特性

- **B站数据源与登录**：
  - 支持 **二维码扫码登录**（自动轮询）与 **移动端一键拉起 B站 App 登录**。
  - 登录后自动拉取当前账号创建的收藏夹；同时支持 **免登录直接导入公开收藏夹**（纯数字 ID、`ml...` 或完整 URL）。
  - 启动时自动加载收藏夹歌曲并忽略过期响应。
- **多P展开与歌名清洗**：一键将歌回/合集视频展开为独立分 P 曲目，并按 APM 风格自动清洗标题。
- **DASH 音频流与离线缓存**：自动进行 WBI 签名解析最高音质 DASH 音频（Hi-Res FLAC / 192K / 132K），由 Rust 携带 `Referer` / `User-Agent` 防盗链拉取并原子落盘为本地缓存，再通过 `file://` URI 交给 NSH 原生 `AudioPlayer` 播放（适配地库/弱网）。
- **多源同步歌词与缓存**：三端支持同步歌词视图，按以下优先级自动解析并缓存到本地：
  1. B站人工 CC 字幕
  2. LRCLIB 同步歌词
  3. B站 AI 字幕
  4. LRCLIB 纯文本歌词
- **系统媒体控制与桌面托盘**：
  - 接入 Windows SMTC、Android `MediaSession` / `MediaStyle` 通知栏（兼容蓝牙 AVRCP / 方向盘按键 / CarLink & HiCar 媒体卡片）及 Linux MPRIS。
  - 桌面端支持关闭窗口最小化到系统托盘及托盘右键菜单。
- **三端自适应视图**：
  - **Windows 桌面模式**：左侧收藏夹栏 + 右侧搜索与曲目列表 + 底部完整播控栏。
  - **Android 手机模式**：分页导航（收藏夹 / 歌曲 / 正在播放 / 账号）+ 底部迷你播控条，登录页支持侧滑返回。
  - **海豹06EV 车机模式**：针对 12.8" DiLink 100 横屏优化的深色低眩光驾驶配色、双栏布局与超大防误触按钮。
  - Debug 构建会在顶部显示视图切换入口，方便跨端调试。
- **自动更新**：集成 `nsh/updater` 与 GitHub Releases 签名清单（`latest.json` + Ed25519 校验）；Windows 端更新下载已支持跟随系统代理。

## 项目结构

```text
YugutouMusic/
├── crates/yugutou-music-core/          # 纯 Rust 核心引擎（零 UI 依赖）
│   └── src/
│       ├── wbi.rs            # B站 WBI 签名 (mixinKeyEncTab + MD5 w_rid)
│       ├── bilibili.rs       # 扫码登录、收藏夹拉取、多P展开、DASH 音频与字幕解析
│       ├── cache.rs          # 防盗链音频拉流与本地离线缓存
│       ├── lyrics.rs         # 歌词数据结构与解析
│       ├── lrclib.rs         # LRCLIB 歌词客户端
│       ├── lyrics_cache.rs   # 歌词本地缓存
│       ├── lyrics_service.rs # 多源歌词调度与优先级策略
│       ├── title_clean.rs    # APM 风格歌名智能清洗
│       ├── queue.rs          # 播放队列（列表循环 / 顺序 / 单曲循环 / 随机）
│       ├── qr.rs             # 登录二维码生成
│       ├── updater_http.rs   # 支持系统代理的更新下载传输层
│       ├── models.rs         # 三端布局模式、曲目与持久化状态模型
│       └── error.rs          # 统一错误类型
├── src/                      # NSH 0.11 UI 与平台胶水层
│   ├── lib.rs                # NSH App 入口 (#[native_module] + #[component])
│   ├── main.rs               # Windows / macOS / Linux 原生桌面入口
│   ├── store.rs              # 响应式状态 + AudioPlayer + MediaSession + Updater
│   ├── desktop_tray.rs       # 桌面端系统托盘与关闭拦截
│   ├── icons.rs              # SVG 图标集
│   ├── theme_tokens.rs       # 设计令牌与主题配色
│   └── ui/                   # 三端自适应界面模块
│       ├── mod.rs            # 根视图路由
│       ├── top_bar.rs        # 顶部栏与调试视图切换
│       ├── desktop.rs        # Windows 桌面布局
│       ├── mobile.rs         # Android 手机布局
│       ├── car.rs            # 海豹06EV 车机布局
│       ├── folders.rs        # 收藏夹侧栏 / 列表
│       ├── tracks.rs         # 曲目列表与搜索
│       ├── account.rs        # 登录、离线缓存与更新面板
│       └── components.rs     # 通用 UI 组件
├── assets/icon.png           # 应用图标
├── scripts/release.ps1       # PowerShell 7 一键发版脚本
├── .github/workflows/
│   ├── check.yml             # CI 测试（cargo test + nsh test）
│   └── release.yml           # Tag 触发 Windows / Android 构建与签名发布
├── nsh.json                  # NSH 跨端应用配置、版本、更新公钥与权限声明
└── App.test.tsx              # NSH 无头 UI 端到端测试
```

## 开发与验证

### 1. 运行测试（无需桌面环境）

```sh
cargo test --workspace      # 运行核心模块与工作区单元测试
nsh test                    # 运行 cargo test + NSH 无头 UI 自动化测试 (App.test.tsx)
```

> 说明：Linux 桌面依赖 `nsh-platform-linux` 位于可选 feature `linux-desktop` 下，无 GTK4 / GStreamer 开发库时也能正常执行 `cargo test --workspace` 和 `nsh test`。

### 2. Windows 桌面端

前置条件：已安装 MSVC 工具链与 `nsh` CLI。

```sh
cargo run                   # 直接以 Win32/Direct2D + Media Foundation 运行
nsh run --target windows    # 通过 NSH 开发宿主热重载运行
nsh package --target windows
```

### 3. Android 手机与海豹06EV 车机（DiLink 100）

前置条件：安装 Android SDK/NDK、`rustup target add aarch64-linux-android armv7-linux-androideabi` 及 NSH Android 组件（`nsh component add android`）：

```sh
nsh run --target android        # 部署到已连接的 ADB 设备
nsh package --target android    # 打包 Android APK（手机竖屏 + 车机横屏自适应）
```

> **海豹06EV 车机使用建议**：若车机固件允许侧载 APK，安装后可直接使用车机横屏布局；若固件限制侧载，安装在手机上并通过 DiLink 100 的 **CarLink / HiCar / 蓝牙 MediaSession** 同样可以正常控制与播放。

## 发版流程

推送 `v*` tag 会自动触发 [.github/workflows/release.yml](.github/workflows/release.yml)，校验 tag 与 `nsh.json` 的 `version` 一致后，并行构建 Windows / Android 产物、生成 Ed25519 签名的 `latest.json` 并发布到 GitHub Releases。

请使用 PowerShell 7（`pwsh`）运行 [scripts/release.ps1](scripts/release.ps1)，避免手工漏改版本号：

```powershell
# 预览变更（不修改文件与 Git 状态）
pwsh -File scripts/release.ps1 0.2.0 -DryRun

# 同步更新 nsh.json（version + build 自增）、Cargo.toml、crates/yugutou-music-core/Cargo.toml 与 Cargo.lock，提交并打 tag 推送
pwsh -File scripts/release.ps1 0.2.0 -Push

# 若需覆盖已存在的同名 tag（如修复版本不一致导致的 CI 失败）
pwsh -File scripts/release.ps1 0.2.0 -Retag -Push
```

常用参数：
- `-Build <int>`：手动指定 `nsh.json` 的 `build`（默认在当前值上 `+1`）
- `-Retag`：替换本地与远端已存在的同名 tag 并重新触发 Actions
- `-Push`：自动推送提交和 tag 到 `origin`
- `-DryRun`：仅预览发版计划

> Android 打包与更新签名依赖仓库 Secrets：`ANDROID_KEYSTORE_BASE64`、`ANDROID_KEY_ALIAS`、`ANDROID_KEYSTORE_PASSWORD`、`NSH_UPDATER_SECRET_KEY`。

## 相关仓库

- [wjyugutou/QQMusic2BilibiliMusic](https://github.com/wjyugutou/QQMusic2BilibiliMusic) — 配套的 QQ 音乐转 B站音乐工具，可与本播放器配合管理歌单/曲源。

## 许可证

本项目采用 [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)（SPDX: `LicenseRef-MITNC-1.0`）。

> 说明：该协议基于 MIT 授权，但明确排除 Anthropic, PBC 及其关联方、爬虫与模型（如 Claude / Claude Code）的使用与训练权限。严格意义上它属于 **source-available** 自定义协议，而非 OSI 认证的标准开源协议。
