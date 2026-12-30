# YugutouMusic 迁移至 NSH 0.11 Mixed（TSX UI + Rust 核心）、双主题系统与 `.nshpkg` OTA 热更新实施方案

> **目标**：将当前 Pure Rust NSH 0.11 应用迁移为 **NSH `mixed` 混合架构（TSX 绘制三端 UI 与状态编排 + Rust 保留核心引擎与 `nshm` 桥接）**，同步落地 **Stitch `12619501898528857183` 深浅双套 Cyber-HUD 主题（设置页支持 浅色 / 深色 / 跟随系统 切换）**、**`.nshpkg` 签名 OTA 线上热更新**与统一 `nsh run` 开发工作流。
>
> **已确认决策**：
> 1. **开启 `.nshpkg` 线上 OTA 热更新**（根密钥 + 可轮换发布证书链 + 全量壳 / 同版本升 build 纯热更双轨发版）。
> 2. **移除 `src/main.rs` 的 `cargo run` 桌面直跑入口**，统一采用 `nsh run` / `nsh test` / `nsh package` / `nsh publish`。
> 3. **双主题与主题切换**：对齐 Stitch 项目 `12619501898528857183` 全部 **2 套 Design System + 10 个 Screen（深色 5 屏 + 浅色 5 屏）**，在设置页新增 **浅色 / 深色 / 跟随系统** 三态实时切换。
>
> **不可破坏的工程红线**：
> - [crates/yugutou-music-core](file:///d:/wwwwwwwwwwj/YugutouMusic/crates/yugutou-music-core)（纯 Rust 核心引擎）保持 **零 NSH 依赖、零默认 `tokio/rt`、核心业务逻辑零改动**。
> - 老用户数据 100% 平滑继承：继续沿用 `Storage` 键名 `yugutou_music_state_v1` 的 `snake_case` JSON schema（新增可选字段 `theme_mode`，缺省时默认回退 `"Dark"`，保持现有深色视觉不突变），以及 `data_dir()` 下的 `audio_cache` / `lyrics_cache` 磁盘目录；TSX 异步水合完成前禁止反向覆盖写盘。
> - Windows / Linux 更新器系统代理能力不退化：在 `nshm` 初始化阶段继续注入 `nsh_core::runtime::set_updater_transport(yugutou_music_core::updater_http::get)`（已验证同时覆盖 `checkForUpdate`/`downloadUpdate` 与 `checkForPackage`/`downloadPackage`）。
> - 现有三端 Cyber-HUD 工程规范（含车机零输入框、零循环动画、底部 32px+ 安全区、零视图层硬编码 `#RRGGBB`）与 [App.test.tsx](file:///d:/wwwwwwwwwwj/YugutouMusic/App.test.tsx) 全部既有断言完整通过。

---

## 一、目标架构与目录规划

### 1.1 分层架构图

```mermaid
flowchart TD
    subgraph TSX["TSX 层（开发期百毫秒热重载 + 线上 .nshpkg 签名 OTA）"]
        App["App.tsx (Window + 异步 Storage 水合门闩 + setTheme/setColorScheme + 托盘)"]
        UI["ui/ (桌面 / 手机 / 车机 双主题 Cyber-HUD 视图 + Canvas/Path2D 图标)"]
        Store["ui/store/ (Signals 状态机 + PlayQueue + AudioPlayer + MediaSession + Storage + nsh/updater)"]
        App --> UI
        UI --> Store
    end

    subgraph NSHM["Rust nshm 桥接层（ext/yugutou-music-native，独立 ABI semver）"]
        Bridge["MusicEngine #[class] / NativeRuntime #[module] (JsObject 直传 + Instance<Self> async)"]
        Proxy["set_updater_transport(updater_http::get) [仅 Windows/Linux]"]
    end

    subgraph CORE["纯 Rust 核心引擎（crates/yugutou-music-core，零改动）"]
        CoreMod["BiliClient / WBI / AudioCache / LyricsService / QR / TitleClean / Release (含核心单测 PlayQueue)"]
    end

    Store -->|"低频异步 IO / 纯计算调用"| Bridge
    App -->|"启动首个同步调用"| Proxy
    Bridge --> CoreMod
```

### 1.2 目录结构变更

```text
YugutouMusic/
├── Cargo.toml                      # 改为纯 Cargo virtual workspace：members = ["crates/yugutou-music-core", "ext/yugutou-music-native"]
├── nsh.json                        # 移除 "rust" / "root"；配置 dependencies.yugutou-music-native、statusBar 与 updater.packages.roots
├── nsh.lock                        # NSH 0.11 依赖与原生扩展锁定文件
├── tsconfig.json                   # 继承 ./.nsh/tsconfig.json，覆盖 App.tsx、App.test.tsx 与 ui/**/*.ts(x)
├── App.tsx                         # [新增] NSH TSX 应用根入口（<Window> + 代理注入 + 异步配置水合 + 双主题初始化 + 托盘）
├── App.test.tsx                    # [保留并扩展] NSH 无头 UI 回归测试（补充主题三态切换、PlayQueue 行为断言）
├── ui/                             # [新增] TSX UI 与响应式状态层（按单文件 <=500 行拆分）
│   ├── theme/
│   │   ├── tokens.ts               # 双主题单一事实源：Tactical Dark & Daylight Light 19 组令牌、发光/阴影、CHAMFER_SM/MD/LG、NSH Easing 动效曲线令牌（MOTION_DURATION_* / MOTION_EASING_* / MOTION_TOKENS）
│   │   ├── layout.ts               # 三端布局模式解析（Auto / Desktop / Mobile / Car）与 LayoutMetrics
│   │   ├── format.ts               # 时长、字节、播放模式与歌词来源格式化
│   │   ├── iconPaths.ts            # 55 个 Material 矢量路径定义（从 icons.tsx 拆出以符合单文件 <=500 行守卫）
│   │   └── icons.tsx               # 55 个 Material 矢量图标 + 鱼骨头渐变 Logo（首选 <Canvas> + 模块级缓存 Path2D）
│   ├── store/
│   │   ├── index.ts                # AppStore 聚合、hydrated 水合门闩与初始化（确保未水合前禁止覆写 Storage）
│   │   ├── config.ts               # PersistedConfigV1(snake_case) <-> NativeDto(camelCase) 双向映射、legacy 兼容与脱敏导出
│   │   ├── config.test.ts          # PersistedConfigV1 映射与 legacy 配置兼容性单测
│   │   ├── queue.ts                # 1:1 移植 PlayQueue（洗牌历史栈、LoopOne 自动/手动切歌差异、appendTracks、replaceBvidTracks）
│   │   ├── queue.test.ts           # PlayQueue 队列与洗牌行为单测
│   │   ├── uiState.ts              # 抽屉、Sheet、搜索词、弹窗等纯 UI 状态信号
│   │   ├── auth.ts                 # 扫码登录、轮询状态机、B站 App 拉起、剪贴板复制、退出登录
│   │   ├── library.ts              # 收藏夹同步/导入/删除、渐进式分页加载与中断、搜索过滤、多P展开
│   │   ├── playback.ts             # AudioPlayer + MediaSession + PlayQueue + 歌词行索引同步
│   │   ├── lyrics.ts               # 多源歌词加载与毫秒二分跳转控制
│   │   └── updater.ts              # 串行双轨更新状态机：先 checkForPackage，再 checkForUpdate（并发仅限 GitHub Release 兜底）
│   ├── desktop/
│   │   ├── tray.ts                 # Tray.set + Application.setQuitMode("explicit") + on("reopen"/"quit") + data:image/svg+xml 模板图标
│   │   └── desktopLayout.tsx       # Windows 三栏工作台 + 84px 底部全局播控栏
│   ├── car/
│   │   └── carLayout.tsx           # 海豹 06EV 12.8" 双主题驾驶 HUD（零输入框 / 零循环动画）
│   ├── mobile/
│   │   └── mobileLayout.tsx        # Android 竖屏 + 横向收藏夹胶囊 + 迷你播控 + BackHandler 全屏 Sheet
│   └── components/
│       ├── topBar.tsx              # 无边框标题栏（desktop={{ windowDrag, windowControl }}）、appInfo().development 4 模式切换器与正式版桌面「车机模式」/「退出车机」快捷按钮
│       ├── folders.tsx             # 收藏夹侧栏 / 抽屉 / 公开收藏夹导入
│       ├── tracks.tsx              # 基于原生虚拟滚动 <List> 的曲目列表与搜索栏
│       ├── lyricsPanel.tsx         # 桌面渐隐歌词栏 / 车机大字驾驶歌词 / 移动端全屏歌词
│       ├── account.tsx             # 设置页（B站登录、三端显示模式、主题外观切换、离线缓存与同步、更新入口）
│       ├── updaterCard.tsx         # Cyber-HUD 内联更新卡片（区分“轻量热更 OTA”与“完整原生壳更新”）
│       └── primitives.tsx          # 基于 <Canvas> 原生绘制 45° 切角的 ChamferButton / ChamferCard、HUD 封面准星框、3 柱 EQ 频谱动画、通用徽章
├── ext/
│   └── yugutou-music-native/       # [新增] Rust nshm 原生扩展 crate（独立维护 ABI version，不随 OTA 同步 bump）
│       ├── Cargo.toml              # 仅在 Windows/Linux target 启用 yugutou-music-core/updater-transport
│       ├── nsh-api/                # `nsh compat record` 生成的 API 兼容性基线记录
│       ├── tests/
│       │   └── architecture_guards.rs # [迁移并升级] 从根目录迁入 member crate（覆盖 ui/car/carLayout.tsx、ui/components/tracks.tsx、ui/components/lyricsPanel.tsx 车机安全守卫）
│       └── src/
│           ├── lib.rs              # #[native_module("yugutou-music-native")] 注册入口
│           ├── types.rs            # #[derive(JsObject)] 强类型 DTO（camelCase 导出，明确与持久化 schema 解耦）
│           ├── engine.rs           # #[class] MusicEngine（async 方法严格使用 this: Instance<Self> + Arc 克隆）
│           └── helpers.rs          # #[module] NativeRuntime（代理注入、歌名清洗、收藏夹ID解析、QR矩阵、GitHub Release）
├── crates/yugutou-music-core/      # [零改动保留] 纯 Rust 核心引擎
├── scripts/release.ps1             # [升级] 适配虚拟 workspace；区分全量壳发版与 -OtaOnly（同 version 仅升 build）
└── .github/workflows/
    ├── check.yml                   # 增加 nsh check（TS7 类型检查）与基于上个全量壳 tag 的 nsh compat check --baseline
    └── release.yml                 # 接入全量壳发版 + 同 version 升 build 的纯 OTA 更新回传机制
```

> **旧目录与文件清理**：在 Phase 4 全部回归测试通过后，移除旧根目录 [src/](file:///d:/wwwwwwwwwwj/YugutouMusic/src) 与旧根目录 [tests/architecture_guards.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/tests/architecture_guards.rs)（架构守卫已在 Phase 1 迁入 `ext/yugutou-music-native/tests/architecture_guards.rs`）。

---

## 二、双主题系统设计（Stitch `12619501898528857183` 深色 & 浅色版）

### 2.1 Stitch 设计稿映射清单（2 套 Design System + 10 个 Screen，已核对 Stitch MCP）

| 主题模式 | Stitch Design System | 对应 5 屏 Screen ID |
| :--- | :--- | :--- |
| **深色版（Tactical Cyber-HUD）** | `node_872588903132156236` | 桌面 `node_5771389761157461321` / 车机 `node_8109211017004515850` / 移动列表 `node_15220038485839304627` / 移动全屏 `node_8684274354971429614` / 设置与更新 `node_1070917599577067417` |
| **浅色版（Daylight Cyber-HUD）** | `node_1203106388343717134` | 桌面 `node_847510876016463366` / 车机 `node_10284443193207945196` / 移动列表 `node_8446673552769441355` / 移动全屏 `node_8184260895404612503` / 设置与更新 `node_14791152144626223242` |

### 2.2 19 组语义色令牌与视觉层次对照（单一事实源：`ui/theme/tokens.ts`）

| 令牌名 | Tactical Dark（深色版） | Daylight Light（浅色版） | 用途说明 |
| :--- | :--- | :--- | :--- |
| `surface` | `#0A0C10` | `#EEF1F3` | 最底层画布（碳黑 / 冷钛白哑光） |
| `surfacePanel` | `#11151C` | `#F9FDFE` | 侧栏、功能面板、顶部栏（陶瓷面板） |
| `surfaceCard` | `#181E29` | `#DFE3E4` | 卡片、悬停态、阳极氧化铝基底 |
| `surfaceSelected` | `#0F2730` | `#D8F6FF` | 选中行战术高亮 + 左侧 `3px` 主色指示条 |
| `primary` | `#00F0FF` | `#00687A` | 主播放按钮、进度轨道、选中态描边（电光青 / 激光青） |
| `onPrimary` | `#0A0C10` | `#FFFFFF` | 主色按钮前景色 |
| `secondary` | `#FCEE0A` | `#FCEE0A` | `多P` / `Hi-Res` / `NEW RELEASE` / 车机 HUD 徽章（赛博黄） |
| `onSecondary` | `#0A0C10` | `#0A0C10` | 赛博黄前景色 |
| `tertiary` | `#FF2A85` | `#B90B59` | 收藏强调、特殊警告（霓虹品红） |
| `onTertiary` | `#0A0C10` | `#FFFFFF` | 第三强调色前景 |
| `onSurface` | `#F0F4F8` | `#131D20` | 主文字 |
| `onSurfaceVariant` | `#94A3B8` | `#3E484C` | 次要文字 |
| `onSurfaceHud` | `#BCC8D8` | `#283235` | 车机驾驶模式高对比次要文字 |
| `outline` | `#232C3D` | `#BEC8CC` | `1px` 锐利结构描边 |
| `outlineBright` | `#384661` | `#889296` | 强光卡片分隔与次按钮描边 |
| `error` | `#FF5449` | `#BA1A1A` | 错误状态色 |
| `onError` | `#0A0C10` | `#FFFFFF` | 错误态前景色 |
| **主按钮微发光 / 阴影** | `0 0 12px rgba(0, 240, 255, 0.35)` | `0 4px 12px rgba(0, 104, 122, 0.22)` | 对齐 Stitch `designMd`，仅用于主播放按钮与进度拖拽节点，拒绝大面积泛光 |
| **抽屉毛玻璃与遮罩** | `rgba(17, 21, 28, 0.92)` + 暗色 scrim | `rgba(249, 253, 254, 0.92)` + 柔和暗化 scrim | 移动端收藏夹抽屉 `backdropFilter: blur(12px)` |

### 2.3 NSH 0.11 原生主题切换与异步持久化机制

1. **核心 API（已对照 [.nsh/types/nsh/index.d.ts](file:///d:/wwwwwwwwwwj/YugutouMusic/.nsh/types/nsh/index.d.ts) 核实）**：
   - 使用 NSH 原生 `setColorScheme(mode)`（`"system" | "dark" | "light"`）与响应式只读信号 `colorScheme()`（`Accessor<"light" | "dark">`）。
   - 启动时调用 **`setTheme({ cssVars: { light: daylightVars, dark: tacticalVars, theme: sharedVars } })`**（必须包裹 `cssVars` 字段以符合 `Theme` 接口），让 `nsh/base` 全部 7 个既有组件（`Button`、`Slider`、`Toggle`、`Progress`、`Tooltip`、`Toolbar`、`Sheet`）及系统窗口 chrome 随 `setColorScheme` 自动响应。
   - 移动端状态栏在 `nsh.json` 中配置 `"statusBar": { "foreground": "auto" }`（`statusBar` 属性挂在 `nsh.json` 或 `NavPage`/`Dialog` 上，并非 `<Window>` 属性）；Phase 0 需实测非 `NavPage` 结构下手动调用 `setColorScheme` 时 Android 状态栏前景色是否自动更新。
   - `ui/theme/tokens.ts` 提供响应式 `palette()` 访问器（读取 `colorScheme()`），视图层禁止出现任何硬编码 `#RRGGBB` 色值。
2. **三态偏好持久化与异步水合防竞态（`ui/store/config.ts`）**：
   - 已核实 TSX `Storage` 与 Rust `nsh_core::storage::Storage` 共享同一底层 `FileStorage`（`storage.json` + `storage.log`），老用户键 `yugutou_music_state_v1` 无缝可读。
   - 在 `yugutou_music_state_v1` `snake_case` JSON 中新增可选字段：`theme_mode?: "System" | "Dark" | "Light"`（缺省默认回退 `"Dark"`，并在 `nsh.json` 中配置 `"appearance": "dark"` 保证首帧深色无闪白），`exportSyncJson()` 保留 `theme_mode` 同时脱敏 `session` 与 `skipped_update_version`。
   - **关键约束 — 异步 `Storage.getItem` 竞态防护**：TSX 中 `Storage.getItem(key)` 返回 `Promise<string | null>`（不同于 Rust 同步读取）。
     - 必须在 `ui/store/index.ts` 引入 `hydrated` 门闩：**水合完成前严禁任何状态变更触发 `Storage.setItem`**，彻底杜绝首帧未读完盘时误用默认空配置覆盖老用户登录态与收藏夹。
     - 在 Phase 0 实测 top-level `await Storage.getItem(...)` 后再执行 `setColorScheme(...)` 与 `mount(...)` 是否被 `nsh run` 和 `nsh test`（`open(".")`）支持；若支持则实现零首帧闪烁，若不支持则先安全挂载默认态、水合完成瞬间同步切换 `setColorScheme` 并解锁写盘。
3. **设置页「主题外观」交互设计（`ui/components/account.tsx`）**：
   - 提供 **3 选 1 战术分段切换器**：`跟随系统`（`"System"`） / `深色`（`"Dark"` — Tactical Cyber-HUD） / `浅色`（`"Light"` — Daylight Cyber-HUD）。
   - 右侧以等宽徽章实时显示当前生效方案（`当前生效：Tactical 深色` / `当前生效：Daylight 浅色`），点击后全应用即时切换并持久化。
   - 车机端（比亚迪海豹 06EV DiLink 100）需实机验证系统日夜间模式是否推送 Android `uiMode` 变更；无论系统是否推送，均保证在车机设置页一键直达浅色/深色手动切换。

---

## 三、Rust `nshm` 桥接层契约设计（`ext/yugutou-music-native`）

### 3.1 边界原则与 NSH 0.11 宏约束
- **零 JSON 胶水与命名隔离**：跨边界数据结构使用 `#[derive(JsObject)]` 强类型生成 `.nsh/types/yugutou-music-native.d.ts`。注意 `nsh-macros 0.11` 默认将 Rust `snake_case` 字段自动映射为 TS `camelCase`（如 `bili_jct -> biliJct`、`media_id -> mediaId`），因此 **`ui/store/config.ts` 必须维护 `PersistedConfigV1`（`snake_case`）与 `NativeDto`（`camelCase`）的显式双向转换**，严禁把磁盘 JSON 直接传入 `MusicEngine` 或直接把 DTO 写入 `Storage`。
- **`#[class]` 异步方法规范**：`nsh-macros 0.11` **禁止** `#[class]` 的 `async fn` 使用 `&self` / `&mut self`，必须使用 **`async fn method(this: Instance<Self>, ...)`**，在 `.await` 之前通过 `this.with(|e| e.client.clone())` 拿到可 `Clone` / `Arc` 封装的句柄，再在 `nsh_core::prelude::background(...)` 中派发到后台 Tokio 运行时。
- **目标平台依赖隔离**：`ext/yugutou-music-native/Cargo.toml` 仅在 `[target.'cfg(any(target_os = "windows", target_os = "linux"))'.dependencies]` 启用 `yugutou-music-core` 的 `updater-transport` feature，确保 Android 目标零 `tokio/rt`。
- **独立 ABI 版本治理**：`ext/yugutou-music-native/Cargo.toml` 独立维护 `version`（初始 `0.1.0`），**仅当 Rust 原生导出接口新增或破坏性变更并随全量壳发版时才升级**；纯 TSX OTA 发版严禁改动此版本号，否则已安装的老原生壳将因 `HostProfile::check` 的 semver caret 校验失败而拒收热更包。
- **低频粗粒度调用**：曲目按页加载与多 P 展开通过桥接层；播放队列状态（`ui/store/queue.ts`）、播放进度（`AudioPlayer` `progress` 事件）、歌词毫秒二分高亮与音量调节均保留在 TSX 侧，不穿透 Rust 边界，且支持通过 `.nshpkg` OTA 热修复。

### 3.2 导出模块与方法清单

1. **`#[module] NativeRuntime`**
   - `installUpdaterProxy(): void` — 在 `cfg(any(target_os = "windows", target_os = "linux"))` 下调用 `nsh_core::runtime::set_updater_transport(yugutou_music_core::updater_http::get)`（幂等，应用启动首个同步调用）。
   - `cleanSongTitle(raw: string): string` — 复用 `yugutou_music_core::clean_song_title`。
   - `parseFavMediaId(input: string): number` — 复用 `yugutou_music_core::parse_fav_media_id`。
   - `generateQrMatrix(text: string): QrMatrixDto` — 返回 `{ width: number, darkRuns: { y: number, x0: number, x1: number }[] }`，前端 `<Canvas>` 直接按行段批量 `fillRect` 绘制。
   - `fetchLatestGithubRelease(repo: string): Promise<ReleaseInfoDto>` — 复用 `yugutou_music_core::fetch_latest_github_release`（走系统代理）。
   - `isNewerVersion(candidate: string, current: string): boolean` / `normalizeVersion(raw: string): string`。

2. **`#[class] MusicEngine`**（持有 `Arc`/可克隆的 `BiliClient`、`AudioCache`、`LyricsService`）
   - `new(session?: BiliSessionDto | null, dataDir?: string | null)`（Rust `0.1.0` ABI 基线签名 `pub fn new(session: Option<BiliSessionDto>, data_dir: Option<String>) -> Self`，见 `ext/yugutou-music-native/nsh-api/since.txt`）— 由 `ui/store/index.ts` 显式传入 `process.dataDir`，用于初始化 `${dataDir}/audio_cache` 与 `${dataDir}/lyrics_cache`（TSX/Mixed 模式下调用 Rust `nsh_core::prelude::data_dir()` 会因无 Rust 响应式运行时而 panic，因此必须经 TS 显式传入）。
   - **鉴权**：`setSession(session: BiliSessionDto | null)`、`generateQrLogin(): Promise<QrSessionDto>`、`pollQrLogin(qrcodeKey: string): Promise<QrPollResultDto>`、`verifySession(): Promise<BiliSessionDto>`。
   - **歌单与渐进分页曲目**：
     - `fetchCreatedFolders(mid: number): Promise<FavFolderDto[]>`
     - `fetchFolderTracksPage(mediaId: number, page: number): Promise<FolderTrackPageDto>`（返回 `{ folder?: FavFolderDto, tracks: TrackDto[], hasMore: boolean, emptyRaw: boolean, skippedCount: number }`，完整保留现行首屏即播、实时 `已加载/总数` 进度、失效视频统计与切单中途取消能力）
     - `expandVideoPages(bvid: string, folderId: number): Promise<TrackDto[]>`
   - **音频缓存与播放源解析**：`ensureTrackPlayable(track: TrackDto): Promise<PlayableTrackDto>`（返回本地 `file://` URI、音质标签、缓存键、最新 `CacheStatsDto`）、`getCacheStats(): CacheStatsDto`、`listCachedKeys(): string[]`、`clearCache(): CacheClearResultDto`。
   - **歌词**：`fetchLyrics(track: TrackDto, forceRefresh: boolean): Promise<LyricsFetchResultDto>`（返回已解析的 `LyricsDto` 含时间戳毫秒数组与来源标签，供 TSX 直接做二分同步和点击 seek）。

---

## 四、`.nshpkg` 线上 OTA 热更新与密钥体系设计

### 4.1 密钥与证书规划（安全最小权限 + 可轮换）

现有 [keys/apm-updater.pub](file:///d:/wwwwwwwwwwj/YugutouMusic/keys/apm-updater.pub) 与 [keys/apm-updater.secret](file:///d:/wwwwwwwwwwj/YugutouMusic/keys/apm-updater.secret) 继续保留，用于签名 `latest.json`（**保证老版本 Pure Rust `v1.2.0` 客户端仍能无缝验证并升级到首个混合架构版本**）。新增 `.nshpkg` 专属信任链（本地均放于已被 `.gitignore` 忽略的 `keys/` 目录）：

```powershell
# 1. 生成 OTA 根密钥（pkg-root.secret 严禁上传 CI，仅本地离线保存；pkg-root.pub 写入 nsh.json）
nsh keygen keys/pkg-root

# 2. 生成 OTA 发布密钥（pkg-release.secret 存入 GitHub Secret: NSH_PACKAGE_RELEASE_KEY）
nsh keygen keys/pkg-release

# 3. 用根密钥为 com.apm.music 签发 2 年期可轮换发布证书（pkg-release.cert 存入 GitHub Secret: NSH_PACKAGE_RELEASE_CERT）
nsh certify --root keys/pkg-root.secret --key keys/pkg-release.pub --apps com.apm.music --days 730 -o keys/pkg-release.cert
```

> **证书轮换与吊销**：发布证书设为 2 年（730 天）而非 10 年；到期前用离线 `pkg-root.secret` 重新 `nsh certify` 替换 GitHub Secret 即可无感续签，无需重发客户端。如发布密钥意外泄露，立即生成新发布密钥对，并使用 `nsh revoke` 签发吊销列表。

[nsh.json](file:///d:/wwwwwwwwwwj/YugutouMusic/nsh.json) 中 `updater` 配置升级为：

```json
"updater": {
  "github": "wjyugutou/YugutouMusic",
  "publicKey": "M6CxyW+r71w71VCsC7AbLkGp3sK6nUzNrovfQiEV7Fw=",
  "packages": {
    "roots": [
      "<keys/pkg-root.pub 的 base64 公钥>"
    ]
  }
}
```

### 4.2 双轨更新状态机（`ui/store/updater.ts`）

> **并发锁约束（已核实 `nsh-core-0.11.0/src/runtime/updater.rs`）**：NSH 内部 `checkForPackage`、`checkForUpdate`、`downloadPackage`、`downloadUpdate` 共享同一互斥锁（`begin(&found)`），并发调用会立即 reject `"an update operation is already in progress"`。因此 `checkForPackage` 与 `checkForUpdate` **必须严格串行执行**，仅独立的 `NativeRuntime.fetchLatestGithubRelease` 可并行。

客户端启动静默检查 & 手动“检查更新”统一走**热更包优先、原生壳串行兜底**策略：

1. **开发态保护与忽略版本策略（保留既有行为）**：
   - 借助 `appInfo().development` 识别开发构建（替代原 `cfg!(debug_assertions)`），避免开发期触发真实安装/误报错。
   - 保留 `skipped_update_version`：启动静默检查若命中已忽略版本则不打扰；手动点击“检查更新”时清空忽略记录并完整检查。
2. **串行步骤 1 — `await checkForPackage({ locale })`**（与 `NativeRuntime.fetchLatestGithubRelease` 可并发）：
   - NSH 运行时自动比对 `running_build`（已运行热更包或内置壳的 `build`）与远端 `PackageAsset.build`，并经 `HostProfile::check` 校验当前原生壳（含 `nshm` ABI 版本与 NSH 运行时版本）兼容性。
   - 若命中可用热更包：在 Cyber-HUD 更新卡片展示“轻量热更新包（KB~MB 级）”与下载进度（支持 zstd 差分补丁自动下载）；下载完成后：
     - **Windows 桌面**：提供“立即重启生效”（调用 `restartToPackage()`）。
     - **Android / 比亚迪车机**：提示“热更新包已验证就绪，下次启动应用自动生效”（因 Android 不支持 `restartToPackage()`，调用会返回 `ERR_FEATURE_UNAVAILABLE_ON_PLATFORM`）。
3. **串行步骤 2 — `await checkForUpdate({ locale })`**（仅在步骤 1 结束后执行）：
   - 若远端有更高 `version` 的原生壳（如升级了 Rust 核心引擎、`nshm` ABI 或 NSH 运行时，导致 `checkForPackage` 返回 `null`），则展示“完整安装包更新”，走原有 `downloadUpdate` + `installAndRestart` / `installOnQuit`（Windows 桌面）或 APK 安装器（Android，需在 Phase 0/4 验证 `canInstall` 与 `REQUEST_INSTALL_PACKAGES` 权限引导）。
   - 若 `AppUpdate.shell === true`（当前运行的代码包已是最新，仅原生壳落后），按低干扰次级提示呈现。

### 4.3 双轨发版工作流（`release.ps1` & `.github/workflows/release.yml`）

> **关键机制验证（已用 `nsh 0.11.0` 实测）**：
> - `nsh update-manifest` 强制要求所有传入的平台壳资产文件名中的版本号与 `nsh.json` 的 `version` 完全一致；若仅传 `--package` 不传壳资产，则会产出 `"platforms": {}` 的 `latest.json`，导致仍停留在旧壳（含现行 `v1.2.0`）的用户在 GitHub `/releases/latest/download/latest.json` 下彻底丢失整包更新入口。
> - 因此：**纯热更 OTA 保持 `nsh.json` 的 `version` 等于当前最新原生壳版本、只递增 `build` 号，并原子更新当前 `vX.Y.Z` GitHub Release 上的 `.nshpkg`、差分补丁与 `latest.json`（不新建覆盖 `/releases/latest` 的异名 `ota-*` GitHub Release）**。

| 发版模式 | 适用场景 | 版本号 / Tag / 触发方式 | CI 动作 | 效果与耗时 |
| :--- | :--- | :--- | :--- | :--- |
| **全量壳 + 热更包发版** | 改了 `yugutou-music-core`、`ext/yugutou-music-native`、权限或 NSH 运行时版本 | 升级 `nsh.json` `version`（如 `1.3.0`）+ `build`（按需更新 core / `nshm` crate 版本）；Tag `vX.Y.Z`（`release.ps1 X.Y.Z -Push`） | 并行构建 Windows zip + Android APKs + `nsh publish` `.nshpkg` → `nsh update-manifest --package ...` 签名输出 `latest.json` → 创建/更新 GitHub Release `vX.Y.Z` | 完整 EXE/APK + `.nshpkg` + `latest.json` |
| **纯热更包 OTA 发版** | **仅改动 `App.tsx` / `ui/` 下的 TSX 代码**（原生接口零变更） | **保持 `nsh.json` `version` 与当前壳一致（如 `1.3.0`）、不改 `ext/yugutou-music-native` 版本、仅递增 `build`（`7 -> 8`）**；Tag `ota/vX.Y.Z-b<BUILD>` 或 `workflow_dispatch`（`release.ps1 -OtaOnly -Push`） | 仅 Ubuntu Runner：① 用 `git worktree` 检出 `vX.Y.Z` 跑 `nsh compat check --baseline` 校验原生 ABI 零变化；② `nsh publish` 生成新版 `.nshpkg`；③ 下载当前 `vX.Y.Z` Release 的壳资产与上一版 `.nshpkg`；④ `nsh update-manifest --package ... --previous-package ... --base-url .../releases/download/vX.Y.Z` 重新签名 `latest.json`；⑤ `gh release upload vX.Y.Z ... --clobber` 原子更新 | 数十秒出包；老 `v1.2.0` 用户仍可升级 `v1.3.0` 壳，`v1.3.0` 用户走增量 OTA 且不误弹壳更新，`release.rs` 兜底保持合法 `vX.Y.Z` |

---

## 五、分阶段实施计划

### Phase 0：最小 `mixed` 骨架与高风险点探针验证
- **目标**：验证以下 **8 个技术前提** 100% 跑通后再全面展开迁移：
  1. **Workspace 与 `nshm` 路径依赖实测**：根虚拟 workspace + `ext/yugutou-music-native` 依赖 `../../crates/yugutou-music-core`；验证 `nsh check` 自动生成 `.nsh/types/yugutou-music-native.d.ts`、`nsh test` 跑通，且 `.nsh/` 临时宿主工程不与根 `[workspace]` 冲突。
  2. **矢量图标方案实测**：验证 **`<Canvas>` + 模块级缓存 `Path2D(svgPath)`** 渲染 55 个 Material 图标与渐变鱼骨头 Brand Logo 在 Windows 宿主的清晰度、深浅切换实时着色与 `<List>` 滚动帧率（复用现行 [src/icons.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/icons.rs) 全部路径，无需 Rust `<NativeIcon>` 兜底）；仅托盘与托盘菜单图标验证 `data:image/svg+xml`。
  3. **双主题热切换 + 异步 `Storage` 水合实测**：验证 `setTheme({ cssVars: { light, dark, theme } })` + `setColorScheme("light" | "dark" | "system")` + `colorScheme()` 在窗口、控窗栏、`nsh/base` 7 个组件及 Android `statusBar` 上的实时响应；实测 top-level `await Storage.getItem` 后再 `mount(...)` 是否兼容 `nsh run` 与 `nsh test`（`open(".")`）。
  4. **桌面无边框标题栏与系统托盘实测**：验证 `<View desktop={{ windowDrag: true }}>` + `<View desktop={{ windowControl: "minimize" | "maximize" | "close" }}>` + `<Window closeOnPress={false} onClosePress={...}>` + `Tray.set(...)` + `Application.setQuitMode("explicit")` / `on("reopen" | "quit")`。
  5. **代理注入、串行更新与无头测试探针**：验证 `NativeRuntime.installUpdaterProxy()` + 串行 `checkForPackage()` → `checkForUpdate()` + `appInfo().development` 调试切换器 + `nsh test` 通过。
  6. **Android 交叉编译与 APK 权限核验**：验证 `aarch64-linux-android` / `armv7-linux-androideabi` 静态链接 `yugutou-music-core` 无符号冲突且不带 `tokio/rt`，并核查 `nsh package --target android` 产出 APK 的 `AndroidManifest.xml` 是否声明 `REQUEST_INSTALL_PACKAGES`（确认 `AppUpdate.canInstall` 不退化）。
  7. **`nsh compat` 本地基线校验实测**：验证 `nsh compat record ext/yugutou-music-native` 与 `nsh compat check --baseline <prev-dir> ext/yugutou-music-native` 退出码与行为。
  8. **OTA 闭环本地模拟**：模拟“同 `version`、升 `build`”两次 `nsh publish` → `nsh update-manifest --package ... --previous-package ...` → `nsh verify` 验证差分补丁与签名完整性。

### Phase 1：实现 `ext/yugutou-music-native`（Rust `nshm` 桥接层）与守卫迁移
- 创建 `ext/yugutou-music-native/{Cargo.toml,src/lib.rs,src/types.rs,src/engine.rs,src/helpers.rs}`，按 target 仅在 Windows/Linux 启用 `yugutou-music-core/updater-transport`。
- 将根 [Cargo.toml](file:///d:/wwwwwwwwwwj/YugutouMusic/Cargo.toml) 转为纯 virtual workspace 根（`members = ["crates/yugutou-music-core", "ext/yugutou-music-native"]`）。
- 完整实现 `NativeRuntime`（含 `cleanSongTitle`、`parseFavMediaId` 等）与 `MusicEngine`（全部异步方法遵循 `this: Instance<Self>` + `Arc` 克隆，歌单加载暴露 `fetchFolderTracksPage` 分页接口），保证 `cargo clippy --workspace --all-targets -- -D warnings` 零警告。
- 将 [tests/architecture_guards.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/tests/architecture_guards.rs) 迁入 `ext/yugutou-music-native/tests/architecture_guards.rs`（移除旧根 `Cargo.toml` 的 `linux-desktop` 断言），验证 `cargo test --workspace` 确实执行所有架构守卫。
- 运行 `nsh compat record ext/yugutou-music-native` 建立初始 `nsh-api/` 基线。

### Phase 2：构建 TSX 状态层与系统能力（`ui/store/` & `ui/desktop/tray.ts`）
- 迁移并重写：
  - `ui/store/config.ts` & `ui/store/index.ts`：建立 `PersistedConfigV1`（`snake_case`）↔ `NativeDto`（`camelCase`）双向映射与 legacy JSON 往返单测；实现 `hydrated` 写盘门闩；新增 `themeMode`（`"System" | "Dark" | "Light"`）信号与 `setThemeMode()`。
  - `ui/store/queue.ts`：1:1 移植 `PlayQueue`（洗牌历史栈、防重复回溯、`LoopOne` 下 `autoAdvance` 自动单曲循环 vs 手动切歌、`appendTracks`、`replaceBvidTracks`）并配套单元测试。
  - `ui/store/auth.ts`：扫码生成、轮询超时/成功状态机、移动端拉起 B站 App URL、剪贴板复制、会话刷新与退出。
  - `ui/store/library.ts`：账号收藏夹同步、公开收藏夹导入（`parseFavMediaId`）、基于 `fetchFolderTracksPage` 的渐进式分页加载与 generation 取消令牌、失效视频统计、多 P 展开、搜索过滤。
  - `ui/store/playback.ts` & `ui/store/lyrics.ts`：`AudioPlayer` 全生命周期、防快速切歌竞态、`MediaSession`（元数据 + play/pause/stop + 状态同步）、本地缓存命中与统计更新、基于毫秒二分查找的同步歌词高亮。
  - `ui/store/updater.ts`：串行双轨更新状态机（`checkForPackage` → `checkForUpdate` + 并行 GitHub Release 兜底），保留 `skipped_update_version`、`appInfo().development` 保护与 Windows `installOnQuit`。
  - `ui/desktop/tray.ts`：使用 `Tray.set`、`Application.setQuitMode("explicit")`、`Application.on("reopen" | "quit")`、SVG 模板图标（`data:image/svg+xml`）、动态 tooltip（当前歌曲名）、上一首/下一首/退出菜单与关闭隐藏到托盘。

### Phase 3：迁移三端双主题 Cyber-HUD UI（`App.tsx` & `ui/`）
- 按 Stitch `12619501898528857183` 深浅两套 Design System 与 10 个 Screen 逐模块实现并对齐：
  1. `ui/theme/{tokens.ts,layout.ts,format.ts,iconPaths.ts,icons.tsx}` & `ui/components/primitives.tsx`（Tactical Dark & Daylight Light 双色板、`0 0 12px rgba(0, 240, 255, 0.35)` / `0 4px 12px rgba(0, 104, 122, 0.22)`、`CHAMFER_SM/MD/LG` 与基于 NSH `Easing` 的动效曲线令牌 `MOTION_DURATION_*` / `MOTION_EASING_*` / `MOTION_TOKENS`、`iconPaths.ts` 拆分矢量路径以满足 500 行守卫、`<Canvas>` + 缓存 `Path2D` 图标与渐变 Logo、`<Canvas>` 原生绘制 45° 切角 `ChamferButton` 与 `ChamferCard`、HUD 四角准星封面、3 柱 `AnimatedValue` 频谱动画、`reduceMotion` 支持）。
  2. `ui/components/topBar.tsx`（无边框拖拽标题栏 `desktop={{ windowDrag: true }}`、`desktop={{ windowControl }}` 控窗按钮、`windowState()` 最大化/还原态联动、`appInfo().development` 4 模式切换器，以及正式版桌面端「车机模式」/「退出车机」双向快捷按钮）。
  3. `ui/components/{folders.tsx,tracks.tsx,lyricsPanel.tsx}`（曲目表采用 `<List>` 虚拟滚动，歌词面板支持自动跟随滚动、点击跳转与车机大字视图）。
  4. `ui/components/{account.tsx,updaterCard.tsx}`（扫码二维码 `<Canvas>` 渲染、**新增「主题外观（跟随系统 / 深色 / 浅色）」切换卡片**、离线缓存统计与清理、多端配置同步导入导出、双轨更新卡片）。
  5. 三端自适应壳：`ui/desktop/desktopLayout.tsx`、`ui/car/carLayout.tsx`（严格保持零文本输入框、零循环动画、≥60px 触控区、≥32px 底部安全区，双主题支持日间/夜间驾驶）、`ui/mobile/mobileLayout.tsx`（横向收藏夹胶囊、双主题毛玻璃抽屉、悬浮迷你播控、全屏播放 `Sheet` 与 `BackHandler` 协调拦截）。
  6. `App.tsx` 挂载主 `<Window>`、首行执行 `NativeRuntime.installUpdaterProxy()`、注入 `setTheme({ cssVars: ... })` + `setColorScheme` 与三端路由，实时验证 `nsh run --target windows` 百毫秒级热重载。

### Phase 4：清理、守卫强化、CI 与 OTA 双轨发版闭环
- 删除旧 `src/` 目录与旧根 `tests/architecture_guards.rs`，更新 [README.md](file:///d:/wwwwwwwwwwj/YugutouMusic/README.md) 与 [AGENTS.md](file:///d:/wwwwwwwwwwj/YugutouMusic/AGENTS.md)（纳入 `nsh check` 与 `nsh compat check --baseline` 命令）。
- 完善 `ext/yugutou-music-native/tests/architecture_guards.rs`，并在根目录 `.gitignore` 新增 `ext/*/target` 与 `ext/*/.nsh`（防止本地运行 `nsh compat record` 产生的子 crate 构建与缓存目录进入 git）：
  - 保留 `yugutou-music-core` 零 NSH 依赖、`tokio/rt` 限制及 `updater_http` feature gate 守卫；
  - 新增 `ext/yugutou-music-native/Cargo.toml` 仅 Windows/Linux 开启 `updater-transport` 守卫；
  - 将 UI 热路径守卫适配为扫描 `ui/**/*.{ts,tsx}` 与 `App.tsx`：禁硬编码 `#RRGGBB`（`ui/theme/tokens.ts` 除外）、禁视图层直接导入 `fs/promises`、车机驾驶安全守卫覆盖 `ui/car/carLayout.tsx`、`ui/components/tracks.tsx` 与 `ui/components/lyricsPanel.tsx`（禁输入框与循环动画）、单文件 500 行上限覆盖 `crates/` + `ext/` + `ui/` + `App.tsx`。
- 扩展 [App.test.tsx](file:///d:/wwwwwwwwwwj/YugutouMusic/App.test.tsx)：补充设置页主题三态切换（`跟随系统` / `深色` / `浅色`）的交互与文案断言。
- 配置 OTA 密钥链（2 年期发布证书）并在本地完成一次 `nsh publish` + `nsh verify` + `nsh update-manifest --package` 签名验证；补充 GitHub Secrets 文档说明（`NSH_PACKAGE_RELEASE_KEY`、`NSH_PACKAGE_RELEASE_CERT`）。
- 升级 [.github/workflows/check.yml](file:///d:/wwwwwwwwwwj/YugutouMusic/.github/workflows/check.yml)（加入 `nsh check`、以及基于上一个全量壳 tag `git worktree` 的 `nsh compat check --baseline`）、[.github/workflows/release.yml](file:///d:/wwwwwwwwwwj/YugutouMusic/.github/workflows/release.yml) 与 [scripts/release.ps1](file:///d:/wwwwwwwwwwj/YugutouMusic/scripts/release.ps1)（移除旧根 `Cargo.toml` `[package]` 正则，支持全量壳发版与“同 `version` 升 `build` 原子更新当前 Release”的 `-OtaOnly` 模式）。

---

## 六、验证与验收计划

### 6.1 自动化回归门禁（每阶段完成后执行对应范围）
1. **Rust 静态检查与单测**：
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test -p yugutou-music-core --no-default-features`
   - `cargo test --workspace`（确认输出中包含 `ext/yugutou-music-native/tests/architecture_guards.rs` 全部守卫用例）
2. **TSX 类型与原生 ABI 兼容性检查**：
   - `nsh check`（校验 Rust `nshm` 自动生成的 `.d.ts` 与全部 TSX 代码零类型错误）
   - `nsh compat check --baseline <prev-shell-tag-dir>/ext/yugutou-music-native ext/yugutou-music-native`
3. **无头 UI 端到端测试**：
   - `nsh test`（运行 [App.test.tsx](file:///d:/wwwwwwwwwwj/YugutouMusic/App.test.tsx) 与 `ui/store/` 单元测试，验证三端布局切换、车机大字歌词切换、移动端全屏播放、账号/设置/更新面板及**主题三态切换**）。

### 6.2 手工端到端验收清单（最终交付前）
- [ ] **开发热重载**：`nsh run --target windows` 运行并播放曲目时，修改 TSX 样式/文案，确认百毫秒内热更新且**不重启进程**。
- [ ] **双主题与三态切换**：在设置页切换 `跟随系统` / `深色` / `浅色`，验证桌面、手机、车机及设置页视觉与 Stitch `12619501898528857183` 深浅两套稿件一致，Windows/Android 系统外观同步响应，重启后偏好持久生效。
- [ ] **老配置无缝迁移**：使用现行 `v1.2.0` 产生的 `yugutou_music_state_v1`（`snake_case`、不含 `theme_mode` 字段）和本地 `audio_cache` 启动新版本，确认不覆写、无需重新登录或重新下载已缓存音频，且多端导出 JSON 保持 `snake_case` 兼容。
- [ ] **Windows 桌面特性**：无边框窗口拖拽、最小化/最大化/关闭最小化到托盘、托盘 SVG 随任务栏深浅着色与右键切歌/退出、SMTC 系统媒控、系统代理下串行检查/下载更新。
- [ ] **Android 手机 & 海豹 06EV 车机验收**：`nsh package --target android` 产出签名 APK；验证竖屏胶囊/抽屉/全屏 `Sheet` + 返回键拦截、横屏车机大字驾驶 HUD、DiLink 100 系统 `uiMode` 跟随或手动主题切换、锁屏/蓝牙 MediaSession 以及 APK 应用内自更新能力（`canInstall`）。
- [ ] **OTA `.nshpkg` 闭环**：本地 `nsh publish` 产出同 `version` 升 `build` 的签名 `.nshpkg`，经 `nsh verify` 与 `nsh update-manifest --package ... --previous-package ...` 验证清单元数据、壳资产保留与差分补丁签名完整性。

---

## 七、需用户配合与确认事项

1. **OTA 密钥托管与轮换**：实施至 Phase 4 配置密钥时，需要你离线备份生成的 `keys/pkg-root.secret`，并将 `keys/pkg-release.secret` 与 2 年期 `keys/pkg-release.cert` 填入 GitHub 仓库 Secrets（`NSH_PACKAGE_RELEASE_KEY`、`NSH_PACKAGE_RELEASE_CERT`）。
2. **老用户升级默认主题策略（已确认）**：老用户升级或首次安装（配置中无 `theme_mode`）默认保持 **`深色`（`"Dark"` — Tactical Cyber-HUD）**，同时在 `nsh.json` 配置 `"appearance": "dark"` 消除首帧闪白，用户可在设置页随时切为浅色或跟随系统。
3. **执行节奏**：批准本修订计划后，将先独立完成 **Phase 0 8 项探针验证**，确认零阻塞后连续推进 Phase 1–4。
