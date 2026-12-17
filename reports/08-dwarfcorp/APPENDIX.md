# 08-dwarfcorp 详实附录（APPENDIX）

> 本附录与 `REPORT.md` 配套：A 字段表、B 常量表、C 算法伪代码、D 端到端调用链、E 证据锚点索引（符号 + 路径:行号，逐条真实）、F 术语/枚举速查、G 未验证项。所有行号基于 commit `45a1c39`。

## A. 核心数据结构字段表

### A.1 `VoxelData`（`DwarfCorp/World/Voxels/VoxelData.cs:12-41`）

| 字段 | 类型 | 长度 | 语义 / 位域 |
| --- | --- | --- | --- |
| `Types` | `byte[]` | 4096 | 体素类型 ID；0=空；下标 `(Y*16+Z)*16+X` |
| `Grass` | `byte[]` | 4096 | 高 4 位草型 0–15；低 4 位衰减计数 0–15 |
| `Decal` | `byte[]` | 4096 | 低 5 位贴花类型 0–31；高 3 位保留 |
| `Liquid` | `byte[]` | 4096 | 高 2 位液体类型（`LiquidType`：None/Water/Lava）；低 6 位液面 0–8 |
| `RampsSunlightExploredPlayerBuilt` | `byte[]` | 4096 | 低 5 位坡道类型 0–31；bit5 Sunlight；bit6 Explored；bit7 PlayerBuilt |
| `LiquidPresent` | `int[16]` | 每 y 一层 | 该 y 层非空液体体素计数；`LiquidType`/`QuickSetLiquid` 维护 |
| `VoxelsPresentInSlice` | `int[16]` | 每 y 一层 | 该层实心体素计数；`RawSetType`/`OnTypeSet` 维护 |
| `SliceCache` | `RawPrimitive[16]` | 每 y 一层 | 该 y 层网格缓存；`lock(Data.SliceCache)` 访问 |

### A.2 `VoxelHandle`（`DwarfCorp/World/Voxels/VoxelHandle.cs:11-131`）

| 字段/属性 | 类型 | 语义 |
| --- | --- | --- |
| `Coordinate` | `GlobalVoxelCoordinate`（readonly struct 字段） | 全局体素坐标，唯一序列化字段；决定相等性/哈希 |
| `_cache_Chunk` | `VoxelChunk`（`[JsonIgnore]`） | 命中的区块；`null` 即无效句柄 |
| `_cache_Index` | `int`（`[JsonIgnore]`） | 区块内线性下标 |
| `_cache_Local_Y` | `int`（`[JsonIgnore]`） | 局部 y，用于切片计数/缓存索引 |
| `IsValid` | `bool` | `_cache_Chunk != null` |
| `Chunk`/`WorldPosition`/`Center`/`GetBoundingBox()` | 计算属性 | 位置=坐标转 Vector3；盒=[pos,pos+1] |
| 属性读写 | `TypeID/Type/RampType/Sunlight/IsExplored/IsPlayerBuilt/GrassType/GrassDecay/DecalType/LiquidType/LiquidLevel` | 直接位读写；Type/草/贴花/探索写会触发失效/事件；液体类型写维护 `LiquidPresent` |

### A.3 `VoxelType`（`DwarfCorp/World/Voxels/VoxelType.cs:12-68`，内容 JSON 模式）

| 字段 | 类型 | 默认/语义 |
| --- | --- | --- |
| `ID` / `Name` | `short` / `string` | 运行时按加载顺序重编；名称是稳定键 |
| `Top/Bottom/Sides` | `Point` | 地形图集 32×32 瓦片坐标 |
| `Transitions` / `HasTransitionTextures` / `TransitionTiles` | enum/bool/`Point[]` | 过渡纹理（水平/垂直，16 或 16×16 组合） |
| `ReleasesResource`/`ResourceToRelease`/`ProbabilityOfRelease` | bool/string/float | 破坏时掉落资源 |
| `StartingHealth` | `float` | 挖掘所需生命值（`KillVoxelTask.VoxelHealth` 初值） |
| `CanRamp`、`IsBuildable`、`BuildRequirements` | bool、bool、`List<string>` | 坡道/可建造与材料标签 |
| `IsFlammable`、`EmitsLight`、`IsTransparent`、`IsInvincible` | bool | 物理/渲染/光照属性 |
| `MinSpawnHeight`/`MaxSpawnHeight`/`SpawnProbability`/`Rarity`/`SpawnClusters` | float/bool | 矿脉/生成条件 |
| `IsSoil`/`IsSurface`/`GrassSpreadsHere`/`SpawnOnSurface` | bool | 草扩散与地表生成 |
| `TemplateSolid` | `TemplateSolidShapes` | SoftCube/HardCube/LowerSlab（新网格器） |
| `Tint`/`MinimapColor`、`ExplosionSoundResource`/`HitSoundResources` | Color/string[] | 表现 |
| 运行时缓存 | `TransitionTextures`、`ExplosionSound`、`HitSound` | `[JsonIgnore]` |

### A.4 `ChunkFile` / `SaveGame`（`DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；`SaveGame.cs:11-21`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `ChunkFile.ID`/`Origin` | `GlobalChunkCoordinate`/`GlobalVoxelCoordinate` | 区块坐标与原点 |
| `Liquid/Types/GrassType/RampsSunlightExplored/Decals` | `byte[]` | 与 `VoxelData` 五数组对应（JSON base64） |
| `VoxelTypeMap/GrassTypeMap/DecalTypeMap` | `Dictionary<int,string>` | 保存时 ID→名字；读档 `Remap` 按名映射 |
| `SaveGame.Metadata` | `MetaData` | 版本、时间、渲染设置、相机、公司信息 |
| `SaveGame.PlayData` | `PlayData` | `Components: ComponentSaveData`、`Tasks`、`PersistentData`、`Factions`、`Stats`、`ConversationMemory`、`TutorialSaveData` |
| `SaveGame.ChunkData` | `List<ChunkFile>` | 全图区块 |
| `SaveGame.Screenshot` | `Texture2D`（`[JsonIgnore]` 文件 png） | 存档缩略图 |

### A.5 `GameComponent`（`DwarfCorp/Components/GameComponent.cs:16-200` + `Components/Body.cs:13-170`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `Name` | `string` | 调试名/序列化名 |
| `GlobalID` | `uint` | 全局唯一 ID，`ComponentManager.MaxGlobalID++` 分配 |
| `ParentID` | `uint`（`[JsonProperty]`，默认 `InvalidID=0`） | 父组件 ID |
| `CachedParent` | `GameComponent`（`[JsonIgnore]`） | 惰性解析的父引用 |
| `Flags` | `GameComponent.Flag`（`[Flags]`） | Visible=1、Active=2、Dead=4、ShouldSerialize=8、RotateBoundingBox=64、DontUpdate=128 |
| `Tags` | `List<string>` | "Dwarf"、"Teleportable" 等字符串标签 |
| `SerializableChildren` / `Children` | `List<uint>` / `List<GameComponent>` | 序列化中间量与运行时子列表 |
| `World` / `Manager` | `WorldManager` / `ComponentManager`（`[JsonIgnore]`） | 反序列化经 `StreamingContext` 注入 |
| `CollisionType`、`BoundingBoxSize`、`LocalBoundingBoxOffset`、`ReservedFor`、`OnDestroyed` | 枚举/向量/组件/委托（Body.cs） | 碰撞类别、AABB、预留者、销毁回调 |
| `GlobalTransform`/`LocalTransform`/`AnimationQueue` | Matrix/Matrix/List | 变换与缓动动画队列（`Body.cs` 处理） |

### A.6 `Task` / `TaskManager`（`DwarfCorp/TaskManagement/Task.cs:9-55`；`TaskManager.cs:11-136`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `Category` | `TaskCategory`（位标志） | 职业能力过滤 |
| `Priority` | `TaskPriority` | NotSet=-1 … Urgent=4；`AddTask` 会套 Overworld 默认值 |
| `MaxAssignable` | `int` | 最多分配人数（默认 1，`KillVoxelTask`=3） |
| `AssignedCreatures` | `List<CreatureAI>` | 已分配者 |
| `Name` | `string` | 显示名且被用作相等/哈希/去重键（TODO 标注） |
| `BoredomIncrease` / `EnergyDecrease` | `float`（每秒） | 执行时无聊/精力修正 |
| `AutoRetry` / `ReassignOnDeath` / `WasCancelled` / `Hidden` | `bool` | 生命周期策略 |
| `FailureRecord` | `FailureRecord` | 失败原因记录 |
| `Tasks`（Manager） | `List<Task>` | 全部任务；`updateIdx` + `workGroupSize=2048` 滑动巡检 |
| `AssignedCreatures` 相关 | — | `CleanupInactiveWorkers` 清死/非激活 |

