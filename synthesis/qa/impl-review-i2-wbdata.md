# I2 实现审校报告：`wb_data` 内容定义层（task `i2-wbdata`，commit `5c713d1`，分支 `feat/i2-wbdata`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i2-wbdata`，分支 `feat/i2-wbdata`，commit `5c713d1`（`impl(I2): wb_data schema, DSL atoms, RON load, diagnostics, index, content_hash + benches`，父 `393da1a`）。`git diff --stat 393da1a..5c713d1`：101 文件 / +15992 −11——`crates/wb_data/{Cargo.toml, src/**, data/**（75 个 .ron）, tests/**（4）, examples/bench_wbdata.rs, results/run{1,2,3}.txt}`、`docs/I2_WBDATA_REPORT.md`、`Cargo.lock`；未触碰其他 crate、根 `Cargo.toml`、CI。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` **v0.3**（审校时点盘上为 v0.3；报告自述依据 v0.2）§3.1 `C-03/CRATE-03/CRATE-15`、§3.2 `TYPE-04/27/29/30`、§3.3 `ID-*`、§3.1.1 I-01/I-02/I-03、§4/§5；草案 20 章《内容数据大全》§2/§3/§4/§8/§10、19 章 `ElemReaction` 命名消歧、`synthesis/blueprint/CONTENT_BUILDINGS_ITEMS_TECH.md` §1/§3、`research-weather-disaster-powers.md` §4.3、`CONTENT_BESTIARY_EXPANDED.md` §4.1、`data/{creatures,rules}.sample.ron`、`prototype/content-schema/README.md` §6/§7.3/§7.4、`TOOLCHAIN_DECISIONS.md` §1/§4.3/§6.1、`game/docs/{DEV_STANDARDS,TESTING,SCHEMA_CREATURE_RULES_DRAFT,MODDING_TEMPLATE,ARCHITECTURE}.md`、`synthesis/qa/impl-review-i1-wbapi.md`。
> 审校方式：只读审查全部 `wb_data` 源码/测试/报告/夹具与 diff；**未修改 game 仓库任何文件、未做 git 写、未访问 `repos/`**；在 worktree 内以 `CARGO_TARGET_DIR=E:\rust\target-review-wbdata` 独立运行 fmt/clippy/test/bench；另用 `git merge-tree --write-tree main feat/i2-wbdata` 导出合并树到临时目录（`/e/rust/mergecheck-i2`，审后已删）验证 `cargo metadata --locked` 与 `cargo test --workspace --locked --offline`。

---

## 0. 结论与评分

**有条件通过**；总评 **8.0 / 10**；**P0×0、P1×5、P2×12**（合并前建议先处理 P1-3/P1-4/P1-5 或明确由主进程裁决；P1-1/P1-2 为内容契约对齐项，可合入后立即补丁 + 升报告）。

核心结论：`crates/wb_data` 是原型 `prototype/content-schema` 的**高质量工程化提升**——9 模块 11,303 行源码，`#![forbid(unsafe_code)]`，无 `HashMap`/`Instant`/`SystemTime`，类型/DSL 是真正单真源（`dsl/atoms.rs` 47 条件 + 40 动作），`ContentDiagnostic` 9 字段 + 45 E + 18 W 码全部真实使用，继承/补丁/变体/闭集 Patch/阶段 0–5/三层哈希/复合倒排/周期分桶/条件编译/`pair_cache` 均为真实实现而非空壳；**51 测试 + 1 doctest 全绿**，bench 基准数字在本次复核中**可复现**（偏差 0–6%，背景负载同量级），§7.6「候选 ≤20、单次查询 ≤5 µs」**未达到且如实披露**。主要问题集中在：**与 20 章定稿的 DSL 原子/内容定义 schema 存在未披露的缺口或自拟占位**；**stage 2/3 Patch 在继承合并前作用于原始定义**（继承字段/变体不可补丁）；**工具链/依赖口径未按 TOOLCHAIN_DECISIONS 落实且与 main 的 CI `deps` 门禁直接冲突**；**`finish_parsed`/`load_sources` 重复算哈希且 `finish_parsed` 单独调用时 `source_hash` 语义错误**。

| 检查项 | 结论 | 摘要 |
|---|---|---|
| 1. Schema 与 20 章/R0 一致性 | **PARTIAL** | `CreatureDef`/`RuleDef` 沿用原型子集（字段名/结构基本一致，但类型细节与 20 章草案有 8+ 处差异，见 P2-1/P2-2）；`schema_version` 完整 ✅；内容定义 `RecipeDef/GoodDef/BiomeDef/PowerDef/Reaction/SpeciesPrototype` 为自拟最小 schema，与 owner 章不一致且未标注（**P1-2**）；ID 全为本地 `String` 未接 wb_api（P2-2） |
| 2. DSL 闭合原子 | **PARTIAL** | 47+40 = 原型 `model.rs` 真源，§7.3 十处修正在语法层落实 8 处（#5 部分、#9 仅收集未告警）；但 20 章 §3.2/§3.7 EBNF 的 `HasFlag/HasTrait/InShade/EventArg==STR` 及 7 个效果原子缺失且未披露（**P1-1**） |
| 3. 加载/校验/诊断 | **PARTIAL** | `ContentDiagnostic` 9 字段齐、45E+18W 均有真实使用、`E-UNREAD-FIELD`/`E-SCHEMA-VERSION`/`E-PATCH-*` 有测试与 file:line:col+hint ✅；但 RON 为 **0.8.1** 非 TOOLCHAIN 的 `=0.12.3`，未用量化字段路径工具，未读审计仅靠 `deny_unknown_fields`（**P1-4**、P2-3） |
| 4. 索引/性能 | **PASS**（含 P2） | 复合倒排/周期分桶/`Cc` 条件编译/`pair_cache`/确定性 rank 均真实实现；基准复现吻合；§7.6 未达如实；笔误「1513」、`Index` 因 `RefCell` 非 `Sync`、随机流未对齐（P2-5/6/9/12） |
| 5. hash/patch/generator/q12 | **PARTIAL** | 三层哈希与确定性、Q12 量化、生成器均达标；Patch 闭集/阶段枚举齐但**执行次序在继承前**（**P1-3**）；`finish_parsed` 双重哈希/空 source_hash（**P1-5**）；`data_hash` 覆盖面口径夸大（P2-8） |
| 6. 测试/规范 | **PASS**（含 P2） | fmt/clippy/test 全绿；51+1 doctest；forbid unsafe；无 HashMap/墙钟；允许第三方在 DEV_STANDARDS 清单内但未精确锁；缺 proptest/fuzz 与若干回归（P2-11） |
| 7. 可合并性 | **PARTIAL** | 与 main **自动合并零冲突**，合并树 `--locked` 测试全绿；但 main CI `deps` 门禁必失败（20 个第三方包 + wb_data 直接依赖；**P1-4**）→ 需先合 `fix/toolchain-docs` 或同步放宽门禁 |

---

## 1. 独立复核记录

环境：`rustc 1.100.1`；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-wbdata`（未写 C 盘）。

| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | ✅ exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ exit 0（workspace 全 crate） |
| `cargo test --workspace` | ✅ exit 0（`wb_core` 87、`wb_data` 17 单测 + 6+7+6+15 集成 = 51 + 1 doctest；`wb_core` 4 doctest） |
| `cargo test -p wb_data --release` | ✅ exit 0（17+6+7+6+15 + 1 doctest，全过） |
| `cargo run -p wb_data --release --example bench_wbdata --offline`（1 次进程） | ✅ 见下表，与 `results/run{1,2,3}.txt` 中位数吻合（+1–6% 背景噪声） |
| `git merge-tree --write-tree main feat/i2-wbdata` | ✅ exit 0，**零冲突**（仅 `Cargo.lock` 双方有改动但自动合并成功） |
| 合并树临时导出 + `cargo metadata --locked --offline` + `cargo test --workspace --locked --offline` | ✅ 全绿（37 个 `test result: ok`，含 wb_core 102? 实测 87+…与 main 一致；wb_data 51+1；wb_world 等原 main 测试） |

### 基准复核（release，本次单次运行 vs 报告 3 次中位）

| 规模 | 加载 total（本次 / 报告） | 查询中位（本次 / 报告） | 候选 ev / tick（一致） | 命中（一致） |
|---|---|---|---|---|
| 53/29（读盘） | 24.05 ms（io 20.85）/ 22.4 ms | 0.60 µs / 0.60 µs | 0.5 / 0.7 | 0.0 |
| 500/5000 ProtoMix | 72.80 ms / 70.5 ms | 6.90 µs / 7.00 µs | 131.6 / 93.6 | 14.9 |
| 1000/20000 ProtoMix | 242.25 ms / 228.5 ms | 28.40 µs / 25.4 µs | 510.6 / 371.8 | 61.5 |
| 1000/20000 TagNormalized | 245.54 ms / 251.1 ms | 6.40 µs / 6.80 µs | 104.5 / 63.7 | 7.6 |

`results/run1..3.txt` 中位数核对：1000/20000 total 231.07/228.52/227.99 → 228.52；查询 25.40/26.20/25.40 → 25.40；TagNormalized 6.30/6.80/6.90 → 6.80；500/5000 total 70.47/68.60/71.65 → 70.47；查询 7.00/6.80/9.20 → 7.00。**报告数字确为三次中位，诚实**（但口径为 bench 自建管线，见 P1-5）。

---

## 2. 逐项检查

### 2.1 检查项 1：Schema 与 20 章/R0 一致性 — **PARTIAL**

**已对齐（✅）**：
- `CreatureDef` 字段名与 12 组次序、`Taxonomy(Niche/BodyClass/Sapience/FactionKind/myth_tier)`、`Armor` 8 通道（bash/pierce/cut/fire/ice/poison/magic/holy）、`AttackDef{id,dmg:Dice(n,sides,bonus),reach,cooldown,accuracy,effects}`、`Thermo`、`Reproduce`、`Capacity`、`Brain`、`NeedDef`、`LocomotionDef`、`Social`、`Migration`、`Perception`、`Temperament`、`Drops`、`Tame`、`Variant`、`Stage`、`PatchOp` 六元组、`CreatureSet/Resolved{id,origin,is_abstract,variant_of,def}` 与 `prototype/content-schema/src/model.rs`、game `docs/SCHEMA_CREATURE_RULES_DRAFT.md` 及 20 章 §2.1–§2.4 主体一致（`schema/creature.rs:816-942, 326-718`）。
- `RuleDef{id,on,when,then,priority,weight,cooldown,tags,source}`、`RuleFile`、`RuleEntry` 与 20 章 §3.1 一致（`schema/rule.rs:19-51`），`then` 用 `#[serde(rename="then")]`。
- `ContentSchema{schema_version, pack_id, min_reader}` + `CONTENT_SCHEMA_VERSION=1`，缺省 `min_reader`；版本失配/过低 → `E-SCHEMA-VERSION`，缺 `schema.ron` → `W-SCHEMA-VERSION-MISSING`（`schema/content.rs:15-33`、`load.rs:492-542`、测试 `tests/pipeline.rs:343-381`）。`data/schema.ron` 存在且 `schema_version:1`。
- 枚举命名修正：`#[serde(rename="abstract")] is_abstract`、`ReproMode::None` rename `none`、`GroupKind::Tribe`、`Niche::FilterFeeder`（`schema/creature.rs:15-127, 308-319, 822-827`）。
- 继承/变体/补丁语义与 20 章 §2.1「合并语义」一致：父从左到右后覆盖前、结构体整体替换、`tags` 并集（父在前）、`variants` 不继承、环/缺父显式栈 DFS 不 panic（`load.rs:639-682, 1019-1282`；测试 `tests/pipeline.rs:116-213`）。

