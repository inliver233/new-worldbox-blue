# 专题 15：战斗、健康、物品、制造与建造系统

> 专题定位：从 43 份项目调研中提炼“生物/角色如何受伤、死亡、穿戴、搬运、制造与建造”的可复用机制与性能纪律，并给出《新世界盒》的简化/分层路线 | 核心相关项目：14-space-station-14、18-cataclysm-dda、07-keeperrl、08-dwarfcorp、13-widelands、06-rim-rs、01-ashfolk、32-worldbox-mcp、10-project-porcupine、09-goblin-camp、16-veloren、33-zhulu-rebuild、25-fantasy-map-generator、15-ss14-docs、36-df-structures、24-alien、12-mindustry、19-citybound、11-porcupine-fork | 置信度：高（机制与锚点）；中（WorldBox 内部模型，仅第三方反射笔记）

## 一句话结论

《新世界盒》应采用“LOD 分层健康 + 四段伤害管线 + 个体/军团双轨战斗 + 资源账本与实体物品双轨 + 数据化配方与建造状态机”，把器官/部位级精度只留给近景与英雄，把大规模战争交给确定性军团结算。

## 执行摘要（≤600 字）

**共识**：① 伤害应把“造成”（抗性/护甲/可拦截）与“意味着”（出血、疼痛、死亡、仇恨、事件史）分开，SS14 的 `BeforeDamageChanged → DamageModify → DamageDealt → Changed` 四段管线是最完整范式（`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`）；② 健康不是单一血条：rim-rs 的部位树 + 覆盖率 + 能力聚合 + 过杀保护、CDDA 的 12 部位 + 体温/湿润/疾病、DF 的 `body_part_status` 位域证明“部位 + 状态效果（StatusEffect）”比纯 HP 更有叙事密度（`06-rim-rs:crates/rimworld_sim/src/health.rs:773`、`18-cataclysm-dda:src/bodypart.h:54`、`36-df-structures:df.unit.xml:1853`）；③ 需求与生理必须快慢分层：CDDA 逐回合一阶收敛体温、5 分钟需求、日级健康均值（`18-cataclysm-dda:src/character_body.cpp:418`），rim-rs 用 60/150/200/250/600 刻哈希错峰（`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`）；④ 物品与建造应数据驱动、加载期校验、稳定 ID、预留先行（`14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28`、`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`、`09-goblin-camp:Source/Entity/NPC.cpp:2260`）。

**最大分歧**：健康/战斗粒度（单血条 vs 部位/器官；个体实时逐刻 vs 回合/军团结算）与物品粒度（资源计数 vs 实体物品+递归容器）。**裁决**：按 LOD 分层——LOD0/1 用聚落/军团统计量与单标量健康；LOD2 可见个体用 4 区段身体 + 标量健康 + 4–6 个状态效果槽；LOD3 英雄/首领才启用部位级伤口与医疗；物品用“聚落资源账本 + 少量实体物品（装备/掉落/神器）”双轨，不做递归容器；建造用“资源账本即时扣费（远景）+ 3–4 阶段工地（近景/玩家指令）”。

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

- **结论**：对可见个体，用“少量身体区段 + 每段生命 + 伤情（Hediff/状态效果）”替代纯 HP；用“部位效率 → 能力（意识/移动/操作/呼吸/视觉）→ 倒地/死亡阈值”的聚合链，让断肢、疼痛、失血自然影响行为，而不是写一堆 `if hp<30%`。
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

- **结论**：对玩家看不清的大规模战争，用“将领（每回合一次全局评估与选战术）→ 营/团（每 tick 或每回合执行）→ 战役结果（伤亡、占领、赔款、历史事件）”的 LOD1 结算；战争合法性/分数用纯函数，便于测试与 UI 解释。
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
- **适用条件**：LOD1 聚落用“规划器 + 预扣/成本 + 进度”的简化工地；玩家可见的重点建筑用 3–4 阶段工地（地基→框架→封顶→启用）；状态图/程序化建筑列为 Should/Nice（奇观、船只、机器）。

### 13. 电力/设备网络：只在需要时引入的“连通分量 + 周期求解”