### A.7 `Act`（`DwarfCorp/TaskManagement/Act.cs:20-70`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `Status`（枚举） | Running / Fail / Success | 每帧 `Tick` 的返回 |
| `Children` | `List<Act>` | 组合节点子项 |
| `Name` | `string` | 调试/描述 |
| `IsInitialized` | `bool` | 是否已创建迭代器 |
| `Enumerator` | `IEnumerator<Status>`（`[JsonIgnore]`） | C# 迭代器状态机 |
| `LastTickedChild` | `Act`（`[JsonIgnore]`） | 调试/描述用 |
| `IsCanceled` | `bool` | `OnCanceled` 递归置位 |

### A.8 `MoveState` / `MoveAction`（`DwarfCorp/Components/AI/MoveAction.cs:11-90`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `MoveState.Voxel` | `VoxelHandle` | 当前体素 |
| `MoveState.VehicleType` | `VehicleTypes`（None/Rail） | 载具类型 |
| `MoveState.Rail` / `PrevRail` | `RailEntity` | 轨道车状态 |
| `MoveState.Tag` | `object` | 附加信息（如 `ElevatorMoveState{Entrance, Exit}`） |
| `MoveAction.DestinationState` / `SourceState` | `MoveState` | 边两端 |
| `MoveAction.DestinationVoxel` / `SourceVoxel` / `Diff` | `VoxelHandle`/`VoxelHandle`/`Vector3` | 快捷字段/3×3×3 邻域偏移 |
| `MoveAction.MoveType` | `MoveType` | 动作类型（15 种） |
| `MoveAction.InteractObject` / `ActionVoxel` | `GameComponent` / `VoxelHandle` | 梯子/门/传送门/攀爬墙 |
| `MoveAction.CostMultiplier` | `float` | 边代价倍率（电梯=队列+1） |

### A.9 `CreatureStats` 相关（`Components/AI/CreatureStats.cs:18-156`；`CreatureStats-Status.cs:13-67`；`CreatureClass.cs:9-41`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `StatAdjustments` | `List<StatAdjustment>`（`[JsonProperty]`） | 属性叠加栈：base stats / status / buffs |
| 六属性 + Size | 计算属性（求和，下限 1） | Dexterity/Constitution/Strength/Wisdom/Charisma/Intelligence/Size |
| `AllowedTasks` | `TaskCategory` | 允许任务位掩码（默认 Attack\|Gather\|Plant\|Harvest\|Chop\|Wrangle\|TillSoil） |
| `Hunger/Energy/Happiness/Health/Boredom` | `Status` | 各含 Max/Min/SatisfiedThreshold/DissatisfiedThreshold/CurrentValue |
| `CurrentClass`/`CurrentLevel`/`Species` | `CreatureClass`/`Level`/`CreatureSpecies` | 由 `ClassName`/`SpeciesName` 反序列化重建 |
| `LevelIndex`/`XP`/`Money`/`IsAsleep`/`IsOnStrike`/`IsFleeing` | int/int/`DwarfBux`/bool… | 职业等级、钱包、状态 |
| `FullName`/`Title`/`Gender`/`RandomSeed`/`VoicePitch` | string… | 身份/个性种子 |
| `CurrentLevel.Pay` 等 | `Level{Name, Pay, XP, BaseStats, ExtraWeapons, HealingPower}` | 工资/升级 |

### A.10 `Status` 阈值表（`Components/AI/CreatureStats-Status.cs:13-67`）

| 需求 | MaxValue | MinValue | SatisfiedThreshold | DissatisfiedThreshold | 初值 |
| --- | --- | --- | --- | --- | --- |
| Hunger | 100 | 0 | 95 | 15 | 100 |
| Energy | 100 | 0 | 99 | 15 | 100 |
| Happiness | 100 | 0 | 49 | 20 | 50 |
| Health | 1 | 0 | 0.8 | 0.15 | 1 |
| Boredom | 35 | 0 | 20 | 15 | 30 |

## B. 关键常量与参数表

### B.1 体素与区块（`DwarfCorp/World/Voxels/VoxelConstants.cs:10-76`）

| 常量 | 值 | 说明 |
| --- | --- | --- |
| `ChunkSizeX/Y/Z` | 16 | 区块边长 |
| `ChunkVoxelCount` | 4096 | 每块体素数 |
| `XDivShift/YDivShift/ZDivShift` | 4 | 坐标→区块移位 |
| `XModMask/YModMask/ZModMask` | 0x0F | 坐标→局部取模 |
| `MaximumVoxelTypes` | 256 | `Types` 为 byte |
| `MaximumGrassTypes` / `MaximumGrassDecay` | 16 / 16 | 草 nibble |
| `MaximumDecalTypes` | 32 | 贴花 5 bit |
| `RampTypeMask` | 0x1F | 坡道 5 bit |
| `SunlightMask`/`ExploredMask`/`PlayerBuiltVoxelMask` | 0x20/0x40/0x80 | 三个标志位 |
| `LiquidTypeMask`/`LiquidLevelMask` | 0xC0/0x3F | 液体类型 2 bit / 液面 6 bit |
| `SelectionIDBit` | 0x80000000 | GPU 拾取 ID 保留位（Y 7 bit, X 12 bit, Z 12 bit） |

### B.2 水（`DwarfCorp/World/Water/WaterManager.cs:18-24, 129-140`）

| 常量 | 值 |
| --- | --- |
| `maxWaterLevel` / `threeQuarterWaterLevel` / `oneHalfWaterLevel` / `oneQuarterWaterLevel` | 8 / 6 / 4 / 2 |
| `rainFallAmount` / `inWaterThreshold` / `waterMoveThreshold` | 1 / 5 / 1 |
| `EvaporationLevel` | 1（液面≤1 时 1% 蒸发） |
| `GetSpreadRate` | Water 0.5；Lava 0.1–0.2 |

### B.3 时间、模拟与线程（`DwarfCorp/Tools/Timer.cs`、`GameSettings.cs`、`World/WorldManager.cs`、`Components/Physics/Physics.cs`）

| 常量/默认值 | 值 | 出处 |
| --- | --- | --- |
| `MaximumElapsedGameTime` | `60/10` 秒 = 6s | `Tools/Timer.cs:153` |
| `EnableSlowMotion` 系数 | 0.1 | `Timer.cs:132` |
| `WorldTime` 初始日期 / `Speed` | 1432-04-01 08:00 / 100 | `World/WorldTime.cs:44-48` |
| `Physics.FixedDT` / `MaxTimesteps` | 1/60 / 5 | `Components/Physics/Physics.cs:35-36` |
| 物理休眠阈值 / 计时 | `|v|² < 0.05` / 5 真实秒 | `Physics.cs:97, 132-144` |
| `EntityUpdateDistance` | 128 | `GameSettings.cs:171` |
| `MaxLiveChunks` | 10 | `GameSettings.cs:216` |
| `NumPathingThreads` | 2 | `GameSettings.cs:262` |
| `AutoSave` / `AutoSaveTimeMinutes` / `MaxSaves` | true / 20 / 15 | `GameSettings.cs:197-198, 207` |
| `HoursUnhappyBeforeQuitting` | 4.0 | `GameSettings.cs:210` |
| `DwarfArrivalDelayHours` / `LandCost` | 4 / 3 | `GameSettings.cs:215, 218` |
| `checkFoodTimer` | 60 真实秒 | `WorldManager.cs:33` |
| `orphanedTaskRateLimiter` | 10 真实秒 | `WorldManager.cs:35` |
| `Faction.HandleThreatsTimer` | 1 真实秒 | `Faction.cs:22` |
| `ChunkUpdateTimer` | 0.1 游戏秒 | `ChunkManager.cs:98` |
| `CreatureAI.BehaviorTimer` / `_preEmptTimer` | 随机 3–8 秒 / 4 秒 | `CreatureAI.cs:26-27` |
| `AutoSaveTimer`（PlayState） | 20×60 真实秒 | `PlayState.cs:85` |
| `PlanAct.MaxExpansions` / `MaxTimeouts` / `Weights` | 10000 / 4 / 随机 1.0–3.0 | `PlanAct.cs:49, 53, 55` |
| `TaskManager.workGroupSize` | 2048 | `TaskManager.cs:110` |
| `AssignTasksGreedy maxPerDwarf` | 100（High 以上不受限） | `TaskManager.cs:186, 281` |
| 交互距离（右键/悬停等） | `TeleportDistanceSquared`（`CreatureMovement`） | `CreatureMovement.cs:349` |
| 物理材质（矮人） | 盒 0.5³、质量 1、重力 (0,-10,0)、阻尼 0.999 | `Dwarf.cs:20-21` |
| 浮力 | 向上 25 | `Physics.cs:305` |

