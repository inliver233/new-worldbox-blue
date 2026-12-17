## 7. 架构范式与解耦机制

### 7.1 范式配比：ECS 为骨、事件总线为神经、数据驱动为肉、代码生成为胶水

SS14 不是“纯 ECS 原教旨”项目，而是几种范式的稳定混合：

- **ECS（实体-组件-系统）**：实体是 `EntityUid` 句柄；组件是只读/可序列化数据类（`Component` 注释明确“组件是数据，最好没有方法”，`RobustToolbox/Robust.Shared/GameObjects/Component.cs:11` 到 `:15`）；系统是 `EntitySystem` 单例，通过反射自动发现（`EntitySystemManager.cs:154`）并全部经 IoC 构造。组件数据在 YAML 原型中声明，字段用 `[DataField]` 标注，可被原型覆盖与继承。
- **定向事件总线（Directed Events）+ 广播事件总线**：系统之间的“业务调用”绝大多数不是方法调用，而是“在某实体上抛事件，让拥有对应组件的系统处理”。定向事件以 `(CompIdx, EventIdx)` 索引，原型缓存分发表（`EntityEventBus.Directed.cs:533`、`:562`）。全仓库 `SubscribeLocalEvent<` 调用约 4,179 处，方法级 `[SubscribeLocalEvent]` 特性 1,464 处，可见事件驱动是内容层的主要通信方式。
- **面向对象与依赖注入**：IoC 容器（`IDependencyCollection`）负责构造管理器、系统与原型；`[Dependency]` 字段注入。值得注意的是**内容层系统之间仍大量直接互相依赖**：`Content.Server` 中形如 `[Dependency] private XxxSystem _xxx = default!;` 的字段有 2,233 个（如 `AtmosphereSystem` 注入 `NodeGroupSystem` 之外的 `EntityLookupSystem`、`SharedPhysicsSystem`、`DamageableSystem` 等，`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:36` 起；`RespiratorSystem` 注入 9 个系统，`Content.Server/Body/Systems/RespiratorSystem.cs:35` 起）。这是有意的务实妥协：**“实体—组件—行为”层用事件完全解耦，而“系统—系统”层允许显式依赖，用依赖注入保证可见与可测**；真正的边界靠“系统只依赖抽象能力，不直接摸别的系统的私有状态”维持（`[Access]` 分析器进一步限制字段可被谁读写）。
- **数据驱动（YAML 原型）**：`Resources/Prototypes` 约 35 万行 YAML，11,537 个实体原型与数百种非实体原型（试剂、反应、建造图、NPC 任务域、游戏规则、伤害容器等）。同一种机制（如“造成伤害”）在 YAML 里表现为效果组件与条件组件（`Content.Shared/EntityEffects/`、`Content.Shared/EntityConditions/`），而不是每种道具一个类。
- **静态分析与源码生成**：`Robust.Analyzers` 提供 30 余个诊断分析器（`RobustToolbox/Robust.Analyzers/`），三个 Roslyn 生成器（`Robust.Shared.CompNetworkGenerator`、`Robust.Shared.EntitySystemSubscriptionsGenerator`、`Robust.Serialization.Generator`）把“样板代码”变成编译期生成；这是本项目能在千人协作下保持 3,000 余个系统/组件不失控的关键。
- **预测/回滚（Client-side Prediction）**：Shared 系统在两端跑同一份逻辑，客户端在服务器状态到达前先行预测并在收到状态后回滚脏组件（见第 10 章）；`EntitySystem.UpdatesOutsidePrediction`（`EntitySystem.cs:83`）给必须在回填期间运行的逻辑（如渲染相关）留了逃生口。

### 7.2 “系统爆炸”的治理法则（从源码提炼的十条）

SS14 起源时系统只有几十个，如今 Server 316 + Shared 776 + Client 79 个 `EntitySystem`。把它的制度梳理成可迁移的法则：

