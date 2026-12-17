# 10-project-porcupine 深度调研报告：Project Porcupine（TeamPorcupine）

> 说明：本报告所有结论来自对 `repos/10-project-porcupine` 源码的静态精读，未运行、未编译仓库。路径均相对仓库根目录；`路径:行号` 为本次读取时的真实位置，行号可能因后续版本略有偏移。带 `[推断]`/`[归纳]` 的为分析判断，其余为源码/配置/文档可直接印证的事实。

## 0. 元信息与仓库速览

- 项目：Project Porcupine（A Base-Building Game...in Space!）｜仓库 URL：https://github.com/TeamPorcupine/ProjectPorcupine ｜本地路径：`repos/10-project-porcupine`
- commit：`6625ffe769acc18a54168818a8c30de950e38167`，提交时间 `2017-11-19T21:34:09+11:00`。注意：本地 `.git` 只有 1 个提交（`git log --oneline | wc -l` = 1），作者记录为 Braedon，历史已被压平，无法从 git 历史判断演化过程。[自述] README 顶部声明项目已迁往 `OrderOfThePorcupine/ProjectPorcupine`（`README.md:3`），本仓库是一个停止维护的迁移前快照。
- 许可证：[自述] 全部程序代码（C#、Lua、XML）为 GPL v3.0，非代码资产（美术、音频）为 CC BY-NC-SA 3.0（`README.md:51`、`README.md:54`）；原始教程版本（不含社区贡献代码）为 MIT。商业闭源复用前必须注意 GPLv3 传染性（对自研项目的迁移应限定在“设计思想/模式”层面而非抄代码）。
- 规模：文件 1413 个（不含 `.git`），约 44MB；按扩展名：`.meta` 761、`.cs` 253（其中 `Assets/Scripts` 共 37746 行 C#，`Assets/StreamingAssets/CSharp` 另有约 1700 行可热加载 C#）、`.png` 104、`.xml` 75、`.prefab` 50、`.ogg` 46、`.lua` 13、`.unity` 2（`Assets/_Scenes_/_World.unity`、`MainMenu.unity`）。Unity 工程没有 `.csproj/.sln`/`.asmdef` 提交入库。
- 技术栈：[自述] Unity 5.4.2（`README.md:71`）；C# + MoonSharp（Lua 解释器 `Assets/Plugins/MoonSharp.Interpreter.dll`）+ Mono.CSharp 动态编译（`Assets/Plugins/Mono Compiler/mcs.dll`）+ Newtonsoft.Json + FMOD（`Assets/Plugins/x86/fmod.dll`）。CI 为 Travis（`.travis.yml:1-18`，objective-c + xcode6.4 镜像，两个 JOB：`unit-test` 与 `stylecop`，`Scripts/travis.sh`）。
- 内容体量（数据原型，`Assets/StreamingAssets/Data`）：`Furniture.xml` 24 个家具原型（1191 行）、`Utility.xml` 2 个（电力电缆、液体管道）、`Tiles.xml` 3 个瓦片类型（empty/floor/ladder）、`Need.xml` 2 个需求、`Inventory.xml` 8 种物品、`RoomBehavior.xml` 1 个（airlock）、`Overlay.xml` 8 个图层、`Stats.xml` 6 项属性、`Trader.xml` 2 个商人、`Ships.xml` 1 艘船、`GameEvents.xml` 1 个事件。另有 17 个 NUnit 测试文件（`Assets/Editor/UnitTests`，约 145 处 `[Test]/[TestCase]` 标记）。
- 一句话定位：quill18 发起的教学型、社区协作的“太空基地建设 / Dwarf Fortress-RimWorld 风格”模拟游戏骨架，重点演示：3D 瓦片地图 + 自动房间检测与气体/温度模拟 + 居民 State 状态机与优先级 JobQueue + XML 原型定义 + Lua/C# 脚本化 Mod + Scriptable 家具组件（电力/流体/气体/工坊）。

## 1. 项目定位与架构总览

### 1.1 设计目标

[自述] README 明确两条目的（`README.md` 的 About 段）：(1) 作为“如何在 Unity 里做一个完整复杂游戏”的长教程；(2) 作为“瓦片地图 + 自治代理（角色）+ 高度可定制对象（XML/Lua 家具）”的通用游戏骨架，最终目标是一个社区共同开发的、类似 Dwarf Fortress / RimWorld 的基地建设游戏（`README.md:16-36`）。代码组织方式带有明显的“教程演进痕迹”：大量注释解释“为什么这样做”，GameObject 与 `Tile` 一一对应等做法直接来自 quill18 的 YouTube 系列。

### 1.2 顶层模块图

```
                    ┌──────────────────────────── Unity Scene (_World) ───────────────────────────┐
                    │  GameController(MonoBehaviour, DontDestroyOnLoad)                            │
                    │     └─ Update(): TimeManager.Instance.Update(Time.deltaTime)                  │
                    │  WorldController(MonoBehaviour)                                              │
                    │     OnEnable(): new FunctionsManager/PrototypeManager/ModsManager → World     │
                    │     Start(): 创建各 SpriteController / MouseController / BuildModeController   │
                    └──────────────────────────────────────────────────────────────────────────────┘
                                              │ 事件（C# event）+ 每帧/定频回调
   ┌─────────────────────── Models（纯 C# 数据与规则，带 [MoonSharpUserData]）───────────────────────┐
   │ World ─┬─ Tile[,,]（三维稠密数组）        ─ RoomManager → Room（AtmosphereComponent）             │
   │        ├─ JobQueue → Job（RequestedItem / DeliveredItems）                                       │
   │        ├─ CharacterManager → Character（State 状态机 + Need[] + Stat）                           │
   │        ├─ FurnitureManager → Furniture（Parameter + BuildableComponent 集合 + OrderAction）      │
   │        ├─ UtilityManager → Utility（Grid：PowerNetwork / FluidNetwork）                          │
   │        ├─ InventoryManager、TemperatureDiffusion、GameEventManager、ShipManager、Wallet          │
   │        └─ Path_TileGraph / Path_RoomGraph（寻路图，惰性重建）                                     │
   └──────────────────────────────────────────────────────────────────────────────────────────────┘
   ┌──── Controllers（表现与输入，普通类或 MonoBehaviour）────┐   ┌──── UI / DialogBox / DevConsole ────┐
   │ Tile/Furniture/Character/Job/Inventory/Utility/Ship Sprite│   │ 施工菜单、房间/角色选择面板、OverlayMap │
   │ MouseController、BuildModeController、CameraController、  │   │ 覆盖层（网格+Bake 纹理）、设置、存档读档 │
   │ SoundController、ContextMenu、Trade/Quest 控制器          │   │ PerformanceHUD、本地化 .lang            │
   └──────────────────────────────────────────────────────────┘   └──────────────────────────────────────┘
   ┌──── Data-Driven（StreamingAssets，可被 Mod 目录覆盖/追加）─────────────────────────────────────┐
   │ Data/*.xml 原型   LUA/*.lua 脚本   CSharp/*.cs 可编译脚本   Images/Audio   Localization/*.lang     │
   │ WorldGen/default.xml + *.sav 起始区域      Settings/Settings.json                                │
   └──────────────────────────────────────────────────────────────────────────────────────────────┘
```

### 1.3 目录职责表

| 目录 | 职责 | 代表文件 |
|---|---|---|
| `Assets/Scripts/Controllers` | 场景入口与流程控制 | `GameController.cs`（106 行）、`WorldController.cs`（261 行）、`SceneController.cs` |
| `Assets/Scripts/Controllers/Sprites` | 模型对象→GameObject 的“视图同步” | `BaseSpriteController<T>`、`TileSpriteController`、`FurnitureSpriteController` |
| `Assets/Scripts/Controllers/InputOutput` | 鼠标/建造/相机/声音输入 | `MouseController.cs`（682 行）、`BuildModeController.cs`（475 行） |
| `Assets/Scripts/Models/Area` | 世界、房间、大气、温度、世界生成 | `World.cs`、`RoomManager.cs`、`AtmosphereComponent.cs`、`TemperatureDiffusion.cs`、`WorldGenerator.cs` |
| `Assets/Scripts/Models/Buildable` | 瓦片、家具、公用设施与组件 | `Furniture.cs`（1447 行，全库最大）、`Tile.cs`、`Utility.cs`、`Components/*` |
| `Assets/Scripts/Models/Job`、`Character`、`State` | 任务、需求、角色与状态机 | `JobQueue.cs`、`Job.cs`、`Character.cs`、`JobState.cs`、`MoveState.cs` |
| `Assets/Scripts/Models/Functions`、`Prototypes`、`Events`、`Scheduler`、`InputOutput` | 脚本绑定、原型管理、事件、调度、Mod 加载 | `LuaFunctions.cs`、`CSharpFunctions.cs`、`PrototypeMap.cs`、`ModsManager.cs`、`Scheduler.cs` |
| `Assets/Scripts/UtilityNetwork`、`Pathfinding`、`Inventory`、`Trade`、`Ships`、`Health` | 电网/液网、寻路、库存、贸易、飞船、生命值 | `Grid.cs`、`PowerNetwork.cs`、`Path_AStar.cs` |
| `Assets/Scripts/UI`、`Localization`、`Utilities` | Overlay、DevConsole、对话框、本地化、工具 | `OverlayMap.cs`、`DevConsole.cs`、`ModUtils.cs`、`AtmosphereUtils.cs` |
| `Assets/StreamingAssets` | 热数据与热脚本（不随 DLL 编译） | `Data/*.xml`、`LUA/*.lua`、`CSharp/*.cs`、`WorldGen/*` |
| `Assets/Editor/UnitTests` | NUnit 编辑器单元测试 | `AtmosphereComponentTest.cs`、`PowerGridTest.cs`、`SchedulerEditorTest.cs` |

### 1.4 启动与依赖方向

入口流程（`Assets/Scripts/Controllers/WorldController.cs:47-151`）：`OnEnable()` 先 `new FunctionsManager()`（注册 13 个脚本命名空间）、`new PrototypeManager()`（注册 18 个 `PrototypeMap<T>`）、`SpriteManager`、`AudioManager`；再 `modsManager = new ModsManager()` 加载基础 + Mod 的 XML/Lua/C#；随后依据 `SceneController.loadWorldFromFileName` 决定 `CreateWorldFromSaveFile` 或 `CreateEmptyWorld`（默认 `100×100×5`，可由 `SceneController.NewWorldSize` 覆盖，`WorldController.cs:233-253`）。`Start()` 里实例化七个 SpriteController、MouseController、BuildModeController 等。依赖方向严格是“Controllers/UI → Models → 数据文件”，Models 不引用 UnityEngine 渲染对象（仅使用 `Vector2/3`、`Mathf`、`Sprite` 等少量类型）——这是该项目最值得借鉴的模拟/表现分离边界。

### 1.5 全模块覆盖表（每个顶层目录/模块一行）

| 顶层目录/模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `Assets/Scripts/Controllers` | 场景入口与流程 | `GameController.cs`、`WorldController.cs`、`SceneController.cs` | 全文精读 | 单 `Update` 驱动 `TimeManager`；`OnEnable` 初始化顺序；`Start` 建全部表现/输入控制器；后台线程存档 | 启动顺序与“模拟/表现分离”的装配根 |
| `Assets/Scripts/Controllers/Sprites` | 模型→GameObject 视图同步 | `BaseSpriteController<T>`、`Tile/Furniture/Character/Job/Inventory/Utility/ShipSpriteController` | 基类/Tile 全文；家具/角色分段 | 事件驱动 `Created/Changed/Removed`；邻居后缀拼图；值驱动帧动画；每对象一个 GameObject | 视图订阅模型事件、贴图命名规则外化；但大图要换成合批方案 |
| `Assets/Scripts/Controllers/InputOutput` | 鼠标/建造/相机/声音输入 | `MouseController.cs`、`BuildModeController.cs`、`CameraController.cs`、`SoundController.cs` | 建造全文；鼠标/声音/相机分段/检索 | `EveryFrameNotModal` 驱动鼠标；六种 `BuildMode` 生成 Job；DevMode 即时完成 | 建造指令 → OrderAction → Job 的统一入口；拆隔墙保护 |
| `Assets/Scripts/Controllers/Events` | 贸易/任务/刷库存控制器 | `TradeController.cs`、`QuestController.cs`、`SpawnInventoryController.cs`、`TraderShipController.cs` | 检索（公开方法/行数） | 交易飞船调度、任务面板、开发刷物 | 外围功能，参考价值低（QuestController.Update 未接线） |
| `Assets/Scripts/Models/Area` | 世界、房间、大气、温度、世界生成、房间行为 | `World.cs`、`RoomManager.cs`、`Room.cs`、`AtmosphereComponent.cs`、`TemperatureDiffusion.cs`、`WorldGenerator.cs`、`RoomBehavior.cs` | 全部全文精读 | 3D 瓦片数组；BFS 房间；气体/内能守恒；房间对扩散矩阵；小行星生成；房间行为脚本 | 环境模拟底座与 4 个可迁移模式（见 ESSENCE 1/2/10） |
| `Assets/Scripts/Models/Buildable` | 瓦片、家具、管线、任务容器 | `Tile.cs`、`TileType.cs`、`Furniture.cs`、`FurnitureManager.cs`、`Utility.cs`、`BuildableJobs.cs` | 除 `FurnitureManager` 分段外全文 | 原型克隆；`Parameters`；快/慢更新判定；`OrderAction`；管线并网 | 家具组合式设计（ESSENCE 3/4） |
| `Assets/Scripts/Models/Buildable/Components` | 可组合能力组件 | `BuildableComponent.cs`、`PowerConnection.cs`、`FluidConnection.cs`、`GasConnection.cs`、`Workshop.cs`、`Visuals.cs` | 前五个全文；`Visuals` 通过 XML/检索 | 特性反射注册 + XML 反序列化；`CanFunction/Needs`；工坊槽位生产；组件状态寄存在参数 | 见 ESSENCE 4/11/12 |
| `Assets/Scripts/Models/Character` | 角色与角色集合 | `Character.cs`、`CharacterManager.cs`、`CharacterNameManager.cs`、`Stat.cs` | 前两个全文；其余检索 | 状态调度、需求/属性、生命、移动插值 | 居民调度与属性派生（ESSENCE 6） |
| `Assets/Scripts/Models/Job` | 任务、队列、需求、材料请求 | `Job.cs`、`JobQueue.cs`、`Need.cs`、`RequestedItem.cs` | 全文精读 | 三路分流队列；工时/回调；需求阈值事件 | 见 ESSENCE 5 与反例 16 |
| `Assets/Scripts/Models/Functions` | 脚本绑定与参数 | `Functions.cs`、`FunctionsManager.cs`、`LuaFunctions.cs`、`CSharpFunctions.cs`、`Parameter.cs`、`IFunctions.cs` | 全文精读 | MoonSharp + Mono.CSharp 双运行时；按类型名分组；字符串参数树 | 脚本热加载与数据参数化；须加加载期校验 |
| `Assets/Scripts/Models/Prototypes` | 原型注册表 | `PrototypeMap.cs`、`PrototypeManager.cs`、`IPrototypable.cs` | 全文精读 | 泛型字典 + XML 覆盖语义 | 原型-实例模式 |
| `Assets/Scripts/Models/Events` | 事件、自动存档、新闻 | `EventAction.cs`、`GameEvent.cs`、`GameEventManager.cs`、`AutosaveManager.cs`、`HeadlineGenerator.cs`、`Headline.cs` | 除 `Headline.cs` 外全文 | 事件名→脚本函数列表；剧本前置/执行；定时存档；随机新闻 | 事件脚本与调度复用（ESSENCE 15） |
| `Assets/Scripts/Models/Scheduler` | 定时事件 | `Scheduler.cs`、`ScheduledEvent.cs` | 全文精读 | 冷却/等待/重复/保存；Lua/C# 回调绑定 | 通用定时器，做宏观事件/自动存档 |
| `Assets/Scripts/Models/OrderActions` | 订单策略 | `OrderAction.cs`、`Build.cs`、`Deconstruct.cs`、`Uninstall.cs`、`Mine.cs` | 全文精读 | 特性反射 + `CreateJob` | 策略模式生成任务 |
| `Assets/Scripts/Models/InputOutput` | Mod 加载、资源管理 | `ModsManager.cs`、`SpriteManager.cs`、`AudioManager.cs`、`CameraData.cs` | `ModsManager` 全文；`CameraData` 全文；其余检索 | 基础+Mod 同名追加；资产逐目录加载 | Mod 目录约定（ESSENCE 13、Note 4） |
| `Assets/Scripts/Models/Inventory` | 库存实体与索引 | `Inventory.cs`、`InventoryManager.cs` | 全文精读 | 按类型索引；TTL 认领；螺旋找空位；放置/消耗/清理 | 资源预留与放置（ESSENCE 7） |
| `Assets/Scripts/Models/Health` | 生命值 | `HealthSystem.cs` | 检索关键方法 | 无敌/治疗/复活/过量治疗标志与事件 | 可复用生命值组件（未接战斗） |
| `Assets/Scripts/Models/Trade`、`Models/Quest`、`Models/Ships`、`Models/Time`、`Models/Settings`、`Models/Animation`、`Models/ContextMenu`、`Models/DialogBoxInformation`、`Models/Keyboard`、`Models/Functions/ISelectable` | 贸易/任务/飞船/时间/设置/动画/菜单/键盘 | `WorldTime.cs`、`TimeManager.cs`、`Ship.cs`、`TraderPrototype.cs`、`Settings.cs`、`FurnitureAnimation.cs`、`SpritenameAnimation.cs`、`KeyboardManager.cs` | Time 全文；WorldTime/Ship/Animation/Settings/Keyboard 分段 | 世界历法、飞船模板展开、随机商人、设置 JSON、键位映射 | 飞船蓝图展开（ESSENCE 17）、历法换算 |
| `Assets/Scripts/State` | 角色状态机 | `State.cs`、`JobState.cs`、`HaulState.cs`、`MoveState.cs`、`NeedState.cs`、`IdleState.cs`、`DumpState.cs` | 全部全文精读 | 链式 `NextState` + 全局状态 + 队列 | 见 ESSENCE 6 |
| `Assets/Scripts/Pathfinding` | 寻路 | `Pathfinder.cs`、`Path_AStar.cs`、`Path_TileGraph.cs`、`Path_RoomGraph.cs`、`RoomPath_AStar.cs`、`Cache.cs`、`PathfindingPriorityQueue.cs` | 前五个中除 `RoomPath_AStar` 外全文；后两个检索 | 两级 A*；Goal/Heuristic 委托；增量重建；未用 LRU 缓存 | 见 ESSENCE 9 |
| `Assets/Scripts/UtilityNetwork` | 电网与液网 | `Grid.cs`、`PowerNetwork.cs`、`FluidNetwork.cs`、`Connection.cs` | 全文精读 | 集总平衡 Tick、储能、可变效率、并网 BFS | 见 ESSENCE 11 |
| `Assets/Scripts/Utilities` | 工具 | `AtmosphereUtils.cs`、`DuplicateKeyComparer.cs`、`ModUtils.cs`、`MathUtilities.cs`、`Priority_Queue/`、`MinHeap.cs`、`SimplePool.cs`、`SharpZipLib/` | 前三个全文；其余检索 | 气体平衡、同键比较、Lua 辅助；第三方优先队列/压缩库 | `DuplicateKeyComparer` 思路；其余非核心 |
| `Assets/Scripts/Localization` | 本地化 | `LocalizationLoader.cs`、`LocalizationTable.cs`、`LocalizationDownloader.cs`、`TextLocalizer.cs` | Loader 全文；Table 检索；其余未读 | `*.lang` + `config.xml`，基础+Mod 目录 | 本地化同样遵循 Mod 目录约定 |
| `Assets/Scripts/UI` | Overlay、DevConsole、对话框、菜单、HUD | `OverlayMap.cs`、`DevConsole.cs`、`PerformanceHUDManager.cs`、`DialogBox/**`、`InGameUI/**` | Overlay/DevConsole/PerformanceHUD 分段；对话框未读 | 网格覆盖层烘焙；命令原型化调试台；HUD 原型组 | 覆盖层脚本化与调试台思路 |
| `Assets/Scripts/ImageEffects`、`Assets/Editor`（构建工具）、`Assets/Icon` | 图像效果/编辑器脚本/图标 | `BuildGame.cs`、`SpriteToXML.cs`、`DebuggerChannelControl.cs`、`UnitTests/**` | 测试代表文件分段；其余检索 | 构建与样式工具、17 个 NUnit 测试文件 | 测试策略见 Note 与 §14 |
| `Assets/StreamingAssets/Data` | XML 原型与 Mod 根 | 15+ 个 XML、`Mods/README.md`、`CharacterNames.txt` | 主要 XML 全文/分段 | 原型定义、Mod 覆盖入口 | 数据驱动清单 |
| `Assets/StreamingAssets/LUA`、`CSharp` | 热脚本 | 12 个 Lua + 1 个 TestDB.lua；5 个 C# 热脚本 | Furniture.lua 等 6 个全文；C# 两个全文、其余未读 | 家具/需求/覆盖层/事件脚本 | 双运行时范式 |
| `Assets/StreamingAssets/WorldGen` | 世界生成配置与起始模板 | `default.xml`、`empty.xml`、`DefaultStartArea.sav`、`EmptyStartArea.sav` | XML/空模板全文；默认存档分段 | 小行星参数 + 起始存档复用存档格式 | 模板/存档同构 |
| `Assets/StreamingAssets/Localization`、`Settings`、`Images`、`Audio`、`Music`、`UI`、`MainMenu`、`Shared` | 本地化/设置/资产 | `en_US.lang`、`Settings.json`、`Settings.xml` | lang 头、Settings 头部；其余未读 | 资产目录按基础+Mod 加载 | 无 |
| `Assets/Resources`、`Assets/UI`、`Assets/_Scenes_`、`Assets/Plugins`、`ProjectSettings`、`Scripts` | Unity 资源/场景/插件/工程设置/CI 脚本 | `_World.unity`、`MainMenu.unity`、`MoonSharp.Interpreter.dll`、`fcs`、`Scripts/travis.sh` | 仅关键词检索 | 第三方 DLL、场景接线、工程设置、CI 脚本 | 无（第三方二进制不读） |