- **结论**：主世界 M1 不需要电网；若做机械/奇观/现代文明，用“节点容器 + 连通分量（节点组） + 每 tick/每秒产需平衡”的轻量模型，不要做逐导线潮流。
- **机制/做法**：Porcupine `Grid.Tick` 把网络视为集总系统：统计稳定/可变生产者与可变消费者 → 按需启停可变输出 → 储能充放 → 计算可变效率 → 置 `IsOperating`；`Utility` 沿邻接 `UpdateGrid` 合并成 `UtilityGrid`（`10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162`、`11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162`）。SS14 电力不在 EntitySystem 每 tick 遍历导线，而是事件驱动拓扑维护 + 每 tick 一次数值求解：`NodeContainer` 持有多个 `Node`，`NodeGroupSystem` 在节点变化时批量 flood fill 形成 `NodeGroup`（`PowerNet/ApcNet/PipeNet`），`PowerNet` 把 Load/Supply/Battery 的 `NodeId(Index,Generation)` 挂进 `PowerState.Network`，再由 `BatteryRampPegSolver` 分层并行求解（`14-space-station-14` 报告 §3.4、`Power/NodeGroups/PowerNet.cs:26`、`Power/Pow3r/PowerState.cs:26,84`）。Mindustry `PowerGraph` 每网络一个 `PowerGraphUpdater` 实体执行 `PowerGraph.update()`（`12-mindustry:core/src/mindustry/world/blocks/power/PowerGraph.java:216-330`）；rim-rs 电网每 tick 网络级能量结算（`06-rim-rs:crates/rimworld_sim/src/sim/power.rs:577-734`）；SS14 文档另给设备网络（`DeviceNetworkPacketEvent(netId,address?,frequency,senderAddress,sender,NetworkPayload data)`）与节点网络（`Node/NodeContainer/INodeGroup`）的字段与事件模型（`15-ss14-docs:src/en/space-station-14/core-tech/device-network.md:5-285`）。
- **为什么**：连通分量把“哪些设备互相影响”降到图维护；集总求解 O(设备数) 而非 O(导线数)；`NodeId` 世代索引避免删除/重建后的悬空引用。
- **代价**：Porcupine 的房间/电网有“每 tick 全量查询组件”的 TODO（SS14 `PowerNetSystem.cs:292`）；电网拓扑变更需要重建；设备网络/信号（频率/地址）是另一个复杂度层，WorldBox 主线不需要。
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

> 本节回应 `CONFLICT_PRESCAN.md` 中与本专题相关的议题：**G10**（个体代理 vs 格级聚合/混合 LOD）、**G14**（降频/预算策略）、**G07**（AI 范式，限战斗决策）、**G21**（数据驱动校验）、**G17**（经济/生产链）以及 Top30 坑 #2/#3/#11/#24/#30；并补充 10 组新冲突。

### 冲突 1（G10 衍生）：健康粒度——单一血条 vs 部位/器官/状态效果

