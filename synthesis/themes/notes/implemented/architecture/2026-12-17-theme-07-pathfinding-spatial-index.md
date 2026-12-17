# Agent Note: 专题 07 推荐技术路线：寻路、空间索引与影响图

Status: implemented

## Problem

《新世界盒》目标是 1024² 瓦片、32×32 分块 SoA、10 tick/s、单步 4 ms 预算、2000 具名个体 + 数万抽象乡民 + 大量动物的世界；玩家用神力实时改变地形、水域、墙体、火场与聚落。移动与查询层必须同时满足：① 查找邻居/半径/矩形目标 O(1) 或接近 O(1)；② 大地图长距离寻路不拖垮单 tick；③ 批量群体（回城、取水、觅食、集结、商路）共享计算；④ 地形/建筑/临时阻断变化后缓存可失效且不“穿墙/走进火”；⑤ 同种子同命令可复现（回放、校验和、锁步）；⑥ 支持多种移动类型（步行/游泳/航行/飞行/挖掘/穿门/体型净空）与少量 Z 层；⑦ 失败可解释、可退避、可降级到局部避障。同时，项目群 42 份材料中 JPS、D* Lite 零实现，影响图/势场仅有零散避让场与文档（术语表 T69/T70），不能把未验证的机制当作既有证据。

## Decision

**推荐路线（首版默认，适用于 256²–2048² 瓦片、100–2000 在场个体的单机/确定性内核）**：

1. **空间索引**：`wb_path` 内每层 8×8 网格桶 CSR（`starts` 前缀和 + 桶内按永久 ID 升序的 `ids`）+ 覆盖层（`BTreeMap` delta / `BTreeSet` gone，超过 `live/4` 重建）+ 每 32×32 块每层 16×u64 存在位图 + 每格占用表。所有查询输出按 ID 升序再交裁决。四叉树/BVH 不进入业务主索引，只在物理宽相位、抛射物与多边形查询时借用。依据：草案 09 §2；`24-alien` 的整数格链 + 8×8/32×32 位图（`repos/24-alien/source/Engine/Impl/Kernels/ObjectGrid.cuh:62-63`、`OccupancyGrid.cuh:11,24-29`）；`12-mindustry` 的 `EntityGroup` 把 `QuadTree` 留给 `spatial` 组、业务索引用 `IntMap`（`repos/12-mindustry/core/src/mindustry/entities/EntityGroup.java:54,58`）；`14-space-station-14` 复用物理 `DynamicTree`（`repos/14-space-station-14/RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:237`）；`05-stella-dei` 的 O(N) `getNearestPointTo` 是反例（`repos/05-stella-dei/src/simulation/planet.zig:667-679`）。

2. **局部寻路**：`AStarJob` + `poll(block=64)` 分帧；`PassGrid` 契约（`stand/step -> Option<u32>`）；整数代价 `C_STRAIGHT=10/C_DIAG=14`、octile 可采纳启发、`Node{f,g,cell}` 全序（f 小→g 大→cell 升序）、固定 `DIR8` 序、对角穿角检查（两侧可走）、`stamp/epoch` 懒删除；预算默认 384 扩展、硬上限 2048；`Poll::{Pending,Found,No,Unknown,Cancelled}`，**`Unknown` 绝不等于 `No`**。依据：`06-rim-rs`（`repos/06-rim-rs/crates/rimworld_sim/src/path.rs:14,71,218,350-355`）、`07-keeperrl` 的 `DistanceTable` 版本号与次优但快注释（`repos/07-keeperrl/shortest_path.cpp:33,290`）、`16-veloren` 的 `Astar::poll` 与四档预算（`repos/16-veloren/common/src/astar.rs:47,158`、`common/src/path.rs:1035`）、`prototype/sim-core/src/path.rs:132,151`。

3. **分层与连通**：32×32 分区（`PART`）内 4 邻域 BFS 连通分量（`u16`，`u16::MAX` 不可站），公共边生成 ≤4 条最小代价 `Portal`，粗图 Dijkstra 平局按 `(part, comp)` 升序；分区内可达走局部 A*，跨区先粗图判连通（不连通即 `No`），再粗路线 + 段内 A*（预算 256/段，失败改次优 Portal 或 `Unknown`）。分区 `rev` 变化即懒重算，**不做跨分区并查集维护**。依据：`06-rim-rs` 12×12 `Regions`/Portal/`flood`/`traverse`（`repos/06-rim-rs/crates/rimworld_sim/src/region.rs:22,152,202,442`）；`12-mindustry` `ControlPathfinder`（`clusterSize=12`、30 FPS、12 ms、1 s 失效检查，`repos/12-mindustry/core/src/mindustry/ai/ControlPathfinder.java:82,84,85,88`）；`01-ashfolk` 40 m 区域图 CSR + 连通分量 + LOS 拉直（`repos/01-ashfolk/src/simulation/agents/land-areas.ts:13,23,24,499`）。

