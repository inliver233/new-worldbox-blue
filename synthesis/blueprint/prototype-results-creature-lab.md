# creature-interaction-lab 多生物交互/逻辑测试原型（2026-12-17）

> 独立成文（避免并发追加冲突）；主文件 `prototype-results.md` 末尾只留链接与一句话摘要。
> 原型路径：`prototype/creature-interaction-lab/`（Node v24 零 npm 依赖；`tools/lib/*.mjs` + `tools/{run,bench,median}.mjs` + `tests/*.test.mjs` + `out/` + `results/`）。
> 状态戳：全部数字为 **`[原型实测·开发机]`**（i7-12700H / 20T / 15.8 GiB / Win11 10.0.26100 / Node v24.11.1，单进程 V8，测试期间有并发背景负载）+ **`[原型未迁移]`**（未进入 `game/` Rust `wb_data` 实现）；**不得当作生产验收通过**。

## 0. 一句话结论

用**真实内容数据**（`game-worktrees/i6-content/content` 的 41 物种 + 96 规则 + 8 模板 + 16 商品 + 41 谱系，**并入已落盘的 `game-worktrees/content-batch2/content/creatures/batch2` 60 物种 → 101 物种**）跑通「最小 RON 解析 → 内存倒排索引 → 关系推导 N×N 稀疏矩阵 → 6867 条数据逻辑断言 → 捕食食物网（SCC/营养级/瓶颈）→ 性能基准」整条管线。**0 解析失败**；断言 6784/6867 通过（83 失败 = 44 error + 39 warn，**全部可归因于 6 类具体内容数据不一致**，见 §4）；食物网 131 边、0 环、最大营养级 4（≤6 ✓）；规则引用的 13 类符号 **0 未登记**；N=101 时 1000 次规则匹配查询中位 **0.358 µs/query**（折算 500 事件/tick ≈ **0.18 ms/tick**，低于 20 章 `[设计估算]` 0.35–0.7 ms/tick，且比 `content-schema` 的 44.6 µs/随机查询小数百倍——本轮查询集是真实 104 条规则的静态可满足性索引，非 20k 随机规则最坏情况，不可直接对比）；关系推导 101² 全量 **14.4 ms**（2.86 µs/无序对）。

## 1. 输入与覆盖

| 项 | 值 |
|---|---|
| 主内容根 | `game-worktrees/i6-content/content`（`schema/registry/goods/manifest/species/_lineage` 取此根） |
| 并入内容根 | `game-worktrees/content-batch2/content`（仅 `creatures/batch2/` 60 文件；其 `creatures/batch1/`、`rules/` 与主根重复，按 id 去重跳过 `duplicateCreatures=41`、`duplicateRules=104`） |
| 文件 | 170 个 `.ron`（主根 78 + batch2 60 物种 + batch2 自身的根文件被去重后仍计入解析哈希 32 个），513,427 字符；`parse_failures=0` |
| 物种 | **101**（batch1 41 + batch2 60）；`files` 排序后哈希 `content_hash=b46c4bfd42edc1f6…`（3 次基准一致） |
| 规则 | 96 内容规则（r01..r96 连续）+ 8 模板（tpl_*）；`source`: Handwritten 86 / Derived 9 / Template 8 / Variant 1 |
| 注册表 | `registry.tags` 83 / biomes 26 / status_effects 39 / traits 25 / intents 25 / states 15 / events 43 / items 54 / weather 13 / damage_types 10 / zones 6 / targets 5 / state_tables 6 / forage 14 |
| 商品 | 16（goods.ron）；drops.rare 物品与 tame.item 对照 `registry.items ∪ goods` 全部解析 |
| 谱系 | 41 条（仅 batch1；batch2 的 60 物种**无谱系条目**——内容工作尚未落盘，见 §4） |
| 回退 | 无内容根时用 `synthesis/blueprint/data/{creatures.sample.ron,rules.sample.ron}`（62 物种 + 96 规则，`mode=sample-fallback`，带 `Hunger(> 0.30)`、`Ground | Water`、`HasEffect(...) == false`、`Count(...) < 8` 等样例简写的容错重写；实测 0 解析失败） |

### 1.1 物种统计（N=101）

- **niche**：Predator 29 / Apex 24 / Grazer 15 / Sapient 11 / Omnivore 7 / FilterFeeder 5 / Scavenger 4 / Symbiont 4 / Browser 2。
- **LOD**：Individual 53 / Hero 21 / Herd 14 / Stat 13（**LOD0=13 ≤ 15 预算 ✓**）。
- **social.group**：Solitary 59 / Herd 16 / Flock 7 / Pack 6 / Swarm 6 / Tribe 6 / Pair 1。
- **myth_tier**：0→52 / 1→12 / 2→17 / 3→15 / 4→5；带 `myth` 段 24 个（含 tier2 的 hydra/wraith/vampire/fiend 等）。
- 带 tame 15 / migration 4 / attack 93（8 个无 attack：fish/salmon/turtle/shrimp/urchin/clam/blindfish/swallow）/ variants 62 / stages 65（Hero 21 个均无 stages）。
- `social.leader=true` 58 个，但 **tags 带 `"leader"` 的 0 个**（见 §4 冲突 C-2）。
- **生境覆盖**：mountain 34 / forest 28 / badlands 26 / swamp 25 / alpine 21 / shallow_sea 20 / grove 16 / pine 16 / plateau 16 / river 15 / grassland 14 / lake 14 / meadow 14 / deep_sea 13 / reef 12 / desert 11 / volcano 11 / rainforest 9 / savanna 7 / tundra 7 / beach 5 / falls 5 / ice 3 / pond 3 / stream 3（26 生境全部有物种）。
- **规则 trigger→action 分布**：Tick 53 / Event 39 / Contact 7 / Enter 3 / StateEnter 1 / Death 1；Action 前列：PushIntent 40 / ApplyEffect 34 / Log 26 / Emit 16 / ForEach 11 / ApplyEffectTo 10 / AddMorale 10 / NoOp 8 / MultiplySpeed 8 / AddTrait 8 / Damage 6 / If 5 / RemoveEffect 4 / Heal 4。
- **ability 索引**：`fire_breath`（r76，提供者 tag `dragon` → dragon/jiao/blue_dragon/ice_dragon/black_dragon/wyvern 6 个）；`cleanse`（r51，启发式 `holy` → unicorn/phoenix/mountain_spirit/river_god/sea_god/solar_avatar/forest_mother 7 个；r51 无显式 tag 约束，提供者语义待 schema 收口）。
- 规则引用的 13 类符号在 registry 中 **0 未登记**（`symbolCheck.missingByKind` 全 0；`Log` scope/key 0 违规）。

## 2. 关系推导与 N×N 稀疏矩阵

### 2.1 语义（20 章 §4.1/§4.2/§4.3）

`deriveRelation(a,b)` 对每个有序对给出 9 种关系码（可多码并列）：

