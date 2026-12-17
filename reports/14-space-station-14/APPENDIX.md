# 14-space-station-14 附录（APPENDIX）

> 配套 `REPORT.md`（约 2.16 万中文字）与 `ESSENCE.md`。所有路径相对 `repos/14-space-station-14`，commit `e283f8c306a0e4a610d14007e46834db434040ff`。

## A. 核心数据结构字段表

### A.1 EntityManager / EntityUid / MetaDataComponent

| 结构 | 字段 | 类型 | 语义 | 布局/容器与锚点 |
|---|---|---|---|---|
| `EntityUid` | `Id` | `int` | 实体唯一 ID，从 1 起 | 值类型句柄；`RobustToolbox/Robust.Shared/GameObjects/EntityUid.cs:36`、`FirstUid` `:46` |
| `EntityUid` | `Generation`（类内组成部分，构造时含世代/版本语义） | — | 防止已删除 ID 复用 | `EntityUid.cs:82` 的 `IsValid()` 辅助 |
| `MetaDataComponent` | `NetEntity` | `NetEntity` | 跨网络实体 ID | `RobustToolbox/Robust.Shared/GameObjects/Components/MetaDataComponent.cs:79` |
| `MetaDataComponent` | `NetComponents` | `Dictionary<ushort, IComponent>` | 网络组件 ID → 组件实例 | `MetaDataComponent.cs:72` |
| `MetaDataComponent` | `EntityLastModifiedTick` | `GameTick` | 实体最近被标脏的 tick | `MetaDataComponent.cs:89` |
| `MetaDataComponent` | `Flags` | `MetaDataFlags` | 位标志（如 `PvsPriority`、`Detached`） | `MetaDataComponent.cs:155` |
| `MetaDataComponent` | `EntityPaused` | `bool`（由 `PauseTime` 派生） | 实体是否暂停 | `MetaDataComponent.cs:181` |
| `EntityManager` | `_entTraitArray` | `Dictionary<EntityUid, IComponent>[]` | 每个 `CompIdx` 一个组件字典 | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:46` |
| `EntityManager` | `_entTraitJaggedArray` | `SparseJaggedArray<IComponent>[]` | 仅密集组件的 ID 直址存储 | `EntityManager.Components.cs:48`、`:125` |
| `EntityManager` | `_entArchetypes` | `JaggedArray<int>` | 实体 ID → 原型号，桶 256 | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Archetypes.cs:15`、`:20` |
| `EntityManager` | `QueuedDeletions` / `QueuedDeletionsSet` | `Queue<EntityUid>` / `HashSet<EntityUid>` | 延迟删除队列与去重 | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:75` 到 `:76` |

### A.2 Archetype / ComponentRegistration / ComponentFactory

| 结构 | 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|---|
| `Archetype` | `Mask` | `ulong[]` | 组件位图（`CompIdx.Value` 位） | `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:16` |
| `Archetype` | `Components` | `CompIdx[]` | 升序组件列表 | `Archetype.cs:21` |
| `Archetype` | `AddEdges` / `RemoveEdges` | `Dictionary<int, int>` | 增删组件后的原型号迁移缓存 | `Archetype.cs:26` 到 `:27` |
| `Archetype` | `DispatchIndex` | `int` | 分发表下标（惰性分配） | `Archetype.cs:29`；`EntityManager.Archetypes.cs:42` |
| `ComponentRegistration` | `Name` / `Idx` / `Type` | `string` / `CompIdx` / `Type` | 组件名、索引、CLR 类型 | `RobustToolbox/Robust.Shared/GameObjects/ComponentRegistration.cs:15` 到 `:34` |
| `ComponentRegistration` | `Unsaved` / `Networked` / `NetID` | `bool` / `bool` / `ushort?` | 是否落盘、是否联网、网络 ID | `ComponentRegistration.cs:24`、`:37`、`:32` |
| `ComponentRegistration` | `NetworkedFields` / `NetworkedFieldLookup` | `string[]` / `FrozenDictionary<string,int>` | 最多 32 个字段的增量标志 | `ComponentRegistration.cs:46` 到 `:48`；`ComponentFactory.cs:196` 到 `:207` |
| `Component` | `_netSync`（`[DataField("netsync")]`） | `bool` | 是否允许同步 | `RobustToolbox/Robust.Shared/GameObjects/Component.cs:29` |
| `Component` | `LifeStage` | `ComponentLifeStage` | 生命周期阶段 | `Component.cs:76` |
| `Component` | `CreationTick` / `LastModifiedTick` | `GameTick` | 创建与最近修改 tick | `Component.cs:90`、`:99` |
| `Component` | `SendOnlyToOwner` / `SessionSpecific` | `virtual bool` | 仅属主/会话特定同步 | `Component.cs:62`、`:66` |

### A.3 事件分发

| 结构 | 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|---|
| `EntityEventBus` | `_compEventHandlersById` | `DirectedEventHandler?[]?[]` | `EventIdx` → `CompIdx` → 处理器（惰性） | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:109` |
| `EntityEventBus` | `_eventSubs` | `FrozenDictionary<Type, DirectedRegistration>[]?` | 按组件索引冻结的定向订阅 | `EntityEventBus.Directed.cs` 中 `LockSubscriptions` 段（`:395` 起） |
| `EventData` | `Archetypes` | `ArchetypeEventEntry[]` | 按原型缓存的有序处理器表 | `EntityEventBus.Directed.cs:533`、`:546` 附近 |
| `ArchetypeEventEntry` | `Component` / `DenseIndex` / `Registration` | `CompIdx` / `int` / `DirectedRegistration` | 分发表项 | `EntityEventBus.Directed.cs:501` |
| `OrderedRegistration` | `Order` / `Ordering` | `int` / `OrderingData?` | 拓扑序号与顺序约束 | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:118` 附近 |
| `EventSource` | 位标志 | `[Flags] enum byte` | `None/Local/Network/All` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:96` |

### A.4 地图与瓦片

| 结构 | 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|---|
| `Tile` | `TypeId` | `int` | 瓦片类型 ID（0 = 空） | `RobustToolbox/Robust.Shared/Map/Tile.cs:14` |
| `Tile` | `Flags` / `Variant` / `RotationMirroring` | `byte`×3 | 自定义标志、渲染变体、旋转镜像 | `Tile.cs:19` 到 `:28` |
| `MapGridComponent` | `ChunkSize` | `ushort`（默认 16） | 每区块边长（瓦片） | `RobustToolbox/Robust.Shared/Map/Components/MapGridComponent.cs:36`、`:46` |
| `MapGridComponent` | `TileSize` | `ushort`（默认 1） | 每瓦片世界单位 | `MapGridComponent.cs:55` |
| `MapGridComponent` | `Chunks` | `Dictionary<Vector2i, MapChunk>` | 区块表 | `MapGridComponent.cs:85` |
| `MapGridComponent` | `CanSplit` | `bool` | 允许网格切割 | `MapGridComponent.cs:95` |
| `MapGridComponent` | `LastTileModifiedTick` | `GameTick` | 最近瓦片修改 tick（网络增量） | `MapGridComponent.cs:76` |
| `MapChunk` | `Tiles` | `Tile[,]` | 区块内二维瓦片数组 | `RobustToolbox/Robust.Shared/Map/MapChunk.cs:27` |
| `MapChunk` | `_snapGrid` | `SnapGridCell[,]` | 网格吸附格 | `MapChunk.cs:28` |
| `MapChunk` | `FilledTiles` | `int` | 非空瓦片计数 | `MapChunk.cs:37` |
| `MapChunk` | `SuppressCollisionRegeneration` | `bool` | 批量修改时抑制碰撞重建 | `MapChunk.cs:58` |
| `MapChunk` | `LastTileModifiedTick` | `GameTick` | 区块脏标记 | `MapChunk.cs:53` 附近 |

### A.5 大气