4. **共享目标流场**：反向 8 邻 BFS/Dijkstra，`dist: Vec<u32>` + `next: Vec<u8>`（255 不可达），`FlowKey = hash(goal_set_hash, profile_id, layer, blockers_hash, region_id, min_chunk_rev)`；同模拟线程分帧构建（单片 ≤1 ms，256² 整场 ≤8 ms，约 320 KB/场），完成后发布只读（默认 `Arc<FlowField>` 由模拟线程独占；若未来后台构建，只允许“私有缓冲写完 → 原子发布”，**禁止主线程读、后台写同一容器**）；`FLOW_CACHE_MAX=8` LRU；查询每步 `grid.step` 复核。依据：`12-mindustry:Pathfinder.java:26,28,111,217,545`（**源码核验：流场 8 ms/60 Hz，二手报告误写 12 ms/30 FPS；12 ms/30 FPS 属 `ControlPathfinder`**）、反面 `ControlPathfinder.java:126-130` 的“very dangerous usage”、原型 `prototype/sim-core/src/path.rs:273,292`。

5. **请求调度与降级**：4 优先级桶 `PathQueue`（紧急/工单/常规/闲逛），每实体在途 ≤1，每 tick 1000 µs 预算轮转（P95 ≤1.0 ms），每请求单片 64 扩展；上限 `MAX_PENDING=4096`；降级梯：直连/LOS 快路径 → 路线缓存 → 局部 A* → 共享流场 → 分区粗搜 → 退避（5–8 tick，指数上限 60）→ 局部避障（Context Steering 12 方向）；`No` 换目标、同目标 3 次失败进黑名单 180 tick；`BlockedReason{Unreachable,Unknown,Stale,Cooldown,NoStep}` 进可解释 UI。依据：研究稿 §4.2/§4.9；`14-space-station-14:PathfindingSystem.cs:71,78,118,123`（256 请求/3 ms/`Continuing`）；`01-ashfolk` 的 `futileReplans` 放弃机制（报告 §4.7）；`09-goblin-camp` 12 线程非池化 + 主线程同步回退是反例（`repos/09-goblin-camp/Source/Entity/NPC.cpp:1740`）。

6. **动态障碍与缓存失效**：三类失效源分离——地图 `Chunk.rev:u64`、临时阻断 `Blockers.hash:u64`（火/敌对/施工区，不进 rev）、个人知识 `RouteKnowledge.v:u32`；`RouteKey = hash(from,to,profile,layer,regions_hash,blockers_hash)`；`RouteCache` 命中后每 K=8 步 `validate_remaining`、每步提交前 `can_contact`；失败发 `Stale` 并重请求；派生缓存（`PathGrid`/`Regions`/`FlowField`/`RouteCache`/`KnownGrid` 派生量）一律不入档、读档按 rev 懒重建；提供 `reindex_pathfinding` 类全局强制标志。依据：研究稿 §4.7；`14-space-station-14:PathfindingSystem.cs:227` 的 `DirtyChunk`；`12-mindustry:Pathfinder.java:111,191` 的 100 ms 节流；`35-dfhack:library/include/modules/MapCache.h:332-336` 5 脏位 + `MapCache.cpp:1354` `WriteAll`；`36-df-structures:df.block.xml:276-299`（`path_cost/path_tag/walkable`）、`df.world.xml:717`（`reindex_pathfinding`）；`06-rim-rs` 读档重建派生（REPORT §(8)）。

7. **多 Z 层与移动类型**：`Layer { Ground, Water, Bed, Air, Cave, Sky }` + `Profile{id, mode: Walk|Swim|Sail|Fly|Burrow, climb_dm, wade_dm, swim_max, ice, fire, door, dig, clearance, fly_min_alt, sight/hear/night_sight}`；层间切换（上船、进洞、起飞/降落、爬梯）是显式 `Transfer` 动作而非寻路边；Cave/Sky 用每 32×32 块存在位图 + 稀疏格懒分配；挖掘只在 `dig=true` 的 profile 下把“可挖但不可站”视作高代价可走格，提交时经 `WorldMap::edit` 产生地形修改事件，不直接改世界。依据：`08-dwarfcorp:Components/AI/MoveType.cs:9`、`CreatureMovement.cs:23`（能力表）；`07-keeperrl:position.cpp:1158`（按 `MovementType` 的入口代价）；`18-cataclysm-dda` 21 层 Z + `level_cache` 作反面。

