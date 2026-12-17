# content-abilities-effects-fix 修订日志

> 任务：`content-abilities-effects-fix`｜日期：2026-12-18｜依据：`synthesis/qa/content-review-abilities-effects.md`（结论「需修后通过」6.0/10，P0×3 / P1×8 / P2×13）＋ `-SUMMARY.md`。
> 对象：`synthesis/blueprint/CONTENT_ABILITIES_EFFECTS.md`（v1.0 → **v1.1**）、`CONTENT_ABILITIES_EFFECTS-SUMMARY.md`、`synthesis/blueprint/data/abilities_effects.sample.ron`（48 → **61 条**）。
> 只读参考：`game` main `crates/wb_data/src/{dsl/atoms.rs, schema/creature.rs, schema/content.rs, q12.rs, validate.rs, load.rs}`、`game/crates/wb_data/data/registry.ron`；`game-worktrees/content-batch2/content/{registry.ron, rules/, creatures/}`（**未修改 game 仓与 content-batch2 worktree**）。
> 新增产物：`synthesis/qa/abilities_effects_verify/`（Cargo 只读校验工具）、`synthesis/qa/abilities_effects_verify_output.txt`（实测输出）、`synthesis/qa/content-abilities-effects-registry-addendum.md`（content 侧可合入片段）。

## 1. 结果摘要

| 指标 | v1.0（审校实测） | v1.1（本次实测） |
|---|---|---|
| 样例条目 | 48（24/16/4/4） | **61**（StatusEffectDef 30 / AbilityDef 16 / SpellDef 4 / DiseaseDef 4 / SpreadDef 7） |
| `wb_data` 真实 DSL 原子解析 | 23/48 通过、25 失败 | **61/61 通过** |
| `wb_data::validate::{validate_effect, validate_condition}` | 未跑（预计 Log/Spread 等 E-RANGE） | **0 error、0 warning** |
| 拟议 schema 规则（SE-V/AB-V/SP-V/DI-V 子集） | — | **0 error、2 warning**（待 content 侧给 `locust`/`bat` 补 `vector` 标签） |
| 状态表 | 88（50 引用 + 38 新增） | **92**（50 引用 = 48 直接 + 2 迁移别名；42 新增） |
| content-batch2 引用状态覆盖 | 30/33（缺 `enraged`/`frenzied`/`soothed`） | **33/33** |
| content-batch2 registry 漂移 | 6 个（`trampled`/`surprised`/`marked`/`soothed`/`enraged`/`frenzied`） | **0**（39/39 全部在 §3 表） |
| 配平（`check_ron_balance.mjs`） | 0 failed | 0 failed（6 files / 431,412 bytes） |
| P0 / P1 / P2 | 3 / 8 / 13 待修 | **3/3、8/8、13/13 已处置** |

## 2. 25 条解析失败根因（P0-1 复核，逐类）

审校用「镜像结构 + wb_data 真实 `Effect/Condition/DmgType/Dice/Q12`」实测 48 条：状态 11/24、能力 6/16、法术 2/4、疾病 4/4。逐条根因（全部是原子写法，与镜像字段无关）：

