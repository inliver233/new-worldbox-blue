# 实现审校：真实像素美术资产 MVP（`i6-real-assets-a1` @ `9061d24`）

> 审校类型：独立只读审校（不合并、不改分支源码、不碰 git 写）｜审校日期：2026-12-17/18
> 对象：`E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1`（分支 `feat/i6-real-assets-a1` @ `9061d24`，父 `5bc164b`，merge-base `5bc164b`）
> 对照基线：`E:/新worldbox项目调查/game` main 审校时已推进至 `53b5d43`（含 `8b3d26e merge(I5): wb_render::atlas`、`46f4fda content batch1+batch2 101 物种`）
> 对照文档：`GAME_DEV_REQUIREMENTS.md` §3 ART-01…40 / ART-33 / T-next-13、`V0_PLAYABLE_SLICE.md` V0-13 行与 §5.4、`CONTENT_BESTIARY_EXPANDED.md`、`docs/I6_REAL_ASSETS_A1_REPORT.md`、`assets/art/README.md`
> 结论：**有条件通过（Conditional Pass）— 8.0/10 — P0×0 / P1×4 / P2×12 — 可合并（先做 P1-2 机械修复与 P1-1 口径更正；P1-3/P1-4 立 follow-up 任务）**

---

## 0. 一句话结论

这是一套**工程化程度很高、可复现、可被真解析器消费**的程序化原创像素资产 MVP：1,290 帧 / 6 张 POT 图集页 / 64 色板 / 45 物种 585 帧 / 45 图标 / 9 组 46 帧特效 / 94 ASCII 字形，全部由零依赖 Node 生成器确定性产出，重跑逐字节一致；`validate_assets.mjs` 12 组检查 0 err/0 warn；`real_assets.rs` 5/5；我另用 **main 已合入的 `wb_render::atlas`（`8b3d26e`）真解析器**复验：解析 6 页 1,290 帧、`to_json` 往返相等、`atlas.ron` 与 `to_ron()` 字节一致、`min_gutter=0` 0 issue。视觉上**像游戏而非色块占位**（有辨识度、色板协调、不糊不空洞），但离“一流像素游戏观感”仍有差距（四足共用骨架、dead 末帧压成小点、瓦片噪点/水色区分弱、角块叠层细缝）。主要问题集中在**规格口径**而非工程质量：① 物种映射只对旧 `crates/wb_data/data/creatures`(45)，而 main 实际内容为 `content/creatures`(101)，仅 15 重合、86 缺精灵、`person` 无图；② main 默认 `AtlasMeta::validate()` 对 terrain 网格页报 1,763 个 `GutterTooSmall`（顶层 `gutter:2` 所致，改 `gutter:0`+页级 `gutter:2` 即可 0 issue，已实测）；③ 图标 16×16 未达 V0-13/ART-19 的 32×32/28×28+2px 留白规格，且 `icon_spawn_brush_size` 与 main 规范 ID `icon_brush_size` 不符；④ 人形 base（`person`、work、walk6、三向）未达 V0-13。均不阻塞构建，建议按 P1 条件合入。

---

## 1. 审校范围与方法（全部实测）

分支改动：41 文件 / +96,469 行（`assets/art/**` 生成物 + `tools/art/**` 生成器/校验器 + `crates/wb_render/tests/real_assets.rs` 308 行 + `docs/I6_REAL_ASSETS_A1_REPORT.md` 230 行 + `assets/art/README.md` 88 行）；**不改任何 crate 源码、`Cargo.lock` 未变**。

| 项 | 实测命令/方式 | 结果 |
|---|---|---|
| 校验器 | `node tools/art/validate_assets.mjs` | **PASS 0 err / 0 warn**，exit 0（12 组检查） |
| 可复现性 | `node tools/art/gen_assets.mjs --out E:/rust/review-art-out` 后逐文件 sha256 对比 `assets/art/**` | **全部生成物逐字节一致**（22 个生成文件 0 DIFF；仅手写 `README.md` 与校验器写的 `reports/validation_report.*` 不在生成范围） |
| 集成测试 | `cargo test -p wb_render --test real_assets --locked`（`CARGO_TARGET_DIR=E:\rust\target-review-assets`） | **5 passed / 0 failed** |
| 既有测试/格式 | `cargo fmt --check`；`cargo test -p wb_render --locked` | fmt OK；wb_render 全测试通过（含 doctest） |
| 真解析器（i5 原提交 `6661e8a`） | 临时 detached worktree 编 `wb_render`，测试读 `atlas.json` 调 `AtlasMeta::from_json_str` | 解析 OK：`pages=6 frames=1290 gutter=2 border=2 algo=shelf`；`min_gutter=0` → **0 issue**；`to_json` 往返相等 |
| 真解析器（**main 已合 `8b3d26e`**） | 临时 detached worktree @ main，测试同上 + `validate()` + `to_ron()` + `SpriteRegistry`/`IconId`/`IconRegistry` | 解析 OK；`to_json` 往返相等；`atlas.ron` 与 `AtlasMeta::to_ron()` **字节一致**（417,425 B，`diff` 空）；`SpriteRegistry` 1,290 帧/45 组；`IconId::parse` 45/45；`validate()` → **Err(1763)**（见 P1-2）；`min_gutter=0` → 0 issue |
| 调色板 | 脚本比对 `palette.json`/`palette.ron`/`palette.gpl`/`palette.png` 与 `wb_render::palette::PALETTE` | 64 色两两唯一、逐项一致、P60=`#ff3b30`、P02=`#2a1a12`；ron 64 hex 顺序一致；gpl 64 行 |
| 双网格角块 | 自写脚本读 `terrain.png` 检查 390 个角块四象限不透明覆盖与 mask 位序 | 390/390 符合（NW/NE/SE/SW = 1/2/4/8；mask 01 仅 NW 56 px、mask 15 全 256 px 不透明）；另自拼 16×12 双网格场景目检（见 §3.4） |
| 物种映射 | 脚本对比 `content/creatures/**`(101) 与 `crates/wb_data/data/creatures/*.ron`(45) 及 `manifest.species_map` | 旧目录 45/45；**main 内容包 101 中仅 15 重合、86 缺**；`person` 无精灵（见 P1-1） |
| 帧变化量 | 脚本统计 idle/walk/hurt/dead 帧间像素差 | goblin idle 95 / walk 89 / hurt 93；wolf walk 106；red_dragon walk 732；slime hurt0-1 仅 6 px（见 P2-7） |
| 视觉审看 | Read 实际查看 `preview_sheet.png`、`preview/scene_mock_640x360.png`、`creatures_contact.png`、`tiles_contact.png`、`icons_contact.png`、`fx_contact.png`、`decor_contact.png`、`ascii_preview.txt`，另自生成 4× 放大生物条带与双网格拼图 | 见 §3 |
| 体积/预算 | 统计 14 张 PNG 字节与 RGBA8 纹素内存 | 14 PNG 共 331,573 B；6 图集页 75,517 B；RGBA8 合计 6,684,672 B = **6.375 MiB**（low 预算 16 MiB） |
| 许可 | 读 `licenses/SOURCES.csv`、`CREDITS.csv`、`manifest.license`、`ai_assisted` | 原创声明、无第三方、`ai_assisted:false`、AI 直接像素 0 |

