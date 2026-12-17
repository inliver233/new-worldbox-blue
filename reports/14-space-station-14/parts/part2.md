## 4. 实体、AI 与任务系统

### 4.1 实体与组件存储：句柄 + 位掩码原型 + 泛型索引

**实体句柄。** 实体不是对象，而是 `EntityUid` 值类型（`RobustToolbox/Robust.Shared/GameObjects/EntityUid.cs:36` 的 `Id` 字段，`FirstUid = 1` 见 `:46`，`IsValid()` 见 `:82`）；跨网络引用用独立的 `NetEntity`，服务器用 `Dictionary<NetEntity, (EntityUid, MetaDataComponent)> NetEntityLookup` 做双向映射（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Network.cs:17`、`:25`）。`MetaDataComponent` 上缓存 `NetEntity`（`RobustToolbox/Robust.Shared/GameObjects/Components/MetaDataComponent.cs:79`）、`NetComponents`（`:72`，`Dictionary<ushort, IComponent>`，网络 ID 到组件实例）、`EntityLastModifiedTick`（`:89`）、`Flags`（`:155`）与暂停状态（`:181`）。

**组件类型索引。** 每个组件类型在首次静态访问时通过 `CompIdx.Store<T>.Index = new(Interlocked.Increment(ref _CompIdxMaster))` 获得一个连续整数（`RobustToolbox/Robust.Shared/GameObjects/CompIdx.cs:57`、`:59` 的静态构造）；`CompIdx` 静态构造函数先强制初始化 `MetaData/Transform/Physics` 三个组件，使它们固定占据前三个索引（`:61` 的注释与代码）。这样 `CompIdx.Value` 就是紧凑数组下标，可直接用于 `Dictionary<EntityUid, IComponent>[] _entTraitArray`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:46`）与逐事件处理器数组。仅有 `[DenseComponent]` 标注的组件（整个内容与引擎只有 `MetaDataComponent` 与 `TransformComponent` 两处）额外进入 `SparseJaggedArray<IComponent>` 按整数 `EntityUid.Id` 直接寻址（`EntityManager.Components.cs:41` 的 `DenseBucketSize = 256`；`RobustToolbox/Robust.Shared/GameObjects/DenseComponent.cs` 维护全局 `DenseComponent.Index`）。

**原型（Archetype）位掩码。** `Archetype`（`RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9`）表示“拥有完全相同组件集合的实体类型”：`ulong[] Mask` 按 `CompIdx.Value` 每个位表示一个组件（`:16`），`CompIdx[] Components` 按位升序列出组件（`:21`），`AddEdges`/`RemoveEdges` 是 `Dictionary<int, int>`（`:26`）实现组件增删时的原型迁移缓存。`EntityManager` 用 `JaggedArray<int> _entArchetypes` 以实体 ID 直接索引原型号（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Archetypes.cs:15` 的桶大小 256、`:17` 的 `NoArchetype = -1`），`GetDispatchIndex`（`:42`）按需给原型分配稀疏的“分发表下标”，让事件分发表不必为每个中间原型都分配槽位。

**查询。** 业务代码使用 `EntityQuery<TComp>`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2086`）或 `EntityQueryEnumerator<T...>`（`:2698`）。当前实现本质上是“每组件类型一个 `Dictionary<EntityUid, IComponent>` 的全部枚举 + 检查 `Deleted`、`MetaData` 是否存在与 `EntityPaused`”（`:2698` 起的 `MoveNext`），多组件查询对第 2 个字典做 `TryGetValue`。注意这不是按原型过滤的列式迭代器：`Archetype.cs:11` 的注释直言“将来会用 Arch；现在只是轻量实现，以便先干掉 EntityEventTable 而不用大迁查询”。

**组件生命周期。** `Component.LifeStage` 枚举定义于 `RobustToolbox/Robust.Shared/GameObjects/Component.cs` 尾部：`PreAdd → Adding → Added → Initializing → Initialized → Starting → Running → Stopping → Stopped → Removing → Deleted`。`EntityManager.LifeCycle.cs` 的五个方法严格推进并抛定向组件事件：`LifeAddToEntity`（`:16`，`ComponentAdd`，创建时 `CreationTick/LastModifiedTick = CurrentTick`）、`LifeInitialize`（`:35`，`ComponentInit`）、`LifeStartup`（`:49`，`ComponentStartup`）、`LifeShutdown`（`:66`，`ComponentShutdown`，未启动的组件直接置 `Stopped`）、`LifeRemoveFromEntity`（`:87`，`ComponentRemove`）。实体级则是 `EntityLifeStage`：`PreInit → Initializing → Initialized → MapInitialized → ... → Terminating`。实体生成链路为：`AllocEntity`（分配 `EntityUid`、`NetEntity`、抛 `EntityAdded` 并加 `MetaData`/`Transform`）→ `EntityPrototype.LoadEntity`（逐组件反序列化并 `AddComponent`）→ `InitializeAndStartEntity`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:1025`）依次 `InitializeEntity`、`StartEntity`、`RunMapInit`（`:1084`，提升到 `MapInitialized` 并在该实体上抛 `MapInitEventInstance`）。这一顺序保证“所有组件都完成 `ComponentStartup` 后才统一触发地图初始化事件”，使跨组件初始化逻辑可以放心放在 `MapInitEvent` 处理器里。

### 4.2 定向事件总线：用“组件类型 × 事件类型”定位处理器

**订阅模型。** 事件分两类：`SubscribeLocalEvent<TComp, TEvent>(handler)` 是定向（directed）订阅——只在该实体拥有 `TComp` 时调用；`SubscribeLocalEvent<TEvent>(handler)` / `SubscribeNetworkEvent<TEvent>` 是广播订阅（`EntitySystem.cs:127` 起的 `RaiseLocalEvent` 与 `EntitySystem.Subscriptions.cs`）。全仓库传统写法 4,179 处 `SubscribeLocalEvent<`，而方法级特性 `[SubscribeLocalEvent]` 已在 439 个文件出现 1,464 处（例如 `Content.Shared/Metabolism/MetabolizerSystem.cs:39` 起 6 个处理器），由源码生成器自动在 `AutoSubscriptions()` 中补上订阅调用。

**数据结构。** `EntityEventBus`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:104`）把处理器按 `DirectedEventHandler?[]?[] _compEventHandlersById` 二级数组存放：第一维是 `EventIdx.Of<TEvent>()`（事件类型的紧凑 ID），第二维是 `CompIdx.Value`；广播处理器单独按事件类型存。每个事件注册信息 `EventData` 里带 `Archetypes` 数组，缓存“该原型下有哪些组件订阅了此事件，按顺序排好”。

