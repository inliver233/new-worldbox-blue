# 实现审校：真实像素美术资产扩展（`i6-real-assets-a1-extra` @ `2168c9c`）

> 审校类型：独立只读审校（不合并、不改分支源码、不碰分支 git 写）｜审校日期：2026-12-18
> 对象：`E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1-extra`（分支 `feat/i6-real-assets-a1-extra` @ `2168c9c`；父 `01f73cb` = `9061d24` feat/i6-real-assets-a1 + merge main；未合）
> 审校时基线：`E:/新worldbox项目调查/game` main `5d1bc45` → 审校期间推进至 `a074593`（合入 `feat/i5-first-screen`）；对照 `feat/v0-10b-assets-bind` @ `e1da828`、`feat/i6-fonts-ui-assets` @ `b484d9e`（D46 单一真源）
> 对照文档：`GAME_DEV_REQUIREMENTS.md` §3 ART-01…40 / ART-19 / ART-09 / ART-05 / ART-34 / ART-38、`V0_PLAYABLE_SLICE.md` V0-13、D46 裁决（`directives.csv`）、`docs/I6_REAL_ASSETS_A1_EXTRA_REPORT.md`、`assets/art/README.md`、前轮 `impl-review-i6-real-assets-a1.md`、`artqa-real-assets-r1.md`、`impl-review-i6-fonts-ui-assets.md`
> **结论：有条件通过（Conditional Pass）— 8.5/10 — P0×0 / P1×2 / P2×8 — 可合并（不阻塞本次合并；P1 为接入/适配项，须在 v0-10b / `wb_app` 接线任务落实）**

---

## 0. 一句话结论

前轮 P1×4 **全部真闭合**：content 101/101 + legacy 45/45 = 131 物种 / 1,983 帧（新增 86 + 8 新原型，逐项核对 atlas 帧名与内容 ron 一致）；`person`+4 部落人形 base 16×24 / 69 帧/物种（idle4/walk6/work4/fight4/hurt2/dead3 × e/n/s，hit/impact 事件帧，脚点 [8,22]、脚线漂移 0）；图标 135×32×32（内容 bbox ≤28、四边 ≥2px 透明、1px P02 描边 100%、≤8 色、轮廓两两不同）+ 45×16×16 LOD，`IconSources::placeholder(0)` 130/130 零缺失 + 5 登记扩展，`art_icon_brush_size` 到位、旧 `icon_spawn_brush_size` 已删；D46 全部改入 `art_icon_*`/`art_icon16_*`，与 `assets/ui` 102 帧**零同名**、16/16 `spec_alias` 对齐、字体标 deprecated；`atlas.json` 顶层 `gutter:0` + 页级 gutter，main 真解析器 `AtlasMeta::validate()` **通过**、`to_json` 往返相等、`atlas.ron` 与 `to_ron()` 字节一致。我另写**独立 PNG 解码/度量脚本**（不复用仓库校验器）复核 **0 FAIL / 0 WARN**，`gen_assets.mjs` 重生成 **26/26 生成文件逐字节一致**（0 DIFF），`real_assets.rs` **5/5**，`fmt`/`clippy -D warnings` 通过；与最新 main 试合零冲突、全量 `cargo test --workspace --locked` 全绿。视觉上图标 kit 统一可辨、水色五类可分、角块接缝消失、尸体不再缩成小点、scene mock 有双网格过渡，整体明显优于 A1（前轮 8.0 → 8.5）；但离“一流像素游戏观感”仍有差距：新 86 物种/四足仍以共享骨架+配色变体为主（131 物种仅 106 个唯一 idle 剪影、18 组重复），尸体是垂直压扁而非倒地遗骸，人形动作幅度偏小，瓦片周期斑纹仍在，少数图标语义抽象。两处 P1 均为**接入/适配**（非资产本体缺陷）：`IconRegistry` 以 `icon_*` 匹配而 D46 改名 `art_icon_*`（测试靠克隆改名绕过）；`v0-10b-assets-bind` 绑定的是旧 6 页 1,290 帧图集（页面/帧数/图标前缀/方向/45→131/精灵回退均需适配，否则 UI 图标缺失、实体回退到 `deep_sea` 瓦片）。

---

## 1. 审校范围与方法（全部实测）

分支改动：`2168c9c` 33 文件（`assets/art/**` 生成物 + `tools/art/**` 生成器/校验器 + `crates/wb_render/tests/real_assets.rs` + `docs/I6_REAL_ASSETS_A1_EXTRA_REPORT.md` + `assets/art/README.md`）；**不改任何 crate 源码、`Cargo.lock`/`Cargo.toml` 相对 main 无改动**；`i6-real-assets-a1-extra` worktree 审校前后 `git status --short` 为空。

| 项 | 实测命令/方式 | 结果 |
|---|---|---|
| 校验器 | `node tools/art/validate_assets.mjs` | **PASS — errors=0 warnings=0**，exit 0（12 组检查） |
| 独立复核（自写脚本，独立 PNG 解码） | `node verify.mjs <worktree>`（在仓库外临时目录） | **0 FAIL / 0 WARN**（见 §3–§7 各项数据） |
| 可复现性 | `node tools/art/gen_assets.mjs --out E:/rust/review-assetsx-gen` 后逐文件 cmp `assets/art/**` | **26/26 生成文件逐字节一致**；仅 `README.md` 与 `reports/validation_report.{json,md}` 非生成物（重跑校验器后 `git status` 仍干净） |
| 集成测试 | `cargo test -p wb_render --test real_assets --locked`（`CARGO_TARGET_DIR=E:\rust\target-review-assetsx`） | **5 passed / 0 failed** |
| 格式/lint | `cargo fmt --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings` | fmt OK；clippy exit 0 |
| 与 main 试合 | 临时 detached worktree `2168c9c` + `git merge --no-commit main`（`5d1bc45`）；再对最新 main `a074593` 重跑 `merge-tree` 与试合 | **自动合并零冲突**；全量 `cargo test --workspace --locked`：`5d1bc45` 37 个测试二进制全 ok、`a074593` **42 个测试二进制全 ok / 0 failed**（见 §8.1/§12） |
| 真解析器 | `real_assets.rs` 调 main `wb_render::atlas::{AtlasMeta, SpriteRegistry, IconRegistry, IconSources}` | 解析 7 页/2,907 帧、`gutter=0`；`validate().is_ok()`；`to_json()` 往返相等；`atlas.ron == to_ron()`；`SpriteRegistry` 131 物种组；`IconSources::placeholder(0)` 130/130 0 缺失、orphans=5 扩展 |
| 物种映射 | 自写脚本扫 `content/creatures/batch1|2`(101) + `crates/wb_data/data/creatures`(45)，逐 id 核对 atlas 帧名 | 101/101、45/45、并集 131、交集 15；`content` 101 个 `sprite` 字段全部 == id；legacy 仅 `wolf_grey` 写 `sprite:"wolf"`（`wolf`/`wolf_grey` 帧均在） |
| 人形/动画 | 自写脚本逐帧核对帧数/方向/事件/时长/锚点/脚线；另 8× 放大条带目检 | 5 base × 69 帧；其余 126 × 13 帧；总计 1,983；锚点/脚线/事件 0 违规 |
| 图标 | 独立逐像素：bbox/透明边/描边率/色数/轮廓/哈希/透明 RGB；对照 `feat/i6-fonts-ui-assets:assets/ui/atlas_ui.json` 102 帧 | 135×32² + 45×16²；bbox max 20–28、四边 ≥2、描边 100% P02、≤8 色、135/135 轮廓唯一；与 assets/ui **0 同名**、16/16 alias 命中 |
| 特效 | 自写脚本分组/帧数/尺寸/唯一性/锚点 | 29 组 130 帧（13 `wx_*` + 7 overlay + 9 核心）；16/32 方帧；0 重复帧 |
| 地形 | 自写脚本 390 角块象限 + 6 水色均值/主色；4×/6× 放大目检 + 角块叠加拼图 | 390/390 象限正确；水色 5 类可辨；同生境角块叠加无亮/暗细线 |
| 全局像素 | 自写脚本遍历 2,907 帧 | 盘外色 0、非二值 alpha 0、透明 RGB≠0 0、超色数 0、空帧 0；帧 hash 2,907/2,907 唯一；各页最大色数 tile 8 / decor 10 / creature 16 / icon32 8 / icon16 8 / fx 7 / font 1 |
| 视觉审看 | Read 实际查看 `preview_sheet.png`、`preview/creatures_contact.png`（101 全览）、`icons_contact.png`、`fx_contact.png`、`tiles_contact.png`、`scene_mock_640x360.png`；自拼 4×–8× 放大：人形 5×3 向×13 帧、person e 全 23 帧、24 个新物种 13 帧、20 物种 idle/dead、30 图标、水色 6 行、角块叠加、scene 2× 裁切 | 见 §4 |
| 体积/预算 | 统计 7 页 PNG/字节/RGBA8 与 `assets/art/**` 全量 | 7 页 181,694 B；RGBA8 14,417,920 B = **13.75 MiB**（≤16 MiB low）；29 文件 6,360,404 B；16 PNG 691,024 B |
| 许可 | 读 `licenses/SOURCES.csv`/`CREDITS.csv`、`manifest.license`/`ai_assisted`/帧级 `ai_assisted` | 原创程序化、无第三方、`ai_assisted:false`、帧级 AI 标记 0 |
| v0-10b 差异 | 读 `feat/v0-10b-assets-bind:crates/wb_app/src/assets.rs`（1,876 行）及相关测试/调用点；`git merge-tree 2168c9c feat/v0-10b-assets-bind` | 文本合并干净；适配点见 §8.2 |

