# I6 `content/` 内容包工程审校报告（task `i6-content`，commit `0f4eb17`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-content`，分支 `feat/i6-content`，commit `0f4eb17`（父 `b210788`；`git merge-base main HEAD == b210788`；观测期间 game `main` 为 `5e37b6e → a74f142/4d45329`，含 `merge(I2)`）。
> 改动面：`content/**`（87 个新增文件：78 个 `.ron` + `README.md` + 2 个 check 脚本 + 6 个 author 脚本）+ `docs/I6_CONTENT_REPORT.md`（141 行），共 88 文件 +10,934 行。未改任何 Rust/Cargo/CI/其他 docs。
> 审校方式：**只读**审查全部文件 + `git show/merge-tree`；不修改代码、不做 git 写、未访问 `repos/`。独立复跑 `content/tools/check_ron_balance.mjs` 与 `check_content.mjs`；另写独立 Python RON 解析器（`E:/rust/qa-i6-content/ron.py` + `qa_check.py`，不依赖作者脚本）做全量计数/唯一性/引用核验；并**实际调用 main 的 `wb_data::load_dir`**（在仓库外 scratch 目录 `E:/rust/qa-i6-content/wb-main` 用 `git archive 5e37b6e` 提取 wb_data，配 `examples/qa_content.rs`，对按 `content/README.md` §6 映射后的 `content` 数据根运行）做 Rust 侧终审（仅写 scratch，`i6-content` worktree `git status` 为空）。
> 环境：`rustc/cargo 1.100.1`；`CARGO_HOME=E:\rust\cargo`；`CARGO_TARGET_DIR=E:\rust\target-qa-i6content`（未写 C 盘）。main 的 `crates/wb_data/src` 与 i2-wbdata 审校修复 commit `7b85130` 逐字节一致（`git diff --quiet` 无输出）。

---

## 0. 结论与评分

**结论：不通过（Blocked，需修复 P0 后再合）。** 内容包的规模、结构、计数、蓝图出处与自检脚本的工程化程度都相当扎实（96 条规则全部在闭集内、13 个 lore 域与样例逐字一致、onboarding 与样例正文逐字一致、biomes 26 条与 03 §4.10 完全对齐），但**按 main 当前 `wb_data`（含 i2 审校修复后的 `RecipeDef` v2）原样合并后 `wb_data::load_dir` 解析失败：`

```text
ok=false errors=43 warnings=35
  E-PARSE-CREATURE: 41   （全部 41 个生物文件在 social 行解析失败 → creatures defs=0 concrete=0）
  E-PARSE-CONTENT:  1    （recipes.ron 在 station 行解析失败 → recipes=0）
  E-REF-SPECIES:    1    （级联：r34_alpha_hunt Variant(def:"wolf") 因 creatures=0 找不到 wolf）
  W-RULE-CONST:     8    （8 条 Template，预期内）
  W-RULE-NO-SUBJECT-TAG: 27（报告未预期的额外警告）
