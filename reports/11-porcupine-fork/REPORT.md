# 11-porcupine-fork 深度调研报告：Project Porcupine（OrderOfThePorcupine 社区分叉）

> 说明：除非另行注明，本文所有 `路径:行号` 均相对仓库根目录 `repos/11-porcupine-fork/`；行号对应本次（2026-12-17）本地快照。标注 `[推断]` 的为基于仓库内证据的推理，`[归纳]` 为跨文件归纳，`[自述]` 为仓库 README/注释的自述且未经独立验证。

## 0. 元信息与仓库速览

| 项 | 值 |
|---|---|
| 项目 | Project Porcupine（OrderOfThePorcupine fork） |
| 来源 | https://github.com/OrderOfThePorcupine/ProjectPorcupine |
| 本地路径 | `repos/11-porcupine-fork` |
| 本地快照 commit | `19792e9d458f20cabb971c4b60e8b349ea1130cf`，提交时间 `2025-01-02T15:00:00-06:00`，提交说明 `Update BuildGame.cs (#267)`（本地 `git log` 仅此单条，疑似压缩快照，不能据此统计活跃度） |
| 许可证 | C#/Lua/XML 代码 GPL v3.0；非代码资产 CC BY-NC-SA 3.0；原始教程文件（无社区代码）为 MIT（`README.md:44-57`） |
| 引擎/语言 | Unity（README 要求 Unity 2017.4.22，`README.md:69`；而 `CONTRIBUTING.md:99` 仍写 Unity 5.6.2，属陈旧文档）；C# + MoonSharp Lua + 运行时 Mono.CSharp 编译；Newtonsoft.Json；FMOD；SharpZipLib（`Assets/Scripts/Localization/LocalizationDownloader.cs:13`） |
| 规模 | 1483 个文件（不含 `.git`），目录约 78MB；`.cs` 266 个，`Assets/Scripts` 游戏脚本约 39.5K 行，`Assets/Editor` 约 4.1K 行（含 22 个单元测试文件），`Assets/Plugins` 下 `fmod.cs`/`fmod_dsp.cs` 约 6.2K 行；Lua 13 个文件；`Assets/StreamingAssets/Data/Prototypes/*.json` 18 个；`Data/*.xml` 18 个（遗留）；`WorldGen/*.json`、`*.xml`、`*.sav` |
| 维护状态 | 停滞/维护尾声。功能面已远超经典“星港建造”小教程（房间、气体、温度、电力、流体、工坊、贸易、舰船、任务、调度器、DevConsole、设置菜单、本地化在线更新），但 TODO/FIXME/HACK 密集：`Assets/Scripts` 中 67 个 TODO、22 个 FIXME、3 个 HACK，另有 Lua 与 Editor 内标记；且有大量可验证的功能性缺陷（见 §12）。`GameController.GameVersion` 仍是占位字符串 `"Someone_will_come_up_with_a_proper_naming_scheme_later"`（`Assets/Scripts/Controllers/GameController.cs:17`、`Assets/Scripts/Models/Area/World.cs:26`），说明项目自视为未发布 alpha。 |
| 一句话定位 | 面向“类 Dwarf Fortress / RimWorld 的太空基地建造”的 Unity 教学级骨架：瓦片网格 + 自治小人状态机 AI + 由 JSON 原型与 Lua/C# 脚本驱动的高可定制家具/房间/气体/温度/公用设施系统，并附 Mod 加载、调试台与单元测试基础设施。 |

**分叉身份与演进线索（只依据本仓库内证据）**：`README.md:1` 徽章与仓库 URL 指向 `OrderOfThePorcupine/ProjectPorcupine`；`CONTRIBUTING.md:12-30` 指导旧 fork 将 upstream 切到 `OrderOfThePorcupine/ProjectPorcupine`；`LocalizationDownloader.cs:50-52` 从 `OrderOfThePorcupine/Localization` 仓库拉取本地化 zip；`README.md:39-42` 仍注明项目由 quill18 创建。因此可确认：这是对 quill18 原创 Project Porcupine 的社区接手分叉。但**本仓库内没有 CHANGELOG 或迁移文档，且本地 git 历史被压缩为单次提交**，无法仅凭本仓库精确划分“哪些系统是分叉新增、哪些原版已有”。本文的处理原则是：对每个系统标注其在**本快照中的真实实现状态**，并仅用代码内的措辞/文件名/遗留物作为“较晚演进”的弱线索[推断]，例如：
- `Assets/StreamingAssets/Data/*.xml` 与 `WorldGen/*.xml` 仍存在但已无代码读取（`ModsManager.cs:249-268` 只读 `Data/Prototypes/*.json`；`DialogBoxNewGame.cs:91` 生成 `.json` 文件名），是“早期 XML 数据驱动 → 后期 JSON 原型”迁移的遗留[推断]。
- `CONTRIBUTING.md` 的 Unity 版本（5.6.2）落后于 README（2017.4.22），`Mods/README.md:1-8` 仍教人放 `Furniture.xml`，说明文档更新慢于系统演进。
- 明确带有“新/重做”气味且修改痕可见的模块：`Models/Scheduler`（含 `SchedulerEditorTest`）、`Models/Prototypes`（JSON）、`Buildable/Components/*`（`BuildableComponent` 抽象基类 + 反射发现，注释提到“For now it's meaningless to connect to multiple utilities, and behavior isn't well defined”）、`RoomBehavior`、“PerformanceHUD (new FPS counter)”（`PerformanceHUDManager.cs:14`）。它们是否是分叉独有需对照原版才能定论，本文一律不宣称“分叉独有”为事实。
- 经典教程痕迹仍在：`World.SetupWorld`、`JobManager` 两遍扫描、`Stockpile_UpdateAction` 等都是初代设计延续（`Job.cs:25-26` 注释风格与 `Tile.cs:100` 的照搬都指向 quill18 教程血统）[推断]。

## 1. 项目定位与架构总览

### 1.1 设计目标与定位（据代码而非营销语）

- **双用途骨架**：README 自述是 Unity 全流程教程 + 可复用的“瓦片地图 + 自治小人 + XML/Lua 可定制家具”游戏骨架（`README.md:16-32`，属 [自述]）。代码事实与之一致：核心模拟是一个单场景 Unity 游戏，`_World` 场景中的 `WorldController` 承载全部模型与精灵控制器（`WorldController.Start`，`Assets/Scripts/Controllers/WorldController.cs:120-190`）。
- **数据驱动是主轴**：家具、瓦片、公用设施、房间行为、库存、需求、任务、交易者、舰船、游戏事件、调度事件、覆盖层、控制台命令、设置模板、性能 HUD 分组、职业类别共 16 类“原型”，全部由 `ModsManager` 从 `StreamingAssets/Data/Prototypes/*.json` 加载并灌入 `PrototypeManager` 的静态 `PrototypeMap<T>`（`Assets/Scripts/Models/Prototypes/PrototypeManager.cs:17-165`，`Assets/Scripts/Models/InputOutput/ModsManager.cs:76-94, 249-268`）。行为逻辑则以 Lua（主）与少量 C#（次）脚本挂在原型上，通过 `FunctionsManager` 按命名空间路由（`Assets/Scripts/Models/Functions/FunctionsManager.cs:148-172`）。
- **“可运行的教学项目”而非成品游戏**：没有主菜单→存档→核心循环之外的产品化流程；存档是直接 `JObject` 序列化（`World.cs:350-404`），且大量状态未入档（见 §9）；玩法目标（任务）只有 4 条原型数据（`Data/Prototypes/Quest.json`）。

### 1.2 顶层模块图

```
Unity 场景 MainMenu / _World
  ├─ 持久单例: GameController (DontDestroyOnLoad)  ── Update() → TimeManager.Instance.Update(dt)   [GameController.cs:71-74]
  ├─ Unity 生命周期控制器:
  │    MainMenuController (菜单场景初始化 ModsManager/PrototypeManager/Settings)
  │    SceneController (静态: 切场景/新世界参数) 
  │    WorldController (OnEnable 初始化系统并建 World; Start 建全部 SpriteController 与输入/UI 控制器)
  │        ├─ InputOutput: MouseController / BuildModeController / CameraController / SoundController
  │        ├─ Events: QuestController / SpawnInventoryController / TradeController / TraderShipController
  │        └─ Sprites: Tile/Character/Furniture/Utility/Job/Inventory/ShipSpriteController
  └─ 纯 C# 模型层 (无 MonoBehaviour, 由 WorldController/World 组合):
       World ──┬─ Tile[,,] tiles (三维网格, 含 Room/Characters/Furniture/Utility/Inventory)
               ├─ RoomManager (房间列表/洪水填充/气体均衡) ── Room (AtmosphereComponent + RoomBehavior 字典)
               ├─ TemperatureDiffusion (房间间扩散 + 热源) + TemperatureValue
               ├─ FurnitureManager / UtilityManager / CharacterManager / InventoryManager
               ├─ JobManager (按 JobCategory 分桶的 HashSet<Job>)
               ├─ PowerNetwork / FluidNetwork (UtilityGrid 集合) 
               ├─ GameEventManager / ShipManager / Wallet / CameraData / TimeManager(全局单例)
               └─ Path_TileGraph / Path_RoomGraph (延迟构建, 可变失效/局部重建)
       PrototypeManager (16 类 PrototypeMap<T>)  ← ModsManager 加载 JSON/Lua/C#
       FunctionsManager (13 个 Functions 命名空间) ← LuaFunctions(MoonSharp) + CSharpFunctions(Mono.CSharp)
       Scheduler.Current (定时事件, 挂靠 TimeManager.EveryFrameUnpaused)
       Settings / SettingsKeyHolder (静态字典, user Settings.json + SettingsTemplate.json 默认值)
       LocalizationTable / LocalizationLoader / LocalizationDownloader
       UI 层 (MonoBehaviour): DevConsole / SettingsMenu / PerformanceHUD / DialogBox* / OverlayMap / ContextMenu / GameMenu
```

### 1.3 全模块覆盖表（§7 强制项）

| 顶层目录/模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `Assets/Scripts/Controllers` | 场景与输入/渲染协调 | `WorldController.cs`(286)、`GameController.cs`(96)、`SceneController.cs`(113)、`BuildModeController.cs`(843)、`MouseController.cs`(851)、`CameraController.cs`(275)、`Sprites/*`、`Events/*` | 全文读 WorldController/GameController/SceneController/BuildModeController 前半/FurnitureSpriteController 前半；其余检索 | MonoBehaviour 持有模型；SpriteController 订阅 Manager 事件增量更新 GameObject；输入模式用 `MouseMode` + IMouseHandler 注册 | 模型/表现事件驱动解耦；场景切换前清实例（`SceneController.CleanInstancesBeforeLoadingScene`） |
| `Models/Area` | 世界、生成、房间、气体、温度 | `World.cs`(672)、`WorldGenerator.cs`(281)、`RoomManager.cs`(591)、`Room.cs`(276)、`RoomBehavior.cs`(438)、`AtmosphereComponent.cs`(328)、`TemperatureDiffusion.cs`(206)、`TemperatureUnit.cs`(138) | 全文 | 瓦片三维数组；房间=连通瓦片集，由 2D 洪水填充在封墙/拆墙/换瓦片时重建；气体按“房间总气量+比例+热能”聚合；温度在房间图上有向扩散矩阵 | 房间粒度气体/温度聚合、只对边界瓦片建扩散矩阵、`RunNextFrame` 延迟重建 |
| `Models/Buildable` | 家具、瓦片类型、公用设施与可插拔组件 | `Furniture.cs`(1343)、`FurnitureManager.cs`(231)、`Tile.cs`(762)、`TileType.cs`(201)、`Utility.cs`(668)、`UtilityManager.cs`(159)、`Components/*`：BuildableComponent/Power/Fluid/Gas/Workshop/Visuals | 全文 | 原型 Clone 实例化；组件用 `[BuildableComponentName]` 反射发现并 JSON 反序列化；组件参数存 `Furniture.Parameters`（全字符串字典）；`RequiresFast/Slow` 决定注册到 TimeManager 的 IUpdatable | 家具“数据组件化”（能力开关、参数条件、动画驱动）不写子类爆炸；工作点/输入点/输出点偏移 |
| `Models/Character` | 角色实体与外观数据 | `Character.cs`(588)、`CharacterManager.cs`(186)、`CharacterNameManager.cs`(65)、`Stat.cs`(53) | 全文 | 静态自增 ID；每角色持有 `Need[]`、`Stats`、`Priorities`；状态机字段 `state/stateQueue/globalStates`；`IUpdatable` 每帧更新 | 需求作为全局状态每帧跑；状态用 Enter/Update/Exit/Interrupt 与 `NextState` 链 |
| `Models/Job` | 任务模型、队列、职业类别、需求、请求物品 | `Job.cs`(737)、`JobManager.cs`(180)、`JobCategory.cs`(80)、`Need.cs`(196)、`RequestedItem.cs`(83) | 全文 | `JobCategory` 分桶；Job 含 RequestedItems/DeliveredItems、三种事件（Completed/Stopped/Worked）、Lua 回调名列表；优先级 High/Medium/Low 枚举低数值优先 | “最小/最大需求区间”的搬运任务模型（RequestedItem.amountNeeded/Desired）；按角色类别优先级选任务 |
| `Models/Inventory` | 地格/角色库存堆 | `Inventory.cs`(325)、`InventoryManager.cs`(421) | 全文 | 类型→List<Inventory> 索引；堆上限；Claim 带 120 秒时效（按 GameTime）；字符携带一份 Inventory；`CleanupInventory` 统一移除空堆 | 占位/预留（claims）与时效归零；类型索引加速查询 |
| `Models/Time` | 时间缩放、固定频率、慢更新轮转 | `TimeManager.cs`(359)、`WorldTime.cs`(599)、`TimeScaleUpdater.cs`(164)、`IUpdatable.cs`(18) | 全文 | 6 档速度；固定 5 tick/s；`IUpdatable` 快/慢更新，慢更新轮转 10 帧均摊；WorldTime 以 90 倍率由 GameTime 换算 | 轮转分帧（round-robin）降低每帧峰值；多时钟（实时/游戏/世界历）分离 |
| `Models/Scheduler` | 定时事件（Lua/C# 回调） | `Scheduler.cs`(281)、`ScheduledEvent.cs`(298) | 全文 | 单例；`eventsToAddNextTick` 双缓冲；以 Cooldown/TimeToWait/Repeats；每帧 `EveryFrameUnpaused` 推进；支持 JSON 存档 | 轻量“下一 tick 再入队”防遍历修改；事件可序列化重建 |
| `Models/Events` | 游戏事件、事件动作表、头条、自动存档 | `GameEvent.cs`(174)、`GameEventManager.cs`(37)、`EventAction.cs`(130)、`Headline.cs`(57)、`HeadlineGenerator.cs`(88)、`AutosaveManager.cs`(145) | 全文 | 游戏事件=前置条件 Lua 列表+执行动作 Lua 列表；EventActions 以事件名→Lua 函数名列表分发；自动存档用 Scheduler 周期事件 | “字符串函数名表”的松耦合回调；自动存档节流与环形覆盖 |
| `Models/Functions` | Lua/C# 脚本桥 | `Functions.cs`(208)、`FunctionsManager.cs`(173)、`LuaFunctions.cs`(155)、`CSharpFunctions.cs`(319)、`Parameter.cs`(244) | 全文 | `Functions` 持多个 `IFunctions`（Lua/C#），按函数名线性查找；C# 练习用内置 Mono 编译器运行时编译；Parameter 全字符串弱类型 | 函数名路由 + 运行时可编译 C# 插件；错误吞掉返回 null |
| `Models/Prototypes` | 原型注册表 | `PrototypeManager.cs`(166)、`PrototypeMap.cs`(176)、`PrototypeReader.cs`(133)、`IPrototypable.cs` | 全文 | 静态映射按 Type 名索引；JSON 文件首个属性名即 tag；同 tag 处理器注册；`Add` 覆盖旧原型只告警 | 统一 `IPrototypable.ReadJsonPrototype(JProperty)` 约定；热覆盖式 Mod 叠加 |
| `Models/OrderActions` | 建造/拆除/卸载/挖掘/换瓦片“订单动作” | `OrderAction.cs`(134)、`Build.cs`(63)、`Deconstruct.cs`(62)、`ChangeTileType.cs`(56)、`Mine.cs`(41)、`Uninstall.cs`(62) | 全文 | 抽象基类 + `[OrderActionName]` 反射发现；JSON 反序列化配置（JobTime/Inventory/JobCategory/JobPriority/JobTimeFunction）；工厂式 `CreateJob` | “同一家具不同订单共用一张任务工厂表”；OrderName 去重字段 |
| `Models/Settings` | 设置存取 | `Settings.cs`(200)、`SettingsKeyHolder.cs`(479) | Settings 全文，KeyHolder 前 120 行 | 静态字符串字典；默认值来自 `SettingsTemplate.json` 原型（经 settings 模块 PrototypeMap 加载）；存用户目录 `Settings.json` | 设置项声明式模板 + 强类型 partial 属性包装 + 缺失回退默认 |
| `Models/Ships` | 舰船原型/实例/泊位 | `Ship.cs`(497)、`ShipManager.cs`(160)、`ShipObject.cs`(27)、`ShipStorage.cs`(26) | ShipManager 全文，Ship 前 120 行及检索 | Ship 有 WRAPPED/UNWRAPPED 两态：停机坪解锁时把舰船瓦片/家具“展开”写入世界网格；移动为朝目标点线性靠近，抵近后 `BerthShip` | 可移动结构“展开/收拢”进网格的想法；注意它绕过了路径与碰撞 |
| `Models/Trade` | 货币、钱包、商船交易 | `Currency.cs`、`Wallet.cs`、`Trade.cs`、`TradeItem.cs`、`Trader.cs`、`TraderPrototype.cs`、`TraderPotentialInventory.cs` | Wallet/TraderPrototype 全文，其余略读 | 钱包按货币名；交易原型生成商船库存（按稀有度随机）；交易 UI 结算后 `TrasfertTradedItems` 世界内生成/移除 | 商船库存与商人余额模板化；注意 `Random.Range(0, Count-1)` 等缺陷 |
| `Models/Quest` | 任务目标与奖励 | `Quest.cs`、`QuestGoal.cs`(33)、`QuestReward.cs`(33)、`Controllers/Events/QuestController.cs`(80) | 全文 | 原型把 `IsCompleted`/`IsCollected` 等可变状态直接放在静态原型上；Controller 每 5 秒轮询已接受任务，调用 Lua 判定/发奖 | 极简任务框架；但状态挂静态原型不可多存档隔离（见 §12） |
| `Models/InputOutput` | Mods 加载、精灵/音频/相机数据 | `ModsManager.cs`(359)、`SpriteManager.cs`、`AudioManager.cs`、`CameraData.cs`、`SelectionInfo.cs`、`SoundClip.cs` | ModsManager 全文，其余略读 | 先加载基础 StreamingAssets，再按 Mods 目录顺序调用同一 loader（同名文件覆盖/追加）；`LoadTextFile` 先 base 后每个 mod | “基础内容=Mod 0”的统一加载管线；Mod 覆盖机制极简 |
| `Models/Animation`、`ContextMenu`、`DialogBoxInformation`、`Keyboard`、`Health` | 动画帧、右键菜单动作、对话框控件数据、快捷键、生命值 | 各 1-4 个文件 | Health/ContextMenu 略读 | 帧动画由原型 JSON 驱动；ContextMenu 由 IContextActionProvider 枚举 | ContextMenu 用局部化键 + 委托构造，Lua 动作以 name 作参数 |
| `Pathfinding` | A*（单格图与房间图）、缓存 | `Pathfinder.cs`(479)、`Path_AStar.cs`(268)、`RoomPath_AStar.cs`(213)、`Path_TileGraph.cs`(102)、`Path_RoomGraph.cs`(110)、`Cache.cs`、`PathfindingPriorityQueue.cs` | 全文核心 4 文件 + 检索 | 双层寻路：房间图粗寻路定位目标房间+出口，再用单格 A* 走到最近出口或目标；单格图按瓦片变动局部重建；A* 成本=PathfindingCost×距离；Manhattan 启发式 | 房间图粗路径把跨房间寻路降到极小图；`maxPathTime` 早停 |
| `State` | 角色状态机实现 | `State.cs`、`JobState.cs`、`MoveState.cs`、`HaulState.cs`、`DumpState.cs`、`IdleState.cs`、`NeedState.cs` | 全文 | `State` 链：外层 Job → 内层 Haul/Move → NextState 回指；`MoveState` 以 `distThisFrame=speed/MovementCost*dt` 推进；`HaulState` 按库存状态枚举下一步 | 显式状态骨架 + “当前状态包住下一状态”的栈式组合；缺点见 §12 |
| `UtilityNetwork` | 电力/流体网络与电网求解 | `PowerNetwork.cs`(203)、`FluidNetwork.cs`(186)、`UtilityGrid.cs`(342)、`Connection.cs`(158)、`IPluggable.cs`(64) | PowerNetwork/FluidNetwork/UtilityGrid 全文 | 电网=连接集合；每 1 秒 Tick：统计稳定产能/需求，按需开启可变产出，充放储能，计算可变输入效率；Utility 放置/拆除时传递合并 `UpdateGrid` | “可插拔 IPluggable + 网格 Tick”抽象；效率与储能策略简单可读；流体网络缺陷明显 |
| `Localization` | 多语言表与在线更新 | `LocalizationTable.cs`、`LocalizationLoader.cs`、`LocalizationDownloader.cs`、`TextLocalizer.cs`、`LocalizationData.cs` | Downloader 前 140 行、Table 前 90 行 | 启动读 `StreamingAssets/Localization`；可对比 GitHub commits API 拉 zip 更新 | 语言包外置；但 URL 绑定占位版本号会失效（见 §12） |
| `UI` | 游戏内菜单、对话框、覆盖层、调试台、性能 HUD | `InGameUI/DevConsole/*`、`SettingsMenu/*`、`PerformanceHUD/*`、`MenuLeft/*`、`DialogBox/*`、`Overlay/OverlayMap.cs`(629)、`Overlay/OverlayDescriptor.cs`(70)、`Mouse/*`、`Animation/*` | DevConsole 前 260 行+检索、CommandBase 全文、OverlayMap 关键段、OverlayDescriptor 全文、PerformanceHUDManager 全文 | DevConsole 用反射 `[Command]`/`[Parser]` 注册命令；OverlayMap 用 Lua `valueAt(x,y,z)` 每 5 秒烘焙 100×100 纹理；PerformanceHUD 由原型分组+脚本创建元素 | 覆盖层用“每格一个 0-255 标量 + 调色板”统一表达氧气/电力/温度等；调试台命令反射注册，扩展成本低 |
| `Utilities` | 数学、日志桥、对象池、最小堆、优先级队列、ModUtils | `MathUtilities.cs`、`ModUtils.cs`、`SimplePool.cs`、`MinHeap.cs`、`Priority_Queue/*`、`ModUtils.cs` | ModUtils 全文，其余略读 | 扩展方法（Clamp/AreEqual/IsZero）；ThirdParty 风格 `FastPriorityQueue`；SimplePool | 小工具集对 Lua 暴露（ModUtils）；注意浮点比较与队列正确性需审计 |
| `Assets/Editor` | 编辑器构建、单测、精灵→JSON 工具 | `UnitTests/**`(22 文件)、`SpriteToJson.cs`(576)、`BuildGame.cs`(125)、`DebuggerChannelControl.cs` | 清单+部分文件名，未逐行 | Unity Test Runner；`SpriteToJson` 把精灵目录扫描成元数据 JSON 供 `SpriteManager` 加载 | 数据资产构建管线（编辑器脚本生成 JSON）与单测兜底核心算法 |
| `Assets/StreamingAssets` | 数据与脚本资产 | `Data/Prototypes/*.json`、`LUA/*.lua`、`CSharp/*.cs`、`WorldGen/*`、`Localization/*`、`Images/*`、`Audio/*` | 读全部小 JSON 与全部 Lua、Furniture.json 关键段 | 原型 + 脚本 + 图像/音频 + 世界生成配置 + 起始存档 | 内容即文件：新增家具/房间行为/命令通常只改 JSON+Lua |
| `Assets/Plugins` | 第三方二进制/源码 | `FMod/*`、`Mono Compiler/*`、`Net20` | 未读 | FMOD 音频；内置 Mono 编译器支持运行时 C# 脚本 | 用编译器即服务做 Mod 脚本，代价是安全与性能 |
| `Scripts`（仓库根） | CI/构建脚本（bash） | `unit-tests.sh`、`build.sh`、`check-style.sh`、`test.sh`、`generate-bintray-json.sh`、`Contributor_Name_List.py` | 目录列表与 `.travis.yml` | Travis CI: 单测 + StyleCop + 每周 cron 构建发布到 Bintray | 开源协作流程（StyleCop 强制风格；PR 模板） |

> 覆盖性说明：`Assets/Resources`、`Assets/UI`、`Assets/_Scenes_`、`ProjectSettings`、`UnityPackageManager` 为 Unity 资产/工程配置，未逐文件通读；`Assets/Editor/UnitTests` 只读文件名未逐一读源码（见 §14）。

### 1.4 典型运行数据流（端到端，摘要）

1. **启动**：主菜单场景 `MainMenuController.Awake` 初始化 `PrototypeManager/FunctionsManager/SpriteManager/AudioManager` 并 `new ModsManager()` + `Settings.LoadSettings()`（`MainMenuController.cs:21-41`）→ 加载 JSON 原型、Lua/C# 脚本、图像与音频清单（`ModsManager.cs:129-168, 249-268`）。
2. **新游戏**：`DialogBoxNewGame.OkayWasClicked` 读取宽高深/种子/生成器 → `SceneController.LoadNewWorld(...)` 存静态参数并切到 `_World` 场景（`DialogBoxNewGame.cs:72-91`，`SceneController.cs:30-38`）。
3. **进入世界**：`GameController.Awake`（持久单例，注册 Pause 键）→ `WorldController.OnEnable`：再次 `FunctionsManager.Initialize/PrototypeManager.Initialize/...`，注册 C# 调度事件原型 `ping_log`，`new ModsManager()` 重新加载（重载以覆盖 mod 修改的设置），`Settings.LoadSettings()`，无存档则 `CreateEmptyWorld → SceneController.CreateNewWorld → new World(100,100,5)`（`WorldController.cs:79-118, 272-278`，`SceneController.cs:40-53`）。
4. **世界生成**：`World` 构造器选种子 → `WorldGenerator.Instance.Generate(w,h,d,this,Seed)`：先 `ReadWorldData` 读生成器 JSON → 读取 `StartArea` 起始存档 `world.ReadJson(...)`（这会 `SetupWorld` 创建所有 Manager 与 Tile 并加载起始房间/家具）→ `ResizeWorld(w,h,d)` 扩展到目标体积 → `Random.InitState(seed)` → 按权生成小行星（`GrowAsteroid` + `PlaceAsteroidChunk`）→ 回构造函数创建第一个角色并 `DetermineVisibility`（`World.cs:51-68`，`WorldGenerator.cs:46-70, 201-212`）。
5. **每帧**：Unity 调 `GameController.Update` → `TimeManager.Update(Time.deltaTime)` → 依序触发事件/Updatable/固定频率事件（详见 §2）。
6. **玩家操作**：`BuildModeController.DoBuild` 校验并创建建造 Job → `JobManager.Enqueue` → 角色 `JobManager.GetJob` 领取 → `JobState` 调度 `HaulState/MoveState/DumpState` → 完成回调放置家具 → 房间洪水填充/气体重分配/寻路图局部重建 → SpriteController 监听事件更新显示（见 §7 调用链）。

### 1.5 模块依赖方向与分层边界