| 码 | 关系 | 推导口径 |
|---|---|---|
| `H` | a 捕食 b | `a.diet` 含 `Prey(b)`，或 `PreyTag(tag)` 命中 `b.tags`，或 `b.prey_of` 含 a（`eatsVia` 标注来源） |
| `P` | a 是 b 的猎物 | 上述的逆 |
| `C` | 竞争 | 共享 ≥1 食物资源（`Plant:x / unit / Prey:x / PreyTag:x`）且共享 ≥1 生境，且二者非直接捕食关系 |
| `S` | 共生 | 规则静态条件：`cleaner_fish→predator`（r52）或 `bird→large_prey`（r57） |
| `K` / `O` | 寄生 / 宿主 | a 带 `parasite` 且 b 带 `host`（r53/r54），及其逆 |
| `F` | a 惧怕 b | r02（prey→predator）、r17/r18/r22/r90（herd/large_prey→predator）、r75（herbivore→mythic）、r15（giant→swarm+venomous） |
| `T` | 领地冲突 | 双方 `territorial` 且共享生境（r29） |
| `D` | 驯化 | a 带 `sapient` 且 b 有 `tame` 字段（20 章：Domesticate 单向且 B 有 tame） |

**推导 vs 显式**：当前 `CreatureDef` schema **没有 `relations` 字段**（D-04 删 `art/recolor` 时未引入 `relations`；registry 亦无对应表）→ 显式行 0 条，20 章「显式优先 / 推导与显式不一致 → error」暂无可校验对象；唯一的显式↔推导通道是 `diet ↔ prey_of` 互推（§4 冲突 C-1）。`out/relations.json` 的 `explicit` 段留了接入位与冲突结构。

### 2.2 矩阵统计（N=101；稀疏存储 3044 有序格 / 5050 无序对）

| 指标 | 值 |
|---|---:|
| 有序对 N(N−1) | 10,100 |
| 有序非中立 | **3,044（30.1%）** |
| 无序对 N(N−1)/2 | 5,050 |
| 无序非中立 | **2,304（45.6%）** |
| 无序中立 | 2,746 |
| 多关系对（≥2 类） | 187 |
| 捕食对（有向边计） | 131（`H` 格 131 = 食物网边 131，交叉核对一致） |
| 竞争对 | 538 |
| 恐惧对 | 1,691 |
| 领地冲突对 | 59 |
| 驯化对 | 48（6 个 sapient × 8 个 domesticable） |
| 共生对 | 30（bird→large_prey；含 mammoth/bison/moose 各 10 与 5 鸟 ×3 等） |
| 寄生对 | **0**（无 `parasite`/`host` 物种 → r53/r54 静态死规则） |

组合分布（无序对）：fear 1532 / competition 464 / fear+predation 79 / predation 45 / competition+fear 47 / territorial 32 / fear+symbiosis 22 / competition+territorial 18 / domesticate 38 / domesticate+predation 7 / symbiosis 6 / fear+territorial 5 / competition+fear+territorial 4 / competition+domesticate 3 / competition+fear+symbiosis 2（合计 2304）。

### 2.3 孤立点 / 异常物种

| 类别 | 数量 | 说明 |
|---|---:|---|
| 无天敌（eatenBy=0） | **69** | 含全部神话/亡灵/元素/恶魔/智慧种族（未入任何 diet）、以及 lynx/fennec/heron/moray/tiger/owl/spider/griffin 等尚未被任何 top predator 列入 Prey 的捕食者；batch2 大多数物种 `prey_of: []` 且未被 batch1 捕食者引用 |
| 无猎物（eats=0） | **50** | 一/二级消费者 + 神话 + 亡灵（skeleton/wraith 带 predator+carnivore 但 diet `[Mana]`）+ 元素（diet Mana/Blood/Detritus）+ imp（Carrion+Mana）+ phoenix（Fruit+wood+Mana）等 |
| 无敌对（eats+eatenBy+competitors+fears+fearedBy+territorial=0） | **0** | — |
| 完全孤立（非中立伙伴=0） | **0** | 无完全不参与互动的物种 |
| 空食性（diet=[]） | 0 | 全部物种有 diet |
| 无动物性猎物（diet 无 Prey） | 50 | 食草/滤食/食腐/元素/亡灵类 |
| 食物网中孤立（食物网 degree=0） | **28** | vulture, hedgehog, squirrel, moose, panda, bee, locust, unicorn, treant, fairy, skeleton, wraith, fire/water/earth/air/ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother, imp, merfolk, glowmoth |

捕食度 TOP：`person` 4 猎 17 天敌（进入 4 个种子 diet：dragon/cyclops/roc、并被 17 个物种 prey_of 列入）→ 食物网最大中介中心性 1086；`sheep` 0/14、`deer` 0/13、`fish` 0/13、`hare` 0/9、`boar` 0/9；`wolf` 5/1、`dragon` 4/2、`bear` 4/2、`eagle` 4/2、`hydra` 4/2。竞争度 TOP：`phoenix` 30、`person` 28、`lich` 25、`fiend` 25、`balrog` 23、`mimic` 22（泛食性/多生境）。恐惧对象 TOP：`mammoth` 59 个物种怕它、`deer`/`hare`/`sheep`/`ibex`/`bison` 各 58（因 r02 prey→predator 的 tag 对：带 prey 的都觉得带 predator 的可怕）。

## 3. 自动断言测试（6867 条；`out/creature_checks.json`）

- 规模：**6867 条**（creature 5050 = 101 物种 × 50；rule 1760 = 104 规则 × 16~17；global 57）；`pass=6784`，`fail=83`（error 44 / warn 39）；`checks_hash=82fe60d6` 3 次 bench 与 2 次 run 完全一致（确定性）。
- 每条：`{id: C-0001.., scope, subject, kind, assertion, pass, reason, severity}`；失败必带 reason，通过 reason 为空。
- 覆盖族：
  - **creature（每物种 50 条）**：`id.snake_case`、`file.name_matches_id`、`fields.core_present`、`tags.{non_empty,registered,unique}`、`lod.valid`、`taxonomy.enums`、`art.data_layer`（sprite/palette/loc）、`naming.{loc,sprite}`、`hp.range`、`armor.channels`、`attack.{valid,effects_registered}`、`rates.range`、`lifespan.range`（含 (0,0) 不老豁免）、`thermo.order`、`reproduce.{valid,herd_min}`、`diet.{non_empty,forage_registered,units_valid,prey_exist,prey_not_self,herbivore_has_plant,predator_has_prey,prey_tags_resolve}`、`prey_of.consistent`、`habitat.{non_empty,registered}`、`capacity.range`、`brain.valid`、`needs.valid`（含 enter≠exit 迟滞）、`locomotion.valid`、`social.valid`、`perception.valid`、`temperament.valid`、`faction.valid`、`drops.valid`、`tame.valid`、`variants.valid`、`stages.valid`、`myth.{valid,lod3_state_table}`、`myth.tier_consistency`（INV-C04）、`migration.valid`、`inv.fire_immune_armor`（INV-C05）、`relations.explicit_targets`、`source.non_empty`。
  - **rule（每规则 16~17 条）**：`id.{format,unique}`、`fields.required`、`priority/weight/cooldown.range`、`trigger.valid`、`source.valid`（Derived.from→Template、Variant.def→物种）、`when.non_constant`、`then.non_empty`、`when.no_double_not`、`when.no_empty_combinator`、`ast.if_and_pickneighbor`、`log.valid`、`symbols.registered`（全部 13 类 registry 符号）、`tags.non_empty`、`applicability.static`（静态死规则检测：subject/target 的 tag/生境/神话/免疫约束在当前包是否可满足）。
  - **global（57 条）**：manifest 计数（creatures/rules_content/templates/lineage/goods；batch2 并入时按 +N 口径与 warn 提示）、`count.rules_96_present`（r01..r96 连续）、`merge.unique_ids`、registry 唯一性/26 生境/tags≤128/孤儿 tag、谱系 `parent_exists`/`acyclic`/`covers_creatures`/`branch_non_empty`/`evolve_from_count`、模板被引用/derived/variant 解析、符号聚合、`rules.dead_none`、`Tick(every)` 范围、ability 注册+提供者×2、物种侧引用聚合 10 条（tags/habitat/forage/drops.rare/drops.bones/tame.item/attack.effects/myth.state_table/myth.aura/myth.immune/migration/biome/base_state）、关系（`diet_prey_of_consistent`、`explicit_channel`、`explicit_conflicts`、`tag_semantics`、`isolated_none`、`no_empty_diet`）、食物网 5 条（`acyclic`/`max_level_le_6`/`reaches_root`/`basal_non_empty`/`isolated_none`）、预算 3 条（`lod0_le_15`、`lod_distribution`、`art_data_layer_all`）、覆盖 3 条（`every_creature_has_checks`、`rules_by_trigger_has_event`、`species_roles`）、`parse.no_failures`、`mode.content_pack`。