1. **一个机制一个系统，但一个“领域”可以是一个 partial class 的多个文件。** `AtmosphereSystem` 拆为 `AtmosphereSystem.cs`、`.LINDA.cs`、`.Monstermos.cs`、`.Processing.cs`、`.Hotpipe.cs` 等 17 个 partial 文件（`Content.Server/Atmos/EntitySystems/`），共享私有字段与预算状态；`PowerNetSystem`、`DamageableSystem`、`SharedSolutionContainerSystem` 亦然。既避免了“大气一个 1 万行文件”，又避免了把领域状态拆碎到无法维护不变量。
2. **状态用组件，跨实体关系用容器或节点图，而不是新的管理类。** 身体 = 容器里的器官实体（`BodySystem.cs:36` 到 `:73`）；电网 = `NodeContainerComponent` 的 `Node` 图（`NodeContainerComponent.cs:13`）；溶液 = 独立实体 `SolutionComponent`。
3. **通信优先定向事件，优先按引用结构体，增减组件安全由引擎保证。** 抛事件时处理器顺序由 `orderType` 拓扑决定、重复订阅启动即抛错（`EntityEventBus.Directed.cs:430` 起）；需要“本 tick 内暂不派发”用 `QueueLocalEvent` 在 tick 末统一处理（`EntitySystem.cs:156`；`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134`）。
4. **字段访问面显式收窄。** `[Access(typeof(SomeSystem), Other = AccessPermissions.None)]` 让组件字段只能被指定系统读写，例如 `DamageableComponent.Damage` 标注只允许 `DamageableSystem` 访问、其它系统禁止（`Content.Shared/Damage/Components/DamageableComponent.cs:40` 附近）；`AtmosphereSystem` 用 `[Access(typeof(SharedAtmosphereSystem), ...)]` 限制 `TileAtmosphere` 只能由大气系统触碰（`Content.Shared/Atmos/TileAtmosphere.cs:11`）。分析器在编译期拦截越权访问（`RobustToolbox/Robust.Shared/Analyzers/AccessAttribute.cs:53`）。
5. **逻辑放 Shared，两端差异用“同名前缀”系统覆写。** `SharedDoAfterSystem`（抽象）→ `Content.Server/DoAfter/DoAfterSystem` 几乎为空，因为逻辑全在共享基类；命名分析器强制规则：Shared 系统不得带 Side 前缀，Client/Server 若继承同名共享系统必须加 `Client`/`Server` 前缀（`RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:15` 到 `:20`）。
6. **初始化放进 `MapInitEvent`，资源分配/释放成对写在 `ComponentInit` 与 `ComponentShutdown`。** `PowerNetSystem` 在 `ComponentInit` 里向求解器分配 `Load/Supply/Battery` 槽位、在 `ComponentShutdown` 里归还（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:46` 到 `:66`、`:85` 到 `:110`）；`DamageableSystem` 在 `ComponentInit` 中重算缓存（`DamageableSystem.Events.cs:161` 附近）；`BodySystem` 在 `ComponentShutdown` 关闭容器（`BodySystem.cs:44` 附近）。
7. **能写进数据就不要写代码。** 新试剂只需 YAML 写 `metabolisms` 与效果组合（`Resources/Prototypes/Reagents/medicine.yml`）；新气体反应只需 YAML + 一个 `IGasReactionEffect` 类（`Resources/Prototypes/Atmospherics/reactions.yml`）；新建筑只需建造图节点边 + 实体原型；新 NPC 只需在 `Resources/Prototypes/NPCs` 组合 `htnCompound`/操作符。`EntityTable` 原型系统（`Content.Shared/EntityTable/`，站点事件与地图生成共用）进一步把“随机掉落/随机生成列表”也数据化。
8. **顺序是声明式的，冲突在启动期暴露。** 系统级 `UpdatesAfter/UpdatesBefore`（`EntitySystemManager.cs:244` 拓扑排序）；事件级 `before/after` 与重复订阅检查（`EntityEventBus.Ordering.cs:14` 到 `:50`）；组件生命周期顺序由引擎固定（`EntityManager.LifeCycle.cs`）。
9. **源码生成替代模板代码，分析器替代 Code Review 口口相传。** `[SubscribeLocalEvent]` 自动生成 `AutoSubscriptions()`（`EntitySystemSubscriptionGenerator.cs:15` 起）；`[NetworkedComponent, AutoGenerateComponentState]` + `[AutoNetworkedField]` 生成 `ComponentState`/`DeltaState` 与 `GetState/HandleState` 订阅（`ComponentNetworkGenerator.cs`，一个 1,210 行的源码生成器）；`[AutoGenerateComponentPause]` 生成暂停恢复处理器；`[ByRefEvent]`、`[MustCallBase]`、`[Dependency]` 空值等由分析器强制。截至抓取时 `[AutoGenerateComponentState]` 已覆盖 778 个文件，成为新组件的默认写法。
10. **预算、暂停与验证是“一等公民”。** 所有大范围模拟都有 cvar 控制的毫秒/数量预算（大气 3ms、爆炸 7ms/100 格、寻路 3ms/256 请求、HTN 4ms 队列、PVS 50/200/250 实体预算）；地图与实体可暂停；CI 运行 YAML Linter、静态字段校验、单元/集成测试与基准（见 9 章、8 章与第 12 章）。

### 7.3 事件总线的“解耦边界”与代价

- **好处**：例如“门被炸开”只需门组件自己听 `Destructible`/伤害事件后删除门实体，门气密实体消失触发 `TileChangedEvent`/气密重算 → `AtmosphereSystem.OnTileChanged` 失效瓦片 → LINDA 下一周期把空气泄到太空（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:87` 附近，`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:57` 的 `ProcessRevalidate`）；电网 `NodeGroupSystem` 自动重连；寻路区块被标脏；`NPC` 因听不到门阻挡重新寻路。没有任何一方引用另一方。
- **代价**：事件链是隐式的，调试要靠 `EntitySystemManager` 的指标、HTN/节点可视化、`ToPrettyString` 与日志；事件处理器顺序若用错会引入难以复现的时序 bug，所以框架强迫显式声明并在启动期拓扑校验。另一个代价是**在热循环中“到处抛事件”会放大成本**，因此作者把“全量遍历”保留给查询型系统，把事件用于离散变化点（伤害、组件增删、地图瓦片变更、电力状态变化），并在 `UpdateApcPowerReceiver` 上留了“别每 tick 全量查询”的 TODO（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` 附近）。

## 8. 性能优化、并发与 GPU

### 8.1 可观测性先行：Prometheus 指标与剖析

项目把性能目标直接写进代码 instrumentation：

- `EntitySystemManager` 定义直方图 `robust_entity_systems_update_usage`，按系统名打标签（`EntitySystemManager.cs:52` 附近），每个系统每 tick 的耗时在 `MetricsEnabled` 时被记录（`:333`、`:353`）；`SharedEntityManager.TickUpdate` 还把一次 tick 拆成 `EntitySystems`、`EntityEventBus`、`QueuedDeletion`、`ComponentCull` 四段直方图（`EntityManager.cs:272` 到 `:298`）。
- `SharedPhysicsSystem` 有控制器前后求解耗时直方图（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:25` 到 `:43`）；`BaseServer` 有 `TickUsage` 标签计时器覆盖 PreEngine/NetworkedCVar/Timers/AsyncTasks/PostEngine/GameState/EntityNet（`BaseServer.cs:726` 到 `:765`）；`GameLoop` 有帧时间直方图 `robust_game_loop_frametime`；`PvsSystem` 用 `EventSource` “Robust.Pvs” 记录每个玩家序列化窗口（`ServerGameStateManager.cs:72` 起）；`NPCSystem` 用 `npc_active_count` 仪表；`Content.Server/GameTicking` 记录回合数与时长。
- 调试工具：`Content.Benchmarks`（BenchmarkDotNet）包含 `ComponentQueryBenchmark`、`PvsBenchmark`（参数 `PlayerCount = 1, 8, 80`）、`DeltaPressureBenchmark`、`GasReactionBenchmark`、`DynamicTreeBenchmark`、`MapLoadBenchmark`、`SpawnEquipDeleteBenchmark` 等，直接以真实地图（`Maps/saltern.yml`、`Maps/box.yml`）起服跑基准（`Content.Benchmarks/PvsBenchmark.cs` 的 `Setup`）。