| 失败条目 | 失败原因（ron 0.12.3 + wb_data 真实类型） | v1.1 修法 |
|---|---|---|
| `stunned` | `remove_conditions: [Event("damaged")]`：`Condition` 无 `Event` 变体 | 新增 `remove_events: ["damaged"]` |
| `burning`/`chilled`/`poisoned`/`plagued`/`bleeding`/`freezing` | `Damage("fire", 2)` 等：`Damage` 第一参是 `DmgType` 枚举，字符串 `"fire"` → Expected identifier | `Damage(Fire, 1)` 等枚举标识符 |
| `blessed`/`torpor` | `Heal("hp", 1)`：`Heal(Role, i32)` 无 `"hp"` 目标 | `Heal(Self, 1)` |
| `blighted` | `If(Chance(0.05), Damage("poison", 1))`：`Effect::If` 必须 3 参 | `If(Chance(0.05), Damage(Poison, 1), NoOp)` |
| `stealthed` | `Event("damaged")`、`Event("attack")` 非 Condition | `remove_events: ["damaged", "attack"]` |
| `corrupted` | 2 参 `If` | 3 参 `If(..., NoOp)` |
| `carrier_plague` | `remove_conditions: [Cleanse]`：`Cleanse` 是 `DispelTag` 不是 `Condition` | 移除；保留 `dispel_by: [Cleanse]` |
| `fire_breath`/`frost_breath`/`acid_breath`/`charge`/`pounce`/`constrict` | `Damage("…", Dice(...))`：`Damage` 第二参是 `i32`，骰子须走 `DamageDice(DmgType, Dice)` | `DamageDice(Fire, Dice(6, 8, 10))` 等 |
| `cleanse`/`regeneration`/`phoenix_rebirth` | `Heal("hp", N)` | `Heal(Other, 10)` / `Heal(Self, 3)` / `Heal(Self, 2000)` |
| `holy_aura` | `Damage("holy", 2)` | `Damage(Holy, 2)` |
| `spell_healing_light` | `Heal("hp", 30)` | `Heal(Other, 30)` |
| `spell_blight` | `Damage("poison", Dice(2, 6, 2))` | `DamageDice(Poison, Dice(2, 6, 2))` |

另：即使原子修好，v1.0 还有 5 处 `Log("status", …)`（validate 仅允许 `rule|myth|event|disease|faith`）与 3 处 `Spread("plague"/"fertility"/"purify", …)`（validate 白名单 `fire|disease|culture|corruption`）会在 `validate()` 被拒 → v1.1 分别改为 `Log("event", …)`（状态生命周期）/`Spread("disease"|"fire"|"corruption", …)`；`fertility`/`purify` 通道改用合法等价原子 `ForEach(AllIn(...), ApplyEffect("fertile_ground"/"blessed", ...))`（O-AE-07）。

其余原子修正：`HasTag("immune_plague")` → `HasTag(Self, "immune_plague")` 或 `Not(Tag("immune_plague"))`；`Exists(Nearest(Tag("egg"), 6), True)` → `Exists(Nearest("egg", 6))`；`EventArg("food") == "carrion"` → `EventArgEq("food", "carrion")`；`EventArg("effect") == "plagued"` → `EventArgEq("effect", "plagued")`。

## 3. 字段/类型对齐（P1-1 / P2-8 / P2-6）

| 项 | v1.0 | v1.1（对齐 wb_data） |
|---|---|---|
| 名称字段 | `name_zh` / `name_en` / `loc_key` | `loc: Option<String>`（缺省派生 `status.<id>` / `ability.<id>` / `spell.<id>` / `disease.<id>`；中英文名归 `locales/{zh-CN,en}.ron`） |
| 修饰子 | `Mod(stat: "…", op: Mul, value: 5120)`；§2.3 写 `Modifier(stat: StatId, …)` | 统一 `Modifier(stat: String, op: ModOp, value: i32)`；`stat` 字符串 + SE-V04 闭集；`Mul` = Q12 raw bits（4096=1.0；禁止把字段类型改成 `Q12`，否则整数字面量 ×4096，`q12.rs:99-104`） |
| 速率 stat | `hunger_rate` vs `hunger_rate_mul` 混写 | 统一 `hunger_rate_mul` / `thirst_rate_mul`；SE-V04 `Set` 仅允许 `speed_mul`/`hunger_rate_mul`/`thirst_rate_mul` |
| `speed_mul=0` | 样例 `Mul 0`、表写 `Set 0` | 统一 `Set 0`（`stunned`/`torpor`/`awestruck`/`buried`） |
| 法术图标 | `icon_spell_<id>`（双前缀 `icon_spell_spell_*`） | `icon_<id>`（`icon_spell_healing_light`、`icon_ritual_hearth_renewal`） |
| `Cost` | §6.1 缺 `Energy` | §4.1/§6.1 均含 `Energy(u16)` |
| 事件条件 | `Condition::Event(...)`（不存在） | `StatusEffectDef.remove_events`、`AbilityDef.trigger_events`（待扩展字段，值 ∈ `registry.events`） |
| `SpreadDef.triggers` | `[Contact, Attack("bite")]`（`Trigger` 无 `Attack`） | 拟议 `SpreadTrigger { Contact, Attack(String), Event(String) }`（§2.7） |
| `resist_channel` | 8 通道 | 10 通道 `DmgType`；说明 `armor` 仅 8 字段 |

