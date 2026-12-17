# I6 UI/字体资产包实现审校（`i6-fonts-ui-assets` @ `b484d9e`）

> 独立只读审校｜对象：`feat/i6-fonts-ui-assets` @ `b484d9e`（父 `46f4fda`；worktree `E:/新worldbox项目调查/game-worktrees/i6-fonts-ui-assets`）｜审校时 game main `b0eeaf6`（0 个 `assets/`/`tools/` 文件，与本分支无文本冲突）
> 对照：`GAME_DEV_REQUIREMENTS.md` §1 UI-SCR-01…08、§3 ART-19/20/21/30/39、`V0_PLAYABLE_SLICE.md` V0-13、`docs/I6_FONTS_UI_ASSETS_REPORT.md`、`assets/fonts/CREDITS.md`、`assets/ui/README.md`、`i6-real-assets-a1 @ 9061d24`、`i6-real-assets-a1-extra`（WIP）
> 方法：只读；`git archive b484d9e` 到仓库外副本 `E:/新worldbox项目调查/tmp/review-fonts/repo` 后复跑脚本；独立下载上游字体核对 sha256 与逐字节内容；独立 PNG/字体/RON 解析；未改 game 仓/worktree/分支，未合并。

---

## 0. 结论摘要

**结论：有条件通过（Conditional Pass）｜评分 8.5/10｜P0×0 / P1×2 / P2×9｜可合并（本分支对 main 零冲突、零 Rust 改动），但合并后不得同时激活两套 32×32 图标 / 两套 ASCII 位图字体，须按 §6 裁决单一真源。**

- **许可与来源：全部实证通过**。独立重新下载 Fusion Pixel release zip（sha256 `aa6b4da3…` 与记录一致）、Noto Sans SC 源 OTF（`faa6c9df…` 与记录一致）、Noto `Sans/LICENSE`（`6a73f954…` 与入仓副本逐字节相同）；zip 内 `fusion-pixel-12px-proportional-zh_hans.ttf`、`OFL.txt`、3 份上游许可与入仓文件**逐字节相同**；用 fontTools 4.69.1 重跑 `subset_fonts.py` 得 `noto-sans-sc-subset.otf` **sha256 与入仓完全一致**（`1a38c8a0…`，175,884 B，685 码位/1,027 字形，411/411 语料覆盖）。两字体内部 name 表均保留版权与 OFL 字段。无 AI 生成像素（全部程序化原创 + 上游 OFL 字体）。
- **规格符合：高**。`check_ui_assets.mjs` 实跑 **28 PASS / 0 WARN / 0 FAIL / 1 INFO** 与报告一致；独立复验图标 39 个全部 32×32/四边 2px 透明/二值 alpha/5–16 色/100% P02 描边/连通域 ≤2/受光沿:背光沿 1.45–2.61/三哈希唯一；透明像素 RGB 全 0（27,062 px 实测）；九宫格 31/32 中心与边条完全可拉伸；RON 镜像 102 帧/32 控件/39 图标/133 字形**数值逐项与 JSON 一致**（校验器只做子串检查，本次独立补验）；PIL/FreeType 实际加载两字体并渲染中文成功。
- **实际视觉：良好**。Read 实际查看 `contact_sheet.png`、`hud_mock_1280x720.png`、4× 放大图集与 bitmap8 暗底 6× 图：图标统一左上暖主光、轮廓清晰、24px 行可辨、风格一致；珐琅玻璃 + 黄铜双线 + 羊皮纸噪点 HUD 样张观感接近目标风格；bitmap8 133 字形手绘清晰可读。
- **P1×2**：① 与 `i6-real-assets-a1` / 在飞 `i6-real-assets-a1-extra` 的**跨包重复**：extra 正用同一规格（32×32/28×28 内容/2px 留白/1px P02 描边/≤16 色）生成 **135 个 canonical `icon_<cat>_<id>`**，与 `ui_icon_*` 39 个中 **16 个 spec_alias 完全同名**（extra 32×32 命中 16/16；a1 16×16 命中 13/16），且存在 `ui_icon_minimap` vs `icon_nav_fullmap` 等概念重叠；另有两套 ASCII 位图字体——`assets/art/atlas/font.png`（94 字形、**advance 6**、5×8）vs `assets/fonts/bitmap8.png`（133 字形、**advance 8**、7×8），而 `wb_render::ui::measure_text` 用 `ASCII_GLYPH=[8,8]`（bitmap8 吻合，art font 不吻合）。报告 §6 只讨论了图标 alias 与色板，未提字体重复。② **运行时字体回退链是硬依赖**：Fusion Pixel 缺 8/38 个 bitmap8 符号（`✓ ✗ ⚠ ‹ › ≤ ≥ ≠`）、Noto 子集缺 `✗ ⏸`，Bevy 不自动跨 `Font` 句柄回退；若 V0-11/12 不实现逐字回退或统一用 Fusion Pixel 为主字体，这些符号/非语料汉字会显示 tofu。报告仅以「语料外 2 个符号由 Fusion/bitmap8 兜底」轻描淡写。
- **P2×9**：`cubic-11/OFL.txt` 被误称为「OFL 原文」（实为 Cubic 11 自由软件许可 + M+/JF Dot OFL 文本，文件本身已正确随包）；`ui_slider_thumb` 中心含 2×2 玉色握点导致 9-slice 中心不平面（与报告「中心切片平坦可拉伸」不符）；校验器若干缺口（`icons.policy` 无 FAIL 分支、主光比在 litN/shN=0 时静默跳过、图标透明 RGB 未查、RON 仅子串、字体哈希/name 表未查、禁用 α 阈值 118 略宽）；总大小口径漏算 `LICENSES/` 18,437 B 与 `reports/` 9,987 B（全文件 7,945,065 B）；语料 411 字为手工汇编、未从 `lang/*.ron` 派生（缺 采集/浆果/饥饿/东南/月/全屏/分辨率 等）；许可台账 schema 与 art 不一致、缺仓级 `THIRD_PARTY_NOTICES`；`subset_fonts.py --download` 哈希不符只告警不失败；23/39 图标无 canonical alias；报告「28×28 内容」「24px 可辨」措辞偏宽。
- **复跑测试**：`cargo test --workspace --locked`（复用 `E:\rust\target-uia`）**50 个 `test result: ok` / 0 FAILED**，与报告一致；分支 0 个 Rust 改动、0 个新增 Rust 测试。

