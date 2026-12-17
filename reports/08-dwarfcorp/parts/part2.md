
## 5. 宏观系统

### 5.1 派系、公司与劳动力市场

- `Faction`（`World/Economy/Factions/Faction.cs:12-25`）是运行时派系容器：`ParentFactionName/ParentFaction` 指回 Overworld 的派系描述，`Economy: Company` 管资金，`Minions: List<CreatureAI>` 管成员，`OwnedObjects: List<GameComponent>` 管归属物，另有 `TradeEnvoys`、`WarParties`、`Threats`。文件头注释自承需拆分（"Need to trim and refactor, see if can be split into normal faction / player faction." `Faction.cs:11`）。
- **公司经济**：玩家派系初始资金 300（`WorldManager-Loading.cs:342`）；`Company` 仅 `Funds` + `Information` + `Faction`（`Economy/Company.cs:5-17`）。每日事件 `Time.NewDay += time => PayEmployees()`（`WorldManager-Loading.cs:222` 载入路径、`:369` 新游戏路径）。`PayEmployees`（`World/WorldManager-Employees.cs:97-140`）遍历玩家所有员工：过度资历者获 -10 心情 Thought；清除旧的"已付薪"Thought；累加薪资，若累计 `>= Economy.Funds` 则公告"没钱了"并给欠薪 Thought（`DwarfAI.OnNotPaid`，`DwarfAI.cs:609-622`，欠薪越久 -25×天数）；否则 `AddMoney` 并发薪。`CollectPay` 行为是员工从公司金库取钱的动作（`Economy/Payroll/CollectMoney.cs:38-66`），模拟"公司→员工钱包"的现金流转。
- **招聘/解雇**：`Hire` 按关卡与 `Applicant.Level.Pay*4` 预付 4 小时薪水并把到岗时间压入 `PersistentData.NewArrivals`（`WorldManager-Employees.cs:23-37`），`WorldManager.Update` 每帧检查 `Time.CurrentDate >= ArrivalTime` 后 `HireImmediately` 在 Balloon Port 生成矮人（`:39-78`）；`FireEmployee` 退 4 小时薪水（`:80-85`）。还实现了监管上限：`CalculateSupervisionCap = Σ(管理岗 Intelligence) + 4`，`RequiresSupervision` 职业计数不得超过它（`:87-95`）——这是一种轻量的"组织管理学"规则，而非单纯人口上限。
- **Prestige/等级**：`CreatureStats.XP/LevelIndex` 与 `CreatureClass.Levels[]`（`Name/Pay/XP/BaseStats/ExtraWeapons/HealingPower`，`Components/AI/CreatureClass.cs:9-41`）；升级 `LevelUp` 替换 base stats 并追加武器（`CreatureStats.cs:139-156`）；`DwarfAI.AddXP` 在 `IsOverQualified` 时公告"想升职"（`DwarfAI.cs:551-573`）。

### 5.2 贸易、政治与战争

- **贸易**：`TradeEnvoy : Expedition`（`Economy/Factions/TradeEnvoy.cs:16-34`）带 `TradeMoney`、`TradeGoods`、`WaitForTradeTimer`、`TributeDemanded`，由 `TradeEnvoys` 列表在 `Faction.Update` 中逐帧推进（`Faction.cs:61-63`）；交易 UI 是 `TradeState/TradePanel.cs`（440 行）与 `Balance.cs` 的横条，由 `TradeYarnCommand` 接入 Yarn 对话脚本。
- **政治**：`Politics`（`Economy/Factions/Politics.cs:12-36`）以 `Feeling` 标量 + 最多 8 条 `RecentEvents` 表示关系；`GetCurrentRelationship` 阈值 `<-0.5` Hateful、`<0.5` Indifferent、否则 Loving（`:38-49`）。`Initialize` 对每对派系：同族 +0.5；种族 `NaturalEnemies` 命中则 -10 并置 `IsAtWar=true`；`GoodWill` 低于 -0.8 同样开战（`:58-130`）。`Overworld.Politics` 以按字典序拼接的 `"A & B"` 为键按需创建（`Overworld.cs:57-69`）。`OverworldFaction.GoodWill` 是玩家行为对派系的累计好感（`OverworldGenerator.GenerateFactionColors` 中以 `100*GoodWill` 展示，`OverworldGenerator.cs:96-107`）。
- **战争/使节事件**：`World/Events/` 下 `SpawnWarPartyEvent`、`SpawnTradeEnvoyEvent`、`PlagueEvent`、`SpawnEntityEvent` 均由 JSON 实例化（如 `DwarfCorpContent/World/Events/SendTradeEnvoy.json` 含 `PartyFaction`、`FactionFilter{Hostility,Specification,Claim}`、`TributeDemanded`、`Difficulty=-10`、`AllowedTime=OnlyDayTime`、`CooldownHours=4`——`$type` 字段在 `TypeNameHandling.Auto` 下反序列化为具体 C# 子类）。这是"内容定义事件、代码只提供事件类型骨架"的典型数据驱动。

### 5.3 事件调度器：难度预算模型

`Events.Scheduler`（`World/Events/Scheduler.cs:10-148`）是本项目最值得单独拎出的宏观设计：