```

两处根因都很明确、修复量小（作者生成器 2 处 + 重跑；再同步 `check_content.mjs` 与 README/报告）：
1. **P0-1**：`Social.cohesion/separation/alignment` 在 Rust schema 里是 `i32`（原始 Q12 位，`0..=4096`），内容写成十进制小数（`0.3`）→ 41/41 生物 `E-PARSE-CREATURE`。作者侧镜像 `check_content.mjs:1078` 把它当成 `0..1` 小数校验，所以自检给了假绿。
2. **P0-2**：main 的 `RecipeDef` 已在 i2 审校修复 `7b85130`（20:45，晚于本提交 20:40）改为 `facility: String` + `inputs: Vec<Consume>` + `work_ticks` + `byproducts` …；内容仍按旧 schema 写 `station: Some("mill")` + `inputs: [("grain", 2)]` + `time_ticks` → 12 条配方整文件 `E-PARSE-CONTENT`。

在 scratch 副本上仅做上述两处机械改写后复跑：**`ok=true, errors=0, warnings=35`（8 W-RULE-CONST + 27 W-RULE-NO-SUBJECT-TAG）**，`creatures defs=41 concrete=75（41+34 变体）rules=104 biomes=26 powers=52 goods=16 recipes=12`。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 与 wb_data schema 对齐 | 4.5 | **FAIL**：两处阻塞（生物 social 类型、配方新 schema）；其余 CreatureDef/RuleDef/Registry/BiomeDef/PowerDef/GoodDef 全部通过真实 `load_dir` + `validate_all`；扩展域无 Rust 类型属已知缺口。 |
| 2. 计数与覆盖 | 8.5 | **PASS（附注）**：41/96+8/26/16/12/52/13/14/122/12-12-12/41 全部与 manifest 与报告一致；id 唯一、无悬空（在 wb_data 校验域内 0 E-REF）；lineage 41 对齐、12 条 evolve_from 无环；附 eel LOD 与 24 处 prey_of 与 04 §9 表的差异。 |
| 3. 质量与诚实性 | 6.0 | **PARTIAL**：脚本可跑、器质性可复现、lore/onboarding/buildings/jobs 逐字一致；但自检镜像对新 schema 失真（假绿）、报告"预期 0 error/仅 8 warning"与"R-01..R-96 主题映射/约 20 条改写"不实（实际 47/96 同参数对应、2/96 同号、49/96 改写或重号、约 30+ 样例主题缺失）。 |
| 4. 可合并性 | 8.0 | **PASS（附条件）**：仅新增 `content/**` + 1 份 docs，`merge-tree main feat/i6-content` 无冲突；先合 i6-content（并先修 P0），再让 `content-batch2` 基于新 main 重放（batch2 也带同一 social 小数缺陷与旧配方格式）。 |
| **总评** | **6.6 / 10** | 内容骨架优质、可修；修完 P0-1/P0-2 并同步报告/镜像脚本后即可合并。 |

**复核（本地实跑，只读）**：`node content/tools/check_ron_balance.mjs content` → `78 files, 416844 bytes, 0 failed -> OK`（exit 0）；`node content/tools/check_content.mjs content` → `ok=true, errors=0, warnings=0`（exit 0）；独立 Python 解析 78/78 文件成功、独立计数/引用 0 错；Rust `wb_data::load_dir`（main 5e37b6e）原始包 → `errors=43 warnings=35`，scratch 补丁包 → `errors=0 warnings=35`；对旧 i2（`acef8b6`）跑原始包 → `errors=42`（41 生物 + 1 级联 ref；recipes 12 条可解析）。复核后 `i6-content` worktree `git status --short` 为空。

---

## 1. 检查项 1：与 schema 对齐 —— **FAIL（P0×2）**

### 1.1 实测：main `wb_data::load_dir`（5e37b6e，与 `7b85130` 同一源码）对映射后的 content 数据根

映射按 `content/README.md` §6：`schema.ron`、`registry.ron` 到 root；`creatures/`、`rules/` 递归；`biomes.ron→biomes/10_core.ron`、`powers.ron→powers/10_core.ron`、`goods.ron→goods/10_core.ron`、`recipes.ron→recipes/10_core.ron`（共 56 文件）。

| 运行 | errors | warnings | creatures | rules | biomes | powers | goods | recipes | 结论 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 干净 main（5e37b6e）原始 content | **43** | 35 | **0** | 104 | 26 | 52 | 16 | **0** | **FAIL（阻塞）** |
| 旧 i2（acef8b6，本任务写作时的 i2 HEAD）原始 content | 42 | 8 | 0 | 104 | 26 | 52 | 16 | 12 | FAIL（生物只此一项） |
| 干净 main + scratch 补丁（social→整数；recipes v2 字段） | **0** | 35 | 41（75 concrete） | 104 | 26 | 52 | 16 | 12 | **PASS** |

错误明细（`wb_data::load_dir` 实测输出）：
- `E-PARSE-CREATURE ×41`：`creatures/batch1/01_deer.ron:30:59 … 41_person.ron:…` 全部为 `RON 解析/serde 失败: Expected comma`，位置都在 `social: (… cohesion: 0.3 …)` 行（fish/salmon 等在 `:29`，其余 `:30`）。
- `E-PARSE-CONTENT ×1`：`recipes/10_core.ron:9:14 … Expected string`（`station: Some("mill")`）；若只把 `station` 改成 `facility`，下一个错在 `10:15 … Expected identifier`（`inputs: [("grain", 2)]` 应为 `Consume(kind: "grain", qty: 2)`）。
- `E-REF-SPECIES ×1`：`rules/30_group_territory.ron [r34_alpha_hunt] @ source.Variant.def: 引用了不存在的生物 species "wolf"` —— **级联**（creatures 解析失败，物种表为空）；补丁后消失，**不是独立缺陷**。

### 1.2 P0-1 生物 `social.{cohesion,separation,alignment}` 类型失配（全部 41 文件阻塞）

- schema：`crates/wb_data/src/schema/creature.rs:568-585` `Social { … pub cohesion: i32, pub separation: i32, pub alignment: i32, … }`（注释写"Q12 0..=1"，但**字段类型是裸 `i32`**，不是 `Q12` newtype）；`crates/wb_data/src/validate.rs:1621-1632` 校验 `0..=4096`（Q12 原始位）。
- i2 自带样例按原始位写：`crates/wb_data/data/creatures/10_deer.ron:10` `cohesion: 1300, separation: 1800, alignment: 900`。
- 内容按"Q12 作者层小数"写：`content/creatures/batch1/01_deer.ron:30` `cohesion: 0.3, separation: 0.45, alignment: 0.2`（41 文件全部含至少一个这类小数；三字段共 123 处，其中 81 处是小数字面量；`16_fish.ron:29`、`35_dragon.ron:30` 等）。
- 根因两处：`content/tools/author/data_creatures.mjs:799`（渲染器原样输出 `c.social[3..5]` 小数；数据表 `:28` 起也是小数）；`content/tools/check_content.mjs:1078`（`numIn(s.f[k], 0, 1, …)` —— 把这三个字段当 0..1 小数，故假绿）。
- 注意：`i2` 自身文档 `docs/SCHEMA_CREATURE_RULES_DRAFT.md:109` 写 `cohesion: Q12` 且 validate 提示串（`validate.rs:825`）写 `∈ [0,1]`，但**类型/校验实现是 `i32` 原始位**；以可解析的 Rust 类型为准 → 内容侧修（`Math.round(v*4096)`），或请 i2 owner 改 `Social` 为 `Q12` 并同步改为小数语义（两者择一，必须在合并前一致；建议内容侧修，改动最小且不动 i2 样例/测试）。
- 该偏差**未列入** `content/README.md` §7 的 18 项（D-04 ② 只说"补 social.{cohesion,separation,alignment}"，报告 §2 写"镜像校验通过"不成立）。

### 1.3 P0-2 `recipes.ron` 对 main `RecipeDef` v2 失配（12 条阻塞）

- main schema：`crates/wb_data/src/schema/content.rs:421-464` `RecipeDef { id, facility: String (serde alias "station"), tech: Option<String>, inputs: Vec<Consume>, outputs: Vec<(String,u16)>, byproducts: Vec<(String,u16,u16)>, work_ticks: u32 (alias "time_ticks"), skill: Option<(String,u8)>, tool: Option<String>, batch_max: u16, spoil_ticks: Option<u32>, quality_from_skill: bool, conditions: RecipeConditions, good_equiv: Option<String>, tags }`；`Consume { kind, qty, optional }`（`:374-383`）。
- 内容（按旧 schema `acef8b6` 的 `station: Option<String>` / `inputs: Vec<(String,u16)>` / `time_ticks: u32` 写）：`content/recipes.ron:9` `station: Some("mill")`、`:10` `inputs: [("grain", 2)]`、`:12` `time_ticks: 40`、`:13` `spoil_ticks: 0`。
- `station` 的 serde alias 只改字段名，值必须是 `String`，`Some("mill")` 直接报 `Expected string`；`("grain", 2)` 不是 `Consume` 结构体。
- 根因/修复点：`content/tools/author/build_pack.mjs:123-135`（`station: Some(...)`、`inputs: [(i,n)]`、`time_ticks`）；`content/tools/check_content.mjs:425-437`（仍按旧字段集与元组 `inputs` 校验 → 假绿）。改法：`facility: "mill"`、`inputs: [Consume(kind: "grain", qty: 2)]`、`work_ticks: 40`（`time_ticks` alias 亦可用）；`spoil_ticks` 现在是 `Option<u32>`（`None` = 取产物定义；旧 `0` 语义建议按新 schema 明确为 `None` 或 `Some(0)`）；`saw_plank` 的 `straw@250‰` 现在可用 `byproducts: [("straw", 1, 250)]` 还原（旧 D-07 的"并入 outputs"可撤销）。
- 偏差未列入 README §7：`D-07`（`README.md:248`）仍描述旧 schema（"schema RecipeDef 仅 station/inputs/outputs/time_ticks/spoil_ticks/tags"），这是**过时且阻塞**的。

### 1.4 其余 wb_data 类型 —— PASS（修复 P0 后实测 0 error）

- **CreatureDef / RuleDef / RuleFile / Registry / ContentSchema / BiomeFile / PowerFile / GoodFile / RecipeFile**：在 scratch 补丁包上 `ok=true, errors=0`（`validate_all` 全过；无 `E-*`，无 `W-LINT-*`）。41 生物展开 75 concrete（41 + 34 个 `pale` 变体；person 无变体、3 阶段；6 神话无变体/0 阶段、`reproduce.mode: none`、`state_table` 在 `registry.state_tables` 内、`immune ≥ 2`、`lod_class: Hero`、`myth_tier: 3`）；104 规则（96 内容 + 8 模板）全部通过闭集/引用/区间校验；`Derived(from: tpl_*)` 9 条全部命中模板；`Variant(def:"wolf")` 1 条在生物可加载后有效。
- **Registry**：15 列表无重复；`tags 83 ≤ 128`；`biomes 26` 与 `biomes.ron` 完全一致且顺序 = 03 §4.10 priority 0..250（`rocky_wasteland` 置首，16 陆地 + 10 水体/冰/湿地）。
- **Goods 16**：无 potion；category 在闭集；`base_value` 是 T0 基准价 ×100/4096 的 centi-grain 近似（Grain 4096→100、Bread 10240→250、Weapon 57344→1400 … 16 项全部核对一致）；`stack_max` 与蓝图文档个别不同（见 P2-5）。
- **Powers 52**：41（A6+B10+C13+D12）+ E10 + nuclear；kind 5 枚举；`base ≤ max ≤ 64`；params ≤4 且 min≤default≤max；与 `onboarding.ron` 的 52 条 tooltip id 一一对应（51 + optional 1）。D-08 的半径钳制数值逐条核对属实（30/45/55/60/64 等）。
- **扩展域**（`weather/hazards/lore/buildings/tech/jobs/species/onboarding/manifest`）：main 无对应 Rust 类型，`load_dir` 不加载（`W-UNKNOWN-FILE` 只在把根文件放进 root 时出现；README §6 已说明）。结构/计数/引用经独立解析器核验通过；对蓝图样例的对齐见 §3。

### 1.5 README §7"18 项偏差"完整性 & 阻塞清单

逐项核验结果：**多数属实**（D-01/D-02 群系/tags；D-03 BiomeDef 无 priority；D-04 ①-⑨；D-05 ①-⑦；D-06 价格单位；D-08 半径钳制/5 类映射/合并 pause_step_speed；D-11 lore 别名与子集；D-12 tech.requires 裁剪 6 条——逐条核对与样例仅此 6 处不同；D-13 onboarding 正文逐字一致；D-14 布局；D-15 lineage；D-16 不并载；D-17 部分）。**不完整/不准确项**：

| 缺失/错误的偏差 | 级别 | 说明 |
|---|---|---|
| 生物 `social.{cohesion,separation,alignment}` 写成小数，而 schema 是 `i32` Q12 原始位 | **P0（阻塞）** | 41/41 文件 `E-PARSE-CREATURE`；见 §1.2 |
| `recipes.ron` 仍是旧 `RecipeDef`（`station: Some` + 元组 `inputs` + `time_ticks`），main 已为 `facility` + `Vec<Consume>` + `work_ticks` + `byproducts` | **P0（阻塞）** | `E-PARSE-CONTENT`；见 §1.3 |
| 27 条 `W-RULE-NO-SUBJECT-TAG` 警告未列（报告 §3 "唯一非错误性诊断：8 条 W-RULE-CONST"、README §5 "其余 0" 不实） | P2 | 修复 P0 后实测 warnings=35；27 条规则顶层正合取无 subject 标签，复合倒排退化 wildcard 桶 |
| `weather.ron` 的 `thunderstorm` 缺 `storm: 255`（21 fusion-notes §1.2 样例有，21 主文 `weather_step` 用 `def.storm`） | P2 | `weather.ron:24`；13 个 `WeatherDef` 均无 `storm` 字段 |
| `hazards.ron` 相对 21 fusion-notes §2.3 样例结构改写：参数类嵌进 `param_classes: (...)`、事件类 `event_classes: (...)`（样例为顶层 `volcano:`…）、`crop_mult`/`resilience_weights` 用 list-of-pairs（样例为 RON map）、新增 `hazard_kinds` 14 列表；`Plague` 的 `param_class: "plague"` 实体在 `event_classes` 下 | P2 | 无 Rust schema，可自定；D-10 只说"按 §2.3 定义 … param_classes 9 + event_classes 2"，未明说这些结构改写 |
| `prey_of` 与 04 §9"天敌"列 24/40 种不同；eel LOD `Individual` vs 04 §9 的 1（Herd）；`goods.stack_max` 4 项与蓝图 §1.2 不同；部分神话 HP 与 20 章总表不同 | P2 | README §3.1 称 prey_of 与 04 §9"一致"不准确（实为按 diet `Prey()` 反向推导，自洽 0 不一致，但 04 表列更保守且有自身不一致）；见 §2/§3 |
| 扩展域悬挂引用（building.tech 5、job.buildings 12、building.jobs 5、building.upgrade_to 7、recipe station 6、tech.unlocks 另含 20 个 items）未逐项列出 | P2 | D-12 只提"unlocks 中仍引用全量表的建筑/配方/职业 id" |
| 31/96 条规则引用的 17 个 tag 在 batch1 任何物种上都不存在（`carrion/cleaner_fish/fearless/flammable/holy/host/immune_plague/insect/leader/pack_mate/parasite/parent/plant_like/swarm/undead/venomous/young`）；D-17 只提了 4 个（cleaner_fish/parasite/host/insect） | P2 | batch2（另一分支）后仍有 10 个无载体（carrion/cleaner_fish/flammable/host/immune_plague/leader/pack_mate/parasite/parent/young） |
| `lore/myths.ron` 4 条（phoenix/treant/solar_avatar/storm_avatar）引用 `sm_phoenix/sm_treant/sm_avatar_solar/sm_avatar_storm`，不在 `registry.state_tables`（仅 6 个 batch1 神话的 `sm_*`），且无对应 CreatureDef | P2 | lore 无 Rust schema；跨表一致性待 C1 |
| manifest `manifest.ron` 自条目 `bytes: 0`（实际 10,836）、`total_bytes: 431844` 不含自身（实际 78 文件 442,680）；`lore/constants.ron count: 0`；`check_ron_balance` 报的 "416844 bytes" 是 JS 字符串长度（字符数）不是 UTF-8 字节 | P2 | `manifest.ron:28,79,108`；README "~417 KB" 同 |
| 规则编号 ≠ 样例 R-nn；D-18 "约 20 条改写"严重低估 | **P1** | 见 §3.2 / P1-2 |

**阻塞清单（合并后 `wb_data::load` 解析失败）**：仅 **P0-1（生物 social 整数化）** 与 **P0-2（recipes 新 RecipeDef）**；两者修掉后 `E-* = 0`。`E-REF-SPECIES(wolf)` 随 P0-1 消失。

### 1.6 "约 20 个 sample DSL 原子未入闭集"风险

- 在作者基线 i2 `acef8b6` 上，`rules.sample.ron` 用到而 `dsl::atoms` 未定义的标识符共 **22 个**（`AddFaithFavor, CacheSeed, CarryOff, ClearCellFlag, DamageCrop, DamageStructure, Dice, FelledChance, FreezeCell, GrazeCell, HasFlag, HasTrait, ModifyCarry, PlaceStructure, PlantSeed, ReduceArmor, Relative, SetCellFlag, SetMounted, ShakeCamera, SwallowVessel, Thirst`）——与报告"约 20"相符。
- main 的 i2 审校修复 `7b85130` 已新增 15 个（`HasFlag, HasTrait, InShade, EventArgEq, DamageDice, ReduceArmor, FreezeCell, GrazeCell, DamageCrop, FelledChance, PlaceStructure, ModifyCarry, SetCellFlag, CacheSeed, PlantSeed`）。**main 上仍缺的 sample 原子只剩 9 个**：`AddFaithFavor, CarryOff, ClearCellFlag, DamageStructure, SetMounted, ShakeCamera, SwallowVessel, Thirst, Relative`（`Dice` 是类型不是原子）。
- **风险结论**：内容规则 0 处使用闭集外原子（独立核对主 `atoms.rs` 变体表 0 缺失，Rust 104 条解析通过），**不阻塞**。但内容未使用任何新增的 15 个原子；D-05 ③ / 报告 open #4 的列表已过时（例如 `GrazeCell/DamageCrop/FelledChance/CacheSeed/PlantSeed/FreezeCell/PlaceStructure/ModifyCarry/ReduceArmor` 现在都已可用，可回补 R-56..R-61、R-63、R-66、R-73、R-86 的原语义）。建议 C1 重排，不作为合入门禁。

---

## 2. 检查项 2：计数与覆盖 —— **PASS（附注）**

独立解析器（`qa_check.py`，不依赖作者脚本）结果与 `manifest.ron`、`docs/I6_CONTENT_REPORT.md`、`content/README.md` 三方一致：

| 项 | manifest/报告 | 独立核验 | 备注 |
|---|---:|---:|---|
| creatures | 41（41 文件；Grazer 11 / Predator 10 + Apex 9 / Omnivore 4 / FilterFeeder 3 / Scavenger 3 / Sapient 1；Stat 10 / Herd 9 / Individual 16 / Hero 6） | 41；11/10+9/4/3/3/1；10/9/16/6 | 41 = 04 §9 首批 40 + `person`；41 全过 Rust（补丁后），34 变体、75 concrete |
| rules | 96 内容 + 8 模板（9 文件；Handwritten 86 / Derived 9 / Variant 1） | 96 + 8；86/9/1 | 每文件 12/12/10/10/16/14/12/10=96 ✓；`when: True` 仅模板 ✓ |
| lineage | 41；12 条 evolve_from；无环 | 41；12；无环、父存在 | id 集合 == 物种 id 集合 ✓ |
| biomes | 26；priority 升序、rocky_wasteland 首位 | 26；顺序 == registry == 03 §4.10 表 | 小写蛇形 ✓；forage/tags 全在 registry ✓ |
| goods | 16；无 Potion | 16；无 potion；category 6 闭集内 | base_value 与 T0 价表 16/16 对上；stack_max 4 项与蓝图不同（P2-5） |
| recipes | 12 | 12；items 全在 registry.items | 但旧 schema 阻塞（P0-2） |
| powers | 52（41+10+1）；base≤max≤64；params≤4 | 52；A6+B10+C13+D12+E10+nuclear；与 onboarding 52 id 一一对应 | `nuclear` tags `optional_disabled` ✓ |
| weather | 13 + 10 cells | 13（id/kind 0..12 齐）+ 10；13 项数值逐项对上 21 §1.1 表（season_odds ×10、sight_q12） | 缺 `storm` 字段（P2-2） |
| hazards | 14 + 9 param_classes + 2 event_classes | 14（code 0..13、名与 21 枚举一致）+ 9 + 2 | 参数数值与 §2.3 样例一致；结构差异见 P2-3 |
| lore | 122（era 7/race 12/faith 12/deity 14/blessing 12/festival 8/myth 8/doom 5/story 10/chronicle 8/name_base 8/origin 6/narrative 12） | 122；各域 id 唯一；13 域条目与 `lore.sample.ron` 逐字一致（含 constants/calendar 数值） | 满足任务口径（12/12/14/12/8/8/5/10–12/8/8–12/7） |
| buildings/tech/jobs | 12/12/12 | 12/12/12；building/job 与样例逐字一致；tech 仅 6 处 requires 裁剪（D-12 属实） | |
| onboarding | 12 步 / 51+1 tooltip | 12 步；51 + 1 optional；正文与 `onboarding.sample.ron` 一致 | `README §2` 写 "52 tooltips" 实为 51+1（口径可接受） |
| registry | 15 表；tags 83 | 无重复；tags 83 ≤ 128 | |
| .ron 文件 | 78 | 78；manifest 文件清单 78/78 一一对应（无缺无多） | `sha256: "TBD"` 占位（已披露） |

**覆盖附注**：
- **12 类目**：本 commit 的 41 条是 04 §9 首批 40 + person，**不覆盖** `CONTENT_BESTIARY_EXPANDED` 的 12 主类目（D–L 幻想/亡灵/元素/巨兽/神祇/恶魔/智慧种族等）；12 类目由 `feat/content-batch2`（另一分支 60 条）承担；报告 §5/#7 与 D-17 已说明缺少 cleaner_fish/parasite/host/insect 等，属 batch2 范围。
- **04 §9 对照**：40 个 id 全齐、habitat 40/40 一致（cave 物种用宿主群系 + `layers: Cave` 一致）；LOD 仅 **eel** 一处不同（04 表 LOD=1/Herd，内容 `22_eel.ron:9` Individual）；`diet` `Prey()` 集合 40/40 与 04 表一致；`prey_of` 与 04 表"天敌"列 **24/40 不同**（因按 diet 反向推导：如 deer 多出 croc/person/roc，hare 少 dragon，ibex 只余 roc，bison 为空；内容自洽 41/41，0 不一致）。
- **sample 对照**：`creatures.sample.ron` 62 条与内容 41 条同名 id **13 个**（✓ D-04 ⑥）；同名物种 HP 多数一致（deer 65、hare 14、sheep 70、bison 140、bat 12、octopus 45、kraken 3200、roc 3000、eagle 55），部分不同（boar 90 vs 85、wolf 50 vs 45、bear 160 vs 150、cyclops 2400 vs 1400、jiao 2400 vs 2200、vulture 1800 vs 1300）；README D-04 ⑥ 已声明"其余数值按测试组 archetype"（但未给差异清单）。

---

## 3. 检查项 3：质量与诚实性 —— **PARTIAL**

### 3.1 语法/脚本/自检可信度

- `check_ron_balance.mjs`：78 文件，括号/引号/注释配平 0 fail；独立 RON 解析器（含 struct/enum/Some/注释/嵌套命名元组/`{}` map，tech.ron 有 map 语法）78/78 解析成功。**语法本身 OK**。
- `check_content.mjs`（1391 行 mini-RON）：能跑、`ok=true, errors=0, warnings=0`，但**镜像失真**（P1-1）：
  1. `:1078` 把 `social.cohesion/separation/alignment` 当 `0..1` 小数，与 Rust `i32 0..=4096` 不符；
  2. `:425-437` 按旧 `RecipeDef`（`station` / 元组 `inputs` / `time_ticks`）校验，与 main 新 schema 不符；
  3. 不模拟 `W-RULE-NO-SUBJECT-TAG`（27 条）与 `W-RULE-CONST`（8 条），所以"warnings=0"与 Rust 实测 `warnings=35` 不符；
  4. 未解析 onboarding（报告 open #9 已披露）。
  因此**"自检通过"不能作为 wb_data 可加载的证据**；作者未跑过 Rust 解析（报告 §3 已如实写明"未运行 Rust 侧解析"）。
- 生成器：`build_pack.mjs`（组 pack，`:123-135` 旧配方格式、`:302` 写 `tools/author/_stats.json` 未入库）、`build_lore.mjs`（要求 blueprint 数据目录参数，逐字抽取，reproducible）、`build_manifest.mjs`（bytes 用 `Buffer.byteLength`，但把 `manifest.ron` 自身写 0）。生成器可重跑是优点，但生成器两处 bug 直接导致 P0。

### 3.2 内容质量与蓝图一致性（抽样 15+ 对照）

- **lore**：13 个域条目与 `lore.sample.ron` **逐字一致**（用独立解析器规范化比对 = IDENTICAL）；`constants.ron` 的 `lore_constants`/`calendar` 数值一致（仅包成匿名元组，省掉 `LoreConstants(...)`/`CalendarDef(...)` 类型名）。`red_dragon`↔`dragon` 别名、races≠species 已披露。`myths` 的 4 个 state_table 未登记（P2-6）。
- **buildings/jobs/tech**：buildings/jobs 与 `items_buildings_tech.sample.ron` 逐字一致；tech 仅 6 条 requires 裁剪（逐条吻合 D-12）；`tech.unlocks`/`building.tech`/`job.buildings` 等悬挂引用见 P2-7。
- **onboarding**：从 `OnboardingPack(` 起与样例正文一致；52 条 tooltip 与 `powers.ron` 52 个 id 完全相同，group 分布 A6/B10/C13/D12/E10/optional 1 与 21 章口径一致。
- **weather**：13 个 WeatherDef 的 cloud/precip/temp_c/wind_mult/sight_q12/moist/snow/fire_mult/season_odds/duration/default/ease 与 21 §1.1 表逐项核对一致（抽查 clear/fog/rain/thunderstorm/gale/cloudy/overcast/snow/blizzard/drought/coldwave/heatwave/sandstorm 全部对上）；仅缺 `storm` 字段（P2-2）。10 个 `CellParams` 与样例一致。
- **hazards**：14 个 HazardKindDef code 0..13 与 21 枚举顺序/名一致；9 类参数结构与数值与 §2.3 样例一致（字段级 diff 无值差）；`natural_yearly_rolls`/`crop_mult`/`resilience_weights` 数值一致（后两者改成 list-of-pairs）。
- **powers**：52 项与 21 fusion-notes §4 的默认半径/冷却/参数范围逐项一致（抽查 raise/rain/fog/lightning/quake/volcano/tsunami/flood/meteor/tornado/hurricane/plague/locust/spawn_*/heal/harm/fund/mediate/bless/cancel_hazard/nuclear），钳制项与 D-08 一致；确认 21 主文要求 `max_radius ≤ 64` 的 schema 约束导致 8+ 项半径降额（已披露）。
- **goods**：16 项 `base_value` 与 §6.3 T0 基准价 ×100/4096 全部对上；`stack_max` 与 §1.2 表 4 项不同（flour 200 vs 300、wood 200 vs 50、plank 200 vs 100、stone 200 vs 100）——未披露。
- **creatures**：字段齐全、数值大体按 04 §9/20 章总表；`prey_of` 与 04 表差异、eel LOD、部分神话 HP 偏差见 §2 附注；`source` 注释引用 04/20/sample（可追溯）。
- **rules（P1-2 关键）**：96 条内容规则**并非**按 `rules.sample.ron` 的 R-01..R-96 编号映射。证据（独立比对）：
  - 仅 **2/96** 条同 `R-nn` 编号与样例 `(on, priority, weight, cooldown)` 完全一致（R-01、R-03）；同 `on` 触发器 7/96；
  - 47/96 条能与**某个**样例规则在 `(on, priority, weight, cooldown)` 上精确匹配（即主题被保留但常被换号，例如样例 R-25 伏击扑击 → 内容 `r04_ambush_strike`；R-04 群聚分离 → `r25_boids_separate`；R-06 火恐惧 → `r13_fire_fear`；R-13 喂食驯化 → `r35_feed_tame`；R-50 授粉共生 → `r55_pollination`；R-93 暴雨灭火 → `r64_rain_extinguish`）；
  - 其余 49 条内容规则为改写或新拟（如 `r07_kill_meal/r09_apex_intimidate/r10_starving_seek/r12_mythic_roar/r34_alpha_hunt/r81_dragon_rampage/r96_night_ambush` 等）；
  - 样例中约 30+ 条主题在内容里**完全无对应**（`phoenix/lich/hydra/qilin/whale/raven/beaver/slime/metamorph/hibernation/acid/放牧/啃食作物/啃树/贮种/排种/光暗湮灭/土水成沼/雷电铁甲/风助火势/毒液/巨兽践踏/渡鸦/鲸歌/利维坦吞船/鹏抓牲畜/九头蛇再生/凤凰涅槃/麒麟祥瑞/巫妖唤亡/恶魔裂隙/神罚神谕/天使裁决/冬眠/蜕变/史莱姆分裂/河狸筑坝/采集屠宰/树精伪装/头领争位/变色伪装…` 均 grep 不到）；
  - 内容规则注释写 `// R-13 · fear / fire`、`// R-25 · movement / flock`、`// R-70 · ambush / stealth`、`// R-93 · tame / imprint`，而蓝图中 R-13=喂食驯化、R-25=伏击扑击、R-70=龙袭聚落、R-93=暴雨灭火 → **README §4（`content/README.md:186`）"注释保留 R-nn 编号与主题，便于对照 rules.sample.ron"与 D-18 / 报告 §1、§4 的"96 条按主题映射 R-01..R-96 / 约 20 条改写"均与事实不符**。这会影响以 R-nn 引用规则的 04/20 章交叉引用与后续审校（P1-2）。