---

## 1. 审校对象与范围

- 提交：`b484d9e122fcef984cc5b602f2fea90398ef0d66`（`feat(assets): UI/font pack…`），基于 `46f4fda`；`git diff --stat 46f4fda..b484d9e` 仅 36 文件：
  - `assets/fonts/**` 12 文件（8 顶层 + `LICENSES/` 4）；`assets/ui/**` 15 文件（11 顶层 + `preview/` 2 + `reports/` 2）；`tools/ui_assets/**` 9 文件（3 脚本 + 5 lib + 1 py）；`docs/I6_FONTS_UI_ASSETS_REPORT.md`；合计 37 文件（`git show --name-only` 实测）。
  - 无 Rust/Cargo/CI/其他目录改动；未触碰 `assets/art/**`、`tools/art/**`。
- main `b0eeaf6` 中 `assets/`、`tools/` 为 0 文件；`git merge-tree` 模拟合并无冲突。worktree 审校前后 `git status --short` 为空。

## 2. 独立复验记录

| 项 | 方法 | 结果 |
|---|---|---|
| 校验器 | `node tools/ui_assets/check_ui_assets.mjs`（仓库外副本，Node v24.11.1） | **28 PASS / 0 WARN / 0 FAIL / 1 INFO**；总 7,916,641 B（ui 378,932 + fonts 7,537,709）；`regen.*` 两项逐字节一致 |
| 生成可复现 | `gen_bitmap_font.mjs --check`、`gen_ui_assets.mjs --check`（代码确认：真重新生成并 `Buffer.equals` 比对） | PASS，逐字节一致 |
| Noto 子集复现 | 下载源 OTF 到仓库外；`pip install --target <tmp> fonttools`；`python tools/ui_assets/subset_fonts.py --src … --out <tmp> --fonttools …` | 源 `faa6c9df…` 一致；输出 `1a38c8a0…` **与入仓逐字节相同**；685 码位/1,027 字形；语料 411/411 |
| Fusion 来源 | 下载 release zip `2026.11.10`（51,250,684 B） | zip sha256 `aa6b4da3…` 一致；zip 内 zh_hans TTF 与 `assets/fonts/fusion-pixel-12px.ttf` **逐字节相同**；`OFL.txt`、`LICENSES/{ark-pixel,cubic-11,galmuri}` 均与 zip 内逐字节相同 |
| Noto 许可 | 下载 `notofonts/noto-cjk/main/Sans/LICENSE` | 与 `assets/fonts/LICENSES/noto-sans-sc/OFL.txt` 逐字节相同（`6a73f954…`） |
| 字体可读性 | fontTools 解析 + PIL 13/FreeType 实际加载渲染（12/24 px Fusion；13/16 px Noto） | 两字体 `ImageFont.truetype` 成功、name 表完整、中文/ASCII/符号渲染正常；Fusion 覆盖繁体/生僻字示例（舊/龍/饕餮/龘 等） |
| PNG 有效性 | 独立用 PIL 打开 + 自写解码统计 | `atlas_ui.png` 1024×128 RGBA、`bitmap8.png` 128×72 RGBA、预览 880×1404 / 1280×720；atlas 131 唯一 RGBA、41 个 alpha 值（0..255） |
| 9-slice 可拉伸 | 独立逐帧检查中心区、上/下边条（沿 x 均匀）、左/右边条（沿 y 均匀） | 31/32 完全平面；**`ui_slider_thumb` 中心 4/32 像素不同**（x=5..6,y=7..8 为 2×2 `#6fc7aa` 握点） |
| 图标独立复算 | 32×32 切片重算 bbox/颜色/rim 比/RGBA 哈希/透明 RGB | 39/39：bbox 18×16…28×28 全部落在 [2..29]；5–16 色；rim 1.45–2.61 且无 litN/shN=0；RGBA 哈希与 `atlas_ui.json`/`icons.json` 全等且 0 重复；透明像素 27,062 个全部 RGB=0 |
| RON 数值对账 | 独立解析 RON 行与 JSON 比对 | `atlas_ui.ron` 102/102 rect+canvas 一致；`ui_slices.ron` 32/32 border 一致；`icons.ron` 39/39 rect+rgba_hash 一致；`bitmap8.ron` 133/133 rect 一致 |
| 像素细节 | 独立统计 | 禁用帧 `ui_button_disabled`/`ui_checkbox_disabled` 最大 α=115（0.451）；噪点 28 px α=13..18；冷却环 300/1024 不透明；`select_frame`/`focus_ring`/`minimap_viewport` 仅 `#2a1a12`+`#ffe9b4` 两色 |
| 色板对账 | 比对 `palette.rs` ↔ `palette_ui.json` ↔ `assets/art/palette.json`/`palette.ron` | 64 色逐项一致（P60 `#ff3b30`、P02 `#2a1a12`）；9 令牌一致；art 侧 64 hex 全含 |
| 工作区测试 | `cargo test --workspace --locked`（`CARGO_TARGET_DIR=E:\rust\target-uia`） | **50 个 `test result: ok`，0 FAILED**（与报告一致） |

