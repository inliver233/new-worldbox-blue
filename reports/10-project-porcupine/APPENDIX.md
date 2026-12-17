# 10-project-porcupine 详实附录（APPENDIX）

> 路径均相对 `repos/10-project-porcupine/`；行号为本次读取时实测。与 `REPORT.md` 互为补充：报告侧重结论与判断，本附录侧重可直接照抄的字段表、参数、公式、调用链与证据索引。所有推断以 `[推断]` 标注。

## A. 核心数据结构字段表

### A.1 `Tile`（`Assets/Scripts/Models/Buildable/Tile.cs`）

| 字段/属性 | 类型 | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `type` | `TileType` | 当前瓦片类型（原型对象引用，默认 `TileType.Empty`） | 引用 | `:31`、`:57-63` |
| `X/Y/Z` | `int` | 三维坐标；`Down()` = Z+1，`Up()` = Z-1 | 值 | `:114-118`、`:510-518` |
| `Room` | `Room` | 所属房间；`World.FillTilesArray` 设为 `RoomManager.OutsideRoom`（id 0） | 引用 | `:70`、`World.cs:484` |
| `Furniture` | `Furniture` | 多格家具的每一格都指向同一实例 | 引用 | `:75`、`:206-229` |
| `Inventory` | `Inventory` | 该格地面上的堆叠物（可为空） | 引用 | `:68`、`:263-301` |
| `Characters` | `List<Character>` | 当前站在此格的角色 | 引用列表 | `:43`、`:72`、`:177-196` |
| `Utilities` | `Dictionary<string, Utility>` | 按 `utility.Type` 键，一格可叠多种管线 | 哈希字典 | `:45`、`:81` |
| `ReservedAsWorkSpotBy` | `HashSet<Furniture>` | 被哪些家具预留为工作点（不可在其上再建） | 哈希集合 | `:46`、`:65`、`World.cs:215-233` |
| `PendingBuildJobs` | `HashSet<Job>` | 该格待建任务（防冲突占位，作者 FIXME 自评“terrible”） | 哈希集合 | `:47`、`:110-112` |
| `WalkCount` | `int` | 被踩踏次数，驱动地面磨损贴图（10/30 阈值） | 值 | `:78`、`:560-570`、`TileSpriteController.cs:81-98` |
| `MovementModifier` | `float` | 移动修正，默认 1 | 值 | `:44`、`:120` |
| `TileChanged` / `TileTypeChanged` | `event Action<Tile>` | 模型变更通知 → 视图/寻路 | 委托 | `:51-54`、`World.cs:578-603` |

派生公式：
- `PathfindingCost`（`Tile.cs:88-108`）：若 `Type.BaseMovementCost`、`Type.PathfindingWeight` 或家具对应项任一为 0 → 0（不可通行）；否则 `TileType.PathfindingWeight × TileType.BaseMovementCost × Furniture.PathfindingWeight × Furniture.MovementCost + TileType.PathfindingModifier + Furniture.PathfindingModifier`（无家具时去掉两项家具因子）。
- `MovementCost`（`Tile.cs:122-130`）：`Type.BaseMovementCost × MovementModifier × (Furniture != null ? Furniture.MovementCost : 1)`。

### A.2 `Furniture`（`Assets/Scripts/Models/Buildable/Furniture.cs`）

| 字段/属性 | 类型 | 语义/来源 | 锚点 |
|---|---|---|---|
| `Type` | `string` | 原型键（XML `type`） | `:279`、`:678` |
| `Tile` | `Tile` | 基准格（多格家具底左格） | `:272`、`:437` |
| `Width/Height` | `int` | 占地格数；`SetRotation` 在 90/270 度时交换 | `:308-313`、`:1289-1299` |
| `Rotation` | `float` | 旋转角 | `:323` |
| `MovementCost` | `float` | 0 = 不可通行，1 = 正常 | `:298`、`:690-693` |
| `RoomEnclosure` | `bool` | 是否封闭房间（墙/门/气闸/气泵/通风口） | `:303`、`:718-721` |
| `PathfindingWeight/Modifier` | `float` | 寻路乘/加因子（默认 1 / 0） | `:79-80`、`:187-193` |
| `typeTags` | `HashSet<string>` | 标签（Wall/Door/Generator/Storage/OutdoorOnly/Non-deconstructible/Non-buildable…） | `:50`、`:686-689`、`:1070-1073` |
| `Parameters` | `Parameter` | 字符串参数树（XML `<Params>`） | `:75`、`:370`、`:769-771` |
| `components` | `HashSet<BuildableComponent>` | 组件集合（Power/Fluid/Gas/Workshop/Visuals） | `:45`、`:87`、`:780-788` |
| `orderActions` | `Dictionary<string, OrderAction>` | 键为 `Build/Deconstruct/Uninstall/Mine` | `:47`、`:88`、`:789-796` |
| `Jobs` | `BuildableJobs` | 该家具的任务列表与工作点偏移 | `:76`、`:375` |
| `EventActions` | `EventActions` | 事件名→脚本函数名列表 | `:72`、`:226` |
| `Animation` | `FurnitureAnimation` | 多状态帧动画 | `:365`、`:1417-1440` |
| `ReplaceableFurniture` | `List<string>` | 可被本家具替换的旧家具标签（`CanReplaceFurniture typeTag`） | `:38`、`:286-289`、`:722-724` |
| `LinksToNeighbour` | `string` | 邻接拼图前缀（墙/仓储） | `:339`、`:714-717` |
| `DragType` | `string` | 建造拖拽方式 `single/area/path` | `:345`、`:729-732` |
| `IsOperating` | `bool` | 组件 `CanFunction` 全部通过才 true；变化触发 `IsOperatingChanged` | `:242-259`、`:509-564` |
| `Requirements` | `BuildableComponent.Requirements` | `[Flags]` 缺少需求（Power/Production/Gas/Fluid）用于图标 | `:401`、`:511-531` |
| `Health` | `HealthSystem` | 生命值；**拷贝构造共享引用** | `:57`、`:109`、`:406-417` |
| `IsBeingDestroyed` | `bool` | 拆除中的标记 | `:380`、`:975` |
| `health` / `prevUpdatePowerOn` | 私有 | 健康与上一次供电状态 | `:57`、`:60` |

### A.3 `Job`（`Assets/Scripts/Models/Job/Job.cs`）与 `RequestedItem`

| 字段/属性 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `tile` | `Tile` | 工作目标瓦片（可为 null） | `:26`、`:66` |
| `buildablePrototype` | `IBuildable` | 施工完成后要放置的原型 | `:28`、`BuildModeController.cs:183-185` |
| `buildable` | `IBuildable` | 拥有此任务的已放置对象（Lua 用 `job.buildable`） | `:31`、`BuildableJobs.cs:182` |
| `RequestedItems` | `Dictionary<string, RequestedItem>` | 类型→需求（Min/Max） | `:161`、`:80-89` |
| `DeliveredItems` | `Dictionary<string, Inventory>` | 类型→已送达堆 | `:164`、`:80` |
| `acceptsAny` | `bool` | 任一需求即可（仓储） | `:46`、`:362-375` |
| `adjacent` | `bool` | 可在相邻格执行 | `:38`、`Deconstruct.cs:66` |
| `canTakeFromStockpile` | `bool` | 是否允许从仓储家具取货 | `:33`、`Inventory.cs:249-258` |
| `JobTime` / `jobTimeRequired` | `float` | 剩余/原始工时（秒） | `:48`、`:199-203`、`:305-332` |
| `jobRepeats` | `bool` | 完成后重置 `JobTime += jobTimeRequired` | `:50`、`:320-332` |
| `Priority` | `JobPriority` | `High=0, Medium=1, Low=2` | `:153-158`、`:205-209` |
| `IsNeed` / `Critical` | `bool` | 需求类任务：中止后不入队 | `:179-189`、`JobState.cs:112-115` |
| `OrderName` | `string` | 订单名（用于去重/识别） | `:171` |
| `CharsCantReach` | `List<Character>` | 到不了此任务的角色 | `:57`、`:225-231` |
| `jobWorkedLua` / `jobCompletedLua` | `List<string>` | Lua 回调名列表 | `:52-55`、`:263-281` |
| `OnJobCompleted/OnJobStopped/OnJobWorked` | `event Action<Job>` | 生命周期回调 | `:146-151` |

`RequestedItem`（`Assets/Scripts/Models/Job/RequestedItem.cs`）：`Type`、`MinAmountRequested`、`MaxAmountRequested`（`:43-47`）；`AmountDesired(inv)=Max - inv.StackSize`（`:64-72`）；`AmountNeeded(inv)=max(Min - inv.StackSize, 0)`（`:74-82`）。

### A.4 `Character` / `State`（`Assets/Scripts/Models/Character/Character.cs`、`State/*.cs`）

| 字段/属性 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `name` | `string` | 随机名字（`CharacterNameManager.GetNewName`） | `:36`、`CharacterManager.cs:57` |
| `currTile`（`CurrTile`） | `Tile` | 当前格，setter 维护 `Tile.Characters` | `:53`、`:177-196` |
| `TileOffset` | `Vector3` | 移动插值偏移 | `:117`、`:132-162`、`MoveState.cs:98-101` |
| `inventory` | `Inventory` | 携带物（单种堆叠） | `:39`、`InventoryManager.cs:173-209` |
| `Needs` | `Need[]` | 按 `PrototypeManager.Need` 克隆的数组 | `:114`、`:548-558` |
| `stats` | `Dictionary<string, Stat>` | 6 项属性，随机 1~20 | `:50`、`:560-575` |
| `health` | `HealthSystem` | 初始 `50 + Constitution×5` | `:69`、`:586` |
| `speed` | `float`（`baseSpeed=5`） | `base + 0.3·base·(Dexterity-10)/10` | `:65-66`、`:580-583` |
| `state` | `State` | 当前链头状态 | `:81`、`:308-321` |
| `globalStates` | `List<State>` | 每帧必跑（`NeedState`） | `:84`、`:104-107` |
| `stateQueue` | `Queue<State>` | 待执行状态 | `:87`、`:303-306` |
| `MyJob` | `Job`（只读） | 沿 `NextState` 链找 `JobState` | `:199-211`、`:525-539` |