**构建分发表。** 首次在某原型上抛某事件时 `BuildArchetypeEntries`（`EntityEventBus.Directed.cs:533`）遍历该原型的 `Components`，查出每个组件对该事件的 `DirectedRegistration`，生成 `ArchetypeEventEntry(CompIdx Component, int DenseIndex, DirectedRegistration Registration)` 数组并按 `Registration.Order` 稳定排序（`:552` 附近），写入 `EventData.Archetypes[dispatchIndex]`。之后每次抛事件就是一次数组索引 + 线性遍历：

```csharp
// RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:562（EntDispatch 精简）
private void EntDispatch(EntityUid euid, EventData data, ref Unit args)
{
    var archetype = _entMan.GetArchetypeIndex(euid);
    if (archetype == EntityManager.NoArchetype) return;
    var entries = GetArchetypeEntries(data, archetype);   // 命中缓存；未命中则 BuildArchetypeEntries
    // 表是共享且不可变的，处理器在循环中增删组件不会破坏迭代：
    // 每个处理器按需取组件，已删除的跳过，新加的不会在本轮被调用
    foreach (var entry in entries)
        if (_entMan.TryGetComponentForEvent(euid, entry.Component, entry.DenseIndex, out var comp))
            entry.Registration.Handler(euid, comp, ref args);
}
```

这一段是整份源码最值得抄的机制：**事件分发的定位成本从“运行时查组件集合”变成“按原型查一次并缓存”，同时通过“循环中永不直接持有组件引用”保证处理器可以安全地增删组件**（注释 `:570` 到 `:572` 明说该表共享且不可变）。此外 `EntDispatchMerged`（`:583`）在 `broadcast=true` 时把定向处理器与广播处理器按 `Order` 归并成一次有序遍历（同序号时定向先于广播），避免同一事件两次遍历。

**排序与冲突检测。** 带顺序的订阅通过 `SubscribeLocalEvent<TComp,TEvent>(handler, orderType, before, after)` 声明；`UpdateOrderSeq`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14`）以 `orderType`（通常是系统类型）分组，先验证“同一系统对同一事件的所有订阅必须给出相同 before/after”，再 `TopologicalSort.FromBeforeAfter(..., allowMissing: true)`（`:52`）求序并给每个注册分配递增 `Order`。`LockSubscriptions`（`EntityEventBus.Directed.cs:395`）在服务器/客户端启动完成后冻结所有字典为 `FrozenDictionary` 并预计算排序；`EntAddSubscription`（`:430`）对“同组件同事件重复订阅”直接抛 `InvalidOperationException`，把冲突提前到启动期。

**按值 vs 按引用事件。** 大多数事件是结构体并通过 `ref` 传递（声明 `[ByRefEvent]`，分析器 `RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17` 强制按引用订阅与抛出，否则报编译错误），避免每次伤害/查询事件都在堆上分配。例如 `BeforeDamageChangedEvent`、`DamageDealtEvent`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:252`、`:294`）。`RaiseLocalEvent(uid, ref ev)` 通过 `Unsafe.As<TEvent, Unit>` 把任意结构体当统一 `Unit` 引用传递，使核心分发无需为每个事件类型 JIT 一份方法（`EntityEventBus.Broadcast.cs:108` 附近注释）。`QueueLocalEvent`（`EntitySystem.cs:156`）把事件放入队列，在 tick 末 `ProcessEventQueue`（`EntityEventBus.Broadcast.cs:134`）统一派发，切断重入链。

**直接组件事件的重击警告。** `RaiseComponentEvent`（`EntityEventBus.Directed.cs:89` 与 `:158`）的接口注释写道：它只应给组件网络源码生成器用，`DO NOT USE THIS IN CONTENT UNLESS YOU KNOW WHAT YOU'RE DOING`，可能随时被收回 internal——这是团队对“绕过实体直接唤醒单个组件”的统一态度。

### 4.3 AI：HTN 规划 + 异步时间片 + 睡眠/唤醒

SS14 的 NPC 不用行为树或效用 AI，而是 **HTN（Hierarchical Task Network）+ 原型化任务域 + 效用查询（utility queries）**：