> 只读说明：审校期间未改分支源码；临时 worktree `review-i5-atlas-parse`/`review-main-atlas-parse` 与 `E:/rust/review-art-out*` 已清理；`i6-real-assets-a1` worktree 复核后 `git status --short` 为空。共享 `CARGO_TARGET_DIR` 在不同 worktree 间存在 rlib 覆盖假象，故主基线复验改用隔离目录 `E:\rust\target-review-assets-main`。

---

## 2. 规范符合性（ART / V0-13 对照）

### 2.1 尺寸 / 帧数 / 结构

| 要求 | 规格 | 实测 | 判定 |
|---|---|---|---|
| 16 px/格、640×360 虚拟画布 | ART-01/02 | 16×16 瓦片；scene mock 640×360 | PASS |
| 地形基瓦 | ART-08：基瓦 104、每生境 ≥4 变体 | 26 生境 × 4 变体 = 104，`frame = biome*4+variant`，`TerrainArt::default_t0()`（64 列/16px/1024²/detail 0）对齐 | PASS |
| 生境 id 顺序 | 与 `wb_render::tiles::BIOME_BASE_COLORS` | 26 名称顺序逐项一致（deep_sea…alpine）；**但 manifest `base_color` 与引擎占位基色多处不同**（ocean/tundra/pine/swamp/badlands/wasteland 等），仅顺序一致（P2-1） | PASS（附注） |
| 双网格过渡 | ART-08 ≈581 帧（26×16=416 角块+141 blob+24 高频）；任务书 390 角块 | 390 角块（26×15，mask 00 透明省略），象限位序实测正确；无 47-blob/高频/水面动画 | PARTIAL（任务书范围达成；ART-08 全量 open） |
| 装饰 | ≥12 类（V0-13 树/岩/矿） | 21 类 26 帧（树 32×48 ×9、小装饰 16×16 ×17；含 rock_small/large/ore） | PASS |
| 生物 | 45 物种 × 13 帧；≤64×48；人形 16×24 | 45 物种 585 帧；画布 16×16…64×48（红龙/骨龙 64×48、海怪 48×40、巨鲸 48×24、猛犸 32×24、人形 16×24） | PASS（映射对象问题见 P1-1） |
| 图标 | V0-13：32×32 网格 / 28×28 内容 / 2px 四边透明 / 1px `#2a1a12` / ≤16 色；任务书 16×16 | 45 个 **16×16**（12×12 内容+1px 描边+1px 透明），≤16 色、轮廓哈希两两不同；无 24px 可辨/连通域/色盲门 | **不符 V0-13（P1-3）** |
| 特效 | ≥6 组、每组 4–8 帧、16/32 | 9 组 46 帧（smoke8/fire4/raindrop4/splash4/sparkle4/shockwave6/explosion8/heal4/lightning4），16/32 方帧 | PASS |
| 字体 | 中文字体属 fonts 任务；本包 8×8 ASCII 94 字形 | 33..126 共 94 帧、5×8 体、步进 6、单色 P08、空格隐式；`ascii_preview.txt` 可读 | PASS（范围外中文 open） |
| 事件帧 | ART-17：walk 2×footstep；hurt 有 hurt；dead 末帧 corpse；事件词表对齐 `AnimEventKind` | walk `[[0,footstep],[2,footstep]]`；hurt `[[0,hurt]]`；dead `[[0,death],[2,corpse]]`（80/100/120 ms，corpse 在末帧 index2）；`from_tag` 实测 4 种全部合法；无 fight/hit | PASS（A1 范围；fight 等 open） |
| 帧率/时长 | ART-05：默认 10 fps/100 ms；idle 4–6 fps、walk 6–8/8–12 fps；40–300 ms | idle 4×250 ms（4 fps）；walk 4×100 ms（10 fps）；hurt 2×50 ms；dead 80/100/120 ms | PASS |
| 锚点/脚点 | ART-16/18：anchor ∈ canvas、anchor.y ≥ 内容顶、脚线漂移 ≤1 px、dir ∈ {e,n,s} | 校验器 0 error/0 warn：全部生物/装饰带 anchor、同动画恒定、脚线漂移 ≤1 px、仅 e 向（w 不落盘）；装饰树 [16,46]、小装饰 [8,14] | PASS（仅 e 向，n/s open） |
| 调色板 | ART-03/04：64 色唯一、P60 `#ff3b30`、不透明像素 100% ∈ P01–P64、描边 P02、单帧色数上限（瓦片 8/生物 16/装饰 16/图标 16/特效 16） | 全部由校验器读回 PNG 逐像素验证 0 err/0 warn；透明 RGB=0、alpha∈{0,255}；描边率阈值仅 warn（0 warn 表示均 ≥0.9） | PASS（明度/主光比未检，P2-5） |
| 许可 | ART-20/21：原创/无商业素材/无 AI 像素/CREDITS | `SOURCES.csv`/`CREDITS.csv` 声明原创程序化、无第三方、`ai_assisted:false`；无外部下载；无 `THIRD_PARTY_NOTICES.txt`/`LICENSES/`（纯原创可免） | PASS（附注 P2-8） |

