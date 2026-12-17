# 扩展来源调研：Bevy 0.20.1 生态下 UI 技术选型（2026-12-18 现状）

> 任务：为蓝图 11 章《UI 与图标设计规范》与 I5（`wb_render::ui` / `wb_app`）调研 Bevy 0.20.1 下的 UI 技术选型。
> **文档状态：进度稿（收尾中断）**。按主进程「立即停止」通知落盘：已完成的「源码核对」部分（U01–U16，全部为 crates.io 官方 tarball 逐行实读，证据等级 `【代码事实】`）与 crates.io 元数据快照（C01–C16）已写入下文；**外部网页（Bevy 发布说明/迁移指南、README、社区基准、字体 README）尚未抓取**，对应小节明确标 `[待续]`，不得在续做前把这些小节当作结论引用。来源台账见 `web_refs/ext-ui/SOURCES.md`（编号 U/F/C 对应本表）。
> 证据等级约定：`【代码事实】` = 本报告落盘前对 0.20.1（或标注版本）tarball 源码/`Cargo.toml` 的逐行核对；`[估算]` = 有依据的推算，未经本仓库原型实测；`[待验证]` = 尚无直接证据；`【内部实测】` = 本仓库 `prototype/render-demo` 既有结果（B9）。

---

## 0. 一句话结论（初稿，待网页与基准补齐后复核）

1. **主选仍是 `bevy_ui`（Bevy 0.20.1 内置）+ 自研主题/图标注册表，`bevy_egui 0.43.2` + `bevy-inspector-egui 0.38.0` 仅 debug feature**。源码核对确认：0.20.1 的 `bevy_ui` 已内置 UI 拾取后端（`UiPickingPlugin`，基于 `bevy_picking`）、无障碍（`accesskit 0.24`）、`Outline`（可做焦点环）、渐变与九宫格切片管线、`UiMaterial` 自定义着色器、`LayoutConfig{use_rounding}` 物理像素对齐、`UiAntiAlias::Off`；`bevy_ui_widgets` 0.20.1 提供 Button/Checkbox/Slider/ScrollArea/Scrollbar/Tabs/Menu/Popover/Modal/Dialog/List/Radio/TextInput 的**行为层**（无样式），`bevy_feathers` 提供样式化控件与主题令牌作**参考实现**。这与 11 章 D-11-04「不引入第三方 UI 框架作主 UI」一致。
2. **0.20.1 与 11 章 §8 样例代码存在 4 处已证实的 API 漂移**（见 §9 UI-01…UI-04）：`Button`/`Interaction` 已 deprecated（改用 `bevy_ui_widgets::Button` / 观察者 + `Pickable`）；`TextFont.font` 类型为 `FontSource`、`TextFont.font_size` 类型为 `FontSize::Px(f32)` 而非 `f32`；`TextFont` 多了 `width/style/font_variations`，`Text` 额外 require `FontHinting::Enabled`；`BoxShadow::new` 的 5 个参数是 `Val` 而不是 `f32`（`BoxShadow::new(color, Val::Px(0.), Val::Px(4.), Val::Px(0.), Val::Px(12.))`）。另外 `TextUiWriter`/`TextUiReader` 在 0.20.1 **存在**（是 `TextWriter`/`TextReader` 的 UI 别名），11 §8.2 迁移表「无 `TextUiWriter`」只对 0.18.1 成立，对 0.20.1 需改写（UI-05）。
3. **第三方主 UI 框架在 0.20.1 上几乎全断档**：`bevy_lunex 0.7.0` 只到 bevy 0.19；`bevy_simple_text_input 0.15.0` 只到 0.19；`bevy_ui_text_input 0.7.0` 只到 0.18 且锁 cosmic-text 0.16；`kayak_ui 0.5.0` 停更于 2024-02 且许可 non-standard；`bevy_mod_ui`/`bevy_ui_ext` 在 crates.io 不存在（404）；`bevy_mod_picking`/`bevy_picking_ui`/`bevy_ui_navigation`/`bevy_editor_pls` 停在 2024 年（bevy 0.12–0.14 时代）。**能直接配 0.20.1 的 UI 相关 crate**：`bevy_egui 0.43.2`、`bevy-inspector-egui 0.38.0`、`bevy_flair 0.9.0`（CSS 样式，MSRV 1.97.1）、`bevy_image_font 0.14.0`（BMFont 位图字体）、`bevy_tweening 0.17.0`、`bevy_cobweb_ui 0.22.2`（2026-01，是否到 0.20 需核 `[待验证]`）、`bevy_ui_kit 0.2.0`（2026-10-22，风格无关的滚动/拖拽行为，下载量仅 28，仅参考）、`bevy_ui_anchor 0.13.0`（世界→UI 锚点，2026-11-14，适配版本 `[待验证]`）、`bevy_cef 0.15.1`（2026-11-18，CEF 嵌入网页 UI，体量大、不推荐）。
4. **`bevy_egui 0.43.2` 的 egui 版本是 0.36**（不是 crates.io 上最新的 egui 0.38.1）；`bevy-inspector-egui 0.38.0` 依赖 `bevy_egui 0.43.0` + egui 0.36。调试栈版本三件套要一起锁：`bevy_egui = "=0.43.2"`、`bevy-inspector-egui = "=0.38.0"`、egui 0.36（传递）。
5. **字体栈（源码层）**：0.20.1 文本栈 = **parley 0.11.0 + swash 0.2.6**（`bevy_text`/`bevy_ui` 依赖实测；crates.io 最新 parley 0.14 / swash 0.2.11 未被 0.20.1 采用）。`FontLoader` 只认 `ttf`/`otf`（不认 BMFont `.fnt`）；`FontAtlasSet` 可按 `(font_id, index, font_size_bits, variations_hash, hinting, font_smoothing)` 统计图集张数与 `total_bytes()`，**`font_atlas_count_within_budget` 门禁可直接读它实现**；图集最小 512²、按需倍增、RGBA8（512²=1 MiB、1024²=4 MiB、2048²=16 MiB），**每（字体×字号×hinting×smoothing）一组**——这直接决定「字体图集 ≤4 张」必须按「Fusion Pixel 12/24 两档 + 候选回退字体」精打细算。`FontSmoothing::None` 时 alpha 二值化阈值 127、sampler=nearest，且文档建议同时挂 `UiAntiAlias::Off` + `Msaa::Off`。
6. **性能初判（待基准与实测）**：内部 B9 用「位图 5×7 ASCII 点阵、500 标签、6,563 UI 实例」得到 CPU 0.426 ms + submit 0.207 ms（P95，2 UI draws）`【内部实测】`；但它不是 `bevy_ui`/parley 真实路径，也不是 CJK。真实 `bevy_ui` 的成本主要在：① parley 排版（每段变更文本一次）；② 字形光栅化与图集上传（首帧新字形）；③ 每帧 UI 批次：源码显示 UI 元素按 z-order 排序、**相邻同 image 才合批**，换图即断批（文字=字体图集、图标=图标图集、九宫格面板=面板图集、纯色底=无纹理），所以「500 标签」在真实 `bevy_ui` 上会因文字/图标/面板交错产生大量 draw call。**`[估算]`** 20 面板 + 滚动列表 + 500 标签在 1440×900 下：布局（taffy 约数百节点）0.1–0.4 ms、文本排版（仅脏文本）0.1–0.5 ms、extract+prepare（数千顶点）0.2–0.6 ms、GPU pass <0.1 ms，合计 **0.5–1.5 ms**，处于「UI ≤1.0 ms」预算边缘，**必须**靠 125 ms 节流 + 文本变更检测 + 合批分组来守住；最终以 `wb_headless bench ui` / `render-demo` B9 真实 `bevy_ui` 复测为准 `[待实测 GAP-P02]`。

---

## 1. `bevy_ui` 0.20.1：源码核对现状

### 1.1 crate 结构、依赖与版本

