# 23-thrive 附录：数据结构、常量、公式、调用链与锚点索引

> 本附录与 `REPORT.md` 配套。所有路径相对 `repos/23-thrive`；行号来自当前检出提交（`7e87227`）。带 `[推断]`/`[归纳]` 的内容是分析判断，其余为源码/文档直接可证。

## A. 核心数据结构字段表

### A.1 ECS 组件（`struct`，Arch Archetype-Chunk 存储）

| 组件 | 文件:行 | 字段（类型） | 语义 / 备注 |
|---|---|---|---|
| `WorldPosition` | `src/engine/common_components/WorldPosition.cs:10-45` | `Position (Vector3)`, `Rotation (Quaternion)` | 逻辑世界唯一权威坐标；旋转必须经构造函数初始化，零值非法 |
| `CellProperties` | `src/microbe_stage/components/CellProperties.cs:16-62` | `Colour (Color)`, `UnadjustedRadius (float)`, `MembraneType (MembraneType)`, `MembraneRigidity (float)`, `Temperature (float)`, `CreatedMembrane (Membrane?)`（非存档）, `IsBacteria (bool)`, `HeatInitialized (bool)`（非存档）, `ShapeCreated (bool)`（非存档） | `Radius` 属性对细菌乘 0.5（第 79 行）；`IsBacteria` 随物种变化（第 52-56 行） |
| `OrganelleContainer` | `src/microbe_stage/components/OrganelleContainer.cs:15-171` | `Organelles (OrganelleLayout<PlacedOrganelle>?)`, `AvailableEnzymes`, `AvailableToxinTypes`, `SlimeJets`, `ThrustComponents`, `RotationComponents`, `ActomyosinComponents`, `ActiveCompoundDetections`, `ActiveSpeciesDetections`, `AgentVacuoleCount`, `IronBreakdownEfficiency`, `MucocystCount`, `RadiationProtection`, `HeatCollection`, `HexCount`, `OxygenUsingOrganelles`, `HydrogenSulfideProtection`, `HasSignalingAgent`, `HasBindingAgent`, `HasAxon`, `AllOrganellesDivided`, `OrganelleVisualsCreated`, `OrganelleComponentsCached`, `OrganellesCapacity`, `AverageToxinToxicity`, `RotationSpeed` | 后三项 `bool` 为脏/缓存标志（部分不入存档）；组件缓存列表加载后由器官重建（第 19-58 行） |
| `CompoundStorage` | `src/microbe_stage/components/CompoundStorage.cs:10-23` | `Compounds (CompoundBag)` | 引用类型袋；序列化整袋 |
| `CompoundAbsorber` | `src/microbe_stage/components/CompoundAbsorber.cs:10-59` | `TotalAbsorbedCompounds (Dictionary<Compound,float>?)`, `AbsorbRadius (float)`, `AbsorbSpeed (float)`, `AbsorptionRate (float)`, `OnlyAbsorbUseful (bool)` | `AbsorbSpeed != 0` 或 `OnlyAbsorbUseful == false` 时抛 `NotImplementedException`（第 20-48 行） |
| `BioProcesses` | `src/microbe_stage/components/BioProcesses.cs:9-53` | `ActiveProcesses (List<TweakedProcess>?)`, `ProcessStatistics (ProcessStatistics?)`, `ATPProductionSpeedModifier (float)`, `OverallSpeedModifier (float)` | `ProcessStatistics` 仅为玩家生成；速度修饰负值表示禁用 |
| `MicrobeAI` | `src/microbe_stage/components/MicrobeAI.cs:15-96` | `TimeUntilNextThink`, `PreviousAngle`, `TargetPosition`, `PursuitThreshold`, `ATPThreshold`, `FocusedPrey (Entity)`, `RespondingToMateCallFrom (Entity)`, `LastSmelledCompoundPosition (Vector3?)`, `PreviouslyAbsorbedCompounds (Dictionary<Compound,float>?)`, `CompoundsSearchWeights (Dictionary<Compound,float>?)`, `TimeSinceGameteShoot`, `GameteShootAttemptTimer`, `TimeUntilMateCallCheck`, `HasBeenNearPlayer` | 行为由 `MicrobeAIHelpers` 负责（同文件第 99-193 行） |
| `MicrobeSpeciesMember` | `src/microbe_stage/components/MicrobeSpeciesMember.cs:9-23` | `Species (MicrobeSpecies)` | 标注 `[ComponentIsReadByDefault]`，允许并行系统读 |
| `Engulfable` / `Engulfing` / `DigestiveSystem` / `OrganelleDamage` / `Health` / `Membrane` / `CellBurstEffect` 等 | `src/microbe_stage/components/` | 见对应文件 | 吞噬、消化、细胞器损伤、生命值、膜（速度/血量）、破裂特效（部分为表现） |
| `MicrobeControl` | `src/microbe_stage/components/MicrobeControl.cs:12-143` | `LookAtPoint (Vector3)`, `MovementDirection (Vector3)`, `QueuedToxinToEmit (Compound)`, `QueuedSiderophoreToEmit (bool)`, `SlimeSecretionCooldown (float)`, `QueuedSlimeSecretionTime (float)`, `AgentEmissionCooldown (float)`, `ForcedStateRemaining (float)`, `State (MicrobeState)` | 玩家与 AI 共同的“意图”组件：玩家由 `PlayerMicrobeInput` 写（`PlayerMicrobeInput.cs:62-132`），AI 由 `MicrobeAISystem` 通过 `MicrobeControlHelpers` 写（`MicrobeControl.cs:329-358`），只有 `MicrobeMovementSystem` 消费并驱动物理 |
| `Physics` / `PhysicsBody` | `src/engine/common_components/Physics.cs`、`PhysicsBody.cs` | `Body (PhysicalWorld?)`, `BodyReference (NativePhysicsBody)` | 物理实体句柄；物理体创建是队列化的 |
| `Godot` 相关 | `src/engine/common_components/Godot.cs` 等 | `Node (Node?)`, `PhysicsBody`, `PhysicsShape`, `AudioPlayer` | 表现/物理节点引用，不存档 |
| `Entity`（Arch 通用） | Arch `Entity` | `Id (int)`, `WorldId (int)`, `Version (int)` | 实体句柄带版本防悬挂引用；存档写 `(Id, WorldId, Version)` |

### A.2 领域对象与生态数据