> 只读说明：审校期间未改分支源码/分支/工作树内容；临时 detached worktree `review-tmp-merge-main`/`review-tmp-merge-main2` 与 `E:/rust/review-assetsx-{tmp,gen}` 已清理；保留编译缓存 `E:\rust\target-review-assetsx`。`validate_assets.mjs` 重跑覆盖写回的 `reports/validation_report.*` 与入库内容一致（`git status` 空）。

---

## 2. 前轮 P1×4 与 artqa Top3 闭合核对

### 2.1 前轮 `impl-review-i6-real-assets-a1` P1×4（逐项实测）

| 前轮 P1 | 要求 | 本轮实测 | 判定 |
|---|---|---|---|
| **P1-1** 物种映射过时（仅旧 45；content 15/101；`person` 缺） | content 101/101 映射 + 86 补齐 + `person` + 校验器/测试/manifest 同步 + 报告口径 | `content_species_map` 101/101、`content_species_pending: []`；`species_map` 45/45；并集 131 物种 / 1,983 帧（5×69 + 126×13）；逐 id 核对 101+45 全部有帧；`person` 69 帧；validator 扫 content+legacy 且 `MAP-PENDING/MAP-EXTRA/MAP-MANIFEST` 0；`real_assets.rs::every_content_and_legacy_species_has_sprite_frames` 扫两目录；报告 §2/§7.2 已更正 | **闭合** |
| **P1-2** main 默认 `AtlasMeta::validate()` 报 1,763 `GutterTooSmall` | 顶层 `gutter:0` + 页级 gutter（terrain 0、packed 2）；validate 通过 | `atlas.json` 顶层 `gutter:0`；页级 terrain 0 / 其余 2；`real_assets.rs` 断言 `meta.validate().is_ok()` 通过；JS 校验器 0 err；`atlas.ron == to_ron()`；我独立复算 packed 页最小间距 2、grid 16px 对齐 0 重叠 | **闭合** |
| **P1-3** 图标 16×16 未达 V0-13/ART-19；`icon_spawn_brush_size` 错名；缺 88 占位 | 32×32（28×28 内容 + ≥2px 留白 + 1px P02 描边 + ≤16 色）；改名 `brush_size`；placeholder 130/130；D46 `art_` 前缀 | 135×32²：bbox max 20–28（≤28）、四边 ≥2px、描边率 1.000（100% P02）、≤8 色、bbox 面积 ≥308、轮廓唯一；`art_icon_brush_size` 存在、`art_icon_spawn_brush_size` 不存在；placeholder 130/130、5 扩展；45×16² LOD（14×14+1px 描边+1px 透明）；Rust 测试派生 `IconSources::placeholder(0)` 验证 0 缺失；D46 零同名 | **闭合**（ART-19 16px 类别可分/色盲/对比度按报告 open 保留） |
| **P1-4** V0-13 人形 base/T0 动画缺失（`person`、walk6/work、三向、fight/hit） | `person` 16×24 idle4/walk6/work4 e/n/s + w 翻转 + 10fps + 脚点；事件帧 | `person`+`goblin`/`orc`/`dwarf`/`elf`：16×24、[8,22] 锚点、e/n/s 三向、69 帧（idle4×250ms、walk6×100ms、work4[140,120,140,140]ms、fight4[80,70,100,100]ms、hurt2×50ms、dead3[80,100,120]ms）；事件 walk footstep@0,3、work impact@1、fight hit@1、hurt hurt@0、dead death@0+corpse@2；无 `w` 帧；脚线漂移 0；`real_assets.rs` 断言 walk 6×3 向 + hit/impact | **闭合**（其余 126 物种 e 向 & eat/rest 等按 open 保留） |

### 2.2 artqa Top3 建议

| artqa Top3 | 本轮处理 | 判定 |
|---|---|---|
| ① 合并前 S：P1-2 gutter 修复 + `icon_brush_size` 改名 + 报告口径更正 | gutter 修复、改名、placeholder 130/130、报告口径基本更正（唯 `base_color` 未落入 README/manifest，见 P2-1） | **达成**（附小瑕） |
| ② M 视觉：尸体倒地遗骸（V-P0-1）、水体区分/去周期斑纹（V-P0-2）、四足/人形剪影差异化（V-P0-3） | V-P0-1：末帧 82%/62% 行高目标压扁、底对齐、宽比中位 1.00（不再 36% 小点）——但仍是**垂直压扁**非倒地姿态；V-P0-2：水色 5 类可辨（deep_sea/ocean/shallow_sea/lake/river 均值互异，湖/河最接近 ΔRGB 17.8），降噪权重 0.60/0.24/0.16，角块 rim 柔化无细缝，scene mock 用双网格；瓦片周期斑纹仍明显；V-P0-3：新增弯角/掌状角、耳簇、胡须、legW、32×24 大画布等——但 131 物种仅 106 唯一 idle 剪影（18 组重复） | **部分达成**（尸体/水色/接缝/双网格达成；剪影分化与瓦片周期仍待续） |
| ③ S–M：`wb_app` 接真实图集 + `person` + 校验器/测试纳入 content 101 | `person` 完成；校验器/测试 content 101 完成；`wb_app` 接线仍不在本分支（main 仍用程序化 `FirstAtlas`；由 `v0-10b-assets-bind` 承担，见 §8.2） | **2/3 达成**（`wb_app` 接线 open） |

---

## 3. 规范符合性（ART / V0-13 / D46）

