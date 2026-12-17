# 专题 15 附录：战斗、健康、物品与建造 Schema 草案与核验记录

> 配套主报告：`synthesis/themes/15-combat-health-items-building.md`。本附录给出可直接落入《新世界盒》蓝图第 20/21 章及内容 crate 的 RON 原型草案、LOD 预算表、逐项目补充参数与锚点核验记录。所有 schema 均为 `[设计建议]`，字段名以最终 `wb_data` 实现为准；锚点均为回读 `repos/` 或报告后摘录。

## A. 原型 Schema 草案（RON）

### A.1 `DamageTypeDef`（伤害类型与分组）

```ron
DamageTypeDef(
  id: "cut",                         // 稳定字符串 ID；存档/事件/Mod 只用它
  group: "physical",                 // physical | elemental | biological | divine
  armor_channel: 2,                  // 0..7，对应 [i32; 8] 伤害通道
  immune_flags: ["CUT_IMMUNE"],      // 目标可携带的免疫标记（参考 CDDA damage_types immune_flags）
  sharp: true,                       // 被护甲减半后是否转为钝击（rim-rs Sharp→Blunt）
  causes_bleed: true,                // Post 阶段是否触发 Bleed（Goblin Camp 物理喷血）
  color: (200, 40, 40),
  loc_key: "damage.cut",
)
```

- 对照：`18-cataclysm-dda:data/json/damage_types.json`（20 种伤害类型 + `immune_flags`）；`14-space-station-14:Content.Shared/Damage/DamageSpecifier.cs:26`（`DamageDict` 以类型原型为键）；`06-rim-rs:crates/rimworld_sim/src/health.rs:1161`（Sharp→Blunt）。建议《新世界盒》先定 8 通道：`bash/pierce/cut/fire/ice/poison/magic/holy`（与 `research-content-creature-rules.md` §2.2 的 `armor` 8 通道一致），Mod 可加新类型但必须映射到 8 通道之一。

### A.2 `StatusEffectDef`（状态效果/伤势）

```ron
StatusEffectDef(
  id: "bleeding",
  category: Injury,                  // Injury | Disease | Buff | Debuff | Environment
  stacking: Stack { max_stacks: 5, refresh: false, duration_ticks: 600 },
  conflicts_with: [],                // 例如 ["frozen"] 与 ["on_fire"] 互斥
  suppressed_by: [],                 // 例如 "collapsed" 被 "flying" 抑制（KeeperRL 思路）
  resist_channel: Some("poison"),    // 对应 DamageTypeDef 通道；None = 不可抵抗
  contagion: None,                   // Some(Contagion { chance_q12, radius, via: ["bite","contact"] })
  on_apply:   [StatMod("health_regen", Add, -50)],
  tick_effect: [DamageOverTime("cut", Q12(0.02)), SpawnFilth("blood", Q12(0.01))],
  on_expire:  [StatMod("health_regen", Add, 50)],   // 必须与 on_apply 可逆配对（加载期校验）
  special_flag: None,                // 少量引擎特判：Rage/Panic/Flying/Frozen/Plague ...
  visual: (tint: (180, 0, 0), overlay: "bleed"),
  loc_key: "status.bleeding",
)
```

- 对照：`07-keeperrl:data_free/game_config/buffs.txt:1`（`startEffect/tickEffect/endEffect` + `stacks/efficiencyMultiplier`）；`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28`（`cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance`）；`06-rim-rs:crates/rimworld_sim/src/health.rs:571`（`capMods` 的 offset/post_factor/set_max 三态）；`research-content-creature-rules.md` §3.3（⑤ 状态效果）。**校验规则**：`on_apply` 的每个 `Add` 必须被 `on_expire` 的等量 `Add(-x)` 抵消；`Mul` 用 `1/m`；`special_flag` 枚举闭集。

### A.3 `ItemDef` / `EquipmentDef`（物品与装备）

```ron
ItemDef(
  id: "spear_copper",
  kind: Equipment,                   // Resource | Equipment | Consumable | Relic | Quest | Container
  tags: ["weapon", "polearm", "headed", "copper"],
  stackable: false,
  max_stack: 1,
  weight: Q12(2.5),
  volume: Q12(4.0),
  durability: Some(120),
  quality_range: (0, 5),             // 品质影响伤害/耐久（可选）
  decay: None,                       // Some(Decay { per_day_q12, needs_container })
  equipment: Some(EquipmentDef(
    slot: MainHand,
    requires: [ClassTag("fighter")],
    modifiers: [StatMod("attack", Add, 12), StatMod("reach", Add, 1)],
    attack: Some(AttackDef(
      id: "thrust", dmg: Dice(1, 8, 4), type: "pierce",
      cooldown_ticks: 12, accuracy_q12: 0.75, reach: 2, penetration: 2,
      effects: [ApplyEffect("bleeding", Q12(0.35), 180)],
    )),
    value: 35,                       // 自动分配价值分的基础（KeeperRL getItemValue）
  )),
  loc_key: "item.spear_copper",
)
```