### 8.2 并发：只并行“无共享写”的纯计算段

全仓库需要并发的地方都通过 `IParallelManager`（Robust.Shared.Threading）封装，内容层仅有 8 个文件注入它（大气、电力求解、寻路、气体覆盖层、Biome 等），说明**并行是例外而非常态**。几处代表性做法：

- **大气 DeltaPressure 批处理**（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:472` 到 `:530`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.DeltaPressure.cs:46` 起）：按 10 实体一批、每轮最多 1000 实体提交 `_parallel.ProcessNow(job, toProcess)`；任务内部先用 `ArrayPool` 租借连续数组收集每个实体四向邻格压力，再用 `TensorPrimitives` SIMD 横向比较成对方向压力，计算与写回分离，发现非法实体只入 `ConcurrentQueue` 延后移除。作者注释解释：“不能在并行处理时修改列表，否则会与其它线程上的工作产生竞态；否则会像核弹一样把 GC 炸掉”。
- **电力分层并行**（`BatteryRampPegSolver.cs:37` 到 `:70`）：按网络高度分层，层内互不依赖才并行；注释承认各层规模极不均衡（绝大多数是叶子网络），并留 TODO 决定是否对顶层大网络改为串行或按层规模判定。
- **寻路并行**（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:100` 到 `:150`）：每 tick 对最多 256 个请求 `Parallel.For`，共享 `Stopwatch` 作为软截止（`PathTime=3ms`），逐个结果回单线程清理队列，结果数组用 `ArrayPool`；超时请求保留到下 tick。
- **PVS 序列化与离开检测并行**：`PvsSystem` 持有 `IParallelManager` 并维护 `PvsThreadResources` 对象池（按并行度 ×2 预热，`PvsSystem.cs:233` 附近 `ResetParallelism`），`PvsLeaveJob` 等作为 `IParallelRobustJob` 执行（`PvsSystem.cs:84` 到 `:88`）。
- **物理求解的岛屿结构**：`SharedPhysicsSystem.Island.cs` 有 `MaxIslands = 256` 的 `ObjectPool<List<Entity<PhysicsComponent, TransformComponent>>>`（`:127` 到 `:130`），约束求解按岛屿批量处理；注释引用 Box2D 关于缓存局部性的说明（约束线性迭代、位置/速度放在紧凑临时数组）——不过该文件未见自行创建线程，并行度主要来自 `IParallelManager` 的物理/大气作业。

### 8.3 数据布局与零分配技巧

- **组件存储**：`Dictionary<EntityUid, IComponent>` 虽不是列式存储，但 `EntityQuery<T>` 缓存了字典引用避免每帧按类型查数组（`EntityManager.Components.cs:2086` 起）；热点组件 `MetaData/Transform` 用 `SparseJaggedArray` 按 `uid.Id` 直接寻址（`DenseComponent.cs`、`EntityManager.Components.cs:125`）。
- **原型分发与 `FrozenDictionary`**：事件分发表按原型缓存（`EntityEventBus.Directed.cs:533`），组件/原型名映射启动后冻结（`ComponentFactory.cs:513` 附近的 `ToFrozenDictionary`）。
- **生成计划（EntitySpawnPlan）**：`EntityPrototype.GetLoadPlan`（`EntityPrototype.cs:255`）缓存 `EntitySpawnPlan`，把原型的组件注册表预编译成“组件数组 + 每个组件的序列化数据 + 目标原型链”，使 `LoadEntityFromPlan`（`:320`）在批量生成（地图加载、爆炸碎片、NPC 生成）时无需逐字段解析 YAML。
- **对象复用**：`ArrayPool`、`ObjectPool`、系统字段复用的 `List/HashSet/Queue`（如 `AtmosphereSystem` 的 `_entSet`、`_currentRunAtmosphere`；`PvsSystem` 的 `_toAck` 等），以及 `Stopwatch.Restart` 复用。
- **SIMD**：`System.Numerics.Tensors` 的 `TensorPrimitives.Multiply/Sum` 用于气体摩尔质量/比热/燃料掩码（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Gases.cs:37` 到 `:80`）与 `GasMixture.TotalMoles`（`Content.Shared/Atmos/GasMixture.cs:43` 附近）；`GetBulkTileAtmospherePressures` 批量算压差（`AtmosphereSystem.DeltaPressure.cs`）。
- **避免每 tick 全量计算**：`MetaDataComponent.PauseTime`/`EntityPaused` 让暂停实体被查询跳过；`AutoGenerateComponentPause` 自动平移计时器避免“暂停时仍计时”的特殊判断；`ActiveNPCComponent`/`ActiveDoAfterComponent` 作为活跃集合标记；`MapComponent.MapPaused` 整图暂停（`SharedMapSystem.Pause.cs:20`）；`Dirty` 标记 + `LastModifiedTick` 让网络只同步改动组件（`EntityManager.cs:419` 到 `:462`）。
- **GPU**：本仓库不使用 GPU 做模拟计算；GPU 只用于客户端渲染（内容侧 `.swsl` 着色器 48 个与 `Robust.Client` 渲染后端）。因此“GPU 计算”在本项目不适用，可借鉴的只是其“渲染与模拟分离”：服务器不渲染，客户端只把 PVS 收到的状态插值渲染。

