# 14-space-station-14 精华提炼卡（ESSENCE）

> 每条只写该项目真正独特、值得抄或值得警惕的机制。锚点路径相对 `repos/14-space-station-14`。

### 精华 1：定向事件分发表——按“组件组合（原型）”缓存处理器序列

- **机制**：订阅以 `(CompIdx, EventIdx)` 注册；事件首次在某个原型的实体上触发时，把该原型下订阅该事件的组件处理器按序号固化为 `ArchetypeEventEntry[]` 缓存；触发时只遍历该数组并逐个按组件取实例（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；`RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9`、`:16`）。取消订阅/重复订阅在启动锁前检查，重复即抛错（`:430`）。
- **设计洞察**：事件系统的性能关键不在“有没有总线”，而在“查找接收者的方式”。把接收者判定从“运行时枚举实体组件”变为“按位掩码组合查一次表”，并用“循环中不持有组件引用、每次现取现查”保证处理器增删组件的安全，使得热路径既快又不会迭代失效。
- **可迁移模式**：`Archetype { ulong[] Mask; CompIdx[] Comps; }` + `EventTable[archetype] -> Entry[]`；事件为 `[ByRefEvent] readonly record struct`；同序号时定向先于广播归并遍历（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:583`）。
- **边界与代价**：需要稳定的组件类型 ID（静态泛型计数器，`CompIdx.cs:59`）；原型数量会随组件组合爆炸（SS14 用惰性 `DispatchIndex` 与稀疏数组缓解，`EntityManager.Archetypes.cs:42`）；顺序约束需拓扑校验，否则错误延迟到运行期。
- **对 WorldBox-like 的落点**：用于“物种×状态×区域×灾害”的交叉规则；比如 `OnFireEvent` 只唤醒带 `Flammable` 与 `OnFire` 组件的实体，避免每 tick 检查全图。

### 精华 2：五阶段组件生命周期 + 唯一 `MapInitEvent`

- **机制**：`LifeAddToEntity`（`ComponentAdd`）→`LifeInitialize`（`ComponentInit`）→`LifeStartup`（`ComponentStartup`）→`LifeShutdown`（`ComponentShutdown`）→`LifeRemoveFromEntity`（`ComponentRemove`），由 `EntityManager.LifeCycle.cs:16` 到 `:87` 严格推进；实体 `AllocEntity → LoadEntity → InitializeAndStartEntity → RunMapInit`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:1025`、`:1084`），在地图加载完成后统一抛一次 `MapInitEvent`。
- **设计洞察**：把“依赖其他组件/其他实体已就绪”的逻辑集中到 `MapInitEvent`，消灭构造/启动顺序竞态；资源分配（`ComponentInit`）与释放（`ComponentShutdown`）对称，ranging from 电网槽位（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:46` 到 `:66`）到身体容器（`Content.Shared/Body/BodySystem.cs:36`）。
- **可迁移模式**：组件生命周期枚举 + 事件化阶段；生成 API 只暴露 `Spawn`（内部三步走）；暂停/反暂停用 `EntityUnpausedEvent` 自动平移 `TimeSpan` 字段（`[AutoGenerateComponentPause]`，`RobustToolbox/Robust.Shared/Analyzers/ComponentPauseGeneratorAttributes.cs:20`）。
- **边界与代价**：`MapInitEvent` 只抛一次，动态生成的实体要显式决定是否触发；测试/调试可能需要在“地图未初始化”状态检查组件，引擎用 `doMapInit` 参数区分。
- **对 WorldBox-like 的落点**：世界生成出的新物种/建筑/文明在城市“落成”后再做一次 `MapInit`（例如统计邻居、绑定区域、注册到索引），避免创建过程中互相读取半成品。

### 精华 3：声明式顺序——系统拓扑 + 事件拓扑 + 启动期冲突检查

- **机制**：系统只声明 `UpdatesAfter/UpdatesBefore`，由 `EntitySystemManager.CalculateUpdateOrder`（`RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244`）做 `TopologicalSort.Sort`（`:283`），且只为真正重写 `Update`/`FrameUpdate` 的系统生成调用表；事件处理器只声明 `orderType + before/after`，由 `UpdateOrderSeq`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14`）按拓扑排序并校验“同一系统对同一事件的约束必须一致”。
- **设计洞察**：大型系统的顺序依赖不可避免，关键是把它变成可检查的数据。SS14 内容层只有约 30 处 `UpdatesBefore/After.Add`，绝大多数顺序是隐式正确的（事件驱动），显式声明的都是物理/经济上必须的先后（如 `PowerNetSystem` 在 `NodeGroupSystem` 之后，`Content.Server/Power/EntitySystems/PowerNetSystem.cs:43`；`RespiratorSystem` 在 `MetabolizerSystem` 之后，`Content.Server/Body/Systems/RespiratorSystem.cs:52`）。
- **可迁移模式**：`class System { List<Type> After, Before; }` → 启动时拓扑排序并缓存为委托数组/系统数组；每系统计时用直方图（`EntitySystemManager.cs:52`、`:333`）。
- **边界与代价**：循环依赖直接报错；事件级顺序只在注册时校验一次，动态订阅/原型热重载时要重算（`LockSubscriptions` 后不允许变更，`EntityEventBus.Directed.cs:395`）。
- **对 WorldBox-like 的落点**：气候→植被→人口→经济→战争 的合法顺序必须显式声明，若出现环说明模型需要拆分或引入“下一 tick 生效”的队列事件（`QueueLocalEvent`，`EntitySystem.cs:156`）。

