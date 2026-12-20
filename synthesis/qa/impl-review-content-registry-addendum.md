# content registry 增补（`content-registry-addendum`）· 独立审校报告（任务 `review-content-registry-addendum`）

> 对象：`feat/content-registry-addendum @ c5ac439`（worktree `game-worktrees/content-registry-addendum`，基线 `46f4fda`，未合；工作树干净；提交仅 1 个 `c5ac439`）。
> 审校时 `main` 已推进到 `4f5525d`（含 `content-lang-pack`、`v0-04-content-bundle`、`fix/content-alignment-fix`、V0-12/V0-16/V0-17/V0-18 等），与分支基线 `46f4fda` 差异较大。
> 交付核对：`content/registry.ron`（tags 83→117 / status_effects 39→94 / intents 25→29 / states 17→20 / events 43→60 / items 55→59 / auras 10 不变）、`content/jobs.ron`（12→13，+`healer`）、`content/buildings.ron`（12→20，+8 仪式建筑）、`content/creatures/{batch1/28_bat,batch2/07_locust,batch2/31_mammoth}.ron`、`content/rules/10_predation.ron`、`content/manifest.ron`、`content/README.md`、作者/门禁脚本（`data_world.mjs`/`build_pack.mjs`/`data_creatures.mjs`/`check_content.mjs`）、`crates/wb_data/tests/content_pack.rs`（+1 测试及警告计数断言）、`docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md`；docs 仓 `synthesis/qa/content-abilities-effects-registry-addendum.md` §6。**未改 `crates/wb_data/src/**`、`Cargo.toml`/`Cargo.lock`、其余内容文件。**
> 方法：**只读**。独立 Python 脚本逐项解析 `registry.ron` 并扫描全部 `rules/*.ron` + `creatures/**/*.ron` 状态引用；逐项比对 `main@4f5525d` 的 `content/lang/*.ron`、`crates/wb_data/tests/*`、`crates/wb_sim/tests/*`、`check_content.mjs`、`manifest.ron`、`build_manifest.mjs`；在临时 detached worktree（`game-worktrees/tmp-review-regadd`，`main@4f5525d` + `c5ac439`，审校后已删除）实跑合并、解冲突、`cargo test -p wb_data --test content_pack --test lang_pack`、`cargo test -p wb_sim --test content_bundle`、`cargo test -p wb_sim --test content_alignment` 与全部 node 门禁；在分支 worktree 实跑 `cargo test -p wb_data --test content_pack --locked --offline`。`CARGO_TARGET_DIR=E:\rust\target-review-regadd`。**未改原分支/worktree/main 任何源码，未合并、未推送、未提交。**

---

## 0. 结论摘要

**结论：有条件通过｜总评 7.5/10｜P0×2 / P1×1 / P2×6｜不可按现状直接合并 main（需按 main 现状解冲突 + 修 main 测试计数 + 重生成 manifest；建议同时补 lang 9 键）。**

**一句话**：分支声明的**全部计数与内容 100% 真实**（独立解析：tags 117、status_effects 94 = 39 基础 + 53 §3 表 + 2 别名、intents 29、states 20、events 60、items 59、auras 10、biomes 26、weather 13、state_tables 23；0 重复、tags 有序、`enemy`/`vessel` 未入 tags；36 个被引用状态 36/36 命中；`locust`/`bat` 带 `vector`；`r03`/`r04`/`mammoth` 新增效果经真实 `wb_data` 加载 0 error、warnings 44 逐类持平；8 建筑/`healer` 的信仰、种族、群系引用全部有效；`check_content`/`check_ron_balance`/`check_batch2`/`recompute_prey_of` 全过；分支 `content_pack` 4/4）。**扣分/阻断在合并集成**：① `main` 新测试 `wb_sim::tests::content_bundle::t2_real_load_dir_counts_match_content_pack_baseline` 硬编码 `BuildingDef(`=12 / `JobDef(`=12，合入后**实测 FAILED**（20/13），需更新；② 与 `main@4f5525d` 存在 **3 文件冲突**（`check_content.mjs` 整文件冲突、`manifest.ron`、`README.md`），且 `main` 的 `check_content.mjs`/`manifest.ron` 已大幅演进（141 文件 / 841,071 B / 真 sha256 / lang+sm_dragon），必须按 `main` 脚本重生成/移植而非取分支旧版；③ `main` 的 `content/lang/{zh_cn,en}.ron` 已含全部 94 状态（与分支 94 集合**逐项相等**），但只有 12 建筑 + 12 职业名，新增 8 建筑 + `healer` 的 `bld.*`/`job.healer` 缺 9 键×2 语（报告未提）；④ 作者脚本未同步手工改动（重跑 `build_pack.mjs` 会回退 `marked`/`surprised`/`trampled` 及 main 既有对齐修复）；⑤ 新建筑相对设计总表有若干未登记的近似/替代（用 `priest` 代替 `lorekeeper`/萨满/潮祭司等）。

