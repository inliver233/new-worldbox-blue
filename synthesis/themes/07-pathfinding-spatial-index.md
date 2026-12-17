# 专题 07：寻路、空间索引与影响图

> 专题定位：为《新世界盒》的“移动与查询层”定选型、定参数、定接口——在 1024² 瓦片（32×32 分块 SoA）、万级个体、10 tick/s、单步 4 ms 预算下，给出空间索引、分层寻路（区域/分区 → A* → 流场）、路径请求调度、缓存失效与影响图的统一方案。 | 核心相关项目：06-rim-rs、07-keeperrl、08-dwarfcorp、12-mindustry、13-widelands、14-space-station-14、18-cataclysm-dda、19-citybound、09-goblin-camp、01-ashfolk；旁证：24-alien、25-fantasy-map-generator、03-worlds、16-veloren、10-project-porcupine、11-porcupine-fork、17-project-alice、35-dfhack、36-df-structures、15-ss14-docs、05-stella-dei、26-worldengine | 置信度：高（回查 22 份 REPORT/DEEP_DIVE 与 2 份蓝图研究；核验 60+ 条源码锚点，并修正 1 处二手报告常量错误；影响图部分覆盖薄弱，标记为中低置信）。预算口径按 `synthesis/blueprint/CONTRACTS-R0.md` v0.2（〔R0:C-04/STG-4〕、〔R0:C-04/STG-4U〕、〔R0:C-04/STG-4P〕、〔R0:C-04/GATE-08〕、〔R0:C-04/DEG-03〕、〔R0:C-04/DEG-04〕）与 `PERF_BUDGET.md` §3.3/§3.4；原型实测见 `prototype-results.md` §sim-core 与 `evidence-ledger.md` v1.1（EV-P07…P12）。

## 一句话结论

首版用 8×8 空间桶 CSR + 32×32 分区连通 + 分帧 A*（384/2048）+ 共享目标流场 + 统一请求队列与降级梯；不引入 JPS/D* Lite/重库 HPA*，影响图只做打分与避让、不进寻路代价。

## 执行摘要（≤600 字）

项目群在寻路与空间索引上高度收敛：**没有一个大项目用“全图精确 A*”撑场面**。`01-ashfolk` 用“40 m 区域图 CSR → 区域 A* → 格 A* → LOS 拉直”；`11-porcupine-fork`/`10-project-porcupine` 用“房间图粗寻路 → 单格 A*”；`12-mindustry` 用“12×12 簇 HPA* + 直线 raycast 快路径”服务受控单位、用“反向流场 + 发布式完成副本”服务 AI 群体；`16-veloren` 用 `Astar::poll` 把一次搜索切成多帧并返回 `Pending/Exhausted`；`14-space-station-14` 把路径请求批处理为“每 tick ≤256 个、3 ms 软截止、超时保留 `Continuing`”；`07-keeperrl` 直接注明“次优但更快”（`shortest_path.cpp:290`）。反例同样清晰：`06-rim-rs` 对每个工作候选各跑一次 A*（`work.rs:211`）、改一格就重建整张 `PathGrid`；`12-mindustry` 的 `ControlPathfinder.fields` 被主线程读、寻路线程写（源码注释“very dangerous usage”，`ControlPathfinder.java:126-130`）；`09-goblin-camp` 寻路线程非池化、超过 12 个就退回主线程同步执行（`NPC.cpp:1740`）。

共识七条：① 空间索引用“网格桶 + 位图 + 占用表”分层，四叉树/BVH 只留给物理宽相位与非均匀几何（`14` 的 `DynamicTree`、`12` 的 `QuadTree`）；② 寻路必须分层并设**快路径**（相邻、直线 LOS、缓存命中）；③ 请求必须**有预算、可分帧、可取消、每实体在途 ≤1**；④ 流场只服务“同一目标集合的群体”，遵循**发布式并发**，后台写、前台只读完成副本；⑤ 动态障碍按 **revision 分区懒重算**，把地图修订、临时阻断、个人知识三类失效源分开；⑥ 寻路代价与排序**全整数、固定邻居序、全序 tie-break**，派生缓存不入档、读档重建；⑦ 影响图/势场用粗格 i16 双缓冲，仅做威胁打分与 12 方向 Context Steering 的 Danger 输入，不替代 `PassGrid`。

最大分歧在 G08 的“精确 vs 近似/预算化”及延伸出的“后台线程 vs 同模拟线程分帧”。裁决：**同模拟线程跨 tick 分帧 + 发布式只读**为默认；`rayon` 只允许在只读输入、分区私有缓冲内并行。对《新世界盒》的首要行动：新增 `wb_path` crate，把 `PassGrid` 契约、空间桶、分区连通、`AStar::poll`、流场发布器、`PathQueue` 与 `BlockedReason` 一次立起来；`prototype/sim-core` 已完成 3 次实测并落盘（`synthesis/blueprint/prototype-results.md` §sim-core；`evidence-ledger.md` v1.1 EV-P07…P12）：空间哈希 10 万点构建 3.29 ms、半径查询 1.03–1.11 µs/次（EV-P07/P08），A* 短距 median 8.6 µs、长距 381 µs（EV-P10/P11），流场 256² BFS 建场 1.96 ms（EV-P12）；生产 8×8 CSR、分层长途与 Dijkstra 流场仍 `[待验证]`。预算以 `CONTRACTS-R0.md` v0.2 为唯一权威：规划阶段 4 见 〔R0:C-04/STG-4〕（4u 0.30 + 4p 0.50 峰值口径，常规 0.50 = 0.20 + 0.30），PathQueue 的 1.0 ms/tick P95 为峰值上限/硬守卫（〔R0:C-04/STG-4P〕、〔R0:C-04/GATE-08〕、§4.2.1 GAP-P17 关闭口径）。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 06-rim-rs | 4 叉堆 A*、12×12 `Regions`+Portal+两种 flood、房间温度、无空间索引 | 强 | `06-rim-rs:crates/rimworld_sim/src/path.rs:14,71,218,350-355`；`region.rs:22,152,202,442`；`work.rs:211,486` | 精确复刻路线：整数代价、固定邻居序、重开余量、octile 启发；区域 BFS 替全图；每候选 A* 与整图重建是反例 |
| 07-keeperrl | 按 `MovementType` 的扇区并查集增删、误差启发式 A*+反向 15 步+15 格裁剪、四象限 FOV、`CreatureBucketMap` | 强 | `07-keeperrl:shortest_path.cpp:31,33,72,256,290`；`position.cpp:1158`；`sectors.cpp:38,98`；`field_of_view.cpp:53-70` | “次优但更快”显式成文；扇区随可通行变化增量维护；寻路状态内嵌节点 + 版本号 O(1) 清空 |
| 08-dwarfcorp | 体素 3×3×3 邻接、能力表 15 种 `MoveType`、加权可取消 A*、`PlanService` 线程池、传送门用局部 `OctTreeNode` | 强 | `08-dwarfcorp:DwarfCorp/Tools/Planning/AStarPlanner.cs:343,352`；`PlanService.cs:75,96`；`Components/AI/MoveType.cs:9`；`CreatureMovement.cs:23` | 能力表驱动移动类型；`f=g'+w*(h+100)` 加权；`MaxExpansions` 上限与每 10 次扩展检查取消 |
| 12-mindustry | 流场后台线程 + `completeWeights` 发布、HPA* 12×12 簇 + raycast、`EntityGroup` 四叉树/`IntMap`、`TilePre/Change` 双事件 | 强 | `12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,28,111,217,341,545`；`ControlPathfinder.java:82,84,88,126-130`；`entities/EntityGroup.java:54,58` | 流场供 AI 群体、HPA* 供受控单位；主线程读后台写 `LongMap` 是反例；流场预算源码为 **8 ms/60 Hz**（报告误作 12 ms） |
| 13-widelands | `CookiePriorityQueue`+cycle/cookie、寻路状态内嵌节点、多源 `RouteAStar`、方向序交替、`kPathfinding` 全局锁、经济延迟分裂 | 强 | `13-widelands:src/economy/routeastar.h:67,106-125,193`；`src/logic/pathfield.h:45,74`；`src/logic/map.cc:1105,2076` | 内嵌状态免哈希表但同经济不可并发两场寻路；代价整数化 `BASE*(2D+Δ)/(2D)`；合并即时、分裂延迟 200 ms |
| 14-space-station-14 | 16 瓦片区块可达多边形 + `PathPortal`、`DirtyChunk`、256 请求/3 ms/`Parallel.For`、`EntityLookupSystem` 复用 `DynamicTree` | 强 | `14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71,78,118,123,227`；`RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:73,237` | 软截止 + `Continuing` 保留未完成请求；空间查询与物理宽相位共用同一批树 |
| 18-cataclysm-dda | 直线快路径、`pad=16` 包围盒 A*、楼梯跨 Z、21 层 Z 与 `level_cache`、horde 代理、气味场 | 中 | `18-cataclysm-dda:src/pathfinding.cpp:252,533,560,652`；`src/scent_map.cpp:59,81`；`src/horde_map.h:39-51` | 包围盒过小被作者自嘲“Should be much bigger”；多 Z 层内存约 32 MiB 作反面；气味场无风、千回合停更 |
| 19-citybound | `Link` trait 分布式 landmark 路由（3 跳传播）、`routing_timeout=15`、`forget_routes` 反向清理、无空间索引 | 中 | `19-citybound:cb_simulation/src/transport/pathfinding/mod.rs:13,53,136,203` | 去中心化地标路由适合低速路网与拓扑变更；收敛靠消息、无网格索引 |
| 09-goblin-camp | `CacheTile` 脏缓存 + `shared_mutex`、`CalculateFlow` 流向场、寻路线程上限 12 且非池化 | 中 | `09-goblin-camp:Source/Eden/Map.cpp:510,778-779`；`Include/Goblin/Eden/Map.hpp:42,48,206`；`Source/Entity/NPC.cpp:1740` | 只读快照 + 脏集批量同步值得抄；线程非池化、超限同步回退到主线程是坑 |
| 01-ashfolk | 40 m 区域图 CSR + 连通分量、区域 A*→格 A*→LOS 拉直、7 向偏转 steering、50 tick 节流重建 | 强 | `01-ashfolk:src/simulation/agents/land-areas.ts:13,23,24,44,111,499` | 两级寻路 + 拉直 + “值不值得走”估算；水位变化会触发全量重建 |
| 24-alien | 无寻路；`ObjectGrid` 整数格单链（≤10 跳）、`OccupancyGrid` 8×8 位 + 32×32 粗块、`DensityGrid` 8×8 | 中 | `24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:62-63,134`；`OccupancyGrid.cuh:11,24-29` | 每 tick 重建换 O(1) 邻域查询；粗层位图跳过空区；链深 10 与 8 位计数是隐含上限 |
| 25-fantasy-map-generator | `FlatQueue` Dijkstra（无启发）、Urquhart 图（Delaunay 删最长边）、d3 `quadtree`、独立战斗 A* | 中 | `25-fantasy-map-generator:src/utils/path-utils.ts:340,350`；`src/model/economy/routes-generator.ts:283,286,424`；`markets-generator.ts:138` | 生成期路网：`URQUHART` 骨架 + 代价寻路 + “已有连接打折”实现自然并线 |
| 03-worlds | 区域 4 邻域 BFS、`Territory` 增量边界与封闭地块维护 | 弱 | `03-worlds:Assets/Scripts/WorldEngine/Territory.cs:39,44,166,235,250` | 先删后加三遍更新；领土边界增量维护，非每格重算 |
| 16-veloren | `Astar::poll` 分帧、`PathResult::{Path,Exhausted,Pending,None}`、体素 A* 四档预算、站点内/站间两级、`RegionMap` 512 | 强 | `16-veloren:common/src/astar.rs:47,158`；`common/src/path.rs:1035`；`rtsim/src/rule/npc_ai/movement.rs:5,102`；`common/src/region.rs:62-64` | 分帧续跑与档位预算（250/400/500/750 次/帧）；`closest_node` 保证失败也返回最接近路径 |
| 10-project-porcupine | 房间图 + 瓦片图两级寻路、Goal/Heuristic 委托、`Cache.cs` LRU 未接入 | 中 | `10-project-porcupine:Assets/Scripts/Pathfinding/Pathfinder.cs:82,126` | 先房间图后单格 A*，失败退 Dijkstra；20 条 LRU 缓存全库无调用点 |
| 11-porcupine-fork | `Path_RoomGraph`/`Path_TileGraph`/`Path_AStar`、`maxPathTime` 早停、局部重建 | 中 | `11-porcupine-fork:Assets/Scripts/Pathfinding/Path_AStar.cs:29`；`Path_RoomGraph.cs:12`；`Path_TileGraph.cs:88` | 跨房寻路降到极小图；`maxPathTime` 早停；单格图按瓦片变动局部重建 |
| 17-project-alice | 省邻接图模板 A*（`HeuristicModifier` 0.25–1.0）、`thread_local` 缓冲、连通域洪水、多源 Dijkstra | 中 | `17-project-alice:src/provinces/province_templates.hpp:165,174,197,200,294` | 大战略层无连续坐标，全走省图；同一算法按用途选启发系数 |
| 35-dfhack / 36-df-structures | `MapCache` 脏位写时缓存、块内 `path_cost/path_tag/walkable` 缓存、80,000 定长堆、`reindex_pathfinding` | 中 | `35-dfhack:library/modules/Maps.cpp:1078,1111`；`library/include/modules/MapCache.h:332-336`；`library/modules/MapCache.cpp:1354`；`36-df-structures:df.block.xml:276-299`；`df.world.xml:184,717` | 地图变更后由引擎重建块级寻路缓存；固定容量堆与显式重算标志可借鉴 |
| 05-stella-dei | 无空间索引，`getNearestPointTo` O(N) 线性扫 | 弱 | `05-stella-dei:src/simulation/planet.zig:667-679` | 源码自注 `TODO: add a BSP`；实体层缺空间索引是反例 |
| 26-worldengine | 朴素 A*（`_get_best_open_node` 线性扫）+ 10,000 节点上限 | 弱 | `26-worldengine:worldengine/astar.py:65,128` | 生成期河流 A* 的性能陷阱，不可作运行时参照 |
| 15-ss14-docs | 4×4 面包屑合并多边形图（约 0.45 s 刷新）、Context Steering 12 方向 Interest−Danger、Portal | 中（文档） | `15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:113-114,128,132-133,138` | 局部避障用方向数组而非寻路；图更新昂贵所以低频 |
| 原型 `prototype/sim-core` | 256² A*（二叉堆+懒删除+epoch/stamp）、单目标 8 邻 BFS 流场、均匀网格空间哈希（10 万点）；已跑 3 次实测 | 强（实测 EV-P07…P12） | `prototype/sim-core/src/path.rs:16,132,151,273,292`；`spatial.rs:24,51,90`；`synthesis/blueprint/prototype-results.md:35-42`；`synthesis/blueprint/evidence-ledger.md:411-416` | 空间哈希 10 万点 3.29 ms、查询 1.03–1.11 µs（EV-P07/P08）；A* 短 median 8.6 µs/p95 27.8 µs、长 median 381 µs（EV-P10/P11）；流场 256² 建场 1.96 ms（EV-P12）；仅 256²/开发机口径，CSR 与分层长途 `[待验证]` |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。`Txx` 为术语表编号；`SA-xx` 为蓝图研究稿 `research-sim-ai-pathfinding-perf.md` §4.11 对草案 09 章的修订建议编号。

**C1（分层三段式：直线快路径 → 局部 A* → 区域/分区/流场 + 细化 + 拉直）**
- 结论：任何大地图寻路都先回答“能不能直达/值不值得走”，再用分层图把长搜索压到局部。
- 机制：`01-ashfolk` 的 `findPath` 先 `isClear` 沿线段逐格检查 `Passage.Ground`（桥面按 0.5 m 采样），可走直接返回单点；否则区域级 A*（40 m area 图）→ 逐段格级 A*（8 邻域 + 溪跳边，octile 启发）→ `#straighten`（前视 32 点拉直），`SNAP_RADIUS=120` 把端点吸到最近可走点；`isWithinWalk` 用区域路径估长，要求 `≤ 直线×1.5 + 80 m` 才值得走（`01-ashfolk:src/simulation/agents/land-areas.ts:13,23,24,111,499`）。`10/11-porcupine` 先房间图粗寻路定位目标房间与出口，再做单格 A*；房间图失败退 Dijkstra（`10-project-porcupine:Assets/Scripts/Pathfinding/Pathfinder.cs:82,126`）。`12-mindustry` 的 `ControlPathfinder` 先做直线 `raycast`，能直达就返回（报告 §4 `ControlPathfinder.java:1174-1192`）。`07-keeperrl` 对“带撤离/架桥能力”的移动，用“精确搜到目标附近 15 步 + 反向搜回起点 + 15 格裁剪包围盒”的次优策略（`07-keeperrl:shortest_path.cpp:31,72,256,290`）。`16-veloren` 把离屏移动拆成“站点内 tile A*（1000 次迭代）”与“站点图 A*（250 次迭代）”两级，无路退直线（`16-veloren:rtsim/src/rule/npc_ai/movement.rs:5,102`）。
- 为什么：大多数查询是短程或 LOS 可达，真正需要跨图搜索的是少数；一次区域/房间级搜索的节点数比全图格搜索低 2–3 个数量级（Ashfolk 区域图约数千节点 vs 640² 格）。
- 代价：多套代码路径与“近似不保证全局最优”的语义；段与段的衔接（桥头/门/出口）必须形成合法边，否则“段内可达、段间不可达”；端点吸附可能把目标吸到玩家没有预期的位置。
- 适用条件：地图 ≥ 256² 且有 >100 个移动体；小于 128²、<50 个实体时单层 A* 足够。

