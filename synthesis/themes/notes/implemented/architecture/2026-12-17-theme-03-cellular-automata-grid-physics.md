# Agent Note: 专题 03 推荐技术路线：CPU 顺序确定型元素覆盖层 + 数据化反应表 + 活跃块分频

Status: implemented

## Problem

《新世界盒》已锁定 1024² 瓦片（1 格 = 4 m）、10 tick/s、单步 4 ms、16 B/格基础预算与单线程确定性模拟内核（`02-技术栈与架构.md`、`13-性能工程与基准.md`）。04 章只覆盖火、水、温度、湿度、季节这些“世界事实”，但缺少对**可流动/可扩散/可反应物质**（熔岩、油、酸、毒气、烟、蒸汽、沙/泥、灰、冰、魔力/腐化）的统一承载与规则；同时项目群在“元胞物理”上存在 CPU 顺序 CA、GPU 块 CA、GPU SPH、粗格空气场、瓦片级大气、房间级大气等多条互斥路线（`CONFLICT_PRESCAN.md` G05、G15），必须选定一条既满足确定性/存档/Mod，又能在 4 ms 预算内落地的路线，并明确与 04 章的边界。

## Decision

**首版（M1–M3）采用 CPU 单线程顺序确定型元素覆盖层 + 数据化反应表 + 活跃块分频；连续场用读旧写新双缓冲；粗格空气/压力场列为 Phase 2 可选；GPU 只做视觉层、不做权威。** 具体决策如下：