### 2.2 物种映射（逐一核对）

- 分支 `manifest.species_map`：45 条，全部 `has_sprite:true`、`species_pending:[]`、`sprite_ids_without_content:[]`，来源均为 `crates/wb_data/data/creatures/*.ron`（legacy 样例数据 53 文件 = 8 模板 + 45 非模板）。
- 这 45 个 id 与旧目录 45 个非模板物种**逐一吻合**（9 humanoid / 13 beast / 2 bird / 1 insect / 6 aquatic / 14 mythic），`real_assets.rs` 与 `validate_assets.mjs` 均实测通过。
- **但 main 当前实际内容包是 `content/creatures/{batch1(41),batch2(60)}` = 101 物种**（`46f4fda` 已合，`wb_data` 实测 101/101 加载、163 concrete）。交集仅 15：`deer, hare, sheep, bison, reindeer, kraken, roc, unicorn, griffin, lich, fire_elemental, water_elemental, mammoth, imp, demon_lord`。**86 个内容物种无精灵**；`content/creatures/batch1/41_person.ron`（V0 人形 base 的 `person`）在 art 包中**无 `person` 精灵**（人形仅 goblin_scout/orc_grunt/dwarf_iron/elf_wood/skeleton_warrior/zombie_walker/feral_vampire/lich/imp，其中仅 lich/imp 在 101 内容内）。
- 报告 §7.2 称 “`feat/i6-content` / `feat/content-batch2` 的 `content/creatures/batch1..2`（约 76 个物种）不在 `main`” —— **已过时**（`46f4fda` 早于审校时 main，且早于本分支合并目标）。

### 2.3 双网格与主地形瓦片

- 位序与文档一致：bit0=NW(1)、bit1=NE(2)、bit2=SE(4)、bit3=SW(8)；mask 00 不落盘；mask 15 全不透明。
- 网格索引 `104 + biome*15 + (mask-1)` 与 `tile_<biome>_corner_NN` 实测与 manifest 一致；`TerrainArt::default_t0().tile_ref(biome, variant).frame = biome*4+variant` 对齐（main `tiles.rs:326-353`）。
- 角块为「目标生境覆盖层」：非透明像素只落在 mask 指定象限（8×8 圆角块，56–64 px/象限），其余透明，可叠在邻居基瓦上（自拼场景验证通过）。
- 无“alt 瓦片”独立规则文件；主地形即 4 变体基瓦 + 角块覆盖层。角块内侧 1px 明暗边在叠加到同生境基瓦上时会产生可见细缝（P2-7，视觉项）。

---

## 3. 实际质量（视觉审看记录）

**审看方式**：Read 直接查看 7 张预览 PNG + `ascii_preview.txt`；另用 `tools/art/lib/png.mjs` 自生成 4× 放大条带（goblin_scout / wolf_grey / red_dragon / deer 全 13 帧）与 16×12 双网格拼图。

### 3.1 总览（`preview_sheet.png`）
- 排版完整：色板、26×4 瓦片、角块样例、装饰、45 图标、45 生物 idle0、FX 条带、ASCII 字体样本一屏可见；顶部计数 1290 帧等与 manifest 一致。
- 色板协调：整体偏暖土色 + 蓝绿水体 + 红色警示，明度层次合理，无刺眼撞色。

### 3.2 地形（`tiles_contact.png` + 自拼场景）
- 26 行基瓦每行 4 变体：水面（deep_sea/ocean/shallow_sea/reef/lake/river）为深蓝/青绿带波纹短划，陆地为绿/黄/棕/灰/白带草簇、沙纹、裂纹、岩棱；火山（volcanic）黑岩+橙红熔岩裂纹辨识度高；雪峰/冰盖/苔原/沙漠/海滩/沼泽/湿地可区分。**非纯色块**，有纹理与明暗。
- 弱项：① 瓦片噪点偏密，4 变体差异主要靠相位，远看略显“花”；② deep_sea / ocean / lake / river 四类水色接近（#1b4f6e/#2a6a8e 等），靠波纹与少量点缀区分，低缩放可辨性一般；③ 部分生境（pine/boreal/temperate_forest/rainforest/meadow 与 savanna/badlands）同色系靠细节区分，符合 64 色限制但辨识度中等。

### 3.3 生物（`creatures_contact.png` + 4× 放大条带）
- 45 物种 × 13 帧排布清晰（idle4 | walk4 | hurt2 | dead3）。人形 9 种靠肤色/衣着/头饰/发色区分（哥布林绿皮、兽人壮硕带武器、矮人棕须、精灵金发、骷髅白、僵尸灰绿、吸血鬼红黑、巫妖紫金、小恶魔红）；四足 10+ 种靠配色/角/鬃/体型区分（狼灰、狐红白、狮棕鬃、鹿角、驯鹿角、野猪獠牙、野牛驼背、熊棕、兔小）；猛犸、鳄鱼、蛇、鹰、鹏、蜂群、鱼群、鲨、鲸、水元素、海怪、独角兽、精灵、史莱姆、火元素、蒸汽云、石像鬼、树人、狮鹫、红龙/骨龙、魔王、太阳神均有可辨轮廓。红龙/骨龙/海怪/巨鲸/树人/石像鬼观感最好。
- 动画：4× 放大可见 walk 四肢交替/翼拍/尾摆/蛇形/史莱姆压扁/蜂群错相；idle 有呼吸起伏与摆尾；hurt 后仰闭眼；dead 逐帧压扁（62%→36%）。
- 弱项（P2-7）：① 四足类共享同一骨架剪影，远看同族感强；② dead 末帧缩到 36% 成 6–10 px 小点，corpse 辨识度低（更像“缩小消失”而非倒地遗骸）；③ 元素类/魔王/太阳神轮廓概括（报告 §7.7 自认）；④ slime hurt0-1 仅 6 px 变化，hurt 表现偏弱。

