# 专题 10 附录：生态进化与人工生命——补充锚点、压力全表与自研规格

> 配套主文：`synthesis/themes/10-evolution-artificial-life.md`（本附录为增补，不重复主文）。锚点分组与主文一致；标注“转引”者为引用各项目 REPORT/DEEP_DIVE 中已逐行核对的锚点，本专题未逐行复读；`[综合推断]` 为面向《新世界盒》的建议。

## A. 补充证据锚点（30 条）

### A.1 23-thrive（转引 DEEP_DIVE，9 条）

1. `23-thrive:src/auto-evo/AutoEvoRun.cs:449-503` — `GatherInfo`：`GenerateMiche`（共享缓存、不可并发）→ `ModifyExistingSpecies`（每 Patch 独立缓存、可并发）→ `MigrateSpecies`（只读树 dry 插入）→ 顺序步骤 `CalculatePopulation`/`RegisterNewSpecies`/玩家钳制/`RemoveInvalidMigrations`。
2. `23-thrive:src/auto-evo/steps/MigrateSpecies.cs:41-156` — 玩家物种跳过；`MoveAttemptsPerSpecies=8`；源人口 `<50` 不迁；先试空邻居后试非空邻居；`moveAmount = random.Next(pop*0.1, pop*0.4)`；同一目标 Patch 一次只收一个来源。
3. `23-thrive:src/auto-evo/mutations/CommonMutationFunctions.cs:402-437` — `SelectCandidateIndices`：O(k²) 时间、O(k) 栈、零堆分配的无放回抽样（用于 `RemoveOrganelle`）。
4. `23-thrive:src/auto-evo/mutations/CommonMutationFunctions.cs:475-570` — `GetRealisticPosition`：六边形缓存 + 器官索引洗牌 + 逐圈 `radius=1..3` 找空位；不行返回 null（不视为致命错误）。
5. `23-thrive:src/auto-evo/selection_pressure/CompoundCloudPressure.cs:103-179` — 云压力：`speed^0.6 + (pow(storage+1,0.8)-1)/0.8`、昼夜/活动/专注/化学感受器/行为修正、ATP 自足因子 `min(compoundATP / TotalConsumption, 1)`。
6. `23-thrive:src/auto-evo/selection_pressure/ChunkCompoundPressure.cs:107-148` — 块压力：`GetEnergy = pow(amount, AUTO_EVO_CHUNK_AMOUNT_NERF) * Density * 9e7`（nerf 0.01 防大块超模）。
7. `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:361-400` — `PruneMutations`：按压力栈判定“破坏硬门槛/填新门槛/相对分”，`combined>=0` 保留。
8. `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:735-801` — `MutationSorter`：先比 `strength`（压力栈加权原始分）再比剩余 MP；`GetTopMutations` 取前 N + `AddRandomMutations` 补足。
9. `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:671-700` — `AttemptBecomingMulticellular`：玩家物种不生成；拥有 Binding Feature 即可尝试，克隆多细胞版并以 `trueParent` 继续突变。

### A.2 24-alien（转引 DEEP_DIVE，7 条）

10. `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83-233` — 约 50 个内核固定顺序；`FullSpeed` 类 CUDA Graph 捕获与缓存；GC 在图外（`:231-232`）。
11. `24-alien:source/Engine/Impl/Kernels/GarbageCollectorKernels.cu:15-57,186-322` — 每 tick 指针数组前缀压缩；堆占用 >50% 整堆拷贝 + 旧对象 `tempValue1` 偏移重映射；14 个 kernel。
12. `24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:38-73` — 哈希桶 + 40B `LightObject` 镜像；链长上限 10（超限对象不入网）。
13. `24-alien:source/Engine/Impl/Kernels/Entities.cuh:664-791` — `Object`/`Cell`/`Creature` 布局；`Object` 32B 对齐注释；`NeuralNet` 约 300B/细胞。
14. `24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:111-203,2430-2574` — 十余类变异 + 元突变（`applyMetaMutations`，sigma 默认全 0 需用户开启）。
15. `24-alien:source/Engine/Impl/SimulationCudaFacade.cu:545-602` — 预览世界复用同一 `SimulationData` 与内核（`PreviewCapacityTO` 7 值对 8 字段的初始化缺口见 DEEP_DIVE §8）。
16. `24-alien:source/Engine/Impl/Kernels/GarbageCollectorKernelsService.cu:27-29` — 每 tick `cudaDeviceSynchronize()` + D2H 读 GC 布尔量（同步墙与不可入图根因）。

