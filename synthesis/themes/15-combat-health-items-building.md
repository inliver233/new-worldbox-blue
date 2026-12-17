# 专题 15：战斗、健康、物品、制造与建造系统

> 专题定位：从 43 份项目调研中提炼“生物/角色如何受伤、死亡、穿戴、搬运、制造与建造”的可复用机制与性能纪律，并给出《新世界盒》的简化/分层路线 | 核心相关项目：14-space-station-14、18-cataclysm-dda、07-keeperrl、08-dwarfcorp、13-widelands、06-rim-rs、01-ashfolk、32-worldbox-mcp、10-project-porcupine、09-goblin-camp、16-veloren、33-zhulu-rebuild、25-fantasy-map-generator、15-ss14-docs、36-df-structures、24-alien、12-mindustry、19-citybound、11-porcupine-fork | 置信度：高（机制与锚点）；中（WorldBox 内部模型，仅第三方反射笔记）

## 一句话结论

《新世界盒》应采用“LOD 分层健康 + 四段伤害管线 + 个体/军团双轨战斗 + 资源账本与实体物品双轨 + 数据化配方与建造状态机”，把器官/部位级精度只留给近景与英雄，把大规模战争交给确定性军团结算。

## 执行摘要（≤600 字）

**共识**：① 伤害应把“造成”（抗性/护甲/可拦截）与“意味着”（出血、疼痛、死亡、仇恨、事件史）分开，SS14 的 `BeforeDamageChanged → DamageModify → DamageDealt → Changed` 四段管线是最完整范式（`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`）；② 健康不是单一血条：rim-rs 的部位树 + 覆盖率 + 能力聚合 + 过杀保护、CDDA 的 12 部位 + 体温/湿润/疾病、DF 的 `body_part_status` 位域证明“部位 + 状态效果（StatusEffect）”比纯 HP 更有叙事密度（`06-rim-rs:crates/rimworld_sim/src/health.rs:773`、`18-cataclysm-dda:src/bodypart.h:54`、`36-df-structures:df.unit.xml:1853`）；③ 需求与生理必须快慢分层：CDDA 逐回合一阶收敛体温、5 分钟需求、日级健康均值（`18-cataclysm-dda:src/character_body.cpp:418`），rim-rs 用 60/150/200/250/600 刻哈希错峰（`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`）；④ 物品与建造应数据驱动、加载期校验、稳定 ID、预留先行（`14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28`、`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`、`09-goblin-camp:Source/Entity/NPC.cpp:2260`）。

**最大分歧**：健康/战斗粒度（单血条 vs 部位/器官；个体实时逐刻 vs 回合/军团结算）与物品粒度（资源计数 vs 实体物品+递归容器）。**裁决**：按持久模拟状态分区（`Loaded/Settled/Periphery/Background`，逻辑规则判定并随存档保存，非镜头；C-03/D-02）映射 LOD 子档——LOD0/1 用聚落/军团统计量与单标量健康；LOD2 普通个体（Settled/Loaded 分区）用 4 区段身体 + 标量健康 + 4–6 个状态效果槽；LOD3 英雄/首领/被选中/被编队/重点标记者才启用部位级伤口与医疗；物品用“聚落资源账本 + 少量实体物品（装备/掉落/神器）”双轨，不做递归容器；建造用“资源账本即时扣费（远景）+ 3–4 阶段工地（近景/玩家指令）”。

**首要行动**：先写 `DamageEvent` 定点管线与 `StatusEffectDef`/`ItemDef`/`RecipeDef`/`BuildingDef` 四张 RON 原型表及校验器；再实现 LOD1 军团结算与 LOD2 个体近战的守恒闸门；最后补电力/载具等可选子系统（P2）。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 14-space-station-14 | 伤害管线、身体=容器、血液/呼吸/气压伤、化学溶液、建造图、设备/节点网络 | 强 | `Content.Shared/Damage/DamageSpecifier.cs:26`、`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`、`Content.Server/Body/Components/RespiratorComponent.cs:17`、`Content.Shared/Body/Components/BloodstreamComponent.cs:23`、`Content.Shared/Chemistry/Components/Solution.cs:28`、`Content.Server/Atmos/Components/BarotraumaComponent.cs:12`、`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` | 四段伤害事件 + 器官实体 + 定点溶液 + 建造状态图；医疗在本快照只有扫描/低温舱/除颤，无手术步骤系统 |
| 18-cataclysm-dda | 12 部位、体温/湿润、需求与疾病、配方批量折扣、物品/口袋递归、载具阻力、活动物品分桶 | 强 | `src/character_body.cpp:418`、`src/weather.h:32`、`src/bodypart.h:54`、`src/bodypart.h:198`、`src/character_health.cpp:1849`、`src/recipe.cpp:166`、`src/active_item_cache.h:53`、`src/vehicle_move.cpp:121`、`src/item_pocket.h:37` | 快变量逐回合指数收敛、慢变量按分钟/日批处理；容器递归表达力强但复杂度高；活动物品按处理速度分桶轮转 |
| 07-keeperrl | 效用行为栈与 Fighter 决策树、阵型、装备自动分配、属性/Buff/LastingEffect、工坊、预扣资源 | 强 | `monster_ai.cpp:1224`、`monster_ai.cpp:384`、`data_free/game_config/buffs.txt:1`、`minion_equipment.cpp:309`、`lasting_effect.h:7` | 战斗是“评分 + 权重剪枝”而非规划器；61 种硬编码效果与 76 个数据 Buff 双轨并存；建造任务创建即预扣成本、取消退回 |
| 08-dwarfcorp | 五需求阈值、Thought 心情链、装备槽与属性修正、攻击/伤害类型、疾病、职业 | 强 | `DwarfCorp/Components/AI/CreatureStats-Status.cs:12`、`DwarfCorp/Components/AI/DwarfThoughts.cs:65`、`DwarfCorp/World/Combat/Attack.cs:98`、`DwarfCorp/World/Combat/Weapon.cs:14`、`DwarfCorp/Components/AI/Health.cs:10` | `Happiness=50+ΣThought` 可解释、可去重、带过期；HP 低于 0 即死；存在小时/分钟单位错配与需求任务复制粘贴缺陷 |
| 13-widelands | 士兵四维属性、Battle 回合公式、军事建筑/领土影响、建造工地 30 s 步、生产程序 DSL、物流 | 强 | `src/logic/map_objects/tribes/battle.cc:295`、`src/logic/map_objects/tribes/soldier.h:65`、`src/logic/map_objects/tribes/soldier.cc:372`、`src/logic/map_objects/tribes/constructionsite.cc:602` | 回合式战斗公式极简且随机全走 `logic_rand()`；领土用离散 `MilitaryInfluence` 场而非逐兵判定 |
| 06-rim-rs | 部位树健康、Hediff、能力/疼痛/出血、护甲与过杀保护、近战动词、远程弹道/掩体、温度伤、建造/配方 | 强 | `crates/rimworld_sim/src/health.rs:773`、`crates/rimworld_sim/src/health.rs:1161`、`crates/rimworld_sim/src/health.rs:571`、`crates/rimworld_sim/src/combat.rs:167`、`crates/rimworld_sim/src/ranged.rs:105`、`crates/rimworld_sim/src/sim/combat.rs:177` | 最完整的“部位健康 + 能力聚合”开源实现；但含为逐位复刻原游戏而保留的无意义抽签与线性扫描 |
| 01-ashfolk | 0–1 需求/健康、饥饿/冻伤/火伤、三层 AI、权重工作、建造规划/一次性扣费/选址、制作目标库存 | 强 | `src/simulation/society/needs.ts:22`、`src/simulation/society/decisions.ts:135`、`src/simulation/society/construction.ts:36` | 极简但闭环：0–1 标量健康 + 阈值掉血；建筑落成一次性扣费、3 秒规划节拍、36 次随机选址、停滞 1.5 天让位 |
| 32-worldbox-mcp | WorldBox 对象模型、Actor/ActorData/BaseStats、建筑/军队/王国管理器、资产库 | 中（第三方反射） | `docs/game-api-notes.md:15`、`docs/game-api-notes.md:151-183` | 双层注册表（模板 `AssetLibrary<T>` + 活体 `CoreSystemManager`）；`updateStats()` 刷新属性/装备；装备/背包/战斗细分未知 |
| 10-project-porcupine | 房间级气体/内能、温度矩阵、电力网格 `Grid.Tick`、Workshop 输入槽→时间→输出槽、组件化家具、Lua 钩子 | 中高（含实锤缺陷） | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:78`、`Assets/Scripts/UtilityNetwork/Grid.cs:162`、`Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228` | 房间级环境成本与房间数相关；`Workshop` 通用生产组件；字符串参数树与未接线需求是反例 |
| 09-goblin-camp | NPC 命中/伤害公式、抗性、状态效果表、需求打断、小队订单轮转、建造/生产、库存自动派单 | 强 | `Source/Entity/NPC.cpp:2260`、`Source/Entity/NPC.cpp:2363`、`Source/Mechanism/StatusEffect.cpp:28` | 骰子伤害 × 抗性缩放、1/10 磨损、击飞、喷血、Gib、建筑伤害类型系数；状态效果表硬编码但字段设计可复用 |
| 16-veloren | rtsim 离屏代理、Loaded/Simulated 升降、装备/物品 RON 数据、战斗在 ECS 层 | 中高 | `rtsim/src/data/actor.rs:43`、`server/agent/src/attack.rs:1` | 离屏只模拟高层描述，进入区块才物化为完整战斗实体；物品/配方全 RON + Fluent |
| 33-zhulu-rebuild | 战争网关、战争分数纯函数、确定性骰、可解释 UI、统一数值管道 | 中高 | `Scripts/Domain/WarScoreRules.cs:11`、`Scripts/Core/DeterministicRandom.cs:16-56` | 宏观战争只做开战合法性、年度战争分数与结算；战斗本体沿用宿主模拟；数值修正走 `(base+ΣAdd)×ΠMult` |
| 25-fantasy-map-generator | 确定性战斗模拟器：将领/营/战术/回合、排练选战术、地形/士气/侧翼/体力 | 中高（核心未逐行） | `src/model/political/battle/battle-scale.ts:3`、`docs/domain/battles.md:179` | 8 秒 tick、6 tick 一回合、17 种战术、开战前在副本上排练 ≤360 tick；规划 ≤331 ms、单 tick ≤51 ms（自述） |
| 15-ss14-docs | 建造状态图、可破坏阈值、设备网络/节点网络、ECS 规范 | 强（文档） | `src/en/space-station-14/core-tech/construction.md:23`、`core-tech/destructible.md:3-76` | 任意复杂建造定义为“节点=状态、边=条件+材料+工具步骤”的图；初始建造只找路径不检查条件 |
| 36-df-structures | `body_part_status` 位域、`unit_attribute`、需求 `focus_level`、物品/建筑多态对象、ID 与引用 | 中（结构非运行时代码） | `df.unit.xml:1853`、`df.personality.xml:1408`、`df.personality.xml:1411`、`df.creaturebody.xml:2` | 位域压缩身体状态（着火/缺失/器官损伤/肌肉/骨骼/皮肤/神经）；需求 0..400、未满足 -999 |
| 24-alien | 攻击细胞与食物链颜色矩阵、能量四本账、Defender 指数增强 | 中高（GPU 内核） | `source/Engine/Impl/Kernels/AttackerProcessor.cuh:105`、`source/Engine/Impl/Kernels/Entities.cuh:612-622` | 攻击能量乘颜色矩阵；能量 usable/raw/reserved/Depot 四账 + 外部池守恒，适合作为“战斗消耗能量”的账本思路 |
| 12-mindustry | `Consume` 组合消耗、两级效率取最小、`updateConsumption`、`PowerGraph`、revision 迁移 | 强 | `core/src/mindustry/entities/comp/BuildingComp.java:1950`、`core/src/mindustry/world/blocks/production/Consume.java:8-62` | 生产进度由输入/电力/效率共同决定，缺料则停；内容/存档迁移由注解自动生成 |
| 19-citybound | 声明式规划→差分→`[Destruct, Morph, Construct]` 动作组→分阶段施工 | 强（Rust 核心） | `cb_planning/src/construction/mod.rs:136`、`cb_planning/src/lib.rs:489-568` | 施工一次只领一组动作，内容哈希原型做 diff；程序化建筑由 YAML 规则树 + 种子现场生成 |
| 11-porcupine-fork | `UtilityGrid.Tick` 产需→按需发电→储能→可变效率、房间行为、参数条件表 | 中高 | `Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162`、`Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306-327` | 电力/流体共享“可插拔网格”求解；半成品字段与序列化缺陷多 |
| 04-songs-of-foss / 02-gaia-maker / 03-worlds / 17-project-alice / 23-thrive / 05-stella-dei | 旁证：生产/瘟疫/人口/能量账本/生态与需求 | 弱-中 | `02-gaia-maker:src/planet/tile_event.rs:162`、`04-songs-of-foss:sote/game/economy/production-and-consumption.lua:64` | 多为宏观生产/人口/灾害层，不提供个体战斗细节；提供“账本守恒 + 批量结算”思路 |

## 共识与最佳实践

### 1. 伤害“造成”与“意味着”分离：四段事件管线

- **结论**：把一次伤害拆成“可否决的前置 → 可被装备/状态改写的修正 → 正式施加 → 变更通知”四段，派生系统（出血、疼痛、死亡阈值、仇恨、事件史、UI）只订阅后两段，不各自重复算减伤。
- **机制/做法**：SS14 `DamageableSystem` 依次派发 `BeforeDamageChangedEvent`（`[ByRefEvent]`，可 `Cancelled`）→ `ApplyModifierSet` + `DamageModifyEvent`（`IInventoryRelayEvent`，中继到装备槽，如盔甲）→ 全局倍率 → `DamageDealtEvent`（只读，声明“将要施加”，`BloodstreamSystem` 据此加出血）→ `InjurableComponent.OnDamageDealt` 按 `DamageContainer` 白名单过滤类型并 `max(0, old+value)` 写入 → `OnEntityDamageChanged` 重算分组/总伤、置脏、派发 `DamageChangedEvent` 给 `MobThresholdSystem` 判 Alive/Critical/Dead（`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`、`Content.Shared/Damage/DamageSpecifier.cs:126`、`Content.Shared/Damage/Systems/DamageableSystem.API.cs:177`）。
- **为什么**：减伤、免疫、护甲耐久、反伤、吸血、受击仇恨、统计与表现都是“伤害的后果”，集中在一处修正可避免每个系统各减一次；`BeforeDamageChanged` 可取消让“无敌/闪避/护盾/剧情保护”不必侵入数值公式。
- **代价**：事件链增加间接层；SS14 的 `DamageSpecifier` 以字符串原型 ID 为键的 `Dictionary<ProtoId, FixedPoint2>` 在数千单位高频场景会分配和哈希开销（深挖已指出应换枚举密集数组）；`DamageModifyEvent` 目前仍是 class 而非 `[ByRefEvent]`（`reports/14-space-station-14/DEEP_DIVE_content_subsystems.md` §4.5）。
- **适用条件**：所有需要“装备/状态/地形”参与减伤、且存在多个派生后果（出血/瘟疫/仇恨/历史）的 LOD2+ 个体；LOD0/1 聚落或军团只需公式 + 1–2 个派生（伤亡率、士气）。

### 2. 健康不是单一血条：部位树/覆盖率 + 能力聚合 + 过杀保护

- **结论**：对 Settled/Loaded 分区的普通个体（按持久模拟状态分区，非镜头），用“少量身体区段 + 每段生命 + 伤情（Hediff/状态效果）”替代纯 HP；用“部位效率 → 能力（意识/移动/操作/呼吸/视觉）→ 倒地/死亡阈值”的聚合链，让断肢、疼痛、失血自然影响行为，而不是写一堆 `if hp<30%`。
- **机制/做法**：rim-rs `Health { hediffs: Vec<Hediff>, downed, dead }`，`Hediff { def, part: Option<usize>, severity, age_ticks, comps }`；`BodyPartDef` 有 `parent/coverage_abs/depth/groups/hit_points`；`apply_damage` 按 `coverage_abs` 加权选部位（`random_not_missing_part`），非核心外部位做“过杀保护”随机（`dmg>=hp` 时按 `(dmg-hp)/maxHealth` 在 `overkill_pct_to_destroy_part` 区间插值，未命中则压到 `hp-1`）；`part_health = max_health - Σ injury.severity`（不可摧毁部件至少 1），`part_efficiency` 对“外层且有父”的部件用 `inverse_lerp(0.1,1.0,frac)` 放大损失；`capacity(cap)` 叠加每条 hediff 当前 stage 的 `offset/post_factor/set_max`；`should_be_downed` = 疼痛 ≥ 阈值或不能醒或不能移动，`can_be_awake` 要求 `Consciousness >= 0.3`，`should_be_dead` 检查致命 severity、核心部位效率 ≤0.0001、或总伤 ≥ `150 × health_scale`（`06-rim-rs:crates/rimworld_sim/src/health.rs:773`、`:571`、`:193`）。
- **为什么**：SS14 把身体做成容器、器官做成实体（`BodyComponent`/`OrganComponent`，`BodySystem` 用四个插入/移除事件维护并中继事件），证明“部位/器官可掉落、可移植、可各自挂系统”的表达力（`14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17`、`Content.Shared/Body/Components/BloodstreamComponent.cs:23`）；CDDA 的数据驱动 `body_part_type`（亚部位、主部位/连接/对侧、命中难度、伤口、命中效果、附魔/温度/保护）与运行时 `bodypart{hp,wetness,temp_cur,temp_conv,frostbite_timer,encumbrance,wounds}` 是 12 部位高保真代表（`18-cataclysm-dda:src/bodypart.h:54`、`:198`）；DF 用 32 位 `body_part_status` 位域压缩 `on_fire/missing/organ_loss/organ_damage/muscle_loss/bone_loss/skin_damage/motor_nerve_severed/sensory_nerve_severed` 等状态（`36-df-structures:df.unit.xml:1853`）。
- **代价**：部位树 + 覆盖率的选部位/效率聚合是 O(部位数)；全器官容器（SS14）每实体多个器官 + 每个器官带系统，且 `BodySystem.RelayEvent` 每次事件遍历器官（深挖建议缓存器官列表到 `BodyComponent`）；CDDA 的伤口/体温/湿润字段众多，调试黑箱，需要数据视图。
- **适用条件**：LOD2 用 4 区段（头/躯干/四肢/要害）+ 标量健康 + 状态效果即可；LOD3 英雄/首领/巨兽才启用完整部位树、能力聚合与医疗步骤；LOD0/1 只用标量健康与伤亡比例。

### 3. 生理与需求快慢分层：指数收敛 + 阈值迟滞 + 日级均值

- **结论**：把“逐刻平滑的连续量”（体温、湿润、能量）与“分钟级需求”（饥饿、口渴、睡眠、疼痛）与“日级长期量”（健康均值、生活方式、疾病概率）分层，用一阶收敛和阈值档位代替解微分方程。
- **机制/做法**：CDDA `update_bodytemp` 以温和环境 19℃（醒）/31℃（睡）为基准，加饥饿 `4*min(met_rate,1)-4`℃、困倦、日光、BMI、风寒/水温修正，按 `1-exp(-0.002)` 向 `temp_conv` 收敛，再映射到 28/31/34/37/40/43/46℃ 档位触发冷/热效果与冻伤（`18-cataclysm-dda:src/character_body.cpp:418`、`src/weather.h:32`）；湿润按 30 分钟平均、蒸发每回合约 -0.008℃；`update_needs` 每 5 分钟更新睡眠/精神/疼痛，`get_sick` 用 `disease_rarity = 2^(lifestyle/50) + 2 + env_resist^0.3` 每年约 3 次感冒/流感、潜伏 18–36 小时，`update_health` 每日累计、7 日均值形成 lifestyle（`src/character_health.cpp:1849`）。rim-rs 用哈希错峰：出血/温度伤每 60 tick、需求/心情/营养不良 150 tick、comp 200 tick、腐坏 250 tick、愈合 600 tick（`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`）；温度伤安全区间 `comfy±10`，低于下限每 60 tick 增 `max(|ambient-safeMin|×6.45e-5, 0.00075)` 的 Hypothermia severity，高温用 7 点折线 `0→0,25→25,50→40,100→60,200→80,400→100,4000→1000` 算超量后乘 `6.45e-5`、下限 `0.000375`。Ashfolk 用 0–1 标量：`NEED_SECONDS=240`，成人饥饿速率 0.95、儿童 0.75；饥饿 >0.95 每日掉血 0.9、体温 <0.06 每日掉血 0.8、吃饱且暖和每天回血 0.5、站火上每秒 `0.12×(0.5+火强)` 掉血，死亡按最弱需求归因（`01-ashfolk:src/simulation/society/needs.ts:22`）。
- **为什么**：逐刻解生理方程既昂贵又难调；一阶收敛天然稳定、可存档（只存当前值）、可读（阈值档位直接映射 UI 与状态效果）；快慢分层让 90% 的单位只需低频更新。
- **代价**：CDDA 承认体温保留 `/5`、`bugged_windchill` 等历史单位混用兼容；Ashfolk 用“每天=一岁”的压缩时间轴，数值需随《新世界盒》时间尺度重标定；rim-rs 的 `Rand::value_seeded(id ^ 0x0026_EF7A)` 等魔数不宜照抄。
- **适用条件**：所有 LOD2 个体；LOD1 群代理只保留“饥饿/健康均值”与群级状态；LOD0 用聚落粮食/卫生/气候系数与 SIR 式疾病统计。

### 4. 状态效果数据化：`on_apply / tick / on_expire` + 互斥/抑制 + 可逆

- **结论**：状态效果（Buff/Debuff/疾病/伤势）应是可叠加、可撤销、带三段回调的数据定义；每个效果只引用少量引擎原语，效果组合在数据层完成。
- **机制/做法**：KeeperRL `BuffInfo` 22 字段含 `startEffect/tickEffect/endEffect`、`stacks`、`efficiencyMultiplier`、`defenseMultiplier`、`specialAttr`、`modifyDamageAttr`、`color` 等，`buffs.txt` 76 个顶层定义，如 `SUPER_BONUS` 的 `startEffect = IncreaseAttr DAMAGE 30`、`endEffect = IncreaseAttr DAMAGE -30`、`tickEffect = Heal {FLESH 0.01}`（`07-keeperrl:data_free/game_config/buffs.txt:1`）；另有一套硬编码 `LastingEffect` 61 枚举（`SLEEP/PANIC/RAGE/STUNNED/ENTANGLED/ON_FIRE/PLAGUE/POISON/FROZEN/FLYING/SWARMER/LEADERSHIP`…）带互斥表（STEED/RIDER、PANIC/RAGE、PEACEFULNESS/INSANITY、FROZEN/ON_FIRE）与抑制关系（`lasting_effect.h:7`）。Goblin Camp 的 `StatusEffect` 以 `cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance` 建模，疾病 `PANIC` 传染 75%、`COLLYWOBBLES/DROOPS/RATTLES/CHILLS` 传染 50%、持续 3 个月、力量/移速 ×0.5/0.75（`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28`）。rim-rs 的 `HediffDef` 由 XML 数据驱动，`capMods` 以 offset/post_factor/set_max 叠加（`06-rim-rs:crates/rimworld_sim/src/health.rs:571`）。
- **为什么**：把“中毒/燃烧/流血/恐惧/祝福”做成数据，新增内容不改代码；三段回调保证可逆（`endEffect` 精确抵消 `startEffect`）；互斥/抑制表避免“既冻结又着火”的状态矛盾。
- **代价**：KeeperRL 两套并存（硬编码 61 种 + 数据 76 个）且每 tick 对全部 61 种空循环，是坏味道；Goblin Camp 全表硬编码在 `StatusEffect.cpp:26-310`，作者自注 `//TODO: All this needs to be put into data files`；可逆性容易漏测（Neighborly 的 `remove_social_rule` 误调 `add_rule` 是同类反例）。
- **适用条件**：所有 LOD2+ 实体；LOD1 只保留影响群体行为的 3–5 种（恐慌、疾病、士气高涨/低落）；LOD0 折算为聚落修正。