- `bevy_ui 0.20.1`（MIT OR Apache-2.0，edition 2024）：依赖 `taffy 0.14`（布局；crates.io 最新 0.17.0 未被采用）、`parley 0.11.0`、`swash 0.2.6`、`accesskit 0.24`、`uuid 1.21.0`、`smallvec 1`、`serde 1`，以及 `bevy_text/bevy_picking/bevy_input_focus/bevy_sprite/bevy_a11y/bevy_camera` 等同版本 0.20.1。`bevy_ui` 自带 feature `bevy_picking`（默认开）【代码事实：`raw/crates/bevy_ui-0.20.1/bevy_ui-0.20.1/Cargo.toml`】。
- 0.20 的 UI 渲染已拆为 `bevy_ui`（组件/布局/交互）→ `bevy_ui_render`（提取/队列/合批/管线/文本渲染/切片/材质/阴影/渐变）→ `bevy_ui_widgets`（无样式行为控件）→ `bevy_feathers`（样式化控件/主题）。四者版本必须与 `bevy` 精确同版（`=0.20.1` 锁）【代码事实：各 crate `Cargo.toml`】。
- 官方系统集 `UiSystems::{Focus(PreUpdate), Prepare, Propagate, Content, Layout, PostLayout, Stack(PostUpdate)}`；`UiScale(pub f32)` 资源默认 1.0，**只影响 `Val::Px` 等固定值**（文档原文 “A multiplier to fixed-sized UI values. Note: This will only affect fixed UI values like Val::Px”）【代码事实：`bevy_ui/src/lib.rs:93-128`】——11 §8.5「一律用 `Val::Px` 与显式 `font_size` 防漂移」在 0.20.1 下与 `UiScale` 的交互需按此表述修正（`UiScale` 会乘 `Val::Px` 与 `TextFont.font_size`）。

### 1.2 布局（taffy 0.14 + 新组件）

- `Node`（`ui_node.rs:485`）支持 `Display::{Flex, Grid, None}`、`BoxSizing::{BorderBox(默认), ContentBox}`、`PositionType::{Relative, Absolute}`、`Overflow`（`OverflowAxis::{Visible, Clip, Scroll}` + `scrollbar_width: f32` + `OverflowClipMargin`）、`left/right/top/bottom/width/height/min_*/max_*`、`padding/border/margin`、`border_radius: BorderRadius`（仍是 `Node` 的字段，`ui_node.rs:731`）、`flex_*`、`grid_*`（`GridTrack`/`GridPlacement`）、`align_*`/`justify_*`、`row_gap/column_gap` 等。**0.20.1 新增 `scrollbar_width`、`BoxSizing`、`OverflowClipMargin` 等字段**，11 §8.5 的 `panel_node()` 代码用 `..default()` 可编译，但 `border_radius` 与 `border`、`padding` 之外若新增字段需注意。
- **像素对齐**：`LayoutConfig { use_rounding: bool }`（默认 `true`）把节点及后代的布局坐标四舍五入到最近**物理像素**（文档明确：可防止亚像素定位导致的模糊图片/半透明边缘）。对 11 章「像素完美 UI」这是官方一等支持；截图回归应固定默认 `true`，不要手写 `Node` 舍入。`UiScale=1.0` + 窗口 scale factor 1 时物理=逻辑像素，整数坐标自然成立；`125%/150%` 文字缩放（11 §13-9）若走 `UiScale` 会改变物理像素对齐，需按 §7 建议用「字号档 + 重排」而非非整数 `UiScale`【代码事实：`ui_node.rs:3372-3392`】。
- **变换**：`UiTransform`（`translation/rotation/scale` 等）与 `UiGlobalTransform(Affine2)` 是 0.20 新组件（用于 UI 动画/位移，不替代布局）；旧代码假设 `UiGlobalTransform` 不存在需更新【代码事实：`ui_transform.rs:144,227`】。
- **滚动**：`ScrollPosition(pub Vec2)`（逻辑像素；仅当祖先 `OverflowAxis::Scroll` 时生效）；`ScrollbarWidth`/`overflow_clip_margin`/`ScrollPosition` 可被布局系统回写以钳制越界值；另有 `IgnoreScroll` 类组件（保持节点不随父滚动）。UI 没有内置「虚拟列表/回收」，长列表（图鉴/编年史/观察器经历）需自研窗口化（见 §7）【代码事实：`ui_node.rs:400-420`】。
- **层叠**：`ZIndex(i32)`（局部兄弟）/`GlobalZIndex(i32)`；渲染顺序由 `UiStack` 统一计算（`stack.rs`，`UiSystems::Stack` 后可用 `ComputedStackIndex`），拾取按 `UiStack` 顺序，与渲染一致【代码事实：`stack.rs`、`picking_backend.rs:10-16`】。
- **调试**：`layout/debug.rs`、`measurement.rs`（`Measure`/`NodeMeasure`，可自定义节点内容尺寸测量）；`bevy_ui` 还有 `experimental::ghost_hierarchy`（**实验性，源码文档明确不推荐生产**，仅记录作参考）。

### 1.3 控件层：`bevy_ui_widgets`（行为）与 `bevy_feathers`（样式/参考）

- **0.20.1 起 `bevy_ui::widget::Button` 与 `Interaction` 已 deprecated**：`button.rs` 原文 `#[deprecated(since = "0.20.0", note = "Use ui_widgets::Button.")] pub type Button = DeprecatedButton;`，`DeprecatedButton` 仍 `#[require(Interaction, FocusPolicy::Block)]`（临时垫片，注释「Should be removed after 0.20 is released when Interaction is removed」）。**11 §8.2 迁移表与 §8.6 样例应改为 `bevy_ui_widgets::Button`（或纯观察者 + `Pickable`）**。`Interaction` 体系由 `bevy_ui_widgets` 的观察者/状态组件承接：`interaction_states::{InteractionDisabled, Pressed, Checkable, Checked, Selectable, Selected}`（`Checkable/Checked/Selectable/Selected` 对应对 accessibility 的 ARIA checked/selected 状态）【代码事实：`widget/button.rs:1-30`；`interaction_states.rs`】。
- `bevy_ui_widgets 0.20.1` 文件清单（均为无样式行为 + 无障碍语义）：`button, checkbox, dialog, list, menu, modal, observe, popover, radio, scrollarea, scrollbar, slider, tabs, text_input`（约 6,700 行）。能直接支撑 11 章需求的：`scrollarea/scrollbar`（观察器/图鉴滚动列表）、`slider`（时间轴 scrub 可复用其拖拽/键盘/无障碍语义）、`tabs`（面板页签）、`popover`（tooltip/浮层可参考其定位与关闭语义）、`menu`（顶栏下拉）、`list`（列表选择/方向键导航）、`modal/dialog`（模态确认框）、`text_input`（改名/搜索/固定输入框）【代码事实：`raw/crates/bevy_ui_widgets-0.20.1/.../src/` 清单】。
- `TextInput`：`#[require(EditableText, AccessibilityNode(Role::TextInput))]`，含键盘→`TextEdit`、指针按下/拖拽选区、`Ime` 事件→`TextEdit`（**preedit 组合中文本不进 `EditableText::value`**，带 `PreeditCursor`）。这正是 11 §6.3/§9.4「IME 组合中的按键不触发快捷键」的官方基础：组合态可从 `EditableText`/`Ime` 读取，快捷键处理判 `InputFocus` 是否在文本输入（`bevy_input_focus`）或 `EditableText` 是否有 preedit【代码事实：`text_input.rs:1-75,107-130,499-540`】。
- `bevy_feathers 0.20.1`（约 3.7 MB 源码）：`controls/{button, checkbox, color_input/plane/slider/swatch/swatch_grid/wheel, dialog, disclosure_toggle, listview, menu, number_input, radio, scrollbar, select, slider, text_input, toggle_switch, virtual_keyboard}`、`containers/{pane, subpane, group, flex_spacer}`、`display/{icon, label}`、`theme.rs/tokens.rs/palette.rs/dark_theme.rs/font_styles.rs`。它面向编辑器/工具（自带主题令牌体系），**不建议整包引入为玩家 UI 主题**，但可作 `UiMaterial`/焦点环/可访问性搭建的参考实现，license 同为 MIT OR Apache-2.0【代码事实：`raw/crates/bevy_feathers-0.20.1/.../src/` 清单】。

