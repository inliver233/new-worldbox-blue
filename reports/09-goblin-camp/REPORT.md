# 09-goblin-camp 深度调研报告：Goblin Camp

> 说明：本报告只依据 `repos/09-goblin-camp` 源码与仓库文档；`路径:行号` 均相对于仓库根目录。`[自述]` 表示项目自身 README/文档的说法，`[推断]`/`[归纳]` 表示作者基于源码的推断或归纳。核心源文件（`GCamp.cpp`、`Game.cpp`、`NPC.cpp`、`JobManager.cpp`、`Job.cpp`、`KuhnMunkres.cpp`、`StockManager.cpp`、`Construction.cpp`、`Stockpile.cpp`、`Map.cpp`、`Squad.cpp`、`Faction.cpp`、`Events.cpp`、`Serialization.cpp`、`Item.cpp`、`Container.cpp`、`Spell.cpp`、`StatusEffect.cpp`、`Farmplot.cpp`、`Water.cpp`、`Fire.cpp`、`Weather.cpp`）均已分段精读。

## 0. 元信息与仓库速览

| 项 | 值 | 证据 |
|---|---|---|
| 项目 / 仓库 | Goblin Camp / https://github.com/Andres6936/GoblinCamp | 任务书；`Readme.md:1-11` |
| 本地路径 | `repos/09-goblin-camp` | — |
| commit | `20ab0f8af223a3e54a12964c15542ace65bfa1c7`（2026-08-09T19:25:30-05:00，仅 1 个提交，"Replace BOOST_FOREACH with range-based for loops"） | `git log -1`、`git rev-list --count HEAD` |
| 规模 | 445 文件，约 51MB；`Source/` 32,169 行 + `Include/` 10,165 行 = 42,334 行 C++（226 个 `.cpp/.hpp`）；`Library/` 下 Python 431 行、核心 `.dat` 4,704 行 | `find`/`wc` 统计 |
| 语言/依赖 | C++（顶层 `-std=c++11`，`Source/CMakeLists.txt:15` 设 C++17）；Boost（thread/system/filesystem/serialization/iostreams）、SDL、SDL_image、OpenGL、zlib、PNG、vendored libtcod + CPM Doryen；残留 `FIND_PACKAGE(PythonLibs 2.7)`（`CMakeLists.txt:26`） | `CMakeLists.txt:6-39` |
| 许可证 | GPLv3 | `Goblin Camp/COPYING.txt:1-2` |
| 维护状态 | 原始项目 2011 年后停滞；本仓库是可构建的现代化快照（主菜单 "Goblin Camp V2021"，`Source/Util/GCamp.cpp:373`），大量功能被注释或半成品 | `Readme.md:11`、`BUILD.using_cmake.md:1-3`、`Goblin Camp/Readme.txt`（自述至 0.21） |
| 一句话定位 | 受 Dwarf Fortress / Dungeon Keeper / Anno 1404 启发的 roguelike 殖民地建造游戏，核心是“宏观管理经济与军事”（`Readme.md:3-5`），libtcod 字符/瓦片渲染的经典 C++ 样本 | `Readme.md:3-5` |

本章要点：
1. 仓库是**单提交快照**而非完整历史，读不到原 Bitbucket 演进，只能从代码注释中的版本迁移痕迹（如 `Source/Mechanism/Camp.cpp` 文件头 `//Version 2 = 0.2 - diseaseChance`、`Include/Goblin/Mechanism/Camp.hpp:102`）反推演化。
2. 原始版权均为 "Copyright 2010-2011 Ilkka Halila"（各 `.cpp` 首行），现代分支的改动集中在构建系统（CMake）、C++11/17 兼容、容器遍历替换（顶层 CMakeLists 注释 `# FIXME move to add_compile_options() later`，`CMakeLists.txt:6`）以及新 `Statistics` 类重写。
3. 依赖中的 Python 2.7 查找已无对应链接目标，[归纳] 是脚本引擎停用后的遗留（详见第 7、12 章）。

## 1. 项目定位与架构总览

### 1.1 设计目标

游戏不直接操控个体：玩家划定砍树/采集/挖掘/水区等设计区，放置建筑（`Library/gcamp_core/constructions.dat`）、堆积区（Pile/Stockpile）与农田，设定各类物品的“最低保有量”；`StockManager` 每秒根据缺口自动生成采集与生产作业，`JobManager` 每秒用匈牙利算法把作业匹配给空闲 NPC；军事上玩家创建 `Squad` 并下 Guard/Patrol/Follow 命令与武器护甲类别，小队成员在每次思考时优先执行小队命令。经济—库存—任务—人力—军事这条链是本仓库最有价值的部分。

### 1.2 目录职责

| 目录 | 职责 | 代表文件（行数） |
|---|---|---|
| `Source/Util`、`Include/Goblin/Util` | 入口、主循环、全局单例、统计 | `GCamp.cpp`（1,066 行）、`Game.cpp`（3,004 行）、`Statistics.cpp` |
| `Source/Eden`、`Include/Goblin/Eden` | 地图、自然物、渲染抽象 | `Map.cpp`（约 850 行）、`NatureObject.cpp`、`MapRenderer.hpp` |
| `Source/Entity` | 实体：NPC、Item、Container、Tile、Entity | `NPC.cpp`（约 3,650 行）、`Item.cpp`（约 760 行）、`Container.cpp`、`Tile.cpp` |
| `Source/Task` | 作业/任务/匹配 | `Job.cpp`、`JobManager.cpp`、`Task.cpp`、`KuhnMunkres.cpp` |
| `Source/Mechanism` | 建筑、库存、阵营、事件、水、火、天气、农田、刷怪池、小队 | `Construction.cpp`、`StockManager.cpp`、`Stockpile.cpp`、`Faction.cpp`、`Events.cpp`、`Water.cpp`、`Fire.cpp`、`Weather.cpp`、`Squad.cpp` |
| `Source/Config` | 配置、存档序列化、Mod、路径、瓦片集 | `Serialization.cpp`、`Mods.cpp`、`Data.cpp`、`Config.cpp` |
| `Source/Graphics`、`Source/User` | libtcod 控制台/瓦片集渲染、手写 UI | `TCODMapRenderer.cpp`、`Tile/OGL/OGLTilesetRenderer.cpp`、`User/Interface/SquadsDialog.cpp` |
| `Source/Scripting` | Boost.Python 绑定，**未纳入 `Source/CMakeLists.txt` 构建** | `Engine.cpp`、`Event.cpp`、`API/*.cpp` |
| `Library/gcamp_core/*.dat` | 数据驱动定义 | `items.dat`（2,158 行）、`creatures.dat`（1,319 行）、`constructions.dat`（713 行） |
| `Library/gcamp/*.py` | Python 包装与教程，随脚本引擎停用而失效 | `config.py`、`events.py`、`gcamp_core/tutorial.py` |

### 1.3 入口与初始化流程

`GCMain`（`Source/Util/GCamp.cpp:69-142`）：`Paths::Init()` → `Random::Init()` → `Config::Init()` → `TCOD_sys_startup()` → `Data::LoadConfig()`/`LoadFont()` → `Game::Inst()` → `Game::LoadingScreen(&Mods::Load)`（`GCamp.cpp:89`）→ 扫描参数 `-boottest`/`-dev`（101-116）→ `MainMenu()`（119）→ 退出时（若启用 `CHK_MEMORY_LEAKS`）删除各单例（129-139）。
`Game::Inst()` 首次调用创建单例并 `Init(!initializedOnce)`（`Source/Util/Game.cpp:110-119`）；`Game::Init`（`Game.cpp:673-714`）读取分辨率/全屏、计算字符网格尺寸 `WindowConfig::setWidth(width / charWidth)`、`srand((unsigned int)std::time(0))`（695）、固定用 `TCOD_RENDERER_SDL` 初始化 root 控制台（注释说明 GLSL 在 ATI 驱动退出时崩溃，697-702）、新建 `buffer` 离屏控制台并 `ResetRenderer()`、构造 `events`、初始 `season = LateWinter`（随后 `StartNewGame` 设为 EarlySpring，`GCamp.cpp:187`）。

### 1.4 依赖方向与分层边界

依赖大致为：`Util(GCamp/Game)` → 所有子系统；`Task` → `Entity`/`Mechanism`（`Include/Goblin/Task/Job.hpp:27` 直接 include `Construction.hpp`，`Job.cpp:30-34` include `Game/MapMarker/Stockpile/Door/Farmplot`）；`Mechanism` ↔ `Entity`（`NPC.cpp` 直接调用 `JobManager/StockManager/Map/Camp/Faction`）；`Graphics`/`User` → `Util/Game` 与 `Mechanism`。没有严格分层，而是**单例 + 全局 `shared_ptr` 注册表**：`Game` 持有几乎所有实体容器（`Include/Goblin/Util/Game.hpp:110-161`），`Faction::factions`、`NPC::Presets`、`Item::Presets`、`Construction::Presets`、`Spell::Presets` 为全局静态。

本章要点：
1. `GCMain` 里 `Script::Init(args)`、`Script::Shutdown()` 均被注释（`GCamp.cpp:78, 127`），`ConfirmStartNewGame` 的 `Script::Event::GameStart()` 同样被注释（`GCamp.cpp:327`）；[归纳] 现代分支只保留了 C++ 核心可运行路径。
2. `Game::Init` 同时调用 `srand(time(0))`（`Game.cpp:695`）与 Boost.Random 封装（`Source/Math/Random.cpp` 全局 `Random::Generator`），存在两套随机源；[推断] 依赖 C `rand()` 的第三方库（libtcod/地形）与游戏逻辑随机相互独立。
3. `Game::ProgressScreen`（`Game.cpp:613-652`）把耗时回调放到独立 `boost::thread` 并用 `boost::promise/unique_future::timed_wait(500ms)` 在主线程轮播加载动画，注释标注 `// XXX heavily experimental`（621）且规定回调访问 `TCODConsole::root` 前必须持 `loadingScreenMutex`（618-619）；[归纳] 加载/存档期间存在跨线程访问共享世界状态的窗口，是潜在竞态来源。
4. 地图 500×500 为编译期常量（`Source/Eden/Map.cpp:37-38`），且 `Map` 构造函数在 `Game::Inst()` 时即分配 50 万格瓦片与缓存（`Map.cpp:43-46`），[推断] 内存与启动成本固定且不可配置。

### 1.5 全模块覆盖表（每个顶层模块一行）

| 顶层模块/目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `Source/Util` | 入口、主循环、全局状态单例、统计 | `GCamp.cpp`（1,066 行）、`Game.cpp`（3,004 行）、`Statistics.cpp`（220 行） | 是（GCamp 全文；Game 几乎全文；Statistics 全文） | `GCMain` → `MainMenu` → `MainLoop`；`Game::Update` 分层调度；`Statistics` 计数 | 分层 tick、月度结算、`ProgressScreen` 后台加载、`GetProgressionLevel` 多条件判定 |
| `Include/Goblin/Util` | 上述模块头文件与常量 | `Game.hpp`、`GCamp.hpp`（`UPDATES_PER_SECOND`）、`Statistics.hpp`、`Flossy.hpp`（格式化） | 是（关键头） | 常量/枚举/`Game` 字段声明 | 常量集中定义（但硬编码无法配置） |
| `Source/Eden`、`Include/Goblin/Eden` | 地图、自然物、渲染抽象 | `Map.cpp`（853 行）、`NatureObject.cpp`（267 行）、`MapRenderer.hpp`、`MapMarker.hpp` | 是（Map 全文；NatureObject 分段） | 500×500 瓦片、`CacheTile` 脏缓存、流向场、腐败、`Naturify` | 脏瓦片+只读缓存、流向场、`MapRenderer` 抽象 |
| `Source/Entity` | 实体、NPC AI、物品、容器、瓦片 | `NPC.cpp`（3,634 行）、`Item.cpp`（829 行）、`Tile.cpp`（528 行）、`Container.cpp`（280 行）、`Entity.cpp`（156 行） | 是（Tile/Container/Entity 全文；NPC/Item 大段） | `Think()` 状态机、需求/恐慌/装备、弹道、容器容量 | 需求抢占、显式装备槽、弹道高度、`ContainerListener` |
| `Source/Task` | 作业/任务/匹配 | `JobManager.cpp`（589 行）、`Job.cpp`（471 行）、`Task.cpp`（33 行）、`KuhnMunkres.cpp`（147 行） | 是（全文） | 优先级队列、前置/父作业、预留、匈牙利匹配（≤20×20） | 最值得抄的调度骨架（见 ESSENCE 第 1 条） |
| `Source/Mechanism` | 建筑、库存、阵营、事件、水、火、天气、农田、刷怪池、小队、状态 | `Construction.cpp`（1,189 行）、`StockManager.cpp`（465 行）、`Stockpile.cpp`（898 行）、`Faction.cpp`（520 行）、`Events.cpp`（414 行）、`Water.cpp`（401 行）、`Fire.cpp`（264 行）、`Weather.cpp`（237 行）、`StatusEffect.cpp`（477 行）、`Squad.cpp`（192 行）、`SpawningPool.cpp`（376 行）、`Camp.cpp`（295 行）、`Farmplot.cpp` | 是（多数全文；Stockpile/Construction/NPC 相关段精读） | 最低库存派单、配方生产、入库需求、阵营目标机、事件节律、水/火/天气 | 宏观经济闭环、配方→工坊自动绑定、容器需求再平衡、阵营目标机 |
| `Source/Config` | 配置、存档、Mod、路径、瓦片集元数据 | `Serialization.cpp`（267 行）、`Mods.cpp`（226 行）、`Data.cpp`（356 行）、`Config.cpp`（181 行）、`Paths.cpp`、`WindowConfig.cpp`、`Tilesets.cpp` | 是（Serialization/Mods/Config 全文；Data 分段） | 二进制+可选 zlib 存档、类版本迁移、TCODParser `.dat` 加载、同名覆盖 | 存档头/版本纪律、Mod 加载顺序、便携模式 |
| `Source/Graphics`、`Include/Goblin/Graphics` | libtcod 控制台渲染、瓦片集（OGL/SDL）、UI 绘制 | `TCODMapRenderer.cpp`（258 行）、`Tile/TileSetRenderer.cpp`（553 行）、`OGLTilesetRenderer.cpp`、`UI.cpp` | 部分（TCOD 全文关键段；TileSet 接口/OGL 着色器片段） | 离屏 `buffer`+blit/flush；逐格绘制；GLSL 瓦片着色器 | 渲染抽象边界；逐格重绘性能陷阱 |
| `Source/User`、`Include/Goblin/User` | 手写 UI 控件与对话框、输入 | `SquadsDialog.cpp`（325 行）、`StockManagerDialog.cpp`、`SideBar.cpp`、`Menu.cpp`、`Announce.cpp`、`DevConsole.cpp` | 部分（SquadsDialog/Announce/Menu 关键段） | 控件树 + `std::function` 回调；消息队列；鼠标/键盘菜单 | 即时 UI 参考；命令按钮与 AI 分支不同步的反面案例 |
| `Source/Scripting`、`Include/Goblin/Scripting` | Boost.Python 2.7 绑定与事件桥（未编译进主程序） | `Engine.cpp`、`Event.cpp`、`API/Functions.cpp`、`API.cpp` | 部分（入口/事件/停用点） | Python 嵌入、`apiVersion` 协商、事件监听 | 停用功能的反面教材；版本协商思路可借鉴 |
| `Source/Platform` | 各平台入口、Data 实现、崩溃处理 | `unix/main.cpp`、`windows/main.cpp`、`windows/CrashHandler.cpp`、`linux/DataImpl.cpp` 等 | 未精读（仅入口 `GCMain` 调用点） | `main` 转 `GCMain(args)`；Windows 崩溃报告 | 平台层极薄，跨平台主要靠 libtcod/SDL |
| `Source/Log` | Boost.Iostreams tee 日志 | `Logger.cpp`（64 行）、`Logger.hpp` | 是（头文件 + 行数确认） | `LOG/LOG_FUNC` 宏，同时写文件与 stderr | 简单宏日志 |
| `Source/Math` | 随机数与掷骰 | `Random.cpp`（344 行） | 是（全文） | `boost::rand48` 封装 + 全局生成器 + 均匀分布/骰子 | 全局 RNG 不支持确定性回放的反面案例 |
| `Source/Geometry` | 坐标与方向 | `Coordinate.cpp`（94 行）、`Coordinate.hpp` | 是（测试覆盖其方向映射 `TestCoordinate.cpp`） | 八方向枚举与相对坐标、`Shrink`/`insideExtent` | 小巧值类型 |
| `Source/Screen` | 统计展示屏 | `StatisticsDisplay.cpp`（89 行） | 是（行数/接口确认） | 游戏结束统计界面 | 可扩展为数据面板 |
| `Library/gcamp_core` | 核心数据定义 | `items.dat`、`constructions.dat`、`creatures.dat`、`factions.dat`、`wildplants.dat`、`spells.dat`、`names.dat`、`tutorial.py` | 是（各类抽样/全量 faction/spells） | TCODParser 文本预设、配方与建筑绑定、TCODNamegen 音节 | 数据驱动模板 |
| `Library/gcamp` | Python 包装库 | `config.py`、`events.py`、`ui.py`、`entities.py`、`log.py`、`utils.py` | 部分（config/events 头部） | 暴露 `_gcampconfig`/`_gcampapi` | 随脚本引擎失效 |
| `Library/tilesets_core/default` | 默认瓦片集资源与 `tilesetV2.dat` | 三个 PNG + `tilesetV2.dat` | 未精读（二进制/图像） | V2 瓦片集定义 | 瓦片集 Mod 示例 |
| `Library/__gcdevconsole__.py` | 开发控制台 Python 入口 | 单文件 | 未精读 | 供 `DevConsole` 使用 | 已失效 |
| `Goblin Camp/` | 打包资源、README、GPL、crash-reporter（C# WinForms） | `Readme.txt`、`COPYING.txt`、`crash-reporter/*.cs` | 部分（Readme 前 200 行；crash-reporter 未读） | Windows 崩溃上报 | 无运行时价值 |
| `Test/Unit`、`Test/Mock/FakeIt` | 单元测试与 mock 库 | `TestCoordinate.cpp`、FakeIt 头文件 | 是（唯一测试文件全文） | doctest 仅测 `Coordinate` | 测试覆盖极低的警示 |
| `tools/` | 打包/生成脚本 | `bundle-boost.py`、`gather-dlls.py`、`generate-solution.py`、`generate-version.py` | 未精读 | 旧 Windows 打包流程 | 无运行时价值 |
| `vendor/libtcod` | 第三方 libtcod 源码与头文件 | `include/`、`src/` | 未精读（第三方） | 控制台/寻路/地形/解析器 | 依赖版本旧（`vendor/python-modules` 供 Python 2.7） |
| `CMakeModules`、顶层构建 | CPM、CMake 工程 | `CMakeLists.txt`、`CMakeModules/CPM.cmake` | 是（顶层与 Source 构建文件） | C++17、Boost/SDL/libtcod 依赖、CPM 拉取 Doryen | 现代化改造仅到“能构建” |
| `Documentation/` | 开发指南与构建说明 | `dev-guide.rst`（全 TODO）、`build-readme.rst` | 是（dev-guide 全文） | 文档为空壳 | 文档债警示 |

