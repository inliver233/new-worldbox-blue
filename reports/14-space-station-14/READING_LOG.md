# 14-space-station-14 精读台账（READING_LOG）

> 仓库：`E:\新worldbox项目调查\参考项目\repos\14-space-station-14`，commit `e283f8c306a0e4a610d14007e46834db434040ff`。
> 阅读方式说明：“全文”指从第 1 行读到文件末行；“分段”指用 `sed -n`/`Read` 覆盖了核心函数与主要段落（百分比见要点）；“检索”指用 `rg` 定位符号并精读命中上下文。大型 partial 类按逻辑文件分别登记。

## 一、引擎（RobustToolbox）核心

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs` | 332 | 全文 | ECS 系统基类 | ① 系统只声明 `UpdatesAfter/Before` 由框架拓扑排序；② `Update`(tick) 与 `FrameUpdate`(渲染帧) 分离；③ 事件代理提供 `RaiseLocalEvent`/`QueueLocalEvent`/`RaiseNetworkEvent(Filter)` | `EntitySystem.cs:25`、`:73`、`:107`、`:156` |
| `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs` | 480 | 全文 | 系统生命周期/调度 | ① 反射 `GetAllChildren<IEntitySystem>()` 自动发现系统；② 初始化后调用源码生成的 `AutoSubscriptions`；③ 拓扑排序得到两份更新序并逐系统打 Prometheus 直方图 | `EntitySystemManager.cs:154`、`:212`、`:244`、`:326` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs` | 711 | 全文 | 定向事件总线 | ① 处理器按 `EventIdx × CompIdx` 二级数组存放；② 按原型缓存有序处理器表，分发时逐个取组件、循环中可安全增删组件；③ 订阅冻结、重复订阅启动期抛错 | `:104`、`:430`、`:533`、`:562`、`:583` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs` | 178 | 全文 | 事件顺序 | ① 以 `orderType` 分组做 `FromBeforeAfter` 拓扑排序；② 同一系统对同一事件的约束不一致则直接抛错；③ `CalcOrdering` 启动时预计算 | `:14`、`:33` 到 `:50`、`:52`、`:139` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs` | 380 | 分段（1–140 行 + 关键检索） | 广播事件/事件队列 | ① `EventSource` 用位标志区分 Local/Network/All；② `ProcessEventQueue` 在 tick 末统一派发 `QueueLocalEvent`；③ 用 `ref Unit` 避免按事件类型特化 JIT | `:96`、`:108`、`:134`、`:289` |
| `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs` | 95 | 全文 | 原型位掩码 | ① `ulong[] Mask` + `CompIdx[] Components`；② `AddEdges/RemoveEdges` 缓存增删迁移；③ 注明将来迁移到 Arch 查询 | `:9`、`:16`、`:21`、`:26`、`:11` |
| `RobustToolbox/Robust.Shared/GameObjects/CompIdx.cs` | 109 | 全文 | 组件索引 | ① 泛型静态构造分配全局递增 `CompIdx`；② 强制 MetaData/Transform/Physics 占据前三索引 | `:12`、`:57`、`:59` 到 `:64` |
| `RobustToolbox/Robust.Shared/GameObjects/Component.cs` | 240 | 分段（1–160 + 检索） | 组件基类/生命周期 | ① 组件是纯数据类；② `LifeStage` 枚举与 `CreationTick/LastModifiedTick`；③ `NetSyncEnabled`/`SendOnlyToOwner`/`SessionSpecific` 控制同步范围 | `:11`、`:29`、`:58`、`:62` |
| `RobustToolbox/Robust.Shared/GameObjects/ComponentFactory.cs` | 647 | 分段（1–160、160–560、640–647） | 组件工厂/注册 | ① `[RegisterComponent]` 自动注册、名字去 Component 与 Shared/Server/Client 前缀；② `FrozenDictionary` 启动冻结；③ 单组件网络字段 ≤32，排序 `MetaData/Transform/Physics` 优先 | `:23`、`:90`、`:196`、`:201`、`:465` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs` | 1179 | 分段（1–110、260–460、960–1110） | 实体管理器核心 | ① `TickUpdate` 四阶段（系统/事件队列/删除/组件回收）；② `Dirty` 只标 tick 不立刻同步；③ `AllocEntity`→`LoadEntity`→`InitializeAndStartEntity`→`RunMapInit` 生成管线 | `:272`、`:313`、`:441`、`:1025`、`:1084` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs` | 3548 | 分段（40–240、2050–2140、2690–2790 + 检索） | 组件存储/查询 | ① 每组件类型一个 `Dictionary<EntityUid, IComponent>`，密集组件走 `SparseJaggedArray`；② `EntityQuery<T>` 缓存字典引用；③ 枚举器跳过 `Deleted` 与 `EntityPaused` | `:40`、`:46`、`:125`、`:2086`、`:2698`、`:2739` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs` | 101 | 全文 | 组件生命周期事件 | 五个方法依次抛 `ComponentAdd/Init/Startup/Shutdown/Remove` 并推进 `LifeStage`；未启动组件跳过 Shutdown | `:16`、`:35`、`:49`、`:66`、`:87` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Archetypes.cs` | 202 | 分段（1–110 + 检索） | 原型索引 | ① `JaggedArray<int>` 按实体 ID 存原型索引（桶 256）；② `GetDispatchIndex` 惰性分配分发表下标以省内存 | `:15`、`:20`、`:42`、`:37` 附近注释 |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Network.cs` | 818 | 分段（1–140 + 检索） | 网络实体映射 | `NetEntityLookup` 逆映射、`EnsureEntity` 客户端覆写预留、`NetEntity` 序列化辅助 | `:17`、`:25`、`:44`、`:139` |
| `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.Subscriptions.cs` | 277 | 分段（1–200） | 订阅封装 | 统一包装 `SubEvent/SubSessionEvent/SubscribeLocalEvent`，自动记录 `_subscriptions` 以便 `ShutdownSubscriptions` | `:14`、`:84`、`:92` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityUid.cs` | 221 | 检索 | 实体句柄 | `Id` 为 int，`FirstUid=1`，`IsValid()`；实体是值类型句柄 | `:36`、`:46`、`:82` |
| `RobustToolbox/Robust.Shared/GameObjects/Components/MetaDataComponent.cs` | 273 | 检索 | 实体元数据 | `NetComponents`（netId→组件）、`NetEntity`、`EntityLastModifiedTick`、`EntityPaused`、`Flags/PvsData` | `:72`、`:79`、`:89`、`:181` |
| `RobustToolbox/Robust.Shared/Timing/GameLoop.cs` | 453 | 分段（1–330） | 主循环 | ① 固定 tick 累加器，`MaxQueuedTicks=5`；② 落后时截断并每 15s 警告；③ Tick/Update/Render 三段 + `SingleStep`；④ 异常连续 10 次触发软锁停机 | `:55`、`:91`、`:140`、`:162`、`:213`、`:243`、`:298`、`:315` |
| `RobustToolbox/Robust.Shared/Timing/GameTiming.cs` | 324 | 分段/检索 | 时间基准 | `CurTime` 受暂停与 `TimeScale` 影响；`TickRate` 默认在 CVar 设 30；`TickPeriod=1/TickRate`；`InSimulation` 区分模拟与渲染 | `:37`、`:58`、`:134`、`:145` |
| `RobustToolbox/Robust.Shared/CVars.cs` | 2252 | 检索 | 引擎参数 | 收集 tickrate、PVS 范围/预算/压缩、预测、物理目标 tick 等关键默认值 | `:219`、`:288`、`:301`、`:316`、`:368`、`:1513` |
| `RobustToolbox/Robust.Server/BaseServer.cs` | 789 | 分段（715–800 + 检索） | 服务器主循环宿主 | `Update` 编排 PreEngine→计时器→异步任务→`EntityManager.TickUpdate`→PostEngine→`SendGameStateUpdate`；`FrameUpdate` 做心跳/指标 | `:555`、`:726`、`:755`、`:764`、`:768` |
| `RobustToolbox/Robust.Server/GameObjects/ServerEntityManager.cs` | 818 | 分段（1–120、150–240） | 服务器实体管理 | ① 原型生成后 `ClearTicks` 使初始数据不必走网络；② `TickUpdate` 先派发到期 `MsgEntity`；③ `SendSystemNetworkMessage` 记录回放 | `:32`、`:120`、`:170`、`:204` |
| `RobustToolbox/Robust.Server/GameObjects/EntitySystems/PhysicsSystem.cs` | 38 | 全文 | 服务器物理 | 每 tick `SimulateWorld(frameTime, false)` | `:15`、`:33`、`:35` |
| `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs` | 556 | 分段（1–270 + 检索） | PVS | ① 视野/优先级/预算 cvar；② `DirtyBufferSize=20` 硬编码 TODO；③ `SendGameStates` 全流程与 `PvsSystem.Update` 只做删除处理 | `:29`、`:47`、`:194`、`:202`、`:233` |
| `RobustToolbox/Robust.Server/GameStates/PvsSystem.Dirty.cs` | 95 | 全文 | PVS 脏缓冲 | `_addEntities/_dirtyEntities` 环形数组按 tick 取模；`OnEntityDirty` 更新 `PvsData.LastModifiedTick` | `:21` 到 `:31`、`:50` |
| `RobustToolbox/Robust.Server/GameStates/PvsSystem.Chunks.cs` | 462 | 分段（1–80） | PVS 区块 | 区块大小复用 `MapGridComponent.DefaultChunkSize`；脏区块重建实体列表；按距离排序 | `:22`、`:24`、`:44` |
| `RobustToolbox/Robust.Server/GameStates/ServerGameStateManager.cs` | 101 | 全文 | 游戏状态发送入口 | 注册 `MsgState/MsgStateAck/MsgStateRequestFull`，`SendGameStateUpdate` 交给 `PvsSystem`；EventSource “Robust.Pvs” | `:19`、`:36`、`:65`、`:72` |
| `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs` | 2054 | 分段（435–560、610–830 + 检索） | 客户端状态/预测 | ① 预测目标 tick 含延迟补偿；② `PredictTicks` 重放未确认输入并跑系统更新；③ `ResetPredictedEntities` 以服务器最后状态回滚脏组件、删预测生成实体 | `:36`、`:435`、`:626`、`:637`、`:704`、`:797` |
| `RobustToolbox/Robust.Client/GameStates/GameStateProcessor.cs` | 581 | 检索 | 状态缓冲 | `TargetBufferSize = MinBufferSize + BufferSize`，`Interpolation` 决定最小缓冲 | `:42`、`:45` |
| `RobustToolbox/Robust.Client/Timing/ClientGameTiming.cs` | 110 | 检索 | 客户端预测时间 | `InPrediction => !ApplyingState && CurTick > LastRealTick` | `:13` |
| `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs` | 359 | 全文 | 物理步进 | ① `_substeps = ceil(targetMinTickrate / serverTickrate)`；② 每子步 预求解→broadphase→碰撞→Step→后求解；③ 注释解释碰撞预测误判不可避免 | `:21`、`:150`、`:256`、`:258`、`:275`、`:302`、`:307`、`:277` 附近注释 |
| `RobustToolbox/Robust.Shared/Physics/PhysicsConstants.cs` | 41 | 全文 | 物理常量 | `LinearSlop=0.005`、`PolygonRadius=2*LinearSlop`、`MaxPolygonVertices=8`、`DefaultContactFriction=0.4` | `:21`、`:26`、`:33`、`:35` |
| `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.Solver.cs` | 884 | 检索（头部比较注释 + 求解函数） | Box2D 位置求解 | 长注释比较 Baumgarte/Pseudo Velocities/Modified NGS/Full NGS，代码采用 Baumgarte | `:714`（`data.Baumgarte`） |
| `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.Island.cs` | 1100 | 分段（1–80 + 检索） | 物理岛屿 | Box2D 来源注释；`MaxIslands=256` 的对象池复用岛屿列表 | `:127`、`:129` |
| `RobustToolbox/Robust.Shared/Map/MapChunk.cs` | 284 | 分段（1–120） | 地图分块 | `Tile[,] Tiles` + `SnapGridCell[,]`；`FilledTiles`、`SuppressCollisionRegeneration`、`CachedBounds` | `:18`、`:27`、`:37`、`:58`、`:78` |
| `RobustToolbox/Robust.Shared/Map/Components/MapGridComponent.cs` | 176 | 分段（1–110） | 网格组件 | `DefaultChunkSize=16`、`TileSize=1`、`Chunks` 字典、`CanSplit`、状态与增量状态类 | `:34`、`:36`、`:55`、`:85`、`:95` |
| `RobustToolbox/Robust.Shared/Map/Tile.cs` | 159 | 分段（1–80） | 瓦片结构 | `TypeId(int)/Flags(byte)/Variant(byte)/RotationMirroring(byte)`，`IsEmpty => TypeId==0` | `:14` 到 `:33` |
| `RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Grid.cs` | 2041 | 检索 | 瓦片写入/事件 | `SetTile`/`SetTiles` 批量修改后统一抛 `TileChangedEvent`；`SuppressCollisionRegeneration` 用法 | `:414`、`:868`、`:948` |
| `RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Pause.cs` | 60 | 全文 | 地图暂停 | `SetPaused` 递归到所有子实体设置 `PauseTime` | `:9`、`:36`、`:52` |
| `RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs` | 1123 | 分段（1–80、150–250） | 空间查询 | 复用物理 broadphase 的静态/动态 `DynamicTree` 与 Sundry 树；`LookupFlags` 可按碰撞类型/容器过滤 | `:23`、`:73`、`:237` |
| `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs` | 532 | 全文 | 实体原型 | ① `Parents`+`Abstract` 继承；② 默认注入 `Transform/MetaData` 组件；③ `GetLoadPlan` 缓存生成计划，`LoadEntityFromPlan` 按组件计划装配 | `:26`、`:145`、`:157`、`:162`、`:255`、`:264`、`:320`、`:484` |
| `RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs` | 1158 | 分段（1–120 + 检索） | 地图序列化 | `MapFormatVersion=7`；按原型分组；`PrototypeCache` 只写与原型差异字段；`EntityData` 以 YAML uid 为键 | `:38`、`:43`、`:102`、`:107`、`:686` |
| `RobustToolbox/Robust.Shared/EntitySerialization/Systems/MapLoaderSystem.Save.cs` | 393 | 分段（1–90） | 地图保存 | 保存前后抛 `BeforeSerializationEvent/AfterSerializationEvent`；`TrySaveEntity/TrySaveMap` | `:27`、`:65`、`:117` |
| `RobustToolbox/Robust.Shared/CPUJob/JobQueues/Queues/JobQueue.cs` | 77 | 全文 | 时间片作业队列 | 以 `MaxTime` 秒为预算轮转执行 Job；Waiting 状态单独列表；注释记载寻路队列多线程化失败尝试 | `:18`、`:43` 到 `:55`、`:49` 到 `:51` |
| `RobustToolbox/Robust.Shared/Localization/LocalizationManager.cs` | 558 | 检索 | 本地化 | 以 `CultureInfo -> FluentBundle` 字典存多语言包，`GetString` 回退链 | `:27`、`:39`、`:64`、`:129` |
| `RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs` | 1210 | 分段（1–140） | 网络状态生成器 | 生成 `_AutoState/_AutoDeltaState`；支持字段级增量；作者注释自述“非增量生成器” | `:12`、`:15` |
| `RobustToolbox/Robust.Shared.EntitySystemSubscriptionsGenerator/EntitySystemSubscriptionGenerator.cs` | 256 | 全文 | 自动订阅生成器 | 扫描方法级特性，生成 `AutoSubscriptions()` 调用 `Subscribe*`；检查签名合法性 | `:15` 起 |
| `RobustToolbox/Robust.Serialization.Generator/ComponentPauseGenerator.cs` | 约 250 | 分段（1–90） | 暂停字段生成器 | 为 `[AutoPausedField]` 生成 `EntityUnpausedEvent` 处理器，自动平移 TimeSpan 并可选 `Dirty` | `:20` 起 |
| `RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs` | 207 | 分段（1–80） | 命名规范分析器 | Shared 系统无侧前缀；继承同名共享系统的 Server/Client 系统必须加前缀 | `:15` 到 `:20`、`:23` |
| `RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs` | 147 | 分段（1–90） | 事件使用分析器 | `[ByRefEvent]` 订阅/抛出必须带 `ref`，否则编译错误 | `:17`、`:27`、`:37` |
| `RobustToolbox/Robust.Shared/Analyzers/AccessAttribute.cs` | 83 | 全文 | 字段访问控制 | `[Access(typeof(...))]` 定义 Self/Friend/Other 权限，分析器据此限制跨系统字段访问 | `:53`、`:62`、`:69`、`:77` |