### 精华 4：脏标记 + 快照回滚的预测模型

- **机制**：任何组件修改调用 `Dirty(uid, comp)`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441`）更新 `LastModifiedTick` 并触发 `EntityDirtied`；客户端在服务器状态到达前重放未确认输入，收到状态后 `ResetPredictedEntities`（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704`）只回滚“被预测修改过的组件”（按 tick 比较），删除 `PredictedSpawnComponent` 预测生成实体并补回预测删除的组件；状态回填通过 `ComponentHandleState` 完成（如 `Content.Shared/Damage/Systems/DamageableSystem.Events.cs:198`）。
- **设计洞察**：不记录输入历史、不做全局快照，只利用“上一份服务器状态 + 脏标记”即可回滚，内存与复杂度与“本 tick 被改动的组件数”成正比；代价是所有可预测状态必须可序列化、`HandleState` 必须幂等。
- **可迁移模式**：`Dirty(uid, comp)`；组件 tick 字段 `CreationTick/LastModifiedTick`（`Component.cs:90`、`:99`）；`ComponentGetState/ComponentHandleState`；状态对象（`ComponentState`）按 `[AutoGenerateComponentState]` 自动生成。
- **边界与代价**：物理碰撞的误判不可避免（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:277` 到 `:296` 的长注释）；PVS 外被弄脏的组件需特殊延迟同步（`ClientGameStateManager.cs:797` 到 `:804`）。
- **对 WorldBox-like 的落点**：单机同样可用“脏标记 + 状态快照”实现存档增量、时间倒流、LOD 区域冻结/恢复以及“回放 + 改变一个变量”的因果调试。

### 精华 5：领域级时间片状态机——大气算法的工程外壳

- **机制**：`AtmosphereSystem` 以 `atmos.tickrate=15`（`Content.Shared/CCVar/CCVars.Atmos.cs:129`）为慢频、`atmos.max_process_time=3f`（`:123`）为每帧预算；`UpdateProcessing`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`）跨帧维护每个网格的 `State` 状态机（`Revalidate → TileEqualize → ActiveTiles → ExcitedGroups → HighPressureDelta → DeltaPressure → Hotspots → Superconductivity → PipeNet → AtmosDevices`，`:700` 到 `:812`），每处理 30 瓦片检查一次 `Stopwatch`（`LagCheckIterations=30`，`:24`），超时即 `ProcessingPaused=true` 保存队列与下标，下帧续跑；整个系统的顺序约束只有 `UpdatesAfter(NodeGroupSystem)`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:60`）。
- **设计洞察**：把“算法正确性”与“时间预算”解耦——算法可以按固定阶段顺序写，外壳负责在任何一步暂停/续跑，且暂停状态在网格实体上（可随存档保存思路）。
- **可迁移模式**：`while (Stopwatch < budget)` + 每个阶段先 `QueueRun*` 再出队；`ProcessingPaused` 标志保证续跑不丢进度；每阶段用 `AtmosTime` 计时器而不是每帧执行。
- **边界与代价**：状态多、代码分散为 17 个 partial 文件；暂停时对象引用（队列、指针）不能跨存档；单网格超大时仍可能单帧处理不完（靠 `Return` 让出）。
- **对 WorldBox-like 的落点**：生态传播（森林/草原/沼泽转换）、气候场、瘟疫扩散、文明边界演化都可以套同一模板：慢频、状态机、预算、跨帧游标、每步可续跑。

### 精华 6：顺序无关归档 + 兴奋组聚合 + 硬上限 BFS

- **机制**：LINDA 在处理邻居前把空气归档到 `AirArchived`（`Content.Shared/Atmos/TileAtmosphere.cs:154`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117`），因此同周期内瓦片处理顺序不影响结果；`ExcitedGroup` 把互相交换的小群瓦片聚合，等交换量低于阈值后一次性均衡并解散（`Content.Shared/Atmos/ExcitedGroup.cs:4` 到 `:13`）；Monstermos 区域均衡用预分配的固定长度数组做 BFS，队列 200、硬上限 2000（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:21` 到 `:29`；`Content.Shared/Atmos/Atmospherics.cs:216`、`:221`）。
- **设计洞察**：元胞模拟的两大坑——迭代顺序依赖与活跃区无限扩张——分别用快照归档和分组/上限解决。代价是归档拷贝昂贵（作者自述占 LINDA 1/5 耗时，`AtmosphereSystem.LINDA.cs:121`），属于“先正确、后优化”的典型遗留。
- **可迁移模式**：双缓冲（当前/归档）；活跃集合 `ActiveTiles` + `HashSet` 去重；BFS 数组预分配并设硬上限；温度/压力差阈值 `MinimumAirToSuspend` 控制“何时停止传播”。
- **边界与代价**：归档=`new GasMixture` 的分配是已知热点；`MonstermosEqualization` 与 `ExcitedGroups` 都由 cvar 开关（`CCVars.Atmos.cs:43`、`:108`）并有默认值取舍。
- **对 WorldBox-like 的落点**：水火/温度/污染传播用“双缓冲 + 活跃格集合 + 阈值停止 + 上限”；若要确定性回放，必须有归档/双缓冲，不能就地顺序修改。

### 精华 7：并行只做“无共享写”的纯计算，并用 ArrayPool + SIMD 喂饱它

- **机制**：DeltaPressure 把实体分 10 个一批、每轮 1000 个交给 `_parallel.ProcessNow`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:472` 到 `:505`），批任务用 `ArrayPool<T>` 租借连续数组并用 `Span` 收集邻格压力，再 `TensorPrimitives` SIMD 比较成对方向（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.DeltaPressure.cs:46` 起），非法实体只入 `ConcurrentQueue` 延后移除（`:28`）；电力求解按网络高度分层并行（`Content.Server/Power/Pow3r/BatteryRampPegSolver.cs:37` 到 `:70`）；寻路每 tick 256 请求、3ms 预算、`Parallel.For`（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71`、`:78`、`:118`）。
- **设计洞察**：作者只并行“逐实体独立、输出可延后合并”的段；所有并行都有批次上限与时间上限，且共享结构（队列、列表）不在并行区修改。`JobQueue` 注释也记录了寻路队列多线程化失败的历史（`RobustToolbox/Robust.Shared/CPUJob/JobQueues/Queues/JobQueue.cs:49` 到 `:51`）。
- **可迁移模式**：`IParallelJob` + 批次大小 cvar + `ArrayPool`/`Span` + 结果入队后单线程应用；`ConcurrentQueue` 收集待删项。
- **边界与代价**：线程池开销在任务太小时反而更慢；作者在 `BatteryRampPegSolver.cs:55` 到 `:60` 承认不确定分层 `Parallel.ForEach` 的收益比，留了 TODO。
- **对 WorldBox-like 的落点**：区域级气候/人口/生态可并行，但必须保证“区域间不写同一格”；全局外交/市场/事件系统保持单线程事件队列。

