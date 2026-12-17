# Agent Note: 《新世界盒》总纲参考架构：六层边界、单一命令入口与只读视图契约

Status: implemented

## Problem

《新世界盒》要同时满足三条互相拉扯的硬约束：① **确定性**——同构建、同平台、同种子、同命令、同 `data_hash`、同线程数必得逐字节相同的世界，1T vs 8T 同哈希作为门禁子项，支持回放、读写档等价与 P2 联机（D-02、D-04、`C-04/GATE-03`）；② **性能**——1024² 默认档 10 tick/s、单步常规 2.32 ms/峰值 4.00 ms（P99 ≤8 ms），2048² 压力档不崩（D-10、`R0-DEC-09`）；③ **内容与个体可解释性**——数百物种、万级规则、2,000 具名 + 20,000 统计群体“点开查一生”，同时内容不能散落在 `if kind == "wolf"` 里（`00-总纲要.md` 铁律 6/7）。

43 个被调研项目与 19 份草案给出互相冲突的答案：`14-space-station-14` 用运行时 ECS + 定向事件撑起 316 个 Server 系统与 11,537 个原型；`23-thrive` 用纯模拟 ECS + 仅视觉投影；`19-citybound` 用纯 Actor；`02-gaia-maker`、`01-ashfolk`、`06-rim-rs` 的内核都不是 ECS；草案 02 的依赖图是一条把编译依赖与数据流混在一起的单链；基线审查登记了 27 条跨文档矛盾与 24 条缺口。各专题、分册与 Round 1 审校（VR-01…VR-25）又陆续暴露了 crate 名单、`wb_api` 类型、`SystemId`、存档段号、阶段预算与 IDEAS LAB 状态的多套口径。主进程以 `synthesis/blueprint/CONTRACTS-R0.md` **v0.2（2026-12-17）** 为唯一权威统一了字段 / `SystemId` / 阶段 / 分频 / crate / 存档段号 / 预算（`R0-DEC-01…13`、`CONFLICT_ADJUDICATION.md` §F），并裁决了 IDEAS LAB I-01/I-02/I-03（§E）。本 Note 记录在此之上的**总纲参考架构决定**：六层边界、crate 拓扑、单一写入口、只读视图契约、三档规模、P0–P3 路线、技术栈锁定与质量门；一切数字与编号以 `〔R0:…〕` 引用，不在本 Note 重定义。

## Decision

本工程采用“**确定性、零引擎依赖的 Rust 模拟内核 + 六层单向依赖架构 + 单一命令写入口 + 只读视图契约 + Bevy 0.20.1 纯视图 + RON 强类型内容 + P0–P3 路线 + 一条 `verify` 门禁**”的总纲参考架构；任何外围能力（数据 DSL/Mod/联机/LLM/权重表）不得侵入内核的确定性与热路径。

### 六层与 crate 边界（唯一权威：`〔R0:C-03/CRATE-01…14〕`）

六层为：**数据定义层**（`wb_data`）→ **模拟内核与调度层**（`wb_core`/`wb_api`/`wb_world`/`wb_path`/`wb_sim`；8 阶段、分频、时间轮、固定工作量预算、LOD 内嵌于 `wb_sim` 与 `wb_data` 配置）← **契约层**（`wb_api`，纯类型 + 校验，只增不改，`WB_API_VERSION`）→ **表现与交互层**（`wb_render`/`wb_app`）、**持久化层**（`wb_save`）、**工具与 Mod 层**（`wb_headless`/`wb_mod`/`wb_net`/`wb_narrative`，另有保留名 `wb_script`）。

