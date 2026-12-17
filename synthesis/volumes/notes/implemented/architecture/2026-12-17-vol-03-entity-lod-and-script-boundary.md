# Agent Note: 第 03 册契约——实体表示、LOD 持久分区与脚本/决策边界

Status: implemented

## Problem

在第 03 册确立的 10 Hz 单线程确定性内核与“可见个体效用 + Job + 预留”路线之上，还需要回答三个会直接影响返工成本的问题：① 实体放在什么存储里——通用 ECS、纯 SoA 列还是混合？外部引用用什么身份？迭代中增删实体怎么办？② 谁在高频被算、谁在低频/离屏被算——由渲染镜头决定还是由模拟状态决定？提升/降级的守恒与确定性如何保证？③ 脚本、Mod 与 LLM 能改什么——如果允许它们进入每 tick 个体循环或直接写世界，确定性与公平会被击穿。项目群里 `06-rim-rs` 的相机驱动 LOD（`crates/rimworld_sim/src/camera.rs:30-42`）、`16-veloren` 被否的“未加载 NPC 常驻 ECS”、`27-neighborly` 无冷却的人生事件（`plugins/default_events.py:607-725`）、`08-dwarfcorp` 的不可序列化协程行为树、`14-space-station-14` 的 316+ 系统 ECS 字典查询都是必须明确取舍的先例。

## Decision

**实体表示与生命周期**（详见第 03 册 §3）：

1. 三层混合：场层（`wb_world` 分块 SoA 数组：地形/气候/火/水/占用位图，不是实体）+ 实体层（`wb_sim` 分域列式表 `Roster/Fauna/Items/Jobs/BuildSites/Vessels/Sites/Squads`，每表 SoA，稀有组件放 `SideTable<T>` 旁表）+ 视图层（`wb_app/wb_render` 的 Bevy ECS 只映射当前档位可见实体）。内核不依赖 Bevy；`wb_sim` 不依赖 `wb_save`/`wb_render`/`wb_app`/`wb_script`。重访触发条件：独立模拟系统 >约 200 个且查询组合爆炸、需运行时热插拔系统/Mod 直接注册系统、或进入多人预测回滚；否则不引入通用 ECS（若必须 ECS，备选 `hecs 0.11.4` 仅用于在场实例子域且迭代按稳定 ID 排序）。依据：裁决 D-03；`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`02-gaia-maker:src/planet/mod.rs:118-151`、`14-space-station-14` 的 2,233 个 `[Dependency]` 系统字段（报告）；`16-veloren` 被否方案 `keep-unloaded-in-ecs`。
2. 双轨身份：对外（事件、档案、存档引用、跨档/跨模式）永远用单调发放且永不复用的 `PermId(u64)`（0 保留）；对内热循环可用 `Handle{idx: u32, gen: u32}`；槽位复用 `gen+1`，旧句柄 `get()` 返回 `None`；`id_to_slot` 只按 key 查不迭代。热表不搬移槽位（删除清 `alive` 入 `free` 栈），`alive` 低于 50% 时在阶段 8 压实并重建索引与引用；禁止把数组下标当身份。依据：`16-veloren:rtsim/src/data/actor.rs:43`、`24-alien:Object::id`；反例 `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`（`DefId` 存下标）、`09-goblin-camp` 预设数组下标。
3. 唯一生命周期入口：出生/投放写 `DeferredOps::spawns`，阶段 6 末/阶段 8 按稳定 ID 排序应用；死亡只有 `kill_entity(id, cause, ev)`：先处理持有物 `custody::transfer`（地面/继承人/Consumed），释放全部预留与 `Destination`/`Enroute`，从空间桶移除，清活跃位/调度到期项，写 `Event::Death`，清 `alive` 入 `free` 栈并 `gen+1`。迭代中禁止增删实体；任何 `WorldMap::edit` 必须 bump `Chunk.revision` 并进 `EditLog`。依据：`23-thrive` 的 CommandBuffer/删除队列（`WorldSimulation.cs:447,822`）、`06-rim-rs:reservation.rs:251-348`；反例 `08-dwarfcorp` 空 catch 与 `10-project-porcupine` 不存档 Job。
4. 热/温/冷分层与位压缩：热列每 tick 读写（位置/需求/动作/意图/手持/tier），温层 `BeliefStore/wound/pregnancy` 有上限可淘汰，冷层 `LifeArchive` 分页整页写档；需求千分比 `u16`、分数 Q12 `i32`、枚举 `#[repr(u8)]`、`flags: u16`；模拟内禁止 `String`，用 `SymbolId(u32)` 与 `EventId + 参数枚举`；临时缓冲放 `World` 持有的 `Scratch`，CI 以 `alloc_per_step.p95 == 0` 为门槛。依据：`20-powder-toy:Particle.h:5-22`、`Simulation.h:38-84`（56 B 定长粒子 + 空闲链表）、`08-dwarfcorp:VoxelData.cs:12-41`。

