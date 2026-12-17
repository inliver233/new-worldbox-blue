# Agent Note: 任务-行为两层与协程行为树（DwarfCorp 最值得抄的架构决策）

Status: implemented

## Problem

殖民地模拟里，几十上百个个体要共同竞争大量工作（挖掘、搬运、建造、战斗、进食、睡觉），每个工作的执行周期又跨越很多帧，期间会遇到寻路失败、等待电梯、目标消失、被更高优先级的威胁打断等情况。如果把"选什么工作"和"怎么一步步做"写进同一个状态机，状态数会随工作种类相乘爆炸；如果每帧重新决定一切，又会出现抖动、抢任务和重复规划。需要一个既能让全局调度可比较（按距离与优先级分派），又能让单个动作干净地挂起与恢复的分层结构。

## Decision

DwarfCorp 采用"全局 Task + 个体 Act 协程树"的两层结构：

- `Task` 描述"该不该做、谁做划算、何时算完"：字段 `Category`（`TaskCategory` 位标志，用于职业能力过滤）、`Priority`（NotSet=-1 到 Urgent=4）、`MaxAssignable`、`AssignedCreatures`、`BoredomIncrease`/`EnergyDecrease`，虚方法 `ComputeCost(Creature)`、`IsFeasible(Creature)`、`IsComplete(WorldManager)`、`CreateScript(Creature)`、`ShouldRetry`、`OnEnqueued/OnDequeued/OnVoxelChange`（`DwarfCorp/TaskManagement/Task.cs:9-55`）。具体任务示例见 `KillVoxelTask`（`DwarfCorp/TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs:10-118`），其 `CreateScript` 返回 `KillVoxelAct`，入队时把自身写入 `DesignationSet`（`:101-114`）。
- `TaskManager` 持有全局 `List<Task> Tasks`，`GetBestTask(creature, minPriority)` 过滤职业、满员、完成、可行性与优先级，再以 `ComputeCost * (1 + 已分配数)` 选最优（`DwarfCorp/TaskManagement/TaskManager.cs:63-99`）；批量任务走 `AssignTasksGreedy`（代价矩阵 + 随机轮转，`:186-313`）或匈牙利法 `CalculateOptimalAssignment`（`:320-430`）；`Update` 以 `workGroupSize=2048` 的滑动窗口巡检并移除已完成任务（`:109-136`）。
- `Act` 是 C# 迭代器协程的行为树节点：`Run()` 返回 `IEnumerable<Status>`，`Tick()` 初始化后调用 `Enumerator.MoveNext()` 并返回 `Status`（Running/Fail/Success）（`DwarfCorp/TaskManagement/Act.cs:20-70`）。组合节点 `Select` 依次 Tick 子节点直到成功（`DwarfCorp/TaskManagement/ControlFlow/Select.cs:37-59`），另有 Sequence/Parallel/Repeat/WhileLoop/Wait 等；叶子如 `PlanAct`（提交异步寻路请求并 `yield return Running` 等待，`DwarfCorp/TaskManagement/LeafActs/PlanAct.cs:13-200`）与 `FollowPathAct`（按 `MoveAction` 逐步插值/跳跃/等电梯，`DwarfCorp/TaskManagement/LeafActs/FollowPathAct.cs:27-120`）。
- 枢纽在 `CreatureAI.ChangeTask`：把选中任务从 `Tasks` 取出，调用 `newTask.CreateScript(Creature)` 生成行为树，并清空黑板上的 `"NoPath"`（`DwarfCorp/Components/AI/CreatureAI.cs:673-693`）。`CreatureAI.PreEmptTasks` 每 4 真实秒检查更高优先级任务并抢占（`CreatureAI.cs:185-236`）。
- 每帧由 `DwarfAI.Update` 驱动：清理失效任务 → 抢占 → 需求反应（火/血量/精力/饥饿/欠薪/无聊）→ 对 `CurrentAct.Tick()`；任务完成或行为非 Running 则 `ChangeTask(null)`（`DwarfCorp/Components/AI/DwarfAI.cs:335-549`）。无任务时先查自己 `Tasks`，再问 `TaskManager.GetBestTask`，最后按 `IdleTasks` 加权表挑休闲行为（`DwarfAI.cs:512-525, 44-329`）。

## Alternatives considered

- **每帧集中式全局规划（所有单位共用一个大状态机/效用打分器一次算完）** — 最强论据是全局最优、无抢占抖动、易调试；但 DwarfCorp 的单位是异步长动作（寻路跨后台线程、等电梯、等动画），集中式规划要么每帧重算所有单位的执行进度，要么把每个行为的中间状态都存回全局表，复杂度和耦合度都远高于"每个 Act 自带迭代器"。其 `Blackboard` 方案把中间状态留在个体上，代码上更直接。
- **经典行为树库（带节点实例与黑板装饰器）** — 最强论据是工具化（可视化、热重载）与成熟模式；但 DwarfCorp 的行为需要大量跨帧等待与中途取消，用 C# `yield return` 表达顺序与等待只需一个迭代器对象，不需要额外的运行栈或节点返回码派发，且天然与 `JsonIgnore` 序列化约束兼容（读档后由 `CreateScript` 重建）。因此选择了自研协程树而非通用 BT 库。
- **把执行进度也写进 Task 对象、由 TaskManager 统一推进** — 最强论据是任务成为唯一状态源、无 `CurrentTask`/`Tasks` 两份清单同步问题；但任务种类与个体状态异构，且全局队列会在没有对象的上下文中推进动作；现方案把 `CurrentTask` 放在 `CreatureAI` 上、`Tasks` 作为待办池，让每个生物只推进自己的行为。

## Consequences

- **收益**：任务与执行彻底解耦，新工作只需一个 `Task` 子类加 `CreateScript`；行为树可用同步式代码写异步流程（寻路等待、路径步进、电梯排队）而无需显式状态枚举；全局任务可比较、可抢占、可跨生物复用同一 `Task` 实例。
- **成本与已知上限**：`GetBestTask` 是 O(任务数) 线性扫描（`TaskManager.cs:63-99`）；`AddTask` 用 `Name` 去重并把同名视为同一任务（`TaskManager.cs:33-38` 的 TODO）；`CurrentTask` 与 `Tasks` 靠约定同步，异常路径（`DwarfAI.cs:448-453` 捕获后 `ChangeTask(null)`）可能留下 Designation 或悬空引用；`Act` 不可序列化（`Enumerator` 为 `[JsonIgnore]`），读档后需重建当前行为（`DwarfAI.cs:406-418`）。
- **重访信号**：单位数或任务数上到数千时，线性扫描会成为瓶颈，应改为按类别/地块分桶 + 增量代价缓存；若要做行为可视化或脚本化行为，应把 `Act` 树显式化（父子数组）而非依赖迭代器闭包；若需要确定性回放，协程的恢复点不能依赖 wall-clock 与全局随机。

## Verification

- 任务接口与字段：`DwarfCorp/TaskManagement/Task.cs:9-55`。
- 分配算法：`DwarfCorp/TaskManagement/TaskManager.cs:28-136, 186-313, 320-430`。
- 协程节点与选择器：`DwarfCorp/TaskManagement/Act.cs:20-70`；`DwarfCorp/TaskManagement/ControlFlow/Select.cs:37-59`。
- 枢纽与每帧驱动：`DwarfCorp/Components/AI/CreatureAI.cs:673-693`；`DwarfCorp/Components/AI/DwarfAI.cs:335-549`。