### 8.4 预算与上限一览（真实 cvar 值）

| 子系统 | 预算/上限参数 | 默认值 | 锚点 |
|---|---|---|---|
| 主循环 | `max tickrate` / `MaxQueuedTicks` | 30 TPS / 5 tick | `CVars.cs:368`、`GameLoop.cs:91` |
| 物理 | `physics.target_minimum_tickrate` | 60（每 tick 2 子步） | `CVars.cs:1513`、`SharedPhysicsSystem.cs:150` 到 `:155` |
| 大气 | `atmos.tickrate` / `atmos.max_process_time` / 滞后检查步长 | 15 TPS / 3 ms / 每 30 瓦片 | `CCVars.Atmos.cs:129`、`:123`；`AtmosphereSystem.Processing.cs:24` |
| 大气 Monstermos | `MonstermosTileLimit` / `MonstermosHardTileLimit` | 200 / 2000 瓦片 | `Atmospherics.cs:221`、`:216` |
| 大气兴奋组 | `ExcitedGroupBreakdownCycles` / 最小悬挂量 | 4 周期 / 10% 标准格摩尔 | `Atmospherics.cs:204`、`:154` |
| 爆炸 | `tiles_per_tick` / `max_tick_time` / `single_tick_area_limit` / `max_area` / `max_iterations` | 100 / 7 ms / 400 / π·256² / 500 | `CCVars.Explosion.cs:15`、`:68`、`:100`、`:47`、`:57` |
| 寻路 | 每 tick 请求上限 / 时间上限 | 256 / 3 ms | `Content.Server/NPC/Pathfinding/PathfindingSystem.cs:78`、`:71` |
| HTN | 队列时间片 / 单 Job 上限 / 每 tick NPC 上限 / 规划冷却 | 4 ms / 20 ms / 128 / 0.45 s | `Content.Server/NPC/HTN/HTNSystem.cs:26`、`HTNPlanJob.cs:31`、`CCVars.NPC.cs:8`、`Content.Server/NPC/HTN/HTNComponent.cs:33` |
| PVS | 视野边长 / 优先视野 / 新实体预算 / 重入预算 / 未确认重入上限 / 压缩等级 / 强制 Ack | 25 / 32.5 / 50 / 200 / 250 / ZSTD 3 / 60 tick | `CVars.cs:288`、`:301`、`:316`、`:324`、`:336`、`:348`、`:307` |
| 物理岛屿池 | `MaxIslands` | 256 | `SharedPhysicsSystem.Island.cs:127` |

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 YAML 原型：加载、继承、校验、热重载

