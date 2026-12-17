# 《新世界盒》状态效果 · 能力 · 法术 · 疾病内容设计（CONTENT_ABILITIES_EFFECTS）

> 版本：v1.1（2026-12-18 修订；v1.0 同日前稿）｜定位：蓝图第 20 章内容资产扩展（状态/能力/法术/疾病），不改蓝图正文，供 20/21/15/05/06 章 R2 融合与 `wb_data` 内容加载。
> 配套样例：`synthesis/blueprint/data/abilities_effects.sample.ron`（**61 条** = StatusEffectDef 30 / AbilityDef 16 / SpellDef 4 / DiseaseDef 4 / SpreadDef 7；由 `synthesis/qa/abilities_effects_verify` 用 `wb_data` 真实 DSL 原子解析并校验：**61/61 通过、0 error、2 warning（待 content 侧补 `vector` 标签）**）。
> 上游依据：`CONTENT_BESTIARY_EXPANDED.md`、`CONTENT_WORLD_LORE.md`、`CONTENT_BUILDINGS_ITEMS_TECH.md`、`data/{rules,creatures,lore,items_buildings_tech}.sample.ron`、草案 `20-内容数据大全-生物图鉴与交互规则`（§3.2 Effect 原子、§5.1 `SpreadDef`、§8.4 命名）、草案 `21-天气灾害与神话神力`（§4.3 `PlagueStrain`、`BlessingDef`、§4.4 `DoomDef`、41+E 神力）、专题 15 冲突 8（`StatusEffectDef` 建议字段）、`SHARED_CONTEXT.md`（A-01…A-03、M-01/M-04/M-07/M-08）；游戏仓 `game` main：`crates/wb_data/src/dsl/atoms.rs`（`Effect`/`Condition` 单一真源）、`schema/creature.rs`（`DmgType`/`Dice`）、`q12.rs`、`validate.rs`；内容包 `game-worktrees/content-batch2/content/`（`registry.ron`、`rules/`、`creatures/batch2/`，只读）。
> 口径声明：全部数值为 `[设计初值]`（v1.1 已按 content-batch2 生物 HP 量级重标 DoT/HoT）；引用既有 id 处标「已引用」；新增处标「新增」；本文件不修改 `rules.sample.ron` / `creatures.sample.ron` / `lore.sample.ron` / `content/`。
> 修订说明（v1.1）：按审校 `synthesis/qa/content-review-abilities-effects.md`（P0×3 / P1×8 / P2×13）修复：原子方言 100% 对齐 `wb_data::dsl::atoms`；补 `enraged`/`frenzied`/`soothed`/`marked`/`trampled`/`surprised` 六态并对齐 content-batch2 registry；字段对齐 `loc`/`Modifier`；修 `cleanse`/`phoenix_rebirth`/`trample` 语义 bug；重标 DoT/HoT；补 registry 增补清单；新增 §2.7 拟议 schema 与 §8.7 增补/迁移清单；逐条见 `synthesis/qa/content-abilities-effects-fix-log.md`。

## 0. 一句话结论与范围

本稿把散落在 96 条规则（`rules.sample.ron`）、62 条物种样例（`creatures.sample.ron`）、12 条祝福/诅咒（`lore.sample.ron`）与 21 章瘟疫表中的状态、能力、法术、疾病引用一次性收口为可加载的数据定义：**StatusEffect 92 条**（已引用 50 个 id：48 直接命中 + 2 经迁移映射 `trample→trampled`、`surprise→surprised`；新增 42 条；覆盖物理/精神/疾病/元素/祝福/诅咒/环境/社会 8 类；**游戏内容包 content-batch2 引用的 33 个 id 33/33 覆盖**，含原缺 `enraged`/`frenzied`/`soothed` 与 registry 漂移 `trampled`/`surprised`/`marked`）、**Ability 72 条**（必含 `fire_breath` 与 `cleanse`，按主动/被动/反应/光环 4 类，分吐息元素/近战战技/神话神使/被动光环反应/智慧种族/自然特殊 6 族）、**Spell/Ritual 24 条**（生物/文明侧施法，与 21 章 41+E 神迹严格分层）、**Disease 12 条**（`PlagueStrain` 字段与 21 §4.3 原值对齐、`SpreadDef` 引用与 20 §5.1 对齐，含既有 `red_fever` 赤热疫）。同时给出命名规范、加载期校验（SE-V/AB-V/SP-V/DI-V）、`wb_data` 真实解析/校验结果、与现有内容的对齐表、registry 增补清单与迁移映射、以及 28 条验收测试项（AE-T01…T28，其中 AE-T01/AE-T02 已运行）。

**边界一句话**：状态效果（`StatusEffectDef`）= 挂在个体/格上的有期限修饰与周期效果；能力（`AbilityDef`）= 生物个体主动/被动/反应/光环行为；法术与仪式（`SpellDef`）= 生物/文明侧消耗个人或聚落资源的小范围施法；疾病（`DiseaseDef`）= `PlagueStrain`（21 章聚落级参数）+ `SpreadDef`（20 章传播规则）+ 症状状态链；神迹（21 章 `PowerOp` 41+E、`BlessingDef`、`DoomDef`）= 神明/信仰/末日通道，**本稿不新增、不替代、不直接调用**。

## 1. 口径与边界

### 1.1 时间、单位与定点口径（与 A-03 / DR-05 一致）

| 口径 | 值 | 说明 |
|---|---|---|
| 模拟帧 | 10 tick/s | 所有 `duration_ticks` / `cooldown` / `cast_time` 均以 tick 计；`10 tick = 1 秒` |
| 结算节拍 `period_ticks` | `None` \| `10` \| `20` \| `40` | `Some(10)` = 1 秒节拍（DoT/HoT 默认）；`Some(20)` = 2 秒节拍；`Some(40)` = 账期周期（与月/经济周期一致，M-07-2）；`None` = 事件驱动（`tick_effect` 必须为空） |
| 年/季 | 400 tick / 100 tick | 仅作时长换算参考；`duration_ticks: 400` ≈ 1 年 |
| 格距 | 1 格 = 4 m | 所有 `range_cells` / `radius` / `Cone` 均为格；概率门 `p = v(m/s)/40`（A-03） |
| Q12 | 4096 = 1.0 | 概率/速率字段写十进制小数（`Chance(0.25)`、`ApplyEffect(id, 0.5, 40)` 编译期 ×4096）；`Modifier` 的 `Mul` 写 **Q12 raw bits**（`4096 = 1.0×`、`3584 = 0.875×`、`4352 = 1.0625×`、`5120 = 1.25×`），`Add`/`Set` 写整数 |
| 千分比 | `_permille` 后缀 | `lethality_permille`、`infectivity` 等取 0..=1000‰（21 章 V21-05） |
| 无期限 | `duration_ticks: 0` | 仅由 `remove_conditions`/`remove_events` 或 `dispel_by` 移除（如 `carrier_plague`、`parasites`） |
| 伤害通道 | **10 通道**（`wb_data::DmgType`） | `Bash / Pierce / Cut / Fire / Ice / Poison / Magic / Holy / Lightning / Water`（`creature.rs:161-216`，无 `rename_all`，RON 写枚举标识符如 `Damage(Fire, 1)`）；`registry.damage_types` 10 项。`CreatureDef.armor` 当前仅 8 字段（`bash..holy`），`Lightning`/`Water` 抗性走规则 `Resist`/`DamageType` 条件，`armor[8]` 扩展列为 R0 v0.4 待办 |

### 1.2 四类内容与唯一 owner 边界

| 内容 | 定义文件（建议） | 语义 owner | 运行期权威 | 与相邻章接口 |
|---|---|---|---|---|
| `StatusEffectDef` × 92 | `data/status_effects.ron` | 20 章（本稿扩展） | `wb_sim` 阶段 6 `EffectQueue` 施加与 tick 结算 | 15 章伤害/健康（`DamageEvent` 定点管线）、05 章状态表、21 章天气/灾害施加环境状态 |
| `AbilityDef` × 72 | `data/abilities.ron`（按族分文件） | 20 章（本稿扩展） | 规则 `Event("ability:<id>")` 与 `trigger_events` 触发；效果只入 `EffectQueue` | 20 章 `CreatureDef.signature_abilities[]`、05 章 `StateTableDef`、06 章 `JobKind`/`Person` 技能 |
| `SpellDef` × 24 | `data/spells.ron` | 20/06/08 共享（本稿定义） | 06 章个人施法 / 07 章建筑仪式 / 08 章聚落账本 | 与 21 章 `PowerOp` 分层（§1.3）；不写 `FaithWorld`，仅 `Emit` 既有事件供 21 章 ritual 钩子 |
| `DiseaseDef` × 12 | `data/diseases.ron` | 21 章 `PlagueStrain` 语义 + 20 章 `SpreadDef` 传播 | 21 章 `HAZARD` 系统（聚落级 `PlagueRun`）+ 20 章规则（个体级） | 06 章 `DiseaseStat{infected_permille,recovered_permille,strain}`；08 章 `medicine` 科技；09 章 `potion_*` |
| `PowerOp` 41+E / `BlessingDef` / `DoomDef` | `data/powers.ron` / `blessings.ron` / `dooms.ron` | 21 章（本稿不碰） | `CommandKind::Power(PowerOp)` 唯一通道 | 本稿只引用其产出（如 `blessed_land` 可由 21 章 `bless`/`blessed_land` 施加，但本稿不定义神力） |

### 1.3 法术 vs 神迹 vs 祝福 vs 末日：边界表（硬约束）

| 维度 | Spell / Ritual（本稿 §6） | 神迹 `PowerOp`（21 章 41+E） | 祝福/诅咒 `BlessingDef`（21 §4.3） | 末日 `DoomDef`（21 §4.4） |
|---|---|---|---|---|
| 发起者 | 生物个体 / 职业 / 建筑（`caster: Creature\|Job\|Building`） | 玩家（`Issuer::Player`）或信仰自动奇迹（`origin=Faith`） | 神祇/信仰经 `PowerOp::Bless/Curse` 授予 | 玩家 `doom_start` 或世界规则（`auto=false` 默认关） |
| 通道 | 生物/文明动作 → `EffectQueue` | `CommandKind::Power(PowerOp)`，可预览/可回滚/可回放 | `Modifier{blessing,scope,expires,stacks,source,hops_left}` | `Stage{after_ticks, ops:[PowerOpSpec]}` 序列 |
| 成本 | 个人 `Mana/Stamina/Energy/Hp` 或聚落实物 `Items`（走 07 `custody`） | 默认 free（21 §5.3），受冷却/阈值约束 | 神恩 `favor` 阈值触发 | 满足 `requires` 谓词 |
| 作用范围 | 单体/小范围：`range_cells ≤ 8`；Spell `Circle/Aura radius ≤ 3`；Ritual `≤ 4`；`Cone ≤ 35°` | 全局/区域/任意 `radius`，可改天气/灾害/聚落人口 | `scope: Person\|Settlement\|Cell`，时长 600–1600 tick | 全图多阶段（`after_ticks` 总和 ≤ 12000） |
| 能否改天气/海平面/末日 | **否**（不得调用 `Weather/Hazard/Doom` 通道；不得 `SetWeather`） | 是（`rain/heatwave/tsunami/...`） | 否 | 是（只经 `PowerOpSpec`） |
| 产出 | 状态效果、伤害/治疗、`Spawn`（小规模，count ≤ 4）、`Spread`（`fire/disease/culture/corruption` 通道，≤3 格） | 天气、灾害、人口、神力、召唤神话 | `Modifier` 修饰（`GrowthMult/DefenseMult/...`） | 末日阶段 + 编年史 + 预兆 |
| 对聚落级瘟疫 | 只能清个体 `plagued`（`max_infected` 预算内） | `heal` 可直接结束 `PlagueRun`（21 §3.9） | `DiseaseResist` 修正传播/致死 | `plague` 阶段可投放 `PlagueStrain` |
| 越界判定 | 校验器拒绝含 `SetWeather/Doom/SeaLevel` 或超范围（Spell `Circle/Aura radius > 3`、Ritual `> 4`、`range_cells > 8`、`Spawn count > 4`）的 `SpellDef` | — | — | — |

### 1.4 命名规范（与 20 §8.4 / ART-P / AUDIO_PLAN 一致）

- **id**：一律小写 `snake_case`；状态/能力/疾病 `^[a-z][a-z0-9_]{1,31}$`（≤32 字符）；法术/仪式 `^[a-z][a-z0-9_]{1,39}$`（≤40 字符）；通名不用专名、不用 `mob_01` 占位。
- **能力与规则事件**：`AbilityDef.id` 为 `snake_case`（如 `fire_breath`），规则/状态表中的事件名固定为 `Event("ability:<id>")`（已有 `ability:fire_breath`、`ability:cleanse` 即此映射；`creatures.sample.ron` 的 `AbilityDef(id: "fire_breath", ...)` 与之一致）。**不**在 `id` 字段里写冒号。反应型能力的触发事件写入 `trigger_events: Vec<String>`（须登记在 `registry.events`）。
- **法术/仪式**：`spell_<school>_<verb>` / `ritual_<noun>`（如 `spell_healing_light`、`ritual_hearth_renewal`）。
- **疾病**：`<snake>`（与 21 章 `PlagueStrain.id` 相同，如 `red_fever`）。
- **图标**：状态 `icon_status_<id>`、能力 `icon_ability_<id>`、法术/仪式 `icon_<id>`（`icon_spell_healing_light` / `icon_ritual_hearth_renewal`，避免 v1.0 的 `icon_spell_spell_*` 双前缀）、疾病 `icon_plague_<id>`（与既有 `icon_plague_red_fever` 同风格）；归 `icon_registry.ron` 三向覆盖（ART-T06/T18）。
- **音效 cue**：只用 `AUDIO_PLAN.md` 已有前缀：`cr_*`（生物）、`hum_*`（人类/文明）、`pwr_*`（神力/施法）、`wx_*`（天气/灾害）、`stg_*`（阶段）；新能力优先复用通用 cue，不新造前缀；样例引用的 13 个 cue 全部存在于 `AUDIO_PLAN.md` 与游戏 `crates/wb_render/src/audio/table.rs`。
- **动画事件**：`animation_event` 记法 `"<anim>@<frame>"`（10 fps；与 `ART_CONTENT_PIPELINE_PLAN.md` §2.2 对齐：施法帧 `cast@1`、发射帧 `projectile@2`、`fight` 5 帧版命中帧 `hit@2`、`dead` 末帧 `corpse`；被动/光环为 `"none"`）。
- **本地化**：对齐 `wb_data` 的 `loc: Option<String>` 约定（`CreatureDef.loc`/`GoodDef.loc` 同款）；缺省派生 `status.<id>` / `ability.<id>` / `spell.<id>` / `disease.<id>`；中英文名在本地化表 `locales/zh-CN.ron`、`locales/en.ron`（键 `<loc>.name` / `<loc>.desc`）；本稿各表「中文」列即 `locales/zh-CN.ron` 的 `<loc>.name` 来源，中文名 **2–4 字**（对齐 20 §8.4；92 个中文名均 2–4 字），英文名 Title Case。
- **互斥/冲突**：`conflicts_with` 只列状态 id（不含 trait）；`immunity_tags` 只列 `registry.tags` 中存在的标签（`CreatureDef.tags` 或 §8.7 增补词表；`myth.immune[]` 是伤害通道 `DmgType` 不是标签）。

### 1.5 LOD 与性能口径

| LOD | 状态/能力执行方式 | 预算备注 |
|---|---|---|
| LOD3（英雄/神话，≤29 种） | 逐个体完整结算；`tick_effect` 按 `period_ticks`（10/20/40）；光环每 20/40 tick；状态表事件驱动 | 单个体状态 ≤12 条；每 tick 每实体效果原子 ≤8；不计入 LOD0/1 扫描 |
| LOD2（个体，≈111 种） | 逐个体结算，但 `tick_effect` 统一按 `period_ticks` 或 4–10 tick 分频；能力经 `Event("ability:<id>")` 或 `trigger_events` 触发 | 状态只对活跃个体；光环只对活跃块内实体 |
| LOD1（群体/军队，≈42 种） | 不逐个体挂状态；用群体修正（如 `rally`→军团士气 +10%、`plagued`→聚落 `DiseaseStat` 感染率）；能力折叠为 40 tick 周期摘要 | 由 `GroupAgent`（owner 06）在 40 tick 账期结算 |
| LOD0（物种目录，≈19 种） | 只保留 `carrier_plague` 等区域感染计数与 `DiseaseStat`；不执行 `StatusEffectDef` | 只扫活跃感染源集合（`max_infected` 上限） |

- 执行顺序（写死）：`施加检查（免疫 tags → 抗性通道 → 互斥裁决）→ on_apply → 每 tick/period tick_effect → 到期或 remove_conditions/remove_events → on_expire`；`on_apply` 与 `on_expire` 的 `Add/Mul` 必须可逆配对（15 章附录 A.2 校验规则）。所有效果只入 `EffectQueue`（阶段 6 按 `(priority DESC, rule_id ASC, subject_id ASC, target_id ASC)` 应用）。
- 随机：`tick_effect` 中的 `Chance(p)` 与 `Spread` 使用 `stream(seed, SystemId::PLANNING, subject, tick, SALT_RULE(rule_id))` 同源独立流；禁止 `HashMap` 迭代序（草案 20 §3.3）。
- 确定性：状态列表按 `(effect_id ASC)` 稳定排序；`Stack` 层数进 `world_hash`；`period_ticks` 只影响结算节奏，不改变结果分布。

## 2. `StatusEffectDef` Schema

### 2.1 字段表（与 `wb_data` 对齐后的拟议字段；见 §2.7）

| 字段 | 类型 | 默认/范围 | 约束与语义 |
|---|---|---|---|
| `id` | `String`（`EffectId`） | 必填 | `^[a-z][a-z0-9_]{1,31}$`；全局唯一；存档/事件/Mod 只用它 |
| `loc` | `Option<String>` | 缺省派生 `status.<id>` | 对齐 `wb_data` 的 `loc` 约定（`CreatureDef.loc`/`GoodDef.loc`）；显式写出时须等于 `status.<id>`；中英文名归本地化表 `locales/{zh-CN,en}.ron`（`<loc>.name`/`<loc>.desc`） |
| `category` | `EffectCategory` | 必填 | 闭集 8 类：`Physical \| Mental \| Disease \| Elemental \| Blessing \| Curse \| Environment \| Social` |
| `stacking` | `Stacking` | 必填 | `Refresh`（刷新时长，不叠层）\| `Stack`（叠层至 `max_stacks`）\| `Unique`（重复施加无效） |
| `max_stacks` | `u8` | 1..=9 | `Refresh`/`Unique` 恒为 1；`Stack` 的每层修饰线性叠加（`Mul` 逐层相乘或按定义表，默认逐层乘） |
| `duration_ticks` | `u32` | 0..=9600 | 0 = 无期限（仅由 `remove_conditions`/`remove_events`/`dispel_by` 移除）；常规 15–4800；`400` ≈ 1 年 |
| `period_ticks` | `Option<u16>` | `None` \| `Some(10)` \| `Some(20)` \| `Some(40)` | `Some(10)` 秒级 DoT/HoT、`Some(20)` 2 秒级、`Some(40)` 账期/聚落级；`None` = 事件驱动（`tick_effect` 必须为空；`tick_effect` 非空必须 `Some(...)`，SE-V13） |
| `modifiers` | `Vec<Modifier>` | `[]` | 见 §2.3；`Modifier(stat: String, op: ModOp, value: i32)`；只读修饰，不改写基础属性 |
| `on_apply` | `Vec<Effect>` | `[]` | `wb_data::dsl::atoms::Effect`（单一真源）；施加时入 `EffectQueue` |
| `tick_effect` | `Vec<Effect>` | `[]` | 每 `period_ticks` 结算；DoT/周期治疗/传播掷骰 |
| `on_expire` | `Vec<Effect>` | `[]` | 到期或移除时执行；与 `on_apply` 可逆配对（加载期校验） |
| `remove_conditions` | `Vec<Condition>` | `[]` | `wb_data::dsl::atoms::Condition` 子集（`InWater`/`Weather("rain")`/`Hunger(Gt(0.30))`/`HealthPct`/`PackSize`/`Season`/`InBiome`/`Dist`/`Not`/`Any`/`All` 等）；`OnExpire` 隐式总存在；**不得写 `Event(...)`/`Cleanse`**（见 `remove_events`/`dispel_by`） |
| `remove_events` | `Vec<String>` | `[]` | **schema 待扩展（R0 v0.4 候选）**：事件驱动移除（如 `["damaged"]` 表示被击醒）；每个事件名须登记在 `registry.events`；`wb_data::Condition` 无 `Event` 变体，故独立成字段 |
| `immunity_tags` | `Vec<String>` | `[]` | 目标携带任一标签即免疫施加（如 `fire_immune`/`undead`/`construct`）；标签须在 `registry.tags` 登记 |
| `conflicts_with` | `Vec<String>` | `[]` | 互斥：施加时若对方存在，按 `category` 优先级裁决（Blessing > Curse；新效果胜出移除旧；同族新胜出），并记 `Event("effect_conflict")`（§8.7 登记） |
| `resist_channel` | `Option<DmgType>` | `None` | 10 通道之一（`Bash/Pierce/Cut/Fire/Ice/Poison/Magic/Holy/Lightning/Water`）；`None` = 不可抵抗；目标 `armor[ch]`（8 通道）≥100 免疫、≤-20 易伤；抗性减免 `p' = p × (100 − armor[ch])/100` |
| `contagion` | `Option<String>` | `None` | 引用 20 §5.1 `SpreadDef.id`（如 `plague_contact`）；只在 `triggers` 事件上掷骰，不每 tick 全量扫描 |
| `dispel_by` | `Vec<DispelTag>` | `[]` | 闭集：`Cleanse \| Purify \| Antidote \| Bandage \| Warm \| Dry \| Extinguish \| Calm \| Curse \| Rest \| PlagueDoctor` |
| `source_tags` | `Vec<String>` | `[]` | 来源标签（`fire`/`disease`/`curse`/`fear`/`ritual`…），用于 UI 来源展示与 `HasEffect` 统计 |
| `icon_id` | `Option<String>` | 缺省派生 `icon_status_<id>` | 显式写出时须等于 `icon_status_<id>`（SE-V01）；归 `icon_registry.ron` |
| `lod_min` | `u8` | 0 | 0..=3；低于该 LOD 不逐个体结算（0 = 所有 LOD；光环/环境类默认 1） |