> 精读统计与阅读方式台账见 `reports/10-project-porcupine/READING_LOG.md`；精华提炼卡见 `ESSENCE.md`；字段表/常量/公式/证据索引见 `APPENDIX.md`。

## 2. 核心模拟循环与时间调度

### 2.1 驱动入口与事件相位

全游戏只有一个 MonoBehaviour `Update` 驱动模拟：`GameController.Update()` 调用 `TimeManager.Instance.Update(Time.deltaTime)`（`Assets/Scripts/Controllers/GameController.cs:81-84`）。`TimeManager` 是一个普通单例类（`Assets/Scripts/Models/Time/TimeManager.cs`），把一帧拆成 5 个 C# 事件相位（`TimeManager.cs:66-86`）：

- `EveryFrame`：最外层每帧（PerformanceHUD 订阅，`PerformanceHUDManager.cs:106`）。
- `EveryFrameNotModal`（`GameController.IsModal == false`）：键盘与鼠标输入，`KeyboardManager` 与 `MouseController` 都挂在它上面（`KeyboardManager.cs` 构造函数 `TimeManager.Instance.EveryFrameNotModal += (time) => Update()`；`MouseController.cs:61`）。
- `EveryFrameUnpaused`：未暂停且非模态时，推进 `GameTime`，并驱动 `fastUpdatables` + `slowUpdatablesLists` 分桶更新（`TimeManager.cs:199-204`、`223-250`），`Scheduler.Update` 也挂在这里（`Scheduler.cs:37`）。
- `FixedFrequency` / `FixedFrequencyUnpaused`：累计时间 `TotalDeltaTime >= GameTickDelay`（= `1/GameTickPerSecond` = 0.2 游戏秒）时触发（`TimeManager.cs:207-218`）。`World.TickFixedFrequency` 在此执行温度、电网、液网更新（`World.cs:548-554`）。

核心代码（`TimeManager.cs:175-221`，节选）：

```csharp
public void Update(float time)
{
    float deltaTime = time * TimeScale;
    InvokeEvent(EveryFrame, time);
    if (nextFrameActions.Count > 0) { /* 执行并清空 RunNextFrame 队列 */ }
    if (GameController.Instance.IsModal == false) InvokeEvent(EveryFrameNotModal, time);
    if (GameController.Instance.IsPaused == false)
    {
        GameTime += deltaTime;
        InvokeEvent(EveryFrameUnpaused, deltaTime);
        ProcessUpdatables(deltaTime);
    }
    if (TotalDeltaTime >= GameTickDelay)
    {
        InvokeEvent(FixedFrequency, TotalDeltaTime);
        if (GameController.Instance.IsPaused == false) InvokeEvent(FixedFrequencyUnpaused, TotalDeltaTime);
        TotalDeltaTime = 0;
    }
    TotalDeltaTime += deltaTime;
}
```

`World.TickEveryFrame` 只做 `GameEventManager.Update(deltaTime)` 与 `ShipManager.Update(deltaTime)`（`World.cs:538-542`）；`World.TickFixedFrequency` 做 `temperature.Update`、`PowerNetwork.Update`、`FluidNetwork.Update`（`World.cs:548-554`）。注意注释“Calls update on characters”已过时——角色其实是通过 `IUpdatable` 注册进 `TimeManager` 的（`CharacterManager.cs:59`）。

### 2.2 快速更新与“慢速分桶”更新

`IUpdatable` 只有两个方法：`EveryFrameUpdate(float)`、`FixedFrequencyUpdate(float)`（`Assets/Scripts/Models/Time/IUpdatable.cs:11-18`）。`FurnitureManager` 在放置家具时根据 `Furniture.RequiresFastUpdate/RequiresSlowUpdate` 注册到对应列表（`FurnitureManager.cs:76-86`）；`CharacterManager.Create` 把所有角色注册为 fast updatable（`CharacterManager.cs:59`）。

慢速更新用 10 个桶轮转（`TimeManager.cs:19` `FramesInSlowUpdateCycle = 10`，`34-37`，`223-250`）：每个逻辑帧把当前桶的 updatable 以“该桶上次执行以来累计的 deltaTime”调用 `FixedFrequencyUpdate`，`timePos` 每帧 +1 模 10。`RegisterSlowUpdate` 总是放入当前元素最少的桶（`slowUpdatablesLists.OrderBy(list => list.Count).First().Add(updatable)`，`TimeManager.cs:306-312`）。效果是：家具的 `OnUpdate`（Lua）与组件慢速逻辑平均每 10 帧才执行一次、每次拿到的 deltaTime 是累计值，既降低 CPU 又保持时间积分一致。

`Furniture.RequiresSlowUpdate` 在克隆原型时按“是否注册了 `OnUpdate` 事件或任一组件需要慢更”计算（`Furniture.cs:154-156`）；`RequiresFastUpdate` 同理看 `OnFastUpdate`。因此“门”的 `OnFastUpdate`（`OnUpdate_Door`）每帧跑，而“氧气发生器/工坊/培养舱”的 `OnUpdate` 每 10 帧跑一次。

### 2.3 暂停、时间倍率与世界时间

- 倍率档位：`possibleTimeScales = {0.1, 0.5, 1, 2, 4, 8}`，默认下标 2（`TimeManager.cs:30`、`47`）；由键盘 `SetSpeed1/2/3`、`IncreaseSpeed/DecreaseSpeed` 调整（`TimeManager.cs:56-60`）。
- 暂停：`GameController.IsPaused => TimeManager.Instance.IsPaused || IsModal`（`GameController.cs:28-33`）；暂停时 `EveryFrameNotModal` 仍走（UI/输入可用），但 `EveryFrameUnpaused` 与 `FixedFrequencyUnpaused` 不走。
- 世界时间：`WorldTime = new WorldTime(GameTime * RealTimeToWorldTimeFactor)`，常量 `RealTimeToWorldTimeFactor = 90`（`TimeManager.cs:23`、`118-129`）；即 1 秒游戏时间 ≈ 90 秒世界时间，白天 1x 下一天约 960 秒，与 `Need.xml` 注释里“一天约 1000 秒”的估算一致。`WorldTime` 是结构体（`WorldTime.cs:16`），1 季 15 天、起始年 2999（`WorldTime.cs:18-25`）。注意 `SecondsPerYear = SecondsPerDay * 4`（`WorldTime.cs:25`）明显少乘了 `DaysPerQuarter`，仅影响 `Year` 的 setter，读取用的 `Years => Quarters / 4` 不受影响（属小 bug，见第 12 章）。

### 2.4 关键常量与分频表

| 常量 | 值 | 位置 | 含义 |
|---|---|---|---|
| `FramesInSlowUpdateCycle` | 10 | `TimeManager.cs:19` | 慢速更新桶数/轮转周期 |
| `GameTickPerSecond` | 5 | `TimeManager.cs:21` | 定频 tick 频率，即 0.2s 一次 |
| `RealTimeToWorldTimeFactor` | 90 | `TimeManager.cs:23` | 游戏秒→世界秒换算 |
| `possibleTimeScales` | 0.1/0.5/1/2/4/8 | `TimeManager.cs:30` | 倍速档位 |
| `PowerNetwork.secondsToTick` | 1.0f | `PowerNetwork.cs:18` | 电网每秒重算一次（但 `Update` 由定频 tick 以 0.2s 步长驱动） |
| `FluidNetwork.secondsToTick` | 1.0f | `FluidNetwork.cs:18` | 液网每秒重算一次 |
| `OverlayMap.updateInterval` | 5f | `OverlayMap.cs:33` | 覆盖层纹理重烘焙间隔（实时秒） |
| `HeadlineGenerator.MinInterval/MaxInterval` | 50/100 | `HeadlineGenerator.cs:17-18` | 随机新闻间隔 |
| `WorldGenerator` 世界默认尺寸 | 100×100×5 | `WorldController.cs:236-238` | 新建世界（`Settings.json` 里 `worldWidth/Height=101`） |

## 3. 世界生成与环境模拟

### 3.1 世界生成管线

生成入口在 `World(int width, int height, int depth)` 构造函数：`SetupWorld` 建 `Tile[,,]` 后 `Seed = Random.Range(int.MinValue, int.MaxValue)`，随即 `WorldGenerator.Instance.Generate(this, Seed)`（`World.cs:49-68`）。`WorldGenerator`（`Assets/Scripts/Models/Area/WorldGenerator.cs`）是单例，流程为：

1. `ReadXML(world)` 读取 `StreamingAssets/WorldGen/<SceneController.GeneratorFile>`（默认 `Default.xml`）：`<Asteroid>` 段用 `XmlSerializer` 反序列化为 `AsteroidInfo`（`AsteroidSize`、`AsteroidDensity`、`ResourceChance`、`Resources[]` 的 `type/source/min/max/weightedChance`，`WorldGenerator.cs:291-324`）；`<StartArea file="DefaultStartArea.sav"/>` 复用存档格式加载手工搭建的起始基地（`ReadStartArea` → `world.ReadJson`，`WorldGenerator.cs:286-289`）；`<Wallet>` 注入货币（`WorldGenerator.cs:76-89`）。
2. `world.ResizeWorld(width, height, depth)` 把起始区域的尺寸偏移居中并扩到目标大小（`World.cs:373-434`）。
3. `Random.InitState(seed)` 保证可复现；若 `SceneController.GenerateAsteroids` 为真则生成小行星（`WorldGenerator.cs:57-73`）。

小行星数量公式（`WorldGenerator.cs:64-66`）：

```
averageAsteroidVolume = (4/3)·π·min(AsteroidSize, Height)·min(AsteroidSize, Width)·min(AsteroidSize, Depth)
numAsteroids = (Height·Width·Depth / averageAsteroidVolume) · AsteroidDensity · Random.Range(0.6f, 1.4f)   // 取整
```

以 `default.xml` 的 `AsteroidSize=10, AsteroidDensity=0.5` 与 100×100×5 世界估算：平均体积 ≈ 4.19×5×10×10 ≈ 2094，`numAsteroids ≈ (50000/2094)×0.5×[0.6,1.4] ≈ 7~17` 个 [推断]。随后 `GeneratePoints` 试图做“最远点采样（farthest-point sampling）”：采样 `numPoints×4` 个候选点，每次选离已选点集最近距离最大的候选（`WorldGenerator.cs:91-138`）。随后 `GrowAsteroid` 从种子瓦片做随机递归生长（`WorldGenerator.cs:150-166`）：

```csharp
int minSize = asteroidInfo.AsteroidSize - 5;   // 5
int maxSize = asteroidInfo.AsteroidSize + 5;   // 15
foreach (Tile neighbor in tile.GetNeighbours(false, true))   // 上下左右的 4~6 邻
    if (depth < maxSize && !currentAsteroid.Contains(neighbor) && neighbor.Furniture == null
        && Random.value < (float)minSize / depth)
        GrowAsteroid(neighbor, depth + 1);
```

即生长概率约为 `5/depth`（深度 1 为 1.0，深度 5 为 1.0，深度 6 为 0.83…深度 15 降到 0.33），最大深度 15；递归没有显式 `visited` 之外的锁定，但 `currentAsteroid` 集合充当 visited。生成出的瓦片集合再由 `PlaceAsteroidChunk` 落盘（`WorldGenerator.cs:168-208`）：只有当“已生成的同一小行星邻居数 ≥ `NeededNeighbors=3`”时才把该瓦片设为 `TileType.Empty`（小行星地面就是“空”瓦片）并放 `astro_wall` 家具；以 `ResourceChance=0.15` 概率按权重（raw_iron 30 / raw_copper 20 / ice 15 / raw_uranium 35）给该墙的 `Parameters["ore_type"]` 与 `["source_type"]` 赋值。玩家用矿镐/采矿指令（`OrderAction type="Mine"`）采矿靠 `OreMine_CreateMiningJob` / `OreMine_OreMined`（`Furniture.lua:634-670`）：`OreMine_OreMined` 按 `ore_type` 在瓦片上放 10 个矿石库存，再 `job.buildable.Deconstruct()`。

需要特别指出：`GeneratePoints` 内层循环写成了 `for (int k = 0; i < finalPoints.Count; k++)`（`WorldGenerator.cs:116`），把外层循环变量 `i` 当成了内层条件；当 `i≥1` 时 `i < finalPoints.Count` 恒为假（因为 `finalPoints.Count == i`），循环体一次都不执行，`closestDistance` 保持 `Infinity`，于是每次都选中 `workingPoints[0]`。结果是“最远点采样”退化为“按顺序取第一个候选”，种子点并不均匀——这是世界生成质量的真实缺陷（见第 12 章）。