### 5. 战斗公式：命中/闪避/攻防/护甲穿透 + 伤害类型克制，随机走确定性流

- **结论**：近战/远程公式保持“少量乘法 + 一次随机”，但所有随机必须来自世界种子派生的确定性流；护甲用“评分 − 穿透”的阈值式减伤（零伤/半伤/全伤），比线性百分比减伤更有手感。
- **机制/做法**：Widelands `Battle::calculate_round`：交替先手 `first_strikes_ = !first_strikes_`；`hit = logic_rand() % 100`，若 `hit >= defender->get_evade()` 则命中，`attack = min_attack + logic_rand() % (1 + max_attack - min_attack)`，`damage = attack - (attack * defender->get_defense()) / 100`；伤害在动画回合结束统一应用（`13-widelands:src/logic/map_objects/tribes/battle.cc:295`）；士兵有 health/attack/defense/evade 四维，等级缩放当前血量并更新玩家统计（`src/logic/map_objects/tribes/soldier.h:65`、`soldier.cc:372`）。rim-rs 近战动词 = 种族 `tools × capacities × maneuvers`，`damage_amount = power × group_efficiency × MeleeDamageFactor`、`cooldown_seconds = cooldown × MeleeCooldownFactor`，`initial_weight` 用 DPS × 额外因子选动词，`dodge_chance` 以 `MeleeDodgeChance` 为基础按体型/移动调节（`06-rim-rs:crates/rimworld_sim/src/combat.rs:167`）；护甲 `apply_armor`：`r = max(rating - penetration, 0)`，`roll = rng.value()`，`roll < r×0.5` 伤害清零，`roll < r` 伤害减半（半偶舍入）且 Sharp 变 Blunt，否则不变（`crates/rimworld_sim/src/health.rs:1161`）；远程 `weapon_hit_factor` 按距离 3/12/25/40 四段 `accuracy` 插值并 clamp `0.01..1`，再乘射手精度/体型/掩体/黑暗/天气因子（`crates/rimworld_sim/src/ranged.rs:105`）。Goblin Camp `NPC::Hit`：目标 `Random(99) < DODGE` 闪避，主手攻击 1/10 概率磨损武器，力量≥体型且（钝击或 1/4 概率）击飞（速度 25–44 的 `CalculateFlightPath`）；`NPC::Damage` 按 `resistance = (100 - effectiveResistances[res])/100` 缩放骰子伤害，物理伤害按 `100 - BLEEDING_RES` 概率喷血（量 `75 + damage*20`），1/10 概率斩/刺 Gib，钝击 ≥1/3 最大生命且 1/10 概率 `CRACKEDSKULL`，火伤害可点燃（`09-goblin-camp:Source/Entity/NPC.cpp:2260`、`:2363`）。
- **为什么**：确定性流让联机/回放可复现（Widelands 全部走 `game.logic_rand()`）；阈值式护甲产生“被弹开/被削半/被穿透”的可读结果；按部位选伤害类型（斩/刺/钝/火/毒）让装备与怪物特性有克制空间。
- **代价**：rim-rs 为复刻原游戏抽签次数保留了无直接作用的 `rng.chance(0.04)`（`sim/combat.rs:177`），新项目不应照抄；Goblin Camp `NPC::Damage` 第 2409 行运算符优先级使“1/10 限制”对 PIERCE 的 Gib 判定失效（静态阅读发现），说明公式密集处需要单测；远程命中链涉及 LOS、掩体、弹道拦截，成本较高。
- **适用条件**：LOD2 个体近战/远程；LOD1 军团用聚合公式（见 §8）；LOD0 战争只做年度/战役结算。

### 6. 远程、弹道与掩体：可简化为“预热姿态 + 命中报告 + 投射物”

- **结论**：若需要弓箭/火器/法术，采用“射界检查 → 预热（warmup）→ 连发（burst）→ 冷却”的姿态机 + 纯函数 `hit_report`，不要为每发子弹建完整 AI。
- **机制/做法**：rim-rs `ranged.rs` 是纯公式/几何库：`weapon_hit_factor`、`shooter_hit_factor`、`shot_distance`、`line_of_sight`（沿格步进，`ShotMap` trait 抽象遮挡）、`find_shoot_line`（允许掩体探身）、`covers`（掩体覆盖率与 `CoverInfo`）、`ShotReport`/`hit_report`、`decide_shot` 返回 `Hit/Wild/Cover`、`miss_wild`、`launch_destination`、`starting_ticks`；运行时 `try_start_cast → warmup → try_cast_next_burst_shot → Projectile → tick_projectiles → impact`，目标倒地且水平距离平方 ≥20.25（4.5 格）时 50% 判定未命中，落点格上的 pawn 按 `0.5×clamp(bodySize,0.1,2.0)` 概率拦截（`06-rim-rs:crates/rimworld_sim/src/ranged.rs:105`、`sim/ranged.rs:505-760,960-1006`）。Goblin Camp 用 `FlightPath` 统一箭矢、法术、烟、被击飞与建筑抛散，按高度决定命中概率（`09-goblin-camp:Include/Goblin/Entity/Entity.hpp:3`）。
- **为什么**：把命中计算做成纯函数便于单测与确定性回放；姿态机让远程单位有“举弓/齐射/装填”的可读节奏。
- **代价**：完整 LOS/掩体/自由拦截需要每 tick 推进投射物并做碰撞检查；`ranged.rs` 的位级固定测试是复刻目标才需要。
- **适用条件**：LOD2 的弓箭手/法师/炮塔；LOD1 军团用“远程占比 × 射程修正”的聚合项。

### 7. 编队、士气与小队：个体级“阵型/角色位” + 订单轮转

- **结论**：LOD2 小规模战斗用“角色位（近战/远程/治疗）+ 简单阵型 + 追击冷却 + 小队轮转订单”即可产生可读战术，不需要行为树或 HTN。
- **机制/做法**：KeeperRL `Fighter::getMove`：`getClosestEnemy` 过滤 `dontChase/STUNNED`；`shouldAIChase` 仅当 `getBestAttack < 5×enemy->getBestAttack`（面对 5 倍强敌不追）；`shouldAIAttack` 在 `PANIC/CIVILIAN` 时为 false；`getAttackMove` 按距离分档：相邻则 `attack`，距离 2 尝试破窄口，距离 >1 追击并写 `chaseFreeze = (t+20,t+20)` 强制冷却 20 tick，距离 ≥20 放弃；`FighterPosition{MELEE, HEALER, RANGED}` 由“有治疗法术→HEALER；远程武器且 `RANGED_DAMAGE >= DAMAGE`→RANGED；但只有看到友军 DAMAGE 更高才保持，否则退回 MELEE”；阵型移动让非近战在距离 1 后撤、距离 2 等待、有友军在更前且无友军在更后时等待（`07-keeperrl:monster_ai.cpp:384`、`monster_ai.cpp:514-668`）。Goblin Camp `Squad` 有 `orders/targetCoordinates/targetEntities` 与成员 `orderIndex` 轮转 `GetOrder`（越界回 0）；`NPC::GetSquadJob` 先按 `squad->Weapon()/Armor()` 类别从库存 `FIND→MOVE→TAKE→WIELD` 自动补装（远程补箭袋与最多 20 次弹药），再按 `GUARD/FOLLOW` 执行（`09-goblin-camp:Source/Entity/NPC.cpp:1895-2014`）。士气/逃跑：KeeperRL `PANIC` 逃跑、`RAGE` 敌我不分、`INSANITY` 随机攻击；Ashfolk 用 `UNWAVERING_JOBS={flee,raid}` 永不打断、`STEADFAST_JOBS={defend,envoy,fight,hide,migrate}` 仅在快饿死时打断（`01-ashfolk:src/simulation/society/decisions.ts:135`）。
- **为什么**：这些规则只用局部信息（可见敌人、距离、血量、友军位置），O(邻域) 成本低，且状态少、易序列化；`chaseFreeze` 防止无限追击抖动。
- **代价**：KeeperRL 的 `chaseFreeze` 不清空会随目标数量增长（深挖指出）；阵型只对“有脑”单位生效；缺少真正的中队协同（如包抄、集火）。
- **适用条件**：LOD2 的 5–50 人小队战；更大规模交给 LOD1 军团（见 §8）。

### 8. 军团与战争：将领回合决策 + 营级 tick + 年度战争分数（LOD1）