### 3.3 占位/空字段/许可

- 占位：仅 manifest `sha256: "TBD"`（README §3.4 与 manifest 头注释已说明，正式 hash 由 wb_data 运行期算）与 `manifest.ron bytes:0`；无 TODO/FIXME 在数据中；`onboarding.ron` 里"（占位）"字样来自样例原文（Fact 名占位，非本任务引入）。
- 空字段：无（`attack: []` 对 8 种滤食/食腐/底栖/小型物种合理，如 fish/salmon/turtle/shrimp/urchin/clam/blindfish/swallow；`rare: []`、`variants: []` 合理）。
- 许可/署名：内容全部由项目自有 `synthesis/blueprint/data/*.sample.ron` 与蓝图文档派生，无第三方素材/代码许可问题；`content/onboarding.ron` 正文与项目样例同源。author 脚本无硬编码绝对路径（`build_lore.mjs:9` 用 argv）。

### 3.4 报告诚实性

- 诚实处：报告明确写"未运行 Rust 侧解析"，并给出"若 serde 口径不同按报错微调生成器"；open 清单列出 subsets、别名、atoms、目录映射。
- 不实/误导处：① 报告 §2 "镜像校验通过"/§3 "预期 0 error（仅 8 条 W-RULE-CONST）"与真实 load（43 errors，35 warnings）不符（P0/P1-1）；② 报告 §1 "96 条内容规则（R-01..R-96 主题映射）"与 D-18 "约 20 条改写" 不实（P1-2）；③ README §5 "其余 0 warnings" 不实（27 条）；④ D-07 对 RecipeDef 的描述已过时（P0-2）；⑤ 18 项偏差清单漏项见 §1.5。