---

## 1. 声明数字逐项核对（审校要点 ①）

### 1.1 分支实测（独立解析 + 真实加载）

| 指标 | 报告声明（前→后） | 独立实测（`c5ac439`） | 判定 |
|---|---|---|---|
| `registry.tags` | 83 → 117（+34，含 `vector`） | **117**，0 重复，字典序，34 增补逐项齐全；`enemy`/`vessel` 不在其中；≤128 余量 11 | ✅ |
| `registry.status_effects` | 39 → 94（+53 + 2 别名） | **94**，0 重复；原 39 项 39/39 在；§3 53 项 53/53 在；别名 `trample`/`surprise` 在 | ✅ |
| `registry.intents` | 25 → 29（+4） | **29**；`stunned`/`staggered`/`immobilized`/`track` 全在 | ✅ |
| `registry.states` | 17 → 20（+3） | **20**；`hibernate`/`burrowed`/`disguised` 全在 | ✅ |
| `registry.events` | 43 → 60（+17） | **60**；§8.7 17 项逐项在 | ✅ |
| `registry.items` | 55 → 59（+4） | **59**；`potion_heal`/`herb_antidote`/`potion_fever`/`potion_antidote` 全在；base 确为 55（非 54） | ✅ |
| `registry.auras` | 10（不变） | **10**：`dread_aura, abyss_aura, quake_step, storm_aura, tide_aura, carrion_aura, frost_aura, flame_aura, radiance_aura, bloom_aura`；`wb_data::Registry.auras` 校验 0 error | ✅ |
| 其余表 | — | biomes 26 / damage_types 10 / traits 25 / weather 13 / state_tables 23 / zones 6 / targets 5 / forage 14 / event_kinds 3，均 0 重复 | ✅ |
| `locust`/`bat` `vector` | 补 `vector` | 两个文件 tags 均含 `"vector"`；`data_creatures.mjs` 的 `bat` 同步（并补回 `parent`） | ✅ |
| `mammoth.trample` | 追加 `ApplyEffect("trampled", 0.8, 20)` | 文件确为 `effects: [Knockdown(2), ApplyEffect("trampled", 0.8, 20)]`；`AttackDef.effects` 的 `ApplyEffect` 语义=施加给被击目标（与 wolf/lynx 等 `bleeding` 用法一致），非自施 | ✅ |
| `r03`/`r04` | 追加 `marked`/`surprised` | `r03_pack_hunt_large` +`ApplyEffectTo(Other, "marked", 0.4, 120)`；`r04_ambush_strike` +`ApplyEffectTo(Other, "surprised", 0.8, 60)` | ✅ |
| 被引用状态覆盖 | 36 unique / 36 命中 | 扫描 `rules/*.ron` + `creatures/**/*.ron` 的 `HasEffect/HasEffectOf/ApplyEffect/ApplyEffectTo/RemoveEffect/RemoveEffectFrom`：raw 36，hit 36，miss 0 | ✅ |
| `healer` 职业 | 12 → 13 | `jobs.ron` 13 条；`healer`：`kind: Heal`、`buildings: ["infirmary","temple"]`、`skill: ("medicine",2)`、`Work(30)`、`promote_to: ["scholar"]`、`loc: "job.healer"`，与设计总表 §5 L1262 对齐（`GoTo(Site)` 为现有 schema 唯一合法变体之一） | ✅（loc 见 P1-1） |
| 仪式建筑 | 12 → 20（+8） | `buildings.ron` 20 条；8 座 id 与报告一致；字段体与既有 12 条一致 | ✅（偏差见 P2-2） |
| `wb_data` 加载 | errors 0；warnings 44 持平 | 分支 `content_pack` 4/4 通过（断言 `error_count()==0`、`warning_count()==44`、7/8/27/2 分类）；`check_content` errors=0 / warnings=35 | ✅ |
| node 门禁 | 全 OK | `check_ron_balance` 138 files / 642,451 B / 0 failed；`check_batch2` 0/0；`recompute_prey_of --check` 101 species / 142 edges / 0 cycles / 0 mismatch | ✅ |
| `content_pack` | 4 passed | 实跑 4 passed（`t6_content_registry_addendum_entries_and_vector_tags` 等） | ✅ |
| 全 workspace | 1317 passed / 9 ignored | 未全量复跑（重编译成本高）；已复核 `content_pack` 4/4 及合并后 `wb_data` 9+13、`wb_sim content_bundle`/`content_alignment` | ⚠️ 未独立复跑，可信 |