`State` 基类（`State.cs:14-61`）：`Name`、`NextState`、`Enter/Update/Exit/Interrupt/Finished`；`Character.EveryFrameUpdate` 顺序见 `Character.cs:326-364`。

### A.5 `Room` / `AtmosphereComponent` / `TemperatureDiffusion`

| 类.字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Room.tiles` | `List<Tile>` | 房间内瓦片 | `Room.cs:22` |
| `Room.Atmosphere` | `AtmosphereComponent` | 气体与内能 | `Room.cs:27`、`:51` |
| `Room.RoomBehaviors` | `Dictionary<string, RoomBehavior>` | 键为行为 `Type`（如 `airlock`） | `Room.cs:29`、`:49` |
| `Room.ID` | `int` | `RoomManager.GetRoomID`（List 下标） | `Room.cs:32-38`、`RoomManager.cs:117-120` |
| `AtmosphereComponent.gasses` | `Dictionary<string,float>` | 气体名→总量 | `AtmosphereComponent.cs:21` |
| `TotalGas` / `ThermalEnergy` | `float` | 总质量 / 内能 | `:23-28`、`:30-32` |
| `TemperatureDiffusion.diffusion` | `Dictionary<Room, Dictionary<Room,float>>` | 房间对→传热系数 | `TemperatureDiffusion.cs:21` |
| `sinksAndSources` | `List<Furniture>` | 热源家具 | `:22`、`:51-67` |
| `recomputeOnNextUpdate` | `bool` | 扩散矩阵脏标记 | `:23`、`:131-143` |

### A.6 组件：`PowerConnection` / `FluidConnection` / `GasConnection` / `Workshop` / `BuildableComponent`

| 类.字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `BuildableComponent.Type` | `string` | 组件注册名（如 `PowerConnection`） | `BuildableComponent.cs:64` |
| `Requirements Needs` | `[Flags]` | None/Power/Production/Gas/Fluid | `:44-52`、`:67-73` |
| `ParentFurniture` / `FurnitureParams` | `Furniture` / `Parameter` | 宿主家具与参数访问器 | `:100-106` |
| `PowerConnection.Provides/Requires` | `Info` | `Rate/Capacity/CapacityThresholds/CanUseVariableEfficiency` | `:119-125`、`:388-401` |
| `StoredAmount` | `float` | 储能（写 `pow_accumulator_charge` 并计算档位索引） | `:131-150` |
| `IsProducer/IsConsumer/IsStorage` | `bool` | 由 Provides/Requires 推导 | `:192-205` |
| `FluidConnection.SubType` | `string` | `FluidType`（如 water） | `:126-136` |
| `GasConnection.Provides/Requires` | `List<GasInfo>` | `{Gas, Rate, MinLimit, MaxLimit}` | `:33-43`、`:111-138` |
| `Workshop.PossibleProductions` | `List<ProductionChain>` | 多配方 | `:102-104`、`:577-587` |
| `ProductionChain.Input/Output` | `List<Item>` | 槽位相对坐标 + 数量 + `HasHopper` | `:561-587` |
| `Workshop.CurrentProcessingTime` 等 | `Parameter` | 状态寄存在家具参数 | `:40-96`、`:591-627` |

### A.7 `Grid` / `PowerNetwork` / `FluidNetwork`（`Assets/Scripts/UtilityNetwork/`）

| 字段/属性 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Grid.connections` | `HashSet<IPluggable>` | 接入本网的组件 | `Grid.cs:19` |
| `Grid.IsOperating/Efficiency` | `bool/float` | Tick 结果 | `:32`、`:53`、`:263` |
| `Grid.UtilityType/SubType` | `string` | 网络类型与子类型 | `:55-57`、`:63-83` |
| `PowerNetwork.powerGrids` | `HashSet<Grid>` | 全部电网 | `PowerNetwork.cs:17` |
| `secondsToTick` / `secondsPassed` | `float` | 1 秒节流 | `:18-19`、`:173-183` |
| `PowerConnection` 关键参数名 | 常量 | `pow_accumulator_charge/pow_accumulator_index/pow_is_running/pow_is_connected/pow_efficiency/pow_out_needed` | `PowerConnection.cs:399-404` |
| `FluidConnection` 参数名 | 常量 | `fluid_stored_amount/fluid_storage_index/fluid_is_running` | `FluidConnection.cs:307-309` |
| `Workshop` 参数名 | 常量 | `cur_processing_time/max_processing_time/cur_processed_inv/workshop_is_running/cur_production_chain/input_hauling_job_count/has_all_needed_input_inv` | `Workshop.cs:594-600` |

### A.8 存档 JSON 结构（`World.ToJson`，`World.cs:308-329`；示例见 `Assets/StreamingAssets/WorldGen/DefaultStartArea.sav:1-40`）

| 键 | 子结构 | 说明 | 锚点 |
|---|---|---|---|
| `Seed` | int | 世界种子 | `World.cs:311` |
| `RandomState` | JSON | `UnityEngine.Random.state`（经 `JsonUtility`） | `:293-306`、`:312` |
| `Width/Height/Depth` | 字符串数字 | 读档 `(int)` 转换 | `:313-318`、`:346-348` |
| `Rooms` | `[{气体名: 量}]` | 每房气体总量（不含室外房） | `RoomManager.cs:408-432`、`Room.cs:176-195` |
| `Tiles` | `[{X,Y,Z,TimesWalked,RoomID,Type}]` | 仅非 Empty | `World.cs:259-291`、`Tile.cs:573-596` |
| `Inventories` | `Inventory.ToJSon` 数组 | 只存 `Tile != null` 的 | `InventoryManager.cs:310-341`、`Inventory.cs:195-227` |
| `Furnitures` | `[{X,Y,Z,Type,Rotation,Parameters?}]` | 参数可选 | `FurnitureManager.cs:196-216`、`Furniture.cs:817-842` |
| `Utilities` | `[{X,Y,Z,Type,Parameters?}]` | 同上 | `Utility.cs:663-687` |
| `RoomBehaviors` | `[{Room: ID, Behavior: Type}]` | Room 为下标 | `RoomManager.cs:434-454`、`RoomBehavior.cs:408-414` |
| `Characters` | `[{Name,X,Y,Z,Needs,Colors,Stats?,Inventories?}]` | `Stats` 实际写空 | `CharacterManager.cs:108-160`、`Character.cs:371-408` |
| `CameraData` | X/Y/Z/ZoomLevel/ZLevel/Presets | 相机位置 | `CameraData.cs:27-69` |
| `Skybox` | string | 材质名 | `World.cs:324`、`:490-531` |
| `Wallet` | 币种余额 | `Wallet.ToJson` | `World.cs:325` |
| `Time` | float | `GameTime` | `TimeManager.cs:332-345` |
| `Scheduler` | `[{Name,Cooldown,TimeToWait,RepeatsForever,RepeatsLeft}]` | 仅 `IsSaveable` | `Scheduler.cs:194-233`、`ScheduledEvent.cs:281-291` |