---

## 4. 检查项 4：可合并性 —— **PASS（附条件）**

- **分支/改动面**：`0f4eb17` 在 `b210788` 上，仅新增 `content/**`（87）+ `docs/I6_CONTENT_REPORT.md`（1），不动 Rust/Cargo/CI；worktree 干净。
- **与 main 冲突**：观测时 main 从 `5e37b6e` 推进到 `a74f142 / 4d45329`；main 上**没有** `content/`；`git merge-tree --write-tree main feat/i6-content` 两次均 `rc=0`、无冲突文本。**无文本冲突**。
- **与 content-batch2 的关系**：`feat/content-batch2`（`e691d3c`，worktree `content-batch2`）已包含 `0f4eb17` 为祖先（在 i6-content 之上加了 `6aeb924 content: batch2 creatures (60) + manifest/README updates` 并 merge 了 main `5bc164b`）；它修改 `content/manifest.ron`、`content/README.md`，新增 `content/creatures/batch2/*.ron`（60）、`content/tools/check_batch2.mjs`。**batch2 继承了同一批问题**：批次 2 物种同样写 `cohesion: 0.4` 小数（`01_goat.ron:30` 实测），`recipes.ron` 仍是旧格式，batch1 文件也仍是旧内容（batch2 报告自己写了"scratch harness 实测 101/101 报 E-PARSE-CREATURE，scratch 转 Q12 整数后 ok=true"，但未回改仓库文件）。其 manifest 按 138 文件计（`creatures: 101`）。
- **合并顺序建议**：
  1. 在 `feat/i6-content` 先修 **P0-1/P0-2**（改 `data_creatures.mjs:799` 输出整数、改 `build_pack.mjs:123-135` 输出 `facility`+`Consume`+`work_ticks`、重跑 `build_pack.mjs` / `build_manifest.mjs`、同步 `check_content.mjs` 与 README §7/报告），并跑一次真实 `wb_data::load_dir`（期望 0 error）后再合入 main。
  2. 合并 `feat/i6-content → main`（先合，避免 manifest/README 冲突）。
  3. 让 `feat/content-batch2` 以新 main 为基重放：用修好的 `data_creatures.mjs` 重新生成 batch2 的 60 个文件（social 整数），同步 `check_batch2.mjs`，重新生成 manifest（batch1 生物文件/配方字节数变化后 `bytes` 需刷新），再合入。
  4. 不要在本合并中把 `content/` 复制进 `crates/wb_data/data/`：`wb_data` 的 `tests/pipeline.rs::t6` 等断言的是 i2 样例数（53 defs / 64 concrete / 7 warning 等），直接替换会打破 `cargo test -p wb_data`；内容包接入应另走"data 根 mapping + 独立 content 测试/CI 门禁"（目前 main 的 CI 无任何 content 相关门禁）。