### 精华 8：事件驱动拓扑维护 + 每 tick 数值求解 + 世代索引

- **机制**：电网把“连通性”与“数值求解”拆开：节点组变化由 `NodeGroupSystem` 队列重建（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:22`、`:99`、`:118`），电网对象由 `PowerNetSystem` 在组件生命周期事件里分配/归还求解器槽位并在 `Update` 中只处理重连队列 + `NetworkBatteryPreSync` → `_solver.Tick` → `NetworkBatteryPostSync` → 值变化才 `Dirty`/抛事件（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:46` 到 `:66`、`:276` 到 `:305`）；求解器状态 `PowerState` 用 `GenIdStorage<T>` + `NodeId(Index, Generation)` 世代数组实现 O(1) 槽位访问与悬空检测（`Content.Server/Power/Pow3r/PowerState.cs:20` 到 `:26`、`:84` 到 `:130`）。
- **设计洞察**：图结构变化是低频的，数值演化是高频的；把两者分频，每次拓扑变化只改队列，每 tick 只做固定规模数值计算。世代索引则是“频繁创建/销毁节点”场景下避免 Dictionary 与野指针的廉价方案。
- **可迁移模式**：`HashSet<Net> 重连队列`；`PreSync/PostSync` 事件同步组件与求解器；`GenIdStorage<T>` 数组+空闲链表+世代。
- **边界与代价**：每 tick 遍历全部用电组件比较值的 TODO（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:292`）；单 bool `PauseUpdating`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56`）并发风险。
- **对 WorldBox-like 的落点**：贸易路线/道路/补给网/文明从属关系都适合“拓扑变化才重建 + 每 tick 数值流”；村民/城市 ID 用世代索引防“已灭亡文明仍被引用”。