## 3. 许可 / 来源 / AI 合规

1. **Fusion Pixel 12px**：OFL-1.1 实证成立。`OFL.txt` 含 `Copyright (c) 2022, TakWolf (https://takwolf.com)` 与完整 SIL OFL 1.1 正文，与官方 release zip 内文件逐字节相同；TTF 内部 `name` ID 0/13/14 亦含版权、OFL 声明与 URL；zip 内 3 份上游许可（Ark Pixel OFL、Galmuri OFL、Cubic 11 混合许可）原样随包。仅重命名未改字节。署名字符串与 URL 写入 `CREDITS.md`/`SOURCES.csv`。
2. **Noto Sans SC 子集**：源 OTF sha256 与记录一致、`Sans/LICENSE` 与入仓逐字节一致；子集为 Modified Version（OFL 允许），name 表保留 `© 2014-2021 Adobe`、`Noto Sans SC` 与 OFL 字段；Noto 无 Reserved Font Name（RFN 属 Source，子集未使用该名）；`SOURCES.csv` 记 `modified=true` 与修改说明；重跑逐字节可复现。
3. **bitmap8**：自研程序化点阵（脚本内手绘），无第三方字形、`ai_assisted=false`。
4. **AI 合规**：全部资产为脚本生成/手绘 + 上游 OFL 字体，无 AI 直接像素；无商业游戏素材引用。
5. **瑕疵（P2）**：`CREDITS.md` §2 与报告 §1.1/§2.1 把 `LICENSES/cubic-11/OFL.txt` 统称为「上游拼合字体 OFL 原文」——实际该文件开头为 Cubic 11 自有自由软件许可 + JF Dot M+H/M+ BITMAP 许可，后段才是 OFL；文件本身正确随包，仅描述需更正。`LICENSES/noto-sans-sc/OFL.txt` 本身无版权行（上游 `Sans/LICENSE` 原样如此），版权靠字体 name 表 + `CREDITS.md` 承载，建议在 CREDITS 的署名行补 `© 2014-2021 Adobe`。尚无仓级 `THIRD_PARTY_NOTICES.txt`/`CREDITS.csv`（ART-20 期望），且 `assets/fonts/SOURCES.csv` 列结构与 `assets/art/licenses/SOURCES.csv` 不同，合并时统一。

