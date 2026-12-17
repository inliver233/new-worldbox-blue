# Agent Note: 后台预算制模拟 —— 流场寻路、HPA* 控制寻路与四层异步物理

Status: implemented

## Problem

大地图 + 大量单位时，寻路与单位间碰撞是主线程最大的两类尖峰来源：

1. AI 单位（波次敌军、RTS 小队）需要持续朝少数目标（敌方核心、集结点）移动，若每个单位每次重新 A*，计算量与单位数×移动频率成倍增长。
2. 玩家手动控制的单位目标点任意，需要一个既能覆盖任意目标、又能在世界变化时平滑更新的寻路方案。
3. 单位互相重叠会破坏战斗与表现，但 O(N²) 圆碰撞不能每帧在主线程跑；且并行时不能读写主线程正在改的实体。
4. 主线程一帧的时间预算是固定的（60FPS 约 16ms），后台任务必须“做不完就留给下一帧”，不能阻塞主线程等结果。

## Decision

项目把重计算拆到后台线程，并约定“**后台只写自己的副本/只发布完成结果，主线程只读完成副本并搬运结果**”，辅以硬时间预算：

- **流场寻路（给 AI 大队用）**：`Pathfinder` 持有 `Flowfield[256][8][10]` 缓存（队伍×代价类型×目标类型，`core/src/mindustry/ai/Pathfinder.java:38, 52, 98, 217`）。瓦片状态打包进独立的 `int[] tiles` 位图 `packTile`（`95, 221-278`），由低优先级守护线程 `"Pathfinder"` 每 `updateInterval = 1000/30 ≈ 33ms` 循环（`29, 284-292, 324-355`）：`if(state.isPlaying()){ queue.run(); for field: if(dirty && frontier.empty){updateTargets(); dirty=false;} updateFrontier(field, maxUpdate); }`，其中 `maxUpdate = 12ms`（`82`）。`Flowfield` 有 `weights[]`（计算中）、`searches[]`（short 代数戳）、`completeWeights[]`（已完成稳定副本）、`frontier(PathfindQueue)`；主线程 `getTargetTile` 仅做 8 邻域比较并叠加避让位（`382-437, 498-548, 610-640`）。瓦片变化经 `needsRefresh` 合并，主线程每 `refreshIntervalMs = 100ms` 才把全部场标脏（`111, 187-213`）。
- **HPA* 控制寻路（给玩家操控单位用）**：`ControlPathfinder` 把地图切成 `clusterSize = 12` 的簇（`core/src/mindustry/ai/ControlPathfinder.java:88, 113-114`），另一条 `"Control Pathfinder"` 守护线程以 30FPS、`maxUpdate = 12ms`（`82-85`）维护簇内边/簇间连接（`1558-1627`）。请求 `getPathPosition` 先用 `raycast` 直线可达性快路径（结果按位置与世界变更计数缓存，`1170-1192`），否则按 `FieldIndex.get(destPos, costId, team)` 取 `LongMap<FieldCache> fields` 的局部流场（`126-130, 1196-1212`），失效时保留 `oldCache` 平滑过渡（`1583-1627`）。`PathfindQueue` 是 `int[]+float[]` 的二叉最小堆（`core/src/mindustry/ai/PathfindQueue.java:10-88`）。
- **异步物理与避让**：`AsyncCore` 固定线程池大小 = 进程数（2），`Logic` 每帧之外由 `ClientLauncher.update()`/`ServerLauncher` 监听器调用 `asyncCore.begin()` → 主线程更新 → `asyncCore.end()`（`core/src/mindustry/async/AsyncCore.java:12-91`、`core/src/mindustry/ClientLauncher.java:257-261`、`server/src/mindustry/server/ServerLauncher.java:75-79`）。`PhysicsProcess` 把单位划为 4 个互不交互的碰撞层（ground/legs/flying/underwater，`core/src/mindustry/async/PhysicsProcess.java:19-25`），每层一个 `PhysicsWorld` 在 `mainExecutor` 上跑 `world.update()`（`116-119`）：每迭代 `tree.fill(bodies)` 重建四叉树、对 `body.local` 的圆-圆重叠按质量反比推开并 `/1.25`（`186-251`）。`begin()` 先等待上一帧 futures，用 `entity.move(body.x - startX, body.y - startY)` 把后台算出的**位移**写回实体，重置 `start = entity.x/y` 后再提交本帧任务（`52-120`）。客户端只有本地单位 `body.local = true`（`94, 203-204`）。`AvoidanceProcess` 用两个 `int[]` 缓冲 + `volatile swap` 生成避让势场（`core/src/mindustry/async/AvoidanceProcess.java:12-60`）。

## Alternatives considered

- **主线程同步计算全部寻路/碰撞** — 最强理由：无并发风险，代码最简单，结果确定。被否原因：源文件中多处证据表明作者无法承受其峰值（`Pathfinder.java:82, 201` 的 12ms 预算与“super slow”TODO；独立线程 + `Thread.MIN_PRIORITY`），必须把工作摊到多帧后台。
- **后台线程直接读写主线程的实体/图结构** — 最强理由：省一次拷贝，数据实时。被否原因：`ControlPathfinder.fields` 正是这样做的反面教材：注释自认“very dangerous usage … accessed from the main thread … written to on the pathfinding thread”，读取端甚至 `catch(Exception ignored)` 掩盖“rare crash”（`ControlPathfinder.java:126-130, 1205-1210`）。物理与流场则选择了“副本/完成副本发布”的安全路线。
- **每单位独立 A*（无流场）** — 最强理由：精确、支持任意目标且无全场重算。被否原因：AI 波次目标高度集中（都去敌核），流场一次计算 N 个单位共享；作者保留 HPA* 仅用于玩家控制单位，形成“双轨制”。

## Consequences

- **收益**：主线程每帧寻路/物理耗时被 `maxUpdate=12ms` 与“单迭代物理”封顶，后台线程可跨帧推进；流场让海量 AI 单位寻路查询退化为 O(邻居数)；四层物理彼此独立可并行；物理只回写位移，主线程期间其他系统对单位的移动不会丢。
- **代价与已知上限**：`maxUpdate` 超时意味着复杂地形下流场/HPA* 结果可能延迟数帧才更新；`Pathfinder` 仍是“任何瓦片变化全量刷新”，作者自注 TODO（`Pathfinder.java:201`）；`ControlPathfinder.fields` 存在真实竞态；`AsyncCore.begin()` 要等上一帧 futures，若后台单帧超时主线程会停等（有 `PerfCounter.unitPhysicsWait` 记录，`PhysicsProcess.java:58-66`）；`PhysicsProcess` 默认单迭代（`desktopIterations = mobileIterations = 1`，`19`），密集堆叠可能未完全分开；`fixedUpdate` 未使用意味着这些系统仍与渲染帧率耦合。
- **重访信号**：若目标平台核心数/主线程卡顿成为常态，或地图/单位规模翻倍导致 12ms 预算长期完不成，应把 `ControlPathfinder.fields` 改为发布式缓存，并考虑把流场刷新按区域增量重算、物理迭代次数自适应。