## 4. 新增/对齐状态（P0-2）

| id | 中文 | 类别 | 堆叠/时长 | 核心修饰 | 对齐来源（content-batch2） |
|---|---|---|---|---|---|
| `enraged` | 狂怒 | Mental | Refresh / 300 | `attack_mul 5120`、`speed_mul 4608`、`defense_mul 3328`、`courage_mul 6144`、`morale_add +30`；`conflicts_with: [berserk, calm, feared, panicked]`；`dispel_by: [Calm]` | `rules/70_myth_undead.ron:83-84`（r81_dragon_rampage）、`:143`（r86_mythic_retreat） |
| `frenzied` | 狂乱 | Mental | Refresh / 20 | `speed_mul 5120`、`attack_mul 4608`、`accuracy_add -10`、`morale_add +15`；`conflicts_with: [feared, panicked, calm]`；`dispel_by: [Calm]` | `rules/40_tame_labor.ron:60`（r39_war_beast_charge） |
| `soothed` | 安抚 | Social | Refresh / 60 | `morale_add +10`、`health_regen_per_40t +20`、`speed_mul 3840`、`attack_mul 3584`；`conflicts_with: [berserk, enraged, frenzied, panicked, feared]`；`dispel_by: [Calm]` | `rules/50_disease_symbiosis.ron:156,168`（r57/r58）、`rules/80_culture_combat.ron:36`（r89）、`creatures/batch2/27_water_elemental.ron:16`（heal_mist） |
| `marked` | 被标记 | Social | Refresh / 120 | `stealth_add -40`、`dodge_add -10`、`morale_add -5`；`conflicts_with: [stealthed]` | `content/registry.ron:10`（39 项中的漂移项，未在规则引用） |
| `trampled` | 被践踏 | Physical | Refresh / 20 | `dodge_add -20`、`morale_add -10`、`speed_mul 3584`；on_apply `PushIntent("staggered", None, 20)` | `registry.status_effects` 的 `trampled`；迁移自 `trample`（R-36 旧写法）；R-36 的自我施加语义由 `frenzied` 承接（content-batch2 r39） |
| `surprised` | 惊愕 | Mental | Refresh / 60 | `dodge_add -40`、`accuracy_add -20`；on_apply `PushIntent("stunned", None, 20)` | `registry.status_effects` 的 `surprised`；迁移自 `surprise`（R-49 旧写法） |

registry 漂移 6 个（`trampled`/`soothed`/`marked`/`enraged`/`surprised`/`frenzied`）全部入 §3 表；content-batch2 `registry.status_effects` 39 项全部命中 §3 表（0 漂移）；§3 92 表中尚未登记到 content registry 的 53 项 + 2 个过渡别名（`trample`/`surprise`）列于文档 §8.7 与 `synthesis/qa/content-abilities-effects-registry-addendum.md`。

## 5. 语义与规则修复（P1-2 / P1-3 / P1-4 / P1-5 / P1-6 / P1-7 / P1-8）