### 1.4 输入与命中

- `FocusPolicy::{Block, Pass}`，**默认 Pass**（`focus.rs:121-140`）——面板根节点/底板必须显式 `FocusPolicy::Block` 才挡地图点击；但注意 0.20.1 `UiPickingPlugin` 文档明确「**完全忽略 `FocusPolicy`**，用 `Pickable` 组件覆盖，无 `Pickable` 的节点仍会触发事件并阻挡下方节点被 hover」。因此事件路由（11 §2.2「先过 UI 命中，再路由地图工具」）在 0.20.1 应基于 `bevy_picking` 的 `PointerHits`/`Pickable`，或同时维护 `FocusPolicy::Block`（旧 `Interaction` 系统用）与 `Pickable::IGNORE`/默认可拾取两组语义，避免两套命中判定不一致【代码事实：`picking_backend.rs:1-30`；`focus.rs:121-140`】。
- `UiPickingSettings{require_markers: bool}` 默认 false；`UiPickingCamera` 标记相机；`Pickable` 可覆盖「是否可被点/是否阻挡下层/是否可 hover」；命中坐标 `HitData.position` 是节点归一化坐标（左上 `(-0.5,-0.5)` 到右下 `(0.5,0.5)`），可用于 tooltip 定位/拖拽 scrub 的局部比例【代码事实：`picking_backend.rs:24-30,42-76`】。
- 拖拽：`bevy_picking` 的 `PointerDrag`/`PointerPress`/`PointerRelease`/`PointerState` 是 `bevy_ui_widgets`（slider/text_input/tabs 等）统一使用的指针流；`bevy_egui` 也有自己的 `picking.rs`（见 §4）。
- 键盘导航：`bevy_ui::auto_directional_navigation`（0.18+ 内置方向导航）＋ `bevy_input_focus`（焦点栈 `InputFocus`、`FocusedInput`、`FocusCause::{Pointer, Keyboard, ...}`）；焦点环可用 `Outline`（`width: Val::Px(2.), offset: Val::Px(2.), color: #ffe9b4`，隐藏时 `Color::NONE` 而非删组件——源码注释：反复插删会造成 table move）——与 11 §6.3「2 px `#ffe9b4` offset 2 px」直接对应【代码事实：`ui_node.rs:2717-2750` 文档】。

### 1.5 无障碍

- `bevy_a11y 0.20.1` 依赖 `accesskit 0.24`；`bevy_ui` 提供 `accessibility.rs`（`AccessibilityUiSystems`、`AccessibleLabel`）；`bevy_ui_widgets` 的每个控件 require 对应 `AccessibilityNode(Role::…)`（如 `TextInput`→`Role::TextInput`）。11 §6.3「`UiSemantics` 树 + accesskit 0.24@Bevy 0.20」的版本核对通过：**accesskit 0.24（不是 crates.io 最新 0.25.2）**【代码事实：`bevy_a11y/Cargo.toml`、`bevy_ui_widgets/src/text_input.rs:71`】。

---

## 2. 文本栈（`bevy_text` 0.20.1）：源码核对

### 2.1 组件与字段（对 11 章代码的直接影响）

- `Text(pub String)`（`bevy_ui/src/widget/text.rs:121`）require `Node, TextLayout, TextFont, TextColor, LineHeight, LetterSpacing, TextNodeFlags, ContentSize, FontHinting::Enabled`。**`FontHinting` 是独立组件**（`FontHinting::{Disabled, Enabled}`，`Text` 默认 `Enabled`；注释：UI 文本通常按像素处理，所以默认开 hinting）。对像素字体（Fusion Pixel 12/24 px），hinting 开/关是否更清晰需 A/B 截图实测 `[待验证]`；11 章 §8.7 应显式写 `FontHinting::Enabled/Disabled` 并纳入截图回归固定项。
- `TextFont`（`bevy_text/src/text.rs:671`）：`font: FontSource`（`Handle(Handle<Font>)`／`Family(SmolStr)`／`Families(SmolStr)`／`List(...)`／`Generic`）；`font_size: FontSize`（`Px/Vw/Vh/VMin/VMax/Rem(f32)`，默认 `Rem(1.0)`）；`weight: FontWeight`（仅可变字体）；`width: FontWidth`；`style: FontStyle`；`font_smoothing: FontSmoothing`；`font_features: FontFeatures`；`font_variations: FontVariations`。**`font_size` 会乘窗口 scale factor 与 `UiScale`，再四舍五入到最近整像素**；文档再次警告「每个（字体句柄×缩放后字号）组合生成新图集，可能显著影响性能」（`text.rs:675-684`）。
- `TextLayout { justify: Justify, linebreak: LineBreak }`；`LineBreak::{WordBoundary(默认), AnyCharacter, WordOrCharacter, NoWrap}`；`TextLayout::no_wrap()` 存在（`text.rs:134-165, 1453-1475`）。CJK 文本无空格，`WordBoundary` 依赖 Unicode UAX#14，对中文通常在任意汉字处可断；`WordOrCharacter` 是更稳的默认（长英文单词回退按字符）——11 章观察器/编年史正文建议 `LineBreak::WordOrCharacter`，标题/按钮 `NoWrap` 配合宽度约束或省略号（0.20.1 无内建省略号截断，需自算宽度，见 §7）【代码事实 + 推断】。
- `TextColor`、`TextShadow{offset: Vec2, color}`（UI 文本阴影，`widget/text.rs:165-180`）、`TextBackgroundColor`（prelude 重导出）、`TextSpan`（子实体富文本段）、`Underline/UnderlineColor/Strikethrough/StrikethroughColor`、`InlineBox`/`InlineImage`（可内联小图标，`bevy_text/src/inline_box.rs`）【代码事实】。
- `TextReader`/`TextWriter`（`text_access.rs`）改动文本；UI 别名 `TextUiReader`/`TextUiWriter` 在 0.20.1 **存在**（`widget/text.rs:194-199`）。
- `EditableText`（`bevy_text/src/text_edit.rs`，0.19 引入、0.20 增强）：`TextEdit` 枚举、`PreeditCursor`、`TextReadWriteMode`、剪贴板（默认进程内缓冲，`system_clipboard` feature 才接 OS）；光标/选区渲染 `TextCursorStyle`、`extract_text_cursor`（`bevy_ui_render/src/text.rs`）【代码事实：`text_edit.rs:30,218-276`；`ui_render/text.rs:1-90`】。
- 系统结构（`bevy_text/src/lib.rs:10-28` 文档 + `pipeline.rs`）：`measure_text_system`（UI 测量，创建 `TextMeasureInfo`，必要时调 `TextPipeline::create_text_measure`）→ `text_system`（`update_text_layout_info`：用 parley 生成 `Layout`、遍历字形命中缓存或光栅化进 `FontAtlas`、写 `TextLayoutInfo`）。`TextLayoutInfo` 存 `PositionedGlyph` 列表；`pipeline.rs` 另有 `RunGeometry`（按 run 的几何）。**有意变更检测/缓存**（`ComputedTextBlock::needs_rerender`、`detect_text_needs_rerender`、`TextNodeFlags::needs_measure_fn/needs_recompute`、`no_wrap_measure` 缓存），所以「文本不变就不重排」是内建行为——HUD 125 ms 节流 + 只在数值变化时改 `Text` 字符串即可避免每帧排版【代码事实：`widget/text.rs:19-60,203-232`；`pipeline.rs:485-620`】。

