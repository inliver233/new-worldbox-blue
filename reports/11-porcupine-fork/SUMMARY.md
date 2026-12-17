# 11-porcupine-fork 精炼摘要

- 项目：Project Porcupine（OrderOfThePorcupine 社区分叉） | 来源：https://github.com/OrderOfThePorcupine/ProjectPorcupine | commit：`19792e9d`（本地仅单条提交，2025-01-02） | 许可证：代码 GPL v3.0 / 资产 CC BY-NC-SA 3.0 / 原教程 MIT
- 技术栈：Unity 2017.4.22 + C# + MoonSharp Lua + 运行时 Mono.CSharp 编译；Newtonsoft.Json；FMOD；SharpZipLib | 规模：1483 文件、约 78MB；`Assets/Scripts` 约 39.5K 行 + `Assets/Editor` 4.1K 行（22 个单测文件）；18 个原型 JSON、13 个 Lua、6 个 C# 脚本
- 架构范式：OOP 模型 + C# 事件 + JSON 原型数据驱动 + Lua/C# 字符串回调表 + 轻量家具组件（非 ECS）；全局静态单例（`World.Current`/`TimeManager.Instance`/`PrototypeManager.*`）为主
- 一句话定位：面向“类 Dwarf Fortress / RimWorld 太空基地建造”的教学级骨架——瓦片网格 + 状态机小人 + JSON/Lua 可定制家具/房间/大气/温度/电力/流体/工坊，并附 Mod 加载、DevConsole、设置模板、覆盖层与单测
- 成熟度：停滞/维护尾声（alpha）。功能面很宽但 67 TODO / 22 FIXME / 3 HACK（仅 `Assets/Scripts`），`GameVersion` 仍是占位符，存在多处可验证缺陷；本地 git 被压缩为单提交，**无法仅凭本仓库划分“分叉新增 vs 原版已有”**

## 五大精华
1. **房间粒度大气/温度**：`RoomManager.DoRoomFloodFill/ActualFloodFill` 在封/拆墙与瓦片变化时洪水填充重建房间，并只对 `Room.GetBoundaryTiles()` 建 `diffusion[R,R]` 温度扩散矩阵（`TemperatureDiffusion.AddDiffusions`），气体/热能以 `AtmosphereComponent{TotalGas, ThermalEnergy, gasses}` 聚合（`AtmosphereComponent.cs:39-267`）。
2. **数据组件化家具**：`BuildableComponent` + `[BuildableComponentName]` 反射发现 + JSON `Components{PowerConnection,FluidConnection,GasConnection,Workshop,Visuals}` + `Parameter` 参数条件表；`oxygen_generator`/`fission_reactor`/`heater` 零 C# 代码完成组合（`Furniture.json:267-363,426-526`；`BuildableComponent.cs:306-327,393-437`）。
3. **统一 Job/OrderAction 体系**：家具建造/拆除/卸载/挖掘共用 `OrderAction.CreateJob`→`Job(RequestedItems 区间 + DeliveredItems + 事件)`；`JobManager.GetJob` 两遍扫（角色类别优先级→任务优先级→`Pathfinder.FindMinPathTime` A* 剪枝）；Lua 用 `Job.__new` 自定义 stockpile/矿机/克隆舱任务（`JobManager.cs:76-155`；`Job.cs:324-376`；`Furniture.lua:160-238`）。
4. **快/慢更新轮转 + 固定频率**：`TimeManager` 5 tick/s、6 档倍速、`EveryFrameUnpaused/FixedFrequencyUnpaused` 事件、`IUpdatable` 慢桶 10 帧轮转累计 delta、`RunNextFrame` 延迟执行（`TimeManager.cs:17-250`；轮转 `:223-250,306-312`）。
5. **双层寻路**：`Path_TileGraph`（局部重建）+ `Path_RoomGraph`（门为边，外部 cost=10，惰性重建）+ `Path_AStar`（`maxPathTime` 早停）+ `FindPathToInventory` 先房间图后单格 A*（`Pathfinder.cs:43-144`；`Path_TileGraph.cs:57-101`；`Path_RoomGraph.cs:55-110`）。