- **crate 计数**：**13 个 active + 1 个保留名**（`CRATE-01..05`、`07..14` active；`CRATE-06` `wb_script` 保留不创建）＝ 14 个编号。`wb_ui` 不是独立 crate（UI 在 `wb_render::ui`/`wb_app`）；`wb_data` 名称冻结（不采用 `wb_content`）；**没有 `wb_engine`/`wb_replay`/`wb_testkit` 独立 crate**（装配在 `wb_app`，回放归 `wb_save`/`wb_headless`，测试夹具 dev-only）。
- **依赖方向**：`wb_api` 仅依赖 `wb_core`；`wb_data` 依赖 `wb_core + wb_api`；`wb_path` 依赖 `wb_core + wb_api + wb_data` 且**不依赖 `wb_world`**（`PassGrid` 只读适配解耦）；`wb_world` 依赖 `wb_core + wb_api + wb_data` 且**不依赖 `wb_path`/`wb_sim`/`wb_save`/`wb_render`/`bevy_*`**；`wb_sim` 依赖 `wb_core + wb_api + wb_world + wb_path + wb_data`，**不依赖 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`**；`wb_save` 依赖 `wb_core + wb_api + wb_world + wb_data`（经 `wb_api::SaveSectionProvider` 取段，不依赖 `wb_sim` 实现）；`wb_net`/`wb_narrative` 依赖 `wb_core + wb_api + wb_save`；`wb_render` 依赖 `wb_core + wb_api` + `bevy_*`/`wgpu`；`wb_app` 依赖 `wb_core/wb_api/wb_sim/wb_save/wb_render` + 按 feature 的 `wb_mod`/`wb_net`/`wb_narrative`（不含 `wb_script`）；`wb_headless` 依赖 `wb_core/wb_api/wb_sim/wb_save/wb_world/wb_path/wb_data` + 可选 `wb_net`/`wb_narrative`/`wb_mod`（不含 `wb_script`）。
- **CI 门禁（`C-03/CRATE-15`、`C-04/GATE-02`）**：`cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu|wb_net|wb_script|wb_mod|wb_narrative'` 为空；`wb_render` 不含 `wb_sim|wb_save|wb_world`；`wb_save` 不含 `wb_sim`；workspace 任何 crate 不依赖 `wb_script`。

### 内核存储与调度（`〔R0:C-01、C-02、C-04〕`）

内核**不用 ECS 当数据库**，采用三层混合：场层 32×32 分块 SoA——热层 `TerrainBase` **16 B/格、12 字段零填充**（`biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner`；`size_of == 16`、`align == 4`；`state[1:0]` 火/冰唯一权威、`state[3:2]` 冰、`state[7:4]=stage`；`flags` 去火/冰位；`flow_dir` 高 3 位方向/低 5 位等级；`C-01/H-01…H-12、STATE-*、FLAG-*`）；暖层 `EcoDynamic`（64×64，2 B/格 + 可选 `aux`）、`ElemChunk`（32×32，4 B/格：`kind u8 + aux u8 + temp_cx10 i16`，另 128 B/块瞬态 `moved` 不入档不入预算）、`TerritoryChunk`（5 B/格仅聚落块）；`shadow`/`river_flow` 派生（`river_flow` 已删）；元素层独立子区 18C（`C-01/W-01…W-06`）。实体层分域列式表 + `Table<T>` 世代槽位 + 稳定 `PermId` + 稀有组件旁表；视图层 Bevy ECS 仅映射可见档位实体。