**与 20 章草案不一致处（原型子集 / 类型差异，见 P2-1）**：
- `CreatureDef.lifespan_days: Option<(u16,u16)>`（`schema/creature.rs:881`）vs 20 章 §2.2/§2.4 `u16`（0=不老）；game 草案写 `u16 | (u16,u16)`。
- `RuleDef.priority: i32`（`schema/rule.rs:32`）vs 20 章 §3.1 `i16`（原型亦 i32）。
- `BrainModel::{Utility,Fsm,StateTable}`（`schema/creature.rs:278-286`）vs 20 章 §2.2/§2.4 `Utility|Fsm|GroupFsm|Stat`（缺 `GroupFsm`/`Stat`，多 `StateTable`）。
- `ReproMode::{none,Sexual,Asexual,Spores}`（`schema/creature.rs:308-319`）vs 20 章 §2.4 注 `None|Sexual|Asexual|Spawn`（`Spores`≠`Spawn`；大小写 `none` vs `None`）。
- `Diet::{Plant(String),Seeds,Fruit,Fish,Prey(String),Carrion,Detritus,Plankton,Blood,Mana}`（`schema/creature.rs:471-494`）无 20 章 `Scavenge(Carrion|…)` 包装变体；`Plant(String)` 以注册表 `forage` 校验（数据写 `Plant("grass")`，样例草案写 `Plant(veg)`，正式数据二者不兼容）。
- `Myth{altitude,immune,phases,state_table,aura,wound_rest,wound_death}`（`schema/creature.rs:630-650`）缺 20 章 §2.2 的 `tier/rest_sites/summon/max_active`，多 `wound_rest/wound_death`（原型字段）。
- 大量 20 章 §2.4 非 `Option` 字段在实现中为 `Option<T>`（为继承语义所需；原型亦如此）：`lod_class/taxonomy/hp/armor/attack/xp/…/diet/habitat/capacity/brain/needs/locomotion/social/perception/faction/temperament/myth/drops/tame/source`，`variants/stages/attack/needs` 为 `Option<Vec<_>>`；`CreatureDef` 未建模 `habitat_weights/skills/faction_goals/dominion/hated_by/signature_abilities/butcher/recolor/art/content_hash/mod_id`（报告 §8-5 已列绝大多数——漏 `hated_by`，且误把已有字段 `xp` 写成「`xp/level` 未建模」）。
- `DmgType` 10 种（含 `Lightning/Water`）而 `Armor` 8 通道（`EntityCtx::armor_of` 对两扩展返回 0，`index.rs:765-777`）——与 20 章 §2.2 一致，仅记录口径。
- `valid_ident` 允许 2–64 位 + `:`/`.`（`validate.rs:395-410`）vs 20 章 §1「2–48 字符」。

**内容定义 schema（P1-2，详 §3）**：`BiomeDef/PowerDef/Reaction/GoodDef/RecipeDef/SpeciesPrototype` 为自拟最小字段集（`schema/content.rs:160-430`），与 03/07/08/20/21 章定稿字段不同；`Reaction` 与 20 章 §4.1 元素反应 `Reaction{a_tag,b_tag,result,requires}` / `RelRow{kind,range,weight_q,when,priority,cooldown,source,rule}` 不同名同义（自拟 `on/subject_tags/other_tags/then/priority/weight/cooldown/when`）——19 章已有 `ElemReaction` 消歧，20 章保留 `ReactionTable`，实现用 `Reaction` 名字贴近元素反应定义却字段不同，**存在命名混淆风险**。

**ID 与 wb_api 对齐（P2-2）**：实现用裸 `String`（+ `valid_ident`）作为 `CreatureId/RuleId/Tag/…`，未依赖 `wb_api`（`Cargo.toml:12-18` 仅 `wb_core/serde/ron/blake3`）。CRATE-03 允许（非必须）`wb_api`；但 main 已合入 `i1-wbapi`（`f3ab113`），`wb_api::content` 已有 `SpeciesId/TraitId/Tag/LocaleKey` 占位、`wb_api::ids` 有 `PowerId/Cell/TargetRef/Layer{3 变体}`。报告 §1/§8-1 仍写「`wb_api` 目前仍是 I0 占位」——相对 main 已过时；且 `wb_data::schema::creature::Layer`（6 变体 Ground/Water/Bed/Air/Cave/Sky，`schema/creature.rs:217-232`）与 `wb_api::ids::Layer`（Ground/Sky/Cave）**同名异义**，违 R0「跨 crate 类型以 wb_api/wb_core 为准，禁止另起同名类型」。`wb_data::Q12` 与 `wb_core::Q12` 同名双类型已在报告 §8-3 诚实披露并有 `to_core/from_core`（`q12.rs:60-87`），可接受。

**open 诚实性判断**：报告 §8 对 `wb_api/类型切换`、`blake3 直依赖`、`Q12 双类型`、`wb_mod/规则补丁`、`weights.ron/freq.ron`、`未建模 CreatureDef 字段`、`语义行号`、`热重载`、`hash 性能`、`文档同步` 均如实列出（部分 P1 项目也列在「未做（P1/P2）」），**整体诚实**；但**未披露**：DSL 缺失原子、内容定义 schema 与 owner 章差异、stage 2 Patch 继承顺序限制、`finish_parsed` 双重哈希/source_hash 语义、随机流未对齐、报告笔误（见 P1-1/P1-2/P1-3/P1-5/P2-9）。

### 2.2 检查项 2：DSL 闭合原子 — **PARTIAL**

- **单真源**：`crates/wb_data/src/dsl/atoms.rs` 是 `Cmp/Role/Selector/Trigger/Source/Condition/Effect` 唯一定义，serde 派生即 RON 语法；`lib.rs:60-70` 与 `dsl/mod.rs:13-20` 只重导出，校验器/索引/测试均从此读取，无第二份字符串表 ✅。数量自测：`Condition::atom_names()` = **47**、`Effect::atom_names()` = **40**（`dsl/mod.rs:27-32` 断言），与报告一致 ✅。注意 `atoms.rs:173` 文档注释写「共 50 个原子 + 5 个组合子」与实际 47 不符（P2-9）。
- **47 + 40 的来源**：逐项比对 `prototype/content-schema/src/model.rs:888-1031`，两者**完全同构同序**（原型亦 47/40）；即来自「20 章雏形 + 原型」，**不是** 20 章 §3.2 EBNF / §3.7「Condition 约 55、Effect 约 70」的定稿清单（**P1-1**）：
  - 20 章 §3.2 EBNF 有但实现缺的条件：`HasFlag(STR)`、`HasTrait(STR)`（实现用 `Trait(STR)`）、`InShade`、`EventArg(STR) == STR`（实现简化为 `EventArg(String)`）；`SameTarget`（rules.sample 注释提及）。
  - 20 章 §3.2 EBNF / `rules.sample.ron` 头列有但实现缺的效果：`ReduceArmor`、`FreezeCell`、`GrazeCell`、`DamageCrop`、`FelledChance`、`PlaceStructure`、`ModifyCarry`、`SetCellFlag`、`CacheSeed/PlantSeed`；`Damage(dmg, dice_or_int)` 实现为 `Damage(DmgType, i32)`（无骰子形式）。
  - 实现相对 20 章 EBNF 多出：`HungerOf/Layer/CanSenseTarget/Immune/Resist/Time/OnFire/Wounded/Armed/Domesticated/TamedBy/IsSapient/IsMythic` 等（多为合理扩展，rules.sample 扩展原子清单含 `HungerOf/ResistOf` 等）。
  - 20 章 §3.7 声明「扩展原子全部在 `wb_data::dsl::atoms` 登记；未登记原子 = 加载期 error」；当前未登记原子会以 serde `E-PARSE-RULE` 报错（满足「error」但非原子级诊断），且 20 章合法规则会解析失败。
- **§7.3 十处修正逐条**（对照 `atoms.rs:7-24`、`tests/hash_and_dsl.rs:164-281`、`tests/pipeline.rs:605-622`）：
  1. 比较运算符闭合枚举 `Cmp::{Lt,Le,Eq,Ge,Gt}(Q12)`：`Hunger(Gt(0.30))`、`Dist(Other, Le(9.0))`、`ResistOf(Other, Poison, Ge(0.5))`；非法 `Hunger(> 0.30)` 解析失败 ✅（测试断言）。
  2. 未加引号标识参数：`ReplaceStr(path:, value:)`、`Proportional{path,factor}`、`Source::Derived{from}` 命名参数；`Derived("tpl")` 失败 ✅。
  3. 量纲统一：概率/速率/统计量 Q12 `in_01`；距离格 Q12；`PackSize(Ge(2))` 解析为 Q12 8192、求值 `÷4096` 还原（`index.rs:1014-1023`）；校验范围齐（`validate.rs:2140-2198`）✅。
  4. 示例自相矛盾：`Exists(Selector)`、`First/Count(Selector, Cond)`、`Nearest("tag", radius)`、`If(cond,then,else)`+`NoOp`、`Not(HasEffect("wet"))`、`PickNeighbor{radius,candidates,require,effect}` 全命名、`Role::NoneRole` serde rename `None`（`PushIntent("seek_shade", None, 30)` 解析为 `Role::NoneRole`）✅（测试 `hash_and_dsl.rs:220-258, 605-622`）。
  5. 事件名参数：**部分**——保留 `Event("ability:fire_breath")` 字符串 + 新增 `Registry.event_kinds` 前缀校验（`validate.rs:547-587`，测试 `pipeline.rs:457-472`）；但索引 key 仍为完整 `event:ability:fire_breath`（`dsl/ast.rs:257-269`、`index.rs:86-91`），**未按 20 章 §3.7-5 规范化为 `(EventKind, Option<SymbolId>)` 入索引**，仍有 `ev_index` 按参数碎片化（P1-1 子项）。
  6. 标签/元素/免疫命名空间：注册表 `tags` 统一登记（`registry.ron` 含 `fire_immune/flammable/immune_plague/zombie_of`）；生物/规则 tags 分开（规则 tags 不做标签表校验）；`Immune(DmgType)` 独立 ✅（部分：`SpawnCorpseVariant` 首参仍为 tag 前缀而非 CreatureId，沿用原型）。
  7. `Option` 与 RON：`load::ron_options()` 统一 `Extensions::IMPLICIT_SOME`（`load.rs:82-84`），所有 RON 解析（含 generator/测试 helper/bench 的 registry 读取？——bench 第 649 行用 `ron::Options::default()` 读 registry，registry 无 Option 字段，OK）；`#[serde(default)]` 仅作者层默认值 ✅。
  8. 枚举命名与保留字：`abstract` rename、`ReproMode::None` rename `none`、`GroupKind::Tribe`、`Niche::FilterFeeder` ✅；`SpeciesPrototype` 注释「类目只是默认档案，由 tags 与 lod_class 决定」✅。
  9. 索引友好写法：`collect_required_tags` 只采集顶层正合取（`All` 递归，遇 `Any/Not` 停；subject 优先、target 其次；`TagOf/HasTag(Self/Other/Target)`）✅（`dsl/ast.rs:223-253`，单测 `dsl/mod.rs:55-70`）；**但** 20 章 §3.7-9 与原型 §4.4-2 要求的「`validate()` 对无 subject tag 约束规则给 warning」**未实现**（仅 `rule_tag_constraint_counts` 统计函数 `validate.rs:3642-3656`，18 个 W 码中无此项），规则无 tag 约束时只静默进 wildcard。
  10. `Log(scope,key)` 作用域校验 `rule|myth|event|disease` + key 必须含 `.`（`validate.rs:2548-2571`）；规则 tags 与生物 tags 分开 ✅（20 章 §2.3 另写含 `faith`，§3.7-10 仅 4 种——章内自相矛盾，实现按 §3.7-10，P2-4）。