### A.3 05-stella-dei / 04-songs-of-foss / 26-worldengine（转引 DEEP_DIVE 摘要/正文，8 条）

17. `05-stella-dei:src/simulation/planet.zig:801-822` — Stefan-Boltzmann 辐射 + 粗糙温室项（`h2o*4+co2*40`）；DEEP_DIVE 指出面密度未把 10⁹ kg 换成 kg 导致温室量级偏低。
18. `05-stella-dei:src/simulation/planet.zig:1240` — Tetens 饱和蒸气压（comptime 查表）。
19. `05-stella-dei:src/simulation/planet.zig:1570-1629` — 模拟阶段/`lifeformsLock` 遍历与生命更新调用链（DEEP_DIVE 推断重入死锁点）。
20. `04-songs-of-foss:sote/libsote/world-generator.lua:171-227` — `gen_phase_02` 固定阶段顺序（岩性→气候→水体→母质/冰川→湖泊→河流→火山灰/沙丘/基岩缓冲/泥沙/冲积→重算水流）。
21. `04-songs-of-foss:sote/game/climate/climate-simulation.lua:35-275` — 256×256 粗格气候合成与常量（Hadley/ITCZ/地中海/雨影²）。
22. `04-songs-of-foss:sote/game/climate/utils.lua:124-196` — 双线性采样 + 4.3℃/km 递减（粗格→tile）。
23. `26-worldengine:worldengine/simulations/temperature.py:57-95` — `T=(lat·12+n)/13/d²`，山线以上每单位降 1/30。
24. `26-worldengine:worldengine/simulations/precipitation.py:31-109` — 6 octave simplex × 温度 gamma 曲线（γ=1.25、o=0.2），归一化到 [-1,1]；无雨影/风带/水汽。

### A.4 02-gaia-maker / 01-ashfolk / 37-procgen-links（已抽样复核，6 条）

25. `02-gaia-maker:src/planet/sim.rs:96-97` — `Sim::new` 的 `rng: misc::get_rng()`（不入档的随机源）。
26. `02-gaia-maker:src/planet/misc.rs:118-121` — `ConstantDist::sample` 写成 `(mean-d)..=(mean-d)`（退化区间，REPORT 已列）。
27. `02-gaia-maker:src/planet/new.rs:81-117` — 开局按 `cycles_before_start`（如 150）循环 `planet.advance` 预热后重置周期与统计。
28. `02-gaia-maker:src/planet/animal.rs:212-260` — `calc_cap`（生物量/肥力上限、温度与氧气梯形适宜度、settlement 影响）。
29. `01-ashfolk:src/simulation/nature/succession.ts:147-256` — 恢复预算 `visitBudget += days*recovering.size*2*pace`；先灌木后树；`scorch` 阈值与种子来源判定。
30. `37-procgen-links:reports/37-procgen-links/external/_extracted/50.md:96-130` — davidar 流功率侵蚀 `elevation -= 0.05*water^0.8*slope^2`（8 邻域）与 MSLP/温度/科里奥利风公式（外部资料，未独立验证）。

## B. Miche 选择压力全表（23-thrive，转引 DEEP_DIVE §2.4–§2.5 并回读 `AutoEvoGlobalCache.cs:48-109`）