### 1.2 与 main 现状的计数/内容冲突核对

| 核对项 | main `4f5525d` 现状 | 分支 | 结论 |
|---|---|---|---|
| `registry.ron` | 未变（tags 83 / status 39 / intents 25 / states 17 / events 43 / items 55 / auras 10） | 117/94/29/20/60/59/10 | 无重叠覆盖，分支为纯增量；**未被 main 覆盖** |
| `content/lang/{zh_cn,en}.ron` | 已含 **94** 个 `status.*.name/.desc`，集合与分支 94 **完全相等（差集均为空）**；`building.*.name` 12、`job.*.name` 12 | 未改 lang | 状态侧天然对齐；建筑/职业侧缺 9 键（P1-1） |
| `biomes.ron` 顺序 | 已按 `BIOME_KEYS` 重排（content-alignment P0-01） | 未改 biomes；`registry.biomes` 与 main 同序 | 合并后 `t6_content_pack_biome_order_matches_canonical_keys` 实测通过 |
| `creatures/batch1/35_dragon.ron` | 已改（显示名等） | 未触碰 | 无冲突 |
| `manifest.ron` | 141 文件 / 831,990 B / 真 sha256 / 含 lang+sm_dragon | 138 文件 / 642,451 B / TBD | 冲突，须用 main `build_manifest.mjs` 重生成 |
| `check_content.mjs` | 已重写（3,093 行变更；含 auras、faith shrine 检查、lang 无关检查） | 基于旧版改计数断言 | 整文件冲突，须取 main 版再移植 20/13 |
| `content_pack.rs` | 9 测试（含 V0-04 read_dir、投影、别名、onboarding 等） | 在旧 3 测试上 +1 | 自动合并成功，9/9 实测通过 |
| `crates/wb_sim/tests/content_bundle.rs` | `t2` 硬编码 `BuildingDef(`=12、`JobDef(`=12（L184/L188） | — | **合并后实测 FAILED**（P0-1） |

---

## 2. 正确性与数据质量（审校要点 ②）

### 2.1 registry 语义
- 新增 53 状态 + 2 别名、34 tags、4 intents、3 states、17 events、4 items、10 auras 逐项与 `synthesis/qa/content-abilities-effects-registry-addendum.md` §1–§3 和 `CONTENT_ABILITIES_EFFECTS.md` §8.7 一致；无重复、无空串；`tags` 字典序且 ≤128。
- `trample`/`surprise` 作为过渡别名登记、content 内当前 0 引用（仅为 docs `rules.sample.ron` R-36/R-49 预留）；不产生加载错误，但属长期遗留项（P2-5）。
- `auras` 10 项与 `wb_data::Registry.auras`（`#[serde(default)]` + 非空/去重校验）一致；分支未改 Rust，main 的 `registry_auras.rs` 4 测试与 `content_pack` 均通过。

### 2.2 引用一致性
- 状态引用：36/36 命中（含 6 个漂移状态 `enraged`/`frenzied`/`soothed`/`marked`/`trampled`/`surprised`）；`ApplyEffectTo(Other, ...)` / `ApplyEffect(...)` 参数与 `wb_data` 校验 0 error。
- `vector` 语义：`vector` 为疾病媒介标签，落到 `locust`、`bat`；与 `abilities_effects.sample.ron` 的 `Vector("locust")`/`Vector("bat")` 对应；content 规则暂未引用该 tag（待 abilities/effects 数据落地，符合预期）。
- 8 仪式建筑引用：信仰 8 个 id（`solar_order`/`moon_tide`/`forest_breath`/`dragon_covenant`/`mountain_oath`/`sleepers_whisper`/`hearth_ancestors`/`void_chaos`）全部存在于 `lore/faiths.ron`；种族 id（`human_hearth`/`lizardfolk`/`merfolk`/`elf`/`dragonkin`/`giantborn`/`dwarf`/`centaur`/`goblin`）全部存在于 `lore/races.ron`；群系 id 全部在 `registry.biomes`；`clam_pearl` 在 `registry.items`。
- 已知悬挂（同 D-12，扩展域无 Rust schema）：`buildings.tech` 新增 `organized_shrine`/`oral_tradition`（不在 `tech.ron` 12 项）；成本物品 `marble`/`obsidian`/`volcanic_glass`/`crystal`/`log` 不在 `registry.items`（其中 `log` 在既有 12 建筑已有 28 处引用，属既有口径）；`upgrade_to: Some("cathedral")` 不在 buildings.ron（既有条目亦如此）；`healer.buildings` 的 `infirmary`/`temple` 不在 buildings.ron。报告 §3 已按大类披露，但未逐条列新增项（P2-3）。