- **加载**：`PrototypeManager.LoadDirectory`（`RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.YamlLoad.cs:103`）遍历资源目录中的 `.yml`，用 YAML 解析为 DataNode 树，再按 `[Prototype]` 标注的类型反序列化；每个原型种类可以有独立的继承图（`kindData.Inheritance`，`:446`、`:552`），实体原型的继承图是多根（`IInheritingPrototype`，字段 `Parents`，见 `EntityPrototype.cs:145`），支持 `abstract: true` 的抽象父原型。
- **实体原型字段**：`EntityPrototype`（`EntityPrototype.cs:26`）包含 `ID`、`SetName/SetDesc/SetSuffix`（本地化前的原始键）、`Abstract`、`Parents`、`Components`（`ComponentRegistry`，`:157`）、`Categories`、`PlacementProperties`、`MapSavable`、`HideSpawnMenu` 等。构造函数默认给每个实体塞入 `Transform` 与 `MetaData` 两个组件（`:162`、`:164`）；`ComponentRegistry` 继承 `Dictionary<string, ComponentRegistryEntry>` 并实现 `IEntityLoadContext`（`:484`），因此它既能当原型组件表，又能当地图存档里对某实体的组件覆写上下文。YAML 示例：`Resources/Prototypes/Entities/Objects/Tools/crowbars.yml` 定义抽象父原型 `BaseCrowbar`（含 `Tag`、`MeleeWeapon`、`Tool`、`PhysicalComposition`、`Sprite`、`Clothing`、`Item`），再派生出 `Crowbar`/`CrowbarRed`/`CrowbarGreen` 等，子原型只写出差异字段（如颜色层、存储贴图），继承与字段覆盖由 `[DataField]`+`[AlwaysPushInheritance]`/`[NeverPushInheritance]` 控制。
- **序列化注解体系**：`[DataDefinition]`、`[DataField("name")]`、`[IncludeDataField]`、`[IdDataField]`、自定义 `ITypeSerializer`（如 `ProtoId<T>`、`EntProtoId`、`TimeOffsetSerializer`、`GasArraySerializer`），以及 `ISerializationHooks.AfterDeserialization` 做校验/缓存（如 `ConstructionGraphPrototype` 校验起点、`Solution` 校验）。`Robust.Serialization.Generator` 在编译期为 `[DataDefinition]` 类型生成快速 Copy/Equals/序列化代码（`RobustToolbox/Robust.Serialization.Generator/`），`EntitySpawnPlan` 的 `Generated` 数据即来自这里（`EntityPrototype.cs:370` 的 `serManager.CopyToGenerated(...)`）。
- **校验**：`Content.YAMLLinter`（`Content.YAMLLinter/Program.cs:23`）用 `PoolManager.GetServerClient` 起真实服务端与客户端实例，对 `/Prototypes` 与 `/EnginePrototypes` 调用 `protoMan.ValidateDirectory`（`:90` 到 `:91`）收集字段/类型/引用错误，再用 `protoMan.ValidateStaticFields` 检查 C# 静态字段里的原型 ID 引用（`:104` 附近）；CI 在每次 PR 上构建 Release 后执行（`.github/workflows/yaml-linter.yml:47` 到 `:48`）。另有集成测试 `StaticFieldValidationTest` 验证静态字段校验本身（`Content.IntegrationTests/Tests/Linter/StaticFieldValidationTest.cs:16` 起），以及 `validate-mapfiles.yml`、`validate-rsis.yml` 验证地图与 `.rsi` 元数据。
- **热重载**：`PrototypeManager` 提供 `ReloadPrototypes` 并广播 `PrototypesReloadedEventArgs`（`PrototypeManager.cs:341` 到 `:391`）；系统在初始化时按需订阅并刷新缓存，例如 `DamageableSystem.OnPrototypesReloaded` 重建伤害容器缓存（`DamageableSystem.Events.cs:138` 到 `:160`）、`AtmosphereSystem.OnPrototypesReloaded` 重载贴花与气体反应（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:88` 附近）、`HTNSystem.OnPrototypeLoad` 重建任务域（`Content.Server/NPC/HTN/HTNSystem.cs:69` 起）。热重载要求所有派生缓存都监听 `PrototypesReloadedEventArgs`——这是数据驱动系统的隐性契约，漏订就会读到旧数据。

### 9.2 地图与存档：YAML 实体组 + 原型差异压缩

- **格式**：`EntitySerializer`（`RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:38`）当前 `MapFormatVersion = 7`（`:43`，注释记录了 v3 按原型分组、v5 瓦片 TypeId 从 ushort 改 int、v6 增加元数据等演化），整个序列化上下文实现了 `EntityUid`、`NetEntity`、`MapId` 的自定义节点类型。序列化输出按原型分组：`EntityData` 以 YAML uid 为键存 `MappingDataNode`（`:107`），`Prototypes` 按原型 ID 分组（`:110` 附近）；`PrototypeCache`（`:102`、`:686` 起）缓存“相对于原型而言未改动字段”，避免把原型默认值写进每张地图，从而压缩存档体积并让原型调整自动影响旧地图。
- **保存/加载入口**：`MapLoaderSystem.SerializeEntitiesRecursive`（`RobustToolbox/Robust.Shared/EntitySerialization/Systems/MapLoaderSystem.Save.cs:27`）在序列化前后抛 `BeforeSerializationEvent`/`AfterSerializationEvent`（允许系统修改待存实体或拒绝保存，如 `UnsavedComponentAttribute` 标记的组件不落盘），`TrySaveEntity`、`TrySaveMap`（`:65`、`:117` 起）分别封装实体/地图写入；加载在 `MapLoaderSystem.Load.cs`/`LoadMap.cs`，读入后走 `EntityPrototype.LoadEntity` 的同一套组件反序列化路径，地图实体与网格实体通过 `MapComponent`/`MapGridComponent` 重建瓦片区块（`MapChunkSerializer.cs`）。
- **ID 迁移**：原型改名通过 `Resources/migration.yml` 映射旧实体原型 ID 到新 ID 或 `null`（删除）（文件头注释说明）。这只覆盖实体原型 ID，不覆盖组件字段级迁移；字段级迁移依赖 `[DataField]` 的旧别名/`ISerializationHooks`/自定义 TypeSerializer 容错。[推断] 从 `MapFormatVersion` 注释与 `migration.yml` 的长期追加格式看，地图格式升级与原型 ID 迁移是两套独立机制。
- **存档覆盖范围**：只保存地图/网格/实体及“被 `[DataField]` 标注且未被 `[UnsavedComponent]`/`[Access]` 标记为不可存的组件字段”；运行时缓存（如 `HTNComponent.Plan`，`Content.Server/NPC/HTN/HTNComponent.cs:24` 处有 `// TODO FULL GAME SAVE serialize this?`）、`DoAfterComponent.AwaitedDoAfters`（非 `DataField`）与各类 `System` 的内存状态不落盘。持久化的玩家数据、封禁、偏好等走 `Content.Server.Database`（EF Core，SQLite/Postgres 双模型：`ModelSqlite.cs`、`ModelPostgres.cs`、`Migrations/`）。
- **回放**：`IReplayRecordingManager.RecordServerMessage`（`RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`）在 `EntitySystem.RaiseNetworkEvent(..., recordReplay)`（`EntitySystem.cs:196`）与 `ServerEntityManager.SendSystemNetworkMessage`（`ServerEntityManager.cs:204`）处记录服务器发出的系统消息；`Content.Replay` 提供回放播放客户端。回放记录的是“网络消息流 + 初始状态”，不是确定性重算——与 lockstep 方案不同。