- **结论**：对无法逐个体追踪的大规模战争（`Periphery`/`Background` 分区），用“将领（每回合一次全局评估与选战术）→ 营/团（每 tick 或每回合执行）→ 战役结果（伤亡、占领、赔款、历史事件）”的 LOD1 结算；战争合法性/分数用纯函数，便于测试与 UI 解释。
- **机制/做法**：FMG 战斗模拟：`TICK_SECONDS = 8`、`ROUND_TICKS = 6`（48 秒一回合），最长 600 回合（8 小时）兜底；将军每回合读全局一次，评估 odds/fire/grip/wings/trend，从 17 种战术（Frontal/Oblique/Envelopment/Wedge/Harassing/Flying wedge/Feigned retreat/Defensive line/Refused flanks/Crossing/Wagenburg/Strategic retreat/Ambush/Siege/Ring/Landing）选一，排阵后给每条营下 `Order`；营每 tick 按“溃逃/撤→近战→工事→自保→按 mission 执行→选目标”顺序行动；开局双方一颗“骰子” `castDice`，乘 `1 + (die-3.5) × fortune`（默认 0.2 → ×0.5..1.5）；开战前将军在副本上把候选战术完整跑一遍（≤360 tick）选最优，总预算 1.5 s 规划、每回合指挥 100 ms；场地固定 100×60 节点，含崖壁/墙/门/工事、昼夜视野、天气/泥泞/结冰/酷热、体力、士气、侧翼/背后加成、冲锋动量；自述性能：规划 ≤331 ms、6 tick ≤64 ms、单 tick ≤51 ms（`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`docs/domain/battles.md:10,38-40,96,179,266`）。Widelands 用 `MilitaryInfluence` 离散场：建筑内第一个士兵进入时向 `conquer` 半径内节点加影响、最后一个离开时减，节点归属由影响值决定（`13-widelands:src/logic/player.h:222-233`）。Zhulu 的 `WarScoreRules` 纯函数：`CityWeight=15`、`CapitalSwing=20`、`AnnualTimePenalty=-1`，`CitiesGained/CitiesLost` 等输入输出战争分数与和谈结果；`WarGateway` 白名单战争类型（宣称/附庸/独立/全面/夺天命）；全面战争五重门槛（国力点 ≥ 守方×1.5、宣称 ≥2、厌战 <30、近 50 年交战 ≥2 次等）（`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`、`Scripts/Domain/WarGateway.cs`、`Scripts/Domain/ZhuluWarService.cs:958-1129`）。Ashfolk 袭击是“个体级小战役”：`urgency = clamp((grievance-18)/40,0,1)+clamp((-60-standing)/80,0,0.5)` 乘 `(1-weariness/70)`，日概率 `1-exp(-2.2×urgency×规则×days)`，条件含双方人口/粮食/季节/距离，分“整队/进军/劫掠/焚屋/撤退”阶段，结束按战利品、烧毁建筑、阵亡数给关系加 grievance/weariness 并让近处成员戴孝（`01-ashfolk:src/simulation/society/rivalry/raid-campaigns.ts:273-359`）。
- **为什么**：逐个体模拟 10⁴ 级军队不可行；将领回合 + 营 tick 把决策次数降到“回合数 × 将领数 + tick 数 × 营数”，同时保留战术选择与地形/士气影响；纯函数战争分数让 UI 能给出 `MainReason/DetailedFormula`。
- **代价**：FMG 战斗核心 `general.ts` 3118 行、`battlefield.ts` 1824 行，未逐行核对（依赖官方文档）；排练（rehearsal）在副本上跑 360 tick 成本不低，只适合“玩家观战”的战役；Widelands 的 `MilitaryInfluence` 是简化势能场，无法表达复杂阵线。
- **适用条件**：LOD1 战役/会战；LOD0 国家间战争只跑“开战判定 + 年度战争分数 + 和谈结算”，不模拟战场。

### 9. 物品双轨：资源账本 vs 实体物品；容器递归只用于特殊场景

- **结论**：宏观资源（木材/食物/矿石/陶器/箭矢…）用“聚落/仓库整数账本 + 目标库存”表达，不建逐件实体；只有装备、掉落物、任务物、神器等需要位置/拾取/展示的物品才建实体物品，且容器嵌套最多 1–2 层。
- **机制/做法**：Ashfolk `Tribe.stock` 是 19 种资源的计数，仓库基础容量 40，`storehouse`/`granary` 提供额外容量并把腐烂系数乘 0.35/0.4，`pottery` 每 10 件把系数向 0.75 拉近，超容量腐烂 ×4（`01-ashfolk:src/simulation/society/stock.ts:11-15`）；个人 `carrying {amount,item,resource}` 一次只带一种资源，`weapon {kind,material}`。CDDA 是另一端：`item` 持 `const itype*`、`item_contents`、`craft_data_`、能量/温度/腐烂等；`item_pocket` 带体积/重量、水密/气密、刚性、密封、口袋类型；`item_contents` 管理多口袋并递归查询；`item_location` 用 `type(character/map/vehicle/container)` + 路径定位嵌套物品（`18-cataclysm-dda:src/item_pocket.h:37`）；设计洞察明确警告“若只需要资源计数（木材/食物/矿石），不应照搬此模型”。SS14 的 `Solution` 是“容器=实体、由 `UpdateChemicals` 唯一入口管理”的典范：`Contents: List<ReagentQuantity>`（典型 1–3 种，`RemoveSwap` O(1)）、`Volume/MaxVolume: FixedPoint2`、`Temperature`、热容缓存每 15 次强制重算、溢出拆分为 `SolutionOverflowEvent`、反应后置脏（`14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28`）。rim-rs 用 `ReservationManager`/`DestinationManager` 对物品与格做预留（`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`）；Porcupine 用 120 秒 TTL 的 `InventoryClaim` 软预留（`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:102-164`）。
- **为什么**：资源账本成本 O(资源种类) 且天然可结算、可存档、可给 AI 做目标库存；实体物品才有“谁拿着/掉在哪/耐久/附魔/被谁预留”的玩法；递归口袋（背包套包、车辆储物、冰箱、弹药盒）表达力强但带来 O(嵌套深度) 查询、路径失效、序列化复杂度。
- **代价**：双轨之间需要兑换规则（如“把 5 木材实体化为建造材料”）；实体物品若全量参与 AI 扫描会重演 rim-rs `try_issue_job` 每次全量过滤物品的反例（`reports/06-rim-rs/SUMMARY.md` 避坑 1）；CDDA 的 `item_location` + `shared_ptr<impl>` 对存档/迁移很重。
- **适用条件**：聚落/王国层用资源账本；LOD2 个体的装备、掉落、任务物用实体物品；容器最多 2 层（如“箭袋→箭”），不做任意递归。

### 10. 装备即修正束 + 自动分配：按槽位/类别/价值分

- **结论**：装备定义 = 槽位 + 属性修正 + 特殊效果/技能 + 价值；分配用“需求匹配 + 价值分 + 定期重排”，不要为每件装备写专属逻辑。
- **机制/做法**：KeeperRL `MinionEquipment` 持 `autoAssign/owners/locked/discarded/equipmentGroup`；`needsItem` 按槽位判断（武器只给 `FIGHTER` 或 `LEADER`；盔甲/戒指/护符按 `EquipmentGroup`；`BODY` 按体型；`RING` 可多个但受 `ringEffects` 限制；`CONSUMABLE` 不占槽）；`getItemValue(creature, item)` = 所有 `item->getModifier` 之和 + 若为武器加 `getRawAttr(weapon.meleeAttackAttr)`；`autoAssign` 遍历背包物品，若未拥有、满足槽位且价值高于当前则建立 owner；`updateOwners` 每 40 tick 重排（`07-keeperrl:minion_equipment.cpp:309`、`minion_equipment.cpp:151-165,227-307`）；坐骑按体型与 `getBestAttack` 贪心配对。DwarfCorp `Equipment` 槽位 + `Equip/Unequip` 修改 `CreatureStats` 的 `StatAdjustment`；`Weapon` 含 `AttackMode(Melee/Ranged/Area/Dogfight)`、`Tool_AttackDamage`、`Tool_Wear`、`Range`；工具本身是 `ResourceType` 派生（`08-dwarfcorp:DwarfCorp/World/Combat/Weapon.cs:14`）。Ashfolk `weapon {kind, material}`，配方 `headedInputs` 把当前最佳金属作为额外输入（长矛/箭/工具）。
- **为什么**：数据化装备 + 通用价值分让“新装备/新怪物”零代码；自动分配避免玩家微操每个小人；槽位/类别约束防止弓手抢近战武器。
- **代价**：KeeperRL 的价值分只是“属性增益总和”，不做 DPS/生存模拟，可能把高属性低攻速武器判优；`updateOwners` 每 40 tick 全量重排；DwarfCorp `StatAdjustment.operator+` 把 Charisma 写进 Constitution 结果（复制粘贴缺陷，静态发现）。
- **适用条件**：LOD2 个体；LOD1 军团用“装备等级 × 比例”修正；LOD0 用文明科技/经济水平给兵种质量系数。

### 11. 制造：配方数据化 + 需求 AND-of-OR + 批量折扣 + 两级效率

- **结论**：配方应描述“输入（可组合/替代）→ 工具/工位 → 时间 → 输出/副产物”，需求用 AND-of-OR 表达；批量制作给线性/逻辑斯蒂折扣；生产建筑按“输入、电力、技能、光照、士气”多因子效率取最小/相乘。
- **机制/做法**：CDDA `Requirement = AND-of-OR`（`src/requirements.h:223-231`），配方分步，`batch_savings::apply` 有线性（`reps*offset + batch*(time-offset)`，`reps = ceil(batch/max_batch)`）与逻辑斯蒂（`scale = rsize/6`，`logf = 2/(1+exp(-x/scale)) - 1`，`ret += time*(1 - rscale*logf)`）两种折扣（`18-cataclysm-dda:src/recipe.cpp:166`）；`batch_time` 再乘工具速度/助手乘数。Mindustry `Consume` 组合式消耗 + 两级效率取最小 + `edelta()` 进度模型；`BuildingComp.updateConsumption()` 每 tick 处理输入/输出/电力/液体，缺料则停止并可能触发 `sleep()`（`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`）。KeeperRL `Workshops` 每类工坊一个队列 `WorkshopQueueInfo{itemId, number, state, paid, workDone, workNeeded, totalWork, work}`；`addWork` 时检查资源并置 `paid`，`updateState` 对每个队列项找有 `WORKER` 且 `getEfficiency` 的工坊格累加 `workDone`（`prodMult = 0.15`），`efficiency = usageTime × getEfficiency(c) × luxury × lighting`，`getEfficiency` 受 8 邻域工坊加成 `speedBoost`、技能 `skill*0.02` 与 Buff（`HIGH_MORALE` 1.3、`SLOWED` 1/1.4、`SPEED` 1.4）影响（`07-keeperrl:workshops.cpp:53-137`、`collective.cpp:1517-1655`）。Widelands 生产建筑用 Lua 指令 `consume=/produce=/callworker=/return=` 定义并经 `ProductionProgram` 解析为 C++ `Action` 执行（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1410`），建筑有 `working_positions_` 槽位与 `needs_ware_or_worker` 判断；Goblin Camp 配方与建筑解耦（`constructedin/multiplier/components/fruits`），StockManager 按最低库存自动派单（`09-goblin-camp:Source/Mechanism/StockManager.cpp:62-322`）；Ashfolk `CRAFT_ORDER` 固定顺序 + 目标库存 `isWanted`（陶器 12、金属 10、箭 36、长矛 `2+0.25×人口`、弓 `1+0.2×人口`）。
- **为什么**：数据化配方让新增物品/建筑零代码；AND-of-OR 能表达“木头或竹子”“需要锤子或扳手”；批量折扣让“一次做 10 支箭”比做 10 次更划算；效率多因子让技能/环境/士气影响产出。
- **代价**：Widelands 的 Lua 程序 DSL 虽把热点留给 C++，但解析/调试仍复杂；KeeperRL `takeResource` 不足时 `FATAL` 直接崩溃；Mindustry `BuildingComp.writeBase/readBase` 自认“legacy mess”；Porcupine `Workshop` 的输入/输出槽与 `Parameter` 字符串树有 `ToJson` 只写首键的实锤缺陷（`10-project-porcupine:Parameter.cs:242-255`）。
- **适用条件**：LOD2 工坊/玩家制造；LOD1 聚落只按“配方/产能/库存阈值”结算，不做逐件输入槽；LOD0 用产业抽象（如“工具产能 +2”）。

### 12. 建造：蓝图/工地/在途材料/进度/预扣与退款

- **结论**：建造是一条“规划 → 预留/扣费 → 材料运输 → 施工进度 → 完工/替换/返还”的状态机；远景可一次性扣费 + 时间完成，近景与玩家指令应有工地、材料交付与进度阶段。
- **机制/做法**：KeeperRL `Collective::addFurniture` 先 `canAddFurniture`（位置合法、未被占、成本可负担），创建 `Construction` 任务并 `addTaskCost(task, cost)` **预扣资源**，任务完成 `onConstructed` 消费记录，取消 `freeFromTask/removeTask` 退回；`onConstructed` 写入家具、`claimSquare`、砍树生成 `FETCH_ITEMS` 回收木材、应用 `onConstructedEffect`；`destroy` 6 种动作（BOULDER/BASH/CUT/DIG/HOSTILE_DIG/FILL），拆墙寻路成本 `1 + strength/10`（`07-keeperrl:collective.cpp:1196-1343`、`position.cpp:1158-1172`）。Ashfolk `planConstruction` 每 3 秒且“当前没有在建工地”时执行：按 `PLANNERS` 顺序（campfire→shelter→storehouse→kiln→granary→mine→smelter→totem→upgrade→workshop→forge→enclosure）出计划，同时算 `savingGoals`（前 3 个未停滞计划总成本），选第一个付得起的；卡同一目标超 2.5 天则 `stalled[kind]=day+1.5` 让位；选址在环带内最多 36 次随机采样（可走/非水池/坡度 ≤ 建筑 `steepestSlope`/未占用/距其他建筑 ≥ footprint+3m/干路/整平高差）；`startBuilding` 一次性扣全部成本、清植物、`levelPad` 整平、写槽位；`BuildJob` 累计进度后 `completeConstruction` 写编年史、移除旧建筑、重分配床位、加知识（`01-ashfolk:src/simulation/society/construction.ts:36`）。rim-rs 把“蓝图/框架成本、在途资源、建造 giver”分开，`EnrouteManager` 协调交付（`06-rim-rs:crates/rimworld_sim/src/construct.rs:35-104`）。Widelands `ConstructionSite::get_building_work` 每步 `kConstructionsiteStepTime=30000 ms`，工人需从旗上取材料；`ConstructionSite` 有 `work_steps_`（`13-widelands:src/logic/map_objects/tribes/constructionsite.cc:602,679`）。SS14 的建造状态图最通用：节点=实体当前状态（可指定原型、到达时执行 `IGraphAction` 列表），边含 `completed` 动作、`conditions`（`ComponentInTile/ContainerEmpty/EntityAnchored/WirePanel`）与 `steps`（`material+amount+store`、`tool+doAfter`、`component`、`prototype`、`tag`、`allTags/anyTags` 组合）；节点指定不同原型时旧实体被删除、新实体原地生成、旧实体容器转移；初始建造只找从起始节点到目标节点的路径，**不允许 tool 步骤、不检查边条件**，`completed` 动作成功时一次性执行（`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`）。Citybound 把用户 `Gesture` 经纯函数推导为 `PlanResult`，用内容哈希 `PrototypeID` 做 diff，输出 `[Destruct, Morph, Construct]` 动作组，`Construction` 每 tick 只领一组，`pending_constructables` 为空时才取下一组（`19-citybound:cb_planning/src/construction/mod.rs:136`、`cb_planning/src/lib.rs:489-568`）。
- **为什么**：预扣/退款防止多个工地同时花同一笔资源；工地/材料运输让“搬运工/商队”有活干并形成可观察的建设过程；状态图让“先搭框架、再装线路、最后封板”等复杂建造数据化；声明式计划+diff 让预览、撤销、施工共享同一语义。
- **代价**：状态图/程序化建筑规则复杂度高，小建筑不值得；Ashfolk 的“无在建工地才规划”串行化限制了并发；KeeperRL `numResource` 每次扫描所有仓库物品，库存大时慢；Citybound 施工依赖单线程 Actor。
- **适用条件**：LOD1 聚落用“规划器 + 预扣/成本 + 进度”的简化工地；玩家关注（持久 `Pinned` 标记）的重点建筑用 3–4 阶段工地（地基→框架→封顶→启用）；状态图/程序化建筑列为 Should/Nice（奇观、船只、机器）。

### 13. 电力/设备网络：只在需要时引入的“连通分量 + 周期求解”

- **结论**：主世界 M1 不需要电网；若做机械/奇观/现代文明，用“节点容器 + 连通分量（节点组） + 每 tick/每秒产需平衡”的轻量模型，不要做逐导线潮流。
- **机制/做法**：Porcupine `Grid.Tick` 把网络视为集总系统：统计稳定/可变生产者与可变消费者 → 按需启停可变输出 → 储能充放 → 计算可变效率 → 置 `IsOperating`；`Utility` 沿邻接 `UpdateGrid` 合并成 `UtilityGrid`（`10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162`、`11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162`）。SS14 电力不在 EntitySystem 每 tick 遍历导线，而是事件驱动拓扑维护 + 每 tick 一次数值求解：`NodeContainer` 持有多个 `Node`，`NodeGroupSystem` 在节点变化时批量 flood fill 形成 `NodeGroup`（`PowerNet/ApcNet/PipeNet`），`PowerNet` 把 Load/Supply/Battery 的 `NodeId(Index,Generation)` 挂进 `PowerState.Network`，再由 `BatteryRampPegSolver` 分层并行求解（`14-space-station-14` 报告 §3.4、`Power/NodeGroups/PowerNet.cs:26`、`Power/Pow3r/PowerState.cs:26,84`）。Mindustry `PowerGraph` 每网络一个 `PowerGraphUpdater` 实体执行 `PowerGraph.update()`（`12-mindustry:core/src/mindustry/world/blocks/power/PowerGraph.java:216-330`）；rim-rs 电网每 tick 网络级能量结算（`06-rim-rs:crates/rimworld_sim/src/sim/power.rs:577-734`）；SS14 文档另给设备网络（`DeviceNetworkPacketEvent(netId,address?,frequency,senderAddress,sender,NetworkPayload data)`）与节点网络（`Node/NodeContainer/INodeGroup`）的字段与事件模型（`15-ss14-docs:src/en/space-station-14/core-tech/device-network.md:5-285`）。
- **为什么**：连通分量把“哪些设备互相影响”降到图维护；集总求解 O(设备数) 而非 O(导线数)；`NodeId` 世代索引避免删除/重建后的悬空引用。
- **代价**：Porcupine 的房间泛洪/温度矩阵有重建条件恒真等实锤缺陷；SS14 的 `PowerNetSystem` 也留下“别每 tick 查询所有电力组件”的 TODO（`PowerNetSystem.cs:292`）；电网拓扑变更需要重建；设备网络/信号（频率/地址）是另一个复杂度层，WorldBox 主线不需要。
- **适用条件**：主世界 M1 不做；若后期做“蒸汽/水力/魔法网络”，只做“聚落级基础设施加成”（如磨坊覆盖半径）或“局部小网络”（单个奇观/工厂），参考 Porcupine `Grid.Tick` 的集总顺序。

### 14. 载具/机械：多格部件蓝图 + 活动安装 + 简化物理

- **结论**：若需要车辆/船只/飞艇，先做“单格/多格载具实体 + 少量部件（底盘/动力/武器/货舱） + 地形/阻力修正”，不要一上来做 CDDA 级逐部件物理。
- **机制/做法**：CDDA `vehicle_prototype` 定义部件位置/类型/弹药/燃料/工具，finalize 生成共享 `blueprint` 车辆；运行时 `vehicle` 持 `vector<vehicle_part>`，`vpart_info` 字段极多；`install_part` 与活动安装结算在 `vehicle_activity_actor::complete_vehicle` 完成；`vehicle::slowdown` 考虑空气阻力 `coeff_air_drag * mps²`、水面阻力、滚动阻力 `coeff_rolling_drag * (rolling_constant_to_variable + mps)`，打滑时滚阻最高 ×25（`1 + 24*|sin(face.dir()-move.dir())|`），再按质量折算减速度（`18-cataclysm-dda:src/vehicle_move.cpp:121`）。Porcupine `Ship.UnwrapAtBerth/Wrap` 把二维蓝图瞬间合成为普通瓦片/家具，落地后直接复用全部模拟（`10-project-porcupine:Assets/Scripts/Models/Ships/Ship.cs:289-333`）；Mindustry `Schematic` 既用于玩家分享和核心发射 loadout，又被 `BaseGenerator` 切件拼装成敌方基地（`12-mindustry` 报告 §独特亮点）。
- **为什么**：蓝图 + 部件让载具可建造、可升级、可损坏；把载具降级为“带移动/货舱/武器的特殊建筑/单位”可复用现有建造与战斗系统。
- **代价**：CDDA 载具部件/物理字段多、经验公式多，小项目难维护；Porcupine `Ship` 是二维瓦片特例，不支持真实物理。
- **适用条件**：Nice（P2+）；M1 只做“船只/马车”作为移动速度/载重修正或传送节点。

### 15. 性能：分频、错峰、活跃集、预算与分桶