- **依赖方向**：UI/Controllers → Models（World/Managers/Factories）→ Prototypes/Functions → Lua/C# 脚本。模型层不引用 UI 类型（除通过 `WorldController.Instance.DialogBoxManager` 的 Lua 调用，`Furniture.lua:156-158`、`Stockpile_SetNewFilter`）[归纳]。
- **全局静态耦合是主要架构特征**：`World.Current`、`TimeManager.Instance`、`PrototypeManager.*`、`FunctionsManager.*`、`Scheduler.Current`、`GameController.Instance`、`WorldController.Instance`、`Settings` 静态类被模型与脚本直接访问；Lua 侧通过 `[MoonSharpUserData]` 与 `RegisterGlobal` 暴露（`LuaFunctions.cs:20-48`）。这降低教学门槛但使多世界/单测隔离变难（§12）。
- **入口文件**：场景加载入口是 `WorldController` 与 `MainMenuController`；全局时钟入口是 `GameController.Update`；数据入口是 `ModsManager.SetUp`。

## 2. 核心模拟循环与时间调度

### 2.1 时钟源头与 `TimeManager`

- **唯一驱动点**：`GameController.Update()` 每帧仅做一件事：`TimeManager.Instance.Update(Time.deltaTime)`（`Assets/Scripts/Controllers/GameController.cs:71-74`）。Unity 的 `FixedUpdate` 完全未用于模拟；游戏自称的“fixed frequency”由 `TimeManager` 用累加器实现[归纳]。
- **常量**（`Assets/Scripts/Models/Time/TimeManager.cs:19-23`）：
  - `FramesInSlowUpdateCycle = 10`；`GameTickPerSecond = 5`（固定频率 = 1/5 s = 0.2 s 游戏秒）；`RealTimeToWorldTimeFactor = 90`（1 游戏秒 = 90 世界秒，即世界历一天 86400 秒约合 16 分钟游戏时间）。
  - `possibleTimeScales = { 0.1f, 0.5f, 1f, 2f, 4f, 8f }`（`TimeManager.cs:30`），默认 `TimeScalePosition = 2` 即 1x（`TimeManager.cs:45-49`）。快捷键 SetSpeed1/2/3、Decrease/IncreaseSpeed 在构造器内注册（`TimeManager.cs:56-60`）。
- **`Update(float time)` 执行顺序**（`TimeManager.cs:175-221`）：
  1. `deltaTime = time * TimeScale`。
  2. 无条件触发 `EveryFrame(time)`（**注意传的是未缩放实时 delta**，不是 deltaTime）。
  3. 执行并清空 `nextFrameActions`（`RunNextFrame` 入队的延迟动作）。
  4. 若 `GameController.Instance.IsModal == false` → `EveryFrameNotModal(time)`。
  5. 若未暂停（`GameController.Instance.IsPaused == false`，即 `TimeManager.IsPaused || IsModal` 为假，`GameController.cs:26-37`）：
     - `GameTime += deltaTime`；
     - 触发 `EveryFrameUnpaused(deltaTime)`；
     - `ProcessUpdatables(deltaTime)`。
  6. 若 `TotalDeltaTime >= GameTickDelay`（0.2 s）：先触发 `FixedFrequency(TotalDeltaTime)`（暂停时也触发），未暂停再触发 `FixedFrequencyUnpaused(TotalDeltaTime)`，然后 `TotalDeltaTime = 0`；最后 `TotalDeltaTime += deltaTime`。
- **细节**：固定频率阶段传入的 `TotalDeltaTime` 是**上次重置后累计值（含本次 delta）**，而 `ProcessUpdatables` 里慢更新传入 `accumulatedTime.Sum()`；由于每帧把 `deltaTime` 存入 `accumulatedTime[timePos]`（长度 10 的环），一个慢更新对象每 10 帧被调用一次并收到近 10 帧累计 delta（`TimeManager.cs:223-250`）。
- **注册/注销**：`fastUpdatables` 与 10 个分桶 `slowUpdatablesLists[]`，`RegisterSlowUpdate` 用 `OrderBy(list => list.Count).First().Add(updatable)` 放最空桶（`TimeManager.cs:306-312`）；每次 `ProcessUpdatables` 先复制数组再遍历（防迭代中增删）（`TimeManager.cs:225-236`）。
- **谁订阅了什么**（全局事件，非 IUpdatable）：
  - `World.AddEventListeners()`：`EveryFrameUnpaused += TickEveryFrame`、`FixedFrequencyUnpaused += TickFixedFrequency`（`World.cs:209-213`）。`TickEveryFrame` 只做 `GameEventManager.Update(dt)` 与 `ShipManager.Update(dt)`（`World.cs:576-580`）；`TickFixedFrequency` 只做 `PowerNetwork.Update(dt)` 与 `FluidNetwork.Update(dt)`（`World.cs:586-590`）。
  - `TemperatureDiffusion` 构造器订阅 `FixedFrequency`（**含暂停也跑**，`TemperatureDiffusion.cs:30-32`）——与 `World` 只订阅 `FixedFrequencyUnpaused` 不同，是一个不一致点[归纳]。
  - `QuestController` 订阅 `FixedFrequencyUnpaused`，内部再按 5 秒节流（`QuestController.cs:18-33`）。
  - `Scheduler` 构造器订阅 `EveryFrameUnpaused += Update`（`Scheduler.cs:32-38`）——尽管 `World.ToJson` 存档 `Scheduler.Current`，其时钟是挂在 TimeManager 上的全局静态单例，而非 World 成员。
- **暂停/倍速**：`GameController.IsPaused` 的 setter 只写 `TimeManager.Instance.IsPaused`；`IsModal` 由对话框逻辑维护，任何模态对话框都会冻结“未暂停”事件但 `EveryFrame/EveryFrameNotModal/FixedFrequency` 仍跑。倍速只影响 `deltaTime` 与 `WorldTime`（GameTime 增速），不改变固定频率触发节拍（固定频率按“游戏秒”计）。
- **世界历 `WorldTime`**：结构体，内部仅一个 `float Seconds`（自 2999 年 Q1 第 1 天 0 点起），由 6 个组件构造时换算（`WorldTime.cs:18-25, 69-71`）；`TimeManager.WorldTime` 的 getter 每次 `new WorldTime(GameTime * 90)`，setter 反向换算（`TimeManager.cs:118-129`）——由于结构体按值返回，直接 `WorldTime.AddHours(1)` 不会写回（文档注释已明说）；`WorldTime.ToString(format)` 支持 `HH/h/mm/ss/tt/q/d/y` 等类似 .NET 的格式并接入本地化（`WorldTime.cs:318-396`）。四分之一=15 天、一年=4 季=60 天（`WorldTime.cs:18-25`）。

### 2.2 `IUpdatable` 生态：谁在快/慢更新里

- **快更新（每帧未暂停）**：`CharacterManager.Create` 注册每个角色（`CharacterManager.cs:58-62`）；`FurnitureManager.PlaceFurniture` 当 `furniture.RequiresFastUpdate` 时注册（`FurnitureManager.cs:79-82`）。`Furniture.RequiresFastUpdate = EventActions.HasEvent("OnFastUpdate") || components.Any(c => c.RequiresFastUpdate)`（`Furniture.cs:153-155`）。`Character.EveryFrameUpdate` 更新全局状态→必要时取新任务→当前状态→动画→发 `OnCharacterChanged`（`Character.cs:323-361`）；`Furniture.EveryFrameUpdate` 触发 `OnFastUpdate` Lua 事件并转发组件（`Furniture.cs:490-501`）。
- **慢更新（10 帧轮转）**：家具 `RequiresSlowUpdate = EventActions.HasEvent("OnUpdate") || components.Any(c => c.RequiresSlowUpdate)`（`Furniture.cs:153`）；`PowerConnection/FluidConnection/GasConnection/Workshop/Visuals` 均声明 `RequiresSlowUpdate = true`（各自文件），因此有这些组件的家具全部进慢更新分桶。`Furniture.FixedFrequencyUpdate` 的流程是理解“组件如何驱动家具”的关键（`Furniture.cs:508-563`）：
  1. 遍历组件调 `CanFunction()`，与运算得 `canFunction`，并把不能工作组件声明的 `Needs`（Power/Production/Gas/Fluid 位标志）或到 `newRequirements`；
  2. 若 `Requirements` 变化 → 发 `OnIsOperatingChanged`（UI 状态图标刷新）；
  3. `IsOperating = canFunction`；若不能工作：首次由能工作转不能工作时触发 `OnPowerOff` Lua，`Jobs.PauseAll()`，返回；
  4. 否则 `Jobs.ResumeAll()` → 触发 `OnUpdate` Lua → 遍历组件 `FixedFrequencyUpdate(dt)` → 推进动画。
- **典型次序（一帧内对“一个正在建造的家具”没有更新——尚未实例化；对“已放置的发电设备”）**：`EveryFrameUnpaused`（World→GameEventManager/ShipManager，Scheduler 的事件）→ `ProcessUpdatables`（按注册顺序：角色先/后取决于创建时间；Furniture 的慢更新 10 帧一次）→ 可能触发 `FixedFrequencyUnpaused`（每 0.2 s 游戏秒：PowerNetwork.Tick 内部再按 1 s 节流、FluidNetwork 同）。**系统间没有显式阶段序号**，靠事件注册顺序与各自累加器保证，编写新系统时需要知道这一点[归纳]。

### 2.3 延迟执行、调度器与后台线程

- `TimeManager.RunNextFrame(Action)`：把动作挂到下一帧 `Update` 最前面（`TimeManager.cs:182-190, 327-330`）。被用于：`TemperatureDiffusion.FloodFillEnded → RebuildMap`（`TemperatureDiffusion.cs:91-94`）、`TemperatureDiffusion.Resize`（`:82-86`）、`Utility.UpdateGrid` 的 `gridUpdatedThisFrame` 复位（`Utility.cs:551-559`）。设计意图是避免在事件回调/遍历中立即做重活或递归。
- `Scheduler`（`Assets/Scripts/Models/Scheduler/Scheduler.cs`）：`events` 与 `eventsToAddNextTick` 双缓冲，`Update` 先合入再逐事件 `evt.Update(deltaTime)`，最后 `ClearFinishedEvents()`（`:164-184`，注释自承 `O(n)` 每 tick 清尾，TODO 说可延迟清理）。`ScheduledEvent.Update` 用 `while (TimeToWait <= 0) { Fire(); TimeToWait += Cooldown; }` 允许一帧跨多个周期触发多次（`ScheduledEvent.cs:222-231`）；`Fire` 先查 `Finished`，调用 `OnFire` 后 `RepeatsLeft--`（`:236-250`）。Lua 原型事件在构造时把 `LuaFunctionName` 包装成委托（`:96-114`）。`FromJson` 读回 Name/Cooldown/TimeToWait/RepeatsForever/RepeatsLeft 重新 `ScheduleEvent`（`:211-233`）。
- **实际用例**：`AutosaveManager` 以 `SettingsKeyHolder.AutosaveInterval`（默认 10 分钟）注册重复事件 `autosave`（`AutosaveManager.cs:37-44`），回调 `DoAutosave` 用最大文件数环形覆盖并调 `WorldController.Instance.SaveWorld`（`:90-124`）；`HeadlineGenerator` 用 Scheduler 在 50–100 秒随机间隔切换头条（`HeadlineGenerator.cs:16-17, 80-87`）；`TradeController` 每 5 分钟评估是否有停机坪并召唤商船（`TradeController.cs:33-38, 124-132`）。
- **后台/离屏模拟**：**没有**。唯一的后台线程是存档写盘：`WorldController.SaveWorld` 在主线程把世界 `ToJson()` 成 `JObject` 后启动 `Thread` 仅负责 `JsonSerializer.Serialize(writer, worldJson)` 与 `Flush`（`WorldController.cs:230-270`）。因此没有数据竞争防护，也谈不上并行模拟；线程完成没有 join/回调（调用方拿到的 Thread 未被等待）。
- **事件队列/协程**：无全局事件总线；是 C# 事件 + 轮询组合。没有 Unity 协程参与模拟（仅本地化下载用 `IEnumerator` + WWW）。

## 3. 世界生成与环境模拟

### 3.1 世界数据结构

- `World` 用 `private Tile[,,] tiles` 三维数组（`World.cs:43`），默认世界 100×100×5（`SceneController.cs:45-48`）。Z 轴层数深 5，`Up()` = `GetTileAt(X,Y,Z-1)`、`Down()` = `Z+1`（`Tile.cs:500-508`）；`GetVerticalNeighbors` 允许上下层通行仅在目标为 `Empty` 时（`Tile.cs:391-413`）。`World.GetCenterTile()` 返回 `(Width/2, Height/2, 0)`（`World.cs:232-235`），注释自述“为配合寻路硬编码到最高层”。
- `Tile` 字段（`Tile.cs:31-118`）：`type`(TileType 原型)、`ReservedAsWorkSpotBy`(HashSet<Furniture>)、`Inventory`(单堆)、`Room`、`Characters`(List)、`Furniture`(单家具引用，多格家具在每个覆盖格都指向同一实例)、`WalkCount`、`Utilities`(Dictionary<string, Utility>，按类型键，允许一格多公用设施)、`PathfindingCost`、`PendingBuildJobs`(HashSet<Job>)、`X/Y/Z`、`MovementModifier`、`CanSee`。
- `Tile.MovementCost = Type.BaseMovementCost * MovementModifier * (Furniture != null ? Furniture.MovementCost : 1)`（`Tile.cs:106-114`，注释说明曾为阻止空瓦片行走而禁用 `BaseMovementCost=0` 的做法）；`UpdatePathfindingCost` 的文档公式为 `Tile.BaseMovementCost * Tile.PathfindingWeight * Furniture.PathfindingWeight * Furniture.MovementCost + Tile.PathfindingModifier + Furniture.PathfindingModifier`（`Tile.cs:86-89, 710-731`）。
- **`UpdatePathfindingCost` 中存在一个真实缺陷**（`Tile.cs:715-728`）：先判断若任一权重为 0 则 `newCost = 0f`，随后紧接的 `if (Furniture != null) ... else ...` 无 `else` 保护，**必定覆盖** `newCost`。当墙（`MovementCost=0`, `PathfindingWeight=1`）等家具存在时，结果仍为 `0 * ... + modifier`，多数情况恰好是 0，但对于 `PathfindingWeight=0` 而 `MovementCost>0` 的原型或 `BaseMovementCost` 非零但 `PathfindingWeight` 为 0 的配置会得出非零路径成本——与“不可通行”约定不符。`Path_TileGraph.GenerateEdgesByTile` 以 `PathfindingCost > 0` 判可走（`Path_TileGraph.cs:88`）。

### 3.2 生成管线（`WorldGenerator`）

1. `Generate(world)` 在 `WorldGenerator.cs:46-70`：`asteroidFloorType = TileType.Empty` → `ReadWorldData(world)` → `world.ResizeWorld(width,height,depth)` → `Random.InitState(seed)` → 汇总资源权重 → 若 `SceneController.GenerateAsteroids` 生成小行星。
2. **起始区域**：`ReadWorldData` 读 `StreamingAssets/WorldGen/<SceneController.GeneratorFile>`（默认 `default.json`，`WorldGenerator.cs:201-212`），`ReadJsonData` 分三块 try/catch：`Asteroid` → `StartArea.file`（如 `DefaultStartArea.sav`，18×15×1、含预置房间气体 O2/N2、瓦片、家具、公用设施、房间行为）→ `Wallet`。`ReadStartArea` 直接 `world.ReadJson(startAreaFilePath)`（`WorldGenerator.cs:252-255`），即**用一份普通存档充当新世界的起始模板**，副作用是 `SetupWorld` 已在此时创建了全部 Manager 并订阅时间事件（`World.cs:379-404, 474-509`）。`World.ResizeWorld` 只允许扩大（缩小报错返回，`World.cs:411-432`），克隆旧 tiles 到新数组并平移偏移 `offsetX=(w-Width)/2, offsetY=((h-Height)/2)+1`，同时 `temperature.Resize()`（`:458-471`）。
3. **小行星播种**：`averageAsteroidVolume = (4/3)π·min(size,H)·min(size,W)·min(size,D)`，`numAsteroids = (int)(Volume / avgVol * AsteroidDensity)`，再乘 `Random.Range(0.6,1.4)`（`WorldGenerator.cs:59-62`）。默认参数：`AsteroidSize=10`、`AsteroidDensity=0.5`、`ResourceChance=0.15`，资源权重 iron 30 / copper 20 / ice 15 / uranium 35（`WorldGen/default.json`）。
4. **种子点选择 `GeneratePoints`**（`WorldGenerator.cs:82-129`）：先生成 `numPoints*4` 个随机点，再迭代挑“离已选点集最近距离最大”的点（最远点采样）。但内层循环写作 `for (int k = 0; i < finalPoints.Count; k++)`（`:107`）——条件用了外层 `i` 而非 `k`。当 `i ≥ 1` 且 `finalPoints.Count == i` 时内层循环 0 次，`closestDistance` 保持 `Infinity`，于是每次都取 `workingPoints[0]`。**结果是种子点退化为随机取点，最远点采样完全失效**，且当 `finalPoints.Count > i` 时（通常不会）会越界。这是可验证的算法级 bug。
5. **小行星生长 `GrowAsteroid`**（`:131-157`）：DFS；`minSize=size-5`、`maxSize=size+5`；对每个 4 邻格（垂直不允许）若 `depth < maxSize && !visited && neighbor.Furniture == null && Random.value < (float)minSize / depth` 则递归（初始 `depth=0` 时 `minSize/0f = Infinity` 恒真[推断]；`depth` 未检查 neighbor 为空——`GetNeighbours(false,true)` 过滤 null，故安全）。没有访问上限，大 `maxSize` 或低 `depth` 时递归深度受 `maxSize` 限制。
6. **落块 `PlaceAsteroidChunk`**（`:159-199`）：对 `currentAsteroid` 中瓦片，若 `tile.Type == Empty` 且 8+2 邻（`GetNeighbours(true, true)`）中属于 `currentAsteroid` 的 ≥ `NeededNeighbors=3` → `SetTileType(asteroidFloorType)`（即 Empty）并放 `astro_wall` 家具（`PlaceFurniture("astro_wall", tile, false)`，不触发房间洪水填充）；以 `ResourceChance` 概率按权重抽取资源，写入 `astro_wall` 的 `Parameters["ore_type"]`/`["source_type"]`。`astro_wall` 原型带 `DoesntNeedFloor`、`EnclosesRoom`、`Non-buildable/Non-deconstructible` 与 `Mine` OrderAction，挖掘时由 `OreMine_CreateMiningJob`/`OreMine_OreMined`（`Furniture.lua:638-675`）产出对应矿石并自毁。
7. **世界构造收尾**：`World(w,h,d)` 生成后 `CharacterManager.Create(GetTileAt(Width/2-1, Height/2, 0))` 创建一个初始小人，并 `DetermineVisibility(initialCharacter.CurrTile)`（`World.cs:64-67`）。`DetermineVisibility` 是从起点出发、以 `IsEnterable()!=Never` 为扩散条件的 BFS（队列 + `roomsToVisit.Contains(neighbor)` 线性判重，`World.cs:641-671`）——复杂度 O(N²) 风险在 5 万格世界，不过只在开局或需要揭开新区域时调用[归纳]。

### 3.3 房间系统（`RoomManager` / `Room`）

- **表示**：`RoomManager.rooms` 是 `List<Room>`；`RoomManager` 构造时先建 `OutsideRoom`（ID 0，`RoomManager.cs:25-34`）。`Room.ID => rooms.IndexOf(this)`（`Room.cs:34-40`）——**O(房间数) 且依赖列表顺序**。`Room` 内 `tiles`(HashSet<Tile>)、`boundaryTiles`(惰性缓存)、`Atmosphere`、`RoomBehaviors`(Dictionary<string,RoomBehavior>)（`Room.cs:19-53`）。
- **洪水填充触发**：`Tile.SetTileType` 在类型变化时 `World.Current.RoomManager.DoRoomFloodFill(this, splitting, true)`，其中 `splitting = (newTileType != Empty)`（`Tile.cs:140-169`）；`FurnitureManager.PlaceFurniture` 若 `EnclosesRoom` 则 `DoRoomFloodFill(furniture.Tile, true)`（`FurnitureManager.cs:89-93`）；`Furniture.Uninstall/Deconstruct` 在 `EnclosesRoom` 时 `DoRoomFloodFill(Tile, false)`（`Furniture.cs:856-860, 958-962`）。
- **`DoRoomFloodFill` 的三条分支**（`RoomManager.cs:213-423`）：`floodFillingOnTileChange` 真时（瓦片类型变化）按 `splitting` 分两支，甚至区分 `sourceTile` 与 `sourceTileDown`（上下层）分别 flood（`:246-266`）；否则按旧房间是否存在与 splitting 走“封/拆”经典分支。**旧房间列表 `oldRooms` 被收集后供 `Split/Joined` 事件使用**，但源注释多处写明“stale data”TODO/FIXME（`:236-240, 300-303, 391-394, 407-409`）。
- **`ActualFloodFill`**（`:490-590`）：从种子格 BFS，4 邻（`GetNeighbours(false, true)` 含垂直）；若邻格为 null 或 `HasClearLineToBottom()`（该列向下有空瓦片）→ 判定“连到太空”，整个新房间 `ReturnTilesToOutsideRoom` 并返回 null；穿越被 `EnclosesRoom` 家具占据的格不通过（`:540-562`）；BFS 过程中每遇到旧房间一次，就 `AtmosphereUtils.MovePercentageOfAtmosphere(current.Room.Atmosphere, newRoom.Atmosphere, 1.0f)`（先整体迁入新房间，`:530-538`），之后再按 `ratio = newRoom.TileCount / (sizeOfOldRoom - 1)`（外层房间为 0）把旧房间剩余大气按面积比例分给新房间（`:575-584`）。`RoomManager.EqualiseGasByTile` 在门前等位置对相邻房间执行 `AtmosphereUtils.EqualizeRooms`（`:181-204`，`AtmosphereUtils.cs:16-35`：以两房间总气量/总格数求目标压力，移动使高压降至目标所需的量，移动上限 `maxGasToMove`）。
- **房间行为 `RoomBehavior`**：原型含 `Requirements`（按家具类型/标签计数、最小格数）与 `Optional`；`DesignateRoomBehavior` 先 `IsValidRoom`（默认校验 `TileCount>=requiredSize` 且内部+边界家具计数满足，`RoomBehavior.cs:366-385`），再 `Control(room)` 收集 `ControlledFurniture[家具类型或标签]` 列表并触发 `OnControl` Lua（`:333-350`）。目前仅 `airlock` 一个原型（`Data/Prototypes/RoomBehavior.json`：需 1 个 `air_pump`、2 个 `Pressure Door` 标签门、Size≥3），对应 `RoomBehavior.lua:14-71` 的气闸泵控制；气密门逻辑写在 `Furniture.lua:46-111`（压力锁、相邻房间压差比较、控制抽气/充气/关泵）。`RoomBehavior.Update` 定义了但**没有被任何系统调用**（搜索仅见定义，`RoomBehavior.cs:178-185`）[归纳]；即房间行为的周期逻辑目前靠门 Lua 被动触发。

### 3.4 气体与大气（`AtmosphereComponent`）

- **存储模型**：每个 `Room` 一个 `AtmosphereComponent`，内部 `Dictionary<string,float> gasses`、`TotalGas`、`ThermalEnergy`（热容*温度，单位近似“气量×K”）。`ThermalEnergy` setter 会同时刷新 `internalTemperature = TotalGas>0 ? ThermalEnergy/TotalGas : AbsoluteZero`（`AtmosphereComponent.cs:56-70`）。**注意注释写明“必须先设气体再设热能”**，而 `ChangeGas`/`SetGas` 自身也在改 `TotalGas` 后调整 `ThermalEnergy += delta * internalTemperature.InKelvin`（`:115-138, 145-165`），温度换算粗糙（新气体按当前平均温度带入）[归纳]。
- **操作原语**：`GetGasAmount/GetGasFraction/GetGasNames`、`SetGas(name,newValue)`、`SetGas(total)`（按比例分摊）、`ChangeGas`（减到 ≤0 即删键）、`CreateGas(name,amount,temp)`（凭空造气，能量 += amount×temp）、`DestroyGas`、`MoveGasTo(dest,amount)`（按比例拆分各气体，并把 `amount*当前K` 的热能转走；注释自认数组两遍循环低效 HACK，`:249-267`）、`MoveGasTo(dest,gasName,amount)`、`UpdateTotalGas`（每次改气都全量求和，`:289-296`）、`GetTemperature/SetTemperature/ChangeEnergy`（`ChangeEnergy` 用 `Mathf.Max(-ThermalEnergy, amount)` 防止热能负值，`:324-327`）。
- **气体不逐格模拟**：燃气只在“房间”粒度存在（`Room.GetGasPressure() = TotalGas / TileCount`，外层房间返回 0，`Room.cs:55-63`）；瓦片取气压通过 `Room.GetGasPressure(gas)`；无房间（null）时 `Tile.GetGasPressure` 取四邻中有房间者的最小值，全无则 0（`Tile.cs:301-335`）。气体只在以下时机重新分配：房间拆分（`ActualFloodFill` 比例分配）、门/通风口每帧调用 `Tile.EqualiseGas(leakFactor)` → `RoomManager.EqualiseGasByTile`（`Tile.cs:296-299`，`RoomManager.cs:181-204`）、`AirPump`（`Furniture.lua:488-534`：按上下/左右邻房间定向 `MoveGasTo`，受 `source_pressure_limit`/`target_pressure_limit` 与 `gas_throughput` 限制）、`GasConnection` 组件（`GasConnection.cs:58-110`：按房间 `GetGasPressure(gas)` 与 Min/MaxLimit 判定能否工作；`CreateGas(rate*dt, 0.0f)` 直接造气，`Efficiency` 代码已注释掉未用；TODO 提到应把气体网络做成独立 AtmosphereComponent）。
- **需求耦合**：`Need.lua:8-14` 的 `OnUpdate_Oxygen` 用 `need.Character.CurrTile.GetGasPressure("O2") < 0.15` 决定氧气需求增长；但 `NeedState.Update` 存在严重缺陷（见 §4.5、§12）导致该链路目前不能实际触发求医/求氧行为。

### 3.5 温度系统（`TemperatureDiffusion` / `TemperatureValue`）