> 与专题 15 附录 A.2 的关系：保留 `id/category/stacking/duration_ticks/max_stacks/on_apply/tick_effect/on_expire/resist_channel/contagion/dispel_by/visual` 全部字段；本稿把 `name_zh/name_en/loc_key/visual` 统一为 `loc` + `icon_id`（对齐 `wb_data` 的 `loc` 约定与 `icon_registry.ron`）；`category` 扩为 8 类；新增 `period_ticks/remove_conditions/remove_events/immunity_tags/conflicts_with/source_tags/icon_id/lod_min`；`conflicts_with/suppressed_by` 采用 15 章冲突 8 裁决，`suppressed_by` 合并进 `immunity_tags`（目标标签豁免）不另设字段。

### 2.2 堆叠三模式与时长语义

- **Refresh**：重复施加只把 `remaining_ticks` 重置为 `duration_ticks`（不叠层）；用于 `burning` 之外多数「同一时刻只应有一份」的状态（`plagued`、`feared`、`blessed`）。
- **Stack**：重复施加 `stacks = min(stacks + 1, max_stacks)` 并刷新时长；每层 `Mul` 逐层相乘、`Add` 逐层相加；用于 `burning(3)`、`poisoned(5)`、`bleeding(5)`、`pack_fervor(3)` 等。
- **Unique**：已存在时重复施加直接丢弃（不刷新、不叠层）；用于 `torpor`、`stealthed`、`cursed`、`carrier_plague`、`last_stand` 等。
- **时长**：`duration_ticks = 0` 表示无期限；`remove_conditions` 每 tick 短路检查（仅对活跃个体）；`remove_events` 在 `EffectQueue` 阶段 6 后、状态结算前评估事件名，保证「眩晕被击醒」当 tick 生效。
- **免疫与互斥优先级**：`immunity_tags`（目标标签）→ `resist_channel`（掷骰抵抗）→ `conflicts_with`（移除旧状态）→ 施加。互斥移除旧状态时触发旧状态 `on_expire`（不触发 `dispelled` 日志）；同 tick 多状态施加按 `(rule_id, subject_id, target_id)` 全序。
- **周期状态**：`period_ticks: Some(40)` 用于环境/聚落类与账期结算（`blessed_land`、`fertile_ground`、`blighted`、`corrupted`、`regrowing`、`wasting`、`fever`、`blessed` 等）；`Some(10)`/`Some(20)` 用于个体 DoT/HoT（`burning`、`bleeding`、`poisoned`、`chilled`、`freezing`、`plagued` 等），与 08 经济/06 健康账期对齐，避免每 tick 扫描。

### 2.3 `Modifier` 词表与整数 / Q12 语义

`Modifier(stat: String, op: ModOp, value: i32)`；`ModOp = Add | Mul | Set`。`stat` 为字符串（闭集见下表，加载期 SE-V04 校验；R0 v0.4 不引入 30+ 变体枚举）。`value` **固定为 `i32` raw bits**：`Add` = 整数点数（与 `armor[8]`/`morale` 同量纲）；`Mul` = Q12 倍率（4096 = ×1.0，`0..=8192` = 0..=2.0×）；`Set` = 覆盖（仅允许 `speed_mul=0`、`hunger_rate_mul=0`、`thirst_rate_mul=0` 的「定死」语义，移除时恢复原值）。

> **禁止把 `value` 改成 `Q12` 类型**：`wb_data::q12::Q12` 的 `Deserialize` 把整数字面量按倍数 ×4096（`q12.rs:99-104`：`2` → `8192`），若字段改为 `Q12`，样例 `value: 5120` 会被当成 5120.0×（不报错但语义错乱）。R0 v0.4 定死为 `i32` raw bits；若未来改为 `Q12`，样例与表格必须同步改写为小数（`1.25`）并全量回归。

| `stat` 闭集 | 量纲 | 作用点 | 与既有字段对齐 |
|---|---|---|---|
| `speed_mul` | Q12 | 移动/攻击间隔倍率 | 草案 20 `locomotion.walk/run` |
| `attack_mul` / `attack_add` | Q12 / 整数 | 伤害倍率 / 命中加值 | `AttackDef.dmg` 结算 |
| `defense_mul` / `armor_add` | Q12 / 整数 | 受伤倍率 / 护甲通道加值（i16） | `armor[8]`（−100..=100） |
| `accuracy_add` / `dodge_add` | 整数（−100..=100） | 命中 / 闪避加值 | `AttackDef.accuracy`（Q12 概率） |
| `sight_mul` / `hearing_mul` / `stealth_add` | Q12 / Q12 / 整数 | 感知 / 听觉 / 潜行 | `perception.*` |
| `morale_add` / `courage_mul` / `luck_permille` | 整数 / Q12 / 千分比 | 士气 / 勇气 / 幸运 | 06 章 `morale`、`temperament.courage`；`LuckPermille(1100)`（lore） |
| `health_regen_per_40t` | 整数（每 40 tick 点） | 生命回复速率 | 15 章 `health_regen` |
| `hunger_rate_mul` / `thirst_rate_mul` / `energy_regen_mul` | Q12 | 需求速率 | `CreatureDef.hunger_rate`（`hunger_rate`/`thirst_rate` 无后缀写法作废，统一 `*_mul`） |
| `work_speed_mul` / `trade_mul` | Q12 | 劳动/贸易效率 | 06/07/08 章 |
| `growth_mul` / `fertility_mul` | Q12 | 作物/植被生长、土地肥力 | `BlessingDef` 同名修饰（`GrowthMult(1100)`/`FertilityMult(1100)`） |
| `fire_resist_add` / `cold_resist_add` / `poison_resist_add` / `disease_resist_add` / `holy_resist_add` / `dmg_taken_mul` | 整数 / Q12 | 通道抗性加值（−100..=100）/ 通用受伤倍率 | `FireResist(300)`/`DiseaseResist(200)`（lore 千分比风格：300 = +30 通道点） |
| `dodge_*` / `stun_immune` 等旗标 | — | 旗标用 `Add(1)` 或 `immunity_tags` 表达，不另造 stat | — |

> 说明：`lore.sample.ron` 的 `BlessingDef.modifiers`（`DefenseMult(1100)`、`DiseaseResist(200)`、`SightMult(1150)`、`SailSpeed(1100)`、`LuckPermille(1100)`）与本表同一整数/Q12 词汇，仅写法为紧凑枚举；`wb_data` 加载时统一归一为 `Modifier(stat, op, value)`，其中 `*Mult` → `op: Mul`，`*Resist`/`*Permille` → `op: Add`（`DiseaseResist(200)` = `disease_resist_add +20` 通道点）。

### 2.4 执行语义（写死）

1. **施加**：`TryApplyEffect(subject, id, prob_q12, duration_ticks)` → `Chance(prob_q12)` 掷骰 → `immunity_tags` 命中则拒 → `resist_channel` 命中则按 `armor[ch]` 减免 → `conflicts_with` 移除旧状态 → `on_apply` 入队 → 挂载/叠层/刷新。`duration_ticks` 参数优先于定义默认（规则里 `ApplyEffect("burning", 0.5, 40)` 的 40 即本次时长）。
2. **每 tick / 周期**：按 `period_ticks` 分频（`Some(10|20|40)`）；`tick_effect` 内 `Damage/DamageDice/Heal/ApplyEffect/Spread/PushIntent/ForEach/If` 只入 `EffectQueue`，不直接写世界；`Log(scope, key)` 的 `scope` 只能是 `rule|myth|event|disease|faith`（`validate.rs:2581-2590`；状态生命周期日志用 `"event"`）；`Spread(channel, r, rate)` 的 `channel` 只能是 `fire|disease|culture|corruption`（`validate.rs:2554-2560`）。
3. **移除**：到期或 `remove_conditions` 命中或 `remove_events` 命中或 `dispel_by` 匹配 → 执行 `on_expire`（可逆配对）→ 清层数 → 发 `Event("effect_expired")`（供 R-42 疫后免疫、R-78 等监听）。
4. **死亡/转化**：主体 `Kill` 后本 tick 不再结算其状态；`Transform`/`SpawnCorpseVariant` 时按 `source_tags` 决定状态是否迁移（默认不迁移，仅 `disease` 类由 `SpreadDef` 的 `on_infect` 重新施加）。
5. **LOD 降级**：低于 `lod_min` 的个体不挂状态，改由群体摘要/`DiseaseStat` 表达；`HasEffect` 查询在 LOD1 回退为群体修正查询（见 §1.5）。
6. **确定性**：所有随机取 `stream(seed, PLANNING, subject, tick, SALT_RULE(rule_id))`；状态集合按 `effect_id` 升序迭代；`Stack` 层数与 `remaining_ticks` 入 `world_hash`（12 章段 7/段 12）。

### 2.5 RON 示例（摘自 `data/abilities_effects.sample.ron`，wb_data 真实原子）

```ron
StatusEffectDef(
  id: "burning", loc: "status.burning", category: Elemental,
  stacking: Stack, max_stacks: 3, duration_ticks: 40, period_ticks: Some(10),
  modifiers: [Modifier(stat: "morale_add", op: Add, value: -10)],
  on_apply: [Log("event", "status.burning.apply")],
  tick_effect: [Damage(Fire, 1), If(Chance(0.25), Spread("fire", 1, 0.08), NoOp)],
  on_expire: [],
  remove_conditions: [InWater, Weather("rain"), Weather("thunderstorm")], remove_events: [],
  immunity_tags: ["fire_immune"], conflicts_with: ["wet", "chilled", "freezing"],
  resist_channel: Some(Fire), contagion: None, dispel_by: [Extinguish],
  source_tags: ["fire", "dragon", "heatwave"], icon_id: "icon_status_burning", lod_min: 0,
)

StatusEffectDef(
  id: "plagued", loc: "status.plagued", category: Disease,
  stacking: Refresh, max_stacks: 1, duration_ticks: 600, period_ticks: Some(40),
  modifiers: [Modifier(stat: "speed_mul", op: Mul, value: 3328), Modifier(stat: "attack_mul", op: Mul, value: 3584),
              Modifier(stat: "morale_add", op: Add, value: -20)],
  on_apply: [Log("event", "status.plagued.apply")],
  tick_effect: [Damage(Poison, 1), If(Chance(0.0025), Spread("disease", 1, 1.0), NoOp)],
  on_expire: [Log("event", "status.plagued.expire")],
  remove_conditions: [], remove_events: [],
  immunity_tags: ["immune_plague", "undead"], conflicts_with: [],
  resist_channel: Some(Poison), contagion: Some("plague_contact"), dispel_by: [Cleanse, PlagueDoctor],
  source_tags: ["disease", "plague", "contagion"], icon_id: "icon_status_plagued", lod_min: 0,
)
```

### 2.6 加载期校验（SE-V01…SE-V13；启动即失败，报 `file:line:col + path + did_you_mean`）

| 编号 | 规则 |
|---|---|
| SE-V01 | `id` 唯一、正则 `^[a-z][a-z0-9_]{1,31}$`；`icon_id` 若写出须 `== "icon_status_"+id`；`loc` 若写出须 `== "status."+id` |
| SE-V02 | `category` ∈ 8 类；`stacking` ∈ 3 模式；`Refresh/Unique ⇒ max_stacks == 1`；`max_stacks ∈ [1, 9]` |
| SE-V03 | `duration_ticks ≤ 9600`；`period_ticks ∈ {None, Some(10), Some(20), Some(40)}`；`duration_ticks == 0` 必须有非空 `remove_conditions`/`remove_events`/`dispel_by` |
| SE-V04 | `modifiers[].stat` ⊆ §2.3 闭集；`op == Mul` 时 `value ∈ [0, 8192]`（0..=2.0×，Q12 raw bits）；`op == Set` 仅允许 `speed_mul`/`hunger_rate_mul`/`thirst_rate_mul` |
| SE-V05 | `on_apply/tick_effect/on_expire` 只含 `wb_data::dsl::atoms::Effect`（单一真源，M-04）；`ApplyEffect*/RemoveEffect*` 引用的状态 id 必须存在于 §3 表且不得自引用循环（施加链深度 ≤3）；`Log` scope ∈ `rule|myth|event|disease|faith`；`Spread` channel ∈ `fire|disease|culture|corruption`；`Damage/Heal` 量 ∈ [0, 2000]；`Dice(n∈1..=20, sides∈1..=100, bonus∈−50..=200)` |
| SE-V06 | `on_apply` 与 `on_expire` 的 `Add` 等量抵消、`Mul` 互为倒数（Q12 误差 ≤1）；`Set` 仅用于 `speed_mul/hunger_rate_mul/thirst_rate_mul = 0`（移除时恢复原值） |
| SE-V07 | `remove_conditions` 只含 `wb_data::dsl::atoms::Condition`（不得写 `Event(...)`/`Cleanse` 等）；`remove_events` 每项 ∈ `registry.events` |
| SE-V08 | `immunity_tags` ⊆ `registry.tags`；`conflicts_with` 引用 §3 状态表 id 且不得自引用（双向一致或单向显式声明） |
| SE-V09 | `resist_channel` ∈ 10 `DmgType` 或 `None`；`dispel_by` ⊆ 闭集；`contagion` 引用 `SpreadDef.id` 存在且 `channel == Disease` |
| SE-V10 | `source_tags` 非空且 ⊆ §8.7 词表；`loc` 在 `locales/zh-CN.ron` 与 `locales/en.ron` 各有一条（`<loc>.name`/`<loc>.desc`）；`icon_id` 在 `icon_registry.ron` 注册（ART-T06） |
| SE-V11 | `lod_min ≤ 3`；`category ∈ {Environment, Blessing, Curse}` 且 `duration_ticks ≥ 200` 者建议 `period_ticks: Some(40)`（warning） |
| SE-V12 | 8 类每类至少 1 条；已引用 50 个 id（含 2 个迁移别名）与 content-batch2 引用的 33 个 id 必须全部存在（CI 门禁） |
| SE-V13 | `tick_effect` 非空 ⇒ `period_ticks.is_some()`（禁止每 tick 结算 DoT/HoT；性能与平衡双约束） |

### 2.7 拟议 schema（R0 v0.4 候选）与 `wb_data` 对齐说明

**现状（只读核对 `game` main）**：`wb_data` 已有 `CreatureDef` / `RuleDef` / `BiomeDef` / `PowerDef` / `Reaction` / `GoodDef` / `RecipeDef` / `SpeciesPrototype` 与规则 DSL 原子 `Effect`（51 原子 + 组合子）/ `Condition`（51 原子 + 组合子）/ `DmgType` / `Dice` / `Q12` / `Role` / `Selector` / `Cmp` / `Trigger`；**尚无** `StatusEffectDef` / `AbilityDef` / `SpellDef` / `DiseaseDef` / `SpreadDef` 及 `Modifier` / `EffectCategory` / `Stacking` / `DispelTag` / `AbilityKind` / `Cost` / `TargetKind` / `Shape` / `SpellKind` / `SpellSchool` / `Caster` / `PlagueStrain` / `Channel` / `SpreadChannel` / `SpreadProcess` / `SpreadTrigger`。本稿四类 Def + `SpreadDef` 即 **R0 v0.4 候选**；样例 RON 的 `effects`/`tick_effect`/`on_apply`/`on_expire`/`conditions`/`remove_conditions`/`carriers`/`susceptibles`/`on_infect`/`on_recover` 字段全部直接使用 `wb_data` 真实类型，其余为下表拟议类型（字段名与 §2.1/§4.1/§6.1/§7.1 逐字段一致，`#[serde(deny_unknown_fields)]`）。

```rust
// 拟议 R0 v0.4 候选（wb_data::schema::effect 新增模块；字段名与本文档表格一致）
pub struct StatusEffectDef {
    pub id: String, pub loc: Option<String>, pub category: EffectCategory,
    pub stacking: Stacking, pub max_stacks: u8, pub duration_ticks: u32,
    pub period_ticks: Option<u16>, pub modifiers: Vec<Modifier>,
    pub on_apply: Vec<Effect>, pub tick_effect: Vec<Effect>, pub on_expire: Vec<Effect>,
    pub remove_conditions: Vec<Condition>, pub remove_events: Vec<String>,   // 待扩展字段
    pub immunity_tags: Vec<String>, pub conflicts_with: Vec<String>,
    pub resist_channel: Option<DmgType>, pub contagion: Option<String>,
    pub dispel_by: Vec<DispelTag>, pub source_tags: Vec<String>,
    pub icon_id: Option<String>, pub lod_min: u8,
}
pub struct Modifier { pub stat: String, pub op: ModOp, pub value: i32 }       // Mul=Q12 raw bits
pub enum ModOp { Add, Mul, Set }
pub enum EffectCategory { Physical, Mental, Disease, Elemental, Blessing, Curse, Environment, Social }
pub enum Stacking { Refresh, Stack, Unique }
pub enum DispelTag { Cleanse, Purify, Antidote, Bandage, Warm, Dry, Extinguish, Calm, Curse, Rest, PlagueDoctor }

pub struct AbilityDef {
    pub id: String, pub loc: Option<String>, pub kind: AbilityKind, pub cooldown: u16,
    pub cost: Option<Cost>, pub target: TargetKind, pub shape: Shape, pub range_cells: u8,
    pub effects: Vec<Effect>, pub conditions: Vec<Condition>,
    pub trigger_events: Vec<String>,                                         // 待扩展字段
    pub animation_event: String, pub sfx_cue: String, pub tags: Vec<String>,
    pub lod_note: String, pub icon_id: Option<String>,
}
pub enum AbilityKind { Active, Passive, Reaction, Aura }
pub enum Cost { Stamina(u16), Mana(u16), Energy(u16), Hp(u16), Items(Vec<(String, u16)>) }
pub enum TargetKind { #[serde(rename = "Self")] SelfTarget, Ally, Enemy, Ground, Corpse }
pub enum Shape { Single, Melee { reach: u8 }, Line, Cone { deg: u16 }, Circle { radius: u8 }, Aura { radius: u8 } }

pub struct SpellDef {
    pub id: String, pub loc: Option<String>, pub kind: SpellKind, pub school: SpellSchool,
    pub caster: Caster, pub cost: Cost, pub cast_time: u16, pub range_cells: u8, pub shape: Shape,
    pub effects: Vec<Effect>, pub cooldown: u16, pub conditions: Vec<Condition>,
    pub animation_event: String, pub sfx_cue: String, pub boundary_note: String,
    pub tags: Vec<String>, pub icon_id: Option<String>,
}
pub enum SpellKind { Spell, Ritual }
pub enum SpellSchool { Light, Life, Death, Fire, Frost, Storm, Nature, Harvest }
pub enum Caster { Creature(String), Job(String), Building(String) }

pub struct DiseaseDef {
    pub id: String, pub loc: Option<String>, pub strain: PlagueStrain,
    pub channels: Vec<Channel>, pub incubation_ticks: u16, pub course_ticks: u32,
    pub lethality_permille: u16, pub immunity_ticks: u32,
    pub symptoms: Vec<(u32, String, Q12)>, pub spread_ids: Vec<String>,
    pub on_recover: Vec<Effect>, pub on_death: Vec<Effect>,
    pub icon_id: Option<String>, pub tags: Vec<String>,
}
pub struct PlagueStrain { pub id: String, pub name: String, pub lethality: u16, pub infectivity: u16,
    pub distant_infectivity: u16, pub base_lethality_speed: u16, pub limit_ticks: u32,
    pub immunity_ticks: u32, pub icon: String }
pub enum Channel { Contact, Air { radius: u8 }, Water, Soil, Food, Vector(String), Caravan }

pub struct SpreadDef {
    pub id: String, pub channel: SpreadChannel, pub carriers: Vec<Condition>,
    pub susceptibles: Vec<Condition>, pub process: SpreadProcess, pub radius: u8,
    pub rate_per_tick: Q12, pub triggers: Vec<SpreadTrigger>, pub resist_channel: Option<DmgType>,
    pub resist_reduces: bool, pub on_infect: Vec<Effect>, pub on_recover: Vec<Effect>,
    pub max_infected: u32,
}
pub enum SpreadChannel { Disease, Fire, Culture, Corruption }
pub enum SpreadProcess { Contact, Air { radius: u8 }, Water, Soil, Event }
pub enum SpreadTrigger { Contact, Attack(String), Event(String) }            // 待扩展：wb_data::Trigger 无 Attack
```

**schema 待扩展 / 兼容处理清单**：

| 项 | 现状（wb_data main） | 本稿处理 |
|---|---|---|
| 四类 Def + `SpreadDef` 类型 | 未定义 | 拟议 R0 v0.4 候选（本节）；样例由 `synthesis/qa/abilities_effects_verify` 以镜像类型 + 真实 DSL 原子验证 61/61 通过 |
| 事件驱动移除 | `Condition` 无 `Event(...)` 变体（只有 `EventArg`/`EventArgEq`） | 新增 `StatusEffectDef.remove_events: Vec<String>`（值 ∈ `registry.events`）；`remove_conditions` 仅用真实 `Condition` |
| 能力触发事件 | `Condition` 无 `Event` | 新增 `AbilityDef.trigger_events: Vec<String>`（反应型能力：`damaged`/`ate`/`sense`/`would_die`/`hazard` 等） |
| `SpreadDef.triggers` | `wb_data::Trigger` 无 `Attack` 变体 | 拟议 `SpreadTrigger { Contact, Attack(String), Event(String) }`（或 R0 扩展 `Trigger::Attack(String)`） |
| `Modifier` | 无 | 拟议 `Modifier { stat: String, op: ModOp, value: i32 }`；`stat` 字符串 + SE-V04 闭集校验 |
| `loc` | `CreatureDef.loc: Option<String>` 已有 | 直接沿用 `loc: Option<String>`（不再新增 `name_zh/name_en/loc_key`） |
| `Spread` 通道 | `validate.rs` 白名单 `fire|disease|culture|corruption` | 样例只用 4 通道（`plagued`→`"disease"`、`burning`→`"fire"`、`corrupted`→`"corruption"`）；`fertility`/`purify` 通道列为 O-AE-07 待扩展，样例改用合法等价原子 `ForEach(AllIn(...), ApplyEffect("fertile_ground", ...))` |
| `Heal` / 复活 | `Heal(Role, i32)`，量 0..=2000；无 `Revive` 原子 | `phoenix_rebirth` 用 `SetFlag("reborn_once")` + `Heal(Self, 2000)`；`Revive` 原子列为 R0 v0.4 可选项 |
| `armor` 通道 | 8 字段（bash..holy），`DmgType` 10 变体 | `resist_channel` 用 10 `DmgType`；`Lightning`/`Water` 无 armor 字段（走 `Resist`/`DamageType` 规则），列入 R0 v0.4 扩展候选 |

