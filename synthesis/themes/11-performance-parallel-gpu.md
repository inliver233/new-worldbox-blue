# 专题 11：性能优化、并行与 GPU

> 专题定位：为《新世界盒》的模拟内核与表现层做性能选型、预算裁决与落地清单——在已锁定的“1024² 瓦片、10 逻辑刻/秒、单步 P95 ≤ 4 ms、稳态内存 ≤ 512 MiB、单线程确定性内核”约束下，回答“数据怎么摆、哪些该增量、并行放哪、GPU 放哪、瓶颈与量级是多少”。 | 核心相关项目：20-powder-toy、24-alien、22-sands-of-rust、21-sandspiel、14-space-station-14、12-mindustry、17-project-alice、18-cataclysm-dda、13-widelands、19-citybound、01-ashfolk、25-fantasy-map-generator、26-worldengine、05-stella-dei、02-gaia-maker；旁证：16-veloren、23-thrive、06-rim-rs、08-dwarfcorp、03-worlds、04-songs-of-foss、09-goblin-camp、10-project-porcupine、11-porcupine-fork、27-neighborly | 置信度：高（回查 26 份 `REPORT.md` §8 与 12 份 `DEEP_DIVE`，对 60 余条源码锚点做了 `repos/` 回读核验；自研实测数字引自 `synthesis/blueprint/prototype-results.md` §sim-core 与 `synthesis/blueprint/evidence-ledger.md` v1.1（EV-P01…P16），预算口径引自 `synthesis/blueprint/CONTRACTS-R0.md` v0.2 终稿（19:11）〔R0:C-04/STG-1…STG-SUM、STG-4、STG-4P、STG-2A、STG-2B、GATE-08；R0-DEC-09、R0-OPEN-09、R0-DEC-11〕）｜修订：R2-02/R2-05 + R0 v0.2 终稿回改（planning 峰值 0.80=4u 0.30+4p 0.50、常规 0.50=0.20+0.30；PathQueue 1.0 ms 峰值上限/常规 0.20–0.40 摊销；1024² 常规 2.32 ms/峰值 4.00 ms；时间轮 4096 桶；2026-12-17，见 `synthesis/qa/theme-11-fix-log.md`）

## 一句话结论

**模拟内核单线程确定性 + 分块 SoA + 活跃集/分频/工作量帧预算；只读阶段固定分区并行；渲染读快照并分块合批；GPU 仅做视觉层，不承载权威。**

## 执行摘要（≤600 字）

26 份项目报告的性能章节收敛出同一结论：**没有“全量每刻”还能达标的项目，所有可行方案都是“不全量”**——`14-space-station-14` 用 15 TPS + 3 ms 预算 + 游标续跑把大气切成跨帧状态机，`12-mindustry` 用低优先级线程 + 每场预算推进流场并发布完成副本，`17-project-alice` 用连续 ID 块 SIMD + 两阶段 buffer + 按日交错把月更摊到每天，`18-cataclysm-dda` 用固定活跃窗口 + uniform 子地图 + generation 判脏，`16-veloren` 用 `(seed+tick)%10` 错峰 + 累计 dt 摊平离屏 NPC，`01-ashfolk` 用 Worker 隔离 + `CellSet` 活跃集 + 每刻 32 行地表。

数据结构共识是“热列连续、冷数据旁置、句柄稳定、稀疏覆盖”：`17` 的 schema SoA（61 对象/79 关系）、`05` 的 `alignedAlloc` + `@Vector`、`18` 的 `level_cache` 平凡拷贝 + generation、`20` 的 56 B 定长 `Particle` + `life` 复用空闲链表、`12` 的 `Seq+QuadTree+IntMap`。

最大分歧有三：① **单线程确定 vs 多线程/GPU**（G16）——裁决为单线程模拟线程 + 只读阶段分块并行 + GPU 仅视觉；② **预算按墙钟还是按工作量**——凡影响裁决/回放的预算必须是“固定节点数/固定条数”，墙钟只做遥测与展示层守卫；③ **活跃集与增量做到多细**——用“分频 + 错峰 + chunk 活跃/积分两态 + 脏位图/revision”四件套，不做逐格脏表。

对《新世界盒》的首要行动：先落地 `13-性能工程与基准` 的四档预算表（512²/1024²/2048²/压力档）与 `alloc_per_step.p95 == 0` 回归门；再按 `research-sim-ai-pathfinding-perf.md` 的 8 阶段线程模型写死“2–4 阶段只读并行、5–8 串行”；并以 `synthesis/blueprint/prototype-results.md` 实测（CA 1024² 1.79 ms/2048² 7.74 ms、脏块跳过 0.408/0.982 ms、8T 并行 0.404/1.38 ms、调度 100 万条 0.103 ms 等，EV-P01…P16）校准 `PERF_BUDGET.md` 与 `evidence-ledger.md` v1.1 的预算口径；未迁移到生产内核的实测一律标 `[原型未迁移]`。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 20-powder-toy | 定长粒子池、粗格双网格、单线程固定顺序、渲染线程只读副本、FFT 引力异步 | 强 | `20-powder-toy:src/SimulationConfig.h:11`、`20-powder-toy:src/simulation/Simulation.cpp:2292`、`20-powder-toy:src/simulation/Simulation.h:38` | 235,008 粒子 × 56 B AoS + `life` 复用空闲链表 + 活前缀；空气/热降 1/16 粗格；塔尖无 GPU 计算却用“延迟一帧 + 只读快照”拿到异步收益 |
| 24-alien | GPU 三层数据模型、CUDA Graph、指针数组 GC、TO 快照、CUDA–Vulkan 零拷贝 | 强 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83`、`:198`；`24-alien:source/Engine/Impl/Kernels/Entities.cuh:664`、`:874` | 满配 58 次 kernel 启动并入一张图；每 tick ≥3 次主机同步、132 MiB 固定随机表；40 B `LightObject` 邻居镜像是最关键的带宽优化 |
| 22-sands-of-rust | GPU 块元胞自动机、四相位步进网格、规则纹理、带宽估算 | 强 | `22-sands-of-rust:shaders/compute.frag:21`、`:72` | 2×2 块整体变换天然无写冲突；WebGL1 规则上限约 255 条、浮点相等匹配；800×450 估算约 178 MB/帧（≈10.7 GB/s@60fps） |
| 21-sandspiel | 4 B `Cell`、写戳 + 奇偶扫描、CPU CA 与 GPU 流体 4 B `Wind` 接口、PBO+fence 回读 | 强 | `21-sandspiel:crate/src/lib.rs:31`、`21-sandspiel:js/fluid.js:802`、`21-sandspiel:js/glsl/velocityOut.glsl:10` | 300×300、CPU 两遍全网格；GPU 流体 13 个 pass（含 25 次 Jacobi）；回读用 PBO+fenceSync 异步，WebGL1 退同步 |
| 14-space-station-14 | 按系统毫秒预算的跨帧状态机、LINDA 顺序无关扩散、并行白名单、PVS、对象池、Prometheus 指标 | 强 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:82`、`14-space-station-14:Content.Shared/CCVar/CCVars.Atmos.cs:122`、`:128`；`...LINDA.cs:121` | 大气 15 TPS / 3 ms / 每 30 瓦片查表；`Archive` 的 `new GasMixture` 占 LINDA 1/5 耗时；寻路 256 请求/3 ms、HTN 4 ms 队列/128 NPC；并行仅用于 8 个纯计算点 |
| 12-mindustry | 后台预算寻路线程 + 发布式流场、HPA*/raycast、30×30 分块渲染缓存、实体组、编译期组件与 revision IO | 强 | `12-mindustry:core/src/mindustry/ai/Pathfinder.java:26`、`:288`、`:341`；`...ControlPathfinder.java:126`；`...EntityGroup.java:102`；`...FloorRenderer.java:37` | 源码实读 `maxUpdate = 8 ms`、`updateFPS = 60`（8 ms/60 Hz；旧报告 12 ms/30 FPS 已按 D-06 纠偏）；`fields` 主线程读/寻路线程写是反例 |
| 17-project-alice | DataContainer schema SoA、两阶段并行 + 8 路 buffer、按日交错、SIMD 连续块、三套 checksum、无头基准 | 强 | `17-project-alice:src/gamestate/system_state.cpp:4937`、`:4957`、`:5592`；`17-project-alice:src/economy/demographics.cpp:2116` | 61 对象/79 关系；`contiguous 39 / erasable 19 / compactable 3`；POP 月更摊到 31 天；并行安全靠“只读→buffer→串行 apply”纪律而非类型系统 |
| 18-cataclysm-dda | 11×11×21 活跃气泡、uniform 子地图、`level_cache` 多代 revision、12×12 光缓冲、活动物品分桶轮转、性能手法清单 | 强 | `18-cataclysm-dda:src/level_cache.h:110`、`:135`；`18-cataclysm-dda:src/lightmap.cpp:864`、`:1573`；`18-cataclysm-dda:src/active_item_cache.h:53`；`18-cataclysm-dda:src/mapbuffer.cpp:252` | 火场射线 92,160→7,680；`fastexp` + LUT；每层 `level_cache` 约 1.5 MiB ×21≈32 MiB；保存成本 70% 花在“检查文件是否存在” |
| 13-widelands | 65536 桶时间轮、逻辑线程 + 50 ms、紧凑 `Field`、Pathfield 池、同步流 MD5 | 强 | `13-widelands:src/commands/cmd_queue.h:28`、`13-widelands:src/logic/field.h:56`、`13-widelands:src/network/gamehost.cc:2123` | 旧全局 `priority_queue` 曾是大对局瓶颈；`Field` `#pragma pack(1)` 约 41 B；无空间分区、无多线程寻路 |
| 19-citybound | 单线程 Actor + 值数组聚合、`ticks%10==instance_id%10` 错峰、预分配 60 万车、landmark 路由 | 强 | `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:255`、`19-citybound:cb_time/src/actors/mod.rs:21` | 3 tick/模拟秒、微交通再慢 6×；无并行、无 benchmark；`global_broadcast` 每 tick 向所有 Actor 广播是规模天花板 |
| 01-ashfolk | Worker 隔离 + 带时间戳命令批、SoA typed array、`CellSet` 活跃集、每刻 32 行地表、变更追踪增量帧、动态分辨率 | 强 | `01-ashfolk:src/world/cell-set.ts:3`、`01-ashfolk:src/simulation/simulation.ts:45`、`01-ashfolk:src/simulation/nature/surface.ts:8` | 640²/10 Hz/每批≤40 tick/墙钟 0.25 s；实体数少时线性扫可接受；作者自述早期每刻全图扫 40 万格不可行 |
| 05-stella-dei | icosphere SoA、`alignedAlloc` + `@Vector`、Arena、双缓冲、自研 Job 池、Tracy | 强 | `05-stella-dei:src/simulation/planet.zig:25`、`:791`、`:1373`；`05-stella-dei:src/loop.zig:12` | n=7 共 163,842 点、每点约 224 B（≈36.7 MB）；每帧全量上传约 8.5 MB；跨块 `newTemp[邻居] +=` 是写-写竞争实锤（回应 Q2） |
| 02-gaia-maker | 单 Resource AoS + `Sim` SoA 双缓冲、rayon 并行边界、查表、12 阶段固定顺序 | 强 | `02-gaia-maker:src/planet/heat_transfer.rs:101`、`02-gaia-maker:src/planet/sim.rs:11` | 默认 128×64=8192 格、4 线程；热 6 子迭代/水汽 4 子迭代；约 40–60 次全图扫描/周期（报告估算） |
| 16-veloren | rtsim 离屏表、`(seed+tick)%10` 错峰 + 累计 dt + `par_iter_mut`、慢作业池、分帧 A*、7 档距离同步 | 强 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`、`:156`；`16-veloren:common/src/astar.rs:53` | 错峰跳帧必须配累计 dt/离散概率；A* `poll(iters)` 四档预算 500/5,000/25,000/75,000，每帧 250–750 次迭代 |
| 23-thrive | 声明式时间槽 + `SimpleBarrier(2)`、Arch 实体级并行、AVX2 云扩散、后台 AutoEvo、更新期禁增删 | 强 | `23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11`、`23-thrive:src/microbe_stage/CompoundCloudPlane.cs:934` | 150 细胞/10 物种压到 2500 实体 60 FPS（目标值）；AutoEvo 5–20 ms/步、并发上限 1000 步 |
| 06-rim-rs | 单线程确定性、哈希错峰（60/150/200/250/600）、相机分频 LOD、revision 缓存、线性扫描反例 | 强 | `06-rim-rs:crates/rimworld_sim/src/hash.rs:16`、`06-rim-rs:crates/rimworld_sim/src/camera.rs:84` | 视野内 1–5 tick/视野外 15 tick 违反“模拟不看镜头”；`pawn(id)` 线性扫、每次思考建 Vec 是千级规模前的坑 |
| 08-dwarfcorp | 16³ 体素 5 B 位打包、`SliceCache[16]` 脏切片、实例化渲染、后台线程建 GPU 网格反例 | 中强 | `08-dwarfcorp:DwarfCorp/World/Voxels/VoxelData.cs:12`、`:16` | `MaxExpansions=10000`、`PlanService` 2 线程；后台线程调 `Rebuild(GraphicsDevice)` 仅靠 `PrimitiveMutex` |
| 03-worlds | 事件队列 + 跳日期、每帧 0.02 s 实时预算、脏格增量渲染 | 中 | `03-worlds:Assets/Scripts/2D/GuiManagerScript.cs:24` | 更新跨度 5 年～约 16 万年自适应；单线程模拟，并行只在 IO/生成；“1000 年/秒”未实测 |
| 04-songs-of-foss | FFI SoA、经度错峰月结槽（86,400）、每帧 1/30 秒且单帧 ≤1/120、粗格气候 | 中 | `04-songs-of-foss:sote/game/entities/world.lua:143` | 约 100 万格；65,536 格粗气候（1:15.3）；生成期多轮全图扩散与百万 Lua 表逐格是瓶颈 |
| 09-goblin-camp | 25 Hz + 水 1/50 抽样、NPC 思考 5 Hz、有界匈牙利（≤20）、按需寻路线程（上限 12） | 中 | `09-goblin-camp:Source/Util/Game.cpp:1220` | 固定预算 + 抽样延迟而非并行；每格两个 `std::set`、渲染全量重绘是反例 |
| 10-project-porcupine | 10 桶慢更 + 累计 dt、脏标记、局部通知视图、Overlay 5 秒烘焙 | 中 | `10-project-porcupine:Assets/Scripts/Simulation/Time/TimeManager.cs:223` | 每帧 `fastUpdatables.CopyTo` 分配数组；A* 每次新建容器、每瓦片一个 GameObject 是反例 |
| 25-fantasy-map-generator | SoA typed array、FlatQueue 统一 Dijkstra、46 步管线、SVG 图层 + 视口物化、无 Worker | 强 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:32`、`25-fantasy-map-generator:src/utils/flat-queue.ts:2` | 默认 10k 点、100k 实验档；`Math.random=Alea(seed)` 全局替换；战斗 ≤331 ms、6 tick ≤64 ms 为自述 |
| 26-worldengine | 100 子种子表、NumPy 向量化 vs Python 逐格、9 阶段离线管线 | 中 | `26-worldengine:worldengine/simulations/erosion.py:21`、`:hydrology.py:13` | 512² float64=2 MiB/层，约 15 层 ≈30 MiB；侵蚀/水文/群系/绘图仍是 Python 逐格 |
| 27-neighborly | 月步进 + 无位置（以常去地点替代）、单线程、内存线性增长 | 中 | `reports/27-neighborly/SUMMARY.md:14` | 砍掉日程/网格换取高速；离场只去 `Active` 不销毁 |
| w02-stella-dei-itch / w01-gleba-itch | 同源气候 SIMD/0 维大气；地转风轻量链 | 弱（旁证） | `reports/w02-stella-dei-itch/SUMMARY.md:1`、`reports/w01-gleba-itch/SUMMARY.md:8` | 量纲统一与轻量气候链的旁证；无新性能数据 |
| 蓝图扩展研究 | Rust 基础件选型、渲染批处理数字、融合设计 8 阶段/预算表、`prototype/sim-core` 原型 | 强（设计证据） | `synthesis/blueprint/ext-research-sim-foundations.md:142-157`、`synthesis/blueprint/ext-research-rendering-animation.md:171-190`、`synthesis/blueprint/research-sim-ai-pathfinding-perf.md:664-731` | rayon 1.12 + 自研 SoA+`Table`、固定 `PARTS=16`、`id % PARTS`；`SpriteInstance` 80 B vs 紧凑 48 B；20k 精灵 1.6 MB/帧 vs 0.96 MB/帧 |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。术语遵循统一表（逻辑刻、活跃集、帧预算、错峰、时间轮、双缓冲、写戳、流场、脏标记、模拟-表现分离等）。

**C1（分块 SoA + 列式热列 + 冷数据旁置）** 结论：场数据用分块 SoA 平面，实体数据用“分域列式表 + 稀疏旁表”，不要用对象数组或把逐格状态塞进通用 ECS。
- 机制：`17-project-alice` 用 `dcon_generated.txt` 声明 61 个 object、79 个 relationship，生成 SoA 列 + 句柄类型 + 关系遍历/校验和/并行遍历器，字段 tag 控制存档与 MP 校验范围（`17-project-alice:src/gamestate/system_state.cpp:4937`、`17-project-alice:src/economy/demographics.cpp:2116`）；存储策略三档 `contiguous(39)/erasable(19)/compactable(3)` 决定句柄稳定性。`05-stella-dei` 把 10 个 f32 场、邻接表、渲染副本全部平铺并按 `VECTOR_ALIGN` 对齐（`05-stella-dei:src/simulation/planet.zig:25`）。`25-fantasy-map-generator` 用 `Uint8Array/Float32Array/Uint16Array` 平行数组，其 `FlatQueue` 是 ids/values 双数组的最小堆（`25-fantasy-map-generator:src/utils/flat-queue.ts:2`）。`18-cataclysm-dda` 的 `submap` 用 7 张 SoA 平面，热缓存集中进可按 `memset` 清空的 `level_cache`（`18-cataclysm-dda:src/level_cache.h:110`）。
- 为什么：热列连续时遍历即顺序访问缓存行，SIMD 自动向量化与序列化/位压缩都以列为单位；冷组件放旁表，避免让每只鹿都背 `MythState`（蓝图 `research-sim-ai-pathfinding-perf.md:56-60`）。
- 代价：查询要自己写（关系遍历是随机访问集合）；`compactable` 句柄删除即失效，跨 tick 引用必须存自然键（`17` 明言 pop_id 不稳定）；需要生成器或强纪律防字段漂移。
- 适用条件：所有规模；1024² 默认档下是唯一能同时满足 16 B/格预算与 4 ms 预算的摆法。