| 类型 | 文件:行 | 关键字段 | 说明 |
|---|---|---|---|
| `Species` | `src/general/Species.cs:37-137` | `ID (uint)`, `ShowInColor`, `Genome (string)`, `Color`, `GameplayName`, `FormattedName`, `Desc`, `Population (long)`, `Generation`, `GenerationHistory` | 继承 `IArchivable`/`ICloneable`/`IIdentifiable`/`IReadOnlySpecies`；`GetGenerationHistory` 存 `(Patch, long)` 元组列表；`GetSpeciesLetterIndex` 计算字母后缀；`AutoEvoAttemptCache` 不存档 |
| `MicrobeSpecies` | `src/microbe_stage/MicrobeSpecies.cs:20-287` | `Organelles (OrganelleLayout<PlacedOrganelle>)`（继承自 `MicrobeSpecies` 祖先）, `MembraneType`, `MembraneRigidity`, `Colour`, `InitialComposition`, `Behaviour (BehaviourEditorData)` | `OnEdited()` 重算颜色/毒/消化/兼容链等（第 126 行附近）；`RepositionToOrigin`、`UpdateInitialCompoundsForDefault`；序列化只写 `Organelles`，读时经 `SetFromSerializedData` 校验（第 246-287 行） |
| `MulticellularSpecies` | `src/multicellular_stage/MulticellularSpecies.cs` | `CellTypes (Dictionary<CellType,int>)`, `CellBodyLayout`, `ReproductionType` | 多细胞物种由 `CellType`（含 `InitialComposition`、`SpecializationFactor`）构成 |
| `CellType` | `src/multicellular_stage/CellType.cs` | `Organelles`, `MembraneType`, `MembraneRigidity`, `Colour`, `InitialComposition`, `SpecializationFactor` | 多细胞中可被共享/特化的细胞模板 |
| `PlacedOrganelle` | `src/microbe_stage/PlacedOrganelle.cs` | `Definition`, `Position (Hex)`, `Orientation (int)`, `CompoundStorage`?, `Upgrades`, `GrowthProgress`, `TemporaryComponentData` | 实例化器官；`GrowOrganelle`/`AssumeOrganelleComponentData`；`Save` 只写定义/位置/朝向/升级 |
| `OrganelleDefinition` | `src/microbe_stage/OrganelleDefinition.cs` | `Name`, `Description`, `Hexes (List<Hex>)`, `Processes`, `ComponentSet`, `Membrane`, `AvailableUpgrades`, `UnlockConditions`, `Density`, `InitialComposition`, `MPCost`, `ProductionColour`, `LAWK` 相关 | `Check` 校验（第 563-700 行）；`Resolve` 缓存旋转 hex、图标、模型（第 714 行起） |
| `Patch` | `src/microbe_stage/Patch.cs:25-600` | `ID (int)`, `Name`, `Biome`, `Conditions (BiomeConditions)`, `SpeciesInPatch (Dictionary<Species,int>)`, `gameplayPopulations`, `currentSnapshot (PatchSnapshot)`, `history (Deque<PatchSnapshot>)`, `EventsLog`, `ActivePatchEvents` | `history` 上限 `PATCH_HISTORY_RANGE (10)`；`RecordSnapshot(keepExtinct)` 复制当前快照 |
| `PatchSnapshot` | `src/microbe_stage/Patch.cs`（结构定义） | `BiomeConditions`, `SpeciesInPatch`, `RecordedSpeciesInfo`, `EventsLog`, `ActivePatchEvents` | 用于历史/逐代对比 |
| `BiomeConditions` | `src/microbe_stage/BiomeConditions.cs:16-115` | `compounds`（基准）, `current`/`average`/`maximum`/`minimum`（`DictionaryWithFallback`）, `Pressure`, `Depth`, `StartingSunlightValue`, `StartingTemperatureValue`, `WaterSurfaceLevel` 等 | 后四个字典未设时回退到 `compounds` |
| `WorldGenerationSettings` | `src/general/WorldGenerationSettings.cs` | 地图大小、温度、`LAWK`、`AIMutationMultiplier`、`PlayerAutoEvoStrength`、`CompoundDensity`、`DayNightCycleEnabled`、日长、起始条件 | 由 `NewGameSettings`/存档持有 |
| `GameWorld` | `src/general/GameWorld.cs` | `TimedEffects (TimedWorldOperations)`（第 200 行）、`LightCycle (DayNightCycle)`（第 202 行）、`GenerationHistory`、`TotalPassedTime`、`TimedEffects.effects (List<IWorldEffect>)`、`AutoEvoExternalEffects`、`autoEvo (AutoEvoRun?)`、`WorldSettings`、`WorldSeed` 等 | 领域根；`Process(delta)` 只推进 `LightCycle.Process`（第 382-385 行）；`OnTimePassed` 推进时间并跑 `TimedEffects`（第 534-540 行）；`UpdateGlobalLightLevels`（第 1062 行） |
| `WorldSeed` | `src/general/WorldSeed.cs` | `seed (ulong)`, `Domain` 枚举（`GameWorld` 等） | `Derive` 为子系统派生 |
| `RunResults` | `src/auto-evo/RunResults.cs:33-61` | `results (ConcurrentDictionary<Species, SpeciesResult>)`, `micheByPatch`, `readonlyMicheByPatch`, `ExternalEffects` | `SpeciesResult`：`NewPopulationInPatches`, `OldPopulationInPatches`, `MutatedProperties`, `SpreadToPatches`, `NewlyCreated`, `SplitOff`, `SplitFrom`, `SplitOffPatches`, `EnergyResults` |
| `MichePopulation.WorkingMemory` | `src/auto-evo/simulation/MichePopulation.cs:452-460` | 多个 `List`/`Dictionary` 工作集 | 每线程/每模拟复用，避免分配 |
| `Miche` | `src/auto-evo/Miche.cs:28-53` | `Pressure`, `Children`, `Parent`, `Occupant`, `locked`, `Readonly` | 树节点；`DeepCopy`/`Lock`/`SetReadOnly` |
| `SelectionPressure` | `src/auto-evo/selection_pressure/SelectionPressure.cs:10-37` | `Weight`, `Mutations (List<IMutationStrategy<Species>>)` | 无状态评分 + 突变策略表 |
| `AutoEvoRun` | `src/auto-evo/AutoEvoRun.cs:57-120` | `gameWorld`, `seed`, `cachedConfig`, `globalCache`, `results`, `steps`, `Aborted`, `State`, `Metrics`, `ExternalEffects`, `PlayerAutoEvoStrength` | 状态机 + 任务 |
| `SimulationCache` | `src/auto-evo/simulation/SimulationCache.cs:41-95` | `cachedPressureScores`, `cachedSimpleEnergyBalances`, `cachedProcessSpeeds`, `cachedProcessLists`, `cachedBaseSpeeds`, `cachedBaseHexSizes`, `predationScores`, `cachedPredationToolsRawScores`, `cachedSupplyLimits`, `cachedUsefulEnergy` 等 | 键为 `ulong` 哈希 |
| `Biome` | `src/microbe_stage/Biome.cs` | `Name`, `Conditions`, `Chunks`, `IsValid` | 注册表 `biomes.json` 的条目 |
| `OrganelleLayout<T>` | `src/microbe_stage/OrganelleLayout.cs` | `Dictionary<Hex, T>`, `HexLayout<T>` 相关 | Hex 网格布局与重叠校验；`CanPlace`/`Add`/`Remove` |
| `HexLayout<T>` | `src/general/HexLayout.cs:18` | `elements`, 坐标包围盒, `WorldToHex`, `CalculateWorldSize` | 纯数据网格 |
| `TweakedProcess` | `src/microbe_stage/processes/TweakedProcess.cs` | `Process`, `Rate` | 单个细胞在某个过程上的倍率 |
| `EnergyBalanceInfo` / `EnergyBalanceInfoSimple` | `src/microbe_stage/EnergyBalanceInfo.cs` | 产出/消耗分解、`TotalConsumption`, `TotalProduction` | 编辑器与 Auto-Evo 共用（简单版用于缓存） |
| `Save` | `src/saving/Save.cs:24-292` | `Info (SaveInformation)`, `GameState (MainGameState)`, `SavedProperties`, `MicrobeStage`/`MacroscopicStage` 等可空字段，`JukeboxPlaybackState` | `SAVE_SCREENSHOT = "screenshot.png"` |
| `SaveInformation` | `src/saving/SaveInformation.cs` | `Version`, `Name`, `Description`, `Date`, `TotalTime`, `IsFreebuild`, `Thumbnail`, `GodotVersion`, `ThriveVersion` 等 | `save_info` JSON |
| `IMod` / `IModInterface` | `src/modding/IMod.cs:9-47`、`IModInterface.cs:21-49` | `ModInfo`, `Initialize`, `Unload`, `CanAttachNodes`, `HarmonyLoadException`；事件：`OnSceneChanged`, `OnDamageReceived`, `OnPlayerSpawned`, `OnMicrobeSpawned`, `OnMicrobeDied`, `OnChunkSpawned`, `OnToxinSpawned`, `OnChemicalsTaken` | Mod 入口与事件 |

## B. 关键常量参数表（扩展版）