- **`cleanse`**：`ForEach(Allies(3), RemoveEffectFrom(Other, "plagued"))` / `"cursed"` / `"blighted"` + `ForEach(Allies(3), Heal(Other, 10))`（修复「只清自身」）；AB-V08 同步接受 `RemoveEffectFrom(Other, "plagued")`。
- **`phoenix_rebirth`**：`effects` 首项 `SetFlag("reborn_once")`；`Heal(Self, 2000)`（≤ validate 上限 2000）；`Spawn("fire_burst", 5, 2)` → `Spawn("fire_elemental", 1, 1)`（`fire_burst` 非物种；count ≤ 4 满足 AB-V09）；`trigger_events: ["would_die"]`。
- **`trample` 撞名**：状态改名 `trampled`；能力 `trample` 保留、效果 `ApplyEffectTo(Other, "trampled", 0.8, 20)`；R-36 迁移见 §8.7。
- **规则自相矛盾**：AB-V03 `Circle ≤ 8 / Aura ≤ 20`；AB-V09 `Spawn/Summon count ≤ 4`；DI-V06 白名单 `{chilled, bleeding, necrosis, exhausted, insomnia}`；SE-V04/V06 词表统一；§1.3 与 SP-V05 统一（Spell radius ≤ 3 / Ritual ≤ 4 / range ≤ 8）。
- **引用修复**：法术 caster：`priest`（content jobs）、`healer`（总表 L1262，待 content 落盘）、`lich`、`vampire`、`fire_elemental`、`ice_elemental`、`jiao`、`treant`、`elf`（content-batch2 物种）；物品：`wood`/`ingot`/`herb_common`/`luxury` 等；Vector：`locust`/`bat`；`Tag("enemy")`→`Enemies(r)`、`Tag("vessel")`→`CanSenseTarget("vessel")`；`Emit` 事件全部为既有或 §8.7 登记（`qilin_blessing`/`lich_summon`/`track`/`migration_call`）。
- **动画**：全文 `cast@2`→`cast@1`、`projectile@0`→`projectile@2`（对齐 ART `(1,"cast"),(2,"projectile")`）。
- **数值平衡**：新增 SE-V13（`tick_effect` 非空 ⇒ `period_ticks: Some(...)`）；`period_ticks ∈ {None, Some(10), Some(20), Some(40)}`；DoT/HoT 重标（`burning` 10 tick × 1 × 3 层 = 12；`bleeding` 20 tick × 1 × 5 层 = 30；`poisoned` 20 tick × 1 × 5 层 = 15；`plagued` 40 tick × 1 × 600/40 = 15；`blessed` 40 tick × 1 × 10 = 10 HP；`rebirth_flame` `health_regen_per_40t +20`；`regrowing` +40；`torpor` 40 tick × 1 × 60 = 60 HP）；`buried` duration 120 硬上限。
- **AE 测试**：AE-T01 改验证工具命令（已运行 61/61）；AE-T20 改 `wb_headless bench --profile small` + 新增场景说明；AE-T11 限样例 30 条；AE-T13 样例已补 `period_ticks`；新增 AE-T21…AE-T28。
- **P2**：13 项全部处置（详见审校报告 §11.4 表）。

## 6. 验证工具（`synthesis/qa/abilities_effects_verify/`）

- 结构：`Cargo.toml`（`wb_data` path 依赖 + `ron = "=0.12.3"` + `serde = "=1.0.230"`）、`src/main.rs`（§2.7 拟议 schema 镜像类型 + `deny_unknown_fields` + 规则检查 + `wb_data::validate::{validate_effect, validate_condition}`）、`content_registry_snapshot.ron`（content-batch2 @ `4a60c5f` 的 `registry.ron` 基线快照）。
- 运行：`CARGO_TARGET_DIR=E:/rust/target/ae-verify cargo run --offline --manifest-path synthesis/qa/abilities_effects_verify/Cargo.toml`（target 在仓外，不写入 game 仓）。
- 输出（存档 `synthesis/qa/abilities_effects_verify_output.txt`）：
  - `parse: OK StatusEffectDef=30 AbilityDef=16 SpellDef=4 DiseaseDef=4 SpreadDef=7 total=61`
  - `schema checks: errors=0 warnings=2`（`swamp_flux`/`corpse_rot` 的 `Vector(locust/bat)` 物种存在但 content-batch2 尚未打 `vector` 标签）
  - `wb_data validate_effect/validate_condition: errors=0 warnings=0`（merged registry：tags 125 / status 94 / events 64 / items 89 / weather 17 / intents 29 / states 18 / biomes 37；物种 121）
  - `content-batch2 status_effects: 39 项，未覆盖 = 0`；`§3 92 表中 content-batch2 registry 尚未登记的: 53 项`
  - `RESULT: PASS 61/61 parsed; 0 error`