### 2.3 检查项 3：加载/校验/诊断 — **PARTIAL**

- `ContentDiagnostic`（`validate.rs:47-67`）：`severity/code/file/line/col/entry_id/field_path/message/hint` 九字段齐全 + `Serialize` + `render()` 输出 `error[CODE] file:line:col [entry] @ path: message | hint: ...`（`validate.rs:124-143`，单测 `validate.rs:3673-3702`）✅。
- 码表：`codes` 45 个 E + 18 个 W（`validate.rs:150-278`），`ALL_ERROR_CODES` 45 项（`281-327`）、`ALL_WARNING_CODES` 18 项（`330-349`），唯一性/数量测试（`validate.rs:3704-3722`）；逐码 grep 确认**全部被代码真实发出**（无死码）✅。22 类原型码全部保留 + 新增 `E-UNREAD-FIELD/E-SCHEMA-VERSION/E-PARSE-CONTENT/E-PARSE-PATCH/E-PATCH-TARGET/E-PATCH-OP` 与 `W-SCHEMA-VERSION-MISSING/W-RULE-DEPTH/W-RULE-COND-SIZE/W-UNKNOWN-FILE` ✅。
- 未读字段审计：`#[serde(deny_unknown_fields)]` 于所有结构体；`parse_diag` 识别 `unknown field`/`Unexpected field named` → `E-UNREAD-FIELD`，带 `ron::SpannedError.position` 的 `line:col` + 字段名提示（`load.rs:110-168`）；测试 `pipeline.rs:235-259` 覆盖生物与规则，断言 `line:col` Some 且 hint 含 `hp_`；invalid 夹具 `bad_unknown_field.ron` 测试断言 `line/col` 为 Some（`bad_enum.ron` 精确 6:28）✅。局限：未按 TOOLCHAIN `serde_ignored`/`serde_path_to_error` 路线（DT-38 允许二者二选一，但 D-12 建议「兼容未来字段处用 serde_ignored」）；`entry_id=None`、`field_path="<parse>"`；单文件首错即停、同文件其余错误不报（P2-3）。
- `E-SCHEMA-VERSION`：`schema_version != CONTENT_SCHEMA_VERSION` 与 `min_reader > CONTENT_SCHEMA_VERSION` 各报一条（`load.rs:492-528`）；缺失 schema.ron 警告不阻断（`load.rs:529-542`）；测试 `pipeline.rs:343-381` ✅（宽松策略已由测试锁定）。
- 闭集 Patch 码：`E-PATCH-TARGET`（命名空间不支持或目标不存在）、`E-PATCH-OP`（路径/动词非法）在 `patch.rs:160-208` 发出，测试 `patch_and_content.rs:69-108`；`E-PARSE-PATCH` 测试 `patch_and_content.rs:171-186`（含 line/col）✅。
- 错误样例（file:line:col + hint）：`data/invalid/creatures/{bad_enum,bad_unknown_field,bad_patch,bad_range,cycle_a,cycle_b,missing_parent}.ron` 与 `invalid/rules/bad_rules.ron`；`collect_invalid_diags`（`load.rs:1447-1513`）合并主数据解析 invalid 夹具，测试 `pipeline.rs:262-340` 断言 22 个原型码 + E-UNREAD-FIELD 均出现、解析/未读错误必有行列、每条错误必有 hint 或行列、6 条最近合法值建议（`Predator/deer/carnivore/damaged/wolf_grey/tpl_grazer_base`）✅。语义错误无行号（报告 §8-5 诚实声明；原型同）。
- **RON 版本口径（P1-4）**：`crates/wb_data/Cargo.toml:14-18` 为 `serde = "1"`（lock **1.0.230**）、`ron = "0.8"`（lock **0.8.1**）、`blake3 = "1"`（lock **1.8.9**），均**未精确锁 `=x.y.z`**；`TOOLCHAIN_DECISIONS.md:94-97, 348-354, 527` 要求 `serde = "=1.0.230"`、`ron = "=0.12.3"`（DT-37：原型 0.8.1 → I2 升级并核对 5 个 breaking）、`serde_ignored = "=0.1.14"`、`serde_path_to_error = "=0.1.20"`、`thiserror = "=2.0.21"`；`blake3` 行（:83）归属 `wb_core`（Digest32 包装）/`wb_save`，wb_data 直接依赖未获授予。报告 §1 只写「ron 0.8.1」「DEV_STANDARDS §2.3 批准清单」，未提 TOOLCHAIN 版本口径与 CI 冲突。
- 加载阶段 0–5：`load.rs:41-76` `Stage` 六值 + `name()` + `COUNT=6`；`load_dir = read_dir → load_sources`；`read_dir` BFS 字典序归类 10 个子目录 + `other` 顶层未知文件（`load.rs:362-445`）；`parse_sources` 解析全部 + schema/registry 检查 + `W-UNKNOWN-FILE`（`483-624`）；`resolve_creatures` 继承/补丁/变体（`1019-1282`）；`apply_patch_lists` 阶段 2/3（`1357-1376`）；`validate_all`（`1390-1397`）；`Index::build` + 哈希（`1399-1403`）——**阶段 2/3 实际在 resolve 之前执行**（P1-3）。

### 2.4 检查项 4：索引/性能 — **PASS**（含 P2）

- 复合倒排：`TagBuckets{wildcard, by_subject, by_target}`（`index.rs:310-355`）；`Index::build` 先统计 subject 标签需求频次（`469-486`），每条规则按 `need_subject`（优先）或 `need_target` 中最稀有标签入**恰好一个**桶，否则 wildcard（`505-568, 575-612`）；查询 `collect` 取 wildcard + 主体实际标签桶 + 对象标签桶（`329-347`）；测试 `index_match.rs:304-367` 断言 wildcard=1、候选 3、位集后 2、`r_c` 被排除；`t6_index_frozen...` 断言每事件桶 posting 总和 == 扁平 ev_index 长度（规则不重复进桶，`index_match.rs:80-90`）✅。
- 周期分桶：`Tick(every)` 规则不进 `ev_index`，按 `every` 分桶并在桶内做同样标签复合倒排（`index.rs:494-503, 576-612`）；查询先 `hash_offset(runtime_id) % every == tick % every`（`1213-1228`）；测试 `index_match.rs:345-366`（命中→1 候选，错峰不命中→0）✅；`t6_index_frozen` 断言 `periodic_total == n_tick_rules`、`ev_index` 无 `"tick"` 键 ✅。
- 条件编译：`Cc`/`CSelect` 全部 `u16` 下标 + 位集（`index.rs:121-304`）；`compile_query` 每次查询编译一次 `EvalCtx`（状态/特质/免疫/感知/群系/天气/事件参数/区域 → 位集/ID，`911-...`）；`eval_cc` 无字符串比较（`1045-1101`）；等价性测试 26 查询 × 29 规则（5 烟测 + 21 LCG 变异）逐条比较 `eval_cond` vs `eval_cc`（`index_match.rs:154-209`）✅（注意：两者共享同一选择器近似实现，等价性成立但不证明选择器语义完整）。
- `pair_cache`：`BTreeMap<(def_key, event_slot, targ_bits), Vec<u32>>`，`PAIR_CACHE_LIMIT=4096`，`&self` 经 `RefCell` 懒填充；命中走 `map.contains_key` → 直接遍历缓存列表、`hits+=1`；未命中收集候选后 `misses+=1` 并（未满时）插入克隆（`index.rs:370-408, 1181-1211`）；`pair_cache_stats()` 暴露 hits/misses/entries；测试 `index_match.rs:137-151`（1 hit / 1 miss / 1 entry）✅。真实生效但基准随机查询命中率 0（报告 §7.2 如实说明）。
- 确定性顺序：`(priority DESC, rule_id ASC)` 预计算 `rank: Vec<u32>`（`index.rs:517-530`），桶内/命中排序只比整数；全量 `BTreeMap`/排序 `Vec`（库内 grep 无 `HashMap`）；测试 `index_match.rs:22-93` 校验所有列表冻结序、`t0_matching_is_deterministic` ✅。
- 权重掷骰前置：`try_rule` 先位集过滤 → 若 `w<4096` 且 `roll_q12 >= w` 短路（跳过 `when`）→ `eval_cc` → push（`index.rs:1155-1179`）；与 20 章 §3.3 语义顺序（`when` 后掷骰）数学等价（两者独立输入），命中集合与原型一致（`matched 61.5` vs 原型 59–63；烟测 5 场景与原型相同，`index_match.rs:96-118`）✅。随机流口径偏差见 P2-5。
- 性能复现：见 §1 表——500/5000 6.90 µs（报告 7.00，原型 7.30）；1000/20000 28.40 µs（报告 25.4，原型 44.6 → 1.76×）；TagNormalized 6.40 µs（报告 6.80，原型 44.6 → 6.6×）；候选 ev/tick 与报告逐位一致（131.6/93.6、510.6/371.8、104.5/63.7），命中 14.9/61.5/7.6 一致。加载时间差 1–6% 属 Windows 背景负载波动（报告自身声明 ±20–40%）。
- §7.6 目标「20k 规则每事件候选 ≤20、单次查询 ≤5 µs」：报告 §0/§7.2/§8 明确写「**未达到**：候选 168/查询、6.8 µs」，并给出原因（随机规则集不偏向主体标签、主体平均 2.7 个标签桶、`pair_cache` 随机查询命中 0）与 P1 方向（扁平字节码、模板×标签对展开、def_key×event 位集缓存）——**如实，不夸大** ✅。
- 性能口径注意点：TagNormalized 的规则标签取 `arch.primary_tag()`（`generator.rs:1118-1120`），与规则 arch 相关而非真实模板×标签对展开，候选 168 是合成分布的选择性上限参考（报告 §7.2 已注明「随机规则集」局限与真实展开待验证，未过度宣称）；bench 示例第 649 行读 registry 用 `ron::Options::default()`（无 Option 字段，结果正确）。`results/run1..3.txt` 与报告一致 ✅（仅 §0 第 16 行「候选 168 vs 1513」笔误，应为 1399，见 P2-9）。