**精读文件清单与逐文件台账见 `READING_LOG.md`；精华卡见 `ESSENCE.md`；字段表/常量表/公式/锚点索引见 `APPENDIX.md`。**

## 2. 核心模拟循环与时间调度

### 2.1 关键常量参数表

| 常量 / 参数 | 值 | 位置 | 含义 |
|---|---|---|---|
| `UPDATES_PER_SECOND` | 25 | `Include/Goblin/Util/GCamp.hpp:18` | 固定逻辑帧率（tick/s） |
| `MONTH_LENGTH` | `25*60*4 = 6000` tick（≈4 分钟） | `Include/Goblin/Util/Game.hpp:43` | 1 游戏月；12 季/年（`Game.hpp:47-61`） |
| `Season` 枚举 | EarlySpring…LateWinter 共 12 值 | `Game.hpp:47-61` | 一年 12 季 |
| 月度固定事件 | 每 6000 tick +`Stats::AddPoints(10U)`、修建筑、季节推进、年龄/自动存档 | `Source/Util/Game.cpp:1082-1142` | 宏观结算块 |
| 水节点抽样 | `Random::Generate(49)==0`（≈1/50）+ 末尾 10 个 | `Game.cpp:1150-1178` | 每 2 秒左右全覆盖 |
| 自由物品入库扫描 | `Random::Generate(125-1)==0` 或刷新标志；≥100 时抽查 1/4 | `Game.cpp:1220-1245` | 约 5 秒一次 |
| 小队成员补员 | 每 25 tick（`time % 25 == 0`） | `Game.cpp:1248-1255` | 1Hz |
| `StockManager::Update` / `JobManager::Update` | 每 25 tick | `Game.cpp:1257-1259` | 1Hz |
| `Events::Update` / `Map::Update` | 每 tick | `Game.cpp:1261-1263` | 内部再按概率抽签 |
| 自然物 `Naturify` | 1/25 概率随机一格 | `Source/Eden/Map.cpp:748-754` | 约 1 格/秒 |
| NPC 思考频率 `thinkSpeed` | `UPDATES_PER_SECOND/5 = 5`（约 5Hz） | `Source/Entity/NPC.cpp:109, 663-701` | `timeCount` 累积 |
| 口渴/饥饿/疲劳阈值 | 15,000 / 36,000 / 18,000 tick（10 分钟 / 6 个月 / 12 分钟） | `Include/Goblin/Entity/NPC.hpp:41-43` | 需求计时 |
| 视线距离 `LOS_DISTANCE` | 12 | `NPC.hpp:38` | `ScanSurroundings` 边界盒 |
| 实体高度 `ENTITYHEIGHT` | 5 | `Include/Goblin/Entity/Entity.hpp:29` | 低于此高度弹道可命中 |
| 安全月 `safeMonths` | 初始 3 个月 | `Game.hpp:85, 89` | 开局不刷敌 |
| 敌人刷新抽签 | 1/(25·60·15) 或累计 >25 分钟强制 | `Source/Mechanism/Events.cpp:58-59` | 敌袭节奏 |
| 良性动物 | 1/(25·60·2) 抽签，总数上限 20，距营地 ≥100 | `Events.cpp:65-69, 169` | 生态填充 |
| 移民抽签 | `existingImmigrants < OrcCount/7` 且 1/(25·60·30) | `Events.cpp:78-79` | 人口增长 |
| 火灾温度上限 / 飞溅间隔 | 800；`inverseSparkChance = 150 - max(0,(T-50)/8)` | `Source/Mechanism/Fire.cpp:74, 100-102` | 火势模型 |
| 指派矩阵上限 | 20（menial / expert 各自） | `Source/Task/JobManager.cpp:392-402` | 匈牙利算法规模控制 |
| 寻路线程上限 | 12（全局静态计数） | `NPC.cpp:1724, 1736` | 并发寻路 |
| 重复寻路周期 | 约 2 秒（`Random::Generate(49)==0`） | `NPC.cpp:1150` | KILL 追击 |
| 存档压缩等级 | zlib level 6，格式版本 0x01，魔术字 0x47434d50 | `Source/Config/Serialization.cpp:94-97, 178-193` | 存档头 |

### 2.2 主循环结构

`MainLoop()`（`Source/Util/GCamp.cpp:144-180`）：`targetMilli = 1000 / UPDATES_PER_SECOND`（=40ms，154）；循环条件 `game->Running()`，每轮：检查 `Game::ToMainMenu()` → `UI::Inst()->Update()` → 若未暂停则 `game->Update()` 与 `Announce::Inst()->Update()` → 按 `update` 状态绘制 `Draw()+FlipBuffer()`（`halfRendering` 配置下隔帧绘制，151-152、168-172）→ 用 `TCODSystem::getElapsedMilli()` 计算耗时并 `sleepMilli(targetMilli - elapsed)` 补齐（174-176）。
**无变速/多档速度**，只有 `Paused()`；逻辑与渲染在同一主线程（寻路线程除外）。

### 2.3 `Game::Update()` 分阶段顺序与原因

`Source/Util/Game.cpp:1079-1347` 每 tick 顺序执行：
1. `++time`；若 `time >= MONTH_LENGTH` 则 `time -= MONTH_LENGTH` 并执行月度块（1082-1142）：`Stats::AddPoints(10U)`、`safeMonths--`、遍历 `staticConstructionList/dynamicConstructionList` 调 `SpawnRepairJob()`、季节递增、按季节播报；`EarlySpring` 时 `++age` 并按配置自动存档 `autosave1/autosave2`（1103-1110）；`SpawnTillageJobs()`（春）/`DecayItems()`（夏秋冬）/`DeTillFarmPlots()`（EarlyWinter）。注意 `EarlySpring` 分支缺 `break`，会落入 `Spring/LateSpring` 的 `SpawnTillageJobs()`（1111-1113），[推断] 属有意的 fall-through（春初也要播种），但风格脆弱。
2. 水节点抽样更新（1144-1178）：注释解释“更新一个水格会连带更新邻居，只随机更新 1/50 把 CPU 负载降下来，25Hz 下每个节点约 2 秒一次，玩家感知上足够”；末尾 10 个强制更新使新水（护城河）快速流动。
3. 全量 NPC 循环：`npc->Update()`，未死则 `npc->Think()`，收集死/逃者到 `npcsWaitingForRemoval`（1180-1186）；接着 `JobManager::Inst()->AssignJobs()`（1187）；再移除死亡 NPC（1189-1192）。
4. 动态建筑 `Update()`（1194-1197，农田/刷怪池/陷阱/门等）；`stoppedItems` 落地后按 `condition==0` 移除并清 `flyingItems`（1199-1210）；`flyingItems` 逐 tick `UpdateVelocity()`（1212-1215）。
5. 自由物品自动入库（1217-1245）。
6. 慢系统：小队 `UpdateMembers()`、`StockManager::Update()`、`JobManager::Update()`、进度等级与 `Camp::Update()`，均 1Hz（1248-1281）。
7. `events->Update(safeMonths > 0)`（1261）、`Map::Update()`（1263，内部 Naturify 抽样/标记/天气/缓存刷新）。
8. `delays` 延迟回调队列递减执行（1283-1299）；人口为 0 触发 game-over 询问（1301-1308）。
9. 火节点 50% 概率 `Update()` 并移除熄灭节点（1310-1328）；法术速度更新（1330-1341）；`Faction::factions[1..]` 的 `Update()` 累加 `activeTime`（1343-1346）。

### 2.4 端到端调用链（一）：一次自动生产与入库

以玩家建好 `Saw pit` 并将 `Wood plank` 最低库存设为正值后的典型链路为例：

1. `Game::Update` 每 25 tick 调 `StockManager::Update()`（`Game.cpp:1257`）。
2. `StockManager::Update` 遍历物品类型，计算 `difference = minimums[type] - typeQuantities[type]`；对工坊品查找 `workshops.equal_range(producers[type])`，按 `jobCount = min(max(1, difference/workshopCount), 10)` 调用 `worki->second.lock()->AddJob(type)`（`Source/Mechanism/StockManager.cpp:130-296`）。
3. `Construction::AddJob` 把 `ItemType` 压入 `jobList`；若此前为空则 `SpawnProductionJob()`（`Source/Mechanism/Construction.cpp:284-294`）。
4. `SpawnProductionJob` 对 `Item::Components(jobList.front())` 逐个 `Game::FindItemByCategoryFromStockpiles(comp, Center(), APPLYMINIMUMS)` 查库存并临时 `Reserve(true)` 验证，随后解预留；为每个原料创建 `Pickup ...` 子作业（`FIND→MOVE→TAKE→MOVE(容器)→PUTIN`），`newPickupJob->Parent(newProductionJob)`，加入 `newProductionJob->PreReqs()`；主生产作业带 `MOVE(生产位)→USE(建筑)` 入队（`Construction.cpp:795-866`）。若缺料则 `jobList.pop_front()` 并返回 false（818-822）。
5. `JobManager::AddJob`：`Attempt()` 失败/越界/火区不允许则进 `failList`；前置未完成则 `Paused(true)` 进 `waitingList`，否则进 `availableList[priority]`（`JobManager.cpp:44-62`；`Job.cpp:166-169, 295-342`）。
6. 同一 tick 的 `AssignJobs` 收集空闲的 menial/expert NPC 与可用作业（各上限 20），构造 `10000 - 距离`（工具不符 `-2000`）矩阵并 `FindBestMatching`（Hungarian），对配对者 `job->Assign(uid)`、`npc->StartJob(job)`（`JobManager.cpp:376-518`；`Source/Task/KuhnMunkres.cpp:19-147`）。
7. NPC 此后在 `Think` 每 5 tick 推进任务：`FIND` 经 `FindItemByCategoryFromStockpiles` 找到并 `ReserveEntity`，`TAKE` 调 `PickupItem`，`PUTIN` 调 `Container::AddItem`（容量检查、通知监听者）；完成最后一个 pickup 任务后 `TaskFinished` → `job->Complete()`（`NPC.cpp:208-266, 811-867, 978-991`）。
8. 下一 tick `AssignJobs` 之前先执行过 `JobManager::Update()`（每 25 tick）：`waitingList` 中 `PreReqsCompleted()` 的父作业被 `Paused(false)` 并重新 `AddJob`（`JobManager.cpp:172-214`）。
9. 父作业被指派后 `USE` 每 tick 调 `Construction::Use()`：`++progress`，达到 100 时按类别匹配容器内原料，取 `containIn` 作为成品容器、`fruits` 作为副产物（如浆果酿酒返还种子），循环 `Item::Presets[jobList[0]].multiplier` 次 `Game::CreateItem(...)`，每次 `statistics.RegisterNewItemBuilt(...)`，销毁原料并返回 100（`Construction.cpp:317-474`）。
10. `CreateItem` 按 `organic`/`container` 选具体子类构造，插入 `itemList`、`freeItems` 与瓦片 `itemList`；`Item::Item` 构造时按类别与组件计算可燃性，`SetFaction(PLAYERFACTION)` 会调 `StockManager::UpdateQuantity(type, +1)`（`Game.cpp:792-850`；`Item.cpp:46-126, 540-547`）。
11. 入库由 `StockpileItem` 生成搬运作业（`MOVE→TAKE→MOVE→PUTIN`），`Stockpile::ItemAdded` 维护 `amount/demand` 并可能触发 `RebalanceStockpiles`（`Game.cpp:1349-1462`；`Stockpile.cpp:596-645`）；自由物品扫描每约 5 秒兜底（`Game.cpp:1220-1245`）。
12. 渲染：`Game::Draw` → `renderer->DrawMap` 遍历构造/物品/NPC 绘制（第 10 章）；周期闭合后下一轮 `StockManager::Update` 看到 `typeQuantities` 已增加，缺口减少，停止派单。

### 2.5 端到端调用链（二）：存档写入与读档恢复

- 写：界面/自动存档 → `Data::SaveGame(save, confirm)`（`Source/Config/Data.cpp:268-300`）拼接 `Paths::Saves/<name>.sav` → 若覆盖需 `MessageBox` 确认 → `DoSave`（`Data.cpp:128-137`）→ `Game::SaveGame(file)`（`Game.cpp:169-204`）：写魔术字/版本/压缩标志/保留字段；`compress` 时 `stream.push(io::zlib_compressor(params(6)))`；`Game::SavingScreen([&]{ WritePayload(stream); })` → `ProgressScreen` 在子线程执行 `WritePayload`（`Serialization.cpp:148-156`）：`binary_oarchive` 依次 `Entity::uids`、`*Game`、`*JobManager`、`*Camp`、`*StockManager`、`*Map`。
- 读：`Data::LoadGame(save)`（`Data.cpp:248-258`）→ `Game::LoadGame(file)`（`Serialization.cpp:206-262`）：校验魔术字与格式版本，读取压缩标志，解压后 `Game::LoadingScreen(ReadPayload)`；`ReadPayload` 按同样顺序读入（158-166）；`Map::load` 对 version>=2 读高度图并把所有瓦片标脏（`Map.cpp:822-853`）；`NPC::load` 末尾 `SetFaction(faction)`（恢复 `factionPtr`）并 `InitializeAIFunctions()`（`NPC.cpp:3632-3633`）；`Game::load` 中 `version < 1` 走旧阵营数据迁移、`version >= 1` 调 `Faction::InitAfterLoad()` 且读完 `npcList` 后 `Faction::TranslateMembers()`（`Game.cpp:2956-2984`）；随后 `Game::LoadGame` 调 `TranslateContainerListeners()` 重建原始指针监听者，再 `ProvideMap()` 为所有实体回填 `Map*`（`Serialization.cpp:255-258`；`Game.cpp:2375-2400, 2859-2880`）。

本章要点：
1. 调度核心是“**固定 25Hz + 模运算分频 + 概率抽签 + 显式延迟回调**”四种手段的组合（`GCamp.cpp:154-176`、`Game.cpp:1248-1265, 1283-1299`、`Events.cpp:58-92`），没有事件队列或协程。
2. `Game::Update` 先跑 NPC 再跑 `AssignJobs`（`Game.cpp:1181-1187`），意味着新空闲的 NPC 要等到下一 tick 才能被分派；低频系统放在帧末（1248-1281），月度结算放在帧首（1082），[推断] 有利于当帧的状态一致性但会放大单帧尾部尖刺。
3. `Game::ProgressScreen` 的多线程加载/存档（`Game.cpp:613-652`）与 `TCODConsole::root` 共享锁约定是仓库唯一的“后台任务”，但 `WritePayload` 没有暂停模拟，[推断] 因存档由 UI 模态触发、模拟循环不并行才未暴露竞态。