## 3. `StatusEffectDef` 全表（92 条：已引用 50 + 新增 42）

> 读表说明：`堆叠` 列 `R`=Refresh / `S`=Stack / `U`=Unique；`时长` 单位 tick（`—`=无期限 0，由移除条件/事件或驱散结束）；核心效果列 `tick(10|20|40)` 表示 `period_ticks: Some(10|20|40)`，未标 `tick(...)` 的条目 `period_ticks: None`（事件驱动，`tick_effect` 为空）；`修饰/效果` 列只摘核心 2–3 条，完整字段见样例文件或按同构展开；`源` 列标 `引用` 为 `rules.sample.ron` / `creatures.sample.ron` 已引用的 50 个 id（其中 `trample`/`surprise` 为旧写法，经迁移映射到 `trampled`/`surprised`），标 `新增` 为本稿补齐/对齐 content-batch2 的 42 个 id。所有条目 `source_tags` 与 `icon_id`（`icon_status_<id>`）均按 §1.4 生成，表内不逐条重复。所有 `effects` 均用 `wb_data::dsl::atoms` 方言（`Damage(Fire, 1)`、`DamageDice(Fire, Dice(...))`、`Heal(Self, 1)`、3 参 `If(c, a, NoOp)`、`Log("event"|"myth"|"rule"|"disease", "ns.key")`、`Spread("fire"|"disease"|"corruption", r, rate)`）。

### 3.1 物理类 Physical（16 条：已引用 11 + 新增 5）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `exhausted` | 力竭 | R | 200 | `speed_mul 3072`、`attack_mul 3584`、`energy_regen_mul 2048`；tick：无 | R-34 骑乘前置 `Not(HasEffect("exhausted"))`；长途奔跑/骑乘/重役后施加；`remove_conditions: [Energy(Gt(0.6))]`；`dispel_by: [Rest]` | 引用 |
| `last_stand` | 背水一战 | U | 60 | `attack_mul 5120`、`defense_mul 4352`、`morale_add +40`；`remove_conditions: [HealthPct(Gt(0.5))]` | R-27 困兽反杀：`HealthPct(Lt(0.30))` 时 `ApplyEffect("last_stand", 1.0, 60)`；低血反扑 | 引用 |
| `necrosis` | 坏疽 | R | 60 | `health_regen_per_40t -100`、`disease_resist_add -20`；tick(20)：`Damage(Poison, 1)` | R-78 巫妖唤亡：召唤时对周围 `ApplyEffect("necrosis", 0.3, 60)`；亡灵/死灵法术的腐蚀场；`conflicts_with: [regrowing]` | 引用 |
| `parasites` | 寄生虫 | U | — | `hunger_rate_mul 5120`、`health_regen_per_40t -30`、`morale_add -10`；tick(40)：`Damage(Poison, 1)` | R-14/R-52 清洁共生：`RemoveEffectFrom(Other, "parasites")` 仅作移除目标（被驱虫/啄食清除）；仅由寄生类规则施加；`remove_events: ["cleaned"]` | 引用 |
| `parasitized` | 被寄生 | U | 3600 | `health_regen_per_40t -50`、`speed_mul 3584`；tick(40)：`Damage(Poison, 1)` | R-15 寄生附着：`ApplyEffectTo(Other, "parasitized", 1.0, 3600)` + `ChangeSize(0.6)`；宿主被寄生者附着；`remove_events: ["cleaned"]` | 引用 |
| `rot` | 腐烂 | U | 300 | `disease_resist_add -30`、`morale_add -15`；tick(40)：`Damage(Poison, 1)` | R-16 亡灵转化：`SpawnCorpseVariant("zombie_of", Self)` 后对自身 `ApplyEffect("rot", 1.0, 300)`；尸体/腐肉源；`contagion: Some("plague_contact")`（弱化，仅对 `carrion` 标签） | 引用 |
| `sated` | 饱食 | U | 600 | `hunger_rate_mul Set 0`；`remove_conditions: [Hunger(Gt(0.30))]` | R-01 捕食前置 `Not(HasEffect("sated"))`；进食后 600 tick 不再猎食 | 引用 |
| `slowed` | 减速 | R | 40 | `speed_mul 2560`、`dodge_add -20` | R-67 土水成沼 `ApplyEffectTo(Other, "slowed", 0.8, 40)`；泥沼/缠身；`remove_events: ["freed"]` | 引用 |
| `stunned` | 眩晕 | R | 15 | `speed_mul Set 0`、`accuracy_add -50`、`dodge_add -50`；on_apply：`PushIntent("stunned", None, 15)` | R-10 雷电湿传导（0.4,20）、R-25 伏击扑击（0.5,15）、R-66 雷电铁甲传导（0.35,20）；`remove_events: ["damaged"]` 被打醒；`immunity_tags: [stun_immune, construct]` | 引用 |
| `trampled` | 被践踏 | R | 20 | `dodge_add -20`、`morale_add -10`、`speed_mul 3584`；on_apply：`PushIntent("staggered", None, 20)` | 迁移自 `trample`（R-36 旧写法，别名映射，§8.7）；被冲锋/巨兽踩踏撞开的失衡（施加给被践踏目标；冲锋方自身硬直改由 `frenzied` 表达，与 content-batch2 `r39_war_beast_charge` 一致）；R-90 巨兽践踏由 `DamageCrop` 表达不施此状态 | 引用（别名 `trample`） |
| `weakened` | 虚弱 | R | 40 | `attack_mul 3328`、`defense_mul 3584`、`work_speed_mul 3072` | R-17 吸血鬼日灼 `ApplyEffect("weakened", 0.5, 40)`；神圣/日光/失血后的虚弱；`dispel_by: [Rest, Cleanse]` | 引用 |
| `bleeding` | 流血 | S(5) | 120 | `health_regen_per_40t -50`；tick(20)：`Damage(Cut, 1)` | 新增（草案 20 §3.5 代表状态、15 附录 A.2 示例）；伤口/撕咬/劈砍后施加；`dispel_by: [Bandage, Cleanse]`；`remove_events: ["healed"]` | 新增 |
| `fractured` | 骨折 | U | 800 | `speed_mul 3072`、`dodge_add -30`、`attack_mul 3584` | 新增；钝击/跌落/巨兽踩踏的长期伤；`dispel_by: [Bandage, Rest]`；LOD1 折叠为聚落伤患率 | 新增 |
| `dazed` | 恍惚 | R | 30 | `accuracy_add -25`、`sight_mul 3072` | 新增；头部受击/震荡后的轻度失神（弱于 `stunned`，不禁止移动）；`remove_events: ["damaged"]` | 新增 |
| `crippled` | 残废 | U | — | `speed_mul 2048`、`dodge_add -40`；`remove_events: ["healed"]` | 新增；肢体重伤（15 章部位树 `arm_l/arm_r` 归零）；无期限直至治疗；`dispel_by: [Rest]` | 新增 |
| `suffocating` | 窒息 | R | 20 | `attack_mul 2560`、`speed_mul 2560`；tick(10)：`Damage(Bash, 1)` | 新增；溺水/浓烟/被吞；`remove_conditions: [Not(InWater), Weather("clear")]`（离开水/烟即缓解）；`dispel_by: [Dry]` | 新增 |

### 3.2 精神类 Mental（17 条：已引用 11 + 新增 6）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `agitated` | 焦躁 | R | 60 | `morale_add -15`、`accuracy_add -10`、`speed_mul 4608` | R-46 巨兽惧蜂：`ApplyEffect("agitated", 1.0, 60)`；惊扰后的躁动（与 `panicked` 区别：不强制逃跑，但易触发逃跑规则） | 引用 |
| `berserk` | 狂暴 | R | 120 | `attack_mul 5120`、`defense_mul 3072`、`courage_mul 6144`、`morale_add +40` | R-02 前置 `Not(HasEffect("berserk"))`（狂暴者不逃）；`conflicts_with: [calm, feared, panicked, intimidated]`；`dispel_by: [Calm]` | 引用 |
| `blinded` | 致盲 | R | 20 | `accuracy_add -60`、`sight_mul 1024`、`dodge_add -20` | R-68 光暗湮灭：`ApplyEffectTo(Other, "blinded", 0.5, 20)`；闪光/圣光/沙尘；`remove_events: ["healed"]` | 引用 |
| `calm` | 镇定 | R | 60 | `morale_add +15`、`accuracy_add +10`；`conflicts_with: [berserk, panicked, feared]` | R-52 驱虫共生：`ApplyEffectTo(Other, "calm", 0.5, 60)`；被理毛/安抚；`dispel_by: []` | 引用 |
| `contested` | 争位对峙 | R | 60 | `attack_mul 4352`、`morale_add +10`、`dodge_add -10` | R-55 头领争位：`ApplyEffect("contested", 0.5, 60)`；决斗/领地冲突中的对峙姿态 | 引用 |
| `feared` | 恐惧 | R | 90 | `morale_add -25`、`attack_mul 3072`、`speed_mul 4864` | R-06 火恐惧（1.0,90）、R-13 驯化前置 `Not(HasEffect("feared"))`、R-38 叛逃条件；`conflicts_with: [berserk, calm, rally, last_stand]`；`dispel_by: [Calm]` | 引用 |
| `intimidated` | 威慑 | R | 60 | `morale_add -20`、`attack_mul 3584`、`courage_mul 3072` | R-22 领地威吓：`ApplyEffectTo(Other, "intimidated", 0.6, 60)`；威吓展示后的退缩 | 引用 |
| `panicked` | 惊慌 | R | 60 | `speed_mul 5120`、`accuracy_add -20`、`morale_add -30` | R-02 被捕食·恐惧逃跑：`ApplyEffect("panicked", 0.5, 60)`；`remove_conditions: [Dist(Other, Gt(12.0))]` | 引用 |
| `surprised` | 惊愕 | R | 60 | `dodge_add -40`、`accuracy_add -20`；on_apply：`PushIntent("stunned", None, 20)` | 迁移自 `surprise`（R-49 旧写法，别名映射，§8.7）；被突袭第一击的错愕（不禁止移动）；R-49 树精伪装暴露时由规则施加给目标 | 引用（别名 `surprise`） |
| `terrified_myth` | 神话恐惧 | U | 600 | `morale_add -40`、`attack_mul 3072`、`speed_mul 4608`、`courage_mul 2048` | R-24 目睹神话：`ApplyEffect("terrified_myth", 1.0, 600)` 且前置 `Not(HasEffect("terrified_myth"))`；`dispel_by: [Calm]`；LOD1 折叠为聚落「神话恐惧」标记 | 引用 |
| `wary` | 戒备 | R | 80 | `sight_mul 4352`、`dodge_add +15`、`speed_mul 3840` | R-53 领地嚎叫：`ApplyEffect("wary", 0.4, 80)`；听到嚎叫后的警戒（感知↑但移动↓） | 引用 |
| `confident` | 自信 | R | 200 | `morale_add +20`、`accuracy_add +10`、`courage_mul 4864` | 新增；连胜/受鼓舞/祝福后的小幅增益（弱于 `rally`，可叠加来源） | 新增 |
| `demoralized` | 士气低落 | R | 300 | `morale_add -30`、`attack_mul 3584`、`work_speed_mul 3584` | 新增；败战/饥荒/亲人死亡；`dispel_by: [Rest, Calm]`；LOD1 聚落士气修正 | 新增 |
| `awestruck` | 敬畏 | R | 120 | `speed_mul Set 0`、`morale_add +10`、`attack_mul 3072`；`remove_conditions: [Dist(Other, Gt(10.0))]` | 新增；目睹神使/巨兽/神迹时的僵立（21 章 `witness_radius` 联动，但由本状态表达个体表现）；`duration_ticks: 120` 为硬上限 | 新增 |
| `confused` | 混乱 | R | 40 | `accuracy_add -20`、`sight_mul 3328`、`work_speed_mul 3072` | 新增；群体混乱/幻象/头部重击；`dispel_by: [Calm]` | 新增 |
| `enraged` | 狂怒 | R | 300 | `attack_mul 5120`、`speed_mul 4608`、`defense_mul 3328`、`courage_mul 6144`、`morale_add +30`；on_apply/on_expire：`Log("event", "status.enraged.*")` | 新增（对齐 content-batch2 `r81_dragon_rampage` / `r86_mythic_retreat` 的 `enraged`）：龙/神话低血（<50% / <25%）触发的狂怒；`conflicts_with: [berserk, calm, feared, panicked]`；`dispel_by: [Calm]`；LOD1 折叠为聚落「神话暴走」标记 | 新增 |
| `frenzied` | 狂乱 | R | 20 | `speed_mul 5120`、`attack_mul 4608`、`accuracy_add -10`、`morale_add +15` | 新增（对齐 content-batch2 `r39_war_beast_charge` 的 `frenzied`）：战兽冲锋瞬间的狂乱（20 tick）；`conflicts_with: [feared, panicked, calm]`；`dispel_by: [Calm]` | 新增 |

### 3.3 疾病类 Disease（10 条：已引用 4 + 新增 6）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `carrier_plague` | 带疫者 | U | — | 无修饰；`contagion: Some("plague_vector")`；on_apply：`Log("event", "status.carrier.apply")` | R-39 蚊虫媒介：`Tag("vector"), HasEffect("carrier_plague")`；媒介常驻带疫不发病；`dispel_by: [Cleanse]`（`remove_conditions: []`） | 引用 |
| `plagued` | 染疫 | R | 600 | `speed_mul 3328`、`attack_mul 3584`、`morale_add -20`；tick(40)：`Damage(Poison, 1)` + `If(Chance(0.0025), Spread("disease", 1, 1.0), NoOp)` | R-11/R-39/R-40/R-43 施加（0.15–1.0 概率，400–600 tick）、R-44 净化移除、R-42 监听 `effect_expired` 给 `immune_plague`；`contagion: Some("plague_contact")` | 引用 |
| `poisoned` | 中毒 | S(5) | 60 | `attack_mul 3840`、`morale_add -10`；tick(20)：`Damage(Poison, 1)` | R-88 毒液施加（0.35,60）；`creatures.sample.ron` 多条 `AttackDef.effects: [ApplyEffect("poisoned", 0.35, 60)]`；`dispel_by: [Antidote, Cleanse]` | 引用 |
| `sickened` | 病弱 | R | 200 | `work_speed_mul 3072`、`morale_add -15`、`hunger_rate_mul 5120`；tick(40)：`Damage(Poison, 1)` | R-41 腐肉致病：`ApplyEffect("sickened", 1.0, 200)`；食物中毒/轻症（不传染，`contagion: None`） | 引用 |
| `fever` | 发热 | R | 300 | `work_speed_mul 3072`、`speed_mul 3840`、`morale_add -10`；tick(40)：`Damage(Poison, 1)` | 新增；`DiseaseDef` 症状链（`red_fever`/`corpse_rot`）；`dispel_by: [PlagueDoctor, Cleanse]`；`potion_fever` 退热剂目标 | 新增 |
| `nauseated` | 恶心 | R | 120 | `accuracy_add -15`、`work_speed_mul 3584`、`hunger_rate_mul 1280` | 新增；`corpse_rot` 症状；`remove_conditions: []`、`dispel_by: [Rest]` | 新增 |
| `coughing` | 咳嗽 | R | 200 | `stealth_add -40`；tick(40)：`If(Chance(0.15), Spread("disease", 1, 1.0), NoOp)` | 新增；`ash_lung` 症状；空气传播的载体状态（只在 `triggers: Event("cough")` 掷骰）；`dispel_by: [Cleanse]` | 新增 |
| `wasting` | 消瘦 | R | 600 | `health_regen_per_40t -40`、`attack_mul 3584`、`speed_mul 3840`；tick(40)：`Damage(Poison, 1)` | 新增；长期疫病/饥荒后的消耗；`dispel_by: [Rest, PlagueDoctor]` | 新增 |
| `infected_wound` | 伤口感染 | R | 400 | `health_regen_per_40t -80`；tick(40)：`Damage(Poison, 1)` | 新增；`bleeding` 未处理 200 tick 后 `If(Chance(0.3), ApplyEffect("infected_wound", 1.0, 400), NoOp)`；`dispel_by: [Bandage, Antidote]` | 新增 |
| `insomnia` | 失眠 | R | 400 | `energy_regen_mul 2048`、`morale_add -10`、`work_speed_mul 3584` | 新增；夜间受惊/噩梦/沉眠者低语；`remove_conditions: [Day]`（天亮自解）、`dispel_by: [Rest]`；LOD1 折叠为聚落疲劳度 | 新增 |

### 3.4 元素类 Elemental（13 条：已引用 8 + 新增 5）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `buffeted` | 受风扰 | R | 40 | `speed_mul 3584`、`accuracy_add -15` | R-20 暴风飞行惩罚：`ApplyEffect("buffeted", 0.3, 40)`（`Tag("flying"), Weather("gale")`）；飞行/远程受强风 | 引用 |
| `burning` | 燃烧 | S(3) | 40 | `morale_add -10`；tick(10)：`Damage(Fire, 1)` + `If(Chance(0.25), Spread("fire", 1, 0.08), NoOp)` | R-12/R-18/R-88 施加、R-93 暴雨灭火 `RemoveEffect("burning")`；`remove_conditions: [InWater, Weather("rain"), Weather("thunderstorm")]`；`dispel_by: [Extinguish]`；`immunity_tags: [fire_immune]` | 引用 |
| `chilled` | 受寒 | S(2) | 40 | `speed_mul 3584`、`cold_resist_add -10`；tick(20)：`Damage(Ice, 1)` | R-65 冰水冻结（0.8,40）、R-91 寒潮冻伤（0.4,40）；`remove_conditions: [Weather("heatwave"), InBiome("volcano")]`；`dispel_by: [Warm]` | 引用 |
| `heatstroke` | 中暑 | R | 40 | `work_speed_mul 3072`、`energy_regen_mul 2048`、`morale_add -10`；tick(10)：`Damage(Fire, 1)` | R-92 热浪中暑：`ApplyEffect("heatstroke", 0.4, 40)`（`Weather("heatwave"), Not(InWater)`）；`remove_conditions: [InWater, Weather("coldwave"), InShade]`；`dispel_by: [Warm]`（反向：降温/饮水） | 引用 |
| `quenched` | 淬冷 | R | 120 | `fire_resist_add +20`、`speed_mul 3584`、`morale_add -5` | R-09 火元素遇水：`ApplyEffect("quenched", 1.0, 120)` + `Transform("steam_wisp")`；被水浇熄后的余烬/蒸汽态；`conflicts_with: [burning, smoldering_light]` | 引用 |
| `scalded` | 烫伤 | R | 30 | `morale_add -10`；tick(10)：`Damage(Fire, 1)`；`dispel_by: [Warm]` | R-23 火水成汽：`ApplyEffect("scalded", 0.8, 30)` + `Spawn("steam_cloud", 4, 1)`；蒸汽灼伤（与 `burning` 不同：不可点燃周围） | 引用 |
| `smoldering_light` | 圣焰灼痕 | R | 40 | `health_regen_per_40t -40`、`morale_add -10`；tick(10)：`Damage(Holy, 1)` | R-08 圣光克亡灵：`ApplyEffect("smoldering_light", 0.5, 40)`；圣光点燃的亡灵余焰（持续神圣伤害）；只对 `Tag("undead")` 施加由规则 `when` 约束，状态本身不设免疫 | 引用 |
| `wet` | 潮湿 | R | 60 | `fire_resist_add +20`、`speed_mul 3840`、`stealth_add -20` | R-10 雷电湿传导前置 `HasEffect("wet")`（湿身导电）；R-12 火焰蔓延 `require: Any([Tag("plant_like"), HasEffect("wet") == false])`（样例方言，wb_data 写法 `Not(HasEffect("wet"))`）；`conflicts_with: [burning, smoldering_light]`；`remove_conditions: [Weather("clear"), InBiome("desert")]`；`dispel_by: [Dry]` | 引用 |
| `freezing` | 冰冻 | S(3) | 40 | `speed_mul 2048`、`accuracy_add -20`、`dodge_add -30`；tick(10)：`Damage(Ice, 1)` | 新增（草案 20 §3.5 代表状态）；冰息/暴风雪；`remove_conditions: [Weather("heatwave"), InBiome("volcano")]`、`remove_events: ["damaged_fire"]`；`dispel_by: [Warm, Extinguish]` | 新增 |
| `overheated` | 过热 | R | 60 | `energy_regen_mul 2048`、`morale_add -10`；tick(10)：`Damage(Fire, 1)`；`remove_conditions: [Weather("coldwave"), Weather("rain"), InWater]` | 新增；火山/熔岩旁/火元素过载；`conflicts_with: [chilled, freezing]` | 新增 |
| `electrified` | 感电 | R | 20 | `speed_mul 3584`、`accuracy_add -15`；tick(10)：`If(Chance(0.3), Damage(Magic, 2), NoOp)`（感电走 `Magic` 通道；`DmgType::Lightning` 仅用于规则 `DamageType("lightning")` 判定） | 新增；雷暴/带电水体中未湿身的轻度感电；`remove_conditions: [Weather("clear")]` | 新增 |
| `soot_covered` | 烟尘覆身 | R | 120 | `stealth_add +20`、`sight_mul 3072`、`morale_add -5` | 新增；火灾/火山灰后；`remove_conditions: [InWater, Weather("rain")]`；`dispel_by: [Dry]` | 新增 |
| `frostbite` | 冻伤 | U | 600 | `speed_mul 3072`、`attack_mul 3584`、`health_regen_per_40t -30` | 新增；`freezing` 叠满 3 层且持续 200 tick 后转化（`on_expire: [If(Chance(0.4), ApplyEffect("frostbite", 1.0, 600), NoOp)]`）；`dispel_by: [Warm]` | 新增 |