### B.4 寻路动作代价/速度（`DwarfCorp/Components/AI/CreatureMovement.cs:23-185`）

| MoveType | Cost | Speed | CanMove 默认 | 备注 |
| --- | --- | --- | --- | --- |
| Teleport | 1.0 | 1.0 | false | 矮人开启并改 Speed 10（`Dwarf.cs:49-51`） |
| EnterVehicle / ExitVehicle | 1.0 / 1.0 | 1.0 / 1.0 | false | 矮人开启并改 Cost 0.01（`Dwarf.cs:55-57`） |
| RideElevator | 0.1 | 1.0 | false | 实际代价倍率再乘 `QueueSize+1` |
| RideVehicle | 0.1 | 10.0 | false | 矮人 Speed 3、Cost 0.01 |
| Climb | 1.0 | 0.5 | true | 需梯子 Tag "Climbable" |
| Dig | 50000.0 | 1.0 | false | 邻接生成分支被注释，实际不产生 |
| Walk | 1.0 | 1.0 | true | |
| Swim | 2.0 | 0.5 | true | |
| Jump / HighJump | 1.0 / 1.0 | 1.0 / 1.0 | true | HighJump 已注释 |
| Fly | 1.0 | 1.0 | false | |
| Fall / DestroyObject / ClimbWalls | 其余见源码 | | | 矮人 ClimbWalls Cost 50、Speed 0.15（`Dwarf.cs:53-54`） |

### B.5 世界生成（`OverworldGenerationSettings.cs:7-14`；`OverworldMap.cs:10-18`；`Overworld.cs:15-21`；`WorldManager-Loading.cs:342`）

| 参数 | 值 |
| --- | --- |
| `Width` / `Height` | 128 / 128 |
| `zLevels` / `NumCaveLayers` | 4 / 8 |
| `NumCivilizations` / `NumRains` / `NumVolcanoes` | 5 / 1000 / 3 |
| `RainfallScale` / `NumFaults` / `SeaLevel` / `TemperatureScale` | 2.0 / 3 / 0.17 / 1.0 |
| Perlin | Frequency 0.7, Lacunarity 0.8, OctaveCount 4, Persistence 0.2 |
| 侵蚀 | `rainLength=250`，`numRainSamples=3`，`erosionRate=0.9`，速度 `0.1*g+0.7*v+0.2*randCircle` |
| 火山 | `volcanoSamples=4`，`volcanoSize=11`，半径 2 内挖坑，`f=(sin(fDist)^3+1)*0.2` |
| 高度量化 | `h = floor(h * (1/0.1)) * 0.1` |
| 最终高度 | `clamp(lookup*Faults*Erosion + Weathering, 0, 1)` |
| 降雨 | `rainAmount = moisture*0.017*h + moisture*0.0006`，蒸发 `Rand(0.01,0.02)` |
| 初始玩家资金 | 300.0m |

### B.6 事件导演（`DwarfCorp/World/Events/Scheduler.cs:12-30, 82-147`）

| 参数 | 值 |
| --- | --- |
| `CurrentDifficulty` / `TargetDifficulty` / `MaxDifficulty` | 5 / 5 / 30 |
| `DifficultyDecayPerHour` | 0.5 |
| `MaxForecast` / `MinSpacingHours` / `MaxSpacingHours` | 2 / 1 / 4 |
| `MinimumStartTime` | 8（首个预告最早 8 小时后） |
| `TargetDifficulty` 更新 | `0.1*Max + 0.9*Target`（每小时） |
| 候选约束 | `ForecastDifficulty(now) + ev.Difficulty <= TargetDifficulty`；不同名；和平难度仅 `SpawnOnTranquil` |
| 预测丢弃条件 | 事件预告需在 `now + (MinimumStartTime + randInt(MinSpacing, MaxSpacing), 0, 0)`；后续 `prev.Date + randInt(1,4) + CooldownHours` |

### B.7 心情/工作修正（`GameSettings.cs:228-259`）

| 设置 | 值 |
| --- | --- |
| Boredom_Gamble / NormalTask / Sleep / ExcitingTask / BoringTask / Eat / Walk | -10 / -0.1 / 0.1 / -0.5 / 0.5 / -0.1 / -0.2 |
| Energy_Arduous / Tiring / Refreshing / Restful | -0.5 / -0.1 / 0.1 / 1.0 |
| IdleBehavior_Craft/Binge/Train/Walk/Relax/Gamble/Research/Mourn/Potions/Loiter/Heal/Restock | 0.03/0.02/0.2/0.1/0.8/0.4/2.0/0.1/0.2/4.0/2.0/32.0 |
| `CreatureMovementAdjust` | 0.75 |
| `DrownChance` | 0.01 |
| `Wear_Attack/Wear_Dig/Wear_Craft` | 0.5 / 1.0 / 0.5 |
| `MaxVoxelDesignations` | 1024 |

## C. 核心算法伪代码 / 公式

### C.1 加权可取消 A*（`DwarfCorp/Tools/Planning/AStarPlanner.cs:168-360, 713-728`）

```
function Path(mover, start, goal, chunks, maxExp, weight, continueFunc):
  octree = buildOctTree(playerFaction.OwnedObjects)   // 用于传送门
  teleports = objects with Tag "Teleporter"
  if mover.IsSessile or !goal.IsPossible(): return Invalid
  open = {start}; closed = {}; cameFrom = {}; g[start] = 0
  f.push(start, g[start] + weight * goal.Heuristic(start.Voxel))
  n = 0
  while open not empty and n < maxExp:
    if n % 10 == 0 and !continueFunc(): return Cancelled
    cur = f.popMin()                                   // 可能返回 InvalidState，则 n++ 重试
    n += 1
    if goal.IsInGoalRegion(cur.Voxel) and cur in cameFrom:
        return ReconstructPath(cameFrom, cameFrom[cur], start)
    open.remove(cur); closed.add(cur)
    neighbors = mover.GetMoveActions(cur, teleports, storage)   // 3×3×3 邻域，能力表生成
    adj = first neighbor: VehicleType==None and goal.IsInGoalRegion(n.Voxel)
    if adj valid and cur in cameFrom: return ReconstructPath(cameFrom, adj, start)
    for e in neighbors:
      if e.DestinationState in closed: continue
      g2 = g[cur] + GetDistance(cur.Voxel, e.Dest.Voxel, e.MoveType, mover) * e.CostMultiplier
      if e.Dest in open and g2 >= g[e.Dest]: continue
      open.add(e.Dest); cameFrom[e.Dest] = e; g[e.Dest] = g2
      f.push(e.Dest, g2 + weight * (goal.Heuristic(e.Dest.Voxel) + (e.Dest.VehicleType==None ? 100 : 0)))
    if n >= maxExp: return MaxExpansionsReached
  return NoSolution

GetDistance(a,b,action,mover):
  c = mover.Cost(action)
  return |a.WorldPosition - b.WorldPosition|² * c + c
```

### C.2 水滴侵蚀（`DwarfCorp/World/Overworld/OverworldGenerator.cs:365-419`）

```
for i in 0..numRains-1:
   best = argmax over k in 0..2 of (x=rand(1,w-1), y=rand(1,h-1)) by buffer[x,y]
   pos = best; velocity = 0
   for j in 0..rainLength-1:
      g = GetMinNeighbor(buffer, pos)          // 邻域最低方向的梯度
      h = GetHeight(buffer, pos)
      if h < seaLevel or |g|² < 1e-12: break
      Erosion[pos] = MinBlend(Erosion[pos], erosionRate * Erosion[pos])   // erosionRate=0.9
      velocity = 0.1*g + 0.7*velocity + 0.2*RandVector2Circle()
      pos += velocity                           // 浮点采样（双线性）
```

### C.3 液体离散更新（`DwarfCorp/World/Water/WaterManager.cs:154-270`）

```
for each chunk in chunks:
  for y in 0..15:
    if chunk.Data.LiquidPresent[y] == 0: continue
    order = SlicePermutations[rand(0,16)]        // 预洗牌 256 个 (x,z)
    for idx in order:
      v = voxel(x=idx%16, z=idx/16, y)
      if v.TypeID != 0 or v.LiquidType == None or v.Level < 1: continue
      if v.Level <= 1 and rand() < 0.01: v.clear(lava→Stone); continue
      below = v below
      if below.valid and below.empty:
         if below.LiquidType == None: below.set(v.Type, v.Level); v.clear(); splash; continue
         space = 8 - below.Level
         if space >= v.Level: below.Level += v.Level; v.clear(); interact(below, v, below); continue
         if space > 0: v.Level -= space; below.Level = 8; interact(...); continue
      if v.Level <= 1: continue
      for d in perm(ManhattanNeighbors2D, random rotation):
         nb = v + d
         if nb.valid and nb.empty and nb.Level < v.Level:
             amt = floor(v.Level * SpreadRate(v.Type))      // water 0.5 / lava 0.1~0.2
             amt = min(amt, 8 - nb.Level)
             v.Level -= amt; nb.set(type, nb.Level + amt); interact(nb, ...); break
```

