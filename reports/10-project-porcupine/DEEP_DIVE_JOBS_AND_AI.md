# 10-project-porcupine 深读专题：任务、角色状态机与寻路的协作机制（DEEP_DIVE_JOBS_AND_AI）

> 本文是对 `Assets/Scripts/Models/Job/*`、`Assets/Scripts/Models/Character/*`、`Assets/Scripts/State/*`、`Assets/Scripts/Models/Inventory/*` 与 `Assets/Scripts/Pathfinding/*` 的精读补编，聚焦“一条指令如何变成角色行为并回写世界”，附关键源码节选（均 ≤30 行）与失败模式分析。路径相对 `repos/10-project-porcupine/`。

## 1. 全景：任务从哪来、到哪去

```
[玩家点击] BuildModeController.DoBuild ──► OrderAction.Build.CreateJob ─┐
[家具 Lua OnUpdate] Stockpile_UpdateAction / MiningDroneStation_UpdateAction ─┤
[工坊组件] Workshop.CanFunction → HaulingJobForInputs ─────────────────┤
[TileType 建筑] TileType.BuildingJob ─────────────────────────────────┤
[需求系统] NeedState（设计上）─────────────────────────────────────────┤
                                                                       ▼
                                            BuildableJobs.Add(job) 或 直接 jobQueue.Enqueue(job)
                                                                       ▼
  ┌──────────── JobQueue.Enqueue 分流 ────────────┐
  │ JobTime<0 → DoWork(0) 立即完成                 │
  │ 缺料 → jobsWaitingForInventory[missingType]    │◄─ InventoryCreated 事件 → ReevaluateWaitingQueue
  │ 不可达/全员 CharCantReach → unreachableJobs    │◄─ Furniture.Removed → ReevaluateReachability
  │ 否则 → SortedList<JobPriority, Job>.Add        │
  └────────────────────────────────────────────────┘
                                                                       ▼
                   Character.EveryFrameUpdate → jobQueue.GetJob(character) → JobState
                                                                       ▼
   JobState ──缺料──► HaulState ──Find/Pickup──► MoveState ──► DumpState
      │                  └──Deliver/DropOff──► MoveState ──► DoWork(0) → 回到 JobState
      └──材料齐且到点──► Job.DoWork(dt) → 完成回调 OnJobCompleted / OnJobStopped
                                                                       ▼
                  FurnitureManager.ConstructJobCompleted / Deconstruct / Lua 自定义回调
```

## 2. JobQueue：三路分流入队与优先级

`JobQueue` 的三个容器（`Assets/Scripts/Models/Job/JobQueue.cs:16-27`）：

```csharp
private SortedList<Job.JobPriority, Job> jobQueue;
private Dictionary<string, List<Job>> jobsWaitingForInventory;
private Queue<Job> unreachableJobs;

public JobQueue()
{
    jobQueue = new SortedList<Job.JobPriority, Job>(new DuplicateKeyComparer<Job.JobPriority>(true));
    jobsWaitingForInventory = new Dictionary<string, List<Job>>();
    unreachableJobs = new Queue<Job>();
    World.Current.InventoryManager.InventoryCreated += ReevaluateWaitingQueue;
}
```

`DuplicateKeyComparer`（`Assets/Scripts/Utilities/DuplicateKeyComparer.cs:20-37`）在 `x.CompareTo(y) == 0` 时固定返回 `equalReturn`（构造参数 `true` → `-1`）。`SortedList<TKey,TValue>` 不允许重复键，作者借此让“同优先级任务”被视为键不相等而可插入同一列表；返回 `-1` 意味着新元素被当作“小于”现有同键元素，从而插到同优先级组的前部。这是对 `SortedList` 的常见 hack，但依赖比较器不一致性（`Compare(x,y)=-1` 且 `Compare(y,x)=-1` 违反全序），在排序/二分查找边界可能产生未定义顺序，属于可借鉴但不应照搬的写法 [归纳]。

入队（`JobQueue.cs:47-94`，节选）：

