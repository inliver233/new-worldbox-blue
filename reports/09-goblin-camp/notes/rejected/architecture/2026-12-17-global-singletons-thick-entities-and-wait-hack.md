# Agent Note: 被否路线——用全局单例 + 厚实体 + WAIT hack 堆出整个模拟

Status: rejected — 全局可变状态与隐式编码使测试、并行、确定性回放和长期维护都不可行，仅作反面教材保留

## Problem

Goblin Camp 需要在单人实时循环里协调十余个子系统（地图、NPC、任务、库存、建筑、阵营、事件、天气、存档、UI），并且原始作者希望快速迭代玩法。如何组织这些系统的状态与依赖，决定了项目能否单测、能否并发、能否让后来者安全修改。

## Proposal

本项目实际采用的（被否的）路线是：

1. **全局单例承载世界状态**：`Game::Inst()`、`Map::Inst()`、`JobManager::Inst()`、`StockManager::Inst()`、`Camp::Inst()`、`Stats::Inst()`、`Announce::Inst()` 均为懒初始化全局单例（`repos/09-goblin-camp/Source/Util/Game.cpp:110-119`；`Source/Eden/Map.cpp:66-69`；`Source/Task/JobManager.cpp:38-42`；`Source/Mechanism/Camp.cpp:57-61`）；`Faction::factions`、`NPC/Item/Construction/Spell::Presets` 为全局静态容器（`Faction.hpp:95`、`NPC.hpp:341`、`Item.hpp:121`）。机制之间直接 `Game::Inst()->...`、`Map::Inst()->...` 调用，`Job.cpp` 直接 include `Game/Map/Stockpile/Door/Farmplot`（`Source/Task/Job.cpp:30-34`）。
2. **厚实体 + 大 switch 状态机**：`Game.cpp` 3,004 行、`NPC.cpp` 3,634 行，单函数 `NPC::Think()` 约 1,000 行按 `Action` switch 处理 35 种动作（`Source/Entity/NPC.cpp:655-1654`；`Include/Goblin/Task/Enum/Action.hpp:6-43`）；NPC 内含任务队列、寻路状态、需求、装备、背包、感知缓存、AI 函数指针等 60+ 字段（`Include/Goblin/Entity/NPC.hpp:104-229`）。
3. **隐式编码与魔法值**：`WAIT` 任务用 `Task(WAIT, Coordinate(x,0))` 的 `x/5` 秒表示延时（`NPC.cpp:784, 1981-1990`，源码 `//TODO remove WAIT hack`）；"Bog iron"/"Water" 硬编码进 `StockManager::Init`（`Source/Mechanism/StockManager.cpp:82-92`）；`StatusEffect` 整表硬编码在 switch（`Source/Mechanism/StatusEffect.cpp:26-310`，`//TODO: All this needs to be put into data files at some point`）；行为分支里直接写 `Random::Generate(N)==0`（`Water.cpp:76, 97`、`Fire.cpp:89-125`、`Game.cpp:1152, 1220`、`Events.cpp:58-92`）。
4. **每格重容器 Tile**：500×500 的 `Tile` 每格两个 `std::set<int>`（`npcList/itemList`）与多个 `shared_ptr`（`Include/Goblin/Entity/Tile.hpp:50-71`；`Source/Eden/Map.cpp:37-46`）；全表线性扫描所有堆积区（`Game.cpp:942-1000`，源码 TODO）；按需创建寻路线程而非线程池（`NPC.cpp:1736-1745`）。
5. **半断线的可选能力**：`Source/Scripting` 整套 Python 2.7 桥未被 `Source/CMakeLists.txt` 构建，`Script::Init`、`Script::Event::*`、`Script::LoadScript` 等调用全被注释（`GCamp.cpp:78, 127, 179, 327`；`Game.cpp:283, 763, 841, 1277, 1294`；`Mods.cpp:176`），但顶层 `CMakeLists.txt:26` 仍查找 Python 2.7、`DevConsole.cpp:164-165` 仍引用 `Script::*`。

## Alternatives considered

- **显式 `World`/`SimContext` 依赖注入 + 系统注册表 + 数据化规则** — 最强论据是可单测、可多世界并行/回放、可安全扩展；但需要前期设计与搬迁成本。本项目当时选择单例与直调换取短期速度。**结论：不采用本项目的全局单例路线；在自研项目中改用显式上下文注入、只读预设表 + 可写状态分离。**
- **ECS（实体=ID，组件=SoA 数组，系统遍历）** — 最强论据是缓存友好、天然支持稀疏（不用每格 set）与多世界；代价是重构成本高。本项目是 OOP 继承（`Entity→NPC/Item/Container/Construction/NatureObject/Spell`）。**自研建议**：至少将“稀疏实体层”与“网格层”分离，并在热点（移动、AI 调度、库存查找）使用 ID 数组/空间索引。
- **确定性锁步（可序列化 RNG + 显式调度器）** — 最强论据是回放、联机、调试；但需要所有随机由可存档状态驱动、所有更新按固定轮转。项目选择全局 `Random`（时间播种，`Source/Math/Random.cpp:267-271`）与概率抽签。**结论**：若自研需要回放/多人，必须从第一天就避免隐式随机。
- **保留可选的 Python 脚本桥作为“未来能力”** — 最强论据是 Mod 生态；但本项目证明“注释一半、不构建、不测试”的可选能力会腐化成误导。**应删除或完整接入并测试。**

## Risks

若自研项目复制了“全局单例 + 大 switch + 隐式 WAIT/概率 + 每格重容器 + 半断线功能”，会在以下节点集中爆发：① 任何跨系统行为修改都需手玩回归（本项目唯一单测仅覆盖 `Coordinate`，`Test/Unit/TestCoordinate.cpp`）；② NPC/任务规模上升后线性扫描与按需线程成为瓶颈（`Game.cpp:942` TODO、`NPC.cpp:1736-1745`、`TCODMapRenderer.cpp:60`）；③ 存档因 Boost 二进制与整数索引半耦合而难以演进（`Serialization.cpp:45-62`；`Construction.cpp:1139-1152`）；④ 重构漏接线导致宏观系统静默失效（`Camp::UpdateTier` 仅声明于 `Include/Goblin/Mechanism/Camp.hpp:67`、`Statistics::workshops` 无写入却用于 `Source/Util/Statistics.cpp:185-205` 的等级判定，UI 的 Patrol 按钮 `SquadsDialog.cpp:71` 无 AI 分支 `NPC.cpp:1970-2011`）。只有在明确只做一次性原型、且不打算扩展与测试时，才可重新考虑这条路线。