| 压力类 | 权重 | 类型/能量 | 挂树条件 | 要点 |
|---|---:|---|---|---|
| `RootPressure` | 1 | 恒 1/0 | 根 | 无意义占位 |
| `MetabolicStabilityPressure` | 10 | 阈值/0 | 常驻 | `FinalBalance>0→1`；仅静止为正 →`1-Activity/400`；否则 0；阈值压力 |
| `GeneralAvoidPredationSelectionPressure` | 1 | 非阈值/0 | 常驻 | 对全 Patch 捕食者求 `3-p`(p≤1) 或 `1/p`(p>1) |
| `EnergyConsumptionPressure` | 0.4 | 非阈值/0 | 常驻 | `1/(consumption*bindingModifier)`；行为权重 inactivity/focus/fear/aggression |
| `EnvironmentalTolerancePressure` | 3 | 非阈值/0 | 常驻 | 温度/压力/氧气/盐度四项耐受平均 |
| `ReproductionCompoundPressure` | 0.03 | 非阈值/0 | 磷酸、氨各一 | `speed^0.6+(pow(storage+1,0.8)-1)*1.25`；块/云/行为/昼夜修正；除以繁殖成本 |
| `CompoundCloudPressure` | 1.0 | 叶/`Density*Amount*2400` | 环境有该云 | 采集效率评分 + ATP 自足 `min(compoundATP/TotalConsumption,1)` |
| `ChunkCompoundPressure` | 2.0（多数）、1.0（辐射） | 叶/`pow(Amount,0.01)*Density*9e7` | 环境有该块 | 需能吞噬；吞噬能力越强越吃得到（否则 ×0.2 泄漏） |
| `CompoundConversionEfficiencyPressure` | 1.5（多数）、0.45（次级）、1.0（辐射） | 非阈值/0 | 各化合物分支根 | 转化效率作为分支准入 |
| `EnvironmentalCompoundPressure` | 2.0 | 叶/`Ambient*20000`（光）、`*100`（温） | 光照≥0.25 或 温度>60 且非 LAWK | `min(amountCreated/TotalConsumption,1)` |
| `MaintainCompoundPressure` | 1.5 | 阈值/0 | 葡萄糖维持 | `min(created/used,1)`（用自供给需求） |
| `PredatorRoot` | 2.0 | 阈值/0 | 本 Patch 细胞物种>1 | `Aggression==0→0`；葡萄糖→ATP 覆盖消耗 →1/0.5/0 |
| `PredationEffectivenessPressure` | 8.0 | 叶/`猎物人口*目标因子*0.1` | 每猎物一个 | 显式禁止循环捕食（反向分更高则 0） |
| `EndosymbiosisPressure` | 1.0 | 叶/`宿主人口*目标因子` | 玩家内共生 | 仅内共生体得 1 |
| `TemperatureSessilityPressure` | 1.0 | 阈值/0 | 温度分支 | `Activity/400` |
| `AvoidPredationSelectionPressure` | — | — | 未实例化 | 旧式单捕食者版本（仅存档/UI 引用） |
| `NoOpPressure` | 1 | 0/0 | 未实例化 | UI 占位 |

**公式要点**：所有叶能量最后都除以物种的 `Species.TotalReproductionCost[compound] * AUTO_EVO_REPRODUCTION_COMPOUND_COST_WEAKENING_MODIFIER`（`ReproductionCompoundPressure.cs:69-244`，转引）或直接由 `GetEnergy` 给出（云/块/环境/捕食/内共生）；“行为”5 维（0–400）从不直接加进总分，而是以幂次（0.4/0.5/1.2/1.5）影响采集效率、能耗与捕食意愿——这样玩家在局内调行为基因会真实改变生态位排序。`[综合推断]` 自研若要缩减压力数，建议保留：代谢稳定（阈值）、耐受、能量消耗、2 个资源叶（植物/动物或陆/水）、1 个天敌/捕食、1 个繁殖成本，共 7 个。

## C. 稳定性、单位与数值注意清单

| 主题 | 典型事故/风险 | 自研要求 `[综合推断]` |
|---|---|---|
| 能量与人口 | `energy/individualCost` 在 cost→0 时爆表；`StrictNicheCompetition` 平方放大优势 | `cost = max(cost_min, …)`；`pop` 截断到区域上限；平方项默认关闭 |
| 热带/温度 | 05-stella-dei 的 10⁹ kg 面密度未换算、T 可低于 0 K；`Te` 在 `warmest≈coldest` 时分母膨胀 | 字段名带单位；`clamp(T, 0, 6000)`；`Te` 分母加 `+8`（04 公式）并钳制 |
| 水循环 | 蒸发无速率限制→RH=1 又满足降水阈→同 tick 自锁（05 DEEP_DIVE） | 蒸发/降水互斥或半隐式；`RH` 阈值（0.95）与蒸发上限解耦 |
| 并发扩散 | `newTemp[neighbour] +=` 写-写竞争（05 `planet.zig:786-796`）；12-mindustry 主线程读/后台写 | owner-computes 或块内私有缓冲 + 串行归约；后台结果只读发布 |
| GPU 数值 | `pattern == nh` 浮点相等（22）；WebGL1 规则 255 上限；f32 `timeStep mod 4` 尾数失真 | 整数 ID 纹理/storage buffer；相位用 `u32 & 3`；空块剪枝 |
| 随机 | ALIEN `atomicAdd` 表、sandspiel `Math.random`、gaia `thread_rng` | `hash(seed, purpose, gen, region, species, sub)`；禁全局随机 |
| 物种增长 | 每变体新种/每代全量崩塌；`newSpecies` 未限总量 | `VariantId` 为主；`SpeciesId` 跨档才新建；全局/区域物种上限 + 灭绝回收 |
| 存档 | RNG/派生表/生态位树缓存/世代号缺失 | 存 `worldSeed`、`generation`、变体表、区域生态与效果队列；树可重建则只存摘要 |
| LOD 与相机 | 06-rim-rs 用相机缩放决定 `update_rate`（视野内 1–5 / 视野外 15 tick）；若照搬，LOD 随镜头变化、回放/联机不可锁定（违反 §C-03/D-02） | 档位由持久模拟状态分区 `Loaded/Settled/Periphery/Background` 决定（逻辑规则/存档），入档、回放锁定；相机只影响渲染 LOD 与插值；错峰用派生种子相位，概率门配累计 dt |

