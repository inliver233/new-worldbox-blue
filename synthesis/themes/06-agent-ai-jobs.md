# 专题 06：智能体 AI：需求、思考树、效用、行为树与工作调度

> 专题定位：从 43 个项目里提炼“个体/群体智能体如何感知、决策、干活、被存档、被扩展”的可复用内核，并为自研《新世界盒》给出分层 AI 与工作调度架构 | 核心相关项目：06-rim-rs、07-keeperrl、08-dwarfcorp、09-goblin-camp、10-project-porcupine、11-porcupine-fork、01-ashfolk、27-neighborly、18-cataclysm-dda、13-widelands、14-space-station-14、16-veloren、36-df-structures | 置信度：高（范式与机制均有源码/深挖锚点；GOAP、影响图、WorldBox 内部 AI 等薄弱项已显式降级）

## 一句话结论

可见个体一律采用“**数据化权重/效用选择 → 纯数据工作（Job） → 阶段机执行 → 声明式预留三件套**”，宏观/离屏角色用“**考虑式人生事件抽签**”，思考树与 HTN 只作可选的局部扩展；自研首选 **效用评分 + 工作阶段枚举 + 预留，不上纯行为树/GOAP**。

## 执行摘要（≤600 字）

**共识**：① 决策与执行分离——选择器（数据化树/效用权重/考虑式抽签）只产出纯数据 `Job`，由按 `JobKind` 或阶段枚举分派的驱动器执行（`06-rim-rs`、`01-ashfolk`、`09-goblin-camp`、`18-cataclysm-dda`）；② 互斥不靠中央队列，而靠“目标预留 + 站位占用 + 在途清单”三件套，按 `(pawn, job_id)` 精确释放（`06-rim-rs`、`09-goblin-camp`、`11-porcupine-fork`）；③ 工作优先级 = 整数优先级 + 自然优先级 + 距离/技能/工具代价，并做失败冷却与重试上限（`06-rim-rs`、`09-goblin-camp`、`13-widelands`、`08-dwarfcorp`）；④ 慢变量（需求/情绪/技能/冷却）与快变量（位置/动作进度）分离，情绪用可累加的 Thought 列表（`08-dwarfcorp`、`36-df-structures`）；⑤ 大规模靠分频、哈希错峰、累计 dt 与思考频率 LOD（`06-rim-rs`、`16-veloren`）。
**最大分歧**：范式之争（G07）——`06` 数据化思考树 + 优先级、`07/01` 效用权重、`08/18` 行为树/协程、`14/15` HTN、`27/03` 考虑式事件各执一词。裁决：**按可见性与数量分层**；可见个体用效用权重 + Job 状态机；宏观/离屏角色用人生事件抽签；仅英雄/将领等少量关键个体可选 HTN；GOAP 在 42 份材料中零实现，不得写成“已有实现”。
**首要行动**：先立 `AgentFacts → Selector → Job(阶段枚举) → Driver → Reservation` 五件套内核与“思考轨迹/任务账目守恒”调试面；把 LOD/错峰速率纳入配置或存档，保证回放一致；脚本 API（I-01）只扩展条件、考虑项、权重与 Effect，不进每 tick 热路径。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 06-rim-rs | 思考树（ThinkTree）解释器、WorkGiver 列表、预留三件套、哈希错峰/相机 LOD | 强 | `06-rim-rs:crates/rimworld_sim/src/think.rs:222-226`；`work.rs:129-173`；`reservation.rs:48-62`；`sim.rs:1356-1367` | 数据化“选择树”按 class 字符串求值，叶子产 Job；无中央队列，靠预留互斥 |
| 07-keeperrl | 效用行为栈权重支配剪枝、ByCollective 首命链、TaskMap、村庄触发器 | 强 | `07-keeperrl:monster_ai.cpp:1224-1262`；`task_map.cpp:64-90`；`village_control.cpp:413-425`；`time_queue.h:35-50` | 每回合重评 3–6 个行为 + 跨回合任务对象；行动时刻分桶的时间队列 |
| 08-dwarfcorp | Task/TaskManager、Act 协程行为树、需求/Thought、事件导演 | 强 | `08-dwarfcorp:DwarfCorp/TaskManagement/TaskManager.cs:63-99`；`ControlFlow/Select.cs:37-59`；`Components/AI/DwarfAI.cs:335-345`；`Components/AI/DwarfThoughts.cs:58-66` | 全局可比较 Task + C# 迭代器协程 BT；线性扫描与恒定小规模的权衡 |
| 09-goblin-camp | Job 前置链/预留、有界匈牙利匹配、需求内部作业、小队订单、阵营目标 | 强 | `09-goblin-camp:Include/Goblin/Task/Job.hpp:45-70`；`Source/Task/JobManager.cpp:376-402`；`Source/Mechanism/Squad.cpp:70-75`；`Source/Entity/NPC.cpp:268-290` | 20+20 上限匈牙利指派；需求自动生成 internal 作业并可抢占 |
| 10-project-porcupine | JobQueue 三路分流、State 链式状态机、Claim TTL | 强 | `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:47-62`；`JobQueue.cs:114-153`；`Character.cs:326-364`；`State.cs:14-35` | 三路分流与链式 State 清晰，但 `GetJob` 先删后判会丢任务 |
| 11-porcupine-fork | JobManager 两遍扫描（类别→优先级→A* 剪枝）、Inventory.Claim 120s | 强 | `11-porcupine-fork:Assets/Scripts/Models/Job/JobManager.cs:76-110`；`Assets/Scripts/Models/Inventory/Inventory.cs:110-135` | 先挂起缺料/不可达任务，再对候选做带 maxPathTime 早停的 A* |
| 01-ashfolk | 三层 AI（危险反射/岗位状态机/周期重评）、权重工作选择、打断分类 | 强 | `01-ashfolk:src/simulation/society/work-planner.ts:38-52`；`work-planner.ts:216-250`；`decisions.ts:185-213`；`jobs/job.ts:77-84` | `Job.update(tick): Job \| null` 小对象 + 权重抽取；打断分为 UNWAVERING/STEADFAST/NIGHT |
| 27-neighborly | LifeEvent 概率考虑式抽签、事件史先写后执行 | 强 | `27-neighborly:src/neighborly/systems.py:782-835`；`life_event.py:288-318`；`life_event.py:389-410` | 每月每角色至多一事；带否决算术平均；缺冷却/互斥 |
| 18-cataclysm-dda | activity_actor 多态长动作、NPC 行为树 + utility、怪物 plan/move | 中强 | `18-cataclysm-dda:src/activity_actor.h:18-60`；`src/player_activity.h:54-73`；`src/behavior_oracle.cpp:40-89` | 长动作多态、按类型恢复；新老双轨拖累；怪物仅 3 个数据目标 |
| 13-widelands | Bob 任务栈 + 信号、DefaultAI 任务池、Request/Supply/Transfer 优先级 | 强 | `13-widelands:src/logic/map_objects/bob.h:77-100`；`bob.h:195-211`；`src/economy/request.cc:282-330`；`src/ai/defaultai.cc:232-315` | 可序列化任务栈帧；经济请求优先级公式；AI 500ms 节流任务池 |
| 14-space-station-14 | HTN 异步规划器（显式栈回滚/4ms 队列/128 NPC 配额）、DoAfter | 强 | `14-space-station-14:Content.Server/NPC/HTN/HTNPlanJob.cs:39-60`；`HTNSystem.cs:178-190`；`HTNSystem.cs:342-352`；`Content.Shared/DoAfter/DoAfter.cs:14-40` | HTN 是“可中断异步作业 + 每 tick 有限配额轮转”；DoAfter 带取消条件 |
| 15-ss14-docs | HTN 黑板/分支遍历记录、Context Steering 12 方向 | 中强 | `15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:3-147` | 任务单例无状态、状态在黑板；规划可跨 tick |
| 16-veloren | rtsim 离屏 Actor 表、Action 组合子、优先级 Tree、错峰 + 累计 dt | 强 | `16-veloren:rtsim/src/ai/mod.rs:150-190`；`rtsim/src/ai/mod.rs:656-672`；`rtsim/src/rule/npc_ai/mod.rs:97-125`；`npc_ai/mod.rs:1500-1520` | 组合子 + 优先级抢占；`(seed+tick)%10` 错峰并行；离屏/在场双模式 |
| 36-df-structures | 需求 focus_level/need_level、170 情绪/282 思想、8+8+核心记忆、job 259 类 | 中强 | `36-df-structures:df.personality.xml:1326-1340`；`df.personality.xml:1408-1414`；`df.job.xml:1726-1740` | 慢变量需求 + 快变量情绪/思想的完整数据模型；求职堆 2000 上限 |
| 03-worlds | JSON 表达式决策加权选择、assignOn 事件钩子、格级人口群 | 强 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-210`；`Events/Event Generation/EventGenerator.cs:136-219` | AI 与玩家共用同一套数据化决策；无个体对象、事件驱动跳日期 |
| 19-citybound | Household graveness、市场扇出估价、无全局队列 | 中强 | `19-citybound:cb_simulation/src/economy/households/mod.rs:219-242`；`market/mod.rs:193-233` | 需求缺口×重要度→top5→市场扇出→usefulness/时长 |
| 20-powder-toy | STKM 4 相步态 FSM、FIGH 反应式状态机 | 中 | `20-powder-toy:src/simulation/STKM.cpp:805-827`；`FIGH.cpp:62-200` | 小规模无需行为树；无寻路、靠碰撞与卡住计数 |
| 02-gaia-maker | 无个体 AI；每格槽位 + 动物存量 + 6 时代文明 | 中 | `02-gaia-maker:src/planet/mod.rs:54-74` | 行星尺度用“格内存量/文明状态机”拿 80% 叙事密度 |
| 24-alien | 无任务/寻路；按细胞类型的工作队列；12×16 神经网络 | 中 | `24-alien:source/Engine/Impl/Kernels/CellProcessor.cuh:39-59` | 个体是 GPU 处理器，不是调度意义上的智能体 |
| 25-fantasy-map-generator | 无 NPC；统一 Dijkstra 扩张；战斗模拟器 6 tick 一回合 | 中 | `25-fantasy-map-generator:src/model/political/battle/battle.ts:863` | 宏观“AI”= 评分开销 + 波前扩张，不是个体决策 |
| 23-thrive | 无 Needs/Job 式个体 AI；Auto-Evo 生态位 | 弱 | `23-thrive:src/auto-evo/Miche.cs:213-309` | 生态演化不是智能体调度，可作离屏批量评估参照 |
| 33-zhulu-rebuild | 确定性骰、分帧年度队列、LLM 史官（叙事外挂） | 中 | `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`；`Scripts/Interop/LlmEmperorService.cs:70-260` | 不直接做个体 AI；提供确定性随机与“LLM 只作异步叙事”样板 |
| 32-worldbox-mcp | 反射 WorldBox 内部对象模型；Actor AI 不可见 | 中（桥自身）/低（宿主 AI） | `32-worldbox-mcp:docs/game-api-notes.md:15-183` | 双注册表层+双向 tile 引用；**宿主 AI/任务/寻路为盲区** |
| 34-worldbox-multiplayer | Follower 被动模拟子集、写入口拦截 | 中 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:786-861` | 权威主机下 Follower 的“视觉子集”是一种 AI LOD 的极端形式 |
| 28/29/30 LLM 系 | LLM 从合法候选提案/叙事，规则裁决 | 中 | `28-cultivation-world-sim:src/classes/ai.py:50-120`；`30-worldbox-llm:server.js:333-344` | 宏观 LLM 只应出现在决策边界，不进每 tick 个体循环 |
| w03-keeperrl-wiki | 触发条件表驱动部落 AI、移民加权吸引 | 中 | `w03-keeperrl-wiki:reports/w03-keeperrl-wiki/REPORT.md`（RoomTrigger 0.0003 等见摘要） | 用“房间/物品/行为事件×概率”表驱动国家 AI，而非行为树 |

## 共识与最佳实践

1. **决策与执行分层：选择器只产出纯数据工作，驱动器按阶段推进**
   - 机制：`06-rim-rs` 的 `ThinkTree` 只做“选择树”求值，返回 `ThinkResult{job, tag, trail, queue}`，`Job` 是 `{def, kind, forced, urgency, start_tick}` 的纯数据，34 个 `JobKind` 变体各自内嵌阶段枚举（`Goto/Build/GotoSource/CarryToCell…`），由 `tick_job` 顺序询问 19+ 个 driver 返回 `JobEvent`（`06-rim-rs:crates/rimworld_sim/src/think.rs:222-226`、`crates/rimworld_sim/src/job.rs:521-532`、`crates/rimworld_sim/src/sim.rs:3860-4114`）；`01-ashfolk` 把 `Job` 做成只有一个 `update(tick): Job | null` 的可替换小对象，切任务即返回新对象（`01-ashfolk:src/simulation/society/jobs/job.ts:77-84`）；`18-cataclysm-dda` 用多态 `activity_actor` 把长动作逻辑独立成对象、壳只存进度与类型、读档按类型注册表恢复（`18-cataclysm-dda:src/activity_actor.h:18-60`）。
   - 为什么：Job 可序列化、可注入、可做“目标丢失检测”；决策与执行互不污染；调试能看到“为什么选了这个”。
   - 代价：`06` 的 34 变体集中枚举 + `tick_job` 大顺序链在类型上千时成为维护瓶颈；`18` 的旧字段双轨长期拖累（`src/player_activity.h:54-73`）。
   - 适用条件：所有规模的个体模拟；新增工作类型优先加“阶段枚举 + 注册 driver”，而非在 `Sim` 里加字段。
