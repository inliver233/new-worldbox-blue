# Agent Note: 照抄“扫描即出队”的任务派工实现

Status: rejected — 该写法会在角色领任务时静默丢弃未满足条件的任务，且扫描中被移除元素导致跳项，不能作为自研任务系统的骨架。

## Problem

自研 WorldBox-like 时需要一个给居民/工人派活的全局任务队列：任务带优先级、材料需求、可达性约束，角色空闲时来领一个能做的。Project Porcupine 的 `JobQueue.GetJob(Character)` 是一个可直接参考的现成实现，代码短（约 40 行）且带“库存等待表 / 不可达队列”的分流，看起来很适合搬进自己的项目。

## Proposal

把 Project Porcupine 的 `JobQueue.GetJob`（`repos/10-project-porcupine/Assets/Scripts/Models/Job/JobQueue.cs:114-153`）原样作为自研任务系统的基础实现：

1. 用 `SortedList<JobPriority, Job>` 按优先级排序，同优先级用 `DuplicateKeyComparer` 处理相等键（`repos/10-project-porcupine/Assets/Scripts/Utilities/DuplicateKeyComparer.cs:20-37`）。
2. 角色领活时对 `jobQueue` 从头线性扫描；命中一个“库存可满足 + 目标瓦片可从邻格到达 + 该角色不在 `CharsCantReach` + 能走到所需库存”的任务就 `return job`。
3. 扫描中对每个候选先 `jobQueue.RemoveAt(i)` 把它取出，条件不满足则打日志继续看下一个。
4. 入队时用 `Enqueue` 的三路分流（立即完成 / 等待库存 / 不可达），并在 `InventoryCreated` 与家具移除时重评。

## Alternatives considered

- **Peek 匹配后移除（正确的扫描语义）** — 最强论据：同一份线性扫描逻辑只需把“先移除再判断”改为“先判断命中再 `RemoveAt`”，或者在扫描前复制一份快照、命中后才从底层结构删除；不命中时队列保持完整，改动量极小。为何未被作者采用：从源码看，`GetJob` 在 `if (job.IsRequiredInventoriesAvailable() && job.tile.IsReachableFromAnyNeighbor(true))` 判断前就执行了 `jobQueue.RemoveAt(i);`（`JobQueue.cs:123-126`），条件失败分支只有 `DebugLog(" - job failed requirements, test the next.");` 而没有 `ReInsertHelper`（`JobQueue.cs:130-150`），应是教学代码遗留的疏漏而非深思熟虑的取舍；作者对其余两条分支（角色到不了工地、库存到不了）都调用了 `ReInsertHelper`，证明本意是保留任务。
- **按条件分桶索引（按所需物品类型/可达房间建立索引，O(1) 取候选）** — 最强论据：角色与任务规模上千时线性扫描不可接受，且能天然避免“扫到不合适的任务”这类分支。为何未作为当前方案：项目教学定位、队列规模小；但它是自研项目升级时的正确方向（可先用正确版线性扫描作为基线）。
- **让任务可被抢占（高优先级插队并中断当前角色）** — 最强论据：玩家点“优先”时应有确定性反馈。为何未采用：作者用 `Character.PrioritizeJob` 中断当前状态并直接新建 `JobState`（`Character.cs:266-274`），但中断旧 `JobState` 会 `AbandonJob → CancelJob → Enqueue` 当前任务（`JobState.cs:100-122`、`Job.cs:336-356`），若被优先的正是同一任务实例，会出现“同一 Job 同时在全局队列又被当前角色绑定”的双重占用 [推断，未运行验证]，属于该路线本身未解决一致性的证据。

## Risks

- **任务静默丢失**：任何在入队时还满足条件的任务，若在角色扫描时因库存被别的角色领走、路径被新墙截断、或 `IsRequiredInventoriesAvailable()` 暂为 false，都会被 `RemoveAt(i)` 后直接丢弃，既不在 `unreachableJobs` 也不在等待表；`ReevaluateReachability/ReevaluateWaitingQueue` 也救不回它们。触发条件在基地建设里很常见（多个角色几乎同时来领同一批任务）。
- **跳项**：`for (int i = 0; i < jobQueue.Count; i++)` 中 `RemoveAt(i)` 使后续元素前移，随后 `i++` 直接跳过原本的下一个任务；等价于最多只检查一半队列。
- **空引用风险**：`GetJob` 直接访问 `job.tile.IsReachableFromAnyNeighbor(true)`（`JobQueue.cs:130`），而 `NeedState` 会构造 `tile == null` 的需求任务（`Assets/Scripts/State/NeedState.cs:34`、`42`）；一旦需求任务进入主队列会抛 `NullReferenceException`（当前因 `needPercent` 从未赋值，该分支实际不会执行，属于两个缺陷相互掩盖）。
- **`ReInsertHelper` 名不副实**：`jobQueue.Reverse(); Enqueue(job); jobQueue.Reverse();`（`JobQueue.cs:266-271`）对 `SortedList` 的排序语义无效，`DuplicateKeyComparer` 在相等键时固定返回 `-1/1`，无法借此让任务回到原相对位置，可能改变同优先级任务的执行次序。
- **相关同类陷阱**（若整套照抄 `JobQueue/Job`）：`Job` 拷贝构造把 `jobWorkedLua` 同时拷进 `jobCompletedLua`（`Job.cs:131-132`）；`Job.GetName()` 对 `Type == null` 会走异常分支（`Job.cs:485-495`）；`Scheduler.Update` 每帧 `RemoveAll` 清理结束事件为 O(n)（作者自认可优化，`Scheduler.cs:181-183`）。
- **重提条件**：只有在把 `GetJob` 改为“先匹配后移除 + 索引化候选集 + 明确的任务状态机（queued/claimed/working/abandoned）”，并补上 `tile == null` 守卫与同优先级顺序测试之后，这套三路分流结构才值得作为自研队列的基线。