- **结构测试 33 个**（`node --test tests/*.test.mjs`，5 文件：`ron.test.mjs` 8、`content.test.mjs` 12、`checks.test.mjs` 6、`outputs.test.mjs` 7；`results/tests.txt`）**33/33 通过**，约 2.7 s；覆盖 RON 解析/错误定位、加载与样例回退、索引排序/符号、关系语义与矩阵不变量、食物网 DAG/营养级、断言确定性与失败归类、CLI 端到端/确定性/产物同步/bench/median。

## 4. 发现的数据问题与冲突（83 条失败 → 6 类 + 若干 lint）

| # | 类型（冲突计数） | 证据 | 级别 | 建议修法 |
|---|---|---|---:|---|
| C-1 | **diet → prey_of 未回填（`diet_without_prey_of=59`，31 个物种）** | 全部 31 个均为 batch2 捕食者（piranha/tiger/owl/spider/griffin/hydra/kitsune/basilisk/zombie/ghoul/vampire/lich/whale/cave_worm/megalodon/blue_dragon/ice_dragon/black_dragon/wyvern/leviathan/sea_serpent/hellhound/fiend/balrog/demon_lord/elf/dwarf/orc/goblin/mimic/sandworm），其 `diet: Prey(...)` 吃 17 个 batch1/batch2 物种（deer/hare/sheep/boar/ibex/bison/reindeer/vole/fish/shrimp/octopus/turtle/shark/bat/swallow/bear/person），但这些猎物文件 `prey_of` 未加新捕食者（batch1 的 41 个内部一致） | error（31 条 creature + 1 条 global） | 重跑 `build_pack` 的反向 `prey_of` 生成器纳入 batch2；或 `wb_data::validate` 把 `prey_of` 改为从 diet 推导的只读冗余并互检；**20 章 INV-C03 要求双向一致** |
| C-2 | **`social.leader=true` 但无 `"leader"` tag（`leader_field_vs_tag=58`）** | 58 个物种（batch1 14 + batch2 44）`leader: true`、tags 无 leader；规则 r21_pack_rally / r27_territory_howl / r34_alpha_hunt 用 `Tag("leader")` 判头领；当前 0 物种带该 tag → **三条规则全部静态死**（`pack+leader` 无满足者） | warn（58 条 creature 断言失败，归入 `relations.tag_semantics` 聚合；3 条 rule `applicability.static` + global `rules.dead_none` 均 warn） | 二选一收口：① 生成器按 `social.leader` 给 tags 补 `"leader"`（batch1 14 个 + batch2 44 个，名单见 `out/relations.json` 的 conflicts）；② 规则 `Tag("leader")` 改为字段条件（DSL 无字段原子，故推荐 ①）；同时加 `social.leader ⇒ tags` 的生成/校验规则 |
| C-3 | **predator/carnivore 但无 Prey(...) 猎物（`predator_no_prey=10`）** | `bat`（diet `Plant("insects")`）、`skeleton`/`wraith`/`air_elemental`/`ice_elemental`（`Mana`）、`fire_elemental`（`Plant("wood"),Mana`）、`water_elemental`（`Blood,Mana`）、`earth_elemental`（`Detritus,Mana`）、`phoenix`（`Fruit,Plant("wood"),Mana`）、`imp`（`Carrion,Mana`） | error（10 条 creature `diet.predator_has_prey`） | 元素/亡灵/凤凰/小恶魔的 `predator`/`carnivore` tag 与以 Mana/Blood/Detritus/Carrion 为食的语义冲突——要么把 diet 改为 `Prey(<物种>)`（如 bat 吃飞虫→`Prey("glowmoth")`/`swallow`），要么给规则增加 `carnivore_meat` 区分口径/去掉这些物种的 carnivore tag；建议在 20 章补「非肉食性捕食者（亡灵/元素）豁免 Prey 要求」的 lint 口径 |
| C-4 | **静态死规则 8 条（`rules.dead_none` + 8 条 rule fail）** | `r16_parent_protect`、`r19_nest_guard`（需 `Tag("parent")`，0 物种）；`r21_pack_rally`、`r34_alpha_hunt`（需 `pack+leader`，见 C-2）；`r27_territory_howl`（`territorial+pack+leader`）；`r52_cleaner_fish`（需 `cleaner_fish`，0 物种；batch2 的清洁共生仅靠 r57 bird→large_prey 存在）；`r53_parasite_attach`、`r54_parasite_drain`（需 `parasite`/`host`，0 物种） | warn（8 条 rule `applicability.static`；global warn） | 内容侧：batch3/后续补 `parent`（幼体/亲代动态 tag 由 sim 在繁殖时写入——若如此则应在 20 章注明「运行时 tag，非物种静态 tag」，静态分析应豁免）、补 `cleaner_fish`/`parasite`/`host` 物种（如 cleaner wrasse、tick、leech、tapeworm，或让 bee 带 `cleaner_fish` 不合适）；或放宽规则 tag 约束到现有物种 |
| C-5 | **batch2 物种无谱系条目（`lineage=41` vs 101；`lineage.covers_creatures` missing=60）** | `species/_lineage.ron` 仅 batch1 41 条；batch2 60 物种 `evolve_from` 缺失；manifest 计数 lineage 仍 41 | warn（`lineage.covers_creatures` + `count.lineage` 口径） | batch2 工作落 `_lineage.ron`（至少给 60 条 `evolve_from: None` 或合理父节点），并同步 manifest.counts.lineage=101；20 章 §7.3 DAG 校验（CN-L2-05）要求与物种表一致 |
| C-6 | **其它 lint（warn）** | ① `reproduce.herd_min=2` 而 `group_size=(1,1)`：`hare`、`jerboa`（2 条 creature error：`herd_min ≤ group_size[1]` 违反）；② `brain.base_state` 为 `swim`/`soar` 不在 `registry.states ∪ intents`（fish/salmon/turtle/blindfish、swallow/gull 6 个）；③ `drops.bones` 为标量但 `registry.items` 无 `bones`（65 物种 bones>0）；④ `myth.aura` 6 个值（dread_aura/abyss_aura/quake_step/storm_aura/tide_aura/carrion_aura）registry 无 auras 表；⑤ 14 个 LOD3 myth 无 `state_table`/`aura`（仅 batch1 6 个有 sm_* 状态表）；⑥ 孤儿 tag `frozen`、`optional_disabled`；⑦ 4 条模板 `tpl_herd/tpl_combat/tpl_fire/tpl_symbio` 未被任何 Derived 引用；⑧ 食物网孤立 28 物种（未入任何 diet/prey）；⑨ `prey_and_predator_tag=5`（wolf/lynx/shark/heron/eagle 同时带 prey+predator → r02 令其见捕食者即逃）；⑩ `prey_tag_no_predator=4`（hedgehog/squirrel/moose/panda 带 prey 但无物种吃它们）；⑪ `large_prey_unused=2`（moose/mammoth 带 large_prey 但无物种以 Prey 吃它们——batch1 的 r03/r17/r90 以 `TagOf(Other,"large_prey")` 可匹配，但 `diet` 无 Prey 指向）；⑫ 显式 `relations` 通道缺失 | warn/error | ①修 hare/jerboa 的 `group_size` 或 `herd_min`；②把 `swim`/`soar` 补入 registry.states 或改用已有 state（`roam`/`wander`）；③bones 入 items 或 drops.bones 改引用；④registry 增 `auras` 表；⑤给 14 个新 Hero 补 sm_* 状态表与 aura（或声明为 batch3）；⑥清孤儿 tag；⑦补 batch2 派生（r34 之外用 `tpl_herd`/`tpl_combat`/`tpl_fire`/`tpl_symbio`）；⑨⑩⑪在 20 章说明或补交叉 diet；⑫ schema 增可选 `relations: Vec<RelRow>` 以启用 20 章「显式优先」校验 |

