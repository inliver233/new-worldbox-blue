# 09-goblin-camp 深度调研报告：Goblin Camp

> 说明：本报告只依据 `repos/09-goblin-camp` 源码与仓库文档；`路径:行号` 均相对于仓库根目录。`[自述]` 表示项目自身 README/文档的说法，`[推断]`/`[归纳]` 表示作者基于源码的推断或归纳。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：Goblin Camp / https://github.com/Andres6936/GoblinCamp / `repos/09-goblin-camp`
- commit：`20ab0f8af223a3e54a12964c15542ace65bfa1c7`（2026-08-09T19:25:30-05:00，提交信息 "Replace BOOST_FOREACH with range-based for loops"）。注意 `git rev-list --count HEAD` 为 1，即本仓库是**压缩为单个快照提交**的现代维护分支，无法从历史中还原演进过程。
- 规模：445 个文件（不含 `.git`），约 51MB（`du -sh`）；`Source/` 32,169 行、`Include/` 10,165 行，合计约 42,334 行 C++（226 个 `.cpp/.hpp`）；`Library/` 中 Python 约 431 行、核心数据 `.dat` 共 4,704 行（`Library/gcamp_core/`）；另有 vendored libtcod（`vendor/libtcod`，约 3 万行）与 `Test/Mock/FakeIt`。
- 语言/依赖：C++（顶层 `CMakeLists.txt` 用 `-std=c++11`，子工程 `Source/CMakeLists.txt:15` 设为 C++17），Boost（thread/system/filesystem/serialization/iostreams）、SDL、SDL_image、OpenGL、libtcod（vendored + CPM 引入 Doryen 分支）、zlib、PNG；`CMakeLists.txt:33` 还 `FIND_PACKAGE(PythonLibs 2.7)`，但脚本库未接入主程序（见第 7、12 章）。
- 许可证 / 维护状态：GPLv3（`Goblin Camp/COPYING.txt:1-2`）。`Readme.md:10-11` [自述] "The code have been abandoned some years ago"，但可凭 `BUILD.using_cmake.md` 在 Debian chroot 中构建；主菜单打印 "Goblin Camp V2021"（`Source/Util/GCamp.cpp:373`），游戏内 `Goblin Camp/Readme.txt` 记载最新功能版本为 0.21。原始版权行均为 "Copyright 2010-2011 Ilkka Halila"，现代分支由 Andres6936 迁移构建系统并清理代码。判定：**原始项目已停滞，本仓库为“可构建的现代化快照”，仍保留大量未完成/被注释的功能**。
- 一句话定位：受 Dwarf Fortress、Dungeon Keeper、Anno 1404 启发的 roguelike 殖民地建造游戏，核心是“宏观管理经济与军事”（`Readme.md:2-4`），libtcod 字符/瓦片渲染的经典 C++ 样本。

## 1. 项目定位与架构总览

### 1.1 目标与设计取向

游戏让玩家间接管理一群地精（goblin，menial 杂工）与兽人（orc，expert 专家/战士）：不直接指挥单体，而是划设计区（砍树、采集、挖掘、水区）、建建筑（`Library/gcamp_core/constructions.dat`）、堆放区（Pile/Stockpile）和农场，由 `StockManager` 依据库存“最低保有量”自动派生生产/采集任务，由 `JobManager` 把任务匹配给空闲 NPC；军事上玩家创建 `Squad`，为小队指定 Guard/Patrol/Follow 命令与武器/护甲类别，小队成员在 `GetSquadJob` 中优先执行小队命令。整个经济—任务—人力链条是这个仓库最有借鉴价值的部分。

### 1.2 顶层目录职责

| 目录 | 职责 | 代表文件 |
|---|---|---|
| `Source/Util`, `Include/Goblin/Util` | 游戏单例、主循环入口、统计 | `GCamp.cpp`（`GCMain`/`MainLoop`/`StartNewGame`）、`Game.cpp`（3004 行，上帝类）、`Statistics.cpp` |
| `Source/Eden` | 地图、自然物、渲染抽象 | `Map.cpp`（500×500 瓦片、缓存、水流方向、腐败）、`NatureObject.cpp`、`MapRenderer.hpp` |
| `Source/Entity` | 实体层：NPC、Item、Container、Tile、Entity 基类 | `NPC.cpp`（约 3,650 行，Think 主状态机）、`Item.cpp`、`Tile.cpp` |
| `Source/Task` | 任务/作业调度 | `Job.cpp`、`JobManager.cpp`（Hungarian 指派）、`Task.cpp`、`KuhnMunkres.cpp` |
| `Source/Mechanism` | 玩法机制：建筑、库存、阵营、事件、火、水、天气、农田、刷怪池、小队 | `Construction.cpp`、`StockManager.cpp`、`Stockpile.cpp`、`Faction.cpp`、`Events.cpp`、`Water.cpp`、`Fire.cpp`、`Weather.cpp`、`Squad.cpp` |
| `Source/Config` | 配置、存档序列化、Mod、路径、瓦片集元数据 | `Serialization.cpp`（存档文件头+zlib）、`Mods.cpp`、`Data.cpp`、`Config.cpp` |
| `Source/Graphics` | libtcod 控制台渲染、瓦片集渲染（OGL/SDL）、UI 绘制 | `TCODMapRenderer.cpp`、`Tile/TileSetRenderer.cpp`、`Tile/OGL/OGLTilesetRenderer.cpp`、`UI.cpp` |
| `Source/User` | 手写 UI 控件与对话框 | `Interface/SquadsDialog.cpp`、`StockManagerDialog.cpp`、`SideBar.cpp`、`DevConsole.cpp` |
| `Source/Scripting` | Boost.Python 绑定（**当前未编译进主程序**） | `Engine.cpp`、`Event.cpp`、`API/*.cpp` |
| `Library/gcamp_core/*.dat` | 数据驱动定义：物品/配方、建筑、生物、阵营、法术、植物 | `items.dat` 2,158 行、`creatures.dat` 1,319 行、`constructions.dat` 713 行 |
| `Library/gcamp/*.py` | Python 配置/事件/UI 包装（脚本引擎停用后基本成为遗留） | `config.py`、`events.py`、`gcamp_core/tutorial.py` |

### 1.3 入口与一次典型控制流

入口 `GCMain`（`Source/Util/GCamp.cpp:69-142`）：`Paths::Init` → `Random::Init` → `Config::Init` → `TCOD_sys_startup` → `Data::LoadConfig/LoadFont` → `Game::Inst()` → `Game::LoadingScreen(&Mods::Load)` 加载全部 `.dat` → `MainMenu()`（第 119 行）。开始新游戏调用 `StartNewGame`（`GCamp.cpp:182`）生成地图并在 `ConfirmStartNewGame` 末尾进入 `MainLoop`（`GCamp.cpp:144-180`），每一帧循环执行 `game->Update()`（固定 25Hz）、`Announce::Update()`、可选 `game->Draw()` + `FlipBuffer()`，并以 `TCODSystem::sleepMilli` 对齐到 `1000/UPDATES_PER_SECOND`（第 154、174-176 行）。

依赖方向大致是：`Util(GCamp/Game)` 依赖所有子系统；`Task` 依赖 `Entity`/`Mechanism`（`Job.hpp:27` 直接 include `Construction.hpp`）；`Mechanism` 与 `Entity` 互相引用（`NPC.cpp` 直接调用 `JobManager`、`StockManager`、`Map`）；`Graphics``User` 依赖 `Util/Game` 与 `Mechanism`。这并非严格分层，而是“单例+全局`shared_ptr`注册表”的典型旧式 OOP 架构，`Game` 持有几乎所有实体容器（`Include/Goblin/Util/Game.hpp:113-161`）。

## 2. 核心模拟循环与时间调度

### 2.1 帧率、时间尺度与主循环