- 状态：`CurrentDifficulty=5`、`TargetDifficulty=5`、`MaxDifficulty=30`、`DifficultyDecayPerHour=0.5`、`MaxForecast=2`、`MinSpacingHours=1`、`MaxSpacingHours=4`、`MinimumStartTime=8`、`Forecast: List<EventEntry{Event, Date}>`、`ActiveEvents`。
- 每游戏小时（`Update` 按 `now.Hour` 去重，`:122-147`）：`TargetDifficulty = 0.1*MaxDifficulty + 0.9*TargetDifficulty`（向 3 缓慢收敛）；`CurrentDifficulty = max(Current-0.5, 0)`；到期的 `Forecast[0]` 被 `PopEvent → ActivateEvent`：`CurrentDifficulty += event.Difficulty`（`Difficulty=-10` 的贸易使节实际上**降低**当前难度，为后续更硬的事件腾出预算）并 `Trigger(world)`。
- 补充预告 `AddRandomEvent`（`:82-119`）：用 `ForecastDifficulty(now)` 预测（对未来每项先按小时衰减再累加其 Difficulty，`:49-63`），在"`forecast + event.Difficulty <= TargetDifficulty`"的事件里按 `Likelihood` 加权抽签（最多 100 次重试）；排除与上一条同名；`CombatModifier==0`（和平难度）时只抽 `SpawnOnTranquil`；时间按 `MIN_START + randInt(1,4)` 或"上一条日期 + CooldownHours + randInt(1,4)"，并按 `AllowedTime` 推迟到白天/夜晚。
- 触发条件与产出：事件触发由游戏小时驱动；预告会被显示在控制台 "FORECAST" 面板（`PlayState-Input.cs:415-418`）。这样"怪物袭击/商队"不是纯随机炸弹，而是有上限、有冷却、按难度预算排队。

### 5.4 怪物、气候、语言与外交杂项

- `MonsterSpawner`（`World/MonsterSpawner.cs:11-153`）维护 `SpawnFactions` 与 `SpawnEvent` 队列，`Update` 检查 `World.CanSpawnWithoutExceedingSpeciesLimit` 后经 `SpawnFaction.GenerateRandomSpawn(num, pos)` 在地表下寻体素生成；`Faction.GenerateRandomSpawn` 依 `Race.CreatureTypes` 随机选实体并转移效忠（`Faction.cs:154-180`）。
- 天气 `Weather`（`World/Weather/Weather.cs:11-98`）：`CurrentWind` 是时间函数 `(sin(t*0.001), 0, cos(t*0.0015))` 归一化；`CreateForecast` 依 Overworld 的 `Rainfall` 采样生成未来若干天的 `Storm{Type=Rain/Snow, Intensity, WindSpeed}`；`WorldRenderer` 把 `CurrentWind` 传给着色器做植被摆动（`WorldRenderer.cs:386-388`）。
- 语言/文本：`LanguageGenerator/TextGenerator.cs`（378 行）与 `Language.cs` 用模板原子串随机生成人名、世界名、食物名（如 `_makeMeal` 用 `Templates.food`，`ResourceLibrary.cs:144-152`）；`Dwarf.Stats.FullName = TextGenerator.GenerateRandom("$firstname", " ", "$lastname")`（`Dwarf.cs:43`）。
- 对话：`CreatureAI.Chat`（`CreatureAI.cs:735-813`）把世界、员工、心情"怨言/好事"、性格（由 `RandomSeed` 定）、工资、公司名写入 `Yarn.MemoryVariableStore`，再 `GameStateManager.PushState(new YarnState(...))` 进入 YarnSpinner 脚本对话；这是把"员工状态"映射为对话变量的直接样本。

**本章发现**：
1. 宏观层与微观层的耦合点几乎全部经过 `Overworld` 上暴露的字段/查询：`DefaultTaskPriorities`（任务默认优先级，`TaskManager.AddTask` 读取）、`Natives/ Politics`（难度、事件派系过滤）、`InstanceSettings.Origin`（体素↔Overworld 坐标换算）。这意味着"改变世界规模/难度"只需改 Overworld 与 Library，而无需动 AI 代码。
2. 经济是"现金流"而非"资源换算"：钱只存在于 `Company.Funds` 与 `CreatureStats.Money`，发薪/收钱以 `CreatureAct` 表现（`CollectPay`、`DepositMoney`），资源价值仅在交易与统计中出现（`TrackStats` 的 "Resource Value" `WorldManager.cs:176`）。
3. 事件系统的难度预算与冷却（`Scheduler.cs:12-30, 82-119`）可直接迁移为 WorldBox-like 的"世界事件导演"（Director）。

## 6. 关键数据模型与数据结构

### 6.1 区块与体素（SoA + 值句柄）

**`VoxelData`（`World/Voxels/VoxelData.cs:12-41`）字段表：**