**C2（定长池 + 世代句柄 + 延迟回收，热路径零分配）** 结论：一切高频实体走定长槽位/空闲链表或世代句柄表；删除延迟到阶段末；`step()` 内禁止堆分配与字符串。
- 机制：`20-powder-toy` 的 `Parts` 是 `std::array<Particle, 235008>` + `active` 活前缀 + `pfree` 空闲链表，`Free` 把 `life` 复用为 next（`20-powder-toy:src/simulation/Simulation.cpp:1785`、`:1995`），每帧 `Flatten` 把尾部空洞串回链表（`:3423`）。`12-mindustry` 的 `remove()` 先入 `Groups.freeQueue`、下一帧统一 `Pools.free`（报告 §8.2），`BuildingComp.sleep()` 把空闲建筑移出遍历组。`14-space-station-14` 用 `ArrayPool/ObjectPool` 预热、`Stopwatch.Restart` 复用（报告 §8.3）。`23-thrive` 要求每帧/高频代码避免分配与 LINQ 隐式分配（报告 §8.2）。蓝图草案要求 `Scratch` 预分配、debug 计数分配器断言 `alloc_per_step=0`（`13-性能工程与基准.md:237-260`）。
- 为什么：分配器锁/GC/扩容会造成帧时间尖峰并破坏缓存局部性；`Vec` 扩容一次的成本远高于预分配。
- 代价：槽位池需处理“删除—回收—跨 tick 引用”；世代 u32 在复用 2³² 次后回绕（蓝图 `ext-research-sim-foundations.md:93` 已注明）；延迟回收要求遍历中不依赖即时可见性。
- 适用条件：所有逐 tick/逐帧热路径（实体、事件、寻路节点、意图缓冲、路径请求）；`Vec` 容量必须按人口档预留。

**C3（活跃集 / 脏位图 / revision：只遍历变了的）** 结论：慢系统与大型空间查询一律不得全图全表扫描；用活跃集（紧凑索引数组）、脏位图或单调 revision 过滤。
- 机制：`01-ashfolk` 的火/热只迭代 `CellSet`（`Int32Array` + 成员位，`retain` 原地压缩，`01-ashfolk:src/world/cell-set.ts:3`），地表每刻只算 `ROWS_PER_TICK=32` 行（`01-ashfolk:src/simulation/nature/surface.ts:8`），另有行位图/包围盒增量帧（`01-ashfolk:src/simulation/world/world-state.ts:62`）。`18-cataclysm-dda` 用 submap 粒度脏位图 `transparency_cache_dirty`、输入快照 `memcmp` 与全局单调 generation（`sight_revision/geometry_revision/field_revision/lightmap_generation`，`18-cataclysm-dda:src/level_cache.h:135`），并在 `build_map_cache` 中仅对变化层重投光。`14-space-station-14` 用 `Dirty(uid, comp)` 驱动，`ActiveTiles` 只处理活跃瓦片（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436`、`AtmosphereSystem.Processing.cs:82`）。`17-project-alice` 用 revision 与 `Date` 标签控制派生缓存重建。
- 为什么：成本应与“活跃量”而非“地图面积”成正比；`01` 作者自述每 tick 全图 40 万格不可行，`14` 的 `PowerNetSystem` 也留下“别每 tick 查全部电力组件”的 TODO。
- 代价：漏打脏标会出现幽灵墙/幽灵视野（`18` 自述每个修改路径都必须记得 `set_transparency_cache_dirty`）；活跃集维护有加入/去重/压缩成本；位图/集合需在加载与修改点同步维护。
- 适用条件：全部慢系统、渲染缓存、派生场（光照/温度/连通域/寻路网格）与存档增量；逐格精确挡光的 `seen_cache` 等小粒度后处理仍可整块重算。

**C4（分频 + 错峰相位 + 累计 dt / 离散概率）** 结论：把昂贵逻辑放慢频，用稳定 ID/坐标的纯函数相位摊到不同 tick，跳帧必须累计 dt 或用与 dt 无关的离散概率。
- 机制：`06-rim-rs` 用 `hash_offset(id)` 把 60/150/200/250/600 tick 任务摊开（`06-rim-rs:crates/rimworld_sim/src/hash.rs:16`），并把相机视野映射为逻辑更新率（`camera.rs:84`，蓝图裁决为反例：模拟不应看镜头）。`16-veloren` 离屏 NPC 用 `(seed+tick)%10` + `SIMULATED_TICK_SKIP=10` 累计 10 刻 dt + `par_iter_mut`（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`、`:156`）。`19-citybound` 车辆跟驰/寻路用 `ticks%10==instance_id%10`（`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:255`）。`17-project-alice` 把月更按 `(day+offset)%days_in_month` 摊到 31 天，并用 `executions_per_block = 16/ve::vector_size` 做交错块（`17-project-alice:src/economy/demographics.cpp:2116`）。`24-alien` 用 `tick%3` 算角力/内摩擦/刚性、`%6` 跑细胞功能、`%100` 头部更新，且把相位余数写进 CUDA Graph 缓存键。`02-gaia-maker` 用 `cycles%5/%7/%10` 做科技/扩散/事件分频。`14-space-station-14` 的 HTN 规划有 0.45 s 冷却。
- 为什么：尖峰被摊平，峰值耗时与平均耗时解耦；相位是 `(id, tick)` 的纯函数则与线程数、批大小、存读档无关。
- 代价：跳帧若不累计 dt 会改行为速率（`16` 正例）；相位若用运行时随机数会破坏回放；分频参数属于规则，改动即改 `data_hash`。
- 适用条件：感知（2–4 tick）、生态（4）、家庭（8）、聚落（16）、政权（40）、统计面板（25 帧）、物品腐烂（按 bucket）、离屏 NPC（10 刻批次）等所有非每刻系统；每刻系统只保留移动/火/水/战斗结算/命令应用。