> 说明：**「error 44」= C-1 31 + C-3 10 + C-6① 2 + global diet_prey_of 1**；其余 39 为 warn。所有 83 条失败都在 `out/creature_checks.json` 的 `summary.fails` 带 `id/subject/kind/severity/reason`，可按 kind 一键复核。

## 5. 食物网 / 生态一致性（`out/foodweb.md`）

- **边**：131 条有向捕食边（predator→prey；含 batch1 `prey_of` 互推无差异）；**SCC 环 0**，**自食 0** → 良定义 DAG，满足 20 章「营养级无环且 ≤6」。
- **营养级（最长路径，基础=1）**：L1 50 / L2 26 / L3 23 / L4 2（`jiao`、`leviathan` 为 L4）；最大 4 ≤ 6 ✓。
- **生产者根**（无 Prey 的物种）50 个；全部 101 物种沿捕食链可回溯到根（`noRoot=0`）。
- **关键种**：`dragon` 猎 6 种（最多），`wolf` 5、`bear`/`eagle`/`hydra` 4；被吃最多：`person` 17 天敌、`sheep` 14、`deer` 13、`fish` 13。
- **瓶颈 / 专性猎物**：`person` 是 7 个捕食者的唯一猎物；`hare` 是 2 个捕食者的唯一猎物；`deer`/`boar`/`ibex` 各 1；中介中心性 TOP：person 1086.02、hare 744.01、fish 629.10、deer 454.33、mimic 309.88。
- **食物网孤立 28 物种**（见 §2.3）：含 5 元素、7 神祇/神使（tier4）、mammoth/giant_ape、bee/locust/glowmoth、hedgehog/squirrel/moose/panda、unicorn/treant/fairy、skeleton/wraith、phoenix、imp、merfolk —— 全部 eat 非动物资源（Plant/Detritus/Mana/Fruit）且未被任何 `Prey` 指名。**注意**：这不代表它们在生态上孤立（r03/r17/r90 用 `TagOf(Other,"large_prey")` 让 mammoth/moose 可被群猎；bee 被 r55 授粉、r20 蜂群防御引用），仅说明**物种级 `Prey(id)` 引用**覆盖不足，batch3 应补「tag 目标」（如 `Prey("tag:large_prey")`）或把典型关系显式化。
- **群落级**：5 个元素 + 5 个神祇/神使 + 4 亡灵 + 5 恶魔等高端物种无天敌（69 个 noPredator 中的一部分）属设计预期（顶部/事件物种）；但 `lynx/fennec/heron/moray/tiger/owl/spider/griffin/basilisk/kitsune/cave_worm` 等中位捕食者没有任何天敌且其中 10 个无猎物，建议补「再上位捕食者/同层竞争」的 diet 引用（如 tiger 被 roc/dragon？micro）。

## 6. 性能（3 次中位；`results/median.txt`、`median.json`、`run1..3.{txt,json}`）

主机：i7-12700H / 20T / 15.8 GiB / Win11 10.0.26100 / Node v24.11.1，单进程 V8，每次 run 独立进程（冷文件 IO）；机器有并发后台负载（run 间波动见括号）。

| 项 | 3-run 中位 | 单次 [run1 / run2 / run3] | 说明 |
|---|---:|---|---|
| 加载+解析（5 次中位） | **92.6 ms** | 92.6 / 91.4 / 116.0 | 170 文件、513 KB、101 物种+96+8 规则（冷 IO；首次 run1 首次解析 135.9 ms） |
| 索引构建 | **13.9 ms** | 13.9 / 13.3 / 17.1 | 物种 12 张倒排 + 规则 5 张倒排 + 静态适用性（101×104） |
| 关系推导全量 N=101（5 次中位） | **14.4 ms** | 16.3 / 12.5 / 14.4 | 5,050 无序对 / 10,100 有向对；**2.86 µs/无序对**；单对 `deriveRelation` 1.24 µs（20,000 次迭代） |
| 关系推导（冷，含首次 JIT） | 29.1 ms | 30.9 / 29.1 / 29.1 | `relations_real_ms` |
| 规则匹配 1k 次查询（真实 101 物种） | **0.63 µs/query** | 0.63 / 0.47 / 0.67 | 候选/查询 6.2、命中/查询 1.83、覆盖 78 个 distinct 规则 |
| 规则匹配 1k 次查询（N=100 口径） | **0.36 µs/query** | 0.22 / 0.36 / 0.76 | N=101 为真实包（未用合成克隆）；500 事件/tick 折算 **0.179 ms/tick** |
| 断言测试全量 | **29.2 ms** | 22.0 / 29.2 / 32.5 | 6867 条 |
| 食物网（SCC+层级+Brandes） | **6.8 ms** | 7.7 / 2.7 / 6.8 | 101 节点 131 边 |
| 内存 | heap 54.8 MiB / RSS 188.1 MiB | — | Node 基线 + 内容 AST |
| 整进程 wall | 710 ms | 710 / 695 / 819 | 5 次加载+索引+关系+基准+断言+食物网 |