1. **粒度**：元素格 = 1 瓦片（4 m），不做像素子格；落沙像素模拟不作为主玩法（如市场需要，作为独立小游戏模式、独立 crate/存档）。
2. **存储**：新增 `wb_world::elem`，按区块稀疏分配 `ElemChunk`（32×32 格 × 4 B = 4 KiB/块：`kind [u8;1024] + aux [u8;1024] + temp_cx10 [i16;1024]`，`size_of == 4096`，按 R0 v0.3.1 `C-01/W-02`）；另配每块瞬态 `moved: [u64; 16]`（128 B/块，每 tick 重建、不入档、不入每格预算）与非空 `present: [u64; 16]` 位图。不触碰 16 B/格基础预算；1024² 全活跃最坏 4 MiB，典型 < 0.2 MiB。依据：`21-sandspiel:crate/src/lib.rs:28-36` 的 4 字节 `Cell` 与 `20-powder-toy:src/simulation/Simulation.cpp:2292-2409` 的固定顺序粒子循环。
3. **阶段**：每 tick 固定 `Transition → React → Move`；元素层只处理“覆盖物质”，火仍由 04 章 `Burns`（每 tick）、水仍由 04 章 `water` 水深（每 10 tick）管理，元素层通过反应表与 `Burns`/`HeatSources`/`water` 交互。依据：`20-powder-toy:src/simulation/Simulation.cpp:3727-3758` 的固定阶段顺序与 `:2411-2506` 的“相变先于元素逻辑”。
4. **规则**：元素表 + 四阈值通用相变（低/高压、低/高温）+ 数据化反应表 `{a, b, cond, product, prob, conserve}`，按 `a` 建索引；概率用整数 `num/den` 门；禁止跨元素硬编码网（反面：`20-powder-toy:src/simulation/elements/FIRE.cpp:304-318`）。随机来自 `hash(world_seed, SystemId::ELEM, cell_idx, tick, salt)` 或入档 PRNG，禁止 `Math.random()`/`thread_rng()`（反面：`21-sandspiel` `lib.rs:42`、`species.rs:905,1024,1158`）。
5. **移动**：粉末/液体/气体按元素表系数；速度按尺度换算成每 tick 概率 `p = v(m/s) × 0.1 / 4 = v/40`（水 2 m/s → 1/20，熔岩 0.5 m/s → 1/80，烟 3 m/s → 1/13），避免 4 m 瓦片上出现 40 m/s 洪水；液体水平铺展半径 ≤ 4 格。
6. **调度**：沿用 04 章活跃/半活跃/休眠三档：活跃块每 tick、半活跃块每 4 tick、休眠块不更新；单步超 3 ms 保存游标下 tick 续跑（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640` 的跨帧状态机）。预算目标：活跃元素块 ≤ 64、非空格 ≤ 20%，`present` 位图 + 16×16 子块两级跳过；全图事件（全图着火/洪水）用 04 章解析式/稀疏表兜底，不要求逐格 CA 跑满全图。
7. **连续场**：MVP 不做逐格热扩散（04 章已有 `temp` + 解析式 + `HeatSources`）；Phase 2 可选 64×64 粗格空气/压力场（16×16 瓦片 = 64 m 粗格，4 float/格 = 64 KiB，双缓冲 128 KiB，每 2 tick 一次 TPT 五段式：边界松弛→散度→压力→梯度→平滑/远距平流/涡量），以及活跃块 4 邻双缓冲热扩散（每 4 tick，系数 ≤ 0.25）。依据：`20-powder-toy:src/simulation/Air.cpp:260-330`、`02-gaia-maker:src/planet/heat_transfer.rs:50-102`。
8. **GPU 边界**：权威状态只在 CPU；GPU 仅做烟/光/热浪等视觉层，接口为每格定长字节；若做独立落沙模式，用 WebGPU compute + 整数纹理/storage buffer + 乒乓 FBO，CPU 参考实现与 GPU 共享同一份规则/相位定义（反面：`22-sands-of-rust:src/field.rs:40-61` 与 `shaders/compute.frag:72-122` 已漂移）。
9. **存档/测试**：元素层作为独立存档分区（版本号 + 稀疏块存在位图）；`wb_headless` 固定种子 2000 tick 两次、单线程 vs 8 线程状态哈希一致；元素守恒断言与反应表黄金用例；参考 `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-30` 的快照/差分思想与 `02-技术栈与架构.md:194` 的 CI 回放门禁。

**适用边界**：适用于 512²–2048² 瓦片、10–30 种元素、要求确定性/回放/Mod 的单机与“单权威主机”多人；不适用于“百万级粒子/软体/纯视觉流体”（那属于 GPU 独立层，见备选 1）与“瓦片级气密大气”（基地/地下城子玩法可另起房间级或瓦片级模型，见备选 3）。

**与 04 章的接口**：`elem` 只读 `Chunk.temp`、`Chunk.water`、`Chunk.state`（火/冰位）与稀疏 `Burns`/`HeatSources`；写回仅通过 `HeatSources`（熔岩/火）、`water`（蒸汽/冻结）、`Burns`（点燃）三个受控接口，禁止元素层直接改 `biome/veg/owner`。

## Alternatives considered

**备选 1：GPU 块元胞自动机（BCA）/全 GPU 粒子（`22-sands-of-rust`、`24-alien`、`21-sandspiel` GPU 流体）。**
最强论据：BCA 的 2×2 块整体变换 + 四相位步进网格天然消除写冲突、块间不重叠、无需双缓冲与顺序裁决，能在 WebGL1 片元着色器上每格独立并行（`22-sands-of-rust:shaders/compute.frag:46-122`）；`24-alien` 用全 GPU SPH + 指针数组 + CUDA Graph 把规模推到数十万对象/数百万粒子（`24-alien:source/Engine/Impl/SimulationKernelsService.cu:83-105`），CPU 方案在数量级上不可比；`21-sandspiel` 的 GPU 流体用 25 次 Jacobi 压力迭代得到可信的烟/压力/风（`21-sandspiel:js/fluid.js:544-868`）。否定理由：① 表达力受限——BCA 只能表达整块守恒变换，WebGL1 常量循环上界 512 使规则上限约 255 条（`22-sands-of-rust:shaders/compute.frag:189-226`），浮点相等匹配依赖精度，跨 GPU/驱动不保证一致（`reports/22-sands-of-rust/REPORT.md:552-555`）；② 状态难存档/难查询——`22` 无 `readPixels`、无存档，`24-alien` 随机来自主机 `rand()` 不可复现（`reports/24-alien/SUMMARY.md`）；③ 与 02 章“单线程确定性内核 + 稳定 ID + 状态校验和”的锁定约束冲突；④ 本作元素是玩法层（与火/水/生物/文明交互），不是纯视觉。故只把 GPU 保留为视觉层与独立小游戏模式。

**备选 2：沿用 04 章，不新增元素层（只在 `Burns`/`water`/`temp` 上打补丁）。**
最强论据：改动最小，零新增内存与调度；04 章已覆盖火、水、温度、湿度、季节，且 `Burns: BTreeMap<Cell, Burn>` 与 `HeatSources` 已能表达“稀疏事件”；WorldBox 式玩法核心是生物/文明/历史，不是物理沙盒。否定理由：① 熔岩、油、酸、毒气、烟、蒸汽、沙/泥、冰、魔力/腐化等“可流动/可扩散/可反应物质”没有统一承载，每加一种就要在 04 章加字段或特判，会重演 TPT 的跨元素硬编码网（`reports/20-powder-toy/REPORT.md:952`）；② 04 章 16 B/格预算已满，继续加字段会破坏预算或迫使改 `Chunk` 布局；③ 稀疏元素覆盖层把成本与“活跃物质”而非“地图面积”绑定，M1 仅 4 KiB/活跃块，代价可控；④ Mod 需要稳定的元素/反应表契约。故保留 04 章为权威世界事实，新增独立元素层作为“覆盖物质”扩展。

**备选 3：瓦片级/房间级大气（`14-space-station-14` LINDA + Monstermos、`10-project-porcupine` 房间泛洪）。**
最强论据：瓦片级 `GasMixture`（摩尔数组 + 体积 + 温度）有真实分压、气密、火焰热点与数据驱动反应原型（`14-space-station-14:Content.Shared/Atmos/GasMixture.cs:18-56`），是最“物理正确”的气体模型；房间级模型用 BFS 泛洪识别房间、房间对稀疏矩阵传热（`10-project-porcupine:Assets/Scripts/Models/Area/RoomManager.cs:456-475`），成本与房间数相关、适合基地/地下城玩法。否定理由：① SS14 大气约 9,000 行系统、15 TPS + 3 ms/帧预算，且 `Archive` 每瓦片 `new GasMixture` 占其 1/5 耗时（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117-127`），对 1024² 主世界成本与复杂度都过高；② Porcupine 的实现有房间拆分分气重复叠加、多组分搬运造气、温度矩阵对角错位、传热不守恒等实锤缺陷（`reports/10-project-porcupine/DEEP_DIVE_gas_temp_power_lua_SUMMARY.md:13-24`）；③ 本作主世界是露天上帝视角，不需要气密与分压；④ 真要做“基地/地下城”，应作为子玩法在局部区域引入并修正上述缺陷，而不是替换主世界模型。故列为 Nice（N2）。

