# Agent Note: 最值得抄的架构决策——Job 前置链 + 显式预留 + 有界匈牙利匹配

Status: implemented

## Problem

在殖民地模拟（原项目自述目标为“宏观管理经济与军事”，`Readme.md:3-5`）中，玩家下的是区域/生产意图（砍树、建工坊、造物品、搬库存），而执行者是大量自主 NPC。如果让每个 NPC 各自“看到什么干什么”，会出现三类问题：多工人抢同一物品或同一堆放格；复合流程（先把原料搬进工坊再生 产、先把建材搬进工地再施工）难以表达；工人选择任务不合理导致空跑。需要一套统一的任务数据结构与调度器，把宏观意图变成可执行、可抢占、可回滚的微观步骤。

## Decision

Goblin Camp 用 `Job`（一串 `Task` 可执行步骤）作为调度原子，并采用三层机制（`repos/09-goblin-camp/Include/Goblin/Task/Job.hpp:45-160`、`Source/Task/JobManager.cpp:376-518`、`Source/Util/Game.cpp:1079-1347`）：

- **Job 两级结构**：`Job::tasks` 是 `std::vector<Task>`，`Task` 只含 `target/entity/action/item/flags` 五字段（`Include/Goblin/Task/Task.hpp:27-31`）；`Action` 枚举 35 种动作（`Include/Goblin/Task/Enum/Action.hpp:6-43`）。`Job` 另带 `_priority`（VERYHIGH/HIGH/MED/LOW）、`menial`（杂工/专家分流）、`attempts/attemptMax`、`internal`、`tool`、`obeyTerritory`、`fireAllowed` 等语义。
- **前置/父作业表达复合流程**：工坊生产时 `Construction::SpawnProductionJob()` 为每个原料生成 `Pickup` 子作业（`FIND→MOVE→TAKE→MOVE(容器)→PUTIN`），挂到 `parent` 的 `preReqs` 上，父作业本身只有 `MOVE→USE`；前置未完成时 `JobManager::AddJob` 把作业置 `paused` 放入 `waitingList`，每秒的 `JobManager::Update()` 检查 `PreReqsCompleted()` 后解冻重新入队（`Source/Mechanism/Construction.cpp:795-866`；`Source/Task/JobManager.cpp:44-62, 172-214`）。建造同构（`Source/Util/Game.cpp:217-240`）。
- **显式预留协议**：`Job` 持 `reservedEntities`、`reservedSpot(tuple<Stockpile,Coordinate,ItemType>)`、`reservedContainer/reservedSpace`，在创建作业时对目标物品 `Entity::Reserve(true)`、对堆放格 `Stockpile::ReserveSpot`、对容器 `Container::ReserveSpace`；`Job::~Job()` 统一释放预留、对 `connectedEntity` 调 `CancelJob()`、解除 `markedGround` 并移除地图 marker（`Source/Task/Job.cpp:64-79, 186-219, 266-274`）。失败 `Job::Fail()` 递归使父作业失败（`Source/Task/Job.cpp:221-225`）。
- **有界匈牙利指派**：`AssignJobs()` 每 tick 按优先级从高到低、menial/expert 分两组、每组最多 20 个作业，构造 `max(作业数, 等待NPC数)` 方阵，有效配对分值 `10000 - Distance(jobs[y].tasks[0].target, npcs[x].pos)`，作业需工具而 NPC 未持有时 `-2000`，空位填 1；`FindBestMatching` 用 O(n³) 匈牙利算法求最大权匹配（`Source/Task/JobManager.cpp:392-475`；`Source/Task/KuhnMunkres.cpp:19-147`）。工具类作业还受库存现有工具数 `maxToolJobs = CategoryQuantity - toolJobs.size()` 限流（`Source/Task/JobManager.cpp:377-381`）。
- **NPC 侧前插与回滚**：`NPC::StartJob` 若需工具而未持有，在任务头倒序插入 `FIND(工具类别)→MOVE→TAKE→WIELD→FORGET` 五步并记 `addedTasksToCurrentJob=5`；`TaskFinished` 失败时先剥掉这 5 步再 `JobManager::CancelJob` 回等待表（`Source/Entity/NPC.cpp:1656-1673, 208-266`）。

## Alternatives considered

- **每 NPC 自主扫描世界（效用 AI/黑板）** — 最强论据是无需集中队列、天然支持任意复杂目标；但 Colony 规模下每次扫描世界代价高，且“抢同一物品/格子”需要另一套预留机制，复合流程也无自然表达。项目选择集中队列 + 作业对象承载预留。
- **直接为每个微观动作建独立 Job（无复合 Job）** — 最强论据是调度更细粒度、失败隔离好；但“搬 3 块 Plank 再建”的前置依赖需要外部状态机，且每个 Pickup 都要在队列里竞争优先级，顺序不可控。因此选择父/子 Job 前置链。
- **贪心最近匹配或按距离排序** — 最强论据是 O(n log n) 极简；项目仍选择 20×20 有界匈牙利，因为距离+工具惩罚下的全局匹配明显减少空跑，而 20 的上限把 O(n³) 成本压在有界范围。源码未记录更早的贪心实现，[推断] 这是性能与质量折中。
- **继续用更多优先级档位/抢占式实时调度** — 项目保持 4 档 + 每秒解冻 + NPC 内部需求抢占，未引入优先级继承或 deadline。

## Consequences

- **收益**：宏观意图与微观执行共用一种 Job 数据；前置失败级联、预留随析构统一释放；20×20 匈牙利在可控成本下给出较优匹配；工具库存限流避免下发无法完成的作业（`JobManager.cpp:377-381`）。迁移到自研项目时可直接复用该骨架。
- **代价与已知上限**：每次 `AssignJobs` 只处理 ≤20 个作业，作业积压时需多 tick 消化；收集阶段对 `availableList` 线性遍历（`JobManager.cpp:388`）；预留依赖析构/取消路径完整，`STOCKPILEITEM` 会向 `jobs` 中间插作业（`NPC.cpp:1313-1329`），队列可变性高；`attemptMax` 默认 5（`Job.cpp:50`）会被反复抢占耗尽。**重访信号**：作业队列超过数百、或需要跨区域/跨城物流时，应把匹配改为分桶/流式并考虑共享任务板。
