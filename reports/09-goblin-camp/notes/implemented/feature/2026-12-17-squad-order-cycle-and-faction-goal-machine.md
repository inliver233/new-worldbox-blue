# Agent Note: 小队轮转订单与阵营目标机——低成本的军事调度

Status: implemented

## Problem

项目主打“宏观管理经济与军事”（`repos/09-goblin-camp/Readme.md:3-5`），但没有现代 RTS 那种选中编队、逐单位下命令的交互。玩家需要一种极低操作成本的军事控制：给一队人一个持续命令（守点、跟随、巡逻），并能自动换装；同时敌对势力也需要“进攻、拆家、偷粮、到点撤退”的行为，而不是每个怪物写一个 AI。

## Decision

- **玩家小队（Squad）**：`Squad` 存 `members(std::list<int> uid)`、`orders(std::vector<Order>)`、并行的 `targetCoordinates/targetEntities`、`priority`、`weapon/armor(ItemCategory)`（`repos/09-goblin-camp/Include/Goblin/Mechanism/Squad.hpp:31-101`）。`Squad::GetOrder(int& orderIndex)` 先 `++orderIndex`，越界回 0，从 `orders[orderIndex]` 返回当前命令（`Source/Mechanism/Squad.cpp:70-75`）；每个成员各自保存 `orderIndex`（`Include/Goblin/Entity/NPC.hpp:123`），实现多命令轮转（如 Guard→Patrol 循环）。
- **补员与装备**：每秒 `Squad::UpdateMembers()` 在人数不足时调 `Game::FindMilitaryRecruit()` 选未入队且当前生命最高的玩家兽人；超员则把尾部成员移出（`Source/Mechanism/Squad.cpp:47-68`；`Source/Util/Game.cpp:2185-2203`）。成员每轮 `Think` 先走 `NPC::GetSquadJob`：若未持主手且小队设了武器类别，从库存找该类物品生成 `FIND→MOVE→TAKE→WIELD`；远程武器则补 Quiver 与最多 20 次弹药 `QUIVER`；未穿甲且设了护甲类别则 `FindNewArmor()`（`Source/Entity/NPC.cpp:1904-1968`）。
- **命令执行**：按 `squad->GetOrder(npc->orderIndex)` 分支（`Source/Entity/NPC.cpp:1970-2011`）：`GUARD` 时远程武器用 `Map::FindRangedAdvantage(target)` 找 ±5 格内带 `RANGEDADVANTAGE` 标签（可由建筑 `passiveStatusEffects` 含 `HIGHGROUND` 自动获得，`Source/Mechanism/Construction.cpp:650-656`）的空格，生成 `MOVE(p)→WAIT(75 tick)`；否则 `MOVENEAR(target)→WAIT(25)`；距目标 <10 时 `npc->run=false` 停止奔跑。`FOLLOW` 生成 `MOVENEAR(targetEntity.Position(), targetEntity)`。**`PATROL` 在 `GetSquadJob` 中没有分支**，落 `default` 返回 false（此为本快照的重要缺口，见 Consequences）。
- **敌对阵营目标机**：`Faction` 存 `goals(vector<FactionGoal>)`、`goalSpecifiers`、`currentGoal`、`activeTime/maxActiveTime`、`friends`、`aggressive/coward`（`Include/Goblin/Mechanism/Faction.hpp:48-125`），来自 `factions.dat` 的 `faction_type`（解析 `Source/Mechanism/Faction.cpp:403-421`，`activeTime` 以月乘 `MONTH_LENGTH`，432-435）。`Faction::FindJob`（`Source/Mechanism/Faction.cpp:203-318`）：若 `activeTime >= maxActiveTime` 生成 `CALMDOWN→FLEEMAP` 撤退；否则按 `goals[currentGoal]`：`FACTIONDESTROY` 从 NPC 朝营地中心沿线找非永久、非墙/工坊建筑生成 `MOVEADJACENT→KILL`；`FACTIONKILL` 生成 `GETANGRY→MOVENEAR(营地中心)`；`FACTIONSTEAL` 从库存找 `goalSpecifiers[currentGoal]` 类别物品 `TAKE→FLEEMAP`，找不到则 `++currentGoal`；`FACTIONPATROL` 在营地或领地外随机点 `MOVENEAR→WAIT(5–20 秒)`。
- **感知与反应**：`NPC::ScanSurroundings` 沿 `LOS_DISTANCE=12` 矩形边界射线扫描，记录 `nearNpcs/adjacentNpcs/nearConstructions/threatLocation/seenFire`，`nearNpcs > 16` 时提前结束（`Source/Entity/NPC.cpp:2928-3012`）；`AnimalReact` 按 `Faction::GetCurrentGoal()` 反应（`NPC.cpp:2115-2190`）。

## Alternatives considered

- **RTS 式选中单位+命令队列** — 最强论据是控制精确、可做复杂阵型；但项目定位是“宏观管理”（`Readme.md:3-5`），且跨 GUI 选中/编队会显著增加 UI 与输入复杂度。项目选择以“小队名+持续订单轮转”做最小军事控制。
- **每个敌对单位独立 AI 状态机** — 最强论据是行为可定制；但每个怪物类型都要写 AI 代码，扩展成本高。项目将敌对行为下沉为数据化的 faction goals。
- **阵营共享任务池/黑板（Faction.jobs）** — 源码保留了 `std::vector<std::weak_ptr<Job>> jobs`（`Faction.hpp:66`）但全仓库未使用；项目当时选择每个成员独立调 `FindJob` 推导目标，[归纳] 是简化取舍，代价是缺乏协同。
- **在 `Squad` 上用独立命令对象/事件回调** — 项目用三并行 `vector` 按索引对齐 + `orderIndex` 轮转（`Squad.hpp:47-49`），实现最短；代价是增删订单需同步维护三个容器。

## Consequences

- **收益**：几乎没有新增系统，仅靠 `Squad` 数据 + `GetSquadJob` 就让 NPC 自动换装、守点、跟随、循环订单；敌对势力只需在 `factions.dat` 写 `goals`/`goalSpecifiers`/`activeTime` 即可产生拆家、偷粮、到点撤退的派系（`Library/gcamp_core/factions.dat`）。
- **代价与已知上限**：`PATROL` 命令在 UI（`Source/User/Interface/SquadsDialog.cpp:71`）存在但 AI 无分支，成员会退化为 `Idle`；`Game::hostileSquadList` 是只序列化从未使用的死字段（`Include/Goblin/Util/Game.hpp:157`；`Game.cpp:2906, 2987`）；`FindJob` 逐成员随机选目标，无共享任务池与协同；`Squad` 目标三数组需同步维护；`WAIT` 以 `Coordinate.x/5` 秒编码（`NPC.cpp:784, 1981, 1989`，源码 TODO）。**重访信号**：需要阵型/协同集火/多小队优先级抢占时，应把 Order 做成带优先级与生命周期的事件，并为枚举值建立 UI 与 AI 的穷举一致性测试。