- 对照：`07-keeperrl:minion_equipment.cpp:309`（价值分 = 所有 modifier + 武器主属性）；`08-dwarfcorp:DwarfCorp/World/Combat/Weapon.cs:14`（`AttackMode/伤害/射程/磨损`）；`01-ashfolk` `weapon {kind, material}` + `headedInputs`；`14-space-station-14` `ReagentPrototype` 的继承/字段风格。**约束**：实体物品只用于 Equipment/Consumable/Relic/Quest/Container 与掉落物；Resource 走聚落 `Stock` 账本，不逐件建 `Item`。

### A.4 `RecipeDef`（配方）

```ron
RecipeDef(
  id: "spear_copper",
  station: ["workshop", "forge"],
  inputs: [
    Ingredient(any_of: [("wood", 2), ("bone", 3)]),      // AND-of-OR（CDDA requirements 简化）
    Ingredient(any_of: [("copper_ingot", 1)]),
  ],
  tools: [TagReq("hammer")],          // 或 ToolReq(item_id, durability_cost)
  skill: Some(SkillReq("craft", level: 2)),
  time_ticks: 400,
  outputs: [("spear_copper", 1)],
  byproducts: [],
  batch: Some(BatchRule(Linear { offset: 0.25, max_batch: 5 })),   // 或 Logistic { rsize: 10, rscale: 0.4 }
  target_stock: Some(("spear_copper", "2 + 0.25 * population")),  // 可选：AI 目标库存（Ashfolk）
  loc_key: "recipe.spear_copper",
)
```

- 对照：`18-cataclysm-dda:src/recipe.cpp:166`（`batch_savings::apply` 线性/逻辑斯蒂公式）；`12-mindustry:core/src/mindustry/world/blocks/production/Consume.java:8-62`（`Consume` 组合 + 两级效率取最小）；`01-ashfolk:src/simulation/society/workshops.ts:45-70`（`isWanted` 目标库存）；`09-goblin-camp:Source/Entity/Item.cpp:469-538`（配方与建筑解耦）。**建议**：`target_stock` 表达式先只支持线性常量（避免在数据里引入表达式 VM），复杂规则用多个 `RecipeDef` 或 `BuildingDef.ai_hint`。

### A.5 `BuildingDef`（建筑/工地）

```ron
BuildingDef(
  id: "shelter",
  category: Dwelling,
  footprint: (w: 2, h: 2),            // 格；占用/整平/碰撞
  placement: Placement(
    max_slope_q12: 0.55,
    require_dry_path: true,
    gap_cells: 1,                     // 对应 Ashfolk BUILDING_GAP=3m（1 格=4m → 1 格）
    leveling: Some(Leveling { deepest_q12: 1.0 }),
  ),
  cost: [("wood", 12), ("clay", 4)],
  hp: 200,
  stages: [                           // 空数组 = 一次性完成（LOD1 远景）
    Stage(id: "foundation", work_ticks: 120, required_materials: 0.5),
    Stage(id: "frame",      work_ticks: 180, required_materials: 0.5),
    Stage(id: "roof",       work_ticks: 100, required_materials: 0.0),
  ],
  provides: [Housing(capacity: 4), Warmth(radius_cells: 1, bonus_q12: 0.6)],
  tech: Some("shelter"),
  upgrade_to: Some("house"),
  on_complete: [AddKnowledge(2)],     // Ashfolk BUILDING_LEARNING=2
  graph: None,                        // Some(ConstructionGraphId) 用于特殊建筑/船只/机器
  loc_key: "building.shelter",
)
```

- 对照：`01-ashfolk:src/simulation/society/construction.ts:36,114-153,236-264`（选址/整平/一次性扣费/完工效果）；`07-keeperrl:collective.cpp:1196-1250`（预扣/退款）；`06-rim-rs:crates/rimworld_sim/src/construct.rs:35-104`（蓝图/框架/在途）；`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`（状态图字段）；`19-citybound:cb_planning/src/construction/mod.rs:136`（一次一组动作）。

### A.6 `BodyPlanDef`（LOD3 部位树；LOD2 用固定四区段）

```ron
BodyPlanDef(
  id: "humanoid",
  parts: [
    Part(id: "torso", parent: None, coverage_abs: 40, hp: 60, core: true),
    Part(id: "head",  parent: Some("torso"), coverage_abs: 12, hp: 25, core: true),
    Part(id: "arm_l", parent: Some("torso"), coverage_abs: 10, hp: 25, core: false),
    Part(id: "arm_r", parent: Some("torso"), coverage_abs: 10, hp: 25, core: false),
    Part(id: "leg_l", parent: Some("torso"), coverage_abs: 14, hp: 30, core: false),
    Part(id: "leg_r", parent: Some("torso"), coverage_abs: 14, hp: 30, core: false),
  ],
  capacities: {
    "consciousness": [("head", 0.6), ("torso", 0.4)],
    "moving":        [("leg_l", 0.5), ("leg_r", 0.5)],
    "manipulation":  [("arm_l", 0.5), ("arm_r", 0.5)],
    "breathing":     [("torso", 1.0)],
    "sight":         [("head", 1.0)],
  },
  lethal_damage_per_scale: 150,
  downed_pain_threshold_q12: 0.8,
  awake_consciousness_min_q12: 0.3,
)
```