## B. 关键常量与参数表

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| `FramesInSlowUpdateCycle` | 10 | `TimeManager.cs:19` | 慢更桶数/周期 |
| `GameTickPerSecond` | 5 | `TimeManager.cs:21` | 定频 0.2 游戏秒 |
| `RealTimeToWorldTimeFactor` | 90 | `TimeManager.cs:23` | 世界秒/游戏秒 |
| `possibleTimeScales` | 0.1/0.5/1/2/4/8 | `TimeManager.cs:30` | 默认下标 2（`:47`） |
| `WorldTime` | 1 季=15 天；起始年 2999 | `WorldTime.cs:18-19`、`:24` | `SecondsPerYear` 计算有误（`:25`） |
| 默认新建世界 | 100×100×5 | `WorldController.cs:236-238` | `Settings.json` 默认 101×101 |
| `PowerNetwork.secondsToTick` / `FluidNetwork.secondsToTick` | 1.0 s | `PowerNetwork.cs:18`、`FluidNetwork.cs:18` | 由定频 tick 以 0.2s 步长驱动 |
| `OverlayMap.updateInterval` | 5 s（实时） | `OverlayMap.cs:33` | 覆盖层纹理重烘焙 |
| `HeadlineGenerator.MinInterval/MaxInterval` | 50 / 100 s | `HeadlineGenerator.cs:17-18` | 随机新闻 |
| `AutosaveInterval` / `AutosaveFiles` | 10 分钟 / 5 个 | `Settings.json`；`AutosaveManager.cs:37-44`、`:99` | `SettingsKeyHolder` 读取；≤0 禁用 |
| `Inventory.ClaimDuration` | 120 s（游戏时间） | `Inventory.cs:23` | 认领 TTL |
| `Cache.MaxCacheSize` | 20 | `Cache.cs:16` | 未接入 |
| `DevConsole.AutoclearThreshold` | 18000 | `DevConsole.cs:30` | 控制台行数上限 |
| 小行星生成 | AsteroidSize 10、Density 0.5、ResourceChance 0.15；矿权 30/20/15/35 | `default.xml:3-14` | `WorldGenerator.cs:64-66`、`:168-208` |
| 小行星生长 | `minSize=S-5`、`maxSize=S+5`、概率 `minSize/depth`、需 3 邻 | `WorldGenerator.cs:153-163`、`:175-177` | — |
| 房间拆分配气比例 | `newRoom.TileCount / (sizeOfOldRoom - 1)` | `RoomManager.cs:547-549` | — |
| 温度扩散系数 | 正对 0.5×、斜角 0.25×；室外 0.02 / 0.01 | `TemperatureDiffusion.cs:195-205` | 再乘家具 `thermal_diffusivity` |
| `thermal_diffusivity` | 墙 0.1、门 0.2、气闸门 0.15、通风口 1 | `Furniture.xml:27-29`、`:96-100`、`:168-173`、`:970-973` | 通风口未填则默认 0（`TemperatureDiffusion.cs:192`） |
| 加热参数 | heater `base_heating=50, pressure_threshold=0.5`；rtg `500 / 0.2` | `Furniture.xml:698-701`、`:1154-1157` | `TemperatureDiffusion.cs:255-271` |
| 门泄漏速率 | `dt·10·(openness+0.1)`；气闸门 `dt·10·openness` | `Furniture.lua:124-130` | 视作最多搬运气体量 |
| 门开合速度 | `dt·4` | `Furniture.lua:22-27` | — |
| 气泵默认 | `gas_throughput=1, source_pressure_limit=0, target_pressure_limit=1, flow_direction_up=1, active=true` | `Furniture.xml:912-918` | `Furniture.lua:484-530` |
| 通风口默认 | `gas_throughput=0.5, openness=1` | `Furniture.xml:965-969` | — |
| 氧需求阈值/速率 | 压力<0.15 恶化，速率 `0.3-0.3·p·5`；`GrowthRate=0.3` | `Need.lua:8-14`、`Need.xml:3-12` | — |
| 睡眠需求 | `GrowthRate=0.15`、`RestoreNeedTime=30` | `Need.xml:14-24` | 注释称一天约 1000 秒 |
| 氧气发生器 | O2 0.032/s（上限 0.2）、N2 0.128/s（上限 0.8） | `Furniture.xml:262-272` | 效率取 `pow_efficiency` |
| 氧压缩机 | `max_gas_content=5, give_threshold=0.005, take_threshold=0.01, flow_rate=0.1` | `Furniture.xml:836-840` | `Furniture.lua:443-476` |
| 反应堆 | `Provides rate=5`、`processingTime=60`、耗 1 `power_cell` | `Furniture.xml:320-402` | — |
| 蓄电池 | `Provides rate=10 capacity=50 capacityThresholds=5`、`Requires rate=5` | `Furniture.xml:520-521` | 档位 `{0,0.25,0.5,0.75,1.0}`（`Connection.cs:29`；旧类） |
| 太阳能板 | `base_output=3, efficiency=1`；`Provides rate=3` | `Furniture.xml:850-889` | Lua `SolarPanel_OnUpdate` 但 XML 中该 Action 被注释 |
| 熔炉 | 铜 2→铜板 1/3s；铁 2→钢板 1/4s；耗电 2 | `Furniture.xml:606-640` | 需 O2≥0.1（GasConnection Requires） |
| 动力电池压机 | 铀 3+钢板 2→电池 1/5s；耗电 2 | `Furniture.xml:713-761` | — |
| 气闸房要求 | 2× Pressure Door + 1× air_pump + 面积≥3 | `RoomBehavior.xml:3-21` | `RoomBehavior.cs:422-443` |
| 角色基础速度 | `baseSpeed=5` 格/秒；Dexterity ±30% | `Character.cs:66`、`:583` | — |
| 角色初始属性 | `Random.Range(1, 20)`（6 项） | `Character.cs:570` | — |
| 角色初始生命 | `50 + Constitution×5` | `Character.cs:586` | — |
| 飞船速度 | 5 格/秒；到港距离阈值 0.1 | `Ship.cs:411-416`、`:270-280` | — |
| 新船员事件 | 计时 30s；最多重复 3 次 | `GameEvent.lua:11`、`GameEvents.xml:4` | — |
| 开发商默认币 | Quill Corp Bucks 150、Inter-Galactic Credits 0 | `default.xml:16-19` | — |
| 起始房间气体（示例） | 房间 0: O2 2.6 / N2 10.4 | `DefaultStartArea.sav:4-8` | — |
| 测试规模 | 17 个测试文件 / 约 145 处 [Test]/[TestCase] | `Assets/Editor/UnitTests/**` | `rg -c` 统计 |
| 寻路室外边代价 | 10 | `Path_RoomGraph.cs:100-103` | 避免频繁出基地 |
| `Pathfinder.RoomHeuristic` | 非室外=房间瓦片数；室外=W·H·D | `Pathfinder.cs:284-287` | — |
| `HaulState` 搬运 Job 默认工时 | 0.4 s（`HaulJobForInputs`）；`Build` 默认 time=1 | `Workshop.cs:479`、`Furniture.xml:13` | — |

## C. 核心算法伪代码 / 公式

### C.1 房间泛洪（气密判定）— `RoomManager.ActualFloodFill`（`RoomManager.cs:456-556`）

```
function ActualFloodFill(sourceTile, oldRoom, sizeOfOldRoom):
    if sourceTile == null: return null
    if sourceTile.Room != oldRoom: return null            # 已被别的方向认领
    if sourceTile.Furniture != null and sourceTile.Furniture.RoomEnclosure: return null
    listOfOldRooms = {}
    newRoom = new Room()
    queue = [sourceTile]; connectedToSpace = false
    while queue not empty:
        t = queue.dequeue()
        if t.Room != newRoom:
            if t.Room != null and t.Room not in listOfOldRooms:
                listOfOldRooms.add(t.Room)
                MovePercentageOfAtmosphere(t.Room.Atmosphere, newRoom.Atmosphere, 1.0)   # 临时全搬，用于后续按比例回分
            newRoom.AssignTile(t)
            for n in t.GetNeighbours(diagOkay=false, vertOkay=true):
                if n == null or n.HasClearLineToBottom():      # Empty 且向下直通底 → 漏向太空
                    connectedToSpace = true
                else if n.Room != newRoom and (n.Furniture == null or not n.Furniture.RoomEnclosure):
                    queue.enqueue(n)
    if connectedToSpace:
        newRoom.ReturnTilesToOutsideRoom(); return null
    if oldRoom != null:
        ratio = oldRoom.IsOutsideRoom() ? 0 : newRoom.TileCount / (sizeOfOldRoom - 1)
        MovePercentageOfAtmosphere(oldRoom.Atmosphere, newRoom.Atmosphere, ratio)
    Add(newRoom); return newRoom
```

触发点：`FurnitureManager.PlaceFurniture`（若 `RoomEnclosure`，`FurnitureManager.cs:88-93`）、`Tile.SetTileType`（`Tile.cs:156-183`）、`Furniture.Uninstall/Deconstruct`、`BuildModeController` 放墙等。

复杂度：O(连通区域瓦片数 × 邻接数)，每次放置/拆除封闭家具或改变瓦片类型触发。

### C.2 气体平衡与泵送

```
// AtmosphereUtils.EqualizeRooms（AtmosphereUtils.cs:16-35）
if pressure(r1) >= pressure(r2) or r2.IsOutside(): high, low = r1, r2  else high, low = r2, r1
targetPressure = (mass(r1)+mass(r2)) / (tiles(r1)+tiles(r2))
need = (pressure(high) - targetPressure) * tiles(high)
moved = min(maxGasToMove, need)
moveGasTo(high.Atmosphere, low.Atmosphere, moved)     # 同时搬运 moved * T(high) 的内能

// AtmosphereComponent.MoveGasTo(dst, amount)（AtmosphereComponent.cs:145-176）
amount = min(this.TotalGas, amount)
dE = amount * this.temperature()
this.ThermalEnergy -= dE ; dst.ThermalEnergy += dE
for gas in this.gasNames:
    part = amount * fraction(gas)
    this.addGas(gas, -part); dst.addGas(gas, +part)
```

入口：门/气闸门/通风口 Lua 的 `Tile.EqualiseGas(leakFactor)`（`Tile.cs:306-309` → `RoomManager.EqualiseGasByTile`，`RoomManager.cs:171-194`）；气泵 Lua 直接 `sourceRoom.Atmosphere.MoveGasTo(targetRoom.Atmosphere, gas_throughput*dt)`（`Furniture.lua:521-523`）。

### C.3 温度扩散（`TemperatureDiffusion.cs`）

```
// 重建（封闭家具增删后下一 tick）：O(W·H·D)
for each tile with Furniture.RoomEnclosure:
    for each of 4 orientations (N/S/E/W):
        k += (other room is outside ? 0.02 : 0.5) * wall.thermal_diffusivity   // 正对
        k += (other room is outside ? 0.01 : 0.25) * wall.thermal_diffusivity  // 斜角（左右）
// 每个定频 tick（World.TickFixedFrequency，dt=TotalDeltaTime）：
for furn in sinksAndSources:  E(furn.room) += base_heating * clamp01(P / pressure_threshold) * dt
for (r1, r2, k) in diffusion:
    dT = T(r1) - T(r2)
    if dT > 0:
        e = k * dT * sqrt(P1) * sqrt(P2) * dt
        E(r1) -= e ; E(r2) += e
// 温度由 T = ThermalEnergy / TotalGas 导出，ChangeEnergy 以 -ThermalEnergy 为下限
```

说明：源码 `AddDiffusionFromSource` 传入的 `neighbours[5]`（SE）与 `neighbours[6]`（SW）对应 `Tile.GetNeighbours(true,false,true)` 的索引定义，与“N 行的左右斜角应为 NW/NE”不一致，属可疑实现（`TemperatureDiffusion.cs:161-166` 对照 `Tile.cs:367-381`）[推断]。

### C.4 电网 `Grid.Tick`（`Grid.cs:162-264`）