### 3.4 图标 / 特效 / 装饰 / 字体 / 场景
- 图标（`icons_contact.png` 2×）：45 个 16×16 均可辨出基本语义：pause/play/step/ff、home/地图/缩放/罗盘、观察/聚落/政体/世界/帮助/设置、图层/温度/资源、工具（放大镜/跟随/定位/图层/擦除）、生成（人/兽/树/建筑/笔刷）、神力（火/雨/雪/雷/震/陨/火山/海啸/龙卷/星/诅咒/治疗/惩击/森林）、资源（矿/木/鱼）。弱项：quake（灰团）、meteor（红胶囊）、smite（灰黄锤?）、temperature（红绿条）、resource（灰蓝块）在 16 px 下语义偏弱；个别图标需靠 tooltip 才明确。≤16 色与 1px P02 描边达标。
- 特效（`fx_contact.png`）：smoke 8 帧灰烟团、fire 4 帧火苗+火星、raindrop 4 帧雨丝、splash 4 帧水珠→冠→环→散、sparkle 4、shockwave 6 扩散环、explosion 8（4 火球+4 烟+余烬）、heal 4 绿十字上浮、lightning 4 折线；循环/一次性语义清晰，观感良好。
- 装饰（`decor_contact.png`）：橡树/松树/棕榈/秋叶/枯树/雪松、灌木/花 4 色/草簇/芦苇/大小石/矿/蘑菇/仙人掌/树桩/原木，1px 描边+透明边，辨识度好。
- 字体（`ascii_preview.txt` + 预览）：大小写/数字/标点齐全、可读、步进 6 px。
- 场景 mock（`scene_mock_640x360.png`）：640×360 真实瓦片拼合海洋+岛屿+沙滩+森林+岩石+雪地+树木+生物（含龙、鲸、海怪、人形、鹿群等）+装饰，**读起来像一款 WorldBox 类游戏的画面**；弱项：生境边界为硬切（mock 未用双网格角块）、瓦片变化率导致局部“棋盘感”、生物在 16px/格下很小（符合规格）。
- 双网格自拼测试（16×12，草甸岛叠在海洋上，角块居中于网格顶点）：边界圆角正确、过渡自然；**角块 1px 内缘高光/阴影在叠加到同生境基瓦处形成细线**（岛内可见几条横/竖 1px 亮暗线）。

**美术质量一句话**：可辨认、有辨识度、色板协调、不糊不空洞、场景 mock 像游戏；但尚未到“一流像素游戏观感”（剪影多样性、尸体表现、瓦片降噪、角块接缝需人工打磨）。

---

## 4. 校验与测试有效性

### 4.1 `tools/art/validate_assets.mjs`（685 行，12 组检查）
覆盖扎实：调色板 64 色/唯一/P60/P02/与 `wb_render::palette::PALETTE` 逐项一致/gpl/png/ron；PNG 解码+尺寸+POT+≤4 MiB；帧名唯一/越界/重叠/gutter（packed 页两两间距 ≥2）/grid 16px 对齐/rotated/trimmed/spriteSourceSize/sourceSize/dir≠w/duration∈[40,300]；逐像素 alpha 二值、透明 RGB=0、色板闭合、分类型色数上限、非空、非瓦片/字体 1px 透明边、覆盖率 ≤92%、描边率（warn）、基瓦 100% 不透明+接缝比 ≤1.5；全图集像素帧唯一+图标轮廓唯一；命名正则；地形 26×4 与 390 角块网格位置；生物动画集/帧数/时长/loop/事件帧范围/事件一致性/anchor/脚线漂移 ≤1px/调色板漂移/循环 pop(warn)；物种映射；装饰/图标/特效/字体覆盖；manifest 计数/sha256/source_hash/ai_assisted。

**假阳性/盲区**：
1. 物种映射只扫 `crates/wb_data/data/creatures`（旧 45），不扫 `content/creatures`（main 实际 101）→ 对 P1-1 完全无感，输出“45/45 mapped”给人全量覆盖假象。
2. 地形生境顺序只对照 manifest 自带的 `biome_order`，不与 `wb_render::tiles::BIOME_BASE_COLORS`/`BIOME_COUNT` 对账；manifest 改名/换序不会被发现（我人工核对当前一致）。
3. 事件 kind 只检查必需字面量（footstep/hurt/death/corpse）与范围，不按 `AnimEventKind::from_tag` 白名单；多出未知 kind 不会报错。
4. 描边率 <0.9 仅 warn（当前 0 warn，但未来可静默退化）；无明度级数/极差、左上主光亮度比（ART-04 M-01/03/04/05）、无 24px 可辨/连通域/16px 类别可分/色盲/对比度（ART-19/24/31）——报告 §4 已承认 Q8/Q9 未纳入。
5. `CRE-PALDRIFT` 中有一行无效循环（`for (const hx of an.hexes) if (!baseSet.has(hx)) foreign += 0;`），无功能影响但属死代码。
6. `CRE-LOOPSEAM` 仅 warn；当前 0 warn。
7. 不校验 `art.lock.json` 与 `atlas.json` 一致性（我另行脚本核对 1,290 帧 hash 全等）。
8. 不校验 `palette.ron` 内容（仅 `Palette(` 与 `#ff3b30` 子串；我另行核对 64 hex 顺序一致）。