### 3.2 瓦片、房间与“气密性”

地图是稠密三维数组 `Tile[,,] tiles`（`World.cs:41`），每个 `Tile`（`Assets/Scripts/Models/Buildable/Tile.cs`）保存坐标 `X/Y/Z`、`TileType Type`、`Room Room`、`Furniture Furniture`、`Inventory Inventory`、`List<Character> Characters`、`Dictionary<string, Utility> Utilities`（按类型键）、`HashSet<Furniture> ReservedAsWorkSpotBy`、`HashSet<Job> PendingBuildJobs`。`World.FillTilesArray` 给每个瓦片设 `Room = RoomManager.OutsideRoom`（`World.cs:473-488`）——房间 0 是“室外”。

房间检测（`Assets/Scripts/Models/Area/RoomManager.cs:456-556` `ActualFloodFill`）本质是 BFS 泛洪：

- 从 `sourceTile` 出发，仅当 `sourceTile.Room == oldRoom` 才继续；`sourceTile.Furniture != null && RoomEnclosure` 时返回（墙/门阻断）。
- 用 `Queue<Tile>` 做 BFS，邻接取 `currentTile.GetNeighbours(false, true)`（四邻 + 垂直邻，`Tile.cs:367-399`、`401-423`）。
- 邻接 `null` 或 `neighborTile.HasClearLineToBottom()`（当前是 Empty 类型且向下直到 z 底都是 Empty，`Tile.cs:473-488`）即认为“连通到太空”，立刻 `connectedToSpace = true` 终止，并把已找到的瓦片全部 `ReturnTilesToOutsideRoom()` 归还室外房间（`RoomManager.cs:506-538`）。这就是气密判定：只有被 `EnclosesRooms=true` 的家具（墙、门、气闸门、气泵、通风口）完全包围且不与任何“通向底部的空瓦片”相连的区域才算室内房间。
- 穿墙条件：`neighborTile.Furniture == null || neighborTile.Furniture.RoomEnclosure == false`（`RoomManager.cs:523`），即只能穿过非封闭家具。
- 房间拆分/合并：在封闭家具放置（`FurnitureManager.PlaceFurniture` 中 `if (doRoomFloodFill && furniture.RoomEnclosure) DoRoomFloodFill(tile, true)`，`FurnitureManager.cs:88-93`）或瓦片类型改变（`Tile.SetTileType`，`Tile.cs:156-183`，新类型为 Empty 时 `splitting=false`）时触发；拆开后 `oldRoom` 被移除，对新房间按旧房瓦片占比 `ratio = newRoom.TileCount / (sizeOfOldRoom - 1)` 搬运气体（`RoomManager.cs:547-549`，`AtmosphereUtils.MovePercentageOfAtmosphere`，`AtmosphereUtils.cs:37-45`），防止拆分丢气。

`Room`（`Assets/Scripts/Models/Area/Room.cs`）持有 `List<Tile> tiles`、`AtmosphereComponent Atmosphere`、`Dictionary<string, RoomBehavior> RoomBehaviors`；`GetGasPressure(gas) = Atmosphere.GetGasAmount(gas) / TileCount`（`Room.cs:53-61`，室外房恒为 0）。`FindExits()` 扫描房间内瓦片的邻居中带 `Furniture.IsExit()` 的家具（`RoomEnclosure && MovementCost > 0`，`Furniture.cs:604-612`），`GetNeighbours()` 基于出口找相邻房间，供 `Path_RoomGraph` 构造房间图（`Room.cs:126-174`）。

### 3.3 气体模型（AtmosphereComponent）

`Assets/Scripts/Models/Area/AtmosphereComponent.cs` 用 `Dictionary<string, float> gasses` 存每种气体总量、标量 `TotalGas` 与 `ThermalEnergy`（内能，单位近似“气体量×K”）。核心不变量：温度 `T = ThermalEnergy / TotalGas`（`AtmosphereComponent.cs:202-211`）；`CreateGas(name, amount, T)` 同时加 `amount*T` 内能（`92-103`）；`MoveGasTo(dest, amount)` 按各组分占比 `amount * GetGasFraction(name)` 搬运并同步搬运 `amount * 当前温度` 的内能（`145-176`）；`DestroyGas` 按比例销毁并扣内能（`109-124`）；`ChangeGas` 在存量归零时从字典移除该键并把 `TotalGas` 扣回，避免浮点负值残留（`232-249`）。单位约定上，`Room` 是“房间总量”，压力是“总量/瓦片数”，因此 `CreateGas` 在 Lua 中调用时传的是 `gasAmount / room.TileCount`。

最初世界气体来自起始区域存档的 `Rooms` 数组（`DefaultStartArea.sav` 截断示例：房间 0 `{"O2":2.6,"N2":10.4}`，共 7 个有气房间，`Assets/StreamingAssets/WorldGen/DefaultStartArea.sav:1-34`）。

气体交换有三条路径：
1. **门/气闸泄漏**（Lua 每慢更新）：`OnUpdate_Leak_Door` → `furniture.Tile.EqualiseGas(deltaTime * 10.0 * (openness + 0.1))`；气闸门 `OnUpdate_Leak_Airlock` → `deltaTime * 10.0 * openness`（`Furniture.lua:124-130`）。注意参数名虽叫 `leakFactor`，但实际被 `RoomManager.EqualiseGasByTile(tile, float leakFactor)` 当作“本次最多移动的气体量”传给 `EqualizeRooms` 的 `maxGasToMove`（`RoomManager.cs:171-194`、`AtmosphereUtils.cs:16-35`）。`EqualizeRooms` 计算两房平衡目标压力 `targetPressure = (gas1+gas2)/(tiles1+tiles2)`，需移动量 `gasNeededForTargetPressure = (highPressure - targetPressure) * highPressureRoom.TileCount`，取 `min(maxGasToMove, gasNeededForTargetPressure)`，从高压房 `MoveGasTo` 低压房；若 `room2.IsOutsideRoom()` 则强制把它当低压房。
2. **气泵（air_pump）**：`AirPump_OnUpdate`（`Furniture.lua:484-530`）按家具朝向（南北或东西）找 `sourceRoom/targetRoom`，当 `sourcePressure > source_pressure_limit` 且 `targetPressure < target_pressure_limit` 时每秒搬 `gas_throughput * deltaTime`（默认 `gas_throughput=1`、`source_pressure_limit=0`、`target_pressure_limit=1`，`Furniture.xml:891-937`）。
3. **通风口（vent）**：`Vent_OnUpdate` → `Tile.EqualiseGas(deltaTime * gas_throughput * openness)`（`Furniture.lua:560-563`，默认 `gas_throughput=0.5`，`Furniture.xml:939-987`）。

此外 `GasConnection` 组件（`Assets/Scripts/Models/Buildable/Components/GasConnection.cs:58-104`）让家具向所在房间持续产生/消耗指定气体，例如 `oxygen_generator` 以 `O2 rate=0.032, N2 rate=0.128`（上限 0.2/0.8）每秒产气，效率取自 `pow_efficiency` 参数，即受供电影响（`Furniture.xml:199-276`）。

气闸门（airlock_door）的气密逻辑写在 Lua `IsEnterable_AirlockDoor`（`Furniture.lua:46-111`）：压力锁未开启时按普通门处理；开启后比较两侧房间压力（容差 0.005），若该门由 `airlock` RoomBehavior 控制，则压差超限时调用 `insideRoom.RoomBehaviors["roombehavior_airlock"].CallEventAction("PumpIn"/"PumpOut", outsidePressure)` 驱动气泵，直到两侧压力相等且门全开才放行（`ENTERABILITY_YES=0`，`ENTERABILITY_SOON=2`，`ENTERABILITY_NO=1`）。`RoomBehavior.xml:3-21` 定义 airlock 需要 2 个 `Pressure Door`、1 个 `air_pump`、面积 ≥3 格；`RoomBehavior.lua:33-71` 负责设置每个气泵的参数。

### 3.4 温度扩散模型

`Assets/Scripts/Models/Area/TemperatureDiffusion.cs` 是房间级（而非瓦片级）传热模型：

- 数据结构：`Dictionary<Room, Dictionary<Room, float>> diffusion`，即邻接稀疏“热导矩阵”（只记录通过 `RoomEnclosure` 家具相邻的房间对）；`List<Furniture> sinksAndSources` 热源列表；`bool recomputeOnNextUpdate` 脏标记（`TemperatureDiffusion.cs:21-23`）。
- 监听 `FurnitureManager.Created`，对 `RoomEnclosure` 家具订阅 `Removed`，任何封闭家具增删只置 `recomputeOnNextUpdate = true`（`131-143`）；下次 `UpdateTemperature` 时 `RecomputeDiffusion()` 以 `O(W·H·D)` 扫描所有瓦片，找出封闭家具，对四个方向调用 `AddDiffusionFromSource`（`145-179`）。
- 传递系数：`diffusivity = wall.Parameters["thermal_diffusivity"]`（墙 `steel_wall` 为 0.1、门 0.2、气闸门 0.15、通风口 1，见 `Furniture.xml:27-29`、`96-100`、`168-173`、`970-973`）；正对相邻房间系数 `0.5×diffusivity`，斜角 0.25（与室外相连时进一步降为 0.02 / 0.01）（`TemperatureDiffusion.cs:190-207`）。
- 每 tick 传热公式（`TemperatureDiffusion.cs:240-252`）：

```
temperatureDifference = T(r1) - T(r2)
若 > 0:
  energyTransfer = k[r1][r2] · ΔT · sqrt(P1) · sqrt(P2) · deltaTime
  r1.ChangeEnergy(-energyTransfer); r2.ChangeEnergy(+energyTransfer)
```

其中 `P = room.GetGasPressure()`（总气体量/瓦片数），即真空/低压房间几乎不导热，这与太空设定契合。`ChangeEnergy` 用 `Mathf.Max(-ThermalEnergy, amount)` 防止内能变负（`AtmosphereComponent.cs:226-229`）。
- 热源：`Heater_InstallAction`/`Rtg_InstallAction` 把家具注册进 `sinksAndSources`（`Furniture.lua:430-441`、`681-690`）；`GenerateHeatFromFurniture` 计算 `efficiency = clamp01(pressure / pressure_threshold)`、`energyChangePerSecond = base_heating × efficiency`、`energyChange = energyChangePerSecond × deltaTime`（`TemperatureDiffusion.cs:255-271`）。`heater` 参数 `base_heating=50, pressure_threshold=0.5`，`rtg` 为 `500/0.2`（`Furniture.xml:698-701`、`1154-1157`），且 rtg 的 `OnUpdateTemperature` 事件在 XML 中声明但代码中未见有地方 `Trigger("OnUpdateTemperature")` [推断：未接线的钩子]。

## 4. 实体、AI 与任务系统

### 4.1 实体表示

没有 ECS/ID 池：所有实体是普通 C# 引用对象，由各 `XxxManager` 用 `List<T>` 或 `Dictionary<string, List<T>>` 持有（`CharacterManager.characters` 是公开 `List<Character>`，`FurnitureManager.furnitures` 私有 `List<Furniture>`，`InventoryManager.Inventories` 为 `Dictionary<string, List<Inventory>>` 按类型索引）。对象身份=引用身份；`Tile`、`Character` 等含位置字段，但房间/房间图/角色之间没有持久化数值 ID（`Room.ID` 是 `RoomManager` 中 `List<Room>` 的下标，`RoomManager.cs:117-120`，房间增删后下标会变——存档里 `RoomID` 依赖恢复顺序）。所有可脚本访问的类标 `[MoonSharpUserData]`。

### 4.2 角色：状态机 + 需求 + 属性

`Character`（`Assets/Scripts/Models/Character/Character.cs`）实现 `IUpdatable`，每个未暂停帧走 `EveryFrameUpdate`（`Character.cs:326-364`）：

1. 先跑 `globalStates`（当前只有 `NeedState`），可以中断/排队新状态（`Character.cs:104-107`）。
2. 若 `state == null`：优先 `stateQueue.Dequeue()`；否则 `World.Current.jobQueue.GetJob(this)` 拿一个可做任务→`new JobState(this, job)`；否则 `new IdleState(this)`（`Character.cs:334-354`）。
3. `state.Update(deltaTime)`，`animation.Update(deltaTime)`，触发 `OnCharacterChanged` 给表现层。

`State` 是链表式状态机基类（`State.cs:14-61`）：每个状态持有 `NextState`，`Finished()` 时 `character.SetState(NextState)`；`Interrupt()` 递归中断链。具体状态：

| 状态 | 文件 | 行为 |
|---|---|---|
| `JobState` | `Assets/Scripts/State/JobState.cs:34-87` | 材料不足→`HaulState`；不在工作点→寻路并 `MoveState`；否则 `Job.DoWork(deltaTime)` |
| `HaulState` | `Assets/Scripts/State/HaulState.cs:37-145` | 子动作 `DumpMaterial/FindMaterial/PickupMaterial/DeliverMaterial/DropOffmaterial`，用 `NextAction()` 决策；找库存走 `InventoryManager.GetPathToClosestInventoryOfType`，先 `inv.Claim(character, amount)` 预定，再 `MoveState` |
| `MoveState` | `Assets/Scripts/State/MoveState.cs:36-102` | 按 `MovementSpeed / nextTile.MovementCost * deltaTime` 推进；门返回 `Enterability.Soon` 时原地等待（`38-45`），墙 `Never` 时放弃（`83-95`）；支持跳格（overshoot 余量，`62-82`） |
| `IdleState` | `Assets/Scripts/State/IdleState.cs:30-51` | 每隔 0.2~2 秒随机走一格 |
| `DumpState` | `Assets/Scripts/State/DumpState.cs:22-54` | 把多余库存放到当前格或寻路找可堆叠格 |
| `NeedState` | `Assets/Scripts/State/NeedState.cs:19-47` | 每帧推进所有 `Need.Update`，并在阈值上尝试排 `JobState`（但实现有缺陷，见第 12 章） |

角色属性：6 项 `Stat`（Strength/Dexterity/Constitution/Intelligence/Wisdom/Charisma，`Stats.xml`），创建时每项 `Random.Range(1, 20)`（`Character.cs:560-575`）；`UseStats()` 推出移动速度 `speed = baseSpeed + 0.3·baseSpeed·(Dexterity-10)/10`（`baseSpeed=5`，即 5±30%）与生命值 `50 + Constitution×5`（`Character.cs:580-587`）。需求 `Need`（`Models/Job/Need.cs`）是 XML 原型：`GrowthRate`、`RestoreNeedFurnitureType`、`RestoreNeedTime`、`RestoreNeedAmount`、`Damage`、`CompleteOnFail`、`HighToLow`、`Action`（`Need.xml:3-24`）。`Need.Amount` 被 `Clamp(0,100)`；`Update` 默认 `Amount += GrowthRate*deltaTime`，若注册了 `OnUpdate` Lua 则改由 Lua 驱动；并按 `Amount==100 / >90 / >75 / >50` 触发 `OnEmptyNeed / OnSevereNeed / OnCriticalNeed / OnModerateNeed` 事件（`Need.cs:101-144`）。氧气需求由 Lua `OnUpdate_Oxygen` 实现（`Need.lua:8-14`）：所在瓦片 `GetGasPressure("O2") < 0.15` 时按 `(0.3 - 0.3·p·5)·dt` 增加“需氧量”，否则减少。`Tile.GetGasPressure(gas)` 在 `Room==null` 时退化取四个邻居中最低的房间压力，否则取 `Room.GetGasPressure`（`Tile.cs:311-345`）。

寻路与工作点：`World.ReserveTileAsWorkSpot` 把家具的工作点瓦片加入 `ReservedAsWorkSpotBy`，避免别的建筑占位（`World.cs:215-233`，`Furniture.IsValidPosition` 也会检查 `IsReservedWorkSpot()`，`Furniture.cs:1368-1372`）。

### 4.3 任务（Job）与优先队列（JobQueue）

`Job`（`Models/Job/Job.cs`）字段：`tile`（目标瓦片）、`buildablePrototype`（施工任务要放置的家具原型）、`buildable`（拥有该任务的家具）、`canTakeFromStockpile`、`adjacent`（工作点可在相邻格）、`acceptsAny`（任一材料满足即可）、`JobTime/jobTimeRequired`、`jobRepeats`、`RequestedItems`（`Dictionary<string, RequestedItem>`，最小/最大数量）、`DeliveredItems`（`Dictionary<string, Inventory>`）、`IsNeed`、`Critical`、`Text` 描述、`Priority`。`JobPriority` 枚举只有三档：`High=0, Medium=1, Low=2`（`Job.cs:153-158`）。

`JobQueue`（`Models/Job/JobQueue.cs`）三容器：

- `SortedList<Job.JobPriority, Job> jobQueue`，比较器 `new DuplicateKeyComparer<Job.JobPriority>(true)`（`JobQueue.cs:22`）。`DuplicateKeyComparer` 在键相等时返回 `-1`（`equalValueAtEnd=true` 时），使同优先级任务在 `SortedList` 中作为“键更小”插到同组前面（`DuplicateKeyComparer.cs:20-37`）；由于枚举升序即 High→Low，`Values[0]` 总是最高优先级队首。
- `Dictionary<string, List<Job>> jobsWaitingForInventory`：按缺失物品类型（`"*"` 表示 acceptsAny）挂起。
- `Queue<Job> unreachableJobs`：当前不可达任务，待 `FurnitureManager.OnRemoved` 等事件后 `ReevaluateReachability` 重新入队（`JobQueue.cs:195-207`，`FurnitureManager.cs:227-235`）。

