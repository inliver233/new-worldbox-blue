# 10-project-porcupine 缺陷与反例目录（BUG_CATALOG）

> 本目录汇总静态精读中发现的真实缺陷、半成品与坏味道，按“严重度（高/中/低）—类型—锚点—触发条件—证据—建议”记录。路径相对 `repos/10-project-porcupine/`。未运行验证的条目以 `[推断]` 标注。共 30 条，供自研 WorldBox-like 时对照避坑。

## 高严重度（会丢数据/丢任务/死功能/运行时崩溃）

| # | 位置 | 类型 | 现象与触发条件 | 证据 | 建议 |
|---:|---|---|---|---|---|
| 1 | `Assets/Scripts/Models/Job/JobQueue.cs:114-153` | 逻辑缺陷 | 角色领任务 `GetJob` 对每个候选先 `RemoveAt(i)` 再判断；不满足“库存可满足且瓦片可达”的任务被永久移出队列，且 `i++` 跳过下一个任务。触发：多角色同时领活、库存被抢、路径被新墙阻断。 | `jobQueue.RemoveAt(i);` 后条件失败分支只有 `DebugLog(" - job failed requirements, test the next.");`，无回插 | 先匹配后删除；队列改为“快照扫描 + 命中移除”；补单测 |
| 2 | `Assets/Scripts/Models/Functions/Parameter.cs:242-255` | 数据丢失 | `Parameter.ToJson()` 在 `foreach` 第一次迭代即 `return contentsJson`，多键参数组只序列化第一个键；家具/组件读档丢参数。触发：任何 `Parameters.HasContents()` 且子键≥2 的家具存档。 | 循环内 `return contentsJson;` | 循环结束后 `return`；补多键 round-trip 测试 |
| 3 | `Assets/Scripts/Models/Character/Character.cs:371-408` + `CharacterManager.cs:119-160` | 数据丢失 | `ToJSon` 把 `stats` 写进 `needsJSon`（`needsJSon.Add(stat.Name, stat.Value)`），`statsJSon` 恒空；`FromJson` 不恢复 `Needs/Stats`。角色读档后属性、需求全部重置。 | `Character.cs:394-400`；`CharacterManager.cs:119-160` | 修正统计写入对象；读档时从原型重建并应用存档值 |
| 4 | `Assets/Scripts/Models/Area/WorldGenerator.cs:91-138`（`:116`） | 算法缺陷 | `for (int k = 0; i < finalPoints.Count; k++)` 用错循环变量；`i≥1` 时内层恒不执行，每次选中 `workingPoints[0]`，最远点采样退化为顺序取点，小行星种子不分散。 | 循环条件 `i < finalPoints.Count` | 改为 `k < finalPoints.Count` 并加分布测试 |
| 5 | `Assets/Scripts/State/NeedState.cs:19-47` | 死功能 | `needPercent` 恒 0、`biggestNeed` 恒 null，两个 `if` 永不成立——需求驱动的“去补氧/去睡觉”任务从未入队。 | `float needPercent = 0f; Need biggestNeed = null;` 后仅 `need.Update` | 在 `foreach` 中记录最严重需求与百分比；与 `Need` 阈值事件统一 |
| 6 | `Assets/Scripts/Models/Area/RoomBehavior.cs:178-185` + `Assets/Scripts/Controllers/Events/QuestController.cs:27` | 未接线 | 全库无 `RoomBehavior.Update`、`QuestController.Update` 调用点；房间行为 `OnUpdate` 与任务面板进度判定不运行（气闸仅靠显式 `CallEventAction` 可用）。 | `rg "RoomBehavior"` / `QuestController` 仅见创建与序列化 | 接入 `EveryFrameUnpaused`/慢更；或在文档标注为未启用 |
| 7 | `Assets/Scripts/Models/Buildable/Components/Workshop.cs:188-191` | 空引用风险 | `if (HaulConditions != null) areAllHaulParamReqsFulfilled = AreParameterConditionsFulfilled(RunConditions.ParamConditions);` 若家具只配 `HaulConditions` 未配 `RunConditions` 则 `RunConditions` 为 null 触发 NRE；且条件源写错（应读 `HaulConditions`）。 | 源码 | 改为读取 `HaulConditions.ParamConditions` 并判空 |
| 8 | `Assets/Scripts/Models/Job/JobQueue.cs:130` + `NeedState.cs:34`、`:42` | 空引用风险 | `GetJob` 直接访问 `job.tile.IsReachableFromAnyNeighbor(true)`；需求任务构造 `new Job(null, ...)`（tile 为 null）。一旦需求任务进入主队列即 NRE（当前被 #5 掩盖）。 | `Job(tile, ...)` 可传 null | 入队/派工前判 `tile == null` 走专门流程 |
| 9 | `Assets/Scripts/Models/Buildable/Furniture.cs:386-392` | 逻辑缺陷 | `HasComponents => components != null \|\| components.Count != 0` 恒真；应使用 `&&` 或仅判断 `Count != 0`。 | 布尔短路写反 | 修正并补测试 |
| 10 | `Assets/Scripts/Models/Job/Job.cs:131-132` | 逻辑缺陷 | 拷贝构造把 `other.jobWorkedLua` 同时复制给 `jobCompletedLua`；`Clone()` 出的任务在完成时多调一次 worked 回调、丢失 completed 回调。 | `jobCompletedLua = new List<string>(other.jobWorkedLua);` | 改为复制 `other.jobCompletedLua` |
| 11 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:161-166` [推断] | 算法可疑 | `GetNeighbours(true,false,true)` 返回 `[0]=N,[1]=E,[2]=S,[3]=W,[4]=NE,[5]=SE,[6]=SW,[7]=NW`；`AddDiffusionFromSource(wall, tile.North(), neighbours[5], tile.South(), neighbours[6])` 把 N 行的左右斜角取成 SE/SW（应为 NW/NE），四个方向重复 (N,S)/(E,W) 组合；角部传热权重可能错位。 | `TemperatureDiffusion.cs:151-170` 对照 `Tile.cs:367-381` | 用单测验证扩散矩阵；修正下标 |
| 12 | `Assets/Scripts/Models/Character/Character.cs:266-274` + `JobState.cs:100-122` [推断] | 状态不一致 | `PrioritizeJob(job)` 先中断旧状态：若旧状态是 `JobState`，`AbandonJob` 会把旧任务 `CancelJob()` 后重新 `Enqueue`，随后又 `SetState(new JobState(this, job))`。若传入的正是同一任务实例，任务同时在全局队列又被当前角色占用，可能被其他角色抢走并双重完成。 | `AbandonJob` 末尾 `jobQueue.Enqueue(Job)`；`PrioritizeJob` 直接建 `JobState` | 优先任务前从队列移除；状态机增加 claimed 标志 |
| 13 | `Assets/Scripts/Models/Area/RoomManager.cs:212-260`、`:378-379`、`:222-224` | 数据一致性（作者 FIXME） | 拆/合房间时 `oldRoom`/`oldRooms` 已被 `Remove` 但后续仍读其数据（作者注释 “requires using stale data”）；`oldRoom.TileCount > 0` 只打错误日志，气体分配可能失真。触发：在已有房间内反复隔墙/拆墙。 | 源码 `FIXME` | 用不可变快照传递旧房间气体与瓦片数 |
| 14 | `Assets/Scripts/Models/Events/HeadlineGenerator.cs:51-67` | 越界/错位 | `index = random.Next(0, Headline.Count + headlinesQueue.Count)`，随后 `if (index > Headline.Count)` 才出队；`index == Headline.Count` 落入 else 访问 `Headline[index]` 越界（当队列为空且 `Next` 上界=Count 时不可能等于 Count；仅当队列非空时 Count 分界错误）。 | 边界 `>` 应为 `>=` | 改用独立随机选择逻辑并补测试（已有 `HeadlineGeneratorTest` 未覆盖边界） |

## 中严重度（功能偏差/性能/维护风险）

| # | 位置 | 类型 | 现象与触发条件 | 证据 | 建议 |
|---:|---|---|---|---|---|
| 15 | `Assets/Scripts/Models/Time/WorldTime.cs:25` | 公式缺陷 | `SecondsPerYear = SecondsPerDay * 4` 少乘 `DaysPerQuarter(15)`，只影响 `Year/Quarter` setter，读取用的 `Years => Quarters/4` 正确。 | 与 `SecondsPerQuarter = SecondsPerDay * DaysPerQuarter` 对照 | 改为 `SecondsPerQuarter * 4` |
| 16 | `Assets/Scripts/Models/InputOutput/ModsManager.cs:127` | 拼写错误 | `LoadFunctions("PerfanceHUDCommands.lua", "PerformanceHUD")` 指向不存在的文件，`PerformanceHUDCommands.lua` 实际不加载（仅打 “file not found” 日志）。 | 文件名对照 | 修正拼写；把文件名集中为常量清单并测试 |
| 17 | `Assets/Scripts/Models/Area/RoomManager.cs:171-194` | 语义不一致/待核 | `EqualiseGasByTile` 注释说跳过 null room（即室外），但 `World.FillTilesArray` 把瓦片 `Room` 设为 `OutsideRoom` 对象（`World.cs:484`），跳过条件只对临时 null 生效；作者 TODO “Verify that gas still leaks to the outside somehow.” 若室外房 `TileCount==0`，`EqualizeRooms` 的目标压力会除零 [推断]。 | `RoomManager.cs:176-178` 对照 `World.cs:484`、`AtmosphereUtils.cs:30` | 明确室外语义（无限气库 or 泄漏到真空），加守卫 |
| 18 | `Assets/Scripts/Models/Job/JobQueue.cs:266-271` | 逻辑无效 | `ReInsertHelper` 使用 `jobQueue.Reverse(); Enqueue(job); jobQueue.Reverse();` 对 `SortedList` 排序结果无效，同优先级任务相对顺序不可控。 | `SortedList` + `DuplicateKeyComparer` 语义 | 使用稳定次级键（创建序号）排序 |
| 19 | `Assets/Scripts/Models/Functions/Parameter.cs:257-277` | 序列化缺陷 | `FromJson` 以 `valueToken.Children().Count() > 1` 判断嵌套组，单子键组会被当成标量；与 `ToJson` 缺陷叠加导致参数往返不保真。 | 源码 | 使用显式类型标记或自描述 schema |
| 20 | `Assets/Scripts/Models/Functions/Parameter.cs:78-95` | 坏味道 | 索引器访问不存在键时自动新建空 `Parameter` 并插入字典；拼写错误静默制造新字段。 | `contents.Add(key, new Parameter(key)); return contents[key];` | 读用 `Get`（不存在返回默认）与写用 `Set` 分离 |
| 21 | `Assets/Scripts/Models/Job/Job.cs:485-495` | 脆弱逻辑 | `GetName()` 先按 `Type` 查家具原型并本地化，异常则用 `Type` 本地化；`Type == null`（工坊搬运任务、Need 任务）时返回本地化的 null 键。 | 代码 `try/catch` 吞异常 | 空类型返回明确占位名 |
| 22 | `Assets/Scripts/Models/Job/Job.cs:118-143` | 克隆缺陷 | 除 #10 外，拷贝构造未复制 `jobTimeRequired`、`jobRepeats`、`IsNeed`、`Critical`、`canTakeFromStockpile`、`JobTileType` 等字段，`Clone()` 的任务语义可能丢失。 | 逐字段对照 `:64-90` 与 `:118-143` | 统一 `Clone` 测试 |
| 23 | `Assets/Scripts/Models/Buildable/Components/FluidConnection.cs:201-210`、`FluidNetwork.cs:48-57` | 半成品 | 液网 `PlugIn` 首次就建新 Grid 并 TODO“会产生通用流体系统…不理想”；`FluidConnection.CanFunction` 调名为 `HasPower` 的方法。 | 源码 `TODO` | 按 `FluidType` 做多个子网；重命名接口 |
| 24 | `Assets/Scripts/Models/Buildable/Components/GasConnection.cs:95-101` | 半成品 | 产气仅按 `curGasPressure < MaxLimit` 判断，TODO 自认无上限/舍入误差风险；气体网络未作为独立 `AtmosphereComponent`。 | 源码 `TODO` | 限制单步注入量并做总量守恒测试 |
| 25 | `Assets/Scripts/Controllers/InputOutput/MouseController.cs` + `BuildModeController.cs:188-221` | 临时标记 | `Tile.PendingBuildJobs` 需手工配对增删（`Tile.cs:110-112` FIXME “terrible way”）；同格已有施工任务时会 `CancelJob` 替换，边界容易漏清理。 | `Tile.cs:110-112`、`BuildModeController.cs:196-204` | 改为按瓦片索引的不可重复集合 + 事件维护 |
| 26 | `Assets/Scripts/Pathfinding/Cache.cs`（全文件） | 死代码 | 容量 20 的 LRU 路径缓存实现完整但全库无调用点；寻路完全没有路径缓存。 | `rg "new Cache"` 无结果（除文件自身） | 接入并配合版本失效（瓦片/家具变化递增版本号） |
| 27 | `Assets/Scripts/UI/Overlay/OverlayMap.cs:485`、`Assets/StreamingAssets/LUA/Overlay.lua:32` | 小缺陷 | `Debug.Assert(v>=0 && v<256)` 仅在开发构建生效；`multiplier = 12,8` 在 Lua 中为逗号表达式（等价于 `multiplier = 8`）。 | 源码 | 运行时夹取返回值；修正 Lua 小数写法 |
| 28 | `Assets/Scripts/State/MoveState.cs:82-95`、`HaulState.cs:82` | 遗留/浪费 | 移动中途遇到新墙要到格边才发现并 `Finished()`，作者 FIXME 自认“浪费一堆时间走向死路”；`HaulState.PickupMaterial` 中多出一句无配对的 `Profiler.EndSample()`。 | 源码 `FIXME` 与 `Profiler.EndSample()` | 订阅瓦片变更让受影响角色路径失效；移除无配对 Profiler |
| 29 | `Assets/Scripts/UI/InGameUI/DevConsole/DevConsole.cs:790-800` 等 | 设计注意 | 控制台与热脚本可执行 `Run_LUA`、操作任意全局对象；`DevConsole` 通过 `KeyboardManager.TriggerActionIfValid("DevConsole")` 轮询；属开发工具，不应进入发行版的玩家可见面。 | `ConsoleCommands.xml:14` | 发行版关闭 DevConsole/热编译开关 |
| 30 | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:63-114` | 安全 | C# 热脚本在进程内编译并反射调用任意 `public static` 方法，无沙箱/签名/白名单；Lua 侧也 `RegisterGlobal` 暴露了 `WorldController/Settings/Scheduler` 等对象。仅适用于可信 Mod。 | 源码；`LuaFunctions.cs:19-47` | 发行环境禁用或隔离到独立进程/AppDomain；Lua 白名单 |