- 常量 `#define UPDATES_PER_SECOND 25`（`Include/Goblin/Util/GCamp.hpp:18`），`#define MONTH_LENGTH (UPDATES_PER_SECOND * 60 * 4)`（`Include/Goblin/Util/Game.hpp:43`）即**1 游戏月 = 6,000 tick ≈ 4 分钟**；一年 12 季（`Game.hpp:47-61`，`EarlySpring…LateWinter`），故一年约 48 分钟。`Game::time` 按 tick 累加，`Game::age` 为年数（`Game.hpp:91-92`；`Game.cpp:1082-1102`）。
- 主循环为**固定步长 25Hz**，无变步长、无倍速/加速，只有暂停（`Game::paused`）；`Config` 的 `halfRendering` 打开时每两 tick 才绘制一次（`GCamp.cpp:151-152, 168-172`）。逻辑与渲染共用主线程。
- `Game::Update()`（`Source/Util/Game.cpp:1079-1347`）的固定顺序：
  1. `++time`，若 `time >= MONTH_LENGTH` 进入“月度结算块”（1082-1142）：`Stats::AddPoints(10U)`、`safeMonths` 递减、所有静态/动态建筑 `SpawnRepairJob()`、季节推进、EarlySpring 时 `++age` 且自动存档（`autosave1/autosave2` 交替，1103-1110）、按季节调用 `SpawnTillageJobs()`（春夏）、`DecayItems()`（夏秋冬）、`DeTillFarmPlots()`（EarlyWinter）。注意 `EarlySpring` 分支没有 `break`，会继续落入 `Spring/LateSpring` 的耕种任务生成（1111-1113），[推断] 这是有意的 fall-through（春初也要播种），但写法脆弱。
  2. 水节点更新：每 tick 以 `Random::Generate(49)==0` 抽样更新约 1/50 的水节点，再额外更新 `waterList` 末尾 10 个（新生成的水流动更快，如护城河），注释解释了这是为了降低 CPU 且 25Hz 下每个节点平均约 2 秒更新一次（1144-1178）。
  3. 所有 NPC：`npc->Update()`（需求/状态/速度/燃烧等）+ 若未死 `npc->Think()`（AI/任务推进）（1181-1186）；随后 `JobManager::Inst()->AssignJobs()` 每个 tick 执行一次（1187），再移除死亡/逃跑 NPC（1189-1192）。
  4. 动态建筑 `Update()`（农田、刷怪池等，1194-1197）；飞行物品落定与速度更新（1199-1215）。
  5. 自由物品自动入库扫描：随机约每 5 秒一次或 `RefreshStockpiles()` 立即触发；`freeItems.size()<100` 全扫，否则只随机抽 `max(100, size/4)` 个（1217-1245）。
  6. 每 25 tick（每秒）才执行的“慢系统”：小队 `UpdateMembers()`（1248-1255）、`StockManager::Update()`（1257）、`JobManager::Update()`（1259）、进度等级检查与 `Camp::Inst()->Update()`（1265-1281）。
  7. 每 tick：`events->Update(safeMonths > 0)`（1261）、`Map::Inst()->Update()`（1263，其内部 `Naturify` 又以 1/25 概率抽样一块地，`Source/Eden/Map.cpp:748-754`）。
  8. 延迟回调队列 `delays`（`Game.hpp:108`，`AddDelay` 在 `Game.cpp:2621-2624`）逐个减 1，到 0 执行并擦除（1283-1299）；用于 `pauseOnDanger` 时延迟 25 tick 暂停（`Events.cpp:163-164`）等。
  9. 若 `statistics.GetPopulation()==0` 且未 gameOver，则弹“是否继续旁观”（1301-1308）；最后更新火节点（每 tick 50% 概率 `fire->Update()`，1310-1328）、法术（1330-1341）与所有阵营 `Faction::Update()`（1343-1346）。

### 2.2 分频策略与事件/协程

没有事件队列、协程或后台模拟线程（除寻路线程，见第 4 章）。调度靠三种手法组合：
- **模运算分频**：`time % (UPDATES_PER_SECOND * 1) == 0`（`Game.cpp:1248, 1257, 1259, 1265`）。
- **概率抽签**：`Random::Generate(UPDATES_PER_SECOND * 60 * 15 - 1) == 0` 触发敌袭（`Events.cpp:58-59`）等；[归纳] 这种写法把“期望间隔”直接编码进抽签范围，简单但使事件时间呈几何分布而非确定周期。
- **延迟回调列表**：`std::list<std::pair<int, std::function<void()>>> delays`，仅被 `AddDelay` 线性驱动。

NPC 的思考另有节流：`thinkSpeed = UPDATES_PER_SECOND / 5`（`NPC.cpp:109`），`Think()` 中 `timeCount += thinkSpeed`，`while (timeCount > UPDATES_PER_SECOND)` 内执行一次完整决策并把 `timeCount -= UPDATES_PER_SECOND`（`NPC.cpp:663-701`），即约 5Hz；移动则在每 tick 的 `Move()` 中用 `nextMove += effectiveStats[MOVESPEED]`、`while(nextMove > 100)` 消耗（`NPC.cpp:1675-1682`），速度还受地形/负重/奔跑惩罚影响。

## 3. 世界生成与环境模拟

### 3.1 地图表示与“Z 层”

- 地图是**固定 500×500 的单层 2D 网格**：`static const int HARDCODED_WIDTH = 500; HARDCODED_HEIGHT = 500;`（`Source/Eden/Map.cpp:35-36`），存储为 `boost::multi_array<Tile, 2> tileMap` 与 `boost::multi_array<CacheTile, 2> cachedTileMap`（`Include/Goblin/Eden/Map.hpp:41-42`），并有 `TCODHeightMap* heightMap`（`Map.hpp:66`）。
- **没有真正的 Z 层/多高度层**。所有地形只有 `TileType` 8 种（`TILENONE/GRASS/DITCH/RIVERBED/BOG/ROCK/MUD/SNOW`，`Include/Goblin/Entity/Tile.hpp:30-41`）与 `low`（低洼）/`blocksWater` 位；垂直信息只用于**渲染与弹道**：`Entity::GetHeight()` 在飞行/高地时返回 `ENTITYHEIGHT+2`（`NPC.cpp:3249-3253`），弹道 `FlightPath` 记录高度。这是与 Dwarf Fortress 的关键差别：Goblin Camp 是“高度图生成 + 2D 平面”而非多层 Z 轴世界。
- `Tile` 是重 AoS 结构（`Tile.hpp:43-71`）：类型、可见、可走、可建、移动代价、建筑 ID、水位节点、图形/颜色、自然物 ID、`std::set<int> npcList`、`std::set<int> itemList`、污物/血/火 `shared_ptr`、`marked`、`walkedOver`、`corruption`、`territory`、`burnt`、`flow`。[推断] 50 万格每格两个 `std::set` 加多个 `shared_ptr` 是相当可观的内存开销，也是后续迁移时应改掉的设计（见第 12 章）。
- 寻路用快照 `CacheTile`（`Tile.hpp:153-171`）：把 walkable、moveCost、construction/door/trap/bridge、moveSpeedModifier、waterDepth、npcCount、fire 打包，变更瓦片通过 `changedTiles` 脏集合在 `Map::Update()` 末尾 `UpdateCache()` 批量同步（`Map.cpp:778-784`），并用 `shared_mutex cacheMutex` 与寻路线程共享只读缓存（`Map.cpp:206`；`NPC.cpp:1874`）。

### 3.2 生成管线

`Game::GenerateMap(seed)`（`Source/Util/Game.cpp:1555-1718`）：
1. 用局部 `Random::Generator random(seed)`（boost::rand48 封装，`Include/Goblin/Math/Random.hpp:22-50`），先随机选河流起止边，四点控制点要求起终点距离 ≥100，再 `heightMap->digBezier(px, py, width, -depth, width, -depth)` 下挖河道（1592-1594）；`riverDepth`/`riverWidth` 来自配置，默认 5 与 30（`Source/Config/Config.cpp:86-87`）。
2. 山丘：数量 `Width()/66`（500 宽约 7 个），采样点需四向 70 格内距河 >35，在候选点附近 3 个圆心 `addHill(x,y,height=15..35,radius=1..3)`（1596-1628）。
3. 侵蚀：`heightMap->rainErosion(Width*Height*5, 0.005f, 0.30f, tcodRandom)`（1630-1633），再做一次 3-tap 水平核平滑（1635-1639）。
4. 高度→瓦片（1642-1675）：`height < waterlevel(-0.8)` 判为水域，若水平或垂直 ±3 格内存在高于水位的格则定为 `TILEDITCH`（河岸/沟），否则 `TILERIVERBED`，并以 `RIVERDEPTH` 创建 `WaterNode`；`height < 4.5` 为草地，其余为岩石。
5. 沼泽：随机半径约 25 的噪声边缘区域置 `TILEBOG`（1677-1706）。
6. 逐格 `map->Naturify(Coordinate)` 按高度生成自然物（1708-1712）；随后 `RandomizeWind()`、`CalculateFlow(px,py)`（沿河用优先队列 BFS 生成流向场，`Map.cpp:510-726`）、`UpdateCache()`（1714-1717）。

`StartNewGame`（`Source/Util/GCamp.cpp:182-283`）在此之上做“开局落点选择”：20 个候选点里用 `TCODLine` 四向射线找距河/山最远且为草地的中心，清掉 40×40 内 50% 自然物，生成 15 地精+6 兽人、种子与面包、两具带工具与血的尸体，设置 40×40 领地与季节天气（241-282）。

### 3.3 环境模拟：水、火、天气、腐败