## 二、内容层（Content.Server / Content.Shared / 数据）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `Content.Shared/Atmos/Atmospherics.cs` | 392 | 全文 | 大气常量 | R、OneAtmosphere、TCMB、T20C、Tmax=262144、CellVolume=2500、MolesCellStandard 公式、Monstermos 上限、ExcitedGroup 周期 | `:9`、`:15`、`:20`、`:61`、`:66`、`:77`、`:154`、`:204`、`:216`、`:221` |
| `Content.Shared/Atmos/GasMixture.cs` | 345 | 分段（1–200） | 气体模型 | `float[] Moles`、Volume、温度钳制、Immutable；`Pressure = TotalMoles*R*T/Volume`；`TensorPrimitives.Sum` | `:18`、`:25`、`:31`、`:34`、`:43`、`:50`、`:73` |
| `Content.Shared/Atmos/TileAtmosphere.cs` | 248 | 分段（1–248） | 瓦片大气 | `Air/AirArchived/AdjacentTiles/AdjacentBits/ExcitedGroup/MonstermosInfo/Hotspot/AirtightData`；归档保证顺序无关 | `:13`、`:138`、`:146`、`:154` |
| `Content.Shared/Atmos/ExcitedGroup.cs` | 44 | 全文 | 兴奋组 | 小群聚合优化，`DismantleCooldown/BreakdownCooldown` 解散 | `:4` 到 `:13`、`:26`、`:33` |
| `Content.Shared/Atmos/Hotspot.cs` | 57 | 全文 | 火焰热点数据 | `Valid/SkippedFirstProcess/Bypassing/Temperature/Volume/State` | `:8` 起 |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs` | 128 | 全文 | 大气入口 | 依赖注入、`UpdatesAfter(NodeGroupSystem)`、`Update` 处理 `AtmosExposedComponent`、监听 `TileChangedEvent` 与原型重载 | `:29`、`:36`、`:60`、`:98`、`:118` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs` | 846 | 分段（1–780，覆盖全部处理函数） | 大气状态机/预算 | ① `UpdateProcessing` 跨帧状态机；② 每 30 瓦片检查 3ms 预算并 `ProcessingPaused`；③ DeltaPressure 并行批处理 | `:24`、`:330`、`:472`、`:493`、`:620`、`:682`、`:700`、`:812` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs` | 380 | 分段（1–140 + 检索） | LINDA 扩散 | `ProcessCell` 四向比较/合并兴奋组/`Share`/`React`；`Archive` 拷贝是 1/5 耗时热点 TODO | `:11`、`:59`、`:117`、`:121` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs` | 722 | 分段（1–120 + 检索） | Monstermos 均衡 | 预分配定长数组做 BFS；上限 200/2000；相邻太空触发 `ExplosivelyDepressurize` | `:21`、`:29`、`:69`、`:96` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Gases.cs` | 341 | 分段（1–120） | 气体物性/反应 | 反应按 priority 降序缓存；SIMD 计算质量/热容/燃料氧化剂掩码 | `:27`、`:37`、`:49`、`:57`、`:67` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.CVars.cs` | 64 | 全文 | 大气 cvar | 20 余个 cvar 绑定（SpaceWind、Monstermos、ExcitedGroups、AtmosTickRate、DeltaPressure 并行） | `:39` 起、`:52` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Hotspot.cs` | 287 | 分段（1–120） | 热点 | 热点条件检查、暴露反应、`Bypassing` 后转整格燃烧与贴花 | `:43`、`:60`、`:86` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.DeltaPressure.cs` | 311 | 分段（1–120） | 压差伤害 | `ConcurrentQueue` 延迟移除非法实体；`ArrayPool` + `Span` + SIMD 批量算压差 | `:28`、`:46`、`:99` 附近 |
| `Content.Shared/CCVar/CCVars.Atmos.cs` | 189 | 分段/检索 | 大气参数 | `max_process_time=3f`、`tickrate=15f`、`speedup=8f`、`heat_scale=8f`、Monstermos/ExcitedGroups 默认值、撕地板警告、超导“awful” | `:43`、`:55`、`:94`、`:108`、`:123`、`:129`、`:138`、`:154` |
| `Content.Server/Power/EntitySystems/PowerNetSystem.cs` | 601 | 分段（1–601，覆盖全部核心函数） | 电力求解编排 | ① 订阅组件生命周期分配/归还槽位；② 每 tick 重连队列→PreSync→求解→PostSync→diff 抛事件；③ 每 tick 全量查询 TODO | `:21`、`:43`、`:46`、`:187`、`:276`、`:283`、`:286`、`:292` |
| `Content.Server/Power/NodeGroups/PowerNet.cs` | 130 | 全文 | 电网节点组 | 维护充/放电列表并 `QueueNetworkReconnect` | `:26`、`:42`、`:100` |
| `Content.Server/Power/Pow3r/PowerState.cs` | 509 | 分段（1–140） | 电力求解状态 | 四个 `GenIdStorage<T>`；`NodeId(Index, Generation)` 世代索引及优缺点长注释 | `:12`、`:20` 到 `:23`、`:26`、`:84` |
| `Content.Server/Power/Pow3r/BatteryRampPegSolver.cs` | 472 | 分段（1–120） | 电力求解器 | 按网络高度分层并行；真实站点层规模注释；斜坡模型 | `:11`、`:37`、`:54` 到 `:56`、`:66` |
| `Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs` | 466 | 分段（1–130 + 检索） | 节点容器重建 | 队列化 `QueueRemakeGroup/QueueReflood`；`PauseUpdating`；Debug 权限的可视化 | `:22`、`:56`、`:79`、`:99`、`:118` |
| `Content.Shared/NodeContainer/NodeContainerComponent.cs` | 16 | 全文 | 节点容器组件 | `Dictionary<string, Node> Nodes`（serverOnly） | `:10`、`:13` |
| `Content.Shared/NodeContainer/Node.cs` | 101 | 分段（1–50） | 节点抽象 | 抽象节点类与 `NodeGroupID` | `:11`、`:18` |
| `Content.Shared/Damage/Systems/DamageableSystem.cs` | 122 | 全文 | 伤害聚合 | `OnEntityDamageChanged`：重算分组/总量、`Dirty`、外观、抛 `DamageChangedEvent` | `:14`、`:48`、`:85` |
| `Content.Shared/Damage/Systems/DamageableSystem.API.cs` | 465 | 分段（1–200） | 伤害 API | `ChangeDamage` 完整管线：Before 事件 → 抗性 → Modify 事件 → Dealt 事件；`SetDamage`、`HealEvenly` | `:38`、`:120`、`:137`、`:138`、`:147`、`:163`、`:177` |
| `Content.Shared/Damage/Systems/DamageableSystem.Events.cs` | 369 | 分段（1–360） | 伤害事件/同步 | 订阅清单、`OnDamageDealt` 落账、`DamageableGetState/HandleState` 差值同步、事件定义与 `[Obsolete]` | `:26`、`:189`、`:198`、`:219`、`:252`、`:294`、`:307` |
| `Content.Shared/Damage/Components/DamageableComponent.cs` | 86 | 全文 | 伤害组件 | `[RegisterComponent, NetworkedComponent]`、`DamagePerGroup/TotalDamage`、`DamageableComponentState` | `:23`、`:44`、`:55`、`:62`、`:77` |
| `Content.Shared/Damage/DamageSpecifier.cs` | 441 | 分段（1–140） | 伤害规格 | 字典 `DamageDict`；按组均分构造；数学运算 | `:22`、`:30`、`:37`、`:96` 附近 |
| `Content.Shared/Mobs/Systems/MobThresholdSystem.cs` | 463 | 检索 | 昏迷/死亡阈值 | 订阅 `DamageChangedEvent`，`CheckThresholds` 切换 `MobState` | `:24` 到 `:29`、`:336`、`:410` |
| `Content.Shared/Body/BodySystem.cs` | 137 | 全文 | 身体-器官容器 | 器官是容器内实体，插入/取出抛事件并维护 `organ.Body`；`EnumerateOrgans<T>`；Relay 辅助 | `:18`、`:52`、`:73`、`:106` |
| `Content.Server/Body/Systems/RespiratorSystem.cs` | 453 | 分段（1–140） | 呼吸 | `UpdatesAfter(MetabolizerSystem)`；`CurTime` 节流；`BodyComponent` 中继呼吸事件到肺 | `:31`、`:52`、`:75`、`:82`、`:128` |
| `Content.Shared/Metabolism/MetabolizerSystem.cs` | 419 | 分段（1–140 + 检索） | 代谢 | 方法级 `[SubscribeLocalEvent]`；按阶段处理试剂，每轮上限 `MaxReagentsProcessable`；调用效果系统 | `:25`、`:39`、`:85`、`:157`、`:261` 到 `:268` |
| `Content.Shared/Chemistry/Components/Solution.cs` | 1034 | 分段（1–190） | 溶液数据模型 | `List<ReagentQuantity>`（选 List 理由注释）、容量/温度、热容缓存与 15 次重算策略 | `:17`、`:22`、`:39`、`:59`、`:80`、`:107` |
| `Content.Shared/Chemistry/EntitySystems/SharedSolutionContainerSystem.cs` | 1293 | 分段（1–130、390–440 + 检索） | 溶液容器系统 | `UpdateChemicals`：反应→溢出→Changed 事件→`Dirty`→外观；大量增删查 API | `:66`、`:105`、`:403` |
| `Content.Shared/Chemistry/Reaction/ChemicalReactionSystem.cs` | 308 | 分段（1–120 + 检索） | 化学反应 | 两张 `FrozenDictionary` 按单/双反应物索引；`CanReact` 温度/混合器校验；`FullyReactSolution` | `:16`、`:38`、`:43`、`:98`、`:273` |
| `Content.Shared/Chemistry/ReactiveSystem.cs` | 43 | 全文 | 试剂-实体反应 | 遍历溶液抛 `ReactionEntityEvent(method, quantity, proto)` | `:10`、`:14`、`:31`、`:43` |
| `Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs` | 191 | 分段（1–140） | 数据驱动效果 | `OnReactive` 按 ReactiveGroups 匹配；`TryApplyEffect` 检查 MinScale/Probability（预测随机占位） | `:16`、`:25`、`:68`、`:80`、`:113`、`:118` |
| `Content.Shared/Construction/Prototypes/ConstructionGraphPrototype.cs` | 147 | 分段（1–120） | 建造图 | 节点/边由 YAML 反序列化，BFS 缓存起终点路径 | `:8`、`:34`、`:75` |
| `Content.Shared/DoAfter/SharedDoAfterSystem.cs` | 483 | 分段（1–180 + 检索） | DoAfter 核心 | 订阅伤害/暂停/状态/移动者事件；`RaiseDoAfterEvents`；`TryStartDoAfter` | `:19`、`:30`、`:38`、`:82`、`:105`、`:248` |
| `Content.Shared/DoAfter/SharedDoAfterSystem.Update.cs` | 283 | 分段（1–200） | DoAfter 更新 | 活跃标记过滤、复用数组遍历、`ShouldCancel`/`TryComplete`、异常容错批量取消 | `:25`、`:86`、`:123`、`:132`、`:173`、`:197` |
| `Content.Shared/DoAfter/DoAfterComponent.cs` | 62 | 全文 | DoAfter 数据/同步 | `[RegisterComponent, NetworkedComponent]`；整字典状态；DEBUG 测试特判注释 | `:8`、`:29`、`:35` 到 `:50` |
| `Content.Shared/Interaction/SharedInteractionSystem.cs` | 1595 | 分段（1–130 + 检索） | 交互 | 输入绑定 `HandleUseInteraction`；`InRangeUnobstructed` 多重重载；`InteractUsing` 事件 | `:53`、`:120`、`:326`、`:1040`、`:1067` |
| `Content.Server/NPC/HTN/HTNSystem.cs` | 553 | 全文 | HTN 系统 | 4ms `JobQueue`；128/ tick 轮转；计划执行状态机；`ShutdownPlan` 条件关停；调试消息 | `:19`、`:26`、`:47`、`:178`、`:180`、`:342`、`:478`、`:493` |
| `Content.Server/NPC/HTN/HTNPlanJob.cs` | 256 | 全文 | HTN 规划器 | 显式栈 DFS + 分解历史回滚；`Operator.Plan` 副作用写入黑板；`SuspendIfOutOfTime` 可挂起 | `:13`、`:31`、`:39`、`:92`、`:199` |
| `Content.Server/NPC/HTN/HTNComponent.cs` | 60 | 全文 | HTN 组件 | `RootTask/Plan/PlanCooldown=0.45f/ConstantlyReplan`；计划不存档 TODO | `:8`、`:14`、`:24`、`:26`、`:33` |
| `Content.Server/NPC/Systems/NPCSystem.cs` | 176 | 全文 | NPC 调度 | `ActiveNPCComponent` 睡眠/唤醒；每 tick `UpdateNPC`；`npc_active_count` 指标 | `:19`、`:100` 到 `:130`、`:146`、`:154` |
| `Content.Server/NPC/Pathfinding/PathfindingSystem.cs` | 820 | 分段（1–260 + 检索） | 寻路 | 网格可达图 + 传送门；256 请求/3ms 预算；`Parallel.For` + `ArrayPool`；选型注释 | `:34`、`:36` 到 `:44`、`:71`、`:78`、`:100`、`:118`、`:133` |
| `Content.Server/Explosion/EntitySystems/ExplosionSystem.Processing.cs` | 989 | 分段（1–140 + 检索） | 爆炸 | 队列 + 每 tick 100 格/7ms 预算；生成不可被打断 TODO；`ChangeDamage` 调用 | `:40`、`:77`、`:92`、`:117`、`:460` |
| `Content.Server/StationEvents/EventManagerSystem.cs` | 348 | 分段（1–120 + 检索） | 站点事件调度 | 事件缓存、玩家数加权、轮盘赌选事件、`MaxOccurrences` 过滤 | `:18`、`:113`、`:221`、`:327` |
| `Content.Server/GameTicking/ServerGameTicker.RoundFlow.cs` | 909 | 分段（1–80 + 检索） | 回合状态机 | RunLevel 三态切换与 `UpdateRoundFlow` | `:398`、`:451`、`:630`、`:729` |
| `Content.Server/Entry/EntryPoint.cs` | 255 | 分段（1–160） | 服务器启动 | IoC 注册、组件自动注册/忽略/网络 ID 生成、管理器初始化顺序 | `:81`、`:94`、`:105`、`:106`、`:108` |
| `Content.Shared/Entry/EntryPoint.cs` | 92 | 全文 | 共享启动 | 读取 `/IgnoredPrototypes/` 标记抽象原型；Debug 注入假延迟/丢包 | `:33`、`:43`、`:49` |
| `Content.YAMLLinter/Program.cs` | 201 | 分段（1–140） | 原型校验器 | 起 server/client 实例；`ValidateDirectory`/`ValidateStaticFields`；合并两端错误；继承报错文件名 TODO | `:23`、`:41`、`:62`、`:72`、`:81`、`:90`、`:91` |
| `Content.IntegrationTests/Tests/Linter/StaticFieldValidationTest.cs` | 199 | 分段（1–110） | 测试 | 验证 `ProtoId<T>` 等静态字段校验器的正反例 | `:16` 起 |
| `Content.IntegrationTests/PoolManager.cs` | — | 检索 | 测试池 | `GetServerClient` 起配对实例供 YAML Linter 与集成测试复用 | `:75` |
| `Content.Benchmarks/PvsBenchmark.cs` | 179 | 分段（1–90） | 基准 | 以 `Maps/box.yml` 起服、`PlayerCount` 参数 1/8/80、`SetSeed(42)` 复现 | `:28`、`:50` 起 |
| `Content.Benchmarks/ComponentQueryBenchmark.cs` | 274 | 分段（1–70） | 基准 | 对比组件查询/定向订阅等取数方式的速度 | `:24` 起 |
| `Resources/Prototypes/Entities/Objects/Tools/crowbars.yml` | 178 | 分段（1–120） | 实体原型 | 抽象父原型 + 子原型差异覆写（颜色层/贴图/槽位） | `:1`、`:45` 起 |
| `Resources/Prototypes/Atmospherics/reactions.yml` | 70 | 全文 | 气体反应原型 | `priority/minimumTemperature/minimumRequirements/effects` 数据格式 | `:1` 起 |
| `Resources/Prototypes/Reagents/medicine.yml` | 1681 | 分段（1–120） | 试剂原型 | `metabolisms.Bloodstream.effects` 组合 `HealthChange/Vomit/Jitter/ModifyStatusEffect` 等 | `:1` 起 |
| `README.md` | 约 100 | 全文 | 项目说明 | 引擎/内容分离、贡献与 AI 声明、许可（MIT/CC-BY-SA/Nc） | 全文 |
| `CONTRIBUTING.md` | 约 15 | 全文 | 贡献规范 | 指向文档站 codebase conventions 与 PR guidelines（最后更新 2025-12-06） | 全文 |
| `.github/workflows/yaml-linter.yml` | 约 50 | 全文 | CI | PR 上构建 Release 并运行 `Content.YAMLLinter` | `:47` 到 `:48` |
| `.github/workflows/build-test-debug.yml` | 约 90 | 分段（1–70） | CI | 依次运行 `Content.Tests` 与 `Content.IntegrationTests`（DebugOpt） | `:53` 到 `:61` |
| `Content.Server/Content.Server.csproj` | 约 35 | 全文 | 模块依赖 | 引用 Shared/Database/Packaging，导入引擎 MSBuild props 与订阅生成器 targets | `:20` 到 `:23` |
| `MSBuild/Content.props` | 约 20 | 全文 | 构建属性 | LangVersion=14、Nullable、Release 警告即错误 | 全文 |
| 根配置（`global.json`、`.gitmodules`、`Directory.Packages.props`、`LICENSE.TXT`、`.editorconfig`） | — | 全文/检索 | 仓库元信息 | .NET 10、RobustToolbox 子模块、集中包版本、MIT、代码风格（缩进 4、行长 120） | — |