## 4. 规格符合

- **字体规格**：Fusion `sfnt 0x00010000`、upem 1200、37,678 字形、cmap 38,213、CJK 19,546/20,992（93.11%）、ASCII 95/95、语料 411/411；Noto `OTTO`/CFF、upem 1000、1,027 字形、685 码位、ASCII 95/95、语料 411/411；bitmap8 128×72、cell 8×8、advance 8、ascent 7/descent 1、133 字形（ASCII 95 + 38 符号）、132 个非空位图唯一、空格 blank、P08 白 + 二值 α、JSON/PNG/RON 同步。与 `wb_render::ui::ASCII_GLYPH=[8,8]`、`MAX_FONT_HANDLES=2`、`MAX_FONT_ATLASES=4` 对齐（bitmap8 为纹理兜底而非第 3 个 Bevy 字体句柄，需在接入时明确）。
- **图集**：1024×128 POT RGBA8、10,380 B、gutter 2/border 2、102 帧（39 图标 + 32 九宫格 + 4 光标 + 9 令牌 + 4 角饰 + 2 分隔线 + 2 角标 + 8 控件 + 冷却环 + 噪点）、无重叠/间距 ≥2/边界 ≥2/帧外无杂像素、利用率 49.35%。`atlas_ui.json` 结构满足 i5 `AtlasMeta::from_json_str`（已核对解析器：`anchor` 接受 `[x,y]`/`{x,y}`/`null`，未知字段忽略；`validate()` 的 POT/时长/未裁剪/锚点条件均满足）；`atlas_ui.ron` 与 i5 `atlas.ron` 同形（多出的 `slice/colors/utilization` 为附加字段）。
- **图标（39）**：32×32 画布、内容 bbox 18×16…28×28 均在 28×28 内容框内、四边 ≥2 px 全透明、二值 α、5–16 色、颜色 ⊆ P01–P64 ∪ 9 令牌、釉色 ≤8、外描边 P02 占比 100%（≥90%）、连通域 ≤2（≤3）、受光沿:背光沿 1.45–2.61（≥1.15）、三哈希唯一、24px 轮廓 ≥30 px 非空且唯一。命名 `ui_icon_*` 合法但**非** ART-19 的 `icon_<cat>_<id>`（见 §6）。
- **九宫格/控件**：32 个必需帧齐备；切边 ≥2 且 l+r<w、t+b<h；`ui_slices.json/.ron` 一致；28 个 V0 必需帧 + 4 附加；31/32 可拉伸（`ui_slider_thumb` 例外，见 P2-2）。状态规则与 `theme.ron` 一致（选中 2px `#ffe9b4`、悬停 +10%、禁用去饱和 60% + α0.45、焦点环）。
- **光标/令牌/噪点/冷却环**：4 光标尺寸与 hotspot 合理（default 1,1 在箭头尖；hand 6,2 在指尖；crosshair/pan 12,12 居中）；9 令牌色块中心色 = `palette.rs` `UI_TOKENS`；噪点 16×16 α≤18；冷却环 32×32 实测 8 段。
- **色板**：`palette_ui.json` 世界 64 色与 `palette.rs`、`assets/art/palette.json` 三方一致；非图标帧 100% ∈ P01–P64 ∪ 9 令牌 ∪ 5 玻璃色（禁用帧按规则豁免、α≤115）；透明 RGB=0；光标二值 α。玻璃 5 色（`#1d403b/#142f2d/#0f2422/#b8935d/#e5c185`）不属于 64 世界色，文档已单列于 `palette_ui.json.glass`/`theme.ron`，符合 ART-03「world/ui/fx 三段独立」方向，但 `palette.rs` 尚无 ui 段，后续合并 `palette.ron` 时需补 ui 段（与 art 审校 P2-④ 一致）。

## 5. 实际视觉质量