### 2.5 检查项 5：hash / patch / generator / q12 — **PARTIAL**

- **content_hash 三层**（`hash.rs`）：
  - `source_hash_of_files`：按 `(path, text)` 排序，换行 CRLF/CR→LF 规范化后逐文件 blake3，域分隔 `wb_data.source.v1` + 长度前缀汇总（`hash.rs:20-21, 47-49, 88-110`）；与文件顺序、CRLF 无关，注释/空白变更敏感（测试 `hash_and_dsl.rs:23-41, 43-64`）✅。
  - `data_hash_of`：域分隔 `wb_data.data.v1` + `CONTENT_SCHEMA_VERSION` + 排序去重的 `canonical_registry` + 按 id 排序的 abstract/具体/变体 `CreatureDef`（变体附 `variant_of`）+ 按 id 排序的规则 + 排序的 biome/power/reaction/good/recipe/prototype，用 `ron::ser::to_string` 规范化序列化 + 长度前缀（`hash.rs:112-220`）；继承与变体、内容定义均计入（测试 `hash_and_dsl.rs:108-161`）；与路径/文件顺序/定义顺序/注释无关 ✅。
  - `rule_hash_of`：`blake3(domain || data_hash || schema_version || sim_version || core_constants_hash)`（`hash.rs:222-237`），`SIM_VERSION=1`，`core_constants_hash` 由字面常量 `[10,400,4,40,4096,12]` 派生（`hash.rs:29-39`，报告 §8-2 诚实声明为占位，待接 `wb_core`）；`rule_hash` 分量敏感性测试 `hash.rs:312-321` ✅。
  - blake3 取舍诚实：报告 §1/§8-2 明确「直接依赖 blake3 1.8.9（DEV_STANDARDS §2.3 批准清单，纯 Rust）」及「待 wb_core 统一包装后切换」——诚实；但相对 TOOLCHAIN_DECISIONS 的归属表与 CI 门禁是缺口（P1-4）。
  - 口径问题（P2-8）：`hash.rs:8` 称「只覆盖影响模拟的字段值」，但实际序列化整个 `CreatureDef`（含 `source` 作者说明、`loc/sprite/palette` 资产名、`extends/patch/variants` 作者层声明）与整个 `RuleDef`（含 `source/tags`），改 `source`/`sprite`/`loc` 也会改 `data_hash`；`source_hash` 用 `SourceSet::all_files()` 不含 `other/` 未知顶层文件；`canon()` 序列化失败静默回退 `"<serialize-error>"`；`rule_hash` 无 `script_hashes`（I-01 裁决无脚本，可接受）。
- **Q12**（`q12.rs`）：`Q12(i32)` 1.0=4096；`from_f64` 有限性/溢出检查 + half-away-from-zero（`q12.rs:39-48`）；反序列化 `visit_i64/u64/f64`，整数字面量按倍数（`"2"` → 8192）✓；序列化输出 `f64` 4 位小数（相邻 Q12 步长 1/4096≈0.000244 > 0.0001，4 位小数舍入不碰撞）；与 `wb_core::Q12` `to_core/from_core` 往返测试（`q12.rs:61-87, 150-160`）；`in_01`、边界/NaN/溢出测试 ✅。
- **Patch**（`patch.rs`）：闭集 `PatchVerb{Append, Override, Remove}`（`patch.rs:25-32`）符合 CRATE-03 P0「append/override/remove」；`PatchValue{Text,Int,Q12,List}`、`PatchWhen{HasMod,HasTag}`、`ContentPatch{patch_id,target,op,path,value,when}`、`PatchList`、`PatchRecord`；稳定 id 解析 `species:<id>`/`creature:<id>`/`base:<id>`/裸 id，其它命名空间 → `E-PATCH-TARGET`（`patch.rs:106-117, 160-176`）；`apply_one` 映射到 `load::apply_patch` 的 `PatchOp`（tags append/remove/override + 白名单数值/字符串 override），错误 `E-PATCH-OP`（`patch.rs:231-311`）；账本记 `file/patch_id/target/op_kind/path/applied`（`patch.rs:83-96, 135-209`）；测试 `patch_and_content.rs` 6 项 ✅。
  - 缺陷：**执行于 `resolve_creatures` 之前**（P1-3）；`PatchRecord` 缺 SAVE-19 的 `content_hash`/`source_mod`；结构名 `ContentPatch` 与 `MODDING_TEMPLATE.md` §4 示例 `Patch(...)` 不同、动词无 `Merge/Relative/Replace`（报告 §8-4 已诚实列为 wb_mod P1）；变体展开 id 不能作为 target（P2-10）。
- **generator**：`GenProfile::{ProtoMix,TagNormalized}`（`generator.rs:19-24`）；自研 SplitMix64 变体 `Rng`（无 `rand`）、`below/range/chance`；生成模板/具体/变体/阶段、规则 3 模板 + 混合 source、20% Tick(2..20)（`generator.rs:1091-1141`）；`serialize_ron` 用 `PrettyConfig` + `IMPLICIT_SOME` + `struct_names(false)` + `compact_arrays(true)`（`generator.rs:146-158`）；500/5000 与 1000/20000 生成均 0 error/0 warning（基准日志与 `tests/index_match.rs:370-470` 断言）✅；确定性由固定 seed 与测试 `t0_generator_profiles_and_bucket_shapes` 覆盖（未单独断言两次生成文本相等，可由同 RNG 推出）。`TagNormalized` 的标签取 `arch.primary_tag()`，属合成相关分布（P2-12）。`q()`/`serialize_ron` 内 `expect` 作用于内部常量/可序列化类型，无外部输入触发。
- **q12 用途**：`Q12` 用于 schemas、DSL 比较阈值/概率、校验范围、索引求值/掷骰、哈希序列化；`q12.rs` 2 个单测。

### 2.6 检查项 6：测试 / 规范 — **PASS**（含 P2）

- 51 测试 + 1 doctest（单元 17：q12 2、dsl 4、hash 3、validate 4、index 2、patch 2；集成：pipeline 15、index_match 7、patch_and_content 6、hash_and_dsl 6；doctest 1 `no_run` 编译）✅ 全过。质量：正/反/边界/确定性均有——如 `t6_cycle_and_missing_parent_are_reported_not_panicking`（不 panic 断言）、`t6_invalid_fixture_diagnostics_cover_required_classes`（22 码 + hint/行列）、`t0_q12_rounding_and_boundaries`（NaN/溢出/负数舍入）、`t0_compiled_eval_matches_original_eval_under_engine`（26×29 等价）、`t0_source_hash_vs_data_hash_separation`（三层哈希分离）、`t0_composite_buckets_select_only_matching_tag_lists`（倒排选择性 + pair_cache + 周期错峰）——非装饰性断言为主 ✅。缺口：无 proptest 属性测试（TESTING T1 列 `Q12` 代数、`when` 无 panic）、无 fuzz/畸形 RON 回归、无 `finish_parsed`/`load_sources` 一致性测试、无继承字段补丁/变体补丁目标测试、无 `smoke_scenarios` 缺物种 panic 测试（P2-11）；测试命名 `t0_/t4_/t6_` 前缀符合 TESTING §3.2。
- `#![forbid(unsafe_code)]`：`lib.rs:58` + workspace lints（`Cargo.toml` `[workspace.lints.rust] unsafe_code="forbid"`）✅；grep 源码无 `unsafe` 非属性/注释用法。
- 允许依赖范围：`Cargo.toml:12-18` 仅 `wb_core` + `serde`（derive）+ `ron` + `blake3`；无 `wb_sim/wb_world/wb_save/wb_render/bevy/wb_script/wb_mod` ✅（CRATE-15 禁止边满足）；第三方均在 DEV_STANDARDS §2.3 已定方向清单（`serde/ron/blake3`），但版本/精确锁/TOOLCHAIN 授予表与 CI 门禁见 P1-4。
- 库内无 `Instant/SystemTime/HashMap/thread::sleep/rand`（grep 空；`Instant` 仅在 `examples/bench_wbdata.rs`）；无墙钟/`HashMap` 迭代序进入哈希/索引 ✅。
- 库内 panic/`expect` 路径：`generator.rs:123,157`（内部常量/自生成类型）、`index.rs:1274`（`smoke_scenarios` 缺具体物种时 `panic!`）、`load.rs:1449`（`collect_invalid_diags` 读主数据目录 `.expect`）——均非主加载路径，但为公开 helper 的 panic 路径（P2-7）；`hash.rs:112-116` `canon` 用 `unwrap_or_else` 兜底不 panic（P2-8）。
- 报告与 docs：`docs/I2_WBDATA_REPORT.md` 220 行，结构完整（结论/依赖/模块/阶段/码表/§7.3 十修正对照/索引改进/基准/未闭合项/测试清单/门禁）；§8 未闭合项对 `wb_api/blake3/Q12/wb_mod/weights.ron/freq.ron/热重载/文档同步` 诚实；**未闭合项均非阻塞**（P1 级未闭合项 `freq.ron`/`weights.ron`/`derive` 属后续里程碑，但应在报告标明优先级与归属）；文档同步项（`DEV_STANDARDS §2.2`、`ARCHITECTURE §97` 的 wb_data 依赖列）待合入时更新（实际合并树中这两处仍是旧文——因 docs 未改；应在合并提交/后续 docs 任务同步）。

### 2.7 检查项 7：可合并性 — **PARTIAL**