**C5（帧预算 + 同线程跨帧可续状态机）** 结论：重系统（大气/流场/爆炸/规划）用“每刻预算 + 保存游标 + 下刻续跑”的状态机；预算的“确定性版本”必须是固定工作量（节点数/瓦片数/条数），墙钟预算只能用于可容忍结果随机器变化的展示/遥测层。
- 机制：`14-space-station-14` 大气是 11 阶段状态机（`Revalidate→TileEqualize→ActiveTiles→…→AtmosDevices`），15 TPS、`AtmosMaxProcessTime=3 ms`、每 30 瓦片查 `Stopwatch`，超时 `return false` 保留下次续跑（`14-space-station-14:Content.Shared/CCVar/CCVars.Atmos.cs:122`、`:128`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:82`）；寻路每刻 256 请求/3 ms；爆炸 100 瓦片/刻、7 ms；HTN 4 ms 队列/20 ms 单作业/128 NPC。`16-veloren` 的 `Astar::poll(iters)` 用固定迭代次数分帧并返回 `Pending/Path/Exhausted`；`12-mindustry` 流场每场 `maxUpdate = 8 ms`、`updateFPS = 60`（8 ms/60 Hz）推进前沿并发布完成副本（`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26`、`:341`）。`23-thrive` AutoEvo 后台每步 5–20 ms。蓝图 `research-sim-ai-pathfinding-perf.md:149-155` 明确指出：若预算按墙钟切，不同机器完成于不同 tick 会导致行为分叉，应改为“每 tick 固定扩展节点数”。
- 为什么：不丢步、不卡帧、可观测；固定工作量预算使结果与机器速度无关，满足锁步/回放/确定性测试。
- 代价：状态机要保存游标/前沿/中间数组；固定节点数在快机器上浪费余量、在慢机器上拖慢系统节奏，需要按档位调参并写进数据。
- 适用条件：所有单步不能在上限内完成且需跨刻的系统；视觉/粒子/数据视图节流可用墙钟守卫（如 `04-songs-of-foss` 每帧 1/30 秒、单帧 ≤1/120，`01-ashfolk` 墙钟 0.25 s 上限），但不得进入裁决。

**C6（单线程确定性基线；并行只放“只读→私有缓冲→按序合并”的两阶段）** 结论：模拟线程独占 `World`；rayon 只能出现在“读旧场/只读快照 → 写各分区/各块独立输出 → 按固定顺序合并或提交”的阶段；禁止并行闭包持有 `&mut World`、禁止浮点归约并行、禁止并行改关系与增删实体。
- 机制：`17-project-alice` 的每日 tick 是单线程固定阶段表（`single_game_tick`），POP 先 7 路并行算到 buffer、再并行 apply、涉及新增/删除的 5 类串行 apply（`17-project-alice:src/gamestate/system_state.cpp:4957`）；事件/AI 并行结果进 `combinable` 后排序串行执行。`02-gaia-maker` 热/水汽用 `atemp/atemp_new` 读写 + `mem::swap`（`02-gaia-maker:src/planet/heat_transfer.rs:101`），并有明确的“不能并行的全局账本”清单。`23-thrive` 生成 `SimpleBarrier(2)` 时间槽，槽内 `[Query(Parallel=true)]`，更新期 `Create` 走 `CommandBuffer`（`23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11`）。`24-alien` 用固定 kernel 顺序与设备端结构操作队列。蓝图 `ext-research-sim-foundations.md:142-157` 给出六种任务划分与三条硬规则：写目标按固定分区/固定块分配（不按线程）、合并顺序固定（先分区升序再 `OrderKey` 全序）、并行不读本步会被写的数据。
- 为什么：确定性三件套（固定步长、显式随机、状态校验和）要求结果与线程数、批大小无关；`05-stella-dei` 与 `12-mindustry` 的竞争实锤说明“共享可变数据 + 并行”必然出问题。
- 代价：并行收益受 Amdahl 限制（默认档 4 ms 中可并行阶段仅环境/感知/规划）；需要分区缓冲与合并排序的额外内存和代码。
- 适用条件：《新世界盒》锁定为单模拟线程 + 8 阶段；阶段 2 环境按 32×32 chunk 并行、阶段 3 感知/阶段 4 规划按分区（`entity_id % PARTS`，默认 16）并行，5–8 串行。

**C7（发布式只读副本 / 双缓冲 / 三缓冲快照）** 结论：跨线程或跨帧交给读者/渲染/寻路的数据交“不可变完成副本”，用指针交换/原子发布，而非共享可变 Map。
- 机制：`12-mindustry` 流场完成后发布 `completeWeights`、主线程读完成副本，而 `ControlPathfinder.fields` 主线程读/寻路线程写且 `catch(Exception ignored)` 被报告列为反例（`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126`）。`20-powder-toy` 渲染线程基于 `RenderableSimulation` 只读切片，每帧 `*rendererThreadSim = *sim` 拷贝约 2.4 MB 固定 + 最坏 13 MB（`20-powder-toy:src/simulation/Simulation.h:38`；DEEP_DIVE §5.2），FFT 引力在工作线程算、结果延迟一帧并 `memcmp` 相同则复用。`05-stella-dei` 用双缓冲 `std::mem.swap` 保护跨阶段读取（但未防同代跨块写，见冲突 1）。`14-space-station-14` 的 `Dirty` + 最后确认快照同时服务预测回滚/存档/回放。蓝图 `ext-research-sim-foundations.md:156-157` 推荐三缓冲快照发布用 `arc-swap`。
- 为什么：一致性快照让读者无锁；发布式副本避免读者看到半更新结构；结构不可变则无需细粒度锁。
- 代价：每次发布有拷贝/分配成本（`20` 的 ~2.4 MB/帧是实打实的带宽）；`Arc` 切换与版本号要避免 ABA；多缓冲增加内存。
- 适用条件：渲染与模拟之间（快照/差量 + 脏 ID 列表，预算 ≤1.5 ms）、寻路/流场结果交给模拟时、后台内容生成结果回主线程时。

**C8（GPU 边界：权威留在 CPU；GPU 只做视觉与独立视觉层；最小化搬运与回读）** 结论：GPU 计算只在“状态可派生、不参与裁决/存档”的视觉层或有独立语义的演示模式中使用；CPU 权威状态与 GPU 派生表示通过定长字节缓冲/纹理连接；避免每步同步与回读。
- 机制：`24-alien` 全 GPU SPH/神经演化把规模推到 39K–259K 对象、文档自述 500 步/秒（非公开 benchmark），但随机来自主机 `rand()` 不可复现、全部传输同步 `cudaMemcpy`、每 tick ≥3 次主机同步、CUDA Graph 因 GC 的每步 D2H 无法把 GC 收进图；固定成本是 1<<25 个 int 的随机表（128 MiB）。`22-sands-of-rust` 证明 BCA 四相位步进网格在 WebGL1 上无写冲突，但无回读、无存档、规则上限约 255、浮点相等匹配跨 GPU 不可保证（`22-sands-of-rust:shaders/compute.frag:21`、`:72`）。`21-sandspiel` 把 GPU 流体与 CPU CA 的接口收敛成每格 4 字节 `Wind`，WebGL2 用 PBO+fenceSync 异步回读，WebGL1 退同步（`21-sandspiel:js/fluid.js:802`、`velocityOut.glsl:10`）。`14/12/16/23` 的模拟主循环都不使用 GPU 计算。
- 为什么：GPU 强在数据并行吞吐，弱在随机访问/分支/确定性/存档/小规模同步；每 tick 主机同步的往返延迟在对象数不大时直接成为吞吐上限。
- 代价：主机↔设备带宽与同步墙（`24` 每 tick 3+ 同步）；纹理状态难存档/难查询；跨厂商浮点与驱动差异。
- 适用条件：渲染批处理、粒子/烟/水表面/光照/热浪等纯表现层；若做“落沙像素小游戏”或“微观生态盘”可作独立模式（独立 crate/存档/确定性豁免）。《新世界盒》主世界不把国家/生态/实体放 GPU。

**C9（避免分配/GC 的具体清单）** 结论：把“零分配”做成可验证契约：临时缓冲随 `World` 持有（`Scratch`）、`SmallVec`/`ArrayVec`、`SymbolId` 驻留、热路径禁 `String/format!/HashMap 新建/Box<dyn Trait>`、事件文本只在视图层生成、debug 计数分配器断言。
- 机制：蓝图 `13-性能工程与基准.md:237-260` 给出 `Scratch { intents: Vec<Vec<Intent>>, cues: Vec<Vec<Cue>>, merge: Vec<(OrderKey, Intent)> }` 与计数分配器示例；`research-sim-ai-pathfinding-perf.md:683-684` 要求模拟内禁 `String`、名称/物种/事件用 `SymbolId(u32)`，事件用 `EventId + 参数枚举`。反例：`06-rim-rs` `think_for` 每次构造多组小 `Vec`；`10-project-porcupine` `TimeManager.ProcessUpdatables` 每帧 `CopyTo` 新数组；`17-project-alice` `merge_sort` 每次 `new element_type[rng_size]`；`05-stella-dei` 每 tick 每分块 2 次 GPA 分配（Job + wrapper，8 核约 48 次/刻）；`24-alien` 的 `processMemory` 是显式大块池。
- 为什么：分配是帧时间抖动与内存碎片的主要来源；计数分配器把“没有分配”从口号变成 CI 门禁（`alloc_per_step.p95 == 0`，`13-性能工程与基准.md:12` 回归规则）。
- 代价：预分配内存随人口档上涨；`SmallVec` 内联容量需调参；计数分配器只在 debug 开。
- 适用条件：`step()`、`publish_delta()`、渲染快照同步、寻路单次请求；一次性加载/生成/读档不在此列（但需预留容量）。

**C10（SIMD 与数值策略：先自动向量化，再显式；确定性下浮点不进裁决）** 结论：SoA + 对齐 + 整数/定点 + 简单循环让编译器自动向量化优先；手写 SIMD 只在 profile 后；裁决与生成期的超越函数必须查表或钉死 `libm`，禁止 `-C target-cpu=native` 进发布构建。
- 机制：`05-stella-dei` 用 `VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4`、`@Vector`/`@splat`/`@select`/`@reduce` 处理水/汽循环，Tetens 蒸气压用 comptime 1000 项 LUT（`05-stella-dei:src/simulation/planet.zig:25`），但存在“尾部标量段漏掉最后 2 点”“2 核机器分块起点不满足 `@alignCast`”的工程坑。`23-thrive` 云扩散用 AVX2 `Vector256`（`23-thrive:src/microbe_stage/CompoundCloudPlane.cs:934`）并在边缘退回标量。`20-powder-toy` 不写 intrinsics，靠 `-ftree-vectorize -ffast-math` 与 `X86KillDenormals`（关闭 denormal 慢路径），`17-project-alice` 用 schema 连续 id 块 + 向量宽度模板同时走标量与向量路径。`ext-research-sim-foundations.md:49-51,61` 指出 Rust `std` 超越函数精度未规定、`-C target-cpu=native` 改变代码生成，建议查表或 `libm 0.2.16` 钉版本；`17` 甚至自研 `sin/cos/acos` 以避免 libm 差异。
- 为什么：编译器自动向量化零维护成本，且不破坏可移植性；`-ffast-math` 类选项虽快但会改变浮点语义（`isnan` 可能被优化），在需要逐位一致的状态哈希中是风险。
- 代价：对齐/尾部处理是显式 SIMD 最常见的 bug 源；跨平台逐位一致需要放弃部分硬件特性（AVX-512）或只在显示层使用。
- 适用条件：场层热循环（扩散、平流、太阳/反照率、云扩散）与批量数值（POP、价格、距离）；裁决、排序键、状态哈希用整数/定点与全序。

**C11（渲染批处理与主线程上传：分块缓存 + 图集 + 视口裁剪 + 层序常量 + 光照降分辨率）** 结论：模拟与表现分离；工作线程只产 CPU 顶点/实例数组，GPU 资源只在主线程创建/上传；渲染按“分块缓存 + 图集 + 视口裁剪 + 实例化”组织，光照/烟雾等降分辨率。
- 机制：`12-mindustry` 用 `chunksize = 30` 的地块 `ChunkMesh` 缓存与 `SpriteCache`、层序常量集中管理、`LightRenderer.scaling = 4` 半/四分之一分辨率累加光照（`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:37`；报告 §8.2）。`25-fantasy-map-generator` 用图层注册表（38 层，顺序即 z-order）+ 视口物化 + 一次字符串写入 `innerHTML`（`25-fantasy-map-generator:src/renderers/layers.ts:264`；报告 §8.3）。`01-ashfolk` 的 `PatchGrid` 实例化 LOD + 两档地形视图 + 动态分辨率 `ResolutionGovernor`（报告 §8.2）。`08-dwarfcorp` 用 `DynamicVertexBuffer` 实例化、每帧只取最近 15 盏动态光，但后台线程直接 `Rebuild(GraphicsDevice)` 是反例（报告 §8.2/§8.4）。蓝图 `ext-research-rendering-animation.md:171-190` 给出：Bevy `SpriteInstance` 80 B/实例，自研紧凑实例 48 B/实例，20k 精灵上传 1.6 MB/帧 vs 0.96 MB/帧；`ext-research-rendering-animation.md:130-170` 说明 sprite 合批与瓦片层选择。
- 为什么：draw call 与状态切换是 CPU 侧固定成本；分块缓存把“网格重建”限制到脏块；降分辨率光场/雾场把像素级成本降 4–16 倍；主线程上传是 wgpu/Vulkan/OpenGL 的硬约束。
- 代价：分块大小是权衡（30×30 意味着 1024² 有 ~1,156 块缓存）；图集/材质切换与 y 排序会造成批拆分；降分辨率光照在边缘需模糊补偿。
- 适用条件：所有 2D 瓦片 + 精灵渲染；预算沿用 `13-性能工程与基准.md:7`（draw call ≤40/30/20，过绘、纹理内存 ≤64 MiB、可见地形块 mesh ≤80、精灵实例 ≤6,000、快照同步 ≤1.5 ms、UI ≤1 ms）。

**C12（可观测性先行：计时器/直方图/阶段 span/基准 JSON/回归门槛）** 结论：性能目标必须写进代码 instrumentation；四口径（步耗时/帧率/实测倍率/吞吐）永远分开报；CI 对 P95 退化 >10% 与 `alloc_per_step 0→非0` 失败。
- 机制：`14-space-station-14` 用 Prometheus 直方图按系统名记录每 tick 耗时，另有 `BaseServer.TickUsage` 分段与 `Content.Benchmarks`（PVS `PlayerCount=1,8,80` 等，报告 §8.1）。`18-cataclysm-dda` `cata_timer` 在 `do_turn` 33 处自动累计树状耗时。`20-powder-toy` `FrameTime::Span` RAII + 0.05 EMA 的 HUD。`23-thrive` 有游戏内 `MicrobeBenchmark`（150 细胞/10 物种压至 2500 实体）。`25-fantasy-map-generator` 有 `scripts/benchmark.mjs` 对比 merge-base 与工作树（生成/绘制/缩放六项）。蓝图 `13-性能工程与基准.md:71-108,277-318` 定义了四口径、bench JSON 字段（`step_ms/phase_ms_p95/throughput_sps/active_chunks_p50/alloc_per_step/mem_mib/save_bytes/speed`）、预热/采样规则、三档三次取中位与回归门槛。
- 为什么：没有统一口径就无法比较；前作“绘制 FPS 198 但整世界 33 步/秒”是把四个数混为一谈的教训（`13-性能工程与基准.md:82-84`）。
- 代价：instrumentation 本身要零开销（feature gate/span 编译期剔除）；每档跑三次与完整 host 元数据增加 CI 时长。
- 适用条件：从 M0 就要有 `wb_headless bench` 与阶段 span；M13 必须交付四档完整报告并修订预算表。

**C13（内存预算：分档硬上限 + 冷热分页 + 位压缩 + 稀疏/两态 chunk + 行列对齐）** 结论：内存是比 CPU 更硬的约束；按档位设定稳态与存档上限，用“每格字段注册表 + 位宽最小化 + 冷数据分页 + uniform/稀疏两态”守住。
- 机制：蓝图 `13-性能工程与基准.md:32-42` 四档预算（小 512²/500 具名/5,000 抽象/≤2 ms/≤192 MiB；默认 1024²/2,000/20,000/≤4 ms/≤512 MiB；大 2048²/8,000/80,000/≤8 ms/≤1 GiB；压力 2048²/20,000/200,000/≤12 ms/≤2 GiB；〔R0:C-04/TIER-01…04、TIME-01/02〕；压力档为压力基准，仅本档显式标注，非产品验收阈值），`research-sim-ai-pathfinding-perf.md:670-677` 增加内容档 C0/C1/C2。`17-project-alice` 的字段位宽（`u8/u16/i16`、137 处 bitfield、22/24 对 modifier 定长结构、8 字节战斗状态位域）；`18-cataclysm-dda` 的 uniform submap 不落盘/懒分配、按层 `level_cache` 池化 + `memset`；`08-dwarfcorp` 16³ 体素 5 B 位打包（`08-dwarfcorp:DwarfCorp/World/Voxels/VoxelData.cs:16`）；`20-powder-toy` 56 B 定长粒子与 `pmap` 9 位 type + id 打包；`24-alien` 的显存粗算显示“固定随机表 132 MiB + processMemory 70–120 MB”这类固定底座会剥夺多开与低内存档。
- 为什么：地图面积决定内存、活跃量决定时间；`2048²` 16 B/格=64 MiB、`1024²`=16 MiB，若再加 4 B/格元素/气候层就会击穿底线（`00-baseline-review.md:28` C-01）。
- 代价：位域降低可读性且读写要掩码移位；`compactable`/旁表使序列化复杂；冷热分页增加读档路径。
- 适用条件：全项目；每格 16 B 基础预算冻结后任何新字段必须进稀疏层或替换旧字段；存档用 `zstd/lz4` + RLE 或游程。

**C14（缓存失效三选一：输入快照比较 / 显式脏位 / 单调 revision）** 结论：派生缓存的重建判定按“修改点能否全部 hook”选择：能 hook 的用显式脏位/版本号；不能 hook 的（天气、车辆、动态光源、相机）用输入快照 `memcmp`；跨地图/跨层用全局单调 revision。
- 机制：`18-cataclysm-dda` 混合使用 `transparency_cache_dirty` 位图 + `cached_light_sources/visibility_inputs` 的 `memcmp` + `sight_revision/lightmap_generation`（`18-cataclysm-dda:src/level_cache.h:135`；DEEP_DIVE §8.3 归纳了四种）。`06-rim-rs` 用 `Map::structure_revision()` 给光照网格做 `light_key: Option<u64>`，`roof_revision` 给房间温度缓存（报告 §8）。`09-goblin-camp` 用 `CacheTile` + `changedTiles` + `shared_mutex`。`03-worlds` 用脏格集合 + 可观察更新类型过滤（`Manager.cs:1139-1191`）。`01-ashfolk` 用行位图 + 包围盒 + 植被索引集合做增量帧。
- 为什么：整块重建简单、可证明、易测试；只对“变动源”做细粒度增量，在正确性与性能之间取平衡。`18` 的 12×12 submap 整块重算在 132×132 气泡里成本可控，但若照搬到全图大 chunk 会爆内存。
- 代价：漏标脏是静默错误；输入快照 `memcmp` 有固定比较成本；全局 revision 一改全表缓存作废。
- 适用条件：光照/视野/温度/寻路网格/区域连通/流场/覆盖层烘焙；自研推荐“写入口置脏（唯一 setter）+ 修改点之外一律输入快照 + 每层/chunk 维护 revision”。

**C15（生成期摊销与预模拟：重计算只做一次，运行期只读/弛豫）** 结论：能把计算挪到世界生成期或预模拟的绝不在运行期重复做；生成期用子种子冻结 + 分阶段计时，预模拟只用于求稳态并须固定种子/步数。
- 机制：`04-songs-of-foss` 生成期一次性求气候/水文/土壤/植被/群系，粗格 65,536 气候上采样到约 100 万格（1:15.3）；运行期只做 O(1) 采样与月度弛豫。`26-worldengine` 9 阶段 100 子种子表（`26-worldengine:worldengine/generation.py:218-233`）。`16-veloren` 世界生成期 2000 步×3 月（500 年）算站点经济后在线冻结。`17-project-alice` `presimulate 730 天`（注意其 release 下只跑 2 步——DEEP_DIVE 发现的坑，预模拟效果与预算不符）。`02-gaia-maker` 开局预热 150 周期。`25-fantasy-map-generator` 46 步管线一次算完。
- 为什么：生成期可以慢（冷启动 ≤3 s 的预算内），运行期 10–100 Hz 没有余量；一次性求解还能把结果烘焙成紧凑数组/缓存。
- 代价：生成器改动破坏旧存档（需内容指纹与迁移，见专题 12）；预模拟步数要写进 `data_hash`；WASM/无头环境冷启动时间敏感。
- 适用条件：气候、水文、资源分布、初始文明/经济、群系演替顶极、名称/语言库；但**玩家行为影响的动态量**（价格、人口、资源丰度）不能只在生成期算（`16-veloren` 反例）。

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 分给本专题的 **G16、G14、G05/G15（性能面）与 Q2、Q12、Q13、Q20、Q30**；并补充 5 组新冲突。每条给正方最强论据 / 反方最强论据 / 适用边界 / 裁决建议。

### 冲突 1（G16）：单线程确定性优先 vs 多线程/块并行
- **正方（单线程确定性）最强论据**：`20-powder-toy` 612×384、195 元素、全玩法跑在单线程粒子步 + 确定性 RNG 入快照（`20-powder-toy:src/simulation/Simulation.cpp:2292`）；`17-project-alice` 单线程固定阶段 + 块内 SIMD，用双实例逐 tick checksum 与 OOS 取证守住正确性（`17-project-alice:src/gamestate/system_state.cpp:4937`、`:5592`）；`06-rim-rs`、`03-worlds`、`13-widelands`（逻辑线程）、`18-cataclysm-dda`、`19-citybound` 模拟核心都是单线程。`20-powder-toy` DEEP_DIVE §1.6/§5.1 确认全仓没有 `THREADED`/`SimThread`，`UpdateParticles` 的 `start/end` 只用于调试分片；`Simulation.cpp:512-517` 的 `thread_local` 注释是“未来若多线程”的预留。
- **反方（多线程/GPU）最强论据**：`02-gaia-maker` 用 rayon 双缓冲把热/水汽/肥力/生物量并行且无锁（`02-gaia-maker:src/planet/heat_transfer.rs:101`）；`17-project-alice` 自身也在只读阶段大量 `parallel_for(0,15)`/`parallel_invoke`；`12-mindustry` `AsyncCore` 2 线程跑四层物理、后台线程跑寻路；`24-alien` 全 GPU 把规模推到数十万对象；`23-thrive` 用 `SimpleBarrier(2)` 时间槽 + 实体级并行；`05-stella-dei` 自研线程池按点分块。
- **适用边界**：并行收益只在“阶段足够长、数据可分区、写入不重叠”时兑现；确定性要求排除了共享写、浮点归约、按线程数变化的调度。`05-stella-dei` 与 `12-mindustry` 的实锤竞争（`05-stella-dei:src/simulation/planet.zig:791`、`:1373`；`12-mindustry:...ControlPathfinder.java:126`）说明半吊子并行比单线程更糟。
- **裁决建议**：**模拟线程单线程 + 固定 8 阶段；只有阶段 2/3/4 可按 chunk/分区并行，且必须遵守三条硬规则（固定分区、读旧场/只读输入、按序合并）；阶段 5–8 与全部裁决/提交串行；任何影响世界的“后台切片”都在模拟线程内做跨帧状态机，而不是工作线程。** 已核验 `Q2`：`05-stella-dei` 的 `newTemp[neighbourIndex] += temperatureGain`、`newWaterMass[target[i]] += transmitted[i]`、`vegetation[neighbour]` 读改写确无同步，代码级成立（未运行复现）。
- **补充（Q20）**：`08-dwarfcorp` 后台线程 `chunk.Rebuild(GameState.Game.GraphicsDevice)` 与 `Primitive.Dispose()` 仅靠 `PrimitiveMutex`（`DwarfCorp/World/Voxels/ChunkManager.cs:178`、`VoxelChunk.cs:105-127`）——GPU 资源创建/销毁只允许主线程，工作线程只产 CPU 顶点数组。

### 冲突 2（G14）：每 tick 全量/固定顺序 vs 分频 + 活跃集 + 帧预算 + 跨帧状态机
- **正方（每 tick 全量）最强论据**：`06-rim-rs` `Sim::tick` 顺序写死、`10-project-porcupine`/`11-porcupine-fork` 定频 tick + 10 桶慢更、`09-goblin-camp` 25 Hz 主循环、`01-ashfolk` 固定 10 Hz；全量顺序最易推理、最易回放、无“漏加活跃格”风险。
- **反方（预算/活跃/跨帧）最强论据**：`14-space-station-14` 证明 15 TPS/3 ms 预算 + 游标能让 9,000 行大气系统在服务器上跑（`14-space-station-14:...AtmosphereSystem.Processing.cs:82`、`CCVars.Atmos.cs:122`），爆炸/寻路/HTN 同治理；`12-mindustry` 后台 8 ms 预算 + 发布副本；`16-veloren` 错峰 + 累计 dt + 慢作业池；`04-songs-of-foss` 每帧 1/30 秒 + 经度错峰 86,400 槽；`24-alien` `tick%3/%6/%100`；`01-ashfolk` 作者自述早期每刻全图扫 40 万格不可行（`docs/plan.md:48-79`）。
- **适用边界**：全部项目实际上都在“不全量”：最简是分频 + 错峰（`06/24`）；单系统耗时随地图线性且不可拆时上预算 + 跨帧状态机（`14/12`）；外部可干预的延迟工作收敛到时间轮命令队列（`13-widelands` 65536 桶先例；本作按 R0 v0.2 为 4096 桶＋溢出表，〔R0:C-02/WHEEL-01、R0-DEC-11〕，`13-widelands:src/commands/cmd_queue.h:28`）。**“每 tick 全量”等于把 4 ms 预算赌在地图最小档，2048² 必败**。
- **裁决建议**：**三层组合：① 活跃集/活跃块（要素判定只看模拟状态、不看镜头）+ ② 分频注册表 + 哈希错峰（周期/相位是 `(SystemId, tick, id)` 纯函数）+ ③ 同线程跨帧预算状态机（固定工作量预算）。** 另：预算分两类——影响裁决的用“工作量单位”（节点数/瓦片数/条数），展示/遥测层可用墙钟（`13-性能工程与基准.md:115` 的 8 ms 每帧预算只用于“每帧最多跑几步”，不得决定单步内部结果）。

### 冲突 3（G05/G15 的性能面 + Q12/Q13）：CPU 顺序 CA vs GPU 块 CA/SPH；GPU 到底能省多少
- **正方（CPU）最强论据**：`20-powder-toy` 靠“粗格 4/4、概率门、`elementCount` 门控、图形缓存”四件套在 2010 年代笔记本上 60 FPS（DEEP_DIVE §5.4 推断），并非靠多线程/SIMD；`21-sandspiel` 300×300 Rust CA <1,800 行即可玩；CPU 方案可存档、可回放、RNG 入快照、Mod 可读。
- **反方（GPU）最强论据**：`22-sands-of-rust` 36 万格每帧约 178 MB 纹理流量（≈10.7 GB/s@60fps，报告 §8.5 算术估算），对桌面 GPU 属轻载；`24-alien` 全 GPU 可跑 39K–259K 对象（文档自述）并借助 CUDA Graph 把 58 次启动并成 1 次；`21-sandspiel` GPU 流体的 25 次 Jacobi 压力迭代在 CPU 上难以同帧完成。
- **适用边界**：GPU 的强项是“每格独立/规则统一/高算术强度”，弱项是“主机同步墙、回读延迟、存档/查询、浮点跨设备一致”。`24-alien` 自述每 tick ≥3 次同步、GC 因每步 D2H 被排除在图外、随机表 132 MiB 固定底座；`22-sands-of-rust` 无 `readPixels`、无存档、规则上限约 255 且浮点相等匹配；`21-sandspiel` 的 RG16F/RGBA 错配是会报 `INVALID_OPERATION` 的隐患（`Q13` 已复核为静态推断，未运行）。
- **裁决建议**：**权威状态 CPU；GPU 只做渲染批处理/视觉粒子/水表面/光热叠加；若做“落沙”或“微观演化盘”作为独立模式，用 WebGPU compute + 整数 ID 纹理/storage buffer + 乒乓 FBO，并配 CPU 参考实现与黄金用例（两份实现共享同一规则/相位定义，防 `22` 的 CPU 两相位 vs GPU 四相位漂移，`Q12` 已核验）。**

### 冲突 4（G01/G04 的性能面 + G13）：ECS 是否天然更快；渲染与模拟如何切
- **正方（ECS/引擎树）最强论据**：`23-thrive` Arch ECS + 属性声明式生成并行时间槽 + 实体级并行；`16-veloren` specs ECS 用于在场实体；`12-mindustry` 编译期组件拼装自动生成 IO/同步/池化，48 个 `@Component` 撑起 ~498 方块与 65 单位；`14-space-station-14` 数百系统 + 1,100+ 内容系统。
- **反方（列式/分域 SoA）最强论据**：`14-space-station-14` 的 `EntityQueryEnumerator` 仍是组件字典枚举、作者注“将来用 Arch”、`PowerNetSystem` 留“别每 tick 查所有电力组件”TODO；`23-thrive` 的并行时间槽是 C#/Arch 代码生成产物（`barrier1 = new SimpleBarrier(2)`），Rust 需另做；`16-veloren` 被否方案正是“未加载 NPC 常驻 ECS”（内存/过滤不可控、无统一序列化路径）；`02-gaia-maker`/`01-ashfolk`/`17-project-alice` 证明“场层 + 列式表 + 阶段函数”成本低一个量级。
- **适用边界**：ECS 收益在组件组合爆炸（>30 种组件、任意组合）、需要第三方以“新系统 + 新组件”挂接且不重编译内核、在场实体高频增删时；`worldbox-like` 的实体种类是封闭枚举（2026 蓝图已列 12 类），成本在逐人列更新与存档。`research-sim-ai-pathfinding-perf.md:62` 给重访触发：系统 >200 或 Mod 需要运行时增删组件或进入预测回滚才评估引入在场 ECS。
- **裁决建议**：**三层混合——场层分块 SoA + 实体层分域列式表（世代句柄 + 稀有旁表）+ 视图层 Bevy ECS；渲染读只读快照，不在渲染节点里存玩法状态。** 编译期组件拼装的思想用 Rust 宏/derive 映射（POD + `#[derive(Row)]`），不引入运行时 ECS 数据库。