---

## 5. 问题清单

### P0（阻塞合并：`wb_data::load_dir` 解析失败）
- **P0-1**（生物 41/41 `E-PARSE-CREATURE`）：`content/creatures/batch1/*.ron`（如 `01_deer.ron:30`、`16_fish.ron:29`）的 `social.{cohesion,separation,alignment}` 写成小数；schema `crates/wb_data/src/schema/creature.rs:574-578` 为 `i32`（Q12 原始位，`validate.rs:1621-1632` 校验 `0..=4096`；样例 `wb_data/data/creatures/10_deer.ron:10` 写 `1300`）。根因：`content/tools/author/data_creatures.mjs:799` + `content/tools/check_content.mjs:1078`。修复：渲染 `Math.round(v*4096)` 并重跑生成器/修镜像脚本（或让 i2 把 `Social` 改成 `Q12`；二选一，需协调）。
- **P0-2**（12 条配方整文件 `E-PARSE-CONTENT`）：`content/recipes.ron:9-13` 用旧 `RecipeDef`（`station: Some("mill")`、`inputs: [("grain", 2)]`、`time_ticks`）；main `crates/wb_data/src/schema/content.rs:421-464` 已为 `facility: String` + `inputs: Vec<Consume>` + `work_ticks` + `byproducts` + `spoil_ticks: Option<u32>`。根因：`content/tools/author/build_pack.mjs:123-135` + `check_content.mjs:425-437`；D-07 描述过时。修复：生成 `facility: "mill"`、`inputs: [Consume(kind: "grain", qty: 2)]`、`work_ticks: 40`（`saw_plank` 可还原 `byproducts: [("straw", 1, 250)]`），重跑并核对 `spoil_ticks` 的 `None/Some(0)` 语义。

### P1
- **P1-1**（自检镜像失真 → 假绿与错误合并预期）：`check_content.mjs:1078`、`:425-437` 校验的是旧 schema；`content/README.md:207`、`docs/I6_CONTENT_REPORT.md:75-76` 宣称"预期 0 error，仅 8 条 W-RULE-CONST"，实测（修 P0 后）`errors=0 warnings=35`（多出 27 条 `W-RULE-NO-SUBJECT-TAG`）。建议：更新镜像脚本为当前 `RecipeDef`/`Social` 口径、补 `W-RULE-NO-SUBJECT-TAG`（或直接用 Rust `load_dir` 做门禁），并更正 README/报告的预期说明与 warnings 数字。
- **P1-2**（规则编号/主题与报告声明不符）：内容 96 条重排了编号，2/96 同号同参数、47/96 能与某样例规则参数匹配、49/96 改写或新拟；约 30+ 样例主题缺失；`content/rules/*.ron` 的 `// R-nn` 注释与 `rules.sample.ron`/20 章编号不对应。`content/README.md:186` 与 `docs/I6_CONTENT_REPORT.md:20,87` 的"R-01..R-96 主题映射 / 约 20 条语义近似改写"需改为如实描述（给出映射表或改编号为内容自有编号并说明与样例 R-nn 分离）。

### P2
- **P2-1**：27 条 `W-RULE-NO-SUBJECT-TAG`（修复 P0 后实测）：`r13_fire_fear`、`r25_boids_separate`、`r33_sated_rest`、`r37_mount`、`r38_pack_labor`、`r39_war_beast_charge`、`r42_pet_follow`、`r43_tamed_guard`、`r44_ride_speed`、`r45_plague_contact`、`r47_waterborne`、`r49_recover_immunity`、`r50_caravan_spread`、`r51_cleanse`、`r58_immune_calm`、`r59_blight_spread`、`r62_lightning_wet`、`r63_fire_spread`、`r64_rain_extinguish`、`r65_fire_water_steam`、`r66_freeze_water`、`r67_heat_exhaust`、`r70_swamp_stealth`、`r72_fire_immune_bold`、`r73_frost_torpor`、`r75_myth_lowfly_fear`、`r86_mythic_retreat`、`r88_armed_prey_fight`、`r89_domestic_bond`（Rust 计 27，有 2 条我的启发式不计）。能提到顶层 `All([Tag(..), ...])` 的可提升以恢复复合倒排索引。
- **P2-2**：`content/weather.ron:24` `thunderstorm` 缺 `storm: 255`（21 fusion-notes §1.2 样例与 21 主文 `weather_step` 的 `def.storm` 需要）；其余 12 个 WeatherDef 亦无 `storm` 字段。头注释"字段名逐字对齐 fusion-notes §1.2 样例"因此不完全成立。
- **P2-3**：`content/hazards.ron` 相对 21 fusion-notes §2.3 的结构偏差（`param_classes`/`event_classes` 嵌套、`crop_mult`/`resilience_weights` list-of-pairs 非 map、新增 `hazard_kinds`、`Plague` 的 `param_class` 指向 `event_classes`）；D-10 未写明"结构改写"。
- **P2-4**：manifest/脚本计量：`content/manifest.ron:108` `manifest.ron bytes: 0`（实际 10,836）、`:28` `total_bytes: 431844`（实际 78 文件 442,680）；`:79` `lore/constants.ron count: 0`；`check_ron_balance.mjs:72` 用 `s.length`（字符数）报作 "bytes"（416,844 vs 实际 UTF-8 字节 442,680）；README/报告"~417 KB"同。建议 `build_manifest.mjs` 用 `Buffer.byteLength` 并给 manifest 自条目填 0 的说明或从 total 排除明确写出。
- **P2-5**：与蓝图数值偏差（未披露）：eel LOD（`22_eel.ron:9` Individual vs 04 §9 LOD 1）；`prey_of` 与 04 §9"天敌"列 24/40 不同（`content/README.md:133` 称与 04 一致）；goods `stack_max`（flour/wood/plank/stone：200/200/200/200 vs 300/50/100/100）；部分神话 HP（cyclops 2400 vs 1400、jiao 2400 vs 2200、vulture 1800 vs 1300 等）。
- **P2-6**：`content/lore/myths.ron:34,38,42,46` 的 `sm_phoenix/sm_treant/sm_avatar_solar/sm_avatar_storm` 不在 `registry.state_tables`；phoenix/treant/solar_avatar/storm_avatar 无 batch1 `CreatureDef`（待 batch2/3）。
- **P2-7**：扩展域悬挂引用（无 Rust 校验）：`buildings.ron` 的 `tech` → 5 个缺失（permanent_housing/walled_town/academy/fire_ritual/fishing）；`jobs.ron` `buildings` → 12 个缺失（orchard/lumber_camp/minehead/ember_vault/smithy/weaver/library/shrine/temple/cathedral/storehouse/stockpile）；`buildings.jobs` → 5 个缺失（campfire_keeper/carpenter/miller/sailor/teacher）；`buildings.upgrade_to` → 7 个缺失；`recipes.ron` `station` → 6 个缺失（tannery/weaver/smithy/mint/brewery/kiln）；`tech.unlocks` 另有 20 个 items、14 buildings、27 recipes、4 jobs 缺失（D-12 只说了其中一部分）。
- **P2-8**：规则 tag 覆盖：31/96 条规则引用 17 个 batch1 没有任何物种携带的 tag（`carrion, cleaner_fish, fearless, flammable, holy, host, immune_plague, insect, leader, pack_mate, parasite, parent, plant_like, swarm, undead, venomous, young`）；D-17 只提 4 个；合入 batch2 后仍缺 10 个（`carrion, cleaner_fish, flammable, host, immune_plague, leader, pack_mate, parasite, parent, young`），相关规则在属性/tag 补全前不会触发（如 `leader` 对应 `social.leader`、`young` 对应成长阶段、`parent` 对应育幼）。
- **P2-9**：工具卫生：`build_pack.mjs:302` 往 `content/tools/author/_stats.json` 写文件（未入库、不在 manifest）；`check_content.mjs` 不解析 `onboarding.ron`（已披露）；CI 无 content 门禁；`content/README.md:186` "R-nn 便于对照"等文档口径与 `docs/I6_CONTENT_REPORT.md` 需随修复同步。