- 对照：`06-rim-rs:crates/rimworld_sim/src/health.rs:193,571,620-646`（部位/能力/死亡判定）；`18-cataclysm-dda:src/bodypart.h:198-397`（亚部位/连接/命中难度/命中效果）；`36-df-structures:df.unit.xml:1853`（位域状态）。**LOD2 简化**：不建 6 部位，用 `[i16; 4]`（头/躯干/四肢/要害）或直接标量 + `StatusEffect` 槽；LOD3 才挂 `BodyPlanDef`。

## B. LOD 预算表（持久模拟分区；[设计估算]，待 `wb_headless --bench` 校准）

> 分区与档位口径见主报告 §裁决前置 与 `synthesis/CONFLICT_ADJUDICATION.md` §C-03/§D-02（`SHARED_CONTEXT.md` §7 C-03）：`SimZone { Loaded, Settled, Periphery, Background }` 由逻辑规则判定、随存档保存；**镜头只影响渲染 LOD，不参与模拟档位判定**；回放/联机锁定同一档位。

| 层级（域内子档） | 持久模拟分区（入档） | 代表对象 | 数量预算（1024² 世界） | 每实体状态 | 更新频率 | 战斗/健康成本上限 |
|---|---|---|---|---|---|---|
| LOD0 | `Background` | 王国/聚落/军团账本 | 王国 20–60、聚落 200–2,000、军团 50–500 | `Stock` + 人口/士气/疾病统计 | 每日/每季/每年 | 年度战争分数 O(1)/国；瘟疫每季 O(#聚落) |
| LOD1 | `Periphery` | 军团/营/群代理 | 军团 50–500（每团 50–2,000 兵） | 兵种构成、兵力、士气、装备等级、位置/目标 | 每 `round_ticks`（60–600 tick）或每 tick | 每回合 ≤2 ms；每 tick 营级 ≤0.2 ms |
| LOD2 | `Settled` / `Loaded` | 普通个体（士兵/居民/动物） | 200–2,500（与 `research-content-creature-rules.md` 一致） | 位置/血量/4 区段/需求 5 项/4–6 状态槽/装备槽 | 每 1–2 tick（战斗）/60–150 tick（需求/健康） | 近战 ≤1 ms/tick；弹道 ≤0.5 ms/tick；单实体 ≤20 µs |
| LOD3 | `Loaded` + 持久标记（`FocusMark`/英雄标记） | 英雄/首领/巨兽/被选中/被编队/重点标记个体 | 8–24（`Loaded` 分区内） | 完整部位树（6–8）+ Hediff 列表 + 记忆/意图 | 每 tick | 单实体 ≤200 µs；单独配额 |

守恒闸门：
- LOD1→LOD2 物化：`Σ units == regiment.count`；`unit.equipment_tier == regiment.equipment_tier`；`Σ unit.hp ≈ regiment.hp_pool`（允许 ±1 舍入误差）。
- LOD2→LOD1 合并：`count' = alive`；`hp_pool' = Σ hp`；`morale' = clamp(morale + k*(avg_hp_ratio - 0.5), 0, 1)`；阵亡写 `EventLog(rule_id, cause)`。
- 任何不守恒 → `debug_assert!` + 事件日志告警，绝不静默。

## C. 逐项目补充参数与反例摘录

### C.1 14-space-station-14
- 伤害：`DamageSpecifier` 用 `Dictionary<ProtoId, FixedPoint2>`；`ApplyModifierSet` 先减后乘、负值保留；`HealDistributed` 按现有伤害权重分摊，`HealEvenly` 均摊；`MobThresholdsComponent.Thresholds` 是 `SortedDictionary<FixedPoint2, MobState>`。
- 身体：`BodyComponent` 持有 `body_organs` 容器；`OrganComponent.Body` 指回；`BodySystem` 维护四个事件（`OrganInsertedInto/RemovedFrom`、`OrganGotInserted/Removed`）并 `RelayEvent` 中继（`ApplyMetabolicMultiplierEvent/TryVomitEvent/BeingGibbedEvent/MobStateChangedEvent/BlindnessChangedEvent`）。
- 血液：`UpdateInterval=3s`，`BleedAmount` 0–10，`BleedReductionAmount=0.33`，`BloodlossThreshold=0.9`，`BloodRefreshAmount=1.0`；受伤即出血，暴击概率 `clamp(total/25,0,1)`，随机种子含受击者与攻击者。
- 呼吸：`BreathVolume=0.5L`、`UpdateInterval=2s`、`Saturation` 5、`SuffocationCycleThreshold=3`；窒息伤害 `ignoreResistances:true`。
- 气压：`BarotraumaComponent` `MaxDamage=200`、`ProtectionSlots=["head","outerClothing"]`、压力 ≤20 kPa 触发。
- 代谢：`UpdateInterval=1s`、`MaxReagentsProcessable=3`、`MetabolismRate=0.5`、`PredictedRandom(tick, organ, owner).Shuffle`。
- 化学：`FullyReactSolution` 最多 20 轮、每轮只执行排序后第一个可发生反应；`ConserveEnergy` 时 `Temperature = energy / GetHeatCapacity()`；`Solution` 热容每 15 次增量强制重算。
- 建造：`ConstructionGraph` 节点/边/条件/步骤；初始建造不检查条件、不执行 tool 步骤。
- 反例：每瓦片 `new GasMixture` 占 LINDA 约 1/5 耗时；`PowerNetSystem` 全量查询 TODO；`PauseUpdating` 单 bool；无手术系统。

### C.2 18-cataclysm-dda
- 体温：基准 19℃（醒）/31℃（睡）；修正含饥饿 `4*min(met_rate,1)-4`、困倦、日光 ≤+3、BMI、风寒/水温；`1-exp(-0.002)` 收敛；档位 28/31/34/37/40/43/46℃；`update_frostbite` 从 `:812` 起；保留 `adjusted_temp /= 5` 与 `bugged_windchill` 兼容。
- 湿润：30 分钟平均；蒸发每回合约 -0.008℃。
- 需求/疾病：`update_needs` 每 5 分钟；`disease_rarity=2^(lifestyle/50)+2+env_resist^0.3`；约每年 3 次感冒/流感；潜伏 18–36 h；流感 3–10 天、感冒 1–14 天；`update_health` 每日累计、7 日均值 lifestyle。
- 物品/载具：`item` 静态类型指针 + `item_contents` + `craft_data_` + 能量/温度/腐烂/种子；`item_pocket` 体积/重量/水密/气密/刚性/密封；`item_location` 5 种类型 + `shared_ptr<impl>`；`active_item_cache` 按 `processing_speed` 分桶，每回合取 `ceil(size/speed)` 条轮转。
- 载具：`vehicle::slowdown` 空气阻力 `coeff_air_drag * mps²`、水阻、滚阻 `coeff_rolling_drag * (rolling_constant_to_variable + mps)`、打滑 ×(1+24|sin Δdir|)、按质量折算。
- 反例：`player_activity` 旧字段与 `activity_actor` 双轨；全局 `weather_precise` 临时覆盖；`scent_map` 无风且停更；寻路包围盒过小被作者自嘲。

### C.3 07-keeperrl
- 战斗：`MonsterAI::makeMove` 对所有 behaviour 的 `getMove()` 值乘 `weights[i]`，权重降序支配剪枝；`Fighter::getMove` 见主报告 §7；`chaseFreeze` 20 tick；`shouldAIChase` 5 倍攻击差阈值；阵型 `MELEE/HEALER/RANGED`。
- 效果：`LastingEffect` 61 枚举 + `mutuallyExclusive` 四对 + `getSuppressor`；`BuffInfo` 22 字段 / `buffs.txt` 76 顶层定义；`Effect` 107 变体 + `shouldAIApply`（+1/-1/0）。
- 属性：21 个 `AttrType`；`getRawAttr` 对 DEFENSE 取全经验最大；`getAttrBonus = killTitles + item modifiers + LastingEffects`；最终 `max(0, raw+bonus)`。
- 装备：`getItemValue` = 所有 modifier 之和 + 武器主属性；`updateOwners` 每 40 tick；`autoAssign` 频率按人口 <10→5、<50→10、否则 40。
- 工坊：`prodMult=0.15`；`workNeeded = amount × getWorkNeeded(type)`；效率受 8 邻域 `speedBoost`、`skill*0.02`、`luxury`、`lighting`、Buff 影响。
- 建造：任务创建预扣成本、取消 `returnResource`；`takeResource` 不足 `FATAL`；`destroy` 6 动作；拆墙寻路成本 `1 + strength/10`。
- 反例：`effect.cpp` 2,999 行 god file；`chaseFreeze` 不清空；每 tick 61 种 LastingEffect 空循环；`takeResource` 崩溃；`check_serial.sh` 只比字段名集合；`testTimeQueue` 被注释。

### C.4 08-dwarfcorp
- 需求阈值：Hunger 95/15、Energy 99/15、Happiness 49/20、Health 0.8/0.15、Boredom 20/15（最大 35）。
- 心情：`Happiness = 50 + ΣThought.HappinessModifier`，按 Description 去重、带过期；负面想法如同事死亡 -25。
- 战斗：`Attack.DoDamage` 按 11 种 `DamageType` 分发；`Weapon.AttackMode = Melee/Ranged/Area/Dogfight`；`AttackAct` 靠近→等冷却→`Perform`；`EnemySensor` 5 s 扫描 + 关系 <-0.5 敌对 + LOS；`FightOrFlight` 按健康/士气/装备选打或逃。
- 健康：`Health.HitPoints` 低于 0 死亡；`Disease.HealType = Time/Food/Sleep`。
- 反例：`HoursUnhappyBeforeQuitting=4.0` 对比 `TotalMinutes`（实际 4 分钟离职）；`BoredomIncrease/EnergyDecrease` 负号反直觉且 `AutoResetFloat` 与字段初值不一致；`StatAdjustment.operator+` 写错字段；`SatisfyTirednessTask` 查 Hunger；`FleeEntityTask` 的 `Name="Kill Entity: ..."` 与杀敌任务撞名；`CreatureAI.Chat:787` 三元写反。

### C.5 13-widelands
- 战斗：`SoldierDescr` 四维（health/attack/defense/evade）带 `max_level/base/maximum/increase`；`Battle::calculate_round` 见 P2；所有随机 `game.logic_rand()`；伤害动画结束统一应用。
- 领土：`Player::Field.military_influence`；建筑内第一个士兵进入时向 `conquer` 半径加影响、最后一个离开减；归属由影响值决定。
- 建造：`ConstructionSite::get_building_work` 每步 `kConstructionsiteStepTime=30000 ms`；工人从旗上取材料；`work_steps_`。
- 生产：`ProductionProgram` 解析 `consume=/produce=/callworker=/return=` 为 C++ `Action`；`working_positions_` 槽位；`needs_ware_or_worker` 判断；`StockPolicy{kNormal,kPrefer,kDontStock,kRemove}`。
- 物流：`Request/Supply/Transfer` + 优先级 `weighting × max(1,等待) × max(1,30000-cost)`；合并即时、分裂延迟 200 ms 后 `balance`；`Request` 18 s 黑名单。
- 反例：`kObjects` 粗锁过宽；自动保存触发受 fps/机器速度影响；经济/寻路在逻辑线程且写同步流，另开线程会破坏确定性。

### C.6 06-rim-rs
- 分频：出血/温度伤 60、需求/心情/营养不良 150、comp 200、腐坏 250、愈合 600、房间温度均衡 120（偏移 7）、门温度 375/34。
- 健康：`Health { hediffs, downed, dead }`；部位 `parent/coverage_abs/depth/groups/hit_points`；`part_health`、`part_efficiency`、`limb_efficiency`；`Consciousness` 疼痛惩罚 `lerp_double(0.1,1.0,0.0,0.4,pain)`（≥0.01 才扣）；`Moving` 可用肢体比例 <0.4999 直接 0；`should_be_dead` 总伤 ≥150×health_scale。
- 护甲：`r=max(rating-penetration,0)`；`roll<r*0.5` 零伤；`roll<r` 半伤且 Sharp→Blunt；外层每层先掷掉 `dmg*0.25`（服装耐久不建模）。
- 温度伤：安全区 `comfy±10`；低温每 60 tick `max(|Δ|×6.45e-5, 0.00075)`；高温折线见主报告；恢复 `severity -= clamp(severity*0.027, 0.0015, 0.015)`；低温 >0.37 且气温 <0℃ 时 `0.025×severity` 概率冻伤。
- 近战：`melee_verbs` = tools × capacities × maneuvers；`damage_amount = power × group_efficiency × MeleeDamageFactor`；`cooldown_seconds = cooldown × MeleeCooldownFactor`；`group_efficiency` 下限 0.4。
- 远程：`weapon_hit_factor` 距离段 3/12/25/40；`hit_report` 综合精度/体型/掩体/黑暗/天气；`decide_shot` 返回 Hit/Wild/Cover；`impact_something` 倒地且距离² ≥20.25 时 50% 未命中；拦截概率 `0.5×clamp(bodySize,0.1,2.0)`。
- 反例：`try_issue_job` 全量过滤物品、每候选 A*；`pawn(id)`/预留表线性扫描；`DefId` 序列化为表下标；`serde(default)` 当迁移；`rng.chance(0.04)` 无意义抽签；`IMPASSABLE=10000`、octile 系数 `0.58579004` 等魔数。

### C.7 01-ashfolk
- 需求：`NEED_SECONDS=240`；成人 0.95/儿童 0.75；`STARVING=0.95`；每日掉血 0.9（饿）/0.8（冻）/回血 0.5；火伤 `0.12×(0.5+强度)/s`；睡眠回精力 +2.8/天、清醒 -1/天；`YEARS_PER_DAY=1`；平均寿命 38–60 天。
- 建筑：`PLANNERS` 顺序；`PLANNING_SECONDS=3`；`PLANS_TO_SAVE_FOR=3`；`LONGEST_STALL_DAYS=2.5`；`PLACEMENT_ATTEMPTS=36`；`BUILDING_GAP=3m`；`CLEARING=4m`；`DEEPEST_LEVELING`；`BUILDING_LEARNING=2`；`MAXIMUM_FIELDS=12`；`FIRST_FIELDS=2`。
- 制作：`CRAFT_ORDER = [tools,pottery,copper,bronze,iron,spears,bows,arrows]`；目标库存：陶器 12、金属 10、箭 36、长矛 `2+0.25×人口`、弓 `1+0.2×人口`。
- 库存：19 种资源；仓库基础容量 40；`storehouse/granary` 腐烂系数 ×0.35/0.4；`pottery` 每 10 件向 0.75 拉近；超容量 ×4。
- 袭击：`urgency` 公式与日概率 `1-exp(-2.2×urgency×规则×days)`；可袭击条件（双方人口 ≥8/≥9、粮够、季节 <2.5、距离 <1600m 等）；阶段“整队/进军/劫掠/焚屋/撤退”。
- 反例：工作共享全族库存、无个体偏好；同时大量同类工作可能重复选同一区域（靠冷却与 `claimedPlants` 缓解）。

### C.8 09-goblin-camp
- 需求阈值：口渴/饥饿/疲劳 15,000/36,000/18,000 tick；`hunger>48000` 打断当前任务并优先找 `Prepared food`→`Food`，找不到甚至同类相食。
- 伤害：`Random(99) < DODGE` 闪避；1/10 磨损武器；力量≥体型且（钝击或 1/4）击飞（速度 25–44）；`resistance=(100-effectiveResistances[res])/100` 缩放骰子伤害；喷血量 `75+damage*20`；1/10 Gib；钝击 ≥1/3 最大生命且 1/10 `CRACKEDSKULL`；火点燃。
- 建筑伤害：斩 0.5/刺 0.25/毒 0.1/其余 1.0；耐久 ≤0 非火伤害 `Explode`（材料抛散）否则 `BurnToTheGround`。
- 状态效果：`cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance`；`PANIC` 传染 75%；`COLLYWOBBLES/DROOPS/RATTLES/CHILLS` 传染 50%、3 个月、力量/移速 ×0.5/0.75。
- 小队：`Squad{members,orders,targetCoordinates,targetEntities,orderIndex,weapon,armor}`；`GetOrder` 轮转；`GetSquadJob` 自动补装（远程补箭袋+20 弹药）；GUARD 找 `RANGEDADVANTAGE` 高地。
- 反例：`NPC::Damage:2409` 运算符优先级；`Entity::uid` 不回收；每格两个 `std::set`；每 tick 线性遍历堆积区；按需新建线程寻路；`Camp::Update` 疾病修正整数除法/负数平方。

### C.9 其他项目要点
- `10-project-porcupine`：`AtmosphereComponent` 气体字典 + `TotalGas` + `ThermalEnergy`；`TemperatureDiffusion` 房间对稀疏矩阵 `k·ΔT·√P1·√P2·dt`；`Grid.Tick` 集总；`Workshop` 输入槽→时间→输出槽；`InventoryClaim` 120 s TTL；`NeedState` 死分支、`Parameter.ToJson` 只写首键、`Character.ToJSon` 写错字段、每瓦片 GameObject。
- `11-porcupine-fork`：`UtilityGrid.Tick` 每秒；`BuildableComponent` + `[BuildableComponentName]` + JSON 组件；`OrderAction→Job(RequestedItems+DeliveredItems)`；`HealthSystem` 与需求/战斗无接线。
- `12-mindustry`：`Consume` 组合 + 两级效率取最小 + `edelta()`；`BuildingComp.updateConsumption`；`PowerGraph`；`Schematic` 蓝图复用；revision JSON 迁移；`BuildingComp.writeBase/readBase` legacy。
- `19-citybound`：`Gesture→Plan→PlanResult→[Destruct,Morph,Construct]`；`Construction` 一次一组；`PrototypeID` 内容哈希；程序化建筑 YAML 规则；单线程 Actor。
- `24-alien`：能量四账 usable/raw/reserved/Depot + 外部池；攻击颜色矩阵 `attackerFoodChainColorMatrix[a][p]`；Defender `powf(strength+1,n)`；Digestor `(1-conductivity)×maxRawEnergyConversion×6`；无种子随机反例。
- `25-fantasy-map-generator`：军团 `EQUIPMENT=0.365`、`UPKEEP_COST=20`、`FRONT_DEPTH=2`、`RESERVE=0.3`；战斗 8 s tick/6 tick 回合、17 战术、骰子 `1+(die-3.5)*fortune`、排练 ≤360 tick、1.5 s 规划、100 ms/回合；性能自述 331 ms/64 ms/51 ms。
- `33-zhulu-rebuild`：`WarScoreRules` `CityWeight=15/CapitalSwing=20/AnnualTimePenalty=-1`；`WarGateway` 白名单；全面战争五重门槛；`DeterministicRandom` FNV-1a + 年份 + 盐；`ModifierPipeline (base+ΣAdd)×ΠMult`；快照 v5 分区/`world_id`/原子写/3 代备份。
- `36-df-structures`：`body_part_status` 位域；`unit_attribute` 1000/2000；`focus_level` 0..400、未满足 -999；`personality_moodst` + 170 项 `emotion_type`；短期 8 + 长期 8 + 核心记忆；`world_yearly_schedulest[336]`；`army_nemesisst` 轻量军队成员。
- `15-ss14-docs`：`ConstructionGraph` 节点/边/条件/步骤；`Destructible.thresholds`（`DamageTrigger` + `SpawnEntitiesBehavior/DoActsBehavior`）；`DeviceNetworkPacketEvent(netId,address?,frequency,senderAddress,sender,NetworkPayload data)`；`Node/NodeContainer/INodeGroup`。
- `32-worldbox-mcp`：`MapBox.instance` 单例、`WorldTile[,] tiles_map`、`Actor.current_tile` + tile `_units` 双向引用；`AssetLibrary<T>` 模板 + `CoreSystemManager` 活体双层；`updateStats()` 刷新属性/装备；`updateSimulation(float pElapsed)` 主循环；`query_actors` 全表线性扫描（默认 limit 500）反例。

## D. 锚点核验记录（回读 `repos/` 的关键行）

以下为本次直接回读 `repos/<project_id>/` 并用脚本核对存在的锚点（节选；主报告 §证据锚点汇总 65 条同批核验）：

| 锚点 | 回读结果（行内容/符号） |
|---|---|
| `14-space-station-14:Content.Shared/Damage/DamageSpecifier.cs:26` | `[DataField("types")]`（`DamageDict` 字段） |
| `14-space-station-14:Content.Shared/Damage/DamageSpecifier.cs:126` | `public static DamageSpecifier ApplyModifierSet(...)` |
| `14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251` | `[ByRefEvent]`（`BeforeDamageChangedEvent`） |
| `14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.API.cs:177` | `public DamageSpecifier HealEvenly(...)` |
| `14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17` | `public float BreathVolume = ...` |
| `14-space-station-14:Content.Shared/Body/Components/BloodstreamComponent.cs:23` | `public const string DefaultBloodSolutionName = "bloodstream";` |
| `14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28` | `public FixedPoint2 Volume { get; set; }` |
| `14-space-station-14:Content.Server/Atmos/Components/BarotraumaComponent.cs:12` | `public sealed partial class BarotraumaComponent : Component` |
| `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` | `private void UpdateProcessing(float frameTime)` |
| `18-cataclysm-dda:src/character_body.cpp:418` | `void Character::update_bodytemp()` |
| `18-cataclysm-dda:src/weather.h:32` | `constexpr units::temperature BODYTEMP_FREEZING = 28_C;` |
| `18-cataclysm-dda:src/bodypart.h:54` | `enum body_part : int {` |
| `18-cataclysm-dda:src/bodypart.h:198` | `struct body_part_type {` |
| `18-cataclysm-dda:src/character_health.cpp:1849` | `void Character::get_sick( bool is_flu )` |
| `18-cataclysm-dda:src/character_health.cpp:1422` | `void Character::update_needs( int rate_multiplier )` |
| `18-cataclysm-dda:src/recipe.cpp:166` | `double batch_savings::apply( double time, int batch_size ) const` |
| `18-cataclysm-dda:src/active_item_cache.h:53` | `class active_item_cache` |
| `18-cataclysm-dda:src/vehicle_move.cpp:121` | `int vehicle::slowdown( map &here, int at_velocity ) const` |
| `18-cataclysm-dda:src/item_pocket.h:37` | `class item_pocket` |
| `07-keeperrl:monster_ai.cpp:1224` | `void MonsterAI::makeMove() {` |
| `07-keeperrl:monster_ai.cpp:384` | `MoveInfo getMove(bool chase) {` |
| `07-keeperrl:data_free/game_config/buffs.txt:1` | `"SUPER_BONUS" {` |
| `07-keeperrl:minion_equipment.cpp:309` | `int MinionEquipment::getItemValue(...)` |
| `07-keeperrl:lasting_effect.h:7` | `LastingEffect,` |
| `08-dwarfcorp:DwarfCorp/Components/AI/CreatureStats-Status.cs:12` | `public Status Hunger = new Status` |
| `08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:65` | `Creature.Stats.Happiness.CurrentValue = 50.0f;` |
| `08-dwarfcorp:DwarfCorp/World/Combat/Attack.cs:98` | `public void DoDamage(Creature performer, GameComponent other, float bonus)` |
| `08-dwarfcorp:DwarfCorp/World/Combat/Weapon.cs:14` | `public class Weapon` |
| `08-dwarfcorp:DwarfCorp/Components/AI/Health.cs:10` | `public class Health : GameComponent` |
| `13-widelands:src/logic/map_objects/tribes/battle.cc:295` | `void Battle::calculate_round(Game& game) {` |
| `13-widelands:src/logic/map_objects/tribes/soldier.h:65` | `class SoldierDescr : public WorkerDescr {` |
| `13-widelands:src/logic/map_objects/tribes/soldier.cc:372` | `void Soldier::set_health_level(const uint32_t health) {` |
| `13-widelands:src/logic/map_objects/tribes/constructionsite.cc:602` | `bool ConstructionSite::get_building_work(...)` |
| `06-rim-rs:crates/rimworld_sim/src/health.rs:773` | `pub fn apply_damage(` |
| `06-rim-rs:crates/rimworld_sim/src/health.rs:1161` | `fn apply_armor(` |
| `06-rim-rs:crates/rimworld_sim/src/health.rs:571` | `pub fn capacity(&self, cap: &str) -> f32 {` |
| `06-rim-rs:crates/rimworld_sim/src/health.rs:193` | `pub fn part_health(&self, part: usize) -> f32 {` |
| `06-rim-rs:crates/rimworld_sim/src/combat.rs:167` | `pub fn dodge_chance(` |
| `06-rim-rs:crates/rimworld_sim/src/ranged.rs:105` | `} else if d <= 12.0 {`（`weapon_hit_factor` 距离段） |
| `06-rim-rs:crates/rimworld_sim/src/sim/combat.rs:177` | `// ChooseMeleeVerb: the terrain-tool roll, then the weighted pick.` |
| `01-ashfolk:src/simulation/society/needs.ts:22` | `export function updateNeeds(tick: PersonTick, days: number): DeathCause or null {` |
| `01-ashfolk:src/simulation/society/decisions.ts:135` | `function reactToDanger(tick: PersonTick): void {` |
| `01-ashfolk:src/simulation/society/construction.ts:36` | `export function planConstruction(tribe: Tribe, context: SocietyContext): void {` |
| `09-goblin-camp:Source/Entity/NPC.cpp:2260` | `void NPC::Hit(std::weak_ptr<Entity> target, bool careful)` |
| `09-goblin-camp:Source/Entity/NPC.cpp:2363` | `void NPC::Damage(Attack* attack, std::weak_ptr<NPC> aggr)` |
| `09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28` | `StatusEffect::StatusEffect(StatusEffectType typeval, int g, TCODColor col) :` |
| `10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:78` | `public void SetGas(string gasName, float value)` |
| `10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228` | `private void UpdateTemperature(float deltaTime)` |
| `10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162` | `public void Tick()` |
| `11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162` | `public void Tick()` |
| `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950` | `public void updateConsumption(){` |
| `25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3` | `export const TICK_SECONDS = 8;` |
| `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11` | `public static class WarScoreRules` |
| `36-df-structures:df.unit.xml:1853` | `<bitfield-type type-name='body_part_status' ...>` |
| `36-df-structures:df.personality.xml:1411` | `<int32_t name="focus_level" ... comment='goes to 400 when unit satisfies need'/>` |
| `36-df-structures:df.creaturebody.xml:2` | `<struct-type type-name='unit_attribute' ...>` |
| `24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:105` | `auto color = calcMod(object->color, MAX_COLORS);` |
| `15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23` | `## The construction graph` |
| `19-citybound:cb_planning/src/construction/mod.rs:136` | `impl<PK: PrototypeKind> Temporal for Construction<PK> {` |
| `32-worldbox-mcp:docs/game-api-notes.md:15` | `## World singleton` |
| `02-gaia-maker:src/planet/tile_event.rs:162` | `let biomass = tile.biomass;` |

## E. 待补与后续核验清单

1. **Goblin Camp `NPC::Damage:2409`**：运算符优先级疑似 bug，需在真实构建/单测中复现并确认 PIERCE 的 Gib 概率。
2. **DwarfCorp 单位错配**：`HoursUnhappyBeforeQuitting`（`DwarfAI.cs:466-467`）与 `AutoResetFloat` 不一致是否在运行时触发，需实测；`SatisfyTirednessTask` 查 Hunger 的后果。
3. **rim-rs 温度伤/疼痛/出血**：`health.rs:335-420,1008-1085,1189-1344` 的数值为报告精读段引用，未逐行回读全部系数；如需精确移植需回读源码。
4. **KeeperRL 工坊/建造**：`workshops.cpp`、`collective.cpp` 的 `prodMult`/`speedBoost` 等来自深挖报告，未逐行回读；`takeResource` 的 `FATAL` 行为需确认。
5. **SS14 医疗**：确认目标快照/分支是否已合入手术系统；若无，自研医疗步骤需自建。
6. **FMG 战斗**：`general.ts`/`battlefield.ts` 未逐行核对；17 种战术/排练预算/性能数字来自官方文档与报告，属自述。
7. **《新世界盒》预算**：战斗 1 ms / 弹道 0.5 ms / 战役 2 ms 为 `[设计建议]`，需 `wb_headless --bench` 实测；世界规模（512²/1024²/2048²）与 1 游戏日对应 tick 数待主进程在 `SHARED_CONTEXT.md` Q6 锁定。