**C2（A* 实现细节决定可复现性：整数代价、固定邻居序、全序 tie-break、epoch/stamp、重开余量）**
- 结论：寻路不是“写个 A*”而是“写下确定的 A*”；堆实现、邻居顺序、同分比较、清空方式都要固化成契约。
- 机制：`06-rim-rs` 用 `IMPASSABLE=10_000` 作不可走哨兵，`can_step` 对角步要求两条正交侧格可走且非 full-fill 建筑，邻接顺序固定 N,S,E,W,NE,SE,SW,NW，4 叉堆 `Frontier`，启发式 `((dx+dz) - 0.58579004*min(dx,dz))*13*strength`，关闭节点仅在 `g + ceil(card*0.8) < 旧g` 时重开（`06-rim-rs:crates/rimworld_sim/src/path.rs:14,71,218,350-355`）。`13-widelands` 用 `CookiePriorityQueue` 的 cookie 做 decrease-key，`cycle` 时间戳免征清空，并在相邻格遍历时按棋盘奇偶交替方向序以抵消偏置（`13-widelands:src/logic/pathfield.h:45`；报告 §3 `map.cc:2334-2339`）。`07-keeperrl` 的 `DistanceTable` 用版本号 `dirty` O(1) 复位（`07-keeperrl:shortest_path.cpp:33`）；`17-project-alice` 用 `static thread_local` 开表 + `tagged_vector` 每省缓存（`17-project-alice:src/provinces/province_templates.hpp:197,200`）。原型 `prototype/sim-core/src/path.rs:132,151` 已实现“二叉堆 + 懒删除 + epoch/stamp + `Node{f,g,cell}` 全序（f 小优先、同 f 取 g 大、再 cell 升序）”。
- 为什么：`HashMap` 迭代序、堆内相等元素的出堆序、`f32` 启发舍入都会让同种子两次运行出现分叉，直接破坏回放、校验和与多人锁步；`stamp/epoch` 避免每次搜索 O(area) 清零，是高频短路径能跑起来的前提（`06-rim-rs` 每次 `Vec<Node>` 按面积分配正是其慢点，见 REPORT §4.5）。
- 代价：4 叉堆/桶队列比二叉堆多占常量；重开余量会让搜索多展开一些节点；`epoch` 回绕需清零（原型 `epoch.wrapping_add(1)` 后判 0 清零）。
- 适用条件：所有需要确定性回放或状态哈希的寻路路径；视觉预览/编辑器可另走近似路径。

**C3（路径请求队列：优先级分桶、预算/分帧、可取消、每实体在途 ≤1、失败退避）**
- 结论：单个请求永远不允许“搜到出结果为止”；搜索是可暂停的状态机，由队列按预算调度。
- 机制：`16-veloren` 的 `Astar::poll(iters, ...)` 每次只展开 `iters` 个节点，受 `max_iters`/`max_cost` 约束，返回 `Path/Exhausted/Pending/None`；`find_path` 按 `PathLength` 给 `max_iters = 500/5,000/25,000/75,000`、每帧 `250/400/500/750` 次展开（`16-veloren:common/src/astar.rs:47,158`；`common/src/path.rs:1035`），起点变化超 2 格才重置搜索（报告 §15.6）。`14-space-station-14` 每 tick 最多处理 `PathTickLimit=256` 个请求、`PathTime=3 ms` 软截止，超时结果标 `Continuing` 留到下 tick，结果数组走 `ArrayPool` 复用（`14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71,78,114-123`）。`08-dwarfcorp` 的 `AStarPlanner` 每 10 次扩展调一次 `continueFunc`，超 `MaxExpansions` 返回 `MaxExpansionsReached`；`PlanService` 用 `GameSettings.Current.NumPathingThreads`（报告称 2）的工作池，请求携带订阅者，取消检查时校验订阅者仍有效（`08-dwarfcorp:DwarfCorp/Tools/Planning/AStarPlanner.cs:352`；`PlanService.cs:75,96`）。`09-goblin-camp` 用全局 `pathingThreadCount<12` 限制并发，超出即同步在主线程跑（`09-goblin-camp:Source/Entity/NPC.cpp:1736-1746`）——这是反例，证明“有上限但不排队”会把延迟转成卡帧。
- 为什么：请求到达是突发性的（迁徙/袭击/出炉一批工作），预算与分帧把尖峰摊平；可取消避免“目标已变/实体已死仍在搜”的浪费；`Pending` 与 `No` 必须区分，否则会把“没搜完”当成“不可达”。
- 代价：路径结果延迟若干 tick，需求方需处理“在路上”状态并在提交时复核第一步；搜索状态需常驻（每个在途请求一份 open/closed），内存与簿记成本上升。
- 适用条件：所有运行时寻路；只对“每 tick 必须立即出结果”的极少数紧急（逃跑/被击退）允许小预算同步搜索或直接局部避障。

**C4（流场只服务共享目标群体，发布式并发，按目标集缓存与节流）**
- 结论：同一目标集合、同一通行剖面、同一层的大批单位，用一张反向流场共享；不要为每个单位保留搜索状态。
- 机制：`12-mindustry` 的 `Pathfinder` 以 `cache[team][costType][fieldType]` 缓存流场（`Pathfinder.java:98,217`），守护线程以 `updateFPS=60`、每场 `maxUpdate=8 ms` 预算推进前沿（`Pathfinder.java:26,28,341`），完成时 `System.arraycopy(path.weights, 0, path.completeWeights, ...)`，主线程 `getTargetTile` 只读 `hasComplete ? completeWeights : weights` 并在 8 邻域里挑 `cost + avoidance` 最小的可走格（`Pathfinder.java:382,407,414-428,545`）；`needsRefresh` 合并到 100 ms 节流（`Pathfinder.java:111,191`）。`09-goblin-camp` 一张 `flow` 方向场统一水扩散、污物传播与河中物品漂移（`Source/Eden/Map.cpp:510`），`prototype/sim-core/src/path.rs:273,292` 用 8 邻 BFS 构建 `dist/next` 并用 `next` 方向字节回溯。
- 为什么：群体寻路时查询成本从“每单位 O(搜索)”降到“每步 O(1)/O(8)”；反向 Dijkstra 从多个目标同时起算，天然支持“任意一个回营点/水源”。
- 代价：流场内存约 `4 B dist + 1 B next` 每格（256² 约 320 KB/场，1024² 约 5 MB/场），只覆盖构建区域；地图变更即失效；多目标/多剖面会让缓存数爆炸（Mindustry 是 `256×maxCosts×maxFields` 的硬编码三维数组，见避坑）；主线程读、后台写同一数组会造成撕裂（Mindustry `ControlPathfinder.fields` 反例）。
- 适用条件：存在“多单位→同一目标集合”（回城、取水、觅食、集结、逃难、聚落间商路）；目标稀疏或几乎每个单位目标不同时不要用流场。

**C5（连通分量与区域：分区内 BFS + Portal 粗图，或按通行剖面增量维护的扇区）**
- 结论：可达性判定（`canReach`）与“跨区粗路径”应建立在连通分量/区域图上，而不是每问一次 A*。
- 机制：`06-rim-rs` 把地图按 `REGION_SIZE=12` 切块，块内按 `RegionType`（Normal/Portal/ImpassableFreeAir）做 4 连通 `flood`，生成 `Regions{grid, regions, links, room_of, component_of}`，门是单格 Portal region，`traverse` 带 `max_regions` 上限的 BFS 可剪枝早停（`06-rim-rs:crates/rimworld_sim/src/region.rs:22,152,202,442`）；工作搜索用 `thing_regions` 登记到区域、`closest_thing_reachable` 做 30 区域内的 BFS（`work.rs:486`）。`12-mindustry` 的 HPA* 以 `clusterSize=12` 切簇，后台线程 `updateFPS=30`、`maxUpdate=12 ms` 重算簇内边/簇间连接，1 秒一次失效检查（`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:82,84,85,88`）。`01-ashfolk` 在 40 m 块内 flood 出 area，再用正向 4 邻域 + 溪跳 + 桥生成 CSR 边表，`#findRegions` 做连通分量（`01-ashfolk:src/simulation/agents/land-areas.ts:111-112,499`）。`07-keeperrl` 为每个 `MovementType` 维持一张 `Table<SectorId>`，`Sectors::add` 合并相邻扇区、`remove` 时 `getDisjoint` BFS 把分裂出的连通块重新编号（`07-keeperrl:sectors.cpp:38,98`）；`03-worlds` 的 `Territory` 用 `SetCellToAdd/SetCellToRemove/AddCells/RemoveCells` 增量维护边界与被包围地块（`03-worlds:Assets/Scripts/WorldEngine/Territory.cs:166,235,250`）。
- 为什么：连通分量是 O(1) 的可达性答案，也是粗图节点；区域 BFS 可以先筛掉 95% 的候选工作/目标，避免“每候选一次 A*”。
- 代价：任何可通行变化都要更新区域/分量；按 `MovementType` 乘层数后内存与更新时间翻倍（KeeperRL 的 `updateConnectivity` 要遍历所有已有扇区做 `add/remove`，见其报告 §8.4 的线性扫描热点）；Portal 边的代价与容量要保守估计，否则粗路径看似可达、细化时失败。
- 适用条件：地图有明确可通行分区、且地形编辑/建筑放置频繁；若通行性几乎不变（纯静态地图），可只在生成后算一次。

**C6（动态障碍与缓存失效：revision 驱动懒重算 + 三类失效源分离 + 逐段复核）**
- 结论：缓存必须有明确失效键；地图修订、临时阻断、个人知识不能混成一个“脏”布尔。
- 机制：`06-rim-rs` 任何建筑/植物/物品变化都 `refresh_path_grid()` 重建整张 `PathGrid`，只有可走性变化才 `rebuild_regions()` 并重映射房间温度（REPORT §4.5/§(6)）；`14-space-station-14` 以 16 瓦片区块为单位，实体/门/传送门变化只 `DirtyChunk`，查询时重建脏区块可达多边形（`PathfindingSystem.cs:227`）；`12-mindustry` 用 `TilePreChangeEvent/TileChangeEvent` 双事件驱动 `Pathfinder` 位图、`ControlPathfinder` 簇、`BlockIndexer` 与渲染缓存，并把流场刷新节流到 100 ms（`Pathfinder.java:111,191`）；`16-veloren` 的 `Astar` 在起点变化超过 2 格时重置搜索（报告 §15.6）；`35-dfhack` 的 `MapCache` 把一次工具操作中的区块压平成 16×16 本地数组，只在 5 个脏位（`dirty_designations/tiles/veins/temperatures/occupancies`）标记，`WriteAll()` 时统一回写并清理 DF 已失效的设计任务（`35-dfhack:library/include/modules/MapCache.h:332-336`；`library/modules/MapCache.cpp:1354`）；`36-df-structures` 的 `map_block` 自带 `path_cost/path_tag/walkable/map_edge_distance`，由引擎在地图变化后重建，另有全局 `world.reindex_pathfinding` 强制重算（`36-df-structures:df.block.xml:276-299`；`df.world.xml:717`）。草案 09 §8 的 `FlowKey = hash(goal_set_hash, profile_id, layer, blockers_hash, region, min_chunk_rev)` 与研究稿 §4.7 的“三类失效源分离”是同一思想。
- 为什么：整图重建的代价与“改动量”无关（`06-rim-rs` 改一格也 O(area)，`12-mindustry` 源码注释“this is super slow and forces a refresh for every tile changed”）；把临时阻断（火场、敌对单位、施工区）从地图修订号中分离后，普通建造不会让所有流场/路线失效。
- 代价：多版本号与哈希需要统一维护；`Blockers` 变化同样要触发哈希变化，否则单位会“走进火里”；分段/分区重建有边界相邻效应（改 A 区可通行会影响 B 区的门户）。
- 适用条件：有玩家/神力实时改地形、建筑、火灾的沙盒；纯 AI 只读地形时无需如此细。