### 3.5 祝福类 Blessing（8 条：已引用 3 + 新增 5）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `blessed_land` | 祥瑞福地 | R | 400 | `growth_mul 5120`、`fertility_mul 5120`、`disease_resist_add +20`；tick(40)：`ForEach(AllIn(2, Tag("plant_like")), ApplyEffect("fertile_ground", 0.3, 600))` | R-76 麒麟祥瑞：`ApplyEffect("blessed_land", 0.6, 400)` + `Spread("fertility", 4, 0.6)`（fertility 通道待扩展，见 O-AE-07）；格级/聚落级（`scope: Cell`），`period_ticks: Some(40)`；`conflicts_with: [blighted, corrupted]` | 引用 |
| `rebirth_flame` | 涅槃之火 | U | 120 | `fire_resist_add +40`、`health_regen_per_40t +20`、`attack_mul 4608`；tick(20)：`Heal(Self, 1)` + `If(Chance(0.2), Spread("fire", 1, 0.3), NoOp)` | R-75 凤凰涅槃：`ApplyEffect("rebirth_flame", 1.0, 120)` + `Spawn("fire_burst", 5, 2)`（`fire_burst` 非物种，能力化改 `Spawn("fire_elemental", 1, 1)`）；`immunity_tags: [fire_immune]` 不适用（自身免疫由规则保证）；`conflicts_with: [burning, chilled, freezing]` | 引用 |
| `regrowing` | 再生中 | R | 40 | `health_regen_per_40t +40`；tick(20)：`Heal(Self, 1)` | R-74 九头蛇再生：`ApplyEffect("regrowing", 0.5, 40)`；`conflicts_with: [necrosis, bleeding]`；`dispel_by: [Extinguish]`（火克再生，R-74 语义） | 引用 |
| `blessed` | 受祝福 | R | 400 | `morale_add +20`、`attack_mul 4352`、`defense_mul 4352`、`luck_permille +100`；tick(40)：`Heal(Self, 1)` | 新增（草案 20 §3.5 代表状态）；祝福类通用个体状态（法术/仪式/神迹均可施加）；`conflicts_with: [cursed]`；`dispel_by: [Curse]` | 新增 |
| `fertile_ground` | 沃土 | R | 600 | `growth_mul 4608`、`fertility_mul 4608` | 新增；格级（`scope: Cell`，`period_ticks: Some(40)`）；`blessed_land` 的弱化普适版；`conflicts_with: [blighted]` | 新增 |
| `hearth_warmth` | 炉火温煦 | R | 400 | `cold_resist_add +20`、`morale_add +10`、`health_regen_per_40t +20` | 新增；聚落/个体级（`scope: Settlement`）；灶祠/火塘旁；`remove_events: ["left_settlement"]`；与 21 章 `hearth_blessing`（`BlessingDef`，聚落级 `GrowthMult/FertilityMult`）**不同**：本状态只给个体保暖与士气 | 新增 |
| `guardian_ward` | 守护结界 | R | 200 | `defense_mul 4352`、`dmg_taken_mul 3584`、`dodge_add +15` | 新增；神使/圣骑士/仪式护盾；`dispel_by: [Curse]` | 新增 |
| `swift_wind` | 疾风 | R | 120 | `speed_mul 4864`、`dodge_add +20` | 新增；风元素/顺风/迅捷法术；`conflicts_with: [slowed]` | 新增 |

### 3.6 诅咒类 Curse（9 条：已引用 5 + 新增 4）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `blighted` | 枯萎 | R | 400 | `growth_mul 3328`、`fertility_mul 3584`、`disease_resist_add -20`；tick(40)：`If(Chance(0.05), Damage(Poison, 1), NoOp)` | R-44 净化祝福：`RemoveEffect("blighted")` 是三大净化目标之一；格级/聚落级（`scope: Cell`，`period_ticks: Some(40)`）；`conflicts_with: [blessed_land, fertile_ground]` | 引用 |
| `corroded` | 腐蚀 | R | 60 | `armor_add -2`（8 通道通用 `-2` 点）、`defense_mul 3584`、`dodge_add -10` | R-64 酸液腐蚀：`ReduceArmor(Other, 2)` + `ApplyEffectTo(Other, "corroded", 0.6, 60)`；对 `armored/metal/construct` 有效（规则 `when` 约束）；`dispel_by: [Cleanse]` | 引用 |
| `corrupted` | 腐化 | R | 300 | `morale_add -25`、`disease_resist_add -15`；tick(40)：`If(Chance(0.05), Spread("corruption", 1, 0.15), NoOp)` | R-62 腐化扩散前置 `Any([Tag("demon"), HasEffect("corrupted")])`、R-63 净化光环 `ForEach(AllIn(6, Tag("corrupted")))`；格/个体双用（`lod_min: 1`）；`conflicts_with: [blessed_land]`；`dispel_by: [Purify, Cleanse]` | 引用 |
| `cursed` | 诅咒 | U | 600 | `luck_permille -150`、`defense_mul 3584`、`morale_add -20` | R-44 净化目标 `RemoveEffect("cursed")`；`conflicts_with: [blessed]`；`dispel_by: [Cleanse, Purify]` | 引用 |
| `smitten` | 天罚 | R | 60 | `morale_add -40`、`attack_mul 3072`、`speed_mul 3840` | R-81 天使裁决：`ApplyEffectTo(Other, "smitten", 0.6, 60)`；神罚后的震慑与虚弱；`dispel_by: [Cleanse]` | 引用 |
| `doomed_mark` | 末日印记 | U | — | `luck_permille -200`、`defense_mul 3328`、`dmg_taken_mul 4608` | 新增；末日预兆/虚渊教仪式标记；`remove_events: ["doom_averted"]`；`dispel_by: [Purify]`；LOD1 折叠为聚落恐慌 | 新增 |
| `blood_debt` | 血债 | U | 800 | `morale_add -15`、`work_speed_mul 3584`；tick(40)：`If(Chance(0.02), Damage(Cut, 2), NoOp)` | 新增；杀人/背誓/龙脉教的誓约反噬；`dispel_by: [Cleanse]` | 新增 |
| `shattered_faith` | 信仰崩塌 | R | 400 | `morale_add -30`、`courage_mul 3072`、`work_speed_mul 3328` | 新增；圣地被毁/末日预兆后的信仰动摇；与 21 章 `FaithWorld.favor` 不直接耦合，仅个体表现；`dispel_by: [Rest, Calm]` | 新增 |
| `gravecall` | 墓唤 | R | 200 | `morale_add -20`、`speed_mul 3840`；tick(40)：`If(Chance(0.05), Spawn("skeleton", 1, 2), NoOp)` | 新增；亡灵巫妖/墓地周围（R-78 的场化版本）；`immunity_tags: [undead]`；`dispel_by: [Purify]` | 新增 |

### 3.7 环境类 Environment（9 条：已引用 4 + 新增 5）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `revealed` | 暴露 | R | 40 | `stealth_add -100`、`dodge_add -20`；on_apply：`SetFlag("revealed")`；on_expire：`ClearFlag("revealed")` | R-48 变色伪装前置 `Not(HasEffect("revealed"))`；R-47 拟态伏击用 `SetFlag("revealed")` 同步；`conflicts_with: [stealthed]` | 引用 |
| `stealthed` | 潜行 | U | 40 | `stealth_add +60`、`sight_mul 2560`；on_apply：`SetFlag("stealthed")`；on_expire：`ClearFlag("stealthed")` | R-48 变色伪装：`ApplyEffect("stealthed", 1.0, 40)`；`remove_events: ["damaged", "attack"]`；`conflicts_with: [revealed]` | 引用 |
| `torpor` | 蛰伏 | U | 2400 | `speed_mul Set 0`、`hunger_rate_mul 1024`；on_apply：`SetState("hibernate"), DisableIntent`；tick(40)：`Heal(Self, 1)`；on_expire：`SetState("surface")` | R-82 冬眠：`SetState("hibernate"), DisableIntent, ApplyEffect("torpor", 1.0, 2400)`；`remove_conditions: [Weather("heatwave"), Season([Summer])]`；LOD2 可降级为 `Event("season_changed")` 直接判断 | 引用 |
| `travel_worn` | 旅途劳顿 | R | 300 | `speed_mul 3584`、`energy_regen_mul 3072`、`morale_add -10` | R-21 季节迁徙：`ApplyEffect("travel_worn", 0.2, 300)`；长途迁徙/商队；`dispel_by: [Rest]` | 引用 |
| `fogbound` | 雾锁 | R | 100 | `sight_mul 2048`、`accuracy_add -25`、`stealth_add +15` | 新增；`Weather("fog")` 下的格级/个体级状态；`remove_conditions: [Weather("clear"), Weather("rain")]`；LOD1 折叠为区域视距修正（草案 20 `TerrainMod` 同口径） | 新增 |
| `quagmired` | 陷沼 | R | 60 | `speed_mul 2048`、`dodge_add -20` | 新增；沼泽/泥地格；`remove_conditions: [Not(InBiome("swamp"))]`；与 `slowed` 互斥（取更强者） | 新增 |
| `sandblasted` | 沙蚀 | R | 60 | `accuracy_add -20`、`sight_mul 3072`、`morale_add -5`；tick(20)：`Damage(Cut, 1)` | 新增；`Weather("sandstorm")`；`remove_conditions: [Weather("clear")]`；`dispel_by: [Dry]` | 新增 |
| `buried` | 被埋 | R | 120 | `speed_mul Set 0`、`dodge_add -60`；`remove_events: ["dug_out"]` | 新增；雪崩/山崩/塌方（21 章 `Avalanche`/`Landslide`）；`dispel_by: []`；`duration_ticks: 120` 为硬上限（事件未触发也会到期，防永久定身） | 新增 |
| `sunlit` | 日照 | R | 40 | `morale_add +5`、`health_regen_per_40t +10`；tick(20)：`If(Chance(0.05), Damage(Holy, 1), NoOp)`（仅亡灵由规则 `when` 约束） | 新增；`Day, Weather("clear"), Not(InShade)`；R-17 吸血鬼日灼的通用环境态（`weakened` 仍由 R-17 施加）；`remove_conditions: [Night, InShade]` | 新增 |

### 3.8 社会类 Social（10 条：已引用 4 + 新增 6）

| id | 中文 | 堆叠 | 时长 | 核心修饰 / 效果 | 来源与语义（引用规则） | 源 |
|---|---|---|---|---|---|---|
| `pack_fervor` | 群猎狂热 | S(3) | 80 | `attack_mul 4352`、`speed_mul 4352` | R-03 群猎·大型猎物：`ApplyEffect("pack_fervor", 0.3, 80)`；`remove_conditions: [PackSize(Lt(2))]`；`conflicts_with: [feared]` | 引用 |
| `rally` | 鼓舞 | R | 90 | `morale_add +30`、`attack_mul 4608`、`courage_mul 5120` | R-31 长啸集结：`ApplyEffect("rally", 0.5, 90)`；`conflicts_with: [panicked, feared]` | 引用 |
| `stampede` | 惊群奔逃 | R | 120 | `speed_mul 5120`、`morale_add -25`、`accuracy_add -20` | R-45 灾害惊群：`ApplyEffect("stampede", 0.6, 120)`；`remove_conditions: [Dist(Zone("hazard"), Gt(24.0))]`；LOD1 折叠为聚落疏散率 | 引用 |
| `swarmed` | 被围攻 | R | 30 | `dodge_add -30`、`defense_mul 3584`、`morale_add -15` | R-30 蜂蚁群攻：`ApplyEffectTo(Other, "swarmed", 0.7, 30)`；被虫群/狼群围攻；`remove_events: ["swarm_dispersed"]`（`PackSize(Lt(2))` 不适用） | 引用 |
| `inspired` | 灵感迸发 | R | 400 | `work_speed_mul 4608`、`accuracy_add +10`、`morale_add +15` | 新增；学者/工匠/领袖受鼓舞（与 21 章 `inspire` 神力互补：神力可施加本状态）；`dispel_by: [Rest]` | 新增 |
| `loyal` | 忠诚 | R | 600 | `morale_add +15`、`courage_mul 4608`；`conflicts_with: [mutinous]` | 新增；聚落/军团忠诚度增益；LOD1 折叠为军团忠诚修正 | 新增 |
| `mutinous` | 哗变 | R | 400 | `morale_add -35`、`courage_mul 3072`、`work_speed_mul 3328` | 新增；欠饷/饥荒/败战；`conflicts_with: [loyal, rally]`；LOD1 折叠为聚落叛乱风险 | 新增 |
| `renowned` | 声名远扬 | R | 800 | `morale_add +10`、`trade_mul 4352`、`luck_permille +50` | 新增；英雄/伟业/传说事件；LOD1 折叠为聚落声望 | 新增 |
| `soothed` | 安抚 | R | 60 | `morale_add +10`、`health_regen_per_40t +20`、`speed_mul 3840`、`attack_mul 3584` | 新增（对齐 content-batch2 `r57_cleaner_bird` / `r58_immune_calm` / `r89_domestic_bond` 与 `water_elemental` 的 `heal_mist` 的 `soothed`）：清洁共生/安抚/治愈薄雾后的平静恢复；`conflicts_with: [berserk, enraged, frenzied, panicked, feared]`；`dispel_by: [Calm]` | 新增 |
| `marked` | 被标记 | R | 120 | `stealth_add -40`、`dodge_add -10`、`morale_add -5` | 新增（对齐 content-batch2 `registry.marked`）：被猎手/群体标记追踪的目标（追踪更易、潜行失效）；`conflicts_with: [stealthed]`；`dispel_by: []` | 新增 |

> 类别计数核对：Physical 16（11+5）、Mental 17（11+6）、Disease 10（4+6）、Elemental 13（8+5）、Blessing 8（3+5）、Curse 9（5+4）、Environment 9（4+5）、Social 10（4+6）= **92**；已引用 50 个 id = 48 直接 + 2 迁移别名（`trample→trampled`、`surprise→surprised`）；新增 42 个 id（原 38 + `enraged`/`frenzied`/`soothed`/`marked`）。content-batch2 `registry.status_effects` 39 项全部落在本表（0 漂移），§3 中尚未登记到 content-batch2 registry 的 53 项见 §8.7 增补清单。

### 3.9 已引用 50 个状态的语义还原依据（从规则上下文反推）

| 状态 | 规则上下文（`rules.sample.ron` / 其他样例） | 还原出的施加/移除语义 |
|---|---|---|
| `sated` | R-01 `Not(HasEffect("sated"))` | 捕食者饱食窗口（600 tick），期间不触发狩猎 |
| `berserk` | R-02 `Not(HasEffect("berserk"))` | 狂暴个体不逃；由规则/法术施加 |
| `panicked` | R-02 `ApplyEffect("panicked", 0.5, 60)` | 被捕食者逃跑时的短时惊慌 |
| `pack_fervor` | R-03 `ApplyEffect("pack_fervor", 0.3, 80)` | 群猎加成，需 `PackSize ≥ 2` 维持 |
| `feared` | R-06 `ApplyEffect("feared", 1.0, 90)`；R-13/R-38 前置 | 火/神话/威慑引发的恐惧 |
| `smoldering_light` | R-08 `ApplyEffect("smoldering_light", 0.5, 40)` | 圣光克亡灵后的持续圣焰伤害 |
| `quenched` | R-09 `ApplyEffect("quenched", 1.0, 120)` | 火元素遇水熄灭后的冷却态 |
| `wet` | R-10 `HasEffect("wet")`；R-12 `HasEffect("wet") == false` | 雨/水浸湿：导电、不易燃、减速 |
| `stunned` | R-10/R-25/R-66 `ApplyEffectTo(Other, "stunned", …)` | 雷电/伏击/铁甲传导的短眩晕 |
| `plagued` | R-11/R-39/R-40/R-43 施加；R-44 移除；R-42 到期免疫 | 疫病主状态，传染源 |
| `parasites` | R-14/R-52 `RemoveEffectFrom(Other, "parasites")` | 体表寄生虫（被清洁共生移除） |
| `parasitized` | R-15 `ApplyEffectTo(Other, "parasitized", 1.0, 3600)` | 宿主被寄生附着（长时 3600 tick） |
| `rot` | R-16 `ApplyEffect("rot", 1.0, 300)` | 亡灵转化时的腐烂 |
| `weakened` | R-17 `ApplyEffect("weakened", 0.5, 40)` | 日灼/神圣伤害后的虚弱 |
| `buffeted` | R-20 `ApplyEffect("buffeted", 0.3, 40)` | 暴风对飞行者的扰动 |
| `travel_worn` | R-21 `ApplyEffect("travel_worn", 0.2, 300)` | 迁徙长途劳顿 |
| `intimidated` | R-22 `ApplyEffectTo(Other, "intimidated", 0.6, 60)` | 领地威吓的目标退缩 |
| `terrified_myth` | R-24 `ApplyEffect("terrified_myth", 1.0, 600)` | 目睹神话的长期恐惧（600 tick） |
| `last_stand` | R-27 `ApplyEffect("last_stand", 1.0, 60)` | 困兽低血反杀的爆发窗口 |
| `swarmed` | R-30 `ApplyEffectTo(Other, "swarmed", 0.7, 30)` | 被蜂蚁群围攻 |
| `rally` | R-31 `ApplyEffect("rally", 0.5, 90)` | 长啸集结的群体鼓舞 |
| `exhausted` | R-34 `Not(HasEffect("exhausted"))` | 骑乘/长途的前置排除 |
| `trampled`（别名 `trample`） | R-36 `ApplyEffect("trample", 0.6, 20)`（旧写法） | 冲锋撞击的冲击硬直；规范化为「被践踏」（content-batch2 `trampled`）；R-36 的自我施加语义改由 `frenzied` 表达（content-batch2 `r39_war_beast_charge`） |
| `stampede` | R-45 `ApplyEffect("stampede", 0.6, 120)` | 灾害惊群的奔逃 |
| `agitated` | R-46 `ApplyEffect("agitated", 1.0, 60)` | 巨兽惧蜂的焦躁 |
| `stealthed` | R-48 `ApplyEffect("stealthed", 1.0, 40)` | 变色伪装潜行 |
| `revealed` | R-48 `Not(HasEffect("revealed"))` | 伪装被识破 |
| `surprised`（别名 `surprise`） | R-49 `ApplyEffect("surprise", 1.0, 60)`（旧写法） | 树精伪装暴露时的突袭惊愕；规范化为「被突袭惊愕」（content-batch2 `surprised`） |
| `calm` | R-52 `ApplyEffectTo(Other, "calm", 0.5, 60)` | 驱虫共生后的镇定 |
| `wary` | R-53 `ApplyEffect("wary", 0.4, 80)` | 领地嚎叫引发的戒备 |
| `contested` | R-55 `ApplyEffect("contested", 0.5, 60)` | 头领争位的对峙 |
| `corrupted` | R-62 `HasEffect("corrupted")`；R-63 `Tag("corrupted")` | 腐化携带/腐化格标记 |
| `corroded` | R-64 `ApplyEffectTo(Other, "corroded", 0.6, 60)` | 酸液腐蚀护甲 |
| `chilled` | R-65 `ApplyEffectTo(Other, "chilled", 0.8, 40)`；R-91 | 冰水冻结/寒潮冻伤 |
| `slowed` | R-67 `ApplyEffectTo(Other, "slowed", 0.8, 40)` | 土水成沼的泥泞减速 |
| `blinded` | R-68 `ApplyEffectTo(Other, "blinded", 0.5, 20)` | 光暗湮灭的致盲 |
| `regrowing` | R-74 `ApplyEffect("regrowing", 0.5, 40)` | 九头蛇再生中 |
| `rebirth_flame` | R-75 `ApplyEffect("rebirth_flame", 1.0, 120)` | 凤凰涅槃后的火焰态 |
| `blessed_land` | R-76 `ApplyEffect("blessed_land", 0.6, 400)` | 麒麟祥瑞的福地 |
| `necrosis` | R-78 `ApplyEffect("necrosis", 0.3, 60)` | 巫妖唤亡的坏死场 |
| `smitten` | R-81 `ApplyEffectTo(Other, "smitten", 0.6, 60)` | 天使裁决的天罚 |
| `torpor` | R-82 `ApplyEffect("torpor", 1.0, 2400)` | 冬眠蛰伏 |
| `heatstroke` | R-92 `ApplyEffect("heatstroke", 0.4, 40)` | 热浪中暑 |
| `scalded` | R-23 `ApplyEffect("scalded", 0.8, 30)` | 火水成汽的蒸汽烫伤 |
| `burning` | R-12/R-18/R-88/R-93 | 燃烧（可蔓延、可被雨/水熄灭） |
| `poisoned` | R-88；`creatures.sample.ron` `AttackDef.effects` | 毒液持续伤害 |
| `sickened` | R-41 `ApplyEffect("sickened", 1.0, 200)` | 腐肉致病（不传染） |
| `cursed` | R-44 `RemoveEffect("cursed")` | 诅咒（净化目标） |
| `blighted` | R-44 `RemoveEffect("blighted")` | 枯萎（净化目标） |
| `carrier_plague` | R-39 `HasEffect("carrier_plague")` | 媒介常驻带疫 |