```csharp
public void Enqueue(Job job)
{
    if (job.JobTime < 0) { job.DoWork(0); return; }            // 负工时=立即完成

    if (job.RequestedItems.Count > 0 && job.GetFirstFulfillableInventoryRequirement() == null)
    {   // 缺料：按“缺什么”挂起；acceptsAny 用 "*" 聚合
        string missing = job.acceptsAny ? "*" : job.GetFirstDesiredItem().Type;
        if (!jobsWaitingForInventory.ContainsKey(missing)) jobsWaitingForInventory[missing] = new List<Job>();
        jobsWaitingForInventory[missing].Add(job);
    }
    else if ((job.tile != null && job.tile.IsReachableFromAnyNeighbor(true) == false) ||
             job.CharsCantReach.Count == World.Current.CharacterManager.characters.Count)
    {   // 不可达：目标瓦片四周都走不进去，或所有角色都到不了
        unreachableJobs.Enqueue(job);
    }
    else
    {
        jobQueue.Add(job.Priority, job);
    }
    if (OnJobCreated != null) OnJobCreated(job);
}
```

要点：
- 等待表按“缺失物品类型”索引，因此“钢铁板”一出现，所有等待钢铁板的任务会被重新 `Enqueue`（`ReevaluateWaitingQueue`，`:231-264`）；`acceptsAny` 的任务统一挂在 `"*"` 下，任何库存出现都重评。
- 不可达队列的恢复依赖 `FurnitureManager.OnRemoved`（`:227-235`）触发 `ReevaluateReachability`（`:195-207`），并不在瓦片类型改变（如新建地板/拆墙）后自动触发——这是覆盖盲区 [归纳：`Tile.SetTileType`/`TileTypeChanged` 里没有重评调用]。
- `tile == null` 的任务在第二个条件里被特意跳过（`job.tile != null && ...`），但 `GetJob` 没有同样守卫（见 §3）。

## 3. GetJob：设计意图正确、实现有丢任务缺陷

```csharp
// JobQueue.cs:114-153（节选）
public Job GetJob(Character character)
{
    if (jobQueue.Count == 0) return null;
    for (int i = 0; i < jobQueue.Count; i++)
    {
        Job job = jobQueue.Values[i];
        jobQueue.RemoveAt(i);                       // ← 取出
        if (job.IsRequiredInventoriesAvailable() && job.tile.IsReachableFromAnyNeighbor(true))
        {
            if (CharacterCantReachHelper(job, character)) { ReInsertHelper(job); continue; }
            else if ((job.RequestedItems.Count > 0) && !job.CanGetToInventory(character))
            { job.AddCharCantReach(character); ReInsertHelper(job); continue; }
            return job;
        }
        DebugLog(" - job failed requirements, test the next.");  // ← 未回插：任务丢失
    }
    return null;
}
```

- **意图**：每次有角色空闲，按优先级找“自己现在能完成”的第一个任务；暂时不满足“角色到不了工地/工地到不了仓库”时，把它记入 `CharsCantReach` 并回插，避免同一角色反复尝试。
- **缺陷 1（丢任务）**：条件失败分支没有 `ReInsertHelper(job)`。一个在 `Enqueue` 时满足条件的任务，只要在派工瞬间“库存已被别的角色领走 / 库存被消耗 / 路径被新墙截断”，就会从队列消失。
- **缺陷 2（跳项）**：`RemoveAt(i)` 后后续元素前移，`i++` 使原本的下一项被跳过；最坏只检查一半队列。
- **缺陷 3（空引用）**：`job.tile.IsReachableFromAnyNeighbor(true)` 对 `tile == null` 会 NRE（`NeedState` 会构造 `tile=null` 的任务但当前未入队）。
- **正确写法（建议迁移时）**：

```csharp
// 自研建议：先匹配、后移除；带稳定次级键
for (int i = 0; i < queue.Count; i++)
{
    var job = queue[i];
    if (!job.CanBeDoneBy(character, out var blockReason)) { OnBlocked(job, character, blockReason); continue; }
    queue.RemoveAt(i);
    return job;
}
```

## 4. Job 生命周期与回调

`Job.DoWork`（`Assets/Scripts/Models/Job/Job.cs:284-334`，节选）：

