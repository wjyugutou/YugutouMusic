# YugutouMusic 原生路由栈（`NavStack`）改造计划

## 目标与背景

当前项目在 [App.tsx](../../App.tsx) 中通过 `UiState.showAccountPanel: Signal<boolean>` 和三元条件渲染在主界面与设置/账号页之间切换，并在根组件常驻挂载 `BackHandler.on("press", ...)` 手动拦截所有返回操作。这种实现存在三个明显缺陷：

1. **页面状态丢失**：切入 `MobileSettingsPanel` / `AccountPanel` 时，底层的 `MobileLayout` / `DesktopLayout` / `CarLayout` 会被整棵树卸载，返回后列表滚动位置等临时视图状态重置。
2. **缺失原生导航与预测性返回体验**：Android 端无法享受 `NavStack` 原生转场与 Android 14+ 预测性返回手势（predictive back）；同时常驻 `BackHandler.on("press", ...)` 会使原生层 `wantsBack()` 恒为 `true`，阻断首页原生的返回桌面预测动画。
3. **返回键逻辑与原生能力重复**：移动端 `<Sheet>`（全屏播放页、收藏夹抽屉）已声明 `closeOnEscape`，本身就在 NSH 原生模态层优先处理返回键，无需在根级 `BackHandler` 中重复兜底。

本次改造将页面级跳转迁移至 NSH 0.11 `nsh/base` 原生提供的 `createNavStack` / `<NavStack>` / `<NavPage>`，并把 `BackHandler` 改为仅在页内局部视图需要拦截时按需挂载。

---

## 需用户确认的设计决策

> [!IMPORTANT]
> **路由边界划分**
> - **纳入 `NavStack` 的页面级路由**：定义抽象路由 `AppRoute = "home" | "settings"`。
>   - `"home"`：播放器主页（按 `effectiveLayout()` 渲染 `DesktopLayout` / `MobileLayout` / `CarLayout` + 顶部 `TopBar`）。
>   - `"settings"`：系统设置与版本管理页（`Mobile` 布局渲染 `MobileSettingsPanel` + `MobileSettingsHeader`；`Desktop` / `Car` 布局渲染 `TopBar` + `AccountPanel`）。
> - **保持现状的浮层与局内状态（不入栈）**：
>   - 移动端全屏播放页（`showMobileSheet`）与收藏夹抽屉（`showMobileFolderDrawer`）：继续使用原生 `<Sheet closeOnBackdropPress closeOnEscape />`，原生返回键优先级高于 `NavStack`，交互更符合手势抽屉语义。
>   - 车机大字驾驶歌词（`showDrivingLyrics`）：属于车机右侧 62% 分栏的局部视图切换，保留布尔 signal，并在 `currentRoute() === "home" && showDrivingLyrics()` 时按需挂载 `BackHandler`。
>   - 移动端全宽搜索栏（`showMobileSearch`）：保留局部展开态，并在 `currentRoute() === "home" && showMobileSearch()` 时同步按需挂载 `BackHandler` 以支持返回键一键收起搜索栏。

> [!NOTE]
> **自定义顶栏与安全区保持不变**
> - 所有 `<NavPage>` 显式设置 `headerVisible={false}`，继续沿用赛博 HUD 自定义 `TopBar` 与 `MobileSettingsHeader`（以及桌面端无边框窗口拖拽和窗口控制按钮）。
> - 已核实 `nsh-platform-android` 的 `SafeInsets.screenTop` 实现：当 `headerVisible={false}` 时会保留完整 `safeTop`，与现有 `surfaceSafeArea()` 逻辑完全兼容，不会出现安全区叠加或状态栏遮挡。
> - 车机模式（`Car`）下 `NavPage` 的 `animation` 设为 `"none"`，严格遵循低干扰驾驶安全规范；`Mobile` / `Desktop` 使用 `"slide"` 原生侧滑转场。

---

## 架构流转示意

```mermaid
flowchart TD
    A["用户触发返回 (系统返回键 / 预测性返回手势 / Alt+Left / 鼠标侧键 / Escape)"] --> B{"是否存在打开的原生 Sheet/Dialog?<br/>(全屏播放页 / 收藏夹抽屉)"}
    B -- 是 --> C["原生 Modal 优先关闭 Sheet"]
    B -- 否 --> D{"当前为 home 路由且打开了页内局部态?<br/>(车机大字歌词 / 移动端搜索栏)"}
    D -- 是 --> E["按需挂载的 BackHandler 拦截并关闭"]
    D -- 否 --> F{"NavStack 栈深 > 1?<br/>(例如处于 settings 页)"}
    F -- 是 --> G["NavStack 原生出栈 (Android 预测返回 / 桌面快捷键)"]
    F -- 否 --> H["交还系统 (Android 原生返回桌面预测动画)"]
```