核内固定 **10 tick/s、400 tick = 1 年、1 季 = 100 tick、账期月 = 40 tick（仅账期）、`DAY_TICKS = 240`（仅昼夜相位）**；「季=120」作废（120 仅为 3×40 的议案类周期）。倍速只多跑整数 tick（每帧上限 `MAX_TICKS=40`、墙钟 0.25 s），不放大 dt。单次 `step()` 走 **8 个模拟阶段**：`Phase::Command（按 seq 串行）→ Environment（按块，2a 火/水/天气/灾害/气候/积分/风场 + 2b 元素/粗格空气热场）→ Perception（按分区只读→`Cue/Observation`）→ Planning（按分区→`Intent` 缓冲 + 路径请求消费）→ Adjudicate（串行 `OrderKey(tick, phase, priority, id)` 全序）→ Move（移动/保管/战斗/`DeferredOps`）→ Cycle（分频慢系统）→ Event（归档/哈希/编码）**，末尾附 **`Publish` I/O 子步**（不是第 9 个模拟阶段）。重系统走同模拟线程跨帧状态机 + **固定工作量**预算，墙钟 ms 仅验收目标/降级触发/遥测（`R0-DEC-13`）；模拟 LOD 四档 `Loaded/Settled/Periphery/Background` 由持久状态决定、入档、跨档保持 `PermId` 与守恒闸门。`SystemId` 只取 `〔R0:C-02/SYS-*〕` 全表（含 v0.2 补登 `WIND` 0x008B、`IGNITE`、`SPAWN`、`PATH_TIE`、`RUMOR`、`CONTENT_GEN`、`DOOM`、`RELATION`、`MOOD`、`REPRO`；`BATTLE` 拆为 `COMBAT` 0x0052 阶段 6 + `WAR` 0x006B 阶段 7），不得自造 `WorldGen/Elem/BATTLE/LIFE/Rule` 等名；时间轮 **4096 桶**＋溢出表（`C-02/WHEEL-01`）；分频注册表 `freq.ron`。

### 契约与数据流（`〔R0:C-03/TYPE-01…22、C-02/HASH-01〕`）

外部输入（玩家神力、UI、网络、Mod、脚本端口、叙事端口）只能作为 `Command { seq, commit_tick, issuer, kind }`（`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}`；`CommandKind` 只表动作、不复制来源；单机 `commit_tick = current tick`，联机 `host_tick + D`，D=2）进入内核，经 `can_*` 校验成为白名单 `Intent { actor: PermId, kind, target, priority_class, deadline_tick }` 并裁决。扩展端口为 `HookHost`/`HookId`（Mod/脚本只能经 `&WorldView` + `CommandOutbox` + `emit_intent`/`emit_command`）；`Observation { self_view, cues, settlement, events, tick }` 为只读决策输入。内核向外只提供 `ViewSource` 只读入口（`snapshot(tick) -> Arc<WorldView>`、`frame_delta(since_seq) -> Option<FrameDelta>`、`epoch()`）；`FrameDelta { epoch, seq, prev_seq, from_tick, to_tick, dirty_chunks, entity_changes, fx }` 只含脏 ID，`prev_seq != applied` 触发完整 `WorldView` 快照。`PowerOp`/`PowerHandler`/`Receipt`/`RefuseReason`、`SnapshotSource`（`encode_snapshot/content_hash/rule_hash`）、`SaveSectionProvider`（`write_sections/read_section`）、`PassGrid`（`dims/cost/revision`）为跨 crate 契约。随机唯一入口 `derive_seed(seed, sys, entity, tick, salt: u64)`/`stream(...)`：`salt` 是固定 `SaltTag` 而非计数器；`entity` 用 `PermId`，全局/批次动作用 0。

### 存档、确定性分级与性能门（`〔R0:C-03/SAVE-00…22、C-04〕`）

- **存档**：段 **0–22 + footer `file_hash` + 子区**（`18A` 热层 `ChunkHot` 16 KiB/块、`18B` 暖层、`18C` 元素层、`18D edit_log`、`16C` 天气/灾害、`16D` 信仰/神话、`16B` 市场/库存、段 11 `jobs_ops`、段 20 `mod_data`、段 21 `narrative_log`、段 14 `facts`、段 17 `mods`、段 19 `patches`、段 22 `external_inputs` 等）；无 23–28；TOC + 逐段 `section_hash` + footer `blake3`；读档顺序 magic→版本→TOC→逐段 hash→`file_hash`→`rule_hash/content_hash`→段内校验→重建派生；原子写 + 3 代备份；`serde(default)` 不是迁移。
- **确定性**：L1＝同构建 × 同平台 × 同种子 × 同命令 × 同 `data_hash` × 同线程数 → 每 50 tick `world_hash`/`StateHash` 逐字节一致；**1T vs 8T 同哈希为 `C-04/GATE-03` 门禁子项**（原型仅证明局部 CA/跳过/并行一致 EV-P16）；L2 跨平台/跨构建靠查表/自研数学；L3 全定点仅联步热点（D-02）。
- **性能**（`〔R0:C-04/STG-*〕`，v0.2 常规/峰值两列，`[设计冻结]` 非达标实测）：1024² 常规 2.32 ms / 峰值 4.00 ms（P99 ≤8 ms）；512² 峰值 2.00 ms；2048² 峰值 8.00 ms；压力档 ≤12 ms 尽力。2a 常规 0.30/峰值 0.60（全图 CA 1.79 ms 禁常态，EV-P01）；2b 0.25/0.50（`[待实测 GAP-P15]`）；Perception 0.40/0.70；**Planning 0.50/0.80＝4u 0.20/0.30＋4p 0.30/0.50**；Adjudicate 0.15/0.25；Move 0.25/0.40；Cycle 0.20/0.30；Event 0.10/0.15；Publish 0.15/0.25；**PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫，常规 0.20–0.40 ms 摊销**（超 0.40/0.50 节流分帧、>1.00 熔断；GAP-P17 已由 `R0:§4.2.1` 关闭）；降级触发 `DEG-01…07`、硬门禁 `GATE-01…15`。数字来源：`PERF_BUDGET.md` v1.0（EV-P01…P16，已并入 `evidence-ledger.md` v1.1 §7.2）与 `prototype-results.md`；`render-demo`/`script-bench`/`wb_headless bench` 尚未实测（GAP-P02/P03/P18）。

### 规模原型、路线、技术栈与 IDEAS LAB（`〔R0:C-04/TIER-*、§3.1.1〕`）

- **三档规模原型**：小档 512²（≤500 具名 + 5,000 统计群体，C0，峰值 ≤2 ms）；默认档 1024²（≤2,000 具名 + 20,000 统计群体，C1，峰值 ≤4 ms）；大档 2048²（≤8,000 具名 + 80,000 统计群体，C2，峰值 ≤8 ms）；压力档 2048²（≤20,000 具名 + 200,000 抽象人口，仅本档显式标注，≤12 ms 尽力）。默认档称“统计群体（单位）”，不用“抽象乡民”。
- **P0–P3**：P0 原型闭环 → P1 最小可玩（含战斗/健康/物品/建造，交叉引用主题 15 与 02/06/15 章）→ P2 规模与生态（Auto-Evo 默认关闭、零随机零副作用，`SYS-0076`）→ P3 历史叙事/Mod/主机排序锁步（D-04）/可选 LLM 叙事层；映射草案 M0–M14（待写入 16 章）。
- **技术栈**：Rust **1.100.1** / edition **2024** / `resolver="3"` / `lto=thin` / `codegen-units=1` / `panic=unwind` / 核心 crate `overflow-checks=true` / `#![forbid(unsafe_code)]`（`C-03/ENV-01`）；Bevy **`=0.20.1`**（仅已有 0.18 动工代码或 0.20.1 阻塞时锁 `=0.18.1`；`C-03/BEVY-01`）；RON 内容（`wb_data`）；`rayon 1.12.0`、`ron 0.12.3`、`blake3 1.8.9`、`zstd`/`lz4_flex`、`smallvec`、`rustc-hash` 固定种子、`libm` 钉版或查表；禁用 `bevy_ecs` 进内核、内核 `rand`、`bincode`、`rapier2d`、裁决路径 `f32::sin/cos/exp/powf`、`-C target-cpu=native`。
- **IDEAS LAB（已裁决）**：I-01 **B adopted**（RON `RuleDef` 数据 DSL + Mod overlay + `wb_api` 端口预留；**不建 `wb_script`、不公开 ABI**；C-lite/D deferred，重访条件见 I-01 verdict）；I-02 **B0 adopted**（离线调参→可读 `weights.ron` 5–32 维权重表→纯 Rust 确定性求值＋可解释理由；无新 crate；B1/C deferred、D rejected）；I-03 **B 分阶段 adopted**（`wb_data` 不改名；P0–P3；WASM 运行时/编辑器 deferred）。
- **质量门**：数字带状态戳（六档主戳 + `【原型实测·开发机】` EV-Pxx）；唯一数字来源为 `evidence-ledger.md` v1.1（EV/EV-P）与 `PERF_BUDGET.md`（实测），预算唯一权威为 `〔R0:C-04〕`；一条 `verify` 流水线（fmt → clippy → deps → unit → content → determinism → save → golden → notes → docs；夜跑 longrun/bench/migrate）；测试金字塔 L0–L9；里程碑门禁 M0/V0/M3/内容/存档/性能/发布 + 停止/回退规则。

