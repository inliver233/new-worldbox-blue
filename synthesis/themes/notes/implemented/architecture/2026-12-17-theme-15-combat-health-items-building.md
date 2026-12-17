# Agent Note: 专题 15 推荐技术路线：LOD 分层健康 + 四段伤害管线 + 个体/军团双轨战斗 + 物品双轨与数据化建造

Status: implemented

## Problem

《新世界盒》已锁定 1024² 瓦片（1 格 = 4 m）、10 tick/s、固定步长、单线程确定性模拟内核与 16 B/格基础预算（`synthesis/blueprint/SHARED_CONTEXT.md` §1、§5）。专题 15 需要回答“生物/角色如何受伤、死亡、穿戴、搬运、制造与建造”，但项目群存在多条互斥路线：

- 健康：单一标量血条（`01-ashfolk:src/simulation/society/needs.ts:22`、`08-dwarfcorp:DwarfCorp/Components/AI/Health.cs:10`、WorldBox `BaseStats` 仅生命/伤害等）vs 部位树/Hediff/能力聚合（`06-rim-rs:crates/rimworld_sim/src/health.rs:773`、`18-cataclysm-dda:src/bodypart.h:54`、`36-df-structures:df.unit.xml:1853`）vs 器官实体容器（`14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17`）。
- 战斗：个体逐 tick 实时（rim-rs、Ashfolk、SS14、DwarfCorp、Goblin Camp）vs 回合/军团/战役结算（`13-widelands:src/logic/map_objects/tribes/battle.cc:295`、`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`）。
- 物品：聚落资源账本/目标库存（`01-ashfolk:src/simulation/society/stock.ts:11-15`、Widelands 经济层）vs 实体物品 + 递归容器（`18-cataclysm-dda:src/item_pocket.h:37`、`14-space-station-14:Content.Shared/Chemistry/Components/Solution.cs:28`）。
- 建造/制造：一次性扣费 + 进度（Ashfolk、KeeperRL 预扣）vs 蓝图/工地/状态图（`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`、`19-citybound:cb_planning/src/construction/mod.rs:136`、`06-rim-rs:crates/rimworld_sim/src/construct.rs:35-104`）vs 程序 DSL（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1410`）。
- 环境伤害：瓦片级分压/呼吸（SS14）vs 房间级大气（`10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:78`）vs 格级温度 + 阈值（`06-rim-rs:crates/rimworld_sim/src/health.rs:1008-1085`）。

若不在 P0 统一这些选择，后续会在“伤害/死亡/装备/建造”上重复造多套不一致的账，且性能与叙事密度无法兼得（`CONFLICT_PRESCAN.md` G10/G14/G21 与 Top30 #2/#3/#11/#30）。

## Decision

**采用“LOD 分层健康 + 四段伤害管线 + 个体/军团双轨战斗 + 资源账本/实体物品双轨 + 数据化配方与三档建造”，所有子系统以稳定字符串 ID、RON 原型、加载期校验和确定性随机为共同底座。** 具体如下：

1. **伤害管线（四段、定点、批处理）**：`DamageEvent { source, target, amounts: [i32; 8] (Q12), flags, cause, tick }` 依次经过 `Pre`（可取消：免疫/闪避/护盾/剧情保护）→ `Modifier`（目标装备槽 → 状态效果 → 地形/天气；`Flat` 先减不低于 0 再乘 `Coeff`，负值治疗原样保留）→ `Apply`（按部位/容器白名单过滤、clamp、写 health/hediff）→ `Post`（只把 `DamageOutcome` 写入 `EffectQueue`：出血、疼痛、仇恨、死亡、士气、事件史）。派生系统只订阅 `Post`，不直接改伤害。依据：`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`（Before/Modify/Dealt/Changed 四段）、`Content.Shared/Damage/DamageSpecifier.cs:126`（Flat→Coeff 顺序）、`06-rim-rs:crates/rimworld_sim/src/health.rs:773`（部位/过杀分支）。不采用 SS14 的字符串键 `Dictionary<ProtoId, FixedPoint2>` 与动态事件对象，改用 8 通道枚举数组 + `SmallVec`。
2. **健康 LOD 三档（按持久模拟分区，C-03/D-02）**：LOD 档位由持久模拟状态分区 `SimZone { Loaded, Settled, Periphery, Background }` 按逻辑规则判定并随存档保存；**镜头只影响渲染 LOD，不参与模拟档位**；回放/联机锁定同一档位（`synthesis/blueprint/SHARED_CONTEXT.md` §7 C-03、`synthesis/CONFLICT_ADJUDICATION.md` §C-03/§D-02）。
   - LOD0/1（`Background`/`Periphery` 分区的聚落/军团/群）：单标量 `health` + 伤亡比例，不建部位。
   - LOD2（`Settled`/`Loaded` 分区的普通个体/士兵）：`health + max_health` + 4 区段（头/躯干/四肢/要害，各“完好/受伤/残缺”三态或小整数 HP）+ 最多 4–6 个 `StatusEffect` 槽；不做器官。
   - LOD3（`Loaded` 分区中带持久标记的英雄/首领/巨兽/被选中/被编队/重点标记者）：6–8 部位树 + 能力聚合（意识/移动/操作/呼吸/视觉）+ 出血/疼痛/感染/包扎/医疗长动作。
   依据：`06-rim-rs:crates/rimworld_sim/src/health.rs:193`（`part_health`）、`:571`（`capacity`）、`:620-646`（死亡判定）；`18-cataclysm-dda:src/bodypart.h:198`（数据驱动部位）；`36-df-structures:df.unit.xml:1853`（位域状态）；`01-ashfolk:src/simulation/society/needs.ts:22`（标量闭环）。
3. **需求与生理快慢分层**：`hunger/thirst/sleep/warmth/health` 用 Q12 0–1 标量 + 进入/退出迟滞阈值；快变量（体温/湿润/能量）一阶收敛，慢变量（健康均值/生活方式/疾病概率）按日累计；更新用 `hash_offset(id, period)` 错峰：出血/温度伤 60 tick、需求/心情 150 tick、comp 200 tick、腐坏 250 tick、愈合 600 tick、房间温度 120 tick。依据：`18-cataclysm-dda:src/character_body.cpp:418`、`src/character_health.cpp:1849`、`:1422`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`。
4. **状态效果数据化**：`StatusEffectDef { id, category, stacking, conflicts_with, suppressed_by, resist_channel, contagion, on_apply, tick_effect, on_expire, special_flag, visual }`；原语闭集（`StatMod`、`DamageOverTime`、`Heal`、`MoveSpeed`、`ForbidAction`、`Taunt/Feared`、`ConvertOnExpire`）；加载期校验 `on_apply/on_expire` 可逆配对；特殊逻辑（如 `RAGE` 改敌我判定）用 `special_flag` 枚举。依据：`07-keeperrl:data_free/game_config/buffs.txt:1`、`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28`、`06-rim-rs:crates/rimworld_sim/src/health.rs:571`。
5. **战斗双轨 + 守恒闸门**：
   - LOD2 个体实时（`Loaded`/`Settled` 分区且活跃战斗单位 ≤200：被选中/编队/重点标记或聚落近场，均为持久标记、入档；**非镜头**）：每 1–2 tick 结算，每 tick 战斗总预算 ≤1 ms（超出存游标）；公式采用 Widelands 回合简化（`hit = rand100() >= evade`；`damage = attack - attack*defense/100`）+ rim-rs 阈值式护甲（`r = max(rating - penetration, 0)`；`roll < r*0.5` 零伤、`roll < r` 半伤且 Sharp→Blunt）+ 过杀保护；远程用“预热姿态 + 纯函数 `hit_report` + 投射物”，预算 ≤0.5 ms/tick；小队用 `FighterPosition{Melee,Ranged,Healer}` + 简单阵型 + 追击冷却 20 tick + `Squad.orders` 轮转。依据：`13-widelands:src/logic/map_objects/tribes/battle.cc:295`、`06-rim-rs:crates/rimworld_sim/src/health.rs:1161`、`crates/rimworld_sim/src/combat.rs:167`、`crates/rimworld_sim/src/ranged.rs:105`、`07-keeperrl:monster_ai.cpp:384`、`09-goblin-camp:Source/Entity/NPC.cpp:1895-2014`。
   - LOD1（`Periphery` 分区或大规模会战）：军团（营/团）结算，每 `round_ticks`（建议 60–600 tick，可配）一次：将领选 6–8 种战术 → 营级伤亡/士气/推进公式（`casualty_ratio = clamp(base × (atk/def)^k × tactic × terrain × morale × (0.5+rand), 0, 1)`）→ 写回聚落/军团账本 → 写事件史（带 `rule_id/cause`）；每回合预算 ≤2 ms。依据：`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`docs/domain/battles.md:10,38-40,179,266`；`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11`。
   - LOD0（`Background` 分区/国家间战争）：只跑开战合法性（`WarGateway` 白名单/门槛）+ 年度战争分数（`CityWeight=15/CapitalSwing=20/AnnualTimePenalty=-1`）+ 和谈结算，不跑战场。
   - 升降级：`Army→Skirmish` 按兵种构成物化，`Σ units == regiment.count`；`Skirmish→Army` 按 `alive`/平均血量/士气合并；任何不守恒 `debug_assert!` 并写事件日志。**禁止**两套结果同时写同一场战斗。
6. **物品双轨**：聚落/城市/王国用 `Stock { counts: [i32; N], capacity, spoilage }` + 目标库存（阈值）；实体物品仅用于装备、掉落物、任务物、神器、可交互容器，`ItemDef` 稳定字符串 ID + `ItemId` 单调 ID + 位置枚举（`Ground/Carried/Equipped/Container/InTransit`），容器最多 2 层；按 `ItemDefId` 倒排 + 按格空间桶 + 按携带者链表；`Reservation { item, actor, ttl_ticks }` 先匹配后移除、TTL 到期释放。装备 = 槽位 + 属性修正 + 特殊效果 + 价值分，每 40 tick 自动重排。依据：`01-ashfolk:src/simulation/society/stock.ts:11-15`、`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`、`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:102-164`、`07-keeperrl:minion_equipment.cpp:309`。不做 CDDA 式任意递归口袋（`18-cataclysm-dda:src/item_pocket.h:37` 仅作对照）。
7. **制造数据化（非脚本）**：`RecipeDef { inputs(any_of 列表，AND-of-OR), tools, station, time_ticks, outputs, byproducts, batch(Linear/Logistic), skill, target_stock }`；多步生产用“中间物品 + 多个 RecipeDef”表达；效率 = `min(输入满足率, 电力/燃料满足率, 工位可用率) × 技能 × 环境 × 士气`；批量折扣用 CDDA 线性/逻辑斯蒂公式；不引入图灵完备脚本到热路径。依据：`18-cataclysm-dda:src/recipe.cpp:166`、`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950`、`07-keeperrl:workshops.cpp:53-137`、`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1410`（只取“数据描述步骤 + C++ 解释”思想）。
8. **建造三档**：LOD0 城市：成本 + 时间 + 完成事件；LOD1 聚落 AI：有序规划器 + 储蓄目标 + 选址评分（36 次采样/坡度/干路/间距）+ 预扣成本 + 简化工地 + 停滞让位（2.5 天/停 1.5 天）；LOD2/玩家：3–4 阶段工地（地基→框架→封顶→启用）+ 材料预留/交付 + `BuildJob` 进度 + 取消退款；特殊建筑（奇观、船只、机器、飞船）才用数据化 `ConstructionGraph`（节点=状态、边=条件+材料+工具步骤）或部件蓝图。依据：`01-ashfolk:src/simulation/society/construction.ts:36`、`07-keeperrl:collective.cpp:1196-1343`、`06-rim-rs:crates/rimworld_sim/src/construct.rs:35-104`、`15-ss14-docs:src/en/space-station-14/core-tech/construction.md:23`、`19-citybound:cb_planning/src/construction/mod.rs:136`。
9. **环境伤害**：主世界沿用 04 章温度/湿度/风场 + 阈值状态（`comfy±10`，60 tick 累积冻伤/中暑）；烟/毒气/瘴气不建分压，用格级 `exposure: u8` 累积到阈值施加 `poisoned/suffocating`（`exposure` 放状态效果/旁表——按 64×64 块懒分配或个体状态槽计数，不扩 03 的 4 B `ElemCell`，A-01/D-01）；只有“基地/地下城/飞船”子玩法才引入房间级气体（Porcupine 房间模型，且需先修其拆分分气重复、温度矩阵对角错位、传热不守恒等缺陷）。依据：`06-rim-rs:crates/rimworld_sim/src/health.rs:1008-1085`、`18-cataclysm-dda:src/character_body.cpp:418`、`10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228`。
10. **电力/设备网络**：M1–M2 不做；若后期做，仅做“局部网络”（≤256 节点）连通分量 + 周期集总求解（Porcupine `Grid.Tick` 顺序：稳定/可变产需 → 按需启停可变输出 → 储能充放 → 可变效率 → `IsOperating`）+ 世代索引；聚落层用“基础设施覆盖/等级”抽象。依据：`10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162`、`11-porcupine-fork:Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162`、`14-space-station-14` §3.4、`12-mindustry:core/src/mindustry/world/blocks/power/PowerGraph.java:216-330`。
11. **确定性与校验**：所有随机走 `stream(seed, sys, entity, tick, salt)`；所有原型 RON 主格式 + `deny_unknown_fields` + 引用/枚举/范围校验 + 未读字段报告；稳定字符串 ID；存档带版本 + 迁移表 + 内容指纹；战斗/掉落/死亡事件带 `rule_id/cause` 写事件史。依据：`14-space-station-14:Content.YAMLLinter/Program.cs:81`、`18-cataclysm-dda:src/generic_factory.h:139-584`、`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123`、`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-242`。

**适用边界**：适用于 512²–2048² 瓦片、10 tick/s、要求确定性/回放/Mod 的单机与“权威主机镜像”多人；不适用于“百万级粒子/软体/全 GPU 人工生命”（那属于独立层，见专题 03/10）与“需要瓦片级气密/分压的基地模拟”（另起子玩法，见备选 3）。与 04 章接口：只读 `Chunk.temp/moist/state` 与元素层 `exposure`；写回仅经 `Burns`/`water`/`HeatSources` 受控接口。

## Alternatives considered

**备选 1：全盘照搬 SS14 式器官实体容器 + 四段事件总线（高保真路线）。**
最强论据：SS14 把身体做成容器、器官做成实体（`BodyComponent`/`OrganComponent`），肺→呼吸、代谢器官→Metabolizer、血液→Bloodstream，器官可掉落/移植/被攻击，事件中继让“作用于身体的全局事件”自动广播到所有器官（`14-space-station-14:Content.Server/Body/Components/RespiratorComponent.cs:17`、`Content.Shared/Body/Components/BloodstreamComponent.cs:23`）；四段伤害事件（`DamageableSystem.Events.cs:251`）与 `DamageSpecifier` 的 Flat/Coeff 修正（`DamageSpecifier.cs:126`）是扩展性最好的范式，可支撑数百种试剂/状态/装备组合。否定理由：① 成本与规模不匹配——《新世界盒》是 10³ 级个体、10 tick/s 的上帝模拟，SS14 的血液 3 s、呼吸 2 s、气压 1 s 都是“按周期全量遍历”，`BodySystem.RelayEvent` 每次事件遍历器官，`LINDA` 每瓦片 `new GasMixture` 占其约 1/5 耗时（`reports/14-space-station-14/DEEP_DIVE_content_subsystems.md` §4.5、`reports/14-space-station-14/SUMMARY.md` 避坑 2）；② 叙事收益递减——多数个体只需“受伤/中毒/倒地/死亡”，器官级细节只对英雄/首领有价值；③ 动态事件对象与字符串键字典在 Rust 内核会带来分配与哈希成本。故保留四段语义与 `StatusEffectDef`，但降为 LOD3 的部位树与枚举/`SmallVec` 批处理。

**备选 2：全盘采用 CDDA 式“单血条/部位 + 实体物品 + 递归口袋 + 程序化配方”，不做 LOD 分层。**
最强论据：CDDA 的 12 部位 + 数据驱动 `body_part_type`（亚部位/连接/命中难度/伤口/命中效果）、体温/湿润/疾病/需求的快慢分层（`18-cataclysm-dda:src/character_body.cpp:418`、`src/character_health.cpp:1849`、`src/bodypart.h:198`）、`Requirement = AND-of-OR` + 批量折扣（`src/recipe.cpp:166`）、`item_pocket` 递归容器 + `item_location` 路径（`src/item_pocket.h:37`）提供了最深的沙盒表达力；`active_item_cache` 按 `processing_speed` 分桶（`src/active_item_cache.h:53`）是性能与精确度的折中。否定理由：① CDDA 是“现实气泡内逐格逐秒 + 玩家一人”的尺度，12 部位 × 20 伤害类型 × 大量状态在数千个体下无法承受；② 递归口袋带来 O(嵌套深度) 查询、路径失效与序列化/迁移复杂度，CDDA 报告明确警告“若只需要资源计数（木材/食物/矿石），不应照搬此模型”（`reports/18-cataclysm-dda/REPORT.md` §6.6）；③ `player_activity` 旧字段与 `activity_actor` 双轨、全局 `weather_precise` 覆盖等坏味道说明大而全的代价；④ WorldBox-like 的核心是“文明/战争/历史/神力”，物品与建造应服务于此而非成为主玩法。故只采纳其快慢分层、批量折扣、活动物品分桶与“先匹配后移除”等局部做法。

**备选 3：主世界直接上瓦片级/房间级大气与气体伤害（SS14 或 Porcupine 路线）。**
最强论据：SS14 的瓦片级 `GasMixture`（摩尔数组 + 体积 + 温度）有真实分压、气密、火焰热点与数据驱动反应原型，`BarotraumaComponent` 按压力 ≤20 kPa 施加气压伤、`RespiratorComponent` 按 0.5 L/2 s 呼吸与饱和度窒息（`14-space-station-14:Content.Server/Atmos/Components/BarotraumaComponent.cs:12`、`Content.Server/Body/Components/RespiratorComponent.cs:17`）；Porcupine 房间级模型用 BFS 泛洪识别房间、房间对稀疏矩阵传热（`10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:78`、`TemperatureDiffusion.cs:228`），成本与房间数相关，适合基地/地下城玩法。否定理由：① SS14 大气约 9,000 行系统、15 TPS + 3 ms/帧预算，且每瓦片归档分配是热点；② Porcupine 实现有房间拆分分气重复叠加、多组分搬运造气、温度矩阵对角错位、传热不守恒等实锤缺陷（`reports/10-project-porcupine/DEEP_DIVE_gas_temp_power_lua_SUMMARY.md:13-24`）；③ 《新世界盒》已锁定 16 B/格热层与稀疏元素覆盖层（`SHARED_CONTEXT.md` A-01/A-02），主世界是露天上帝视角，不需要气密与分压；④ 烟/毒气/瘴气用“格级 exposure + 状态效果”已足够玩法。故列为 Nice（基地/地下城子玩法另立模型）。

**备选 4：纯回合/军团结算，完全不做个体实时战斗（极简路线）。**
最强论据：Widelands 的 `Battle::calculate_round` 只有 5 行公式且随机全走 `logic_rand()`（`13-widelands:src/logic/map_objects/tribes/battle.cc:295`）；FMG 的军团战斗以 8 s tick/6 tick 回合、将领 17 战术、排练选战术实现大规模会战，自述单 tick ≤51 ms（`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`docs/domain/battles.md:179`）；Zhulu 的战争分数纯函数（`WarScoreRules.cs:11`）与 Ashfolk 的袭击日概率（`raid-campaigns.ts:273-359`）证明宏观战争可以完全脱离个体模拟；开发与调参成本最低。否定理由：① 与产品卖点“每个生物/人都有自己的理由，可点开查一生”冲突——玩家点开一个士兵应看到他的武器、伤口、状态与当前目标；② WorldBox 原版是实时群体战斗（`32-worldbox-mcp` 报告：`MapBox.updateSimulation(float pElapsed)` 驱动活体 Actor），完全回合化会失去“上帝看小人打架”的即时反馈；③ 个体实时在 ≤200 战斗单位下成本可控（rim-rs 的 60/150/600 错峰 + 预算），并非不可行。故采用“LOD2 个体实时 + LOD1 军团回合 + LOD0 年度战争分数”的双轨，而非纯回合。

