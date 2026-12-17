# Agent Note: 第 05 册：三层混合存储、纯类型契约 wb_api 与 CPU 权威 / GPU 仅视觉边界

Status: implemented

## Problem

《新世界盒》内核要同时承载“分块网格场（地形/火/水/气候）+ 封闭种类的具名个体（人/动物/物品/建筑/船）+ 稀疏元素覆盖层 + 大型 UI/渲染”，并满足可无头测试、可存档迁移、可回放与联机预留。项目群给出的冲突证据集中在四处：

- **存储骨架**：`14-space-station-14` 用运行时 ECS + 定向事件撑起 316 Server / 776 Shared / 79 Client 个系统与 11,537 个原型（`EntityEventBus.Directed.cs:533`、`:562`），`23-thrive` 用纯模拟 ECS + 属性生成时间表；但 `02-gaia-maker` 明确否决“逐格 ECS 实体 + 个体 AI”（`src/planet/mod.rs:135` 的单 `Planet` + 12 阶段），`01-ashfolk` 明写 “No ECS library and no full rewrite”（`docs/plan.md:685`），`06-rim-rs` 否决“模拟搬进 Bevy ECS”（`crates/rimworld_sim/Cargo.toml:9-14` 零引擎依赖），`16-veloren` 自己把全图 NPC 移出 ECS（`rtsim/src/lib.rs:56`）。SS14 的查询仍是字典枚举（`EntityManager.Components.cs:2698`），ECS 并不自动带来性能。
- **契约与依赖**：草案 02 §2 的单链箭头 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_data → wb_core` 暗示 `wb_render` 依赖 `wb_save`、`wb_save` 依赖 `wb_sim`；脚本与网络若直接依赖内核内部类型，会把序列化/版本/沙箱问题带进 `wb_sim`。
- **CPU / GPU 边界**：`22-sands-of-rust` 证明 2×2 块元胞 + 四相位步进在 WebGL1 上每格独立（`shaders/compute.frag:46-122`、`:72`），`24-alien` 全 GPU 把规模推到数十万对象（`SimulationKernelsService.cu:83`、`:198`）但随机来自主机 `rand()`（`CudaNumberGenerator.cuh:104-132`）、每 tick ≥3 次主机同步、主随机表 128 MiB 固定底座；`21-sandspiel` 的 GPU 流体用 PBO+fenceSync 异步回读但存档不保存 `winds/burns/rng/generation`（`crate/src/lib.rs:28-44`、`:201-208`）。而 `05-stella-dei` 模拟内嵌 GL 导致无法无头。
- **每格字节预算**：热层 16 B/格被 A-01/D-01 冻结（1024² = 16 MiB、2048² = 64 MiB），但草案旧账存在 `flags` 与 `state` 重复编码火/冰、`rsv` 溢出写法、独立 `river_flow` 等冲突，且元素层若全图 4 B/格会再加 4–16 MiB。

这些选择一旦写进存档格式、渲染同步与 Mod/脚本接口，后期推翻会牵动全仓库。

## Decision

采用**三层混合存储 + 纯类型契约 crate `wb_api` + CPU 权威 / GPU 仅视觉**的架构。该决定与 `CONFLICT_ADJUDICATION.md` 的 A-01/A-02、D-01/D-03/D-09、C-04 一致，并在第 05 册 §2、§3.5、§5、§8 展开。

### 1. 三层混合存储（不用 ECS 当数据库）

- **场层（`wb_world`）**：32×32 分块 SoA（`CHUNK = 32`，热层块 `ChunkHot`＝16 KiB/块；〔R0:C-01/K-01〕），每格热层 `TerrainBase` 固定 16 B、零填充、自然对齐（〔R0:C-01/K-04、H-01…H-12〕）：`biome u8 @0, resource u8 @1, elev i16 @2..3, water u8 @4, moist u8 @5, temp i8 @6, veg u8 @7, tree u8 @8, flags u8 @9, flow_dir u8 @10, state u8 @11, owner u32 @12..15`；编译期断言 `size_of::<TerrainBase>() == 16` 且 `align_of == 4`（〔R0:C-01/INV-01〕）。`state` 位 1:0 火（无/燃烧/焦土）、位 3:2 冰（无/薄/厚）、位 7:4 `stage` 为唯一权威（〔R0:C-01/STATE-01…03〕）；`flags` 位 0 FRESH、1 BRACKISH、2 SNOW、3 BRIDGE、4 SPARE4、5 ROAD、6 LAKE_OUTLET、7 SPARE7，不再含火/冰位（〔R0:C-01/FLAG-*〕）；`flow_dir` 位 4..0 为河流等级（0 表示无下游、方向位清零）、位 7..5 为下游方向（0–7），禁止 `8<<5` 溢出写法（〔R0:C-01/H-10、H-10A〕）；`grazed/recover` 等进 64×64 懒分配 `EcoDynamic`（基础 2 B/格，可选 `aux` 第三字节默认不分配；〔R0:C-01/W-01〕）；`Burns`/`HeatSources` 为稀疏表（〔R0:C-01/W-04/05〕）；`shadow`、有效温度/季节项、`river_flow`（已删除，由 `flow_dir`+`RiverClass` 派生）等不入热层（〔R0:C-01/D-01…D-06〕）；新增字段须改 R0 §1 并过 `size_of`/`offset_of` 断言。
- **元素覆盖层**：`wb_world::elem` 的 `ElemChunk`，稀疏 4 B/格持久（`kind u8 + aux u8 + temp_cx10 i16`，32×32 块＝4 KiB/块；另 128 B/块瞬态 `moved [u64;16]` 位图，不入档、不入每格预算；〔R0:C-01/W-02〕），仅活跃块分配；1024² 全活跃最坏 4 MiB，典型 <0.2 MiB，不占热层预算；主世界火/水仍以 `state`/`water` 为权威，元素层只经 `HeatSources`/`water`/`Burns` 三个受控接口与主世界交互（A-02）。
- **实体层（`wb_sim`）**：分域列式表（`Roster`/`Fauna`/`Items`/`Jobs`/`BuildSites`/`Vessels`/`Sites`/`Squads`…），每表是并列 `Vec<T>` 列；稀有组件放旁表（`MythState`/`BeliefStore`/`Wound`/`Inventory`/`Pregnancy`）。身份双轨：对外单调 `PermId(u64)`（0 保留、永不复用），对内 `Handle{idx: u32, gen: u32}`；删除只清 `alive` 位入 `free` 栈、不搬移热表槽位，`alive` 低于 50% 时在阶段 8 按永久 ID 升序压实；删除唯一入口 `kill_entity`，出生/投放走 `DeferredOps` 在阶段末应用。依据：研究稿 §2.1/§2.2/§2.6；`17-project-alice:.../system_state.cpp:4937` 的 schema SoA；`16-veloren` 的 `ActorId` 跨模式保持（`rtsim/src/data/actor.rs:43`）。
- **视图层（`wb_app` / `wb_render`）**：Bevy ECS 只做可见精灵、UI、输入、相机、插值；`wb_app` 维护 `PermId → bevy::Entity` 映射，不可见即 despawn；表现层不存权威玩法状态（D-03；`23-thrive:src/microbe_stage/MicrobeVisualOnlySimulation.cs:12`）。
- **类型登记簿**：结构/列/事件/`SystemId`/RNG 用途 salt 一处登记（字段：名/owner/字段/类型/位宽/引入版本/是否入档/是否入哈希）；`SystemId(pub u16)` 全表 74 行见〔R0:C-02/SYS-*〕（核心 `0x0001..=0x7FFF`、Mod `0x8000..=0xFFFF`；`BATTLE` 已拆为 `COMBAT`+`WAR`；`SCRIPT 0x0004` 保留未启用），只追加不复用；`freq.ron` 与总表一致性由〔R0:C-02/SYNC〕校验。

### 2. 纯类型契约 `wb_api` 与 crate 依赖表

依赖模型改为“分层表 + `wb_api`”（D-03；专题 04 §7.2）：

（按〔R0:C-03/CRATE-*〕：**13 active + 1 reserved**，无 `wb_engine`/`wb_replay`/`wb_testkit`，`wb_ui` 非独立 crate。）

- `wb_core`（仅 `std/core` + 哈希/序列化基础库，不含引擎）→ `wb_api`（**只依赖 `wb_core`**；L1 纯类型：`FrameDelta/ViewSource/WorldView/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel/Observation/Intent/Command/CommandBatch/StateHash/SnapshotSource/SaveSectionProvider/HookHost`，`WB_API_VERSION` 只增不改）与 `wb_data`（依赖 `wb_core`、`wb_api`；RON/校验/继承/指纹/`freq.ron`/I-02 权重表）。
- `wb_path` 依赖 `wb_core`、`wb_api`、`wb_data`（空间桶/A*/流场/分区；不依赖 `wb_world`，以 `PassGrid` 解耦）；`wb_world` 依赖 `wb_core`、`wb_api`、`wb_data`（地图/场/生成/`elem`）；`wb_sim` 依赖 `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data`（+`rayon/serde/thiserror`），禁止 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 与直接磁盘 IO/网络（〔R0:C-03/CRATE-09、CRATE-15〕）。
- `wb_save` 依赖 `wb_core`、`wb_api`、`wb_world`、`wb_data`（经 `SaveSectionProvider` 取模拟段，**不依赖 `wb_sim` 实现**）；`wb_render` 依赖 `wb_core`、`wb_api`、`bevy_*/wgpu`（Bevy 0.20.1 精确锁 `=0.20.1`；不依赖 `wb_sim`/`wb_world`/`wb_save`）；`wb_mod` 依赖 `wb_core/wb_api/wb_data`；`wb_net` 与 `wb_narrative` 依赖 `wb_core/wb_api/wb_save`；`wb_app` 依赖 `wb_core/wb_api/wb_sim/wb_save/wb_render`（按 feature 可选 `wb_mod/wb_net/wb_narrative`，**不含 `wb_script`**；启动/驱动单模拟线程）；`wb_headless` 依赖 `wb_core/wb_api/wb_sim/wb_save/wb_world/wb_path/wb_data`（+可选 net/narrative/mod，不含 `wb_script`；不依赖 `bevy_*`/`wb_render`/`wb_app`）。
- **`wb_script` 为保留名、不创建**（`CRATE-06`；I-01 B adopted，C-lite/D deferred）：仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/H01–H19），不出现在任何 crate 依赖；不公开 ABI、不进每 tick 核心循环；未来重访通过后才可按 `wb_core + wb_api` 创建。
- `PowerOp` 命令化、可预览、可回滚（`PowerHandler::{preview,resolve,apply}` 共用纯 `resolve`）；`Issuer` 承载命令来源（`Local/Player/Mod/Narrative/Replay`），`CommandKind` 只表示动作类型；`Narrative` 进存档段 21 不进 `world_hash`，`ExternalInput` 进段 22/回放包（专题 17/14）。
- 对草案 02 §2 的修正：删除 `wb_render → wb_save` 与 `wb_save → wb_sim` 的推导；`wb_render` 是 L2 crate（CRATE-08），不再写“可选拆分/合并进 wb_app”；Bevy 版本按 〔R0:C-03/BEVY-01〕（0.20.1，锁旧仅触发条件）。

### 3. GPU 仅视觉层、CPU 权威

- 权威状态（地形热层、元素覆盖层、实体列、经济/文明/事件史）只在 CPU，可序列化、可回放、可无头测试；**主世界不做像素落沙、不做瓦片级气压、不做 GPU 权威 CA**（A-02；专题 03 冲突 1/7）。
- GPU 只做：2D 渲染（自研像素相机约 150 行、32×32 分块合并 mesh、紧凑 48 B/实例、图集、y 行带）、2D 光照（单 pass、1/4 分辨率累加、≤可见动态光上限）、视觉粒子/烟/蒸汽/水波表面/热浪（由 CPU 状态派生）、覆盖层/数据视图（烘焙调色板纹理、按需重建）；GPU 回读至多每帧 1 次异步（PBO+fenceSync/`mapAsync`）且只做视觉反馈（`21-sandspiel:js/fluid.js:802`；`ext-research-rendering-animation-SUMMARY.md` 的 80 B vs 48 B 实例对比）。
- 主线程上传：工作线程只产 CPU 顶点/实例数组，GPU 资源创建/上传/销毁只在主线程（`08-dwarfcorp:DwarfCorp/World/Voxels/ChunkManager.cs:178`、`VoxelChunk.cs:105-127` 的反例）。
- 可重建性：GPU 侧视觉状态可在一帧内从 CPU 权威重建；存档只存 CPU 权威；测试包含“关闭 GPU 视觉层仍可正确存档/回放/跑基准”。
- 独立 GPU 模式（像素落沙/微观演化盘）若立项，必须独立 crate、独立存档、独立确定性口径，WebGPU compute + 整数 ID 纹理/storage buffer + 乒乓 FBO + CPU 参考实现逐格黄金对拍（防 `22-sands-of-rust` 的 CPU 两相位 vs GPU 四相位漂移），不污染主世界。

### 4. 内存预算

四档目标按〔R0:C-04/TIER-01…05、GATE-09/10/11〕：小 512²/≤500 具名/5,000 统计群体（单位）C0 ≤192 MiB（P95≤2 ms）；默认 1024²/≤2,000 具名/20,000 统计群体 C1 ≤512 MiB（P95≤4 ms）；大 2048²/≤8,000/80,000 统计群体 C2 ≤1 GiB（P95≤8 ms）；压力 2048²/≤20,000/200,000「抽象人口」（仅压力档显式标注）≤2 GiB（P95≤12 ms 尽力）；存档目标 ≤2/8/32/64 MiB。分层内存按〔R0:C-04/MEM-01…04〕（1024²）：热层 16 MiB、块元数据 156 KiB、暖层 `grazed+recover` 2 MiB、元素层 4 MiB（仅分配块最坏）、冷层/粗格场 3 MiB、粗格气候 ≈576 KiB；典型稳态 ≈18–22 MiB、全暖层最坏 ≈25.8 MiB（均【设计/推算】，典型引用 R-WG）；512² 典型 ≈5–6 MiB 最坏 ≈6.4 MiB；2048² 典型 ≈72–90 MiB 最坏 ≈101 MiB。实体/索引/缓存（MEM-05）：2,000 具名≈0.3–0.5 MiB、8,000≈1.3–1.9 MiB、20,000≈3.2–4.8 MiB；动物 64–96 B/只；规则≈64 B/条（C2 档 10,000 条≈0.6 MiB）；8×8 CSR offsets≈64 KiB@1024²；存在位图 96 KiB；流场缓存 ≤8 场×≈320 KB ≤2.6 MB；路线缓存 2,048 条/路点 524,288 上限。渲染纹理 ≤128 MiB 为独立于 CPU RSS 的 B12 目标；起步可见实体 ≤5,000、过绘 ≤2.5×（〔R0:C-04/MEM-08、RENDER-03/04〕）。关键实测约束：EV-P14 10 万实体 SoA 5.34 MiB（56 B/行）手写编/解 1.22/1.38 ms，逐字节 FNV-1a 另占 5.52 ms（约 80%），`wb_save` 校验用 CRC32/xxhash/blake3、不引入 bincode（3.0 墓碑版）（【原型实测·开发机】`[原型未迁移]`）；1024² 热层未压缩 16 MiB 超 8 MiB 存档上限，需分块 RLE/压缩（GAP-P13 待实测）。

**适用边界**：本决定针对实体种类封闭、单机/弱联机优先、确定性/回放硬要求、内容规模中等偏大的 WorldBox-like 内核。命中以下任一先做 1–2 周对照原型再重评：① 单步 >4 ms 且 profiler 显示 ≥30% 耗在“多列满载 SoA 的无效读写”；② Mod/内容需求要求运行时动态增删组件（新实体类型 >50 种且字段各异）或独立系统 >200 个且查询组合爆炸；③ 需要第三方 AI 模块以内核系统方式挂接或多人预测回滚；④ 出现“不只是视觉、而是规则本身”的 GPU 计算玩法需求。

## Alternatives considered

1. **运行时 ECS（bevy_ecs 0.20 / hecs 0.11.4）直接当内核数据库** — *最强论据*：组合表达力最强，新能力 = 新组件 + 新系统；`14-space-station-14` 用 ECS + 定向事件 + YAML 原型撑起 1,100+ 内容系统与 11,537 个原型，处理器可在分发中安全增删组件（`EntityEventBus.Directed.cs:533`、`:562`）；`23-thrive` 用 Arch ECS + 属性生成 `SimpleBarrier(2)` 时间槽跑出 150 细胞/10 物种 60 FPS；hecs 列式存储与 `PreparedQuery` 有局部性优势。*为何不选*：《新世界盒》实体种类是封闭枚举，核心成本在每 tick 列更新 + 全量持久化，而非任意组件组合查询；确定性要求全序裁决，而 `bevy_ecs` 的 `MultiThreadedExecutor` 明确允许乱序执行、archetype 迭代不按稳定 ID（ext §1.3/§2.2）；ECS 组件列没有统一序列化/迁移路径（`16-veloren` 被否“未加载 NPC 常驻 ECS”的三条硬理由）；绑 `bevy_ecs 0.20.x` 会跟随 Bevy 约 4 个月破坏性节奏与 MSRV 抬升；SS14 查询仍是字典枚举（`EntityManager.Components.cs:2698`），ECS 不自动提速。
2. **Actor 模型作内核骨架（kay 式每实体邮箱）** — *最强论据*：`19-citybound` 用纯 Actor + 纯函数规划 diff + `KnownState` 增量交付了规划—交通—家庭市场完整玩法；`Temporal/Sleeper` 时间系统极短（`cb_time/src/actors/mod.rs:9`）；“对象字段只被自己的 handler 改”是天然事务边界。*为何不选*：同项目自证单线程（`cb_server/main.rs:79`、`:100`）、`static mut SYSTEM`（`cb_browser_ui/src/lib.rs:37`）、`global_broadcast` 无空间过滤、车流被塞回 `Lane.microtraffic.cars` 值数组（`cb_simulation/src/transport/microtraffic/mod.rs:248`）并否决“每车道一线程分片”；Actor 只留给未来联机/跨进程外围事务服务（规划、家庭、市场、会话）。
3. **编译期组件拼装 + 全量代码生成（Mindustry 式）** — *最强论据*：`12-mindustry` 用 48 个 `@Component` 经 `@EntityDef` 拼装，`EntityProcess` 生成实体/池化/分组（`annotations/.../EntityProcess.java:60`、`:346`），`EntityIO` 生成 `@SyncField` 插值与 revision 迁移（`EntityIO.java:47`、`:131`），运行时 AoS 内存/序列化最简单。*为何不选*：要求实体种类封闭且运行时不能加组件，生成物不可读，过早引入拖慢内容迭代；保留其“编译期确定布局 + 横切自动生成”的思想：首版用 serde 派生 + 少量 `#[derive(Validate)]/#[derive(ContentHash)]` 宏 + 类型登记簿宏，重复 ≥8–10 个变体或出现第 3 个同步表示时再局部生成。
4. **GPU 常驻权威 + 零拷贝（ALIEN 式）或混合回读（Sandspiel 式）** — *最强论据*：`24-alien` 用 CUDA–Vulkan 外部内存零拷贝把几何缓冲直接交给 Vulkan，58 次 kernel 启动并成一张 CUDA Graph，规模到 39K–259K 对象（文档自述）；`22-sands-of-rust` 的 BCA 四相位在 WebGL1 上每格独立、无写冲突；`21-sandspiel` 的 25 次 Jacobi GPU 流体在 CPU 上难同帧完成。*为何不选*：`24-alien` 随机来自主机 `rand()` 不可复现、每 tick ≥3 次主机同步、128 MiB 固定随机表、GC 因每步 D2H 被排除在图外；`22-sands-of-rust` 无 `readPixels`、无存档、规则上限约 255、CPU/GPU 相位已漂移；`21-sandspiel` 存档不保存 `winds/burns/rng/generation`，GPU 状态回读有格式/编码坑。主世界要求逐实体查询、存档、回放、Mod、联机预留，权威必须在 CPU；GPU 降为视觉层，独立小游戏才可另立 crate。
5. **把 `wb_render`/`wb_save` 挂成单链依赖（草案 02 §2 原箭头）** — *最强论据*：箭头直观，`wb_app → wb_render → wb_save → wb_sim → …` 看起来“上层全都能用”。*为何不选*：`wb_render` 只消费快照不需要序列化（`wb_render → wb_save` 无意义）；`wb_save` 若依赖 `wb_sim` 会把实现细节拉进存档层，无法独立做迁移与夹具；`wb_script` 若依赖 `wb_sim` 会突破沙箱与确定性边界。改为分层表 + `wb_api` 后，`wb_save`/`wb_render`/`wb_script`/`wb_net` 都只认契约，`wb_sim` 不依赖 IO/引擎/具体 VM。