```
stableProd = Σ OutputRate  for conn where IsProducer and AllRequirementsFulfilled
stableCons = Σ InputRate   for conn where IsConsumer and AllRequirementsFulfilled and not InputCanVary
varyCons   = Σ InputRate   for conn where IsConsumer and AllRequirementsFulfilled and InputCanVary
level = stableProd - stableCons - varyCons
if stableProd > 0 and level == 0: IsOperating = true; return
if level < 0:
    for conn where OutputCanVary: conn.OutputIsNeeded = true         # 请求按需发电
else:
    lvl = level
    for conn where IsProducer and OutputCanVary and OutputIsNeeded and AllRequirementsFulfilled:
        lvl -= conn.OutputRate
        if lvl >= 0: conn.OutputIsNeeded = false
if level > 0: FillStorage(level)      # 储能按 InputRate 与剩余容量充电
else:         EmptyStorage(level)     # 储能按 OutputRate 放电直到补平缺口
Efficiency = 1
if level < 0 and varyCons > 0:
    withoutVary = level + varyCons
    Efficiency = withoutVary > 0 ? clamp(withoutVary / varyCons, 0, 1) : 0
    if Efficiency > 0: level = 0
IsOperating = (level >= 0 and Efficiency == 1)
```

每 `secondsToTick=1.0` 游戏秒执行一次（`PowerNetwork.Update`，`PowerNetwork.cs:173-183`），由 `World.TickFixedFrequency` 以 0.2s 累计步长驱动。`Utility.UpdateGrid` 通过邻接电缆 BFS 传播 `Grid` 引用完成并网（`Utility.cs:598-660`）。

### C.5 任务派工与 Haul 决策

```
// JobQueue.Enqueue(job)（JobQueue.cs:47-94）
if job.JobTime < 0: job.DoWork(0); return
if job.RequestedItems.Count > 0 and job.GetFirstFulfillableInventoryRequirement() == null:
    waiting[missingKey].add(job); return            # missingKey = job.acceptsAny ? "*" : firstDesired.Type
if job.tile != null and not job.tile.IsReachableFromAnyNeighbor(true): unreachable.enqueue(job); return
if job.CharsCantReach.Count == characters.Count: unreachable.enqueue(job); return
jobQueue.add(job.Priority, job)                     # SortedList + DuplicateKeyComparer(equal→-1)

// JobQueue.GetJob(character)（现状，含缺陷；正确写法为先匹配后移除）
for i in 0..jobQueue.Count-1:
    job = jobQueue[i]; jobQueue.RemoveAt(i)         # ← 缺陷：先移除
    if job.IsRequiredInventoriesAvailable() and job.tile.IsReachableFromAnyNeighbor(true):
        if character in job.CharsCantReach: reinsert(job); continue
        if job.RequestedItems.Count > 0 and not job.CanGetToInventory(character):
            job.AddCharCantReach(character); reinsert(job); continue
        return job
return null

// HaulState.NextAction()（HaulState.cs:110-145）
if noMoreMaterialFound and carrying: return atJobSite ? DropOff : Deliver
if carrying and job.AmountDesiredOfInventoryType(carried.Type) == 0: return Dump
if not carrying: return tileHasJobWantedInventory ? Pickup : Find
if amountWanted <= carrying or no space: return atJobSite ? DropOff : Deliver
else: return tileHasJobWantedInventory ? Pickup : Find
```

### C.6 寻路 A*（`Path_AStar.cs:36-135`，`Path_TileGraph.cs:71-101`）

```
openSet = priorityQueue([start: 0]); g[start] = 0; f[start] = heuristic(start)
while openSet not empty:
    cur = openSet.dequeue()
    if isGoal(cur): reconstruct(cameFrom, cur); return path
    closed.add(cur)
    for edge in cur.edges:                               # 边=可走邻居，weight=neighbor.PathfindingCost
        nb = edge.node
        if nb in closed: continue
        tentative = g[cur] + nb.PathfindingCost * Dist_between(cur, nb)
        if nb in openSet and tentative >= g[nb]: continue
        cameFrom[nb] = cur; g[nb] = tentative
        f[nb] = g[nb] + heuristic(nb.data)
        openSet.enqueueOrUpdate(nb, f[nb])
// Dist_between: 正交=1，对角=1.41421356237，垂直=1（Path_AStar.cs:208-236）
// 两级：Pathfinder.FindPathTo(Inventory|Furniture) 先用 RoomPath_AStar（房间图边权 1，室外边 10），
//      再在目标房间枚举候选取距出口最近者，最后 FindPathToTile 做瓦片 A*
```

### C.7 世界生成数量公式（`WorldGenerator.cs:64-66`）

```
V = (4/3)·π·min(AsteroidSize, H)·min(AsteroidSize, W)·min(AsteroidSize, D)
N = int( (W·H·D) / V · AsteroidDensity ) × U(0.6, 1.4)
```

代入 `default.xml`（S=10, Density=0.5, W=H=100, D=5）得 V≈2094、N≈7–17 [推断]。

## D. 端到端调用链

### D.1 链 1：玩家下达“建墙”→ 房间/温度/寻路/渲染/存档全部更新

| 步骤 | 触发/动作 | 位置 |
|---|---|---|
| 1 输入 | `TimeManager.Update → EveryFrameNotModal` → `MouseController.Update()`（构造时订阅，`MouseController.cs:61`） | `TimeManager.cs:193-196`、`MouseController.cs:120-140` |
| 2 订单 | 鼠标点击/拖拽 → `BuildModeController.DoBuild(tile)`；`BuildMode.FURNITURE` 校验放置合法/工作点空闲/无冲突 | `MouseController.cs:432-449`、`BuildModeController.cs:134-146` |
| 3 生成 Job | `proto.GetOrderAction<Build>().CreateJob(tile, "steel_wall")` → `Job(JobTime=1, RequestedItems=steel_plate×5, Priority=High)`；绑定 `OnJobCompleted += ConstructJobCompleted`；登记 `PendingBuildJobs` 与 `ReserveTileAsWorkSpot`；入队 | `Build.cs:54-72`、`BuildModeController.cs:155-221`、`JobQueue.cs:47-94` |
| 4 派工 | 某角色 `EveryFrameUpdate` → 空闲 → `jobQueue.GetJob(character)` 命中 → `SetState(new JobState(this, job))` | `Character.cs:334-354`、`JobQueue.cs:114-153` |
| 5 备料 | `JobState.Update`：`MaterialNeedsMet()==false` → `SetState(new HaulState(...))` → `FindMaterial` 寻最近库存（房间图+瓦片图）→ `inv.Claim(character, amount)` → `MoveState` → `PickupMaterial`（`InventoryManager.PlaceInventory(character, tileInv, amount)`）→ `DeliverMaterial` → `DropOffmaterial`（`PlaceInventory(Job, character)`）→ `Job.DoWork(0)` | `JobState.cs:44-55`、`HaulState.cs:50-106`、`InventoryManager.cs:145-209` |
| 6 施工 | `JobState`：材料齐且到点（`Job.IsTileAtJobSite`）→ 每帧 `Job.DoWork(dt)` 扣 `JobTime` → 归零 → 触发 `OnJobCompleted` | `JobState.cs:56-86`、`Job.cs:284-334` |
| 7 落成 | `FurnitureManager.ConstructJobCompleted` → `UnreserveTileAsWorkSpot` → `PlaceFurniture(furn, tile)` → `Furniture.PlaceInstance`（克隆、`tile.PlaceFurniture`、组件 `Initialize`、Lua `OnInstall`） | `FurnitureManager.cs:106-121`、`Furniture.cs:427-483` |
| 8 环境/寻路 | 因 `RoomEnclosure`：`RoomManager.DoRoomFloodFill(tile, true)`（可能拆房 + 按比例分气）并 `jobQueue.ReevaluateReachability()`；`World.OnFurnitureCreated` 因 `MovementCost!=1`（墙为 0）局部重建寻路图；`TemperatureDiffusion` 收到 `Created` 置脏，下一 tick 重算矩阵（墙 `thermal_diffusivity=0.1`）；`Tile` 类型变更触发 `TileTypeChanged` → 寻路图重建该格与 `Down()` | `FurnitureManager.cs:88-93`、`RoomManager.cs:203-389`、`World.cs:560-575`、`TemperatureDiffusion.cs:131-143`、`World.cs:589-603` |
| 9 视图 | `FurnitureManager.Created` → `FurnitureSpriteController.OnCreated` 建 GameObject、绑定 `Changed/Removed/IsOperatingChanged`；`Changed` 时按 8 邻拼接 `steel_wall_<后缀>` 选贴图；`TileSpriteController` 收到 `OnTileTypeChanged` | `FurnitureSpriteController.cs:123-253`、`TileSpriteController.cs:64-108` |
| 10 存档 | `AutosaveManager` 由 `Scheduler` 定时触发 → `WorldController.SaveWorld(path)`：`World.ToJson()`（含 `Furnitures/Tiles/Rooms/...`）→ 新线程 `SaveWorldToHdd` 写 JSON | `AutosaveManager.cs:85-119`、`WorldController.cs:192-231`、`World.cs:308-329` |

### D.2 链 2：一个 tick 内的环境循环（气闸 → 气泵 → 温度）