| 结构 | 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|---|
| `GasMixture` | `Moles` | `float[AdjustedNumberOfGases]` | 各气体摩尔数（SIMD 求和） | `Content.Shared/Atmos/GasMixture.cs:25` |
| `GasMixture` | `_temperature` | `float`（private，钳制 `[TCMB, Tmax]`） | 温度 K | `GasMixture.cs:31`、`:62` 附近 |
| `GasMixture` | `Immutable` | `bool` | 不可变气体（太空/地图大气） | `GasMixture.cs:34` |
| `GasMixture` | `Volume` | `float` | 体积 L | `GasMixture.cs:73` |
| `GasMixture` | `TotalMoles` / `Pressure` | `float`（计算属性） | `ΣMoles`；`nRT/V` | `GasMixture.cs:43`、`:50` |
| `TileAtmosphere` | `Air` / `AirArchived` | `GasMixture?` | 当前/归档气体 | `Content.Shared/Atmos/TileAtmosphere.cs:146`、`:154` |
| `TileAtmosphere` | `AdjacentTiles` / `AdjacentBits` | `TileAtmosphere?[4]` / `AtmosDirection` | 邻格与可流通方向 | `TileAtmosphere.cs:92` 附近、`:101` 附近 |
| `TileAtmosphere` | `ExcitedGroup` | `ExcitedGroup?` | 所属兴奋组 | `TileAtmosphere.cs:138` |
| `TileAtmosphere` | `Temperature` / `HeatCapacity` / `ThermalConductivity` | `float` | 超导物性（非气体温度） | `TileAtmosphere.cs:36`、`:58`、`:68` 附近 |
| `TileAtmosphere` | `MonstermosInfo` / `Hotspot` | 结构体 | 均衡与火焰状态 | `TileAtmosphere.cs:121`、`:124` 附近；`Hotspot.cs:8` |
| `ExcitedGroup` | `Tiles` / `DismantleCooldown` / `BreakdownCooldown` | `List<TileAtmosphere>` / `int` / `int` | 组内瓦片与解散倒计时 | `Content.Shared/Atmos/ExcitedGroup.cs:26`、`:33` 附近 |

### A.6 伤害 / 溶液 / AI / 电力 / DoAfter

| 结构 | 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|---|
| `DamageSpecifier` | `DamageDict` | `Dictionary<ProtoId<DamageTypePrototype>, FixedPoint2>` | 类型→伤害 | `Content.Shared/Damage/DamageSpecifier.cs:30` |
| `DamageableComponent` | `Damage` / `DamagePerGroup` / `TotalDamage` | `DamageSpecifier` / `Dictionary<ProtoId<DamageGroupPrototype>, FixedPoint2>` / `FixedPoint2` | 当前伤害与缓存 | `Content.Shared/Damage/Components/DamageableComponent.cs:44`、`:55`、`:62` |
| `DamageableComponent` | `DamageModifierSetId` / `Displacement` | `ProtoId<...>?` | 抗性原型/损伤位移图 | `DamageableComponent.cs:31`、`:72` |
| `DamageableComponentState` | `Damage` / `ModifierSetId` / `Displacement` | 同名 | 网络状态 | `DamageableComponent.cs:77` |
| `Solution` | `Contents` | `List<ReagentQuantity>` | 试剂列表（非字典） | `Content.Shared/Chemistry/Components/Solution.cs:22` |
| `Solution` | `Volume` / `MaxVolume` / `Temperature` / `CanReact` | `FixedPoint2`/`FixedPoint2`/`float`/`bool` | 体积/容量/温度/反应开关 | `Solution.cs:26`、`:39`、`:59`、`:49` 附近 |
| `Solution` | `_heatCapacity` / `_heatCapacityDirty` / `_heatCapacityUpdateCounter` | `float`/`bool`/`int` | 热容惰性缓存（15 次修改重算） | `Solution.cs:80` 附近、`:107` |
| `HTNComponent` | `RootTask` / `Plan` / `PlanCooldown` / `ConstantlyReplan` / `PlanningJob` | 任务/计划/float/bool/Job | AI 规划状态 | `Content.Server/NPC/HTN/HTNComponent.cs:14`、`:26`、`:33`、`:38`、`:44` 附近 |
| `HTNPlanJob.DecompositionState` | `Blackboard` / `PrimitiveCount` / `CompoundTask` / `BranchTraversal` | 黑板/整数/任务/分支号 | 规划回溯栈元素 | `Content.Server/NPC/HTN/HTNPlanJob.cs:218` 起 |
| `PowerState` | `Supplies/Networks/Loads/Batteries` | `GenIdStorage<Supply/Network/Load/Battery>` | 世代索引数组存储 | `Content.Server/Power/Pow3r/PowerState.cs:20` 到 `:23` |
| `PowerState.NodeId` | `Index` / `Generation` | `int` / `int` | 64 位组合键防释放后重用 | `PowerState.cs:26` 到 `:33` |
| `DoAfterComponent` | `NextId` / `DoAfters` | `ushort` / `Dictionary<ushort, DoAfter>` | 动作表 | `Content.Shared/DoAfter/DoAfterComponent.cs:15`、`:22` |
| `DoAfter` | `Index` / `Args` / `StartTime` / `CancelledTime` / `Completed` / `TargetDistance` / `InitialHand` | 见类 | 单个计时动作 | `Content.Shared/DoAfter/DoAfter.cs`（字段见报告 §4.5） |

## B. 关键常量与参数表