- 分支基线：`merge-base main feat/i2-wbdata = 393da1a`；`git diff --stat main...feat/i2-wbdata`（自 merge-base）仅 `crates/wb_data/**` + `docs/I2_WBDATA_REPORT.md` + `Cargo.lock`。main 侧 `393da1a..main` 未触碰 `crates/wb_data/{Cargo.toml,src/lib.rs}`（仍为 I0 占位）与 `docs/I2_WBDATA_REPORT.md`；改动面在 `Cargo.lock`（main +27：wb_mod/wb_net/wb_narrative；分支 +172：serde/ron/blake3 等传递依赖）。
- `git merge-tree --write-tree main feat/i2-wbdata` exit 0 → **无冲突**（`Cargo.lock` 双方改动位于不同 hunk，自动合并成功）。
- 合并树（main + i2-wbdata）在临时目录验证：`cargo metadata --locked --offline` OK；`cargo test --workspace --locked --offline` **全绿**（37 个 ok，含 wb_data 51+1、wb_core/wb_api/wb_world/wb_save/wb_sim 等 main 既有测试）→ 无编译/测试级合并破坏；`wb_core::Q12::from_bits/to_bits` 与 `wb_core::fnv1a_64` 在 main 均在，切换平滑。
- **唯一合并阻断：main 的 CI `deps` job**（`.github/workflows/ci.yml` main 版第 66–99 行）仍为 I0「零第三方依赖」门禁：`allowed_workspace` 仅 13 个 workspace crate（合并树 Cargo.lock 额外 20 个第三方包：`arrayvec base64 bitflags blake3 cc cfg-if constant_time_eq cpufeatures find-msvc-tools libc proc-macro2 quote ron rustversion serde serde_core serde_derive shlex syn unicode-ident` → FAIL）；`check_direct_deps wb_data "wb_core wb_api"`（合并后 wb_data 直接依赖 `wb_core blake3 ron serde` → FAIL）。该门禁将由在飞任务 `fix-toolchain`（worktree `game-worktrees/fix-toolchain`，分支 `fix/toolchain-docs`，base main 9d94a75，任务「应用 TOOLCHAIN_DECISIONS D-01..D-18 到 docs/CI/toolchain + 依赖授予表」）更新为白名单。
- 合并顺序建议：
  1. 先合 `fix/toolchain-docs`（更新的 CI `deps` 白名单/授予表落地 main），或由主进程在合并 i2 时同步提交 CI 门禁补丁（建议补丁单独提交，保留「首次引入三方依赖经评审」记录）；
  2. 合 `feat/i2-wbdata`（零冲突）；合并后在 main 重跑 `fmt --check`、`clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo run -p wb_data --release --example bench_wbdata` 并核对基准；
  3. i2-wbmod 分支基于 `feat/i2-wbdata 5c713d1`，在 i2 合入后 rebase 到新 main；
  4. 合并时同步文档/切换要点：
     - 建议将 `wb_data` 依赖改为精确锁（`serde = "=1.0.230"`、`ron = "=0.12.3"`、`blake3 = "=1.8.9"`），并按 TOOLCHAIN 的 DT-37 核对 ron 0.12.3 的 5 个 breaking（`ron::Options`/`implicit_some` API 名 `[待验证]`）后重录基准；若本轮不升级 ron，须在 INBOX/报告记录豁免理由，避免与 TOOLCHAIN 表长期不一致。
     - `wb_core` 切换：待 `wb_core` 提供统一 `blake3` 包装/`Digest32` 实现与 `sys.rs/time.rs` 常量表后，`hash.rs` 改调 `wb_core`、`core_constants_hash` 改从 `wb_core` 常量派生，`SIM_VERSION` 接 `wb_core` 版本常量；`wb_core::Q12` 支持 serde 后 `q12.rs` 改 `pub use wb_core::Q12`（当前 `to_core/from_core` 已桥接，但双类型与 20 章/类型登记需裁决）。
     - `wb_api` 切换：main 已有 `wb_api::content::{SpeciesId,TraitId,Tag,LocaleKey}`（String 占位，TODO(v0.3) 待裁决归属与是否驻留符号）与 `wb_api::ids::{PowerId,Cell,TargetRef,Layer}`；wb_data 需与主进程裁决：内容 ID 是否改用 wb_api 包装（或登记 wb_data 为 owner 并在 02 类型登记簿登记），`PowerDef` 与 `PowerOp.params`/`Cell`/`TargetRef` 对齐；`Layer` 同名校验：`wb_api::Layer`（3 变体）与 `wb_data::schema::creature::Layer`（6 变体）须合并为单一定义（20 章/03/09 层表为准）或改名。
     - `docs/I2_WBDATA_REPORT.md` 升版：v0.2 → v0.3 引用、修正「wb_api 仍 I0 占位」、补未披露项（P1-1/P1-2/P1-3/P1-5）、修正「1513」「xp/level」；同步 `docs/DEV_STANDARDS.md §2.2` 与 `docs/ARCHITECTURE.md §97` 的 wb_data 依赖列。
     - 与 main 已有 crate 的接口：`wb_sim/wb_save/wb_headless` 当前在 main 为占位/旧实现，不消费 wb_data API；I3 接入时注意 `Index` 的 `RefCell` 非 `Sync`（P2-6）与随机流口径（P2-5）。

---

## 3. 问题清单

### P0（0 项）

无。

### P1（5 项，需修或合入后立即补丁 + 报告登记）

**P1-1｜DSL 原子集与 20 章定稿存在未披露缺口，事件名索引与索引友好告警只部分落实**
- 位置：`crates/wb_data/src/dsl/atoms.rs:175-280, 416-524`；`dsl/ast.rs:257-269`；`index.rs:86-91`；`validate.rs:3642-3656`；对照 20 章 §3.2 EBNF（`从零开始…/20-….md:411-452`）、§3.7（:535-553）。
- 事实：`Condition` 47 原子 + `Effect` 40 原子与 `prototype/content-schema/src/model.rs:888-1031` 完全一致；20 章 §3.2/§3.7 的 `HasFlag`、`HasTrait`（实现为 `Trait`）、`InShade`、`EventArg(...)==STR` 及效果 `ReduceArmor/FreezeCell/GrazeCell/DamageCrop/FelledChance/PlaceStructure/ModifyCarry`（及 `rules.sample.ron` 头列 `SetCellFlag/CacheSeed/PlantSeed`）均未登记；20 章定稿类规则会以 `E-PARSE-RULE` 解析失败。§3.7-5 要求事件 `(EventKind, Option<SymbolId>)` 规范化入索引，当前 `event:ability:fire_breath` 仍按完整字符串分桶（`ev_index` 碎片化；`event_kinds` 只在校验期检查前缀）。§3.7-9 要求 `validate()` 对无顶层 subject 标签约束的规则发 warning，仅实现 `collect_required_tags` 与统计函数 `rule_tag_constraint_counts`，未接入 `validate_rule`（18 个 W 码中无对应码）。报告 §2.2/§5 未列出缺失原子。
- 修法：① 在 `dsl/atoms.rs` 逐项补登 20 章原子并在 `validate_condition/validate_effect/index::compile_cond/compile_select/Cc` 补校验与编译分支（未实现执行器的原子先按「已登记但 wb_sim 执行器待 I3」返回清晰诊断，保持「未登记即 error」）或主进程裁决以 prototype 47+40 冻结为 v1 并在 20 章 R2 同步删减/标注；② `Trigger::Event`/`ev_index` 规范化为 `(EventKind, Option<SymbolId>)` 键（保留旧字符串兼容转换），减少 key 碎片；③ 新增 `W-RULE-NO-SUBJECT-TAG`（或 20 章指定码）并在 `validate_rule` 对无 subject 标签约束的非模板规则 warning；④ 报告 §2.2/§5/§8 如实列出差异与裁决结论。

**P1-2｜内容定义 schema（RecipeDef/GoodDef/BiomeDef/PowerDef/Reaction/SpeciesPrototype）为自拟最小占位，与 owner 章不一致且报告未披露**
- 位置：`crates/wb_data/src/schema/content.rs:160-181（BiomeDef）、225-253（PowerDef）、268-293（Reaction）、329-348（GoodDef）、365-384（RecipeDef）、405-422（SpeciesPrototype）`；对照 `synthesis/blueprint/CONTENT_BUILDINGS_ITEMS_TECH.md:78-96（ItemDef）、768-790（RecipeDef）`、07 草案 `:687-700`、03 草案 `:707, 743-751`、`research-weather-disaster-powers.md:907-920`、20 章 §4.1（`:560-575`）、`C-03/TYPE-29`。
- 事实：`RecipeDef` 实现 `station/inputs: Vec<(String,u16)>/outputs/time_ticks/spoil_ticks: u32/tags`，与 07/TYPE-29 的 `facility/tech/inputs: [Consume{kind,qty,optional}]/outputs/byproducts/work_ticks/skill/tool/batch_max/spoil_ticks: Option<u32>/quality_from_skill/conditions/good_equiv` 字段名/类型/语义均不同（07 明言「唯一内容定义在 wb_data，不得另起同名类型」）；`GoodDef` 6 类目 `Food..Medicine` vs 07 的 `ItemDef` 22 类目 + 16 商品 `Good`；`BiomeDef` 用 `String id + loc/tags/temp_c/moisture/elevation_m/forage` vs 03 的 `BiomeId` 枚举(26) + `key/domain/priority/tree_density_permille/veg_base/cost_ground/cost_water/harness_color/degrade_to/pft_base`；`PowerDef` 自拟 `kind/base_radius/max_radius/default_strength/cost_faith/cooldown_ticks/params: Vec<PowerParamDef{name,min,max,default}>` vs 21 研究稿 `category/handler/radius: Range(default,min,max,unit)/strength: Range/charges/faith_cost/max_active_per_kind/require/preview/undoable/icon`；`Reaction` 自拟 `{id,on,subject_tags,other_tags,then,priority,weight,cooldown,when}` vs 20 章元素反应 `Reaction{a_tag,b_tag,result,requires}` 与 `ReactionTable` 的 `RelRow{kind,range,weight_q,when,priority,cooldown,source,rule}`（且 19 章已裁定元素类型命名 `ElemReaction` 以消歧）；`SpeciesPrototype` 自拟 `{id,loc,lod_class,tags,diet,notes}` vs 20 章/04 的生态投影 `{diet 掩码, evolve_from, variant_bands, 承载量}`。
- 诚实性：报告 §2.1 称其为「`CRATE-03` 要求的最小集」，§8-5 只提「`ItemDef` 独立文件」，未说明以上字段级差异，亦未标注「待 owner 章定稿替换」。
- 修法：至少在报告 §8 增列「内容定义 schema 占位与 owner 章差异表 + 替换里程碑（I6/07/03/21 R2 后）」并同步 INBOX 请 owner 裁决；如可能，本轮即按 07/TYPE-29 修正 `RecipeDef` 字段（`facility/work_ticks/spoil_ticks: Option<u32>/byproducts`），其余标注 `TODO(owner 章定稿)` 并保持校验/加载兼容层。

**P1-3｜阶段 2/3 闭集 Patch 在 `resolve_creatures` 之前作用于原始定义，继承字段/继承标签/变体 id 无法打补丁（且与阶段表顺序相反）**
- 位置：`crates/wb_data/src/load.rs:1357-1379`（`finish_parsed` 先 `apply_patch_lists(&mut parsed.creature_raw)`，后 `resolve_creatures`）；阶段文档 `load.rs:8-13` 与 `docs/I2_WBDATA_REPORT.md:80-85` 写阶段 1 含 resolve、阶段 2 在阶段 1 之后；`patch.rs:122-213, 231-311`；`docs/MODDING_TEMPLATE.md:95-113`。
- 事实：`apply_patch_lists` 只查 `creature_raw`（解析后的原始 `CreatureDef`，继承字段为 `None`、tags 未并集、变体未展开）。因此：① 补丁继承来的字段（如 `deer` 的 `hp` 来自 `tpl_grazer_base`、`wolf_grey` 的 `locomotion.walk`）会因字段 `None` 报 `E-PATCH-OP`（`load.rs:705-709, 717-719` 等）；② `when: HasTag(tag)` 只看原始 `d.tags`（`patch.rs:148-157`），不认父模板并集的标签；③ 变体展开 id（如 `species:wolf_grey.white`）不在 `creature_raw` → `E-PATCH-TARGET`（`patch.rs:177-190`）。现有测试 `tests/patch_and_content.rs:28-66, 111-136` 只对自身声明字段/标签的 `wolf_grey`/`deer` 打补丁，未覆盖继承字段；报告 §8-4 只说「仅支持生物…留待 wb_mod P1」，未披露继承顺序限制。
- 修法：将 `apply_patch_lists` 移到 `resolve_creatures` 之后，对 `CreatureSet.defs`/`concrete` 中的定义打补丁（或对 raw 应用后重新合并继承并保持变体展开）；`HasTag` 对合并后 tags（含继承并集）求值；支持 patch 目标为变体展开 id；补测试：模板继承字段 override、继承标签 `HasTag`、变体 id 目标 + `when: HasMod` 账本；同步报告阶段表/§8-4。