1. 玩家在气闸门旁按右键/角色经过：`MoveState` 询问 `nextTile.IsEnterable()` → `Furniture.IsEnterable()` → Lua `IsEnterable_AirlockDoor(furniture)`（`MoveState.cs:38-45`、`Tile.cs:543-558`、`Furniture.cs:619-628`、`Furniture.lua:46-111`）。
2. Lua 比较两侧房间压力（`Room.GetGasPressure`），压差 >0.005 时调用 `insideRoom.RoomBehaviors["roombehavior_airlock"].CallEventAction("PumpIn"/"PumpOut", outsidePressure)`（`Furniture.lua:85-108`）。
3. `CallEventAction` → `EventActions.Trigger("PumpIn", this, params)` → `FunctionsManager.RoomBehavior.CallWithInstance(["PumpIn_Airlock"], roomBehavior, targetPressure)`（`RoomBehavior.cs:416-420`、`EventAction.cs:102-111`）→ `PumpIn_Airlock` 设置每个受控气泵 `source_pressure_limit=0`、`target_pressure_limit=targetPressure`、`active=true`、流向（`RoomBehavior.lua:48-61`）。
4. 气泵的 `OnUpdate`（慢更，每 10 帧带累计 dt）执行 `AirPump_OnUpdate` → `sourceRoom.Atmosphere.MoveGasTo(targetRoom.Atmosphere, gas_throughput*dt)`（`Furniture.lua:484-530`）。
5. `World.TickFixedFrequency`（每 0.2 游戏秒）→ `TemperatureDiffusion.Update(dt)`：若期间发生房间拆分/合并导致脏标记，先 `RecomputeDiffusion`；随后按 `E = k·ΔT·√P1·√P2·dt` 传热、按热源参数加能（`World.cs:548-554`、`TemperatureDiffusion.cs:228-271`）。
6. 压力达到容差后门 `openness` 经 `OnUpdate_Door` 开到 1，`IsEnterable_AirlockDoor` 返回 `ENTERABILITY_YES(0)`，`MoveState` 放行，同时 `OnUpdate_Leak_Airlock` 在门开后 `EqualiseGas(dt·10·openness)` 继续平衡（`Furniture.lua:21-39`、`:124-130`）。

## E. 证据锚点索引（符号 + 路径:行号）

> 全部为本次实际读取验证过的位置（相对 `repos/10-project-porcupine/`）。

| # | 符号 | 路径:行号 | 证明内容 |
|---:|---|---|---|
| 1 | `GameController.Update` | `Assets/Scripts/Controllers/GameController.cs:81-84` | 唯一主循环入口调用 `TimeManager.Update` |
| 2 | `TimeManager.Update` | `Assets/Scripts/Models/Time/TimeManager.cs:175-221` | 5 相位事件与定频 tick |
| 3 | `TimeManager.ProcessUpdatables` | `Assets/Scripts/Models/Time/TimeManager.cs:223-250` | 10 桶慢更与累计 deltaTime |
| 4 | `TimeManager.GameTickPerSecond/FramesInSlowUpdateCycle/RealTimeToWorldTimeFactor` | `Assets/Scripts/Models/Time/TimeManager.cs:19-23` | 常量 5/10/90 |
| 5 | `World.AddEventListeners` | `Assets/Scripts/Models/Area/World.cs:175-179` | 订阅 `EveryFrameUnpaused/FixedFrequencyUnpaused` |
| 6 | `World.TickFixedFrequency` | `Assets/Scripts/Models/Area/World.cs:548-554` | 温度/电网/液网定频更新 |
| 7 | `World.ToJson` | `Assets/Scripts/Models/Area/World.cs:308-329` | 存档键清单 |
| 8 | `World.ReadJson` | `Assets/Scripts/Models/Area/World.cs:337-366` | 读档顺序与缺失字段兼容 |
| 9 | `World.ResizeWorld` | `Assets/Scripts/Models/Area/World.cs:373-434` | 不支持缩小；平移旧瓦片 |
| 10 | `WorldGenerator.Generate` | `Assets/Scripts/Models/Area/WorldGenerator.cs:46-74` | 小行星数量公式 |
| 11 | `WorldGenerator.GeneratePoints` | `Assets/Scripts/Models/Area/WorldGenerator.cs:91-138`（`:116`） | 最远点采样与循环变量缺陷 |
| 12 | `WorldGenerator.GrowAsteroid` | `Assets/Scripts/Models/Area/WorldGenerator.cs:150-166` | 生长概率 `minSize/depth` |
| 13 | `WorldGenerator.PlaceAsteroidChunk` | `Assets/Scripts/Models/Area/WorldGenerator.cs:168-208` | 需 3 邻居、`astro_wall`、矿类赋值 |
| 14 | `RoomManager.ActualFloodFill` | `Assets/Scripts/Models/Area/RoomManager.cs:456-556` | 房间 BFS 与漏气判定 |
| 15 | `RoomManager.DoRoomFloodFill` | `Assets/Scripts/Models/Area/RoomManager.cs:203-389` | 拆分/合并入口 |
| 16 | `RoomManager.EqualiseGasByTile` | `Assets/Scripts/Models/Area/RoomManager.cs:171-194` | 门泄漏与 TODO |
| 17 | `AtmosphereComponent.MoveGasTo` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:145-176` | 气体与内能同步搬运 |
| 18 | `AtmosphereComponent.GetTemperature` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:202-211` | `T = ThermalEnergy/TotalGas` |
| 19 | `AtmosphereUtils.EqualizeRooms` | `Assets/Scripts/Utilities/AtmosphereUtils.cs:16-35` | 目标压力与搬运量公式 |
| 20 | `TemperatureDiffusion.RecomputeDiffusion` | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:145-179` | 房间热导矩阵构建 |
| 21 | `TemperatureDiffusion.UpdateTemperature` | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228-253` | `k·ΔT·√P1·√P2·dt` 公式 |
| 22 | `TemperatureDiffusion.GenerateHeatFromFurniture` | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:255-271` | 热源效率公式 |
| 23 | `Tile.PathfindingCost` | `Assets/Scripts/Models/Buildable/Tile.cs:88-108` | 寻路代价公式 |
| 24 | `Tile.SetTileType` | `Assets/Scripts/Models/Buildable/Tile.cs:156-183` | 瓦片变化触发 flood fill |
| 25 | `Tile.HasClearLineToBottom` | `Assets/Scripts/Models/Buildable/Tile.cs:473-488` | 漏气判定的核心谓词 |
| 26 | `Tile.GetNeighbours` | `Assets/Scripts/Models/Buildable/Tile.cs:367-399` | 邻接数组索引定义 |
| 27 | `Furniture.PlaceInstance` | `Assets/Scripts/Models/Buildable/Furniture.cs:427-483` | 克隆、组件初始化、`OnInstall` |
| 28 | `Furniture.FixedFrequencyUpdate` | `Assets/Scripts/Models/Buildable/Furniture.cs:509-564` | 组件 `CanFunction`→`IsOperating`→暂停/恢复任务 |
| 29 | `Furniture.ReadXmlPrototype` | `Assets/Scripts/Models/Buildable/Furniture.cs:676-805` | XML 元素与组件/订单解析 |
| 30 | `Furniture.IsValidPosition` | `Assets/Scripts/Models/Buildable/Furniture.cs:1330-1379` | 占地、替换、工作点校验 |
| 31 | `BuildableComponent.Deserialize` / `FindComponentsInAssembly` | `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:108-131`、`:304-325` | 特性反射注册 |
| 32 | `PowerConnection.CanFunction` / `Initialize` | `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:250-274`、`:341-374` | 电力组件接入与参数 |
| 33 | `GasConnection.FixedFrequencyUpdate` | `Assets/Scripts/Models/Buildable/Components/GasConnection.cs:80-104` | 按房间压力产/耗气 |
| 34 | `Workshop.FixedFrequencyUpdate` | `Assets/Scripts/Models/Buildable/Components/Workshop.cs:209-288` | 取料→加工→产出状态机 |
| 35 | `Workshop.HaulingJobForInputs` | `Assets/Scripts/Models/Buildable/Components/Workshop.cs:430-495` | 输入搬运任务生成 |
| 36 | `Grid.Tick` | `Assets/Scripts/UtilityNetwork/Grid.cs:162-264` | 电网集总平衡与储能 |
| 37 | `PowerNetwork.Update` | `Assets/Scripts/UtilityNetwork/PowerNetwork.cs:173-183` | 1 秒节流 |
| 38 | `Utility.UpdateGrid` | `Assets/Scripts/Models/Buildable/Utility.cs:598-660` | 电缆 BFS 并网 |
| 39 | `JobQueue.Enqueue` | `Assets/Scripts/Models/Job/JobQueue.cs:47-94` | 三路分流 |
| 40 | `JobQueue.GetJob` | `Assets/Scripts/Models/Job/JobQueue.cs:114-153` | 派工算法与缺陷 |
| 41 | `Job.DoWork` | `Assets/Scripts/Models/Job/Job.cs:284-334` | 工时扣减与回调 |
| 42 | `Job.MaterialNeedsMet` | `Assets/Scripts/Models/Job/Job.cs:362-375` | all/any 材料判定 |
| 43 | `DuplicateKeyComparer.Compare` | `Assets/Scripts/Utilities/DuplicateKeyComparer.cs:20-37` | SortedList 同键处理 |
| 44 | `Character.EveryFrameUpdate` | `Assets/Scripts/Models/Character/Character.cs:326-364` | 状态调度顺序 |
| 45 | `Character.UseStats` | `Assets/Scripts/Models/Character/Character.cs:580-587` | 速度/生命派生 |
| 46 | `State.Finished` | `Assets/Scripts/State/State.cs:57-61` | 链式状态切换 |
| 47 | `JobState.Update` | `Assets/Scripts/State/JobState.cs:34-87` | 搬料/移动/施工决策 |
| 48 | `HaulState.NextAction` | `Assets/Scripts/State/HaulState.cs:110-145` | 五子动作决策表 |
| 49 | `MoveState.Update` | `Assets/Scripts/State/MoveState.cs:36-102` | 移动插值与门/墙处理 |
| 50 | `NeedState.Update` | `Assets/Scripts/State/NeedState.cs:19-47` | 需求阈值分支死代码 |
| 51 | `Inventory.AvailableInventory/Claim` | `Assets/Scripts/Models/Inventory/Inventory.cs:102-164` | 120 秒认领 TTL |
| 52 | `InventoryManager.PlaceInventory(Job, Character)` | `Assets/Scripts/Models/Inventory/InventoryManager.cs:145-171` | 送达材料计入任务 |
| 53 | `Pathfinder.FindPathToInventory` | `Assets/Scripts/Pathfinding/Pathfinder.cs:74-135` | 房间级→瓦片级两阶段寻路 |
| 54 | `Path_AStar` 构造 | `Assets/Scripts/Pathfinding/Path_AStar.cs:36-135` | A* 主循环与惰性建图 |
| 55 | `Path_RoomGraph.GenerateEdgesOutside` | `Assets/Scripts/Pathfinding/Path_RoomGraph.cs:81-110` | 室外边权 10 |
| 56 | `ModsManager.LoadTextFile` | `Assets/Scripts/Models/InputOutput/ModsManager.cs:204-221` | 基础+Mod 同名追加 |
| 57 | `PrototypeMap.LoadPrototypes` | `Assets/Scripts/Models/Prototypes/PrototypeMap.cs:147-190` | XML 加载与覆盖 |
| 58 | `LuaFunctions` 构造 | `Assets/Scripts/Models/Functions/LuaFunctions.cs:19-47` | MoonSharp 全局类型注册 |
| 59 | `CSharpFunctions.LoadScript` | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:63-114` | Mono.CSharp 运行时编译 |
| 60 | `EventActions.Trigger` | `Assets/Scripts/Models/Events/EventAction.cs:102-111` | 按类型名路由脚本 |
| 61 | `Parameter.ToJson` | `Assets/Scripts/Models/Functions/Parameter.cs:242-255` | 只输出首键缺陷 |
| 62 | `Scheduler.Update` | `Assets/Scripts/Models/Scheduler/Scheduler.cs:164-184` | 事件推进与每帧清理 |
| 63 | `ScheduledEvent.Update` | `Assets/Scripts/Models/Scheduler/ScheduledEvent.cs:223-232` | `while` 多次触发 |
| 64 | `GameEvent.Update` | `Assets/Scripts/Models/Events/GameEvent.cs:95-109` | 前置条件计数执行 |
| 65 | `AutosaveManager.DoAutosave` | `Assets/Scripts/Models/Events/AutosaveManager.cs:85-119` | 定时存档/轮转覆盖 |
| 66 | `RoomBehavior.Control` | `Assets/Scripts/Models/Area/RoomBehavior.cs:387-406` | 收集受控家具 |
| 67 | `BuildModeController.DoBuild` | `Assets/Scripts/Controllers/InputOutput/BuildModeController.cs:122-368` | 六种建造模式分支 |
| 68 | `TileSpriteController.OnChanged` | `Assets/Scripts/Controllers/Sprites/TileSpriteController.cs:64-108` | 磨损贴图阈值 |
| 69 | `FurnitureSpriteController.GetSpriteForFurniture` | `Assets/Scripts/Controllers/Sprites/FurnitureSpriteController.cs:75-112` | 邻居后缀拼图 |
| 70 | `OverlayMap.SetOverlay` / `GenerateTexture` | `Assets/Scripts/UI/Overlay/OverlayMap.cs:253-305`、`:470-500` | Lua 每格求值烘焙纹理 |
| 71 | `SpritenameAnimation.SetProgressValue` | `Assets/Scripts/Models/Animation/SpritenameAnimation.cs:79-88` | 值驱动帧 |
| 72 | `Ship.UnwrapAtBerth/Wrap` | `Assets/Scripts/Models/Ships/Ship.cs:289-333` | 模板瞬间写入/撤销 |
| 73 | `OrderAction.Deserialize` | `Assets/Scripts/Models/OrderActions/OrderAction.cs:37-60` | 订单特性反射 |
| 74 | `WorldGenerator.ReadXML` | `Assets/Scripts/Models/Area/WorldGenerator.cs:210-278` | 世界生成配置解析 |
| 75 | `DefaultStartArea.sav` | `Assets/StreamingAssets/WorldGen/DefaultStartArea.sav:1-40` | 存档/模板同构证据 |
| 76 | `Furniture.lua` 气闸函数 | `Assets/StreamingAssets/LUA/Furniture.lua:46-130` | 压力锁/气闸/泄漏 Lua 逻辑 |
| 77 | `Furniture.lua` 气泵/通风口 | `Assets/StreamingAssets/LUA/Furniture.lua:484-563` | 气体搬运 Lua 实现 |
| 78 | `Furniture.lua` 仓储/采矿/培养舱 | `Assets/StreamingAssets/LUA/Furniture.lua:160-237`、`:252-290`、`:377-407`、`:634-680` | Lua 创建 Job 与生产回调 |
| 79 | `RoomBehavior.lua` | `Assets/StreamingAssets/LUA/RoomBehavior.lua:14-71` | 气闸控制脚本 |
| 80 | `Need.lua` | `Assets/StreamingAssets/LUA/Need.lua:8-14` | 氧需求公式 |
| 81 | `Overlay.lua` | `Assets/StreamingAssets/LUA/Overlay.lua:6-58` | 覆盖层求值函数 |
| 82 | `Furniture.xml` 氧发生器 | `Assets/StreamingAssets/Data/Furniture.xml:199-276` | 组件组合范式 |
| 83 | `Furniture.xml` 反应堆 | `Assets/StreamingAssets/Data/Furniture.xml:320-402` | 工坊+电力按需发电 |
| 84 | `Furniture.xml` 加热器/氧压缩机/气泵/蓄电池/RTG | `Assets/StreamingAssets/Data/Furniture.xml:673-712`、`:798-848`、`:891-987`、`:1019-1066`、`:1123-1163` | 设备参数 |
| 85 | `RoomBehavior.xml` | `Assets/StreamingAssets/Data/RoomBehavior.xml:3-21` | airlock 需求与事件 |
| 86 | `Overlay.xml` | `Assets/StreamingAssets/Data/Overlay.xml:9-16` | 8 个覆盖层函数映射 |
| 87 | `ModsManager.LoadMainSceneFiles` | `Assets/Scripts/Models/InputOutput/ModsManager.cs:68-103` | 主场景脚本/原型清单 |
| 88 | `WorldController.SaveWorld` | `Assets/Scripts/Controllers/WorldController.cs:192-215` | 后台线程写盘 |
| 89 | `GameEventManager` 构造 | `Assets/Scripts/Models/Events/GameEventManager.cs:19-25` | 只克隆第 0 个事件 |
| 90 | `HeadlineGenerator.OnUpdatedHeadline` | `Assets/Scripts/Models/Events/HeadlineGenerator.cs:51-67` | 随机下标越界风险 |