### 4.2 `crates/wb_render/tests/real_assets.rs`（308 行，5 测试，std-only）
- 覆盖：`palette.json` vs `wb_render::palette::PALETTE`（含 P60/P02/唯一性）；6 页 PNG 头/IHDR 与 `atlas.json` 页元数据（POT、≤2048、≤4 MiB、6 页名）；分类计数（terrain 494、decor≥12、icon≥24、fx≥24、font 94、代表帧、无 dir=w）；每个 `crates/wb_data/data/creatures` 非模板物种存在 idle_e_00/03、walk_e_00/03、hurt_e_00、dead_e_02；必备文件非空 + `validation_report.json` ok。
- 有效性评价：作为“合并门禁烟测”可用，但**弱于其声称**：① 不做 PNG 解码，像素级正确性全靠 JS 校验器（JS 校验器不在 cargo 门禁内，CI 若只跑 cargo 会漏）；② 未调用 `wb_render::atlas::AtlasMeta::from_json_str`/`validate()`（审校时 main 已合 i5-atlas，可直接加）；③ 物种扫描只扫旧目录（与 P1-1 同）；④ `manifest.contains("\"pending\": []") || contains("\"species_pending\": []")` 为子串判断，较弱。
- 建议合并后补：`AtlasMeta::from_json_str` 解析 + `issues(min_gutter=0)==0`（或 P1-2 修复后 `validate().is_ok()`）+ 扫描 `content/creatures` 并记录 `pending` 清单。

### 4.3 与 `wb_render::atlas` 的真解析交叉验证（审校实测）
- i5-atlas 原提交 `6661e8a`：解析 OK（6 页/1,290 帧），`min_gutter=0` 0 issue，往返相等，与报告 §5.2 一致。
- **main 已合 `8b3d26e`**：解析 OK；`min_gutter=0` 0 issue；`to_json` 往返 `AtlasMeta` 相等；`atlas.ron` 与 `to_ron()` 字节一致；`SpriteRegistry` 1,290 帧/45 组；`IconId::parse` 45/45；`IconSources::placeholder(0)` 命中 **42/45**（不是报告写的 43/45），孤儿 3 个：`icon_power_smite`、`icon_spawn_brush_size`、`icon_tool_erase`；coverage total 130 / present 42 / missing 88；`icon_brush_size`（main P1-4 规范 ID，Brush 类）在 atlas 中缺失。
- `AtlasMeta::validate()`（main 默认 `min_gutter=self.gutter=2`）→ **Err(1763 `GutterTooSmall`)**，全部来自 terrain 16px 紧排网格（493 帧受牵连；packed 5 页 0 issue）。
- 审校实测修复方案：将 `atlas.json` 顶层 `gutter` 改 `0`，并在 `pages[]` 各页加 `gutter`（terrain 0、packed 2）→ main `validate()` 返回 **Ok**，`validate_assets.mjs` 仍 **exit 0**（校验器 `pg.gutter ?? atlas.gutter` 已支持页级字段；解析器忽略未知页字段）。该方案无需改 `wb_render` 源码，推荐合并前落地（P1-2）。

---

## 5. 生成脚本可复现性

- `gen_assets.mjs` 899 行 + `lib/` 10 文件（png/canvas/palette/tiles/decor/creatures/icons/fx/font/scene，共约 6,000 行），零 npm 依赖（仅 `node:zlib`/`node:crypto`/`node:fs`），无墙钟、无 `Math.random`（全部 `hash32` 整数哈希与固定遍历序）。
- 实测 `--out` 到独立目录后与入库文件逐字节比对：**0 DIFF**（含 PNG/JSON/RON/lock/manifest/预览/许可）。
- 重新运行 `validate_assets.mjs` 后 `reports/validation_report.{json,md}` 与入库一致，worktree `git status` 仍干净。
- `manifest.json` 记录 `source_hash=sha256:0e36b3…`、6 页 sha256/bytes、计数、`terrain_layout`、`species_map`；`art.lock.json` 1,290 帧与 `atlas.json` hash 全等（审校脚本核对 0 mismatch）。
- 小瑕疵：`licenses/SOURCES.csv` 的 `sha256` 列是 `source_hash` 字符串的 sha256，而非资产字节哈希（P2-8）。

---

## 6. 文件体积 / 图集页数 / 纹理预算

| 页 | 文件 | 尺寸 | 帧数 | 利用率 | PNG 字节 | RGBA8 |
|---|---|---|---:|---:|---:|---:|
| 0 | terrain.png | 1024×1024 | 494 | **12.1%** | 26,805 | 4,194,304 |
| 1 | decor.png | 128×256 | 26 | 59.4% | 3,152 | 131,072 |
| 2 | creatures.png | 512×1024 | 585 | 67.9% | 38,451 | 2,097,152 |
| 3 | icons.png | 128×128 | 45 | 70.3% | 2,495 | 65,536 |
| 4 | fx.png | 256×128 | 46 | 68.8% | 3,598 | 131,072 |
| 5 | font.png | 128×128 | 94 | 36.7% | 1,016 | 65,536 |
| 合计 | 6 页 | — | 1,290 | — | **75,517** | **6,684,672 B = 6.375 MiB** |