| 常量 | 值 | 文件:行 | 用途 |
|---|---|---|---|
| `minimumTimeBetweenLogicUpdates`（字段默认） | `1 / 60.0f` | `src/general/base_stage/WorldSimulation.cs:36` | 固定逻辑步长；可通过 `SetLogicMaxUpdateRate(logicFPS)` 调整（`WorldSimulation.cs:572-575`） |
| `SIMULATION_MAX_DELTA_TIME` | 0.2f | `Constants.cs:20` | 单步最大累积时间 |
| `DEFAULT_DAY_LENGTH` | 180f | `Constants.cs:34` | 默认日长（秒） |
| `INITIAL_COMPOUND_TIME` | 40.0f | `Constants.cs:50` | 细胞初始化合物按可维持秒数设定 |
| `PLAYER_SPECIES_SPAWN_MULTIPLIER` / `_BINDING_AGENTS` | 0.5 / 0.7 | `Constants.cs:104`, `122` | 玩家物种生成密度修正 |
| `MICROBE_SPAWN_DENSITY_POPULATION_MULTIPLIER` | `1/25`（0.04） | `Constants.cs:170` | 密度对数公式的归一化 |
| `MICROBE_SPAWN_DENSITY_SCALE_FACTOR` | 0.022 | `Constants.cs:164` | `max(log(pop / (1/25)) * 0.022, 0)`（`PatchManager.cs:253-255`） |
| `CLOUDS_IN_ONE` | 4 | `Constants.cs:180` | 每云平面化合物数 |
| `CLOUD_PLANE_SQUARES_PER_SIDE` / `CLOUD_PLANE_EDGE_WIDTH` | 3 / 2 | `Constants.cs:182-183` | 云分块与 halo |
| `CLOUD_SIZE` / `CLOUD_EXTENT` | 300 / 600 | `Constants.cs:186-187` | 云网格半边长与总跨度 |
| `CLOUD_DIFFUSION_RATE` | 0.007 | `Constants.cs:189` | 扩散系数 |
| `CLOUD_ABSORPTION_HALF_LIFE` | 0.02291666666f | `Constants.cs:741` | 吸收半衰期 |
| `CLOUD_MAX_INTENSITY_SHOWN` | 1000 | `Constants.cs:192` | 纹理映射上限 |
| `CLOUD_SPAWN_DENSITY_SCALE_FACTOR` / `CLOUD_SPAWN_AMOUNT_SCALE_FACTOR` | 10000 / 0.75 | `Constants.cs:140`, `145` | 云生成密度/量 |
| `CURRENTS_TIMESCALE` / `POSITION_SCALING` | 0.25 / 0.9 | `FluidCurrentsSystem.cs:27-28`（private const） | 洋流噪声时间尺度与位置缩放（CPU 与 shader 公式一致） |
| `CURRENT_COMPOUND_CLOUD_ADVECT_THRESHOLD` | 0.15 | `Constants.cs:450` | 平流阈值 |
| `CLOUD_UPDATE_INTERVAL`（`CloudUpdateInterval`） | 0.040f | `CompoundCloudSystem.cs`（字段） | 云更新间隔 |
| `CLOUD_RESOLUTION`（`CloudResolution`） | 2 | `CompoundCloudSystem.cs` | 网格分辨率 |
| `CLOUD_SIMULATION_MIN_UPDATE_TIME` 类 | — | `Constants.cs` | 云更新最小间隔 [未逐行核对] |
| `MICROBE_AI_THINK_INTERVAL` | 0.3f | `Constants.cs:471` | AI 思考间隔（±0.05） |
| `MAX_SPECIES_AGGRESSION` / `FEAR` / `ACTIVITY` / `FOCUS` / `OPPORTUNISM` | 400 | `Constants.cs:1498-1502` | 行为向量范围 |
| `MAX_SPECIES_PERSONALITY_MUTATION` 类常量 | 40 | `Constants.cs`（约 1566） | 单次性格突变 |
| `ATP_COST_FOR_OSMOREGULATION` | 1.0 | `Constants.cs:1295` | 渗透成本基数 |
| `BASE_MUTATION_POINTS` | 100 | `Constants.cs:1331` | 每代基础 MP |
| `MAX_VARIANTS_PER_MUTATION` / `MAX_VARIANTS_IN_MUTATIONS` | 50 / 25 | `Constants.cs:1487-1488` | 变体上限 |
| `AUTO_EVO_MINIMUM_VIABLE_POPULATION` | 5 | `Constants.cs:1576` | 最小可存活人口 |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION` | 50 | `Constants.cs:1580` | 最小迁移源人口 |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION_FRACTION` / `MAXIMUM_...` | 0.1 / 0.4 | `Constants.cs:1581-1582` | 迁移人口比例 |
| `AUTO_EVO_MUTATION_POINTS`? | — | — | 见 `TotalMutationsToTry=20`（`ModifyExistingSpecies.cs:30`） |
| `AUTO_EVO_MAX_MUTATION_RECURSIONS` | 3 | `Constants.cs:1661` | 递归突变深度 |
| `AUTO_EVO_COMPOUND_ENERGY_AMOUNT` | 2400 | `Constants.cs:1603` | 云能量系数 |
| `AUTO_EVO_CHUNK_ENERGY_AMOUNT` | 9e7 | `Constants.cs:1604` | 块能量系数 |
| `AUTO_EVO_CHUNK_AMOUNT_NERF` | 0.01 | `Constants.cs:1605` | 块能量 `amount` 指数 |
| `AUTO_EVO_CHUNK_LEAK_MULTIPLIER` | 0.2 | `Constants.cs`（`ChunkCompoundPressure.cs:27-53` 引用） | 不可吞噬时的泄漏乘数 |
| `AUTO_EVO_PREDICTION_UPDATE_INTERVAL` | 0.95f | `Constants.cs:1679` | 编辑器预测防抖 |
| `AUTO_EVO_SINGLE_STEP_WARNING_TIME` | 0.4f | `Constants.cs:1690` | 单步告警 |
| `EDITOR_TIME_JUMP_MILLION_YEARS` | 50 | `Constants.cs:1692` | 每代 5000 万年 |
| `PATCH_HISTORY_RANGE` | 10 | `Constants.cs:1981` | Patch 历史快照数 |
| `ENGULF_SIZE_RATIO_REQ` | 1.5 | `Constants.cs:1091` | 吞噬尺寸比 |
| `CREATURE_DEATH_POPULATION_LOSS` | -30 | `Constants.cs:1302` | 个体死亡人口变化 |
| `CREATURE_DEATH_POPULATION_LOSS_FROM_DEATH`? | — | — | 见 `MicrobeDeathSystem` 调用（`-30`） |
| `CREATURE_REPRODUCE_POPULATION_GAIN` | +50 | `Constants.cs:1303` | 个体繁殖人口变化（`"REPRODUCED"`） |
| `NORMAL_MAX_SPAWNED_ENTITIES` / `TINY_MAX_SPAWNED_ENTITIES` | 300 / 80 | `Constants.cs:1806-1809` | 实体预算（权重） |
| `MAX_SPAWNS_PER_FRAME` | 1 | `Constants.cs:1818` | 每帧最多生成 |
| `DESPAWN_INTERVAL` | 0.08f | `Constants.cs:1839` | 反生成检查间隔 |
| `MICROBE_SPAWN_RADIUS` / `CLOUD_SPAWN_RADIUS` | 350 | `Constants.cs:402`, `407` | 生成半径（反生成更大） |
| `MICROBE_BASE_ENTITY_WEIGHT` / `ORGANELLE_ENTITY_WEIGHT` / `FLOATING_CHUNK_ENTITY_WEIGHT` | 2 / 0.1 / 1 | `Constants.cs:1830-1834` | 实体预算权重 |
| `MICROBE_COLONY_MEMBER_ENTITY_WEIGHT_MULTIPLIER` | 0.95 | `Constants.cs:430` | 群落成员折扣 |
| `MINIMUM_RUNNABLE_PROCESS_FRACTION` | 见 `ProcessSystem.cs:39` 附近 | `ProcessSystem.cs` | 过程最低可运行比例（低于则停止） |
| `AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE` 类 | 1 | `Constants.cs:1659` | 阈值压力满分停止 |
| `EDITOR_TIME_STEP`（`EditorTimeStep`） | 1 | `EditorBase.cs` 字段 | 编辑器时间推进计数 |
| `MICROBE_MOVEMENT_BASE_SPEED` 等 | — | `MicrobeMovementSystem.cs`/`MicrobeInternalCalculations.cs` | 运动公式参数（见 `MicrobeInternalCalculations.cs:304-344`） |
| `MICROBE_SPAWN_PLAYER_ENOUGH_TIME`? | — | — | [未核对] |
| `DayNightCycle.daytimeMultiplier` | `2^(2/daytimeFraction)` | `DayNightCycle.cs:54-58` | 光照曲线曲率 |
| `funny` 等无 | — | — |  |

> 注：本表标 `[未核对]` 的项未逐行验证，正文与结论均不依赖它们。其余行号来自已核验的检索/精读记录。

## C. 算法伪代码与公式

### C.1 代谢过程结算（`ProcessSystem.ProcessNode` / `RunProcess`，`ProcessSystem.cs:1412-1616`）

```
ForEachCell(entity, bag, bioProcesses, temperature, light, environment):
    bag.ClearUseful()
    totalATP = 0; totalConsumption = 0
    For each tweaked in ActiveProcesses:
        speed = CalculateSpeed(tweaked, bag, environment)      // 受温度、光照、压力、抑制剂、速度修饰
        if speed <= 0: continue
        process = tweaked.Process
        // 1) 输入消耗：按环境/化合物可用性缩放
        for (compound, amount) in process.Inputs:
            available = bag.GetCompoundAmount(compound)
            inputFactor = Clamp(available / (amount * speed), 0, 1)   // 不足则整体按比例降速
        outputFactor = inputFactor * TemperatureFunction * LightFunction * ...
        for (compound, amount) in process.Inputs:
            bag.TakeCompound(compound, amount * speed * inputFactor)
            bag.SetUseful(compound)       // 输入也算"有用"（可被吸收）
        for (compound, amount) in process.Outputs:
            bag.AddCompound(compound, amount * speed * outputFactor)
            bag.SetUseful(compound)
        if process produces ATP: totalATP += ...
        totalConsumption += ...
    ClampNegativeCompoundAmounts(bag); FixNaNCompounds(bag)
    ATPProductionSpeedModifier = ...
```

> 精确的输入/输出系数与条件分支见 `ProcessSystem.cs:1412-1616`；此处为结构伪代码，标 `[归纳]` 的命名（`CalculateSpeed` 等）不是源码符号。[归纳] 关键性质：**输入不足按比例降速**（不是部分生产），且 `SetUseful` 同时把输入和输出标记为“有用”，从而决定 `CompoundBag.GetCapacityForCompound` 与吸收白名单。