### C.4 事件导演小时更新（`DwarfCorp/World/Events/Scheduler.cs:122-147`）

```
Update(world, now):
  foreach active in ActiveEvents: if ShouldKeep: Update else Deactivate; prune
  if now.Hour == previousHour: return
  TargetDifficulty = 0.1*30 + 0.9*TargetDifficulty
  previousHour = now.Hour
  CurrentDifficulty = max(CurrentDifficulty - 0.5, 0)
  if Forecast not empty and now > Forecast[0].Date: ev = Forecast[0].Event; remove; Activate(ev)
  iters = 0
  while Forecast.Count < 2 and iters < 4: iters++; AddRandomEvent(world, now)

ForecastDifficulty(now):
  d = CurrentDifficulty; t = now
  for entry in Forecast:
     d = max(d - 0.5 * (entry.Date - t).TotalHours, 0)
     d += entry.Event.Difficulty
     d = max(d, 0); t = entry.Date
  return d
```

### C.5 任务选择与分配（`DwarfCorp/TaskManagement/TaskManager.cs:63-99, 186-313`）

```
GetBestTask(ai, minPriority=-1):
  best=null; bestCost=∞; bestPri=Eventually
  for t in Tasks:
    if !creature.Stats.IsTaskAllowed(t.Category): continue
    if t.AssignedCreatures.Count >= t.MaxAssignable: continue
    if t.IsComplete(world) or t.IsFeasible(creature) != Feasible: continue
    if t.Priority < bestPri or (int)t.Priority <= minPriority: continue
    cost = t.ComputeCost(creature) * (1 + t.AssignedCreatures.Count)
    if cost < bestCost or t.Priority > bestPri: best=t; bestCost=cost; bestPri=t.Priority
  return best

AssignTasksGreedy(newGoals, creatures, maxPerDwarf=100, maxToAssign=newGoals.Count):
  for each creature c: costList[c] = sort([ (g, IsFeasible? 0:1e10 + g.ComputeCost(c) + Σ existing_task_cost) for g in newGoals ])
  while goalsUnassigned > 0 and iters-- > 0 and numAssigned < maxToAssign:
     shuffle creature order; for each c:
        advance cursor until find task g: g.Assigned < g.MaxAssignable and !c.Tasks.Contains(g)
           and (c.feasibleCount < maxPerDwarf or g.Priority >= High) and g.IsFeasible(c)
        assign; goalsUnassigned-- if first assignment
  return unassigned goals
```

### C.6 矮人任务切换与 Act Tick（`DwarfCorp/Components/AI/DwarfAI.cs:360-529`）

```
each frame:
  DeleteBadTasks(); PreEmptTasks()
  if on fire: ChangeTask(LongWander("Freak out!"))
  if health dissatisfied: AssignTask(GetHealedTask)
  if energy dissatisfied: AssignTask(SatisfyTirednessTask)
  if energy critical: ChangeTask(SatisfyTirednessTask{Priority=Urgent})
  if hunger dissatisfied and edible available: AssignTask(SatisfyHungerTask{priority=critical?Urgent:Medium})
  if unpaid and funds >= pay: AssignTask(GetMoneyAct{Priority=High})
  if bored and no boredom-reducing task: AssignTask(ChooseIdleTask(true))
  if CurrentTask exists:
     apply Boredom/Energy rate * dt
     if CurrentAct null: CurrentAct = CurrentTask.CreateScript(Creature); if still null: ChangeTask(null)
     status = CurrentAct.Tick()
     if status == Fail: record failure; if ShouldRetry and not in list: ReassignCurrentTask()
     if CurrentTask.IsComplete or WasCancelled: ChangeTask(null)
     elif status != Running and !retried: ChangeTask(null)
  else:
     if happy: IsOnStrike=false
     else if on strike: UnhappinessTime += dt; if > 4h: announce last negative thought; LeaveWorld(); remove from faction
     if !onStrike: goal = GetEasiestTask(Tasks) ?? TaskManager.GetBestTask(this); if goal: ChangeTask(goal) else ChangeTask(ActOnIdle())
     else ChangeTask(ActOnIdle())
```

## D. 端到端调用链（带锚点）

**D.1 玩家挖掘指令 → 渲染**（同 REPORT §1.4 的紧凑版）

```
输入：PlayState.Update (PlayState-Input.cs:36) → GumInput.FireActions(…)
  → VoxSelector.Update()/Selected 事件 (PlayState-Input.cs:362-369；PlayState.cs OnEnter 绑定)
工具：new KillVoxelTask(voxel) → TaskManager.AddTask (TaskManager.cs:28-39) → 优先级覆盖 + 按名去重
      → KillVoxelTask.OnEnqueued → DesignationSet.AddVoxelDesignation (KillVoxelTask.cs:101-107；DesignationSet.cs:56-91)
      → VoxelHandle.Invalidate → InvalidateVoxel (VoxelHandle.cs:458-492) → Chunk.InvalidateSlice(y) (VoxelChunk.cs:31-40)
      → ChunkManager.InvalidateChunk (ChunkManager.cs:33-42) → RebuildQueue + RebuildEvent.Set()
分派：DwarfAI.Update (DwarfAI.cs:512-525) → TaskManager.GetBestTask (TaskManager.cs:63-99)
      → CreatureAI.ChangeTask (CreatureAI.cs:673-693) → KillVoxelTask.CreateScript → KillVoxelAct
规划：PlanAct.Run (PlanAct.cs:169) → PlanService.HandleRequest (PlanService.cs:80-107)
      → AStarPlanner.FindPath (AStarPlanner.cs:670-702) → Path (168-360) → CreatureMovement.GetMoveActions (321-421)
执行：FollowPathAct.PerformStep (FollowPathAct.cs:49+) → Physics.Move/HandleCollisions (Physics.cs:100-240, 366-407)
世界变更：voxel.Type = Empty → VoxelHandle.OnTypeSet (387-456)：清草/贴花、计数、传播阳光、RadiusReveal(10)、
          NotifyChangedVoxel (ChunkManager.cs:75-81)
事件：主线程 ChunkManager.Update (248-271) → IVoxelListener.OnVoxelChanged + TaskManager.OnVoxelChanged
      → KillVoxelTask.CacheDirty = true；任务 IsComplete → TaskManager.Update 移除 → OnDequeued 清标记 (TaskManager.cs:122-133)
网格：RebuildVoxelsThread (ChunkManager.cs:147-211) → VoxelChunk.Rebuild (105-127) → VoxelListPrimitive.InitializeFromChunk (183-242)
渲染：PlayState.Render (PlayState-Render.cs:14) → WorldRenderer.Render (WorldRenderer.cs:283-490)
      → ChunkRenderer.Render (ChunkRenderer.cs:52-85) → chunk.Primitive.Render
```

**D.2 存档/读档链**

```
AutoSaveTimer(Real 20min) (PlayState-Input.cs:380-383) → PlayState.AutoSave → World.Save (WorldManager-Saving.cs:14-21)
  → Paused=true；GameStateManager.PushState(new WaitState("Saving...", SaveThreadRoutine))
SaveThreadRoutine (23-63)：NewOverworldFile.WriteFile；SaveGame.CreateFromWorld (SaveGame.cs:163-172)
  → MetaData.CreateFromWorld + PlayData.CreateFromWorld + ChunkFile.CreateFromChunk ×N (ChunkFile.cs:35-52)
  → WriteFile：Chunks/X_Y_Z.chunk + Metadata.json + World.json (SaveGame.cs:24-34)
  → DeleteOldestSave(maxToKeep=15) → Renderer.Screenshots.Add(128×128) → WorldRenderer.TakeScreenshot

读档：WorldManager.StartLoad → LoadThreaded → LoadFromFile (WorldManager-Loading.cs:61-84, 85-268)
  → SaveGame.LoadMetaFromDirectory → 版本白名单 (106-107) → 主线程 lazy: InstanceRenderer/Bloom/Sound/PlanService.Restart/MonsterSpawner/EntityFactory.Initialize
  → ChunkManager.LoadChunks → ChunkFile.ToChunk (Remap ID + 重建计数) → LoadPlayData → ComponentManager(ComponentSaveData) (92-146)
  → PlanSubscriber 由 OnDeserialized 重建 (CreatureAI.cs:47-51) → StartThreads → LoadStatus=Success
```