**C7（空间索引：网格桶 CSR + 存在位图 + 每格占用表为主线；四叉树/BVH 只给物理宽相位与非均匀点集）**
- 结论：对规则瓦片世界，按层网格桶比四叉树简单、缓存友好、迭代序稳定；四叉树的价值在“几何体大小差异大、需要碰撞宽相位”的地方。
- 机制：`12-mindustry` 的 `EntityGroup` 在 `spatial=true` 时建 `QuadTree`、`mapping=true` 时建 `IntMap`（`12-mindustry:core/src/mindustry/entities/EntityGroup.java:54,58`），物理进程每轮 `tree.fill(bodies)` 重建四叉树（报告 §2.4）；`14-space-station-14` 的 `EntityLookupSystem` 复用物理宽相位的静态/动态/无碰撞 `DynamicTree`，查询与碰撞共享同一批树（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:73,237`）；`24-alien` 用整数格单链（每格最多 10 跳）、8×8 位瓦片 + 32×32 粗块位图、8×8 密度槽，每 tick 重建三张索引换 O(1) 邻域查询（`24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:62-63,134`；`OccupancyGrid.cuh:11,24-29`）；`25-fantasy-map-generator` 用 d3 `quadtree` 做市场中心选址与 `findClosest`（`25-fantasy-map-generator:src/model/economy/markets-generator.ts:138`）；原型用均匀网格 + `FxHashMap` 桶做 10 万点半径查询（`prototype/sim-core/src/spatial.rs:24,51,90`）。
- 为什么：规则网格的桶坐标是除法/移位，CSR 构建是 O(n) 计数排序，桶内按 ID 升序可保证确定性；位图让“整块空/块内有无实体”O(1) 跳过；四叉树在实体大小差异大时才省比较次数，但动态更新与遍历序更复杂。
- 代价：桶边长要按查询半径与实体密度调（8 格桶配 1024² = 128×128 桶；查询半径 > 桶边时要扫 (2r/B+1)² 个桶）；覆盖层（delta/gone）在大量移动后会膨胀，需要重建阈值（研究稿建议 `> live/4` 时重建）；稠密网格在超大地图与稀疏层上浪费（可按层/块稀疏分配）。
- 适用条件：规则瓦片地图的实体存在查询、半径查询、工作/目标候选查询；物理碰撞（若自研做动量/抛射）与多边形几何查询另用 BVH/四叉树。

**C8（多 Z 层与移动类型：能力表 `Profile` 统一，层枚举 + 显式 `Transfer`，不铺满 3D 网格）**
- 结论：多 Z 层用“少量具名层 + 每层 2D 网格 + 显式换层动作”，3D 体素只在真正可挖可建的三维世界才做；移动类型差异放进数据化的能力表。
- 机制：`08-dwarfcorp` 的 `MoveType` 有 15 种（Walk/Jump/HighJump/Climb/Swim/Fall/Fly/DestroyObject/ClimbWalls/EnterVehicle/RideVehicle/ExitVehicle/RideElevator/Teleport/Dig），每个生物用 `Actions: Dictionary<MoveType, ActionStats>` 的 `CanMove/Cost/Speed` 生成 3×3×3 邻域边（`08-dwarfcorp:DwarfCorp/Components/AI/MoveType.cs:9`；`CreatureMovement.cs:23,321`）；`16-veloren` 在 3D 体素上用 `Node{pos,last_dir,last_dir_count}` 与 9 方向（含转向/跳跃惩罚）做分帧 A*（报告 §15.6）；`07-keeperrl` 为每个 `MovementType` 单独维护扇区，并在入口函数里叠加“可拆墙 `1+strength/10`、可架桥且非己方地面 10、同扇区有生物 5.0”等能力代价（`07-keeperrl:position.cpp:1158`）；`10/11-porcupine` 用 `Tile[,,]` 深 5 层，只有上下层目标为 `Empty` 才可垂直通行；`18-cataclysm-dda` 的全 21 层 Z 网格与每层 `level_cache` 是反面规模（REPORT §6.1，约 32 MiB 量级）。
- 为什么：能力表把“谁能走什么”从寻路代码里剥离，新增物种只需填表；层枚举保留了飞行/游泳/洞穴的表达力，却不让每层都成为完整搜索空间；换层是离散事件，便于触发动画/依赖（船、梯、门）。
- 代价：跨层边（传送门、梯子、上下船）需要显式动作与额外状态；跳跃/爬墙/挖掘会引入“暂时不可站”或“执行后改地形”的边（DwarfCorp 的 Dig 邻接已注释、改为任务，避免寻路直接改世界）；3D 体素 A* 的分支因子 9–27，预算要按档位放大（Veloren 50 万到 7.5 万次迭代）。
- 适用条件：2D 俯视 + 少量层（地面/水面/地下/空中）的《新世界盒》直接采用层枚举；若未来做真 3D 体素殖民地，再按体素分块复用 `Astar::poll` 与能力表。

**C9（影响图/势场：粗格 i16 双缓冲，来源事件写入，只做打分与局部避让）**
- 结论：影响图是“AI 读数的地图层”，用来回答“这里危不危险、值不值得去”；不是寻路代价的替代品，也不替代 `PassGrid`。
- 机制：`12-mindustry` 的 `AvoidanceProcess` 用两个 `int[]` 缓冲区 + `volatile boolean swap` 在后台算单位避让势场后整块替换（REPORT §2.4）；`15-ss14-docs` 的 Context Steering 围绕 NPC 取 12 个方向，每方向维护 `Interest` 与 `Danger` 数组，`Danger` 从 `Interest` 扣除后决定移动方向（`15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:113-114`）；`18-cataclysm-dda` 的 `scent_map` 是 3×3 两次求和扩散的定点场，无风向平流，玩家长时间不动即停更（`18-cataclysm-dda:src/scent_map.cpp:59,81`；REPORT §3.6）；`20-powder-toy` 用 `CELL=4` 粗格承载压力/风速/环境热；`24-alien` 用 8×8 `DensityGrid` 按颜色计数能量密度供传感器 O(1) 查询。
- 为什么：粗格把逐格梯度成本降 16 倍，查询 O(1)；把威胁与吸引力从“逐格寻路代价”中分离后，寻路只看地形/建筑（稳定、可缓存），AI 效用只看威胁/机会（短期、可廉价更新）。
- 代价：**项目群无完整 AI 影响图实现**（见覆盖缺口），衰减率、扩散核、量化范围都需自研调参；`i16` 需为不同来源设不同缩放与上限，防止叠加溢出；影响图若不随火/单位/领地事件更新就会“过期误导”。
- 适用条件：存在龙/巨兽/火灾/洪水/战斗/领地等“区域危险或吸引”时；只有两三个兵种且无范围威胁时可先用简单距离打分。

**C10（确定性：全整数代价、固定序、稳定容器、派生缓存不入档）**
- 结论：寻路结果必须只由“地形/建筑/能力/起点终点/确定性 blocked 集”决定，与线程数、遍历顺序、哈希种子无关。
- 机制：Widelands `calc_cost` 用 `BASE_COST_PER_FIELD*(2*SLOPE_COST_DIVISOR + calc_cost_d(slope) - CALC_COST_D(0))/(...)` 的整数式（`13-widelands:src/logic/map.cc:2076`）；`06-rim-rs` 的 `PathGrid`、`Regions` 是派生缓存，不入档，读档后重建（REPORT §(8)）；`17-project-alice` 的 `make_path_to_prov` 每次 `memset` 清零 `thread_local` 容器以免跨次污染（`17-project-alice:src/provinces/province_templates.hpp:197-203`）；`01-ashfolk`/`16-veloren` 寻路不取随机数（推挤/随机游走属于移动层）。
- 为什么：寻路是攻击面最长、最容易被“一个 HashMap 迭代”破坏确定性的系统；多人锁步与回放依赖同种子同结果。
- 代价：不能随手用 `HashMap`/`HashSet` 迭代；需要全序比较器、排序输出；跨线程并行时只能读共享输入、各写私有结果。
- 适用条件：全部单机确定性与多人锁步模式（G03）；权威主机/状态同步模式可放宽，但仍建议保持以便调试。

**C11（缓存分层：路线缓存 + 局部图 + 流场 + 粗路线，全部可失效、可校验、有上限）**
- 结论：缓存不是“存一条路径永不更新”，而是“带版本键、带剩余校验、带上限与淘汰”的缓存层。
- 机制：`12-mindustry` 用 `FieldIndex.get(destPos, costId, team)` 打包成 `long` 键存 `LongMap<FieldCache>`，1 秒一次失效检查把陈旧场标 `oldCache` 供请求平滑过渡（`ControlPathfinder.java:130`；报告 §4）；`10-project-porcupine` 的 `Pathfinding/Cache.cs` 实现了容量 20 的 LRU，但全库无调用点（REPORT §4.4）；`06-rim-rs` 用 `structure_revision` 缓存光照、`roof_revision` 缓存房间温度（REPORT §4.5）；`01-ashfolk` 的 `walkLength` 是对路径长度的粗略估。草案 09 §8 给出 `RouteCache` 与“每 K=8 步主动校验 + 每步 `can_contact` 复核”。
- 为什么：重复请求（同一对起终点、同一商店/仓库往返）占比高；LRU 与版本键能把 A* 次数降到很小，但缓存若永远信以为真，就会“盯着已拆的桥走”。
- 代价：缓存键与失效条件写错比没有缓存更糟；逐段校验消耗每步常量；内存上限要写死（缓存 2048 路线 / 524,288 路点 / 1024 连通项是草案 09 的前作经验值）。
- 适用条件：有往返/通勤/搬运类重复移动；行踪高度随机且目标不断变化时收益低。

**C12（可达性先筛：工作/目标选择用区域分量而不是每候选 A*；多源 A* 一次找最近）**
- 结论：工作分配与“找最近的目标”应在派单前用区域/房间/分量过滤，多个候选货源用多源 A* 一次求最近。
- 机制：`06-rim-rs` 的 `closest_thing_global` 对每个候选调 `ctx.can_reach(position)`（每次都是一次 `find_path`，见 `work.rs:211-233`）——这正是它报告的瓶颈；而 `closest_thing_reachable` 的 region BFS 版本（`work.rs:486`）只在 30 个区域内展开。`13-widelands` 的 `Router::find_nearest` 把所有候选起点一次性 `push` 进 `RouteAStar` 做多源 A*（`13-widelands:src/economy/router.cc:111`；`routeastar.h:102-169`），`RouteAStar<AStarZeroEstimator>` 当 Dijkstra 用（`routeastar.h:193`）；`07-keeperrl` 的 `TaskMap` 多索引与 `getClosestTask` 在任务生成时已按位置索引（DEEP_DIVE §1.8）；`01-ashfolk` 用 `walkLength`/`isWithinWalk` 在派单前判断值不值得走。
- 为什么：候选数量 × A* 成本是工作系统的隐藏二次项；分量比较 O(1)、区域 BFS O(区域数)、多源 A* O(E log V) 一次覆盖全部候选。
- 代价：区域图粒度越粗误判越多（同一区域里可能隔着墙，需 Portal/门处理）；多源 A* 需要节点上可同时承载多个候选代价或回到起点匹配。
- 适用条件：所有“找最近资源/工作/床/仓库”的查询；候选极多且目标区稳定时优先流场/区域图。


## 分歧、冲突与裁决建议

> 逐条回应预扫描 `CONFLICT_PRESCAN` 的 G08（寻路与空间索引：精确 A* vs 分层/流场/近似 vs 分帧预算）及其联动的 G14/G16，并补充 5 组新冲突。每条给出正方最强论据、反方最强论据、适用边界与裁决；标注“已核验/仍为推断”。

### 冲突 1（G08 主议题）：精确短路径 A* vs 分层/流场/近似 + 预算化
- 正方（精确 A*）：`06-rim-rs` 以“复刻原游戏行为”为目标，自写 4 叉堆 + 固定邻居序 + octile + 重开余量，保证与 RimWorld 路径逐格一致（`06-rim-rs:crates/rimworld_sim/src/path.rs:218,350-355`）；`13-widelands` 的逐单位 A* 用 cookie/cycle 与整数代价做到确定且低分配（`13-widelands:src/logic/pathfield.h:45`）；`08-dwarfcorp` 的加权 A* 给出“接近最优”的体素路径，`PlanService` 可取消（`08-dwarfcorp:...AStarPlanner.cs:343,352`）。
- 反方（分层/近似/流场）：`12-mindustry` 两套系统都放弃全图精确——AI 群体用流场 + `completeWeights`、受控单位用 12×12 HPA* 簇 + raycast 快路径（`12-mindustry:...Pathfinder.java:217,545`；`ControlPathfinder.java:88`）；`01-ashfolk` 区域图 A* → 格 A* → LOS 拉直，且 `isWithinWalk` 直接拒绝“走太远不划算”的工作；`07-keeperrl` 注释写明“Use a suboptimal, but faster pathfinding”（`shortest_path.cpp:290`）；`16-veloren` 用分档 `max_iters` 与 `closest_node` 兜底（报告 §15.6）；`11-porcupine-fork`/`10-project-porcupine` 房间图 → 单格 A*。
- 适用边界：需要“逐格兼容/做差分复刻”或单位数 < 200 且地图 < 256² 时，精确 A* 足够且最好调试；单位数千、存在大量共享目标或跨区长距离移动时，近似 + 分层 + 预算的收益数量级高于“最优”带来的收益。`06` 的精确路线还绑定其 `.NET NativePriorityQueue` 堆序与魔数启发，迁移到自研无意义。
- 裁决建议：**采纳“分层 + 近似 + 预算”为默认**：直连快路径 → 局部 A*（预算 384/上限 2048）→ 共享目标流场 → 32×32 分区粗搜（Portal/走廊）→ 局部细化 + LOS 拉直；`No` 与 `Unknown` 严格分开，近似路径在观察器里如实标“近似”。精确 A* 保留为测试对拍基线（小地图随机对照 Dijkstra）。置信度：高（双方均有源码锚点）。

### 冲突 2（G08/G14/G16 联动）：寻路放后台线程（发布式）vs 同模拟线程跨 tick 分帧
- 正方（后台线程）：`12-mindustry` 用 `Thread.MIN_PRIORITY` 守护线程，每场 8 ms（源码）/循环 60 Hz 推进，完成后拷贝到 `completeWeights` 由主线程只读（`Pathfinder.java:26,28,286-292,341,545`）；`ControlPathfinder` 同样后台线程 + `unitRequests/threadPathRequests` 两个容器交换（报告 §4 表）；`08-dwarfcorp` 用 `PlanService` 线程池（`NumPathingThreads`）并靠订阅者 ID 取消（`PlanService.cs:75,96`）；`09-goblin-camp` 也走独立 `boost::thread`（`NPC.cpp:1740`）。
- 反方（同线程分帧 / 帧内并行）：`16-veloren` 的 `Astar::poll` 把搜索切成每帧 250–750 次展开，状态留在实体/系统内（`common/src/astar.rs:158`、`common/src/path.rs:1035`）；`14-space-station-14` 不开常驻寻路线程，而是在 tick 内对 ≤256 个请求 `Parallel.For`、3 ms 软截止、超时 `Continuing` 下 tick 继续（`PathfindingSystem.cs:71,78,118,123`）；`13-widelands` 寻路全部在逻辑线程串行，全局 `MutexLock kPathfinding`（`src/logic/map.cc:1105`），因为写同步流/确定性优先；`06-rim-rs` 单线程 A* 保确定性。
- 适用边界：后台线程适合“路径请求与模拟状态解耦、可接受读取略旧结果、能保证发布式只读”的多人在场服务器（Mindustry 的群体流场正好如此，但它仍出现 `ControlPathfinder.fields` 主线程读/后台写 `LongMap` 的“very dangerous usage”注释，`ControlPathfinder.java:126-130`，以及 `catch(Exception ignored)` 掩盖偶发崩溃）；同线程分帧适合同一 `World` 独占的确定性模拟（回放、锁步、单机）。帧内 `Parallel.For` 适合“只读输入 + 独立输出”的批量请求，但并行度会随 `Task` 调度变化，若要逐字节确定性需按固定分区收集再排序。
- 裁决建议：**默认同模拟线程跨 tick 分帧（`Astar::poll` + `PathQueue` 预算），`rayon` 仅允许在只读世界快照上做“批量独立请求 → 按请求序号收集排序”，禁止后台线程写世界/写共享缓存 Map**。若未来做专用服务器且愿意放弃锁步，可把流场构建迁到“后台写私有缓冲 → 原子发布 `Arc`”的发布式模型；无论哪种，**禁止主线程读、后台线程写同一容器**。置信度：高（反例有源码注释，正例有接口）。

### 冲突 3：连通性/扇区维护——增量并查集扇区 vs 修订号懒重算 vs 延迟分裂
- 正方（增量维护）：`07-keeperrl` 每个 `MovementType` 一张扇区表，`Sectors::add` 合并邻居、`Sectors::remove` 用 `getDisjoint` BFS 分裂重编号，格子可通行变化时 `Position::updateConnectivity` 对所有已有扇区增删成员并广播 `MovementChanged`（`07-keeperrl:sectors.cpp:38,98`；`position.cpp:1062-1077`）；`01-ashfolk` 区域图重建主要是一次 O(格数) 洪泛 + 边扫描，连通分量随之重算（`land-areas.ts:111-112`）；`03-worlds` 的 `Territory` 也采用增量 `SetCellToAdd/Remove` + 三遍 `Remove→Add→Update`（`Territory.cs:166,235,250`）。
- 反方（懒重算 / 延迟分裂）：`06-rim-rs` 不维护增量扇区，任何可走性变化直接 `rebuild_regions()` 全图 12×12 切块 flood（REPORT §(6)）；`14-space-station-14` 只标 `DirtyChunk`，查到时才重建 16 瓦片区块多边形（`PathfindingSystem.cs:227`）；`12-mindustry` HPA* 以 `TileChangeEvent` 标脏簇，1 秒一次失效检查（`ControlPathfinder.java:85`）；`13-widelands` 经济“合并即时、分裂延迟 200 ms”，`check_split` 只登记一对旗并起 `balance` 定时器，届时再跑 `RouteAStar` 判断是否仍连通（REPORT §5 经济；`economy.cc:127-220,1370-1390`）。
- 适用边界：增量并查集在“大地图、少量变动、查询极频”时最优（KeeperRL 还按移动类型分表）；但分裂/合并代码复杂、错误难测（KeeperRL 的 `updateConnectivity` 本身要遍历所有 `MovementType`，是线性扫描热点），且一旦某条路径漏更新就是“穿墙”。分区懒重算在“变更多、分区小”时更简单：32×32=1024 格的分区 BFS 是微秒级，重建只要在下次查询前完成。
- 裁决建议：**采纳“32×32 分区 + revision 驱动懒重算”**：每分区带 `revision: u32`，地形/建筑修改 O(1) 累加；同层同 profile 的连通分量按需（查询/粗图重建时）重算，不做全局并查集的分裂维护；跨分区可达性由 Portal 粗图连通性回答。延迟分裂的思想用于“聚落/经济网络/商路”这类高级图（隶属蓝图 08/09 章），不用于逐格连通分量。置信度：高。

### 冲突 4：动态障碍失效粒度——全图重建 vs 分区/脏块懒重算 vs 写时缓存回写
- 正方（全图重建，最简单）：`06-rim-rs` 任何物品/建筑/植物变化触发 `refresh_path_grid()` 整图重建，可走性变则 `rebuild_regions()`；`01-ashfolk` 水位变化立即全量 `rebuild()`，另靠 0.7 s 水位静默去抖与 50 tick 节流。优点是“永远不会旧”。
- 反方（分区/脏块/写时缓存）：`14` 的 `DirtyChunk`、`12` 的簇脏 + 100 ms 流场节流 + 1 s 失效检查、`16` 起点变化 2 格才重置搜索；`35-dfhack` 的 `MapCache` 只在 5 个脏位上记录，工具调用边界 `WriteAll()` 统一回写，并清理失效的 designations；`36-df-structures` 让引擎在地图变化后重建 `map_block.path_cost/path_tag/walkable`，并设 `world.reindex_pathfinding` 强制标志。
- 适用边界：全图重建只适合 < 256² 且改动稀疏；玩家用神力连续改地形/放火/建墙时每次全量重建会直接卡帧（`12-mindustry` 自注“super slow”，`Pathfinder.java:201`）。写时缓存适合“外部工具批处理”边界（`MapCache` 的 `WriteAll` 语义），不适合每 tick 都回写的实时模拟。
- 裁决建议：**revision 分区懒重算 + 三类失效源分离**：地图/建筑改动进 `Chunk.revision`/分区 `revision`；临时阻断 `Blockers`（火、敌对单位、施工区）独立哈希进 `FlowKey/RouteKey`，不进修订号；个人知识 `KnownGrid.version` 单独管；所有改动对 `PathGrid`、流场、连通分量、路线缓存分别按自己的键失效。编辑事件按 `(cx, cy)` O(1) 标脏本格、邻格与所属分区。置信度：高。

### 冲突 5：空间索引——四叉树/BVH vs 网格桶/位图/整数格链表
- 正方（四叉树/BVH）：`12-mindustry` 的 `EntityGroup` 用 `QuadTree` 做 `intersect(x,y,w,h)`、物理每轮 `tree.fill` 重建（`EntityGroup.java:54`；报告 §2.4）；`14-space-station-14` 的 `EntityLookupSystem` 复用物理静态/动态 `DynamicTree`（`EntityLookupSystem.cs:73,237`）；`25-fantasy-map-generator` 用 d3 `quadtree` 找市场中心/最近 burg（`markets-generator.ts:138`）。四叉树在“实体尺寸差异大、需要 AABB/射线、数量多且分布不均”时省比较次数。
- 反方（网格桶/位图/链）：`24-alien` 全部索引都是整数格单链 + 8×8/32×32 位图 + 密度槽，每 tick 重建（`ObjectGrid.cuh:62-63`；`OccupancyGrid.cuh:11,24-29`）；原型用 `FxHashMap` 均匀网格桶（`spatial.rs:24`），且研究稿建议 8×8 空间桶 CSR 为主索引；`06-rim-rs`、`05-stella-dei` 的线性扫描是明确反例（`05-stella-dei:src/simulation/planet.zig:667-679` 自注 `TODO: add a BSP`）；`19-citybound` 连空间索引都没有，临近全靠几何库与 Actor 关系（REPORT §4.4）。
- 适用边界：瓦片世界实体查询的典型形状是“格子/矩形/小半径、按层”，网格桶 O(1) 定位且查询半径固定；四叉树适合非均匀连续坐标（单位半径差异极大、弹道、多边形障碍）。`12-mindustry` 两者并用正说明分工：业务组用网格/数组 + `IntMap`，物理与视口裁剪用四叉树。
- 裁决建议：**主索引 = 8×8 网格桶 CSR（按层）+ 覆盖层（delta/gone）+ 每 32×32 块的存在位图 + 每格占用表**；四叉树/`DynamicTree` 只在做物理宽相位、抛射物/多边形查询时引入。所有查询输出按 ID 升序再进裁决。置信度：高。

### 冲突 6：多 Z 层/体素寻路——3D 体素 vs 2D + Z 层 vs 平面 + 显式换层
- 正方（真 3D 体素）：`08-dwarfcorp` 在 16³ 体素上用 3×3×3 邻域与 15 种 `MoveType` 做能力表 A*（`MoveType.cs:9`；`CreatureMovement.cs:23,321`）；`16-veloren` 的在场实体在 3D 体素上以 9 方向 + 方向/跳跃惩罚做分档 `Astar::poll`（报告 §15.6）。
- 反方（2D + 层）：`12-mindustry` 单层 2D 瓦片；`07-keeperrl` 多层（`zlevel`）但寻路是“每层网格 + 扇区 + 传送门/桥/楼梯的显式边”；`10/11-porcupine` 只是 `Tile[,,]` 深 5 且上下层仅 `Empty` 可通；`18-cataclysm-dda` 21 层 Z 网格 + 每层 `level_cache`（约 32 MiB 量级）被作为“成本过高”的参照。
- 适用边界：3D 体素适合“可挖可建、洞穴自然连通、飞行/跳跃是核心玩法”的殖民地模拟；但游戏规模上，3D 搜索的 9–27 分支因子与体素可见性/遮挡查询会让预算与内存成倍上升。上帝视角的《新世界盒》是 2D 瓦片 + 地表/地下/水面/空中几个语义层，不需要每层都是完整体素。
- 裁决建议：**2D 平面 + `Layer { Ground, Water, Bed, Air, Cave, Sky }` 枚举 + 语义层间显式 `Transfer` 动作**（上船、进洞、起飞/降落、爬梯）；Cave/Sky 用“每 32×32 块可选层存在位图 + 稀疏格数组”懒分配；`Profile` 能力表增 `door/dig/clearance/fly_min_alt`；飞行同用 2D A* + 高度约束，挖掘只在 `dig=true` 时把“可挖但不可站”视作高代价可走格并在提交时产生地形编辑事件（走 `WorldMap::edit`），不走寻路直接改世界。置信度：高。

### 冲突 7（新增，覆盖薄弱）：影响图/势场是否应进入寻路代价
- 正方（场驱动/影响图）：`12-mindustry` 的 `AvoidanceProcess` 把单位避让势场做成双缓冲的粗格场（报告 §2.4），`getTargetTile` 在选下一格时叠加 `avoidance`（`Pathfinder.java:414-428`）；`15-ss14-docs` 用 12 方向 `Interest − Danger` 做局部避障；`18-cataclysm-dda` 的气味场让怪物追踪；`20-powder-toy`/`24-alien` 证明粗格场能低成本承载连续标量。
- 反方（只打分，不寻路代价）：若把危险/吸引也塞进 `PassGrid` 代价，则任何单位/火/战斗变化都会让所有流场/路线/分区失效，缓存收益尽失；且“危险”是主观的（物种、装备、阵营不同），同一张场无法服务所有 `Profile`。项目群中 **没有** 完整的“AI 影响图驱动全局寻路”的实现（T69 术语表已标覆盖薄弱；`12` 只是局部避让场 + 下一格微调，`18` 的气味场无风、千回合停更，`25` 的 Dijkstra 扩张是文化/国家影响范围不是 AI 影响图）。
- 适用边界：局部避让（steering 方向打分/下一格微调）适合用势场；长距离路径选择必须只依赖稳定、可缓存的 `PassGrid`。
- 裁决建议：**影响图不进寻路代价**。粗格（建议 4×4 或 8×8 格一格）`i16` 双缓冲，每 tick/分频扩散+衰减，由事件写入（龙低飞、火灾、战斗、巨兽、领地）；用途限定为：① 效用里的 `exposure/danger` 打分；② Context Steering 的 `Danger[12]`；③ 狩猎压力/聚落吸引力等宏观粗格读数。寻路仍用 `PassGrid`，必要时把“火/敌对”作为 `Blockers` 哈希进 `FlowKey`。自研影响图为 `[设计]`、**低置信**，须原型调参。置信度：中（反方有缓存一致性的强论证，正方无完整实现案例）。

### 附加：二手报告与源码常量冲突（已核验，影响预算表）
- `reports/12-mindustry/REPORT.md`（§15、§(9)）与 `APPENDIX.md` 表 131/132 写“`Pathfinder` 流场 `maxUpdate=12ms`、`updateFPS=30`”，但源码为 `Pathfinder.java:26 maxUpdate = Time.millisToNanos(8)`、`:28 updateFPS = 60`、`:111 refreshIntervalMs = 100`；`12ms/30FPS` 属于 `ControlPathfinder.java:82,84`。裁决：**以源码为准**，预算表分别记“流场 8 ms/60 Hz”“HPA* 12 ms/30 Hz”；该修正已写入 INBOX 供专题 05/11 与蓝图 13 章引用。置信度：高（回读源码确认）。


## 算法与数据结构速查

> 以下伪代码与类型定义可直接迁移到 `wb_path`（Rust）；锚点写在各段末尾。整数代价与全序比较器是硬约束（C2/C10）；`[设计]` 标自研补充。参数默认值取草案 09 与研究稿 §4.9；预算口径以 `CONTRACTS-R0.md` v0.2 为唯一权威（〔R0:C-04/STG-4〕、〔R0:C-04/STG-4U〕、〔R0:C-04/STG-4P〕、〔R0:C-04/GATE-08〕），实测数字见 `synthesis/blueprint/prototype-results.md` §sim-core 与 `evidence-ledger.md` v1.1 §7.2（EV-P07…P12）。

### 1. 局部 A*：分帧 `poll` + 懒删除 + 固定邻居序 + 重开余量（源码级伪代码）

```rust
// DIR8 常量序：E, SE, S, SW, W, NW, N, NE（与 03 的 flow_dir 一致；06-rim-rs 用 N,S,E,W,NE,SE,SW,NW，任选其一但必须固定）
const C_STRAIGHT: u32 = 10; const C_DIAG: u32 = 14;
fn octile(a: Cell, b: Cell) -> u32 { let (dx, dy) = (|a.x-b.x| as u32, |a.y-b.y| as u32); 10*dx.max(dy) + 4*dx.min(dy) }

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node { f: u32, g: u32, cell: u32 }          // Ord: f 小优先 → 同 f 时 g 大优先（更深、更近目标）→ cell 升序
pub struct AStarJob { from: Cell, to: Cell, layer: Layer, profile: u8, budget: u32, expanded: u32, state: u8 }
pub enum Poll { Pending, Found(Vec<Cell>), No, Unknown, Cancelled }