- **单位**：`TemperatureValue` 结构体仅存 Kelvin，提供 Celsius/Fahrenheit/Rankine 换算（`TemperatureUnit.cs:19-81`），`AbsoluteZero=0K`、`CelsiusZero=273.15K`（`:24-34`）。
- **房间图扩散**：`TemperatureDiffusion` 维护 `float[,] diffusion`（房间数×房间数）与 `HashSet<Furniture> sinksAndSources`（`TemperatureDiffusion.cs:18-19`）。`RebuildMap` 在每次 `FloodFillEnded` 后或 `Resize` 后经 `TimeManager.RunNextFrame` 延迟重建（`:82-107`）：遍历每个房间的 `GetBoundaryTiles()`（缓存：内部格相邻的 `EnclosesRoom` 家具格，`Room.cs:247-269`），对每个边界格调 `AddDiffusions`（`:109-140`）：取 8 邻+上下共 10 邻数组，按硬编码索引映射“N 侧对 SE/S/SW，E 侧对 SW/W/SE……”把相邻两格跨房间的系数 `(对面是外部房间 ? 0.01/0.02 : 0.25/0.5) * tile.Furniture.Parameters["thermal_diffusivity"]` 累加到 `diffusion[r1.ID, r2.ID]`。该映射依赖 `Tile.GetNeighbours(true,false,true)` 固定 10 元数组下标顺序（0=N,1=E,2=S,3=W,4..7=对角，8=上，9=下，`Tile.cs:357-389`）——脆弱但自洽[推断]。
- **更新公式**（`TemperatureDiffusion.cs:154-189`，默认挂 `FixedFrequency` 即每 0.2 游戏秒、暂停也跑）：
  1. 若 `diffusion == null || world.RoomManager.Count != diffusion.Length` → `RebuildMap()`（注意 `diffusion.Length` 是二维数组总长度 R²，与房间数比较一般不等，几乎每次都会重建——这是一个性能 bug 级条件[归纳]）。
  2. 对每个 `sinksAndSources` 调 `GenerateHeatFromFurniture`：若家具所在房间为外部直接返回；否则 `pressure = room.GetGasPressure()`，`efficiency = clamp01(pressure / Parameters["pressure_threshold"])`，`unit = Parameters["base_heating"] * efficiency * dt`，加到房间 `ChangeEnergy(unit)`（`:191-205`）。热源通过 Lua `Heater_InstallAction`/`Rtg_InstallAction` 调 `World.Current.temperature.RegisterSinkOrSource(furniture)` 注册（`Furniture.lua:434-443, 686-695`）。默认参数：heater `base_heating=50, pressure_threshold=0.5`；rtg `base_heating=500, pressure_threshold=0.2`（`Furniture.json:884-930, 1463-1516`）。
  3. 双循环 i<j 遍历全部房间对（O(R²)）：跳过系数 0；`ΔT_K = T1-T2`；若 >0：`energyTransfer = diffusion[i,j] * ΔT * sqrt(P1) * sqrt(P2) * dt`（`:183`），`r1.ChangeEnergy(-E)`、`r2.ChangeEnergy(+E)`。**只向一个方向传（i→j）**，所以 ΔT<0 时什么都不做——因每对房间只存了 `diffusion[r1.ID,r2.ID]` 一个方向（在 `AddDiffusions` 里按 `AreTilesInDifferentRooms(source, x)` 只加单向），实际靠后续重建/双向累加来弥补[推断]。**没有向“外部/太空”的热辐射或边界散热路径**（外层房间不在循环里也仍在 RoomManager 列表，且 `diffusion` 对有外部邻居的房间对会记录系数，但外部房间 `TotalGas=0`、温度 `AbsoluteZero` 且 `ChangeEnergy` 受 `-ThermalEnergy` 下限保护——于是太空→房间方向永远不会发生（ΔT<0 because 太空 0K 低）而房间→太空方向会传热，等效向太空散热[推断]）。
  4. **没有逐瓦片热传导**，也不处理墙体自身热容，只做房间级集总能流。
- **覆盖层**：`temperatureValueAt` 把 Kelvin/3 映射到 0-255 供 `OverlayMap` 上色（`Overlay.lua:49-58`）。

### 3.6 公用设施网络：电力、流体（`Utility` / `PowerNetwork` / `FluidNetwork` / `UtilityGrid`）

- **`Utility`**（电缆/水管）是 1×1、可拖拽（`DragType="path"`）、可被家具同格共存的“底图设施”（`Tile.Utilities` 按 `Type` 键，`Utility.cs:111-208`）。放置 `Utility.PlaceInstance`：校验位置 → Clone 占据 tile → 通知 4 邻同类型 Utility 触发 `Changed` → 若 `skipGridUpdate=false` 调 `UpdateGrid(obj)`（递归合并相邻同类型 Utility 到同一 `UtilityGrid`，借助 `gridUpdatedThisFrame` 与 `RunNextFrame` 复位防同帧重入/递归爆炸，`Utility.cs:551-613`）；`skipGridUpdate=true` 时先给临时 Grid 并 `SeekConnection`。`UpdateGrid` 结束时 `SeekConnection`：若本格有家具且其组件实现了 `IPluggable` 且 `UtilityType` 匹配 `typeTags`，调用 `Reconnect()`（`:641-653`）。
- **`PowerNetwork`**（`UtilityNetwork/PowerNetwork.cs`）：`HashSet<UtilityGrid> powerGrids`；`Update(dt)` 累加 `secondsPassed`，每 `secondsToTick = 1.0f` 游戏秒调一次 `Tick()` 遍历所有电网（`:17-24, 173-201`）。`IsConnected(plug)` = 所在电网 `HasAnyProducer()`；`HasPower` = 所在电网 `IsOperating`；`GetEfficiency` = 电网 `Efficiency`（`:146-171`）。`IPluggable` 接口字段：`IsProducer/IsConsumer/IsStorage/IsEmpty/IsFull/IsRunning/IsConnected/AllRequirementsFulfilled/OutputCanVary/OutputIsNeeded/InputCanVary/InputRate/OutputRate/StoredAmount/StorageCapacity/UtilityType/SubType/Reconnect()` 等（见 `PowerConnection.cs`、`IPluggable.cs`）。
- **`UtilityGrid.Tick()` 求解器**（`UtilityGrid.cs:162-261`）：
  1. 遍历连接，累计 `producersStable`（`IsProducer && AllRequirementsFulfilled` 的 `OutputRate`）、`consumersVarying`（`IsConsumer && AllRequirementsFulfilled && InputCanVary` 的 `InputRate`）、`consumersStable`。
  2. `currentLevel = producersStable - consumersVarying - consumersStable`。
  3. 若 `producersStable > 0 && currentLevel ≈ 0` → `IsOperating = true; return`（提前返回，**注意此时储能不充不放、`Efficiency` 保持上次值**）。
  4. 若 `currentLevel < 0`：把所有 `OutputCanVary` 的连接的 `OutputIsNeeded = true`（“按需启动发电机”）。
  5. 否则：在「当前盈余」下逐个把 `OutputIsNeeded` 的可变输出生产者关掉（减去其 OutputRate 后仍 ≥0 才关），从后往前贪心。
  6. 盈余则 `FillStorage`，不足则 `EmptyStorage`（储能按 `StoredAmount/InputRate/StorageCapacity` 顺序充放，`StoredAmount` setter 同时换算容量阈值索引用于 `water_tank` 等贴图动画，`:285-330`；`PowerConnection.StoredAmount` 同，`PowerConnection.cs:122-140`）。
  7. 效率：先置 `Efficiency=1`；若 `currentLevel<0 && consumersVarying>0`，`curLevelWithoutVary = currentLevel + consumersVarying`，若 >0 则 `Efficiency = clamp(curLevelWithoutVary/consumersVarying, 0, 1)`、否则 0；最终 `IsOperating = currentLevel >= 0 && Efficiency == 1`。
  - **语义**：可变输出=可按需开关的发电（如 `fission_reactor` 输出 5.0，RunCondition `pow_out_needed`；`solar_panel` 每次 `OnUpdate` 把 `OutputRate` 设为 `base_output * efficiency`，`Furniture.lua:481-486`）；可变输入=可降效运行的耗电设备（`oxygen_generator` `CanUseVariableEfficiency:true`，按效率产出气体），其 `Efficiency` 由 `PowerConnection.FixedFrequencyUpdate` 写入家具参数 `pow_efficiency`（`PowerConnection.cs:271-291`），供 `GasConnection` 的 `Efficiency: {FromParameter: "pow_efficiency"}` 读取——虽然 `GasConnection.FixedFrequencyUpdate` 里读取 Efficiency 的代码被注释掉了（`GasConnection.cs:87-92`）[归纳]。
- **`FluidNetwork`**（`UtilityNetwork/FluidNetwork.cs`）：与电力几乎复制粘贴，但 `PlugIn` 在“没有可插电网时新建一个空网格，然后 `FirstOrDefault`”——注释自承会形成“一个通用流体网格”（TODO，`:48-57`）；`FluidConnection.InputCanVary/OutputCanVary/AllRequirementsFulfilled` 固定 false/true（TODO，`FluidConnection.cs:155-186`）；`OnReconnecting` 直接 `FluidNetwork.PlugIn(this)`，不沿 Utility 邻接连通（TODO，`:293-297`）。因此**流体网络只是“单一全局池”的雏形**，`water_tank/water_generator/oxygen_generator` 的流体供求实际共享一个网络。`Utility.Deconstruct` 中只从 `PowerNetwork` 移除网格（`Utility.cs:364`），流体管道拆除后的网格处理不对称[归纳]。
- **组件模型**：`PowerConnection/FluidConnection/GasConnection/Workshop/Visuals` 继承 `BuildableComponent`（`Components/BuildableComponent.cs:21-151`），通过 `[BuildableComponentName("X")]` 标注、`FindComponentsInAssembly()` 反射扫全程序集建立名字→类型表，`FromJson(JToken componentToken)` 把 JSON 子对象直接 `ToObject(t)` 反序列化（`BuildableComponent.cs:128-151, 306-327`）。组件状态**不存字段**，而是通过 `ParameterDefinitions` 指定的参数名读写 `Furniture.Parameters`（`PowerConnection.cs:44-140, 389-423`），因此家具参数理论上可被存档并可在 Lua 侧直接读写（例如脚本 `Furniture.lua:599-603` 的 `Accumulator_GetSpriteName` 访问 `furniture.PowerConnection.CurrentThreshold`，而 C# 侧 `PowerConnection` 当前公开的是 `CurrentAccumulatorCharge`/`CurrentAccumulatorChargeIndex` 属性，没有 `CurrentThreshold`，也未见 `[MoonSharpVisible]` 暴露——说明 Lua 脚本与 C# 组件存在同步漂移，该函数被调用时会取到 nil[推断]）。
- **`Workshop` 组件**（`Components/Workshop.cs`）：通用“输入槽→加工时间→输出槽”的工厂组件，由原型 `ProductionChain` 配置（Name/ProcessingTime/Input/Output 各 Item 带 `ObjectType/Amount/SlotPosX/SlotPosY/HasHopper`）。`CanFunction` 若已选生产链则校验（注意 HaulConditions 分支里错误地用了 `RunConditions.ParamConditions`——若 RunConditions 为 null 会空引用；`Workshop.cs:185-189`）并 `HaulingJobForInputs`；`FixedFrequencyUpdate` 负责消耗输入、累计 `cur_processing_time`、到点后检查输出槽并生成产物。`fission_reactor` 用 Workshop 以 1 个 `power_cell` 60 秒产出（Output 为空），`power_cell_press`、`water_generator`（ice→？）、`metal_smelter` 等使用它（`Furniture.json:426-526`）。`furniture.Jobs`（`BuildableJobs`）是家具的任务挂载点：`Add(job)` 设 `job.buildable`、订阅 `OnJobStopped` 并 `jobManager.Enqueue`（`BuildableJobs.cs:160-171`）；`PauseAll/ResumeAll` 用于断电暂停（`:189-218`，但 `PauseAll` 只是移到 `pausedJobs` 列表，**并未从 `jobManager` 移除或暂停**，因此暂停期间任务仍可能被其他角色领取[推断]）。

## 4. 实体、AI 与任务系统

### 4.1 实体表示方式

- **不采用 ECS，也没有统一 Entity 基类**。四类“实体”各自独立继承/实现：`Furniture`（家具/墙/门/机器，`Furniture.cs:27` 实现 `ISelectable, IPrototypable, IContextActionProvider, IBuildable, IUpdatable`）、`Utility`（电缆/管道，`Utility.cs:24` 实现 `ISelectable, IPrototypable, IContextActionProvider, IBuildable`）、`Character`（角色，`Character.cs:42` 实现 `ISelectable, IContextActionProvider, IUpdatable`）、`Inventory`（地格料堆/角色携带，`Inventory.cs:22` 实现 `ISelectable, IContextActionProvider, IPrototypable`）。它们通过接口拼装能力：`IBuildable`（`Buildable/IBuildable.cs`：`Type/Tile/Width/Height/Jobs/EventActions/IsBeingDestroyed/IsValidPosition`）、`ISelectable`（`Functions/ISelectable.cs`）、`IContextActionProvider`（`ContextMenu/IContextActionProvider.cs`）。新增“可点击/可建造/可右键”的对象类型需要实现对应接口而非继承层级；Lua 侧通过 `[MoonSharpUserData]` 与 `GetName/GetDescription/GetContextMenuActions` 等接口方法统一查询（例如 `SelectionInfo`、`ContextMenu`）。
- **身份与索引**：`Character` 用静态 `currentID++` 与 `readonly int ID`（`Character.cs:45-48`），只增不减，存档不保存 ID（`Character.ToJSON` 里无 ID；读档后重新分配，`CharacterManager.FromJson` 不还原 ID，`CharacterManager.cs:124-184`）。`Furniture`/`Utility`/`Inventory` 无 ID，靠对象引用与 `Tile` 指针互查。`FurnitureManager.furnitures` 是 `List<Furniture>`，查询靠 LINQ 线性扫（`CountWithType`、`Find`、`FindPathToFurniture` 中的 `FurnitureManager.Where`，`FurnitureManager.cs:161-174`，`Pathfinder.cs:290`）。
- **坐标定位**：`Tile.GetNeighbours` 每次 `new Tile[10]` 并 LINQ `Where` 生成新数组（`Tile.cs:357-389`）——无邻接缓存，所有寻路/AI/气体/房间遍历都高频分配[归纳]；`Tile.GetNeighbours(true,true)` 是热点（如 `Path_TileGraph.GenerateEdgesByTile`、`World.DetermineVisibility`、`ActualFloodFill`、`TemperatureDiffusion.AddDiffusions`）。
- **销毁**：没有显式销毁系统。`Furniture.Uninstall/Deconstruct` 从网格、房间、寻路图、manager（经 `Removed` 事件 → `FurnitureManager.OnRemoved` 从列表移除并注销更新）、工具栏（`JobSpriteController` 订阅任务事件）等处逐一清理引用，最后依赖 GC（`Furniture.cs:821-888, 920-988`，`FurnitureManager.cs:225-230`）。`Utility.Deconstruct` 类似并调邻接 `UpdateGrid` + `Grid.Split()`（`Utility.cs:356-408`）。`Character` 没有死亡/移除流程（`Health` 存在但无人调用 `Death`；搜索 `OnDeath`/`Die` 无结果）[归纳]。
- **状态容器**：`World` 使用数组字段直存所有子系统引用（`World.cs:119-178`），并在 `SetupWorld` 中一律重建（`World.cs:474-509`）。`World.Current` 静态指向最近 `SetupWorld` 的世界（`World.cs:481`），释放靠析构器解绑 TimeManager 事件（`World.cs:80-84`）——**若旧 World 未 GC，其 Tick 回调可能继续在 TimeManager 上运行**，属于隐患[推断]。

### 4.2 角色状态机（`State` 体系）

- **框架**：`abstract class State { string Name; State NextState; virtual Enter()/Exit()/Interrupt(); abstract Update(dt); Finished()→character.SetState(NextState); }`（`State.cs:13-84`）。`Character` 持有 `state`（当前）、`stateQueue`（排队）、`globalStates`（目前仅 `NeedState`）。每帧 `EveryFrameUpdate`：先跑全部 `globalStates`（可打断/排队）→ 若 `state==null`：出队新状态，否则向 `JobManager.GetJob(this)` 要任务→`JobState`，否则 `IdleState` → `state.Update(dt)` → 动画更新 → 发 `OnCharacterChanged`（`Character.cs:323-361`）。
- **组合方式**：外层状态把“下一步要做的事”作为 `NextState` 传给内层，内层完成后 `Finished()` 回到外层；`FindInitiatingState()` 沿 `NextState` 走到链尾取根状态（`Character.cs:506-520`），`Character.MyJob` 即依赖此得到 `JobState.Job`（用于 UI/放置校验）。执行流：
  - `JobState`（`JobState.cs:20-154`）：构造时订阅 `job.OnJobCompleted/OnJobStopped` 并置 `IsBeingWorked=true`。`Update`：
    - 若 `jobFinished` → `Finished()`；
    - 若材料未齐（`Job.MaterialNeedsMet()==false`）且无可用库存（`IsRequiredInventoriesAvailable()==false`）→ `AbandonJob()`；否则 `SetState(new HaulState(character, Job, this))`；
    - 否则若不在工作点（`!Job.IsTileAtJobSite(CurrTile)`）→ `Pathfinder.FindPathToTile` 成功后 `SetState(new MoveState(character, Job.IsTileAtJobSite, path, this))`，失败则 `Interrupt()`；
    - 否则面向目标并 `Job.DoWork(dt)`。
    - `AbandonJob`：退订、`IsBeingWorked=false`、非 need 任务则 `jobManager.Enqueue(Job)` 放回队列并 `SetState(null)`；`Interrupt` 会调 `AbandonJob`。
  - `HaulState`（`HaulState.cs:25-145`）：把“搬材料”写成 5 个动作枚举 `DumpMaterial/FindMaterial/PickupMaterial/DeliverMaterial/DropOffmaterial`，每次 `Update` 由 `NextAction()` 依据「是否已扛东西、当前格是否有可捡的所需物、手里类型是否是任务要的、任务还差多少、背包是否满」决定。`FindMaterial` 用 `InventoryManager.GetPathToClosestInventoryOfType`（→`Pathfinder.FindPathToInventory`，走房间图）；找到就对库存 `inv.Claim(character, min(AvailableInventory, AmountDesired))` 并 `MoveState` 过去；`PickupMaterial` 调用 `InventoryManager.PlaceInventory(character, tileInventory, amount)`；`DeliverMaterial` 用 A* 走 `Job.IsTileAtJobSite`，无路则 `Job.AddCharCantReach(character); character.InterruptState()`；`DropOffmaterial` 调 `InventoryManager.PlaceInventory(Job, character)` 把物品累进 `Job.DeliveredItems` 并 `Job.DoWork(0)` 触发一次 worked 回调（库存 Lua 回调可借此取消任务/取走物品），然后 `Finished()`。
  - `MoveState`（`MoveState.cs:17-165`）：每帧若 `nextTile.IsEnterable()==Soon`（正在开的门）则原地等待；`distThisFrame = character.MovementSpeed / nextTile.MovementCost * dt`；`perc = distThisFrame / distToTravel`；`movementPercentage >= 1` 时切到 `nextTile`、`OnEnter()`（`WalkCount++`）、若目标满足或路径空则 `Finished()`；推进下一格时若 `Enterable==Never`（中途被墙堵）则直接 `Finished()`（注释 FIXME 说浪费了走向死路的行走）；`TileOffset` 用于在瓦片间插值渲染（`Character.X/Y/Z = CurrTile + TileOffset`）。`Enter()` 先剥掉路径开头的当前格，`Interrupt()` 若目标格有库存会 `ReleaseClaim`。
  - `IdleState`（`IdleState.cs:18-52`）：随机 0.2–2 s 后随机挑一个 4 邻可走格移动，否则回 `null` 重新分配。
  - `DumpState`（`DumpState.cs:15-54`）：手里物品任务不要时找可堆放的格（`Pathfinder.FindPathToDumpInventory`，Dijkstra 启发式），到达就放下。
  - `NeedState`（`NeedState.cs:12-48`）：全局状态。每帧更新所有 `Need`。**存在明确缺陷**：`needPercent` 与 `biggestNeed` 在循环内从未被赋值（`:21-28`），条件 `needPercent > 50` 恒假、`needPercent == 100` 恒假——因此**需求系统目前不会产生求医/求氧任务**，需求只会增长到 100 并触发 `OnUpdate`/`OnEmptyNeed` 等 Lua 事件而无人响应（`Need.cs:101-144` 与 `Need.lua` 的氧气逻辑已写好但入口未接上）。
- **决策链汇总**：`EveryFrameUpdate` → `JobManager.GetJob`（遍历角色可做类别、按角色优先级→任务优先级→路径时间挑最优）→ `JobState` → 选 `HaulState`/`MoveState`/`DoWork` → 完成事件回调（C# 闭包或 Lua 函数名）→ 放置家具/瓦片/进度推进 → `Finished()` 回到 `JobState` → 完成。**没有感知/记忆模块**，感知仅限 `Tile.CanSee`（可见性）与 `Job.CanJobRun` 的“可达房间”检查；没有效用评分、行为树、GOAP 或群体行为。

### 4.3 任务（Job）模型

- **字段**（`Job.cs:28-56, 170-255`）：`tile`、`buildablePrototype`（建造任务的成品原型）、`buildable`（拥有此任务的家具）、`canTakeFromStockpile`、`adjacent`、`acceptsAny`、`jobTimeRequired`、`jobRepeats`、`jobWorkedLua/jobCompletedLua`、`charsCantReach`、`RequestedItems`（`Dictionary<string, RequestedItem>`）、`DeliveredItems`（`Dictionary<string, Inventory>`）、`Priority`（High/Medium/Low，枚举值 0/1/2，“数值小者优先”）、`Category`（`JobCategory` 原型）、`OrderName`、`IsNeed/Critical/IsBeingWorked/IsActive/IsRepeating`、`JobTileType`。
- **`RequestedItem`**（`RequestedItem.cs:16-82`）：`Type/MinAmountRequested/MaxAmountRequested`；`AmountNeeded = max(Min - stack, 0)`、`AmountDesired = Max - stack`。`MaterialNeedsMet`：`acceptsAny` 时任一 DeliveredItems 非空；否则所有项 `AmountNeeded<=0`（`Job.cs:443-480`）。
- **`DoWork(workTime)`**（`Job.cs:324-376`）：先触发 `OnJobWorked` 与 `jobWorkedLua`（即便材料不足——让 Lua 动画/取货逻辑运行）；材料不足则直接返回不扣时间；`JobTime -= workTime`；≤0 时触发 `jobCompletedLua`、`OnJobCompleted`、`jobManager.Remove(this)`，非重复任务发 `OnJobStopped`，重复任务 `JobTime += jobTimeRequired`。
- **`JobManager`**（`JobManager.cs`）：`Dictionary<JobCategory, HashSet<Job>> jobQueue`，按 `PrototypeManager.JobCategory` 初始化（`Jobs.json`：need/construct/workshop/mining/hauling）。`Enqueue`：设 `IsBeingWorked=false`；负 JobTime 直接 `DoWork(0)` 即“立即完成”（`JobManager.cs:46-71`）。`GetJob(character)`（`:76-155`）：
  1. 角色优先级的枚举顺序 `Urgent, High, Medium, Low`（`CharacterJobPriority`，`Character.cs:27-33`；实际 `LoadPriorities` 一律 High，TODO 说要改）；
  2. 对每档优先级→每个类别：第一遍找该类别中 `IsActive && !IsBeingWorked && CanCharacterReach && CanJobRun(角色所在最近房间, changeState:true)==Active` 的任务里最高优先级（`bestJobPriority`）；**注意第一遍里就会对 `CanJobRun` 返回非 Active 的任务调用 `SuspendCantReach/SuspendWaitingForInventory`（changeState=true）**，于是这些任务被挂起并通过事件订阅等待房间变化/库存出现；
  3. 第二遍对同优先级的候选调 `Pathfinder.FindMinPathTime(character.CurrTile, job.tile, job.adjacent, bestJobPathtime)`（超过当前最优即早停的 A*），取最短；
  4. 返回最佳任务（同时发 `JobModified`）。**复杂度**：最坏对队列中每个任务做两次 A*，任务多时是性能热点[归纳]。
- **`CanJobRun`**（`Job.cs:672-721`）：先查材料：`RequestedItems.Count>0 && GetFirstFulfillableInventoryRequirement()==null` → `MissingInventory`（挂起并注册“该类型库存创建”回调或通配 `InventoryCreated`）；否则若 `tile!=null`：要求（非 adjacent 时目标可进入 或 adjacent 时邻格可达）且 `tile.CanSee`，再收集目标格及 4 邻所在房间，`Pathfinder.IsRoomReachable(角色房间, rooms)`（房间图 BFS）→ `Active`；否则 `CantReach`（挂起并订阅 `RoomManager.Removed` 与 `tile.TileChanged` 来 `ClearCharCantReach`）。
- **取消**：`CancelJob` 触发 `OnJobStopped`、若是家具建造任务释放工作点、`jobManager.Remove`（`Job.cs:418-437`）。`JobState.OnJobStopped` 置 `jobFinished=true` 并清订阅（`JobState.cs:117-133`），因此对正在被角色执行的任务取消能令角色退出。
- **Lua 创建任务**：脚本通过 `Job.__new(...)` 构造（`LuaFunctions.cs:38` 注册全局），经 `furniture.Jobs.Add(job)` 挂到家具并进队。典型模式如 `Stockpile_UpdateAction`（`Furniture.lua:160-238`）：每个 stockpile 的 `OnUpdate` 慢更新时检查自己是否满/是否已有任务，若无则用 `Job.__new(tile, ..., itemsDesired, Job.JobPriority.Low, "hauling", false)`，设 `job.acceptsAny=true`、`canTakeFromStockpile=false`，注册 `RegisterJobWorkedCallback("Stockpile_JobWorked")`（回调里 `job.CancelJob()` 并把收到的物品放回格上），然后 `furniture.Jobs.Add`。**它的注释自承该 Lua 每次 `OnUpdate` 都跑、很浪费**（`Furniture.lua:167-173`）。类似模式还有 `MiningDroneStation_UpdateAction`（重复任务 1 s、完成回调产出 2 个矿）、`MetalSmelter_UpdateAction`（旧式 Lua 加工逻辑，与 `Workshop` 组件功能重叠，是迁移中的遗留[推断]）、`CloningPod_UpdateAction`（10 s 任务完成后 `CharacterManager.Create` 新角色并自毁）。
- **Severity 缺陷**：`Job` 拷贝构造器 `jobCompletedLua = new List<string>(other.jobWorkedLua)`（`Job.cs:156`）把 worked 列表复制给 completed——`Clone()` 得到的任务丢了完成 Lua 回调并重复了 worked 回调。`Job.DropPriority/RaisePriority` 用 `Mathf.Min((int)Low, (int)Priority + 1)` 与 `Mathf.Max((int)High, (int)Priority - 1)`（`Job.cs:571-579`）方向写反：对 High(0) 调 Drop 得 `min(2, 1)=1`? 实际 Drop: `Priority+1` 应取较小值以不越界？`(int)Low=2`，`min(2, 0+1)=1`（Medium，正确降一档）；Raise: `(int)High=0`，`max(0, 2-1)=1`（Medium，正确升一档）——看似巧合地正确[归纳]。`Job.GetName` 用 `PrototypeManager.Furniture.Get(Type)` 再取 Name 并做本地化，对非家具任务（如 MiningDroneStation）走 catch 回退。

### 4.4 库存与预留（`Inventory` / `InventoryManager`）

- `Inventory`（`Inventory.cs:22-325`）：`Type/MaxStackSize/BasePrice/Category/StackSize/Tile/Locked/claims`；`AvailableInventory = StackSize - Σ(未过期 claims.amount)`，`ClaimDuration = 120` 秒按 `TimeManager.Instance.GameTime` 计时（`:24-27, 110-118`）；`Claim/ReleaseClaim`；`CanBePickedUp(canTakeFromStockpile)`：不可拿 `Tile==null` 或 `Locked` 的；若所在格有 `Storage` 标签家具且 `canTakeFromStockpile==false` 则不可拿（`InventoryManager.cs:36-46`）。
- **`InventoryManager`**：`Dictionary<string, List<Inventory>> Inventories`（类型→堆列表）；`PlaceInventory` 系列负责“格↔格”“角色↔格”“任务↔角色”转移并维护索引；`CleanupInventory` 在 `StackSize==0` 时从列表移除并清 `Tile.Inventory`/`Tile`（`InventoryManager.cs:375-393`）；`PlaceInventoryAround(tile, inv, radius=3)` 用方形螺旋搜索（`GetFirstTileWithValidInventoryPlacement`，`:69-115`）；`ConsumeInventory(tile, amount)`（workshop 消耗）；`RemoveInventoryOfType(type, qty, onlyFromStockpiles)`（交易扣货；注意其 `onlyFromStockpiles` 过滤条件 `furniture.Type != "Stockpile" || furniture.HasTypeTag("Stockpile")` 写反——应为 `!HasTypeTag("Stockpile")` 才跳过，见 `:260-271`，导致从非 stockpile 家具格扣货而跳过真 stockpile[推断]）；`InventoryCreated` 事件 + 按类型回调 `inventoryTypeCreated` 唤醒等待库存的任务（`:366-373, 405-414`）。
- **存档**：`InventoryManager.ToJson` 只序列化 `Tile != null` 的堆（角色携带的由 `CharacterManager` 单独序列化，`InventoryManager.cs:333-348`，`Character.cs:394-397`）。