## 3. 世界生成与环境模拟

### 3.1 地图与“Z 层”

- 固定 500×500 **单层 2D**：`HARDCODED_WIDTH/HEIGHT = 500`（`Source/Eden/Map.cpp:37-38`），`boost::multi_array<Tile,2> tileMap` 与 `boost::multi_array<CacheTile,2> cachedTileMap`（`Include/Goblin/Eden/Map.hpp:41-42`），`TCODHeightMap* heightMap`（`Map.hpp:66`），水位 `waterlevel = -0.8f`（`Map.cpp:56`）。
- **没有真正的 Z 层**。`TileType` 仅 8 种（`TILENONE/GRASS/DITCH/RIVERBED/BOG/ROCK/MUD/SNOW`，`Include/Goblin/Entity/Tile.hpp:30-41`），`Tile` 含 `low`（低洼）、`blocksWater`、`walkedOver`、`corruption`、`burnt`、`flow` 等状态（`Tile.hpp:43-71`）。垂直信息只服务渲染与弹道：`Entity::GetHeight()` 在 FLYING/HIGHGROUND 时返回 `ENTITYHEIGHT+2`（`NPC.cpp:3249-3253`），`FlightPath{coord,height}`（`Entity.hpp:33-37`）驱动抛物线。
- 寻路读快照 `CacheTile`（`Tile.hpp:153-171`，字段 walkable/moveCost/construction/door/trap/bridge/moveSpeedModifier/waterDepth/npcCount/fire/x/y），写路径通过 `changedTiles` 脏集合在 `Map::UpdateCache()` 中批量同步（`Map.cpp:778-784`），由 `mutable boost::shared_mutex cacheMutex` 与寻路线程共享（`Map.hpp:206`；`NPC.cpp:1874`）。

### 3.2 生成管线

`Game::GenerateMap(seed)`（`Source/Util/Game.cpp:1555-1718`）：
1. 局部 `Random::Generator random(seed)`（`boost::rand48` 封装，`Include/Goblin/Math/Random.hpp:22-50`）；随机选河道起止边，四点控制点要求首尾距离 ≥100（1568-1590）；`map->heightMap->digBezier(px, py, width, -depth, width, -depth)` 挖河（1592-1594），`riverDepth/riverWidth` 默认 5/30（`Source/Config/Config.cpp:86-87`）。
2. 山丘：目标 `Width()/66`（500 宽约 7 个），候选点需四向 70 格内距河 >35，在候选点及两处 7 格内随机偏移点放 3 个山（高 15–35，半径 1–3）（1596-1628）。
3. 侵蚀：`heightMap->rainErosion(Width*Height*5, 0.005f, 0.30f, tcodRandom)`（1630-1633），再做 3-tap 水平核平滑 `dx{-1,1,0}, weight{0.33,0.33,0.33}`（1635-1639）。
4. 高度→瓦片（1642-1675）：`height < waterlevel` 时若水平或垂直 ±3 格内有高于水位者置 `TILEDITCH` 否则 `TILERIVERBED`，并 `CreateWater(p, RIVERDEPTH)`；`height < 4.5f` 为草地，否则岩石。
5. 沼泽：随机候选点距河 >30 时以椭圆（半径 25，左右边界随机游走 ±5 累积）铺 `TILEBOG`（1677-1706）。
6. 逐格 `Map::Naturify(p)` 按高度/稀有度生成自然物（1708-1712）；`RandomizeWind()`、`CalculateFlow(px,py)`、`UpdateCache()`（1714-1717）。

`StartNewGame`（`Source/Util/GCamp.cpp:182-283`）：20 个候选中心点用 `TCODLine` 四向 200 格射线测距河/岩，取 `-hillDistance - riverDistance` 最大且为草地者；清 40×40 内约一半自然物（233-238）；生成 15 地精 + 6 兽人（241-243）、种子与面包（245-248）、两具带石斧/铲子的尸体并洒血（250-272）；设营地中心、`SetTerritoryRectangle`、季节天气效果、10 只良性动物（274-282）。

### 3.3 水流、流向场、火、天气与腐败

- **流向场** `Map::CalculateFlow`（`Map.cpp:510-726`）：第一段对河道水体用优先队列 BFS（`distance` 取反作优先级，`std::priority_queue<std::pair<int,Coordinate>>`）沿三阶段方向（起点→mid→end）给每个水格写 `flow`；第二段遍历全图非水/未定向格：八邻域找 `heightMap` 最低邻格，按相对方向写入 `flow`；若无坡度，从缓存的水体数组随机选一个水格朝它定向（694-722）。源码注释（633-648）说明：`flow` 用于污物传播与河中物品移动；过去每次从 `waterList` 随机挑水格是 O(N)，导致地图生成慢一分钟以上，改用 `waterArray` 向量后 O(1)。
- **水** `WaterNode::Update`（`Source/Mechanism/Water.cpp:70-200`）：在 `TILERIVERBED` 时保证 `depth >= RIVERDEPTH` 并设 `timeFromRiverBed=1000`（上游回灌）；`depth>1` 时若非低洼且有低洼邻格则 `onlyLowTiles=true` 只向低洼流；收集 8 邻域中“同高度或（深度>RIVERDEPTH*3）或低洼”且不挡水的格，计算平均深度 `divided = depthSum / waterList.size()` 统一回写（扩散）；1/100 概率蒸发；污物/物品按 `GetFlow` 流向迁移，越界时 `Stats::FilthFlowsOffEdge` 并移除物品；深度与邻域平均的 `int` 截断使浅水停止流动。配合 `Game::Update` 的抽样（`Game.cpp:1150-1178`）。
- **火** `FireNode::Update`（`Source/Mechanism/Fire.cpp:67-200`）：温度上限 800（74）；遇无桥水面则浇灭、扣 1 水深并生成 `steam` 法术（77-88）；否则 1/10 概率降温并 `Map::Burn`，非草地或已烧焦则降温；`inverseSparkChance = 150 - max(0,(T-50)/8)`（100），抽中则以风向为主方向、随机半径 1（8/10）或 3（2/10）生成 `spark` 飞向目标（`CalculateFlightPath(..., 50, 1)`）；1/60 概率顺风喷 `smoke`；`temperature>1` 时 4/10 概率点燃格上 NPC（1/10 概率 `BURNING`）、易燃物品（生成 ash、`RegisterNewItemBurned`、温度 +250）、易燃建筑（1/30 概率受 1 点火焰伤害，温度 <15 时 +5），还能点燃堆放区里的物品（`Fire.cpp:150-200`）。
- **天气与季节** `Weather::Update/SeasonChange`（`Source/Mechanism/Weather.cpp:35-170`）：`RandomizeWind` 选主导风向；`ShiftWind` 仅在主导方向 ±2 内游走（36-54）；`Update` 每月概率换风/换天气，雨天在随机格 `CreateWater(...,1)`（71-83）；季节切换时设置 `tileChange`，晚冬 LateWinter 置 `currentTemperature=1`、晚秋置负温，逐批把草地↔雪地翻面并处理沿岸 `Ice`（88-170）；`tileChangeRate` 每 200 tick 概率 +1（上限 300）平滑速率，`changeAll` 时按行推进（每 tick 数次，每行 500 格）避免全图卡顿。
- **腐败与自然恢复**：`Map::Corrupt` 从刷怪池周围随机游走累加 `corruption`（上限 300），≥100 时把普通树换为 Withering tree（`Map.cpp:342-367`）；`Map::Naturify` 每 tick 1/25 抽一格：`walkedOver--`、`burnt` 恢复，空格按 5×5 邻域自然物数（腐败<100 阈值 6，否则 1）触发 `Game::CreateNatureObject`（`Map.cpp:369-387`）；`Tile::WalkOver` 累积踩踏使草皮变色、>100 改变图形、>300 且 1% 变 `TILEMUD`（`Source/Entity/Tile.cpp:321-333`）。`Game::CreateNatureObject`（`Game.cpp:2457-2497`）用优先队列按 `rarity` 随机权重+高度区间+腐败阵营选择植物，靠近 4 个以上自然物时只长树，并按 `cluster` 成簇。
- **污物/血**：`Game::CreateFilth`（`Game.cpp:1943-2054`）单格容量 5、最多 1000 次迭代，沿 `flow` 扩散、越界记统计；`CreateBlood`（2060-…）单格容量 255 同理；`DecayItems`（1876-1937）每月减 `decayCounter`，归零后按 `decayList` 生成腐败物或污物，同时 `blood.Depth -= 50`。

本章要点：
1. 生成管线的全部参数均由高度图（`TCODHeightMap` 的 `digBezier/addHill/rainErosion/kernelTransform`，`Game.cpp:1594, 1622, 1632, 1639`）驱动，瓦片只是高度阈值（`waterlevel=-0.8`、`4.5f`，`Game.cpp:1647-1673`）的离散化，[归纳] 非常易移植到自研网格地形。
2. `Map::GetMoveModifier`（`Map.cpp:307-334`）把地形/水深/建筑减速/NPC 拥挤统一为移动惩罚：沼泽 +10、沟 +4、泥 +6、水加 `depth`、建筑加 `moveSpeedModifier`、有 NPC 时 `+2 + Random(0, 邻居数-1)`；`NPC::Update` 每 tick 从有效移速中减去该值（`NPC.cpp:432-433`），[推断] 同一格拥挤会随机抖动而非确定惩罚。
3. 火、水、污物均共享同一张 `flow` 场（`Map.cpp:633-648`）实现“顺流扩散”，但所有更新都靠 1/N 概率抽签（`Water.cpp:76, 97`、`Fire.cpp:89-125`、`Game.cpp:1152`），[归纳] 确定性与可复现回放不可得。
4. `Map::IsWalkable(p, ptr)` 对飞行者直接返回 true，对无手生物额外检查关闭的门（`Map.cpp:97-113`）；`Map::IsWalkable(p)` 无 NPC 参数的版本在放置时使用，二者语义不同，[推断] 易在调用点混用。
5. `Game::Init` 中 `Map` 单例被 `Game::Inst()` 间接触发（`Game.cpp:110-119`，`Game::GetRandomConstruction` 等），而 `Events` 在 `Game::Init` 后段才构造（`Game.cpp:709`），若在构造期间访问 `events` 会空指针，[推断] 依赖严格的初始化顺序。

## 4. 实体、AI 与任务系统

### 4.1 实体表示与继承

- 所有实体继承 `Entity`（`Include/Goblin/Entity/Entity.hpp:39-96`）：`pos/uid/zone/reserved/name/faction/velocity/nextVelocityMove/velocityTarget/flightPath/bulk/strobe/map`。`uid = uids++` 单调全局计数（`Source/Entity/Entity.cpp:36`，带 `//FIXME: Entity should keep track of freed uids`）。
- 注册表：`Game` 以 uid 为键存 `std::map<int, shared_ptr<T>>`：`npcList/itemList/staticConstructionList/dynamicConstructionList/natureList`；`freeItems/flyingItems` 为 `std::set<shared_ptr<Item>>`，`stoppedItems` 为 `list`；`waterList/fireList/filthList/bloodList` 为 `weak_ptr` 列表；`squadList` 键为名字（`Game.hpp:113-161`）。句柄即整数 uid（`Game::GetNPC/GetItem/GetConstruction`）。
- `Item`（`Source/Entity/Item.cpp:46-117`）构造时从 `Item::Presets[type]` 复制名称/类别/图形/颜色/衰减/攻击/抗性/体积/耐久；**可燃性由类别与组件推导**：每个类别 `flammable` 则 `flame += 2` 否则 `-1`；有真实组件时 `flammable` 组件 `+2` 否则 `-1`，无组件但有配方时按配方组件 `+3/-1` 近似（79-114）；颜色与组件 `lerp 0.35`。`Item::~Item()` 若属玩家阵营则 `StockManager::UpdateQuantity(type, -1)`（123-125），即**库存统计靠对象生命周期钩子维护**。`SetFaction` 在进出玩家阵营时 `±1`（540-547）。
- `Item::Position` 只在 `!internal && !container` 时维护瓦片 `itemList`（147-153）；`Reserve(false)` 首次会触发 `Game::StockpileItem` 自动入库（160-168）；`PutInContainer` 通知 `Game::ItemContained` 并尝试入库（170-182）。
- `Container : Item`（`Source/Entity/Container.cpp:29-280`）用 `std::set<shared_ptr<Item>> items` 存内容物，`capacity/reservedSpace` 以 bulk 计；`AddItem` 检查 `capacity >= max(item->GetBulk(), 1)`、`PutInContainer(this)`、通知 `ContainerListener*`、维护 `water` 计数（52-68）；`ReserveSpace(bool,int)` 增减预留（133-137）；监听者以裸指针存于 `listeners`，另存 `listenersAsUids` 用于存档，读档后 `TranslateContainerListeners()` 按 uid 重建（139-180）；`AddWater` 实际为每个单位创建 "Water" 物品（182-196）。
- 弹道：`Item::UpdateVelocity`（`Item.cpp:591-639`）与 `Spell::UpdateVelocity`（`Source/Mechanism/Spell.cpp:85-149`）共用模式：`nextVelocityMove += velocity; while (>100) { -=100; 取 flightPath.back() ... }`；低空（`height < ENTITYHEIGHT`）时撞障碍对建筑造成 Attack 伤害、撞 NPC 按 `Random(max(1,height)-1) < 2+NPC数` 概率命中；`Item::Impact`（645-657）高速落地 7/10 掉耐久，`condition==0` 变 debris。

### 4.2 需求、反应与策略注入

- 预设来自 `Library/gcamp_core/creatures.dat`，`NPCPreset` 字段见 `Include/Goblin/Entity/NPC.hpp:77-102`（类型名/颜色/图形/`expert`/health/`ai`/`needsNutrition`/`needsSleep`/stats/resistances/`spawnAsGroup` dice/attacks/tags/`tier`/`deathItem`/`possibleEquipment`/`faction`）。`AI` 可选 `PlayerNPC / PeacefulAnimal / HungryAnimal / HostileAnimal`（`NPC.cpp:2643`）。
- `InitializeAIFunctions()`（`NPC.cpp:2694-2702`）：非 PlayerNPC 绑定 `Faction::FindJob` + `NPC::AnimalReact`；`PlayerNPC` 绑定 `NPC::JobManagerFinder` + `NPC::PlayerNPCReact`。
- `NPC::Update()`（`NPC.cpp:408-526`）每 tick：背景色（同格多人变灰）、`UpdateStatusEffects()`、护甲抗性、每秒重算 bulk（性能优化：`Random::Generate(25)==0`，423-431）、移速扣减地形/负重、营养计时与 `THIRST/HUNGER` 效果（`thirst > 2*阈值` 渴死、`hunger > 72000` 饿死，444-450）、疲劳与 `DROWSY`、水中 `SWIM`/冰面 `TRIPPED`、攻击冷却、玩家阵营每月产污物、携带效果、`CRACKEDSKULL` 6 个月概率狂暴、`BURNING` 时 1/3 秒掉火花、对火抗 <90 且未 RAGE 者：1/25 秒清空任务并生成内部作业 "Jump into water"（`MOVE(FindWater(Position()))`），非胆小鬼兽人 1/2 概率狂暴否则 `PANIC`（498-523）；最后 `UpdateHealth()`。
- 需求作业在 `NPC::HandleThirst/Hunger/Weariness`（`NPC.cpp:268-406`）：
  - 渴：已有名字含 "Drink" 的任务则跳过；否则查库存 `Drink` 类别物品，没有则 `FindWater(Position())`；有物品生成内部 `MOVE→TAKE→DRINK`，否则 `FindClosestAdjacent` 到水边 `MOVE→DRINK`（285-305）。
  - 饿：`hunger > 48000` 且当前非吃任务则 `TaskFinished(TASKFAILNONFATAL)` 打断；优先找 `Prepared food`，其次 `Food` 带 `MOSTDECAYED|AVOIDGARBAGE`；找不到且 `hunger>48000` 时扫周围选生命最低的 NPC 生成 `GETANGRY→KILL→EAT→CALMDOWN` 的同类相食作业（334-356）。
  - 累：找 `BED`（`FindConstructionByTag(BED, Position())`），有床且已建则 `MOVE→SLEEP`，否则原地 `SLEEP`；有武器且不在小队的士兵先 `UNWIELD→TAKE→STOCKPILEITEM` 再睡（385-390）。
