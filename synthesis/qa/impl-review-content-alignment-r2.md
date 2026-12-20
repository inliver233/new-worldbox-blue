# 内容对齐层修复 r2 · 独立审校报告（任务 `review-content-alignment-r2`）

> 对象：`fix/content-alignment-fix @ 5cb57a0`（合并提交 `b364a6e`，已合入 main；审校时 main tip `4f5525d`）。
> 对照：r1 审校 `synthesis/qa/impl-review-content-alignment-fix.md`（P0×4 / P1×5 / P2×10）；修复自述 `docs/CONTENT_ALIGNMENT_FIX_REPORT.md`（r2）。
> 快照与只读约束：审校开始时 `E:/新worldbox项目调查/game` 主工作树处于**另一任务在飞 merge 的未提交态**（`UU crates/wb_sim/src/session/host.rs`、`UU crates/wb_sim/src/session/mod.rs`、`UU crates/wb_sim/tests/session_root.rs`，另有 19 个 staged 文件），与本合并无关。为避免编译冲突态，审校在临时 detached worktree `E:/新worldbox项目调查/game-worktrees/_review-content-align-r2`（= main `4f5525d`，干净）内读取/构建，审毕已删除；未修改任何源码/main 分支；`CARGO_TARGET_DIR='E:\rust\target-review-align2'`。
> 证据标记：**实测**＝给出命令/输出；**核对**＝程序化/逐项对照；**推演**＝静态代码阅读。

---

## 0. 结论摘要

**一句话**：**r2 达标。** r1 的 P0×4 全部真实闭合（旧基线/旧 powers 已剥离，main 的只读 `PowerHandler` 契约与重做版 `wb_sim::powers` 原样保留；`content_alignment.rs` 不再依赖 `wb_sim::powers`；r1 的 414 键 `LangPack` 已删除，改为 `impl NameSource for LocBundle` 接入 main 的 `LocTable/LocBundle`）；P1×5 中 4 项完整闭合，P1-2 的场景/文档闭合、其余（V0-05 bootstrap、V0-12 HUD、资产地形序）在报告 §5 如实登记为后续；`b364a6e` 合并对 main 的 powers/session/api-power 文件**零改动**；main `4f5525d` 上 fmt / clippy / workspace test（**2203 passed / 0 failed / 16 ignored**）与 4 个 node 内容脚本全绿；核心内容不变量（26 群系同序、31 别名、101 物种、52 神力、1398×2 语言键、8 项 V0 神力）经独立 Python 复核全部成立。**剩余 P0 × 0 / P1 × 2（均为 r1 P1-2 的跨分支/后续残留，已登记但 §0「P1 5/5」表述偏乐观）/ P2 × 6。**

| 维度 | 评分 | 简评 |
|---|---:|---|
| 内容对齐正确性（BIOME_KEYS / 别名 / V0 神力 / 内容数据） | 9.0 | 26 群系 `biomes.ron == registry.biomes == BIOME_KEYS == lang zh/en`；31 别名（29 旧资产 + 2 V0）canonical 全存在、旧样例 45 = 15 同名 + 29 映射 + 1 无对应；`onboarding v0_demo` 8 项 == `V0_DEMO_POWER_IDS` == Catalog；101 物种名/52 神力 tooltip/20 编年史/9 状态齐备；扣分：动作名仅 6/25 intent、0/29 keymap 有本地化 |
| 内容投影与 API 设计（ContentBundle / ContentCatalog / NameSource） | 9.0 | `ContentBundle` 单一门面 + `ContentCatalog::from_bundle`；`wb_sim::content::build_bundle` 委托同一投影；`NameSource for LocBundle` 干净、无新依赖；`pick_text` 按语言分离；扣分：`undoable` 约定表与已合入 `PowerMeta.undoable` 不一致、`name_en` 回退链隐式回落中文 |
| 测试有效性 | 8.5 | `content_pack` 8 / `content_alignment` 6 / `lang_pack` 13 / `content_bundle` 26 / `chronicle_feed` 25 / `tiles` 26 行对账 / `content_hud` 2 均实质断言；缺口：无 `undoable` 跨源断言、无真实 content 的 `content_hud` 用例、`real_assets` 不校验地形帧序、无 `NameSource::name_en` 缺键用例 |
| 与 main 集成兼容性 | 8.5 | `b364a6e` 对 main `wb_sim/src/powers`、`session/*`、`wb_api/{power,command}` 零改动；r1 旧 powers/`LangPack` 无残留；main 后续提交仅 `wb_app/src/lib.rs` 19 行（`--screenshot-script`）触及相关文件；扣分：V0-12 HUD 硬编码 12 神力未接 `content_hud`、地形图集仍旧 26 序、bootstrap 仍旧 id |
| 文档与报告一致性 | 7.5 | 别名 31 / 映射 29 / 141 文件 831,990 B / `check_content` 实算 sha256 全部复现；扣分：README D-21 仍写 649500=139 文件、`bundle.rs` 模块注释仍写 8 条零重叠、`tiles.mjs` 注释误称新序、§0「P1 5/5」与 P1-2 实际部分闭合不符 |
| **总评** | **8.8 / 10** | **通过（已达标；r2 合并有效）**。无 P0；2 个 P1 为已登记的集成后续项；6 个 P2 为打磨/一致性 |

