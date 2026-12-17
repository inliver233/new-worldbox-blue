# creature-interaction-lab — 多生物交互 / 逻辑测试原型（Node 24，零 npm 依赖）

> 目的：用**真实内容数据**（`game-worktrees/content-batch2/content` 合并态完整包：batch1 41 物种 + batch2 60 物种 → **101 物种**、96 内容规则 + 8 模板、16 商品、101 谱系）验证 `content/creatures/*`、`content/rules/*` 与 20 章「交互矩阵 / 食物网 / 一致性校验」之间的一致性、覆盖度与逻辑冲突，并产出**可复跑的测试套件与指标**，供 20/05/14/26 章与 I2/I6 参考。
>
> 状态口径：全部数字为 **`[原型实测·开发机]`**（i7-12700H / 20T / 15.8 GiB / Win11 10.0.26100 / Node v24.11.1，单进程 V8，测试期间有并发后台负载）且 **`[原型未迁移]`**（未进入 `game/` Rust `wb_data` 实现）；**不得当作生产验收通过**。完整报告见 `synthesis/blueprint/prototype-results-creature-lab.md`（§9 修复复核、§10 Q12 对齐复跑）。

## 0. 一句话结论

- **101 物种 / 96+8 规则 / 16 商品 / 101 谱系 / 115 个 `.ron` 文件 / 0 解析失败**（合并态单根 `content-batch2`，`content_hash 2f617e45…`）；规则引用的 13 类 registry 符号 **0 未登记**；LOD0=13 ≤ 15 ✓；`r01..r96` 连续 ✓；食物网 142 边 **0 环** 最大营养级 4 ✓。
- **6867 条数据断言 → 6864 通过 / 3 失败（0 error + 3 warn，hash `e88abc20` 3 次一致）**；0 error 表示内容数据层已与断言口径一致（`social` 三字段按 **Q12 原始整数** `raw∈[0,4096]`、`value=raw/4096∈[0,1]` 校验）；残余 3 条 global warn 见 §6（`registry.tags_used` 孤儿 tag、`relations.explicit_channel` 无显式字段、`foodweb.isolated_none` 18 个非捕食链物种）。
- **关系矩阵** N=101：5050 无序对，**非中立 1971（39.0%）**；捕食 142 / 竞争 559 / 恐惧 1304 / 领地 59 / 驯化 48 / 共生 57 / 寄生 6；完全孤立 0、无敌对 0、无天敌 63、无猎物 45；`relations.conflicts` **0**。
- **性能（3 次中位，含并发后台负载）**：加载解析 **143.6 ms**；索引 24.9 ms；关系全量 N=101 **24.4 ms**（4.83 µs/无序对）；规则匹配 1k 查询 **0.505 µs/query** → 500 事件/tick 折算 **0.252 ms/tick**（对照 20 章 `[设计估算]` 0.35–0.7 ms/tick；规模不同不可直接对比，见 §7）；断言 49.1 ms；食物网 9.0 ms；heap 43.9 MiB / RSS 147.2 MiB。
- **结构测试 35 个全过**（`node --test tests/*.test.mjs`，约 8.9 s）。

## 1. 目录结构