## 附：结构性“未竟之处”清单（非缺陷，但影响完整度）

- `Scheduler.Events` 不包含 `eventsToAddNextTick`（注释自认，`Scheduler.cs:61-68`）；`ClearFinishedEvents` 每帧 O(n)（`:181-183`）。
- `GameEventManager` 仅克隆第 0 个 `GameEvent` 原型（`GameEventManager.cs:23`），多数剧本无法并存。
- `Character.FixedFrequencyUpdate` 直接 `throw new NotImplementedException()`（`Character.cs:366-369`，当前未注册到 slow 列表所以不触发）。
- `Tile.GetNeighbours` 固定返回长度 10 数组并在默认情况下用 LINQ `Where(...).ToArray()`（`Tile.cs:367-399`）；`TemperatureDiffusion` 等调用方按固定下标索引，属实心但脆弱契约。
- `World.ResizeWorld` 不支持缩小（`World.cs:375-394`）。
- `World.ReadJson` 未重建 `roomGraph`（`World.cs:365` 只建 `tileGraph`），依赖惰性重建（`Path_AStar.cs:48-51`）。
- `BuildModeController.IsTilePartOfPressuredRoom` 仅阻止拆 `Wall` 标签家具在“有压/真空”之间的格（`BuildModeController.cs:425-456`），对门/其他封闭家具不生效。
- `World.TilesToJson` 只存非 `Empty` 瓦片，`Tile.Room` 默认 `OutsideRoom` 的“地板在室外”情况靠 `RoomID=-1` 表示（`Tile.cs:573-583`、`DefaultStartArea.sav`）。
- `Room.ID`/`RoomBehaviors` 用 `RoomManager` 列表下标（`Room.cs:32-38`、`RoomBehavior.cs:408-414`），运行期拆分/合并后下标漂移，存档只保证按恢复顺序一致。
- 项目 README 自称教学骨架（`README.md:16-36`），多个系统（贸易、飞船、任务、需求恢复、房间行为更新）处于“可演示但未接线”状态。