- **结论**：战斗/健康/物品/建造都服从“不全量、不错峰不更新、超预算就存游标”的总纪律；战斗结算是唯一可能瞬时爆发的子系统，必须单独设预算与上限。
- **机制/做法**：rim-rs 以 `hash_offset(id_number, period)` 错峰：健康出血/温度伤 60 tick、需求/心情 150 tick、comp 200 tick、物品腐坏 250 tick、愈合 600 tick、房间温度均衡 120 tick（偏移 7）、门温度 375/34 tick（`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`、`sim/temperature.rs:294-350`）；SS14 大气 15 TPS + 3 ms/帧预算，每 30 瓦片检查耗时、超时保存游标下帧续跑（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`）；CDDA `active_item_cache` 按 `item::processing_speed()` 分桶，每回合只取 `ceil(size/speed)` 条并轮转到队尾（`18-cataclysm-dda:src/active_item_cache.h:53`）；Mindustry 空闲建筑 `sleep()` + 延迟池回收（`BuildingComp.java:655-672`）；Goblin Camp 25 Hz + 分层调度（水 1/50 抽样、NPC 思考 5 Hz）+ 每优先级/每类最多 20 个作业的匈牙利匹配；FMG 战斗自述预算 1.5 s 规划、100 ms/回合指挥、单 tick ≤51 ms（`docs/domain/battles.md:179`）；KeeperRL `updateOwners` 每 40 tick、建造任务按概率分配。
- **为什么**：这些项目共同证明“每 tick 全量扫描”是首要性能坑（rim-rs `try_issue_job` 每次全量过滤物品、`pawn(id)` 线性扫描；SS14 `PowerNetSystem` TODO；Goblin Camp 每 tick 线性遍历堆积区；Porcupine 每瓦片一个 GameObject）。
- **代价**：分桶轮转会让物品腐坏/效果在时间上有“最多 1 个分桶周期”的延迟（CDDA 报告明确提醒：需要 1 秒级精确同步时不要用分桶）；错峰相位必须用稳定 ID 哈希，不能用运行时 `rand()%N`；跨帧状态机要正确处理暂停/读档。
- **适用条件**：所有系统；预算阈值需 `wb_headless --bench` 实测。

### 16. 数据校验、稳定 ID 与迁移

- **结论**：伤害类型/状态效果/物品/配方/建筑全部走原型（Prototype）+ 加载期校验 + 稳定字符串 ID + 内容指纹；存档带版本号与迁移表。
- **机制/做法**：SS14 `Content.YAMLLinter` 起真实 server/client 校验全部原型（`14-space-station-14:Content.YAMLLinter/Program.cs:81`）；CDDA `generic_factory` 统一对象数组、字符串→整数映射、抽象原型与版本缓存，继承来源缺失进延迟队列，启动期报告未读字段并做一致性检查（`18-cataclysm-dda:src/generic_factory.h:139-584`、`init.cpp:955`）；Mindustry revision JSON 驱动字段级存档迁移、构建期自动加版本（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123`）；Citybound 用内容哈希 `PrototypeID::from_influences` 做 diff/预览/撤销/同步/施工的公共身份（`19-citybound:cb_planning/src/lib.rs:632-643`）；Zhulu 快照 v5 分区注册 + `world_id` 防串档 + 原子写/3 代备份（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-242`）。
- **为什么**：内容增长后加载期校验是唯一能挡住拼写错误/悬空引用/范围越界的门禁；稳定 ID 让存档、事件、Mod 不因数组下标重排而失效；内容指纹防止“改配方/改属性”静默读错档。
- **代价**：加载器复杂度与启动时间；`KeyVerifier` 只比字段名集合不能防顺序/条件漂移（KeeperRL `check_serial.sh`）；`serde(default)` 不是迁移（rim-rs 反例）。
- **适用条件**：从 P0 起；先做字段/枚举/引用/范围四类校验，再做未读字段报告与迁移表。

## 分歧、冲突与裁决建议

> 本节回应 `CONFLICT_PRESCAN.md` 中与本专题相关的议题：**G10**（个体代理 vs 格级聚合/混合 LOD）、**G14**（降频/预算策略）、**G07**（AI 范式，限战斗决策）、**G21**（数据驱动校验）、**G17**（经济/生产链）以及 Top30 坑 #2/#3/#11/#24/#30；并补充 10 组新冲突。同时遵循 `SHARED_CONTEXT.md` §7（C-03）与 `CONFLICT_ADJUDICATION.md` §C-03/§D-02 的裁决：**LOD 档位由持久模拟状态分区决定，不得由渲染相机决定**。

### 裁决前置：模拟分区（持久状态，入档）与域内 LOD 子档（R2-08 / C-03 / D-02）

> 依据：`synthesis/blueprint/SHARED_CONTEXT.md` §7（C-03：“update_rate/离屏档位由逻辑固定或存档保存，不得由渲染相机决定；派生种子 + 累计 dt 概率门”）、`synthesis/CONFLICT_ADJUDICATION.md` §C-03（同文）与 §D-02（“LOD 档位由持久模拟状态分区 `Loaded/Settled/Periphery/Background` 决定，不由镜头决定”）；回应 `synthesis/CONFLICT_PRESCAN.md` G10（个体代理 vs 格级聚合 vs 混合 LOD）与 G14（降频/预算）。**镜头只影响渲染 LOD，不参与任何模拟档位判定。**

| 持久模拟分区（`SimZone`，随存档保存） | 判定规则（逻辑，非镜头） | 健康/战斗域内子档（HealthLOD / CombatLOD） |
|---|---|---|
| `Loaded` | 有玩家在场/附近（权威主机玩家位置）、被选中/编队/重点标记、英雄/首领标记；由逻辑刻与持久位置推导并入档 | 普通个体 LOD2；英雄/首领/被选中/被编队/重点标记者 LOD3 |
| `Settled` | 聚落核心/高重要度区域、常规模拟区（聚落表与分区表持久保存） | LOD2（4 区段 + 标量 + 状态槽） |
| `Periphery` | 边缘/低活跃区域（距聚落/道路/战线超过阈值，可由逻辑位置推导） | LOD1（军团/群代理，回合/营级结算） |
| `Background` | 远区/背景聚合（无活跃战场） | LOD0（聚落/军团统计量 + 年度战争分数，不跑战场） |

- 档位升降只发生在逻辑刻边界（如每 1 游戏小时/聚落分区评估相位），使用派生种子与累计 dt 的概率门（`discrete_chance`），保证每秒事件率不因 tick 率或分帧变化；回放/联机锁定同一 `SimZone`，不得因相机移动而改变。
- “被选中/被编队/被重点标记”是玩家命令产生的**持久标记**（`FocusMark { actor, kind: Selected|InFormation|Pinned, expires }`，入档、可回放）；面板查看本身不改变模拟档位（如确需升到 LOD3，应写 `Pinned` 持久标记）。
- `16-veloren` 的 Loaded/Simulated 双模式只作“离屏代理 vs 完整实体”的参照；其“进入区块才物化”的触发条件是渲染区块，本专题**不采纳**为模拟规则。

### 冲突 1（G10 衍生）：健康粒度——单一血条 vs 部位/器官/状态效果

- **正方（单一血条/标量健康）**：Ashfolk 的 `hunger/warmth/energy/health` 全是 0–1 标量，饥饿/冻伤/火伤直接按阈值扣 `health`（`01-ashfolk:src/simulation/society/needs.ts:22`）；DwarfCorp `Health.HitPoints` 低于 0 即死，伤害按 11 种 `DamageType` 分发并叠出血/护甲/闪避（`08-dwarfcorp:DwarfCorp/World/Combat/Attack.cs:98`、`DwarfCorp/Components/AI/Health.cs:10`）；WorldBox 的 `BaseStats` 也只有生命/伤害等标量（`32-worldbox-mcp:docs/game-api-notes.md:151-183`）。成本 O(1)、易读、适合数千个体。
- **反方（部位/器官/Hediff）**：rim-rs 无单一血条，`Health { hediffs, downed, dead }` + 部位树 + 能力聚合 + 疼痛/出血/包扎/温度伤（`06-rim-rs:crates/rimworld_sim/src/health.rs:773`）；SS14 把器官做成实体、身体做成容器（`14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17`）；CDDA 12 部位 + 亚部位/命中难度/伤口/冻伤；DF `body_part_status` 位域。叙事与战术深度最高（断腿影响移动、失血导致昏迷、器官损伤导致呼吸/代谢异常）。
- **适用边界**：部位级模拟的成本与 UI 复杂度随“Loaded/Settled 分区的个体数 × 部位数 × 状态效果数”增长；SS14 每实体多器官 + 周期全量遍历（血液 3 s、呼吸 2 s、气压 1 s，均无活跃集）在 WorldBox 的 10³ 级人口下不可接受；但纯血条会让“断肢/中毒/失血/昏迷”退化成数值。
- **裁决建议**：**按持久模拟状态分区（`Loaded/Settled/Periphery/Background`）映射 LOD 子档**（`SHARED_CONTEXT.md` §7 C-03、`CONFLICT_ADJUDICATION.md` §C-03/§D-02；见 §裁决前置）——① LOD0/1（`Background`/`Periphery` 分区的聚落/军团/群）：单标量 `health` + 伤亡比例；② LOD2（`Settled`/`Loaded` 分区的普通个体/士兵）：`health + max_health` + 4 区段（头/躯干/四肢/要害，各一段 HP 或“完好/受伤/残缺”三态）+ 最多 4–6 个 `StatusEffect` 槽，不做器官；③ LOD3（`Loaded` 分区中带持久标记的英雄/首领/巨兽/被选中/被编队/重点标记者）：完整部位树（6–8 段）+ 能力聚合（意识/移动/操作/呼吸/视觉）+ 出血/疼痛/感染/包扎。所有档共享同一个 `DamageEvent` 管线，档位升降经守恒闸门换算（见 §算法 P5）；**镜头只影响渲染 LOD，不参与健康/战斗档位判定**。依据：rim-rs 的能力/疼痛/过杀公式可直接裁剪为 LOD3；Ashfolk 证明 LOD2 标量足够支撑生存与战斗循环。

### 冲突 2（G10/G07 衍生）：战斗粒度——个体逐 tick 实时 vs 回合/军团/战役结算

- **正方（个体实时）**：rim-rs 近战/远程每 tick 推进姿态、冷却、弹道（`06-rim-rs:crates/rimworld_sim/src/sim/combat.rs:177`、`sim/ranged.rs:505-760`）；Ashfolk 个体 `RaidJob` 逐 tick 移动/攻击；DwarfCorp `AttackAct` 靠近→等冷却→`Perform`；SS14 全员在同一 tick 里战斗；WorldBox 原版也是实时群体战斗（`32-worldbox-mcp` 报告：单位与王国/城市管理器为活体集合，`updateSimulation(float pElapsed)` 驱动）。表现直接、可逐个体追踪、与“每个生物都有自己的理由”一致。
- **反方（回合/军团/战役）**：FMG 的军团战斗以 8 s tick、6 tick 一回合，将军每回合选 17 种战术、营每 tick 行动，开战前排练 ≤360 tick（`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`）；Widelands 的 `Battle::calculate_round` 是回合式、伤害在动画结束时统一应用（`13-widelands:src/logic/map_objects/tribes/battle.cc:295`）；Zhulu 的战争只做年度战争分数与结算（`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`）；CDDA 用行动点/回合（`calendar.h:165-290`）。成本与“军队规模”解耦，可解释、可回放、易做战术 AI。
- **适用边界**：个体实时在“同一 `Loaded`/`Settled` 分区内 ≤ 数百战斗单位”可行；万级军队逐个体模拟会让 tick 时间与寻路/伤害事件爆炸（FMG 单 tick ≤51 ms 是 100×60 场地上“营”级而非个体级）；回合/战役结算缺少“这个士兵为什么死”的个体叙事，需要事后回填。
- **裁决建议**：**双轨 + 守恒闸门**（档位由持久模拟状态分区决定，`SHARED_CONTEXT.md` §7 C-03、`CONFLICT_ADJUDICATION.md` §C-03/§D-02；见 §裁决前置）——① `Loaded`/`Settled` 分区且活跃战斗单位 ≤200（被选中/编队/重点标记或聚落近场，均为持久标记、入档；**非镜头**）：LOD2 个体实时，10 tick/s 下每 1–2 tick 结算，使用预算（每 tick ≤1 ms 战斗结算，超出存游标）；② `Periphery` 分区或参战规模超过上限的大规模会战：LOD1 军团（营/团）结算，每“战役回合”= 若干逻辑刻（建议 1 回合 = 现实 1 分钟/游戏 1 小时，按世界时间尺度定），将领每回合一次战术选择（可裁为 6–8 种），营每 tick 或每回合结算伤亡/士气/推进；③ `Background` 分区/国家间战争：LOD0 年度战争分数 + 和谈，不跑战场；④ 升降：仅由 `SimZone` 逻辑边界触发（回放/联机锁定同一档位）；军团→个体时按“兵种构成 × 存活比例 × 装备质量”物化，个体→军团时按“存活数/平均伤势/士气”合并并校验 `closing == live`。**禁止**同时用两套结果写同一场战斗；**镜头移动不得改变任何一方的档位**。

### 冲突 3：伤害管线——事件链（可拦截/可中继）vs 直接扣血

- **正方（事件链）**：SS14 四段事件把“可否决、装备改写、施加、变更通知”分开（`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`），`DamageSpecifier.ApplyModifierSet` 先减 `FlatReductions`（不低于 0）再乘 `Coefficients`，负值（治疗）原样保留（`Content.Shared/Damage/DamageSpecifier.cs:126`）；`HealDistributed/HealEvenly` 按伤害类型分摊/均摊（`DamageableSystem.API.cs:177`）。扩展性最好。
- **反方（直接扣血）**：Widelands `Battle::calculate_round` 算完 `damage_` 直接存到 `pending_damage`（`battle.cc:295`）；Goblin Camp `NPC::Damage` 内联抗性、状态效果、喷血、Gib、点燃（`09-goblin-camp:Source/Entity/NPC.cpp:2363`）；Ashfolk `needs.ts` 直接 `person.health -= ...`；DwarfCorp `DoDamage` 直接分发。代码短、无分配、易调试。
- **适用边界**：事件链在 C# 事件总线上有装箱/委托/字典枚举成本（SS14 `DamageSpecifier` 用字符串键字典且 `ApplyModifierSet` 每次 new）；直接扣血把“护甲/免疫/反伤/吸血/受击效果/死亡原因”散落各处，新增装备就要改多处。
- **裁决建议**：**采用“数据化的四阶段管线”，但不采用动态事件对象**——在 Rust 内核用固定枚举/位掩码 + `SmallVec` 批处理：`Pre`（返回 `Cancel/Modify`，查免疫/闪避/护盾）→ `Modifier`（按目标装备槽/状态/地形依次应用 `Flat/Coeff/Set`，输出 8 通道定点数组）→ `Apply`（按部位/容器白名单过滤、clamp、写 health/hediff）→ `Post`（把 `DamageOutcome` 写入 `EffectQueue`：出血、疼痛、仇恨、死亡、事件史、士气）。派生系统只读 `Post` 结果，不直接改伤害。LOD1 军团跳过 `Pre/Modifier` 明细，直接用聚合公式 + 1 个 `Post`（伤亡/士气）。锚点：`DamageSpecifier.cs:126` 的 Flat→Coeff 顺序、`DamageableSystem.Events.cs:251` 的可取消前置、rim-rs `apply_damage` 的部位/过杀分支（`health.rs:773`）。

### 冲突 4：物品模型——资源计数/聚落库存 vs 实体物品+递归容器

- **正方（资源计数）**：Ashfolk `Tribe.stock` 19 种资源 + 仓库容量/腐烂系数（`01-ashfolk:src/simulation/society/stock.ts:11-15`）；Widelands 的 ware 虽在旗/建筑上有实体，但经济层用 `Request/Supply/Transfer` 与目标库存（`13-widelands:src/economy/economy.h:57-110`）；WorldBox 的物品/建筑库多为模板与计数（`32-worldbox-mcp:docs/game-api-notes.md:151-183`）；Mindustry 的 `Consume` 直接按物品/液体计数消耗（`12-mindustry:core/src/mindustry/world/blocks/production/Consume.java:8-62`）。性能与存档最简单。
- **反方（实体物品 + 容器）**：CDDA `item` + `item_contents`/`item_pocket` 递归 + `item_location` 路径（`18-cataclysm-dda:src/item_pocket.h:37`）；SS14 `Solution` 挂实体、`SolutionManagerComponent` 管理多溶液（`14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28`）；rim-rs 物品堆栈 + 预留/目的地（`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`）；KeeperRL 物品有 owner、装备槽、价值分（`07-keeperrl:minion_equipment.cpp:309`）。玩法表达力最强（偷窃、搬运、装备、容器、品质）。
- **适用边界**：全实体物品在 10⁴ 规模下，AI 每次扫描物品会爆炸（rim-rs `try_issue_job` 全量过滤物品是反例）；递归口袋带来 O(嵌套深度) 查询与路径失效；纯资源计数无法表达“某件传家宝/掉落物/装备”。
- **裁决建议**：**双轨制**——① 聚落/城市/王国：资源账本 `Stock { counts: [i32; N], capacity, spoilage }` + 目标库存（阈值），建筑/制造/贸易都读账本；② 实体物品只给“装备、掉落物、任务物、神器、可交互容器”四类，`ItemDef` 稳定字符串 ID + `ItemId` 单调 ID + 位置枚举（`Ground(cell)`/`Carried(actor)`/`Equipped(actor,slot)`/`Container(item)`），容器最多 2 层；③ 物品索引：按 `ItemDef` 建 `Vec<ItemId>` 倒排 + 按格空间桶，AI 寻物先查账本/倒排，不扫全表；④ 预留用 `Reservation { item, actor, ttl_ticks }`，先匹配后移除（反例：Porcupine `JobQueue.GetJob` 先 `RemoveAt` 再判断会静默丢任务，`JobQueue.cs:114-153`）。**不做** CDDA 式任意递归口袋。

### 冲突 5：建造模型——瞬时/预扣一次性 vs 蓝图-工地-阶段图

- **正方（瞬时/预扣）**：Ashfolk `startBuilding` 一次性扣全部成本、清植物、整平，之后 `BuildJob` 只累计进度（`01-ashfolk:src/simulation/society/construction.ts:36`）；KeeperRL 任务创建即预扣、取消退回（`07-keeperrl:collective.cpp:1196-1250`）；Goblin Camp 建造/生产拆成 Pickup 前置子作业（`09-goblin-camp:Source/Mechanism/Construction.cpp:795-866`）；DwarfCorp 任务/规划服务驱动 `PlaceObject/BuildZone`。实现简单、不会出现“材料永远运不到”。
- **反方（蓝图/工地/状态图）**：SS14 `Construction Graph` 节点/边/条件/步骤，可表达任意复杂建造（`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`）；Citybound `Gesture→Plan→PlanResult→[Destruct,Morph,Construct]` 动作组，施工一次领一组（`19-citybound:cb_planning/src/construction/mod.rs:136`）；rim-rs 蓝图/框架成本 + `EnrouteManager` 在途资源 + 建造 giver；Widelands `ConstructionSite` 每步 30 s、材料从旗上取（`13-widelands:src/logic/map_objects/tribes/constructionsite.cc:602`）；CDDA 长动作 `activity_actor` 可序列化、跨 tick 恢复。可观察、可中断、可撤销、可多阶段。
- **适用边界**：状态图对每个“小棚屋”都上会带来配置与运行成本；一次性扣费若没有预留/退款，多个工地会同时花同一笔资源（KeeperRL 的预扣正是为解决此问题）；无工地的“瞬间建成”会让建造职业与搬运工无活可干。
- **裁决建议**：**三档建造**——① LOD0 文明/城市：成本 + 时间 + 完成事件（无工地）；② LOD1 聚落 AI：规划器（有序列表 + 目标库存/储蓄目标 + 选址评分 + 停滞让位）+ 预扣成本 + 简化工地（1 阶段，需要搬运工送材料或直接扣账本）+ 进度；③ LOD2/玩家：3–4 阶段工地（地基→框架→封顶→启用），材料预留（`Reservation`）+ 交付 + `BuildJob` 进度，可暂停/取消/退款；④ 特殊建筑（奇观、船只、机器、飞船）才用数据化“建造状态图/部件安装”，列为 Should。参考 Ashfolk 的规划器顺序/储蓄目标/36 次选址/停滞 1.5 天 + KeeperRL 的预扣/退款 + rim-rs 的在途资源 + SS14 的节点/边语义。

### 冲突 6：制造规则——固定配方表 vs 程序 DSL/组合器

- **正方（固定配方表）**：Ashfolk `CRAFT_ORDER` + `isWanted` 目标库存 + `recipes.ts`（`01-ashfolk:src/simulation/society/workshops.ts:19,45-70`）；DwarfCorp 工坊 `Workshop` 输入槽→加工时间→输出槽（`10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288`）；KeeperRL `Workshops` 队列 + `prodMult`（`07-keeperrl:workshops.cpp:53-137`）；Mindustry `Consume` 组合（`12-mindustry:core/src/mindustry/world/blocks/production/Consume.java:8-62`）。可校验、可预测、性能可控。
- **反方（程序 DSL/需求表达式）**：Widelands 生产建筑用 Lua 指令 `consume=/produce=/callworker=/return=` 定义，由 `ProductionProgram` 解析为 C++ `Action`（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1410`）；CDDA `Requirement = AND-of-OR` + 分步配方 + 工具/助手乘数 + 批量折扣（`18-cataclysm-dda:src/recipe.cpp:166`）；KeeperRL `Effect` 107 变体组合子。表达力强，能写“先把木头锯成板，再用板+钉做桶”。
- **适用边界**：图灵完备脚本在热路径不可控（Widelands 把解释器留在 C++、脚本只描述步骤）；纯固定配方难以表达替代材料/多步/条件；CDDA 的需求系统字段多、缓存可用性状态复杂。
- **裁决建议**：**采用数据化 `RecipeDef`（非脚本）**：`inputs: [Ingredient { any_of: [ItemStack], consume: bool }]`（AND-of-OR 的简化）、`tools: [TagReq]`、`station: BuildingKind`、`time_ticks: u32`、`outputs: [ItemStack]`、`byproducts: [(ItemId, Q12)]`、`batch: Option<BatchRule { linear | logistic }>`、`skill: Option<SkillReq>`；多步生产用“中间物品 + 多个 RecipeDef”表达（锯木→木板→桶），不引入脚本；程序 DSL 列为 Nice（Mod 高级生产）。效率 = `min(输入满足率, 电力/燃料满足率, 工位可用率) × 技能因子 × 环境因子 × 士气因子`（Mindustry 两级效率取最小 + KeeperRL 多因子）。批量折扣用 CDDA 线性/逻辑斯蒂公式，参数进数据。