| 参数 / 常量 | 值 | 含义 | 锚点 |
|---|---|---|---|
| `net.tickrate` | 30 | 服务器 TPS 与状态发送频率 | `RobustToolbox/Robust.Shared/CVars.cs:368` |
| `MaxQueuedTicks` | 5 | 最多积压 tick，超出则拖慢模拟 | `RobustToolbox/Robust.Shared/Timing/GameLoop.cs:91` |
| `physics.target_minimum_tickrate` | 60 | 物理目标子步频率 → 子步数 `ceil(60/30)=2` | `CVars.cs:1513`；`SharedPhysicsSystem.cs:150` 到 `:155` |
| `net.predict` | true（CLIENTONLY） | 客户端预测开关 | `CVars.cs:219` |
| `FullStateTimeout` | 10 s | 客户端等待全量状态超时重请求 | `ClientGameStateManager.cs:105` |
| `net.pvs_range` | 25 | PVS 视野正方形边长（世界单位） | `CVars.cs:288` |
| `net.pvs_priority_range` | 32.5 | `PvsPriority` 实体视野 | `CVars.cs:301` |
| `net.force_ack_threshold` | 60 | 强制可靠 Ack 的滞后阈值 tick | `CVars.cs:307`（声明） |
| `net.pvs_budget` | 50 | 单状态新进入实体上限 | `CVars.cs:316` |
| `net.pvs_enter_budget` | 200 | 单状态重入实体上限 | `CVars.cs:324` |
| `net.pvs_unacked_enter_budget` | 250 | 未确认重入实体总量上限 | `CVars.cs:336` |
| `net.pvs_compress_level` | 3 | ZSTD 压缩等级 | `CVars.cs:348` |
| `PvsSystem.DirtyBufferSize` | 20 tick | 脏实体环形缓冲（未做成 cvar） | `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:47` |
| `ChunkEntitySystem.ChunkSize` | 16 | PVS 区块 = 网格区块边长 | `RobustToolbox/Robust.Shared/GameStates/ChunkEntitySystem.cs:29` |
| `MapGridComponent.DefaultChunkSize` | 16 | 网格默认区块边长 | `RobustToolbox/Robust.Shared/Map/Components/MapGridComponent.cs:36` |
| `atmos.tickrate` | 15 TPS | 大气慢频 | `Content.Shared/CCVar/CCVars.Atmos.cs:129` |
| `atmos.max_process_time` | 3 ms | 大气每帧时间预算 | `CCVars.Atmos.cs:123` |
| `atmos.speedup` | 8 | 大气管网流速倍率 | `CCVars.Atmos.cs:138` |
| `atmos.heat_scale` | 8 | 显式热交换设备的传热倍率 | `CCVars.Atmos.cs:154` |
| `atmos.excited_groups` | true | 开启兴奋组优化 | `CCVars.Atmos.cs:108` |
| `atmos.superconduction` | false | 超导（默认关，注释称“awful”） | `CCVars.Atmos.cs:96` |
| `atmos.monstermos_equalization` / `_depressurization` | true / true | 区域均衡/爆炸减压 | `CCVars.Atmos.cs:43`、`:52` 附近 |
| `atmos.monstermos_rip_tiles` / `grid_impulse` | false / false | 撕地板/网格冲量（默认关） | `CCVars.Atmos.cs:62` 附近、`:69` 附近 |
| `atmos.mmos_spacing_speed` / `mmos_min_gas` | 0.15 / 2.0 kPa | 漏气逃逸比例与最小气压截断 | `CCVars.Atmos.cs:76` 附近、`:84` 附近（具体行见 `:74`、`:84`） |
| `R` | 8.314462618 | 理想气体常数 kPa·L/(K·mol) | `Content.Shared/Atmos/Atmospherics.cs:15` |
| `OneAtmosphere` / `TCMB` / `T20C` / `Tmax` | 101.325 / 2.7 / 293.15 / 262144 | 大气常量（Tmax 防数值爆炸） | `Atmospherics.cs:20`、`:36`、`:46`、`:61` |
| `CellVolume` / `MolesCellStandard` | 2500 L / 计算值≈104 mol | 单格体积与标准摩尔数 | `Atmospherics.cs:66`、`:77` |
| `MinimumAirToSuspend` | `MolesCellStandard*0.1` | 兴奋组悬挂阈值 | `Atmospherics.cs:154` |
| `ExcitedGroupBreakdownCycles` | 4 | 兴奋组自动解体周期 | `Atmospherics.cs:204` |
| `MonstermosTileLimit` / `MonstermosHardTileLimit` | 200 / 2000 | 均衡 BFS 队列与硬上限 | `Atmospherics.cs:221`、`:216` |
| `LagCheckIterations` | 30 | 大气每处理 30 瓦片检查一次超时 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:24` |
| `ExposedUpdateDelay` | 1 s | `AtmosExposedComponent` 更新间隔 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:50` |
| `HotspotSoundCooldownCycles` | 200 | 火焰音效冷却周期 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Hotspot.cs:43` |
| `explosion.tiles_per_tick` | 100 | 爆炸每 tick 推进瓦片上上限 | `Content.Shared/CCVar/CCVars.Explosion.cs:15` |
| `explosion.throw_limit` | 400 | 单次爆炸抛射物上限 | `CCVars.Explosion.cs:26` |
| `explosion.max_area` | π·256² | 最大爆炸面积 | `CCVars.Explosion.cs:47` |
| `explosion.max_iterations` | 500 | 最大迭代次数 | `CCVars.Explosion.cs:57` |
| `explosion.max_tick_time` | 7 ms | 每帧爆炸时间预算 | `CCVars.Explosion.cs:68` |
| `explosion.single_tick_area_limit` | 400 | 超过则强制让出 tick | `CCVars.Explosion.cs:100` |
| `npc.max_updates` | 128 | 每 tick 轮转更新的 NPC 数 | `Content.Shared/CCVar/CCVars.NPC.cs:8` |
| HTN 规划队列预算 | 0.004 s（4 ms） | `JobQueue` 每 tick 最大处理时间 | `Content.Server/NPC/HTN/HTNSystem.cs:26` |
| 单个 HTNPlanJob 预算 | 0.02 s（20 ms） | 任务分解可挂起上限 | `Content.Server/NPC/HTN/HTNPlanJob.cs:31`、`:39` 附近 |
| `PlanCooldown` | 0.45 s | 重新规划冷却 | `Content.Server/NPC/HTN/HTNComponent.cs:33` |
| 寻路 `PathTickLimit` / `PathTime` | 256 请求 / 3 ms | 每 tick 寻路上限 | `Content.Server/NPC/Pathfinding/PathfindingSystem.cs:78`、`:71` |
| `InteractionRange` / `MaxRaycastRange` | 1.5 / 100 | 交互距离与射线上限 | `Content.Shared/Interaction/SharedInteractionSystem.cs:91`、`:93` |
| `DoAfter.ExcessTime` | 0.5 s | 完成/取消后保留记录时间 | `Content.Shared/DoAfter/SharedDoAfterSystem.cs:30` |
| `FixedPoint2.Shift` | 2（100 倍） | 化学/伤害定点数精度 0.01 | `Content.Shared/FixedPoint/FixedPoint2.cs:16`、`:17` |
| `Solution.HeatCapacityUpdateInterval` | 15 | 热容缓存最多漂移 15 次修改 | `Content.Shared/Chemistry/Components/Solution.cs:85` 附近、`:107` |
| `MaxIslands`（物理岛屿池） | 256 | 岛屿列表对象池上限 | `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.Island.cs:127` |
| `LinearSlop` / `PolygonRadius` / `MaxPolygonVertices` / `DefaultContactFriction` | 0.005 / 0.01 / 8 / 0.4 | Box2D 物理常量 | `RobustToolbox/Robust.Shared/Physics/PhysicsConstants.cs:26`、`:21`、`:33`、`:35` |
| `AttachmentLimit(ComponentFactory)` | 32 个网络字段 | 超过抛 `NotSupportedException` | `RobustToolbox/Robust.Shared/GameObjects/ComponentFactory.cs:199` 到 `:207` |
| `MapFormatVersion` | 7 | 地图 YAML 格式版本 | `RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:43` |

## C. 核心算法伪代码 / 公式

### C.1 定向事件分发（原型缓存 + 安全迭代）

```text
RaiseLocalEvent(uid, event, broadcast=false):
    subs = EventDataById[EventIdx(event)]          # 事件无订阅则直接返回
    if subs 有顺序约束且未计算: UpdateOrderSeq(...)  # 拓扑排序一次
    if broadcast 且存在广播处理器:
        EntDispatchMerged(uid, subs, subs.BroadcastRegistrations, event)
    else:
        EntDispatch(uid, subs, event)

EntDispatch(uid, data, event):
    arch = _entArchetypes[uid.Id]
    if arch == NoArchetype: return
    entries = data.Archetypes[GetDispatchIndex(arch)]
    if entries == null:
        entries = []
        for comp in Archetype(arch).Components:
            if comp 订阅了该事件: entries.Add((comp, denseIndex(comp), registration))
        entries.SortBy(registration.Order)       # 稳定排序，同序保持组件顺序
        data.Archetypes[dispatchIndex(arch)] = entries
    for e in entries:
        if TryGetComponentForEvent(uid, e.Component, e.DenseIndex, out comp):  # 跳过已删组件
            e.Registration.Handler(uid, comp, ref event)
```

来源：`EntityEventBus.Directed.cs:255`、`:533`、`:562`、`:583`。要点：`entries` 只生成一次；循环内不持有组件引用，处理器增删组件不会破坏遍历。

### C.2 大气跨帧状态机（时间预算 + 断点续跑）

```text
UpdateProcessing(frameTime):
    stopwatch.Restart()
    if not simulationPaused: 收集所有 GridAtmosphereComponent 实体到 _currentRunAtmosphere
    simulationPaused = true
    for idx = _currentRunAtmosphereIndex .. Count-1:
        ent = _currentRunAtmosphere[idx]
        if 已删除/已暂停/未模拟: continue
        state = ProcessAtmosphere(ent, map, frameTime)
        if state == Return: return          # 预算耗尽，保留 _currentRunAtmosphereIndex
        if state == Finished: continue
    simulationPaused = false                 # 全部完成，下次重新收集