6. **电网/流体“可插拔网格”求解**：`Utility` 沿邻接 `UpdateGrid` 合并成 `UtilityGrid`，`PowerNetwork` 每 1 秒 `Tick`：统计稳定产/需→按需启停可变输出→充/放储能→算可变效率→`IsOperating`；`PowerConnection` 用参数名代理读写 `Furniture.Parameters`，`oxygen_generator` 按效率产气（`UtilityGrid.cs:162-340`、`PowerConnection.cs:44-140,271-291`）。
7. **可序列化 Scheduler 与系统化调试/Mod 设施**：`Scheduler/ScheduledEvent`（双缓冲入队、Cooldown/Repeats、`ToJson/FromJson`）驱动自动存档/头条/商船来访；`DevConsole` 反射注册 `[Command]/[Parser]` 命令；`SettingsTemplate.json` 声明设置项、`SettingsKeyHolder` 强类型属性包装；`ModsManager` 把 Mod 当“同名文件覆盖”的基础内容叠加层（`Scheduler.cs:32-233`、`DevConsole.cs:990-1012`、`Settings.cs:138-199`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 房间粒度气体/温度 + 延迟重建：`RoomManager.cs:490-590`、`TemperatureDiffusion.cs:96-140`、`AtmosphereUtils.cs:16-45`
- [Must] `BuildableComponent` + `[BuildableComponentName]` + 参数条件表：`BuildableComponent.cs:102-151,306-327,393-437`
- [Must] `OrderAction`/`Job`/`RequestedItem` 统一任务模型：`OrderAction.cs:19-133`、`Job.cs:66-376`、`RequestedItem.cs:16-82`
- [Must] `TimeManager` 事件 + 10 桶慢更新轮转：`TimeManager.cs:175-250,306-312`
- [Should] `UtilityGrid.Tick` 产需→按需发电→储能→可变效率 + `IPluggable`：`UtilityGrid.cs:162-340`、`PowerConnection.cs:245-291`
- [Should] `OverlayDescriptor/OverlayMap` Lua 取样 0-255 覆盖层：`OverlayMap.cs:243-300,466-520`、`Overlay.lua:1-73`
- [Should] `Scheduler/ScheduledEvent` 可序列化定时事件 + 自动存档：`Scheduler.cs:164-233`、`AutosaveManager.cs:30-144`
- [Should] `RoomBehavior` 房间行为（所需家具类型/标签计数 + Size 校验 + `ControlledFurniture` 收集 + Lua `CallEventAction`）：`RoomBehavior.cs:333-385`、`RoomBehavior.lua:14-71`
- [Should] `RequestedItem{Min,Max}` + `Inventory.Claim` 带 120 秒时效的库存预留 + `InventoryCreated` 事件唤醒挂起任务：`Inventory.cs:24-27,110-160`、`Job.cs:378-416`
- [Nice] `PerformanceHUD` 原型分组 + `SpriteToJson` 编辑器资产生成 + `HeadlineGenerator` 随机头条：`PerformanceHUDManager.cs`、`Assets/Editor/SpriteToJson.cs`、`HeadlineGenerator.cs:14-88`

## 避坑与不要照抄 Top 3
1. **`Parameter` 字符串参数树 + `ToJson` 只写首个子键**（`Parameter.cs:195-208`）：多参数家具存档后只剩第一个参数；外加 `ToFloat` 每次 `TryParse`、缺键自动插入。
2. **半成品与死代码**：`NeedState.Update` 的 `needPercent/biggestNeed` 从未赋值→需求系统不产生任务（`NeedState.cs:21-46`）；`RoomBehavior.Update` 无人调用（`RoomBehavior.cs:178-185`）；`Job` 拷贝构造把 `jobWorkedLua` 拷给 `jobCompletedLua`（`Job.cs:156`）；`WorldGenerator.GeneratePoints` 内层 `for(k…)` 条件写成 `i < finalPoints.Count`（`WorldGenerator.cs:107`）；`TemperatureDiffusion` 重建条件 `Count != diffusion.Length` 恒真（`:156`）；`InventoryManager.RemoveInventoryOfType` 的 `onlyFromStockpiles` 条件写反（`:260-271`）；`Random.Range(0, Count-1)` 多处（`TradeController.cs:51,144`）。
3. **运行时 C# 编译脚本 + 首参类型路由 + 场景往返后原型不重置**：`CSharpFunctions.cs:72-126` 用 Mono.CSharp；`EventActions.Trigger` 用 `parameters[0].GetType().Name` 选域（`Models/Events/EventAction.cs:103-110`）；`PrototypeManager/FunctionsManager.Initialize` 的 `isInitialized` 守卫导致重返 `_World` 不刷新（`PrototypeManager.cs:137-142`）。

