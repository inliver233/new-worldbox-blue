# Goblin Camp 专项深挖摘要：作业调度、匹配、经济、缓存与存档

> 配套正文：`DEEP_DIVE_jobs_matching_economy.md`（上，第 0–4 章）与 `DEEP_DIVE_jobs_matching_economy_part2.md`（下，第 5–7 章及附录）。

## 摘要

本专项对上篇与下篇共 7 大子系统做了逐行核实：Job/Task 两级作业与 weak_ptr 前置链、显式预留、1Hz 轮询唤醒与 25Hz 调度；所谓“20×20 匈牙利匹配”实际是 N×N（N=max(≤20 作业, 无上限等待 NPC)）最大权 Kuhn–Munkres；StockManager 以“minimum − quantity”差值驱动伐木、沼铁、桶水、工坊、倾倒五支自动派单，经 Item 生命周期钩子增量计数；25Hz 主循环按 tick/1Hz/概率稀疏分层，CacheTile 靠 changedTiles 脏集在每 tick 末尾刷新，寻路上限 12 线程且超限同步回退；Squad 订单轮转、Faction 目标机与 Events 入侵/移民/迁徙构成军事与事件链；TCODParser 数据驱动下 Mod 按 7 类文件加载、同名覆盖规则不统一；存档为 37 字节头（魔数 GCMP + 格式版本 + 压缩标志 + 保留区）+ Boost binary 载荷 + 可选 zlib(6)，带 10 个类的版本迁移与指针修复阶段。核心链路：NPC::Think 约 5Hz 推进任务；无作业时依次尝试小队订单（GetSquadJob）、阵营目标（FindJob）与 Idle；玩家放置建筑先建 buildJob 与材料 pickup 子作业（Parent+PreReqs），经 Hungarian 匹配与 1Hz 解冻后由 NPC 执行 BUILD/USE；自由物品由约每 5 秒一次的入库扫描进入 StockpileItem，优先级按 TypeQuantity/Minimum 分档，入库后由 ItemAdded 维护 amount/demand，差值 >10 触发跨库再平衡。文末附字段表、常量表（UPS=25、MONTH_LENGTH=6000、attemptMax=5、匹配每类 ≤20、寻路并发 12、生产 100 次 USE、建造 80% 材料损毁、THIRST 15000/HUNGER 36000/WEARY 18000 等）、5 条端到端调用链、可迁移到自研 WorldBox-like 的设计（预留引用计数化、匹配行侧截断与权重归一、生产策略对象化与订单保留、缓存写时标脏与版本校验、寻路线程池、统一 Mod 规范化键与“底稿覆盖”、存档 ID 引用修复阶段）及 44 条证据化避坑清单。

## 10 条核心发现

1. 匹配矩阵不是 20×20：作业侧限 20，等待 NPC 无上限，N=max(jobs,npcs)，最坏每 tick 8 次 O(N³)（`JobManager.cpp:395-411,474-475`）。
2. `Job::Attempts(int)` 写的是 `attemptMax`；`RemoveJob(Action,Coordinate)` 用 `Attempts(0)` 让作业下次必败（`Job.cpp:161-169`；`JobManager.cpp:538`）。
3. 前置链靠 1Hz 轮询 + 反向唤醒推进：无父等待作业每秒把 preReqs 全 `Paused(false)`；工坊队列由 `~Job` 调 `CancelJob(0)` 续杯（`JobManager.cpp:197-207`；`Job.cpp:64-79`）。
4. 死 uid 永留等待向量：`GetNPC` 为空时不 erase，`Kill/RemoveNPC` 不调 `NPCNotWaiting`，`ClearWaitingNpcs` 无调用者（`JobManager.cpp:484-488`；`NPC.cpp:1794-1831`）。
5. 缓存只在 tick 末刷新；`MoveTo/MoveFrom` 不标脏、`WaterNode::Depth` 仅 ≤20 标脏、`CacheTile.npcCount` 是死字段、`operator=` 不写 x/y（`Map.cpp:778-784`；`Tile.cpp:457-509`；`Water.cpp:324-329`）。
6. 寻路每次 new TCODPath，线程数 ≥12 同步回退；`IsPathWalkable` 无锁且空路径返回 true（`NPC.cpp:1726-1755`）。
7. `Random::Generate(N)` 闭区间 [0,N]；`Naturify`、bulk 重算为 1/26，生殖池 1/101/1/126，移民/迁徙 1/45001 与“1/N”意图不符（`Random.cpp:170-183`；`Map.cpp:749`；`Events.cpp:82,89`）。
8. 经济闭环的风险：工坊缺料 `pop_front` 丢单、`Use()` 组件检查只反映最后一种、`FindItemByCategory` 只看格内首个物品、入库优先级 `Minimum` 除零（`Construction.cpp:817-826,379-396`；`Stockpile.cpp:127-128`；`Game.cpp:1413-1414`）。
9. 存档与小队：`WriteUInt` 高半字先写=大端，注释写 little endian 且保留字段比代码少一个 uint16；`Squad::GetOrder` 先自增导致 orders[0] 首轮跳过，UI 把 PATROL 改写成 GUARD（`Serialization.cpp:65-93,183-188`；`Squad.cpp:70-77`；`UI.cpp:810-815`）。
10. Mod 覆盖不一致（Item/Construction 大小写不敏感整结构清零，NPC/Faction 大小写敏感，NatureObject iequals 线性），`UpdateEffectItems` 不清旧映射，`events`/`Job.mapMarkers`/`fireAllowed`/`dumpables` 不落盘（`Item.cpp:315-337,660-678`；`NPC.cpp:2507-2518`；`Job.cpp:396-470`）。