### 2.2 字体图集（与 11 §1.5/§6.2/§9.8 门禁最相关）

- `FontAtlasSet(HashMap<FontAtlasKey, Vec<FontAtlas>>)`；`FontAtlasKey { id: u32, index: u32, font_size_bits: u32, variations_hash: u64, hinting: FontHinting, font_smoothing: FontSmoothing }`；`total_bytes(&Assets<Image>) -> u64`、`has_glyph`、`clear`（`font_atlas_set.rs:12-55`）。
- `FontAtlas`：`texture: Handle<Image>`（`Rgba8UnormSrgb`，`MAIN_WORLD | RENDER_WORLD`，CPU 常驻以便增量加字形）、`glyph_to_atlas_index: HashMap<GlyphCacheKey, GlyphAtlasLocation>`、`texture_atlas: TextureAtlasLayout`、`dynamic_texture_atlas_builder`（padding `GLYPH_ATLAS_PADDING = 2` px）。`FontAtlas::new` 在 `font_smoothing == None` 时设 `image.sampler = ImageSampler::nearest()`（`font_atlas.rs:13,32-60`）。
- 扩容策略（`add_glyph_to_atlas`）：若现有 `Vec<FontAtlas>` 放不下某字形，计算 `containing = max(512, next_power_of_two(max(w,h) + 4))`，新建一张图集并 push——**每张图集最小 512×512（1 MiB），1024²=4 MiB，2048²=16 MiB**；张数随「字体×字号×hinting×smoothing」与总字形量单调增长，无自动合并/淘汰（`font_atlas.rs:138-180`）。
- `GlyphCacheKey { glyph_id: u16 }`（`font_atlas.rs:18-23`）：0.20.1 仅按 glyph_id 缓存（0.18.1 的 cosmic-text `CacheKey` 含子像素偏移的注释仍在文档里，但字段已简化）；因此同一字号下重复字形命中率高，**但多个字号/多字体/多 hinting 状态=多组图集**。
- `FontSmoothing::None` 光栅化：`swash::scale::Render` 输出 alpha mask，`a > 127 ? 255 : 0`（二值），颜色写 R=G=B=255（依赖 `TextColor` tint）→ 真像素字且可被 `TextColor` 任意着色（`font_atlas.rs:195-250`）。`FontSmoothing::AntiAliased` 保留 0–255 alpha。
- `FontLoader` 只接受 `ttf`/`otf`（`font_loader.rs:39-41`）；**不支持 BMFont `.fnt`**；若要位图字体须 `bevy_image_font 0.14.0`（依赖 bevy 0.20，支持 BMFont `.fnt` + PNG，`bmfont_rs 0.4`）或自绘。11 §6.2「不使用 BMFont」维持，`bevy_image_font` 作为「自烘焙位图字体的备选路线」记录（对 CJK，BMFont 的预生成图集是内存可预测的替代方案，`[待验证]`）。
- **图集门禁落地建议**：`font_atlas_count_within_budget` 直接读 `FontAtlasSet`（`values().map(|v| v.len()).sum()`）与 `total_bytes(&Assets<Image>)`。按 11 章目标 ≤4 张：Fusion Pixel 12 + 24（`FontSmoothing::None`, hinting 一种）= 2 组；Noto Sans 13/16 两档 = 2 组；JetBrains Mono 13 若单列会超 4 → 需并入「数字用 Fusion Pixel 等宽或 Noto」或放宽到 ≤6 `[估算，待实测]`。**注意**：若正文同时出现 Fusion Pixel 与 Noto 回退（缺字回退链），每出现一个新字号/新 hinting 组合即新增图集；因此 11 §6.2/§13-9 的「字号缩放 100/125/150%」若通过新增字号档实现，图集数会线性膨胀——建议缩放用整档替换（12→24 或整体重排）而非任意 1.25× 字号，或接受 `FontSize::Px(15/18)` 新图集并实测 `[待验证]`。

### 2.3 字体/本地化相关（进度：源码层已核，外部资料 `[待续]`）

- 许可与字形覆盖沿用 11 §6.2 / `TOOLCHAIN_DECISIONS.md` §1.J（Fusion Pixel 2026.11.10 OFL-1.1 + MIT 构建程序；Ark Pixel OFL+MIT；Cubic 11 OFL-1.1；Zpix 商业拒绝；Noto Sans/Serif SC OFL 子集化；JetBrains Mono OFL）。本次未重新抓取字体仓库 README（`ext-rendering/pages/{fusion_pixel,ark_pixel,cubic11,zpix}_README.md` 已有 2026-12-17 快照可复用）。
- 本地化方案（Fluent / rust-i18n / 简单 KV `lang/*.ron`）与文本截断/省略号/宽度测量工具：`[待续]`（需查 `fluent-rs`/`fluent-bundle`/`unic-langid`/`rust-i18n` 版本与许可；源码侧已确认 Bevy 不做文本截断，需要自算或 `TextLayoutInfo` 测量）。

---

## 3. 渲染管线（`bevy_ui_render` 0.20.1，源码核对）

