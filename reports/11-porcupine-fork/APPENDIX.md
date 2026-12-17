# 11-porcupine-fork 附录（APPENDIX）

> 本附录与 `REPORT.md` 配套；锚点均相对 `repos/11-porcupine-fork/`，行号以 2026-12-17 本地快照为准。标注 [推断] 的为基于代码的推理。

## A. 核心数据结构字段表

### A.1 `Tile`（`Assets/Scripts/Models/Buildable/Tile.cs:29-127`）

| 字段 | 类型 | 语义 | 内存布局/容器选型及原因 |
|---|---|---|---|
| `type` | `TileType` | 地形类型原型（empty/floor/ladder） | 私有字段，只能经 `SetTileType(newType, doRoomFloodFill=true)` 修改，以保证触发 `RoomManager.DoRoomFloodFill`（`Tile.cs:140-169`） |
| `ReservedAsWorkSpotBy` | `HashSet<Furniture>` | 占用此格为工作点的家具集合 | 多家具可能在工作点附近重叠（`ReservedAsWorkSpotBy.Add/Remove`，`World.cs:257-294`）；`IsReservedWorkSpot()` 用于禁建（`Tile.cs:646-649`） |
| `Inventory` | `Inventory` | 地格上的单个料堆 | 单堆引用；`PlaceInventory` 合并同类型到 `MaxStackSize`，异类报错（`Tile.cs:253-291`） |
| `Room` | `Room` | 所属房间（`OutsideRoom` 为默认） | `World.FillTilesArray` 初始化时赋 `RoomManager.OutsideRoom`（`World.cs:522`） |
| `Characters` | `List<Character>` | 当前站/走过此格的角色 | `Character.CurrTile` setter 先 `Remove(this)` 旧格再 `Add` 新格（`Character.cs:195-207`） |
| `Furniture` | `Furniture` | 占据此格的家具（多格家具在每个覆盖格都指向同一实例） | `PlaceFurniture` 按 `Width×Height` 批量赋值（`Tile.cs:195-219`） |
| `Utilities` | `Dictionary<string, Utility>` | 此格公用设施，键=设施类型字符串 | 允许一格多种公用设施（电+水同格），`PlaceUtility` 用 `Utilities.Add(Type)`（`Tile.cs:235-251`） |
| `PathfindingCost` | `float` | A* 进入代价（只读，由 `UpdatePathfindingCost` 重算） | 乘加公式见 §C.1；`Path_TileGraph` 以 `>0` 判可走（`Path_TileGraph.cs:88`） |
| `PendingBuildJobs` | `HashSet<Job>` | 此格上尚未完成的建造任务 | 源码注释自认 `terrible way`（`Tile.cs:92-94`）；由 `BuildModeController` 手动加、`job.OnJobStopped` 匿名 lambda 手动删（`BuildModeController.cs:245-263`） |
| `MovementModifier` | `float` | 移动修正乘子（默认 1） | 与 `TileType.BaseMovementCost`、`Furniture.MovementCost` 相乘（`Tile.cs:106-114`） |
| `WalkCount` | `int` | 被踩次数（清洁机制预留） | `OnEnter()` 自增并发 `TileChanged`；`OnTileClean()` 归零（`Tile.cs:550-560`） |
| `CanSee` | `bool` | 玩家/任务可见性 | 初始 false；`DetermineVisibility` BFS 置 true；不入存档（见 §G） |
| `ForceTileUpdate` | `bool` | 强制贴图更新标志 | 设置类型与读档时置 true，`ReportTileChanged` 后清零（`Tile.cs:118, 145, 585, 760`） |
| `X/Y/Z` | `int` | 网格坐标（只读，`MoveTile` 仅在 `ResizeWorld` 用） | `Vector3` 属性返回 `new Vector3(X,Y,Z)`（`Tile.cs:120-126`） |

- 构造器初始集合：`Characters=new List`、`Utilities=new Dictionary`、`ReservedAsWorkSpotBy=new HashSet`、`PendingBuildJobs=new HashSet`、`MovementModifier=1`、`UpdatePathfindingCost()`（`Tile.cs:38-50`）。`Unit` 选型总结：坐标用稠密 `Tile[,,]`（O(1) 访问），每格小集合按需为 O(1) 增删（`HashSet`）或按类型键（`Dictionary`）；存在每格 4 个空容器 × 5 万格的内存开销（[推断] 约 2–4MB 级）。

### A.2 `Furniture`（`Assets/Scripts/Models/Buildable/Furniture.cs:27-417`）

| 字段/属性 | 类型 | 语义 | 备注/选型 |
|---|---|---|---|
| `Type` | `string` | 原型键（JSON 键名），也作默认贴图名与本地化键前缀（`furn_<Type>`） | 私有 set；`ReadJsonPrototype` 设置（`:675-702`） |
| `Tile` | `Tile` | 基格（左下角） | 私有 set；`PlaceInstance` 赋（`:436`） |
| `Width`/`Height`/`CanRotate`/`Rotation` | `int/int/bool/float` | 尺寸/可旋转/当前旋转 | `SetRotation` 在 90/270 度时交换宽高（`:1219-1229`） |
| `MovementCost` | `float` | 移动代价乘子，0=不可通行 | 乘入 `Tile.MovementCost` |
| `PathfindingWeight`/`PathfindingModifier` | `float` | 寻路权重/修正 | 乘/加进 `Tile.PathfindingCost`；默认 1/0（`:78-79`） |
| `EnclosesRoom` | `bool` | 是否隔断房间/大气 | 决定 `DoRoomFloodFill` 触发（`:89-93`）与 `IsExit()`（`:603-611`） |
| `LinksToNeighbours` | `string` | 邻接贴图模式（wall/stockpile/astro_wall/空） | `FurnitureSpriteController.GetSpriteForFurniture` 据此拼 8 向后缀（`:75-109`） |
| `DragType` | `string` | 建造拖拽模式（single/path/area） | `BuildModeController.IsObjectDraggable` 使用（`BuildModeController.cs:73-90`） |
| `typeTags` | `HashSet<string>` | 能力标签集（Wall/Door/Door+Pressure Door/Storage/Workstation/Generator/LandingPad/Non-deconstructible/DoesntNeedFloor/OutdoorOnly/Temperature/Non-buildable…） | `HasTypeTag`；与 `CanReplaceFurniture` 的 `Overlaps` 决定可替换（`:1260-1309`） |
| `tileTypeBuildPermissions` | `HashSet<string>` | 允许建在非 Floor 瓦片类型上的白名单 | 由 JSON `TileTypeBuildPermissions` 读（`:711`） |
| `canReplaceFurniture` | `List<string>` | 可替换的家具类型标签 | JSON `CanReplaceFurniture`（`:706-709`） |
| `Parameters` | `Parameter` | 运行时参数树（全字符串） | 组件/Lua/存档共用；`Clone` 深拷贝（`:110`） |
| `components` | `HashSet<BuildableComponent>` | 行为组件集合（Power/Fluid/Gas/Workshop/Visuals） | 克隆时逐个 `Clone()`（`:114-118`）；`HasComponents` 逻辑错误（`:385-391`） |
| `orderActions` | `Dictionary<string, OrderAction>` | 订单动作表（键=Build/Deconstruct/Uninstall/Mine/ChangeTileType） | JSON 反序列化（`:712`）；`GetOrderAction<T>()` 按 `typeof(T).Name` 取（`:1125-1136`） |
| `Jobs` | `BuildableJobs` | 挂载任务列表 + 工作/输入/输出偏移 | `Clone` 经 copy 构造器（`:111`，`BuildableJobs.cs:43-52`） |
| `EventActions` | `EventActions` | 事件名→Lua/C# 函数名列表 | `EventActions.ReadJson`（`:717`）；`Trigger`（`Models/Events/EventAction.cs:103-110`） |
| `Animations` | `FurnitureAnimation` | 状态动画（帧序列、Delay、Loops、ValueBased） | 可空；`FixedFrequencyUpdate` 末尾 `Animations.Update(dt)`（`:559-562`） |
| `health` | `HealthSystem` | 生命值（可选，-1 表示无敌） | `Clone` 浅拷贝（`:108`）；`Health` getter 懒建 `HealthSystem(-1f,true,false,false,false)`（`:405-416`） |
| `IsOperating` | `bool` | 当前是否可运行（组件 `CanFunction` 聚合） | setter 触发 `IsOperatingChanged` 事件（`:241-258`） |
| `Requirements` | `BuildableComponent.Requirements`（Flags） | 缺失需求位标志（Power/Production/Gas/Fluid） | `FixedFrequencyUpdate` 聚合 `component.Needs`（`:510-530`） |
| `prevUpdatePowerOn` | `bool` | 上次是否通电（用于 `OnPowerOff` 触发一次） | `FixedFrequencyUpdate` 维护（`:534-547`） |
| `isEnterableAction` | `string` | `IsEnterable` Lua 函数名（门用） | `IsEnterable()` 调 `FunctionsManager.Furniture.Call`（`:618-627`） |
| `getProgressInfoNameAction` | `string` | 进度文本 Lua 函数名 | `GetProgressInfo()`（`:1038-1049`） |
| `DefaultSpriteName/SpriteName/OverlaySpriteName` | `string` | 菜单默认图/当前贴图/覆盖贴图 | `Visuals` 组件在 `FurnitureChanged` 更新（`Visuals.cs:123-130`） |
| `IsBeingDestroyed` | `bool` | 是否已进入拆除任务 | 防止重复安排拆除（`:900-905`） |
| `Tint`、`VerticalDoor`、`LocalizationName`、`LocalizationDescription` | `Color/bool/string/string` | 渲染色/门朝向/本地化 | `VerticalDoor` 由 `FurnitureSpriteController` 检查南北墙决定（`:130-143`） |

