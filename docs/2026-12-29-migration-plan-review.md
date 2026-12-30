# NSH 0.11 Mixed 迁移实现与计划核对报告

> **审查日期**：2026-12-29  
> **对照基线**：[2026-12-29-nsh-tsx-mixed-migration.md](./plans/2026-12-29-nsh-tsx-mixed-migration.md)  
> **关联文档**：[ui-ux-issues.md](./ui-ux-issues.md)

本文档汇总当前工作区实现与迁移实施计划之间的**出入项、潜在工程风险、未落地项以及待完成的手工验证清单**，便于后续收口与提交前清理。

---

## 一、需修复的工程与对齐问题

### 1. `.gitignore` 漏加 `ext/*/target`，且构建产物已被错误暂存到 Git（已修复，2026-12-29）
- **原问题**：[`.gitignore`](../.gitignore) 仅包含 `/target` 与 `/.nsh`，未忽略子 crate 下的 `ext/*/target` 与 `ext/*/.nsh`，导致 `ext/yugutou-music-native/target/` 与 `.nsh/` 构建产物进入暂存区。
- **已实施修复**：[`.gitignore`](../.gitignore) 已追加 `ext/*/target` 与 `ext/*/.nsh`，并清理暂存区构建产物。

### 2. `CHAMFER_*` 切角与动效曲线 Token 仅定义未落地（已修复，2026-12-29）
- **原问题**：[`ui/theme/tokens.ts`](../ui/theme/tokens.ts) 未导出动效曲线常量，且 `CHAMFER_SM/MD/LG` 未在组件中引用。
- **已实施修复**：`CHAMFER_SM/MD/LG` 已通过 `<Canvas>` 落地至 `ChamferButton` 与 `ChamferCard`；[`ui/theme/tokens.ts`](../ui/theme/tokens.ts) 已补齐基于 NSH `Easing` 的动效曲线令牌并在 `EqBarsIndicator` 中接入。

### 3. `MusicEngine::new` 的 `data_dir` 注入签名与计划不同（已对齐，2026-12-29）
- **原问题**：计划 3.2 节记录为 `sys: nsh_core::element::System` 自动注入，与实际 `0.1.0` ABI 基线 `pub fn new(session: Option<BiliSessionDto>, data_dir: Option<String>) -> Self`（[`since.txt`](../ext/yugutou-music-native/nsh-api/since.txt)）不一致。
- **已对齐**：已在 [2026-12-29-nsh-tsx-mixed-migration.md](./plans/2026-12-29-nsh-tsx-mixed-migration.md) 回写对齐 `MusicEngine::new(session, data_dir)` 实际 `0.1.0` ABI 签名，避免后续误改引发破坏性 ABI 变更。

---

## 二、计划外变更与细节差异（正向增强 / 结构调整）

### 4. 桌面顶栏在非开发态开放「车机模式」快捷入口（已对齐，2026-12-29）
- **现状说明**：[`ui/components/topBar.tsx`](../ui/components/topBar.tsx) 保留 `isDev` 四模式切换器，并在桌面布局下为正式版额外提供「车机模式」/「退出车机」双向快捷入口。
- **已对齐**：已在 [2026-12-29-nsh-tsx-mixed-migration.md](./plans/2026-12-29-nsh-tsx-mixed-migration.md) 同步该双向快捷入口，且 [ui-ux-issues.md](./ui-ux-issues.md) 全部 5 项已收口。

### 5. 目录清单与测试文件增补差异（已对齐，2026-12-29）
- **已对齐**：已在 [2026-12-29-nsh-tsx-mixed-migration.md](./plans/2026-12-29-nsh-tsx-mixed-migration.md) 目录树补齐 [`ui/theme/iconPaths.ts`](../ui/theme/iconPaths.ts)、[`ui/store/config.test.ts`](../ui/store/config.test.ts)、[`ui/store/queue.test.ts`](../ui/store/queue.test.ts) 与 [`nsh.lock`](../nsh.lock)。

### 6. 车机安全守卫的静态扫描范围（已修复，2026-12-29）
- **原问题**：[`ext/yugutou-music-native/tests/architecture_guards.rs`](../ext/yugutou-music-native/tests/architecture_guards.rs) 原仅扫描 `ui/car/carLayout.tsx`，未覆盖被复用的 `TracksPanel` 与 `LyricsPanel`。
- **已实施修复**：[`ext/yugutou-music-native/tests/architecture_guards.rs`](../ext/yugutou-music-native/tests/architecture_guards.rs) 已新增 `car_reused_components_enforce_driving_safety`，覆盖 `CarLayout` 强制传 `hideSearch`、`TracksPanel` 的 `<Input` 与 `EqBarsIndicator` 车机隔离守卫、以及 `LyricsPanel` 零输入框/零动画守卫。

---

## 三、验证状态记录

### 已通过的自动化门禁（2026-12-29 实测）
- `cargo clippy --workspace --all-targets -- -D warnings`：通过（0 警告；本次定向复测 `cargo clippy -p yugutou-music-native --all-targets -- -D warnings` 0 警告）
- `cargo test -p yugutou-music-core --no-default-features`：通过（49 passed）
- `cargo test --workspace`：通过（`yugutou-music-core` 51 passed；本次定向复测 `cargo test -p yugutou-music-native --test architecture_guards` 6 passed）
- `nsh check`：通过（TSX 与原生类型无错误）
- `nsh compat check --baseline ext/yugutou-music-native ext/yugutou-music-native`：通过（`0.1.0` 基线兼容）
- `nsh test`：通过（21 passed，覆盖 `architecture_guards.rs`、`App.test.tsx`、`ui/store/config.test.ts`、`ui/store/queue.test.ts`）

### 尚未完成的手工 / 真机验收项（对应计划 6.2 节）
- [ ] **开发热重载**：`nsh run --target windows` 播放中修改 TSX 实现百毫秒热更新且不重启进程。
- [ ] **双主题真机响应**：Windows / Android / BYD Seal 06 EV（DiLink 100）实测 `跟随系统` / `深色` / `浅色` 切换与状态栏前景色联动。
- [ ] **老版本升级实测**：使用 `v1.2.0` 产出的 `yugutou_music_state_v1` 与 `audio_cache` 验证无感迁移。
- [ ] **桌面宿主特性**：无边框拖拽、关闭隐藏到托盘、托盘 SVG 着色与右键控制、SMTC 媒控、系统代理更新。
- [ ] **Android & 车机打包验收**：`nsh package --target android` 核验 `REQUEST_INSTALL_PACKAGES` 权限、全屏 `Sheet` 与返回键拦截、真机横屏驾驶 HUD。
- [ ] **`.nshpkg` OTA 闭环**：`nsh publish` + `nsh verify` + `nsh update-manifest --package ... --previous-package ...` 完整发版与差分验证。