impl AStar {                                        // 每线程/每 wb_sim 单实例，stamp/epoch 复用
  pub fn poll(&mut self, job: &mut AStarJob, grid: &impl PassGrid, block: u32) -> Poll {
    if job.state == NEW { self.epoch += 1; if self.epoch == 0 { self.stamp.fill(0); self.epoch = 1; } job.state = OPEN; seed start }
    let mut n = 0;
    while n < block && let Some(Reverse(node)) = self.heap.pop() {
      if self.stamp[c] != ep || node.g != self.g[c] { continue; }            // 懒删除过期条目
      if c == goal { return Poll::Found(self.retrace()) }
      if job.expanded >= job.budget { return Poll::Unknown }                 // 预算耗尽 ≠ 不可达
      job.expanded += 1; n += 1;
      for d in DIR8 {
        let Some(step) = grid.step(cur, nb, layer, p) else { continue };    // 穿角：对角要求两条正交侧格都可走
        let ng = node.g + step;
        if self.stamp[ni] == ep && self.g[ni] <= ng { continue; }
        // 可选重开余量（06-rim-rs）：关闭节点仅当 ng + ceil(C_STRAIGHT*0.8) < 旧 g 才重开
        self.g[ni] = ng; self.parent[ni] = c; self.stamp[ni] = ep;
        self.heap.push(Reverse(Node { f: ng + octile(nb, goal), g: ng, cell: ni }));   // 可采纳：地形最小步 10，octile 永不高估
      }
    }
    Poll::No                                                               // open 耗尽：同层同 profile 真不可达
  }
}
```
- 堆：原型 `BinaryHeap`（`prototype/sim-core/src/path.rs:132,151`）；`06-rim-rs` 的 4 叉堆是为复刻 .NET 堆序（`path.rs:218`）；整数代价有界时可试 Dial 桶队列 `[设计]`，先实测再换（研究稿 §4.2）。
- 调用方：`block = SLICE_EXPANSIONS = 64`；`budget = 384`（P95），硬上限 `2048`；每 tick 阶段 4（〔R0:C-02/SYS-0032〕）由 `PathQueue` 按优先级轮转调用，未完成保留在 `in_flight`。
- 实测（原型 `【原型实测·开发机】`，EV-P10/P11；`prototype-results.md:39-40`、`PERF_BUDGET.md` §3.3/§3.4）：短距（octile 8–32 格）median 8.6 µs、p95 27.8 µs，扩展 P50/P95 = 72/220，超 384 仅 5/1000（0.5%）、超 2048 为 0；长距（均值 150.5 格）median 381 µs、p95 1.38 ms，扩展中位 2525、超 384 为 944/1000、超 2048 为 598/1000。**384 预算只适用短距**，长距必须走共享流场（EV-P12）或 32×32 分区粗搜；256²/20.2% 障碍/1000 对样本、BinaryHeap + 懒删除 + epoch、octile 10/14、不穿角；生产 8×8 CSR 与分层长途 `[待验证]`。
- 复杂度：单请求 O(E log V)，E 为被展开的边；典型短路径几十到几百次扩展；最坏 O(area log area)（`06-rim-rs` 每次按 area 分配 `Vec<Node>` 即此最坏，原型用 stamp 复用数组避免）。

### 2. 代价模型与启发式公式（多项目对照）

```text
# 基础步长代价（06-rim-rs path.rs:107-158 / 原型）
cardinal = clamp(60 / MoveSpeed, 1, 450)            # 移动速度换算，刻意用游戏常量 60
diagonal = cardinal * 1.41421
step_cost(dir, cell_cost, urgency) = min(base + cell_cost, 450)  × {Amble:3(min 60), Walk:2(min 50), Jog:1, Sprint:0.75}
heuristic = ((dx + dz) - 0.58579004 * min(dx, dz)) * 13.0 * heuristic_strength   # 06 的“平面 octile 近似”，strength=1

# 加权 A*（08-dwarfcorp AStarPlanner.cs:343）
f(n) = g'(n) + weight * ( goal.Heuristic(n.voxel) + (vehicle == None ? 100.0 : 0.0) )
g'(n) = g(n) + GetDistance(a, b, moveType) * CostMultiplier,  GetDistance = |a-b|^2 * actionCost + actionCost
# weight>1 次优但快；每 10 次扩展检查取消；expanded > maxExpansions(10,000) → MaxExpansionsReached

# KeeperRL 近似启发（shortest_path.cpp:283-300）
lengthFun(v) = 2 * min( dist8(v, to) + 0.01 * distD(v, to),  dist1(v) + dist2(v) )
# dist1/dist2 = 到最近传送门的距离；mult != 0 时先精确搜到 revShortestLimit=15 再以 mult*dist 反向启发
# 搜索区域裁剪 = 起终点外扩 margin=15 的矩形；入口代价（position.cpp:1158）：
cost = 1.0（同扇区无生物）| 5.0（同扇区有生物，自然绕开人流）| 1 + strength/10（可拆墙）| 10（可架桥且非己方地面）| ∞（不在扇区）

# Mindustry 流场代价（Pathfinder.java:60-92，整型权重）
ground:  1 + nearSolid?2 + nearLiquid?6 + deep?6000 + damages?30 + health*3(墙)
legs:    legSolid?IMPASSABLE : 1 + deep?6000 + solid?5
water:   (!liquid || (solid && sameTeam|team0)) ? 7000 : 1 + health*5 + nearGround|nearSolid?14 + deep?0 + damages?35
hover:   (((team==me && !teamPassable) || team==0) && solid) ? IMPASSABLE : 1 + health*5 + nearSolid?2

# Widelands 整数坡度代价（map.cc:2076-2079）
cost(slope) = BASE_COST_PER_FIELD * (2*SLOPE_COST_DIVISOR + calc_cost_d(slope) - CALC_COST_D(0)) / (2*SLOPE_COST_DIVISOR)
```
- 规则：启发式必须可采纳（地形最小步 ≥ `C_STRAIGHT`）；若用加权/误差启发（DwarfCorp/KeeperRL），须在结果上标 `approximate`，并在 CI 里对照 Dijkstra 验证误差上界（研究稿 §4.4：“≤1.5× 精确，95% ≤1.2×”的目标值 `[设计]`）。
- 单位：所有代价为 `u32`/`i32` 整数，无 `f32`；`IMPASSABLE` 在 `06` 是 `10_000`（小于 `u32::MAX` 的哨兵），Mindustry 用 `-1` 或 `1_000_000` 的 cap；自研统一用 `PassGrid::step() -> Option<u32>` 返回 `None` 表示不可走，避免哨兵混入加法。

### 3. 分区连通分量 + Portal 粗图（HPA* 轻量版）伪代码

```rust
// 32×32 PART（草案 09 §7；Mindustry clusterSize=12 可作小图对照）
pub struct PartComps { comp: Vec<u16>, /* u16::MAX = 不可站 */ rev: u32, portals: Vec<Portal> }
pub struct Portal { a: PartId, b: PartId, cell_a: Cell, cell_b: Cell, cost: u32, layer: Layer, profile: u8 }

fn rebuild_part(part: Rect, grid: &impl PassGrid, layer: Layer, p: &Profile, rev: u32) -> PartComps {
  comp.fill(u16::MAX);
  for each standable cell in part not yet labeled: bfs4(label)        // 不穿门：仅四邻域可站；门/传送门另记 Portal
  portals = scan boundary(part) ∩ neighbor parts: 每对公共边每 (profile,layer) 至多保留 4 条最小代价门户
}
fn coarse_route(from_part, to_part) -> Option<Vec<PartId>> {
  // 粗图：节点 = 分区（或分区+分量），边 = Portal；Dijkstra 平局按 (part_id, comp_id) 升序
  // 粗路线缓存：LRU，(from_part,to_part,profile,layer) → Vec<PartId>；分区 rev 变即失效
}
fn find_path(from, to, layer, p) -> PathResult {
  if same_part(from, to) && comp(from) == comp(to) { return local_astar(from, to, budget=384) }   // 分区内直接 A*
  if !same_comp_coarse(from, to) { return No }                                                 // 粗图连通性 = O(E) 的快速 No
  let parts = coarse_route(from.part, to.part)?;                                               // 失败 → Unknown/No
  for each segment (portal_i → portal_{i+1}) in parts { local_astar(segment, budget=256) or 次优 portal }
  return straighten_los(concat)
}
```
- 依据：`12-mindustry` `ControlPathfinder.java:88`（12×12 簇、30 FPS、12 ms 预算、1 s 失效检查）；`06-rim-rs` `region.rs:22,152,202,442`（12×12、Portal 单格 region、`traverse` 上限）；`01-ashfolk` `land-areas.ts:499`（CSR 边表 + 连通分量 + 桥/溪跳边）。
- 内存：`comp: [profile][cell] u16`，1024² / 32² = 1024 分区 × 1024 格 × 2 B = 2 MB/profile（研究稿 §4.4）；按 `CACHE_COMPS=1024` 懒计算，不预计算全部 profile。
- 失败语义：段内 A* 返回 `Unknown`（预算耗尽）要重试或退回 `No` 的保守分支；同一分区 `comp` 不同即 `No`；跨区粗图不连通即 `No`（前提：Portal 只在真正的可通行连接处生成，且双向生成）。

### 4. 反向流场（共享目标）：构建、发布、查询与内存公式

```rust
// FlowKey：任何一项变化都换新场（草案 09 §6 / 研究稿 §4.5）
key = hash(goal_set_hash, profile_id, layer, blockers_hash, region_id, min_chunk_rev)

fn build_flow(grid, goals, layer, p, region) -> FlowField {
  dist.fill(u32::MAX); next.fill(255);                       // next=255 表示不可达/目标
  for g in goals if region.contains(g) && grid.stand(g, layer, p): dist[g]=0; heap.push((0, g))
  while let Some((d, c)) = heap.pop_min() {                   // 8 邻域反向扩展（不穿角），或按整数代价 Dijkstra
    if d != dist[c] { continue }
    for d8 in DIR8 { let nb = c - d8;                          // 反向：从目标向外
      let Some(step) = grid.step(nb, c, layer, p) else { continue };
      if dist[nb] > d + step { dist[nb] = d + step; next[nb] = opposite(d8) /* nb→c 方向 */; heap.push(...) } }
  }
  FlowField { key, region, dist, next, built_tick }
}

// 发布式并发（若未来允许后台线程）：后台只写私有 Vec，完成后 Arc::swap 原子发布；读者只读 Arc。
// 自研默认同模拟线程分帧构建：在阶段 4 的 4p 子预算内切片（〔R0:C-04/STG-4P〕），单片 ≤1 ms；
//   实测 256² BFS 建场 median 1.96 ms、p95 2.40 ms（EV-P12）→ 按 1 ms/tick 分片需 2–3 帧（〔R0:C-04/DEG-03〕 的 64 扩展/片与 path_backlog 同源）。
// 查询：step = next[cur]; 提交前复核 grid.step(cur, step)（不信任缓存）→ 失败则记 BlockedReason::Stale 并排重算。

内存 = region_w × region_h × (4 B dist + 1 B next)            // 256² = 320 KB；1024² = 5 MB
FLOW_CACHE_MAX = 8（研究稿建议；256²→≤2.6 MB）              // 超出按 LRU 淘汰；goal_set 变动即新 key
```
- 依据：`12-mindustry` `Pathfinder.java:26,28,111,217,341,545`（8 ms/60 Hz、100 ms 节流、`completeWeights` 拷贝发布、`getTargetTile` 只读完成副本）；原型 `prototype/sim-core/src/path.rs:273,292`（8 邻 BFS + `next` 方向字节）；`09-goblin-camp` 的 `flow` 方向场只用于水/污物，不是寻路，但证明“一张方向场可统一多种顺流现象”。
- 实测与盈亏平衡（EV-P12；`prototype-results.md:41-42`、`PERF_BUDGET.md` §3.4）：256² 单目标全图 BFS 建场 median 1.96 ms、p95 2.40 ms（访问 52,145 格 ≈ 最大连通分量 79.6%），回溯 median 0.8 µs / p95 1.9 µs；共享目标（1 建场 + 1000 回溯）每次 0.5 µs / p95 1.1 µs；路径均值 141.3 步（比 A* 少 0.9 步）。**盈亏平衡 ≈5 次长距 A* 或 ≈230 次短 A* → 同一目标在缓存窗内 ≥5 个查询就走流场**；生产版为 10/14 代价 Dijkstra，比 BFS 慢 `[待验证]`；分层长途（32×32 分区）未在原型实现 `[待验证]`。
- 注意：`dist` 用 `u32::MAX` 作不可达，反向扩展时 `d + step` 需防溢出（先判 `dist[nb] != u32::MAX` 或 `saturating_add`）；`next` 的 `255` 不能与 8 方向码冲突。

### 5. 路径请求队列与失败降级梯（伪代码）

```rust
pub struct PathQueue { buckets: [Vec<PathReq>; 4],      // 0 紧急(逃/战) 1 工单/移动指令 2 常规 3 闲逛
                        in_flight: FxHashMap<PermId, JobSlot>,   // 每实体在途 ≤ 1；新请求替换旧请求
                        pending: usize }
pub struct PathReq { id: u64, entity: PermId, from: Cell, to: Cell, layer: Layer, profile: u8,
                     kind: ReqKind, issued: Tick, deadline: Tick, retries: u8 }

const PATH_TYPICAL_US: u32 = 300;   // 〔R0:C-04/STG-4P〕 常规摊销 0.20–0.40 ms（常规取 0.30）；512² 0.35 / 2048² 1.40 ms
const PATH_PEAK_US: u32    = 500;   // 〔R0:C-04/STG-4P〕 规划内峰值子预算 0.50 ms（STG-4 = 4u 0.30 + 4p 0.50 = 0.80）
const PATH_GUARD_US: u32   = 1000;  // 〔R0:C-04/GATE-08〕 path_ms_p95 ≤ 1.0 ms 硬守卫（峰值上限，不是常态分配）