| 项 | 要求 | 实测 | 判定 |
|---|---|---|---|
| 物种覆盖 | content 101/101（+ legacy 45） | 101/101、45/45、并集 131 物种 / 1,983 帧；`species_pending:[]`、`content_species_pending:[]`、`sprite_ids_without_content:[]` | PASS |
| 类别/原型 | 24 绘制原型（16 沿用 + 8 新：moth/spider/crab/octopus/critter/worm/mimic/eel） | 24 原型（wisp/swim/humanoid/quadruped/bird/bees/dragon/worm/critter/crab/golem/eel/flame/treeman/moth/griffin/kraken/mimic/octopus/spider/wave/slime/snake/cloud）；8 新原型均有物种（glowmoth/locust、spider、crab、octopus、urchin/clam、cave_worm/sandworm、mimic、eel/moray） | PASS |
| 类别计数 | humanoid 23、mythic 34、beast 38、aquatic 22、bird 9、insect 5 | 逐项一致（和 131） | PASS |
| 画布 | ≤64×48；15 种画布 | 实测 15 种与 README 一致；龙族 64×48、鲸 48×24、海怪 48×40、人形 16×24、person 16×24 | PASS |
| V0-13 人形 base | 16×24；idle4/walk6/work4；e/n/s + w 翻转；10fps；脚点锚定 | 5 base：person/goblin/orc/dwarf/elf，69 帧/物种，三向，[8,22]，walk 100ms、footstep@0,3，work/fight/hurt/dead 事件齐；w 不落盘 | PASS |
| 其余物种 | 13 帧（idle4/walk4/hurt2/dead3，e 向） | 126 物种全部 13 帧；方向仅 e；事件/时长/循环 0 违规 | PASS（n/s 与更多动作 open） |
| 事件帧 | footstep/hurt/death/corpse/hit/impact；fight 1×hit@1、work 1×impact@1、dead corpse 末帧、walk 2×footstep（4f@0,2 / 6f@0,3） | 全 131 物种 × 全部 (anim,dir) 0 违规；事件 kind 全部在 `AnimEventKind::from_tag` 白名单 | PASS |
| 锚点/脚线 | anchor ∈ canvas、anchor.y ≥ 内容顶、同 (anim,dir) 恒定、脚线漂移 ≤1px | 0 违规（anchor 恒定、≥top 0、漂移 >1 组 0） | PASS |
| 时长/循环 | 逐帧 40–300ms；idle 250ms、walk 100ms、hurt 50ms、dead 80/100/120ms；loop：idle/walk/work true，fight/hurt/dead false | 0 违规；fight 帧 70ms≈14.3fps 略超 ART-05“12fps 仅可选”（P2-4） | PASS（附注） |
| 图标 32×32 | 28×28 内容、四边 ≥2px 透明、1px `#2a1a12`、≤16 色、24px 可读、轮廓唯一 | 135 个 `art_icon_<cat>_<id>`：bbox max 20–28、四边 ≥2、描边率 100% P02、≤8 色、bbox 面积 ≥308（不透明面积最小 194）、轮廓/RGBA 两两不同、连通域 warn 0 | PASS |
| 图标 ID/覆盖 | `icon_brush_size`（Brush）；`placeholder(0)` 130/130；5 扩展登记 | `art_icon_brush_size` 存在、旧 `art_icon_spawn_brush_size` 不存在；130 唯一 + 5 扩展（`power_smite`/`tool_erase`/`power_doom_start`/`power_pause_step_speed`/`power_cancel_hazard`）；分类 speed4/nav5/panel6/tool6/spawn6/brush1/power50/layer16/resource5/build10/biome26 | PASS |
| 图标 LOD 16 | 16×16（14×14 内容 + 1px 描边 + 1px 透明） | 45 个 `art_icon16_*`，全部 16×16、四边 ≥1px 透明、≤8 色 | PASS |
| 特效 | ≥6 组、4–8 帧、16/32 方帧；13 天气 + 选中环/预览圈/范围圈/4 光标 | 29 组 130 帧：核心 9 组 46 帧 + 13 `wx_*` 52 帧 + overlay 7 组 32 帧（select_ring 8、preview_circle 4、range_circle 4、cursor_×4 各 4）；全部 16/32 方帧、0 重复帧；overlay 锚点 [16,22]/[16,16]/[0,0]/[7,7] 合理 | PASS |
| 地形/双网格 | 26×4 基瓦 + 390 角块（mask 01–15，NW/NE/SE/SW=1/2/4/8） | 104 + 390；390/390 象限正确；grid 16px 对齐、0 重叠；`TerrainArt::default_t0()` 对齐 | PASS（47-blob/水动画 open） |
| 水色/降噪/角块 | 水色区分、降噪、rim 柔化、双网格 mock | 6 水色主色/均值实测互异（见 §4.2）；`pn()` 0.60/0.24/0.16；rim 用 `c[len-2]/c[1]`；scene mock 叠加角块 | PASS |
| 调色板 | 64 色唯一、P60=`#ff3b30`、P02=`#2a1a12`、盘外色 0、单帧色数上限 | 64/64 唯一并与 `PALETTE` 一致；全图集盘外色 0、非二值 α 0、透明 RGB=0、超色数 0；最大色数 tile 8 / decor 10 / creature 16 / icon 8 / fx 7 / font 1 | PASS |
| 页/体积 | 7 页、POT、≤2048、单页 ≤4 MiB、low ≤16 MiB | 7 页（terrain 1024²、decor 128×256、creatures 1024×2048、icons 512²、icons16 128²、fx 256×512、font 128²）；PNG 181,694 B；RGBA8 13.75 MiB | PASS（low 1024² 页维/利用率见 P2-2） |
| 许可/AI | 原创、无第三方、无 AI 像素、CREDITS | 原创程序化声明；`ai_assisted:false`、帧级 0；无外部素材；CREDITS 更新“无第三方” | PASS（SOURCES sha256 口径见 P2-8） |

### 3.1 D46 合规（主进程裁决：单一真源）

| 检查 | 实测 | 判定 |
|---|---|---|
| 与 `assets/ui` 零同名 | 对照 `feat/i6-fonts-ui-assets @ b484d9e` 的 `atlas_ui.json` 102 帧：交集 **0**；art 中无 `icon_*`/`icon16_*`/`ui_icon_*` 帧（validator `ICON-NAMESPACE` + Rust 测试 + 独立脚本三方确认） | PASS |
| 前缀命名 | 135 个全部 `art_icon_<cat>_<id>`，45 个全部 `art_icon16_<cat>_<id>`；类别均 ∈ 允许集 | PASS |
| 16 语义重叠登记 | `ui_icons.json` 16 个 `spec_alias` 全部命中 `art_*`（16/16）；`manifest.icons.ui_overlap_ids` 恰为这 16 个；`atlas_merge_convention` 约定 UI chrome 查 `ui_icon_*`、世界/内容查 `art_icon_*` | PASS（附注见 P2-6） |
| 字体 deprecated | README §目录/§命名/§D46、`manifest.fonts.status`、`fallback_chain`、报告 §12 均标 deprecated，真源 `assets/fonts/`；`font.png` 94 字形保留作回退 | PASS（`font.mjs` 源注释未标，P2-1） |
| `ui_overlap_ids` 外概念重叠 | `ui_icon_minimap` ↔ `art_icon_nav_fullmap` 未列入 overlap；art `fx_cursor_*`（4 世界层光标）与 `fx_select_ring/preview_circle/range_circle` 属世界层覆盖物，与 D46“光标以 assets/ui 为唯一权威”存在口径张力（无同名碰撞） | 附注 P2-6 |

---

## 4. 实际质量（视觉审看记录）

