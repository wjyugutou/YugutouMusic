> **[ARCHIVED]** 本文档为已完成功能的历史实现记录，仅作人类归档参考；请勿将其视为当前代码规格或新增开发约束。

# 赛博朋克 HUD UI 重构方案与 NativeShell 0.11 组件映射表

> **阶段 1 交付物（调研与规划）** — 待确认后再开始阶段 2/3 编码实施。
> - **Stitch 设计稿**：`projects/12619501898528857183`（*Cyber-HUD 音乐播放器 UI 设计*，含 1 份 Design System + 4 个 Screen）
> - **NativeShell 版本**：`nsh-core = "0.11.0"`、`nsh-base = "0.11.0"`、`nsh-platform-* = "0.11.0"`（已对照本地 Cargo registry 源码逐项核实）
> - **业务红线**：`crates/yugutou-music-core/`、`src/store/{auth,library,lyrics,playback}.rs` 核心播放/缓存/鉴权/歌词/队列数据流 **零改动**；`App.test.tsx` 全部文案锚点完整保留。

---

## 一、前置校验结论

### 1.1 Stitch 设计稿可读性检查（已通过）
已通过 Stitch MCP 完整读取项目 `12619501898528857183` 的 Design System 与全部 4 个页面的完整 HTML/CSS 规范：
1. **Design System**：`鱼骨头播放器 — Tactical Cyber-HUD`（碳黑四层阶梯、电光青/赛博黄/霓虹品红、45° 切角、1px 科技描边、Space Grotesk / Noto Sans SC / Space Mono 排版、动效曲线）。
2. **Screen 1**：`Windows 桌面播放器`（1280×1024）— 三栏工作台 + 右侧纯净歌词栏 + 84px 底部全局播控。
3. **Screen 2**：`海豹06EV 车机驾驶模式`（1280×884）— 左 38% 大播控仪表 + 右 62% 高对比大触控曲目表 + 显式底部安全区。
4. **Screen 3**：`Android 移动端 — 收藏夹列表页`（390×884）— 横向胶囊 + 右侧固定抽屉按钮 + 悬浮迷你播控卡 + 毛玻璃全部收藏夹抽屉。
5. **Screen 4**：`Android 移动端 — 全屏正在播放页`（390×884）— HUD 四角准星封面 + 2–3 行实时歌词预览 + 霓虹品红收藏 + 进度条 + 切角主播放键。

### 1.2 NativeShell 0.11.0 真实能力与不支持项红线

已核查本地 `nsh-core-0.11.0` 与 `nsh-base-0.11.0` 源码，确认所有将使用的 API 均为真实导出：