### 精华 9：数据驱动化学——按反应物索引 + 试剂效果/条件组合

- **机制**：`Solution` 用 `List<ReagentQuantity>` 存内容（`:19` 到 `:22` 注释说明增删更快），`SharedSolutionContainerSystem.UpdateChemicals`（`Content.Shared/Chemistry/EntitySystems/SharedSolutionContainerSystem.cs:403`）在每次修改后触发反应、溢出处理、抛 `SolutionChangedEvent` 并 `Dirty`；`ChemicalReactionSystem` 初始化时把全部反应按单/双反应物索引为两张 `FrozenDictionary`（`Content.Shared/Chemistry/Reaction/ChemicalReactionSystem.cs:38`、`:43`、`:67`、`:78`），`FullyReactSolution`（`:273`）只查找与当前试剂相关的反应；试剂的作用写在 YAML 的 `metabolisms.<stage>.effects`（`Resources/Prototypes/Reagents/medicine.yml:1`），效果与条件在 `SharedEntityEffectsSystem.TryApplyEffect`（`Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113`）和 `EntityConditions` 中按原型组合。
- **设计洞察**：“所有东西都反应”如果写成 `foreach reagent × foreach rule` 会 O(N×M)；按反应物建索引让混合液体的反应判断接近 O(试剂种数)。效果/条件组件化让内容贡献者用 YAML 拼规则，不需要为每种药剂写类。
- **可迁移模式**：`ReactionPrototype { reactants, products, minTemp, mixer }`；`ReagentPrototype { effects[] }`；索引 `FrozenDictionary<Reagent, List<Reaction>>`；修改即重算入口统一为 `UpdateChemicals`。
- **边界与代价**：`UpdateChemicals` 的注释说“90% 的代码是保证每个修改点都调用它”；`Solution` 热容缓存有漂移；反应查找虽索引但每 tick 试剂代谢仍是按实体节流。
- **对 WorldBox-like 的落点**：元素/生态反应（如岩浆+水、火+森林、污染+水体、药草+疾病）可直接采用 `ReactionPrototype` + 组合效果 DSL，并确保“所有内容修改只经过一个 `OnSolutionChanged` 入口”。