### 9.3 网络同步与序列化

- **状态同步**：服务器每 tick 末把游戏状态以 `MsgState` 发送（`ServerGameStateManager.cs:36` 起注册消息），内部是自研 `NetSerializer`（`Robust.Shared/Serialization` + `NetSerializer` 包）序列化后的字节流，并用 `net.pvs_compress_level=3` 的 ZSTD 压缩；客户端以 `MsgStateAck` 确认，滞后超过 `net.force_ack_threshold=60` tick 时服务器改为可靠发送并强制推进 Ack（`CVars.cs:307` 的量级，详见 `PvsSystem.Ack.cs`）。
- **组件状态**：有两种写法——手写 `ComponentGetState`/`ComponentHandleState` 处理器并用 `ComponentState`/`IComponentDelta` 表示（如 `DamageableComponentState`、`DoAfterComponentState`、`MapGridComponentState`/`DeltaState`）；或写 `[NetworkedComponent, AutoGenerateComponentState]` + `[AutoNetworkedField]` 让生成器产出 `Xxx_AutoState`/`Xxx_AutoDeltaState`。`ComponentNetworkGenerator`（`RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs:15`）支持字段级增量（`fieldDeltas`、`excludeReplays`），并在源码注释承认“这不是增量生成器，以后会修”（文件头 `:12` 的 `// Yes dude I know this source generator isn't incremental, I'll fix it eventually.`）。`ComponentFactory.RegisterNetworkedFields`（`ComponentFactory.cs:196`）另支持最多 32 个字段的位标志增量，`PhysicsComponent` 即用它注册 12 个网络字段（`SharedPhysicsSystem.cs:80` 到 `:96`）。
- **同步粒度**：`Component.NetSyncEnabled` 与 `[DataField("netsync")]`（`Component.cs:29` 到 `:36`）允许原型关闭某组件同步（`BatteryComponent` 注释建议每 tick 变化的电池关闭 netsync 以防每 tick 同步并说明会失去预测，见 `Content.Shared/Power/Components/BatteryComponent.cs:12` 到 `:22`）；`SendOnlyToOwner`/`SessionSpecific` 支持仅发给特定会话（`Component.cs:62` 到 `:66`）。

### 9.4 Mod 与内容包

- 引擎 `ModLoader`（`RobustToolbox/Robust.Shared/ContentPack/ModLoader.cs:21`）按 `ModUpdateLevel` 在 `BaseServer.Update`/`FrameUpdate` 的 PreEngine/PostEngine/FramePreEngine/FramePostEngine 等时机回调 mod 代码（`BaseServer.cs:735` 到 `:781`），并加载内容程序集与资源包；SS14 的 `Content.*` 本身就是引擎加载的“content pack”（`README.md`：防止 fork RobustToolbox，所以用 content pack 的形式加载）。
- 内容层通过 `EntryPoint` 的 `TestingCallbacks`、`ServerModuleTestingCallbacks`（`Content.Server/IoC/ServerModuleTestingCallbacks.cs`）与 `Content.Packaging`（`ClientPackaging.cs`/`ServerPackaging.cs` 生成发布包）支持测试与分发；`Resources/IgnoredPrototypes/` 文件列出要被排除的原型目录，由 `Content.Shared/Entry/EntryPoint.cs:49` 的 `IgnorePrototypes()` 读取。
- 稳定性约定：**引擎 API 与内容 API 都不承诺稳定**——仓库里大量 `[Obsolete]` 与迁移注释（如 `EntitySystem.Get<T>()` 标 `[Obsolete("Either use a dependency...")]`，`EntitySystem.cs` 末尾；`DamageChangedEvent` 被标 `[Obsolete]`，`DamageableSystem.Events.cs:307`），插件/Mod 需跟随主干编译。官方文档站与 `CONTRIBUTING.md` 强调贡献走 PR 与 codebase conventions，而不是对外 API 版本化。