### A.3 `Job` / `RequestedItem`（`Assets/Scripts/Models/Job/Job.cs:28-56,170-255`；`RequestedItem.cs:43-82`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `tile` | `Tile` | 任务目标格（needs 任务可为 `CurrTile` 或 `null`） |
| `buildablePrototype` | `IBuildable` | 建造任务的成品原型（`Furniture`/`Utility` clone，含旋转与参数） |
| `buildable` | `IBuildable` | 拥有此任务的家具（`furniture.Jobs.Add` 时设置，Lua 回调中 `job.buildable`） |
| `canTakeFromStockpile` | `bool` | 是否可从 Storage 标签格取料（stockpile 任务设 false） |
| `adjacent` | `bool` | 目标为“邻格”即可（如建墙/公用设施时站在旁边工作） |
| `acceptsAny` | `bool` | 任一交付物品满足即算齐料（stockpile 用） |
| `jobTimeRequired` / `JobTime` | `float` | 总工时 / 剩余工时（重复任务完成后 `+= jobTimeRequired`） |
| `jobRepeats` | `bool` | 重复任务（矿机采矿等） |
| `jobWorkedLua` / `jobCompletedLua` | `List<string>` | 每次工作/完成触发的 Lua 函数名（拷贝构造器把前者误抄给后者，`:156`） |
| `charsCantReach` | `List<Character>` | 已确认无法到达此任务的角色（`CanCharacterReach` 过滤） |
| `RequestedItems` | `Dictionary<string, RequestedItem>` | 需求材料表（Type→min/max） |
| `DeliveredItems` | `Dictionary<string, Inventory>` | 已送达材料（按类型堆） |
| `Priority` | `JobPriority{High=0,Medium=1,Low=2}` | 数值小者优先 |
| `Category` | `JobCategory` | 职业类别原型（`need/construct/workshop/mining/hauling`） |
| `OrderName` | `string` | 创建此任务的订单动作名（预留去重） |
| `IsNeed`/`Critical`/`IsActive`/`IsBeingWorked`/`IsRepeating` | `bool` | need 任务不因放弃而回队；critical 用于紧急需求；活动/被领取/重复 |
| `JobTileType` | `TileType` | 换瓦片任务的类型（`ChangeTileType` 用） |
| `Type` | `string` | 任务类型名（也是 Lua 回调注册键、库存/家具原型键或本地化键） |
| `Description` | `string` | 本地化键/文本（如 `job_build_<type>_desc`） |
| 事件 | `OnJobCompleted/OnJobStopped/OnJobWorked` | 完成/停止（取消或非重复任务结束）/每次工作 |
| `RequestedItem.Type/MinAmountRequested/MaxAmountRequested` | `string/int/int` | 最小需求与最大补满量 |

### A.4 `Character` / `Inventory` / `Room` / `AtmosphereComponent`（摘要）

| 类型 | 字段 | 类型/语义 |
|---|---|---|
| `Character`（`Character.cs:45-173`） | `ID` | `readonly int`，静态自增（不存档/不恢复） |
| | `currTile` | `Tile`；setter 维护 `Tile.Characters` 与 `TileOffset=0` |
| | `speed`/`baseSpeed` | `float`/`5f` tiles/s；由 Dexterity 计算（`speed = baseSpeed + 0.3*baseSpeed*(Dex-10)/10`，`:572-578`） |
| | `state`/`globalStates`/`stateQueue` | 当前 `State` / 全局状态列表（`NeedState`）/ 排队状态（`Queue<State>`） |
| | `Needs` | `Need[]`（按 `PrototypeManager.Need.Values` 克隆） |
| | `Stats` | `Dictionary<string, Stat>`（6 维，随机 1–20） |
| | `Priorities` | `Dictionary<JobCategory, CharacterJobPriority>`（默认全 High） |
| | `Inventory` | 携带堆（单槽）；`Path`（行走路径 `List<Tile>`）；`TileOffset`（插值渲染）；`IsWalking/CharFacing` |
| | `Health` | 懒建 `HealthSystem`（默认 `(-1f,true,false,false,false)` 无敌） |
| | `OnCharacterChanged` | 每帧 `EveryFrameUpdate` 末触发（渲染更新） |
| `Inventory`（`Inventory.cs:24-160`） | `Type/StackSize/MaxStackSize/BasePrice/Category` | 物品原型属性；`StackSize` setter 发 `StackSizeChanged` |
| | `Tile/Locked/claims` | 所在格 / 是否被锁（工坊输入槽）/ 预留列表 `List<InventoryClaim{character,amount,time}>`（来源 `Inventory.cs:143` 以下） |
| | `AvailableInventory` | `stackSize - Σ(未过期 claims.amount)`，`ClaimDuration=120` 秒 |
| `Room`（`Room.cs:19-63`） | `tiles/boundaryTiles` | `HashSet<Tile>`（内部格/边界格缓存） |
| | `Atmosphere` | `AtmosphereComponent`（`gasses` 字典 + `TotalGas` + `ThermalEnergy`/`internalTemperature`） |
| | `RoomBehaviors` | `Dictionary<string, RoomBehavior>`（键=Type，如 `roombehavior_airlock`[注]） |
| | `ID` | `RoomManager.GetRoomID(this)=rooms.IndexOf(this)`（O(R)，易变） |
| `AtmosphereComponent`（`AtmosphereComponent.cs:24-70`） | `gasses` / `TotalGas` / `internalThermalEnergy` / `internalTemperature` | 字符串→浮点字典 / 总量 / 热容（气量×K） / 派生 `TemperatureValue`（K） |
| `TemperatureDiffusion`（`TemperatureDiffusion.cs:18-20`） | `diffusion` / `sinksAndSources` / `world` | `float[R,R]` 扩散系数矩阵 / 热源家具集合 / 世界引用 |
| `UtilityGrid`（`UtilityGrid.cs:19-57`） | `connections` / `IsOperating` / `Efficiency` / `UtilityType` / `SubType` | `HashSet<IPluggable>` / 供能是否足够 / 0..1 效率 / 网络类型（Power/Fluid）与子类型（water 等） |
| `ScheduledEvent`（`ScheduledEvent.cs:140-191`） | `OnFire` / `Name` / `EventType` / `LuaFunctionName` / `RepeatsLeft` / `Cooldown` / `TimeToWait` / `RepeatsForever` / `IsSaveable` | 私有委托事件 / 名称（=Type） / CSharp 或 Lua / Lua 函数名 / 剩余次数 / 周期 / 距下次触发 / 无限重复 / 可存档 |
| `Parameter`（`Parameter.cs:18-24`） | `name` / `value` / `contents` | 名 / 字符串值 / 子参数 `Dictionary<string, Parameter>` |
| `EventActions`（`Models/Events/EventAction.cs:24`） | `actionsList` | `Dictionary<string, List<string>>`（事件名→Lua/C# 函数名列表） |

[注] `RoomBehavior.json` 原型键是 `airlock`（Type=airlock），而 `DesignateRoomBehavior` 以 `objInstance.Type` 为字典键写入（`Room.cs:224`），但 `Furniture.lua:80` 与 `RoomBehavior.lua:22` 用 `HasRoomBehavior("roombehavior_airlock")`——**键不匹配**：`HasRoomBehavior` 查 `RoomBehaviors.ContainsKey("roombehavior_airlock")` 永远为 false，气闸 `IsEnterable_AirlockDoor` 的 `HasRoomBehavior` 分支失效，压力锁门行为退化为普通压差检查路径[推断，基于 `Room.cs:272-275`、`RoomBehavior.json:3`、`Furniture.lua:80` 三处代码线索]。这是可验证的“原型键与 Lua 字面量不同步”问题，应写入 §12 列表注意。

## B. 关键常量与参数表