- **水**（`Source/Mechanism/Water.cpp:70-200`）：`WaterNode` 记录 `depth/filth/timeFromRiverBed/inert`；`Update()` 若在 `TILERIVERBED` 则保持 `RIVERDEPTH` 并给 `timeFromRiverBed=1000` 用于上游回灌；`depth>1` 时计算 8 邻域（同高度或低洼、或不挡水；若邻格为低洼则只流向低洼）的平均深度并统一回写（扩散）；概率 1/100 蒸发；污物与物品按 `Map::GetFlow` 流向迁移并可在边界流出地图（`Stats::FilthFlowsOffEdge`）。配合 `Game::Update` 的抽样更新，是“低频随机局部更新”的元胞近似。
- **火**（`Source/Mechanism/Fire.cpp:85-200`）：`temperature` 上限 800；遇无桥水体则浇灭并生成 steam；否则每 tick 10% 概率降温并 `Map::Burn`；`inverseSparkChance = 150 - max(0,(temperature-50)/8)`，按风向飞溅 `spark` 法术（距离 1/2/3 格随机），1/60 生成烟；可点燃 NPC（`BURNING`）、易燃物品（变灰烬并给火加 250 温）、建筑（易燃则受损、`temperature<15` 时 +5），并能穿过堆放区点燃其中物品。火焰传播借 `Spell::CalculateFlightPath` 抛物线飞行，是较有特色的做法。
- **天气与季节**（`Source/Mechanism/Weather.cpp:35-170`）：主导风向 + 当前风向，`ShiftWind` 只在主导方向 ±2 内游走；每月概率换天气，雨天随机落一格水；`SeasonChange` 在晚冬/晚秋触发草地↔雪地转换，用 `tileChangeRate`（每 200 tick 概率 +1，上限 300）逐批随机换格，`changeAll` 时按行扫描（每 tick 若干行）避免一次性全图卡顿；水面沿岸低温生成 `Ice` 自然物。
- **腐败/自然恢复**（`Source/Eden/Map.cpp:342-387`、`Source/Entity/Tile.cpp:321-359`）：`Map::Corrupt` 从刷怪池向外随机扩散累积 `corruption`（上限 300），≥100 时把普通树替换为 Withering tree；`Naturify` 每 tick 1/25 抽一格，`walkedOver` 递减、`burnt` 恢复，空地按邻域自然物数量（腐败度<100 时阈值 6，否则 1）补种植物；`Tile::WalkOver` 累积踩踏计数使草变泥（>300 且 1% 概率）。

## 4. 实体、AI 与任务系统

### 4.1 实体模型

- 继承体系：`Entity`（`Include/Goblin/Entity/Entity.hpp:39-96`）→ `NPC` / `Item`→`Container` / `Construction`→`Stockpile`→`FarmPlot`（及 `Door/SpawningPool/Trap`）/ `NatureObject` / `Spell`。`Entity` 提供 `uid`、`pos`、`faction`、`reserved`、`zone`、速度/飞行路径、bulk、strobe。`uid` 为全局单调递增 `Entity::uids`，源码明确标注 `//FIXME: Entity should keep track of freed uids`（`Source/Entity/Entity.cpp:36`），[推断] 长时间运行会缓慢溢出并让“身份稳定”依赖全局静态而非存档可控字段。
- 注册表：`Game` 中用 `std::map<int, std::shared_ptr<T>>` 按 uid 存 `npcList/itemList/staticConstructionList/dynamicConstructionList/natureList`，另有 `freeItems/flyingItems/stoppedItems` 集合与 `waterList/fireList/filthList/bloodList` 的 `weak_ptr` 列表（`Game.hpp:113-161`）；`squadList` 以名字为键（`std::map<std::string, shared_ptr<Squad>>`）。句柄即 uid（`Game::GetNPC(int)`、`GetItem(int)`、`GetConstruction(int)`），跨对象引用大量用 `weak_ptr` 以避免环引用。
- `NPC` 字段（`Include/Goblin/Entity/NPC.hpp:104-229`）包括：类型、`std::deque<shared_ptr<Job>> jobs`（**可嵌套/可插队**，见 4.3）、`taskIndex/orderIndex`、寻路 `TCODPath* path`（受 `pathMutex` 保护）、`pathIndex/nopath/findPathWorking/pathIsDangerous`、`thirst/hunger/weariness`、`thinkSpeed`、状态效果链表、主手/副手/护甲/箭袋、`inventory`（一个容量 30 的内部 `Container`）、周围 NPC/建筑缓存、`FindJob`/`React` 两个 `std::function` 策略钩子、`baseStats/effectiveStats`、`aggressive/coward/aggressor/squad`、`traits`。这是一个“厚实体”设计，没有组件化。

### 4.2 需求、目标与行为选择

- 预设来自 `creatures.dat`，`NPCPreset`（`NPC.hpp:77-102`）含属性、抗性、攻击列表、`ai` 字符串、`tags`、`tier`、`deathItem`、`possibleEquipment`、`faction`。`AI` 可选值硬编码为 `PlayerNPC / PeacefulAnimal / HungryAnimal / HostileAnimal`（`Source/Entity/NPC.cpp:2643`）。
- `InitializeAIFunctions()`（`NPC.cpp:2694-2702`）把 `FindJob`/`React` 绑定为：非 PlayerNPC 用 `Faction::FindJob` + `NPC::AnimalReact`；`PlayerNPC` 用 `NPC::JobManagerFinder` + `NPC::PlayerNPCReact`。这是策略注入的最小实现。
- 决策频率约 5Hz；每 tick 的 `Update()` 处理饥饿/口渴/疲劳（阈值 `THIRST_THRESHOLD=25*60*10`、`HUNGER_THRESHOLD=MONTH_LENGTH*6`、`WEARY_THRESHOLD=25*60*12`，`NPC.hpp:41-45`；`NPC.cpp:435-459`）、踩水/游泳、冰面滑倒、攻击冷却、每月产污物、负重/地形减速、着火逃向水中（`NPC.cpp:408-526`）。
- `Think()`（`NPC.cpp:655-1654`，约 1,000 行）是任务执行状态机：每次思考先按 `React` 策略做反应（可能清空/替换 jobs），然后若 `jobs` 为空则 `GetSquadJob` → `FindJob` → 都不行则生成内部 `Idle` 作业（玩家阵营 7/8 概率 `MOVENEAR` 营地中心、否则随机点，再 `WAIT`，`NPC.cpp:1628-1649`）。`PlayerNPCReact`（`NPC.cpp:2025-2113`）处理：提桶靠近火时直接倒水、胆小者见敌/火恐慌逃跑、攻击者生成 `Kill` 内部作业、非 BRAVE 见火恐慌。`AnimalReact`（`NPC.cpp:2115-2190`）按阵营 goal 拆建筑或杀敌、`angers` 标签被攻击后狂暴、见火恐慌。

### 4.3 任务系统：Job / Task / JobManager

- **两级结构**：`Job` 是一串顺序执行的 `Task`（`std::vector<Task> tasks`，`Include/Goblin/Task/Job.hpp:75`）；`Task` 只有 `target/entity/action/item/flags` 五个字段（`Task.hpp:27-31`）。`Action` 枚举 35 种动作（`Action.hpp:6-43`）：`MOVE/MOVENEAR/MOVEADJACENT/TAKE/PUTIN/USE/BUILD/FELL/HARVEST/DIG/FILLDITCH/WIELD/WEAR/QUIVER/KILL/SLEEP/EAT/DRINK/FIND/FORGET/POUR/FILL/STARTFIRE/REPAIR` 等。
- `Job` 还带：优先级 `VERYHIGH/HIGH/MED/LOW`（`JobPriority.hpp:6-13`）、完成态、`preReqs` 前置作业（`weak_ptr<Job>`）、`parent` 父作业、`npcUid`、`menial`（杂工/专家分流）、`attempts/attemptMax`、`reservedEntities`、`reservedSpot`（堆放区位置）、`connectedEntity`、`reservedContainer/reservedSpace`、`tool`（需要工具类别）、`markedGround`、`obeyTerritory`、`fireAllowed`、`internal`（内部作业不返回 JobManager）。这些字段构成了**显式的资源预留协议**，是避免多 NPC 抢同一物品/同一格的关键。
- `JobManager`（`Include/Goblin/Task/JobManager.hpp:29-34`）：`availableList[PRIORITY_COUNT]` 分优先级队列、`waitingList`（前置未完成或被打断的作业）、`menialNPCsWaiting`/`expertNPCsWaiting` 两类空闲 NPC、`toolJobs`（按物品类别统计已派出的需要工具的任务，防止超出库存工具数）、`failList`。`Update()`（`Source/Task/JobManager.cpp:172-249`）每秒：把前置完成的等待作业“解冻”重新 `AddJob`，清理可移除项，从 available 移除已完成作业，清理失效的 toolJobs 弱引用，并统一 `Fail()` 失败队列。
- **指派算法**（`JobManager::AssignJobs`，`JobManager.cpp:376-518`，每 tick 执行）：从最高优先级开始，为所有 `Assigned()==-1` 且非可移除的作业构建 `menialJobsToAssign` / `expertJobsToAssign`，**每次最多 20 个**（源码注释：矩阵过大导致显著变慢，第 392-394 行）；矩阵为方阵 `max(作业数, 等待NPC数)`，代价：
  - 有效配对：`10000 - Distance(job->tasks[0].target, npc->Position())`（第 429-430 行），即越近分越高；
  - 若作业需要工具而 NPC 主手不匹配该类别，再 `-2000`（第 432-439 行）；
  - 空行/空列填 `1`；作业目标为 `(0,0)` 或空任务也填 `1`。
  然后用匈牙利算法 `FindBestMatching`（`Source/Task/KuhnMunkres.cpp:19-147`，最大化匹配，内含 lx/ly/slack 的 O(n³) 实现）求解，对配对成功的 NPC 执行 `job->Assign(uid)`、从等待列表删除、记录 toolJobs，并 `npc->StartJob(job)`（第 477-513 行）。