- `NPC::ScanSurroundings`（`NPC.cpp:2928-3012`）：以 `LOS_DISTANCE=12` 矩形边界步长 2 采样，从中心沿 `TCODLine` 向外走：先记录建筑（“能看到墙但看不穿”），光照阻挡且非高等身高则中断，收集敌对 NPC 更新 `threatLocation`、记录火源（火抗<90），`nearNpcs > 16` 且超过相邻步后提前停止避免高密度区卡顿。注释（2929-2945）自承算法“slightly wrong”：最终 `threatLocation` 可能是同行最远而非最近敌人，但作者认为“胆小鬼逃开某个看到威胁就够”。
- `PlayerNPCReact`（`NPC.cpp:2025-2113`）与 `AnimalReact`（2115-2190）：携带容器靠近火时直接倒水；胆小鬼见敌/火 `PANIC`；`CHICKENHEART` 见火生成 30 步随机乱跑作业 "Aaaaaaaah!!"；激进者发现敌对就清空任务转 `Kill`；无 `BRAVE` 非胆小鬼见火也恐慌。动物按 `Faction::GetCurrentGoal()` 决定拆建筑/杀敌，`angers` 标签被攻击后转敌对。

### 4.3 Job / Task / JobManager

- **数据结构**：`Job`（`Include/Goblin/Task/Job.hpp:45-160`）含 `_priority/completion/preReqs/parent/npcUid/_zone/menial/paused/waitingForRemoval/reservedEntities/reservedSpot/reservedContainer/reservedSpace/tool/markedGround/obeyTerritory/mapMarkers/fireAllowed/name/tasks/statusEffects/internal`；构造默认 `attemptMax=5`、`obeyTerritory=true`、`fireAllowed=false`（`Source/Task/Job.cpp:37-62`）。`Task` 仅 `target/entity/action/item/flags`（`Task.hpp:27-31`）；`Action` 枚举 35 项（`Action.hpp:6-43`）。
- **作业生命周期**：`Job::~Job()` 释放预留（`UnreserveEntities/UnreserveSpot`）、对 `connectedEntity` 调 `CancelJob()`、放开 `reservedContainer` 空间、解除 `markedGround` 标记并移除地图 marker（`Job.cpp:64-79`）。`Attempt()` 递增并在 `> attemptMax` 返回 false（166-169）；`Fail()` 置 FAILURE、递归使 `parent` 失败并 `Remove()`（221-225）；`PreReqsCompleted()` 遍历弱引用判断所有前置完成（171-179）。`OutsideTerritory()` 检查每个 task 目标是否在领地内（295-314）；`InvalidFireAllowance()` 若未 `AllowFire()` 且任一任务目标格有火则拒绝（321-342）。`CreatePourWaterJob`（344-394）优先用库存里更近的带水容器（预留容器及内容物），否则需 Bucket 并到水边 `FILL`，再 `MOVEADJACENT→POUR`，带 `BRAVE` 状态、无视领地、允许火区。
- **JobManager**（`Source/Task/JobManager.cpp`）：`AddJob`（44-62）先 `Attempt/OutsideTerritory/InvalidFireAllowance` 检查，失败进 `failList`；前置未完成则 `Paused(true)` 入 `waitingList`，否则入 `availableList[priority]`。`Update`（172-249）每秒：处理等待表（可移除则删；前置完成解冻并移出；若无父且前置未完成则把前置作业解冻；无父无前置则直接解冻）、清理 available 中 `Completed() && PreReqsCompleted()`、清理失效 toolJobs 弱引用、统一 `failList` 调 `Fail()`。`CancelJob`（64-99）解绑 NPC、暂停、放回 waitingList、从 available 与 toolJobs 移除。
- **指派** `AssignJobs`（`JobManager.cpp:376-518`，每 tick）：先算 `maxToolJobs[cat] = CategoryQuantity(cat) - toolJobs[cat].size()`（377-381）；按优先级从高到低，为未指派且不可移除的作业做工具数量预检，menial/expert 各收最多 20 个；构造方阵 `max(作业数, 等工人数)`，有效配对值 `10000 - Distance(tasks[0].target, npc->Position())`（429-430，expert 同 460-461），需要工具但未持有时 `-2000`（432-439），空位填 1；`FindBestMatching`（`KuhnMunkres.cpp:19-147`，O(n³) 匈牙利最大权匹配）求解；配对成功的 `job->Assign(npcNum)`、从等待 vector 移除（注意循环里 `erase(begin()+n); n--`）、若需工具记入 `toolJobs`、`npc->StartJob(job)`（477-513）。
- **NPC 执行**：`StartJob`（`NPC.cpp:1656-1673`）若需工具却未持有时在任务列表头部倒序插入 `FIND(工具类别)→MOVE→TAKE→WIELD→FORGET`，并记 `addedTasksToCurrentJob=5`；失败时 `TaskFinished` 先剥掉这 5 个任务（228-236）再 `CancelJob` 回 waitingList 并丢下携带物。`Think`（655-1654）每约 5 tick 循环：`React` → 相邻敌对自动 `Hit` → `ValidateCurrentJob()` → 按 `currentTask()->action` switch 推进各动作（MOVE 用 `findPath`/`lastMoveResult`，MOVEADJACENT 用 `FindClosestAdjacent`，KILL 每 2 秒重寻路/远程射箭/法术，WAIT 以 `Coordinate.x/5` 秒计数[源码自注 WAIT hack]，DIG 50 tick 出 1–3 个 earth，REPAIR 调 `Construction::Repair` 到 100，STARTFIRE 50 tick 生成火，STOCKPILEITEM 拆出嵌套入库作业等）→ 无任务时处理 DRUNK/PANIC/小队/找工作/Idle（1588-1650）。
- **寻路**：`NPC::findPath`（`NPC.cpp:1726-1746`）每次 `new TCODPath`，若全局 `pathingThreadCount < 12` 则 `boost::thread(tFindPath, ...)` 异步，否则同步；`tFindPath`（1872-1893）持 `pathMutex` 与 `Map::cacheMutex` 读锁计算并扫描整条路径标记 `pathIsDangerous`；`Map::getWalkCost`（`Map.cpp:84-90`）对飞行者返回 1，否则读 `CacheTile::GetMoveCost(npc)`；移动中下一格有 NPC 时 `Map::FindEquivalentMoveTarget`（`Map.cpp:417-439`）找三点公共邻格绕行；踩到未预料的危险格返回 `TASKFAILNONFATAL` 触发重新寻路（`NPC.cpp:1702-1703`）。

### 4.4 军事调度

- `Squad`（`Include/Goblin/Mechanism/Squad.hpp:31-101`；实现 `Source/Mechanism/Squad.cpp`）：`name/memberReq/members(std::list<int> uid)/generalOrder/orders(std::vector<Order>)/targetCoordinates/targetEntities/priority/weapon/armor`。`GetOrder(int&)` 先 `++orderIndex`，越界回 0（`Squad.cpp:70-75`），成员各自维护 `orderIndex` 实现命令轮转。
- `UpdateMembers()`（`Squad.cpp:47-68`）每秒人数不足时调 `Game::FindMilitaryRecruit`（`Game.cpp:2185-2203`，遍历玩家阵营兽人取未入队且生命最高者）；超员则从尾部移出。
- `NPC::GetSquadJob`（`NPC.cpp:1895-2014`）在小队成员每轮思考时优先调用：先补装备（`squad->Weapon()`/`Armor()` 类别，从库存 `FIND→MOVE→TAKE→WIELD`；远程武器补 Quiver 与最多 20 次弹药 `FIND/TAKE/QUIVER`，1930-1963），再按 `squad->GetOrder(npc->orderIndex)` 分支：`GUARD` 远程找 `FindRangedAdvantage`（±5 格内带 `RANGEDADVANTAGE` 标签空格，`Map.cpp:757-776`）`MOVE→WAIT(75)`，否则 `MOVENEAR(target)→WAIT(25)`，距目标 <10 停止奔跑；`FOLLOW` → `MOVENEAR(targetEntity)`；`PATROL` 落 `default` 不处理（详见第 12 章）。
- 阵营级 AI：`Faction::FindJob`（`Source/Mechanism/Faction.cpp:203-318`）在超时（`activeTime >= maxActiveTime`，`maxActiveTime` 由数据 `activeTime * MONTH_LENGTH` 得到，`Faction.cpp:384-385`）时生成 `CALMDOWN→FLEEMAP` 撤退；否则按 `goals[currentGoal]`：`FACTIONDESTROY` 沿射线找非永久建筑/墙/工坊生成 `MOVEADJACENT→KILL`；`FACTIONKILL` 生成 `GETANGRY→MOVENEAR(营地中心)`；`FACTIONSTEAL` 找库存目标类别物品 `TAKE→FLEEMAP`，找不到 `++currentGoal`；`FACTIONPATROL` 在营地/领地外随机点 `MOVENEAR→WAIT(5–20 秒)`。`Friend` 关系决定 `IsFriendsWith`（`Faction.cpp:310-312`），陷阱发现通过 `TrapDiscovered` 递归通知友方并受 `shared_mutex` 保护（84-105）。
- 伤害公式：`NPC::Hit`（`NPC.cpp:2260-2308`）对每个冷却完毕的攻击：目标 `Random(99) < DODGE` 闪避；`DAMAGE_WIELDED` 取主手攻击并在 1/10 概率磨损武器；力量≥目标体型且（钝击或 1/4 概率）则把目标击飞（速度 25–44 的 `CalculateFlightPath`）；`NPC::Damage`（2363-2431）按 `resistance = (100 - effectiveResistances[res])/100` 缩放骰子伤害，状态效果按百分比概率施加，物理伤害按 `100 - BLEEDING_RES` 概率喷血（量 `75 + damage*20`），1/10 概率斩/刺产生 Gib 抛射物，钝击伤害 ≥1/3 最大生命且 1/10 概率加 `CRACKEDSKULL`，火伤害可点燃，记录 `aggressor` 并打断睡眠。建筑伤害按类型乘系数（斩 0.5/刺 0.25/毒 0.1/其余 1.0，`Construction.cpp:983-1014`），耐久≤0 时非火伤害 `Explode`（材料抛散回玩家）否则 `BurnToTheGround`（材料点火并移除）（1016-1032, 1105-1122）。

本章要点：
1. “Job 前置/父作业 + 显式预留”把复合流程（搬运原料→生产、搬运建材→建造、拾取→装备）统一成一份可失败回滚的数据（`Job.hpp:51-68`、`Construction.cpp:795-866`、`Game.cpp:217-240`），是本项目最值得复用的设计。
2. `AssignJobs` 每次最多取 20 个作业（`JobManager.cpp:392-402`），[归纳] 当空闲工人很多时会分多 tick 逐步匹配，避免一次性 O(n³)；但 `availableList` 是 `std::list` 线性扫描（388），作业上千时收集阶段仍 O(N)。
3. 需求/AI 的“打断-抢占”无处不在：饥饿 >48000 直接 `TaskFinished(TASKFAILFATAL/NONFATAL)` 丢弃当前作业并回 `waitingList`（`NPC.cpp:314-317`），着火/恐慌/见到敌人时 `while (!jobs.empty()) TaskFinished(...)` 清空队列（`NPC.cpp:511, 2052, 2071, 2094, 2108`）；[推断] 高威胁事件会让大量作业在 waiting/available 间来回搬运，尝试次数耗尽后失败。
4. `NPC::TaskFinished` 的恢复逻辑依赖 `addedTasksToCurrentJob` 计数与 `jobs.front()` 假设（`NPC.cpp:228-243`），`STOCKPILEITEM` 又向 `jobs` 中间插入新作业（`NPC.cpp:1313-1329`），[归纳] 作业队列的可变性很高，迁移时应把“动作前插/子作业插队/回滚”做成显式事务对象。

## 5. 宏观系统

### 5.1 库存与自动经济

- `StockManager` 字段（`Include/Goblin/Mechanism/StockManager.hpp:33-84`）：`categoryQuantities/typeQuantities(std::map<ItemCategory|ItemType,int>)`、`minimums`（-1 表示未解锁）、`producables`、`dumpables`、`producers(ItemType→ConstructionType)`、`workshops(multimap<ConstructionType, weak_ptr<Construction>>)`、`fromTrees/fromEarth`、`designatedTrees`、`treeFellingJobs`、`designatedBog`、`bogIronJobs`、`barrelWaterJobs`。
- `Init()`（`Source/Mechanism/StockManager.cpp:62-128`）：所有数量置 -1（未发现）；硬编码把 "Bog iron"、"Water" 视为可生产（注释 `// Bog iron is a hard coded special case, for now. TODO: Think about this`，82-92）；遍历 `Construction::Presets[].products` 建立 `producables/producers`；树的 `components` 建立 `fromTrees`；非 Misc 类别全部列为可显示生产项；非有机且非种子列入 `dumpables`。
- `Update()`（130-322，每秒）：见第 2.4 节；另有倾倒循环：对 `dumpables` 且 `difference < -(minimum<=0?100:minimum)*2` 的物品，1/60 概率生成 LOW 优先级 `Dump <item>` 作业送入 `Camp::Inst()->spawningPool`（297-313）；末尾清理失效的树砍伐/沼泽/桶水在途弱引用，被取消的砍树作业会把树放回 `designatedTrees`（318-352）。
- `UpdateQuantity`（323-351）增量维护类型与类别计数，首次从 -1 变有效值时触发 `Game::UpdateFarmPlotSeedAllowances(type)`（解锁农场种子）。
- 生产配方绑定：`Construction::ResolveProducts`（`Construction.cpp:761-793`）遍历 `Item::Presets` 的 `constructedInRaw`，在 `Construction::Presets` 中按名匹配并设置 `producer=true`、`tags[WORKSHOP]=true`、`products.push_back(item)`。

### 5.2 人口、等级与营地

- `Statistics`（`Include/Goblin/Util/Statistics.hpp:13-138`；`Source/Util/Statistics.cpp`）：`orcs/goblins/farmplots/workshops/itemsBurned/itemsBuilt/constructionsBuilt`；`GetScore() = itemsBuilt + 10*constructionsBuilt`（147-150）；`GetProgressionLevel()`（172-215）从高到低 6 档（如 tier6 需 `workshops>10 && itemsBuilt>10000 && population>=200`；tier1 需 `workshops>1 && itemsBuilt>20 && population>=20`），注释说明修复了旧实现“人口区间导致卡级”的问题（180-183）。
- **接线缺失**：`Statistics::workshops/farmplots` 没有任何递增入口（全文件检索仅声明与读取），`Camp::UpdateTier()` 仅在 `Include/Goblin/Mechanism/Camp.hpp:67` 声明无定义，`Camp::tier` 除存读档外无赋值；而 `Menu.cpp:191-199` 用 `preset.tier <= Camp::Inst()->GetTier()` 控制建筑可用，`Events.cpp:136-143` 用 `GetTier()` 选敌 [推断] 当前快照下 tier 恒为 0，进度系统与建筑分档失效。`Announce::ProgressionLevelUp`（`Source/User/Interface/Announce.cpp:214-244`）仅负责把 0-6 映射为 Clearing→Camp→Settlement→Outpost→Fort→Stronghold→Citadel 播报。
- `Camp`（`Source/Mechanism/Camp.cpp`）：中心为已建建筑坐标的滑动平均（`UpdateCenter`，65-95）；`autoTerritory` 时建筑包围盒自动设为领地（79-85）；`ConstructionBuilt` 统计工坊/农田数（112-116）；`Update()` 每秒：`UpdateWaterJobs()` 与 `diseaseModifier = ((goblins+orcs-20)/10)^2`（158-162）；`UpdateWaterJobs`（167-223）在 `waterZones` 非空时：若有火则按人数上限（各≤10）生成 `VERYHIGH` 队列的 menial/expert `Pour water`；无火时维持最多 5 个 `LOW` 浇水作业。`waterZones` 来自玩家划水区，`AddWaterZone` 对未标记格打 `Map::Mark`（131-143）。
- `Camp::GetRandomSpot`（228-239）在领地内最多 20 次随机选非危险、可行走、无水格，供 Idle 与巡逻使用。

### 5.3 事件、疾病与季节生态

