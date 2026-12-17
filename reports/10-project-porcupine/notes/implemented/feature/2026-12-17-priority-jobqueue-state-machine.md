# Agent Note: 三路分流 JobQueue + 链式 State 状态机的居民调度

Status: implemented

## Problem

基地建设模拟的核心体验是“玩家下令 → 居民自己找活、找材料、搬过去、干活、被更高优先级打断后还能回到队列”。这要求：(1) 任务有优先级且可按“材料是否够、是否可达”动态挂起而不是丢弃角色时间；(2) 居民的行为可组合、可中断、可排队（如先搬运再施工），且新增行为不用改调度器；(3) 玩家与 Lua 脚本都能创建任务。

## Decision

Project Porcupine 用“全局优先级队列 + 角色私有状态机”分工：

- **Job 数据模型**：`Job`（`Assets/Scripts/Models/Job/Job.cs`）携带 `tile`、`RequestedItems`（`Dictionary<string, RequestedItem>`，Min/Max 数量）、`DeliveredItems`、`Priority`（只有 `High=0, Medium=1, Low=2`，`Job.cs:153-158`）、`acceptsAny`、`adjacent`、`IsNeed`、`JobTime/jobTimeRequired`、`jobRepeats`、完成/中止/工作三类回调与 Lua 回调名列表（`Job.cs:64-90`、`284-334`）。`DoWork(dt)` 在材料未满足时不计工时，归零时依次触发 Lua 完成回调与 C# `OnJobCompleted`（`Job.cs:284-334`）。
- **JobQueue 三容器分流**（`Assets/Scripts/Models/Job/JobQueue.cs:16-27`）：`SortedList<JobPriority, Job>` + `DuplicateKeyComparer<JobPriority>(true)` 使同优先级后进先排（`Assets/Scripts/Utilities/DuplicateKeyComparer.cs:20-37`）；`jobsWaitingForInventory` 按缺失物品类型（`"*"` 表示 acceptsAny）挂起；`unreachableJobs` 队列存放当前不可达任务。`Enqueue` 依次判定：`JobTime < 0` 立即完成；材料无任何可满足来源→等待表；瓦片不可达或所有角色都在 `CharsCantReach`→不可达队列；否则按优先级入队（`JobQueue.cs:47-94`）。`InventoryCreated` 事件触发 `ReevaluateWaitingQueue`（`JobQueue.cs:26`、`231-264`），家具移除触发 `ReevaluateReachability`（`FurnitureManager.cs:227-235`、`JobQueue.cs:195-207`）。
- **领任务**：角色 `EveryFrameUpdate` 空闲时调 `jobQueue.GetJob(this)`，按优先级线性扫描并校验“库存可满足 + 瓦片从邻格可达 + 角色能走到库存”（`Assets/Scripts/Models/Character/Character.cs:334-354`、`JobQueue.cs:114-153`），得到任务后 `SetState(new JobState(this, job))`。
- **链式 State 状态机**：`State` 基类持 `NextState`，`Finished()` 切回 `character.SetState(NextState)`，`Interrupt()` 递归中断（`Assets/Scripts/State/State.cs:14-61`）。角色有一个每帧必跑的 `globalStates`（目前仅 `NeedState`，`Character.cs:104-107`）与一个 `stateQueue`（`Character.cs:303-321`）。状态实现：`JobState`（材料不足→`HaulState`；未到工地→`MoveState`；否则 `Job.DoWork`，`Assets/Scripts/State/JobState.cs:34-87`）、`HaulState`（`NextAction()` 在 Dump/Find/Pickup/Deliver/DropOff 五种子动作间切换，`Assets/Scripts/State/HaulState.cs:37-145`）、`MoveState`（按 `MovementSpeed/nextTile.MovementCost*dt` 插值，遇门 `Soon` 原地等、遇墙 `Never` 放弃，`Assets/Scripts/State/MoveState.cs:36-102`）、`IdleState`、`DumpState`。
- **家具侧任务生命周期**：`BuildableJobs` 持 `activeJobs/pausedJobs`，`Add(job)` 绑定 `job.buildable`、订阅 `OnJobStopped` 并入全局队列（`Assets/Scripts/Models/Buildable/BuildableJobs.cs:175-186`）；`PauseAll/ResumeAll` 与 `Furniture.IsOperating` 联动：失去电力时暂停本家具任务、恢复时重新入队（`Furniture.cs:535-548`、`BuildableJobs.cs:204-232`）。
- **库存预留**：搬运前 `Inventory.Claim(character, amount)` 写入带 120 秒有效期的 `InventoryClaim`（`Assets/Scripts/Models/Inventory/Inventory.cs:23`、`131-164`）；`MoveState.Interrupt()` 时 `ReleaseClaim` 并触发等待队列重评（`Inventory.cs:145-153`、`MoveState.cs:152-164`）。`InventoryManager.PlaceInventory(job, character)` 把角色携带物计入 `DeliveredItems`（`Assets/Scripts/Models/Inventory/InventoryManager.cs:145-171`）。
- **脚本创建任务**：Lua 用 `Job.__new(tile, type, nil, jobTime, requestedItems, Job.JobPriority.Low, repeats)` 构造并经 `furniture.Jobs.Add(job)` 入队，例如仓储补货（`Assets/StreamingAssets/LUA/Furniture.lua:190-208`）、金属冶炼（`306-363`）、采矿（`634-652`）。

