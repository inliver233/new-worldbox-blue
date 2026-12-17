# 内容审校报告：`content-qa-abilities-effects`

> 审校角色：内容审校子进程（只读）｜审校日期：2026-12-18｜审校对象：`synthesis/blueprint/CONTENT_ABILITIES_EFFECTS.md`（v1.0，1048 行）、`CONTENT_ABILITIES_EFFECTS-SUMMARY.md`、`data/abilities_effects.sample.ron`（613 行 / 35,841 B，48 条）。
> 对照基准：`CONTENT_BESTIARY_EXPANDED.md`、`CONTENT_WORLD_LORE.md`、`CONTENT_BUILDINGS_ITEMS_TECH.md`、`data/{rules,creatures,lore,items_buildings_tech}.sample.ron`、草案 `20`（§3.2/§5.1/§8.4）、草案 `21`（§4.3/§4.4/41+E）、`ART_CONTENT_PIPELINE_PLAN.md`、`AUDIO_PLAN.md`；游戏仓 `E:\新worldbox项目调查\game`（main `crates/wb_data`：`dsl/atoms.rs`、`schema/{creature,content}.rs`、`validate.rs`、`load.rs`、`q12.rs`、`data/registry.ron`；`crates/wb_headless/src/{cli,bench}.rs`；`crates/wb_render/src/audio/table.rs`）与内容包分支 worktree `game-worktrees/content-batch2/content/`（`feat/content-batch2` @ `e691d3c`，含 101 物种 / 96 规则 / 14 lore / 12 建筑 / 12 职业 / registry；`game-worktrees/i6-content/content/` 为同源基线）。
> 说明：`game/` main 分支当前**没有** `content/` 目录；内容包在 `feat/content-batch2` / `feat/i6-content` worktree 中，本报告以 `content-batch2`（最新、含 batch2 60 物种）为主，`i6-content` 复核结果一致。全程只读；临时校验脚本与 Rust 探针建在仓库外 `E:\新worldbox项目调查\_tmp_qa_ae\`，审校结束已删除。

---

## 0. 一句话结论

**评分 6/10，结论：需修后通过（P0 3 / P1 8 / P2 13）。** 交付文档结构完整、计数自洽（88/72/24/12、8 类/6 族/A46·P4·R11·U11 全部脚本复核通过）、对蓝图样例的 50/50 状态引用与 2/2 能力引用**属实**、RON 括号配平属实；但**核心问题在 schema 对齐**：样例与全表使用草案 20 方言（`Damage("fire", 2)`、`Damage("fire", Dice(...))`、`Heal("hp", N)`、2 参 `If`、`Event(...)` 条件、`Log("status", ...)`、`Spread("plague"/"fertility"/"purify")`、单参 `HasTag`、`Nearest(Tag(...), r)`、`EventArg(...) == ...`），与已实现的 `wb_data::dsl::atoms` 不兼容——用真实 `ron 0.12.3 + wb_data` 类型实测：**样例 48 条仅 23 条可解析、25 条失败**（状态 11/24、能力 6/16、法术 2/4、疾病 4/4）；对实际游戏内容包 `content-batch2` 扫描，**3 个被引用状态 id（`enraged`/`frenzied`/`soothed`）未覆盖**，且 registry 命名漂移（`trampled`/`surprised`/`marked`）；大量新标签/意图/状态/事件/物品/物种未登记到权威 `registry.ron`。另有 2 处语义缺陷（`cleanse` 只清自身、`phoenix_rebirth` 缺 `SetFlag("reborn_once")`）、8 条能力违反自身 AB-V03 半径上限、DoT/HoT 数值与 HP 量级失配等。

---

## 1. 审校方法与证据链

| 手段 | 做法 | 结果 |
|---|---|---|
| 表格解析脚本（Node） | 解析 §3.1–§3.8、§3.9、§4.5、§6.3、§7.3 表格，统计唯一 id、类别/类型分布、来源（引用/新增）、动画列、id 正则、跨表撞名 | §3=88（50+38）、§3.9=50、§4.5=72（A46/P4/R11/U11，6 族各 12）、§6.3=24（12+12）、§7.3=12；重复 0；正则全过；仅 `trample` 跨表撞名 |
| 引用扫描脚本（Node） | 对 `blueprint/data/*.sample.ron`、`content-batch2/content/**/*.ron`、`i6-content/content/**/*.ron`、`wb_data/data/**/*.ron` 用 `HasEffect/HasEffectOf/ApplyEffect/ApplyEffectTo/RemoveEffect/RemoveEffectFrom` + `"ability:*"` 正则提取 | blueprint 样例：**50 个状态 id + 2 个能力事件，全部命中 §3/§4（0 缺失）**；content-batch2：33 个 id、30 命中、**3 缺失（`enraged`/`frenzied`/`soothed`）**；i6-content 同（32 个、3 缺失）；wb_data 原型数据 24 个（含 1 个非法样例 `bleedingg`，位于 invalid 夹具） |
| 外部 id 引用扫描（Node） | 对全文提取 `Tag/InBiome/Weather/SetState/PushIntent/AddTrait/Spawn/Log/Spread/Job/Building/Vector/Items`，与 `content-batch2/content/registry.ron` 及 `wb_data/data/registry.ron` 比对 | 见 §4.4、P0-3 |
| **真实 RON 解析（Rust 探针）** | 在仓库外建临时 crate（依赖 `wb_data` path + `ron = "=0.12.3"` + `serde = "=1.0.230"`，`--offline`），用 `wb_data::load::ron_options()`（`IMPLICIT_SOME`）+ **真实的 `wb_data::dsl::{Effect, Condition}`、`DmgType`、`Dice`、`Q12`**，按文档 §2.1/§4.1/§6.1/§7.1 字段表写镜像结构逐条解析样例 48 条 | **23 ok / 25 fail**：StatusEffectDef 11/24、AbilityDef 6/16、SpellDef 2/4、DiseaseDef 4/4（失败原因全部是原子方言，见 §3.2/§3.3） |
| 配平与结构检查 | 复跑 `content/tools/check_ron_balance.mjs synthesis/blueprint/data` | `6 files, 393514 bytes, 0 failed -> OK`（与文档 §8.5 声称一致） |
| 样例 vs 表格比对 | 逐条比对 24 条样例状态的 `category/zh/stacking/max_stacks/duration_ticks` 与 §3 表；16 能力与 §4.5 表的 `kind/cooldown/animation`；4 法术与 §6.3 | 状态：`torpor`、`smitten` 类别不一致；能力：`holy_aura` 冷却不一致；其余一致 |
| 上游一致性 | 对照 `rules.sample.ron`（96 条）、`creatures.sample.ron`（62 条）、`lore.sample.ron`（12 条 BlessingDef）、草案 20/21、`ART_CONTENT_PIPELINE_PLAN.md`、`AUDIO_PLAN.md`、`wb_render/src/audio/table.rs` | 规则引用/数值/`red_fever` 原值/12 条 BlessingDef 均属实；13 个 sfx cue 在 `AUDIO_PLAN.md` 与游戏音频表均存在；动画帧号与 ART 表冲突 |
| 数值平衡抽检 | 对照 `content-batch2` 生物 HP/攻击（deer hp 65、person hp 80、dragon hp 2600；`Dice(1,8,2)`/20t、`Dice(2,6,4)`/12t、`Dice(1,8,4)`/16t） | DoT/HoT 每 tick 数值高 1–2 个量级，见 §4.6 |

---

## 2. 覆盖核对

### 2.1 声称的 50/50 与 2/2：**属实（仅对蓝图样例）**

- `blueprint/data/{rules,creatures,lore,items_buildings_tech,onboarding}.sample.ron` 共引用 **50 个唯一状态 id**（含仅 `RemoveEffectFrom` 的 `parasites`），与 §3.9（50 行）、§8.1 逐 id 映射（50 个）三者集合完全一致（脚本 diff 为空）；§3.1–§3.8 的「引用」行 = 50、「新增」行 = 38，合计 88，与 §8.1「新增 38」清单一致。
- `Event("ability:fire_breath")`（R-18，`rules.sample.ron:107`）、`Event("ability:cleanse")`（R-44，`rules.sample.ron:237`）在 §4.5.1/§4.5.3 存在，事件名与 `AbilityDef.id` 映射正确（id 不带冒号）。
- `creatures.sample.ron` 的 7 处 `AttackDef.effects`（`poisoned`×2、`plagued`×1、`burning`×3、`chilled`×1）均在 §3，与 §5.2 描述一致。
- `rules.sample.ron` 计数 96（`RuleDef(id: "R-…")` 96 条）、`creatures.sample.ron` 62、`lore.sample.ron` 12 条 `BlessingDef`（§5.3 所列 12 名逐一核对一致）。

### 2.2 游戏内容包（`content-batch2` / `i6-content`）实测：**3 个被引用 id 未覆盖 + 命名漂移**

| 项 | 文档声称/表内 | 游戏内容包实测 | 判定 |
|---|---|---|---|
| 被引用状态 id | 「已引用 50 个 100% 覆盖」 | `content-batch2/content/**` 引用 **33 个**唯一 id；**30 个在 §3，3 个缺失：`enraged`、`frenzied`、`soothed`** | **P0-2** |
| 缺失 id 证据 | — | `rules/70_myth_undead.ron:83-84` `Not(HasEffect("enraged"))`/`ApplyEffect("enraged", 1.0, 300)`；`:143` `Not(HasEffect("enraged"))`；`rules/40_tame_labor.ron:60` `ApplyEffect("frenzied", 0.6, 20)`；`rules/50_disease_symbiosis.ron:156` `ApplyEffectTo(Other, "soothed", 0.5, 60)`、`:168` `ApplyEffectTo(Other, "soothed", 0.3, 60)`；`rules/80_culture_combat.ron:36` `ApplyEffect("soothed", 0.5, 60)`；`creatures/batch2/27_water_elemental.ron:16` `AttackDef.effects: [ApplyEffect("soothed", 0.4, 30)]` | 语义上对应文档的 `berserk`/`agitated`?/`calm` 等，但 id 不同 → 引用断裂 |
| `registry.status_effects`（39 个）vs §3（88 个） | 未提 registry | registry 中 **6 个不在 §3**：`trampled`、`soothed`、`marked`、`enraged`、`surprised`、`frenzied`；§3 中 **55 个不在 registry**（含 `trample`、`surprise`、`chilled`、`blinded`、`corroded`、`corrupted`、`torpor`、`smitten` 等） | **P0-2**；`wb_data` 校验 `ctx.status` 查 `registry.status_effects`，未登记即 `E-REF-STATUS`（`validate.rs:515-526`） |
| 命名漂移 | 状态 `trample` / `surprise` | registry 为 `trampled` / `surprised`；`rules.sample.ron` R-36 用 `trample`、R-49 用 `surprise`；`content-batch2` 规则不引用这两个（只在 registry 登记） | 大小写/词形不一致 → 引用不到 |
| `ability:*` 事件 | 2/2 | `content-batch2` 仅 2 个：`ability:fire_breath`（`rules/70_myth_undead.ron:22`）、`ability:cleanse`（`rules/50_disease_symbiosis.ron:82`），均在 §4 | 通过 |
| 能力/法术/疾病引用 | — | `content-batch2` 尚无 `AbilityDef`/`SpellDef`/`DiseaseDef` 数据（未落盘），无法核对；`wb_data` 亦无对应类型 | 见 §3.1 |

### 2.3 表内计数与分布（脚本复核，全部与文档声称一致）

- §3 唯一 id **88** = 50 引用 + 38 新增；8 类：Physical 16（11+5）、Mental 15（11+4）、Disease 10（4+6）、Elemental 13（8+5）、Blessing 8（3+5）、Curse 9（5+4）、Environment 9（4+5）、Social 8（4+4）。
- §4.5 唯一 id **72**，6 族各 12；类型 A 46 / P 4 / R 11 / U 11；动画列 72/72 合规（`cast@2` 31、`hit@2` 17、`projectile@0` 1、`none` 23）；冷却 0–600，无 >4000。
- §6.3 唯一 id **24**（Spell 12 + Ritual 12；Light 2/Life 2/Death 2/Fire 1/Frost 1/Storm 1/Nature 2/Harvest 1）；Ritual 全部 `Building(...)`、`cast_time ≥ 100`、`Items(...)`；范围/半径/`cast_time`/`cooldown` 均在自定限内。
- §7.3 唯一 id **12**；`lethality/infectivity/distant/speed/limit/immunity` 全部在自定区间；`incubation < course_ticks`；症状起始 tick 严格递增且 `< course_ticks`；`symptoms` 引用的 14 个状态 id 全部在 §3；`Caravan` 通道均 `distant_infectivity > 0`。
- id 正则：88/72/24/12 全部满足 `^[a-z][a-z0-9_]{1,31}$`（法术 `{1,39}`）；最长状态 id `smoldering_light` **16** 字符（文档 §8.3 写 15，见 P2-10）。
- 跨表撞名：**仅 `trample`**（状态 `trample` 与能力 `trample` 同名，见 P1-3）。

---

## 3. Schema 对齐（与 `wb_data` 实现）

### 3.1 `wb_data` 现状（只读核对）

- **没有** `StatusEffectDef`/`AbilityDef`/`SpellDef`/`DiseaseDef`/`SpreadDef` 类型（`crates/wb_data/src/schema/` 仅 `content.rs`/`creature.rs`/`rule.rs`；全仓 grep 无命中）。交付文档是**新 schema 提案**，尚未进入 Rust 类型。
- 规则 DSL 单一真源：`crates/wb_data/src/dsl/atoms.rs` —— `Effect::Damage(DmgType, i32)`、`Effect::DamageDice(DmgType, Dice)`、`Effect::Heal(Role, i32)`、`Effect::If(Box<Condition>, Box<Effect>, Box<Effect>)`、`Effect::Spread(String, u8, Q12)`、`Effect::Log(String, String)`、`Condition::HasTag(Role, String)`、`Selector::Nearest(String, u8)`、`Condition::EventArgEq(String, String)`；**`Condition` 无 `Event(...)` 变体**（只有 `EventArg`/`EventArgEq`）。
- 校验器（`validate.rs`）：`Effect::Log` 作用域仅 `rule|myth|event|disease|faith`（`:2581-2590`）；`Effect::Spread` 通道仅 `fire|disease|culture|corruption`（`:2554-2560`）；`Effect::Heal` 量 0..=2000（`:2393-2404`）；`ctx.status/tag/intent/state` 均查 `registry.ron` 权威表（`:473-700`）。
- `DmgType` 为 10 变体（`Bash/Pierce/Cut/Fire/Ice/Poison/Magic/Holy/Lightning/Water`，`creature.rs:161-216`，无 `rename_all`，RON 须写 `Fire` 等枚举标识符）；`registry.damage_types` 亦 10 项。`Myth.immune: Vec<DmgType>`（`creature.rs:637`）。
- `Q12` 反序列化对**整数字面量按倍数 ×4096**（`q12.rs:99-104`：`2` → `8192`；作者层写小数）。现有 `CreatureDef`/`GoodDef` 的本地化字段是 `loc: Option<String>`（如 `creature.deer`、`item.grain`），无 `name_zh/name_en`。

### 3.2 样例 RON 真实解析结果（Rust 探针，`ron_options()` + 真实 `wb_data` 原子类型）

| 类别 | 通过 | 失败 | 失败原因（逐条） |
|---|---:|---:|---|
| StatusEffectDef | 11 / 24 | **13** | `stunned`（`Event("damaged")` 非 Condition）；`burning`/`chilled`/`poisoned`/`plagued`/`bleeding`/`freezing`（`Damage("…", n)` 字符串伤害类型）；`blessed`/`torpor`（`Heal("hp", 1)`）；`blighted`（`If(Chance, Damage("poison", 1))`）；`stealthed`（`Event("damaged")`、`Event("attack")`）；`corrupted`（2 参 `If`）；`carrier_plague`（`remove_conditions: [Cleanse]`，`Cleanse` 不是 Condition） |
| AbilityDef | 6 / 16 | **10** | `fire_breath`/`frost_breath`/`acid_breath`/`charge`/`pounce`/`constrict`（`Damage("…", Dice(...))`）；`cleanse`/`regeneration`/`phoenix_rebirth`（`Heal("hp", N)`）；`holy_aura`（`Damage("holy", 2)`） |
| SpellDef | 2 / 4 | **2** | `spell_healing_light`（`Heal("hp", 30)`）；`spell_blight`（`Damage("poison", Dice(2, 6, 2))`） |
| DiseaseDef | 4 / 4 | 0 | 解析通过（`on_recover: [AddTrait("immune_plague")]`、`Log("disease", …)`、`symptoms` 元组均合法） |

> 探针仅按文档 §2.1/§4.1/§6.1/§7.1 字段表构造镜像结构，原子/枚举/数值类型全部复用 `wb_data` 真实类型；失败点均为**原子写法**，不是镜像字段差异。即使把原子修好，`Log("status", …)`（5 处）与 `Spread("plague"/"fertility"/"purify", …)`（3 处）会在 `validate()` 被拒（`E-RANGE`）。

### 3.3 不兼容原子清单（最小修法）

| 文档/样例写法（出现处） | `wb_data` 合法写法 | 说明 |
|---|---|---|
| `Damage("fire", 2)` 等（§2.5、§3 全表、样例 15 处） | `Damage(Fire, 2)`（`DmgType` 枚举标识符） | 字符串 `"fire"` → `Expected identifier` |
| `Damage("fire", Dice(6,8,10))`（§4.5.1–§4.5.3、§6.3、样例 7 处） | `DamageDice(Fire, Dice(6,8,10))` | `Damage` 第二参是 `i32`，骰子走 `DamageDice` |
| `Heal("hp", 30)` 等（§2.5、§4.5、§6.3、样例 6 处） | `Heal(Self, 30)` / `Heal(Other, 30)`（`Role`） | `Heal(Role, i32)`，无 `"hp"` 目标；`Heal("hp", 9999)` 还超 `validate` 0..=2000 |
| `If(Chance(0.25), X)`（2 参，§2.5、§3、§4.5、样例 5 处） | `If(Chance(0.25), X, NoOp)` | `Effect::If` 必须 3 参 |
| `remove_conditions: [Event("damaged")]` 等（13 条状态；§2.1/§2.6 SE-V07/§3 全表/样例 5 行） | 无对应 `Condition` 变体：需新增 `Condition::Event(String)`（并登记事件）或改为事件驱动字段 | `Condition` 无 `Event`；涉及 `damaged`/`healed`/`attack`/`cleaned`/`freed`/`damaged_fire`/`dug_out`/`swarm_dispersed`/`doom_averted`/`left_settlement` |
| `remove_conditions: [Cleanse]`（`carrier_plague`，§3.3、样例 L304） | 删除；保留 `dispel_by: [Cleanse]` | `Cleanse` 是 `DispelTag` 不是 `Condition` |
| `Log("status", "status.burning.apply")`（§2.5、§3、样例 5 处） | `Log("rule"\|"myth"\|"event"\|"disease"\|"faith", "ns.key")` | `validate.rs:2581-2590` 拒绝 `status` |
| `Spread("plague", 1, 1.0)` / `Spread("fertility", 2, 0.3)` / `Spread("purify", 3, 0.5)`（§3.3、§3.5、§4.5.3、样例 3 处） | `Spread("disease"\|"fire"\|"culture"\|"corruption", …)` 或扩展 `validate` 白名单并登记通道 | `validate.rs:2554-2560` 拒绝；另注 `check_content.mjs:750` 白名单是 `rumor` 而非 `corruption`（游戏侧自身不一致） |
| `Not(HasTag("immune_plague"))`（§7.2 七条 `SpreadDef` 样例） | `Not(Tag("immune_plague"))` 或 `Not(HasTag(Self, "immune_plague"))` | `Condition::HasTag(Role, String)` 需 2 参 |
| `Exists(Nearest(Tag("egg"), 6), True)`（§4.5.6 `nest_guard` L529） | `Exists(Nearest("egg", 6))` | `Selector::Nearest(String, u8)` 首参是 tag 字符串 |
| `EventArg("food") == "carrion"`（§4.5.4 `carrion_feast` L499、§5.1 R-42 转述） | `EventArgEq("food", "carrion")` | 闭合枚举写法；草稿 EBNF 的 `==` 不是合法 RON |
| `triggers: [Contact, Attack("bite")]`（§7.2 `SpreadDef` 样例） | `Trigger` 枚举无 `Attack`；`SpreadDef` 类型尚未在 `wb_data` 落地，需连同 `Trigger` 扩展一起定义 | 设计层需明确新增 `Trigger::Attack(String)` 或改用 `Event("attack")` |
| `Modifier(stat: StatId, op: Op, value: i32)`（§2.3 L118）vs 样例 `Mod(stat: "morale_add", op: Add, value: -10)` | 统一类型名与变体名；`stat` 若为闭集枚举则样例须写枚举标识符，若是字符串则改为 `String` 并在校验器查词表 | 否则 `Mod(...)` 不能反序列化到 `struct Modifier` |

### 3.4 字段/命名约定差异（P1-1）

- `name_zh`/`name_en`/`loc_key`：现有 `wb_data` 内容类型统一用 `loc: Option<String>`（如 `CreatureDef.loc`、`GoodDef.loc`、`PowerDef.loc`），中文/英文在本地化表。建议改为 `loc: Option<String>`（`status.<id>`），或在 schema 里显式声明为新增字段并同步 `load.rs`/`hash.rs`。
- `Modifier.value` 语义：文档规定 `value: i32` 且 `Mul` 写原始 Q12 整数（`5120` = 1.25×，§2.3 L118/L124-132、样例 24 条）。若实现者按 `wb_data` 惯例把字段类型定为 `Q12`，`5120` 会被 `Q12::deserialize` 当成 **5120.0×**（`q12.rs:99-104` 整数 ×4096，不会报错但语义错乱）；这是与 batch2 同类的「整数 vs 小数」陷阱。最小修法：二选一并写死——(a) 字段保持 `i32`（raw bits）并在类型注释 + SE-V04 注明；或 (b) 字段用 `Q12`，样例与表格改为小数 `1.25`。
- `hunger_rate` vs `hunger_rate_mul`：样例 `sated` 用 `Mod(stat: "hunger_rate", op: Set, value: 0)`（L32），SE-V04 写 `Set 仅允许 speed_mul/hunger_rate/thirst_rate`，但 §2.3 闭集表只有 `hunger_rate_mul`/`thirst_rate_mul`（L129）——词表自相矛盾。
- `Stunned`/`torpor` 的 `speed_mul`：表 §3.1/§3.7 写 `Set 0`，样例写 `op: Mul, value: 0`（L79/L279）；SE-V06 说 `Set` 仅用于 `speed_mul=0` 类，样例却用 `Mul 0`。
- `icon_id` 默认 `icon_spell_<id>`（§6.1 L635、SP-V01 L689）：对 `spell_healing_light` 会生成 `icon_spell_spell_healing_light`（双前缀），建议改为 `icon_spell_<去掉 spell_ 前缀的 verb>` 或 `icon_<id>`。
- `Cost` 枚举：§4.1 有 `Energy(u16)`，§6.1 没有 `Energy`（仅 `Mana|Stamina|Hp|Items`），两表不一致。
- `Heal("hp", 9999)`：超 `validate.rs:2393` 的 0..=2000 上限；建议改为 `Heal(Self, 2000)` + 一次性 `Heal` 语义或专用 `Revive` 原子。

### 3.5 配平与结构（通过）

- 复跑 `check_ron_balance.mjs`：`0 failed`；样例 24/16/4/4 = 48 条；顶层 `id:` 52 个（48 条目 + 4 `PlagueStrain.id`）；`icon_id` 28 个（24 状态 + 4 疾病）命名全部匹配 `^icon_(status|plague)_[a-z0-9_]+$`。
- 13 个 sfx cue（`cr_dragon_roar_generic`/`cr_large_call`/`cr_medium_call`/`cr_small_call`/`cr_small_hurt`/`cr_medium_hurt`/`cr_swarm_buzz`/`cr_bird_call`/`cr_slime`/`hum_cheer`/`pwr_heal`/`pwr_bless`/`pwr_curse`）在 `AUDIO_PLAN.md` **全部存在**，且全部存在于游戏 `crates/wb_render/src/audio/table.rs`；前缀均属 `cr_/hum_/pwr_`。
- 疾病 `red_fever` 的 `strain` 与草案 21 §4.3（`21-天气灾害与神话神力.md:846`）逐字段一致（500/400/200/80/4800/800/`icon_plague_red_fever`）；`lethality_permille == lethality`、`immunity_ticks` 一致、`course_ticks == limit_ticks` 全部成立。

---

## 4. 一致性

### 4.1 样例 vs 表格（P2-1、P2-2）

| id | 样例 | §3/§4 表 | 行号 |
|---|---|---|---|
| `torpor` | `category: Physical` | §3.7 环境类 Environment | 样例 L277；文档 L305 |
| `smitten` | `category: Mental` | §3.6 诅咒类 Curse | 样例 L288；文档 L293 |
| `holy_aura` | `cooldown: 0` | 冷却 20 | 样例 L440；文档 L474 |

其余 22 条样例状态的 `category/zh/stacking/max_stacks/duration_ticks` 与表一致；其余 15 条样例能力的 `kind/cooldown/animation` 与表一致；4 条法术 `school/caster/cost/cast_time/range` 与表一致。

### 4.2 校验规则 vs 表数据自相矛盾（P1-2）

| 规则 | 文本 | 反例 |
|---|---|---|
| AB-V03（L545） | `Circle/Aura.radius ∈ [1, 6]` | 8 条能力超限：`alpha_call` Aura 20（L496）、`alarm_cry` Aura 12（L497）、`dragon_fear_aura` Aura 12（L480）、`pack_howl` Aura 10（L495）、`swarm_mind` Aura 8（L498）、`stampede_run` Aura 10（L531）、`migration_call` Aura 10（L535）、`lich_summon` Circle 8（L484） |
| AB-V09（L551） | `Spawn/Summon count ≤ 4` | `phoenix_rebirth` `Spawn("fire_burst", 5, 2)`（L477；样例 L464） |
| DI-V06（L860） | 症状 `category ∈ {Disease, Physical, Mental}` | `marsh_ague` 症状含 `chilled`（Elemental，L822）、`frost_ague` 含 `chilled`（L825）；文档 O-AE-05（L1010）自认需白名单但 DI-V06 文本未改 |
| SE-V04（L184） | `Set` 仅允许 `speed_mul/hunger_rate/thirst_rate` | §2.3 词表无 `hunger_rate`/`thirst_rate`（只有 `*_mul`，L129） |
| §1.3 边界表（L50） | 越界判定 `radius > 4` 拒绝 | SP-V05（L693）法术 `Circle/Aura.radius ≤ 3`、仪式 `≤ 4`，两处口径不同 |
| SE-V06（L186） | `Set` 仅用于 `speed_mul=0` 类 | 样例 `stunned`/`torpor` 用 `Mul 0`（L79/L279），与表 §3.1/§3.7 写 `Set 0` 不一致 |

### 4.3 语义/逻辑缺陷（P1-3）

1. **`cleanse` 只净化施法者自身**：§4.5.3（L473）与样例 L326-334 为 `kind: Active, target: Ally, shape: Aura(radius: 3)`，但 `effects` 是 `RemoveEffect("plagued")…`；`wb_data::Effect::RemoveEffect(String)` 语义为「移除主体状态」（文档 §2.4 也自述「移除主体状态」），对 Aura 内的盟友无效。应为 `ForEach(Allies(3), RemoveEffectFrom(Other, "plagued"))` 等，或改 `target: Self` 并调整描述。
2. **`phoenix_rebirth` 缺 `SetFlag("reborn_once")`**：§4.5.3（L477）与样例 L461-468 的条件是 `Not(HasFlag("reborn_once"))`，但 `effects` 无 `SetFlag("reborn_once")`；对应规则 R-75（`rules.sample.ron:392-395`）`then` 首项就是 `SetFlag("reborn_once")`。若以能力替代 R-75 会无限复活（且 `Heal("hp", 9999)` 已超上限）。
3. **`trample` 同名冲突且语义相反**：状态 `trample`（§3.1 L211）语义为「施加给冲锋方自身，表示冲锋硬直」；能力 `trample`（§4.5.2 L459）却是 `ApplyEffectTo(Other, "trample", 0.8, 20)`（施加给被践踏目标）。建议能力改名 `stomp`（并 `Event("ability:stomp")`），或拆出 `trampled` 状态（与 content-batch2 registry 的 `trampled` 对齐）。
4. `sample` `sated` `conflicts_with: ["starving"]`（L35）：`starving` 不在 88 表（SE-V08 违例）；`sample` `carrier_plague` 的 `remove_conditions: [Cleanse]` 同时见 P0-1。

### 4.4 引用断裂（P1-4 / P0-3）

| 类别 | 文档引用 | 实际情况 |
|---|---|---|
| 法术施法者 Job | `fire_mage`、`frost_mage`、`storm_mage`、`druid`（L659-664） | 在 `CONTENT_BUILDINGS_ITEMS_TECH.md` 职业表、草案、`content-batch2/content/jobs.ron`（12 职业）中**均不存在**；`healer`（L655-656）存在于 `CONTENT_BUILDINGS_ITEMS_TECH.md:1262` 但不在 `content-batch2` jobs.ron |
| 法术施法者 Creature | `necromancer`（L657）、`witch`（L658） | 不在 `creatures.sample.ron`、bestiary、`content-batch2`（101 物种）中 |
| 仪式建筑 | `sun_altar`、`tide_shrine`、`grove_shrine`、`dragon_shrine`、`stone_ring`、`deep_pit`、`cemetery`、`rift_stone`（L670-681） | 在 `CONTENT_BUILDINGS_ITEMS_TECH.md:662-676` 总表存在；**不在** `content-batch2/content/buildings.ron`（仅 12 建筑：campfire/house_small/granary/forge/mill/bakery/sawmill/farm_plot/stone_wall/academy/hearth_shrine/dock） |
| 疾病媒介 `Vector(...)` | `mosquito`、`fly`、`flea`（L817-826） | 三者在 creatures.sample / bestiary / content-batch2 均不存在（bestiary 无蚊/蝇/蚤；无 `vector` tag 的物种） |
| 物品 `Items` | `log`、`ingot_iron`、`potion_heal`、`herb_antidote`（L656/670/674/676/681） | 存在于 `items_buildings_tech.sample.ron`（`herb_antidote` 仅在大表 `CONTENT_BUILDINGS_ITEMS_TECH.md:265`）；**不在** `content-batch2` `registry.items`/`goods.ron`（对应 id 为 `wood`、`ingot`，无 `potion_*`） |
| `Spawn` 物种 | `fire_burst`（L477、样例 L464；R-75 同）、`slime`（L527）、`steam_cloud`（L263，来自 R-23） | `fire_burst` 在任何物种表都不存在（疑似 VFX 占位）；`slime` 在 `creatures.sample.ron` 有、`content-batch2` 无；`steam_cloud` 仅 `wb_data` 原型有 |
| 新标签（P0-3） | `Tag("vector")`、`Tag("cold_immune")`、`Tag("construct")`、`Tag("mimic")`、`Tag("engineer")`、`Tag("standard_bearer")`、`Tag("egg")`、`Tag("enemy")`、`Tag("vessel")`、`Tag("beast")`、`Tag("pack_animal")`、`Tag("corrupted")`、`Tag("war_beast")`（实为 trait）、`Tag("spider")`/`Tag("constrictor")`/`Tag("witch")`/`Tag("qilin")`/`Tag("unicorn")`/`Tag("rebirth")`/`Tag("ambush")` | 不在 `content-batch2/content/registry.ron` tags（也不在 `wb_data/data/registry.ron`）；`Tag("enemy")`/`Tag("vessel")` 实为 `targets` 概念 |
| 新意图（P0-3） | `PushIntent("stunned"…)`、`"staggered"`、`"immobilized"`、`"track"` | 不在 `registry.intents` |
| 新状态（P0-3） | `SetState("hibernate")`、`"burrowed"`、`"disguised"` | 不在 `registry.states`（content-batch2 有 `dormant` 等 15 个） |
| 新事件（P0-3） | `effect_conflict`、`cleaned`、`freed`、`healed`、`damaged_fire`、`dug_out`、`doom_averted`、`left_settlement`、`swarm_dispersed`、`would_die`、`cough` | 不在 `content-batch2` `registry.events`（`would_die`/`cough` 仅草案/`wb_data` 原型出现） |
| 天气 id（P2-7） | `Weather("rainstorm")`、`Weather("storm")` | 在 `wb_data/data/registry.ron` weather 有；在 `content-batch2` 13 天气表（`clear/cloudy/overcast/fog/rain/snow/blizzard/thunderstorm/gale/drought/coldwave/heatwave/sandstorm`）**无**（`rainstorm`/`storm` 应对应 `thunderstorm`/`gale`） |
| 注册表联动（P0-3） | 文档 §9.3「最小改动路径」（L1023-1028）只提 `data/status_effects.ron`、`icon_registry.ron`，**未提 `registry.ron`** | `wb_data` 校验所有 `HasEffect/ApplyEffect*/RemoveEffect*`、`Tag`、`PushIntent`、`SetState`、`Event` 都要在 `registry.ron` 登记（`validate.rs:473-700`），否则 `E-REF-STATUS/TAG/INTENT/STATE` |

### 4.5 与 wb_data / 上游文档口径（P2-5、P2-7）

- **8 通道 vs 10 通道**：§1.1（L27）与 §2.1（L97）写「8 通道 `bash/pierce/cut/fire/ice/poison/magic/holy`」，但 `wb_data::DmgType` 有 10 变体（含 `Lightning`、`Water`），`registry.damage_types` 亦 10 项。§3.4 `electrified`（L268）同一行先写 `Damage("lightning", 2)` 又写「走 `magic` 通道：`Damage("magic", 2)`」，自相矛盾。
- **AB-V07 `myth.immune[]`**（L549）：实现为 `Vec<DmgType>`（`creature.rs:637`），不是 `fear`/`burning` 等状态标签；草案 20 的 `immune: ["fire","burning","fear"]` 与实现不同。AB-V07 需按实现改为「`myth.immune` 为伤害通道（`DmgType`），状态免疫用 `CreatureDef.tags`（`fire_immune`/`immune_plague`/`undead`/`holy`）」。
- **`plagued` 引用概率**（L244）：写「R-11/R-39/R-40/R-43 施加（0.15–0.8 概率）」，但 R-11 为 `1.0`（`rules.sample.ron:74`），范围应为 `0.15–1.0`（R-39 0.8、R-40 0.7、R-43 0.15）。
- `§5.1` 规则引用抽检 R-06/10/12/17/20/21/22/24/25/30/31/34/36/39/40/42/43/44/45/46/47/48/49/52/53/55/62/63/65/66/67/68/74/75/76/81/82/90/91/92/93/18 全部与 `rules.sample.ron` 一致（R-12 的 `HasEffect("wet") == false` 写法属样例既有方言）。

### 4.6 数值平衡（P1-6）

以 `content-batch2` 生物量级为参照：deer hp 65 / 攻击 `Dice(1,8,2)` 每 20 tick；person hp 80 / `Dice(1,8,4)` 每 16 tick；wolf hp? `Dice(2,6,4)` 每 12 tick；dragon hp 2600。

| 状态 | 文档数值 | 折算 | 问题 |
|---|---|---|---|
| `burning`（L259） | tick `Damage("fire", 2)`，40 tick，Stack 3 | 单层 80、满层 240 伤害；2 dps | 约 deer 攻击 dps（0.33）的 6 倍，4 秒烧死 deer |
| `bleeding`（L213） | tick `Damage("cut", 1)`，120 tick，Stack 5 | 单层 120、满层 600 | 可秒杀 person/deer |
| `poisoned`（L245） | tick `Damage("poison", 1)`，60 tick，Stack 5 | 单层 60、满层 300 | 同上；`creatures` 攻击自带 `ApplyEffect("poisoned", 0.35, 60)` |
| `plagued`（L244） | tick `Damage("poison", 1)`，600 tick | 600 伤害 | 远超聚落级 `lethality 500‰` 的设计口径 |
| `blessed`（L279） | tick `Heal("hp", 1)`，400 tick | 400 HP | person 满血 80，过量 5 倍；`holy_aura` 0.3 概率挂 80 tick 也回 80 HP |
| `rebirth_flame`（L277） | tick `Heal("hp", 2)` + `health_regen_per_40t +100`，120 tick | 240 + 300 = 540 HP | 同上 |
| `regrowing`（L278） | `health_regen_per_40t +80` + tick `Heal("hp", 1)`，40 tick | 80 + 40 = 120 HP | 同上 |
| `phoenix_rebirth`（L477） | `Heal("hp", 9999)` | — | 超 `validate` 2000 上限（P0-1 同项） |

建议：`tick_effect` 的 `Damage/Heal` 改为每 40 tick 或按 `max_hp` 百分比（如 `Damage("fire", 1)` 每 10 tick 或 1%/tick），或把 `tick_effect` 的 `Damage` 量纲定义为「‰ 最大生命」；`Heal("hp", 1)` 改为 `health_regen_per_40t` 或每 40 tick 结算。

---

## 5. 可玩性 / 画面 / 音频

- **图标**：88 状态 + 72 能力 + 24 法术 + 12 疾病均按规则派生 `icon_status_<id>` / `icon_ability_<id>` / `icon_spell_<id>` / `icon_plague_<id>`（§1.4 L58、§8.3 L931）；样例 28 个 `icon_id` 命名全合规。问题：`icon_spell_<id>` 双前缀（P2-6）；游戏仓尚无 `icon_registry.ron`（仅文档规范，非缺陷）。
- **动画**：72 条能力全部有 `animation_event`（`cast@2` 31 / `hit@2` 17 / `projectile@0` 1 / `none` 23），符合 `^(none|[a-z_]+@[0-9]+)$`。**但与 `ART_CONTENT_PIPELINE_PLAN.md` §2.2（L140）及草案 25（L550）/草案 10（L578）不一致**：施法/远程 4 帧动画的事件帧是 `(1,"cast"),(2,"projectile")`，而文档统一用 `cast@2` 与 `projectile@0`（`hit@2` 与 5 帧 `fight` 一致）。最小修法：改为 `cast@1`、`projectile@2`，或在 ART 表新增施法动画帧表并同步 ART-T13。
- **音频**：样例 16 能力 + 4 法术均有 `sfx_cue`，13 个 cue 在 `AUDIO_PLAN.md` 与游戏 `wb_render/src/audio/table.rs` 全部存在，前缀合规。缺口：72 条能力中 **56 条**在文档表格没有 `sfx_cue`/`conditions`/`lod_note` 列，仅在 §4.5 导语写「见样例文件与同构展开」，但样例只覆盖 16 条（P2-9）；24 条法术表格也无 `animation_event`/`sfx_cue`/`icon_id` 列。
- **可玩性语义**：`cleanse` 只清自身、`phoenix_rebirth` 无一次性标记、`trample` 撞名（P1-3）；`awestruck`/`buried` 用 `speed_mul Set 0` 无 `remove_conditions` 外的兜底时长（`buried` 依赖 `Event("dug_out")` 且 `dispel_by: []`，若事件永不触发会永久定身——建议加时长上限）。

---

## 6. 测试 / 验收（AE-T01…T20）

- 文档 20 条 AE 测试，仅 AE-T02 标「已运行」；我复跑配平脚本**通过**（`0 failed`）。其余 19 条 `[未运行]` 属实。
- **不可执行/前提不符**（P1-7）：
  - **AE-T01**（L977）`wb_data --validate --file data/abilities_effects.sample.ron`：`wb_data` 无二进制 target（`Cargo.toml` 无 `[[bin]]`），无 `--validate/--file` 子命令；且 `wb_data` 无四类 Def 类型；样例按当前 schema 解析 25/48 失败（§3.2）。建议改为「实现 `wb_data::schema::effect` 后 `cargo test -p wb_data --test content_abilities_effects`」。
  - **AE-T20**（L996）`wb_headless bench status-effects`：`wb_headless bench` 仅接受 `--profile small|default|large|stress|all`（`crates/wb_headless/src/cli.rs:72-116`），无 `status-effects` profile/子命令；需新增 bench profile 或改为 `wb_headless bench --profile small --tier-bench …` 并写清度量点。
  - **AE-T11**（L987）要求对「全部 88 条」校验 `on_apply/on_expire` 可逆，但文档只对 24 条样例给出 `on_apply/on_expire`（其余 64 条只给「核心修饰/效果」）；无全量数据无法跑。
  - **AE-T13**（L989）前提 `blessed_land`/`blighted`/`corrupted` 的 `period_ticks: Some(40)`，但样例三条均未写 `period_ticks`（样例 L208-218、L265-274）；表 §3.5/§3.6 文字提了 `period_ticks: Some(40)`，样例需补齐。
- **缺失测试**（P1-8）：`registry.ron` 全量登记（88 状态 + 新 tags/intents/states/events/items/species/jobs/buildings）的负例/正例；`icon_registry.ron` 覆盖（88+72+24+12）；`loc_key` zh-CN/en 双语存在；`sfx_cue` 在音频表存在（AB-V06 的可执行化）；`conflicts_with` 对称性；`Event(...)` 条件事件已登记；LOD0/1 降级不逐个体挂状态；存档往返后 `Stack` 层数/`remaining_ticks` 入 `world_hash`（AE-T19 只测 88 状态确定性，未测存档往返）；`cleanse` 对盟友生效、`phoenix_rebirth` 仅一次。
- 已有可执行且质量好的：AE-T02（已跑）、AE-T03/T04/T05/T06（脚本可跑，我已手工复核 50/50、2/2、正则、8 类计数）、AE-T15（我复核 `red_fever` 与 21 §4.3 一致）、AE-T17（负例方向正确）。

---

## 7. 问题清单（P0 / P1 / P2）

### P0（破坏解析 / 引用断裂 / 与契约冲突）

| 编号 | 问题 | 证据（文件:行 / id） | 影响 | 最小修法 |
|---|---|---|---|---|
| **P0-1** | 样例与全表的 Effect/Condition 原子是草案 20 方言，与已实现 `wb_data::dsl::atoms` 不兼容；真实解析样例 **23/48 过、25 败** | 文档 L94/118/154/183-192/439-535/653-681/755-803/869-886；样例 L82/105/128/130/141/154/166/177/201/248/269/280/304/320/330/372/412/464/491/500/513/522；`crates/wb_data/src/dsl/atoms.rs:433-567`、`validate.rs:2554-2590`、`q12.rs:99-104`；探针输出（§3.2） | 样例无法被 `wb_data` 加载；4 张表全部 effects 需改写；AE-T01 无法通过 | 按 §3.3 表统一改写：`Damage(Fire, 2)`、`DamageDice(Fire, Dice(…))`、`Heal(Self, N)`、3 参 `If(…, NoOp)`、`Condition::Event(String)` 新增或改事件字段、`Log("rule", …)`、`Spread("disease"…)`、`HasTag(Self, "…")`、`Nearest("egg", 6)`、`EventArgEq("food","carrion")`；改后重跑探针/AE-T01 |
| **P0-2** | 实际游戏内容包（`content-batch2`/`i6-content`）引用的 **3 个状态 id 未覆盖**；registry 命名漂移；88 中 55 个不在 `registry.status_effects` | `rules/70_myth_undead.ron:83-84,143`（`enraged`）；`rules/40_tame_labor.ron:60`（`frenzied`）；`rules/50_disease_symbiosis.ron:156,168`、`rules/80_culture_combat.ron:36`、`creatures/batch2/27_water_elemental.ron:16`（`soothed`）；`content/registry.ron:10`（39 项，含 `trampled`/`surprised`/`marked`）；`validate.rs:515-526` | 加载即 `E-REF-STATUS`；「50/50 100% 覆盖」只对蓝图样例成立，对游戏内容包不成立；`trample`/`surprise` 与 `trampled`/`surprised` 引用不到 | 在 §3 补 `enraged`/`frenzied`/`soothed`（或把 content 规则改回文档 id）；统一 `trample↔trampled`、`surprise↔surprised`；把 88 个 id 与 content 实际 id 一并登记进 `registry.status_effects`（或给出迁移映射表） |
| **P0-3** | 新 id 未登记权威 `registry.ron`，且 §9.3 最小改动路径未包含 registry 步骤 | 文档 L1023-1028；`content/registry.ron:10-21`；`wb_data/data/registry.ron`；`validate.rs:473-700`；§4.4 表 | `HasEffect/ApplyEffect*/Tag/PushIntent/SetState/Event` 全部会在 `validate()` 报 `E-REF-*`；「≤3 文件、0 代码改动」不成立 | 新增「registry 增补清单」：tags（`vector`/`cold_immune`/`construct`/`mimic`/`engineer`/`standard_bearer`/`egg`/`beast`/`pack_animal`/`corrupted` 等）、intents（`stunned`/`staggered`/`immobilized`/`track`）、states（`hibernate`/`burrowed`/`disguised`）、events（`effect_conflict`/`cleaned`/`freed`/`healed`/`damaged_fire`/`dug_out`/`doom_averted`/`left_settlement`/`swarm_dispersed`/`would_die`/`cough`）、weather（`rainstorm`/`storm`）、items、species、jobs、buildings；§9.3 每类步骤加 `registry.ron` |

### P1（功能/语义/一致性缺陷，修后可过）

| 编号 | 问题 | 证据 | 影响 | 最小修法 |
|---|---|---|---|---|
| **P1-1** | 字段/命名/Q12 约定与 `wb_data` 既有实现冲突 | 文档 L84/102/118/129/635/689；样例 L32/79/279；`creature.rs:822-945`（`loc`）、`q12.rs:99-104`、`good.rs`/`goods.ron` | `Modifier.value` 若实现为 `Q12` 会把 `5120` 当 5120×；`name_zh/name_en/loc_key` 与 `loc` 不兼容；`Mod` vs `Modifier`、`hunger_rate` vs `hunger_rate_mul` | 统一为 `loc: Option<String>`；`Modifier` 字段固定 `i32` raw bits（或改小数 + `Q12`）；统一 `Mod`/`Modifier` 与 `hunger_rate_mul`；§6.1 `Cost` 补 `Energy` |
| **P1-2** | 校验规则与表数据自相矛盾（6 处） | AB-V03 L545 vs L480/484/495-498/531/535；AB-V09 L551 vs L477；DI-V06 L860 vs L822/825；SE-V04 L184 vs L129；§1.3 L50 vs SP-V05 L693；SE-V06 L186 vs 样例 L79/L279 | 校验器按文档实现会把自家数据全判错 | 逐条对齐：AB-V03 半径上限改 `≤ 20`（或按 Aura 另设上限）；AB-V09 允许 `Spawn ≤ 5` 或 phoenix 改 `count 4`；DI-V06 写明白名单（`chilled` 等）或换症状；SE-V04 词表补 `hunger_rate`/`thirst_rate`；边界表与 SP-V05 统一；样例 `speed_mul` 改 `Set 0` |
| **P1-3** | 语义/逻辑 bug：`cleanse` 只清自身；`phoenix_rebirth` 缺 `SetFlag("reborn_once")`；`trample` 状态/能力撞名且语义相反 | 文档 L473/L477/L211/L459；样例 L326-334/L461-468；`rules.sample.ron:392-395`（R-75 有 `SetFlag("reborn_once")`） | 净化对盟友无效；凤凰无限复活；`trample` 状态语义与能力相反 | `cleanse` 改 `ForEach(Allies(3), RemoveEffectFrom(Other, "plagued"))` 等；`phoenix_rebirth` effects 首项加 `SetFlag("reborn_once")`；能力 `trample` 改名 `stomp`（或状态拆 `trampled`） |
| **P1-4** | 法术/仪式/疾病引用不存在的 caster/物种/物品/建筑 | L655-664（`fire_mage`/`frost_mage`/`storm_mage`/`druid`/`necromancer`/`witch`/`healer`）；L670-681（8 建筑）；L817-826（`mosquito`/`fly`/`flea`）；L656/670/674/676/681（`log`/`ingot_iron`/`potion_heal`/`herb_antidote`）；L477/527/263（`fire_burst`/`slime`/`steam_cloud`） | SP-V04/DI-V04/AB-V04 必报错；这些法术/仪式/疾病当前无法加载 | 优先改用现有 id（`priest`/`scholar`/`herbalist`/`healer`（总表）/`alchemist`；`wood`/`ingot`/`herb_common`/`potion_heal` 若补物品则同步 `registry.items`）；或把这些新增写进 `CONTENT_BUILDINGS_ITEMS_TECH.md`/`content/` 的待办清单并在 §9 标注 |
| **P1-5** | 动画帧号与 ART 规范冲突：`cast@2`、`projectile@0` | 文档 L60/401/439-535/631/933；`ART_CONTENT_PIPELINE_PLAN.md:140`、草案 25 L550、草案 10 L578（`(1,"cast"),(2,"projectile")`） | 美术按 ART 表出帧后事件对不上；AB-V06「帧号 < 帧数」通过但语义错位 | 统一为 `cast@1`、`projectile@2`（或新增施法动画帧表并同步 ART-T13 与本文档） |
| **P1-6** | 数值平衡：DoT/HoT 每 tick 数值与 HP/攻击量级失配；`Heal("hp", 9999)` 超上限 | §4.6 表；文档 L213/244/245/259/277-279/477；`content-batch2` deer hp 65 / person hp 80 / attack `Dice(1,8,2)`/20t；`validate.rs:2393` | 一个 `burning` 4 秒烧死 deer；`blessed` 400 tick 回 400 HP（person 5 倍）；`plagued` 个体 600 伤害与聚落 `lethality 500‰` 口径冲突 | 将 `tick_effect` 的 `Damage/Heal` 改为每 40 tick 或按最大生命百分比/‰；`Heal("hp", 9999)` 改 `Heal(Self, 2000)` 或新增 `Revive` 原子；给 `buried` 加时长上限 |
| **P1-7** | AE 测试不可执行或前提不符：AE-T01/T20/T11/T13 | 文档 L977/996/987/989；`crates/wb_data/Cargo.toml`（无 bin）、`crates/wb_headless/src/cli.rs:72-116`（无 `status-effects` profile）、样例无 `period_ticks` | 验收无法按文本执行；「20 条可执行」名不副实 | 改写 AE-T01 为 `cargo test -p wb_data` 测试名；AE-T20 指定现有 `bench --profile small` 或先新增 profile；AE-T11 注明只对样例 24 条；AE-T13 在样例三条补 `period_ticks: Some(40)` |
| **P1-8** | 验收覆盖缺口：registry 登记、图标、本地化、sfx 存在性、冲突对称、LOD、存档往返、cleanse/phoenix 语义无测试 | §8.6 L975-996（仅 AE-T01…T20）；§8.5 L971 自认未做 icon/audio 比对 | 新内容接入时断链/回归无门禁 | 增补 AE-T21…T28：registry 全量登记（含负例）、`icon_registry` 覆盖、`loc_key` 双语、`sfx_cue` 在音频表、`conflicts_with` 对称、LOD0/1 降级、存档往返 `world_hash`、`cleanse`/`phoenix_rebirth` 行为单测 |

### P2（小问题/文案/口径）

| 编号 | 问题 | 证据 | 最小修法 |
|---|---|---|---|
| P2-1 | 样例 `torpor` category=Physical（表 §3.7 Environment）；`smitten` category=Mental（表 §3.6 Curse） | 样例 L277/L288；文档 L305/L293 | 样例改为 `Environment`/`Curse` |
| P2-2 | 样例 `holy_aura` `cooldown: 0`，表为 20 | 样例 L440；文档 L474 | 改为 20（或表改 0 并说明） |
| P2-3 | 样例 `sated.conflicts_with: ["starving"]` 引用未定义状态 | 样例 L35；SE-V08 L188 | 删 `starving` 或补定义 |
| P2-4 | 样例 `immunity_tags` 用未登记标签 `fear_immune`/`stun_immune`/`construct`/`water_immune`/`cold_immune`/`poison_immune`，与 §1.4「只列 CreatureDef.tags/myth.immune 中存在的标签」不符 | 样例 L47/71/83/95/119/130/155/167；§1.4 L62；`content/registry.ron:9` | 补登记或改用 `fire_immune`/`immune_plague`/`undead`/`holy` 等既有标签 |
| P2-5 | AB-V07 把 `myth.immune[]` 当状态标签（`fear`/`burning`），实现是 `Vec<DmgType>` | 文档 L549；`creature.rs:637` | 按实现改写 AB-V07 |
| P2-6 | `icon_spell_<id>` 对 `spell_*` 产生双前缀 `icon_spell_spell_*` | 文档 L58/635/689/931 | 改为 `icon_spell_<verb>` 或 `icon_<id>` |
| P2-7 | 8 通道 vs `DmgType` 10 变体；`electrified` 同行写 `lightning` 又写 `magic`；`Weather("rainstorm")`/`"storm"` 不在 content-batch2 13 天气表 | 文档 L27/97/268；`creature.rs:161-216`；`content/registry.ron:16` | 统一为 10 通道或明确 8 通道映射；`electrified` 固定 `magic`；天气 id 用 `thunderstorm`/`gale` 或登记 `rainstorm`/`storm` |
| P2-8 | `Modifier(...)` vs `Mod(...)`；`stat` 是字符串还是闭集枚举未定 | 文档 L118；样例 L32 等 | 定死类型名/字段类型并在 §2.1 写明 |
| P2-9 | 72 能力中 56 条无 `sfx_cue`/`conditions`/`lod_note`；88 状态中 64 条无完整字段（仅「同构展开」）；24 法术无 `animation_event`/`sfx_cue`/`icon_id` 列 | 文档 L433/196；样例仅 16 能力 | 至少补 `sfx_cue`/`conditions`/`lod_note` 三列，或明确「正式数据以生成器展开」并给生成规则 |
| P2-10 | `smoldering_light` 16 字符（§8.3 写 15）；中文名「2–6 字」与 20 §8.4「2–4 字」不一致；§1.4 id 正则 `{1,47}` 与 §2.1/§4.1 `≤32` 口径混写 | 文档 L54/927；20 §8.4 | 改为 16；对齐 20 §8.4 或注明扩展；统一正则口径 |
| P2-11 | §1.3 边界表「radius > 4 拒绝」vs SP-V05「法术 ≤ 3 / 仪式 ≤ 4」；§6.1 `Cost` 缺 `Energy`；§8.5「614 行」实为 613 行（尾换行） | 文档 L50/693/624/967 | 统一口径；补 `Energy`；行数改 613/614 注明 |
| P2-12 | §3.3 `plagued` 写「R-11/R-39/R-40/R-43 施加（0.15–0.8 概率）」，R-11 实为 1.0 | 文档 L244；`rules.sample.ron:74` | 改「0.15–1.0」 |
| P2-13 | §8.5/§8.3 自检数字口径：`id:` 计数 52 仅顶层（`grep -c 'id:'`=80，含 `icon_id`/`spread_ids`）；「样例 48 条全部命中 sfx 前缀」实为 20 条有 `sfx_cue`；`red_fever` 等 4 条疾病 `icon_id` 与 `strain.icon` 重复 | 文档 L932/965-967；样例 L552/543 等 | 注明「48 条中 20 条含 sfx_cue」；`id:` 计数写「顶层 id 52（另 icon_id 28）」 |

---

## 8. Top 5 最需修（按优先级）

1. **P0-1 原子方言统一到 `wb_data::dsl::atoms`**（`Damage(Fire, 2)`、`DamageDice(Fire, Dice(…))`、`Heal(Self, N)`、3 参 `If(…, NoOp)`、新增/替换 `Event` 条件、`Log("rule"|…)`、`Spread("disease"|…)`、`HasTag(Self, …)`、`Nearest("egg", 6)`、`EventArgEq`），并重跑样例解析（目标 48/48 过 + `validate()` 0 error）。
2. **P0-2 对齐游戏内容包**：补 `enraged`/`frenzied`/`soothed`；统一 `trample↔trampled`、`surprise↔surprised`、`marked`；把 88 个 id 与 content 实际 id 同步进 `registry.status_effects`（或给出映射/迁移表），并把「50/50」表述改为「蓝图样例 50/50；游戏内容包 30/33，需补齐」。
3. **P0-3 registry 增补清单**：tags / intents / states / events / weather / items / species / jobs / buildings 全部列出并写入 §9.3 最小改动路径，否则「0 代码改动」不成立。
4. **P1-2 + P1-3 修自相矛盾与语义 bug**：AB-V03 半径上限（8 条超限）、AB-V09 `Spawn ≤ 4` vs `phoenix_rebirth` 5、DI-V06 vs `chilled` 症状、SE-V04 词表；`cleanse` 只清自身、`phoenix_rebirth` 缺 `SetFlag("reborn_once")`、`trample` 撞名。
5. **P1-1 + P1-6 定死 Q12/字段约定并重标数值**：`Modifier.value` 的 i32/Q12 二选一、`loc` 统一、`hunger_rate_mul`；DoT/HoT 按 HP 量级改为每 40 tick 或百分比，`Heal("hp", 9999)` 不超 2000。

---

## 9. 评分与结论

| 维度 | 评价 | 分（/10） |
|---|---|---:|
| 覆盖（蓝图样例） | 50/50 + 2/2 属实；88/72/24/12、8 类/6 族/类型分布全部复核通过 | 8.5 |
| 覆盖（游戏内容包） | 3 个引用 id 缺失；registry 漂移；55/88 未登记 | 4.0 |
| Schema 对齐 | 核心原子与 `wb_data` 不兼容（样例 23/48 可解析）；字段/Q12 约定差异 | 3.5 |
| 一致性 | 6 处校验规则自相矛盾；2 处语义 bug；`trample` 撞名；若干样例/表不一致 | 5.5 |
| 可玩性/画面/音频 | 图标/动画规则齐；动画帧号与 ART 冲突；56/72 能力缺 sfx；13 个 cue 全部存在 | 6.5 |
| 测试/验收 | 20 条方向正确，但 T01/T20/T11/T13 不可执行/前提不符；缺 registry/icon/loc/sfx/LOD/存档测试 | 5.5 |
| 数值平衡 | DoT/HoT 与 HP 量级失配；`Heal 9999` 超上限 | 4.5 |
| 文档结构/可读性 | 章节完整、口径声明清楚、边界表与校验编号体系好、开放问题诚实 | 8.5 |
| **综合** | **6.0 / 10** | **需修后通过** |

**结论：需修后通过（Conditional Pass after fixes）。** 本稿作为「设计草案 + 蓝图样例」的信息密度、结构、边界划分与对蓝图样例的覆盖是扎实的；但作为「只差填代码的实现级蓝图 + 可加载样例」，必须先解决 3 个 P0（原子方言、游戏内容包 3 个缺失 id 与 registry 同步、registry 增补清单），并修 8 个 P1 中的语义 bug（`cleanse`/`phoenix_rebirth`/`trample`）、自相矛盾的校验规则、字段/Q12 约定和 DoT/HoT 数值，才能通过 `wb_data` 真解析与 `validate()` 门禁。建议修订后由本审校或独立子进程复跑：样例 48/48 解析 + `validate()` 0 error + `content-batch2` 引用扫描 0 缺失 + registry 全量登记测试。

---

## 10. 附：复核脚本要点（只读，已清理）

- `extract.mjs`：从文档表格与 4 组 RON 目录提取 id，输出 §3=88/§3.9=50/§4=72/§6=24/§7=12，blueprint 50/50、content-batch2 30/33（缺 `enraged`/`frenzied`/`soothed`）、i6-content 同、wb_data 24（含 invalid 夹具 `bleedingg`）。
- `tables.mjs` / `cmp2.mjs` / `cmp3.mjs` / `cov.mjs`：类型分布 A46/P4/R11/U11、8 类计数、动画分布、样例 vs 表（`torpor`/`smitten` 类别、`holy_aura` 冷却）、§3.9/§8.1/新增 38 清单集合 diff 为空。
- `refs.mjs` / `docrefs.mjs`：Tag/InBiome/Weather/SetState/PushIntent/AddTrait/Spawn/Log/Spread/Job/Building/Vector/Items 对 registry 比对。
- `roncheck`（Rust，仓库外临时 crate）：`ron = "=0.12.3"`、`serde = "=1.0.230"`、`wb_data` path；`ron_options().from_str::<Effect/Condition>` 逐原子测试 + 按文档字段表镜像结构逐条解析样例 48 条；结果见 §3.2。
- 复核命令：`node content/tools/check_ron_balance.mjs synthesis/blueprint/data` → `6 files, 393514 bytes, 0 failed -> OK`；`node content/tools/check_content.mjs content-batch2/content` → `ok: true, errors: 0, warnings: 0`（101 creatures / 104 rules / 26 biomes / 52 powers / …）。

---

## 11. 修复复核（由 `content-abilities-effects-fix` 于 2026-12-18 追加）

> 本节由修复子进程填写，记录 v1.1 修订对 §7 问题清单的逐项处置与复测结果；详细逐条改动见 `synthesis/qa/content-abilities-effects-fix-log.md`。对象：`CONTENT_ABILITIES_EFFECTS.md`（v1.1）、`-SUMMARY.md`、`data/abilities_effects.sample.ron`（61 条）、新增 `synthesis/qa/abilities_effects_verify/`。

### 11.1 复测命令与结果

```bash
CARGO_TARGET_DIR=E:/rust/target/ae-verify cargo run --offline \
  --manifest-path synthesis/qa/abilities_effects_verify/Cargo.toml