- `StartJob`（`NPC.cpp:1656-1673`）：若作业需要工具且未持有，会在任务序列**头部插入** 5 个任务：`FIND(工具类别) → MOVE → TAKE → WIELD → FORGET`（倒序 insert），并记录 `addedTasksToCurrentJob=5`，失败时把这 5 个临时任务剥掉再还给 JobManager（`TaskFinished`，`NPC.cpp:228-236`）。这是“宏任务按需展开为微观步骤”的简单例子。
- 执行与失败：`Think()` 中对每种 `Action` 有 case 分支（MOVE/MOVENEAR/MOVEADJACENT/WAIT/TAKE/PUTIN/USE/FELL/HARVEST/DIG/…）；`TaskFinished(result, msg)`（`NPC.cpp:208-266`）在成功时推进 `taskIndex`，全部完成则 `job->Complete()` 并 `pop_front`；失败时回退本次插入的临时任务、调用 `JobManager::CancelJob` 把作业放回 `waitingList`、丢下携带物。每次新作业开始时 `ValidateCurrentJob()`（`NPC.cpp:3198-3247`）预检目标/标记/季节（如冬季不能挖掘），提前判死。
- **作业生成端（生产链）**：建筑 `Construction` 有 `jobList`（`std::deque<ItemType>`，待生产物品队列）与 `producer/products`；`AddJob` 入队并只在队列原为空时 `SpawnProductionJob()`（`Source/Mechanism/Construction.cpp:284-294`）。`SpawnProductionJob`（`Construction.cpp:795-866`）：
  1. 查 `Item::Components(jobList.front())`，对每个原料用 `Game::FindItemByCategoryFromStockpiles(component, Center(), APPLYMINIMUMS)` 找库存并临时 `Reserve(true)`；任何一个找不到就取消该生产项（`jobList.pop_front()`）并解预留返回 false；
  2. 为每个原料创建 `Pickup <cat> for <building>` 作业（`FIND → MOVE → TAKE → MOVE(容器) → PUTIN(容器)`），把它挂到生产作业的 `PreReqs()`，并设 `Pickup->Parent(productionJob)`；
  3. 生产作业本身：`MOVE(生产位)` `USE(生产位, 建筑)`，`ReserveEntity(建筑)`，以 `MED` 优先级、非 menial 入队。
  前置作业完成后 `JobManager::Update` 把所有 `parent` 已无锁/前置完成者解冻（`JobManager.cpp:187-210`）；`USE` 在 `NPC::Think` 中调用 `Construction::Use()` 推进 `progress` 并在完成时消耗原料容器物品、产出成品（[归纳] 由 `Construction::Use` 与 `Container` 监听驱动）。
- **自动经济闭环**：`StockManager::Update()`（`Source/Mechanism/StockManager.cpp:130-322`，每秒调用）遍历所有物品类型，`difference = minimums[type] - typeQuantities[type]`；对可生产类型且 `minimum>0 && difference>0`：
  - 树产物品：`difference /= multiplier`，扣除在途 `treeFellingJobs`，从 `designatedTrees` 生成 `Fell tree` 作业（需 Axe 工具、`Attempts(50)`、无视领地）；
  - 土产（Bog iron）：按 `designatedBog.size()/100` 限制在途数，生成 `Gather bog iron` 作业；
  - 水：生成 `Fill barrel` 作业（FIND Barrel → MOVE → TAKE → FORGET → MOVEADJACENT 水 → FILL → STOCKPILEITEM）；
  - 工坊品：查 `workshops.equal_range(producers[type])`，按 `min(max(1, difference/workshopCount), 10)` 给每个工坊补 `AddJob(type)`，且每次有 8/10 概率递减 difference（“orcyness”不精确性）；
  - 剩余：若物品是可倾倒的无机物且超量（`difference < -(minimum<=0?100:minimum)*2`），以 1/60 概率生成 `Dump <item>` 作业丢进刷怪池（第 297-313 行）。
  这把“玩家设最低库存”变成自动派单的宏观计划器，是仓库最值得迁移的经济机制之一。
- **入库**：`Game::StockpileItem`（`Game.cpp:1349-1462`）遍历所有 `stockpile` 建筑：要求 `Allowed(categories)` 且 `!Full(type)`；空容器按 `GetDemand(category)` 优先、普通物品按距离最近；优先级规则：食物恒 `HIGH`；否则 `stockDeficit = TypeQuantity(type)/Minimum(type)`，`>=1 → LOW`、`>0.25 → MED`、否则 `HIGH`（1413-1418）。随后预留目标容器空间与堆放格，生成 `MOVE(item)→TAKE→MOVE(target)→PUTIN` 四步作业。
- **寻路与空间**：`NPC::findPath`（`NPC.cpp:1726-1746`）每次新建 `TCODPath`；若全局 `pathingThreadCount < 12` 则 `boost::thread` 启动 `tFindPath` 异步计算，否则当前线程同步算；`tFindPath`（`NPC.cpp:1872-1893`）持 `pathMutex` 与 `Map::cacheMutex` 读锁调用 `TCODPath::compute`，并扫描整条路径标记 `pathIsDangerous`。`Map::getWalkCost` 对飞行者返回 1，否则用 `CacheTile::GetMoveCost(npc)`（`Map.cpp:84-90`），包含建筑/门/陷阱/桥/水深/NPC 计数/火/减速属性。移动中若下一格被别的 NPC 占据，调用 `Map::FindEquivalentMoveTarget` 在三点包围盒内找同时邻接 current/move/next 的空格绕行（`Map.cpp:417-439`）。

### 4.4 军事调度：Squad 与阵营

- `Squad`（`Include/Goblin/Mechanism/Squad.hpp:31-101`）：`name/memberReq`（目标人数）、`members`（NPC uid 列表）、`generalOrder`（仅用于 UI 高亮）、**并行数组** `orders`（`std::vector<Order>`，`NOORDER/GUARD/PATROL/FOLLOW`）、`targetCoordinates`、`targetEntities`、`priority`、`weapon`/`armor`（物品类别）。“命令队列”由玩家追加若干订单，每个成员用 `orderIndex` 轮转读取：`Squad::GetOrder(int&)` 先 `++orderIndex`，越界回 0，返回 `orders[orderIndex]`（`Source/Mechanism/Squad.cpp:70-75`）。
- 招募：`Squad::UpdateMembers`（`Squad.cpp:47-68`）每秒在人数不足时调用 `Game::FindMilitaryRecruit`（`Source/Util/Game.cpp:2185-2203`）——遍历所有玩家阵营兽人，挑**未入队且当前生命最高者**；人数超出则把队尾成员移出。
- 命令执行：`NPC::GetSquadJob`（`Source/Entity/NPC.cpp:1895-2014`）在 `Think` 中先于普通找工作执行，且只看 `switch (squad->GetOrder(npc->orderIndex))`：
  1. 先自动装备：无主手且小队设置了武器类别 → 从库存找该类物品生成 `FIND→MOVE→TAKE→WIELD`；远程武器无箭袋则找 Quiver；箭袋空则找弹药并生成 20 次 `FIND/TAKE/QUIVER`；无甲且设置护甲则 `FindNewArmor()`（1904-1968）。
  2. `GUARD`：若目标坐标有效，远程武器则 `Map::FindRangedAdvantage` 找 ±5 格内带 `RANGEDADVANTAGE` 标签（如城垛）的空格 → `MOVE → WAIT(75)`；否则 `MOVENEAR(target) → WAIT(25)`；距目标 <10 时停止奔跑（1972-1999）。
  3. `FOLLOW`：`MOVENEAR(targetEntity.position, targetEntity)`（2001-2007）。
  4. `PATROL` 没有 case，落入 `default: break`，返回 false。由于小队成员 `MemberOf()` 非空，`JobManagerFinder` 不会把它加入等待队列（`NPC.cpp:2016-2023`），于是会退化为 `Idle` 作业。[推断] 当前版本 PATROL 命令实际上不生效，是半成品（UI 中却有 Patrol 按钮，`Source/User/Interface/SquadsDialog.cpp:71`）。
- 敌对阵营的“小队”仅由阵营级 `Faction::FindJob` 实现：`factions.dat` 定义 goals 列表（`destroy/kill/steal/patrol/idle`）、goalSpecifiers（偷窃物品类别或建筑 ID）、`activeTime`（以月计，超时后 `FLEEMAP` 撤退）、`friends`、`aggressive`、`coward`；`Faction::FindJob`（`Source/Mechanism/Faction.cpp:203-318`）按 `goals[currentGoal]` 生成 `Destroy building`（沿射线找非永久、非墙/工坊或墙的建筑）、`Attack settlement`（`GETANGRY → MOVENEAR(营地中心)`）、`Steal <cat>`（从库存找物品 → TAKE → FLEEMAP，找不到就 `++currentGoal`）、`Patrol`（友方在营地附近随机点，敌方在领地外随机点 → MOVENEAR → WAIT 5–20 秒）。`Game::hostileSquadList` 在头文件与存读档中出现，但全仓库无任何写入/读取使用（`Game.hpp:157`；`Game.cpp:2906, 2987`），为死字段。
- 战斗：`Attack` 为骰子表达式（`TCOD_dice_t`，如 `1d10+5`）与冷却，`NPC::Update` 每 tick 推进冷却；`Attack::StringToDamageType` 支持 slashing/piercing/blunt/magic/fire/cold/poison/wielded/ranged（`Source/Mechanism/Attack.cpp:76-100`）；伤害、状态效果（`StatusEffect` 表，含传染概率 `contagionChance`，`Include/Goblin/Mechanism/StatusEffect.hpp:48-102`）在 `NPC::Damage/Hit` 结算。

## 5. 宏观系统