### 冲突 7：环境伤害——瓦片级分压/呼吸 vs 房间级大气 vs 格级温度+阈值

- **正方（瓦片级分压/气体）**：SS14 `GasMixture` 摩尔数组 + 体积 + 温度，`BarotraumaComponent` 每秒读环境压力 ≤20 kPa 施加气压伤，`RespiratorComponent` 每 2 s 呼吸 0.5 L、饱和度 5 → 窒息（`14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17`、`Content.Server/Atmos/Components/BarotraumaComponent.cs:12`）。物理最真实，可做气密基地、真空、毒气。
- **反方（格级温度场 + 阈值/状态）**：CDDA 体温只与环境温度/风寒/水温/衣物/饥饿交互（`18-cataclysm-dda:src/character_body.cpp:418`）；rim-rs 温度伤只在 `comfy±10` 外按 60 tick 累积 Hypothermia/Heatstroke（`06-rim-rs:crates/rimworld_sim/src/health.rs:1008-1085`）；Ashfolk 用 `warmth` 0–1 与 `isSheltered`、站火里直接掉血（`01-ashfolk:src/simulation/society/needs.ts:22`）；Porcupine 房间级气体/内能守恒 + 房间对稀疏矩阵传热（`10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:78`、`TemperatureDiffusion.cs:228`）。
- **适用边界**：瓦片级分压需要 9,000 行级系统 + 15 TPS + 3 ms 预算（SS14 大气），对 1024² 主世界过重；房间级需要 BFS 房间识别与气密家具，适合基地/地下城子玩法；格级温度场已在《新世界盒》04 章锁定（`SHARED_CONTEXT.md` A-01/A-02：16 B/格热层注册表、元素层稀疏覆盖），不能重复造。
- **裁决建议**：**主世界沿用 04 章温度/湿度/风场 + 阈值状态**：个体 `thermo{min_c,max_c,comfort}` 与 `comfy±10` 安全区，按 60 tick 累积冻伤/中暑；烟/毒气/瘴气不建气体分压，而是“格级暴露累积”（`exposure: u8` 明确放**状态效果/旁表**——按 64×64 块懒分配或作为个体状态槽计数，**不扩 03 的 4 B `ElemCell`**；A-01/D-01），达到阈值施加 `poisoned/suffocating` 状态；只有“基地/地下城/飞船”子玩法才引入房间级气体（Porcupine 房间模型，且需修正其拆分分气重复、温度矩阵对角错位、传热不守恒等缺陷）。锚点：`06-rim-rs:crates/rimworld_sim/src/health.rs:1008-1085`、`18-cataclysm-dda:src/character_body.cpp:418`、`10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228`。

### 冲突 8：状态效果——硬编码枚举 vs 数据驱动定义

- **正方（硬编码枚举）**：KeeperRL `LastingEffect` 61 枚举硬编码在 C++，带互斥/抑制与 `getAttrBonus/modifyIsEnemyResult/canSee/obeysFormation` 等分支（`07-keeperrl:lasting_effect.h:7`）；Goblin Camp `StatusEffect.cpp:28-310` 硬编码全表（作者 TODO 自认应进数据文件）；Ashfolk 需求/掉血逻辑写在 `needs.ts`。性能好、类型安全、便于写特殊逻辑。
- **反方（数据驱动）**：KeeperRL 的 `Buff` 76 个顶层定义由 `buffs.txt` 驱动，`startEffect/tickEffect/endEffect` + `stacks/efficiencyMultiplier/defenseMultiplier/specialAttr`（`07-keeperrl:data_free/game_config/buffs.txt:1`）；rim-rs `HediffDef` 来自 XML，`capMods` 数据化（`06-rim-rs:crates/rimworld_sim/src/health.rs:571`）；SS14 `EntityEffect`（39 个 System 文件）+ `EntityCondition` + `MinScale/Probability/Conditions`（`14-space-station-14:Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113-135`）；Neighborly 51 条可逆特质（`traits.py`/`effects.py`）。扩展性最好，Mod 可加新状态。
- **适用边界**：纯数据化难以表达“互斥/抑制/状态机切换/特殊 AI 分支”；纯硬编码每加一种状态改多处 C++/TS，且 KeeperRL 的 61 次空循环是性能浪费。
- **裁决建议**：**数据驱动 `StatusEffectDef` + 少量引擎原语**：`id/category/stacking(max_stacks,duration,refresh)/on_apply/tick_effect/on_expire/resist_channel/contagion/dispel_by/visual`；原语闭集（`StatMod(attr, add/mul)`、`DamageOverTime(type, per_tick)`、`Heal`、`MoveSpeed`、`ForbidAction`、`Taunt/Feared`、`ConvertOnExpire`）；互斥/抑制用 `conflicts_with/suppressed_by` 数据字段；特殊逻辑（如 `RAGE` 改敌我判定）用 `special_flag` 枚举 + 引擎分支，而不是脚本。加载期校验 `on_apply` 与 `on_expire` 可逆配对。LOD1 只启用 `panic/plague/morale` 三类。

### 冲突 9：电力/机械网络是否进主世界

- **正方（做网络）**：SS14 电力/管道/设备网络、Mindustry `PowerGraph`、Porcupine `Grid.Tick`、rim-rs 电网都证明“连通分量 + 周期求解”可做且能产生深度（`10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162`、`11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162`、`14-space-station-14:Content.Server/Power/NodeGroups/PowerNet.cs:26`、`12-mindustry:core/src/mindustry/world/blocks/power/PowerGraph.java:216-330`、`06-rim-rs:crates/rimworld_sim/src/sim/power.rs:577-734`）。
- **反方（不做网络）**：Ashfolk、DwarfCorp（电力非核心）、Widelands、FMG、Zhulu、WorldBox 原版都没有逐导线电网；WorldBox 的玩法重心是生物/文明/战争/神力，电力是特定题材（太空站/工厂）的核心而非通用世界模拟核心（`32-worldbox-mcp` 报告未提及电网；`01-ashfolk` 报告明确无此类系统）。
- **适用边界**：做电网需要“节点/连线/端口/拓扑重建/储能/效率”一整套数据与 UI，且只在玩家能摆放导线/建筑时才有意义；上帝视角的大世界若只是“文明等级”驱动，抽象为“城市基础设施等级/覆盖半径”即可。
- **裁决建议**：**M1–M2 不做**；若未来做“机关/奇观/工业时代”，只做“局部网络”（单个建筑群或奇观内部的节点组，规模 ≤256 节点）并采用 Porcupine 集总顺序 + SS14 世代索引；聚落层用“基础设施覆盖（道路/水渠/魔力场）”的格级影响图，不建图。列为 Nice。

### 冲突 10：需求/疾病粒度——个体级 vs 聚落级

- **正方（个体级）**：CDDA 个体体温/湿润/需求/疾病（`18-cataclysm-dda:src/character_body.cpp:418`、`src/character_health.cpp:1849`）；rim-rs 个体 `Needs`/`MoodState`/`Hediff`；Ashfolk 个体 `hunger/warmth/energy`；DwarfCorp 五需求阈值；Goblin Camp 口渴/饥饿/疲劳自动生成内部作业、`hunger>48000` 打断工作甚至同类相食。
- **反方（聚落级）**：Weather 设计研究文档的瘟疫模型是“聚落目标人口 + 传播概率”，每 100 tick 一步，`pop -= (pop - target_pop/2) × base_lethality_speed`，个体级只对具名个体按 `p = infectivity/1000` 标记 `sick`（`synthesis/blueprint/research-weather-disaster-powers.md` §3.9）；`02-gaia-maker` 的瘟疫按格/聚落；`03-worlds` 每格人口群用解析增长；`27-neighborly` 月度步进无个体生理。
- **适用边界**：20 万乡民逐个算需求/疾病不可行；纯聚落级又无法回答“这个猎人为什么死/为什么病”。
- **裁决建议**：**双层桥接**——LOD0/1 聚落维护 `food/water/shelter/health/sickness(SIR)` 统计与粮食缺口；LOD2 具名个体在疫区/饥荒时按概率被标记 `sick/starving`，其死亡写 `DeathCause` 并回写聚落计数；LOD3 英雄走完整个体疾病/医疗。所有个体生死经账本 `closing == live` 校验；事件史记录 `rule_id/cause` 以便“每个生物都有自己的理由”（`research-content-creature-rules.md` CR-16）。

### 回应预扫描的其余相关条目

- **G10（个体代理 vs 格级聚合 vs 混合 LOD）**：本专题裁决与 G10 一致，并按 C-03/D-02 以持久模拟状态分区命名——`Loaded`/`Settled` 分区普通个体 LOD2、`Periphery` 军团 LOD1、`Background` 聚落/国家 LOD0、`Loaded` 分区带持久标记的英雄/首领 LOD3；战斗与健康是本议题在“暴力/生存”维度的具体化（见冲突 1/2/10）。`16-veloren` 的 Loaded/Simulated 双模式只作“离屏代理 vs 完整实体”的参照（其“进入区块才物化”由渲染区块触发，**不采纳**为模拟规则）；`18-cataclysm-dda` 的 `horde_entity` 可作升降级参照；`32-worldbox-mcp` 显示 WorldBox 原版偏个体实时，但 10⁴ 级战争必须补 LOD1。
- **G14（降频/预算）**：健康/需求/腐坏/温度伤按 60/150/200/250/600 刻错峰（rim-rs）；物品按 `processing_speed` 分桶（CDDA）；战斗结算设每 tick 预算（建议 LOD2 近战 ≤1 ms、弹道 ≤0.5 ms、LOD1 战役每回合 ≤2 ms）；工地/工坊只在活跃列表更新；超时存游标（SS14 大气 3 ms 模式，`AtmosphereSystem.Processing.cs:620`）。
- **G07（AI 范式，限战斗决策）**：本专题不裁决个体 AI 总范式，但战斗决策建议用 KeeperRL 的“效用/评分 + 权重剪枝 + 小决策树”（`monster_ai.cpp:1224`、`:384`），不用 HTN/行为树；军团将领用 FMG 的“每回合评估 + 选战术”纯函数/表，不用 GOAP。
- **G21（严格校验）**：`DamageTypeDef/StatusEffectDef/ItemDef/RecipeDef/BuildingDef/EquipmentDef/BodyPlanDef` 全部走 `deny_unknown_fields` + 引用完整性 + 范围校验 + 未读字段报告；反例：`02-gaia-maker` RON 冗余项静默忽略、`10-project-porcupine` 原型失败仍注册、`06-rim-rs` `serde(default)` 当迁移、`07-keeperrl` `check_serial.sh` 只比字段名集合。
- **G17（经济/生产链）**：制造/生产与 T09 的边界——本专题定义“配方/工坊/效率/批量折扣/输入槽”的机制，价格/市场/贸易路线归 T09；建议共享同一份 `RecipeDef` 与资源账本，避免“经济一套物品、制造一套物品”。
- **Top30 坑**：#2 声明字段不接线（Porcupine `NeedState` 死分支、`11-porcupine-fork` `HealthSystem` 与需求/战斗无接线、`10-project-porcupine` `Character.ToJSon` 写错字段）→ 每个字段唯一写入口 + 端到端测试；#3 每 tick 全量扫描 → 活跃集/分桶；#11 预留无协议（Porcupine `JobQueue.GetJob` 先删后判、rim-rs 预留表线性扫描、`AsyncCounter` 无超时）→ 先匹配后移除 + TTL + 预留状态机；#24 每瓦片 GameObject（Porcupine `TileSpriteController`）→ 分块/稀疏层；#30 公式陷阱（Goblin Camp `NPC::Damage:2409` 运算符优先级、DwarfCorp `HoursUnhappyBeforeQuitting` 对比 `TotalMinutes`、`SatisfyTirednessTask` 查 Hunger、`StatAdjustment.operator+` 写错字段）→ 单测覆盖边界值 + 属性测试 + 统一单位。

## 算法与数据结构速查

> 以下伪代码/公式均标注来源；`Q12` 表示定点整数（1.0 = 4096），与《新世界盒》02 章定点铁律一致。所有 `stream(seed, sys, entity, tick, salt)` 指无状态确定性随机。

### P1 伤害四段管线（SS14 事件链的定点/枚举版，推荐《新世界盒》形态）

```rust
// wb_world::combat::damage —— 输入：DamageEvent；输出：写入 EffectQueue，不直接改世界
pub struct DamageEvent {
    pub source: Option<EntityId>,
    pub target: EntityId,
    pub amounts: [i32; 8],       // 8 通道：bash/pierce/cut/fire/ice/poison/magic/holy（Q12）
    pub flags: DamageFlags,      // ignore_resist / ignore_armor / environmental / overkill_ok ...
    pub cause: DamageCause,      // Weapon(ItemId) / Hazard(HazardId) / Fall / Starvation ...
    pub tick: u64,
}

pub fn apply_damage(w: &mut World, ev: DamageEvent, out: &mut EffectQueue) {
    // 1) Pre：可否决（免疫/闪避/护盾/剧情保护），返回 Cancel 则整个事件结束
    let mut pre = PreDamage { target: ev.target, source: ev.source, amounts: ev.amounts, cancelled: false };
    w.emit_pre_damage(&mut pre);
    if pre.cancelled { return; }

    // 2) Modifier：目标装备槽 → 状态效果 → 地形/天气；Flat 先减（>=0）再 Coeff 乘（负值治疗原样保留）
    let mut dmg = pre.amounts;
    if !ev.flags.contains(DamageFlags::IGNORE_RESIST) {
        for slot in w.equipment_slots(ev.target) { dmg = apply_mod_set(dmg, w.armor_mods(slot)); }
        for eff in w.active_effects(ev.target) { dmg = apply_mod_set(dmg, eff.damage_mods()); }
        dmg = apply_terrain_weather_mods(w, ev.target, dmg);
    }
    if ev.flags.contains(DamageFlags::IGNORE_ARMOR) { /* 跳过护甲，仅保留抗性/治疗 */ }

    // 3) Apply：按部位/容器白名单过滤 + clamp + 写入 health/hediff
    let body = w.body_plan(ev.target);                 // LOD2 四区段 / LOD3 部位树
    let part = choose_part(w, ev.target, &body, ev.source, ev.tick); // 按 coverage 加权
    let outcome = write_damage(w, ev.target, part, &dmg, ev.cause);

    // 4) Post：只入队，不直接改世界；commit 阶段串行应用
    out.push(Effect::DamageApplied { target: ev.target, source: ev.source, part, outcome, cause: ev.cause });
    if outcome.dead { out.push(Effect::Died { target: ev.target, cause: ev.cause }); }
    if outcome.downed && !outcome.dead { out.push(Effect::Downed { target: ev.target }); }
}
```

- 来源与参数：`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`（Before/Modify/Dealt/Changed 四段）、`Content.Shared/Damage/DamageSpecifier.cs:126`（`ApplyModifierSet`：正值先减 `FlatReductions` 不低于 0 再乘 `Coefficients`，负值原样保留）、`Content.Shared/Damage/Systems/DamageableSystem.API.cs:177`（治疗按类型分摊/均摊）、`06-rim-rs:crates/rimworld_sim/src/health.rs:773`（部位选择/过杀保护）、`09-goblin-camp:Source/Entity/NPC.cpp:2363`（抗性缩放）。
- 复杂度：O(8 × 装备槽 + 状态数 + 部位数)；Q12 定点避免浮点漂移；`EffectQueue` 用 `SmallVec<[Effect; 8]>` 避免堆分配。稳定性注意：负伤害（治疗）不参与 Flat/Coeff 减伤；`amounts` 总和为 0 不代表无效果（一边受伤一边治疗），需按通道判断。

### P2 命中/闪避/护甲/过杀公式（Widelands + rim-rs + Goblin Camp）

```
// (a) Widelands 回合式简化决斗：deterministic_rand = stream(seed, SysCombat, attacker, tick, salt) % 100
first_strikes = !first_strikes
hit = rand100()
if hit >= defender.evade:                       # evade ∈ [0,100)
    attack = attacker.min_attack + rand_int(0, attacker.max_attack - attacker.min_attack)
    damage = attack - (attack * defender.defense) / 100
else:
    damage = 0

// (b) rim-rs 阈值式护甲：r = max(rating - penetration, 0)，roll ∈ [0,1)
if roll < r * 0.5:        dmg = 0                    # 弹开
elif roll < r:            dmg = round_half_even(dmg * 0.5); if dmg_type == Sharp: dmg_type = Blunt
else:                     dmg = dmg                  # 穿透

// (c) rim-rs 过杀保护（非核心外部位，dmg >= hp 时）
p_destroy = clamp((dmg - hp) / max_health, 0, 1)
if rand() < lerp(overkill_min, overkill_max, p_destroy): destroy_part(part)
else: dmg = hp - 1                                   # 避免轻伤一击断肢

// (d) 远程命中（rim-rs）：distance ∈ (3,12,25,40] 分段线性插值 accuracy，clamp 0.01..1
hit = weapon_hit_factor(dist, weapon) * shooter_factor * size_factor * cover_factor * light_factor * weather_factor
```

- 来源：`13-widelands:src/logic/map_objects/tribes/battle.cc:295`；`06-rim-rs:crates/rimworld_sim/src/health.rs:1161`（`apply_armor`）、`:857-868`（过杀保护）；`crates/rimworld_sim/src/ranged.rs:105`（距离段）；`09-goblin-camp:Source/Entity/NPC.cpp:2260`（`Random(99) < DODGE`）。
- 参数范围：`evade/defense/rating` 用 Q12 或百分比整数；`roll` 用 `u32` 高 16 位；Widelands 的 `damage` 可能为负，需 clamp 到 0；rim-rs 的 Sharp→Blunt 转换需在护甲结算后、部位伤害前完成。

### P3 部位健康/能力/疼痛/出血（rim-rs 的 LOD3 裁剪版）

```
part_health(part) = max(0, max_health(part) - Σ injury.severity)      # 不可摧毁部件至少 1
frac = 1 - part_health(part) / max_health(part)
part_eff(part) = 0 if parent_missing(part) else
                 1 if (parent is None) else inverse_lerp(0.1, 1.0, frac)   # 外层有父：损失被放大

capacity(cap):
  base = worker_level(cap)                      # 由 Consciousness/BloodPumping/Breathing/... 组合
  for h in hediffs: base = apply(base, h.stage.cap_mods)   # offset 相加、postFactor 连乘、setMax 取最小
  if !can_be_awake(): return 0
  return clamp(round_to_0.01(base), def.min_value, def.max_value)

can_be_awake = Consciousness >= 0.3
downed = pain >= pain_threshold || !can_be_awake() || !can_move()
dead   = has_lethal_hediff() || any_lethal_flesh_cap_lost()
         || core_part_eff <= 0.0001 || total_injury_severity >= 150 * health_scale
pain_total = clamp(Σ(stage.pain_offset + injury.severity * pain_per_severity / health_scale)
                   + fresh_missing_part_penalty, 0, 1)
bleed_rate = unbandaged && before_stop_time ? severity * bleed_rate * part.bleedRate * factor : 0
```