- **管线集合**：`ui.wesl` 主 UI 管线（纯色/圆角/边框/渐变/纹理，`shader_flags`：`UNTEXTURED, TEXTURED, CORNERS, RADIAL, FILL_START, FILL_END, CONIC, BORDER_LEFT/TOP/RIGHT/BOTTOM/ALL, INVERT`）；`ui_texture_slice_pipeline.rs`（九宫格/`Tiled` 切片）；`ui_material_pipeline.rs`（`UiMaterial` + `MaterialNode`，自定义 WESL 片元）；`box_shadow.rs`（`BoxShadow(pub Vec<ShadowStyle>)`，采样数 `BoxShadowSamples` 默认 4）；文本由 `extract_text_sections`/`extract_text_shadows`/`extract_text_decorations`/`extract_text_cursor` 提取（`bevy_ui_render/src/lib.rs:1469-1995`，`text.rs`）【代码事实】。
- **合批**：`queue_uinodes` 为每个提取的 UI 节点加一个 `TransparentUi` 阶段项（`sort_key = FloatOrd(z_order)`，绘制函数 `DrawUi`）；`prepare_uinodes` 遍历按 z 排序后的项，**仅当相邻项使用同一 `image` AssetId 时并入当前 `UiBatch`**，否则新建批次 + 绑定组（`image_bind_groups: HashMap<AssetId<Image>, BindGroup>`）；纯色项 `image = AssetId::default()` 可与相邻纯色合并。文字的字形使用字体图集作为 image。→ **UI draw call ≈ z 序上「图集/纹理切换次数」**；「图标（atlas_ui）—文字（font atlas）—面板九宫格（ui_panel 图集）—纯色」交错越多批次越多。11 章的优化要点：① 同一行内文字与图标尽量成组；② 面板底板若能用「单张 ui_panel 图集 + 九宫格」而纯色背景尽量合并；③ 自定义 `UiMaterial` 会把该节点拆到独立管线（单独批次），只用于真正的特效（如选中环脉动/噪点叠加）而非每面板【代码事实：`lib.rs:1998-2210`；`text.rs`】。
- **九宫格**：`ImageNode { image_mode: NodeImageMode::Sliced(TextureSlicer { border: BorderRect, center_scale_mode: SliceScaleMode::{Stretch, Tile{stretch_value}}, sides_scale_mode }), .. }`；`ImageNode.texture_atlas` 与 `rect` 仍可用（`rect` 是相对图集最小角偏移）；另有 `Tiled{tile_x, tile_y, stretch_value}` 模式用于可平铺纹理（羊皮纸噪点/边框重复）。11 §6.1「九宫格贴图 + 噪点纹理 + 两层边框」用 `NodeImageMode::Sliced` + 可选叠加一张 `Tiled` 噪点层实现；`BorderRect/SliceScaleMode/SpriteImageMode/TextureSlicer` 由 `bevy_ui::prelude` 从 `bevy_sprite` 重导出（`bevy_ui/src/lib.rs:74-80`）【代码事实：`widget/image.rs:215-244`；`lib.rs:67-84`】。
- **抗锯齿**：`UiAntiAlias::{On, Off}` 挂在相机（`bevy_ui_render::prelude`），控制 UI 几何（圆角/边框/渐变）是否抗锯齿；**不影响文本**（文本由 `TextFont.font_smoothing` 决定）。像素风 UI 若要求 1 px 边框/圆角锐利，可对 UI 相机 `UiAntiAlias::Off` + `Msaa::Off` + `FontSmoothing::None`；但 11 §6.1 的 1 px 外框/内框用九宫格贴图绘制时本身在贴图里，不受 `UiAntiAlias` 影响（几何圆角 `BorderRadius` 才受影响）【代码事实：`bevy_ui_render/src/lib.rs:150-190`】。
- **`BoxShadow::new(color, x_offset: Val, y_offset: Val, spread_radius: Val, blur_radius: Val)`**：参数为 `Val`；11 §8.5 样例的 f32 实参不编译（需 `Val::Px(4.0)` 等）；`ShadowStyle` 字段同名（`ui_node.rs:3311-3400`）。`BoxShadowSamples(u32)` 默认 4，>10 收益递减（可作画质档位）。
- **`UiMaterial`**：`#[derive(AsBindGroup, Asset, TypePath)]` + `impl UiMaterial { fn fragment_shader() -> ShaderRef }`，用 `MaterialNode(handle)` 挂到 `Node` 实体；WESL 着色器导入 `UiVertexOutput`。可做：小地图叠加 shader、选中环脉动、色盲模拟预览、噪点（但 11 章要求噪点走贴图，不用运行时着色器）。风险：每条 `UiMaterial` 管线独立、增加 batch 切换与管线编译；`[待验证]` 0.20.1 WESL 写法示例需从 Bevy 仓库 `examples/ui/ui_material.wesl` 核对（`[待续]`）。
- **世界→UI 坐标**：0.20.1 没有内建世界→UI 转换；`bevy_camera::Camera::world_to_viewport`/`viewport_to_world_2d` 与 `UiGlobalTransform`、`ComputedNode`（布局后位置/尺寸）可用；`TargetCamera`/`ComputedUiRenderTargetInfo` 决定根节点归属相机与视口缩放；`bevy_ui_anchor 0.13.0`（三方，`[待验证]` 是否到 0.20）提供「把 UI 锚到世界点/实体」——11 章「跟随与定位」「悬停标签」可自写 ~50 行（每帧或节流把世界→屏幕坐标写入 `Node.left/top` 或 `UiTransform`），不引三方。注意 `ComputedNode` 所在 crate/字段在 0.20.1 为 `bevy_ui::ComputedNode`。

---

## 4. `bevy_egui 0.43.2` / `egui`（调试栈）

- 版本与许可（crates.io 0.43.2，2026-12-11）：MIT，MSRV 1.95.0；依赖 `bevy_* 0.20.0`（与 0.20.1 兼容）、**`egui 0.36`**、`wgpu-types 30.0.1`、`winit 0.30`、`bytemuck 1`；`bevy_inspector_egui 0.38.0`（MIT OR Apache-2.0，2026-10-17）依赖 `bevy_egui 0.43.0` + `egui 0.36`。crates.io 最新 `egui 0.38.1`（2026-12-15）与 `eframe 0.38.1` 尚未被 bevy_egui 采用；egui 累计下载 37.27M、bevy_egui 3.27M【代码事实：crates.io API + `Cargo.toml`】。
- features（Cargo.toml 实测）：`accesskit`（→bevy_a11y）、`bevy_ui`、`render_to_image_widget`、`absorb_input`、`serde`（→egui/serde）等；示例名：`absorb_input, color_test, file_browse, paint_callback, render_egui_to_image, render_to_image_widget, run_manually, side_panel, simple, split_screen, two_windows, ui`。源码模块：`lib.rs, input.rs, output.rs, helpers.rs, picking.rs, text_agent.rs, render/{mod,render_pass,systems}.rs, web_clipboard.rs`。
- 已知定位（与 11 §8.9 / D-11-09 一致）：仅 debug（`dev_panel`/`debug_ui` feature），发布构建不含 egui；egui 是即时模式、自带 tessellation 与独立渲染 pass、**独立文本栈**（中文字体需另行注入 egui 字体定义，不能直接用 Bevy `Handle<Font>`；`bevy_egui` 有 `text_agent.rs` 与 `render_to_image_widget`，具体中文字体注入 API 待读 README/源码 `[待续]`）；UI 遮挡需用 egui 的 `wants_pointer_input`/`ctx.is_using_pointer()` 或 `bevy_egui` 输入吸收（`input.rs`）判定后阻止地图工具。
- 与 `bevy_ui` 混用：二者可共存——`bevy_egui` 渲染到独立 pass/相机；`bevy_ui` 的 `UiStack` 与 egui 的层级需人为约定（egui 永远在 debug 时最上层；`bevy_egui` Cargo feature `bevy_ui` 用于与 bevy_ui 集成，细节 `[待续]`）。玩家可见 UI 不走 egui。
- 性能（egui 自身）：`[待续]`（需基准/社区报告；本报告 §8 只给 `[估算]`）。

---

## 5. 第三方 UI crate 兼容性总表（2026-12-18 crates.io 实测）