**对 20 章数字的对照**：
- 20 章 `0.35–0.7 ms/tick` 是 **`[设计估算]`**（2,500 LOD2+ 实体、30k 编译规则、500 事件/tick、优化后）；本原型的 **0.18 ms/tick** 是「101 物种 × 104 规则 × 静态 tag/生境/神话/免疫过滤的候选索引 + 1,000 次随机 (trigger, subject, target) 查询」的**单事件成本外推**，规则数只有真实内容的 1/100、无 `when` 求值/冷却/空间查询/EffectQueue → 只能说明「**在该规模下，静态约束索引 + 排序候选列表的单查询成本 <1 µs，距离 content-schema 44.6 µs（20k 随机规则最坏情况）差两个数量级；真实 20k 展开后的性能仍需 CN-PERF-01/02 用同一索引方案实测**」。
- `content-schema` 的 44.6 µs/query 是 1,000 生物/20,000 规则随机查询最坏情况；本原型 0.36–0.63 µs/query 不能与之直接对比（不同规模/查询集/是否求值）；应引用为「真实内容规模下的下界基线」。
- 关系矩阵：N=101 全量 14.4 ms 属启动期一次性成本（可接受）；N=300 预计 ~9× ~0.13 s（未实测，`[推算]`）；20 章 D-20-06「不建 N×N 稠密矩阵」在 `[原型实测]` 下得到支持：5,050 无序对中 45.6% 非中立，若按 300 物种稠密矩阵 44,850 对 × 9 码位/位集 ≈ 仍远小于稀疏行，但**推导本身可离线预计算为稀疏 `RelRow`**（101 物种 14 ms → 300 物种 ~0.13 s 启动期，`[推算]`）。
- 加载 92.6 ms（170 文件冷 IO）多于 `content-schema` 手写 53 生物/29 规则 16.5 ms（冷 32 ms）——因为本轮 101 物种+96 规则+多 root 合并 170 文件；合并为单文件/类后 IO 可摊薄（与 20 章 §10.2 一致）。

## 7. 对蓝图（20/05/14/26 章与 I2/I6）的建议

1. **20 章 §4.1 对称性校验（CN-L2-03）**：`diet ⇔ prey_of` 互推必须在 batch2 落盘时同步执行（当前 59 处违例；`wb_data::validate` 应作为加载期 error 阻断，或把 `prey_of` 改为派生视图）。
2. **20 章 §4.2「推导 vs 显式」**：`CreatureDef` 当前没有 `relations` 字段（D-04 删字段时未引入）；要么在 schema 加 `relations: Option<Vec<RelRow>>` 并启用「显式优先/冲突 error」，要么在 20 章明确「V1 无显式 relations，全部推导；显式通道延后到 batch3」，避免蓝图与实现口径漂移。
3. **20 章 §4.1/§7.4「规则静态适用性」**：r21/r27/r34 依赖 `Tag("leader")` 而数据用 `social.leader: bool` 字段 → 需要一条 **`social.leader ⇒ tags += "leader"`** 的生成/校验规则；r16/r19 的 `Tag("parent")`、r52 的 `Tag("cleaner_fish")`、r53/r54 的 `Tag("parasite")`/`Tag("host")` 在 batch1+batch2 101 物种中无满足者（8 条静态死规则）——20 章 §14.1 MUST-20 建议把「每条内容规则至少 1 个静态可满足主体」加入 L2 lint（本轮已实现为 `applicability.static`），并据此在 batch3 补物种或改 tag 口径。
4. **20 章 §7.5 数值 lint**：`hare`/`jerboa` 的 `herd_min=2 > group_size=(1,1)` 与 `brain.base_state ∈ {swim,soar}` 未入 registry、14 个 LOD3 神话缺 `state_table`/`aura`、`drops.bones` 无 item 登记——建议把本轮 `checks.mjs` 的 50 条/物种断言直接移植为 `wb_data --lint` 的规则集（每条 kind 已与 `wb_data` schema/20 章 lint 对齐）。
5. **14/26 章测试用例**：`checks.mjs` 的 6867 条可视为 `CN-L2-*` 的数据层自动用例先行版（`CN-L2-03` 对照 C-1、`CN-L2-05` 对照 C-5、`CN-L2-06` INV-C04、`CN-L2-07` lint、`CN-L2-08` 规则健康、`INV-C05` fire_immune）；建议把它们编号映射进 26 章用例集，并把 `out/creature_checks.json` 作为 `wb_data --validate` 的 golden 对照之一（当前 83 条已知失败是基线，修数据后归零）。
6. **I2/I6**：`out/foodweb.md` 的 28 个食物网孤立物种提示 `biome_fauna.ron`/`biome.fauna` 权重表应把 tag 目标（`large_prey`）纳入「谁吃谁」的边集；`abilityIndex` 的 `cleanse` 提供者启发式（`holy` tag）应写入正式 schema（`CreatureDef.abilities` 或 `signature_abilities`），`fire_breath` 的 `Tag("dragon")` 口径已在 r76 写死但与 `dragon` 同 tag 的 `jiao`（水龙）是否也能喷火需裁决。

## 8. 复跑

```sh
cd prototype/creature-interaction-lab
node tools/run.mjs                         # 生成 out/{relation_matrix.tsv,creature_checks.json,foodweb.md,relations.json,index_stats.json,summary.json}
node --test tests/*.test.mjs               # 33 结构测试（约 2.7 s）
node tools/bench.mjs --label run1 --json results/run1.json > results/run1.txt   # run2/run3 同理
node tools/median.mjs                      # results/median.{txt,json}
node tools/run.mjs --root ../../synthesis/blueprint/data --out out/_sample   # 可选：样例回退路径
```

- 产物：`out/relation_matrix.tsv`（4 行注释头 + 1 行表头 + 101 行数据，共 106 行 × 102 列；中立对以 `.` 占位便于 diff/人读，对角 `-`；稀疏结构以 `out/relations.json` 的 `conflicts/perSpecies` 与内存 `cells` 为准）；`out/creature_checks.json`（6867 条，1.7 MB）；`out/foodweb.md`；`out/relations.json`（`stats/isolated/conflicts/explicit/perSpecies`）；`out/index_stats.json`（倒排索引计数/符号检查/ability/静态适用性）；`out/summary.json`。
- 确定性：`run.mjs` 两次输出逐字节一致（`tests/outputs.test.mjs` 验证）；`content_hash`、`checks_hash` 3 次基准一致。
- 局限：Node/V8 单进程非 Rust 性能；N=100 口径用真实 101 物种未用合成克隆（`synth_synthetic=false`）；`deriveRelation` 的 `fear`/`symbiosis`/`territorial` 按规则 tag 条件静态近似，不含运行时状态（`HasEffect`/`TagOf(Other,"pack_mate")` 等）与数值阈值（dist/pack_size）；关系矩阵计数仅覆盖 9 类，未包含「群体警报/文化传播/污染净化/拟态/啃食植被/传播种子」的物种对（这些是地块/事件/广播型交互，不构成物种对关系）；`sample-fallback` 的 62 物种/96 规则为精简样例（无 templates/registry/goods），只作回归路径验证；未做真实 `wb_data`/`wb_sim` 执行对拍（`[待验证]`）。
- `[待验证]`：Rust `wb_data` 用同一批断言跑 golden 对照；batch2 修数据后重跑归零；300 物种（batch3）全量关系/食物网/bench；20k 规则模板展开后的单查询候选/时延（CN-PERF-01/02）；空闲机复测；`Tag("parent")` 等运行时 tag 的静态分析豁免口径。