| 字段 | 类型 | 长度/布局 | 语义与位域 |
| --- | --- | --- | --- |
| `Types` | `byte[]` | 4096 | 体素类型 ID（0=空；索引 `Y*256+Z*16+X`，y 最外层/x 最内层） |
| `Grass` | `byte[]` | 4096 | `[1111 0000]` 草型(0–15) + `[0000 1111]` 衰减计数（`VoxelConstants.cs:30-37`） |
| `Decal` | `byte[]` | 4096 | 低 5 位贴花类型（0–31），高 3 位空闲（`:39-44`） |
| `Liquid` | `byte[]` | 4096 | `[11]` 液体类型(None/Water/Lava) + `[6 bit]` 液面 0–8（`:63-67`） |
| `RampsSunlightExploredPlayerBuilt` | `byte[]` | 4096 | 低 5 位坡道(0–31)；bit5 阳光；bit6 已探索；bit7 玩家建造（`:46-61`） |
| `LiquidPresent` | `int[16]` | 每 y 一层 | 该层非空液体格计数（0 则跳过该切片；由 LiquidType setter 维护） |
| `VoxelsPresentInSlice` | `int[16]` | 每 y 一层 | 该层实心体素计数（草更新跳过空层） |
| `SliceCache` | `RawPrimitive[16]` | 每 y 一层 | 该 y 层已构建的网格缓存（锁 `Data.SliceCache` 访问） |

- 选型理由：5×4096=20KB/区块的紧凑字节 SoA，使网格构建按切片扫描时访问模式连续；`VoxelHandle` 缓存 `_cache_Chunk` 引用与 `_cache_Index`，每次属性读写只做一次数组下标（`VoxelHandle.cs:26-72, 163-334`）。[推断] 代价是句柄持有裸指针式缓存：任何把体素句柄跨区块重建保存下来的代码在反序列化后依赖 `[OnDeserialized]` 重新 `UpdateCache`（`:114-118`）。
- `VoxelHandle` 本身字段表：`Coordinate: GlobalVoxelCoordinate`（公共只读，`readonly`，`:79`）；`_cache_Chunk: VoxelChunk`、`_cache_Index: int`、`_cache_Local_Y: int`（`[JsonIgnore]`，`:17-24`）。等值比较只用 `Coordinate`（`:134-158`），`GetHashCode` 用坐标哈希，因此可安全做字典键（如 `DesignationSet` 用独立打包键 `GetVoxelQuickCompare` 以省 GC）。

**`ChunkFile`（`AssetManagement/GameSave/ChunkFile.cs:17-97`）字段表：**

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `ID` / `Origin` | `GlobalChunkCoordinate` / `GlobalVoxelCoordinate` | 区块坐标与原点 |
| `Liquid/Types/GrassType/RampsSunlightExplored/Decals` | `byte[]` | 与 `VoxelData` 五数组一一对应（JSON 中为 base64） |
| `VoxelTypeMap/GrassTypeMap/DecalTypeMap` | `Dictionary<int,string>` | 保存时记录"ID→名字"；加载时 `Remap` 重新映射到当前内容库 ID（`:54-71`） |

版本迁移思路是"**按名字重映射数字 ID**"而非保存 schema 版本：`Remap` 只在 `StoredMap` 与 `NewMap` 同名项 ID 不同时建替换表并线性扫一遍体素数据；存的类型已不存在则保留旧 ID（可能落到别的类型，[推断] 属边界缺陷）。区块体数据本身不含版本号；版本校验只在 `Metadata.Version` 级（`WorldManager-Loading.cs:106-107`）。

### 6.2 组件与任务

**`GameComponent`（`Components/GameComponent.cs:16-200`）字段表：**

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `Name` | `string` | 调试/序列化名 |
| `GlobalID` | `uint` | 全局唯一 ID（`ComponentManager.MaxGlobalID++` 分配，`:188-197`） |
| `ParentID` / `CachedParent` | `uint` / `GameComponent` | 父引用序列化为 ID，惰性解析（`:22-43`） |
| `Flags` | `[Flags] enum Flag : 0` | `Visible=1, Active=2, Dead=4, ShouldSerialize=8, RotateBoundingBox=64, DontUpdate=128` |
| `Tags` | `List<string>` | 字符串标签（"Dwarf"、"Teleporter"、"Train"、"Research" 等） |
| `SerializableChildren` / `Children` | `List<uint>` / `List<GameComponent>` | 前者仅序列化期使用（`:47-72`） |
| `World` / `Manager` | `WorldManager` / `ComponentManager` | `[JsonIgnore]`，反序列化由 `StreamingContext` 注入 |

- `ComponentManager` 的 `Dictionary<uint, GameComponent>` 在 `Update` 中只遍历"相机周围 128 格包围盒内与区块 `RootEntities` 相交的根实体"（`ComponentManager.cs:253-265`），因此组件树的更新成本与相机附近的实体数相关，与全图实体数无关。移动/跨区块时通过 `WorldManager.AddGameObject/RemoveGameObject` 把实体登记进所覆盖区块的 `HashSet`（`World/WorldManager-OctTree.cs:11-82`）。

**`Task`（`TaskManagement/Task.cs:9-55`）字段表：**