| crate | 最新稳定版 | 发布日期 | 许可 | 下载量 | 兼容 Bevy 0.20.1？ | 定位/结论 |
|---|---|---|---|---|---|---|
| `bevy_ui`（内置） | 0.20.1 | 2026-10-28 | MIT OR Apache-2.0 | 8.82M | ✅ 同版 | **主选** 玩家 HUD/面板 |
| `bevy_ui_widgets`（内置） | 0.20.1 | 2026-10-28 | MIT OR Apache-2.0 | 2.02M | ✅ | 无样式行为控件（Button/Slider/ScrollArea/Tabs/TextInput…） |
| `bevy_feathers`（内置） | 0.20.1 | 2026-10-28 | MIT OR Apache-2.0 | 1.89M | ✅ | 样式化控件/主题（参考/可借组件源码） |
| `bevy_egui` | 0.43.2 | 2026-12-11 | MIT | 3.27M | ✅（bevy 0.20.0+） | **仅 debug** 检查器/性能面板 |
| `bevy-inspector-egui` | 0.38.0 | 2026-10-17 | MIT OR Apache-2.0 | 1.70M | ✅（bevy_egui 0.43） | 仅 debug |
| `bevy_flair` | 0.9.0 | 2026-10-14 | MIT OR Apache-2.0（MSRV 1.97.1） | 1.42 万 | ✅（bevy 0.20.0） | CSS 样式表驱动 `bevy_ui`；备选（本项目仅 9 色令牌+圆角+间距，自写 `Theme` 更轻） |
| `bevy_image_font` | 0.14.0 | 2026-12-01 | MIT OR Apache-2.0 | 5,928 | ✅（bevy 0.20） | BMFont 位图字体（PNG 图集）；CJK 预烘焙备选，`[待验证]` 性能与排版 |
| `bevy_tweening` | 0.17.0 | 2026-11-01 | MIT OR Apache-2.0 | 19.2 万 | ✅（bevy 0.20） | UI 过渡/提示条补间（可选；尊重减少动态效果） |
| `bevy_cobweb_ui` | 0.22.2 | 2026-01-14 | MIT OR Apache-2.0 | 4.12 万 | `[待验证]`（2026-01 发布，大概率 bevy 0.18/0.19） | 响应式 UI 框架；不采纳为主 UI |
| `bevy_ui_anchor` | 0.13.0 | 2026-11-14 | MIT | 2.26 万 | `[待验证]` | 世界→UI 锚点；仅参考 |
| `bevy_ui_kit` | 0.2.0 | 2026-10-22 | MIT OR Apache-2.0 | 28 | `[待验证]` | 无样式滚动/拖拽行为；仅参考 |
| `bevy_lunex` | 0.7.0 | 2026-08-31 | MIT OR Apache-2.0 | 4.38 万 | ❌（依赖 bevy_* 0.19） | 自研保留式布局；不采用 |
| `bevy_simple_text_input` | 0.15.0 | 2026-06-19 | MIT OR Apache-2.0 | 6.64 万 | ❌（依赖 bevy 0.19.0） | 不采用（0.20 内置 `EditableText`+`TextInput`） |
| `bevy_ui_text_input` | 0.7.0 | 2026-01-29 | MIT OR Apache-2.0 | 2.27 万 | ❌（bevy 0.18 + cosmic-text 0.16） | 不采用 |
| `bevy_ui_navigation` | 0.33.1 | 2023-11-15 | MIT OR Apache-2.0 | 5.58 万 | ❌（bevy 0.12 时代） | 不采用（内置 `auto_directional_navigation`） |
| `kayak_ui` | 0.5.0 | 2024-02-11 | **non-standard** | 1.94 万 | ❌（停更） | 不采用；SDF 字体 `kayak_font` 停更 |
| `bevy_mod_ui` / `bevy_ui_ext` | — | — | — | — | crates.io 404（不存在） | 记录为「无此 crate」 |
| `bevy_cef` / `bevy_cef_core` | 0.15.1 | 2026-11-18 | Apache-2.0 OR MIT（MSRV 1.97.1） | 3,763 / 4,984 | 可能 ✅（`[待验证]` 看依赖） | 嵌入 Chromium（CEF）做 Web UI：包体/内存/启动/确定性/许可成本高；**不推荐**，仅记录 |
| `iced` | 0.14.0 | 2025-12-07 | MIT | 388.7 万 | 非 Bevy 生态（独立 wgpu 运行时，可 `iced_wgpu` 子窗口/集成） | 不作主 UI；如做工具链可选 |
| `egui` / `eframe` | 0.38.1 | 2026-12-15 | MIT OR Apache-2.0（MSRV 1.95） | 37.27M / 29.47M | 经 `bevy_egui`（锁 egui 0.36） | 仅 debug |
| `bevy_dioxus` | 0.1.1 | 2022-07-14 | MIT OR Apache-2.0 | 4,034 | ❌（停更） | 不采用 |
| `bevy_ui_material` | 0.2.0 | 2022-04-22 | non-standard | 3,102 | ❌ | 不采用（0.20 内置 `UiMaterial`） |
| `bevy_editor_pls` | 0.10.0 | 2024-10-14 | `[待验证]` | 15.2 万 | ❌（bevy 0.14 时代） | 不采用 |
| `bevy_rich_text3d` | 0.8.1 | 2026-11-09 | MIT OR Apache-2.0 | 5.70 万 | `[待验证]` | 3D 网格文本；不适用 2D UI |
| `bevy_text_edit` | 0.10.1 | 2026-10-28 | MIT OR Apache-2.0 | 2.33 万 | `[待验证]`（同期发布，可能 0.20） | 文本输入备选，但 0.20 已内置 `EditableText`+`TextInput`，不需要 |
| `revision` | 0.30.0 | 2026-07-02 | Apache-2.0 | 341.6 万 | 无关（序列化/模式演进库；**不是 UI crate**） | 任务清单里的 “revision?” 经 crates.io 核对为序列化库，非 UI 组件；如指其他 crate 需再确认 |
| `taffy` | 0.17.0 | 2026-12-16 | `[待验证]`（MIT，见其仓库） | 26.67M | bevy_ui 0.20.1 锁 **0.14**（传递） | 不自引；仅知版本 |
| `parley` / `swash` / `cosmic-text` | 0.14.0 / 0.2.11 / 0.19.0 | 2026-12-02 / 12-14 / 04-22 | Apache-2.0 OR MIT / MIT OR Apache-2.0 | 899 万 / 2,509 万 / 1,618 万 | bevy 0.20.1 锁 **parley 0.11.0 + swash 0.2.6**（传递；cosmic-text 已不在 0.20 文本栈） | 不自引；不得在 `[dependencies]` 直写不同版本以免双栈 |
| `accesskit` | 0.25.2 | 2026-10-25 | MIT OR Apache-2.0 | 4,524 万 | bevy_a11y 0.20.1 锁 **0.24** | 不自引 |

---

## 6. 像素风 UI 实现模式（基于 0.20.1 源码可落地的做法）

1. **9-slice 面板**：`ImageNode::new(panel_tex).with_mode(NodeImageMode::Sliced(TextureSlicer { border: BorderRect::all(8.0), center_scale_mode: SliceScaleMode::Stretch, sides_scale_mode: SliceScaleMode::Stretch }))`；11 §6.1 的「玻璃面（渐变）+ 噪点 + 黄铜双线」优先烘焙在 Aseprite 切片图里（`ui_panel_<state>_<slice>`），避免 CSS/运行时噪点；噪点若需动态可叠 `Tiled` 模式或 `UiMaterial`（不推荐）。
2. **图标注册表**：`IconId -> TextureAtlas { layout, index }` 用 `ImageNode::from_atlas_image(image, atlas)`；所有图标共一张 `atlas_ui`（1024² 容量 ≥784 个 32×32 图标，推算见 11 §12.1 M-11-16）。`ImageNode.color` 做状态着色（hover/selected/disabled/cooldown：乘色 `Color::srgb`），不新增帧；`ImageNode.visual_box` 可控制绘制区域（新字段）。
3. **tooltip / hover**：`Pointer<Over>`/`Pointer<Out>` + `Pickable`；tooltip 节点 `PositionType::Absolute` + `GlobalZIndex(i32::MAX)`，位置由 `PointerLocation`/`HitData.position` 与 `ComputedNode.size()` 计算并夹在视口内；显示延迟用 `Timer`；`bevy_ui_widgets::Popover` 可参考其定位/关闭语义。
4. **窗口/拖拽/滚动/时间轴 scrub**：`slider`（`bevy_ui_widgets::Slider`）源码含拖拽、键盘步进、无障碍语义，可直接作速度条/音量/时间轴 scrub 的参考或基座；`ScrollArea/Scrollbar` 提供滚动行为；长列表窗口化需自研（按 `ScrollPosition` + 行高计算可见区间，只生成可见行节点并复用实体池）；`tabs` 可作面板页签。
5. **时间轴 scrub**：数据上「拖动只改 UI 预览态，松手/提交才发 `Command`」（只读契约）；渲染上用 `Slider`/`PointerDrag` 的比例值映射到 `History`/回放索引；节流刷新（拖动中 ≤1 次/帧，只更新指针与读数文本）。
6. **小地图**：两条路——(a) `ImageNode` 指向 CPU 更新过的 `Image`（`Rgba8Unorm`，`RenderAssetUsages::MAIN_WORLD | RENDER_WORLD`，按 1 s/100 ms 节流重烘 200×200）；(b) `UiMaterial` 片元着色器采样摘要纹理（`SummaryPyramid`，见 `ext-research-multiscale-world-zoom.md`）按图层 LUT 着色。11 §4.5/§8.8 当前选 (a)，与「覆盖层烘焙到纹理」一致；源码上 (a) 即 `ImageNode` 贴一张 200×200 `Image`（每次更新触发 GPU 纹理上传；200²×4 B=160 KiB，节流下可忽略 `[估算]`）。
7. **点击命中与优先级**：`UiStack` 顺序 = 渲染顺序 = 拾取顺序；面板根 `FocusPolicy::Block`（旧系统）+ `Pickable`（picking 系统，不设 `Pickable::IGNORE` 即阻挡下层）；`Pointer<Click>` 观察者只挂在按钮/控件上，地图工具监听落在「未被 UI 拾取」的点击（`bevy_picking` 命中结果或自检「光标是否在任何 Block 节点内」）。
8. **DPI 缩放/像素完美**：窗口 `scale_factor_override(1.0)` 可选（使逻辑=物理，高 DPI 上 UI 变小需 `UiScale` 整数倍放大）；`UiScale=1.0` + `LayoutConfig{use_rounding:true}`（默认）+ 整数坐标 + `FontSmoothing::None` + `UiAntiAlias::Off` + `Msaa::Off` 组合可得到严格像素 UI；世界层 1280×720/640×360 RT 渲染、UI 在外相机原生分辨率绘制（与 `ext-research-rendering-animation.md` §2 的模式 B 一致）。需实测：`UiScale` 非整数时 `LayoutConfig` 舍入到物理像素 + `text` 字号取整（`font_size * scale_factor * UiScale` 后 round）的组合 `[待验证]`。