## Consequences

- **收益**：① 内核可无头、可单测、可回放、可多局并存，`wb_headless` 与 `wb_app` 复用同一 `wb_sim`；② 列式 SoA 与固定槽位让迭代严格按稳定 ID、每列可独立序列化/位压缩、零分配计数分配器可直接接入；③ `wb_api` 单一契约让存档、渲染、脚本、网络、Mod 不碰内核内部类型，版本化边界清晰；④ CPU 权威 + GPU 视觉层保证“关掉 GPU 仍可正确存档/回放/基准”，GPU 视觉可重建、不阻塞服务器/无头模式；⑤ 每格 16 B 注册表与稀疏元素层把 1024²/2048² 内存钉死在 16 MiB/64 MiB 热层量级，四档预算有账可算；⑥ 视图层 Bevy ECS 只做可见实体映射与插值，避免把渲染节点当玩法状态（`23-thrive` 被否“Godot 场景树当玩法模拟”的教训）。
- **代价与已知上限**：① 放弃 ECS 的组件组合即兴表达力，跨领域共享状态要显式设计列/标记/事件，新实体类型要改列定义与登记簿（用登记簿/宏缓解）；② `wb_api` 只增不改意味着每次契约变更都要版本化与兼容测试；③ `wb_app` 必须维护“可见稳定 ID ↔ Bevy 实体”映射与插值，否则出现“逻辑对、画面错”；④ 默认档内存分项与四档预算为【推算】/初始设计值，待 `PERF_BUDGET.md` 与 `wb_headless bench` 实测修订；⑤ GPU 视觉层（若做视觉流体/粒子视觉）仍需处理上传带宽与回读格式（`22-sands-of-rust` 800×450 约 178 MB/帧 ≈ 10.7 GB/s@60fps 为【报告估算】；`24-alien` 132 MiB 随机表为【代码事实】）；⑥ `wb_render` 子 crate 拆分 `[待验证]`。
- **触发重访的信号**：① 实体类型 >50 种且字段各异，或系统 >200 且查询组合爆炸（做 hecs 在场实体子域对照）；② 单步 >4 ms 且 profiler 显示多列空读 ≥30%；③ 需要运行时动态组件/第三方系统挂接，或进入预测回滚；④ 规则层出现“GPU 原生才算得动”的玩法（单独 crate 立项，不污染主内核）；⑤ 热层 16 B 字段位耗尽或 `state+flags` 位不够（按 A-01 走注册表修订，不扩热层）。