### 冲突 5（新）：预算按墙钟 vs 按固定工作量（确定性预算）
- **正方（墙钟）最强论据**：`14-space-station-14` 用 `Stopwatch` 3 ms 保证单帧不超时（`CCVars.Atmos.cs:122`）；`12-mindustry` `maxUpdate = 8 ms`；`33-zhulu-rebuild` 每帧 4 ms + 8 国双停止；`03-worlds` 每帧 0.02 s。工程上直观：玩家感知的是帧时间。
- **反方（工作量单位）最强论据**：`ext-research-sim-foundations.md:149-155` 指出按墙钟切会导致不同机器在同一 tick 完成不同进度 → 行为分叉；`16-veloren` `Astar::poll(max_iters)` 用固定迭代预算，`PathLength` 四档 500/5,000/25,000/75,000；`14-space-station-14` 寻路本身同时有“每 tick 256 请求”固定条数上限；`17-project-alice` 交错块按固定 `divisions` 切分。
- **适用边界**：凡结果进入裁决/状态哈希/回放/联机的系统必须工作量确定；纯视觉（粒子、数据视图、UI 动画）可用墙钟；对外部请求（寻路/规划）可用“工作量预算 + 墙钟兜底”，但“是否可用”由工作量决定（未完成就返回旧副本/`Unknown`，并在固定步数后重试）。
- **裁决建议**：**《新世界盒》用双层预算：逻辑预算 = 固定工作量（如每 tick 最多 4,096 次 A* 扩展、256 个路径请求、活跃块 ≤64）；墙钟仅作 `trace` 报告的软上限与 UI 响应守卫。`bench` 同时记录“请求/完成/Unknown/挂起”与阶段 P95；预算切分以 `synthesis/blueprint/CONTRACTS-R0.md` v0.2 终稿（19:11；`R0-DEC-09`/`R0-OPEN-09`）为唯一权威——1024² 单步上限 4.00 ms（**常规负载 2.32 ms / 峰值 4.00 ms**）；〔R0:C-04/STG-4〕Planning 峰值 0.80 ms = 4u 效用 0.30 + 4p 路径 0.50〔R0:C-04/STG-4U、STG-4P〕，常规 0.50 ms = 0.20 + 0.30；`PathQueue` 1.0 ms/tick 为**峰值上限/硬守卫**（常规 0.20–0.40 ms 摊销；〔R0:C-04/GATE-08〕`path_ms_p95 ≤ 1.0 ms`），超限即节流/分帧（64 扩展/片、`MAX_PENDING_REQUESTS=4096`、记 `path_backlog`；>1.0 ms 熔断本 tick 新请求）；〔R0:C-04/STG-2〕环境峰值 1.10 ms = 2a 0.60 + 2b `grid_physics` 0.50（常规 0.55 = 0.30 + 0.25）〔R0:C-04/STG-2A、STG-2B〕；时间轮 4096 桶＋溢出表〔R0:C-02/WHEEL-01、R0-DEC-11〕。**

### 冲突 6（新）：顺序 RNG 概率门 vs 无状态位置哈希
- **正方（全局顺序 PRNG）最强论据**：`20-powder-toy` 单一 RNG 序列 + 入快照（`Simulation.cpp:346-347`）使单线程结果可复现；`17-project-alice` 用 Philox4x32 键控 `(date, key)`，`03-worlds` 用 `hash(Seed, 格坐标, 日期, RngOffsets)`（与遍历顺序无关）。
- **反方（无状态哈希）最强论据**：顺序 PRNG 让“改一个规则/多一次抽签”影响后续全部结果，并行时无法切分；无状态 `hash(seed, SystemId, cell/entity, tick, salt)` 天然可并行、可增量重算、可回放。`03-worlds` 的局部确定性随机正是为此；`17-project-alice` 的 `get_random(state,value_in)` 以日期+对象 id 为键，使并行与串行一致。
- **适用边界**：无状态哈希适合“按格/按实体/按事件的独立抽签”（移动方向、相变、反应、繁殖、天气变化）；顺序 PRNG 适合需要“一局一序列”的抽签（稀有事件、剧情、掉落）且必须显式入档。`21-sandspiel` 的 `Math.random()`、`07-keeperrl` 的 `time(nullptr)`、`24-alien` 主机 `rand()` 表明混用会直接毁掉回放。
- **裁决建议**：**默认无状态 `hash(world_seed, SystemId, entity_or_cell_id, tick, salt)`（SplitMix64/wyhash，不用 `std::hash`/`ahash` 默认种子）；只有全局事件流用一条显式入档的 `RngStream`；并行闭包里禁止新建 RNG（`02-gaia-maker` 每格 `get_rng()` 的坑）。**

### 冲突 7（新）：概率门 + 抽样 vs 精确周期更新
- **正方（概率门）最强论据**：`20-powder-toy` 用 `rng.chance(HeatConduct,250)`、`chance(1,200)` 等把低导热/液面均衡等稀有事件摊到多帧，平均成本与命中率成正比；`09-goblin-camp` 水 1/50 抽样、自由物品约 5 秒一次；`18-cataclysm-dda` 活动物品按 `processing_speed` 分桶每回合取 `ceil(size/speed)` 条轮转。
- **反方（精确周期）最强论据**：概率门消耗 RNG 流且短时间尺度有抖动；抽样/分桶会让玩家观察到“延迟 10 分钟才腐烂”的离散误差（CDDA DEEP_DIVE 对照一）；`14-space-station-14` 兴奋组/4 周期平均等用确定周期。
- **适用边界**：粒子/元素层（TPT/Sandspiel）可接受统计速率；玩法关键计时（建造、冷却、Buff、腐烂）应尽量用“到期时间戳 + 时间轮/最小堆”精确结算；只有“背景慢过程”（植被演替、关系漂移、物品腐烂）可用分桶轮转/概率抽样。
- **裁决建议**：**规则层统一“期望周期 + 无状态哈希门”的写法（`hash(seed, cell, tick, salt) % den < num`），不消费顺序 PRNG；玩法可见计时走时间轮/定时事件（`13-widelands` 65536 桶为先例参考；**本作按 R0 v0.2 固定 4096 桶＋溢出表**〔R0:C-02/WHEEL-01、R0-DEC-11〕）；文档为每种规则标注“统计速率/精确到期”语义并写进 `data_hash`。**

### 冲突 8（新）：GPU 常驻/零拷贝 vs CPU 权威与可存档
- **正方（GPU 常驻 + 零拷贝）最强论据**：`24-alien` 用 CUDA–Vulkan 外部内存零拷贝把几何缓冲直接从 CUDA 内存交给 Vulkan（`CudaGeometryBuffers.cu:45-73`、`VulkanContext.cpp:36-40`），避免每帧 PCIe 拷贝；`21-sandspiel` 用 PBO+fenceSync 把 GPU 风场回读延迟一帧；`22-sands-of-rust` 状态只在 GPU 纹理里，无 CPU 回读。
- **反方（CPU 权威）最强论据**：`24-alien` 的 TO/Desc 层才知道如何存档、归档全量快照成本与对象数成正比；`21-sandspiel` 的 GPU 状态回读有格式/编码坑（RG16F 错配、静压 127/128 零偏）；`22-sands-of-rust` 无存档/无查询；`14/12/16/23` 都不把权威放 GPU。
- **适用边界**：GPU 零拷贝适合“实体数极大、视觉即全部输出、状态可重建”的演示/独立模式；不适合需要逐实体查询、存档、回放、Mod、联机的权威世界。
- **裁决建议**：**《新世界盒》主世界权威在 CPU；GPU 派生表示可从 CPU 状态重建（如每帧/每 N 帧上传活跃块纹理与实例缓冲）；若采用 `24-alien` 的“三层数据模型”，把 CPU `Desc`（可持久化/可脚本）当契约，GPU 只是 `Runtime` 的一个后端；任何 GPU 路径必须过“关掉 GPU 仍可正确存档/回放”的测试。**
## 算法与数据结构速查

### P1 三层数据布局与句柄（Rust 类型草案；对应蓝图 02 §3 与 `research-sim-ai-pathfinding-perf.md:56-60`）

```rust
// 场层：32×32 chunk、16 B/格（03/04 章已锁定预算；超出项进稀疏层）
pub struct Chunk {
    pub terrain: [TerrainCell; 1024],   // 12 B/格：地形/高度/湿度/群系/归属等（以 03 章注册表为准）
    pub flags: [u8; 1024],              // 4 B 对齐预算 / 位图：可见/燃烧/已探索/active 位
    pub sim: SimMode,                   // Precise | Integrated { last_tick: u64 }
    pub revision: u32,                  // 单调修订号：派生缓存失效用
}
pub type ChunkIdx = u32;
pub enum SimMode { Precise, Integrated { last_tick: u64 } }

// 实体层：分域列式表（不是通用 ECS）
pub struct Table<T> {                    // 与 slotmap 同构的 idx+version
    slots: Vec<Slot<T>>,                 // Slot { gen: u32, value: Option<T> }
    free: Vec<u32>,                      // 空闲槽栈
}
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct PersonId { idx: u32, gen: u32 }   // 序列化：稳定 u64 ID 另置，不存 idx/gen
// 热列（每 tick 读）连续；稀有组件放旁表：
pub struct Sparse<T> { present: BitSet, rows: Vec<(u32, T)> } // 槽位→行 的稀疏映射
// 热列示例（人）：pos: Vec<CellPos>, needs: Vec<[u16;5]>, job: Vec<Option<JobId>>,
//                  intent: Vec<Intent>, flags: Vec<u16>, age: Vec<u16> …
```

- 来源：`17-project-alice` 的 schema/三档存储（`17-project-alice:src/gamestate/system_state.cpp:4937`、DEEP_DIVE §1.2）；`18-cataclysm-dda` 的 SoA + 普通拷贝缓存（`18-cataclysm-dda:src/level_cache.h:110`）；`ext-research-sim-foundations.md:41-53`（自研 SoA + `Table<T>`，hecs 仅备选）。
- 复杂度：遍历 O(槽位)，按桶/邻域查询走空间索引；删除 O(1) 入空闲栈，延迟回收；世代句柄防 ABA。
- 内存公式（默认 1024²）：`地形 = 1,048,576 × (16 B) = 16 MiB`；`元素稀疏层 = 活跃元素块数 × 1024 × 4 B`（全活跃 4 MiB，典型 0.2 MiB）；`人 2,000 × ~160–240 B ≈ 0.5 MiB`；`动物/物品/工作/旁表按档另算`；总计落在 512 MiB 预算内（`13-性能工程与基准.md:32-37`）。

### P2 活跃块 + 分频注册表 + 错峰（纯函数相位）

```rust
pub struct FreqSpec { pub sys: SystemId, pub period: u32, pub stagger: Stagger, pub phase_in_step: u8 }
pub enum Stagger { None, IdMod, Hash }
#[inline]
pub fn due(spec: &FreqSpec, tick: u64, id: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 { return true; }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => id % p,
        Stagger::Hash  => splitmix64(seed ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15)) % p,
    };
    tick % p == off
}
// 每 tick 的块筛选：只看模拟状态（不看镜头）
fn select_active_chunks(map: &Map, tick: u64, out: &mut Vec<ChunkIdx>) {
    out.clear();
    for (ci, c) in map.chunks.iter().enumerate() {
        let hot = c.has_named_agents() || c.has_fire_or_flood() || c.has_open_sites()
               || tick.saturating_sub(c.last_edited_tick) < 8 || c.near_hot_within(1);
        match c.sim {
            SimMode::Precise if !hot => c.sim = SimMode::Integrated { last_tick: tick },
            SimMode::Integrated { last_tick } if hot => { catch_up(map, ci, last_tick, tick); c.sim = SimMode::Precise; }
            SimMode::Integrated { last_tick } if tick - last_tick >= INTEGRATE_EVERY(8) => integrate(map, ci, tick),
            _ => {}
        }
        if matches!(c.sim, SimMode::Precise) { out.push(ci as u32); }
    }
    out.sort_unstable();               // 确定性顺序
}
```

- 来源：蓝图 `13-性能工程与基准.md:134-183`（四档活跃判定 + `SimMode` + 积分）；分频表 `:191-203`（移动/火/水 1、感知 2–4、生态 4、家庭 8、聚落 16、政权 40）；`06-rim-rs:crates/rimworld_sim/src/hash.rs:16`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`；`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:255`。
- 复杂度：筛选 O(块数)；模拟成本 O(活跃块数 × 块内工作量)；每 8 tick 积分只更新非活跃块的连续量。注意：**活跃判定不得读镜头位置**（`06-rim-rs` `camera.rs:84` 是反例）。

### P3 确定性并行两阶段（分块并行 + 有序归并）

```rust
const PARTS: u32 = 16;                     // 固定分区数，不随线程数变
// 阶段 2：按 chunk 读旧场/写新场（双缓冲）
fn environment_parallel(old: &[Field; N_CHUNKS], new: &mut [Field; N_CHUNKS]) {
    new.par_iter_mut().enumerate().for_each(|(ci, out)| {
        let (l, r, u, d) = edge_from_old(old, ci);   // 边界固定读旧场
        diffuse_chunk(old[ci], l, r, u, d, out);     // 只写自己的 out
    });
    // 调用方：std::mem::swap(&mut old, &mut new)
}
// 阶段 3/4：按 entity_id % PARTS 分区写私有缓冲，再按 OrderKey 全排序合并
fn perception_planning(world: &World, scratch: &mut Scratch) {
    scratch.parts.iter_mut().for_each(|p| p.clear());       // 复用，不新建 Vec
    scratch.parts.par_iter_mut().enumerate().for_each(|(k, buf)| {
        for &id in &world.ids_in_part[k as u32] {          // 只读世界与空间桶
            let cue = sense(&world, id); buf.push((OrderKey::of(id), cue));
            let intent = plan(&world, id, &cue); buf.push((OrderKey::of(id), intent));
        }
    });
    scratch.merge.clear();
    for buf in &scratch.parts { scratch.merge.extend_from_slice(buf); }
    scratch.merge.sort_by_key(|&(k, _)| k);                 // 分区升序 + OrderKey 全局全序
    // 阶段 5 串行：按 merge 顺序做唯一写入
}
```

- 来源：`ext-research-sim-foundations.md:142-157`（六种划分与三条硬规则）；`17-project-alice:src/gamestate/system_state.cpp:4957`（并行算 buffer → 串行 apply）；`23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11`（barrier 时间槽）；`02-gaia-maker:src/planet/heat_transfer.rs:101`（双缓冲 swap）。
- 复杂度：O(N/P) 墙钟 + O(N log N) 合并（可按分桶计数排序降到 O(N)）；**禁止**在并行段做 `f32` 求和（不满足结合律，结果随线程数变）；账本求和用 `i64/u64` 定点或串行按 ID 累加。

### P4 同线程跨帧预算状态机（工作量预算优先）

```rust
pub struct Budget<'a> { pub max_work: u32, pub done: u32, pub cursor: &'a mut Cursor }
// 例：流场反向 Dijkstra 的分帧推进（固定扩展节点数，不依赖墙钟）
fn flow_poll(f: &mut FlowBuild, budget: u32) -> FlowResult {
    let mut n = 0;
    while n < budget {
        let Some((cell, dist)) = f.heap.pop() else { return FlowResult::Done };
        if f.stamp[cell] == f.epoch { continue; }
        f.stamp[cell] = f.epoch;
        for nb in f.neighbors(cell) {                          // 4/8 邻，固定顺序
            let nd = dist + f.cost(nb);
            if nd < f.best[nb] { f.best[nb] = nd; f.heap.push(nd, nb); }
        }
        n += 1;
    }
    FlowResult::Pending                        // 下 tick 从 f.heap 续跑；完成前读旧只读副本
}
// 每 tick 调度：固定工作量预算 + 每 tick 固定请求数；墙钟只作 trace 遥测
const PATH_REQ_PER_TICK: usize = 256;
const ASTAR_EXPANSIONS_PER_REQ: u32 = 512;     // 超限 -> Unknown（可重试，失败也进冷却）
```

- 来源：`14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71`（`PathTime=3ms`）× `PathfindingSystem.cs:78`（256 请求）；`16-veloren:common/src/astar.rs:53` / `101,158`（`poll(iters)` 与 `PathLength` 四档）；`12-mindustry:core/src/mindustry/ai/Pathfinder.java:341`（`updateFrontier(data, maxUpdate)`）；`research-sim-ai-pathfinding-perf.md:149-155`（固定节点数 vs 墙钟的裁决）。
- 参数建议（《新世界盒》默认档；预算以 `synthesis/blueprint/CONTRACTS-R0.md` v0.2 终稿 19:11 为唯一权威，〔R0:C-04/STG-1…STG-SUM、R0-DEC-09、R0-OPEN-09〕）：`PATH_REQ_PER_TICK=256`（PathQueue `MAX_PENDING_REQUESTS=4096` 拒绝低优先级）、`SLICE=64`、单请求 `ASTAR_EXPANSIONS_PER_REQ=384`（硬上限 2,048，R-SA §4.9）；流场每 tick 4,096 节点/按 1 ms 切片；活跃块 ≤64（2a 峰值 0.60 ms；全图 CA 1.79 ms 禁止常态，EV-P01/P03/P05）。八阶段预算（1024²，常规/峰值 ms）：命令 0.02/0.05；2a 环境 0.30/0.60 + 2b `grid_physics` 0.25/0.50 = 环境 0.55/1.10〔STG-2A/STG-2B〕；感知 0.40/0.70〔STG-3〕；规划 0.50/0.80 = 4u 效用 0.20/0.30 + 4p 路径 0.30/0.50〔STG-4/STG-4U/STG-4P〕；裁决 0.15/0.25；移动 0.25/0.40；周期 0.20/0.30；事件/归档 0.10/0.15；发布子步 0.15/0.25；**合计 2.32/4.00 ms**；512²/2048² 峰值合计 2.00/8.00 ms〔STG-SUM〕。`PathQueue` 1.0 ms/tick 为**峰值上限/硬守卫**（常规 0.20–0.40 ms 摊销；`GATE-08` `path_ms_p95 ≤ 1.0 ms`；>0.40/0.50 ms 节流、>1.0 ms 熔断）。时间轮 4096 桶＋溢出表、读档由 16C `ScheduledOp` 重建〔R0:C-02/WHEEL-01、R0-DEC-11〕。**这些是设计冻结预算（非已达标）；`wb_headless bench` 与 `GATE-09` 实测验收（GAP-P18）前不得当作事实。**

### P5 GPU 视觉层边界与带宽估算（可选路径）

```text
// 推荐结构：CPU 权威 → 每 N tick 上传“活跃块定长缓冲” → GPU 派生（烟/水/光/热浪）→ 只读回显
CPU（权威）:  chunk 状态 / 粒子发射源 / 天气参数
   │  upload (仅在活跃块变化时): texel = [r,g,b,a] u8/u16 或 storage buffer（定长）
   ▼