- `Events::Update(safe)`（`Source/Mechanism/Events.cpp:55-93`）：非安全月累计 `timeSinceHostileSpawn`；`SpawnHostileMonsters`（133-166）按与营地 tier 的差值加权候选（tier≤tier-2 权重 1、≤tier 权重 2、==tier+1 权重 1），从边缘 20 格带生成 `group` 骰子数量，红色播报，`pauseOnDanger` 时 `AddDelay(25, Pause)`；`SpawnBenignFauna`（168-187）上限 `PeacefulFaunaCount < 20`，选 tier≤营地 tier 的 `localwildlife` 标签类型，在距营地 ≥100 的草/雪/泥格生成 1–10 只；`SpawnImmigrants`（189-218）在 `existingImmigrants.size() < OrcCount/7` 且 1/(25·60·30) 抽中时选 `immigrant` 标签类型（如 troll）；`SpawnMigratingAnimals`（220-…）在春秋季抽中，数量×3，并让首只动物 `findPath` 到对侧边缘（最多 20 次尝试）引导队列。
- 疾病：`StatusEffect` 中 `PANIC` 传染 75%，`COLLYWOBBLES/DROOPS/RATTLES/CHILLS` 传染 50%、持续 3 个月、力量/移速×0.5/0.75、`applicableResistance = DISEASE_RES`（`Source/Mechanism/StatusEffect.cpp:263-304`）；`NPC::UpdateStatusEffects`（`NPC.cpp:528-651`）每秒重算 `effectiveStats = base * Π(statusEffect.statChanges)`，玩家友方 `DISEASE_RES -= Camp::GetDiseaseModifier()`（544），负面状态每月有概率找 `Item::EffectRemovers` 对应物品生成 `Get rid of <effect>` 作业（569-605），传染每 tick 1/1000 概率扫描并按 `chance/100` 传给 `adjacentNpcs`（608-620），状态持续伤害每 25 tick 结算一次（556-567）。
- 季节：`MONTH_LENGTH=6000`，12 季/年；春初自动存档、春播（`SpawnTillageJobs` 对每个农田生成 `MOVE→USE`，`Game.cpp:1528-1540`）、初冬 `DeTillFarmPlots` 使 `FarmPlot::tilled=false`（1556-1564）；`FarmPlot::Update`（`Source/Mechanism/Farmplot.cpp:89-135`）对每格 `++growth`，超过 `MONTH_LENGTH*2`（2 个月）且 1/4 概率：1/10 枯死变 Dead plant，未成熟则替换为 `growth` 下一阶段物品，成熟则生成 HIGH 优先级 `Harvest` 作业；`FarmPlot::Use`（137-185）累积 100 进度后翻地并按 `allowedSeeds` 从库存取种子生成 `Plant` 作业，`growth` 初始化为 `-(MONTH_LENGTH/2)+Random(...)`。

本章要点：
1. 宏观经济的闭环完全建立在“`minimums` 缺口 → 作业数 → `typeQuantities` 增量”上（`StockManager.cpp:130-322`、`Item.cpp:123-125, 540-547`），[归纳] 无货币/市场/贸易，复杂度低但可解释性强，适合作为 WorldBox-like 的底层资源自动生产骨架。
2. `Camp::Update` 的疾病修正 `((pop-20)/10)^2`（`Camp.cpp:135`）在 pop≤20 时为 0/正数截断？`std::pow(负,2)` 为正、强转 int 为正——[推断] 代码意图是 pop>20 后疾病抗性下降，但 `(pop-20)/10` 为整数除法，20–29 人时结果为 0，30 人起才为 1，且 20 以下负值平方后反成正值，属潜在数值瑕疵（`GetDiseaseModifier` 在 `NPC.cpp:544` 被 `std::max(0, DISEASE_RES - modifier)` 使用）。
3. `Events::SpawnHostileMonsters` 的 tier 加权与 `Camp::GetTier()` 依赖当前 tier 恒为 0 的接线缺失叠加后，[推断] 本快照只会刷 tier≤1 的敌人，宏观难度曲线失效。
4. `Faction::FindJob` 每只敌对 NPC 独立推导目标、没有阵营共享任务池（`Faction.hpp:66` 的 `jobs` 字段未被使用），[归纳] 大规模袭击时每个个体重复选目标、缺乏协同，是旧式实现的简化。

## 6. 关键数据模型与数据结构

### 6.1 核心数据结构字段表（一）：世界状态与实体容器

| 字段 | 类型 | 所在 | 语义 / 容器选型 | 代价 |
|---|---|---|---|---|
| `tileMap` | `boost::multi_array<Tile,2>`（500×500 AoS） | `Map.hpp:41`；`Map.cpp:37-46` | 地形/实体索引/O(1) 访问 | 每格两个 `std::set<int>` + 3 个 `shared_ptr`，内存与缓存不友好（`Tile.hpp:50-71`） |
| `cachedTileMap` | `boost::multi_array<CacheTile,2>` | `Map.hpp:42` | 寻路只读快照（紧凑 POD 字段，`Tile.hpp:153-171`） | 双份存储 + 脏集合同步 |
| `changedTiles` | `boost::unordered_set<Coordinate>` | `Map.hpp:48` | 写瓦片后打脏，`UpdateCache` 批量拷贝（`Map.cpp:778-784`） | 每帧全量同步脏格，未做分块 |
| `npcList/itemList/staticConstructionList/dynamicConstructionList/natureList` | `std::map<int, std::shared_ptr<T>>` | `Game.hpp:113-144` | 以 uid 为键的全局注册表，迭代稳定、插入 O(log n) | 每 tick 全量遍历（NPC、动态建筑、火、法术） |
| `freeItems/flyingItems` | `std::set<std::shared_ptr<Item>>` | `Game.hpp:138-140` | 未入容器/飞行中的物品集合；按指针排序，随机抽样用 `boost::next(begin, ChooseIndex)` | `std::set` 节点开销大；抽样 O(n) 前移 |
| `stoppedItems` | `std::list<std::shared_ptr<Item>>` | `Game.hpp:142` | 飞行落地待统一处理（`Game.cpp:1199-1210`） | 临时缓冲 |
| `waterList/fireList/filthList/bloodList` | `std::list<std::weak_ptr<Node>>` | `Game.hpp:146-161` | 节点由 Tile 持有 `shared_ptr`，全局表只做弱引用遍历/清理 | 清理失效项需线性扫 |
| `squadList` | `std::map<std::string, std::shared_ptr<Squad>>` | `Game.hpp:155` | 名字为键；`hostileSquadList` 为未使用死字段（157） | 按名查找 |
| `events` / `delays` | `shared_ptr<Events>` / `std::list<std::pair<int, std::function<void()>>>` | `Game.hpp:106-108` | 内置事件与一次性定时回调 | 无序、每 tick 全表递减 |
| `Faction::factions` | `static std::vector<std::shared_ptr<Faction>>` | `Faction.hpp:95` | 全局静态索引；`StringToFactionType` 懒注册（`Faction.cpp:107-119`） | 生命周期跨存档驻留（`Game.cpp:2956-2979` 读档后补齐缺失阵营） |

### 6.2 核心数据结构字段表（二）：Job / Task / Squad / NPCPreset

| 结构 | 关键字段（类型） | 位置 | 备注 |
|---|---|---|---|
| `Job` | `_priority(JobPriority)`, `completion(JobCompletion)`, `preReqs(list<weak_ptr<Job>>)`, `parent(weak_ptr<Job>)`, `npcUid(int)`, `menial/paused/waitingForRemoval(bool)`, `reservedEntities(list<weak_ptr<Entity>>)`, `reservedSpot(tuple<weak_ptr<Stockpile>,Coordinate,ItemType>)`, `attempts/attemptMax(int)`, `connectedEntity(weak_ptr<Entity>)`, `reservedContainer(weak_ptr<Container>)`, `reservedSpace(int)`, `tool(ItemCategory)`, `markedGround(Coordinate)`, `obeyTerritory/fireAllowed/internal(bool)`, `tasks(vector<Task>)`, `statusEffects(list<StatusEffectType>)` | `Job.hpp:49-75, 129-157` | 一个 Job 同时承担“流程、预留、重试、归属”四种语义 |
| `Task` | `target(Coordinate)`, `entity(weak_ptr<Entity>)`, `action(Action)`, `item(ItemCategory)`, `flags(int)` | `Task.hpp:6-32` | 紧凑 POD；flags 复用（如 `EMPTY/APPLYMINIMUMS` 等库存查询标志位，`Stockpile.hpp:25-30`） |
| `Squad` | `name(string)`, `memberReq(int)`, `members(list<int>)`, `generalOrder(Order)`, `orders(vector<Order>)`, `targetCoordinates(vector<Coordinate>)`, `targetEntities(vector<weak_ptr<Entity>>)`, `priority(int)`, `weapon/armor(ItemCategory)` | `Squad.hpp:42-52` | 三个并行 `vector` 用索引对齐，`GetOrder` 轮转（`Squad.cpp:70-75`） |
| `NPCPreset` | `typeName/name/plural(string)`, `color(TCODColor)`, `graphic(int)`, `expert/generateName/spawnAsGroup(bool)`, `health(int)`, `ai(string)`, `needsNutrition/needsSleep(bool)`, `stats[STAT_COUNT]`, `resistances[RES_COUNT]`, `group(TCOD_dice_t)`, `attacks(list<Attack>)`, `tags(set<string>)`, `tier(int)`, `deathItem(ItemType)`, `possibleEquipment(vector<vector<int>>)`, `faction(int)` | `NPC.hpp:77-102` | 加载后常驻只读；`NPCPreset::faction` 是整数索引 |
| `ItemPreset` | `graphic/color/name`, `specificCategories/specificCategories(set<ItemCategory>)`, `categories(set)`, `components(vector<ItemCategory>)`, `nutrition(int)`, `growth(ItemType)`, `fruits(list<ItemType>)`, `organic(bool)`, `container(int)`, `multiplier(int)`, `fitsInRaw/containInRaw/constructedInRaw(string)`, `fitsin/containIn`, `decays/decaySpeed/decayList`, `attack(Attack)`, `resistances[RES_COUNT]`, `bulk/condition`, `addsEffects/removesEffects` | `Item.hpp:52-90` | 字符串字段在加载后 `translateNames/ResolveContainers` 解析为索引 |
| `ConstructionPreset` | `maxCondition`, `graphic(vector<int>)`, `walkable`, `materials(list<ItemCategory>)`, `producer`, `products(vector<ItemType>)`, `tags[TAGCOUNT]`, `productionSpot`, `dynamic`, `spawnCreaturesTag/spawnFrequency`, `placementType`, `blocksLight/permanent`, `tileReqs(set<TileType>)`, `tier`, `chimney`, `trapAttack`, `moveSpeedModifier`, `passiveStatusEffects` | `Construction.hpp:67-97` | `blueprint` 由 `graphic[0]` 与元素数推导（`Construction.cpp:664-665`） |
| `Tile` | `type(TileType)`, `vis/walkable/buildable`, `moveCost`, `construction(int)`, `low/blocksWater`, `water(shared_ptr<WaterNode>)`, `graphic`, `foreColor/originalForeColor/backColor`, `natureObject`, `npcList/itemList(set<int>)`, `filth/blood/fire(shared_ptr)`, `marked`, `walkedOver/corruption`, `territory`, `burnt`, `flow(Direction)` | `Tile.hpp:50-71` | 全部字段一起存档（`Map.cpp:801-820`） |
| `CacheTile` | `walkable`, `moveCost`, `construction/door/trap/bridge(bool)`, `moveSpeedModifier`, `waterDepth`, `npcCount`, `fire(bool)`, `x/y` | `Tile.hpp:153-171` | 由 `Tile` 赋值操作符刷新 |

### 6.3 关键代码片段

`Job` 预留与失败级联（`Source/Task/Job.cpp:186-225` 摘要）：

```cpp
void Job::ReserveEntity(std::weak_ptr<Entity> entity) {
    if (entity.lock()) { reservedEntities.push_back(entity); entity.lock()->Reserve(true); }
}
void Job::ReserveSpot(std::weak_ptr<Stockpile> sp, Coordinate pos, ItemType type) {
    if (sp.lock()) { sp.lock()->ReserveSpot(pos, true, type); reservedSpot = boost::make_tuple(sp, pos, type); }
}
void Job::Fail() { completion = FAILURE; if (parent.lock()) parent.lock()->Fail(); Remove(); }
```

`StockManager` 的工坊派单节选（`Source/Mechanism/StockManager.cpp:130-142, 268-289` 摘要）：

```cpp
int difference = minimums[type] - typeQuantities[type];
if (minimums[type] > 0 && difference > 0) {
    difference = std::max(1, difference / Item::Presets[type].multiplier);
    // fromTrees / fromEarth / Water 分别走砍树、采沼铁、灌桶
    auto range = workshops.equal_range(producers[type]);
    int workshopCount = std::distance(range.first, range.second);
    int jobCount = std::min(std::max(1, difference / workshopCount), 10);
    // 每个工坊补足 jobCount 个未完成的 AddJob(type)，且 8/10 概率递减 difference
}
```

`NPC::Damage` 核心公式（`Source/Entity/NPC.cpp:2390-2392`）：

```cpp
double resistance = (100.0 - (float)effectiveResistances[res]) / 100.0;
int damage = (int)(Game::DiceToInt(attack->Amount()) * resistance);
health -= damage;
```

`Map::CalculateFlow` 的坡度回落（`Source/Eden/Map.cpp:656-722` 摘要）：非水格 `flow == NODIRECTION` 时扫描 3×3 邻域取 `heightMap` 最低者，按其相对方位写 `flow`（八方向）；若仍为 `NODIRECTION`（平地），从 `waterArray` 随机取一个水格按其方位定向。

本章要点：
1. 实体以**整数 uid + `std::map` + `weak_ptr` 回引**组织（`Game.hpp:113-161`、`Entity.hpp:44-55`），`Item/Container` 同时保存 `shared_ptr` 环（Container 持有 Item，Item 的 `container` 为 `shared_ptr`），[推断] 依赖 `Container::~Container` 主动 `PutInContainer` 断环（`Container.cpp:43-50`），若外部仍持有共享指针可能延迟释放。
2. 存档以**名称字符串**保存 `NPC/Item/Construction/NatureObject/Spell` 的类型（`NPC.cpp:3501-3502`、`Item.cpp:688-690`、`Construction.cpp:1136-1137`、`Spell.cpp:246-247`），加载失败有兜底（NPC 回退索引 2 并立即死亡 `NPC.cpp:3568-3573, 3604`；Item 回退 `debris` `Item.cpp:712-722`；Construction 回退 `"Saw pit"` `Construction.cpp:1157-1161`）；但 `Construction::materials/products/jobList`、`Item::categories`、`StockManager` 各 `map<ItemType/int>`、`Catmgr` 仍以整数下标序列化（`Construction.cpp:1139-1152`、`Item.cpp:692-700`、`StockManager.cpp:433-448`），[归纳] 存档与 `.dat` 条目顺序呈“半耦合”，增删物品仍可能错位，源码的兜底也说明作者意识到了该问题。
3. `StatusEffect` 全表硬编码在 `Source/Mechanism/StatusEffect.cpp:26-310`（文件首注释 `//TODO: All this needs to be put into data files at some point`），每个效果用 `cooldown/statChanges/resistanceChanges/damage/contagionChance/applicableResistance` 描述；[归纳] 适合在自研项目中直接改造成数据表。

## 7. 架构范式与解耦机制