fn tick_path_budget(now: Tick) {
  // 本 tick 上限：常规 PATH_TYPICAL_US；仅当积压且阶段 4 有余量时可用到 PATH_PEAK_US；
  // 超 0.40/0.50 ms → 闲逛降级直线/丢弃、64 扩展分片、MAX_PENDING=4096 拒低优先级、记 path_backlog（〔R0:C-04/DEG-03〕）；
  // path_ms_p95 > 1.00 ms → 熔断本 tick 新请求、只续在途、按优先级抢占、不产生非法步（〔R0:C-04/DEG-04〕）；
  // 整步 P95≤4.0 ms、P99≤8 ms 仍是更高层门禁（〔R0:C-04/STG-SUM〕、〔R0:C-04/GATE-09〕）。
  let start = Instant::now();
  let budget_us = if backlog() && stage4_slack_us() > 0 { PATH_PEAK_US } else { PATH_TYPICAL_US };
  while start.elapsed_us() < budget_us {
    let Some(req) = pick_next_by_priority_and_age() else { break };
    let slot = in_flight.entry(req.entity).or_default();
    match astar.poll(&mut slot.job, grid, SLICE_EXPANSIONS /*64*/) {
      Pending => { slot.keep = true; }                        // 留到下一 tick 续跑
      Found(cells) => { slot.emit(cells); in_flight.remove(entity); }
      No        => { slot.emit(No); in_flight.remove(entity); record_unreachable(entity, req) }
      Unknown   => { slot.expanded += SLICE_EXPANSIONS; if slot.expanded >= MAX_ASTAR(2048) { degrade(req) } }
      Cancelled => in_flight.remove(entity),
    }
  }
}
```

**失败降级梯（请求 from → goal, profile, layer）**：
```text
0. 相邻/直线快路径：同层且 step 链全可走 → Found（LOS 拉直；Mindustry raycast、Ashfolk isClear）
1. 路线缓存命中且未失效（RouteCache.get_valid）→ 直接返回
2. 局部 A*（budget 384，可分帧）→ Found / No / Unknown
3. Unknown → 若 goal ∈ 共享目标集：查/建流场（FlowKey）→ 就绪则按 next 走；未就绪用上一次有效场（Age 标记）
4. 仍 Unknown → 32×32 分区粗搜 + Portal + 段内细化（预算 256/段）
5. 仍 Unknown → 本 tick 不移动，BlockedReason::Unknown，退避 5–8 tick 重试（指数退避上限 60 tick）
6. No → BlockedReason::Unreachable；换目标（效用重评）；同目标 3 次失败进黑名单 180 tick（≈18 s）
7. 紧急（逃离/战斗）且无路 → 局部避障（Context Steering 12 方向远离威胁）+ 直线尝试；绝不返回非法步
```
- 预算口径（`CONTRACTS-R0.md` v0.2，唯一权威；`PERF_BUDGET.md` §3.3/§3.4 为实测对照）：1024² 规划阶段 4 峰值 0.80 ms = 4u 0.30 + 4p 0.50（常规 0.50 = 0.20 + 0.30）（〔R0:C-04/STG-4〕、〔R0:C-04/STG-4U〕、〔R0:C-04/STG-4P〕）；PathQueue 的 `path_ms_p95 ≤ 1.0 ms` 是峰值上限/硬守卫（〔R0:C-04/GATE-08〕、§4.2.1 GAP-P17 关闭口径）；512² 4p 0.35 ms、2048² 4p 1.40 ms。超限降级见 〔R0:C-04/DEG-03〕/〔R0:C-04/DEG-04〕，整步门禁 〔R0:C-04/GATE-09〕。**本节不再写旧的“路径子预算 0.50 与 1.0 冲突/待裁决”**（GAP-P17 已关闭）；若 R0 行号数值再修订，以 R0 行号为准。
- 参数来源：`SLICE_EXPANSIONS=64`、`MAX_PENDING_REQUESTS=4096`、`PER_ENTITY_IN_FLIGHT=1`、`RETRY_MIN/MAX=5/60`、`BLACKLIST_TICKS=180`、`FLOW_CACHE_MAX=8`（研究稿 §4.9；`PERF_BUDGET.md` §3.4）；`14-space-station-14` 的 256 请求 / 3 ms 软截止是“另开并行批处理”的对照值（`PathfindingSystem.cs:71,78`）；`16-veloren` 的 `max_iters` 四档 500/5000/25000/75000 与每帧 250/400/500/750 是“按路径长度分级预算”的对照值（`path.rs:1035`）；原型实测短 A* median 8.6 µs / 长 A* 381 µs / 流场 1.96 ms（EV-P10–P12；`prototype-results.md:39-42`、`PERF_BUDGET.md` §3.3）。
- 语义约束：`Unknown` 绝不当作 `No`；`No` 必须基于“同层同 profile 的开表耗尽或连通分量不同”；退避与黑名单写入工作/思考状态，可进存档（纯数据）；同一实体同一时刻最多一个在途请求，避免“边走边搜”的请求风暴（`01-ashfolk` 的 `futileReplans` 计数是同类思想）。

### 6. 空间索引：8×8 CSR 桶 + 覆盖层 + 存在位图 + 占用表（结构、查询、内存）

```rust
pub const BUCKET: u32 = 8;
pub struct SpatialIndex {
  bw: u32, bh: u32,                                   // 1024² → 128×128 桶
  starts: Vec<u32>, ids: Vec<u64>,                    // LAYERS*bw*bh + 1；ids 桶内按永久 ID 升序
  delta: BTreeMap<u32, SmallVec<[u64; 8]>>,           // 覆盖层：迁入/新增
  gone: BTreeSet<u64>,                                // 覆盖层：删除/迁出
  needs_rebuild_at: usize,                            // 覆盖层 > live/4 时置位，下一重建窗口重建
}
pub struct BlockPresence { bits: [u64; 16], count: u16 }   // 每 32×32 块、每层：1024 格的存在位
pub struct Occupancy { cell: Vec<u32> }                    // 同层同格唯一占用（PermId 或空）

fn bucket(l, x, y) -> u32 { l as u32 * (bh*bw) + (y/BUCKET)*bw + (x/BUCKET) }
fn rebuild(ids, pos):                                  // O(n) 计数排序（每 tick 或每 N tick）
  counts.fill(0); for id in ids { counts[bucket(id)] += 1 }
  prefix_sum → starts; cursor = starts.clone(); for id in ids (按 ID 升序) { ids_out[cursor[b]] = id; cursor[b] += 1 }
fn for_each_in_rect(l, r: Rect, f: impl FnMut(u64)) {   // 先扫覆盖层 gone 过滤，再扫桶；输出按 ID 排序后交给裁决
  for b in buckets_covered_by(r) { for id in ids[starts[b]..starts[b+1]] { if !gone.contains(id) && in_rect(id, r) { f(id) } } }
  for (b, v) in delta.range(..) { for id in v { if in_rect(id, r) { f(id) } } }
}
fn nearest(l, x, y, r_max) { 环形扩张：按切比雪夫环逐圈扫桶，命中即停（同环结果按 ID 排序） }
```
```text
# 内存公式（1024²、6 层、10k 实体；研究稿 §4.1）
starts: 6 × 128 × 128 × 4 B ≈ 0.39 MB
ids:    10,000 × 8 B ≈ 0.08 MB
BlockPresence: (1024/32)² × 6 × 16 B ≈ 96 KB
Occupancy: 1024² × 4 B = 4 MB（若按层展开则 ×6，可改为每格 u16 槽位或按层稀疏）
# 查询成本：矩形 O(覆盖桶数 + 命中)；点查 O(1) 读 Occupancy；块空判定 O(1) 读 BlockPresence
```
- 依据：草案 09 §2 的 CSR+覆盖层；`24-alien` 的整数格链（≤10 跳）与 8×8/32×32 位图（`ObjectGrid.cuh:62-63`；`OccupancyGrid.cuh:11,24-29`）；原型 `spatial.rs:24,51,90`（10 万点、格边长 16、64×64 桶）用于对照稀疏哈希的代价。
- 实测（原型 `【原型实测·开发机】`，EV-P07/P08/P09；`prototype-results.md:35-38`、`PERF_BUDGET.md` §2.1/§3.4）：`FxHashMap<u64,Vec<u32>>` 均匀网格 10 万点构建 3.29 ms（32.9 ns/点；10k 外推 ≈0.33 ms，贴近 0.3 ms 目标）；半径查询（r∈[4,24]）1.03–1.11 µs/次（平均命中 67.8、候选 193），朴素 O(N²) 81.4 µs/次（约 74×）；动态 move/remove/insert 46.6 ns/op（每 tick 1 万次移动 ≈0.47 ms）。**这是 HashMap 原型口径、非 8×8 CSR**；CSR 计数排序应更快 `[待验证]`，且 2,000 可见个体若每 tick 全查 ≈2.1–2.2 ms（须分频 2–4 + 相位错开，〔R0:C-04/STG-3〕）。
- 约束：`delta` 用 `BTreeMap`、`gone` 用 `BTreeSet`（迭代序确定）；查询结果不得直接按哈希/桶顺序进入裁决；覆盖层按 `len(delta)+len(gone) > live/4` 触发重建，避免无限膨胀。

### 7. 影响图 / 势场：粗格双缓冲更新与 Context Steering 公式

```text
# 粗格：CELL=4 或 8；1024² → 256² 或 128²；i16 量化 [0, 4096] 或 [-32768, 32767] 分来源缩放
# 双缓冲：tick t 读 old，写 new；来源事件在阶段 2 写入 new（火/敌对/巨兽/领地/战斗）
new[x,y] = clamp_i16( old[x,y] * DECAY + Σ_{s in sources} strength_s * kernel((x,y) - pos_s) )
# 其中 DECAY = 0.995–0.999/tick 或按分频（每 8 tick 一次：DECAY_8 = DECAY^8）；kernel 取 3×3 线性衰减或双线性落点
# 事件写入示例：火灾中心 +400 半径 8 格衰减；龙/巨兽 +600 半径 16；战斗 +200；领地归属 +100（周期刷新）
# 读取：danger(cell) = new[cell/CELL]；Context Steering：
for i in 0..12 { dir = angle(i*30°); interest[i] = max(0, dot(dir, to_target)) ; danger[i] = sample_map(pos + dir*probe) }
chosen = argmax_i (interest[i] - DANGER_WEIGHT * danger[i])          // 12 方向；可再叠加单位间距排斥
```
- 依据：`15-ss14-docs:.../npcs.md:113-114`（12 方向 Interest − Danger）；`12-mindustry` `AvoidanceProcess` 双缓冲（报告 §2.4）与 `Pathfinder.getTargetTile` 叠加 `avoidance`（`Pathfinder.java:414-428`）；`18-cataclysm-dda:src/scent_map.cpp:59,81`（定点扩散 + 衰减）；`20-powder-toy` `CELL=4` 粗格（`SimulationConfig.h:10-11`）。
- 数值注意：`i16` 加法前先做范围检查；多来源叠加钳制；DECAY 用定点 `u16` 或每分频一次，避免 `f32` 漂移影响哈希；影响图不参与 `world_hash`（纯 AI 读数）或按整数四舍五入后再入哈希 `[设计]`。
- 明确不用于：逐格 A* 代价、`PassGrid::step()`、流场权重（这些只看地形/建筑/`Blockers`）。

### 8. 失效键与缓存公式

```text
# 三类失效源（研究稿 §4.7）
Chunk.rev        : u64   // 地形/建筑/植物等世界内容修改，完整递增；替代“全局修订号”
Blockers.hash    : u64   // 火场/敌对单位/施工区等临时阻断，独立哈希，不进 Chunk.rev
RouteKnowledge.v : u32   // 个人已知地图版本（桥断/修好/新路），只在个人规划时混合

FlowKey  = hash(goal_set_hash, profile_id, layer, blockers_hash, region_id, min_chunk_rev)
RouteKey = hash(from, to, profile_id, layer, regions_hash, blockers_hash)
RouteCache.get_valid(from, to, ...): 命中后校验路径经过的 chunk.rev 未超缓存时的 rev；每 K=8 步主动 validate_remaining；
  每步提交前 can_contact(cur, next)；校验失败 → BlockedReason::Stale → 发新请求并标记旧条目失效
分区粗图失效：rev[part] 变 → 重算该分区 comp + 相邻 portal + 粗路线缓存中经过该分区的条目
```
- 依据：`14-space-station-14:...PathfindingSystem.cs:227` 的 `DirtyChunk`；`12-mindustry:...Pathfinder.java:111,191` 的 100 ms 节流与 `ControlPathfinder.java:85` 的 1 s 失效检查；`35-dfhack` 的 `MapCache` 5 脏位 + `WriteAll`（`MapCache.h:332-336`）；`36-df-structures:df.world.xml:717` 的 `reindex_pathfinding`；`06-rim-rs` 的 `structure_revision/roof_revision` 缓存模式（REPORT §4.5）。
- 铁律：缓存条目带“构建时版本”，取用时验证；派生缓存（`PathGrid`/`Regions`/`RouteCache`/`FlowField`/`KnownGrid` 派生量）**不入档**，读档后按最新 `rev` 重建（`06-rim-rs` 的 `SaveGame` 明确排除 `path_grid`/`regions`/`lamps` 等派生，REPORT §(8)）。

### 9. 参数总表（预算口径以 `CONTRACTS-R0.md` v0.2 为唯一权威；性能数字为原型实测 EV-P07…P12）

| 参数 | 建议值 | 来源/备注 |
|---|---:|---|
| 阶段 4 规划（4u 效用 + 4p 路径） | 1024² 峰值 0.80 ms = 4u 0.30 + 4p 0.50；常规 0.50 = 0.20 + 0.30（512² 0.50 / 2048² 1.80） | 〔R0:C-04/STG-4〕、〔R0:C-04/STG-4U〕、〔R0:C-04/STG-4P〕；GAP-P17 已按 §4.2.1 关闭，旧“规划 0.80 vs 路径 0.50 待裁”不再成立 |
| `BUCKET` / `PART` / `LAYERS` | 8 格 / 32 格 / 6 | 草案 09；Mindustry 簇 12（小图对照）；Veloren Region 512 |
| `C_STRAIGHT` / `C_DIAG` | 10 / 14 | 草案 09；`06-rim-rs` 用速度换算 `clamp(60/speed,1,450)`；`18-cataclysm-dda` 256/362（同 10/14 的 ×25.6 缩放） |
| `ASTAR_BUDGET_DEFAULT` / `MAX` | 384 / 2048 扩展 | 草案 09；`08-dwarfcorp` `MaxExpansions=10000` 为上限对照；实测短距超 384 仅 0.5%、长距超 384 为 944/1000（EV-P10/P11）→ 仅适用短距 |
| `SLICE_EXPANSIONS` | 64/次 poll | 研究稿 §4.9；`PERF_BUDGET.md` §3.4；Veloren 每帧 250–750 次展开、`max_iters` 四档 |
| PathQueue 预算 | 常规 0.20–0.40 ms 摊销（常规取 0.30 ms）；规划内峰值子预算 0.50 ms；`path_ms_p95 ≤ 1.0 ms` 为峰值上限/硬守卫 | 〔R0:C-04/STG-4P〕、〔R0:C-04/GATE-08〕、§4.2.1 GAP-P17 关闭口径；超限见 〔R0:C-04/DEG-03〕/〔R0:C-04/DEG-04〕；SS14 为 3 ms/256 请求（帧内并行批） |
| `MAX_PENDING_REQUESTS` / `PER_ENTITY_IN_FLIGHT` | 4096 / 1 | 研究稿 §4.9；〔R0:C-04/STG-4P〕 |
| `RETRY_MIN/MAX` / `BLACKLIST_TICKS` | 5 / 60 tick；180 tick | 研究稿 §4.9；前作“5–8 步重试” |
| `FLOW_REGION` / `FLOW_CACHE_MAX` | 256×256 / 8 场 | 草案 09；8 场 ≈2.6 MB（256²，〔R0:C-04/MEM-05〕 口径 320 KB/场） |
| 流场构建预算 | 目标 8 ms/场（整场）或单片 ≤1 ms；60 Hz 循环；刷新节流 100 ms；**实测** 256² BFS 建场 median 1.96 ms、p95 2.40 ms → 1 ms/tick 分片 2–3 帧 | **源码核验**：`12-mindustry:...Pathfinder.java:26,28,111`（不是 12 ms/30 FPS）；实测 EV-P12（`prototype-results.md:41-42`）；生产 Dijkstra 更慢 `[待验证]` |
| HPA* 后台预算（如采用） | 12 ms/帧、30 FPS、失效检查 1 s | `12-mindustry:...ControlPathfinder.java:82,84,85,88` |
| `CACHE_ROUTES` / `CACHE_WAYPOINTS` / `CACHE_COMPS` | 2048 / 524,288 / 1024 | 草案 09 §1.2（前作经验上限） |
| 重开余量 | `ceil(C_STRAIGHT*0.8) = 8` | `06-rim-rs:path.rs:351` |
| `A*` 预算（体素/3D 可选） | 500 / 5,000 / 25,000 / 75,000；每帧 250/400/500/750 | `16-veloren:common/src/path.rs:1035`（PathLength 四档） |
| 影响图粗格 / 衰减 | CELL=4–8，i16，DECAY 0.995–0.999/tick 或每 8 tick 一次 | `20-powder-toy:SimulationConfig.h:10-11`；衰减为 `[设计]` |
| 站点/区域图（聚落间） | 站点图 A*：250 次迭代；车内 tile A*：1000 次 | `16-veloren:rtsim/.../movement.rs:5,102` |
| 空间哈希实测（对照，非 CSR） | 10 万点构建 3.29 ms（32.9 ns/点）；半径查询 1.03–1.11 µs/次；动态 46.6 ns/op | EV-P07/P08/P09（`prototype-results.md:35-38`、`PERF_BUDGET.md` §2.1）；`FxHashMap` 口径，CSR 待验证 |


## 选型决策树 / 决策矩阵

### 9.1 按场景的推荐（决策树）

```text
Q1 世界是否规则瓦片、2D 为主？
├─ 是 → Q2 规模？
│   ├─ 小规模原型（≤128²，<100 移动体，单层）
│   │     → 二维稠密数组 + 单层 A*（预算 512，可同步）；不建流场、不建分区；空间索引用“格→实体”列表或 8×8 桶即可。
│   ├─ 中等规模单机（256²–1024²，100–2000 具名个体 + 数万抽象乡民）
│   │     → 8×8 空间桶 CSR + 32×32 分区连通 + 局部 A*（poll 384/2048）+ 共享目标流场（≤8 场，256² 区域）
│   │       + PathQueue（常规 0.30 ms/tick 摊销、规划内峰值子预算 0.50 ms、守卫 ≤1.0 ms P95，〔R0:C-04/STG-4P〕、〔R0:C-04/GATE-08〕）+ RouteCache（2048）+ 影响图（4×4 i16 双缓冲）+ Context Steering 12 方向。
│   ├─ 大规模/多人（>2000 在场实体，专用服务器）
│   │     → 在中等方案上加：HPA* 粗路线缓存 + Portal、流场/粗图后台构建 + Arc 发布（或帧内 rayon 只读批处理）、
│   │       PVS/兴趣管理裁剪查询范围、按距离/关注度降频（rtsim 层走站点图，不进逐格寻路）。
│   └─ 体素/3D 殖民地（可挖可建）
│         → 16³ 体素块 + 能力表 Profile + 3D `Astar::poll`（四档 max_iters）+ 站点/房间图分层 + 局部 Octree 传送门；
│           不要把 2D 的流场直接搬进 3D（内存 × 高度）。
└─ 否 → Q3 是否为“省/站点/车道”图结构？
    ├─ 大战略省份图（17-project-alice）→ 省邻接图模板 A*，按用途 0.25–1.0 启发系数；连通域洪水填充；无坐标寻路。
    ├─ 城市路网（19-citybound）→ Link/landmark 分布式路由或中心化图 A*；路口拓扑离线推导；不要每车一条 Actor 线程。
    └─ 连续空间/自由移动（20-powder-toy、24-alien 风格）→ 不用寻路；局部 steering/神经网络/物理；空间索引用网格链 + 位图。