```csharp
public void DoWork(float workTime)
{
    if (OnJobWorked != null) OnJobWorked(this);
    foreach (string luaFunction in jobWorkedLua.ToList())
        FunctionsManager.Furniture.Call(luaFunction, this);

    if (MaterialNeedsMet() == false) return;      // 材料没到齐：不计工时（但动画回调已触发）

    JobTime -= workTime;
    if (JobTime <= 0)
    {
        foreach (string luaFunction in jobCompletedLua.ToList())
            FunctionsManager.Furniture.Call(luaFunction, this);
        if (OnJobCompleted != null) OnJobCompleted(this);
        if (jobRepeats != true)
        {
            if (OnJobStopped != null) OnJobStopped(this);
        }
        else
        {
            JobTime += jobTimeRequired;            // 重复任务：补回工时
        }
    }
}
```

- 回调双通道：C# `OnJobWorked/OnJobCompleted/OnJobStopped` 委托与 Lua 函数名列表（`RegisterJobWorkedCallback/RegisterJobCompletedCallback`，`Job.cs:263-281`）。Lua 回调固定从 `FunctionsManager.Furniture` 命名空间调用（`Job.cs:293-296`），即使任务属于 Utility/其他类型。
- `JobTime` 在每次 `DoWork` 按传入的 `workTime`（= `deltaTime`，来自角色每帧或慢更、受时间倍率影响）递减；`subscription` 顺序在 `JobState` 里绑定 `OnJobCompleted/OnJobStopped`（`JobState.cs:25-27`）。
- `Job.CancelJob()`（`:336-356`）：触发 `OnJobStopped`；若 `buildablePrototype` 为 `Furniture` 则释放工作点预留；`World.Current.jobQueue.Remove(this)`。
- `Job` 的 JSON/存档：**不保存**；读档后所有任务丢失（家具的 `OnUpdate` Lua 会在下一慢更新重新生成仓储/工坊任务，但玩家已下的建造订单无法恢复）[归纳]。

## 5. 角色每帧决策与状态切换

`Character.EveryFrameUpdate`（`Assets/Scripts/Models/Character/Character.cs:326-364`，节选）：

```csharp
public void EveryFrameUpdate(float deltaTime)
{
    foreach (State globalState in globalStates) globalState.Update(deltaTime);   // NeedState

    if (state == null)
    {
        if (stateQueue.Count > 0) SetState(stateQueue.Dequeue());
        else
        {
            Job job = World.Current.jobQueue.GetJob(this);
            if (job != null) SetState(new JobState(this, job));
            else             SetState(new IdleState(this));    // TODO: 去酒吧喝一杯？
        }
    }
    state.Update(deltaTime);
    animation.Update(deltaTime);
    if (OnCharacterChanged != null) OnCharacterChanged(this);
}
```

- `SetState`（`:308-321`）：旧状态 `Exit()` → 赋新状态 → 新状态 `Enter()`；`InterruptState`（`:279-288`）只 `Interrupt()` 并置空，不调用 `Exit` 以免重复。
- `MyJob`（`:199-211`）：沿 `NextState` 链尾找到 `JobState` 再取 `Job`；因此 `MoveState/HaulState` 链尾必须是 `JobState`。
- `PrioritizeJob`（`:266-274`）：中断当前状态后直接 `SetState(new JobState(this, job))`，可能造成与 `AbandonJob` 的重复入队（见 `BUG_CATALOG.md` #12）。

## 6. JobState → HaulState → MoveState 细节

`JobState.Update`（`Assets/Scripts/State/JobState.cs:34-87`，节选）：

```csharp
if (jobFinished) { Finished(); return; }

if (Job.MaterialNeedsMet() == false)
{
    if (Job.IsRequiredInventoriesAvailable() == false) { AbandonJob(); Finished(); return; }
    character.SetState(new HaulState(character, Job, this));   // 去备料，完成后回到本状态
}
else if (Job.IsTileAtJobSite(character.CurrTile) == false)
{
    List<Tile> path = Pathfinder.FindPathToTile(character.CurrTile, Job.tile, Job.adjacent);
    if (path != null && path.Count > 0)
        character.SetState(new MoveState(character, Job.IsTileAtJobSite, path, this));
    else
    {
        if (!World.Current.jobQueue.CharacterCantReachHelper(Job, character)) Job.CharsCantReach.Add(character);
        Interrupt();
    }
}
else
{
    if (Job.tile != character.CurrTile) character.FaceTile(Job.tile);
    Job.DoWork(deltaTime);
}
```