### C.2 云扩散、平流与吸收（`CompoundCloudPlane.cs`）

1. 扩散（五点模板，3×3 分块 + halo；`PartialDiffuse`/`PartialDiffuseScalar`，`CompoundCloudPlane.cs:916-981`）：

   `new[i][j] = old[i][j] + D * dt * (old[i-1][j] + old[i+1][j] + old[i][j-1] + old[i][j+1] - 4 * old[i][j])`

   其中 `D = CLOUD_DIFFUSION_RATE = 0.007`，块边缘宽 `CLOUD_PLANE_EDGE_WIDTH = 2`；AVX2 用 `Vector256` 同时处理 2 个格点×4 化合物（`Vector4`）。
2. 平流（`PartialAdvect`/`ProcessPixelAdvection`，第 1156-1316 行）：对每个格点 `(x, y)`，由 `FluidCurrentsSystem` 速度场或 `CalculateAdvectionVelocity` 得到速度 `v`，若 `|v| < CLOUD_SPAWN_ADVECT_THRESHOLD(0.15)` 跳过；否则按 `x - v.x * dt`, `y - v.y * dt` 双线性采样 4 邻格，乘衰减系数后写回；最后每 4 个 float 用 `Sse2.PackSignedSaturate`/`PackUnsignedSaturate` 压成 4 个 `byte` 写入纹理像素。
3. 吸收（`AbsorbCompounds`，`CompoundCloudPlane.cs:469-540`）：吸收量按半衰期指数计算 `fraction = 1 - pow(0.5, dt / CLOUD_ABSORPTION_HALF_LIFE)`，取 `density * fraction` 与目标 `TakeCompound` 剩余需求的较小值；用 `Interlocked.CompareExchange` 原子地写回 `Density` 分量（`Vector4` 拆成四个 float 的 CAS）避免多细胞并发抢同一格丢失更新；吸收后返回实际吸收量给 `CompoundAbsorber.TotalAbsorbedCompounds`。
4. 质量守恒声明：`GetTotalMass`/`DistributeMass` 类方法允许把剩余量在网格间重分配（`CompoundCloudPlane.cs:336-367`）。

### C.3 昼夜光照/温度（`DayNightCycle.cs:54-58`, `149-153`, `167-202`）

```
daytimeMultiplier = 2^(2 / daytimeFraction)
// 光照关于正午(0.5)对称
light = max(1 - daytimeMultiplier * (timeOfDay - 0.5)^2, 0)     // timeOfDay ∈ [0,1)
currentSunlight = startingSunlight * light
// 温度：在夜间最低与白天最高之间按同一曲线插值（启用昼夜时）
```

`daytimeMultiplier` 由 `daytimeFraction = daylightFraction`（模板中的 `daytimeFraction` 字段）计算，使得在 `timeOfDay = 0` 或 `1` 时 `light = 0`，`timeOfDay = 0.5` 时 `light = 1`。`DEFAULT_DAY_LENGTH = 180` 秒（`Constants.cs:34`），`WorldGenerationSettings.DayLength` 可覆盖。[归纳] 该式被 `PhotosynthesisProductionEffect`、`PatchManager` 的生成、`CompoundCloudPressure.Score` 的昼夜修正共用，保证“光照强→光合产糖多→云中葡萄糖多→自养生物得分高”的链路一致。

### C.4 Miche 插入与相对比较（`Miche.cs:213-309`; `SelectionPressure.cs:50-73`）

```
InsertSpecies(species, patch, cache, dry=false):
    return InsertNode(this, species, patch, new Dictionary<Pressure,float>(), new InsertWorkingMemory(), 0, dry)

InsertNode(node, species, patch, scoresSoFar, mem, level, dry):
    myScore = node.Pressure.Score(species, patch, cache)
    if myScore <= 0: return false                    // 硬约束剪枝
    if node.Children.Count == 0:
        if node.Occupant == null:
            if !dry: node.Occupant = species
            return true
        compare = WeightedComparedScores(myScore, node.Pressure.Score(node.Occupant, patch, cache))
        total = scoresSoFar[level] + compare * node.Pressure.Weight  // 简化为按节点传下的累加
        if total > 0: if !dry: node.Occupant = species; return true
        return false
    // 非叶：把本节点相对分对每个占用者累加，再向子节点递归（每个当前占用者只保留能回到根的那条路径）
    ...

WeightedComparedScores(newScore, oldScore, weight = 1):
    if newScore <= 0: return -1
    if oldScore == 0: return weight
    if newScore == oldScore: return 0
    if newScore > oldScore: return (newScore / oldScore) * weight
    return -(oldScore / newScore) * weight
```

（`Miche.cs:213-309` 的实际实现把 `scoresSoFar` 按 `Pressure -> float` 字典维护，并在叶处与 `newScore > oldScore` 判断结合；上式为结构等价伪代码。）

### C.5 人口更新（`MichePopulation.Simulate` / `WritePatchPopulationResults`，`MichePopulation.cs:15-48`, `289-447`）

```
for step in 1..StepsLeft:
    for patch in patchesToRun:
        Prepare(patch)                            // 物种集合、叶节点、能量累加器
        for leaf in leaves:
            totalScore = 0; scores = {}
            for sp in speciesInPatch:
                score = 0
                for node in path(leaf -> root):   // 含叶节点自身
                    raw = node.Pressure.Score(sp, patch, cache)
                    if raw <= 0: score = 0; break
                    occ = node.Pressure.Score(node.Occupant, patch, cache)
                    if occ <= 0: w = 2 * node.Pressure.Weight   // 空位/失衡占位者
                    else: w = raw / occ * node.Pressure.Weight
                    if StrictNicheCompetition: w *= w
                    score += w
                scores[sp] = score; totalScore += score
            leafEnergy = leaf.Pressure.GetEnergy(patch)
            for sp in speciesInPatch: energy[sp] += leafEnergy * scores[sp] / totalScore
        for sp in speciesInPatch:
            cost = TotalConsumptionStationary(sp) + TotalMovement(sp) * Activity(sp) / MAX_SPECIES_ACTIVITY
            newPop = (long)(energy[sp] / cost)
        // 无叶占位的非玩家物种 → 0；newPop < AUTO_EVO_MINIMUM_VIABLE_POPULATION(5) → 0
```

### C.6 成本公式汇总

| 公式 | 来源 |
|---|---|
| 细胞速度 `baseSpeed * ...` 含膜刚度、鞭毛数量、旋转方向（`MicrobeInternalCalculations.CalculateSpeed`，`MicrobeInternalCalculations.cs:304-312` 附近） | `src/microbe_stage/MicrobeInternalCalculations.cs` |
| 单个体人口成本 `= TotalConsumptionStationary + TotalMovement * Activity / MAX_SPECIES_ACTIVITY` | `MichePopulation.cs:71-83`, `399-447` |
| 云生态位能量 `= Density * Amount * 2400` | `CompoundCloudPressure.cs:181-189`；`Constants.cs:1603` |
| 块生态位能量 `= Amount^0.01 * Density * 9e7` | `ChunkCompoundPressure.cs:130-148`；`Constants.cs:1604-1605` |
| 云评分 `= (speed^0.6 + (pow(storage+1,0.8)-1)/0.8)` 经昼夜/行为/化学感受器/机会成本/ATP 约束修正 | `CompoundCloudPressure.cs:125-176` |
| 块评分 `= (speed^0.4 ...)` ×（可吞噬? 机会主义加成 : 0.2 泄漏系数） | `ChunkCompoundPressure.cs:107-272` |
| Patch 生成密度 `= max(log(pop / (1/25)) * 0.022, 0)`，玩家物种再乘 0.5（带 Binding Agent 0.7） | `PatchManager.cs:253-255`；`Constants.cs:104,122,164,170` |

## D. 端到端调用链

### D.1 主循环：从 `_Process` 到一次固定逻辑步与渲染