```text
prototype/creature-interaction-lab/
├─ tools/
│  ├─ lib/
│  │  ├─ ron.mjs        # 最小 RON 子集解析器：struct / tuple / named-arg 变体 / list / map / enum / 注释 / 字符串转义 / 数字；错误带 file:line:col
│  │  ├─ loader.mjs     # 内容包定位（合并态 content-batch2 单根）→ 解析 → 规范化 CreatureDef/RuleDef/registry/goods/lineage/manifest（social Q12 → value=raw/4096）；多 root 合并去重；样例回退重写
│  │  ├─ atoms.mjs      # 规则 DSL 符号提取（13 类 registry 符号 + Log）与静态约束提取（Tag/TagOf/Any/Not/InBiome/IsMythic/Immune）→ staticApplicability
│  │  ├─ index.mjs      # 物种倒排（tag/niche/lod/group/faction/sapience/body_class/myth_tier/habitat/diet_resource/tame）+ 规则倒排（trigger/trigger_kind/action/tag/targetTag）+ ability 索引 + 符号存在性 + 统计
│  │  ├─ relations.mjs  # deriveRelation(a,b) 9 种关系（H/P/C/S/K/O/F/T/D）→ N×N 稀疏矩阵、统计、孤立点、冲突（diet↔prey_of、tag 语义、显式 relations 预留）→ renderMatrixTsv
│  │  ├─ foodweb.mjs    # 捕食图（prey→predator 能量流）：Tarjan SCC 环、自食、生产者根可达、凝结 DAG 最长路径营养级、Brandes 中介中心性、专性猎物瓶颈 → renderFoodwebMd
│  │  ├─ checks.mjs     # 数据逻辑断言（creature 50 条/物种 + rule 16~17 条/规则 + global 57 条）→ {results, summary}；导出 evalSocial（Q12 边界校验）
│  │  └─ bench.mjs      # measureBench：加载解析 / 索引 / 关系 N² / 单对 derive / 规则 1k 查询（真实 + N=100 口径）/ 断言 / 食物网 / 内存
│  ├─ run.mjs           # 主入口：写出 out/{relation_matrix.tsv,creature_checks.json,foodweb.md,relations.json,index_stats.json,summary.json}
│  ├─ bench.mjs         # 性能基准 CLI（--label runN --json results/runN.json）
│  └─ median.mjs        # results/run1..3.json → results/median.{txt,json}
├─ tests/
│  ├─ helpers.mjs       # tmpDir/runNode/readOutJson/mulberry32
│  ├─ ron.test.mjs      # 8：RON 解析/错误定位/确定性
│  ├─ content.test.mjs  # 14：加载/回退/规范化（含 social Q12）/索引/符号/静态约束/关系语义/矩阵不变量/孤立与冲突/TSV/食物网
│  ├─ checks.test.mjs   # 7：≥300 用例、每物种 ≥3、确定性、失败归类、已知通过族、死规则=无满足者、social Q12 边界
│  └─ outputs.test.mjs  # 7：CLI 产物、确定性（逐字节）、样例回退、产物同步、bench 记录、median、run 日志
├─ out/                 # 由 tools/run.mjs 生成（见 §8；_tmp/ 为测试/临时输出，已 gitignore）
└─ results/             # run1..3.{txt,json}、median.{txt,json}、tests.txt
```

## 2. 快速开始（Node v24，零 npm 依赖）

```sh
cd prototype/creature-interaction-lab

# 0) 结构测试（35 个，约 8.9 s）
node --test tests/*.test.mjs

# 1) 主流程：加载合并态内容包 → 索引 → 关系矩阵 → 6867 条断言 → 食物网 → out/
node tools/run.mjs > out/run_log.txt

# 2) 性能基准（3 次独立进程；冷 IO）+ 中位汇总
node tools/bench.mjs --label run1 --json results/run1.json > results/run1.txt
node tools/bench.mjs --label run2 --json results/run2.json > results/run2.txt
node tools/bench.mjs --label run3 --json results/run3.json > results/run3.txt
node tools/median.mjs > results/median.txt

# 3) 可选：样例回退路径（blueprint/data 的 creatures.sample.ron 62 + rules.sample.ron 96）
node tools/run.mjs --root ../../synthesis/blueprint/data --out out/_sample
```

退出码：`0` 成功；`2`（median.mjs）无 run 文件。`run.mjs` 即使有失败断言也退出 0（失败集是数据质量报告，不是脚本错误）；需要门禁时读 `out/summary.json` 的 `checks.errorFail`/`fail`。

## 3. 输入与加载规则

- 内容根优先顺序（`loader.mjs` `loadContent()` 默认路径，只读）：
  1. `E:/新worldbox项目调查/game-worktrees/content-batch2/content` —— **若 `creatures/batch1/` 与 `creatures/batch2/` 同时存在（合并态完整包：101 物种、Q12 整数 social、manifest 101/101）则作为唯一 root 使用**（本轮即此路径；115 个 `.ron` 文件，355,427 字节）。不再并入旧 `i6-content`（其 batch1 为修复前小数 social 形态，避免 41 个同 id 旧文件覆盖新数据或混出 99 error 的“混血包”）。
  2. 否则 `E:/新worldbox项目调查/game-worktrees/i6-content/content` 为主根；`content-batch2/content` 仅当 `creatures/batch2/` 已落盘时并入（旧双根合并路径，按 `id` 去重）。
  3. `E:/新worldbox项目调查/game/content`（若含 `creatures/`）。
  4. 否则回退 `synthesis/blueprint/data/{creatures.sample.ron,rules.sample.ron}` → `mode=sample-fallback`。