ProcessAtmosphere(ent, map, frameTime):
    atmosphere.Timer += frameTime
    if atmosphere.Timer < AtmosTime (= 1/atmos.tickrate): return Continue
    atmosphere.Timer -= AtmosTime
    loop 一次状态迁移:
        Revalidate  → 若超时 {ProcessingPaused=true; return Return} → (Monstermos? TileEqualize : ActiveTiles)
        TileEqualize→ ... → ActiveTiles → (ExcitedGroups? ExcitedGroups : HighPressureDelta)
        ... → DeltaPressure → Hotspots → (Superconduction? Superconductivity) → PipeNet → AtmosDevices → Revalidate; done
    atmosphere.UpdateCounter++; return Finished

每个阶段内:
    if not ProcessingPaused: 把活跃集合拷入 CurrentRun* 队列
    while 队列出队 tile:
        处理一个 tile
        if 每处理 30 个 且 stopwatch.Elapsed >= atmos.max_process_time:
            return false        # 调用方置 ProcessingPaused 并保留队列
```

来源：`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` 到 `:812`、`:330` 到 `:340`；`Content.Shared/CCVar/CCVars.Atmos.cs:123`、`:129`。

### C.3 LINDA 单格扩散（顺序无关 + 兴奋组合并）

```text
ProcessCell(grid, tile, fireCount):
    if tile.Air == null: RemoveActiveTile; return
    if tile.ArchivedCycle < fireCount: Archive(tile, fireCount)   # AirArchived = new GasMixture(Air)  ← 1/5 耗时热点
    tile.CurrentCycle = fireCount
    nAdj = 统计 tile.AdjacentBits 中可流通方向数
    for dir in 4 个方向 where AdjacentBits 有 dir:
        enemy = tile.AdjacentTiles[dir]; if enemy?.Air == null: continue
        if fireCount <= enemy.CurrentCycle: continue             # 本周期已处理
        Archive(enemy, fireCount)
        shouldShare = (ExcitedGroups 且两者均属于兴奋组)            # 合并不同兴奋组
                      or CompareExchange(tile, enemy) != NoExchange
        if shouldShare:
            tile.AddActiveTile(enemy) / 加入或新建兴奋组
            diff = Share(tile, enemy, nAdj)                       # 基于 AirArchived 计算交换量
            if not MonstermosEqualization: ConsiderPressureDifference(...)
            LastShareCheck(tile)                                  # 用于兴奋组冷却
    if tile.Air != null: React(tile.Air, tile)                    # 气体反应
    InvalidateVisuals(...)
    if 温度 > 超导阈值: 尝试 ConsiderSuperconductivity; 若参与则 remove=false
    if ExcitedGroups 且无兴奋组 且 remove: RemoveActiveTile(tile)
```

来源：`Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11` 到 `:115`、`:117`、`:121`；`Content.Shared/Atmos/TileAtmosphere.cs:154`。

### C.4 理想气体压强与兴奋组解散

- 压强：`Pressure = TotalMoles * R * Temperature / Volume`（`Content.Shared/Atmos/GasMixture.cs:50` 到 `:56`），`TotalMoles = TensorPrimitives.Sum(Moles)`（`:43` 附近）；温度被钳制在 `[TCMB=2.7K, Tmax=262144K]`（`Atmospherics.cs:61`）。
- 标准格：`MolesCellStandard = OneAtmosphere * CellVolume / (T20C * R)`（`Atmospherics.cs:77`），`CellVolume=2500L`，`OneAtmosphere=101.325 kPa`，`T20C=293.15K`。
- 兴奋组：当组内交换量持续低于 `MinimumAirToSuspend = MolesCellStandard * 0.1`，且经过 `ExcitedGroupBreakdownCycles=4` 等周期后，`ExcitedGroupSelfBreakdown` 把组内瓦片氧/氮/温度按总量均分并解散（`ExcitedGroup.cs:4` 到 `:13`、`:33` 附近；`AtmosphereSystem.Processing.cs` 的 `ProcessExcitedGroups`）。

### C.5 HTN 规划（带回溯的深度优先分解）

```text
Process(rootTask, blackboard):
    stack = [rootTask]; decompHistory = []; finalPlan = []; appliedStates = []
    btrIndex = 0; primitiveCount = 0; processed = 0
    while stack 非空:
        task = stack.Pop()
        if processed++ > rootTask.MaximumTasks: throw
        if task 是 CompoundTask:
            await SuspendIfOutOfTime()                       # 20ms 可挂起
            if TryFindSatisfiedMethod(task, stack, blackboard, ref btrIndex):
                decompHistory.Push({Blackboard=blackboard.ShallowClone(), CompoundTask=task,
                                    BranchTraversal=btrIndex, PrimitiveCount=primitiveCount})
                primitiveCount = 0; btrIndex = 0
            else:
                RestoreToLastDecomposedTask(...)             # 回溯：弹出最近分解点，btrIndex+1，重试
        else:                                                # PrimitiveTask
            await SuspendIfOutOfTime()
            if PrimitiveConditionMet(task, blackboard, appliedStates):
                primitiveCount++; finalPlan.Add(task)
            else:
                RestoreToLastDecomposedTask(...)
    if finalPlan 为空: return null
    return HTNPlan(finalPlan, branchTraversalRecord, appliedStates)

PrimitiveConditionMet(task, blackboard, appliedStates):
    for pre in task.Preconditions: if not pre.IsMet(blackboard): return false
    (valid, effects) = await task.Operator.Plan(blackboard, cancellation)   # 规划期可做寻路/选目标
    if not valid: return false
    若 effects 非空: 写入 blackboard（回溯时整体丢弃）
    appliedStates.Add(effects); return true
```

来源：`Content.Server/NPC/HTN/HTNPlanJob.cs:39` 到 `:205`；执行侧见 `Content.Server/NPC/HTN/HTNSystem.cs:342` 到 `:430`。

### C.6 客户端预测与回滚

```text
每帧（客户端）:
    ping = (ServerChannel.Ping/1000) + PredictLagBias
    lagTickCount = ceil(TickRate * ping / TimeScale)
    predictionTarget = LastProcessedTick + TargetBufferSize + lagTickCount + PredictTickBias
    if IsPredictionEnabled:
        PredictionNeedsResetting = true
        PredictTicks(predictionTarget)
    _entities.TickUpdate(TickPeriod, noPredictions=!IsPredictionEnabled)

PredictTicks(target):
    while CurTick < target:
        CurTick += 1
        应用 Tick <= CurTick 的输入命令与系统消息
        if CurTick != target:                             # target 留给主循环正常执行
            EntitySystemManager.TickUpdate(TickPeriod, noPredictions=false)
            ProcessEventQueue(); ProcessQueueudDeletions()

收到服务器状态并 ApplyGameState 时:
    ResetPredictedEntities():
        TransformSystem.Reset()
        if not PredictionNeedsResetting: return
        删除所有 PredictedSpawnComponent 实体
        for entity in ClientDirtySystem.DirtyEntities:
            last = 服务器最后状态
            对 CreationTick > LastRealTick 的预测新增组件：若服务器无则移除，否则清 CreationTick
            对 LastModifiedTick > LastRealTick 的组件：
                if 实体在 PVS 外: 记录到 _detachedDirtyComponents
                else: RaiseComponentEvent(ComponentHandleState(serverState, null))
                LastModifiedTick = LastRealTick
            移除预测新增组件；补回预测删除组件
        PredictionNeedsResetting = false
    ApplyGameState(curState, nextState)   # 必要时合并多状态并做插值
```

来源：`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:612` 到 `:710`、`:704` 起、`:435` 起；`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`。

### C.7 电力网络：事件驱动重连 + 分层并行求解

```text
[事件驱动阶段 —— 只在拓扑变化时发生]
ComponentInit / ComponentShutdown / ComponentRemove / EntityPaused / EntityUnpaused:
    PowerNetSystem 为组件分配或归还 PowerState 中的 Load/Supply/Battery 槽位
    节点组变更（NodeGroupSystem 合并/拆分）→ PowerNet.QueueNetworkReconnect()
        → _powerNetReconnectQueue.Add(net)（HashSet 去重，O(1)）
    同 tick 内多次变更只保留一次重连