2. **阅读“事实快照”再决策，条件/权重是纯函数**
   - 机制：`06-rim-rs` 在 `think_for` 一次性把 26 个字段快照成 `PawnFacts`（饥饿、休息、心情、温度、能否到地图边、精神态…），条件函数 `condition(class, node, &PawnFacts) -> Option<bool>` 是纯读函数（深挖 `06-rim-rs:reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md` §1.5，源码 `crates/rimworld_sim/src/think.rs:48-97, 667-701`）；`27-neighborly` 的每个 `@event_consideration` 是 `event -> float` 的静态纯函数；`16-veloren` 的 `NpcCtx` 暴露只读世界/时间/收件箱/随机，动作在 `tick` 中推进状态（`16-veloren:rtsim/src/ai/mod.rs:150-190`）。
   - 为什么：决策可单测（`06` 的 `think.rs:1250-1532` 用手写 XML 直接跑解释器），可用只读快照喂给并行/后台规划而不锁世界。
   - 代价：每次思考要做快照与候选重建（`06` `think_for` 每次重建十余个候选 Vec 是其头号性能热点，深挖 §2.7/§6.4）。
   - 适用条件：候选数量可控（每类工作 ≤几十）；超大规模必须先建索引（见第 6 条）。
3. **工作互斥用声明式预留三件套，而不是中央调度锁**
   - 机制：`06-rim-rs` 用 `ReservationManager`（物品/格/天花板/地板/Pawn，`max_pawns` + `stack_count`，`STACK_ALL=-1`）、`DestinationManager`（站位，“行比 job 活得久”，release 只把 `job` 置 None 并标 obsolete）、`EnrouteManager`（在途材料）三张表；预留行以 `(pawn, job_id)` 为键，`cleanup_job` 精确释放，`die()` 额外清理他人对死者的预留（`06-rim-rs:crates/rimworld_sim/src/reservation.rs:48-62, 251-348`；深挖 §2.4）。`09-goblin-camp` 的 `Job` 直接内嵌 `preReqs/parent/reservedEntities/reservedSpot/reservedContainer/reservedSpace/tool`，析构时统一释放并对 `connectedEntity` 级联 `CancelJob`（`09-goblin-camp:Include/Goblin/Task/Job.hpp:45-70`、`Source/Task/Job.cpp:64-79`）。`10/11-porcupine` 用 `Inventory.Claim` 带 120 秒 TTL 的软预留（`11-porcupine-fork:Assets/Scripts/Models/Inventory/Inventory.cs:110-135`）。
   - 为什么：无全局锁、无单点瓶颈；预留失败可在 `start_job` 回滚；幂等 `can_reserve` 允许同一块食物最多 10 人共享（`MAX_FOOD_RESERVERS=10`）。
   - 代价：线性 `Vec`/`list` 扫描是 O(rows)；同一目标被低优先级先占后，高优先级无法抢占（`06` 只有玩家强制 Prioritize 才 `release_others_on`）；`DestinationManager` 与 `ReservationManager` 互不检查，可能语义重叠。
   - 适用条件：任何“多人抢物/抢格”的模拟；自研必须改为 `HashMap<Target, SmallVec<Row>>` 并按 `(owner, job_id)` 建索引。
4. **先匹配后移除、失败可回滚、账目守恒**
   - 机制：`10-project-porcupine` 的 `JobQueue.GetJob` 在循环里先 `jobQueue.RemoveAt(i)` 再判断条件，条件失败不回插且 `i++` 跳项，任务静默丢失（`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153`）；文档给出的正确写法是“先 `CanBeDoneBy` 再 `RemoveAt`”。`09-goblin-camp` 用 `attempts/attemptMax(5)` 与 `Fail()` 递归使父作业失败并 `Remove`，避免无限重试；`11-porcupine-fork` 把不可达/缺料任务挂起并订阅库存/房间事件唤醒（`11-porcupine-fork:Assets/Scripts/Models/Job/JobManager.cs:76-110`）。`01-ashfolk` 的 `claimedPlant`/`releaseClaim` 在换任务时释放认领。
   - 为什么：任务丢失会让玩家订单与殖民地流程无声停摆；账目守恒（生成 = 完成 + 取消 + 阻塞）是验证 AI 不“摸鱼/丢活”的第一指标。
   - 代价：挂起表需要事件驱动的唤醒点（`10` 的不可达队列只在 `FurnitureManager.OnRemoved` 重评，瓦片变化不触发，是覆盖盲区）。
   - 适用条件：有等待/阻塞态的任务队列；自研以“任务状态机 queued/blocked/claimed/working/done/cancelled + 事件重评”取代纯列表。
5. **工作优先级 = 整数主优先级 × 自然优先级；emergency 用阈值二次分流**
   - 机制：`06-rim-rs` 的 `WorkSettings.priorities: Vec<i32>`（0 关，1 最高…4 最低；非手动模式 humanlike 启用类型一律按 3 处理），`giver_lists` 计算 `score = naturalPriority + (4 - priority) × 100_000` 稳定降序展开 giver，并先求“最紧急非紧急类型的优先级”作阈值，把 `emergency` giver 分离到紧急列表（`06-rim-rs:crates/rimworld_sim/src/work.rs:96-103, 129-173`）；默认只启用按相关技能均值排序的前 6 个非 always-active 工作类型（`INITIAL_ACTIVE_WORKS=6`）。`13-widelands` 的请求优先级为 `weighting(priority) × max(1, 等待时长) × max(1, 30000 - cost)`，并对被逐出的工人做 18 秒黑名单（`13-widelands:src/economy/request.cc:282-330`）。
   - 为什么：整数主键避免浮点大数与比较抖动；自然优先级保留数据表内的工艺顺序；等待×成本项让“长期挨饿的需求”和“近处的活”自动平衡。
   - 代价：`06` 把分数塞进 f32，可读性差且有 100000 倍权重；`13` 的 cost 以毫秒计并硬编码 30000；`06` 每次思考重算 giver 列表。
   - 适用条件：个体/建筑工作池；自研用 `(主优先级, 自然优先级, -距离/代价)` 元组排序即可，emergency 可改为带 `is_urgent` 标签的二级队列。
6. **工作供给与工人分配解耦：先“造活”，再“领活”**
   - 机制：`09-goblin-camp` 的 `StockManager` 从建筑 products 与树 components 反推可生产物，按 `minimums - typeQuantities` 每秒生成砍树/采沼铁/工坊生产/倾倒作业（`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-322`）；`07-keeperrl` 的 `TaskMap` 不集中生成，由 `MinionActivities::generate` 按活动惰性生成任务，工人 `getClosestTask` 从 `taskByActivity[activity]` 桶取最近/可转移任务（`07-keeperrl:task_map.cpp:64-90`）；`01-ashfolk` 的 `WORK_OPTIONS` 在每次 `chooseWork` 时按条件与权重产出候选（`01-ashfolk:src/simulation/society/work-planner.ts:38-52, 216-250`）；`10-project-porcupine` 的 `JobQueue.Enqueue` 三路分流：缺料入 `jobsWaitingForInventory[missingType]`、不可达入 `unreachableJobs`、否则入 `SortedList`（`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:47-62`）。
   - 为什么：把“世界需要什么”与“谁有空/会做/离得近”分开，可独立测试与调参；需求驱动型工作天然形成经济闭环。
   - 代价：`09` 的 `availableList` 是 `std::list` 线性扫描，作业上千时收集阶段 O(N)；`07` 的 `getClosestTask` 每次调用 `canPerform` 自定义条件。
   - 适用条件：殖民地/聚落模拟；WorldBox-like 的聚落层应保留“建筑/库存阈值造活 + 个体领活”双段结构。
7. **有界匹配：小批量精确指派 + 大规模近邻贪心**
   - 机制：`09-goblin-camp` 的 `AssignJobs` 每个优先级、menial/expert 各最多收 20 个作业，构造方阵并用匈牙利算法 O(n³) 求最大权匹配；边权 `10000 - 距离`，缺工具 `-2000`，空位填 1（`09-goblin-camp:Source/Task/JobManager.cpp:376-402, 376-518`）；`08-dwarfcorp` 用 `GetBestTask` 线性扫按 `Category`/`Feasible`/`Priority` 过滤、`cost = ComputeCost × (1 + 已分配数)` 建贪心，其匈牙利 `AssignTasks`/`CalculateOptimalAssignment` 全仓无调用者（`08-dwarfcorp:DwarfCorp/TaskManagement/TaskManager.cs:63-99`）。
   - 为什么：20 上限把 O(n³) 的矩阵规模压在可接受范围（“数组太大明显变慢”的作者注释）；贪心可在 O(N) 内做完并天然偏向负载低的个体。
   - 代价：`09` 每 tick 多轮收集仍 O(N)；`08` 的 `OnVoxelChanged` 遍历全部任务、`GetBestTask` O(任务数)，大工地是热点（深挖 §2.2）。
   - 适用条件：≤数百工人的聚落；自研可在小批量用匈牙利，规模化退回“按区域+职业桶的优先队列 + 最小代价堆”。