## F. 项目专有术语 / 枚举速查

| 术语/枚举 | 含义 | 定义/示例 |
|---|---|---|
| `TileType` | 瓦片类型原型（`empty`/`floor`/`ladder`） | `TileType.cs`；`Tiles.xml` |
| `EnclosesRooms` / `RoomEnclosure` | 家具是否阻断房间泛洪（墙/门/气闸门/气泵/通风口） | `Furniture.cs:718-721` |
| `RoomBehavior` | 绑定到房间的脚本化行为（如 `airlock`） | `RoomBehavior.cs`；`RoomBehavior.xml` |
| `Furniture` / `Utility` | 铺在瓦片上的家具（占格、可多格）/ 管线（电缆、液管） | `Furniture.cs`、`Utility.cs` |
| `BuildableComponent` | 家具的可组合能力组件 | `BuildableComponent.cs`、`Components/` |
| `PowerConnection` / `FluidConnection` / `GasConnection` / `Workshop` / `Visuals` | 五种组件类型名（XML `<Component type="...">`） | `Furniture.xml` |
| `OrderAction` | 订单策略（`Build`/`Deconstruct`/`Uninstall`/`Mine`） | `OrderActions/` |
| `JobPriority` | `High=0, Medium=1, Low=2` | `Job.cs:153-158` |
| `RequestedItem` | 任务材料需求 `{Type, Min, Max}` | `RequestedItem.cs` |
| `JobQueue` | 全局任务队列（优先级 + 等待材料 + 不可达） | `JobQueue.cs` |
| `Enterability` | `Yes=0, Never=1, Soon=2`（Lua 中 `ENTERABILITY_*` 常量，`Furniture.lua:11-14`） | `Tile.cs:20-25` |
| `State` 子类 | `JobState/HaulState/MoveState/IdleState/DumpState/NeedState` | `State/*.cs` |
| `IUpdatable` | 可注册到 `TimeManager` 的 fast/slow 更新对象 | `IUpdatable.cs` |
| `IPrototypable` | 可从 XML 读取原型的类型契约（`Type` + `ReadXmlPrototype`） | `IPrototypable.cs:11-23` |
| `PrototypeMap<T>` | 原型字典（`Add` 覆盖并警告） | `PrototypeMap.cs` |
| `Functions` / `FunctionsManager` | 脚本函数命名空间集合（Furniture/Utility/RoomBehavior/Need/GameEvent/TileType/Quest/ScheduledEvent/Overlay/DevConsole/SettingsMenu/PerformanceHUD 等） | `FunctionsManager.cs:15-32` |
| `EventActions` | 事件名 → 脚本函数名列表 | `EventAction.cs` |
| `Parameter` | 字符串值参数树（`Params/Param`） | `Parameter.cs` |
| `Grid` / `PowerNetwork` / `FluidNetwork` | 电网/液网的连通分量与全网平衡 | `UtilityNetwork/` |
| `Scheduler` / `ScheduledEvent` | 基于游戏时间的定时事件 | `Scheduler/` |
| `GameEvent` / `HeadlineGenerator` | 剧本事件 / 随机新闻 | `Models/Events/` |
| `Trader` / `Ship` / `Berth` | 贸易飞船原型与停靠点（`berth` 家具） | `Trader.xml`、`Ships.xml`、`Furniture.lua:601-624` |
| `ModsManager` | Mod 目录加载器（`StreamingAssets/Data/Mods`） | `ModsManager.cs` |
| `DeveloperMode` | 开发者模式：建造即时完成、解锁调试工具 | `SettingsKeyHolder.DeveloperMode`、`BuildModeController.cs:188-191` |
| `Overlay` | 数据覆盖层（oxygen/room/power/temperature/power_network/fluid_network/debug_*） | `Overlay.xml` |
| `Requires` 标志 | `None/Power=1/Production=2/Gas=4/Fluid=8` | `BuildableComponent.cs:44-52` |
| `ConditionType` | `IsGreaterThanZero/IsLessThanOne/IsZero/IsTrue/IsFalse` | `BuildableComponent.cs:54-61` |
| `Farm`/`RimWorld` 类比 | 家具=建筑；Job=工作；Character=殖民者；Room=房间；Overlay=数据视图 | — |