| 常量/参数 | 值 | 位置 | 含义 |
|---|---|---|---|
| `FramesInSlowUpdateCycle` | 10 | `TimeManager.cs:19` | 慢更新轮转桶数/帧数 |
| `GameTickPerSecond` | 5 | `TimeManager.cs:21` | 固定频率（`GameTickDelay=0.2` s 游戏秒） |
| `RealTimeToWorldTimeFactor` | 90 | `TimeManager.cs:23` | 1 游戏秒 = 90 世界秒 |
| `possibleTimeScales` | 0.1, 0.5, 1, 2, 4, 8 | `TimeManager.cs:30` | 6 档速度，默认位置 2（1x） |
| `WorldTime.DaysPerQuarter` | 15 | `WorldTime.cs:18` | 一季 15 天 |
| `WorldTime.StartingYear` | 2999 | `WorldTime.cs:19` | 纪元年份 |
| `DaysPerQuarter`/4 季/年 | 60 天/年 | `WorldTime.cs:18-25` | 年=4 季 |
| 默认世界尺寸 | 100×100×5 | `SceneController.cs:47` | 未指定大小时 |
| 起始模板世界 | 18×15×1 | `WorldGen/DefaultStartArea.sav:2-4` | `default.json` 的 StartArea |
| `AsteroidSize` / `AsteroidDensity` / `ResourceChance` | 10 / 0.5 / 0.15 | `WorldGen/default.json:5-7` | 小行星体积/数量密度/资源概率 |
| 资源权重 | iron 30 / copper 20 / ice 15 / uranium 35 | `default.json:13,19,25,31` | 加权抽矿 |
| `GrowAsteroid` 深度范围 | `size±5` | `WorldGenerator.cs:144-145` | 小行星半径上下限 |
| `PlaceAsteroidChunk` `NeededNeighbors` | 3 | `WorldGenerator.cs:166` | 成为小行星墙体所需同簇邻居数 |
| `numAsteroids` 随机系数 | 0.6–1.4 | `WorldGenerator.cs:62` | 数量抖动 |
| 初始货币 | Quill Corp Bucks 150；Inter-Galactic Credits 0 | `default.json` `Wallet` | 起始余额 |
| `Tile.MovementModifier` 默认 | 1 | `Tile.cs:45` | 默认移动修正 |
| `Tile.PathfindingCost` 公式 | `Fw*Fm*Tw*Tm + Fmod + Tmod`（无家具时 `Tw*Tm + Tmod`） | `Tile.cs:720-730` | — |
| `Tiles.json` `BaseMovementCost` | empty 1.0 / floor 1.0 / ladder 1.5 | `Tiles.json` | 瓦片基础移动代价；`ladder` `PathfindingWeight=1.0` |
| `Furniture.json` `steel_wall` | MovementCost 0, Health 1000, EnclosesRoom, DragType path | `Furniture.json:3-41` | 墙样板 |
| `Furniture.json` `door` | MovementCost 1.0, PathfindingModifier 1.5, Health 500, EnclosesRoom, IsEnterableAction `IsEnterable_Door`, openness 0/is_opening 0/thermal_diffusivity 0.2 | `Furniture.json:42-129` | 门样板 |
| `Furniture.json` `airlock_door` | MovementCost 1.0, PathfindingModifier 3.0, Health 1.0, CanReplaceFurniture Wall/Door, Tags Door+Pressure Door | `Furniture.json:130-226` | 气闸门 |
| `oxygen_generator` | 2×2, Power Requires 1.0 (varying), Fluid Requires 1.0 water, Gas Provides O2 0.032 MaxLimit 0.2 / N2 0.128 MaxLimit 0.8, Efficiency FromParameter pow_efficiency | `Furniture.json:267-363` | 产氧机 |
| `fission_reactor` | 2×2, Workshop 60 s 消耗 1 power_cell, Power Provides 5.0 (varying, RunConditions workshop_is_running IsTrue; HaulConditions pow_out_needed IsTrue), RunConditions pow_out_needed IsTrue | `Furniture.json:426-526` | 核裂变堆 |
| `water_generator` | 2×1, Workshop 60 s 输入 1 ice (HasHopper), Fluid Provides 5.0 water, RunConditions cur_processed_inv IsGreaterThanZero | `Furniture.json:527-620` | 制水机 |
| `water_tank` | 1×1, Fluid Provides Rate 10 Capacity 50 Thresholds 5, Requires 5.0 | `Furniture.json:621-686` | 储水罐 |
| `heater` | Power Requires 4.0; Parameters base_heating 50, pressure_threshold 0.5; OnInstall/OnUninstall Lua | `Furniture.json:884-930` | 加热器 |
| `rtg` | Power Provides 2.0; Parameters base_heating 500, pressure_threshold 0.2; OnInstall/OnUninstall Lua | `Furniture.json:1463-1516` | 同位素电池热源 |
| `air_pump` | MovementCost 0, EnclosesRoom, gas_throughput 1, source_pressure_limit 0, target_pressure_limit 1, flow_direction_up 1, active true | `Furniture.json:1151-1216` | 气泵 |
| `astro_wall` | Tags Wall/Non-buildable/Non-deconstructible/DoesntNeedFloor, Health 1.0, OrderActions Mine (OreMine_CreateMiningJob), Parameters ore_type None | `Furniture.json:1517-1551` | 小行星矿壁 |
| `stockpile` | Tags Storage, LinksToNeighbours stockpile, DragType area, OnUpdate `Stockpile_UpdateAction` | `Furniture.json:227-266` | 储物区 |
| `Need.json` `oxygen` | GrowthRate 0.3, Damage 20, HighToLow true, RestoreNeedAmount 100, RestoreNeedFurn oxygen_generator, RestoreNeedTime 10, OnUpdate `OnUpdate_Oxygen` | `Need.json:3-18` | 氧气需求 |
| `Need.json` `sleep` | GrowthRate 0.15, RestoreNeedFurn simple_bed, RestoreNeedTime 30 | `Need.json:19-25` | 睡眠需求 |
| `Need.Update` 阈值 | 100→OnEmptyNeed；>90→OnSevereNeed；>75→OnCriticalNeed；>50→OnModerateNeed | `Need.cs:112-143` | 需求严重度事件 |
| `ClaimDuration` | 120 s（`GameTime`） | `Inventory.cs:24` | 预留过期 |
| `Claim` 过期判定 | `(GameTime - claim.time) < 120` | `Inventory.cs:116,143` | — |
| `JobTime` 负值 | <0 时 Enqueue 立即 `DoWork(0)` | `JobManager.cs:59-65` | 即时完成 |
| `Character.baseSpeed` | 5 tiles/s | `Character.cs:55` | 速度基准 |
| 速度公式 | `speed = baseSpeed + 0.3*baseSpeed*(Dex-10)/10` | `Character.cs:577` | Dexterity 10 为基准 ±30% |
| 生命公式 | `50 + Constitution*5` | `Character.cs:580` | — |
| 属性随机范围 | `Random.Range(1, 20)` | `Character.cs:562` | 1–19 |
| `IdleState` 随机等待 | 0.2–2.0 s | `IdleState.cs:27` | 空闲移动间隔 |
| `MoveState` 插值 | `distThisFrame = speed / nextTile.MovementCost * dt` | `MoveState.cs:47` | 移动速度受目标格代价影响 |
| `FurnitureSpriteController.IndicatorOffset/Scale` | 0.25f / 0.5f | `FurnitureSpriteController.cs:17-18` | 状态图标偏移/缩放 |
| `OverlayMap.transparency/updateInterval/sizeX/sizeY/colorMapWidth` | 0.8 / 5 s / 10（运行时 SetSize(100,100)）/ 10 / 20 | `OverlayMap.cs:29-45, 364` | 覆盖层参数 |
| `OverlayMap` 默认 `ColorMap` 尺寸 | 256，alpha 128 | `OverlayMap.cs:146-149` | — |
| `PowerNetwork/FluidNetwork.secondsToTick` | 1.0 s | `PowerNetwork.cs:18`；`FluidNetwork.cs:18` | 电网 tick 周期 |
| `TemperatureDiffusion` 扩散系数（内部/外部房间） | 边角 0.25/0.01；正邻 0.5/0.02 | `TemperatureDiffusion.cs:127-137` | 乘 `thermal_diffusivity`（墙 0.1，门 0.2） |
| 温度能量传递公式 | `E = diffusion[i,j]·ΔT·sqrt(P1)·sqrt(P2)·dt`（仅 ΔT>0） | `TemperatureDiffusion.cs:180-186` | — |
| 热源效率 | `efficiency = clamp01(roomPressure / pressure_threshold)`；`heat = base_heating * efficiency * dt` | `TemperatureDiffusion.cs:199-204` | 压力不足则效率降 |
| `RoomManager` 气体均衡 | `targetPressure=(G1+G2)/(N1+N2)`；`gasNeeded=(P_high-target)*N_high`；`move=min(maxGasToMove, gasNeeded)` | `AtmosphereUtils.cs:30-34` | `Tile.EqualiseGas` 传入 `leakFactor` |
| 门漏气 | `Tile.EqualiseGas(dt*10.0*(openness+0.1))` | `Furniture.lua:124-126` | 门缝基础 0.1 泄漏 |
| 气闸门漏气 | `dt*10.0*openness` | `Furniture.lua:128-130` | — |
| 气闸泵方向阈值 | `target_pressure_limit 3`（PumpOut）/ `0`（PumpIn）/ 压差容差 `0.005`（Lua `tolerance`） | `RoomBehavior.lua:39-40,54`；`Furniture.lua:58` | — |
| 泵 `os.clock()` 冷却 | 2 s | `RoomBehavior.lua:35,50` | 左右泵切换节流 |
| `QuestController.checkDelayInSeconds` | 5 s | `QuestController.cs:20` | 任务轮询间隔 |
| `AutosaveManager` 默认间隔/最大文件 | 10 分钟 / 5 份 | `SettingsKeyHolder.cs:75-88` | `SettingsTemplate.json` 同 |
| `HeadlineGenerator` 间隔 | 50–100 s | `HeadlineGenerator.cs:16-17` | — |
| `TradeController` 评估间隔 | 5 分钟 | `TradeController.cs:36` | `TimeSpan.FromMinutes(5).TotalSeconds` |
| `GameEvent` `NewCrewMember` | MaxRepeats 3；Lua 计时 30 s | `GameEvents.json`；`GameEvent.lua:11` | — |
| `InventoryManager` `PlaceInventoryAround` 默认半径 | 3 | `InventoryManager.cs:117` | 交易用 6 |
| `Waste/需求`氧气 Lua 阈值 | O2 气压 < 0.15；速率 0.3*(1 - pressure*5) | `Need.lua:9-13` | — |
| `Workshop` 输入搬运任务工时 | 0.4 s | `Workshop.cs:476` | `HaulConditions` 创建的 haul job |
| `MiningDroneStation` 挖掘任务工时 | 1 s；产出 2 个矿 | `Furniture.lua:280, 294` | — |
| `CloningPod` 任务工时 | 10 s | `Furniture.lua:390` | — |
| `DevConsole.AutoclearThreshold` | 18000 行 | `DevConsole.cs:36` | 日志清理阈值 |
| `OverlayMap.updateInterval` | 5 s | `OverlayMap.cs:34` | — |
| `Weather/World` 无 | — | — | 无天气、无农业、无战斗 |

## C. 核心算法伪代码/公式

### C.1 瓦片寻路代价（`Tile.UpdatePathfindingCost`，`Assets/Scripts/Models/Buildable/Tile.cs:710-731`）

```
function UpdatePathfindingCost():
    if Type.BaseMovementCost == 0 or Type.PathfindingWeight == 0
       or (Furniture != null and (Furniture.MovementCost == 0 or Furniture.PathfindingWeight == 0)):
        newCost = 0                                  # 本意：不可通行
    if Furniture != null:                            # ← 缺陷：无 else，无条件覆盖上面的 0
        newCost = Furniture.PathfindingWeight * Furniture.MovementCost
                  * Type.PathfindingWeight * Type.BaseMovementCost
                  + Furniture.PathfindingModifier + Type.PathfindingModifier
    else:
        newCost = Type.PathfindingWeight * Type.BaseMovementCost + Type.PathfindingModifier
    PathfindingCost = newCost
```

- A* 边权：`edge.cost = neighbours[i].PathfindingCost`（`Path_TileGraph.cs:92`）；扩展时 `g += neighbor.PathfindingCost * dist(cur, nbr)`，`dist`：正交/垂直 1，对角 1.41421356237（`Path_AStar.cs:212-240`）。
- 寻路图的边生成条件：`neighbour != null && neighbour.PathfindingCost > 0 && !t.IsClippingCorner(neighbour)`（`Path_TileGraph.cs:88`）。

### C.2 房间洪水填充与气体重分配（`RoomManager.DoRoomFloodFill/ActualFloodFill`，`Assets/Scripts/Models/Area/RoomManager.cs:213-423,490-590`）

```
procedure DoRoomFloodFill(sourceTile, splitting, floodFillingOnTileChange):
    oldRoom = sourceTile.Room
    if floodFillingOnTileChange:                       # 瓦片类型变化路径
        if splitting:                                  # 变为非 Empty：可能是新地板/墙
            sizeOfOldRoom = oldRoom.TileCount
            Remove(oldRoom)
            newRoom1 = ActualFloodFill(sourceTile, oldRoom, sizeOfOldRoom)
            if newRoom1: Split(oldRoom, newRoom1)
            down = sourceTile.Down()                   # Z+1（上层/下层依约定）
            if down != null and down.Room != null:
                newRoom2 = ActualFloodFill(down, oldRoom, sizeOfOldRoom)
                ...
            if not oldRoom.IsOutsideRoom(): Remove(oldRoom)
            oldRoom.UnassignTile(sourceTile)
        else:                                          # 变为 Empty：可能贯通房间
            ...
            if sourceTileDown.Room.IsOutsideRoom(): sourceTile.Room.ReturnTilesToOutsideRoom()
            else: newRoom = ActualFloodFill(...); Joined(oldRooms..., newRoom)
    else if oldRoom != null and splitting:             # 放家具（EnclosesRoom）
        foreach t in sourceTile.GetNeighbours():       # 4 邻
            if t != null and t.Room != null:
                newRoom = ActualFloodFill(t, oldRoom, sizeOfOldRoom)
                if newRoom: Split(oldRoom, newRoom)
        sourceTile.Room = null; oldRoom.UnassignTile(sourceTile)
        ...
    else if oldRoom == null and splitting == false:    # 拆家具打开房间
        foreach t in sourceTile.GetNeighbours():
            if t.Room != null and not t.Room.IsOutsideRoom():
                oldRooms.Add(t.Room); Remove(t.Room)
        newRoom = ActualFloodFill(sourceTile, null, 0)
        Joined(oldRooms..., newRoom)

function ActualFloodFill(sourceTile, oldRoom, sizeOfOldRoom) -> Room | null:
    if sourceTile == null or sourceTile.Room != oldRoom: return null
    if sourceTile.Furniture != null and sourceTile.Furniture.EnclosesRoom: return null
    newRoom = new Room(); queue = [sourceTile]; connectedToSpace = false
    while queue not empty:
        cur = queue.dequeue()
        if cur.Room != newRoom:
            if cur.Room != null and cur.Room not in listOfOldRooms:
                listOfOldRooms.add(cur.Room)
                MovePercentageOfAtmosphere(cur.Room.Atmosphere, newRoom.Atmosphere, 1.0)  # 先全部暂存到新房间
            newRoom.AssignTile(cur)
            for nb in cur.GetNeighbours(diag=false, vert=true):     # 4 邻 + 上下
                if nb == null or nb.HasClearLineToBottom():          # 空瓦片或通到地图底 → 连太空
                    connectedToSpace = true
                else if nb.Room != newRoom and (nb.Furniture == null or not nb.Furniture.EnclosesRoom):
                    queue.enqueue(nb)
    if connectedToSpace:
        newRoom.ReturnTilesToOutsideRoom(); return null
    if oldRoom != null:
        ratio = oldRoom.IsOutsideRoom() ? 0 : newRoom.TileCount / (sizeOfOldRoom - 1)
        MovePercentageOfAtmosphere(oldRoom.Atmosphere, newRoom.Atmosphere, ratio)  # 再按面积比例把旧房气体分给新房
    Add(newRoom); return newRoom
```