8. **按个体间隔思考 + 哈希错峰 + 冷却/概率门的独立随机流**
   - 机制：`06-rim-rs` 的 `interval_part` 用 `update_rate.clamp(1,15)` 与累计 `tick_delta`，到期即 `tick_interval`；`hash_offset(id) = hash_combine_int(id, 169_495_093)` 给不同实体错开相位（`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1367`、`hash.rs:8-25`）。`ThinkNode_ChancePerHour_Constant` 每节点 2500 tick 冷却、先记账再抽签，并用 `hash(entity_id, node_key, hour_bucket)` 派生独立流 `push_state_seeded` 抽完弹回，主流不被扰动（`think.rs:358-392`；`rand.rs:158-186` 的 `mtb_event_occurs` 对 `chance<1e-4` 放缩）。`16-veloren` 离屏 NPC 用 `(seed+tick)%10` 分十批、累计 10 tick 的 dt 再算（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125`）。
   - 为什么：把峰值摊平且不改变行为速率；派生种子让“低频随机”与全局随机流互不串扰，冷却只需存 `last_try_tick`。
   - 代价：`06` 的相机依赖 `update_rate` 会让“带渲染运行”的结果依赖窗口大小/缩放（深挖 §3.4、§6.4 坑 2）；为对齐原游戏而保留的无意义抽签（`sim/combat.rs:178`）是反面教材。
   - 适用条件：所有周期/低频逻辑；自研的 LOD 速率必须固定或入档，概率门统一用 `derive_seed(entity, feature, time_bucket)`。
9. **LOD/关注度分级必须配“累计 dt + 与 dt 无关的离散概率”**
   - 机制：`06-rim-rs` 视野内按缩放取 `update_rate` 1–5、视野外恒 15（`06-rim-rs:crates/rimworld_sim/src/camera.rs:13-16, 30-42`；`sim.rs:156, 277`）；`16-veloren` 的 `discrete_chance(p)` 在 `dt<=1` 时线性钳制、否则 `1-(1-p)^dt`（`16-veloren:rtsim/src/ai/mod.rs:89-96`，带单测）。`34-worldbox-multiplayer` 的 Follower 只跑视觉/动画/弹道等子集，是对“不在场者”的极端降级（`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:786-861`）。
   - 为什么：跳帧不配累计 dt 会改变行为速率；用概率幂公式可保持每秒事件率一致。
   - 代价：LOD 改变结果——回放/多人无法重放带渲染运行；`34` 关 AI 之外还必须逐写入口拦截。
   - 适用条件：可见性/距离分级；自研把“每实体 update_rate/是否离屏”纳入存档或由固定规则推导，回放时使用同一档位。
10. **需求是慢变量 + 阈值；心情用可解释的 Thought 列表**
    - 机制：`36-df-structures` 的 `personality_needst{id, focus_level(满足时到 400), need_level(低于 0 后下降速度)}`、30 种 need、`personality_moodst{emotion_type(170 项), strength, thought(282 种 unit_thought_type), severity}`、短期 8 + 长期 8 + 核心记忆三层（`36-df-structures:df.personality.xml:1326-1340, 1408-1414, 1462-1466`）；`08-dwarfcorp` 五个阈值（Hunger 95/15、Energy 99/15、Happiness 49/20、Health 0.8/0.15、Boredom 20/15）与 `Happiness = 50 + ΣThought.HappinessModifier`、按描述去重、带过期（`08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:58-66`、`CreatureStats-Status.cs:13-67`）；`09-goblin-camp` 的渴/饿/累直接生成 `internal` 作业并回滚当前任务，`hunger>48000` 可同类相食（`09-goblin-camp:Source/Entity/NPC.cpp:268-290, 314-356`）；`01-ashfolk` 的 `hunger/warmth/energy/health ∈ 0..1` 由 `updateNeeds` 每 tick 结算阈值（`01-ashfolk:src/simulation/society/needs.ts:22-41`）。
    - 为什么：可解释（UI 可列“为何不开心”）、可存档、可 Mod 加 Thought；慢变量允许低频批处理，心情只在事件时变化。
    - 代价：阈值太多会散落硬编码；`11-porcupine-fork` 的 `NeedState.needPercent/biggestNeed` 从未赋值、`27-neighborly` 的 `JobRole.requirements=[]` 被硬编码，导致“声明了但没接线”。
    - 适用条件：所有具名个体；自研需求必须“有唯一写入口 + 阈值进数据表 + 单测覆盖接线”。
11. **加权随机抽取而非硬优先级，能自然表达“紧迫度/短缺”，但必须补冷却与互斥**
    - 机制：`01-ashfolk` 的 `chooseWork` 把所有可提供工作按需求权重（`gather = 4 × foodNeed`、`tend = 9`、`hunt = 3.2×foodNeed + 冬 1.5`）累加后按 `random*totalWeight` 线性命中，年长者对重活 ×0.25（`01-ashfolk:src/simulation/society/work-planner.ts:216-250` 及 `:39-183` 表）；`27-neighborly` 每小时一次事件抽签，候选权重 = 概率值，阈值 0.5 是门不是再掷骰（`27-neighborly:src/neighborly/systems.py:795-835`）；`07-keeperrl` 在权重单调不增前提下对行为打分做支配剪枝（`07-keeperrl:monster_ai.cpp:1224-1262`）。
    - 为什么：少量数据即可显示“缺粮时都去采集”的群体行为；避免所有个体同刻切任务。
    - 代价：纯概率缺冷却/互斥时，`GetDivorced/BreakUp` 的 `(0.5 + (1-romance))/2` 恒 ≥0.5，已婚者每月必被抽（`27-neighborly:plugins/default_events.py:607-725`）；`01` 没有个体职业偏好与持续记忆。
    - 适用条件：宏观角色与聚落层；必须加“事件冷却、互斥标签、每角色每周期至多 N 事、按组件/标签的候选索引”。
12. **小队 = 共享订单 + 角色/阵型 + 补装；阵营 = 触发条件表驱动的目标机**
    - 机制：`09-goblin-camp` 的 `Squad` 并行存 `orders/targetCoordinates/targetEntities`，成员各自维护 `orderIndex` 由 `GetOrder` 轮转（`09-goblin-camp:Include/Goblin/Mechanism/Squad.hpp:31-52`、`Source/Mechanism/Squad.cpp:70-75`），`GetSquadJob` 先按武器/护甲类别补装，再执行 GUARD（找 RANGEDADVANTAGE 高地）/FOLLOW（`Source/Entity/NPC.cpp:1895-2014`）；`07-keeperrl` 的 `CollectiveTeams{creatures, teamOrders(set), active}` 只有 `STAND_GROUND/FLEE` 两令，`FighterPosition{MELEE/HEALER/RANGED}` 决定追击/治疗/后撤，`VillageBehaviour` 的 13 种 `AttackTrigger` 各给概率、取最大值后除以 `updateFreq=0.1` 还原每秒概率（深挖 `07-keeperrl:reports/07-keeperrl/DEEP_DIVE_ai_ecology_squads.md` §2.2–2.3；`village_behaviour.cpp:169-241`）。
    - 为什么：轮转订单几乎零状态；导师/阵型/触发条件表让“群体行为”可从数据扩展，而非行为树。
    - 代价：`09` 的 PATROL 只在 UI 与 `Order` 枚举存在、AI 无分支；`07` 的触发公式硬编码在 cpp 数据不可调；村庄触发器 `max` 会让“高频触发”淹没低频策略。
    - 适用条件：WorldBox-like 的军队/使团/袭击者；自研用“订单环 + 角色→站位规则表 + 条件触发器（含冷却/季节/实力比）”即可。
13. **扩展面走“中心枚举/注册表 + 数据表 + 启动覆盖率体检”**
    - 机制：`06-rim-rs` 的 `work_giver_for` 是约 190 行的 `match giver_class`，未知类以 `NoWork` 占位保持列表长度，`support_stats()` 启动统计覆盖并打印（深挖 §1.8；`think.rs:832-1014`）；`07-keeperrl` 80+ `Effect` 变体 + `AttackTrigger` + 数据 Buff；`03-worlds` 把全部决策/事件迁进 JSON 表达式（`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-210`）；`w03` 用 `RoomTrigger "THRONE" 0.0003`、`StolenItems` 等表驱动部落 AI；`18-cataclysm-dda` 的 259 种 `job_type` 与 26 种 `activity_event_type` 全部是枚举数据（`36-df-structures:df.job.xml:1726-1740`、`df.activity.xml:65-99`）。
    - 为什么：新增内容不改主循环；未实现节点安全降级而非崩溃；覆盖率报告把“数据里写了但代码没实现”变成可观测债务。
    - 代价：字符串类名做键依赖外部命名；Def 里拼错会静默 `NoWork`；`10/11` 的字符串函数名契约无加载期校验是反面（`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs` 等）。
    - 适用条件：需要 Mod 的 WorldBox-like；自研用稳定 `NodeKind`/`WorkGiverKind` 枚举作主键、字符串仅作兼容别名，并在加载期校验。

## 分歧、冲突与裁决建议

### K1（回应 G07 主冲突）个体 AI 主导范式：数据化思考树 vs 效用权重 vs 行为树 vs 考虑式事件 vs HTN

- **正方 A（数据化树 + 优先级）**：`06-rim-rs` 用 XML 思考树按 `class` 字符串求值、未知节点降级、`SubtreesByTag` 成为数据级 Mod 挂点，配合 `giver_lists` 公式与 emergency 分流，能完整复刻“工作优先级表”的复杂语义（`06-rim-rs:crates/rimworld_sim/src/think.rs:222-575, 327-340`；`work.rs:129-173`）。最强论据：规则、条件、参数与扩展点全部在数据里，新增种族/职业不改代码。
- **正方 B（效用权重）**：`07-keeperrl` 每回合只评 3–6 个行为、权重降序支配剪枝，作者结论是“比行为树/GOAP 省配置且可序列化”；`01-ashfolk` 用权重表 + 加权随机就产生合理分工，`Job` 是小对象（`07-keeperrl:monster_ai.cpp:1224-1262`；`01-ashfolk:src/simulation/society/work-planner.ts:216-250`）。最强论据：数据量与实现量最小、天然产生差异化与紧迫度。
- **正方 C（行为树/HTN/考虑式）**：`08-dwarfcorp` 的 C# 迭代器 `Act` 让“走→等→挖”写起来像同步代码且等待零成本（`08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:17-78`）；`14/15` 的 HTN 是可中断异步规划、任务单例无状态、黑板可回滚（`14-space-station-14:Content.Server/NPC/HTN/HTNPlanJob.cs:39-60`；`15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:3-147`）；`27-neighborly`/`03-worlds` 的考虑式/加权 JSON 决策是宏观历史的首选。
- **适用边界与裁决**：这不是“谁淘汰谁”，而是**按可见性 × 数量 × 任务跨度分层**：
  1. 可见个体（≤约 2,000，需要走路/拿放/工作位）：**效用评分/权重选择 + 纯数据 Job + 阶段机**（B 为主，A 的“数据化条件/权重表 + 优先级表”作为其数据层）；默认不写完整行为树。
  2. 宏观/离屏角色（数万至百万级、月度/年度步进）：**考虑式人生事件抽签或事件驱动加权决策**（`27`/`03`），不建模坐标与日程。
  3. 少量英雄/将领/使节（多步规划、可中断）：可选 **HTN**，后台时间片队列 + 每 tick 配额（`14` 的 4ms 队列 / 128 NPC 上限），且只占个体总数极小比例。
  4. 行为树（`08`）只在“动作序列需要可组合的 running/并行/重试语义”的局部使用；若采用必须把树状态做成可序列化（`08` 的 `IEnumerator` 不可序列化、任务不存档是硬伤，见 §12 坑）。
  5. **GOAP 零实现**（42 份材料无案例，`01`/`27` ESSENCE 只是说“无需 GOAP”，`18` 是“行为树+utility+oracle 混合比纯 GOAP 贴近实际”），自研不得写成“参考项目已用”。`07` 的效用栈不得称 GOAP。
- **置信度**：高。

### K2（回应 G07 子冲突）中央工作队列 vs 分布式声明式预留

- **正方（中央队列）**：`10-project-porcupine` 的三路分流 + 优先级 `SortedList`、`11-porcupine-fork` 的“两遍扫描（类别/优先级 → A* 最短路径）”最直观，便于统一公平与“最多 N 个搬运工”类配额（`11-porcupine-fork:Assets/Scripts/Models/Job/JobManager.cs:76-110`）；`09-goblin-camp` 的 `waitingList/availableList[priority]/failList` 也把全部作业收在一处，可做全局匈牙利（`09-goblin-camp:Source/Task/JobManager.cpp:172-249`）。
- **反方（分布式预留）**：`06-rim-rs` 每个空闲 Pawn 在自己的 interval tick 独立思考，靠 `ReservationManager` 互斥，没有全局优先级队列，天然并行友好、无队列饥饿；`07-keeperrl` 从 `TaskMap` 按活动桶拉最近/可转移任务；`01-ashfolk` 根本没有全局任务表（`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`；`07-keeperrl:task_map.cpp:64-90`）。
- **代价对照**：中央队列最坏对每个任务做两次 A*（`11`），或 O(n³) 矩阵受 20 上限约束（`09`），且 `10` 已实锤 `GetJob` 丢任务；分布式预留的 `Vec` 线性扫描同样是 O(rows)，且无全局“最紧急的活优先派最闲的人”。
- **裁决**：**混合两段式**——① 供给侧维护按区域/职业分桶的 Job 池（小批量全局匹配 ≤20 用匈牙利，或代价堆贪心）；② 领取侧用声明式预留三件套（目标/站位/在途）解决并发冲突；③ 线程模型若并行，则每个分片只读 Job 池、用 atomic claim 或中心串行派发，禁止“先删后判”。自研默认按此实现；只有当工人数 <100 且任务粒度粗时才考虑全局最优匹配。
- **置信度**：高。

### K3（回应 G07 子冲突）行为树/协程 vs 状态机/阶段枚举

- **正方（行为树/协程）**：`08-dwarfcorp` 的 `Act` 用 C# `IEnumerator<Status>` 写 `Select/Sequence/Parallel/Repeat/While/Condition/Domain/Wrap/Wait`，等待寻路/动画零成本，`CreatureAI.ChangeTask` 由任务生成行为树（`08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:17-78`、`ControlFlow/Select.cs:37-59`）；`18-cataclysm-dda` 的 NPC 决策树 + utility 在大量日常行为上也自然（`18-cataclysm-dda:src/behavior_oracle.cpp:40-89`）。
- **反方（状态机/阶段枚举）**：`01-ashfolk` 的 `Job.update(tick): Job | null` 小对象和 `10/11` 的 `JobState→HaulState→MoveState` 链可序列化、可单测；`01` ESSENCE 明言“无需行为树/GOAP 就能产生合理分工”；`20-powder-toy` 的 4 相步态 FSM 与 FIGH 反应式状态机对小规模更划算（`20-powder-toy:src/simulation/STKM.cpp:805-827`、`FIGH.cpp:62-200`）。
- **裁决**：**阶段枚举/状态机为主，行为树不上升为全局范式**。若团队坚持 BT，仅将其作为“局部动作序列壳”（类似 `08` 的 `GoToVoxelAct`），并把执行状态落到 `Job` 的阶段枚举/黑板，保证读档可恢复；`18` 的教训（新老双轨、`activity_actor` 多态必须配 `deserialize_functions` 注册表）是采用多态活动时的必付成本。
- **置信度**：高（源码语义对比清晰）。

### K4（回应 G14 联动）思考频率 LOD 与确定性/回放

- **正方（按关注度降频）**：`06-rim-rs` 相机缩放直接写回每 pawn `update_rate`（1–5 与 15）；`16-veloren` 离屏 NPC 按 `(seed+tick)%10` 并行并累计 dt；`34` 的 Follower 只跑视觉子集（`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-190`）。
- **反方（确定性优先）**：`17-project-alice`、`13-widelands`、`06-rim-rs` 的差分测试都要求同种子同输入逐 tick 一致；`06` 的 deep dive 明确指出 headless 测试默认 15、与带渲染运行不同，`[推断]` 这是“逐 tick 对拍”与真实运行的差异来源（深挖 §3.4、§6.4 坑 2）。
- **裁决**：分频/错峰本身不破坏确定性，**但速率/相位必须由固定规则或存档字段决定，不能由相机/窗口尺寸临时决定**。自研建议：`update_rate = f(距离档, 是否离屏)` 的档位由逻辑刻与实体位置算，或随存档保存；概率门用 `derive_seed`；所有跳帧逻辑用累计 dt 或 `1-(1-p)^dt`；回放/联机模式固定为“全速/同档”。若必须复刻“相机 LOD”，将其作为可选的性能模式并明确不入回放。
- **置信度**：中高（`06` 的结论来自源码结构与注释，未运行；`16` 有单测）。

### K5（回应 G10/G19 联动）个体需求驱动 vs 宏观考虑式/市场驱动

- **正方（个体需求/情绪）**：`36-df-structures`/`08`/`09` 证明“需求→阈值→心情→离职/罢工/同类相食”能用很小状态产生好叙事（`36-df-structures:df.personality.xml:1408-1414`；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:58-66`）。
- **反方（无个体/事件驱动）**：`03-worlds`（格级人口群 + JSON 决策 + 事件驱动跳日期）、`02-gaia-maker`（每格结构/动物存量 + 6 时代）、`27-neighborly`（无坐标、月步进 LifeEvent）都能以极低成本跑数百年历史（`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2391`；`02-gaia-maker:src/planet/mod.rs:54-74`）。
- **裁决**：**双层 LOD**：玩家可见/可点开的个体做完整 needs/Thought/Job；离屏与历史层用聚合统计（每格/每户的缺口、总量、阈值）+ 低维考虑式事件；两者用稳定 ID 与“突出个体（英雄/领袖）”衔接，并在进入视野时按聚合结果实例化（参考 `18` 的 horde 代理与 `16` 的 Loaded/Simulated 提升）。不要试图给百万人口都跑 ThinkingTree。
- **置信度**：高。