**备选 4：纯脚本/数据驱动的可编程元素（`20-powder-toy` Lua 覆盖、`13-widelands` Lua 生产 DSL）。**
最强论据：扩展性最强，Mod 作者可自定义元素与反应，无需改引擎（`20-powder-toy:LuaElements.cpp:403-470`）。否定理由：热路径进脚本 VM 的性能与安全不可控；`13-widelands` 的做法是“数据定义 Lua / 行为解释 C++”，热点不进 VM。故只保留低频脚本钩子（N4），规则主体用 Rust + RON 数据表。

## Consequences

**收益**
- 与 02/04 章已锁定约束完全对齐：不触碰 16 B/格预算；元素层最坏 4 MiB、典型 < 0.2 MiB；成本由活跃块数决定，可在 4 ms 预算内通过“活跃块 ≤ 64 + 位图跳过”达成。
- 确定性、可回放、可存档、可 Mod 一次到位：固定阶段顺序 + 位置哈希随机 + 稀疏分区存档 + 数据表加载期校验。
- 元素/反应表与 04 章解耦：新增元素主要改 RON 表与少量 Rust 枚举，不再重演 TPT 的跨文件硬编码。
- 为 Phase 2 留好接口：粗格空气场（64×64，128 KiB）与活跃块热扩散都是“读旧写新双缓冲”，不影响元素层语义与存档格式。

**代价与已知上限**
- 性能上限受单线程限制：活跃元素块 > 64 或非空率 > 20% 时逼近 4 ms；全图事件（全图着火/洪水）必须走 04 章解析式/稀疏表兜底，逐格 CA 跑满全图会到 17–52 ms/步（估算，需 `wb_headless bench` 实测）。
- 空间粒度粗（4 m/格）：无法表现“沙粒级”落沙美感；液体铺展半径、气体扩散速度都需按尺度换算并调参。
- MVP 没有逐格热扩散与压力场：熔岩烤热周围、蒸汽爆炸、烟受风等效果要等 Phase 2；火借风势在 MVP 只能用 04 章主风向偏置近似。
- 元素层与 04 章 `Burns`/`water` 的双向接口需要严格纪律（只允许三个受控写入口），否则会出现“火/水两套账”。
- 若未来做“基地/地下城”子玩法，房间级/瓦片级大气需要另立模型，不能直接复用本元素层的“覆盖物质”语义。

**触发重访的信号**
- `wb_headless bench` 显示 64 活跃元素块在默认档单步 > 3 ms，或 100× 模式下元素层占比 > 30% → 引入 16×16 子块位图、分帧游标或把部分规则迁到后台预算线程（只读发布）。
- 玩家反馈“火/水/熔岩/毒气不够真实”（需要热扩散、压力、风场）→ 启动 Phase 2 粗格空气场与热扩散（S1/S2）。
- 需要瓦片级气密/分压（基地/地下城玩法立项）→ 启动 N2，并先修正 Porcupine 的拆分/守恒缺陷。
- 需要“落沙像素”作为卖点 → 启动 N3 独立模式（WebGPU compute + 整数纹理），与主世界存档隔离。
- 跨版本/Mod 导致元素表/反应表不兼容 → 引入表版本号 + 迁移链（参考 `12-mindustry` revision JSON 与 `20-powder-toy` 快照差分思想），并把 `content_hash` 写入存档。