### 2.3 新建筑与设计总表（`CONTENT_BUILDINGS_ITEMS_TECH.md` §2.3.6 / §5 L1262）逐条对照
- `sun_altar`：2×2 / E2 / `organized_shrine` / 石10+大理石2 / 150 / 1·祭司 / 石1 / `cathedral` / 炉民城邦、蜥蜴人 / `solar_order` favor +4 —— 与表一致。
- `tide_shrine`：2×2 / E2 / 石8+木6+珍珠1 / 150 / 1·潮祭司→分支用 `priest` / `moon_tide` favor +4 / 海民 / 临海群系（shallow_sea/beach/river/lake）—— 基本一致；"渔村"未建模、jobs 用 `priest` 替代潮祭司。
- `grove_shrine`：2×2 / E1 / 木10+石2 / 130 / 精灵 / `forest_breath` favor 3 / `cathedral` —— 基本一致；表中工人为"记岁者"（`lorekeeper`，不在 jobs.ron），分支用 `priest`。
- `dragon_shrine`：2×2 / E2 / 石14+黑曜石6+火山琉璃1 / 200 / 龙裔 / volcano/mountain / favor 5 —— 一致（用 `priest`）。
- `stone_ring`：2×2 / E1 / 石16 / 140 / 巨民、矮人、半人马 / mountain/alpine/plateau / favor 3 —— 一致（表中萨满/霜歌者→`priest`）。
- `deep_pit`：1×1 / E1 / `stone_tools` / 石2 / 60 / 0 工 / 哥布林、矮人 / badlands+desert / `sleepers_whisper` favor 1 —— 近似（表"需邻接矿脉/废墟"，现用群系近似）。
- `cemetery`：1×1 / E0 / `oral_tradition` / 石2 / 30 / 0 工 / 全族 / `HazardResist(Plague,-100)`（= −10%，合表"瘟疫传播 −10%"）—— 额外加了 `Favor(hearth_ancestors, 1)`（表中未列，属合理补写但应登记）。
- `rift_stone`：1×1 / E3 / 黑曜石6+水晶2 / 90 / 0 工 / badlands+volcano / `void_chaos` favor 1 —— 一致；表中"亡国遗民、邪教徒"非 `lore/races.ron` 种族，分支 `races: []` 合理。
- 结论：结构与字段合法；替代/近似项属"现有 jobs/races/tech 表未落盘"下的务实选择，但**未在 README/报告登记为偏差**（P2-2）。

---

## 3. 与 main 的兼容/冲突（审校要点 ③）

在临时 detached worktree（`main@4f5525d` + `c5ac439`）实测：

### 3.1 冲突与自动合并
- **冲突 3 文件**：`content/tools/check_content.mjs`（整文件冲突：分支基于旧版，main 已重写）、`content/manifest.ron`（main 141 文件/真 sha256 vs 分支 138 文件/TBD）、`content/README.md`（多处文档段落）。
- **自动合并成功**：`crates/wb_data/tests/content_pack.rs`（main 9 测试 + 分支新增 1 测试共存；合并后 9/9 通过）、`content/registry.ron`、`content/buildings.ron`、`content/jobs.ron`、`content/creatures/*`、`content/rules/10_predation.ron`、`content/tools/author/*`。
- 冲突解决实测（临时 worktree）：取 main 版 `check_content.mjs` 并移植 `buildings 20 / jobs 13`（3 处）→ `node content/tools/check_content.mjs content` → **OK**；用 main 的 `build_manifest.mjs` 重生成 `manifest.ron` → **141 files / 841,071 B / tags 117 / buildings 20 / jobs 13**，`check_content` 校验通过。说明冲突可解且解法明确，但不能取分支旧版文件直接覆盖。

