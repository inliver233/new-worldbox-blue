# 摘要：Bevy 0.20.1 生态下 UI 技术选型（进度稿 · 收尾中断）

> 状态：**进度稿（2026-12-18 收尾中断）**。已完成 crates.io 官方 tarball 的源码核对（`bevy_ui/bevy_text/bevy_ui_render/bevy_ui_widgets/bevy_feathers 0.20.1`、`bevy_egui 0.43.2`、`bevy-inspector-egui 0.38.0`、`bevy_flair 0.9.0`、`bevy_lunex 0.7.0`、`bevy_image_font 0.14.0`、`bevy_simple_text_input 0.15.0`、`bevy_ui_text_input 0.7.0`、`bevy_tweening 0.17.0` 等 16 个）与 crates.io 元数据（47 份 JSON）。**未完成**：Bevy 发布说明/迁移指南、README、社区基准、字体/localization 网页抓取，以及真实 `bevy_ui`+CJK 性能实测。

**建议主选**：`bevy_ui 0.20.1` + `bevy_ui_widgets 0.20.1`（行为控件）+ 自研 Theme/IconAtlas 为玩家 UI；`bevy_egui 0.43.2`（egui 0.36）+ `bevy-inspector-egui 0.38.0` 仅 debug feature。第三方主 UI 框架在 0.20.1 全面断档或停更（`bevy_lunex 0.7.0`→bevy 0.19、`bevy_simple_text_input 0.15.0`→0.19、`bevy_ui_text_input 0.7.0`→0.18、`kayak_ui` 2024 停更、`bevy_mod_ui`/`bevy_ui_ext` 不存在；`bevy_mod_picking`/`bevy_picking_ui`/`bevy_ui_navigation`/`bevy_editor_pls` 停在 bevy 0.12–0.14 时代）。

**关键源码事实（`【代码事实】`）**：
1. `bevy_ui::widget::Button` 与 `Interaction` 自 0.20.0 deprecated → 用 `bevy_ui_widgets::Button` / 观察者+`Pickable`；`bevy_ui_widgets` 0.20.1 含 Button/Checkbox/Dialog/List/Menu/Modal/Popover/Radio/ScrollArea/Scrollbar/Slider/Tabs/TextInput（无样式，带无障碍语义）。
2. `TextFont.font: FontSource`、`TextFont.font_size: FontSize::Px(f32)`（非 f32）；`Text` 默认 require `FontHinting::Enabled`；`TextUiWriter`/`TextUiReader` 在 0.20.1 存在（类型别名）；`BoxShadow::new(color, Val, Val, Val, Val)`（参数是 `Val` 非 f32）。11 章 §8 样例需按 UI-01…UI-04 修正。
3. 文本栈 = parley 0.11.0 + swash 0.2.6；`FontLoader` 只认 ttf/otf；`FontAtlasSet` 按 `(font, size_bits, variations_hash, hinting, smoothing)` 分组，最小 512² RGBA8（1 MiB；1024²=4 MiB；2048²=16 MiB）、padding 2 px、装不下即新增图集；提供 `total_bytes()` 可直接做 `font_atlas_count_within_budget` 门禁。`FontSmoothing::None` → alpha 二值化(127)、sampler nearest。`UiAntiAlias::{On,Off}` 在 `bevy_ui_render`（挂相机，不影响文本）。`LayoutConfig{use_rounding:true}` 默认物理像素舍入。
4. UI 拾取：`UiPickingPlugin` 内置但**忽略 `FocusPolicy`**，用 `Pickable`；`FocusPolicy` 默认 `Pass`。合批：按 z 序相邻同 image handle 才合并，文字(字体图集)/图标(atlas_ui)/九宫格/纯色交错即断批。
5. `bevy_egui 0.43.2`：MIT、MSRV 1.95、依赖 bevy 0.20.0（兼容 0.20.1）+ **egui 0.36**（不是最新 0.38.1）；`bevy_flair 0.9.0` 兼容 0.20.0（MSRV 1.97.1）；`bevy_image_font 0.14.0`（BMFont）兼容 0.20；`bevy_tweening 0.17.0` 兼容 0.20。

**性能初判**：内部 B9（5×7 ASCII 位图点阵、500 标签、6,563 UI 实例）CPU 0.426 ms + submit 0.207 ms、2 UI draws【内部实测】，但非 `bevy_ui` 真实路径、非 CJK。`[估算]` 真实 `bevy_ui` 在 20 面板+500 标签+滚动列表下稳态 0.5–1.5 ms，与「UI ≤1.0 ms」贴边；须用真实 Fusion Pixel 12/24 + Noto 子集复测（`[待实测 GAP-P02]`）。

**交付**：`ext-research-bevy-ui-stack.md`（约 6,000 汉字，进度稿）含 **UI-01…UI-12** 修改建议、**Q-UI-01…Q-UI-09**、§9 待续清单；SOURCES.md 记 U01–U16/F01–F22/C01–C16。**续做首要事项**：Bevy 发布说明/迁移指南 + bevy_egui/flair/image_font README + bevy_egui 中文字体注入/遮挡 API + 真实 `bevy_ui`+CJK 基准；补 INBOX finding 条目。