| 维度 | 真实可用 API（已源码核实） | 边界限制 / 不支持项（红线） | 应对方案 |
| --- | --- | --- | --- |
| **无头交互组件 (`nsh_base`)** | `button()`, `toggle()`, `toggle_group()`, `toolbar()`, `toolbar_group()`, `toolbar_separator()`, `tabs()`, `tab()`, `slider()`, `progress()`, `sheet()`, `collapsible()`, `tooltip()`, `popover()`, `scrollbar()` | `nsh_base` 所有组件均为 **headless**（无内置外观），且**没有**内置 `Badge` / `Tag` / `Card` / 通用 `Divider` | 使用 `nsh_base` 承担交互/无障碍/键盘导航/手势行为，通过统一 `theme_tokens` 施加 Cyber-HUD 样式；轻量封装 `cyber_badge`、`hud_card`、`chamfer_button` |
| **45° 切角造型** | `Styled::clip_path("polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px)")`（底层支持 `polygon()` 与 `calc()` 及命中测试） | **限制 1**：不支持 `circle()` / `ellipse()` / SVG `path()`；**限制 2**：`clip_path` 会裁切元素自身的 `box-shadow` 与 `border` | 实心电光青切角主按钮：外层包一层不裁切容器施加电光青微发光 `shadow`，内层施加 `clip_path`；带 1px 切角描边的次按钮用 `canvas` 轻量绘制斜角边框或使用 `rounded(px(4.0))` 锐利小圆角 |
| **微发光 & 阴影** | `Styled::shadow([BoxShadow { offset_x, offset_y, blur, spread, color, inset }])`、`.ring()` / `.ring_color()` | 仅主播放按钮、进度轨道、悬停/按压态克制使用，禁止大面积泛光 | 在 `theme_tokens` 中封装 `glow_primary()`（`0 0 12px rgba(0,240,255,0.28)`）与 `glow_track()`（`0 0 10px rgba(0,240,255,0.45)`） |
| **歌词渐变遮罩 & 毛玻璃** | `Styled::mask_linear(angle, stops)`、`Styled::backdrop_blur(px(12.0))` | `mask_linear` 在 GPUI 后端不绘制（Windows Direct2D 与 Android 均已实现） | 桌面端歌词视口使用 `mask_linear` 实现上下 18% 渐隐；移动端抽屉使用 `bg(surface_panel().opacity(0.92)).backdrop_blur(px(12.0))` |
| **频谱/微动效** | `animated_value(f32)` + `Animation::timing / sequence / delay / looped` + `.bind_transform(TransformKind::ScaleY, &val)`；`Styled::transition_all().duration(...).ease_out()` | `KeyframeAnimation` 仅内置 `Spin / Ping / Pulse / Bounce` 4 种预设，不支持自定义 `@keyframes`；`TransitionProps` 不覆盖 `width` / `height` 动画 | 桌面/移动端 3 柱频谱沿用 `AnimatedValue` + `ScaleY` 原生 UI 线程驱动（按 Stitch 参数 `680ms / 520ms / 760ms`，宽度 `2px`、间距 `2px`）；**车机端完全禁用循环动画** |
| **安全区 Insets** | `safe_area()`、`.p_safe_area()`、`.pb_safe_area_plus(px(32.0))` | 比亚迪海豹 06EV DiLink 系统底栏可能不完全上报系统 inset | 车机端使用 `.pb_safe_area_plus(px(32.0))`（至少 32px）且左侧播控面板底部额外留 `32px` 内边距，双重防误触 |
| **等宽数字与字体** | `.tabular_nums()`、`.font_family(...)`、`nsh_base::Theme` / `nsh_core::element::Tokens` | 本地未打包第三方 `.ttf` 字体文件 | 为等宽元素设置 `.tabular_nums()` + 系统等宽字体回退栈（`"Space Mono, Cascadia Mono, Consolas, monospace"`）；中文标题走系统清晰无衬线栈 |

---

## 二、统一 Design Tokens 规划（阶段 2.1）

重构 `src/theme_tokens.rs` 为 **Tactical Cyber-HUD** 单一事实源，彻底消除视图文件中的硬编码十六进制色值（包括 `src/ui/components.rs` 中 `slider` 的硬编码 `#89CEFF` / `#30353A`）。

### 2.1 四层背景色阶与语义色板

| Token 名称 | Hex 值 | 语义与用途 |
| --- | --- | --- |
| `bg_surface()` | `#0A0C10` | L0 最底层视口画布 |
| `bg_surface_panel()` | `#11151C` | L1 顶栏、侧栏、歌词栏、底部播控栏、车机/移动端功能面板 |
| `bg_surface_card()` | `#181E29` | L2 交互卡片、普通按钮底色、滑块轨道、行 Hover 背景 |
| `bg_surface_selected()` | `#0F2730` | L3 选中行 / 正在播放行底色（`#00F0FF` 12% 叠加），配左侧 `3px/4px` 电光青指示条 |
| `primary()` | `#00F0FF` | 电光青主交互色（主播放键、已播放进度、激活行高亮、聚焦描边） |
| `on_primary()` | `#0A0C10` | 电光青背景上的深黑前景文字/图标 |
| `secondary()` | `#FCEE0A` | 赛博黄状态徽章（`多P` 角标、车机模式徽章、`SYNCED` 状态提示） |
| `tertiary()` | `#FF2A85` | 霓虹品红（红心收藏激活态、危险关闭悬停提示） |
| `outline()` | `#232C3D` | 1px 锐利结构描边（桌面/移动端面板与卡片边界） |
| `outline_bright()` | `#384661` | 高对比结构描边（车机强光抗反射卡片/按钮/列表行边框、封面战术框） |
| `on_surface()` | `#F0F4F8` | 主文字（歌名、标题、主按钮标签） |
| `on_surface_variant()` | `#94A3B8` | 次要文字（桌面/移动端艺人、元数据、非激活歌词） |
| `on_surface_hud()` | `#BCC8D8` | 车机驾驶模式高对比次要文字（60–80cm 白天强光可读） |
| `error_color()` | `#FF5449` | 错误提示与破坏性操作反馈 |