## G. 未验证项与待核验清单

1. **静态阅读未运行**：所有缺陷（`JobQueue.GetJob` 丢任务、`Parameter.ToJson` 丢键、`NeedState` 死分支、`TemperatureDiffusion` 邻居下标、`WorldGenerator.GeneratePoints` 退化、`PrioritizeJob` 重复占用、`Workshop` 空引用等）均为代码推理，未在 Unity 内复现；标 `[推断]` 条目需运行时确认。
2. **Unity 场景/Inspector 接线**：`_World.unity` 只做了关键词检索；`WorldController`/`GameController` 的字段（各 Controller/SpriteController 引用）如何挂载、`MouseController` 等是否在 `Start()` 中全部实例化（从代码看是）无法静态确认场景中是否另有预制体组件。
3. **`TemperatureDiffusion.AddDiffusionFromSource` 的邻居索引**：`Tile.GetNeighbours(true,false,true)` 返回 `[0]=N,[1]=E,[2]=S,[3]=W,[4]=NE,[5]=SE,[6]=SW,[7]=NW,[8]=up,[9]=down`（`Tile.cs:367-381`）；调用 `AddDiffusionFromSource(wall, tile.North(), neighbours[5], tile.South(), neighbours[6])`（`:163`）意图疑似是“围绕墙的四条对角”，但是否为作者有意（东南/西南）需运行色图 `debug_thermal_diffusivity` 核验。
4. **`EqualiseGasByTile` 的室外泄漏**：`RoomManager.cs:176-178` 的注释与 `World.FillTilesArray` 把 `Room` 设为 `OutsideRoom` 对象不一致；室外房间 `TileCount` 可能为 0 或为归还瓦片数，`EqualizeRooms` 的 `|| room2.IsOutsideRoom()` 分支在室外房 `TileCount==0` 时目标压力计算会除零（`AtmosphereUtils.cs:30`）[推断：需验证默认起始存档是否将所有与太空连接瓦片归还 OutsideRoom]。
5. **`RoomManager.DoRoomFloodFill` 的 stale data**：源码自认 `FIXME: find a better way to do this since right now it requires using stale data`（`RoomManager.cs:222-224`、`298-301`）；多次隔墙/拆墙是否产生错误日志或气体分配误差需运行测试。
6. **`RoomBehavior.Update` 与 `QuestController.Update` 无调用点**：`rg` 验证全库未发现调用；若未来有人在 Unity 场景/Inspector 手动挂载则可能被调用（场景未完全解析）。
7. **`Workshop.CanFunction` 的 `HaulConditions` 分支** 在 `RunConditions == null` 时可能空引用（`Workshop.cs:188-191`）；在默认 `Furniture.xml` 中带 `HaulConditions` 的家具是否同时都带 `RunConditions`（如 `fission_reactor` 有）决定了是否当前不触发；需要全 XML 扫描确认（仅见 `fission_reactor` 定义 HaulConditions，且它有 RunConditions）。
8. **未读子系统**：见 `READING_LOG.md` 的“未读文件与原因”（UI 对话框、命令实现、本地化下载器、部分 UI 控制器、第三方工具类）。
9. **外部资料未采集**：本报告未联网抓取 quill18 教程视频或 Wiki 文本；README/Wiki 引用只作为背景，不作为结论依据。
10. **版本/分支**：[自述] README 声明项目已迁往 `OrderOfThePurcupine/ProjectPorcupine`（`README.md:3`，实际 URL 为 `OrderOfThePorcupine`）；本报告只覆盖 `TeamPorcupine/ProjectPorcupine` 的本地快照（commit `6625ffe7...`，2017-11-19），不覆盖迁移后或其它 fork（含任务书提到的“分叉 11”）的差异。
11. **性能数字**：仓库无基准/Profiler 数据；报告中所有“成本/瓶颈”均为复杂度分析，非实测。
12. **测试覆盖盲区**：现有 17 个测试文件主要覆盖 `AtmosphereComponent`、`PowerGrid/PowerNetwork`、`Scheduler/ScheduledEvent`、`BuildableComponent` XML/JSON、`Parameter` 读写、`HeadlineGenerator`、`OrderAction`、`WorldGenerator` 序列化、`CSharp/Lua Functions`；未见覆盖 `JobQueue.GetJob`、`RoomManager.DoRoomFloodFill`、`TemperatureDiffusion`、`Parameter.ToJson` 多键、`Character` 存档往返的测试（`rg` 测试名可核）。

## H. 数据文件与原型速查（中文说明）

| 文件/原型 | 类型 | 关键字段/组件 | 中文说明与用途 | 锚点 |
|---|---|---|---|---|
| `steel_wall` | Furniture | `MovementCost=0`、`EnclosesRooms`、`thermal_diffusivity=0.1`、Build/Deconstruct | 最基础的封闭墙，阻挡移动与气体并保温，拆/建有材料返还 | `Furniture.xml:3-39` |
| `door` | Furniture | `PathfindingModifier=1.5`、`openness/is_opening/thermal_diffusivity=0.2`、`OnFastUpdate/OnUpdate`、`IsEnterable` | 普通门：可开关、随开度漏气并向两侧房间平衡气体与热量 | `Furniture.xml:41-107` |
| `airlock_door` | Furniture | `pressure_locked`、`OnFastUpdate/OnUpdate`、右键切换压力锁 | 气闸门：压力锁定时比较两侧压力并经 RoomBehavior 驱动气泵，压差归零才开门 | `Furniture.xml:109-175` |
| `stockpile` | Furniture | `TypeTag=Storage`、`OnUpdate="Stockpile_UpdateAction"`、`DragType=area` | 仓储格：Lua 周期创建“把任意可存物搬来”的低优先级任务，`acceptsAny=true`、`canTakeFromStockpile=false` | `Furniture.xml:177-197`、`Furniture.lua:160-237` |
| `oxygen_generator` | Furniture | Power(1,可变效率)+Fluid(1)+Gas(O2/N2 产出)+Visuals | 耗电耗水产氧产氮的 2×2 发生器，受供电效率影响产气速率 | `Furniture.xml:199-276` |
| `mining_drone_station` | Furniture | 3×2、Power(1)、`mine_type` 参数、工作点/输出点偏移、右键切换矿种 | 无人采矿站：Lua 生成重复任务，完成后在输出格放 2 单位矿石 | `Furniture.xml:278-318`、`Furniture.lua:252-304` |
| `fission_reactor` | Furniture | Workshop(耗 1 电池/60s → 5 电力/秒) + Power(Provides 5, 条件 pow_out_needed) | 裂变反应堆：只在电网需要时发电（`OutputIsNeeded` 条件） | `Furniture.xml:320-402` |
| `water_generator` | Furniture | Workshop(冰→水，耗 1 冰) + Fluid(Provides water 5) | 融冰产水机，加工中才出水 | `Furniture.xml:409-481` |
| `water_tank` | Furniture | Fluid(Provides 10, capacity 50, 5 档阈值)；动画按液位取帧 | 储水罐，值驱动动画显示 0/25/50/75/100% | `Furniture.xml:483-531` |
| `cloning_pod` | Furniture | 2×2、Power(1)、`CloningPod_UpdateAction`、输出点偏移 | 培养舱：10 秒任务完成后在输出格生成新角色并自动拆除自身 | `Furniture.xml:533-580`、`Furniture.lua:377-407` |
| `metal_smelter` | Furniture | 3×3、Power(2, 可变)、Gas 需 O2≥0.1、Workshop(铜/铁两种配方) | 熔炉：多配方，可在右键菜单切换；输入/输出槽位贴在家具周围 | `Furniture.xml:582-671` |
| `heater` | Furniture | 无组件仅 Power(4)；`base_heating=50`、`pressure_threshold=0.5`；`OnInstall/OnUninstall` | 加热器：安装时注册到温度系统，按房间压力比例输出热量 | `Furniture.xml:673-712`、`Furniture.lua:430-441` |
| `power_cell_press` | Furniture | 2×2、Workshop(铀 3+钢 2 → 电池 1，5s)、Power(2, 可变) | 电池压机：为反应堆生产燃料，进度显示由 C# 热脚本提供 | `Furniture.xml:713-761` |
| `small_landing_pad` | Furniture | 3×3、`OutdoorOnly`、右键“呼叫商船”（DevMode） | 小型停泊坪：开发期用于测试贸易飞船 | `Furniture.xml:763-796`、`Furniture.lua:425-428` |
| `oxygen_compressor` | Furniture | `max_gas_content=5`、`give_threshold=0.005`、`take_threshold=0.01`、`flow_rate=0.1`；`OnUpdate/OnPowerOff` | 氧气压缩机：房间氧压过低时放氧，过高时吸氧储存，断电损失一半存量 | `Furniture.xml:798-848`、`Furniture.lua:443-476` |
| `solar_panel` | Furniture | 2×3、`OutdoorOnly`、`CanRotate`、Power(Provides 3) | 太阳能板：只能在室外，提供恒定 3 电力（Lua 调速回调在 XML 中被注释） | `Furniture.xml:850-889` |
| `air_pump` | Furniture | 1×1、`EnclosesRooms`、`MovementCost=0`、Power(1)、`gas_throughput=1`、`OnUpdate` | 气泵：占用墙面位置，按方向把气体从高压房间搬到低压房间，可右键翻转 | `Furniture.xml:891-937`、`Furniture.lua:484-530` |
| `vent` | Furniture | 1×1、`EnclosesRooms`、`gas_throughput=0.5`、`openness=1`、`thermal_diffusivity=1` | 通风口：按开度平衡所在瓦片相邻房间的气体，可右键开关 | `Furniture.xml:939-987`、`Furniture.lua:560-584` |
| `simple_bed` | Furniture | `comfort=0.5`、可旋转、无组件 | 床：睡眠需求的恢复家具（需求系统当前未接线） | `Furniture.xml:989-1017` |
| `accumulator` | Furniture | Power(Provides 10, capacity 50, Requires 5)，按电量档位播放动画 | 蓄电池：放电给电网、有盈余时充电，5 档贴图显示电量 | `Furniture.xml:1019-1066`、`Furniture.lua:595-599` |
| `mine` | Furniture | `ore_type` 参数、`OreMine_CreateMiningJob` | 矿脉：右键“采矿”生成任务，采完后在格上放 10 个矿石并拆除矿脉 | `Furniture.xml:1068-1090`、`Furniture.lua:634-680` |
| `berth` | Furniture | 3×1、`occupied` 参数、`OnUpdate="Berth_TestSummoning"` | 泊位：测试用，空闲时自动召唤 `essentia` 飞船停靠，占用时遣返 | `Furniture.xml:1092-1121`、`Furniture.lua:601-624` |
| `rtg` | Furniture | Power(Provides 2)、`base_heating=500`、`pressure_threshold=0.2`、`OnInstall/OnUninstall` | 放射性同位素热电机：不耗燃料发电并大量产热，安装时注册热源 | `Furniture.xml:1123-1163`、`Furniture.lua:681-690` |
| `astro_wall` | Furniture | `Non-buildable`、`Non-deconstructible`、`DoesntNeedFloor`、`EnclosesRooms`、`ore_type`、`OverlaySpriteName=source_type`、`Mine` 订单 | 小行星原生岩壁：由世界生成器放置，可被开采；按 `ore_type`/`source_type` 选外观叠层 | `Furniture.xml:1165-1190`、`WorldGenerator.cs:168-208` |
| `power_cable` / `fluid_pipe` | Utility | `TypeTag=Power/Fluid`、Build/Deconstruct 订单 | 电缆与液管：铺在瓦片上，邻接同类自动并网，同格家具组件自动插入 | `Utility.xml:3-37`、`Utility.cs:598-660` |
| `empty` / `floor` / `ladder` | TileType | `BaseMovementCost` 1/1/1.5；`BuildingJob jobTime` 0/0.1/0.5；ladder 耗 1 钢板并校验 `CanBuildHere_Ladder` | 瓦片类型：只有非 Empty 瓦片参与房间判定；梯子只能建在室外（连通上下层） | `Tiles.xml:4-36`、`Tiles.lua:9-11` |
| `oxygen` / `sleep` | Need | `GrowthRate 0.3/0.15`、`RestoreNeedFurnitureType oxygen_generator/simple_bed` | 需求原型：每帧按速率增长，100 触发 `OnEmptyNeed`；氧气由 Lua 按房间压力改写 | `Need.xml:3-24`、`Need.lua:8-14` |
| `airlock` | RoomBehavior | 需 2×Pressure Door + 1×air_pump + 面积≥3；事件 OnControl/PumpIn/PumpOut/PumpOff | 气闸房间行为：把门锁压力、设泵方向与压力上下限，配合两侧压差自动抽/充气 | `RoomBehavior.xml:3-21`、`RoomBehavior.lua:14-71` |
| `NewCrewMember` | GameEvent | `Repeats MaxRepeats=3`、Precondition/OnExecute Lua | 剧本事件：计时 30 秒后在世界中心生成一名新船员 | `GameEvents.xml:3-7`、`GameEvent.lua:8-21` |