入队逻辑 `Enqueue(Job)`（`JobQueue.cs:47-94`）：`JobTime<0` 直接 `DoWork(0)` 立即完成；若 `RequestedItems` 非空且 `GetFirstFulfillableInventoryRequirement()==null` 则进等待表；若目标瓦片 `IsReachableFromAnyNeighbor(true)==false` 或所有角色都在 `CharsCantReach` 则进 unreachable；否则 `jobQueue.Add(Priority, job)`。库存新增时 `InventoryManager.InventoryCreated` 事件触发 `ReevaluateWaitingQueue(inv)` 把等待任务重新 `Enqueue`（`JobQueue.cs:26`、`231-264`）。

取任务 `GetJob(Character)`（`JobQueue.cs:114-153`）按优先级线性扫描，命中条件为“库存可满足 + 瓦片可从邻格到达 + 该角色未在 `CharsCantReach` + 需要材料时角色能走到库存”。这是 O(n) 扫描且会 `RemoveAt(i)` 后 `continue`（未重新插入，见第 12 章）。

工作执行 `Job.DoWork(float workTime)`（`Job.cs:284-334`）：先触发 `OnJobWorked` 与 `jobWorkedLua` 回调；若 `MaterialNeedsMet()` 为假直接返回（不计工时）；否则 `JobTime -= workTime`，归零时调用 `jobCompletedLua` 与 `OnJobCompleted`，非重复任务触发 `OnJobStopped`，重复任务则 `JobTime += jobTimeRequired`。`MaterialNeedsMet` 依据 `acceptsAny` 走 `HasAnyMaterial` 或 `HasAllMaterial`（`Job.cs:362-375`）。

任务来源有三类：(1) 玩家建造/拆除/卸载订单 `OrderAction`（`Build.cs`、`Deconstruct.cs`、`Uninstall.cs`、`Mine.cs`，通过 `[OrderActionName]` 反射注册，`OrderAction.cs:37-60`、`88-109`）；(2) 家具自身的 Lua `OnUpdate` 周期性地用 `Job.__new(...)` 创建任务并经 `furniture.Jobs.Add(job)`（即 `BuildableJobs.Add` → `World.Current.jobQueue.Enqueue(job)`，`BuildableJobs.cs:175-186`），例如 `Stockpile_UpdateAction`（`Furniture.lua:160-237`）、`MiningDroneStation_UpdateAction`（`252-290`）、`MetalSmelter_UpdateAction`（`306-363`）；(3) 工坊组件 `Workshop.HaulingJobForInputs` 与需求系统（未生效）。`BuildableJobs` 还负责 `PauseAll/ResumeAll`：家具失去电力 `IsOperating==false` 时 `Jobs.PauseAll()` 把 activeJobs 移入 pausedJobs 并 `CancelJob`，恢复时 `ResumeAll` 重新入队（`Furniture.cs:535-548`、`BuildableJobs.cs:204-232`）。

### 4.4 寻路：两级图（房间图 + 瓦片图）

`Path_TileGraph`（`Pathfinding/Path_TileGraph.cs`）给每个瓦片建一个 `Path_Node<Tile>`，对 8 邻域 + 垂直邻中 `PathfindingCost > 0` 且 `IsClippingCorner == false` 的邻居建边，边权=目标瓦片 `PathfindingCost`（`71-101`）。`PathfindingCost` 公式（`Tile.cs:88-108`）：

```
cost = TileType.PathfindingWeight × TileType.BaseMovementCost × Furniture.PathfindingWeight × Furniture.MovementCost
       + TileType.PathfindingModifier + Furniture.PathfindingModifier
```

任一项为 0 时返回 0（不可通行）。`MovementCost = Type.BaseMovementCost × MovementModifier × (Furniture?.MovementCost ?? 1)`（`Tile.cs:122-130`）。`Path_RoomGraph` 给每个房间建节点，边权固定 1；连向室外房间的边权设为 10，“avoid needlessly leaving the base”（`Path_RoomGraph.cs:55-110`）。两张图都在 `World` 上惰性缓存：瓦片类型变化时只重建该瓦片及 `t.Down()` 的边（`World.cs:589-603`、`Path_TileGraph.cs:57-69`）；家具创建时若 `MovementCost != 1` 才重建该瓦片邻域（`World.cs:560-575`）；房间增删直接令 `roomGraph = null`（`World.cs:449-450`）。

`Pathfinder`（`Pathfinding/Pathfinder.cs`）提供两级策略：找库存/家具先做房间级 A*（`RoomPath_AStar`），得到目的房间后在该房间内枚举候选库存/家具，取离最后一个出口最近的，再做瓦片级 A*（`Pathfinder.cs:74-135`、`200-236`）；房间图失败时回退到 Dijkstra 瓦片搜索。`Path_AStar` 是标准 A*（`Path_AStar.cs:36-135`），启发式可选 `ManhattanDistance`、`DefaultDistanceHeuristic` 或 `DijkstraDistance`（返回 0，`Pathfinder.cs:250-290`）；边代价为 `neighbor.PathfindingCost × Dist_between(current, neighbor)`，其中 `Dist_between` 对正交=1、对角=1.414、垂直=1（`Path_AStar.cs:110`、`208-236`）。`GoalTileEvaluator(goalTile, adjacent)` 支持“相邻格即可”（`Pathfinder.cs:302-346`）。`Pathfinding/Cache.cs` 实现了一个容量 20 的 LRU 路径缓存，但全库没有任何调用点（仅在自身文件内引用）[归纳：未接入]。

### 4.5 端到端调用链（示例：玩家下令建一堵墙）

1. **输入**：`MouseController.Update()`（由 `TimeManager.EveryFrameNotModal` 每帧驱动，`MouseController.cs:61`、`120-140`）检测拖拽/点击，调用 `BuildModeController.DoBuild(tile)`（`MouseController.cs:432-449`）。
2. **建造订单**：`BuildModeController.DoBuild` 的 `BuildMode.FURNITURE` 分支校验 `FurnitureManager.IsPlacementValid`、`IsWorkSpotClear`、`DoesFurnitureBuildJobOverlapExistingBuildJob`（`BuildModeController.cs:134-146`），取 `steel_wall` 原型的 `OrderAction<Build>` 生成 `Job`（`Build.cs:54-72`：`JobTime=1`、请求 `steel_plate×5`、`Priority=High`），挂 `job.OnJobCompleted += FurnitureManager.ConstructJobCompleted`，给每个占用瓦片登记 `PendingBuildJobs`，`World.Current.jobQueue.Enqueue(job)`，并 `ReserveTileAsWorkSpot`（`BuildModeController.cs:163-221`）。
3. **派工**：某个角色 `EveryFrameUpdate` → `jobQueue.GetJob(character)` 找到该 High 任务并 `SetState(new JobState(character, job))`（`Character.cs:343-347`）。
4. **备料与运输**：`JobState.Update` 发现材料未齐 → `SetState(new HaulState(...))`（`JobState.cs:44-55`）→ `HaulState.FindMaterial` 调 `InventoryManager.GetPathToClosestInventoryOfType("steel_plate", ...)` → `inv.Claim` → `MoveState` 走到库存 → `PickupMaterial` → `DeliverMaterial` 走到工地 → `DropOffmaterial` 调 `InventoryManager.PlaceInventory(Job, character)` 计入 `job.DeliveredItems` 并 `Job.DoWork(0)`（`HaulState.cs:50-106`）。
5. **施工**：`JobState` 材料齐且到点后每帧 `Job.DoWork(deltaTime)` 扣 `JobTime`（`JobState.cs:85`）；墙体 `MovementCost=0`、`adjacent=false`，角色需站在相邻的可进入格。
6. **完工**：`DoWork` 触发 `OnJobCompleted` → `FurnitureManager.ConstructJobCompleted` → `UnreserveTileAsWorkSpot` → `PlaceFurniture(furn, tile)`（`FurnitureManager.cs:106-121`）→ `Furniture.PlaceInstance` 克隆原型、`tile.PlaceFurniture` 占格、`BuildableComponent.Initialize`、触发 Lua `OnInstall`（`Furniture.cs:427-483`）。
7. **模拟状态变化**：`PlaceFurniture` 因 `RoomEnclosure==true` 调 `RoomManager.DoRoomFloodFill(tile, true)` 拆分房间并按比例分气、`jobQueue.ReevaluateReachability()`（`FurnitureManager.cs:88-93`）；`World.OnFurnitureCreated` 因 `MovementCost!=1` 局部重建寻路图（`World.cs:560-575`）；`FurnitureManager.Created` 事件让 `TemperatureDiffusion` 置脏（`TemperatureDiffusion.cs:131-138`），下次定频 tick 重算扩散矩阵；`FurnitureManager.Created` 也驱动 `FurnitureSpriteController.OnCreated` 建 GameObject 并绑定 `Changed`（`FurnitureSpriteController.cs:123-204`）。
8. **渲染/存档**：新墙 `Changed` 时 Sprite 按邻居后缀（`N/E/S/W` + 对角组合，如 `steel_wall_NESWnesw`）选图（`FurnitureSpriteController.cs:75-112`、`206-253`）；后续自动存档通过 `World.ToJson()` 把 `Tiles/Furnitures/Rooms/...` 写入 JSON（`World.cs:308-329`）。

## 5. 宏观系统

原版 Project Porcupine 的“宏观层”非常薄，与其定位（基地建设骨架）一致：

- **剧本化事件**：`GameEvent`（`Models/Events/GameEvent.cs`）由 XML 定义 `Precondition`/`OnExecute`/`Repeats`，每帧由 `GameEventManager.Update` 调用 Lua 前置条件，全部返回 1 才执行（`GameEvent.cs:95-109`）。目前只有 `NewCrewMember` 一个事件：`Precondition_Event_NewCrewMember` 累加 `gameEvent.Timer`，≥30 秒时归零并放行，`Execute_Event_NewCrewMember` 在世界中央 `CharacterManager.Create(tile)` 生成一名新船员（`GameEvents.xml:3-7`、`GameEvent.lua:8-21`）。`GameEventManager` 构造时只克隆 `PrototypeManager.GameEvent[0]`（`GameEventManager.cs:19-25`）——多事件剧本不可用。
- **随机新闻**：`HeadlineGenerator` 用 `Scheduler` 每 50~100 秒随机抽取 `Headlines.xml` 的 9 条文本之一发 `UpdatedHeadline` 事件（`HeadlineGenerator.cs:15-88`）。
- **定时调度器**：`Scheduler`（`Models/Scheduler/Scheduler.cs`）基于 `EveryFrameUnpaused` 的计时事件表，支持冷却、重复次数、无限重复、Lua/C# 回调、JSON 存档（`Scheduler.cs:164-184`、`194-233`）；被自动存档（`AutosaveManager.cs:42`）、新闻、贸易飞船评估（`TradeController.cs:126`）等使用。`ScheduledEvent.Update` 用 `while (TimeToWait <= 0) { Fire(); TimeToWait += Cooldown; }` 支持大 deltaTime 下多次触发（`ScheduledEvent.cs:223-232`）。
- **贸易**：`TraderPrototype` 定义潜在名称、货币余额范围（`MinCurrencyBalance/MaxCurrencyBalance`）、买卖价差倍率 `Min/MaxSaleMarginMultiplier`、潜在库存及 `rarity`（`TraderPrototype.cs:16-75`、`Trader.xml:3-52`）；`LandingPad_Test_CallTradeShip` 触发 `TradeController.CallTradeShipTest`（`Furniture.lua:425-428`），属于开发期演示功能，`TraderShipController` 仅 85 行。
- **飞船**：`Ship` 原型在 `Ships.xml` 用二维网格描述到港后展开的瓦片/家具布局；`ShipManager.AddShip` 创建飞船，`Ship.Update` 以 5 格/秒飞向泊位，到港 `BerthShip` → `UnwrapAtBerth()` 把飞船格子 `SetTileType` 并 `PlaceFurniture` 进世界，离港 `Wrap()` 反向清空（`Ship.cs:256-333`、`ShipManager.cs:49-55`、`Ships.xml`）。这是“把模板结构瞬间写入世界”的少见设计。
- **任务/任务链（Quest）**：`Quest`/`QuestGoal`/`QuestReward` 有 XML 原型与 Lua 完成判定（`Quest.xml`、`QuestGoal.cs:13-39`）；但 `QuestController` 在 `WorldController.Start()` 被创建后，全库没有任何地方调用其 `Update`（`QuestController.cs:27`），属于未接线功能。
- **货币与生命**：`Wallet`/`Currency` 支持多币种余额；`HealthSystem` 支持 `IsInvincible/IsHealable/IsRevivable/CanOverheal` 标志、`DamageEntity` 与事件（`HealthSystem.cs:22-98`、`117-127`），角色用 `Constitution` 决定最大生命，但目前没有战斗/死亡系统，空需求 `DefaultEmptyNeed` 仅留 TODO（`Need.cs:221-225`）。

[归纳] 与 WorldBox 类“宏观历史演化”不同，本项目没有国家/文明/文化/宗教/人口统计/外交/战争等系统；它的“宏观”只是事件—调度—新闻—贸易/飞船的脚手架，其价值在于展示了“宏观事件如何通过 Scheduler 与 Lua 回调挂到微观世界上”，而非宏观规则本身。

## 6. 关键数据模型与数据结构

### 6.1 字段表（一）：`Tile`（`Assets/Scripts/Models/Buildable/Tile.cs`）

| 字段/属性 | 类型 | 布局/语义 | 备注 |
|---|---|---|---|
| `type` | `TileType` | 瓦片类型原型引用，默认 `TileType.Empty` | 引用共享原型，不存字符串（`Tile.cs:31`） |
| `X,Y,Z` | `int` | 三维坐标（Z 为层，`Down()` 为 Z+1） | `Tile.cs:114-118`、`510-518` |
| `Room` | `Room` | 所属房间引用，室外=`OutsideRoom` | 拆分时可能暂为 null（`Tile.cs:70`） |
| `Furniture` | `Furniture` | 该瓦片上的家具（多格家具每格都指同一实例） | `Tile.cs:75`、`206-229` |
| `Inventory` | `Inventory` | 单格“散落物/堆叠” | `Tile.cs:68`、`263-301` |
| `Characters` | `List<Character>` | 当前站在该格的角色 | `Tile.cs:43`、`72` |
| `Utilities` | `Dictionary<string, Utility>` | 按 utility.Type 键，一格可叠多种管线 | `Tile.cs:45`、`81` |
| `ReservedAsWorkSpotBy` | `HashSet<Furniture>` | 被哪些家具预留为工作点 | `Tile.cs:46`、`65` |
| `PendingBuildJobs` | `HashSet<Job>` | 待建任务占位防冲突（作者自评“terrible way”，`Tile.cs:110-112`） | `Tile.cs:47` |
| `WalkCount` | `int` | 被踩踏次数，用于地面磨损贴图（≥10/≥30） | `Tile.cs:78`、`560-570` |
| `MovementModifier` | `float` | 移动代价修正，默认 1 | `Tile.cs:120` |
| `TileChanged`/`TileTypeChanged` | `event Action<Tile>` | 视图与寻路图订阅 | `Tile.cs:51-54` |

### 6.2 字段表（二）：`Job`（`Assets/Scripts/Models/Job/Job.cs`）

| 字段/属性 | 类型 | 语义 |
|---|---|---|
| `tile` | `Tile` | 工作目标瓦片（可为 null，如需求任务） |
| `buildablePrototype` | `IBuildable` | 施工任务完成后要放置的原型（家具/管线） |
| `buildable` | `IBuildable` | 拥有该任务的已放置家具（Lua 脚本通过 `job.buildable` 访问） |
| `RequestedItems` | `Dictionary<string, RequestedItem>` | 类型→需求（Min/Max 数量），`RequestedItem.cs:64-82` |
| `DeliveredItems` | `Dictionary<string, Inventory>` | 类型→已送达的库存堆 |
| `acceptsAny` | `bool` | 任一需求满足即可（仓储用） |
| `adjacent` | `bool` | 可在相邻格执行（拆除/卸载为 true） |
| `canTakeFromStockpile` | `bool` | 是否允许从带 `Storage` 标签的家具上取货 |
| `JobTime` / `jobTimeRequired` | `float` | 剩余/总工时（秒·效率） |
| `jobRepeats` | `bool` | 完成后重置 `JobTime += jobTimeRequired` |
| `Priority` | `JobPriority` | High/Medium/Low |
| `IsNeed` / `Critical` | `bool` | 需求类任务标记（中止后不重新入队） |
| `CharsCantReach` | `List<Character>` | 记录到不了此任务的角色，避免反复尝试 |
| `OrderName` | `string` | 创建该任务的订单名（去重用） |
| `OnJobCompleted`/`OnJobStopped`/`OnJobWorked` | `event Action<Job>` | 完成/中止/工作回调 + Lua 回调名列表 |

### 6.3 容器选型与内存布局分析