### 4.5 寻路与空间查询

- **双层寻路**：
  - **瓦片图 `Path_TileGraph`**：`Dictionary<Tile, Path_Node<Tile>>`，为**全部**瓦片建节点（注释说非 floor 不建但实际代码取消了过滤，`Path_TileGraph.cs:29-45`）；`GenerateEdgesByTile` 用 `GetNeighbours(true, true)`（8 邻+上下），只对 `PathfindingCost > 0 && !IsClippingCorner` 的邻格建边（`:71-101`）。**惰性构建**（`World.TileGraph` 首次访问 new，`World.cs:180-191`），瓦片类型变化时 `World.OnTileTypeChangedCallback` 对自身及 `Down()` 调 `RegenerateGraphAtTile`（`:625-639`）；家具创建若 `MovementCost != 1` 调 `RegenerateGraphAtTile(furniture.Tile)`（`:596-611`）；家具卸载时也局部重建；整图 `InvalidateTileGraph` 只置空引用（`:239-242`）。
  - **房间图 `Path_RoomGraph`**：`Dictionary<Room, Path_Node<Room>>`；每个内部房间通过 `FindExits()`（内部格 4 邻中的 `IsExit()` 家具即 `EnclosesRoom && MovementCost>0` 的门，`Room.cs:133-153`）找到出口，再找出口对角+四邻中的其它房间建边、cost=1（`Path_RoomGraph.cs:55-79`）；外部房间的边反向建、cost=10（“避免无谓离开基地”，`GenerateEdgesOutside`，`:81-110`）。房间 `Adding/Removing` 事件置空 `roomGraph`（`World.cs:487-488`）使其惰性重建——**每次封/拆墙都会全量重建房间图**。
  - **A* 实现**：`Path_AStar`（`Path_AStar.cs:29-136`）用 `PathfindingPriorityQueue`（二叉堆 + duplicate-key 比较器，`PathfindingPriorityQueue.cs`）；`f = g + costEstimate(tile)`；每步 `g += neighbor.PathfindingCost * Dist_between(cur, nbr)`（正交 1、对角 1.41421356237、垂直 1，`:212-240`）；支持 `maxPathTime`：初判启发值超限直接返回，扩展时 `f > maxPathTime` 不入开集，用于 `FindMinPathTime` 在 `JobManager.GetJob` 中剪枝。`Path_AStar` 与 `RoomPath_AStar` 各自复制了几乎相同的骨架（代码重复，`RoomPath_AStar.cs:106` 的 `tentative_g_score = g_score[current] + costEstimate(neighbor.data)`——把启发（房间 TileCount）当边权，且 `f = g + h` 重复加了一次启发[归纳]）。
  - **库存与家具寻路**：`Pathfinder.FindPathToInventory(start, types, canTakeFromStockpile)`（`Pathfinder.cs:96-144`）：先用 `RoomPath_AStar` 在房间图找“包含可拾取该类型库存的房间”（`RoomGoalInventoryEvaluator` 对每个房间遍历全部该类型库存判断 `inv.Tile.GetNearestRoom()==room`——每次评估 O(库存数)），找到房间路径后取最后两房间的出口 tile（`GetNearestExit` → `Room.FindExitBetween`），再在该出口附近用欧氏距离挑最近库存格，最后 `FindPathToTile` 单格 A*；若房间图无路径（比如只有门的怪异情况）回退到全格 Dijkstra（启发 0）。`FindPathToFurniture` 同构（`:266-308`）。`IsRoomReachable(start, goalSet)` 是房间图上的 BFS（`:210-246`）。
- **复杂度与缓存**：没有路径缓存（`Pathfinding/Cache.cs` 存在但未在 `Pathfinder` 中使用，属未启用代码[归纳]）；`JobManager.GetJob` 对每个候选任务至少一次 A*，库存搬运用房间图 + 一次 A*；`Path_TileGraph` 全量节点字典占 `W*H*D` 项；`Tile.GetNeighbours` 每次分配数组。这些在 100×100×5 世界 + 数十角色 + 数十任务的规模下尚可，但随实体数增长是首要瓶颈[推断]。
- **可见性**：`Tile.CanSee` 在开局 `DetermineVisibility` BFS 与家具卸载后 `SetCanSee()`（从该格向 4 邻递归扩散，`Tile.cs:733-750`）设置；`Job.CanJobRun` 要求 `tile.CanSee`，Furniture/Creature 精灵在不可见时用空白精灵（`FurnitureSpriteController.cs:146-155`）。没有战争迷雾的逐帧更新。

## 5. 宏观系统

- **阵营/国家/科技/外交/人口宏观层：不存在**。本仓库是单基地、单小队（默认 1 人起）微观管理模拟；没有文明、文化、宗教、贸易网络、宏观经济或政治系统。以下“宏观/外围”系统是它实际拥有的全部：
  - **货币与钱包**：`Wallet` 按名称字典存 `Currency`（`Wallet.cs:14-88`）；初始货币来自 `WorldGen/default.json` 的 `Wallet` 节（`Quill Corp Bucks` 150、`Inter-Galactic Credits` 0），经 `WorldGenerator.ReadJsonWallet → Wallet.AddCurrency`（依据 `PrototypeManager.Currency` 原型 Clone，`Wallet.cs:54-62`）。`Currency.json` 原型定义在 `Data/Prototypes/Currency.json`。
  - **贸易与商船**：`TradeController`（`Controllers/Events/TradeController.cs`）每 5 分钟调度评估：找带 `LandingPad` 标签的家具 → `CallTradeShipTest` 随机取一个 `TraderPrototype`（`PrototypeManager.Trader[Random.Range(0, Count-1)]`——**Range 上限应为 Count，否则最后一个原型永不被选中且 Count==1 时 Range(0,0) 正常但 Count==0 越界**；同类错误在 `TraderPrototype.CreateTrader` 的 `Random.Range(0, PotentialNames.Count - 1)`、`TradeController.FindRandomLandingPadWithouTrader`、`HeadlineGenerator.OnUpdatedHeadline` 分界 `>` 与 `<` 混淆，见 §12）→ `TraderPrototype.CreateTrader()`（`TraderPrototype.cs:77-121`）按 `PotentialStock` 的 `Rarity` 概率与 `MinQuantity/MaxQuantity` 生成库存，并按 `Min/MaxSaleMarginMultiplier`、`Min/MaxCurrencyBalance` 随机 → 创建带 `TraderShipController` 与 `SpriteRenderer` 的 GameObject（把 `flying` 动画帧用 `SpriteManager.GetSprite("Trader", ...)` 显示）→ 到达后 `ShowTradeDialogBox` 用 `Trade(playerTrader, trader)` 打开交易界面；成交后 `TrasfertTradedItems` 把玩家买入的物品 `PlaceInventoryAround(landingTile, inv, 6)` 放进世界，卖出的 `RemoveInventoryOfType(..., onlyFromStockpiles:true)`，余额加 `TradeCurrencyBalanceForPlayer`（`:99-116`）。`Trade/TradeItem/Trader` 是纯数据 + 计算；**商船只做 UI 表现层移动，不参与世界网格**。
  - **舰船/泊位**：`ShipManager`（`ShipManager.cs`）管理 `shipsInWorld` 与 `berthShipMap`（家具→Ship）；`Ship` 有 `WRAPPED`（收拢，不可见）/`UNWRAPPED`（在地图上展开瓦片与家具）两态；`BerthShip` → `ship.UnwrapAtBerth()` 把原型里的 `Tiles`/`Furnitures`（相对于泊位点按 `BerthDirection` 旋转）写入世界网格并设为 UNWRAPPED；`DeberthShip` → `ship.Wrap()` 把那些格恢复为空（`ShipManager.cs:130-160`，`Ship.cs:304-341`）。`Ship.Update` 每帧（`World.TickEveryFrame` 调 `ShipManager.Update`）对 WRAPPED 船朝目标点线性靠近，距目标 < 0.1 时若 `Berth!=null` 则 `BerthShip` 或清除目标（`Ship.cs:271-297`）。`ShipManager`/`Ship` **不参与存档**（`World.ToJson` 无 Ships 键）。
  - **任务（Quest）**：`Quest` 原型（`Quest.json` 4 条：Mining Drone Beta Test Program / Process Raw Iron / Survival basics - Fresh / Hot topic），目标用 Lua `Quest_Have_Furniture_Built` 判定家具数量，奖励用 `Quest_Spawn_Inventory` 在中心附近 6 格内放物（`Quest.lua:15-35`）。`QuestController` 每 5 秒扫描 `PrototypeManager.Quest.Values.Where(q => q.IsAccepted && !q.IsCompleted)` 及“已完成但有未领奖励”的并调用 Lua（`QuestController.cs:25-80`）。**缺陷**：`IsAccepted/IsCompleted/IsCollected` 直接可变在全局原型单例上，读档不会重置、两局共享；`IsQuestCompleted` 每轮先置 `quest.IsCompleted = true` 再与每个 goal 做 `&=`（`:59-69`）——一旦为 false 后就不会再变 true（虽然每次从头赋值 true 后再与，实际是由 Lua 重新设置 goal.IsCompleted 的；但 Lua 只在 `goal.IsCompleted=false` 后按数量置 true）——可行，但全局副作用导致不可多存档隔离。界面入口见 `UI/DialogBox/Quest/*`。
  - **游戏事件（GameEvent）**：`GameEventManager` 构造时只把 `PrototypeManager.GameEvent[0].Clone()`（即 `NewCrewMember`）加入 `currentEvents`（`GameEventManager.cs:18-24`）——**只支持一个事件且索引取第一个**；`World.TickEveryFrame` 每帧调 `GameEventManager.Update`。`GameEvent.Update` 对每个 precondition Lua 返回 boolean/数值求和，全满足且 `executed==false && (MaxRepeats<=0 || repeats<MaxRepeats)` → `Execute()` 调所有 executionActions（`GameEvent.lua:8-21`：每 30 秒计时器满足后生成一个随机名字的角色，MaxRepeats 3）。**`GameEvent.Update` 未把 `timer` 累加（由 Lua 调 `gameEvent.AddTimer(deltaTime)`），且 `MaxRepeats` 读自 JSON 时若属性缺失 `(int)innerJson["MaxRepeats"]` 对 null token 会抛异常[推断]。**
  - **自动存档/头条**：见 §2.3。`HeadlineGenerator` 在 50–100 s 随机间隔切头条；其 `OnUpdatedHeadline` 的索引边界 `index > Count` 应为 `>=`。
  - **角色属性与需求**：`Stat.cs` 与 `Stats.json`（六维：Strength/Dexterity/Constitution/Intelligence/Wisdom/Charisma）；`Character.LoadStats` 随机 1–20，`UseStats` 用 Dexterity 算速度 `speed = baseSpeed + 0.3*baseSpeed*(Dex-10)/10`（baseSpeed=5 tiles/s），用 Constitution 算生命 `50 + Con*5`（`Character.cs:552-586`）。`Need`（`Need.cs`，原型 `oxygen/sleep`）：`Amount` 0–100 钳制、`GrowthRate`（oxy 0.3/s、sleep 0.15/s）、`RestoreNeedAmount=100`、`RestoreNeedFurn`、`RestoreNeedTime`；`Update(dt)` 先 `OnUpdate` Lua（氧气按气压动态）或默认 `Amount += GrowthRate*dt`，再按阈值 100/90/75/50 触发 `OnEmptyNeed/OnSevereNeed/OnCriticalNeed/OnModerateNeed` 事件；`CompleteJobNorm/Crit`（`NeedState` 本该用于创建 `need` 类任务时把需求减 100 或 1/4，但 `NeedState` 缺陷使这条链断开，见 §4.2）。`HealthSystem`（`Models/Health/HealthSystem.cs`，228 行）存在且被 `Character`/`Furniture` 持有，但除上下文菜单的 +5/-5 调试按钮外没有被战斗/需求/Lua 使用[归纳]。
  - **宏微耦合点**：产业与资源流完全是微观的——`Workshop` 组件 / `MiningDroneStation` / `MetalSmelter` / `OreMine` Lua 把原料加工成中间品，任务与库存搬运完成物流；`PowerNetwork/UtilityGrid` 以“秒级 Tick + 需求汇总”把大量机器耦合到统一电网；`TemperatureDiffusion` 以“房间图上的线性扩散”让热源（heater/rtg）和气体压力相互影响。

## 6. 关键数据模型与数据结构

### 6.1 `Tile`（每格状态容器，`Tile.cs:29-127`）

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `type` | `TileType` | 地形原型（empty/floor/ladder） | 私有；只能通过 `SetTileType` 改以触发房间洪水填充 |
| `ReservedAsWorkSpotBy` | `HashSet<Furniture>` | 哪些家具把此格当工作点 | 阻止在工作点建家具（`IsValidPosition`） |
| `Inventory` | `Inventory` | 地面料堆（单堆） | 满/异类不可叠加 |
| `Room` | `Room` | 所属房间；`null` 或 `OutsideRoom` 表示外部/未分配 | 由洪水填充赋值 |
| `Characters` | `List<Character>` | 站在此格的（浮点插值中的）角色 | `CurrTile` setter 维护 |
| `Furniture` | `Furniture` | 占据此格的家具（多格家具所有覆盖格指向同一实例） | `PlaceFurniture` 批量写 |
| `WalkCount` | `int` | 被踩次数（清洁机制预留） | `OnEnter++`、`OnTileClean=0` |
| `Utilities` | `Dictionary<string, Utility>` | 此格公用设施，按类型字符串键 | 允许一格多种 |
| `PathfindingCost` | `float` | 进入此格的 A* 代价 | 规则见下 |
| `PendingBuildJobs` | `HashSet<Job>` | 此格上未完成的建造任务 | 注释自认“terrible way” |
| `MovementModifier` | `float` | 地形移动修正乘子 | 默认 1 |
| `CanSee` | `bool` | 是否已揭开（对玩家/任务可见） | 可见性 BFS |

- **容器选型**：`tiles` 用 `Tile[,,]` 稠密数组（O(1) 坐标访问，按 100×100×5=5 万对象预分配；每个 `Tile` 构造时分配 4 个集合/字典 → 5 万 × 多层 ~ 200KB 空集合开销可接受）；`Furniture`/`Utility`/`Character` 用 `List`（线性扫为主）；`Job` 用 `HashSet` 按类别分桶（不排序，靠两遍扫找最优，`JobManager.cs:18, 99-139`）；`Inventory` 用“类型→List”字典（`InventoryManager.cs:27`）；房间用 `List<Room>` 且 ID=索引（`RoomManager.cs:23`，`Room.cs:34-40`）。

### 6.2 `Furniture`（原型与实例同构，`Furniture.cs:27-162, 165-417`）

| 字段/属性 | 类型 | 语义 |
|---|---|---|
| `Type` | `string` | 原型键；也是默认贴图名、本地化键前缀 |
| `Tile` | `Tile` | 基格（左下角） |
| `Width/Height/CanRotate/Rotation` | `int,int,bool,float` | 占地与旋转（旋转 90/270 时交换宽高，`SetRotation`） |
| `MovementCost/PathfindingWeight/PathfindingModifier` | `float` | 进入代价乘子与权重/修正项 |
| `EnclosesRoom` | `bool` | 是否挡气/隔房间（墙、门、air_pump）与砖状 `IsExit`（且 MovementCost>0） |
| `LinksToNeighbours` | `string` | 邻接贴图后缀模式（wall/stockpile/astro_wall） |
| `DragType` | `string` | UI 拖拽建造模式（single/path/area） |
| `typeTags` | `HashSet<string>` | 能力标签（Wall/Door/Storage/Workstation/Generator/LandingPad/Non-deconstructible 等） |
| `Parameters` | `Parameter` | 运行时参数树（全字符串弱类型；组件、Lua、存档共用） |
| `components` | `HashSet<BuildableComponent>` | 行为组件（Power/Fluid/Gas/Workshop/Visuals） |
| `orderActions` | `Dictionary<string, OrderAction>` | JSON 反序列化来的订单动作（Build/Deconstruct/Uninstall/Mine） |
| `Jobs` | `BuildableJobs` | 挂在家具上的任务列表 + 工作点/输入点/输出点偏移 |
| `EventActions` | `EventActions` | 事件名→Lua 回调名列表（OnInstall/OnUninstall/OnUpdate/OnFastUpdate/OnPowerOff/OnBerth/OnDeberth…） |
| `Animations` | `FurnitureAnimation` | 状态动画帧集与播放 |
| `health` | `HealthSystem` | 可选；JSON `Health` 为 -1 则无敌 |
| `IsOperating/Requirements/prevUpdatePowerOn` | `bool/Flags/bool` | 运行状态与缺失需求位标志（UI 图标） |

- **克隆语义**：`Furniture(Furniture other)` 深拷贝 `typeTags/Parameters/Jobs/components/orderActions/Animations/EventActions/tileTypeBuildPermissions`，但 `health = other.health` 是浅拷贝（共享 HealthSystem！多个同类家具实例共享同一生命值对象——原型可能不带 Health 时为 null；若原型带则读档/放置多个实例会共享，属缺陷[推断]）、`LinksToNeighbours`、`ReplaceableFurniture`（列表引用共享，`Furniture.cs:94-162`）。`Furniture.PlaceInstance`（`:426-482`）对 Clone 执行 `tile.PlaceFurniture`（多格写引用）、初始化组件 `Initialize(furnObj)`、通知邻接家具 `Changed`、`ReserveTileAsWorkSpot`、触发 `OnInstall` Lua。
- **`FurnitureManager.PlaceFurniture`**（`FurnitureManager.cs:66-101`）：放置后再判断 `RequiresFastUpdate/RequiresSlowUpdate` 注册到 `TimeManager`、若 `EnclosesRoom` 触发房间洪水填充、发 `Created`。`FromJson` 读档时 `doRoomFloodFill=false` 放置并恢复 Parameters（`:205-219`）。

### 6.3 `Parameter`（全字符串参数树，`Parameter.cs:15-244`）

- 每个 `Parameter` 有 `name`、`value`（`string`）与可选 `contents`（子参数字典）——树形结构表达嵌套 JSON；`ToFloat()/ToInt()/ToBool()` 每次解析字符串（`ToBool`: 等于 `"true"`（忽略大小写）或 `ToFloat().AreEqual(1)`，`:127-137`）；`ChangeFloatValue(float)` 把 `value` 写为 `string.Empty + (ToFloat() + value)`（`:160-163`，用系统默认区域性格式，**在逗号小数点区域会破坏解析**，属 i18n 隐患）；`this[string key]` 找不到时**自动创建并插入空参数**（`:77-95`，读不存在的参数会污染字典，但方便 Lua 写 `furniture.Parameters["x"].ToFloat()`）；`ToJson()` 有一个早退 bug：`foreach (string key in contents.Keys) { contentsJson.Add(key, contents[key].ToJson()); return contentsJson; }`——**多键参数树序列化只输出第一个子键**（`:195-208`）！这对家具 `Parameters` 存档影响重大：任何带 2+ 个键（如 door 的 openness/is_opening/thermal_diffusivity、oxygen_generator 等组件的 pow_*/cur_* 参数）的家具，**读档后只剩第一个参数**。这是本仓库可验证的最严重数据一致性缺陷之一。
- `FromJson` 用 `valueToken.Children().Count() >= 1` 区分嵌套与标量，`(string)valueToken` 转字符串（`:210-235`）。

### 6.4 `Room` / `AtmosphereComponent` / `TemperatureDiffusion` 字段表

| 类型 | 字段 | 语义 |
|---|---|---|
| `Room` | `tiles: HashSet<Tile>`、`boundaryTiles: HashSet<Tile>`(懒缓存)、`Atmosphere: AtmosphereComponent`、`RoomBehaviors: Dictionary<string,RoomBehavior>`、`ID → RoomManager.GetRoomID(this)` | ID 是列表索引，O(n) |
| `AtmosphereComponent` | `gasses: Dictionary<string,float>`、`TotalGas: float`、`internalThermalEnergy: float`、`internalTemperature: TemperatureValue` | `ThermalEnergy` 属性 setter 更新温度 |
| `TemperatureDiffusion` | `diffusion: float[R,R]`、`sinksAndSources: HashSet<Furniture>`、`world: World` | 矩阵按 [`r1.ID`,`r2.ID`] 索引，房间增删后整表重建 |
| `WorldTime` | `Seconds: float`（唯一存储） | 派生 Hour/Minute/Day/Quarter/Year；2999 起算；15 天/季、4 季/年 |
| `UtilityGrid` | `connections: HashSet<IPluggable>`、`IsOperating/Efficiency`、`UtilityType/SubType` | 见 §3.6 |
| `ScheduledEvent` | `Name/OnFire(委托)/EventType/LuaFunctionName/RepeatsLeft/Cooldown/TimeToWait/RepeatsForever/IsSaveable` | `Finished => RepeatsLeft<1 && !RepeatsForever` |
| `JobCategory` | `type/LocalizationName/IsHidden` | 原型 JSON 键即 Type，`hidden` 控制 UI 是否显示 |

### 6.5 `Character` / `Inventory` / `Job` 字段表（摘要）

| 类型 | 关键字段 | 语义 |
|---|---|---|
| `Character` | `ID(static 自增)`、`currTile`、`speed(由Dexterity算)`、`health`、`state/stateQueue/globalStates`、`Needs[], Stats, Priorities, Path, TileOffset, IsWalking, CharFacing, Inventory, Name` | 仅一个 `Inventory` 携带槽；没有装备/技能等级/经验 |
| `Inventory` | `Type, StackSize, MaxStackSize, BasePrice, Category, Tile, Locked, claims(List<InventoryClaim(time,amount)>)` | `AvailableInventory` 按 `GameTime-claim.time<120` 计有效预留 |
| `Job` | `tile, buildablePrototype, buildable, RequestedItems, DeliveredItems, JobTime, jobTimeRequired, jobRepeats, Priority, Category, OrderName, adjacent, acceptsAny, canTakeFromStockpile, IsNeed, Critical, charsCantReach, jobWorkedLua, jobCompletedLua` | 事件：`OnJobCompleted/OnJobStopped/OnJobWorked` |
| `RequestedItem` | `Type, MinAmountRequested, MaxAmountRequested` | 搬运量与“够不够”双阈值 |

### 6.6 关键枚举一览

- `Enterability { Yes, Never, Soon }`（`Tile.cs:20-25`；Lua 侧复制常量 `ENTERABILITY_YES/NO/SOON = 0/1/2`，`Furniture.lua:8-12`——两处必须手工同步，注释 TODO 承认）。
- `Job.JobPriority { High=0, Medium=1, Low=2 }`、`Job.JobState { Active, CantReach, MissingInventory, Suspended }`（`Job.cs:177-190`）。
- `CharacterJobPriority { Urgent, High, Medium, Low }`、`Facing { NORTH, EAST, SOUTH, WEST }`（`Character.cs:19-33`）。
- `BuildableComponent.Requirements` `[Flags] { None=0, Power=1, Production=2, Gas=4, Fluid=8 }`、`ConditionType { IsGreaterThanZero, IsLessThanOne, IsZero, IsTrue, IsFalse }`（`BuildableComponent.cs:42-59`）。
- `BuildableComponent` 条件/参数声明：`ConditionsJsonConvertor` 把 JSON `{"pow_is_running":"IsTrue"}` 读成 `List<ParameterCondition>`（`BuildableComponent.cs:393-437`）；`SourceDataInfo { Value, FromParameter, FromFunction }` 允许贴图名/效率/速率来自常量、参数或 Lua 函数三选一（`:369-378, 260-304`）。
- `ShipState { WRAPPED, UNWRAPPED }`、`BerthDirection { NORTH, SOUTH, EAST, WEST }`（`Ship.cs:15-25`）。
- `OverlayDescriptor.ColorMapOption { Jet, Random, Palette }`（`OverlayDescriptor.cs:29-34`）。
- `BuildMode { FLOOR, ROOMBEHAVIOR, FURNITURE, UTILITY, DECONSTRUCT, MINE }`（`BuildModeController.cs:18-26`）。
- `Functions.Type { Lua, CSharp }`（`Functions.cs:23-27`）；`ModsManager.Type { Intro, MainScene }`（`ModsManager.cs:41-44`）。
- `WorldGenerator` 原型结构：`AsteroidInfo { AsteroidSize, AsteroidDensity, ResourceChance, Resources: List<Resource { Type, Source, Min, Max, WeightedChance }> }`（`WorldGenerator.cs:257-281`；注意 `default.json` 用 `source/min/max/weightedChance` 小写键，`ToObject<AsteroidInfo>` 靠 Newtonsoft 大小写不敏感匹配成功[推断]）。
- Lua 侧 `Parameter.ToBool`/`SetValue(not bool)` 等依赖 MoonSharp 的转换；Lua 中 `World.Current.GetTileAt(World.Current.Width / 2, ...)` 依赖 Lua 数字隐式转 C# int（MoonSharp 自动数值转换，`GameEvent.lua:18`）。

## 7. 架构范式与解耦机制

- **范式占比（定性）**：以 **OOP 模型 + 组件化家具（轻量、非 ECS）+ 数据驱动（JSON 原型）+ 脚本驱动（Lua/C# 回调名）+ C# 事件（`event Action<T>`）** 的混合为主；没有 Actor 框架、消息总线、依赖注入容器或 ECS。`BuildableComponent` 是唯一接近组件模式的结构，但它挂在 `Furniture` 的 `HashSet` 里、以 `ParentFurniture` 回指，不是真正的数据-系统分离。模拟更新是拉式轮询（TimeManager 事件 → Manager/Character 列表循环），不是推式消息队列。
- **“系统爆炸”的规避手段**：
  1. **原型 + 数据字段**：一个新家具通常只需在 `Furniture.json` 增加一个键（TypeTags、MovementCost、Width/Height、OrderActions、Components、Parameters、EventActions、Animations），必要时加 Lua 函数，无需改 C#。示例：`oxygen_generator` 完全由 `Visuals + PowerConnection + FluidConnection + GasConnection` 四个通用组件组合出行为（`Furniture.json:267-363`）；`fission_reactor` 由 `Visuals + Workshop + PowerConnection` 组合（`:426-526`）；`heater/rtg` 由 `PowerConnection + Parameters + Lua OnInstall/OnUpdate 回调` 组合。
  2. **反射发现扩展点**：`[BuildableComponentName]` 扫程序集注册组件类型（`BuildableComponent.cs:306-327`）；`[OrderActionName]` 扫程序集注册订单动作（`OrderAction.cs:111-132`）；DevConsole 用 `[Command]`/`[Parser]` 反射注册命令与参数解析器（`DevConsole.cs:990-1012`）。
  3. **按原型类型分区的函数命名空间**：`FunctionsManager` 注册 13 个命名空间（Furniture/Utility/RoomBehavior/Need/GameEvent/TileType/Quest/ScheduledEvent/Overlay/DevConsole/ModDialogBox/SettingsMenu/PerformanceHUD），同类 Lua/C# 脚本按域加载，避免命名冲突（`FunctionsManager.cs:148-172`，`ModsManager.cs:147-195`）。
  4. **事件名→函数名列表的间接表**：`EventActions`（`Models/Events/EventAction.cs:24, 103-110`）让 JSON 只写字符串名，Lua 侧函数可热改；`Trigger(actionName, params object[] parameters)` 通过 `FunctionsManager.Get(parameters[0].GetType().Name)` 用**第一个参数的类型名**选域——所以 `EventActions.Trigger("OnInstall", furnObj)` 自动进 Furniture 域，`RoomBehavior.CallEventAction` 传的是 `this`（RoomBehavior）进 RoomBehavior 域（`RoomBehavior.cs:360-364`）。这是一个巧妙的隐式约定，也很脆弱（传错第一个参数类型即找错域或返回 null）。