- **组件与原型**：`HTNComponent : NPCComponent`（`Content.Server/NPC/HTN/HTNComponent.cs:8`）持有 `HTNCompoundTask RootTask`（`:14`，来自 YAML）、`HTNPlan? Plan`（`:26`）、`PlanCooldown = 0.45f`（`:33`）、`ConstantlyReplan = true`、`PlanningJob/PlanningToken`。任务域写在 `Resources/Prototypes/NPCs/*.yml`：`root.yml` 定义 `TurretCompound`、`SimpleHumanoidHostileCompound` 等 `htnCompound`，分支内是 `HTNPrimitiveTask`（带 `preconditions`、`operator`、`services`、`effects`）或嵌套 `HTNCompoundTask`；`follow.yml` 展示跟随行为（`MoveToOperator`、`PickAccessibleOperator`、`WaitOperator`、`RandomOperator`）。操作符与前置条件（`Preconditions/`、`PrimitiveTasks/`，共 79 个 HTN 相关源文件）通过 `[DataDefinition]` 从 YAML 反序列化，并在 `OnLoad()` 中注入依赖（`Content.Server/NPC/HTN/HTNSystem.cs:69` 到 `:120`）。
- **调度与睡眠**：`NPCSystem.Update`（`Content.Server/NPC/Systems/NPCSystem.cs:146`）每 tick 只调用 `_htn.UpdateNPC(ref _count, _maxUpdates, frameTime)`（`:154`），`_maxUpdates` 来自 `npc.max_updates=128`（`Content.Shared/CCVar/CCVars.NPC.cs:8`），用轮转游标保证每 tick 最多推进 128 个活跃 NPC；`ActiveNPCComponent` 的存在即“醒着”（`WakeNPC`/`SleepNPC` 增删该组件，`:100` 起到 `:130`），玩家接管 `PlayerAttachedEvent`、死亡/昏迷、初始化失败都会让 NPC 睡眠，从而把 CPU 留给真正需要决策的个体。`ActiveGauge` 指标记录 `npc_active_count`。
- **规划器**：`HTNSystem.UpdateNPC` 先 `_planQueue.Process()`（`:180`，4ms 预算），再遍历活跃 NPC；`RequestPlan`（`:478`）把 `HTNPlanJob(0.02, ProtoMan, RootTask, Blackboard.ShallowClone(), branchTraversal, token)` 入队（`:493`）。`HTNPlanJob.Process`（`Content.Server/NPC/HTN/HTNPlanJob.cs:39`）是一个显式栈的深度优先分解：遇到复合任务就按分支顺序找第一个所有前置条件满足的分支；选分支前把当前黑板快照、复合任务、分支号、已生成原始任务数压入 `decompHistory` 栈，一旦后续原始任务的前置条件或 `Operator.Plan()` 失败就 `RestoreTolastDecomposedTask` 回滚到上一个分解点并把分支号加一再试（`:111` 到 `:119`、回滚实现 `:199` 到 `:225`）。原始任务通过 `PrimitiveConditionMet`（`:137`）先检查 `Preconditions` 再 `await primitive.Operator.Plan(blackboard, Cancellation)`，其返回的 `effects` 写入黑板并记入计划，供运行时 `StartupTask` 应用（`Content.Server/NPC/HTN/HTNSystem.cs:439` 附近：规划时做的昂贵结果如寻路结果可直接复用到执行阶段）。规划过程中 `await SuspendIfOutOfTime()` 允许在任意任务边界挂起，`_planQueue` 下次继续。
- **执行**：`HTNSystem.Update(comp, frameTime)`（`Content.Server/NPC/HTN/HTNSystem.cs:342`）在计划冷却到期且 `ConstantlyReplan` 时重新请求计划；有旧计划就继续执行：必要时先做 `services`（如 `UtilityService` 通过 `NPCUtilitySystem.GetEntities` 重新选取目标并写黑板），再调用当前 `Operator.Update(blackboard, frameTime)`，返回 `Finished` 就 `ShutdownTask`、`Plan.Index++`、`StartupTask` 下一个原始任务，返回 `Failed` 则关停整个计划等下一次规划。调试时可把 `BranchTraversalRecord` 展开成文本经 `HTNMessage` 传给管理员客户端（`:258` 附近）。

一句话总结：**HTN 规划是“可中断的异步作业”，执行是“每 tick 有限配额的轮转”，睡眠由组件 Presence 表达**；这套组合让数百个 NPC 的规划峰值被摊平到帧预算中。

### 4.4 寻路：网格可达图 + 传送门 + 并行 A*