# -> RESULT: PASS 61/61 parsed; 0 error（30 status + 16 ability + 4 spell + 4 disease + 7 spread）
#    schema checks: errors=0 warnings=2（Vector 物种 locust/bat 存在但 content-batch2 尚未打 vector 标签）
#    wb_data validate_effect/validate_condition: errors=0 warnings=0
#    content-batch2 status_effects 39 项未覆盖 = 0；§3 92 表中 content-batch2 尚未登记 53 项（§8.7 增补清单）
node content/tools/check_ron_balance.mjs synthesis/blueprint/data
# -> RON balance: 6 files, 431412 bytes, 0 failed -> OK
```

验证工具口径：`wb_data::load::ron_options()` 解析（`deny_unknown_fields`），`effects`/`conditions` 全部使用 `wb_data` 真实类型（`Effect`/`Condition`/`DmgType`/`Dice`/`Q12`/`Role`/`Selector`/`Cmp`）；四类 Def + `SpreadDef` 为文档 §2.7 拟议 schema 镜像类型；`wb_data::validate::{validate_effect, validate_condition}` 逐原子跑 0 error；注册表 = `wb_data` 原型 registry ∪ content-batch2 基线快照（`@ 4a60c5f`）∪ §8.7 增补清单。

### 11.2 P0 处置

| 编号 | 处置 | 状态 |
|---|---|---|
| P0-1 原子方言 | 样例与全表全部改为 wb_data 真实原子：`Damage(Fire, 1)`、`DamageDice(Fire, Dice(6,8,10))`、`Heal(Self\|Other, N)`、3 参 `If(c, a, NoOp)`、`HasTag(Self, "...")`、`Nearest("egg", 6)`、`EventArgEq("food", "carrion")`、`Log("event"\|"rule"\|"myth"\|"disease", ...)`、`Spread("fire"\|"disease"\|"corruption", r, rate)`；`Condition::Event` 不存在 → 新增 `StatusEffectDef.remove_events` / `AbilityDef.trigger_events`（字符串，∈ `registry.events`）；`Cleanse` 移出 `remove_conditions`（保留 `dispel_by`）；`Spread("fertility"/"purify")` 改用合法等价原子 `ForEach(AllIn(...), ApplyEffect("fertile_ground"/"blessed", ...))`（O-AE-07）；新增 §2.7 拟议 schema（R0 v0.4 候选）+ schema 待扩展清单 | **已修**；61/61 解析 + validate 0 error |
| P0-2 内容包覆盖/漂移 | 新增 `enraged`/`frenzied`/`soothed`/`marked`/`trampled`/`surprised` 六态；`trample→trampled`、`surprise→surprised` 迁移映射 + 过渡别名；§3 共 92 条；content-batch2 引用 33 个 id 33/33 命中；`registry.status_effects` 39 项 0 漂移；§8.7 列 53 项待登记 | **已修**（content 侧登记待合入） |
| P0-3 registry 增补清单 | §8.7 新增：status_effects 53（+2 别名）/ tags 34（83+34=117 ≤ 128）/ intents 4 / states 3 / events 17 + 待新增 items/species/jobs/buildings；§9.3 每条路径补 `registry.ron` 步骤；可合入片段 `synthesis/qa/content-abilities-effects-registry-addendum.md` | **已修**（content 侧合入待做） |

### 11.3 P1 处置（8/8）

| 编号 | 处置 | 状态 |
|---|---|---|
| P1-1 字段/Q12 | `loc: Option<String>` 取代 `name_zh/name_en/loc_key`；`Modifier(stat: String, op: Add\|Mul\|Set, value: i32)`（Mul=Q12 raw bits，禁止改 Q12 类型）；统一 `hunger_rate_mul`/`thirst_rate_mul`；`Cost` 补 `Energy`；法术图标改 `icon_<id>` | **已修** |
| P1-2 规则自相矛盾 | AB-V03 改 `Circle ≤ 8 / Aura ≤ 20`；AB-V09 维持 `Spawn ≤ 4` 且 `phoenix_rebirth` 改 `Spawn("fire_elemental", 1, 1)`；DI-V06 写明白名单 `{chilled, bleeding, necrosis, exhausted, insomnia}`；SE-V04 词表统一 `*_mul`；§1.3 与 SP-V05 统一（Spell radius ≤ 3 / Ritual ≤ 4）；样例 `speed_mul` 改 `Set 0` | **已修** |
| P1-3 语义 bug | `cleanse` 改 `ForEach(Allies(3), RemoveEffectFrom(Other, "plagued"\|"cursed"\|"blighted"))` + `ForEach(Allies(3), Heal(Other, 10))`；`phoenix_rebirth` 首项补 `SetFlag("reborn_once")`、`Heal(Self, 2000)`；状态 `trample` 改名 `trampled`（能力 `trample` 保留、施加 `trampled`，撞名消除）；`sated.conflicts_with` 去 `starving`；`carrier_plague.remove_conditions` 去 `Cleanse` | **已修** |
| P1-4 引用断裂 | 法术 caster 全部改既有 id（`priest`/`healer`/`lich`/`vampire`/`fire_elemental`/`ice_elemental`/`jiao`/`treant`/`elf`）；`Items` 改 `wood`/`ingot`/`herb_common`/`luxury` 等既有 id；Vector 改 `locust`/`bat`；`Spawn` 改 `fire_elemental`/`skeleton`（`slime` 标待新增）；`Tag("enemy")`→`Enemies(r)`、`Tag("vessel")`→`CanSenseTarget("vessel")`；剩余待新增项列 §8.7 | **已修**（待新增项列 §8.7） |
| P1-5 动画帧号 | 全文/样例 `cast@2`→`cast@1`、`projectile@0`→`projectile@2`（对齐 ART `(1,"cast"),(2,"projectile")`） | **已修** |
| P1-6 数值平衡 | DoT/HoT 统一 `period_ticks`（Some(10)/Some(20)/Some(40)）+ 1–2 点/跳；`burning` 满层 12、`bleeding` 满层 30、`poisoned` 满层 15、`plagued` 600 tick 共 15、`blessed` 400 tick 共 10 HP、`rebirth_flame` `health_regen_per_40t +20`、`regrowing` +40；`Heal(Self, 2000)` ≤ 2000；`buried` duration 120 硬上限并写明；新增 SE-V13（`tick_effect` 非空 ⇒ `period_ticks.is_some()`） | **已修** |
| P1-7 AE 不可执行 | AE-T01 改为验证工具命令（已运行 61/61）；AE-T20 改为 `wb_headless bench --profile small` + 新增场景说明；AE-T11 限定样例 30 条；AE-T13 样例补 `period_ticks`（已补） | **已修** |
| P1-8 验收缺口 | 新增 AE-T21…AE-T28（registry 正负例、icon_registry、loc 双语、sfx 存在性、conflicts 对称、LOD 降级、存档往返、cleanse/phoenix 语义） | **已修** |

### 11.4 P2 处置（13/13）

| 编号 | 处置 |
|---|---|
| P2-1 | 样例 `torpor`→`Environment`、`smitten`→`Curse`（与 §3 表一致） |
| P2-2 | 样例 `holy_aura` `cooldown: 20` |
| P2-3 | 样例 `sated.conflicts_with: []`（去 `starving`） |
| P2-4 | 免疫标签（`fear_immune`/`stun_immune`/`construct`/`water_immune`/`cold_immune`/`poison_immune`）入 §8.7 tags 增补清单（+34 项） |
| P2-5 | AB-V07 改写：`myth.immune: Vec<DmgType>` 是伤害通道；状态免疫走 `CreatureDef.tags`/`immunity_tags` |
| P2-6 | 法术/仪式图标改 `icon_<id>`（`icon_spell_healing_light`/`icon_ritual_hearth_renewal`），SP-V01 同步 |
| P2-7 | 统一 10 通道 `DmgType`；`electrified` 固定 `Damage(Magic, 2)`；天气统一 content 13 项（`rainstorm`→`thunderstorm`、`storm`→`gale`） |
| P2-8 | `Modifier(...)` 统一命名（弃 `Mod(...)`）；`stat` 定为 `String` + SE-V04 闭集校验 |
| P2-9 | 新增 §4.5.0「全量 72 条能力的派生规则」（`animation_event`/`sfx_cue`/`conditions`/`trigger_events`/`lod_note`/`icon_id`/`loc`），§6.3 注明法术/仪式派生规则 |
| P2-10 | `smoldering_light` 16 字符；中文名统一 2–4 字（对齐 20 §8.4）；id 正则分类型写死（状态/能力/疾病 ≤32，法术/仪式 ≤40） |
| P2-11 | §1.3 与 SP-V05 统一；§6.1 `Cost` 补 `Energy`；§8.5 行数/字节改为实测值（775 行 / 47,972 B） |
| P2-12 | `plagued` 概率改「0.15–1.0（R-11 为 1.0）」 |
| P2-13 | §8.5/§8.3 计数口径更新：顶层 `id:` 65（61 条目 + 4 `PlagueStrain.id`）、`sfx_cue` 20（16 能力 + 4 法术）、`icon_id` 34、`loc` 54 |

### 11.5 复测结论与遗留

- **P0 3/3、P1 8/8、P2 13/13 均已处置**；样例 61/61 解析通过、`wb_data` 真实 `validate_effect/validate_condition` 0 error、2 warning（待 content 侧给 `locust`/`bat` 补 `vector` 标签）。
- **遗留（不阻塞本稿）**：① 四类 Def + `SpreadDef` 的 Rust 类型尚未进入 `wb_data`（§2.7 拟议 R0 v0.4）；② §8.7 的 registry/物种/职业/建筑/物品增量待 content-batch2-fix 或后续合并落盘（本子进程未改 game worktree）；③ `content-batch2-fix` 正在给 `Registry` 加 `auras` 字段，`wb_data::Registry` 尚不识别，合并时需同步；④ `rules.sample.ron` R-36/R-49 的 `trample`/`surprise` 旧写法建议 20 章 R2 同步（过渡期以别名登记）。
- 建议复核方式：审校或独立子进程复跑 `synthesis/qa/abilities_effects_verify`（命令见 §11.1）并抽查 §3/§4/§6/§7 表与样例一致性。