### 2.2 几何、字号、状态与动效规范

- **圆角刻度（克制锐利）**：`RADIUS_NONE = 0.0`、`RADIUS_SM = 2.0`（角标/封面/徽章）、`RADIUS_DEFAULT = 4.0`（卡片/列表行/输入框/次按钮）、`RADIUS_MD = 6.0`、`RADIUS_LG = 8.0`（抽屉顶部）、`RADIUS_FULL = 9999.0`（收藏夹胶囊筛选 Chip）。
- **45° 切角常量**：
  - `CHAMFER_MD`: `"polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px)"`（桌面/移动端主播放键、播放全部）
  - `CHAMFER_LG`: `"polygon(10px 0, 100% 0, 100% calc(100% - 10px), calc(100% - 10px) 100%, 0 100%, 0 10px)"`（车机主播控键、移动端 64px 全屏播放键）
  - `CHAMFER_SM`: `"polygon(5px 0, 100% 0, 100% calc(100% - 5px), calc(100% - 5px) 100%, 0 100%, 0 5px)"`（小型状态徽章、迷你播控播放键、车机上下首键）
- **四态统一交互规范**：
  - `Default`：背景取对应阶梯色 + `1px solid outline()`（车机为 `outline_bright()`）。
  - `Hover`：列表行切 `bg_surface_card()` + 左侧 `3px` 电光青亮起；按钮切 `border_color(primary())` + `glow_primary()`（120–180ms `ease_out`）。
  - `Active`：统一 `.active(|s| s.scale(0.96))`（车机大按钮 `scale(0.95)` + 电光青高亮外环 `ring`），干脆利落。
  - `Playing / Selected`：行底色 `bg_surface_selected()` + 左侧 `3px`（车机 `4px`）`primary()` 实色竖条 + 歌名/时长切 `primary()`；桌面与移动端显示 3 柱跳动频谱，车机端显示静态电光青均衡器图标。
- **动效常量**：`MOTION_STATE_MS = 120.0`、`MOTION_ENTER_MS = 200.0`、`MOTION_EXIT_MS = 140.0`、`MOTION_SHEET_MS = 320.0`，全部经过 `effective_duration(...)` 响应 `reduce_motion()`。

---

## 三、NativeShell 官方组件映射表

### 3.1 公共高频组件（阶段 2.2）