- **范式**：[归纳] 传统 OOP + 全局单例（约 90%），辅助以数据驱动（libtcod `TCODParser` 预设）、函数指针策略（`FindJob/React`）、访问者（渲染）、观察者（`ContainerListener`）；无 ECS、无 Actor 消息、无通用事件总线。
- **单例清单**：`Game::Inst()`（`Game.cpp:110-119`）、`Map::Inst()`（`Map.cpp:66-69`）、`JobManager::Inst()`（`JobManager.cpp:38-42`）、`StockManager::Inst()`、`Camp::Inst()`（`Camp.cpp:57-61`）、`Stats::Inst()`、`Announce::Inst()`、`UI::Inst()`。全部无参数构造、懒初始化，进程内唯一。
- **数据驱动/Mod**：`Mods::Load`（`Source/Config/Mods.cpp:135-181`）用 `LoadFile` 依次加载 `spells/items/constructions/wildplants/names/creatures/factions` 七个 `.dat`；同名定义覆盖：`ConstructionListener::parserNewStruct` 发现同名会 `Presets[idx] = ConstructionPreset()` 并置 `AllowedAmount=-1` 后重读（`Construction.cpp:483-502`），`SpellListener` 同理（`Spell.cpp:163-179`），[归纳] 这使 Mod 无需改核心文件即可覆盖或追加实体；`Faction::LoadPresets` 读取 `goals/goalSpecifiers/activeTime/friends/aggressive/coward`（`Faction.cpp:403-421`）；`mod.dat` 读取元数据与 `apiVersion`，不匹配 0（`Script::version`，`Engine.hpp:24`、`Engine.cpp:72`）时记录告警并跳过脚本（`Mods.cpp:167-178`）。
- **脚本与事件**：`Source/Scripting` 实现了 Python 2.7 嵌入（`Engine::Init`，`Engine.cpp:74-145`）、`gcamp` 模块注册（`API/Functions.cpp:122` 等）和 `Event.cpp` 的 `onGameStart/onGameEnd/onGameSaved/onGameLoaded/onBuildingCreated/onBuildingDestroyed/onItemCreated/onTierChanged` 回调，但主程序 `GCamp.cpp:78,127,179,327`、`Game.cpp:283,763,841,1277,1294`、`Mods.cpp:176`、`Data.cpp:135,253`、`Construction.cpp:266` 中相关调用全部被注释，`Source/CMakeLists.txt` 也未 `ADD_SUBDIRECTORY(Scripting)`。`DevConsole.cpp:164-165` 仍引用 `Script::ExtractException/LogException`，与该库未链接形成潜在断链（[推断] 仅因未编译 DevConsole 的该分支或已链接空实现？实际 `Source/User` 会编译 DevConsole；需重开脚本时一并核对）。
- **渲染与机制解耦**：`ConstructionVisitor`/`DrawConstructionVisitor` 把建筑种类与绘制分离（`Construction::AcceptVisitor`，`Construction.cpp:1073-1075`）；`MapRenderer` 抽象（`Include/Goblin/Eden/MapRenderer.hpp:46-87`）隔离字符/瓦片集渲染，`Game::ResetRenderer`（`Game.cpp:716-748`）按配置切换。
- **“避免系统爆炸”的现状**：项目以“大单例 + 大 switch + 数据表”组织，`Game.cpp` 3,004 行、`NPC.cpp` 3,650+ 行（`Think()` 约 1,000 行；`GCamp.cpp:285` `// XXX: This really needs serious refactoring.`、`NPC.cpp:654` `//TODO split that monster into smaller chunks`），机制间直接相互调用（`Job.cpp` include `Game/Map/Stockpile/Door/Farmplot`）。[归纳] 优点是集中、存档简单；缺点是难测试（`Test/Unit` 仅有 `TestCoordinate.cpp`，`Test/Unit/CMakeLists.txt`）与难扩展。

本章要点：
1. 数据驱动只覆盖“静态定义”，所有规则（生产、AI、状态、事件）仍硬编码在 C++：`StatusEffect.cpp:26`、`StockManager.cpp:82`（Bog iron/Water 特例，`//TODO: Think about this`）、`NPC.cpp:3273`（`//TODO all those messages should be data-driven`）。
2. Python 脚本桥的 API 版本机制设计完整（`apiVersion == Script::version`，`Mods.cpp:167-178`、`Engine.hpp:23-24`），但运行期完全停用；[归纳] 如果自研项目需要 Mod 脚本，应保留“版本协商 + 白名单 API”的思路但不要复用其 Boost.Python 2.7 实现。
3. 全部子系统经全局单例互相可见（`Game.hpp:106-161`、`Map.cpp:64-69`、`JobManager.cpp:36-42`），[推断] 这是“无法单测、无法并行世界”的根因（第 12 章）。

## 8. 性能优化、并发与 GPU

- **固定帧率 + 分层频率**：25Hz 主循环（`GCamp.cpp:144-180`），重系统降至 1Hz/月度（`Game.cpp:1082-1142, 1248-1281`），`halfRendering` 隔帧绘制（`GCamp.cpp:151-152, 168-172`）。
- **抽样/概率节流**：水 1/50 + 末尾 10（`Game.cpp:1150-1178`）、自由物品 1/125 或刷新标志且大列表抽 1/4（`Game.cpp:1220-1245`）、Naturify 1/25（`Map.cpp:749`）、NPC 思考 5Hz（`NPC.cpp:109, 670`）、NPC bulk 重算 1/25（`NPC.cpp:423-431`）、自由物品扫描条件（`Game.cpp:1220`）、火/烟/污物/病传染均用 1/N 抽签。
- **有界计算**：匈牙利矩阵 ≤20×20（`JobManager.cpp:392-402`）；`ScanSurroundings` 在 `nearNpcs > 16` 时提前终止（`NPC.cpp:3005`）；`CreateFilth/Blood` 迭代上限 1000（`Game.cpp:1947, 2063`）；`FindFilth` 只随机抽 30 个节点（`Game.cpp:1030-1047`）；`CreateItem` 放置最多 20 次尝试（`Game.cpp:365-376`）。
- **空间缓存与脏标记**：`CacheTile` + `changedTiles` + `shared_mutex`（`Map.hpp:42-48, 206`；`Map.cpp:778-799`）。
- **并发**：唯一并发是寻路：`NPC::pathingThreadCount` 静态上限 12（`NPC.cpp:1724-1745`），每次 `findPath` `new TCODPath` 并可能新建 `boost::thread`；`tFindPath` 持 `pathMutex` 与 `Map::cacheMutex` 共享读锁（1872-1893）；`Game::ProgressScreen` 用 promise/future 在后台跑加载/存档（`Game.cpp:613-652`）。
- **渲染热点**：`TCODMapRenderer::DrawMap` 注释 `//TODO: Optimize. This causes the biggest performance hit by far right now`（`Source/Graphics/TCODMapRenderer.cpp:60`）：每帧在临时 `TCODConsole minimap` 上逐格 `putCharEx`，依次叠加水/污物/自然物/建筑/物品/NPC/法术/marker，最后整屏 blit。`Game::FlipBuffer` 另做一次 `TCODConsole::blit` 与 `flush`（`Game.cpp:1518-1526`）。可选的 `OGLTilesetRenderer` 用 GLSL 着色器把控制台字符/瓦片 ID 打包进纹理 RGB 查表（`Source/Graphics/Tile/OGL/OGLTilesetRenderer.cpp` 中的 `tiles_frag_shader` 等），`SDLTilesetRenderer` 为 SDL 后端。
- **无 GPU 计算、无 SIMD、无对象池**；`TCODMapRenderer.cpp:73-95` 的 `InternalDrawMapItems` 按 `std::map` 遍历并逐个 `Draw`。

本章要点：
1. 项目性能哲学是“**固定预算 + 抽样延迟**”而非并行：把 50 万格水的更新摊到约 2 秒（`Game.cpp:1144-1147` 注释），把自由物品入库摊到约 5 秒，属于典型单线程仿真降压手段。
2. 寻路线程“按需创建、用完即销毁、全局上限 12”（`NPC.cpp:1736-1745`），[归纳] NPC 密集移动时线程创建开销与 `cacheMutex` 争用会抵消并行收益，且超限后退化为同步阻塞主线程。
3. 渲染每帧重画全部可见地形与实体（`TCODMapRenderer.cpp:60-140`），没有脏矩形/图层缓存；`TileSetRenderer` 有 sprite 变体表但同样逐格绘制（[推断] 依据 `TileSet.hpp:59-97` 的逐格 DrawXxx 接口）。

## 9. 存档、序列化、数据驱动与 Mod

- **格式**（`Source/Config/Serialization.cpp:45-97, 148-262`）：Boost.Serialization 二进制归档（`Serialization.hpp:48-49`）；文件头为魔术字 `0x47434d50`（'GCMP' 反转）、1 字节格式版本 `0x01`、1 字节压缩标志（0 无压缩 / 1 zlib deflate level 6，配置项 `compressSaves`）、保留字节/整数，payload 为 `Entity::uids`、`*Game`、`*JobManager`、`*Camp`、`*StockManager`、`*Map`。写入通过 `Game::SavingScreen` 在后台线程完成（`Serialization.cpp:197`；`Game.cpp:613-652`）。
- **版本纪律**：顶部注释规定 save/load 同步、字段只追加、删除字段保留旧版读取、魔术字不变、每次改动提升 `BOOST_CLASS_VERSION`（`Serialization.cpp:45-62`）。实例：`Map::load` version 0 读旧 `Direction`、>=1 读 `weather`、>=2 读高度图并全图标脏（`Map.cpp:822-853`）；`JobManager::load` version 0 兼容 3 级优先级（`JobManager.cpp:568-589`）；`Game::load` version<1 迁移旧阵营陷阱数据（`Game.cpp:2956-2980`）；`Camp::load` version 0 跳过废弃 int、>=1 读 `spawningPool`、>=2 读 `diseaseModifier`（`Camp.cpp:266-289`）；`NPC::load` version>=1 读 `jobBegun`（`NPC.cpp:3629-3631`）；`Job::load` version>=1 读 `statusEffects`（`Job.cpp:467-469`）。
- **实体类型与预设引用**：见第 6 章要点 2——实体类型以名称字符串存（`NPC.cpp:3501-3502`、`Item.cpp:688-690`、`Construction.cpp:1136-1137`、`NatureObject.cpp:213-214`、`Spell.cpp:246-247`），缺失时兜底；但大量 `ItemType/ItemCategory` 索引仍按整数序列化。存档后处理链：`TranslateContainerListeners()`（`Container::listenersAsUids` 重建裸指针，`Container.cpp:170-180`；`Game.cpp:2375-2400`）+ `ProvideMap()`（`Game.cpp:2859-2880`）+ `Faction::InitAfterLoad()/TranslateMembers()`（`Faction.cpp:314-345`）。
- **确定性**：全局 `Random` 由时间播种（`Source/Math/Random.cpp` 的 `GetStandardSeed` 与 `Random::Init`），`Game::Init` 另有 `srand(time(0))`（`Game.cpp:695`）；无回放/校验；寻路线程引入调度非确定性；[归纳] 不支持确定性回放与多人锁步。
- **自动存档/手动**：每年 EarlySpring `autosave1/autosave2` 交替保存（`Game.cpp:1103-1110`）；`Data::SaveGame` 对重名弹确认、文件名经 `SanitizeFilename`（实现目前直接返回原名，消毒代码被注释，`Source/Config/Data.cpp:106-127`，注释 `/* TODO: Check why the Mac side ... */`）。
- **配置**：`Config::Init` 注册默认 cvar（`resolutionX=800/resolutionY=600/fullscreen=0/renderer=0/useTileset=0/tileset=""/tutorial=1/riverWidth=30/riverDepth=5/halfRendering=0/compressSaves=0/translucentUI=0/autosave=1/pauseOnDanger=0`）与键位（`Config.cpp:71-108`）；`Save()` 输出 `setCVar('k','v')`/`bindKey(...)` 行（`Config.cpp:50-69`）；`Paths::Init` 支持 `goblin-camp.portable` 便携模式，否则用用户目录 `config.py` 等（`Source/Config/Paths.cpp:149-177`）。
- **Mod/Tileset**：见第 7 章；`TilesetParserV1/V2` 解析瓦片集（V2 含动画、NPC/物品/建筑/法术/状态 sprite 与 `Modify` 增量合并，`Include/Goblin/Graphics/Tile/TilesetParserV2.hpp`），`Mods.cpp:162-165` 还会采集瓦片集 mod 元数据。

本章要点：
1. 存档头与 payload 布局已有明确规范、zlib 可选压缩与逐类版本迁移（`Serialization.cpp:64-97`），是旧式 C++ 项目里少见的“认真做兼容”案例；[归纳] 迁移到新项目时值得保留其“魔术字+格式版本+压缩标志+类版本+读档后重连弱引用”的骨架。
2. 读档后的 `Translate*`/`ProvideMap` 三连（`Serialization.cpp:255-258`）表明 Boost.Serialization 对裸指针/`weak_ptr`/监听者支持不完整；`Job::save` 还把 `reservedSpot` 的 `boost::tuple` 拆成三个字段写、读时重组（`Job.cpp:414-416, 449-455`），[归纳] 代码负担高。
3. `.dat` 加载依赖包目录 `Library/gcamp_core` 与 mod 覆盖顺序（`Mods.cpp:151-157`），而存档又引用预设名/索引，[推断] 版本升级或卸载 mod 后读档行为依赖兜底路径（NPC 死亡、物品变 debris、建筑变 Saw pit），并非完整兼容。

## 10. 表现层与交互/网络

- **渲染管线**：libtcod 根控制台 + 离屏 `buffer`（`Game.hpp:163`）；`Game::Draw`（`Game.cpp:1489-1521`）调用 `renderer->DrawMap(Map::Inst(), focusX, focusY, posX*charX, posY*charY, sizeX*charX, sizeY*charY)`，随后 `UI::DrawTopBarMessage` 显示风、营地、兽人/地精数、年份季节与 FPS，再 `UI::Inst()->Draw(console)`；`FlipBuffer`（`Game.cpp:1518-1526`）`TCODConsole::blit` 到 root 并 `flush()`。渲染器切换逻辑在 `Game::ResetRenderer`（`Game.cpp:716-748`）：`useTileset` 时 `CreateTilesetRenderer` 尝试 OGL/SDL，失败回退 `TCODMapRenderer`。
- **瓦片集**：`TileSet`（`Include/Goblin/Graphics/Tile/TileSet.hpp:41-197`）以 `boost::array` 存地形（`TILE_TYPE_COUNT` 项）/光标/状态 sprite、`unordered_map` 存名字到 NPC/自然物/物品/建筑/法术 sprite 的索引；`TileSetRenderer.cpp` 的 `DrawMap` 逐格调用 `DrawTerrain/DrawWater/DrawNPC/DrawItem/DrawBaseConstruction/...`（`TileSet.hpp:59-97` 的方法族；`TileSetRenderer.cpp:344` 注释 `//TODO factorize all those DrawFoo`）。
- **UI 框架**：手写 `UIContainer/Frame/Menu/Dialog/Button/ToggleButton/LiveButton/Spinner/TextBox/UIList/ScrollPanel/MessageBox/Tooltip/Announce`，回调用 `std::function`/`boost::bind`；`SquadsDialog`（`Source/User/Interface/SquadsDialog.cpp:36-91`）可创建/修改/删除小队、设成员数/优先级/武器/护甲类别与 Guard/Follow/Patrol 订单；`StockManagerDialog` 设最低库存；`SideBar` 显示选中实体与命令；`JobDialog` 列出 `JobManager::Draw` 的作业；`Announce` 消息队列（`Source/User/Interface/Announce.cpp:56-105`）支持去重计数、点击居中、1,000 条历史。
- **输入**：`UI::Inst()->Update()` 每帧读取键鼠；光标模式 `CursorType`（`MapRenderer.hpp:25-44`）区分建造/堆放区/砍树/收获/命令/挖掘/领地/收集/无等；默认键位见 `Config.cpp:88-106`（`m` Squads、`s` StockManager、`j` Jobs、`t` TerrainOverlay、`b` Basics、`w` Workshops、`o` Orders 等）。`Game::TileAt` 把像素转瓦片（`Game.cpp:1464-1466`）。
- **调试/开发**：`-dev` 启用 `devMode`（`GCamp.cpp:109-112`），`DumpContainer`/`Damage(Coordinate)` 等 GM 函数（`Game.cpp:2598-2619`）供开发；`DevConsole` 依赖被注释的脚本引擎；`Map::ToggleOverlay` 支持领地/地形叠加显示（`Map.hpp:33-34`；`Map.cpp:410-415`）。
- **网络/多人**：无。没有任何 socket、锁步、预测回滚或存档同步代码。

本章要点：
1. 渲染解耦到 `MapRenderer` 抽象（`MapRenderer.hpp:46-87`）并支持字符/OGL/SDL 三后端，是该项目少数清晰的架构边界；但默认 `TCODMapRenderer` 每帧全量重绘（`TCODMapRenderer.cpp:60-140`）。
2. 游戏信息全部通过顶栏文本与 `Announce` 消息呈现（`Game.cpp:1505-1520`），[归纳] 缺少统计图/趋势面板，宏观决策依赖玩家自行观察。
3. `Game::Draw` 的 `drawUI=false`、`posX/posY/sizeX/sizeY` 参数允许子区域绘制（`Game.cpp:1489-1499`），[推断] 留给小地图/截图或分屏，但全仓库未见其它调用点（除 `Game::Draw()` 默认参数）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（强烈建议）