**备选 5：物品全部资源化（不建实体物品）。**
最强论据：Ashfolk `Tribe.stock` 19 种资源 + 目标库存 + 仓库容量/腐烂系数已支撑采集—建造—制作—吃—袭击口粮—分家携带的完整闭环（`01-ashfolk:src/simulation/society/stock.ts:11-15`、`workshops.ts:45-70`）；Widelands 经济层与 Mindustry `Consume` 也以计数为主（`12-mindustry:core/src/mindustry/world/blocks/production/Consume.java:8-62`）；性能与存档最简单。否定理由：① 装备/掉落/传家宝/任务物/容器需要位置与归属，纯账本无法表达“谁拿着这把剑/这把剑掉在哪/被谁捡走”；② KeeperRL 的装备自动分配与 Goblin Camp 的 `FIND→MOVE→TAKE→WIELD` 依赖实体物品（`07-keeperrl:minion_equipment.cpp:309`、`09-goblin-camp:Source/Entity/NPC.cpp:1895-2014`）；③ 实体物品只需少量（装备/掉落/任务物/神器），用扁平位置枚举 + 倒排索引即可避免 CDDA 的复杂度。故采用双轨制而非纯资源化。

## Consequences

**收益**
- 与 02/04/05 章已锁定约束对齐：伤害/状态用 Q12 定点与枚举数组，不引入浮点裁决；健康/需求/腐坏/温度伤按 60/150/200/250/600 刻错峰，战斗/弹道/战役分预算（1 ms / 0.5 ms / 2 ms 可配），可在 4 ms 单步预算内通过“LOD + 活跃集 + 游标”达成。
- 叙事与性能兼得：LOD2 普通个体（`Settled`/`Loaded` 分区）有武器、4 区段伤情、状态效果与死亡原因；LOD3 英雄（`Loaded` 分区 + 持久标记）有完整部位/能力/医疗；LOD1 军团与 LOD0 战争只算聚合量，10⁴ 级军队不爆 tick；事件史带 `rule_id/cause`，支撑“可点开查一生”与故事筛选。
- 数据驱动与 Mod 友好：`DamageTypeDef/StatusEffectDef/ItemDef/RecipeDef/BuildingDef/EquipmentDef/BodyPlanDef` 七张 RON 表 + 加载期校验；新增装备/怪物/建筑主要改数据；稳定 ID + 内容指纹 + 迁移链保证存档与 Mod 兼容。
- 战斗、物品、建造共享同一套 `EffectQueue`/`Reservation`/`Stock` 基础设施，避免“经济一套物品、制造一套物品、战斗一套物品”的三套账；预扣/退款、先匹配后移除、TTL 预留从第一天防止抢物/丢任务/双花。
- 电力/载具/房间大气列为可选，避免 M1 范围膨胀；局部网络/状态图/载具蓝图都有现成锚点可随时升级。

