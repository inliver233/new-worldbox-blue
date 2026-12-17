# 10-project-porcupine 逐文件精读台账（READING_LOG）

> 仓库根：`repos/10-project-porcupine/`。阅读方式：**全文** = 用 Read/cat 通读整文件；**分段** = 多次 Read/sed 读主要区段但未逐行读完；**检索** = 仅 rg 定位符号/片段。行数为 `wc -l` 实测值。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `Assets/Scripts/Controllers/GameController.cs` | 106 | 全文 | 入口/主循环 | 唯一 MonoBehaviour `Update` 驱动 `TimeManager.Update(Time.deltaTime)`；持久单例 + `IsPaused = TimeManager.IsPaused \|\| IsModal` | `:28-39`、`:81-84` |
| `Assets/Scripts/Controllers/WorldController.cs` | 261 | 全文 | 入口/初始化/存档 | `OnEnable` 先建 Functions/Prototypes/Mods 再建 World；`SaveWorld` 主线程 `ToJson` 后起线程写盘；默认世界 100×100×5 | `:47-81`、`:192-215`、`:233-253` |
| `Assets/Scripts/Controllers/SceneController.cs` | 110 | 全文 | 场景切换/新世界参数 | 静态字段 `NewWorldSize/Seed/GenerateAsteroids/GeneratorFile` 跨场景传参；加载场景前销毁 WorldController | `:19-24`、`:42-50`、`:102-109` |
| `Assets/Scripts/Models/Time/TimeManager.cs` | 359 | 全文 | 主循环/时间调度 | 5 相位事件；`GameTickPerSecond=5`、`FramesInSlowUpdateCycle=10`、`RealTimeToWorldTimeFactor=90`；fast/slow 分桶更新；`RunNextFrame` | `:19-37`、`:175-250`、`:290-330` |
| `Assets/Scripts/Models/Time/WorldTime.cs` | 599 | 分段 | 世界历法 | 1 季 15 天、起始年 2999；`SecondsPerYear = SecondsPerDay*4` 少乘天数（setter 缺陷） | `:16-25`、`:227-249` |
| `Assets/Scripts/Models/Time/IUpdatable.cs` | 18 | 全文 | 更新接口 | `EveryFrameUpdate(dt)` / `FixedFrequencyUpdate(accumulatedDt)` 两方法契约 | `:11-18` |
| `Assets/Scripts/Models/Area/World.cs` | 604 | 全文 | 世界容器/存档/寻路失效 | `Tile[,,]` 稠密数组；`SetupWorld` 聚合全部 Manager；`ToJson/ReadJson` 覆盖 Seed/RandomState/Time/Scheduler；瓦片类型变化局部重建寻路边 | `:49-68`、`:308-366`、`:436-488`、`:538-603` |
| `Assets/Scripts/Models/Area/RoomManager.cs` | 557 | 全文 | 房间/气密 | BFS `ActualFloodFill`；`HasClearLineToBottom` 判漏气；拆分按瓦片比 `MovePercentageOfAtmosphere`；`EqualiseGasByTile` | `:171-194`、`:203-389`、`:456-556` |
| `Assets/Scripts/Models/Area/Room.cs` | 266 | 全文 | 房间/气压/出口 | `GetGasPressure = gas/TileCount`；`FindExits`（`IsExit` 家具）；`GetNeighbours` 供房间图；`RoomBehaviors` 指派 | `:53-61`、`:126-174`、`:197-220` |
| `Assets/Scripts/Models/Area/AtmosphereComponent.cs` | 249 | 全文 | 气体/内能 | `gasses` 字典 + `ThermalEnergy`；`T=E/N`；`MoveGasTo` 按组分占比搬气体并搬内能；`ChangeGas` 归零删键 | `:21-32`、`:78-176`、`:202-211`、`:232-249` |
| `Assets/Scripts/Models/Area/TemperatureDiffusion.cs` | 272 | 全文 | 温度扩散 | 房间对稀疏矩阵 `diffusion`；脏标记重算；`k = 0.5/0.25/0.02/0.01 × diffusivity`；`E = k·ΔT·√P1·√P2·dt`；热源 `base_heating×clamp01(P/threshold)` | `:21-23`、`:145-179`、`:190-207`、`:228-271` |
| `Assets/Scripts/Models/Area/WorldGenerator.cs` | 324 | 全文 | 世界生成 | XML 读小行星参数 + StartArea `.sav` 载入；`numAsteroids=(W·H·D/体积)·密度·[0.6,1.4]`；`GrowAsteroid` 概率 `5/depth`；`PlaceAsteroidChunk` 需 3 邻居、放 `astro_wall` 并赋矿；`GeneratePoints` 116 行循环变量 bug | `:46-74`、`:91-138`、`:150-208`、`:286-324` |
| `Assets/Scripts/Models/Area/RoomBehavior.cs` | 504 | 全文 | 房间行为 | 需求家具（type/typeTag+count）与面积校验；`Control` 收集 `ControlledFurniture`；`CallEventAction` 给 Lua；`Update` 无调用点 | `:193-196`、`:387-406`、`:416-420`、`:422-443` |
| `Assets/Scripts/Utilities/AtmosphereUtils.cs` | 45 | 全文 | 气体平衡 | `EqualizeRooms` 目标压力与最多搬运量；`MovePercentageOfAtmosphere` | `:16-35`、`:37-45` |
| `Assets/Scripts/Models/Buildable/Tile.cs` | 728 | 全文 | 瓦片数据/寻路代价/气体查询 | `PathfindingCost` 乘法+加法公式；`MovementCost`；`SetTileType` 触发 flood fill；`GetNeighbours` 10 元数组含垂直邻；`HasClearLineToBottom`；`IsReachableFromAnyNeighbor` | `:88-130`、`:156-183`、`:311-345`、`:367-488` |
| `Assets/Scripts/Models/Buildable/TileType.cs` | 255 | 全文 | 瓦片原型 | `Empty/Floor` 静态快捷；`CanBuildHere` Lua 判定；`BuildingJob` 构造（High 优先级、`IsNeed=true`） | `:35-47`、`:141-156`、`:209-254` |
| `Assets/Scripts/Models/Buildable/Furniture.cs` | 1447 | 全文 | 家具核心 | 克隆原型放置；`RequiresFast/SlowUpdate` 由事件/组件推导；`FixedFrequencyUpdate` 聚合组件需求→`IsOperating`→暂停任务；XML 全量解析；`Uninstall/Deconstruct`；`IsValidPosition` | `:154-156`、`:427-483`、`:509-564`、`:676-805`、`:866-1061`、`:1330-1379` |
| `Assets/Scripts/Models/Buildable/FurnitureManager.cs` | 236 | 分段 | 家具集合/注册 | `PlaceFurniture` 调 `PlaceInstance`、订阅 Removed、按需注册 fast/slow；`RoomEnclosure` 触发 flood fill 与 `ReevaluateReachability`；移除时反注册并触发可达重评 | `:64-103`、`:106-121`、`:227-235` |
| `Assets/Scripts/Models/Buildable/Utility.cs` | 716 | 全文 | 管线 | 电缆/管道放置；`UpdateGrid` 沿邻居 BFS 合并/注册 Grid，`gridUpdatedThisFrame` + `RunNextFrame` 防抖；`SeekConnection` 让同格家具组件重新插入 | `:219-272`、`:574-693` |
| `Assets/Scripts/Models/Buildable/BuildableJobs.cs` | 287 | 全文 | 家具任务容器 | 工作点/输入点/输出点偏移；`Add` 入全局队列；`PauseAll/ResumeAll`；`HasJobWithPredicate` | `:54-98`、`:151-186`、`:191-232` |
| `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs` | 411 | 全文 | 组件基类 | `[Flags] Requirements`；特性反射找组件类型；XML/JSON 反序列化；`RunConditions` 条件类型；`SourceDataInfo` 三种取值方式 | `:44-52`、`:108-155`、`:223-302`、`:304-325` |
| `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs` | 430 | 全文 | 电力组件 | `IsProducer/IsConsumer/IsStorage` 由 Provides/Requires.Capacity 判定；`CanFunction` 询问 `PowerNetwork.HasPower/GetEfficiency`；参数定义常量与 `StoredAmount` 索引 | `:161-228`、`:250-296`、`:341-392`、`:394-428` |
| `Assets/Scripts/Models/Buildable/Components/FluidConnection.cs` | 326 | 全文 | 液体组件 | 与电力同构，`FluidType` 为 SubType；`OnReconnecting` 直接 `FluidNetwork.PlugIn(this)`（“通用液网”TODO） | `:126-136`、`:201-226`、`:261-300` |
| `Assets/Scripts/Models/Buildable/Components/GasConnection.cs` | 139 | 全文 | 气体组件 | `CanFunction` 校验房间压力是否在 `[minLimit,maxLimit]`；`FixedFrequencyUpdate` 按 `Rate×dt` `CreateGas`；无上限 TODO | `:58-104` |
| `Assets/Scripts/Models/Buildable/Components/Workshop.cs` | 640 | 全文 | 生产组件 | `HaulingJobForInputs` 生成 Medium 搬运任务；`FixedFrequencyUpdate` 的“取料→加工计时→产出”状态机；槽位=家具相对坐标瓦片；`HaulConditions` 误用 `RunConditions` | `:177-207`、`:209-288`、`:302-348`、`:430-552` |
| `Assets/Scripts/Models/Job/Job.cs` | 570 | 全文 | 任务模型 | `JobPriority{High,Medium,Low}`；`DoWork` 回调/重复任务；`MaterialNeedsMet`；`FulfillableInventoryRequirements`；拷贝构造 131-132 行复制错列表 | `:64-90`、`:131-132`、`:153-158`、`:284-334`、`:362-462` |
| `Assets/Scripts/Models/Job/JobQueue.cs` | 278 | 全文 | 任务队列 | 三容器分流；`Enqueue`；`GetJob` 扫描即出队缺陷；`ReevaluateReachability/WaitingQueue`；`ReInsertHelper` 对 SortedList 无效 | `:16-27`、`:47-153`、`:195-264`、`:266-271` |
| `Assets/Scripts/Models/Job/Need.cs` | 226 | 全文 | 需求原型 | 字符串节点 XML 读取；`Update` 阈值事件（100/90/75/50）；`Clamp(0,100)`；`DefaultEmptyNeed` 仅 TODO | `:101-144`、`:146-199`、`:216-225` |
| `Assets/Scripts/Models/Job/RequestedItem.cs` | 83 | 全文 | 材料需求 | `MinAmountRequested/MaxAmountRequested`；`AmountDesired/AmountNeeded` | `:16-47`、`:64-82` |
| `Assets/Scripts/Models/Character/Character.cs` | 588 | 全文 | 居民/状态调度 | `EveryFrameUpdate` 顺序（globalStates→stateQueue→GetJob→Idle）；`State` 切换 API；`PrioritizeJob`；`LoadNeeds/LoadStats/UseStats`（Dexterity→速度、Constitution→生命）；`ToJSon` stats 错写进 needs | `:96-108`、`:264-364`、`:371-408`、`:541-587` |
| `Assets/Scripts/Models/Character/CharacterManager.cs` | 161 | 全文 | 角色集合 | `Create` 注册 `TimeManager.RegisterFastUpdate(character)`；`ToJson/FromJson` 仅恢复坐标/颜色/携带库存，不恢复需求属性 | `:41-67`、`:108-160` |
| `Assets/Scripts/State/State.cs` | 86 | 全文 | 状态基类 | `NextState` 链；`Finished→SetState(NextState)`；`Interrupt` 递归；调试 StateStack | `:14-61` |
| `Assets/Scripts/State/JobState.cs` | 162 | 全文 | 任务状态 | 材料不足→HaulState；到点→DoWork；`AbandonJob` 取消后重新入队（IsNeed 除外） | `:34-87`、`:100-122` |
| `Assets/Scripts/State/HaulState.cs` | 147 | 全文 | 搬运状态 | 五子动作 `NextAction` 决策表；`inv.Claim(amount)`；`PlaceInventory(job, character)`；遗漏的 `Profiler.EndSample` | `:37-108`、`:110-145` |
| `Assets/Scripts/State/MoveState.cs` | 174 | 全文 | 移动状态 | `dt×speed/MovementCost`；门 Soon 等待、墙 Never 放弃；`Interrupt` 释放库存 Claim | `:36-102`、`:143-164` |
| `Assets/Scripts/State/NeedState.cs` | 48 | 全文 | 需求全局状态 | `need.Update` 每帧推进；但 `needPercent/biggestNeed` 从未赋值→排任务分支死代码 | `:19-47` |
| `Assets/Scripts/State/IdleState.cs` | 53 | 全文 | 空闲状态 | 0.2~2 秒随机邻格行走 | `:30-51` |
| `Assets/Scripts/State/DumpState.cs` | 56 | 全文 | 丢弃状态 | 当前格可叠则放，否则 `FindPathToDumpInventory` | `:22-54` |
| `Assets/Scripts/Models/Inventory/Inventory.cs` | 316 | 全文 | 库存实体 | `ClaimDuration=120s`；`AvailableInventory` 扣未过期 claim；`CanBePickedUp`；JSON 往返 | `:23`、`:102-164`、`:195-258` |
| `Assets/Scripts/Models/Inventory/InventoryManager.cs` | 389 | 全文 | 库存索引/放置 | `Dictionary<string,List<Inventory>>`；螺旋扩展找可放置格（`GetFirstTileWithValidInventoryPlacement`）；`PlaceInventory` 三形态；`InventoryCreated` 后触发 `ReevaluateReachability` | `:24-41`、`:43-129`、`:145-209`、`:310-382` |
| `Assets/Scripts/Pathfinding/Path_TileGraph.cs` | 102 | 全文 | 瓦片寻路图 | 每瓦片一节点；8+垂直邻建边（`PathfindingCost>0` 且不切角）；`RegenerateGraphAtTile` 重建自身+8 邻 | `:18-69`、`:71-101` |
| `Assets/Scripts/Pathfinding/Path_RoomGraph.cs` | 110 | 全文 | 房间寻路图 | 房间节点、出口边权 1；室外边权 10；不遍历 Outside 瓦片 | `:16-53`、`:55-110` |
| `Assets/Scripts/Pathfinding/Path_AStar.cs` | 264 | 全文 | A* | 惰性建 `tileGraph/roomGraph`；`g += PathfindingCost × Dist_between`；`Dist_between` 正交 1/对角 √2/垂直 1；`Reconstruct_path` | `:36-135`、`:208-236`、`:238-264` |
| `Assets/Scripts/Pathfinding/Pathfinder.cs` | 407 | 全文 | 寻路门面 | 房间级→瓦片级两阶段找库存/家具；房间失败回退 Dijkstra；启发式与目标委托；`GetNearestExit` 处理室外反转 | `:42-71`、`:74-135`、`:200-236`、`:250-346`、`:392-398` |
| `Assets/Scripts/Pathfinding/Cache.cs` | 133 | 全文 | 路径缓存 | LRU 容量 20、`CacheKey(start,end)`；全库无调用点 | `:16-33`、`:39-67` |
| `Assets/Scripts/UtilityNetwork/Grid.cs` | 345 | 全文 | 电网/液网核心 | `CanPlugIn` 类型/子类型校验；`Tick` 集总平衡、储能充放、可变消费效率；`Merge/Split` | `:63-119`、`:162-264`、`:270-343` |
| `Assets/Scripts/UtilityNetwork/PowerNetwork.cs` | 203 | 全文 | 电网管理 | `powerGrids` 集合；`PlugIn/Unplug/IsConnected/HasPower/GetEfficiency`；`secondsToTick=1.0f` | `:18-19`、`:41-87`、`:146-201` |
| `Assets/Scripts/UtilityNetwork/FluidNetwork.cs` | 186 | 全文 | 液网管理 | 与电网同构但 `PlugIn` 首次就建新 Grid 的 TODO（通用液网）；`HasPower` 复用 | `:41-58`、`:149-166` |
| `Assets/Scripts/UtilityNetwork/Connection.cs` | 195 | 全文 | 旧版连接类 | 存 input/output/capacity 与容量阈值表；已不在 Furniture/Utility 主链使用（旧 API 余留） | `:22-109`、`:169-184` |
| `Assets/Scripts/Models/Functions/FunctionsManager.cs` | 160 | 全文 | 脚本命名空间 | 13 个函数组（Furniture/Utility/RoomBehavior/Need/GameEvent/TileType/Quest/ScheduledEvent/Overlay/DevConsole/ModDialogBox/SettingsMenu/PerformanceHUD） | `:15-32` |
| `Assets/Scripts/Models/Functions/Functions.cs` | 154 | 全文 | 脚本混合调度 | `FunctionsSets` 列表；`LoadScript` 按 Lua/CSharp 建实例；`GetFunctions` 先加载者优先；调用缺失返回 null | `:18-58`、`:90-113`、`:123-154` |
| `Assets/Scripts/Models/Functions/LuaFunctions.cs` | 160 | 全文 | Lua 绑定 | MoonSharp `Script`；`UserData.RegisterAssembly()`；注册 `World/WorldController/Job/Inventory/Scheduler` 等全局；`CallWithInstance` | `:19-47`、`:59-73`、`:96-125` |
| `Assets/Scripts/Models/Functions/CSharpFunctions.cs` | 296 | 全文 | C# 热脚本 | `Mono.CSharp.Evaluator` 运行时编译；反射静态方法入字典；`CallWithInstance` 打印字符串返回值 | `:63-114`、`:121-159`、`:182-191` |
| `Assets/Scripts/Models/Functions/Parameter.cs` | 286 | 全文 | 参数树 | 字符串值 + 子字典；索引器隐式建键；`ReadXml` 递归；`ToFloat/ToInt/ToBool`；`ToJson` 首键返回 bug | `:16-54`、`:78-143`、`:160-211`、`:242-277` |
| `Assets/Scripts/Models/Events/EventAction.cs` | 130 | 全文 | 事件动作表 | `actionsList[eventName]→List<funcName>`；`Trigger` 按目标类型名路由到 `FunctionsManager.Get(target.GetType().Name)` | `:19-24`、`:43-64`、`:102-111` |
| `Assets/Scripts/Models/Events/GameEvent.cs` | 178 | 全文 | 剧本事件 | 前置 Lua 返回 1 计数；全部满足且未执行/未超重复次数→执行 `OnExecute`；XML `Repeats/Precondition/OnExecute` | `:95-143`、`:157-177` |
| `Assets/Scripts/Models/Events/GameEventManager.cs` | 38 | 全文 | 事件管理 | 仅克隆 `PrototypeManager.GameEvent[0]`；每帧 Update | `:19-37` |
| `Assets/Scripts/Models/Events/AutosaveManager.cs` | 140 | 全文 | 自动存档 | Scheduler 定时事件；`AutosaveInterval≤0` 禁用；超过 `AutosaveMaxFiles` 覆盖最旧文件 | `:30-44`、`:85-119`、`:121-139` |
| `Assets/Scripts/Models/Events/HeadlineGenerator.cs` | 89 | 全文 | 新闻 | 50~100 秒随机；随机下标越界/错位 bug；`ResetNextTime` 重建 ScheduledEvent | `:15-33`、`:51-67`、`:81-88` |
| `Assets/Scripts/Models/Prototypes/PrototypeMap.cs` | 191 | 全文 | 原型注册表 | 泛型字典；`Add/Set` 覆盖语义；`LoadPrototypes` XML 遍历，失败仍注册 | `:124-141`、`:147-190` |
| `Assets/Scripts/Models/Prototypes/PrototypeManager.cs` | 149 | 全文 | 原型总表 | 18 个 `PrototypeMap<T>` 静态属性（Inventory/TileType/Furniture/Utility/RoomBehavior/Need/Trader/Currency/Quest/Stat/GameEvent/ScheduledEvent/Headline/Overlay/Ship/DevConsole/SettingsCategories/PerformanceHUD） | `:21-41` |
| `Assets/Scripts/Models/Scheduler/Scheduler.cs` | 281 | 全文 | 定时调度 | 订阅 `EveryFrameUnpaused`；`ScheduleEvent(name,cooldown,timeToWait,repeatsForever,repeats)`；`eventsToAddNextTick` 延迟生效；`ToJson/FromJson` | `:32-38`、`:77-118`、`:164-184`、`:194-233` |
| `Assets/Scripts/Models/Scheduler/ScheduledEvent.cs` | 293 | 全文 | 定时事件 | 原型→Lua 回调绑定；`while(TimeToWait<=0) Fire()`；`SetCooldown` 保留已过时间；JSON | `:97-115`、`:223-232`、`:262-291` |
| `Assets/Scripts/Models/InputOutput/ModsManager.cs` | 245 | 全文 | Mod 加载 | 先读基础目录后读各 Mod 目录同名文件；XML 原型覆盖、脚本追加；Main/Shared/Intro 清单；`PerfanceHUDCommands.lua` 拼写错误 | `:17-31`、`:68-128`、`:204-244` |
| `Assets/Scripts/Models/OrderActions/OrderAction.cs` | 130 | 全文 | 订单基类 | 特性反射注册；`Deserialize`；`CreateJob` 抽象；`CheckJobFromFunction` | `:37-109` |
| `Assets/Scripts/Models/OrderActions/Build.cs` | 74 | 全文 | 建造订单 | 默认 High 优先级、请求库存、`job_build_<type>_desc` | `:54-72` |
| `Assets/Scripts/Models/OrderActions/Deconstruct.cs` | 73 | 全文 | 拆除订单 | `adjacent=true`；无材料需求 | `:52-71` |
| `Assets/Scripts/Models/OrderActions/Uninstall.cs` | 73 | 全文 | 卸载订单 | `adjacent=true`；完成后产出“打包家具”库存（`Furniture.cs:800-804` 自动注册原型） | `:52-71` |
| `Assets/Scripts/Models/OrderActions/Mine.cs` | 54 | 全文 | 采矿订单 | 必须由 Lua `fromFunction` 生成 Job | `:47-52` |
| `Assets/Scripts/Controllers/Sprites/BaseSpriteController.cs` | 37 | 全文 | 视图基类 | `objectGameObjectMap` + 父 GameObject | `:13-37` |
| `Assets/Scripts/Controllers/Sprites/TileSpriteController.cs` | 123 | 全文 | 瓦片渲染 | 每瓦片 GameObject；按 `WalkCount≥10/≥30` 切 `_low/_heavy` 贴图；Empty 隐藏 | `:17-33`、`:42-108` |
| `Assets/Scripts/Controllers/Sprites/FurnitureSpriteController.cs` | 366 | 分段 | 家具渲染 | 四角需求图标（Power/Fluid/Gas/Production）；邻居后缀拼图（8 向）；门朝墙判定 | `:25-45`、`:75-112`、`:123-253` |
| `Assets/Scripts/Controllers/Sprites/CharacterSpriteController.cs` | 210 | 分段 | 角色渲染 | 用 `character.X/Y/Z` 插值；订阅 `OnCharacterChanged` | `:82-140` |
| `Assets/Scripts/UI/Overlay/OverlayMap.cs` | 626 | 分段 | 覆盖层 | `updateInterval=5f`；`SetOverlay` 绑定 Lua `valueAt(x,y,z)`；逐格烘焙纹理 + 色带缓存 | `:24-56`、`:241-305`、`:370-393`、`:470-500` |
| `Assets/Scripts/UI/InGameUI/DevConsole/DevConsole.cs` | 940 | 分段 | 调试控制台 | 命令原型化（`ConsoleCommands.xml`）；`?` 帮助；支持 `Run_LUA` 等；AutoclearThreshold=18000 | `:25-32`、`:280-330` |
| `Assets/Scripts/Models/Animation/FurnitureAnimation.cs` | 146 | 分段 | 家具动画 | 多状态动画；`SetProgressValue`；`Update` 按 fps 推帧 | `:55-103`、`:116-120` |
| `Assets/Scripts/Models/Animation/SpritenameAnimation.cs` | 126 | 分段 | 帧动画 | `valueBased` 时不随时间推进；`SetProgressValue` 取 `Round((frameCount-1)*percent)` | `:31-43`、`:79-120` |
| `Assets/Scripts/Models/Ships/Ship.cs` | 514 | 分段 | 飞船 | 5 格/秒移动；`UnwrapAtBerth/Wrap` 模板瞬间写入世界；`BerthDirection` 旋转映射；`ReadXmlStorages` 疑似 x 写两遍 | `:256-333`、`:388-427` |
| `Assets/Scripts/Models/Ships/ShipManager.cs` | 151 | 分段 | 飞船管理 | 复制列表再更新避免迭代修改；`AddShip/RemoveShip/IsOccupied` | `:49-55`、`:69-86` |
| `Assets/Scripts/Models/Trade/TraderPrototype.cs` | 222 | 分段 | 商人原型 | 名称、币种、余额范围、价差倍率、潜在库存与 rarity | `:16-75` |
| `Assets/Scripts/Models/Health/HealthSystem.cs` | 228 | 检索 | 生命值 | 无敌/可治疗/可复活/可过量治疗标志；`DamageEntity`；事件 | `:22-98`、`:117-127` |
| `Assets/Scripts/Controllers/InputOutput/BuildModeController.cs` | 475 | 全文 | 建造交互 | 6 种 BuildMode；`DoBuild` 分支（家具/管线/地板/拆除/采矿/房间行为）；DevMode 直接完成；`IsTilePartOfPressuredRoom` 阻止拆隔墙 | `:16-24`、`:122-368`、`:425-456` |
| `Assets/Scripts/Controllers/InputOutput/MouseController.cs` | 682 | 分段 | 鼠标输入 | 构造订阅 `EveryFrameNotModal`；拖拽建造预览；开发模式刷库存 | `:48-63`、`:120-140`、`:432-459` |
| `Assets/Scripts/Localization/LocalizationLoader.cs` | 106 | 全文 | 本地化加载 | `Awake/Start` 扫基础与 Mod 目录 `*.lang`+`config.xml`；联网更新协程 | `:26-104` |
| `Assets/Scripts/Localization/LocalizationTable.cs` | 297 | 检索 | 本地化表 | `GetLocalization(key, args)`、回退语言、`LoadLocalizationFile` | `:22-107` |
| `Assets/Scripts/Models/Settings/Settings.cs` | 212 | 分段 | 设置持久化 | `Dictionary<string,string>` + JSON 读写 `persistentDataPath/Settings.json` | `:18-31`、`:83-186` |
| `Assets/Scripts/Utilities/DuplicateKeyComparer.cs` | 39 | 全文 | 优先队列比较器 | 相等键返回 `equalReturn`（-1 或 1）以允许 SortedList 重复键 | `:20-37` |
| `Assets/Scripts/Utilities/ModUtils.cs` | 151 | 全文 | Lua 工具 | Clamp/Round/Log；`GetPlugablePowerConnectionForTile` | `:67-95`、`:142-150` |
| `Assets/StreamingAssets/LUA/Furniture.lua` | 723 | 全文 | 家具脚本 | 门/气闸开合与泄漏、气闸压力锁、仓储补货、采矿站、熔炉、培养舱、氧压缩机/太阳能/气泵/通风口、矿镐、RTG、泊位召唤飞船 | `:21-131`、`:160-237`、`:443-530`、`:560-598`、`:634-723` |
| `Assets/StreamingAssets/LUA/RoomBehavior.lua` | 70 | 全文 | 气闸脚本 | `OnControl_Airlock` 设压力锁/泵方向；`PumpOut/PumpIn` 设源/目标压力限；`os.clock` 冷却 2 秒 | `:14-71` |
| `Assets/StreamingAssets/LUA/Need.lua` | 17 | 全文 | 氧气需求脚本 | 压力<0.15 时按 `(0.3-0.3·p·5)·dt` 恶化，否则恢复 | `:8-14` |
| `Assets/StreamingAssets/LUA/Overlay.lua` | 73 | 全文 | 覆盖层脚本 | `oxygen/room/power/temperature` 取值函数；`multiplier=12,8` 逗号笔误 | `:6-58` |
| `Assets/StreamingAssets/LUA/GameEvent.lua` | 24 | 全文 | 事件脚本 | 30 秒计时前置条件；执行时在中心生成新船员 | `:8-21` |
| `Assets/StreamingAssets/LUA/Tiles.lua` | 14 | 全文 | 瓦片脚本 | `CanBuildHere_Ladder` 要求室外 | `:9-11` |
| `Assets/StreamingAssets/Data/Furniture.xml` | 1191 | 全文 | 家具原型 | 24 个家具；组件组合范式（氧发生器/反应堆/熔炉/加热器/气泵/通风口/蓄电池/RTG 等）；22 个 Build + 22 个 Deconstruct + 18 个 Uninstall + 1 个 Mine | `:3-39`、`:199-276`、`:320-402`、`:673-712`、`:891-987`、`:1019-1066`、`:1123-1191` |
| `Assets/StreamingAssets/Data/Tiles.xml` | 37 | 全文 | 瓦片原型 | empty/floor/ladder；ladder 需 1 Steel Plate、`CanPlaceHere` Lua | `:4-36` |
| `Assets/StreamingAssets/Data/Utility.xml` | 39 | 全文 | 管线原型 | power_cable（铜线）、fluid_pipe（钢板） | `:3-37` |
| `Assets/StreamingAssets/Data/Need.xml` | 26 | 全文 | 需求原型 | oxygen（GrowthRate 0.3, Restore oxygen_generator 10s）、sleep（0.15, simple_bed 30s） | `:3-24` |
| `Assets/StreamingAssets/Data/Inventory.xml` | 10 | 全文 | 物品原型 | 8 种物品的 maxStackSize/basePrice/category | `:3-10` |
| `Assets/StreamingAssets/Data/RoomBehavior.xml` | 24 | 全文 | 房间行为原型 | airlock：2 Pressure Door + 1 air_pump + ≥3 格；事件 OnControl/PumpIn/PumpOut/PumpOff | `:3-21` |
| `Assets/StreamingAssets/Data/Overlay.xml` | 16 | 全文 | 覆盖层原型 | 8 个覆盖层与 Lua/C# 函数、色带 | `:9-16` |
| `Assets/StreamingAssets/WorldGen/default.xml` | 19 | 全文 | 世界生成配置 | AsteroidSize 10 / Density 0.5 / ResourceChance 0.15 / 4 种矿权重 / StartArea / Wallet | `:2-19` |
| `Assets/StreamingAssets/WorldGen/DefaultStartArea.sav` | 2733 | 分段 | 起始基地模板 | 与存档同构的 JSON；Rooms 先存气体、Tiles 存 RoomID/Type | `:1-40` |
| `Assets/StreamingAssets/WorldGen/EmptyStartArea.sav` | 11 | 全文 | 空起始区 | 1×1×1 全空模板 | `:1-11` |
| `Assets/StreamingAssets/Data/Ships.xml` | 39 | 全文 | 飞船原型 | 3×5 网格模板 + 泊位点 + 储位 + 家具 | `:1-39` |
| `Assets/StreamingAssets/Data/Trader.xml` | 52 | 全文 | 商人原型 | 两商人（Wire Inc. / Raw Depot）币种、余额、价差、潜在库存与 rarity | `:3-52` |
| `Assets/StreamingAssets/Data/GameEvents.xml` | 10 | 全文 | 事件原型 | `NewCrewMember` 最多重复 3 次，前置/执行 Lua 名 | `:3-7` |
| `Assets/StreamingAssets/Data/Stats.xml` | 8 | 全文 | 属性原型 | 6 项 D&D 风格属性 | `:3-8` |
| `Assets/StreamingAssets/Data/ConsoleCommands.xml` | 46 | 分段 | 调试命令原型 | `Run_LUA`、`PlaceFurniture`、`GetTemperature` 等命令与参数签名 | `:11-30` |
| `Assets/StreamingAssets/Data/PerformanceHUDTemplate.xml` | 28 | 全文 | 性能 HUD 原型 | Basic/Extended/Verbose 三组 FPS/内存组件 | `:2-28` |
| `Assets/StreamingAssets/CSharp/FurnitureFunctions.cs` | 32 | 全文 | C# 热脚本示例 | 静态方法计算工坊进度；被 `GetProgressInfo` 调用 | `:1-33` |
| `Assets/StreamingAssets/CSharp/OverlayFunctions.cs` | 35 | 全文 | C# 热脚本示例 | `PowerGridAt/FluidGridAt` 把 Grid 编号映射成覆盖层颜色 | `:11-35` |
| `Assets/Editor/UnitTests/Models/Area/AtmosphereComponentTest.cs` | 217 | 分段 | 单元测试 | 覆盖 CreateGas/DestroyGas/MoveGasTo 对总量、分气量、温度的影响 | `:31-68`、`:144-210` |
| `Assets/Editor/UnitTests/Models/Power/PowerGridTest.cs` | 369 | 分段 | 单元测试 | 电网插拔、充放、容量、可变效率 | `:65-160` |
| `Assets/Editor/UnitTests/Models/Area/WorldGeneratorTest.cs` | 52 | 全文 | 单元测试 | 仅验证 `AsteroidInfo` XML 往返 | `:16-52` |
| `Assets/Editor/UnitTests/Models/SchedulerEditorTest.cs` | 329 | 分段 | 单元测试 | Scheduler 注册/注销/序列化 | `:58-83` |
| `Assets/Editor/UnitTests/Models/BuildableComponentTest.cs` | 424 | 分段 | 单元测试 | 组件 XML/JSON 往返（Workshop/Gas/Power/Visuals） | `:21-45`、`:91-250` |
| `.travis.yml` / `Scripts/travis.sh` | 20 / 16 | 全文 | CI | 两个 JOB：unit-test（unity.sh + test.sh）与 stylecop（check-style.sh） | `.travis.yml:1-18`、`Scripts/travis.sh:1-16` |
| `README.md` | 85 | 全文 | 项目说明/许可 | 已迁往 OrderOfThePorcupine；GPLv3 + CC BY-NC-SA；Unity 5.4.2；quill18 教学定位 | `README.md:3`、`:51-54`、`:71` |