## 9. 修复复核（content-fix-lab-findings，2026-12-17）

> 任务：`content-fix-lab-findings` → 分支 `feat/content-fix-lab`（worktree `E:/新worldbox项目调查/game-worktrees/content-fix-lab`，基于 `feat/content-batch2@e691d3c`，HEAD（见回执/`git log feat/content-fix-lab`））。详版报告：`game-worktrees/content-fix-lab/docs/CONTENT_LAB_FIX_REPORT.md`；证据 JSON：`game-worktrees/content-fix-lab/docs/CONTENT_LAB_FIX_EVIDENCE.json`。
> 复跑命令：`cd prototype/creature-interaction-lab && node tools/run.mjs --root E:/新worldbox项目调查/game-worktrees/content-fix-lab/content --out <临时目录>`（只读原型目录；未覆盖 `out/` 与 `results/`，基线 83 败快照原样保留）。
> 状态戳：`[原型实测·开发机]`、同基线 Node v24.11.1；`git` worktree 独立于 `content-batch2-fix` 的在飞工作树。

### 9.1 断言前后对比

| 指标 | §3 基线（e691d3c） | 修复后（feat/content-fix-lab） |
|---|---:|---:|
| total / pass / fail | 6867 / 6784 / **83** | 6867 / 6864 / **3** |
| error / warn | 44 / 39 | **0 / 3** |
| `relations.conflicts` | 138（6 类） | **0** |
| 静态死规则 | 8 | **0** |
| 谱系条目 | 41 | **101**（+60；45 边） |
| 解析失败 | 0 | 0 |
| 捕食边 / 环 / 最大营养级 / 食物网孤立 | 131 / 0 / 4 / 28 | 142 / 0 / 4 / 18 |
| 关系稀疏（无序非中立） | 2304 / 5050（45.6%） | 1971 / 5050（39.0%）* |
| 关系 pairKinds | pred 131 · comp 538 · symb 30 · para 0 · fear 1691 · terr 59 · dom 48 | pred 142 · comp 559 · symb 57 · para 6 · fear 1304 · terr 59 · dom 48 |
| `content_hash` | `b46c4bfd42edc1f6…` | `9e3ec20de67c425c…` |

\* 非中立下降：移除 wolf/lynx/shark/heron/eagle 的 `prey` 标签（r02 无同种排除）与 7 个非肉食物种的 `predator`/`carnivore` 标签使恐惧对减少；同时新增 11 条捕食边、6 对寄生、27 对清洁共生、21 对竞争。

### 9.2 修复类别（逐项对应 §4）

- **C-1 diet→prey_of（31+1 error → 0）**：全 101 物种 `prey_of` 改为 `diet.Prey` 的全局反向推导（sorted；无自指/无环），batch1 17 个猎物回填（batch2 59 处跨批缺口）。
- **C-2 leader（58 warn → 0）**：按 `social.leader==true` 给 58 物种（batch1 14 + batch2 44）补 `"leader"` tag → r21/r27/r34 可满足。
- **C-3 predator 无 Prey（10 error → 0）**：`bat`+`Prey("glowmoth")`（habitat +forest）、`air_elemental`+`Prey("swallow")`、`imp`+`Prey("locust")` 保留捕食标签；`skeleton` −carnivore−predator、`wraith`/`fire/water/earth/ice_elemental`/`phoenix` −predator（食性为 Mana/元素/灵火，bestiary 无肉）。
- **C-4 静态死规则（8 + `rules.dead_none` → 0）**：`parent` tag 给 67 个可繁殖物种 + `r31_young_follow` 去掉 `Not(Tag("parent"))`（r16/r19 可满足）；`leader` 补齐（r21/r34；r27 由 wolf 满足）；`shrimp`+`cleaner_fish`（r52）；`vampire`+`parasite` + `host` 给 deer/sheep/boar/goat/reindeer/person（r53/r54；过渡钩子，batch3 再补专性寄生种）。
- **C-5 batch2 谱系（warn → 0）**：`species/_lineage.ron` 41 → 101 条（batch2 60 条，33 条 `evolve_from`、27 条根；无环/父存在）；`manifest.counts.lineage=101` + files bytes/total_bytes 刷新。
- **C-6 lint**：`hare`/`jerboa` `herd_min` 2→1；`registry.states` +`swim`,`soar`；`registry.items` +`bones`；`registry.state_tables` +14 张 `sm_*` + 14 个 LOD3 神话补 `state_table`/`aura`；新增 `registry.auras`（10：既有 6 + `frost_aura`/`flame_aura`/`radiance_aura`/`bloom_aura`）；4 个未用模板挂到既有主题规则（r17←tpl_herd、r88←tpl_combat、r76←tpl_fire、r57←tpl_symbio）；`owl→hedgehog/squirrel/glowmoth`、`wolf→moose`、`tiger→panda`、`vulture→sheep`、`merfolk→fish/clam` 补真实捕食边（同时解 `prey_tag_no_predator`/`large_prey_unused` 并把食物网孤立 28→18）；`mammoth` −`large_prey`；wolf/lynx/shark/heron/eagle −`prey`；`vampire.ron` CRLF→LF（唯一 CRLF 文件）。
- **wb_data 最小改动**：`Registry` 增 `#[serde(default)] pub auras: Vec<String>`（+`validate_registry` `check_list` + `hash::canonical_registry` + `tests/registry_auras.rs` 4 用例）；未改 `Social`/`CreatureDef`/任何既有校验语义。

### 9.3 wb_data 真实解析验证

- 本分支内容仍为 `Social` 小数（e691d3c 基线形态）：`wb_data` 直接加载报 `E-PARSE-CREATURE ×101`（social 小数 vs `i32`，修复前既有；由 `content-batch2-fix` 以 Q12 整数落盘修复）+ `E-PARSE-CONTENT ×1`（`recipes.ron:9` 基线既有）。
- 将 `Social` 三字段按 `round(x*4096)` 转整数（临时副本）后：**物种解析 101/101**（batch1 41 + batch2 60；`concrete=163`）、规则 104、群系 26、神力 52、商品 16；`errors=1`（仅 `recipes.ron:9`）；警告 `W-LINT-HP×2`（lich/balrog 既有）+ `W-RULE-CONST×8` + `W-RULE-NO-SUBJECT-TAG×27` + `W-UNKNOWN-FILE×7`——**无新增错误/警告**。
- 门禁（`CARGO_TARGET_DIR=E:\rust\target-contentfix`）：`cargo fmt --all --check` OK；`cargo clippy --workspace --all-targets --locked -- -D warnings` OK；`cargo test --workspace --locked` exit 0（45 suites / 992 passed / 0 failed）；作者侧 `check_ron_balance.mjs` OK、`check_batch2.mjs` OK（`check_content.mjs` 为本分支旧版 batch1-only，留给合并后的动态版）。