- 说明：`ActualFloodFill` 先把旧房间大气 100% 迁入新房（`:535`），再把旧房剩余大气的 `ratio` 移入新房（`:583`）；`MovePercentageOfAtmosphere` 调 `source.MoveGasTo(dest, ratio*source.TotalGas)`（`AtmosphereUtils.cs:37-45`），`MoveGasTo` 按当前气体比例拆分并同步热能（`AtmosphereComponent.cs:231-267`）。`ratio = newRoom.TileCount/(sizeOfOldRoom-1)` 中的 `-1` 是为被家具占据的那 1 格避免气体丢失（`:579-581` 注释）。

### C.3 温度扩散更新（`TemperatureDiffusion.UpdateTemperature`，`Assets/Scripts/Models/Area/TemperatureDiffusion.cs:154-205`）

```
procedure UpdateTemperature(dt):
    if diffusion == null or RoomManager.Count != diffusion.Length:   # ← 缺陷：Length=R*R，几乎恒真
        RebuildMap()                                                  # 遍历每个房间边界格 → AddDiffusions（8邻+上下映射）
    for f in sinksAndSources:
        if f.Tile.Room.IsOutsideRoom(): continue
        P = f.Tile.Room.GetGasPressure()                              # TotalGas / TileCount
        efficiency = clamp01(P / f.Parameters["pressure_threshold"])
        f.Tile.Room.Atmosphere.ChangeEnergy(f.Parameters["base_heating"] * efficiency * dt)
    for i in 0..R-1:
        r1 = RoomManager[i]
        for j in 0..R-1:
            if diffusion[i,j] == 0: continue
            r2 = RoomManager[j]
            dT = r1.TempK - r2.TempK
            if dT > 0:
                E = diffusion[i,j] * dT * sqrt(r1.GetGasPressure()) * sqrt(r2.GetGasPressure()) * dt
                r1.Atmosphere.ChangeEnergy(-E)
                r2.Atmosphere.ChangeEnergy(+E)
```

- `AddDiffusions(tile)`：对边界格（其 4 邻中有 `EnclosesRoom` 家具的内部格）取 `GetNeighbours(true,false,true)` 的 10 元数组（0=N,1=E,2=S,3=W,4=NE,5=SE,6=SW,7=NW,8=上,9=下），按硬编码映射 `source=neighbours[0]`（即 N 邻），`left/middle/right` 对 4 个方向分别取对角与垂直邻，若两侧在不同房间则 `diffusion[r1.ID,r2.ID] += (对面为外部 ? 0.01/0.02 : 0.25/0.5) * tile.Furniture.Parameters["thermal_diffusivity"]`（`:109-140`）。

### C.4 电网 `UtilityGrid.Tick`（`Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162-261`）

```
procedure Tick():
    producersStable = Σ OutputRate  for c in connections where c.IsProducer && c.AllRequirementsFulfilled
    consumersVarying = Σ InputRate   for c where c.IsConsumer && c.AllRequirementsFulfilled && c.InputCanVary
    consumersStable  = Σ InputRate   for c where c.IsConsumer && c.AllRequirementsFulfilled && !c.InputCanVary
    level = producersStable - consumersVarying - consumersStable
    if producersStable > 0 && level == 0:
        IsOperating = true; return                    # 提前返回：跳过储能与效率
    if level < 0:
        for c in connections where c.OutputCanVary: c.OutputIsNeeded = true
    else:
        tmp = level
        for c in connections where c.IsProducer && c.OutputCanVary && c.OutputIsNeeded && c.AllRequirementsFulfilled:
            tmp -= c.OutputRate
            if tmp >= 0: c.OutputIsNeeded = false
    if level > 0: FillStorage(ref level)             # 逐个储能充：min(InputRate, 剩余容量, level)
    else: EmptyStorage(ref level)                    # 逐个储能放：min(OutputRate, StoredAmount, |level|)
    Efficiency = 1
    if level < 0 && consumersVarying > 0:
        withoutVary = level + consumersVarying
        if withoutVary > 0: Efficiency = clamp(withoutVary / consumersVarying, 0, 1); level = 0
        else: Efficiency = 0
    IsOperating = (level >= 0) && (Efficiency == 1)
```

- `PowerConnection.CanFunction()`（`PowerConnection.cs:245-269`）：消费者且 `InputCanVary` → `GetEfficiency(this)>0`；否则 `HasPower(this)`；`IsRunning=canFunction`；`IsConnected=PowerNetwork.IsConnected(this)`；`canFunction |= isConnected`。`FixedFrequencyUpdate` 对可变耗电者写入 `Efficiency = GetEfficiency(this)`。
- `PowerConnection.StoredAmount` setter：`curIndex = (int)((CapacityThresholds-1) * (value/Capacity))` 写回 `pow_accumulator_index` 供累积器贴图帧选择（`PowerConnection.cs:122-140`）。

### C.5 任务选择 `JobManager.GetJob`（`Assets/Scripts/Models/Job/JobManager.cs:76-155`）

```
function GetJob(character) -> Job | null:
    if jobQueue empty: return null
    for charPriority in [Urgent, High, Medium, Low]:           # 角色类别优先级档
        jobTypes = character.CategoriesOfPriority(charPriority)
        for category in allCategories:
            if category not in jobTypes: continue
            bestJobPriority = Low
            for job in jobQueue[category]:                     # 第一遍：找最高任务优先级 + 顺带触发挂起
                if !job.IsActive || job.IsBeingWorked || !job.CanCharacterReach(character): continue
                if job.CanJobRun(character.CurrTile.GetNearestRoom(), changeState=true) != Active:
                    raise JobModified(job); continue
                bestJobPriority = min(bestJobPriority, job.Priority)   # 枚举 High=0 更小更优先
            bestJob = null; bestPathTime = int.MaxValue
            for job in jobQueue[category]:                     # 第二遍：同优先级里找路径时间最短
                if !job.IsActive || job.IsBeingWorked || job.Priority != bestJobPriority: continue
                t = Pathfinder.FindMinPathTime(character.CurrTile, job.tile, job.adjacent, bestPathTime)
                if t < bestPathTime: bestJob = job; bestPathTime = t
            if bestJob != null: raise JobModified(bestJob); return bestJob
    return null
```

### C.6 小行星生成（`WorldGenerator.Generate/GrowAsteroid/PlaceAsteroidChunk`，`Assets/Scripts/Models/Area/WorldGenerator.cs:46-199`）

```
procedure Generate(w,h,d,world,seed):
    asteroidFloorType = Empty
    ReadWorldData(world)                     # 读 WorldGen/<GeneratorFile>：Asteroid 参数、StartArea(.sav 直接 ReadJson)、Wallet
    world.ResizeWorld(w,h,d)                 # 只可扩大；按 offset 搬迁旧 tiles
    UnityEngine.Random.InitState(seed)
    sumWeights = Σ Resource.WeightedChance
    if SceneController.GenerateAsteroids:
        avgVol = (4/3)π * min(size,H) * min(size,W) * min(size,D)
        n = int(world.Volume / avgVol * AsteroidDensity) * Random.Range(0.6, 1.4)
        seeds = GeneratePoints(n, world)     # 期望最远点采样；实现有 i/k 笔误 → 退化随机
        for s in seeds: GrowAsteroid(s, world)

procedure GrowAsteroid(tile, depth=0):
    if tile == null: return
    currentAsteroid.add(tile)
    for nb in tile.GetNeighbours(diag=false, vert=true):
        if depth < size+5 && nb not in currentAsteroid && nb.Furniture == null
           && Random.value < (size-5)/depth:          # depth=0 → Infinity（恒真）
            GrowAsteroid(nb, depth+1)

procedure PlaceAsteroidChunk(tile, world):
    if tile.Type != Empty: return
    if count(tile.GetNeighbours(diag=true, vert=true) ∩ currentAsteroid) >= 3:
        tile.SetTileType(Empty)
        world.FurnitureManager.PlaceFurniture("astro_wall", tile, false)
        if Random.value <= ResourceChance:
            pick resource by weightedChance
            tile.Furniture.Parameters["ore_type"].SetValue(resource.Type)     # default.json 缺 type → null
            tile.Furniture.Parameters["source_type"].SetValue(resource.Source)
```

## D. 端到端调用链（带锚点）

### D.1 玩家下达“建造家具”指令 → 落成 → 渲染更新

