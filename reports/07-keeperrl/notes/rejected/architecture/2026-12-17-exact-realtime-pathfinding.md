# Agent Note: 实时寻路放弃精确 A*，改用带误差启发式与受限反向搜索

Status: rejected — 实时模式每帧大量生物同时寻路，精确最短路超出帧预算，已改为“次优但更快”的启发式与 ≤15 步反向搜索。

## Problem

`LevelShortestPath` 同时服务回合制玩家（可接受几十毫秒）与实时模式下每个仆从/怪物/任务目标（`Game::updateModel` 每 20ms 预算内要推进尽量多生物，`game.cpp:427-441`）。若对所有寻路都做从目标出发的精确 Dijkstra/A*，在 `360×360` 最大边界（`Level::getMaxBounds()`，`level.cpp:175-177`）且几十上百个生物每回合重新寻路时，CPU 会被寻路吃满。但长距离路径又不能完全放弃质量，否则仆从会绕远路或卡在门口。

## Proposal

曾考虑的方案：让 `ShortestPath::init()` 对每次 `LevelShortestPath` 都执行完整精确搜索，直到找到 `from` 才停止；长度函数直接用真实的 `entryFun` 代价；不设边界裁剪，也不使用多起点反向搜索。这样路径严格最优，实现只有一趟 Dijkstra。

## Alternatives considered

- **次优启发式 + 反向搜索（现行做法）** — 在 `LevelShortestPath::makeShortestPath()` 中，前向长度函数用 `2 * min(from.dist8(to) + 0.01 * from.distD(to), dist1 + dist2)`（`shortest_path.cpp:283-289`），源码注释明确写着 “Use a suboptimal, but faster pathfinding.”（`shortest_path.cpp:290`）；其中 `dist1/dist2` 是到最近传送门的距离，让搜索倾向走传送门。当 `mult != 0`（反向寻路）时：先用 `revShortestLimit = 15` 限制反向搜索半径（`shortest_path.cpp:31`、`shortest_path.cpp:87`、`shortest_path.cpp:159-187`），并把搜索矩形裁剪为起终点外扩 `margin = 15` 的包围盒（`shortest_path.cpp:72`、`shortest_path.cpp:295-300`）。代价是路径不一定最短，但换来了有界搜索空间。
- **流场（Dijkstra flow field）/分层导航** — 对“所有生物去同一个目标/同一片区域”最省，但本作的任务目标高度分散（每个搬运/建造/拾取任务都有不同目标格），且 `ShortestPath` 还要按 `MovementType`（飞行、游泳、可拆墙、可架桥）区分可通行性，预计算流场的内存与失效维护成本高。项目改为在 `Level::getSectors(movement)` 上按 `MovementType` 维护连通分量（`sectors.cpp`、`level.cpp:661-676`），寻路前用 `sectors.contains(v)` 做 O(1) 剪枝。
- **精确 A*（原提案）** — 最优且实现简单；被否的直接证据是代码中为实时场景专门引入的误差启发式、反向搜索半径与包围盒裁剪三件套，以及寻路内多处 `PROFILE_BLOCK("entry fun")`/`"loop body"` 热点打点（`shortest_path.cpp:110-157`）。

## Risks

若重提精确寻路，需要先满足：单次 `LevelShortestPath` 的候选格显著减少（例如分层抽象或目标缓存），或拥有独立寻路线程池与确定性排序；否则在实时高倍速（`getGameSpeed() = 0.06`）加大量仆从时，帧预算会被撑爆。另一个遗留风险是 `ShortestPath` 使用文件级静态 `distanceTable` 与 `navigationCostCache`（`shortest_path.cpp:56-57`），构造时 `clear()` 计数器，因此它不可重入、不可并发——任何“多线程寻路”的改造都必须先移除这两张全局表。