[每 tick 求解 —— PowerNetSystem.Update(frameTime)]
    ReconnectNetworks():
        for net in _apcNetReconnectQueue: 重建 ApcNet 的 Loads/BatterySupplies/... 列表
        for net in _powerNetReconnectQueue: 重建 PowerNet 的 Loads/Supplies/BatteryLoads/...
        清空两个队列
    RaiseLocalEvent(new NetworkBatteryPreSync())          # BatteryComponent → NetworkBattery
    _solver.Tick(frameTime, _powerState, _parMan):
        ClearLoadsAndSupplies(state)                       # 非暂停负载归零
        state.GroupedNets ??= GroupByNetworkDepth(state)   # 按网络依赖高度分组
        for layer in state.GroupedNets:                    # 同层网络互不依赖
            parallel.ProcessNow(UpdateNetworkJob(layer), layer.Count)
        ClearBatteries(state); UpdateRampPositions(frameTime, state)   # 电池斜坡
    RaiseLocalEvent(new NetworkBatteryPostSync())          # NetworkBattery → BatteryComponent
    遍历 ApcPowerReceiver/PowerConsumer/PowerNetworkBattery：
        只有值真正变化时才 Dirty 并 RaiseLocalEvent(PowerChangedEvent/...)
```

来源：`Content.Server/Power/EntitySystems/PowerNetSystem.cs:187`、`:276` 到 `:305`；`Content.Server/Power/Pow3r/BatteryRampPegSolver.cs:37` 到 `:72`；`Content.Server/Power/NodeGroups/PowerNet.cs:42` 到 `:120`。适配到 WorldBox：把“每 tick 全量重算的关系图”改成“拓扑变化才重建 + 每 tick 只做数值求解”，并像这里一样用 HashSet 队列把同一 tick 的多次拓扑变化合并。

### C.8 爆炸队列的时间片推进

```text
ExplosionSystem.Update(frameTime):
    if _activeExplosion == null and _explosionQueue.Count == 0: return
    stopwatch.Restart()
    tilesRemaining = explosion.tiles_per_tick              # 默认 100
    while tilesRemaining > 0 and stopwatch.Elapsed < explosion.max_tick_time:  # 默认 7ms
        if _activeExplosion == null:
            if max_tick_time - 1ms < elapsed: break        # 留时间余量再生成新爆炸
            if not _explosionQueue.TryDequeue(out queued): break
            _activeExplosion = SpawnExplosion(queued)
            if SleepNodeSys: NodeGroupSystem.PauseUpdating = true; PathfindingSystem.PauseUpdating = true
            if _activeExplosion.Area > single_tick_area_limit: break   # 超大爆炸让出 tick
        processed = _activeExplosion.Process(tilesRemaining)           # 逐瓦片洪泛 + 收集受影响实体
        tilesRemaining -= processed
        if _activeExplosion.FinishedProcessing:
            给视觉实体加 TimedDespawnComponent；_activeExplosion = null
```

来源：`Content.Server/Explosion/EntitySystems/ExplosionSystem.Processing.cs:40`、`:77` 到 `:125`、`:460`；`Content.Shared/CCVar/CCVars.Explosion.cs:15`、`:68`、`:100`。WorldBox 中的“天灾/核弹/陨石/大范围改造”可直接套用：排队 + 每 tick 处理量上限 + 毫秒预算 + 大面积任务顺延 + 期间暂停派生图结构重建。

## D. 端到端调用链

### D.1 伤害链路（从一次攻击到昏迷状态与客户端表现）

1. **触发**：任何来源（近战/子弹/爆炸/试剂）构造 `DamageSpecifier` 并调用 `DamageableSystem.ChangeDamage(ent, damage, ...)`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:120`）。
2. **前置事件**：抛出 `BeforeDamageChangedEvent`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:137` 到 `:138`），`SharedGodmodeSystem.OnBeforeDamageChanged`（`Content.Shared/Damage/Systems/SharedGodmodeSystem.cs:34`）等可取消。
3. **抗性与修正**：`DamageSpecifier.ApplyModifierSet(damage, modifierSet)`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:147`）→ 抛 `DamageModifyEvent`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:158` 附近，会按 `IInventoryRelayEvent` 中继给护甲）→ 全局修正系数 → 抛 `DamageDealtEvent`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:162` 到 `:163`）。
4. **落账**：`DamageableSystem.OnDamageDealt`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:219`）读取 `InjurableComponent`，按 `SupportsType(DamageContainer, type)` 过滤并更新 `DamageableComponent.Damage.DamageDict`（`:227` 到 `:244` 附近），再调 `OnEntityDamageChanged`（`Content.Shared/Damage/Systems/DamageableSystem.cs:48`）。
5. **派生结算**：`OnEntityDamageChanged` 重算 `DamagePerGroup`/`TotalDamage`、`Dirty(ent)`（触发 `EntityDirtied` → `PvsSystem.Dirty.cs:50` 记录脏实体）、更新外观、抛 `DamageChangedEvent`（`DamageableSystem.cs:85`）。
6. **状态切换**：`MobThresholdSystem.OnDamaged`（`Content.Shared/Mobs/Systems/MobThresholdSystem.cs:410`）→ `CheckThresholds`（`:336`）比较 `MobThresholdsComponent.Thresholds`，调用 `MobStateSystem` 进入 `Critical/Dead` 并抛 `MobStateChangedEvent`；`NPCSystem.OnMobStateChange` 让 NPC 睡眠（`Content.Server/NPC/Systems/NPCSystem.cs` 尾部）；`DoAfterComponent` 因 `DamageDealtEvent` 取消满足条件的动作（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:82` 到 `:100`）。
7. **网络同步**：tick 末 `BaseServer.Update` → `_stateManager.SendGameStateUpdate()`（`RobustToolbox/Robust.Server/BaseServer.cs:764`）→ `ServerGameStateManager.SendGameStateUpdate`（`RobustToolbox/Robust.Server/GameStates/ServerGameStateManager.cs:65`）→ `PvsSystem.SendGameStates`（`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`）对脏实体调用 `ComponentGetState` 处理器 → `DamageableGetState`（`DamageableSystem.Events.cs:189`）产生 `DamageableComponentState`。
8. **客户端应用与回滚**：`ClientGameStateManager` 收到状态后 `ResetPredictedEntities`（`ClientGameStateManager.cs:704`）→ `ApplyGameState` 调用 `DamageableHandleState`（`DamageableSystem.Events.cs:198`），计算 `delta` 并本地调用 `OnEntityDamageChanged`，于是客户端同样触发阈值、减速、飘字与 UI 更新，并与服务器对齐。

### D.2 交互 → DoAfter → 反应链路（简述）