1. **“最低库存 → 自动派单”宏观计划器** — 为什么：把玩家从微观操作解放，逻辑简单可解释，是殖民地经济核心。落地要点：每资源维护 `(minimum, quantity, inFlightJobs, producers/workshops)`；1Hz 计算 `deficit = minimum - quantity`，`jobCount = clamp(deficit / multiplier / workshopCount, 1, 10)`；采集类扣在途作业；产出入库触发数量增量；超量可倾倒物进回收池。来源：`Source/Mechanism/StockManager.cpp:62-128, 130-322`；`Source/Util/Game.cpp:1349-1462`。适配代价：低-中。
2. **Job = 有序 Task 列表 + 前置/父作业** — 为什么：能表达“分批搬原料→开工”“分批搬建材→建造”的复合流程，前置失败可级联取消。落地要点：`Job{tasks[], priority, preReqs[], parent, attempts, internal}`；施工/生产把 Pickup 子作业设为 prereq；`JobManager::Update` 每秒解冻前置完成者；`Task{action, target, entity, itemCategory, flags}`。来源：`Include/Goblin/Task/Job.hpp:45-160`；`Source/Mechanism/Construction.cpp:795-866`；`Source/Util/Game.cpp:133-243`；`Source/Task/JobManager.cpp:172-249`。适配代价：中。
3. **显式预留协议（Entity / Spot / Container Space / Tool）** — 为什么：防止多个工人抢同一物品/同一格，是自动调度稳定性的关键。落地要点：创建作业时对目标物品 `Reserve(true)`、存入点 `ReserveSpot`、容器 `ReserveSpace(bulk)`；析构/取消/失败统一释放并通知 `connectedEntity`；按类别统计在途工具任务数避免超发。来源：`Source/Task/Job.cpp:64-79, 186-219`；`Source/Util/Game.cpp:1420-1456`；`Source/Mechanism/Stockpile.cpp:531-560`；`Source/Task/JobManager.cpp:377-381`。适配代价：低。
4. **分层优先级 + 有界匈牙利（或贪心近似）匹配** — 为什么：把空闲工人与待办任务的匹配从“随机抢单”升级为全局较优，显著减少空跑。落地要点：按 VERYHIGH→LOW 逐层，每层取 ≤20 作业与等待工人，构造 `10000 - 距离`（工具类别不符 `-2000`）成本矩阵，用匈牙利求最大权匹配或先实现贪心/最近邻；性能不足时进一步分桶（按区域）。来源：`Source/Task/JobManager.cpp:376-518`；`Source/Task/KuhnMunkres.cpp:19-147`。适配代价：中（贪心低，匈牙利中）。
5. **数据驱动的“物品类别树 + 配方 + 建筑 + 生物”表** — 为什么：内容与 Mod 扩展成本最低。落地要点：`category_type(parent, flammable)`；`item_type(category[], components[], constructedin, multiplier, fitsin, containerSize, decay, nutrition, bulk, attack, addStatusEffects)`；加载后由 `constructedin` 反查建筑并标 `producer`；同名定义覆盖实现 Mod 覆盖。来源：`Library/gcamp_core/items.dat`、`Library/gcamp_core/constructions.dat`、`Source/Mechanism/Construction.cpp:761-793`、`Source/Config/Mods.cpp:135-181`、`Source/Entity/Item.cpp:233-522`。适配代价：中。

### Should（值得做）

6. **小队订单轮转 + 装备类别自动补给** — 为什么：用极少状态实现可循环的 Guard/Follow/Patrol 与自动换装。落地要点：`Squad{members[], orders[], targets[], priority, weaponCat, armorCat}`；`GetOrder(orderIndex)` 轮转；`GetSquadJob` 先补武器/箭袋/弹药/护甲，再按订单生成 `MOVENEAR→WAIT` 或远程找高地；务必为每个 `Order` 枚举实现分支并加测试。来源：`Include/Goblin/Mechanism/Squad.hpp:31-101`；`Source/Entity/NPC.cpp:1895-2014`；`Source/Util/Game.cpp:2185-2203`。适配代价：低-中。
7. **阵营级目标机（goals + goalSpecifiers + activeTime）** — 为什么：几十行数据即可产生“拆家/屠杀/偷粮/巡逻/超时撤退”的敌对势力。落地要点：`goals` 有序列表配参数（物品类别/建筑）；`activeTime` 按月倒计时到期 `FLEEMAP`；目标找不到就推进 `currentGoal`；友邻关系共享陷阱信息。来源：`Library/gcamp_core/factions.dat`；`Source/Mechanism/Faction.cpp:141-318, 424-441`。适配代价：低。
8. **脏瓦片 + `CacheTile` 只读寻路缓存** — 为什么：让寻路脱离写地形并发执行，且缓存紧凑规则。落地要点：可写 Tile 与只读 CacheTile 分离；写路径打脏集合，帧末批量同步；寻路只读缓存；线程数限额或预算队列。来源：`Include/Goblin/Eden/Map.hpp:41-48, 206`；`Source/Eden/Map.cpp:778-799`；`Source/Entity/NPC.cpp:1726-1746, 1872-1893`。适配代价：中。
9. **固定步长 + 分层更新频率** — 为什么：25Hz 把重系统降到 1Hz/月度，简单有效。落地要点：`UPS=25`、`MONTH=UPS*60*4`；每帧快系统（NPC/任务/短命特效）、每秒慢系统（库存/JobManager/小队/营地）、每月宏观（季节/腐烂/修理/耕种）；低频系统用显式倒计时或轮转，不靠隐式随机。来源：`Source/Util/GCamp.cpp:144-180`；`Source/Util/Game.cpp:1079-1347`。适配代价：低。
10. **库存容器需求驱动（demand/rebalance）** — 为什么：空容器与可容纳物自动配对，减少玩家管控。落地要点：堆放区记录 `demand[cat]`：放入可装容器类物品 `+1`，放入空容器则按容量抵扣并触发 `Reorganize()`；当需求波动超阈值（10）扫描其他堆放区把多余容器/物品转存。来源：`Source/Mechanism/Stockpile.cpp:596-645, 813-838`；`Source/Util/Game.cpp:2832-2857`。适配代价：低。

### Nice（可选）

11. **进度等级门槛（多条件从高到低判定）** — 为什么：用“工坊数 + 累计产出 + 人口”驱动解锁与地名升级；务必把 `workshops/farmplots` 计数接线完整（见第 12 章反面案例）。来源：`Source/Util/Statistics.cpp:172-215`；`Source/User/Interface/Menu.cpp:191-199`。
12. **风向驱动的火/烟飞溅 + 季节地表翻面** — 用 `flow/风` 场 + 低概率 `spell` 投射物实现森林大火与烟柱；季节转换逐批换格（速率爬坡 + 按行分帧）避免卡顿。来源：`Source/Mechanism/Fire.cpp:67-200`；`Source/Mechanism/Weather.cpp:98-170`。
13. **弹道高度与 `FlightPath`** — 统一处理箭矢、投掷物、火焰、烟、被击飞、抛散材料；低空命中判定用高度概率。来源：`Include/Goblin/Entity/Entity.hpp:33-37, 84`；`Source/Entity/Item.cpp:591-657`；`Source/Mechanism/Spell.cpp:85-149`。
14. **`StatusEffect` 字段化设计** — 即便暂不数据化，也按 `cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance` 建模，可在自研项目直接改为 JSON/表格。来源：`Include/Goblin/Mechanism/StatusEffect.hpp:48-103`；`Source/Mechanism/StatusEffect.cpp:28-310`。
15. **Mod 元数据 + `apiVersion` 协商 + 同名覆盖** — 来源：`Source/Config/Mods.cpp:115-181`；`Source/Mechanism/Construction.cpp:483-502`。

## 12. 避坑、失败教训与未竟之处

1. **重构断线让宏观系统失效** — 证据：`Camp::UpdateTier()` 仅在 `Include/Goblin/Mechanism/Camp.hpp:67` 声明，全局无定义无调用；`Camp::tier` 只在 `Camp.cpp:252, 274` 存读，从不赋值；`Statistics::workshops/farmplots`（`Statistics.hpp:31-36`）无任何递增入口，`GetProgressionLevel` 却以 `workshops` 为条件（`Statistics.cpp:185-205`）。触发条件：进入游戏后任何时候——结果 `Menu.cpp:191-199` 只放开 tier 0 建筑、`Events.cpp:136-143` 只刷 tier≤1 敌人、进度等级永远 0。[推断] 由旧 `Stats` 迁到 `Statistics` 时漏接线。教训：宏观数值链必须有端到端集成测试（从建工坊到升级）。
2. **脚本系统整块停用但依赖残留** — 证据：`GCamp.cpp:78, 127, 179, 327`、`Game.cpp:283, 763, 841, 1277, 1294`、`Mods.cpp:176`、`Data.cpp:135, 253`、`Construction.cpp:266` 全部注释 `Script::...`；`Source/CMakeLists.txt` 不含 `Scripting`；顶层 `CMakeLists.txt:26` 仍找 Python 2.7；`Library/gcamp_core/tutorial.py`、`gcamp/*.py` 成死代码。触发条件：Mod 声明 `apiVersion=0` 也不会加载脚本；`DevConsole.cpp:164-165` 仍调用 `Script::ExtractException/LogException`。[推断] 重开脚本前该处会链接失败或需补桩。教训：不要保留“半断线”的可选能力；要么完整删除并更新文档，要么在同一 PR 恢复并加测试。
3. **PATROL 订单无实现 + `hostileSquadList` 死字段** — 证据：`NPC.cpp:1970-2011` 的 `switch (squad->GetOrder(...))` 只有 `GUARD/FOLLOW`，`PATROL` 落 `default` 返回 false，随后 `Idle`（因为 `MemberOf()` 非空使 `JobManagerFinder` 不入等待队列，`NPC.cpp:2016-2023`）；UI 却有 Patrol 按钮（`SquadsDialog.cpp:71`）。`Game.hpp:157` 的 `hostileSquadList` 只在 `Game.cpp:2906, 2987` 存读，从未写入或读取。教训：命令枚举要在 UI、数据、AI 三端做穷举检查。
4. **`Entity::uid` 只增不减** — 证据：`Source/Entity/Entity.cpp:36` `uid = uids++; //FIXME: Entity should keep track of freed uids`，`Entity::uids` 作为存档第一项（`Serialization.cpp:150`）。触发条件：长时间运行大量创建/销毁物品（火焰烧物、战斗血/杂物）——[推断] uid 单调膨胀、回收槽缺失，且外部“按 uid 引用”依赖全局计数一致。应改“槽位 + 代数”稳定句柄。
5. **每格两个 `std::set` 的 Tile 内存与缓存问题** — 证据：`Tile.hpp:62-63` `std::set<int> npcList; std::set<int> itemList;`，50 万格 `boost::multi_array<Tile,2>`（`Map.cpp:37-46`）。触发条件：任何规模的地图；每个空格仍持有两个 set 对象。应改为稀疏层/SoA 或在格上仅存链表头。
6. **全表线性扫描库存** — 证据：`Game::FindItemByCategoryFromStockpiles/FindItemByTypeFromStockpiles` 每次遍历所有 `staticConstructionList`（`Game.cpp:942-1000`），源码自注 `// TODO this currently checks every stockpile...`（942, 970）。触发条件：每次生产派单、入库、取食、拾取——NPC/堆放区多时 O(NPC×Stockpile)。应维护空间索引/需求桶。
7. **按需新建线程的寻路** — 证据：`NPC.cpp:1736-1745` 每次寻路 `new TCODPath` 且可能 `boost::thread`，上限 12 为硬编码静态；超限同步计算阻塞主线程。触发条件：大量 NPC 同时换目标（集合、战斗、迁徙）。应改固定线程池 + 预算队列 + 路径缓冲复用。
8. **上帝类与巨型状态机，且无测试** — 证据：`Game.cpp` 3,004 行、`NPC.cpp` 3,650+ 行、`Think()` 约 1,000 行（655-1654）、`GCamp.cpp` 含 UI 1,066 行；`GCamp.cpp:285` `// XXX: This really needs serious refactoring.`、`GCamp.cpp:600` `// XXX: No, really.`、`NPC.cpp:654` `//TODO split that monster into smaller chunks`；唯一单测是 `Test/Unit/TestCoordinate.cpp`。触发条件：任何行为修改——回归只能靠手玩。
9. **Boost.Serialization 紧耦合与字段顺序纪律** — 证据：`Serialization.cpp:45-62` 注释列出严格规则；字段只能末尾追加；`Job.cpp:414-416, 449-455` 拆 tuple；`Container.cpp:139-180` 裸指针监听者需 uid 重建；`Game.cpp:2956-2980` 读档迁移旧阵营。存档还应与 `.dat` 的整数下标一致（第 6 章要点 2），[归纳] 切换平台/编译器/Boost 版本都可能导致二进制不兼容。建议新项目用带 schema 版本的自描述格式（JSON/MessagePack/平铺结构）并对存档做 golden 测试。
10. **隐式随机与硬编码特例** — 证据：业务分支中大量 `Random::Generate(N)==0`（`Fire.cpp:89-125`、`Water.cpp:76, 97`、`Events.cpp:58-92`、`Game.cpp:1152, 1220`、`NPC.cpp:444-450`）；`StockManager.cpp:82-92` 对 "Bog iron"/"Water" 硬编码；`StatusEffect.cpp:26` 效果未数据化；`NPC.cpp:3273` 消息未数据化；`Spell.cpp:44` `//TODO: I don't like making special cases like this, perhaps a flag instead?`。触发条件：调参/复现/测试。应抽出配置化概率与可注入 RNG。
11. **`EarlySpring` 缺 `break`** — 证据：`Game.cpp:1100-1113`，春初会落入 `SpawnTillageJobs()`。触发条件：每年春初；[推断] 有意但易被误改，迁移时应显式写成两个条件分支。
12. **`ScanSurroundings` 的“故意错误”** — 证据：`NPC.cpp:2929-2945` 注释自承同一射线上最后写入者获胜，`threatLocation` 可能是较远敌人。触发条件：多个敌人在同一直线方向时，胆小鬼可能向近敌方向逃跑。可接受于体验，但若做策略 AI 不应沿用。
13. **物品落定“跳墙”搜索** — 证据：`Item.cpp:569-586` 落地若不 walkable 则半径 1..9 内找可行走格并瞬移，注释 `//TODO consider using something more believable here; the item would jump over 9 walls?`（573）。触发条件：抛射物落点不可行走。
14. **档次/疾病数值瑕疵** — 证据：`Camp::Update` `diseaseModifier = (int)pow((pop-20)/10, 2.0f)`（`Camp.cpp:135`），整数除法使 20–29 人修正为 0，≤20 人负值平方后为正；`NPC.cpp:544` 用它扣减玩家友方 `DISEASE_RES`。触发条件：人口 >20 起，人口越少反而抗病越差（<20 时修正为正）。应改为 `max(0, (pop-20)/10)` 再平方。
15. **文件头消毒被注释与 `@bug`** — 证据：`Data.cpp:106-127` `SanitizeFilename` 直接 `return filename;`，`TODO` 注释保留旧逻辑；`Data.cpp:264-266` 注释自承 `@bug If sanitized filename is empty, will use @ instead`。触发条件：Windows 下含非法字符的玩家存档名。
16. **`Stockpile::FindItemByCategory/Type` 代码高度重复且语义依赖容器首元素** — 证据：`Stockpile.cpp:108-229, 231-347`（`//TODO: Remove repeated code`，107）；只检查每个格 `containers` 的 `*begin()` 物品（及若首物品是容器则遍历内容物），[推断] 一个堆放格容器只放一个物品的隐含假设被 `Container` 容量模型弱化，多物品格可能漏找。迁移时应把“格内物品列表”语义显式化。

## 13. 关键源码导读路径

1. `Source/Util/GCamp.cpp:69-180` — `GCMain` 启动与 `MainLoop` 25Hz 固定步长循环（暂停、半渲染、sleep 对齐）。
2. `Source/Util/GCamp.cpp:182-283` — `StartNewGame` 落点选择、初始单位/物资/尸体/领地。
3. `Source/Util/Game.cpp:1079-1347` — `Game::Update` 全系统调度、月度结算、抽样更新、延迟队列。
4. `Source/Util/Game.cpp:1555-1718` — `GenerateMap` 河道 Bezier、山丘、侵蚀、高度→瓦片、沼泽、流向。
5. `Source/Eden/Map.cpp:510-726` — `CalculateFlow` 两段流向场与水体 O(1) 抽样缓存注释。
6. `Source/Eden/Map.cpp:84-113, 307-334, 778-799` — `getWalkCost`/`IsWalkable`/`GetMoveModifier`/`UpdateCache`。
7. `Source/Entity/NPC.cpp:408-526, 528-651` — `NPC::Update` 与 `UpdateStatusEffects`（需求、着火、疾病、自动找药）。
8. `Source/Entity/NPC.cpp:655-1654` — `Think()` 任务执行状态机（MOVE/KILL/DIG/REPAIR/SLEEP/STOCKPILEITEM 等）。
9. `Source/Entity/NPC.cpp:1895-2113` — `GetSquadJob` 小队装备/命令与 `PlayerNPCReact`。
10. `Source/Entity/NPC.cpp:1656-1746, 1872-1893` — `StartJob` 工具任务前插、`Move` 速度累积、寻路线程 `tFindPath`。
11. `Include/Goblin/Task/Job.hpp:45-160` 与 `Source/Task/Job.cpp:64-79, 186-225` — Job 字段与预留/失败级联。
12. `Source/Task/JobManager.cpp:44-99, 172-249, 376-518` — AddJob/CancelJob、Update 解冻、Hungarian 指派与 20 上限。
13. `Source/Task/KuhnMunkres.cpp:19-147` — `FindBestMatching` 匈牙利算法实现。
14. `Source/Mechanism/StockManager.cpp:62-128, 130-322` — 可生产物识别、最低库存驱动自动派单。
15. `Source/Mechanism/Construction.cpp:201-270, 317-474, 761-866` — Build/Use 配方消耗与 `ResolveProducts`/`SpawnProductionJob`。
16. `Source/Util/Game.cpp:133-243, 1349-1462` — `PlaceConstruction` 建造前置作业、`StockpileItem` 入库选择与优先级。
17. `Source/Mechanism/Faction.cpp:141-318, 424-441` — 阵营目标机与 `factions.dat` 解析。
18. `Source/Mechanism/Events.cpp:55-166` — 敌袭/良性动物/移民/迁徙的节律与 tier 加权。
19. `Source/Config/Serialization.cpp:45-262` — 存档文件头、压缩、payload 顺序、读档后处理。
20. `Source/Config/Mods.cpp:135-181` 与 `Library/gcamp_core/items.dat:448-620` — Mod 加载顺序与物品配方示例。
21. `Source/Graphics/TCODMapRenderer.cpp:60-140` 与 `Source/Util/Game.cpp:716-748` — 渲染性能热点与渲染器切换。
22. `Source/Entity/Item.cpp:46-126, 540-657` — 可燃性推导、阵营库存钩子、弹道与撞击。