- **契约与接口**：`IPrototypable`（`Type` + `ReadJsonPrototype(JProperty)`，`IPrototypable.cs`）、`IUpdatable`（`EveryFrameUpdate/FixedFrequencyUpdate`，`IUpdatable.cs`）、`ISelectable`（`GetName/GetDescription/GetJobDescription/GetAdditionalInfo`）、`IContextActionProvider`（`GetContextMenuActions(ContextMenu)`）、`IPluggable`。选择面板/右键菜单/任务列表都只面向 `ISelectable`/`IContextActionProvider`，因此新增可交互对象只要实现这两个接口即可出现在 UI。
- **Lua 的 C# 可见面**：`[MoonSharpUserData]` 标在 `World/Tile/Furniture/Utility/Character/Job/Inventory/Room/AtmosphereComponent/WorldTime/Parameter/Parameter...` 上；`LuaFunctions` 构造时 `UserData.RegisterAssembly()` 并额外 `RegisterGlobal` Inventory/Job/ModUtils/World/WorldController/Connection/Scheduler/Scheduler.ScheduledEvent/RequestedItem/DevConsole/Settings（`LuaFunctions.cs:20-48`）。C# 侧 `[MoonSharpVisible(true)]` 用于把私有方法（如 `Furniture.UpdateOnChanged`、`Utility.UpdateOnChanged`、`RoomBehavior.CallEventAction`）暴露给 Lua（`Furniture.cs:1319-1326`，`Utility.cs:660-667`，`RoomBehavior.cs:360-364`）。
- **插件/Mod 钩子**：无正式插件 API；Mod 就是“在 `StreamingAssets/Data/Mods/<mod>/` 放同名文件（Lua/JSON/C#/图片/音频）”由 `ModsManager.LoadTextFile/LoadDirectoryAssets` 依次加载（`ModsManager.cs:303-358`）。同 tag 的原型 `Set` 覆盖旧原型（`PrototypeMap.Add/Set`，`PrototypeMap.cs:117-139`）；Lua 脚本 `LoadScript` 是 `script.DoString(text, script.Globals)` 在同一个全局表追加函数（`LuaFunctions.cs:65-79`），**因此 Mod 可用同名 Lua 函数覆盖内置函数，也可新增函数；但“新增同 tag 的原型 JSON”不会自动追加——`LoadJsonPrototypes` 对每个子键调用 `Set`，所以 Mod 只能覆盖/新增同名键，需 Modder 自行复制整份 JSON 或新增独立 tag 文件**（`PrototypeMap.cs:145-175`）。C# 脚本则被编译进动态程序集、按方法名扁平注册（`CSharpFunctions.cs:190-204`），重名会覆盖（Dictionary.Add 实际会抛异常——`CreateDelegates` 用 `methods.Add(method.Name, method)`，若两个 C# 脚本有同名静态方法将抛 `ArgumentException` 被外层 catch 吞掉，导致后加载脚本失败[推断]）。
- **依赖注入**：无 DI；`WorldController` 手动 `new` 所有 SpriteController 与输入控制器并互相传 `World`；`SettingsKeyHolder` 通过静态属性按需读写 `Settings`。单元测试只能靠 `new ModsManager(Type)` 等构造器绕开场景（`ModsManager.cs:36-39`，`Editor/UnitTests/ModsTester.cs`）。

## 8. 性能优化、并发与 GPU

- **并发/多线程**：几乎没有。唯一后台线程是存档序列化（`WorldController.SaveWorld`，`WorldController.cs:230-270`），它不参与模拟；`LocalizationDownloader` 用协程 + WWW 做网络下载（`LocalizationDownloader.cs:62-104`）。不存在任务并行、Job System、Burst、SIMD、GPU 计算或 Compute Shader（`Assets/Resources/Shaders` 为渲染用着色器，不是模拟）。
- **时间分摊手段（真实存在）**：
  1. **慢更新轮转**：`TimeManager.slowUpdatablesLists[10]` + `accumulatedTime[10]` 环，`RegisterSlowUpdate` 放入最短桶，`ProcessUpdatables` 每帧只更新一个桶并把累计 delta 传给它们（`TimeManager.cs:32-37, 223-250, 306-312`）。这把“所有带组件的家具 + 所有 stockpile 的 OnUpdate”摊到 10 帧。
  2. **网络 1 秒节流**：`PowerNetwork.Update/FluidNetwork.Update` 每 `secondsToTick=1.0f` 游戏秒才 `Tick()`，尽管它们挂在 0.2 秒的 `FixedFrequencyUnpaused` 上（`PowerNetwork.cs:18-19, 173-183`；`FluidNetwork.cs:18-19, 156-166`）。
  3. **温度图延迟重建 + 边界缓存**：`TemperatureDiffusion` 在 `FloodFillEnded`/`Resize` 后用 `TimeManager.RunNextFrame(RebuildMap)` 把 O(边界格×10) 的重建推到下一帧；`Room.GetBoundaryTiles()` 惰性缓存（`Room.cs:247-269`；`TemperatureDiffusion.cs:82-107`）。**但 `UpdateTemperature` 中的重建条件 `RoomManager.Count != diffusion.Length` 几乎恒真**（数组 `Length=R²`），实际效果是每 0.2 秒都重建（见 §12 缺陷清单），该节流设计并未真正生效。
  4. **寻路图局部重建与惰性构建**：`Path_TileGraph` 仅在首次访问 `World.TileGraph` 时建，`RegenerateGraphAtTile` 只重算变动格和其邻格的边（`Path_TileGraph.cs:57-69`；`World.cs:596-611, 625-639`）；房间图在 `Adding/Removing` 时置空待惰性重建（`World.cs:487-488`）。
  5. **覆盖层烘焙节流**：`OverlayMap.updateInterval = 5f` 秒重绘 100×100 纹理一次（`OverlayMap.cs:34, 371-387`），并使用 `overlayColorMapLookup` 字典缓存“颜色索引→Color”，避免每格 `GetPixel`（`:64, 466-497`）。
  6. **A* 早停**：`Path_AStar` 的 `maxPathTime`（启发值超限即返回；扩展时 `f_score>maxPathTime` 不入开集，`Path_AStar.cs:64-69, 118-122`）使 `JobManager.GetJob` 用当前最优路径时间剪枝其他候选。
- **对象池**：`Utilities/SimplePool.cs`（211 行）存在，但搜索未见被模拟/渲染主要路径使用（仅定义与自测）[归纳]；SpriteController 每格新建 GameObject 与 SpriteRenderer（如 `FurnitureSpriteController.OnCreated`，`:123-180`），没有按格复用/批处理渲染。
- **脏标记/增量更新**：`Tile.ForceTileUpdate`、`Inventory.StackSizeChanged`、`Furniture.Changed/IsOperatingChanged`、`FurnitureSpriteController` 订阅 `Furniture.Changed` 只重设该家具贴图与子对象（`FurnitureSpriteController.cs:38-44` 及 `OnChanged`）；`Utility.Changed` 只在同型邻接设施变化时触发（`Utility.cs:243-253`）。`Tile.WalkCount` 每次走格都 `ReportTileChanged` 触发 `TileChanged` → `TileSpriteController.OnChanged` 刷新整格贴图与对象（`Tile.cs:550-554, 752-761`）——这是可避免的频繁刷新[归纳]。
- **性能陷阱清单**：
  - `TemperatureDiffusion.UpdateTemperature` 的比较条件 `world.RoomManager.Count != diffusion.Length` 几乎恒真 → 每 0.2 秒 `RebuildMap()` 全量重建 O(边界×10)（`TemperatureDiffusion.cs:156-159`）。
  - `Room.ID` 每次 `rooms.IndexOf(this)` O(R)，`diffusion` 矩阵每次访问房间都要调 ID；`RoomManager.GetRoomID` 被 `ActualFloodFill` 内循环等反复调用（`Room.cs:34-40`，`RoomManager.cs:127-130`）。
  - `Tile.GetNeighbours` 每次 `new Tile[10]` + LINQ `Where`（`Tile.cs:357-389`）；`World.DetermineVisibility` 用 `roomsToVisit.Contains` 线性判重（`World.cs:663`）。
  - `JobManager.GetJob` 对每候选任务 1–2 次 A*（`JobManager.cs:99-139`）；任务多时 O(J·A*)。
  - `Scheduler.Update` 每帧 `ClearFinishedEvents` 是 `List.RemoveAll` O(n) 且每帧遍历（`Scheduler.cs:176-183`，TODO 自认）。
  - `FurnitureSpriteController.GetSpriteForFurniture` 每次变化重算 8 邻贴图后缀字符串拼接（`:75-109`）。
  - `Parameter.ToFloat()` 每次 `float.TryParse` 字符串（`Parameter.cs:112-117`）——组件日志/UI 中频繁调用。
  - `PerformanceHUDManager.Instance_EveryFrame` 每帧对每个 HUD 元素调 `Update()` + `UpdateLUA()`（`PerformanceHUDManager.cs:193-207`），可能触发 Lua 调用。
  - `OverlayMap.Update` 每帧鼠标位置都 `valueAt(...)` 调一次 Lua（`OverlayMap.cs:389-393`）。
  - `World.ToJson` 遍历全部 `Width*Height*Depth` 瓦片只跳过 `Empty`（`World.cs:301-319`），5 万格可接受。
- **实测数字**：仓库内没有性能基准数据或 profiling 报告；`PerformanceHUD` 只是运行时显示 FPS/统计的 UI 框架（`PerformanceHUDManager.cs`，原型 `Data/Prototypes/PerformanceHUDComponentGroups.json`）。因此本节数值均为源码常量而非实测。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式与流程

- **写档**：`WorldController.SaveWorld(filePath)` 在 `Application.persistentDataPath/Saves` 下创建目录，`World.Current.ToJson()` 生成 `JObject`，起线程 `SaveWorldToHdd` 用 `JsonSerializer`（`NullValueHandling.Ignore`, `Formatting.Indented`）写文件（`WorldController.cs:40-43, 230-270`）。**`JObject` 在调用线程上构造，不在后台线程**，故只“减少一点卡顿”（注释原文）。
- **`World.ToJson()` 包含的状态**（`World.cs:350-371`）：`Seed`、`RandomState`（`JsonUtility.ToJson(UnityEngine.Random.state)` 的替代技巧）、`Width/Height/Depth`（以字符串存！`Width.ToString()`，读时 `(int)worldJson["Width"]` 依靠 Newtonsoft 把字符串转 int）、`Rooms`（`RoomManager.ToJson` 跳过外部房间，每房间只存气体名→量，`RoomManager.cs:442-456`，`Room.cs:183-192`）、`Tiles`（只存非 Empty，字段 X/Y/Z/TimesWalked/RoomID/Type，`Tile.cs:563-572`）、`Inventories`（只存在地格上的）、`Furnitures`（X/Y/Z/Type/Rotation/Parameters）、`Utilities`（X/Y/Z/Type/Parameters）、`RoomBehaviors`（Room 索引+Behavior 类型）、`Characters`（Name/X/Y/Z/Needs/Colors/Stats/Inventories）、`CameraData`、`Skybox` 名、`Wallet`、`Time`（仅 `GameTime`）、`Scheduler`（仅 `IsSaveable` 的事件：Name/Cooldown/TimeToWait/RepeatsForever/RepeatsLeft）。
- **读档**：`World.ReadJson(filename)` → `JToken.ReadFrom` → `ReadJson(JObject)`（`World.cs:373-404`）：先读 Seed 与 RandomState，`SetupWorld(w,h,d)` 建空世界与全部 Manager（并 `AddEventListeners`），然后依次 `RoomManager.FromJson → TilesFromJson → InventoryManager.FromJson → FurnitureManager.FromJson → UtilityManager.FromJson → RoomManager.BehaviorsFromJson → CharacterManager.FromJson → CameraData.FromJson → LoadSkybox → Wallet.FromJson → TimeManager.FromJson → Scheduler.FromJson`，最后 `tileGraph = new Path_TileGraph(this)`（全量重建，房间图仍惰性）。`Tile.FromJson` 直接 `SetTileType(..., false)` 不再洪水填充（`Tile.cs:574-586`）；`FurnitureManager.FromJson` 用 `PlaceFurniture(type, tile, false, rotation)` 再 `furniture.FromJson` 恢复 Parameters（`FurnitureManager.cs:205-219`）；`UtilityManager.FromJson` 先 `PlaceUtility(type, tile, true)`（跳过网格）全部放置后再逐个 `UpdateGrid`（`UtilityManager.cs:132-148`）。`CharacterManager.FromJson` 从 Colors/Stats/Needs/Inventories 恢复（`CharacterManager.cs:124-184`）。
- **未入档状态（读档后会丢/重置）**：`JobManager` 的任务队列**完全未序列化**（读档后所有进行中的搬运/建造任务丢失）；`GameEventManager`、`ShipManager`、`Character.ID` 计数；`TemperatureDiffusion` 的 `sinksAndSources` 仅靠家具重建时 `OnInstall` Lua 重新注册（然而读档路径 `FromJson → PlaceFurniture → PlaceInstance` 会触发 `OnInstall`，故 heater/rtg 能恢复；属“靠副作用恢复”的隐性契约[推断]）；`Tile.ReservedAsWorkSpotBy` 由 `Furniture.PlaceInstance` 重新 `ReserveTileAsWorkSpot` 恢复；家具 `IsOperating/Requirements` 由组件重新初始化；`Character` 的 `state/stateQueue/Path/TileOffset` 不存；`Parameter` 嵌套只存第一个子键（§6.3 缺陷）；`World.Seeds` 的 `Random.State` 恢复但 `WorldTime` 不存（`TimeManager.GameTime` 存了，所以可以重建）；`Quest` 完成状态挂在静态原型上不入档；`RoomBehavior` 的受控家具与参数不存（只存 Room+Behavior 类型，`BehaviorsToJson`，`RoomManager.cs:468-488`；读档后 `DesignateRoomBehavior(behavior.Clone())` 时 `Control` 重建受控列表并触发 `OnControl`，因此气闸门/泵的参数会恢复，但这依赖离档时 `Rot/Save` 的时序——`RoomBehaviors` 在 `Furnitures` 之后加载，顺序恰好可行[归纳]）。`Tile.CanSee` 不存（读档后全为 false，直到活动引发的 `SetCanSee`——读档后整个世界可能不可见！`Tile.FromJson` 不设 `CanSee`，`World.ReadJson` 也没有 `DetermineVisibility` 调用；FurnitureSpriteController 在 `Start` 时对已有家具 `OnCreated` 若 `CanSee==false` 用空白精灵，TileSpriteController 同样判断，这意味着**读档后画面可能全灰直到玩家操作触发**——需运行验证[推断]）。
- **版本迁移**：`World.GameVersion`/`GameController.GameVersion` 是占位符且未参与存档；无迁移代码、无版本号字段、无 schema 校验。`LocalizationDownloader` 倒是用 `GameController.GameVersion` 作为 GitHub 分支名，占位字符串会让 URL 失效（`LocalizationDownloader.cs:50-52`）——要么该功能实际上依赖旧版字符串被覆盖，要么已坏[推断]。
- **自动存档**：`AutosaveManager`（默认间隔 10 分钟、最多 5 份，`SettingsKeyHolder` 默认值；`SettingsTemplate.json` 同），命名 `Autosave<n>.sav`，按 LastWriteTime 取最旧覆盖（`AutosaveManager.cs:90-124`）；`SetAutosaveInterval(0)` 取消，变化时 `SetCooldown`（`ScheduledEvent.SetCooldown` 用已过时间折算新等待，`:261-271`）。
- **确定性/回放**：有 `Seed` + `UnityEngine.Random.state` 存档，但模拟使用 `System.Random`/`UnityEngine.Random` 混用（`HeadlineGenerator` 用 `new System.Random()`、`TraderShipController` 用 `Random`、`WorldGenerator` 用 `UnityEngine.Random`），且 `TimeManager.Update` 以可变帧 `time` 驱动、不固定步长、`Random.Range` 在 `Character.LoadStats` 等初始化路径被调用，故**不构成确定性模拟或回放**。存档读回后 `Random.state` 只对使用 `UnityEngine.Random` 的后续调用有效。

### 9.2 数据驱动：原型加载流水线

- **`ModsManager.SetUp(Type)`**（`ModsManager.cs:129-145`）：`mods = GetModsFiles()`（`StreamingAssets/Data/Mods/` 下所有子目录）→ `LoadSharedFiles()`（DevConsole/SettingsMenu/PerformanceHUD 的 C# 与 Lua 脚本 + `ConsoleCommand/Category/ComponentGroup/JobCategory` 原型处理器）→ `LoadIntroFiles()` 或 `LoadMainSceneFiles()`（主场景加载 9 个 Lua 域 + 2 个 C# 域 + 15 个 `SetupPrototypeHandlers` 注册 + `CharacterNames.txt` + `Images/Audio` 目录 + Lua 回调的免费脚本如 `Furniture.lua`）→ `LoadPrototypes()`。
- **原理**：`SetupPrototypeHandlers` 把 16 个 tag 名绑定到对应 `PrototypeMap.LoadJsonPrototypes` 委托（`ModsManager.cs:76-94`）；`LoadPrototypes` 读 `Data/Prototypes/*.json` 每个文件，以**文件首个属性的名字**为 tag 存入 `tagNameToProperty` 字典（**不同文件若首键相同会 `Dictionary.Add` 抛异常**；同名 tag 分文件不可行），再 `LoadPrototypesFromJTokens` 对每个 tag 调其所有 handler（`ModsManager.cs:100-116, 249-268`）。加载顺序：先 `Analytics`？无——仅 base 文件，然后每个 Mod 目录的同名文件依次追加（`LoadTextFile`，`:310-331`）。
- **原型读取约定**：每个 `IPrototypable` 的 `ReadJsonPrototype(JProperty jsonProto)` 把 `jsonProto.Name` 作为 `Type`，内部逐字段 `PrototypeReader.ReadJson(defaultValue, innerJson["Field"])` 读缺省回退（`PrototypeReader.cs:18-28`）。`PrototypeReader` 还提供 `ReadOrderActions/ReadContextMenuActions/ReadTraderPotentialInventory/ReadAnimations/ReadFurnitureAnimations`。原型是**可变单例**：`PrototypeMap` 存的是标注为“prototype”的 `T` 实例，世界内对象一律 `Clone()`（`FurnitureManager.PlaceFurniture`、`TraderPrototype.CreateTrader`、`RoomBehavior.Clone`）。但 `Quest` 状态写在原型上、`Heal` 等原型部分字段共享（`Furniture.Clone` 浅拷贝 `health`），破坏了不变性。
- **脚本加载**：`LoadFunctions(fileName, functionsName)` 根据扩展名决定 `LUA/` 或 `CSharp/` 文件夹与 `Functions.Type`，读取文本传 `FunctionsManager.Get(functionsName).LoadScript(text, functionsName, type)`（`ModsManager.cs:202-229`）；`LoadFunctionsInFile` 供 Mod 按文件路径加载（`:60-71`）。Lua 脚本为单文件单 `Script`（每个 `Functions` 域一个 `Function` 域一组 `FunctionsSets` 列表，`Functions.cs:29`）。
- **脚本执行**：`Functions.Call(name, args)` 线性遍历 `FunctionsSets` 找第一个 `HasFunction(name)` 的 `IFunctions`（Lua 用 `script.Globals[name] != null`；C# 用 `methods.ContainsKey`），调用并在 Lua 运行时异常时记日志返回 null（`Functions.cs:157-208`，`LuaFunctions.cs:128-145`）——**错误被吞掉，游戏继续跑**，调试靠 DevConsole 日志；`CallWithError` 抛出。`Functions.Call(List<string>, args)` 批量调用时对 Lua 参数只转换一次 `DynValue[]` 复用（`Functions.cs:93-126`）。C# 脚本：`CSharpFunctions.LoadScript` 用 `Mono.CSharp.Evaluator` 引用当前 AppDomain 全部程序集（跳过 `System.Core` 防 `System.Linq` 歧义），把文本与一个空结构体声明 `MonoSharp_DynamicAssembly_<name>` 一起 `Compile`，再 `Evaluate(typeof(...))` 取动态程序集，反射收集 public static 方法与构造函数按名/参数类型名键注册（`CSharpFunctions.cs:72-126, 180-204, 221-232`）。也就是说，**C# 脚本支持热编译，每次启动栈重新编译，无缓存到磁盘**（`GetCompiledAssembly` 先试已存在，实际同一 evaluator 首次为空）。
- **原型数据示例**：`Furniture.json` 1552 行 24 种家具（steel_wall/door/airlock_door/stockpile/oxygen_generator/mining_drone_station/fission_reactor/water_generator/water_tank/cloning_pod/metal_smelter/heater/power_cell_press/small_landing_pad/oxygen_compressor/solar_panel/air_pump/vent/simple_bed/accumulator/mine/berth/rtg/astro_wall）；`Inventory.json` 8 种物品；`Tiles.json` 3 种；`Need.json` 2 种；`Jobs.json` 5 种职业类别（JSON 带尾逗号与大小写混用——`Jobs.json` 中 `"need":{"localizationName":...}` 小写键 `localizationName`，依赖 Newtonsoft 大小写不敏感匹配，`hidden` 有，`LocalizationName` 由 `(string)innerJson["LocalizationName"]` 读取大小写不敏感[推断]）；`Trader.json` 2 个交易者原型；`Ships.json` 1 个舰船原型；`Overlay.json` 8 个覆盖层；`SettingsTemplate.json` 334 行定义设置分类/标题/项（Name/Key/DefaultValue/ClassName/Parameters/Tooltip）；`ConsoleCommands.json` 282 行命令原型；`Quest.json` 4 条；`Stats.json` 6 维；`RoomBehavior.json` 1 个 airlock；`Currency.json` 2 种货币；`GameEvents.json` 1 个事件；`ScheduledEvents.json` 零散 1 个 Lua 事件。

### 9.3 Mod 机制的真实边界

- `Mods` 目录约定见 `Assets/StreamingAssets/Data/Mods/README.md`（“Add Furniture.xml, Furniture.lua, and Images folder”——**文档还停留在 XML 时代**，现行原型只认 `.json`）。`ModsManager.GetModsFiles()` 返回 `streamingAssetsPath/Data/Mods` 下所有子目录；无启用/禁用列表、无 `mod.json` 元数据、无依赖排序；`SetUp` 时按文件系统顺序遍历（未排序）[归纳]。
- 原型覆盖：同 tag 同名键的 JSON 文件在 Mod 目录中会被 `LoadTextFile` 再次读取并 `Set` 覆盖（`PrototypeMap.Set` 无警告；`Add` 才会警告覆盖），但**Mod 不能合并只改一个字段——必须提供完整 JSON 文件**（`LoadJsonPrototypes` 逐子键 `ReadJsonPrototype` 新建对象，未提及的字段落回类默认值，`Furniture()` 构造器默认值如 `Height=1/MovementCost=0`——因此漏写 `MovementCost` 的家具会变成不可通行[归纳]）。
- 资源覆盖：`LoadDirectoryAssets(name, loader)` 先加载基础 Images/Audio 再加载每个 Mod 目录的；`SpriteManager.LoadSpriteFiles`/`AudioManager.LoadAudioFiles` 的具体行为未深读，但 `LoadDirectoryAssets` 的调用模式表明同名资产后加载者可能覆盖或并存[推断]。
- 语言/本地化：`LocalizationTable` 从 `StreamingAssets/Localization/*.lang` 加载键值（`en_US.lang` 现有千余键），`LocalizationDownloader` 可在线拉取 zip（依赖 `GameController.GameVersion` 作分支名，占位版本导致可疑）；`TextLocalizer` 组件把文本与本地化事件绑定。
- API 稳定性：无版本化/兼容承诺；`LocalizationTable.UnregisterDelegates()` 在场景切换时清理（`SceneController.cs:105-113`），其他静态状态（`PrototypeManager`、`FunctionsManager`、`Scheduler`）跨场景保留或重建方式不统一（`WorldController.Destroy` 清 TimeManager/Keyboard/Scheduler 单例，`WorldController.cs:205-211`；但 `WorldController.OnEnable` 再次调用 `FunctionsManager.Initialize/PrototypeManager.Initialize`，其 `isInitialized` 守卫使第二次调用直接返回，**原型字典不会重建**——场景往返后原型仍是上一局的）。

## 10. 表现层与交互/网络

- **渲染架构**：模型完全不依赖 GameObject；每类实体有独立 `XxxSpriteController`（`Controllers/Sprites/*`）继承 `BaseSpriteController<T>`（`BaseSpriteController.cs`，37 行：`objectGameObjectMap: Dictionary<T, GameObject>`，`objectParent` 统一挂载）。它们在 `WorldController.Start` 手动创建并接收 `World`（`WorldController.cs:123-131`），订阅 Manager 事件：
  - `TileSpriteController`：订阅 `world.OnTileChanged/OnTileTypeChanged`；每个 Tile 一个 GameObject + SpriteRenderer；`tile.CanSee == false` 时显示空白/遮罩（`TileSpriteController.cs:27-28, 98-126`）。
  - `FurnitureSpriteController`：订阅 `FurnitureManager.Created`（以及逐个 `furniture.Changed/Removed/IsOperatingChanged`）；为每个家具 GameObject 创建子对象 `FurnitureChildObjects`（Overlay 贴图、状态图标、动画 SpriteRenderer 等；`statusIndicatorOffsets` 按 `Requirements` 位标志给电力/流体/气体/生产图标定位，`FurnitureSpriteController.cs:22-34, 123-180`）。贴图名由 `GetSpriteForFurniture`：若 `furniture.GetSpriteName` 无显式名且有 `LinksToNeighbours`，按 N/E/S/W + 四角拼接后缀（如 `Wall_NESWneseswnw`，`:75-109`）。`HasTypeTag("Door")` 时硬编码检查南北墙决定 `VerticalDoor`（`:130-143`，FIXME）。
  - `CharacterSpriteController`：监听 `CharacterManager.Created` 与 `character.OnCharacterChanged`，用 `Character.X/Y/Z`（瓦片坐标+TileOffset 插值）移动；区分身体/制服/皮肤色。
  - `JobSpriteController`：监听 `jobManager.JobCreated` 与每个 Job 的 Completed/Stopped，为任务显示图标/进度条（`JobSpriteController.cs:26-57, 153-165`）。
  - `InventorySpriteController`：显示料堆图标与数量文本；`UtilitySpriteController` 显示电缆/管道（自动拼接邻居）；`ShipSpriteController` 显示舰船。