- 多 root 合并（兼容旧路径）：物种/规则按 `id` 去重（先出现者胜，主根优先）；`registry` 取并集（保序）；`goods`/`lineage` 按 `id` 去重；`manifest` 选 `counts.creatures` 最大者。
- **Social 字段单位 = Q12 原始整数**（内容 schema `i32`，`deny_unknown_fields`）：
  - RON 中 `social: (group: Herd, group_size: (3, 12), cohesion: 1229, separation: 1843, alignment: 819, territorial: false, fear_range: 8, leader: true)`；
  - `loader.mjs` 读取 `cohesion_q12/separation_q12/alignment_q12` 原始整数，并归一化 `social.{cohesion,separation,alignment} = raw / 4096.0`（`[0,1]` 对应 `raw ∈ [0,4096]`；`deer`: 1229/4096=0.300048828125、1843/4096=0.449951171875、819/4096=0.199951171875）；
  - 断言 `social.valid` 校验：`raw` 必须为整数且 `0 ≤ raw ≤ 4096`（负数/越界/非整数/小数/NaN 均 error，reason 给出 `raw=[] value=[]`），归一化值 ∈ `[0,1]`；其它断言不变。
- **最小学 RON 解析器**覆盖：`Tag(field: value, ...)` 结构体、匿名 `(field: v)`、元组变体 `Dice(1, 8, 2)` / `Plant("grass")` / `Some("deer")`、命名参数变体 `Derived(from: "tpl_x")` / `PickNeighbor(radius: 1, ...)` → 带 tag 的结构体、列表、`{k: v}` map、枚举单元名（`Stat`/`Fruit`/`Handwritten`/`none`）、`//` 与 `/* */` 注释、转义字符串、整数/浮点/负数。解析失败入 `data.parseFailures` 并带 `file:line:col`（本轮 **0 失败**）。
- **样例回退容错重写**（仅 `creatures.sample.ron`/`rules.sample.ron`）：`Hunger(> 0.30)`/`Dist(Other, <= 9)` → `Gt/Le/Lt/Ge(...)`；`Derived("tpl_x")` → `Derived(from:"tpl_x")`；`HasEffect("x") == false` → `Not(HasEffect("x"))`；`EventArg("food") == "carrion"` → `EventArgEq(...)`；`Count(AllIn(...), True) < 8` → `Count(..., True, Lt(8))`；`senses_layers: Ground | Water` → `[Ground, Water]`；顶层逗号分隔的多定义包成列表。重写后 62 物种 + 96 规则 0 解析失败（`tests/content.test.mjs` 覆盖）。注意：样例文件是旧小数 social 形态，仅作路径回归（`social.valid` 会因非 Q12 整数报 error，属预期）。
- 规范化：`CreatureDef` → 扁平对象（`taxonomy/lod/lod_class/armor/attack(dmg.avg 计算)/thermo/reproduce/diet{kind,value}+dietPrey/dietPreyTags/dietForage/dietUnits/habitat/capacity/brain/needs/locomotion.layers(enumList)/social(含 *_q12 与归一化值)/perception.senses_layers(enumList)/temperament/drops/tame/variants/stages/myth.immune(enumList)/migration/relations(预留)/art/source`）；`RuleDef` → `{id,on:{kind,arg,raw},triggerKind,triggerArg,when,then,priority,weight,cooldown,tags,source:{kind,from,def},isTemplate}`。

## 4. 关系推导语义（20 章 §4.1/§4.2/§4.3）

`deriveRelation(a, b)` 对有序对给出 9 码（可多码；顺序 `H P C S K O F T D`）：