| 字段 | 类型 | 默认/语义 |
| --- | --- | --- |
| `Category` | `TaskCategory`（位标志，`Enums.cs:17-46`） | Dig/Chop/Harvest/Attack/BuildBlock/BuildZone/CraftItem/TillSoil/Gather/Wrangle/Plant/Research/Guard/Brew… |
| `Priority` | `TaskPriority` | NotSet=-1, Eventually=0, Low=1, Medium=2, High=3, Urgent=4 |
| `MaxAssignable` | `int` | 默认 1；如 `KillVoxelTask` 为 3 |
| `AssignedCreatures` | `List<CreatureAI>` | 已分配者；`CleanupInactiveWorkers` 清死/非激活 |
| `Name` | `string` | **兼任身份键**（`Equals/GetHashCode` 基于 Name，`:26-30`；`AddTask` 弃同名） |
| `BoredomIncrease` / `EnergyDecrease` | `float`（每秒） | 执行时对无聊/精力的修正 |
| `AutoRetry` / `ReassignOnDeath` / `WasCancelled` | `bool` | 失败重试策略、主人死亡后是否回队列（`CreatureAI.Cleanup`，`:715-726`） |
| `FailureRecord` / `Hidden` / `Tag` | `FailureRecord` 等 | 失败原因记录、UI 隐藏 |

**`Act`（`TaskManagement/Act.cs:20-70`）**：`Status{Running,Fail,Success}`、`Children: List<Act>`、`IsInitialized`、`[JsonIgnore] Enumerator: IEnumerator<Status>`、`LastTickedChild`、`IsCanceled`。所有叶子/组合节点通过 C# 迭代器实现 `Run()`，`Tick()` 等价于一次 `MoveNext`。`Blackboard`（`TaskManagement/Blackboard.cs`）为键值字典，用于 `PlanAct` 写 `"Path"`/`"NoPath"`、`GoToEntityAct` 写目标句柄等，使同一行为树节点可以参数化复用。

### 6.3 容器与内存布局小结

| 数据 | 容器 | 原因/代价 |
| --- | --- | --- |
| 全图区块 | 平坦数组 `VoxelChunk[]`，`(Y*dimX + Z)*dimX + X` | O(1) 下标、缓存友好；`VoxelHandle` 可内联索引（`ChunkManager-Data.cs:21-26, 60-65`） |
| 实体 | `Dictionary<uint, GameComponent>`（组件管理器）+ 每区块两个 `HashSet<GameComponent>` | 按 ID 查 + 按空间查；`HashSet` 去重但对象指针开销大 |
| 任务/设计 | `List<Task>` 线性扫；`Dictionary<ulong, List<VoxelDesignation>>` | 实现简单；O(N) 扫描靠每帧 2048 窗口与优先级过滤缓解 |
| 寻路 open/closed | `PriorityQueue<MoveState>` + `HashSet<MoveState>` + `Dictionary<MoveState, …>` | 标准 A*；每请求新建，委托给线程池 |
| 实例化渲染 | 每类型 `FixedInstanceArray`（`List<InstanceData>` + 排序缓冲） | 按距离排序、每 1–2 秒重排（`sortTimer`） |
| 内容库 | 各 `Library` 静态 `Dictionary<string, T>` + `List<T>`（按 ID 排序） | 以名称为主键；`VoxelType.ID` 在加载时按 JSON 目录顺序重编（`VoxelLibrary.cs:74-110`） |

## 7. 架构范式与解耦机制

- **主导范式是"OOP + 组件组合树 + 协程行为树 + 数据驱动 + 少量服务化线程池"，不是 ECS**：[归纳] 没有系统—组件注册表，只有 `UpdateSystems`（`EngineModule`）这种粗粒度模块钩子；组件之间通过 `Parent.EnumerateAll().OfType<T>()` 查找而非组件位掩码。好处是每个实体（树、门、灯、矮人、怪物）可以有不同的组件组合与 `CreateScript` 任务脚本；代价是每帧每实体一次树遍历查找、对象引用环与序列化图复杂（`FileUtils.GetStandardSerializer` 用 `PreserveReferencesHandling.Objects` + `ReferenceLoopHandling.Serialize`，`FileUtils-SaveJson.cs:47-69`）。
- **解耦机制 1：`WorldManager` 是 pure hub**。所有子系统字段挂在一个 partial 类上（`WorldManager.cs:21-74`、`-Zones.cs`、`-Resources.cs`、`-OctTree.cs`、`-Employees.cs`、`-Saving.cs`、`-Loading.cs`）。没有接口隔离，则单测困难；但 `partial` 分文件使"每块子系统一个文件"可读性尚可。[推断] 迁移时应保留"World 作为服务定位器"的便利，用接口或系统列表替代静态字段。
- **解耦机制 2：任务/行为与领域逻辑分离**。`Task`/`Act` 只调用 `Library`、`World`、`Creature` 的公开属性；具体"如何挖"在 `KillVoxelAct`，"如何换工作"在 `TaskManager`；`CreatureAI.PreEmptTasks` 只关心 `Priority` 与 `IsFeasible`。新任务只需要新建一个 `Task` 子类并在 `CreateScript` 里拼行为树。
- **解耦机制 3：数据驱动的 `Library` 静态分部类**。Voxel/Biome/Resource/Class/Race/Species/Craft/Zone/Designation/Event/Difficulty/Equipment 各自一个 `.cs`，在首次 `Initialize*()` 时 `FileUtils.LoadJsonListFromDirectory<T>(路径, null, 取名函数)`（如 `VoxelLibrary.cs:73-76`、`ResourceLibrary.cs:20-32`）。内容 JSON 的目录与 C# 类型字段一一对应（如 `Miner.json` 的 `Actions` 位标志字符串经 `StringEnumConverter` 解析）。
- **解耦机制 4：属性/特性驱动的扩展点**。`AssetManager.EnumerateModHooks(AttributeType, ReturnType, ArgumentTypes)`（`AssetManager.cs:136-151`）扫描所有已加载程序集（主程序 + mod）的静态方法并按特性 + 签名匹配，被用于 `[EntityFactory]`（`EntityFactory.cs:35-46`）、`[UpdateSystemFactory]`（`WorldManager-Loading.cs:163-164`）、`[ContextCommand]`（`PlayState.cs:87-88`）；`[MetaResourceFactory("Ale")]` 则在 `ResourceLibrary.cs:70-113` 用反射注册到 `MetaResourceFactories` 字典，处理烹饪/酿酒的派生资源。
- **事件/消息**：`GameComponent.ReceiveMessageLater` 在帧末递归分发（`ComponentManager.cs:176-186, 280-290`）；体素变化事件 `VoxelChangeEvent` 由 `ChunkManager.NotifyChangedVoxel` 排队（`ChunkManager.cs:73-81`）；`WorldTime` 的 `Dawn/NewNight/NewDay` 是普通 C# event（`WorldTime.cs:21-28`）。没有通用全局事件总线。
- **服务化**：`Service<TReq, TRes>`（`Tools/ServiceArchitecture/Service.cs`）给出请求队列 + 工作线程 + 订阅者清理的通用模板，`PlanService` 是唯一主要实现（`PlanService.cs:73-109`）。