- **渲染排序**：`sortingOrder = RoundToInt(position.y * -1)`（`FurnitureSpriteController.cs:164`）以 y 排序模拟 2.5D；Z 层用 `CameraController.CurrentLayer` 切换。`Furniture` 的 `Rotation` 在 `ImageUtils.SpritePivotOffset` 中修正轴心。
- **UI 结构**：`MenuLeft`（ConstructionMenu/OrderMenu）、`MenuTop`（CurrencyDisplay）、`MenuRight`（SelectionInfoTextField）、`DialogBoxManager`（动态对话框：NewGame/Save/Load/PromptOrInfo/Trade/Quest/JobList/Options/Mod）、`SettingsMenu`（原型驱动的设置面板，项类型由 `ClassName` 映射到 `SettingsMenuItem` 子类：InputField/Slider/Toggle/ComboBox，`SettingsTemplate.json` + `SettingsMenuFunctions.cs` 1194 行 + `SettingsMenuCommands.lua`）、`DevConsole`（1030 行，命令注册、历史、补全、宏录制、参数解析器表 `Parsers`，`DevConsole.cs:36, 50-128, 990-1012`）、`PerformanceHUD`（FPS/统计面板，`PerformanceHUDManager.cs` + 原型分组）、`ContextMenu`、`OverlayMap`（覆盖层：`OverlayDescriptor` 原型给出 Lua 函数名 + 颜色映射；`SetOverlay` 把 `valueAt(x,y,z)` 包装为 Lua 调用；`GenerateTexture` 逐格填 100×100 `Texture2D`；`Overlay.lua` 已有氧气/房间/电力/温度/热扩散等函数）、`GameMenu`、`Mouse/MouseCursor`（鼠标模式：`MouseMode` 枚举，`MouseController.RegisterModeHandler` 注册 BUILD/INVENTORY 处理器）、`Animation` 小工具、`TimeScaleUpdater/DateTimeUpdater/CurrencyDisplay`。
- **输入**：`MouseController`（851 行）根据当前 `MouseMode` 把点击/拖拽/悬停转给 `IMouseHandler`（`BuildModeController` 与 `SpawnInventoryController`）；`KeyboardManager` 注册命名输入动作（Pause/DevMode/SetSpeed1-3/Increase/DecreaseSpeed/RotateFurnitureLeft-Right 等，`GameController.cs:61`，`TimeManager.cs:56-60`，`BuildModeController.cs:39-40`）；`CameraController` 处理平移缩放并暴露 `CurrentLayer`（Z 层切换）。
- **音频**：`SoundController`（334 行）与 `AudioManager`（183 行）+ FMOD 插件；`SoundClip` 数据；`StreamingAssets/Audio` 通过 `AudioManager.LoadAudioFiles` 加载。
- **调试工具**：DevConsole 有 `Logger`/`Log` 管道（`UnityDebugger.Debugger` 自定义频道），`DebuggerChannelControl.cs` 在编辑器侧控制频道开关；`ConsoleCommands.json` 有 `RunLuaStr`/`RunLuaFile`/`CameraPos` 等命令。
- **网络/多人**：**完全不适用**——单机单场景；`CameraData` 仅存相机位置；无同步、无预测回滚、无确定性锁步。`TradeShips` 的 `TraderShipController` 是表现层 MonoBehaviour（带 `Update` 沿航点移动），不参与模拟一致性。
- **对话流（典型 UI→模型→表现闭环，随 §15 第 (1)(4) 题完整列出）**：主菜单 `MainMenuController.Awake` → `ModsManager.SetUp` → `DialogBoxNewGame.OkayWasClicked` → `SceneController.LoadNewWorld` → 新场景 `WorldController.OnEnable` → `CreateEmptyWorld` → `World` 构造 → `WorldGenerator.Generate → ReadWorldData → ReadJson(StartArea) → ResizeWorld → GrowAsteroid` → `WorldController.Start` 创建 SpriteController 与输入控制器 → `GameController.Update` 每帧驱动 `TimeManager.Update`。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（强烈建议采用）

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| M1 | **网格+房间两层环境抽象（气体/温度按房间聚合，不逐格 CFD）** | 用极低成本获得“封闭空间才有大气/温度”的策略深度；房间数远小于格数，O(R²) 可承受 | `RoomManager.DoRoomFloodFill` 在封/拆墙/地板变化时 BFS 重建房间；每房间一组 `gas: Dictionary<string,float>` + `totalGas` + `thermalEnergy`；进入/离开房间时把气体按格数比例迁移（`AtmosphereUtils.MovePercentageOfAtmosphere` / `EqualizeRooms`） | `RoomManager.cs:213-423, 490-590`；`Room.cs:17-63`；`AtmosphereComponent.cs:19-297`；`AtmosphereUtils.cs:16-45` | 中：需要为“房间”维护连通性事件与持久化；逐格元素模拟（沙盒流体）与此不同，可混合（局部瓦片用于元素粒子，房间用于大气） |
| M2 | **数据组件化：BuildableComponent + JSON + 参数条件 + 动作类型** | 不写 `class Furnace : Furniture` 之类子类爆炸；新建筑=新 JSON 条目 + 复用组件；Lua 可读参数 | 原型 JSON 的 `Components` 以名字为键（`PowerConnection/FluidConnection/GasConnection/Workshop/Visuals`），用 `[BuildableComponentName]` 反射发现或显式注册表，`FromJson` 用 `JsonConvert` 反序列化到组件；组件不存状态，读写 `furniture.Parameters[name]`；生命周期钩子 `InitializePrototype/Initialize/CanFunction/FixedFrequencyUpdate/EveryFrameUpdate/GetContextMenu/GetDescription/Clone`；`RunConditions` 用 `{"param":"IsTrue"}` 条件表 | `BuildableComponent.cs:21-206, 306-327, 393-437`；`PowerConnection.cs:207-291`；`Workshop.cs:175-285`；`Visuals.cs:62-121` | 中：参数全字符串弱类型有代价（见 §12，应改强类型或 `Parameter` 带类型），建议保留“参数条件表”而丢掉“字符串参数容器” |
| M3 | **OrderAction（订单→Job 工厂）+ 统一 Job 模型（RequestedItems 区间 + DeliveredItems + 事件）** | 家具的建造/拆除/卸载/挖掘共用一种“带材料搬运的任务”结构；Lua 可自定义新任务而不用改 C# | `OrderAction` 抽象基类（`Build/Deconstruct/ChangeTileType/Uninstall/Mine`），JSON 配置 JobTime/Inventory(材料表)/JobCategory/JobPriority/JobTimeFunction；`CreateJob(tile,type)`；`Job` 有 `RequestedItems`(min,max) 与 `DeliveredItems`、`OnJobCompleted/OnJobStopped/OnJobWorked`、`adjacent/acceptsAny/canTakeFromStockpile/jobRepeats/IsNeed/Critical` | `OrderAction.cs:19-133`；`Build.cs:16-61`；`Job.cs:23-376`；`RequestedItem.cs:16-82` | 中：需要修掉 `Job` 拷贝构造的 `jobCompletedLua` 复制错误、`PendingBuildJobs` 手动维护的坑（见 §12）；支持多格家具工作点偏移需 `BuildableJobs` |
| M4 | **快/慢更新轮转调度 + 事件驱动时间管理器（6 档倍速、暂停/模态分离、下一帧队列）** | 轻重系统分离，避免每帧全量；轮转分帧把慢系统峰值摊到 10 帧；`RunNextFrame` 解决事件回调中重建数据结构的重入问题 | `TimeManager` 暴露 `EveryFrame/EveryFrameNotModal/EveryFrameUnpaused/FixedFrequency/FixedFrequencyUnpaused` 事件 + `RegisterFastUpdate/RegisterSlowUpdate(IUpdatable)`；慢桶按最短桶入列、环形累计时间；`GameTime`/`WorldTime` 分离（世界历用换算倍率） | `TimeManager.cs:17-358`；`TimeManager.cs:223-250, 306-312`；`WorldTime.cs:16-77` | 低：纯 C#，可直接移植；注意固定频率累加器的“欠账”处理（本仓库每步重置而非多补，需自研按需改进） |
| M5 | **分层寻路：瓦片 A* + 房间图粗路径 + 库存/目标房间搜索** | 小人跨房间找物/找任务时，先在房间图上找目标房间与出口再走单格 A*，把大图搜索切成“小图+局部路径”；`maxPathTime` 早停可让任务挑选做最优性剪枝 | `Path_AStar`（二叉堆+duplicate-key）+ `RoomPath_AStar`（房间图：内部房间以 `IsExit` 门建边 cost=1，外部房间边 cost=10）；`FindPathToInventory` 先用 `RoomGoalInventoryEvaluator` 找房间，出口选最近库存，再 `FindPathToTile`；`FindMinPathTime` 用 `maxPathTime` 剪枝 | `Pathfinder.cs:43-144, 198-246, 357-391`；`Path_AStar.cs:29-136`；`RoomPath_AStar.cs:31-129`；`Path_TileGraph.cs:57-101`；`Path_RoomGraph.cs:55-110` | 中：房间图需在房间增删时维护（本仓库直接全量重建，可改增量）；若世界有大量实体建议加路径缓存与分层/线流场 |
| M6 | **JSON 原型 + 命名空间脚本函数 + EventActions 字符串回调表** | 数据与行为分离，Mod 化/热改成本最低；EventActions 让 JSON 只写函数名；`Functions` 域隔离不同对象类型的脚本命名 | `PrototypeMap<T>` 按 `Type` 字典；`IPrototypable.ReadJsonPrototype(JProperty)`；`ModsManager` 按“基础 StreamingAssets + Mod 目录同名文件”顺序加载；`FunctionsManager` 13 域；`EventActions.Trigger(name, params)` 根据首参类型名路由域 | `PrototypeMap.cs:18-175`；`PrototypeManager.cs:17-165`；`ModsManager.cs:129-268, 303-358`；`FunctionsManager.cs:148-172`；`Models/Events/EventAction.cs:19-129`；`Functions.cs:63-126` | 中：建议用显式 `ScriptDomain` 参数替代“首参类型路由”；字符串函数名在编译期无校验，需加载时校验或代码生成 |
| M7 | **电网/公用设施“连接集合 + 定期 Tick 求解 + 储能/可变效率/按需生产”** | 简单可读的电力模拟；按需启停发电 + 储能充放 + 可变输入效率可产生“电力不足导致产氧变慢”的因果链 | `Utility` 放置/拆除时递归 `UpdateGrid` 合并 `UtilityGrid`；`IPluggable` 提供 `IsProducer/IsConsumer/IsStorage/IsEmpty/IsFull/InputRate/OutputRate/StorageCapacity/OutputCanVary/InputCanVary/AllRequirementsFulfilled/OutputIsNeeded`；`UtilityGrid.Tick`：统计稳定产/需 → 盈余开/关按需发电 → 充/放储能 → 计算可变效率 → `IsOperating` | `UtilityGrid.cs:162-340`；`PowerNetwork.cs:41-71, 146-201`；`PowerConnection.cs:44-291`；`Utility.cs:551-613` | 低-中：复制逻辑后修正几处缺陷（库存优先级、空网/流体通用网络、拆除未同步） |
| M8 | **可视化覆盖层（Overlay）框架** | 用“每格标量 0-255 + 颜色映射 + 脚本取样函数”把任意温度/气体/电力/网络状态画成热图，调参/调试/玩家策略都受益 | `OverlayDescriptor` 原型：`LuaFunctionName + ColorMap(Jet/Random/Palette)`；`OverlayMap` 每 5 秒烘焙 `Texture2D`，`valueAt(x,y,z)` 调 Lua；`Overlay.lua` 给出氧气/房间/电力/温度/热扩散的取样函数 | `OverlayDescriptor.cs:18-69`；`OverlayMap.cs:23-136, 243-300, 466-520`；`Overlay.lua:1-73` | 低：在现代引擎可换成 shader/RT 或每帧更新的精简版本；注意 `valueAt` 每格一次 Lua 调用在 100×100 下可接受，大世界要缓存/批量 |
| M9 | **需求（Need）与状态机（State 链）的轻量 NPC AI** | 不追求行为树/GOAP 也能让 NPC 有“需求→任务→移动→交互→完成”的闭环；`NextState` 回指使状态可组合且可中断/回队 | `Character.EveryFrameUpdate`：全局状态（NeedState）→ 取 Job → 当前 State.Update；`JobState→HaulState→MoveState/DumpState` 链；`State.Enter/Update/Exit/Interrupt/Finished`；`Need` 0–100 增长与阈值事件（50/75/90/100）用 Lua `OnUpdate` 覆盖默认衰减 | `State.cs:13-84`；`JobState.cs:34-153`；`HaulState.cs:37-144`；`MoveState.cs:35-164`；`Character.cs:323-361`；`Need.cs:101-144`；`Need.lua:8-14` | 中：本仓库 `NeedState` 未接线（§4.2），自研时必须补全且要加需求紧急度比较；`JobManager.GetJob` 每任务 A* 需改为候选评分/空间索引 |
| M10 | **带时效的库存预留（Claim）+ 类型索引 + 事件唤醒任务** | 防止多个 NPC 抢同一堆料；任务因“缺料/不可达”挂起后靠 `InventoryCreated`/`RoomManager.Removed`/`TileChanged` 事件自动唤醒，无需轮询重试 | `Inventory.AvailableInventory` 扣除 `ClaimDuration=120` 秒内未过期预留；`InventoryManager` 维护 `Inventories: Dictionary<type, List<Inventory>>`、`inventoryTypeCreated` 回调表；`Job.SuspendWaitingForInventory/SuspendCantReach` 注册回调、`ClearCharCantReach` 反注册 | `Inventory.cs:24-27, 110-160`；`InventoryManager.cs:25-67, 366-414`；`Job.cs:378-416, 649-737` | 低：时效清理可加定时器；注意本仓库 `ClearCharCantReach` 用匿名 lambda 订阅无法被 `-=` 正确移除（每次 `SuspendCantReach` 都新建 lambda，内存泄漏与重复回调，`Job.cs:378-383, 649-659`）[归纳] |

### Should（推荐）

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| S1 | **“起始模板存档”作为世界生成起点 + 随机小行星补充** | 用一份 `.sav` 表达“预设基地/教程关卡/起始房间”，再叠加程序生成资源（asteroid），让初期内容设计与程序生成分工 | `WorldGenerator.ReadWorldData` 读生成器 JSON（含 `StartArea.file`、`Asteroid` 参数、`Wallet`），先 `ReadJson(StartArea)` 再 `ResizeWorld` 再 `GrowAsteroid` | `WorldGenerator.cs:46-70, 201-255`；`WorldGen/default.json`；`WorldGen/DefaultStartArea.sav` | 低：模板存档与正式存档同格式即可；注意修 `GeneratePoints` 的 `i`/`k` 笔误 |
| S2 | **按角色类别优先级 + 任务优先级 + 路径代价的三层选活** | 比“全局单一优先级队列”更贴近 RimWorld 式工作偏好；易在 UI 暴露 | `JobCategory` 原型（`Jobs.json` 5 类）、`Character.Priorities`、`Job.JobPriority`（数值小优先）；`GetJob` 两遍扫：先最高优先级过滤再按 A* 时间取最近 | `JobManager.cs:76-155`；`Character.cs:106-107, 482-504` | 低：先把类别优先级向量调好；性能上应改成按类别维护候选或空间索引 |
| S3 | **工作点/输入点/输出点偏移（BuildableJobs）+ 占位保护** | 大件家具（3×2 采矿站、2×2 反应堆）需要“角色站在哪干活、原料放哪、产物出哪”的语义，并防止别人在这个格造东西 | `BuildableJobs.WorkSpotOffset/InputSpotOffset/OutputSpotOffset` + `WorkSpotTile/InputSpotTile/OutputSpotTile`；`World.ReserveTileAsWorkSpot` 在 `Tile.ReservedAsWorkSpotBy` 登记，`IsValidPosition` 拒绝建在该格；`WorkSpotIsInternal` 支持室内工位 | `BuildableJobs.cs:54-98, 118-128, 151-154`；`World.cs:257-294`；`Furniture.cs:1300-1304` | 低 |
| S4 | **Scheduler（可序列化定时事件）+ 下一帧队列** | 自动存档、头条、商船来访、周期事件、Mod 定时脚本都靠它；`eventsToAddNextTick` 防遍历修改 | `ScheduledEvent(name, Action<ScheduledEvent>, cooldown, repeatsForever, repeats)` 或 Lua 原型；`TimeToWait` 支持一帧多次触发；`ToJson/FromJson` 恢复未完成事件；`IsSaveable` 可排除临时事件 | `Scheduler.cs:22-280`；`ScheduledEvent.cs:37-296`；`AutosaveManager.cs:30-144`；`HeadlineGenerator.cs:80-87`；`TradeController.cs:33-38` | 低：到期事件堆（min-heap）替代每帧全遍历更好 |
| S5 | **贸易/商船与钱包（可模板化产物）** | 给经济一个轻量入口：贸易者原型带库存类别/稀有度/价格边际/货币余额，按概率生成货单；极简 | `TraderPrototype`：`PotentialNames/MinCurrencyBalance/MaxCurrencyBalance/CurrencyName/Min/MaxSaleMarginMultiplier/PotentialStock(Rarity, MinQuantity, MaxQuantity, Type 或 Category)/Animations`；`CreateTrader` 按 `Rarity` 概率生成库存；`Trade/TradeItem` 计算价格与余额；结算后 `PlaceInventoryAround`/`RemoveInventoryOfType` | `TraderPrototype.cs:16-127`；`TradeController.cs:29-149`；`Wallet.cs:14-88`；`Trader.json`；`Trade/*` | 低-中：本仓库 bug 多（Range 上限、库存扣减条件反），自研重写更划算 |
| S6 | **DevConsole + 反射命令/解析器 + 设置模板驱动 UI** | 开发期效率倍增：新调试命令一个 `[Command]` 方法；参数类型由 `[Parser]` 适配（含 `'center'`/`'mousePos'` 常量替换与 `[x,y,z]` 列表语法）；设置面板由 JSON 声明、默认值和 UI 控件类全声明化 | `DevConsole.cs:990-1012`（反射扫 `[Command]/[Parser]`）；`CommandBase.ParseArguments/RegexToStandardPattern`；`ConsoleCommands.json` 命令原型；`SettingsTemplate.json` + `Settings.cs:180-199` 从 `PrototypeManager.SettingsCategories` 派生默认值 + `SettingsKeyHolder` 强类型属性 | `DevConsole.cs:31-128, 990-1012`；`CommandBase.cs:21-217`；`Settings.cs:28-199`；`SettingsTemplate.json` | 低-中：Unity 专属 UI 需换；`CommandBase.RegexToStandardPattern` 中 `Regex.Replace(arguments, ...)` 在 `arguments==null` 时抛异常（应为 `mutableArgs`），注意修 |
| S7 | **Lua + 运行时可编译 C# 双脚本后端（IFunctions）** | 热更新/Mod 友好：Lua 适合数据胶水与事件，C# 脚本适合需要性能/强类型的逻辑；本仓库示范了 Mono.CSharp 运行时编译 | `IFunctions` 接口；`LuaFunctions`（MoonSharp，`UserData.RegisterAssembly()` + `RegisterGlobal` 关键类型）；`CSharpFunctions`（`Mono.CSharp.Evaluator` 编译拼接 `MonoSharp_DynamicAssembly_<name>` 结构体） | `IFunctions.cs`；`LuaFunctions.cs:15-155`；`CSharpFunctions.cs:17-319`；`Functions.cs:14-208` | 高（安全/性能/维护）：为 WorldBox-like 建议只保留一种嵌入式脚本（Lua/Wren/Rhai）并把 API 收窄为显式类型化绑定 |
| S8 | **“房间行为”（RoomBehavior）原型** | 让“气闸/医务室/餐厅”这类房间有了能力：由所需家具类型/标签/最小面积验证，附加 Lua 控制逻辑（`ControlledFurniture`） | `RoomBehavior`：`Requirements(家具 Type/TypeTag+Count、Size)` + `EventActions(OnControl/PumpIn/PumpOut/PumpOff…)` + `Control(room)` 收集受控家具 + Lua `CallEventAction`；`Room.DesignateRoomBehavior` 校验 | `RoomBehavior.cs:25-437`；`Room.cs:204-227`；`RoomBehavior.json`；`RoomBehavior.lua:14-71`；`Furniture.lua:46-111` | 中：本仓库 `RoomBehavior.Update` 未被调用（气闸靠门 Lua 轮询），自研时要有房间行为调度器 |
| S9 | **存档的 `Events`/`Scheduler` 与 JSON 直出（带 `RandomState`）** | 最小可行存档方案，方便调试（可读 JSON）；存 `Random.State` 为求知欲，实际确定性需固定步长与单一 RNG 流 | `World.ToJson()` 键集合（§9.1）；`JsonUtility.ToJson(UnityEngine.Random.state)`；`ReadJson` 顺序装载 + `tileGraph = new Path_TileGraph` | `World.cs:335-404`；`WorldController.cs:230-286` | 低-中：本仓库漏存 Job 队列/IDS/CanSee/参数多键；自研应改为“每系统显式 `ToJson/FromJson` + 版本号 + 迁移表” |

### Nice（可选）

| # | 机制 | 为什么 | 落地要点 | 来源锚点 |
|---|---|---|---|---|
| N1 | 代码生成/编辑器工具把资产目录变 JSON（`SpriteToJson.cs`） | 内容流水线自动化：扫描贴图命名输出元数据 | Unity Editor 脚本遍历 Sprite 目录写 JSON | `Assets/Editor/SpriteToJson.cs` |
| N2 | 性能 HUD 原型分组（`PerformanceHUD`） | 运行期可切换的 FPS/统计分组 | 原型 `ComponentGroup` + `[性能HUD]` C# 函数/ Lua 命令创建元素 | `PerformanceHUDManager.cs`；`PerformanceHUDComponentGroups.json`；`PerformanceHUDCommands.lua` |
| N3 | 头条生成器（`HeadlineGenerator`） | 用定时随机文本让世界有“广播”氛围 | 原型 `Headlines.json` + 50–100 s 随机 Scheduler 事件 | `HeadlineGenerator.cs:14-88` |
| N4 | 角色外观随机色（`ColorUtilities`）与名字库（`CharacterNames.txt`） | 低成本人格化 | 随机身体/制服/皮肤色 + 名字轮换 | `CharacterManager.cs:45-48`；`CharacterNameManager.cs` |
| N5 | 任务队列 UI（`DialogBoxJobList`）与上下文菜单“取消/优先”动作 | 玩家能直接干预任务分配 | `ISelectable`/`IContextActionProvider` + `Job.CancelJob`/`Character.PrioritizeJob` | `Tile.cs:613-644`；`Furniture.cs:1146-1212`；`Character.cs:263-271` |
| N6 | 模组对话框（`ModDialogBox.LoadFromXML`） | 允许 Mod 用 XML 描述自定义对话框控件并挂 Lua 回调 | `ModDialogBoxInformation` + `DialogControl` 序列化 | `Assets/Scripts/UI/DialogBox/Mod/ModDialogBox.cs:99-207` |

### 2 个“该做/不该照抄”的取舍对照

**取舍 A：房间粒度大气/温度 vs 逐格元胞物理**
- **该做（房间粒度）**：对“基地建造 + 门/墙封闭”玩法，房间数远少于格数，气体与温度用 `Dictionary<string,float>` + 总热能可近似表达压差、平衡、加热、产氧，`AtmosphereComponent` 的 300 行代码就可支撑气闸、氧气发生器、通风口、加热器全部玩法（§3.4–3.5）。代价是气体不能在同一房间内形成分层/流动，爆炸/真空扩散等需要逐格场的玩法做不了。
- **不该照抄的部分**：本仓库的 `AtmosphereComponent.MoveGasTo` 每次遍历气体字典两次并每次 `ChangeGas` 都 `UpdateTotalGas()` 全量求和；`TemperatureDiffusion` 的重建条件 `RoomManager.Count != diffusion.Length` 恒真；`GetNeighbourGasPressure` 递归取邻格最小值；`Room.ID = IndexOf` O(n)。自研应缓存 `Room` 的稳定整数 ID（带回收池），把 `diffusion` 改为稀疏字典/邻接表，条件用 `diffusion.GetLength(0) != roomCount`，并避免在扩散内循环中反复扫全房间矩阵（只需遍历记录的非零房间对）。若要做沙盒式逐格元素（WorldBox 风格的火/水/酸），应把“房间大气”与“逐格元素”分成两层：房间层管长期气体/温度预算，逐格层管粒子/流体/反应。

**取舍 B：字符串参数树 + 运行时 C# 编译 vs 强类型数据 + 单一脚本**
- **该做（数据驱动 + 脚本）**：`BuildableComponent` 的“参数条件表 + JSON 组件组合”让 `oxygen_generator`/`fission_reactor`/`heater` 等全部只靠原型数据组合出来，新增建筑不改 C#（§7）；`EventActions` 的字符串回调表让 Mod 可以只覆盖 Lua 而不动二进制。对 WorldBox-like 的“上帝能力/新物种/新建筑”扩展，这套数据驱动是低摩擦的关键。
- **不该照抄的部分**：(1) `Parameter` 全字符串弱类型 + `ToFloat()` 每次 `TryParse` + 缺键自动插入 + `ToJson()` 只写首个子键（`Parameter.cs:77-95, 195-208`）——数据一致性错误直接导致读档丢失家具参数，自研必须用强类型（或 `Dictionary<string,object>` 带类型标签）并写单元测试验证往返。(2) 运行期 `Mono.CSharp` 编译 C# 脚本（`CSharpFunctions.cs:72-126`）——耗时、依赖 Unity 自带旧编译器、任意代码执行（Mod 不安全）、无法 AOT（移动端 IL2CPP 不可用）。自研若只面向桌游沙盒，可保留 Lua 单一后端，并用显式类型化 API 取代“按参数类型名反射 `methods.Add`”。(3) “首参类型名决定脚本域”的隐式 `EventActions.Trigger` 路由（`Models/Events/EventAction.cs:103-110`）在传错参数类型时静默失败返回 null；应改为显式传域参数。

## 12. 避坑、失败教训与未竟之处

### 12.1 可验证的功能性缺陷（逐条带证据）