## 独特亮点（其他项目没有的）
- 家具“输入点/输出点/工作点偏移”与工作点占位保护（`BuildableJobs.cs:54-98`、`World.cs:257-294`）
- `GasConnection` + 气闸房间行为（`RoomBehavior.json` + `Furniture.lua:46-111` 压差泵控制）形成“门-泵-房间”闭环
- `Workshop` 通用“输入槽→加工时间→输出槽”组件 + `SourceDataInfo{Value|FromParameter|FromFunction}` 三选一的数据表达式
- 覆盖层完全由 Lua 函数 + 调色板描述（`Overlay.json`/`Overlay.lua`）
- `Mods` = 同名文件覆盖加载（基础 StreamingAssets 即 Mod 0）
- 走“参数条件表”驱动动画与运行条件：`Visuals.UseAnimation` 按 `{"param":"IsTrue"}` 切动画/按参数值取帧索引，`Workshop/Visuals/PowerConnection` 共用同一套条件求值器（`BuildableComponent.cs:225-258,393-437`、`Visuals.cs:62-87`）
- 把“商品库存/稀有度/余额”模板化为 `TraderPrototype`，由定时事件触发商船并结算（`TraderPrototype.cs:77-121`、`TradeController.cs:29-149`）

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 用“房间聚合 + 边界缓存”做气体/温度，另以逐格层处理元素/流体，可兼得策略深度与性能；给房间稳定 ID，不要用列表下标。
- 建筑/物种/事件尽量“数据 + 组件 + 脚本回调”，但要强类型参数与显式脚本域，不要全字符串树。
- 调度用“事件 + 固定频率 + 慢更新轮转 + 下一帧队列”，并显式规定系统阶段顺序。
- 任务系统“Requested/Delivered + 事件驱动唤醒（Claim 带时效）”比轮询好用；寻路用“房间图粗路径 + 单格 A*”并加缓存/分帧。
- 存档从第一天带 `saveVersion` + 每系统显式 ToJson/FromJson；避免把实例状态放静态原型。

## 局限与未验证项
- MouseController、多数 UI、Ship.cs 后半、Trade 其余、Health、Localization 后半、Editor 单测未逐行读；未运行游戏或单测（任务纪律禁止 build/run），REPORT §12 缺陷均为静态阅读结论，未实机验证触发。
- 未访问 `repos/10-project-porcupine`；无 CHANGELOG 与提交历史，“分叉新增”判定只依据 README/CONTRIBUTING/代码遗留（XML 数据文件残留、Unity 版本文档漂移、`PerformanceHUD`“new FPS counter”注释等）。
- 文档与代码不一致：`CONTRIBUTING.md:99` 写 Unity 5.6.2 而 `README.md:69` 要求 2017.4.22；`Data/Mods/README.md` 仍教用 `Furniture.xml` 而代码只读 `Data/Prototypes/*.json`；`LocalizationDownloader` 绑定占位版本号的 GitHub URL 疑似失效。

## 关键源码路径
- `Assets/Scripts/Models/Time/TimeManager.cs:175-250` — 模拟时钟入口与轮转更新
- `Assets/Scripts/Models/Area/World.cs:350-404` — 存档全状态清单
- `Assets/Scripts/Models/Area/RoomManager.cs:213-423,490-590` — 房间洪水填充与气体迁移
- `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:96-205` — 温度矩阵与热源
- `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:102-151,306-327` — 组件反射与 JSON
- `Assets/Scripts/Models/Job/JobManager.cs:76-155` — 选任务两遍扫描
- `Assets/Scripts/Models/Character/Character.cs:323-361` — 角色决策链
- `Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162-340` — 电网求解
- `Assets/Scripts/Models/InputOutput/ModsManager.cs:76-195,249-358` — 原型与 Mod 加载
- `Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300,466-520` — 覆盖层烘焙
- `Assets/StreamingAssets/Data/Prototypes/Furniture.json:267-363` — 组件组合家具原型
- `Assets/StreamingAssets/LUA/Furniture.lua:46-111,160-238` — 气闸门与 stockpile Lua

## 置信度与推荐精读指数
- 置信度：高（核心模型/时间/房间/大气/温度/电力/工坊/任务/寻路/状态机/Mod/存档的 40+ 核心文件均全文精读并核对行号） | 精读指数：★★★☆ | 原文报告：`reports/11-porcupine-fork/REPORT.md`（约 2.19 万中文字）；配套 `ESSENCE.md`（14 条精华）、`APPENDIX.md`、`READING_LOG.md`、`notes/`（4 篇 Agent Note，verify=ok）