> 扫描记录：`grep -rhoE '(HasEffect|ApplyEffect|ApplyEffectTo|RemoveEffect|RemoveEffectFrom|HasEffectOf)\(([A-Za-z]+, )?"[a-z_]+"' data/*.ron | sort -u` 得到 50 个 id，与上表逐一对齐（其中 `trample`、`surprise` 经 §8.7 迁移映射到规范 id `trampled`、`surprised`）；`parasites` 仅出现在 `RemoveEffectFrom`，仍按状态定义（可被移除即须存在）。**游戏内容包 content-batch2** 扫描：`content/rules/*.ron` + `content/creatures/**/*.ron` 引用 33 个唯一状态 id，全部命中 §3 表（原缺 `enraged`/`frenzied`/`soothed` 已补；`trampled`/`surprised`/`marked` 已在表内）→ **33/33**。

## 4. `AbilityDef` Schema 与 72 条全表

### 4.1 字段表

| 字段 | 类型 | 默认/范围 | 约束与语义 |
|---|---|---|---|
| `id` | `String`（`AbilityId`） | 必填 | `^[a-z][a-z0-9_]{1,31}$`；全局唯一；规则/状态表事件名 `Event("ability:<id>")`（已有 `ability:fire_breath`、`ability:cleanse` 即此约定） |
| `loc` | `Option<String>` | 缺省派生 `ability.<id>` | 对齐 `wb_data` 的 `loc` 约定；中英文名归本地化表 `locales/{zh-CN,en}.ron` |
| `kind` | `AbilityKind` | 必填 | `Active`（主动）\| `Passive`（被动）\| `Reaction`（反应）\| `Aura`（光环） |
| `cooldown` | `u16` | 0..=4000 tick | 0 = 无冷却（由 `conditions`/事件频率节流）；键 `(ability_id, subject)` 环形表；`Passive/Aura` 为 0 或结算周期 |
| `cost` | `Option<Cost>` | `None` | `Stamina(u16) \| Mana(u16) \| Energy(u16) \| Hp(u16) \| Items([(ItemId,u16)])`；`Items` 走 07 `custody` 实物扣除，不足则能力不可用 |
| `target` | `TargetKind` | 必填 | `Self \| Ally \| Enemy \| Ground \| Corpse`；`Aura` 固定 `Self` |
| `shape` | `Shape` | 必填 | `Single \| Melee(reach) \| Line \| Cone(deg) \| Circle(radius) \| Aura(radius)`；`range_cells` 与 `shape` 共同决定作用域 |
| `range_cells` | `u8` | 0..=20 | 格（1 格 = 4 m）；`Single`/`Melee` 为 0–2；`Aura` 为半径；`Active` 远程 4–16 |
| `effects` | `Vec<Effect>` | 必填 | `wb_data::dsl::atoms::Effect` 原子列表；只入 `EffectQueue`；`Kill` 后不再作用于该主体；禁止出现 `SetWeather`/`Doom` 类非生物原子；`Damage/Heal` 量 ∈ [0, 2000]，`Dice(n∈1..=20, sides∈1..=100, bonus∈−50..=200)` |
| `conditions` | `Vec<Condition>` | `[]` | `wb_data::dsl::atoms::Condition` 子集（`Tag/HealthPct/HasEffect/InShade/InBiome/Not/Any/All/HasFlag/EventArgEq/Exists` 等）；不满足则能力不可用/不触发；**不得写 `Event(...)`**（触发事件写 `trigger_events`） |
| `trigger_events` | `Vec<String>` | `[]` | **schema 待扩展（R0 v0.4 候选）**：反应/事件型能力的触发事件名（`damaged`/`ate`/`sense`/`would_die`/`hazard` 等，须在 `registry.events` 登记）；与 `cooldown` 联合节流 |
| `animation_event` | `String` | `"none"` | `"<anim>@<frame>"`（10 fps；`cast@1` 施法帧、`projectile@2` 发射帧、`fight` 5 帧版 `hit@2`、被动/光环 `"none"`；与 `ART_CONTENT_PIPELINE_PLAN.md` §2.2 对齐） |
| `sfx_cue` | `String`（`SoundId`） | 必填 | 只用 `AUDIO_PLAN.md` 已有前缀：`cr_*` / `hum_*` / `pwr_*` / `wx_*` / `stg_*`；新能力优先复用通用 cue（如 `cr_dragon_roar_generic`）；须存在于 `AUDIO_PLAN.md` 与游戏 `wb_render/src/audio/table.rs` |
| `tags` | `Vec<String>` | `[]` | 规则命名空间（`mythic/fire/dragon/ambush/...`），用于 `ev_index` 与统计；非空 |
| `lod_note` | `String` | 必填 | 备注：LOD 降级与性能口径（LOD0–3 行为，见 §1.5） |
| `icon_id` | `Option<String>` | 缺省派生 `icon_ability_<id>` | 显式写出时须相等；归 `icon_registry.ron`；被动/光环可复用状态图标但需登记 |

### 4.2 `Shape` 语义与命中判定

- **Single**：`target` 单实体，`range_cells` 内可见（`LineOfSight`）；`Ally` 含自身。
- **Melee(reach)**：`reach` 1–2 格（`AttackDef.reach` 同口径），命中即 `Other`。
- **Line**：从施法者沿朝向 `range_cells` 格直线，命中路径上前 `max_targets = 3` 个敌对实体（按距离升序、`entity_id` 升序平局）。
- **Cone(deg)**：朝向 ±`deg/2`，长 `range_cells`，命中扇形内全部敌对实体（上限 8，`entity_id` 升序）。
- **Circle(radius)**：以目标格为圆心 `radius` 格内全部实体（`AllIn(radius, …)` 语义）；`radius ∈ [1, 8]`。
- **Aura(radius)**：以自身为圆心，每 `cooldown` 或 20/40 tick 周期结算；只作用于活跃块内实体（LOD 见 §1.5）；`radius ∈ [1, 20]`（群体广播/威吓类允许 8–20）。
- 命中判定统一走 `EffectQueue` 阶段 6；`Damage/DamageDice` 走 15 章 `DamageEvent` 管线（10 通道 `DmgType`；`armor[8]` 减免前 8 通道）；`ApplyEffectTo(Other, …)` 的 `Other` 为被命中者；`ForEach(Enemies(r), …)` / `ForEach(Allies(r), …)` / `ForEach(AllIn(r, cond), …)` 为标准写法（`Selector` 真实变体：`Enemies(u8)`/`Allies(u8)`/`AllIn(u8, Condition)`/`Nearest(String, u8)` 等）。

### 4.3 触发与求值（写死）

1. **主动 Active**：AI 状态表/规则 `then: [Emit("ability:<id>")]` 或 `Event("ability:<id>")` 触发 → 检查 `cooldown`/`cost`/`conditions` → 生成 `EffectQueue` 条目（`priority` 取规则优先级，`source` 写 `ability:<id>`）→ 播 `animation_event`/`sfx_cue`。
2. **被动 Passive**：每 `cooldown`（0 视为 40 tick）或事件时评估 `conditions`，满足则把 `effects` 入队；不占主动动作。
3. **反应 Reaction**：监听 `trigger_events`（如 `would_die`、`damaged`、`sense`、`ate`、`hazard`，与 `cooldown` 联合节流）；条件满足即入队；同 tick 同 `(ability, subject)` 至多一次。
4. **光环 Aura**：按 `cooldown`（或 20/40 tick）周期对 `Aura(radius)` 内实体批量入队；只扫活跃块；LOD1 折叠为群体修正；`ForEach(AllIn(radius, …), …)` / `ForEach(Allies(radius), …)` / `ForEach(Enemies(radius), …)` 是标准写法。
5. **与规则的关系**：`AbilityDef` 只描述「能力是什么」；「何时用、对谁用、权重多少」仍由 20 章 `RuleDef`（`on: Event("ability:<id>")` / `StateEnter`）与 `StateTableDef` 决定。已有 `R-18`（`Event("ability:fire_breath")`）与 `R-44`（`Event("ability:cleanse")`）即范例，不重复定义规则。
6. **确定性**：能力入队顺序按 `(priority DESC, rule_id ASC, subject_id ASC, target_id ASC)`；`Chance(p)` 用 `stream(seed, PLANNING, subject, tick, SALT_RULE(ability_id))`；禁止在 `effects` 内做非确定性查询。

### 4.4 与 `CreatureDef.signature_abilities[]` 的关系

草案 20 §2.2 的 `signature_abilities: [AbilityDef{id, cooldown, range, cone_deg, effect, ignite}]` 是**物种级精简引用**（每物种 0–4 条）；本稿 `AbilityDef` 是**全局能力定义表**（`data/abilities.ron`）。`CreatureDef.signature_abilities[]` 保留精简写法时，`id` 必须能在本表解析（如 `fire_breath`、`terror_roar`），`cooldown/range/cone_deg/effect/ignite` 可由本表派生或覆盖；加载期校验：`signature_abilities[].id ∈ abilities.ron`（AB-V07）。`creatures.sample.ron` 当前未写 `signature_abilities`（样例差异 #2），不影响本表。

### 4.5 72 条全表

> 读表：`类型` A=Active / P=Passive / R=Reaction / U=Aura；`形状` 见 §4.2；`效果` 只摘核心原子（完整 `effects`/`conditions`/`trigger_events`/`animation_event`/`sfx_cue`/`lod_note` 见样例文件与 §4.5.0 派生规则）；`动画` 列 `hit@2` 为 `fight` 5 帧版命中帧，`cast@1` 为施法帧，`projectile@2` 为发射帧，`none` 为被动/光环；`核心效果` 一律为 `wb_data::dsl::atoms` 方言。

#### 4.5.0 全量 72 条能力的派生规则（补足 P2-9：sfx_cue / conditions / trigger_events / lod_note）

> 样例文件收录 16 条（§4.5.1–§4.5.6 各族的代表条目，见 §8.5 覆盖表）；其余 56 条按以下确定性规则展开为 `data/abilities.ron`（生成器 `wb_data` 侧 R3 落地，展开结果须通过 AB-V01…AB-V10）：

| 字段 | 派生规则（按族/类型） |
|---|---|
| `animation_event` | `kind == Aura` 或 `Passive/Reaction` → `"none"`；`Active` 且 `shape` ∈ {`Single`,`Line`,`Cone`,`Circle`,`Aura`} 且为施法/吐息/吼叫 → `"cast@1"`；`Melee(reach)` / 近战战技 → `"hit@2"`；远程投射物（`web_shot` 及后续 `projectile` 类）→ `"projectile@2"` |
| `sfx_cue` | 吐息/元素族 → `cr_dragon_roar_generic`（`terror_roar`/`sonic_screech` 用 `cr_large_call`/`cr_medium_call`，`web_shot` 用 `cr_small_hurt`）；近战族 → `cr_large_call`（大型）/`cr_medium_call`/`cr_medium_hurt`/`cr_small_hurt` 按体型；神话神使族 → `pwr_bless`/`pwr_heal`/`cr_dragon_roar_generic`/`cr_bird_call`；被动反应光环族 → `cr_slime`/`cr_small_call`/`cr_swarm_buzz`/`pwr_bless`/`cr_small_hurt`；智慧种族族 → `hum_cheer`/`pwr_heal`；自然特殊族 → `cr_small_call`/`cr_medium_call`/`cr_slime`/`cr_swarm_buzz`。所有 cue 须存在于 `AUDIO_PLAN.md` |
| `conditions` | 未在表内注明条件者缺省 `[]`；注明 `条件 ...` 者按该条件填 `Vec<Condition>`（如 `Tag("war_beast")`、`HealthPct(Lt(0.30))`、`HasFlag("ridden_by")`、`HasEffect("stealthed")`） |
| `trigger_events` | 仅 `kind == Reaction` 且表内注明「触发 `x`」者填 `["x"]`；其余 `[]` |
| `lod_note` | 按 §1.5 模板：LOD3 专属 →「LOD3 逐个体；LOD2 降级为周期事件掷骰；LOD0/1 不逐个体执行」；LOD2 个体 →「LOD2 事件驱动；LOD1 折叠为 GroupAgent 摘要」；光环 →「每 `cooldown` tick 结算；LOD1 折叠为聚落/军团摘要」；被动 →「每 40 tick 评估；LOD1 用群体速率近似」 |
| `icon_id` | 缺省派生 `icon_ability_<id>`；被动/光环复用状态图标时须显式写出并在 `icon_registry.ron` 登记 |
| `loc` | 缺省派生 `ability.<id>` |

#### 4.5.1 吐息与元素族 Breath / Elemental（12 条）

| id | 中文 | 类型 | 冷却 | 成本 | 形状 / 范围 | 核心效果 | 动画 | 源 |
|---|---|---|---|---|---|---|---|---|
| `fire_breath` | 龙息 | A | 240 | Stamina 30 | Cone 35° / 6 | `DamageDice(Fire, Dice(6, 8, 10))`, `Ignite(Other, 0.8)`, `Spread("fire", 3, 0.4)` | cast@1 | 必含（R-18） |
| `frost_breath` | 霜息 | A | 240 | Stamina 30 | Cone 35° / 5 | `DamageDice(Ice, Dice(5, 8, 8))`, `ApplyEffectTo(Other, "chilled", 1.0, 60)`, `If(Chance(0.5), ApplyEffectTo(Other, "freezing", 0.6, 40), NoOp)` | cast@1 | 新增 |
| `acid_breath` | 酸息 | A | 240 | Stamina 30 | Cone 30° / 5 | `DamageDice(Poison, Dice(5, 6, 6))`, `ApplyEffectTo(Other, "corroded", 0.7, 60)`, `ApplyEffectTo(Other, "poisoned", 0.6, 60)` | cast@1 | 新增 |
| `lightning_breath` | 雷息 | A | 240 | Stamina 30 | Line / 6 | `DamageDice(Magic, Dice(5, 8, 8))`, `ApplyEffectTo(Other, "stunned", 0.35, 20)`, `ApplyEffectTo(Other, "electrified", 0.4, 20)` | cast@1 | 新增 |
| `poison_breath` | 毒息 | A | 180 | Stamina 20 | Cone 30° / 4 | `DamageDice(Poison, Dice(4, 6, 6))`, `ApplyEffectTo(Other, "poisoned", 0.8, 80)` | cast@1 | 新增 |
| `sand_breath` | 沙息 | A | 180 | Stamina 20 | Cone 30° / 4 | `DamageDice(Cut, Dice(3, 6, 6))`, `ApplyEffectTo(Other, "blinded", 0.5, 20)`, `ApplyEffectTo(Other, "sandblasted", 0.5, 60)` | cast@1 | 新增 |
| `steam_breath` | 蒸汽吐息 | A | 180 | Stamina 20 | Cone 30° / 4 | `DamageDice(Fire, Dice(4, 6, 4))`, `ApplyEffectTo(Other, "scalded", 0.8, 30)` | cast@1 | 新增 |
| `sleep_breath` | 眠息 | A | 300 | Stamina 25 | Cone 30° / 4 | `ApplyEffectTo(Other, "slowed", 0.7, 60)`, `If(Chance(0.35), ApplyEffectTo(Other, "torpor", 0.35, 200), NoOp)` | cast@1 | 新增 |
| `terror_roar` | 恐怖咆哮 | A | 600 | Stamina 20 | Aura 4 / 16 | `ForEach(AllIn(16, Not(Tag("dragon"))), ApplyEffect("feared", 1.0, 200))` | cast@1 | 新增（草案 20 红龙 sample） |
| `sonic_screech` | 音波尖啸 | A | 120 | Stamina 15 | Circle 4 / 4 | `ForEach(Enemies(4), ApplyEffect("stunned", 0.3, 15))`, `ForEach(Enemies(4), ApplyEffect("buffeted", 0.5, 40))` | cast@1 | 新增 |
| `ink_cloud` | 墨雾 | A | 100 | Stamina 10 | Circle 3 / 3 | `ForEach(AllIn(3, Not(Tag("aquatic"))), ApplyEffect("blinded", 0.6, 20))`, `ApplyEffect("stealthed", 1.0, 60)` | cast@1 | 新增 |
| `web_shot` | 吐丝 | A | 60 | Stamina 10 | Line / 5 | `ApplyEffectTo(Other, "slowed", 0.9, 80)`, `ApplyEffectTo(Other, "stunned", 0.2, 15)` | projectile@2 | 新增 |

#### 4.5.2 近战与战技族 Melee / Combat（12 条）

| id | 中文 | 类型 | 冷却 | 成本 | 形状 / 范围 | 核心效果 | 动画 | 源 |
|---|---|---|---|---|---|---|---|---|
| `charge` | 冲锋 | A | 60 | Stamina 15 | Line / 4 | `PushIntent("charge", Other, 60)`, `DamageDice(Bash, Dice(2, 6, 4))`, `ApplyEffectTo(Other, "trampled", 0.6, 20)` | hit@2 | 新增 |
| `pounce` | 扑击 | A | 40 | Stamina 10 | Melee 2 | `DamageDice(Pierce, Dice(2, 8, 4))`, `ApplyEffectTo(Other, "stunned", 0.5, 15)` | hit@2 | 新增 |
| `constrict` | 缠绕 | A | 80 | Stamina 20 | Melee 1 | `ApplyEffectTo(Other, "slowed", 1.0, 60)`, `DamageDice(Bash, Dice(1, 6, 2))`, `PushIntent("immobilized", Other, 60)` | hit@2 | 新增 |
| `trample` | 践踏 | A | 80 | Stamina 20 | Circle 2 / 2 | `ForEach(AllIn(2, Not(Tag("giant"))), DamageDice(Bash, Dice(3, 6, 6)))`, `ApplyEffectTo(Other, "trampled", 0.8, 20)` | hit@2 | 新增 |
| `tail_swipe` | 尾扫 | A | 60 | Stamina 15 | Cone 90° / 2 | `ForEach(Enemies(2), DamageDice(Bash, Dice(2, 8, 6)))`, `ApplyEffectTo(Other, "stunned", 0.3, 15)` | hit@2 | 新增 |
| `horn_gore` | 角撞 | A | 50 | Stamina 12 | Melee 1 | `DamageDice(Pierce, Dice(3, 6, 6))`, `ApplyEffectTo(Other, "bleeding", 0.6, 120)` | hit@2 | 新增 |
| `bite_rend` | 撕咬 | A | 30 | Stamina 8 | Melee 1 | `DamageDice(Cut, Dice(2, 8, 4))`, `ApplyEffectTo(Other, "bleeding", 0.5, 120)` | hit@2 | 新增 |
| `claw_rake` | 爪击 | A | 30 | Stamina 8 | Melee 1 | `DamageDice(Cut, Dice(2, 6, 4))`, `ApplyEffectTo(Other, "bleeding", 0.4, 120)` | hit@2 | 新增 |
| `venom_bite` | 毒牙 | A | 40 | Stamina 8 | Melee 1 | `DamageDice(Pierce, Dice(1, 6, 2))`, `ApplyEffectTo(Other, "poisoned", 0.8, 60)` | hit@2 | 新增 |
| `paralytic_sting` | 麻痹尾刺 | A | 60 | Stamina 10 | Melee 1 | `DamageDice(Pierce, Dice(1, 4, 1))`, `ApplyEffectTo(Other, "stunned", 0.6, 30)` | hit@2 | 新增 |
| `shield_bash` | 盾击 | A | 40 | Stamina 10 | Melee 1 | `DamageDice(Bash, Dice(1, 8, 2))`, `ApplyEffectTo(Other, "stunned", 0.4, 15)` | hit@2 | 新增 |
| `cleave` | 顺劈 | A | 50 | Stamina 12 | Cone 90° / 2 | `ForEach(Enemies(2), DamageDice(Cut, Dice(2, 8, 6)))`, `ApplyEffectTo(Other, "bleeding", 0.5, 120)` | hit@2 | 新增 |

#### 4.5.3 神话与神使族 Mythic / Divine（12 条）

| id | 中文 | 类型 | 冷却 | 成本 | 形状 / 范围 | 核心效果 | 动画 | 源 |
|---|---|---|---|---|---|---|---|---|
| `cleanse` | 净化 | A | 120 | None | Aura 3 / 3 | `ForEach(Allies(3), RemoveEffectFrom(Other, "plagued"))`, `ForEach(Allies(3), RemoveEffectFrom(Other, "cursed"))`, `ForEach(Allies(3), RemoveEffectFrom(Other, "blighted"))`, `ForEach(Allies(3), Heal(Other, 10))` | cast@1 | 必含（R-44） |
| `holy_aura` | 圣光光环 | U | 20 | None | Aura 4 | `ForEach(AllIn(4, Tag("undead")), Damage(Holy, 2))`, `ForEach(Allies(4), ApplyEffect("blessed", 0.3, 80))` | none | 新增 |
| `purify_aura` | 净化光环 | U | 20 | None | Aura 3 | `ForEach(AllIn(3, HasEffect("corrupted")), Chain([RemoveEffect("corrupted"), ApplyEffect("blessed", 0.3, 200)]))` | none | 新增（R-63 能力化） |
| `divine_judgment` | 神圣裁决 | A | 300 | Stamina 25 | Single / 8 | `DamageDice(Holy, Dice(4, 10, 10))`, `ApplyEffectTo(Other, "smitten", 0.6, 60)` | cast@1 | 新增 |
| `phoenix_rebirth` | 凤凰涅槃 | R | 0 | None | Single / 0 | `SetFlag("reborn_once")`, `Heal(Self, 2000)`, `ApplyEffect("rebirth_flame", 1.0, 120)`, `Spawn("fire_elemental", 1, 1)`, `Log("myth", "myth.phoenix_rebirth")`；触发 `would_die` | cast@1 | 新增（R-75 能力化） |
| `regeneration` | 再生 | P | 0 | None | Single / 0 | `Heal(Self, 3)`, `If(Chance(0.25), ApplyEffect("regrowing", 1.0, 40), NoOp)` | none | 新增 |
| `hydra_regrowth` | 九头再生 | R | 60 | None | Single / 0 | `Heal(Self, 10)`, `ApplyEffect("regrowing", 0.5, 40)`；触发 `damaged` | none | 新增（R-74 能力化） |
| `dragon_fear_aura` | 龙威光环 | U | 20 | None | Aura 12 | `ForEach(AllIn(12, Tag("herbivore")), ApplyEffect("feared", 1.0, 150))` | none | 新增（R-07 能力化） |
| `qilin_blessing` | 麒麟赐福 | U | 50 | None | Aura 4 | `ForEach(AllIn(4, Tag("plant_like")), ApplyEffect("fertile_ground", 0.6, 600))`, `ApplyEffect("blessed_land", 0.6, 400)`, `Emit("qilin_blessing")` | none | 新增（R-76 能力化） |
| `kraken_maelstrom` | 海怪漩涡 | A | 200 | Stamina 25 | Circle 4 / 8 | `ForEach(AllIn(4, CanSenseTarget("vessel")), DamageDice(Bash, Dice(3, 8, 8)))`, `ApplyEffectTo(Other, "slowed", 0.8, 60)` | cast@1 | 新增（R-19 能力化） |
| `leviathan_swallow` | 利维坦吞噬 | A | 240 | Stamina 30 | Melee 2 | `DamageDice(Bash, Dice(4, 10, 10))`, `ApplyEffectTo(Other, "suffocating", 0.5, 20)` | hit@2 | 新增（R-71 能力化） |
| `lich_summon` | 巫妖唤亡 | A | 200 | Mana 30 | Circle 8 / 8 | `Spawn("skeleton", 2, 3)`, `Emit("lich_summon")`, `ApplyEffect("necrosis", 0.3, 60)` | cast@1 | 新增（R-78 能力化） |