## D. 面向《新世界盒》的 Auto-Evo-lite 规格 `[综合推断]`

### D.1 确定性随机派生

```text
u64 derive(worldSeed, purpose, a, b, c) =
    xxhash64( le64(worldSeed) || le32(purpose) || le64(a) || le64(b) || le64(c) )   // 约 32B
// purpose 枚举（每加一个用途需登记，避免改动旧序列）：
//   AutoEvo.Ecology = 1, AutoEvo.Mutation = 2, AutoEvo.Migration = 3, AutoEvo.Naming = 4,
//   Succession.Target = 5, Fauna.Spawn = 6, Biome.Transition = 7, ...
// 每代进入: regionSeed = derive(worldSeed, AutoEvo.Ecology, generation, regionId, 0)
// 每物种:   speciesSeed = derive(worldSeed, AutoEvo.Mutation, generation, regionId, variantId)
```

### D.2 单区域 Auto-Evo 步骤（每代）

```
1. build_niche_tree(region):
     节点=[MetabolicStability(10) → EnergyConsumption(0.4) → Tolerance(3) → Resource_1(叶, 能量=NPP_草/叶)
           → Resource_2(叶, 能量=NPP_肉/鱼) → PredatorRoot(2.0) → Predation(每猎物, 8.0)
           …按区域群系/资源存在与否裁剪]
2. for each variant in region.stocks: insert_species(tree, variant)      // 硬约束 + 相对分
3. for each variant (非玩家保护): generate_mutations(max=20, depth≤3, MP=100×difficulty)
4. test mutations: insert into scratch tree; keep those still occupying a leaf & est_pop>5
5. allocate_energy_by_leaf; pop = floor(energy / individualCost)
     if !occupant_anywhere && !protected: pop=0
     if pop < 5: pop=0; mark_extinct(reason="viable_threshold")
6. migration: 每物种尝试 ≤8 次，邻近区域；moveAmount ∈ [0.1,0.4]×pop；需目标区域 dry 插入成功
7. species formation:
     best mutant of extinct parent (same SpeciesId) → in-place 继承（Generation+1）
     cross-band (食性/栖息地/体型跨档，或累计进化分 ≥ 阈值) → 新建 SpeciesId / VariantId
     else → VariantId（父 SpeciesId），受全局 Variant 上限约束
8. register_extinct_or_new(); apply_to_region_stocks(); log event to Chronicle:
     "区域 R 出现了新变体 V（由 S 经过 N 代演化）；区域 Q 的 X 灭绝（原因：承载力/被捕食/气候）"
9. state_hash = hash(sorted(stocks), generation, regionId)   // 写入存档与 CI 金样
```

### D.3 成本估算 `[综合推断]`（以 `prototype-results.md` / `PERF_BUDGET.md` 原型实测校准）