- **`contact_sheet.png`**：39 图标 3×/2×/24px（暗底/纸底）可辨，统一左上暖光与 1px 深描边；三类语法（速度=几何数字+玉色下划线、工具/面板=黄铜/玉石器物、状态=红 X/绿勾/金警告/金币 i）清晰；`undo/redo` 弧箭头、`step` 竖条+三角、`speed_ff` 双三角、`power_cancel` 断云+珊瑚 X 语义明确。24px 行虽小仍可区分。
- **`hud_mock_1280x720.png`**：珐琅玻璃面板 + 黄铜双线 + 羊皮纸噪点 + 角饰 + 九宫格拉伸 + 令牌 + 图标 + bitmap8 文本组合，观感统一、信息层级清楚，达到「WorldBox 类 + 精修像素 UI」的 V0 样张水准；不是最终 3A 级精修，但作为 V0 资产包质量良好。
- **`bitmap8.png`（暗底 6× 与 ASCII 点阵检查）**：133 字形全部手工点阵，大小写/数字/标点/箭头/数学/符号可读；`g/j/p/q/y` 有下伸部；`⏸ ⚠ ✓ ✗ ★ ♥ ♪` 等符号清晰。
- **字体实渲（PIL/FreeType）**：Fusion 12px/24px 中文清晰、繁体与生僻字示例有字形；Noto 13/16px 对语料内文本渲染良好。注意：Noto 子集对语料外汉字（测试串中的 玛拉/采集/浆果/饥饿/东南）显示 tofu——符合已知 open #1，但证明 Noto 不能作为任意中文的主字体，必须 Fusion 优先 + 逐字回退。

## 6. 与既有资产 / 在飞资产的重复、冲突与合并建议（重点）

| 维度 | 本分支（fonts-ui） | `i6-real-assets-a1`（`9061d24`，已审 Conditional Pass） | `i6-real-assets-a1-extra`（WIP，未提交） | 冲突/重复结论 |
|---|---|---|---|---|
| 32×32 图标 | 39 个 `ui_icon_*`（32×32/28×28 内容/2px 留白/1px P02/≤16 色），16 个带 `spec_alias` | 45 个 16×16 `icon_<cat>_<id>`（legacy） | **135 个 canonical 32×32 `icon_<cat>_<id>`**（同规格 12×12→13×13→26×26→描边 28×28 内容）；旧 16×16 改名 `icon16_*` | **16/16 ui alias 在 extra 32×32 目录中同名命中**（a1 16×16 命中 13/16，缺 `icon_power_cancel_hazard`/`icon_tool_pin`/`icon_power_undo`）；若两分支都合入，将出现 16 组同 ID 两套 32×32 图（视觉必然不同）+ 概念重叠（`ui_icon_minimap` ↔ `icon_nav_fullmap`）。**必须单一真源** |
| ASCII 位图字体 | `bitmap8.png` 133 字形、advance **8**、7×8 字形体（对齐 `wb_render::ui::ASCII_GLYPH=[8,8]`） | `atlas/font.png` 94 帧 `ui_font_ascii_*`、advance **6**、5×8 字形体 | 未改 `font.mjs`（仍 advance 6） | **双源冲突**：同仓两套 ASCII 位图字体且步进不同；报告未提及。建议以 bitmap8 为唯一真源（133 字形、advance 8 与引擎占位度量一致），删除/弃用 art `font.png` 94 帧或将其重生成自 bitmap8 |
| 色板 | `palette_ui.json` 镜像 64 色 + 9 令牌 + 5 玻璃色 | `palette.{json,gpl,png,ron}` 64 色 | 同 a1 | 数值 **64/64 一致**（本次实测）；仅重复维护。合并后保留 `assets/art/palette.ron` 为 world 单源、`palette_ui.json` 继续镜像 `palette.rs`，并在 art `palette.ron` 补 ui/fx 段 |
| 命名空间 | `ui_icon_*`、`ui_*` 控件、`atlas_ui.*` | `icon_*`(16×16)、`ui_font_ascii_*`、`tile_*` 等；帧名交集 **0** | `icon_*`(32×32)、`icon16_*` | 文件/帧名当前无碰撞；`ui_icon_*` 与 extra 的 `icon_*` 语义重复。**建议合并规则**：① canonical `icon_<cat>_<id>`（extra 32×32）为全部规范图标唯一真源；② 16 个有 alias 的 `ui_icon_*` 在合并图集时删除或以 alias 重定向到 canonical rect（不保留两份）；③ 23 个无 alias 的 ui 图标：`speed_1x/2x/5x/10x` 建议纳入 canonical（`icon_speed_1x…10x`），其余 `save/load/chronicle/encyclopedia/gallery/mod/audio/search/exit/continue/back/minimap/language/redo/delete/close/check/warn/info` 由主进程裁决 canonical 名并补入 extra 目录或明确标为 ui-only；④ `minimap` 可映射 `icon_nav_fullmap`；⑤ 合并后 `icons.json` 只保留一份注册表 + `ui_slices.json` 切边 |
| 分工 | UI 图标/九宫格/字体/光标/令牌/主题 | 世界/生物/装饰/特效/16×16 legacy 图标 | person/86 物种/135 canonical 图标 | 明确分工：**extra 管 canonical 32×32 图标 + 物种/人形；fonts-ui 管 UI 控件/字体/光标/令牌/主题 + 纯 UI 专属图标（速度数字档等）**；双方共享 `palette.rs` 与同一图标门禁口径 |