**代价与已知上限**
- LOD2 四区段 + 标量健康仍无法表达“断手导致无法持弓”“器官损伤导致代谢异常”等细节；这些只在 LOD3 出现，普通个体的“理由”深度受限。
- 双轨（军团/个体、账本/实体物品）需要严格的守恒闸门与兑换接口，否则会出现“账本有 100 兵、场上只物化 80”或“木材扣了两次”的错账；开发与测试成本高于单轨。
- 战斗预算（1 ms/0.5 ms/2 ms）与分频表为 `[设计建议]`，未实测；若 1024² 世界同一 `Loaded`/`Settled` 分区内战斗单位超过 200 或弹道数超过 200，需要进一步分帧/降级（如把部分近战改为每 2 tick 结算、把 `Periphery` 战斗降为 LOD1）。
- 不采用程序化生产 DSL 会限制“极端复杂配方”的 Mod 表达力；用多个 `RecipeDef` 组合可覆盖大多数场景，但“条件分支/循环生产”需等 Nice 项的脚本钩子。
- 不采用瓦片级大气意味着主世界无法做“气密房间/真空/分压爆炸”；若产品需要“太空站/飞船”子玩法，需要另立房间级模型并修正 Porcupine 缺陷，存在两套环境账的风险。
- LOD3 部位树/医疗的 UI 与调试成本高；若 `Loaded` 分区英雄数量超过 24 或玩家频繁 `Pinned` 普通个体（持久标记、入档），可能触发 LOD3 预算上限，需要“按需升级 + 冷却降级”。

