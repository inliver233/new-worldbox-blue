# Agent Note: 《新世界盒》总纲参考架构：六层边界、单一命令入口与只读帧契约

Status: implemented

## Problem

《新世界盒》要同时满足三条互相拉扯的硬约束：① **确定性**——同种子、同命令序列必得逐字节相同的世界，支持回放、读写档等价与 P2 联机（D-02、D-04）；② **性能**——1024² 默认档 10 tick/s、单步 P95 ≤ 4 ms，2048² 压力档不崩（D-10）；③ **内容与个体可解释性**——数百物种、万级规则、2000 具名个体“点开查一生”，同时内容不能散落在 `if kind == "wolf"` 里（`00-总纲要.md` 铁律 6/7）。

43 个被调研项目与 19 份草案给出了互相冲突的答案：`14-space-station-14` 用运行时 ECS + 定向事件撑起 316 个 Server 系统与 11,537 个原型；`23-thrive` 用纯模拟 ECS + 仅视觉投影；`19-citybound` 用纯 Actor；`02-gaia-maker`、`01-ashfolk`、`06-rim-rs` 的内核都不是 ECS；草案 02 的依赖图是一条把编译依赖与数据流混在一起的单链（`wb_app → wb_render → wb_save → wb_sim → …`）；基线审查登记了 27 条跨文档矛盾与 24 条缺口（`00-baseline-review.md` §0）。没有一个项目证明“单一范式通吃”，但所有可回放项目都收敛到同一组不变量：固定步长、显式随机、显式全序裁决、单写者、内核零引擎依赖（专题 12 执行摘要、专题 04 共识）。需要把这些不变量固化成一张可开工、可验收、可下钻的总图，否则各册与蓝图章节会各写一套。

## Decision

本工程采用“**确定性、零引擎依赖的 Rust 模拟内核 + 六层单向依赖架构 + 单一命令写入口 + 只读帧契约 + Bevy 0.20.1 纯视图 + RON 强类型内容 + P0–P3 路线 + 一条 `verify` 门禁**”的总纲参考架构；任何外围能力（脚本、Mod、联机、LLM、小模型）不得侵入内核的确定性与热路径。逐条落地事实如下。

### 六层与依赖边界

六层为：**数据定义层**（`wb_data`）→ **模拟内核与调度层**（`wb_core`/`wb_world`/`wb_path`/`wb_sim`，阶段表/分频/时间轮/预算/LOD 内嵌于 `wb_sim` 与 `wb_data` 配置）← **契约层**（`wb_api`，纯类型 + 校验，只增不改，`API_VERSION`）→ **表现与交互层**（`wb_render`/`wb_app`）、**持久化层**（`wb_save`）、**工具与 Mod 层**（`wb_headless`/`wb_script`/`wb_mod`/`wb_net`/`wb_narrative`，可选外围）。依赖方向用“分层表 + 契约 crate”表达，而不是单链：`wb_sim` 依赖 `wb_core/wb_data/wb_world/wb_path/wb_api`，禁止依赖 Bevy/winit/wgpu/`wb_save`/具体脚本 VM/`wb_net`/`std::fs`；`wb_save` 与 `wb_render` 都只依赖 `wb_api`（互不依赖、不依赖 `wb_sim`）；`wb_script` 只依赖 `wb_core + wb_api`；`wb_app` 经 `wb_api`/薄装配层取帧。CI 用 `cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu'` 断言为空（依据：`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`；专题 04 §7.2；D-03）。十个主 crate 为 `wb_core/wb_api/wb_world/wb_sim/wb_path/wb_data/wb_save/wb_render/wb_app/wb_script`；四个可选外围 crate 为 `wb_headless/wb_mod/wb_net/wb_narrative`；是否单列 `wb_engine` 待主进程裁决（见 `synthesis/volumes/01-overview-reference-architecture.md` §11）。

### 内核存储与调度