输入命令由客户端发出并经 `ServerEntityManager` 按 tick 排队派发（`RobustToolbox/Robust.Server/GameObjects/ServerEntityManager.cs:170` 附近）；`SharedInteractionSystem.HandleUseInteraction`（`Content.Shared/Interaction/SharedInteractionSystem.cs:326`）调用 `InRangeUnobstructed`（`:659` 起）后触发 `InteractUsing`（`:1040`）→ 交互组件调用 `SharedDoAfterSystem.TryStartDoAfter`（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:248`）；时间到后 `TryComplete`（`Content.Shared/DoAfter/SharedDoAfterSystem.Update.cs:173`）抛 `DoAfterEvent`；处理器可能向目标溶液 `TryAddReagent`（`SharedSolutionContainerSystem.cs:522`）→ `UpdateChemicals`（`:403`）→ `FullyReactSolution`（`ChemicalReactionSystem.cs:273`）；最后 `ReactiveSystem.DoEntityReaction`（`Content.Shared/Chemistry/ReactiveSystem.cs:14`）抛 `ReactionEntityEvent`（`:31`、`:43`）→ `SharedEntityEffectsSystem.OnReactive`（`Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:25` 起）→ `ApplyEffects` → 可能调用 `ChangeDamage` 回到 D.1。

### D.3 客户端按键 → 预测 → 服务器权威 → 回滚对齐

1. **输入采集**：客户端输入管理器把按键映射为 `FullInputCmdMessage`（含 `InputSequence`、`Tick`、按键函数 ID、状态），`ClientGameStateManager` 在 `HandleInputMessage` 附近入队 `_pendingInputs`（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:41`、`:307` 附近），并通过网络发送给服务器（可靠或冗余不可靠，`net.input_redundant` 默认开启）。
2. **服务器排队**：`ServerEntityManager` 接收 `MsgInputCmds`，按会话维护有序输入队列；若输入 tick 早于 `LastScheduledInputTick` 则顺延，保证同一 tick 内消息顺序与客户端发送顺序一致（`RobustToolbox/Robust.Server/GameObjects/ServerEntityManager.cs:270` 到 `:305`、`:438` 到 `:454`）；在 `TickUpdate` 开头只派发 `SourceTick <= CurTick` 的 `MsgEntity`（`:170` 附近）。
3. **服务器权威模拟**：`BaseServer.Update`（`RobustToolbox/Robust.Server/BaseServer.cs:726`）调用 `EntityManager.TickUpdate`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272`）→ `EntitySystemManager.TickUpdate`（`:326`）→ Shared 系统（如 `SharedInteractionSystem.HandleUseInteraction`，`Content.Shared/Interaction/SharedInteractionSystem.cs:326`）处理输入命令，产生状态变化并 `Dirty(uid, comp)`（`EntityManager.cs:441`）。
4. **客户端预测**：客户端在等待服务器状态期间，`PredictTicks`（`ClientGameStateManager.cs:637`）把 `_pendingInputs` 中未确认的输入按 tick 重新绑定并执行 `InputSystem.PredictInputCommand`，再运行 `TickUpdate(noPredictions:false)`，因此本地立即看到移动/交互/DoAfter 进度。
5. **服务器状态广播**：同一服务器 tick 末 `BaseServer.Update` 调用 `_stateManager.SendGameStateUpdate()`（`BaseServer.cs:764`）→ `ServerGameStateManager.SendGameStateUpdate`（`RobustToolbox/Robust.Server/GameStates/ServerGameStateManager.cs:65`）→ `PvsSystem.SendGameStates`（`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`）：按每玩家 PVS 可见集与脏缓冲（`PvsSystem.Dirty.cs:50`）决定要发的实体与组件，调用各组件的 `ComponentGetState` 处理器并序列化压缩。
6. **客户端对齐**：收到 `MsgState` 后 `ClientGameStateManager.ApplyGameState`（`ClientGameStateManager.cs:435`）先对每个状态执行 `ResetPredictedEntities`（`:704`）——删除 `PredictedSpawnComponent` 预测实体、对脏组件用 `ComponentHandleState` 写回服务器最后状态、移除预测新增组件、补回预测删除组件；然后应用新状态并更新 `LastProcessedTick/CurTick`；下一帧再按新的输入重新预测。客户端 `ClientDirtySystem` 记录哪些实体在预测中被改动，是回滚的索引来源。

**为什么这条链值得抄**：它把“多人同步”压缩成三个可验证的组件契约——(a) 组件状态必须能完整序列化（`GetState/HandleState` 幂等）；(b) 预测期的修改必须 `Dirty` 以便回滚；(c) 系统要么是纯 Shared 逻辑可预测，要么显式声明 `UpdatesOutsidePrediction`。对单机 WorldBox-like，这条链可裁掉“网络发送”，保留“输入命令 → 预测 tick → 脏记录 → 从快照回滚/重放”，用于确定性回放、时间倒流与调试“如果当时不这么做”。

## E. 证据锚点索引（≥30 条，全部已用脚本核对存在）

| # | 符号/机制 | 锚点 |
|---:|---|---|
| 1 | `EntitySystem : IEntitySystem` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:25` |
| 2 | `EntitySystem.UpdatesAfter` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:73` |
| 3 | `EntitySystem.UpdatesBefore` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:77` |
| 4 | `EntitySystem.Update` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:107` |
| 5 | `EntitySystem.QueueLocalEvent` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156` |
| 6 | `EntitySystemManager.Initialize`（反射发现） | `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:154` |
| 7 | `EntitySystemManager.CalculateUpdateOrder` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` |
| 8 | `EntitySystemManager.TickUpdate` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:326` |
| 9 | `EntityEventBus.LockSubscriptions` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:395` |
| 10 | `EntityEventBus.EntAddSubscription` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:430` |
| 11 | `EntityEventBus.BuildArchetypeEntries` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533` |
| 12 | `EntityEventBus.EntDispatch` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:562` |
| 13 | `EntityEventBus.EntDispatchMerged` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:583` |
| 14 | `EntityEventBus.UpdateOrderSeq` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` |
| 15 | `EntityEventBus.ProcessEventQueue` | `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134` |
| 16 | `Archetype` | `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9` |
| 17 | `CompIdx` 静态计数器 | `RobustToolbox/Robust.Shared/GameObjects/CompIdx.cs:57` |
| 18 | `ComponentFactory.DoAutoRegistrations` | `RobustToolbox/Robust.Shared/GameObjects/ComponentFactory.cs:465` |
| 19 | `ComponentFactory.RegisterNetworkedFields` | `RobustToolbox/Robust.Shared/GameObjects/ComponentFactory.cs:196` |
| 20 | `EntityManager.TickUpdate` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272` |
| 21 | `EntityManager.DirtyInternal` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441` |
| 22 | `EntityManager.InitializeAndStartEntity` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:1025` |
| 23 | `EntityManager.RunMapInit` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:1084` |
| 24 | `LifeAddToEntity` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:16` |
| 25 | `LifeShutdown` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:66` |
| 26 | `EntityQuery<TComp1>` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2086` |
| 27 | `EntityQueryEnumerator<TComp1>` | `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698` |
| 28 | `GameLoop.Run` | `RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140` |
| 29 | `BaseServer.Update` | `RobustToolbox/Robust.Server/BaseServer.cs:726` |
| 30 | `ServerGameStateManager.SendGameStateUpdate` | `RobustToolbox/Robust.Server/GameStates/ServerGameStateManager.cs:65` |
| 31 | `PvsSystem.SendGameStates` | `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202` |
| 32 | `PvsSystem.DirtyBufferSize` | `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:47` |
| 33 | `ClientGameStateManager.PredictTicks` | `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637` |
| 34 | `ClientGameStateManager.ResetPredictedEntities` | `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704` |
| 35 | `EntityPrototype.GetLoadPlan` | `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:255` |
| 36 | `EntityPrototype.LoadEntityFromPlan` | `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:320` |
| 37 | `EntitySerializer.MapFormatVersion` | `RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:43` |
| 38 | `SharedPhysicsSystem.SimulateWorld` | `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:256` |
| 39 | `SharedMapSystem.SetTile` | `RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Grid.cs:868` |
| 40 | `AtmosphereSystem.Update` | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:98` |
| 41 | `AtmosphereSystem.UpdateProcessing` | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` |
| 42 | `AtmosphereSystem.ProcessAtmosphere` | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:682` |
| 43 | `AtmosphereSystem.ProcessCell`（LINDA） | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11` |
| 44 | LINDA 归档热点 TODO | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:121` |
| 45 | `EqualizePressureInZone`（Monstermos） | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:29` |
| 46 | `ProcessDeltaPressure` | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:472` |
| 47 | `GasMixture.Pressure` | `Content.Shared/Atmos/GasMixture.cs:50` |
| 48 | `TileAtmosphere.AirArchived` | `Content.Shared/Atmos/TileAtmosphere.cs:154` |
| 49 | `PowerNetSystem.Update` | `Content.Server/Power/EntitySystems/PowerNetSystem.cs:276` |
| 50 | `BatteryRampPegSolver.Tick` | `Content.Server/Power/Pow3r/BatteryRampPegSolver.cs:37` |
| 51 | `PowerState.NodeId` | `Content.Server/Power/Pow3r/PowerState.cs:26` |
| 52 | `Pow3r.PowerState.GenIdStorage` | `Content.Server/Power/Pow3r/PowerState.cs:84` |
| 53 | `DamageableSystem.ChangeDamage` | `Content.Shared/Damage/Systems/DamageableSystem.API.cs:120` |
| 54 | `DamageableSystem.OnEntityDamageChanged` | `Content.Shared/Damage/Systems/DamageableSystem.cs:48` |
| 55 | `DamageableSystem.OnDamageDealt` | `Content.Shared/Damage/Systems/DamageableSystem.Events.cs:219` |
| 56 | `DamageableHandleState` | `Content.Shared/Damage/Systems/DamageableSystem.Events.cs:198` |
| 57 | `MobThresholdSystem.OnDamaged` | `Content.Shared/Mobs/Systems/MobThresholdSystem.cs:410` |
| 58 | `BodySystem.OnBodyEntInserted` | `Content.Shared/Body/BodySystem.cs:52` |
| 59 | `RespiratorSystem.Update` | `Content.Server/Body/Systems/RespiratorSystem.cs:75` |
| 60 | `MetabolizerSystem.Update` | `Content.Shared/Metabolism/MetabolizerSystem.cs:85` |
| 61 | `SharedSolutionContainerSystem.UpdateChemicals` | `Content.Shared/Chemistry/EntitySystems/SharedSolutionContainerSystem.cs:403` |
| 62 | `ChemicalReactionSystem.FullyReactSolution` | `Content.Shared/Chemistry/Reaction/ChemicalReactionSystem.cs:273` |
| 63 | `SharedEntityEffectsSystem.TryApplyEffect` | `Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113` |
| 64 | `HTNSystem.UpdateNPC` | `Content.Server/NPC/HTN/HTNSystem.cs:178` |
| 65 | `HTNPlanJob.Process` | `Content.Server/NPC/HTN/HTNPlanJob.cs:39` |
| 66 | `PathfindingSystem.Update` | `Content.Server/NPC/Pathfinding/PathfindingSystem.cs:100` |
| 67 | `SharedDoAfterSystem.TryStartDoAfter` | `Content.Shared/DoAfter/SharedDoAfterSystem.cs:248` |
| 68 | `SharedInteractionSystem.HandleUseInteraction` | `Content.Shared/Interaction/SharedInteractionSystem.cs:326` |
| 69 | `ExplosionSystem.Update` | `Content.Server/Explosion/EntitySystems/ExplosionSystem.Processing.cs:77` |
| 70 | `EventManagerSystem.TotalWeight` 计算 | `Content.Server/StationEvents/EventManagerSystem.cs:113` |
| 71 | `ServerGameTicker.RoundFlow.InRound` | `Content.Server/GameTicking/ServerGameTicker.RoundFlow.cs:398` |
| 72 | `Content.Server.EntryPoint.Init` | `Content.Server/Entry/EntryPoint.cs:94` |
| 73 | `YAMLLinter.ValidateInstance` | `Content.YAMLLinter/Program.cs:81` |
| 74 | `ByRefEventAnalyzer` 规则 | `RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17` |
| 75 | `AccessAttribute` | `RobustToolbox/Robust.Shared/Analyzers/AccessAttribute.cs:53` |