1. **需求系统死循环/未接线**：`NeedState.Update` 中 `needPercent` 与 `biggestNeed` 从未赋值，所有条件恒假，角色不会产生求医/求氧 Job（`NeedState.cs:21-46`）。`Need.lua` 的 `OnUpdate_Oxygen` 虽可被 `Need.Update` 调用（`Need.cs:103-106`），但需求只涨不减、无后果。
2. **`Parameter.ToJson` 多键只输出首键**：`foreach (...) { contentsJson.Add(...); return contentsJson; }`（`Parameter.cs:195-208`）。任何多参数家具存档后参数只剩第一个，读档后组件状态（`pow_is_running`、`cur_processed_inv`、`thermal_diffusivity`…）丢失。
3. **`Job` 拷贝构造器 `jobCompletedLua = new List<string>(other.jobWorkedLua)`**（`Job.cs:156`）：`Clone()` 的任务丢失 completed 回调、重复 worked 回调（影响 `OrderAction` 或任何 Clone 后使用的任务）。
4. **`WorldGenerator.GeneratePoints` 内层循环条件 `i < finalPoints.Count`**（`WorldGenerator.cs:107`）：最远点采样失效、种子点退化为随机（详见 §3.2）。
5. **`Tile.UpdatePathfindingCost` 的 0 权重保护被后面无 else 的 `if/else` 覆盖**（`Tile.cs:715-728`）：配置 `PathfindingWeight=0` 时可能仍产生非零代价。
6. **`TemperatureDiffusion.UpdateTemperature` 的重建条件** `world.RoomManager.Count != diffusion.Length`（`TemperatureDiffusion.cs:156`）：`diffusion.Length` 是 R²，几乎总不等于 R，每 0.2 s 全量重建地图 + 分配新数组（GC 压力）。
7. **`Random.Range(0, Count - 1)` 系列越界/偏置**：`TradeController.cs:51`（`PrototypeManager.Trader[Random.Range(0, PrototypeManager.Trader.Count - 1)]`）、`TraderPrototype.cs:85`（名字）、`TradeController.cs:144`（停机坪）；`HeadlineGenerator.cs:52-62` 用 `index > Count` 应为 `>=` 且 `Count + queue.Count` 的混合索引映射有 off-by-one（当 `index == Count` 时取原型 `[Count]` 越界）。
8. **`InventoryManager.RemoveInventoryOfType` 的 `onlyFromStockpiles` 条件写反**（`InventoryManager.cs:260-271`）：`furniture.Type != "Stockpile" || furniture.HasTypeTag("Stockpile")` 时 `continue` → 跳过所有带 Stockpile 标签的堆，反而扣非存储格的库存；交易卖货时就会从基地别处乱扣。
9. **`RoomBehavior.Update` 从未被调用**（仅定义，`RoomBehavior.cs:178-185`）；房间行为目前只有“门/泵 Lua 被动触发”路径。
10. **`Furniture.HasComponents` 返回 `components != null || components.Count != 0`**（应为 `&&`，`Furniture.cs:385-391`）——永远为 true；`HasComponents` 搜索未见调用者，属潜在 bug。
11. **`Furniture.Clone` 浅拷贝 `health`**（`Furniture.cs:108`）：同原型的多个实例共享同一 `HealthSystem`（若原型定义了 `Health`）。
12. **`Job.SuspendCantReach/ClearCharCantReach` 的匿名 lambda 订阅无法退订**（`Job.cs:378-383, 649-659`）：每次挂起都新增订阅，事件持有已挂起 Job 引用，长期泄漏与重复触发。
13. **`Workshop.CanFunction` 的 HaulConditions 实参错用 `RunConditions.ParamConditions`**（`Workshop.cs:185-189`）：若 `RunConditions==null` 而 `HaulConditions!=null` → 空引用。
14. **`Utility.Deconstruct` 未从 `FluidNetwork` 移除网格**（`Utility.cs:364` 只 `PowerNetwork.RemoveGrid(Grid)`），流体网格可能泄漏。
15. **`PowerNetwork.PlugIn`/`FluidNetwork.PlugIn` 的 `First(grid => grid.CanPlugIn)`/`FirstOrDefault` 匹配策略**：`PowerNetwork.PlugIn` 当 `IsEmpty` 时新建空网格再 `First`（`PowerNetwork.cs:41-55`）；`FluidNetwork.PlugIn` 自承会造出“通用”网格（`FluidNetwork.cs:48-57`）；`FluidNetwork.IsPluggedIn` 用 `First` 而非 `FirstOrDefault`（`:88`），找不到时抛 `InvalidOperationException`（`Unplug` 对未插拔连接会崩[推断]）。
16. **`UtilityGrid.Tick` 的提前返回**（`UtilityGrid.cs:192-196`）：当 `producersStable > 0 && currentLevel.IsZero()` 时直接 `IsOperating=true; return`，skips 储能充放与 `Efficiency` 计算，也跳过可变产出关闭逻辑——精确平衡时行为与其它分支不同。
17. **`Character.EveryFrameUpdate` 的 `state == null` 分支后立即 `state.Update(deltaTime)`**：若 `SetState(new IdleState/ JobState)` 的正常情况无碍，但 `IdleState` 移动失败调 `character.SetState(null)` 后该帧 `state` 为 null → `NullReferenceException`（`IdleState.cs:46-49`，`Character.cs:332-353`）！这是会真实崩溃的路径（当空闲随机选中不可走格时）。
18. **`MoveState.Enter` 中路径剥离循环 `while (character.Path[0].Equals(character.CurrTile))`** 在路径为空时（`Path == null || Count == 0` 已在前面返回，安全）；但 `IdleState` 构造的路径 `{ CurrTile, endTile }` 让角色原地起步。`MoveState.Update` 在 `Enter` 立即 `Finished()` 后可能仍被调用导致 `nextTile` 未设——`Enter` 里 `Finished()` 调 `SetState(NextState)` 改变角色当前状态，框架不保证不再调用旧状态 Update（`Character.cs:353` 调 `state.Update` 用的是重新读取的 `state`，故是安全的[推断]）。
19. **`GameEvent.Update` 的 `conditionsMet += (int)FunctionsManager.GameEvent.Call(precondition, this, deltaTime).Number`**（`GameEvent.cs:102`）：若 precondition Lua 返回 nil（如 `Precondition_Event_NewCrewMember` 未满 30 s 时无显式 return），`DynValue.Number` 会抛异常或 0？MoonSharp 对 nil 取 `.Number` 会抛 `ScriptRuntimeException`/类型异常[推断]——游戏事件可能每帧报错。
20. **`CommandBase.RegexToStandardPattern`**：`mutableArgs = Regex.Replace(arguments, ...)` 用的是可能为 null 的 `arguments` 而非 `mutableArgs`（`CommandBase.cs:111-115`）——无参调用可能抛 `ArgumentNullException`。
21. **`OverlayMap.Update` 每帧调 `valueAt(...)`**（`OverlayMap.cs:389-393`）即使 overlay 未激活（只要 `valueAt != null` 就一直存在）；且 `Debug.Assert(v >= 0 && v < 256)` 在非编辑器构建不生效。
22. **`PerformanceHUDManager.GetColumnRootObject` 的递归/越界**（`PerformanceHUDManager.cs:122-143`）：`columnRootObjects` 计数与 `columnRootIndex` 递增逻辑在列数=0 或首次调用时可能 `ArgumentOutOfRange`（`columnRootIndex < Count` 后先 `++` 再取 `[index-1]` 尚可，但 `Count==0` 走抛异常分支——`Start` 中若 UI 未摆好列对象则崩）；`DirtyUI` 对 `groupPointer` 为 `None` 时直接返回导致 UI 不显示。
23. **保存/加载一致性问题**（§9.1）：Job 队列不保存、`Character.ID` 不恢复、`Tile.CanSee` 不恢复（读档后全地图不可见）、`Parameter` 多键丢失、`Quest` 全局状态不保存。
24. **`Furniture.json` 的 `astro_wall` 的 `OverlaySpriteName`** 依赖 `source_type` 参数，但 `WorldGenerator.ReadJsonData` 的 `Resources` 读取把 JSON 字段 `source` 写入 `Parameters["source_type"]` 且 `ore_type` 来自 `inv.Type`——而 `default.json` 的资源条目只有 `source/min/max/weightedChance`，没有 `type` 字段；`Resource.Type` 为 null，`tile.Furniture.Parameters["ore_type"].SetValue(inv.Type)` 写 null，`Furniture.lua` 的 `OreMine_OreMined` 用 `Inventory.__new(job.buildable.Parameters["ore_type"], 10)` 得到类型 null → `OreMine_OreMined` 中 `inventory.Type ~= "None"` 判断后以 null 类型放置库存可能失败[推断]——`default.json` 与 `AsteroidInfo.Resource` 字段不匹配（缺 `type`、多了 `source` 的语义重载）。这是数据与模型定义漂移的实例。
25. **`WorldController.OnEnable` 中 `PrototypeManager.Initialize()`/`FunctionsManager.Initialize()` 带 `isInitialized` 守卫** → 场景返回主菜单再进世界后原型不刷新、`ModsManager` 重新加载的 mod 原型不会覆盖旧字典（`PrototypeManager.cs:137-142`，`FunctionsManager.cs:148-153`，`WorldController.cs:90-91`）；新的 `Functions` 实例又被 `Initialize` 跳过，`ModsManager` 却向旧实例继续追加函数集——多次切场景会重复加载同一 Lua 函数集（`FunctionsSets` 不断增长，`Functions.cs:36-58`）。
26. **C# 脚本重复方法名**：`CSharpFunctions.CreateDelegates` 用 `methods.Add(method.Name, method)`，两个脚本或脚本与已有类型同名静态方法会抛异常（被外层 catch 吞掉，该脚本整体加载失败）（`CSharpFunctions.cs:190-204, 118-123`）。
27. **`LocalizationDownloader` 绑定占位版本号**（`LocalizationDownloader.cs:50-52`）：`GameController.GameVersion` 为占位字符串，GitHub URL 形如 `.../archive/S Someone_will_come_up...zip`，必然 404；`CheckIfCurrentLocalizationIsUpToDate` 要么因 `curr.ver` 文件不存在而总触发下载失败[推断]。
28. **`World` 析构器解绑事件**（`World.cs:80-84`）：若 `World.Current` 被替换（重开新世界）而旧 World 未及时 GC，旧世界的 `TickEveryFrame/TickFixedFrequency` 仍在 TimeManager 上运行（读取旧世界已销毁对象）。

### 12.2 源码内 TODO/FIXME/HACK 统计与典型条目

- 统计：`Assets/Scripts` 下 67 TODO、22 FIXME、3 HACK；`Assets/StreamingAssets/LUA` 内还有十余处 TODO/FIXME（`Furniture.lua` 中如 `-- TODO: This function doesn't need to run each update...`、`-- FIXME: Maybe a door open speed parameter?`、`-- HACK: tracking the amount to transfer with an array...` 在 `AtmosphereComponent.cs:249-251`）。
- 典型 FIXME：
  - `Tile.cs:92` `// FIXME: This seems like a terrible way to flag if a job is pending on a tile.`（`PendingBuildJobs` 手动维护，`BuildModeController.cs:245-263, 318-322` 中每格 `+job`、`job.OnJobStopped += ... Remove`，只要取消路径漏掉一次就悬挂）；`Tile.cs:135` 同感。
  - `MoveState.cs:85-89` `// FIXME: Ideally, when a wall gets spawned, we should invalidate our path immediately...`（角色走到半路遇墙只 `Finished()`，浪费路径）。
  - `RoomManager.cs:236-240, 300-303, 391-394, 407-409`、`RoomManager.cs:61` 多处 “stale data” FIXME；`RoomManager.cs` 还残留无用变量 `oldRooms`（收集了却未使用于部分分支）。
  - `FurnitureSpriteController.cs:130` `// FIXME: This hardcoding is not ideal!`（门朝向按南北墙硬编码）；`JobSpriteController.cs:137` 同类注释加 “<== Understatement”。
  - `WorldController.cs:96` `// FIXME: Do something real here. This is just to show how to register a C# event prototype for the Scheduler.`（`ping_log` 示例事件）。
  - `World.cs:24-25` `// TODO: Should this be also saved with the world data?`（`GameVersion`）；`World.cs:32-35` JobManager 注释承认“以后会被专门的 Job queue 管理类替换”。
  - `Tile.cs:110-111` `// This prevented the character from walking in empty tiles. It has been disabled... TODO: Permanent solution for handling when a character can walk in empty tiles is required`——空瓦片可走导致角色能在没有地板的地方行走，是设计妥协。
  - `Tile.cs:373` `// FIXME: This is a bit of a dirty hack`（垂直邻接用 `GetVerticalNeighbors` 防穿楼板）。
  - `Job.cs:282` `// TODO: This doesn't handle multi-tile furniture`（`Job.IsTileAtJobSite` 只取 `tile`，多格家具的 adjacent 判定只围绕基格）。
  - `CSharpFunctions.cs:55, 61`、`EventAction.cs:119`、`Room.cs:271`、`Parameter.cs:178` 一批 `// FIXME: 'Has' methods are generally a bad idea, should be 'TryGet' instead`。
  - `Scheduler.cs:63` `// FIXME: Currently does not include eventsToAddNextTick!`。
  - `AtmosphereComponent.cs:249-251` HACK（MoveGasTo 数组双循环低效）。
  - `Furniture.lua:14-17` Lua 日志 HOWTO 仍说 `ULogError` 会暂停游戏（`ModUtils.ULogError` 实现只是日志，无暂停，文档已过时）。

### 12.3 “不要照抄的部分”清单

1. **`Parameter` 字符串弱类型参数树**（见取舍 B）：
2. **`PendingBuildJobs` 手动引用计数式冲突标记**（应改用“每格建造占位表 + 任务生命周期事件统一清理”或直接在任务对象上登记并集中回收）。
3. **`NeedState` 半成品**：不要把未接线/有 TODO 的状态机当模板。
4. **`Room.ID` 基于列表索引**：不要以可变列表下标当持久标识（存档 `RoomID`、`TemperatureDiffusion` 矩阵都依赖它，插入/删除房间即错位）。自研应用稳定自增 ID + 空闲回收。
5. **`Tile.GetNeighbours` 每次新数组 + LINQ**：高频路径应返回结构体枚举/复用缓冲或缓存 4/8 邻引用。
6. **`RoomBehavior.Update` 与 `GameEventManager` 的单原型硬编码**：不要照搬把“可变实例状态”放在静态原型单例上的做法（`Quest` 也是）。
7. **`GameVersion` 占位 + 存档无版本字段**：自研从第一天起加 `saveVersion` + 迁移函数表。
8. **大量 `World.Current`/`TimeManager.Instance`/`PrototypeManager.*` 静态直连**：单项目方便但不便测试/多世界/多线程；自研用显式 `WorldContext` 或 DI。
9. **`Asset/Scripts/UI/InGameUI/SettingsMenuFunctions.cs`（1194 行）** 这种把大量 UI/逻辑/调试入口塞进一个“脚本函数文件”的写法——可读性差，建议按域拆分或由数据驱动。
10. **运行时 C# 编译脚本**（安全/移动端/性能代价）。
11. **把 `OnUpdate` Lua 放在每个 stockpile、每个机器的慢更新里反复创建任务**（`Furniture.lua:167-173` 自认浪费）——自研应事件驱动（`InventoryCreated`、`FurnitureChanged`、容量变化才重算需求）。
12. **`Character` 的 `HealthSystem` 与需求/战斗无接线**，以及**`Inventory` 的 `Locked`**、**`Tile.WalkCount`** 等半成品字段——要么补全要么删。
13. **`Assets/StreamingAssets/Data/*.xml`（18 个）与 `Data/Mods/README.md` 的 XML 指引**——是死数据/过时文档，新项目不要复制这种“两套数据格式并存”的状态。
14. **不写 `else` 的保护分支（`Tile.UpdatePathfindingCost`）与“恒真重算条件”（`TemperatureDiffusion`）**——凡是在热路径上的守卫条件都应单元测试。

## 13. 关键源码导读路径

| # | 路径:行号 | 符号/看点 |
|---|---|---|
| 1 | `Assets/Scripts/Controllers/GameController.cs:71-74` | `GameController.Update`：唯一进入模拟的 tick 入口 `TimeManager.Instance.Update(Time.deltaTime)` |
| 2 | `Assets/Scripts/Models/Time/TimeManager.cs:17-250` | `TimeManager`：`Update` 顺序、固定频率累加、慢更新 10 桶轮转、6 档 `possibleTimeScales` |
| 3 | `Assets/Scripts/Controllers/WorldController.cs:79-190, 230-286` | `OnEnable/Start/CreateEmptyWorld/CreateWorldFromSaveFile/SaveWorld`：场景装配与存档线程 |
| 4 | `Assets/Scripts/Models/Area/World.cs:51-68, 350-404, 474-590` | `World` 构造→`WorldGenerator.Generate`、`ToJson/ReadJson` 全状态清单、`SetupWorld`、`TickEveryFrame/TickFixedFrequency` |
| 5 | `Assets/Scripts/Models/Area/WorldGenerator.cs:46-70, 82-199, 201-255` | 生成管线（StartArea 存档+Resize+小行星）；`GeneratePoints` 的 `i/k` 笔误；`GrowAsteroid`/`PlaceAsteroidChunk` 资源写入 |
| 6 | `Assets/Scripts/Models/Area/RoomManager.cs:213-423, 490-590` | `DoRoomFloodFill` 三支、`ActualFloodFill` 气体比例迁移、`EqualiseGasByTile` |
| 7 | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:39-267` | 气体/热能模型：`ChangeGas`、`MoveGasTo`（比例+热能）、`CreateGas/DestroyGas` |
| 8 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:96-205` | `RebuildMap/AddDiffusions/UpdateTemperature/GenerateHeatFromFurniture` 与 `diffusion[r1.ID,r2.ID]` 单向能量传递公式 |
| 9 | `Assets/Scripts/Models/Buildable/Tile.cs:106-169, 357-389, 563-586, 710-731` | `SetTileType`→洪水填充、`GetNeighbours` 10 元数组、`ToJson/FromJson`、`UpdatePathfindingCost` 公式与缺陷 |
| 10 | `Assets/Scripts/Models/Buildable/Furniture.cs:508-563, 675-747, 821-988, 1260-1309` | `FixedFrequencyUpdate` 组件需求聚合、`ReadJsonPrototype`、`Uninstall/Deconstruct`、`IsValidPosition` |
| 11 | `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:102-151, 306-327, 393-437` | 组件反射发现与 JSON 反序列化、`ConditionsJsonConvertor` |
| 12 | `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:44-140, 245-291, 336-387` | 组件=参数代理；`CanFunction`；`Reconnect` 沿 Utility 邻接插网 |
| 13 | `Assets/Scripts/UtilityNetwork/UtilityGrid.cs:162-340` | 电网 `Tick` 求解器（产需统计→按需生产→储能→可变效率） |
| 14 | `Assets/Scripts/Models/Job/Job.cs:66-167, 324-376, 443-480, 672-737` | Job 构造/`DoWork`/`MaterialNeedsMet`/`CanJobRun`；`jobCompletedLua` 拷贝 bug |
| 15 | `Assets/Scripts/Models/Job/JobManager.cs:46-155` | `Enqueue/GetJob` 两遍扫描 + `Pathfinder.FindMinPathTime` 剪枝 |
| 16 | `Assets/Scripts/Models/Character/Character.cs:81-95, 323-361, 522-586` | 状态机字段与 `EveryFrameUpdate` 决策链；`LoadStats/UseStats` 公式 |
| 17 | `Assets/Scripts/State/JobState.cs:34-153` | JobState → Haul/Move/DoWork 状态切换与 `AbandonJob` 回队 |
| 18 | `Assets/Scripts/State/HaulState.cs:37-144` | 搬运五动作状态机 `NextAction()` 与 `Claim` |
| 19 | `Assets/Scripts/State/NeedState.cs:19-47` | 需求未接线缺陷证据（`needPercent/biggestNeed` 未赋值） |
| 20 | `Assets/Scripts/Pathfinding/Pathfinder.cs:43-144, 357-391` | A* 封装、房间图找库存、`GoalTileEvaluator(adjacent)` 三维邻接判定 |
| 21 | `Assets/Scripts/Pathfinding/Path_TileGraph.cs:18-101` | 全瓦片节点 + `RegenerateGraphAtTile` 局部重建 |
| 22 | `Assets/Scripts/Models/Functions/FunctionsManager.cs:148-172` + `LuaFunctions.cs:20-48` | 脚本命名空间与 Lua 全局注册清单 |
| 23 | `Assets/Scripts/Models/InputOutput/ModsManager.cs:76-195, 249-358` | 原型处理器注册、加载顺序、Mod 文件覆盖 |
| 24 | `Assets/Scripts/Models/InputOutput/SpriteManager.cs` |（未读全文）精灵加载与 `SpriteToJson` 元数据入口 |
| 25 | `Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300, 371-387, 466-520` | Overlay 覆盖层：Lua 采样、纹理烘焙、调色板 |
| 26 | `Assets/Scripts/UI/InGameUI/DevConsole/DevConsole.cs:990-1012` + `CommandTypes/CommandBase.cs:91-216` | 反射注册命令/解析器与参数正则语法 |
| 27 | `Assets/StreamingAssets/LUA/Furniture.lua:46-111, 160-238, 481-534` | 气密门压差逻辑；stockpile 任务自维护；solar/air pump 的 Lua 状态更新 |
| 28 | `Assets/StreamingAssets/Data/Prototypes/Furniture.json:267-363, 426-526` | 组件组合的真实 JSON 样例（oxygen_generator、fission_reactor） |
| 29 | `Assets/Scripts/Models/Scheduler/Scheduler.cs:32-184` + `ScheduledEvent.cs:96-114, 222-250` | 定时事件双缓冲、Cooldown 触发语义 |
| 30 | `Assets/Scripts/Models/Area/RoomBehavior.cs:178-228, 333-385` + `Assets/StreamingAssets/LUA/RoomBehavior.lua:14-71` | 房间行为原型与气闸控制 |

## 14. 局限与未验证项

- **未读全的子系统**：
  - `Assets/Scripts/Controllers/InputOutput/MouseController.cs`（851 行）仅通过 `BuildModeController` 与 `WorldController.Start` 的注册关系理解，未逐行阅读其点击/拖拽/选择逻辑。
  - `Assets/Scripts/Controllers/InputOutput/CameraController.cs`（275）、`SoundController.cs`（334）、`SpawnInventoryController.cs`（280）、`TraderShipController.cs`（109）、`ShipSpriteController.cs` 等未逐行。
  - `Assets/Scripts/Controllers/Sprites/CharacterSpriteController.cs`（223）、`InventorySpriteController.cs`（166）、`UtilitySpriteController.cs`（138）、`JobSpriteController.cs`（171 只读了事件钩子）未细读。
  - `Assets/Scripts/UI/**` 大部分（`DevConsole.cs` 1030 行读前 260 行+反射注册，`SettingsMenu.cs`、`DialogBox*`、`MenuLeft/*`、`Mouse/*`、`Interaction/ContextMenu`）未逐行。
  - `Assets/Scripts/Models/Ships/Ship.cs`（497 行只读前 120 行与检索）、`Models/Trade/*` 除 `Wallet/TraderPrototype` 外、`Models/Health/HealthSystem.cs`、`Models/Inventory/Inventory.cs` 后半、`Models/Animation/*`、`Models/Keyboard/*`、`Models/ContextMenu/*`、`Localization/*` 后半、`Utilities/*`（`MathUtilities`/`MinHeap`/`SimplePool`/`DuplicateKeyComparer`）、`Priority_Queue/*` 未逐行。
  - `Assets/Scripts/UI/InGameUI/DevConsole/CommandTypes/InvokeCommand.cs`、`InternalCommand.cs`、`CommandsAndParsers.cs`、`Attributes` 未细读。
  - `Assets/Editor/UnitTests/**`（22 文件，4131 行）未逐一读源码，只读文件名清单；其存在说明核心类有测试（`AtmosphereComponentTest`、`PowerGridTest`、`PowerNetworkTest`、`BuildableComponentTest`、`SchedulerEditorTest`、`ScheduledEventTest`、`JobTest`、`OrderActionTest` 等），但**未能运行**验证其当前是否全部通过（任务纪律禁止 build/run）。
  - `Assets/StreamingAssets/CSharp/SettingsMenuFunctions.cs`（1194 行）、`CommandFunctions.cs`（400）、`PerformanceHUDFunctions.cs`（208）、`ConsoleCommands.lua`（81）、`SettingsMenuCommands.lua`、`PerformanceHUDCommands.lua` 未逐行阅读。
  - `Assets/StreamingAssets/Data/Prototypes/Ships.json`、`Trader.json`、`ConsoleCommands.json`、`SettingsTemplate.json`、`PerformanceHUDComponentGroups.json`、`Headlines.json` 仅浏览头部/统计。
  - Unity 场景文件 `Assets/_Scenes_/*`、Prefab、`ProjectSettings` 未读（非源码逻辑）。
- **推断项（未运行验证）**：§12 中的缺陷多数由静态阅读得出，未实机验证触发；特别是 `Tile.CanSee` 读档后不恢复导致画面变灰、`GameEvent.Update` 对 nil `.Number` 的行为、`RoomManager.ActualFloodFill` 与外部房间的气体移动在 `sourceTileDown` 分支的边界、`Furniture.Clone` 共享 `health` 是否在原型未设 `Health` 时规避（`Health` 为 null 时 `Health` 属性 getter 懒建自身实例，因此只有原型带 Health 的家具共享）、`Furniture.UpdatePathfindingCost` 的覆盖缺陷是否影响任何现有原型（现有墙类均 `MovementCost=0` 使得乘积为 0）。
- **文档与代码不一致处**：
  - `CONTRIBUTING.md:99` Unity 5.6.2 vs `README.md:69` Unity 2017.4.22。
  - `Data/Mods/README.md` 教用 `Furniture.xml` vs 代码只读 `Data/Prototypes/*.json`。
  - `World.TickEveryFrame` XML 注释写“Calls update on characters. Also calls OnFastUpdate EventActions on visible furniture”，实际代码只调 `GameEventManager.Update` 与 `ShipManager.Update`（角色与家具的更新走 `IUpdatable` 路径）（`World.cs:571-580`）。
  - `World.GetCenterTile` “Hardcoded to have center tile at highest layer” 注释与 `z=0` 可能混淆 z 方向约定（`Up()` 是 `Z-1`，`Depth` 从 0 开始）。
  - `GameController.GameVersion` 与 `World.GameVersion` 重复定义。