**P1-4｜工具链/依赖口径未按 TOOLCHAIN_DECISIONS 落实（ron 0.8.1 ≠ =0.12.3、未精确锁、缺 serde_ignored/serde_path_to_error/thiserror），且合并后 main 的 CI `deps` 门禁必失败**
- 位置：`crates/wb_data/Cargo.toml:12-18`；`Cargo.lock`（ron 0.8.1 / serde 1.0.230 / blake3 1.8.9）；`Cargo.lock`（合并树）：20 个第三方包 `arrayvec base64 bitflags blake3 cc cfg-if constant_time_eq cpufeatures find-msvc-tools libc proc-macro2 quote ron rustversion serde serde_core serde_derive shlex syn unicode-ident`；main `.github/workflows/ci.yml:66-99`（`allowed_workspace` 仅 13 workspace crate；`check_direct_deps wb_data "wb_core wb_api"`）；`TOOLCHAIN_DECISIONS.md:18, 83, 94-97, 318, 348-354, 499-500, 527`。
- 事实：TOOLCHAIN_DECISIONS 要求 `wb_data` 直接依赖精确锁 `serde = "=1.0.230"`、`ron = "=0.12.3"`（DT-37 原型 0.8.1 → 升级并核对 5 个 breaking）、`serde_ignored = "=0.1.14"`、`serde_path_to_error = "=0.1.20"`、`thiserror = "=2.0.21"`（dev 另有 `proptest/insta/trybuild/arbitrary`）；`blake3` 归 `wb_core`（Digest32 包装）/`wb_save`，wb_data 直接依赖未授予；原则「直接依赖精确锁 `=x.y.z`」。合并树 `cargo test --locked` 实测通过（见 §2.7），但 CI `deps` job 会因第三方包与 wb_data 直接依赖白名单直接 FAIL。报告 §1/§8-2 只提 `blake3` 直依赖 open，未提 RON 版本/精确锁/缺依赖/CI 门禁。
- 修法：先合 `fix/toolchain-docs`（D-01..D-18 更新 CI 依赖授予表/白名单）或同步提交 CI 门禁补丁；`Cargo.toml` 改为精确锁版本并升级 `ron = "=0.12.3"`（核对 `ron::Options`/`implicit_some` API、重录 `results/run{1,2,3}.txt` 与报告基准），或由主进程书面豁免 RON 升级并在 TOOLCHAIN/INBOX 登记；`blake3` 待 `wb_core` 统一包装后移除直依赖；按需引入 `serde_ignored/serde_path_to_error/thiserror`（见 P2-3）。

**P1-5｜`finish_parsed` 以空文件集计算哈希 → `load_sources` 重复计算 data_hash/rule_hash，且直接调用 `finish_parsed` 时 `source_hash` 语义错误；bench 与真实加载口径不一致**
- 位置：`crates/wb_data/src/load.rs:1399-1403`（`let files = Vec::new(); compute_content_hashes(...)`）、`load.rs:1420-1432`（`load_sources` 再次 `compute_content_hashes(&files, ...)`）、`load.rs:1346-1347`（`finish_parsed` 公开文档「阶段 1b–5」）、`examples/bench_wbdata.rs:236-309`（自建 `time_pipeline`，绕过 `finish_parsed/load_sources` 只算一次哈希）；报告 §7.1「hash 71.0 ms / 加载 228.5 ms」。
- 事实：`finish_parsed` 返回的 `Loaded.hashes.source_hash` 恒等于「空文件列表」的 source_hash（`hash.rs:98-110` 对空列表只喂 domain），若调用方直接使用 `finish_parsed` 会得到错误 `source_hash`；`load_sources`/`load_dir` 则把 `data_hash`/`rule_hash` 各算两遍（20k 规则约 +71 ms，真实加载 ≈ 300 ms 而非报告 228.5 ms）；bench 示例只测自建管线（一次哈希），未覆盖真实 `load_sources` 路径。测试未覆盖 `finish_parsed`/`load_sources` 的哈希一致性。
- 修法：`finish_parsed` 改为只计算 `data_hash`/`rule_hash`（`source_hash` 留 `[0;32]` 或接受 `files` 参数），`load_sources` 一次计算三层哈希（或把 `files` 传入 `finish_parsed`）；bench 复用 `finish_parsed`/`load_sources`（至少加一项对账）；补测试：`finish_parsed` 与 `load_sources` 的 `data_hash/rule_hash` 相同、`load_sources.source_hash == source_hash_of_files(all_files)`；更新报告 §7 加载口径。

### P2（12 项）

1. **P2-1 Schema 字段/类型细节差异（原型子集，未逐项声明）**：`lifespan_days: Option<(u16,u16)>` vs 20 章 §2.2/§2.4 `u16`（`schema/creature.rs:881`）；`RuleDef.priority: i32` vs §3.1 `i16`（`schema/rule.rs:32`）；`BrainModel` 缺 `GroupFsm/Stat`（§2.2/§2.4 写 `Utility|Fsm|GroupFsm|Stat`）、实现 `Utility|Fsm|StateTable`（`creature.rs:278-286`）；`ReproMode::Spores` vs 20 章 `Spawn`、`none` vs `None`（`creature.rs:308-319`）；`Diet` 无 `Scavenge(Carrion)` 包装（`creature.rs:471-494`）；`Myth` 无 `tier/rest_sites/summon/max_active` 多 `wound_rest/wound_death`（`creature.rs:630-650`）；`CreatureDef` 未建模字段漏报 `hated_by`、误报 `xp` 未建模（`creature.rs:866` 有 `xp`；报告 `:195`）；`valid_ident` 64 位 vs 20 章 48 位（`validate.rs:395-410`）。建议在报告 §2.1 给「20 章草案 ↔ 实现 ↔ 原型」三列差异表，并请 20 章 R2 以实现/game 草案反推定稿。
2. **P2-2 wb_api/ID 对齐与同名异义**：全部内容 ID 用裸 `String`，未用 `wb_api::content::{SpeciesId,TraitId,Tag,LocaleKey}`；`wb_data::schema::creature::Layer`（6 变体）与 `wb_api::ids::Layer`（3 变体）同名异义（`schema/creature.rs:217-232` vs `crates/wb_api/src/ids.rs`）；报告 §8-1「wb_api 仍为 I0 占位」相对 main（已合 `i1-wbapi f3ab113`）过时。合并时由主进程裁决内容 ID 归属（wb_api vs wb_data）与 `Layer` 单一定义；至少更新报告 open #1 并在 INBOX 登记。
3. **P2-3 未读字段审计实现路线与诊断边界**：仅 `deny_unknown_fields`→`E-UNREAD-FIELD`（`load.rs:140-168`），未用 `serde_ignored`/`serde_path_to_error`（TOOLCHAIN D-12/DT-38 建议）；`entry_id=None`、`field_path="<parse>"`；单文件首错即停，同文件其余错误不收集；未来字段只能靠 `schema_version` 整包拒绝、不能兼容忽略。若保留现路线，建议在报告注明「与 DT-38 二选一选 `deny_unknown_fields`」；否则换 `serde_ignored` 收集 + `serde_path_to_error` 字段路径。
4. **P2-4 `Log` 作用域/`Spread` 通道与 20 章口径差**：`Log` 只允许 `rule|myth|event|disease`（`validate.rs:2549`；20 章 §2.3 含 `faith`，§3.7-10 只 4 种——章内冲突）；`Spread` 通道允许 `rumor` 而 20 章 §5 四通道为 `fire/disease/culture/corruption`（`validate.rs:2521`）；`Condition::Layer` 未校验（枚举闭合，可接受）。
5. **P2-5 规则权重掷骰/随机流未对齐 20 章 §3.3 与 C-02/HASH-01**：`roll_q12(rule_idx, subject_id, tick, salt)`（`index.rs:73-78`）用规则 Vec 下标而非 `rule_id` 的 `SALT_RULE` 16 位哈希，未接 `stream(seed, SystemId::PLANNING, subject, tick, salt)`；`Chance(p)` 依赖调用方 `q.roll`；`hash_offset`/`mix64` 自研 SplitMix 变体未复用 `wb_core::rng`。代码注释称「精简版」，报告 open 未列；I3 `wb_sim` 接入前应对齐（改规则置换/插入时随机流稳定性）。
6. **P2-6 `Index` 因 `RefCell<PairCache>` 非 `Sync` 且非严格冻结**：`index.rs:452, 1181-1211` 在 `&self` 查询时写缓存；`Loaded`/`Index` 不能跨线程共享，与 20 章 §4.4「并行只按 subject_id 分区只读求值」和「冻结只读 DataPack」冲突。I3 并行规划前需改每线程缓存 / `Mutex` / 预计算不可变候选。
7. **P2-7 `run_smoke` salt 重试与公开 helper panic 路径**：`run_smoke` 每场景循环最多 64 个 salt 直到有命中（`index.rs:1375-1392`，原型同），烟测结果不是固定 salt 单次匹配，可能掩盖固定 salt 下权重掷骰不通过；`smoke_scenarios` 对缺 `wolf_grey` 等物种 `panic!`（`index.rs:1269-1276`）；`collect_invalid_diags` `.expect`（`load.rs:1449`）。建议 `run_smoke` 用固定 salt 并对空结果容忍/断言，`smoke_scenarios` 返回 `Result` 或跳过缺物种。
8. **P2-8 `data_hash` 覆盖面口径夸大 + `source_hash` 不含 `other` + `canon` 静默兜底**：`hash.rs:8` 称「只覆盖影响模拟的字段值」，但序列化整个 `CreatureDef`/`RuleDef`（含 `source/loc/sprite/palette/extends/patch/variants/source/tags`）；`source_hash_of_files` 输入来自 `SourceSet::all_files()`（`load.rs:321-341`）不含 `other/` 未知顶层文件；`canon()`（`hash.rs:112-116`）序列化失败输出常量 `"<serialize-error>"`；`rule_hash` 无 `script_hashes`（可接受）。建议明确「data_hash = 规范化定义结构哈希（含作者层声明字段）」，或按字段筛出模拟相关子集。
9. **P2-9 报告笔误/口径/版本**：§0 第 16 行「候选 168 vs 1513」与 §5/§7「1399→168」矛盾（原型 20k 平均 ev 733 + tick 666 = 1399；1513 疑为原型 run2 的 `tick=151.3` 误抄）；报告依据 R0 **v0.2**，盘上已 **v0.3**（§5.1 引用编号/`wb_script` 保留/阶段 8+Publish 等需升版；对 wb_data 无实质语义冲突）；§3 阶段表写「阶段 1 resolve → 阶段 2 Patch」与代码相反（P1-3）；§8-5 误写 `xp/level` 未建模；`atoms.rs:173` 文档「共 50 个原子」应为 47；§8 未列 P1-1/P1-2/P1-3/P1-5 项。建议合并时统一修订报告到 v0.3 并补上述条目。
10. **P2-10 Patch 命名/动词/账本与 MODDING_TEMPLATE 差异 + attack 路径校验不一致**：`ContentPatch`/`PatchVerb{Append,Override,Remove}`（`patch.rs:25-75`）vs `docs/MODDING_TEMPLATE.md:119-136` 的 `Patch(...)`/`op: Merge|Append|Relative|Remove|Replace`；`PatchRecord` 缺 SAVE-19 的 `content_hash/source_mod`（`patch.rs:83-96`）；`PATCH_NUM_PATHS` 含 `attack[0]/[1]` 精确项而 `patch_path_valid` 以 `starts_with("attack[0].")`/`attack[1].` 放宽（`load.rs:966-985`），如 `attack[0].bogus` 通过路径校验、应用期才报 `E-PATCH-APPLY`；报告 §3 称账本「对应存档段 19 摘要」略有夸大。wb_mod 任务落地时统一命名/动词/账本字段。
11. **P2-11 测试/门禁缺口**：无属性测试（TESTING T1 要求 `Q12` 代数、规则 `when` 无 panic、`json/eval` 等价可加 proptest）；无 fuzz/畸形 RON 回归（`arbitrary` 目标未建）；未测 `finish_parsed`/`load_sources` 一致性（P1-5）、继承字段补丁（P1-3）、变体目标补丁、`smoke_scenarios` 缺物种、`Index` 并发共享（P2-6）；无 CI 基准回归（仅手工 `results/run{1,2,3}.txt`）。建议在 I2 补丁阶段补 4–6 条回归测试 + 1 个 proptest。
12. **P2-12 校验必填集/生成器合成相关性**：`validate_creature` 具体生物必填仅 `taxonomy/hp/diet/habitat/locomotion/perception/brain` + `tags`（`validate.rs:974-1007`），缺 `reproduce/thermo/armor/drops/stages` 默认放行（20 章 §2.4 结构将这些列为非 Option）；`TagNormalized` 规则标签取 `arch.primary_tag()`（`generator.rs:1118-1120`），与规则原型强相关，候选 168 仅代表合成分布；真实「模板×标签对展开」基准仍待 `[待验证]`（报告已注明方向）。另 `validate_registry` 标签数 >128 才报 `E-RANGE`，`RegIdx::tag_bit` 对 ≥128 做 `&127` 回绕（`schema/content.rs:150-152`），错误阻断前索引可能错位，属可接受（校验报错即不发布）。