| 逻辑组件 | 采用的 NSH 官方组件 | 是否需轻量封装 | Cyber-HUD 实现要点 |
| --- | --- | --- | --- |
| **切角主按钮** (`cyber_primary_btn`) | `nsh_base::button()` | 轻量封装 | 承载 `accessibility_label` / `disabled` / `on_press`；外层施加 `glow_primary()`，内层 `clip_path(CHAMFER_*)` + `bg(primary())` + `on_primary()` 文字/图标 |
| **描边次按钮 / 图标按钮** (`cyber_secondary_btn` / `cyber_icon_btn`) | `nsh_base::button()` + 可选 `nsh_base::tooltip()` | 轻量封装 | `1px solid outline()`、`rounded(4px)`、`hit_slop` 扩展触控区；桌面图标按钮附加 `tooltip()`；Hover 亮电光青描边，Active `scale(0.96)` |
| **状态切换按钮（红心 / 循环 / 随机 / 歌词开关 / 胶囊 Chip）** (`cyber_toggle_btn`) | `nsh_base::toggle()` | 轻量封装 | 原生 `pressed` / `aria-pressed` 语义；红心激活时切换 `tertiary()` (`#FF2A85`) 实心图标 + 单次轻弹缩放；胶囊 Chip 激活时切 `primary()` 底 + `on_primary()` 字 |
| **播控操作栏容器** | `nsh_base::toolbar()` + `toolbar_group()` | 直接使用 | 赋予播控区原生键盘方向键 roving focus 与 `AccessibilityRole::Toolbar` 语义 |
| **播放进度条 & 音量条** (`cyber_progress_slider` / `cyber_volume_slider`) | `nsh_base::slider()` | 轻量封装 | 通过 `theme_tokens` 集中定义样式类名/样式（清除硬编码颜色）；桌面底栏顶部细条 `3px` 轨道 + `20px` 透明热区 + 悬停/拖拽加粗至 `6px` + 悬浮等宽时间气泡；车机端 `8px` 高对比加粗轨道 + `24px` 拇指 |
| **线性进度指示条（缓存池容量 / 手机迷你条底线）** | `nsh_base::progress()` | 直接使用 | 替换现有手写双层 `view().w(relative(...))`，获得原生 `Progressbar` 无障碍语义 |
| **移动端底部抽屉（全部收藏夹 / 全屏播放页）** | `nsh_base::sheet()`（抽屉）+ 联动常驻浮层/Sheet（全屏播放页） | 轻量封装 | 全部收藏夹采用 `nsh_base::sheet()`（`Placement::Bottom`、`close_on_backdrop_press`、`close_on_swipe`、`backdrop_blur(12px)`）；全屏播放页保留与迷你条的联动缩放/上滑过渡与 `on_back_press` |
| **微型状态角标 (`已缓存` / `多P` / `FLAC` / `BV号` / `HUD`)** (`cyber_badge`) | `view()` + `text()` | 轻量封装（`nsh_base` 无内置 Badge） | `rounded(2px)`、`font_mono` + `tabular_nums()`、`1px` 语义色半透明描边与 12–15% 底色（电光青：`已缓存/FLAC`；赛博黄：`多P/车机`；碳灰：`BV号`） |
| **3 柱频谱指示器** (`eq_indicator`) | `view()` + `animated_value` (`ScaleY`) | 轻量封装 | 3 根 `2px` 宽电光青竖条（`gap: 2px`），周期 `680ms / 520ms / 760ms`，仅在当前播放行且非车机模式下激活；暂停冻结至 `6px`；`cleanup` 自动停止 |
| **矢量图标 & 战术封面框** | `nsh_core::canvas()` + `Painter::fill_svg` | 扩展 `src/icons.rs` | 补充缺失图标：`Favorite`（实心红心）、`FavoriteBorder`（空心红心）、`MenuOpen`（展开全部收藏夹）、`OpenInFull`（全屏歌词）、`MoreHoriz` / `MoreVert`、`Add` |

---

### 3.2 Windows 桌面端区域映射（阶段 3.1，`src/ui/desktop.rs`）