**适用边界**：本决定针对“实体种类封闭、单机/弱联机优先、确定性/回放为硬要求、内容规模中等偏大、1–3 人小团队、2D 俯视像素”的产品。以下情况需按重访流程重新评估：① 需要 Mod 以“新组件 + 新系统”方式运行时任意挂接且不重编译内核；② 实体种类与字段随内容包动态爆炸（>50 种新实体类型且字段各异）；③ 产品转向 3D/实时物理或以组件组合查询为核心的玩法；④ 联机/多进程成为主线且 `wb_api` 命令/视图契约无法表达；⑤ I-01 C-lite 重访条件全部满足。命中任一，先做 1–2 周对照原型并记录，不直接推翻内核（专题 04 §7.6）。

## Alternatives considered

1. **运行时 ECS（`bevy_ecs`/`hecs`）直接当模拟数据库** — *最强论据*：组合表达力最强，新能力 = 新组件 + 新系统；`14-space-station-14` 以 316 个 Server 系统、11,537 个原型证明可撑多年内容规模，`23-thrive` 用纯模拟 ECS + 属性生成时间表在 60 FPS 基准上成立并复用出“仅视觉模拟”（`23-thrive:src/general/base_stage/WorldSimulation.cs:36`、`MicrobeVisualOnlySimulation.cs:12`）。*为何不选*：本作要求全序裁决与逐字节回放，而 `bevy_ecs` 的多线程执行器允许乱序、构件型迭代不按稳定 ID；ECS 组件列没有统一序列化/迁移路径（`16-veloren` 被否记录）；内核绑 `bevy_ecs` 会跟随 Bevy 约 3–4 个月一次的破坏性节奏；SS14 查询仍是组件字典枚举（`EntityManager.Components.cs:2698`），证明 ECS 不自动带来性能（专题 04 冲突 1/12；ext-research-sim-foundations §1.3）。
2. **Actor 模型（kay 式每对象邮箱）作内核骨架** — *最强论据*：`19-citybound` 用纯 Actor + 纯函数计划 diff + `KnownState` 增量支撑了规划—交通—家庭市场完整玩法，`Temporal/Sleeper` 极简，天然事务边界（`cb_time/src/actors/mod.rs:9`）。*为何不选*：同项目自证单线程、`static mut SYSTEM` 非线程安全、`global_broadcast` 无空间过滤、`add_car` 线性插入、`SwitchLane` O(n²)、`thread_rng`；它自己把车流塞回 `Lane.microtraffic.cars` 值数组（`cb_simulation/src/transport/microtraffic/mod.rs:248`）并否决“每车道一线程”。Actor 只留给未来联机/跨进程外围服务（专题 04 冲突 2/8）。
3. **OOP 对象图 + 数据工厂 + 固定 tick（CDDA / KeeperRL / DwarfCorp 式）** — *最强论据*：`18-cataclysm-dda` `generic_factory`（`src/generic_factory.h:139,245`）、`07-keeperrl` 时间桶/任务池/效用 AI、`08-dwarfcorp` Thought 列表，证明小团队用对象图也能撑多年内容。*为何不选*：共同债是全局单例（`09-goblin-camp` 7 个 `Inst()`、`Game.cpp` 3,004 行）、巨类与引擎类型泄漏（`10-project-porcupine` 模型层仍用 Unity 类型），并行、无头测试、多局并存与确定性存档都困难；可迁移的是“内容外置 + 固定 tick 边界 + 惰性”，不是对象图（专题 04 §1.3）。
4. **C#/Unity、C++、TS/WASM 或 Java 作为主栈** — *最强论据*：C#/Unity 开发效率与美术管线最强（`23-thrive` 证明纯模拟 ECS 可分离）；C++ 性能上限最高（`13-widelands`、`20-powder-toy`）；TS/WASM 迭代与分发最快（`01-ashfolk`）；Java 有 `12-mindustry` 的代码生成/沙箱样板。*为何不选*：C# 的 GC 与引擎耦合、运行时编译无 ABI；C++ 内存安全与构建负担；TS 仅“同一 V8 内”确定（`01-ashfolk:docs/plan.md:126-148`）、大世界每刻全扫不可行；Java 生态与浮点确定性不适合作为首版。见 `synthesis/volumes/01-overview-reference-architecture.md` §6.2 逐维矩阵。
5. **保留“十主 crate + 五个可选外围 crate（含 `wb_script`/`wb_engine`）”或草案 02 的单链依赖图与 Bevy 0.18** — *最强论据*：十主 crate 与任务书原始划分直观、`wb_engine` 便于 `wb_app`/`wb_headless` 共装配；单链直观、0.18.1 已有配套生态（`bevy_egui 0.43.2` 等）。*为何不选*：主进程 R0 v0.2 裁决统一为 13 active + 1 reserved（`wb_script` 保留不创建、无 `wb_engine`/`wb_replay`/`wb_testkit`；装配在 `wb_app`），旧口径已在 `DECISIONS-BASELINE.md` §4 标历史；草案单链暗示 `wb_render` 依赖 `wb_save`、`wb_save` 依赖 `wb_sim`，把编译依赖与数据流混淆（基线审查 C-06/C-07）；Bevy 0.18.0 发布于 2026-01-13，当前最新稳定为 0.20.1（2026-10-28，MSRV 1.97.1），新开工程没有理由落后两个 minor（`ext-research-rendering-animation.md` §0、`R0-DEC-02`）。
6. **保留 PERF_BUDGET §3.3 旧九行阶段预算（总 4.5–4.6 ms、planning 路径 ≤0.50 与 PathQueue 1.0 ms 并列）与“季=120”历法** — *最强论据*：旧数字来自首版 PB 实测推导，直接沿用改动小。*为何不选*：`R0-DEC-09` 已重分配为 8 阶段常规 2.32/峰值 4.00 ms，PathQueue 1.0 ms 明确为峰值上限/硬守卫，常规 0.20–0.40 ms 摊销，GAP-P17 关闭；历法在 `C-02/STAGE` 冻结为年 400/季 100/账期月 40/日 240，120 仅为议案类周期。