内核**不用 ECS 当数据库**，采用三层混合：场层 32×32 分块 SoA（16 B/格热层 `TerrainBase` + 稀疏暖层 `EcoDynamic` 64×64 + 元素覆盖层 `ElemChunk` 32×32，A-01/A-02/D-01）；实体层分域列式表 + `Table<T>` 世代槽位 + 稳定 u64 ID + 稀有组件旁表；视图层 Bevy ECS 仅映射可见/近景实体。核内固定 10 tick/s、400 tick = 1 年、`DAY_TICKS = 240`，倍速只多跑 tick（每帧追赶上上限 40 刻）不放大 dt；单次 `step()` 走 8 阶段：**命令（按 `seq` 串行）→ 环境（按 chunk 读旧写新 `swap`，可 rayon）→ 感知（按 `id % PARTS`，`PARTS=16`，可 rayon）→ 规划（同分区私有缓冲，只入队路径请求）→ 裁决（串行 `OrderKey` 全序）→ 提交（移动/保管/建造/战斗）→ 周期（分频注册表 `due()` 慢系统）→ 事件/发布（定向事件、事件账本、`StateHash`、`PublishedFrame`、`CommandBuffer` 应用）**。重系统走同模拟线程跨帧状态机 + 固定工作量预算，墙钟只做遥测与展示层守卫；模拟 LOD 四档 `Loaded/Settled/Periphery/Background` 由持久状态决定、入档、跨档保持稳定 ID 与守恒闸门（依据：`research-sim-ai-pathfinding-perf.md` §1.3；专题 05；专题 11 M3/M5；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`；D-02）。

### 契约与数据流

外部输入（玩家神力、UI、网络、脚本、LLM 提案、Mod 命令）只能作为带 `seq/issuer/tick` 的 `Command` 进入内核，经 `can_*` 校验成为白名单 `Intent` 并裁决；脚本/LLM 只读 `Observation`/`EventLog`，只产 `Intent`/提案，失败回退原生 AI。内核向外只发布不可变 `PublishedFrame{tick, epoch, snapshot, delta, events}`（三缓冲/`ArcSwap`）；`wb_render`/`wb_app` 只消费 `wb_api` 帧类型并做插值、相机、UI 与 `SnapshotSync`（可见/近景稳定 ID ↔ Bevy 实体）。`wb_sim::step(&mut World, &mut CommandSink)`、`World::world_hash()`（只覆盖权威字段白名单、浮点先量化）、`World::observation(entity, view, r)`、`ScriptHost::decide`、`PassGrid` trait 是首批冻结签名（依据：专题 04 §7.3–§7.5；D-03、D-09；`13-widelands:src/logic/game.cc:850`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:654`；`01-ashfolk:src/workers/simulation-worker-api.ts:20-25`）。

### 时钟、随机与存档