## 10. 表现层与交互/网络

### 10.1 输入与交互的预测化路径

- 客户端输入被编码为输入命令，`ClientGameStateManager` 把命令放入 `_pendingInputs` 队列（`ClientGameStateManager.cs:41`、`:307`），预测期间按 `Tick <= CurTick` 逐条回放；服务器端 `ServerEntityManager` 注册 `MsgInputCmds` 并为每个会话维护按 tick 排序的输入队列，把早到的输入排到 `LastScheduledInputTick` 之后执行（`ServerEntityManager.cs:270` 到 `:305`、`:438` 到 `:454` 的 `InputQueueResult`），并支持冗余输入（`net.input_redundant` 默认 true，`CVars.cs`）抵抗丢包。
- 输入处理器绑定在 `SharedInteractionSystem.Initialize` 中：`CommandBinds.Builder.Bind(EngineKeyFunctions.Use, new PointerInputCmdHandler(HandleUseInteraction))`（`SharedInteractionSystem.cs:112` 到 `:121` 附近）。交互判定（距离、遮挡、手部物品）、`DoAfter` 启动、投掷、拖拽等都在 Shared 中实现，客户端因此可以立即给出反馈，服务器权威结果到达后回滚不一致的部分。

### 10.2 客户端预测与回滚（Client-side Prediction）

预测开关 `net.predict` 默认开启（`CVars.cs:219`，客户端专用 cvar）。核心逻辑在 `ClientGameStateManager`：

1. **预测目标 tick**：每帧（tick 后）计算 `predictionTarget = LastProcessedTick + TargetBufferSize + lagTickCount + PredictTickBias`（`ClientGameStateManager.cs:612` 到 `:615`），其中 `lagTickCount = ceil(TickRate * ping / TimeScale)`，`ping` 取网络往返一半并叠 `PredictLagBias`。`TargetBufferSize = MinBufferSize + BufferSize` 由插值设置决定（`GameStateProcessor.cs:42` 到 `:45`）。
2. **重放**：若 `IsPredictionEnabled`，先置 `PredictionNeedsResetting = true` 并调用 `PredictTicks(predictionTarget)`（`:618` 到 `:620`、`:637`）：在 `_timing.StartPastPredictionArea()` 作用域内，`CurTick` 从上一 tick 循环推进到目标 tick，每个 tick 先应用到期的输入命令与系统网络消息，再 `_entitySystemManager.TickUpdate(TickPeriod, noPredictions: false)`、`ProcessEventQueue()`、`ProcessQueueudDeletions()`（`:637` 到 `:700`）。`ClientGameTiming.InPrediction => !ApplyingState && CurTick > LastRealTick`（`ClientGameTiming.cs:13`）让系统能区分“预测中的未来 tick”与“应用服务器状态的过去 tick”。
3. **主 tick 更新**：预测循环之后，主循环用自己的 `_entities.TickUpdate(...)` 更新当前帧（`:626`），若预测关闭则 `noPredictions: true`，此时 `EntitySystemManager.TickUpdate` 会跳过所有 `UpdatesOutsidePrediction=false` 的系统（`EntitySystemManager.cs:329` 附近）。
4. **回滚（ResetPredictedEntities）**：服务器状态到达时 `ApplyGameState` 先对每个待应用状态调用 `ResetPredictedEntities()`（`ClientGameStateManager.cs:490` 到 `:500`、方法 `:704`）：
   - 先 `TransformSystem.Reset()`（注释自嘲“This is terrible, and I hate it. This also needs to run even when prediction is disabled.”）；
   - 删除所有预测生成的实体（带 `PredictedSpawnComponent` 的查询结果）（`:718` 到 `:730`）；
   - 遍历 `ClientDirtySystem.DirtyEntities`：读取该实体上一次服务器状态（`_processor.TryGetLastServerStates`）；把服务器状态下不存在的预测新增组件移除；对“客户端修改过（`LastModifiedTick > LastRealTick`）”的组件用 `ComponentHandleState` 填回服务器状态并复位 `LastModifiedTick`；把服务器状态下存在但客户端预测删除的组件重新补回（`:733` 到 `:840` 附近）；
   - 例外是在 PVS 外被弄脏的组件通过 `_detachedDirtyComponents` 记录，等实体重新进入视野时再发状态（`:797` 到 `:804`）。
5. **应用状态**：`ApplyGameState(curState, nextState)`（`:435` 到 `:560`）按状态缓冲区计算一次应用几个状态（`StateBufferMergeThreshold` 防抖动），应用前更新 `LastProcessedTick/CurTick`，对 `FromSequence == 0` 的全量状态做 `PartialStateReset`，随后调用 `ApplyGameState` 将状态写入实体与组件（`ComponentHandleState`），最后 `MergeImplicitData()` 处理插值。缺失元数据时请求全量状态（`RequestFullState`，带 1 秒冷却，`PvsSystem.cs:49`）。