- **无法验证的说法**：README 所说“社区开发、周构建、Bintray 预编译包、Travis CI”在本快照仅能看到 `.travis.yml` 与 `Scripts/*.sh`，无法验证这些 CI/发布渠道当前是否有效（Bintray 已于 2021 年停服[常识推断，不在仓库证据内]）。仓库无 CHANGELOG，本地 git 只有单条提交，**无法仅凭本仓库判定每个系统属于原版还是分叉新增**——这是本任务已知的最大信息缺口。
- **未访问**：按任务纪律未访问 `repos/10-project-porcupine` 或任何其他项目目录，故不做跨项目对比。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
- 主菜单：`MainMenuController.Awake`（`MainMenuController.cs:21-41`）→ `PrototypeManager.Initialize/FunctionsManager.Initialize/SpriteManager.Initialize/AudioManager.Initialize` → `new ModsManager()` → `ModsManager.SetUp(Type.Intro)` → `LoadSharedFiles`（DevConsole/SettingsMenu/PerformanceHUD 脚本与原型）→ `LoadIntroFiles` → `LoadPrototypes`（`ModsManager.cs:129-175, 249-268`）→ `Settings.LoadSettings()` → `MainMenuController.Start` 置 `TimeManager.Instance.IsPaused = true` 并实例化 UI（`MainMenuController.cs:43-98`）。
- 新游戏：`DialogBoxNewGame.OkayWasClicked`（`DialogBoxNewGame.cs:72-91`）→ `SceneController.LoadNewWorld(w,h,d,seed,generatorFile,GenerateAsteroids)`（存静态参数、`CleanInstancesBeforeLoadingScene`、`SceneManager.LoadScene("_World")`，`SceneController.cs:30-38, 105-113`）→ `GameController.Awake`（持久单例、注册 Pause 键，`GameController.cs:52-62`）→ `WorldController.OnEnable`（`WorldController.cs:79-118`）：`FunctionsManager.Initialize` → `PrototypeManager.Initialize` → `CharacterNameManager.Initialize` → `SpriteManager.Initialize` → `AudioManager.Initialize` → 注册 `ping_log` 调度原型 → `new ModsManager()`（MainScene：加载 9 个 Lua 域 + 2 个 C# 域 + 15 个原型处理器 + 名字/图像/音频）→ `Settings.LoadSettings()` → `CreateEmptyWorld` → `SceneController.CreateNewWorld` → `new World(w,h,d)`（`World.cs:51-68`）→ `Seed` → `WorldGenerator.Instance.Generate(w,h,d,this,Seed)`（`WorldGenerator.cs:46-70`）→ `ReadWorldData` → `ReadJson(StartArea)` → `SetupWorld` 建全部 Manager、挂 TimeManager 监听 → `ResizeWorld` → `Random.InitState(seed)` → `GeneratePoints/GrowAsteroid/PlaceAsteroidChunk` → 回到 `World` 构造：`CharacterManager.Create` + `DetermineVisibility` → `WorldController.Start`（`WorldController.cs:120-190`）创建 7 个 SpriteController 与 BuildMode/Mouse/Quest/Camera/Trade/Autosave 控制器、注册输入动作、实例化 UI。
- 第一帧模拟：Unity 调 `GameController.Update()`（`GameController.cs:71-74`）→ `TimeManager.Instance.Update(Time.deltaTime)`（`TimeManager.cs:175-221`）→ `EveryFrame` 事件（无订阅者）→ `nextFrameActions` → `EveryFrameNotModal` → `GameController.Instance.IsPaused`：`MainMenuController.Start` 在菜单场景置 `IsPaused=true`，**而 `_World` 场景加载后 `TimeManager.IsPaused` 仍为 true 除非有新游戏/读档路径显式复位**——`WorldController.OnEnable`/`Start` 未见 `IsPaused=false` 赋值，`SceneController.LoadNewWorld` 也未见；`MainMenuController.Awake` 中的 `TimeManager` 单例在新场景是否保留？`GameController.Instance` 是 `DontDestroyOnLoad`，但 `TimeManager` 是普通单例，场景切换不销毁；`WorldController.Destroy` 在 `CleanInstancesBeforeLoadingScene` 中调 `TimeManager.Instance.Destroy()` 置 `instance=null`（`WorldController.cs:205-211`，`TimeManager.cs:285-288`），下次访问 `TimeManager.Instance` 时新建构造器把 `IsPaused=false`（`TimeManager.cs:42-61`）。因此切场景会重置时钟为运行态。第一帧模拟内容：`EveryFrameUnpaused(deltaTime)` → `World.TickEveryFrame`（GameEventManager→NewCrewMember 前置 Lua、ShipManager 空列表）与 `Scheduler.Current.Update`（autosave/headline/trader 事件）→ `ProcessUpdatables`（角色 `EveryFrameUpdate`：`NeedState` → `JobManager.GetJob`（空队列→`IdleState`）→ `IdleState.Update` 等随机时间）→ 家具慢更新桶 → 若累计 ≥0.2 秒 `FixedFrequencyUnpaused`（Power/Fluid Network.Update、QuestController.Update）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
1. `GameController.Update` → `TimeManager.Update`：`EveryFrame(time→` 实时 delta)→`nextFrameActions`→`EveryFrameNotModal(time)`→[未暂停]`GameTime+=dt`→`EveryFrameUnpaused(dt)`（顺序按订阅：`World.AddEventListeners` 先订 `TickEveryFrame`，`Scheduler` 构造时订 `Scheduler.Update`，`TemperatureDiffusion` 不在此事件）→`ProcessUpdatables(dt)`：先 `fastUpdatables` 按注册顺序（角色 `EveryFrameUpdate`：全局 NeedState → 取/排状态 → 当前 State.Update → Animation → OnCharacterChanged；有 OnFastUpdate 的家具 `EveryFrameUpdate`），再 `slowUpdatablesLists[timePos]` 逐个 `FixedFrequencyUpdate(累计dt)`（家具组件需求聚合→IsOperating/OnPowerOff→PauseAll→OnUpdate Lua→组件更新→动画；`Visuals` 组件另在 FixedFrequencyUpdate 依据参数切换动画/帧索引）。
2. 累计到 0.2 s：`FixedFrequency(TotalDeltaTime)`（**包含暂停**：`TemperatureDiffusion.FixedFrequency` 每跳都跑，先可能 `RebuildMap` 再更新 `sinksAndSources` 加热能并做 R² 双向能量传递）→[未暂停]`FixedFrequencyUnpaused(TotalDeltaTime)`（`PowerNetwork.Update`/`FluidNetwork.Update` 每 1 s 内部 Tick，`QuestController.Update` 每 5 s 检查任务）。
3. 依赖方向：温度更新依赖房间列表与房间 `Atmosphere` 温度/气压（`GetGasPressure` 用 `TotalGas/TileCount`）；气体均衡依赖门 Lua 与通风口/气泵的 `OnUpdate`（慢更新）调用 `Tile.EqualiseGas`；`PowerConnection.FixedFrequencyUpdate` 写 `pow_efficiency` 参数，`GasConnection.FixedFrequencyUpdate`（当前未读该效率）与 `Workshop`/`Visuals` 读条件参数；`Workshop.FixedFrequencyUpdate` 产生产出库存/消耗输入并调用 `HaulConditions` 的 `Jobs.Add`；`JobManager.GetJob` 依赖房间图（`IsRoomReachable`）与 `InventoryManager`/`Pathfinder`；`World.TickEveryFrame` 依赖 `GameEvent` 的 Lua 与 `ShipManager`（不依赖 Job）。**没有显式阶段依赖图**；顺序耦合靠事件注册先后与累加器，属于本项目的架构弱点。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新增建筑/家具**：在 `Assets/StreamingAssets/Data/Prototypes/Furniture.json` 的 `"Furniture": { ... }` 下加一个键（Type 名），填写 `TypeTags/MovementCost/PathfindingWeight/Width/Height/EnclosesRoom/LinksToNeighbours/DragType/LocalizationName/LocalizationDescription/Health/CanReplaceFurniture/TileTypeBuildPermissions/OrderActions{Build/Deconstruct/Uninstall/Mine}/Components{Visuals,PowerConnection,FluidConnection,GasConnection,Workshop}/Parameters/EventActions/Animations/ContextMenuActions/Jobs{WorkSpotOffset,InputSpotOffset,OutputSpotOffset}`（参照 `Furniture.json:267-363`）；需要新行为则在 `Assets/StreamingAssets/LUA/Furniture.lua` 加函数名并在 `EventActions` 引用（或同名 C# 方法加在 `Assets/StreamingAssets/CSharp/FurnitureFunctions.cs`）；需要新组件则在 `Assets/Scripts/Models/Buildable/Components/` 加 `BuildableComponent` 子类并标 `[BuildableComponentName("X")]`，反射会自动发现（`BuildableComponent.cs:306-327`）；需要新订单动作则在 `Assets/Scripts/Models/OrderActions/` 加 `OrderAction` 子类并标 `[OrderActionName("X")]`（`OrderAction.cs:111-132`）；贴图放 `Assets/StreamingAssets/Images/Furniture/<SpriteName>.png` 供 `SpriteManager` 加载；界面菜单由 `ConstructionMenu`/`MenuLeft` 自动按原型枚举或需在 `Assets/UI` 的菜单 prefab 里添加按钮（未细读）。**无集中注册表需要改**（靠原型 Type 名与文件扫描）。
- **新增物品/库存**：`Data/Prototypes/Inventory.json` 加键（`MaxStackSize/BasePrice/Category/LocalizationName/LocalizationDescription`）；放在 `Assets/StreamingAssets/Images/Inventory/<Type>.png`；若参与工坊配方在对应家具的 `Workshop.ProductionChain` 的 `Input/Output` 引用 `ObjectType`。
- **新增瓦片类型**：`Data/Prototypes/Tiles.json` 加键（`BaseMovementCost/PathfindingWeight/LocalizationName/CanBuildHereLua/OrderActions`）。
- **新增职业类别**：`Data/Prototypes/Jobs.json` 加键（`localizationName/hidden`）；`Character.LoadPriorities` 自动为所有 `PrototypeManager.JobCategory.Values` 建默认 High（`Character.cs:530-538`）。
- **新增事件/定时事件**：游戏事件在 `Data/Prototypes/GameEvents.json` 加键（`MaxRepeats/Preconditions[]/ExecutionActions[]`）并在 `Assets/StreamingAssets/LUA/GameEvent.lua` 实现函数；但 `GameEventManager` 只 `PrototypeManager.GameEvent[0]`（`GameEventManager.cs:22`），**新增第二个不会自动启用**——这是现有局限；定时原型事件在 `Data/Prototypes/ScheduledEvents.json` 加 `FunctionName`，在 `ScheduledEvent.lua` 写函数，再由代码 `Scheduler.Current.ScheduleEvent(name, cooldown, ...)` 触发；或直接代码 `new ScheduledEvent(name, C#委托, cooldown)` 注册（如 `AutosaveManager`、`TradeController`、`HeadlineGenerator`）。
- **新增房间行为**：`Data/Prototypes/RoomBehavior.json` 加键（`Requirements/EventActions/LocalizationName/...`）+ `LUA/RoomBehavior.lua` 写函数；`BuildModeController.DoBuild` 的 `ROOMBEHAVIOR` 分支与 `MenuLeft` 枚举原型会提供建造入口。
- **新增任务（Job）类型**：通常不需要改 C#：在 Lua 中用 `Job.__new(tile, "name", 回调名或 nil, jobTime, itemsDesired, Job.JobPriority.X, "category", repeats, need, critical, adjacent)` 创建，`furniture.Jobs.Add(job)` 入队；回调用 `RegisterJobWorkedCallback/RegisterJobCompletedCallback`（`LuaFunctions.cs:38` 注册 Job 全局）。**新增种族/物种**：本仓库**没有**物种概念，只有单一 `Character` 类与 6 维 `Stats`（`Character.cs:552-586`）；要做“新物种”需新建 `Character` 子类或原型字段（当前无此扩展点）——这提示自研应在 `Character` 上引入数据驱动的 `Species` 原型。
- **新增覆盖层**：`Data/Prototypes/Overlay.json` 加键（`LuaFunctionName/ColorMap`）+ `LUA/Overlay.lua` 加 `function(tile, world) return 0..255`。
- **新增控制台命令**：`ConsoleCommands.json` 加键（`Description/Parameters/FunctionName/DefaultValue/Tags`）+ 在 `CommandFunctions.cs`（C#）或 `ConsoleCommands.lua` 实现对应函数；也可 C# 直接加 `[Command]` 静态方法（`DevConsole.cs:1003-1012`）。
- **新增设置项**：`SettingsTemplate.json` 的 `Category/<cat>/Headings/<heading>[]` 加 `{Name, Key, DefaultValue, ClassName, Parameters, Tooltip}`，在 `SettingsKeyHolder.cs` 加 partial 强类型属性；`SettingsMenuFunctions.cs` 若需新控件逻辑再加。
- **新增原型类别（全新 PrototypeMap）**：`PrototypeManager.Initialize` 加静态 `PrototypeMap<T>`；`ModsManager.SetupPrototypeHandlers` 加 `HandlePrototypes("Tag", PrototypeManager.X.LoadJsonPrototypes)`；`Data/Prototypes/*.json` 加文件，文件首键为 tag；在 `FunctionsManager.Initialize` 若需要脚本域再加 `actions.Add("域", new Functions())`；`ModsManager.LoadMainSceneFiles` 加 `LoadFunctions("X.lua", "域")`。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
- 感知：没有独立感知步骤；`Character.EveryFrameUpdate` 每帧先跑 `globalStates`（`NeedState`：更新 6 项需求/氧气 Lua 衰减，设计意图产生求医/求氧任务但因变量未赋值失效，`NeedState.cs:19-47`），若 `state==null` 则 `stateQueue` 出队 → 否则 `World.Current.jobManager.GetJob(this)` → 若有任务 `SetState(new JobState(this, job))` → 否则 `IdleState`（随机 0.2–2 s 后随机走一格，`IdleState.cs:23-51`）。
- 决策：`JobManager.GetJob(character)`（`JobManager.cs:76-155`）：按 `CharacterJobPriority` 枚举顺序（Urgent/High/Medium/Low；默认全部类别 High）→ 每个 `JobCategory`：第一遍筛 `IsActive && !IsBeingWorked && CanCharacterReach && CanJobRun(角色最近房间, changeState=true)==Active` 的 job 取最高 `Job.JobPriority`（数值小者）；第二遍同优先级候选按 `Pathfinder.FindMinPathTime(CurrTile, job.tile, job.adjacent, 当前最优)` 取最短路径时间。`CanJobRun` 中材料不足→`SuspendWaitingForInventory` 注册库存回调；目标不可达→`SuspendCantReach` 订阅房间移除/瓦片变化；角色在房间图中不可达（`Pathfinder.IsRoomReachable`，房间图 BFS）→返 CantReach。
- 执行：`JobState.Update`（`JobState.cs:34-81`）：
  - 材料未齐且 `IsRequiredInventoriesAvailable()` 假 → `AbandonJob()`（回队）；真 → `SetState(new HaulState(character, Job, this))`；
  - 材料齐但不在工位（`Job.IsTileAtJobSite(CurrTile)==false`，即不是 `tile` 或 adjacent 的邻格）→ `Pathfinder.FindPathToTile(CurrTile, Job.tile, Job.adjacent)` → `MoveState(character, Job.IsTileAtJobSite, path, this)`；无路径 → `Interrupt()`→`AbandonJob()`；
  - 在工位 → `FaceTile(Job.tile)` 若不同 → `Job.DoWork(deltaTime)`。
- 搬运：`HaulState.Update`（`HaulState.cs:37-144`）每帧按 `NextAction()`（`NextAction` 仅用 `character.CurrTile.Inventory`、`character.Inventory`、`Job.AmountDesiredOfInventoryType`、`noMoreMaterialFound`，见 `:109-144`）：DropOffmaterial / DeliverMaterial / FindMaterial / PickupMaterial / DumpMaterial 五动作；找料用 `InventoryManager.GetPathToClosestInventoryOfType(types, CurrTile, canTakeFromStockpile)` → `Pathfinder.FindPathToInventory` 房间图 + A*；到料堆所在格后 `Claim` 并 `MoveState`，拾取用 `InventoryManager.PlaceInventory(character, tileInventory, amount)`，送回 `Job.tile` 时 `InventoryManager.PlaceInventory(Job, character)` 累进 `DeliveredItems` 并 `Job.DoWork(0)`（触发 worked Lua，如 `Stockpile_JobWorked`/`MetalSmelter_JobWorked` 会把物品直接放到目标格）→ `Finished()` 回到 `JobState`。
- 移动：`MoveState.Update`（`MoveState.cs:35-101`）：若下一格 `Enterable==Soon` 等待；`distThisFrame = speed / nextTile.MovementCost * dt`；到达 → 切格 `OnEnter` → 若 `hasReachedDestination(CurrTile) || Path.Count==0` → `Finished()`；否则 `AdvanceNextTile` 并检查 `Enterable==Never` → `Finished()`（回外层重寻路）；每帧更新 `TileOffset` 插值。
- 完成：`Job.DoWork` 累计 `JobTime -= workTime`；≤0 → 调 `jobCompletedLua`、`OnJobCompleted`（建造任务的闭包 `(theJob)=>FurnitureManager.ConstructJobCompleted(theJob)` 或 `PlaceFurniture`，见 `BuildModeController.cs:218, 230-238`）、`jobManager.Remove(this)`、非重复任务发 `OnJobStopped`（`JobState.OnJobStopped` 置 `jobFinished=true`，`BuildableJobs.OnJobStopped` 从列表移除）→ 下一帧 `JobState.Update` 见 `jobFinished` → `Finished()` 回外层或空；任务重复则 `JobTime += jobTimeRequired` 继续。
- 角色完工后 `state` 链结束回 `null`，下帧重新 `GetJob`。

**(5) 实体如何存储、索引、查找、销毁？**
- 存储：`Furniture`→`FurnitureManager.furnitures: List<Furniture>`；`Utility`→`UtilityManager.Utilities: List<Utility>`；`Character`→`CharacterManager.Characters: List<Character>`；`Inventory`→`InventoryManager.Inventories: Dictionary<string, List<Inventory>>`（按类型索引）；`Job`→`JobManager.jobQueue: Dictionary<JobCategory, HashSet<Job>>`；`Room`→`RoomManager.rooms: List<Room>`（ID=索引）；`Tile`→`World.tiles[,,]`。此外每格 `Tile` 持有 `Furniture/Utilities/Inventory/Characters/Room` 的直接引用（反向索引），`Tile` 本身是“格子空间索引”；没有四叉树/R-tree/统一实体表。`Character` 额外每帧更新 `CurrTile.Characters`（`CurrTile` setter 增减，`Character.cs:195-207`）。
- 查找：`FurnitureManager.CountWithType`/`Find`（LINQ 线性，`FurnitureManager.cs:161-174`）；`CharacterManager.GetFromID`（线性 FirstOrDefault，`CharacterManager.cs:87-90`）；`InventoryManager.HasInventoryOfType/GetPathToClosestInventoryOfType`（类型字典 + 遍历该类型库存，`InventoryManager.cs:287-331`）；`World.GetTileAt(x,y,z)` 边界检查后数组下标（`World.cs:221-229`）；`World.GetTileAtWorldCoord(Unity 世界坐标)` 四舍五入到格（`WorldController.cs:197-203`）；房间定位：`Tile.GetNearestRoom`（自身 Room，否则 8+2 邻找 Room，最后 `Pathfinder.FindNearestRoom` 用 A* 找带房间的最近格，`Tile.cs:514-531`）。
- 销毁：无 `Destroy` 统一入口。家具 `Uninstall/Deconstruct`：`Jobs.CancelAll()` → 触发 `OnUninstall` Lua → `UnreserveTileAsWorkSpot` → `Tile.UnplaceFurniture()`（遍历其宽高清零各格 `Furniture`）→ 按 Deconstruct 订单产出库存到周围 → 发 `Removed` 事件（`FurnitureManager.OnRemoved` 从 list 移除、从 TimeManager 注销 slow/fast、`PowerConnectionRemoved` 等组件在 `Removed` 上解绑并 `Unplug`）→ 若 `EnclosesRoom` 洪水填充 → `RegenerateGraphAtTile` → 通知邻接家具 `Changed`（`Furniture.cs:821-886`）。`Utility.Deconstruct` 类似（`Utility.cs:356-408`）。`Room.Remove` 仅从列表移除（`RoomManager.cs:155-174`），其 tiles 已被 `UnassignTile/ReturnTilesToOutsideRoom` 清空。`InventoryManager.CleanupInventory` 处理空堆（`InventoryManager.cs:375-393`）。没有对象池；没有显式销毁 Character（死亡系统缺失）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
- 见 §4.5：双层图——`Path_TileGraph`（每格一节点、8 邻+上下 10 邻边，边权=邻格 `PathfindingCost`；惰性构建，变动局部重建 `RegenerateGraphAtTile`）与 `Path_RoomGraph`（房间一节点，门为边 cost=1，外部房间边 cost=10；房间增删时整图置空惰性重建）。`Path_AStar` 二叉堆 `PathfindingPriorityQueue` + `Dictionary` g/f/came_from，复杂度 O(E log V)，对角距离 1.41421356237，垂直 1；`maxPathTime` 早停。`RoomPath_AStar` 对房间图做 Dijkstra/A*（启发=房间格数，估计偏大不保证一致）。`FindPathToInventory`：房间图找目标房间 → `GetNearestExit`（`Room.FindExitBetween` 线性找门）→ 枚举该类型全部库存取离出口欧氏最近格 → 单格 A* `FindPathToTile`；无房间路径则回退全格 Dijkstra（启发 0）。`FindMinPathTime` 在 `JobManager.GetJob` 用于比较候选任务。缓存：无路径缓存（`Pathfinding/Cache.cs` 未启用）；房间 `boundaryTiles` 惰性缓存、`TileGraph`/`RoomGraph` 惰性持有、`OverlayMap.overlayColorMapLookup` 颜色缓存。空间查询：无空间索引，全部靠 `Tile` 直接引用或线性扫描。

**(7) 世界如何生成、随机性/种子如何管理？**
- 见 §3.2：`new World(w,h,d)` 选种子：若 `SceneController.NewWorldSize != Vector3.zero` 用界面传入的 `SceneController.Seed`，否则 `UnityEngine.Random.Range(int.MinValue, int.MaxValue)`（`World.cs:54-58`）；`DialogBoxNewGame.OkayWasClicked` 对非数字种子做 `Seed.text.GetHashCode()`（`DialogBoxNewGame.cs:75-86`）。`WorldGenerator.Generate`：读 `WorldGen/<GeneratorFile>` JSON → `ReadJson(StartArea .sav)`（模板存档）→ `ResizeWorld` 到目标尺寸 → `UnityEngine.Random.InitState(seed)` → 小行星生成（用 `UnityEngine.Random`）→ 清空/重设？未重设。`SceneController.GenerateAsteroids` 控制是否叠加小行星。存档 `World.ToJson` 存 `Seed` 与 `RandomState`（`UnityEngine.Random.state` 经 `JsonUtility` 序列化，`World.cs:335-348`）。但模拟中随机源不统一：`UnityEngine.Random`（世界生成、`Character.LoadStats`、`TraderShipController.CallTradeShipTest`、`TraderPrototype`、`HeadlineGenerator` 用 `System.Random`、`IdleState` 用 `UnityEngine.Random`），且时间步长不固定，因此**不能靠种子复现**；`InitState` 只在生成阶段设置，后续世界运行会继续推进同一 `UnityEngine.Random` 状态并随存档保存。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
- 覆盖：见 §9.1 `World.ToJson` 键清单：Seed/RandomState/Width/Height/Depth/Rooms(仅气体)/Tiles(非空：X/Y/Z/TimesWalked/RoomID/Type)/Inventories(仅地面)/Furnitures(X/Y/Z/Type/Rotation/Parameters)/Utilities(X/Y/Z/Type/Parameters)/RoomBehaviors(Room+Behavior)/Characters(Name/X/Y/Z/Needs/Colors/Stats/Inventories)/CameraData/Skybox/Wallet/Time(GameTime)/Scheduler(Name/Cooldown/TimeToWait/RepeatsForever/RepeatsLeft)。未覆盖：Job 队列、Character.ID/ID 计数、Ship、GameEvent、Quest 状态（挂在全局原型）、Tile.CanSee/ReservedAsWorkSpotBy/PendingBuildJobs、`TemperatureDiffusion.diffusion`（靠读档后 `RoomManager.FloodFillEnded`？读档不触发 FloodFillEnded；`ReadJson` 里 `tileGraph = new Path_TileGraph` 但温度 `diffusion` 为 null，首帧 `UpdateTemperature` 因 `diffusion == null` 会 `RebuildMap`，这是隐式的延迟重建[归纳]）、`RoomBehavior` 的运行时参数/受控家具（靠 `Control` 重建）、`Scheduler` 里 `IsSaveable=false` 的事件。
- 一致性手段：读档严格按“先房间→瓦片→库存→家具→公用设施→房间行为→角色→相机→天空盒→钱包→时间→调度器→重建瓦片图”的顺序（`World.cs:379-404`），以让 `FurnitureManager.FromJson` 能 `GetTileAt(x,y,z)` 并 `PlaceFurniture`、`UtilityManager.FromJson` 最后统一 `UpdateGrid`、`RoomManager.BehaviorsFromJson` 在 `Tiles`/`Furnitures` 之后才能 `DesignateRoomBehavior`；`Tile.FromJson` 关闭 `doRoomFloodFill` 避免重复重建；`FurnitureManager.FromJson` 关闭 `doRoomFloodFill`；`World.ReadJson` 不调用 `DetermineVisibility`（可见性问题）。**没有 saveVersion 字段与迁移路径**；`Width/Height/Depth` 以字符串写入（`Width.ToString()`）但读时强转 int，依赖 JSON 库容错。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
- 证据化的瓶颈点按严重度：
  1. `TemperatureDiffusion.UpdateTemperature` 几乎每 0.2 秒全量 `RebuildMap` 重建 `float[R,R]` 并循环 R² 传播（`TemperatureDiffusion.cs:156-159, 168-188`）；作者本意是用“边界缓存 + 延迟重建”解决（`:82-107`，`Room.GetBoundaryTiles` 缓存），但条件写错使缓存失效。
  2. `JobManager.GetJob` 每次为每个候选任务做 A*（`JobManager.cs:99-139`），用于数十人规模；作者用 `Pathfinder.FindMinPathTime` 的 `maxPathTime` 早停（`Path_AStar.cs:64-69, 118-122`）减少单次 A* 开销，但没有任务索引/路径缓存/分帧选活。
  3. 慢更新轮转（`TimeManager.cs:223-250`）把家具 Lua OnUpdate（尤其 stockpile 每次重扫与任务创建，`Furniture.lua:167-173` 自认浪费）摊到 10 帧；`World.TickEveryFrame` 仍每帧驱动所有 GameEvent（仅 1 个）和 Ships。
  4. `Tile.GetNeighbours` 高频分配（`Tile.cs:357-389`）与 `Path_TileGraph` 全瓦片 Dictionary（`Path_TileGraph.cs:29-45`）——作者用“局部重建 `RegenerateGraphAtTile`”与 `OnFurnitureCreated` 仅当 `MovementCost != 1` 时重建来减轻（`World.cs:596-611`）。
  5. 存档：主线程 `ToJson()` 构造整棵 `JObject`（`WorldController.cs:245`），只把 JSON 序列化放后台线程（`:247-252`）；5 万格世界序列化本身仍在主线程。
  6. 覆盖层：5 秒烘焙一次全图 Lua `valueAt`（`OverlayMap.cs:371-387, 466-520`）+ 颜色查找缓存。
  7. `Scheduler.Update` 每帧 O(事件数) 清理（`Scheduler.cs:176-184`，TODO 自认可延迟清理）。
  - 设计目标/实测：无基准文件；`PerformanceHUD` 说明作者有在运行时观察 FPS 的意识（`PerformanceHUDManager.cs:14`、`PerformanceHUDComponentGroups.json`）。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **加“新玩法对象/建筑/工具”而不碰核心循环**：
  - 纯数据+Lua 路径（最小侵入）：只改 `Assets/StreamingAssets/Data/Prototypes/*.json` + `Assets/StreamingAssets/LUA/*.lua`（+ 贴图/音频）。例：加一种“太阳能板/风力机/水培农场”= Furniture.json 新键（组件组合）+ 需要 Lua 动态时在 `Furniture.lua` 加 `OnUpdate` 函数；加“新覆盖层”= Overlay.json + Overlay.lua；加“新控制台/上帝命令”= ConsoleCommands.json + CommandFunctions.cs/lua 或 C# `[Command]` 静态方法；加“新任务/事件”= Quest.json/GameEvents.json + Quest.lua/GameEvent.lua；加“新菜单项/设置”= SettingsTemplate.json + SettingsKeyHolder.cs。
  - 加新的“可右键交互对象”：实现 `ISelectable` + `IContextActionProvider` 并把对象挂到 `Tile` 或新建 Manager（模仿 `FurnitureManager` 的 `List`+事件），在 `WorldController.Start` 创建对应 SpriteController，在 `World.SetupWorld` 初始化 Manager 并在 `ToJson/ReadJson` 加键（这是“新实体类型”的最小侵入集合：模型 + Manager + SpriteController + 存档 + Lua 暴露 `[MoonSharpUserData]`）。
  - 加新的“全局玩法系统/上帝能力（如降灾、创造生物、改变天气）”：挂到 `TimeManager` 事件（`EveryFrameUnpaused`/`FixedFrequencyUnpaused`）或 `Scheduler` 事件；若需要周期状态存档，在 `World.ToJson/ReadJson` 加一个键；若需要玩家操作入口，通过 DevConsole `[Command]`（最快）或 `DiplomacyStyle` 对话框（`DialogBoxManager` 现成）。**注意 `PrototypeManager.Initialize` 的 `isInitialized` 守卫与静态单例意味着新 Manager 若放在 `World` 里会随场景重建，而原型类需在 `PrototypeManager`/`ModsManager` 两处加注册。**
  - 最小侵入性排序：Lua/JSON 数据扩展（0 行 C#）→ 新 `BuildableComponent`/`OrderAction` 子类（1 个文件+反射自动发现）→ 新控制台命令（1 个方法）→ 新 `ITime` 系统（World 字段+事件订阅）→ 新实体类型（Manager+SpriteController+存档+Lua 暴露）。**最痛的扩展点**：`NeedState` 有 bug 需修；`GameEventManager` 只加载第一个事件；`PrototypeManager.Initialize` 不重置；存档缺版本号；没有“物种”原型与多 Character 类型。
