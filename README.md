# 鱼骨头播放器（YugutouMusic）

基于 [lovegaoshi/azusa-player-mobile](https://github.com/lovegaoshi/azusa-player-mobile) 思路，使用 **[NSH (Native Shell) 0.11](https://nsh.dev) Mixed 混合架构（TSX UI + Rust 原生核心引擎）** 构建的跨平台 B站收藏夹音乐播放器。一套代码适配 **Windows 桌面 / Android 手机 / 比亚迪海豹06EV 尊享版车机（12.8" DiLink 100）**。

## 核心特性

- **双主题 Cyber-HUD 视觉系统**：内置 **Tactical Dark（深色版）** 与 **Daylight Light（浅色版）** 两套设计令牌，设置页支持 **跟随系统 / 深色 / 浅色** 三态实时切换与持久化（老用户升级默认保持深色，零首帧闪白）。
- **B站数据源与登录**：
  - 支持 **二维码扫码登录**（`<Canvas>` 行段矩阵绘制 + 自动轮询）与 **移动端一键拉起 B站 App 登录**。
  - 登录后自动拉取当前账号创建的收藏夹；同时支持 **免登录直接导入公开收藏夹**（纯数字 ID、`ml...` 或完整 URL）。
  - 渐进式分页加载收藏夹歌曲，首屏即播，自动过滤失效视频。
- **多P展开与歌名清洗**：一键将歌回/合集视频展开为独立分 P 曲目，并按 APM 风格自动清洗标题。
- **DASH 音频流与离线缓存**：由 Rust 核心引擎执行 WBI 签名、防盗链拉流与原子落盘，通过本地 `file://` URI 交给 NSH 原生 `AudioPlayer` 播放（适配地库/弱网）。
- **多源同步歌词与缓存**：按 B站人工 CC 字幕 → LRCLIB 同步歌词 → B站 AI 字幕 → LRCLIB 纯文本优先级解析并缓存，支持毫秒二分高亮与点击跳转。
- **系统媒体控制与桌面托盘**：
  - 接入 Windows SMTC、Android `MediaSession` / `MediaStyle` 通知栏（兼容蓝牙 AVRCP / CarLink & HiCar）及 Linux MPRIS。
  - Windows 桌面支持无边框拖拽标题栏、关闭最小化到系统托盘与 SVG 模板托盘菜单。
- **三端自适应视图**：
  - **Windows 桌面模式**：左收藏夹栏 + 中虚拟滚动曲目表 + 右实时歌词栏 + 84px 底部全局播控栏。
  - **Android 手机模式**：横向收藏夹胶囊 + 毛玻璃抽屉 + 悬浮迷你播控 + 全屏 `<Sheet>` 播放/歌词 + `BackHandler` 返回拦截。
  - **海豹06EV 车机模式**：双主题驾驶 HUD、≥64px 超大触控按钮、32px 底部安全区、零输入框、零循环动画。
- **双轨自动更新（`.nshpkg` OTA + 原生壳）**：集成 `nsh/updater`，支持同版本升 `build` 的轻量 `.nshpkg` 签名增量热更新，以及原生壳/APK 完整升级；Windows/Linux 更新下载支持跟随系统代理。

## 项目结构

```text
YugutouMusic/
├── Cargo.toml                         # 纯 Cargo virtual workspace
├── nsh.json                           # NSH 0.11 mixed 配置、双主题外观、更新与 OTA 根公钥
├── App.tsx                            # TSX 应用根入口（代理注入 + 零闪烁水合 + 无边框窗口）
├── App.test.tsx                       # NSH 无头 UI 端到端回归测试
├── ui/                                # TSX UI 与响应式状态层（单文件 <= 500 行）
│   ├── theme/                         # 双主题令牌、三端布局指标、格式化、Canvas/Path2D 图标
│   ├── store/                         # Signals 状态机、PlayQueue、AudioPlayer、串行双轨更新器
│   ├── desktop/                       # Windows 三栏工作台与系统托盘
│   ├── car/                           # 海豹06EV 12.8" 驾驶 HUD
│   ├── mobile/                        # Android 竖屏与全屏 Sheet
│   └── components/                    # 顶部栏、收藏夹、虚拟列表、歌词、设置与更新卡片
├── ext/yugutou-music-native/          # Rust nshm 原生桥接层（独立 ABI semver + nsh-api 基线）
├── crates/yugutou-music-core/         # 纯 Rust 核心引擎（零 NSH 依赖、零默认 tokio/rt）
├── scripts/release.ps1                # PowerShell 7 双轨发版脚本（全量壳 / -OtaOnly）
└── .github/workflows/                 # check.yml（Clippy/Test/Check/Compat）与 release.yml
```

## 开发与验证

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p yugutou-music-core --no-default-features
cargo test --workspace
nsh check
nsh compat check --baseline ext/yugutou-music-native ext/yugutou-music-native
nsh test
```

### 运行与打包

```sh
nsh run --target windows        # Windows 桌面热重载运行
nsh package --target windows    # 打包 Windows 安装包
nsh run --target android        # 部署到已连接的 Android / 车机设备
nsh package --target android    # 打包 Android APK
```

## 双轨发版与 OTA 热更新

推送 tag 会触发 [.github/workflows/release.yml](.github/workflows/release.yml)：

1. **全量壳 + `.nshpkg` 发版**（改了 Rust 核心、原生桥接或权限）：
   ```powershell
   pwsh -File scripts/release.ps1 1.3.0 -DryRun
   pwsh -File scripts/release.ps1 1.3.0 -Push
   ```
   推送 `v1.3.0`，并行构建 Windows zip + Android APKs + 签名 `.nshpkg` + `latest.json` 并发布 GitHub Release。

2. **纯 TSX OTA 热更新发版**（仅改了 `App.tsx` / `ui/`）：
   ```powershell
   pwsh -File scripts/release.ps1 -OtaOnly -DryRun
   pwsh -File scripts/release.ps1 -OtaOnly -Push
   ```
   保持 `nsh.json` 的 `version` 与 `ext/yugutou-music-native` ABI 版本不变、仅递增 `build` 并打 `ota/vX.Y.Z-b<BUILD>` tag；CI 校验 `nsh compat check --baseline` 零 ABI 变化后，生成新版 `.nshpkg` 与 zstd 差分补丁并原子更新当前 Release 的 `latest.json`。

### GitHub Secrets 与密钥托管

- 既有 Secrets：`ANDROID_KEYSTORE_BASE64`、`ANDROID_KEY_ALIAS`、`ANDROID_KEYSTORE_PASSWORD`、`NSH_UPDATER_SECRET_KEY`。
- 新增 OTA Secrets：
  - `NSH_PACKAGE_RELEASE_KEY`：填入本地 `keys/pkg-release.secret` 内容。
  - `NSH_PACKAGE_RELEASE_CERT`：填入本地 `keys/pkg-release.cert` 内容（2 年期可轮换发布证书）。
- **离线备份**：请妥善离线备份本地 `keys/pkg-root.secret`（切勿上传 CI 或提交至 Git），证书到期或轮换时使用该根密钥重新 `nsh certify` 即可无感续签。

## 相关仓库

- [wjyugutou/QQMusic2BilibiliMusic](https://github.com/wjyugutou/QQMusic2BilibiliMusic) — 配套的 QQ 音乐转 B站音乐工具。

## 许可证

本项目采用 [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)（SPDX: `LicenseRef-MITNC-1.0`）。
