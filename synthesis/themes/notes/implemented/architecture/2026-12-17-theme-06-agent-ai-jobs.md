# Agent Note: 专题 06 推荐技术路线：可见个体效用+声明式工作+预留，宏观考虑式人生事件

Status: implemented

## Problem

《新世界盒》要在同一条世界时间线上同时容纳：玩家可见、可点开查一生的具名个体（要走路、拿放、吃睡、情绪、技能、被玩家打断、多人不抢同一块食物/同一格）；数十上百种生物、职业、建筑与工作类型的数据化扩展；离屏/历史层数万至数百万人口的数百年演化；固定步长下的确定性回放与版本化存档；以及 I-01 脚本 API 与可选 LLM 叙事的扩展边界。若不确定主导范式，团队会在“数据化思考树 / 效用权重 / 行为树 / HTN / 事件抽签”之间摇摆，或在工作调度上先写全局任务队列后被删任务、抢目标、相机依赖 LOD 与随机流串扰拖垮。本专题从 43 个项目与 8 个核心项目的源码/深挖中提炼出可执行的推荐路线。

## Decision

本路线采用“**按可见性与数量分层，默认效用权重 + 纯数据工作 + 阶段机 + 声明式预留**”，并把思考树、HTN、行为树降为局部可选扩展：

1. **四层分工**
   - **宏观/离屏角色层（数万至百万、月/年步进）**：注册式人生事件（LifeEvent）抽签或事件驱动加权决策。每个事件类实现 `instantiate(subject)`（硬资格+角色绑定）、若干纯函数“考虑项” `fn(event)->f32`、`execute()` 与一句可读文本；概率用带否决算术平均 `P = (base + Σ_{s>0} s) / (1 + #{s>0})`（`s==0` 否决、`s<0` 忽略），仅 `P≥0.5` 进候选并按 `P` 加权抽 1；每角色每周期至多 1 个随机事件。必须补：每个 `(角色, 事件类型)` 冷却、互斥标签、每角色每周期上限、按组件/标签的候选索引、`parent_event_id` 因果链（`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`；`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-210`；冷却/互斥为对 `27` 缺陷的修正：`plugins/default_events.py:607-725`）。
   - **可见个体层（≤约 2,000）**：每次决策先快照只读事实（需求、情绪、位置、可达、装备、时间表等，参考 `06-rim-rs` 的 `PawnFacts`，`crates/rimworld_sim/src/think.rs:48-97`），再由“数据化权重/效用选择器”在候选中选一个 `Job`。权重表进数据（`01-ashfolk` 的 13+5 项 `WORK_OPTIONS`，`work-planner.ts:38-52`），加权抽取而非全体同刻硬切换；主导权衡用整数键 `(主优先级, 自然优先级, -距离/代价)`，不把分数塞进大浮点数（对 `06-rim-rs:work.rs:129-173` 的改进）。
   - **关键个体层（英雄/将领/使节，可选）**：HTN/多步规划作为后台异步作业，显式栈回滚 + 黑板快照 + 4ms 队列 + 每 tick 有限配额（`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:26, 178, 342`、`HTNPlanJob.cs:39-60`）。默认不启用。
   - **小队与阵营层**：小队共享订单环 + 成员 `orderIndex` 轮转 + 角色→站位/后撤规则 + 自动补装（`09-goblin-camp:Include/Goblin/Mechanism/Squad.hpp:31-52`、`Source/Mechanism/Squad.cpp:70-75`）；阵营用条件触发器表（人口/资源/被盗/建筑/邻近/已征服…×概率取 max + 冷却/季节/实力比门控），仿 `07-keeperrl:village_behaviour.cpp:169-241`，但把公式与阈值外置为数据。

2. **工作（Job）与执行**
   - `Job` 是纯数据、可序列化：`{kind, forced, urgency, start_tick, targets[], stage}`，阶段用枚举（Goto/Work/Pickup/Carry/Chew…），执行由按 `JobKind` 分桶的 driver 推进，返回 `JobEvent`（`06-rim-rs:crates/rimworld_sim/src/job.rs:521-532`、`sim.rs:3860-4114`；`01-ashfolk:src/simulation/society/jobs/job.ts:77-84`）。新工作类型优先加“阶段枚举 + 注册 driver”，不在 `Sim` 加字段。
   - 打断分硬到软：`UNWAVERING`（逃跑/袭击）永不打断，`STEADFAST`（防守/战斗/使节）只在快饿死时打断，其余按快饿死/夜晚/季节/途中冻僵判断；玩家命令可抢占且先释放旧预留（`01-ashfolk:src/simulation/society/decisions.ts:185-213`）。