```

### 9.2 决策矩阵（✓ 推荐 / ⚠️ 可选或受限 / ✗ 不推荐）

| 技术 | 小规模原型 | 中等单机（目标档） | 大规模/多人 | 体素 3D | 宏观图（省/站点/车道） | 关键理由与锚点 |
|---|---|---|---|---|---|---|
| 单层全图 A*（同步） | ✓ | ✗ | ✗ | ✗ | ✗ | 小图够用；≥256² 或候选多即尖峰（`06-rim-rs` 每候选 A*、整图分配 `path.rs`；`18-cataclysm-dda` pad 过小） |
| 局部 A* + `poll` 分帧 | ⚠️ | ✓ | ✓ | ✓ | ⚠️（图 A* 更合适） | `16-veloren:astar.rs:158`；`14-space-station-14` 3 ms/256 请求；`12-mindustry` HPA* 请求 |
| 加权/误差启发 A* | ⚠️ | ⚠️（只在紧急/长路） | ⚠️ | ✓ | ⚠️ | `08-dwarfcorp:AStarPlanner.cs:343`；`07-keeperrl:shortest_path.cpp:290`；需标近似并对照 Dijkstra |
| 32×32 分区连通 + Portal 粗图 | ✗ | ✓ | ✓ | ⚠️（按层/体素块） | ✗（已有省图） | `06-rim-rs:region.rs:22,202`；`12-mindustry:ControlPathfinder.java:88`；`01-ashfolk:land-areas.ts:499` |
| HPA* 粗路线缓存 | ✗ | ⚠️（研究稿 SA-26 列为增补） | ✓ | ⚠️ | ✗ | `12-mindustry:ControlPathfinder.java:88`；需 Portal ≤4、误差上界 CI、缓存按分区 rev 失效 |
| 反向流场（共享目标） | ✗ | ✓ | ✓ | ✗（3D 内存大） | ✗ | `12-mindustry:Pathfinder.java:26,217,545`；`prototype/sim-core/src/path.rs:273`；256²=320 KB/场 |
| 路线缓存 LRU + 逐段校验 | ⚠️ | ✓ | ✓ | ✓ | ✓ | `12-mindustry:ControlPathfinder.java:130`；`10-project-porcupine` LRU 未接入是反例 |
| 8×8 空间桶 CSR + 位图 | ⚠️（可简化为每格列表） | ✓ | ✓ | ⚠️（按 y 切片） | ✗（图节点无坐标） | 草案 09；`24-alien:OccupancyGrid.cuh:11`；`prototype/sim-core/src/spatial.rs:24` |
| 四叉树 / DynamicTree | ✗ | ⚠️（物理宽相位/视口） | ⚠️ | ⚠️ | ✗ | `12-mindustry:EntityGroup.java:54`；`14-space-station-14:EntityLookupSystem.cs:237`；业务查询仍走网格/数组 |
| 节点内嵌寻路状态（cycle/cookie） | ✗ | ⚠️（池化 + 单线程时） | ✗（不可并发） | ⚠️ | ✓（图节点少） | `13-widelands:routeastar.h:67` 明言同经济不可并发两场；适合串行逻辑线程的图 A* |
| 影响图 / 势场（粗格双缓冲） | ✗ | ✓（打分 + steering） | ✓ | ⚠️（3D 粗格） | ⚠️（区域级） | `15-ss14-docs:npcs.md:113-114`；`12-mindustry` AvoidanceProcess 双缓冲；项目群无完整 AI 影响图实现（低置信） |
| JPS / JPS+ | ✗ | ✗ | ✗ | ✗ | ✗ | 42 份材料零实现；与变权地形不兼容（研究稿 §4.3）；仅均匀代价 profile 若实测热点再评估 |
| D* Lite / 增量重规划 | ✗ | ✗ | ⚠️（目标/地形高频变化且流场不适用） | ⚠️ | ✗ | 项目群零实现；优先用“局部 A* + 流场重建 + 退避”替代 `[设计]` |

## 避坑清单

> 每条：坑 — 现象/后果 — 代表项目锚点 — 规避做法。标 `[已核验]` 的为本次回读源码/报告确认。

1. **每候选一次 A* / 无区域预筛** — 工作分配时对每个候选跑 `find_path`，候选一多，单 tick 成本 = 候选数 × 搜索量，思考阶段被拖垮 — `06-rim-rs:crates/rimworld_sim/src/work.rs:211-233`（`can_reach` 对每候选 A*）、`work.rs:562-569`（全量过滤物品）`[已核验]` — 先用区域/房间/连通分量过滤（`work.rs:486` 的 region BFS 版本、`01-ashfolk` 的 `isWithinWalk`），多候选货源用多源 A* 一次求最近（`13-widelands:src/economy/router.cc:111`）。
2. **改一格就重建整张寻路图 / 整场流场** — 玩家连续建造/神力改地形时帧时间尖峰，寻路系统成为隐藏瓶颈 — `06-rim-rs` 的 `refresh_path_grid()` 任意变化全量重建；`12-mindustry:Pathfinder.java:201` 注释“this is super slow and forces a refresh for every tile changed”`[已核验注释]` — revision 驱动分区懒重算 + 100 ms 节流（`Pathfinder.java:111`）+ 簇/脏块（`ControlPathfinder.java:85`、`14-space-station-14:PathfindingSystem.cs:227`）。
3. **主线程读、后台线程写同一 Map** — 偶发崩溃/读到半成品场，作者用 `catch(Exception ignored)` 掩盖 — `12-mindustry:ControlPathfinder.java:126-130`（“TODO: very dangerous usage; it is accessed from the main thread, it is written to on the pathfinding thread”）、`:1205-1210`（`catch(Exception ignored)` 注“rare crash due to remove() elsewhere”）`[已核验注释]` — 发布式只读副本（`Pathfinder.java:545` 的完成拷贝）或双缓冲原子交换（`AvoidanceProcess`）；禁止跨线程共享可变容器；不要吞异常。
4. **寻路线程非池化 / 超上限同步回退** — 超限时寻路在模拟主线程跑，一次迁徙/袭击可把一帧拖到 >40 ms；每次 `new boost::thread` + `new TCODPath` 的分配与创建开销 — `09-goblin-camp:Source/Entity/NPC.cpp:1736-1746`（`pathingThreadCount<12` 起线程，否则 `tFindPath(..., false)` 同步）`[已核验 1740 行]` — 用固定预算的同线程分帧队列（`PathQueue` + `Astar::poll`），不临时建线程；若用线程池，也要有排队与预算。
5. **报告/二手常量未回源码** — 把 Mindustry 流场预算写成“12 ms/30 FPS”，照此定预算会低估/错配调度；真实是 `Pathfinder` 8 ms/60 Hz、`ControlPathfinder` 12 ms/30 Hz — `12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,28` vs `reports/12-mindustry/REPORT.md` §15/§(9) 与 `APPENDIX.md` 表 131–132`[已核验]` — 预算/常量必须回读源码行并注明版本/快照；本专题已修正并写入 INBOX。
6. **`Unknown` 当 `No`** — 预算耗尽被误判为不可达，单位永远不去该目标或频繁换目标 — `16-veloren:common/src/astar.rs:47,57,62` 区分 `Exhausted` 与 `None`；`14-space-station-14:PathfindingSystem.cs:123` 用 `Continuing` 保留未完成请求`[已核验]` — `PathResult` 三态/四态（`Found/No/Unknown` 或 `Path/Exhausted/Pending/None`）；`Unknown` 走退避重试/流场/粗搜，`No` 才换目标/进黑名单。
7. **同步即时重寻路 / 每步重规划** — 路被挡立刻重跑 A*，拥塞时形成重算风暴 — `06-rim-rs` 报告 §9 记 `sim.rs:4205-4208` 路径被阻立即重寻路；`01-ashfolk` 用 `futileReplans` 3 次无进展才 `giveUp`（`movement.ts:562-594`，报告 §4.7）`[已核验报告]` — 失败退避（5–8 tick、指数上限 60）、同目标 3 次进黑名单 180 tick、卡住判定（2.5 s 无进展）与有效重规划。
8. **路径只验第一步 / 永不复核** — 桥被拆、门关闭后单位仍沿旧路径走到断点才停（草案 09 §8.3 前作教训） — 草案 09 §8.3 明列；`06-rim-rs` 的 `NextStep` 同源问题 — 路线缓存带版本 + 每 K=8 步 `validate_remaining` + 每步提交前 `can_contact` 复核；失败发 `BlockedReason::Stale`。
9. **寻路状态写在全局节点上导致不可重入** — 同一经济/同一图两次寻路交错会互相清状态；Widelands 明言“currently impossible to have two RouteAStar instances running concurrently” — `13-widelands:src/economy/routeastar.h:66-67` `[已核验]` — 状态归请求/实例所有（`Astar` 每请求或槽位复用 `epoch`），节点只存只读拓扑；并发查询时用池化状态（`Pathfields` 池）也只在单线程串行。
10. **每次搜索 O(area) 分配/清零** — 250×250 地图高频搜索时 GC/分配成为热点 — `06-rim-rs` 报告 §4.5 记 `path.rs:357-368` 每次搜索分配面积大小 `Vec<Node>`；`26-worldengine` 的 open 表线性扫 + 10,000 上限 — 复用 `g/parent/stamp` 数组 + `epoch` 懒删除（`prototype/sim-core/src/path.rs:132,151`；`07-keeperrl:shortest_path.cpp:33`；`17-project-alice:province_templates.hpp:197`）。
11. **包围盒/裁剪过小** — A* 在过小矩形里找不到路，绕远路或误判不可达；CDDA 源码自嘲 `pad=16 // Should be much bigger - low value makes pathfinders dumb!` — `18-cataclysm-dda:src/pathfinding.cpp:560` `[已核验]` — 包围盒至少覆盖起终点 + 足够外扩（KeeperRL 用 `margin=15` 且只用于带能力的次优搜索，不哲学裁剪）；或用分区粗图替代裁剪。
12. **“无尽堆”或超深链** — 每格实体无上限堆叠时查询与遍历退化；ALIEN 的 `ObjectGrid` 单格最多 10 跳、`DensityGrid` 8 位计数会回绕 — `24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:63,134`、`DensityGrid.cuh:52-65`（报告 §12 缺陷 4/12）`[已核验链上限]` — 链/桶容量显式上限并告警或溢出到次级结构；位域计数留足位宽；自研 `SmallVec<[u64; 8]>` 溢出到堆但必须计数。
13. **线性扫描替代空间索引** — 实体上千后 `nearest`/`at cell` 变成 O(N) 热点 — `05-stella-dei:src/simulation/planet.zig:667-679`（`TODO: add a BSP`）`[已核验]`；`06-rim-rs` 的 `pawn_at`/`pawn(id)` 线性扫（报告 §4.5）；`19-citybound` 无空间索引 — 每层 8×8 桶 + 每格占用表 + 块存在位图；点查 O(1)、最近邻环形扩张。
14. **缓存未接入或永不失效** — `10-project-porcupine` 写了容量 20 的 LRU 但全库无调用点（等于没有）；另一头是缓存不校验导致走旧路 — `10-project-porcupine:Assets/Scripts/Pathfinding/`（报告 §4.4）`[已核验报告]` — 缓存要有明确接入点、命中率与失效指标（`RouteCache` 命中/失效计数进基准），并由测试覆盖“缓存命中后地形变化仍正确”。
15. **寻路状态/派生数据入档或读档不重建** — 存档体积膨胀、版本迁移困难；读档后缓存与地图不一致 — `06-rim-rs` 读档重建 `path_grid`/`regions`（报告 §(8)）；`01-ashfolk` 导航不入档、读档全量 `rebuild()`（Agent Note） — 派生缓存全部 `#[serde(skip)]`，读档后按 revision 懒重建；只存纯数据的个人知识（`KnownGrid`）与黑名单/退避计数。
16. **流场/缓存维度硬编码队伍或目标上限** — Mindustry `Flowfield[256][maxCosts][maxFields]`、`Cluster[256][][][]` 硬编码 256 队伍，用 `Seq`/稀疏 Map 替代才可扩展 — `12-mindustry:Pathfinder.java:98,217`；`ControlPathfinder.java:113` — 队伍/势力/目标类型用可增长容器或显式设计上限并写进文档；`HashMap`/`IntMap` 只做按 key 查，迭代不进裁决。
17. **`HashSet`/`HashMap` 迭代顺序进裁决、随机混入寻路** — 同种子两次结果不同，回放/校验和分叉 — `06-rim-rs` 刻意用 `BTreeMap` 与固定顺序；`09-goblin-camp` 抽签式随机不可复现（SUMMARY 避坑） — 排序容器、全序比较器、结果按 ID 排序；寻路算法不取随机数；禁止 `thread_rng`/`Math.random`（术语 T43/T44）。
18. **影响图当寻路代价 / 逐格场重复** — 每次战斗/火焰变化使所有流场与路线失效，缓存收益清零；且不同物种的危险观不同，一张场无法共享 — 反推自 `12-mindustry` `FlowKey` 失效面与 `15-ss14-docs` 的 steering 定位；项目群无完整反例 — 影响图只做打分/避让（粗格 i16 双缓冲）；临时的火/敌对作为 `Blockers` 独立哈希进 `FlowKey/RouteKey`（冲突 4/7）。
19. **直线可达性只测“落点在可走格”** — 线段穿墙/穿水却被判可直达，单位卡在墙前 — `01-ashfolk` 用 `traceHops` 逐格查 `Passage.Ground`、桥面 0.5 m 采样（`land-areas.ts:154-166,392-406`，报告 §4.7）`[已核验报告]` — LOS 用整数 DDA/超覆盖格步进，对角精确过角时两侧列都检查（草案 09 §4）；终点不可走先吸附到最近可走点（`SNAP_RADIUS`）。
20. **忽略失败原因与可观测性** — 只看“没动”无法区分是没请求、预算耗尽、不可达还是被阻挡 — `14-space-station-14` 的 `PathResult::Continuing` 与异步返回；`01-ashfolk` 的 `futileReplans`/`giveUp` — 每实体保留 `BlockedReason { Unreachable, Unknown, Stale, Cooldown, NoStep }`、队列长度/扩展数/命中率/平均时延作为调试面板与基准指标；决策解释里可直接显示。


## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 对齐 `synthesis/blueprint/SHARED_CONTEXT.md` 的 Rust 内核 + Bevy 视图、蓝图草案 09 章与 `research-sim-ai-pathfinding-perf.md` §4.11 的 SA-21…SA-30。工作量按 1 人估算；风险指“做错后返工/难测”的程度。

### Must（P0，首个可玩闭环前必须落地）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| M1 | 建立 `wb_path` crate 与 `PassGrid` 契约 | `trait PassGrid { size(); stand(cell, layer, &Profile); step(from, to, layer, &Profile) -> Option<u32>; }`；`Profile{id, mode: Walk|Swim|Sail|Fly|Burrow, climb_dm, wade_dm, swim_max, ice, fire, door, dig, clearance, fly_min_alt, sight/hear/night_sight}`；`wb_path` 不依赖 `wb_world`/`Chunk`/Bevy（研究稿 §1.2 依赖表）；`WorldMap` 在 `wb_world` 实现 `PassGrid`（含地形/建筑/门/水/火） | 草案 09 §1/§3；`08-dwarfcorp:...CreatureMovement.cs:23`（能力表）；`16-veloren` 体素 `Profile`；`07-keeperrl:position.cpp:1158` | 2–3 人日；风险低（接口先行，后补实现） |
| M2 | 8×8 空间桶 CSR + 覆盖层 + 块存在位图 + 每格占用表 | `SpatialIndex{bw,bh,starts,ids,delta:BTreeMap,gone:BTreeSet,needs_rebuild_at}`；`rebuild` O(n) 计数排序，桶内按 ID 升序；`BlockPresence` 每 32×32 块每层 16×u64；`Occupancy` 每格 `u32`（层+占用者）；`for_each_in_rect`/`for_each_in_radius`/`nearest` 环形扩张；查询结果排序后入裁决 | 草案 09 §2；`24-alien:ObjectGrid.cuh:62-63`、`OccupancyGrid.cuh:11,24-29`；`prototype/sim-core/src/spatial.rs:24`；`14-space-station-14:EntityLookupSystem.cs:237`（仅物理借用） | 3–5 人日；风险中（覆盖层重建阈值/确定性排序要测试） |
| M3 | 局部 A*：整数代价、`poll` 分帧、三态结果、穿角与固定邻居序 | `C_STRAIGHT=10/C_DIAG=14`、octile 启发、`Node{f,g,cell}` 全序（f 小→g 大→cell 升序）、`stamp/epoch` 复用、穿角要求两侧可走；`AStarJob` + `Poll{Pending,Found,No,Unknown,Cancelled}`；`budget=384/2048`、每片 64 扩展；每步 `can_contact` 复核；`Unknown` 退避 | 草案 09 §5；`06-rim-rs:path.rs:14,71,218,350-355`；`prototype/sim-core/src/path.rs:132,151`；`16-veloren:common/src/astar.rs:47,158` | 4–6 人日；风险中（重开余量/启发可采纳性/预算语义需单测与对拍） |
| M4 | 32×32 分区连通分量 + Portal 粗图 + `No/Unknown` 判定 | `PartComps{comp:Vec<u16>, rev:u32, portals}`；分区内 4 邻域 BFS；公共边扫描每对每 `(profile,layer)` ≤4 条最小代价 Portal；粗图 Dijkstra 平局按 `(part, comp)` 升序；`same_part && comp==comp → 局部 A*`；粗图不连通 → `No`；跨区 → 粗路线 + 段内预算 256；粗路线 LRU 按分区 rev 失效 | 草案 09 §7；`06-rim-rs:region.rs:22,152,202,442`；`12-mindustry:ControlPathfinder.java:88`；`01-ashfolk:land-areas.ts:499`；研究稿 §4.4/§4.6 | 5–8 人日；风险中高（Portal 生成/段内失败回退/误差上界 CI） |
| M5 | 路径请求队列 `PathQueue` + 失败降级梯 + `BlockedReason` | 4 优先级桶 + `in_flight` 每实体 ≤1；每 tick 常规 0.30 ms 摊销（0.20–0.40）、积压且阶段 4 有余量时可用峰值子预算 0.50 ms、`path_ms_p95 ≤ 1.0 ms` 为硬守卫（〔R0:C-04/STG-4P〕、〔R0:C-04/GATE-08〕、§4.2.1）；单片 64 扩展；超限按 〔R0:C-04/DEG-03〕/〔R0:C-04/DEG-04〕 降级并记 `path_backlog`；降级：直连→缓存→A*→流场→粗搜→退避→局部避障；`MAX_PENDING=4096`；`BlockedReason{Unreachable,Unknown,Stale,Cooldown,NoStep}` 进调试面板/决策解释 | 研究稿 §4.2/§4.9；`PERF_BUDGET.md` §3.3/§3.4/§3.6；`14-space-station-14:PathfindingSystem.cs:71,78,123`；`16-veloren:common/src/path.rs:1035`；`01-ashfolk` `futileReplans`（`movement.ts:562-594`）；EV-P10–P12 | 4–6 人日；风险中（预算统计/取消/优先级饥饿要测） |
| M6 | 动态障碍与失效：三类失效源 + revision 分区懒重算 + 逐段校验 | `Chunk.rev:u64`；`Blockers.hash:u64` 独立；`RouteKnowledge.v:u32`；编辑事件 O(1) 标脏本格/邻格/分区；`FlowKey/RouteKey` 公式；`RouteCache.get_valid` + 每 K=8 步 `validate_remaining`；派生缓存 `#[serde(skip)]` 读档重建；`reindex_pathfinding` 类全局强制标志 `[设计]` | 研究稿 §4.7；草案 09 §8；`14-space-station-14:...PathfindingSystem.cs:227`；`35-dfhack:MapCache.h:332-336`；`36-df-structures:df.world.xml:717`；`06-rim-rs` 派生重建（REPORT §(8)） | 4–6 人日；风险高（漏失效 = 穿墙/走进火；要有“改一格→缓存失效”属性测试） |
| M7 | 确定性契约与测试基线 | 寻路全整数、无随机、无 `HashMap` 迭代入裁决；`Astar`/`FlowField` 结果与参考 Dijkstra 对拍；`spatial_vs_bruteforce`；分帧结果与整次 A* 一致；请求预算耗尽不产生非法步；同种子回放 hash 一致；`alloc_per_step` 断言零分配（`Counting` 分配器） | 草案 09 §10/§11；研究稿 §4.11 SA-30；`06-rim-rs` 的确定性边界（REPORT §(7)）；`17-project-alice:tests/pathfinding_tests.cpp`（报告 §15） | 3–5 人日；风险低（越早越省） |
| M8 | 生产基准与 GAP 回填（`wb_headless bench`） | 原型实测已落盘（`synthesis/blueprint/prototype-results.md` §sim-core；`evidence-ledger.md` v1.1 §7.2 EV-P07…P12），但为 256²/FxHashMap/开发机口径，非 CSR、非分层、非 Dijkstra；本项用 `wb_headless bench` 在 1024²、2,000 具名下测 `path_ms_p95`（门禁 ≤1.0 ms，〔R0:C-04/GATE-08〕）、`path_requests_issued/completed/unknown/pending`、`flow_fields_built`、`spatial_rebuilds`、`alloc_per_step`、阶段 4 P95，关闭 GAP-P17/P18 的路径项；补 8×8 CSR vs `FxHashMap`（EV-P07 结论 4 待验证）、10/14 代价 Dijkstra 流场（EV-P12 待验证）、32×32 分层长途（EV-P11 结论 5 待验证） | `prototype-results.md:35-42,57-76`；`evidence-ledger.md:411-416`；`PERF_BUDGET.md` §2.1/§2.4/§3.3/§3.4/§5；`CONTRACTS-R0.md` §4.2/§4.6 | 3–5 人日；风险低（无 bench 时不得用原型数字冒充实测验收） |