### K6（回应 G07 子冲突）工作分配算法：匈牙利全局最优 vs 贪心代价 vs 市场/请求竞价

- **正方（匈牙利）**：`09-goblin-camp` 用 `10000-距离`（工具不符 `-2000`）做最大权匹配，在 20+20 上限内把工具与工人的错配降到最低（`09-goblin-camp:Source/Task/JobManager.cpp:376-518`）。
- **正方（贪心/代价）**：`08-dwarfcorp` 的 `cost × (1 + 已分配数)` 兼顾距离与负载；`11` 用 `FindMinPathTime` 带 `maxPathTime` 早停的 A* 剪枝（`08-dwarfcorp:DwarfCorp/TaskManagement/TaskManager.cs:63-99`；`11-porcupine-fork:Assets/Scripts/Models/Job/JobManager.cs:76-155`）。
- **正方（请求优先级/市场）**：`13-widelands` 的 `weighting × max(1, 等待) × max(1, 30000 - cost)` 把等待饥饿与运输成本连续化（`13-widelands:src/economy/request.cc:282-330`）；`19-citybound` 的 `graveness = -amount × importance` 与 `deal_usefulness = Σ(delta × graveness) / duration` 让家庭按“缺口×重要度/行程时间”选报价（`19-citybound:cb_simulation/src/economy/households/mod.rs:219-242`）。
- **裁决**：**小批量（每轮每桶 ≤20）匈牙利** + **更大规模的代价堆贪心（含负载因子）** + **等待时间项**是 WorldBox-like 的甜点；不要对所有实体做全局最优。市场式竞价只在有价格/报价实体时值得引入；自研聚落层用“库存缺口造活 + 等待时长 × 距离代价”即可获得 80% 效果。
- **置信度**：高。

### K7（回应 G11 联动）LLM/脚本是否进入个体决策环

- **正方（LLM 作为每角色决策者）**：`28-cultivation-world-sim` 每个空闲角色每轮一次 prompt 选动作（小规模 9 NPC/3 宗门才成立）；`29-phos` 让 LLM 裁定国家行动但双层 clamp。
- **反方（规则裁决）**：`28` 本身也是“LLM 只从合法选项提案、规则裁决”，`33-zhulu-rebuild` 把 LLM 当异步、可熔断、结果落档的叙事外挂，`30-worldbox-llm` 的“LLM 直接写状态”被列为反面教材；`28` 高频凡人另有 `background_npc` 模板事件层不调 LLM。
- **裁决**：自研的每 tick 个体循环**绝不调 LLM**；LLM 仅在“宏观领袖决策/外交对话/编年史扩写”这类低频、决策边界处作为提案源，受候选集约束 + 结构校验 + 本地模板 fallback，且结果入档。脚本 API（I-01）同理：脚本只交付**条件/考虑项函数、权重、Effect、自定义 JobGiver/节点元数据**，由宿主在只读事实快照上调用并给派生随机流；调度、预留、阶段机、存档等热路径留在 Rust 核心（边界见行动项 S6）。
- **置信度**：高（多项目一致）。

## 算法与数据结构速查

### 1. 思考树求值（姿态：选择器；来源 `06-rim-rs`）

```text
// 输入: tree(root ThinkNodeSpec), ctx(ThinkContext: 只读事实快照 + 输出槽 + think_data)
// MAX_DEPTH = 64；未知 class → ctx.unsupported.insert(class); return None（安全降级）
function eval(node, ctx, depth, trail):
    if depth > 64: return None
    trail.push(label(node))
    r = eval_inner(node, ctx, depth, trail)
    if r is None: trail.pop()        // 只保留成功路径
    return r

function eval_children(node, ctx, depth, trail):
    for child in node.sub_nodes:      // Priority / Tagger / Conditional 同此语义
        r = eval(child, ctx, depth+1, trail)
        if r is not None: return r
    return None

// PrioritySorter（唯一带权选择器，think.rs:288-314）
function eval_priority_sorter(node, ctx):
    min_p = param("minPriority") or 0.0
    working = []
    for c in node.sub_nodes:          // 随机插入“洗牌”，非 Fisher-Yates；消耗 n-1 次 RNG
        at = rng.range(0, len(working)-1)
        working.insert(min(at, len(working)), c)
    loop:
        best = argmax_{c in working} { p(c) : p(c) > 0 and p(c) >= min_p }  // 严格 >，平局取靠前
        if best is None: return None
        r = eval(best, ctx)
        if r is not None: return r
        working.remove(best)          // 该子节点本次无工作，排除后再挑
```

- 权重表（`think.rs:645-662` 等）：Food 9.5、Work 9.0/5.5/3.0/2.0（按时间表 Anything/Work/Sleep/Joy·Meditate）、Rest 8.0、Joy 6.0/7.0/2.0；其余节点 0（注意：0 优先级包装节点在 `PrioritySorter` 下永不被选）。
- **数值注意点**：洗牌消耗 RNG，n 变化会改变后续随机流；自研若不做逐位复刻，可在权重平局时用 `hash(entity, node)` 的确定性 tie-break，而不消耗主流。

### 2. 工作优先级公式与紧急分流（`06-rim-rs:crates/rimworld_sim/src/work.rs:96-173`）

```text
prio(t) = (manual or not humanlike) ? stored_priority[t] : (stored_priority[t] > 0 ? 3 : 0)
threshold = 999
types = [t for t in defs.work_types if prio(t) > 0]
for t in types:                         // 找最紧急的“非 emergency”工作类型
    if prio(t) < threshold and exists g in t.givers with not g.emergency:
        threshold = prio(t)
score(t) = naturalPriority(t) + (4 - prio(t)) * 100_000        # f32，数值稳定，但可读性差
// 先按 score 降序（稳定排序，相等保数据库序）得到 types
emergency_givers = [g for t in types for g in t.givers_by_priority
                    if g.emergency and prio(t) <= threshold]
normal_givers    = [g for t in types for g in t.givers_by_priority
                    if not g.emergency or prio(t) > threshold]
```

- 参数：`MAX_PRIORITY=4, DEFAULT_PRIORITY=3, INITIAL_ACTIVE_WORKS=6`；搜索半径 `REACHABLE_RADIUS=9999, UNREACHABLE_RADIUS=99999`，region BFS 最多 `MAX_REGIONS_BEFORE_GLOBAL=30` 个区域后回退全图 A*（`work.rs:23-35, 425`）。

### 3. 调度器主循环骨架：`try_issue_job`（`06-rim-rs:work.rs:534-656`，自研可迁移形态）

```text
fn try_issue_job(ctx, list, providers) -> Option<WorkJob>:
  last_p = -999; remembered = None
  for g in list:                                     # list 已按 §2 排好序
    def = defs.work_givers[g]
    if def.priority_in_type != last_p and remembered: break   # 不跨优先级“捡漏”
    giver = providers(g) or NoWork
    if not pawn_can_use(def, giver, ctx): continue   # 派系/能力/禁用/工具资格
    if (r = giver.non_scan_job(ctx)): return r
    found = None
    if def.scan_things:
        cand = giver.potential_things(ctx) or filter(ctx.map.items, giver.thing_request)
        # 两阶段：先轻量 has_job_on_thing 选目标，再 job_on_thing 真正造 Job
        found = closest_thing(cand, ctx, giver)      # 优先级优先，近似相等比距离；否则距离优先
    if def.scan_cells and found is None:
        found = scan_cells(giver, ctx)               # d >= closest 先剪枝；can_reach 默认调 A*
    if found: remembered = (found, g, giver)
    if remembered:                                   # 即使本轮 found=None，也重试上轮记住的目标
        if (r = make_job(remembered, ctx)): return r
    last_p = def.priority_in_type
  return None
```