- 14 张 PNG（含预览/色板）合计 **331,573 B ≈ 324 KiB**；单页 ≤4 MiB ✓；POT ✓；≤2048 ✓。
- 纹理内存 6.375 MiB ≪ low 预算 16 MiB ✓；medium/high 更无压力。
- 偏差（P2-2）：① 6 张 PNG 页 vs ART-09/`wb_render::atlas::MAX_ATLAS_PAGES=4` 的逻辑页（terrain/entities/fx/ui）；② terrain 利用率 12.1%、font 36.7%、其余 59–70%，未达 ART-09 利用率 ≥75% 目标（terrain 受 `TerrainArt::default_t0()` 1024² 硬约束，属引擎默认，非本任务可单方改）。

---

## 7. 与 `i6-fonts-ui-assets` 的职责边界

- `feat/i6-fonts-ui-assets` 分支审校时仍停在 `46f4fda`（尚无提交），worktree 存在；按任务分工应负责 `assets/fonts/`（Fusion Pixel 12/24、Noto 子集、OFL）与 `assets/ui/`（九宫格、`theme.ron`、令牌色块、选中环/预览圈）。
- 本分支交付：`assets/art/atlas/font.png`（94 个 `ui_font_ascii_*` 8×8 字形，6 号页）、`assets/art/atlas/icons.png`（45 个 `icon_<cat>_<id>`）、`assets/art/palette.{json,gpl,png,ron}`（仅 world 段）。
- 重复/冲突评估：
  - 字体：8×8 ASCII 与 Fusion Pixel 12 px TTF 功能重叠但定位不同（位图回退/调试 vs 正式中英字体）；命名空间 `ui_font_ascii_*` 与九宫格 `ui_<widget>_<state>_<slice>` 不冲突。建议 fonts-ui 任务裁决：保留为 fallback（进 `atlas_ui` 或独立 font 页）或标记弃用；避免两份字体真源。
  - 图标：`icon_*` 命名空间已由本包占用；fonts-ui 不应重复产出图标；应复用 `icons.png` 并补齐 `icon_brush_size` 等（见 P1-3）。
  - UI 9-slice/令牌色块/选中环/预览圈：**本分支未做**（V0-13 要求），须确认由 fonts-ui 任务覆盖，否则 V0 门禁缺口。
  - `palette.ron` 的 ui/fx 段（ART-03 三段独立）：本分支仅 world 段；需 fonts-ui 任务在 `theme.ron`/palette 中补齐或主进程裁决合并口径。
  - 页数预算：若 fonts-ui 再产出 `atlas_ui.png`，总页数将达 7 页，需在合并/打包层统一收口到 ≤4 逻辑页口径。

---

## 8. 报告一致性（`docs/I6_REAL_ASSETS_A1_REPORT.md` / `assets/art/README.md`）

核对通过：帧数/页数/字节/利用率/计数/物种数/事件表/调色板/许可/校验结果/复现命令与实测一致；`atlas.ron` 形状与 main `to_ron()` 字节一致；§5.2 对 i5 原提交 `6661e8a` 的解析结果复现一致。

不一致/过时（并入 P2-1）：
1. §5.2 / README §加载 “43/45 命中 `IconSources::placeholder(0)`，2 个扩展” → 对 **main 已合 `8b3d26e`** 实测为 **42/45**，孤儿 3 个（新增 `icon_spawn_brush_size`，因 main 规范 ID 为 `icon_brush_size`/Brush 类）。
2. §7.2 “`content/creatures/batch1..2` 不在 `main`” → 过时（`46f4fda` 已合，101 物种在 main；交集仅 15）。
3. §2.1 “生境 id 顺序与 `wb_render::tiles::BIOME_BASE_COLORS` 完全一致” → 仅**顺序**一致；manifest `biome_order[].base_color` 与引擎 `BIOME_BASE_COLORS` 多处不同（如 ocean `#2a6a8e` vs `#163f63`、tundra `#7a6a55` vs `#9aa3b0`、pine `#4a2f1a` vs `#2c6846`、swamp `#4a2f1a` vs `#4fa58b`、badlands `#7d2a22` vs `#6e4a2a`、wasteland `#59606e` vs `#94683f`），应注明 `base_color` 为美术代表色而非引擎占位基色，或改为引用引擎值。
4. 报告未提 6 页 vs `MAX_ATLAS_PAGES=4` 逻辑页关系与 terrain 12.1% 利用率（README 有页表，无预算对照）。
5. 报告 §0 “PNG 合计 75,517 B；全部 14 张 PNG 合计 331,573 B” 正确（manifest.files 仅列 6 张图集页 sha256，非全部 PNG，建议 README 注明）。

---

## 9. 问题清单

### P0（0 条）
无。

### P1（4 条）

**P1-1 物种映射对象过时：只对旧 45 物种校验，main 实际 101 内容包仅 15/101 有精灵，`person` 无图，测试/校验器无盲区告警**
- 证据：`validate_assets.mjs` 第 9 组与 `real_assets.rs::every_content_species_has_sprite_frames` 只扫 `crates/wb_data/data/creatures`（45 非模板）；main `content/creatures`（batch1 41 + batch2 60 = 101，`46f4fda`）与 art 交集 15（deer/hare/sheep/bison/reindeer/kraken/roc/unicorn/griffin/lich/fire_elemental/water_elemental/mammoth/imp/demon_lord），86 缺；`content/creatures/batch1/41_person.ron` 无对应精灵；报告 §7.2 仍称 batch1/2 不在 main。
- 影响：合并后游戏实际加载的 101 物种中 86 物种会回退到占位/无色块；V0 人形 base（`person`）缺失；测试与校验器给“45/45 mapped”假绿灯。
- 建议：① 校验器与 `real_assets.rs` 同时扫描 `content/creatures/**` 与旧目录，manifest 增 `content_creatures: {covered, missing, pending[]}` 并在报告中如实写明（15/101）；② 立即补 `person` 人形 base（16×24，idle4/walk/work，见 P1-4）；③ 86 物种增补/模板换色（T2）另立任务并登记优先级（先补 batch1 高频物种）；④ 更正报告 §7.2 与 README 待补段。