## F. 术语 / 枚举速查

| 术语/枚举 | 含义 | 锚点 |
|---|---|---|
| `EntityUid` / `NetEntity` | 本地实体句柄 / 跨网络实体句柄 | `RobustToolbox/Robust.Shared/GameObjects/EntityUid.cs:36`、`EntityManager.Network.cs:17` |
| `CompIdx` / `CompName` | 组件紧凑索引 / 原型 YAML 中组件名 | `CompIdx.cs:12`、`ComponentFactory.cs:160` 起 |
| `Archetype` | 一组固定组件组合的“原型”，用于事件分发缓存与（未来的）查询 | `Archetype.cs:9` |
| Directed event（定向事件） | 在特定实体上抛出、只有该实体拥有的组件订阅者处理的事件 | `EntityEventBus.Directed.cs:21` |
| Broadcast event（广播事件） | 不针对实体、所有订阅系统都收到的事件 | `EntityEventBus.Broadcast.cs:108` |
| `[ByRefEvent]` | 以 `ref` 传递的结构体事件，避免分配，分析器强制 | `RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17` |
| `Dirty(uid, comp)` | 标记组件在当 tick 被修改，驱动网络/预测/回滚 | `EntityManager.cs:441` |
| `ComponentLifeStage` | `PreAdd→Adding→Added→Initializing→Initialized→Starting→Running→Stopping→Stopped→Removing→Deleted` | `Component.cs` 尾部枚举 |
| `EntityLifeStage` | `PreInit→Initializing→Initialized→MapInitialized→…→Terminating` | `EntityManager.cs` 与 `MetaDataComponent` 使用 |
| `MapInitEvent` | 实体完成初始化与启动后、在地图加载完成时抛一次的定向事件 | `EntityManager.cs:1084` |
| `PVS`（Potentially Visible Set） | 每个客户端可见实体集合的裁切与同步机制 | `PvsSystem.cs:29`、`:202` |
| `PvsPriority` | 元数据标志，使灯/遮挡器等有更大可见范围 | `CVars.cs:300` 附近 |
| `LINDA` | 按瓦片活跃集合处理气体扩散的大气算法（归档保证顺序无关） | `AtmosphereSystem.LINDA.cs:11`、`TileAtmosphere.cs:154` |
| `Monstermos` | 区域级压力均衡与爆炸减压算法，带 BFS 上限 | `AtmosphereSystem.Monstermos.cs:29`、`Atmospherics.cs:216` |
| `ExcitedGroup` | LINDA 中把互相交换的小群瓦片聚合处理的优化结构 | `ExcitedGroup.cs` |
| `Hotspot` | 瓦片级火焰状态（温度/体积/State） | `Hotspot.cs:8` |
| `DoAfter` | 可取消、可预测的计时动作原语 | `SharedDoAfterSystem.cs:19` |
| `HTN`（Hierarchical Task Network） | 分层任务网络规划：Compound/Primitive 任务、分支前置条件、操作符 | `Content.Server/NPC/HTN/HTNSystem.cs:19`、`HTNPlanJob.cs:39` |
| `Blackboard` | NPC 规划/执行共享的键值黑板 | `HTNPlanJob.cs`、`NPCBlackboard.cs` |
| `BTR`（Branch Traversal Record） | HTN 计划的分支选择记录，用于部分重规划与调试 | `HTNPlanJob.cs:140` 附近、`Content.Server/NPC/HTN/HTNComponent.cs:58` 附近 |
| `NodeContainer` / `NodeGroup` | 管道/电线的节点容器与连通组抽象 | `NodeContainerComponent.cs:10`、`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:22` |
| `PowerNet` / `ApcNet` | 高压/中压电网组 / APC 低压电网组 | `PowerNet.cs:26`、`PowerNetSystem.cs` |
| `Pow3r` | 电力求解器与状态模型命名空间 | `Content.Server/Power/Pow3r/` |
| `ReagentPrototype` / `ReactionPrototype` | 试剂与化学反应的数据原型 | `Resources/Prototypes/Reagents/medicine.yml:1`、`Resources/Prototypes/Recipes/Reactions/cleaning.yml:1` |
| `EntityEffect` / `EntityCondition` | 数据驱动效果与条件组件 | `SharedEntityEffectsSystem.cs:113` |
| `EntityTable` | 原型化加权随机实体生成表（事件、地图生成等复用） | `Content.Server/StationEvents/EventManagerSystem.cs:41` 起 |
| `GameRunLevel` | `PreRoundLobby / InRound / PostRound` 回合阶段 | `ServerGameTicker.RoundFlow.cs:398`、`:451`、`:630` |
| `FixedPoint2` | 两位小数的化学/伤害定点数 | `Content.Shared/FixedPoint/FixedPoint2.cs:13` |
| `DungeonJob` / `IDunGenLayer` | 程序化地牢的分层时间片生成 | `Content.Shared/Procedural/`、`Content.Server/Procedural/DungeonJob/` |
| `RSI` | 内容贴图元数据包（`.rsi/meta.json`，带许可与状态列表） | `README.md`、`.github/workflows/validate-rsis.yml` |
| `YAML Linter` | 起真实 server/client 校验原型的工具 | `Content.YAMLLinter/Program.cs:81` |