#### 4.5.4 被动 · 反应 · 光环族 Passive / Reaction / Aura（12 条）

| id | 中文 | 类型 | 冷却 | 成本 | 形状 / 范围 | 核心效果 | 动画 | 源 |
|---|---|---|---|---|---|---|---|---|
| `camouflage` | 伪装 | P | 40 | None | Single / 0 | `ApplyEffect("stealthed", 1.0, 40)`；条件 `Any([InShade, InBiome("grove"), InBiome("forest"), InBiome("reef")])` | none | 新增 |
| `plague_carrier` | 带疫者 | P | 0 | None | Single / 0 | `ApplyEffect("carrier_plague", 1.0, 0)`；条件 `Tag("vector")` | none | 新增（R-39 能力化） |
| `poison_skin` | 毒肤 | R | 20 | None | Melee 1 | 触发 `damaged`：`ApplyEffectTo(Other, "poisoned", 0.5, 60)` | none | 新增 |
| `burning_aura` | 灼焰光环 | U | 20 | None | Aura 2 | `ForEach(AllIn(2, Not(Tag("fire_immune"))), If(Chance(0.2), ApplyEffect("burning", 1.0, 40), NoOp))` | none | 新增 |
| `chill_aura` | 霜寒光环 | U | 20 | None | Aura 2 | `ForEach(AllIn(2, Not(Tag("cold_immune"))), If(Chance(0.3), ApplyEffect("chilled", 1.0, 40), NoOp))` | none | 新增 |
| `pack_howl` | 群嚎 | U | 80 | None | Aura 10 | `Emit("territory_howl")`, `ForEach(Allies(10), ApplyEffect("rally", 0.4, 60))`, `ForEach(AllIn(10, Not(Tag("pack_mate"))), ApplyEffect("wary", 0.4, 80))` | none | 新增（R-53 能力化） |
| `alpha_call` | 头领长啸 | A | 120 | Stamina 10 | Aura 20 | `Emit("rally_call")`, `ForEach(Allies(20), PushIntent("regroup", Self, 120))`, `ApplyEffect("rally", 0.5, 90)` | cast@1 | 新增（R-31 能力化） |
| `alarm_cry` | 警报尖啸 | A | 30 | Stamina 5 | Aura 12 | `Emit("alarm_call")`, `ForEach(Allies(14), PushIntent("flee", Other, 90))`, `ApplyEffect("panicked", 0.3, 60)` | cast@1 | 新增（R-29 能力化） |
| `swarm_mind` | 群体意识 | U | 40 | None | Aura 8 | `ForEach(Allies(8), ApplyEffect("rally", 0.4, 60))`, `ForEach(Allies(8), PushIntent("fight", Other, 60))` | none | 新增 |
| `carrion_feast` | 腐食 | R | 0 | None | Single / 0 | 触发 `ate` + `EventArgEq("food", "carrion")`：`Heal(Self, 5)`, `If(Chance(0.25), ApplyEffect("sickened", 1.0, 200), NoOp)` | none | 新增（R-41 能力化） |
| `blood_scent` | 嗜血 | R | 60 | None | Single / 0 | 触发 `damaged`：`If(Chance(0.4), ApplyEffect("berserk", 1.0, 120), NoOp)` | none | 新增 |
| `berserk_rage` | 困兽之怒 | R | 120 | None | Single / 0 | 触发 `damaged` + `HealthPct(Lt(0.30))`：`ApplyEffect("last_stand", 1.0, 60)`, `ApplyEffect("berserk", 0.5, 120)` | none | 新增（R-27 能力化） |

#### 4.5.5 智慧种族与文明族 Sapient / Civilization（12 条）

| id | 中文 | 类型 | 冷却 | 成本 | 形状 / 范围 | 核心效果 | 动画 | 源 |
|---|---|---|---|---|---|---|---|---|
| `war_cry` | 战吼 | A | 120 | Stamina 15 | Circle 3 / 4 | `ForEach(Enemies(4), ApplyEffect("intimidated", 0.6, 60))`, `ForEach(Allies(4), ApplyEffect("rally", 0.5, 90))` | cast@1 | 新增 |
| `rally_banner` | 战旗号令 | U | 60 | None | Aura 6 | `ForEach(Allies(6), ApplyEffect("rally", 0.6, 90))`；条件 `Tag("standard_bearer")` | none | 新增 |
| `shield_wall` | 盾墙 | U | 40 | None | Aura 3 | `ForEach(Allies(3), ApplyEffect("guardian_ward", 0.5, 200))` | none | 新增 |
| `heal_herb` | 草药包扎 | A | 80 | Items([("cloth", 1)]) | Single / 1 | `Heal(Other, 15)`, `RemoveEffectFrom(Other, "bleeding")` | cast@1 | 新增 |
| `field_medicine` | 战地医术 | A | 120 | Items([("herb_common", 1)]) | Single / 1 | `Heal(Other, 25)`, `RemoveEffectFrom(Other, "poisoned")`, `RemoveEffectFrom(Other, "infected_wound")` | cast@1 | 新增 |
| `inspire_speech` | 鼓舞演说 | A | 200 | Stamina 10 | Aura 6 | `ForEach(Allies(6), ApplyEffect("inspired", 0.5, 400))`, `ForEach(Allies(6), ApplyEffect("confident", 0.5, 200))` | cast@1 | 新增 |
| `intimidate_shout` | 威慑呵斥 | A | 100 | Stamina 10 | Circle 3 / 5 | `ForEach(Enemies(5), ApplyEffect("intimidated", 0.6, 60))`, `ForEach(Enemies(5), If(Chance(0.4), ApplyEffect("demoralized", 0.4, 300), NoOp))` | cast@1 | 新增 |
| `sneak_attack` | 背刺 | A | 60 | Stamina 10 | Melee 1 | 条件 `HasEffect("stealthed")`：`DamageDice(Pierce, Dice(3, 6, 6))`, `ApplyEffectTo(Other, "surprised", 1.0, 60)`, `RemoveEffect("stealthed")` | hit@2 | 新增 |
| `track_prey` | 追踪猎物 | A | 120 | Stamina 5 | Single / 12 | `Emit("track")`, `PushIntent("track", Other, 120)` | cast@1 | 新增 |
| `tame_call` | 驯唤 | A | 60 | Stamina 5 | Single / 4 | `ApplyEffectTo(Other, "calm", 0.6, 60)`, `PushIntent("approach", Other, 40)` | cast@1 | 新增（R-13 能力化） |
| `ride_charge` | 骑战冲锋 | A | 80 | Stamina 20 | Line / 5 | 条件 `HasFlag("ridden_by")`：`DamageDice(Bash, Dice(3, 6, 6))`, `ApplyEffectTo(Other, "trampled", 0.7, 20)` | hit@2 | 新增（R-36 能力化） |
| `desperate_fury` | 背水一搏 | R | 120 | None | Single / 0 | 触发 `damaged` + `HealthPct(Lt(0.30))`：`PushIntent("fight", Other, 80)`, `ApplyEffect("last_stand", 1.0, 60)` | none | 新增（R-27 能力化） |

#### 4.5.6 自然与特殊族 Nature / Special（12 条）

| id | 中文 | 类型 | 冷却 | 成本 | 形状 / 范围 | 核心效果 | 动画 | 源 |
|---|---|---|---|---|---|---|---|---|
| `burrow` | 掘地潜伏 | A | 100 | Stamina 10 | Single / 0 | `SetState("burrowed")`, `ApplyEffect("stealthed", 1.0, 120)`, `RemoveEffect("revealed")` | cast@1 | 新增 |
| `shapeshift` | 拟形 | A | 120 | Mana 10 | Single / 0 | `SetState("disguised")`, `ApplyEffect("stealthed", 1.0, 60)`, `RemoveEffect("revealed")` | cast@1 | 新增（R-48 能力化） |
| `mimic_disguise` | 拟态伪装 | P | 60 | None | Single / 0 | 条件 `Tag("mimic")` 且 `Not(HasFlag("revealed"))`：`SetState("disguised")`, `ApplyEffect("stealthed", 1.0, 60)` | none | 新增（R-47/R-49 能力化） |
| `split_ooze` | 软体分裂 | R | 200 | Hp 20 | Single / 0 | 触发 `damaged` + `HealthPct(Lt(0.5))`：`Spawn("slime", 1, 1)`, `Heal(Self, 2)` | cast@1 | 新增（R-84 能力化） |
| `beaver_dam` | 筑坝 | A | 400 | Stamina 10 | Single / 1 | `PlaceStructure("beaver_dam", 1)`；条件 `Tag("engineer")` 且 `InWater` | cast@1 | 新增（R-85 能力化） |
| `nest_guard` | 护巢 | R | 30 | Stamina 5 | Single / 6 | 触发 `sense` + `Exists(Nearest("egg", 6))`：`PushIntent("fight", Other, 120)`, `Emit("alarm_call")` | hit@2 | 新增（R-28 能力化） |
| `herd_wall` | 兽群防御圈 | U | 60 | None | Aura 6 | `ForEach(Allies(6), ApplyEffect("guardian_ward", 0.4, 120))`；条件 `Tag("herd")` | none | 新增（R-32 能力化） |
| `stampede_run` | 惊群奔逃 | R | 120 | None | Aura 10 | 触发 `hazard`：`ForEach(Allies(10), PushIntent("flee", Zone("hazard"), 180))`, `ApplyEffect("stampede", 0.6, 120)` | none | 新增（R-45 能力化） |
| `thorns` | 荆棘反伤 | R | 20 | None | Melee 1 | 触发 `damaged`：`ApplyEffectTo(Other, "bleeding", 0.5, 120)` | none | 新增 |
| `eel_shock` | 电鳗放电 | A | 40 | Stamina 8 | Melee 1 | `DamageDice(Magic, Dice(2, 6, 4))`, `ApplyEffectTo(Other, "stunned", 0.4, 20)`, `ApplyEffectTo(Other, "electrified", 0.5, 20)` | hit@2 | 新增 |
| `dust_cloud` | 扬尘 | A | 80 | Stamina 10 | Circle 3 / 4 | `ForEach(Enemies(3), ApplyEffect("blinded", 0.5, 20))`, `ForEach(Enemies(3), ApplyEffect("sandblasted", 0.5, 60))` | cast@1 | 新增 |
| `migration_call` | 迁徙召唤 | A | 400 | Stamina 5 | Aura 10 | `Emit("migration_call")`, `ForEach(Allies(10), PushIntent("migrate", None, 2400))` | cast@1 | 新增（R-21 能力化） |

> 计数核对：12 + 12 + 12 + 12 + 12 + 12 = **72**；类型分布 A 46 / P 4 / R 11 / U 11（按上表逐行统计复核）；`fire_breath`、`cleanse` 均在第 1、3 族首行。动画分布：`cast@1` 31 / `hit@2` 17 / `projectile@2` 1 / `none` 23；全部满足 `^(none|[a-z_]+@[0-9]+)$`。

### 4.6 加载期校验（AB-V01…AB-V10）

| 编号 | 规则 |
|---|---|
| AB-V01 | `id` 唯一、正则 `^[a-z][a-z0-9_]{1,31}$`；`icon_id` 若写出须 `== "icon_ability_"+id`（被动/光环可复用但须登记）；`loc` 若写出须 `== "ability."+id` |
| AB-V02 | `kind` ∈ 4 类；`Aura ⇒ target == Self` 且 `shape` 为 `Aura`；`Passive/Reaction ⇒ cost == None` 或仅 `Hp` |
| AB-V03 | `cooldown ≤ 4000`；`range_cells ≤ 20`；`Cone.deg ∈ [15, 180]`；`Circle.radius ∈ [1, 8]`；`Aura.radius ∈ [1, 20]`；`Melee.reach ∈ [1, 2]` |
| AB-V04 | `effects` 只含 `wb_data::dsl::atoms::Effect`；`ApplyEffect*` 引用的状态 id 必须存在（SE-V05 同源）；`Spawn/Summon/Transform` 引用的物种 id 必须存在于 `creatures.ron`（content-batch2 101 物种 ∪ 蓝图样例）；`PlaceStructure` 引用 `buildings.ron` |
| AB-V05 | `conditions` 只含 `wb_data::dsl::atoms::Condition`；`trigger_events` 每项 ∈ `registry.events`；`cost: Items` 的 ItemId ∈ `registry.items` 且数量 ∈ [1, 10] |
| AB-V06 | `animation_event` 匹配 `^(none\|[a-z_]+@[0-9]+)$`，帧号 < 对应动画帧数（ART-T13：`fight` 5 帧版 `hit` 帧 = 2；`cast@1`/`projectile@2`）；`sfx_cue` 前缀 ∈ {`cr_`,`hum_`,`pwr_`,`wx_`,`stg_`} 且存在于 `AUDIO_PLAN.md` 与 `wb_render/src/audio/table.rs` |
| AB-V07 | `CreatureDef.signature_abilities[].id` 必须在本表存在；`CreatureDef.myth.immune[]` 为伤害通道 `DmgType`（`creature.rs:637`，`Vec<DmgType>`），**不是**状态标签；状态免疫用 `CreatureDef.tags`（`fire_immune`/`immune_plague`/`undead`/`holy` 等）与 `StatusEffectDef.immunity_tags` 对齐（`immunity_tags ⊆ registry.tags`） |
| AB-V08 | 必含项：`fire_breath`（`tags` 含 `dragon`）与 `cleanse`（`effects` 含 `RemoveEffect("plagued")` 或 `RemoveEffectFrom(Other, "plagued")`）存在且分别被 `R-18`/`R-44` 的 `Event("ability:<id>")` 引用（CI 门禁） |
| AB-V09 | 禁止在 `effects` 内出现 `SetWeather`/`Doom`/`SeaLevel` 类非生物原子；`Spawn/Summon` 的 `count ≤ 4`（防止能力变成神力通道） |
| AB-V10 | `lod_note` 非空；每个 `AbilityKind` 至少 2 条；每个 `tags` 族（元素/近战/神话/被动/智慧/自然）至少 10 条（warning） |

### 4.7 RON 示例（摘自 `data/abilities_effects.sample.ron`）

```ron
AbilityDef(
  id: "fire_breath", loc: "ability.fire_breath", kind: Active,
  cooldown: 240, cost: Some(Stamina(30)), target: Enemy,
  shape: Cone(deg: 35), range_cells: 6,
  effects: [DamageDice(Fire, Dice(6, 8, 10)), Ignite(Other, 0.8), Spread("fire", 3, 0.4)],
  conditions: [Tag("dragon")], trigger_events: [],
  animation_event: "cast@1", sfx_cue: "cr_dragon_roar_generic",
  tags: ["mythic", "fire", "dragon"], lod_note: "LOD3 状态表触发；LOD2 降级为 240 tick 事件掷骰；LOD0/1 不逐个体执行",
)

AbilityDef(
  id: "cleanse", loc: "ability.cleanse", kind: Active,
  cooldown: 120, cost: None, target: Ally,
  shape: Aura(radius: 3), range_cells: 3,
  effects: [ForEach(Allies(3), RemoveEffectFrom(Other, "plagued")),
            ForEach(Allies(3), RemoveEffectFrom(Other, "cursed")),
            ForEach(Allies(3), RemoveEffectFrom(Other, "blighted")),
            ForEach(Allies(3), Heal(Other, 10))],
  conditions: [Any([HasEffect("plagued"), HasEffect("cursed"), HasEffect("blighted")])], trigger_events: [],
  animation_event: "cast@1", sfx_cue: "pwr_heal",
  tags: ["cleanse", "holy", "heal"], lod_note: "事件驱动（R-44 监听 ability:cleanse）；LOD1 走聚落卫生摘要",
)
```

## 5. 状态 × 能力 × 规则 的交叉索引（已引用闭环）

### 5.1 规则 → 状态 / 能力的双向核对（`rules.sample.ron` 96 条）

| 规则组（规则号） | 施加/移除的状态 | 对应能力（`ability:<id>`） | 闭环说明 |
|---|---|---|---|
| 捕食 R-01…R-05、R-25…R-27 | `sated`（前置）、`berserk`（前置）、`panicked`、`pack_fervor`、`stunned`（R-25）、`last_stand`（R-27）、`stealthed`（R-25 flag 前置） | `pounce`、`berserk_rage`、`desperate_fury`、`pack_howl` | R-25 用 `HasFlag("stealthed")` 与 `stealthed` 状态的 `on_apply: SetFlag("stealthed")` 对齐（§3.7） |
| 恐惧/群体 R-06…R-07、R-28…R-32、R-45…R-46、R-53、R-95 | `feared`、`panicked`、`rally`、`swarmed`、`stampede`、`agitated`、`wary` | `terror_roar`、`dragon_fear_aura`、`alarm_cry`、`alpha_call`、`war_cry`、`pack_howl`、`stampede_run` | R-07 用 `PushIntent("flee")` + 日志，`dragon_fear_aura` 能力化等价 |
| 战斗/元素 R-08…R-10、R-23、R-64…R-69 | `smoldering_light`、`quenched`、`wet`、`stunned`、`scalded`、`corroded`、`chilled`、`slowed`、`blinded` | `fire_breath`、`frost_breath`、`acid_breath`、`lightning_breath`、`steam_breath`、`dust_cloud`、`eel_shock` | R-18 显式 `Event("ability:fire_breath")`；其余元素规则由状态互斥表（`wet`×`burning` 等）保证不双挂 |
| 疾病 R-11、R-39…R-43 | `plagued`、`carrier_plague`、`sickened` | `plague_carrier` | R-42 监听 `Event("effect_expired")` 且 `EventArgEq("effect", "plagued")`（样例方言 `EventArg("effect") == "plagued"` 的 wb_data 写法）→ `AddTrait("immune_plague")`，与 `plagued.immunity_tags` 含 `immune_plague` 闭环 |
| 驯化/骑乘 R-13、R-33…R-38 | `feared`（前置）、`exhausted`（前置）、`trampled`（R-36 旧写法 `trample`，迁移别名） | `tame_call`、`ride_charge`、`charge` | R-34 `Not(HasEffect("exhausted"))` 与 `exhausted` 定义一致；R-36 的自我施加语义由 `frenzied` 承接（content-batch2 `r39_war_beast_charge`） |
| 共生/寄生 R-14…R-15、R-50…R-52 | `parasites`（移除）、`parasitized`（施加）、`calm`、`soothed`（content-batch2 对应 `r57`/`r58`） | —（规则原子直接表达） | `parasites` 仅作 `RemoveEffectFrom` 目标，状态仍须定义（§3.1） |
| 亡灵/神话 R-16…R-19、R-70…R-82 | `rot`、`weakened`、`necrosis`、`regrowing`、`rebirth_flame`、`blessed_land`、`smitten`、`torpor`、`enraged`（content-batch2 `r81`/`r86`） | `phoenix_rebirth`、`hydra_regrowth`、`qilin_blessing`、`divine_judgment`、`lich_summon`、`kraken_maelstrom`、`leviathan_swallow` | R-75/R-74/R-76/R-78/R-81 的 `then` 与对应能力 `effects` 语义一致（能力化不改数值；`phoenix_rebirth` 补 `SetFlag("reborn_once")`、`Spawn` 改 `fire_elemental`、`Heal(Self, 2000)`） |
| 拟态 R-47…R-49 | `stealthed`、`revealed`、`surprised`（R-49 旧写法 `surprise`，迁移别名） | `mimic_disguise`、`shapeshift`、`sneak_attack`、`ink_cloud` | R-47 用 `SetFlag("revealed")`，R-48 用 `HasEffect("revealed")`，`revealed` 状态 `on_apply: SetFlag("revealed")` 双写对齐 |
| 领地/文化 R-22、R-24、R-53…R-55 | `intimidated`、`terrified_myth`、`wary`、`contested` | `intimidate_shout`、`war_cry` | R-24 的 `terrified_myth` 600 tick 与 `GiveBelief` TTL 600 对齐 |
| 天气/环境 R-17、R-20…R-21、R-91…R-94 | `weakened`、`buffeted`、`travel_worn`、`chilled`、`heatstroke`、`wet`、`burning`（R-93 移除） | `migration_call` | R-93 `RemoveEffect("burning")` 与 `burning.remove_conditions` 双保险（规则移除 + 环境自解） |
| 净化/腐化 R-44、R-62…R-63、R-76 | `plagued`/`cursed`/`blighted`（移除）、`corrupted`、`blessed_land` | `cleanse`、`purify_aura`、`holy_aura` | R-44 显式 `Event("ability:cleanse")`；R-63 与 `purify_aura` 同构 |

> 核对结论：96 条规则里所有状态引用（50 个 id，含 2 个迁移别名 `trample`/`surprise`）均可在 §3 找到定义（或别名映射）；2 个 `ability:*` 事件（`fire_breath`、`cleanse`）均可在 §4 找到定义；无「规则引用但表内缺失」项。

### 5.2 `creatures.sample.ron` 的 `AttackDef.effects` 引用