---

## 变更清单

### 1. 路由状态管理（Store 层）

#### [MODIFY] [uiState.ts](../../ui/store/uiState.ts)

- 从 `nsh/base` 引入 `createNavStack` 与 `type NavStackState`。
- 导出路由类型 `export type AppRoute = "home" | "settings";`。
- 移除 `showAccountPanel: Signal<boolean>`、`toggleAccountPanel()`、`closeAccountPanel()`，替换为基于 `NavStackState<AppRoute>` 的路由控制接口：

```ts
import { signal, type Signal } from "nsh";
import { createNavStack, type NavStackState } from "nsh/base";

export type AppRoute = "home" | "settings";

export class UiState {
  readonly nav: NavStackState<AppRoute> = createNavStack<AppRoute>(["home"]);
  // 其余局内 UI signals（showLyricsDrawer / showDrivingLyrics / showMobileSheet 等）保持不变

  currentRoute(): AppRoute {
    const routes = this.nav.routes();
    return routes[routes.length - 1] ?? "home";
  }

  isSettingsOpen(): boolean {
    return this.currentRoute() === "settings";
  }

  openSettings(): void {
    if (this.currentRoute() !== "settings") {
      this.nav.push("settings");
    }
  }

  closeSettings(): void {
    if (this.currentRoute() === "settings") {
      this.nav.pop();
    } else if (this.nav.routes().includes("settings")) {
      this.nav.remove("settings");
    }
  }

  toggleSettings(): void {
    if (this.isSettingsOpen()) {
      this.closeSettings();
    } else {
      this.openSettings();
    }
  }
}
```

> 幂等性保证：`openSettings()` 先检查栈顶避免重复入栈；`closeSettings()` 在栈顶为 `"settings"` 时调用 `pop()` 触发原生退场动画，若未来扩展多层路由也能安全兜底 `remove("settings")`。

---

### 2. 认证控制器联动

#### [MODIFY] [auth.ts](../../ui/store/auth.ts)

- 第 278 行扫码登录确认成功后，将 `this.store.ui.closeAccountPanel();` 替换为 `this.store.ui.closeSettings();`，通过 `NavStack.pop()` 返回播放器主页。

---

### 3. 根组件路由栈与按需 `BackHandler`

#### [MODIFY] [App.tsx](../../App.tsx)

- 从 `nsh` 引入 `effect`；从 `nsh/base` 引入 `NavPage`、`NavStack`。
- 用 `<NavStack state={store.ui.nav} testID="app-nav-stack" style={{ flex: 1 }}>` 替换原有的三元条件渲染：
  - `route === "home"`：渲染 `<NavPage testID="route-home" headerVisible={false} contentBackground={false} style={{ flex: 1, backgroundColor: palette().surface }}>`，内部包含 `<TopBar store={store} layout={effectiveLayout} />` + 按 `effectiveLayout()` 分发的 `CarLayout` / `MobileLayout` / `DesktopLayout`。
  - `route === "settings"`：渲染 `<NavPage testID="route-settings" headerVisible={false} contentBackground={false} animation={effectiveLayout() === "Car" ? "none" : "slide"} style={{ flex: 1, backgroundColor: palette().surface }}>`，内部按 `effectiveLayout()` 分发：
    - `Mobile`：`<MobileSettingsPanel store={store} layout={effectiveLayout} />`（自带 `MobileSettingsHeader`）。
    - `Desktop` / `Car`：`<TopBar store={store} layout={effectiveLayout} inSettings />` + `<AccountPanel store={store} layout={effectiveLayout} />`。
- 将常驻 `BackHandler.on("press", ...)` 改为响应式 `effect` 按需挂载：

```tsx
// 仅在主页存在页内局部态（车机大字歌词 / 移动端搜索栏）时按需挂载 BackHandler，
// 其余场景完全交由原生 Sheet 与 NavStack 接管，保留 Android 14+ 预测性返回手势。
effect(() => {
  if (platform.desktop) return;
  const needsBack =
    store.ui.currentRoute() === "home" &&
    (store.ui.showDrivingLyrics() || store.ui.showMobileSearch());
  if (!needsBack) return;

  try {
    const offBack = BackHandler.on("press", () => {
      if (store.ui.showMobileSearch()) {
        store.ui.closeMobileSearch();
        return true;
      }
      if (store.ui.showDrivingLyrics()) {
        store.ui.closeDrivingLyrics();
        return true;
      }
      return false;
    });
    return () => offBack();
  } catch {
    return undefined;
  }
});
```