- 来源：`06-rim-rs:crates/rimworld_sim/src/health.rs:193`（`part_health`）、`:571`（`capacity`）、`:335-373`（`pain_total`）、`:394-420`（`bleed_rate`）、`:476-489`（失血死亡时间 `(1-bloodLoss)/bleedRate*60000`）、`:620-646`（死亡判定）。
- 复杂度：O(hediffs + 部位数)；每 60 tick 处理出血/温度伤、200 tick comp、600 tick 愈合；`state_key` 结构化摘要只在变化时更新 downed/dead。稳定性注意：失血→伤害→更多失血是反馈环，必须“每周期只按当前伤害加一次出血”且低于阈值才治疗（SS14 深挖同样提醒，`DEEP_DIVE_content_subsystems.md` §4.5）。

### P4 体温/需求/疾病（CDDA 快慢分层 + Ashfolk 标量版）

```
// 体温一阶收敛（CDDA）
T_conv = 19°C(awake) or 31°C(sleep)
       + (4 * min(met_rate, 1) - 4)          # 饥饿修正
       + drowsy + sunlight(≤ +3) + BMI + windchill/water_temp
T_new = T_old + (T_conv - T_old) * (1 - exp(-0.002))
档位: 28°C 冻僵 / 31 很冷 / 34 冷 / 37 正常 / 40 热 / 43 很热 / 46 极热 → 状态效果与冻伤计时

// 疾病（CDDA）
disease_rarity = 2^(lifestyle/50) + 2 + env_resist^0.3      # lifestyle 来自 7 日健康均值
incubation = rand(18h, 36h); flu_duration = rand(3,10)d; cold_duration = rand(1,14)d

// 标量需求（Ashfolk，LOD2 简化）
hunger += (seconds / 240) * (adult ? 0.95 : 0.75) * rules.hungerRate
sleep: energy += 2.8/day when sleeping else -1/day
if hunger > 0.95: health -= (seconds/240) * STARVATION_DAMAGE
if warmth < 0.06: health -= days * FREEZING_DAMAGE_PER_DAY
if standing_in_fire: health -= seconds * 0.12 * (0.5 + fire_intensity)
if well_fed && warm: health = min(1, health + days * HEALING_PER_DAY)
death_cause = weakest_need()                  # 饥饿/寒冷/火/战斗/年老...
```

- 来源：`18-cataclysm-dda:src/character_body.cpp:418`（`update_bodytemp`）、`:126`（湿润）、`src/character_health.cpp:1849`（`get_sick`）、`:1422`（`update_needs` 每 5 分钟）；`01-ashfolk:src/simulation/society/needs.ts:22`（`updateNeeds`，`STARVING=0.95`、`NEED_SECONDS=240`）。
- 单位与注意：CDDA 以 6 秒回合、5 分钟需求、日级健康为尺度；《新世界盒》10 tick/s、1 格=4 m，需把“日/小时”换算成 tick（如 1 游戏日 = N tick，见 05 章时间尺度），所有速率改为 `Q12 per tick` 或 `per day` 的定点增量；体温收敛系数与阈值档位保留，但绝对值可按 04 章温度单位重标。

### P5 战斗 LOD 与军团回合（FMG/Widelands/Zhulu 的《新世界盒》化）

```
enum SimZone { Loaded, Settled, Periphery, Background }   // 持久模拟分区，随存档保存（C-03/D-02）
enum CombatLod { None, Army(LOD1), Skirmish(LOD2), Hero(LOD3) }

fn combat_lod(zone: SimZone, focus: Option<FocusMark>) -> CombatLod {
    match zone {
        Loaded   => if focus.is_some() { Hero } else { Skirmish },  // 被选中/编队/重点标记 → LOD3；其余 Loaded 个体 → LOD2
        Settled  => Skirmish,                                       // 聚落核心/常规区 → LOD2
        Periphery => Army,                                          // 边缘/低活跃 → LOD1
        Background => None,                                         // 远区聚合 → LOD0（年度战争分数，不跑战场）
    }
}   // 镜头不参与判定；档位只在逻辑刻边界（如每 1 游戏小时/分区评估相位）更新

// 每 tick 调度
for battle in active_battles:
    match battle.lod:
      Army:
        if tick % round_ticks == 0:               # 回合边界（建议 60–600 tick，可配）
            general_eval(battle)                  # 每回合一次：战力比/地形/士气/补给/援军 → 选战术（6–8 种）
            resolve_army_round(battle)            # 营/团级：伤亡 = f(兵力, 兵种克制, 战术, 地形, 士气, 随机骰)
            apply_casualties_to_ledger(battle)    # 写回聚落/军团账本；closing == live 校验
            push_history_events(battle)           # 战报/阵亡/占领 → 事件史（带 rule_id/cause）
      Skirmish:
        budget_until = now + COMBAT_BUDGET_US   # 建议 1000 µs/tick
        for u in active_combatants(battle) while now < budget_until:
            step_unit_combat(u)                   # 移动/选目标/近战或射击/调用 P1
        if now >= budget_until: save_cursor()     # 下 tick 续跑
      Hero:
        step_unit_combat(u) + full_body_health(u) # P3 + 医疗/包扎
```

- 军团回合公式（建议）：`casualty_ratio = clamp(base × (atk_power / def_power)^k × tactic_mult × terrain_mult × morale_mult × (0.5 + rand), 0, 1)`，`base` 与 `k` 进数据；士气 `morale' = morale - casualty_ratio×a - 饥饿/疲劳 + 胜利加成`，低于阈值溃逃；兵力/装备/补给从聚落账本取数（Ashfolk 的 `takeFood` 扣口粮、KeeperRL 的预扣思路）。
- 来源：`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`（8 s tick / 6 tick 一回合）、`docs/domain/battles.md:10,38-40,96,179,266`（骰子/排练/预算）；`13-widelands:src/logic/map_objects/tribes/battle.cc:295`（回合交替/先手）；`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`（战争分数常量 `CityWeight=15/CapitalSwing=20/AnnualTimePenalty=-1`）；`01-ashfolk:src/simulation/society/rivalry/raid-campaigns.ts:273-359`（袭击阶段/关系变化）。
- 升降级守恒：`Army → Skirmish` 物化：按 `regiments[]` 的兵种构成生成个体，`sum(units) == regiment.count`，装备/血量从军团均值 + 个体方差；`Skirmish → Army` 合并：`count' = alive`，`avg_health' = Σ health / alive`，`morale' = f(avg_health, recent_losses)`；任何不守恒必须 `panic!` 并写 `EventLog`。

### P6 物品索引、预留与容器（双轨制）

```
// 聚落资源账本（LOD0/1）
struct Stock { counts: [i32; RES_KINDS], capacity: i32, spoilage: Q12 }
fn consume(stock, recipe.inputs) -> bool       // 先检查全部满足再扣；不足返回 false，不部分扣
fn produce(stock, recipe.outputs, byproducts)

// 实体物品（LOD2/3，仅装备/掉落/任务物/神器）
struct Item { id: ItemId, def: ItemDefId, quality: u8, durability: u16,
              loc: ItemLoc, container: Option<ItemId>, reserved_by: Option<(ActorId, u32 ttl)> }
enum ItemLoc { Ground(Cell), Carried(ActorId), Equipped(ActorId, Slot), Container(ItemId), InTransit(JobId) }

// 索引：按 ItemDefId 的倒排 Vec<ItemId> + 按格空间桶 + 按携带者链表；AI 寻物先查倒排/账本
// 预留：先匹配后移除；TTL 到期或 Job 取消时释放；同一物品最多一个 Reservation
fn reserve(item: ItemId, actor: ActorId, ttl: u32, tick: u64) -> bool {
    if let Some((_, exp)) = items[item].reserved_by { if exp > tick { return false; } }
    items[item].reserved_by = Some((actor, tick + ttl)); true
}
```

- 来源：`01-ashfolk:src/simulation/society/stock.ts:11-15`（19 资源/容量/腐烂系数）；`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:102-164`（120 s TTL `InventoryClaim`）；`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`（预留/目的地）；`18-cataclysm-dda:src/item_pocket.h:37`（递归口袋，仅作对照）；`14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28`（容器=实体、定点容量、唯一变更入口）。
- 复杂度：账本 O(资源种类)；实体物品索引 O(1) 平均查询；容器嵌套 ≤2 层 → O(1) 深度。稳定性注意：`Stock` 用 `i32` 非负断言；`ItemId` 单调不复用（Ashfolk `IdentifierSource` 死亡/销毁不回收 ID，`01-ashfolk:src/simulation/identifiers.ts:1-19`）；TTL 用逻辑刻，不用墙钟。

### P7 建造状态机与配方/效率

```
// 简化工地（LOD1/2）
enum SiteStage { Planned, Foundation, Frame, Roof, Done, Cancelled }
struct ConstructionSite { kind: BuildingDefId, cell: Cell, footprint: [Cell], stage: SiteStage,
                          delivered: [i32; N], required: [i32; N], work_done: u32, work_needed: u32,
                          reserved_cost: [i32; N], builder: Option<ActorId> }

fn plan_building(settlement, def) -> Option<ConstructionSite>:
    if !tech_ok || !can_place(cell) || !can_afford(settlement.stock, def.cost): return None
    stock.reserve(def.cost); return Site{stage: Planned, ...}

fn tick_site(site, tick):
    if site.stage == Planned && all_delivered(site): site.stage = Foundation
    if site.stage in (Foundation, Frame, Roof) && builder_present(site):
        site.work_done += builder.skill_factor * tool_factor * morale_factor
        if site.work_done >= site.work_needed: advance_stage(site)  # 或按 3–4 阶段分段 work_needed
    if site.stage == Done: apply_on_complete_effects(); release_reservations()

// 配方（RecipeDef）与效率
fn craft_tick(workshop, recipe, tick):
    if !inputs_available(workshop, recipe): return Idle
    progress += delta * min(input_ratio, power_ratio, station_ratio)
                * skill_factor * env_factor * morale_factor
    if progress >= recipe.time_ticks: consume_inputs(); produce_outputs(); progress = 0

// 批量折扣（CDDA）
linear:    total = ceil(batch / max_batch) * offset + batch * (time - offset)
logistic:  scale = rsize / 6; total = Σ_{x=0..batch-1} time * (1 - rscale * (2/(1+exp(-x/scale)) - 1))
```

- 来源：`01-ashfolk:src/simulation/society/construction.ts:36`（规划器/一次性扣费/选址/停滞让位）；`07-keeperrl:collective.cpp:1196-1343`（预扣/退款/`onConstructed`）、`workshops.cpp:53-137`（队列/`prodMult=0.15`/效率因子）；`18-cataclysm-dda:src/recipe.cpp:166`（`batch_savings::apply`）；`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`（`updateConsumption`/两级效率取最小）；`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`（状态图）；`19-citybound:cb_planning/src/construction/mod.rs:136`（一次一组动作）。
- 复杂度：工地 O(阶段数)；配方 O(输入种类)；批量折扣 O(batch) 仅玩家批量制造时用。稳定性注意：`work_done/work_needed` 用 `u32` 定点；材料预留与账本必须同一写入口；取消/摧毁时按 `reserved_cost` 退款（KeeperRL `returnResource`），不重复退。

### P8 电力/设备网络（可选，Porcupine 集总顺序）

```
fn grid_tick(grid):
    supply_stable, supply_var = sum_producers(grid)      # 稳定 + 可变
    demand_stable, demand_var = sum_consumers(grid)
    on = min(supply_stable, demand_stable)
    if supply_stable > demand_stable: charge_batteries(min(surplus, battery_cap))
    elif deficit: discharge_batteries(min(deficit, battery_charge))
    for producer in variable_producers: producer.enabled = (demand_var_remaining > 0)
    for consumer in variable_consumers: consumer.efficiency = clamp(on / demand_stable, 0, 1)
    grid.is_operating = on > 0
```

- 来源：`10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162`、`11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162`（每 1 秒 Tick）；`14-space-station-14:Content.Server/Power/NodeGroups/PowerNet.cs:26`（节点组/世代索引，本报告 §3.4）；`12-mindustry:core/src/mindustry/world/blocks/power/PowerGraph.java:216-330`；`06-rim-rs:crates/rimworld_sim/src/sim/power.rs:577-734`。
- 复杂度：O(网络节点数) 每 tick/每秒；拓扑变更 O(边) 重建连通分量。仅局部网络（≤256 节点）建议。

### P9 战斗/伤害预算与分频表（建议值，需 bench 校准）

| 系统 | 分频/错峰 | 单次预算 | 依据 |
|---|---|---|---|
| LOD2 近战/挥砍 | 每 1–2 tick，按 `hash_offset(id)` 错峰到 2 桶 | 每 tick 战斗总预算 ≤1.0 ms；单实体 ≤20 µs | `06-rim-rs:crates/rimworld_sim/src/sim/combat.rs:177`；`14-space-station-14:AtmosphereSystem.Processing.cs:620` 的预算游标 |
| 弹道/投射物 | 每 tick 推进，按 `projectile_interval` 分桶碰撞检查 | 每 tick ≤0.5 ms | `06-rim-rs:crates/rimworld_sim/src/sim/ranged.rs:760-819` |
| LOD1 军团战役 | 每 `round_ticks` 一次（建议 60–600 tick 可配） | 每回合 ≤2 ms；排练模式另设 1.5 s 总预算 | `25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`docs/domain/battles.md:179` |
| 出血/温度伤 | 60 tick（`hash_offset`） | O(hediffs) | `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460` |
| 需求/心情/营养不良 | 150 tick | O(1) | 同上；`needs.rs:12` |
| Hediff comp / 腐坏 | 200 / 250 tick | O(1) | 同上；`sim/rot.rs:8,29-40` |
| 愈合/包扎 | 600 tick | O(hediffs) | 同上 |
| 体温/湿润 | 60 tick（或每 1 秒换算） | O(1) | `18-cataclysm-dda:src/character_body.cpp:418`、`:126` |
| 需求（CDDA 式） | 每 5 分钟游戏时间 | O(1) | `18-cataclysm-dda:src/character_health.cpp:1422` |
| 房间温度均衡 | 120 tick（偏移 7） | O(房间数) | `06-rim-rs:crates/rimworld_sim/src/sim/temperature.rs:294-350` |
| 物品处理（腐坏/倒计时） | 按 `processing_speed` 分桶，每回合取 `ceil(size/speed)` | O(活跃物品/桶) | `18-cataclysm-dda:src/active_item_cache.h:53` |
| 工坊/工地 | 仅活跃列表；空闲 `sleep()` | O(活跃站点) | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:655-672` |
| 装备自动分配 | 每 40 tick（或人口分档 5/10/40） | O(可装备物品) | `07-keeperrl:minion_equipment.cpp:151-165` |

### 参数表（跨项目关键常量速查）

| 参数 | 值 | 来源 |
|---|---|---|
| CDDA 体温档位 | 28/31/34/37/40/43/46 ℃；基准 19（醒）/31（睡）；收敛 `1-exp(-0.002)` | `18-cataclysm-dda:src/weather.h:32`、`src/character_body.cpp:418` |
| CDDA 疾病 | `disease_rarity=2^(lifestyle/50)+2+env_resist^0.3`；潜伏 18–36 h；流感 3–10 d；感冒 1–14 d | `src/character_health.cpp:1849` |
| CDDA 需求更新 | 每 5 分钟；健康日累计、7 日均值 lifestyle | `src/character_health.cpp:1422,1262-1290` |
| rim-rs 温度伤 | 安全区 `comfy±10`；低温 `max(abs(Δ)×6.45e-5, 0.00075)`/60 tick；高温折线 `(0,0)(25,25)(50,40)(100,60)(200,80)(400,100)(4000,1000)` | `06-rim-rs:crates/rimworld_sim/src/health.rs:1008-1085` |
| rim-rs 出血/愈合 | 出血停止 90,000 tick；失血死亡 `(1-bloodLoss)/bleedRate*60000`；愈合 600 tick | `health.rs:394-489,1189-1344` |
| rim-rs 倒地/死亡 | 醒 `Consciousness>=0.3`；死：致命 hediff/核心效率 ≤0.0001/总伤 ≥150×health_scale | `health.rs:605-646` |
| rim-rs 护甲 | `r=max(rating-penetration,0)`；`roll<r*0.5` 零伤；`roll<r` 半伤 | `health.rs:1161-1180` |
| Ashfolk 需求 | `NEED_SECONDS=240`；成人饥饿 0.95、儿童 0.75；饿死阈值 0.95；每日掉血 0.9/0.8、回血 0.5；火伤 0.12×(0.5+强度)/s | `01-ashfolk:src/simulation/society/needs.ts:22` |
| Ashfolk 建造 | `PLANNING_SECONDS=3`；`PLACEMENT_ATTEMPTS=36`；`LONGEST_STALL_DAYS=2.5`；停滞 1.5 天；`BUILDING_GAP=3m`；`CLEARING=4m` | `src/simulation/society/construction.ts:36,114-153` |
| KeeperRL 工坊 | `prodMult=0.15`；`speedBoost` 8 邻域；`skill*0.02`；`HIGH_MORALE=1.3`、`SLOWED=1/1.4`、`SPEED=1.4` | `07-keeperrl:workshops.cpp:53-137`、`collective.cpp:1517-1655` |
| Goblin Camp 战斗 | 闪避 `Random(99)<DODGE`；1/10 磨损；击飞速度 25–44；喷血 `75+damage*20`；Gib 1/10；建筑伤害 斩 0.5/刺 0.25/毒 0.1/其余 1.0 | `09-goblin-camp:Source/Entity/NPC.cpp:2260,2363`、`Construction.cpp:983-1014` |
| Goblin Camp 需求 | 口渴/饥饿/疲劳阈值 15,000/36,000/18,000 tick；`hunger>48000` 打断并同类相食 | `Include/Goblin/Entity/NPC.hpp:41-43`、`NPC.cpp:314-356` |
| Widelands 战斗 | `hit=logic_rand()%100 >= evade`；`attack=min+rand%(1+max-min)`；`damage=attack-(attack*defense)/100` | `src/logic/map_objects/tribes/battle.cc:295` |
| Widelands 建造 | `kConstructionsiteStepTime=30000 ms` | `src/logic/map_objects/tribes/constructionsite.cc:602,679` |
| FMG 战斗 | `TICK_SECONDS=8`；`ROUND_TICKS=6`；最长 600 回合；骰子 `1+(die-3.5)*fortune`（默认 0.2）；排练 ≤360 tick；规划 1.5 s、每回合指挥 100 ms | `src/model/political/battle/battle-scale.ts:3`、`docs/domain/battles.md:10,38-40,179,266` |
| FMG 军团 | `EQUIPMENT=0.365` 人口点/日；`UPKEEP_COST=20`；`FRONT_DEPTH=2`；`RESERVE=0.3` | `25-fantasy-map-generator` 报告 §5.7 |
| Zhulu 战争分数 | `CityWeight=15`；`CapitalSwing=20`；`AnnualTimePenalty=-1`；全面战争：国力点 ≥ 守方×1.5、宣称 ≥2、厌战 <30、近 50 年交战 ≥2 | `Scripts/Domain/WarScoreRules.cs:11`、`ZhuluWarService.cs:1285-1295` |
| DF 需求/属性 | `focus_level` 0..400（满足峰值 400）；未满足 -999；`unit_attribute` 初值 1000/上限 2000 | `df.personality.xml:1411,1484`、`df.creaturebody.xml:2-8` |
| 世界尺度 | 1 格 = 4 m、10 tick/s、1 游戏日需由 05 章定义；`p = v(m/s)/40` 概率门换算 | `synthesis/blueprint/SHARED_CONTEXT.md` A-03 |