3. **调度与分配**
   - 供给与领取分离：建筑/库存阈值/世界事件/玩家命令四类“造活”，Job 池按 `queued/blocked/claimed/working/done/cancelled` 显式状态；缺料/不可达置 blocked 并由事件唤醒（`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-322`；`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:47-62`；`11-porcupine-fork:Assets/Scripts/Models/Job/JobManager.cs:76-110`）。
   - 匹配：每轮每桶（按区域/职业/优先级分桶）最多 20 个任务做有界匈牙利（边权 `10000-距离 -2000(缺工具)`，`09-goblin-camp:Source/Task/JobManager.cpp:376-402`）或代价堆贪心（代价含负载因子，`08-dwarfcorp:DwarfCorp/TaskManagement/TaskManager.cs:63-99`）；优先级结合等待时长与运输成本（`13-widelands:src/economy/request.cc:282-330`）；失败冷却 + `attemptMax` 重试上限。
   - 互斥三件套：目标预留（物品/格/层/Pawn，带 `max_pawns`/`stack_count`、`(owner, job_id)` 精确释放）、站位占用（行比 job 活得久）、在途清单（`06-rim-rs:crates/rimworld_sim/src/reservation.rs:48-62, 251-348`；`09-goblin-camp:Include/Goblin/Task/Job.hpp:45-70`；软预留 120s TTL 见 `11-porcupine-fork:Assets/Scripts/Models/Inventory/Inventory.cs:110-135`）。自研改为 `HashMap<Target, SmallVec<Row>>` + `(owner, job_id)` 索引；**先匹配后移除**，禁止“先 `RemoveAt` 再判断”。

4. **需求、情绪、技能、记忆**
   - 需求是慢变量 + 阈值表：0..100（或 DF 式 `focus_level` 0..400 / `need_level`），到阈值触发紧急行为（`36-df-structures:df.personality.xml:1408-1414`；`08-dwarfcorp:DwarfCorp/Components/AI/CreatureStats-Status.cs:13-67`）。
   - 心情 = 基线 + ΣThought（可读、去重、带过期、带来源字段），`mood = 50 + Σ(modifier)`，负面想法/欠薪/亲友死亡进入阈值事件（`08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:58-66`；情绪/思想枚举与 8+8+核心记忆参考 `36-df-structures:df.personality.xml:1326-1340, 1462-1466`）。
   - 特质/状态效果是可按 `source` 撤销的效果束；技能有成长/生锈/降级计数；所有需求/岗位要求必须有唯一写入口与端到端接线测试（反例：`11` 的 `NeedState` 死分支、`27` 的 `requirements=[]`）。

5. **频率、预算与确定性**
   - 每实体 1–15 档 `update_rate` + `hash_offset(id)` 相位错峰 + 累计 `tick_delta`（`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1367`、`hash.rs:8-25`、`camera.rs:13-16`）；离屏可按 `(seed+tick)%10` 错峰并行并累计 dt（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125`），概率门用 `dt<=1 ? p*dt : 1-(1-p)^dt`（`16-veloren:rtsim/src/ai/mod.rs:89-96`）。
   - **LOD 档位由逻辑规则固定或入档，不由相机/窗口尺寸临时决定**（修正 `06` 的 `view::update_rates_from_camera` 问题）；低频随机用 `derive_seed(entity, feature, time_bucket)` 独立子流、冷却只存 `last_try_tick`（`06-rim-rs:crates/rimworld_sim/src/think.rs:358-392`）；查询/预览用独立 RNG 流。存档权威状态 + 读档重建派生 + 存时清易失缓存（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152`）。

6. **数据驱动与 I-01 脚本边界**
   - 类型主键用稳定枚举（`NodeKind/WorkGiverKind/JobKind`），字符串仅作兼容别名；条件/权重/Effect 进原型文件，加载期校验 + 启动覆盖率体检（`06-rim-rs:crates/rimworld_sim/src/think.rs:832-1014, 1199-1248`；`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-210`）。
   - **脚本 API（I-01）只扩展四类**：考虑项/条件纯函数（输入只读 `AgentFacts`/事件）；权重与效用曲线（数据）；`Effect`/任务完成回调（宿主事务内、可回滚）；自定义工作/事件元数据（注册到宿主类型表并做参数 schema 校验）。宿主提供只读快照、派生 RNG、限时/限调用沙箱与错误告警；**每 tick 核心循环不调脚本**，脚本只在决策边界/事件/任务完成时被调用；脚本不得直接改世界或持有实体引用。LLM 仅在宏观领袖/外交/编年史等决策边界作提案源（候选集 + 规则裁决 + 模板 fallback + 落档），不进个体循环。