---

## 4. 合并建议（摘要）

1. **顺序**：`fix/toolchain-docs`（更新 CI `deps` 门禁/TOOLCHAIN 授予表）→ `feat/i2-wbdata`（自动合并零冲突）→ `feat/i2-wbmod`（基于 `5c713d1`，rebase 后合）。合并后在 main 重跑 fmt/clippy/test/bench 并核对 `results/run{1,2,3}.txt`。
2. **必做补丁（合并同 PR 或紧随 hotfix）**：P1-5（`finish_parsed` 哈希语义/去重复算）、P1-3（Patch 移至 resolve 后 + 继承/变体测试）、P1-4（依赖精确锁 + ron 0.12.3 或书面豁免 + CI 门禁配合）；P1-1/P1-2（先补报告/INBOX 披露并在后续任务补原子与 schema 对齐，或本轮补 RecipeDef）。
3. **接口切换要点**：
   - `wb_core`：`Q12::from_bits/to_bits`、`fnv1a_64` 在 main 已有，合并树编译/测试已通过；后续 `wb_core` 统一 `blake3` 包装 + 常量表 + `Q12` serde 后替换 `wb_data::hash/q12` 的直接实现，`SIM_VERSION` 接 `wb_core` 版本常量；`roll_q12` 改 `wb_core::rng::stream(seed, PLANNING, …)`（P2-5）。
   - `wb_api`：与主进程裁决内容 ID（`SpeciesId/TraitId/Tag/LocaleKey` 归 wb_api 还是 wb_data）与 `Layer` 单一定义；`PowerDef`/`PowerOp.params`/`Cell`/`TargetRef` 对齐；不要在 wb_data 与 wb_api 并存同名异义类型。
   - `wb_sim`/`wb_save`/`wb_headless`：main 占位不受影响；I3 消费 `Loaded` 前处理 `Index` 的 `RefCell` 非 `Sync`（P2-6）与随机流（P2-5）、`payload` 的语义行号（open）。
4. **文档同步**：`docs/I2_WBDATA_REPORT.md` 升 v0.3、修笔误/补披露（P1-1/2/3/5、P2-9）；`docs/DEV_STANDARDS.md §2.2`、`docs/ARCHITECTURE.md §97` 的 `wb_data` 依赖列更新为「`wb_core`（后续/当前：serde、ron、blake3 → 迁移至 wb_core 包装）、wb_api（可选）」；`synthesis/blueprint/INBOX.md` 已追加 1 条审校记录（见下）。

---

## 5. 附：关键证据文件

- `crates/wb_data/src/{lib,load,validate,index,hash,patch,generator,q12}.rs`、`src/schema/{creature,rule,content,mod}.rs`、`src/dsl/{atoms,ast,mod}.rs`、`tests/*.rs`、`examples/bench_wbdata.rs`、`results/run{1,2,3}.txt`、`Cargo.toml`、`data/**`（75 .ron）。
- `docs/I2_WBDATA_REPORT.md`、`docs/DEV_STANDARDS.md`、`docs/TESTING.md`、`docs/MODDING_TEMPLATE.md`、`docs/SCHEMA_CREATURE_RULES_DRAFT.md`、`docs/ARCHITECTURE.md`；`docs/examples/**`（main）。
- 权威：`synthesis/blueprint/CONTRACTS-R0.md` v0.3、`TOOLCHAIN_DECISIONS.md`、`CONTENT_BUILDINGS_ITEMS_TECH.md`、`research-weather-disaster-powers.md`、`CONTENT_BESTIARY_EXPANDED.md`、`data/{creatures,rules}.sample.ron`、`prototype/content-schema/{README.md,src/model.rs,results/run*.txt}`、草案 `从零开始…/20-….md`、`19-…(CA/气压/热/化学).md`、`03-世界生成与地形.md`、`07-劳动建造与物流.md`。
- 既往审校：`synthesis/qa/impl-review-i1-wbapi.md`、`impl-review-i1-wbworld.md`、`impl-review-i1-wbelem.md`、`impl-review-i0*.md`。

---

## 复验（e2a95d6）

> 复验对象：worktree `E:/新worldbox项目调查/game-worktrees/i2-wbdata`，分支 `feat/i2-wbdata`，HEAD `e2a95d6`（parent `acef8b6`，其已合并 main `b210788` = fix/toolchain-docs + `7fe50bf` wb_sim 等）。`git show --stat e2a95d6`：28 文件 +2178/−639（`src/api.rs` 新增；`dsl/{atoms,ast,mod}`、`schema/{content,creature,mod}`、`load/patch/hash/index/validate/generator/lib`、`tests/{pipeline,index_match,patch_and_content,hash_and_dsl}`、`examples/bench_wbdata.rs`、`results/run{1,2,3}.txt`、`data/recipes`、`Cargo.toml`、`Cargo.lock`、`.github/workflows/ci.yml`、`docs/{I2_WBDATA_REPORT,TOOLCHAIN_COMPLIANCE_REPORT}.md`）。快速只读复验：未改代码；以 `CARGO_TARGET_DIR=E:\rust\target-review-wbdata2` 独立运行；另对当前 main `68ad7c2` 做 `merge-tree` 并导出合并树到 `/e/rust/mergecheck-i2b`（审后已删）实跑合并树测试。

### 复验结论

**通过，建议合并**：P0×0、**P1×5 全部真正闭合**、无阻塞性回归；剩余为非阻塞 P2/新观察 5 项（R-1…R-5）。