## 三、统计性扫描（非逐行，但用于报告量化）

| 范围 | 方式 | 得到的事实 |
|---|---|---|
| `Content.Server` / `Content.Shared` / `Content.Client` 的 `EntitySystem` 类 | `rg -l 'class \w+.*: EntitySystem'` | 316 / 776 / 79 个 |
| `[RegisterComponent]`、`[AutoGenerateComponentState]`、`[SubscribeLocalEvent]`、`SubscribeLocalEvent<` | `rg -c` | 251+160 文件；778 文件；439 文件 1,464 处；约 4,179 处调用 |
| `Resources/Prototypes` | `rg '^- type: entity'` / `find` | 11,537 个实体原型、1,191 个文件；2,218 个原型 YAML 文件 |
| 扩展名分布、代码行数 | `find … | sed`、`cat | wc -l` | 见 REPORT §0 |
| `UpdatesBefore/After.Add` 使用点 | `rg -n` | 全内容层共 30 处 |
| `[Dependency] ... System` 字段（Content.Server） | `rg -c` | 2,233 处，说明“系统→系统直接依赖”普遍存在 |
| `IParallelManager` 使用文件 | `rg -l` | 内容层 8 个文件（大气、电力求解、寻路、气体覆盖层、Biome 等） |

## 四、未读文件与原因