## 7. 校验脚本有效性

**28 项检查（实跑）**：`palette.rs`、`palette_ui.sync`、`font.fusion`、`font.fusion.corpus`、`font.fusion.license`、4× `license.*`、`font.noto`、`font.bitmap8`、`licenses`、`atlas.png`、`atlas.page`、`atlas.meta`、`atlas.names`、`atlas.pack`、`icons.count`、`icons.policy`、`icons.gates`、`slices`、`ui.colors`、`cursors`、`tokens.theme`、`overlays`、`ron.mirrors`、`regen.gen_bitmap_font.mjs`、`regen.gen_ui_assets.mjs` + 1 INFO（`palette_ui.art`）。

**评价**：核心检查（PNG 回读 CRC/解码、帧边界/间距/杂像素、图标五门、色板闭合、九宫格切边、字体 sfnt/cmap 解析、语料覆盖、许可存在、重生成逐字节）是真实有效的，不是假阳性；`--check` 真重新生成比对。**缺口（P2）**：
1. `icons.policy` 只有 `pass` 分支、无 `else fail`（条件不满足时静默漏报）。
2. 主光比检查 `if (ratio > 0)` 在 `litN`/`shN` 为 0 时静默跳过（当前 39 图标均无此情况，属潜在假阴性）。
3. 图标透明像素未查 RGB=0（本次独立验证 27,062 px 全 0）；`ui.colors` 只查非图标帧。
4. `ron.mirrors` 仅子串检查（`name:`/`id:`），不校验 rect/border/hash；本次独立解析验证全部数值一致，建议升级为字段级对账。
5. 字体检查未核对文件 sha256 与 `CREDITS/SOURCES` 记录、未检查 TTF/OTF 内部 name 表 OFL/版权字段（本次独立验证一致）。
6. 无 9-slice 中心/边条可拉伸性门（因此漏掉 `ui_slider_thumb`）。
7. 禁用帧 α 阈值 `a > 118`（0.463）比声明的 0.45 宽 3/255（实际最大 115=0.451）。
8. 无 24px 类别可分/色盲模拟门（报告 open #7 已承认）；无 `ui_text_corpus` 与真实 `lang/*.ron` 的同步门。

## 8. 生成可复现与测试

- 生成器零 npm 依赖（Node 内置 `zlib` 自写 PNG 编解码，CRC/5 种 filter 正确）；无 `Math.random`/`Date`/墙钟；两次运行逐字节一致（已在仓库外副本实跑）。
- `subset_fonts.py` 参数固定 `desubroutinize/drop DSIG/recalc_timestamp=False`，实测逐字节复现；仅 `--download` 在 sha256 不符时只告警继续（建议改为非零退出）。
- 分支无 Rust 改动、无新增 Rust 测试；workspace 基线 `cargo test --workspace --locked` 50 组全绿（本次复用缓存复跑）。

## 9. 报告一致性