**问题计数（本次审校）：P0 × 0 / P1 × 2 / P2 × 6**（r2 明确延后的 P2-6/P2-7/P2-10 单列，不重复计为新问题）。

**实跑门禁（main `4f5525d` 干净 detached worktree，实测）**

| 门禁 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all --check` | **pass** |
| Lint | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | **pass**（0 warning，2m02s） |
| 全量测试 | `cargo test --workspace --locked --offline` | **pass**：61 个测试目标 + 13 个 Doc-tests 套件（74 条 result），**2203 passed / 0 failed / 16 ignored**（r2 报告 5cb57a0 时为 70 组/2124；增量来自 main 后续 V0-12/T1/passgrid/patrol 等提交） |
| 关键定向 | 同上日志 | `wb_data --test content_pack` **8**、`lang_pack` **13**、`wb_sim --test content_alignment` **6**、`content_bundle` **26**、`chronicle_feed` **25**、`behaviors` **38**、`bootstrap` **24**、`wb_core` 139+14、`wb_app` **74**（含 `content_hud` 2）、`wb_render` **188** + `real_assets` **5**、`wb_sim` **411**、`wb_headless` 83+33+16+12 等全过 |
| 内容脚本 | `node content/tools/check_content.mjs content` | `check_content: OK`，`errors: 0`，`warnings: 45`（27 `W-RULE-NO-SUBJECT-TAG` + 8 `W-RULE-CONST` + 9 faiths.shrine + 1 forage） |
| 内容脚本 | `check_ron_balance.mjs content` | **141 files / 831,990 bytes / 0 failed** |
| 内容脚本 | `recompute_prey_of.mjs --check` | **101 species / 142 edges / 0 errors / 0 cycles** |
| 内容脚本 | `check_batch2.mjs` | **OK（0 errors, 0 warnings）** |
| 独立复核 | 自写 Python（不调作者脚本） | 26 群系 `biomes.ron == registry.biomes == BIOME_KEYS`（True）；`biome.*.name` zh 26/26 == `BIOME_NAMES_ZH`；101 物种文件 101 id；31 别名 canonical 0 缺失、legacy 不与 content 撞名、0 重复；旧样例 45 = 15 直接 + 29 映射 + 1 无对应（`slime_green`）；lang zh/en 键集完全一致（1398/1398）；物种/群系/神力名 0 缺失；`onboarding v0_demo=true` 8 项；`content` + `crates` 0 个 CRLF 文件；manifest 141 条 / 831,990 B / 自条目 TBD |

---

## 1. r1 P0×4 逐条复核

| 审校 ID | r2 声明 | 实测/核对证据 | 判定 |
|---|---|---|---|
| **P0-1** 基线错误/旧 powers 带入 | 已修（merge main，旧 powers 文件去除） | **实测**：`git merge-base --is-ancestor b364a6e main` 成立；`b364a6e` 第二父 `5cb57a0`、第一父 `8ac356d`（main）；`git diff 8ac356d b364a6e -- crates/wb_sim/src/powers crates/wb_api/src/power.rs crates/wb_api/src/command.rs crates/wb_sim/src/session crates/wb_sim/src/lib.rs crates/wb_sim/tests/session_root.rs` **为空**（合并对 main 的 powers/session 零改动）；main 重做版 powers `b4563fb`（`merge(I6): wb_sim::powers production …`）在 main 祖先链；`grep -rn "LangPack\|schema::lang\|parse_lang_pack"` 在 crates/content 中 **0 命中**（仅 r2 报告文字提及）；`crates/wb_sim/src/powers/*`、`docs/I6_POWERS_HANDLERS_REPORT.md` 为 main 权威版本（旧 `StubHost` 无命中） | **已闭合** |
| **P0-2** §4 旧契约改动 | 已修（host/systems/tick/session_root 取 main） | 同上 diff 为空：`wb_sim/src/session/{host,systems,tick}.rs`、`wb_sim/tests/session_root.rs`、`wb_sim/src/lib.rs` 均等于 main 第一父；`PowerShape` 仅存在于 main 重做版 `wb_api/src/power.rs` + `wb_sim/src/powers/{handlers,shape}.rs`（`b4563fb` 产物，非 96a9a4a 旧实现）；`session_root` 40 passed | **已闭合** |
| **P0-3** `wb_sim::powers` 依赖 | 已修（测试改投影 + `V0_DEMO_POWER_IDS` 入 `wb_api::content`） | **实测**：`crates/wb_sim/tests/content_alignment.rs:21-24` 只 import `wb_api::content::{APPROXIMATE_SPECIES_ALIASES, ContentCatalog, LEGACY_SPECIES_WITHOUT_CONTENT, SPECIES_ALIASES, V0_DEMO_POWER_IDS, V0_SPECIES_IDS, canonical_species_id, species_alias}`；全文件无 `wb_sim::powers`；`V0_DEMO_POWER_IDS` 在 `wb_api/src/content.rs:582`（8 项，与 main powers 12 个已实现 handler 的子集一致）；`p0_03_*` / `p2_10_*` 以 `powers.ron ↔ onboarding.ron ↔ ContentBundle/ContentCatalog` 三源逐项比对；6 passed | **已闭合** |
| **P0-4** `content/lang` 冲突 | 已修（终态：删 `LangPack`，`impl NameSource for LocBundle`） | **实测**：`content/lang/{zh_cn,en}.ron` 为 main 版本（1398 键 ×2，键集一致）；`wb_data/src/lib.rs` 导出 `loc`/`onboarding`/`projection`，无 `schema/lang`；`wb_data/src/projection.rs:44-52` 实现 `NameSource for LocBundle`（`name_zh`→`get(key, DEFAULT_LOCALE)`、`name_en`→`get(key, EN_LOCALE)`）；`load_content_bundle`（`projection.rs:514-517`）与 `wb_sim::content::build_bundle`（`bundle.rs:268`）均以 `loaded.loc` 为缺省名称源；`creature.dragon.name` zh =「赤龙」（`content/lang/zh_cn.ron:148`，`lang_pack.rs:263` 断言）；`content_alignment` 断言 deer=斑鹿、hare=白兔、dragon=赤龙、hunt=追击；`lang_pack` 13 passed | **已闭合**（附 P2-R2/P2-R3 两个质量注记） |

---

## 2. r1 P1×5 逐条复核

| 审校 ID | r2 声明 | 核对结果 | 判定 |
|---|---|---|---|
| **P1-1** 双投影 API | 已修（`ContentBundle` 扩展为唯一门面 + `ContentCatalog::from_bundle`；`build_bundle` 委托） | **实测/核对**：`wb_api/src/content.rs:220,308,366,393` `PowerParamInfo/PowerInfo/SpeciesInfo/BiomeInfo` 为 View 类型别名；`ContentBundle` 含 `powers/species/biomes/actions/chronicle_templates/diagnostics`（`species` 163 含变体、`variant_of`）；`ContentCatalog::from_bundle`（`content.rs:883-899`）只列 101 基础种；`wb_sim/src/content/bundle.rs:259-268` 委托 `wb_data::projection::build_content_bundle`；`content_alignment::p0_04` 与 `content_pack::t6_content_pack_catalog_projection` 断言 `load_content_catalog == ContentCatalog::from_bundle(&bundle)`；`ContentBundle` 仅投影层与测试构造；`size_report` 上界同步（320/512/768/256，3 passed） | **已闭合** |
| **P1-2** V0 链未闭合 | 已修（场景/文档） | **场景/文档：闭合**——`wb_headless/scenarios/v0_slice.ron:37,60,69,110`、`scenarios/README.md:73`、`docs/V0_SLICE_SCENARIOS_REPORT.md:39` 均 `lightning_storm`（含越界拒绝用例）；docs 仓 `synthesis/blueprint/V0_PLAYABLE_SLICE.md:41,273,492` 已改 `lightning_storm` 并注明 `spawn_herd` 延后 V1。**其余部分未闭合（报告 §5 已登记）**：① V0-12 HUD（main 后续合入）仍硬编码 `V0_POWERS` 12 项、未消费 `content_hud`，8/12 非 V0 demo 且 `earthquake` 在 content 不存在 → **P1-R1**；② 地形图集 `tiles.mjs`/`manifest.json biome_order` 仍旧 26 序，与 `TerrainArt::tile_ref` 新序不一致（当前潜伏）→ **P1-R2**；③ V0-05 `bootstrap.rs:448,481` 仍 `rabbit`/`bird`（别名兼容，已登记）→ P2-R5；④ 资产 `content_species_map` 101 已齐、`species_map` 旧 45 保留兼容（`real_assets` 5 passed） | **部分闭合**（场景/文档闭合；UI/资产地形序为 P1 残留，bootstrap 为 P2） |
| **P1-3** zh 回退 bug | 已修 + 3 组单测 | **核对**：`projection.rs:61-85 pick_text(tooltip, names, lang, key, fallback)` 按语言分别查 `name_zh`/`name_en`；`power_view` 各字段传 `power.<id>.{name,desc,tip,warn}` 正确键；`projection.rs:585-668` 3 组单测（无 tooltip 分语言、无名称源回退、空 tooltip 字段逐字段回退、undoable 约定）通过 | **已闭合** |
| **P1-4** 计数/文档 | 已修（31 条/29 映射；`check_content` 实算 sha256） | **核对**：`content.rs:602-607` 注释 31 条、`content/README.md:425` 31 条 / 29 映射 + 15 同名 + 1 无对应；`check_content.mjs:1528-1532` 对每个 manifest 条目实算 sha256 与 bytes 并比对（自条目 TBD 除外），脚本 OK；报告 §0 计数表已重写。**残留**：`content/README.md:288` D-21 仍写 649500=139 文件（→ P2-R4） | **已闭合**（1 处文档残留记 P2-R4） |
| **P1-5** CRLF 噪声 | 已修 | **实测**：独立 Python 扫描 `content/**/*.ron|*.md` + `crates/**/*.rs` **0 个 CRLF 文件**；`.gitattributes` 含 `*.ron/*.md/*.rs/*.toml text eol=lf`；`15_hydra.ron` 无实质改动 | **已闭合** |

---

## 3. r1 P2×10 核对

| 审校 ID | r2 处置 | 核对结果 |
|---|---|---|
| P2-1 近似别名 | 已修 | `content.rs:744-755` `APPROXIMATE_SPECIES_ALIASES` 10 条，全部在 `SPECIES_ALIASES` 中（测试断言，Python 复核 True） |
| P2-2 色表测试弱 | 已修 | `tiles.rs:1248-1334` 26 行 `(key, rgb)` 逐行对账 + 易混群系不等色断言；`BIOME_BASE_COLORS` 与报告 §1.1 迁移表逐行一致（核对） |
| P2-3 warn/undoable/LOD | 部分 | `warn_zh/warn_en` 入 `PowerDefView`（`content.rs:271-274`、`onboarding.rs:44-46`）并抽检 28 条 warn；`content_hud` LOD 缺省 `"Unknown"`；**`undoable` 约定表 `NON_UNDOABLE_POWER_IDS` 与已合入 `PowerMeta.undoable` 不一致**（nuclear：投影 true / registry false；pause/undo/combo：投影 false / registry true）→ P2-R1 |
| P2-4 name_key 口径 | 已修 | `content.rs:239-241` 文档注明前缀、完整键 `<name_key>.name`；测试断言 `creature.deer` 前缀（但 `content.rs` 单测夹具仍用完整键 → P2-R4.4） |
| P2-5 lang 质量 | 已修（统一 LocBundle） | 1398 键 ×2 含 warn 28、状态 94、动作 12、原因/死因/编年史等；dragon=赤龙；**动作名覆盖缺口** → P2-R2 |
| P2-6 forage 偏宽松 | 未改（声明 C1） | 如实延后；`check_content` zero=0/gaps=0 通过；`biomes.ron` forage 已核对（pine/alpine/tundra/badlands 仍偏宽） |
| P2-7 神话状态表/化身 | 未改（声明 C1） | 如实延后：`deities.ron` 9 处 `avatar_species: None`、仅 `sm_dragon.ron` 1 张 9 状态、`myths.ron` 未收口 |
| P2-8 静默回退 | 已修 | `projection.rs:256` 未知 habitat `debug_assert!`；`content.rs:830-862` 重复 id `debug_assert!`；`content.rs:917-922` `biome()` 二分查找 |
| P2-9 旧 powers 文件 | 已修 | 随 merge main 去除；main 重做版 powers 保留（同 P0-1 证据） |
| P2-10 node 正则 onboarding | 未改（声明 C1） | 如实延后；`check_content.mjs` 仍正则抽取 onboarding tooltip（Rust `wb_data::onboarding` 已全量解析） |

---

## 4. 重点专项

### 4.1 `BIOME_KEYS` 26 顺序链（核对）

- `wb_core/src/biome.rs`：`BIOME_KEYS: [&str;26]`（0 `rocky_wasteland` … 25 `swamp`）、`ids` 常量、`biome_key/biome_index`、`BIOME_NAMES_ZH/EN`；`wb_core/src/lib.rs:67,80-82` 导出。
- `content/biomes.ron` 26 条顺序 == `BIOME_KEYS`（Python 核对 True）；`content/registry.ron` `biomes` 26 == `BIOME_KEYS`（True）；`content/lang/zh_cn.ron` `biome.<id>.name` 26/26 == `BIOME_NAMES_ZH`（True）；`en.ron` 与 `BIOME_NAMES_EN` 仅 `forest` 一处差异（lang "Forest" / 回退 "Broadleaf Forest"，非错误）。
- `wb_world/src/gen/biomes.rs:17` `pub use wb_core::biome::{BIOME_KEYS, biome_index, biome_key}`、`ids` re-export；`wb_render/src/tiles.rs:374` `BIOME_BASE_COLORS` 新序 26 行（测试逐行对账）；`wb_render/src/atlas/registry.rs:942-946` 生境占位图标迭代 `BIOME_KEYS`；`wb_app/src/lib.rs:377-392` DemoWorld 用 `wb_core::biome::ids::*`。
- 资产侧地形图集仍旧序（`tools/art/lib/tiles.mjs:12-40`、`assets/art/manifest.json:133-...`）→ 见 P1-R2。

### 4.2 别名 31 条（核对）

- `SPECIES_ALIASES` 31 条 = V0 内置 2（`rabbit→hare`、`bird→swallow`）+ 旧资产 29；canonical 全部在 content 101；legacy 不与 content 撞名；无重复 legacy（Python 核对）。
- 旧样例 45 id = 15 直接同名 + 29 别名映射 + 1 无对应（`slime_green` 登记 `LEGACY_SPECIES_WITHOUT_CONTENT`），与 `content_alignment::p0_02`、`content_pack::t6_content_pack_species_aliases_cover_legacy_assets` 一致。
- `V0_SPECIES_IDS` 9 项（deer/wolf/hare/sheep/boar/fish/swallow/dragon/person）全存在；`APPROXIMATE_SPECIES_ALIASES` 10 条均在别名表。

### 4.3 `NameSource for LocBundle` 与 `LocTable/LocBundle` 关系（核对）

- `wb_data::loc`：`LocTable(locale, entries)` 由 `load_sources` 从 `src.lang`（`read_dir` 的 `lang/` 桶，2 文件）解析、`validate_tables` 校验，装入 `Loaded.loc: LocBundle`（`load.rs:1622-1623,1742`）。
- `wb_data::projection` 定义最小 `NameSource { name_zh, name_en }` 端口；`impl NameSource for LocBundle` 直接读 `LocBundle::get`（同 crate，无孤儿规则/无新依赖）。`load_content_bundle` 缺省以 `loaded.loc` 为名称源；`load_content_catalog` 经 `load_content_bundle(root, None)` 继承。
- 键口径：物种 `creature.<id>.name`、群系 `biome.<id>.name`、神力 `power.<id>.{name,desc,tip,warn}`（tooltip 优先，缺省回退 LocBundle）、动作先 `action.<id>` 再 `action.<id>.name`（main LocTable 12 条行为键命中，其余回退 id）。
- 实证：`deer` = 斑鹿/Deer、`hare` = 白兔、`dragon` = 赤龙、`hunt` = 追击、`rain` = 降雨；`content_pack`/`content_alignment`/`lang_pack` 全过。

### 4.4 残留检查（核对/实测）

- 旧 powers：`StubHost` / `apply(&mut dyn PowerHost)` **0 命中**；`PowerShape` 命中均为 main `b4563fb` 重做版。
- r1 `LangPack`/`schema/lang`/`parse_lang_pack`：crates/content **0 命中**。
- CRLF：content + crates **0 文件**；`.gitattributes` 存在。
- 旧计数「44 条 / 30 个映射」：仅 r2 报告说明行；`content.rs`/README 已改 31/29。

### 4.5 main 后续提交影响（核对）

- `git diff b364a6e main --stat -- <内容对齐文件>`：仅 `crates/wb_app/src/lib.rs` +19/-1（新增 `--screenshot-script hud|screens` 参数与 `hud`/`panels` 模块声明），不触及内容对齐逻辑；`wb_api/src/content.rs`、`wb_data/src/{projection,onboarding,loc,load,source}.rs`、`content/`、tests 均未被后续提交修改。
- V0-12 HUD（`112b557`）、T1 seg（`cc376d6`）、passgrid（`78c5320`）、simroot/patrol 等后续提交已合入 main；其中 V0-12 带来 P1-R1。

---

## 5. 测试与门禁复跑

见 §0 门禁表（全部在 main `4f5525d` 干净 worktree 实测）。补充：

- 测试目标 61 个（`Running …`）+ 13 个 `Doc-tests` 套件 = 74 条 `test result`，合计 **2203 passed / 0 failed / 16 ignored**；无编译警告/失败。
- 定向关键组：`wb_data --test content_pack` 8、`lang_pack` 13；`wb_sim --test content_alignment` 6、`content_bundle` 26、`chronicle_feed` 25、`behaviors` 38、`bootstrap` 24、`session_root` 40；`wb_render` 188 + `real_assets` 5；`wb_app` 74；`wb_core` 139；`wb_headless` 83/33/16/12；`wb_api` 44/7/3。
- 内容脚本 4/4 通过（`check_content` 0 error / 45 warning；`check_ron_balance` 141 文件 831,990 B；`recompute_prey_of` 101/142/0；`check_batch2` 0/0）。

---

## 6. 问题清单

### P0（无）

无。

### P1（2 项；均为 r1 P1-2 残留，报告 §5 已登记但 §0「P1 5/5」表述不实）

| ID | 问题 | 证据 | 建议修法 |
|---|---|---|---|
| **P1-R1** | V0-12 HUD 未接内容对齐：`V0_POWERS` 仍硬编码 12 项，8/12 非 V0 demo 且 `earthquake` 在 content/lang 不存在、`lightning` 应为 `lightning_storm`；`content_hud` 无消费方 | `crates/wb_app/src/ui/powers.rs:99-...`（12 项：spawn_person, rain, fire, lightning, earthquake, volcano, tsunami, heal, harm, fund, mediate, undo；Python 核对 `earthquake` 不在 `powers.ron`/lang 键集）；`crates/wb_app/src/panels/power_picker.rs:9,41,65,170` 直接使用 `V0_POWERS`；`grep content_hud` 仅 `crates/wb_app/src/lib.rs:37` 模块声明；`V0_DEMO_POWER_IDS` 8 项 | 后续任务将神力面板/工具栏切到 `ContentBundle`/`content_hud`（或至少以 `V0_DEMO_POWER_IDS` 8 项 + `ContentCatalog::power` 为源），删除 `V0_POWERS` 硬编码；补 `wb_app` 真实 content 的 UI 集成断言（8 项、无 `earthquake`/`lightning`） |
| **P1-R2** | 地形图集帧序仍旧 26 序（0=deep_sea…），与 `TerrainArt::tile_ref` 按新 `BIOME_KEYS` 计算 `frame = biome*frames_per_biome+variant` 不一致 → 逐群系瓦片/角块帧整体错位；`real_assets` 未校验帧序；manifest `wb_render_alignment` 声明与实际数据矛盾 | `tools/art/lib/tiles.mjs:2-3` 注释误称 "BIOME_BASE_COLORS order"，`BIOMES`（12-40 行）仍旧序；`assets/art/manifest.json:133` `biome_order` 旧 26 名（deep_sea,ocean,icecap,boreal…）；`crates/wb_render/src/tiles.rs:345-349` `tile_ref`；`wb_app` 当前未消费 `mesh.tiles`（仅顶点色 + 单一 detail 帧）故暂潜伏；`real_assets.rs` 只查帧名/数量 | 按报告 §1.1 迁移表重排 `tiles.mjs` 的 `BIOMES`（26 新序 + 合并/新增项），重生成 `terrain.png`/角块/`manifest.json`；`real_assets` 增断言：biome i 的 base/corner 帧名与基色 == `BIOME_KEYS[i]` / `BIOME_BASE_COLORS[i]`；修正 `tiles.mjs` 注释 |

### P2（6 项）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P2-R1** | `PowerDefView.undoable` 与已合入 `PowerMeta.undoable` 不一致（r2 P2-3 部分） | `wb_api/src/content.rs:313` `NON_UNDOABLE_POWER_IDS=["pause_step_speed","undo","combo"]`；`wb_sim/src/powers/registry.rs:1478` nuclear `undoable:false`，1385/1421/1457 pause_step_speed/undo/combo `undoable:true`；`content.rs:287,312` 注释称 powers 合入后以 `PowerMeta.undoable` 为权威但未接线；无跨源测试 | 明确语义并单源化（如 `wb_sim` 的 `PowerMeta` 引用 `wb_api::content` 常量或反之；nuclear 应不可撤销、undo/时控按语义定），`content_alignment` 增逐项对账 |
| **P2-R2** | 动作名本地化覆盖不足（r1 P1-01 残留） | `content/lang/zh_cn.ron` 仅 12 条 `action.*`；`registry.intents` 25 个中仅 6 个（hunt/flee/rest/forage/eat/idle）有中文名，29 个 keymap 动作 0 个有名称；`ContentCatalog.actions` 54 条中 48 条回退裸 id（`content_alignment.rs:491-495` 已固化 `wander`/`speed.pause` 回退） | `content-lang-pack` 补 25 intent + 29 keymap 键（或 `content_hud::action_label` 做映射），更新测试 |
| **P2-R3** | `NameSource for LocBundle::name_en` 缺键时回落中文（latent） | `crates/wb_data/src/projection.rs:49-51` 调 `LocBundle::get(key, EN_LOCALE)`；`loc.rs:394-401` 回退链 `locale → zh_cn → en`，故 en 缺键返回 zh 文本而非 `None`，绕过 `pick_text` 的英文 fallback | 改用 `self.table(EN_LOCALE).and_then(|t| t.get(key))`，或在 `NameSource` 文档明确"回退链"语义；补缺键单测 |
| **P2-R4** | 文档/注释残留失实 | ① `content/README.md:288` D-21 仍写 "total_bytes 含自身（649500 = 139 文件，content-alignment-fix 后；lang 撤回后）"，实际 141 文件 / 831,990 B；② `crates/wb_sim/src/content/bundle.rs:30-40` 模块注释仍写 "8 条 … 与 V0-17 内置键零重叠 … 8 条注入"，实际 20 条且 12 条 V0 键与内置表同 key 同文案（`chronicle_feed` 断言）；③ `content/README.md:218` 的 warnings=44（Rust loader）与 `check_content` 45 未注明口径差；④ `crates/wb_api/src/content.rs:1041,1060,1074,1083` 单测夹具 `name_key` 用完整键（`power.fire.name` 等），与 P2-4 前缀约定不一致（仅夹具） | 统一更正；`bundle.rs` 注释按 20 条/V0 重叠更新 |
| **P2-R5** | V0-05 `bootstrap.rs` 仍用旧 id `rabbit`/`bird` 与超集栖息地（r2 §5.2 已登记） | `crates/wb_sim/src/session/bootstrap.rs:448,481`；别名表使其可解析，`bootstrap` 24 测试过 | 后续改消费 `ContentCatalog::fauna_for_biome` / 规范 id `hare`/`swallow` |
| **P2-R6** | 内容/测试打磨项 | `BIOME_BASE_COLORS` 中 `grove(6)` 与 `grassland(2)` 同色 `[0x6f,0xbf,0x73]`（`stream/river` 同 `shallow_sea`、`pond/lake` 同色，测试注释仅说明后者）；`content_hud` 仅样例 Catalog 单测、无真实 content 集成；`check_content.mjs` onboarding 仍正则（P2-10 延后） | 为 grove 设区别色并补断言；`wb_app` 增真实 catalog 的 HUD 测试；C1 统一 onboarding 解析 |

**已登记延后项（不计入本次新问题）**：P2-6 forage 偏宽松、P2-7 神话状态表/化身（deities 9 处 `None`、22 张 `sm_*` 缺定义、`myths.ron` 未收口）、P2-10 node 正则 onboarding——与报告 §3 一致。

---

## 7. 结论与建议

- **结论**：**通过（已达标）**。r2（`5cb57a0` → 合并 `b364a6e`）在 main `4f5525d` 上真实闭合 r1 P0×4、完整闭合 P1-1/3/4/5、P1-2 场景/文档闭合且其余项已登记；无冲突残留、无旧 powers/`LangPack` 残留；fmt/clippy/test/4 内容脚本全绿；核心内容不变量独立复核成立。**评分 8.8 / 10**；**P0 × 0 / P1 × 2 / P2 × 6**。
- **是否达标**：**是**（r2 合并有效；主进程可确认收口）。
- **建议**：
  1. 立 2 个 P1 后续任务：① V0-12 HUD/神力面板切 `content_hud`/`ContentBundle`（`V0_DEMO_POWER_IDS` 8 项，移除 `V0_POWERS` 硬编码与不存在的 `earthquake`）；② 地形图集按迁移表重排（`tiles.mjs` + `manifest.json` + `real_assets` 帧序断言）。
  2. P2-R1（`undoable` 单源）、P2-R2（action 名补全）、P2-R4（文档更正）随下一轮内容/文档批次处理；P2-R5/R6 按 C1 计划。
  3. 主进程注意：审校时 game 主工作树处于另一任务在飞 merge 冲突态（`UU wb_sim/src/session/{host,mod}.rs`、`tests/session_root.rs`，另有 19 个 staged 文件），与本合并无关，但推送/下一轮合并前需先收口。

---

## 8. 局限与声明

- 未实跑 `wb_app --screenshot` / GPU 渲染观感；地形图集错位（P1-R2）为代码/数据静态核对 + 推演（app 当前未采样 `ChunkMeshData.tiles`），若后续 dual-grid 接线则变为可见缺陷。
- 未对 main 后续提交（V0-12、T1 seg、passgrid、simroot、patrol 等）做完整审校，仅核对它们对内容对齐文件的影响（除 `wb_app/src/lib.rs` 外无改动）。
- 未修改任何源码、未改 main 分支、未 push；临时 detached worktree `game-worktrees/_review-content-align-r2` 已删除；构建缓存与日志保留于 `E:\rust\target-review-align2`（`test-main.log` / `clippy-main.log` / `check_content.log`）。
- 产出：本报告、`synthesis/qa/impl-review-content-alignment-r2-SUMMARY.md`。