GPU（派生）:  ping-pong / 双缓冲纹理（读旧写新或 BCA 四相位）
   │  每帧至多 1 次异步回读（PBO + fenceSync / mapAsync），延迟 1 帧
   ▼
表现层（渲染/DataView）；回读结果只做视觉反馈，不进入裁决
```

- 来源：`21-sandspiel:js/fluid.js:801-814`（PBO+fenceSync；WebGL1/iOS 退同步 `readPixels`）、`21-sandspiel:crate/src/lib.rs:31-36`（4 B `Cell` + 4 B `Wind` 接口）、`21-sandspiel:js/glsl/velocityOut.glsl:10`（±250 编码）；`22-sands-of-rust:shaders/compute.frag:72`（四相位 `timedGridIndex`）；`24-alien:source/Engine/Impl/SimulationKernelsService.cu:83,198`（固定 kernel 顺序 + CUDA Graph 按配置键缓存）；`ext-research-sim-foundations.md:60`（“后台切片”= 同线程跨帧状态机）。
- 带宽工程量级（来源 `reports/22-sands-of-rust/REPORT.md:557-570`，报告算术估算）：每帧状态纹理流量 ≈ `(5 + 4k)·W·H·16B + copy + display`；`W×H=800×450`、平均命中第 6 条规则（k≈6）≈ 178 MB/帧 ≈ 10.7 GB/s@60fps。`24-alien` 显存固定底座（DEEP_DIVE §6.4）：主随机表 128 MiB + 次随机表 4 MiB + 堆/神经网/processMemory 视容量 70–120 MB 级 —— **GPU 方案的固定成本必须按“每世界实例”算**。
- 迁移注意：整数 ID 纹理/storage buffer 替代浮点相等；去掉多余 copy pass 改乒乓；相位用 `u32 & 3`；`sync`/PBO 状态机要按尺寸重置（`21-sandspiel` 的 `reset()` 不重置 `sync`）。

### P6 渲染与光照批处理（分块 + 图集 + 降分辨率）

```text
渲染一帧（主线程）：
  1. 消费最新只读快照/差量（预算 ≤1.5 ms）：更新可见 chunk 的 tile/精灵数组
  2. 对每个可见 chunk（32×32 或 30×30）：
       if chunk.dirty_visual → 重建该 chunk 的合并 mesh（共享角点；不逐格四边形）
       精灵实例 = 紧凑 48 B/实例（pos8+uv16+tint16+flip/key8）；按 y 行带排序
  3. 光照：在 1/4 分辨率缓冲累加光源（≤ 可见点光上限），上采样叠加；只用最近 N 盏动态光
  4. 数据图层（Overlay/DataView）：按“每格函数 + 调色板纹理”离线烘焙，节流重建（如 5 s 或切层）
```

- 来源：`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:37`（`chunksize=30`、`ChunkMesh`、`LightRenderer.scaling=4`，报告 §8.2）；`25-fantasy-map-generator:src/renderers/layers.ts:264`（38 层注册表 + 视口物化）；`01-ashfolk` `patch-grid.ts:79`（实例化 LOD）；`ext-research-rendering-animation.md:171-190`（`SpriteInstance` 80 B vs 紧凑 48 B；20k 精灵 1.6 MB/帧 vs 0.96 MB/帧；`bevy_light_2d` 点光上限 82、遮挡体 128）。
- 预算（`13-性能工程与基准.md:7`）：draw call ≤40/30/20（高/中/低）；纹理内存 ≤64/48/32 MiB；可见地形块 mesh ≤80；精灵实例 ≤6,000/4,000；快照同步 ≤1.5 ms；UI 布局 ≤1 ms（仅变更时）。自动降档只改视觉项，不改模拟精度/活跃块/分频（同文件 §10）。

### P7 时间轮与定时工作（延迟工作收敛）

```rust
// 《新世界盒》R0 v0.2 冻结：固定 4096 桶（1 桶=1 tick，覆盖 4096 tick=10.24 游戏年）
// ＋溢出表 BTreeMap<u64, Vec<ScheduledOp>>；桶内按 (due_tick, category, serial) 全序；
// 到期项在阶段 1 Command 的 pop_due 取出；时间轮桶不单独存档，读档由 16C ScheduledOp 按 due_tick % 4096 重建
// 〔R0:C-02/WHEEL-01、R0-DEC-11、C-03/SAVE-16〕（13-widelands 的 65536 桶仅作参考先例）
const WHEEL_BUCKETS: u64 = 4096;
struct TimeWheel { buckets: Vec<BinaryHeap<ScheduledOp>>, overflow: BTreeMap<u64, Vec<ScheduledOp>>, now_tick: u64 }
fn schedule(&mut self, due_tick: u64, op: ScheduledOp) {
    if due_tick < self.now_tick + WHEEL_BUCKETS { self.buckets[(due_tick % WHEEL_BUCKETS) as usize].push(op); }
    else { self.overflow.entry(due_tick).or_default().push(op); }      // 超出窗口 → 溢出表，随 now 迁回
}
fn pop_due(&mut self, tick: u64, out: &mut Vec<ScheduledOp>) {          // 阶段 1 调用
    self.now_tick = tick;
    if let Some(v) = self.overflow.remove(&tick) { out.extend(v); }
    let b = (tick % WHEEL_BUCKETS) as usize;
    while let Some(top) = self.buckets[b].peek() {
        if top.due_tick != tick { break; }                              // 跨轮残留
        out.push(self.buckets[b].pop().unwrap());
    }
    out.sort_by_key(|o| (o.due_tick, o.category, o.serial));            // 全序，确定性
}
```

- 来源（机制/参考）：`13-widelands:src/commands/cmd_queue.h:28`（65536 桶 + “移除了大游戏瓶颈”注释，仅作先例参考）、`13-widelands:src/commands/cmd_queue.cc:73-129`（逐毫秒执行并写同步流）；`19-citybound:cb_time/src/actors/mod.rs:21`（有序 sleeper 表）；`18-cataclysm-dda` 活动物品分桶；`research-sim-ai-pathfinding-perf.md:100-110`（分频注册表）。**本作口径**以 `CONTRACTS-R0.md` v0.2 为准：固定 `WHEEL_BUCKETS=4096`（`R0-DEC-11`、〔R0:C-02/WHEEL-01〕），时间轮 1024/65536 桶均不得写进蓝图；`ScheduledOp` 随段 16C 入档（`C-03/SAVE-16`）。
- 复杂度：入队 O(log 桶内元素)，到期 O(1)/项 + 桶内弹出；`WHEEL_BUCKETS` 变更须走契约变更并升 `data_hash`；桶宽与回绕不入档（由 16C 重建）；不建议自研“全局 priority_queue”（`13-widelands` 自述历史瓶颈）。

### P8 预算表与量级速查

**表 A：《新世界盒》四档预算（唯一权威：`synthesis/blueprint/CONTRACTS-R0.md` v0.2〔R0:C-04/TIER-01…04、TIME-01/02、STG-SUM〕；`13-性能工程与基准.md:32-37`、`research-sim-ai-pathfinding-perf.md:670-677` 内容档 C0/C1/C2）**

| 档 | 地图 | 具名个体 | 抽象乡民 | 单步 P95 | 单步 P99 | 1× 帧 | 稳态内存 | 冷启动 | 存档峰值 | 内容档 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 小 | 512² | 500 | 5,000 | ≤2 ms | ≤4 ms | ≥60 FPS | ≤192 MiB | ≤1 s | ≤256 MiB | C0 |
| 默认 | 1024² | 2,000 | 20,000 | ≤4 ms | ≤8 ms | ≥60 FPS | ≤512 MiB | ≤3 s | ≤1 GiB | C1 |
| 大 | 2048² | 8,000 | 80,000 | ≤8 ms | ≤16 ms | ≥60 FPS | ≤1 GiB | ≤8 s | ≤2 GiB | C2 |
| 压力（基准） | 2048² | 20,000 | 200,000 | ≤12 ms（尽力） | ≤24 ms | ≥60 FPS | ≤2 GiB | ≤15 s | ≤4 GiB | C2 |

- 1024² 默认档八阶段预算（R0 v0.2 终稿 19:11 权威，〔R0:C-04/STG-1…STG-SUM、R0-DEC-09、R0-OPEN-09〕；**常规负载 2.32 ms / 峰值 4.00 ms**；下表为“常规/峰值”ms）：命令 0.02/0.05；2a Environment 0.30/0.60 + 2b `grid_physics` 0.25/0.50 = 环境 0.55/1.10〔STG-2A/STG-2B〕；感知 0.40/0.70〔STG-3〕；规划 0.50/0.80 = 4u 效用 0.20/0.30 + 4p 路径 0.30/0.50〔STG-4/STG-4U/STG-4P〕；裁决 0.15/0.25；移动 0.25/0.40；周期 0.20/0.30；事件 0.10/0.15；发布子步 0.15/0.25；**合计 2.32/4.00 ms**。`PathQueue` 1.0 ms/tick 为**峰值上限/硬守卫**（常规 0.20–0.40 ms 摊销；〔R0:C-04/GATE-08〕`path_ms_p95 ≤ 1.0 ms`），超限即节流/分帧（>0.40/0.50 ms 节流，>1.0 ms 熔断本 tick 新请求，记 `path_backlog`）；2a 全图扫描 1.79 ms 禁止常态（EV-P01）；时间轮 4096 桶＋溢出表〔R0:C-02/WHEEL-01、R0-DEC-11〕。512² / 2048² 峰值合计 2.00 / 8.00 ms〔STG-SUM〕。状态：`【设计冻结】`（**非已达标**，验收见 `C-04/GATE-09` 与 `[待实测 GAP-P18]`）；可行性依据为 `prototype-results.md` 与 `evidence-ledger.md` v1.1 EV-P01…P16，未迁移生产内核 `[原型未迁移]`。
- 倍率换算（`13-性能工程与基准.md:20-28`；〔R0:C-04/TIME-02/03〕）：1×=100 ms/步、10×=10 ms、25×=4 ms（设计上限）、50×=2 ms、100×=1 ms（尽力，只能对活跃块精算 + 远区积分）。**4 ms 只换来 25×；100× 靠“远区成本 ≈ 0”。**
- 过程指标（写进 bench JSON）：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier`、`active_chunks`、`spatial_rebuilds`、`deferred_evals`、`alloc_per_step`。

**表 B：量级数据与来源（实测/自述/估算分开）**

| 项目/系统 | 规模或数字 | 性质 | 来源 |
|---|---|---|---|
| 20-powder-toy 粒子池 | 612×384=235,008 粒子 × 56 B = 12.55 MiB；粗格 153×96=14,688 格 | 源码常量 | `20-powder-toy:src/SimulationConfig.h:11`、`Simulation.h:38` |
| 20-powder-toy 渲染快照 | 每帧拷贝约 2.4 MB 固定 + 13 MB 最坏；`pmap/photons/pmap_count` 每帧 `memset` 约 2.82 MB | 深挖算术 | `reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md:732,193` |
| 20-powder-toy GPU | 全仓无 CUDA/OpenCL/GLSL compute；唯一异步是渲染线程与 FFT 引力（延迟 1 帧） | 源码检索 | 同文件 §5.1/§5.3 |
| 24-alien kernel | 满配 53+5=58 次启动并入 1 张 CUDA Graph；每 tick ≥3 次主机同步 | 源码 | `24-alien:...SimulationKernelsService.cu:83`；DEEP_DIVE §4.3 |
| 24-alien 内存 | 主随机表 1<<25 int=128 MiB；`Object`≈500 B、`LightObject`=40 B、`NeuralNet` 192 B 权重 | 源码/推断 | `24-alien:...SimulationData.cu:28`、`Entities.cuh:874` |
| 24-alien 自述 | 对象数 39K–259K；“500 步/秒时 100 万步约半小时”；无公开 benchmark | 文档自述 | `reports/24-alien/REPORT.md:485-560`、DEEP_DIVE §4.6 |
| 22-sands-of-rust | 800×450 格 ≈178 MB/帧 ≈10.7 GB/s@60fps；WebGL1 规则上限约 255；4K 场双状态纹理约 265 MB（推断） | 报告估算 | `reports/22-sands-of-rust/REPORT.md:557-570,505-513` |
| 21-sandspiel | 300×300=90,000 格；CPU 两遍全网格；GPU 流体 13 pass、25 次 Jacobi；PBO+fence 异步回读 | 源码 | `21-sandspiel:crate/src/lib.rs:31`；DEEP_DIVE_FLUID §2/§3 |
| 14-space-station-14 | 大气 15 TPS/3 ms/每 30 瓦片；LINDA `Archive` 占约 1/5；寻路 256 请求/3 ms；HTN 4 ms/128 NPC；PVS 50/200/250 预算 | 源码常量 | `reports/14-space-station-14/REPORT.md:440-500`、`CCVars.Atmos.cs:122` |
| 12-mindustry | 流场 `maxUpdate=8ms`、`updateFPS=60`（8 ms/60 Hz；源码实读 `Pathfinder.java:26-28`）；30×30 分块；快照 ≤800 B；逻辑块 `ipt=1`；`ControlPathfinder` 簇 12×12 | 源码 | `12-mindustry:...Pathfinder.java:26-28`、`FloorRenderer.java:37` |
| 17-project-alice | 300k pop 上限；61 对象/79 关系；`executions_per_block = 16/vector_size`；`parallel_for(0,15)`；730 天预模拟在 release 只跑 2 步；`ideology_buffer` 规模估算约 19 MB | 源码/深挖 | `17-project-alice:src/economy/demographics.cpp:2116`；DEEP_DIVE §4.6、SUMMARY |
| 18-cataclysm-dda | 132×132×21 气泡；`level_cache` 约 1.5 MiB/层 ×21≈32 MiB；光射线 92,160→7,680；保存 70% 成本花在文件存在检查 | 源码注释/深挖算术 | `18-cataclysm-dda:src/lightmap.cpp:864`、`src/mapbuffer.cpp:252-255`；DEEP_DIVE §3.1 |
| 13-widelands | 65536 桶时间轮；逻辑线程 50 ms、UI 30 FPS；`Field` 约 41 B（LP64 计算）；Pathfield 池最多 8 | 源码/深挖 | `13-widelands:src/commands/cmd_queue.h:28`、`src/logic/field.h:56` |
| 19-citybound | 3 tick/模拟秒、微交通再慢 6×；跟驰/寻路 10 tick 相位；预分配 60 万车；服务端 120 FPS 上限；**无并行** | 源码/深挖 | `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:255`；DEEP_DIVE §1.7/§7.2 |
| 01-ashfolk | 640² 世界、10 Hz、每批 ≤40 tick、墙钟 ≤0.25 s、地表每刻 32 行、导航每 50 tick 重建 | 源码 | `01-ashfolk:src/simulation/simulation.ts:45-46`、`surface.ts:8` |
| 05-stella-dei | n=7 共 163,842 点/327,680 面；约 224 B/点 → 36.7 MB；n=8 → 146.8 MB；每帧上传约 8.5 MB（60fps≈512 MB/s）；每 tick 约 48 次 Job 分配（8 核推断） | 深挖推导 | `reports/05-stella-dei/DEEP_DIVE_climate_grid_simd.md:75-95`、part2 §4.1 |
| 02-gaia-maker | 128×64=8192 格、默认 4 线程；热 6 子迭代/水汽 4 子迭代；约 40–60 次全图扫描/周期 | 深挖估算 | `reports/02-gaia-maker/DEEP_DIVE_climate_civ_engine.md:100-110` |
| 16-veloren | `SIMULATED_TICK_SKIP=10`、`(seed+tick)%10`；A* 四档 `max_iters` 500/5,000/25,000/75,000、每帧 poll 250–750；RegionMap 512×512；7 档同步降频 | 源码/报告 | `reports/16-veloren/REPORT.md:346-380`、`rtsim/src/rule/npc_ai/mod.rs:97` |
| 23-thrive | `barrier1 = new SimpleBarrier(2)`；AVX2 `Vector256` 云扩散；基准目标 150 细胞/10 物种压至 2500 实体 60 FPS；AutoEvo 5–20 ms/步、并发 ≤1000 步 | 源码/自述 | `23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11`、`CompoundCloudPlane.cs:934` |
| 06-rim-rs | 单线程、无 rayon；12×12 区域、30 区域回退；相机 LOD 1–5 vs 15 tick；60/150/200/250/600 错峰 | 源码/报告 | `06-rim-rs:crates/rimworld_sim/src/hash.rs:16`、`camera.rs:84` |
| 03-worlds | 每帧 0.02 s 实时预算；更新跨度 5 年～约 16 万年；单线程模拟 | 源码/报告 | `03-worlds:Assets/Scripts/2D/GuiManagerScript.cs:24` |
| 04-songs-of-foss | 约 1,004,672 格；65,536 粗气候（1:15.3）；86,400 经度槽；每帧 1/30 s、单帧 ≤1/120 s | 源码/报告 | `04-songs-of-foss:sote/game/entities/world.lua:143`；REPORT §8.2 |
| 09-goblin-camp | 25 Hz；水 1/50 抽样、自由物品约 5 s、NPC 思考 5 Hz；匈牙利 ≤20×20；寻路线程上限 12 | 源码/报告 | `09-goblin-camp:Source/Util/Game.cpp:1220`；REPORT §8 |
| 25-fantasy-map-generator | 46 步管线；默认 10k 点、100k 实验档；战斗 ≤331 ms、6 tick ≤64 ms（自述）；无 Web Worker | 文档自述 | `reports/25-fantasy-map-generator/SUMMARY.md:49`；REPORT §8.5 |
| 26-worldengine | 512² float64=2 MiB/层，约 15 层≈30 MiB；9 阶段 100 子种子；20,000 雨滴；侵蚀/水文/群系/绘图 Python 逐格 | 源码/估算 | `26-worldengine:worldengine/simulations/hydrology.py:13`；REPORT §8.3 |
| 蓝图研究 | `SpriteInstance` 80 B vs 紧凑 48 B；20k 精灵上传 1.6 MB/帧 vs 0.96 MB/帧；wgpu 默认 2D 纹理 8192、UBO 64 KiB、SSBO 128 MiB | 实测/文档 | `ext-research-rendering-animation.md:171-190` |
| 原型 `sim-core`（自研实测，`synthesis/blueprint/prototype-results.md` §sim-core；`evidence-ledger.md` v1.1 EV-P01…P16；`PERF_BUDGET.md`） | CA 1024² 串行全量 1.79 ms/tick、2048² 7.74 ms/tick；脏块跳过 0.408/0.982 ms（静止 2.1/8.1 µs；局部笔刷 0.080/0.124 ms）；并行 2/4/8/20T：1024² 1.19/0.696/0.404/0.295 ms、2048² 4.42/2.40/1.38/1.03 ms（逐字节一致）；空间哈希查询 1.03–1.11 µs/次、动态 46.6 ns/op；A* 短 median 8.6 µs（p95 27.8 µs）/长 median 381 µs（p95 1.38 ms）；流场 256² 建场 median 1.96 ms（p95 2.40 ms）；调度 100 万条相位分组 0.103 ms；存档纯编/解 1.22/1.38 ms（10 万实体 5.34 MiB）；11 单测全过（EV-P16） | 【原型实测·开发机】（i7-12700H/20T·Win11）`[原型未迁移]` | `synthesis/blueprint/prototype-results.md:20-55`；`synthesis/blueprint/evidence-ledger.md:399-420`（§7.2 EV-P01…P16）；`synthesis/blueprint/PERF_BUDGET.md` §2.1 |