## Consequences

- **收益**：① 内核可无头、可单测、可回放、可多局并存，`wb_headless` 与 `wb_app` 共用同一 `wb_sim` 入口；② 列式存储 + 固定 8 阶段 + `OrderKey` 让“只读并行 → 私有缓冲 → 串行提交”的确定性并行成为默认（原型实测 8 线程 4.65–5.25× 且与串行逐字节一致，EV-P05）；③ 单一命令写入口把玩家、Mod/脚本端口、网络、叙事端口全部收编到同一裁决面；④ 三档规模原型 + 三维预算（地图×人口×内容）防止“512² 替 2048² 说话”与过早优化；⑤ P0–P3 与门禁让“先垂直切片、后扩内容、不换技术栈”成为机器可检纪律；⑥ 以 `〔R0:…〕` 单一权威引用字段/ID/段号/预算，消除了 7 册与 28 章之间的口径漂移；⑦ 三项 IDEAS LAB 议题以“数据 DSL + 权重表 + 分阶段内容 API”落地，不引入脚本/推理运行时，确定性、可解释性与预算不被稀释。
- **代价与已知上限**：① 放弃 ECS 的即兴组合表达力，新增实体类型要改列定义/类型登记簿（用宏与登记表缓解）；② Bevy 0.20.1 的 API 仍可能破坏性变更，须锁 `=0.20.1` 并以 `wb_api`/只读视图隔离；视觉层 crate 目前为占位；③ 固定 8 阶段与分频/预算状态机会引入半周期滞后与“预算边界入档”的复杂度；④ 原型实测仅覆盖 sim-core（CA/空间哈希/A*/流场/存档/调度，EV-P01…P16；约 50% 背景负载，`[波动]` 项只按量级用）；`render-demo`、`script-bench`、`wb_headless bench` 尚未出数（GAP-P02/P03/P18）；AI 工作量、元素层 2b、20k 精灵帧时间、Bevy 2D 渲染均 `[待实测]`；⑤ Rust 编译时间与样板高于 TS/C#，依赖宏/代码生成时需防“生成器与手写并存漂移”；⑥ `wb_script` 保留不建使“玩家写 AI/算法对抗”只能作为条件触发后的 C-lite/D 评估；I-02 B1/C 与 I-03 P2/P3 同样 deferred；⑦ 本册 §11 仍留 2 项开放事项（未实测原型缺口；P0–P3↔M0–M14 映射待写入 16 章），在关闭前按建议口径执行。
- **触发重访的信号**：① 1024² 实测单步 >4 ms 且 ≥30% 时间耗在“多列满载 SoA 的无效读写”，或内容包要求运行时动态增删组件/系统；② 需要 Mod 以“新组件 + 新系统”方式非侵入挂接且不重编译内核；③ 联机成为主线且命令/视图契约无法表达；④ Bevy 0.20.1 生态出现无法绕过的缺陷或自研渲染收益显著；⑤ I-01 C-lite 重访条件全部满足（P1 闭环稳定、DSL v1 冻结、≥5 真实用例、`script-bench` 证明 0.2–0.4 ms/4 ms 内且可验证、6–9 人周独立排期）；⑥ 2000 具名/2 万统计群体的重心被 2048²/200k 抽象人口取代（进入行星宏观档重评预算与存档分页）。