### Should（P1，首个可玩版本内）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| S1 | 反向流场发布器 + 共享目标集 | `FlowField{key,region,dist:Vec<u32>,next:Vec<u8>}`；反向 Dijkstra/8 邻 BFS（不穿角）；`FlowKey`；同模拟线程分帧构建（在 4p 预算内单片 ≤1 ms；实测 256² BFS 建场 1.96 ms → 2–3 帧，EV-P12），完成后 `Arc<FlowField>` 发布；`FLOW_CACHE_MAX=8` LRU；查询前复核 `grid.step`；共享目标：回城/取水/觅食/集结/逃难；同一目标缓存窗内 ≥5 查询即走流场（EV-P12 盈亏平衡） | 草案 09 §6；`12-mindustry:Pathfinder.java:26,28,111,217,545`；`prototype/sim-core/src/path.rs:273,292`；`prototype-results.md:41-42`；〔R0:C-04/STG-4P〕 | 4–6 人日；风险中（内存/失效/多目标集） |
| S2 | 影响图（4×4 或 8×8 粗格 i16 双缓冲）+ Context Steering 12 方向 | 粗格 `i16` 数组双缓冲；DECAY 与来源强度表；事件写入（火/敌对/巨兽/领地/战斗）；读数：效用 `exposure`、steering `Danger[12]`、宏观粗格；不入寻路代价；不入或整数化入 `world_hash` `[设计]` | `15-ss14-docs:npcs.md:113-114`；`12-mindustry` `AvoidanceProcess` 双缓冲（REPORT §2.4）；`18-cataclysm-dda:scent_map.cpp:59,81`；`20-powder-toy:SimulationConfig.h:10-11` | 3–5 人日；风险中高（覆盖薄弱、需调参、防过期） |
| S3 | 多 Z 层与 Profile 能力表扩展 | `Layer{Ground,Water,Bed,Air,Cave,Sky}`；Cave/Sky 每 32×32 块存在位图 + 稀疏格；层间显式 `Transfer`（上船/进洞/起飞/降落/爬梯）；`Profile` 增 `door/dig/clearance/fly_min_alt`；挖掘走 `WorldMap::edit` 事件 | 冲突 6 裁决；`08-dwarfcorp:MoveType.cs:9`；`16-veloren` 3D 体素；`07-keeperrl` MovementType；`10-project-porcupine` 5 层 | 5–8 人日；风险中（跨层边、稀疏层、存档/派生重建） |
| S4 | 路线缓存 `RouteCache` + 黑名单 + 逐段校验 | `RouteCache{entries, lru}`；`validate_remaining`；黑名单 180 tick；`Stale` 事件；`rosources` 统计命中/失效/平均剩余长度；容量 2048 路线/524,288 路点 | 草案 09 §8；`12-mindustry:ControlPathfinder.java:130`；`06-rim-rs` `light_key`/`room_temps` 的 revision 缓存模式（REPORT §4.5） | 3–4 人日；风险中（缓存一致性测试） |
| S5 | 区域图/站点图与宏观路由（聚落、商路、小队长途） | 聚落/站点为节点、道路/航线为边的图；站点内 tile A*、站间图 A*（边权 = `Track.cost`）；无路退直线；与 rtsim/宏观层用稳定 ID 连接；可选 landmark/地标路由（仅当路网万级节点） | `16-veloren:rtsim/.../movement.rs:5,102`；`17-project-alice:province_templates.hpp:174`（省图 A*）；`19-citybound:pathfinding/mod.rs:13,53`（landmark 路由，谨慎） | 4–6 人日；风险中（与 08/09/14 专题的商路/交通边界） |
| S6 | `KnownGrid` 个人知识 vs 世界真相 | `KnownGrid` 包装 `PassGrid`，只暴露“该实体已知的桥/路/火/分区”；知识更新事件携带 `(cell, flag, version)`；规划用 `KnownGrid`，提交时用真实 `PassGrid` 复核；与 05 章 `Belief` 同步 | 草案 09 §9；研究稿 §4.11 SA-28；`07-keeperrl` `KnownTiles`（报告 §4.5） | 3–5 人日；风险中（知识过期/误判可接受但需可解释） |

### Nice（P2，按需）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| N1 | HPA* 粗路线缓存与误差上界 | 在 32×32 分区粗图上增加 `(from_part,to_part,profile,layer) → Vec<PartId>` LRU；Portal 数量限制；CI 用全图 Dijkstra 对照 1.5×/1.2× 误差目标；观察器显示“近似” `[设计]` | 研究稿 §4.4/§4.11 SA-26；`12-mindustry:ControlPathfinder.java:88` | 3–5 人日；风险中（误差与 Portal 质量） |
| N2 | 大区域流场分帧状态机与 `Budgeted` 切片 | 同模拟线程跨 tick 的“生成器”状态机：每 tick 在 4p 预算内取 ≤1 ms 切片推进前沿（〔R0:C-04/STG-4P〕），保存游标；与 `PathQueue` 优先级共享预算；预算耗尽不破坏确定性 | 研究稿 §1.3/§4.5；`14-space-station-14:AtmosphereSystem.Processing.cs:620,682,700`（跨帧状态机范式）；EV-P12（1.96 ms → 2–3 帧） | 2–4 人日；风险低 |
| N3 | 调试与可观测面板 | 显示：队列长度/每实体 `BlockedReason`/最近 10 条路径/分区 `rev` 与 comp 图/流场热图/影响图热图/扩展节点计数/预算使用；`--play` 脚本化回放（06 模式）复现寻路路径 | `06-rim-rs:app/script.rs`（UI 回放）；`05-stella-dei` 数据视图；`01-ashfolk` 调试覆盖层（SUMMARY） | 2–4 人日；风险低 |
| N4 | JPS / D* Lite 的可选评估 | 仅在“纯均匀代价 profile（飞行/道路）”且实测 A* 成为热点时评估 JPS；D* Lite 仅在“地形频繁变化且目标固定、流场不适用”的场景评估；均先写失败记录与基准，不进入主线 | 研究稿 §4.3（JPS 不采用、不引用为证据）；42 份材料零实现 | 评估 1–2 人日；风险高（易引入复杂度而无收益） |
| N5 | 动态障碍 `Blockers` 的“可见性/敌我”过滤 | `FlowKey` 含 `blockers_hash`，但 `Blockers` 按阵营/物种生成（火对所有、敌对单位只对某些阵营）；避免“一只敌对兔子让全图流场失效” | 研究稿 §4.7 三类失效源；`15-ss14-docs` 的 `pathflags` 按实体能力给代价（`npcs.md:122-143`） | 3–4 人日；风险中 |

## 证据锚点汇总

> 以下锚点均在 `repos/<id>/` 回读确认存在（行号以 2026-12-17 仓库快照为准；不同 commit 可能漂移，检索以“符号名 + 路径”为准）。原型锚点在 `prototype/sim-core/`。二手报告结论已在正文标注“报告 §x”。

### A. 寻路算法与区域/分区（源码核验）

1. `06-rim-rs:crates/rimworld_sim/src/path.rs:14` — `IMPASSABLE = 10_000` 哨兵；`:71` `can_step` 对角穿角检查；`:218` `struct Frontier` 4 叉堆；`:350-355` `reopen_margin` 与 octile 启发式 `0.58579004`。
2. `06-rim-rs:crates/rimworld_sim/src/region.rs:22` — `REGION_SIZE = 12`；`:152` `Regions::build`；`:202` `flood`；`:442` `traverse` 上限 BFS。
3. `06-rim-rs:crates/rimworld_sim/src/work.rs:211` — `can_reach`（每候选 A*）；`:486` `closest_thing_reachable`（区域 BFS）。
4. `07-keeperrl:shortest_path.cpp:31` — `revShortestLimit = 15`；`:33` `DistanceTable`（版本号）；`:72` `margin = 15`；`:120` `priority_queue<QueueElem>`；`:256` `makeShortestPath`；`:290` “Use a suboptimal, but faster pathfinding.”；`:298-299` 包围盒 `intersection`。
5. `07-keeperrl:position.cpp:1158` — `Position::getNavigationCost`（5.0 / 1+strength/10 / 10 / ∞）。
6. `07-keeperrl:sectors.cpp:38` — `Sectors::add` 合并；`:98` `getDisjoint` 分裂；`field_of_view.cpp:53-70` 四象限 `Visibility`。
7. `08-dwarfcorp:DwarfCorp/Tools/Planning/AStarPlanner.cs:343` — `f = g + weight*(heuristic + 100 if no vehicle)`；`:352` `MaxExpansionsReached`。
8. `08-dwarfcorp:DwarfCorp/Tools/Planning/PlanService.cs:47` — `MaxExpansions`；`:75` `NumPathingThreads`；`:96` 取消谓词 `Subscribers.Find(...)`。
9. `08-dwarfcorp:DwarfCorp/Components/AI/MoveType.cs:9` — 15 种 `MoveType`；`CreatureMovement.cs:23` `Actions: Dictionary<MoveType, ActionStats>`。
10. `12-mindustry:core/src/mindustry/ai/Pathfinder.java:26` — `maxUpdate = 8 ms`；`:28` `updateFPS = 60`；`:111` `refreshIntervalMs = 100`；`:217` `cache = new Flowfield[256][maxCosts][maxFields]`；`:341` `updateFrontier(data, maxUpdate)`；`:545` `System.arraycopy(weights → completeWeights)`；`:407-428` `hasComplete ? completeWeights : weights` + `avoidance`。
11. `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:82` — `maxUpdate = 12 ms`；`:84` `updateFPS = 30`；`:85` `invalidateCheckInterval = 1000`；`:88` `clusterSize = 12`；`:126-130` “very dangerous usage … LongMap<FieldCache> fields”。
12. `13-widelands:src/economy/routeastar.h:67` — “impossible to have two RouteAStar instances running concurrently”；`:106-125` `mpf_cycle`/cookie；`:157-158` closed cookie 判定；`:193` `AStarZeroEstimator`。
13. `13-widelands:src/logic/pathfield.h:45` — `CookiePriorityQueue<Pathfield, LessCost>`；`:74` `PathfieldManager`；`src/logic/map.cc:1105` `MutexLock kPathfinding`；`:2076-2079` `calc_cost` 整数坡度公式。
14. `14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71` — `PathTime = 3 ms`；`:78` `PathTickLimit = 256`；`:114-118` `ArrayPool.Rent` + `Parallel.For`；`:121-123` `PathResult.Continuing`；`:227` `DirtyChunk`。
15. `16-veloren:common/src/astar.rs:47` — `PathResult`；`:158` `poll(iters, ...)`；`common/src/path.rs:1035` `max_iters` 四档；`rtsim/src/rule/npc_ai/movement.rs:5` `ASTAR_ITERS=1000`；`:102` `Astar::new(250, ...)`。
16. `18-cataclysm-dda:src/pathfinding.cpp:252` — `straight_route`；`:533` 调用；`:560` `pad = 16` 注释；`:652` 启发 `new_g + 2*rl_dist`。
17. `19-citybound:cb_simulation/src/transport/pathfinding/mod.rs:13` — `trait Link`；`:53` `can_be_landmark && predecessors().len() >= MIN_LANDMARK_INCOMING`；`:136,203` `IDEAL_LANDMARK_RADIUS`；`:276` `hops_from_landmark`。
18. `01-ashfolk:src/simulation/agents/land-areas.ts:13` — `AREA_SIZE = 40`；`:23` `STRAIGHTENING_LOOKAHEAD = 32`；`:24` `SNAP_RADIUS = 120`；`:44` `walkingCost`；`:111-112` `linkAreas/findRegions`；`:499` `#linkAreas`。
19. `10-project-porcupine:Assets/Scripts/Pathfinding/Pathfinder.cs:82` — `FindPathToInventory` 房间级 A* 后单格 A*；`:126` Dijkstra 回退。
20. `11-porcupine-fork:Assets/Scripts/Pathfinding/Path_AStar.cs:29` — `maxPathTime` 早停；`Path_RoomGraph.cs:12` 房间图；`Path_TileGraph.cs:88` 以 `PathfindingCost > 0` 判可走。
21. `17-project-alice:src/provinces/province_templates.hpp:174` — `make_path_to_prov`；`:197` `static thread_local open_queue`；`:200` `tagged_vector` 缓存；`:294` `direct_distance * HeuristicModifier`。
22. `25-fantasy-map-generator:src/utils/path-utils.ts:340` — `findPath`；`:350` `FlatQueue`；`src/model/economy/routes-generator.ts:283` Urquhart 注释；`:286` `calculateUrquhartEdges`。
23. `26-worldengine:worldengine/astar.py:65` — `_get_best_open_node` 线性扫；`:128` `counter > 10000` 上限。
24. `09-goblin-camp:Source/Entity/NPC.cpp:1740` — `boost::thread pathThread(...)`；DEEP_DIVE §4.3 记 `pathingThreadCount < 12` 否则主线程同步。
25. `09-goblin-camp:Source/Eden/Map.cpp:510` — `Map::CalculateFlow`；`:555` `priority_queue`；`:778` `Map::UpdateCache`；`:779` `boost::unique_lock<shared_mutex> writeLock(cacheMutex)`；`Include/Goblin/Eden/Map.hpp:42` `cachedTileMap`；`:48` `changedTiles`；`:206` `cacheMutex`。

### B. 空间索引、位图与占用（源码核验）

26. `12-mindustry:core/src/mindustry/entities/EntityGroup.java:54` — `tree = new QuadTree<>(...)`；`:58` `map = new IntMap<>()`；`:101-111` `fixedUpdate` 定义（报告称全仓未调用）。
27. `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:73` — `EntityLookupSystem`；`:237` `DynamicTree` 创建；`:328` 按 `BodyType` 选树。
28. `24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:62-63` — `atomicCAS(_mapHead[slot], -1, globalIndex)` + `for (level < 10)`；`:134` 邻域遍历 `level < 10`。
29. `24-alien:source/Engine/Impl/Kernels/OccupancyGrid.cuh:11` — 32×32 粗块注释；`:24-29` `_tiles`（uint64 位图）+ `_blocks`（块位图）。
30. `25-fantasy-map-generator:src/model/economy/markets-generator.ts:138` — `quadtree<Burg>(...)`。
31. `prototype/sim-core/src/spatial.rs:24` — `SpatialHash`；`:51` `insert`；`:90` `query`（10 万点、格边长 16、64×64 桶）。
32. `05-stella-dei:src/simulation/planet.zig:667-679` — `getNearestPointTo` O(N) 线性扫，源码 TODO “add a BSP”。
33. `07-keeperrl:bucket_map.h`（`CreatureBucketMap`，报告 §4.5 引用）；`territory.h:11-37` `PositionSet`/`extendedCache`（报告）。
34. `36-df-structures:df.block.xml:276-299` — `path_cost`（256/362）、`path_tag`、`walkable`、`map_edge_distance`；`df.world.xml:184` `boundary_heap[80000]`；`:717` `reindex_pathfinding`。
35. `35-dfhack:library/modules/Maps.cpp:1078` — `Maps::getWalkableGroup` 读 `block->walkable`；`:1111` `canWalkBetween`。

### C. 缓存、失效与派生重建（源码核验/报告）

36. `35-dfhack:library/include/modules/MapCache.h:332-336` — 5 个脏位；`:266` `setDesignationAt`；`library/modules/MapCache.cpp:1354` `WriteAll()`。
37. `06-rim-rs:crates/rimworld_sim/src/sim.rs:469-485` — `pawn(id)`/`pawn_at` 线性扫（报告 §4.5 同时指出无四叉树/哈希桶）；`work.rs:562-569` 每次 `try_issue_job` 全量过滤物品（报告）。
38. `14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:166` — `PathResult.Continuing` 分支；`:183` `ArrayPool.Return`。
39. `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:130` — `LongMap<FieldCache> fields`（打包 `long` 键缓存）；`:256` `fields.remove(field.mapKey)`。
40. `16-veloren:common/src/region.rs:51` — `TETHER_LENGTH = 16`；`:62-64` `REGION_LOG2 = 9` → `REGION_SIZE = 512`。
41. `03-worlds:Assets/Scripts/WorldEngine/Territory.cs:39` — `_innerBorderCells`；`:44` `_enclosedAreas`；`:166` `SetCellToAdd`；`:208` `SetCellToRemove`；`:235` `AddCells`；`:250` `RemoveCells`。

### D. 影响图 / 避让 / 文档与原型（源码核验/文档）