**触发重访的信号**
- `wb_headless --bench` 显示 LOD2 战斗结算 >1.5 ms/tick、弹道 >1 ms/tick 或 LOD1 战役 >3 ms/回合 → 调整预算/分频/上限，或把 LOD2 近战改为每 2 tick 结算、把远处战斗降为 LOD1。
- 玩家反馈“普通个体受伤不够有故事”（需要断肢/失明/中毒细节）→ 把 LOD2 四区段扩展为 6 区段或对“老兵/队长”自动升 LOD3；同时评估 UI 与性能。
- 同一 `Loaded`/`Settled` 分区内战斗单位常态 >200 或出现 10³ 级会战 → 提前启用 LOD1 军团并增加“会战观战”模式（参考 FMG 排练/回合），而非继续加 LOD2 预算。
- Mod/内容需求出现“条件分支生产/复杂机械” → 启动 Nice 项脚本钩子或局部 `ConstructionGraph`；同时加加载期校验与版本化。
- 产品决定做“基地/地下城/飞船”子玩法 → 启动备选 3（房间级大气），先修 Porcupine 缺陷并定义与 04 章温度场的边界，避免两套账。
- 多人联机进入主线 → 重新审视战斗/掉落随机：绑定命令序号/实体 ID 而非 tick，按 T14 的权威主机镜像/预测方案调整 `stream` 参数；同时校验事件史与快照的一致性。
- 存档迁移/Mod 导致 `ItemDef/RecipeDef/BuildingDef` 变更 → 启用内容指纹 + 迁移表（`old_id→new_id`）+ 旧档金样测试；若出现 `serde(default)` 式静默兼容即视为缺陷。