---

### 4. 顶栏组件解耦（消除转场期间的状态闪烁）

#### [MODIFY] [topBar.tsx](../../ui/components/topBar.tsx)

- 在 `TopBarProps` 中新增可选属性 `inSettings?: boolean`（默认 `false`），由所属 `NavPage` 静态传入，而非读取全局路由态。
  - **原因**：在 `NavStack` 侧滑返回或预测性返回拖动期间，`"home"` 与 `"settings"` 两个页面会同时可见；如果 `"home"` 页里的 `TopBar` 读取全局 `isSettingsOpen()`，在手势拖动过程中底层顶栏会错误显示「返回播放器」并在动画结束后闪烁跳变。改为 `inSettings` props 后，两页顶栏各自稳定渲染，零闪烁。
- 将按钮点击事件更新为：
  - `inSettings` 为 `true` 时调用 `props.store.ui.closeSettings()`；
  - `inSettings` 为 `false` 时调用 `props.store.ui.openSettings()`。

#### [MODIFY] [mobileSettingsHeader.tsx](../../ui/mobile/mobileSettingsHeader.tsx)

- 左上角 `ArrowBack` 返回按钮的 `onPress` 从 `props.store.ui.closeAccountPanel()` 更新为 `props.store.ui.closeSettings()`。

#### [MODIFY] [mobileLayout.tsx](../../ui/mobile/mobileLayout.tsx)

- 同步更新文件顶部注释（原注释提及“协同 Android `BackHandler`”，调整为说明由原生 `<Sheet>` 与 `<NavStack>` 协同处理返回）。

---

### 5. 自动化测试覆盖

#### [MODIFY] [App.test.tsx](../../App.test.tsx)

- 保持现有 2 个核心测试（三端布局与设置页校验、Android 安全区校验）继续通过。
- 新增路由栈专项测试，覆盖：
  1. **原生返回出栈（`app.back()`）**：在 Android 和 Windows 平台下打开设置页后，调用 `await app.back()` 能直接从 `"settings"` 出栈回到 `"home"`；回到栈底后再次 `app.back()` 正确抛出 `ERR_NSH_TEST_NO_BACK`（证明无常驻 `BackHandler` 拦截首页退出）。
  2. **模态优先于路由栈**：在移动端首页打开全屏播放 `<Sheet>` 或收藏夹抽屉后，`await app.back()` 关闭 `<Sheet>` 并留在首页；打开移动端搜索栏后，`await app.back()` 收起搜索栏。
  3. **跨布局动态切换**：在 `"settings"` 路由内切换布局模式（如桌面设置页 <-> 移动端设置页）后再返回，路由栈保持一致且页面不崩溃。
  4. **车机大字歌词返回与路由隔离**：车机打开大字歌词后 `app.back()` 收起歌词；若大字歌词打开期间进入 `"settings"`，第一次 `app.back()` 应先退出 `"settings"` 路由，再一次 `app.back()` 才收起大字歌词。

---

## 验证计划

### 自动化检查（改造完成后一次性定向执行）

按照项目 [AGENTS.md](../../AGENTS.md) 的门禁规范执行：

```powershell
# 1. TypeScript / NSH 类型与编译检查
nsh check

# 2. UI 集成与路由返回自动化测试（含 App.test.tsx、config.test.ts、queue.test.ts）
nsh test

# 3. 架构守卫测试（含单文件 500 行上限与车机安全守卫）
cargo test -p yugutou-music-native --test architecture_guards
```

### 手工验证清单

1. **Android 真机 / 模拟器**：
   - 在首页触发系统侧滑返回手势，确认系统显示原生返回桌面预览（不被空 `BackHandler` 拦死）。
   - 进入设置页后，分别测试：点击左上角返回键、轻按系统返回键、Android 14+ 侧滑预测性返回手势（慢拖确认可看到底层主页且主页顶栏不闪烁、松手取消不退出、拖过阈值平滑返回，且原曲目列表滚动位置保留）。
   - 打开播放 `<Sheet>` / 收藏夹抽屉后侧滑返回，确认正常关闭抽屉且不误退应用。
2. **Windows 桌面端**：
   - 无边框窗口下进入设置页，验证顶栏拖拽、最小化/最大化/关闭按钮均正常。
   - 验证 `Alt+Left`、鼠标侧键返回、`Escape` 可从设置页返回播放器主页，且在搜索框聚焦时按 `Escape` 不误触页面返回。
3. **车机模式（BYD Seal 06 EV 12.8"）**：
   - 切入设置页确认无侧滑动画（`animation="none"`），大字驾驶歌词态返回键行为符合预期。