## G. 未验证项与待核验清单

1. **`NodeGroupSystem.PauseUpdating` 的单 bool 语义**：爆炸开始时置真、结束时置假（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56`）；若同一时刻有两个大爆炸或手动/自动路径交错，是否会出现提前恢复的竞态未验证（[推断] 风险）。
2. **PVS 对高延迟客户端的行为**：注释称 `DirtyBufferSize=20` 时 ping 超过 `20/30≈0.67s` 会把所有实体当成新进入（`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:45` 到 `:51`），但未实际构造高延迟会话验证。
3. **地图格式与原型迁移的边界**：`Resources/migration.yml` 仅覆盖实体原型 ID 重命名；组件字段重命名/删除是否有泛化迁移机制未逐项核验（[推断] 依赖 `[DataField]` 兼容与 `ISerializationHooks`）。
4. **Mod 加载细节**：`ModLoader`（`RobustToolbox/Robust.Shared/ContentPack/ModLoader.cs:21`）与 `ModUpdateLevel` 的存在已确认，但第三方 mod 的清单格式、程序集加载边界、签名/版本检查未读。
5. **回放格式与确定性**：`IReplayRecordingManager.RecordServerMessage`（`RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`）与 `Content.Replay` 存在已确认；回放是“消息流重放”而非确定性重算，其文件结构与是否能逐帧复现未验证。
6. **客户端渲染与 UI 性能**：未测或读渲染批处理、字体/贴图图集、XAML 绑定开销；对客户端帧率瓶颈没有量化结论。
7. **基准测试结果**：`Content.Benchmarks` 的代码与参数已读（如 `PlayerCount=1,8,80`），但未运行，故没有实测 FPS/tick 耗时/带宽数字；报告中的数字全部是源码常量或作者注释。
8. **数据库与账号系统**：`Content.Server.Database/Migrations/` 存在，但 EF Core 迁移如何与时序数据库升级配合未读。
9. **`Content.Client` 侧预测逻辑的完整性**：只确认了 `ClientGameStateManager`、`ClientGameTiming`、`ClientDirtySystem` 与若干 `ComponentHandleState`；未逐一核验哪些 Shared 系统显式遵守/违反预测规则（例如哪些系统 `UpdatesOutsidePrediction=true`）。
10. **行号漂移**：所有 `path:line` 基于 commit `e283f8c306a0e4a610d14007e46834db434040ff`；浅克隆之外如有改动需按符号名重新定位。

## H. 补充：迁移自检清单与反例速查

### H.1 哪些机制值得抄、什么时候不该抄

| 机制 | 建议采用条件 | 不建议采用的场景 | 若采用，最小验证方式 |
|---|---|---|---|
| 定向事件总线 + 原型分发表 | 元素/建筑/规则数 > 20 且相互触发多；实体数 ≤ 10 万 | 只有几千个均匀格点、每格每 tick 都要按固定顺序遍历的元胞自动机（直接 SoA 数组循环更快） | 对比“每实体逐事件回调”与“每 tick 全量遍历”的耗时与分配量 |
| 组件脏标记 + 状态快照 | 需要存档增量、回放、LOD 更新、网络同步或 Undo | 纯单机实时模拟且从不保存/回放 | 记录每 tick 脏实体占比；若长期 >50%，说明被当作“每 tick 全标记”，应改为显式 Dirty |
| 时间片预算状态机 | 单个大世界/大网格模拟耗时超过 1–3ms/帧 | 模拟对象很少（<1000 瓦片）、单帧可全量算完 | 人为放大世界 10 倍，观察帧时间是否被截平在预算附近 |
| 源码生成（订阅/状态/暂停） | 团队 > 3 人、组件 > 50、要求约定一致 | 单人原型期、快速试错 | 统计手写样板行数 vs 生成行数；确认 IDE 跳转可用 |
| HTN 规划 | 需要多步、有条件、可回溯的个体行为，且数量有限（几十到几百） | 上千个简单单位（放牧、行军、搬运） | 测每 tick 计划队列耗时与活跃 NPC 数；超过预算即降级为状态机/效用选择 |
| 分层并行求解 | 网络/区域之间无共享写，且能按依赖深度分层 | 全局共享资源（外交、统一市场、全局事件）或极小任务（线程开销大于收益） | 对比 1 线程 vs N 线程在目标规模下的耗时，确认分组规模均衡 |
| 数据驱动效果/条件 DSL | 规则种类多、数值需频繁调、非程序员参与内容制作 | 每种规则都带复杂专用算法且几乎不复用 | 统计“新增一个效果需要改几个 C# 文件”；理想是 0 或 1 |
| 原型 ID 迁移表 | 已有存档/地图长期维护，且会重命名/删除原型 | 开发早期尚无正式存档格式 | 在旧存档上做一次改名加载测试 |

### H.2 典型反例速查（WorldBox-like 中容易重犯的错）

1. **把所有东西做成“每 tick 管理器全量扫描”。** SS14 已因此留下 `PowerNetSystem` 全量查询 TODO（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:292`）；WorldBox 的“每 tick 遍历所有村民找目标”在 10 万单位时会变成 O(N×M)。应改为事件驱动唤醒 + 活跃集合 + 空间索引（如 `EntityLookupSystem` 的 `DynamicTree`，`RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:237`）。
2. **用全局布尔开关暂停/关闭子系统。** SS14 的 `PauseUpdating` 是单个 bool（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56`），仅在“同一时间只有一个大爆炸”的假设下成立；WorldBox 的多天灾并发应使用“作用域令牌/引用计数”，并在日志中记录谁持有暂停。
3. **在热循环里分配对象。** LINDA 的 `Archive` 每瓦片 `new GasMixture` 占 1/5 耗时（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:121`）；WorldBox 的气候/文明/人口热点更新应复用数组（`ArrayPool`）或用值类型/SoA。
4. **让事件处理器顺序依赖反射或注册顺序。** SS14 用拓扑排序与启动期重复/冲突检查（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` 到 `:60`）；WorldBox 应把顺序约束声明化，并在加载时验证无环。
5. **把存档等同于“序列化整个运行时”。** SS14 只落盘 `[DataField]` 且非 `Unsaved` 的组件字段，AI 计划等运行时状态读档后重建（`Content.Server/NPC/HTN/HTNComponent.cs:24` 的 TODO）；WorldBox 的“文明记忆/任务队列”应设计成可从世界状态重建，或显式版本化。
6. **数据驱动把复杂逻辑硬塞进 YAML。** SS14 站点事件选择逻辑仍写在 C#（`Content.Server/StationEvents/EventManagerSystem.cs:113` 起），并在注释里自嘲“YAML slop”；WorldBox 应区分为：数据描述（原型/数值/效果列表）与算法（选择、匹配、调度）。
7. **不设预算与上限。** SS14 几乎所有大规模模拟都有 cvar 上限（大气 3ms、爆炸 100 格/7ms、寻路 256 请求/3ms、HTN 4ms/128 NPC、PVS 50/200/250）；WorldBox 若不做上限，后期“一个陨石/瘟疫/战争”就可能卡死主循环。
8. **测试只测纯函数，不跑真实模拟。** SS14 的 `Content.IntegrationTests` 用 `PoolManager` 起真实 server/client 跑 310 个测试文件（`Content.IntegrationTests/PoolManager.cs:75`），`Content.YAMLLinter` 也起真实实例校验数据（`Content.YAMLLinter/Program.cs:81`）；WorldBox 应有“固定种子起世界跑 N tick 断言哈希/不变量”的冒烟测试。