## 14. 局限与未验证项

- **未逐行通读的部分**：`Source/Graphics/Tile/TileSetRenderer.cpp`、`OGLTilesetRenderer.cpp`、`TilesetParserV1/V2.cpp` 的完整绘制/解析路径；`Source/User/Interface/*` 的多数对话框布局代码；`Source/Scripting/*` 全部实现仅确认了入口/事件签名与停用状态；`Source/Mechanism/Trap.cpp`、`Door.cpp`、`Blood.cpp`、`Filth.cpp`、`Attack.cpp` 仅读关键片段；`vendor/libtcod`、`Test/Mock/FakeIt`、`tools/` 未展开。
- **未构建/未运行**：未编译、未运行游戏或任何仓库脚本；因此“Camp tier 恒为 0”“PATROL 不生效”“DevConsole 链接断链”“疾病修正数值瑕疵”等是静态阅读结论，其中 `Camp::tier` 无赋值、`UpdateTier` 无定义、`Statistics::workshops` 无写入、`GetSquadJob` 无 PATROL 分支为可复核事实，对实际可玩性的影响为 [推断]。
- **文档与代码不一致**：`Readme.md:14-24` 称可 `mkdir Build && cmake .. && make`，而 `BUILD.using_cmake.md:1-3` 说明需 Debian Jessie chroot + 旧 Boost/SDL1.2/Python2.7；`Goblin Camp/Readme.txt` 描述 0.2/0.21 的疾病、教程、Python 事件等功能，但脚本引擎停用后教程与部分事件宏不可用；`Documentation/dev-guide.rst` 全部章节为 `TODO`（代码布局、控制流、脚本、存档等均未写）。
- **不可验证说法**：README 中“macromanaging economy and military”的定位与版本功能列表只作 [自述] 引用；FPS/性能数据无基线，`TCODMapRenderer.cpp:60` 的“最大性能瓶颈”为作者自述而非实测。
- **可能的解读偏差**：`EarlySpring` fall-through 是否有意；`RawCreated` 等；`Game::Init` 初始 `season=LateWinter` 随后被 `SetSeason(EarlySpring)` 覆盖是否仅影响加载画面；`Camp::GetDiseaseModifier` 的整数除法是否因作者预期 `pop-20>=10` 才触发。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`Source/Platform/unix/main.cpp:22-24`（或 `Source/Platform/windows/main.cpp:71`）收集 `args` 调 `GCMain(args)`（`Source/Util/GCamp.cpp:69`）；`GCMain` 执行 `Paths::Init/Random::Init/Config::Init`（75-77）、`TCOD_sys_startup`、`Data::LoadConfig/LoadFont`（83-85）、`Game::Inst()`（88，首次触发 `Game::Init` 与 `Map::Inst` 分配 500×500 网格，`Game.cpp:110-119, 673-714`）、`Game::LoadingScreen(&Mods::Load)`（89，加载 `.dat` 预设，`Mods.cpp:187-226`）、`MainMenu()`（119）。玩家选择 New Game 后 `ConfirmStartNewGame`（`GCamp.cpp:310-329`）经 `Game::LoadingScreen(&StartNewGame)` 生成地图与初始实体（182-283），随后调用 `MainLoop()`（`GCamp.cpp:144`）；`MainLoop` 设 `Running(true)` 后进入 `while (game->Running())`，第一轮调用 `UI::Inst()->Update()`、`game->Update()`（首帧 tick=1）、`Announce::Update()`、`game->Draw()`、`FlipBuffer()` 并以 `sleepMilli` 对齐 40ms（154-177）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
见第 2.3 节：`Game::Update` 依序为 `++time`/月度块 → 水抽样 → `npc->Update()`+`npc->Think()` → `JobManager::AssignJobs()` → 清理死 NPC → 动态建筑 `Update()` → 飞行物品 → 自由物品入库 → （1Hz）小队/`StockManager`/`JobManager::Update`/进度与 `Camp::Update` → `Events::Update` → `Map::Update`（Naturify/天气/缓存）→ `delays` → game-over → 火 → 法术 → `Faction::Update`（`Game.cpp:1079-1347`）。依赖方向：`NPC::Think` 依赖 `Job/Construction/Map/StockManager`（`NPC.cpp:978-991, 1310-1333`）；`AssignJobs` 依赖 `NPC::Expert()` 与 `Stock` 工具数量（`JobManager.cpp:377-402`）；`Events` 依赖 `Camp::GetTier`、`NPC::Presets`（`Events.cpp:133-145`）；`Map` 依赖 `Construction`/`Faction` 缓存（`Tile.cpp:457-486`）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新物种：在 `creatures.dat` 增加 `npc_type`（字段受 `NPC::LoadPresets` 的 TCODParser 结构约束，`NPC.cpp:2625-2687`），可选 `AI/attack/resistances/stats/equipOneOf/tags/faction`；`Faction` 需在 `factions.dat` 有同名 `faction_type`（`Faction.cpp:107-119` 懒注册）；行为若要特化则改 `PlayerNPCReact/AnimalReact/GetSquadJob`（`NPC.cpp:1895-2190`）。
- 新建筑：`constructions.dat` 加 `construction_type`（解析器字段见 `Construction.cpp:707-755`；`tags`/`tier`/`tileReqs`/`materials`/`graphic` 等，`ConstructionListener` 483-705）；若为生产工坊则不需手写 C++，物品配方 `constructedin` 指向它即可由 `ResolveProducts` 自动绑定（`Construction.cpp:761-793`）；特殊行为（如 Door/Trap/SpawningPool/FarmPlot）需新增子类并在 `PlaceConstruction` 分派（`Game.cpp:177-194`）。
- 新物品：`items.dat` 加 `category_type` 与 `item_type`（`components/constructedin/multiplier/fitsin/containerSize/decay/fruits/attack/addStatusEffects`，解析见 `Item.cpp:469-522`），并 `ResolveContainers/UpdateEffectItems`（`Item.cpp:524-538, 661-679`）。
- 新事件：目前无数据化事件表，需改 `Events::Update/Spawn*`（`Events.cpp:55-414`）或建筑 `spawnsCreatures/spawnFrequency`（`Construction.cpp:922-941`）；若启用脚本可挂 `Event.cpp` 的 `on*` 回调（当前被注释）。
- 新状态效果：硬编码在 `StatusEffect.cpp:28-310`，需同步 `StatusEffectType` 枚举（`StatusEffect.hpp:48-75`）与 `StringToStatusEffectType/IsApplyableStatusEffect`（`StatusEffect.cpp:312-402`）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以采集为例：空闲玩家 NPC 在 `Think` 中 `PlayerNPCReact` 每轮先跑（`NPC.cpp:672`），无威胁则 `GetSquadJob` 返回 false → `JobManagerFinder` 调 `NPCWaiting(uid)` 并返回 false（`NPC.cpp:2016-2023`）→ 生成 `Idle` 作业（`NPC.cpp:1628-1649`）。每秒 `AssignJobs` 从 `availableList` 取作业与等待 NPC 匹配（`JobManager.cpp:376-518`）；`StartJob` 若需工具则前插 `FIND→MOVE→TAKE→WIELD→FORGET`（`NPC.cpp:1656-1673`）。之后每约 5 tick 的 `Think`：`ValidateCurrentJob` 预检（`NPC.cpp:3198-3247`）→ `FIND` 调 `FindItemByCategoryFromStockpiles` 并 `ReserveEntity`（978-991）→ `MOVE` 调 `findPath`（异步 `TCODPath`）并在每个 tick 的 `Move()` 推进（1675-1722）→ `TAKE` 调 `PickupItem`（811-826）→ 完成时 `TaskFinished(TASKSUCCESS)` 递增 `taskIndex`，全部完成 `job->Complete()`（208-244）；`REACT` 感知来自 `ScanSurroundings`（`LOS_DISTANCE=12` 射线阵，`NPC.cpp:2928-3012`）对 `nearNpcs/adjacentNpcs/nearConstructions/threatLocation/seenFire` 的更新；反应可 `TaskFinished(TASKFAIL*)` 打断并换 `Kill/Flee/Panic` 内部作业（`NPC.cpp:2025-2190`）。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`Game` 内 `std::map<int, shared_ptr<T>>` 按 uid 索引（`npcList/itemList/staticConstructionList/dynamicConstructionList/natureList`，`Game.hpp:113-144`），瓦片另持 `std::set<int> npcList/itemList`（`Tile.hpp:62-63`），`freeItems/flyingItems` 用 `std::set<shared_ptr<Item>>`（`Game.hpp:138-140`）。查找：`Game::GetNPC/GetItem/GetConstruction` 线性或 map 查找（`Game.cpp:783-789` 等），跨实体引用用 `weak_ptr`（`Job.hpp:51-68`、`NPC.hpp:185`）。销毁：`Game::RemoveNPC/RemoveItem/RemoveConstruction/RemoveNatureObject` 从注册表与瓦片移除（`Game.cpp:750-765, 852-867, 1792-1799`）；`NPC::Kill`（`NPC.cpp:1794-1831`）把库存物品归玩家阵营、清空任务；`NPCDestructor` 等锁 `pathMutex` 后清 `map->NPCList` 与小队（`NPC.cpp:158-170`）；`uid` 不回收（`Entity.cpp:36`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路：libtcod `TCODPath` + `ITCODPathCallback`（`Map` 继承，`Map.hpp:36`），代价 `Map::getWalkCost → CacheTile::GetMoveCost(npc)`（`Map.cpp:84-90`；`Tile.cpp:488-528`）：不可走 0、火 +500、桥忽略地形、水深 ≤20、建筑减速、门对无手 +50、陷阱对可见阵营 100/不可见 1、隧道者可穿建筑 50；`tFindPath` 在 ≤12 线程中 `path->compute`（A*）并扫描整条路径标危险（`NPC.cpp:1724-1746, 1872-1893`），`TCODPath` 复杂度由 libtcod 决定（通常 O(N log N)），本项目以全局 12 线程上限与 2 秒重寻路节流控制。缓存：`cachedTileMap` 脏集合同步（`Map.hpp:42-48`；`Map.cpp:778-799`）。空间查询：瓦片 `npcList/itemList` 直接 O(1) 查同格实体；`ScanSurroundings` O(LOS²) 射线扫描（`NPC.cpp:2954-3011`）；`FindClosestAdjacent` 9 邻域（`Game.cpp:2434-2451`）；`FindItemByCategoryFromStockpiles` 线性遍历所有堆积区（`Game.cpp:942-1000`）。

**(7) 世界如何生成、随机性/种子如何管理？**
见第 3.2 节：`GenerateMap(seed)` 用局部 `Random::Generator(seed)` 生成河道/山丘/侵蚀/沼泽（`Game.cpp:1555-1717`），`StartNewGame` 传 `time(nullptr)` 作种子（`GCamp.cpp:186`）；运行时全局 `Random::Init()` 以 `time(nullptr)` 播种（`Random.cpp:55-57, 267-271`），且 `Game::Init` 另调 `srand(time(0))`（`Game.cpp:695`）；`Tile::ResetType` 在生成过程中用全局 `Random` 随机颜色/图形（`Tile.cpp:70-151`），[归纳] 地图视觉细节依赖全局 RNG 的调用顺序。没有种子输入界面/可复现种子存储；`Generator::SetSeed(0)` 会复用全局 seed（`Random.cpp:151-157`）。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：文件头（魔术/版本/压缩标志，`Serialization.cpp:169-204`）+ `Entity::uids` + `Game`（季节、时间、统计、标记、相机、阵营、NPC/小队/建筑/物品/自然物/水/污/血/火/法术列表、年龄、Stats，`Game.cpp:2882-2921`）+ `JobManager`（各优先级队列/等待表/空闲 NPC/toolJobs/failList，`JobManager.cpp:555-589`）+ `Camp`（中心、领地、tier、水区、刷怪池、diseaseModifier，`Camp.cpp:245-289`）+ `StockManager`（数量/最低值/可生产/树/沼泽/在途作业，`StockManager.cpp:433-448`）+ `Map`（50 万 `Tile` 全字段、天气、高度图，`Map.cpp:801-853`）。一致性：读档后依次重连 `Container` 监听者（`Serialization.cpp:255-258`、`Container.cpp:170-180`）、`ProvideMap`（`Game.cpp:2859-2880`）、`Faction::InitAfterLoad/TranslateMembers`（`Game.cpp:2956-2984`）、`NPC::load` 末尾 `SetFaction`+`InitializeAIFunctions`（`NPC.cpp:3632-3633`）、`Map::load` 全图标脏（`Map.cpp:848-850`）。版本迁移：各类 `BOOST_CLASS_VERSION` + `load` 中按 version 分支（见第 9 章）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
作者自述渲染是最大热点：`//TODO: Optimize. This causes the biggest performance hit by far right now`（`TCODMapRenderer.cpp:60`），每帧在最小控制台逐格重绘（60-140），手段是 `halfRendering` 隔帧渲染（`GCamp.cpp:151-152, 168-172`）与可切换瓦片集/GLSL 渲染器（`Game.cpp:716-748`）。模拟侧的已知热点与手段：50 万格水用 1/50 抽样+末尾加速（`Game.cpp:1144-1178`）；自由物品入库随机 5 秒一次、大表抽 1/4（1217-1245）；自由物品/NPC/火的批量扫描用 `std::map/set` 线性遍历；作业匹配用 20×20 上限（`JobManager.cpp:392-402`）；寻路用 12 线程上限+2 秒重寻路（`NPC.cpp:1150, 1726-1746`）；流向场预计算替代在线随机选水格（`Map.cpp:643-647` 注释记录旧实现地图生成慢 1 分钟以上）。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- 直接改地形/环境：`Map` 的 `ChangeType/ResetType/SetLow/SetFire/CreateWater/CreateFilth/Burn`（`Map.hpp:91-178`）与 `Game::CreateFire/CreateWater/CreateFilth/CreateSpell/Damage`（`Game.cpp:889-913, 1939-2054, 2598-2619, 2634-2662`）；上帝工具只需在 `UI/DevConsole` 绑定按键并调用这些方法（[推断] 参考 `Game::Damage(Coordinate)` 已是一个测试用 GM 入口）。
- 新指令/新生产力：新增 `Job` 工厂函数（参照 `Game::Dig/FillDitch/FellTree/StartFire`，`Game.cpp:2408-2432, 2621-2679`、`StockManager.cpp:136-225`）→ 经 `JobManager::AddJob` 进入匹配；新资源只需扩展 `.dat` 与 `StockManager::Update` 的一个分支或依赖既有工坊配方（`StockManager.cpp:130-296`）。
- 新单位/生物：数据文件 + `NPCPreset.tags`（`localwildlife/migratory/immigrant/attacksrandomly` 被 `Events` 构造时分类，`Events.cpp:42-52`）即可被世界事件生成；若要新 AI 则加 `AI` 枚举值与 `InitializeAIFunctions` 分支（`NPC.cpp:2694-2702`）。
- 新势力/战争：`factions.dat` 的 goals/specifiers/friends/activeTime 组合即可（`Faction::FindJob`，`Faction.cpp:203-318`）； parch 级“神降”可生成 `CreateNPCs` 与 `Announce`。
- 侵入最小的“外部脚本”路径已被作者预留但断线：`Source/Scripting` 的 `API/Functions.cpp`、`Event.cpp` 与 `Mods.cpp:167-178`（需先恢复构建与 `Script::Init` 调用，`GCamp.cpp:78`）。