8. **影响图**：不进入寻路代价。粗格（4×4 或 8×8 格一格）`i16` 双缓冲，读旧写新 + 衰减 + 事件来源权重；只服务效用 `exposure/danger`、Context Steering 的 `Danger[12]`、宏观粗格读数。依据：`15-ss14-docs` 的 12 方向 Interest−Danger（`web_refs`/`repos/15-ss14-docs/src/en/space-station-14/core-tech/npcs.md:113-114`）；`12-mindustry` `AvoidanceProcess` 双缓冲；`18-cataclysm-dda:scent_map.cpp:59,81`；项目群无完整 AI 影响图实现，参数为 `[设计]`。

**适用边界**：以上为确定性单机内核的默认路线，适用于规则 2D 瓦片 + 少量语义层 + 有实时地形编辑的上帝模拟。纯均匀代价的飞行/道路 profile 若实测 A* 成为热点，再单列评估 JPS+；目标高频变化而地形稳定时可评估 D* Lite，但不进入首版；真正 3D 体素殖民地改用体素分块 + 3D `poll`（Veloren 路线）并保留能力表与站点图分层。

**不做什么**：不采用 JPS（零实现且与变权地形不兼容）；不把影响图/势场塞进 `PassGrid`；不采用 Widelands 式“寻路状态内嵌图节点”（同图两次寻路不可并发，`13-widelands:src/economy/routeastar.h:67`）；不把流场/粗图放后台线程写同一可变 Map；不让 `Unknown` 退化为 `No`；不用 `HashMap` 迭代序参与平局打破。

## Alternatives considered

- **全图精确 A*（每次请求跑到出结果，或只加一个简单预算）** — 最强论据：实现最短、结果最优、边界最少，`06-rim-rs` 用它做到与 RimWorld 逐格一致（`repos/06-rim-rs/crates/rimworld_sim/src/path.rs:332-420`），`08-dwarfcorp` 的加权 A* 也在体素上工作良好；小地图/少实体时它就是正确答案。不选为默认的原因：1024² 上单次远距离搜索展开节点可达数万，`06-rim-rs` 自己每候选 A*（`work.rs:211-233`）、每次搜索按面积分配 `Vec<Node>`、改一格重建整张 `PathGrid` 都是它的实锤瓶颈；群体共享目标与跨区移动会让单 tick 成本不可控。保留为测试对拍基线与“小规模/离线工具”选项。

- **后台寻路线程 + 发布式流场（Mindustry 路线）** — 最强论据：`12-mindustry` 已是成熟生产实现：守护线程每场 8 ms/60 Hz 推进，完成后 `completeWeights` 发布，主线程只读，群体单位每步 O(8) 选下一格（`Pathfinder.java:26,28,341,545`），受控单位另有 HPA*（`ControlPathfinder.java:88`）。不选为默认的原因：① 它需要严格“后台只写私有/主线程只读发布副本”的纪律，而 Mindustry 自己在 `ControlPathfinder.fields` 上就破了例，源码注释“very dangerous usage … accessed from the main thread … written to on the pathfinding thread”，并用 `catch(Exception ignored)` 掩盖偶发崩溃（`ControlPathfinder.java:126-130,1205-1210`）；② 与确定性单线程模拟、逐 tick 回放、锁步不相容（流场完成时机随线程调度变化）；③ 本项目的寻路总预算仅 1 ms/tick，同线程分帧已经可行。未来若做专用服务器且放弃锁步，可把“流场构建”切到发布式后台，但业务主索引与请求调度不变。

- **按通行剖面增量维护并查集扇区（KeeperRL 路线）** — 最强论据：连通分量查询 O(1)、格子变动只影响局部、`Sectors::add/remove/getDisjoint` 很完整（`repos/07-keeperrl/sectors.cpp:38,98`），且按 `MovementType` 分表，天然支持“可拆墙/可架桥/有生物占道”的动态代价（`position.cpp:1158`）。不选为默认的原因：分裂/合并代码复杂、漏更新即穿墙，`updateConnectivity` 需对所有已有扇区逐格尝试增删（`position.cpp:1062-1077`，报告 §8.4 列为线性热点）；32×32 分区懒重算的 BFS 只有 1024 格（微秒级），Revision 驱动的心智负担小得多。保留其思想用于宏观图（聚落/经济网络/领地）而非逐格连通。