`creatures.sample.ron` 中 7 处 `AttackDef.effects` 引用 `poisoned`（0.35,60）、`plagued`（0.25,600）、`burning`（0.4,40）、`chilled`（0.4,40）——均在 §3 有定义；`ApplyEffect("poisoned", 0.35, 60)` 的 `duration_ticks=60` 覆盖默认值，`poisoned` 为 `Stack(5)`，重复命中叠层至 5。

### 5.3 `lore.sample.ron` 的 12 条 `BlessingDef` 与状态表的关系（不混淆）

`lore.sample.ron` 的 12 条 `BlessingDef`（`hearth_blessing/sun_burn/storm_mark/sailors_luck/leaf_grace/fruitful_year/forge_temper/dragon_blood/drowned_harvest/blight_curse/pestilence_mark/void_touch`）是 **21 章聚落/个体级 `Modifier`**（`GrowthMult/FertilityMult/DefenseMult/DiseaseResist/FireResist/SightMult/SailSpeed/LuckPermille`），走 `Modifier{blessing, scope, expires, stacks, source, hops_left}`，**不是**本稿的 `StatusEffectDef`。二者关系：
- 名字相近但不同物：`blessed_land`（状态，麒麟/法术/仪式施加）≠ `hearth_blessing`/`leaf_grace`/`fruitful_year`（`BlessingDef`，神力/信仰施加）；
- 可叠加：`BlessingDef` 改聚落产出/抗性（`GrowthMult(1100)`），`StatusEffectDef` 改个体/格修饰（`blessed`/`fertile_ground`），互不替代；
- 互斥只在同层内生效（`blessed` ↔ `cursed`；`blessed_land` ↔ `blighted`/`corrupted`）；`BlessingDef.cures`（如 `sun_burn.cures: ["pestilence_mark"]`）由 21 章 `BlessingDef` 校验，不映射到 `StatusEffectDef.dispel_by`。

### 5.4 与 `items_buildings_tech.sample.ron` / content-batch2 的物品引用

法术/仪式的 `cost: Items` 优先引用 content-batch2 `registry.items` 已登记的 id：`grain`、`wood`、`cloth`、`herb_common`、`bread`、`luxury`、`stone`、`ingot`（`content/registry.ron` 54 项）；v1.0 的 `log`/`ingot_iron` 改用 content 侧既有 `wood`/`ingot`；`potion_heal`、`herb_antidote` 仍属 `items_buildings_tech.sample.ron`/总表、content-batch2 尚未落盘（列入 §8.7 待新增物品）。`make_potion_heal`/`make_potion_antidote`/`make_potion_fever` 的产物分别对应 `spell_healing_light`、`spell_ward_plague` 与 `fever` 状态；炼金物品是「物品侧解药」，法术是「职业侧施法」，两条通道互不替代（08 章 §医疗双通道口径）。

## 6. `SpellDef` Schema 与 24 条全表（Spell 12 + Ritual 12）

### 6.1 字段表

| 字段 | 类型 | 默认/范围 | 约束与语义 |
|---|---|---|---|
| `id` | `String`（`SpellId`） | 必填 | `spell_<school>_<verb>` 或 `ritual_<noun>`；`^[a-z][a-z0-9_]{1,39}$`（≤40）；全局唯一 |
| `loc` | `Option<String>` | 缺省派生 `spell.<id>` | 对齐 `wb_data` 的 `loc` 约定；中英文名归本地化表 |
| `kind` | `SpellKind` | 必填 | `Spell`（个人/小队施法）\| `Ritual`（建筑/聚落仪式，需 `caster: Building` 且 `cast_time ≥ 100` 且 `cost: Items`） |
| `school` | `SpellSchool` | 必填 | 闭集 8 学派：`Light \| Life \| Death \| Fire \| Frost \| Storm \| Nature \| Harvest` |
| `caster` | `Caster` | 必填 | `Creature(CreatureId)`（物种）\| `Job(JobId)`（职业）\| `Building(BuildingId)`（建筑仪式）；`Job/Building/Creature` 必须存在于 06/07 表或 content-batch2 物种/职业/建筑表（待新增项见 §8.7） |
| `cost` | `Cost` | 必填 | `Mana(u16) \| Stamina(u16) \| Energy(u16) \| Hp(u16) \| Items([(ItemId,u16)])`；`Items` 走 07 `custody` 实物扣除（数量 1..=10）；`Ritual` 必须 `Items` |
| `cast_time` | `u16` | 1..=400 tick | 施法读条；`Ritual ≥ 100`；期间被打断（`stunned`/`surprised`）则退还成本、不进冷却 |
| `range_cells` | `u8` | 0..=8 | 法术 ≤ 8；仪式 ≤ 4（以建筑为圆心） |
| `shape` | `Shape` | 必填 | `Single \| Melee(reach) \| Line \| Cone(deg) \| Circle(radius) \| Aura(radius)`；`Circle/Aura.radius ≤ 3`（法术）/ `≤ 4`（仪式） |
| `effects` | `Vec<Effect>` | 必填 | `wb_data::dsl::atoms::Effect`；**禁止** `SetWeather`/`Doom`/`SeaLevel` 类；`Spawn/Summon` 的 `count ≤ 4`；`Damage/Heal` 量 ∈ [0, 2000] |
| `cooldown` | `u16` | 0..=1600 tick | 个人/建筑冷却；`(spell_id, caster_id)` 环形表 |
| `conditions` | `Vec<Condition>` | `[]` | `wb_data::dsl::atoms::Condition` 子集（`Tag("sapient")`、`HealthPct`、`HasEffect`、`InBiome`、`Weather` 等） |
| `animation_event` | `String` | `"cast@1"` | `"<anim>@<frame>"`；`Ritual` 用建筑/施法者 `cast` 动画或 `"none"` |
| `sfx_cue` | `String` | 必填 | 只用既有前缀（`pwr_*`/`hum_*`/`cr_*`/`wx_*`/`stg_*`）；法术默认 `pwr_*`（治愈/祝福/诅咒/伤害）；须存在于 `AUDIO_PLAN.md` |
| `boundary_note` | `String` | 必填 | 与 21 章神力/祝福/末日边界的说明（§1.3 硬约束；须含 `PlagueRun`/`PowerOp`/`BlessingDef`/`Doom` 至少一个关键词） |
| `tags` | `Vec<String>` | `[]` | 学派/职业/信仰标签（如 `light`、`heal`、`priest`、`hearth_ancestors`） |
| `icon_id` | `Option<String>` | 缺省派生 `icon_<id>` | 即 `icon_spell_healing_light` / `icon_ritual_hearth_renewal`（避免 `icon_spell_spell_*` 双前缀）；归 `icon_registry.ron` |

### 6.2 施法流程（写死）

1. **选目标**：06 章 `Job`/`Person` 或 08 章聚落事务按 `conditions` 与 `range_cells` 选目标；`caster: Building` 的仪式由 07 章建筑运行态在 `cast_time` 内锁定建筑与参与者。
2. **扣费**：`Mana/Stamina/Energy/Hp` 从施法者即时扣；`Items` 从聚落库存走 `custody::transfer` 实物转移（禁止直接改数字，21 §4.3(d) 同口径）。
3. **读条**：`cast_time` 期间施法者处于 `casting` 状态；被 `stunned`/`surprised`/`damage` 打断则退还成本（`Items` 原路退回）、不进冷却。
4. **入队**：读条完成 → `effects` 入 `EffectQueue`（`source = spell:<id>`，`priority = 100 + cast_time/10`）→ 播 `animation_event`/`sfx_cue`。
5. **冷却**：`cooldown` 起算；`Ritual` 由建筑维护（`durability` 不足则仪式失败）。
6. **与 21 章边界**：法术不得写 `FaithWorld`/`WeatherState`/`Hazards`/`DoomRun`；仪式完成可 `Emit("cleanse_ritual")`/`Emit("miracle")` 等**已登记**事件，21 章 `FAITH` 系统在 40 tick 账期按 `shrine` 在场信徒结算 `favor`（21 §5.3），**本稿不直接改 `favor`**。

### 6.3 24 条全表

> 读表：所有 `effects` 均为 `wb_data::dsl::atoms` 方言；`Heal(Other, N)` 表示治疗目标（`Other`）；`ForEach(Allies(r), …)` 为对半径内盟友逐个生效（`Aura` 型法术/仪式统一写法）；`animation_event` 缺省 `cast@1`、`sfx_cue` 见 §4.5.0 映射、`icon_id` 按 §1.4 派生 `icon_<id>`、`loc` 派生 `spell.<id>`，表内不逐条重复。

#### 6.3.1 法术 Spell（12 条：Light 2 / Life 2 / Death 2 / Fire 1 / Frost 1 / Storm 1 / Nature 2 / Harvest 1）

| id | 中文 | 学派 | 施法者 | 成本 | 读条 | 范围/形状 | 核心效果 | 冷却 | 备注（边界） |
|---|---|---|---|---|---|---|---|---|---|
| `spell_healing_light` | 治愈之光 | Light | Job(`priest`) | Mana 20 | 40 | 6 / Single | `Heal(Other, 30)`, `ApplyEffectTo(Other, "blessed", 1.0, 200)` | 120 | 单体治疗；不结束聚落级 `PlagueRun`（21 章 `heal` 神力） |
| `spell_sun_ward` | 曦阳护盾 | Light | Job(`priest`) | Mana 25 | 50 | 4 / Single | `ApplyEffectTo(Other, "guardian_ward", 1.0, 200)`, `RemoveEffectFrom(Other, "cursed")` | 200 | 个体护盾；不替代 21 章 `sun_burn` 祝福 |
| `spell_mend_wounds` | 愈合术 | Life | Job(`healer`) | Mana 15 | 30 | 3 / Single | `Heal(Other, 20)`, `RemoveEffectFrom(Other, "bleeding")`, `RemoveEffectFrom(Other, "infected_wound")` | 80 | 与炼金药剂（物品侧 `potion_heal`，总表待内容包落盘）并行通道 |
| `spell_ward_plague` | 防疫结界 | Life | Job(`healer`) | Items(`herb_common`×2) | 60 | 3 / Circle 2 | `ForEach(Allies(2), RemoveEffectFrom(Other, "plagued"))`, `ForEach(Allies(2), RemoveEffectFrom(Other, "sickened"))`, `ForEach(Allies(2), ApplyEffect("blessed", 0.5, 200))` | 200 | 小范围个体清除，不结束聚落级 `PlagueRun`；受 20 §5.1 `max_infected` 预算约束 |
| `spell_raise_skeleton` | 唤起骸骨 | Death | Creature(`lich`) | Mana 30 | 80 | 4 / Circle 2 | `Spawn("skeleton", 2, 2)`, `ApplyEffect("necrosis", 0.3, 60)` | 300 | 仅 `Tag("undead")` 施法者；不产生聚落级亡灵潮（21 章 `Doom`） |
| `spell_blight` | 枯萎术 | Death | Creature(`vampire`) | Mana 30 | 60 | 5 / Circle 2 | `ApplyEffectTo(Other, "blighted", 0.8, 400)`, `DamageDice(Poison, Dice(2, 6, 2))` | 300 | 个体级 `blighted`；聚落级 `blight_curse` 仍由 21 `BlessingDef` 通道 |
| `spell_fireball` | 火球术 | Fire | Creature(`fire_elemental`) | Mana 25 | 40 | 6 / Circle 2 | `DamageDice(Fire, Dice(3, 8, 6))`, `Ignite(Other, 0.6)`, `ApplyEffectTo(Other, "burning", 0.5, 40)` | 120 | 点燃走 04 章 `FIRE` 系统；不改 `WeatherState` |
| `spell_frost_shard` | 冰锥术 | Frost | Creature(`ice_elemental`) | Mana 20 | 30 | 6 / Line | `DamageDice(Ice, Dice(3, 6, 4))`, `ApplyEffectTo(Other, "chilled", 0.8, 40)` | 80 | 冰面/水面由 `FreezeCell` 原子表达（规则层） |
| `spell_spark` | 电火花 | Storm | Creature(`jiao`) | Mana 15 | 25 | 5 / Line | `DamageDice(Magic, Dice(2, 6, 4))`, `ApplyEffectTo(Other, "stunned", 0.25, 15)` | 60 | 对 `wet` 目标加伤由规则 R-10 处理，不在法术内硬编码 |
| `spell_thorn_vine` | 荆棘藤蔓 | Nature | Creature(`treant`) | Mana 20 | 40 | 4 / Circle 2 | `ApplyEffectTo(Other, "slowed", 0.8, 60)`, `DamageDice(Pierce, Dice(2, 6, 2))` | 100 | 条件 `InBiome("forest")` / `InBiome("meadow")` |
| `spell_beast_call` | 唤兽术 | Nature | Creature(`elf`) | Mana 20 | 60 | 6 / Single | `ApplyEffectTo(Other, "calm", 0.6, 60)`, `PushIntent("approach", Self, 80)` | 200 | 不跨物种召唤；`Summon` 仅限 `Tag("beast")` 且 `count ≤ 2` |
| `spell_growth` | 催生术 | Harvest | Creature(`treant`) | Mana 20 | 50 | 3 / Circle 2 | `ForEach(AllIn(2, Tag("plant_like")), ApplyEffect("fertile_ground", 0.5, 600))`, `ApplyEffect("fertile_ground", 0.6, 600)` | 200 | 格级 `fertile_ground`；不替代 21 `abundance` 神力 |

#### 6.3.2 仪式 Ritual（12 条：建筑/聚落侧；`caster: Building`，`cast_time ≥ 100`，`cost: Items`）

| id | 中文 | 学派 | 施法建筑 | 成本 | 读条 | 范围/形状 | 核心效果 | 冷却 | 备注（边界） |
|---|---|---|---|---|---|---|---|---|---|
| `ritual_hearth_renewal` | 续火祭 | Harvest | Building(`hearth_shrine`) | Items(`grain`×4, `wood`×2) | 200 | 2 / Aura 3 | `ForEach(Allies(3), ApplyEffect("blessed", 0.5, 400))`, `ForEach(Allies(3), ApplyEffect("sated", 0.3, 600))` | 400 | 消耗实物；可 `Emit("miracle")` 供 21 章 `FAITH` 系统在 40 tick 账期结算 favor |
| `ritual_sun_cleansing` | 日轮净化 | Light | Building(`sun_altar`) | Items(`grain`×3, `cloth`×1) | 200 | 3 / Circle 3 | `ForEach(Allies(3), RemoveEffectFrom(Other, "cursed"))`, `ForEach(Allies(3), RemoveEffectFrom(Other, "blighted"))`, `ForEach(Allies(3), RemoveEffectFrom(Other, "corrupted"))` | 400 | 只清个体/格状态，不清聚落 `PlagueRun` |
| `ritual_tide_blessing` | 观潮祈愿 | Harvest | Building(`tide_shrine`) | Items(`grain`×3) | 200 | 3 / Aura 3 | `ForEach(Allies(3), ApplyEffect("swift_wind", 0.5, 120))`, `ForEach(Allies(3), ApplyEffect("confident", 0.5, 200))` | 400 | 渔业/航行聚落；不改 `WeatherState` |
| `ritual_ancestor_feast` | 先祖祭宴 | Harvest | Building(`hearth_shrine`) | Items(`grain`×5, `bread`×2) | 240 | 2 / Aura 3 | `ForEach(Allies(3), ApplyEffect("sated", 0.8, 600))`, `ForEach(Allies(3), ApplyEffect("loyal", 0.5, 600))` | 600 | 聚落士气；`favor` 由 21 章另算 |
| `ritual_forge_oath` | 铸炉誓 | Fire | Building(`forge`) | Items(`ingot`×2, `wood`×2) | 200 | 2 / Single | `ApplyEffectTo(Other, "inspired", 1.0, 400)`, `ApplyEffectTo(Other, "guardian_ward", 0.5, 200)` | 400 | 工匠/军队誓约；不改科技进度 |
| `ritual_forest_wake` | 林醒礼 | Nature | Building(`grove_shrine`) | Items(`grain`×3, `wood`×1) | 200 | 3 / Circle 3 | `ForEach(AllIn(3, Tag("plant_like")), ApplyEffect("fertile_ground", 0.5, 600))`, `ApplyEffect("blessed_land", 0.4, 400)` | 400 | 林地格级；不替代 21 `forest`/`abundance` 神力 |
| `ritual_dragon_tribute` | 龙焰祭 | Fire | Building(`dragon_shrine`) | Items(`luxury`×1, `grain`×3) | 240 | 2 / Aura 3 | `ForEach(Allies(3), ApplyEffect("confident", 0.5, 200))`, `ForEach(Allies(3), ApplyEffect("loyal", 0.4, 600))` | 600 | 龙裔/龙脉圣教；不召唤神话（`summon_myth` 属 21 章） |
| `ritual_harvest_thanks` | 收获祭 | Harvest | Building(`granary`) | Items(`grain`×6) | 200 | 2 / Aura 3 | `ForEach(Allies(3), ApplyEffect("sated", 0.6, 600))`, `ApplyEffect("blessed_land", 0.3, 400)` | 400 | 丰穰母教；不改 `BlessingDef` 池 |
| `ritual_mountain_oath` | 立石誓 | Nature | Building(`stone_ring`) | Items(`stone`×4) | 240 | 2 / Aura 3 | `ForEach(Allies(3), ApplyEffect("guardian_ward", 0.5, 200))`, `ForEach(Allies(3), ApplyEffect("loyal", 0.4, 600))` | 600 | 山契教；不改 `FaithWorld` |
| `ritual_sleep_rite` | 沉眠安息礼 | Death | Building(`deep_pit`) | Items(`cloth`×2, `grain`×2) | 200 | 2 / Aura 3 | `ForEach(Allies(3), ApplyEffect("torpor", 0.3, 400))`, `ForEach(Allies(3), ApplyEffect("calm", 0.5, 200))` | 600 | 沉眠者秘教；只对自愿参与者施加 `torpor`（短时长 400，不触发冬眠状态表） |
| `ritual_memorial` | 亡者悼仪 | Death | Building(`cemetery`) | Items(`cloth`×1, `grain`×2) | 160 | 2 / Aura 2 | `ForEach(Allies(2), RemoveEffectFrom(Other, "demoralized"))`, `ForEach(Allies(2), ApplyEffect("calm", 0.5, 200))` | 400 | 缓解丧亲 `demoralized`；不复活/不唤亡 |
| `ritual_void_whisper` | 虚渊低语 | Death | Building(`rift_stone`) | Items(`luxury`×1) | 200 | 2 / Single | `ApplyEffectTo(Other, "doomed_mark", 0.5, 0)`, `ApplyEffectTo(Other, "insomnia", 0.6, 400)` | 800 | 虚渊教秘仪；`doomed_mark` 无期限需 `Purify` 解除；不启动末日（`doom_start` 属 21 章） |

> 计数：Spell 12 + Ritual 12 = **24**。全部满足：`range_cells ≤ 8`、`Circle/Aura radius ≤ 3`（法术）/`≤ 4`（仪式）、`Spawn count ≤ 4`、无 `SetWeather/Doom/SeaLevel` 原子、无 `FaithWorld` 直写。**引用修复（P1-4）**：`caster` 全部改为既有 id（`priest`/`healer` 在职业总表，`priest` 在 content-batch2 jobs.ron；`lich`/`vampire`/`fire_elemental`/`ice_elemental`/`jiao`/`treant`/`elf` 均在 content-batch2 101 物种与 `creatures.sample.ron`）；`Items` 全部改为 content-batch2 `registry.items` 既有 id（`grain`/`wood`/`cloth`/`herb_common`/`bread`/`luxury`/`stone`/`ingot`）。待新增项：`Job(healer)`（总表 L1262 已有，content-batch2 jobs.ron 待补）、8 座仪式建筑（`sun_altar`/`tide_shrine`/`grove_shrine`/`dragon_shrine`/`stone_ring`/`deep_pit`/`cemetery`/`rift_stone`，总表已有定义，content-batch2 buildings.ron 待补）——见 §8.7。

### 6.4 加载期校验（SP-V01…SP-V10）

| 编号 | 规则 |
|---|---|
| SP-V01 | `id` 唯一、前缀合法（`spell_`/`ritual_`）、`^[a-z][a-z0-9_]{1,39}$`；`icon_id` 若写出须 `== "icon_"+id`；`loc` 若写出须 `== "spell."+id` |
| SP-V02 | `kind == Ritual ⇒ caster 为 Building 且 cast_time ≥ 100 且 cost 为 Items`；`kind == Spell ⇒ caster ∈ {Creature, Job}` |
| SP-V03 | `school` ∈ 8 学派；每个学派 ≥1 条；`spell_*` 与 `ritual_*` 各 ≥8 条（warning） |
| SP-V04 | `caster` 引用的 `JobId`/`BuildingId`/`CreatureId` 存在（content-batch2 ∪ 总表）；`cost: Items` 的 ItemId ∈ `registry.items` 且数量 1..=10；`cast_time ∈ [1, 400]`；`cooldown ≤ 1600` |
| SP-V05 | `range_cells ≤ 8`；`Circle/Aura.radius ≤ 3`（Spell）/`≤ 4`（Ritual）；`effects` 只含 `wb_data::dsl::atoms::Effect`；`Damage/Heal` 量 ∈ [0, 2000] |
| SP-V06 | **越界拒绝**：`effects` 出现 `SetWeather`/`Doom`/`SeaLevel` 类原子（wb_data 闭集内不存在，若未来扩展须拒绝），或 `Spawn/Summon count > 4`，或写入 `FaithWorld`/`WeatherState`/`Hazards` 字段 → error（§1.3 硬约束） |
| SP-V07 | `boundary_note` 非空且必须提到与 21 章神力的边界（关键词 `PlagueRun`/`PowerOp`/`BlessingDef`/`Doom` 至少一个） |
| SP-V08 | `conditions` 只含 `wb_data::dsl::atoms::Condition`；`Ritual` 的 `caster: Building` 必须为仪式建筑（`shrine`/`altar`/`temple`/`granary`/`forge`/`cemetery`/`grove_shrine`/`tide_shrine`/`dragon_shrine`/`stone_ring`/`deep_pit`/`rift_stone` 等 07 章建筑表） |
| SP-V09 | `animation_event` 格式同 AB-V06；`sfx_cue` 前缀 ∈ {`pwr_`,`hum_`,`cr_`,`wx_`,`stg_`} 且存在于 `AUDIO_PLAN.md` |
| SP-V10 | 每个 `Spell` 的 `effects` 中至少一个状态/治疗/伤害原子；`Ritual` 至少一个状态原子或 `Spread`；无空效果 |