| 区域 | Stitch 设计要点 | NSH 组件映射 | 相对现版的改动要点 |
| --- | --- | --- | --- |
| **顶栏 (`top_bar.rs`)** | `48px` 高 `#11151C` + `1px #232C3D` 底描边；左侧电光青切角标识 + `FISHBONE` + `鱼骨头播放器` + 状态徽章；右侧音质遥测胶囊 + 调试视图切换 + 账号入口 | `view()` + `nsh_base::toolbar()` + `nsh_base::button()` + `cyber_badge` | 保留 `鱼骨头播放器`、`视图:*`、`登录/设置` 等 `App.test.tsx` 锚点；统一换为 Cyber-HUD 锐利风格与等宽状态标签 |
| **左栏：收藏夹导航 (`240px`)** | `#11151C` + 右描边；顶部 `FAVORITES // 收藏夹列表` + 导入输入框；列表选中行 `#0F2730` + 左侧 `3px #00F0FF` 竖条 + 等宽曲目数；底部 `CACHE // 缓存池` 卡片含容量进度条 | `view()` + `scroll()` + `each()` + `nsh_core::element::input()` + `nsh_base::progress()` | 宽度由 `260px` 收紧至 `240px`；选中态改为 `#0F2730` + 左侧 3px 电光青条；缓存卡片接入 `nsh_base::progress()` 显示缓存占比/数量；保留 `收藏夹列表` 锚点文案 |
| **中栏：高密度曲目表 (`flex_1`)** | 歌单头（歌单名 + `SYNCED` 赛博黄标签 + 等宽统计 + 歌名清洗 + 切角电光青「播放全部」+ 搜索栏）；表头 `# / 曲目・UP主 / 标签与来源 / 时长`；`48px` 行高，左侧 `3px` 激活/悬停指示条，行号列播放中切 3 柱频谱，标签列放 `已缓存` / `多P`（点击触发 `expand_track_pages`） / `BV号` 角标槽位 | `scroll()` + `each()` + `nsh_base::button()` + `cyber_badge` + `eq_indicator` | **取消封面上的频谱遮罩**，将频谱移至左侧序号列（`#`）；新增微型角标槽位（`已缓存` 电光青、`{N}P` 赛博黄、`BV号` 等宽灰）；保持 `48px` 紧凑行高与零磁盘 I/O 热路径（复用现有 `cached_keys` 信号） |
| **右栏：纯净沉浸式滚动歌词 (`360px`)** | 融入三栏流式布局（可由底栏歌词按钮折叠/展开），`#11151C` + 左描边；顶部精简 `LYRICS // 实时同步歌词` + 来源标签 + 关闭按钮；**彻底移除重复的封面与歌名小卡片**；主视口应用 `mask_linear` 上下渐隐，当前句电光青加粗放大，非当前句 `#94A3B8`，点击任意句跳转 | `view()` + `scroll()` + `Styled::mask_linear()` + `nsh_base::button()` | 从原来的 `290px` 绝对定位悬浮遮挡改为 **360px 三栏原生流式列**（宽屏不遮挡右侧时长与角标），并彻底去掉重复封面/歌名卡 |
| **底部全局播控栏 (`84px`)** | 顶部通栏细进度条（默认 `3px` 轨道 + `20px` 拖拽热区，悬停/拖拽平滑加粗至 `6px` + 发光拇指 + 悬浮等宽时间预览气泡）；左区封面 + 歌名 + 霓虹品红红心 + 艺人/等宽进度时间；中区 `Toolbar`（循环/随机 + 上一首 + `48px` 切角电光青播放键 + 下一首 + 快进/退）；右区音质标签 + 音量 `Slider` + 歌词栏 `Toggle` | `nsh_base::slider()` + `nsh_base::toolbar()` + `nsh_base::button()` + `nsh_base::toggle()` + `nsh_base::tooltip()` | 进度条移至底栏顶部通栏位置并实现悬停加粗与时间预览；主播放键升级为 45° 切角电光青 + 微发光；补齐红心收藏按钮与等宽音质标签 |

---

### 3.3 海豹 06EV 车机驾驶模式区域映射（阶段 3.2，`src/ui/car.rs`）