## 选型决策树 / 决策矩阵

### 决策树（按项目规模/目标）

```
Q1 是否要做“每个个体可追溯一生”的个体叙事？
├─ 否 → 单标量 health + 资源账本 + 军团回合结算（最小实现：Ashfolk 标量 + FMG 军团）
└─ 是 → Q2 Loaded/Settled 分区内个体规模（持久模拟分区，入档；非镜头）？
        ├─ ≤200 → LOD2 四区段身体 + 状态效果 + 个体实时战斗（rim-rs 裁剪版）
        ├─ 200–2000 → LOD2 + 哈希错峰/分帧预算 + LOD1 军团混合（升降守恒）
        └─ >2000 → LOD1 军团为主，仅 Loaded/Settled 分区与英雄/选中/编队持久标记 LOD2/3（镜头只影响渲染 LOD）
Q3 是否需要玩家逐件管理物品？
├─ 否 → 聚落资源账本 + 目标库存（Ashfolk/Widelands 经济层）
└─ 是 → 资源账本 + 实体物品（仅装备/掉落/任务物/神器），容器 ≤2 层
Q4 是否需要复杂建筑（飞船/机器/奇观）？
├─ 否 → 3–4 阶段工地 + RecipeDef/BuildingDef
└─ 是 → 建造状态图（SS14 Construction Graph）或部件蓝图（CDDA/Porcupine Ship）
Q5 是否需要电力/设备网络？
├─ 否 → 聚落“基础设施覆盖/等级”抽象（M1 默认）
└─ 是 → 局部网络（≤256 节点）连通分量 + 周期集总求解（Porcupine Grid.Tick）
```

### 决策矩阵（按方案 × 维度：✓ 推荐 / ⚠️ 可用但需裁剪 / ✗ 不推荐）

| 方案 | 小规模原型 | 中等单机（1024²/数千个体） | 大规模/多人 | Web/GPU | 主要风险 |
|---|---|---|---|---|---|
| 单标量健康 + 状态效果（Ashfolk/Goblin Camp/DwarfCorp） | ✓ | ✓（LOD2 默认） | ⚠️（LOD0/1 统计） | ✓ | 断肢/失血/器官叙事缺失 |
| 4 区段身体 + 状态效果（rim-rs 裁剪） | ⚠️ | ✓（LOD2） | ⚠️（仅 Loaded/Settled 分区） | ✓ | 需 4 区段 UI/死亡原因映射 |
| 完整部位树 + 能力聚合（rim-rs/CDDA） | ⚠️ | ⚠️（仅 LOD3） | ✗（除非只给英雄） | ✓ | 部位×状态数爆炸、调试黑箱 |
| 器官实体容器（SS14） | ✗ | ✗（除非基地子玩法） | ✗ | ⚠️ | 每实体多器官 + 周期全量遍历 |
| 个体实时近战/远程（rim-rs/Ashfolk） | ✓ | ✓（≤200 战斗单位） | ⚠️（预算+错峰） | ✓ | 万级军队不可行 |
| 回合/军团战役（FMG/Widelands/Zhulu） | ⚠️ | ✓（LOD1） | ✓（LOD0/1） | ✓ | 排练/规划成本、个体叙事缺失 |
| 资源账本（Ashfolk/Widelands 目标库存） | ✓ | ✓ | ✓ | ✓ | 无法表达传家宝/掉落物 |
| 实体物品 + 递归容器（CDDA） | ⚠️ | ⚠️（仅 ≤2 层） | ✗ | ⚠️ | O(嵌套深度)、序列化/迁移复杂 |
| 实体物品 + 扁平位置枚举（本报告建议） | ✓ | ✓ | ⚠️（仅少量实体） | ✓ | 需双轨兑换与索引 |
| 固定配方表（Ashfolk/Mindustry Consume） | ✓ | ✓ | ✓ | ✓ | 多步/替代材料需拆多个配方 |
| 程序 DSL（Widelands production_program） | ✗ | ⚠️ | ⚠️ | ⚠️ | 解析/调试复杂、Mod 难校验 |
| 一次性扣费 + 进度（Ashfolk/KeeperRL） | ✓ | ✓（LOD1） | ✓ | ✓ | 无工地/材料运输 |
| 3–4 阶段工地 + 预留（RimWorld/KeeperRL） | ⚠️ | ✓（LOD2/玩家） | ⚠️ | ✓ | 需预留/退款/搬运 |
| 建造状态图（SS14） | ✗ | ⚠️（特殊建筑） | ⚠️ | ✓ | 配置量大 |
| 电网/设备网络（Porcupine/SS14/Mindustry） | ✗ | ⚠️（局部） | ⚠️ | ⚠️ | 拓扑重建/UI/性能 |
| 瓦片级大气/分压（SS14） | ✗ | ✗（主世界） | ✗ | ⚠️ | 9k 行级系统 + 预算 |
| 房间级大气（Porcupine） | ⚠️ | ⚠️（基地子玩法） | ✗ | ✓ | 房间泛洪/拆分/守恒缺陷 |

## 避坑清单

1. **用 `serde(default)`/缺字段静默忽略当迁移；把 DefId 序列化为表下标** — 现象：Mod/更新后旧档读错物品/怪物；后果：静默坏档。证据：`06-rim-rs` `sim/save.rs:8-10,92-124`；`02-gaia-maker` RON 冗余项静默忽略。规避：版本号 + 显式迁移 + 稳定字符串 ID + 内容指纹。
2. **声明了字段/效果却不接线（死字段、死分支）** — 现象：需求不产生任务、健康系统与战斗无接线、读档不恢复属性。证据：`11-porcupine-fork` `NeedState.cs:19-47`、`Character` 的 `HealthSystem` 与需求/战斗无接线；`10-project-porcupine` `Character.ToJSon` 把 stats 写进 needs；`09-goblin-camp` `Camp::UpdateTier` 只有声明、`Statistics::workshops` 从不递增；`08-dwarfcorp` `SatisfyTirednessTask.cs:35` 查 Hunger 而非 Energy。规避：每个字段唯一写入口 + 端到端测试 + 加载期校验。
3. **每 tick 全量扫描健康/物品/工地/库存** — 现象：tick 时间随实体数线性涨；后果：千级个体即卡。证据：`06-rim-rs` `try_issue_job` 每次全量过滤物品、`pawn(id)` 线性扫描（`work.rs:211-233`、`sim.rs:469-485`）；`09-goblin-camp` 每 tick 线性遍历堆积区（`Game.cpp:942`）；`10-project-porcupine` 每瓦片一个 GameObject（`TileSpriteController.cs:42-61`）；SS14 `PowerNetSystem.cs:292` TODO。规避：分频/错峰 + 活跃集 + 物品倒排/空间桶 + 分块。
4. **预留/共享资源无协议：先删后判、双占用、无超时** — 现象：任务被静默丢弃、两个工人抢同一物品/格、死锁。证据：`10-project-porcupine` `JobQueue.GetJob` 先 `RemoveAt` 再判断（`JobQueue.cs:114-153`）；`PrioritizeJob` 双重占用；`11-porcupine-fork` `Inventory.Claim` 120 s TTL 是正例；`rim-rs` 预留表线性扫描（`reservation.rs:84-124`）。规避：先匹配后移除 + 显式 `Reservation` 状态机 + TTL + 取消释放。
5. **半成品双轨与新旧并存** — 现象：旧字段/旧处理器/旧网格器长期拖累、两套状态效果互不感知。证据：`18-cataclysm-dda` `player_activity` 旧字段与 `activity_actor` 并存（`player_activity.h:54-73`）；`07-keeperrl` 61 种 `LastingEffect` + 76 个 `Buff` 双轨；`20-powder-toy` legacy 双轨；`11-porcupine-fork` 67 TODO/22 FIXME/3 HACK。规避：新功能要么迁移旧字段，要么显式双轨并定退役条件。
6. **公式密集处的单位/优先级/复制粘贴错误** — 现象：小时阈值比较分钟、1/10 限制因运算符优先级失效、属性加错字段。证据：`08-dwarfcorp` `HoursUnhappyBeforeQuitting` 对比 `TotalMinutes`（`DwarfAI.cs:466-467`）、`StatAdjustment.operator+` 把 Charisma 写进 Constitution；`09-goblin-camp` `NPC::Damage:2409` 运算符优先级；`06-rim-rs` `sim/combat.rs:177` 无意义抽签；`21-sandspiel` `rand_int(1)==0` 恒真。规避：统一单位（tick/秒）+ 边界值单测 + 属性测试 + 编译警告。
7. **无意义的抽签/全局随机破坏确定性** — 现象：回放/联机分叉；后果：OOS。证据：`07-keeperrl` 全局 `RandomGen` 按 `time(nullptr)` 播种、不入档；`04-songs-of-foss` 运行期未种子化随机、存档不含 RNG 状态；`23-thrive` Auto-Evo `new XoShiRo256starstar()`；`19-citybound` `thread_rng` 生成内容 ID。规避：所有战斗/掉落/代谢随机走 `stream(seed, sys, entity, tick, salt)`；无意义抽签删掉。
8. **把“造成伤害”写成多处直接扣血** — 现象：护甲/免疫/反伤/死亡原因散落；新增装备要改 N 处；后果：不一致与难测。证据：对照 SS14 四段事件（`DamageableSystem.Events.cs:251`）与 Goblin Camp `NPC::Damage` 内联一切（`NPC.cpp:2363`）。规避：集中 `apply_damage` 管线 + `EffectQueue`；派生系统只订阅 `Post`。
9. **体温/失血反馈环不收敛** — 现象：失血→伤害→更多出血→瞬间死亡；或治疗与伤害抵消导致“总数不变但状态错”。证据：SS14 深挖提醒 `DamageSpecifier.GetTotal()` 总数为 0 不代表无效果（`DamageSpecifier.cs:36-44`）、血液/呼吸/气压互相经 Damageable 耦合有 1–3 秒延迟连锁（`DEEP_DIVE_content_subsystems.md` §4.5）；`18-cataclysm-dda` 体温保留历史单位兼容。规避：每周期只按当前伤害加一次出血；负值/治疗走单独通道；反馈环加“每周期一次 + 阈值”约束。
10. **物品/配方/建筑原型缺少加载期校验** — 现象：拼写错字段静默忽略、字符串函数名运行期才炸、失败原型仍注册。证据：`10-project-porcupine` 原型失败仍注册、`ModsManager.cs:127` 文件名拼写错；`02-gaia-maker` 冗余配置静默忽略；`07-keeperrl` `KeyVerifier` 只比字段名；`06-rim-rs` `COMPATIBILITY TODO` 308 处。规避：`deny_unknown_fields` + 枚举/引用/范围校验 + 未读字段报告 + 构建期 lint。
11. **容器/参数树序列化缺陷** — 现象：多参数家具存档只剩第一个参数、读档属性丢失。证据：`10-project-porcupine` `Parameter.ToJson` 首键即返回（`Parameter.cs:242-255`）；`11-porcupine-fork` 同名缺陷；`10-project-porcupine` `Character.ToJSon` 写错字段。规避：强类型 schema/POCO 分区（Zhulu 快照 v5 反例→正例）+ 读档回归测试。
12. **电力/网络每 tick 遍历全部节点或拓扑变更全量重建** — 现象：导线/管道多时卡顿。证据：SS14 `PowerNetSystem.cs:292` TODO；Porcupine 房间泛洪与温度矩阵重建（`TemperatureDiffusion.cs:156` 重建条件恒真）。规避：节点组/连通分量只在拓扑变更时重建；求解只遍历网络；`sleep()` 空闲网络。
13. **把“每天=一岁”“每回合=6 秒”等时间压缩直接搬进新世界** — 现象：需求/体温/疾病速率错 10–100 倍。证据：`01-ashfolk` `YEARS_PER_DAY=1`（`person.ts:10`）；`18-cataclysm-dda` 6 秒回合/5 分钟需求；FMG 8 秒 tick。规避：在 05 章统一时间尺度表，所有速率以 tick 或 day 的 Q12 定点标注，并写换算注释。
14. **过度使用递归容器/器官容器导致性能与存档灾难** — 现象：背包套包查询 O(深度)、器官每实体多系统、`BodySystem.RelayEvent` 遍历器官。证据：`18-cataclysm-dda` `item_pocket.h:37` 报告明确警告；`14-space-station-14` `DEEP_DIVE_content_subsystems.md` §4.5；`09-goblin-camp` `Tile.hpp:62-63` 每格两个 `std::set`。规避：容器 ≤2 层；器官只给 LOD3；缓存器官列表并置脏。
15. **战斗没有预算/上限/放弃条件** — 现象：一次大规模战斗卡死 tick；或单位无限追击/抖动。证据：KeeperRL `chaseFreeze` 强制冷却 20 tick（`monster_ai.cpp:687`）；FMG 最长 600 回合兜底、排练 360 tick；SS14 大气/寻路/HTN 全部毫秒预算（`HTNSystem.cs:26`、`PathfindingSystem.cs:71,78`）。规避：每 tick 战斗预算 + 游标；追击冷却；战斗回合上限；`max_expansions` 式放弃。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

### Must（P0：M1 前必须落地）