```
Godot SceneTree._Process(delta)                (帧级，可变步长)
└─ WorldSimulation._Process(delta)              src/general/base_stage/WorldSimulation.cs:183-233
   ├─ ProcessPhysics(...)                       WorldSimulationWithPhysics.cs:181-263  (后台物理同步/推进)
   ├─ ProcessLogic(delta)  (accumulatedLogicTime < 1/60 则直接返回)           WorldSimulation.cs:183-214
   │   └─ ProcessLogic(fixedDelta)              WorldSimulation.cs:271-326
   │      ├─ 若 Processing 期间不允许 CreateEmptyEntity；系统时间槽在 Processing=true 下运行
   │      ├─ OnProcessFixedLogic(fixedDelta)    MicrobeWorldSimulation.cs:419-446
   │      │   ├─ UpdateSystems（生成的并行时间槽；含 ProcessSystem、MicrobeAISystem、MicrobeMovementSystem、CompoundAbsorptionSystem…）
   │      │   ├─ if elapsedSinceCloudUpdate >= CloudUpdateInterval (0.04s)  QueueCloudUpdates()
   │      │   └─ （世代级世界效果不在此处：仅 GameWorld.OnTimePassed → TimedWorldOperations 在编辑器时间跳跃时运行）
   │      ├─ ApplyRecordedCommands / 删除队列 / PhysicsBodyCreation
   │      └─ DebugGuard / CheckWorldConsistency（debug 时抽样）
   ├─ ProcessFrameLogic(delta)                  WorldSimulation.cs:340-356
   │   └─ [RunsOnFrame] 系统（颜色/着色器/染色；MicrobeWorldSimulation.cs:468-478）
   └─ 若 run 完成：HandleAutoEvoRun → ApplyResults (见 D.3)
```

### D.2 单个细胞的一次代谢 tick 链（简化）

```
MicrobeWorldSimulation 时间槽
└─ ProcessSystem.Update (RunsOnMainThread; RuntimeCost 26)
   ├─ Query: ref CompoundStorage(ref bag), ref BioProcesses, ref CellProperties, (可选 ref CompoundAbsorber)
   └─ foreach entity → ProcessNode(entity, ...)       ProcessSystem.cs:1412-1616
      ├─ bag.ClearUseful()                            CompoundBag.cs:237-256
      ├─ foreach TweakedProcess in ActiveProcesses → RunProcess
      │   ├─ 读环境：Temperature/Light/Pressure/化合物密度（来自环境组件）
      │   ├─ 计算速度修饰（TemperatureFunction / LightFunction / Pressure / 抑制剂）
      │   ├─ 输入 TakeCompound + SetUseful；输出 AddCompound + SetUseful
      │   └─ ATP 累计 → 若 ATP < 0 标记亏损
      ├─ ClampNegativeCompoundAmounts / FixNaNCompounds  CompoundBag.cs:404-446
      └─ 更新 CompoundAbsorber / 过程统计（玩家）
└─ 随后（同 tick 另一时间槽）CompoundAbsorptionSystem.Update
      └─ 对带 CompoundAbsorber 的实体调用 CompoundCloudSystem.AbsorbCompounds(radius, position, bag, ...)
         └─ 按半衰期从 3×3 块云网格原子取化合物（Interlocked.CompareExchange）CompoundCloudPlane.cs:469-540
```

### D.3 一代 Auto-Evo 链（进入编辑器 → 应用 → 返回游戏）

```
玩家点击“进入编辑器”
└─ EditorBase.OnEditorReady / 场景切换（StageBase.OnStageChanged…）
   ├─ ElapseEditorEntryTime()  → GameWorld.TotalPassedTime += 5000 万年；推进 Patch 环境/昼夜
   ├─ 若当前 run 未完成：等它结束 / 若没有 run 则 CreateRun
   ├─ OnAutoEvoFinished: CalculateAndApplyFinalExternalEffectSizes()  AutoEvoRun.cs:336-379
   │    ├─ 合并 RunResults.ExternalEffects（局内死亡/繁殖）
   │    ├─ EnsureIsNotExtinct(玩家物种)
   │    └─ ApplyResults(gameWorld, skipMutations)   RunResults.cs:458-510
   │         ├─ 新物种注册、显示名、着色
   │         ├─ 已有物种 ApplyMutation（就地改基因组/器官）
   │         ├─ ApplyBasePopulations / ApplyMigrations / ApplySpeciesSplit
   │         └─ 丢弃 gameplayPopulations 覆盖层（Patch.DiscardGameplayPopulations）
   ├─ ApplyAutoEvoResults() → UpdateMap / ApplyAllResults → 写 GenerationHistory、Patch.RecordSnapshot(true)、RemoveExtinctSpecies
   ├─ 玩家编辑（EditorAction → 预算 MP → 修改物种）；EditorAutoEvoPrediction 在 0.95s 防抖后跑预测副本
   └─ 玩家点击“完成”：SetupEditedSpecies / 增加 Generation / 关闭编辑器
      └─ 新建 AutoEvoRun（种子 = WorldSeed 派生）在后台 Task 中 GatherInfo → 逐步 Step
         └─ GameWorld.IsAutoEvoFinished → 下代完成时应用
```

（`EditorBase.cs:896`, `1029-1031`, `1071`, `1175-1186`；`AutoEvoRun.cs:220-230`, `449-503`, `587-618`, `639-723`；`GameWorld.cs:584-595`, `1130-1135`。）

### D.4 Auto-Evo Run 内部（`AutoEvoRun.Run` → `Step`）

```
AutoEvoRun.Run()  (Task)
  while !Aborted:
     Step()                       // 取 steps 队列的下一批/下一步骤
       ├─ GatheringInfo: 顺序执行 GenerateMiche（不可并发，共享 cache）并入队其余步骤
       ├─ Stepping: 若首步 CanRunConcurrently 且 FullSpeed：取出连续 ≤1000 个并发步骤 → TaskExecutor.RunTasks
       │          否则：取 1 个步骤执行（5–20ms 目标；>0.4s 警告）
       │           步骤类型：ModifyExistingSpecies(patch) / MigrateSpecies(species) / CalculatePopulation(non-concurrent) …
       └─ Ended: ApplyExternalEffects -> 返回
  UpdateMap()（GameWorld 侧在 HandleAutoEvoRun 中调用）
```

### D.5 存档写入/读取链

```
SaveHelper.Save → 收集 Save 对象（GameWorld、Stages、Editors、Jukebox…）
  └─ Save.WriteToArchive(writer)             Save.cs:254-292
     ├─ writer.Write("Name", Info.Name) …
     ├─ GameState / SavedProperties
     ├─ GameWorld.ToArchive / Stage.ToArchive / Editor.ToArchive（各自 IArchivable）
     │   └─ WorldSimulation.WriteToArchive → EntityWorldSerializers.WriteEntityWorldToArchive
     │        └─ 遍历 world → archetype → chunk → entity（跳过 UnsavedEntities），写组件类型与数据
     └─ SArchiveMemoryWriter → byte[] → TarHelper 写 tar.gz（save_info JSON、screenshot.png）
读取：TarHelper.Read → Save.LoadFromFile → ReadArchive（版本检查）→ SaveUpgrader → Save.ReadFromArchive
     ├─ 反序列化 GameWorld → Stage → WorldSimulation.ReadFromArchive
     │   ├─ 版本兼容分支（<2 SpecializationFactor；<3 尺寸惩罚等）
     │   ├─ EntityWorldSerializers.ReadEntityWorldFromArchive → OldToNewEntityMapping 重映射实体引用
     │   └─ 重建瞬态：物理体、视觉节点、CompoundBag.usefulCompounds、OrganelleContainer 缓存
     └─ 切换到对应 Stage/Editor 场景并注入状态
```

## E. 证据锚点索引（符号 + 路径:行号）