**审看方式**：Read 直接查看 6 张官方预览 PNG；另在仓库外自写脚本合成 4×–8× 放大图（人形 5×3 向×13 帧、person e 23 帧条带、24 新物种×13 帧分 4 块、20 物种 idle/dead×4 列、30 图标、6 水色×4 变体、同生境角块叠加、scene mock 中心 2× 裁切），全部目检；并统计逐帧像素差、idle 剪影哈希、尸体高度/宽度比。

### 4.1 总览（`preview_sheet.png`）
- 排版完整：64 色板、26×4 瓦片+角块样例、21 类装饰、135 图标（32²）+45 LOD、131 物种 idle0、FX 条带（天气/覆盖层/核心）、ASCII 字体样本；头部计数（494/26/131/1983/135+45/130/29/94/64）与 manifest 一致。
- 色板协调：暖土色 + 蓝绿水体 + 红色警示；明度层次合理；描边统一 P02。

### 4.2 地形/水色/角块（`tiles_contact.png` + 放大）
- 水色均值（RGB）与主色：deep_sea (26,72,103) `#163f63` 61%；ocean (36,89,122) `#1b4f6e`44%+`#2a6a8e`29%；shallow_sea (89,161,188) `#8fd2f4`37%+`#318a99`36%；lake (52,127,150) `#318a99`55%；river (51,121,134) `#1b4f6e`43%+`#318a99`32%+`#4fa58b`21%；reef (69,147,149) + 珊瑚点缀。最近均值对：lake~river ΔRGB 17.8、lake~reef 25.7、deep_sea~ocean 27.0。6× 放大下 5 类水可辨（river 明显偏绿、lake 偏蓝、shallow 最亮），较 A1（deep_sea=lake、river=shallow_sea）实打实改善。
- 角块接缝：`tile_meadow_corner_15` 满铺叠加同生境基瓦的 8×6 拼图，4× 下无亮/暗 1px 细线（rim 用次亮/次暗生效）；scene mock 中心裁切可见草地/岩石/沙滩/水面圆角过渡与海岸线，观感自然。
- 仍存弱项：基瓦周期斑纹/重复明显（同 v00 平铺时 L 形高光、草簇、石纹重复；scene mock 的森林/岩石/草地大块仍见棋盘感）；瓦片细节密度偏“花”；无 47-blob/水面动画。

### 4.3 人形 base（8× 条带 + 4× 5×3 向）
- 统一性：5 base 共用 16×24 体态，靠配色/头饰/胡须/獠牙/武器区分（person 蓝衫棕裤、goblin 绿皮棕衣、orc 绿壮+獠牙、dwarf 红棕+胡须、elf 绿衣金发）；e 向有侧脸/武器，s 向正面（双眼/胡须/胸徽/武器），n 向背面（后脑发/兜帽/头盔/无眼），方向可辨。
- 动作：idle 4 帧有呼吸（相邻帧差 84–108 px，中间一对近似平台仅 2 px）；walk 6 帧相邻差 74–100 px（步态存在但 1× 下幅度偏小）；work 4 帧（举→击→收，差 86–169 px）、fight 4 帧（蓄力→前倾 hit→收，差 88–197 px）pose 有区分；hurt 后仰闭眼；dead 0 踉跄、1/2 底对齐压扁至 82%/62% 行高（person 由 24px 可见高压到约 15px，仍保留蓝衫棕裤轮廓）。
- 弱项：1× 游戏尺度（16×24）下 walk/work/fight 的肢体位移 1–2 px，动作读感偏弱；人形与四足一样仍是“站姿压扁”死亡而非倒地姿态；仅 5/131 物种有 n/s 与 work/fight。

### 4.4 新增 86 物种（24 物种×13 帧放大 + 101 全览）
- 可辨/亮点：hydra（多头颅+翼）、jiao（无翼有角绿龙）、wyvern（红翼双足）、phoenix（红金鸟）、octopus（红白触手）、crab（橙蟹）、sandworm/cave_worm（环口分节虫）、mimic（宝箱怪）、heron（长腿涉禽）、turtle（绿壳）、glowmoth（浅蓝蛾）、spider、tiger（条纹）、moose（掌状角）、panda（黑白）、kitsune（金白狐+红纹）、hellhound（暗红犬）、basilisk（绿蜥+黄冠）——轮廓/配色可识别，walk 有腿部交替、hurt 后仰、dead 压扁。
- 弱项（P2-3）：① 原型共享明显——131 物种仅 **106 个唯一 idle 剪影**，18 组重复：龙族 6（dragon/blue/ice/black/bone/red）、魔像 3、海怪 3、树人 3、凤凰/大鹏、person/zombie_walker、以及 content↔legacy 对应体（bear/bear_brown、boar/wild_boar、croc/crocodile、wolf/wolf_grey、shark/shark_great、whale/giant_whale、goblin/goblin_scout 等 11 组）；② 近亲近似：cave_worm/sandworm 仅口部配色差、eel/moray 同形换色、kitsune 与 fox 体型接近；③ 小体型物种（16×12/16×16，如 bat/kitsune/hellhound/basilisk/glowmoth/spider）在 1× 下为 1–2 色块+描边，细节有限；④ 86 新物种多为 T1/T2 共享原型变体，报告已如实列为 open。

### 4.5 死亡帧（20 物种 idle+dead×5×）
- 改进达成：全部 131 物种 dead2/idle 可见高度比 **0.57–0.75（中位 0.65）**、宽度比 0.79–1.08（中位 1.00）、底对齐 131/131、脚线漂移 0；不再出现 A1 的 36% 小点（artqa 中位 0.43、最小 0.33）。
- 局限：仍是**同一站姿/姿态的垂直压扁**（`squashRows`），非专用倒地遗骸（四足压扁尚可读作倒伏，人形/大型龙/魔像读作“压扁站立”）；dead0 也基本是原姿态（闭眼）。

### 4.6 图标（`icons_contact.png` 2× + 30 个 4×）
- 统一性：32×32、1px P02 描边、左上暖主光、8 色以内、圆润 26×26 体；135 个风格一致，24px 可辨；分类语法可见（速度=三角/竖条、工具=器物、神力=元素/符号、生境=剖面方块、建筑=屋形、资源=物品）。
- 可读性：火/雨/雷/雪/震/陨/火山/海啸/龙卷/治疗/惩击/诅咒/森林/undo/redo/play/pause/step/ff/放大镜/脚印/图层/温度计/水滴/警示三角/鱼/木/矿/房屋/农田/面包/城堡/工具等语义明确。
- 弱项：少数抽象——`art_icon_brush_size`（红棕圆环，缺“笔刷/尺寸”双线索）、`power_inspire`（黄环+底座，像奖杯/灯泡难定）、`layer_realm_unowned`（棕旗，与 realm 系其他旗/冠难分）、`layer_famine`（麦穗但偏小）、`power_tornado_swarm`（双灰漏斗）、`power_smite`（黄折线）需 tooltip 辅助；未做 ART-19 的 16px 类别可分/色盲/对比度/明度级数门。

### 4.7 特效（`fx_contact.png`）
- 29 组排布清晰：13 天气（clear 太阳脉冲、cloudy/overcast 云、fog 雾带、rain/snow/blizzard、thunderstorm 云+闪电、gale 风线+叶、drought 裂土+热尘、coldwave 霜晶、heatwave 热浪、sandstorm 沙尘）；overlay（select_ring 8 帧金环、preview_circle 虚线圆、range_circle 双环+菱形、cursor_move/attack/build/pick 4×4 帧）；核心 9 组保持 A1 质量（explosion/shockwave/lightning 观感好）。整体可读、循环/一次性语义清楚；drought/heatwave 元素较小但可辨。