### 精华 10：容器化身体 + 事件中继——器官是实体，不是字段

- **机制**：`BodyComponent` 只持有名为 `ContainerID` 的容器（`Content.Shared/Body/BodySystem.cs:36` 附近），器官实体被插入/取出时 `BodySystem` 抛 `OrganInsertedIntoEvent/OrganGotInsertedEvent` 等并维护 `organ.Body`（`:52`、`:73`）；`RespiratorSystem` 用 `_body.RelayEvent` 把 `InhaledGasEvent` 等从身体转发给器官，`LungComponent` 只订阅 `BodyRelayedEvent<InhaledGasEvent>`（`Content.Server/Body/Systems/RespiratorSystem.cs:56` 到 `:66`）；`MetabolizerSystem` 按 `MetabolizerComponent` 的阶段（`RespiratorSystem.cs:52` 的 `MetabolismStagePrototype`）执行 YAML 效果（`Content.Shared/Metabolism/MetabolizerSystem.cs:85`、`:157`、`:261` 到 `:268`）。
- **设计洞察**：生物体由“可拆卸、可替换、可掉落”的器官实体组成，使截肢、移植、器官腐烂、机械设备替代等扩展自然成为容器事件；事件中继把“对身体的输入”唯一路由到器官，避免每个器官自己去扫描环境。
- **可迁移模式**：容器 + `EntInsertedIntoContainerMessage`/`EntRemovedFromContainerMessage` 订阅；`BodyRelayedEvent<T>` 包装原事件并带 `Handled`；按固定间隔（`AdjustedUpdateInterval`）而非每 tick 代谢。
- **边界与代价**：器官多时查询/中继事件增多；`RespiratorSystem` 等多处用 `CurTime` 节流全量查询（长期看应改活跃集合）。
- **对 WorldBox-like 的落点**：可把“文明/军队/城市”建模为容器实体，把“模块”（饥荒、瘟疫、文化、军队类型）做成子实体挂载；对它们的输入（政令、灾害）用中继事件分发，而不是在主类里堆 if。

### 精华 11：伤害事件管线——四种事件把“造成”与“意味着”切开