- **四叉树/动态 BVH 作为业务主索引（Mindustry `EntityGroup.QuadTree`、SS14 `DynamicTree` 路线）** — 最强论据：对非均匀几何、AABB 相交、射线/视口裁剪与物理碰撞非常高效；`EntityLookupSystem` 让所有空间查询复用物理宽相位树（`EntityLookupSystem.cs:237`），`PhysicsProcess` 每轮 `tree.fill(bodies)`（报告 §2.4）。不选为默认的原因：瓦片世界的实体查询形状是“格子/小矩形/小半径、按层”，桶坐标是移位/除法，CSR O(n) 构建、迭代序天然可确定；四叉树动态更新需重填，遍历序与树形状相关，做确定性排序更麻烦；`14` 的树服务的是物理与“Filled”实体，而 `12` 的业务组（`mapping=true`）仍用 `IntMap` + 数组。保留给物理宽相位、抛射物与多边形障碍查询。

- **JPS / JPS+ 作为 A* 加速** — 最强论据：在均匀代价 4/8 邻接网格上可跳过对称路径，通常比 A* 快数倍到十倍，`06-rim-rs` 的 ESSENCE 只是把它列为“更高性能可选”。不选的原因：42 份材料零实现，无法核验；JPS 依赖“均匀代价 + 固定转向规则”，而《新世界盒》与 KeeperRL/Mindustry 同属变权地形（地形成本 10–24、涉水 ×2.5、火场/冰面/门/建筑/体型净空），套用会破坏代价语义与穿角规则（研究稿 §4.3）。仅在未来出现纯均匀代价 profile 且实测 A* 是热点时再评估。

## Consequences

- **收益**：空间查询 O(1)/O(桶+命中)，最近邻环形扩张可早停；局部寻路有预算上界，`Unknown` 与 `No` 语义清晰，失败可退避、可解释；共享目标流场让“回城/取水/觅食/集结/逃难”类群体移动从每单位 O(搜索) 降为每步 O(8)；分区连通把跨区可达性变成粗图 O(E) 判定，避免“每候选一次 A*”；revision 分区懒重算 + 三类失效源把“改一格”的代价从整图 O(area) 降到局部微秒级；全部整数/固定序/结果排序满足确定性回放与状态哈希；`Profile` 能力表使新增移动类型只需填表；影响图只做打分不污染缓存键，AI 危险感变化不会让所有流场失效。
- **代价与已知上限**：① 近似/分层不保证全局最优，需在观察器标注“近似”并用 Dijkstra 对拍控制误差；② 分区连通按 `(profile, layer)` 乘算，`comp` 内存约 2 MB/profile（1024²），懒计算与 LRU 上限 `CACHE_COMPS=1024` 必须守住；③ 流场内存约 5 B/格（256² 320 KB、1024² 5 MB），`FLOW_CACHE_MAX=8` 只是建议值，多目标集时需实测淘汰；④ 在途请求需保存搜索状态，`MAX_PENDING=4096` 与每实体 ≤1 是硬护栏；⑤ 路线缓存 + 逐段校验增加每步常量，且缓存一致性测试必须覆盖“命中后地形变化”；⑥ `Blockers` 若按阵营/物种细分会让 `FlowKey` 组合爆炸（先做全局火/障碍，再评估按阵营）；⑦ 影响图参数（粗格尺寸、衰减、来源强度）为 `[设计]`，需原型调参；⑧ 原型 `prototype/sim-core` 的 `spatial.rs` 仍是 `FxHashMap` 均匀网格而非 8×8 CSR，`prototype-results.md` 未产出，本 Note 的性能判断是源码常量与报告结论，不是实测。
- **触发重访的信号**：① 基准显示 1024²/2000 实体下寻路 P95 > 1.0 ms 或单次 A* 扩展数持续顶到 2048——先加 HPA* 粗路线缓存或调 `SLICE_EXPANSIONS`，仍不行再评估后台发布式流场/rayon 批处理；② 出现大量 `Unknown` 导致“原地发呆”——提高预算/改分区粒度/补流场目标集；③ 出现大量 `Stale` 或“走进火/穿墙”——检查三类失效源与 `Blockers` 哈希是否漏键；④ 玩家高频编辑地形时 `PathGrid`/分区重建卡帧——改为按块脏位 + 分帧切片（`Budgeted` 状态机）；⑤ 若引入真正 3D 体素或飞行/洞穴成为核心玩法——将 `Layer`+稀疏层升级为体素分块 + 3D `poll`（Veloren 路线）；⑥ 若做专用服务器且放弃锁步——评估“后台私有写 → 原子发布 `Arc<FlowField>`”，并保持“禁止主线程读、后台写同一容器”的铁律；⑦ 若影响图/steering 调参无法给出可读结果——退回简单距离/威胁打分，不让影响图进入寻路代价；⑧ 若原型实测揭示 8×8 CSR 的覆盖层重建成本高于预期——改“每 tick 全量重建”或“每块小桶 + 覆盖层”并回填本 Note。