| 码 | 关系 | 推导口径 |
|---|---|---|
| `H` | a 吃 b | `a.diet` 含 `Prey(b)`，或 `PreyTag(tag)` 命中 `b.tags`，或 `b.prey_of` 含 a |
| `P` | a 是 b 的猎物 | `H` 的逆 |
| `C` | 竞争 | 共享 ≥1 食物资源（`Plant:x / unit / Prey:x / PreyTag:x`）且共享 ≥1 生境，且二者非直接捕食 |
| `S` | 共生 | 规则静态条件：`cleaner_fish→predator`（r52）或 `bird→large_prey`（r57） |
| `K`/`O` | 寄生/宿主 | `parasite`→`host`（r53/r54）及其逆 |
| `F` | a 惧怕 b | r02（prey→predator）、r17/r18/r22/r90（herd/large_prey→predator）、r75（herbivore→mythic）、r15（giant→swarm+venomous） |
| `T` | 领地冲突 | 双方 `territorial` 且共享生境（r29） |
| `D` | 驯化 | a `sapient` 且 b 有 `tame` 字段（20 章：Domesticate 单向且 B 有 tame） |

- **推导 vs 显式**：当前 `CreatureDef` schema 无 `relations` 字段（D-04 未引入）→ 显式 0 条；`out/relations.json.explicit` 留有接入位与冲突结构；唯一显式↔推导通道是 `diet ↔ prey_of` 互推（修复后 0 冲突）。
- **静态近似**：`fear/symbiosis/territorial/domesticate` 用规则的 tag 静态条件；不含运行时状态（`HasEffect`/`TagOf(Other,"pack_mate")`）与数值阈值（dist/pack_size）。
- 关系矩阵计数只覆盖「物种对」型交互（9 类）；「群体警报/文化传播/污染净化/拟态/啃食植被/传播种子」是广播/事件/地块型，不构成物种对关系。
- 冲突计数（本轮）：`{}`（0 条；`diet_without_prey_of=0`、`leader_field_vs_tag=0`、`prey_and_predator_tag=0`、`predator_no_prey=0`、`prey_tag_no_predator=0`、`large_prey_unused=0`）。
- 孤立点：`noPredator=63`、`noPrey=45`、`noHostile=0`、`completelyIsolated=0`、`noAnimalPrey=45`、`emptyDiet=0`。

## 5. 断言测试（6867 条；`out/creature_checks.json`）

每条：`{id:"C-0001"…, scope: creature|rule|global, subject, kind, assertion, pass, reason, severity: error|warn}`。失败必带 reason，通过 reason 为空；`pass + fail = total`；`errorFail + warnFail = fail`；`checks_hash=e88abc20`（FNV-1a of `id:subject:kind:pass` 列表）3 次基准与重复 run 一致。