- **机制**：`ChangeDamage`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:120`）依次抛 `BeforeDamageChangedEvent`（`:137` 到 `:138`，可取消）→ 抗性 `ApplyModifierSet`（`:147`）→ `DamageModifyEvent`（`:158` 附近，可中继给装备）→ `DamageDealtEvent`（`:162` 到 `:163`）；`OnDamageDealt`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:219`）按 `DamageContainer` 过滤后落账到 `DamageableComponent.Damage.DamageDict`，再 `OnEntityDamageChanged`（`Content.Shared/Damage/Systems/DamageableSystem.cs:48`）重算分组/总量、`Dirty`、更新外观并抛 `DamageChangedEvent`（`:85`）；`MobThresholdSystem` 订阅 `DamageChangedEvent`（`Content.Shared/Mobs/Systems/MobThresholdSystem.cs:410`）切换生死状态。
- **设计洞察**：伤害来源（武器/爆炸/试剂/辐射）与伤害含义（护甲、状态、死亡、表现、减速、打断 DoAfter）通过四个不同时机的事件分离：想在结算前拦截用 Before，想改数值用 Modify，想听最终数值用 Changed/Dealt。每个下游系统只订阅它关心的那一个。
- **可迁移模式**：`BeforeXxx/Cancel` → `ModifyXxx(可改数据)` → `XxxDealt(只读快照，带缓存 AnyPositive/Total)` → `XxxChanged(带 delta)`；全部 `[ByRefEvent]` 结构体；`ComponentGetState/HandleState` 在客户端复算 delta 以触发同样的下游逻辑（`DamageableSystem.Events.cs:189`、`:198`）。
- **边界与代价**：`DamageChangedEvent` 已 `[Obsolete]`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:307`），新事件模型正在替换旧事件，说明事件契约也会演化；`FixedPoint2` 定点数（`Content.Shared/FixedPoint/FixedPoint2.cs:16`）用于避免浮点同步差异。
- **对 WorldBox-like 的落点**：把“攻击/天灾/疾病/饥荒”统一成伤害或资源扣减管线；文明/城市/军队都挂 `Health` 类组件，由阈值系统触发“叛乱/崩溃/灭亡”，并有独立的“表现/日志/统计”订阅者。

### 精华 12：HTN = 可中断的异步规划作业 + 每 tick 限额执行 + 睡眠标记

- **机制**：`HTNPlanJob` 是 `Job<HTNPlan>`（`Content.Server/NPC/HTN/HTNPlanJob.cs:13`），以显式栈做带 `decompHistory` 回溯的深度优先分解（`:39` 到 `:205`），在循环边界 `await SuspendIfOutOfTime()`；`HTNSystem` 用 4ms 的 `JobQueue` 排队（`Content.Server/NPC/HTN/HTNSystem.cs:26`、`:180`），每 tick 只轮转最多 128 个活跃 NPC（`Content.Shared/CCVar/CCVars.NPC.cs:8`、`Content.Server/NPC/Systems/NPCSystem.cs:154`），冷却 `PlanCooldown=0.45s`（`Content.Server/NPC/HTN/HTNComponent.cs:33`）；NPC 是否运作由 `ActiveNPCComponent` 的有无表示（`Content.Server/NPC/Systems/NPCSystem.cs:100` 到 `:130`），玩家接管/死亡/初始化失败即睡眠。
- **设计洞察**：AI 的“想”（规划）与“做”（执行操作符）都被预算化：规划可挂起、执行每 tick 只推进活跃个体、失败可回滚。它不追求“每个单位永远有完整计划”，而追求“总耗时可控”。
- **可迁移模式**：`HTNPlanJob { Task root; NPCBlackboard blackboard; List<int>? branchTraversal; }`；分支选择保存在 `BranchTraversalRecord` 以便下次优先复用；原始任务的 `Operator.Plan` 可预先做寻路并把结果写入 `effects` 供运行时复用（`Content.Server/NPC/HTN/HTNSystem.cs:439` 附近）。
- **边界与代价**：单 NPC 规划成本不低（20ms/Job、4ms/tick 队列），HTN 计划不存档（`Content.Server/NPC/HTN/HTNComponent.cs:24` TODO），且对大规模人群不经济。
- **对 WorldBox-like 的落点**：只给“英雄/国王/将军/怪物”用 HTN 或类似规划；平民/士兵用效用评分或状态机 + 活跃集合 + 每 tick 配额（按重要性降序更新，类似 SS14 的 128 上限）。

### 精华 13：DoAfter——可预测、可取消、可暂停的“计时动作”原语

- **机制**：`DoAfterComponent` 存 `Dictionary<ushort, DoAfter>`（`Content.Shared/DoAfter/DoAfterComponent.cs:22`），`ActiveDoAfterComponent` 标记活跃实体；`SharedDoAfterSystem.Update` 只枚举活跃标记，复用 `DoAfter[]` 数组逐个判定到期/取消/完成（`Content.Shared/DoAfter/SharedDoAfterSystem.Update.cs:25`、`:86` 到 `:140`），完成时抛用户指定事件（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:105`）；取消条件覆盖移动者变化、伤害阈值（`:46` 附近、`:82` 到 `:100`）、缺手/缺物品；暂停时 `EntityUnpausedEvent` 平移 `StartTime`（`:68` 附近）；客户端状态整字典覆盖（`OnDoAfterHandleState`，`:157` 附近）并在 `GameTiming.ApplyingState` 时避免误取消。
- **设计洞察**：把“需要时间的动作”做成框架级原语，所有交互只需声明延迟、目标事件与取消条件，天然获得预测、暂停、伤害打断、移动打断与状态同步。
- **可迁移模式**：`DoAfterArgs { Delay; BreakOnMove; BreakOnDamage; DamageThreshold; NeedHand; Event; Target; Used; User; EventTarget; Broadcast; }`；完成/取消后保留 `ExcessTime=0.5s` 供表现；异常容错时批量取消并释放 `TaskCompletionSource`（`SharedDoAfterSystem.Update.cs:37` 到 `:80`）。
- **边界与代价**：整字典网络同步较重；DEBUG 测试特判（`DoAfterComponent.cs:35` 到 `:50`）说明状态对象在测试中需深拷贝。
- **对 WorldBox-like 的落点**：神迹释放、建筑建造、科技研究、外交谈判、疾病潜伏、法术吟唱都可以统一为“计时动作 + 取消条件 + 完成事件”，使“被打断”成为默认能力。