### 9.4 剩余 3 条 warn（未修原因）

| 断言 | 原因 | 处置建议 |
|---|---|---|
| `global:registry.tags_used` | 孤儿 tag `frozen`（`biomes.ron` 冰群系）与 `optional_disabled`（`powers.ron` 的 nuclear）；原型只扫 creature/rule/goods/tame，不解析 biomes/powers | 原型把 biomes/powers tags 计入“已用”集合；不可从 registry 删除（wb_data E-TAG） |
| `global:relations.explicit_channel` | `CreatureDef` 无显式 `relations` 字段（20 章 §4.2 无载体） | 蓝图/schema 裁决：增设可选 `relations` 或 20 章明确 V1 全推导 |
| `global:foodweb.isolated_none` | 18 个非捕食链物种（`bee, unicorn, treant, fairy, skeleton, wraith, fire/water/earth/ice_elemental, mammoth, giant_ape, phoenix, 5 神祇/神使`）以 Mana/非动物资源为食或属性稀有/神性 | 20 章「tag 目标食物网」口径或 batch3 显式化；不宜硬造捕食边 |

### 9.5 跨任务注意（与 `content-batch2-fix` 合并时）

- `content-batch2-fix` 正把 `Social` 三字段改为 **Q12 原始整数**（0..=4096）并将 `check_content` 动态化。原 `loader.mjs` 不做 Q12 归一，合并后原型 `social.valid`（按 `[0,1]` 断言）会对 101 物种报 error——需主进程裁决：原型 `loader.mjs` 对 `>1` 三字段 `÷4096` 归一，或 `wb_data` `Social` 改用 `Q12`（内容保持小数）。
- 合并后建议：重跑 `recompute_prey_of.mjs` / `check_content.mjs` / `build_manifest.mjs`、`cargo test -p wb_data --test content_pack`（对端新增门禁，白名单与 §9.3 观测一致）；`check_content.mjs` 的 registry 字段列表补 `auras`、`_lineage`（`_lineage.ron` 101 / `manifest.counts.lineage=101`）期望改为 101/动态。

### 9.6 与 `content-batch2-fix` 合并后的实测（feat/content-fix-lab merge commit）

- `content-batch2-fix` 已提交 `feat/content-batch2@5ca7839`（Q12 整数 `social`、`prey_of` 全量反向、`recipes` 12 条 `RecipeDef`、`check_content` 动态计数、`content_pack.rs` 真实加载门禁）；本分支已合并并解决 7 处冲突（`sheep/fish/swallow` prey_of 超集、`eel` tags+`lod_class: Herd`、`clam` swim 0.05+Q12 social、`registry.ron` state_tables 并集 23 张 + 本分支 states/items/auras、`manifest.ron` 由 `build_manifest.mjs` 重生成 lineage=101）。
- 真实 `wb_data` 门禁：`cargo test -p wb_data --locked --test content_pack --test registry_auras` → **7 passed / 0 failed**（**物种解析 101/101、errors=0**；prey_of 反向一致 + 无环；`Registry.auras` 4 用例）。
- 作者侧：`check_ron_balance.mjs` OK、`check_batch2.mjs` OK、`check_content.mjs` **OK**（本分支补 `auras` 字段/引用校验与 lineage 期望 101）、`recompute_prey_of.mjs --check` OK（101 species / 142 edges / 0 mismatches / 0 cycles）。
- 原型（合并态）：`total=6867 pass=6763 fail=104 (error=101 warn=3)`。101 error 全部为 `creature:social.valid`（对端 Q12 整数 `social` vs 原型 `[0,1]` 断言）；其余 3 warn 与 §9.4 相同；关系/食物网统计与 §9.1 修复后一致（predation 142 / symbiosis 57 / parasitism 6 / conflicts 0 / dead rules 0 / isolated 18）。
- 结论：**数据修复本身（小数 Social 基线）83 → 3（error 0）**；合并后 `wb_data` 101/101 解析零错，但原型需对 `social` 三字段做 Q12 归一（或主进程裁决 `wb_data` `Social` 改 `Q12`），见 §9.5。

## 10. Q12 对齐复跑（prototype-creature-lab-q12，2026-12-17）

> 任务：`prototype-creature-lab-q12`。触发：`content-batch2-fix` 把 `content/creatures/**` 的 `Social` 三字段改为 **Q12 原始整数**（`round(x*4096)`，schema i32，0..=4096）；合并态（`feat/content-batch2@3652d11`，worktree `E:/新worldbox项目调查/game-worktrees/content-batch2`，只读）下原型旧断言 `social.* ∈ [0,1]` 对 101 物种报 `creature:social.valid` error。状态戳：`[原型实测·开发机]`（i7-12700H / 20T / 15.8 GiB / Win11 10.0.26100 / Node v24.11.1，单进程 V8，**有并发后台负载**；`[原型未迁移]`）。未改 game 仓/worktree 任何文件。
> 复跑命令：`cd prototype/creature-interaction-lab && node tools/run.mjs > out/run_log.txt`；`node tools/bench.mjs --label run1..3 --json results/runN.json > results/runN.txt` + `node tools/median.mjs > results/median.txt`；`node --test tests/*.test.mjs > results/tests.txt`。

### 10.1 断言前后对比

| 指标 | §9.6 合并态（修复前，Q12 整数 vs 旧断言） | §10 Q12 对齐复跑 | 更早 §3 基线（e691d3c） |
|---|---:|---:|---:|
| total / pass / fail | 6867 / 6763 / **104** | 6867 / 6864 / **3** | 6867 / 6784 / 83 |
| error / warn | **101 / 3** | **0 / 3** | 44 / 39 |
| `creature:social.valid` 失败 | 101（对 Q12 整数按小数 `[0,1]` 判） | **0** | 0（当时为小数） |
| `relations.conflicts` | 0 | **0** | 138（6 类） |
| 静态死规则 | 0 | **0** | 8 |
| 解析失败 | 0 | **0** | 0 |
| 内容根 | `content-fix-lab` 合并态单根 | `content-batch2` 合并态单根（`feat/content-batch2@3652d11`） | i6-content + content-batch2 双根 |
| 文件 / 字节 | 115 / 355,427 | 115 / 355,427 | 170 / 513,427 |
| `content_hash` | — | `2f617e454efbe109…` | `b46c4bfd42edc1f6…` |
| `checks_hash` | — | `e88abc20`（3 次 bench 一致） | `82fe60d6` |
| 捕食边 / 环 / 最大营养级 / 食物网孤立 | 142 / 0 / 4 / 18 | 142 / 0 / 4 / 18 | 131 / 0 / 4 / 28 |
| 关系稀疏（无序非中立） | 1971 / 5050（39.0%） | 1971 / 5050（39.0%） | 2304 / 5050（45.6%） |
| pairKinds | pred 142 · comp 559 · symb 57 · para 6 · fear 1304 · terr 59 · dom 48 | 同左 | pred 131 · comp 538 · symb 30 · para 0 · fear 1691 · terr 59 · dom 48 |