### 4.8 场景 mock（`scene_mock_640x360.png` + 2× 裁切）
- 有海岸圆角过渡、沙滩/草地/森林/岩石/雪地/水域层次，布置 content 物种（person s/e、goblin/orc/dwarf/elf、deer/boar/wolf/fennec/tiger/moose/kitsune、dragon/blue_dragon/sea_serpent、whale/kraken/octopus/crab/turtle、phoenix/roc/griffin、treant/earth_elemental 等）与 32px 图标风格统一；读起来像 WorldBox 类游戏画面。
- 弱项：瓦片重复（同种基瓦周期）、装饰树密度高略遮地物、生物 1× 很小（符合 16px/格规格）。

### 4.9 美术质量一句话与 Top 改进

**一句话**：图标 kit 统一可辨、水色/接缝/尸体/双网格实打实改进，整体“像一款有质感的像素游戏”；但四足/龙族/新物种剪影同质、尸体仍垂直压扁、人形动作幅度小、瓦片周期斑纹与少数图标语义弱，距“一流像素游戏观感（星之海/WorldBox ProMax 级）”仍差一轮人工精修。

**Top 改进（P1/P2 视觉）**：
1. **P2** 尸体专用倒地姿态：人形/大型生物改为横卧/侧倒/翼收拢的独立 corpse 帧（保留当前不缩点+脚线稳定成果）。
2. **P2** 剪影差异化：龙族按角/翼/头数/体型区分（当前 6 龙同剪影）、魔像/海怪/树人分体型；cave_worm vs sandworm、kitsune vs fox、moth 类强化关键特征。
3. **P2** 人形动作幅度：walk 步幅/摆臂、work 挥击弧、fight 前倾/收招加大到 2–4 px 可见；把 n/s 三向铺到更多高频物种。
4. **P2** 瓦片去周期斑纹/降噪 + 47-blob 水岸/崖壁 + 水面/熔岩动画帧；scene mock 减少同变体重复。
5. **P2** 弱语义图标重绘（brush_size 加笔刷、inspire、famine、layer_realm_unowned、tornado_swarm）+ 补 ART-19 16px 可分/色盲/对比度门。
6. **P2** 预算收口：low 档 1024² LOD/合并页、提升利用率；13.75 MiB 已占 low 16 MiB 的 86%。

---

## 5. 校验与测试有效性

### 5.1 `tools/art/validate_assets.mjs`（843 行，12 组）
- 覆盖真实有效：调色板 64 色/P60/P02/与 `wb_render::palette::PALETTE` 一致/gpl/png 逐格/ron 64 hex 顺序；7 页 PNG 解码/尺寸/POT/≤4MiB/页级 gutter 规则；帧名唯一/越界/重叠/packed 最小间距 2/grid 16px 对齐/rotated/trimmed/dir≠w；逐像素 alpha 二值/透明 RGB=0/盘外色/分类型色数/非空；全图集帧 hash 唯一 + 图标轮廓唯一；命名正则（含 `art_icon_*`/`art_icon16_*`）；地形 26×4 + 390 角块；生物 6 种 anim × e/n/s 帧数（walk 4|6）/index 连续/时长区间/loop/事件白名单与规格/anchor 恒定且 ≥内容顶/脚线 ≤1/调色板漂移/循环 pop(warn)；物种映射 content 101 + legacy 45 + manifest 对账 + person 关键帧；图标 32×32（边框 ≥2、bbox ≤28、max≥20、bbox 面积 ≥280、描边 warn、连通域 warn、轮廓唯一）+ 16×16 LOD + D46 命名隔离 + placeholder/extras + `brush_size`；fx 29 组/4–8 帧/16·32/13 天气/7 overlay；字体 94 码位；manifest 计数/sha256/bytes/source_hash/lock frame_hash/ai_assisted。
- 缺口/口径（P2-5）：
  1. JS 校验器**不在 cargo/CI 门禁内**（`real_assets.rs` 不解码像素），若 CI 只跑 cargo 会漏掉像素级退化；
  2. `ICON-PLACEHOLDER` 读 `manifest.icons.placeholder_total/missing` 自报值，不独立重算（靠 Rust 测试喂 `IconSources::placeholder(0)` 补位）；JS `PLACEHOLDER_ICONS` 130 为硬编码清单，Rust 侧清单若变更只能靠 Rust 测试发现；
  3. 图标“面积 ≥280”为 **bbox 面积**（实测不透明像素最小 194，`tool_follow` 16×20=320），报告/README 写成“面积”易被读成不透明面积；24px 可辨仅 bbox+连通域 warn，无 16px 类别可分/色盲/对比度/明度级数/主光比门；
  4. `art.lock.json` 只对账 `frame_hash`（未对 silhouette_hash/palette_hash/rect/page；我独立核对 2,907 帧全字段 0 失配）；
  5. 描边率仍为 warn（当前 0 warn）；`CRE-LOOPSEAM` 仍 warn；文件头注释仍写 A1 旧任务/旧目录。

### 5.2 `crates/wb_render/tests/real_assets.rs`（5 测试）
- 真实有效、无假阳性：`palette_json_matches_wb_render_palette`（64 色逐项 == `PALETTE`、P60/P02、唯一）；`atlas_json_parses_with_wb_render_and_validates`（真解析 7 页/2,907 帧/gutter=0/`validate().is_ok()`/`to_json` 往返相等/`atlas.ron == to_ron()`/7 页 PNG IHDR/POT/≤2048/≤4MiB/terrain 494/无 w 方向）；`registries_cover_species_and_placeholder_icons`（`SpriteRegistry` 2,907 帧、131 物种、18 个样本帧、D46 前缀断言、去 `art_` 视图喂 `IconRegistry::derive_from_sources(&IconSources::placeholder(0))` → missing 空/coverage.missing 空/130/孤儿 == 5 扩展、`icon_brush_size`、旧名不存在、135×32²/45×16²、fx 29 组含 13 天气 + 7 overlay）；`every_content_and_legacy_species_has_sprite_frames`（content 101 + legacy ≥45 每 id 6 关键帧且 ≥13 帧；person 三向 walk 6 + idle/work/fight/hurt/dead；fight 1 事件、work 1 事件；manifest 字段子串）；`asset_files_exist_and_are_nonempty`（26 文件非空 + `validation_report.json` `"ok": true`）。
- 缺口（P2-5）：非 person 物种只查 6 关键帧 + `len ≥ 13`（不查精确帧数/方向/事件，依赖 JS 校验器）；legacy 用 `>= 45` 非精确；manifest 断言为子串；`asset_files_exist` 未含 `preview/tiles_contact.png`/`decor_contact.png`；文件头注释仍写 `icon_*`/`icon16_*`；`IconRegistry` 覆盖验证用克隆改名视图（见 P1-1），生产路径对原始 atlas 调用会报 130 缺失。

### 5.3 与 main 真解析交叉验证
- 由 `real_assets.rs` 直接以 main 的 `wb_render::atlas` 完成；我复跑 5/5 通过；`AtlasMeta::validate()` 0 issue；`to_json` 往返相等；`atlas.ron` 与 `to_ron()` 字节一致；全量 `cargo test --workspace --locked` 见 §8。

---

## 6. 生成脚本可复现性

