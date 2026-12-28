> **[ARCHIVED]** 本文档为已完成功能的历史实现记录，仅作人类归档参考；请勿将其视为当前代码规格或新增开发约束。

# 动效同步计划：Stitch `9245064771937931982` → `YugutouMusic`（NSH 0.11）

## 目标

将 Stitch 设计稿 `9245064771937931982`（**Cross-Platform Player UI Redesign**，更新时间 `2026-12-24T11:35:05Z`）中新增的动效与微交互，基于 **NSH 0.11 真实支持且已核实的 API** 落地到 `YugutouMusic` 三端（Windows 桌面、海豹 06EV 车机、Android 手机），并统一遵循系统 `reduce_motion()` 设置。

---

## 一、NSH 0.11 动画能力与边界（源码核查结论）

基于本地 `nsh-core-0.11.0` 与 `nsh-base-0.11.0` 源码确认：

### 可直接使用的 API
- **声明式过渡（`Styled` trait）**：
  - `.transition()` / `.transition_colors()` / `.transition_opacity()` / `.transition_transform()` / `.transition_all()`
  - `.duration(ms)`、`.ease_out()` / `.ease_in_out()` / `.ease_bezier(x1, y1, x2, y2)` / `.ease_spring(spring)`
  - `.origin_bottom()` / `.origin_center()` / `.origin_top()` 等锚点方法
  - `.scale(f)` / `.scale_y(f)` / `.translate_x(len)` / `.translate_y(len)` / `.opacity(f)`
  - `.pointer_events(impl IntoReactive<PointerEvents>)`
- **原生动画图（UI 线程逐帧驱动，无跨线程往返）**：
  - `animated_value(f32)`、`Animation::sequence` / `parallel` / `stagger` / `delay` / `looped(None)`
  - `Timing::new(ms, easing)`、`Easing::Bezier(...)` / `Easing::EaseOut` / `Easing::EaseInOut`
  - `Motion` / `MotionSpec` + `.bind_motion(&motion)`
  - `.bind_opacity(&val)`、`.bind_transform(nsh_core::TransformKind::*, &val)`、`.bind_translate_x` / `.bind_translate_y` / `.bind_scale` / `.bind_rotate`
- **布局与无障碍**：
  - `ElementRef::animate_layout(nsh_core::element::LayoutTransition)` / `animate_layout(LayoutAnimation)`
  - `reduce_motion() -> bool`（已导出至 `nsh_core::prelude`）
  - `effect(...)` + `cleanup(...)`（用于监听信号驱动动画并在卸载时停止循环）