## 8. 性能优化、并发与 GPU

- **分块与脏切片缓存**：区块 16³；网格按 y 切片缓存在 `VoxelData.SliceCache[16]`，`VoxelHandle.InvalidateVoxel` 只失效对应 y 层及相邻区块的边界切片（`VoxelHandle.cs:463-507`）；`VoxelListPrimitive.InitializeFromChunk` 对缓存命中的切片直接复用 `RawPrimitive` 并 `RawPrimitive.Concat`（`VoxelListPrimitive.cs:192-236`）。这使"挖一格只重建 1 层"。
- **只重建可见区块 + LRU 淘汰**：`ChunkRenderer.Update` 每帧用视锥求交 `GetChunksIntersecting` 维护 `RenderList`，新可见区块 `InvalidateChunk`，不可见区块置 `Visible=false`、`RenderCycleWhenLastVisible` 记录最近可见周期（`ChunkRenderer.cs:87-132`）；重建线程跳过 `!chunk.Visible`，`liveChunks` 超过 `MaxLiveChunks=10` 时按最久可见排序丢弃最早者的 GPU primitive（`ChunkManager.cs:177-192`）。这是"几何缓存受内存上限约束"的显式 LOD 变体。
- **增量/延迟处理**：`ComponentManager.Update` 的 `AddRemove()` 与 `ReceiveMessage()` 延迟到帧末（`ComponentManager.cs:276-308`）；`ChunkManager.UpdateChunks` 每 0.1 游戏秒处理一个区块的草（`ChunkUpdate.cs:14-27`）；`TaskManager.Update` 每帧 2048 条的滑动窗口（`TaskManager.cs:109-136`）。
- **休眠**：`Physics.AllowPhysicsSleep=true`，`Velocity.LengthSquared()<0.05` 持续 5 真实秒则 `IsSleeping=true`（`Physics.cs:97, 130-155`）；`ComponentManager` 中注释掉了 4 个实体变换更新线程（`ComponentManager.cs:83-90`），改为主线程单次 `ProcessTransformChange`。
- **实例化渲染**：`InstanceRenderer` 以字符串类型名索引 `InstanceGroup`；`FixedInstanceArray` 在 `HardwareInstancingSupported` 时用 `DynamicVertexBuffer` + `InstancedVertex.VertexDeclaration` + `DrawInstancedPrimitives`（`FixedInstanceArray.cs:204-214, 255-303`），不支持则回退为逐实例 `effect.World = instance.Transform; DrawIndexedPrimitives`（`:216-244`）；实例按距离排序并定时重排（`:150-170`）。`TiledInstanceGroup` 用 1024 槽位缓冲（`InstanceQueueSize=1024`，`TiledInstanceGroup.cs:22`）与纹理图集合并多图，给草叶/微粒等"大量小四边形"用。
- **动态光上限**：`WorldRenderer.FillClosestLights` 每帧把所有 `DynamicLight` 按与相机距离排序，只取最近 15 盏写进 `LightPositions[16]`，其余置零（`WorldRenderer.cs:237-267`）；`Shader.CurrentNumLights` 限制循环次数。
- **并发风险（实测于代码）**：`RebuildVoxelsThread` 调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)` 与 `Primitive.Dispose()`（`ChunkManager.cs:178-190`；`VoxelChunk.cs:105-127`），`AutoScaleThread` 同时遍历所有区块读写液体数据；两者与主线程 `ChunkRenderer.Render → chunk.Render` 共享 `PrimitiveMutex`，而水线程与主线程之间只有 `SliceCache` 的 `lock`（`VoxelChunk.cs:35-39`）——没有全局世界锁。[推断] 这在 XNA/DirectX9 下能跑是因为多数 GPU 资源创建恰好被延迟/序列化，但在并发渲染环境下属于高度脆弱点，不建议照搬到现代引擎。
- **没有 SIMD/Job System/GPU 模拟**；多线程仅用于：区块网格重建、水更新、草更新、路径规划、世界生成与存档 I/O（见 §2.3 表）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档流程与格式

- 触发：手动存档（`PlayState-GUI.cs:280`）与自动存档（`PlayState-Input.cs:380-383`，`AutoSaveTimeMinutes=20`）；均调用 `WorldManager.Save`，暂停世界并压入 `WaitState`，在独立线程执行 `SaveThreadRoutine`（`WorldManager-Saving.cs:14-63`）。
- 落盘目录：`<游戏目录>/Saves` 默认由 `DwarfGame.GetSaveDirectory()` 给出（`DwarfGame.cs:128-134`），实际路径为 `Worlds/<Overworld.Name>/<originX-originY>/`（`Overworld.GetInstancePath`，`Overworld.cs:25-28`；`WorldManager-Saving.cs:33-41`）。每次存档写入：
  1. `NewOverworldFile`（Overworld 宏观数据，可能含 PNG 纹理）；
  2. `Metadata.json`（`MetaData`：版本、时间、`RendererSettings`、相机、玩家公司等，`WorldManager-Loading.cs:93-103`）；
  3. `World.json`（`PlayData`：`Components: ComponentSaveData{SaveableComponents, RootComponent}`、`Tasks`、`PersistentData`、`Camera`、`Stats`、`Factions`、`ConversationMemory`、`TutorialSaveData`，`WorldManager-Loading.cs:179-235`）；
  4. `Chunks/X_Y_Z.chunk`（每个区块一个 JSON，含 5 个 byte 数组和 3 张 ID→名映射表，`SaveGame.cs:26-32`；`ChunkFile.cs:17-52`）；
  5. `screenshot.png`（128×128 缩略图，渲染线程在 `WorldRenderer.Screenshots` 消费，`WorldManager-Saving.cs:44-51`）。
- 序列化器（`AssetManagement/FileUtils-SaveJson.cs:13-70`）：Newtonsoft.Json，`TypeNameHandling.Auto`、`TypeNameAssemblyFormat=Simple`、`PreserveReferencesHandling.Objects`、`ReferenceLoopHandling.Serialize`、`ConstructorHandling.AllowNonPublicDefaultConstructor`、`Formatting.Indented`；`StandardConverters` 包含 `BoxConverter/Vector3Converter/MatrixConverter/TextureContentConverter/RectangleConverter/MoneyConverter/ColorConverter/StringEnumConverter/Rail.CompassConnectionConverter/NewAnimationFrameConverter`。`TypeNameSerializationBinder` 把 `$type` 的程序集名映射为 `AssetManager.GetSourceModOfType(type).IdentifierString`，加载时 `GetTypeFromMod(typeName, assemblyName)` 在对应 mod 程序集里解析（`:25-45`），因此 **mod 自定义的组件/任务类型可以被原样写进存档并在重新加载时实例化**（前提是同一个 mod 已启用）。
- 版本控制：`Program.Version` 与 `Program.CompatibleVersions` 白名单校验存档元数据（`WorldManager-Loading.cs:106-107`；`SaveGame.GetLatestSaveFile` 也用它过滤 `:148-160`）；没有自动迁移代码。[推断] 实际兼容性靠"新增字段保持默认值 + 删字段被 Newtonsoft 忽略 + ChunkFile 按名字重映射 ID"来维持。
- 非确定性：没有固定随机种子快照/回放；`MathFunctions.Random` 为全局 `Random`，`ChunkUpdate`/`WaterManager` 的随机由多线程各自取用，且 `Dictionary`/`HashSet` 遍历顺序影响 `TaskManager.GetBestTask` 的同分裁决。因此**不是确定性模拟**，不能做回放或锁步多人。

### 9.2 数据驱动内容库

- 全部内容位于 `DwarfCorpContent/World/` 子目录：`Biomes/`、`Classes/`、`DecalTypes/`、`Designations/`、`Difficulties/`、`Diseases/`、`Events/`、`GrassTypes/`、`Races/`、`ResourceItems/`、`Rooms/`、`Species/`、`Voxels/`（424 个 JSON）及 `DwarfCorpContent/Entities/` 下 100+ 动画 JSON。
- 加载器 `FileUtils.LoadJsonFromAbsolutePath<T>` / `LoadJsonListFromDirectory<T>` / `LoadJsonListFromMultipleSources<T>`（`AssetManagement/FileUtils-LoadJson.cs:10-85`）将目录内所有文件反序列化为 `List<T>` 并以 `Name` 去重。`AssetManager.EnumerateAllFiles` 按 `DirectorySearchList` 顺序枚举（`AssetManager.cs:207-218`），而 `DirectorySearchList` 中已启用 mod 在前、`BaseContent` 在最后（`AssetManager.cs:55-62`）；`LoadJsonListFromDirectory` 采用"重复名不加入"（`FileUtils-LoadJson.cs:62-84`），故**同名 mod 条目优先，覆盖基础内容**（`FileUtils-LoadJson.cs:44-60` 的 `LoadJsonListFromMultipleSources` 注释亦明言 "should be overriden by the mod"）。纹理/模型路径解析同样按 mod 顺序 `ResolveContentPath` 查找（`AssetManager.cs:160-179`）。
- `Library` 采用"惰性初始化 + 一次性静态字典"：各 `InitializeXxx()` 由 `if (XxxInitialized) return;` 守卫（如 `ResourceLibrary.cs:15-32`，`VoxelLibrary.cs:68-111`）；`VoxelLibrary` 在初始化时**按目录枚举顺序重编 VoxelType.ID**（`_empty=0`、`_designation=1`、其余从 2 递增），并校验总数 `<= 256`（`VoxelLibrary.cs:79-108`）。`VoxelType` 字段覆盖图形 UV 瓦片、过渡纹理、资源释放、血量、生成概率、`SpawnClusters`、坡度、`BuildRequirements`、音效资源等（`World/Voxels/VoxelType.cs:22-68`）。
- 资源派生（MetaResource）：`ResourceLibrary` 的 `[MetaResourceFactory("Ale"/"Meal"/"GemTrinket"/"Trinket"/"Bread"/"Normal")]` 静态方法按配方类别把原料合成新 `Resource`（价格/名字/图形/品质带），如 `_makeTrinket` 由原料价值 × 3 × 品质系数（品质 = `(Dexterity+Intelligence)/15 * Rand(0.5,1.75)`，分 7 档命名，`ResourceLibrary.cs:157-197`）。这是"数据定义原子物品 + 少量代码工厂定义组合规则"的折中。

### 9.3 Mod 机制

- 发现：`AssetManager.DiscoverMods` 合并两类来源——Steam 订阅（`SteamUGC.GetItemInstallInfo`）与本地 `GameSettings.LocalModDirectory="Mods"` 下的每个含 `meta.json` 的目录（`AssetManager-ModDiscovery.cs:19-76`；`GameSettings.cs:204-205`）。`ModMetaData` 字段：`Name/Description/PreviewURL/Tags/ChangeNote/SteamID/NeedsUpdateFromSteam/Source/Directory`，`IdentifierString` 对本地 mod 返回 `"/"+Directory`、Steam mod 返回 SteamID 字符串（`ModMetaData.cs:16-50`）。
- 代码 mod：`AssetManager.Initialize` 对每个启用 mod 目录顶层的 `.cs` 文件调用 `ModCompiler.CompileCode(csFiles)`（`AssetManager.cs:71-82`）；编译器用 `CodeDomProvider.CreateProvider("CSharp")`、`GenerateInMemory=true`，引用 `mscorlib/System/System.Core/System.Data.Linq/DwarfCorp.exe/Newtonsoft.Json` 及 XNA 程序集，失败时打印编译错误并返回 null（`ModCompiler.cs:13-70`）。可运行示例 `ManaLampMod/`（`meta.json` + `ManaLamp.cs` + JSON 内容）。
- mod 能做什么：新增/覆盖 JSON 内容（世界规则、物品、房间、事件）；用 `[EntityFactory]` 注册新实体；用 `[UpdateSystemFactory]` 插入每帧系统；`[ContextCommand]` 增加右键命令；其自定义类型可随存档序列化（Binder 机制见 §9.1）。没有脚本沙箱：mod 代码以完整 .NET 权限在游戏进程内运行——单机离线场景可接受，但加载不可信 mod 等于执行任意代码。
- 兼容性约定：官方没有任何稳定 API 文档；README 也说明内容资产不可再分发；mod 元数据与 `$type` 绑定的程序集标识使"禁用一个曾用于存档的 mod"会导致反序列化类型解析回退 `Type.GetType`（`AssetManager.cs:106-121`），[推断] 无法加载其类型。

## 10. 表现层与交互/网络

### 10.1 渲染管线与模拟的耦合

- 渲染与模拟的边界：渲染只读 `World`/`ComponentManager`/`ChunkManager` 状态；`ComponentRenderer.Render` 只调用每个 `GameComponent.Render`（`Components/Systems/ComponentRenderer.cs:41-69`）；`WorldRenderer.Update` 每帧做相机、天空时间、动态光收集与 `ChunkRenderer.Update`（`WorldRenderer.cs:144-157`）。
- **固定顺序管线**（`WorldRenderer.Render`，`WorldRenderer.cs:283-490`）：
  1. 用 `Camera.GetDrawFrustum()` 从区块索引枚举可见组件（`:290-292`）；
  2. 计算 `lastWaterHeight`（遍历所有区块找最高含水 y，注释自嘲 "Seriously, every single frame??" `:306-313`）；
  3. `WaterRenderer.DrawReflectionMap`（反射相机矩阵 `GetReflectedCameraMatrix`，`:175-187, 322-324`）；
  4. **SelectionBuffer 通道**：把地形网格、组件、实例化物体用 ID 颜色画到离屏 RT，供鼠标点选查询（`:327-364`；`Graphics/SelectionBuffer.cs`；`ComponentManager.FindRootBodiesInsideScreenRectangle` 读取，`ComponentManager.cs:155-174`）；
  5. 主通道：`GraphicsDevice.Clear(FogColor)` → 天空盒 → `Draw3DThings`（地形区块）→ `Drawer3D.Render`（设计标记框）→ `ComponentRenderer.Render` → `InstanceRenderer.Flush(Normal)` → `WaterRenderer.DrawWater` → `ParticleManager.Render`（`:377-434`）；
  6. 后处理：Bloom（`BloomComponent`，预设 `BloomSettings.PresetSettings[5]`）与 FXAA（`:436-457`）；
  7. 2D 覆盖层：2D 绘图、`IndicatorManager.Render`（飘字/血条等）（`:468-486`）；最后 GUI（`PlayState-Render.cs:46-67`，含小地图 `MinimapRenderer`）。
- **切片视图（2.5D 化 3D）**：用 `MaxViewingLevel`（可逐层升降，`PlayState-Input.cs:337-358`）生成一个裁剪平面 `slicePlane`：`DefaultShader.ClipPlane` + `ClippingEnabled` 把高于该层的世界裁掉，同时 `GhostClippingEnabled` 给上方地形"幽灵半透明"效果（`WorldRenderer.cs:336-345, 389-408`）。这是该项目把 3D 体素世界"读"成 DF 式 2D 切片的关键技巧：同一个世界，玩家平移镜头就可看不同深度。
- **体素网格生成（生产路径）**：`VoxelChunk.Rebuild` 判断 `Debugger.Switches.UseNewVoxelGeoGen`（默认 `false`，`Debugger.cs:37`）→ 走旧 `VoxelListPrimitive.InitializeFromChunk`（920 行，`VoxelListPrimitive.cs`）而不是新的 `GeometryBuilder.CreateFromChunk`（`VoxelChunk.cs:105-127`）。旧路径逐体素按 `BoxPrimitive`（每面 UV 取自地形图集）构建，带 `BuildDesignationGeometry`、坡道角点更新 `UpdateCornerRamps/UpdateNeighborEdgeRamps`、草边缘（fringe）与过渡纹理 `ComputeTransitionTexture`（`VoxelListPrimitive.cs:183-360`）；新路径则是"模板实体（`TemplateSolidShapes SoftCube/HardCube/LowerSlab`）+ 面剔除 `FaceCullType` + `VertexLighting` 缓存 + 切片缓存"的通用网格器（`Voxels/ChunkBuilder/GeometryBuilder.cs:19-143, 235-298`）。两套并存是半成品重构的直接证据。
- **批处理**：地形=每区块一个 `GeometricPrimitive`（逐区块 draw call，带 `PrimitiveMutex`）；实体=组件各自 `Render`（`LayeredCharacterSprite` 等）；大量重复小物件（植被/石英/粒子）走实例化（§8）；GUI 用 `TextureAtlas` 合并图集 + 自研 `Gui.TileSheet`。

### 10.2 表现层特点：分层精灵与程序化外观

- 矮人的外观不是建模，而是 `Components/Graphics/LayeredSprites/` 的分层 2D 精灵（`DwarfBuilder`、`DwarfLayerLibrary`、`DwarfLayerStack`）：`Dwarf.CreateCosmeticChildren` 中 `DwarfSprites.DwarfBuilder.CreateDwarfCharacterSprite(manager, Stats)`（`Dwarf.cs:144`），按职业/装备/调色板叠加 `layer-types.json`、`palettes.json`、`dwarf-animations.json` 等环境定义（`DwarfCorpContent/Entities/Dwarf/Layers/`）。`LayeredSimpleSprite`/`LayeredCharacterSprite` 做逐层绘制与动画切换；`Creature.CurrentCharacterMode` setter 根据动画是否存在选择对应动画名（`Creature.cs:102-118`）。[推断] 这样做是因为 3D 低模与骨骼动画成本高，而 2D 分层能表达"装备变化即外观变化"。
- **UI**：自研 `DwarfCorp/Gui/`（`Root`/`Widget`/`TileSheet`/`TextureAtlas`/`AutoGridPanel` 等，`DwarfGame.cs:220-243` 初始化 Gum 输入与 `ConsoleGui`），`PlayState-GUI.cs` 1676 行负责主界面、工具条、员工面板、小地图、调试控制台（`ConsoleGui` 可切换显示 `FORECAST` 难度预告，`PlayState-Input.cs:409-418`）。
- **选择与工具**：`VoxelSelector`（体素框选/拖拽，`Player/VoxelSelector.cs`）与 `BodySelector`（基于 `SelectionBuffer` 读取鼠标下 ID），由 `PlayState` 绑定到 `CurrentTool`；工具集在 `Player/Tools/`、`Player/Crafting/`、`World/Rail/`（铁轨工具）、`Play/GodMenu.cs`（上帝菜单）。
- **网络**：完全不适用——单机游戏，无多人同步、无回滚/确定性网络；唯一的"远程"交互是 Steam 创意工坊 mod 订阅（`AssetManager-ModDiscovery.cs:21-33`）。存档只用于本地继续游戏与自动备份。