- `gen_assets.mjs`（1,049 行）+ `lib/` 14 文件（creatures 3,421、species_extra 704、icons32_maps 1,294、icons 764、fx 781、tiles 615、scene 218、decor 501、canvas 420、png 160、font 163、palette 98，共 ~11,000 行），零 npm 依赖（`node:zlib`/`node:crypto`/`node:fs`）；grep 无 `Math.random`/`Date.now`/`new Date`/`performance.now`（仅 `seed` 说明字符串）。
- 实测 `--out E:/rust/review-assetsx-gen` 后逐文件 cmp：**26/26 生成文件逐字节一致**（含 7 页 PNG、atlas.json/atlas.ron/art.lock.json、manifest.json、palette 4 文件、7 张 preview、preview_sheet、ascii_preview、licenses 2 文件）；仅 `README.md` 与 `reports/validation_report.{json,md}` 非生成物；重跑 `validate_assets.mjs` 后报告与入库一致（worktree `git status` 干净）。
- `manifest.files` 7 页 sha256/bytes 全对；`art.lock.json` 2,907 帧 frame/silhouette/palette hash + rect + page 全对；`source_hash = sha256:922f58c4…` 在 atlas/manifest/lock 一致。
- 小瑕疵：`SOURCES.csv` 的 `sha256` 列为 `source_hash` 字符串哈希而非资产字节哈希（报告已承认，P2-8）。

---

## 7. 文件体积 / 图集页数 / 纹理预算

| 页 | 文件 | 尺寸 | 帧数 | 利用率 | PNG 字节 | RGBA8 |
|---|---|---|---:|---:|---:|---:|
| 0 | terrain.png | 1024×1024 | 494 | 12.1% | 26,323 | 4.00 MiB |
| 1 | decor.png | 128×256 | 26 | 59.4% | 3,152 | 0.125 MiB |
| 2 | creatures.png | 1024×2048 | 1,983 | 61.4% | 123,843 | 8.00 MiB |
| 3 | icons.png | 512×512 | 135 | 52.7% | 15,055 | 1.00 MiB |
| 4 | icons16.png | 128×128 | 45 | 70.3% | 2,476 | 0.06 MiB |
| 5 | fx.png | 256×512 | 130 | 57.0% | 9,829 | 0.50 MiB |
| 6 | font.png | 128×128 | 94 | 36.7% | 1,016 | 0.06 MiB |
| **合计** | **7 页** | — | **2,907** | — | **181,694 B** | **13.75 MiB** |

- 全部 POT、≤2048、单页 PNG ≤4 MiB ✓；RGBA8 14,417,920 B = 13.75 MiB ≤16 MiB low ✓；`assets/art/**` 29 文件 6,360,404 B（6.07 MiB；atlas.json 3,020,349 B / art.lock 1,539,316 B / atlas.ron 956,863 B）；16 张 PNG 691,024 B。
- 偏差（P2-2）：① 7 张 PNG 页 vs ART-09 `MAX_ATLAS_PAGES=4` 逻辑页；② 利用率 12.1–70.3% 全低于 ART-09 ≥75%；③ creatures 页 1024×2048 超出 ART-09 low 档 1024² 页维口径（若 low 档按单页 ≤1024² 执行需 LOD/切页）；④ low 预算余量薄：13.75 MiB 已占 16 MiB 的 86%，再加 `assets/ui/atlas_ui.png`（1024×128 = 0.5 MiB）与字体纹理/bitmap8 后约 14.3 MiB，余量 <2 MiB。

---

## 8. 合并兼容与 v0-10b 适配

### 8.1 与 main
- `git merge-tree --write-tree 2168c9c main`（`5d1bc45` 与最新 `a074593`）均 exit 0、**零冲突**；分支相对 main 仅新增/修改 `assets/art/**`、`tools/art/**`、`crates/wb_render/tests/real_assets.rs`、`docs/I6_REAL_ASSETS_A1_EXTRA_REPORT.md`、`assets/art/README.md`，不改 crate 源码、`Cargo.lock`/`Cargo.toml` 无差异。
- 临时 detached worktree 试合 main（`5d1bc45`）后 `cargo test --workspace --locked`：**37 个测试二进制全 `test result: ok`，0 failed**（exit 0；含 `wb_render` real_assets 5/5）。
- 最新 main `a074593`（合入 `feat/i5-first-screen`）试合：`git merge --no-commit main` 自动合并成功（零冲突），`cargo test --workspace --locked` **42 个测试二进制全 `test result: ok`，0 failed**（exit 0，含 `wb_render` real_assets 5/5）。
- 注意：main 当前 `wb_app` 仍用程序化 `FirstAtlas`（不消费 `assets/art`），故本分支合入 main 不会触发任何现有代码回归；真实图集接线由 `v0-10b-assets-bind` 承担。

### 8.2 与 `feat/v0-10b-assets-bind` @ `e1da828`（旧 6 页 1,290 帧）的版本差异与适配点

`git merge-tree 2168c9c feat/v0-10b-assets-bind` exit 0（文本合并干净，因 v0-10b 基于 `9061d24` 且未改 `assets/art`/`tools/art`）。但 v0-10b 的 `crates/wb_app/src/assets.rs` 是按 A1 图集写死的，合并后**必须适配**，否则测试失败且运行时图标/实体回退失效：

| # | v0-10b 现状（`crates/wb_app/src/assets.rs` 等） | extra 新图集 | 适配点 |
|---|---|---|---|
| 1 | `ArtBank::load` 遍历 `meta.pages` 动态解码拼接（页面索引自适应，7 页本身 OK）；但测试 `t0_artbank_loads_pages_atlas_and_palette` 断言 `pages.len()==6`、`frames==1290`、6 页 dims 列表、合并高度 `1024+256+1024+128+128+128`、`summary().contains("frames=1290")` | 7 页、2,907 帧、creatures 1024×2048、新增 icons16 页（page 4，fx→5、font→6）、合并高度 4608 | 更新测试断言为 7 页/2,907 帧/新 dims（`(1024,1024),(128,256),(1024,2048),(512,512),(128,128),(256,512),(128,128)`）/高度 4608/`frames=2907`；`ART_VERSION` `art-v0.1.0-a1`→`art-v0.2.0-a1x` |
| 2 | 图标收集 `f.name.strip_prefix("icon_")` → `icons` map；`icon_frame("icon_spawn_person")`、`icon_speed_pause`、`icon_nav_zoom_in/out`、`icon_panel_world/settings` 等被 raster/screens/scene 使用；测试断言 `icon_names().len()>=43` | 无 `icon_*` 帧；135 `art_icon_*`(32²) + 45 `art_icon16_*`(16²) | 收集 `art_icon16_*`（映射为 `icon_<rest>` 以兼容 16px HUD 调用）与/或 `art_icon_*`（32²，用于 24/32px）；已验证 v0-10b 使用的全部图标（`icon_panel_world/settings`、`icon_speed_play/pause`、`icon_nav_zoom_in/out/home`、`icon_spawn_person/animal`、`icon_tool_follow/inspect` 等）均在 45 个 LOD16 中；`icon_names().len()` 改为 135 或 45 |
| 3 | 物种分组按 `f.group.strip_prefix("species/")` 且**不过滤 `f.dir`**；`t0_species_animation_mapping_10fps_and_fallback` 断言 `species_ids().len()==45`、每物种 idle4/walk4/hurt2/dead3、walk footstep@0,2、idle 250ms | 131 物种；5 个人形 base（person/goblin/orc/dwarf/elf）有 e/n/s 三向（idle 12/walk 18/hurt 6/dead 9 混合帧，walk6 footstep@0,3，另含 work/fight） | 分组时过滤 `f.dir == "e"`（或按方向分桶，默认 e）；更新测试为 131 物种、5 base 69 帧/其它 13 帧、walk 4|6 帧与 footstep@0,2|0,3；可顺带接入 work/fight（`EntityAnim` 目前仅 Idle/Walk/Hurt/Dead） |
| 4 | 实体渲染 `WorldArt::entity`：Person 用 `icon_spawn_person`（16×16），其它用 `icon_spawn_animal`；注释“资产包 45 物种无人类角色表” | 有 `person` 16×24 三向 6 动作 69 帧；content 物种 `deer/wolf/sheep/...` 与 legacy 均在 | 去掉图标回退，改用真实 `person`（及 `e.kind`/物种对应 `species_anims`）精灵；至少 `icon_spawn_person`→`art_icon16_spawn_person`，否则 `icon_frame` 返回 `None` 回退 `frame 0` = `tile_deep_sea_v00`（实体变深海瓦片） |
| 5 | 字体 `ui_font_ascii_*` 按名查找；FX `fx/<group>` 按名查找；地形 `tile_<biome>_vNN`、装饰 `decor_tree_<t>_vNN`/`decor_<s>_v00` 按名查找 | 名称/分组不变（font 页移到 page 6、fx 新增 13 wx + 7 overlay；decor 26 帧不变；地形 26×4 名称不变） | 无需改动（页面索引动态）；可择机接 `wx_*` 天气与 overlay |
| 6 | 文档 `docs/V0_10B_REAL_ASSETS_BIND_REPORT.md`、截图 `tests/screenshots/v0_10_*.png` 基于 A1 6 页 | 新图集 | 重跑截图/指标并更新报告（图标 32²/LOD、person 实精灵、新物种） |
| 7 | 测试/代码引用 `icon_spawn_person`/`icon_speed_pause` 等字符串（raster.rs、screens/mod.rs 测试） | 同上 | 若采用“LOD16 映射为 `icon_<rest>`”方案，这些字符串可保持；若直接用 `art_icon16_*` 需同步改测试 |