**LOD 与离屏模拟**（详见第 03 册 §2）：

5. 模拟 LOD 只由持久模拟状态分区决定并随存档保存：L0 完整个体（活跃块内/被命令或事件唤醒；感知规划 1–2 tick、移动每 tick）、L1 简化代理（4–10 tick 哈希错峰、缓存意图/直线移动）、L2 统计群体 `GroupAgent`（8–16 tick 或事件触发；成员永久 ID 可确定性展开 `expand(seed, group_id, tick)`）、L3 rtsim 表（10 tick 错峰/季节事件/可选跳期）；场层分活跃块精算、积分块（`SimMode::Integrated{last_tick}`，8 tick 错相）、rtsim 表三档。**镜头/缩放只影响渲染 LOD，不得修改规则档位**；玩家若想聚焦某聚落，用显式“关注”命令进命令日志与存档（待主进程确认 UI 入口）。依据：裁决 C-03、D-02；`16-veloren:server/src/rtsim/tick.rs:521-537,653-670`、`rtsim/src/rule/npc_ai/mod.rs:97-190`；反例 `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`。
6. 切换带迟滞（进入 L0 连续 2 次为热、退出连续 4 次为冷），每次切换写 `TierChanged` 事实并入档；提升/降级走“流入/流出/补算”三闸门：降级把个体压成统计并保留成员 ID 列表、释放 Job/预留/路径请求、做人口/持有物/伤害账本守恒断言；升级 `catch_up(last_tick, now)` 按累计 dt 与离散概率批量结算缺失事件，相位由永久 ID 派生而非顺序。
7. 跳帧/分频必须累计 dt 并按 `1-(1-p)^dt` 类规则换算概率（小概率查表、避免运行时 `powf/expf` 进裁决）；低频随机用 `derive_seed(entity, feature, time_bucket)`；失败也进冷却。积分补结必须是 `(state_at_last_tick, last_tick, now_tick, chunk_params)` 纯函数并与逐步精算等价（误差界入档），否则改为同函数分帧延迟结算；验收为“全图精算”与“热块+镜头移动”在同一检查点 `world_hash` 相等，且存档保存每块 `SimMode/last_tick`。依据：`16-veloren:rtsim/src/ai/mod.rs:89-96`、`06-rim-rs:crates/rimworld_sim/src/think.rs:358-392`；D12-08 裁决。

**个体心智、脚本与决策边界**（详见第 03 册 §4–§5、§7）：

