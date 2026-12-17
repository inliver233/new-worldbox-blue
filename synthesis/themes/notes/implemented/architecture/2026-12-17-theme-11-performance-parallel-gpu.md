# Agent Note: 专题 11 推荐技术路线：单线程确定性内核 + 只读阶段固定分区并行 + 活跃集/帧预算 + GPU 仅作视觉层

Status: implemented

## Problem

《新世界盒》已锁定 1024² 瓦片、10 逻辑刻/秒、单步 P95 ≤ 4 ms、稳态内存 ≤ 512 MiB、模拟内核单线程确定性（`02-技术栈与架构.md`、`13-性能工程与基准.md:32-42`）。但 26 份项目报告的性能章节（`reports/*/REPORT.md` §8）与 12 份二次深挖显示：若不预先裁决“数据怎么摆、哪些该增量、并行放哪、GPU 放哪、预算按墙钟还是按工作量”，1024² 默认档必超 4 ms，2048²/压力档不可玩，且回放/联机会被半吊子并行破坏。核心矛盾是：**吞吐需求（分频、并行、GPU）与确定性/可存档需求（固定步长、全序裁决、状态哈希）互相拉扯**，同时预扫描 G14/G16 与多项 Q 疑点（Q2 的 `05-stella-dei` 竞争、Q12/Q13 的 GPU 漂移、Q20 的后台 GPU 资源）已由本专题核验并裁决；`synthesis/blueprint/prototype-results.md` 与 `evidence-ledger.md` v1.1（EV-P01…P16）已落盘提供自研实测，但属开发机原型（`[原型未迁移]`），跨项目量级多为自述/估算，阶段预算切分必须按 `CONTRACTS-R0.md` v0.2 终稿（19:11；`R0-DEC-09`/`R0-OPEN-09`）固化：1024² 常规 2.32 ms/峰值 4.00 ms；规划峰值 0.80 ms = 效用 0.30 + 路径 0.50（常规 0.50 = 0.20 + 0.30）；`PathQueue` 1.0 ms/tick 为峰值上限/硬守卫（常规 0.20–0.40 ms 摊销）；2b `grid_physics` 0.50 ms 计入环境峰值 1.10 ms（2a 0.60 + 2b 0.50）；时间轮 4096 桶（`R0-DEC-11`）；避免沿用 19:07 版的旧 `1.00/0.70` 或旧 `0.80/≤0.50` 冲突口径。

## Decision

**首版至压力档统一采用：模拟线程单线程 + 固定 8 阶段；场层分块 SoA（32×32 chunk、16 B/格）+ 实体层分域列式表（`idx+gen` 世代句柄 + 稳定 u64 ID + 稀有旁表）；活跃集 + 分频注册表 + 哈希错峰 + 远区积分；同线程跨帧预算状态机（工作量预算优先）；只有阶段 2/3/4 按固定分区 rayon 并行并按序合并；渲染读只读快照/差量并分块合批，GPU 资源只在主线程上传；GPU 仅用于视觉层/独立演示模式，不做权威状态。** 要点如下：