1. **输入**：`MouseController`（`MouseMode.BUILD` 时由 `WorldController.Start` 注册的 `BuildModeController` 处理，`WorldController.cs:141`）→ `BuildModeController.DoBuild(tile)`（`BuildModeController.cs:169`）。
2. **校验**：`FurnitureManager.IsPlacementValid(furnitureType, tile, CurrentPreviewRotation)`（Clone 原型→`SetRotation`→`Furniture.IsValidPosition(tile)`，`FurnitureManager.cs:124-129`，`Furniture.cs:1260-1309`）&& `IsWorkSpotClear`（工作点格无家具，`FurnitureManager.cs:137-154`）&& `DoesFurnitureBuildJobOverlapExistingBuildJob`。
3. **建任务**：`toBuildProto.GetOrderAction<Build>()`（`Furniture.cs:1125-1136`）→ `OrderAction.CreateJob(tile, furnitureType)`（`Build.cs:34-61`）生成 `Job(tile, type, null, JobTime, Inventory→RequestedItem[], Priority=Medium, Category=construct)`，`Description="job_build_"+type+"_desc"`，`OrderName="Build"`；随后 `job.OnJobCompleted += (theJob) => World.Current.FurnitureManager.ConstructJobCompleted(theJob)`（`BuildModeController.cs:218`）；`job.buildablePrototype = proto.Clone(); SetRotation(...)`（`:230-232`）。
4. **入队**：非 DevMode：对每个覆盖格 `tile.PendingBuildJobs.Add(job)`，`job.OnJobStopped += (theJob) => offsetTile.PendingBuildJobs.Remove(job)`；若已有家具建造任务则先 `CancelJob()`；`World.Current.jobManager.Enqueue(job)`（`JobManager.cs:46-71`；`jobQueue[construct].Add(job)`；`JobTime>=0` 发 `JobCreated` → `JobSpriteController.OnCreated` 建图标）；`World.Current.ReserveTileAsWorkSpot((Furniture)job.buildablePrototype, job.tile)`（`World.cs:257-275`，向工作点格 `ReservedAsWorkSpotBy` 加原型）。
5. **角色接活**：某角色 `EveryFrameUpdate`（`Character.cs:323-361`）→ `state==null` → `jobManager.GetJob(this)`（`JobManager.cs:76-155`）：材料未齐→`CanJobRun` 第一遍返回 `MissingInventory` 并 `SuspendWaitingForInventory("steel_plate")` 订阅库存创建；有料则第二遍 `Pathfinder.FindMinPathTime` 选最近 → `SetState(new JobState(this, job))`（构造器订阅 `OnJobCompleted/OnJobStopped`，`IsBeingWorked=true`）。
6. **搬运/前往**：`JobState.Update`（`JobState.cs:34-81`）：`MaterialNeedsMet()==false` → `HaulState`（`HaulState.cs:37-144`）→ `FindMaterial`：`InventoryManager.GetPathToClosestInventoryOfType(types, CurrTile, canTakeFromStockpile)` → `Pathfinder.FindPathToInventory`（房间图 + 单格 A*，`Pathfinder.cs:96-144`）；找到后 `inv.Claim(character, min(AvailableInventory, AmountDesired))` → `MoveState`；到达 → `PickupMaterial` → `InventoryManager.PlaceInventory(character, tileInventory, amount)`；`NextAction` 转 `DeliverMaterial` → `Pathfinder.FindPath(CurrTile, Job.IsTileAtJobSite, DefaultDistanceHeuristic(Job.tile))` → `MoveState`；到工位 → `DropOffmaterial` → `InventoryManager.PlaceInventory(Job, character)`（写入 `job.DeliveredItems`）→ `Job.DoWork(0)`（材料齐后扣时间 0）→ `Finished()` 回 `JobState`。材料齐且不在工位 → `Pathfinder.FindPathToTile(CurrTile, Job.tile, Job.adjacent)` → `MoveState`；在工位 → `FaceTile` + `Job.DoWork(dt)`。
7. **完成**：`Job.DoWork` 扣 `JobTime` ≤0 → `jobCompletedLua`（Lua 回调）→ `OnJobCompleted` → `FurnitureManager.ConstructJobCompleted(job)`（`FurnitureManager.cs:107-115`）：`UnreserveTileAsWorkSpot(furn, job.tile)`（从工作点格移除原型引用）→ `PlaceFurniture(furn, job.tile)`（`:66-101`）→ `Furniture.PlaceInstance`（校验、Clone→`tile.PlaceFurniture`（多格写 `Tile.Furniture`、`UpdatePathfindingCost`）、组件 `Initialize`、邻接 `Changed`、`ReserveTileAsWorkSpot`（对新实例）→ `EventActions.Trigger("OnInstall", furnObj)`）；随后 `furnitures.Add`、按 `RequiresFast/SlowUpdate` 注册 TimeManager、若 `EnclosesRoom` → `RoomManager.DoRoomFloodFill(furniture.Tile, true)`、发 `Created`；`jobManager.Remove(job)`；非重复任务发 `OnJobStopped`（`JobState.OnJobStopped` 置 `jobFinished`；`BuildableJobs.OnJobStopped` 清理；`PendingBuildJobs.Remove`（注意 `BuildModeController` 注册的 lambda 移除；若多格 `offsetTile` 与 `job` 闭合变量——代码使用 `offsetTile` 循环变量，闭包捕获的 `offsetTile` 在 C# 5+ 每轮新变量，正确））。
8. **表现**：`FurnitureSpriteController.OnCreated(furniture)`（订阅 `FurnitureManager.Created`，`FurnitureSpriteController.cs:38-44, 123-180`）创建 GameObject、设贴图（`GetSpriteForFurniture` 处理 `LinksToNeighbours` 邻居后缀与门朝向）、挂子对象 Overlay/状态图标/动画；`TileSpriteController` 在 `OnTileTypeChanged` 时刷新地板贴图（若 `DoBuild` 的前置换地板任务）；`World.OnTileTypeChangedCallback` 调 `tileGraph.RegenerateGraphAtTile(t)` 与 `Down()` 的路径图局部重建（`World.cs:625-639`）；`OnFurnitureCreated` 若 `MovementCost != 1` 调 `RegenerateGraphAtTile(furniture.Tile)`（`:596-611`）。

### D.2 一次 0.2 秒固定频率 tick 内的系统链路

`TimeManager.Update(time)`（`TimeManager.cs:175-221`）：`deltaTime = time * TimeScale` → `EveryFrame(time)`（无订阅）→ `nextFrameActions`（如温度 `RebuildMap`）→ `EveryFrameNotModal(time)`（无订阅）→ 若未暂停：`GameTime += deltaTime`；`EveryFrameUnpaused(deltaTime)` → 订阅者：`World.TickEveryFrame`（`GameEventManager.Update` → 若 30 s 计时到 `CharacterManager.Create(中心)`；`ShipManager.Update` → 对每艘船 `Ship.Update` 线性靠近/入泊 `UnwrapAtBerth`）与 `Scheduler.Update`（autosave 到点→`WorldController.SaveWorld`；headline 到点切换；trade 到点 `EvaluateTraderVisit`→`CallTradeShipTest`）→ `ProcessUpdatables(deltaTime)`：`fastUpdatables` 每帧：角色 `EveryFrameUpdate`（全局 `NeedState` → Need Lua 更新 → 取任务 → 状态机 → 动画 → `OnCharacterChanged` → Sprite 移动）、有 `OnFastUpdate` 的家具（门 `OnUpdate_Door` 在 Lua 中由 `OnFastUpdate` 驱动打开动画？注：`Furniture.json:118-128` 门把 `OnUpdate_Door` 挂 `OnFastUpdate` 且 `OnUpdate_Leak_Door` 挂 `OnUpdate`；`OnUpdate_Door` 每帧插值贴图）→ 慢桶 `slowUpdatablesLists[timePos]`：家具 `FixedFrequencyUpdate(累计dt)`（组件 `CanFunction` 聚合 → `IsOperating`/`OnPowerOff` → `Jobs.PauseAll/ResumeAll` → `OnUpdate` Lua：如 `OxygenCompressor_OnUpdate`/`AirPump_OnUpdate`/`Vent_OnUpdate`/`Stockpile_UpdateAction`/`MiningDroneStation_UpdateAction`/`MetalSmelter_UpdateAction`/`SolarPanel_OnUpdate`/`OnUpdate_Leak_Door` → 组件 `FixedFrequencyUpdate`：`PowerConnection` 写效率/`Workshop` 加工/`Visuals` 切动画 → 动画推进）。当 `TotalDeltaTime >= 0.2`：`FixedFrequency`（含暂停：`TemperatureDiffusion.FixedFrequency` → `UpdateTemperature`）→[未暂停]`FixedFrequencyUnpaused`（`PowerNetwork.Update`→每 1 s `PowerNetwork.Tick` 遍历网格 `UtilityGrid.Tick`；`FluidNetwork.Update` 同；`QuestController.Update` 每 5 s `CheckAllAcceptedQuests`）。

## E. 证据锚点索引（符号 + 路径:行号）

（编号连续；均为本快照真实文件与行号，行号附近包含所述符号/逻辑）

