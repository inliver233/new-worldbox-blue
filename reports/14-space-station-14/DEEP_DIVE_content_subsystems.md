# Space Station 14 内容子系统实现深挖（第一部分：大气 / 化学 / 电力管线 / 健康身体）

> 对象：`repos/14-space-station-14`（commit `e283f8c306a0e4a610d14007e46834db434040ff`，与主报告一致）。
> 定位：主报告 `REPORT.md` / `ESSENCE.md` 已覆盖全局架构；本文只做**子系统级源码深挖**，补充字段表、公式、分频与预算、复杂度分析、≤30 行关键代码与“可抄/不可抄”判断。第二部分见 `DEEP_DIVE_content_subsystems_part2.md`（预测与网络同步、横向对比、参数总表、迁移清单、锚点索引）。
> 锚点约定：所有 `路径:行号` 均相对仓库根目录；未在源码中直接写出的推论均标注 `[推断]`。全文只读源码，未运行任何构建或测试，所有性能数字为源码常量或作者注释而非实测。

---

## 0. 阅读范围与文件台账

本专项实际用 Read 全文或分段精读的核心文件（共 30 个，另有约 20 个文件做定向 grep 校验）：

| 子系统 | 精读文件（路径相对 `repos/14-space-station-14/`） | 行数 | 提取要点 |
|---|---|---|---|
| 大气 | `Content.Shared/Atmos/GasMixture.cs` | 345 | SIMD 数组混合气、不可变空间气、RemoveRatio |
| 大气 | `Content.Shared/Atmos/TileAtmosphere.cs` | 248 | 瓦片空气槽、Archived/CurrentCycle、AdjacentBits、AirtightData |
| 大气 | `Content.Shared/Atmos/Atmospherics.cs` | 392 | 全部物理常量与阈值（R、CellVolume、气体数 9/12） |
| 大气 | `Content.Shared/Atmos/Components/GridAtmosphereComponent.cs` | 155 | 每网格的大气容器与游标/队列字段 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs` | 128 | 系统入口、资源依赖、1s Exposed 更新 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs` | 846 | 11 阶段跨帧状态机与 3ms 预算 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs` | 380 | Share 扩散、温度交换、Archive、LastShareCheck |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.ExcitedGroup.cs` | 202 | 兴奋组合并/自崩/拆除 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs` | 722 | 区域均衡 BFS、O(n log n)/O(n²)、爆炸失压 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Gases.cs` | 341 | 热容/质量、DivideInto、ReleaseGasTo、PumpGasTo、React |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Hotspot.cs` | 287 | 火点暴露、蔓延、燃烧体积模型 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.HighPressureDelta.cs` | 266 | 高压差推力/抛掷、空间风 |
| 大气 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Superconductivity.cs` | 169 | 瓦片间/向太空的热传导（默认关闭） |
| 大气 | `Content.Server/Atmos/EntitySystems/BarotraumaSystem.cs` | 293 | 气压创伤 1s 轮询与装备抗性 |
| 大气 | `Content.Server/Atmos/Reactions/GasReactionPrototype.cs` 等 3 个 | 70/86/73 | 原型化气体反应与火反应公式 |
| 大气 | `Content.Shared/CCVar/CCVars.Atmos.cs` | 189 | 全部 atmos 可调参数默认值 |
| 管线 | `Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs` | 466 | 节点组重建、flood fill、世代号 |
| 管线 | `Content.Server/NodeContainer/NodeGroups/PipeNet.cs`、`BaseNodeGroup.cs` | 92/85 | 管道网的体积与 `DivideInto` 数据迁移 |
| 管线 | `Content.Server/Atmos/Piping/EntitySystems/AtmosDeviceSystem.cs`、`.../Binary/.../GasPressurePumpSystem.cs` | 156/58 | 设备加入大气与 `AtmosDeviceUpdateEvent` |
| 化学 | `Content.Shared/Chemistry/Components/Solution.cs` | 1034 | List 存储、FixedPoint2、热容脏计数、Split/Remove 算法 |
| 化学 | `Content.Shared/Chemistry/EntitySystems/SharedSolutionContainerSystem.cs`（分段） | 1293 | `UpdateChemicals` 权威路径、状态同步、溢出 |
| 化学 | `Content.Shared/Chemistry/Reaction/ReactionPrototype.cs`、`ChemicalReactionSystem.cs` | 134/308 | 反应原型字段、双索引缓存、迭代上限 20 |
| 化学 | `Content.Shared/Chemistry/Reagent/ReagentPrototype.cs` | 328 | 试剂字段、代谢表、反应表 |
| 化学 | `Content.Shared/Chemistry/Reaction/ReactionMixerSystem.cs` | 155 | DoAfter 搅拌触发反应 |
| 化学 | `Content.Shared/Metabolism/MetabolizerSystem.cs` | 419 | 分阶段代谢、最多 3 种试剂、随机洗牌 |
| 电力 | `Content.Server/Power/Pow3r/PowerState.cs` | 509 | 世代索引存储、Supply/Load/Battery/Network 字段 |
| 电力 | `Content.Server/Power/Pow3r/BatteryRampPegSolver.cs` | 472 | 网络分层并行求解、斜坡爬升算法 |
| 电力 | `Content.Server/Power/Pow3r/PowerSolverShared.cs` | 88 | 斜坡位置推进 |
| 电力 | `Content.Server/Power/EntitySystems/PowerNetSystem.cs` | 601 | 每 tick 求解流程、APC 接收器/电池 |
| 伤害 | `Content.Shared/Damage/DamageSpecifier.cs`、`DamageableSystem.API.cs`、`DamageableSystem.Events.cs`、`DamageableSystem.cs` | 441/465/369/122 | 伤害字典、事件管线、治疗分配 |
| 身体 | `Content.Shared/Body/Systems/BloodstreamSystem.cs`、`BodySystem.cs`、`BodyComponent.cs`、`OrganComponent.cs`、`BodySystem.Relay.cs` | 708/137/22/25/90 | 血液溶液、身体容器、事件中继 |
| 身体 | `Content.Server/Body/Systems/RespiratorSystem.cs`、`Content.Shared/Mobs/Systems/MobThresholdSystem.cs` | 453/463 | 吸气/呼气/窒息循环、状态阈值 |
| 网络 | `RobustToolbox/Robust.Shared/Timing/GameLoop.cs`、`.../GameObjects/EntitySystemManager.cs`（分段）、`.../Input/InputCmdMessage.cs`、`.../CVars.cs`（240–380） | 453/480/230/— | 主循环、系统 tick 顺序、输入命令字段、PVS 常量 |
| 网络 | `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs`、`PvsSystem.Chunks.cs`、`.../Robust.Client/GameStates/ClientGameStateManager.cs`（435–960） | 556/462/2054 | PVS、区块、预测重放与回滚 |
| 网络 | `RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs`（定向）、`Robust.Shared/Analyzers/ComponentNetworkGeneratorAuxiliary.cs` | — | 组件状态源生成器与特性 |

规模数据（本次 `find | wc -l` 实测）：`Content.Server/Atmos` 131 个 C# 文件（17,127 行），`Content.Shared/Atmos` 117 个（9,515 行）；`Content.Server/Power` + `Content.Server/NodeContainer` 85 个文件（Power 约 7,647 行 + NodeContainer 约 1,401 行）；`Content.Shared/Chemistry` + `Content.Server/Chemistry` + `Content.Shared/Metabolism` 114 个文件（仅 Chemistry 两处约 9,989 行）；`Content.Shared/Damage` + `Content.Shared/Body` + `Content.Server/Body` + `Content.Server/Medical` 126 个文件（约 9,336 行核心子集）。

---

## PART 1 大气系统（Atmospherics）

### 1.1 架构分层

大气由三层组成，边界非常清晰（这也是它能被单独压进 3ms 预算的前提）：

1. **数据层（Shared）**：`GasMixture`（任意体积的混合气）、`TileAtmosphere`（单个网格瓦片的空气槽及其缓存）、`GridAtmosphereComponent`（挂在地图网格实体上的容器组件）。所有这些类型的构造函数都带 `[Access(typeof(SharedAtmosphereSystem), ...)]`，外部系统只能通过 API 访问（`Content.Shared/Atmos/GasMixture.cs:23-25`、`Content.Shared/Atmos/TileAtmosphere.cs:11`、`Content.Shared/Atmos/Components/GridAtmosphereComponent.cs:13-14`）——用 C# 访问修饰做“数据所有权”约束。
2. **服务层（Server）**：`AtmosphereSystem` 是一个 `partial class`，按职责拆成 11 个文件：`Processing`（调度）、`LINDA`（扩散）、`Monstermos`（区域均衡/失压）、`ExcitedGroup`（兴奋组）、`Hotspot`（火）、`Gases`（气体工具与反应入口）、`HighPressureDelta`（空间风）、`DeltaPressure` / `HighPressureDelta`（压力伤害）、`Superconductivity`（热传导）、`GridAtmosphere` / `Map` / `API`（初始化与查询）。它是全仓库最大的单系统之一。
3. **设备与管道层**：`Content.Server/Atmos/Piping/**` 的泵/阀/混合器/通风口，以及 `AtmosphereSystem` 管的 `AtmosDevices` 集合。每个设备通过 `AtmosDeviceComponent` 注册到所在网格，并在 `AtmosDevices` 阶段的 `AtmosDeviceUpdateEvent` 中被驱动（`Content.Server/Atmos/Piping/EntitySystems/AtmosDeviceSystem.cs:35-62`、`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:583-618`）。

`AtmosphereSystem.Initialize` 声明 `UpdatesAfter.Add(typeof(NodeGroupSystem))`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:60`），因为管道网络的拓扑（`PipeNet`）由 `NodeGroupSystem` 维护，大气必须在节点组重建之后再处理设备。

### 1.2 核心数据结构字段表

**表 1-1 `GasMixture`（`Content.Shared/Atmos/GasMixture.cs`）**

| 字段/属性 | 类型 | 语义 | 布局与选型原因 | 锚点 |
|---|---|---|---|---|
| `Moles` | `float[]`，长度 `AdjustedNumberOfGases`=12 | 9 种气体的摩尔数；末尾补 3 个 0 | 定长小数组，配 `TensorPrimitives`（.NET SIMD `Span<float>`）做向量化求和/乘/减；12 = 9 向上取整到 4 的倍数（`Atmospherics.cs:226-232`） | `GasMixture.cs:25` |
| `_temperature` | `float` | 开尔文温度，默认 `TCMB`=2.7K | 私有字段，setter 里 clamp 到 `[TCMB, Tmax=262144]` 并 `Assert(!NaN)` | `:29-31`、`:60-69` |
| `Volume` | `float` | 容积（升），默认 0 | 理想气体状态方程分母；瓦片默认 `CellVolume`=2500L | `:71-73`、`Atmospherics.cs:66` |
| `Immutable` | `bool` | 不可变标记：真空/太空瓦片共用 `SpaceGas` 单例 | 用私有 setter + `MarkImmutable()`，所有写操作先查 `Immutable` 直接返回，避免复制出大量空间空气 | `:33-34`、`:106-109`、`:129` |
| `ReactionResults` | `readonly float[]` 初始 `{0f}` | 反应效果写入的“副产物结果槽”（如 `GasReaction.Fire` 的燃烧量） | 由 `Hotspot` 读取来决定火势增长 | `:36-40` |
| `TotalMoles` | 计算属性 | `TensorPrimitives.Sum(Moles)` | `AggressiveInlining`；O(12) SIMD | `:43-47` |
| `Pressure` | 计算属性 | `TotalMoles * R * Temperature / Volume`（kPa） | 不缓存，按需计算；`R = 8.314462618` | `:50-57`、`Atmospherics.cs:15` |

关键方法：`AdjustMoles` 用 `ref var moles = ref Moles[gasId]` 就地改并 `MathF.Max(..., 0)`，注释明确“必须 clamp，否则浮点 x-x 可能出现负零”（`:140-152`）；`Remove(amount)` 转 `RemoveRatio(amount / TotalMoles)`，内部 `Moles.CopyTo` + `TensorPrimitives.Multiply/Subtract`，再逐项把低于 `GasMinMoles=5e-8` 的残量清零（`:160-198`、`:132`）；`RemoveVolume(vol)` = `RemoveRatio(vol / Volume)`（`:200-203`）；`Clone()` 对 `Immutable` 直接返回 `this`（`:308-320`）。

**表 1-2 `TileAtmosphere`（`Content.Shared/Atmos/TileAtmosphere.cs`）——每网格每瓦片一份**

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Air` / `AirArchived` | `GasMixture?` | 当前空气 / 上一周期归档副本（LINDA 顺序无关的核心） | `:146`、`:154` |
| `ArchivedCycle` / `CurrentCycle` | `int` | 归档与处理周期号，用于 `已归档/已处理` 幂等判断 | `:20`、`:27` |
| `AdjacentTiles` | `readonly TileAtmosphere?[4]` | 固定 4 邻接缓存（N/S/E/W 顺序） | `:86` |
| `AdjacentBits` | `AtmosDirection`（位掩码） | 该瓦片与邻居双向可流通的方向位 | `:93` |
| `AirtightData` | struct | 气密实体缓存（阻挡方向、`NoAirWhenBlocked`、`FixVacuum`） | `:205` |
| `MonstermosInfo` | struct（4 个 float 方向分量+若干字段） | 区域均衡的临时 scratch，把计算状态放瓦片上避免字典 | `:100`、`MonstermosInfo.cs:6-103` |
| `Hotspot` | struct | 火点（Valid/SkippedFirstProcess/Bypassing/Temperature/Volume/State） | `:106`、`Hotspot.cs:7-56` |
| `ExcitedGroup` | 引用 | 所属兴奋组 | `:138`、`ExcitedGroup.cs:12-43` |
| `Temperature` / `HeatCapacity` / `ThermalConductivity` | `float` | 瓦片实体（地板/墙）自身的热学参数，**不是气体温度**（超导用） | `:35`、`:58`、`:65` |
| `PressureDifference` / `PressureDirection` / `PressureSpecificTarget` | float/enum/引用 | 本轮压力差与风向（空间风/失压） | `:50`、`:113`、`:43` |
| `LastShare` | `float` | LINDA 单次分享的绝对摩尔量，用于兴奋组冷却 | `:162` |
| `MapAtmosphere` / `Space` / `NoGridTile` / `TrimQueued` / `Excited` | `bool` | 地图大气暴露、太空、网格外幽灵瓦片、裁剪入队、活跃标记 | `:185`/`:77`/`:193`/`:199`/`:71` |
| `GridIndex` / `GridIndices` | `EntityUid` / `Vector2i` | 所属网格与坐标 | `:126`、`:132` |

**表 1-3 `GridAtmosphereComponent`（`Content.Shared/Atmos/Components/GridAtmosphereComponent.cs`）——每网格一份**

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Tiles` | `Dictionary<Vector2i, TileAtmosphere>`（初容量 1000） | 坐标→瓦片主索引 | `:52` |
| `MapTiles` | `HashSet<TileAtmosphere>` | 暴露于地图大气的瓦片 | `:55` |
| `ActiveTiles` | `HashSet<TileAtmosphere>` | 需处理（兴奋）瓦片集合——**慢频+活跃集合** | `:58` |
| `ExcitedGroups` | `HashSet<ExcitedGroup>` | 兴奋组集合 | `:64` |
| `HotspotTiles` / `SuperconductivityTiles` / `HighPressureDelta` | `HashSet<TileAtmosphere>` | 火/超导/高压差工作集 | `:70`、`:76`、`:82` |
| `DeltaPressureEntities` + `DeltaPressureEntityLookup` + `DeltaPressureCursor` | `List<Entity<...>>` + `Dictionary<EntityUid,int>` + `int` | 可并行处理的压力伤害实体列表；列表顺序做数组、字典做 O(1) 查找/删除；游标支持跨 tick 续跑 | `:97-112` |
| `DeltaPressureDamageResults` | `ConcurrentQueue<...>` | 并行任务只计算结果，回主线程再扣血（避免并发改 ECS） | `:118` |
| `PipeNets` / `AtmosDevices` | `HashSet<...>` | 本网格管道网与设备 | `:121`、`:124` |
| `CurrentRunTiles` / `CurrentRunExcitedGroups` / `CurrentRunPipeNet` / `CurrentRunAtmosDevices` / `CurrentRunInvalidatedTiles` | `Queue<T>` | **跨帧游标队列**：阶段开始时把集合并入队列，预算用尽时剩余项留在队列里，下个 tick `ProcessingPaused=true` 时不再重灌队列，直接续跑 | `:127-142` |
| `InvalidatedCoords` | `HashSet<Vector2i>` | 待重新验证的脏瓦片坐标（事件驱动） | `:139` |
| `Timer` / `UpdateCounter`（初值 1） / `State` / `ProcessingPaused` | float/int/enum/bool | 节拍累加器、全局周期号（防重复处理）、状态机当前阶段、暂停续跑标记 | `:39`、`:48`、`:154`、`:31` |

> 设计要点：`UpdateCounter` 注释明确“默认不能设为 0，否则会破坏开局大气”（`:45-48`），因为大量阶段用 `ArchivedCycle < UpdateCounter` 与 `LastCycle >= cycleNum` 做“本周期是否已处理”的幂等判断。

### 1.3 更新调度：慢频 + 毫秒预算 + 跨帧状态机

`AtmosphereSystem.Update(frameTime)` 每次主线程 tick 调用，做三件事（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:98-122`）：`UpdateProcessing(frameTime)`（网格大气状态机）、`UpdateHighPressure(frameTime)`（被空间风抛起实体的 2 秒后复位节流）、以及每 `ExposedUpdateDelay=1f` 秒对全量 `AtmosExposedComponent` 实体派发 `AtmosExposedUpdateEvent`（让暴露物按局部空气温度/压力做更新）。

**状态机整体结构**（`AtmosphereSystem.Processing.cs:620-821`）：

1. `UpdateProcessing` 先 `_simulationStopwatch.Restart()`。若上一帧没有暂停（`!_simulationPaused`），重新用 `EntityQueryEnumerator<GridAtmosphereComponent, GasTileOverlayComponent, MapGridComponent, TransformComponent>()` 收集所有网格到 `_currentRunAtmosphere` 列表，并把游标 `_currentRunAtmosphereIndex` 归零；否则沿用上次的列表和游标。
2. 先把 `_simulationPaused = true`（保守假设），遍历剩余网格；每个网格调用 `ProcessAtmosphere`，返回三种状态：`Return`（预算耗尽，直接 `return`，游标保留）、`Continue`（该网格完成一个阶段，继续下一个网格/下一阶段）、`Finished`（`UpdateCounter++`）。
3. 全部跑完才把 `_simulationPaused = false`（`:671`）。

单个网格的节拍由 `atmosphere.Timer += frameTime; if (Timer < AtmosTime) return Continue; Timer -= AtmosTime;`（`:690-696`）控制：`AtmosTime = 1 / AtmosTickRate`，默认 `AtmosTickRate=15` TPS → 约 66.7ms 一次，且用减法保留余量（不漏拍）。`AtmosMaxProcessTime` 默认 3ms（`Content.Shared/CCVar/CCVars.Atmos.cs:122-129`）。

**表 1-4 状态机阶段（`AtmosphereProcessingState`）**

| # | 阶段 | 方法 | 数据源（每轮重灌队列） | 跳过条件（CVar） | 关键锚点 |
|---|---|---|---|---|---|
| 1 | `Revalidate` | `ProcessRevalidate` | `InvalidatedCoords`（增量，清空后重填） | 无 | `Processing.cs:56-105` |
| 2 | `TileEqualize` | `ProcessTileEqualize` | `ActiveTiles` | `!MonstermosEqualization` 则直接跳到 `ActiveTiles` | `:295-318`、`:712-714` |
| 3 | `ActiveTiles` | `ProcessActiveTiles` → `ProcessCell` | `ActiveTiles` | 无 | `:320-344` |
| 4 | `ExcitedGroups` | `ProcessExcitedGroups` | `ExcitedGroups` | `!ExcitedGroups` 跳到 `HighPressureDelta` | `:346-383`、`:735` |
| 5 | `HighPressureDelta` | `ProcessHighPressureDelta` | `HighPressureDelta` | 无（说明：即使关闭空间风也要跑，用于音效） | `:385-414` |
| 6 | `DeltaPressure` | `ProcessDeltaPressure` | `DeltaPressureEntities`（游标切片，非队列） | `!DeltaPressureDamage` 跳 `Hotspots` | `:472-531`、`:755-757` |
| 7 | `Hotspots` | `ProcessHotspots` | `HotspotTiles` | 无 | `:416-440` |
| 8 | `Superconductivity` | `ProcessSuperconductivity` | `SuperconductivityTiles` | `!Superconduction` 跳 `PipeNet` | `:442-464`、`:780-782` |
| 9 | `PipeNet` | `ProcessPipeNets` | `PipeNets` | 无 | `:533-562` |
| 10 | `AtmosDevices` | `ProcessAtmosDevices` | `AtmosDevices` | 无 | `:583-618` |
| → | 回到 `Revalidate` | — | — | — | `:812` |

**预算检查粒度**：每个循环里 `LagCheckIterations = 30`（失效瓦片验证阶段是 `InvalidCoordinatesLagCheckIterations = 50`），即每处理 30 个对象才读一次 `_simulationStopwatch.Elapsed.TotalMilliseconds >= AtmosMaxProcessTime`（`:24-29`、`:94-100`、`:306-314`、`:332-340` 等）。这是“毫秒上限 + 批检查”的经典折中：减少高精度时钟读取，代价是单次最多多超 30 个对象的耗时。

**一个值得注意的副作用**：`RealAtmosTime()`（`:569-581`）把实际设备感知周期算成 `有效阶段数 × AtmosTime`，因为设备只在最后一个阶段被更新，而某些阶段关闭后整个状态机跑完一圈更快。`AtmosDeviceUpdateEvent` 携带这个值（`:600`），泵/通风口等按它换算“每秒流量”。

**“一个网格的阶段没跑完，同一帧内不重跑其他网格”**：`ProcessAtmosphere` 中每个阶段完成都 `return AtmosphereProcessingCompletionState.Continue`，让外层 for 继续**下一个网格**（`_currentRunAtmosphereIndex++`），也就是说同一帧里会尽量把每个网格各推进一个阶段，而不是把一个网格的 11 个阶段一口气跑完——公平性优先于延迟。`[推断]` 这也意味着单网格的整个周期至少横跨 11 个 tick（约 0.73s@15TPS，若某阶段跨帧则更久），与 `RealAtmosTime` 的实际时间一致。

### 1.4 LINDA 扩散算法：顺序无关的 FEA 近似

`ProcessCell`（`AtmosphereSystem.LINDA.cs:11-115`）是“活跃瓦片”阶段的核心：

1. 没有空气（`Air == null`，被气密墙完全挡住）的瓦片直接 `RemoveActiveTile`。
2. 若 `tile.ArchivedCycle < fireCount` 则 `Archive(tile, fireCount)`：把 `Air` 克隆进 `AirArchived` 并记录 `ArchivedCycle`（`:117-126`）。源码注释直接标注：**“这是 LINDA 中极其大的热点，占其约 1/5 时间；请把 GasMixture 做成 struct 或用 InlineArray”**（`:121-122`）。
3. 对 4 个有 `AdjacentBits` 的邻居：若邻居本周期没归档先归档；之后二选一——若双方都在兴奋组中且组不同则 `ExcitedGroupMerge`（小组并入大组）并标记分享；否则 `CompareExchange(tile, enemyTile)` 判断是否存在“足够移动的摩尔差或温差”，有则把邻居加入活跃集合并为两者建立/加入兴奋组。
4. 需要分享时调用 `Share(tile, enemyTile, adjacentTileLength)`；若未启用 Monstermos，则把返回的压力差记到 `ConsiderPressureDifference`（空间风/失压用）。
5. 循环后 `React(tile.Air, tile)`（气体反应入口）+ `InvalidateVisuals`；若温度超过 `MinimumTemperatureStartSuperConduction = T20C + 400`（693.15K）且开启超导则考虑加入超导集合；否则在有兴奋组时移除活跃标记。

**`Share` 的数学**（`:215-321`）：对每种气体

```
delta_i = (receiver.Moles[i] - sharer.Moles[i]) / (adjacentTiles + 1)
if |delta_i| >= GasMinMoles: receiver.Moles[i] -= delta_i; sharer.Moles[i] += delta_i
```

——这就是显式的有限元/松弛迭代：每个瓦片向邻居移动“差值除以（可流通邻居数 + 1）”的比例，因此**所有瓦片空气逐步收敛到均衡**，但每个周期只走一步；源码注释开玩笑说“时间步其实是周期步，周期跑得越快均衡越快”。同时累加 `heatCapacityToSharer/heatCapacitySharerToThis`（按 `delta_i * GasMolarHeatCapacities[i]`）并更新两边温度，使**两瓦片系统总热能不变**；当温度差超过 `MinimumTemperatureDeltaToConsider = 0.01K` 时再额外做一次 `TemperatureShare(..., OpenHeatTransferCoefficient = 0.4f)` 的显式热传导（`:326-351`）。

压力差返回值用归档值计算（`:313-320`）：

```
ΔP = ((T_recv * (n_recv + movedMoles)) - (T_shar * (n_shar - movedMoles))) * R / receiver.Volume
```

其中 `movedMoles` 是有符号净移动量（`delta_i` 求和）。源码里有两条 `TODO ATMOS`：Share 应按 deltaTime 而非 per cycle 做时间步；空气从 receiver 流向 sharer 时没有考虑 receiver 侧的邻接瓦片数（`:217-219`）。底部还有一条吐槽注释，指出后面的“移动量不足早退”逻辑与 HighPressureDelta 里的检查重复（`:304-305`）。

**兴奋组（Excited Groups）的作用**：`ProcessCell` 会把相邻的活跃瓦片合并成一个 `ExcitedGroup`。每轮 `ProcessExcitedGroups` 阶段给所有组 `BreakdownCooldown++` 与 `DismantleCooldown++`（`Processing.cs:361-369`）：

- 超过 `ExcitedGroupBreakdownCycles = 4` → `ExcitedGroupSelfBreakdown`：把组内所有 `Air` 合并成 `combined`、乘 `1/tileSize`、再 `CopyFrom` 到每个瓦片，相当于做一次**全组平均化**（`ExcitedGroup.cs:112-162`）；若开启 `ExcitedGroupsSpaceIsAllConsuming` 且组内任一是太空瓦片，合并结果直接清空（`:140-147`）。
- 超过 `ExcitedGroupsDismantleCycles = 16` → `DeactivateGroupTiles`：不做均衡，直接把所有瓦片踢出活跃集（`:170-179`）。
- 每次 `Share` 后 `LastShareCheck`：若单次移动量 `> MinimumAirToSuspend`（标准空气摩尔数 × 0.1）就重置冷却；若只 `> MinimumMolesDeltaToMove`（标准摩尔 × 0.001）则把 `DismantleCooldown = 0`（`LINDA.cs:128-149`、`Atmospherics.cs:144-169`）。

`CompareExchange`（`Gases.cs:259-281`）是该优化的门控：只要任一气体 `|Δmoles| > MinimumMolesDeltaToMove` 且 `Δ > moles * MinimumAirRatioToMove` 就返回对应气体索引；否则若总摩尔够大且温差 `> MinimumTemperatureDeltaToSuspend = 4K` 返回 `TemperatureExchange`；否则 `NoExchange`。

### 1.5 Monstermos：区域均衡与爆炸性失压

`EqualizePressureInZone`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:29-371`）是每个“活跃瓦片”在 `TileEqualize` 阶段做的一次**区域级**均衡（而非 LINDA 的成对松弛）：

1. 先用 `MonstermosInfo.LastCycle >= cycleNum` 防止同一周期重复处理（`:34-35`），并快速检查四个邻居是否存在 `> MinimumMolesDeltaToMove` 的总摩尔差，否则直接标记并返回（`:42-59`）。
2. **有限上限 BFS**：`_equalizeTiles` 是长度 `MonstermosHardTileLimit = 2000` 的预分配数组（`:21`），从当前瓦片开始做泛洪，最多收集 2000 个瓦片；只对前 `MonstermosTileLimit = 200` 个瓦片计入 `totalMoles` 并实际参与均衡（`:67-116`）。若泛洪遇到 `adj.Space && MonstermosDepressurization`，立刻改为调用 `ExplosivelyDepressurize` 并返回（`:92-98`）。
3. 计算区域平均摩尔 `averageMoles = totalMoles / tileCount`，把每个瓦片的 `MoleDelta = moles - average` 分为给气者（>0）与受气者（≤0）两个预分配数组（`:118-135`）。
4. **O(n log n) 快路径**：当 `giverTilesLength > log2(tileCount)` 且 `takerTilesLength > log2(tileCount)` 时，先按 `MoleDelta` 排序（`Array.Sort` + 专用比较器 `TileAtmosphereComparer`，`:143`、`:705-720`），然后从大到小把每块多余气体平均分给它“尚未完成（FastDone=false）”的可流通邻居；如果某块把多余量分给了已完成或其它区域的邻居，后续慢路径会兜底（`:137-197`）。注释写明这是“有失败概率但能避免 O(n²) 的 O(n log n) 尝试”。
5. **O(n²) 慢路径兜底**：选择 giver/taker 中较少的一侧作为根，对每个根做 BFS（最多 200 个瓦片，`_equalizeQueue`），沿路径把 `MoleDelta` 从源搬到汇，然后在队列上**逆序**回传 `CurrentTransferAmount` 到源端，保证“财富从根沿树搬运”是 O(n²) 而不是 O(n³)（`:199-336`，注释 `:256`）。
6. `FinalizeEq` 对每个瓦片按方向表执行实际 `Merge(other.Air, tile.Air.Remove(amount))`（`Remove(amount)` 超过总摩尔时会递归向邻居“借气” `FinalizeEqNeighbors`，`:614-665`）。
7. 最后检查邻接瓦片是否 `CompareExchange != NoExchange`，是则重新加入活跃集合（`:344-364`），并清空全部预分配数组。

**爆炸性失压 `ExplosivelyDepressurize`**（`:373-574`）：以当前瓦片为起点 BFS 泛洪（上限 2000），途中 `ConsiderFirelocks` 会触发火警门关闭并即时刷新气密数据（`:576-612`）；随后从太空瓦片出发向房间内做第二遍泛洪，记录每个瓦片的前驱方向；最后**逆序**（从房间最深处向破口）把空气逐格“抽”向破口并排入太空：

```
sum = tile.Air.TotalMoles * SpacingEscapeRatio(0.15)
if sum < SpacingMinGas(2.0) → 取 min(SpacingMinGas, totalMoles)   // 收尾加速
if sum + 流入量 > SpacingMaxWind(500) → 限流到 SpacingMaxWind - 流入量
ReleaseGasTo(tile.Air, otherTile.Air, sum)   // 90%
ReleaseGasTo(otherTile2.Air, null, sum*0.3f) // 30% 直接排入太空（合计 120% 由邻居补回）
```

（`:500-541`、`CCVars.Atmos.cs:73-89`）。温度按 `T *= 0.9 + 0.1 * (剩余摩尔/原摩尔)` 递减，最后清空时温度设为 `TCMB`（`:534-550`）。开启 `AtmosGridImpulse` 时还按移除总摩尔给网格施加线/角冲量（`:556-565`，注释承认数值是拍的 TODO）；开启 `MonstermosRipTiles` 时按 `clamp(0.01 + sum/SpacingMaxWind*0.3, 0.003, 0.3)` 概率撬地板（`:694-703`）。`AdjustEqMovement` 里留着“null 瓦片/邻接瓦片”的日志与堆栈打印（`:674-688`），说明这条路径历史上踩过空引用坑。

### 1.6 气体反应与火点（Hotspot）

**反应原型 `GasReactionPrototype`**（`Content.Server/Atmos/Reactions/GasReactionPrototype.cs`）：`MinimumRequirements`（按气体的长度 9 数组）、`MinimumTemperatureRequirement`（默认 `TCMB`）、`MaximumTemperatureRequirement`（默认 `float.MaxValue`）、`MinimumEnergyRequirement`、`Priority`、`effects`（`List<IGasReactionEffect>`，C# 数据定义类型，YAML 直接组合效果）。`CacheGases()` 在启动与 `GasReactionPrototype` 重载时按 `Priority` **降序**排序为数组（`AtmosphereSystem.Gases.cs:28-32`）。

`React(mixture, holder)`（`Gases.cs:284-318`）每个有反应的瓦片/管道每周期调用一次：遍历已排序反应；先查能量（`GetThermalEnergy = 热容 × 温度`）与温度上下限，再查每种气体是否满足最低摩尔；满足则 `prototype.React(mixture, holder, this, HeatScale)`，若结果含 `StopReactions` 位就停。

**等离子火 `PlasmaFireReaction`**（`PlasmaFireReaction.cs`）：温度在 `PlasmaMinimumBurnTemperature = T0C+100` 与 `PlasmaUpperTemperature = T0C+1370` 之间线性插值出 `temperatureScale`（`:23-29`）；`oxygenBurnRate = 1.4 - temperatureScale`；按氧/等离子比算超饱和 `supersaturation = clamp((ratio - 96/3)/(96 - 32), 0, 1)`（`Atmospherics.cs:244-245`）。燃烧速率取 `min(plasma, oxygen/oxygenBurnRate)` 后扣除等离子与氧，按超饱和比例把副产物分配给氚与二氧化碳（`:53-59`）；释放 `FirePlasmaEnergyReleased = 160e3 J/mol` 并**除以 `heatScale`** 防止加速倍率导致温升爆炸（`:61-62`），最后用 `(oldT*oldC + E)/newC` 更新温度，温升超过 `FireMinimumTemperatureToExist` 时调用 `HotspotExpose`（`:67-81`）。氚火 `TritiumFireReaction` 结构类似，并带有防单罐核弹的 `MinimumTritiumOxyburnEnergy = 143000` 门槛与“历史遗留 TODO：辐射脉冲”（`TritiumFireReaction.cs:22-45`）。

**火点（Hotspot）**：`Hotspot` 是放在 `TileAtmosphere` 上的 struct；`ProcessHotspot` 在 `Hotspots` 阶段运行（`Hotspot.cs:58-177`）：无效火点移出集合；温度低于 `FireMinimumTemperatureToExist = T0C+100`、体积≤1、无空气或不具备可燃/助燃组合则熄灭；否则 `PerformHotspotExposure`（`:251-286`）——若火势体积已达到瓦片空气体积的 95% 就 `Bypassing`，直接用整瓦片空气反应；否则按当前火势体积 `RemoveVolume` 取一部分空气、设成火点温度后反应再把剩余 `Merge` 回去；读取 `ReactionResults[(byte)GasReaction.Fire] * FireGrowthRate(40000)` 作为下一轮体积。`Bypassing` 后状态=3，在瓦片上叠加最多 4 个 `burnt` 贴花，并按 `Air.Temperature * FireSpreadRadiosityScale(0.85)` 向邻格 `HotspotExpose`（初体积 `CellVolume/4`）。音效用全局 `_hotspotSoundCooldown` 每 200 个周期才播一次（`:43`、`:160-174`），避免每个火点都发声。

`GasMixture` 的 `ReactionResults` 长度只有 1，因此同一 `GasMixture` 实例在反应时是**非线程安全**的，这也是大气整体串行 + 并行只用于 `DeltaPressure` 顶层只读计算的原因之一（见 1.7）。

### 1.7 压力伤害与热传导

- **气压创伤 `BarotraumaSystem`**：每 `UpdateTimer = 1f` 秒遍历所有 `BarotraumaComponent + DamageableComponent`（`BarotraumaSystem.cs:24`、`:201-291`）。先累计已受的 `barotrauma.Damage` 类型伤害，超过 `MaxDamage = 200` 就跳过；读取所在混合物压力并夹到 ≥1；`<= WarningLowPressure(50)` 用 `GetFeltLowPressure`，`>= WarningHighPressure(385)` 用 `GetFeltHighPressure`——两者都按装备槽（默认头+外衣）中“最弱部件”的 `(环境压力+修正)×倍率` 计算（`:72-156`）。低压迫害直接施加 `Damage * LowPressureDamage(4)`；高压按 `min(((P/550)-1)*4, MaxHighPressureDamage=4)` 缩放（`Atmospherics.cs:308-341`）。`RefreshPressureImmunity` 通过 `RefreshPressureImmunityEvent` 查询免疫（`:161-169`）。
- **压差伤害 `ProcessDeltaPressure`**（`Processing.cs:472-531`）：按 `DeltaPressureParallelProcessPerIteration=1000` 个一批、`DeltaPressureParallelBatchSize=10` 一作业（`CCVars.Atmos.cs:179-188`）丢给 `_parallel.ProcessNow(job, toProcess)`。作业内对每个 `DeltaPressureEntity` 只读空气并计算 `DeltaPressureDamageResult`，写回 `ConcurrentQueue`；主线程再出队调用 `PerformDamage`。并行期间失效的实体进入 `_deltaPressureInvalidEntityQueue`，稍后统一移除（`:523-528`）。这是全仓库“并行只做无共享写纯计算”的典型样例。
- **空间风 `HighPressureDelta`**：`ExperiencePressureDifference`（`HighPressureDelta.cs:198-265`）：`maxForce = sqrt(ΔP) * 2.25`；有抗性时按 `|ΔP/抗性*100 - 100|` 算移动概率并 `_random.Prob`；动态刚体要求 `maxForce >= MoveResist*MoveForcePushRatio`，静态物体则更高门槛；超过 `ThrowForce` 后按 `Throw`/`Push` 两个不同分母换算冲量，并用 `SpaceWindMaxVelocity(30) * mass` 与 `SpaceWindMaxPushForce(20)` 做安全上限。若启用 Monstermos，还会沿 `PressureDirection` 走 3 格平滑出风方向（`:137-153`，注释“3 是魔法数：够绕拐角但不会掉头”）。被抛起的生物进入 `_activePressures` 集合，2 秒后由 `UpdateHighPressure` 恢复碰撞层与 `BodyStatus.OnGround`（`:31-81`）。`SpaceWind` 默认 `false`（`CCVars.Atmos.cs:10-11`）。
- **超导 `Superconduct`**（`Superconductivity.cs`）：默认关闭（`CCVars.Atmos.cs:95-96` 注释直言“superconduction is awful”）。`ProcessCell` 中只有空气温度 > `T20C+400` 才尝试加入超导集合（`LINDA.cs:109-111`）；超导阶段对每个瓦片向邻格做 `TemperatureShare`（气-气用 `WindowHeatTransferCoefficient=0.1`，气-固/固-固走不同路径），并向太空按 `HeatCapacityVacuum=7000` 辐射散热（`Superconductivity.cs:124-167`）。低于 `T20C+80` 后退出集合（`:84-91`）。

### 1.8 大气参数与常量表（默认值）

| 常量 | 值 | 位置 | 作用 |
|---|---|---|---|
| `R` | 8.314462618 | `Atmospherics.cs:15` | 理想气体常数 kPa·L/(K·mol) |
| `CellVolume` / `BreathVolume` | 2500 L / 0.5 L | `:66`、`:69` | 瓦片容积、单次呼气量（`BreathPercentage = 0.0002`） |
| `MolesCellStandard` | `OneAtmosphere*CellVolume/(T20C*R)` ≈ 104 mol | `:77` | 标准瓦片摩尔基准，很多阈值由此派生 |
| `TCMB` / `T0C` / `T20C` / `Tmax` | 2.7 / 273.15 / 293.15 / 262144 K | `:36-61` | 温度边界 |
| `GasMinMoles` | 5e-8 | `:132` | 残量清零阈值 |
| `MinimumAirRatioToSuspend` / `ToMove` | 0.1 / 0.001 | `:144`、`:149` | 兴奋组冷却与 `CompareExchange` 门限比例 |
| `MinimumTemperatureDeltaToConsider` / `ToSuspend` / `ToMove` | 0.01 / 4 / 5 K | `:174-179`、`:162` | 温度传导/交换/风判定 |
| `ExcitedGroupBreakdownCycles` / `DismantleCycles` | 4 / 16 | `:204`、`:209` | 兴奋组平均化与解散周期 |
| `MonstermosTileLimit` / `HardTileLimit` | 200 / 2000 | `:216`、`:221` | 均衡参与上限 / 泛洪硬上限 |
| `TotalNumberOfGases` / `AdjustedNumberOfGases` | 9 / 12 | `:226`、`:232` | 气体枚举数 / SIMD 对齐数组长度 |
| `FireMinimumTemperatureToExist` / `ToSpread` / `FireGrowthRate` | 373.15 / 423.15 K / 40000 | `:238-242` | 火点存在/蔓延/体积增长 |
| `HazardHighPressure` / `WarningHighPressure` / `HazardLowPressure` / `WarningLowPressure` | 550 / 385 / 20 / 50 kPa | `:308-323` | 压力告警与伤害阈值 |
| `PressureDamageCoefficient` / `MaxHighPressureDamage` / `LowPressureDamage` | 4 / 4 / 4 | `:329-341` | 压力伤害公式 |
| `OpenHeatTransferCoefficient` / `WindowHeatTransferCoefficient` | 0.4 / 0.1 | `:134`、`:343` | 气体/穿过窗户的热传导系数 |
| `HeatCapacityVacuum` / `SpaceHeatCapacity` | 7000 / 7000 | `:139`、`:197` | “让太空真的冷”的假热容 hack |
| `MaxOutputPressure` / `MaxTransferRate` | 4500 kPa / 200 L/s | `:366-371` | 泵与设备上限 |
| `atmos.tickrate` / `max_process_time` / `speedup` / `heat_scale` | 15 TPS / 3 ms / 8× / 8× | `CCVars.Atmos.cs:122-154` | 调度与时间加速 |
| `atmos.mmos_spacing_speed` / `mmos_min_gas` / `mmos_max_wind` | 0.15 / 2.0 / 500 | `CCVars.Atmos.cs:73-89` | 爆炸失压每步逃逸比例/下限/限流 |
| `atmos.space_wind*` | 默认关；除数 15/2500；最大速度 30；最大推力 20 | `CCVars.Atmos.cs:10-37` | 空间风 |

### 1.9 复杂度与优化手法

- **活跃集合 + 兴奋组**：静止/已均衡的瓦片不在 `ActiveTiles` 中，全图只有“正在扩散”的区域被处理；兴奋组把“附近已基本均衡的活跃瓦片”在 4/16 个周期后聚合平均或直接解散，避免 LINDA 每周期搬运微小气体（`ExcitedGroup.cs:11-25` 顶部注释自述）。
- **预分配 scratch 数组**：Monstermos 的 6 个固定数组在系统字段上分配一次，阶段结束 `Array.Clear` 复用（`Monstermos.cs:21-27`、`:366-370`）；`QueueRunTiles` 每轮 `Clear()+EnsureCapacity(count)` 复用 `Queue`（`Processing.cs:282-293`）。
- **SIMD**：`GasMixture` 的总摩尔、压力、`RemoveRatio`、`Multiply`、`GetMass`、`GetHeatCapacity`、`IsMixtureFuel/Oxidizer` 均走 `TensorPrimitives`（`GasMixture.cs:46,181-183`、`Gases.cs:41-75`）。
- **临时零分配**：`GetMass`/`GetHeatCapacityCalculation` 用 `stackalloc float[moles.Length]` 做中间缓冲（`Gases.cs:41`、`:57`）。
- **复杂度等级**：LINDA 单瓦片 O(相邻数 × 12)；Monstermos 每区域 O(n log n)（快路径成功时）或 O(n²)（最坏），n ≤ 200，另加 2000 的 BFS 硬上限；爆炸失压 O(N) 两遍泛洪（N ≤ 2000）。
- **已知代价**：每瓦片 `Archive` 分配新 `GasMixture`（1/5 耗时 TODO）；`Tiles` 是 `Dictionary<Vector2i, TileAtmosphere>`，每个瓦片还有多个 `HashSet` 成员关系，内存和缓存局部性都不佳；`GasMixture` 是 class（引用），`TileAtmosphere` 也是 class，`[推断]` 在大型地图上 GC 压力与指针追逐是主要瓶颈，这也是作者注释想改 struct/InlineArray 的原因。

### 1.10 迁移到 WorldBox-like 与避坑

**值得抄**：
1. **“活跃集合 + 慢频 + 毫秒预算 + 跨帧阶段机”**：把大气换成 WorldBox 风格的气候/温度/湿度/污染场，同样可用 15–20Hz、每帧 2–3ms、每 30 个瓦片查一次时钟、`Queue` 游标续跑、阶段顺序 `Revalidate → Equalize → Active → Excited → Devices`。
2. **归档快照让迭代顺序无关**：`AirArchived` 保证即使瓦片处理顺序变化（例如并行或集合遍历顺序变化），结果一致——对需要确定性和回放的网格模拟非常有价值。`[推断]` 若把每格读取改为 `Archived` 快照写回 `current`，甚至可以按瓦片并行分布。
3. **区域级均衡与局部松弛二选一**：LINDA 适合“连续介质的微小扩散”，Monstermos 适合“大区域一次性找平/失压”；WorldBox 的“文明/生态扩散”可以照搬 O(n log n) 快路径 + 有限 BFS + 硬上限 200/2000 的思路。
4. **兴奋组冷却值本身是启发式**：4 周期平均、16 周期解散、单次移动量超过 10% 标准量才续命，用 3 个数字取代了昂贵的“是否已收敛”判定。

**避坑**：
- 不要在每个元素上 `new` 数据对象（`Archive` 的 TODO 就是活教材）；用值类型 + `ArrayPool`/`InlineArray`。
- 不要用 `HashSet` 作为每帧主遍历容器做大量增删——`ActiveTiles` 的增删在 `ProcessCell` 中很频繁；`[推断]` 可以改为密集索引/位图 + 重建。
- 不要把并行写成“共享 ECS 写”：`ProcessDeltaPressure` 的模式是“读快照→纯计算→结果队列→主线程应用”。
- 不要把全局物理单位混用：`gas` 用 kPa+L+mol，而 `Barotrauma` 公式、`space wind` 除数、`GridImpulse` 各自拍脑袋，源码里多处 `TODO` 承认；自研项目应一开始统一 SI 并写文档。
- `ProcessAtmosphere` 每阶段都返回 `Continue`（跳到下一网格），且 `UpdateProcessing` 每帧都从头枚举全部 `GridAtmosphereComponent`——网格数多时 `[推断]` 枚举本身是固定开销，WorldBox 真有成百上千个“子网格/岛屿”时应改成脏网格列表。

---

## PART 2 化学 / 试剂系统（Chemistry & Metabolism）

### 2.1 架构分层

- **数据层**：`ReagentPrototype`（试剂定义，YAML 原型，可继承）、`ReactionPrototype`（反应定义）、`Solution`（POCO 溶液，挂在 `SolutionComponent` 实体上，由 `SolutionManagerComponent` 管理多个具名溶液）、`ReagentQuantity`/`ReagentId`（试剂 + 数据）。
- **系统层（全在 Shared）**：`ChemicalReactionSystem`（反应缓存与执行）、`SharedSolutionContainerSystem`（溶液容器 API、网络状态、溢出、外观）、`ReactionMixerSystem`（搅拌 DoAfter）、`MetabolizerSystem`（代谢，全端预测）、`InjectorSystem`、`SolutionTransferSystem`（未精读）。
- **服务端扩展**：`ChemMasterSystem`、`ReagentDispenserSystem`、`SolutionHeaterSystem`、`VaporSystem`、`TileReactions`、`SolutionInjectOnEventSystem`。

关键事实：整个反应与代谢核心在 `Content.Shared`，客户端也能预测反应与代谢；反应/代谢中所有随机都用 `SharedRandomExtensions.PredictedRandom/Prob` 基于 `(tick, netEntity, origin)` 生成确定性随机（`MetabolizerSystem.cs:180`、`BloodstreamSystem.cs:229`）。

### 2.2 核心数据结构字段表

**表 2-1 `ReagentPrototype`（`Content.Shared/Chemistry/Reagent/ReagentPrototype.cs`）**

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `ID` / `Name` / `Description` / `PhysicalDescription` | string/LocId | 标识与本地化 | `:29-54` |
| `Group` | string | 试剂分组（默认 "Unknown"） | `:38` |
| `Parents` / `Abstract` | string[]/bool | 原型继承（`IInheritingPrototype`），`Metabolisms` 标 `AlwaysPushInheritance` | `:41-45`、`:172-173` |
| `SpecificHeat` | float（默认 1.0） | 比热，用于溶液热容与温度计算 | `:107` |
| `BoilingPoint` / `MeltingPoint` | float? | 相变阈值（元数据） | `:110`、`:113` |
| `SlipData` / `EvaporationSpeed` / `Absorbent` / `Fizziness` / `Viscosity` / `Friction` | 多种 | 泼溅/蒸发/拖地/气泡/减速等物理表现开关 | `:131-164` |
| `WorksOnTheDead` | bool | 死亡后是否仍生效 | `:170` |
| `Metabolisms` | `ReagentMetabolisms?` | 按 `MetabolismStagePrototype` 索引的代谢表 | `:173`、`:264-269` |
| `ReactiveEffects` | `Dictionary<ReactiveGroupPrototype, ReactiveReagentEffectEntry>?` | 与表面/实体接触时触发的效果组 | `:176` |
| `TileReactions` | `List<ITileReaction>`（仅服务端） | 落地瓦片反应（源码 TODO 自述“工作不正常、消耗过快”） | `:178-179`、`:190` |
| `PlantMetabolisms` | `List<EntityEffect>` | 植物代谢 | `:181-182` |
| `PricePerUnit` / `FootstepSound` / `Flavor` 等 | — | 经济与表现 | `:185-188` |

`ReagentEffectsEntry`（`:271-300`）：`MetabolismRate`（默认 `FixedPoint2.New(0.5f)`，每代谢周期消耗量）、`Effects`（`EntityEffect[]`，数据驱动效果数组）、`Metabolites`（`Dictionary<试剂, 比例>`，代谢产物转移比例）。`ReactiveReagentEffectEntry`：`Methods`（`ReactionMethod` 集合）+ `Effects`（`:319-327`）。

**表 2-2 `ReactionPrototype`（`Content.Shared/Chemistry/Reaction/ReactionPrototype.cs`）**

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Reactants` | `Dictionary<ProtoId<ReagentPrototype>, ReactantInfo>` | 反应物与最小量；`ReactantInfo(Amount, Catalyst)`，`Catalyst=true` 不消耗 | `:27`、`:130-133` |
| `Products` | `Dictionary<ProtoId<ReagentPrototype>, FixedPoint2>` | 产物与单位系数 | `:63` |
| `MinimumTemperature` / `MaximumTemperature` | float（0 / +∞） | 温度窗口 | `:39`、`:51` |
| `ConserveEnergy` | bool（默认 true） | 反应后按热容保持总热能（`T = E / newCapacity`） | `:45`、`ChemicalReactionSystem.cs:173,203-208` |
| `MixingCategories` | `List<ProtoId<MixingCategoryPrototype>>?` | 要求容器具备的搅拌类别 | `:57` |
| `Effects` | `EntityEffect[]` | 触发时施加的实体效果（按 `unitReactions` 缩放） | `:68`、`:222` |
| `Quantized` | bool | 只能按整数倍反应；不足则不反应；对催化剂也要求足量 | `:83`、`ChemicalReactionSystem.cs:158-159` |
| `Priority` | int | 反应顺序（越大越先）；相同优先级再按“产物少者先”减少溢出丢产品，最后按 ID 字典序 | `:89-90`、`:106-121` |
| `Source` / `Impact` / `Sound` / `Extension` | — | 图鉴分类、审计级别、音效、自定义扩展（如泡沫/烟雾产物） | `:33`、`:74-77`、`:100-101` |
| `CompareTo` | `IComparable` | 用于 `SortedSet<ReactionPrototype>` | `:106-121` |

**表 2-3 `Solution`（`Content.Shared/Chemistry/Components/Solution.cs`）**

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Contents` | `List<ReagentQuantity>`（初始容量 2） | 试剂列表；注释明确“List 的增删比字典快，contains 稍慢” | `:19-22`、`:124` |
| `Volume` | `FixedPoint2` | 总容积（毫单位，定点数避免浮点漂移） | `:28` |
| `MaxVolume` | `FixedPoint2`（0=初始化时等于当前体积） | 容量上限；多数方法忽略它，由系统层负责 | `:34-39` |
| `CanReact` | bool（默认 true） | 是否在该容器内检查反应 | `:47` |
| `Temperature` | float（默认 293.15K） | 溶液温度 | `:59` |
| `_heatCapacity` / `_heatCapacityDirty` / `_heatCapacityUpdateCounter` | 缓存 | 热容脏标记 + 每 15 次增量更新强制重算一次抵消浮点漂移 | `:72-114` |

`ReagentQuantity` 由 `ReagentId(Prototype, List<ReagentData>?) + Quantity` 组成；`ReagentData` 可携带 DNA 等元数据（`BloodstreamSystem.cs:135-151`）。

### 2.3 反应缓存、触发条件与执行

`ChemicalReactionSystem.InitializeReactionCache`（`ChemicalReactionSystem.cs:56-79`）在启动与 `ReactionPrototype` 重载时构建两个 `FrozenDictionary`：

- `_reactionsSingle`：**只按每个反应的第一种反应物**建索引，用于在溶液变更时枚举“可能发生的反应”初始候选集（`FullyReactSolution` 用，`:276-281`）。
- `_reactions`：按每个反应的全部反应物建索引，用于反应产生新产物后把“新产物作为反应物的反应”并入候选集（`:261-265`）。

`FullyReactSolution`（`:273-292`）：先由溶液现有 `Contents` 查 `_reactionsSingle` 并 `UnionWith` 到 `SortedSet<ReactionPrototype>`；然后最多循环 `MaxReactionIterations = 20`（`:26`）次，每轮 `ProcessReactions` 只执行排序后**第一个**可发生的反应，成功后把其产物关联的反应并入集合继续——用有序集合 + 单次一个反应来保证优先级语义；20 轮还停不下来就打 `Log.Error`（`:291`）。

`CanReact`（`:98-162`）依次检查：温度窗口 → 搅拌类别（`mixerComponent == null && reaction.MixingCategories != null` 直接拒绝；否则要求 `ReactionTypes` 是要求的超集）→ `ReactionAttemptEvent`（可被宿主取消，如 `BloodstreamSystem` 用它禁止在血液里生成实体或泡沫/烟雾，`:153-191`）→ 对每个反应物算 `unitReactions = quantity / coefficient` 取最小值（催化剂只要求存在，或 `Quantized` 时要求足量）→ 若 `Quantized` 则取整。

`PerformReaction`（`:168-213`）：记录 `energy = ConserveEnergy ? solution.GetThermalEnergy(ProtoMan) : 0`；移除非催化剂反应物；生成产物列表（若有 `Extension` 先 `Extension.React(consumed, products)`——例如把多余产物替换为泡沫/烟雾生成）；添加产物；若守恒能量则 `Temperature = energy / GetHeatCapacity()`；最后 `OnReaction` 记录管理员日志、`ApplyEffects(soln, reaction.Effects, unitReactions)` 并在服务端播放音效。

注意 `ProcessReactions` 的 `break`：一轮只执行一个反应，然后由外层再尝试——这带来 `O(20 × 候选反应 × 反应物数 × Contents)` 的复杂度；候选集通常很小（数条），但若把全仓库数百条反应都塞进同一溶液，单次 `UpdateChemicals` 会明显变慢。

### 2.4 `Solution` 的容器操作与数值细节

- **添加 `AddReagent`**：已有同 `ReagentId` 则就地累加，否则 `Contents.Add`；每次 `Volume += quantity` 并置 `_heatCapacityDirty` 或走 `AddReagent(proto, id, qty)` 的增量式 `_heatCapacity += qty * proto.SpecificHeat` + `CheckRecalculateHeatCapacity()`（每 15 次强制重算）（`Solution.cs:379-433`）。带温度的重载先按热能加权求新温度再写入（`:425-433`）。`ValidateSolution()` 在 DEBUG 下断言“Volume 等于各分量之和、无 ≤0 试剂、无重复 ID、热容缓存与重算一致”（`:189-212`）——很强的不变量自检。
- **移除 `RemoveReagent`**：先扫描 `Contents` 找到所有匹配（可忽略 `ReagentData`）并记下总量；按 `toRemove.Quantity * curQuantity / totalRemoveVolume` 比例拆分，用 `long` 乘除 + `FixedPoint2.FromCents((int)split)` 向“多拿”方向舍入；数量清零项用 `RemoveSwap`（`preserveOrder` 时用 `RemoveAt`）；返回实际移除量（`:533-603`）。
- **分割 `SplitSolution(toTake)`**：从后往前遍历（配 `RemoveSwap`），`split = remaining * quantity / effVol`，累减 `remaining` 与 `effVol`，最终 `newSolution.Volume = origVol - Volume`（`:734-795`）。`RemoveSolution` 是同一算法但丢弃结果（`:801-846`）。
- **合并 `AddSolution`**：若温差不大（`CloseTo`）直接合并内容并累加热容；否则先重算两方热容、用 `totalEnergy = C1*T1 + C2*T2` 加权温度（`:848-900`）。
- **颜色混合 `GetColorWithout`**：按体积加权逐步 `Color.InterpolateBetween`（`:902-943`）。
- 已知 TODO：热管理区域顶部写着“能量守恒不完善，等 HeatContainers 重写”（`:788`）。

**`SharedSolutionContainerSystem.UpdateChemicals`**（`SharedSolutionContainerSystem.cs:403-427`）是全系统的**权威变更入口**：

```csharp
public void UpdateChemicals(Entity<SolutionComponent> solution, bool needsReactionsProcessing = true, ReactionMixerComponent? mixerComponent = null)
{
    if (needsReactionsProcessing && solution.Comp.Solution.CanReact)
        ChemicalReactionSystem.FullyReactSolution(solution, mixerComponent);

    var overflow = solution.Comp.Solution.Volume - solution.Comp.Solution.MaxVolume;
    if (overflow > FixedPoint2.Zero)
    {
        var split = solution.Comp.Solution.SplitSolution(overflow);
        var overflowEv = new SolutionOverflowEvent(split);
        RaiseLocalEvent(solution, ref overflowEv);
    }

    var owner = GetSolutionOwner(solution);
    var changedEv = new SolutionChangedEvent(solution);
    RaiseLocalEvent(owner, ref changedEv);
    Dirty(solution);

    if (Timing.ApplyingState)
        return;

    UpdateAppearance(owner, solution);
}
```

要点：反应 → 裁剪溢出（`SolutionOverflowEvent` 让监听者处理洒出的部分）→ 向“解决方案所有者”（容器内在 `SolutionManagerComponent` 的宿主）派发 `SolutionChangedEvent` → `Dirty(solution)` 触发网络同步 → 非状态应用期才更新外观。方法注释说“本系统 90% 的代码在做‘保证每次都调用 UpdateChemicals’，剩下 10% 才是这个方法本身”（`:397-399`）——即所有读写 API（`TryAddReagent`、`RemoveReagent`、`SetTemperature`、`TryMixAndOverflow` 等）末尾都会调它，热路径上反应检查是主要成本。

**网络状态**：`OnSolutionGetState` 直接发整个 `Solution`（`SolutionComponentState(Id, Solution)`）；客户端 `OnSolutionHandleState` 克隆状态、无条件派发 `SolutionChangedEvent` 更新 UI、并把包含它的 `SolutionManagerComponent.Solutions[Id]` 指回该实体（`:105-126`）。即溶液同步是**整对象全量**而非字段 delta。

**搅拌触发**：`ReactionMixerSystem` 订阅 `UseInHandEvent`/`AfterInteractEvent`/`ShakeEvent`，通过 `DoAfter`（`TimeToMix`，带 `NeedHand/BreakOnDamage/BreakOnDropItem/BreakOnHandChange/BreakOnMove` 条件）等待后调用 `TryMix` → `UpdateChemicals(solutionEnt, true, mixer)`（`ReactionMixerSystem.cs:24-27`、`:43-60`、`:135-154`）。`AfterInteractEvent` 上声明 `before: [typeof(IngestionSystem)]`，保证“先搅拌再喝”。

### 2.5 代谢（MetabolizerSystem）

**表 2-4 `MetabolizerComponent` 与 `MetabolismSolutionEntry`（`Content.Shared/Metabolism/MetabolizerComponent.cs`）**

| 字段 | 默认 | 语义 | 锚点 |
|---|---|---|---|
| `UpdateInterval` | 1s | 代谢周期 | `:27` |
| `UpdateIntervalMultiplier` / `AdjustedUpdateInterval` | 1.0 / 乘积 | 新陈代谢加速（被 `RushedMetabolismStatusEffect` 等通过 `ApplyMetabolicMultiplierEvent` 修改） | `:33-39` |
| `Solutions` | `Dictionary<MetabolismStagePrototype, MetabolismSolutionEntry>` | 每个代谢阶段对应哪个溶液 | `:47` |
| `Stages` | `List<ProtoId<MetabolismStagePrototype>>` | 处理阶段顺序 | `:102` |
| `MaxReagentsProcessable` | 3 | 单次最多处理几种试剂（防止富集血浆拖慢性能） | `:96` |
| `SolutionName` / `SolutionOnBody` | — | 溶液在器官上还是身体上 | `:112-121` |
| `MetabolizeAll` / `TransferRate` / `TransferEfficacy` / `TransferSolutionName` | false / 0.25 / 1 / null | 一次全代谢；或按速率转运到“代谢产物溶液”（如血液→尿液）及转化效率 | `:127-151` |

`MetabolizerSystem.Update`（`MetabolizerSystem.cs:85-101`）按 `CurTime >= NextUpdate` 轮询每个 `MetabolizerComponent`，`NextUpdate += AdjustedUpdateInterval`，调用 `TryMetabolize` 后 `Dirty`。`TryMetabolizeStage`（`:154-298`）流程：

1. 超过 `MaxReagentsProcessable` 提前返回；没有对应阶段溶液返回。
2. 复制 `solution.Contents.ToList()`（不直接改原列表），派发 `MetabolismExclusionEvent` 收集“被排除的试剂”（`BloodstreamSystem` 把血液参考成分全部排除，这样不会“代谢掉自己的血”，`:314-321`）。
3. **确定性随机洗牌**：`SharedRandomExtensions.PredictedRandom(tick, GetNetEntity(organ), GetNetEntity(owner)).Shuffle(list)`（`:180-181`），避免按字母序/插入序导致的“只有前 3 种能被代谢”偏差——因为上限是 3，洗牌既公平又保持两端预测一致。
4. 对每种试剂：若没有该阶段的 `Metabolisms` 条目，则按 `TransferRate` 转运到 `TransferSolution` 或每周期移除 1 单位；否则取 `rate = MetabolizeAll ? quantity : entry.MetabolismRate`，`mostToRemove = Clamp(rate, 0, quantity)`，`scale = mostToRemove / rate`（非全代谢时=1）。死亡且 `!WorksOnTheDead` 时跳过效果但仍移除试剂。
5. 遍历 `entry.Effects`：`scale < effect.MinScale` 跳过；`rand.NextFloat() >= effect.Probability` 跳过；`Conditions` 不满足跳过（`CanMetabolizeEffect` 对 `MetabolizerTypeCondition` 查器官、`ReagentCondition` 查溶液、其余查身体，`:321-347`）；然后按效果类型分派——`ModifyLungGas` 作用于器官、`AdjustReagent` 作用于溶液并标脏、其余作用于身体。
6. 移除 `mostToRemove` 并把 `reagentsProcessed++`；若有 `Metabolites` 表则按比例把代谢物加进 `transferSolution`。
7. 只要溶液有变就调用 `UpdateChemicals(solutionEntity)`；转运溶液有变也调用。**即代谢也会触发化学反应**（例如代谢产物与血液中的试剂继续反应），且因 `UpdateChemicals` 会检查反应，代谢与反应构成两层循环。

一个直接可见的问题：`MetabolizerSystem.Update` 每帧枚举所有 `MetabolizerComponent`；对每个到期器官按阶段遍历并复制 `Contents` 列表。`[推断]` 玩家有多个器官（每个都有 `MetabolizerComponent`）时，单次代谢循环的对象数是“身体数 × 器官数”，而注释中的 `MaxReagentsProcessable=3` 只限制试剂数、不限制实体数。

### 2.6 复杂度、优化与迁移

- 反应索引 `FrozenDictionary` 是不可变读优化结构（.NET 8+），读比普通字典略快且线程安全；每次原型热重载重建。
- `Solution` 用 `List` + 线性查找是有意取舍（`Solution.cs:19-20` 注释）：典型溶液只有 1–3 种试剂，`RemoveSwap` 让删除 O(1)。
- 所有数量用 `FixedPoint2`（百分位定点）避免浮点误差导致“水 100.00001 单位”和存档不一致；性能上 `FixedPoint2` 运算被称为“有点繁琐”（`DamageSpecifier.cs:400-401` 的注释）。
- **可迁移**：WorldBox 的“元素/药剂/毒物”可以用同款“原型 + 效果数组 + 条件数组 + 按反应物索引”的数据驱动结构；溶液的“容器=实体、由 System 统一入口 `UpdateChemicals`”模式可以直接用于“资源袋/城市库存/炼金锅”。
- **避坑**：① 反应迭代上限 20 只解决了死循环，不解决“20 轮内反应不收敛”的响亮报错噪音——新项目应区分“震荡反应”与“正常长链”；② 整对象同步 `Solution` 在有大量容器的多人场景会浪费带宽（WorldBox 单机无所谓，但存档/回放可用演进版本 delta）；③ `Metabolism` 的 `PredictedRandom` 以 `(tick, organ, owner)` 为种子，改 tick 率或跨 tick 重放时结果会变——`[推断]` 自研若要回放，应把随机种子绑定到命令序号而非 `CurTick`；④ `TileReactions` 被作者自己标为不可用，别照搬“落地即反应”的用法。

---

## PART 3 电力网络与管线（Power & NodeContainer & Piping）

### 3.1 分层总览

电力和管道共用同一套 **NodeContainer** 基础设施：

```
实体组件（PowerConsumer/Supplier/Battery/ApcPowerReceiver/各 PipeNode）
   └─ NodeContainerComponent 持有多个 Node（按名字 Inlet/Outlet/...）
         └─ NodeGroupSystem 在“节点变化”时批量 flood fill → 形成 NodeGroup（PowerNet / ApcNet / PipeNet）
               ├─ PowerNet/ApcNet → 把 Load/Supply/Battery 的 NodeId 挂进 Pow3r 的 PowerState.Network
               └─ PipeNet → 持有 GasMixture，每大气周期 React 一次
```

- `BaseNodeGroup` 只保存 `Nodes` 列表、`GroupId`、`NetId`、`Remaking/Removed` 标志（`Content.Server/NodeContainer/NodeGroups/BaseNodeGroup.cs:10-43`）。
- `NodeGroupSystem`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs`）是拓扑维护者；`PowerNetSystem` 和 `AtmosphereSystem` 都 `UpdatesAfter.Add(typeof(NodeGroupSystem))`（`PowerNetSystem.cs:43`、`AtmosphereSystem.cs:60`），保证“先修拓扑，再求解/推进”。
- 注意共享目录：`Content.Server/Atmos/Piping/**` 与 `Content.Server/NodeContainer/**` 共同实现管道；`PipeNet` 在 `NodeContainer/NodeGroups/PipeNet.cs`，而 `IPipeNet` 在 Shared。

### 3.2 电力数据结构字段表

**表 3-1 世代索引 `NodeId` / `GenIdStorage<T>`（`Content.Server/Power/Pow3r/PowerState.cs`）**

| 成员 | 语义 | 锚点 |
|---|---|---|
| `NodeId { int Index; int Generation; long Combined }` | 64 位打包：低 32 位数组下标、高 32 位世代 | `:26-43` |
| `Slot { int NextSlot; int Generation; T Value; }` | 空闲槽用单向链表串联；占用槽 `NextSlot=-1` | `:245-253` |
| `_nextFree` | 空闲链表头；`int.MaxValue` 表示满需扩容 | `:104-107` |
| `this[NodeId id]` | `get`：数组一次加载 + 世代比较，O(1)、比 Dictionary 快 | `:112-123` |
| `Allocate(out NodeId id)` / `Free(NodeId id)` | 弹头分配；释放时 `Generation++` 并把槽挂回空闲链表，旧句柄访问直接 `KeyNotFound`（防 use-after-free） | `:180-211` |
| `Values` 枚举器 | 线性扫描整个数组、按 `NextSlot < 0` 过滤占用槽——稀疏时低效（注释自述） | `:84-102`、`:287-330` |

作者注释把优缺点说得很清楚（`:86-102`）：O(1) 解析、下标可缓存；不能缩容、稀疏浪费空间、没有稀疏迭代优化。这正是 ECS 里“带世代句柄的槽位分配器”的教科书实现，也是把 ECS 实体句柄（同样带世代）映射到纯数据数组的桥。

**表 3-2 Pow3r 节点与网络（`PowerState.cs:347-507`）**

| 类型 | 关键字段 | 语义 |
|---|---|---|
| `Supply` | `MaxSupply`、`SupplyRampRate=5000`、`SupplyRampTolerance=5000`、`CurrentSupply`、`SupplyRampTarget`、`SupplyRampPosition`、`AvailableSupply`、`LinkedNetwork` | 发电机：当前出力受“斜坡位置+容差”限制 |
| `Load` | `DesiredPower`、`ReceivingPower`、`LinkedNetwork` | 负载：按 `ReceivingPower` 判定是否供电 |
| `Battery` | `Capacity`、`MaxChargeRate`、`MaxSupply`、`SupplyRampTolerance=5000`、`SupplyRampRate=5000`、`Efficiency=1`、`CurrentStorage`、`CurrentSupply`、`CurrentReceiving`、`SupplyRampPosition/Target`、`LinkedNetworkCharging/Discharging`、`SupplyingMarked/LoadingMarked`、`MaxEffectiveSupply`、`LoadingNetworkDemand` | 电池同时是“网络的负载（充电端口）”和“网络的电源（放电端口）”，链接两个不同网络——因此它是网络图层级的唯一跨层依赖 |
| `Network` | `Supplies`、`Loads`、`BatteryLoads`、`BatterySupplies`（均为 `List<NodeId>`）、`LastCombinedLoad/Supply/MaxSupply`、`Height` | 一个电网（或 APC 网）的成员索引列表与上一 tick 统计 |

`PowerNet`（`Content.Server/Power/NodeGroups/PowerNet.cs:26-29`）另有 `Chargers`/`Dischargers`（`BatteryChargerComponent`/`BatteryDischargerComponent`），在增删时 `QueueNetworkReconnect`；`AfterRemake` 里 `DestroyPowerNet` 释放 `Network` 槽（`:37-42`）。`ApcNet` 在 `Content.Server/Power/NodeGroups/ApcNet.cs`（未精读，只通过 `PowerNetSystem` 使用其 `Apcs` 列表）。

### 3.3 拓扑维护：`NodeGroupSystem` 的批处理重建

所有拓扑变更（节点删除、锚定/旋转导致可连接性变化、组重做请求）只做入队：

- 三个队列：`_toRemake`、`_toReflood`、`_toRemove`（`NodeGroupSystem.cs:34-37`）。
- `QueueRemakeGroup`：若未标记则加入 `_toRemake`，对其所有节点 `QueueReflood`，空组直接从 `_nodeGroups` 移除（`:99-116`）。
- `QueueReflood`：按 `node.FlaggedForFlood` 去重（`:118-125`）。
- `PauseUpdating` 为 `true` 时 `Update` 什么都不做（`:142-151`）；注释说明这是给“大爆炸把网格撕碎时”避免无意义重建用的（`:49-56`）。它是单 bool，而不是引用计数（`[推断]` 两个同时发生的事件互相恢复会出错）。

`DoGroupUpdates`（`:160-287`）一次 Update 内完成整个重建：

1. 处理 `_toRemove`：从组里 `RemoveNode` 并请求重做该组。
2. 对 `_toRemake` 再 `QueueRemakeGroup` 一遍（确保其节点都进入 reflood）。
3. `_gen += 1`（全局代数）。
4. 遍历 `_toReflood`：`ClearReachableIfNecessary(node)` 用 `UndirectGen != _gen` 清空并标记；对每个 `GetCompatibleNodes(node)` 双向建立 `ReachableNodes` 边（`node.ReachableNodes.Add(compatible); compatible.ReachableNodes.Add(node)`，`:227-228`）；若邻居属于一个“已完成（Remaking==false）”的旧组，则把旧组也拉入 `_toRemake` 并 reflood。
5. 对每个 `_toReflood` 节点，若 `FloodGen != _gen` 则 `FloodFillNode`（显式栈）得到连通分量，`InitGroup` 新建组：工厂按 `NodeGroupID` 建类型、`Initialize`（PowerNet 这里会在 `PowerNetSystem` 分配 Network 槽；PipeNet 会注册到网格大气并初始容积）、依次设置 `groupNode.NodeGroup` 与 `NetId`、`LoadNodes` 累加 `PipeNet.Air.Volume`（`PipeNet.cs:40-49`）。
6. 对 `_toRemake` 的旧组：按“新组”对旧节点分组，标记 `Removed=true`，调用 `AfterRemake(newGrouped)` —— `PipeNet.AfterRemake` 把旧 `Air` 用 `DivideInto(Air, newAir)` 按各新组体积比例分配（`PipeNet.cs:64-76`、`AtmosphereSystem.Gases.cs:101-140`），`PowerNet.AfterRemake` 释放旧 `Network` 槽；然后移出 `_nodeGroups`。
7. 汇总新组涉及的所有实体，逐个派发 `NodeGroupsRebuilt`（`:270-284`），供设备刷新外观等。
8. 调试日志输出耗时、新组数与处理节点数（`:286`）。

复杂度：每个被 reflood 的节点只遍历一次邻接（`GetCompatibleNodes`），整体 O(V+E)（常数是网格格子查询）；`_gen` 版本号避免了每次重建都清零 `ReachableNodes`/`FloodGen`（`ClearReachableIfNecessary` 只在世代不符时清，`:289-296`）。这是“脏队列 + 世代号 + 显式栈 flood fill + 旧组数据迁移（`AfterRemake`）”四件套，完全可以直接迁移到 WorldBox 的“道路/运河/电网/贸易路线连通分量”维护。

**管道网络的数值更新**：`PipeNet.Update()` 在大气的 `PipeNet` 阶段被调用，只做 `_atmosphereSystem?.React(Air, this)`（`PipeNet.cs:35-38`）——即每个管道网每大气周期只跑一次气体反应（不是每 tick 扩散）。管道网的体积是节点体积之和，节点被删除时 `Air.Multiply(1 - pipe.Volume / Air.Volume); Air.Volume -= pipe.Volume` 按比例丢弃那部分空气（`:51-62`）。`PipeNet.Air` 没有温度/压力扩散，仅靠设备（泵/阀/混合器）搬运。

### 3.4 电力求解器：`BatteryRampPegSolver`

`PowerNetSystem.Update(frameTime)`（`PowerNetSystem.cs:276-297`）每服务器 tick（默认 30 TPS）执行：

1. `ReconnectNetworks()`：处理 `_apcNetReconnectQueue` 与 `_powerNetReconnectQueue`，把 `PowerNet`/`ApcNet` 的 `Consumers/Suppliers/Chargers/Dischargers/Apcs` 转成 `Network` 的 `NodeId` 列表并写回 `LinkedNetwork*`（`:468-535`）。
2. `RaiseLocalEvent(new NetworkBatteryPreSync())`：让 `BatteryComponent` 把自身状态同步进 `PowerNetworkBatteryComponent`（如容量/充电率）。
3. `_solver.Tick(frameTime, _powerState, _parMan)`。
4. `RaiseLocalEvent(new NetworkBatteryPostSync())`：把 `CurrentStorage` 等写回组件。
5. 三个全量查询：`UpdateApcPowerReceiver`、`UpdatePowerConsumer`、`UpdateNetworkBattery`。源码 TODO 直言“不要每 tick 查询所有电力组件再比较是否需要发事件，应该在求解步骤里顺手收集实体列表”（`:292-293`）。

**`BatteryRampPegSolver.Tick`**（`BatteryRampPegSolver.cs:37-74`）：

1. `ClearLoadsAndSupplies`：把每 tick 输出清零（跳过 `Paused`）。
2. `state.GroupedNets ??= GroupByNetworkDepth(state)`：仅在拓扑变化（`GroupedNets=null`）时重算网络分层；否则缓存复用。
3. 对每一层 `group` 以 `parallel.ProcessNow(_networkJob, group.Count)` 并行执行 `UpdateNetwork`（`BatchSize => 4`，`IParallelRobustJob`，`:455-468`）。层内可并行是因为**层间唯一依赖是电池（充电网络是放电网络的“子网”）**：`ValidateNetworkGroups` 在 DEBUG 下断言层内不存在通过电池相连的两个网络、且所有电池的放电网络 `Height <` 充电网络 `Height` / 充电网络 `Height >` 放电网络（`:351-419`）。分层由 `RecursivelyEstimateNetworkDepth` 计算：`Height = 1 + max(放电子网的 Height)`，带 `-2` 标记检测环（`:421-451`）。注释给出真实地图分布：Saltern 各层网络数 `1477, 11, 2, 2, 3`，Box `3308, 20, 1, 5`（`:53-55`）——绝大多数网络在最底层，顶层只有寥寥几个。
4. `ClearBatteries`：清理本 tick 未被标记的电池字段（`:295-319`）。
5. `PowerSolverShared.UpdateRampPositions(frameTime, state)`：把每个 supply/battery 的 `SupplyRampPosition` 以 `SupplyRampRate * frameTime` 的步长向 `SupplyRampTarget` 推进并 clamp 到 `[0, MaxSupply]`，差值 ≤0.001 直接吸附（`PowerSolverShared.cs:5-86`）。

**`UpdateNetwork`（单网络）逐段**（`:96-293`）：

- **需求侧**：累加所有 `Enabled && !Paused` 的 `Load.DesiredPower`；再对 `BatteryLoads`（充电端）计算 `batterySpace = max(0, (Capacity - CurrentStorage) / Efficiency)`、`scaledSpace = batterySpace / frameTime`、`chargeRate = MaxChargeRate + LoadingNetworkDemand / Efficiency`，取 `DesiredPower = min(chargeRate, scaledSpace)` 并加入 `demand`。
- **供给侧**：对每个 `Supply`：`rampMax = SupplyRampPosition + SupplyRampTolerance`，`effectiveSupply = min(rampMax, MaxSupply)`，累加 `totalSupply` 与 `totalMaxSupply`。
- `unmet = max(0, demand - totalSupply)`。若 `unmet > 0`，对每个 `BatterySupplies`（放电端）：`supplyCap = min(MaxSupply, RampPosition + RampTolerance)`，`supplyAndPassthrough = supplyCap + CurrentReceiving * Efficiency`，`AvailableSupply = min(CurrentStorage / frameTime, supplyAndPassthrough)`；记 `LoadingNetworkDemand = unmet`；`MaxEffectiveSupply = min(CurrentStorage/frameTime, MaxSupply + CurrentReceiving*Efficiency)`。
- 统计写入 `LastCombinedLoad/Supply/MaxSupply`；`met = min(demand, LastCombinedSupply)`；若 `met==0` 返回。
- `supplyRatio = met / demand`：每个 Load `ReceivingPower = DesiredPower * supplyRatio`（**按比例限电**而非全有全无）；每个 BatteryLoad `CurrentReceiving = DesiredPower * supplyRatio`，`CurrentStorage += frameTime * CurrentReceiving * Efficiency` 并 clamp 到容量。
- `metSupply = min(demand, totalSupply)`（**优先用本地发电**）：`relativeSupplyOutput = metSupply/totalSupply`，`targetRelativeSupplyOutput = min(demand,totalMaxSupply)/totalMaxSupply`；每个 Supply `CurrentSupply = AvailableSupply * relativeSupplyOutput`，`SupplyRampTarget = MaxSupply * targetRelativeSupplyOutput`（所有发电机按同一相对比例出力并设定同一相对目标——注释承认这对不同响应速度的发电机不公平但“够用”，`:246-249`）。
- 若 `unmet <= 0` 或无电池可供电则返回；否则对 `BatterySupplies` 同样按相对比例放电：`CurrentSupply = AvailableSupply * relativeBatteryOutput`，`CurrentStorage -= frameTime * CurrentSupply`（clamp ≥0），`SupplyRampTarget = MaxEffectiveSupply * relativeTargetBatteryOutput - CurrentReceiving * Efficiency`。注释指出由于大容差的电池 `AvailableSupply` 更大，它会分摊到更高份额的输出，“不理想但暂无简单修法”（`:271-275`）。

**`UpdateApcPowerReceiver`**（`PowerNetSystem.cs:340-405`）：遍历所有 `ApcPowerReceiverComponent`，`IsPoweredCalculate` = 未禁用且（不需电或 `ReceivingPower ≈ Load`）；若实体有内置小电池（`ApcPowerReceiverBatteryComponent + BatteryComponent`）则切换“外电不足→电池供电（扣 `IdleLoad * frameTime` 并 `Enabled=true`）/外电充足→充电（`Load += BatteryRechargeRate * BatteryRechargeEfficiency` 并加电）”；只有 `Powered` 值变化才 `Dirty` 并发 `PowerChangedEvent`。

### 3.5 设备/管道更新路径

每个大气设备（泵/阀/通风口/混合器/气罐等）是实体 + `AtmosDeviceComponent`。`AtmosDeviceSystem` 在 `ComponentInit` 时 `JoinAtmosphere`：若已锚定且在大气网格上就调用 `AtmosphereSystem.AddAtmosDevice(grid, ent)` 加入 `GridAtmosphereComponent.AtmosDevices`；否则若 `JoinSystem` 为真则进入 `_joinedDevices` 集合，由 `AtmosDeviceSystem.Update` 按 `AtmosTime` 自行驱动（`AtmosDeviceSystem.cs:35-62`、`:128-149`）。锚定变化、父节点变化都会 `Leave/Rejoin` 并派发 `AtmosDeviceDisabledEvent/EnabledEvent`。

设备逻辑极简，所有设备订阅同一个 `AtmosDeviceUpdateEvent(deltaTime, gridTuple, map)` 事件（由 `AtmosphereSystem.ProcessAtmosDevices` 用 `RaiseLocalEvent(device, ref ev)` 派发，`Processing.cs:600-604`；事件里 `deltaTime` 是 `RealAtmosTime()`）。以 `GasPressurePumpSystem` 为例（`GasPressurePumpSystem.cs:29-57`）：未启用/无电/无进出口节点直接静音返回；若出口压力 ≥ `TargetPressure` 返回；否则按理想气体状态方程 `transferMoles = (TargetPressure - outP) * outlet.Volume / (inlet.Temperature * R)`，从入口 `Remove` 再 `Merge` 到出口。`GasVentPumpSystem`（427 行，未全文精读）等按环境压力/最大压力阈值吸入或呼出，接口模式相同。

注意 `AtmosphereSystem.Gases.cs` 也提供了 `PumpGasTo`、`ReleaseGasTo`、`ScrubInto`、`DivideInto` 等公共数值工具（`:101-214`），让设备只写“目标压力”而不用自己处理摩尔守恒。

### 3.6 迁移到 WorldBox-like 与避坑

**值得抄**：
- **“拓扑重建与每 tick 数值求解分离”**：`NodeGroupSystem` 只在脏时重建 + `GroupedNets` 拓扑变化才重分层；WorldBox 的“电网/道路/补给线”直接套用。世代号 `_gen` 免清零、旧组 `AfterRemake` 迁移状态（管道的 `DivideInto` 特别适合“运河改道后水量按体积重分配”）。
- **世代索引 `GenIdStorage`** 可用来实现“按 ID 引用实体/单位/建筑”的纯数据模拟层（无 GC 指针）。
- **分层并行 + 电池作为跨层唯一边**：把“带电容的电网”抽象成 DAG 分层，层内并行；WorldBox 的“仓库-运输-生产”链可抽象成同类分层。
- **斜坡（ramp）+ 容差（tolerance）** 让发电机/电池出力不能瞬变而又有 5000W 的“全权缓冲”，使数值更平滑、避免振荡；这是比“直接按需求分配”更接近真实世界的简单机制。
- 设备统一事件 `AtmosDeviceUpdateEvent` + `RealAtmosTime()` 让设备不关心大气的跨帧状态机细节。

**避坑**：
- `PowerNetSystem.Update` 每 tick 枚举全部 `ApcPowerReceiverComponent`、`PowerConsumerComponent`、`PowerNetworkBatteryComponent` 做“比较后发事件”（`:292-293` TODO）；WorldBox 若同屏上千个耗电建筑，应按网络/脏集合更新。
- `NodeGroupSystem.PauseUpdating` 单 bool 不可重入；并发拆迁/爆炸场景需引用计数或句柄。
- 电池端口是双网络成员（充电端=负载、放电端=电源），导致网络图是 DAG 不是无向图；求解必须在放电网络之后算充电网络（`ValidateNetworkGroups` 的断言），若引入“多端口设备”需要扩展分层算法。
- 注释里承认的多处分摊不均（不同响应速度的发电机、不同容差电池按比例分摊导致份额偏大）：如果 WorldBox 需要“经济公平”，应改成功率上限 + 按最小成本优先调度。
- `PowerState.Network` 是可变 `List<NodeId>`，`DoReconnect*` 每次拓扑变化清空重建；若电网频繁抖动（开关门/接线），重建本身会成为热点——`[推断]` 可做增量连通性维护（动态连通性/小世界缓存）。

---

## PART 4 健康 / 伤害 / 医疗 / 身体

### 4.1 模块地图与一个关键事实

- **伤害（Shared）**：`DamageSpecifier`（伤害字典）、`DamageableComponent`（可受伤容器）、`InjurableComponent`（可受伤标记 + `DamageContainer` 类型白名单）、`DamageableSystem`（分为 `.cs`/`.API.cs`/`.Events.cs`）、以及一堆“伤害来源/修饰”小组件（`DamageOnHit`、`DamageOnInteract`、`Stamina*`、`SlowOnDamage*` 等 30 余个）。
- **身体（Shared+Server）**：`BodyComponent`（容器）+ `OrganComponent`（器官实体）+ `BodySystem`（容器/中继）+ 各器官能力系统（`BloodstreamSystem`、`RespiratorSystem`、`LungSystem`、`StomachSystem`、`BrainSystem`、`SharedInternalsSystem`、`HealthSeveritySystem`）。
- **医疗（Server）**：只有 792 行，`MedicalScannerSystem`（251 行）、`CryoPodSystem`（98）、`CrewMonitoring`、`SuitSensors`、`BiomassReclaimer`、`HealthAnalyzer`、`DefibrillatorSystem`（19 行）——**不存在“手术步骤系统”**（全仓库 `Content.Shared`/`Content.Server` grep `class .*Surgery|SurgeryComponent|SurgeryStep` 零命中；SS14 上游的手术在其它分支/后续 PR 中，本快照没有）。这是对主报告“医疗”描述的重要校正：本快照的“医疗”是“扫描 + 低温舱 + 监护 + 除颤 + 简单治疗物品”，没有手术台/手术步骤数据表。

### 4.2 核心数据结构字段表

**表 4-1 `DamageSpecifier`（`Content.Shared/Damage/DamageSpecifier.cs`）**

| 字段/方法 | 类型/签名 | 语义 | 锚点 |
|---|---|---|---|
| `DamageDict` | `Dictionary<ProtoId<DamageTypePrototype>, FixedPoint2>` | 伤害类型→伤害值；负值表示治疗；以原型 ID（字符串）为键 | `:26-27` |
| `GetTotal()` | 求和 | 所有值之和；注释提醒“总数为 0 不代表没效果（一边受伤一边治疗）” | `:36-44` |
| `AnyPositive()` / `Empty` | bool | 是否有正值 / 字典是否为空（0 值条目不算 Empty） | `:51-66` |
| `ApplyModifierSet(spec, set)` | static | 复制后对正值先减 `FlatReductions`（不低于 0）再乘 `Coefficients`（可变成治疗，如灼伤止血）；负值原样保留 | `:126-158` |
| `ApplyModifierSets` | static | 多个修饰集依次应用；注释承认每次 new 一个很浪费但“不常调用” | `:166-182` |
| `ExclusiveAdd(other)` | void | 只累加当前字典已有键（用 `CollectionsMarshal` 注释），用于 `DamageableComponent` 只接受其容器支持的类型 | `:280-290` |
| `GetDamagePerGroup` | void/dict | 按 `DamageGroupPrototype` 汇总；一个类型可属于多个组时对每组都贡献 | `:323-339` |
| 运算符重载 | `+ - * /` | `+/-` 都先拷贝；`-` 显式实现以避免 `FixedPoint2` 乘法开销 | `:341-422` |

**表 4-2 `DamageableComponent`（`Content.Shared/Damage/Components/DamageableComponent.cs`）**

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `DamageModifierSetId` | `ProtoId<DamageModifierSetPrototype>?` | 该实体固有抗性集 | `:33-34` |
| `Damage` | `DamageSpecifier` | 实际伤害字典（只有 `DamageableSystem` 可写：`AccessPermissions.None`） | `:42-44` |
| `DamagePerGroup` | `Dictionary<ProtoId<DamageGroupPrototype>, FixedPoint2>` | 缓存的分组伤害（供阈值/UI 使用） | `:53-55` |
| `TotalDamage` | `FixedPoint2` | 缓存总伤害 | `:60-62` |
| `RadiationDamageTypeIDs` | `List<...>`（默认 `["Radiation"]`） | 辐射伤害映射到的伤害类型 | `:64-66` |
| `Displacement` | `ProtoId<DisplacementDataPrototype>?` | 伤害贴图位移映射 | `:72-73` |
| 网络状态 | `DamageableComponentState(Damage, ModifierSetId, Displacement)` | 全对象同步，无字段 delta | `:77-86` |

**表 4-3 身体/器官/血液/呼吸/气压组件**

| 组件 | 关键字段（默认值） | 语义 | 锚点 |
|---|---|---|---|
| `BodyComponent` | `ContainerID="body_organs"`、`Container? Organs` | 身体=容器，器官=容器内实体 | `Content.Shared/Body/BodyComponent.cs:15-21` |
| `OrganComponent` | `EntityUid? Body`（AutoNetworkedField）、`Category` | 指回宿主身体；`BodySystem` 在插入/移除容器时维护并派发 `OrganGotInserted/Removed`、`OrganInsertedInto/RemovedFrom` 四个事件 | `Content.Shared/Body/OrganComponent.cs:17-24`、`BodySystem.cs:52-92` |
| `BloodstreamComponent` | `UpdateInterval=3s`、`BleedAmount`（0–`MaxBleedAmount=10`）、`BleedReductionAmount=0.33`、`BloodlossThreshold=0.9`、`BloodlossDamage`/`BloodlossHealDamage`（DamageSpecifier）、`BloodRefreshAmount=1.0`、`BleedPuddleThreshold=1.0`、`BloodReferenceSolution = Solution([Blood:600])`、`MaxVolumeModifier=1.2`、`DamageBleedModifiers="BloodlossHuman"`、三个溶液名 `bloodstream/bloodstreamTemporary/metabolites` | 血液=真实 `Solution` 实体；出血=溶液损失；血容量=相对参考溶液各成分的比例最小值 | `Content.Shared/Body/Components/BloodstreamComponent.cs:23-211`、`BloodstreamSystem.cs:329-347` |
| `LungComponent` | `GasMixture Air`（初始 1 L，20℃，101kPa）、`SolutionName="Lung"`、`Alert="LowOxygen"` | 肺持有吸入气体缓冲与溶液 | `Content.Shared/Body/Components/LungComponent.cs:15-37` |
| `RespiratorComponent` | `BreathVolume=0.5L`、`UpdateInterval=2s`、`Saturation=5`、`MaxSaturation=5`、`MinSaturation=-2`、`SuffocationThreshold`、`Damage`/`DamageRecovery`、`SuffocationCycleThreshold=3`、`GaspEmoteCooldown=8s`、`Status=Inhaling` | 呼吸节律与窒息周期 | `Content.Server/Body/Components/RespiratorComponent.cs:17-104` |
| `BarotraumaComponent` | `Damage`、`MaxDamage=200`、`ProtectionSlots=["head","outerClothing"]`、`HighPressureMultiplier/Modifier`、`LowPressureMultiplier/Modifier`、`HighPressureAlert/LowPressureAlert` | 气压创伤与装备抗性缓存 | `Content.Server/Atmos/Components/BarotraumaComponent.cs:12-58` |
| `MetabolizerComponent` | 见 2.5 表 | 器官级代谢 | `Content.Shared/Metabolism/MetabolizerComponent.cs:14-102` |

### 4.3 伤害事件管线：“造成”与“意味着”分离

`DamageableSystem` 把伤害拆成**四个事件 + 一个变更通知**，各司其职（`DamageableSystem.Events.cs:248-369`）：

1. `BeforeDamageChangedEvent`（`[ByRefEvent] record struct`，可 `Cancelled`）：在一切计算前，**可取消**。锚点 `:251-252`。
2. 抗性计算（`!ignoreResistances` 时）：先 `ApplyModifierSet(damage, 实体的 DamageModifierSet)`，再派发 `DamageModifyEvent`（`IInventoryRelayEvent`，`TargetSlots => ~POCKET`，会中继到装备），处理器可改 `ev.Damage`（如盔甲）。注意该事件是 class 且字段可变（`:261-285`）。
3. `ApplyUniversalAllModifiers`：服务器全局倍率 `UniversalAllDamageModifier/HealModifier` 等（由 CCVars 热更新，`:346-372`）。
4. `DamageDealtEvent`（`[ByRefEvent] readonly record struct`，带缓存的 `AnyPositive` 与 `Total`）：**声明“将要施加这份伤害”**。锚点 `:294-305`。
5. `InjurableComponent` 的 `OnDamageDealt`（`:219-245`）真正写入 `DamageableComponent.Damage`：用 `InjurableComponent.DamageContainer` 的白名单 `SupportsType` 过滤类型；新值 `= max(0, old + value)`（治疗不会低于 0）；只把实际变化量写进 `damageDone`；非空时调用 `OnEntityDamageChanged`。
6. `OnEntityDamageChanged`（`DamageableSystem.cs:48-86`）：重算 `DamagePerGroup` 与 `TotalDamage` → `Dirty(ent)` → 若传了 delta 且实体有 `AppearanceComponent` 则写伤害可视化数据（分组键列表 + 位移 proto）→ 派发 `DamageChangedEvent`（已标 `[Obsolete]`，计划由 `DamageDealtEvent` 取代，但仍是许多系统的接入点）。
7. 客户端收到状态：`DamageableHandleState` 克隆新伤害、与本地做差并 `TrimZeros`；delta 非空才更新并 `OnEntityDamageChanged(ent, delta)`（`:198-217`）。注意服务端 `GetState` 时若 `_netMan.IsServer` 直接传引用（不克隆），客户端才克隆（`:189-196`）——`[推断]` 默认状态序列化是即时的，但这种写法对“状态对象延迟发送”很脆弱。

**治疗算法**（`DamageableSystem.API.cs:177-274`）：
- `HealDistributed`：按各伤害类型现有值的权重分摊 `amount`（负值）：`change_i = value_i / total * amount`，然后走 `ChangeDamage(..., ignoreResistances:true)`。
- `HealEvenly`：尽量平均分配——维护 `keys` 列表与剩余量 `remaining`，每轮 `maxHeal = (remaining + ε*(count-1)) / count`（向上取整防多余循环），从后往前把不超过 `maxHeal` 的类型加满并移出列表，直到 `remaining` 用尽。复杂度 O(types²) 最坏但类型数很少。
- `TryGetDamageGreaterThan`：若请求治疗量超过现有总伤害，则构造完整负伤害一次性清空。
- 多个读取 API 被标 `[Obsolete("Do not rely on the ability to determine a numerically quantifiable amount of damage")]`（`:421-464`）——作者显然在推动“伤害只作为阈值/状态判定，不作为数值展示”。

**状态阈值**：`MobThresholdsComponent.Thresholds` 是 `SortedDictionary<FixedPoint2, MobState>`（`MobThresholdSystem.cs:32-53` 的状态往返默认它）；`DamageChangedEvent` 的订阅者（阈值系统）把 `TotalDamage` 映射到 `Alive/Critical/Dead`。`MobThresholdSystem` 提供 `TryGetNextState`（找比当前状态大的最小状态）、`GetThresholdForState`、`TryGetIncapThreshold`（优先 Critical 再 Dead）等查询（`:65-178`）。`RejuvenateEvent` 先 `SetAllowRevives(true)` 清伤害再关掉，以便状态能从 Dead 回到 Alive（`DamageableSystem.Events.cs:181-187`）。

### 4.4 身体 = 容器，器官 = 实体，系统 = 器官上的能力

`BodySystem` 不实现“血/呼吸”，只负责容器与关系（顶部注释明确，`BodySystem.cs:7-12`）：

- `ComponentInit` 时 `EnsureContainer<Container>(ent, "body_organs")`；`Shutdown` 时关闭容器（`:40-50`）。
- `EntInsertedIntoContainerMessage`/`EntRemovedFromContainerMessage`：只处理 `body_organs` 容器；先对**身体**派发 `OrganInsertedIntoEvent(organ)`/`OrganRemovedFromEvent(organ)`，再对**器官**派发 `OrganGotInsertedEvent(body)`/`OrganGotRemovedEvent(body)`，最后维护 `organ.Body` 并 `Dirty`（`:52-92`）。
- `EnumerateOrgans<T>(body)` 遍历容器内实体并过滤组件，是各能力系统“找到器官”的方式（`:106-136`）；另有带 `EntityQuery<T>` 的重载减少 `TryComp` 查找。
- **事件中继**：`BodySystem.Relay` 把选定事件（`ApplyMetabolicMultiplierEvent`、`TryVomitEvent`、`BeingGibbedEvent`、`MobStateChangedEvent`、`BlindnessChangedEvent` 等）从身体转发给所有器官，包成 `BodyRelayedEvent<TEvent>(Body, Args)`；`RelayEvent` 循环 `RaiseLocalEvent(organ, ref ev)`，对 struct 用 `ref` 写回 `args = ev.Args`（`BodySystem.Relay.cs:23-88`）。`RespiratorSystem` 订阅时就是 `SubscribeLocalEvent<BodyComponent, InhaledGasEvent>(_body.RelayEvent)` + `SubscribeLocalEvent<LungComponent, BodyRelayedEvent<InhaledGasEvent>>(OnGasInhaled)`（`RespiratorSystem.cs:57-67`）。

**血液系统的更新**（`BloodstreamSystem.cs:46-97`）：每实体 `UpdateInterval=3s` 节拍，存活时：① `TryRegulateBloodLevel(uid, BloodRefreshAmount=1.0)` 把血液朝参考溶液量恢复；② `TickBleed`：`BleedAmount`>0 时派发 `BleedModifierEvent`，按最终出血量 `TryBleedOut`（从血液溶液 `SplitSolution` 到临时溶液，超过 `BleedPuddleThreshold=1.0` 就在脚下 `TrySpillAt` 成血泊并清空临时溶液），然后按 `BleedReductionAmount` 自然减少出血；③ 血容量 `GetBloodLevel` < `BloodlossThreshold=0.9` → 施加 `BloodlossDamage / (0.1 + bloodPercentage)` 并挂上 `StatusEffectBloodloss`；否则按 `BloodlossHealDamage * bloodPercentage` 治疗并移除失血状态。死亡时仍 `TickBleed` 但不再回血与失血伤害。

**受伤即出血**（`:194-246`）：订阅 `DamageDealtEvent`，`ApplyingState`（客户端回放状态）时直接跳过；只取正伤害 `GetPositive(args.Damage)`；用 `DamageBleedModifiers`（默认 `BloodlossHuman`）换算出血增量 `TryModifyBleedAmount(total)`；暴击概率 `clamp(total/25, 0, 1)`，用 `PredictedProb(tick, netEntity(ent), netEntity(origin))` 判定，命中则立刻 `TryBleedOut(total/5)` 并播声音——注意随机种子同时包含受击者和攻击者以避免同 tick 多次攻击结果相同。若伤害是“负的灼伤治疗”（`totalFloat <= BloodHealedSoundThreshold = -0.1`）且原先在出血，则提示“伤口被烧灼止血”。

**呼吸系统**（`RespiratorSystem.cs:75-126`）：每呼吸者 `UpdateInterval=2s` 节拍，存活时：`UpdateSaturation(-UpdateInterval秒)`（每秒扣 1 饱和度，clamp 到 `[-2, 5]`）；若未失能则按状态机 `Inhaling → Inhale`（取 `GetContainingMixture(uid, excite:true)` 或 `InhaleLocationEvent` 覆盖，`RemoveVolume(BreathVolume=0.5L)`，派发 `InhaledGasEvent`；若无人处理则 `Merge` 回去）与 `Exhaling → Exhale`（`ExhaleLocationEvent` 或环境，最终派发 `ExhaledGasEvent`，肺组件把 `LungComponent.Air` 合并进环境并清空自己的溶液）。肺处理 `InhaledGasEvent` 时 `Merge(Air, gas)` + `LungSystem.GasToReagent` 把气体按反应/转换变成肺溶液；若饱和度 `Saturation < SuffocationThreshold` 则每周期 `TakeSuffocationDamage`（累加 `SuffocationCycles`，达到 `SuffocationCycleThreshold=3` 才派发 `SuffocationEvent` 让肺显示低氧警报），否则 `StopSuffocation` 治疗并清零。所以“窒息”本质是：饱和度（氧气摄入）不足 → 每 2 秒扣一次 `Damage`（`ignoreResistances:true`），与血液/伤害系统通过 Damageable 汇合。

**综合视角**：一次“人在真空被抛飞”的端到端链：`AtmosphereSystem.HighPressureDelta` 施加冲量（物理系统移动人物）→ `BarotraumaSystem` 每 1s 读周围 `GetContainingMixture` 压力 ≤20kPa → `TryChangeDamage(barotrauma.Damage * 4)` → `DamageDealtEvent` 被 `BloodstreamSystem` 收到（出血）→ `OnDamageDealt` 写入 `DamageableComponent` → `OnEntityDamageChanged` 发 `DamageChangedEvent` → `MobThresholdSystem` 判定 Crit/Dead；同时 `RespiratorSystem` 每 2s 因环境无氧使肺 `GasToReagent` 得不到氧，饱和度耗尽 → 窒息伤害 → 同样进 Damageable；若死，`BodySystem`/`BeingGibbed` 时 `BloodstreamSystem.SpillAllSolutions` 把血液溶液倒成血泊（并带 DNA 数据以便法医追查）。

### 4.5 迁移与避坑

**值得抄**：
- **“四种事件把造成与意味着切开”**：`BeforeDamageChanged`（可否决）→ `DamageModifyEvent`（装备/状态改写）→ `DamageDealtEvent`（旁观者响应：出血、幻痛、音效）→ `DamageChangedEvent`（缓存/阈值/UI）。自研游戏“元素反应/城市受灾”完全可以照搬：先 Pre 事件可拦截，再 Modifier 链修正，再 Applied 事件通知衍生系统（瘟疫、火灾、流民），最后 Changed 通知表现与统计。
- **伤害类型/分组/容器白名单**：类型（`DamageTypePrototype`）与分组（`DamageGroupPrototype`）分离，`InjurableComponent.DamageContainer` 用白名单限定“什么能伤到什么”。对 WorldBox 的“生物/建筑/地形”分别定义可受伤类型非常实用。
- **身体=容器 + 器官=实体 + 事件中继**：把器官做成独立实体让器官可以掉落、移植、被攻击、带自己的组件（肺→呼吸、代谢器官→Metabolizer、血液→Bloodstream）；事件中继让“作用于身体的全局事件（呕吐、代谢倍率、死亡）”自动广播到所有器官，无需身体逐个转发。
- **“数据快照 + 比例算法”**：`GetBloodLevel` 用“参考溶液各成分的最小相对量”定义可用血比例（支持多种血液成分）；`TryRegulateBloodLevel` 按误差向参考恢复到指定因子。这套“朝参考状态收敛”的思路可直接用于 WorldBox 的“城市人口/储备恢复”。
- **确定性的预测随机**：`PredictedRandom(tick, entityA, entityB)` 的做法让暴击、代谢洗牌在客户端预测与服务端结果一致；单机回放也可用“逻辑 tick+实体 id”的哈希随机。

**避坑**：
- `DamageSpecifier` 值用 `Dictionary<ProtoId<...>, FixedPoint2>`，键是**字符串原型 ID**，求和在传统字典上枚举；`[推断]` 在高频（几千单位）场景应换成枚举索引的密集数组或 `FrozenDictionary`；`ApplyModifierSet` 每次都 new 字典。
- `DamageChangedEvent` 已标 `[Obsolete]` 但仍是很多系统入口，改动要两端同步；`DamageableSystem` 多处 TODO（如 `DamageModifyEvent` 应改 byref struct 但目前是 class）。
- `DamageableSystem.GetAllDamage` 等读取 API 全部 `[Obsolete]`：作者想禁止依赖“可量化伤害”，说明数值模型曾因“血条思维”出过问题（如不同伤害类型相互抵消导致总数下降不直观）；WorldBox 若要做“血量”，直接做数值而不是照搬这套。
- `Bloodstream` 的 `Update` 每 3 秒对全量 `BloodstreamComponent` 遍历；`Respirator` 每 2 秒全量遍历；`Barotrauma` 每 1 秒全量遍历 + 对每个实体做 `foreach (barotrauma.Damage.DamageDict)` 再查总伤害；三者都是“按周期全量”，没有活跃集合。WorldBox 世界单位多时需改为“分桶调度/时间片”或“仅活跃单位”。
- `RespiratorSystem`、`BarotraumaSystem`、`BloodstreamSystem` 互相通过 `DamageableSystem` 耦合，伤害会触发 1–3 秒延迟的连锁反应；注意事件循环（失血伤害→出血→更多失血）需靠“每周期只按当前伤害加一次出血”“低于阈值才治疗”等条件收敛。
- `BodySystem.RelayEvent` 对每次事件都遍历器官容器，且枚举 `Entity<OrganComponent>`；器官多时（多肢体/机械体）应缓存器官列表到 `BodyComponent` 并做脏标记。
- 本快照没有手术系统：若目标借鉴“手术步骤/伤口处理”，需自行设计（本仓库没有可抄的 `SurgeryStep` 表）。

---

（主文第一部分结束。预测与网络同步、横向对比与参数总表、迁移清单与避坑清单、证据锚点索引见 `DEEP_DIVE_content_subsystems_part2.md`。）