这套预测不记录输入历史也不回滚物理世界，而是“**在实体/组件层面保留上一份服务器快照，每 tick 从头重放未确认输入，被服务器状态覆盖的组件由 `ComponentHandleState` 恢复**”。代价是每个可预测组件的状态必须可完整序列化且 `HandleState` 要幂等；收益是几乎全游戏的交互都能零延迟反馈，且不需要为每种动作编写专用预测逻辑。

### 10.3 PVS：按玩家视野裁切实体与分帧预算

- **视野与优先级**：`net.pvs_range=25`（`CVars.cs:288`）是“以客户端视点为中心的正方形边长（世界单位，瓦片 1 单位）”，`net.pvs_priority_range=32.5`（`:301`）给 `MetaDataFlags.PvsPriority` 实体（灯、遮挡器等）更大可见范围，避免玩家移动时明显 pop-in。`net.pv` 总开关 `NetPVS` 关闭时整图发送（`PvsSystem.CullingEnabled`，`PvsSystem.cs:61`）。
- **分块与脏缓冲**：PVS 以 `ChunkEntitySystem.ChunkSize = MapGridComponent.DefaultChunkSize = 16`（`RobustToolbox/Robust.Shared/GameStates/ChunkEntitySystem.cs:29`、`PvsSystem.Chunks.cs:22`）划分可见区块，`PvsSystem` 维护 `Dictionary<PvsChunkLocation, PvsChunk> _chunks` 与脏/净区块列表（`PvsSystem.Chunks.cs:24` 到 `:31`），按玩家位置收集可见区块并在区块脏时重建其包含的实体列表（`UpdateDirtyChunks`，`:44`）。实体脏变更用长度为 20 的环形缓冲（`DirtyBufferSize = 20`，`PvsSystem.cs:47`；`PvsSystem.Dirty.cs:21` 到 `:31`）按 tick 记录 `_addEntities`/`_dirtyEntities`，新实体从 tick 0 的状态生成；客户端确认的 tick 超过 20 就退化为“全当新实体发送”（`PvsSystem.cs:50` 注释警告高延迟客户端会因此压垮预算）。
- **发送预算**：`net.pvs_budget=50` 限制单次状态中“新进入实体”数量，`net.pvs_enter_budget=200` 限制“重新进入视野”的数量，`net.pvs_unacked_enter_budget=250` 限制高延迟客户端未确认的重入实体总量（`CVars.cs:316`、`:324`、`:336` 的注释解释：防止一次列车式爆发让每个未确认状态都重复携带全部新实体）。客户端侧还有 `NetPVSEntityExitBudget=75` 控制每 tick 处理离开实体数量。
- **每 tick 游戏状态流程**：`BaseServer.Update` 末尾调用 `_stateManager.SendGameStateUpdate()`（`BaseServer.cs:764`）→ `ServerGameStateManager.SendGameStateUpdate`（`ServerGameStateManager.cs:65`）筛出 `SessionStatus.InGame` 玩家并调用 `_pvs.SendGameStates(players)`（`:68`）→ `PvsSystem.SendGameStates`（`PvsSystem.cs:202`）：`ProcessDisconnections` → `CacheSessionData` → `BeforeSerializeStates`（更新脏区块与可见集）→ `SerializeStates`（每玩家并行序列化）→ 发送 → `AfterSerializeStates`（清理脏历史）→ `ProcessLeavePvs`（延迟离开的实体队列）。`PvsSystem.Update`（`:194`）本身只做 `ProcessDeletions()`，说明大部分工作挂在“状态发送”而非系统 tick 更新上。
- **强制可见**：`PvsOverrideSystem`（`RobustToolbox/Robust.Server/GameStates/PvsOverrideSystem.cs`）允许临时把实体加入某会话的可见集，例如爆炸系统通过它让爆炸视觉与声音效果被范围内玩家立即收到（`Content.Server/Explosion/EntitySystems/ExplosionSystem.cs:51` 注入，`ExplosionSystem.Processing.cs` 附近使用）。

### 10.4 表现层组织

- 客户端内容有 79 个 `EntitySystem`（`Content.Client/*`）与大量 XAML 界面（402 个 `.xaml`），主要职责是消费同步后的组件状态并驱动 Sprite/Overlay/音频/UI；真正的玩法判断保持在 Shared/Server。`Content.Client/Entry/EntryPoint.cs` 组装状态管理器、视口、样式表、回放播放、调试面板。
- 调试表现：`NetEntityOverlay`、`NetGraphOverlay`、`ClientDirtySystem`（`RobustToolbox/Robust.Client/GameStates/`）用于显示网络实体、脏组件；服务端 `NodeGroupSystem` 的 `NodeVis` 广播需要 `AdminFlags.Debug`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:79`），HTN 调试消息同样要求管理员 Debug 权限（`Content.Server/NPC/HTN/HTNSystem.cs:47`）；大气有 `GasTileOverlaySystem` 与调试命令。
- 离线渲染：`Content.MapRenderer` 可以在不启动服务器的情况下把地图渲染成 PNG（`Content.MapRenderer/Program.cs`、`RenderMap.cs`），用于内容预览与差异检查（CI `build-map-renderer.yml`）。