7. **调试与验收**
   - `think_trail`（根→giver 路径）、Job 账目守恒（生成 = 完成 + 取消 + 阻塞 + 进行中）、心情来源、`unsupported` 节点覆盖报表、单实体“为什么没干活”诊断；基准用例：新殖民地/新世界 N 刻内完成“采集→吃→睡→建”闭环且无任务丢失（参考 `06` 的 `colony_loop.rs` 思路与 `01` 的 Playwright 端到端）。

## Alternatives considered

- **纯数据化思考树（RimWorld 式 ThinkTree）作为所有个体的主导范式** — 最强论据：`06-rim-rs` 证明它能把优先级表、条件、概率门、子树挂点、未知节点安全降级全部收进 XML，`SubtreesByTag` 让 Mod 不改解释器即可插入行为，且 `PawnFacts` 纯函数条件极易单测（`think.rs:222-575, 327-340, 667-701`）。否掉的原因：它的本质是“每次从根全量重算的选择器”，没有 running/success 状态、没有跨 tick 任务记忆（深挖 §1.2），仍需 `WorkGiver` 扫描器与 driver；迁移到自研时还要背上“类名字符串键 + 每次思考重建候选 + 每候选 A*”的性能包袱（`work.rs:211-233, 562-569`），且它对“需求→情绪→打断”链路没有统一数据模型。保留其“数据化条件/权重表 + 优先级表 + 覆盖率体检”思想，降级为可选的表现/Mod 层。
- **协程行为树（DwarfCorp Act）或 GOAP/HTN 作为通用个体 AI** — 最强论据：`08-dwarfcorp` 的 `Act` 用 C# 迭代器把 `Select/Sequence/Parallel/Repeat/Wait` 写得像同步代码，等待寻路/动画零成本（`Act.cs:17-78`、`Select.cs:37-59`）；`14/15` 的 HTN 能表达多步任务、可中断、黑板回滚与任务复用（`HTNPlanJob.cs:39-60`；`npcs.md:3-147`），`18-cataclysm-dda` 的行为树+utility+oracle 在大内容量下也可维护。否掉的原因：行为树的运行态不可序列化，`08` 的 Job 与角色状态不入档导致读档丢玩家订单；HTN 需要预算/配额（`14` 只敢给 128 个活跃 NPC 4ms 队列）并带来黑板/分支遍历/算子注册的复杂度；GOAP 在 42 份材料中零实现，不能作为有证据的选项。仅在少量关键个体上保留可选 HTN。
- **全局中央工作队列 + 全量最优匹配（匈牙利/拍卖）作为默认调度** — 最强论据：`09-goblin-camp` 的有界匈牙利（每桶 20 条、`10000-距离`、缺工具 `-2000`）能在一次指派里把工具错配与距离同时优化（`JobManager.cpp:376-402`）；`10/11-porcupine` 的三路分流与两遍扫描让“缺料/不可达”有明确语义（`JobQueue.cs:47-62`；`JobManager.cs:76-110`）。否掉的原因：`10` 已实锤先删后判丢任务；全局最优在 O(n³) 或每任务两次 A* 下成本随工人/任务平方级增长，`09` 不得不把每桶截到 20、`08`/`09` 的线性扫描在大工地成为热点；`06`/`07` 的分布式声明式预留更并行友好。采用“分桶小批量匹配 + 预留三件套”的混合。
- **纯宏观 LifeEvent（Neighborly 式）作为全部角色的唯一范式** — 最强论据：`27-neighborly` 用每个角色每月一次在 17 类事件里按“带否决算术平均 + 阈值 0.5 + 加权抽 1”就能以低保真跑数百年，状态小、天然可序列化（`life_event.py:288-318`、`systems.py:782-835`）；`03-worlds` 的 JSON 决策让 AI 与玩家共用同一数据化引擎（`ModDecision.cs:191-210`）。否掉的原因：它没有坐标、日程、移动、任务队列、需求/情绪，`GetDivorced/BreakUp` 恒 ≥0.5 会导致每月必离，候选在构造期消耗共享 RNG 与稀疏 ID（`plugins/default_events.py:607-725`）；对可见个体无法解释“它为什么走不到那块食物”。因此只作为宏观/离屏层的默认范式，并强制补冷却、互斥与因果链。