- **稠密三维数组** `Tile[,,]`：O(1) 坐标索引，遍历按 x→y→z（`World.TilesToJson` 与 `TemperatureDiffusion.RecomputeDiffusion` 都三重循环），简单直接；代价是空世界也分配全部 `Tile` 对象（100×100×5=5 万对象），每格还带 3 个集合（`Characters`、`Utilities`、`ReservedAsWorkSpotBy`、`PendingBuildJobs` 共 4 个）——AoS 对象指针多、缓存不友好 [归纳]。对 100×100 级别可接受，对 WorldBox 级大地图需要改为区块/结构数组。
- **`Dictionary<string, float> gasses`**：气体种类开放（O2/N2/未来可扩展），按名查询；每房间每次传热都要 `GetFraction` 遍历字典键（`AtmosphereComponent.cs:170-175`），组分多时开销上升；小世界可接受。
- **`Dictionary<Room, Dictionary<Room, float>> diffusion`**：房间邻接稀疏矩阵，重算 O(瓦片数)，更新 O(邻接房间数)；因 Room 无稳定 ID，用对象引用作键。
- **`SortedList<JobPriority, Job>` + `DuplicateKeyComparer`**：`SortedList` 底层是数组，插入 O(n) 但枚举有序；比较器把相等键视作“小于”使同优先级按 LIFO 近似（`DuplicateKeyComparer.cs:20-37`）；`RemoveAt(i)` 亦 O(n)，且 `Reverse()` 后再 `Enqueue` 并不能保证顺序恢复（`JobQueue.cs:266-271`）[归纳]。
- **`Parameter`（`Models/Functions/Parameter.cs`）**：统一的“字符串值 + 子字典”树，所有数值/布尔都存字符串、按需 `ToFloat/ToInt/ToBool` 转换（`Parameter.cs:18-25`、`160-211`）；索引器 `par["key"]` 访问不存在键时自动新建空参数并插入（`78-95`），这方便了 Lua 脚本但不报错也容易制造隐式字段（例如拼写错误会静默建新键）。`Parameter.ToJson()` 循环里第一项就 `return`，导致多键参数组只序列化第一个子键（`Parameter.cs:242-255`）——存档丢参数的 bug。
- **事件与回调**：C# `event Action<...>` 做 Model→View 同步；脚本回调用 `EventActions` 把“事件名→Lua 函数名列表”存 `Dictionary<string, List<string>>`（`EventAction.cs:19-24`），触发时按目标对象运行时类型名找 `FunctionsManager.Get(target.GetType().Name)` 再 `CallWithInstance`（`EventAction.cs:102-111`），这是一种“按类型路由的字符串事件总线”。

### 6.4 精炼代码：`JobQueue.GetJob` 与 `DuplicateKeyComparer`

```csharp
// Assets/Scripts/Models/Job/JobQueue.cs:114-153（节选，保留原逻辑）
public Job GetJob(Character character)
{
    if (jobQueue.Count == 0) return null;
    for (int i = 0; i < jobQueue.Count; i++)
    {
        Job job = jobQueue.Values[i];
        jobQueue.RemoveAt(i);                       // ← 取出后若不合格未放回
        if (job.IsRequiredInventoriesAvailable() && job.tile.IsReachableFromAnyNeighbor(true))
        {
            if (CharacterCantReachHelper(job, character)) { ReInsertHelper(job); continue; }
            else if ((job.RequestedItems.Count > 0) && !job.CanGetToInventory(character))
            { job.AddCharCantReach(character); ReInsertHelper(job); continue; }
            return job;
        }
        DebugLog(" - job failed requirements, test the next.");   // ← 任务在此永久丢失
    }
    return null;
}
```

## 7. 架构范式与解耦机制

### 7.1 范式占比

- **OOP + 管理器**为主：`World` 聚合各 `XxxManager`，对象互相持有引用（`Tile.Furniture`、`Furniture.Tile`），靠 C# 事件通知视图/系统。没有 ECS、没有 Actor 邮箱、没有消息总线。
- **数据驱动**：几乎所有玩法对象（家具、瓦片、管线、需求、房间行为、覆盖层、命令、商人、飞船、游戏事件）都先由 `PrototypeMap<T>` 从 XML 载入为原型（`IPrototypable.Type` + `ReadXmlPrototype(XmlReader)`，`IPrototypable.cs:11-23`），运行时 `Clone()` 出实例。`PrototypeMap.LoadPrototypes` 用 `XmlTextReader` 找 `listTag/elementTag`，逐个 `new T()` 调 `ReadXmlPrototype`，失败仅打日志并仍 `Set(prototype)`（`PrototypeMap.cs:147-190`）；`Add` 遇重名“警告+覆盖”（`124-141`）——Mod 覆盖原型就是靠这个语义。
- **脚本驱动（Lua/C#）**：行为逻辑大量下沉到 `StreamingAssets/LUA/*.lua`；`FunctionsManager` 预注册 13 个命名空间（`Furniture/Utility/RoomBehavior/Need/GameEvent/TileType/Quest/ScheduledEvent/Overlay/DevConsole/ModDialogBox/SettingsMenu/PerformanceHUD`，`FunctionsManager.cs:15-32`）。每个命名空间可叠加多个 `IFunctions` 实例（`Functions.FunctionsSets` 是 `List<IFunctions>`），`LoadScript` 按类型创建 `LuaFunctions`（MoonSharp）或 `CSharpFunctions`（Mono.CSharp 运行时编译）加入列表（`Functions.cs:36-58`），调用时按顺序找第一个声明该函数的集合（`Functions.cs:143-154`）。即“基础脚本先加载、Mod 脚本后加载；同名函数由先加载者命中”，新函数可由 Mod 追加。
- **轻量组件模式（仅家具）**：`BuildableComponent` 子类通过 `[BuildableComponentName("PowerConnection")]` 等特性标注，首次反序列化时反射扫描全程序集建立 `名称→Type` 表（`BuildableComponent.cs:304-325`），XML `<Component type="...">` 用 `XmlSerializer` 反序列化为对应子类（`108-131`），并可为 JSON 序列化（`133-155`）。现有组件：`Visuals`、`PowerConnection`、`FluidConnection`、`GasConnection`、`Workshop`（`Assets/Scripts/Models/Buildable/Components/` 目录）。每个家具实例持有 `HashSet<BuildableComponent> components`，在 `FixedFrequencyUpdate/EveryFrameUpdate` 中遍历 (`Furniture.cs:491-564`)。这是本项目最现代的架构点，相当于“可配置的迷你 ECS/ECS-lite 组件”，但只作用于家具。
- **OrderAction 策略模式**：`[OrderActionName]` 反射注册，`Furniture.ReadXmlPrototype` 把 `<OrderAction type="Build">` 反序列化进 `Dictionary<string, OrderAction> orderActions`（`Furniture.cs:789-796`），`GetOrderAction<T>()` 取用（`1198-1217`）。

### 7.2 如何避免“系统爆炸”

1. 把“对象种类 × 行为”拆成 XML 参数 + Lua 函数名：新增一种家具通常只需在 `Furniture.xml` 加原型、在 `Furniture.lua` 加几个回调函数，不改 C#（例如 `heater`、`vent`、`oxygen_compressor` 完全由 XML + Lua 实现）。
2. 把“属性/电源/流体/生产”等横切能力抽象为可复用 `BuildableComponent`，新机器多数靠组合现有组件（`oxygen_generator` = PowerConnection + FluidConnection + GasConnection + Visuals，`Furniture.xml:245-273`）。
3. 脚本访问 C# 对象通过 MoonSharp 自动映射 `[MoonSharpUserData]` 公共成员，`LuaFunctions` 构造函数里 `UserData.RegisterAssembly()` 并 `RegisterGlobal(typeof(Job))`、`typeof(Inventory)`、`typeof(World)` 等，使 Lua 能 `Job.__new(...)`、`Inventory.__new(...)`（`LuaFunctions.cs:19-47`、`Furniture.lua:190-208`）。C# 热脚本则通过 `Mono.CSharp.Evaluator` 编译后反射静态方法进 `methods` 字典（`CSharpFunctions.cs:63-114`、`182-191`）。
4. `ModUtils` 为 Lua 暴露安全小工具（Clamp、Round、日志、`GetPlugablePowerConnectionForTile`，`ModUtils.cs:16-150`）；`[MoonSharpVisible(true)]` 手动暴露 `Furniture.UpdateOnChanged`、`RoomBehavior.CallEventAction` 等私有方法给脚本（`Furniture.cs:1389-1396`、`RoomBehavior.cs:416-420`）。

### 7.3 解耦机制的局限

- 大量逻辑通过“字符串函数名”耦合（XML 里的 `functionName`、`fromFunction`、`onFire`），缺函数时运行时才报错或返回 null（如 `TileType.CanBuildHere` 找不到函数打日志后返回 false，`TileType.cs:141-156`；`Furniture.IsEnterable` 直接 `(Enterability)ret.Number` 无空检查，`Furniture.cs:619-628`）。
- 模型层仍泄漏 Unity 类型（`Vector2/3`、`Mathf`、`Time.realtimeSinceStartup` 在 `Path_AStar.cs` 中用于 `Duration`），并非纯逻辑程序集，无法在 Unity 外无头运行测试 [归纳]（Editor 测试仍需 Unity Test Runner）。
- 性能与正确性受“每帧 Lua 回调 + 每慢帧扫描”制约，例如 `Stockpile_UpdateAction` 每次调用都创建 Job，作者在注释里承认“每个家具都跑会远超所需”（`Furniture.lua:166-172`）。

## 8. 性能优化、并发与 GPU

### 8.1 已存在的优化手段

- **慢速分桶**（第 2.2 节）：把家具 `OnUpdate` 摊到 10 帧，带累计 deltaTime；仍保持约 10Hz 的规则更新。`TimeManager.ProcessUpdatables` 每帧把 `fastUpdatables` 和当前桶 `CopyTo` 新数组（`TimeManager.cs:223-250`）——每帧分配数组，是一个轻微 GC 压力点 [归纳]。
- **脏标记/惰性重算**：`TemperatureDiffusion.recomputeOnNextUpdate`（`TemperatureDiffusion.cs:23`、`131-143`、`230-233`）；`Path_TileGraph.RegenerateGraphAtTile` 只重建变化格及 8 邻居（`World.cs:589-603`）；`World.tileGraph = null` 全量失效留给下次寻路按需重建（`World.cs:205-208`）；`roomGraph` 在房间增删时置空。
- **局部通知的视图层**：SpriteController 用 `Dictionary<T, GameObject>`，只有 `Changed` 事件触发时才改 Sprite（`BaseSpriteController.cs:13-37`、`FurnitureSpriteController.cs:206-253`）；Tile 贴图变化用 `WalkCount` 阈值 10/30 且只在恰好跨越时切换（`TileSpriteController.cs:64-108`）。
- **Overlay 烘焙节流 + 颜色缓存**：`OverlayMap` 默认 5 秒（实时）或切层时才 `Bake()`（`OverlayMap.cs:370-393`），把 `Func<int,int,int,int>` 对每格求值映射为一张 `sizeX×sizeY` 的 `Texture2D`；色阶采样结果缓存在 `overlayColorMapLookup[currentOverlay][sampleX]` 避免重复 `GetPixel`（`OverlayMap.cs:470-500`）。Lua 覆盖函数 `temperatureValueAt` 对每格调用 `world.temperature.GetTemperature(...)`，按 5 秒节流、101×101 世界 ≈ 1 万次/5 秒，可接受 [归纳]。
- **精灵查找**：`FurnitureSpriteController.GetSpriteForFurniture` 对带 `LinksToNeighbour` 的家具在邻居变化时重算后缀（8 方向拼接），拼出的名字直接查 `SpriteManager` 缓存（`FurnitureSpriteController.cs:75-112`）。
- **保存异步化**：`WorldController.SaveWorld` 在主线程序列化出 `JObject worldJson = World.Current.ToJson()` 后开新线程写盘（`WorldController.cs:192-215`）——只有 JSON 文本的落盘在后台线程，`ToJson()` 本身仍在主线程，因此“减少卡顿”有限。
- **Network 低频**：电网/液网 `secondsToTick = 1.0f`，由定频 tick 调用 `Update` 节流（`PowerNetwork.cs:173-183`、`Grid.cs:162-264`）。

### 8.2 缺失与瓶颈

- 模拟完全单线程（除存档写盘线程外无 `Thread`/`Task`）；无 SIMD、无 Job System、无 Burst、无 GPU 计算（Unity 5.4 时代）。
- 寻路无缓存接入（`Cache.cs` 未用），A* 每次新建 `Dictionary/HashSet/PriorityQueue`（`Path_AStar.cs:36-135`）；角色每次寻路可能触发全图重建（`World.tileGraph==null` 时 `new Path_TileGraph(world)` 为 O(瓦片数×8)，`Path_AStar.cs:48-51`、`Path_TileGraph.cs:18-55`）。
- 房间 BFS 每次封墙/拆墙 O(该连通区域)，对大面积空旷房间最坏 O(全图)。
- 温度重算 O(W·H·D) 且对每面 `RoomEnclosure` 家具做 4 次邻接查询；`RecomputeDiffusion` 末尾还有一段空的双重 `foreach` 调试循环（`TemperatureDiffusion.cs:172-178`）。
- `Furniture.FixedFrequencyUpdate` 对每个慢更家具都遍历组件并触发 `EventActions.Trigger("OnUpdate", ...)`，即使该家具没有 Lua 函数也会走一次 `actionsList.ContainsKey`（`EventAction.cs:102-111`，成本低但数量大）。
- 线程安全：存档线程只接触已序列化的 `JObject`；`WorldController.SaveWorld` 在 `StreamWriter` 创建后交给线程，若同时多次保存可能竞争文件（`Autosave` 与手动保存），未见锁 [推断]。
- 实测数字：仓库无性能基准数据；只有 `PerformanceHUD` 的 FPS/内存组件模板（`PerformanceHUDTemplate.xml`）与 `DebugLog` 里的寻路耗时 `Duration`（`Path_AStar.cs:138`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式与内容

存档为 JSON（`.sav`），主键见 `World.ToJson()`（`World.cs:308-329`）：

```csharp
worldJson.Add("Seed", Seed);
worldJson.Add("RandomState", RandomStateToJson());   // UnityEngine.Random.state via JsonUtility
worldJson.Add("Width", Width.ToString()); ...         // Width/Height/Depth 以字符串存
worldJson.Add("Rooms", RoomManager.ToJson());         // [{ "O2":..,"N2":.. }, ...]
worldJson.Add("Tiles", TilesToJson());                // 只存 Type != Empty 的瓦片
worldJson.Add("Inventories", InventoryManager.ToJson());
worldJson.Add("Furnitures", FurnitureManager.ToJson());  // X/Y/Z/Type/Rotation/Parameters
worldJson.Add("Utilities", UtilityManager.ToJson());
worldJson.Add("RoomBehaviors", RoomManager.BehaviorsToJson()); // Room 下标 + Behavior 类型
worldJson.Add("Characters", CharacterManager.ToJson());
worldJson.Add("CameraData", CameraData.ToJson());
worldJson.Add("Skybox", skybox.name);
worldJson.Add("Wallet", Wallet.ToJson());
worldJson.Add("Time", TimeManager.Instance.ToJson());   // GameTime 标量
worldJson.Add("Scheduler", Scheduler.Scheduler.Current.ToJson());
```

- 保存 `Seed` 与 `RandomState` 以支持读档后随机序列延续（`World.cs:293-306`）。
- 初始区域文件 `DefaultStartArea.sav` 只包含 `Width/Height/Depth/Rooms/Tiles/Inventories/Furnitures/Utilities/RoomBehaviors`（`Assets/StreamingAssets/WorldGen/DefaultStartArea.sav`、`EmptyStartArea.sav`），`ReadJson` 对缺失的 `Characters/CameraData/Time/Scheduler` 做了判空兼容（`World.cs:337-366`、`CharacterManager.cs:119-126`）。这是“用同一 JSON 结构同时表达存档与地图模板”的做法，值得借鉴。
- 读档顺序敏感：先 `SetupWorld` → `RoomManager.FromJson`（按数组顺序 `Add(new Room())` 恢复房间下标）→ `TilesFromJson` 按 `RoomID` 回填瓦片（不触发 flood fill，`Tile.cs:584-596`）→ `InventoryManager/FurnitureManager/UtilityManager/RoomBehaviors` → `tileGraph = new Path_TileGraph(this)`（注意 `roomGraph` 没有在 `ReadJson` 里建，留待惰性，`World.cs:352-366`）。
- 没有版本号/迁移机制：`GameVersion = "Someone_will_come_up_with_a_proper_naming_scheme_later"`（`World.cs:24`、`GameController.cs:17`），字段缺失全靠 `worldJson["Key"]` 判空，格式变更无升级路径。

### 9.2 已知的存档完整性缺陷

- `Parameter.ToJson()` 只输出第一个子键（`Parameter.cs:242-255`），家具 `Parameters` 多于 1 项时读档丢参数。
- `Character.ToJSon()` 把 `stats` 写进 `needsJSon` 且 `statsJSon` 从未填充，`Needs` 写入了但 `FromJson` 不读取 `Needs`/`Stats`（`Character.cs:371-408`、`CharacterManager.cs:119-160`），角色读档后需求/属性重置。角色也不保存 State、当前 Job、携带库存的类型之外的进度（携带库存以 `Inventories` 存，见 `CharacterManager.cs:148-156`）。
- 家具 `ToJSon` 只存参数不存组件内部状态（组件状态多数寄存在 `Parameters` 中因此可随参数保存；`Connection` 旧类为 `[MoonSharpUserData]` 但已不在 `Furniture` 中使用 [归纳]）。
- `Scheduler.FromJson` 依赖原型名重新 `ScheduleEvent`（`Scheduler.cs:211-233`），已删除的原型事件会丢失（记录警告）。