- **经济/库存**：核心是 `StockManager` 的 `minimums`（玩家在库存界面设定每种物品最低保有量）+ `producables`（初始化时由所有建筑 `products` 与树的 `components` 反推，`StockManager.cpp:62-128`）、`producers`（物品→建筑类型）、`workshops`（建筑类型→实例）、`fromTrees/fromEarth`、`dumpables`（非有机且非种子）。`UpdateQuantity` 在物品创建/销毁时增量维护 `typeQuantities/categoryQuantities`（`StockManager.cpp:323-351`），首次出现某类型时置 0 并触发 `Game::UpdateFarmPlotSeedAllowances`（解锁农场可种种子）。**没有货币、价格、市场或贸易**；[归纳] “宏观经济”体现为库存阈值驱动的自底向上计划生产。
- **生产链**：物品配方是数据驱动：`item_type` 的 `components=[...]` + `constructedin="工坊名"` + `multiplier`（批量产出系数，既是 `minimum` 折算任务数的除数）；加载后 `Construction::ResolveProducts()` 把 `constructedInRaw` 反查建筑并设置 `producer=true` 与 `tags[WORKSHOP]=true`，同时在 `ConstructionPreset.products` 里登记（`Construction.cpp:761-793`）。示例：Wood plank ← Log @ Saw pit；Crate ← 3×Plank @ Carpenter；Berry wine ← 5×Berry+Water @ Winery；Chillwine ← 8×Wine+8×Water+8×Leaf @ Winery（`Library/gcamp_core/items.dat:457-554`）。物品类别是有 `parent` 的树（`items.dat:1-160` 的 `category_type`），子类继承父类（如 Log→Wood），`StockpileItem` 用 `specificCategories` 和 `categories` 判断存放。
- **人口与成长**：`Statistics`（`Include/Goblin/Util/Statistics.hpp:13-138`）统计 orcs/goblins 人数、`itemsBuilt`、`constructionsBuilt`、burned；`GetScore() = itemsBuilt + 10*constructionsBuilt`（`Statistics.cpp:147-150`）；`GetProgressionLevel()` 从高到低检查 6 档阈值（如 `workshops>1 && itemsBuilt>20 && population>=20 → 1`，`Statistics.cpp:172-215`），对应地名从 Clearing 升到 Citadel（`Source/User/Interface/Announce.cpp:214-249`）。`Camp::Update()`（`Source/Mechanism/Camp.cpp:158-162`）计算 `diseaseModifier = ((goblins+orcs-20)/10)^2`，作为“疾病随人口超线性增长”的压力来源。
- **⚠️ 未完成/失效的宏观机制**：`Camp::UpdateTier()` 在 `Camp.hpp:67` 声明但全仓库无定义、无调用；`Camp::tier` 除存读档外没有任何赋值，而建造菜单把 `preset.tier <= Camp::Inst()->GetTier()` 作为可用条件、敌袭生成按 `GetTier()` 选怪（`Source/User/Interface/Menu.cpp:191-199`；`Events.cpp:136-143`）。同样，`Statistics::workshops/farmplots` 两个私有计数在 `Statistics.cpp` 中没有任何递增方法（只被 `GetProgressionLevel` 读取）。[推断] 这是现代化重构（Statistics 新类替代旧 `Stats`）时丢失的接线，导致当前快照中建筑 tier 永远为 0、进度升级永远停在 0 且世界永远只刷 tier≤1 的敌人——迁移时切勿照搬这种“声明在前、接线丢失”的半成品状态。
- **事件与外部威胁**（`Source/Mechanism/Events.cpp:55-93`）：`Events::Update(safe)` 在非安全月以“随机 1/(25*60*15) 或累计超 25 分钟”触发 `SpawnHostileMonsters`，候选怪按与营地 tier 的差值加权（低于 tier-2 权重 1、tier 内权重 2、tier+1 权重 1，136-143），从地图边缘 20 格带生成，播报并可选暂停；每 2 分钟概率刷良性动物（上限 20 只、距营地 ≥100 格）；移民数量低于 `OrcCount/7` 时每 30 分钟概率刷（`immigrants` 标签，如 troll）；春夏秋每 30 分钟概率刷迁徙动物。开局 `safeMonths=3`（3 个月内不刷敌，`Game.hpp:85`；`Game::Update` 1261 行传 `safeMonths > 0`）。
- **疾病/健康**：有 `needsNutrition` 的 NPC 口渴/饥饿会 `AddEffect(THIRST/HUNGER)`，超过 2 倍阈值直接死亡；口渴/饥饿/疲劳各自以约 1/5 秒一次的概率尝试找食物/水/床（`NPC.cpp:444-459`）；`StatusEffect` 可带 `damage` 持续伤害、`contagionChance` 传染（COLLYWOBBLES 等），`Camp` 的 `waterZones` 会在起火时以 `VERYHIGH` 优先级生成 `Pour water` 作业（`Camp.cpp:196-230`）。
- **宏观—微观耦合点**：`StockManager::minimums` ↔ 工坊 `jobList` ↔ `Job`/`Task`；`Squad` 订单 ↔ NPC `orderIndex`；`Camp::tier` ↔ 建造菜单与刷怪表；`Events` ↔ `CreateNPCs`；`Map::IsTerritory` ↔ 作业 `OutsideTerritory()` 检查（`JobManager::AddJob`，`JobManager.cpp:46`）。

## 6. 关键数据模型与数据结构

### 6.1 主要容器选型

| 数据 | 类型 | 位置 | 语义/取舍 |
|---|---|---|---|
| 地图瓦片 | `boost::multi_array<Tile,2>` | `Map.hpp:41` | 固定 500×500，2D AoS；换格 O(1) |
| 瓦片缓存 | `boost::multi_array<CacheTile,2>` + `unordered_set<Coordinate> changedTiles` | `Map.hpp:42,48` | 脏集合批量刷新，供寻路线程读锁访问 |
| 实体、建筑、物品 | `std::map<int, shared_ptr<T>>` | `Game.hpp:113-144` | 以 uid 为键，稳定迭代顺序，查找 O(log n)；每帧遍历全部 NPC/动态建筑 |
| 自由/飞行物品 | `std::set<shared_ptr<Item>>` | `Game.hpp:138-142` | 按共享指针排序；大列表时随机抽样（`boost::next(begin, ChooseIndex)`） |
| 瞬时环境节点 | `std::list<weak_ptr<WaterNode/FilthNode/FireNode/BloodNode>>` | `Game.hpp:146-161` | 节点由 Tile 持有 `shared_ptr`，全局表只做弱引用遍历 |
| 作业队列 | `std::list<shared_ptr<Job>> availableList[4]` + `waitingList` | `JobManager.hpp:29-30` | 优先级数组 + 线性删除；无堆结构 |
| 自由 NPC | `std::vector<int>`（menial/expert） | `JobManager.hpp:31-32` | uid 列表，用于匈牙利算法 |
| 小队 | `std::map<string, shared_ptr<Squad>>` + 并行 `vector<Order>/vector<Coordinate>/vector<weak_ptr<Entity>>` | `Game.hpp:155`；`Squad.hpp:47-49` | 订单与目标按索引对齐，`GetOrder` 轮转 |
| 阵营 | `static std::vector<shared_ptr<Faction>>` | `Faction.hpp:95` | 全局静态，命名即注册（`StringToFactionType`） |
| 预设 | `static std::vector<NPCPreset/ItemPreset/ConstructionPreset/...>` + `unordered_map<string,int>` | `NPC.hpp:341`；`Item.hpp:121-122` 等 | 加载时一次性构建，运行期只读 |

### 6.2 关键片段

`Job` 的资源预留字段（`Include/Goblin/Task/Job.hpp:49-68`）：

```cpp
JobPriority _priority;
JobCompletion completion;
std::list<std::weak_ptr<Job> > preReqs;
std::weak_ptr<Job> parent;
int npcUid;
bool menial, paused, waitingForRemoval;
std::list<std::weak_ptr<Entity> > reservedEntities;
boost::tuple<std::weak_ptr<Stockpile>, Coordinate, ItemType> reservedSpot;
int attempts, attemptMax;
std::weak_ptr<Entity> connectedEntity;
std::weak_ptr<Container> reservedContainer;
int reservedSpace;
ItemCategory tool;
Coordinate markedGround;
bool obeyTerritory;
```

指派代价矩阵（`Source/Task/JobManager.cpp:429-438`）：

```cpp
menialMatrix(x, y) = 10000 - Distance(job->tasks[0].target, npc->Position());
if (npc && job->RequiresTool()) {
    if (!npc->Wielding() || !npc->Wielding()->IsCategory(job->GetRequiredTool())) {
        menialMatrix(x, y) -= 2000;
    }
}
```

`StockManager` 的最小库存驱动（`Source/Mechanism/StockManager.cpp:132-142` 摘要）：

```cpp
int difference = minimums[type] - typeQuantities[type];
if (minimums[type] > 0 && difference > 0) {
    difference = std::max(1, difference / Item::Presets[type].multiplier);
    // fromTrees / fromEarth / Water / workshops 各自派生采集或生产作业
}
```

## 7. 架构范式与解耦机制