---

## 6. 建议（给主进程）

1. **不要原样合并**。退回 `i6-content`（或主进程直接派一个 `fix/i6-content-p0` 小单）先修 P0-1/P0-2 + 更新 `check_content.mjs` + 重跑生成器 + 重新生成 manifest；验收标准：按 README §6 映射后用 main `wb_data::load_dir` 实跑 `errors=0`（warnings 允许 8 `W-RULE-CONST` + 27 `W-RULE-NO-SUBJECT-TAG`，或修掉 27 条）。
2. 同时修正 README §7/§5 与 `docs/I6_CONTENT_REPORT.md` 的失实表述（P1-1/P1-2 及 §1.5 漏项），或至少在报告里新增"与 main 对齐后"的实测记录。
3. 合并顺序按 §4：i6-content（修后）→ main → content-batch2 rebase（60 个 batch2 物种同样要转 Q12 整数 + 重新生成 manifest）→ main。
4. 后续 C1：用 main 新增的 15 个 DSL 原子回补被删的 sample 规则（R-56..R-61/R-63/R-66/R-73/R-86 等）；统一规则编号与 20 章/样例的 R-nn 或给出映射表；补 `weather.ron` 的 `storm` 字段；补 rule tag 与物种/属性衔接；在 CI 加 content 门禁（用 `wb_data::load_dir`）。

---

## 附：独立复核命令与证据（可复现）

```text
# 在 i6-content worktree（只读）
node content/tools/check_ron_balance.mjs content   # 78 files, 416844 bytes, 0 failed -> OK
node content/tools/check_content.mjs content       # ok=true, errors=0, warnings=0（但镜像旧 schema）
# 仓库外 scratch：E:/rust/qa-i6-content/
#   wb-main = git archive 5e37b6e (crates/wb_data/src 与 7b85130 相同)
#   data    = content 按 README §6 映射（56 ron）
#   cargo run -p wb_data --example qa_content -- <data>
#     pristine  -> ok=false errors=43 warnings=35 (E-PARSE-CREATURE 41 / E-PARSE-CONTENT 1 / E-REF-SPECIES 1 / W-RULE-CONST 8 / W-RULE-NO-SUBJECT-TAG 27)
#     patched   -> ok=true  errors=0  warnings=35 (creatures 41/75 concrete, rules 104, biomes 26, powers 52, goods 16, recipes 12)
#   wb-old  = git archive acef8b6（本任务写作时的 i2 HEAD）原件 -> errors=42 (41 creature + 1 ref; recipes 12 ok)
# 独立 Python 解析/计数/引用：E:/rust/qa-i6-content/{ron.py,qa_check.py}（78/78 parsed; errors=0）
```
审校后 `i6-content` worktree `git status --short` 为空，未改动任何仓库文件。

---

## 修复复核（`content-batch2-fix`，2026-12-17，`feat/content-batch2` `5ca7839`）

> 修复分支：`E:/新worldbox项目调查/game-worktrees/content-batch2`（`feat/content-batch2`，基于 `feat/i6-content` `0f4eb17` + batch2 `6aeb924`；已 `git merge main` 两次：`e691d3c`（5bc164b）与 `4a60c5f`（6164961），无冲突；main 的 `crates/wb_data` schema 自 `5e37b6e` 起未变）。
> 详版：`game/docs/CONTENT_FIX_REPORT.md`、`game/docs/CONTENT_BATCH2_REPORT.md` §12、`game/content/README.md` §10.7。工作树提交后 `git status --short` 为空；未 push/merge 到 main。

**结论：P0×2 已闭合；P1×2 已处理（P1-1 镜像/诚实性已修，P1-2 文档如实更正、规则数据未重排留 C1）；P2 处理 8/9（P2-1 保留并披露）；真实 `wb_data` 加载 `errors=0`。满足本审校"修复验收"条件。**

### 真实 `wb_data` 复核（main 当前 `wb_data`，新集成测试 `game/crates/wb_data/tests/content_pack.rs`）

测试以 `wb_data::read_dir(content)` + README §6 映射（`biomes.ron→biomes/`、`powers.ron→powers/`、`goods.ron→goods/`、`recipes.ron→recipes/`；`creatures/**`、`rules/**` 递归；扩展域留 `other`）+ `load_sources`（与 `load_dir` 等价）加载全部 `content/`：

| 指标 | 实测 |
|---|---:|
| errors | **0** |
| warnings | **44** |
| creatures defs / concrete | **101**（batch1 41 + batch2 60；101/101 文件解析成功）/ **163**（101 + 62 `pale` 变体：b1 34、b2 28） |
| rules / biomes / powers / goods / recipes | 104（96+8）/ 26 / 52 / 16 / **12** |

warnings 逐类：`W-UNKNOWN-FILE` 7（扩展域顶层文件 `buildings.ron/hazards.ron/jobs.ron/manifest.ron/onboarding.ron/tech.ron/weather.ron`）、`W-RULE-CONST` 8（8 条 Template）、`W-RULE-NO-SUBJECT-TAG` 27（P2-1 保留）、`W-LINT-HP` 2（`lich` 600、`balrog` 900，保留总表值）。

### 处置对照

