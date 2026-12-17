# 真实像素美术资产独立 artqa 验收（`artqa-real-assets-r1`）

> 任务：`artqa-real-assets-run`（U26/U40 画面质量验收；GAME_DEV_REQUIREMENTS ART-* 的 artqa/AT 检查；V0-13 验收）
> 日期：2026-12-18｜执行：美术 QA 子进程（独立只读）
> 对象：`game-worktrees/i6-real-assets-a1`（分支 `feat/i6-real-assets-a1` @ `9061d24`，基线 `5bc164b`）与 `game-worktrees/i6-real-assets-a1-extra`（`01f73cb`，仅把 `main` 合入该分支，资产/工具/报告与 `9061d24` 逐字节一致；`main` 审校/验收时为 `96a9a4a`，尚未合并 art 分支）
> 对照：`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §3 ART-01…ART-40；`从零开始…/10-渲染与像素美术.md` §13.2 ART-T01…T26 / §1.3 M-01…M-28；`docs/I6_REAL_ASSETS_A1_REPORT.md`；`assets/art/README.md`；`tools/art/gen_assets.mjs`、`validate_assets.mjs`；`prototype/artqa-pipeline`；`synthesis/qa/impl-review-i6-real-assets-a1.md`；`crates/wb_render/src/{atlas/registry.rs,tiles.rs}`（`main` 已合 `8b3d26e`）；`worktrees/i6-fonts-ui-assets`（交叉参考）
> 产物：本报告 + `artqa-real-assets-r1-SUMMARY.md` + `artqa-real-assets-r1.json`（84 项检查全量数据）+ 独立脚本 `prototype/artqa-pipeline/tools/artqa/check_real_assets.mjs` + 放大审看图 `prototype/artqa-pipeline/out/realqa/*.png` + INBOX 1 条
> 只读声明：未改 game 仓任何 worktree/分支/文件，未合并、未做 git 写；仅在 `参考项目` 内新增脚本、报告、JSON 与审看图；对照用临时重生成目录已清理。

---

## 0. 一句话结论

**独立 artqa 脚本 84 项：PASS 49 / FAIL 17 / WARN 12 / NOT_RUN 3 / INFO 3。** 像素级硬规格（64 色板闭合、P60/P02、alpha 二值、透明 RGB=0、描边率 100%、接缝、帧名/命名、重叠/gutter（packed 页）、锚点、脚线漂移 ≤1px、事件帧（现有动画）、循环衔接、逐帧三哈希与 lock、许可/无 AI、确定性重生成）**全部通过**；17 项 FAIL 集中在**规格覆盖与接线缺口**（图标 16×16 非 32×32、图标 42/130 覆盖 + 3 孤儿、content 101 物种仅 15/101、`person` 缺失、T0 动画/方向/事件帧不全、双网格 390/581、页数 6>4、利用率 <75%、terrain gutter 与 `AtlasMeta::validate()` 冲突、`wb_app` 未接真实图集、无天气视觉/法线/fx 管线）。**视觉综合 6.9/10**：整套资产"像游戏、不糊不空洞、色板协调、场景 mock 可读"，但**未到一流像素游戏（星之海 / WorldBox ProMax）观感**——四足剪影同质、尸体缩成小团、瓦片噪点/周期纹理偏密、水体 6 类区分弱（最小 ΔE 2.6）、图标语义与对比度参差。

**结论：可接受为 A1 MVP 基线（可合并，工程与像素规格过关），但不可标 "V0-13 达标 / ART 全绿"；合并前必须修 P1-2 gutter，合并后立即派发 P1-1/P1-3/P1-4 与视觉打磨 follow-up。** `i6-real-assets-a1-extra` 仅 merge main，**未修任何 P1**——审校 4 个 P1 全部仍 open。

---

## 1. 范围、方法与独立验证

### 1.1 独立 artqa 脚本

- 路径：`E:\新worldbox项目调查\参考项目\prototype\artqa-pipeline\tools\artqa\check_real_assets.mjs`（Node ESM，零 npm 依赖，仅 `node:zlib/node:crypto/node:fs`）。
- **不复用** game 仓的 `validate_assets.mjs` / `lib/png.mjs`：PNG 解码（IHDR/IDAT/IEND、CRC32、filter 0–4、inflate）、像素统计、三哈希（frame/silhouette/palette）、WCAG 亮度/对比、CIELAB ΔE、8 连通域、边界描边率、矩形间距、掩码象限、调色板漂移等全部在本脚本内重新实现，作为对 `validate_assets.mjs` 与 `real_assets.rs` 的**独立第二意见**。
- 运行命令：
  ```sh
  node prototype/artqa-pipeline/tools/artqa/check_real_assets.mjs \
    --assets E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1-extra/assets/art \
    --game   E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1-extra \
    --out    E:/新worldbox项目调查/参考项目/synthesis/qa/artqa-real-assets-r1.json
  ```
- 输出：JSON `{summary, checks[84], metrics{...}}`；每条 check 含 `id / title / status(PASS|FAIL|WARN|NOT_RUN|INFO) / detail`，reproducible。
- **额外独立验证**：把 `gen_assets.mjs` 重生成到仓库外临时目录（`--out prototype/artqa-pipeline/out/realqa/regen`），与 `i6-real-assets-a1-extra/assets/art` 做 `diff -rq`：**24 个生成文件逐字节一致**，仅 `README.md` 与 `reports/`（手写/校验输出）不在生成范围 → 生成器确定性可复现（随后已清理临时目录）。审计还比对了 `i6-real-assets-a1` 与 `-extra` 的 `assets/art`：`diff -rq` 无差异。
- 检查分组：A 调色板/alpha（8）· B 图集几何/打包/预算/哈希（14）· C 命名/动画/事件/锚点/漂移（12）· D 图标（12）· E 瓦片/双网格（7）· F 生物与物种映射（12）· G 装饰/特效/字体（6）· H 许可/AI（4）· I 预览/接线/其它 ART（9）。

### 1.2 视觉审看方法

Read 直接查看了 `preview_sheet.png`、`preview/scene_mock_640x360.png`、`preview/creatures_contact.png`、`preview/icons_contact.png`、`preview/tiles_contact.png`、`preview/decor_contact.png`、`preview/fx_contact.png`、`ascii_preview.txt`；另用自写脚本从真实图集**裁切放大**生成了 7 张审看图（`prototype/artqa-pipeline/out/realqa/`）：`icons_zoom4_dark.png`（45 图标 4×）、`icons_24px_light.png`（24px 最近邻 @ 浅色羊皮纸）、`tiles_3x3_zoom3.png`（16 生境 3×3 平铺 3×）、`corners_overlay_zoom2.png`（meadow/volcanic 角块 2×）、`creatures_zoom3_grass.png`（18 个代表物种 @3× 草地）、`scene_mock_crop_tl_2x.png` / `scene_mock_crop_br_2x.png`（640×360 mock 左右两半 2× 放大）。

---

## 2. 硬性检查结果（84 项：49 PASS / 17 FAIL / 12 WARN / 3 NOT_RUN / 3 INFO）

### 2.1 分组总览

| 组 | 内容 | PASS | FAIL | WARN | NOT_RUN | INFO |
|---|---|---:|---:|---:|---:|---:|
| A | 调色板 / alpha / 单帧色数 | 8 | 0 | 0 | 0 | 0 |
| B | 图集几何 / 打包 / gutter / 预算 / 利用率 / 哈希 / 留白 | 10 | 4 | 0 | 0 | 0 |
| C | 命名 / 动画集 / 帧时长 / 事件帧 / 脚线 / 锚点 / 循环 / 方向 / 漂移 | 9 | 3 | 0 | 0 | 0 |
| D | 图标（尺寸/留白/唯一性/连通域/色数/描边/对比/明度/注册表） | 5 | 3 | 3 | 1 | 0 |
| E | 基瓦 / 双网格角块 / 581 完整 / 接缝 / 密度 / 水体区分 / 引擎基色 | 3 | 1 | 3 | 0 | 0 |
| F | 生物画布 / Mythic 尺寸 / 描边 / 主光 / 明度 / 连通域 / 尸体 / 运动 / 对比 / 物种映射 | 6 | 1 | 3 | 0 | 2 |
| G | 装饰 / 特效 / 字体 | 5 | 1 | 0 | 0 | 0 |
| H | 许可 / AI / SOURCES / NOTICES | 2 | 0 | 2 | 0 | 0 |
| I | 预览 / PNG 清单 / wb_app 接线 / 光照 / 天气 / 截图矩阵 / fx_check / tier | 1 | 4 | 1 | 2 | 1 |
| **合计** | | **49** | **17** | **12** | **3** | **3** |

### 2.2 通过的硬性项（证据与数值）

- **调色板（A1–A8 全 PASS）**：`palette.json` 64 色两两唯一；P60=`#ff3b30`、P02=`#2a1a12`；**1,290 帧、0 帧 0 像素盘外色**，全图集实际用到 **59/64 色**，P60 在 76 帧实际出现（火山瓦片/角块、火/爆炸/陨石等）；单帧色数上限全部满足：tile≤8、corner≤7、decor≤10、creature≤16、icon≤8、fx≤5、font=1；alpha 非二值像素 **0**；透明像素 RGB≠0 **0**；空帧 **0**。
- **图集几何（B 组 PASS 项）**：帧名唯一 1,290/1,290；rect 全部在页内、6 页全 POT、rotated/trimmed=false、spriteSourceSize=sourceSize 偏移 0；无重叠（每页 0 对）；packed 5 页实际最小帧间距均 =2（gutter≥2 满足），terrain 页 16px 紧排 gap=0 为已文档化例外；单页 ≤2048²、PNG 均 ≤4 MiB；顶层 manifest 6 页 sha256/bytes 与实测一致；**独立重算 frameHash/silhouetteHash/paletteHash 与 `atlas.json` 及 `art.lock.json` 1,290/1,290 全等**，`lock.source_hash == atlas.source_hash = sha256:0e36b3…3b1c`；非瓦片/字体帧四边均 ≥1px 透明留白（creature 585/585、decor 26/26、icon 45/45、fx 46/46）→ 无跨帧泄漏。
- **动画/事件/锚点（C 组 PASS 项）**：帧命名正则 0 违规；45 物种 ×13 帧（idle4/walk4/hurt2/dead3）=585 帧；帧时长全部 ∈[40,300] ms（idle 250ms=4fps、walk 100ms=10fps、hurt 50ms、dead 80/100/120ms，默认 10fps 口径成立）；现有事件帧 **45/45 正确**：walk 2×footstep@0,2、hurt@0、dead death@0 + 末帧 corpse@2、idle 无事件；**脚线漂移 180 个（物种×动画）组最大极差 =1px（0 组超限）**；anchor 全帧一致、∈画布、anchor.y ≥ 内容最高点（0 违规）；循环动画 90 组首↔末差/相邻帧均差最大 1.484 ≤1.5（**余量很薄，见风险**）；帧间调色板漂移 585 帧 0 违规；tier 标注 T0=689 / T1=601。
- **图标基础项（D PASS 项）**：45 个图标命名合规（类别 layer3/nav5/panel6/power14/resource3/spawn5/speed4/tool5）；**RGBA、二值轮廓、24px 最近邻哈希三套两两不同（重复 0/0/0）**；连通域全部 =1（≤3）；每图标 ≤16 色（2–8 色）；外轮廓 P02 描边率 min=mean=**1.000**。
- **瓦片（E PASS 项）**：26 生境 ×4 变体 =104 基瓦，网格位置 = `biome*4+variant`（64 列×16px）0 违规、全部 100% 不透明；**双网格角块 390/390 齐全、mask 00 不落盘、象限占位与位序（bit0=NW / bit1=NE / bit2=SE / bit3=SW）390/390 正确**；基瓦接缝比 max=1.462、mean=0.480（≤1.5 全通过）。
- **生物（F PASS 项）**：画布全部 ≤64×48（尺寸分布：64×48×26 帧、48×40×13、32×40×13、48×24×13、32×32×26、32×24×13、24×36×26、24×32×13、16×24×143、24×16×156、16×16×91、24×12×26、16×12×26）；外轮廓 P02 描边率 min=mean=1.000；明度 ≥5 级且极差 ≥25 L* 的帧 581/585（98.3%）；连通域全 =1；平均色 CIE76 ΔE 对草地 min=22.1 / median=54.0（180/180 ≥12）；**旧目录 `crates/wb_data/data/creatures` 45 非模板物种 ↔ 精灵 45/45 双向吻合**。
- **装饰/特效/字体（G PASS 项）**：装饰 21 类 26 帧（≥12 类），树 32×48、小装饰 16×16，锚点树 [16,46] / 小装饰 [8,14] 合法，≤16 色、1px 透明边无违规；特效 9 组 46 帧（≥6 组），每组 4–8 帧、16/32、≤16 色、1px 留白；ASCII 33..126 共 94 字形连续、8×8、单色。
- **许可/AI（H PASS 项）**：`SOURCES.csv`/`CREDITS.csv` 齐备，`Original project-owned`、外部来源 0 行、未命中任何商业游戏素材下载/描摹/prompt 模式；`manifest.ai_assisted=false`、`ai_direct_pixel_ratio=0`，1,290 帧 `ai_assisted=false` → T0 关键轮廓与总量 AI 直接像素 0% ≤30%。
- **预览（I1/I2）**：7 张预览全部存在，`preview_sheet.png` 1280×764、`scene_mock_640x360.png` 640×360；资产包 14 张 PNG 合计 **331,573 B**，其中 6 张图集页 75,517 B；RGBA8 纹理合计 **6,684,672 B = 6.375 MiB ≤ low 16 MiB**（medium 64 / high 128 MiB 更宽裕）。

### 2.3 17 项 FAIL（按优先级/性质）

| ID | 检查 | 实测与证据 | 性质 |
|---|---|---|---|
| B7 / I9 | `AtlasMeta::validate()` 默认 gutter 冲突（审校 P1-2，未修） | `atlas.json` 顶层 `gutter=2`、无 `pages[].gutter`；terrain grid 页实际间距 0 → main `validate()`（min_gutter=self.gutter=2）会报 1,763 个 `GutterTooSmall`（审校实测复现）。`atlas.ron` 与 main `to_ron()` 字节一致（417,425 B，审校实测）。修复：顶层 `gutter:0` + 页级 `gutter`（terrain 0、packed 2）重生成；`real_assets.rs` 补 `AtlasMeta::validate().is_ok()` | **合并前机械修复（S，<15 分钟）** |
| F11 | main 内容包物种覆盖（审校 P1-1，未修） | `content/creatures`（batch1 41 + batch2 60）=101 唯一物种，与 45 精灵仅 **15 重合**（deer/hare/sheep/bison/reindeer/kraken/roc/unicorn/griffin/lich/fire_elemental/water_elemental/mammoth/imp/demon_lord），**缺 86（85.15%）**；batch1 缺 34/41；**`person`（V0 人形 base）无精灵**；30 个旧精灵在 content 101 中无对应 id（如 goblin_scout/orc_grunt/dwarf_iron/elf_wood/wolf_grey/fox_red/lion/bear_brown）；manifest 仍写 `species_pending: []`、报告 §7.2 仍称 content batch1/2 不在 main（过时） | **立 follow-up（86 物种 L；`person` S；口径更正 S）** |
| D11 | 图标注册表对账（P1-3 一部分，未修） | `IconSources::placeholder(0)` 并集需求 **130**：present **42**、missing **88**（如 icon_brush_size、icon_tool_pin、icon_layer_moisture/realm/threat/species/loyalty/war/trade/tech/famine、26 biome、10 build、神力 40+）；orphans **3**：`icon_power_smite`、`icon_spawn_brush_size`、`icon_tool_erase`；`icon_spawn_brush_size` 与规范 ID `icon_brush_size`（Brush 类）不符 | **立 follow-up（S 改名；补 88 个 M–L）** |
| D2 / D3 / B13 | 图标规格 16×16 非 32×32、留白不足 2px | 45/45 为 16×16（12×12 内容 + 1px 描边 + 1px 留白）；四边 ≥2px 留白仅 32/45（因轮廓未贴边）；未达 ART-19/V0-13 "32×32 网格 / 28×28 内容 / 四边 ≥2px 全透明 / 1px 描边" | **立 follow-up（M；可复用 `i6-fonts-ui-assets` 的 32×32 规格，见 §4）** |
| C3 / C6 / C10 | T0 动画/事件帧/方向不全（P1-4，未修） | 每物种 13 帧 vs T0 约 34–44 帧/种；缺 fight/gather/build/work/eat/rest/swim/fly/spawn/emerge → 无 `hit`（ART-17 5 帧帧 2 / 4 帧帧 1）、无 `impact`、无挥空收招；仅 `e` 向，缺 `n/s` 三向（V0-13 人形要求 e/n/s + w 翻转、walk 6 帧、work 4 帧）；walk 4 帧非 6；dead 事件齐全但 corpse 可读性弱（见 F7） | **立 follow-up（L；先补 `person` + V0 最小集）** |
| E3 | 双网格 581 完整 | 现有 104 基瓦 + 390 角块（+26 隐式 mask00 透明=416）；缺 3×47 blob **141 帧**与高频过渡 **24 帧** → 390/581（67.1%）；水面动画 ≈44、植被季相 ≈328、建筑阶段等亦缺 | **立 follow-up（M–L）** |
| B4 | 页数 6 > `MAX_ATLAS_PAGES=4` | 6 页 terrain/decor/creatures/icons/fx/font vs 逻辑页上限 4（terrain/entities/fx/ui）；需合并打包或登记逻辑页映射并更新预算口径 | **P2–P1 口径/打包（S–M）** |
| B9 | 图集利用率 <75%（ART-09/T19） | terrain **12.06%**、decor 59.38%、creatures 67.92%、icons 70.31%、fx 68.75%、font 36.72%；总 32.44%（低于 75%）。terrain 受 `TerrainArt::default_t0()` 1024² 硬约束；内存 6.375 MiB 远低于 low 16 MiB，无实际风险 | **口径/打包优化（S–M）** |
| G5 | PF-01…24 / fx 管线缺失 | 无 `fx.ron`/`FxDef`/`FxAct`/`fx_check` 9 条；仅 9 组 46 帧独立帧；one-shot 的 splash/sparkle/shockwave/explosion/lightning 末帧仍非空（需 fx_check 裁决）；A1 范围外 | **另派任务（M）** |
| I3 | `wb_app` 未接真实图集（P2-10） | `wb_app` 仍用进程内 `default_atlas()`（512² 程序化占位）；未读 `assets/art/atlas/atlas.json`/PNG → V0-13 "截图含真实美术" 未满足；`tests/screenshots/` 仅 `i5_wbrender.png` | **合并后立即派接线任务（M）** |
| I4 | 单 pass 光照 + 自动法线资产缺失 | 无 `*_n` 法线图、无材质高度表/光照验收；A1 范围外 | **另派任务（L）** |
| I5 | 13 种天气视觉缺失 | 无 `weather_visual.ron`、无雨雪/闪白/沙尘/局部天气体视觉；仅 9 组通用 fx 可作素材 | **另派任务（L）** |

### 2.4 12 项 WARN（需关注）

- **D8 图标对比度**：图标平均亮度对深色 UI `#0d2422` 对比 min=1.71、median=4.78（6/45 <3:1）；对面板 `#1b1512` min=1.9；对浅色羊皮纸 `#efe0bd` min=1.46（27/45 <3:1）。深色 HUD 上尚可，浅底（羊皮纸面板/百科）上会发虚。
- **D9 图标明度层次**：21/45 不满足 ART-04 "≥5 级且极差 ≥25 L*"（L* 级数 min=2、median=5；如 bless 2 级、settings 3 级、heal/curse/temperature/north/help 4 级）——部分是单色符号图标，但按 ART-04 自动闸会告警。
- **D10 24px 可辨代理**：包围盒 min(w,h) 最小 7px（2 个图标 <8px）；有效色数 min=2；结合 D8 的 6 个低对比，quake/meteor/smite/temperature/resource 在 24px 下语义仍偏弱（与审校一致）。
- **E5 瓦片密度**：基瓦不透明率 100%（A1 规格）与 ART-38 "16×16 瓦片非透明率 55–85%" 口径冲突（后者可能指过渡/覆层瓦片，**需主进程裁裁决口径**）；边密度 94/104 落在 [0.20,0.45]（10 个 <0.20，min 0.1417）；色数 102/104 落在 [3,7]（2 个 =8）。
- **E6 水体区分**：6 类水体基瓦平均色 CIE76 ΔE 最小对：**deep_sea↔lake=2.6、ocean↔shallow_sea=2.9、ocean↔lake=2.9、ocean↔river=2.9**；平均色 deep_sea(26,72,103) / ocean(32,82,114) / shallow_sea(35,88,123) / lake(26,76,106) / river(33,79,115) / reef(59,134,152)——6 类中 5 类肉眼几乎同色系，靠细节区分不足。
- **E7 manifest 基色 vs 引擎**：`manifest.terrain_layout.biome_order[].base_color` 与 `wb_render::tiles::BIOME_BASE_COLORS` **21/26 不一致**（ocean/shallow_sea/reef/lake/river/icecap/sea_ice/tundra/pine… ），仅顺序一致（P2-1）。
- **F2 Mythic 尺寸**：最大画布 64×48 达标；kraken 48×40（ART-07 期望 ≤64×48 且龙/海怪/鹏 64×48）、roc 32×32、石魔像 24×32（非 ART-07 的 32×32 麒麟/石像鬼）；8 神祇 64×64 或 32×48（2–4 状态）未建。
- **F4 生物左上主光**：TL/BR 亮度比 >1.15 的帧仅 **416/585（71.1%）**（min=0.13、median=1.632），约 29% 帧（多为暗色/背面/尸体/元素）不满足 ART-04/ART-T24。
- **F7 尸体辨识度**：dead 末帧不透明像素 / idle0 面积比 **median=0.43、min=0.33（demon_lord）**，**35/45 物种 <0.5**（sun_god 0.38、zombie_walker 0.38 且 bbox 10×8、skeleton_warrior 0.38 11×8、feral_vampire 0.39 10×8、mammoth 0.40 25×7、kraken 0.40 41×14）——仍偏"缩小成团"而非倒地遗骸（审校 P2-7 复现）。
- **H3 SOURCES.csv sha256 列**：列值 `5905f4c8…` 恰等于 `sha256(source_hash 字符串)`，不是资产字节哈希（P2-8 复现）；建议改为逐文件 PNG 字节清单。
- **H4 NOTICES**：无 `THIRD_PARTY_NOTICES.txt`/`LICENSES/`（纯原创可免）；建议 CREDITS 注明 no third-party 或生成空 NOTICES 以对齐检查清单。
- **I8 T0–T3 品级**：帧 tier 仅 T0 689 / T1 601；T0 物种 13 帧/种 vs 34–44；无 T2 换色模板/T3 数据条目。

### 2.5 3 项 NOT_RUN 与 3 项 INFO

- **D12** 图标三类语法（工具/物种/生境）18 类区分 + 色盲模拟（deuteranopia/protanopia）：无自动门；且 species/biome/build/badge 图标当前 0 个。
- **I6** 72 张截图矩阵（4 时段 ×3 缩放 ×6 视口）+ 跨机 MAD ≤2/255（ART-15/ART-T10）：无基线、无 `art-accept`、无真实图集接入 → 无法运行。
- **I7** `fx_check` 9 条 / FxDef：无 `fx.ron`；**静态核对事件 kind** footstep/hurt/death/corpse 均在 `AnimEventKind::from_tag` 白名单内（通过），但无 hit/impact 用例。
- **F8** 运动可读性：帧间平均像素差 idle median 11.33（最弱 treeman 5.47、red_dragon 6.94、zombie_walker 7.06）、walk 12.74（zombie_walker 6.55、treeman 6.84）、hurt 15.41（**slime_green 仅 1.51**、treeman 7.6）、dead 21.8 → slime hurt 几乎无变化，静物类（树/石像/僵尸）动画幅度偏小。
- **F12** 旧精灵孤儿 30 个（相对 content 101）；**A3b** 未触发（无盘外色）。

---

## 3. 视觉质量评估（按"一流像素游戏（星之海 / WorldBox ProMax）观感"）

### 3.1 评分维度

| 维度 | 分数 | 证据与说明 |
|---|---:|---|
| 轮廓辨识度 | **6.8** | 龙/骨龙/狮鹫/海怪/巨鲸/树人/猛犸/红龙/树桩等大体型与神话物种轮廓强、易认；但 10+ 四足（deer/wolf/fox/lion/bear/boar/bison/reindeer/sheep/hare）**共用近乎同一骨架**，远看同族感强，主要靠配色/角/鬃/体型区分（3× 放大图确认：lion 读作大狗、bear 与 boar 体块相近）；9 人形同模板（16×24），仅靠肤色/头饰/衣色区分；**尸体压缩到 36% 成 6–10px 小团**（F7），剪影丢失；slime/hare/bee 等小体积物种辨识度一般 |
| 配色 / 明暗 | **7.4** | 64 色板协调统一、P02 描边 100%、单帧不超限、生物明度层次达标（median 9 级、极差 85.8 L*）、生物与草地/水体 ΔE 充足（median 54）；扣分：左上/右下主光比仅 71% 达标；瓦片噪点密（3×3 平铺可见草地细碎点阵、火山裂纹/水面高光呈周期性重复斑纹，有"棋盘感"）；水体 5/6 同色系（ΔE 2.6–2.9） |
| 动画可读性 | **6.4** | 每物种仅 idle4/walk4/hurt2/dead3；idle 呼吸/眨眼、walk 四肢交替可辨（帧差 median 11–13）；扣分：没有攻击/采集/建造/进食/休息/游泳/飞行，方向只有 e；hurt 对 slime 仅 1.51 像素差；dead 末帧缩小而非倒地遗骸；loop seam 最大 1.484 紧贴阈值 1.5（部分物种首末帧衔接余量薄） |
| 瓦片 / 过渡 / 水体观感 | **5.8** | 16 生境色系跨度尚可（海/沙/草/林/岩/雪/熔岩/沼泽可分）；基瓦接缝比 ≤1.462 无缝；**扣分重**：① 6 类水体几乎同色（deep_sea/lake、ocean/shallow/river ΔE<3），主要靠水平亮线区分且亮线周期重复；② 高光短横线/草丛斑点在 16px 网格有规律重复（3×3 平铺与 scene mock 放大均明显）；③ 过渡仅 390 角块、缺 141 blob+24 高频，且 scene mock 完全没有使用角块（全硬切边界，暴露生境拼接生硬）；④ 无水面动画、无植被季相/雪盖、无建筑阶段 |
| UI 图标统一性 | **7.2** | 45 图标风格统一（1px P02 描边、≤8 色、全单连通域、三哈希唯一、4× 下像同一套 UI kit）；pause/play/step/ff、home/map/zoom/north、人物/树/建筑/笔刷、火/雨/雪/雷/火山/海啸/龙卷/治疗、鱼/木/矿等一眼可辨；扣分：16×16 偏小（非 ART-19 32×32）；quake（灰团）、meteor（红胶囊）、smite（灰红锤状）、temperature（红条）、resource（灰蓝块）、bless（星）、forest 需靠 tooltip；24px 浅底 27/45 对比 <3:1；明度层级 21/45 不足；缺生境/建筑/物种/角标类图标（88 个 placeholder 缺失） |
| "像成熟游戏"程度 | **6.5** | 640×360 `scene_mock` 整体读起来像一款 WorldBox 类 2D 上帝模拟（海+岛+沙滩+森林+岩+雪+树+龙/鲸/海怪/人形/鹿群+装饰，色彩协调、不糊不空洞）；但放大后：瓦片重复斑纹与噪声、生境硬切、生物偏小偏模板、无光照/阴影/过渡/天气/UI 叠加，**观感停留在"完成度不错的原型/占位+"阶段**，与星之海（强像素构图、动画演出、光影）或 WorldBox ProMax（活世界密度与过渡）差距明显 |
| **综合** | **6.9 / 10** | 其中：工程可复现/确定性 9.0、像素硬规格符合 8.0、实际观感 7.0、ART/V0-13 规格覆盖 5.5 |

### 3.2 亮点（值得保留）

1. 64 色板 + 统一 1px P02 描边 + ≤16 色/帧，整套资产"一套画风"的感觉成立；`preview_sheet.png` 一屏内排版专业，计数与 manifest 一致。
2. 大型/神话物种（red_dragon 64×48、bone_dragon、griffin、kraken、giant_whale、treeman、mammoth、stone_golem）轮廓与配色最好，是全包观感上限。
3. 图标"单连通域 + 1px 描边 + 统一圆角"的 UI kit 感强；24px 放大在深色 HUD 上绝大多数可辨。
4. 场景 mock 的生境层次与装饰密度已能传达"世界"的味道；`decor` 的树（橡/松/棕榈/秋/枯/雪）与花朵/蘑菇/矿石区分度好。
5. 特效 9 组语义清晰：explosion（火球 4+烟 4+余烬）、shockwave 扩散环、lightning 折线、splash 水珠→冠→环、smoke 8 帧灰阶都在水准线上。

### 3.3 可执行改进清单（问题 / 证据 / 改法 / 成本）

#### 视觉 P0（影响"能否称为达标观感/验收"）

- **V-P0-1 尸体帧"缩成小团"而非倒地遗骸**
  - 问题：dead 末帧把整只生物压到 36%，轮廓/辨识度丢失；corpse 事件帧（dead 末帧）读不出来是"尸体"。
  - 证据：F7：面积比 median 0.43、35/45 物种 <0.5；demon_lord 0.33（18×11）、mammoth 0.40（25×7）、zombie_walker 0.38（10×8）；creatures_contact 末列可见小点。
  - 改法：dead 动画改为 3 帧"踉跄→倒地（侧躺/仰躺剪影，宽度≥idle 的 80%、高度≈idle 的 50%）→ 贴地遗骸（保留主色/头/特征，加 1px 地面阴影/血渍可选）"，末帧不透明面积目标 ≥0.55×idle、bbox 短边 ≥8px；corpse 事件仍挂末帧。
  - 成本：**M**（改 `creatures.mjs` dead 绘制器 + 重跑校验，45 物种自动生效）。

- **V-P0-2 水体 6 类与瓦片周期斑纹/噪点**
  - 问题：deep_sea/ocean/shallow_sea/lake/river 颜色几乎相同（ΔE 2.6–2.9），主要靠水平亮线区分且亮线在 3×3 平铺中周期重复；草地/寒带瓦片有细碎噪点与周期点阵，scene mock 放大可见"棋盘/雪花"重复感。
  - 证据：E6 平均色表；`tiles_3x3_zoom3.png`（deep_sea/ocean/shallow_sea/meadow/volcanic 可见规律亮斑与重复裂纹）；`scene_mock_crop_*_2x.png` 草地与海面重复斑点。
  - 改法：① 水体按"亮度梯度 + 色相偏移 + 细节语法"三轴重排：deep_sea 更深更冷（L* −10，加暗涌斑）、ocean 中蓝、shallow_sea 提亮加浅底纹、lake 偏绿、river 加流向条纹、reef 保留珊瑚点/亮青；目标两两 ΔE ≥10，允许同 family 内跨 ramp ±2 档；② 瓦片亮斑/草簇改用 `hash(biome, variant, x, y)` 的非周期分布 + 每变体位移/旋转特征，去掉 tile 边缘固定相位；③ 草地向"大色块 3–5 层 + 稀疏 ≤2px 簇"降噪（边密度目标保持 0.20–0.32）。
  - 成本：**M**（`tiles.mjs` 重写水体/草地细节语法 + 重跑 + 3×3 目检）。

- **V-P0-3 四足/人形剪影同质**
  - 问题：10+ 四足共用同一骨架，9 人形同模板，远看难分物种；lion 像大狗、bear/boar 体块相近。
  - 证据：`creatures_zoom3_grass.png` 第 2–3 行；审校 P2-7。
  - 改法：为四足增加体型/轮廓参数：颈长（鹿/羊）、鬃毛轮廓（狮）、驼峰（野牛/骆驼）、獠牙/拱背（野猪）、耳长（兔/狐）、尾形（狐蓬尾/狼垂尾/鹿短尾）、角形（鹿/驯鹿分叉）；人形加头饰/武器/披风/驼背/身高差（goblin 矮壮、orc 宽肩獠牙、elf 高瘦金发、dwarf 矮宽胡须、skeleton 骨白细、zombie 前倾、vampire 高领披风、lich 王冠法杖、imp 犄角尾）；至少让每类有 1 个**只靠剪影**可分的特征。
  - 成本：**M**（`creatures.mjs` 11 原型绘制器的参数化扩展）。

#### 视觉 P1（达到"好"的观感）

- **V-P1-1 用双网格角块替换 scene mock 的硬切边界并修角块内缘细缝**：证据：scene mock 全硬切；审校 P2-7 角块 1px 内缘明暗叠加基瓦有细缝；改法：`scene.mjs` 在生境边界按 2×2 邻居计算 mask 叠加角块，角块内缘改为 1px 半透过渡/与基瓦同色描边（或外缘只做 1px 暗边、内缘去掉高光），并输出 3×3 拼接检查图；成本 **S–M**。
- **V-P1-2 补 141 blob + 24 高频过渡帧**（ART-08/T08）：证据 E3 390/581；改法：生成 3 套 47 blob（land/water/cliff）+ 高频 24（水岸泡沫/崖壁/雪线），命名与 manifest 登记；成本 **M**。
- **V-P1-3 主光比达标**：证据 F4 仅 71.1% 帧 >1.15；改法：对暗色/背面/尸体帧提高左上受光面（亮 1 档）与右下背光面（暗 1 档），目标 ≥95% 帧 >1.15；成本 **M**。
- **V-P1-4 图标语义与对比度**：证据 D8（浅底 27/45 <3:1、深底 6/45 <3:1）、D9（21/45 <5 级）、D10（2 个 bbox<8px）、视觉 quake/meteor/smite/temperature/resource 弱；改法：重绘这 5–8 个图标（quake=裂地+落石、meteor=火球+尾焰+落点、smite=闪电锤/光柱、temperature=温度计+色带、resource=矿+木+鱼组合或明确矿石堆、bless=光环/十字星、curse=骷髅/紫雾），每个图标保证 ≥5 级明度（含 P02 描边 + 2 亮阶 + 中阶 + 暗阶），24px 下轮廓与主色块清晰；浅底版本依赖描边对比（暗描边 + 亮主体）；成本 **M**。
- **V-P1-5 slime/树/僵尸运动幅度**：证据 F8（slime hurt 1.51、treeman idle 5.47/walk 6.84）；改法：slime hurt 改为明显压扁+飞溅粒子（变化 ≥6），树/石像用枝叶/碎石摆动而非整体位移，zombie 增加前倾摇晃；成本 **S**。
- **V-P1-6 loop seam 余量**：证据 C9 max 1.484 紧贴 1.5；改法：对 seam >1.2 的 90 组中的物种做首末帧姿态对齐（呼吸相位/尾巴相位归零），目标 max ≤1.2；成本 **S**。

#### 视觉 P2（锦上添花/接入后观感）

- **V-P2-1 季节/雪盖/水面动画瓦片**（ART-36/28）：4 阔叶×4 季 64 帧、草簇 2 套、水面 8 向×2 变体、熔岩 4、岸线泡沫/浅滩泡沫/结冰边缘；成本 **L**。
- **V-P2-2 生物变体与 T2 换色**（ART-35）：每 T0 物种 ≤6 变体、T2 模板+换色；成本 **M**。
- **V-P2-3 图标 32×32 正式化与 88 个缺失图标**（见 §4，fonts-ui 分支已有 39 个 32×32 UI 图标可复用）；成本 **M–L**。
- **V-P2-4 预览图升级**：scene mock 加 2–3 个时段/天气变体（用当前资产调色近似）、加"24px/48px/16px 三尺度对照条"、加双网格过渡示例；成本 **S**。
- **V-P2-5 装饰扩展**：芦苇/卵石/贝壳/珊瑚/藤蔓/墓碑/营地/农田等生境专属装饰（当前 21 类 26 帧，树 9 帧占 1/3）；成本 **M**。

---

## 4. 与 `impl-review-i6-real-assets-a1` 的 P1 对照

审校（`synthesis/qa/impl-review-i6-real-assets-a1.md`，2026-12-18）判 **有条件通过 8.0/10，P0×0 / P1×4 / P2×12**。本次复核 `i6-real-assets-a1-extra`（`01f73cb` = `9061d24` + merge `main` `53b5d43`；`git log main..HEAD` 仅这两个提交；`assets/art`、`tools/art`、`docs/I6_REAL_ASSETS_A1_REPORT.md` 与 `9061d24` 逐字节一致）→ **extra 任务在已提交状态 `01f73cb` 上没有修任何 P1，也没有改资产/工具/报告**，只是把 main 的 `content/creatures`（101）与 `wb_render::atlas`（`8b3d26e`）带进来，使真实覆盖缺口暴露并可被独立复测。**注**：本报告写作末段（23:56–23:59）观测到 `-extra` worktree 工作区出现**未提交**改动——`tools/art/lib/creatures.mjs`（+1087/−137）与未跟踪 `tools/art/_diag.mjs`、`_diag2.mjs`（mtime 23:56–23:59，应为并发 extra 任务正在编辑；生成物 `assets/art/atlas/creatures.png` 仍与 `9061d24` 逐字节一致）；本次验收口径固定为**已提交 `01f73cb` 的产物**，并发 task 的新提交产出需另跑一次 artqa 复验。

| 审校 P1 | 现状（本次独立复测） | 是否被 extra 处理 | 处理建议 |
|---|---|---|---|
| **P1-1 物种映射过时**：只对旧 45，main content 101 仅 15 覆盖、86 缺、`person` 无图 | **仍存在**：F11 content 101 仅 15/101（缺 86、85.15%），`person` 缺失，batch1 缺 34/41；manifest `species_pending: []`、README/报告仍写 43/45 与 "content batch1/2 不在 main"（过时） | 否（extra 只 merge main，校验器/测试/报告未改） | **需另派**：①（S）校验器 + `real_assets.rs` 同时扫 `content/creatures/**` 与旧目录，manifest 增 `content_creatures:{covered:15,missing:86,pending[]}`，更正报告 §7.2 / README；②（S）补 `person` 人形 base（16×24，idle4/walk/work，e/n/s）；③（L）86 物种增补/模板换色（优先 batch1 高频：person/ibex/marmot/vole/jerboa/lynx/fennec/croc/fish/salmon/shark/turtle/shrimp/crab/eel/heron/urchin/clam/octopus/moray/bat/blindfish/salamander/swallow/eagle/gull/falcon/dragon/cyclops/roc/vulture 等） |
| **P1-2 main 默认 `AtlasMeta::validate()` 失败（1763 GutterTooSmall）** | **仍存在**：B7/I9：顶层 `gutter=2`、无 `pages[].gutter`、terrain grid 实际间距 0；实测确认 `atlas.json` 未含 per-page gutter；`min_gutter=0` 语义 0 issue、packed 页最小间距均 2 | 否 | **合并前机械修复（S）**：`gen_assets.mjs` 输出顶层 `gutter:0` + `pages[].gutter`（terrain 0 / packed 2）并重生成；`real_assets.rs` 增 `AtlasMeta::from_json_str` + `validate().is_ok()`；JS 校验器已用 `pg.gutter ?? atlas.gutter`，回归验证 exit 0 |
| **P1-3 图标规格 16×16 非 32×32、ID `icon_spawn_brush_size` 不符、缺 88** | **仍存在**：D2/D3/B13/D11：45/45 16×16、≥2px 留白 32/45、placeholder 130 → present 42 / missing 88 / orphans 3（`icon_power_smite`、`icon_spawn_brush_size`、`icon_tool_erase`）；`icon_brush_size` 缺失 | 否。**交叉发现**：并行分支 `worktrees/i6-fonts-ui-assets` @ `b484d9e` 已有 **39 个 `ui_icon_*` 32×32 图标**（28×28 内容、2px 留白、1px `#2a1a12` 描边、5–16 色、二值 alpha、三哈希+24px 哈希唯一、`spec_alias` 映射到 `icon_speed_pause`/`icon_nav_*`/`icon_tool_*`/`icon_panel_*`/`icon_power_undo` 等），与 art 16×16 图标**语义重叠**（两套图标命名空间并存） | **需主进程裁决 + 另派**：①（S）`icon_spawn_brush_size`→`icon_brush_size`（validator 命名加 `brush`）；②（S–M）裁决图标真源：建议 `ui_icon_*` 32×32 作为**正式 UI 操作图标**（fonts-ui 分支，覆盖 pause/play/step/ff/settings/zoom/observer/layers/follow/locate/pin/undo/help/world 等），`assets/art` 的 `icon_*` 16×16 保留为 **LOD/小尺寸变体**或按 ART-19 升级到 32×32 并成为唯一真源（避免双真源与重复产图）；③（M）补齐剩余 88 个 placeholder（神力 40+、生境 26、建筑 10、图层 13、资源 2 等）并实现 ART-19 五道门（连通域/24px/16px 类别可分/色盲/对比度） |
| **P1-4 V0-13 人形与 T0 动画**：无 `person`、无 work/gather/build/eat/rest、walk 4 非 6、仅 e 向、无 fight/hit | **仍存在**：C3/C6/C10/F11：13 帧/种（idle4/walk4/hurt2/dead3）、仅 e 向、无 `person`、无 work/fight/gather/build/eat/rest、无 hit/impact 事件帧 | 否 | **需另派**：先做 V0 最小集（S–M）：`person` 16×24 idle4/walk6/work4 × e/n/s（w 翻转）+ `fight` 5 帧含 `hit@2` + `gather/build` 含 `impact`；再做 T0 全表（L，34–44 帧/种） |

**审校 P2 复核（本次顺带验证）**：P2-1 仍存在（README/报告 43/45、content 过时；E7 21/26 基色不一致）；P2-2 仍存在（6 页、利用率 12.06%–70.31%）；P2-4 `palette.ron` 无 ui/fx 段（本次未重测，审校已证；`i6-fonts-ui-assets` 有 `palette_ui.json`/`theme.ron` 可收口）；P2-7 美术打磨全部复现（F7/F8/F4/E6/图标弱项）；P2-8 复现（H3）；P2-10 复现（I3）；P2-11/12 交叉：`i6-fonts-ui-assets` 已提供 Fusion Pixel 12px（OFL）、Noto 子集、bitmap8 133 字形回退、32 个九宫格、theme.ron、UI 图标——字体/UI 真源应收口到 fonts-ui 分支，`assets/art/font.png`（94 ASCII）保留为调试/回退或移除，避免双字体真源；两分支需统一图集页数预算（art 6 页 + ui 102 帧 1024×128 → 逻辑页 ≤4 的压力更大）。

---

## 5. 验收建议（ART-T / ART-01…40 / V0-13）

### 5.1 ART-T01…T26 可标状态（基于本次独立实测；运行时/渲染类不在本资产包内）

| ART-T | 建议状态 | 依据 |
|---|---|---|
| T01 `palette_lint` | **PASS（附注）** | A1–A5：64 唯一、P60/P02、盘外色 0、59/64 被使用、单帧上限全过；工具名仍为 `validate_assets.mjs`（非 `palette_lint`，P2-3 口径） |
| T02 `atlas_pack_and_bounds` | **FAIL（默认口径）/ PASS（min_gutter=0）** | 无重叠、帧名唯一、anchor 合规、rotated/trimmed=false、packed gutter=2 全过；但默认 `AtlasMeta::validate()` 因 terrain grid + 顶层 gutter=2 报 1,763 个 issue（B7，修 P1-2 后转 PASS） |
| T03 `art_events_align_hit` | **NOT RUN / 缺口** | 无 `fight`/`hit` 帧，无运行时对齐测试 |
| T04 `gait_phase_from_distance` | **NOT RUN** | 运行时逻辑，资产包无 |
| T05 `anim_frame_counts_match_table` | **FAIL（部分）** | 现有 4 动画帧数与 A1 表一致（C2/C4），但无 `anim_map.ron`/`anim_sets.ron`，且与 T0 表（34–44 帧/种）差距大（C3） |
| T06 `icon_count_equals_registry` | **FAIL** | 42/130 present、88 缺、3 孤儿（D11） |
| T07 `icon_unique_rgba_silhouette_24px` | **部分 PASS** | 三哈希两两不同、连通域=1、alpha 二值、≤16 色、描边 1.0 全过；FAIL：非 32×32、≥2px 留白仅 32/45、无 16px 类别可分门（D2/D3/D5） |
| T08 `transitions_cover_biome_pairs` | **FAIL** | 390/581（缺 141 blob + 24 高频）；26×16 角块 bit 位序 390/390 PASS（E2/E3） |
| T09 `species_art_validate` | **NOT RUN / FAIL** | 无 `species_art.ron`/`species.ron` 双向覆盖；content 101 仅 15 覆盖（F11） |
| T10 `screenshot_matrix` | **NOT RUN** | 无 72 张矩阵/基线/MAD（I6） |
| T11 `tag_whitelist_and_coverage` | **FAIL** | 无 `anim_map.ron`；T0 tag 缺 fight/gather/build/eat/rest（C3） |
| T12 `duration_bounds` | **PASS** | 全部 ∈[40,300]ms；idle 250ms(4fps)、walk 100ms(10fps)、hurt 50、dead 80/100/120（C4） |
| T13 `event_frames_exist` | **部分 PASS** | walk 2×footstep@0,2、hurt@0、dead 末帧 corpse 45/45 PASS（C5）；无 fight/hit、无 gather/build impact（C6） |
| T14 `foot_anchor_drift` | **PASS** | 180 组脚线极差 max=1px；anchor 全帧同像素/∈画布/≥内容顶（C7/C8） |
| T15 `loop_seam` | **PASS（余量薄）** | 90 组 max ratio 1.484 ≤1.5（C9）；建议降到 ≤1.2 |
| T16 `no_vertical_flip_no_rotation` | **部分 PASS** | rotated=false、无 w 帧 PASS；仅 e 向缺 n/s（C1/C10） |
| T17 `frame_naming_regex` | **PASS** | 1,290 帧命名 0 违规（C1） |
| T18 `registry_bidirectional_coverage` | **FAIL** | 图标 42/130、物种 15/101、3 孤儿（D11/F11） |
| T19 `atlas_budget_and_utilization` | **部分 PASS / 口径 FAIL** | 预算 6.375 MiB ≤16 MiB PASS、POT、≤4 MiB、source_hash==lock PASS；利用率 6 页全 <75%（terrain 12.06%）、页数 6>4（B4/B8/B9/B11） |
| T20 `license_compliance_and_credits` | **PASS（附注）** | 纯原创、无第三方、无商业素材、无 AI；H3 sha 列语义与 H4 NOTICES 为 WARN |
| T21 `ai_registration_and_ratio` | **PASS** | AI 直接像素 0%，全部帧 ai_assisted=false（H2） |
| T22 `icon_contrast_and_colorblind` | **NOT RUN / 部分** | 对比度代理：深底 6/45 <3:1、浅底 27/45 <3:1；无 CVD 模拟；无 species/biome/build/badge 类图标（D8/D12） |
| T23 `density_and_detail_metrics` | **部分 PASS / WARN** | 接缝 PASS；边密度 94/104、色数 102/104 在范围内；基瓦不透明率 100% 与 ART-38 55–85% 口径冲突需裁决；变体 ≥4、装饰 ≥8（21 类）PASS（E4/E5/G1） |
| T24 `light_direction_and_night_emissive` | **部分 / NOT RUN** | 生物 TL/BR >1.15 仅 71.1%（F4）；图标明度 21/45 不足（D9）；无夜景发光/光照测试（I4） |
| T25 `variant_whitelist_and_determinism` | **部分** | 生成器确定性重生成 24 文件逐字节一致（本次实测）；无 `variants[]` 声明/换色模板（I8） |
| T26 `display_clock_determinism` | **NOT RUN** | 无天气视觉/fx_check/120 帧截图（I5/I6/I7） |

### 5.2 ART-01…ART-40 摘要对照（仅列与本次资产直接相关项）

- **部分达标**：ART-01（16px/格、人形 16×24、生物尺寸表基本对；缺幼童/老人）、ART-03（64 色板/闭合/P60/P02 全对；`palette.ron` 仅 world 段无 ui/fx）、ART-04（描边/色数/明度达标；主光比 71%、图标明度 21/45 不足）、ART-05（10fps/时长对；缺 fight/work 等）、ART-07（≤64×48 与龙 64×48 对；kraken/roc/神祇尺寸未达）、ART-08（角块 390/581）、ART-09（预算对；利用率/页数不达）、ART-16（anchor/rotated/trim 对；方向仅 e）、ART-17（现有事件对；缺 hit/impact）、ART-18（脚线 ≤1px 对；缺距离驱动运行时）、ART-21（AI 0% 对）、ART-24（M 指标部分由本脚本覆盖，`art_report.html` 未做）。
- **未达标/缺口**：ART-02/10/11/12/13（相机/光照/四时段/天气/灾害视觉不在资产包或未接）、ART-06（T0–T3 仅 13 帧/种）、ART-14（PF/fx_check 无）、ART-15（72 张回归未做）、ART-19（图标 16×16/32×32、88 缺、三语法/色盲门）、ART-20（主干 PASS，NOTICES 可补）、ART-22（工具链命名/页名与 25 章差异：无独立 `pack_atlas`/`artqa`/`check_art`、`make art-check`）、ART-23（缩放运行时）、ART-25（观感定位：低像素密度+高内容量+强轮廓初步成立，统一光照/粒子/后期未接）、ART-26/27（渲染采样/后处理不在资产包）、ART-28（装饰/风摆缺）、ART-29（树 32×48 对；建筑/船/桥未做）、ART-30（字体由 `i6-fonts-ui-assets` 覆盖；art 仅 8×8 ASCII）、ART-31（图标三语法/色盲缺）、ART-32（小地图派生缺）、ART-33（进展描述）、ART-34（anim_map/白名单缺）、ART-35（变体缺）、ART-36（季节帧缺）、ART-37（窗口/分辨率运行时）、ART-38（密度口径冲突）、ART-39（UI 主题在 fonts-ui 分支）、ART-40（画质档/降级运行时）。

### 5.3 V0-13 验收建议

**V0-13 现状判定：不通过（Partial）**。V0-13 要求"真实美术接入截图 + 人形 16×24 idle4/walk6/work4 e/n/s + 工具栏图标 ≥12 个 24px 可辨 + 图标 32×32 网格 28×28 内容 2px 留白 1px 描边 ≤16 色"。当前：① `wb_app` 未接真实图集（I3）；② 无 `person` 与 work/walk6/n/s（P1-4）；③ 图标 16×16 非 32×32（P1-3），但 `i6-fonts-ui-assets` 分支已有 39 个 32×32 `ui_icon_*` 可满足"工具栏图标 32×32/24px 可辨"部分，需合并裁决；④ 真实像素资产包本体（瓦片 104、生物 585 帧、装饰 26、图标 45、fx 46、字体 94、6 页图集）**可作为 V0 真实美术数据源**（`wb_render::atlas` 解析通过，min_gutter=0 0 issue，P1-2 修复后默认 validate 可过）。

**可标 PASS 的子项**：调色板/alpha/描边/接缝/命名/帧时长/现有事件/脚线/锚点/循环/哈希 lock/确定性/许可/AI（详见 §2.2、§5.1）。**不可标 PASS**：V0-13 整行、ART-19、ART-09 利用率、ART-T06/T08/T10/T11/T18/T22/T26。

---

## 6. 结论与优先动作

### 6.1 结论

- **可接受性**：**有条件接受（MVP 级）**。作为 `i6-real-assets-a1` 的第一批真实原创像素资产，其工程化质量（零依赖确定性生成、逐帧哈希锁、独立重算一致、A1 自身校验 0 err/0 warn、包体 331 KB/6.375 MiB）与像素硬规格（色板/alpha/描边/无缝/锚点/脚线/事件/许可）**扎实可靠**，足以作为 `wb_render::atlas`/`terrain` 的真实数据源与后续美术的基底。
- **不可接受为"完整/达标"**：相对 `GAME_DEV_REQUIREMENTS` ART-01…40、V0-13 与"一流像素游戏观感"，当前仍缺大量内容与接线（86 物种、88 图标、191 过渡帧、T0 动画/方向、天气/光照/fx/截图矩阵、wb_app 接线），且视觉上停留在"完成度不错的原型+"（综合 6.9/10）。
- **与审校关系**：本报告独立复现审校全部 4 个 P1；`-extra` 分支未做任何修复；新增独立证据：图标注册表 130 需 42 有/88 缺/3 孤儿（与审校 42/45 口径吻合）、manifest 基色 21/26 与引擎不一致、水体 ΔE 2.6–2.9、尸体 35/45 <0.5、主光比 71.1%、loop seam 1.484 贴线、`i6-fonts-ui-assets` 已有 39 个 32×32 正式规格 UI 图标可复用。

### 6.2 优先动作（建议主进程裁决/派发）

1. **合并前（S，<15 分钟）**：落 P1-2 机械修复——`gen_assets.mjs` 顶层 `gutter:0` + `pages[].gutter`（terrain 0 / packed 2）重生成；`real_assets.rs` 补 `AtlasMeta::validate().is_ok()`；同步 `atlas.ron`（main `to_ron()` 字节一致复验）；顺手改 `icon_spawn_brush_size`→`icon_brush_size`、更新 README/报告过时口径（43/45→42/45、content 101 在 main）。
2. **合并后立即派发（S–M）**：`wb_app` 接真实图集 + 首张真实美术截图（I3/V0-13 截图）；`person` 人形 base（idle4/walk6/work4 e/n/s）；校验器/测试纳入 `content/creatures` 101 并输出 `content_creatures:{covered:15,missing:86,pending[]}`；`SOURCES.csv` sha256 改资产字节清单 + 空 NOTICES/CREDITS 注明。
3. **美术打磨第一批（M）**：V-P0-1 尸体倒地遗骸、V-P0-2 水体区分/瓦片去周期斑纹、V-P0-3 四足/人形剪影差异化；随后 V-P1-1 场景使用双网格角块 + 角块内缘细缝、V-P1-3 主光比、V-P1-4 图标弱语义/对比。
4. **图标收口（S–M）**：主进程裁决 `ui_icon_*`（fonts-ui 32×32 正式）与 `icon_*`（art 16×16 LOD/全量）的单一真源与命名空间，统一 ART-19 五道门并补 88 个 placeholder。
5. **内容与管线 follow-up（L）**：86 物种精灵（T2 模板+换色优先）、T0 动画表与事件帧（fight/hit、gather·build/impact、eat/rest、n/s）、双网格 141 blob+24 高频、PF/fx_check 与 13 天气视觉、自动法线/单 pass 光照、72 张截图矩阵与 `art-accept`。
6. **口径裁决（S）**：ART-38 瓦片不透明率 55–85% 与基瓦 100% 不透明的冲突；ART-09 利用率 ≥75% 与 terrain 1024² 网格预留/6 页 vs 4 逻辑页的口径；`atlas.json` 扩展字段与 `AtlasMeta::to_json()` 往返丢弃的文档说明。

---

## 7. 复现与交付物

| 产物 | 路径 |
|---|---|
| 独立 artqa 脚本（零依赖） | `E:\新worldbox项目调查\参考项目\prototype\artqa-pipeline\tools\artqa\check_real_assets.mjs` |
| 检查结果 JSON（84 项 + 指标） | `E:\新worldbox项目调查\参考项目\synthesis\qa\artqa-real-assets-r1.json` |
| 本报告 / 摘要 | `E:\新worldbox项目调查\参考项目\synthesis\qa\artqa-real-assets-r1.md` / `-SUMMARY.md` |
| 放大审看图 | `E:\新worldbox项目调查\参考项目\prototype\artqa-pipeline\out\realqa\*.png`（7 张） |
| INBOX | `synthesis/blueprint/INBOX.md` 追加 1 条 |

复现命令见 §1.1；退出码仅用于 IO/用法错误（2），PASS/FAIL 均写入 JSON。对照的 game worktree（只读）：`i6-real-assets-a1` @ `9061d24`、`i6-real-assets-a1-extra` @ `01f73cb`；交叉参考 `i6-fonts-ui-assets` @ `b484d9e`；`main` 验收时 @ `96a9a4a`。