## Verification

- 架构文档：`synthesis/volumes/01-overview-reference-architecture.md`（本 Note 的完整展开，含六层图/ASCII + mermaid、crate 表、接口草图、三档矩阵、P0–P3 总表、检查清单、§11.1 VR 修订记录）。
- 唯一权威：`synthesis/blueprint/CONTRACTS-R0.md` v0.2（`C-01/H-*、W-*、STATE-*、FLAG-*`；`C-02/STAGE-*、SYS-*、WHEEL-01、HASH-01`；`C-03/CRATE-01…14、TYPE-01…22、SAVE-00…22`；`C-04/STG-*、TIER-*、GATE-*、DEG-*`）；`CONFLICT_ADJUDICATION.md` §E/§F；`R0-DEC-01…13`。
- 依赖门禁（开工后）：`cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu|wb_net|wb_script|wb_mod|wb_narrative'` 为空；`wb_render`/`wb_save` 门禁见 §3.2；`verify` 流水线见 `synthesis/themes/20-engineering-pitfalls-community.md` P1。
- 确定性门：同种子 2000 tick 两次 `world_hash` 一致；`--threads 1 vs 8` 一致（GATE-03）；中点存读逐字段一致；镜头/渲染不改哈希（GATE-05/06）。
- 证据戳检查：数字均带六档主戳、`【原型实测·开发机】`（EV-P01…P16，`evidence-ledger.md` v1.1 §7.2 / `PERF_BUDGET.md` §2.1）或 `[推断]`/`[待验证]`；预算引 `〔R0:C-04/…〕` 并保留 `[设计冻结]`/`[待实测 GAP-Pxx]`。