- **creature 50 条 × 101 = 5050**：`id.snake_case`、`file.name_matches_id`、`fields.core_present`、`tags.{non_empty,registered,unique}`、`lod.valid`、`taxonomy.enums`、`art.data_layer`（sprite/palette/loc；schema 无 art 字段）、`naming.{loc,sprite}`、`hp.range`、`armor.channels`、`attack.{valid,effects_registered}`、`rates.range`、`lifespan.range`（(0,0) 不老豁免）、`thermo.order`、`reproduce.{valid,herd_min}`、`diet.{non_empty,forage_registered,units_valid,prey_exist,prey_not_self,herbivore_has_plant,predator_has_prey,prey_tags_resolve}`、`prey_of.consistent`、`habitat.{non_empty,registered}`、`capacity.range`、`brain.valid`（warn）、`needs.valid`（enter≠exit 迟滞）、`locomotion.valid`（warn）、**`social.valid`（Q12：raw 整数 ∈[0,4096]、value=raw/4096 ∈[0,1]、fear_range ≥0）**、`perception.valid`、`temperament.valid`、`faction.valid`、`drops.valid`、`tame.valid`、`variants.valid`、`stages.valid`、`myth.valid`、`myth.lod3_state_table`（warn）、`myth.tier_consistency`（INV-C04）、`migration.valid`、`inv.fire_immune_armor`（INV-C05）、`relations.explicit_targets`、`source.non_empty`。
- **rule 16~17 条 × 104 = 1760**：`id.{format,unique}`、`fields.required`、`priority/weight/cooldown.range`、`trigger.valid`（9 变体，Tick(every)∈1..10000）、`source.valid`（Derived.from→Template、Variant.def→物种）、`when.non_constant`、`then.non_empty`、`when.no_double_not`、`when.no_empty_combinator`、`ast.if_and_pickneighbor`（If 3 参；PickNeighbor 4 个命名参数）、`log.valid`（scope∈{rule,myth,event,disease}、key 含 "."）、`symbols.registered`（13 类 registry 符号）、`tags.non_empty`、`applicability.static`（warn；静态死规则：subject/target 的 tag/生境/神话/免疫约束在当前包无满足者）。
- **global 57 条**：manifest 计数 5、`count.rules_96_present`、`merge.unique_ids`、registry 4、谱系 5、模板/derived/variant 3、符号聚合、`rules.dead_none`、`Tick(every)` 范围、ability 注册+提供者 ×2、物种侧引用聚合 12（tags/habitat/forage/drops.rare/drops.bones/tame.item/attack.effects/myth.state_table/myth.aura/myth.immune/migration.biome/base_state）、关系 6（`diet_prey_of_consistent`/`explicit_channel`/`explicit_conflicts`/`tag_semantics`/`isolated_none`/`no_empty_diet`）、食物网 5（`acyclic`/`max_level_le_6`/`reaches_root`/`basal_non_empty`/`isolated_none`）、预算 3（`lod0_le_15`/`lod_distribution`/`art_data_layer_all`）、覆盖 3、`parse.no_failures`、`mode.content_pack`。

**本轮结果**：`total=6867, pass=6864, fail=3 (error=0, warn=3)`；`byScope={creature:5050, rule:1760, global:57}`。失败清单 = 3 条 global warn（见 §6）；`out/creature_checks.json.summary.fails` 带 id/subject/kind/severity/reason。

## 6. 数据问题历史与残余 warn

- **基线（2026-12-17 首轮，e691d3c 形态）**：83 失败 = 44 error（`diet→prey_of` 未回填 31、`predator_no_prey` 10、`hare/jerboa herd_min` 2、global `diet_prey_of_consistent` 1）+ 39 warn。随后 `content-fix-lab` 修到 3 warn（小数 Social 基线），`content-batch2-fix` 把 `Social` 三字段改为 Q12 整数并要求 schema `i32`；合并态（`feat/content-batch2@3652d11`）下原型旧断言报 101 error（`creature:social.valid`）。本轮把原型对齐 Q12 并复跑 → **0 error + 3 warn**。详见 `prototype-results-creature-lab.md` §9/§10。
- **残余 3 条 warn（非数据错误、未伪造通过）**：

| 断言 | 原因 | 处置建议 |
|---|---|---|
| `global:registry.tags_used` | 孤儿 tag `frozen`（`biomes.ron` 冰群系）与 `optional_disabled`（`powers.ron` 的 nuclear）；原型只扫 creature/rule/goods/tame，不解析 biomes/powers | 原型把 biomes/powers tags 计入“已用”集合；不可从 registry 删除（wb_data E-TAG） |
| `global:relations.explicit_channel` | `CreatureDef` 无显式 `relations` 字段（20 章 §4.2 无载体） | 蓝图/schema 裁决：增设可选 `relations` 或 20 章明确 V1 全推导 |
| `global:foodweb.isolated_none` | 18 个非捕食链物种（`bee, unicorn, treant, fairy, skeleton, wraith, fire/water/earth/ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother`）以 Mana/非动物资源为食或属性稀有/神性 | 20 章「tag 目标食物网」口径或 batch3 显式化；不宜硬造捕食边 |

## 7. 性能（3 次中位；`results/median.txt` / `median.json` / `run1..3.{txt,json}`）

主机 i7-12700H / 20T / 15.8 GiB / Win11 10.0.26100 / Node v24.11.1，单进程 V8，每次 run 独立进程（冷 IO）；**本轮有并发后台负载（其它子进程），较基线（83 败轮，文件 170）普遍偏高，仅作同轮口径记录，不可跨轮直接对比**。

