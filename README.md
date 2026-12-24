# APM Rust — 跨平台三端 B站收藏夹音乐播放器

基于 [lovegaoshi/azusa-player-mobile](https://github.com/lovegaoshi/azusa-player-mobile) 思路，使用 **纯 Rust + [NSH (Native Shell) 0.11](https://nsh.dev)** 重写的个人跨平台 B站收藏夹音乐播放器，一套代码适配 **Windows 桌面 / Android 手机 / 比亚迪海豹06EV 尊享版车机（12.8" DiLink 100）**。

## 架构概览

```text
YugutouMusic/
├── crates/apm-core/   # 纯 Rust 核心引擎（无 UI 依赖）
│   ├── wbi.rs         # B站 WBI 签名 (mixinKeyEncTab + MD5 w_rid)
│   ├── bilibili.rs    # 扫码登录、Cookie 登录、收藏夹/订阅拉取、多P展开、DASH 音频流解析
│   ├── cache.rs       # 防盗链音频拉流与本地离线缓存 (file:// URI，适配地库/弱网)
│   ├── title_clean.rs # APM 风格歌名智能清洗
│   ├── queue.rs       # 播放队列（列表循环 / 顺序 / 单曲循环 / 随机）
│   └── models.rs      # 三端自适应模式、持久化状态与脱敏多端配置同步
├── src/
│   ├── store.rs       # NSH 响应式状态 + AudioPlayer + MediaSession + Storage
│   ├── ui.rs          # 三端自适应 UI（桌面 / 手机 / 海豹06EV 车机大触控驾驶模式）
│   ├── lib.rs         # NSH App 入口 (#[native_module] + #[component])
│   └── main.rs        # Windows / macOS / Linux 原生桌面入口
├── nsh.json           # NSH 跨端应用配置与权限声明 (audio / mediaSession / network / fs)
└── App.test.tsx       # NSH 无头 UI 自动化测试
```

## 已实现的核心能力

- **B站数据源**：支持 B站二维码登录（自动轮询）、浏览器 Cookie / `SESSDATA` 登录，以及**免登录直接导入公开收藏夹**（支持纯数字 ID、`ml...` 或收藏夹完整 URL）。
- **多P分集展开**：支持一键将歌回/合集视频展开为多个独立分 P 曲目。
- **音频流与防盗链缓存**：自动 WBI 签名解析最高音质 DASH 音频（Hi-Res FLAC / 192K / 132K），由 Rust 带 `Referer` / `User-Agent` 拉取并原子落盘缓存，再交由 NSH 原生 `AudioPlayer` 播放。
- **系统媒体控制 (`MediaSession`)**：已接入 Windows SMTC、Android `MediaSession` / `MediaStyle` 通知栏（支持蓝牙 AVRCP / 方向盘播放暂停 / CarLink & HiCar 媒体卡片）及 Linux MPRIS。
- **三端自适应视图**（支持自动识别与顶部一键手动切换）：
  - **Windows 桌面模式**：左侧收藏夹栏 + 右侧搜索与曲目列表 + 底部完整播控栏。
  - **Android 手机模式**：顶部四分页（收藏夹 / 歌曲 / 正在播放 / 账号）+ 底部迷你播控条。
  - **海豹06EV 车机模式**：针对 12.8" DiLink 100 横屏优化的深色低眩光驾驶配色、双栏布局与超大防误触按钮。

## 验证与运行命令

### 1. 运行测试（无需桌面环境即可验证）

```sh
cargo test -p apm-core      # 运行核心模块单元测试（WBI、收藏夹解析、队列、缓存、歌名清洗）
nsh test                    # 运行 cargo test + NSH 无头 UI 端到端测试 (App.test.tsx)
```

### 2. Windows 桌面端运行与打包

在 Windows 原生环境下（已安装 MSVC 工具链与 `nsh`）：

```sh
cargo run                   # 直接以 Win32/Direct2D + Media Foundation 运行
nsh run --target windows    # 通过 NSH 开发宿主热重载运行
nsh package --target windows
```

### 3. Android 手机 & 海豹06EV 车机（DiLink 100）构建与打包

前置条件：安装 Android SDK/NDK、`rustup target add aarch64-linux-android` 及 NSH Android 运行时（`nsh component add android`）：

```sh
nsh run --target android        # 运行到已连接的手机或车机 ADB 设备
nsh package --target android    # 打包 Android APK（手机竖屏 + 车机横屏自适应）
```

> **海豹06EV 车机使用建议**：若车机固件允许侧载 APK，可直接安装后在顶部切换到「海豹06EV 车机模式」；若固件收紧了侧载权限，安装在安卓手机上并通过 DiLink 100 的 **CarLink / HiCar / 蓝牙 MediaSession** 即可无缝控制与播放。

## 相关仓库

- [wjyugutou/QQMusic2BilibiliMusic](https://github.com/wjyugutou/QQMusic2BilibiliMusic) — 配套的 QQ 音乐转 B站音乐相关仓库，可与本播放器配合管理歌单/曲源。

## 许可证

本项目采用 [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)（SPDX: `LicenseRef-MITNC-1.0`）。

> 说明：该协议基于 MIT 授权，但明确排除 Anthropic, PBC 及其关联方、爬虫与模型（如 Claude / Claude Code）的使用与训练权限。严格意义上它属于 **source-available** 自定义协议，而非 OSI 认证的标准开源协议。