| # | 符号/主题 | 路径:行号 | 证明了什么 |
|---|---|---|---|
| 1 | `ThriveWorld.Create` 默认参数 | `src/engine/ThriveWorld.cs:20-26` | Chunk 16384 字节、100 实体/块、文件头注释 |
| 2 | Arch 组件扫描 | `src/engine/ThriveWorld.cs:37-43` | 75 个核心组件注册、`TODO: extend this to mod components` |
| 3 | `SIMULATION_MAX_DELTA_TIME` | `simulation_parameters/Constants.cs:20` | 0.2s 截断 |
| 4 | `minimumTimeBetweenLogicUpdates` | `src/general/base_stage/WorldSimulation.cs:36` | 1/60 固定步长 |
| 5 | 逻辑累积循环 | `src/general/base_stage/WorldSimulation.cs:183-233` | 累积器/慢动作/最大补偿 |
| 6 | `ProcessFrameLogic` 与帧级系统 | `src/general/base_stage/WorldSimulation.cs:340-356`；`src/microbe_stage/MicrobeWorldSimulation.cs:468-478` | 仅颜色/着色器类在帧级 |
| 7 | `Create` 中禁止创建 | `src/general/base_stage/WorldSimulation.cs:711-740` | 更新中 `Create` 抛异常 |
| 8 | CommandBuffer 池 | `src/general/base_stage/WorldSimulation.cs:447-486` | 延迟命令回放机制 |
| 9 | `QueuedForDelete`/`UnsavedEntities` 字段 | `src/general/base_stage/WorldSimulation.cs:21-50` | 删除队列与不保存实体列表 |
| 10 | 后台物理状态机 | `src/general/base_stage/WorldSimulationWithPhysics.cs:181-263` | 5 档 `PhysicsSteppingState`、主线程/后台 |
| 11 | 物理体惰性创建/回收 | `src/engine/common_systems/PhysicsBodyCreationSystem.cs:21-42`, `64-150` | 主线程按需创建 Jolt body、标记-清扫销毁 |
| 12 | `ProcessPhysicsOnBackgroundThread` | `src/general/base_stage/WorldSimulationWithPhysics.cs:151-157` | 后台线程开关 |
| 13 | `TargetThreadCount` 与可用线程判断 | `src/microbe_stage/MicrobeWorldSimulation.cs:333-346` | 2 线程门槛、多线程条件 |
| 14 | 固定步长入口 | `src/microbe_stage/MicrobeWorldSimulation.cs:419-446` | 云更新间隔与 Auto-Evo 线程预留 |
| 15 | 生成的时间表 `SimpleBarrier(2)` | `src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37` | 属性→时间槽 |
| 16 | Before/Update/After 三元组 | `src/microbe_stage/MicrobeWorldSimulation.generated.cs:675-702` | RunsBefore 拆分 |
| 17 | `[Query(Parallel = true)]` 与 `RunsOnMainThread` 注释 | `src/microbe_stage/systems/ProcessSystem.cs:28-38` | Arch 并行限制 |
| 18 | `ProcessSystem` 过程入口/速度 | `src/microbe_stage/systems/ProcessSystem.cs:1412-1616` | 代谢核心算法 |
| 19 | `ClearUseful/SetUseful` | `src/microbe_stage/systems/ProcessSystem.cs:1340-1352`；`src/microbe_stage/CompoundBag.cs:237-256` | 有用物白名单决定容量与吸收 |
| 20 | `CompoundBag` 字段 | `src/microbe_stage/CompoundBag.cs:11-61` | 容量/有用物/临时列表设计 |
| 21 | NaN 修复 TODO | `src/microbe_stage/CompoundBag.cs:404-446` | issue #3201 mitigation |
| 22 | `CompoundAbsorber` 未实现分支 | `src/microbe_stage/components/CompoundAbsorber.cs:20-48` | AbsorbSpeed/OnlyAbsorbUseful 抛 NotImplemented |
| 23 | `CellProperties` 与 `Radius` | `src/microbe_stage/components/CellProperties.cs:16-94` | 细菌缩放、非存档字段 |
| 24 | `CellPropertiesHelpers.Divide` | `src/microbe_stage/components/CellProperties.cs:214-343` | 分裂逻辑与缓存维护 |
| 25 | `OrganelleContainer` 缓存标志 | `src/microbe_stage/components/OrganelleContainer.cs:19-58`, `139-167` | 瞬态缓存/脏标志 |
| 26 | `MicrobeAI` 组件 | `src/microbe_stage/components/MicrobeAI.cs:15-96` | AI 记忆字段（梯度吸收） |
| 27 | AI 思考间隔常量 | `simulation_parameters/Constants.cs:471` | 0.3s |
| 28 | `MicrobeAISystem` 优先级与缓存 | `src/microbe_stage/systems/MicrobeAISystem.cs:254-320` | 行为五维、逃离→休息→捕猎→觅食 |
| 29 | 繁殖系统回调与玩家分支 | `src/microbe_stage/systems/MicrobeReproductionSystem.cs:305-356`, `369-496` | 繁殖→回调/进编辑器 |
| 30 | 繁殖系统线程本地工作集 | `src/microbe_stage/systems/MicrobeReproductionSystem.cs:57-61`, `396-399` | ThreadLocal 零分配与枚举器注释 |
| 31 | 死亡系统种群惩罚 | `src/microbe_stage/systems/MicrobeDeathSystem.cs`（`-30`/TimedLife/尸体块） | 局内人口即时变化 |
| 32 | 生成系统限额 | `src/microbe_stage/systems/SpawnSystem.cs:140-182` | `MAX_SPAWNS_PER_FRAME=1`、反生成周期 |
| 33 | 生成权重 | `src/microbe_stage/Spawners.cs:1740-1930` | 实体权重、`TriggerOnMicrobeSpawned` |
| 34 | 密度公式 | `src/microbe_stage/PatchManager.cs:253-255` | `max(log(pop/(1/25))*0.022, 0)` |
| 35 | Patch 历史与快照 | `src/microbe_stage/Patch.cs:25-33`, `549-566` | 10 代快照上限 |
| 36 | gameplayPopulations 覆盖层 | `src/microbe_stage/Patch.cs:431-460` | 局内与模拟人口双账本 |
| 37 | `AlterSpeciesPopulation` | `src/general/GameWorld.cs:642-682` | 记录外部效果而不是直接改 |
| 38 | 世界效果注册顺序 | `src/general/GameWorld.cs:73-108` | 光合→火山→…→patch events 最后 |
| 39 | `TimedWorldOperations.OnTimePassed` / `RegisterEffect` | `src/general/TimedWorldOperations.cs:46-92` | 仅在 `GameWorld.OnTimePassed`（编辑器时间跳跃）时顺序调用全部 `IWorldEffect`；`RegisterEffect(last=false)` 插到倒数第二位 |
| 40 | `IWorldEffect` 接口 | `src/general/world_effects/IWorldEffect.cs:6-24` | 只有 `OnRegisterToWorld`/`OnTimePassed`；继承 `IArchivable` 实现显式写读 |
| 41 | `PhotosynthesisProductionEffect` | `src/general/world_effects/PhotosynthesisProductionEffect.cs:48-144` | 0.8/1.2 修饰与 0.000012f |
| 42 | `CompoundDiffusionEffect` | `src/general/world_effects/CompoundDiffusionEffect.cs:52-205` | 最多半数差额均分 |
| 43 | `PatchEventsManager` | `src/general/world_effects/patch_events/PatchEventsManager.cs:54-94` | 温度/光照事件 |
| 44 | `DayNightCycle` 公式 | `src/general/DayNightCycle.cs:54-58`, `149-153`, `167-202` | 光照曲线与日长 |
| 45 | 云平面常量 | `simulation_parameters/Constants.cs:180-192`, `741` | 4 通道/3×3/0.007/半衰期 |
| 46 | 云平面数据与 `FrozenDictionary` | `src/microbe_stage/CompoundCloudPlane.cs:41-66` | `Vector4 Density/OldDensity`、81 邻域缓存 |
| 47 | 云扩散 AVX2 | `src/microbe_stage/CompoundCloudPlane.cs:916-981` | `Vector256` 五点模板 |
| 48 | 云平流 SSE2 打包 | `src/microbe_stage/CompoundCloudPlane.cs:1156-1316` | 双线性 + 压字节纹理 |
| 49 | 云原子吸收 | `src/microbe_stage/CompoundCloudPlane.cs:469-540` | `Interlocked.CompareExchange` |
| 50 | 云系统异步与 `WaitAll` | `src/microbe_stage/CompoundCloudSystem.cs:462-496` | `Task.WaitAll` 风险 |
| 51 | 洋流噪声与 shader 同步 | `src/microbe_stage/systems/FluidCurrentsSystem.cs:20-28`, `70-87`, `138-162` | 双噪声贴图、公式一致注释 |
| 52 | Patch 图生成参数 | `src/microbe_stage/PatchMapGenerator.cs:12-229`, `829-940`, `1003-1137` | 顶点数/180 距离/Delaunay+删边/静压/光照 |
| 53 | `INITIAL_SPECIES_POPULATION` | `src/microbe_stage/PatchMapGenerator.cs`（`INITIAL_SPECIES_POPULATION=100`） | 起始物种人口 |
| 54 | `BiomeConditions` 回退字典 | `src/microbe_stage/BiomeConditions.cs:16-115` | 基准+四派生、默认 101325 Pa |
| 55 | `Compound : ushort` 枚举 | `simulation_parameters/microbe_stage/Compound.cs:16-60` | 16 位节省空间、Mod 预留 8097 |
| 56 | `OrganelleDefinition.Check` | `src/microbe_stage/OrganelleDefinition.cs:563-700` | 启动校验规则 |
| 57 | `OrganelleDefinition.Resolve` | `src/microbe_stage/OrganelleDefinition.cs:714` 起 | 加载后解析引用/缓存 |
| 58 | `SimulationParameters._Ready` 顺序 | `simulation_parameters/SimulationParameters.cs:101-109` | Mod 前加载数据表 |
| 59 | `SimulationParameters` 注册表字段 | `simulation_parameters/SimulationParameters.cs:130-180` | Compounds/Biomes/Organelles/Processes 等 |
| 60 | `Miche` 结构 | `src/auto-evo/Miche.cs:28-53` | 字段与 `locked/Readonly` |
| 61 | `Miche.InsertSpecies` | `src/auto-evo/Miche.cs:213-309` | 剪枝 + 相对分替换 |
| 62 | `Miche.DeepCopy` | `src/auto-evo/Miche.cs:311-329` | 并发只读副本与“压力无状态”假设 |
| 63 | `Miche.GetHashCode` TODO | `src/auto-evo/Miche.cs:366-373` | 可变 Occupant 哈希问题 |
| 64 | `SelectionPressure` 字段 | `src/auto-evo/selection_pressure/SelectionPressure.cs:10-37` | Weight 与 Mutations |
| 65 | `WeightedComparedScores` | `src/auto-evo/selection_pressure/SelectionPressure.cs:50-73` | 相对分规则 |
| 66 | `CompoundCloudPressure.Score` | `src/auto-evo/selection_pressure/CompoundCloudPressure.cs:103-179` | 多因子乘积评分 |
| 67 | `CompoundCloudPressure.GetEnergy` | `src/auto-evo/selection_pressure/CompoundCloudPressure.cs:181-189` | 2400 系数 |
| 68 | `ChunkCompoundPressure` 评分/能量 | `src/auto-evo/selection_pressure/ChunkCompoundPressure.cs:107-272` | 0.2 泄漏系数、amount^0.01 |
| 69 | `GenerateMiche` 树结构 | `src/auto-evo/steps/GenerateMiche.cs:43-73`, `95-256` | 压力链、资源/捕食分支 |
| 70 | `AutoEvoGlobalCache` 权重 | `src/auto-evo/AutoEvoGlobalCache.cs:48-109` | 10/3/2/0.4/0.03 等 |
| 71 | `AutoEvoRun` 状态机 | `src/auto-evo/AutoEvoRun.cs:72-89`, `57-60` | 状态与“不保证确定性” |
| 72 | `AutoEvoRun.GatherInfo` 步骤队列 | `src/auto-evo/AutoEvoRun.cs:449-503` | 每 Patch/物种步骤与种子派生 |
| 73 | `AutoEvoRun.Step` 单步与告警 | `src/auto-evo/AutoEvoRun.cs:587-642` | 5–20ms 目标、>0.4s 警告 |
| 74 | `AutoEvoRun.FullSpeed` 并发 | `src/auto-evo/AutoEvoRun.cs:668-702` | 连续可并发步骤 ≤1000 任务 |
| 75 | 外部效果换算 | `src/auto-evo/AutoEvoRun.cs:336-379`, `772-809` | 局内变化→结果 |
| 76 | 玩家钳制 `PlayerAutoEvoStrength` | `src/auto-evo/AutoEvoRun.cs:516-551` | 玩家影响缩放 |
| 77 | `IRunStep` 并发规则 | `src/auto-evo/IRunStep.cs:7-22` | 哪些步骤可并发 |
| 78 | `MichePopulation.Simulate` | `src/auto-evo/simulation/MichePopulation.cs:15-48` | 初始拷贝+迭代 |
| 79 | 叶评分（含平方） | `src/auto-evo/simulation/MichePopulation.cs:289-374` | `StrictNicheCompetition` 平方 |
| 80 | 叶能量分配 | `src/auto-evo/simulation/MichePopulation.cs:376-397` | 按分占比 |
| 81 | 人口写出/灭绝 | `src/auto-evo/simulation/MichePopulation.cs:399-447` | 成本除能量、<5 灭绝 |
| 82 | `MichePopulation.WorkingMemory` | `src/auto-evo/simulation/MichePopulation.cs:452-460` | 复用工作集 |
| 83 | `ModifyExistingSpecies` 上限 | `src/auto-evo/steps/ModifyExistingSpecies.cs:30`, `195-218` | 20 个尝试、去重打乱 |
| 84 | `PruneMutations` | `src/auto-evo/steps/ModifyExistingSpecies.cs:361-400` | 按压力栈剪枝 |
| 85 | `FinalApply` | `src/auto-evo/steps/ModifyExistingSpecies.cs:254-320` | 初始人口>5 才成为新物种 |
| 86 | 多细胞化突变 | `src/auto-evo/steps/ModifyExistingSpecies.cs:671-710` | Binding Agent 即尝试 |
| 87 | `MigrateSpecies` | `src/auto-evo/steps/MigrateSpecies.cs:41-156` | 50 人口门槛、0.1–0.4 比例、只读树 |
| 88 | `CalculatePopulation` | `src/auto-evo/steps/CalculatePopulation.cs:37`, `45-72` | 非并发、未设种子 TODO |
| 89 | `SimulationCache` 缓存键 | `src/auto-evo/simulation/SimulationCache.cs:147-177` | ulong 哈希、`CollectionsMarshal` |
| 90 | `RunResults` 结果结构 | `src/auto-evo/RunResults.cs:33`, `458-510`, `547`, `1689-1747` | 并发字典、Apply、只读树 |
| 91 | `EditorAutoEvoPrediction` | `src/microbe_stage/editor/EditorAutoEvoPrediction.cs:9-140` | 0.95s 防抖预测 |
| 92 | `EditorBase` 进入/应用结果 | `src/general/base_stage/EditorBase.cs:896`, `1029-1031`, `1071`, `1175-1186`, `1192-1206` | 回合流程与动作 |
| 93 | `MicrobeStage` 入口 | `src/microbe_stage/MicrobeStage.cs:14`, `420`, `448`, `906`, `1207`, `1742`, `1867` | 阶段实现与原型提示 |
| 94 | `CreatureStageBase<TSimulation>` 约束 | `src/general/base_stage/CreatureStageBase.cs:15`, `103-160` | 通用阶段基类与模拟注入 |
| 95 | `StageBase` 基类与 `[GodotAbstract]` | `src/general/base_stage/StageBase.cs:9-10`, `29`, `181` | 抽象契约与随机数 |
| 96 | `MicrobeVisualOnlySimulation` | `src/microbe_stage/MicrobeVisualOnlySimulation.cs:12-14`, `114`, `436-446` | 仅视觉模拟与同步 TODO |
| 97 | `DummyWorldSimulation` | `src/macroscopic_stage/MacroscopicStage.cs:11`；`src/general/base_stage/DummyWorldSimulation.cs`（108 行） | 宏观占位 |
| 98 | 阶段选择枚举 | `src/saving/MainGameState.cs:10-51` | 枚举只可追加 |
| 99 | `Save` 常量与写入 | `src/saving/Save.cs:24`, `254-292` | 截图条目、写归档 |
| 100 | `TarHelper` | `src/saving/TarHelper.cs:9-27`, `50-75` | tar.gz 读写（PaxTarEntry） |
| 101 | `EntityWorldSerializers` | `src/saving/serializers/EntityWorldSerializers.cs:27-120` | 实体/组件序列化、引用重映射 |
| 102 | `ThriveArchiveManager` | `src/saving/serializers/ThriveArchiveManager.cs:20-40`, `83-99` | 类型注册与组件注册 |
| 103 | `MicrobeWorldSimulation.ReadFromArchive` 版本升级 | `src/microbe_stage/MicrobeWorldSimulation.cs:135-185`, `333-364` | <2 / <3 兼容分支 |
| 104 | `WorldSimulation` 写出基础属性 | `src/general/base_stage/WorldSimulation.cs:601-666` | 世界读取上下文与基础属性 |
| 105 | `IMod` / `IModInterface` | `src/modding/IMod.cs:9-47`；`src/modding/IModInterface.cs:21-49` | Mod 接口与事件 |
| 106 | `TaskExecutor` 线程配额 | `src/engine/TaskExecutor.cs:66-76`, `100-110`, `197-260` | JobScheduler 2–4、Auto-Evo 预留 |
| 107 | `WorldSeed` 派生 | `src/general/GameWorld.cs:70`, `AutoEvoRun.cs:476-486` | 子系统种子 |
| 108 | `DayNightCycle` 开关与默认 | `src/engine/Settings.cs:403` 附近（`RunAutoEvoDuringGamePlay`） | 默认开启 Auto-Evo |
| 109 | 基准测试 | `src/benchmark/microbe/MicrobeBenchmark.cs:19-44` | 150 细胞/10 物种、2500 上限、60FPS |
| 110 | 测试文档 | `doc/testing.md:12-21` | xUnit vs gdUnit4 划分与原因 |
| 111 | 架构文档 | `doc/architecture.md:27-31`, `108-144`, `146-176`, `247-266` | 自研 ECS、双时钟、分层、原生模块警告 |
| 112 | Auto-Evo 文档 | `doc/auto_evo.md:12-75` | Miche 设计约束 |
| 113 | 存档文档 | `doc/saving_system.md:160`, `202-209` | 显式序列化与 tar.gz 三件套 |
| 114 | 样式指南 | `doc/style_guide.md:445-475` | 零分配与接口 foreach 警告 |
| 115 | `Thrive.csproj` | `Thrive.csproj:2-5`, `104-106` | .NET 11/Godot 4.8/本地 Arch 引用 |