### 9.3 Mod 加载机制

`ModsManager`（`Models/InputOutput/ModsManager.cs`）在 `WorldController.OnEnable` 中 `new`（`WorldController.cs:68`）：

- Mod 根目录固定为 `StreamingAssets/Data/Mods/<ModName>/`（`ModsManager.cs:63-66`）。
- `LoadTextFile(directoryName, fileName, readText)`：先加载基础目录（`StreamingAssets/<目录>/<文件名>`，存在才读），再按目录遍历每个 Mod 根目录同名文件并追加读取（`ModsManager.cs:204-221`）。对 XML 而言即“依次 `LoadPrototypes`”，`PrototypeMap.Add/Set` 后加载的同名 `type` 覆盖前者；对 Lua 而言是依次 `LoadScript` 到同一个 `Functions` 的 `FunctionsSets` 列表，先加载的函数优先命中，后加载的同名函数成为“死函数”[推断：因 `GetFunctions` 返回第一个包含该名的集合]；对 C# 热脚本同理。
- `LoadMainSceneFiles` 决定主场景要加载的脚本与原型清单（`ModsManager.cs:68-103`）：9 个 Lua（Furniture/Utility/RoomBehavior/Need/GameEvent/Tiles/Quest/ScheduledEvent/Overlay）+ 2 个 C#（FurnitureFunctions/OverlayFunctions），15 个 XML 原型，并加载角色名 `CharacterNames.txt`、图片/音频目录。`LoadSharedFiles` 在 Intro/Main 都会加载 DevConsole/Settings/PerformanceHUD 脚本。注意一个拼写错误：`LoadFunctions("PerfanceHUDCommands.lua", "PerformanceHUD")` 指向不存在的文件（实际文件名为 `PerformanceHUDCommands.lua`，`ModsManager.cs:127`）→ 该文件实际不会被加载。
- 资产也支持 Mod：`LoadDirectoryAssets` 对基础目录与每个 Mod 的 `Images`/`Audio` 调 `SpriteManager.LoadSpriteFiles`/`AudioManager.LoadAudioFiles`（`ModsManager.cs:228-244`）。
- 脚本安全：Lua 在 MoonSharp 默认沙箱内运行，但 `RegisterGlobal` 暴露了 `World`、`WorldController`、`Settings`、`Scheduler.Scheduler`、`DeveloperConsole.DevConsole` 等，理论上脚本拥有较大权限；`CSharpFunctions` 直接用进程内 Mono 编译器编译 Mod 提供的 C# 源码并反射调用（`CSharpFunctions.cs:63-114`、`182-191`）——没有沙箱、没有签名验证，仅适合可信 Mod [归纳]。

### 9.4 数据文件清单与对应加载器

| 文件 | 行数 | `PrototypeMap<T>` / 加载点 |
|---|---|---|
| `Data/Furniture.xml` | 1191 | `PrototypeMap<Furniture>("Furnitures","Furniture")`（`PrototypeManager.cs:25`） |
| `Data/Tiles.xml` | 37 | `PrototypeMap<TileType>("Tiles","Tile")` |
| `Data/Utility.xml` | 39 | `PrototypeMap<Utility>("Utilities","Utility")` |
| `Data/Inventory.xml` | 10 | `PrototypeMap<Inventory>("Inventories","Inventory")` |
| `Data/Need.xml` | 26 | `PrototypeMap<Need>("Needs","Need")` |
| `Data/RoomBehavior.xml` | 24 | `PrototypeMap<RoomBehavior>("RoomBehaviors","RoomBehavior")` |
| `Data/Overlay.xml` | 16 | `PrototypeMap<OverlayDescriptor>("Overlays","Overlay")` |
| `Data/Stats.xml` / `Trader.xml` / `Ships.xml` / `GameEvents.xml` / `SheduledEvents.xml` | 8/52/39/10/4 | 对应 `PrototypeMap<T>`（`SheduledEvents.xml` 文件名拼写如此，`ModsManager.cs:92` 也按此拼写加载） |
| `Data/ConsoleCommands.xml`、`SettingsTemplate.xml`、`PerformanceHUDTemplate.xml` | 46/127/28 | 共享脚本/UI 原型，在 `LoadSharedFiles` 加载（`ModsManager.cs:111-128`） |
| `Data/Headlines.xml`、`Quest.xml`、`Currency.xml` | 21/94/5 | 宏观/任务/货币原型 |
| `WorldGen/default.xml` | 19 | `WorldGenerator.ReadXML`（独立于 ModsManager，不支持 Mod 覆盖 [归纳]） |

## 10. 表现层与交互/网络

### 10.1 渲染与模拟解耦

- 场景中模拟数据全部由普通 C# 类保存；表现层由 7 个 `BaseSpriteController<T>` 子类（Tile/Furniture/Character/Job/Inventory/Utility/Ship）通过各自的 `Created/Changed/Removed` 事件驱动，维护 `Dictionary<T, GameObject> objectGameObjectMap` 与一个父 GameObject（`BaseSpriteController.cs:13-37`）。
- **Tile**：构造时为每个瓦片建 GameObject 与 `SpriteRenderer`（sortingLayer `"Tiles"`），`OnChanged` 根据 `Type` 与 `WalkCount` 选 `empty/floor/floor_low/floor_heavy` 贴图，Empty 时 `SetActive(false)`（`TileSpriteController.cs:17-108`）。5 万瓦片 = 5 万 GameObject [归纳：该规模下内存/批处理压力明显，但作者选择直观]。
- **Furniture**：`OnCreated` 建主 GameObject（sortingLayer `"Furniture"`）、可选 Overlay 子对象、以及 4 种需求图标（Power/Fluid/Gas/Production 分别位于四角，`FurnitureSpriteController.cs:25-45`、`123-204`）；`OnChanged` 处理门朝向（按南北/东西是否有 `Wall` 标签）、动画家具走 `Animation.OnFurnitureChanged()`，否则按邻居链接后缀换图（`206-253`）。图标显隐由 `IsOperatingChanged` 与 `Requirements` 位标志（`BuildableComponent.Requirements` 是 `[Flags]` 枚举：None/Power/Production/Gas/Fluid，`BuildableComponent.cs:44-52`）驱动。
- **动画**：`FurnitureAnimation` 管理多状态（如 door 的 horizontal/vertical、generator 的 idle/running），每帧在 `Furniture.FixedFrequencyUpdate` 里 `Animation.Update(deltaTime)`（`Furniture.cs:560-563`）；`SpritenameAnimation` 支持定速帧循环与“按数值取帧”（`SetProgressValue` 取 `Round((frameCount-1)*percent)`，`SpritenameAnimation.cs:79-88`），支撑门开合、水箱液位、电池电量、工坊进度等可视化（`Furniture.xml` 的 `<Animations>`，由 `ReadAnimationXml` 解析，`Furniture.cs:1417-1440`）。
- **Character**：`Character.OnCharacterChanged` 每个 `EveryFrameUpdate` 触发一次（`Character.cs:360-363`），`CharacterSpriteController.OnChanged` 用 `character.X/Y/Z`（`CurrTile + TileOffset`）插值位置（`CharacterSpriteController.cs:82-96`、`106-140`）。
- **Overlay**：`OverlayMap`（MonoBehaviour）用一块覆盖在全图的 Mesh + 纹理展示由 Lua 函数逐格求值的标量（`Overlay.xml:9-16`：oxygen/room/power/temperature/power_network/fluid_network/debug_thermal_diffusivity/debug_heat_generation）。`SetOverlay(name)` 从 `PrototypeManager.Overlay` 取描述符，绑定 `valueAt = (x,y,z) => FunctionsManager.Overlay.Call(descr.LuaFunctionName, tile, World.Current)`（`OverlayMap.cs:253-305`），`GenerateTexture` 每格取值→色带查表→写像素（`470-500`），`TemperatureValueAt` 返回 `min(max(T/3,0),254)` 用色阶映射（`Overlay.lua:49-58`）。另提供 `PowerGridAt`/`FluidGridAt` 用 C# 热函数（`OverlayFunctions.cs:11-35`）把电网/液网编号映成颜色。
- **音效**：`SoundController` 基于 FMOD，监听 `FurnitureManager.Created`、`Tile` 变化等播 `AudioManager` 加载的音频（`SoundController.cs:46-146`）。
- **本地化**：`LocalizationLoader`（MonoBehaviour）在 `Awake/Start` 扫描 `StreamingAssets/Localization` 与各 Mod 目录的 `*.lang` 与 `config.xml`，经 `LocalizationTable` 供 `LocalizationTable.GetLocalization(key, args)` 使用（`LocalizationLoader.cs:26-104`、`LocalizationTable.cs:68-107`）；还带联网下载更新的 `LocalizationDownloader`（408 行，未细读）。
- **调试工具**：`DevConsole`（MonoBehaviour，940 行）读取 `ConsoleCommands.xml` 原型（如 `Run_LUA`、`PlaceFurniture`、`SetCharacterHealth`、`GetTemperature`），支持参数类型化、自动补全、历史、`?` 帮助（`DevConsole.cs:25-32`、`280-330`、`ConsoleCommands.xml`）；`PerformanceHUD` 按 `PerformanceHUDTemplate.xml` 的组显示 FPS/内存组件（`PerformanceHUDManager.cs:104-149`）。
- **网络**：无多人、无网络同步、无确定性锁步协议；`RandomState` 仅服务单机读档可复现。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（强烈建议）

1. **房间泛洪 + 封闭家具标记（气密）** — 为什么：用极小规则换来“有意义的室内空间”，可驱动气体、温度、房间行为、寻路分层。落地要点：`Tile.Room` 引用 + `EnclosesRooms` 布尔属性 + `Queue<Tile>` BFS；用 `HasClearLineToBottom` 判“漏到外部”；拆分时按瓦片占比分气（`RoomManager.cs:456-556`、`Tile.cs:473-488`、`TemperatureDiffusion.cs`）— 适配代价：中；2D 游戏可去掉 z 轴与垂直邻，但需在 BFS 中加入对角/边界的明确规则。
2. **数据驱动的“原型 → 克隆实例”** — 为什么：新增家具/瓦片/事件不改核心代码，且 Mod 只需放 XML；落地要点：`IPrototypable` + 泛型 `PrototypeMap<T>`，XML 用 `type` 做键、`Add` 覆盖（`PrototypeMap.cs:147-190`、`PrototypeManager.cs:21-41`）— 代价：低；建议改用 JSON/YAML 并在加载时做 schema 校验，避免本项目“失败仍注册、缺字段靠默认值”的静默错误。
3. **任务队列：优先级 + 材料需求 + 等待表 + 不可达表** — 为什么：基地模拟的核心循环是“角色领任务—运材料—施工”，本项目的三段式入队设计很实用（`JobQueue.cs:47-94`）；落地要点：`SortedList<Priority,Job>` 或堆 + `waitingForInventory` 按物品类型索引 + `unreachable` 队列由地图变化触发重评；材料需求用 `RequestedItem{Type,Min,Max}` 支持“装满为止”（`RequestedItem.cs:64-82`）— 代价：中；务必修复 `GetJob` 丢任务与 O(n) 扫描问题（见第 12 章）。
4. **角色状态机（链式 NextState + 中断语义）** — 为什么：`JobState → HaulState → MoveState/DumpState` 的“完成即跳到 NextState”非常清晰、易调试（`State.cs:14-61`、`JobState.cs:34-87`、`HaulState.cs:110-145`）；落地要点：状态持有 `NextState`，`Finished()` 切回，`Interrupt()` 逐级撤；— 代价：低。
5. **统一时间管线：分相位事件 + 定频 tick + 慢更分桶** — 为什么：输入/模拟/表现、暂停/倍速解耦，且慢更分桶显著摊平每帧成本（`TimeManager.cs:175-250`）；落地要点：见第 2 章伪代码，用 `IUpdatable` 注册 fast/slow；— 代价：低。
6. **种子 + 随机状态 + 全量 JSON 快照存档** — 为什么：`Seed`/`RandomState`/`Time` 一起存才能读档复现；地图模板与存档同格式减少两套解析（`World.cs:293-366`、`WorldGenerator.cs:286-289`）；落地要点：保存版本号并做字段迁移，避免本项目 `GameVersion` 占位符的空缺（`World.cs:24`）— 代价：低。

### Should（值得借鉴）

7. **Lua 脚本钩子（事件名→函数名列表）** — 为什么：把“家具种类行为”从编译型代码中解放，Mod 生态的关键；落地要点：MoonSharp/Lua-CSharp 绑定 `[MoonSharpUserData]` 语义，`EventActions` 按对象类型名路由（`EventAction.cs:102-111`、`LuaFunctions.cs:19-47`）；代价：中；建议用“显式注册表 + 加载期校验函数存在性”替代纯字符串。
8. **家具组件（BuildableComponent）组合** — 为什么：`PowerConnection/FluidConnection/GasConnection/Workshop/Visuals` 五个组件就组合出 24 种家具（`Furniture.xml`、`BuildableComponent.cs:304-325`）；落地要点：XML/JSON 子元素 + 特性注册 + `CanFunction/Needs` 位标志与四角状态图标 — 代价：中。
9. **稀疏房间图 + 瓦片图两级寻路** — 为什么：跨房间寻路在房间图上做，再把搜索限制到目的房间，大幅缩小 A* 搜索空间（`Pathfinder.cs:74-135`、`Path_RoomGraph.cs:16-53`）；代价：中；必须补路径缓存（已有 `Cache.cs` 可参考）与增量失效。
10. **温度用“内能 + 气体量”而不是直接存温度** — 为什么：`ThermalEnergy` 与 `TotalGas` 分离保证抽气/充气时温度守恒、混合自然加权（`AtmosphereComponent.cs:145-211`）；落地要点：温度=内能÷质量，移动气体同时移动内能；扩散率与 `sqrt(压力)` 绑定（`TemperatureDiffusion.cs:240-252`）— 代价：低，数学简单。
11. **网格化 Overlay（Lua 求值函数 + 调色板纹理）** — 为什么：一个 `valueAt(x,y,z)` 函数即可扩展任意数据图层（`OverlayMap.cs:253-305`、`Overlay.xml:9-16`）；落地要点：分块/节流烘焙、颜色缓存 — 代价：低。

### Nice（加分项）

12. **飞船模板“展开/收起”**（`Ship.cs:289-333`）：把一张二维布局模板瞬间写入世界瓦片，可用于 WorldBox 的“建筑蓝图/遗迹/事件建筑”。
13. **Scheduler + GameEvent 的脚本化事件剧本**（`Scheduler.cs:77-102`、`GameEvent.cs:95-143`、`GameEvent.lua:8-21`）：适合做“定时世界事件/编年史小品”。
14. **DevConsole 原型化调试命令**（`DevConsole.cs:280-330`、`ConsoleCommands.xml`）：命令即数据，支持 `Run_LUA` 热执行。
15. **Mod 目录“同名文件追加 + 原型覆盖”**（`ModsManager.cs:204-221`）：极简 Mod 模型，适合原型期。

## 12. 避坑、失败教训与未竟之处

### 12.1 真实代码缺陷（建议不要照抄）