`PathfindingSystem`（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:34`）的注释给出了选型理由：理想方案是分层网格寻路，但游戏有三角墙/斜墙/窗户等异形障碍，Recast 又过重且要引入新库，于是自研网格可达图。

- 每张网格挂 `GridPathfindingComponent`，以 16 瓦片区块为单位缓存 `PathPoly`/`PathPoly` 邻居与 `PathPortal`（跨网格/跨滑索的传送门，支持“闸门/滑杆”等跨图连接，见 `PathfindingSystem.Grid.cs`）。网格变更按区块 `DirtyChunk`，仅在查询时重建脏区块的可达图。
- 请求类型有 `AStarPathRequest` 与 `BFSPathRequest`（`:51` 的类型定义在 `PathRequest.cs`），请求在 `Update`（`:100`）中批量处理：`PathTickLimit = 256`（`:78`）、总时间上限 `PathTime = 3ms`（`:71`），用 `Parallel.For(0, amount, options, ...)`（`:118`）并行求解，`ArrayPool<PathResult>.Shared.Rent(amount)` 复用结果数组（`:114`）；超时未完成的请求返回 `PathResult.Continuing` 保留到下一 tick（`:120` 附近）。并发参数取 `_parallel.ParallelProcessCount`。
- 寻路结果是 `TaskCompletionSource` 异步返回给 `MoveToOperator` 等调用方，避免同步阻塞系统更新。

### 4.5 DoAfter：可预测的“带取消条件的计时动作”

`SharedDoAfterSystem`（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:19`）是交互与任务的统一原语（按门、打针、拆装、进食等都走它）：

- 数据：`DoAfterComponent`（`Content.Shared/DoAfter/DoAfterComponent.cs:8`，`[RegisterComponent, NetworkedComponent]`）持有 `Dictionary<ushort, DoAfter> DoAfters`；`DoAfter`（`Content.Shared/DoAfter/DoAfter.cs`）记录 `StartTime`、`CancelledTime`、`Completed`、`UserPosition`、`TargetDistance`、`InitialHand/InitialItem` 与 `DoAfterArgs`（`Delay`、`BreakOnMove`、`BreakOnDamage`、`DamageThreshold`、`NeedHand`、`Event` 等）。`ActiveDoAfterComponent` 是空标记组件，用于让 `Update` 只枚举有待办动作的实体。
- 流程：`TryStartDoAfter`（`SharedDoAfterSystem.cs:248`）校验后写组件并 `Dirty`。`Update`（`SharedDoAfterSystem.Update.cs:25`）枚举 `ActiveDoAfterComponent + DoAfterComponent`，过滤 `CurTime` 后把字典值拷到复用的 `DoAfter[] _doAfters` 数组（`:96` 到 `:99`，避免遍历时修改集合），逐个判断：已取消/已完成超过 `ExcessTime=0.5s`（`SharedDoAfterSystem.cs:30`）则移除；`ShouldCancel`（`:197`）为真则取消；否则计时到达 `Delay` 就 `TryComplete`（`:173`）→ `RaiseDoAfterEvents`（`SharedDoAfterSystem.cs:105`）向目标抛 `doAfter.Args.Event`。任一实体出错时在 `EXCEPTION_TOLERANCE` 下取消其全部 do-after 并记录日志（`SharedDoAfterSystem.Update.cs:37` 到 `:80`）。
- 预测与同步：`ComponentGetState` 直接发送整个 `DoAfters` 字典（`OnDoAfterGetState`，`SharedDoAfterSystem.cs:147` 附近），客户端收到后整体覆盖（`OnDoAfterHandleState`：注释解释“客户端可能正确预测了创建，但内容未必正确，所以暴力覆盖”）。服务端状态到达时 `GameTiming.ApplyingState` 为真，`OnDamage` 直接返回避免回放期间误取消（`:85` 附近）。伤害与“有效移动者变化”都会打断 `BreakOnDamage`/`BreakOnMove` 的动作（`SharedDoAfterSystem.cs:82`、`:46` 的 `OnEffectiveMoverChanged`）；暂停时由 `EntityUnpausedEvent` 平移 `StartTime/CancelledTime`（`:68`）。

### 4.6 交互与空间查询

点击交互由输入绑定进入 `SharedInteractionSystem.HandleUseInteraction`（`Content.Shared/Interaction/SharedInteractionSystem.cs:326`）；其核心可达性判断 `InRangeUnobstructed`（`:659` 起到 `:992` 多个重载）先用 `EntityLookupSystem.GetEntitiesInRange`（`:888`）与碰撞射线检查遮挡，距离常量 `InteractionRange = 1.5f`、`MaxRaycastRange = 100f`（`:91` 到 `:93`）。`InteractUsing`（`:1040`）构造 `InteractUsingEvent(user, used, target, clickLocation)`（`:1067`）并抛给目标实体，物品与服务端/共享的交互系统各自订阅该事件——**“用 A 对 B 做什么”被建模为一次定向事件，而不是 if-else 类型判断**。空间查询基础设施是 `EntityLookupSystem`（`RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:73`）：它维护物理宽相位 `DynamicTree`（静态树/动态树/无碰撞 Sundry 树，见 `:237`、`:328`）与 `LookupFlags`（`:23`，可按 dynamic/static/sundries/contained/sensors 过滤），把空间查询与物理 broadphase 复用同一套树，避免每系统各建索引。

## 5. 宏观系统

SS14 的“宏观”不是国家/文明演化，而是**站点级跨领域规则**：电网、气体、化学、身体/医疗、建造、游戏回合与随机事件。它们的共同模式是：**用少量“宏观状态持有者”收拢跨实体关系，再用事件把它广播给关心者**。

### 5.1 身体、器官与医疗：容器嵌套 + 事件中继 + 状态阈值