8. 需求为慢变量（千分比/`focus_level`）+ 阈值表 + 迟滞（enter > exit）+ 饱和曲线查表；心情 `mood = base + Σ Thought.value`，Thought 带 `source_key/expires_at/value/stack` 可过期可按来源撤销；特质/状态效果按 `source` 可逆撤销并由校验器检查 `on_expire` 逆操作；`BeliefStore` 与 `Memory`（8 短 + 8 长 + 核心）定长有界（Belief ≤32），置信度 100/70/60×0.6/下限 20，`root_event` 去重环，`Message` 带 TTL；听觉为有界 Dijkstra 事件而非场。依据：`36-df-structures:df.personality.xml:1326-1340,1408-1414,1462-1466`、`08-dwarfcorp:DwarfThoughts.cs:58-66`、`27-neighborly:effects/effects.py:27-249`、草案 05 §2。反例：`11-porcupine-fork:NeedState.cs:19-47` 与 `27-neighborly:components/business.py:308-310` 的“声明不接线”。
9. `Intent{kind, target, score: Q12, reason, priority_class 0..4, data_version, since, deadline}`；硬约束抢占表 0 脚下危险 → 1 受击 → 2 护幼 → 3 灾害 Cue → 4 `hunger≥0.95`；效用打分见第 03 册 §4.5；排序 `(score DESC, priority_class DESC, kind_rank ASC, target_id ASC)`；被放弃的 `IntentKind` 进冷却（觅食 40/追猎 60/逃离 0 tick）并加 `commit_bias=0.15`；伤害/情绪只通过权重修正与决策倾向进入，不直接改状态。依据：草案 05 §3.1–3.4；`01-ashfolk:src/simulation/society/decisions.ts:185-213`。
10. 数据驱动边界：物种/神话生物/关系规则/状态效果进 RON；`RuleDef{id, on, when, then, priority, weight: Q12, cooldown, tags, source}` 的 `when`/`then` 为闭合枚举 `Condition/Effect`，未注册类型加载期报错或安全降级并计入覆盖率；效果只写 `EffectQueue`，串行提交阶段按 `(priority DESC, rule_id ASC, subject_id ASC, target_id ASC)` 应用，同 tick 同 `(rule, subject, target)` 至多一次；周期规则按 `(tick + hash_offset(subject_id)) % N == 0` 错峰；关系表按标签规则展开 + 位集预过滤 + `ev_index/tag_index/pair_cache`，禁止 N×N 手写与每实体扫全规则。依据：`research-content-creature-rules.md` §3–4；`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533,562`、`07-keeperrl:effect_type.h:435-543`。
11. 脚本层（`wb_script`）只依赖 `wb_core + wb_api`；内核只认识 `ScriptHost` trait；脚本仅在 `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 被调用，输入为只读 `Observation`（自身组件视图、半径内感知摘要、聚落聚合、订阅事件），输出为白名单 `Intent`；只扩展四类——考虑项/条件纯函数、权重/效用曲线数据、宿主事务内可按 source 回滚的 Effect/完成回调、注册到宿主类型表并 schema 校验的自定义工作/事件/节点元数据；**每 tick 核心循环不调脚本**；不得直接改世界、不得持有实体引用；宿主提供派生 RNG、限时/限调用/限内存沙箱、错误告警与降级（失败回退原生 AI）；脚本实例状态按 `<script_id, version, blob>` 独立分区进快照；VM（Rhai/Lua/WASM）蓝图阶段只做离线评估不承诺。LLM 仅宏观领袖/外交/编年史提案 + 候选集 + 规则裁决 + 模板 fallback + 落档，IO 不持世界锁、不进每 tick 个体循环。依据：裁决 D-09、C-04；`synthesis/themes/04-architecture-paradigms.md` §7.5。
12. 影响图定位：粗格 i16 双缓冲、事件来源写入、读旧写新；只服务效用 `exposure/danger`、Context Steering 12 方向 `Danger` 与宏观读数，不进入 `PassGrid`/A* 代价/流场权重；不入 `world_hash` 或整数化后入哈希；`[设计]` 低置信，若调参不可读则退回简单距离/威胁打分。依据：T69 覆盖薄弱；`15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:113-114`；`12-mindustry` `AvoidanceProcess` 双缓冲。

**适用边界**：默认档（1024²/2,000 具名 + 20,000 统计群体）不启用抽象人口，仅压力档启用且 HUD 标注、不进 `LifeArchive`；L1 简化代理与 GroupAgent 允许“无逐候选 A*/直线移动”，但接触/战斗/被点选必须物化；L0 之外不得执行完整效用+路径。脚本层 L0（数据 DSL/LifeEvent/Effect/Trait）先于 L1 沙箱；Mod 数据热重载只影响新世界或显式应用。配套的时间/AI/寻路总契约见同目录 [时间、AI 与寻路契约](2026-12-17-vol-03-time-ai-pathfinding-contract.md)。

## Alternatives considered

- **通用 ECS 作为模拟数据库（bevy_ecs / hecs / shipyard / SS14 式运行时 ECS / Thrive 式 Arch）** — 最强论据：组件组合、查询、变更检测、事件与并行调度开箱即用；SS14 用 ECS + 定向事件撑起 1,100+ 系统与 11,537 原型，Thrive 用属性声明式生成 `SimpleBarrier(2)` 时间槽，`14-space-station-14` 的 `EntityLookupSystem` 复用物理宽相位树。否掉原因：SS14 自身查询仍是组件字典枚举，作者注“将来用 Arch”，Content.Server 有 2,233 个 `[Dependency]` 系统字段；本作核心复杂度在“万级数据规则 + 固定 8 阶段 + 确定性顺序”，ECS 的调度/变更检测收益兑现有限而迭代序（archetype）不利确定性；序列化仍需自写；`16-veloren` 的 rtsim 也把离屏层放在 ECS 之外。保留在场实例子域引入 ECS 的三条重访条件，并保留 `hecs` 为备选。
- **末槽填洞（swap_remove）删除实体** — 最强论据：无空洞、内存紧凑、遍历连续，`02` 草案曾这样写。否掉原因：槽位变动破坏同 tick 内句柄稳定与“按槽位并行的 SoA 列”，且需在同一函数同步 `id_to_slot`、空间桶、调度队列、脏标志，漏一处即悬垂引用。改为“alive 位 + free 栈 + 阶段 8 压实”，外部一律 `PermId`。
- **相机/距离驱动模拟 LOD（06-rim-rs `camera.rs:30-42`、Veloren 距离同步降频）** — 最强论据：渲染焦点即算力分配依据，实现简单、玩家观感好，RimWorld 复刻在“玩家始终在场的小队殖民地”场景下工作良好。否掉原因：蓝图铁律“镜头不改变模拟”与 D-02/C-03 裁决冲突；同存档换窗口/缩放会出现不同结果，回放/联机不可复现；前作证据“单帧仅约 10% 单位执行 AI 按模拟状态分频”。保留为可选的“性能模式”并明确不入回放；默认用持久模拟状态 + 显式“关注”命令。
- **未加载 NPC 常驻 ECS 休眠实体（16-veloren 被否方案）** — 最强论据：同一套组件/查询/存档路径，无需双轨；小世界简单。否掉原因：全图 1024×1024 区块的内存与过滤成本不可控、ECS 无统一序列化路径、休眠实体在 awaken 时重新进入系统有大量排序/重建。改用 rtsim 表 + 稳定 `ActorId` + 提升/降级三闸门。
- **行为树协程 + 多态长动作作为个体执行层（08-dwarfcorp `Act`、18-cataclysm-dda `activity_actor`）** — 最强论据：写“走→等→挖”像同步代码，等待零成本；`activity_actor` 按类型注册表恢复长动作很完整。否掉原因：`IEnumerator` 机器状态不可序列化，任务/状态不入档导致读档丢订单（`10-project-porcupine` 同病）；`18` 新老字段双轨长期拖累。改为纯数据 `Job{kind, stage}` + 分桶 driver，行为和黑板进纯数据字段，读档按类型注册表恢复。
- **纯概率人生事件不加冷却/互斥（27-neighborly 原样）** — 最强论据：极简、数据量小、`EventConsiderations` 可扩展、`LifeEvent` 同时是行为与记录，宏观历史密度高。否掉原因：`GetDivorced/BreakUp` 的 `(0.5+(1-romance))/2` 恒 ≥0.5 导致已婚者每月必被抽，`StartDating` 对已有伴侣只降到 0.05；无候选索引是 O(角色×事件)；`event_id` 在候选构造时就分配导致稀疏 ID 与顺序敏感。保留公式与流程，补齐五件事（冷却、互斥、每周期上限、候选索引、`parent_event_id`）。
- **脚本直接挂任意事件/每 tick 回调/运行时编译 Mod 代码（Porcupine `functionName`、31 反射私有成员、11 运行时 C# 编译）** — 最强论据：扩展能力最强、Mod 作者可做复杂行为；运行时编译开发快。否掉原因：字符串契约缺失运行时才失败（`10-project-porcupine`）、私有成员无 ABI（`31-neomodloader`）、无沙箱破坏公平与确定性；`08-dwarfcorp` 570 处空 catch 与 `12-mindustry` 吞异常说明静默失败不可接受。改为白名单 `Observation → Intent`、四类扩展、决策点调用、限时沙箱与失败回退。
- **影响图进入寻路代价或替代 `PassGrid`** — 最强论据：把“危不危险/值不值得去”一次算进路径，`12-mindustry` 在选下一格时叠加 `avoidance` 简单直接。否掉原因：危险主观（按物种/阵营不同），任何单位/火/战斗变化都会让全部流场/路线失效，且项目群无完整 AI 影响图实现；影响图应只做打分/steering，临时阻断走 `Blockers.hash`。

## Consequences

- **收益**：实体存储迭代严格按槽位/ID 升序、每列可独立序列化/位压缩、无宏魔法，可写零分配断言；永久 ID 跨档/跨模式/存档引用稳定，死亡与出生只有一个入口，读档可重建全部索引；LOD 与镜头解耦后回放/联机/长跑可复现，统计群体仍保留成员 ID 可追溯；提升/降级有守恒断言与补算闸门，避免“数值凭空变化”；规则与行为模板数据化后新增物种/规则不改主循环，加载期校验与未读字段审计把“数据写了但代码没实现”变成可观测债务；脚本/LLM 只在决策边界以只读输入影响白名单输出，失败可降级、不破坏确定性与热路径预算。
- **代价与已知上限**：① 需要自己写列访问/索引/预留/压实/序列化，内容增多后注册点会分散（`01-ashfolk` 作者自述新增火山改 35 文件是前车之鉴，须靠类型登记表与加载期校验）；② 压实与句柄更新要停机一帧的代价（阶段 8）并需全覆盖测试；③ 稀有旁表有 `slot_to_dense` 两向映射的维护成本，扩容/压实要同步；④ LOD 迟滞与 `TierChanged` 入档增加少量状态与测试面；积分补结若不满足等价性只能退化为分帧延迟结算，2048² 远区成本可能回到预算压力；⑤ 压力档抽象人口必须显式标注且不进个人档案，可能损失部分可追溯性；⑥ 脚本层 L1 沙箱（wasmi/wasmtime/带 fuel 的 Lua）的确定性、fuel 计量与状态迁移为高风险项，蓝图阶段只做离线评估；⑦ 影响图为 `[设计]` 低置信，参数未定；⑧ `prototype/sim-core` 尚无 `Table<T>`、四档 LOD、脚本沙箱的实测，本 Note 的判断来自专题/研究稿与源码常量。
- **触发重访的信号**：① 独立模拟系统 >约 200 个、查询组合爆炸或需运行时热插拔系统——评估在场子域引入 `hecs 0.11.4`；② 槽位压实耗时进入 P95 或出现句柄悬垂——改“仅阶段 8 压实”为分块压实或增大槽位/改变身份编码；③ 同种子“全图精算 vs 热块+镜头移动”哈希不一致或积分误差超界——停用积分补结，改同函数分帧延迟结算；④ 玩家反馈“点开某聚落想高保真观察”——落地显式“关注”命令并补 UI/命令日志/存档；⑤ 统计群体被攻击/玩家点选后数量或成员对不上——检查 `expand` 与提升三闸门守恒断言；⑥ 脚本 Mod 导致哈希不一致或单步超预算——收缩脚本到宏观决策点或关闭 L1 只保留 L0 数据 DSL；⑦ 失败日志大量“未知 JobKind/未知 Condition”——检查数据加载校验与覆盖率报表；⑧ 若引入 ECS 作视图层之外的用途——按 D-03 重审。

## Verification

- 设计与锚点见 `synthesis/volumes/03-time-entities-ai-pathfinding.md` §2–§5、§7 与 `synthesis/CONFLICT_ADJUDICATION.md` C-01…C-04、D-02、D-03、D-09，以及 `synthesis/themes/04-architecture-paradigms.md` §7、`06-agent-ai-jobs.md` K1–K7、`12-save-determinism-replay.md` D12-08。
- 落地后应存在的门禁：`cargo tree -p wb_sim -e normal` 无 Bevy/IO/脚本依赖；`cargo test -p wb_sim` 的 `Table` 世代/压实测试、`kill_entity` 预留/占用清理不变量、LOD 提升/降级守恒测试、`RuleDef` 校验与 `validate-content`；`wb_headless longrun` 的观察者一致性与 LOD 切换顺序无关测试；`wb_headless fault --all` 的死亡换槽/预留泄漏/迭代中结构修改注入；脚本层的契约测试（超时/超预算/异常必须回退原生且 StateHash 可复现）。