## E. 证据锚点索引（符号 + 路径:行号，逐条真实）

1. `DwarfGame`（类）— `DwarfCorp/DwarfGame.cs:26`；构造：`:58-83`；`Initialize`：`:198-209`；`LoadContent`：`:211-265`；`Update`：`:272-320`；`DoLazyAction`：`:145-151`
2. `GameStateManager`（类）— `DwarfCorp/GameStates/GameStateManager.cs:8`；`PopState`：`:18-36`；`PushState`：`:47-55`；`Update`：`:57-86`；`Render`：`:88-104`
3. `GameSettings.Settings`（类）— `DwarfCorp/GameSettings.cs:162`；`AutoResetFloatAttribute`：`:281-289`；`GameSettings.Load`：`:333-371`；`GameSettings.Current`：`:275`；`SET` 命令：`:401-429`
4. `WorldManager`（类）— `DwarfCorp/World/WorldManager.cs:19`；字段：`:21-74`；`Update`：`:190-343`；`try/catch` 吞异常：`:225-232`；`OnVoxelDestroyed`：`:366-387`
5. `WorldManager.StartLoad/LoadThreaded/LoadFromFile/CreateNewWorld` — `DwarfCorp/World/WorldManager-Loading.cs:33, 61, 85, 271`
6. `WorldManager.Save/SaveThreadRoutine` — `DwarfCorp/World/WorldManager-Saving.cs:14-63`
7. `WorldManager.Hire/HireImmediately/FireEmployee/PayEmployees` — `DwarfCorp/World/WorldManager-Employees.cs:23, 39, 80, 97`
8. `WorldManager.AddGameObject/RemoveGameObject/EnumerateIntersectingObjects` — `DwarfCorp/World/WorldManager-OctTree.cs:11, 27, 96, 119`
9. `WorldTime.Update` / `NewDay` — `DwarfCorp/World/WorldTime.cs:59-75`；事件字段 `:21-23`
10. `WorldRenderer.Render` — `DwarfCorp/World/WorldRenderer.cs:283-490`；`FillClosestLights`：`:237-267`；`SelectionBuffer` 通道：`:327-364`；`SetMaxViewingLevel`：`:591-612`
11. `Overworld`（类）— `DwarfCorp/World/Overworld/Overworld.cs:7-78`；`Create`：`:41-55`；`GetPolitics`：`:57-69`
12. `OverworldMap.GenerateHeightMapLookup` — `DwarfCorp/World/Overworld/OverworldMap.cs:63-91`；`CreateHeightFromLookupWithErosion`：`:93-101`；`WorldToOverworld`：`:257-260`；`GetBiomeAt`：`:274-290`
13. `OverworldGenerator.GenerateWorld` — `DwarfCorp/World/Overworld/OverworldGenerator.cs:158-283`；`CalculateRain`：`:285-313`；`Voronoi`：`:321-363`；`Erode`：`:365-419`；`SeedCivs/GrowCivs`：`:579-609`
14. `OverworldGenerationSettings` — `DwarfCorp/World/Overworld/OverworldGenerationSettings.cs:7-14`
15. `VoxelData` — `DwarfCorp/World/Voxels/VoxelData.cs:12-41`；`VoxelConstants`：`VoxelConstants.cs:8-78`
16. `VoxelHandle.UpdateCache` — `DwarfCorp/World/Voxels/VoxelHandle.cs:26-72`；`OnTypeSet`：`:387-456`；`InvalidateVoxel`：`:463-507`；`QuickSetLiquid`：`:325-334`
17. `VoxelChunk`（字段/`InvalidateSlice`/`Rebuild`）— `DwarfCorp/World/Voxels/VoxelChunk.cs:9-134`
18. `ChunkManager.RebuildVoxelsThread` — `DwarfCorp/World/Voxels/ChunkManager.cs:147-211`；`Update`：`:248-271`；`UpdateChunks`：`:232-246`；队列：`:25-71`
19. `ChunkManager` 数据表 — `DwarfCorp/World/Voxels/ChunkManager-Data.cs:21-97`
20. `ChunkUpdate.RunUpdate` — `DwarfCorp/World/Voxels/ChunkUpdate.cs:14-110`
21. `VoxelListPrimitive.InitializeFromChunk` — `DwarfCorp/World/Voxels/VoxelListPrimitive.cs:183-242`；`BuildVoxelFaceGeometry`：`:388-460`；`BuildVoxelTopFaceGeometry`：`:462-599`；`BuildGrassFringeGeometry`：`:660-842`
22. `GeometryBuilder.CreateFromChunk` — `DwarfCorp/World/Voxels/ChunkBuilder/GeometryBuilder.cs:19-75`；`GenerateFaceGeometry`：`:106-143`
23. `ChunkRenderer.Update` — `DwarfCorp/World/Voxels/ChunkRenderer.cs:107-132`；`Render`：`:52-85`
24. `WaterManager` — `DwarfCorp/World/Water/WaterManager.cs:13-271`；`UpdateWater`：`:142-152`；`DiscreteUpdate`：`:154-270`；`HandleLiquidInteraction`：`:78-87`
25. `Generator.Generate` — `DwarfCorp/World/ChunkGeneration/Generate.cs:18-66`；`GenerateChunk`：`GenerateChunk.cs:20-84`；`GenerateCaves`：`GenerateCaves.cs:46-90`；`GenerateOres`：`GenerateOres.cs:18-60`；`GenerateWater`：`GenerateWater.cs:19-41`
26. `ComponentManager` — `DwarfCorp/Components/Systems/ComponentManager.cs:23-330`；`Update`：`:247-278`；`AddComponent/RemoveComponent`：`:188-204`；`UpdatePaused`：`:310-320`
27. `GameComponent` — `DwarfCorp/Components/GameComponent.cs:16-200`；`Body.cs:128-141`（`Update`）
28. `Physics` — `DwarfCorp/Components/Physics/Physics.cs:35-36`（常量）；`Update`：`:109-297`；`CheckLiquids`：`:299-314`；`Collide`：`:338-364`；`HandleCollisions`：`:366-407`；`ResolveTerrainCollisionGradientMethod`：`:412-433`；`TestStaticAABBAABB`：`:443-539`
29. `CreatureAI` — `DwarfCorp/Components/AI/CreatureAI.cs:12-30`（字段）；`PreEmptTasks`：`:185-236`；`Update`：`:312-447`；`FightOrFlight`：`:615-651`；`ChangeTask`：`:673-693`；`Chat`：`:735-813`（bug `:787`）
30. `DwarfAI` — `DwarfCorp/Components/AI/DwarfAI.cs:44-329`（`IdleTasks`）；`Update`：`:335-549`；不调 `base.Update`：`:337`；罢工：`:499-509`；溺水硬编码：`:532`；`OnNotPaid/OnPaid`：`:609-622`
31. `CreatureMovement` — `DwarfCorp/Components/AI/CreatureMovement.cs:23-185`（动作表）；`Cost/Speed`：`:243-270`；`GetMoveActions`：`:321-421`；`EnumerateSuccessors`：`:423-882`（Dig 注释 `:797-880`，HighJump `:773-782`）；`GetInverseMoveActions`：`:892-984`
32. `MoveType` — `DwarfCorp/Components/AI/MoveType.cs:10-36`；`MoveState/MoveAction`：`MoveAction.cs:11-90`
33. `CreatureStats` — `DwarfCorp/Components/AI/CreatureStats.cs:18-156`；`Status` 阈值：`CreatureStats-Status.cs:13-67`；`CreatureClass`：`CreatureClass.cs:9-41`
34. `DwarfThoughts.Update` — `DwarfCorp/Components/AI/DwarfThoughts.cs:53-72`；`Dwarf` 装配/`Update`：`DwarfCorp/Entities/Dwarves/Dwarf.cs:17-62, 147-194`
35. `EntityFactory` — `DwarfCorp/Entities/EntityFactory.cs:21-129`（静态 World TODO `:31-32`）
36. `Task` / `TaskManager` — `DwarfCorp/TaskManagement/Task.cs:9-55`；`TaskManager.cs:28-39`（`AddTask`）、`:63-99`（`GetBestTask`）、`:109-136`（`Update`）、`:186-313`（`AssignTasksGreedy`）、`:320-430`（匈牙利）
37. `Act` / `Select` — `DwarfCorp/TaskManagement/Act.cs:20-70`；`ControlFlow/Select.cs:37-59`
38. `PlanAct` — `DwarfCorp/TaskManagement/LeafActs/PlanAct.cs:42-160, 169-200`；`FollowPathAct`：`FollowPathAct.cs:27-49`
39. `KillVoxelTask` — `DwarfCorp/TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs:10-118`
40. `AStarPlanner.Path` — `DwarfCorp/Tools/Planning/AStarPlanner.cs:168-360`；`GetDistance`：`:713-719`；`FindPath`：`:670-702`；`Value`/`PlanResultCode`：`:130-160`
41. `PlanService` — `DwarfCorp/Tools/Planning/PlanService.cs:42-109`
42. `DwarfTime.Update` / `MaximumElapsedGameTime` — `DwarfCorp/Tools/Timer.cs:127-153`
43. `Zone` — `DwarfCorp/World/Zones/Zone.cs:12-262`；`Stockpile`：`DwarfCorp/World/Zones/Stockpile.cs:18-336`；`BuildZoneOrder`：`DwarfCorp/World/Zones/BuildZoneOrder.cs:11-110`
44. `DesignationSet.AddVoxelDesignation` — `DwarfCorp/World/Designations/DesignationSet.cs:56-91`；枚举：`:139-160`
45. `Faction` — `DwarfCorp/World/Economy/Factions/Faction.cs:12-180`；`HandleThreats`：`:108-122`；`Politics`：`DwarfCorp/World/Economy/Factions/Politics.cs:12-120`
46. `Scheduler` — `DwarfCorp/World/Events/Scheduler.cs:10-148`；`ScheduledEvent`：`DwarfCorp/World/Events/ScheduledEvent.cs:10-61, 193-222`
47. `SaveGame` — `DwarfCorp/AssetManagement/GameSave/SaveGame.cs:11-182`；`ChunkFile`：`DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`
48. `FileUtils.GetStandardSerializer` — `DwarfCorp/AssetManagement/FileUtils-SaveJson.cs:47-69`；`TypeNameSerializationBinder`：`:25-45`
49. `FileUtils.LoadJsonListFromMultipleSources/LoadJsonListFromDirectory` — `DwarfCorp/AssetManagement/FileUtils-LoadJson.cs:44-84`
50. `AssetManager.Initialize/EnumerateModHooks/EnumerateAllFiles` — `DwarfCorp/AssetManagement/AssetManager.cs:47-84, 136-151, 207-218`；`DiscoverMods`：`AssetManager-ModDiscovery.cs:19-76`；`ModCompiler.CompileCode`：`ModCompiler.cs:13-60`
51. `Library.InitializeVoxels` — `DwarfCorp/Library/VoxelLibrary.cs:68-120`；`InitializeResources`/`MetaResourceFactory`：`DwarfCorp/Library/ResourceLibrary.cs:15-32, 60-197`
52. `FixedInstanceArray.Update/Render` — `DwarfCorp/Graphics/Instancing/FixedInstanceArray.cs:150-310`；`TiledInstanceGroup`：`DwarfCorp/Graphics/Instancing/TiledInstanceGroup.cs:22-110`；`InstanceRenderer`：`DwarfCorp/Graphics/Instancing/InstanceRenderer.cs:12-50`
53. `PlayState-Render.Render` — `DwarfCorp/GameStates/Play/PlayState-Render.cs:14-68`；`PlayState-Input.Update`：`DwarfCorp/GameStates/Play/PlayState-Input.cs:36-384`；右键上下文 `:98-122`；切片热键 `:282-302, 337-358`

