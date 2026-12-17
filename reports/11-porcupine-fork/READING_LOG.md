# 11-porcupine-fork 逐文件精读台账（READING_LOG）

> 阅读方式：`全文` = 用 Read 工具分段读完整文件（或 cat -n 完整输出）；`分段` = 读关键区间；`检索` = 用 grep/rg 定位片段。行数为 `wc -l`/Read 得到的当前快照行数。所有路径相对 `repos/11-porcupine-fork/`。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `Assets/Scripts/Controllers/GameController.cs` | 96 | 全文 | 入口/时钟 | 全局唯一 `Update` 调 `TimeManager.Instance.Update(Time.deltaTime)`；`IsPaused = TimeManager.IsPaused || IsModal`；`DontDestroyOnLoad` 单例 | `GameController.cs:17,26-37,52-62,71-74` |
| `Assets/Scripts/Controllers/WorldController.cs` | 286 | 全文 | 场景装配/存档 | `OnEnable` 初始化系统并 `new ModsManager()`+`Settings.LoadSettings`；`Start` 创建 7 个 SpriteController 与输入/事件控制器；`SaveWorld` 主线程 `ToJson` 后台线程写盘 | `WorldController.cs:79-118,120-190,205-211,230-286` |
| `Assets/Scripts/Controllers/SceneController.cs` | 113 | 全文 | 场景切换/新世界参数 | 静态 `NewWorldSize/Seed/GeneratorFile/GenerateAsteroids`；`LoadNewWorld` 切 `_World`；`CleanInstancesBeforeLoadingScene` 清 WorldController/本地化委托 | `SceneController.cs:13-53,105-113` |
| `Assets/Scripts/Models/Area/World.cs` | 672 | 全文 | 世界容器/存档/事件 | `Tile[,,] tiles` 三维数组；`ToJson/ReadJson` 完整键清单与装载顺序；`SetupWorld` 建全部 Manager；`TickEveryFrame=TickFixedFrequency` 仅更新事件/船/网络；`DetermineVisibility` BFS | `World.cs:43,51-68,209-213,350-404,474-526,576-590,641-671` |
| `Assets/Scripts/Models/Time/TimeManager.cs` | 359 | 全文 | 时间调度 | 5 tick/s、90 倍世界时间、6 档倍速；`Update` 顺序；固定频率用 `TotalDeltaTime` 累加；慢更新 10 桶轮转 `accumulatedTime.Sum()`；`RunNextFrame` | `TimeManager.cs:19-23,30-37,175-221,223-250,306-312` |
| `Assets/Scripts/Models/Time/WorldTime.cs` | 599 | 全文 | 世界历 | 仅存 `Seconds`；2999 起算、15 天/季、4 季/年；`ToString(format)` 接本地化；组件属性为值语义（需重赋值） | `WorldTime.cs:18-25,69-71,118-129,318-396` |
| `Assets/Scripts/Models/Buildable/Tile.cs` | 762 | 全文 | 瓦片/房间触发/寻路成本/气体入口 | `SetTileType` 触发 `DoRoomFloodFill(this, splitting, true)`；`GetNeighbours` 固定 10 元数组；`UpdatePathfindingCost` 公式与覆盖缺陷；`IsClippingCorner`；`CanSee` BFS | `Tile.cs:20-25,106-114,140-169,357-389,710-731,733-750` |
| `Assets/Scripts/Models/Buildable/Furniture.cs` | 1343 | 全文 | 家具/组件宿主/克隆/订单 | `FixedFrequencyUpdate` 聚合组件 `CanFunction/Needs`→`OnPowerOff`/`PauseAll`→`OnUpdate`→组件更新→动画；`ReadJsonPrototype` 解析全部字段与组件；`Uninstall/Deconstruct` 清理链；`IsValidPosition` | `Furniture.cs:94-162,385-391,508-563,675-747,821-988,1260-1309` |
| `Assets/Scripts/Models/Buildable/FurnitureManager.cs` | 231 | 全文 | 家具管理 | `PlaceFurniture` 后注册快/慢更新与房间洪水填充；`RequiresFastUpdate/RequiresSlowUpdate` 来源；`FromJson` 关闭洪水填充 | `FurnitureManager.cs:45-101,205-230` |
| `Assets/Scripts/Models/Job/Job.cs` | 737 | 全文 | 任务模型 | `RequestedItems`(min,max) + `DeliveredItems`；`DoWork` 先触发 worked 回调再扣时间；`MaterialNeedsMet/CanJobRun/Suspend*`；`jobCompletedLua=other.jobWorkedLua` 缺陷 | `Job.cs:66-167,324-376,443-480,672-737` |
| `Assets/Scripts/Models/Job/JobManager.cs` | 180 | 全文 | 任务队列/选活 | 按 `JobCategory` 分桶 `HashSet<Job>`；`GetJob` 两遍扫（优先级过滤+`FindMinPathTime` 取最近）；`Enqueue` 负时长立即完成 | `JobManager.cs:18-32,46-71,76-155` |
| `Assets/Scripts/Models/Job/JobCategory.cs` | 80 | 全文 | 职业类别原型 | `type/hidden/localizationName` JSON 原型；`IsHidden` 控制 UI | `JobCategory.cs:40-46,68-74` |
| `Assets/Scripts/Models/Job/Need.cs` | 196 | 全文 | 需求 | `Amount` 0–100；`GrowthRate`；阈值 100/90/75/50 事件；`CompleteJobNorm`(减100)/`Crit`(减1/4) | `Need.cs:101-144,170-178,185-194` |
| `Assets/Scripts/Models/Job/RequestedItem.cs` | 83 | 全文 | 材料请求 | `AmountNeeded=Max(Min-stack,0)`、`AmountDesired=Max-stack` | `RequestedItem.cs:54-82` |
| `Assets/Scripts/Models/Character/Character.cs` | 588 | 全文 | 角色/状态机宿主 | `EveryFrameUpdate` 全局状态→取任务→当前状态→动画；`stateQueue/globalStates`；`LoadStats/UseStats`（Dex→速度、Con→生命）；`ToJSON` | `Character.cs:42-95,195-207,263-361,552-586` |
| `Assets/Scripts/Models/Character/CharacterManager.cs` | 186 | 全文 | 角色管理/存档 | `Create` 注册 `RegisterFastUpdate`；`GetFromID` 线性；`FromJson` 不恢复 ID | `CharacterManager.cs:45-70,87-90,124-184` |
| `Assets/Scripts/State/State.cs` | 84 | 全文 | 状态基类 | `Enter/Exit/Interrupt/Finished`；`NextState` 链；`StateStack()` 调试 | `State.cs:13-84` |
| `Assets/Scripts/State/JobState.cs` | 155 | 全文 | 任务状态 | 材料不足→HaulState；不在工位→MoveState；否则 `DoWork`；`AbandonJob` 回队；订阅 `OnJobCompleted/OnJobStopped` | `JobState.cs:20-153` |
| `Assets/Scripts/State/MoveState.cs` | 166 | 全文 | 移动状态 | `distThisFrame=speed/MovementCost*dt`；`Enterable.Soon` 等待、`Never` 提前 `Finished`；`Interrupt` 释放 Claim | `MoveState.cs:35-165` |
| `Assets/Scripts/State/HaulState.cs` | 146 | 全文 | 搬运状态 | 5 动作枚举；`NextAction()` 决策树；`FindMaterial` 房间图寻路 + `Claim`；`DropOffmaterial` `PlaceInventory(Job, character)`+`DoWork(0)` | `HaulState.cs:16-23,37-144` |
| `Assets/Scripts/State/IdleState.cs` | 53 | 全文 | 空闲状态 | 随机 0.2–2 s 后随机 4 邻移动；不可走 `SetState(null)`→当帧 `NullReferenceException` 风险 | `IdleState.cs:23-51` |
| `Assets/Scripts/State/DumpState.cs` | 56 | 全文 | 丢弃状态 | 当前格可堆则放下；否则 `FindPathToDumpInventory` | `DumpState.cs:22-53` |
| `Assets/Scripts/State/NeedState.cs` | 48 | 全文 | 需求全局状态 | `needPercent/biggestNeed` 从未赋值 → 需求任务分支恒假（核心缺陷） | `NeedState.cs:19-47` |
| `Assets/Scripts/Pathfinding/Pathfinder.cs` | 479 | 全文 | 寻路入口 | `FindPath/FindMinPathTime/FindPathToTile/FindPathToInventory/FindPathToFurniture/IsRoomReachable/FindNearestRoom`；启发式与目标评估器 | `Pathfinder.cs:43-144,198-246,357-391,453-462` |
| `Assets/Scripts/Pathfinding/Path_AStar.cs` | 268 | 全文 | 单格 A* | `PathfindingPriorityQueue`；`maxPathTime` 早停；`Dist_between` 正交/对角/垂直；`Reconstruct_path` | `Path_AStar.cs:29-136,212-267` |
| `Assets/Scripts/Pathfinding/RoomPath_AStar.cs` | 213 | 全文 | 房间 A* | 与单格 A* 复制同构；`tentative_g = g + costEstimate(neighbor)`（把房间大小当边权） | `RoomPath_AStar.cs:31-129` |
| `Assets/Scripts/Pathfinding/Path_TileGraph.cs` | 102 | 全文 | 瓦片寻路图 | 全瓦片节点；`RegenerateGraphAtTile` 局部重建；`IsClippingCorner` 过滤 | `Path_TileGraph.cs:18-101` |
| `Assets/Scripts/Pathfinding/Path_RoomGraph.cs` | 110 | 全文 | 房间寻路图 | 门为边 cost=1；外部房间边 cost=10 | `Path_RoomGraph.cs:55-110` |
| `Assets/Scripts/Models/Area/RoomManager.cs` | 591 | 全文 | 房间管理/洪水填充 | `DoRoomFloodFill` 三分支；`ActualFloodFill` 穿墙检查+气体按面积比例迁移；`EqualiseGasByTile`；`OutsideRoom` ID 0 | `RoomManager.cs:25-34,181-204,213-423,490-590` |
| `Assets/Scripts/Models/Area/Room.cs` | 276 | 全文 | 房间 | `ID=IndexOf` O(n)；`FindExits/FindExitBetween/GetNeighbours/GetBoundaryTiles` 缓存；`DesignateRoomBehavior` | `Room.cs:34-63,133-181,204-227,242-269` |
| `Assets/Scripts/Models/Area/RoomBehavior.cs` | 438 | 全文 | 房间行为 | `Requirements/Size` 校验；`Control` 收集 `ControlledFurniture`；`Update` 无调用者；`CallEventAction` | `RoomBehavior.cs:178-228,333-385,401-423` |
| `Assets/Scripts/Models/Area/AtmosphereComponent.cs` | 328 | 全文 | 大气模型 | `gasses` 字典 + `TotalGas` + `ThermalEnergy`；`ChangeGas/MoveGasTo/CreateGas/DestroyGas`；`ChangeEnergy` 防负 | `AtmosphereComponent.cs:39-70,115-206,231-284,324-327` |
| `Assets/Scripts/Models/Area/TemperatureDiffusion.cs` | 206 | 全文 | 温度扩散 | `diffusion[R,R]` 边界重建；`AddDiffusions` 硬编码邻接映射；`UpdateTemperature` 能量公式与恒真重建条件；`GenerateHeatFromFurniture` | `TemperatureDiffusion.cs:25-94,96-205` |
| `Assets/Scripts/Models/Area/TemperatureUnit.cs` | 138 | 全文 | 温度单位 | Kelvin 存储；C/F/R 换算；`ToString(format)` | `TemperatureUnit.cs:19-81` |
| `Assets/Scripts/Utilities/AtmosphereUtils.cs` | 45 | 全文 | 气体均衡 | `EqualizeRooms` 目标压力 `(总气1+总气2)/(格1+格2)`；`MovePercentageOfAtmosphere` | `AtmosphereUtils.cs:16-45` |
| `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs` | 439 | 全文 | 组件基类 | 反射发现 `[BuildableComponentName]`；`FromJson`；`Requirements` 位标志；`AreParameterConditionsFulfilled`；`SourceDataInfo` 三选一；`ConditionsJsonConvertor` | `BuildableComponent.cs:42-59,102-151,225-258,306-327,393-437` |
| `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs` | 425 | 全文 | 电力连接组件 | 属性全部代理 `Furniture.Parameters`；`IsProducer/Consumer/Storage`；`CanFunction`/`FixedFrequencyUpdate`；`Reconnect` 沿 Utility 邻居插网 | `PowerConnection.cs:44-140,157-291,336-387` |
| `Assets/Scripts/Models/Buildable/Components/FluidConnection.cs` | 323 | 全文 | 流体连接组件 | 与电力同构；`InputCanVary/OutputCanVary/AllRequirementsFulfilled` 固定/占位 TODO；`OnReconnecting` 直接 PlugIn 为通用网络 | `FluidConnection.cs:155-186,258-297` |
| `Assets/Scripts/Models/Buildable/Components/GasConnection.cs` | 141 | 全文 | 气体连接组件 | 按房间气体压力 Min/MaxLimit 判 `CanFunction`；`CreateGas(rate*dt,0)`；Efficiency 代码注释掉 | `GasConnection.cs:58-116` |
| `Assets/Scripts/Models/Buildable/Components/Workshop.cs` | 639 | 全文 | 工坊组件 | `ProductionChain{Name,ProcessingTime,Input,Output}`；`HaulConditions` 误用 `RunConditions` 空引用风险；`HaulingJobForInputs` 创建 hauling 任务；`FixedFrequencyUpdate` 加工状态机 | `Workshop.cs:175-285,345-493` |
| `Assets/Scripts/Models/Buildable/Components/Visuals.cs` | 149 | 全文 | 视觉组件 | `UseAnimation` 按参数条件/参数值切动画；`FurnitureChanged` 重算贴图名 | `Visuals.cs:62-130` |
| `Assets/Scripts/Models/Buildable/Utility.cs` | 668 | 全文 | 公用设施 | `PlaceInstance` 通知邻接+`UpdateGrid`；`UpdateGrid` 递归合并网格+`RunNextFrame` 复位标志；`Deconstruct` 只从 PowerNetwork 移除；`SeekConnection` | `Utility.cs:218-271,356-408,551-613,641-653` |
| `Assets/Scripts/Models/Buildable/UtilityManager.cs` | 159 | 全文 | 设施管理 | `FromJson` 先 skipGridUpdate 全部放置再统一 `UpdateGrid` | `UtilityManager.cs:38-97,120-159` |
| `Assets/Scripts/UtilityNetwork/PowerNetwork.cs` | 203 | 全文 | 电力网络 | 1 秒节流 Tick；`IsConnected/HasPower/GetEfficiency`；`PlugIn` 空网新建 | `PowerNetwork.cs:17-24,41-71,146-201` |
| `Assets/Scripts/UtilityNetwork/FluidNetwork.cs` | 186 | 全文 | 流体网络 | 同构复制；`PlugIn` TODO 通用网络；`IsPluggedIn` 用 `First` 可能抛异常 | `FluidNetwork.cs:48-58,75-90,156-184` |
| `Assets/Scripts/UtilityNetwork/UtilityGrid.cs` | 342 | 全文 | 电网求解 | `Tick`：产需统计→可变生产→储能→效率→`IsOperating`；提前返回；`FillStorage/EmptyStorage/Merge/Split` | `UtilityGrid.cs:162-340` |
| `Assets/Scripts/Models/Inventory/InventoryManager.cs` | 421 | 全文 | 库存管理 | 类型→List 索引；`PlaceInventory` 系列；`CleanupInventory`；`RemoveInventoryOfType` 条件写反；`InventoryCreated` 唤醒 | `InventoryManager.cs:25-46,128-241,253-296,366-420` |
| `Assets/Scripts/Models/Inventory/Inventory.cs` | 325 | 读取前 140 行 | 库存堆 | `ClaimDuration=120` 秒；`AvailableInventory` 扣未过期 claims；`Locked`；`CanBePickedUp` | `Inventory.cs:24-27,104-160` |
| `Assets/Scripts/Models/Area/WorldGenerator.cs` | 281 | 全文 | 世界生成 | StartArea 存档作模板 + `ResizeWorld` + 小行星；`GeneratePoints` `i/k` 笔误；`GrowAsteroid` 概率 `minSize/depth`；`PlaceAsteroidChunk` 资源写参 | `WorldGenerator.cs:46-70,82-199,201-255` |
| `Assets/Scripts/Models/Prototypes/PrototypeManager.cs` | 166 | 全文 | 原型注册表 | 16 类 `PrototypeMap<T>`；`Initialize` 的 `isInitialized` 守卫 | `PrototypeManager.cs:17-165` |
| `Assets/Scripts/Models/Prototypes/PrototypeMap.cs` | 176 | 全文 | 原型容器 | `Dictionary<string,T>`；`LoadJsonPrototypes` 首键为 tag/文件名约定；`Add` 覆盖告警 | `PrototypeMap.cs:18-175` |
| `Assets/Scripts/Models/Prototypes/PrototypeReader.cs` | 133 | 全文 | 原型反序列化助手 | `ReadJson<T>` 缺省回退；`ReadOrderActions/ReadContextMenuActions/ReadAnimations` | `PrototypeReader.cs:18-132` |
| `Assets/Scripts/Models/Functions/FunctionsManager.cs` | 173 | 全文 | 脚本域 | 13 个 `Functions` 命名空间；`Get(name)` | `FunctionsManager.cs:17-172` |
| `Assets/Scripts/Models/Functions/Functions.cs` | 208 | 全文 | 脚本调用 | `FunctionsSets: List<IFunctions>` 线性查找；批量 Lua 参数复用；`CreateInstance` 按类名+参数类型名 | `Functions.cs:14-208` |
| `Assets/Scripts/Models/Functions/LuaFunctions.cs` | 155 | 全文 | Lua 后端 | MoonSharp；`UserData.RegisterAssembly`；`RegisterGlobal` 11 个类型；`DoString`；异常吞掉返回 null | `LuaFunctions.cs:15-155` |
| `Assets/Scripts/Models/Functions/CSharpFunctions.cs` | 319 | 全文 | C# 脚本后端 | `Mono.CSharp.Evaluator` 编译+空结构体链接点；反射收集 static 方法/构造器；`methods.Add` 重名会失败 | `CSharpFunctions.cs:17-319` |
| `Assets/Scripts/Models/Functions/Parameter.cs` | 244 | 全文 | 参数树 | 全字符串弱类型；缺键自动创建；`ToBool`；`ToJson` 只输出首个子键缺陷；`ChangeFloatValue` 区域性隐患 | `Parameter.cs:15-244` |
| `Assets/Scripts/Models/InputOutput/ModsManager.cs` | 359 | 全文 | Mod/原型/脚本加载 | `SetUp` 顺序；16 个 tag 处理器；`LoadTextFile` 先 base 后 Mod 目录；`LoadFunctions` 扩展名分派；`LoadPrototypes` 以文件首属性名作 tag | `ModsManager.cs:19-358` |
| `Assets/Scripts/Models/OrderActions/OrderAction.cs` | 134 | 全文 | 订单动作基类 | `[OrderActionName]` 反射；`FromJson` 读 JobCategory/JobPriority；`CheckJobFromFunction`；`CreateJob` 抽象 | `OrderAction.cs:19-133` |
| `Assets/Scripts/Models/OrderActions/Build.cs` | 63 | 全文 | 建造订单 | 默认 `Category=construct`、`Priority=Medium`；`Inventory` 表转 `RequestedItem[]` | `Build.cs:16-61` |
| `Assets/Scripts/Models/Buildable/BuildableJobs.cs` | 276 | 全文 | 家具任务挂载 | `WorkSpotOffset/InputSpotOffset/OutputSpotOffset`；`Add/CancelAll/PauseAll/ResumeAll`（PauseAll 未移出全局队列） | `BuildableJobs.cs:54-98,160-218` |
| `Assets/Scripts/Models/Scheduler/Scheduler.cs` | 281 | 全文 | 调度器 | 单例 + `EveryFrameUnpaused`；`eventsToAddNextTick` 双缓冲；`ClearFinishedEvents` 每帧 RemoveAll O(n)；`ToJson/FromJson` | `Scheduler.cs:22-280` |
| `Assets/Scripts/Models/Scheduler/ScheduledEvent.cs` | 298 | 全文 | 定时事件 | `while (TimeToWait<=0) Fire()`；`RepeatsLeft`；`LuaFunctionName` 包装委托；`SetCooldown` 折算 | `ScheduledEvent.cs:37-296` |
| `Assets/Scripts/Models/Events/GameEvent.cs` | 174 | 全文 | 游戏事件 | 前置 Lua 列表 + 执行 Lua 列表；`conditionsMet += (int)Call(...).Number`；未用 timer 自身推进 | `GameEvent.cs:96-144,158-173` |
| `Assets/Scripts/Models/Events/GameEventManager.cs` | 37 | 全文 | 事件管理 | 只加载 `PrototypeManager.GameEvent[0]` | `GameEventManager.cs:18-36` |
| `Assets/Scripts/Models/Events/EventAction.cs` | 130 | 全文 | 事件动作表 | `actionsList: Dictionary<string,List<string>>`；`Trigger` 以首参类型名路由 Functions 域 | `EventAction.cs:19-129` |
| `Assets/Scripts/Models/Events/AutosaveManager.cs` | 145 | 全文 | 自动存档 | Scheduler 重复事件；`Autosave<n>.sav` 环形覆盖；`SetAutosaveInterval` | `AutosaveManager.cs:30-144` |
| `Assets/Scripts/Models/Events/HeadlineGenerator.cs` | 88 | 全文 | 头条 | 50–100 s 随机 Scheduler 事件；`index > Count` 边界缺陷 | `HeadlineGenerator.cs:14-88` |
| `Assets/Scripts/Models/Events/Headline.cs` | 57 | 全文 | 头条原型 | 文本即 Type | `Headline.cs:15-56` |
| `Assets/Scripts/Controllers/Events/QuestController.cs` | 80 | 全文 | 任务轮询 | 5 s 节流检查已接受任务；Lua 判定目标/发奖 | `QuestController.cs:18-80` |
| `Assets/Scripts/Models/Quest/Quest.cs` | 78 | 全文 | 任务原型 | `Goals/Rewards/RequiredQuests`；可变态在原型上 | `Quest.cs:15-78` |
| `Assets/Scripts/Models/Quest/QuestGoal.cs` / `QuestReward.cs` | 33 / 33 | 全文 | 目标/奖励 | Lua 函数名 + `Parameter` 字典 | `QuestGoal.cs:15-33`、`QuestReward.cs:15-33` |
| `Assets/Scripts/Controllers/Events/TradeController.cs` | 149 | 全文 | 贸易 | 5 分钟 Scheduler 评估；`CallTradeShipTest`；`Range(0,Count-1)` 缺陷；`TrasfertTradedItems` 结算 | `TradeController.cs:29-149` |
| `Assets/Scripts/Models/Trade/TraderPrototype.cs` | 127 | 全文 | 商人原型 | `PotentialStock{Type|Category,Rarity,Min/MaxQuantity}` 概率生成；`SaleMarginMultiplier`；`Range(0,Count-1)` 名字缺陷 | `TraderPrototype.cs:16-127` |
| `Assets/Scripts/Models/Trade/Wallet.cs` | 89 | 全文 | 钱包 | 名称→Currency；`AddCurrency` 依原型 Clone；`ToJson/FromJson` | `Wallet.cs:14-88` |
| `Assets/Scripts/Models/Ships/ShipManager.cs` | 160 | 全文 | 舰船管理 | `berthShipMap`；`BerthShip/DeberthShip` 调 `UnwrapAtBerth/Wrap`；事件 `ShipCreated/Removed` | `ShipManager.cs:13-160` |
| `Assets/Scripts/Models/Ships/Ship.cs` | 497 | 前 120 行 + 检索 | 舰船实例 | `WRAPPED/UNWRAPPED`；`Update` 线性移动靠近目标；`UnwrapAtBerth/Wrap` 写/清网格；`WouldFitInBerth` | `Ship.cs:15-25,66-110,271-341` |
| `Assets/Scripts/Models/Settings/Settings.cs` | 200 | 全文 | 设置 | 静态字符串字典；默认值来自 `SettingsTemplate.json` 经 `PrototypeManager.SettingsCategories`；`LoadSettings/SaveSettings` | `Settings.cs:18-199` |
| `Assets/Scripts/Models/Settings/SettingsKeyHolder.cs` | 479 | 前 120 行 + 检索 | 设置键 | 强类型 partial 属性包装 `Settings.GetSetting/SetSetting`；`AutosaveInterval=10`、`AutosaveMaxFiles=5` 默认 | `SettingsKeyHolder.cs:9-120` |
| `Assets/Scripts/Models/Buildable/TileType.cs` | 201 | 前 130 行 | 瓦片类型 | 静态 `Empty/Floor` 从原型取；`BaseMovementCost/PathfindingWeight/Modifier/CanBuildHereLua/OrderActions` | `TileType.cs:16-130` |
| `Assets/Scripts/UI/InGameUI/DevConsole/DevConsole.cs` | 1030 | 前 260 行 + 检索 | 调试台 | `AutoclearThreshold=18000`；日志/历史/补全；`AddCommandsByReflection/AddParsersByReflection` 扫 `[Command]/[Parser]` | `DevConsole.cs:31-128,990-1012` |
| `Assets/Scripts/UI/InGameUI/DevConsole/CommandTypes/CommandBase.cs` | 217 | 全文 | 命令基类 | `RegexToStandardPattern`（`'const'`、`[x,y,z]` 语法）；`'center'/'mousePos'/'timeScale'/'pi'/'e'` 常量；`ParseArguments`；`Regex.Replace(arguments,...)` 空引用缺陷 | `CommandBase.cs:21-217` |
| `Assets/Scripts/UI/Overlay/OverlayDescriptor.cs` | 70 | 全文 | 覆盖层原型 | `ColorMapOption{Jet,Random,Palette}`；`LuaFunctionName` | `OverlayDescriptor.cs:18-69` |
| `Assets/Scripts/UI/Overlay/OverlayMap.cs` | 629 | 关键段（1-240、240-300、352-400、455-520） | 覆盖层渲染 | `SetOverlay` 包装 `valueAt` 调 Lua；`GenerateTexture` 100×100 调色板烘焙；`updateInterval=5`；颜色查找缓存 | `OverlayMap.cs:23-136,243-300,371-387,466-520` |
| `Assets/Scripts/UI/InGameUI/PerformanceHUD/PerformanceHUDManager.cs` | 208 | 全文 | 性能 HUD | 原型分组 → `FunctionsManager.PerformanceHUD.CreateInstance<BasePerformanceHUDComponent>`；每帧 `Update()+UpdateLUA()` | `PerformanceHUDManager.cs:16-207` |
| `Assets/Scripts/Localization/LocalizationDownloader.cs` | 322 | 前 140 行 | 本地化更新 | GitHub commits API + zip；URL 绑定 `GameController.GameVersion`（占位符→失效） | `LocalizationDownloader.cs:19-140` |
| `Assets/Scripts/Localization/LocalizationTable.cs` | 389 | 前 90 行 | 本地化表 | `localizationTable: Dictionary<lang, Dictionary<key,val>>`；`FallbackMode`；`GetLocalization` | `LocalizationTable.cs:19-90` |
| `Assets/Scripts/Utilities/ModUtils.cs` | 179 | 全文 | Lua 工具桥 | `LUAVector*`、日志、`Clamp/Round/FloorToInt`、`GetTileAt/GetCurrentWorld`、`GetPlugablePowerConnectionForTile` | `ModUtils.cs:15-179` |
| `Assets/Scripts/Controllers/InputOutput/BuildModeController.cs` | 843 | 前 330 行 | 建造输入 | `BuildMode` 枚举；`DoBuild` 对 FURNITURE/UTILITY/FLOOR/ROOMBEHAVIOR 分支；`PendingBuildJobs` 手动维护；`ReserveTileAsWorkSpot` | `BuildModeController.cs:18-26,97-330` |
| `Assets/Scripts/Controllers/Sprites/FurnitureSpriteController.cs` | 382 | 前 180 行 | 家具表现 | 订阅 `Created`/`Changed`；`LinksToNeighbours` 8 邻后缀贴图；`Requirements` 图标偏移；`CanSee=false` 空白精灵 | `FurnitureSpriteController.cs:22-180` |
| `Assets/Scripts/Controllers/Sprites/TileSpriteController.cs` | 126 | 关键段 | 瓦片表现 | `CanSee==false` 遮罩；订阅 `OnTileChanged/OnTileTypeChanged` | `TileSpriteController.cs:27-28,98-126` |
| `Assets/Scripts/Controllers/MainMenuController.cs` | 99 | 全文 | 主菜单入口 | `Awake` 初始化并加载 Mods/Settings；`Start` 置 `IsPaused=true` 并建 UI | `MainMenuController.cs:21-98` |
| `Assets/Scripts/UI/DialogBox/DialogBoxNewGame.cs` | 104 | 全文 | 新游戏对话框 | 读宽高深/种子（非数字 `GetHashCode`）/生成器；`LoadNewWorld`；列出 `*.xml`（遗留，不能列出新建 json 生成器——缺陷） | `DialogBoxNewGame.cs:34-94` |
| `Assets/Scripts/UI/DialogBox/Mod/ModDialogBox.cs` | 207 | 前 120 行 | 模组对话框 | XML 序列化 `ModDialogBoxInformation`；`OnShow/OnClosed` Lua 事件；`extraData` 收集控件结果 | `ModDialogBox.cs:99-130` |
| `Assets/Scripts/Models/Functions/Parameter.cs` (重复) | — | — | — | — | — |
| `Assets/StreamingAssets/LUA/Furniture.lua` | 728 | 全文 | 家具 Lua | 气密门压差与泵控制；stockpile 自建任务；`MiningDroneStation`/`MetalSmelter`/`CloningPod` 任务逻辑；`SolarPanel/AirPump/Vent/OxygenCompressor` 气体与电力行为；`OreMine` 自毁产矿 | `Furniture.lua:21-140,160-298,380-675` |
| `Assets/StreamingAssets/LUA/RoomBehavior.lua` | 71 | 全文 | 气闸 Lua | `OnControl_Airlock/PumpOut/PumpIn/PumpOff`；`os.clock()` 2 秒节流 | `RoomBehavior.lua:14-71` |
| `Assets/StreamingAssets/LUA/Need.lua` | 17 | 全文 | 氧气需求 Lua | `GetGasPressure("O2") < 0.15` 时累计，否则衰减 | `Need.lua:8-14` |
| `Assets/StreamingAssets/LUA/Overlay.lua` | 73 | 全文 | 覆盖层 Lua | 氧气/房间/电力/温度/热扩散的 0-255 取样 | `Overlay.lua:6-73` |
| `Assets/StreamingAssets/LUA/GameEvent.lua` | 24 | 全文 | 游戏事件 Lua | 30 秒计时生成角色 | `GameEvent.lua:8-21` |
| `Assets/StreamingAssets/LUA/Quest.lua` | 38 | 全文 | 任务 Lua | `Quest_Have_Furniture_Built`/`Quest_Spawn_Inventory` | `Quest.lua:15-35` |
| `Assets/StreamingAssets/LUA/Tiles.lua` / `Utility.lua` / `ScheduledEvent.lua` | 14 / 20 / 14 | 全文 | 瓦片/设施/定时 Lua | `CanBuildHere_Ladder`；示例函数；`ping_log_lua` | `Tiles.lua:9-11`、`ScheduledEvent.lua:8-11` |
| `Assets/StreamingAssets/CSharp/FurnitureFunctions.cs` / `OverlayFunctions.cs` | 32 / 35 | 全文 | C# 脚本示例 | 进度百分比信息；`PowerGridAt/FluidGridAt` 网格索引 | `FurnitureFunctions.cs:3-32`、`OverlayFunctions.cs:11-35` |
| `Assets/StreamingAssets/Data/Prototypes/Furniture.json` | 1552 | 关键段（1-160、227-676、884-931、1151-1216、1463-1552）+ 键清单 | 家具原型 | 24 种家具；`oxygen_generator`/`fission_reactor`/`water_generator` 组件组合样例；`heater/rtg/air_pump/astro_wall` 参数 | `Furniture.json:3,42,227,267,364,426,527,621,884,1151,1463,1517` |
| `Assets/StreamingAssets/Data/Prototypes/Tiles.json` / `Need.json` / `Jobs.json` / `GameEvents.json` / `ScheduledEvents.json` / `RoomBehavior.json` / `Utility.json` / `Inventory.json` / `Stats.json` / `Quest.json` | 41/25/8/12/6/38/45/59/21/109 | 全文 | 小原型 | 3 瓦片；2 需求（氧气/睡眠）；5 职业类别（JSON 含尾逗号）；1 游戏事件；1 定时事件；1 气闸行为（1 泵 2 门 size3）；2 设施；8 物品；6 属性；4 任务 | 各文件 |
| `Assets/StreamingAssets/WorldGen/default.json` / `empty.json` | 49 / 47 | 全文 | 世界生成配置 | `Asteroid` 参数与 4 资源权重；`StartArea.file`；`Wallet` 初始余额 | `WorldGen/default.json:1-49` |
| `Assets/StreamingAssets/WorldGen/DefaultStartArea.sav` | 多行 JSON | 头部 + 键检索 | 起始模板存档 | 18×15×1；`Rooms` 7 条气体；`Tiles/Inventories/Furnitures/Utilities/RoomBehaviors` | `DefaultStartArea.sav:1-40` |
| `Assets/StreamingAssets/Data/Prototypes/SettingsTemplate.json` | 334 | 头部 50 行 + 统计 | 设置模板 | `Category/general/Headings/autosave[]`、`localization[]`、`Movement[]` 等；`ClassName` 映射控件 | `SettingsTemplate.json:1-50` |
| `Assets/StreamingAssets/Data/Prototypes/Overlay.json` | 30 | 全文 | 覆盖层原型 | 8 个覆盖层（oxygen/room/power/temperature/power_network/fluid_network/2 debug） | `Overlay.json:1-30` |
| `Assets/StreamingAssets/Data/Prototypes/Trader.json` / `Ships.json` / `ConsoleCommands.json` | 84/127/282 | 头部 | 商人/舰船/命令原型 | 商人 `Wire Inc.`/`Raw Depot` 库存类别与余额区间；舰船 `essentia` 3×5 瓦片表；控制台命令 `SetTimeStamp/CameraPos/RunLuaStr/RunLuaFile` 等 | `Trader.json:2-40`、`Ships.json:2-40`、`ConsoleCommands.json:2-40` |
| `Assets/StreamingAssets/Localization/en_US.lang` | 多行 | 前 30 行 | 本地化 | `key=value` 文本格式 | `en_US.lang:1-30` |
| `README.md` / `CONTRIBUTING.md` / `.travis.yml` / `Data/Mods/README.md` | 90 / 300+ / 45 / 8 | 关键段 | 项目文档/CI | 许可、Unity 版本、分叉 upstream 指引、CI 三阶段（单测/StyleCop/周构建）、Mod 文档过时 | `README.md:16-69`、`CONTRIBUTING.md:12-30,99`、`.travis.yml:1-30` |
| `Assets/Editor/UnitTests/**`（22 个文件清单） | 4131 | 检索（文件名） | 测试 | 覆盖 Atmosphere/Power/Job/Scheduler/BuildableComponent/OrderAction/Functions/Lua/CSharp/Parameters/Mods/Headline/WorldGenerator | `Assets/Editor/UnitTests/Models/*` |