**独立门禁与基准（全部复现）**：
- `cargo fmt --check` ✅；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` ✅；`cargo test --workspace --locked --offline` ✅（38 个 ok）；`cargo test -p wb_data --release --locked --offline` ✅ **64 测试 + 1 doctest**（单元 19：q12 2、dsl 4、hash 4、validate 4、index 2、patch 2、api 1；pipeline 17、index_match 11、patch_and_content 8、hash_and_dsl 9）——与报告 §9 一致。
- `git merge-tree --write-tree main e2a95d6` **exit 0 零冲突**；合并树 `cargo metadata --locked --offline` OK；**合并树 `cargo test --workspace --locked --offline` 全绿**（41 个 `test result: ok`，exit 0，含 main 全部新 crate 测试 + wb_data 64+1）。
- 依赖门禁演练（合并树、host）：`MERGED_GATE_FAIL=0`；`cargo tree -e all --target x86_64-unknown-linux-gnu --workspace` 的第三方集合 = 白名单 20 个（`arrayvec bitflags blake3 cc cfg-if constant_time_eq cpufeatures find-msvc-tools proc-macro2 quote ron rustversion serde serde_core serde_derive shlex syn typeid unicode-ident`），x86_64-linux 目标无 `libc`（`libc` 仅 cpufeatures 对 aarch64-linux/android、loongarch64-linux 的条件依赖，见 R-4）。
- release 基准复跑（本次单次进程）：53/29 0.70 µs；500/5000 查询 5.30 µs、加载 85.98 ms；1000/20000 ProtoMix 19.90 µs、加载 293.21 ms；TagNormalized 5.70 µs、加载 294.27 ms；reconcile 行 `hash match load_sources==finish_parsed: data=true source=true rule=true`。与 `results/run{1,2,3}.txt` 中位数核对：500/5000 查询 7.50（7.50/7.70/5.10）、1000/20000 27.30（32.30/27.30/19.70）、TagNorm 5.90（5.40/7.60/5.90）、加载 100.30/349.93/343.00（中位 100.30/349.93/343.00）——报告 §0/§7 数字与原始日志一致，波动来自并行 cargo 负载（±20–40% 已声明）。报告对「ron 0.12.3 解析慢约 1.8×、16.8k 告警、纯加载不再快于原型」的披露诚实。

**P1×5 逐项核对**：
1. **P1-1（DSL 原子/事件键/无 subject 告警）— 已闭合（含登记 caveat）**：`Condition` 47+4=**51**（新增 `HasFlag/HasTrait/InShade/EventArgEq`，`atoms.rs:232-243,339-402`）、`Effect` 40+11=**51**（`DamageDice/ReduceArmor/FreezeCell/GrazeCell/DamageCrop/FelledChance/PlaceStructure/ModifyCarry/SetCellFlag/CacheSeed/PlantSeed`，`atoms.rs:434-540`）；`dsl/mod.rs:28-32` 断言 51/51；校验/编译/求值均接入（`validate.rs`、`index.rs` `compile_cond`/`eval_cc` 的 `HasFlag/InShade/EventArgEq`）；`dsl/ast.rs:257-300` `trigger_key`/`normalize_trigger_key`/`event_kind_of` 将 `Event("ability:fire_breath")` 索引键规范为 `event:ability`，`match_event` 对查询键规范化；`W-RULE-NO-SUBJECT-TAG` 加入 `codes`（**45E+19W**）并在 `validate_rule:3034-3043` 对顶层正合取无 subject 标签、且非 `True/False` 规则 warning；新测试 `t0_chapter20_extra_atoms_roundtrip_and_validate_text`、`t6_chapter20_extra_atoms_validate_and_warn_rules`、`t0_event_keys_normalized_and_query_compat`、`t0_new_atoms_eval_hasflag_inshade_eventarg` 均通过。Caveat（报告 §8-5 已注明）：新原子执行器待 I3 `wb_sim`；`SameTarget` 未登记；注册表 `events` 校验仍按全名；旧 `EventArg(String)` 保留与 `EventArgEq` 并存。
2. **P1-2（内容定义 schema 对齐/披露）— 已闭合**：`RecipeDef` 对齐 07/TYPE-29（`facility`+alias `station`、`tech`、`inputs: [Consume{kind,qty,optional}]`、`outputs`、`byproducts: [(id,qty,‰)]`、`work_ticks`+alias `time_ticks`、`skill/tool/batch_max/spoil_ticks: Option<u32>/quality_from_skill/conditions{season,biome,weather,race,needs_live_animal,night_only}/good_equiv/tags`，`schema/content.rs:371-459`）；`data/recipes/10_core_recipes.ron` 用新字段；`validate_recipe`（`validate.rs:3611+`）校验必填/数量/`work_ticks 1..=400`/`batch_max`/byproducts ‰≤1000/条件引用/物品引用，测试 `t6_recipe_aligned_validation_rules` 通过。`Reaction` 更名 `ElemReaction`（`#[serde(rename="Reaction")]` + `pub type Reaction` 别名）；其余 `GoodDef/BiomeDef/PowerDef/ElemReaction/SpeciesPrototype` 在报告 §2.4-B 偏差表显式列为占位并给出 owner 章与替换里程碑（诚实披露达成）。
3. **P1-3（Patch 移到 resolve 后）— 已闭合**：`load.rs:1373-1402` 先 `resolve_creatures` 再阶段 2 `patches`/阶段 3 `interactions`，`apply_patch_lists` 改收 `&mut CreatureSet`（`patch.rs:145-247`），对 concrete+defs 镜像同步，`when: HasTag` 对合并后标签求值，支持变体展开 id；`PatchRecord` 增 `source_mod`/`content_hash`、`ContentPatch` 增 `mod_id`；`patch_path_valid` 严格白名单（移除 `starts_with("attack[0].")` 放宽）；测试 `t6_patch_after_resolve_supports_inherited_fields_tags_and_variants`、`t6_attack_patch_path_whitelist_is_strict` 通过。Caveat：abstract 模板补丁不回溯传播到已解析子定义（报告 §8-4 已注明）。
4. **P1-4（依赖口径 + CI 门禁）— 已闭合**：`crates/wb_data/Cargo.toml` 精确锁 `serde = "=1.0.230"`（derive）、`ron = "=0.12.3"`、`blake3 = "=1.8.9"`，新增 `wb_api` 依赖（CRATE-03 允许列）；`ron 0.12.3` 迁移（`SpannedError.span.end` 行列、`Unexpected missing field named` 兼容、`Options/PrettyConfig` API 不变）；`.github/workflows/ci.yml` 的 `normal_third_party` 追加 20 个包名，`dev_third_party` 空，`check_direct_deps wb_data "wb_core wb_api"` 保持；`docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 补记 §4。合并树门禁演练 `MERGED_GATE_FAIL=0`（host 与 x86_64-linux 目标第三方集合均 = 白名单，无未授予包；详见 R-4 关于 `libc` 的 runner 备注）。`blake3` 直依赖偏差由主进程许可并在报告 §1/§8-2 披露（待 wb_core 包装后移除）。
5. **P1-5（单次哈希/source_hash/bench 对账）— 已闭合**：`ParsedSet.source_files`（`load.rs:482-486`，`parse_sources` 填充 `= src.all_files()`，现含 `other/`）；`finish_parsed`/`finish_parsed_observed` 一次计算三层哈希（`load.rs:1364-1443`），`load_sources` 不再重算（`1449-1454`）；`ParsedSet` 来源文件读盘哈希后释放；测试 `t0_finish_parsed_and_load_sources_hashes_consistent`（含 `finish_parsed(parse_sources())` 与 `load_sources` 三层哈希相等、`source_hash == source_hash_of_files(all_files)`、observer 6 次序列）通过；bench 复用 `finish_parsed_observed`/真实加载路径并输出 reconcile 对账行（`data/source/rule` 均 true）；`collect_invalid_diags` 去 `expect`（`load.rs:1469-1477`）。

**P2 处置复核**：P2-2（`api.rs` 桥接 `SpeciesId/TraitId/Tag/LocaleKey` + `TraversalLayer ↔ wb_api::ids::Layer`，原 `Layer` 改名 `TraversalLayer`，RON 变体名不变）、P2-4（`Log` 允许 `faith`；`Spread` 通道改 `fire/disease/culture/corruption`）、P2-5（`roll_q12(rule_salt, subject_id, tick, seed)` = `wb_core::stream(WorldSeed, PLANNING, subject, tick, rule_salt)`，`Index.rule_salts` 预计算；`hash_offset` 仍本地 SplitMix 已登记 §8-7）、P2-6（`Mutex<PairCache>`，`Index/Loaded: Sync+Send` + 并行读测试）、P2-7（`try_smoke_scenarios → Result`、`smoke_scenarios` 缺物种返回空不 panic、`run_smoke` 固定 `SMOKE_SALT` 单次不重试）、P2-8（哈希口径文档澄清 + `other/` 纳入 `all_files` + `canon` 回退测试与说明）、P2-9（报告升 v0.3、1399 笔误/阶段表/`xp`/原子计数修正 + 偏差表）、P2-10 部分（账本字段/严格路径已修；`Patch` 名与 `Merge/Relative/Replace` 留 `wb_mod`，报告 §8-4 已注明）、P2-11（+8 条回归/新原子/哈希对账/并行/Sync/序列化测试；`proptest` 因离线缓存无未引入，报告 §1/§8-8 说明）、P2-1/P2-3/P2-12（报告 §2.4/§4/§8/§11 显式登记）。**均已落实或诚实登记**。

**复验新观察（P2，均非阻塞）**：
- **R-1**：`crates/wb_data/src/lib.rs:44` 模块表仍写「`dsl::Condition` 47 原子 + `dsl::Effect` 40 原子」，与 51+51 不符（`dsl/mod.rs` 与报告已更新）；`lib.rs` 尾部「未闭合项」仍提「wb_api 纯类型共享」旧措辞。建议顺手改文档。
- **R-2**：加载耗时相对 5c713d1 上升（500/5000 70.5→100.3 ms；20k 228.5→349.9 ms，其中 parse 86.9→157 ms、hash 71→95 ms、validate 44.7→67.9 ms），主因 ron 0.12.3 解析（约 1.8×）+ 16,769 条 `W-RULE-NO-SUBJECT-TAG`（ProtoMix 生成集）+ 并行负载；报告 §0/§7.1 已如实解释并声明「纯加载不再快于原型」。建议后续：生成器为规则补顶层 subject 标签（或 bench 使用 TagNormalized 口径报加载）、告警聚合/可选、hash 改紧凑二进制编码；若 13 章加载预算有约束需在 `PERF_BUDGET` 登记。
- **R-3**：`W-RULE-NO-SUBJECT-TAG` 在 ProtoMix 5000/20000 规则生成集分别产生 4,194 / 16,769 条警告（手写 53/29 为 7 条），符合 20 章 §3.7-9 但也放大了诊断内存/validate 开销；后续可考虑生成器合规化或 bench 只统计计数。
- **R-4**：`Cargo.lock` 含 `libc`（cpufeatures 的 target 条件依赖：aarch64-linux/android、loongarch64-linux），`ci.yml` 白名单未列 `libc`；当前 CI `ubuntu-latest` 为 x86_64，实测 `cargo tree --target x86_64-unknown-linux-gnu` 与 host 均不含 `libc`，门禁通过；若未来采用 arm64 Linux runner 会报「未授予 libc」，建议把 `libc` 列入白名单或在门禁注释说明 host 口径。
- **R-5**：`match_event(..., salt)` 参数现作为 `seed` 传入 `wb_core::stream(WorldSeed(seed), …)`，参数名/注释仍称 `salt`（`index.rs` 模块头注释与 `match_event` 文档）；调用方须传稳定种子（回放/联机握手由 wb_sim/wb_save 固定），建议更名 `seed` 并同步文档；另事件键规范化仅索引/查询侧生效，`Event("kind:arg")` 且无 `EventArg/EventArgEq` 条件的规则会匹配任意 `event:kind:*`（当前注册表每 kind 仅 1 个 arg，无实际变化；arg 增加时建议校验提示须带 `EventArgEq`）。

### 与当前 main（`68ad7c2+`）的合并风险与顺序建议

- 基线：`merge-base(main, e2a95d6) = b210788`；branch 已合 `b210788`（fix/toolchain-docs）但**未含** `b210788..68ad7c2` 的 94 文件/+48,649 行（`wb_path` v0.3、`wb_save` TOC/回放、`wb_headless` CLI、`wb_world::gen` 17 步、`wb_sim::econ`、`wb_world::elem` 修复等）。
- **无冲突**：`git merge-tree --write-tree main e2a95d6` exit 0（`Cargo.lock` 双方改动自动合并且 `cargo metadata --locked --offline` OK；`ci.yml` 仅分支相对 `b210788` 改动、main 未再改；`docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 仅分支改）。合并树完整 `cargo test --workspace --locked --offline` **全绿**（41 个 `test result: ok`），无需先手工 `git merge main` 解冲突；main 侧 `wb_sim/wb_save/wb_headless/wb_mod` 对 wb_data 仅 `use wb_data as _;`，不调用 API。
- **顺序建议**：main 已含 `b210788`（fix/toolchain-docs），可直接 `git merge feat/i2-wbdata`（或先在 worktree `git merge main` 后复核）→ 合并后重跑 `fmt --check`、`clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、wb_data bench 并核对 `results/run{1,2,3}.txt` → 再处理 `feat/i2-wbmod`（其基于旧 `5c713d1`，需 rebase 到 e2a95d6 并按报告 §8.1 迁移表适配 `TraversalLayer`、`apply_patch_lists(&mut CreatureSet, …)`、`RecipeDef` 新字段、`QueryCtx.in_shade`/`EntityCtx.flags`、`roll_q12(rule_salt, …, seed)`、新原子/新枚举分支）。合并后同步 `docs/DEV_STANDARDS.md §2.2/§2.4`、`docs/ARCHITECTURE.md §97`（报告 §8-11 已列为后续）；`docs/DEV_STANDARDS` 的 `wb_data` 依赖列当前仍为旧口径。

### 复验结论

**建议合并（e2a95d6）**：原 P1×5 已真正闭合、门禁与基准可复现、合并树零冲突且全测试通过；剩余仅 P2 文档过期（R-1）、加载/告警性能回归披露（R-2/R-3）、arm64 runner 白名单（R-4）、`salt→seed` 命名与事件 kind 匹配提示（R-5），均不阻塞合并。