1. `GameController.Update` — `Assets/Scripts/Controllers/GameController.cs:71-74`
2. `GameController.GameVersion`（占位）— `Assets/Scripts/Controllers/GameController.cs:17`
3. `GameController.IsPaused` — `Assets/Scripts/Controllers/GameController.cs:26-37`
4. `WorldController.OnEnable` — `Assets/Scripts/Controllers/WorldController.cs:79-118`
5. `WorldController.Start` — `Assets/Scripts/Controllers/WorldController.cs:120-190`
6. `WorldController.SaveWorld` — `Assets/Scripts/Controllers/WorldController.cs:230-253`
7. `WorldController.Destroy` — `Assets/Scripts/Controllers/WorldController.cs:205-211`
8. `SceneController.LoadNewWorld` — `Assets/Scripts/Controllers/SceneController.cs:30-38`
9. `SceneController.CleanInstancesBeforeLoadingScene` — `Assets/Scripts/Controllers/SceneController.cs:105-113`
10. `World.Tiles` 数组 — `Assets/Scripts/Models/Area/World.cs:43`
11. `World(int,height,depth)` 构造器 — `Assets/Scripts/Models/Area/World.cs:51-68`
12. `World.ToJson` — `Assets/Scripts/Models/Area/World.cs:350-371`
13. `World.ReadJson(JObject)` — `Assets/Scripts/Models/Area/World.cs:379-404`
14. `World.ResizeWorld` — `Assets/Scripts/Models/Area/World.cs:411-472`
15. `World.SetupWorld` — `Assets/Scripts/Models/Area/World.cs:474-509`
16. `World.TickEveryFrame`/`TickFixedFrequency` — `Assets/Scripts/Models/Area/World.cs:576-590`
17. `World.ReserveTileAsWorkSpot` — `Assets/Scripts/Models/Area/World.cs:257-275`
18. `World.DetermineVisibility` — `Assets/Scripts/Models/Area/World.cs:641-671`
19. `TimeManager.Update` — `Assets/Scripts/Models/Time/TimeManager.cs:175-221`
20. `TimeManager.ProcessUpdatables` — `Assets/Scripts/Models/Time/TimeManager.cs:223-250`
21. `TimeManager.RegisterSlowUpdate` — `Assets/Scripts/Models/Time/TimeManager.cs:306-312`
22. `TimeManager` 常量/`possibleTimeScales` — `Assets/Scripts/Models/Time/TimeManager.cs:19-30`
23. `TimeManager.WorldTime` — `Assets/Scripts/Models/Time/TimeManager.cs:118-129`
24. `WorldTime` 构造与常量 — `Assets/Scripts/Models/Time/WorldTime.cs:18-77`
25. `Tile.SetTileType` — `Assets/Scripts/Models/Buildable/Tile.cs:140-169`
26. `Tile.GetNeighbours` — `Assets/Scripts/Models/Buildable/Tile.cs:357-389`
27. `Tile.GetVerticalNeighbors` — `Assets/Scripts/Models/Buildable/Tile.cs:391-413`
28. `Tile.IsClippingCorner` — `Assets/Scripts/Models/Buildable/Tile.cs:434-461`
29. `Tile.UpdatePathfindingCost` — `Assets/Scripts/Models/Buildable/Tile.cs:710-731`
30. `Tile.ToJson/FromJson` — `Assets/Scripts/Models/Buildable/Tile.cs:563-586`
31. `Furniture.FixedFrequencyUpdate` — `Assets/Scripts/Models/Buildable/Furniture.cs:508-563`
32. `Furniture.PlaceInstance` — `Assets/Scripts/Models/Buildable/Furniture.cs:426-482`
33. `Furniture.ReadJsonPrototype` — `Assets/Scripts/Models/Buildable/Furniture.cs:675-747`
34. `Furniture.Uninstall/Deconstruct` — `Assets/Scripts/Models/Buildable/Furniture.cs:821-988`
35. `Furniture.IsValidPosition` — `Assets/Scripts/Models/Buildable/Furniture.cs:1260-1309`
36. `Furniture.Clone`/拷贝构造器（`health` 浅拷贝）— `Assets/Scripts/Models/Buildable/Furniture.cs:94-162`
37. `Furniture.HasComponents`（`||` 缺陷）— `Assets/Scripts/Models/Buildable/Furniture.cs:385-391`
38. `FurnitureManager.PlaceFurniture` — `Assets/Scripts/Models/Buildable/FurnitureManager.cs:66-101`
39. `FurnitureManager.ConstructJobCompleted` — `Assets/Scripts/Models/Buildable/FurnitureManager.cs:107-115`
40. `Job` 构造器（`jobCompletedLua` 缺陷）— `Assets/Scripts/Models/Job/Job.cs:140-167`（156）
41. `Job.DoWork` — `Assets/Scripts/Models/Job/Job.cs:324-376`
42. `Job.CanJobRun` — `Assets/Scripts/Models/Job/Job.cs:672-721`
43. `Job.SuspendCantReach`/`ClearCharCantReach` — `Assets/Scripts/Models/Job/Job.cs:378-383, 649-659`
44. `JobManager.Enqueue` — `Assets/Scripts/Models/Job/JobManager.cs:46-71`
45. `JobManager.GetJob` — `Assets/Scripts/Models/Job/JobManager.cs:76-155`
46. `RequestedItem.AmountNeeded/AmountDesired` — `Assets/Scripts/Models/Job/RequestedItem.cs:64-82`
47. `Character.EveryFrameUpdate` — `Assets/Scripts/Models/Character/Character.cs:323-361`
48. `Character.LoadPriorities/LoadStats/UseStats` — `Assets/Scripts/Models/Character/Character.cs:530-586`
49. `CharacterManager.Create` — `Assets/Scripts/Models/Character/CharacterManager.cs:45-70`
50. `State` 基类 — `Assets/Scripts/State/State.cs:13-84`
51. `JobState.Update` — `Assets/Scripts/State/JobState.cs:34-81`
52. `HaulState.Update/NextAction` — `Assets/Scripts/State/HaulState.cs:37-144`
53. `MoveState.Update` — `Assets/Scripts/State/MoveState.cs:35-101`
54. `IdleState.Update` — `Assets/Scripts/State/IdleState.cs:30-51`
55. `NeedState.Update`（缺陷）— `Assets/Scripts/State/NeedState.cs:19-47`
56. `DumpState.Update` — `Assets/Scripts/State/DumpState.cs:22-54`
57. `Pathfinder.FindPathToInventory` — `Assets/Scripts/Pathfinding/Pathfinder.cs:96-144`
58. `Pathfinder.FindMinPathTime` — `Assets/Scripts/Pathfinding/Pathfinder.cs:57-61`
59. `Pathfinder.IsRoomReachable` — `Assets/Scripts/Pathfinding/Pathfinder.cs:210-246`
60. `Pathfinder.GoalTileEvaluator` — `Assets/Scripts/Pathfinding/Pathfinder.cs:361-391`
61. `Path_AStar` 构造器 — `Assets/Scripts/Pathfinding/Path_AStar.cs:29-136`
62. `Path_AStar.Dist_between` — `Assets/Scripts/Pathfinding/Path_AStar.cs:212-240`
63. `RoomPath_AStar` 构造器 — `Assets/Scripts/Pathfinding/RoomPath_AStar.cs:31-129`
64. `Path_TileGraph.RegenerateGraphAtTile` — `Assets/Scripts/Pathfinding/Path_TileGraph.cs:57-101`
65. `Path_RoomGraph.GenerateEdgesOutside` — `Assets/Scripts/Pathfinding/Path_RoomGraph.cs:81-110`
66. `RoomManager.DoRoomFloodFill` — `Assets/Scripts/Models/Area/RoomManager.cs:213-423`
67. `RoomManager.ActualFloodFill` — `Assets/Scripts/Models/Area/RoomManager.cs:490-590`
68. `RoomManager.EqualiseGasByTile` — `Assets/Scripts/Models/Area/RoomManager.cs:181-204`
69. `Room.GetGasPressure`/`ID` — `Assets/Scripts/Models/Area/Room.cs:34-63`
70. `Room.GetBoundaryTiles` — `Assets/Scripts/Models/Area/Room.cs:247-269`
71. `RoomBehavior.Control/DefaultIsValidRoom` — `Assets/Scripts/Models/Area/RoomBehavior.cs:333-385`
72. `RoomBehavior.Update`（无调用者）— `Assets/Scripts/Models/Area/RoomBehavior.cs:178-185`
73. `AtmosphereComponent` 字段与 `MoveGasTo` — `Assets/Scripts/Models/Area/AtmosphereComponent.cs:24-70, 231-296`
74. `TemperatureDiffusion.UpdateTemperature` — `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:154-189`
75. `TemperatureDiffusion.AddDiffusions` — `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:109-140`
76. `TemperatureDiffusion.GenerateHeatFromFurniture` — `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:191-205`
77. `TemperatureValue` — `Assets/Scripts/Models/Area/TemperatureUnit.cs:19-81`
78. `AtmosphereUtils.EqualizeRooms` — `Assets/Scripts/Utilities/AtmosphereUtils.cs:16-35`
79. `WorldGenerator.Generate` — `Assets/Scripts/Models/Area/WorldGenerator.cs:46-70`
80. `WorldGenerator.GeneratePoints`（`i`/`k` 缺陷）— `Assets/Scripts/Models/Area/WorldGenerator.cs:82-129`（107）
81. `WorldGenerator.GrowAsteroid/PlaceAsteroidChunk` — `Assets/Scripts/Models/Area/WorldGenerator.cs:131-199`
82. `BuildableComponent.FindComponentsInAssembly` — `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306-327`
83. `BuildableComponent.Requirements`/`ConditionType`/`AreParameterConditionsFulfilled` — `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:42-59, 225-258`
84. `BuildableComponent.ConditionsJsonConvertor` — `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:393-430`
85. `PowerConnection.CanFunction/FixedFrequencyUpdate/StoredAmount` — `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:122-140, 245-291`
86. `Workshop.CanFunction`（`HaulConditions` 误用）— `Assets/Scripts/Models/Buildable/Components/Workshop.cs:185-189`
87. `Workshop.FixedFrequencyUpdate` — `Assets/Scripts/Models/Buildable/Components/Workshop.cs:207-285`
88. `Workshop.HaulingJobForInputs` — `Assets/Scripts/Models/Buildable/Components/Workshop.cs:427-493`
89. `GasConnection.CanFunction/FixedFrequencyUpdate` — `Assets/Scripts/Models/Buildable/Components/GasConnection.cs:58-110`
90. `Visuals.FixedFrequencyUpdate` — `Assets/Scripts/Models/Buildable/Components/Visuals.cs:62-87`
91. `Utility.UpdateGrid` — `Assets/Scripts/Models/Buildable/Utility.cs:551-613`
92. `Utility.PlaceInstance` — `Assets/Scripts/Models/Buildable/Utility.cs:218-271`
93. `Utility.Deconstruct` — `Assets/Scripts/Models/Buildable/Utility.cs:356-408`
94. `UtilityManager.FromJson` — `Assets/Scripts/Models/Buildable/UtilityManager.cs:132-148`
95. `PowerNetwork.Update/Tick` — `Assets/Scripts/UtilityNetwork/PowerNetwork.cs:173-201`
96. `FluidNetwork.PlugIn`（TODO 通用网络）— `Assets/Scripts/UtilityNetwork/FluidNetwork.cs:41-58`
97. `UtilityGrid.Tick` — `Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162-261`
98. `UtilityGrid.FillStorage/EmptyStorage` — `Assets/Scripts/UtilityNetwork/UtilityGrid.cs:285-340`
99. `Inventory.ClaimDuration/AvailableInventory` — `Assets/Scripts/Models/Inventory/Inventory.cs:24-27, 110-118`
100. `InventoryManager.RemoveInventoryOfType`（条件写反）— `Assets/Scripts/Models/Inventory/InventoryManager.cs:253-285`
101. `InventoryManager.PlaceInventory`（三载）— `Assets/Scripts/Models/Inventory/InventoryManager.cs:128-241`
102. `InventoryManager.InvokeInventoryCreated` — `Assets/Scripts/Models/Inventory/InventoryManager.cs:405-414`
103. `PrototypeManager.Initialize`（`isInitialized` 守卫）— `Assets/Scripts/Models/Prototypes/PrototypeManager.cs:137-165`
104. `PrototypeMap.LoadJsonPrototypes` — `Assets/Scripts/Models/Prototypes/PrototypeMap.cs:145-175`
105. `PrototypeReader.ReadJson` — `Assets/Scripts/Models/Prototypes/PrototypeReader.cs:18-28`
106. `FunctionsManager.Initialize` — `Assets/Scripts/Models/Functions/FunctionsManager.cs:148-172`
107. `Functions.Call` — `Assets/Scripts/Models/Functions/Functions.cs:63-126, 157-208`
108. `LuaFunctions` 构造器/`LoadScript` — `Assets/Scripts/Models/Functions/LuaFunctions.cs:20-79`
109. `CSharpFunctions.LoadScript` — `Assets/Scripts/Models/Functions/CSharpFunctions.cs:72-126`
110. `Parameter.ToJson`（只写首键）— `Assets/Scripts/Models/Functions/Parameter.cs:195-208`
111. `Parameter.ToFloat/ToBool/ChangeFloatValue` — `Assets/Scripts/Models/Functions/Parameter.cs:112-163`
112. `ModsManager.SetUp/LoadMainSceneFiles/LoadPrototypes` — `Assets/Scripts/Models/InputOutput/ModsManager.cs:129-268`
113. `ModsManager.LoadTextFile` — `Assets/Scripts/Models/InputOutput/ModsManager.cs:310-331`
114. `OrderAction.FromJson/FindOrderActionsInAssembly` — `Assets/Scripts/Models/OrderActions/OrderAction.cs:51-132`
115. `Build.CreateJob` — `Assets/Scripts/Models/OrderActions/Build.cs:34-61`
116. `BuildableJobs.Add/PauseAll/ResumeAll` — `Assets/Scripts/Models/Buildable/BuildableJobs.cs:160-218`
117. `Scheduler.Update/ToJson/FromJson` — `Assets/Scripts/Models/Scheduler/Scheduler.cs:164-233`
118. `ScheduledEvent.Update/Fire/ReadJsonPrototype` — `Assets/Scripts/Models/Scheduler/ScheduledEvent.cs:96-114, 222-284`
119. `GameEvent.Update/Execute` — `Assets/Scripts/Models/Events/GameEvent.cs:96-144`
120. `GameEventManager`（只加载第 0 个）— `Assets/Scripts/Models/Events/GameEventManager.cs:18-24`
121. `EventActions.Trigger`（首参类型路由）— `Assets/Scripts/Models/Events/EventAction.cs:103-110`
122. `AutosaveManager.DoAutosave` — `Assets/Scripts/Models/Events/AutosaveManager.cs:90-124`
123. `HeadlineGenerator.OnUpdatedHeadline/ResetNextTime` — `Assets/Scripts/Models/Events/HeadlineGenerator.cs:50-87`
124. `QuestController.Update/IsQuestCompleted` — `Assets/Scripts/Controllers/Events/QuestController.cs:25-80`
125. `Quest` 可变态 — `Assets/Scripts/Models/Quest/Quest.cs:15-34`
126. `TradeController` 构造/`CallTradeShipTest`/`TrasfertTradedItems` — `Assets/Scripts/Controllers/Events/TradeController.cs:29-116`
127. `TraderPrototype.CreateTrader` — `Assets/Scripts/Models/Trade/TraderPrototype.cs:77-121`
128. `Wallet.AddCurrency` — `Assets/Scripts/Models/Trade/Wallet.cs:54-62`
129. `ShipManager.BerthShip/DeberthShip` — `Assets/Scripts/Models/Ships/ShipManager.cs:130-160`
130. `Ship.Update/UnwrapAtBerth/Wrap` — `Assets/Scripts/Models/Ships/Ship.cs:271-341`
131. `Settings.LoadSettings/SetDefaults/SaveSettings` — `Assets/Scripts/Models/Settings/Settings.cs:116-199`
132. `SettingsKeyHolder.AutosaveInterval/AutosaveMaxFiles` — `Assets/Scripts/Models/Settings/SettingsKeyHolder.cs:75-88`
133. `TileType` 静态 Empty/Floor — `Assets/Scripts/Models/Buildable/TileType.cs:35-63`
134. `DevConsole` 反射注册命令/解析器 — `Assets/Scripts/UI/InGameUI/DevConsole/DevConsole.cs:990-1012`
135. `CommandBase.RegexToStandardPattern/ParseArguments` — `Assets/Scripts/UI/InGameUI/DevConsole/CommandTypes/CommandBase.cs:91-216`
136. `OverlayDescriptor` — `Assets/Scripts/UI/Overlay/OverlayDescriptor.cs:18-69`
137. `OverlayMap.SetOverlay/GenerateTexture` — `Assets/Scripts/UI/Overlay/OverlayMap.cs:252-300, 466-520`
138. `PerformanceHUDManager.LoadGroups/Instance_EveryFrame` — `Assets/Scripts/UI/InGameUI/PerformanceHUD/PerformanceHUDManager.cs:55-79, 193-207`
139. `LocalizationDownloader` URL 常量 — `Assets/Scripts/Localization/LocalizationDownloader.cs:50-54`
140. `ModUtils.GetPlugablePowerConnectionForTile` — `Assets/Scripts/Utilities/ModUtils.cs:170-178`
141. `BuildModeController.DoBuild` FURNITURE 分支 — `Assets/Scripts/Controllers/InputOutput/BuildModeController.cs:181-273`
142. `FurnitureSpriteController.GetSpriteForFurniture/OnCreated` — `Assets/Scripts/Controllers/Sprites/FurnitureSpriteController.cs:75-180`
143. `MainMenuController.Awake/Start` — `Assets/Scripts/Controllers/MainMenuController.cs:21-45`
144. `DialogBoxNewGame.OkayWasClicked` — `Assets/Scripts/UI/DialogBox/DialogBoxNewGame.cs:72-94`
145. `Furniture.lua` 气密门/stockpile/solar/air pump — `Assets/StreamingAssets/LUA/Furniture.lua:46-111, 160-238, 481-534`
146. `RoomBehavior.lua` 气闸泵控制 — `Assets/StreamingAssets/LUA/RoomBehavior.lua:14-71`
147. `Need.lua` 氧气更新 — `Assets/StreamingAssets/LUA/Need.lua:8-14`
148. `Overlay.lua` 覆盖层取样 — `Assets/StreamingAssets/LUA/Overlay.lua:6-73`
149. `Furniture.json` oxygen_generator/fission_reactor/water_generator — `Assets/StreamingAssets/Data/Prototypes/Furniture.json:267-363, 426-526, 527-620`
150. `WorldGen/default.json` Asteroid/Wallet — `Assets/StreamingAssets/WorldGen/default.json:1-49`
151. `RoomBehavior.json` airlock 原型（Type=airlock）— `Assets/StreamingAssets/Data/Prototypes/RoomBehavior.json:1-38`
152. `Jobs.json` JobCategory 定义 — `Assets/StreamingAssets/Data/Prototypes/Jobs.json:1-8`