- `Job.IsTileAtJobSite`（`Job.cs:233-245`）用 `Pathfinder.GoalTileEvaluator(tile, adjacent)` 生成 `bool(Tile)`：`adjacent=true` 时接受八邻或上下格（上格要求 Empty），`adjacent=false` 时必须站在目标格本身。注意注释 `// TODO: This doesn't handle multi-tile furniture`：对 2×2 家具的工作点只有基准格一项。
- ③ 分支中 `Interrupt()` 调 `AbandonJob()`：取消任务、重新入队、`SetState(null)`；回到 `EveryFrameUpdate` 后下一帧会重新 `GetJob`。
- `HaulState` 的决策表（`HaulState.cs:110-145`）已在 `APPENDIX.md` §C.5 给出伪代码；其状态机不保存进度（每次 `Update` 都重新 `NextAction`），靠“角色站在哪、手里有什么”隐式表达阶段；阶段之间用 `SetState(new MoveState(..., this))` 保持返回链。
- `FindMaterial` 中 `inv.Claim(character, min(inv.AvailableInventory, AmountDesired))` 的 `Claim` 只是记账（`Inventory.cs:131-143`），不阻止其他角色再次 `Claim` 超额——`AvailableInventory` 已扣除已有 claim，所以后续 `Claim` 最多拿到剩余额度；但 `HaulState.PickupMaterial` 的量计算用的是 `Job.AmountDesiredOfInventoryType` 而非 claim 量，存在理论上的超领 [推断]。
- `MoveState.Update`（`MoveState.cs:36-102`）的移动量 `character.MovementSpeed / nextTile.MovementCost * deltaTime`：`MovementSpeed` 已是格/秒，除以目标格 `MovementCost` 后穿门（门 `MovementCost=1`、气闸门 `PathfindingModifier` 不影响）没有额外减速；若 `MovementCost` 为 0 的墙，成员不会进入该分支（寻路不会给出墙边）。过冲处理 `overshotMovement` 与 `nextTile.IsEnterable()` 判断见 `:62-95`。
- 所有 `MoveState` 共享同一套门开合逻辑：`Tile.IsEnterable` 在无家具时返回 `Yes`，有家具时 `Furniture.IsEnterable` 调 Lua；门 Lua 通过 `is_opening=1` 并每慢帧增加 `openness` 直到 1（`Furniture.lua:21-39`、`132-140`）。

## 7. 寻路如何服务任务：两级模型与 Goal 委托

`Pathfinder.FindPathToInventory`（`Assets/Scripts/Pathfinding/Pathfinder.cs:74-135`）摘要：

1. `RoomPath_AStar(World.Current, start.GetNearestRoom(), RoomGoalInventoryEvaluator(types, canTakeFromStockpile), RoomHeuristic())` —— 在房间图上找“含目标库存的最近房间”；
2. 若找到房间路径，取最后一个出口（`GetNearestExit(roomPath)`，注意处理室外房反转，`Pathfinder.cs:392-398`），遍历 `InventoryManager.Inventories[type]` 选离出口直线距离最近的库存格；
3. `FindPathToTile(start, targetTile)` 在瓦片图上做 A*（`Path_AStar`， Manhattan 启发式 `ManhattanDistance`）；
4. 房间图无解时回退：`Path_AStar(..., GoalInventoryEvaluator(...), DijkstraDistance())` 全瓦片 Dijkstra（`:109-124`）。

复杂度讨论：
- 房间图很小（房间数量级），`RoomPath_AStar` 代价低；Tile A* 每步 `GetNeighbours(true, true)` 构造 `Tile[10]` 并 LINQ 过滤（`Tile.cs:367-399`），且每次 `new Path_AStar` 新建 `closedSet/came_From/g_score/f_score/openSet` 五个容器（`Path_AStar.cs:36-135`）。
- `GoalTileEvaluator`、`GoalInventoryEvaluator`、`GoalCanFitInventoryEvaluator` 等以闭包形式组合，使同一份 A* 支持：去工地、找材料、找空地丢弃、找床（`FindPathToFurniture`，`Pathfinder.cs:200-236`）、找最近房间（`FindNearestRoom`，`:170-181`）。
- 缓存现状：`Cache.cs` 实现了 `CacheKey(start,end)` 与 LRU 20，但未被引用；若接入，需要与 `World.tileGraph` 失效/`RegenerateGraphAtTile` 同步版本号，否则会返回过期路径。