- 复杂度：每次思考 O(#givers + #候选物品 × can_reach)；`can_reach` 对每个候选做一次全图 A*（`work.rs:211-233`），是**千级规模的首要性能悬崖**；`closest_thing_reachable` 用 region BFS 30 区域快路径缓解（`work.rs:486-526`），不是解法；自研应改为按格/区域倒排 + 连通分量/流场缓存。
- 副作用约束：`WorkContext.rng` 可在 `should_skip/job_on_thing` 抽签；`work_order_options` 用 `saved_rng = rng.clone(); ... rng = saved_rng` 保证浮菜单查询不扰动主流（`sim/orders.rs:102-107`）。

### 4. 效用行为栈与支配剪枝（`07-keeperrl:monster_ai.cpp:1224-1262`）

```text
moves = []
for i in 0..behaviours.len():
    v = clamp(behaviours[i].getMove().value, 0, 1) * weights[i]
    moves.push(MoveInfo(v, action))
    skip_next = false
    if i < len-1:
        CHECK(weights[i] >= weights[i+1])            # 权重必须单调不增（运行时断言）
        if v > weights[i+1]: skip_next = true        # 一个高分动作封杀所有更低权行为
    if pickItems:
        for stack in Item::stackItems(pos):
            moves.push(MoveInfo(behaviours[i].itemValue(item) * weights[i], pickup(stack)))
    if skip_next: break
winner = argmax(moves)
CHECK(winner.value > 0)                              # 每个工厂必须有正分兜底（Rest/Wait/MoveRandomly）
winner.action.perform(creature)
```

- 工厂样例：`monster()` = AvoidFire(10), EffectsAI(5), Fighter(3), GoldLust(1), MoveRandomly(1)；`collective()` = AvoidFire(10), AdoxieSacrifice(9), EffectsAI(6), ByCollective(2), ChooseRandom(Rest(3)/MoveRandomly(1))(1)。`ByCollective` 本身是 9 步先命中先返回的优先级瀑布（`monster_ai.cpp:1085-1101`）。
- 注意：`pickItems` 的 O(行为数 × 物品堆数) 重复构造是坏味道；`CHECK(winner>0)` 依赖“永远有兜底行为”。

### 5. 有界匈牙利匹配（`09-goblin-camp:Source/Task/JobManager.cpp:376-518`）

```text
for p in PRIORITY_COUNT:                      # 从高优先级到低优先级
    if availableList[p].empty(): continue
    menial, expert = [], []
    for job in availableList[p]:              # 未指派且不可移除
        if job.RequiresTool and maxToolJobs[tool] <= 0: continue
        if job.RequiresTool: --maxToolJobs[tool]
        if job.menial and len(menial) < 20: menial.push(job)
        elif not job.menial and len(expert) < 20: expert.push(job)
    for group in [menial, expert]:
        n = max(len(group), len(waitingWorkers))
        matrix[i][j] = (i < len(group) and j < nWorkers) ?
                        10000 - dist8(group[i].target, worker[j].pos)
                                      - (needsTool and not carriesTool ? 2000 : 0)
                        : 1               # 空位填 1
        best = KuhnMunkres(matrix)        # O(n^3)，n ≤ max(20, 空闲工人数)
        assign; nWorkers -= assigned; toolJobs += assigned
```

- 复杂度：O((20+w)³) 每优先级每类每 tick；`maxToolJobs[cat] = CategoryQuantity(cat) - toolJobs[cat]` 先做工具总量预检（`JobManager.cpp:377-381`）。自研若工人 >200，用“每桶 20 + 按距离桶预筛”或代价堆。

### 6. 经济请求优先级（`13-widelands:src/economy/request.cc:282-330`）

```text
if priority >= kVeryHigh: return UINT32_MAX          # 最高优先级必胜
if priority <= kVeryLow:  return 0                   # 有别的请求时忽略
wait = cur_time - (is_constructionsite ? get_required_time() : get_last_request_time())
cost = 运输代价（毫秒，cap 30_000）
priority_u32 = weighting_factor(priority) * max(1, wait) * max(1, 30_000 - cost)
```

- 单位与范围：`wait`/`cost` 为游戏毫秒；`30_000` 硬编码约 30 秒游戏时间；结果 `uint32_t`，可溢出时需用 64 位饱和乘（自研注意）；工人每个请求有 18 秒黑名单（`flag.cc` 侧）防止反复抖动。

### 7. 人生事件概率与月度抽签（`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`）

```text
P(event) = (base_probability + Σ_{c: s_c > 0} s_c) / (1 + #{c: s_c > 0})
   其中 s_c = consideration(event)；s_c == 0.0 → 立刻 P = 0（否决并 break）；s_c < 0 → 忽略（不适用）
# 注意：无 clamp，若 consideration 返回 >1 或 base>1，P 可 >1；分母把 base 也计作 1 项
# 月度：for 每个 (Character, Active)：
#   对 LifeEventLibrary 注册序的 17 类事件：instantiate → 失败跳过；P>=0.5 进候选
#   若候选非空：chosen = rng.choices(候选, weights=P, k=1)[0]; chosen.dispatch()
```

- 数值与语义：阈值 0.5 是门不是二次掷骰；多个过线事件按 `P_i / ΣP_j` 抽 1，每个角色每月至多 1 个随机事件；无候选则“什么都不发生”（没有 idle 兜底）；候选构造就分配 `event_id` 且消耗共享 RNG → 稀疏 ID 与顺序敏感。
- 自研迁移必须补：冷却（`last_event_tick/event_type`）、互斥标签（如已婚不能再婚）、每角色每周期最多 N 事、候选索引（按年龄/职业/组件），以及 `parent_event_id` 因果链。

### 8. 权重工作选择与需求函数（`01-ashfolk:src/simulation/society/work-planner.ts:216-250`、`work-needs.ts:30-42`）

```text
foodNeed = max(0.15, 1 - totalFood / (memberCount * daysOfFood + 6))   # daysOfFood: 平时 4，冬前(season ≥ 1.6) 7
woodNeed = max(0.15, 1 - totalWood / (memberCount * daysWood + 6))     # 同理
weight(option) = base(option) * needFactor(option) (* 0.25 if 长者且重活)
chooseWork: 累加所有 offer.weight > 0 的选项 → r = random.next() * totalWeight → 线性命中
isWorthIt(resource): now - lastScarcity[resource] > cooldown（浆果 0.3 天、鱼 0.5、兽 0.4、木 0.4、黏土 1 天）
```

- 打断判定优先级（`decisions.ts:185-213`）：`UNWAVERING={flee,raid}` 永不打断 → `STEADFAST={defend,envoy,fight,hide,migrate}` 仅“快饿死且队里有粮”打断 → 快饿死 / 夜晚非 `NIGHT_JOBS` / 非远征季的远征 / 途中会冻僵 → 打断；`eat/warm` 不打断。重评周期 `5 + rand*4` 秒。

### 9. 概率门与冷却（`06-rim-rs:think.rs:358-392`；`14-space-station-14:HTNSystem.cs`；`16-veloren:ai/mod.rs:89-96`）

```text
// ChancePerHour_Constant（每节点每 2500 tick 至多尝试一次）
key = node.save_key                              # hash(treeDefName, preorder_index)
last = think_data.get(key) or -99_999
if now < last + 2500: return None
think_data.insert(key, now)                      # 先记账再抽签
mtb = mtbDays > 0 ? mtbDays*24 : mtbHours        # 单位：小时
if mtb <= 0: return None
seed = hash_combine(hash_combine(hash_combine(id_number, 169_495_093), abs_tick/2500), hash_combine(key, 26_504_059))
rng.push_state_seeded(seed); happens = rng.mtb_event_occurs(mtb, 2500.0, 2500.0); rng.pop_state()   # 主流不被推进
if happens: return eval_children(node) else None

// 与 dt 无关的离散概率（veloren）
if dt <= 1: p_dt = clamp(p * dt, 0, 1)  else: p_dt = 1 - (1 - p)^dt      # p 为每逻辑秒概率
// HTN/NPC 每 tick 配额（SS14）：_planQueue 预算 4ms；每 tick 至多 128 个 ActiveNPC（轮转游标）
```

### 10. 核心数据结构字段表（自研可直接落地的骨架）

| 结构 | 关键字段（类型） | 参考来源 | 说明 |
|---|---|---|---|
| `ThinkNodeSpec` | `class: String`（自研改 `kind: NodeKind` + 别名）、`sub_nodes: Vec<…>`、`params: XmlNode/Value`、`save_key: i32` | `06-rim-rs:crates/rimworld_defs/src/think.rs:14-89` | 通用节点树；`save_key=hash_combine(stable_hash(treeName), preorder_idx)` 作冷却键 |
| `WorkSettings` | `priorities: Vec<i32>`（0 关，1 最高…4 最低） | `06-rim-rs:work.rs:37-115` | 下标=WorkType 表项；非手动 humanlike 统一按 3 |
| `Job`（rim-rs） | `def: Option<DefId<JobDef>>`、`kind: JobKind(34 变体+阶段枚举)`、`forced: bool`、`urgency`、`start_tick: u64` | `06-rim-rs:job.rs:521-532` | 纯数据，Clone+PartialEq+Serialize；执行靠 `kind` |
| `Reservation` | `claimant{pawn, has_faction}`、`job: JobId`、`target ∈ {Item,Cell,Ceiling,Floor,Pawn}`、`max_pawns: i32`、`stack_count: i32`（`STACK_ALL=-1`） | `06-rim-rs:reservation.rs:27-38` | 共享语义靠 `max_pawns`/`stack_count`；`respects` 同派系互尊 |
| `Destination` | `cell`、`pawn`、`job: Option<JobId>`、`obsolete: bool` | `06-rim-rs:reservation.rs:251-348` | 行比 job 活得久（站位占用） |
| `Goblin Job` | `_priority, completion, preReqs(list<weak>), parent, npcUid, reservations…, tool, attempts/attemptMax=5, tasks(vector<Task>), internal` | `09-goblin-camp:Include/Goblin/Task/Job.hpp:45-75` | 一个对象同时承担流程/预留/重试/归属；internal 用于需求作业 |
| `TaskMap` | `taskByActivity: EnumMap<Activity, Vec<Task*>>`、`priorityTaskByActivity`、`cantPerformByAnyone`、`delayedTasks: EntityMap<Task, LocalTime>`、`completionCost` | `07-keeperrl:task_map.h:49-69` | 延迟 50 tick 防抖；序列化时合并 `cantPerformByAnyone` 有副作用 |
| `Bob::State` | `task`、`ivar1..3`、`objvar1`、`svar1`、`coords`、`diranims`、`path*`、`route*`、`program*` | `13-widelands:src/logic/map_objects/bob.h:195-211` | 每个栈帧可序列化，读档反查任务名/程序名恢复 |
| `LifeEvent` | `_roles: EventRoleList`、`_data: kwargs`、`_timestamp`、`base_probability`、`instantiate/get_probability/execute/dispatch/__str__` | `27-neighborly:life_event.py:223-348` | 事件=行为+记录+单句；`__slots__` 元类收集 `_considerations` |
| `unit_personality`（DF 需求/情绪） | `emotions: personality_moodst[]{type, strength, thought, severity, next_overcome_timer}`、`needs: personality_needst[]{id, focus_level, need_level}`、`memories`（8+8+core）、`stress`、`trait[facet]`、`current_focus` | `36-df-structures:df.personality.xml:1326-1340, 1408-1414, 1462-1466, 1487-1526` | 慢变量需求 + 快变量情绪/思想 + 有界记忆环 |
| `unit_labor` / `job`（DF） | `labors[95]` bool、`job_type` 259 项、`job_handler.job_application_heap` 固定 2000 | `36-df-structures:df.job.xml:1726-1740, 1797-1806` | 职位发布—申请—价值竞争的劳动市场式分配 |
| `Household` 需求（Citybound） | `graveness = -amount*importance(resource, TimeOfDay)`；top5 `graveness > 0.1`；`deal_usefulness = Σ(delta_r × graveness_r) / duration_of_deal` | `19-citybound:cb_simulation/src/economy/households/mod.rs:219-242, 347-456` | 缺口×重要度/行程时间；`AsyncCounter` 无超时是坑 |
| `AttackTrigger`（KeeperRL） | 13 变体：Timer、RoomTrigger、Power、FinishOff、SelfVictims、EnemyPopulation、Resource、StolenItems、MiningInProximity、Proximity、NumConquered、Immediate、AggravatingMinions | `07-keeperrl:village_behaviour.cpp:169-241`（深挖 §2.3） | 概率取 max；`updateFreq=0.1` 采样后除以 0.1 还原 |

## 选型决策树 / 决策矩阵

**按场景推荐**

| 场景 | 默认路线 | 关键配套 | 不要做 |
|---|---|---|---|
| 小规模原型（≤200 个体、单地图、无 Mod） | 权重/优先级表 + `Job.update(tick)` 状态机 + 简单 needs（0..1 阈值） | 固定步长、稳定排序、每实体 interval | 不要一上来上行为树/HTN/GOAP；不要为小规模写“通用黑板+反射” |
| 中等规模单机（200–2,000 可见个体、殖民地/聚落） | 效用评分/权重选择 + 纯数据 `Job`（阶段枚举）+ 数据驱动 ThinkTree/WorkGiver 列表 | 预留三件套 + 候选倒排 + `update_rate` 分频哈希错峰 + 小批量有界匈牙利/代价堆 + Thought 心情 | 不要每候选 A*；不要 O(N) 全任务扫描；不要相机驱动 LOD 入回放 |
| 大规模/多人（2,000+ 或离屏世界史） | 双层 LOD：可见个体按上行，离屏/历史用 `ActorTable`（rtsim）+ 累计 dt 错峰 + 考虑式人生事件/宏观统计 | `ActorId` 跨模式稳定、`Loaded/Simulated` 提升降级、后台规划 4ms/128 配额、服务器权威或权威主机 | 不要把未加载 NPC 常驻 ECS 实体；不要给百万个体跑同一套每 tick 决策 |
| Web/GPU/Worker | 模拟在 Worker/WASM；实体层仍是 CPU 权威；GPU 只做场/视觉 | 固定种子 + 派生随机 + 固定系统顺序 + 帧预算 | 不要把调度/思考树放到 GPU 或脚本 VM 热路径 |
| 含 Mod/脚本（I-01） | 数据化条件/权重/Effect + 受控类型注册表（枚举为主、字符串别名） | 启动覆盖率体检、加载期校验、沙箱与配额、查询/提交 RNG 分离 | 不要让脚本每 tick 逐个体回调；不要运行时编译 C#/反射私有成员作长期契约 |
| LLM 叙事 | 仅宏观领袖/外交/编年史：提案（候选集）+ 规则裁决 + 模板 fallback + 落档 | 决策边界暂停、IO 不持锁、超时/熔断、缓存 | 不要让 LLM 直接写世界状态或进每 tick 个体循环 |

**范式维度矩阵**

| 维度 | 数据化 ThinkTree | 效用权重（打分+抽签） | 协程行为树 | HTN 规划 | 考虑式 LifeEvent | Action 组合子 |
|---|---|---|---|---|---|---|
| 实现/配置成本 | ⚠️ 需解释器+数据模式 | ✓ 低 | ⚠️ 需不可序列化协程或专门壳 | ✗ 高（算子/前置条件/回滚） | ✓ 很低 | ⚠️ 中 |
| 可序列化/读档恢复 | ✓（trail/冷却入档） | ✓ | ✗（`IEnumerator` 不可序列化） | ⚠️（计划+黑板大，需专门存档） | ✓ | ✓（状态易存） |
| 表达“优先级表/紧急分流” | ✓✓ | ⚠️ 需自建 | ⚠️ | ⚠️ | ✗ | ⚠️ |
| 多步规划/中断 | ⚠️（每次从根重算） | ✗ | ✓（局部） | ✓✓ | ✗ | ✓（局部） |
| 大规模性能 | ⚠️（线性扫描+每次快照） | ✓（常数小） | ✓（等待零成本） | ✗（需队列配额/128 上限） | ✓✓（O(事件类型)） | ✓ |
| Mod/数据扩展 | ✓✓（`SubtreesByTag`） | ✓（权重表） | ✗（改树要改代码） | ⚠️（YAML 任务） | ✓（注册事件类） | ⚠️ |
| 确定性可控 | ⚠️（洗牌耗 RNG） | ✓（派生种子） | ⚠️ | ⚠️ | ✓（需冷却/索引） | ✓ |
| 结论 | 作为“选择层数据格式”可选 | **可见个体默认** | 仅局部 | 仅关键个体 | **宏观/离屏默认** | 离屏 rtsim 可选 |

## 避坑清单

1. **先 `RemoveAt` 再判断，任务静默丢失** — `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153`；且删除后 `i++` 跳过下一项。规避：先匹配、后移除；任务状态机 + 账目守恒指标。
2. **声明字段/需求/岗位要求但不接线** — `11-porcupine-fork` 的 `NeedState` 中 `needPercent/biggestNeed` 从未赋值（`Assets/Scripts/State/NeedState.cs` 19-47）；`27-neighborly` 的 `DefaultJobRoleDef.requirements=[]` 硬编码、`JobRole.check_requirements` 恒真（`components/business.py:308-310`）；`09-goblin-camp` 的 `Statistics.workshops` 无递增入口。规避：字段唯一写入口 + 端到端测试（如“缺粮 1 天 → 出现吃/采集任务 → 库存回升”）。
3. **纯概率抽签缺冷却/互斥** — `27-neighborly` 的 `GetDivorced/BreakUp` 恒 ≥0.5 每月必中、`StartDating` 对已有伴侣只降到 0.05（`plugins/default_events.py:408-417, 607-725`）。规避：`last_event_tick[type]` 冷却、`exclusive_tags`、每角色每周期最多 N 事、按组件索引候选。
4. **用字符串 `Name` 当任务身份** — `08-dwarfcorp` 的 `Task` 以 `Name` 做 `Equals/GetHashCode` 去重，`SequentialTask` 用 `Guid.NewGuid()` 命名，`FleeEntityTask` 构造时又填 `"Kill Entity: …"` 与杀敌任务撞名（深挖 `08-dwarfcorp:reports/08-dwarfcorp/DEEP_DIVE_voxel_plan_ai.md` §2.2/§3.5）。规避：`(JobKind, target_entity/voxel)` 结构化键；名称仅作本地化展示。
5. **行为树/协程状态不可存档、Job 不存** — `08` 的 `Act` 是 C# 迭代器（机器状态不可序列化）；`10` 的 `JobQueue`/`Character.state` 不存档，读档后玩家建造订单丢失（深挖 `10:reports/10-project-porcupine/DEEP_DIVE_JOBS_AND_AI.md` §4、§8）。规避：Job 阶段枚举入档；行为序列状态进纯数据字段；读档后统一“重新规划但保留玩家订单”。
6. **每个候选做一次全图 A* / 每次变更全量重建** — `06-rim-rs:crates/rimworld_sim/src/work.rs:211-233, 562-569`（`can_reach` 对每候选一次 `find_path`，且 `vec![Node; area]` 每次分配）；`08` 的 `TaskManager.GetBestTask` 线性扫 + `OnVoxelChanged` 遍历全部任务；`10/11` 的 `GetJob` 最坏对每任务做两次 A*（`11:JobManager.cs:76-155`）。规避：区域/空间倒排、连通分量缓存、路径复用池、`maxPathTime` 早停、变更只影响脏任务集。
7. **线性表扫描与预留表 O(rows)** — `06` 的 `pawn(id)`/`pawn_at`/预留行均线性 `Vec`（`reservation.rs:84-124`，`sim.rs:469-485`）；`09` 的 `availableList` 与每 tick 全程遍历。规避：`HashMap<Target, SmallVec<Row>>`、按 `(owner, job_id)` 索引、按 JobKind 分桶。
8. **相机/窗口依赖的 LOD 破坏可复现** — `06` 的 `view::update_rates_from_camera` 每帧把 update_rate 写回 Sim；同存档换窗口/缩放结果不同（深挖 §3.4、§6.4 坑 2）。规避：LOD 档位由逻辑规则固定或入档；回放模式锁档位。
9. **共享随机流顺序敏感 + 查询扰动流** — `06` 的 `try_issue_job` 的 RNG 顺序、`PrioritySorter` 洗牌消耗 n-1 次、`sim/combat.rs:177-180` 为对齐保留“抽了不用”的 `rng.chance(0.04)`；`work_order_options` 靠 `clone/restore` 保护查询（`sim/orders.rs:102-107`）。规避：`derive_seed(entity, feature, bucket)` 派生流；查询/预览用独立流；不要把 RNG 作为跨系统隐式耦合。
10. **权重非单调 / 负权重 / 优先级塞进 f32 大数** — `07` 用运行时 `CHECK(weights[i] >= weights[i+1])` 保证支配剪枝成立（`monster_ai.cpp:1224-1262`）；`06` 的 `naturalPriority + (4-p) * 100_000` 可读性差。规避：权重表加载期校验单调/非负；优先级用整数元组排序。
11. **抢占后不清理/双重占用** — `10` 的 `PrioritizeJob` 可能造成 `AbandonJob` 与 `NewJobState` 重复入队；`07` 同一任务被抢时 `freeFromTask` 给 50 tick 冷却防止抖动；`09` 失败靠 `attemptMax` 收敛。规避：抢占走显式 `Preempt{reason, target}` 事务，先释放旧预留再建新任务。
12. **全局单例/全局随机/大 `Update` 分叉** — `07` 全局 `RandomGen`（`main.cpp:354`、`util.h:888`）不入档；`08` 的 `DwarfAI.Update` 注释掉 `base.Update` 导致两个 AI 行为分叉（`DwarfAI.cs:335-337`）；`09` 的 `NPC.cpp` 约 3,634 行、`Think()` 约 1,000 行。规避：显式 `World` 上下文注入；随机流入档；把需求/工作/战斗拆为可独立测试的模块并按固定顺序调用。
13. **单位/符号/时间口径错配** — `08` 的 `HoursUnhappyBeforeQuitting=4.0` 对比 `TotalMinutes`（约 4 分钟离职）、`BoredomIncrease/EnergyDecrease` 为负、`WorldTime.Update` 用 `ElapsedGameTime.Milliseconds`；`07` 用“48,000 hunger 阈值”这类硬编码。规避：统一 tick 单位；字段命名与符号一致；阈值数据化并写单位。
14. **同刻全体切换/全体同相** — 若所有实体同一 tick 重评/找活，峰值不可控；`04-songs-of-foss` 用经度错峰槽、`16-veloren` 用 `(seed+tick)%10`、`06` 用 `hash_offset`。规避：按 `hash(id) % period` 错峰，并累计跳过期间的 dt。
15. **未实现/半成品被当成“已实现”** — `07` 村庄 PATROL 在 UI 有按钮而 AI 无分支（`SquadsDialog.cpp:71`、`NPC.cpp:1970-2011`）；`09` 的 `Camp::UpdateTier` 只有声明；`11` 的 `RoomBehavior.Update` 无人调用。规避：每个枚举/订单/节点/按钮都有“声称→实现→测试”清单，启动覆盖率体检；删除而不是长期双轨。
16. **误用术语与不存在的能力** — 把 `07` 效用栈称 GOAP、把 `08` Task/Act 称 GOAP、写“某项目用 JPS/影响图”；42 份 SUMMARY 中 GOAP 零实现（仅 `01/27` ESSENCE 说无需、`18` 说混合更贴实际），JPS 仅 `06` ESSENCE 一句建议。规避：把“项目群空白 + 自研设计建议”分开写（与术语表/预扫描一致）。
17. **无界等待/无超时** — `19-citybound` 的 `AsyncCounter` 无超时导致决策挂起、市场报价超卖后回滚 hack（`households/mod.rs:837-872`）；`08` 的 `Service.Update` 每帧入队全部请求无上限；`14` 用 4ms 队列 + 128 NPC 配额是对照正例。规避：任何扇出/规划都要有 deadline、取消、配额与降级路径。
18. **玩家/AI 共用同一入口但状态挂在原型上** — `11-porcupine-fork` 的 `Quest` 把 `IsAccepted/IsCompleted` 直接写在全局原型单例上、读档不重置；`10` 的原型失败仍注册、字符串函数名无加载期校验。规避：实例状态与原型分离；加载期校验与契约测试。
19. **事件/历史时序糊成“全知”** — `27` 的事件先写历史再执行（隐式因果，无 `parent_event_id`），`to_dict()` 还丢 `_data`；`03` 事件消息不入档。规避：事件表显式 `parent_event_id`、`event_id` 仅在真正派发时分配（或区分 candidate_id）、执行前写日志并在最终化去重。
20. **规模与架构悬崖（超大类/巨函数/网状依赖）** — `06` 的 `Sim` 60+ 字段、`sim.rs` 4,258 行；`07` 多个 3,000–5,000 行 god file；`08` 的 `WorldManager` 吞异常；`18` 8,369 行的 `npcmove.cpp`。规避：JobKind 驱动分桶注册、系统阶段显式声明、AI 子模块零互调（参考 `14` 的 EntitySystem + 事件但收敛跨系统依赖）。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

**Must**
- **M1 引擎无关的个体 AI 事实与状态内核（纯数据、稳定 ID、可序列化）** — 技术方案：`AgentFacts` 只读快照 + `MindState{needs, mood, thoughts, think_data}` + `Job{kind, stage, targets, start_tick}` + `Reservation`/`Destination`/`Enroute`；全部用 `BTreeMap`/`Vec` 保序，放 `sim` crate，不依赖 Bevy。参考：`06-rim-rs:crates/rimworld_sim/src/think.rs:48-97`、`reservation.rs:48-62`；`01-ashfolk:src/simulation/society/jobs/job.ts:77-84`。工作量：3–5 人日核心 + 测试；风险：低（但接口要先定残，后补代价大）。
- **M2 三层决策默认架构** — 技术方案：可见个体 = 权重/效用选择器（每周期重评候选，权重表进数据，加权抽取 + 确定性 tie-break）；宏观/离屏 = 注册式 `LifeEvent`（带冷却/互斥/候选索引/`parent_event_id`）；预留少量“关键个体”接口给可选 HTN。参考：`01-ashfolk:work-planner.ts:216-250`、`07-keeperrl:monster_ai.cpp:1224-1262`、`27-neighborly:systems.py:782-835`（+深挖的冷却建议）。工作量：4–6 人日；风险：中（需抑制“纯概率无冷却”的翻车）。
- **M3 工作供给 + 有界匹配 + 预留三件套** — 技术方案：建筑/库存阈值/世界事件/玩家命令四类供给源维护分桶 Job 池（`queued/blocked/claimed/working` 显式状态）；每轮每桶 ≤20 做匈牙利（或代价堆贪心，代价=距离+工具/技能不符罚项+负载因子）；领取即 `claim`（预留行带 owner/job_id/max_pawns/stack_count），释放按 `(owner, job_id)`；失败 `attemptMax` + 冷却；任务账目守恒打点。参考：`09-goblin-camp:JobManager.cpp:376-402`、`06-rim-rs:reservation.rs:84-320`、`11-porcupine-fork:JobManager.cs:76-155`（反面：`10:JobQueue.cs:114-153`）。工作量：5–8 人日；风险：中高（索引与释放遗漏是死锁来源，必须配不变量测试）。
- **M4 频率/错峰/预算** — 技术方案：每实体 `update_rate` 档位按离屏/距离固定或入档；`hash_offset(id)` 定相位；到期思考时累计 dt；规划/全局扫描入后台队列（每 tick 4ms 预算、每 tick 最多 N 个 NPC，超时保存游标续跑）；高频候选查询走区域/格倒排，禁止 `can_reach` 每候选 A*。参考：`06-rim-rs:sim.rs:1356-1367`、`hash.rs:8-25`；`14-space-station-14:HTNSystem.cs:178-190`、`HTNPlanJob.cs:39-60`；`16-veloren:npc_ai/mod.rs:97-125`。工作量：3–5 人日；风险：中（确定性/性能双约束）。
- **M5 需求/心情/技能/记忆数据模型 + 接线测试** — 技术方案：需求慢变量 0..100（或 focus_level 0..400）、阈值表驱动；`mood = base + Σ Thought(modifier, expires_at, source_key)`；Trait/StatusEffect 可逆效果束（按 `source` 撤销）；技能成长与衰减计数；8+8+核心记忆环。参考：`36-df-structures:df.personality.xml:1326-1414, 1462-1466`；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:58-66`；`27-neighborly:effects.py`（可逆效果束）。工作量：4–6 人日；风险：低（主要防“声明不接线”）。
- **M6 调试可观测面** — 技术方案：`think_trail`（根→giver 路径）、任务账目（生成=完成+取消+阻塞+进行中）、心情来源列表、`unsupported`/未实现节点覆盖率报表、单实体“为什么没干活”一键诊断。参考：`06-rim-rs:think.rs:235-249`、`sim.rs:2301`；`33-zhulu-rebuild` 的 `MainReason/DetailedFormula` 可解释 UI 思路。工作量：2–3 人日；风险：低，回报高。

**Should**
- **S1 少量关键个体的 HTN/多步规划（可选模块）** — 后台 4ms 队列 + 显式栈回滚 + 黑板快照 + 计划入档；只给英雄/将领/使节。参考：`14-space-station-14:HTNPlanJob.cs:39-60`、`HTNSystem.cs:26, 178, 342`；`15-ss14-docs:npcs.md:3-147`。工作量：6–10 人日；风险：高（复杂度与存档爆炸，须先有 M1–M4）。
- **S2 小队与阵营级触发目标机** — 小队共享订单环 + 成员 `orderIndex` 轮转、角色（近战/远程/治疗）→ 站位/后撤规则、自动补装；阵营 13 类条件触发器（人口/资源/被盗/建筑/邻近/已征服…）× 概率取 max + 冷却/季节/实力比门控；避免硬编码在 cpp，做成数据表。参考：`09-goblin-camp:Squad.hpp:31-52`、`NPC.cpp:1895-2014`；`07-keeperrl:village_behaviour.cpp:169-241`、`village_control.cpp:413-425`；`w03-keeperrl-wiki`。工作量：4–6 人日；风险：中。
- **S3 存档/确定性契约** — 存权威状态 + 读档重建派生；`Job/预留/冷却/mind_state/thinking trail` 入档；查询与提交用不同 RNG 子流；所有周期事件用 `derive_seed(entity, feature, time_bucket)`；LOD 档位随档保存；用固定种子 + 命令日志 + 周期哈希做回放测试。参考：`06-rim-rs:sim/save.rs:133-152`（`forget_unsaved_state` 存后即清缓存保持存读一致）、`13-widelands:gamehost.cc:2105-2180`。工作量：3–4 人日（与 T12 共担）；风险：中。
- **S4 离屏 rtsim/ActorTable 层** — 不可见 NPC 存独立表 + 事件规则 tick，进入区块提升为 ECS 实体并保留 `ActorId`；`(seed+tick)%10` 错峰 + 累计 dt + 离散概率；不把未加载 NPC 常驻 ECS。参考：`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-190`、`server/src/rtsim/tick.rs:653-724`；`18-cataclysm-dda` horde 代理；`34` Follower 被动子集。工作量：与 T05/T04 协同，5–8 人日；风险：中高（与在场同步边界需单测）。
- **S5 数据驱动与 Mod 扩展** — `NodeKind/WorkGiverKind` 稳定枚举 + 别名；条件/权重/Effect 进原型文件；加载期校验与 `support_stats()` 启动覆盖率；未实现类型安全降级 + 告警。参考：`06-rim-rs:think.rs:832-1014, 1199-1248`；`03-worlds:ModDecision.cs:191-210`；`09-goblin-camp:Mods.cpp:135-181`。工作量：3–5 人日；风险：中（防字符串契约与静默失败）。
- **S6 与 I-01 脚本 API 的边界（硬约定）** — 脚本只提供四类扩展：① 考虑项/条件函数（输入只读 `AgentFacts`/事件，输出 float/bool/枚举）；② 权重与效用曲线（数据，不是代码）；③ `Effect`/`on_complete` 回调（宿主事务内应用，可回滚）；④ 自定义 `WorkGiver`/任务/事件元数据（注册到宿主类型表，参数 schema 校验）。宿主提供：只读快照、派生 RNG 流（`rng_for(entity, feature, bucket)`）、限时/限调用次数的沙箱、调用计数与错误告警；**每 tick 核心循环不调脚本**，脚本只在“决策边界/事件发生/任务完成”被调用；脚本不得直接改世界、不得持有实体引用（用稳定 ID）；脚本失败按 `None`/默认权重降级。参考：`03-worlds`（JSON 决策/效果表达式）、`07-keeperrl`（Effect 变体组合）、`01-ashfolk`（数据注册表）、`10/11` 的字符串函数名无校验与运行时 C# 编译反例、`28` 的“动作白名单+参数候选”思想。工作量：接口定义 2 人日（依赖 M1/M5 定稿）；风险：中（改动面大，需契约测试）。

**Nice**
- **N1 行为回放与可视化调试**：录制 `(tick, agent, job, trail, needs)`，按时间轴回放“为什么选这个”；`06` 的 `--play`/`--script` 与 `33` 的 MainReason 可参考。工作量：3 人日；风险：低。
- **N2 效用曲线/权重调参工作台**：把权重表与需求曲线参数外置并可热重载，记录“改前/改后”模拟轨迹对比；参考 `02-gaia-maker` 的 RON 表与 `11` 的 DevConsole。工作量：3–5 人日；风险：低。
- **N3 局部避障/影响图**：在移动层用 12 方向 Context Steering（`15-ss14-docs:npcs.md:112-120`）与流场/势场；注意术语表 T69：项目群对“影响图”证据薄弱，只能作为自研设计，不得写成已有实现。
- **N4 宏观 LLM 叙事外挂**：只接“领袖/外交/编年史”低频边界，提案+裁决+模板 fallback+落档；参考 `28/29/33`，禁用 `30` 式全量替换。工作量：与 T17 协同；风险：中高（成本/一致性/离线可复现）。

## 证据锚点汇总

> 以下锚点均来自回查的 `REPORT.md`/`DEEP_DIVE_*.md`；标 ★ 者为本次直接在 `repos/<id>/` 源码中逐行核验（2026-12-17）。

**06-rim-rs**
1. ★ `06-rim-rs:crates/rimworld_sim/src/think.rs:222-226` — `pub fn think(tree, ctx) -> Option<ThinkResult>`（根入口）
2. ★ `06-rim-rs:crates/rimworld_sim/src/think.rs:288-314` — `ThinkNode_PrioritySorter` 随机插入洗牌 + 权重循环
3. ★ `06-rim-rs:crates/rimworld_sim/src/think.rs:358-365` — `ThinkNode_ChancePerHour_Constant` 冷却/先记账
4. `06-rim-rs:crates/rimworld_sim/src/think.rs:645-662` — `priority()` 权重表（Food 9.5/Work 2–9/Rest 8/Joy 6–7）
5. `06-rim-rs:crates/rimworld_sim/src/think.rs:832-1014` — `work_giver_for` 的 giverClass 分发
6. ★ `06-rim-rs:crates/rimworld_sim/src/work.rs:96-103` — `WorkSettings::effective`（非手动统一为 3）
7. ★ `06-rim-rs:crates/rimworld_sim/src/work.rs:129-173` — `giver_lists` 分数与 emergency 分流
8. ★ `06-rim-rs:crates/rimworld_sim/src/work.rs:534-548` — `try_issue_job` 与 `priority_in_type` 断点
9. `06-rim-rs:crates/rimworld_sim/src/work.rs:211-233` — `can_reach` 每次 A*
10. ★ `06-rim-rs:crates/rimworld_sim/src/reservation.rs:48-62` — `Reservation` 字段与 `respects`
11. `06-rim-rs:crates/rimworld_sim/src/reservation.rs:251-348` — `DestinationManager` 行比 job 活得久
12. ★ `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1367` — `interval_part` 使用 `update_rate` 与 `tick_delta`
13. ★ `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-25` — `hash_combine_int`/`hash_offset`
14. ★ `06-rim-rs:crates/rimworld_sim/src/camera.rs:13-16, 30-42` — `OFFSCREEN_UPDATE_RATE=15` 与 5 档 `from_root_size`
15. ★ `06-rim-rs:crates/rimworld_sim/src/rand.rs:158-186` — `mtb_event_occurs` 守卫与小概率放缩
16. `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152` — `forget_unsaved_state`（存后即清缓存）
17. `06-rim-rs:crates/rimworld_sim/src/job.rs:521-532` — `Job` 四要素
18. `06-rim-rs:crates/rimworld_sim/src/sim.rs:3860-4114` — `tick_job` 顺序询问各 driver → `JobEvent`

**07-keeperrl**
19. ★ `07-keeperrl:monster_ai.cpp:1224-1262` — `MonsterAI::makeMove` 打分、单调断言与支配剪枝
20. ★ `07-keeperrl:monster_ai.cpp:1085-1101` — `ByCollective::getMove` 九步首命链
21. ★ `07-keeperrl:task_map.cpp:64-90` — `TaskMap::getClosestTask` 与 `isBetter`
22. `07-keeperrl:task_map.h:49-69` — `TaskMap` 的 12 个索引字段
23. ★ `07-keeperrl:village_control.cpp:413-425` — `VillageControl::update` 顺序
24. `07-keeperrl:village_behaviour.cpp:169-241` — 13 种 `AttackTrigger` 概率与上限
25. `07-keeperrl:collective_teams.h:23-57` — `CollectiveTeams`/`TeamInfo`（STAND_GROUND/FLEE）
26. ★ `07-keeperrl:time_queue.h:35-50` — `TimeQueue` `ExtendedTime`/额外行动接口
27. `07-keeperrl:model.cpp:143-163` — `Model::tick` 五阶段

**08-dwarfcorp**
28. ★ `08-dwarfcorp:DwarfCorp/TaskManagement/TaskManager.cs:63-99` — `GetBestTask`（Category/Feasible/Priority/代价）
29. ★ `08-dwarfcorp:DwarfCorp/TaskManagement/ControlFlow/Select.cs:37-59` — `Select.Run` 迭代器行为树
30. `08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:17-78` — `Act.Tick()` 协程节点
31. ★ `08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:335-345` — `//base.Update` 被注释（AI 分叉）
32. ★ `08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:58-66` — `Happiness = 50 + ΣThought`
33. `08-dwarfcorp:DwarfCorp/Components/AI/CreatureStats-Status.cs:13-67` — 五需求阈值表
34. ★ `08-dwarfcorp:DwarfCorp/World/Events/Scheduler.cs:10-30` — 难度预算事件导演字段
35. `08-dwarfcorp:DwarfCorp/Tools/Planning/AStarPlanner.cs:343,713-719` — `f=g'+w*(h+100)` 与平方距离

**09-goblin-camp**
36. ★ `09-goblin-camp:Include/Goblin/Task/Job.hpp:45-70` — `Job` 前置/预留/工具/attempts 字段
37. ★ `09-goblin-camp:Source/Task/JobManager.cpp:376-402` — 每优先级 menial/expert 各 20 上限 + 工具预检
38. `09-goblin-camp:Source/Task/JobManager.cpp:172-249` — `Update` 解冻/清理/失败列表
39. ★ `09-goblin-camp:Include/Goblin/Mechanism/Squad.hpp:31-52` — `Squad` 并行订单数组
40. ★ `09-goblin-camp:Source/Mechanism/Squad.cpp:70-75` — `GetOrder` 轮转 `orderIndex`
41. ★ `09-goblin-camp:Source/Entity/NPC.cpp:268-290` — `HandleThirst` 生成 internal 作业
42. `09-goblin-camp:Source/Entity/NPC.cpp:655-1654` — `NPC::Think()` 状态机
43. `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-322` — 最低库存自动派单

**10/11-porcupine**
44. ★ `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:47-62` — `Enqueue` 三路分流
45. ★ `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153` — `GetJob` 先删后判缺陷
46. ★ `10-project-porcupine:Assets/Scripts/Models/Character/Character.cs:326-364` — `EveryFrameUpdate`
47. ★ `10-project-porcupine:Assets/Scripts/State/State.cs:14-35` — `State` 基类与 `NextState`
48. ★ `11-porcupine-fork:Assets/Scripts/Models/Job/JobManager.cs:76-110` — 两遍扫描 + `CanJobRun` 挂起
49. ★ `11-porcupine-fork:Assets/Scripts/Models/Inventory/Inventory.cs:110-135` — `AvailableInventory` 与 Claim TTL

**01-ashfolk**
50. ★ `01-ashfolk:src/simulation/society/work-planner.ts:38-52` — `WORK_OPTIONS` 定义
51. ★ `01-ashfolk:src/simulation/society/work-planner.ts:216-250` — `chooseWork` 加权抽取
52. ★ `01-ashfolk:src/simulation/society/decisions.ts:185-213` — `shouldInterrupt` 打断规则
53. ★ `01-ashfolk:src/simulation/society/jobs/job.ts:77-84` — `Job` 接口（`update(tick): Job|null`）
54. `01-ashfolk:src/simulation/society/decisions.ts:43-69` — `updateMind` 重评周期
55. `01-ashfolk:src/simulation/society/decisions.ts:225-268` — `decideJob` 优先级链

**27-neighborly**
56. ★ `27-neighborly:src/neighborly/systems.py:782-835` — `LifeEventSystem.on_update`（阈值 0.5 + 加权抽 1）
57. ★ `27-neighborly:src/neighborly/life_event.py:288-318` — `get_probability` 带否决算术平均
58. `27-neighborly:src/neighborly/life_event.py:320-331` — `dispatch` 先历史后 `execute`
59. ★ `27-neighborly:src/neighborly/life_event.py:389-410` — `EventConsiderations` 外部挂载
60. `27-neighborly:plugins/default_events.py:607-725` — `GetDivorced/BreakUp` 恒 ≥0.5

**18-cataclysm-dda**
61. ★ `18-cataclysm-dda:src/activity_actor.h:18-60` — `activity_actor` 多态长动作接口
62. `18-cataclysm-dda:src/player_activity.h:54-73` — 旧字段/旧 handler 双轨
63. `18-cataclysm-dda:src/monmove.cpp:558` — `monster::plan` 目标选择与节流
64. `18-cataclysm-dda:src/behavior_oracle.cpp:40-89` — behavior oracle 谓词注册
65. `18-cataclysm-dda:src/do_turn.cpp:278-428` — 行动循环与上限

**13-widelands**
66. ★ `13-widelands:src/economy/request.cc:282-330` — `Request::get_priority` 公式
67. ★ `13-widelands:src/logic/map_objects/bob.h:77-100` — `Bob` 任务调用栈与 State 注释
68. `13-widelands:src/logic/map_objects/bob.h:195-211` — `Bob::State` 字段（可序列化）
69. `13-widelands:src/ai/defaultai.cc:232-315` — `DefaultAI::think` 500ms 节流与任务池
70. `13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1410` — 生产程序 DSL 动作

**14/15-space-station-14**
71. ★ `14-space-station-14:Content.Server/NPC/HTN/HTNPlanJob.cs:39-60` — HTN 显式栈 `decompHistory`/`appliedStates`
72. ★ `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:26-34` — `_planQueue = new(0.004)`（4ms）
73. ★ `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:178-190` — `UpdateNPC` 轮转游标/`ActiveNPCComponent`
74. ★ `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:342-352` — `Update` 重规划冷却与 `ConstantlyReplan`
75. ★ `14-space-station-14:Content.Shared/DoAfter/DoAfter.cs:14-40` — `DoAfter` 数据（StartTime/Cancelled/Completed）
76. `15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:3-147` — HTN 黑板/分支遍历/Context Steering 12 方向

**16-veloren**
77. ★ `16-veloren:rtsim/src/ai/mod.rs:150-190` — `Action` trait（`tick -> ControlFlow`/`on_cancel`）
78. ★ `16-veloren:rtsim/src/ai/mod.rs:656-672` — 优先级常量 URGENT/IMPORTANT/CASUAL 与 `Tree`
79. ★ `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125` — `SIMULATED_TICK_SKIP=10` 与累计 dt
80. ★ `16-veloren:rtsim/src/rule/npc_ai/mod.rs:1500-1520` — `humanoid()` 优先级分派
81. `16-veloren:rtsim/src/ai/mod.rs:89-96` — `discrete_chance` 与 dt 无关概率

**03-worlds**
82. ★ `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-210` — `AutoEvaluate` 加权随机
83. `03-worlds:Assets/Scripts/WorldEngine/Events/Event Generation/EventGenerator.cs:136-219` — `assignOn` 事件挂钩

**19-citybound**
84. `19-citybound:cb_simulation/src/economy/households/mod.rs:219-242` — `graveness` 与 top5 问题
85. `19-citybound:cb_simulation/src/economy/market/mod.rs:193-233` — `TripCostEstimator` 与行程估价

**36-df-structures**
86. ★ `36-df-structures:df.personality.xml:1326-1340` — `personality_moodst`（情绪/思想/严重度）
87. ★ `36-df-structures:df.personality.xml:1408-1414` — `personality_needst`（focus_level 0..400）
88. `36-df-structures:df.personality.xml:1462-1466` — 8+8 短期/长期记忆 + 核心记忆
89. ★ `36-df-structures:df.job.xml:1726-1740` — `job` 结构（job_type/pos/timer/flags）
90. `36-df-structures:df.job.xml:1797-1806` — `job_handler` 与 2000 容量申请堆

**其他**
91. `20-powder-toy:src/simulation/STKM.cpp:805-827` — 火柴人 4 相步态 FSM
92. `20-powder-toy:src/simulation/FIGH.cpp:62-200` — 反应式战斗状态机（无寻路）
93. `02-gaia-maker:src/planet/mod.rs:54-74` — 每格槽位 `Tile{structure, animal[3], tile_events}`
94. `24-alien:source/Engine/Impl/Kernels/CellProcessor.cuh:39-59` — 按细胞类型收集工作队列
95. `25-fantasy-map-generator:src/model/political/battle/battle.ts:863` — 6 tick 一回合战斗模拟器
96. `28-cultivation-world-sim:src/classes/ai.py:50-120` — LLM 每空闲角色提案（规则裁决）
97. `32-worldbox-mcp:docs/game-api-notes.md:15-183` — WorldBox 对象模型（Actor/Kingdom/City；无 AI 细节）
98. `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:786-861` — Follower 被动模拟子集/晋升自愈
99. `w03-keeperrl-wiki:reports/w03-keeperrl-wiki/SUMMARY.md` — `RoomTrigger "THRONE" 0.0003` 等触发表（Wiki 摘要）

**本次直接回源码核验的 30+ 条（★）已覆盖**：`think.rs`、`work.rs`、`reservation.rs`、`sim.rs`、`hash.rs`、`camera.rs`、`rand.rs`、`monster_ai.cpp`、`task_map.cpp`、`village_control.cpp`、`time_queue.h`、`TaskManager.cs`、`Select.cs`、`DwarfAI.cs`、`DwarfThoughts.cs`、`Scheduler.cs`、`Job.hpp`、`JobManager.cpp`、`Squad.hpp/.cpp`、`NPC.cpp`、`JobQueue.cs`、`Character.cs`、`State.cs`、`JobManager.cs`、`Inventory.cs`、`work-planner.ts`、`decisions.ts`、`job.ts`、`systems.py`、`life_event.py`、`activity_actor.h`、`request.cc`、`bob.h`、`HTNPlanJob.cs`、`HTNSystem.cs`、`DoAfter.cs`、`ai/mod.rs`、`npc_ai/mod.rs`、`ModDecision.cs`、`personality.xml`、`job.xml`。

## 覆盖缺口与置信度

- **总体置信度：高**（核心 8 个项目的 AI/调度机制均有 REPORT + 专题深挖 + 源码直读；跨项目共识由 ≥6 个项目独立出现）。
- **未充分覆盖/仅弱证据**：
  1. **WorldBox 本体 AI**：`32-worldbox-mcp` 的反射笔记明确“Actor AI/任务/寻路/模拟 tick 不可见”，`31/w06` 亦无 AI 细节；因此“WorldBox 如何做个体 AI”在 43 份材料中为空白，自研只能借鉴 RimWorld/KeeperRL/Goblin Camp 等开源范式，不能声称“对齐 WorldBox 内部实现”。（置信度：低）
  2. **GOAP/JPS/影响图**：GOAP 在全部 42 份 SUMMARY 与本次回查中零实现；JPS 仅 `06` ESSENCE 一句建议；T69 影响图仅 `12-mindustry` 避让势场与 `14` Context Steering 的旁证，自研按“设计建议”写。（置信度：中/低，已按术语表降级）
  3. **`07-keeperrl` `DEEP_DIVE_ai_ecology_squads_part2.md`、`09` REPORT §4 之后的代码片段未逐行读**；`08` `LeafActs/CompoundActs` 细节来自深挖而非逐类精读；`14` `Content.Server/NPC/HTN/Preconditions`/`PrimitiveTasks` YAML 细节来自 REPORT；`16` `humanoid()` 之后分支与 `NPCUtilitySystem` 未读源码。
  4. **性能数字**：所有耗时/上限来自源码常量或作者注释，无实测；`06` 的 95 个 differential 测试与 `09` 的匈牙利耗时均为“未运行/仅注释”。自研需以原型基准（N 实体 × M 系统）重新定标。
  5. **LLM/脚本边界**：依赖 `28/29/30/33` 的结论与 `I-01` 尚未成文；具体脚本 VM 选型（Rhai/Lua/WASM）需与 T13/I-01 对齐。
  6. **`33-zhulu-rebuild`、`23-thrive`、`04-songs-of-foss`** 等项目的“AI”并非个体智能体（分别为政治/生态/气候），本专题仅作确定性、事件/宏观层与例外范式引用，未逐章回查其实现细节。
- **需后续核验的点**：① `06` 相机 LOD 是否在真实对拍中导致偏差（Q18 仍未运行验证）；② `27` 的 consideration 继承缺陷（`life_event.py:208` 属性名少下划线）是否影响文档承诺之外的用例；③ `07` `VillageControl::update` 循环内 `return`/`break` 的实际后果；④ `14` HTN 在数百 NPC 同时活跃时 4ms 队列与 128 配额的挤压情况（无基准）。

## 详实附录索引

- **本专题引用的核心深挖与分册**：
  - `reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md`（1,032 行）— ThinkTree/WorkGiver/预留/Bevy 前端/测试四层设施全解（§1–§6；本专题公式 1–3、锚点 1–18 主要来源）
  - `reports/07-keeperrl/DEEP_DIVE_ai_ecology_squads.md`（559 行）— 效用行为栈、ByCollective、TaskMap、13 触发器、小队/阵营（§1–§3；公式 4、锚点 19–27）
  - `reports/08-dwarfcorp/DEEP_DIVE_voxel_plan_ai.md`（870 行）— Task/Act/PlanService/需求情绪/寻路（§2–§3；锚点 28–35）
  - `reports/10-project-porcupine/DEEP_DIVE_JOBS_AND_AI.md`（272 行）— JobQueue/状态机/失败模式（锚点 44–47）
  - `reports/27-neighborly/DEEP_DIVE_social_events_story.md`（211 行）— LifeEvent/consideration 公式/缺陷/叙事挂点（公式 7、锚点 56–60）
  - `reports/10-project-porcupine/BUG_CATALOG.md` — JobQueue/PrioritizeJob 等缺陷编号
  - `reports/13-widelands/DEEP_DIVE_economy_lua_network.md` — Request/Supply/Transfer 与经济优先级
  - `reports/18-cataclysm-dda/DEEP_DIVE_map_perf_data.md` — activity_actor、缓存分频与数据工厂
- **各项目 REPORT / APPENDIX / ESSENCE / READING_LOG（按项目）**：
  - `reports/06-rim-rs/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, PART_subsystems_driver_notes.md}`
  - `reports/07-keeperrl/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/08-dwarfcorp/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/09-goblin-camp/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/10-project-porcupine/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, BUG_CATALOG.md}`
  - `reports/11-porcupine-fork/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/01-ashfolk/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/27-neighborly/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, DEEP_DIVE_code_review.md, DEEP_DIVE_transfer_playbook.md}`
  - `reports/18-cataclysm-dda/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/13-widelands/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, DEEP_DIVE_economy_lua_network.md}`
  - `reports/14-space-station-14/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/15-ss14-docs/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/16-veloren/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, DEEP_DIVE_rtsim_worldsim_economy.md}`
  - `reports/03-worlds/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/19-citybound/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, DEEP_DIVE_traffic_planning_actor.md}`
  - `reports/36-df-structures/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md, DEEP_DIVE_df_object_model_handbook.md}`
  - `reports/20-powder-toy/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/02-gaia-maker/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/24-alien/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/25-fantasy-map-generator/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/23-thrive/{REPORT.md, APPENDIX.md, ESSENCE.md, READING_LOG.md}`
  - `reports/28-cultivation-world-sim/{REPORT.md, ESSENCE.md, APPENDIX.md}`
  - `reports/29-phos/{REPORT.md, ESSENCE.md, APPENDIX.md}`
  - `reports/30-worldbox-llm/{REPORT.md, ESSENCE.md, APPENDIX.md}`
  - `reports/32-worldbox-mcp/{REPORT.md, docs/game-api-notes.md（见 SUMMARY/REPORT 引文）}`
  - `reports/33-zhulu-rebuild/{REPORT.md, ESSENCE.md, APPENDIX.md}`
  - `reports/34-worldbox-multiplayer/{REPORT.md, ESSENCE.md, APPENDIX.md}`
  - `reports/w03-keeperrl-wiki/{REPORT.md, ESSENCE.md, APPENDIX.md}`
  - `reports/w04-widelands-site/{REPORT.md, ESSENCE.md}`
- **本专题内的快速定位**：`## 算法与数据结构速查`（§1 思考树、§2 优先级公式、§3 调度骨架、§4 效用剪枝、§5 匈牙利、§6 经济优先级、§7 LifeEvent、§8 权重选择、§9 概率门/冷却、§10 字段表）；`## 证据锚点汇总`（99 条锚点，其中 ★ 为本次源码直读核验）。