- **范式占比**：[归纳] 传统 OOP + 全局单例（约 90%），少量数据驱动（`TCODParser` 预设），少量策略（`FindJob/React` 函数指针），无 ECS、无 Actor 消息、无事件总线。`Game/Map/JobManager/StockManager/Camp/Stats/Announce` 均为 `Inst()` 单例（如 `Source/Util/GCamp.cpp:88`、`Source/Eden/Map.cpp:64-69`、`Source/Task/JobManager.cpp:36-42`、`Source/Mechanism/Camp.cpp:45-55`），`NPC::Presets`、`Construction::Presets`、`Faction::factions` 等为静态全局。
- **数据驱动**：所有核心定义用 libtcod `TCODParser` 的结构化 `.dat` 文本（带骰子类型 `TCOD_TYPE_DICE`、颜色、列表、嵌套 structure 与 listener，见 `NPC::LoadPresets` `NPC.cpp:2625-2687`、`Construction::LoadPresets` `Construction.cpp:707-755`、`Faction::LoadPresets` `Faction.cpp:424-441`）。`Mods::Load`（`Source/Config/Mods.cpp:135-181`）按固定顺序加载 `spells/items/constructions/wildplants/names/creatures/factions` 七个文件，先加载内置 `gcamp_core`，再逐个扫描 mod 目录；由于同名 `npc_type`/`item_type` 会在 `Presets` 里覆盖/追加，mod 可覆盖核心内容而无需改原 `.dat`（`Goblin Camp/Readme.txt` 版本 0.141 条目也说明了这一点）。`mod.dat` 读取元数据与 `apiVersion`，但 `Script::LoadScript` 已被注释（`Mods.cpp:167-177`）。
- **渲染与机制解耦**：`ConstructionVisitor`/`DrawConstructionVisitor`（`Include/Goblin/Mechanism/ConstructionVisitor.hpp`、`Graphics/Tile/DrawConstructionVisitor.hpp`）用访问者把建筑种类与渲染分离；`MapRenderer` 抽象（`Include/Goblin/Eden/MapRenderer.hpp:46-87`）隔离了 libtcod 字符渲染与瓦片集渲染。
- **容器监听**：`ContainerListener`（`Container.hpp:25-32`）让堆放区监听容器内物品增删以维护 `amount/demand`（`Stockpile::ItemAdded/ItemRemoved`，`Stockpile.cpp:596-670`），这是仓库里少数“通知/观察者”机制。
- **脚本/事件系统现状**：`Source/Scripting` 下实现了 Python 2.7 嵌入、`gcamp` 模块暴露（`API.cpp`、`API/Functions.cpp`）、`EventListener` 事件（`Source/Scripting/Event.cpp:42-85`）；但 `Source/CMakeLists.txt` 并未 `ADD_SUBDIRECTORY(Scripting)`，主程序也不链接 `Goblin.Scripting`；`GCamp.cpp:78` 的 `Script::Init(args)`、所有 `Script::Event::*` 调用、`Mods.cpp:176` 的 `Script::LoadScript` 均被注释。因此**当前可运行版本没有运行时脚本**，Python 目录与 `FIND_PACKAGE(PythonLibs 2.7)` 只是历史残留；`DevConsole` 仍保留 `Script::ExtractException` 调用（`Source/User/Interface/DevConsole.cpp:164`），[推断] 若重新启用脚本需连带恢复 DevConsole 的编译链路。
- **如何“避免系统爆炸”**：项目选择了“大单例 + 大 switch + 数据表”的反面教材：`Game.cpp` 3,004 行、`NPC.cpp` 3,650+ 行、`Think()` 单函数约 1,000 行，机制之间直接互相调用；优点是所有状态集中、存档简单，缺点是难以扩展（源码里 `// XXX: This really needs serious refactoring.` 见 `GCamp.cpp:285, 600`；`//TODO split that monster into smaller chunks` 见 `NPC.cpp:654`）。

## 8. 性能优化、并发与 GPU

- **单线程模拟 + 固定帧率**：除寻路外所有逻辑在主线程 25Hz 顺序执行；没有作业系统/线程池、没有 SIMD、没有 GPU 计算。
- **降频与抽样**：水节点 1/50 随机 + 末尾 10 个（`Game.cpp:1150-1178`）；自由物品扫描约 5 秒一次，大列表只抽 1/4（1220-1245）；`Naturify` 1/25 抽样（`Map.cpp:749`）；NPC 思考 5Hz（`NPC.cpp:670`）；草火/烟/物品燃烧均以 1/N 概率；`StockManager` 秒级更新；月度结算集中处理修复/腐烂/播种。
- **空间缓存与脏标记**：`CacheTile` 快照 + `changedTiles` 脏集合（`Map.cpp:778-784, 795-799`），把“路径寻路读地形”与“可写 Tile”隔离，并加 `shared_mutex`。
- **有界计算**：指派矩阵最多 20×20（`JobManager.cpp:392-402`）；`FindClosestAdjacent`/`FindFilth`/`FindWater` 用有限随机采样（`Game.cpp:1010-1076`）；`SpawningPool::Expand` 等也有限步。
- **并发**：寻路按需 `boost::thread`，全局上限 12（`NPC.cpp:1724-1746`），超限则同步计算；每次寻路新建 `TCODPath` 并 `delete` 旧对象；`pathMutex` 保护单 NPC 路径，`Faction::trapVisibleMutex` 保护陷阱可见性。线程创建未池化，且并发上限是全局静态计数加锁维护，[归纳] 高 NPC 密度下线程创建/销毁与 `cacheMutex` 争用是热点。
- **渲染**：`TCODMapRenderer::DrawMap` 有明确注释 `//TODO: Optimize. This causes the biggest performance hit by far right now`（`Source/Graphics/TCODMapRenderer.cpp:60`）：每帧遍历视口每个瓦片写入一个临时 `TCODConsole minimap`，再遍历全部建筑/物品/NPC/法术绘制，最后 blit/flip。可选 `TileSetRenderer` 用 OpenGL 着色器（`OGLTilesetRenderer.cpp` 中的 font/tiles GLSL，把字符/瓦片 ID 打包进纹理 RGB 再在片元着色器查表）或 SDL 渲染器，配合 `halfRendering` 降帧。没有地图分块渲染/LOD。
- **实测数字**：仓库未提供基准测试或帧率数据；只有 `Game::Draw` 顶栏显示 `TCODSystem::getFps()`（`Game.cpp:1510`）。

## 9. 存档、序列化、数据驱动与 Mod

- **格式**：Boost.Serialization 二进制归档（`typedef boost::archive::binary_oarchive OutputArchive`，`Include/Goblin/Config/Serialization.hpp:48-49`），所有可序列化类用 `GC_SERIALIZABLE_CLASS` 宏声明 `save/load` 并配 `BOOST_CLASS_VERSION(Type, N)`（`Serialization.hpp:42-46`）。
- **文件头**（`Source/Config/Serialization.cpp:45-97, 169-204`）：魔术字 `0x47434d50`（'GCMP' 反转）、1 字节文件格式版本 `0x01`、1 字节压缩标志（0=未压缩，1=zlib deflate level 6，由配置 `compressSaves` 控制）、保留字节/整数，随后是 payload。payload 顺序：`Entity::uids` → `*Game` → `*JobManager` → `*Camp` → `*StockManager` → `*Map`（148-166）。读档先校验魔术与格式，拒绝不匹配者，解压后逐项读入，再调用 `TranslateContainerListeners()` 与 `ProvideMap()`（`Serialization.cpp:256-257`；`Game.cpp:2375, 2859`）。
- **版本迁移约定**：源码顶部注释规定了纪律：save/load 必须同步改；字段顺序不可重排，只能末尾追加并带版本判断；删字段要保留旧版读取分支；魔术字不变。示例：`Map::load` 对 version 0/1/2 分别处理旧字段、天气、高度图（并在读档后把所有瓦片标脏，`Map.cpp:822-853`）；`JobManager::load` version 0 用旧的 `oldList[3]`（`JobManager.cpp:568-589`）；`Game::load` version<1 时把旧阵营数据迁移为陷阱信息（`Game.cpp:2956-2980`）；`Camp::load` 版本 0 跳过废弃字段、版本 1/2 才读 spawningPool/diseaseModifier（`Camp.cpp:266-289`）。
- **确定性/回放**：无回放、无校验和；`Random` 是全局 `boost::rand48`，`Random::Init` 以系统时间作种（`Source/Math/Random.cpp` `GetStandardSeed`），寻路线程又带来调度不确定性，[推断] 同一存档不可能逐位可重复。自动存档：每年 EarlySpring 交替写 `autosave1/autosave2.sav`（`Game.cpp:1103-1110`），存档目录 `Paths::Saves`，手动存档名经 `SanitizeFilename`（当前实现直接返回原名，消毒逻辑被注释，`Data.cpp:110-127`）。
- **数据驱动/Mod**：见第 7 章；数据不嵌入存档，读档时依赖当前 `.dat` 的预设索引（`NPC::Presets[type]`、`Item::Presets[type]` 等以整数下标引用），[推断] 这使存档与 `.dat` 版本/加载顺序强耦合，mod 增删条目会导致旧档错位。
- **字符串与名称生成**：`names.dat` 用 `TCODNamegen` 的音节规则生成兽人/地精名字（`Library/gcamp_core/names.dat`；`Game.cpp` `TCODNamegen::generate`）。

## 10. 表现层与交互/网络