## Consequences

- **收益**：决策、任务、执行、互斥四面解耦，新行为优先改数据/注册 work giver 而不动主循环；Job 与阶段枚举可序列化，读档后任务、冷却、预留可恢复；无中央锁，便于分片与后台预算；需求/想法/情绪可解释、可 Mod、可单测；宏观层以考虑式事件低成本覆盖数百年历史；脚本与 LLM 被限制在低频扩展面，不污染确定性与性能；`think_trail`/任务账目/自检覆盖率让“不干活、丢活、随机漂移”可定位。
- **代价与已知上限**：需要自研维护一套 `AgentFacts` 快照与候选倒排索引，否则会重演 `06` 每次思考重建候选、每候选 A* 的性能悬崖（`work.rs:211-233, 562-569`）；数据化条件/权重表（无论是否用思考树）都会带来“拼写错误静默降级”的加载期校验成本；后验的宏观-微观提升/降级与 `ActorId` 一致性（参考 `16-veloren`）是后续大工程；HTN/行为树若被引入为“通用解”，需支付运行态序列化与配额成本；每个需求/岗位/订单字段都必须有接线测试，否则容易重演 `NeedState` 死分支与 `requirements=[]` 硬编码（`11`、`27`）；LOD 档位若入档会增大存档并限制跨画质回放（我们接受“回放=同档位”的约束）。
- **触发重访的信号**：① 单一实体决策超过每 tick 预算的固定比例（例如 2,000 个体 × 60 tick 下 AI 占 >3ms），或候选扫描出现 O(N²) 热点 → 上加空间/组件倒排、桶化与后台 LOD，而非换范式；② 需要“多步、可失败重试、跨区域”的关键个体（英雄/使团/工程）成为核心玩法 → 启用可选 HTN 模块并对计划/黑板做显式存档；③ 数据里出现 >50 种节点/work giver 且团队频繁改条件 → 把中心 `match` 升级为注册表 + 构建期代码生成，并引入更严格的 schema；④ 脚本 Mod 提出高频逐个体回调需求 → 先扩展“事件驱动的考虑项/Effect”或批处理 hook，若仍不满足再评估受限沙箱 VM 与调用配额；⑤ 若需求把宏观人口扩到数百万且要求“每个都有人格” → 回到宏观 LifeEvent/聚合 + 突出个体层，而不是给所有个体上完整 AI。
- **验证路径**：`think_trail` 与单实体诊断；Job 账目守恒与“先匹配后移除”的 property test；小规模基准（N 个体 × M 工作类型 × K tick）与固定种子回放哈希（参考 `06-rim-rs` 的 `tests/colony_loop.rs`/`differential*.rs` 与 `13-widelands` 的无头回归思路）；现有世界模板上的端到端用例（缺粮→采集→吃→情绪恢复；火灾→逃跑/取水；玩家强制工作→抢占并释放旧预留；存档-读档-继续与不存读逐 tick 一致）。

## 关联锚点与详实附录

- 本专题主报告：`synthesis/themes/06-agent-ai-jobs.md`（含证据地图、8 组冲突裁决、10 段伪代码/公式、99 条证据锚点与详实附录索引）。
- 决策所依据的核心深挖：`reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md`、`reports/07-keeperrl/DEEP_DIVE_ai_ecology_squads.md`、`reports/08-dwarfcorp/DEEP_DIVE_voxel_plan_ai.md`、`reports/10-project-porcupine/DEEP_DIVE_JOBS_AND_AI.md`、`reports/27-neighborly/DEEP_DIVE_social_events_story.md`。
- 本次源码核验入口：`repos/06-rim-rs/crates/rimworld_sim/src/{think.rs,work.rs,reservation.rs,sim.rs,hash.rs}`、`repos/07-keeperrl/{monster_ai.cpp,task_map.cpp}`、`repos/08-dwarfcorp/DwarfCorp/TaskManagement/{TaskManager.cs,ControlFlow/Select.cs}`、`repos/09-goblin-camp/{Include/Goblin/Task/Job.hpp,Source/Task/JobManager.cpp}`、`repos/01-ashfolk/src/simulation/society/{work-planner.ts,decisions.ts}`、`repos/27-neighborly/src/neighborly/{systems.py,life_event.py}`、`repos/14-space-station-14/Content.Server/NPC/HTN/{HTNPlanJob.cs,HTNSystem.cs}`、`repos/16-veloren/rtsim/src/{ai/mod.rs,rule/npc_ai/mod.rs}`。