- **`Content.Client` 绝大多数界面/渲染/Overlay/音频系统**（约 1,500 个文件）：本轮聚焦模拟内核与网络同步，客户端表现层只读了入口与预测相关代码；未逐文件核实 UI 控件、Sprite 批处理与渲染管线。
- **`RobustToolbox` 的渲染后端、音频、XAML 编译器、LoaderApi、Lidgren/NetSerializer 底层、Robust.Shared.Maths 数值库**：与“ECS/系统治理/模拟调度”主线关系较远，仅按引用确认存在。
- **`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.Solver.cs` 等大型物理实现**：只读了头部算法比较注释与 Baumgarte 行，未逐行推演碰撞流形与接触求解；报告中的物理描述以 `SharedPhysicsSystem.cs` 的子步流程与常量为主。
- **`Content.Server` 中未展开的 254 个顶层目录**：如 `Administration`、`Cargo`、`Culling`/`Database`、`Lathe`、`Research`、`Shuttles`、`Silicons`、`Salvage`、`Xenoarchaeology`、`Zombies` 等，只在需要举例或统计时检索；未对其业务规则逐一精读。
- **`Content.Server.Database`、`Content.Packaging`、`Content.MapRenderer`、`Content.Tools`、`Content.Replay`、`Pow3r/`**：仅列目录与入口，未逐文件阅读。
- **全部 2,218 个原型 YAML 与 1,250 个 `.ftl`**：只抽样了 `crowbars.yml`、`reactions.yml`、`medicine.yml`、`cleaning.yml`（反应）、`root.yml`/`follow.yml`（NPC）等代表性文件；未逐条校验数据内容。
- **未运行任何仓库脚本/测试/基准**（按调研纪律只读），故所有性能数字均为源码常量或作者注释，而非实测。