### 3.2 合并后测试实测（临时 worktree）
| 套件 | 结果 |
|---|---|
| `cargo test -p wb_data --test content_pack` | **9 passed / 0 failed**（含分支新增 `t6_content_registry_addendum_entries_and_vector_tags`、main 的 biome 顺序/投影/别名/onboarding 等） |
| `cargo test -p wb_data --test lang_pack` | **13 passed / 0 failed**（但见 P1-1：新建筑/职业无 lang 键，因 t03 仍断言 12/12 而未暴露） |
| `cargo test -p wb_sim --test content_bundle` | **25 passed / 1 failed**：`t2_real_load_dir_counts_match_content_pack_baseline` 在 `content_bundle.rs:182` 断言 `buildings.ron: count of BuildingDef(` left 20 right 12（随后 L188 `jobs.ron: JobDef(` 12→13 同因）。**P0-1**。把两处改为 20/13 后 `t2` 通过（实测）。 |
| `cargo test -p wb_sim --test content_alignment` | **6 passed / 0 failed** |
| node 门禁（解冲突后） | `check_ron_balance` 141 files / 841,071 B / 0 failed；`check_content` OK；`check_batch2` OK；`recompute_prey_of --check` 101/142/0/0 |

### 3.3 与 main 的本地化（`content-lang-pack`）
- main `zh_cn.ron`/`en.ron` 的 94 个 `status.*.name/.desc` 键集合与分支 `registry.status_effects` 94 项**完全相等**（无缺无多）→ 增补状态已天然被本地化覆盖。
- 但 `building.*.name` 仅 12、`job.*.name` 仅 12：新增 8 建筑的 `bld.sun_altar`/`bld.tide_shrine`/`bld.grove_shrine`/`bld.dragon_shrine`/`bld.stone_ring`/`bld.deep_pit`/`bld.cemetery`/`bld.rift_stone` 与 `job.healer` 在 `LocBundle::display_name` 下无键可解析（回退原 key/None）；`lang_pack.rs` t03 断言 `building.*.name==12`、`job.*.name==12` 需同步改 20/13。报告与 addendum §6 均未提及（P1-1）。

### 3.4 作者脚本可复现性（合并后实测）
在临时 worktree 运行 `node content/tools/author/build_pack.mjs content` 后 `git status` 有 **52 个文件被改写**：
- `content/rules/10_predation.ron` 的 `marked`/`surprised` 被**回退删除**（`data_rules.mjs` 未同步）；
- `content/creatures/batch2/31_mammoth.ron` 的 `trampled` 效果被回退（`data_creatures.mjs` 未同步）；
- `content/registry.ron` 头部 3 行增补注释被抹掉（内容一致）；
- 同时会覆盖 main 已有的 `biomes.ron` 顺序、`bat` diet/habitat、`dragon` 等直接修改（属 main 既有漂移，非本分支引入，但分支改过作者脚本后风险更显性）。
结论：`build_pack.mjs` 目前**不能**作为权威重生成入口；报告 §2.4 称"作者脚本同步"不完整（P2-1）。

---

## 4. 报告一致性（审校要点 ④）

`docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md` 与 `synthesis/qa/content-abilities-effects-registry-addendum.md` §6：
- 计数、文件清单、门禁结果、测试断言、被引用状态 36/36、未合入项与原因，与分支实测**逐项一致**（含"原 items 实为 55"的纠偏、"未改 wb_data"、"auras 已在 main"）。✅
- 主要**遗漏/过时**：
  1. 基线仍写 `main 46f4fda`，未说明与当前 main `4f5525d` 的差异与冲突文件（3 个）、main 新测试硬编码 12/12 会导致合并后失败（P0-1/P0-2）。
  2. 未提 main 的 lang 包：94 状态已对齐是利好，但 8 建筑 + `healer` 缺本地化键（P1-1）。
  3. §2.4 "作者脚本同步"未披露 `r03/r04` 与 `mammoth` 为手工编辑、`build_pack` 重跑会回退（P2-1）。
  4. 报告 §1 的 `138 files / 642,451 B` 仅对旧基线成立；合 main 后应为 `141 / 841,071`（重生成实测）。
  5. 8 建筑相对总表的替代/近似（`priest`、`cemetery` Favor 等）未登记（P2-2）。
  6. README D-05/D-21 仍留旧计数（status 39 / items 54 / state_tables 10 等）与 D-22 新计数并存（P2-4）。

---

## 5. 问题清单