- **渲染管线**：libtcod 根控制台 + 离屏 `TCODConsole* buffer`（`Game.hpp:163`），`Game::Draw` 调 `renderer->DrawMap(...)` 画地图，然后 `UI::DrawTopBarMessage` 显示风向/营地名/兽人/地精/年份季节/FPS，再 `UI::Inst()->Draw(console)` 画 UI（`Game.cpp:1489-1521`）；`FlipBuffer` 做 `TCODConsole::blit` 到 root 并 `flush()`。渲染后端三选一：`TCODMapRenderer`（字符，默认，`useTileset=0`）、`TileSetRenderer` 的 OGL 或 SDL 实现（`Game::ResetRenderer`，`Game.cpp:717-745`）。瓦片集由 `TileSetParserV1/V2` 解析（V2 支持动画帧、NPC/物品/建筑/法术/状态特效 sprite、种植/腐败覆盖、mod 增量 `Modify`），`TileSet` 用 `boost::array` 做地形/光标/状态查表、`unordered_map` 做名称→sprite 索引（`Include/Goblin/Graphics/Tile/TileSet.hpp:141-196`）。`PermutationTable.hpp` 用于瓦片变体随机化。
- **UI 框架**：手写控件树（`UIContainer/Frame/Button/ToggleButton/Spinner/TextBox/UIList/ScrollPanel/Menu/Dialog/MessageBox/Tooltip/Announce`），用 `std::function`/`boost::bind` 绑定回调；`SquadsDialog`、`StockManagerDialog`、`ConstructionDialog`、`JobDialog`、`SideBar`、`DevConsole` 等。`Announce` 消息队列支持点击跳转与 1,000 条历史（`Announce.cpp:75-105`）。
- **输入**：`UI::Inst()->Update()` 每帧读键鼠；光标模式枚举 `CursorType`（`MapRenderer.hpp:25-44`）表示建造/堆放区/砍树/收获/命令/挖掘/领地/收集等；快捷键绑定在 `Config::Init`（`Config.cpp:88-106`，`m`=Squads、`s`=StockManager、`j`=Jobs、`t`=TerrainOverlay）。
- **网络/多人**：无；单机单线程，无存档同步、预测回滚等。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（强烈建议）

1. **“最低库存 → 自动派单”宏观计划器** — 为什么：把玩家从微观操作解放出来，是 Goblin Camp 经济体验的核心；且逻辑简单、可解释。落地要点：为每种资源维护 `(minimum, quantity, inFlightJobs, producers)`；每秒遍历，`deficit = minimum - quantity`，按 `multiplier` 折算批次、按工坊数均摊并设每工坊每轮上限（如 10），采集类按在途任务数扣减；产出/消耗在物品创建销毁时增量更新计数。来源：`Source/Mechanism/StockManager.cpp:62-128, 130-322`。适配代价：低-中（需先有库存统计与建筑产品表）。
2. **Job = 有序 Task 列表 + 两级前置/父作业** — 为什么：能表达“先分批搬运原料、再开工”的复合流程，且失败回滚清晰。落地要点：`Job{tasks[], priority, preReqs[], parent, reservedEntities[], reservedSpot, requiredTool, attempts, internal}`；建筑生产以 Pickup 子作业为 prereq，前置完成后解锁父作业；`Task{action, target, entity, itemCategory, flags}`。来源：`Include/Goblin/Task/Job.hpp`、`Source/Mechanism/Construction.cpp:795-866`、`Source/Task/JobManager.cpp:172-249`。适配代价：中。
3. **显式预留协议（Reserve Entity / Spot / Container Space / Tool）** — 为什么：避免多工人抢同一物品或同一格，是自动调度不“鬼畜”的关键。落地要点：任何作业在创建时对目标物品 `reserved=true`、对存入点 `ReserveSpot`、对容器 `ReserveSpace(bulk)`；失败/取消统一释放。来源：`Job.hpp:115-128`、`Game.cpp:1420-1456`、`Stockpile.cpp:531-560`。适配代价：低。
4. **带距离/工具权重的优先级匹配（含贪心简化版）** — 为什么：把空闲工人与待办任务做全局最优指派，比随机抢单明显减少空跑。落地要点：按优先级分层，每层取最多 20 个任务与等待工人构造成本矩阵（`10000 - 距离`，工具不符 `-2000`），用匈牙利算法或贪心/最近邻近似；务必设矩阵上限。来源：`Source/Task/JobManager.cpp:376-518`、`Source/Task/KuhnMunkres.cpp:19-147`。适配代价：中（可先贪心）。
5. **数据驱动的“物品+配方+建筑+生物”表** — 为什么：内容扩展与 Mod 成本最低。落地要点：`ItemPreset{components[], constructedIn, multiplier, categories(父类), fitsIn, containerSize, decay}`，加载后由 `constructedIn` 反查建筑并标记 `producer`，自动生成可用物品/工坊映射；同名定义覆盖实现 Mod。来源：`Library/gcamp_core/items.dat`、`Source/Mechanism/Construction.cpp:761-793`、`Source/Config/Mods.cpp:135-181`。适配代价：中。

### Should（值得做）

6. **小队命令为“每成员轮转的订单数组”** — 为什么：实现省事、天然支持多命令循环巡逻；需补齐 Patrol 等所有分支。落地要点：`Squad{name, memberReq, members[], orders[], targets[], priority, weaponCat, armorCat}`；`UpdateMembers` 每秒按健康度招募；成员优先执行 `GetSquadJob`（先自动装备，再按 `orderIndex` 取命令）。来源：`Squad.hpp`、`NPC.cpp:1895-2014`、`Game.cpp:2185-2203`。适配代价：低-中。
7. **阵营级目标机（goals + goalSpecifiers + activeTime）** — 为什么：用很少的数据生成有“侵略性/会偷东西/会撤退”的敌对势力。落地要点：`goals` 为有序行为列表（destroy/kill/steal/patrol/idle），配物品类别或建筑 ID 的参数；`activeTime` 用月数倒计时，到期生成撤退作业；友邻关系传播陷阱可见性。来源：`Library/gcamp_core/factions.dat`、`Source/Mechanism/Faction.cpp:141-318, 424-441`。适配代价：低。
8. **脏瓦片 + 只读寻路缓存（CacheTile）+ 共享锁** — 为什么：让寻路可脱离写地形并发执行，且避免每步查复杂规则。落地要点：Tile 可写、CacheTile 紧凑；改动打脏集合，帧末批量同步；寻路只读缓存；线程数限额（或改用线程池/预算队列）。来源：`Map.hpp:41-48`、`Map.cpp:778-799`、`NPC.cpp:1726-1746`。适配代价：中。
9. **带固定帧率 + 分层更新频率的模拟调度** — 为什么：25Hz 下把重系统降到 1Hz/月度结算，简单有效地控制开销。落地要点：`UPS=25`、`MONTH=UPS*60*4`；每帧快系统（NPC/任务）、每秒慢系统（库存/JobManager/小队/营地）、每月宏观（季节/腐烂/修理/耕种）；随机抽样式低频更新。来源：`GCamp.cpp:144-180`、`Game.cpp:1079-1347`。适配代价：低。
10. **库存/容器需求驱动（demand/rebalance）** — 为什么：空容器与可容纳物自动配对，避免人工头痛。落地要点：堆放区记录 `demand[cat]`：放入可装容器类物品 `+1` 需求并扫描其他堆放区多余空容器转存（`RebalanceStockpiles`）。来源：`Stockpile.cpp:596-645`、`Game.cpp:2832-2857`。适配代价：低。

### Nice（可选）

11. **配方/建筑 tier 与进度等级门槛** — 用“工坊数 + 累计产出 + 人口”多条件从高到低判定等级，解锁建筑与刷怪层级；注意必须把 `workshops/farmplots` 计数接线完整（见第 12 章反面案例）。来源：`Statistics.cpp:172-215`、`Menu.cpp:191-199`。
12. **风向驱动的火/烟传播与季节性地表转换** — 用方向场 + 低概率飞溅 `spell` 实现森林大火；季节转换逐批换格防止卡顿。来源：`Fire.cpp:85-190`、`Weather.cpp:80-170`。
13. **弹道高度与“飞在空中”的状态** — 简单的 `FlightPath{coord,height}` 可做出投掷/火焰/烟柱等表现。来源：`Entity.hpp:33-37, 84`、`NPC.cpp:3249-3253`。
14. **MOD 元数据与瓦片集增量覆盖** — `mod.dat` 声明 apiVersion，瓦片集解析器支持 `Modify` 增量。来源：`Mods.cpp:115-147`、`TilesetParserV2.hpp`。

## 12. 避坑、失败教训与未竟之处