| 报告声明 | 核对 |
|---|---|
| Fusion 7,316,996 B、OFL-1.1、CJK 19,546/20,992、语料 411/411、sha `7e93fedd…` | ✅ 全部一致；来源 zip 独立下载核对 |
| Noto 子集 175,884 B、-97.9%、685 码位/1,027 字形、411/411、sha `1a38c8a0…` | ✅ 一致且可复现 |
| Noto 语料外 2 符号（如 ⏸）由 Fusion/bitmap8 兜底 | ⚠️ 部分：Noto 缺 `✗ ⏸`（2）；但 Fusion 也缺 `✓ ✗ ⚠ ‹ › ≤ ≥ ≠`（8），实际依赖 Fusion→Noto→bitmap8 三级回退 |
| bitmap8 133 字形、132 唯一、128×72、advance 8 | ✅ 一致 |
| 图集 1024×128、102 帧构成、10.4 KB、利用率 49.35%、gutter 2/border 2 | ✅ 一致 |
| 图标 39 个、5–16 色、P02 描边 100%、连通域 ≤2、rim 1.45–2.61、三哈希唯一 | ✅ 一致 |
| 32 个九宫格「中心切片平坦可拉伸」 | ⚠️ 31/32；`ui_slider_thumb` 中心 4 px 非平面（2×2 玉色握点） |
| 28 PASS / 0 WARN / 0 FAIL / 1 INFO | ✅ 一致 |
| 总大小 7,916,641 B（ui 378,932 + fonts 7,537,709） | ⚠️ 不含 `assets/fonts/LICENSES/*`（18,437 B）与 `assets/ui/reports/*`（9,987 B）；全文件 7,945,065 B（7.58 MiB） |
| 校验器 28 项内容 | ✅ 基本准确（缺口见 §7） |
| cargo test 50 组全绿 | ✅ 复跑一致 |
| 未改 Rust、未触碰 assets/art、tools/art | ✅ 一致 |
| cubic-11 为「OFL 原文」 | ❌ 实为 Cubic 11 自由软件许可 + M+/JF Dot OFL 文本（文件已随包） |

## 10. 问题清单

### P0（阻断）
无。

### P1（合并/接入前须裁决或落实）
- **P1-1 跨包重复与单一真源未裁决**：`i6-real-assets-a1-extra` 正生成 135 个 canonical 32×32 `icon_<cat>_<id>`，与本包 39 个 `ui_icon_*` 的 16 个 alias 同名且概念重叠；同时存在 `assets/art/atlas/font.png`（94 字形、advance 6）与 `bitmap8`（133 字形、advance 8）两套 ASCII 位图字体。**建议**：合并前由主进程按 §6 表裁决——canonical `icon_*`（extra）为唯一 32×32 图标源，ui 专属图标补 canonical 名后并入；`bitmap8` 为唯一 ASCII 位图字体（对齐 `ASCII_GLYPH=[8,8]`），art `font.png` 弃用/重生成；`assets/ui/**` 与 `assets/art/**` 目录保持隔离、仅共享 palette.rs 口径。
- **P1-2 字体回退链为运行时硬依赖，须写入 V0-11/12 验收**：Fusion 缺 8 个符号、Noto 子集仅覆盖 411 语料字（实测语料外中文 tofu）、Bevy 默认不跨 `Font` 句柄逐字回退。**建议**：V0-11/12 明确「中文与符号主用 Fusion Pixel 12/24；Noto 子集仅用于已覆盖语料的长文本 13/16；缺字走 Fusion→Noto→bitmap8 逐字回退（或系统字体告警）；任何 UI 文案新增必须重跑 `subset_fonts.py` 并让 `check_ui_assets.mjs` 的 `font.noto`/`font.fusion.corpus` 门禁阻断」；同时更正报告 §2.2 的符号口径。