## 全文精读的核心文件统计

- 主表共 **119 条文件/文件组**；其中标记为 **全文** 的 **98 条**（`.cs` 文件共 **76** 个，含 OrderAction、测试、工具类与 StreamingAssets 下的 C# 热脚本；另有 Lua/XML/配置 22 条），标记为 **分段** 的 19 条，另有若干行内注明“检索”的已读子系统。
- 精读核心 .cs 文件（不含测试/工具/纯数据类）约 **55 个**，覆盖主循环、世界/房间/气体/温度/生成、家具/瓦片/管线/组件、Job/JobQueue/Character/全部 State、库存、寻路、电网/液网、脚本与原型系统、调度器/事件、OrderAction、渲染基线、建造交互、Mod 加载。
- 另有 **分段** 精读文件约 20 个（`WorldTime`、`FurnitureManager`、`FurnitureSpriteController`、`CharacterSpriteController`、`OverlayMap`、`DevConsole`、`Ship`、`ShipManager`、`MouseController`、`Settings`、测试文件等）。

## 未读文件与原因

| 未读/未细读范围 | 原因 |
|---|---|
| `Assets/Scripts/UI/DialogBox/**`（存档/读档/Mod/选项/Quest/Trade/新建世界等约 30 个文件） | 属于纯 UI 胶水与面板逻辑，与五大支柱关系弱；仅通过 `WorldController`/`SettingsKeyHolder` 引用点确认其存在 |
| `Assets/Scripts/UI/InGameUI/**` 中除 `DevConsole.cs`、`PerformanceHUDManager.cs` 的菜单/面板（ConstructionMenu、OrderMenu、SettingsMenu、SelectionInfo 等） | 同属 UI 层；只读取了 `DevConsole` 核心分发段与 `PerformanceHUD` 前半部分 |
| `Assets/Scripts/Localization/LocalizationDownloader.cs`（408 行） | 联网下载语言包的辅助工具，不影响模拟架构；只确认被 `LocalizationLoader.Awake` 协程调用 |
| `Assets/Scripts/Localization/LocalizationData.cs`、`TextLocalizer.cs` | 数据包装/文本组件，未影响结论 |
| `Assets/Scripts/UI/InGameUI/DevConsole/DeveloperConsole.CommandTypes/*`（约 900 行） | 命令参数绑定实现；只读了 `DevConsole` 分发与 `ConsoleCommands.xml` |
| `Assets/StreamingAssets/CSharp/SettingsMenuFunctions.cs`（1080 行）、`CommandFunctions.cs`（405 行）、`PerformanceHUDFunctions.cs`（234 行） | 设置菜单/调试命令的具体实现，属工具层；确认了 `FurnitureFunctions.cs`、`OverlayFunctions.cs` 作为热脚本范式即可 |
| `Assets/Scripts/Controllers/InputOutput/CameraController.cs`、`SoundController.cs`、`Controllers/Events/TradeController.cs`、`QuestController.cs`、`TraderShipController.cs`、`SpawnInventoryController.cs` | 通过 rg 标题/公开方法扫描了解职责；与核心模拟解耦，未逐行通读 |
| `Assets/Scripts/Models/Trade/Wallet.cs`、`Trade.cs`、`Trader.cs`、`TraderPotentialInventory.cs`、`Currency.cs`、`Models/Quest/*`、`Models/Health/HealthSystem.cs` 全文 | 只读关键方法/字段（如 `TraderPrototype`、`Quest.Goals`、`HealthSystem` 标志与 `DamageEntity`），属外围宏观脚手架 |
| `Assets/Scripts/UI/Overlay/OverlayDescriptor.cs`、`MouseOverRoomDetails.cs` 等 | 辅助 UI 类 |
| `Assets/Scripts/ImageEffects/**`、`Utilities/SharpZipLib/**`、`Utilities/Priority_Queue/**`（第三方优先队列，仅 JobQueue 未直接使用）、`Utilities/SimplePool.cs`、`MinHeap.cs`、`ImageUtils.cs`、`ColorUtilities.cs` | 第三方/通用工具；未涉及核心逻辑（`FastPriorityQueue` 425 行来自 BlueRaja 风格库，项目寻路用的是自写 `PathfindingPriorityQueue`） |
| `Assets/Plugins/**`（MoonSharp、Mono Compiler、FMOD、Newtonsoft、UnityDebugger DLL） | 第三方二进制，无源码可读 |
| `Assets/Resources/**`（Sprites、Prefab、Shaders、Fonts、Music）、`Assets/UI/**`、`Assets/Icon/**`、`Assets/StreamingAssets/Images/**`、`Audio/**`、`Music/**` | 美术/音频/预制体资产；未逐张检查 |
| `Assets/Editor/UnitTests` 其余测试文件（ScheduledEventTest、PowerNetworkTest、OrderActionTest、FunctionsTest、LuaFunctionsTest、CSharpFunctionsTest 等） | 只读取了 AtmosphereComponent/PowerGrid/WorldGenerator/Scheduler/BuildableComponent 代表性测试，其余通过文件名与 `rg "[Test]"` 统计 |
| `Assets/StreamingAssets/Data/Mods/README.md`、`Assets/StreamingAssets/Settings/Settings.json`、`Settings.xml`、`Headless` 等 | README 仅 4 行占位；Settings 读了前 1200 字节（键名列表） |
| `ProjectSettings/*.asset`、`Assets/_Scenes_/*.unity` | 场景/工程设置是 YAML 大文件，只做关键词检索确认 `WorldController`/`GameController` 节点与 `productName`/`apiCompatibilityLevel`，未解析组件引用关系 |