| # | 位置 | 现象与触发条件 | 证据 |
|---|---|---|---|
| 1 | `JobQueue.cs:122-150` | `GetJob` 的 `for` 循环先 `RemoveAt(i)` 再判断；不满足“库存可用且可达”的任务既不 `ReInsertHelper` 也不保留，直接丢弃；且删除后 `i++` 会跳过下一个任务。触发：队列中有任务因库存被搬走/可达性变化而失效时，每次角色领任务都可能静默丢掉任务。 | `jobQueue.RemoveAt(i);` 后无 else 分支，注释“job failed requirements, test the next.” |
| 2 | `Parameter.cs:242-255` | `ToJson()` 在 `foreach` 第一次迭代就 `return contentsJson`，多参数组只写第一个键，家具/组件参数读档丢失。触发：任何 `Parameters.HasContents()` 且子键≥2 的家具存档。 | `foreach (...) { contentsJson.Add(...); return contentsJson; }` |
| 3 | `Job.cs:131-132` | 拷贝构造把 `other.jobWorkedLua` 同时复制到 `jobCompletedLua`，后续 `Clone()` 的任务会在完成时多调一次 worked 回调、丢失 completed 回调。 | `jobCompletedLua = new List<string>(other.jobWorkedLua);` |
| 4 | `WorldGenerator.cs:116` | `for (int k = 0; i < finalPoints.Count; k++)` 用错循环变量，`i≥1` 时内层不执行，最远点采样退化为取 `workingPoints[0]`，小行星种子不分散。 | 见第 3.1 节分析 |
| 5 | `WorldGenerator.cs:160` | 生长概率 `minSize / depth`，`depth=0` 时被 `depth<maxSize` 保护不除零，但第一层所有邻居概率=1（`5/1`，会同时加入多个邻居，随后深度变大收敛）。[推断] 种子强度与密度高度敏感，调参需实测。 | 公式即代码 |
| 6 | `HeadlineGenerator.cs:53-64` | `random.Next(0, PrototypeManager.Headline.Count + headlinesQueue.Count)` 后判断 `index > PrototypeManager.Headline.Count`，当 `index == Count` 且队列非空时分支判断错位（`index == Count` 落入 else 访问 `Headline[Count]` 越界；若队列为空且 `index>=Count` 也可能越界）。 | 区间为 `[0, Count+QueueCount)`，边界用 `>` 而非 `>=` |
| 7 | `HeadlineGenerator.cs:85` | `Scheduler.Current.DeregisterEvent(scheduledEvent)` 在 `ScheduledEvent.Fire()` 回调内部执行，`Stop()` 置 `RepeatsLeft=0`，随后 `Fire()` 又 `RepeatsLeft -= 1`；`Events` 属性注释自认不含 `eventsToAddNextTick`（`Scheduler.cs:63`）。行为尚可但脆弱。 | `Scheduler.cs:63`、`HeadlineGenerator.cs:81-88` |
| 8 | `NeedState.cs:21-46` | `needPercent` 初始 0 且从不赋值，`biggestNeed` 从不赋值，两个 `if` 恒不成立——需求驱动的“去吃饭/去补氧”任务永远不会被排队。实际氧气靠 `oxygen_generator` 的 GasConnection 产气掩盖了该缺陷。 | `float needPercent = 0f; Need biggestNeed = null;` 后仅 `foreach need.Update` |
| 9 | `Character.cs:371-408` | `ToJSon` 把 `stats` 写进 `needsJSon`（`needsJSon.Add(stat.Name, stat.Value)`），`statsJSon` 保持空；`CharacterManager.FromJson` 也不恢复 `Needs`/`Stats`。角色读档后属性与需求重置。 | L394-400、`CharacterManager.cs:119-160` |
| 10 | `Character.cs:266-274` + `JobState.cs:100-122` | `PrioritizeJob(job)` 先 `state.Interrupt()`：若旧状态是 `JobState`，其 `AbandonJob()` 会把旧任务 `CancelJob()` 后重新 `Enqueue`，再 `SetState(new JobState(this, Job))` 绑定传入任务。若传入的正是队列中的同一任务实例，会出现“任务同时在队列（可能被别的角色领走）又已被当前角色占用”的双重占用风险。[推断，未运行验证] | `Interrupt → AbandonJob → jobQueue.Enqueue(Job)`；`PrioritizeJob → SetState(new JobState(this, job))` |
| 11 | `Furniture.cs:386-392` | `HasComponents => components != null \|\| components.Count != 0` 恒为真（应为 `&&`）。 | 布尔短路写反 |
| 12 | `RoomBehavior.cs:178-185`、`QuestController.cs:27` | 全库没有任何调用 `RoomBehavior.Update` 或 `QuestController.Update` 的地方（`rg` 验证），房间行为的 `OnUpdate` 事件、任务（Quest）进度判定均不会运行；Airlock 的 `OnControl`/`PumpIn` 等仅靠 `CallEventAction` 被 Lua 门逻辑显式调用。 | 调用点缺失 |
| 13 | `WorldTime.cs:25` | `SecondsPerYear = SecondsPerDay * 4` 少乘 `DaysPerQuarter(15)`，仅影响 `Year`/`Quarter` setter。 | 与 `SecondsPerQuarter = SecondsPerDay * DaysPerQuarter` 对照 |
| 14 | `TemperatureDiffusion.cs:161-166` | `GetNeighbours(true,false,true)` 返回 10 元数组 `[0]=N,[1]=E,[2]=S,[3]=W,[4]=NE,[5]=SE,[6]=SW,[7]=NW`（`Tile.cs:367-381`）；调用 `AddDiffusionFromSource(wall, tile.North(), neighbours[5], tile.South(), neighbours[6])` 把 N 行的 left/right 取成 SE/SW（应为 NW/NE），且四个方向重复了 (N,S)/(E,W) 组合。角部传热权重可能错位。[推断：需对照作者意图，可能为笔误] | `TemperatureDiffusion.cs:151-170` |
| 15 | `ModsManager.cs:127` | 加载 `"PerfanceHUDCommands.lua"`（拼写错误，实际文件是 `PerformanceHUDCommands.lua`），该文件在 `Exists` 检查中失败仅打日志（`ModsManager.cs:152-160`）。 | 文件名对照 `Assets/StreamingAssets/LUA/PerformanceHUDCommands.lua` |
| 16 | `RoomManager.cs:212-260`、`378-379` | 作者自留多处 `TODO/FIXME`：拆/合房间时“requires using stale data”的 `oldRooms` 和 `oldRoom` 已被移除但后续仍访问；`oldRoom.TileCount > 0` 打 error。触发：在已有房间内反复隔墙/拆墙时可能出现错误日志与气体分配误差。 | 源码注释 “FIXME: find a better way to do this since right now it requires using stale data.” |
| 17 | `RoomManager.cs:176-178` | `EqualiseGasByTile` 注释“Skip tiles with a null room (i.e. outside)”，但室外瓦片的 `Room` 实际是 `OutsideRoom` 对象而非 null（`World.FillTilesArray` 设 `Room = RoomManager.OutsideRoom`），注释与代码语义不一致；`TODO: Verify that gas still leaks to the outside somehow.` | 对照 `World.cs:484`、`Room.cs:110-124` |
| 18 | `Furniture.cs:619-628` | `IsEnterable()` 调 Lua 后直接 `(Enterability)ret.Number`，若 Lua 函数缺失/返回 nil 会空引用。 | `DynValue ret = FunctionsManager.Furniture.Call(...); return (Enterability)ret.Number;` |
| 19 | `Scheduler.cs:181-183` | `Update` 每帧 `ClearFinishedEvents()` 为 O(n)；注释自认可优化。事件量小时无碍。 | 源码 `TODO: this is an O(n) operation every tick.` |
| 20 | `Character.cs:366-369` | `FixedFrequencyUpdate` 直接 `throw new NotImplementedException();`（角色只注册到 fast 列表，所以当前不会触发；若被误注册为 slow 会抛异常）。 | 源码 |
| 21 | `Furniture.cs:108-109` | 拷贝构造直接共享 `health = other.health` 引用，克隆原型时若共享 HealthSystem 可能互相影响（`new HealthSystem(reader.ReadContentAsFloat(), false, true, false, false)` 在原型里创建一次）。[推断] | `health = other.health;` |
| 22 | `FluidNetwork.cs:48-55`、`GasConnection.cs:98-99`、`Workshop.cs:188-191` | 半成品标记：液网“当前会创建通用流体系统，不理想”；气源“TODO 限制最大值避免舍入误差 / TODO 把气体网络建成独立 AtmosphereComponent”；工坊 `HaulConditions` 分支里误用 `RunConditions` 参数（`if (HaulConditions != null) areAllHaulParamReqsFulfilled = AreParameterConditionsFulfilled(RunConditions.ParamConditions);`，`RunConditions` 可能为 null 触发空引用）。 | 源码 TODO/条件 |
| 23 | `Tile.cs:110-112`、`BuildModeController.cs:196-200` | `PendingBuildJobs` 需手工配对增删（FIXME 自评“terrible way”）；`DoesFurnitureBuildJobOverlapExistingBuildJob` 中若已有同格施工任务还会 `CancelJob()` 旧任务再替换——边界情况容易漏删。 | 源码 FIXME |
| 24 | `Furniture.lua:166-172`、`Stockpile_UpdateAction` | 每个仓储家具每个慢更新都执行一次 Lua 循环并在需要时 `Job.__new`；作者注释自承“once we get a lot of furniture, this will run a LOT more than required”。 | 源码 TODO 注释 |
| 25 | `Character.cs:55-65`、`MoveState.cs:36-102` | 路径在移动途中被新墙阻断时，角色走完当前格才发现 `Enterability.Never` 并 `Finished()`，没有即时失效；注释 FIXME 自认“浪费一堆时间走向死路”。 | `MoveState.cs:84-90` |

### 12.2 性能/架构坏味道

- `World.TilesToJson()` 遍历所有瓦片但只写非 Empty（`World.cs:259-277`）：大地图存档时仍 O(全量)，且 `Room.ID` 为列表下标（`Room.cs:36`），房间插入/移除导致已有存档的 `RoomID` 不稳定的风险 [推断：仅在读档时按顺序重建，运行期拆分房间后 ID 变化，存档里的 `RoomID` 与 `RoomBehaviors` 的 `Room` 下标依赖 `RoomManager` 当前顺序]。
- 每帧的 `CopyTo` 新数组（`TimeManager.cs:225-236`）、`FurnitureSpriteController` 邻居遍历、`Path_AStar` 临时容器、`GetNeighbours` 每次 `new Tile[10]` 并 LINQ `Where(...).ToArray()`（`Tile.cs:367-399`）——都是可避免的 GC 来源。
- `HasTypeTag`/`GetNeighbours` 等高频调用采用 LINQ/数组分配，适合原型期，不适合万级实体。
- `World.ResizeWorld` 不支持缩小（打错误返回，`World.cs:375-394`）；扩大时按 `(offsetX, offsetY)` 平移旧瓦片并 `MoveTile`，但新扩出的瓦片默认 `Room = OutsideRoom`。
- `Tile.GetNeighbours` 返回固定长度 10 的数组且默认 `nullOkay=false` 返回过滤后的数组，但调用方有时按固定下标取 `neighbours[4..7]`（如 `TemperatureDiffusion`），潜藏越界假设。

### 12.3 “不要照抄”清单

- 不要把 `JobQueue` 的“扫描即出队”写法照搬（改为 peek + 条件匹配后再移除）。
- 不要让 XML 加载失败后仍注册半成品原型；不要以字符串函数名作为唯一契约而无加载期校验。
- 不要把 `Parameter` 这种全字符串字典当作长期数据层（类型安全差、序列化有 bug）；至少要加 schema/版本号。
- 不要为每个瓦片/家具建一个 Unity GameObject（5 万级即明显负担）；改用 Tilemap/批处理网格/自定义渲染。
- 不要把“房间 ID = List 下标”暴露进存档；用稳定 UUID/自增 ID。
- 不要依赖 C# 事件在序列化/读档后自动恢复：本项目的 `Changed` 等订阅是靠构造函数与 `OnCreated` 手工重绑的（`FurnitureSpriteController.cs:38-43`），易遗漏。

## 13. 关键源码导读路径

1. `Assets/Scripts/Controllers/GameController.cs:81-84` — `Update`：全游戏唯一驱动 `TimeManager.Instance.Update(Time.deltaTime)`；`42-45` 存档路径。
2. `Assets/Scripts/Models/Time/TimeManager.cs:19-37`、`175-250` — 常量、5 个相位事件、`ProcessUpdatables` 的 fast/slow 分桶。
3. `Assets/Scripts/Controllers/WorldController.cs:47-151`、`192-215`、`233-261` — 初始化顺序（Functions/Prototypes/Mods→World）、`Start` 建控制器、后台线程存档、新建世界尺寸。
4. `Assets/Scripts/Models/Area/World.cs:49-68`、`308-366`、`436-471`、`538-603` — 世界构造与生成、JSON 读写、`SetupWorld`、两种 tick、寻路图失效回调。
5. `Assets/Scripts/Models/Area/WorldGenerator.cs:46-208` — 小行星数量/生长/落矿；注意 `116` 行循环变量 bug。
6. `Assets/Scripts/Models/Area/RoomManager.cs:203-389`、`456-556` — 房间拆分/合并与 BFS 泛洪（气密判定核心）。
7. `Assets/Scripts/Models/Area/AtmosphereComponent.cs:78-211`、`232-249` — 气体与内能守恒、`MoveGasTo`、`GetTemperature`。
8. `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:131-271` — 房间级扩散矩阵、传热公式、加热器注册。
9. `Assets/Scripts/Models/Buildable/Tile.cs:88-130`、`156-183`、`311-345`、`437-488` — `PathfindingCost/MovementCost`、`SetTileType` 触发 flood fill、气体压力查询、对角/垂直邻域与 `HasClearLineToBottom`。
10. `Assets/Scripts/Models/Buildable/Furniture.cs:427-483`、`509-564`、`676-805`、`1330-1379` — 放置/初始化、快慢更新与 `IsOperating`、XML 原型解析、位置合法性。
11. `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:108-131`、`304-325` — 组件 XML 反序列化与特性反射注册；`PowerConnection.cs:250-296`、`GasConnection.cs:58-104`、`Workshop.cs:177-288`、`430-495`。
12. `Assets/Scripts/Models/Job/JobQueue.cs:47-153`、`195-264` — 入队三路分流、`GetJob`（含缺陷）、等待表/不可达重评。
13. `Assets/Scripts/Models/Job/Job.cs:284-334`、`362-462` — `DoWork` 回调与重复任务；材料满足判定；`RequestedItem.cs:64-82`。
14. `Assets/Scripts/Models/Character/Character.cs:326-364`、`541-587` — 每帧状态调度；需求/属性初始化与派生速度/生命。
15. `Assets/Scripts/State/JobState.cs:34-122`、`HaulState.cs:37-145`、`MoveState.cs:36-102` — 状态机三联体与寻路/搬运细节。
16. `Assets/Scripts/Pathfinding/Pathfinder.cs:74-135`、`Path_RoomGraph.cs:55-110`、`Path_AStar.cs:36-135`、`208-236` — 两级寻路、A* 主循环与代价。
17. `Assets/Scripts/Models/InputOutput/ModsManager.cs:17-128`、`204-244` — Mod 加载顺序与“基础文件→Mod 同名覆盖/追加”。
18. `Assets/Scripts/Models/Functions/LuaFunctions.cs:19-47`、`CSharpFunctions.cs:63-114`、`EventAction.cs:102-111` — MoonSharp 绑定、运行时 C# 编译、事件到脚本函数的按类型路由。
19. `Assets/Scripts/Controllers/Sprites/FurnitureSpriteController.cs:75-112`、`206-253`、`TileSpriteController.cs:64-108`、`OverlayMap.cs:253-305`、`470-500` — 视图同步三例：邻居后缀拼图、磨损阈值、Lua 覆盖层烘焙。
20. `Assets/StreamingAssets/Data/Furniture.xml:199-276`、`Assets/StreamingAssets/LUA/Furniture.lua:46-130`、`443-530`、`Assets/StreamingAssets/Data/RoomBehavior.xml:3-21` — “XML 原型 + 组件 + Lua 行为”合流的氧发生器与气闸闭环（可作为数据驱动范本）。

## 14. 局限与未验证项

- **未运行验证**：本次为纯静态阅读，所有“缺陷/风险”均未在 Unity 中复现；特别是 `JobQueue.GetJob` 丢任务、`NeedState` 死分支、`TemperatureDiffusion` 邻居下标错位、`PrioritizeJob` 双重占用等结论基于代码推理，标注 `[推断]` 的部分需要运行时确认。
- **未细读的子系统**：`Assets/Scripts/UI` 下大量 DialogBox（读档/存档/Mod/选项/Quest/Trade，约 30 个文件）、`DevConsole.cs` 仅读核心分发段、`LocalizationDownloader.cs`（408 行，含联网下载逻辑）未读、`Ships.cs`/`Trade` 仅读关键方法、`SharpZipLib` 与 `ImageEffects`/`SimplePool`/`MinHeap`/`FastPriorityQueue`（第三方或工具类）未逐一审阅、`SettingsMenuFunctions.cs`（1080 行）与 `CommandFunctions.cs`（405 行）未逐行阅读。
- **Unity 场景接线不可见**：`_World.unity` 为二进制/YAML 场景，未解析组件引用关系；`WorldController` 的 Inspector 字段（各 Controller 引用）与 `GameController` 在场景中的挂载仅从脚本推断。示例：`WorldController.OnEnable` 中 `modsManager = new ModsManager()` 会用到 `SceneController.Instance`，依赖场景加载顺序。
- **文档与代码不一致处**：`WorldController.TickEveryFrame` 的 XML 注释称“Calls update on characters”，实际角色走 `TimeManager.RegisterFastUpdate`（`World.cs:534-542`、`CharacterManager.cs:59`）；`RoomManager.EqualiseGasByTile` 注释“null room (i.e. outside)”与 `OutsideRoom` 为实际对象的实现不一致；`ModsManager.LoadFunctions("PerfanceHUDCommands.lua", ...)` 拼写与真实文件名不符。
- **无法量化的说法**：README 称“tutorial/教学项目”，本地 git 历史被压成 1 个提交，无法核对贡献者与提交时间线；`Assets/StreamingAssets/Data/Furniture.xml` 中部分数值（`thermal_diffusivity`、`base_heating`）没有调参依据，只能作为示例值；没有实测帧率/内存数据。
- **跨版本差异**：README 声明项目已迁移到 `OrderOfThePorcupine/ProjectPorcupine`（`README.md:3`），本报告只描述 `TeamPorcupine/ProjectPorcupine` 此快照（2017-11-19）；与该仓库后续版本及其他 fork（如任务书所说的“分叉 11”）的差异不在本文范围。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**