### P0（2）
| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| P0-1 | 合并后 `main` 既有测试失败：`crates/wb_sim/tests/content_bundle.rs::t2_real_load_dir_counts_match_content_pack_baseline` 硬编码 `ext("buildings.ron","BuildingDef(",12)`、`ext("jobs.ron","JobDef(",12)`，实测 left 20/right 12 | 临时 worktree 实跑 `cargo test -p wb_sim --test content_bundle` → 25 passed / 1 failed；改 20/13 后 `t2` 通过 | 随合并提交把两处更新为 20 / 13（并检查无其他 12 硬编码，已全仓 grep 仅此 2 处 + lang_pack 断言） |
| P0-2 | 与 `main@4f5525d` 不能直接 merge：`content/tools/check_content.mjs`（整文件冲突）、`content/manifest.ron`、`content/README.md` 冲突；必须按 main 现状解冲突并重生成 manifest | `git merge-tree` / 临时 worktree 实测冲突；取 main `check_content.mjs` + 移植 20/13 + main `build_manifest.mjs` 重生成（141 files / 841,071 B）后全部 node 门禁 OK | 合并步骤：① 取 main 版 `check_content.mjs`，移植 `checkExtended` 计数 20/13、`checkManifest` exp 20/13、`expect` 20/13（可保留分支 `regExpect` 断言）；② `node content/tools/author/build_manifest.mjs content` 重生成 manifest；③ `content/README.md` 取 main 版合并 D-22/§10.8 与 §2 计数（141 文件 / 841,071 B） |

### P1（1）
| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| P1-1 | `content/lang/{zh_cn,en}.ron` 缺 8 建筑 + `healer` 名称（各 9 键×2 语）：`building.sun_altar.name`…`building.rift_stone.name`、`job.healer.name`；`lang_pack.rs` t03 仍断言 12/12，故未暴露；`LocBundle::display_name` 对 `bld.*`/`job.healer` 无命中 | main lang 建筑/职业键实测各 12；分支新增 8+1 个 loc 键 | 在合并/紧接修复提交补 9 键×2 语（zh：日坛/潮祠/林祠/龙祠/石环/深坑/墓地/裂隙石/医者；en 对应译名），并把 `lang_pack.rs` t03 断言改 20 / 13；或明确登记为 C1 待办并开任务 |

### P2（6）
| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| P2-1 | 作者脚本不同步手工改动：`data_rules.mjs` 无 `r03/r04` 新增效果、`data_creatures.mjs` 无 `mammoth.trample` 的 `trampled`；重跑 `build_pack.mjs` 回退 52 文件（含 main 的 biomes 顺序/bat/dragon 既有漂移），registry 头注释丢失 | 临时 worktree 运行 `build_pack.mjs` 后 diff | 同步 data_rules/data_creatures（或声明 RON 为权威、在 README/报告标注禁止重跑 build_pack）；报告 §2.4 如实说明 |
| P2-2 | 新建筑相对设计总表 §2.3.6 的替代/近似未登记：`tide_shrine`/`grove_shrine`/`stone_ring`/`dragon_shrine` 工人用 `priest`（总表为潮祭司/记岁者/萨满·霜歌者/焰祭司）；`cemetery` 新增 `Favor(hearth_ancestors,1)`；`deep_pit` 用 badlands/desert 近似"邻接矿脉/废墟"；`rift_stone` races 空；`tide_shrine` 未建模"渔村"、`grove_shrine` 未建模"不砍树" | 对照 `CONTENT_BUILDINGS_ITEMS_TECH.md` §2.3.6 与 `buildings.ron` | 在 README D-22/报告登记为偏差（C1 全量表/职业表落地后回填） |
| P2-3 | 扩展域悬挂引用新增项未逐条列出：`buildings.tech` 的 `organized_shrine`/`oral_tradition`、成本物品 `marble`/`obsidian`/`volcanic_glass`/`crystal`/`log`（`log` 在既有建筑已有 28 处）、`upgrade_to: cathedral`、`healer.buildings` 的 `infirmary`/`temple` | 独立引用扫描 | 报告 §3/README D-12 列新增悬挂清单（或 C1 全量表补 id） |
| P2-4 | README 旧计数残留：D-05 仍写 "status 39 / intents 25 / events 43 / items 54 / states 15 / state_tables 10"、D-21 仍写 "state_tables 10"、§2 合计 138/642,451（合 main 后 141/841,071） | `content/README.md` 对照实测 | 更新或标注"历史基线，最新见 D-22/§10.8" |
| P2-5 | 过渡别名 `trample`/`surprise` 已登记但 content 内 0 引用（仅服务 docs `rules.sample.ron` R-36/R-49）；无 StatusEffectDef 定义，长期保留易被误用 | 引用扫描 | 在 addendum/README 注明删除时机（R2 更新样例后移除），或下轮 addendum 清理 |
| P2-6 | 报告未注明 `cargo test --workspace`（1317 passed）本次审校未独立全量复跑；且报告日期/基线（main `46f4fda`）与当前 main 脱节 | 报告 §5 | 合并时以 main 为准重跑 workspace 并在合并提交信息/报告追加"合 main 实测"小节 |