### 精华 14：数据驱动原型 + 生成计划缓存 + 地图差异压缩

- **机制**：`EntityPrototype` 用 `Parents`/`Abstract` 多根继承与 `ComponentRegistry`（`RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:145`、`:157`、`:484`）；`GetLoadPlan` 缓存 `EntitySpawnPlan`，`LoadEntityFromPlan` 按预编译的组件数组与生成序列化数据直接装配（`:255`、`:320`、`:370`）；地图 YAML 保存时 `PrototypeCache` 缓存原型默认值，只写与原型不同的字段（`RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:102`、`:686`），格式版本 `MapFormatVersion=7`（`:43`）；`Resources/migration.yml` 负责旧原型 ID 到新 ID/删除的迁移。
- **设计洞察**：“原型 = 实体数据的默认值”这一设计同时服务三件事：内容编写（子原型只写差异）、批量生成性能（预编译计划）、存档压缩与兼容（省略默认字段 + ID 迁移表）。原型不是类，而是可继承的数据模板。
- **可迁移模式**：`Prototype { id, parents[], abstract, components: Dictionary<name, data> }`；加载时合并父原型并生成 `SpawnPlan`；`ProtoId<T>` 强类型引用在编译期防拼写错误（YAML Linter 校验静态字段引用，`Content.YAMLLinter/Program.cs:81` 到 `:104`）。
- **边界与代价**：继承链过长会导致“某个字段到底从哪来”难查；热重载要求所有缓存订阅 `PrototypesReloadedEventArgs`（如 `Content.Shared/Damage/Systems/DamageableSystem.Events.cs:138` 到 `:160`）。
- **对 WorldBox-like 的落点**：元素/物种/建筑/地形/科技/灾害全部做 YAML 原型；存档只存与原型不同的实例字段，世界生成时用“原型 + 种子”生成；为元素/物种 ID 建迁移表。

### 精华 15：把约定变成机器门禁——分析器 + 源码生成 + YAML Linter + 集成测试