> 结论：extra 先合入 main 或 v0-10b 先合入均可（文本零冲突），但 **v0-10b 合并/接线时必须完成上表 1–4、6 项**，否则 `wb_app` 测试红、HUD 图标缺失、实体回退为深海瓦片。

### 8.3 `wb_render::atlas::IconRegistry` 与 D46 前缀（P1-1）

- `IconRegistry::missing_in_atlas`/`orphans_in_atlas`/`coverage` 以 `icon_<cat>_<id>` 帧名精确匹配（`registry.rs:723-790`）；对原始 `art_icon_*` atlas 调用会报 130 missing、0 orphans。`real_assets.rs` 用克隆 atlas 把 `art_icon_` 改回 `icon_` 后再测（测试有效但绕开了生产路径）。
- 建议（接入任务）：在 `wb_render::atlas` 增加前缀/别名参数（如 `IconRegistry::missing_in_atlas_with_prefix(atlas, "art_icon_")`，`orphans_in_atlas_with_prefix` 同时识别 `art_icon_*`/`art_icon16_*`），或在 `wb_app` 建 `art_icon_` 适配层；并在 README/测试中明确 16px 用 `art_icon16_*`、24/32px 用 `art_icon_*` 的查找规则。

---

## 9. 报告一致性（`docs/I6_REAL_ASSETS_A1_EXTRA_REPORT.md` / `assets/art/README.md`）

核对通过（与实测一致）：版本 `art-v0.2.0-a1x`、`source_hash sha256:922f58c4…`；7 页 2,907 帧；131 物种 / 1,983 帧（content 101/101 + legacy 45/45、交集 15、新增 86、24 原型=16+8）；类别计数 23/34/38/22/9/5；5 人形 base 69 帧/物种与帧时长/事件；135 图标 32×32 + 45 LOD、placeholder 130/130 + 5 扩展、分类计数；fx 29 组 130 帧构成；水色/降噪权重/rim 改动；`atlas.json` gutter 与 `validate()`/往返/ron；校验器 12 组 0/0；`real_assets.rs` 5 测试断言；文件大小/PNG 字节/RGBA8 13.75 MiB；`assets/art/**` 29 文件 6,360,404 B、16 PNG 691,024 B；许可/AI 声明；open 清单。

不一致/小瑕（并入 P2-1/P2-5）：
1. §9 P2-1 行称 “本报告与 README 全部更正（… `terrain_layout.biome_order[].base_color` 为美术代表色，非引擎 `BIOME_BASE_COLORS`）”，但 README 与 manifest 均无此注；manifest `biome_order[].base_color` 仍与引擎 `BIOME_BASE_COLORS` 在 **21/26** 生境不同（仅 deep_sea/temperate_forest/desert/hills/rainforest 相同），字段名仍叫 `base_color`。
2. “尸体 82%→62%” 是 `squashRows` 行高目标；实测可见内容高度比 0.57–0.75（中位 0.65），报告未区分目标与实测。
3. 图标“面积≥280px”实为 bbox 面积（`bw*bh`）；不透明像素面积最小 194（`tool_follow`），报告/README 未注明口径。
4. §7 “`art.lock.json` 与 `atlas.json` 逐帧 hash 对账” 校验器仅比 `frame_hash`（我独立核对全字段 0 失配）；“物种数 ≥101”为下限。
5. §10 预算表未提 creatures 页 1024×2048 超出 ART-09 low 1024² 页维与 13.75/16 MiB 余量薄；§9 仅概括“部分”。
6. `validate_assets.mjs` 文件头仍写 `i6-real-assets-a1` / 旧 45 目录；`real_assets.rs` 文件头注释仍写 `icon_*`/`icon16_*`；`font.mjs` 源注释无 deprecated（README/manifest 有）。

---

## 10. 问题清单

### P0（0 条）
无。

### P1（2 条 — 接入/适配项，不阻塞本次资产分支合入 main）

**P1-1 D46 `art_icon_*` 命名与 `wb_render::atlas::IconRegistry` 契约失配，生产路径未验证**
- 证据：`registry.rs:723-790` 按 `icon_<cat>_<id>` 精确匹配；`real_assets.rs:276-281` 克隆 atlas 把 `art_icon_` 改回 `icon_` 后才喂 `IconRegistry::coverage`；对原始 atlas 调 `coverage` 将得 130 missing、0 orphans（`orphans_in_atlas` 只看 `icon_` 前缀）。
- 影响：任何直接用 `IconRegistry`/`IconSources` 校验或查找图标的运行时/CI 路径都会认为图标全缺；`art_icon_*` 帧不会被孤儿检测发现。
- 建议：`wb_render::atlas` 加前缀参数或 `IconId::frame_name(prefix)`；`wb_app`/v0-10b 接线时做 `art_icon_`/`art_icon16_` 适配层并补生产路径测试；README 写清 16px 用 LOD、24/32px 用 canonical。

**P1-2 `feat/v0-10b-assets-bind`（旧 6 页 1,290 帧）合并/接线适配清单未落实**
- 证据：`crates/wb_app/src/assets.rs` 测试硬编码 `pages.len()==6`、`frames==1290`、6 页 dims、`species_ids().len()==45`、每物种 4/4/2/3 帧、`icon_*` 前缀、`icon_spawn_person` 回退、`summary contains frames=1290`；分组不过滤 `f.dir`。
- 影响：若 v0-10b 在 extra 之后合并/合入而不适配：`wb_app` 测试红；`icons` map 为空导致 HUD 图标缺失；`entity()` 回退 `frame 0` = `tile_deep_sea_v00`；5 个人形 base 动画混入 n/s 帧。
- 建议：按 §8.2 表 1–4、6 项适配（7 页/2,907/131、dir 过滤 + walk6、`art_icon16_*`→`icon_*` 映射或改调用、person 实精灵、重跑截图/报告/ART_VERSION）。

### P2（8 条）