## 共享契约：状态切换的约定

- 状态切换必须走 `SetState`（负责旧状态 `Exit`、新状态 `Enter`）；`Finished()` 只能切到构造时给的 `NextState`。
- `JobState.Interrupt()` 会把任务 `CancelJob` 后重新 `Enqueue` 并 `SetState(null)`，除非 `IsNeed`（`JobState.cs:100-122`）；因此 `PrioritizeJob` 若传入队列中同一任务实例，存在“重新入队 + 又绑定给当前角色”的双重占用风险（`Character.cs:266-274` 对照 `JobState.cs:100-122`）[推断，未运行验证]。
- 优先级只有三档；没有技能/职业筛选，角色是否能做只看可达性与库存。

## Alternatives considered

- **每个角色维护私有任务列表、不入全局队列** — 最强论据：无锁无竞争、实现最简单，角色不会被别人抢活。为何没选：基地里同一批任务需要全局排序与多角色协作；共享 `WaitingForInventory/Unreachable/CharsCantReach` 才能在一次地图变化后统一重评，而且玩家提交的新订单天然进入一个入口。
- **行为树 / 效用 AI（Utility AI）替代链式状态机** — 最强论据：更适合复杂需求权衡与“多目标打分”，不需要把行为写成线性链。为何没选：作者目标是可读的教学代码；`JobState → HaulState → MoveState` 的 `NextState` 链一眼能看完，“需求驱动”仅通过 `NeedState` 排队 Job 表达。代价是扩展“吃/睡/娱乐”这类并行动机时要改状态机结构（且 `NeedState` 现有实现因 `needPercent/biggestNeed` 从未赋值而失效，`Assets/Scripts/State/NeedState.cs:21-46`）。
- **JobQueue 只做 FIFO/堆，不做等待表与不可达表** — 最强论据：结构最少。为何没选：建造任务在材料尚未产出时不应阻塞整个队列，也不应让角色反复尝试不可达的工地；三路分流正是项目里最实用的调度设计。
- **任务自带完整 Lua 脚本对象（而非函数名回调）** — 最强论据：更灵活、可携带闭包状态。为何没选：Lua 函数名 + `OnJobCompleted` C# 委托对存档/克隆更简单（`Job` 被 `Clone()` 时复制回调名列表）。

## Consequences

- **收益**：一条清晰的“玩家订单/家具 OnUpdate → Job → 角色领取 → 备料 → 施工 → 家具回调”主循环；等待/不可达任务能在库存出现或地图变化时自动恢复；Lua 家具可以零 C# 改动地制造新任务；核心调度逻辑配有 Scheduler/OrderAction 等测试（`Assets/Editor/UnitTests/Models/OrderActionTest.cs`）。
- **代价与已知上限**：`GetJob` 的 `for` 循环先 `RemoveAt(i)` 再判断，不满足条件的任务被丢出队列且 `i++` 会跳过下一项（`JobQueue.cs:122-150`）；`ReInsertHelper` 用 `Reverse()` 恢复顺序对 `SortedList` 无效（`JobQueue.cs:266-271`）；`Job` 拷贝构造把 `jobWorkedLua` 同时拷进 `jobCompletedLua`（`Job.cs:131-132`）；`Job.GetName()` 对 `Type == null` 的任务会走异常分支（`Job.cs:485-495`）；`HaulState` 有遗漏的 `Profiler.EndSample()` 调用（`HaulState.cs:82`）；`NeedState` 需求驱动任务从未入队（`NeedState.cs:21-46`）。
- **重访信号**：角色数达到数百、任务数上千时需把线性扫描改为按“可达区域/技能/材料”建索引；需要抢占、工作优先级偏好或饥饿/睡眠并行动机时，要把三档优先级与链式状态机升级为效用/GOAP 层。