### P2（可随后修）
- **P2-1** `CREDITS.md`/报告把 `LICENSES/cubic-11/OFL.txt` 称「OFL 原文」→ 更正为「Cubic 11 自由软件许可 + M+/JF Dot OFL 文本」；CREDITS 补 Noto `© 2014-2021 Adobe` 署名行；合并时统一 `SOURCES.csv` schema 并补仓级 `THIRD_PARTY_NOTICES.txt`/Credits 屏文案（ART-20）。
- **P2-2** `ui_slider_thumb`（12×16，切边 4,4,4,4）中心含 2×2 `#6fc7aa` 握点，9-slice 拉伸会拉长握点；建议标为固定尺寸（不拉伸）或把握点移出中心切片/改 1px 线；校验器加中心/边条平面门。
- **P2-3** 校验器缺口（§7 1–8）：补 `icons.policy` fail 分支、`litN/shN==0` 失败、图标透明 RGB=0、RON 字段级对账、字体 sha256/name 表校验、禁用 α≤115、9-slice 平面门。
- **P2-4** 总大小口径：补算 `LICENSES/` 与 `reports/`（全文件 7,945,065 B / 27 文件）；报告/README 的「8 文件 / 13 文件」注明为顶层或非 reports 口径。
- **P2-5** `ui_text_corpus.txt` 为手工 411 字，未从真实 `lang/*.ron` 派生；实测缺 `采集/浆果/饥饿/东南/月/全屏/分辨率` 等常见 UI 词。建议 `lang/zh_cn.ron` 落地后由脚本自动生成 corpus 并加 CI 比对门（防语料与文案漂移）。
- **P2-6** `subset_fonts.py --download` 在源 sha256 不符时仅告警继续，建议非零退出；可加 `--check` 只读模式校验入仓子集是否与源+语料一致。
- **P2-7** `theme.ron` `fallback_chain` 未列 ART-30 的 Ark Pixel 步（Fusion 已融合 Ark Pixel，可接受，建议注释说明）；明确 bitmap8 为纹理兜底不计入 `MAX_FONT_HANDLES=2`。
- **P2-8** 23/39 图标无 `spec_alias`/canonical 名；建议按 §6 补 `icon_speed_1x/2x/5x/10x` 等映射，便于与 extra 合并。
- **P2-9** 报告措辞：「28×28 内容」应为「28×28 内容框内（实测 bbox 18×16…28×28）」；「24px 可辨」当前仅门禁「非空 + 轮廓唯一」，未做类别可分/CVD（open #7 已列，建议门禁名与描述对齐）。

## 11. 评分与合并建议

| 维度 | 分 | 说明 |
|---|---:|---|
| 规范符合（字体/图标/九宫格/令牌/色板） | 9.0 | 各项量化门全部达标；仅 slider_thumb 中心平面与符号回退口径小瑕 |
| 实际视觉质量 | 8.5 | 图标风格统一、24px 可辨、HUD 样张观感好、bitmap8 清晰；非最终精修 |
| 校验与测试 | 8.5 | 28 项真实有效 + 逐字节复现 + 50 组测试；存在可补的校验器缺口 |
| 可复现/工程/许可 | 9.5 | 上游 zip/源/许可/子集全部独立哈希核对与逐字节复现；仅台账/措辞小瑕 |
| 报告一致性 | 8.5 | 绝大多数数字精确；cubic-11 措辞、总大小口径、符号兜底、slider_thumb 平面性需修正 |
| 跨包协调/可合并性 | 7.5 | 与 main 零冲突；但与 extra 的 32×32 图标与 art 位图字体重复需主进程裁决 |
| **综合** | **8.5/10** | **有条件通过（Conditional Pass）** |

**是否可合并**：**可合并（有条件）**。本分支纯新增（assets/fonts、assets/ui、tools/ui_assets、docs 报告），对 main `b0eeaf6` 无冲突、无 Rust 改动、门禁与测试全绿。合并前/合并同时建议：① 主进程就 P1-1 作出单一真源裁决并写入合并说明（避免与 `i6-real-assets-a1-extra` 重复落两套 32×32 图标与两套位图字体）；② 把 P1-2 回退链与语料重跑写入 V0-11/12 任务书与 CI；③ 顺手修 P2-1/P2-2/P2-4 文档与 `ui_slider_thumb` 标注。若主进程采用「先合资产、后统一收口」，本分支可立即合并，P1-1/P1-2 作为后续 UI 编码与 extra 合并的硬门槛。

## 12. 证据与清理

- 详版：本文件；摘要：`synthesis/qa/impl-review-i6-fonts-ui-assets-SUMMARY.md`。
- 审校快照：`git archive b484d9e` → `E:/新worldbox项目调查/tmp/review-fonts/repo`（只读运行，未写 game 仓/worktree）。
- 上游核对：`E:/新worldbox项目调查/tmp/review-fonts/dl/{fusion.zip, NotoSansSC-Regular.otf, noto_Sans_LICENSE}`；`noto-subset-test.otf`；fontTools 临时安装于 `.../tmp/review-fonts/ft`（不入仓）。
- 复跑日志：`E:/新worldbox项目调查/tmp/review-fonts/cargo_test.log`（50 ok / 0 failed）；`bitmap8_ascii.txt`、`atlas_x4.png`、`bitmap8_dark_x6.png`、`pil_render.png`（视觉核对）。
- 未创建 worktree；未改 game 仓任何文件、未合并、未改分支、未做 git 写；临时目录在审校结束后清理。