- **P2-1 报告/README/源码注释口径小瑕**：base_color 更正未落 README/manifest（21/26 仍不同且无注）；“尸体 62%”为目标行高非实测；“图标面积 ≥280”为 bbox 面积（不透明最小 194）；`validate_assets.mjs`/`real_assets.rs` 文件头注释仍为 A1 旧口径；`font.mjs` 缺 deprecated 注释。
- **P2-2 页数/利用率/预算余量**：7 页 vs ART-09 4 逻辑页；利用率 12.1–70.3%（<75%）；creatures 页 1024×2048 超出 low 1024² 页维口径；13.75 MiB 占 low 16 MiB 的 86%，加 `assets/ui`（0.5 MiB）+字体后余量 <2 MiB；建议 low LOD/合并页。
- **P2-3 美术 Top 改进**：尸体为垂直压扁非倒地遗骸（人形/大型尤甚）；剪影多样性 106/131 唯一（18 组重复：龙 6、魔像 3、海怪 3、树人 3、凤凰/大鹏、person/zombie_walker 及 11 组 content↔legacy 对应体）；86 新物种多为配色/附件变体（cave_worm/sandworm、eel/moray、kitsune/fox 近似）；人形 walk/work/fight 幅度偏小（相邻帧差 70–190 px 但位移 1–2 px）；瓦片周期斑纹/噪点仍在；无 47-blob/水面动画；少数图标语义抽象（brush_size、inspire、layer_realm_unowned、famine、tornado_swarm）。
- **P2-4 动作/方向覆盖**：126/131 物种仅 e 向 13 帧；eat/rest/gather/build/swim/fly/spawn/emerge 缺；fight 帧 70ms≈14.3fps 略超 ART-05“12fps 仅可选”（报告已列 open）。
- **P2-5 校验/测试缺口**：JS 校验器不在 cargo/CI 门禁（cargo 不解码像素）；Rust 非 person 物种仅查 6 关键帧 + `len≥13`、legacy `>=45`、manifest 子串断言；JS placeholder 130 硬编码且 `ICON-PLACEHOLDER` 依赖 manifest 自报；lock 仅对账 `frame_hash`；无 16px 类别可分/色盲/对比度/明度级数/主光比门。
- **P2-6 D46 边界细则**：16 语义 id 在 assets/ui 与 art 各一份视觉不同图标（D46 已裁决，保留作世界层变体）；`ui_icon_minimap`↔`art_icon_nav_fullmap` 概念重叠未列入 `ui_overlap_ids`；art `fx_cursor_*`（4 光标）与 `fx_select_ring/preview_circle/range_circle` 属世界层，与 D46“光标以 assets/ui 为唯一权威”口径有张力（无同名碰撞，建议白名单注明）。
- **P2-7 接入状态**：`wb_app` 仍未接真实图集（main 用程序化 `FirstAtlas`；由 v0-10b 承担）；`assets/ui` 尚未合入 main（零同名以 `b484d9e` 核对，合入后需再跑一次命名交叉检查）。
- **P2-8 许可台账**：`SOURCES.csv` `sha256` 列为 `source_hash` 字符串哈希而非资产字节哈希（已承认）；无仓级 `THIRD_PARTY_NOTICES.txt`（纯原创可免）。

---

## 11. 评分与合并建议

| 维度 | 分（/10） | 说明 |
|---|---:|---|
| 规范符合性（ART/V0-13/D46） | 9.0 | 101/101+45、person 三向 6 动作、图标 32×32 28×28+2px+1px 描边 130/130+5、D46 零同名、gutter/validate 通过；余：仅 5 人形多向/work/fight、47-blob/水动画、ART-19 16px/色盲/对比度、low 页维 |
| 实际美术质量 | 7.6 | 图标统一可辨；水色/角块/降噪/尸体改进明显；新 86 物种与四足仍共享骨架（106/131 唯一剪影）、人形动作幅度小、尸体仍垂直压扁；未到一流像素游戏 |
| 校验与测试有效性 | 8.5 | JS 12 组 + 独立复验 0 FAIL/0 WARN；Rust 真解析器/注册表/validate/往返/ron 5/5；确定性 0 DIFF；缺：cargo 门禁不解码像素、Rust 覆盖偏烟测、placeholder 硬编码、lock 仅 frame_hash |
| 可复现/工程/许可 | 9.5 | 零依赖、逐字节一致、lock/sha 全对、原创无 AI、CREDITS 更新；SOURCES sha256 口径小瑕 |
| 报告一致性 | 8.0 | 主要数字精确；base_color 更正未落 README/manifest、尸体 62% 为行目标、面积口径、low 页维未提 |
| 合并/接入兼容 | 7.0 | 对 main 零冲突、全量测试绿；但 IconRegistry 前缀失配需适配、v0-10b 需 7 页/2,907/131/art_icon_/dir 过滤/person 实精灵适配 |
| **综合** | **8.5** | **有条件通过（Conditional Pass）** |

**是否可合并：可合并（不阻塞本次合并）**
1. **本次可合入 main**：分支对 main 零冲突、不改 crate 源码、`Cargo.lock` 不变；fmt/clippy/全量 workspace 测试全绿；资产本体经独立脚本复核 0 FAIL/0 WARN、确定性 0 DIFF；前轮 P1×4 全部闭合。
2. **合并后立即跟进的接入任务（P1，必须在 v0-10b/wb_app 接线前完成）**：① `IconRegistry` 前缀适配/生产路径测试（P1-1）；② v0-10b 按 §8.2 适配 7 页/2,907/131/方向过滤/`art_icon16_*` 映射/person 实精灵/截图与报告（P1-2）。
3. **后续美术/内容任务（P2）**：尸体倒地姿态、剪影与 86 新物种精修、人形动作幅度与 n/s 扩展、瓦片去周期/47-blob/水动画、弱语义图标 + ART-19 16px/色盲/对比度门、low 档 LOD/页数/预算收口、`eat/rest/gather/build/swim/fly` 动作表。

**审校结论：有条件通过（Conditional Pass），8.5/10，P0×0 / P1×2 / P2×8，可合并（P1 为接入/适配项，不阻塞资产分支合入 main）。**

---

## 12. 证据与复跑记录

- 详版：本文件；摘要：`synthesis/qa/impl-review-i6-real-assets-a1-extra-SUMMARY.md`。
- 复跑：`node tools/art/validate_assets.mjs`（PASS 0/0）；`node tools/art/gen_assets.mjs --out E:/rust/review-assetsx-gen`（26/26 逐字节一致）；自写 `verify.mjs`（0 FAIL/0 WARN；2,907 帧全像素/图标/物种/地形/特效/预算/命名/D46 复核）；自写 `compose*.mjs`（放大审看图）；`cargo fmt --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`（exit 0）；`cargo test -p wb_render --test real_assets --locked`（5/5）；`cargo test --workspace --locked` on 临时 merge main@`5d1bc45`（37 测试二进制全 ok）。
- 最新 main `a074593` 试合复跑：临时 detached worktree `review-tmp-merge-main2` `git merge --no-commit main` 自动合并成功（零冲突）；`cargo test --workspace --locked` → **42 个 `test result: ok`，0 failed，exit 0**（含 `wb_render::tests::real_assets` 5/5；已清理该临时 worktree）。
- 临时资源：`review-tmp-merge-main`/`review-tmp-merge-main2` 已 `git worktree remove --force`；`E:/rust/review-assetsx-tmp`、`E:/rust/review-assetsx-gen` 已删除；`E:\rust\target-review-assetsx` 保留为编译缓存。
- 分支引用（审校结束）：`feat/i6-real-assets-a1-extra=2168c9c`、`feat/i6-real-assets-a1=9061d24`、`feat/v0-10b-assets-bind=e1da828`、`feat/i6-fonts-ui-assets=b484d9e`、`main=a074593`（审校期间由 `5d1bc45` 推进）；未改任何分支/合并/分支源码。