- 假设 128 个生态区、每区 8 个变体、树 12 节点、每变体 20 候选、每候选评估 12×(资源+捕食) 次：单代约 128×8×20×12×6 ≈ 1.5M 次标量评估；Rust 下约 5–20ms/区级批；按 5ms 步切分即 4–8 步/代，可由后台 `Job` 在 1–2 帧内摊完，对 10Hz 主循环无感。
- 若 1024² 地图按 64×64 区域 ≈ 256 区，仍 < 5M 次/代；每 1 游戏年一次即几乎没有实时压力。真正昂贵的是“每刻/每日全量重算”（应禁止）。
- **原型实测校准（2026-12-17，`synthesis/blueprint/prototype-results.md`、`PERF_BUDGET.md` EV-P01…P16 / GAP-P01…P20）**：sim-core 串行 CA 1024² 1.79 ms/tick、2048² 7.74 ms/tick（【原型实测·开发机】；2048² 全量已占 8 ms 预算 97%，故 2048² 必须“活跃块 + 远区积分”）；1024² 脏块跳过动态 0.408 ms、静止 2.1 µs；空间哈希查询 1.03–1.11 µs/次；流场 256² 建场 1.96 ms、回溯 0.5–0.8 µs（EV-P12）；100 万条实体调度全量 0.705 ms/tick、相位分组 0.103 ms/tick（EV-P15，约 6.3×）；10 万实体存档 5.34 MiB 编/解 1.22/1.38 ms（EV-P14）。据此：Auto-Evo-lite 的“每区域每代一次、后台 5–20ms/步”在 10Hz（100 ms/tick）主循环下预算成立，但必须像 CA 一样用“脏区域（dirty）+ 活跃集”跳过未变区域，并让代际 Job 与慢层 A/B 共享相位分组（否则 100 万级调度退化为 0.705 ms 全量扫描）。
- **脚本扩展参考（script-bench，`prototype-results.md` §script-bench，原型 `prototype/script-bench/`）**：同一整数 think 单次调用 Rhai ≈16–18 µs、wasmi ≈0.42 µs、wasmtime ≈0.13–0.15 µs；批量/tick N=100/1000/4000 时 Rhai 1.66/16.78/73.50 ms（占 4 ms 42%/419%/1837%）、wasmi 0.049/0.445/1.474 ms、wasmtime 0.0118/0.123/0.573 ms；200 实体 rate=10 时 Rhai 0.33 ms/tick。若未来以 `wb_script` 扩展物种行为，Rhai 只宜做 ≤~20 次/tick 的点缀，规模化须 wasm（wasmi 默认 / wasmtime 加速）且每实体 64 B 状态区共享实例。注：`PERF_BUDGET.md` 成稿早于 script-bench 出数，其状态声明仍写“script-bench 不存在”并把 EV-P25…P28 预留；本节以 `prototype-results.md` 的实测为准，待 PERF_BUDGET 下次更新回填。
- **未验证边界**：上述为开发机（i7-12700H，约 50% 背景负载，3 次中位）实测；生态位树 / Auto-Evo-lite 本身的耗时仍是 `[综合推断]`，需在 `wb_headless bench` 中按 `PERF_BUDGET.md` EV-P29…P39 号段补测；render-demo 尚未出数（EV-P17…P24 预留）。

## E. 迁移检查清单（给实现者）

1. 是否把“演化/生态”与“局内实体”分成两本账？是否有 `ExternalEffect` 合并步骤与合并上限？
2. 每个随机调用是否都能对应到 `(worldSeed, purpose, generation, region, species, sub)`？CI 是否有“金种子跑 100 代 → 状态哈希一致”？
3. Auto-Evo 是否后台步骤化、可取消、有进度与单步超时告警？是否禁止在主线程同步跑完整代？
4. 物种形成是否默认就地继承？是否有物种/变体上限与灭绝回收？玩家物种是否有不灭绝保护？
5. 生态位树/能量分配是否可在 UI 里解释（每个叶的 energy/score/占用者/灭绝原因）？
6. 植被/承载力/群系是否只走慢层？改地形后是否只做局部失效重算而不是全图重跑？
7. 食物网是否闭环（植物→食草→食肉/分解者）？是否记录“能量缺口/灭绝原因”到编年史？
8. 存档是否包含：种子与派生表版本、generation、变体表、区域生态（或可重建的摘要）、ExternalEffect 队列、事件史（精英个体）？是否通过版本迁移与原子写测试？
9. 如果使用 GPU：是否只做视觉物理层/独立模式？规则与相位是否单一真源？GPU RNG 是否位置/ID 哈希？是否禁用了每 tick 主机回读与图内条件分支？
10. 是否提供无头基准（N 区域×M 变体×K 代）并纳入 CI，以验证“新增一个压力/资源不使耗时指数上升”？