| 指标 | 中位 | [run1 / run2 / run3] |
|---|---:|---|
| load_parse_ms（5 次解析中位，115 文件/355 KB/101 物种+104 规则） | **143.6 ms** | 143.6 / 174.2 / 122.6 |
| index_build_ms | **24.9 ms** | 35.1 / 24.9 / 23.3 |
| relations 全量 N=101（5 次中位） | **24.4 ms** | 34.1 / 24.1 / 24.4 |
| relations µs/无序对（5050 对） | **4.83 µs** | 6.76 / 4.76 / 4.83 |
| 单对 deriveRelation（20k 迭代） | **2.08 µs** | 1.26 / 2.25 / 2.08 |
| 规则匹配 1k 查询（真实 N=101） | **0.487 µs/query** | 0.456 / 0.632 / 0.487 |
| 规则匹配 1k 查询（N=101 口径同；`synth_synthetic=false`） | **0.505 µs/query** | 0.505 / 0.539 / 0.478 |
| → 500 事件/tick 折算 | **0.252 ms/tick** | 0.252 / 0.269 / 0.239 |
| checks_ms（6867 条） | **49.1 ms** | 65.5 / 49.1 / 45.2 |
| foodweb_ms | **9.0 ms** | 9.0 / 10.1 / 8.2 |
| heap_used / rss | 43.9 / 147.2 MiB | — |
| 整进程 wall | 1224 ms | 1224 / 1244 / 1016 |

- 注：本轮单根加载文件数 170→115（不再重复解析旧 `i6-content` 的 41 batch1 + 104 rules），内存 heap 54.8→43.9 MiB / RSS 188.1→147.2 MiB 下降；时间指标受并发负载与 JIT/GC 波动影响偏高（基线同一机器另有负载时 checks 22–32 ms、relations 12.5–16.3 ms；本轮 45–65 ms / 24–34 ms），复测需空闲机。
- 候选/查询：真实 6.20 候选/查询、1.94 命中/查询（distinct 82 条规则）；N=101 口径 6.03 候选、1.88 命中（distinct 81）。
- **对照 20 章**：`0.35–0.7 ms/tick` 是 `[设计估算]`（2,500 LOD2+ 实体、30k 编译规则、500 事件/tick、含 when 求值/冷却/空间查询）；本原型 0.25 ms/tick 是「104 规则 × 101 物种 × 静态 tag/生境/神话/免疫过滤 + 1,000 次随机 (trigger,subject,target) 查询」外推，规则数 ~1/100、无 when/冷却/EffectQueue → **只作真实内容规模下界，不能宣称 20k 展开达标**；`content-schema` 的 44.6 µs/query 是 1,000 生物/20,000 规则随机查询最坏情况，与本轮 0.5 µs/query 规模/查询集不同，不可直接对比。
- N=300 `[推算]`：关系全量 ~9× ≈ 0.22 s（启动期一次性）。
- 基准细节：`bench.mjs` 若真实物种数 ≥ `--target-n`（默认 100）则直接用真实包（本轮 N=101 → `synth_synthetic=false`）；否则用确定性克隆扩展（id 加 `__s<k>`，同层 prey 重映射）并在 `synthetic=true` 标注。

## 8. 产物（`out/`）

| 文件 | 内容 |
|---|---|
| `relation_matrix.tsv` | 4 行注释头 + 表头（`species` + 101 列）+ 101 行：码 `H P C S K O F T D`，`.` 中立，`-` 对角；对齐 `out/foodweb.md` 的 142 条 `H` 格 |
| `creature_checks.json` | `{content, summary:{total,pass,fail,errorFail,warnFail,byScope,failByKind,fails[]}, results[6867]}` |
| `foodweb.md` | 营养级分布（1:45/2:29/3:25/4:2）、环/自食/异常、TOP 榜（捕食/被吃/连接度/瓶颈/中介中心性）、逐物种指标表、与关系矩阵交叉核对 |
| `relations.json` | `{stats, isolated, conflictCounts, conflicts[], explicit, perSpecies}` |
| `index_stats.json` | 物种/规则统计、倒排索引计数（tags/habitat/niche/lod/dietResource/ruleTrigger/ruleAction）、`abilityIndex`、`symbolCheck`、`applicability` 每规则 `{subjects,targets,hasTargetConstraint,dead,deadReason}` |
| `summary.json` | 一次运行的紧凑摘要（content/checks/relations/isolated/conflictCounts/foodweb/index） |
| `run_log.txt` | 最近一次 `tools/run.mjs` 的 stdout |