| 区域 | Stitch 设计要点 | NSH 组件映射 | 相对现版的改动要点 |
| --- | --- | --- | --- |
| **整屏容器与安全区** | `bg(#0A0C10)`，左右 `24px`、顶部 `20px`、**底部显式 `32px` Bottom Safe Area（`.pb_safe_area_plus(px(32.0))`）**，左右 `38% / 62%` 分栏（`flex_grow(38.0)` / `flex_grow(62.0)`） | `view()` + `Styled::pb_safe_area_plus()` | 明确拉高底部安全距，防止误触比亚迪 DiLink 100 系统底栏；分栏比例精确对齐 `38% / 62%` |
| **左 38%：HUD 大播控仪表区** | `#11151C` + `1px solid #384661`（强光边框）+ **内部 `pb(px(32.0))` 二次抬高底部按键**；顶部保留 `正在驾驶播放` 状态标；居中 `160px` 战术边框封面（右上角 `FLAC`/音质等宽标签）；下方 `28px` 粗体大歌名 + `16px #BCC8D8` 高对比艺人；**封面与进度条之间直接展示 1–2 行高对比实时歌词卡片**（当前行 `#00F0FF` 粗体 + 下一行 `#BCC8D8`）；下方大触控辅控行（`>=52×44px`：红心收藏 + 循环模式切换 + 随机快切/模式）；高可见 `8px` 电光青发光进度条 + `14px` 等宽时间；底部抬高的切角主播控（`64×56px` 上/下首 + `96×56px` 切角电光青播放键，或保持 `>=60px` 高度防误触） | `view()` + `nsh_base::toolbar()` + `nsh_base::button()` + `nsh_base::toggle()` + `nsh_base::slider()` | 1. 取消封面/歌词互斥切换，**常驻 1–2 行实时歌词卡片**（零驾驶分心）；<br>2. 补齐**红心收藏 + 循环/随机**辅控；<br>3. 次要文字全面升级为 `#BCC8D8`、边框升级为 `#384661` 提升白天强光对比度；<br>4. 播控按钮下方叠加双重 Bottom Safe Area |
| **右 62%：大触控曲目列表** | `#11151C` + `1px #384661` 面板；顶部大号横向滚动收藏夹胶囊（激活态电光青底+碳黑字，未激活 `#181E29` + `#384661` 描边 + `#BCC8D8` 字）；下方 `76px` 大触控曲目行（选中行 `#0F2730` + 左侧 `4px` 电光青条 + **静态电光青 `Icon::GraphicEq`**，普通行 `#181E29` + `1px #384661` 边框 + 等宽序号 + `18px` 歌名 + `已缓存`/`多P` 徽章 + `14px` 等宽时长） | `scroll().horizontal()` + `scroll()` + `each()` + `nsh_base::button()` + `cyber_badge` | **零持续循环动画**（车机行禁用 3 柱跳动频谱，改静态图标）；按键/行点击仅保留 `120ms ease_out` `scale(0.95/0.98)` + 电光青描边高亮，干脆利落；全程零文本输入 |

---

### 3.4 Android 移动端区域映射（阶段 3.3，`src/ui/mobile.rs`）