**P1-2 main 默认 `AtlasMeta::validate()` 对随包 `atlas.json` 失败（1,763 个 `GutterTooSmall`，全部来自 terrain 网格页）**
- 证据：main `8b3d26e` 真解析实测 `AtlasMeta::from_json_str` OK → `validate()` = `Err(1763)`（`min_gutter=self.gutter=2`）；`min_gutter=0` → 0 issue；报告 §5.3.1 已说明并建议“合并后对 layout==grid 页跳过 gutter 检查或加 `grid_pages`”，但资产侧可直接修。
- 审校实测可行修复：`atlas.json` 顶层 `gutter: 0` + `pages[]` 每页 `gutter`（terrain 0、其余 2）→ main `validate()` = **Ok**，`validate_assets.mjs` 仍 exit 0（`pg.gutter ?? atlas.gutter`）；解析器忽略页级 `gutter` 未知字段；`min_gutter=2` 的 `AtlasRules::default()` 仍可按需由调用方传参。
- 建议：合并前做该机械修改（`gen_assets.mjs` 改 2 行 + 重新生成 + 重跑校验），并在 `real_assets.rs` 加 `AtlasMeta::validate().is_ok()` 断言；或由主进程裁决在 `wb_render` 增加 `layout=="grid"` 豁免并同步测试。

**P1-3 图标规格未达 V0-13/ART-19，且规范 ID 不一致**
- 证据：45 个图标均 16×16（12×12 内容 + 1px P02 描边 + 1px 透明边）；V0-13 行与 ART-19 要求 32×32 网格 / 28×28 内容 / 四边 ≥2 px 全透明 / 1px `#2a1a12` 描边 / ≤16 色 / 24 px 可辨（连通域 ≤3、最小特征 ≥1 px）/ 16 px 类别可分 / 三类语法 / 色盲与对比度；本包未实现这些门（校验器也不检）。main `IconSources::placeholder(0)` 实测命中 42/45，孤儿 3 个：`icon_power_smite`、`icon_tool_erase`（扩展，manifest 已记）与 `icon_spawn_brush_size`（main P1-4 规范 ID 为 `icon_brush_size`、类别 Brush，当前 art 用 `icon_spawn_brush_size` 且缺 `icon_brush_size`）；placeholder 130 个所需图标仍缺 88（26 生境、10 建筑、16 图层、其余神力/资源/工具）。
- 影响：V0-13 “工具栏图标 ≥12 个 24 px 可辨、不重复；图标 32×32 网格 28×28 内容 + 2 px 留白 + 1 px 描边 ≤16 色”不达标；`IconRegistry::derive_from_sources` 查 `icon_brush_size` 会缺失，`icon_spawn_brush_size` 成孤儿。
- 建议：① 将 `icon_spawn_brush_size` 改名 `icon_brush_size`（`IconCategory::Brush`，命名正则已含 `brush` 需在 validator `NAMING.icon` 加 `brush`）；② 立任务升级 32×32 正式图标并实现 ART-19 五道门（可保留 16×16 作 LOD/小尺寸变体）；③ 按 `IconSources::placeholder` 清单补 88 个占位/正式图标；④ 报告/README 口径更新为 42/45。

**P1-4 V0-13 人形 base 与 T0 动画未达（`person` 缺失；无 work/gather/build/eat/rest；walk 4 帧非 6；仅 e 向；无 fight/hit）**
- 证据：V0-13 行明确“人形 16×24（idle 4f/walk 6f/work 4f，e/n/s 三向 + w 翻转，10 fps，脚点锚定）”；本包每物种仅 idle4/walk4/hurt2/dead3、方向仅 `e`；45 物种中无 `person`/人类；ART-34 T0 必备 tag（fight/hurt/dead/gather/build/eat/rest）与 ART-17 `hit`/`impact` 未覆盖。
- 说明：报告 §7.1 已列为 open（方向与更多动画），任务书范围亦为 13 帧 A1 子集；但 `person` 不在 open 清单且是 V0 首屏人形 base 的硬需求。
- 建议：作为 V0-13 门禁 follow-up 任务：先补 `person`（16×24，idle4/walk6/work4，e/n/s 三向 + w 翻转），再按 ART-34 补 T0 动画表与事件帧（fight 唯一 hit@帧2/4 帧版帧1、gather/build impact、walk/run 双 footstep）；或在主进程裁决下调整 V0-13 口径为“A1 子集 + follow-up”。

### P2（12 条，摘要）