### 已确认的边界限制与替代方案
> [!WARNING]
> 1. **`KeyframeAnimation` 不支持自定义关键帧**：只接收内置 `Keyframes` 枚举（`Spin` / `Ping` / `Pulse` / `Bounce`），无法直接写 CSS `@keyframes eqPulse`。
>    - **方案**：改用 `animated_value(0.35)` + `Animation::sequence([Timing::new(450.0, Easing::EaseInOut) → 1.0, Timing::new(450.0, Easing::EaseInOut) → 0.35]).looped(None)`，配合 `.origin_bottom()` 与 `.bind_transform(TransformKind::ScaleY, &val)` 实现 60fps 原生脉动。
> 2. **`TransitionProps` 不覆盖 `width` 与 `border_radius`**：仅支持颜色、`opacity`、`shadow`、`transform`、`clip_path`、`mask`、`filter`。
>    - **方案**：
>      - 桌面歌词抽屉收展（`290px ↔ 0`）：使用 `ElementRef::animate_layout(LayoutTransition)` 配合内部 `opacity + translate_x(24px)`；或采用右侧绝对定位浮层仅做纯 GPU `opacity + translate_x` 滑入/淡出（见文末待确认 #1）。
>      - 手机全屏 Sheet 圆角（`24px ↔ 0px`）：展开时固定或按状态切换圆角，视觉主体由 `.origin_bottom()` + `translate_y + scale + opacity` 完成平滑过渡。
> 3. **现有 `when(...)` 直接挂载/卸载会导致无退出动画**：如 [desktop.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/desktop.rs#L138-L139)、[car.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/car.rs#L103-L160) 与 [mod.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/mod.rs#L101-L108) 当前都用 `when(...)`。
>    - **方案**：需要退出/交叉过渡的层改为**常驻视图树**，用响应式 `opacity` + `transform` + `pointer_events(PointerEvents::None / Auto)` 控制显隐与可点击性，中途反向操作也能丝滑打断，不闪烁。

---

## 二、动效 Token 统一（`src/theme_tokens.rs`）

对照 Stitch Design System，新增统一常量与小辅助方法（避免各文件散落魔法数字）：

| Token 常量 | 值 | 用途 |
|---|---|---|
| `MOTION_STATE_MS` | `120.0` | 按压、滑块拇指、hover 状态切换（`ease_out`） |
| `MOTION_ENTER_MS` | `260.0` | 抽屉滑入、舞台切入（`cubic-bezier(0.2, 0, 0, 1)`） |
| `MOTION_EXIT_MS` | `180.0` | 退出过渡（`cubic-bezier(0.3, 0, 1, 1)`） |
| `MOTION_SHEET_MS` | `320.0` | 手机全屏 Sheet 三层联动（`cubic-bezier(0.2, 0, 0, 1)`） |
| `EASE_EMPHASIZED_DECEL` | `(0.2, 0.0, 0.0, 1.0)` | 对应 `surface-enter` |
| `EASE_EMPHASIZED_ACCEL` | `(0.3, 0.0, 1.0, 1.0)` | 对应 `surface-exit` |

同时提供辅助函数（内部检查 `reduce_motion()`，开启时返回 `0.0` 或直接设终值）：
- `effective_duration(ms: f32) -> f32`
- `press_scale_style` 约定：统一 `.active(|s| s.scale(0.95).opacity(0.82))` 替代纯 `.opacity(...)`

---

## 三、分项改动映射

### 1. 均衡器 3 柱脉动 `eqPulse`（[theme_tokens.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/theme_tokens.rs#L294-L307)）
- 现状：`eq_bar` 根据播放状态直接切换静态 `h(16 * ratio)`。
- 改动：
  - 每个可见的 3 柱指示器创建 3 个 `animated_value(0.4)`，使用 `TransformKind::ScaleY` + `.origin_bottom()` 绑定到固定高度 `16px` 的竖条上。
  - 用 `effect` 监听 `(active, playing)`：
    - `playing && !reduce_motion()` → 启动 3 个带错峰延迟（`0ms / 200ms / 450ms`）的 `Animation::sequence([delay, looped_pulse])`（`0.35 ↔ 1.0`，单程 `450ms EaseInOut`）。
    - 暂停或 `reduce_motion()` → `stop()` 并将 3 柱平滑回到 `0.4`（暂停态冻结）或 `0.55 / 1.0 / 0.72`（静态展示）。
  - 注册 `cleanup(...)` 停止 3 个 `Animation`，防止列表滚动/切歌卸载后残留动画句柄。
- 注：如果列表行数多，只在 `active == true`（当前曲目行）的 `when(...)` 内部创建 `animated_value`，整张歌单同时最多只有 **1 组（3 个值）** 在跑动画。

### 2. 滑块拇指与按钮按压反馈（[components.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/components.rs#L34-L178)）
- 进度条/音量条拇指：`progress_slider` / `volume_slider` 已含 `transition hover:scale-125 active:scale-125`；核对三端数值：
  - 桌面 / 手机：`hover/active scale(1.25)`，补齐 `duration-[120ms] ease-out`。
  - 车机 `thick = true`：`active:scale-[1.2]`（避免驾驶时过于夸张），补齐 `duration-[120ms] ease-out`。
- `primary_pill_btn`、`secondary_pill_btn`、`icon_btn`：补充 `.duration(effective_duration(MOTION_STATE_MS)).ease_out()` 与 `.active(|s| s.scale(0.95).opacity(0.82))`。
- 车机大按钮（[car.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/car.rs#L190-L275)）同步补充 `active(|s| s.scale(0.95).opacity(0.82))` 和 `120ms ease-out`。

### 3. Windows 桌面端（[desktop.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/desktop.rs)）
- **右侧歌词抽屉滑入/淡出**：
  - 现状：`when(show_lyrics_drawer, render_desktop_lyrics_drawer)` 硬切挂载/卸载。
  - 改动（二选一，推荐方案 A）：
    - **方案 A（纯 GPU 浮层，推荐）**：抽屉改为右侧 `absolute` 覆盖层（或列表右侧预留弹性空间 + `ElementRef::animate_layout`），常驻挂载；开关时用 `.transition_transform()`/`transition_opacity()` 配合 `.duration(260.0 / 180.0).ease_bezier(0.2, 0.0, 0.0, 1.0)`，在 `translate_x(24px) + opacity(0.0)` 与 `translate_x(0) + opacity(1.0)` 之间过渡，并同步切换 `pointer_events`。
    - **方案 B（推挤布局）**：对抽屉父容器使用 `ElementRef::animate_layout(LayoutTransition)`，收起时宽 `0` + 内部内容 `translate_x(24px) + opacity(0.0)`。
- **拖动进度条悬浮时间戳气泡（`#scrub-tooltip`）**：
  - 利用现有 `store.scrub_preview_secs: Signal<Option<u64>>`（无需新增信号！）。
  - 在 [desktop.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/desktop.rs#L320-L345) 进度条容器上设 `.relative()`，在其上方叠加绝对定位气泡：当 `scrub_preview_secs.get()` 为 `Some(secs)` 时显示（`opacity: 1, translate_y(0)`），水平偏移按 `secs / duration` 百分比计算（并 clamp 在轨道宽度内），松手 `on_change_end` 清空 `scrub_preview_secs` 后淡出隐藏。
  - 注：需确保桌面进度条容器拿到可用宽度（或用 `left(pct)` 减去半宽 `24px` 近似定位；若 NSH `on_layout` 需要精确夹紧，可用 `ElementRef` 缓存轨道宽度）。

### 4. 海豹 06EV 车机驾驶模式（[car.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/car.rs)）
- **封面播放态呼吸缩放**：
  - 给 `cover_art_reactive(..., 210.0, 18.0, None)` 外包一层 `view()`：
    - `.origin_center().transition_transform().duration(effective_duration(260.0)).ease_bezier(0.2, 0.0, 0.0, 1.0)`
    - `.scale(move || if s.is_playing.get() { 1.0 } else { 0.94 })`
- **封面 ↔ 歌词舞台交叉切换**：
  - 现状：`when(!show_driving_lyrics, ...).otherwise(lyrics_view(...))` 硬切。
  - 改动：舞台容器设为 `.relative().flex_1()`，封面 pane 与歌词 pane 均常驻 `absolute inset-0`（重叠），分别绑定：
    - `.transition_all().duration(effective_duration(240.0)).ease_bezier(0.2, 0.0, 0.0, 1.0)`
    - 可见：`opacity(1.0)`、`translate_y(px(0.0))`、`scale(1.0)`、`pointer_events(PointerEvents::Auto)`
    - 隐藏：`opacity(0.0)`、`translate_y(px(10.0))`、`scale(0.98)`、`pointer_events(PointerEvents::None)`

### 5. Android 手机端（[mobile.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/mobile.rs) + [mod.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/mod.rs)）
- **全屏播放器三层联动编排（核心改动）**：
  - 现状：底层壳在 `mod.rs` 内、迷你条在 `mobile.rs` 内，Sheet 用 `when(...)` 挂载在 `mod.rs` 顶层，三者互不联动且无退出动画。
  - 改动：
    1. **底层壳（`.main-shell-backdrop`）**（[mod.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/mod.rs#L68-L100)）：当 `show_mobile_sheet && layout == Mobile && !show_account_panel` 时：
       - `.origin_top().transition_all().duration(effective_duration(320.0)).ease_bezier(0.2, 0.0, 0.0, 1.0)`
       - `scale(0.95)`、`opacity(0.4)`、`pointer_events(PointerEvents::None)`；关闭时恢复 `1.0 / 1.0 / Auto`。
    2. **底部迷你条（`.mini-bar-dock`）**（[mobile.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/mobile.rs#L139-L237)）：
       - 随 `show_mobile_sheet`：`translate_y(-28px) + scale(1.03) + opacity(0.0)` ↔ `translate_y(0) + scale(1.0) + opacity(1.0)`（`280ms` + `cubic-bezier(0.2, 0, 0, 1)`）。
       - **新增迷你条底部细进度条（`#mini-progress-bar`）**：`h(px(2.0))` 贴底，宽度随 `effective_position_secs / duration_secs` 实时同步。
    3. **全屏 Sheet（`.sheet-panel`）**（[mod.rs](file:///d:/wwwwwwwwwwj/YugutouMusic/src/ui/mod.rs#L101-L108)）：
       - 从 `when(...)` 改为**仅在 `layout == Mobile && !show_account_panel` 时常驻挂载**，由 `show_mobile_sheet` 响应式驱动：
       - `.origin_bottom().transition_all().duration(effective_duration(320.0)).ease_bezier(0.2, 0.0, 0.0, 1.0)`
       - 关闭：`translate_y(px(560.0))`（或基于 `window().height - 84.0` 动态计算）、`scale(0.94)`、`opacity(0.0)`、`rounded(px(24.0))`、`pointer_events(PointerEvents::None)`
       - 打开：`translate_y(px(0.0))`、`scale(1.0)`、`opacity(1.0)`、`rounded(px(0.0))`、`pointer_events(PointerEvents::Auto)`
       - 注意：不要在 `show_mobile_sheet == false` 时覆盖系统返回键逻辑，点击背景或收起按钮关闭。
- **Sheet 内封面播放态缩放**：同车机端，播放 `1.0` ↔ 暂停 `0.94`（`260ms`）。
- **Sheet 内封面 ↔ 歌词舞台切换**：同车机端，两 pane 常驻叠加，`220ms`、`opacity` + `translate_y(12px) scale(0.98)`。

---

## 四、实施顺序

1. **阶段 1（公共层）**：`src/theme_tokens.rs`（动效 Token + `eq_bar` 原生脉动动画）与 `src/ui/components.rs`（滑块拇指与按钮按压缩放）。
2. **阶段 2（桌面端）**：`src/ui/desktop.rs`（歌词抽屉滑入/淡出 + 进度条拖拽时间戳气泡）。
3. **阶段 3（车机端）**：`src/ui/car.rs`（封面呼吸缩放 + 封面/歌词舞台切换 + 大按钮按压缩放）。
4. **阶段 4（手机端）**：`src/ui/mod.rs` + `src/ui/mobile.rs`（三层联动编排 + 迷你条进度条 + 封面缩放 + 舞台切换）。

---

## 五、验证计划

- **定向检查**：收尾后运行一次定向 `cargo check --workspace` 及 Windows 桌面端实际运行验证（`nsh` / 桌面窗口），不跑无关联全量测试。
- **人工验收要点**：
  1. 播放中当前曲目 `eq_bar` 3 柱错峰起伏，暂停立即静止；切歌/滚动不泄漏动画。
  2. 桌面端点击歌词按钮，抽屉平滑滑入/淡出（且开关中途快速连点无闪烁）；拖动进度条出现跟随的时间戳气泡，松手消失。
  3. 车机端播放/暂停封面平滑缩放 `1.0 ↔ 0.94`；切换封面/歌词交叉过渡柔和无闪白。
  4. 手机端（可在桌面切到手机布局档位预览）：展开/收起播放页时，底层壳缩小变暗、迷你条上浮淡出、全屏 Sheet 从底部带缩放展开，迷你条底部细进度条实时推进。
  5. 开启系统“减少动态效果”后，所有动效即时落至终态、无持续循环。

---

## 六、待确认

1. **桌面歌词抽屉方案**：更倾向 **方案 A（右侧浮层，纯 GPU `translate_x + opacity`，最丝滑）**，还是 **方案 B（推挤列表宽度，`animate_layout` + `opacity`，与现有布局完全一致）**？
2. **是否同步落地**：确认后我将按阶段 1 → 4 一次完成，还是先只做公共层 + 桌面端验收？