## 选型决策树 / 决策矩阵

### 按场景推荐

| 场景 | 推荐方案 | 理由与先例 |
|---|---|---|
| **小规模原型（≤512²、≤500 具名、单机）** | 单线程固定 8 阶段 + 分块 SoA + `CellSet` 活跃集 + 简单分频；渲染用 Bevy 默认 2D 精灵/瓦片；暂不上 rayon 与 GPU compute；先接 `wb_headless bench` 四口径 | 与 `01-ashfolk`/`02-gaia-maker` 同量级；`ext-research-sim-foundations.md:112-118` 建议先跑串行基线再评估并行；`prototype/sim-core` 先行 |
| **中等规模单机（1024² 默认档、2,000 具名 + 20,000 抽象）** | 单模拟线程 + 阶段 2/3/4 固定分区 rayon（PARTS=16）+ 活跃块/积分两态 + 分频注册表 + 时间轮（4096 桶＋溢出表；〔R0:C-02/WHEEL-01、R0-DEC-11〕）+ 计数分配器零分配门 + 分块渲染缓存/实例化 | 预算表默认档 4 ms P95（常规 2.32 ms/峰值 4.00 ms，〔R0:C-04/STG-SUM〕）；`research-sim-ai-pathfinding-perf.md:664-731`；`14` 的预算状态机只用于寻路/流场/大范围事件（同线程、工作量预算） |
| **大规模/多人（2048²、20k 具名/200k 抽象、锁步或权威主机）** | 在默认档之上：冷档案分页 + 位压缩 + 内容档 C2 基准；协作式暂停点（帧末唯一让路点）+ 命令队列；锁步时全链路整数/定点与 state hash；权威主机时增量/快照分档下发（见专题 14） | `17-project-alice` 的固定顺序 + 双实例 checksum；`13-widelands` 同步流；`ext-research-sim-foundations.md:153-157` 的“工作量预算而非墙钟” |
| **Web / WASM / 浏览器** | 模拟内核保持单线程（rayon 在 wasm 自动退化顺序）；生成/重算放 Worker 并保纯数据边界；GPU 只做视觉层（WebGL2 纹理/WebGPU compute），状态回读异步 1 帧；内核不依赖 `std::time`/线程 | `ext-research-sim-foundations.md:136`（wasm 退化）；`01-ashfolk` 的 Worker 契约 + 单在途背压；`21-sandspiel` 的 PBO+fence 回读与 `22` 的无回读局限 |
| **GPU 计算（独立视觉层/落沙小游戏/微观演化盘）** | WebGPU/wgpu compute + 整数 ID 纹理/storage buffer + 乒乓 FBO + 定长 4–16 B/格；CPU 参考实现 + 逐格黄金对拍共享同一规则/相位表；单独存档格式、单独确定性口径 | `22-sands-of-rust` 的 BCA 四相位（但改整数/去 copy/去浮点相等）；`21-sandspiel` 的 4 B 接口；`24-alien` 的固定 kernel 顺序 + 图缓存（但不用其无种子 RNG/同步墙） |
| **内容/世界生成（离线）** | 分阶段管线 + 每阶段冻结子种子 + 阶段耗时/热图；重计算放后台慢作业池（可取消）；NumPy/Rust 向量化；结果只读缓存；写 `data_hash` | `26-worldengine` 9 阶段 100 子种子；`04-songs-of-foss` 粗格气候 1:15.3；`25-fantasy-map-generator` 46 步 `{id,run}`；`16-veloren` `slowjob_pool` + 取消 |

### 维度决策矩阵（✓ 强 / ⚠️ 有条件 / ✗ 弱或不适用）

| 维度 | 分块 SoA + 列式表 | 通用 ECS（bevy_ecs/hecs） | Actor 每实体 | 单线程顺序 | 多线程/块并行 | GPU compute |
|---|---|---|---|---|---|---|
| 确定性/回放（同线程同构建） | ✓ | ⚠️ 迭代序/并行执行器非全序 | ⚠️ 消息顺序需定序 | ✓ | ⚠️ 仅只读→私有→有序合并 | ✗ 跨设备浮点/调度不稳 |
| 缓存局部性/吞吐 | ✓ | ✓（archetype 内连续） | ✗ 每实体对象+消息 | ✓（顺序扫描） | ✓（分块） | ✓（大规模） |
| 逐格场（气候/温度/火/水） | ✓ | ✗ | ✗ | ✓ | ✓（双缓冲） | ⚠️ 仅视觉/独立模式 |
| 具名实体的稀有组件/Mod | ⚠️ 旁表+注册表需纪律 | ✓ | ⚠️ 内存/序列化重 | ✓ | ⚠️ 写冲突 | ✗ |
| 存档/版本迁移 | ✓ 列式段表 | ⚠️ 无统一序列化路径（Veloren 教训） | ⚠️ 消息/状态散落 | ✓ | ✓ | ✗ 状态难导出 |
| 延迟/交互复杂系统（HTN/寻路） | ✓ 预算状态机 | ✓ | ⚠️ 每实体 Actor 爆炸 | ✓ | ⚠️ 需发布式副本 | ✗ |
| 小规模原型成本 | ✓ | ⚠️ 学习/版本耦合 | ⚠️ | ✓ | ⚠️ 过早 | ✗ |
| 2048² 压力档 | ✓ | ⚠️ | ✗ | ⚠️ 需活跃块+分频 | ✓ | ⚠️ 仅渲染/视觉 |

**《新世界盒》默认组合**：场层分块 SoA（✓）+ 实体层分域列式表（✓）+ 视图层 Bevy ECS（仅渲染/UI）+ 单线程 8 阶段 + 阶段 2/3/4 固定分区 rayon + 同线程预算状态机 + GPU 仅视觉。

## 避坑清单

1. **每 tick 全图/全表扫描** — 现象：512² 能跑、1024² 掉到 10 倍以下、2048² 不可玩。证据：`01-ashfolk` 作者自述 40 万格每刻全扫不可行（`docs/plan.md:48-79`）；`06-rim-rs` `pawn(id)` 线性扫、`can_reach` 每候选 A*（`sim.rs:469-485`、`work.rs:562-569`）；`14` `PowerNetSystem.cs:292` TODO。规避：活跃集 + 空间桶 + 分频 + 计数门控（`elementCount`）；全图事件走解析式/稀疏表。
2. **并行闭包共享可变数据（写-写竞争 / 主线程读后台写）** — 现象：偶发错误结果、死锁、非确定性。证据：`05-stella-dei:src/simulation/planet.zig:791,1373`（`newTemp[neighbour]+=`/`newWaterMass[target]+=`）；`12-mindustry:...ControlPathfinder.java:126-130`（主线程读、寻路线程写 + `catch(Exception ignored)`）；`24-alien` GC 每步 D2H 与固定 RNG。规避：只读旧场 → 独立输出 → 按序合并；发布不可变副本；并行闭包禁 `&mut World`、禁新建 RNG、禁浮点归约。
3. **“后台切片”放到工作线程** — 现象：机器快慢改变行为、回放分叉、锁难证。证据：蓝图 C-06（`00-baseline-review.md:219`）；`14` 同线程状态机正例；`ext-research-sim-foundations.md:60,149-155`。规避：重系统一律同模拟线程跨帧状态机；只有不参与裁决的慢作业（区块生成、法线重算、缩略图）放慢作业池并可取消。
4. **墙钟预算决定结果** — 现象：同一存档在不同机器/负载下 tick 结果不同、联机失步。证据：`14`/`12`/`33` 用 `Stopwatch`/`millis`（视觉/软预算语境）；`ext-research-sim-foundations.md:149-155`。规避：逻辑预算用固定节点数/条数/瓦片数；墙钟只做诊断与展示层守卫。
5. **用后续随机数消费顺序当契约** — 现象：加一条规则/多抽一次 RNG，旧回放全错。证据：`20-powder-toy` 单一 RNG 序列导致“任何并行化都破坏确定性”（DEEP_DIVE §5.4）；`12-mindustry` 以 `Team.setSeed(8)+3 次 random` 为补丁说明契约脆弱；`02-gaia-maker` 并行闭包每格 `get_rng()`。规避：`hash(seed, SystemId, id, tick, salt)` 无状态抽签；顺序 PRNG 只留给全局事件流并显式入档。
6. **热路径每 tick 分配 / 每帧重建容器** — 现象：帧时间尖峰、GC 抖动。证据：`10-project-porcupine` `TimeManager.cs:223-250` 每帧 `CopyTo` 新数组；`06-rim-rs` `think_for` 每次构建多组 Vec；`17-project-alice` `merge_sort` 每次 `new`；`05-stella-dei` 每 tick 约 48 次 Job 分配（DEEP_DIVE part2 §4.1）；`20-powder-toy` `flood_water` 每次 `new char[235KB]`（默认关）。规避：`Scratch` + `SmallVec` + 池化 + 计数分配器 `alloc_per_step.p95==0` 门禁。
7. **热路径 `String`/`format!`/`HashMap` 新建、`HashMap` 迭代进入裁决** — 现象：分配与顺序不可复现。证据：蓝图 `research-sim-ai-pathfinding-perf.md:683`（`SymbolId`）；`13-性能工程与基准.md:11` 通用坑；`ext-research-sim-foundations.md:51`（`ahash/foldhash` 默认态哈希跨版本/平台会变）。规避：`SymbolId(u32)`/事件 `EventId+参数`；热路径用 `rustc-hash` 固定种子或 `BTreeMap`/排序数组；裁决用全序 `OrderKey`。
8. **后台线程创建/销毁 GPU 资源** — 现象：驱动崩溃/资源竞争。证据：`08-dwarfcorp` `ChunkManager.cs:178`、`VoxelChunk.cs:105-127` 仅靠 `PrimitiveMutex`；`05-stella-dei` 上传与模拟并发被注释合理化（`planet.zig:468-470`）。规避：工作线程只产 CPU 顶点/实例数组，GPU 创建/上传/销毁只在主线程；用队列回主线程。
9. **每帧全量快照拷贝/每帧全量发送** — 现象：带宽/帧时间被拷贝吃掉。证据：`20-powder-toy` 每帧约 2.4 MB+13 MB 拷贝（可接受但需预算）；前作“Worker 整批镜像传输”教训（`13-性能工程与基准.md:11`）；`34-worldbox-multiplayer` 旧版每秒全量 JSON 打满通道（`reports/34-worldbox-multiplayer/SUMMARY.md:12`）。规避：只读快照 + 差量按脏 ID 列表 + 三缓冲；完整快照仅首帧/读档；帧契约字段表单一数据源（`01-ashfolk` 三处手工同步反例）。
10. **逐格/逐瓦片 GameObject 或重容器** — 现象：万级规模即崩。证据：`10-project-porcupine` 每瓦片一个 GameObject（`TileSpriteController.cs:42-61`）；`09-goblin-camp` 每格两个 `std::set`（`Tile.hpp:62-63`）；`26-worldengine` 生物群系 `object` 数组 + 每格 15 次 Python 调用（REPORT §8.2）。规避：网格层 flat typed array + 稀疏实体层；渲染分块合并 mesh + 实例化。
11. **uniform/稀疏块被读档展开后不回真** — 现象：存档变大、内存上涨、“空海洋”全物化。证据：`18-cataclysm-dda` `submap::load` 开头无条件 `ensure_nonuniform()`、读回空块失去 uniform 身份（`DEEP_DIVE_map_perf_data_SUMMARY.md:8`）。规避：写入口 copy-on-write；读档后重新判定并可退回 uniform；uniform 块不落盘。
12. **照抄超大常驻缓存** — 现象：小世界也吃几十 MiB/百 MiB。证据：`18` `level_cache` 约 1.5 MiB ×21≈32 MiB（深挖 §3.1）；`24-alien` 132 MiB 随机表是固定底座；`20-powder-toy` `portalp` 3.62 MB、`gol` 4.70 MB 常驻仅少数元素用（DEEP_DIVE §5.4）。规避：按需/稀疏分配；按内容档与地图档缩放；GC/释放不用的池。
13. **缓存失效漏标脏（幽灵视野/幽灵墙）或一改全表作废** — 现象：视觉不更新或性能崩。证据：`18` DEEP_DIVE §8.4 对照 A（漏 `set_transparency_cache_dirty`）；`06-rim-rs` `light_key`/`roof_revision` 缓存门控。规避：唯一写入口置脏 + 全局单调 revision + 非修改点输入快照 `memcmp`；每层/chunk 粒度。
14. **固定步长/sim 依赖帧率与墙钟** — 现象：倍速/暂停/自动保存漂移。证据：`13-widelands` 自动保存触发受 fps 影响（`src/logic/game.cc:878-881`）；`02-gaia-maker` `FixedUpdate` 里用 `Time<Real>` 自门控（`manage_planet.rs:79,160-245`）；`08-dwarfcorp` `ElapsedGameTime.Milliseconds` 只取余数。规避：固定步长 + 世界钟/墙钟双时钟；倍速 = 每帧多跑 tick；自动保存排入世界钟命令。
15. **没有任务上限/无界队列/请求风暴** — 现象：内存增长、帧时间不可控。证据：`19-citybound` `AsyncCounter` 无超时；`18` `move_hordes` 无节流（`overmap.cpp:1560-1601`）；`27-neighborly` 离场只去 `Active` 不销毁、长跑线性增长。规避：请求队列有界 + 每 tick 固定条数 + TTL/去重（同 key 合并）+ 幂等键；每类容器有上限并可观测。
16. **有界探测/静默失败导致数据丢失** — 现象：对象/连接/消息悄悄消失。证据：`24-alien` `ObjectGrid` 链硬上限 10、`HashMap::contains` 只探 10 步、`scheduleDeleteConnectionPair` 满即丢、Host 同步失败不检查（SUMMARY 避坑）；`17-project-alice` SPSC 队列满静默丢消息（`notifications.cpp:13`）；`12-mindustry` `ValidateException` 静默。规避：失败计数与告警、可观测的 dropped 指标；上限触发扩容或显式拒绝而非静默丢。
17. **把后端/GPU/图缓存当权威或随意重捕获** — 现象：扩容后崩溃/图失效/存档缺状态。证据：`24-alien` 设备驻留数组描述符让扩容只改设备指针而不重捕获（DEEP_DIVE §1.2）；GC 动态分支被排除在图外；`21-sandspiel` 纹理格式错配（RG16F 按 RGBA 上传）导致 `INVALID_OPERATION` 隐患（`Q13`）。规避：权威状态 CPU 可序列化；GPU 资源可重建；缓存键显式列举全部条件（`CudaGraphConfig` 思想）；格式/尺寸在创建时校验并写测试。
18. **自动存档/内容加载的 I/O 成本失控** — 现象：存档卡顿、启动慢。证据：`18` 保存 70% 成本在“检查文件是否存在”（`mapbuffer.cpp:252-255`）；`17-project-alice` 文档称保存曾因 quad 检查接近 70%；`04-songs-of-foss` 每次刷新整张 1230² 纹理重建（`game.lua:2623`）。规避：uniform 跳过 + 单归档容器 + 按名查表；存档写临时文件原子替换；启动用二进制缓存（`flexbuffer`/编译产物）按内容哈希失效。
19. **以为“高 FPS = 倍率达标” / 拿 512² 替 2048² 说话** — 现象：HUD 显示 5× 实际只有 1×；验收失真。证据：`13-性能工程与基准.md:82-84`（前作绘制 FPS 198 但 2048² 整世界 33 步/秒）；前作忙时静默丢步仍显示配置倍率。规避：四口径分开报；HUD 读“已提交步数”；基准报告含 `throughput_sps/speed_achieved/active_chunks`；每档三次取 P95 中位。
20. **把未实测的自述数字当预算依据** — 现象：按 24-alien 的“百万粒子实时”或 25-FMG 的“≤331 ms”做设计，结果差一个量级。证据：`24-alien` SUMMARY 局限（无公开 benchmark）；`25-fantasy-map-generator` SUMMARY 局限（未运行、数字来自文档自述）。自研原型 `prototype-results.md` §sim-core（EV-P01…P16）已产出实测，但未迁移生产内核、不得写成验收阈值 `[原型未迁移]`。规避：区分自述/估算/实测（状态戳按 DR-04）；先 `wb_headless bench` 拿本机基线；预算一律引 `CONTRACTS-R0.md` v0.2 与 `PERF_BUDGET.md`/`evidence-ledger.md` v1.1。
21. **内存/索引漂移与隐式契约** — 现象：改并行就爆、加字段就丢。证据：`17-project-alice` 并行 scratch buffer 只靠注释约定（`economy.cpp:1839/1922`、DEEP_DIVE §4.5 #3）；多处函数内 `static` 缓冲默认串行；`18` `level_cache` 可平凡拷贝依赖 `static_assert`。规避：`Scratch` 显式传参；禁止函数内 `static` 可变缓冲；`static_assert`/`rustc` 类型约束；并行 buffer 用类型系统独占（`&mut ScratchPart`）。
22. **反射/查找类热路径每次重做** — 现象：单次便宜、十万次变瓶颈。证据：`33-zhulu-rebuild` 热路径反射需缓存 `FieldInfo`（`OfficialRatingManager.cs:41-75`）；`32-worldbox-mcp` `GetMethod(name,flags)` 遇重载抛 `AmbiguousMatchException`。规避：启动期构建一次表（事件分发表/原型表/`FrozenDictionary`），热路径只查整数索引。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