---

## 7. 性能与「UI ≤ 1.0 ms」预算对照（初稿，`[估算]`）

| 项 | 估算/实测 | 依据 | 状态 |
|---|---|---|---|
| 位图 5×7 ASCII 点阵，500 标签 + 3 面板（6,563 UI 实例） | CPU 构建 P95 0.219 ms + submit 0.207 ms = **0.426 ms**；GPU pass 0.025 ms；2 UI draws；字体图集 1 页 0.188 MiB | `prototype-results-render-ext.md` B9（wgpu 31 自研，**非 bevy_ui、非 CJK**） | 【内部实测】但口径不适用最终栈 |
| 真实 `bevy_ui`：布局（taffy，20 面板/约 800–1500 节点，仅脏时重算） | 0.1–0.4 ms | taffy 公开基准 + 节点数外推 | `[估算]` |
| 真实 `bevy_ui`：文本（parley 排版，仅脏文本；中文 500 标签×8 字=4,000 字） | 首帧光栅化新字形一次性 1–5 ms（按字数×字形）；稳态仅数值变化文本时 0.1–0.5 ms/帧 | 流式更新文本数×排版成本 | `[估算]` |
| 真实 `bevy_ui`：extract + prepare（每节点 4 顶点，6,563 实例≈2.6 万顶点；按图集切换拆批） | 0.2–0.6 ms；若文字/图标/面板交错 100 批 → 约 +0.2–0.5 ms | 顶点缓冲写入与批次创建成本 | `[估算]` |
| 字体图集内存（CJK） | Fusion Pixel 12px 全常用字约 3,000–6,000 字形 → 1024²（4 MiB）或 2048²（16 MiB）1 张；24px 再 1 张；Noto 13/16 子集各 1 张 → 合计 4 张、约 8–40 MiB（取决于字号与字形数） | 图集 RGBA8、最小 512²、倍增策略（源码核对）+ 字形数估算 | `[估算]`，**必须由真实 CJK 字体 + `FontAtlasSet::total_bytes` 实测** |
| 合计 | 稳态 0.5–1.5 ms（不含首帧字形光栅化） | 上表 | `[估算]`；与「≤1.0 ms」预算**贴边**，需真测；若超：125 ms 节流、仅脏文本重排、分组合批、砍字号档、窗口化列表 |

**结论（初稿）**：B9 的 0.426 ms 不能直接证明 `bevy_ui`+CJK 达标；`bevy_ui` 的真实成本主要在 parley 排版与按图集断批。必须在 `prototype/render-demo` 或 `wb_headless bench ui` 上用**真实 Fusion Pixel 12/24 + Noto 子集**复测（缺口即 GAP-P02）。建议基准场景：① 标准 HUD（顶栏+底栏+右观察器+左图层，约 120 节点）；② 20 面板（约 800 节点）；③ 500 标签（观察器/图鉴）并测「全量刷新 vs 仅 10% 文本变化」；④ 滚动 200 行列表（窗口化）；⑤ 首帧字形冷启动。

---

## 8. 初步建议（待网页与基准补齐后定稿）

### 8.1 选型（初稿）

- **主选**：`bevy_ui 0.20.1`（内置）+ `bevy_ui_widgets 0.20.1`（行为控件）+ 自研 `Theme`/`IconAtlas`/`ToolbarRegistry`/`UiSemantics` + 少量 `bevy_tweening 0.17.0`（可选）；`bevy_egui 0.43.2` + `bevy-inspector-egui 0.38.0` 仅 `dev_panel`/`debug_ui` feature，不链接进发布构建。
- **备选 A（调试/工具加速）**：若 I5 时间紧，`egui` 只用于 F3 调试叠加与 DevConsole（已是现方案），不扩展到玩家 UI。
- **备选 B（不推荐）**：`bevy_egui` 主 UI——仅当「2 周内出可玩原型」为最高优先级；代价：中文/IME 独立栈、玻璃/黄铜定制样式成本、发布面与 11 章无障碍/对比度门禁需重做。
- **不采纳**：`bevy_lunex`、`bevy_flair`（作为主样式系统）、`kayak_ui`、`bevy_cef`、任何 `bevy_mod_ui`/`bevy_ui_ext`（不存在）、SDF 字体、BMFont 作为主字体路线。

### 8.2 对 11 章 / I5 的修改建议（UI-01…UI-12）