---

## 6. 是否可合并与建议步骤

**不可按现状直接 merge main**（存在冲突 + main 测试失败）。但**分支内容本身质量高、声明真实**，解决 P0 后即可合并；建议在同一合并/修复提交中一并处理 P1-1：

1. `git merge feat/content-registry-addendum`（或 rebase 到 main `4f5525d`）。
2. 解冲突：`check_content.mjs` 取 main 版并移植 20/13（及可选 `regExpect`）；`manifest.ron` 用 main `build_manifest.mjs` 重生成；`README.md` 取 main 版并合入 D-22/§10.8/§2 计数。
3. 更新 `crates/wb_sim/tests/content_bundle.rs` L184/L188：`12→20`、`12→13`。
4. 补 `content/lang/{zh_cn,en}.ron` 9 键×2 语 + 更新 `lang_pack.rs` t03 计数（20/13）。
5. 重跑门禁：`node content/tools/{check_ron_balance,check_content,check_batch2,recompute_prey_of}.mjs content`；`cargo fmt --all --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test --workspace --locked`（重点 `wb_data` content_pack/lang_pack/registry_auras、`wb_sim` content_bundle/content_alignment）。
6. 可选：同步 `data_rules.mjs`/`data_creatures.mjs` 或声明 RON 权威；报告追加"合 main 实测"。

---

## 7. 验证记录（可复现）

- 分支 worktree（`content-registry-addendum @ c5ac439`，只读）：
  - `CARGO_TARGET_DIR=E:\rust\target-review-regadd cargo test -p wb_data --test content_pack --locked --offline` → **4 passed**（1m37s）。
  - `node content/tools/check_ron_balance.mjs content` → 138 files, 642,451 bytes, 0 failed。
  - `node content/tools/check_content.mjs content` → `ok: true, errors: 0, warnings: 35`，`check_content: OK`。
  - `node content/tools/check_batch2.mjs content` → OK (0 errors, 0 warnings)。
  - `node content/tools/recompute_prey_of.mjs content --check` → OK (101 species, 142 edges, 0 cycles)。
- 独立 Python 核对：registry 全表计数/重复/增补项/别名/排序、36 状态引用、8 建筑引用（faith/race/biome/item/tech）、main lang 94 状态集合相等、建筑/职业 lang 键 12/12。
- 临时 detached worktree（`main@4f5525d` + `c5ac439`，审校后 `git worktree remove --force` 已清理）：
  - 合并冲突：`content/README.md`、`content/manifest.ron`、`content/tools/check_content.mjs`；`content_pack.rs` 自动合并。
  - 解冲突后：`build_manifest.mjs` → 141 files / 841,071 B / tags 117 / buildings 20 / jobs 13；`check_content` OK；`check_ron_balance` 141/841,071/0；`check_batch2` OK；`recompute_prey_of` 101/142/0。
  - `cargo test -p wb_data --test content_pack --test lang_pack` → 9 passed + 13 passed。
  - `cargo test -p wb_sim --test content_bundle` → 25 passed / 1 failed（t2：BuildingDef 20 vs 12）；改 20/13 后 `t2` passed。
  - `cargo test -p wb_sim --test content_alignment` → 6 passed。
  - `build_pack.mjs` 重跑 → 52 文件被改写（`r03/r04 marked/surprised`、`mammoth trampled` 回退等）。

---

## 8. 修复复验（`content-registry-addendum-fix`，2026-12-18）

> 对象：`feat/content-registry-addendum` 已 `git merge main`（`main@ed70654`，含 `content-lang-pack`/`content-alignment-fix`/`v0-04 content-bundle`），修复提交见 game 仓该分支最新 commit（不 push/不 merge main）。工作树 `game-worktrees/content-registry-addendum`。