- **正方（单一血条/标量健康）**：Ashfolk 的 `hunger/warmth/energy/health` 全是 0–1 标量，饥饿/冻伤/火伤直接按阈值扣 `health`（`01-ashfolk:src/simulation/society/needs.ts:22`）；DwarfCorp `Health.HitPoints` 低于 0 即死，伤害按 11 种 `DamageType` 分发并叠出血/护甲/闪避（`08-dwarfcorp:DwarfCorp/World/Combat/Attack.cs:98`、`DwarfCorp/Components/AI/Health.cs:10`）；WorldBox 的 `BaseStats` 也只有生命/伤害等标量（`32-worldbox-mcp:docs/game-api-notes.md:151-183`）。成本 O(1)、易读、适合数千个体。
- **反方（部位/器官/Hediff）**：rim-rs 无单一血条，`Health { hediffs, downed, dead }` + 部位树 + 能力聚合 + 疼痛/出血/包扎/温度伤（`06-rim-rs:crates/rimworld_sim/src/health.rs:773`）；SS14 把器官做成实体、身体做成容器（`14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17`）；CDDA 12 部位 + 亚部位/命中难度/伤口/冻伤；DF `body_part_status` 位域。叙事与战术深度最高（断腿影响移动、失血导致昏迷、器官损伤导致呼吸/代谢异常）。
- **适用边界**：部位级模拟的成本与 UI 复杂度随“可见个体数 × 部位数 × 状态效果数”增长；SS14 每实体多器官 + 周期全量遍历（血液 3 s、呼吸 2 s、气压 1 s，均无活跃集）在 WorldBox 的 10³ 级人口下不可接受；但纯血条会让“断肢/中毒/失血/昏迷”退化成数值。
- **裁决建议**：**按 LOD 分三档**——① LOD0/1（聚落/军团/群）：单标量 `health` + 伤亡比例；② LOD2（可见普通个体/士兵）：`health + max_health` + 4 区段（头/躯干/四肢/要害，各一段 HP 或“完好/受伤/残缺”三态）+ 最多 4–6 个 `StatusEffect` 槽，不做器官；③ LOD3（英雄/首领/巨兽/被玩家点开的个体）：完整部位树（6–8 段）+ 能力聚合（意识/移动/操作/呼吸/视觉）+ 出血/疼痛/感染/包扎。所有档共享同一个 `DamageEvent` 管线，档位升降经守恒闸门换算（见 §算法 P5）。依据：rim-rs 的能力/疼痛/过杀公式可直接裁剪为 LOD3；Ashfolk 证明 LOD2 标量足够支撑生存与战斗循环。

### 冲突 2（G10/G07 衍生）：战斗粒度——个体逐 tick 实时 vs 回合/军团/战役结算

- **正方（个体实时）**：rim-rs 近战/远程每 tick 推进姿态、冷却、弹道（`06-rim-rs:crates/rimworld_sim/src/sim/combat.rs:177`、`sim/ranged.rs:505-760`）；Ashfolk 个体 `RaidJob` 逐 tick 移动/攻击；DwarfCorp `AttackAct` 靠近→等冷却→`Perform`；SS14 全员在同一 tick 里战斗；WorldBox 原版也是实时群体战斗（`32-worldbox-mcp` 报告：单位与王国/城市管理器为活体集合，`updateSimulation(float pElapsed)` 驱动）。表现直接、可逐个体追踪、与“每个生物都有自己的理由”一致。
- **反方（回合/军团/战役）**：FMG 的军团战斗以 8 s tick、6 tick 一回合，将军每回合选 17 种战术、营每 tick 行动，开战前排练 ≤360 tick（`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`）；Widelands 的 `Battle::calculate_round` 是回合式、伤害在动画结束时统一应用（`13-widelands:src/logic/map_objects/tribes/battle.cc:295`）；Zhulu 的战争只做年度战争分数与结算（`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`）；CDDA 用行动点/回合（`calendar.h:165-290`）。成本与“军队规模”解耦，可解释、可回放、易做战术 AI。
- **适用边界**：个体实时在“同屏 ≤ 数百战斗单位”可行；万级军队逐个体模拟会让 tick 时间与寻路/伤害事件爆炸（FMG 单 tick ≤51 ms 是 100×60 场地上“营”级而非个体级）；回合/战役结算缺少“这个士兵为什么死”的个体叙事，需要事后回填。
- **裁决建议**：**双轨 + 守恒闸门**——① 近景（镜头内、玩家点选、≤200 战斗单位）：LOD2 个体实时，10 tick/s 下每 1–2 tick 结算，使用预算（每 tick ≤1 ms 战斗结算，超出存游标）；② 远景/大规模会战：LOD1 军团（营/团）结算，每“战役回合”= 若干逻辑刻（建议 1 回合 = 现实 1 分钟/游戏 1 小时，按世界时间尺度定），将领每回合一次战术选择（可裁为 6–8 种），营每 tick 或每回合结算伤亡/士气/推进；③ 国家间战争：LOD0 年度战争分数 + 和谈，不跑战场；④ 升降：军团→个体时按“兵种构成 × 存活比例 × 装备质量”物化，个体→军团时按“存活数/平均伤势/士气”合并并校验 `closing == live`。**禁止**同时用两套结果写同一场战斗。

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
- **裁决建议**：**主世界沿用 04 章温度/湿度/风场 + 阈值状态**：个体 `thermo{min_c,max_c,comfort}` 与 `comfy±10` 安全区，按 60 tick 累积冻伤/中暑；烟/毒气/瘴气不建气体分压，而是“格级暴露累积”（`exposure: u8` 在元素层或状态效果里），达到阈值施加 `poisoned/suffocating` 状态；只有“基地/地下城/飞船”子玩法才引入房间级气体（Porcupine 房间模型，且需修正其拆分分气重复、温度矩阵对角错位、传热不守恒等缺陷）。锚点：`06-rim-rs:crates/rimworld_sim/src/health.rs:1008-1085`、`18-cataclysm-dda:src/character_body.cpp:418`、`10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228`。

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