## F. 术语、枚举与缩写速查

| 术语 | 含义 / 源码出处 |
|---|---|
| **Auto-Evo** | 自动进化系统：每代在后台对每个 Patch 运行 Miche 生态位竞争、突变与迁移（`src/auto-evo/`） |
| **Miche**（Microbial Niche？） | 物种生态位竞争树；节点为 `SelectionPressure`，叶可被一个物种占据（`Miche.cs:28`）；文档 `doc/auto_evo.md` 称 Miche Algorithm |
| **SelectionPressure** | 选择压力：对物种在该生态位打分、给能量、提供定向突变策略（`SelectionPressure.cs`） |
| **Stress / 压力（误读注意）** | 代码中 `Pressure` 一词双关：(a) 大气压（`BiomeConditions.Pressure`，Pa）；(b) 选择压力（`SelectionPressure`）。阅读时看上下文 |
| **StrictNicheCompetition** | 人口模拟中是否把每级相对分平方的设置（`auto-evo_parameters.json`，默认 true；`MichePopulation.cs:362-364`） |
| **MP（Mutation Points）** | 玩家在编辑器修改物种的点数预算；`BASE_MUTATION_POINTS=100`（`Constants.cs:1331`）；AI 突变也有 `BASE_MUTATION_POINTS * AIMutationMultiplier` |
| **Hex** | 六边形坐标（轴向坐标 `(q, r)` + 六邻居偏移表），器官布局与编辑器网格单位（`src/general/Hex.cs`） |
| **Organelle / OrganelleLayout** | 器官（`PlacedOrganelle` 实例）与 Hex 布局容器（`OrganelleLayout.cs`） |
| **Compound** | 化合物枚举（`ushort`）；`ATP`、`Glucose`、`Oxygen`、`Carbondioxide`、`Ammonia`、`Phosphate`、`HydrogenSulfide`、`Iron` 等（`Compound.cs:16-60`） |
| **CompoundBag** | 细胞化合物存储（容量、有用物集合、容量特化） |
| **CompoundCloud / CloudPlane** | 二维化合物密度网格（3×3 分块，每格 `Vector4` 4 化合物），支持扩散/平流/吸收（`CompoundCloudPlane.cs`） |
| **TweakedProcess** | 细胞实际运行的过程及倍率（`TweakedProcess.cs`） |
| **BioProcess / ProcessSpeedInformation** | 代谢过程定义（输入/输出、酶、速率）与运行态速度信息 |
| **Patch / PatchMap / Biome** | 地块（生态节点）、地块图（Delaunay 生成的连通图）、生物群系定义（`Patch.cs`、`PatchMap.cs`、`Biome.cs`） |
| **BiomeConditions** | 一个 Patch 当前/基准/平均/最大/最小环境条件（化合物、温度、压强、光照、深度） |
| **PatchEvent（ActivePatchEvent）** | 限时环境事件（温度/光照/化合物变动、陨石等），由 `PatchEventsManager` 管理 |
| **Generation / 代** | 进入编辑器一次 = 推进 5000 万年 = 一代；`GenerationHistory` 记录每代人口（`GameWorld.cs`、`EditorBase.cs`） |
| **ExternalEffects** | 局内玩家/AI 行为造成的种群变化，暂存到 Auto-Evo run 中合并（`AutoEvoRun.ExternalEffects`） |
| **SimulationCache** | 单个 Auto-Evo run 内的评分/能量缓存（`SimulationCache.cs`） |
| **RunResults** | Auto-Evo 一次 run 的结果集合与结果应用代码（`RunResults.cs`） |
| **EnergyBalanceInfo** | 能量收支：产出/消耗分项（编辑器与 Auto-Evo 共用） |
| **Stage** | 游戏阶段：`MicrobeStage`、`MacroscopicStage`、`SocietyStage` 等；`StageBase` 为基类 |
| **Editor / EditorAction / EditorActionHistory** | 编辑器、可逆编辑操作与历史（含 MP 重算） |
| **GameSpeed** | 全局速度 `Paused/Normal/Fastest`（`GameWorld.cs`） |
| **WorldSeed / WorldSeed.Domain** | 世界种子及派生域枚举（`GameWorld`、`AutoEvoModifySpecies` 等） |
| **PhysicsSteppingState** | 后台物理 5 档状态机（`PhysicsSteppingState.cs`）；评估 1s、恢复 90s |
| **CommandBuffer** | 延迟实体命令录制器（`engine/commands/CommandBuffer.cs`） |
| **UnsavedEntities** | 读档时跳过保存的实体集合（`WorldSimulation.cs:21-50` 区段） |
| **ReadOnlyMiche** | 并发/迁移步骤只读的 Miche 树副本（`RunResults.cs:547`、`Miche.cs:311-329`） |
| **PlayerAutoEvoStrength** | 玩家物种在 Auto-Evo 中的受保护强度（`AutoEvoRun.cs:516-551`、`WorldGenerationSettings`） |
| **AIMutationMultiplier** | AI 物种每代突变点数倍率（`WorldGenerationSettings`） |
| **LAWK** | "Life As We Know It" 开关：限制只使用现实已知的器官/特性（`WorldGenerationSettings`、`OrganelleDefinition.LAWK`） |
| **TutorialPhase / TutorialState** | 教程阶段与状态机（`src/tutorial/`） |
| **IMod / IModInterface** | Mod 接口与事件入口（`src/modding/`） |
| **IArchivable / ISaveContext / SaveUpgrader** | 存档序列化接口、上下文与全局升级步骤（`src/saving/`、`SharedBase/Archive`） |
| **MainGameState** | 存档中记录的游戏状态枚举（`MainGameState.cs:10-51`） |
| **DummyWorldSimulation** | 宏观阶段的空壳模拟（占位） |
| **MicrobeVisualOnlySimulation** | 仅用于展示的轻量模拟（编辑器预览/照片等） |
| **SpawnSystem / Spawners** | 实体生成与反生成系统及具体刷怪器函数 |
| **EntityWeight** | 生成预算中不同类型实体的权重（微生物 2、浮块 1、器官 0.1 等） |