## Verification

- 编译期断言 `core::mem::size_of::<TerrainBase>() == 16`、`align_of == 4` 与 `offset_of!` 表（〔R0:C-01/INV-01〕、GATE-01）；`wb_core` 单元测试覆盖 `Handle` 世代失效、压实后 `PermId` 不变、`Table` 删除/复用/回档。
- R0 GATE-02：13 active + 1 reserved；`cargo tree -p wb_sim` 无 `bevy/wb_net/wb_script/wb_mod/wb_narrative`；`wb_render` 无 `wb_sim/wb_save`；`wb_script` 不出现在任何依赖（保留名门禁）；`wb_api` 只依赖 `wb_core` 且无引擎依赖。
- 负向测试：`wb_sim` 测试编译期禁止 `&mut World` 进入并行闭包（类型/评审门禁）；后台线程不得调用渲染上传（关闭 GPU 路径的 headless 测试全过）。
- 存档/回放：`wb_headless replay --compare-threads 1,8`；读档重建前后 `StateHash` 一致；`wb_save` 只消费 `SnapshotView`（不 `use wb_sim::*`）；关闭 `wb_world::elem` 的 GPU 视觉测试后仍可存档/回放。
- 内存/性能：`wb_headless bench --profile all` 的 `mem_mib{peak,steady}`、`save_bytes`、`active_chunks`、`alloc_per_step` 进入基线 JSON；R0 GATE-09/10/11：默认档 P95≤4/P99≤8 ms、稳态内存 ≤512 MiB、存档 ≤8 MiB（未实测前按 `[待实测 GAP-P18/P13]`，预算数字以〔R0:C-04〕与 `PERF_BUDGET.md` v1.1 为准）。
- 量级证据：EV-P14（【原型实测·开发机】`[原型未迁移]`）10 万实体 SoA 存档 5.34 MiB、手写编/解 1.22/1.38 ms、FNV-1a 5.52 ms；1024² 热层 16 B/格 = 16 MiB、块缓存 16 KiB/块见〔R0:C-01/K-04、C-04/MEM-02〕。