- **G10（个体代理 vs 格级聚合 vs 混合 LOD）**：本专题裁决与 G10 一致——可见个体 LOD2、离屏军团/聚落 LOD1/0、英雄 LOD3；战斗与健康是本议题在“暴力/生存”维度的具体化（见冲突 1/2/10）。`16-veloren` 的 Loaded/Simulated 双模式与 `18-cataclysm-dda` 的 `horde_entity` 是升降级参照；`32-worldbox-mcp` 显示 WorldBox 原版偏个体实时，但 10⁴ 级战争必须补 LOD1。
- **G14（降频/预算）**：健康/需求/腐坏/温度伤按 60/150/200/250/600 刻错峰（rim-rs）；物品按 `processing_speed` 分桶（CDDA）；战斗结算设每 tick 预算（建议 LOD2 近战 ≤1 ms、弹道 ≤0.5 ms、LOD1 战役每回合 ≤2 ms）；工地/工坊只在活跃列表更新；超时存游标（SS14 大气 3 ms 模式，`AtmosphereSystem.Processing.cs:620`）。
- **G07（AI 范式，限战斗决策）**：本专题不裁决个体 AI 总范式，但战斗决策建议用 KeeperRL 的“效用/评分 + 权重剪枝 + 小决策树”（`monster_ai.cpp:1224`、`:384`），不用 HTN/行为树；军团将领用 FMG 的“每回合评估 + 选战术”纯函数/表，不用 GOAP。
- **G21（严格校验）**：`DamageTypeDef/StatusEffectDef/ItemDef/RecipeDef/BuildingDef/EquipmentDef/BodyPlanDef` 全部走 `deny_unknown_fields` + 引用完整性 + 范围校验 + 未读字段报告；反例：`02-gaia-maker` RON 冗余项静默忽略、`10-project-porcupine` 原型失败仍注册、`06-rim-rs` `serde(default)` 当迁移、`07-keeperrl` `check_serial.sh` 只比字段名集合。
- **G17（经济/生产链）**：制造/生产与 T09 的边界——本专题定义“配方/工坊/效率/批量折扣/输入槽”的机制，价格/市场/贸易路线归 T09；建议共享同一份 `RecipeDef` 与资源账本，避免“经济一套物品、制造一套物品”。
- **Top30 坑**：#2 声明字段不接线（Porcupine `NeedState` 死分支、`11-porcupine-fork` `HealthSystem` 与需求/战斗无接线、`10-project-porcupine` `Character.ToJSon` 写错字段）→ 每个字段唯一写入口 + 端到端测试；#3 每 tick 全量扫描 → 活跃集/分桶；#11 预留无协议（Porcupine `JobQueue.GetJob` 先删后判、rim-rs 预留表线性扫描、`AsyncCounter` 无超时）→ 先匹配后移除 + TTL + 预留状态机；#24 每瓦片 GameObject（Porcupine `TileSpriteController`）→ 分块/稀疏层；#30 公式陷阱（Goblin Camp `NPC::Damage:2409` 运算符优先级、DwarfCorp `HoursUnhappyBeforeQuitting` 对比 `TotalMinutes`、`SatisfyTirednessTask` 查 Hunger、`StatAdjustment.operator+` 写错字段）→ 单测覆盖边界值 + 属性测试 + 统一单位。

<!--APPEND-->