## 未读文件与原因
- **Unity 资产/工程配置类**：`Assets/Resources/**`（prefab/贴图/音频/字体/天空盒）、`Assets/UI/**`（第三方 UI 图集、prefab）、`Assets/_Scenes_/**`、`ProjectSettings/**`、`UnityPackageManager/**`、`Assets/Plugins/**`（FMOD 与 Mono 编译器二进制/源码 6.2K 行）——非游戏逻辑，未读。
- **部分 UI/输入/表现控制器未逐行**：`MouseController.cs`(851)、`CameraController.cs`(275)、`SoundController.cs`(334)、`SpawnInventoryController.cs`(280)、`TraderShipController.cs`(109)、`CharacterSpriteController.cs`(223)、`InventorySpriteController.cs`(166)、`UtilitySpriteController.cs`(138)、`JobSpriteController.cs`(171 仅事件钩子)、`SettingsMenu.cs`(372)、`DevConsole.cs` 后半(260-1030)、`DialogBoxManager.cs` 等对话框、`MenuLeft/*`、`Mouse/*`、`Animation/*`、`OverlayMap.cs` 其余段——通过调用点/引用关系间接理解，未逐行精读（已写入 REPORT §14）。
- **模型层未逐行部分**：`Ship.cs` 后半(120-497)、`Trade/*` 除 `Wallet/TraderPrototype` 外 5 个文件、`HealthSystem.cs`、`Inventory.cs` 140 行以后、`Keyboard/*`、`ContextMenu/*`、`Animation/*`、`LocalizationLoader/TextLocalizer/LocalizationData`、`Utilities/*`（`MathUtilities/MinHeap/SimplePool/DuplicateKeyComparer/ColorUtilities/ImageUtils/TextScaling/SliderUpdater` 等）、`Priority_Queue/*`、`DevConsole/CommandTypes/InvokeCommand.cs|InternalCommand.cs|CommandsAndParsers.cs`——均属外围，未逐行精读。
- **数据与脚本未逐行部分**：`Assets/StreamingAssets/CSharp/SettingsMenuFunctions.cs`(1194)、`CommandFunctions.cs`(400)、`PerformanceHUDFunctions.cs`(208)、`LUA/ConsoleCommands.lua`(81)、`LUA/SettingsMenuCommands.lua`、`LUA/PerformanceHUDCommands.lua`、`Data/Prototypes/Ships.json`/`Trader.json`/`ConsoleCommands.json`/`SettingsTemplate.json` 全文、`Data/*.xml`（18 个遗留 XML，确认无代码读取后未读）。
- **Editor 单测 22 个文件未逐一读源码**，仅据文件名与行数统计推断覆盖范围；任务纪律禁止运行仓库代码/测试，未验证其当前是否全绿。