- **P0-1 已修**：`content/creatures/batch1/*.ron`（41）+ `batch2/*.ron`（60）共 101 文件的 `social.{cohesion,separation,alignment}` 小数 → 原始 Q12 整数（`round(x*4096)`；303 字段中 183 个小数字面量，120 个原为 0；`0.30→1229/0.45→1843/0.20→819` 等）。未改 `wb_data` 代码（避免 `Social` 改 `Q12` 后 i2 样例 `cohesion: 1300` 被当作 1300.0×4096 越界）。同步：`data_creatures.mjs` 渲染器、`check_content.mjs`/`check_batch2.mjs` 镜像（整数 0..=4096 且拒绝小数）、`docs/SCHEMA_CREATURE_RULES_DRAFT.md` §0.4/§3.3、README D-19。
- **P0-2 已修**：`content/recipes.ron` 12 条按 `RecipeDef` v2 重写：`facility: "mill"`、`inputs: [Consume(kind: "grain", qty: 2, optional: false)]`、`outputs`、`byproducts`（`saw_plank` 还原 `[("straw", 1, 250)]`）、`work_ticks`、`spoil_ticks: Some(n)|None`（原 `0` → `None`；`bake_bread 600`、`brew_ale 1200` → `Some`）。同步 `build_pack.mjs` 渲染器、`check_content.mjs` 镜像、README D-07。
- **batch1 `prey_of` 回填（原 O-2）**：新增 `content/tools/recompute_prey_of.mjs`（跨 `creatures/batch*/` 反向重算 + 自指/未知引用/捕食环检测，`--check` 只校验）；17 个 batch1 物种补齐 59 条缺失天敌（0 extra；131 边；0 失配/0 自指/0 环）；`build_pack.mjs` 末尾自动调用；`check_batch2.mjs` 对 batch1 也严格报错；Rust 测试断言反向一致与无环。
- **`check_content` 动态计数（原 O-3）**：creatures 扫描 `creatures/**` 并输出 `byBatch {batch1: 41, batch2: 60}`；`manifest.counts.creatures`/`creature_files` 与实际文件数动态对账（不再硬编码 41）；保留 batch1/batch2 去重与计数断言；`_lineage` 41 不变（O-6）。
- **P1-1 已修**：镜像脚本已对齐当前 schema（Social 整数、RecipeDef v2、weather.storm），并镜像 `W-RULE-CONST`(8) 与 `W-RULE-NO-SUBJECT-TAG`(27) → `check_content` 输出 `errors=0 warnings=35`（与 Rust 规则警告数一致；Rust 映射加载另 +7 `W-UNKNOWN-FILE` +2 `W-LINT-HP` = 44）；新增真实 Rust 集成测试作为终审门禁（随 `cargo test --workspace` / CI 运行）；`content/README.md`、`docs/I6_CONTENT_REPORT.md`、`docs/CONTENT_BATCH2_REPORT.md` 已按真实输出更正（原"预期 0 error / 仅 8 警告 / 镜像通过"等失实表述已修订）。
- **P1-2 已处理（文档）**：README §4 / D-18、I6 报告 §1/§4、batch2 报告如实描述——`rNN_*` 为内容包自有编号、`// R-nn` 与 `rules.sample.ron` R-nn 非一一对应（2/96 同号同参数、47/96 参数可匹配某样例规则、49/96 改写或新拟、约 30+ 样例主题缺失）；规则数据未重排，留 C1 重排并给映射表。
- **P2（8/9 已修）**：P2-2 `weather.thunderstorm` 补 `storm: 255`（镜像校验 0..=255）；P2-3 README D-10 写明 hazards 结构改写；P2-4 `manifest.ron` 自条目 bytes=18612（不动点实值）、`total_bytes=622486`（含自身，138 文件）、`lore/constants.ron count=2`（`lore_total` 仍 122）、`check_ron_balance.mjs` 改 UTF-8 字节；P2-5 eel `lod_class` → `Herd`（04 §9 LOD=1）、goods `stack_max` 对齐蓝图（flour 300 / wood 50 / plank 100 / stone 100）、README 披露 `prey_of` 口径与神话 HP 差异；P2-6 `registry.state_tables` 6→10（+`sm_phoenix`/`sm_treant`/`sm_avatar_solar`/`sm_avatar_storm`）；P2-7 README D-12 展开悬挂引用清单；P2-8 README D-17 列出 batch2 后仍缺的 10 个规则 tag；P2-9 `build_pack.mjs` 不再写 `_stats.json` + Rust content 门禁入 `cargo test --workspace`。
- **P2-1 未改（已披露+断言）**：27 条 `W-RULE-NO-SUBJECT-TAG` 保留（需语义重排规则才能把 subject `Tag` 提升到顶层 `All`，避免破坏规则行为，留 C1）；`check_content` 镜像与 Rust 测试均断言 27。

### 门禁与自检（`content-batch2` worktree 实测）

```text
node content/tools/check_ron_balance.mjs content          # 138 files, 622486 bytes, 0 failed -> OK
node content/tools/check_content.mjs content              # ok=true errors=0 warnings=35; creatures 101 (batch1 41 / batch2 60); prey_of 0 mismatch / 0 cycle
node content/tools/check_batch2.mjs content               # OK (0 errors, 0 warnings); prey_of batch1_mismatches 0 / batch2_mismatches 0
node content/tools/recompute_prey_of.mjs content --check  # 101 species, 131 edges, 0 mismatches, 0 cycles
cargo fmt --all --check                                   # pass
cargo clippy --workspace --all-targets --locked --offline -- -D warnings   # pass
cargo test --workspace --locked --offline                 # pass: 48 test-result 组, 1279 passed, 0 failed
cargo test -p wb_data --test content_pack --locked --offline               # 3 passed
```

### 剩余（不阻塞本修复）

P2-1（27 条 `W-RULE-NO-SUBJECT-TAG`，C1 规则语义重排）；规则编号/主题与样例 R-nn 对齐（C1）；`_lineage.ron` 仍 41（O-6）；扩展域（lore/weather/hazards/buildings/tech/jobs/lineage/onboarding/manifest）Rust schema 缺口（7 条 `W-UNKNOWN-FILE` 来源；`state_tables` 10 个名称已登记、状态表本体待 C1）；10 个规则引用 tag 无物种携带（P2-8，待 C1 属性/阶段衔接）。

---

## 复验结论（独立复验审校 `review-content-pack-recheck`，2026-12-17）

> 对象：`feat/content-batch2` @ `5ca7839`（worktree `E:/新worldbox项目调查/game-worktrees/content-batch2`）；只读复核，未改分支源码/未合并；临时 `--detach` worktree（`main 1a8754d` + `5ca7839` 合并树）测试后已删除。门禁环境：`CARGO_TARGET_DIR='E:\rust\target-recheck-content'`、`--locked --offline`。

**结论：通过，可合并（附条件/残留不阻塞）。** Blocked 项 **P0 2/2 闭合、P1 2/2 闭合（P1-2 为文档如实化，规则数据重排留 C1）、P2 8/9 闭合（P2-1 保留并披露）**；真实 `wb_data` 加载 **errors=0、warnings=44**（与声明完全一致）；`fmt/clippy/test --workspace` 全绿（5ca7839 与最新 main 合并后亦全绿）。合并顺序条件见下（与 `content-fix-lab` 分支已对齐）。

### 1. 逐项闭合核对（独立证据）

- **P0-1 已闭合**：对 101 个 `creatures/batch1|batch2/*.ron` 用独立 Python 解析并与 `5ca7839^`（`4a60c5f`）逐字段比对：303 个 `social.{cohesion,separation,alignment}` 字段**全部为整数**且落在 `0..=4096`；其中 183 个原为小数，**183/183 等于 `round(x*4096)`（0 偏差）**、120 个原即整数（0）未变；抽样 `deer 0.3/0.45/0.2→1229/1843/819`、`goat 0.4/0.5/0.25→1638/2048/1024`、`person 0.4/0.3/0.3→1638/1229/1229` 与 `wb_data` 样例 `1300` 口径一致。未改 `wb_data` schema。`check_content.mjs:1108-1115` / `check_batch2.mjs:451-455` 镜像校验整数 0..=4096 并拒绝小数。
- **P0-2 已闭合**：`content/recipes.ron` 12 条均为当前 `RecipeDef` v2：`facility: "mill"` 等、`inputs: [Consume(kind, qty, optional)]`、`outputs`、`byproducts`（`saw_plank` → `[("straw", 1, 250)]`）、`work_ticks`、`spoil_ticks: None|Some(600|1200)`；真实 Rust 解析器接受 12/12（见下），`check_content.mjs:426-459` 镜像同 schema。
- **prey_of 回填**：独立 Python 以 `diet` 的 `Prey(...)` 反向重算：101 物种、131 边、**0 失配 / 0 缺失引用 / 0 自指 / 0 环**（`deer` 13 个天敌、`person` 等均一致）；Rust 测试同样断言反向一致 + DFS 无环；`recompute_prey_of.mjs content --check` 输出 101/131/0/0/0。
- **`check_content` 动态计数**：creatures 扫描 `creatures/**` 并与 manifest 对账（输出 `byBatch {batch1:41,batch2:60}`），不再硬编码 41；仅 `_lineage` 仍断言 41（已披露 O-6；`content-fix-lab` 已另改为 101）。
- **P1-1 已闭合**：`check_content` 输出 `ok=true errors=0 warnings=35`（=8 `W-RULE-CONST` + 27 `W-RULE-NO-SUBJECT-TAG`，与 Rust 规则警告一致）；新增真实 Rust 集成测试 `crates/wb_data/tests/content_pack.rs` 作终审门禁；README/I6 报告顶栏/CONTENT_FIX_REPORT 的失实数字已更正。
- **P1-2 已闭合（文档层面）**：`content/README.md` §4/D-18、`docs/I6_CONTENT_REPORT.md` 顶栏与 §1/§4、`CONTENT_BATCH2_REPORT.md` 已如实写"内容包自有编号 `rNN_*`，非样例 R-nn 映射：2/96 同号同参、47/96 参数可匹配、49/96 改写或新拟、约 30+ 样例主题缺失"；规则数据未重排，留 C1 映射表。**残留文档小瑕疵**：`docs/I6_CONTENT_REPORT.md` 历史正文 §2 对照表仍写旧 `RecipeDef`（`station: Some(_)`/`time_ticks`/byproducts 未建模）且 §1 表 `state_tables 6`（实际 10），§3 旧输出块仍为 78 文件/41 物种/`warnings=0`；虽被文首"原文历史记录、以修订为准"横幅覆盖，建议 C1/R2 顺手清掉。
- **P2 8/9 已修并复核**：P2-2 `weather.ron` `thunderstorm` 补 `storm: 255`（仅该条有该字段，其余 12 条省略 = schema 默认，check 镜像 0..=255）；P2-4 manifest 138 个 `.ron` 条目字节和实测 `622486` = `total_bytes`、自条目 `bytes: 18612` = `manifest.ron` 实际字节数、`lore/constants.ron count=2`、`check_ron_balance` 改 `Buffer.byteLength`（输出 622486）；P2-5 eel `lod_class: Herd`、goods `flour300/wood50/plank100/stone100`、README 披露 prey_of 口径与神话 HP 差异；P2-6 `registry.state_tables` 10 条（含 4 个 `sm_*`）；P2-7/P2-8 README D-10/D-12/D-17 已展开；P2-9 `build_pack.mjs` 不再写 `_stats.json`、Rust content 门禁入 `cargo test --workspace`。**P2-1 保留**：27 条 `W-RULE-NO-SUBJECT-TAG`（规则语义重排属 C1，已披露+测试/镜像断言）。
- **测试断言强度小提示（P3 级）**：`content_pack.rs` 断言了 `W-UNKNOWN-FILE=7`、`W-RULE-CONST=8`、`W-LINT-HP=2` 与"无未预期警告码"，但**未精确断言 `W-RULE-NO-SUBJECT-TAG=27` 或 `warnings=44`**；若该码数量退化测试仍会绿。建议 C1 补 `assert_eq!(counts.get(codes::W_RULE_NO_SUBJECT_TAG), Some(27))` 与总警告 44。