## F. 项目专有术语/枚举速查

| 术语 | 含义 | 定义/出处 |
|---|---|---|
| Furniture | 家具：墙/门/床/机器等一切放在瓦片上的“家具”，占据 1×N 格；不是瓦片类型 | `Furniture.cs`、`Furniture.json` |
| TileType / Tile | 瓦片类型原型（empty/floor/ladder）与格子实例 | `TileType.cs`、`Tile.cs`、`Tiles.json` |
| Utility | 公用设施（电缆 `power_cable`/水管 `fluid_pipe`），1×1、可与家具同格、沿邻接合并成 `UtilityGrid` | `Utility.cs`、`Utility.json` |
| UtilityGrid / PowerNetwork / FluidNetwork | 电网/流体网的连接集合与网络管理器（1 s tick） | `Utility.cs`、`UtilityGrid.cs`、`PowerNetwork.cs`、`FluidNetwork.cs` |
| IPluggable | 可插拔组件接口（`PowerConnection`/`FluidConnection` 实现），暴露产/耗/储/率/效率 | `UtilityNetwork/IPluggable.cs` |
| BuildableComponent | 家具行为组件基类（`PowerConnection/FluidConnection/GasConnection/Workshop/Visuals`），`[BuildableComponentName]` 反射注册 | `Buildable/Components/BuildableComponent.cs` |
| Requirements（Flags） | `None/Power/Production/Gas/Fluid` 位标志，表示组件需要的资源，用于 `IsOperating` 与图标 | `BuildableComponent.cs:42-50` |
| Workshop / ProductionChain | 通用加工组件与配方（Input/Output Item：`ObjectType/Amount/SlotPosX/SlotPosY/HasHopper`、`ProcessingTime`） | `Components/Workshop.cs` |
| OrderAction（Build/Deconstruct/Uninstall/Mine/ChangeTileType） | 订单动作基类，JSON `OrderActions` 表的键；`CreateJob` 产出任务 | `OrderActions/*.cs` |
| Job / JobCategory / JobPriority | 任务、职业类别原型（need/construct/workshop/mining/hauling）、优先级（High=0/Medium=1/Low=2，小者优先） | `Job.cs`、`JobCategory.cs`、`Jobs.json` |
| RequestedItem | 任务需求物品（Type, Min, Max）；`AmountNeeded`/`AmountDesired` | `RequestedItem.cs` |
| Claim | 库存预留（带 120 s 时效），`AvailableInventory` 扣减 | `Inventory.cs` |
| Stockpile | 带 `Storage` 标签的储物区家具；其 Lua `Stockpile_UpdateAction` 自建 `acceptsAny` 搬运任务 | `Furniture.json:227-266`、`Furniture.lua:160-238` |
| Room / OutsideRoom | 由 `EnclosesRoom` 家具/瓦片围合且不连太空的连通格子集；`OutsideRoom` 是 ID 0 的默认大房间 | `RoomManager.cs`、`Room.cs` |
| 房间洪水填充（flood fill） | 封/拆墙或换瓦片后重建房间的 BFS，附带气体按比例迁移 | `RoomManager.DoRoomFloodFill/ActualFloodFill` |
| RoomBehavior | 房间行为原型（目前仅 `airlock`），带家具/面积要求与受控家具字典 | `RoomBehavior.cs`、`RoomBehavior.json` |
| AtmosphereComponent | 房间大气（gas 字典 + 总气量 + 热能/温度） | `AtmosphereComponent.cs` |
| TemperatureDiffusion / TemperatureValue | 房间图扩散温度模型；Kelvin 存储的温度值结构体 | `TemperatureDiffusion.cs`、`TemperatureUnit.cs` |
| Need（oxygen/sleep） | 角色需求（0–100 增长），原型带恢复家具与时间 | `Need.cs`、`Need.json` |
| State（Idle/Job/Haul/Move/Dump/Need） | 角色状态机状态；`NextState` 形成“外层包内层”链 | `State/*.cs` |
| Enterability（Yes/Never/Soon） | 瓦片/家具可进入性：立即/永不可/稍后（门正在开） | `Tile.cs:20-25`、`Furniture.lua:10-12` |
| Prototype / PrototypeMap / IPrototypable | JSON 原型注册表（Type 键→对象）与 `ReadJsonPrototype(JProperty)` 协议 | `PrototypeManager.cs`、`PrototypeMap.cs` |
| EventActions | 事件名→Lua/C# 函数名列表；`Trigger` 以首参类型名选 `FunctionsManager` 域 | `Models/Events/EventAction.cs` |
| Functions / FunctionsManager | 13 个脚本命名空间（Furniture/Utility/RoomBehavior/Need/GameEvent/TileType/Quest/ScheduledEvent/Overlay/DevConsole/ModDialogBox/SettingsMenu/PerformanceHUD），每个含 `List<IFunctions>`（Lua/C#） | `Functions.cs`、`FunctionsManager.cs` |
| LuaFunctions / CSharpFunctions / IFunctions | MoonSharp Lua 后端 / Mono.CSharp 运行时编译后端 / 统一脚本接口 | `Functions/*.cs` |
| Scheduler / ScheduledEvent | 可序列化定时事件（Cooldown/TimeToWait/RepeatsForever/RepeatsLeft/IsSaveable），每帧未暂停更新 | `Scheduler/*.cs` |
| GameEvent | 前置条件 Lua 列表 + 执行动作 Lua 列表的游戏事件（目前仅 `NewCrewMember`） | `GameEvent.cs`、`GameEvents.json` |
| AutosaveManager | 用 Scheduler 定期 `WorldController.SaveWorld`，环形覆盖 `Autosave<n>.sav` | `AutosaveManager.cs` |
| HeadlineGenerator | 50–100 s 随机换头条（`Headlines.json` 原型 + 定时事件） | `HeadlineGenerator.cs` |
| Trader / TraderPrototype / Trade / TradeItem | 商船库存模板、交易结算、UI 数据 | `Models/Trade/*`、`Trader.json` |
| Wallet / Currency | 按名称存余额的钱包（Quill Corp Bucks / Inter-Galactic Credits） | `Wallet.cs`、`Currency.json` |
| Ship / ShipManager / Berth | 可收拢（WRAPPED）/展开（UNWRAPPED）进网格的舰船与泊位映射 | `Ship.cs`、`ShipManager.cs`、`Ships.json` |
| Quest / QuestGoal / QuestReward | 任务原型（Lua 判定/发奖），`QuestController` 每 5 s 轮询 | `Models/Quest/*`、`Quest.json` |
| Overlay / OverlayDescriptor / OverlayMap | 每格 0–255 标量 + 调色板的覆盖层（Lua 取样函数） | `Overlay*.cs`、`Overlay.json`、`Overlay.lua` |
| PerformanceHUD | 原型分组驱动的性能/FPS 面板 | `PerformanceHUDManager.cs` |
| DevConsole / CommandBase / `[Command]`/`[Parser]` | 调试控制台：反射命令注册、参数正则与解析器、宏录制 | `DevConsole.cs`、`CommandBase.cs` |
| Settings / SettingsKeyHolder / SettingsTemplate.json | 设置字典 + 强类型 partial 属性 + 模板默认值 | `Settings.cs`、`SettingsKeyHolder.cs` |
| ModsManager / Mods | Mod 加载：基础 StreamingAssets + `StreamingAssets/Data/Mods/<mod>/` 同名文件追加/覆盖 | `ModsManager.cs` |
| SpriteController（`BaseSpriteController<T>`） | 模型→GameObject 的增量渲染控制器，订阅 Manager 事件 | `Controllers/Sprites/*` |
| `WorldTime` 纪年 | 2999 年 Q1 Day1 00:00 起；15 天/季、4 季/年；`RealTimeToWorldTimeFactor=90` | `WorldTime.cs` |
| `GameVersion` | 占位字符串 `"Someone_will_come_up_with_a_proper_naming_scheme_later"` | `GameController.cs:17` |
| `PlayerControl`（无） | 无玩家角色实体；玩家以建造/指令光标与 UI 交互 | — |