### Must（P0，决定架构是否返工）

| # | 动作 | 技术方案 | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| M1 | 固化四口径与四档预算表 + 回归门 | `wb_headless bench --profile all` 输出 JSON（step_ms/phase_ms_p95/throughput_sps/active_chunks_p50/alloc_per_step/mem_mib/save_bytes/speed）；CI 相对基线 P95 退化 >10% 或 `alloc_per_step.p95` 0→非0 即失败；每档三次取 P95 中位并记 host | `13-性能工程与基准.md:32-42,71-108,277-318`；`research-sim-ai-pathfinding-perf.md:664-731`；`14-space-station-14` Prometheus 直方图；`23-thrive` `MicrobeBenchmark` | 2–4 人日；风险：初期数据少易调阈值——只允许“记录差距”不允许改阈值 |
| M2 | 三层数据布局与内存预算落地 | 场层 32×32 chunk SoA（16 B/格）；实体层分域列式表 + `PersonId{idx,gen}` + 稳定 u64 ID + 稀有旁表（`Sparse<T>`）；热列连续、冷数据分页；`SymbolId` 驻留；字段位宽 `u8/u16/i16` 与 `BitSet`；元素/气候等新增层走稀疏覆盖或替换旧字段，不加穿 16 B/格 | `17-project-alice:src/gamestate/system_state.cpp:4937`；`ext-research-sim-foundations.md:41-53`；`18-cataclysm-dda:src/level_cache.h:110`；`08-dwarfcorp:...VoxelData.cs:16` | 1–2 周；风险：字段注册表跨 03/04 章对齐（见专题 01 冲突 1） |
| M3 | 单线程 8 阶段 + 只读阶段固定分区并行 | 阶段 1 命令（按 seq）→ 2 环境（按 chunk，读旧写新 swap）→ 3 感知（按 `id % PARTS`，PARTS=16）→ 4 规划（同上，只入队路径请求）→ 5 裁决（串行 `OrderKey` 全序）→ 6 提交 → 7 周期 → 8 事件/发布；并行闭包只写各自分区缓冲；合并按分区升序再全排序；禁浮点求和并行 | `research-sim-ai-pathfinding-perf.md:82-100,686-695`；`ext-research-sim-foundations.md:142-157`；`17-project-alice:src/gamestate/system_state.cpp:4957`；`02-gaia-maker:src/planet/heat_transfer.rs:101` | 3–5 人日；风险：分区缓冲内存与合并排序成本；用 `PARTS` 固定不随线程数变 |
| M4 | 活跃块 + 分频注册表 + 积分推进 | `FreqSpec/systemId/period/stagger/phase` 进 `wb_data`；`due()` 用 `id%period` 或 SplitMix64 哈希错峰；`SimMode::{Precise, Integrated{last_tick}}`，活跃判定只看模拟状态；非活跃块每 8 tick 错相积分，激活时先补结离散事件；写 `data_hash` | `13-性能工程与基准.md:134-203`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`；`06-rim-rs:crates/rimworld_sim/src/hash.rs:16`；`01-ashfolk:src/world/cell-set.ts:3` | 3–5 人日；风险：补结规则是“世界定义语义”，必须与普通步进同参数并测一致性 |
| M5 | 同线程跨帧预算状态机 + 工作量预算 | 流场/寻路/大范围事件：`poll(budget_units)` 游标/前沿，固定节点数（如 4,096 缓冲/刻；A* 512 扩展/请求、硬上限 2,048）；每 tick 固定请求数 256；`FlowResult::{Pending,Done}`；完成前读旧只读副本；超限入冷却；墙钟只作 trace 统计 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:82`；`16-veloren:common/src/astar.rs:53`；`12-mindustry:...Pathfinder.java:341` | 3–5 人日；风险：固定工作量预算的行为节奏需调参（不可按机器快慢改变结果） |
| M6 | 零分配契约 + 池化 | `Scratch` 随 `World` 持有并按人口档预留；debug 计数分配器断言 `step()` 零堆分配；结构修改走延迟命令缓冲/删除队列；`SmallVec` 内联容量（手持 4、意图 8、线索 6）；事件文本只在视图生成 | `13-性能工程与基准.md:237-260`；`research-sim-ai-pathfinding-perf.md:683-684,697-701`；`20-powder-toy:src/simulation/Simulation.cpp:1995`；`23-thrive` CommandBuffer | 2–3 人日；风险：预分配内存上升；按档位配置容量并记 `alloc_per_step.max` |
| M7 | 渲染/模拟分离 + 主线程上传 + 分块合批 | 模拟发布只读快照/脏 ID 差量（三缓冲/`arc-swap`）；渲染按可见 chunk 缓存合并 mesh（共享角点，32×32 或 30×30）、精灵实例化（紧凑 ≤48 B/实例）、图集、y 行带排序；光照 1/4 分辨率；工作线程只产 CPU 数组、主线程上传；快照同步 ≤1.5 ms | `ext-research-rendering-animation.md:130-190`；`12-mindustry:...FloorRenderer.java:37`；`25-fantasy-map-generator:...layers.ts:264`；`01-ashfolk` `patch-grid.ts:79`；`08-dwarfcorp` 反例 | 1–2 周；风险：Bevy 0.20.1 API 漂移（锁版本）；先做默认 sprite 再替换 |
| M8 | 可观测与剖析基础设施 | 每阶段 `tracing` span（feature gate）、`wb_headless --features trace -- bench ... --trace`；egui debug 性能面板（四口径/阶段 P95/活跃块/draw call/内存）；RSS 采样；`cata_timer` 式分层计时；每里程碑更新基线 | `13-性能工程与基准.md:71-108,320-370`；`18-cataclysm-dda` `perf.h:18-122`；`20-powder-toy` `FrameTime` EMA；`14-space-station-14` 直方图 | 2–3 人日；风险：span 不进 release 常规路径（编译期剔除） |

### Should（P1，体验/质量）

| # | 动作 | 技术方案 | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| S1 | 空间索引一级 CSR 桶 + 覆盖层 | 8×8 格一层桶按 `(layer, by, bx)` 行偏移 + 成员数组，计数排序重建 O(n)；两次重建之间用 `delta/gone` 覆盖层 + 墓碑；查询固定 3×3 桶且桶内按 ID 升序；非均匀对象（建筑/巨兽/船）再评估 rstar 二级索引 | `ext-research-sim-foundations.md:208-231`；`12-mindustry` `EntityGroup.java:18`（Seq+QuadTree+IntMap）；`24-alien` 分层位图（`ObjectGrid.cuh:63` 链上限反例） | 3–5 人日；风险：覆盖层与主表不一致——加调试不变量 |
| S2 | 路径/流场发布式并发 | 流场与 A* 可放低优先级线程（请求队列 + 只读 `PassGrid` 快照 + 完成副本 `Arc<FlowField>` 原子发布），但完成时机由工作量计数决定；结果缓存键 `(goal, cost_profile, team)` + 修订号失效；直线 raycast 快路径 | `12-mindustry:...Pathfinder.java:288`；`16-veloren` 两级寻路；`ext-research-sim-foundations.md:198-204` | 1 周；风险：跨线程进度可观测；不做“主线程读、后台写同一 Map” |
| S3 | 随机流与内容哈希统一 | `wb_core::rng::stream(seed, SystemId, id, tick, salt)` SplitMix64 无状态；全局事件用显式 `RngStream` 入档；内容/生成 `data_hash` 与存档版本一起写 | `03-worlds:TerrainCell.cs:960-991`；`17-project-alice:src/economy/price.hpp:14` 周边随机用法；`01-ashfolk` 生成指纹；`ext-research-sim-foundations.md:48-49` | 2–3 人日；风险：随机消费位置可检索性——注册表 + 测试 |
| S4 | 内容档基准 + 规则求值可观测 | 加 C0/C1/C2 三档基准（40/150/300 物种、1k/5k/10k 规则），报告 `rules_evaluated_per_tick`/`ai_evals_per_tick`；内容新增必须带三组测试 + 数值基线 + 性能预算（每物种/规则） | `research-sim-ai-pathfinding-perf.md:668-677`；`13-性能工程与基准.md:12` | 3–5 人日；风险：规则表增长导致基准参数维护 |
| S5 | SIMD 与数值确定性策略 | 先保证热列对齐、SoA、简单循环让编译器自动向量化；追加热循环 `#[inline]`/`target_feature` 前先 profile；裁决链路整数/定点 Q12 + 查表三角/幂（`libm` 钉版或自研表）；发布构建禁 `-C target-cpu=native`；`X86KillDenormals` 类似手段要评估 | `05-stella-dei:src/simulation/planet.zig:25`；`23-thrive:...CompoundCloudPlane.cs:934`；`ext-research-sim-foundations.md:49-61`；`20-powder-toy` DEEP_DIVE §5.4 | 3–5 人日；风险：定点换算 bug——对照 f64 黄金用例 |
| S6 | 生成/重算放慢作业池 + 取消 | 区块生成、侵蚀、法线重算、缩略图放低优先级慢作业池；取消用原子标志；结果走 channel 回主线程；池与模拟线程独立，不共享调度 | `16-veloren:common/src/slowjob.rs:48`、`server/src/chunk_generator.rs:58-82`；`ext-research-sim-foundations.md:159-160` | 2–3 人日；风险：与确定性无关但内存峰值——限并发队列长度 |
| S7 | 渲染 LOD 与动态画质 | 缩放三档渲染 LOD（≥1.0 完整动画、0.25–1.0 单帧、<0.25 聚合标记可展开）；滚屏/UI 元素按需；自动降档只改视觉项（阈值：P95 > 预算×1.25 持续 3 s，降一档）；动态分辨率用于 Web/低端 | `13-性能工程与基准.md:7,375-395`；`01-ashfolk` `ResolutionGovernor`；`25-fantasy-map-generator` 视口物化 | 3–5 人日；风险：LOD 聚合不得改变模拟档位/成员语义 |
| S8 | 存档/启动 I/O 优化 | uniform 块跳过、按名查表（`content header` 思路）、单归档 + 段头长度校验、zstd/lz4 分块压缩、原子写 + 备份；启动用二进制缓存按 `mtime/内容哈希` 失效；存档后做 `restore` 路径压测 | `18-cataclysm-dda:src/mapbuffer.cpp:252`；`12-mindustry:...SaveVersion.java:64-88`；`09-goblin-camp` `Serialization.cpp:45-97` | 3–5 人日；风险：格式与迁移（专题 12 主导） |

### Nice（P2，以后再做）

| # | 动作 | 技术方案 | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| N1 | 模拟 Worker / 独立进程隔离（Web/编辑器） | 模拟线程 + 单向帧契约（带时间戳命令批 + 增量帧 typed array `transfer` + 单在途背压）；帧字段表单一数据源 | `01-ashfolk:src/simulation/simulation.ts:45-46`、`workers/simulation-worker-api.ts:20-25`；`20-powder-toy` `RenderableSimulation` | 1 周；风险：字段三处手工同步反例 |
| N2 | GPU 视觉层/独立落沙模式 | wgpu compute / WebGPU：整数 ID 纹理或 storage buffer、乒乓 FBO、四相位 BCA 或稳定流体 25 Jacobi、异步回读 `mapAsync`；CPU 参考实现 + 对拍；独立存档 | `22-sands-of-rust:shaders/compute.frag:72`；`21-sandspiel:js/fluid.js:802`；`24-alien` 三层模型与图缓存 | 2–4 周；风险：跨 GPU 浮点与回读格式；只做视觉/演示，不进权威 |
| N3 | 自定义 wgpu 渲染管线 | 当 Bevy 默认 sprite/瓦片在 1024² 默认档超预算时，再评估 `bevy_ecs_tilemap` 或自研分块 mesh 管线；先做基准对比 | `ext-research-rendering-animation.md:130-190`；`12-mindustry` 分块缓存 | 2–3 周；风险：与 Bevy 0.20.1 版本耦合——先以原型验证 |
| N4 | 协作式暂停点 / 外部工具入口 | 帧末唯一让路点 + `toolCount` 登记（RAII）批量进入；所有编辑器/脚本/网络请求在此串行化 | `35-dfhack` `Core.cpp:1663-1664`、`Core.h:412`；`32-worldbox-mcp` `MainThreadDispatcher` | 1 周；风险：在核心循环里留可控入口 |
| N5 | 内存映射内容缓存与启动加速 | 内容/生成产物编译为二进制缓存按内容哈希/mtime 失效；原型库按名构建 `FrozenDictionary`/索引；`cargo` 侧 `criterion`/`divan` 微基准入 CI | `18-cataclysm-dda` flexbuffer cache；`14-space-station-14` `FrozenDictionary` | 3–5 人日；风险：缓存与源不一致需版本号 |
| N6 | 开源/第三方性能工具接入 | `tracing-chrome`、flamegraph、dhat、Superluminal、`proptest`/`insta` 回归；跨平台 nightly 逻辑一致报告（非逐字节） | `ext-research-sim-foundations.md:53`；`13-性能工程与基准.md:320-370` | 1–2 人日；风险：CI 时长 |

## 证据锚点汇总

> 下列锚点均经回查：标“repos”者为本次直接回读 `repos/<id>/` 对应文件确认存在与符号；标“深挖/报告”者为在对应 `REPORT.md`/`DEEP_DIVE` 中逐段读到并核对原文。行号基于 2026-12-17 快照，符号名为锚。