1. **重构断线导致宏观系统失效**：`Camp::UpdateTier()` 仅声明未实现、`Camp::tier` 从不更新（`Camp.hpp:67`；全仓库 grep 无调用/赋值）；`Statistics::workshops/farmplots` 从不递增（`Statistics.hpp:31-36`，`Statistics.cpp` 无写入口）。后果是建筑 tier 门槛与进度等级（`Statistics.cpp:172-215` 全部依赖 `workshops`）实质失效。教训：宏观数值链要有端到端集成测试，不要只测单类。
2. **脚本系统整块停用但依赖残留**：`Script::Init`、事件调用、`Script::LoadScript` 全被注释（`GCamp.cpp:78,127,179,327`；`Mods.cpp:176`；`Game.cpp:283` 等），`Source/Scripting` 未纳入构建却仍 `FIND_PACKAGE(PythonLibs 2.7)`；`tutorial.py`、`gcamp/*.py` 成为死代码。不要照搬“先留接口、后断线”的做法；若要 Mod 脚本能力，应从头设计稳定 API 与版本协商。
3. **`hostileSquadList` 死字段**（`Game.hpp:157`；只在存读档出现，`Game.cpp:2906, 2987`）。
4. **Squad 的 PATROL 未实现**：`GetSquadJob` 的 switch 只有 GUARD/FOLLOW（`NPC.cpp:1970-2011`），而 UI 提供 Patrol 按钮（`SquadsDialog.cpp:71`）；且 PATROL 找不到目标时不会前进 `orderIndex`。迁移时对每个命令枚举都要在 AI 端有对应分支与测试。
5. **`Entity::uid` 只增不减**：`uid = uids++; //FIXME: Entity should keep track of freed uids`（`Entity.cpp:36`），并且 `Entity::uids` 单独作为存档第一项写入（`Serialization.cpp:150`）。大量创建销毁（物品/血/法术）下索引膨胀且难以稳定回收；应按“槽位+代数”的句柄或显式回收。
6. **每格两个 `std::set` 的 Tile**（`Tile.hpp:62-63`）：50 万格 × 2 个空 set（每个通常 48 字节）+ 3 个 `shared_ptr` + 颜色，内存巨大且缓存不友好；现代实现应改 SoA/稀疏层（仅在发生占用的格上建列表）。
7. **全表线性扫描**：`FindItemByCategoryFromStockpiles`/`FindItemByTypeFromStockpiles` 每次遍历所有 `staticConstructionList`，源码自注 TODO 建议维护“最近堆放区”索引（`Game.cpp:942, 970`）；`FindClosestAdjacent` 等同样。生产作业、取用、入库都会触发，NPC 多时 O(NPC×Stockpile)。
8. **按需创建线程的寻路**（`NPC.cpp:1736-1745`）：每次寻路 `new TCODPath` + `boost::thread`，上限 12 是硬编码静态；超过则同步阻塞主线程。应改为固定工作池 + 预算队列，并复用路径缓冲。
9. **上帝类与巨型函数**：`Game.cpp` 3,004 行、`NPC.cpp` 3,650+ 行、`Think()` 约 1,000 行、`GCamp.cpp` 1,066 行含 UI；大量 `// XXX`、`//TODO factorize`、`//TODO remove WAIT hack`（`NPC.cpp:784, 1981, 1989`）。WAIT 任务用 `Coordinate(x,0)` 的 `x/5` 秒编码延迟，语义隐晦。
10. **Boost.Serialization 的强约束**：二进制归档无自描述 schema，字段顺序敏感、版本文档靠注释纪律维持（`Serialization.cpp:45-62`）；实体以整数下标引用预设，`dictionary` 依赖 `.dat` 加载顺序与内容；`weak_ptr` 大量参与序列化并有 `Translate*` 二次修复（`Faction::TranslateMembers`、`TranslateContainerListeners`、`ProvideMap`）。现代方案建议显式版本化、ID 引用表、自描述/压缩格式，并做存档回归样本测试。
11. **硬编码与特例**：地图 500×500 写死（`Map.cpp:35-36`）；`StockManager::Init` 对 "Bog iron"/"Water" 硬编码（`StockManager.cpp:82-92`）；`StatusEffect` 全部硬编码 `//TODO: All this needs to be put into data files at some point`（`StatusEffect.cpp:26`）；死亡消息硬编码（`NPC.cpp:3273`）。不要把这些规则散落在逻辑中。
12. **逻辑与概率混在一起**：大量 `Random::Generate(N)==0` 写在业务分支里（火、水、敌人、入库、生产），使行为不可复现、难调参、难测试；应抽出配置化概率与可注入 RNG。
13. **单场景全局状态**：所有系统为单例/静态，测试只能测 `Coordinate`（`Test/Unit/TestCoordinate.cpp` 是唯一单测），无法对 `JobManager`/`StockManager` 做单元测试。迁移时应以显式 `World` 上下文注入依赖。
14. **被注释的存档名消毒**：`SanitizeFilename` 实际不消毒（`Data.cpp:106-127`），依赖 `_` 兜底；以及 `Data::SaveGame` 注释自承 `@bug`。

## 13. 关键源码导读路径

1. `Source/Util/GCamp.cpp:69-180` — `GCMain` 启动流程与 `MainLoop` 25Hz 主循环（固定步长、暂停、半渲染）。
2. `Source/Util/Game.cpp:1079-1347` — `Game::Update` 全系统调度顺序、月度结算、抽样更新、延迟队列。
3. `Include/Goblin/Util/GCamp.hpp:18` 与 `Include/Goblin/Util/Game.hpp:41-61` — `UPDATES_PER_SECOND=25`、`MONTH_LENGTH`、12 季枚举。
4. `Source/Util/Game.cpp:1555-1718` — `GenerateMap` 河道 Bezier、山丘、侵蚀、高度→瓦片、沼泽、流向。
5. `Source/Eden/Map.hpp:36-61` 与 `Source/Eden/Map.cpp:84-113, 748-799` — 2D 瓦片数组、`CacheTile` 脏缓存、`getWalkCost`。
6. `Source/Entity/NPC.cpp:655-1654` — `Think()` 任务执行状态机（MOVE/MOVENEAR/DIG/REPAIR/FILLDITCH/Idle 等）。
7. `Source/Entity/NPC.cpp:2025-2190` — `PlayerNPCReact` / `AnimalReact` 反应式 AI。
8. `Source/Entity/NPC.cpp:1895-2014` — `GetSquadJob` 小队装备与 GUARD/FOLLOW 命令。
9. `Source/Entity/NPC.cpp:1656-1746, 1872-1893` — `StartJob` 工具任务前插、`Move`、寻路线程 `tFindPath`。
10. `Include/Goblin/Task/Job.hpp:45-160` 与 `Include/Goblin/Task/Task.hpp:14-32` — Job/Task 数据模型与预留字段。
11. `Source/Task/JobManager.cpp:376-518` — Hungarian 指派（20 上限、距离/工具权重）。
12. `Source/Task/KuhnMunkres.cpp:19-147` — `FindBestMatching` 匈牙利算法实现。
13. `Source/Mechanism/StockManager.cpp:62-322` — 可生产物识别、最低库存驱动的自动派单与倾倒。
14. `Source/Mechanism/Construction.cpp:761-866` — `ResolveProducts` 配方→工坊绑定、`SpawnProductionJob` 前置搬运作业。
15. `Source/Util/Game.cpp:1349-1462, 936-1000` — `StockpileItem` 入库优先级与库存查找。
16. `Source/Mechanism/Faction.cpp:141-318` — 阵营目标机 `Faction::FindJob`（destroy/kill/steal/patrol/撤退）。
17. `Source/Mechanism/Events.cpp:55-166` — 敌袭/良性动物/移民/迁徙的节律与 tier 加权。
18. `Source/Config/Serialization.cpp:45-262` — 存档文件头、zlib 开关、payload 顺序、读档校验。
19. `Source/Config/Mods.cpp:135-181` 与 `Library/gcamp_core/items.dat:448-620` — Mod 加载顺序与物品配方示例。
20. `Source/Graphics/TCODMapRenderer.cpp:60-140` 与 `Source/Util/Game.cpp:717-745` — 字符渲染性能热点与渲染器切换。

## 14. 局限与未验证项

- **未通读文件**：`Source/Entity/Item.cpp`（29KB）、`Source/Mechanism/StatusEffect.cpp`、`Source/Mechanism/Spell.cpp`、`Source/Mechanism/Attack.cpp` 仅读关键段；`Source/Graphics/Tile/TileSetRenderer.cpp`、`OGLTilesetRenderer.cpp` 的完整绘制路径、`TilesetParserV2.cpp` 的完整格式、`Source/User/Interface/*` 的大量对话框未逐行核对；`vendor/libtcod` 与 `Test/Mock/FakeIt` 未展开。
- **未运行**：未构建、未运行任何脚本，因此“Camp tier 永远为 0”“PATROL 不生效”等是基于静态检索的结论；其中 `Camp::tier` 无赋值、`UpdateTier` 无定义、`Statistics::workshops` 无写入为可验证事实，对游戏可玩性的影响属 [推断]。
- **推断项**：`EarlySpring` switch fall-through 是否有意；`.dat` 预设下标与存档的兼容风险；线程寻路在高负载下的瓶颈程度；`Camp::tier` 失效是否由旧代码原本通过 `UpdateTier` 在别处设置（本快照中不存在该路径）。
- **文档与代码不一致**：`Readme.md` 称现代 CMake 可直接 `mkdir Build && cmake ..`，而 `BUILD.using_cmake.md` 说明需 Debian chroot + 旧 Boost/SDL1.2 + Python2.7；`Goblin Camp/Readme.txt` 描述 0.2/0.21 功能（如 diseases 限制聚落规模、可定制教程），但脚本引擎停用后教程与部分事件不可用；`dev-guide.rst` 全部章节均为 "TODO"（`Documentation/dev-guide.rst`）。
- **不可验证说法**：README 中“macromanaging economy and military”的定位与 `Goblin Camp/Readme.txt` 的版本功能列表仅作为 [自述] 引用，未与运行效果核对。