## F. 术语 / 枚举速查

- **TaskCategory**（`TaskManagement/Enums.cs:17-46`，位标志）：None=0, Other=1, Dig=2, Chop=4, Harvest=8, Attack=16, Hunt=32, Research=64, BuildBlock=128, BuildObject=256, BuildZone=512, CraftItem=1024, Cook=2048, TillSoil=4096, Gather=8192, Guard=16384, Wrangle=32768, Plant=65536, Brew=131072。
- **TaskPriority**（`Enums.cs:7-15`）：NotSet=-1, Eventually=0, Low=1, Medium=2, High=3, Urgent=4。
- **Feasibility**（`Enums.cs:40-46`）：Feasible / Infeasible / Unknown。
- **DesignationType**（`World/Designations/DesignationType.cs:3-18`）：_None=0, Dig=1, Gather=2, Attack=4, Wrangle=8, Chop=16, Put=32, Plant=64, PlaceObject=128, _All=组合。
- **MoveType**（`Components/AI/MoveType.cs:10-36`）：Walk, Jump, HighJump, Climb, Swim, Fall, Fly, DestroyObject, ClimbWalls, EnterVehicle, RideVehicle, ExitVehicle, RideElevator, Teleport, Dig。
- **LiquidType**（`World/Water/LiquidType.cs`）：None / Water / Lava（2 bit）。
- **TemplateSolidShapes**（`Voxels/ChunkBuilder/TemplateTypes.cs:12-17`）：SoftCube, HardCube, LowerSlab。
- **GameComponent.Flag**（`Components/GameComponent.cs:90-99`）：Visible=1, Active=2, Dead=4, ShouldSerialize=8, RotateBoundingBox=64, DontUpdate=128。
- **Act.Status**（`TaskManagement/Act.cs:22-27`）：Running / Fail / Success。
- **PlanResultCode**（`Tools/Planning/AStarPlanner.cs:130-160` 附近）：Success / NoSolution / Invalid / Cancelled / MaxExpansionsReached 等（以源码枚举为准）。
- **CollisionMode / OrientMode**（`Components/Physics/Physics.cs:48-68`）：All/None/UpDown/Sides；Physics/Fixed/LookAt/RotateY。
- **ModSource**（`AssetManagement/ModMetaData.cs:11-16`）：LocalDirectory, SteamDirectory, SteamSubscribedButNotInstalled。
- **VehicleTypes**（`Components/AI/MoveAction.cs:9-13`）：None, Rail。
- **Relationship**（`Politics.GetCurrentRelationship` 返回）：Hateful / Indifferent / Loving（`Politics.cs:38-49`）。
- **Scheduler 预告/难度**：`Forecast: List<EventEntry{Event, Date}>`、`ActiveEvents`、`CurrentDifficulty/TargetDifficulty/MaxDifficulty`、`DifficultyDecayPerHour`。
- **领域术语**：Chunk（16³ 体素区块）、Slice（区块内 y 层，网格缓存单位）、Overworld（128² 宏观世界）、Instance/Company（玩家公司 = 派系 + 资金）、Zone（玩家划定的房间/区域）、Designation（挖掘/采集/放置等标记）、Stockpile（仓库）、BuildZoneOrder（区域建造订单）、Act/Task（行为/任务）、PlanAct（寻路行为叶子）、Thought（心情修正项）、Status（需求条）、DwarfBux（货币类型）、Embarkment（出征选点）。

## G. 未验证项与待核验清单

1. **运行时行为**：未编译/未运行，所有"实际会发生"的判断来自源码或注释；`WorldManager.Update` 中 `UpdateSystems` 异常被吞的具体后果、后台线程建 GPU 资源的崩溃概率均未实测（标 `[推断]`）。
2. **`TaskManager.Update` 滑动窗口边界**：`Tasks.RemoveAt(j)` 后 `k = Math.Max(k-1,0)` 的索引调整是否正确未用测试验证（代码 `TaskManager.cs:112-136`）。
3. **`ChunkFile.Remap` 对"缺失类型"**：`StoredMap` 中的名字在当前库不存在时保留旧数字 ID，是否可能落到其它类型未验证（`ChunkFile.cs:54-71`）。
4. **`WorldTime.Update` 的 `.Milliseconds`**：确认为 `TimeSpan.Milliseconds`（0–999 分量）；对"每日发薪/夜昼"的影响是代码推断（`WorldTime.cs:71`），未运行复现。
5. **`CreatureAI.Chat` 的三元表达式**：`CurrentTask.HasValue(out var currentTask) ? "Nothing" : currentTask.Name`（`CreatureAI.cs:787`），无任务时是否必然抛异常取决于 `MaybeNull<T>` 解引用语义（未读 `MaybeNull` 源码）。
6. **OVERWORLD 种子与体素种子**：`ChunkGeneratorSettings(MathFunctions.Random.Next(), 0.02f, Overworld)` 只有一个 int 种子参数（`WorldManager-Loading.cs:360`）；同一 Overworld 重新开局是否体素不同为推断。
7. **`VoxelLibrary` ID 的跨平台确定性**：依赖 `Directory.EnumerateFiles` 顺序；不同 OS 文件系统顺序可能不同（`AssetManager.cs:200-205`；`VoxelLibrary.cs:73-76`）——影响 `VoxelType.ID` 与旧存档的 ID 映射，未实机验证。
8. **许多枚举/字段的完整取值**：`PlanResultCode` 全文枚举、`LiquidType` 文件、`Difficulty`、`Race/Species` 字段等仅按名引用，未逐项抄录。
9. **未精读子系统的内部规则**：`Rail/`（轨道组合与矿车）、`Gambling/`、`YarnSpinner/`、`Gui/`、`Entities/` 多数子类、`StatusEffects/`、`Generation/GenerateRuins.cs`、`GenerateSurfaceLife.cs` 等；正文只引用其接口与调用点，不保证细节。
10. **外部依赖版本与可构建性**：`FNA/` 子模块未拉取；FNA 与 XNA 构建差异（`#if XNA_BUILD`）未审；`DwarfCorpFNA.sln` 是否存在未核对——README 提到但仓库 `ls` 未直接看到（根目录只有 `DwarfCorp.sln`）。
11. **`todo.txt`（3.9MB）与 `Todo/`**：未逐条阅读；源码内 TODO 计数（约 207）为 `rg` 字面统计，不等于作者完整待办。
12. **数字/常量**：如 `MapOrigin` 与 `WorldSizeInVoxels` 的换算、`SelectionID` 位域在 Y 仅 7 bit 时对 >127 高的世界是否够用，未验证。