| # | 锚点 `project_id:path:line` | 符号 / 内容 | 核验 |
|---|---|---|---|
| 1 | `20-powder-toy:src/SimulationConfig.h:11` | `constexpr int CELL = 4;`（`CELLS=153×96`，`RES=612×384`） | repos |
| 2 | `20-powder-toy:src/simulation/Simulation.h:38` | `class Parts`（`std::array<Particle,NPART>`、`active`、`pfree`） | repos |
| 3 | `20-powder-toy:src/simulation/Simulation.cpp:1995` | `int Parts::Alloc()`（`life` 复用为 next） | repos |
| 4 | `20-powder-toy:src/simulation/Simulation.cpp:1785` | `void Parts::Free(int i)` | repos |
| 5 | `20-powder-toy:src/simulation/Simulation.cpp:3423` | `void Parts::Flatten()` | repos |
| 6 | `20-powder-toy:src/simulation/Simulation.cpp:3347` | `RecalcFreeParticles(bool)`（三图 `memset` + 重数） | repos |
| 7 | `20-powder-toy:src/simulation/Simulation.cpp:2292` | `UpdateParticles(int start, int end)` | repos |
| 8 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83` | `launchTimestepKernels(...)` | repos |
| 9 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:198` | `calcTimestep(...)`（图缓存→缺失捕获→启动→同步） | repos |
| 10 | `24-alien:source/Engine/Impl/SimulationKernelsService.cuh:14` | `struct CudaGraphConfig` | repos |
| 11 | `24-alien:source/Engine/Impl/Kernels/Entities.cuh:664` | `struct alignas(32) Object` | repos |
| 12 | `24-alien:source/Engine/Impl/Kernels/Entities.cuh:874` | `static_assert(sizeof(LightObject) == 40, ...)` | repos |
| 13 | `24-alien:source/Engine/Impl/GarbageCollectorKernelsService.cu:28` | `cudaDeviceSynchronize();`（每 tick GC 同步） | repos |
| 14 | `24-alien:source/Engine/Impl/Kernels/SimulationData.cu:28` | `primaryNumberGen.init(1 << 25)`（~134 MB 注释） | repos |
| 15 | `24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:63` | `for (int level = 0; level < 10; ++level)`（链长上限） | repos |
| 16 | `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104` | `createEntityId()` 原子分配 | repos |
| 17 | `14-space-station-14:Content.Shared/CCVar/CCVars.Atmos.cs:122` | `AtmosMaxProcessTime = 3f` | repos |
| 18 | `14-space-station-14:Content.Shared/CCVar/CCVars.Atmos.cs:128` | `AtmosTickRate = 15f` | repos |
| 19 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:82` | `if (_simulationStopwatch.Elapsed.TotalMilliseconds >= AtmosMaxProcessTime) return false;`（游标续跑） | repos |
| 20 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:121` | `Archive` 热点 TODO（`new GasMixture` 1/5 耗时） | repos |
| 21 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436` | `Dirty(EntityUid, IComponent, ...)` | repos |
| 22 | `14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71` | `PathTime = TimeSpan.FromMilliseconds(3)` | repos |
| 23 | `12-mindustry:core/src/mindustry/ai/Pathfinder.java:26` | `maxUpdate = Time.millisToNanos(8)`、`updateFPS = 60`（8 ms/60 Hz；源码实读） | repos |
| 24 | `12-mindustry:core/src/mindustry/ai/Pathfinder.java:288` | `thread = new Thread(this, "Pathfinder")`（`MIN_PRIORITY`） | repos |
| 25 | `12-mindustry:core/src/mindustry/ai/Pathfinder.java:341` | `updateFrontier(data, maxUpdate)` | repos |
| 26 | `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126` | TODO “main thread accessed / pathfinding thread written” `fields` | repos |
| 27 | `12-mindustry:core/src/mindustry/entities/EntityGroup.java:102` | `fixedUpdate(int targetFps)`（全仓未调用） | repos |
| 28 | `12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:37` | `chunksize = 30` / `ChunkMesh` 缓存 | repos |
| 29 | `12-mindustry:core/src/mindustry/async/PhysicsProcess.java:118` | `Vars.mainExecutor.submit(world::update)`（四层物理） | repos |
| 30 | `17-project-alice:src/gamestate/system_state.cpp:4937` | `void state::single_game_tick()` | repos |
| 31 | `17-project-alice:src/gamestate/system_state.cpp:4957` | `concurrency::parallel_for(0, 7, ...)` 先算 buffer 后串行 apply | repos |
| 32 | `17-project-alice:src/gamestate/system_state.cpp:5592` | `state::get_save_checksum()`（blake2b） | repos |
| 33 | `17-project-alice:src/economy/demographics.cpp:2116` | `execute_staggered_blocks`（`16/ve::vector_size` 块、按日交错） | repos |
| 34 | `17-project-alice:src/economy/price.hpp:14` | `exp_minus_one`（截断泰勒）与 `change` 价格反馈 | repos |
| 35 | `18-cataclysm-dda:src/level_cache.h:110` | `struct level_cache : level_cache_default_zero_members` | repos |
| 36 | `18-cataclysm-dda:src/level_cache.h:135` | `sight_revision/geometry_revision/field_revision/lightmap_generation` | repos |
| 37 | `18-cataclysm-dda:src/lightmap.cpp:864` | 注释“unbuffered 92,160 → buffered 7,680” | repos |
| 38 | `18-cataclysm-dda:src/lightmap.cpp:1573` | `static float fastexp(float x)` | repos |
| 39 | `18-cataclysm-dda:src/active_item_cache.h:53` | `class active_item_cache`（`get_for_processing` 轮转） | repos |
| 40 | `18-cataclysm-dda:src/mapbuffer.cpp:252` | 注释：检查 quad 是否存在约占保存 70% 成本 | repos |
| 41 | `13-widelands:src/commands/cmd_queue.h:28` | `kCommandQueueBucketSize = 65536`（旧全局堆瓶颈注释） | repos |
| 42 | `13-widelands:src/logic/field.h:56` | `#pragma pack(push, 1)` / `class Field` | repos |
| 43 | `13-widelands:src/network/gamehost.cc:2123` | `packet.unsigned_8(NETCMD_SYNCREQUEST)` | repos |
| 44 | `13-widelands:src/economy/economy.cc:1370` | `void Economy::balance(uint32_t timerid)` | repos |
| 45 | `13-widelands:src/logic/map.cc:2037` | `Map::calc_cost_estimate`（整数化寻路代价） | repos |
| 46 | `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:255` | `== self.id...instance_id as usize % TRAFFIC_LOGIC_THROTTLING` | repos |
| 47 | `19-citybound:cb_time/src/actors/mod.rs:21` | `sleepers: CVec<(Instant, SleeperID)>` | repos |
| 48 | `19-citybound:cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:3` | `COMFORTABLE_BREAKING_DECELERATION = 0.4`（IDM 参数） | repos |
| 49 | `01-ashfolk:src/world/cell-set.ts:3` | `export class CellSet`（紧凑索引 + 成员位） | repos |
| 50 | `01-ashfolk:src/simulation/simulation.ts:45` | `MAXIMUM_REAL_SECONDS=0.25` / `MAXIMUM_TICKS_PER_ADVANCE=40` | repos |
| 51 | `01-ashfolk:src/simulation/nature/surface.ts:8` | `export const ROWS_PER_TICK = 32;` | repos |
| 52 | `01-ashfolk:src/simulation/world/world-state.ts:62` | `crop: Float32Array;`（typed-array SoA 世界字段） | repos |
| 53 | `05-stella-dei:src/simulation/planet.zig:25` | `VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4` | repos |
| 54 | `05-stella-dei:src/simulation/planet.zig:791` | `newTemp[neighbourIndex] += temperatureGain`（跨块写竞争） | repos |
| 55 | `05-stella-dei:src/simulation/planet.zig:1373` | `self.newWaterMass[target[i]] += transmitted[i]`（覆盖/竞争） | repos |
| 56 | `05-stella-dei:src/loop.zig:12` | `pub fn Job(comptime ResultType: type) type`（自研线程池） | repos |
| 57 | `02-gaia-maker:src/planet/heat_transfer.rs:101` | `std::mem::swap(&mut sim.atemp, &mut sim.atemp_new)` | repos |
| 58 | `02-gaia-maker:src/planet/sim.rs:11` | `pub struct Sim`（派生 SoA 工作区） | repos |
| 59 | `21-sandspiel:crate/src/lib.rs:31` | `pub struct Cell { species, ra, rb, clock }`（4 B） | repos |
| 60 | `21-sandspiel:js/fluid.js:802` | `gl.readPixels(...)`（PBO+fenceSync 801-814） | repos |
| 61 | `21-sandspiel:js/glsl/velocityOut.glsl:10` | `vp = max(vp, vec3(-250.))`（±250 编码） | repos |
| 62 | `22-sands-of-rust:shaders/compute.frag:72` | `int timedGridIndex(vec2 coord, float time_step)`（四相位） | repos |
| 63 | `22-sands-of-rust:shaders/compute.frag:21` | `MAX_RULES_TEXTURE_SIZE = 512.` | repos |
| 64 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97` | `const SIMULATED_TICK_SKIP: u64 = 10;` | repos |
| 65 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:156` | `.par_iter_mut()`（错峰批并行） | repos |
| 66 | `16-veloren:common/src/astar.rs:53` | `max_iters`/`max_cost` 说明；`poll` 分帧（报告：101,158） | repos |
| 67 | `23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11` | `SimpleBarrier barrier1 = new(2);` | repos |
| 68 | `23-thrive:src/microbe_stage/CompoundCloudPlane.cs:934` | `Vector256`/AVX2 分支（云扩散 SIMD） | repos |
| 69 | `06-rim-rs:crates/rimworld_sim/src/hash.rs:16` | `pub fn hash_offset(id: i32) -> i32` | repos |
| 70 | `06-rim-rs:crates/rimworld_sim/src/camera.rs:84` | `pub fn update_rate(&self, cell, map)`（镜头决定逻辑率，反例） | repos |
| 71 | `08-dwarfcorp:DwarfCorp/World/Voxels/VoxelData.cs:12` | `class VoxelData`；`:16 public byte[] Types`（5 B/体素） | repos |
| 72 | `03-worlds:Assets/Scripts/2D/GuiManagerScript.cs:24` | `MaxDeltaTimeIterations = 0.02f` | repos |
| 73 | `04-songs-of-foss:sote/game/entities/world.lua:143` | `world_sections = world.ticks_per_hour * 24 * 30`（经度错峰槽） | repos |
| 74 | `09-goblin-camp:Source/Util/Game.cpp:1220` | `Random::Generate(UPDATES_PER_SECOND * 5 - 1)`（抽样节流） | repos |
| 75 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:32` | `Math.random = Alea(seed);` | repos |
| 76 | `25-fantasy-map-generator:src/utils/flat-queue.ts:2` | `export class FlatQueue<T = number>` | repos |
| 77 | `26-worldengine:worldengine/simulations/erosion.py:21` | `RIVER_TH = 0.02` | repos |
| 78 | `26-worldengine:worldengine/simulations/hydrology.py:13` | `self._watermap(world, 20000)` | repos |
| 79 | `reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md:721-733` | 线程全景表 + 渲染线程每帧全量拷贝算术 | 深挖 |
| 80 | `reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md:574-640` | 每 tick 同步点表 + 分频 + 瓶颈观察 | 深挖 |
| 81 | `reports/18-cataclysm-dda/DEEP_DIVE_map_perf_data.md:608-684` | 18 条性能手法 + 源码自认瓶颈 + 该抄/不该抄 | 深挖 |
| 82 | `reports/05-stella-dei/DEEP_DIVE_climate_grid_simd.md:75-95` | 网格内存口径 224 B/点、8.5 MB/帧 | 深挖 |
| 83 | `reports/17-project-alice/DEEP_DIVE_pop_economy_threads.md:674-706` | 数据竞争/隐式契约清单 + 性能热点 | 深挖 |
| 84 | `synthesis/blueprint/ext-research-sim-foundations.md:142-157` | 任务划分模式表 + 确定性并行三条硬规则 | 研究 |
| 85 | `synthesis/blueprint/ext-research-rendering-animation.md:171-190` | 渲染数字与上限速查表（80 B vs 48 B 实例等） | 研究 |
| 86 | `synthesis/blueprint/research-sim-ai-pathfinding-perf.md:664-731` | 性能工程预算表/并行划分/零分配/基准回归 | 研究 |
| 87 | `从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:32-58` | 四档预算表 + 阶段预算分解 | 草案 |
| 88 | `reports/27-neighborly/SUMMARY.md:14` | 月步进/无位置换取低保真高速、内存线性增长 | 报告 |

## 覆盖缺口与置信度

- **实测来源与缺口**：`synthesis/blueprint/prototype-results.md`（§sim-core，2026-12-17）已产出；`synthesis/blueprint/evidence-ledger.md` v1.1 登记 EV-P01…P16（CA 1024² 1.79 ms/tick、2048² 7.74 ms/tick、脏块跳过 0.408/0.982 ms、静止 2.1/8.1 µs、并行 2/4/8T 加速 1.60×/2.77×/4.65×（1024²）、1.60×/3.02×/5.25×（2048²）、空间哈希 1.03–1.11 µs/查询与 46.6 ns/op、A* 短 8.6 µs/长 381 µs、流场 1.96 ms、调度 100 万条 0.103 ms、存档编/解 1.22/1.38 ms）；`synthesis/blueprint/PERF_BUDGET.md` 为性能数字唯一来源，`CONTRACTS-R0.md` v0.2 C-04 为阶段/档位预算唯一权威。**差距在迁移**：EV-P01…P16 来自简化 CA（3 B/格双缓冲）与 256² A*，未绑定 fixture/test（DR-06），正文引用一律标 `[原型未迁移]`，不得写入验收阈值；`wb_headless bench` 与 `C-04/GATE-09` 尚未存在（GAP-P18），生产 16 B 热层/真实 AI 成本 `[待实测 GAP-P09/P15]`。本专题对“被调研项目”的所有量级仍为源码常量、报告算术或作者自述。
- **无实测性能数据的项目**：`20-powder-toy`（无公开 benchmark）、`24-alien`（仅文档自述 500 步/秒与 39K–259K 对象）、`22-sands-of-rust`（仅作者自述 2K/4K）、`21-sandspiel`（`benchmark.js` 只测不存）、`12-mindustry`（常量来自源码字面值）、`13-widelands`（未运行）、`17-project-alice`（`profiling_tests.cpp` 基准被注释）、`18-cataclysm-dda`（未跑 profiler）、`19-citybound`（无 benchmark）、`01-ashfolk`（无 benchmark）、`25-fantasy-map-generator`（数字来自文档自述）、`26-worldengine`（无实测）、`05-stella-dei`/`02-gaia-maker`（未运行，内存/耗时为推导）、`06-rim-rs`/`23-thrive`/`08-dwarfcorp`/`03-worlds`/`04-songs-of-foss`/`09-goblin-camp`/`10-project-porcupine`（均无实测）。因此本专题“量级对比”的置信度为**中**，机制/做法层面的置信度为**高**。
- **版本漂移与纠偏**：① `12-mindustry` 的 `Pathfinder` 源码实读为 `maxUpdate = 8 ms`、`updateFPS = 60`（`Pathfinder.java:26-28`，即 **8 ms/60 Hz**）；本专题统一按 8 ms/60 Hz 书写（旧报告 12 ms/30 FPS 口径已按 D-06 纠偏，不再引用）。② `14-space-station-14` 的 `AtmosphereSystem.Processing.cs` 行号与版本有关，以符号 `AtmosMaxProcessTime` 检索为准。③ `20-powder-toy` 的 12 ms 不在源码；其真值是 `maxUpdate` 不存在（粒子单线程）。④ `24-alien` README“15 cell types”与枚举 14 不一致（与本专题无关但引用时注意）。
- **仅来自 SUMMARY/推断的条目**：`27-neighborly` 的月步进与内存增长、`w02-stella-dei-itch`/`w01-gleba-itch` 的旁证、`09-goblin-camp` 的“25 Hz”细节、`10-project-porcupine` 的每帧 `CopyTo`（来自 REPORT §8.1 归读，未逐行读 `TimeManager.cs`）、`03-worlds` 的“1000 年/秒”未实测（回应 Q1 仍为未验证）。`12-mindustry` `EntityGroup.fixedUpdate` 定义但全仓未调用已由 DEEP_DIVE 复核（Q7 部分核验）。
- **未覆盖**：`24-alien` 的 81 个 shader 与 CUDA 图形管线细节未读；`14-space-station-14` 客户端渲染/UI 未深读；`08-dwarfcorp` 后台 GPU 线程竞争是否真触发未运行（Q20 已代码级确认调用链，未复现）；`21-sandspiel` 的 RG16F 错配与压力阈值冲突（Q13）为静态推断；`22-sands-of-rust` 的 `f32 timeStep mod 4` 失真（Q12）为推断；`17-project-alice` 并行 scratch 契约是否已被触发为推断；`25-fantasy-map-generator` 的 Vitest/Playwright 是否全绿与战斗性能数字（Q30）未运行验证。
- **已同步/后续跟踪**：① “后台切片”措辞冲突（C-06）按本专题冲突 5 裁决为“同线程跨帧状态机 + 工作量预算”；② `prototype-results.md`（18:25）、`PERF_BUDGET.md`（18:30）与 `evidence-ledger.md` v1.1（18:29）已落盘，本专题原有过时陈述已更新为回链 EV-P01…P16 与 GAP-P09/P15/P18，并保留 `[原型未迁移]` 声明；③ `CONTRACTS-R0.md` v0.2 终稿（19:11；`R0-DEC-09`/`R0-OPEN-09`/`R0-DEC-11`）已裁定 1024² 常规 2.32 ms/峰值 4.00 ms；Planning 峰值 0.80 = 4u 0.30 + 4p 0.50、常规 0.50 = 0.20 + 0.30；`PathQueue` 1.0 ms/tick 为峰值上限/硬守卫（常规 0.20–0.40 ms 摊销）；环境峰值 1.10 = 2a 0.60 + 2b 0.50（常规 0.55 = 0.30 + 0.25）；时间轮 4096 桶＋溢出表；本专题已按终稿回改（R1 13 章曾按 19:07 版写 planning 1.00=0.30+0.70，须按 `R0-OPEN-09` 回改）；④ 12-mindustry 流场统一写 8 ms/60 Hz（源码实读）。

## 详实附录索引

- **专题正文小节索引**：`## 共识与最佳实践`（C1–C15）→ `## 分歧、冲突与裁决建议`（冲突 1–8，回应 G16/G14/G05/G15/G01/G04/G13 与 Q2/Q12/Q13/Q20/Q30）→ `## 算法与数据结构速查`（P1 数据布局/句柄；P2 活跃块+分频；P3 确定性并行两阶段；P4 跨帧预算状态机；P5 GPU 边界与带宽；P6 渲染/光照批处理；P7 时间轮；P8 预算表与量级表）→ `## 选型决策树 / 决策矩阵`（场景推荐 + 维度矩阵）→ `## 避坑清单`（22 条）→ `## 对自研 WorldBox-like 的行动项`（Must M1–M8 / Should S1–S8 / Nice N1–N6）→ `## 证据锚点汇总`（88 条）→ `## 覆盖缺口与置信度`。
- **被引用/回查的 READING_LOG 与 EXTRA_INDEX**：`reports/20-powder-toy/READING_LOG.md`、`reports/24-alien/READING_LOG.md`、`reports/21-sandspiel/READING_LOG.md`（40 文件台账）、`reports/14-space-station-14/READING_LOG.md`、`reports/12-mindustry/READING_LOG.md`（84 条）、`reports/17-project-alice/READING_LOG.md`、`reports/18-cataclysm-dda/READING_LOG.md`、`reports/13-widelands/READING_LOG.md`（66 行）、`reports/19-citybound/READING_LOG.md`、`reports/01-ashfolk/READING_LOG.md`、`reports/25-fantasy-map-generator/READING_LOG.md`、`reports/26-worldengine/READING_LOG.md`、`reports/05-stella-dei/READING_LOG.md`、`reports/02-gaia-maker/READING_LOG.md`、`reports/16-veloren/READING_LOG.md`、`reports/23-thrive/READING_LOG.md`；各项目 `EXTRA_INDEX.md`（尤其 `20-powder-toy`、`24-alien`、`21-sandspiel`、`14-space-station-14`、`17-project-alice`、`18-cataclysm-dda`、`05-stella-dei`、`02-gaia-maker`）。
- **被引用的 ESSENCE / APPENDIX / DEEP_DIVE**：`reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md`（§1、§5 线程模型与渲染线程）、`reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md`（§1 数据布局、§4 调度与性能、§6.4 显存粗算）、`reports/21-sandspiel/DEEP_DIVE_FLUID.md`（13 pass、PBO 回读）、`reports/21-sandspiel/DEEP_DIVE_PLATFORM.md`、`reports/21-sandspiel/DEEP_DIVE_ELEMENTS.md`、`reports/14-space-station-14/DEEP_DIVE_content_subsystems.md`（大气/电力/预测）、`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md`（同步/实体组/渲染缓存）、`reports/17-project-alice/DEEP_DIVE_pop_economy_threads.md`（§1 容器、§4 并行与隐患）、`reports/18-cataclysm-dda/DEEP_DIVE_map_perf_data.md`（§3 缓存、§8 性能手法）、`reports/13-widelands/DEEP_DIVE_economy_lua_network.md`、`reports/19-citybound/DEEP_DIVE_traffic_planning_actor.md`（§1.7 错峰规模、§7.2 常量）、`reports/05-stella-dei/DEEP_DIVE_climate_grid_simd.md`（§1.5 内存、part2 §3–§4 SIMD/Job）、`reports/02-gaia-maker/DEEP_DIVE_climate_civ_engine.md`（§1.3–1.4 并行边界/脏标记）、`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md`、各项目 `ESSENCE.md`/`APPENDIX.md` 的性能条目。
- **蓝图与草案依据**：`synthesis/blueprint/ext-research-sim-foundations.md`（§0.2 版本基线、§1.2 选型总表、§2 ECS、§3 并行、§4 寻路、§5 空间索引、§7 序列化）、`synthesis/blueprint/ext-research-rendering-animation.md`（§3 渲染与批处理、§3.5 性能表）、`synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（§0 裁决表、§1.3 tick、§2 实体生命周期、§5 性能工程与基准）、`synthesis/blueprint/00-baseline-review.md`（C-01/C-02/C-06/C-16/GAP-13）、`从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md`（四档预算/阶段分解/口径/渲染预算/回归规则）。