`Unity` 加载 `_World.unity` → `GameController.Awake` 设置 `DontDestroyOnLoad` 并注册 `Pause` 键（`GameController.cs:54-67`）→ `WorldController.OnEnable` 依次 `new FunctionsManager()`、`new PrototypeManager()`、`CharacterNameManager/SpriteManager/AudioManager`、`modsManager = new ModsManager()`（加载 XML/Lua/C#）、`new World(...)`（`WorldController.cs:47-81`）→ `World` 构造 `SetupWorld`（建 `Tile[,,]`、各 Manager，`World.cs:436-471`）、`WorldGenerator.Generate`（生成小行星 + 读起始存档，`World.cs:60`、`WorldGenerator.cs:46-74`）、建 `tileGraph/roomGraph`、生成一名角色（`World.cs:63-67`）；`World.SetupWorld` 末尾 `AddEventListeners()` 订阅 `EveryFrameUnpaused/FixedFrequencyUnpaused`（`World.cs:175-179`、`:470`）→ `WorldController.Start` 创建 SpriteController、MouseController（其构造订阅 `EveryFrameNotModal`，`MouseController.cs:61`）等并加载 UI（`WorldController.cs:83-151`）→ 首帧 `GameController.Update` → `TimeManager.Instance.Update(Time.deltaTime)`（`GameController.cs:81-84`）→ 依次触发 `EveryFrame`/`EveryFrameNotModal`（Keyboard/Mouse 更新）/`EveryFrameUnpaused`（`Scheduler.Update`、角色与家具的 `IUpdatable` 更新）/到点触发 `FixedFrequency` 与 `FixedFrequencyUnpaused`（`World.TickEveryFrame`、`World.TickFixedFrequency`）（`TimeManager.cs:175-221`、`World.cs:538-554`）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**

逻辑顺序为：`EveryFrame → nextFrameActions（RunNextFrame） → EveryFrameNotModal（输入） → EveryFrameUnpaused（GameTime 推进 → Scheduler.Update → ProcessUpdatables：先 fastUpdatables 每帧，再当前慢更桶带累计 dt）→ FixedFrequency（`World.TickFixedFrequency`：`temperature.Update` → `PowerNetwork.Update` → `FluidNetwork.Update`）→ FixedFrequencyUnpaused`（`TimeManager.cs:175-221`、`:223-250`、`World.cs:538-554`）。依赖关系：`Scheduler` 驱动 `AutosaveManager`/`HeadlineGenerator`/交易事件（`Scheduler.cs:37`、`AutosaveManager.cs:42`、`HeadlineGenerator.cs:86`）；角色 `EveryFrameUpdate` 依赖 `NeedState`（`Need.Update`）→ `JobQueue.GetJob` → `Job.DoWork`（`Character.cs:326-364`）；家具 `FixedFrequencyUpdate` 依赖组件的 `CanFunction`（PowerConnection 询问 `PowerNetwork.HasPower/GetEfficiency`，`PowerConnection.cs:250-274`）来设置 `IsOperating` 并 `Jobs.PauseAll/ResumeAll`（`Furniture.cs:509-564`）；`FixedFrequency` 的温度/电网更新在慢更（10 帧一次的家具脚本）之前独立发生，二者通过房间/家具对象状态解耦；角色是 fast updatable（每帧插值移动），家具脚本与慢速组件是 slow updatable（每 10 帧）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**

- 新家具/建筑：在 `Assets/StreamingAssets/Data/Furniture.xml` 增 `<Furniture type="...">`（可选 `<OrderAction type="Build"><Job time=.../><Inventory .../></OrderAction>`、`<Component type="...">`、`<Params>`、`<Animations>`、`<Action event="OnUpdate" functionName="..."/>`、`<EnclosesRooms>`、`<TypeTag>` 等，读取于 `Furniture.cs:676-805`），在 `Assets/StreamingAssets/LUA/Furniture.lua` 加回调函数（或确认无脚本），无需改 C#；若要新能力，新增 `BuildableComponent` 子类并标 `[BuildableComponentName("X")]`（反射自动发现，`BuildableComponent.cs:304-325`）并在 XML 用 `<Component type="X">`。
- 新瓦片：`Tiles.xml` 增 `<Tile type=...>`（`TileType.cs:162-203`，含 `BuildingJob` 与可选 `CanPlaceHere` Lua，`Tiles.lua`）。
- 新物品：`Inventory.xml` 增 `<Inventory type maxStackSize basePrice category localizationName localizationDesc>`（`Inventory.cs:265-273`，`PrototypeManager.Inventory` 在 `PrototypeManager.cs:23` 注册）。
- 新事件/剧本：`GameEvents.xml` 与 `LUA/GameEvent.lua`（`GameEvent.cs:157-177`）；或 `SchedulesEvents` 见 `SheduledEvents.xml` + `LUA/ScheduledEvent.lua`（`ScheduledEvent.cs:274-279`）；周期任务用 `Scheduler.ScheduleEvent(name, ...)`（`Scheduler.cs:77-102`）。
- 新房间行为：`RoomBehavior.xml` + `LUA/RoomBehavior.lua`（`RoomBehavior.cs:202-257`）。
- 新覆盖层：`Overlay.xml` + `LUA/Overlay.lua` 或 `CSharp/OverlayFunctions.cs`（`OverlayMap.cs:253-305`）。
- 新订单：新增 `OrderAction` 子类 + `[OrderActionName("X")]`（`OrderAction.cs:37-109`），并在 `Furniture.xml` 写 `<OrderAction type="X">`。
- 新飞船/商人/属性/货币/需求：对应 `Ships.xml`/`Trader.xml`/`Stats.xml`/`Currency.xml`/`Need.xml`。
- 新 C#/Lua 脚本文件：Mod 镜像目录同名文件即可追加/覆盖（`ModsManager.cs:204-221`）；若要新增主场景脚本清单项需改 `LoadMainSceneFiles`（`ModsManager.cs:68-103`）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**

以“搬运材料建造”为例：`Character.EveryFrameUpdate` 先跑 `globalStates`（`NeedState.Update` 调每个 `Need.Update`，按需 `QueueState`/打断，当前阈值逻辑失效，`NeedState.cs:19-47`）→ 当前 `state==null` 时取 `stateQueue`，否则 `jobQueue.GetJob(this)`（按优先级扫描 + 材料/可达/库存校验，`JobQueue.cs:114-153`），无活则 `IdleState`（随机走，`IdleState.cs:30-51`）→ 有活 `JobState.Update`：材料未齐 → `HaulState`（`JobState.cs:44-55`）；`HaulState.NextAction()` 选择 Find/Pickup/Deliver/DropOff（`HaulState.cs:110-145`），Find 阶段用 `InventoryManager.GetPathToClosestInventoryOfType` → `inv.Claim`（120s TTL，`Inventory.cs:102-164`）→ `MoveState`（每帧 `speed/MovementCost*dt` 插值，门 Soon 等、墙 Never 放弃，`MoveState.cs:36-102`）→ 到达后 `PickupMaterial`/`DeliverMaterial`/`DropOffmaterial`（`InventoryManager.PlaceInventory(Job, character)` 计入 `DeliveredItems`，`InventoryManager.cs:145-171`）→ 回 `JobState` 到工地每帧 `Job.DoWork(dt)`（`Job.cs:284-334`），归零触发 `OnJobCompleted`/`OnJobStopped` → `Finished()` 沿 `NextState` 回到调用者或 `SetState(null)` 进入下一轮 `GetJob`（`State.cs:57-61`、`JobState.cs:124-160`）。

**(5) 实体如何存储、索引、查找、销毁？**

- 存储：`Tile[,,] tiles`（稠密 3D 数组，`World.cs:41`）；管理器 `List<T>`/`Dictionary<string,List<T>>` 持有：`CharacterManager.characters`（`List`，`CharacterManager.cs:22`）、`FurnitureManager.furnitures`（`List`，`FurnitureManager.cs:20`）、`UtilityManager`、`InventoryManager.Inventories`（`Dictionary<string,List<Inventory>>`，按物品类型索引，`InventoryManager.cs:24`）、`RoomManager.rooms`（`List<Room>`，下标即 ID，`RoomManager.cs:23`）、`Grid.connections`（`HashSet<IPluggable>`，`Grid.cs:19`）、`jobQueue`（`SortedList` + 等待/不可达字典，见 §6）。
- 索引/查找：`World.GetTileAt(x,y,z)` O(1) 边界检查（`World.cs:187-195`）；`Tile.Furniture/Inventory/Room` 直接字段；`FurnitureManager.CountWithType/Find` 线性（`FurnitureManager.cs:160-176`）；`InventoryManager.HasInventoryOfType/GetPath...` 按类型字典；`CharacterManager.GetFromName` 线性（`CharacterManager.cs:74-85`）；`PrototypeMap<T>` 字典按 `Type`。
- 销毁：移除 `Tile.Furniture=null`（`Tile.UnplaceFurniture`，`Tile.cs:185-204`）→ 触发 `Furniture.Removed`（`Furniture.cs:918-921`、`:1023-1026`）→ `FurnitureManager.OnRemoved` 从列表移除、反注册 TimeManager 更新器、`jobQueue.ReevaluateReachability()`（`FurnitureManager.cs:227-235`）；库存归零由 `InventoryManager.CleanupInventory` 从类型列表移除并清空 `Tile.Inventory`（`InventoryManager.cs:343-360`）；`World` 析构取消 TimeManager 订阅（`World.cs:80-84`）；房间从 `rooms` 列表移除（`RoomManager.cs:145-164`），但 `Room.ID` 依赖 List 下标，存在复用/漂移问题（`Room.cs:32-38`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**

- 两级图：`Path_TileGraph`（每瓦片节点，8 邻 + 垂直邻边，边权 `PathfindingCost`，`Path_TileGraph.cs:71-101`）与 `Path_RoomGraph`（房间节点，出口边权 1，室外边 10，`Path_RoomGraph.cs:55-110`）；`Pathfinder` 对“找库存/找家具”先用 `RoomPath_AStar` 的房间级 A* 定位房间，再在目标房间内枚举候选取距出口最近者，最后瓦片级 `FindPathToTile`（`Pathfinder.cs:74-135`、`200-236`）；房间级失败回退 Dijkstra 瓦片搜索（`:109-124`）。
- 复杂度：瓦片 A* 最坏 O(E log V)（`PathfindingPriorityQueue` 为二叉堆，`PathfindingPriorityQueue.cs` 144 行）；房间 A* 的 V 为房间数，显著小于瓦片数；`GetNeighbours` 每次分配 `Tile[10]` 并 LINQ 过滤（`Tile.cs:367-399`），有 GC 开销。
- 缓存与失效：`World.tileGraph/roomGraph` 惰性重建（`Path_AStar.cs:48-51`、`World.cs:205-208`、`:449-450`）；瓦片类型变化时 `RegenerateGraphAtTile(t)` 与 `t.Down()`（`World.cs:589-603`）；家具创建时若 `MovementCost != 1` 只重建该格邻域（`World.cs:560-575`）；`Pathfinder.Cache`（LRU 容量 20，`Cache.cs:16-67`）无调用点，实际没有路径缓存。

**(7) 世界如何生成、随机性/种子如何管理？**

新建世界时 `World` 构造取随机种子或 `SceneController.Seed`（`World.cs:53-59`），`WorldGenerator.Generate(world, seed)` 先 `ReadXML(world)`（`WorldGen/default.xml`：Asteroid 参数、StartArea 文件名、Wallet 币种），`world.ResizeWorld(width,height,depth)` 把起始区域居中平移并扩容（`WorldGenerator.cs:54-55`、`World.cs:373-434`），再 `Random.InitState(seed)`（`WorldGenerator.cs:57`）并按公式生成小行星（`64-66`）——`GeneratePoints` 最远点采样（有循环变量 bug，`:116`）、`GrowAsteroid` 随机递归（`:150-166`）、`PlaceAsteroidChunk` 放 `astro_wall` 与矿种（`:168-208`）。起始区域 `DefaultStartArea.sav` 用 `World.ReadJson` 载入（`WorldGenerator.cs:286-289`），因此起始地图、房间气体、家具均由同一 JSON 定义。随机性来源：`UnityEngine.Random`（全局状态）与 `System.Random`（`HeadlineGenerator.cs:27`）；存档同时写入 `Seed` 与 `RandomState`（`Random.state` 经 `JsonUtility` 序列化，`World.cs:293-306`、`:311-312`），读档恢复 `Random.state`（`World.cs:344`、`:299-306`）。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**

覆盖：`Seed`、`RandomState`、`Width/Height/Depth`、`Rooms`（气体总量）、`Tiles`（非空瓦片的 X/Y/Z/TimesWalked/RoomID/Type）、`Inventories`、`Furnitures`（坐标/类型/旋转/参数）、`Utilities`、`RoomBehaviors`（Room 下标 + Behavior 类型）、`Characters`（名称/坐标/颜色/携带库存/Needs）、`CameraData`、`Skybox`、`Wallet`、`Time`（GameTime）、`Scheduler`（事件名/冷却/等待/重复）（`World.cs:308-329`）。一致性设计：读档顺序固定（`SetupWorld → Rooms → Tiles → Inventories → Furnitures → Utilities → RoomBehaviors → Characters → CameraData → Skybox → Wallet → Time → Scheduler → 重建 tileGraph`，`World.cs:337-366`）；读取瓦片时不触发放泛洪（`Tile.cs:584-596`）；`StartArea.sav` 只是缺省字段子集，靠 `worldJson["Key"] != null` 兼容（`World.cs:339-365`、`CharacterManager.cs:119-126`）。缺口：无版本号/迁移（`World.cs:24` 占位符）；`Parameter.ToJson` 多键丢失（`Parameter.cs:242-255`）；`Character` 不恢复 `Needs/Stats` 且 `ToJSon` 把 stats 写错对象（`Character.cs:371-408`、`CharacterManager.cs:119-160`）；`RoomID`/`RoomBehaviors.Room` 用 List 下标（`Room.cs:32-38`、`RoomBehavior.cs:411`）；`GameEventManager` 不存档（`GameEventManager.cs:19-25`）；`Job`/`JobQueue`/`Characters` 的 State 不存档。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**

- 最大瓶颈（按复杂度）：① 每瓦片/每家具一个 GameObject 的呈现层（5 万格即 5 万+对象，`TileSpriteController.cs:42-61`、`WorldController.cs:89-95`）；② `Path_AStar` 每次新建容器且 `tileGraph==null` 时全图重建（`Path_AStar.cs:36-135`、`Path_TileGraph.cs:18-55`），且无路径缓存接入（`Cache.cs` 未用）；③ 房间 BFS 与温度矩阵全图重算（`RoomManager.cs:456-556`、`TemperatureDiffusion.cs:145-179`）；④ 每帧数组拷贝（`TimeManager.cs:224-236`）与 `GetNeighbours` 的数组/LINQ 分配（`Tile.cs:367-399`）；⑤ 每慢帧遍历带 `OnUpdate` 的家具并调 Lua，作者注释自认仓储在大量家具下开销过大（`Furniture.lua:166-172`）。
- 作者的手段：相位事件 + 10 桶慢更 + 累计 dt（`TimeManager.cs:19-37`、`:223-250`）；`recomputeOnNextUpdate` 脏标记与按需重算（`TemperatureDiffusion.cs:23`、`:131-143`）；寻路图增量重建与惰性失效（`World.cs:560-575`、`:589-603`、`:205-208`）；电网/液网 1 秒节流（`PowerNetwork.cs:18`、`:173-183`）；覆盖层 5 秒节流 + 色带采样缓存（`OverlayMap.cs:370-393`、`:470-500`）；Sprite 事件驱动、仅变化时换图（`FurnitureSpriteController.cs:206-253`）；Tile 贴图仅跨越 `WalkCount` 阈值时切换（`TileSpriteController.cs:81-98`）；`Utility.UpdateGrid` 用 `gridUpdatedThisFrame` + `RunNextFrame` 防抖（`Utility.cs:598-609`）；存档写盘放后台线程（`WorldController.cs:207-212`）。没有任何多线程模拟、SIMD 或 GPU 计算。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**

- **仅数据/脚本扩展（零 C# 改动）**：新家具/设备 → `Furniture.xml` + `Furniture.lua`（`Furniture.cs:676-805`、`EventAction.cs:102-111`）；新事件剧本 → `GameEvents.xml` + `GameEvent.lua`（`GameEvent.cs:95-143`）；周期世界事件/天灾 → `Scheduler.ScheduleEvent(name, cooldown, repeatsForever)` + `SheduledEvents.xml`/`ScheduledEvent.lua`（`Scheduler.cs:77-102`、`ScheduledEvent.cs:97-115`）；新数据图层 → `Overlay.xml` + `Overlay.lua`（`OverlayMap.cs:253-305`）；新瓦片/物品/需求/房间行为 → 对应 XML。
- **控制台/调试**：`ConsoleCommands.xml` 注册命令，或用 `Run_LUA` 直接执行 Lua（`ConsoleCommands.xml:14` 附近、`DevConsole.cs:280-330`）；`ModUtils` 暴露日志/夹取/查组件（`ModUtils.cs:67-150`）。
- **高优先级玩法（多步复合）**：新增 `RoomBehavior` 原型与 Lua 事件（`RoomBehavior.cs:202-257`、`:387-420`）可把“一片区域 + 所需建筑”变成可编程对象（做“祭坛/王座/传送门”类区域能力）；新增 `OrderAction` 子类（`OrderAction.cs:37-109`）可给任意家具加“祝福/献祭/研究”等右键订单并复用 Job/Character 状态机；给 `Furniture` 增组件子类（`BuildableComponent.cs:108-131`）可加神力接口（如 `DivinePower`）并复用 `CanFunction/Needs` 图标与慢更。
- **直接改模型的最小点**：`World` 上挂新 Manager（仿 `ShipManager/GameEventManager`，`World.cs:454-468`）并在 `World.ToJson/ReadJson` 加键；`Character`/`Furniture` 的 `EventActions` 加新事件名并在 C# 触发点 `Trigger(...)`；`Tile` 增字段并同步 `Tile.ToJson/FromJson`。注意若需持久化，务必修掉 `Parameter.ToJson` 多键问题并给新字段加版本号。