- 基线 104 fail − 101 `social.valid` = 3 warn，与 §9.4 完全相同；**目标 0 error 达成**，无伪造通过（未被抑制的失败如实留在 `out/creature_checks.json.summary.fails`）。
- 孤立点：`noPredator=63`、`noPrey=45`、`noHostile=0`、`completelyIsolated=0`、`noAnimalPrey=45`、`emptyDiet=0`；营养级分布 1:45 / 2:29 / 3:25 / 4:2；LOD0=13 ≤ 15。

### 10.2 原型改动（只动 `prototype/creature-interaction-lab/`）

- **`tools/lib/loader.mjs`**：
  - `social.{cohesion,separation,alignment}` 按 **Q12 原始整数**读取并保留为 `cohesion_q12/separation_q12/alignment_q12`，同时归一化 `cohesion/separation/alignment = raw / 4096.0`（`Q12_SCALE=4096`，`q12ToUnit` 导出）；`deer`: raw 1229/1843/819 → 0.300048828125/0.449951171875/0.199951171875。
  - 默认内容根：若 `content-batch2/content` 同时含 `creatures/batch1` 与 `creatures/batch2`（合并态完整包 101 物种），作为唯一 root；否则退回旧逻辑（i6-content 主根 + batch2 并入 + game/content + 样例）。**原因**：合并后 content-batch2 已含 101 个 Q12 物种，旧双根会让 i6-content 的 41 个旧小数 batch1 按 id 先占位，混出 99 error + 9 warn 的混合包（108 fail，已验证并弃用）。
- **`tools/lib/checks.mjs`**：新增导出 `evalSocial(so)`；`social.valid`（仍为 creature 50 条之一，kind 不变）断言改为：`group ∈ GroupKind`、`group_size lo≤hi`、三字段为 **整数 `raw∈[0,4096]`**（`value=raw/4096 ∈ [0,1]`；负数/越界/非整数/小数/NaN 均 error，reason 带 `raw=[] value=[]`）、`fear_range ≥ 0`。其余断言（rule/global/其它 creature 断言）未改。
- **`tests/`**：`content.test.mjs` 12→14（新增 social Q12 归一化与全量区间测试；冲突断言按合并态 0 冲突；根断言兼容合并态单根）；`checks.test.mjs` 6→7（新增 `evalSocial` 边界用例：0/4096 接受，-1/4097/4096.5/0.3/NaN/坏 group/group_size/fear_range 拒绝；死规则断言按合并态 0 条）；`outputs.test.mjs`/`ron.test.mjs` 不变。**35/35 通过**（约 8.9 s，`results/tests.txt`）。
- **`README.md`**：同步 Q12 字段单位/格式说明、内容根优先级、断言语义、结果/性能/测试/产物数字（§0/§2/§3/§4/§5/§6/§7/§8/§9/§10）。

### 10.3 残余 warn 清单（3 条，均为 global warn，非数据 error）

| # | 断言 | 原因 | 处置建议 |
|---|---|---|---|
| 1 | `global:registry.tags_used` | 孤儿 tag `frozen`（`biomes.ron` 冰群系）与 `optional_disabled`（`powers.ron` nuclear）；原型只扫 creature/rule/goods/tame | 原型计 biomes/powers tags 为“已用”；不可删 registry（wb_data E-TAG） |
| 2 | `global:relations.explicit_channel` | `CreatureDef` 无显式 `relations` 字段（20 章 §4.2 无载体，0 条显式行） | 蓝图/schema 裁决：增设可选 `relations` 或 20 章明确 V1 全推导 |
| 3 | `global:foodweb.isolated_none` | 18 个非捕食链物种（`bee, unicorn, treant, fairy, skeleton, wraith, fire/water/earth/ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother`）以 Mana/非动物资源为食或稀有/神性 | 20 章「tag 目标食物网」口径或 batch3 显式化；不硬造捕食边 |

### 10.4 性能变化（3 次中位，`results/median.{txt,json}`；同轮有并发后台负载）

| 指标 | §3 基线（170 文件） | §10（115 文件） | 说明 |
|---|---:|---:|---|
| load_parse_ms | 92.6 | 143.6 [143.6/174.2/122.6] | 文件少 32%（170→115）但并发负载更重，parse 偏高，勿跨轮对比 |
| index_build_ms | 13.9 | 24.9 [35.1/24.9/23.3] | 同上 |
| relations_synth_ms（N=101） | 14.4 | 24.4 [34.1/24.1/24.4] | 4.83 µs/无序对（原 2.86） |
| derive_single_pair_us | 1.24 | 2.08 [1.26/2.25/2.08] | 噪声主导 |
| rules_synth_us_per_query | 0.358 | 0.505 [0.505/0.539/0.478] | 候选 6.03/查询、命中 1.88 |
| → 500 events/tick | 0.179 ms | 0.252 ms | 仍低于 20 章 `[设计估算]` 0.35–0.7 ms/tick（口径不同，仅下界） |
| checks_ms（6867 条） | 29.2 | 49.1 [65.5/49.1/45.2] | 并发负载 + social Q12 额外整数/范围检查 |
| foodweb_ms | 6.8 | 9.0 [9.0/10.1/8.2] | 同上 |
| heap / rss | 54.8 / 188.1 MiB | **43.9 / 147.2 MiB** | 单根 115 文件（省去重复解析 41 物种+104 规则）内存下降 |
| wall_ms | 710 | 1224 [1224/1244/1016] | 并发负载 |

- 复测建议：空闲机重跑 `bench.mjs` 3 次以分离负载噪声；`load_parse` 更公平的口径是单根 115 文件与旧双根 170 文件文件数不同，不可当性能回归。
- 确定性：`content_hash=2f617e454efbe109f71247978933ea948d444b0c1be3875321ec3702986e6811`、`checks_hash=e88abc20` 3 次 bench 一致；`run.mjs` 两次输出逐字节一致（`outputs.test.mjs` 通过）。
- 交叉核对（与 §9.6 一致）：关系 142 捕食边 / 1971 无序非中立 / pairKinds pred 142 · comp 559 · symb 57 · para 6 · fear 1304 · terr 59 · dom 48；0 冲突、0 死规则、0 error。`out/` 产物同步刷新（`creature_checks.json` 6867 条、`relation_matrix.tsv` 106 行 × 102 列、`foodweb.md`、`relations.json`、`index_stats.json`、`summary.json`、`run_log.txt`）；`results/` 刷新 `run1..3.{txt,json}`、`median.{txt,json}`、`tests.txt`。
- 遗留/待验证：`sample-fallback` 的 `creatures.sample.ron` 仍为旧小数 social（仅路径回归，`social.valid` 会报 error，属预期；如需样例也归零可改样例为 Q12 或样例专用豁免）；`wb_data` Rust 侧对 Q12 边界的 golden 对拍未做（`[待验证]`）。
