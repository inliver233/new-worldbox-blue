# 专题 07：寻路、空间索引与影响图

> 专题定位：为《新世界盒》的“移动与查询层”定选型、定参数、定接口——在 1024² 瓦片（32×32 分块 SoA）、万级个体、10 tick/s、单步 4 ms 预算下，给出空间索引、分层寻路（区域/分区 → A* → 流场）、路径请求调度、缓存失效与影响图的统一方案。 | 核心相关项目：06-rim-rs、07-keeperrl、08-dwarfcorp、12-mindustry、13-widelands、14-space-station-14、18-cataclysm-dda、19-citybound、09-goblin-camp、01-ashfolk；旁证：24-alien、25-fantasy-map-generator、03-worlds、16-veloren、10-project-porcupine、11-porcupine-fork、17-project-alice、35-dfhack、36-df-structures、15-ss14-docs、05-stella-dei、26-worldengine | 置信度：高（回查 22 份 REPORT/DEEP_DIVE 与 2 份蓝图研究；核验 60+ 条源码锚点，并修正 1 处二手报告常量错误；影响图部分覆盖薄弱，标记为中低置信）

## 一句话结论

首版采用“**8×8 空间桶 CSR + 存在位图 + 每格占用表**、**32×32 分区连通分量 + Portal 粗图**、**分帧可取消的局部 A*（整数代价 10/14，预算 384/上限 2048）**、**共享目标流场（发布式只读副本）**、**统一路径请求队列与失败降级梯**”；不引入 JPS/D* Lite/重库 HPA*，影响图只做效用打分与局部避让，绝不当作逐格寻路代价。

## 执行摘要（≤600 字）

项目群在寻路与空间索引上高度收敛：**没有一个大项目用“全图精确 A*”撑场面**。`01-ashfolk` 用“40 m 区域图 CSR → 区域 A* → 格 A* → LOS 拉直”；`11-porcupine-fork`/`10-project-porcupine` 用“房间图粗寻路 → 单格 A*”；`12-mindustry` 用“12×12 簇 HPA* + 直线 raycast 快路径”服务受控单位、用“反向流场 + 发布式完成副本”服务 AI 群体；`16-veloren` 用 `Astar::poll` 把一次搜索切成多帧并返回 `Pending/Exhausted`；`14-space-station-14` 把路径请求批处理为“每 tick ≤256 个、3 ms 软截止、超时保留 `Continuing`”；`07-keeperrl` 直接注明“次优但更快”（`shortest_path.cpp:290`）。反例同样清晰：`06-rim-rs` 对每个工作候选各跑一次 A*（`work.rs:211`）、改一格就重建整张 `PathGrid`；`12-mindustry` 的 `ControlPathfinder.fields` 被主线程读、寻路线程写（源码注释“very dangerous usage”，`ControlPathfinder.java:126-130`）；`09-goblin-camp` 寻路线程非池化、超过 12 个就退回主线程同步执行（`NPC.cpp:1740`）。

共识七条：① 空间索引用“网格桶 + 位图 + 占用表”分层，四叉树/BVH 只留给物理宽相位与非均匀几何（`14` 的 `DynamicTree`、`12` 的 `QuadTree`）；② 寻路必须分层并设**快路径**（相邻、直线 LOS、缓存命中）；③ 请求必须**有预算、可分帧、可取消、每实体在途 ≤1**；④ 流场只服务“同一目标集合的群体”，遵循**发布式并发**，后台写、前台只读完成副本；⑤ 动态障碍按 **revision 分区懒重算**，把地图修订、临时阻断、个人知识三类失效源分开；⑥ 寻路代价与排序**全整数、固定邻居序、全序 tie-break**，派生缓存不入档、读档重建；⑦ 影响图/势场用粗格 i16 双缓冲，仅做威胁打分与 12 方向 Context Steering 的 Danger 输入，不替代 `PassGrid`。

最大分歧在 G08 的“精确 vs 近似/预算化”及延伸出的“后台线程 vs 同模拟线程分帧”。裁决：**同模拟线程跨 tick 分帧 + 发布式只读**为默认；`rayon` 只允许在只读输入、分区私有缓冲内并行。对《新世界盒》的首要行动：新增 `wb_path` crate，把 `PassGrid` 契约、空间桶、分区连通、`AStar::poll`、流场发布器、`PathQueue` 与 `BlockedReason` 一次立起来；`prototype/sim-core` 已有 `path.rs`、`spatial.rs` 可作性能基线，但 `prototype-results.md` 尚未产出，参数须在原型实测后回填。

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
| 原型 `prototype/sim-core` | 256² A*（二叉堆+懒删除+epoch/stamp）、单目标 8 邻 BFS 流场、均匀网格空间哈希（10 万点） | 中（未出实测报告） | `prototype/sim-core/src/path.rs:31,132,151,273,292`；`spatial.rs:24,51,90` | 已有可运行微基准骨架；`synthesis/blueprint/prototype-results.md` 尚不存在，数值待回填 |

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
- 正方（精确 A*）：`06-rim-rs` 以“复刻原游戏行为”为目标，自写 4 叉堆 + 固定邻居序 + octile + 重开余量，保证与 RimWorld 路径逐格一致（`06-rim-rs:crates/rimworld_sim/src/path.rs:218,350-355`）；`13-widelands` 的逐单位 A* 用 cookie/cycle 与整数代价做到确定且低分配（`13-widelands:src/logic/mapfield.h:45`）；`08-dwarfcorp` 的加权 A* 给出“接近最优”的体素路径，`PlanService` 可取消（`08-dwarfcorp:...AStarPlanner.cs:343,352`）。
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