- **机制**：`Robust.Analyzers` 强制 `[ByRefEvent]` 按引用（`RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17`）、系统命名前缀（`RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:15` 到 `:23`）、`[Access]` 字段权限（`RobustToolbox/Robust.Shared/Analyzers/AccessAttribute.cs:53`）等；生成器自动产出 `AutoSubscriptions()`（`RobustToolbox/Robust.Shared.EntitySystemSubscriptionsGenerator/EntitySystemSubscriptionGenerator.cs:15` 起）、网络状态（`RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs:15`）与暂停时间平移（`RobustToolbox/Robust.Serialization.Generator/ComponentPauseGenerator.cs:20` 起）；`Content.YAMLLinter` 起真实 server/client 校验所有原型（`Content.YAMLLinter/Program.cs:81` 到 `:91`）；CI 运行 `Content.Tests` 与 `Content.IntegrationTests`（`.github/workflows/build-test-debug.yml:53` 到 `:61`），PR 模板与 CONTRIBUTING 指向同一套规范。
- **设计洞察**：千人协作下，口头规范会失效；SS14 把“事件怎么传、系统怎么命名、字段谁能碰、YAML 字段是否存在、原型引用是否有效”全部交给编译器/CI。`AutoGenerateComponentState` 已覆盖 778 个文件，说明生成器路径一旦顺畅就会成为默认。
- **可迁移模式**：最小可行组合 = ① 数据 schema 校验器（YAML/JSON）；② 一两条静态检查（例如“事件必须按引用/禁止空捕获”）；③ “起真实模拟跑 N tick 断言不变量”的冒烟测试；④ 性能基准脚本。
- **边界与代价**：YAML Linter 需要起游戏实例，构建/运行成本高；生成器本身会拖慢编译（`ComponentNetworkGenerator.cs:12` 自述非增量）；测试中有 `#if !DEBUG` 绕过（`DoAfterComponent.cs:35` 到 `:50`）等历史包袱。
- **对 WorldBox-like 的落点**：从第一天就建立“原型校验 + 冒烟模拟 + 基准”三件套；数据表用强类型 ID，避免字符串散落。

### 精华 16：PVS——视野、优先级、区块与预算四件套

- **机制**：每个玩家以 `net.pvs_range=25` 的方形视野和 `net.pvs_priority_range=32.5` 的优先视野（灯/遮挡器）收集可见区块（区块大小 16，`RobustToolbox/Robust.Shared/GameStates/ChunkEntitySystem.cs:29`、`RobustToolbox/Robust.Server/GameStates/PvsSystem.Chunks.cs:22`），脏实体进 20 tick 环形缓冲（`RobustToolbox/Robust.Server/GameStates/PvsSystem.Dirty.cs:21` 到 `:31`），每状态限制新进入 50、重入 200、未确认重入 250（`RobustToolbox/Robust.Shared/CVars.cs:316`、`:324`、`:336`），ZSTD 3 级压缩（`:348`）；`PvsSystem.SendGameStates`（`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`）按玩家并行序列化，离开视野的实体延迟处理（`ProcessLeavePvs`）。
- **设计洞察**：网络带宽与客户端卡顿都被当作“每 tick 的有限预算”来管理；视野裁切不是简单圆形距离，而是“区块 + 优先级 + 每帧进入配额”的组合，既防 pop-in 也防实体爆发压垮客户端（注释直言实体生成是“hot garbage”，`CVars.cs:312` 到 `:315`）。
- **可迁移模式**：`DirtyBuffer(tick % 20)`；`PvsChunk` 级实体列表；每 tick 新进入实体上限；`PvsOverrideSystem` 让重要效果（爆炸）强制可见；会话 Ack/全量状态请求。
- **边界与代价**：硬编码 20 tick 缓冲对高延迟客户端不友好（`PvsSystem.cs:45` 到 `:51` 的注释与 TODO）；跨 PVS 的实体修改要延迟同步。
- **对 WorldBox-like 的落点**：单机可把 PVS 思想用于“渲染/逻辑 LOD”：按屏幕视野与区块裁剪渲染与 UI 更新，每帧限制新进入可见集数量；多人大地图同步时则直接复用该设计。