## 9. 测试（35 个，`node --test tests/*.test.mjs`；日志 `results/tests.txt`）

- `ron.test.mjs`（8）：struct/命名参数变体/元组/Some-None/枚举列表/转义/错误 `file:line:col`/确定性。
- `content.test.mjs`（14）：真实内容包存在（合并态 101 物种、单根 `content-batch2`）、0 解析失败；**social Q12 整数归一化（deer raw 1229/1843/819 → /4096；101 物种全量整数∈[0,4096]）**；deer/dragon 规范化；规则触发/来源/排序；样例回退 62+96；倒排索引与统计；13 类符号 0 未登记 + ability 索引；静态约束提取（All/Any/Not/TagOf/InBiome/Immune）；`deriveRelation` 语义（wolf↔deer、sheep↔deer 竞争、person→deer 驯化、eagle→bison 共生）；矩阵不变量（10100 有向对、稀疏格=non-neutral、码序、eats 合计=eatenBy 合计）；孤立与冲突穷尽性（合并态 0 冲突）；TSV 合法性 + H 格=食物网边；食物网 DAG/层级=1+max(prey)/TOP 排序/markdown。
- `checks.test.mjs`（7）：≥300 条、每物种 ≥3、每规则 ≥1、id 连续唯一、两次 run 指纹一致；失败分布可解释（合并态 0 error、0 死规则）；失败必带 reason；已知通过族（schema 区间/INV-C04/INV-C05/LOD0≤15/谱系 DAG/食物网/符号/social.valid）；规则级 16 族全过；死规则原因；**`evalSocial` Q12 边界（0/4096 接受；-1、4097、4096.5、0.3、NaN、坏 group/group_size/fear_range 拒绝）**。
- `outputs.test.mjs`（7）：`run.mjs` 写全 6 文件并自洽；两次 run 产物逐字节相同；`--root <sample>` 回退 62+96；提交的 `out/` 与内容哈希一致、TSV 行数=N、食物网 N 一致；`bench.mjs --json` 字段完备且自洽；`median.mjs` 输出与中位数在 per-run 范围内；`results/run1..3.txt` 存在且含关键行。

## 10. 复跑、确定性与局限

- **确定性**：`run.mjs` 两次输出逐字节一致；`content_hash=2f617e454efbe109f71247978933ea948d444b0c1be3875321ec3702986e6811`（3 次 bench 一致）、`checks_hash=e88abc20` 3 次一致；`relations/isolated` 集合排序稳定；倒排表 key/值均排序。
- **局限**：Node/V8 非 Rust 性能；关系推导是静态 tag/数据层近似（无运行时状态与数值阈值）；`PreyTag` 简化仅在样例回退出现（真实包全部具体物种 id）；`sample-fallback` 无 registry/goods/lineage 且 social 为旧小数形态（断言按 null-registry 口径大量 warn/error，仅供路径回归）；`bench.mjs` 的 `relations_real_ms` 含首次 JIT（GC 抖动见 run 间差异）；未做真实 `wb_data`/`wb_sim` 执行对拍。
- **`[待验证]`**：Rust `wb_data` 用同一批断言跑 golden（含 Q12 social 边界）；300 物种（batch3）全量关系/食物网/bench；20k 规则模板展开后的单查询候选/时延（CN-PERF-01/02）；空闲机复测；`Tag("parent")` 等运行时 tag 静态分析豁免口径。
- 未改动 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`；未访问 `repos/`；全部写入位于 `prototype/creature-interaction-lab/` 与 `synthesis/blueprint/prototype-results-creature-lab.md`（+ `INBOX.md` 末尾追加）。