### 6.5 RON 示例（摘自 `data/abilities_effects.sample.ron`）

```ron
SpellDef(
  id: "spell_healing_light", loc: "spell.spell_healing_light", kind: Spell,
  school: Light, caster: Job("priest"), cost: Mana(20), cast_time: 40,
  range_cells: 6, shape: Single,
  effects: [Heal(Other, 30), ApplyEffectTo(Other, "blessed", 1.0, 200)],
  cooldown: 120, conditions: [Tag("sapient")],
  animation_event: "cast@1", sfx_cue: "pwr_heal",
  boundary_note: "单体治疗；不结束聚落级 PlagueRun（那是 21 章 heal 神力）",
  tags: ["light", "heal", "priest"],
)
```

## 7. `DiseaseDef` Schema 与 12 条全表

### 7.1 字段表（`PlagueStrain` 与 21 §4.3 原值对齐）

| 字段 | 类型 | 默认/范围 | 约束与语义 |
|---|---|---|---|
| `id` | `String`（`DiseaseId`） | 必填 | 与 `PlagueStrain.id` 相同（`red_fever` 等）；`^[a-z][a-z0-9_]{1,31}$` |
| `loc` | `Option<String>` | 缺省派生 `disease.<id>` | 对齐 `wb_data` 的 `loc` 约定；中英文名归本地化表 |
| `strain` | `PlagueStrain` | 必填 | 21 §4.3 原字段：`{id, name, lethality, infectivity, distant_infectivity, base_lethality_speed, limit_ticks, immunity_ticks, icon}`；`lethality/infectivity/distant_infectivity ∈ [0,1000]‰`；`limit_ticks > 0`（V21-05） |
| `channels` | `Vec<Channel>` | 必填 | `Contact \| Air(radius) \| Water \| Soil \| Food \| Vector(CreatureId) \| Caravan`；与 20 §5.1 `SpreadDef.process` 对齐（`Contact/Air/Water/Soil/Event`） |
| `incubation_ticks` | `u16` | 0..=400 | 潜伏期：感染后到首次症状（`plagued` 之外追加）的延迟；期间仍可传播（`carrier` 语义） |
| `course_ticks` | `u32` | 1..=9600 | 病程；与 `strain.limit_ticks` 一致（`course_ticks == limit_ticks` 校验） |
| `lethality_permille` | `u16` | 0..=1000 | 与 `strain.lethality` 相等（冗余可读字段；DI-V02 校验） |
| `immunity_ticks` | `u32` | 0..=4800 | 与 `strain.immunity_ticks` 相等；疫后 `AddTrait("immune_plague")` 的时长（R-42） |
| `symptoms` | `Vec<(u32, String, Q12)>` | `[]` | `(起始 tick, 状态 id, 概率)`；按时间轴追加症状状态（`fever`/`coughing`/`wasting` 等），概率用 Q12 小数（0..=1]） |
| `spread_ids` | `Vec<String>` | 必填 | 引用 20 §5.1 `SpreadDef.id`（`plague_contact`/`plague_air`/`plague_water`/`plague_vector`/`plague_caravan`/`plague_soil`/`plague_food`）；至少 1 条，且与 `channels` 一一对应 |
| `on_recover` | `Vec<Effect>` | `[]` | 康复时入队（`AddTrait("immune_plague")`、`Log("disease", …)`） |
| `on_death` | `Vec<Effect>` | `[]` | 死亡时入队（`Log("disease", …)`；不直接 `Spawn`/`SpawnCorpseVariant`，由 20 规则 R-16 处理） |
| `icon_id` | `Option<String>` | 缺省派生 `icon_plague_<id>` | 与既有 `icon_plague_red_fever` 一致；显式写出时须 `== strain.icon == icon_plague_<id>` |
| `tags` | `Vec<String>` | `[]` | `plague`/`fever`/`water`/`air`/`carrion` 等 |

**`PlagueStrain` 字段语义（与 21 §4.3 / §3.9 一致，不改口径）**：

| 字段 | 单位 | 语义 |
|---|---|---|
| `lethality` | ‰（0..=1000） | 聚落级 `target_pop = pop × (1 − lethality/1000)`；`500` = 半数人口 |
| `infectivity` | ‰（0..=1000） | 邻接聚落/同聚落传播强度；`base_spread_prob(0.2) × infectivity/1000` 每季 |
| `distant_infectivity` | ‰（0..=1000） | 商队/难民远距传播强度（`× base_spread_prob`）；`Caravan` 通道 |
| `base_lethality_speed` | ‰/季（0..=1000） | 每 100 tick（1 季）一步：`pop −= (pop − target_pop/2) × base_lethality_speed/1000`；`80` = 8%/季；`medicine` 科技后 ×0.5 |
| `limit_ticks` | tick | 病程上限；到期 `PlagueRun` 进入 `Over`（`cured=false` 自然结束） |
| `immunity_ticks` | tick | 疫后免疫时长（与 `immune_plague` trait 对齐） |
| `icon` | 图标 id | `icon_plague_<id>` |

### 7.2 与 `SpreadDef`（20 §5.1）的对齐

`DiseaseDef.spread_ids` 引用的 `SpreadDef` 必须存在于 `rules/spread.ron`；本稿给出 7 条基础 `SpreadDef`（`id` 为 `[设计初值]`，与 20 §5.1 同字段，拟议 schema 见 §2.7；`triggers` 用拟议 `SpreadTrigger { Contact, Attack(String), Event(String) }`，`Event` 参数须在 `registry.events` 登记；`susceptibles` 用真实 `Condition`：`Not(Tag("immune_plague"))`）：

```ron
// rules/spread.ron（节选；7 条基础 SpreadDef，与 abilities_effects.sample.ron 的 spread_defs 逐条一致）
SpreadDef(id: "plague_contact", channel: Disease,
  carriers: [HasEffect("plagued")], susceptibles: [Tag("mammal"), Not(Tag("immune_plague"))],
  process: Contact, radius: 1, rate_per_tick: 0.0025,
  triggers: [Contact, Attack("bite")], resist_channel: Some(Poison), resist_reduces: true,
  on_infect: [ApplyEffect("plagued", 1.0, 600), Log("rule", "disease.infect")],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)

SpreadDef(id: "plague_air", channel: Disease,
  carriers: [Any([HasEffect("plagued"), HasEffect("coughing")])],
  susceptibles: [Tag("mammal"), Not(Tag("immune_plague"))],
  process: Air(radius: 2), radius: 2, rate_per_tick: 0.001,
  triggers: [Event("cough"), Contact], resist_channel: Some(Poison), resist_reduces: true,
  on_infect: [ApplyEffect("plagued", 1.0, 600), Log("rule", "disease.infect")],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)

SpreadDef(id: "plague_water", channel: Disease,
  carriers: [HasEffect("plagued")], susceptibles: [Not(Tag("undead"))],
  process: Water, radius: 1, rate_per_tick: 0.005,
  triggers: [Event("drink"), Contact], resist_channel: Some(Poison), resist_reduces: true,
  on_infect: [ApplyEffect("plagued", 1.0, 400), Log("rule", "disease.waterborne")],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)

SpreadDef(id: "plague_vector", channel: Disease,
  carriers: [HasEffect("carrier_plague")], susceptibles: [Tag("mammal"), Not(HasEffect("plagued"))],
  process: Event, radius: 1, rate_per_tick: 0.001,
  triggers: [Contact, Attack("bite")], resist_channel: Some(Poison), resist_reduces: true,
  on_infect: [ApplyEffect("plagued", 1.0, 600), Log("rule", "disease.vector")],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)

SpreadDef(id: "plague_caravan", channel: Disease,
  carriers: [HasEffect("plagued")], susceptibles: [Tag("pack_animal"), Not(Tag("immune_plague"))],
  process: Event, radius: 0, rate_per_tick: 0.0005,
  triggers: [Event("caravan_arrived")], resist_channel: None, resist_reduces: false,
  on_infect: [ApplyEffect("plagued", 0.15, 600), Log("rule", "disease.caravan")],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)

SpreadDef(id: "plague_soil", channel: Disease,
  carriers: [HasEffect("plagued")], susceptibles: [Not(Tag("undead"))],
  process: Soil, radius: 2, rate_per_tick: 0.0008,
  triggers: [Event("dig"), Event("forage")], resist_channel: Some(Poison), resist_reduces: true,
  on_infect: [ApplyEffect("plagued", 0.6, 600), Log("rule", "disease.soil")],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)

SpreadDef(id: "plague_food", channel: Disease,
  carriers: [HasEffect("plagued")], susceptibles: [Not(Tag("undead"))],
  process: Event, radius: 0, rate_per_tick: 0.0006,
  triggers: [Event("ate")], resist_channel: Some(Poison), resist_reduces: true,
  on_infect: [ApplyEffect("sickened", 1.0, 200), If(Chance(0.25), ApplyEffect("plagued", 0.25, 400), NoOp)],
  on_recover: [AddTrait("immune_plague")], max_infected: 400)
```

- 与 `rules.sample.ron` 对应：R-11（`plague_contact`）、R-39（`plague_vector`）、R-40（`plague_water`）、R-43（`plague_caravan`）语义一致；`plague_air`/`plague_soil`/`plague_food` 为本稿新增，供 `ash_lung`/`swamp_flux`/`corpse_rot` 使用。
- 全部 `SpreadDef.max_infected: 400`（20 §5.2 `[设计]`）；超限后不新增感染、记 `deferred`。
- `rate_per_tick` 仅统计口径（20 §5.1），实际按 `triggers` 事件掷骰；`triggers` 禁止每 tick 全量扫描。
- 拟议扩展：`SpreadTrigger::Attack(String)` 与 `SpreadDef` 类型尚未在 `wb_data` 落地（`wb_data::Trigger` 无 `Attack` 变体）→ 见 §2.7 待扩展清单；若 R0 选择扩展 `Trigger::Attack(String)`，则本块可直接改用 `wb_data::Trigger`。

### 7.3 12 条疾病全表

> `strain` 字段按 `PlagueStrain(id, name, lethality, infectivity, distant_infectivity, base_lethality_speed, limit_ticks, immunity_ticks, icon)` 顺序；`lethality/infectivity/distant_infectivity` 为 ‰；`base_lethality_speed` 为 ‰/季；`limit/immunity` 为 tick。`Vector(...)` 使用既有物种 `locust`/`bat`（原 `mosquito`/`fly`/`flea` 不存在于物种表，列入 §8.7 待新增物种）。

| id | 中文 | lethality | infectivity | distant | speed | limit_ticks | immunity_ticks | 传播途径 `channels` | 潜伏 | 症状链 `symptoms`（起始 tick→状态） | 源 |
|---|---|---:|---:|---:|---:|---:|---:|---|---:|---|---|
| `red_fever` | 赤热疫 | 500 | 400 | 200 | 80 | 4800 | 800 | Contact, Air(2), Caravan | 200 | 0→`plagued`(1.0), 400→`fever`(0.8), 1200→`weakened`(0.6) | 既有（21 §4.3） |
| `swamp_flux` | 沼热病 | 300 | 500 | 100 | 60 | 2400 | 600 | Water, Contact, Vector(`locust`) | 120 | 0→`poisoned`(1.0), 200→`sickened`(0.7), 600→`weakened`(0.5) | 新增 |
| `ash_lung` | 灰肺病 | 200 | 350 | 150 | 40 | 3600 | 1000 | Air(3), Soil | 160 | 0→`sickened`(0.9), 400→`coughing`(1.0), 1200→`exhausted`(0.6) | 新增 |
| `corpse_rot` | 腐尸瘟 | 450 | 300 | 80 | 70 | 2000 | 500 | Contact, Food, Vector(`bat`) | 80 | 0→`sickened`(1.0), 200→`nauseated`(0.8), 600→`fever`(0.7), 1000→`necrosis`(0.3) | 新增 |
| `blood_plague` | 血疫 | 600 | 450 | 250 | 90 | 3600 | 400 | Contact, Vector(`bat`) | 100 | 0→`plagued`(1.0), 200→`fever`(0.9), 600→`bleeding`(0.5), 1200→`wasting`(0.6) | 新增 |
| `lung_cough` | 咳喘疫 | 250 | 500 | 200 | 50 | 3000 | 900 | Air(2), Contact | 150 | 0→`coughing`(1.0), 300→`sickened`(0.6), 900→`wasting`(0.4) | 新增 |
| `marsh_ague` | 沼疟 | 150 | 300 | 60 | 35 | 2400 | 700 | Vector(`locust`), Water | 200 | 0→`fever`(0.9), 300→`chilled`(0.7), 900→`exhausted`(0.5) | 新增 |
| `rot_breath` | 腐息疫 | 350 | 250 | 100 | 55 | 2400 | 600 | Air(2), Contact | 120 | 0→`sickened`(0.8), 200→`nauseated`(0.8), 600→`wasting`(0.5) | 新增 |
| `wasting_fever` | 消渴热 | 400 | 200 | 50 | 60 | 3200 | 800 | Contact, Food | 240 | 0→`fever`(0.9), 400→`wasting`(0.8), 1200→`weakened`(0.6) | 新增 |
| `frost_ague` | 寒战疫 | 180 | 220 | 40 | 30 | 2000 | 600 | Air(2), Contact | 180 | 0→`chilled`(0.9), 300→`fever`(0.6), 800→`insomnia`(0.4) | 新增 |
| `wound_rot` | 伤疽 | 280 | 150 | 20 | 45 | 1600 | 500 | Contact, Vector(`bat`) | 60 | 0→`infected_wound`(1.0), 200→`fever`(0.7), 600→`necrosis`(0.4) | 新增 |
| `cough_plague` | 传疫咳 | 320 | 480 | 180 | 65 | 2800 | 700 | Air(3), Contact, Caravan | 140 | 0→`coughing`(1.0), 300→`fever`(0.8), 900→`sickened`(0.6), 1500→`wasting`(0.4) | 新增 |

> 计数：**12**（既有 1 条 `red_fever` 原值取自 21 §4.3 `PlagueStrain(id: "red_fever", name: "赤热疫", lethality: 500, infectivity: 400, distant_infectivity: 200, base_lethality_speed: 80, limit_ticks: 4800, immunity_ticks: 800, icon: "icon_plague_red_fever")`；新增 11 条为 `[设计初值]`）。所有 `limit_ticks` 与 `course_ticks` 相等、`lethality_permille == lethality`、`immunity_ticks == strain.immunity_ticks`；`symptoms` 引用的状态 id 全部在 §3 存在（`plagued/fever/weakened/poisoned/sickened/coughing/exhausted/nauseated/necrosis/bleeding/wasting/chilled/insomnia/infected_wound`）。

**传播途径 ↔ 通道枚举 ↔ 20 §5.1 `SpreadDef.process` 对照**：

| `channels` | 含义 | 对应 `SpreadDef.process` | 对应 `spread_ids` | 示例 |
|---|---|---|---|---|
| `Contact` | 接触/撕咬/同住 | `Contact` | `plague_contact` | 10/12 条（`ash_lung` 仅 Air+Soil、`marsh_ague` 仅 Vector+Water，无 Contact） |
| `Air(radius)` | 飞沫/空气，半径 2–3 格 | `Air(radius)` | `plague_air` | `red_fever`/`ash_lung`/`lung_cough`/`rot_breath`/`frost_ague`/`cough_plague` |
| `Water` | 水源/饮水 | `Water` | `plague_water` | `swamp_flux`/`marsh_ague` |
| `Soil` | 土壤/挖掘 | `Soil` | `plague_soil` | `ash_lung` |
| `Food` | 食物/腐肉 | `Event`（`Event("ate")`） | `plague_food` | `corpse_rot`/`wasting_fever` |
| `Vector(CreatureId)` | 群虫/翼手媒介（`locust`/`bat`） | `Event`（`Contact`/`Attack`） | `plague_vector` | `swamp_flux`/`corpse_rot`/`blood_plague`/`marsh_ague`/`wound_rot` |
| `Caravan` | 商队/难民远距 | `Event`（`Event("caravan_arrived")`） | `plague_caravan` | `red_fever`/`cough_plague` |

### 7.4 与 21 章 `PlagueRun` / 06 章 `DiseaseStat` 的运行态衔接（不改 owner）

- **聚落级（LOD0/1）**：21 章 `HAZARD` 系统持有 `PlagueRun { hazard_id, strain: u16, start_tick, phase, lethality, infectivity, distant_infectivity, limit_ticks }`；每 100 tick（1 季）一步：`pop −= (pop − target_pop/2) × base_lethality_speed/1000`（`target_pop = pop × (1 − lethality/1000)`）；`medicine` 科技后 `base_lethality_speed × 0.5`；`heal` 神力结束 `PlagueRun`（`cured=true`）；`limit_ticks` 到期自然结束。
- **个体级（LOD2/3）**：20 章规则按 `SpreadDef` 掷骰施加 `plagued`/症状状态；`plagued.duration_ticks = 600` 到期发 `Event("effect_expired")` → R-42 给 `immune_plague`（`immunity_ticks` 对齐 `DiseaseDef.immunity_ticks`；`AddTrait("immune_plague")` 的 trait 时长由 06 章 trait 表定义，建议 600–1000 tick）。
- **聚合**：06 章 `DiseaseStat { infected_permille, recovered_permille, strain }` 由 08 派生或 21 写入；L0/L1 具名个体在疫区按 `infected_q12` 抽签（草案 06 §最小模型）。
- **反制**：`potion_antidote`（早期）、`potion_fever`（退热）、`cleanser`/`spell_ward_plague`（个体清除）、`heal`（聚落级结束）、`medicine` 科技（致死速度 ×0.5）、`cemetery`（−10% 传播，08 表）、隔离（`Policy::Isolation`）。
- **预算**：单病种活跃感染 ≤ `max_infected` 400；活跃感染源集合按稳定 ID 排序；只扫活跃源，不每 tick 全图。

### 7.5 加载期校验（DI-V01…DI-V10）

| 编号 | 规则 |
|---|---|
| DI-V01 | `id` 唯一、正则合法、≤32 字符；`strain.id == id`；`icon_id == strain.icon == "icon_plague_"+id`；`loc` 若写出须 `== "disease."+id` |
| DI-V02 | `strain.lethality/infectivity/distant_infectivity ∈ [0,1000]`；`lethality_permille == strain.lethality`；`immunity_ticks == strain.immunity_ticks`；`course_ticks == strain.limit_ticks`（冗余字段一致性） |
| DI-V03 | `strain.limit_ticks > 0`、`≤ 9600`；`base_lethality_speed ∈ [0, 200]`（≤20%/季）；`incubation_ticks < course_ticks` |
| DI-V04 | `channels` 非空；`Air.radius ∈ [1, 4]`；`Vector(CreatureId)` 的物种必须存在且带 `Tag("vector")`（当前 `locust`/`bat` 待 content 侧补 `vector` 标签；`mosquito`/`fly`/`flea` 待新增，§8.7） |
| DI-V05 | `spread_ids` 非空且每个 id 存在于 `rules/spread.ron` 的 `SpreadDef` 且 `channel == Disease`；`spread_ids` 与 `channels` 一一对应（`Contact`↔`plague_contact`、`Air`↔`plague_air`、`Water`↔`plague_water`、`Soil`↔`plague_soil`、`Food`↔`plague_food`、`Vector`↔`plague_vector`、`Caravan`↔`plague_caravan`） |
| DI-V06 | `symptoms` 的起始 tick 严格递增且 `< course_ticks`；引用的状态 id 必须存在且 `category ∈ {Disease, Physical, Mental}`，或属于跨类白名单 `{chilled, bleeding, necrosis, exhausted, insomnia}`（O-AE-05 已裁决，与 §7.3 一致）；概率 ∈ (0, 1] |
| DI-V07 | `on_recover`/`on_death` 只含已登记 `Effect` 原子；`on_death` 不得含 `Spawn`/`Summon`/`SpawnCorpseVariant`（亡灵转化归 R-16 规则） |
| DI-V08 | 传播途径 `channels` 与 §7.3 对照表一致；`Caravan` 通道必须同时有 `distant_infectivity > 0` |
| DI-V09 | 12 条中至少 1 条 `lethality ≥ 500`（高危）、1 条 `lethality ≤ 200`（低危）、1 条 `Vector` 媒介病、1 条 `Water` 水源病（覆盖口径，warning） |
| DI-V10 | 每条疾病至少 1 个症状状态；`symptoms[0].0 == 0` 时首个症状必须为可识别的发病态：`plagued`/`sickened`/`coughing`/`fever`/`poisoned`/`chilled`（含 DI-V06 白名单） |

### 7.6 RON 示例（摘自 `data/abilities_effects.sample.ron`）

```ron
DiseaseDef(
  id: "red_fever", loc: "disease.red_fever",
  strain: PlagueStrain(
    id: "red_fever", name: "赤热疫",
    lethality: 500, infectivity: 400, distant_infectivity: 200,
    base_lethality_speed: 80, limit_ticks: 4800, immunity_ticks: 800,
    icon: "icon_plague_red_fever",
  ),
  channels: [Contact, Air(radius: 2), Caravan],
  incubation_ticks: 200, course_ticks: 4800,
  lethality_permille: 500, immunity_ticks: 800,
  symptoms: [(0, "plagued", 1.0), (400, "fever", 0.8), (1200, "weakened", 0.6)],
  spread_ids: ["plague_contact", "plague_air", "plague_caravan"],
  on_recover: [AddTrait("immune_plague")],
  on_death: [Log("disease", "disease.death.red_fever")],
  icon_id: "icon_plague_red_fever",
  tags: ["plague", "fever", "core"],
)
```