1. **四段伤害管线 + 定点 `DamageEvent`** — 技术方案：`wb_world::combat` 固定枚举 8 通道 `[i32;8]` Q12；`Pre → Modifier → Apply → Post`；`EffectQueue` 批处理；LOD1 走聚合公式。参考：`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`、`Content.Shared/Damage/DamageSpecifier.cs:126`、`06-rim-rs:crates/rimworld_sim/src/health.rs:773`。工作量：2–3 人周；风险：通道/部位定义过早固化（用 `DamageTypeDef` RON 可扩）。
2. **健康 LOD 三档 + 持久模拟分区 + 需求快慢层** — 技术方案：`SimZone { Loaded, Settled, Periphery, Background }`（逻辑规则判定、随存档保存；`FocusMark { actor, kind: Selected|InFormation|Pinned }` 持久标记）→ `HealthLod { Scalar, Regions([i16;4]), Parts(BodyPlanId) }`；`Background/Periphery` → LOD0/1，`Settled/Loaded` 普通个体 → LOD2（四区段 + 标量 + 4–6 个 `StatusEffect` 槽），`Loaded` + 持久标记/英雄标记 → LOD3；**镜头只影响渲染 LOD，不参与模拟档位**（`SHARED_CONTEXT.md` §7 C-03、`CONFLICT_ADJUDICATION.md` §C-03/§D-02）；需求 `hunger/thirst/sleep/warmth/health` 0–1（Q12）+ 阈值迟滞；60/150/600 刻错峰。参考：`01-ashfolk:src/simulation/society/needs.ts:22`、`18-cataclysm-dda:src/character_body.cpp:418`、`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`。工作量：2–3 人周；风险：时间尺度换算错误（写换算表单测）。
3. **数据化 `StatusEffectDef` + 互斥/抑制/可逆校验** — 技术方案：RON 定义 + 闭集原语；`conflicts_with/suppressed_by`；加载期检查 `on_apply/on_expire` 配对。参考：`07-keeperrl:data_free/game_config/buffs.txt:1`、`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28`、`06-rim-rs:crates/rimworld_sim/src/health.rs:571`。工作量：1–2 人周；风险：原语闭集不够用（预留 `special_flag` 枚举）。
4. **物品双轨：资源账本 + 少量实体物品** — 技术方案：`Stock { counts: [i32; N], capacity, spoilage }` + `ItemDef` 稳定 ID + `Item { id, def, quality, durability, loc, reserved_by }`；倒排索引 + 空间桶；`Reservation` TTL；容器 ≤2 层。参考：`01-ashfolk:src/simulation/society/stock.ts:11-15`、`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`、`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:102-164`。工作量：2–3 人周；风险：双轨兑换规则不清（先定义 `to_item/from_item` 两条窄接口）。
5. **配方/建筑原型 + 加载期校验 + 稳定 ID** — 技术方案：`RecipeDef`（inputs any_of、tools、station、time、outputs、byproducts、batch）、`BuildingDef`（footprint、cost、hp、stages、work、tech）、`ItemDef`、`EquipmentDef`、`BodyPlanDef`；`deny_unknown_fields` + 引用/范围校验 + 未读字段报告。参考：`18-cataclysm-dda:src/recipe.cpp:166`、`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`、`14-space-station-14:Content.YAMLLinter/Program.cs:81`。工作量：1–2 人周；风险：schema 过大（先 5 张表）。
6. **建造三档：规划器 + 预扣/退款 + 简化工地** — 技术方案：`plan_building` 有序列表 + 储蓄目标 + 选址评分 + 停滞让位；`ConstructionSite` 阶段机；预扣/取消退款；玩家重点建筑 3–4 阶段。参考：`01-ashfolk:src/simulation/society/construction.ts:36`、`07-keeperrl:collective.cpp:1196-1343`、`06-rim-rs:crates/rimworld_sim/src/construct.rs:35-104`。工作量：2 人周；风险：预扣与账本不一致（单一写入口 + 断言）。
7. **LOD1 军团结算 + 战争分数纯函数** — 技术方案：`CombatLod::Army`（`Periphery` 分区/大规模会战）回合边界（可配 60–600 tick）+ 将领选战术（6–8 种）+ 营级伤亡/士气公式；`WarScoreRules` 纯函数 + `MainReason/DetailedFormula`；事件史写入 `rule_id/cause`；档位只由 `SimZone` 逻辑边界触发、回放/联机锁定同档。参考：`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`13-widelands:src/logic/map_objects/tribes/battle.cc:295`、`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`。工作量：2–3 人周；风险：与 LOD2 个体战斗的守恒闸门（先写 `closing == live` 测试）。
8. **性能纪律：错峰表 + 预算游标 + 物品分桶** — 技术方案：`hash_offset(id, period)`；`FrameBudget`（战斗 1 ms/弹道 0.5 ms/战役 2 ms 可配）；超时保存游标；物品 `processing_speed` 分桶；活跃集。参考：`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`、`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`、`18-cataclysm-dda:src/active_item_cache.h:53`。工作量：1–2 人周；风险：预算过紧导致战斗卡顿（`wb_headless --bench` 校准）。

### Should（P1：M2–M3）

1. **LOD3 英雄部位树 + 医疗步骤** — 技术方案：6–8 部位树 + 能力聚合（意识/移动/操作/呼吸/视觉）+ 出血/疼痛/感染/包扎/治疗；医疗作为长动作（`Activity`）而非瞬间。参考：`06-rim-rs:crates/rimworld_sim/src/health.rs:193,571,773`、`18-cataclysm-dda:src/bodypart.h:198`、SS14 无手术系统的校正（`DEEP_DIVE_content_subsystems.md` §4.1）。工作量：3 人周；风险：部位 UI 与状态爆炸。
2. **远程弹道/掩体/姿态机** — 技术方案：`hit_report` 纯函数 + `Stance(Warmup/Shooting/Cooldown)` + `Projectile` 列表（按 `projectile_interval` 分桶）。参考：`06-rim-rs:crates/rimworld_sim/src/ranged.rs:105`、`sim/ranged.rs:505-760`、`09-goblin-camp` `FlightPath`。工作量：2 人周；风险：LOS/掩体查询成本（用 04 章高度/遮挡或简化 cover 表）。
3. **小队/阵型/士气/追击冷却** — 技术方案：`FighterPosition{Melee,Ranged,Healer}`、简单阵型槽位、`chaseFreeze`、`Squad.orders` 轮转、自动补装。参考：`07-keeperrl:monster_ai.cpp:384,514-668`、`09-goblin-camp:Source/Entity/NPC.cpp:1895-2014`、`01-ashfolk:src/simulation/society/decisions.ts:135`。工作量：1–2 人周；风险：阵型与寻路耦合（先站位后移动）。
4. **装备自动分配与价值分** — 技术方案：槽位/类别约束 + `value = Σ modifiers + weapon_attr` + 每 40 tick 重排。参考：`07-keeperrl:minion_equipment.cpp:309`、`08-dwarfcorp:DwarfCorp/World/Combat/Weapon.cs:14`。工作量：1 人周；风险：价值分导致不合理换装（加入攻速/射程项）。
5. **批量折扣与多因子效率** — 技术方案：CDDA 线性/逻辑斯蒂公式；效率 = min(输入、电力、工位)×技能×环境×士气。参考：`18-cataclysm-dda:src/recipe.cpp:166`、`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`、`07-keeperrl:workshops.cpp:53-137`。工作量：0.5–1 人周；风险：数值平衡。
6. **建筑状态图（特殊建筑/船只/机器）** — 技术方案：`ConstructionGraph { nodes, edges(steps, conditions, completed) }`；初始建造只找路径不检查条件；节点换原型时转移容器。参考：`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`。工作量：2–3 人周；风险：配置量大（只给 5–10 种特殊建筑）。
7. **载具/船只作为多格实体** — 技术方案：单格/多格 `Vehicle { parts, cargo, speed, terrain_mod }`；简化阻力公式；蓝图建造。参考：`18-cataclysm-dda:src/vehicle_move.cpp:121`、`10-project-porcupine:Assets/Scripts/Models/Ships/Ship.cs:289-333`。工作量：2 人周；风险：寻路/碰撞（用多格 footprint 占位）。

### Nice（P2+）

1. **局部电力/设备网络** — 局部节点组 + 集总 `grid_tick`；不做全图电网。参考：`10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162`、`14-space-station-14` §3.4、`12-mindustry` `PowerGraph.java:216-330`。工作量：2–3 人周；风险：拓扑重建/存档。
2. **房间级气体/温度（基地/地下城子玩法）** — 复用 Porcupine 房间模型但先修其缺陷；房间=气体字典+内能+边界缓存。参考：`10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:78`、`TemperatureDiffusion.cs:228`。工作量：3 人周；风险：与 04 章主世界温度场两套账。
3. **军团排练/观战模式** — 开战前在副本上跑候选战术；参考 FMG `docs/domain/battles.md:38-40`。工作量：2 人周；风险：性能。
4. **Mod 生产 DSL/脚本钩子** — 低频脚本回调（事件/条件）而非热路径 VM；参考 Widelands 的“数据 Lua / 行为 C++”分离与 Porcupine 的字符串回调反例。工作量：2 人周；风险：加载期无法校验字符串契约。

## 证据锚点汇总

> 说明：以下锚点均已在 `repos/<project_id>/` 回读对应行/符号确认（行号基于各项目 SUMMARY 所记 commit 快照）；格式 `project_id:路径:行号` + 符号/内容。共 65 条（含 1 条文档站锚点、1 条蓝图研究锚点）。

### 14-space-station-14（9 条）

1. `14-space-station-14:Content.Shared/Damage/DamageSpecifier.cs:26` — `DamageSpecifier` 的 `DamageDict` 字段（`Dictionary<ProtoId<DamageTypePrototype>, FixedPoint2>`）。
2. `14-space-station-14:Content.Shared/Damage/DamageSpecifier.cs:126` — `ApplyModifierSet`：先 `FlatReductions` 后 `Coefficients`，负值（治疗）保留。
3. `14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251` — `BeforeDamageChangedEvent`（可取消前置）。
4. `14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.API.cs:177` — `HealEvenly` 治疗均摊。
5. `14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17` — `BreathVolume`（呼吸节律/窒息）。
6. `14-space-station-14:Content.Shared/Body/Components/BloodstreamComponent.cs:23` — `DefaultBloodSolutionName`（血液=真实 Solution）。
7. `14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28` — `Volume`（`FixedPoint2` 定点容量）。
8. `14-space-station-14:Content.Server/Atmos/Components/BarotraumaComponent.cs:12` — `BarotraumaComponent`（气压伤）。
9. `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` — `UpdateProcessing`（3 ms 预算/游标跨帧状态机）。

### 18-cataclysm-dda（9 条）

10. `18-cataclysm-dda:src/character_body.cpp:418` — `Character::update_bodytemp`（体温一阶收敛）。
11. `18-cataclysm-dda:src/character_body.cpp:126` — `update_body_wetness`（湿润/蒸发降温）。
12. `18-cataclysm-dda:src/weather.h:32` — `BODYTEMP_FREEZING = 28_C`（体温档位常量）。
13. `18-cataclysm-dda:src/bodypart.h:54` — `enum body_part`（legacy 12 部位）。
14. `18-cataclysm-dda:src/bodypart.h:198` — `struct body_part_type`（数据驱动部位定义）。
15. `18-cataclysm-dda:src/character_health.cpp:1849` — `Character::get_sick`（疾病概率/潜伏）。
16. `18-cataclysm-dda:src/character_health.cpp:1422` — `Character::update_needs`（5 分钟需求）。
17. `18-cataclysm-dda:src/recipe.cpp:166` — `batch_savings::apply`（线性/逻辑斯蒂批量折扣）。
18. `18-cataclysm-dda:src/active_item_cache.h:53` — `class active_item_cache`（按 `processing_speed` 分桶轮转）。
19. `18-cataclysm-dda:src/vehicle_move.cpp:121` — `vehicle::slowdown`（空气/水/滚动阻力与打滑）。
20. `18-cataclysm-dda:src/item_pocket.h:37` — `class item_pocket`（递归口袋/容器）。

### 07-keeperrl（5 条）

21. `07-keeperrl:monster_ai.cpp:1224` — `MonsterAI::makeMove`（行为评分 × 权重、支配剪枝）。
22. `07-keeperrl:monster_ai.cpp:384` — `Fighter::getMove`（战斗决策树/阵型/追击冷却）。
23. `07-keeperrl:data_free/game_config/buffs.txt:1` — `"SUPER_BONUS"` 数据驱动 Buff（`startEffect/tickEffect/endEffect`）。
24. `07-keeperrl:minion_equipment.cpp:309` — `MinionEquipment::getItemValue`（装备价值分）。
25. `07-keeperrl:lasting_effect.h:7` — `LastingEffect` 硬编码效果枚举起点。

### 08-dwarfcorp（5 条）

26. `08-dwarfcorp:DwarfCorp/Components/AI/CreatureStats-Status.cs:12` — `Hunger` 等五需求阈值定义。
27. `08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:65` — `Happiness.CurrentValue = 50.0f`（`Happiness=50+ΣThought`）。
28. `08-dwarfcorp:DwarfCorp/World/Combat/Attack.cs:98` — `Attack::DoDamage`（按 `DamageType` 分发）。
29. `08-dwarfcorp:DwarfCorp/World/Combat/Weapon.cs:14` — `class Weapon`（`AttackMode`/伤害/射程）。
30. `08-dwarfcorp:DwarfCorp/Components/AI/Health.cs:10` — `class Health : GameComponent`（`HitPoints`，低于 0 死亡）。

### 13-widelands（4 条）

31. `13-widelands:src/logic/map_objects/tribes/battle.cc:295` — `Battle::calculate_round`（命中/闪避/攻防公式）。
32. `13-widelands:src/logic/map_objects/tribes/soldier.h:65` — `class SoldierDescr`（四维战斗属性）。
33. `13-widelands:src/logic/map_objects/tribes/soldier.cc:372` — `Soldier::set_health_level`。
34. `13-widelands:src/logic/map_objects/tribes/constructionsite.cc:602` — `ConstructionSite::get_building_work`（30 s 施工步）。

### 06-rim-rs（7 条）

35. `06-rim-rs:crates/rimworld_sim/src/health.rs:773` — `apply_damage`（部位选择/过杀保护）。
36. `06-rim-rs:crates/rimworld_sim/src/health.rs:1161` — `apply_armor`（阈值式护甲/Sharp→Blunt）。
37. `06-rim-rs:crates/rimworld_sim/src/health.rs:571` — `capacity`（能力聚合 + `capMods`）。
38. `06-rim-rs:crates/rimworld_sim/src/health.rs:193` — `part_health`。
39. `06-rim-rs:crates/rimworld_sim/src/combat.rs:167` — `dodge_chance`。
40. `06-rim-rs:crates/rimworld_sim/src/ranged.rs:105` — `weapon_hit_factor` 距离段插值。
41. `06-rim-rs:crates/rimworld_sim/src/sim/combat.rs:177` — `ChooseMeleeVerb` 的地形工具抽签（复刻原游戏）。

### 01-ashfolk（4 条）

42. `01-ashfolk:src/simulation/society/needs.ts:22` — `updateNeeds`（0–1 需求/饥饿/冻伤/火伤/回血）。
43. `01-ashfolk:src/simulation/society/decisions.ts:135` — `reactToDanger`（危险反射/任务打断）。
44. `01-ashfolk:src/simulation/society/construction.ts:36` — `planConstruction`（规划器/扣费/选址/停滞）。
45. `01-ashfolk:src/simulation/identifiers.ts:1-19` — `IdentifierSource` 单调 ID（不回收）。

### 09-goblin-camp（4 条）

46. `09-goblin-camp:Source/Entity/NPC.cpp:2260` — `NPC::Hit`（闪避/磨损/击飞）。
47. `09-goblin-camp:Source/Entity/NPC.cpp:2363` — `NPC::Damage`（抗性缩放/喷血/Gib/点燃）。
48. `09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28` — `StatusEffect` 构造（效果表字段）。
49. `09-goblin-camp:Source/Mechanism/Construction.cpp:983-1014` — 建筑伤害类型系数与耐久归零处理。

### 10-project-porcupine / 11-porcupine-fork（4 条）

50. `10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:78` — `SetGas`（房间气体字典）。
51. `10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228` — `UpdateTemperature`（房间对传热）。
52. `10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162` — `Grid::Tick`（集总产需/储能/效率）。
53. `11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162` — `UtilityGrid::Tick`（每秒求解）。

### 其他项目（9 条）

54. `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950` — `updateConsumption`（输入/电力/效率）。
55. `25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3` — `TICK_SECONDS = 8`。
56. `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11` — `WarScoreRules` 纯函数战争分数。
57. `36-df-structures:df.unit.xml:1853` — `body_part_status` 位域（着火/缺失/器官/肌肉/骨骼/皮肤/神经）。
58. `36-df-structures:df.personality.xml:1411` — `focus_level` 0..400（需求满足峰值）。
59. `36-df-structures:df.creaturebody.xml:2` — `unit_attribute`（初值 1000/上限 2000）。
60. `24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:105` — 攻击颜色/食物链矩阵入口。
61. `15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23` — `## The construction graph`。
62. `19-citybound:cb_planning/src/construction/mod.rs:136` — `impl Temporal for Construction`。
63. `32-worldbox-mcp:docs/game-api-notes.md:15` — `## World singleton`（WorldBox 对象模型）。
64. `02-gaia-maker:src/planet/tile_event.rs:162` — `tile.biomass`（格事件/灾害旁证）。
65. `synthesis/blueprint/research-content-creature-rules.md:113-157` — 生物 12 组字段表（含 `hp/armor/attack/needs/thermo` 等，本专题 Schema 建议的对照）。

## 覆盖缺口与置信度

- **WorldBox 内部战斗/装备/背包/建造规则**：仅来自 `32-worldbox-mcp` 的第三方反射笔记（`docs/game-api-notes.md:15-183`），其自述“非权威”，且 `Actor` 的装备/背包/战斗属性细分标为未知；`BaseStats` 只有“生命/伤害等”笼统描述。**置信度：低-中**。本专题对 WorldBox 的引用仅用于“对象模型/双层注册表/实时群体战”的方向判断，不把具体公式归因于 WorldBox。
- **FMG 战斗核心**：`general.ts`（3118 行）、`battlefield.ts`（1824 行）未逐行核对；8 s tick/6 tick 回合、17 种战术、排练/预算数字来自 `docs/domain/battles.md` 与报告片段，**置信度：中**（自述性能未复测）。
- **SS14 医疗**：本快照无手术步骤系统（深挖 grep 零命中），只有扫描/低温舱/除颤/监护/简单治疗物品；若自研需要“手术/伤口处理”，无现成锚点，需自建。
- **KeeperRL 工坊/建造数值**：`workshops.cpp`、`collective.cpp` 的关键行来自深挖报告分段精读（未逐行回读全部），`prodMult=0.15`、`speedBoost`、`skill*0.02` 等按报告引用；**置信度：中高**。
- **Goblin Camp 状态效果/需求**：`StatusEffect.cpp`、`NPC.cpp` 已回读关键行；`NPC::Damage:2409` 运算符优先级为静态阅读发现的疑似 bug，未运行验证。
- **CDDA 体温/疾病/容器**：`character_body.cpp:418`、`character_health.cpp:1849`、`recipe.cpp:166`、`active_item_cache.h:53`、`vehicle_move.cpp:121`、`item_pocket.h:37` 已回读；体温公式中的具体修正项（BMI/风寒/水温）来自报告转述，未逐行核对全部系数。
- **rim-rs**：健康/护甲/闪避/远程关键行已回读；`pain_total/bleed_rate/温度伤折线` 的数值来自报告精读段（`health.rs:335-420,1008-1085`），未逐行回读全部；**置信度：高-中**。
- **Widelands 生产程序 DSL / 物流**：`production_program.cc:1231-1410`、`economy.cc` 来自报告与深挖，本专题只取“DSL 描述步骤 + C++ 解释”的结论；未逐行回读。
- **“战斗结算预算 1 ms / 弹道 0.5 ms / 战役 2 ms”**：为 `[设计建议]`，非实测；需 `wb_headless --bench` 校准（`SHARED_CONTEXT.md` Q6 世界规模/预算未定）。
- **多人/网络下的战斗同步**：本专题未展开；SS14 的预测随机 `PredictedRandom(tick, netEntity, origin)` 与 `NetEntity+tick` 播种可作参考（`14-space-station-14` 报告），但 WorldBox-like 若走权威主机镜像（T14），战斗随机应绑定命令序号/实体 ID 而非 tick（深挖提醒改 tick 率会变）。
- **覆盖缺口**：未深入 `16-veloren` 的 `server/agent/attack.rs` 战斗细节、`17-project-alice` 的 `military.cpp`（11450 行）战斗模型、`23-thrive` 的细胞战斗（与本专题尺度不同）、`27-neighborly` 无战斗/物品系统（仅作社会侧旁证）、`w06-modloader-wiki` 的装备页仅 19 行且自述未完成。

## 详实附录索引

- 主报告：`synthesis/themes/15-combat-health-items-building.md`（本文件；§算法与数据结构速查 P1–P9、§参数表、§证据锚点汇总 65 条）。
- 附录：`synthesis/themes/15-combat-health-items-building.appendix.md` — 补充 Schema（`DamageTypeDef/StatusEffectDef/ItemDef/RecipeDef/BuildingDef/EquipmentDef/BodyPlanDef` RON 草案）、LOD 预算表、逐项目详细参数与反例摘录、锚点核验记录。
- Agent Note：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-15-combat-health-items-building.md`（首选路线、4 组备选对手、后果与重访信号）。
- 引用的项目材料（按项目）：
  - `reports/14-space-station-14/{SUMMARY.md,REPORT.md,DEEP_DIVE_content_subsystems.md,DEEP_DIVE_content_subsystems_part2.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/18-cataclysm-dda/{SUMMARY.md,REPORT.md,DEEP_DIVE_map_perf_data.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/07-keeperrl/{SUMMARY.md,REPORT.md,DEEP_DIVE_ai_ecology_squads.md,DEEP_DIVE_ai_ecology_squads_part2.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/08-dwarfcorp/{SUMMARY.md,REPORT.md,DEEP_DIVE_voxel_plan_ai.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/13-widelands/{SUMMARY.md,REPORT.md,DEEP_DIVE_economy_lua_network.md,DEEP_DIVE_economy_lua_network_part2.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/06-rim-rs/{SUMMARY.md,REPORT.md,DEEP_DIVE_thinktrees_jobs_bevy.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/01-ashfolk/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/32-worldbox-mcp/{SUMMARY.md,REPORT.md,DEEP_DIVE_worldbox_internals_handbook.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/10-project-porcupine/{SUMMARY.md,REPORT.md,DEEP_DIVE_gas_temp_power_lua.md,DEEP_DIVE_gas_temp_power_lua_part2.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/09-goblin-camp/{SUMMARY.md,REPORT.md,DEEP_DIVE_jobs_matching_economy.md,DEEP_DIVE_jobs_matching_economy_part2.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/16-veloren/{SUMMARY.md,REPORT.md,DEEP_DIVE_rtsim_worldsim_economy.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/33-zhulu-rebuild/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/25-fantasy-map-generator/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/15-ss14-docs/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/36-df-structures/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/24-alien/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/12-mindustry/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/19-citybound/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/11-porcupine-fork/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/04-songs-of-foss/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/02-gaia-maker/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/03-worlds/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/17-project-alice/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/23-thrive/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `reports/05-stella-dei/{SUMMARY.md,REPORT.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`
  - `synthesis/blueprint/research-content-creature-rules.md`、`research-content-creature-rules-SUMMARY.md`
  - `synthesis/blueprint/research-weather-disaster-powers.md`、`research-weather-disaster-powers-SUMMARY.md`
  - `synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_PRESCAN.md`、`synthesis/blueprint/SHARED_CONTEXT.md`