随机一律来自 `hash(world_seed, system_id, entity_id, tick, salt)`（SplitMix64 无状态流）或显式入档 `RngStream`；热路径禁止 `thread_rng`、时间种子与 `rand::SmallRng/StdRng`。确定性分级按 D-02：L1（同构建×同平台×同种子×同命令→逐字节一致）为首版硬门禁，L2（跨平台/跨构建，自研查表/`libm` 钉版数学）为增量，L3（全定点）仅锁步热点。存档用自有容器：版本头 + 段目录 + 分段 blake3 + zstd/lz4 + 迁移链 + 原子写 + 3 代备份；权威分区全量、派生重建；回放 = 初始快照 + 命令日志 + 周期 `StateHash`；LLM 原始响应作为外部输入入日志，叙事记录不进 `world_hash` 但进存档段（依据：专题 12；`17-project-alice:tests/determinism_tests.cpp:95-119`；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70`；DR-04）。

### 规模原型、路线与技术栈

定义三种规模原型（轻量 2D 瓦片 ≤512²/≤500 具名/C0；中型殖民地 1024²/2000 具名 + 2 万抽象/C1 为本作默认；行星宏观 2048²/20k + 200k/C2 + 离屏表 + 批处理 + 可选 Auto-Evo-lite），任何实现先声明所处档位，数字必须带“地图档 × 人口档 × 内容档”（§4）。MVP 路线 P0 原型闭环 → P1 最小可玩 → P2 规模与生态 → P3 历史叙事/Mod/联机/LLM，映射草案 M0–M14，设 M0 门、V0 垂直切片门（first-minute / first-accident / first-year）、M3 规模基线门、内容门、存档门、性能门、发布门与停止/回退规则（§5、§7.4）。技术栈锁定：Rust（`rust-toolchain.toml` 固定版本）+ Bevy `=0.20.1` 仅视图（若已按 0.18 动工则锁 `=0.18.1`）+ RON 内容 + 自研 SoA/RNG/寻路/存档内核；`rayon 1.12.0`、`ron 0.12.3`、`blake3 1.8.9`、`zstd`/`lz4_flex`、`smallvec`、`rustc-hash` 固定种子；**禁用** `bevy_ecs` 进内核、内核 `rand`、`bincode`（墓碑版）、`rapier2d`、`f32::sin/cos/exp/powf` 进裁决、`-C target-cpu=native` 发布构建（§6；`ext-research-sim-foundations.md` §1.2–§1.3；`ext-research-rendering-animation.md` §0）。

### 质量门与证据 discipline

所有数字带六档状态戳或 `[推断]`/`[待验证]`，原型实测标 `【原型实测·开发机】`；唯一数字来源为 `evidence-ledger.md`（EV/EV-P）与 `PERF_BUDGET.md`（v1.0，由 `prototype-results.md` 派生，统一性能数字与预算口径；引用写 `见 PERF_BUDGET.md §x / EV-Pxx` 并保留口径）；一条 `verify` 流水线（fmt → clippy → deps → unit → content → determinism → save → golden → notes → docs；夜跑 longrun/bench/migrate）输出证据包；测试金字塔 L0–L9；里程碑门禁二值化（§7；专题 20 P1–P3、里程碑门禁；DR-04、DR-06）。

**适用边界**：本决定针对“实体种类封闭、单机/弱联机优先、确定性/回放为硬要求、内容规模中等偏大、1–3 人小团队、2D 俯视像素”的产品。以下情况需按重访流程重新评估：① 需要 Mod 以“新组件 + 新系统”方式运行时任意挂接且不重编译内核；② 实体种类与字段随内容包动态爆炸（>50 种新实体类型且字段各异）；③ 产品转向 3D/实时物理或以组件组合查询为核心的玩法；④ 联机/多进程成为主线且 `wb_api` 命令/帧契约无法表达。命中任一，先做 1–2 周对照原型（如 `hecs 0.11.4` 在场子域）并记录，不直接推翻内核（专题 04 §7.6）。

## Alternatives considered

1. **运行时 ECS（`bevy_ecs`/`hecs`）直接当模拟数据库** — *最强论据*：组合表达力最强，新能力 = 新组件 + 新系统；`14-space-station-14` 以 316 个 Server 系统、11,537 个原型证明可撑多年内容规模，`23-thrive` 用纯模拟 ECS + 属性生成时间表在 60 FPS 基准上成立并复用出“仅视觉模拟”（`23-thrive:src/general/base_stage/WorldSimulation.cs:36`、`MicrobeVisualOnlySimulation.cs:12`）。*为何不选*：本作要求全序裁决与逐字节回放，而 `bevy_ecs` 的多线程执行器允许乱序、构件型迭代不按稳定 ID；ECS 组件列没有统一序列化/迁移路径（`16-veloren` 被否记录）；内核绑 `bevy_ecs` 会跟随 Bevy 约 3–4 个月一次的破坏性节奏；SS14 查询仍是组件字典枚举（`EntityManager.Components.cs:2698`），证明 ECS 不自动带来性能（专题 04 冲突 1/12；ext-research-sim-foundations §1.3）。
2. **Actor 模型（kay 式每对象邮箱）作内核骨架** — *最强论据*：`19-citybound` 用纯 Actor + 纯函数计划 diff + `KnownState` 增量支撑了规划—交通—家庭市场完整玩法，`Temporal/Sleeper` 极简，天然事务边界（`cb_time/src/actors/mod.rs:9`）。*为何不选*：同项目自证单线程、`static mut SYSTEM` 非线程安全、`global_broadcast` 无空间过滤、`add_car` 线性插入、`SwitchLane` O(n²)、`thread_rng`；它自己把车流塞回 `Lane.microtraffic.cars` 值数组（`cb_simulation/src/transport/microtraffic/mod.rs:248`）并否决“每车道一线程”。Actor 只留给未来联机/跨进程外围服务（专题 04 冲突 2/8）。
3. **OOP 对象图 + 数据工厂 + 固定 tick（CDDA / KeeperRL / DwarfCorp 式）** — *最强论据*：`18-cataclysm-dda` `generic_factory`（`src/generic_factory.h:139,245`）、`07-keeperrl` 时间桶/任务池/效用 AI、`08-dwarfcorp` Thought 列表，证明小团队用对象图也能撑多年内容。*为何不选*：共同债是全局单例（`09-goblin-camp` 7 个 `Inst()`、`Game.cpp` 3,004 行）、巨类与引擎类型泄漏（`10-project-porcupine` 模型层仍用 Unity 类型），并行、无头测试、多局并存与确定性存档都困难；可迁移的是“内容外置 + 固定 tick 边界 + 惰性”，不是对象图（专题 04 §1.3）。
4. **C#/Unity、C++、TS/WASM 或 Java 作为主栈** — *最强论据*：C#/Unity 开发效率与美术管线最强（`23-thrive` 证明纯模拟 ECS 可分离）；C++ 性能上限最高（`13-widelands`、`20-powder-toy`）；TS/WASM 迭代与分发最快（`01-ashfolk`）；Java 有 `12-mindustry` 的代码生成/沙箱样板。*为何不选*：C# 的 GC 与引擎耦合、运行时编译无 ABI；C++ 内存安全与构建负担；TS 仅“同一 V8 内”确定（`01-ashfolk:docs/plan.md:126-148`）、大世界每刻全扫不可行；Java 生态与浮点确定性不适合作为首版。见 `synthesis/volumes/01-overview-reference-architecture.md` §6.2 逐维矩阵。
5. **保留草案 02 的单链依赖图与 Bevy 0.18 版本** — *最强论据*：单链直观、0.18.1 已有配套生态（`bevy_egui 0.43.2` 等）。*为何不选*：单链暗示 `wb_render` 依赖 `wb_save`、`wb_save` 依赖 `wb_sim`，把编译依赖与数据流混淆（基线审查 C-06/C-07）；Bevy 0.18.0 发布于 2026-01-13，当前最新稳定为 0.20.1（2026-10-28，MSRV 1.97.1），新开工程没有理由落后两个 minor（`ext-research-rendering-animation.md` §0）。
6. **扩展路线并行维护 P0–P3 与 M0–M14 两套互不映射的阶段表** — *最强论据*：M 里程碑更细，P 阶段更粗。*为何不选*：两套编号会让分册、蓝图 16 章与排期各说各话；本册给出明确对照并交由主进程写入 16 章（§5.1、§11 第 7 项）。

## Consequences

- **收益**：① 内核可无头、可单测、可回放、可多局并存，`wb_headless` 与 `wb_app` 共用同一 `wb_sim` 入口；② 列式存储 + 固定 8 阶段 + `OrderKey` 让“只读并行 → 私有缓冲 → 串行提交”的确定性并行成为默认（原型实测 8 线程 4.65–5.25× 且与串行逐字节一致，`prototype-results.md` 表 2）；③ 单一命令写入口把玩家、脚本、网络、LLM、Mod 全部收编到同一裁决面，外围能力默认关闭、失败可回退；④ 三档规模原型 + 三维预算（地图×人口×内容）防止“512² 替 2048² 说话”与过早优化；⑤ P0–P3 与门禁让“先垂直切片、后扩内容、不换技术栈”成为机器可检纪律；⑥ crate 边界与 `wb_api` 版本号使 Bevy 升级、渲染替换与内核演进解耦。
- **代价与已知上限**：① 放弃 ECS 的即兴组合表达力，新增实体类型要改列定义/类型登记簿（用宏与登记表缓解）；② Bevy 0.20.1 的 API 仍可能破坏性变更，须锁 `=0.20.1` 并以 `wb_api`/只读帧隔离；`wb_render` 能否只依赖 Bevy 渲染子 crate 仍 `[待验证]`，失败则合并进 `wb_app`；③ 固定 8 阶段与分频/预算状态机会引入半周期滞后与“预算边界入档”的复杂度；④ 原型实测目前仅覆盖 sim-core（CA/空间哈希/A*/流场/存档/调度，EV-P01…P16；带约 50% 背景负载，`[波动]` 项只按量级用），`render-demo`、`script-bench`、`wb_headless bench` 尚未出数（GAP-P02/P03/P18）；AI 工作量、Bevy 2D 渲染与 20k 精灵帧时间、`PathQueue 1.0 ms` vs `planning 0.80 ms` 预算冲突（GAP-P17）、元素层 2b 0.5–0.6 ms 是否单列均 `[待验证]`/待裁决；⑤ Rust 编译时间与样板高于 TS/C#，依赖宏/代码生成时需防“生成器与手写并存漂移”；⑥ 本册 §11 留有 9 项开放/待裁决事项（crate 命名、脚本预算、注册表 `resource`、P 阶段映射、IDEAS 状态等），在裁决前各章只能按本册建议口径执行。
- **触发重访的信号**：① 1024² 实测单步 >4 ms 且 ≥30% 时间耗在“多列满载 SoA 的无效读写”，或内容包要求运行时动态增删组件/系统；② 需要 Mod 以“新组件 + 新系统”方式非侵入挂接且不重编译内核；③ 联机成为主线且命令/帧契约无法表达；④ Bevy 0.20.1 生态出现无法绕过的缺陷或自研渲染收益显著；⑤ 2000 具名/2 万抽象档的重心被 2048²/200k 取代（进入行星宏观档重评预算与存档分页）。

## Verification

- 架构文档：`synthesis/volumes/01-overview-reference-architecture.md`（本 Note 的完整展开，含六层图/ASCII + mermaid、crate 表、接口草图、三档矩阵、P0–P3 总表、检查清单）。
- 依赖门禁（开工后）：`cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu'` 为空；`wb_save`/`wb_render` 不依赖 `wb_sim`；`verify` 流水线见 `synthesis/themes/20-engineering-pitfalls-community.md` P1。
- 确定性门：同种子 2000 tick 两次 `world_hash` 一致；`--threads 1 vs 8` 一致；中点存读逐字段一致（`evidence-ledger.md` EV-P 登记后回填）。
- 证据戳检查：数字均带六档主戳、`【原型实测·开发机】`（EV-P01…P16，见 `PERF_BUDGET.md` §2.1）或 `[推断]`/`[待验证]`；待台账 owner 将 `PERF_BUDGET.md` §2.4 的 EV-P 登记行合入 `evidence-ledger.md`，R1 13 章 owner 裁决 GAP-P17 与 2b 预算（见本册 §11 第 1 项）。