- 说明：`wb_data` main 尚无四类 Def + `SpreadDef` 类型，故「解析通过」= RON 语法 + §2.7 拟议字段表 + 真实 `Effect`/`Condition`/`DmgType`/`Dice`/`Q12`/`Role`/`Selector`/`Cmp` 原子全部反序列化成功；「校验通过」= `wb_data` 真实校验函数逐原子 0 error。
- 并发注意：`content-batch2-fix` 正在给 `Registry` 增加 `auras` 字段（`content/registry.ron:22`），`wb_data::Registry` 尚不识别 → 工具以快照为基线、live registry 解析失败时记 NOTE 跳过（结果确定性）。

## 7. 待 content-batch2-fix / 后续合并（本子进程未改 game 仓）

详见文档 §8.7 与 `synthesis/qa/content-abilities-effects-registry-addendum.md`：

1. `registry.status_effects` +53（+2 过渡别名 `trample`/`surprise`）；`tags` +34（83+34=117 ≤ 128）；`intents` +4；`states` +3；`events` +17。
2. 给 `locust`/`bat` 补 `Tag("vector")`（验证工具 2 warning）；待新增物种 `mosquito`/`fly`/`flea`/`slime`/`steam_cloud`（`fire_burst` 建议改事件）。
3. 待新增 `Job(healer)`（总表已有）；8 座仪式建筑 `sun_altar`/`tide_shrine`/`grove_shrine`/`dragon_shrine`/`stone_ring`/`deep_pit`/`cemetery`/`rift_stone`；待新增物品 `potion_heal`/`herb_antidote`/`potion_fever`/`potion_antidote`。
4. `Registry.auras` 字段与 `wb_data::Registry` 同步（或 content 侧回退）。
5. 20 章 R2 建议同步 `rules.sample.ron` R-36（`trample`→`frenzied` 或 `ApplyEffectTo(Other, "trampled", …)`）与 R-49（`surprise`→`ApplyEffectTo(Other, "surprised", …)`）。
6. `wb_data` 侧落地 R0 v0.4 四类 Def + `SpreadDef` + `remove_events`/`trigger_events`/`SpreadTrigger`（§2.7）。

## 8. 改动文件清单（docs 仓）

- 修改：`synthesis/blueprint/CONTENT_ABILITIES_EFFECTS.md`（v1.1，1213 行 / 约 17.5 万字符）、`synthesis/blueprint/CONTENT_ABILITIES_EFFECTS-SUMMARY.md`、`synthesis/blueprint/data/abilities_effects.sample.ron`（61 条，775 行 / 47,972 B）、`synthesis/qa/content-review-abilities-effects.md`（追加 §11 修复复核）、`synthesis/qa/content-review-abilities-effects-SUMMARY.md`（追加修复复核段）。
- 新增：`synthesis/qa/content-abilities-effects-fix-log.md`（本文件）、`synthesis/qa/content-abilities-effects-registry-addendum.md`、`synthesis/qa/abilities_effects_verify/{Cargo.toml, src/main.rs, content_registry_snapshot.ron}`、`synthesis/qa/abilities_effects_verify_output.txt`。
- 未改动：`rules.sample.ron`、`creatures.sample.ron`、`lore.sample.ron`、`items_buildings_tech.sample.ron`、`SHARED_CONTEXT.md`、草案章节、`game/`、`game-worktrees/content-batch2/`。

> 并发提交说明：本次改动在完成瞬间被主进程的 state-steward 并发提交 `05f7c85`（`chore(state): record D43 MVP_SCOPE_TRIAGE ruling — freeze 24 CUT items, priorities, §8.7`）一并收入；本子进程随后以任务要求的提交信息 `fix(content): abilities/effects QA fixes (...)` 追加本说明性提交，内容与 `05f7c85` 中对应文件一致（无冲突、无覆盖他人改动）。