| 区域 | Stitch 设计要点 | NSH 组件映射 | 相对现版的改动要点 |
| --- | --- | --- | --- |
| **顶栏 + 横向胶囊栏 + 展开抽屉入口** | 顶栏展示品牌 + `HUD` 徽章 + 搜索展开/离线状态/登录入口；下方一行：**左侧可横向滚动收藏夹胶囊条**（`flex_1`）+ **右侧固定 `36×36px`「展开全部收藏夹」抽屉图标按钮 (`MenuOpen`)**；紧接精简歌单统计栏（`N TRACKS · M 已缓存` + `全部播放`） | `view()` + `scroll().horizontal()` + `nsh_base::button()` + `nsh_base::toggle()` | 移除原有冗杂的 3 个 `MobileTab` 切换条（`歌曲/收藏夹/正在播放`），聚焦单列歌单直出，将全部收藏夹管理与导入收入「展开全部」抽屉 |
| **全部收藏夹底部抽屉** | 点击右侧 `MenuOpen` 弹出半透明毛玻璃底部抽屉（`bg(#11151C/92)` + `backdrop_blur(12px)` + `1px #00F0FF/50` 顶描边 + `8px` 顶圆角），内含 2 列收藏夹卡片网格（选中高亮电光青描边）+ 底部导入收藏夹输入区 | `nsh_base::sheet()`（`Placement::Bottom`, `close_on_swipe(true)`, `close_on_backdrop_press(true)`） | 首次落地官方 `nsh_base::sheet()`，原生支持手势下拉关闭、Android 返回键关闭与遮罩点击关闭 |
| **曲目列表** | `56px` 触控行高，`1px #232C3D/60` 分隔线；`44px` 封面（播放中封面叠加 3 柱频谱）；歌名下方集成 `已缓存` / `多P` 微标签 + 艺人；右侧等宽时长 | `scroll()` + `each()` + `cyber_badge` + `eq_indicator` | 迁移到 Cyber-HUD 配色与微角标，`多P` 按钮可点击展开分 P 曲目 |
| **悬浮卡片式迷你播控条** | 脱离底边贴合，改为左右 `16px` + **底部 `16px` 手势安全边距（`mx(16px)` + `mb_safe_area_plus(16px)`）**的悬浮卡片（`#181E29` + `1px #384661` 描边 + 阴影）；内含 `40px` 封面 + 歌名 + 状态副文（保留 `点击展开全屏播放与歌词` 锚点）+ 红心 + 切角电光青播放键 + 下一首；卡片底部贴合 `3px` 电光青进度线 | `view()` + `nsh_base::button()` + `nsh_base::toggle()` + `nsh_base::progress()` | 从贴底整条升级为独立悬浮卡片，预留 Android 底部小白条安全距；点击卡片空白区顺滑展开全屏播放页 |
| **全屏正在播放页** | 顶部收起箭头 (`ChevronDown`) + `PLAYING FROM` / 当前歌单名 + 更多；中部 `270–290px` 正方形封面配 **HUD 四角电光青准星装饰** + 右下角音质标签，下方 **2–3 行实时歌词预览卡**（带「全屏歌词」切换按钮，点击切换至沉浸滚动全屏歌词）；底部歌名/艺人 + 霓虹品红红心 + 发光进度条（带拖拽时间预览气泡与等宽时间）+ 循环/上一首/`64px` 切角电光青播放键/下一首/歌词切换 + 底部安全区 | 常驻覆盖层（沿用现版 320ms `EASE_DECEL` 联动过渡 + `on_back_press`）+ `nsh_base::slider()` + `nsh_base::toolbar()` + `nsh_base::button()` + `nsh_base::toggle()` | 与桌面/车机保持同源设计语言；新增封面四角 HUD 准星与常驻 2–3 行歌词预览（并支持展开全屏歌词）；底部保留 `32px` 手势安全区 |

---

## 四、计划改动文件清单与拆分策略

遵循仓库单文件 ~500 行架构护栏，拆分原有臃肿的 `components.rs`（875 行）与 `desktop.rs`（718 行）：