42. `15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:113-114` — Context Steering 12 方向 `Interest`/`Danger`；`:128` 图更新约 0.45 s；`:132-133` 4×4 面包屑合并多边形；`:138` Portal。
43. `18-cataclysm-dda:src/scent_map.cpp:59` — `decay()`；`:81` `shift()`；`src/horde_map.h:39-51` 四个活跃度桶（报告 §5.3）。
44. `20-powder-toy:src/SimulationConfig.h:10-11` — `CELL=4` 粗格（报告 §2`SimulationConfig.h:10-41`）。
45. `01-ashfolk:src/simulation/agents/land-areas.ts:65,90` — `#cellsPerArea = max(1, round(AREA_SIZE / cellSize))`；`:103` `#cellCost` 写入。
46. `16-veloren:common/src/path.rs:1035-1069`（报告 §15.6）— `max_iters` 500/5000/25000/75000 与每帧 poll 250/400/500/750；`rtsim/src/rule/npc_ai/movement.rs:3-73` 站点内地形代价表（Plaza/Road/Path 1.0、Field 8、Hazard 50、建筑 5、非门禁建筑 10000）。
47. `12-mindustry:core/src/mindustry/ai/Pathfinder.java:60-92` — `costTypes` 代价表（ground/legs/water/neoplasm/hover）；`:382-437` `getTargetTile` 8 邻选最小。
48. `09-goblin-camp:Include/Goblin/Eden/Map.hpp:53,59` — `cachedTile()` 读写接口（寻路线程读快照，主线程写脏集后在 `UpdateCache` 同步）。
49. `prototype/sim-core/src/path.rs:16` — `DIR8` 常量序；`:132` `struct AStar`（`g/parent/stamp/epoch/heap`）；`:151` `pub fn search`（懒删除、epoch、不穿角、重开无余量）；`:244` `validate_path`（路径连续/不穿角/代价一致性断言）；`:273` `struct FlowField`；`:292` `pub fn build`（8 邻 BFS，`next` 255）。
50. `prototype/sim-core/src/path.rs:1-10` — 文件头声明微基准：256×256、20% 障碍、1000 次查询、A* 与流场互校验；实测结果见 `synthesis/blueprint/prototype-results.md:16-55`（3 次完整运行）与 `synthesis/blueprint/evidence-ledger.md:411-416`（EV-P07…P12）。
51. `prototype/sim-core/src/spatial.rs:1-4` — 文件头声明：10 万点、世界 1024×1024、格边长 16（64×64 桶）、与朴素 O(N²) 对照。
52. `synthesis/blueprint/research-sim-ai-pathfinding-perf.md:505-660` — §4 寻路与空间索引裁决（空间索引选型、A* poll、JPS 评估、HPA*、流场发布、区域图、动态障碍、多 Z 层、请求调度、影响图、SA-21…SA-30）。
53. `从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:16-26,32-98,279-366,390-450` — 草案 09 常量、8×8 桶 CSR、A*、流场、分区、缓存、知识。
54. `synthesis/blueprint/prototype-results.md:35-42,57-76` — sim-core 实测：空间哈希构建/查询/动态（EV-P07/P08/P09）、A* 长/短距（EV-P11/P10）、流场单目标/共享目标（EV-P12）、结论 4/5（§57-66）与 `[待验证]` 清单（§68-76）；口径：i7-12700H/20T、Win11、3 次运行中位、约 50% 背景负载。
55. `synthesis/blueprint/evidence-ledger.md:411-416` — v1.1 §7.2 正式登记行 EV-P07…EV-P12（7 列：数字/来源/戳/口径/引用章/备注）；`【原型实测·开发机】`。
56. `synthesis/blueprint/PERF_BUDGET.md:61-66,149-176,194` — §2.1 实测总表（EV-P07…P12）；§3.3 阶段预算 vs 实测（planning 0.80＝路径 ≤0.50＋效用 ≤0.30）；§3.4 各子系统（PathQueue 1.0 ms/tick P95 与参数）；§3.6 降级顺序。
57. `synthesis/blueprint/CONTRACTS-R0.md` v0.2 §4.2/§4.2.1/§4.2.3/§4.6（行号随版本滚动，按行号 ID 引用）— `C-04/STG-4`（1024² 峰值 0.80＝4u 0.30＋4p 0.50；常规 0.50＝0.20＋0.30）、`C-04/STG-4U`、`C-04/STG-4P`（常规摊销 0.20–0.40、峰值子预算 0.50、PathQueue 1.0 ms P95 峰值上限/硬守卫）、`C-04/DEG-03`/`DEG-04`、`C-04/BUD-PATH`、`C-04/GATE-08`、`R0-DEC-09`（GAP-P17 关闭口径）；`C-02/SYS-0032`（`PATH`，阶段 4，每请求单片 64 扩展）。

> 统计：源码/原型核验锚点 50+ 条，覆盖 22 个项目与 1 个原型；实测锚点 EV-P07…P12 见条目 54–57；二手报告锚点（未逐行回读但用于叙述）已在正文以“报告 §x”标注，不计入上表。

## 覆盖缺口与置信度

1. **原型实测已落盘，但只覆盖 256² 原型口径**：`synthesis/blueprint/prototype-results.md` §sim-core（2026-12-17，3 次完整运行，i7-12700H/20T、约 50% 背景负载）与 `evidence-ledger.md` v1.1 §7.2 已给出 EV-P07…P12：空间哈希 10 万点构建 3.29 ms（32.9 ns/点）、半径查询 1.03–1.11 µs/次、动态 46.6 ns/op；A* 短距 median 8.6 µs / p95 27.8 µs、长距 median 381 µs / p95 1.38 ms；流场 256² BFS 建场 median 1.96 ms / p95 2.40 ms、回溯 0.5–0.8 µs（`prototype-results.md:35-42`、`evidence-ledger.md:411-416`、`PERF_BUDGET.md` §2.1/§3.3/§3.4）。仍 `[待验证]`：8×8 CSR 计数排序 vs `FxHashMap`（10k 外推 0.33 ms 贴近 0.3 ms 目标）、10/14 代价 Dijkstra 流场（比 BFS 慢）、32×32 分层长途、生产代码在 1024²/2,000 具名下的 `path_ms_p95`；所有原型数字只回答“量级是否可信”，不是验收阈值（`PERF_BUDGET.md` §0.2；DR-06 须标 `[原型未迁移]`）。
2. **影响图/势场覆盖薄弱（T69）**：42 份 SUMMARY 与回查的 REPORT 中，没有完整的“AI 影响图”实现；仅有 `12-mindustry` 避让势场（双缓冲，报告 §2.4）、`15-ss14-docs` 的 Context Steering 文档、`18-cataclysm-dda` 气味场（无风、千回合停更）、`20-powder-toy`/`24-alien` 的粗格场作为类比。本专题对影响图的设计（4×4–8×8 i16 双缓冲、衰减率、来源强度）是 `[设计]`，置信度中低，需原型调参与可读性验证。
3. **JPS 零实现、D* Lite 零实现**：术语表 T70 与 G08 已确认 JPS 仅在 `06-rim-rs` ESSENCE 被提为“更高性能可选”，42 份材料无实现；D* Lite 同样零实现。本专题“不采用/不引用为证据、仅均匀代价时再评估”的裁决基于此；若后续外部资料证明 JPS+ 在均匀代价大地图的价值，需补实验，不改变“变权地形不适用”的结论。
4. **HPA* 仅 `12-mindustry` 一例**：`ControlPathfinder` 的 12×12 簇是唯一完整的 HPA* 实现证据；`01-ashfolk` 的区域图与 `06-rim-rs` 的 12×12 Regions 属“区域/连通分量”而非严格 HPA*（Portal 边最小代价与簇内走廊细化不同）。研究稿建议的“Portal ≤4、粗路线缓存、误差 1.5×/1.2× CI”是 `[设计]`，尚未实测。
5. **`12-mindustry` 二手报告与源码常量不一致（已核验修正）**：REPORT/APPENDIX 的“流场 12 ms / 30 FPS”与源码 `Pathfinder.java:26,28`（8 ms / 60 Hz）冲突；`12 ms/30 FPS` 属 `ControlPathfinder.java:82,84`。已在“附加：二手报告与源码常量冲突”与 INBOX 记录。其余 Mindustry 数字（256 队伍、100 ms 节流、1 s 失效检查、`Pathfinder.java:201` 注释）回读源码一致。
6. **`08-dwarfcorp` 的“Dig 邻接已注释、挖掘只作任务”** 来自 SUMMARY/REPORT，未在 `repos/` 逐行核对；不影响结论（能力表包含 Dig 但寻路不直接改世界）。
7. **`14-space-station-14` 的 `Parallel.For` 与 3 ms 软截止** 已核验（`PathfindingSystem.cs:71,78,118,123`），但“256 请求/3 ms 在服务器负载下的真实 P95”无实测（报告 §局限自述未见独立基准）。
8. **`07-keeperrl` 的扇区实现细节**：`Sectors::add`/`getDisjoint` 锚点已核验，`Position::updateConnectivity` 遍历所有 `MovementType` 的线性热点来自 DEEP_DIVE §1.8 与报告 §8.4，未逐行回读 `position.cpp:1062-1077` 全文；结论方向可信。
9. **`19-citybound` 的 landmark 路由**：`mod.rs` 锚点已核验，但 `ROUTING_TIMEOUT_AFTER_CHANGE=15` 的常量值与“15 tick 合并拓扑变更”来自报告；`kay` 运行时源码不在仓库，消息时序为使用侧归纳。
10. **`01-ashfolk` 的导航重建触发**（`navigation.ts:52-73` `rebuildIfChanged`、`movement.ts:291-311` 偏转、`simulation.ts:785-791` 水位全量重建）来自 REPORT/Agent Note，未逐行回读对应文件（`land-areas.ts` 已核验）。
11. **`17-project-alice`、`03-worlds`、`25-fantasy-map-generator`、`24-alien`** 是“旁证型”项目：只用于“宏观图 A*/连通域/quadtree/位图空间索引”的对照，未覆盖其寻路以外的调度/经济细节。
12. **`36-df-structures`/`35-dfhack` 是逆向结构/工具视角**：`df.block.xml` 的 `path_cost/path_tag/walkable` 与 `reindex_pathfinding` 是“闭源引擎行为的外部结构证据”，不是源码级算法实现；只能证明“DF 在块内缓存寻路数据并在地图变化后重建”，不能证明其具体 A* 变体（报告亦标 `[推断]`）。
13. **多 Z 层/体素**：`08-dwarfcorp` 的 3D 寻路已读源码级锚点（`MoveType.cs:9`、`CreatureMovement.cs:23`、`AStarPlanner.cs:343`），但“Dig 邻接已注释”“PlanService 线程数=2”等来自报告；`18-cataclysm-dda` 的 21 层 `level_cache` 内存数字来自报告 §6.1，未独立测算。
14. **`prototype/sim-core` 的实测是 `FxHashMap` 口径，不是 8×8 CSR**：`spatial.rs:24` 用 `FxHashMap<u64,Vec<u32>>` 均匀网格（cell=16，世界 1024²），EV-P07/P08/P09 只说明“哈希桶 vs 朴素 O(N²)”的差距（查询约 74× 快），不能直接外推 CSR 的常数；`prototype-results.md` 结论 4 明确建议生产用固定 8×8 桶 + 池化 CSR，计数排序应更快 `[待验证]`。
15. **预算口径已由 R0 v0.2 关闭（GAP-P17），PERF_BUDGET 部分段落仍是旧口径**：`CONTRACTS-R0.md` v0.2 §4.2/§4.2.1/§4.2.3/§4.6（`C-04/STG-4`、`STG-4U`、`STG-4P`、`DEG-03`、`DEG-04`、`GATE-08`、`R0-DEC-09`）现文为 1024² 规划峰值 0.80 ms＝4u 0.30＋4p 0.50（常规 0.50＝0.20＋0.30）；PathQueue 常规 0.20–0.40 ms 摊销（常规取 0.30）、规划内峰值子预算 0.50、`path_ms_p95 ≤ 1.0 ms` 为峰值上限/硬守卫。`PERF_BUDGET.md` §3.3 仍写“预算冲突/待裁决”、`CONTRACTS-R0-SUMMARY.md` 仍写旧“规划 1.00＝0.30＋0.70”，以 R0 主表行号为准；本专题已统一引用 〔R0:…〕 编号，不再并列数字权威。

**总置信度**：寻路分层/预算/发布式并发/缓存失效/空间索引用网格桶（高，源码级多方互证）；性能量级（中–高：EV-P07…P12 原型实测，但为 256²/开发机/FxHashMap/BFS 口径，生产 CSR、分层长途、Dijkstra 流场 `[待验证]`）；HPA* 具体参数与影响图/势场（中低，单例/设计）。

## 详实附录索引

- 本专题 Agent Note：[`notes/implemented/architecture/2026-12-17-theme-07-pathfinding-spatial-index.md`](notes/implemented/architecture/2026-12-17-theme-07-pathfinding-spatial-index.md)（Status: implemented；首选路线、适用边界、备选对手与后果/重访信号）。
- 蓝图研究与约束：
  - `synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（§4 寻路与空间索引 §4.1–§4.11；§5.8 `prototype-results` 回填协议；SA-21…SA-30）。
  - `从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md`（常量、8×8 CSR、A*、流场、32×32 分区、缓存、`KnownGrid`、预算/测试）。
  - `synthesis/blueprint/SHARED_CONTEXT.md`（Rust 内核/Bevy 视图、世界规模与预算开放问题 Q6）。
  - `synthesis/blueprint/CONTRACTS-R0.md` v0.2（§4.2 阶段表、§4.2.1 GAP-P17 关闭口径、§4.2.3 降级触发、§4.6 硬门禁：`C-04/STG-4`、`STG-4U`、`STG-4P`、`DEG-03`、`DEG-04`、`BUD-PATH`、`GATE-08`、`R0-DEC-09`）。
  - `synthesis/blueprint/PERF_BUDGET.md`（§2.1/§2.4 实测总表、§3.3 阶段预算 vs 实测、§3.4 各子系统、§3.6 降级、§5 GAP 清单）。
  - `synthesis/blueprint/prototype-results.md`（§sim-core L16–L76：3 次运行、结果表、结论 4/5、`[待验证]`）。
  - `synthesis/blueprint/evidence-ledger.md` v1.1（§7.2 EV-P01…P16；本专题引用 EV-P07…P12）。
  - `synthesis/CONFLICT_PRESCAN.md`（G08、G02/G12/G14/G16/G22；C21/C22；Top30 #3/#4/#12）。
  - `synthesis/TERMINOLOGY_GLOSSARY.md`（T53–T71、T68 空间索引、T69 影响图、T70 寻路族、T71 流场；D 节禁止混用词对 #26/#27）。
- 证据深读（均已回读片段并引用）：
  - `reports/06-rim-rs/REPORT.md`（§4.5 寻路/区域/空间索引、§(5)(6) 实体与寻路问答、§9 瓶颈、§(8) 存档派生重建）、`DEEP_DIVE_thinktrees_jobs_bevy.md`（§2 Job 与寻路入口、`start_job`、`can_reach` 成本）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`。
  - `reports/07-keeperrl/REPORT.md`（§4.5 寻路/空间/视野/扇区、§8.3–8.4 优化与瓶颈）、`DEEP_DIVE_ai_ecology_squads.md`（§1.8 寻路/视野/空间查询）、`ESSENCE.md`、`APPENDIX.md`。
  - `reports/08-dwarfcorp/REPORT.md`（§4.4 寻路、§6.1 体素）、`DEEP_DIVE_voxel_plan_ai.md`（§1 体素地形、§3 规划服务）、`ESSENCE.md`、`APPENDIX.md`。
  - `reports/12-mindustry/REPORT.md`（§2.4 异步物理、§4.2 分组/索引、§6/§(5)(6) 实体与寻路问答、§15 避坑）、`APPENDIX.md`（A4 `Flowfield`、C2/C3 伪代码、参数表）、`ESSENCE.md`、`notes/`。
  - `reports/13-widelands/REPORT.md`（§3 寻路与命令、§5 经济、表 6-6 寻路结构、§12 优化）、`ESSENCE.md`、`APPENDIX.md`。
  - `reports/14-space-station-14/REPORT.md`（§4.4 寻路、§4.6 交互与空间查询、§15 问答、§资源预算表）、`APPENDIX.md`。
  - `reports/18-cataclysm-dda/REPORT.md`（§4.4 寻路、§5.1–5.4 overmap/horde、§6.1 地图层级、§(6) 寻路问答）。
  - `reports/19-citybound/REPORT.md`（§4.4 寻路与空间索引、§4.5 路口推导）、`ESSENCE.md`、`APPENDIX.md`。
  - `reports/09-goblin-camp/REPORT.md`、`DEEP_DIVE_jobs_matching_economy.md`（§4.25Hz/寻路限额）、`ESSENCE.md`。
  - `reports/01-ashfolk/REPORT.md`（§4.7 寻路与运动、§4.8 神力）、`notes/implemented/architecture/2026-12-17-two-level-navigation-and-steering.md`、`ESSENCE.md`。
  - `reports/24-alien/REPORT.md`（§4.6 工作队列与空间索引、§(5)(6) 问答、§12 缺陷 4/12）、`DEEP_DIVE_gpu_kernels_evolution.md`。
  - `reports/25-fantasy-map-generator/REPORT.md`（§4.4 寻路与空间索引、§5.5 道路与交通、§5.7 战斗）、`DEEP_DIVE_politics_culture_names.md`。
  - `reports/03-worlds/REPORT.md`（§5.4 区域/领地/路线）、`reports/16-veloren/REPORT.md`（§4.3 离屏移动/寻路/导航、§15.6 寻路/空间查询问答）、`reports/17-project-alice/REPORT.md`（§3 省图、§(6) 寻路问答）。
  - `reports/10-project-porcupine/REPORT.md`（§4.4 两级寻路）、`reports/11-porcupine-fork/REPORT.md`（§寻路）、`reports/15-ss14-docs/REPORT.md`（§NPC 章节）、`reports/35-dfhack/REPORT.md`（§4.3 空间索引、§(6) 问答、§10 经验 8/9）、`reports/36-df-structures/REPORT.md`（§3/§4 分块与寻路堆）、`reports/05-stella-dei/REPORT.md`、`reports/26-worldengine/REPORT.md`（§性能陷阱）。
- 原型源码与实测：`prototype/sim-core/src/path.rs`、`spatial.rs`、`sched.rs`、`main.rs`；实测 `synthesis/blueprint/prototype-results.md` §sim-core（L16–L76，3 次运行）；`synthesis/blueprint/evidence-ledger.md` v1.1 §7.2（EV-P01…P16，本专题引用 EV-P07…P12）；`synthesis/blueprint/PERF_BUDGET.md` §2.1/§2.4/§3.3/§3.4/§3.6；`synthesis/blueprint/CONTRACTS-R0.md` v0.2 §4.2/§4.2.1/§4.2.3/§4.6（`C-04/STG-4`、`STG-4U`、`STG-4P`、`DEG-03`、`DEG-04`、`BUD-PATH`、`GATE-08`、`R0-DEC-09`）。