## G. 未验证项与已知缺口

1. **未运行任何构建/测试/游戏**（任务约束）：所有性能数字（60FPS、2500 实体、Auto-Evo 单步 5–20ms）均来自源码注释/文档/基准代码的目标值，不是实测。
2. **`NET 11` / `LangVersion 15` / `Godot.NET.Sdk/4.8.0`**：取自 `Thrive.csproj`，未实际编译验证。
3. **测试用例总数 ~347**：按测试文件内 `[Test]`/`[TestCase]` 计数估算，未运行 `dotnet test`。
4. **部分正文中使用的行号未逐一二次核对**（标为“约”或段区间者以文件与符号为准）；锚点索引 E 中前 115 条来自已核对记录，按提交变动可能偏移。
5. **`doc/profiling.md` 的工具链是否仍适用**（Mono profiler/gprof）未验证。
6. **`PatchMapGenerator` 第 4 阶段**（无块时补陨石）、`ApplyPatchEnvironmentVariation` 的随机范围只做了部分阅读（`PatchMapGenerator.cs` 相关分支）。
7. **`MulticellularGrowthSystem`、`EngulfingSystem`、`OsmoregulationAndHealingSystem`、`MicrobeMovementSystem` 仅分段阅读**；多细胞生长状态机、吞噬判定的精确条件未逐行核对（正文对它们只做概括）。
8. **Mod 加载与创意工坊**：`ModLoader`/`ModInterface`/`SteamClient` 只读了接口与部分调用点，未追踪完整加载流程。
9. **`StrictNicheCompetition` 的设计动机**（为何平方）无文档，正文的“超线性份额”是 [推断]。
10. **`AUTO_EVO_CHUNK_AMOUNT_NERF` 的数学性质**：作者注释承认非严格，未有解析解。
11. **本地 `.git` 为浅克隆**（仅 1 条提交）：无法分析历史演进、提交频率、哪个决定何时做出。
12. **`doc/input_system.md`**：rejected note 引用了该文档关于 `InputManager` 的设计说明；正文对其只做了概述，未逐行核对重绑定细节。
13. **货币/文明阶段数据文件**（`early_stage/*.json` 等）只确认存在与加载方式，未细读内容。
14. **月/日/文本本地化**：`locale/` 有 18MB 翻译文件未检查；报告不涉及 i18n 实现质量。
15. **外部资料**：未联网查阅 Thrive 官方 wiki/论坛（除仓库内 `doc/`），不排除仓库外有与代码不一致的说明。

---

### 附录修订记录

- 2026-12-17：初版，覆盖 A–G 七节，配合 `REPORT.md`、`ESSENCE.md`、`READING_LOG.md`、`notes/` 使用。