### 2. 真实 `wb_data` 加载（独立运行，非仅读测试断言）

在临时合并树（`main 1a8754d` + `5ca7839`，`git merge-tree` rc=0、无冲突）用独立 example 调 `wb_data::read_dir(content)` + README §6 映射（`biomes/powers/goods/recipes.ron`→同名子目录）+ `load_sources`，**实测**：

| 指标 | 实测 |
|---|---:|
| ok / errors / warnings | **true / 0 / 44** |
| warnings 分类 | `W-UNKNOWN-FILE` **7**（`buildings/hazards/jobs/manifest/onboarding/tech/weather.ron`）+ `W-RULE-CONST` **8** + `W-RULE-NO-SUBJECT-TAG` **27** + `W-LINT-HP` **2**（`lich` 600、`balrog` 900） |
| creatures defs / concrete / 文件 | **101 / 163 / 101**（batch1 41 + batch2 60；101/101 解析） |
| rules / biomes / powers / goods / recipes | **104 / 26 / 52 / 16 / 12** |

与修复声明逐项一致；**无 error 被掩盖**。warnings 可接受：7 条为扩展域暂无 Rust schema（`read_dir` 收进 `other`）、8 条为 8 个 `Template`、27 条为索引友好 lint（P2-1/C1）、2 条为保留总表 HP 值的平衡提示；均为非阻断且已披露，建议 C1 逐步清零（扩展域 schema / 规则主体 Tag 提升 / lich·balrog 数值裁决或豁免规则）。

### 3. 门禁复跑（真实执行）

**分支树 `5ca7839`（worktree 原样，未改源码）**：
```text
cargo fmt --all --check                                                        # rc=0
cargo clippy --workspace --all-targets --locked --offline -- -D warnings      # rc=0
cargo test --workspace --locked --offline                                      # rc=0：48 组，1279 passed，0 failed，6 ignored
cargo test -p wb_data --test content_pack --locked --offline                  # 3 passed（含 101 物种 0 error、Q12、prey_of）
node content/tools/check_ron_balance.mjs content   # 138 files, 622486 bytes, 0 failed -> OK
node content/tools/check_content.mjs content       # ok=true errors=0 warnings=35
node content/tools/check_batch2.mjs content        # OK (0 errors, 0 warnings)
node content/tools/recompute_prey_of.mjs content --check  # 101 species, 131 edges, 0 mismatch, 0 cycles
```

**与最新 main `1a8754d` 兼容性**：`main` 自 `4a60c5f` 后 `wb_data` 有 `9820324` 改动（`load.rs` pair_cache/IO、`index.rs`、`validate.rs` +`E-IO`、tests），**schema 结构体未变**；`git merge-tree 5ca7839 1a8754d` rc=0 无冲突。临时合并树上：
```text
cargo test -p wb_data --locked --offline     # rc=0（content_pack 3 passed / registry 等；19+3+9+12+8+20+1）
cargo test --workspace --locked --offline    # rc=0：55 组，1489 passed，0 failed，7 ignored（含 main 新增测试）
cargo fmt --all --check                      # rc=0
```
（合并树未重复跑 clippy；组合唯一新增非 main 文件为已在本分支 clippy 通过的 `content_pack.rs`。）

### 4. 与 `content-fix-lab`（`a64cfa934691134eb`）的冲突/协调说明

- 该子进程分支 `feat/content-fix-lab` 基于旧的 `e691d3c` 独立提交了 `9ae3a22`（creature-lab 断言修复：tag 补 `leader/parent/cleaner_fish/host/parasite`、`prey_of` 全量重算并新增 11 条捕食边、规则模板挂接、`_lineage` 41→101、`registry` 增 `auras/bones/states` 与 20 个 `sm_*`、`wb_data` 增可选 `Registry.auras`+hash/validate 改动）。
- 与 `5ca7839` 初始合并冲突 **7 文件**：`creatures/batch1/{03_sheep,16_fish,22_eel,25_clam,31_swallow}.ron`、`manifest.ron`、`registry.ron`（同文件 `prey_of`/tags/`lod_class`/social/manifest 字节/registry 列表双侧改动）。
- 复验时该子进程已把 `5ca7839` 合入其分支（**`3652d11`**）并解决冲突：`prey_of` 取并集重算 **142 边**、eel 保留 `lod_class: Herd`、clam 保留 `swim 0.05`、registry `state_tables` 并集 23 + `auras`、manifest 重生成（`lineage 101`、138 文件、`total_bytes 633370`）、`check_content.mjs` 同步加 `auras` 校验与 `_lineage 101`。只读复跑其 `check_content`/`check_batch2`/`recompute_prey_of --check` 均 OK；其提交记录 `content_pack + registry_auras 7 passed`、workspace 49 suites 绿。
- **合并建议**：先把 `feat/content-batch2` `5ca7839` 合入 main（与 main 零冲突）；随后合入 `feat/content-fix-lab` 的 `3652d11`（已包含 `5ca7839` 为父，解决冲突后的最终内容以 `3652d11` 为准：142 边/lineage 101/registry 23 表/633370 字节；本报告与各文档中的 131 边、lineage 41、622486 字节、10 表仅对应 `5ca7839` 快照）。注意 `9ae3a22` 自带的 `wb_data` `Registry.auras` schema 改动随 fix-lab 分支合入，需按其报告做一次合并后门禁；其记录的原型工具侧 104 个失败（prototype 的 creature social 校验仍按 [0,1] 而非 Q12 整数）属该分支/原型工具项，不在 `5ca7839` 范围。

### 5. 残留 / Open（均不阻塞 `5ca7839` 合并）

1. **C1 规则语义**：27 条 `W-RULE-NO-SUBJECT-TAG`（把主体 `Tag` 提升到顶层 `All`，恢复复合倒排索引）；规则编号与 `rules.sample.ron`/20 章 R-nn 对齐或给映射表；10 个规则引用 tag 仍无物种携带（待属性/阶段衔接）。
2. **C1 扩展域 schema**：`lore/weather/hazards/buildings/tech/jobs/onboarding/manifest/species` 在 `wb_data` 无类型 → 7 条 `W-UNKNOWN-FILE`；`state_tables` 仅登记名称、状态表本体未建模。
3. **文档小项**：`docs/I6_CONTENT_REPORT.md` 历史正文 §1/§2/§3 的 `state_tables 6`、旧 `RecipeDef` 描述、旧 41 物种输出块（有顶栏历史声明，但建议清理）；`manifest` 注释/notes 的 "R-01..R-96" 措辞可与"内容自有编号"说明统一。
4. **测试强度**：`content_pack.rs` 未钉死 `W-RULE-NO-SUBJECT-TAG=27` 与总 `warnings=44`（见 §1 提示）；CI 是否显式跑 `cargo test --workspace`（含 content_pack）请主进程确认。
5. **O-6**：`5ca7839` 上 `_lineage.ron` 仍 41（README 已披露；`content-fix-lab` `3652d11` 已补 60 至 101）。

### 6. 复验判定

- **P0**：2/2 闭合（0 残留）。
- **P1**：2/2 闭合（P1-1 实测闭合；P1-2 文档已如实，规则数据重排留 C1，属已披露非阻塞残留）。
- **P2**：8/9 闭合（P2-1 27 条警告保留，已披露，C1）。
- **真实加载**：`errors=0`，`warnings=44`（7/8/27/2），101 物种/163 concrete/12 配方/104 规则/26 群系/52 神力/16 商品。
- **门禁**：分支 `fmt`/`clippy`/`test --workspace` 全绿（48 组/1279 passed）；与最新 main `1a8754d` 合并后 `wb_data`+`workspace` 测试与 `fmt` 全绿（55 组/1489 passed）；`check_*` 脚本全 OK。
- **可合并性**：**可合并**（先 `feat/content-batch2 5ca7839` → main；随后合入 `feat/content-fix-lab 3652d11` 并复跑门禁）。