## G. 未验证项与待核验清单

1. `Tile.CanSee` 不入存档导致读档后 `FurnitureSpriteController`/`TileSpriteController` 显示空白/灰屏的假设（`Tile.cs:574-586` 无 `CanSee` 设置，`World.cs:379-404` 未调 `DetermineVisibility`）——需实机读档验证。
2. `Parameter.ToJson` 只输出首个子键（`Parameter.cs:195-208`）对现有存档/起始模板 `DefaultStartArea.sav` 的实际影响范围：`DefaultStartArea.sav` 是否是在该缺陷引入前生成的（其家具 `Parameters` 可能有多键？）；需运行一次“存→读”核对家具参数丢失数量。
3. `RoomBehavior.json` 原型键 `airlock` vs Lua `HasRoomBehavior("roombehavior_airlock")` 不匹配（[推断]）：`DesignateRoomBehavior` 用 `objInstance.Type` 作键（`Room.cs:224`），Lua 查询的是 `"roombehavior_airlock"`——需确认 `airlock_door` 的 `IsEnterable_AirlockDoor` 是否曾经工作，或 `roombehavior_airlock` 是旧键名遗留。
4. `GameEvent.Update` 对 `Precondition_Event_NewCrewMember` 未返回时 `DynValue.Number` 的行为（`GameEvent.cs:102`）：MoonSharp 对 nil 的 `.Number` 是否抛异常，需查 MoonSharp 版本或运行日志。
5. `TemperatureDiffusion.UpdateTemperature` 的重建条件（`RoomManager.Count != diffusion.Length`）是否确实每 0.2 s 重算：需在运行时打日志确认 `diffusion.Length`（`float[R,R].Length = R*R`）的值。
6. `WorldGenerator.ReadJsonData` 的 `Resources` 字段名漂移（`default.json` 只有 `source`，`Resource` 类有 `Type` 与 `Source`，`ore_type` 可能为 null）——需运行 `OreMine_OreMined` 或看日志。
7. `Tile.UpdatePathfindingCost` 的覆盖缺陷是否对现有原型造成实际后果（现有带 `MovementCost=0` 的墙/矿壁结果仍 0；`PathfindingWeight=0` 的原型是否存在：检查 `Furniture.json`/`Tiles.json` 均未见 0 权重；故可能暂无实际故障，但仍是定时炸弹）。
8. `Scheduler.FromJson` 对代码注册的 `IsSaveable=true` 事件（`HeadlineGenerator` 的 `ScheduledEvent` 构造器默认 `IsSaveable` 未显式设？看 `ScheduledEvent(name, Action, cooldown, false, 1)` 构造器设 `IsSaveable = true`，`ScheduledEvent.cs:56-66`；`HeadlineGenerator.cs:85` 使用该构造器；`TradeController.cs:33-37` 亦同）读档时 `ScheduleEvent(name)` 找不到 `PrototypeManager.ScheduledEvent.Has(name)` → 被 `Scheduler.cs:92-96` 警告返回，这些事件读档后丢失（自动存档/头条/商船评估停摆）——需实机存档→读档验证。
9. `Job.SuspendCantReach` 的匿名 lambda 泄漏（`Job.cs:380-381`）与 `BuildModeController` 的 `job.OnJobStopped += (theJob) => offsetTile.PendingBuildJobs.Remove(job)`（`BuildModeController.cs:263`）——长期运行内存/重复回调的严重性未量化。
10. `Furniture.Clone` 浅拷贝 `health`（`Furniture.cs:108`）：现有 `Furniture.json` 中多数家具 `Health` 为 1.0（`HealthSystem(1f,...)`）或 500/1000——若多个同类型家具共享同一个 `HealthSystem(1.0)`，一个受伤全部同步；需运行验证。
11. `Character.EveryFrameUpdate` 中 `IdleState` 失败设 `state=null` 后当帧 `state.Update` 空引用（`Character.cs:332-353`，`IdleState.cs:46-49`）——需确认 `IdleState` 路径何时触发（随机选中 `MovementCost==0` 的邻格）。
12. `WorldController.OnEnable` 重返场景时 `PrototypeManager.Initialize`/`FunctionsManager.Initialize` 的 `isInitialized` 守卫导致原型不刷新、Mods 重复追加函数集（`PrototypeManager.cs:137-142`、`FunctionsManager.cs:148-153`、`Functions.cs:36-58`、`ModsManager.cs:149-161`）——需实机“主菜单→新游戏→主菜单→新游戏”验证。
13. `LocalizationDownloader` 的 URL 绑定 `GameController.GameVersion` 占位符（`LocalizationDownloader.cs:50-52`）是否必然 404；`LocalizationTable.cur.ver` 文件是否存在（读 `Localization/` 目录仅看到 `en_US.lang`，未看到 `config.json`/`curr.ver`——故 `CheckIfCurrentLocalizationIsUpToDate` 可能每次尝试下载失败）[推断，未运行]。
14. `Overlay.lua` 的 `powerValueAt` 使用 `ModUtils.GetPlugablePowerConnectionForTile(tile)` 返回 `IPluggable` 后访问 `IsConsumer/InputRate/IsProducer/OutputRate`——`PowerConnection` 实现了这些属性且 `[MoonSharpUserData]`，但 `IPluggable` 接口本身未标 `[MoonSharpUserData]`，MoonSharp 对接口引用是否可解析成员需验证（运行 `power` 覆盖层）。
15. 已补读 `Inventory.Claim/ReleaseClaim/CanClaim`（`Assets/Scripts/Models/Inventory/Inventory.cs:140-175`）：`Claim` 先过滤未过期 claims 计算 `availableInventory`，仅在 `availableInventory >= amount` 时加入新 `InventoryClaim(requestTime, character, amount)` 并把 `claims` 替换为有效列表；`ReleaseClaim` 移除该角色所有 claims 且若此前可用量为 0 而释放后 >0 则调 `InventoryManager.InventoryAvailable(this)` 唤醒等待者。`InventoryClaim` 结构体字段 `time/character/amount` 定义于 `Inventory.cs:312-324`。——仍需核验：`HaulState` 调用 `Claim` 后若 `availableInventory < amount` 不会抛错而是静默不添加 claim（并发下超额抢占），需运行并发搬运场景验证。
16. `RoomManager.DoRoomFloodFill` 第 321 行 `if (sourceTileDown != null && sourceTileDown.Room.IsOutsideRoom())` 未判 `sourceTileDown.Room != null`；而 `Room.UnassignTile` 会把 `tile.Room = null`（`Room.cs:113`），且 314 行分支会先 `Remove(sourceTileDown.Room)`（只是从管理器移除，未清 `tile.Room`）——若 `sourceTile.Down()` 是一格 `Room==null` 的瓦片则 321 行会 `NullReferenceException`。需核对原始行 319-325（已读：`if (sourceTileDown != null && sourceTileDown.Room.IsOutsideRoom())`），并运行拆墙/铺地场景验证是否触发。
17. 单元测试（`Assets/Editor/UnitTests/**` 22 文件）当前通过率、StyleCop/CI 配置是否有效——不能运行仓库测试，未验证。
18. 未访问 `repos/10-project-porcupine` 及其它仓库；任何“原版 vs 分叉”的差异结论均未与上游版本比对，本文仅依据本仓库内文档/遗留/注释做弱推断。
19. 未读取 `Assets/Resources`/`Assets/UI` 的 Prefab 与场景，UI 实际布局/绑定关系（如 `DialogBoxManager` 对 `DialogBoxNewGame` 等的引用、`OverlayMap` 绑定的 `ColorMapSG` 贴图）未核验。
20. `SettingsMenuFunctions.cs`（1194 行）与 `CommandFunctions.cs`（400 行）未读，其暴露的 C# 函数与设置键/命令原型的绑定完整性未核验。