| 审校项 | 处置 | 复验结果 |
|---|---|---|
| **P0-1** `content_bundle` t2 硬编码 12/12 | `crates/wb_sim/tests/content_bundle.rs`：`BuildingDef(` 12→**20**、`JobDef(` 12→**13**（断言未削弱） | `wb_sim --test content_bundle` **26 passed / 0 failed**（t2 通过） |
| **P0-2** 3 文件冲突 + manifest 重生成 | `check_content.mjs` 取 main 版 + 移植 `checkExtended` 20/13、`checkManifest` exp 20/13、`expect` 20/13 + `regExpect`（tags 117/status 94/events 60/intents 29/states 20/items 59/auras 10）；`manifest.ron` 用 main `build_manifest.mjs` 重生成；`README.md` 取 main 版 + D-22..D-25/§2/§8/§10.8 | 3 冲突全解；manifest **141 files / 841,919 B / tags 117 / buildings 20 / jobs 13**；`check_content` **OK（errors=0, warnings=37）**；`check_ron_balance` 141/841,919/0；`check_batch2` OK；`recompute_prey_of` 101/142/0 |
| **P1-1** lang 缺 8 建筑 + healer 9 键×2 | `content/lang/{zh_cn,en}.ron` 补 `building.{sun_altar,tide_shrine,grove_shrine,dragon_shrine,stone_ring,deep_pit,cemetery,rift_stone}.name` + `job.healer.name`（zh 日坛/潮祠/林祠/龙祠/石环/深坑/墓地/裂隙石/医者；en Sun Altar/Tide Shrine/Grove Shrine/Dragon Shrine/Stone Ring/Deep Pit/Cemetery/Rift Stone/Healer）；1398→**1407 键/语言**（zh/en 键集相等）；`lang_pack.rs` t03 断言 building 20 / job 13 | `wb_data --test lang_pack` **13 passed**（含 t04 全量 loc 解析） |
| **P2-1** 作者脚本不同步 | `data_rules.mjs` 同步 `r03`/`r04` 的 `marked`/`surprised`；README D-25/§10.8 声明 RON 权威、勿用 `build_pack.mjs` 覆盖 main 既有内容（batch2/`mammoth.trampled` 不在生成范围） | 已修+已登记 |
| **P2-2** 新建筑替代/近似未登记 | README 新增 **D-23**（`priest` 替代、`cemetery` Favor、`deep_pit` 群系近似、`rift_stone` races 空、未建模渔村/不砍树） | 已登记 |
| **P2-3** 新增悬挂引用未逐条列 | README **D-12** 增补「增补新增悬挂项（逐条）」（`organized_shrine`/`oral_tradition`、`marble`/`obsidian`/`volcanic_glass`/`crystal`/`log`、`cathedral`、`infirmary`/`temple`） | 已列出 |
| **P2-4** README 旧计数残留 | §2 计数/目录树/字段对照更新；D-05 标注历史基线；D-21 total_bytes 更新；§8 最新实测；L261 `117 tags` | 已更新 |
| **P2-5** 过渡别名 0 引用 | README 新增 **D-24** 注明 R2 更新样例后移除 | 已登记 |
| **P2-6** workspace 未全量复跑/基线脱节 | 报告头部基线更新 `main@ed70654`；§8 记录合 main 实测 | 已更新 |

**门禁实测**（`CARGO_TARGET_DIR=E:\rust\target-regfix`）：
- `cargo fmt --all --check` OK；`cargo clippy --workspace --all-targets --locked -- -D warnings` OK（0 warning）。
- `cargo test --workspace --locked`：**75 个 test-result 组 / 2220 passed / 0 failed / 16 ignored**。
- `wb_data`：`content_pack` 9/9、`lang_pack` 13/13、`registry_auras` 4/4；`wb_sim`：`content_bundle` 26/26、`content_alignment` 6/6。
- `wb_headless validate-content`：本 main（`ed70654`）尚无该子命令，未运行；由 `wb_data` 真实加载测试覆盖（errors=0、warnings=44）。
- node：`check_content` OK（0 err / 37 warn；规则镜像 35 + main faiths 2）、`check_batch2` OK、`check_ron_balance` OK（141 / 841,919 B / 0 failed）、`recompute_prey_of --check` OK（101 / 142 / 0 / 0）。

**复验结论**：P0×2 已修、P1×1 已修、P2×6 全数处理（P2-1 脚本同步+声明、P2-2/3/4/5 文档登记、P2-6 实测记录）；全量门禁通过。**可合并 main**（由主进程执行合并/推送）。