1. **数据布局与内存**：场层按 32×32 chunk 分块 SoA，基础 16 B/格冻结；新增元素/气候等用稀疏覆盖层或替换旧字段（`01-ashfolk` typed-array SoA + `CellSet`，`01-ashfolk:src/world/cell-set.ts:3`；`17-project-alice` schema SoA，`17-project-alice:src/gamestate/system_state.cpp:4937`；`18-cataclysm-dda` `level_cache`，`18-cataclysm-dda:src/level_cache.h:110`）。实体层不用通用 ECS 当数据库：`14-space-station-14` 的查询仍是组件字典枚举且有 2,233 个 `[Dependency]` 系统字段（`ext-research-sim-foundations.md:107`），`16-veloren` 明确否决“未加载 NPC 常驻 ECS”。世代句柄防 ABA，`compactable` 对象跨 tick 引用改存自然键或稳定 u64 ID（`reports/17-project-alice/DEEP_DIVE_pop_economy_threads.md:49-53`）。
2. **零分配与对象池**：热路径固定池 + 空闲链表/活前缀 + 延迟回收（`20-powder-toy:src/simulation/Simulation.cpp:1785`、`:1995`、`:3423`；`12-mindustry` `Groups.freeQueue` + `Pools.free`）；`Scratch` 随 `World` 持有，debug 计数分配器断言 `alloc_per_step.p95 == 0` 作为 CI 回归门（`13-性能工程与基准.md:237-260`、`:12`）；模拟内禁 `String`/`format!`，名称与事件用 `SymbolId` / `EventId+参数枚举`（`research-sim-ai-pathfinding-perf.md:683-684`）。
3. **增量与调度**：四件套——① 活跃集/脏位图/revision（`01-ashfolk:src/world/cell-set.ts:3`、`18-cataclysm-dda:src/level_cache.h:135`、`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436`）；② 分频注册表 + 错峰相位（周期/相位是 `(SystemId, tick, id)` 纯函数；`06-rim-rs:crates/rimworld_sim/src/hash.rs:16`、`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`）；③ chunk 两态 `Precise / Integrated{last_tick}` 每 8 tick 错相积分、激活时先补结离散事件（`13-性能工程与基准.md:134-183`）；④ 同线程跨帧预算状态机（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:82`、`16-veloren:common/src/astar.rs:53`、`12-mindustry:core/src/mindustry/ai/Pathfinder.java:341`）。**凡影响裁决/回放的预算必须是固定工作量（节点数/条数/瓦片数）；墙钟预算（SS14 3 ms、Mindustry 8 ms、草案每帧 8 ms）只作遥测/展示层守卫**（`ext-research-sim-foundations.md:149-155`）。
4. **确定性并行**：模拟线程独占 `World`；阶段 2 环境按 chunk 读旧场写新场后 `swap`（`02-gaia-maker:src/planet/heat_transfer.rs:101`）；阶段 3 感知/阶段 4 规划按 `entity_id % 16` 固定分区写各自 `Observation/Intent` 缓冲，合并先分区升序再 `OrderKey` 全序；阶段 5–8 串行。三条硬规则：不按工作线程分配写目标、合并顺序固定、并行不读本步会被写的数据；禁止浮点归约并行、禁止并行闭包内建 RNG（`ext-research-sim-foundations.md:142-157`）。`05-stella-dei:src/simulation/planet.zig:791,1373` 与 `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126` 是实锤反例。结构修改一律延迟命令缓冲/删除队列，不在遍历中增删（`23-thrive` 纪律）。
5. **随机**：默认无状态 `hash(world_seed, SystemId, entity_or_cell_id, tick, salt)`（SplitMix64，`rustc-hash` 固定种子；不用 `ahash`/`std::hash` 默认态）；只给全局事件流留一条入档 `RngStream`。禁止 `Math.random()`/`thread_rng`/全局 `rand()`（`21-sandspiel`、`07-keeperrl`、`24-alien` 反面；`03-worlds`/`17-project-alice` 正例）。
6. **渲染与 GPU**：模拟只发布只读快照/脏 ID 差量（三缓冲/`arc-swap`，参考 `ext-research-sim-foundations.md:156-157`）；渲染按可见 chunk 合并 mesh（32×32/30×30）、紧凑实例 ≤48 B、图集、y 行带排序、1/4 分辨率光照（`ext-research-rendering-animation.md:171-190`、`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:37`）；工作线程只产 CPU 顶点/实例数组，GPU 创建/上传只在主线程（反例 `08-dwarfcorp` `ChunkManager.cs:178`）。GPU 计算只做视觉层或独立演示模式：权威状态在 CPU 且可存档可重建，GPU 表示可从 CPU 状态重建；任何 GPU 路径必须过“关掉 GPU 仍可正确存档/回放”的测试（`22-sands-of-rust:shaders/compute.frag:72`、`21-sandspiel:js/fluid.js:802`、`24-alien:source/Engine/Impl/SimulationKernelsService.cu:83`）。
7. **可观测与验收**：落地 `wb_headless bench` 四口径（步耗时/帧率/实测倍率/吞吐）+ 四档预算（512²/1024²/2048²/压力）+ 内容档 C0/C1/C2；每档三次取 P95 中位并记 host；CI 相对基线 P95 退化 >10% 或 `alloc_per_step.p95` 0→非 0 即失败；阶段 span 用 `tracing` 编译期剔除（`13-性能工程与基准.md:71-108,277-318`、`research-sim-ai-pathfinding-perf.md:664-731`）。预算切分以 `CONTRACTS-R0.md` v0.2 终稿（19:11；`R0-DEC-09`/`R0-OPEN-09`）为唯一权威：1024² 常规 2.32 ms/峰值 4.00 ms；〔R0:C-04/STG-4〕规划峰值 0.80 ms = 4u 0.30 + 4p 0.50〔STG-4U/STG-4P〕、常规 0.50 = 0.20 + 0.30；`PathQueue` 1.0 ms/tick 为峰值上限/硬守卫（常规 0.20–0.40 ms 摊销；`GATE-08` `path_ms_p95 ≤ 1.0 ms`）；〔R0:C-04/STG-2〕环境峰值 1.10 ms = 2a 0.60 + 2b `grid_physics` 0.50（常规 0.55 = 0.30 + 0.25）〔STG-2A/STG-2B〕；时间轮 4096 桶＋溢出表〔R0:C-02/WHEEL-01、R0-DEC-11〕；`prototype-results.md` 实测（EV-P01…P16）只作量级依据，未迁移生产内核 `[原型未迁移]`，不得写成验收阈值。

**适用边界**：512²–2048²、10–30 种元素、2,000–20,000 具名个体、单机与“单权威主机”多人；不适用于“百万粒子/软体”的 GPU 独立演示（另立 crate/存档/确定性豁免）与“瓦片级气密大气”（基地/地下城子玩法另起模型）。**触发重访**：`wb_headless bench` 显示默认档可并行阶段占 >50% 且单步 >4 ms；或内容档 C2 下规则求值/路径预算超限；或需要多人预测回滚/第三方运行时挂接系统（再评估在场 ECS）；或做 GPU 视觉层（先做 2 周原型与对拍）。

## Alternatives considered

**备选 1：全量多线程模拟 + 无锁/分区并行（以 `02-gaia-maker`、`05-stella-dei`、`12-mindustry` 为最强论据）。**
最强论据：`02-gaia-maker` 用 rayon 双缓冲把热/水汽/肥力/生物量跑到无锁可并行（`02-gaia-maker:src/planet/heat_transfer.rs:101`）；`12-mindustry` `AsyncCore` 2 线程跑四层物理、后台线程跑流场；`05-stella-dei` 自研线程池按点分块最多 32 块；`23-thrive` 时间槽 + 实体级并行。吞吐上限最高，能直接吃满多核。否定理由：① `05-stella-dei` 的 `newTemp[neighbourIndex] += temperatureGain`、`newWaterMass[target[i]] += transmitted[i]` 与 `12-mindustry` `fields` 主线程读/寻路线程写说明共享可变数据的并行会引入写-写竞争或非确定性；② 蓝图锁定确定性三件套与状态哈希，线程数/调度一变即失配（`ext-research-sim-foundations.md:151-155`）；③ 2048² 默认档可并行阶段只占阶段 2–4，阶段 5–8（裁决/提交/周期/事件）串行且随实体数增长，Amdahl 收益有限；④ 多线程本身不解决“全量扫描”根因。故只保留“只读→私有缓冲→按序合并”的两阶段并行。

**备选 2：通用 ECS（bevy_ecs 0.20.1 / hecs 0.11.4）+ Archetype 并行 + 组件即数据（以 `14-space-station-14`、`23-thrive`、`16-veloren` 为最强论据）。**
最强论据：`14-space-station-14` 用 ECS + 定向事件 + 原型分发表撑起 1,100+ 内容系统与 11,537 个实体原型，组件组合爆炸时查询自动过滤；`23-thrive` 用 Arch 生成 `SimpleBarrier(2)` 时间槽与实体级并行；`16-veloren` 在场实体用 specs；`hecs` 支持 `spawn_at` 读档恢复精确句柄。否定理由：① `14` 自身查询仍是组件字典枚举、作者注“将来用 Arch”、`PowerNetSystem` 留全量查询 TODO，ECS 不自动带来性能；② ECS 迭代顺序依赖 archetype 创建/删除历史，不按稳定 ID 排序，跨版本/线程数不稳定；`bevy_ecs` 的 `MultiThreadedExecutor` 文档明示可产生单线程不可能的序（`ext-research-sim-foundations.md:84`）；③ 组件列没有统一序列化/版本迁移路径（`16-veloren` 被否方案），我们的存档需要按段/列冷热分页；④ 内核依赖 `bevy_ecs` 会被 Bevy 每 3–4 个月破坏性升级绑定（0.18→0.20.1）。故视图层用 Bevy ECS，内核用自研分域列式表；仅在“在场实体子域”出现组件爆炸/Mod 运行时增删/预测回滚时再做 2 周 hecs 对照原型。

**备选 3：全 GPU 计算（以 `24-alien`、`22-sands-of-rust`、`21-sandspiel` 的 CPU↔GPU 耦合为最强论据）。**
最强论据：`24-alien` 全 GPU SPH + 神经演化把规模推到数十万对象，CUDA Graph 把 58 次启动并成 1 次，CUDA–Vulkan 外部内存零拷贝；`22-sands-of-rust` 四相位 BCA 每格独立无写冲突；`21-sandspiel` GPU 流体 25 次 Jacobi 同帧完成压力求解。否定理由：① `24-alien` 随机来自主机 `rand()` 不可复现，每 tick ≥3 次主机同步，GC 因每步 D2H 被排除在图外，132 MiB 固定随机表令多世界/低内存档不可行；② `22-sands-of-rust` 无 `readPixels`/无存档、规则上限约 255、浮点相等匹配跨 GPU 不保证；③ `21-sandspiel` 回读有 1 帧延迟与纹理格式错配隐患；④ 主世界的国家/生态/实体/存档/联机必须权威在 CPU。故 GPU 只做视觉层或独立演示模式，并共享规则/相位定义 + CPU 参考实现对拍，防 `22` 的 CPU 两相位 vs GPU 四相位漂移。

**备选 4：把“后台切片”放工作线程（以 `12-mindustry` 低优先级线程、`16-veloren` 慢作业池为最强论据）。**
最强论据：独立线程 + 返回只读完成副本可以不吃主线程帧预算，`16-veloren` 用慢作业池跑区块生成/法线重算并支持取消，`12-mindustry` 后台线程把流场预算摊到帧外。否定理由：凡是结果决定“下一 tick 行为”的后台进度，若按墙钟推进会使不同机器在同一 tick 得到不同流场/路径状态 → 回放/联机分叉（蓝图 C-06）；且跨线程共享请求队列/共享 Map 已被 `12-mindustry` 的 `fields` TODO 与 `17-project-alice` SPSC 队列并行投递实证为高风险。因此：影响裁决的“切片”一律在模拟线程内做跨帧状态机；慢作业池只接不参与裁决的区块生成、侵蚀、法线重算、缩略图等，结果经 channel 回主线程。

## Consequences

**收益**
- 与《新世界盒》已锁定方向完全对齐：主线模拟不依赖引擎、单线程确定性、固定 10 tick/s、倍速 = 每帧多跑 tick；并行只出现在可证明无共享写的阶段 2–4；GPU 仅为视觉，不影响存档/回放/联机与低端机可用性。
- 预算可执行：默认档按 `CONTRACTS-R0.md` v0.2 终稿〔R0:C-04/STG-1…STG-SUM；R0-DEC-09〕给“常规/峰值”两列（1024² 合计 2.32/4.00 ms）：命令 0.02/0.05；2a 0.30/0.60 + 2b `grid_physics` 0.25/0.50 = 环境 0.55/1.10；感知 0.40/0.70；规划 0.50/0.80（4u 0.20/0.30 + 4p 0.30/0.50；`PathQueue` 1.0 ms/tick 为峰值上限/硬守卫、常规 0.20–0.40 ms 摊销）；裁决 0.15/0.25；移动 0.25/0.40；周期 0.20/0.30；事件 0.10/0.15；发布子步 0.15/0.25；并以 `alloc_per_step.p95==0`、活跃块数、路径 `Unknown` 率等过程指标做回归门，避免“FPS 高但倍率不达标”的前作教训；实测量级由 `prototype-results.md`/`evidence-ledger.md` v1.1（EV-P01…P16）支撑（CA 1024² 1.79 ms、2048² 7.74 ms、脏块跳过 0.408/0.982 ms、8T 并行 0.404/1.38 ms、调度 100 万条 0.103 ms）。
- 内存可控：16 B/格 × 1024²=16 MiB、2048²=64 MiB；稀疏元素层全活跃 4 MiB/16 MiB；实体列式 + 冷热分页 + 位压缩落在 512 MiB/1 GiB/2 GiB 档内；uniform/稀疏 chunk 与 Sparse 旁表避免“给每只鹿背 MythState”。
- 性能问题可定位：阶段 span + bench JSON + egui 面板 + 计数分配器把“为什么慢”落到阶段/分配/活跃块/路径请求统计，而不是靠猜。
- 为 Phase 2 留好扩展点：同线程预算状态机可接流场、寻路、大范围事件；GPU 视觉层/落沙小游戏可独立演进；是否引入 ECS 有明确触发条件与 2 周对照原型路径。

**代价与已知上限**
- 吞吐上限受单线程 Amdahl 限制：默认档可并行阶段峰值合计约 2.60 ms（环境 1.10 + 感知 0.70 + 规划 0.80），常规约 1.45 ms（0.55 + 0.40 + 0.50）；若把 2048² 压到 8 ms 仍不够，只能靠活跃块/积分把远区压到 ≈0，而不是继续加线程。
- 10× 稳定、25× 是 1024² 默认档设计上限、100× 只能“尽力”；任何“全图事件”（全图着火/洪水/战争）都会破坏活跃块前提，需要额外解析式/稀疏表兜底，否则会突破单步预算（估算全图 1M 格×50 次运算 17–52 ms）。
- 工作量预算（固定节点数/条数）会让快机器有余量、慢机器拖慢系统节奏，需要按档位调参并写进 `data_hash`；看不到“按墙钟自适应”的便利。
- 无状态哈希随机 + 显式 `RngStream` 需要纪律：所有抽签必须注册 salt/用途，否则“多抽一次”仍会静默影响全局流；跨平台逐位一致还需查表/库钉版/禁 `target-cpu=native`，B 口径（全链路整数/定点）会增加换算 bug 风险。
- 零分配契约会让预分配内存随人口档上涨；`Scratch` 容量估算不足时仍会扩容，需监控 `alloc_per_step.max` 事件。
- GPU 仅视觉意味着“百万粒子”类卖点只能放独立演示模式；若未来要把软体/水面放进主世界，仍要回到 CPU 参考实现 + 可存档表示，不能直接搬 `24-alien` 的 GPU 常驻状态。
- 性能预算尚未完成“原型→生产内核”迁移：`prototype-results.md`/`evidence-ledger.md` v1.1 EV-P01…P16 为开发机原型实测（简化 3 B/格 CA、256² A*，未绑定 fixture/test），一律 `[原型未迁移]`；`wb_headless bench`、`C-04/GATE-09` 与生产 16 B 热层/真实 AI 成本仍待实测（GAP-P09/P15/P18）；`PERF_BUDGET §3.3` 的 planning 0.80（路径 ≤0.50 + 效用 ≤0.30）与 R0 v0.2 终稿一致，2b `grid_physics` 0.50 ms 已纳入环境峰值 1.10 ms 并通过重分配保持 1024² 峰值 4.00 ms（常规 2.32 ms）；`12-mindustry` 流场统一为 8 ms/60 Hz（`Pathfinder.java:26-28` 源码实读，旧报告 12 ms/30 FPS 已纠偏）。

**触发重访的信号**
- 默认档实测单步 >4 ms 且阶段 2–4 合计占比 >50%，或 `active_chunks` 中位 >96 → 评估增大活跃判定精度、`PARTS` 调优（12/16/32 基准对比），必要时评估在场实体子域 hecs 对照原型。
- C2 内容档（300 物种/10k 规则）下 `rules_evaluated_per_tick` 或 `ai_evals_per_tick` 线性爆炸 → 规则索引化/条件降级/规则表分片，并复核“数据不是系统”的边界。
- 需要多人预测回滚或第三方 Mod 运行时挂接系统 → 触发“在场实体子域 ECS”2 周对照原型。
- 出现“主世界必须用 GPU 算水面/软体”的需求 → 先做 WebGPU compute 独立模式与 CPU 参考实现，验证对拍/存档/确定性后再谈合入。
- `wb_headless bench` 首轮实测若与 `prototype-results.md` 量级差 >2×，或 `C-04/GATE-08`（`path_ms_p95 ≤ 1.0 ms`）/`GATE-09` 任一未达标 → 修订本 Note 的预算与阈值，并更新 `synthesis/blueprint/INBOX.md`。