## H. 关键代码片段与逐行解读

以下片段均直接摘自源码（省略原注释与不相关行，行号以原文件为准），用于对照自研实现。

### H.1 切片失效只影响本层与邻块边界（`DwarfCorp/World/Voxels/VoxelHandle.cs:463-492`）

```csharp
private static void InvalidateVoxel(VoxelHandle Voxel)
{
    Voxel._cache_Chunk.InvalidateSlice(Voxel._cache_Local_Y);
    var localCoordinate = Voxel.Coordinate.GetLocalVoxelCoordinate();
    // Invalidate slice cache for neighbor chunks.
    if (localCoordinate.X == 0) {
        InvalidateNeighborSlice(…, new Point3(-1, 0, 0), localCoordinate.Y);
        if (localCoordinate.Z == 0) InvalidateNeighborSlice(…, new Point3(-1, 0, -1), localCoordinate.Y);
        if (localCoordinate.Z == VoxelConstants.ChunkSizeZ - 1) InvalidateNeighborSlice(…, new Point3(-1, 0, 1), localCoordinate.Y);
    }
    if (localCoordinate.X == VoxelConstants.ChunkSizeX - 1) { … +1 方向与对角 … }
    if (localCoordinate.Z == 0) InvalidateNeighborSlice(…, new Point3(0, 0, -1), localCoordinate.Y);
    if (localCoordinate.Z == VoxelConstants.ChunkSizeZ - 1) InvalidateNeighborSlice(…, new Point3(0, 0, 1), localCoordinate.Y);
}
```

解读：一个体素的写入只会让它所在的 y 切片失效；若它位于区块的 X/Z 边界（含四个角），还要让相邻区块同一 y 层的缓存失效——因为邻块在构建该层网格时读取了它的面可见性与顶点光照。函数没有处理 y 边界，因为体素的面剔除与光照缓存按 y 层独立，且跨层读取只发生在顶点光照的 y+1 邻格（由 `GetCacheKey` 处理，但不会因此写回本层缓存）[推断]。迁移到 2D 时，做法等价于"改一格：失效本块 + 若贴边失效 8 邻块"；更进一步可以只失效"脏块"并按帧合并，避免连锁重建。

### H.2 类型变更时的阳光传播与战争迷雾揭示（`DwarfCorp/World/Voxels/VoxelHandle.cs:415-452` 节选）

```csharp
var voxelAbove = VoxelHelpers.GetVoxelAbove(this);
if (voxelAbove.IsValid) InvalidateVoxel(voxelAbove);
InvalidateVoxel(this);
var sunlight = (NewType.ID == 0 || NewType.IsTransparent) ? this.Sunlight : false;
var below = this;
while (true) {
    below = VoxelHelpers.GetVoxelBelow(below);
    if (!below.IsValid) break;
    below.Sunlight = sunlight;
    if (!below.IsEmpty) InvalidateVoxel(below);
    if (!below.IsEmpty && !below.Type.IsTransparent) break;
}
if (blockDestroyed) {
    VoxelHelpers.RadiusReveal(_cache_Chunk.Manager, this, 10);
    IsPlayerBuilt = false;
}
_cache_Chunk.Manager.NotifyChangedVoxel(new VoxelChangeEvent { Type = VoxelChangeEventType.VoxelTypeChanged, … });
```

解读：把"阳光"简化为沿 y 向下传播的布尔量，不做完整的天空光/泛光传播；当新方块的类型为空或透明时继承本格原阳光值继续向下传，遇到不透明方块停止并把其遮断（`sunlight=false` 也继续传给下方直到遇到不透明方块才 break，这一语义保证"在一条竖直通道中间放不透明块，其下全变暗"）。挖空方块时调用 `RadiusReveal(10)` 做半径 10 的探索揭示，并清除 `IsPlayerBuilt`。这段逻辑是"3D 切片可见性与洞穴光照"的最小可用模型，适合作为任何 2D/2.5D 洞穴挖掘游戏的参考：用"列高/最上层遮挡"即可近似实现，不必做真实光照传播。

### H.3 水滴侵蚀的随机游走核心（`DwarfCorp/World/Overworld/OverworldGenerator.cs:398-417`）

```csharp
currentPos = bestPos;                      // 3 次采样取最高处作为起点
const float erosionRate = 0.9f;
Vector2 velocity = Vector2.Zero;
for (int j = 0; j < rainLength; j++) {
    Vector2 g = OverworldImageOperations.GetMinNeighbor(buffer, currentPos);
    float h = OverworldImageOperations.GetHeight(buffer, currentPos);
    if (h < seaLevel || g.LengthSquared() < 1e-12) break;
    OverworldImageOperations.MinBlend(Overworld.Map.Map, currentPos,
        erosionRate * OverworldImageOperations.GetValue(Overworld.Map.Map, currentPos, OverworldField.Erosion), OverworldField.Erosion);
    velocity = 0.1f * g + 0.7f * velocity + 0.2f * MathFunctions.RandVector2Circle();
    currentPos += velocity;
}
```

解读：每场雨先随机采三个点选最高的作为水滴起点（保证侵蚀从高处开始），沿"最低邻居梯度"前进并把速度做惯性平滑，额外 0.2 的随机圆盘扰动防止路径僵直；每步只降低 Erosion 场（随后 `Blur` 并乘进高度），不直接改动 `Height` 采样表。水量、步长、惯性与扰动四个参数就构成一套轻量地貌生成器；对 WorldBox-like 的"大陆/山脉/河流"生成可直接复用，且运行在 128×128 或 256×256 网格上的成本几乎可忽略。

### H.4 任务—行为两层的调用点（`DwarfCorp/Components/AI/CreatureAI.cs:673-693` 节选）

```csharp
public void ChangeTask(Task task)
{
    Blackboard.Erase("NoPath");
    if (CurrentTask.HasValue(out var previousTask))
        previousTask.OnUnAssign(this);
    CurrentTask = task;
    if (CurrentTask.HasValue(out var newTask)) {
        ChangeAct(newTask.CreateScript(Creature));
        if (Tasks.Contains(task)) Tasks.Remove(task);
        else task.OnAssign(this);
    } else ChangeAct(null);
}
```

解读：`Tasks` 是"该生物已认领但尚未执行"的待办清单，`CurrentTask` 是正在执行的任务；一旦开始执行就从 `Tasks` 移走（避免 `PreEmptTasks` 与 `GetEasiestTask` 重复选中），任务完成/失败/被抢占时 `ChangeTask(null)` 或再入 `Tasks`。`Blackboard.Erase("NoPath")` 保证新任务不会读到上一个任务遗留的寻路失败标记。这个十行函数就是两级 AI 的枢纽：任务只提供 `CreateScript`，生物不关心任务内部逻辑；自研时把它做成显式状态机（`CurrentTask` 单一真源、`Assigned` 列表独立）即可避免 DwarfCorp 里"`Tasks` 与 `CurrentTask` 两份清单靠约定同步"的隐患 [归纳]。

## I. 取舍对照：该做什么 / 不该照抄什么（含代价分析）