## 8. 失败模式与迁移建议

| 失败模式 | 触发 | 现有表现 | 自研建议 |
|---|---|---|---|
| 任务丢失 | 角色领活时库存被抢/路径被堵 | `GetJob` 静默丢弃；任务无日志（需开 `FSM_DEBUG_LOG`） | 显式 `blocked` 状态 + 重评事件；统计任务账目守恒（生成=完成+取消+阻塞） |
| 任务重复占用 | `PrioritizeJob` 同一实例 | `AbandonJob` 入队 + 新 `JobState` 绑定 | 任务加 `claimedBy`；优先前先从队列摘除 |
| 居民卡死/空转 | 需求任务 `tile=null`、`NeedState` 死分支 | 不会入队，氧气靠产气设备维持 | 需求用独立行为层，不依赖 `Job.tile` |
| 路径过期 | 移动中新建墙 | 到格边才发现并放弃（`MoveState.cs:83-95`） | 瓦片/家具变化事件使受影响路径失效 |
| 慢帧抖动 | `tileGraph==null` 后首次寻路 | 在寻路调用里全量重建（`Path_AStar.cs:48-51`） | 在系统 tick 里分摊重建或在加载/批量变更后重建 |
| 存档丢任务/停工 | 读档 | `JobQueue`、`Character.state` 不存档；家具 `OnUpdate` 重生部分任务 | 任务/状态可序列化，或读档后统一“重新规划”并保留玩家订单 |
| 工坊停摆 | `Workshop` 条件写错/依赖组件 | `CanFunction` 在 `HaulConditions` 分支可能 NRE | 组件配置校验 + 启动期实例化干跑 |

## 9. 关键源码片段索引

- `Assets/Scripts/Models/Job/JobQueue.cs:16-27` — 三容器字段与 `InventoryCreated` 订阅。
- `Assets/Scripts/Models/Job/JobQueue.cs:47-94` — `Enqueue` 三路分流。
- `Assets/Scripts/Models/Job/JobQueue.cs:114-153` — `GetJob` 扫描与缺陷。
- `Assets/Scripts/Models/Job/JobQueue.cs:195-264` — `ReevaluateReachability` / `ReevaluateWaitingQueue`。
- `Assets/Scripts/Models/Job/Job.cs:64-90` — `Job` 构造与默认值。
- `Assets/Scripts/Models/Job/Job.cs:284-334` — `DoWork` 工时与回调。
- `Assets/Scripts/Models/Job/Job.cs:362-462` — 材料满足判定。
- `Assets/Scripts/Models/Character/Character.cs:326-364` — 每帧调度。
- `Assets/Scripts/Models/Character/Character.cs:264-321` — `PrioritizeJob/SetState/QueueState/InterruptState`。
- `Assets/Scripts/State/State.cs:14-61` — 状态基类与 `Finished`。
- `Assets/Scripts/State/JobState.cs:34-122` — 任务状态与 `AbandonJob`。
- `Assets/Scripts/State/HaulState.cs:37-145` — 搬运五子动作。
- `Assets/Scripts/State/MoveState.cs:36-102` — 移动与门/墙处理。
- `Assets/Scripts/Models/Inventory/Inventory.cs:102-164` — 认领 TTL。
- `Assets/Scripts/Models/Inventory/InventoryManager.cs:145-209` — 送达与拾取。
- `Assets/Scripts/Pathfinding/Pathfinder.cs:74-135` — 两阶段找库存。
- `Assets/Scripts/Pathfinding/Path_AStar.cs:36-135`、`:208-264` — A* 主体与距离。
- `Assets/Scripts/Models/Buildable/BuildableJobs.cs:175-232` — 家具任务容器。
- `Assets/StreamingAssets/LUA/Furniture.lua:160-237`、`:252-290`、`:306-363` — Lua 周期性创建 Job 的三个范例。