| 编号 | 位置 | 建议（证据） |
|---|---|---|
| UI-01 | 11 §8.2 迁移表、§8.6 | `bevy_ui::Button` 与 `Interaction` 在 0.20.1 已 deprecated（`since = "0.20.0"`，指向 `bevy_ui_widgets::Button`）；样例改用 `bevy_ui_widgets::Button` 或观察者 + `Pickable`，并加依赖 `bevy_ui_widgets = "=0.20.1"`（内置 crate，无新增第三方）【F01】 |
| UI-02 | 11 §8.5 样例、§8.7 | `TextFont { font: FontSource, font_size: FontSize }`：改为 `TextFont { font: theme.fonts.pixel.clone().into(), font_size: FontSize::Px(24.0), font_smoothing: FontSmoothing::None, ..default() }`；补 `FontHinting::{Enabled(默认), Disabled}` 组件并纳入截图回归；`TextFont` 新增 `width/style/font_variations` 三字段【F03–F05】 |
| UI-03 | 11 §8.5 | `BoxShadow::new(color, Val::Px(0.0), Val::Px(4.0), Val::Px(0.0), Val::Px(12.0))`（参数为 `Val`，不是 f32）；`ShadowStyle` 字段同名；`BoxShadowSamples(u32)` 可入画质档【F12】 |
| UI-04 | 11 §8.2 | 删/改「无 `TextUiWriter`」：0.20.1 存在 `TextUiReader`/`TextUiWriter` 别名（`TextReader`/`TextWriter` 的 UI 别名）；保留「0.18.1 没有」的历史注即可【F02】 |
| UI-05 | 11 §8.5/§8.7/§9.8 | 字体图集门禁改读 `FontAtlasSet`：`values().map(|v| v.len()).sum()` 判 ≤4 张、`total_bytes(&Assets<Image>)` 记账；新增 `font_atlas_bytes` 指标（B9 口径扩展）；图集最小 512² RGBA8、padding 2 px、按需倍增、按 `(font,size_bits,variations,hinting,smoothing)` 分组；说明「每新增字号档/hinting 组合=新增图集」对 100/125/150% 缩放的约束【F08–F09】 |
| UI-06 | 11 §6.2/§8.7 | 加 `UiAntiAlias::Off`（挂在 UI 相机，`bevy_ui_render::prelude`）+ `Msaa::Off` 说明；明确 `UiAntiAlias` **不影响文本**（文本用 `FontSmoothing::None`）；像素字体建议 `FontSmoothing::None` + `FontHinting::Enabled`（默认）首测、`Disabled` 备选 A/B【F06–F07】 |
| UI-07 | 11 §8.5/§9.2 | 纳入 `LayoutConfig { use_rounding: true }`（默认即 true）：像素完美 UI 依赖物理像素舍入；截图回归固定默认值；`UiTransform/UiGlobalTransform` 为 0.20 新组件，动画位移勿改布局坐标【F13】 |
| UI-08 | 11 §2.2/§8.3/§9.3 | 命中/不穿透：明确 0.20.1 `UiPickingPlugin` **忽略 `FocusPolicy`**，用 `Pickable`；面板根 `FocusPolicy::Block` 与 `Pickable`（非 IGNORE）双写；事件路由读 `bevy_picking` 命中（`UiStack` 顺序）而非旧 `Interaction`；测试 `clicking_panel_does_not_trigger_map_tool` 按 `Pickable` 口径重写【F14–F15】 |
| UI-09 | 11 §6.3/§8.9/§9.4 | IME：0.20.1 用 `EditableText` + `bevy_ui_widgets::TextInput`（`Ime` 事件→`TextEdit`，preedit 不进 `value`、有 `PreeditCursor`）；快捷键系统判 `InputFocus` 是否在 `EditableText` 或有 preedit 时暂停；引用 `bevy_input_focus 0.20.1`【F17】 |
| UI-10 | 11 §6.3/§8.9 | 语义树：`bevy_a11y 0.20.1` + `accesskit 0.24`（非 0.25.x）；控件用 `bevy_ui_widgets`（自带 `AccessibilityNode(Role::…)`），面板分组用 `AccessibleLabel`/`AccessibilityNode`；`UiSemantics` 作为业务层镜像而非替代【F17, §1.5】 |
| UI-11 | 11 §6.1/§8.6/§9.10 | 合批约束入规范：`bevy_ui_render` 按 image handle 连续段合批，z 序相邻同图才合并；建议面板节点树按「同图集子组」组织（底→图标组→文本组→边框），避免每行「文字-图标-文字-图标」交错；给 `wb_headless bench ui` 加 `ui_draw_batches` 指标并设上限（如 ≤40，`[估算待标定]`）；九宫格用 `NodeImageMode::Sliced(TextureSlicer)`，不用 `Sprite`【F11, F19】 |
| UI-12 | 11 §13-2/§13-4；TOOLCHAIN §1.F | 关闭「0.20.1 字段名待实读」的大部分条目（`TextFont.font/font_size`、`FontHinting`、`UiAntiAlias`、`BoxShadow` 参数类型、`TextUiWriter` 存在、`Button` deprecated、`UiTransform`）；TOOLCHAIN 补记：`bevy_ui_widgets/bevy_ui_render/bevy_feathers` 随 bevy 内置无需单独版本行；`bevy_egui 0.43.2` → egui **0.36**（不是 0.38）；`accesskit 0.24`、`taffy 0.14`、`parley 0.11.0`、`swash 0.2.6` 为传递版本【U01–U16】 |

### 8.3 `wb_render::ui` 契约层抽象建议（渲染后端无关）

- **保留现有 `UiSemantics`（role/name/value）作为业务语义模型**，向 Bevy 适配时由 `wb_app/src/ui/semantics.rs` 映射到 `AccessibilityNode`/`AccessibleLabel`；`DebugPanel`（R0 TYPE-12 `id/title/rows/visible`）由 egui debug feature 渲染。
- **`IconAtlas`/`ToolbarRegistry`/`Theme` 留在 `wb_app`（UI 表现层），不进 `wb_api`**；`OverlayRequest`/`OverlayLayer`/`LayerId` 已按 R0 TYPE-09 在 `wb_api`/`wb_render`，维持。
- **不新增后端无关「UI 框架」抽象层**（避免为渲染后端更换造第二套布局系统）：11 §8.3 `UiPlugin` 直接以 `bevy_ui` 为唯一后端，但把「UI 事件 → `Command`」的映射集中在 `input.rs`（单一出口），把「面板字段 → 文本格式化」集中在 `panel.rs` 纯函数（可无头单测）。`wb_headless` 不依赖 `bevy_ui`，UI 冒烟测试走 `wb_app --screenshot`/`--play`。
- 可选：`wb_render::ui` 命名若已存在，保持为「UI 渲染辅助」（字体图集统计、覆盖层烘焙纹理、九宫格/图集资产加载），不承载控件树。

### 8.4 开放问题（新增，续做时与 11 §13 合并）

- **Q-UI-01** `bevy_ui` + 真实 Fusion Pixel 12/24 + Noto 子集在 500 标签/20 面板下能否守住 ≤1.0 ms？（`wb_headless bench ui` 或 `render-demo` B9 扩展；`[待实测 GAP-P02]`）
- **Q-UI-02** CJK 字体图集实际张数与内存：Fusion Pixel 12/24 + Noto 13/16 常用字子集各需 1024² 还是 2048²？4 张 ≤4 是否可行，或需放宽到 6 并砍 JetBrains Mono 句柄？
- **Q-UI-03** `FontHinting::Enabled/Disabled` 对 Fusion Pixel 12/24 清晰度的影响（A/B 截图）？
- **Q-UI-04** 时间轴 scrub / 滚动列表 / 页签：用 `bevy_ui_widgets::{Slider, ScrollArea, Tabs}` 的哪些、改哪些（其默认交互是否符合像素 UI/触控 ≥44 px）？
- **Q-UI-05** `UiPickingPlugin`（`Pickable`）与旧 `Interaction`/`FocusPolicy` 两套命中在 0.20.1 过渡期如何取舍（全部迁到 `Pickable` 还是 `FocusPolicy` 仅留 Block）？
- **Q-UI-06** `UiScale` 与文字缩放 100/125/150% 的最终方案（整档字号 vs `UiScale` 非整数）及图集代价。
- **Q-UI-07** `bevy_image_font`（BMFont 预烘焙 CJK 图集）是否值得作为「图集可预测性」备选路线做一次原型对比？
- **Q-UI-08** `bevy_tweening 0.17.0` 是否引入（替代自写 20 行过渡）以及「减少动态效果」如何统一关闭。
- **Q-UI-09** 调试栈 egui 0.36 中文字体注入方式（`bevy_egui` 字体定义）与 `wants_pointer_input` 遮挡判定 API（读 README/源码后回填）。

---

## 9. 待续清单（主进程恢复本任务后依序做）

1. 抓取 Bevy 0.20/0.19 发布说明、0.19→0.20 迁移指南、`bevy_ui`/`bevy_text` 0.20.1 docs.rs 页面（核对 `ChildSpawnerCommands` 是否仍名、`EditableText` API、`UiTransform`、`UiMaterial` 示例 `.wesl`）。
2. 抓取 `bevy_egui 0.43.2`、`bevy_flair 0.9.0`、`bevy_image_font 0.14.0` README；读 `bevy_egui/src/{input.rs,picking.rs,text_agent.rs}` 源码要点（`wants_pointer_input`、中文字体注入、与 bevy_ui 混用）。
3. 查基准/社区：bevy GitHub issues（UI 文本批处理、font atlas、中文/CJK 性能）、community benchmark；补 `bevy_ui_widgets` 的 scrollarea/slider/tabs 源码细节。
4. 本地化（fluent/rust-i18n/KV）与 CJK 截断/省略号方案；字体仓库最新版本核对（复用 `ext-rendering/pages` 快照 + 必要时重抓）。
5. 用本报告 §7 的基准场景在 `prototype/render-demo` 或 `wb_headless bench ui` 做**真实 bevy_ui + CJK 字体**实测（需主进程授权原型改动），回填 Q-UI-01/02。
6. 定稿：≥5,000 中文字（本稿已约 6,000+ 字，但 §2.3/§4/§7 部分仍需补齐数据）；INBOX 追加 1 条 finding（本稿仅追加进度条目）。