- **P2-1 报告/README 口径过时或夸大**：placeholder 43/45→42/45；§7.2 “content batch1/2 不在 main”过时；§2.1 `BIOME_BASE_COLORS` “完全一致”仅顺序一致且 manifest `base_color` 与引擎值多处不同；未提 6 页 vs 4 逻辑页与 terrain 12.1% 利用率；`manifest.files` 只列 6 张图集页 sha256（非全部 14 PNG）。
- **P2-2 页数/利用率与 ART-09 口径**：6 张 PNG 页 vs `MAX_ATLAS_PAGES=4`（terrain/entities/fx/ui）；terrain 12.1%、font 36.7%、其余 59–70%，未达 ≥75% 利用率目标（内存 6.375 MiB 远低于 low 16 MiB，实际无风险）；建议 README 写明逻辑页映射或后续合并打包。
- **P2-3 工具/页命名与 V0-13/25 章差异**：`validate_assets.mjs` 非 `tools/art/artqa`、无独立 `pack_atlas` 工具、页名 `terrain/decor/creatures/icons/fx/font.png` 非 `atlas_world/atlas_entities/atlas_ui`、无分页 `atlas_*.ron`（有 `atlas.json`/`atlas.ron`）；建议加别名/映射表或在 V0-13 口径中登记。
- **P2-4 `palette.ron` 仅 world 段**：ART-03 要求 world/ui/fx 三段独立；main `wb_render::palette::UI_TOKENS` 9 令牌未入 `palette.ron`，无 ui/fx 段。
- **P2-5 校验器缺口**：无明度级数/极差、左上主光亮度比（ART-04 M-01/03/04/05）；无 24px 可辨/连通域/类别可分/色盲/对比度（ART-19/24/31）；描边率仅 warn 不阻断；事件 kind 未用 `AnimEventKind::from_tag` 白名单；地形生境顺序只对照 manifest 自身未对照 `tiles.rs`；`CRE-PALDRIFT` 有无效循环；不校验 `art.lock.json` 与 `palette.ron` 内容。
- **P2-6 `real_assets.rs` 偏弱**：仅 5 个字符串/头检查，不解码 PNG，不调用 `AtlasMeta::from_json_str`/`validate()`（main 已可用），物种只扫旧目录，`pending` 子串判断；建议合并后补 AtlasMeta 解析+0 issue 断言与 `content/creatures` 扫描。
- **P2-7 美术打磨项**：四足类共用骨架剪影（10+ 物种靠配色/角/鬃区分）；dead 末帧压到 36% 成小点、corpse 辨识度低；瓦片噪点偏密、水体四类色差弱、部分同色系生境辨识度中等；slime hurt0-1 仅 6 px 变化；双网格角块 1px 内缘高光/阴影叠加同生境基瓦产生内部细缝；icons 中 quake/meteor/smite/temperature/resource 在 16 px 下语义偏弱。
- **P2-8 许可细节**：`SOURCES.csv` 的 `sha256` 列为 `source_hash` 字符串哈希而非资产字节哈希；无 `THIRD_PARTY_NOTICES.txt`/`LICENSES/`（纯原创可免，建议 CREDITS 注明“无第三方”）。
- **P2-9 `atlas.json` 与 `atlas.ron` 关系**：`atlas.ron` 与 main `to_ron()` 字节一致，但 `atlas.json` 含扩展字段（`hashes`/`group`/`layout`/`pages[].frame_count` 等），`AtlasMeta::to_json()` 往返会丢弃；建议 README 注明真源/派生与字段兼容性。
- **P2-10 `wb_app` 未接入真实图集**：仍用进程内 512² 程序化 `default_atlas`；V0-13 “截图含真实美术”未满足（本任务声明不改源码）；建议紧接派发接线任务（`atlas_loader` + 截图）并纳入 V0 门禁。
- **P2-11 8×8 ASCII 字体与 fonts 任务重叠**：`ui_font_ascii_*` 94 帧在 art 包 `font.png`；与 `i6-fonts-ui-assets` 的 Fusion Pixel 12/24 功能重叠，需裁决保留为回退/调试字体或移除，避免双字体真源。
- **P2-12 与 `i6-fonts-ui-assets` 边界未闭环**：UI 九宫格、令牌色块、选中环/预览圈、`palette.ron` ui/fx 段不在本分支；须确认 fonts-ui 任务覆盖并统一页数预算（≤4 逻辑页）。

---

## 10. 评分与合并建议

| 维度 | 分（/10） | 说明 |
|---|---:|---|
| 规范符合性（ART/V0-13） | 7.0 | 瓦片/生物/装饰/特效/事件/调色板/锚点达标；图标 16×16 未达 V0-13、人形 base/work/三向缺失、101 物种仅 15 覆盖、双网格仅 390/581 |
| 实际美术质量 | 7.5 | 可辨、协调、不糊不空洞、scene mock 像游戏；剪影多样性/尸体/降噪/角块接缝/少数图标待打磨，未到一流观感 |
| 校验与测试有效性 | 8.0 | JS 校验器覆盖扎实、0/0 且实测有效；Rust 测试偏烟测；对 101 内容与 main 默认 validate 有盲区 |
| 可复现/工程/许可 | 9.5 | 零依赖、确定性逐字节一致、art.lock/atlas.ron 与 main 一致、原创无 AI、体积 6.375 MiB |
| 报告一致性 | 7.5 | 主体准确；3 处过时/夸大（43/45、content 不在 main、BIOME_BASE_COLORS） |
| **综合** | **8.0** | 有条件通过（Conditional Pass） |

**是否可合并：可合并（有条件）**
1. **合并前必做（机械、零风险、<15 分钟）**：P1-2 的 `atlas.json` gutter 修复（顶层 `gutter: 0` + 页级 `gutter`：terrain 0、packed 2；改 `gen_assets.mjs` 重生成重校验），并在 `real_assets.rs` 补 `AtlasMeta::validate().is_ok()`（可选但推荐）。
2. **合并前建议（文档口径，零风险）**：P1-1 的校验器/测试/报告口径更正（至少把 `content/creatures` 101 物种纳入扫描并记录 15/101 + 86 pending，更正 §7.2）；P2-1 的三处口径更正；`icon_spawn_brush_size`→`icon_brush_size` 改名（如时间允许）。
3. **合并后 follow-up 任务（不阻塞合并）**：① 101 物种精灵增补（优先 batch1 + `person` 人形 base，idle4/walk6/work4 三向）；② 32×32 正式图标 + ART-19 五道门 + 补齐 placeholder 88 个；③ T0 动画表（fight/hit、gather/build/impact、eat/rest、n/s 向）与 ART-17 事件帧；④ 美术打磨（四足剪影差异化、corpse 改为倒地遗骸、瓦片降噪/水体区分、角块接缝、图标语义）；⑤ `wb_app` 接真实图集 + 截图；⑥ 与 `i6-fonts-ui-assets` 收口字体/UI 9-slice/页数预算；⑦ 校验器补 ART-04 明度/主光、ART-19/24 图标门与 `tiles.rs` 对账。

**审校结论：有条件通过（Conditional Pass），8.0/10，P0×0 / P1×4 / P2×12，可合并（按上述条件）。**
