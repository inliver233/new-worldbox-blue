# Agent Note: 最低库存驱动的自动派单经济（StockManager）

Status: implemented

## Problem

殖民地模拟里，玩家不应该逐个指定“伐木工去砍哪棵树”“哪个工坊做几个木板”。玩家只关心“我要至少有 N 个木板、M 个食物”。如果每个生产请求都要玩家手动下单，宏观管理就退化成 RTS 微操；如果完全放任 NPC 自治，又容易囤积无用资源或饿死。需要一个由库存缺口自动触发采集/生产/倾倒、并且能进行中的任务去重、可被玩家最低值调节的闭环机制。

## Decision

Goblin Camp 把经济计划放在 `StockManager` 单例中（`repos/09-goblin-camp/Include/Goblin/Mechanism/StockManager.hpp:33-84`）：

- **可生产物识别**：`StockManager::Init()` 遍历所有 `Item::Presets`，若某物品出现在任一 `Construction::Presets[].products` 中则记入 `producables` 与 `producers[item] = 建筑类型`；否则检查树类 `NatureObject::Presets[].components` 是否含该物品，记入 `fromTrees`；非 Misc 类别全部列入可显示生产项；非有机且非种子记入 `dumpables`。"Bog iron" 与 "Water" 是硬编码特例（`Source/Mechanism/StockManager.cpp:62-128`）。
- **数量账本**：`typeQuantities`/`categoryQuantities` 在物品构造/析构/阵营转移时经 `UpdateQuantity(type, ±1)` 增量维护（`Source/Entity/Item.cpp:119-126, 540-547`；`Source/Mechanism/StockManager.cpp:323-351`），首次由 -1 变为有效值时调用 `Game::UpdateFarmPlotSeedAllowances` 解锁农田种子。
- **每秒派单**：`Game::Update` 每 25 tick 调 `StockManager::Update()`（`Source/Util/Game.cpp:1257`）。对每个可生产类型 `difference = minimums[type] - typeQuantities[type]`；当 `minimums[type] > 0 && difference > 0` 时 `difference = max(1, difference / Item::Presets[type].multiplier)`，然后按来源分派（`Source/Mechanism/StockManager.cpp:130-296`）：
  - `fromTrees`：先扣在途 `treeFellingJobs.size()`，再从 `designatedTrees` 生成 `Fell tree` 作业（`MOVEADJACENT→FELL`，要求 Axe 工具，`Attempts(50)`，`DisregardTerritory`），并记入 `treeFellingJobs`；
  - `fromEarth`（Bog iron）：按 `designatedBog.size()/100` 限制在途数，生成 `Gather bog iron`；
  - `"Water"`：生成 `Fill barrel`（`FIND Barrel(EMPTY)→MOVE→TAKE→FORGET→MOVEADJACENT(水)→FILL→STOCKPILEITEM`）；
  - 工坊品：`workshops.equal_range(producers[type])`，`jobCount = min(max(1, difference / workshopCount), 10)`，给每个工坊补齐未完成的 `AddJob(type)`，每加一个以 8/10 概率递减 `difference`（制造一点“兽人式不精确”）；
  - 超量可倾倒物：`dumpables` 且 `difference < -(minimum<=0?100:minimum)*2` 时，1/60 概率生成 `Dump <item>` 作业丢进 `Camp::spawningPool`（297-313）。
- **在途作业清理**：`Update` 末尾清理 `treeFellingJobs/bogIronJobs/barrelWaterJobs` 中的失效弱引用；被取消的砍树作业会把树放回 `designatedTrees`（318-352）。
- **与生产/建造对接**：`Construction::ResolveProducts()` 在 Mod 加载后把物品的 `constructedIn` 反查建筑并设置 `producer/tags[WORKSHOP]/products`（`Source/Mechanism/Construction.cpp:761-793`）；`Construction::AddJob` 入队后在队列原为空时 `SpawnProductionJob()`（284-294）。

## Alternatives considered

- **玩家逐项下生产订单（工坊队列手动加料）** — 最强论据是控制精确、玩家有完全掌控感；但违背项目“宏观管理”的定位（`Readme.md:3-5`），会让大量时间花在重复点击上。项目选择最低库存自动派单，玩家只调阈值。
- **纯效用 AI/市场拍卖决定生产** — 最强论据是价格能自动发现稀缺、无需玩家设阈值；但对独立小团队与 25Hz 实时循环而言实现与调参成本高，且原项目没有货币与交易系统。项目没有走市场路线，[归纳] 属于复杂度取舍。
- **硬编码每种物品的专门生产逻辑** — 最强论据是简单直接；但内容扩展会线性增加 C++ 分支。项目用 `items.dat` 的 `components/constructedin/multiplier` 让 `StockManager` 只处理通用缺口。
- **对每个工坊只给 1 个任务/完全均摊缺口** — 项目实际取 `clamp(difference/workshopCount, 1, 10)` 并引入 8/10 概率递减，避免不必要的过度精确与队列膨胀。

## Consequences

- **收益**：玩家只声明最低保有量即可形成“采集—加工—入库—再采集”闭环；`multiplier` 同时承担批量产出与任务数折算；在途作业计数防止一次性刷爆队列；倾倒机制处理战利品/废料堆积。
- **代价与已知上限**：没有货币/市场/贸易，只有数量阈值；`Init` 对 Bog iron/Water 硬编码（`StockManager.cpp:82-92`，源码 TODO）；`designatedBog.size()/100` 的整数除法在不足 100 格时被 `max(1, ...)` 兜底；`workshops` 的 `std::multimap` 里失效弱引用清理依赖 `UpdateWorkshops`；`minimums` 为 -1 表示未解锁，默认值/阈值 UI 需配合。**重访信号**：当资源种类与库存点增至多个区域、需要跨城调拨或价格信号时，应在此机制上叠加区域账本与运输层，而不是继续加硬编码特例。
