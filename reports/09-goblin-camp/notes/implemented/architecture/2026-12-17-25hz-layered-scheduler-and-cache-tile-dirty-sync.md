# Agent Note: 25Hz 分层调度 + 脏瓦片只读缓存 + 限额异步寻路

Status: implemented

## Problem

Goblin Camp 是 500×500 瓦片（`Source/Eden/Map.cpp:37-38`）、单场景数千实体的实时模拟，且目标运行环境是旧式单核/低端机器。逐 tick 更新所有瓦片、所有水节点、所有寻路显然不可行；同时多个寻路线程与主线程写地形需要共享地图数据。项目需要一个不引入重型调度框架、但能稳定维持 25Hz 的时间与并发方案。

## Decision

- **固定 25Hz + 分层频率**：`UPDATES_PER_SECOND=25`（`Include/Goblin/Util/GCamp.hpp:18`），`MONTH_LENGTH=6000` tick（`Include/Goblin/Util/Game.hpp:43`）。`MainLoop()` 每轮执行 `UI::Update→Game::Update→Draw/Flip`，用 `TCODSystem::getElapsedMilli()` 与 `sleepMilli(1000/25 - elapsed)` 对齐帧时长（`Source/Util/GCamp.cpp:144-180`）。`Game::Update`（`Source/Util/Game.cpp:1079-1347`）把系统分三档：每 tick（NPC Update/Think、动态建筑、火、法术、Events、Map::Update、延迟队列）、每 25 tick（小队补员、StockManager、JobManager::Update、进度与 Camp::Update）、每月（季节、修理、自动存档、耕种/腐烂/除茬）。
- **概率抽签摊薄重活**：水节点每 tick 仅 `Random::Generate(49)==0` 的 1/50 更新，再额外更新 `waterList` 末尾 10 个使新水快速流动（`Game.cpp:1144-1178`）；自由物品入库约 1/125 概率或 `RefreshStockpiles` 触发，且 ≥100 时只抽 `max(100, size/4)` 个（1217-1245）；`Naturify` 1/25 抽一格（`Source/Eden/Map.cpp:748-754`）；NPC 思考 5Hz（`thinkSpeed = UPDATES_PER_SECOND/5`，`Source/Entity/NPC.cpp:109, 663-701`）。
- **只读 `CacheTile` + 脏集合**：`Map` 同时持有 `boost::multi_array<Tile,2>` 与 `boost::multi_array<CacheTile,2>`，写瓦片 API（`SetWalkable/ResetType/ChangeType/SetConstruction/SetWater/SetFire/SetFilth` 等）把坐标插入 `changedTiles`（`Include/Goblin/Eden/Map.hpp:41-48`）；`Map::UpdateCache()` 在 `boost::shared_mutex` 写锁下批量 `cachedTile = tile` 并清空脏集（`Map.cpp:778-784`；`Tile.cpp:457-486`）。寻路只读 `CacheTile`，`Map::getWalkCost` 对飞行者返回 1，否则用 `cachedTile(to).GetMoveCost(npc)`（`Map.cpp:84-90`；`Tile.cpp:488-528`）。
- **限额异步寻路**：`NPC::findPath` 每次 `new TCODPath`，若全局 `pathingThreadCount < 12` 则 `boost::thread(tFindPath,...)` 并在完成后递减计数，否则当前线程同步计算；`tFindPath` 持 `pathMutex` 与 `cacheMutex` 共享读锁执行 `path->compute` 并预扫整条路径标记 `pathIsDangerous`（`Source/Entity/NPC.cpp:1724-1746, 1872-1893`）。
- **延迟回调**：`Game::AddDelay(int, std::function<void()>)` 把一次性定时压入 `delays`，`Game::Update` 末尾逐个递减并在 0 时执行（`Game.cpp:1283-1299, 2621-2624`），用于 `pauseOnDanger` 的延迟暂停（`Source/Mechanism/Events.cpp:163-164`）。

## Alternatives considered

- **事件队列/优先级队列驱动每个实体的下次行动时刻（离散步长可变）** — 最强论据是高效且天然支持不同速度（类似 KeeperRL 的 TimeQueue）；但 Goblin Camp 的 NPC 移动以 `nextMove += speed` 与 `while>100` 连续累积（`NPC.cpp:1675-1682`）、水/火/风都依赖每 tick 概率，改成事件队列需要重写大量机制，项目没有采用。
- **逐 tick 全部更新、依赖多线程并行** — 最强论据是行为简单确定；但旧目标机器与 50 万格规模使单线程全量不可行，且地图写操作无法简单并行。项目选择抽样 + 只读缓存 + 仅寻路并发。
- **寻路线程池 + 预算队列** — 这是更现代的方案，可避免线程创建/销毁与 `pathMutex` 阻塞；项目选择“按需 `boost::thread` + 全局计数 12 + 超限同步降级”（`NPC.cpp:1736-1745`），实现最省事。
- **把水/污物/火改为固定低频系统（例如 1Hz）** — 项目改用每 tick 概率抽签（`Water.cpp:76, 97`、`Fire.cpp:89-125`），好处是不需要全局相位，代价是时间呈几何分布、不可复现。

## Consequences

- **收益**：单线程下 50 万格 + 上千实体可维持 25Hz；重活在时间上被摊平；只读缓存让寻路线程与主线程写地形解耦；12 线程上限避免线程爆炸。
- **代价与已知上限**：抽签导致事件时间不确定、无法确定性回放（全局 `Random` 时间播种，`Source/Math/Random.cpp:267-271`）；`TCODPath` 每次 `new/delete`、线程按需创建，NPC 密集移动时开销与 `cacheMutex` 争用明显；未加抽签的新重活会直接落在每 tick；月度结算（`Game.cpp:1082-1142`）与渲染同帧可能造成尖刺。**重访信号**：需要多人/回放/确定性或 NPC 数量上升一个量级时，应改为可序列化的显式调度与线程池寻路。