## I. 关键公式/阈值汇总补编

- **移动与路径代价**：`PathfindingCost = (TileType.PathfindingWeight × TileType.BaseMovementCost) × (Furniture.PathfindingWeight × Furniture.MovementCost) + TileType.PathfindingModifier + Furniture.PathfindingModifier`；若任一乘数为 0 则整体为 0（不可通行）（`Tile.cs:88-108`）。角色移动速度 `speed / nextTile.MovementCost` 格/秒（`MoveState.cs:48`）。
- **角色属性派生**：`speed = baseSpeed + 0.3 × baseSpeed × (Dexterity − 10) / 10`（`baseSpeed=5`）；`MaxHealth = 50 + Constitution × 5`（`Character.cs:580-587`）。
- **需求衰减/恢复**：`Amount += GrowthRate × deltaTime`（默认）或 Lua `OnUpdate_Oxygen`：`p < 0.15` 时 `Amount += (0.3 − 0.3·p·5)·dt`，否则 `Amount −= GrowthRate·dt`；`Amount` 夹在 `[0,100]`（`Need.cs:54-65`、`Need.lua:8-14`）。
- **门开合**：`openness += dt × 4`（打开中），`openness −= dt × 4`（关闭中），夹在 `[0,1]`；动画帧 `Round((frameCount−1) × openness)`（`Furniture.lua:21-39`、`SpritenameAnimation.cs:79-88`）。
- **泄漏**：门每次慢更 `maxGasToMove = dt × 10 × (openness + 0.1)`；气闸门 `dt × 10 × openness`；通风口 `dt × gas_throughput × openness`（`Furniture.lua:124-130`、`:560-563`）。
- **气泵**：搬运量 `gas_throughput × dt`，条件 `Psource > source_pressure_limit && Ptarget < target_pressure_limit`（默认 0 / 1）（`Furniture.lua:518-524`、`Furniture.xml:912-918`）。
- **氧压缩机**：每秒 `flow_rate × dt` 的 O2 被 `CreateGas`/`DestroyGas` 于所在房间，阈值 `give_threshold=0.005`、`take_threshold=0.01`，容量 `max_gas_content=5`；断电 `OnPowerOff` 丢弃存量一半（`Furniture.lua:443-476`、`Furniture.xml:836-840`）。
- **加热**：`E += base_heating × clamp01(P / pressure_threshold) × dt`（heater 50/0.5，rtg 500/0.2）（`TemperatureDiffusion.cs:255-271`、`Furniture.xml:698-701`、`:1154-1157`）。
- **气体混合**：`targetP = (m1+m2)/(t1+t2)`，`moved = min(maxGasToMove, (P_high − targetP) × t_high)`；若 `moved ≤ 0` 则不移动（`AtmosphereUtils.cs:16-35`）。
- **房间拆分分气**：`ratio = newRoom.TileCount / (sizeOfOldRoom − 1)`，室外房比例 0（`RoomManager.cs:541-550`）。
- **飞船移动**：`Position += clampMagnitude(destination − position, 5 × dt)`；到港判定距离 `< 0.1`（`Ship.cs:270-280`、`:411-416`）。
- **宇宙历法**：`WorldTime.Seconds = GameTime × 90`；`Days = Seconds / 86400`；`Quarters = Days / 15`；`Year = Quarters / 4 + 2999`（`TimeManager.cs:23`、`WorldTime.cs:18-25`、`:227-249`）。
- **小行星生成**：见 §C.7；种子=`Random.Range(int.MinValue, int.MaxValue)` 或 `SceneController.Seed`（`World.cs:53-59`）。

## J. 两段关键源码原文摘录（用于对照，不抄）

**（1）房间气体与内能搬运（`Assets/Scripts/Models/Area/AtmosphereComponent.cs:145-176`）**

```csharp
public void MoveGasTo(AtmosphereComponent destination, float amount)
{
    if (destination == null) { /* log error */ return; }
    if (amount < 0 || float.IsNaN(amount)) { /* log error */ return; }
    amount = Mathf.Min(this.TotalGas, amount);
    float thermalDelta = amount * this.GetTemperature();
    this.ThermalEnergy -= thermalDelta;
    destination.ThermalEnergy += thermalDelta;
    foreach (var gasName in this.GetGasNames())
    {
        float partialAmount = amount * GetGasFraction(gasName);
        this.ChangeGas(gasName, -partialAmount);
        destination.ChangeGas(gasName, partialAmount);
    }
}
```

**（2）家具抗击断电：`IsOperating` 与任务暂停（`Assets/Scripts/Models/Buildable/Furniture.cs:509-548` 节选）**

```csharp
public void FixedFrequencyUpdate(float deltaTime)
{
    bool canFunction = true;
    BuildableComponent.Requirements newRequirements = BuildableComponent.Requirements.None;
    foreach (BuildableComponent component in components)
    {
        bool componentCanFunction = component.CanFunction();
        canFunction &= componentCanFunction;
        if (!componentCanFunction) newRequirements |= component.Needs;
    }
    if (Requirements != newRequirements) { Requirements = newRequirements; OnIsOperatingChanged(this); }
    IsOperating = canFunction;
    if (canFunction == false)
    {
        if (prevUpdatePowerOn) EventActions.Trigger("OnPowerOff", this, deltaTime);
        Jobs.PauseAll();
        prevUpdatePowerOn = false;
        return;
    }
    prevUpdatePowerOn = true;
    Jobs.ResumeAll();
    if (EventActions != null) EventActions.Trigger("OnUpdate", this, deltaTime);
    foreach (BuildableComponent component in components) component.FixedFrequencyUpdate(deltaTime);
    if (Animation != null) Animation.Update(deltaTime);
}
```

两段代码分别代表项目最干净的设计（守恒量搬运）与最典型的“组件聚合—状态派生—任务联动”链路，适合在自研项目中作为接口原型参考。