| 阶段 | 文件路径 | 动作 | 职责说明 |
| --- | --- | --- | --- |
| 阶段 2 | `src/theme_tokens.rs` | 重构 | Tactical Cyber-HUD 全部颜色/圆角/切角/微发光/字号/动效 Tokens + `eq_indicator` + 战术封面组件 |
| 阶段 2 | `src/icons.rs` | 扩展 | 新增 `Favorite`、`FavoriteBorder`、`MenuOpen`、`OpenInFull`、`MoreHoriz`、`MoreVert`、`Add`，更新品牌 Logo 配色至电光青 |
| 阶段 2 | `src/layout.rs` | 调整 | 对齐新版三端尺寸指标（桌面侧栏 240 / 歌词栏 360 / 车机 Bottom Safe Area 32 / 手机悬浮边距 16），保持 `LayoutMetrics` 单测全部通过 |
| 阶段 2 | `src/store/ui_state.rs` | 微增 | 仅增加纯视图瞬态信号：`show_mobile_folder_drawer: Signal<bool>`、`show_mobile_search: Signal<bool>`、`liked_track_ids: Signal<HashSet<String>>`（待确认点 #1） |
| 阶段 2 | `src/ui/components.rs` | 拆分精简 | 基于 `nsh_base::{button, toggle, slider, progress, tooltip}` 重建公共组件（`cyber_primary_btn`, `cyber_secondary_btn`, `cyber_icon_btn`, `cyber_toggle_btn`, `cyber_badge`, `cyber_progress_slider`, `cyber_volume_slider`） |
| 阶段 2 | `src/ui/lyrics_panel.rs` | 新增（拆分自 `components.rs`） | 抽离共享歌词渲染器：`Immersive`（桌面纯净渐隐歌词）、`CompactHud`（车机 1–2 行 / 手机 2–3 行内嵌预览）、`Fullscreen`（手机全屏歌词），避免单文件超 500 行 |
| 阶段 3.1 | `src/ui/top_bar.rs` | 重构 | Cyber-HUD 顶栏（含桌面音质遥测标签、调试视图切换、账号按钮，保留全部锚点） |
| 阶段 3.1 | `src/ui/folders.rs` | 重构 | 桌面左侧收藏夹列表（#0F2730 + 3px 电光青条）、车机/移动端横向胶囊与移动端网格抽屉内容 |
| 阶段 3.1 | `src/ui/tracks.rs` | 重构 | 三端高密度/大触控曲目行、微型角标槽位（`已缓存` / `多P` / `BV号`）、桌面序号位频谱 vs 车机静态图标 |
| 阶段 3.1 | `src/ui/desktop.rs` | 重构 | 三栏工作台（左 240 + 中自适应 + 右 360 纯净歌词栏）+ 84px 底部全局播控栏与悬停加粗细进度条 |
| 阶段 3.1 | `src/ui/account.rs` | 换肤 | 同步升级至 Cyber-HUD 色板与切角按钮，不改动任何登录/缓存/更新逻辑与 `App.test.tsx` 文案 |
| 阶段 3.2 | `src/ui/car.rs` | 重构 | 海豹 06EV 38%/62% HUD 驾驶模式、常驻 1–2 行歌词、收藏+循环+随机辅控、双重 32px Bottom Safe Area、零循环动画 |
| 阶段 3.3 | `src/ui/mobile.rs` & `src/ui/mod.rs` | 重构 | 横向胶囊 + 固定抽屉入口（`nsh_base::sheet`）、悬浮卡片式迷你播控条（16px 底部安全边距）、同源全屏正在播放页（HUD 四角框 + 歌词预览 + 顺滑展开过渡） |

> **零修改承诺**：`crates/yugutou-music-core/**`、`src/store/{mod,auth,library,lyrics,playback}.rs`、`src/config.rs`、`src/desktop_tray.rs` 均不作业务逻辑修改。

---

## 五、已确认的决策点（2026-12-27）

1. **红心收藏按钮**：**全部去掉**（桌面底栏、车机辅控、移动端迷你条与全屏播放页均不放置红心收藏按钮，`UiState` 不新增 `liked_track_ids`）。车机辅控行改为真实可用的「快退 15s / 播放模式切换（循环・随机・单曲・顺序）/ 快进 15s」。
2. **暂无后端支撑的辅助按钮**：**全部去掉**（「缓存整单」「播放队列」「歌词偏移微调」均不放置），工具栏仅保留真实可用的「歌名清洗」与「播放全部」，桌面歌词栏仅保留来源标识与折叠按钮。
3. **执行与验收节奏**：按 **阶段 2（Tokens & 公共组件）→ 阶段 3.1（桌面端 + 账号页）→ 阶段 3.2（车机端）→ 阶段 3.3（移动端）** 由 **Hydrogen 子代理** 分阶段实施，主代理逐阶段验收并运行编译检查。

---

## 六、验收与回归检查标准

- **每阶段验收**：
  - `cargo check --workspace` 零报错、零新增 warning；
  - 逐项核对 `src/ui/**` 无散落硬编码色值（统一走 `theme_tokens`）、无同步磁盘 I/O 与渲染热路径克隆；
  - 对照 Stitch 4 个 Screen 核对色阶、描边、切角、安全区、等宽数字与车机零循环动画红线。
- **阶段 3 收尾定向验证**：
  - `cargo test --lib layout` 与 `cargo test --workspace`（确保 43 个 Rust 单测全绿）；
  - `nsh test`（确保 `App.test.tsx` 全部 12 项三端布局与账号设置文案锚点 100% 通过）。