| 主题 | DwarfCorp 的做法（锚点） | 该学/不该学 | 代价与替代 |
| --- | --- | --- | --- |
| 体素存储 | 16³ SoA + 5 byte 位打包 + 缓存句柄（`VoxelData.cs`；`VoxelHandle.cs:26-72`） | 学结构；把句柄的裸缓存改成"坐标 + 世代校验"或短生命周期 | 句柄跨帧持有需 `[OnDeserialized]` 修复；2D 版可直接 `Tile[x,y]` + 行缓存 |
| 网格重建 | 后台线程直接建/删 GPU primitive（`ChunkManager.cs:178`） | 不学；工作线程只产顶点数组，主线程上传 | 线程安全风险；2D 网格快，分帧主线程即可 |
| 网格器 | 旧 `VoxelListPrimitive` 920 行 + 新 `GeometryBuilder` 并存且默认旧（`Debugger.cs:37`） | 不学双轨；先删旧再上模板化新器 | 双份光照/坡道/过渡逻辑；新器只需扩展模板面与自动图块 |
| AI 分层 | Task 全局分配 + Act 协程树（`TaskManager.cs`；`Act.cs`） | 学；给 Task 显式 ID 与空间索引 | O(N) 扫描与 `Name` 主键；协程树调试可用 `LastTickedChild` 打印当前叶子（`CreatureAI.cs:556-578`） |
| 寻路 | A* + 能力表 + 线程池 + 取消 + 加权（`AStarPlanner.cs`；`PlanService.cs`） | 学接口；大规模改流场/分层 | 仅 2 线程、无路缓存、`Dig/HighJump` 被注释；单位数上千时需重写为多级搜索 |
| 物理 | AABB + 固定子步上限 + 休眠 + SAT MTV + 梯度脱困（`Physics.cs:109-433`） | 学休眠与子步上限；2D 简化为格子/连续混合 | 仍有穿透、真实时间休眠；自研应与游戏时间一致 |
| 心情 | Thought 线性和 + 阈值三档 + 罢工/离职（`DwarfThoughts.cs`；`DwarfAI.cs:458-528`） | 学可解释结构；概率事件改用 dt 或周期 tick | 按帧掷骰、功能分叉；给 Thought 加来源与衰减 |
| 事件 | 难度预算 + 预告 + 冷却 + 时段（`Scheduler.cs`） | 直接学；可拆多通道预算 | 仅 2 条预告、JSON 不可表达新逻辑；可扩展事件脚本 |
| 内容/存档 | JSON 规则库 + 名称重映射 + 覆盖式 mod（`Library/`；`ChunkFile.cs`；`AssetManager.cs:55-62`） | 学名称主键与覆盖顺序；不要 `TypeNameHandling.Auto` | 静态全局不可多实例；反射类型有安全/重命名风险；改显式注册表 |
| 经济 | 公司金库/个人钱包 + 每日发薪 + 欠薪 Thought（`WorldManager-Employees.cs:97-120`） | 学最小闭环；不要忽略时间推进 bug | `WorldTime.Update` 用 `.Milliseconds`；个人钱几乎无出口 |
| 区域/库存 | Zone = 体素集合 + 实体列表；库存逻辑与木箱渲染分离（`Zone.cs`；`Stockpile.cs`） | 学；给标记挂区块索引 | 逐体素扫 Designation、`SpiralVoxels` O(n²)、人工计数易漂移 |
| 渲染 | 切片裁剪 + 幽灵 + SelectionBuffer + 实例化降级（`WorldRenderer.cs`；`FixedInstanceArray.cs`） | 学"一份数据多视图"与 GPU 拾取思路 | 每帧多画一遍世界、全图扫描水位；2D 可省拾取通道 |

## J. 与自研 WorldBox-like 的映射速查（2D 视角）

| WorldBox-like 概念 | DwarfCorp 对应 | 可迁移要点 | 需要新增/改造 |
| --- | --- | --- | --- |
| 地块 Tile（地形/水位/植被/建筑） | 体素 `VoxelHandle` + 位打包 | 位域、SoA 行、脏行缓存、非空计数跳行 | 2D 单层，去掉 y 切片与 3D 光照传播，改用"列高 + 遮罩" |
| 区块 Chunk | 16×16×16 `VoxelChunk` | 区块索引表 + 可视区块集合 + LRU 网格 | 16×16 或 32×32 的 2D 块，网格只主线程分帧建 |
| 生物/单位 Entity | `GameComponent` 树 + `Physics` 根 | 组件组合、延迟增删、帧末消息、包围盒迁移区块桶 | 单位数多：用 ID 数组 + SoA 活跃位，避免每单位对象树与 LINQ |
| 单位行为 | `Task`+`Act`+`Blackboard` | 两层分工、协程挂起、优先级抢占冷却 | 用流场/地块网格替代逐单位 A*；任务按类别分桶 |
| 国家/村庄 AI | `Faction`/`Politics`/`Scheduler`/`Overworld` 文明 | 宏观场 + 派系关系标量 + 难度预算事件导演 | 用世界层直接推演（月/年 tick），不依赖微观单位 |
| 社会/心情 | `Status` + `Thought` + 阶层/现金 | 可读因果链：减益/事件→不满→罢工/叛乱 | 国家层 Thought（税负、战争疲劳、饥荒）→ 事件表 |
| 内容与 Mod | JSON `Library` + mod 覆盖 + 代码 mod | 名称主键、目录覆盖顺序、数据表驱动 | 改为显式类型注册与脚本/数据 mod，禁用反射 `$type` |
| 存档 | 每区块 chunk 文件 + `PlayData` 对象图 | 版本白名单、按名重映射、区块独立文件 | 显式 schema 版本迁移 + 确定性种子 + 校验和 |
| 渲染 | 区块网格 + 实例化 + 切片/选择缓冲 | 实例化分组、屏幕外不建、ID 拾取、自动图块查表 | 2D 精灵批处理/图集/自动图块；每帧绘制顺序固定 |
| 世界生成 | Overworld 场 → 体素 | 宏观场（高程/气候/侵蚀/文明）+ 群系参数表 | 2D 位图/多边形大陆 + 多层叠加；种子驱动全部随机流 |

**总结判断**：DwarfCorp 的架构价值不在其 3D 技术上，而在于它用一个中型团队可维护的 C# 代码，把"体素世界的脏缓存 + 全局任务队列 + 协程行为树 + 可解释心情 + 事件导演 + 数据/Mod 化内容"这几个子系统各自做成了边界清楚、可单独借鉴的样板；它同时留下了多处"为了赶工/历史包袱"的双轨与静态全局痕迹，正是自研项目应当规避的部分。对照使用本报告时，建议先读 `ESSENCE.md` 提炼的 16 条机制，再用 `REPORT.md` §11 的 Must/Should/Nice 清单排期，最后以 §12 的 18 条避坑逐条自查。

## K. 阅读路线与十问速答（中文提要）

第一次接触该仓库的开发者，建议按以下顺序阅读：先看 `DwarfGame.cs` 的 `Update` 与 `GameStateManager.cs`，建立"状态栈驱动每帧"的框架感；接着看 `WorldManager.cs` 的 `Update`，把每帧顺序抄成清单；然后读 `VoxelData.cs`、`VoxelHandle.cs`、`ChunkManager.cs` 三件套，理解体素如何被存储、失效与重建；随后读 `TaskManager.cs`、`DwarfAI.cs`、`CreatureMovement.cs`、`AStarPlanner.cs`，理解"任务—行为—寻路"如何配合；最后读 `Scheduler.cs`、`Library/`、`AssetManager.cs`、`SaveGame.cs`、`ChunkFile.cs`，理解内容驱动、事件与存档。其余如 GUI、铁轨、赌局与对话系统可以按需查阅，不影响对主架构的判断。

十个核心问题的简短答案：其一，入口是 `DwarfGame` 构造与 `LoadContent` 压入主菜单或开场状态，随后状态栈切换到 `PlayState`，每帧由 `DwarfGame.Update` 调 `GameStateManager.Update` 再到 `WorldManager.Update`。其二，一次更新按"任务巡检、事件调度、时间推进、更新系统、区域、派系、组件、区块事件"的固定顺序执行，组件内部先子后己再物理。其三，新增内容以 JSON 为主，新逻辑通过实体工厂、任务/行为子类、更新系统或事件子类注册。其四，一个矮人从需求检查到选中全局任务，再到创建行为树、异步寻路、沿路径移动、修改体素并回写事件，形成闭环。其五，实体以全局 ID 字典存储为组件树，并以所在区块的哈希集做空间索引，销毁通过延迟队列完成。其六，寻路是在体素图上的加权 A*，邻接由三维邻域加能力表生成，空间查询以区块为桶。其七，世界先生成宏观场再生成体素，宏观种子来自世界名哈希，体素层噪声种子来自全局随机数，确定性并不完整。其八，存档保存宏观文件、元数据、运行对象图与逐区块体素数组，以版本白名单与按名重映射维持兼容。其九，体素网格重建、任务线性扫描与全图水更新是主要成本点，作者以切片缓存、可见区块淘汰、滑动窗口与线程池应对，但留下并发与复杂度隐患。其十，最小侵入的扩展点是数据文件、事件子类、更新系统与任务子类，必要时再改实体工厂和界面工具。把这些答案与正文锚点对照，即可在自研项目里选择性地复刻其长处、避开其短处。