- **身体不是一个大组件，而是“容器 + 关系”**。`BodyComponent`（`Content.Shared/Body/BodyComponent.cs`）内部不是一个包含所有器官字段的类，而是由 `BodySystem`（`Content.Shared/Body/BodySystem.cs:18`）在 `ComponentInit` 时用容器系统建立名为 `BodyComponent.ContainerID` 的容器（`:36` 附近）；器官是独立实体，插入容器时 `OnBodyEntInserted`（`:52`）依次抛出 `OrganInsertedIntoEvent`、`OrganGotInsertedEvent` 并在器官组件上记 `organ.Body = ent`（`:66` 附近）；取出时对称抛出 `OrganRemovedFromEvent`、`OrganGotRemovedEvent`（`:73`）。`EnumerateOrgans<T>`（`:106`）按组件类型过滤器官。这样“器官被切断/植入/腐烂/更换”都自然落在容器与实体的增删上，不需要给身体结构写特例。
- **事件中继（Relay）**。呼吸系统 `RespiratorSystem`（`Content.Server/Body/Systems/RespiratorSystem.cs:31`）在初始化时订阅 `BodyComponent` 上的 `InhaledGasEvent`、`ExhaledGasEvent`、`CanMetabolizeGasEvent`、`SuffocationEvent`、`StopSuffocatingEvent`，处理器直接绑到 `_body.RelayEvent`（`:56` 到 `:61`）；事件到达 `BodyComponent` 后被转发为 `BodyRelayedEvent<T>` 抛给各器官（同时带原事件），于是 `LungComponent` 只需订阅 `BodyRelayedEvent<InhaledGasEvent>`（`:63`）。`RespiratorSystem` 还声明 `UpdatesAfter(typeof(MetabolizerSystem))`（`:52`），保证先代谢旧试剂再吸入新气体，体现了系统顺序声明在生理链路里的实际用途。
- **代谢与化学**。`MetabolizerSystem`（`Content.Shared/Metabolism/MetabolizerSystem.cs:25`）按 `MetabolizerComponent` 的器官/阶段原型（`MetabolismStagePrototype`，如 `Respiration`、`Bloodstream`）每 `AdjustedUpdateInterval` 执行一次：对每个溶液取可代谢试剂，每轮最多处理 `MaxReagentsProcessable` 个试剂（`:157`），按试剂原型 `metabolisms` 里对应阶段的效果列表调用 `SharedEntityEffectsSystem.ApplyEffect`（`:261` 到 `:268`）。`ReagentPrototype` 的 YAML 见 `Resources/Prototypes/Reagents/medicine.yml:1` 起（如 `Dylovene` 的 `HealthChange`、`Jitter`、`Vomit` 等效果各自可带 `conditions`）。
- **数据驱动的效果与条件**。`SharedEntityEffectsSystem`（`Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:16`）提供 `TryApplyEffect`（`:113`）：先检查 `MinScale` 与 `Probability`（用 `SharedRandomExtensions.PredictedProb` 以实体网络 ID 与 tick 作为预测随机种子，见 `:127` 附近注释“TODO 待真正的随机预测”），再调用效果对象；`EntityCondition` 条件（`Content.Shared/EntityConditions/`：`ReagentCondition`、`Temperature`、`Tags`、`Body` 等）作为可组合原型实现“只有试剂浓度>20 才呕吐”等规则。**化学与医疗因此几乎没有为每个试剂写 C# 类，而是“试剂原型 + 效果组件 + 条件组件”的组合**。
- **伤害事件管线**。所有伤害都经由 `DamageableSystem.ChangeDamage`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:120`）：
  1. 解析 `DamageableComponent`（`Content.Shared/Damage/Components/DamageableComponent.cs:23`：`DamageSpecifier Damage`（`:44`）、按组汇总 `DamagePerGroup`（`:55`）、`TotalDamage`（`:62`）、`DamageModifierSetId`）；
  2. 抛 `BeforeDamageChangedEvent`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:137` 到 `:138`），任何系统（如 `SharedGodmodeSystem`、护甲）可 `Cancelled=true`；
  3. 若未忽略抗性，应用 `DamageSpecifier.ApplyModifierSet(damage, modifierSet)`（`:147`）并抛 `DamageModifyEvent`（`:158` 附近，一种 `IInventoryRelayEvent`，会沿穿戴槽位中继给护甲）；
  4. 应用全局调试修正系数后抛 `DamageDealtEvent`（`:162` 到 `:163`）；
  5. `DamageableSystem.Events.cs:219` 的 `OnDamageDealt` 订阅读取 `InjurableComponent` 上的事件，把伤害按 `SupportsType(DamageContainer, type)` 过滤（`:227` 附近）、对每种类型取 `Max(0, old+value)` 写入 `DamageDict`，再调用 `OnEntityDamageChanged`（`DamageableSystem.cs:48`）：重算分组与总量、`Dirty(ent)`、更新外观数据、最后抛 `DamageChangedEvent`（`:85`，`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:307` 已标 `[Obsolete]`，注释说将被按伤害模型细分的事件取代）。
  6. 下游联动：`MobThresholdSystem` 订阅 `DamageChangedEvent`（`Content.Shared/Mobs/Systems/MobThresholdSystem.cs:410` 的 `OnDamaged`）→ `CheckThresholds`（`:336`）比较阈值字典 → 调用 `MobStateSystem` 切换 `MobState` 并抛 `MobStateChangedEvent`；`SlowOnDamageSystem`、`DamagePopupSystem`、`DamageExamineSystem`、`DoAfter` 各自订阅同一事件或 `DamageDealtEvent` 做减速、飘字、检查描述与打断动作。**“造成伤害”和“伤害意味着什么”被事件彻底切开**：近战、子弹、爆炸、辐射、试剂只调用 `ChangeDamage`，不必知道血量阈值或 UI。
  7. 网络同步：`DamageableGetState`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:189`）在服务器侧直接传引用、客户端侧克隆（`_netMan.IsServer ? ent.Comp.Damage : ent.Comp.Damage.Clone()`），`DamageableHandleState`（`:198`）把新状态与本地做差得到 `delta`，非空才覆盖并调用 `OnEntityDamageChanged(ent, delta)`，从而在客户端正确触发预测中断与表现更新。

### 5.2 化学溶液：按试剂索引的反应图与“修改即重算”

- `Solution`（`Content.Shared/Chemistry/Components/Solution.cs:17`）用 `List<ReagentQuantity> Contents`（`:22`）而非字典存试剂，注释说明“列表增删更快，只是 contains 检查稍慢”；`Volume`、`MaxVolume`（`:39`）、`Temperature`（`:59`，默认 293.15K）、`CanReact`、热容缓存 `_heatCapacity` 与 `_heatCapacityDirty`（`:80` 附近）——热容最多每 `HeatCapacityUpdateInterval = 15` 次修改重算一次（`:107` 的 `CheckRecalculateHeatCapacity`），用少量漂移换热循环里的省算。
- `SharedSolutionContainerSystem`（`Content.Shared/Chemistry/EntitySystems/SharedSolutionContainerSystem.cs:66`）以 `SolutionComponent` 实体为溶液容器（溶液本身是独立实体，可被装进物品/器官）；所有修改最终调用 `UpdateChemicals`（`:403`）：若 `CanReact` 先 `ChemicalReactionSystem.FullyReactSolution`（`Content.Shared/Chemistry/Reaction/ChemicalReactionSystem.cs:273`），再处理溢出（`SolutionOverflowEvent`）、向溶液持有者抛 `SolutionChangedEvent`、`Dirty(solution)`，非状态应用期再更新外观。
- `ChemicalReactionSystem` 初始化时从原型构建两张冻结字典：`_reactionsSingle` 按单个反应物索引、`_reactions` 按反应物对索引（`ChemicalReactionSystem.cs:38`、`:43`，`:67`/`:78` 转 `FrozenDictionary`），使“混合 10 种液体”的反应查找代价与反应总数无关；`CanReact`（`:98`）检查反应物、温度区间（`minTemp`/`maxTemp`）、混合器类别（`requiredMixerCategories`，见 `Resources/Prototypes/Recipes/Reactions/cleaning.yml:16` 的 `Stir`）。反应原型是纯 YAML：`Resources/Prototypes/Recipes/Reactions/` 下 `biological.yml`、`medicine.yml`、`cleaning.yml` 等（示例 `Resources/Prototypes/Recipes/Reactions/cleaning.yml:1` 的 `Bleach`：`TableSalt 2 + SpaceCleaner 2 + SodiumHydroxide 1 → Bleach 5`）。
- 试剂对实体发生作用走 `ReactiveSystem`（`Content.Shared/Chemistry/ReactiveSystem.cs:10`）的 `DoEntityReaction`（`:14`）：遍历溶液内容抛 `ReactionEntityEvent`（`:31`、`:43`），带 `ReactionMethod`（`Touch/Injection/Ingestion`）；`SharedEntityEffectsSystem.OnReactive`（`SharedEntityEffectsSystem.cs:25` 起）根据 `ReactiveComponent` 的 `ReactiveGroups`/`Reactions` 匹配后批量 `ApplyEffects`。这使“把酸泼到门上”“把药注射进人”等交互只需调用一次事件，不用药剂系统知道门和人类的内部结构。

### 5.3 建造图：以原型描述的有向状态图

`ConstructionGraphPrototype`（`Content.Shared/Construction/Prototypes/ConstructionGraphPrototype.cs:8`）把“从材料到成品”的中间步骤建模为节点（`ConstructionGraphNode`，含名称、实体原型、动作步骤、条件）与边（`ConstructionGraphEdge`，含 `Steps`、`Conditions`）；反序列化钩子 `AfterDeserialization` 校验起点与节点名（`:34` 到 `:52`），并惰性缓存任意起终点的路径：`Path`（`:75`）用 BFS 预计算每个起点的前驱表 `Dictionary<ConstructionGraphNode, ConstructionGraphNode?>`，找到后反向回溯并把结果存入 `_paths`。节点上的动作（`IGraphAction`）与条件（`IGraphCondition`）同样是可序列化组件（如 `AnchorableSystem`、`TileNotBlocked`、`AgainstWall`），由 `ConstructionSystem` 的多个分部处理客户端与服务端交互。**“新建筑/新物品”于是主要变成 YAML 建造图 + 实体原型的数据编写**。

### 5.4 回合与站点事件：规则即实体

- 回合状态机在 `ServerGameTicker` 中：`RunLevel = GameRunLevel.InRound`（`Content.Server/GameTicking/ServerGameTicker.RoundFlow.cs:398`）、`PostRound`（`:451`）、`PreRoundLobby`（`:630`），`UpdateRoundFlow`（`:729`）处理自动重启计时。游戏模式/规则（`Content.Server/GameTicking/Rules/` 下 20 余个 `*RuleSystem`，如 `DynamicRuleSystem`、`SecretRuleSystem`、`ServerTraitorRuleSystem`）以实体组件形式挂载并在回合中运行，可被运行时加入或移除——同一套“规则实体”机制也用于随机站点事件。
- 站点事件调度 `EventManagerSystem`（`Content.Server/StationEvents/EventManagerSystem.cs:18`）：初始化时从所有带 `StationEventComponent` 的实体原型构建 `AllEventCache`，原型重载时刷新；`ListLimitedEvents` 按玩家人数（`:113` 起）与时间过滤并计算 `playerCount` 因子，把各事件权重与概率相乘后归一化；`FindEvent` 用 `_random.NextDouble(0, events.Weight)`（`:221`）轮盘赌选一个；`MaxOccurrences`（`:327`）与冷却等限制在候选列表阶段剔除。事件本体是 `Content.Server/StationEvents/Events/` 下的 `*Rule`（如 `GasLeakRule`、`PowerGridCheckRule`、`MeteorSwarmSystem`），复用规则实体与实体表（`EntityTableSystem`）生成内容。
- 爆炸系统（`Content.Server/Explosion/EntitySystems/ExplosionSystem.cs:36`）是宏观耦合的典型：先 PvsOverride 让视觉/爆炸对附近玩家可见，逐 tick 推进瓦片洪泛（`ExplosionGridTileFlood`/`ExplosionSpaceTileFlood`），对受影响实体调用 `_damageableSystem.ChangeDamage((entity, damageable), damage)`（`ExplosionSystem.Processing.cs:460`），并可在处理期间暂停 `NodeGroupSystem` 与寻路更新（`SleepNodeSys`）以免刚被炸毁的图结构被反复重建——这是“**大范围破坏期间临时关闭派生系统重建，结束后统一收敛**”的批处理思路。

## 6. 关键数据模型与数据结构

### 6.1 表 1：Archetype 与组件/事件索引（引擎核心）

| 结构/字段 | 类型 | 语义 | 布局/容器选择 |
|---|---|---|---|
| `Archetype.Mask` | `ulong[]` | 以 `CompIdx.Value` 为位的组件集合 | 位图，按需增长；配合 `ArchetypeMaskComparer` 做字典键（`Archetype.cs:16`、`:79`） |
| `Archetype.Components` | `CompIdx[]` | 原型内组件按索引升序 | 从 Mask 用 `BitOperations.TrailingZeroCount` 一次展开（`Archetype.cs:21`、`:37` 起） |
| `Archetype.AddEdges/RemoveEdges` | `Dictionary<int,int>` | 增删某组件后迁移到的原型号 | 缓存迁移避免重复查找 `_archetypeLookup`（`Archetype.cs:26`） |
| `EntityManager._entArchetypes` | `JaggedArray<int>` | 实体 ID → 原型号 | 分桶锯齿数组，按 ID 直接寻址；桶 256（`EntityManager.Archetypes.cs:15`） |
| `EntityEventBus._compEventHandlersById` | `DirectedEventHandler?[]?[]` | 事件 ID → 组件索引 → 处理器 | 惰性构建的二级数组（`EntityEventBus.Directed.cs:109`） |
| `EventData.Archetypes` | `ArchetypeEventEntry[]` | 原型 → 有序事件项 | 按原型分发表下标稀疏存储，首次分发时构建（`EntityEventBus.Directed.cs:533`） |
| `ArchetypeEventEntry` | `readonly record struct(CompIdx Component, int DenseIndex, DirectedRegistration Registration)` | 一次分发所需的组件与处理器 | 值类型数组；`DenseIndex` 让密集存储组件走直接寻址（`EntityEventBus.Directed.cs:501`） |
| `EntityManager._entTraitArray` | `Dictionary<EntityUid, IComponent>[]` | 组件索引 → 组件集合 | 每组件类型一个字典；仅 MetaData/Transform 走 `SparseJaggedArray<IComponent>`（`EntityManager.Components.cs:46`、`:109`） |

### 6.2 表 2：TileAtmosphere 与 GasMixture（大气模拟）

| 字段 | 类型 | 语义 | 备注/锚点 |
|---|---|---|---|
| `TileAtmosphere.Air` | `GasMixture?` | 当前瓦片空气；null 表示完全气密封闭 | `Content.Shared/Atmos/TileAtmosphere.cs:146` |
| `TileAtmosphere.AirArchived` | `GasMixture?` | 本周期归档副本，LINDA 计算基准，保证结果与处理顺序无关 | `TileAtmosphere.cs:154`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117` 的 `Archive` 每次 `new GasMixture`，是 1/5 耗时热点 |
| `TileAtmosphere.AdjacentTiles` / `AdjacentBits` | `TileAtmosphere?[4]` / `AtmosDirection`(flags) | 四向邻格与“可流通方向”位 | `TileAtmosphere.cs` 中段；缓存气密查询结果 |
| `TileAtmosphere.ExcitedGroup` | `ExcitedGroup?` | 所属兴奋组 | `TileAtmosphere.cs:138`；`ExcitedGroup` 以 `List<TileAtmosphere>` 起步容量 100（`ExcitedGroup.cs:26`） |
| `TileAtmosphere.MonstermosInfo` | `MonstermosInfo` 结构 | 每周期 BFS 标记（`LastCycle`、`LastQueueCycle`、`MoleDelta`） | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:38` 起 |
| `TileAtmosphere.Hotspot` | `Hotspot` 结构 | 火焰状态：`Valid/SkippedFirstProcess/Bypassing/Temperature/Volume/State` | `Content.Shared/Atmos/Hotspot.cs:8` |
| `TileAtmosphere.ThermalConductivity` / `HeatCapacity` / `Temperature` | `float` | 超导用瓦片物性；`Temperature` 不是气体温度 | `TileAtmosphere.cs` 中段 |
| `GasMixture.Moles` | `float[AdjustedNumberOfGases]` | 各气体摩尔数 | `Content.Shared/Atmos/GasMixture.cs:25`；`GasArraySerializer` 自定义 YAML 序列化 |
| `GasMixture.Volume` / `Temperature` / `Immutable` | `float` / `float`(钳制) / `bool` | 体积（升）、温度（K）、不可变（太空/地图默认大气） | `GasMixture.cs:73`（Volume）、`:31`（Temperature）、`:34`（Immutable） |
| `GridAtmosphereComponent` 的集合 | `Dictionary<Vector2i, TileAtmosphere> Tiles`、`HashSet<TileAtmosphere> ActiveTiles`、`Queue<TileAtmosphere> CurrentRunTiles` 等 | 瓦片表、活跃集合、跨帧续跑队列 | `AtmosphereSystem.Processing.cs:265` 起的 `QueueRunTiles`；`GridAtmosphereComponent` 另有 `ExcitedGroups`、`HotspotTiles`、`InvalidatedCoords` |

### 6.3 表 3：伤害与化学数据模型

| 结构/字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `DamageSpecifier.DamageDict` | `Dictionary<ProtoId<DamageTypePrototype>, FixedPoint2>` | 伤害类型 → 伤害量 | `Content.Shared/Damage/DamageSpecifier.cs:30`；定点数 `FixedPoint2`（`Shift=2`，即 0.01 精度，`Content.Shared/FixedPoint/FixedPoint2.cs:16`） |
| `DamageableComponent.Damage` | `DamageSpecifier` | 当前伤害（带 `[DataField]` 可被 YAML 初始化） | `DamageableComponent.cs:44` |
| `DamageableComponent.DamagePerGroup` | `Dictionary<ProtoId<DamageGroupPrototype>, FixedPoint2>` | 按组缓存汇总 | `DamageableComponent.cs:55` |
| `DamageableComponent.TotalDamage` | `FixedPoint2` | 总伤害缓存 | `DamageableComponent.cs:62` |
| `DamageableComponentState` | `ComponentState` | 网络状态：`Damage`、`ModifierSetId`、`Displacement` | `DamageableComponent.cs:77` |
| `Solution.Contents` | `List<ReagentQuantity>` | 试剂条目列表 | `Content.Shared/Chemistry/Components/Solution.cs:22`（选 List 而非字典的理由见 `:19` 到 `:21` 注释） |
| `Solution.Volume/MaxVolume/Temperature/CanReact` | `FixedPoint2`/`FixedPoint2`/`float`/`bool` | 当前体积、容量、温度（293.15K 默认）、是否允许反应 | `Solution.cs:26` 到 `:59` |
| `Solution._heatCapacity` / `_heatCapacityDirty` / `_heatCapacityUpdateCounter` | `float`/`bool`/`int` | 热容缓存与脏标记，每 15 次修改强制重算 | `Solution.cs:80` 附近、`:107` |
| `PowerState.NodeId` | `readonly struct(Index, Generation)` | 世代索引 ID（64 位组合键） | `Content.Server/Power/Pow3r/PowerState.cs:26`、`:30` |
| `PowerState` 的四个存储 | `GenIdStorage<Supply/Network/Load/Battery>` | O(1) 的世代数组槽位存储 | `PowerState.cs:20` 到 `:23`、`:84` 到 `:130` 注释 |

### 6.4 容器与内存布局的选型规律

通读这些核心类型，可以归纳出五条一致的选型规律：

1. **热路径用数组/位图，冷路径用字典。** 组件掩码、事件分发表、物理约束、大气 BFS 缓冲全部预分配数组；原型查找、组件名映射等启动期数据用 `FrozenDictionary`（`ComponentFactory.cs` 的 `_names`/`_types`、`ChemicalReactionSystem.cs:67`）。
2. **实体 ID 是稠密整数，就按 ID 建锯齿数组。** `EntityUid.Id` 从 1 递增，`JaggedArray<T>`/`SparseJaggedArray<T>`（Arch.LowLevel）在 O(1) 下标访问与稀疏桶之间折中（`EntityManager.Archetypes.cs:20`、`EntityManager.Components.cs:125`）。
3. **世代索引代替指针/裸 ID。** `PowerState.NodeId` 与 `NetEntity`、`NetComponents` 都带 generation 或在删除时清理映射，避免释放后重用导致的悬空引用。
4. **结构体 + `ref` 传递热事件，类承载大对象。** 事件多为 `[ByRefEvent] readonly record struct`；组件、原型、Solution、GasMixture 是类（引用语义方便 `Dirty`/状态同步）。
5. **零分配循环用池与复用。** `ArrayPool<T>`（大气 DeltaPressure、寻路结果）、`ObjectPool<List<...>>`（物理岛屿 `MaxIslands=256`，`SharedPhysicsSystem.Island.cs:127`、`:129`）、系统内预分配数组（Monstermos 的 7 个定长数组 `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:21` 到 `:27`）、`Stopwatch` 复用（`AtmosphereSystem.Processing.cs:26`、`ExplosionSystem.Processing.cs:26`）。
