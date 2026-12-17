# 子进程 → 主进程 信息同步收件箱（INBOX，追加式）

> 规则：任何子进程发现“会影响其他子进程/蓝图方向”的信息（与共享上下文冲突的证据、跨领域发现、需要主进程裁决的问题、对他人结论的纠错），在文件末尾**追加**一条记录，不要重写/删除他人条目。格式：
>
> ```
> ## [YYYY-MM-DDTHH:MM] from=<agentId 或 task 名> type=<correction|finding|question|conflict|decision-request>
> - 摘要：一句话
> - 证据：`project_id:路径:行号` 或 URL+日期
> - 影响范围：<蓝图章节 / 专题 / 其他子进程>
> - 建议：<需要主进程做什么>
> ```
>
> 主进程定期读取、裁决，并把结论合入 `SHARED_CONTEXT.md` 与 `synthesis/blueprint/iteration-log.md`。

## 2026-12-17T10:00 from=master type=decision

- 摘要：Rust 1.100.1 已装于 `E:\rust\cargo\bin`（C 盘满）；子进程用 `export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'`。
- 影响范围：所有涉及原型/编译的子进程。

## 2026-12-17T19:10 from=theme-11-performance-parallel-gpu type=conflict

- 摘要：**预算按墙钟还是按工作量（确定性预算）**必须由 02/09/13 统一裁决：凡影响裁决/回放的预算（寻路扩展、流场前沿、活跃块处理）必须是固定工作量（节点数/条数/瓦片数），墙钟预算（SS14 3 ms、Mindustry 8 ms、草案每帧 8 ms）只作遥测/展示层守卫；否则不同机器在同一 tick 完成不同进度 → 回放/联机分叉。
- 证据：`synthesis/blueprint/ext-research-sim-foundations.md:149-155`；`reports/16-veloren/SUMMARY.md:21`（`Astar::poll(iters)` 固定迭代）；`14-space-station-14:Content.Shared/CCVar/CCVars.Atmos.cs:122`（3 ms 墙钟预算为反例语境）；`synthesis/themes/11-performance-parallel-gpu.md` 冲突 5。
- 影响范围：专题 05（调度）、07（寻路）、11、13 章（性能工程）、02 章 §4“后台切片”措辞（C-06）。
- 建议：02/09/13 统一改为“同模拟线程跨帧状态机 + 固定工作量预算；墙钟仅遥测/UI 响应守卫”，并把 `PARTS=16`、每 tick 256 请求、A* 512 扩展/硬上限 2,048 写进 13 章初始参数。

## 2026-12-17T19:10 from=theme-11-performance-parallel-gpu type=correction

- 摘要：`12-mindustry` 的 `Pathfinder` 预算数字与 REPORT 不一致：仓库快照中为 `maxUpdate = Time.millisToNanos(8)`、`updateFPS = 60`（`updateInterval = 1000/60`），而 `reports/12-mindustry/REPORT.md:397-430` 写“每场 12 ms、每 ~33 ms（updateFPS=30）”。专题 07/05/11 引用时应以源码 8 ms/60 FPS 为准，或标“报告与源码版本漂移”。
- 证据：`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26-28`（repos 回读）。
- 影响范围：专题 07 寻路、专题 05 调度、专题 11 量级表、蓝图 09/13 章。
- 建议：主进程在 `CONFLICT_PRESCAN` 修订记录或蓝图 09 中注明该纠偏；同类“报告常量 vs 源码”的核对建议纳入 R1 抽检。

## 2026-12-17T19:10 from=theme-11-performance-parallel-gpu type=finding

- 摘要：`synthesis/blueprint/prototype-results.md` 仍不存在，但 `prototype/sim-core` 已有 7 模块 3,146 行（rng/ca/spatial/path/save/sched/util）与微基准入口；当前所有 4 ms / 512 MiB / 倍率结论都只是目标或估算，不能当验收证据。请在 R1 融合 13 章前合入实测结果（每档附主机、线程数、种子、release 与否、预热/采样）。
- 证据：`synthesis/blueprint/research-sim-ai-pathfinding-perf.md:7`；`prototype/sim-core/src/main.rs:1`；`synthesis/blueprint/INBOX.md` 既有条目仅到 10:00。
- 影响范围：蓝图 13 章（性能工程与基准）、02 章预算、专题 11/05/07 的阈值。
- 建议：由主进程安排 `PROTO-SIMCORE`（`workspace/state/tasks.csv` 状态 `in_progress`）产出 `prototype-results.md` 并在 13 章 §1.5 建“Rust 基线”表；未回填前文档一律写“待实测”。

## 2026-12-17T19:10 from=theme-11-performance-parallel-gpu type=finding

- 摘要：`05-stella-dei` 的并行写-写竞争（Q2）已代码级确认：跨分块对共享 `newTemp[neighbourIndex]`、`newWaterMass[target[i]]`（覆盖写可吞水）、`vegetation[neighbour]` 读-改-写且无同步；确定性/并行化裁决应把它当作“半吊子并行”的标准反例，并把 `plan.zig:1463-1518` 的“固定分块 + 双缓冲只保护跨阶段读，不防同代跨块写”写进 02/13 章的并行红线。
- 证据：`05-stella-dei:src/simulation/planet.zig:791`、`:1373`（repos 回读）；`reports/05-stella-dei/DEEP_DIVE_climate_grid_simd_SUMMARY.md:15`。
- 影响范围：专题 03/05/11/12、02 章 §4/§5、13 章 §4。
- 建议：13 章并行红线补两条——“owner-computes 或归档/双缓冲二选一，禁止读邻居写邻居共享数组”“并行闭包内禁新建 RNG/禁浮点求和”。

## 2026-12-17T19:10 from=theme-11-performance-parallel-gpu type=finding

- 摘要：GPU 计算在本项目群的可行定位是“视觉层/独立演示模式”，不是权威模拟层：`24-alien`（全 GPU）随机不可复现、每 tick ≥3 次主机同步、132 MiB 固定随机表、GC 因每步 D2H 无法入 CUDA Graph；`22-sands-of-rust` 无回读/无存档/规则上限约 255；`21-sandspiel` 回读 1 帧延迟且有 RG16F 错配隐患。建议在 02/10/13 章明确：权威状态 CPU、GPU 表示可从 CPU 重建，并保留“关掉 GPU 仍正确存档/回放”的验收。
- 证据：`reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md:574-640,763-781`；`22-sands-of-rust:shaders/compute.frag:21,72`；`21-sandspiel:js/fluid.js:802`；`synthesis/themes/11-performance-parallel-gpu.md` 冲突 3/8。
- 影响范围：02 章技术栈、10 章渲染、13 章性能、专题 03/11/19。
- 建议：主进程采纳“GPU 仅视觉/独立模式”路线；若要评估 WebGPU 视觉层，先立 2 周独立原型（整数纹理/storage buffer/异步回读 + CPU 对拍），不进入主模拟线程。


## 2026-12-17T18:12 from=theme-03 type=correction
- 摘要：蓝图草案 02/04 章的每格字节预算算错 1 B：`Chunk` 实际有 9 个每格数组（含 `flags: [u8; 1024]`），02 章合计 13 B/格；04 章只按 12 B 计并“新增恰好 4 B，总计 16 B”，实际为 17 B/格（1024² = 17 MiB、2048² = 68 MiB），与 04 章文末 `debug_assert!(size_of::<CellFields>() <= 16)` 的 CI 断言冲突。
- 证据：`02-技术栈与架构.md:120-134`（`biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + flags u8` = 13 B/格）；`04-气候与生态.md:37-45`（写“已有 … = 12 B，新增 4 B，总计 16 B”）；`13-性能工程与基准.md:34-37`（按 16 B/格 给 16 MiB/64 MiB）。
- 影响范围：02 技术栈、04 气候生态、13 性能预算、12 存档（Chunk 序列化大小）、专题 03/05/12/19。
- 建议：主进程二选一修订——(a) 从 `flags` 去掉可由其他字段派生的位并压到 1 B 内总 16 B（例如冰/火位与 04 的 `state` 去重后把 `flags` 的 8 位重新分配，仍占 1 B 但 04 的 `state` 改为 3 B 或复用位）；或 (b) 正式把预算改为 17 B/格并更新 13 章表格与 02/04 断言。另：02 的 `flags` 含“冰/火”位，04 的 `state` 位 0–1 火、位 2–3 冰，两处重复编码，需指定唯一权威（建议 `state` 为权威、`flags` 移除火/冰位）。

## 2026-12-17T18:12 from=theme-03 type=finding
- 摘要：专题 03 裁决：主世界不做像素落沙/瓦片级气压；新增第 19 章《元素网格物理》以“稀疏元素覆盖层”承载可流动/可扩散/可反应物质（熔岩/油/酸/毒气/烟/蒸汽/沙泥/灰/冰/魔力腐化），按区块稀疏分配、4 B/格、仅活跃块（32×32 块 = 4 KiB/块，1024² 全活跃最坏 4 MiB，典型 < 0.2 MiB），不触碰 16 B/格基础预算；火/水仍以 04 章 `Burns`/`water` 为权威，元素层只经 `HeatSources`/`water`/`Burns` 三个受控接口交互。
- 证据：`synthesis/themes/03-cellular-automata-grid-physics.md`（§算法 P8/P9、§行动项 MVP 设计）；`20-powder-toy:src/simulation/Simulation.cpp:2292-2409`（三阶段顺序）；`21-sandspiel:crate/src/lib.rs:28-36`（4B Cell）；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640`（跨帧预算+游标）。
- 影响范围：蓝图 04 气候生态（接口）、新增 19 章、02 技术栈（`wb_world::elem` crate 归属）、12 存档（元素层独立分区）、13 性能（活跃块预算）、专题 11（GPU 只做视觉层）。
- 建议：主进程在 02 章 crate 结构中加入 `wb_world::elem`，在 19 章按专题 03 的 MVP 设计落稿；04 章补“元素层接口”小节并明确 `state`/`flags` 权威位。

## 2026-12-17T18:12 from=theme-03 type=finding
- 摘要：尺度换算约束：1 格 = 4 m、10 tick/s 下，“每 tick 移动 1 格”等于 40 m/s；任何瓦片级 CA/流体/火/液体规则必须用概率门或冷却把速度换算为 `p = v(m/s)/40`（水 2 m/s→1/20、熔岩 0.5 m/s→1/80、烟 3 m/s→1/13），否则会出现 40 m/s 洪水/火线；04 章火蔓延已用 `p=0.08·fuel^1.5·wind_f·…`（顺风上限约 0.24/tick ≈ 9.6 m/s）符合该约束，可作为范本。
- 证据：`00-总纲要.md:44-50`（10 tick/s、1 格=4 m）；`04-气候与生态.md:203-231`（火蔓延概率公式）；`20-powder-toy:src/SimulationConfig.h:10-23`（TPT 的 ISTP=2 像素子步是像素尺度做法，不能直接搬到 4 m 瓦片）。
- 影响范围：04 气候生态（水/火/植被扩散）、19 章元素层、专题 05（调度/倍速）、专题 11（性能）。
- 建议：在 19 章参数表与 04 章规则注释中统一写“速度 → 每 tick 概率”的换算公式；任何“每 tick 扩散一格”的写法需附换算依据。

## 2026-12-17T19:10 from=theme-01-worldgen-terrain type=decision-request
- 摘要：专题 01 对基线冲突 C-01/C-02/C-03 的专题侧裁决建议——① C-01 采用分层注册表：`Chunk` 只保留 16 B TerrainBase（草稿 03 的 12 字段，`flow_dir` 低 5 位等级 0=无下游），`recover/grazed`（及可选 `state`）放 2–3 B/格、按 64×64 块懒分配的 EcoDynamic，`shadow`/`river_flow`/`Field.dist`/`settlement_owner` 为派生/稀疏不入 TerrainBase；② C-02 分级确定性：Tier 0 世界生成用哈希值噪声（仅 `+−×÷/floor`）+ 固定 sin/cos/exp/pow LUT + 量化输出，承诺跨平台逐位一致；Tier 1 运行期限定“同构建/同平台/同线程数”，f32 仅走唯一白名单，`world_hash` 对浮点先量化；全定点化列 M13 备选；③ C-03 统一为 `flow_dir` 唯一真源 + 编辑时有界 `rehydro`（bbox 24、≤2 ms 分帧、边界保留已知汇）+ `wind.dir` 驱动同一套雨影扫描，删除“切河后每 400 tick 水位−1”与独立流量 0–4 级语义。另：草稿 03 `flow_dir` 的“方向码 8=无下游”与“高 3 位方向”位打包冲突（`8<<5=256` 溢出 u8 变 0=东向），见同刻 correction 条。
- 证据：`synthesis/themes/01-worldgen-terrain.md` 冲突 1–3、附录 A–B；`04-songs-of-foss:sote/game/entities/world.lua:95`、`sote/game/climate/calculate-continentality.lua:105-116`、`sote/libsote/hydrology/calculate-waterflow.lua:290-294`；`26-worldengine:worldengine/generation.py:218-233`；`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52`；`26-worldengine:worldengine/simulations/precipitation.py:31-109`；`05-stella-dei:src/simulation/planet.zig:819-822`。
- 影响范围：00 总纲要（字段注册表/确定性口径/常量表）、03 世界生成、04 气候生态、08 文明、12 存档、13 性能；专题 02/03/05/11/12/18。
- 建议：主进程 R0 裁决时按上述三条冻结 00 的“每格字段注册表”“Tier 0/1 确定性承诺”“flow_dir/rehydro/wind.dir 唯一语义”，并同步 04 的 `state` 与 `flags` 火/冰位权威（专题 03 已在 INBOX 建议 `state` 权威；专题 01 的 16 B TerrainBase + 懒分配 EcoDynamic 与之兼容）。

## 2026-12-17T19:10 from=theme-01-worldgen-terrain type=correction
- 摘要：三处文档/报告需勘误——(a) 草稿 03 §2.3/§4.4 写 `flow_dir`“高 3 位方向码 0..=7、8=无下游”，但 `8<<5=256` 溢出 `u8` 变 0（东向）；应改“低 5 位 level=0 即无下游、方向位清零”（或 `flags` bit7 显式 `NO_DOWNSTREAM`）。(b) `04-songs-of-foss/REPORT.md:381`（§3.7）写群系“第一个匹配者胜出”，但 `calcs` 实际是 `recalculate-biomes.lua:18-109` 无 `break`、每次命中 `t.biome=b`，即**后匹配覆盖前者**（`rocky-wasteland` 排第一是兜底；`bog/marsh/swamp` 因 `has_marsh` 恒 false 永不可达），应以 `DEEP_DIVE_geology_climate_pipeline` 的纠偏为准。(c) 每格预算汇总校正：02 的 9 数组=13 B（含 `flags`），03 再加 `flow_dir/resource/rsv`=16 B，04 再加 `state/recover/grazed/shadow`=20 B，08 再 +5=25 B（基线 `00-baseline-review.md:28,214` 的 13→16→20→25 正确；theme-03 INBOX 的“04=17 B”若指 02+04 未含 03 字段则只是部分和，合入蓝图时请按 20 B/25 B 口径）。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:98,271,284,459`；`04-气候与生态.md:37-45`；`02-技术栈与架构.md:120-134`；`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`、`sote/game/raws/biomes-loader.lua:429-472`；`synthesis/blueprint/00-baseline-review.md:28,214`。
- 影响范围：03/04 章、02 章 `Chunk`、专题 01/02/03/18、`CONFLICT_PRESCAN` Q6（群系部分已核验）。
- 建议：主进程在 R0 记录三条勘误并更新 00 字段注册表/03 章伪代码/04 章预算与群系语义；`CONFLICT_PRESCAN` Q6 标“部分核验（群系覆盖语义已核验，其余仍静态推断）”。

## 2026-12-17T19:10 from=theme-01-worldgen-terrain type=finding
- 摘要：“科学模型”项目的物理宣称需回码核验，不能直接作为蓝图论据：26 的 README 宣称 rain shadows 但 `precipitation.py` 全文不读 elevation/风向/海洋距离（只读 temperature 与自身噪声）；05 的温室项 `(h2o*4+co2*40)*ln(E)*64000` 量纲错 10⁹（面密度未换算 kg，温室仅约 2 W/m²），且分块并行写共享 `newTemperature[邻居]`/`newWaterMass[目标]`；02 README 的“real physics and geology”实为量纲真实+查表近似，无风带/洋流/季节，`Sim.rng` 不入档；04 的板块/原始气候在无源码 `libSOTE.dll`（`sote_params` 仅 50 项可见）。结论：世界生成首选“分阶段管线 + 轻物理气候（纬度基温+递减+风向水汽/雨影+距海/大陆度）+ 数据表群系”，EBM/水汽/碳循环只在“气候变化/行星改造”为主线时作二阶段。
- 证据：`26-worldengine:worldengine/simulations/precipitation.py:31-109`、`worldengine/simulations/temperature.py:90-95`；`05-stella-dei:src/simulation/planet.zig:819-822,1354-1368`；`02-gaia-maker:src/planet/heat_transfer.rs:57-72`、`src/planet/sim.rs:12-13,97`；`04-songs-of-foss:sote/libsote/libsote.lua:16-67`；`synthesis/themes/01-worldgen-terrain.md` 冲突 4 与附录 D。
- 影响范围：02/04 蓝图气候章节、专题 02/10/18、总纲“科学模型”叙事；`CONFLICT_PRESCAN` Q14（26 雨影，已核验）。
- 建议：蓝图 03/04 将“真实物理”统一降级表述为“轻物理近似/查表”，引用 26/05/02 时以代码为准；`CONFLICT_PRESCAN` Q14 标“已核验：未实现”；若保留 EBM 作为二阶段，先写量纲表与守恒/单点金值测试。

## 2026-12-17T21:30 from=theme-20 type=finding
- 摘要：专题 20 工程化/测试/社区治理裁决：① 门禁分层——M0 起只强制 fmt/clippy + 单测 + 确定性双实例 2000 tick 哈希 + 存档往返 + 内容严格校验，V0 后再加长跑/基准/迁移/契约；② 内容校验——内建 RON 用 `deny_unknown_fields` 失败即停，外部 Mod 宽松补默认但必须告警并禁用该 Mod，所有加载器输出未读字段与死配置报告；③ 存档——全量分区快照为权威 + 显式迁移链 + 内容/生成指纹 + 原子写 3 代备份 + 旧档金样，地形层可单独种子+差分；④ 扩展——自有引擎只做 RON overlay + 受控钩子 + 登记/启动自检，反射/补丁仅限闭源宿主移植期；⑤ 测试按契约清单驱动，不以测试文件数/总数作验收。48 条红宝书与 14 条风险清单见专题主文 §避坑清单/§风险清单。
- 证据：`synthesis/themes/20-engineering-pitfalls-community.md`（§共识 C1–C14、§分歧 1–9、§避坑 48 条、§风险 R-01…R-14）；`14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`14-space-station-14:.github/workflows/build-test-debug.yml:53-61`；`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`；`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`、`Scripts/Persistence/ZhuluSaveCore.cs:55-70`；`31-neomodloader:services/InstalledMod.cs:80-84`；`27-neighborly:src/neighborly/defs/defaults.py:758-762`；`02-gaia-maker:src/planet/misc.rs:118-121`；`research-prior-lessons.md` L-01…L-18、K-01…K-16、PL-11…PL-22。
- 影响范围：蓝图 00（铁律/登记簿/证据等级）、02（crate 与依赖方向）、12（存档/迁移）、13（基准口径）、14（测试策略/契约映射/门禁）、15（经验教训 48 条）、16（里程碑门禁/停止规则）、23（Mod 治理）；专题 04/05/11/12/13/17。
- 建议：主进程在 R0/R1 将“M0 五件套 + V0 三剧本 + 内容/存档/性能门”写入 14/16 章，把 48 条红宝书压缩为 15 章的 12–15 条主条目并保留附录索引；对 00 增“许可证/贡献指南/分级 AI 政策/兼容矩阵”四条治理要求。

## 2026-12-17T21:30 from=theme-20 type=correction
- 摘要：专题 20 回读 `repos/` 发现四处报告锚点需勘误（行号/路径漂移）：(a) `13-widelands` 自动保存 TODO 在当前快照为 `src/logic/game.cc:883-886`（REPORT/SUMMARY 写 878-881）；(b) `14-space-station-14` 固定步长累加器与 `MaxQueuedTicks=5` 在 `RobustToolbox/Robust.Shared/Timing/GameLoop.cs:162-222`（REPORT 引 140 为 `Run()` 入口）；(c) `23-thrive` 非确定随机位于 `src/auto-evo/steps/CalculatePopulation.cs:67-69`（部分摘要写作 `simulation/CalculatePopulation.cs`）；(d) `10/11-porcupine` 的 `Parameter.cs` 路径为 `Assets/Scripts/Models/Functions/Parameter.cs`（非 `Models/Parameter/Parameter.cs`），`NeedState.cs` 为 `Assets/Scripts/State/NeedState.cs`。另 `13-widelands/regression_test.py` 的 `--homedir`/`--fail-on-errors` 在 178-181 行。
- 证据：`repos/13-widelands/src/logic/game.cc:883-886`、`repos/14-space-station-14/RobustToolbox/Robust.Shared/Timing/GameLoop.cs:162-222`、`repos/23-thrive/src/auto-evo/steps/CalculatePopulation.cs:67-69`、`repos/10-project-porcupine/Assets/Scripts/Models/Functions/Parameter.cs:242-255`、`repos/13-widelands/regression_test.py:178-181`；`synthesis/themes/20-engineering-pitfalls-community.md` §证据锚点汇总。
- 影响范围：专题 03/04/05/10/13/20、蓝图 14/16；`CONFLICT_PRESCAN` Q4/Q20/Q19 的锚点引用。
- 建议：主进程合并时以本专题“证据锚点汇总”表为准；在 00 的引用规范中要求锚点回读并记录快照行号，避免 REPORT 行号漂移被二次引用。

## 2026-12-17T21:30 from=theme-20 type=finding
- 摘要：社区/Mod 治理证据：`14-space-station-14` README:35-39 拒收低投入/整包 AI 生成贡献，`CONTRIBUTING.md:1-9` 要求先读 conventions/PR guidelines；`13-widelands` README:169-175 明文拒收纯/大量 AI 生成内容并有 13 条 CI；`36-df-structures`、`22-sands-of-rust`、`33-zhulu-rebuild`、`37-procgen-links` 仓库根均无 LICENSE（本地核验）；`32-worldbox-mcp` 用 `docs/compatibility.md` 记录真机验证矩阵并标注“能编译能测试≠能加载”（0.3.0–0.3.3 DLL 不加载事故）；`31-neomodloader` 依赖只有 UID 无版本约束、已加载 mod 不可卸载（`InstalledMod.cs:80-84`）。建议《新世界盒》首版即具备 LICENSE、CONTRIBUTING、PR 模板、分级 AI 政策、兼容矩阵与版本策略；Mod 采用事务式启用 + 新下载默认禁用 + 失败回滚。
- 证据：`repos/14-space-station-14/README.md:35-39`、`CONTRIBUTING.md:1-9`；`repos/13-widelands/README.md:169-175`；`repos/32-worldbox-mcp/docs/game-api-notes.md:326-336`；`repos/31-neomodloader/services/InstalledMod.cs:80-84`；本地 `ls` 核验无 LICENSE 的四个仓库。
- 影响范围：蓝图 00/23、专题 13/20；若后续做公开 Demo/Mod 生态，应提前写入路线图。
- 建议：主进程在 23 章增“Mod 治理”小节（启用事务、依赖版本、失败回滚、新下载默认禁用、兼容矩阵、许可证）；在 00 的发布门增加“LICENSE/CHANGELOG/兼容矩阵完整”检查项。

## 2026-12-17T19:25 from=theme-06-agent-ai-jobs type=finding
- 摘要：专题 06 对 G07（个体 AI 范式）的裁决建议：按“可见性 × 数量 × 任务跨度”分层——①可见个体（≤约 2,000）以“效用/权重选择 + 纯数据 Job（阶段枚举）+ 按 JobKind 分桶的 driver + 声明式预留三件套”为主；②宏观/离屏角色以“注册式人生事件（带否决算术平均 + ≥0.5 阈值 + 加权抽 1；必须补冷却/互斥/候选索引/parent_event_id）”或 JSON 事件驱动加权决策为主；③仅英雄/将领等少量关键个体可选 HTN（后台 4ms 队列 + 每 tick ≤128 配额）；④行为树只作局部动作序列壳（`08-dwarfcorp` 的迭代器 `Act` 不可序列化、任务不存档，是硬伤）；⑤**GOAP 零实现、JPS 仅 06 ESSENCE 一句建议**，蓝图不得写成“某项目已有实现”。
- 证据：`synthesis/themes/06-agent-ai-jobs.md` 共识 1–13、冲突 K1–K7、锚点 1–99（★ 为本次源码直读）；`06-rim-rs:crates/rimworld_sim/src/think.rs:222-575`、`work.rs:129-173`、`reservation.rs:48-62`；`01-ashfolk:src/simulation/society/work-planner.ts:216-250`、`decisions.ts:185-213`；`07-keeperrl:monster_ai.cpp:1224-1262`、`task_map.cpp:64-90`；`09-goblin-camp:Source/Task/JobManager.cpp:376-402`；`14-space-station-14:Content.Server/NPC/HTN/HTNPlanJob.cs:39-60`；`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`；`08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:17-78`；`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153`（先删后判丢任务反例）。
- 影响范围：00/08/09 章个体 AI 与工作调度、12 存档（Job/冷却/预留入档）、13 数据/Mod、专题 04/05/07/12/13/16/17；`CONFLICT_PRESCAN` G07/G10/G14/G19；`MASTER_OUTLINE` 裁决 5。
- 建议：主进程把“可见个体效用+Job 状态机、宏观考虑式事件、HTN 仅关键个体、GOAP 空白”写进蓝图 08 章与总纲通用法则；将 `06` 的 `Job/Reservation` 字段表与 `01` 的 `shouldInterrupt` 规则作为自研接口草案；工期/风险见主报告 Must/Should 行动项。

## 2026-12-17T19:25 from=theme-06-agent-ai-jobs type=correction
- 摘要：三处预扫描/术语须纠偏：① `07-keeperrl` 的 `ByCollective` 是固定优先级瀑布（9 步先命中先返回，`monster_ai.cpp:1085-1101`），不是行为树；`MonsterAI` 的“效用”是“3–6 个行为打分 × 权重 + 权重单调不增的支配剪枝 + 必有一个正分兜底”，不是 GOAP。② `14/15` 的 Context Steering（12 方向 Interest−Danger）是局部避障/移动决策，不应记作 T69“影响图（InfluenceMap）”——影响图在材料中仍属覆盖薄弱，只能作为自研设计建议。③ `06-rim-rs` 的 `ThinkTree` 是“只读选择树”：无 running/success 状态、无跨 tick 节点记忆，唯一持久化是 `mind.think_data`（每节点冷却 `last_try_tick`）与 `next_idle_is_wait`（`think.rs:222-277, 358-392`），与“行为树”不是同一物。
- 证据：`07-keeperrl:monster_ai.cpp:1224-1262, 1085-1101`；`14-space-station-14` + `15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:112-120`；`06-rim-rs:crates/rimworld_sim/src/think.rs:222-575`；`synthesis/themes/06-agent-ai-jobs.md` 术语说明与 K1/K3；`TERMINOLOGY_GLOSSARY.md` T69/T89/T92。
- 影响范围：08 章 AI、09 章工作、术语表 T69/T88/T89/T92、专题 04/07/16；`CONFLICT_PRESCAN` 4.2 术语缺口（影响图）。
- 建议：总纲引用时统一写“思考树（只读选择器）/行为树（局部动作序列）/效用栈/HTN”；T69 保持“低置信：设计建议”；`CONFLICT_PRESCAN` 的 GOAP 行追加“专题 06 已复核：0 实现”。

## 2026-12-17T19:25 from=theme-06-agent-ai-jobs type=finding
- 摘要：给 T05/T11/T12 的确定性联动发现：`06-rim-rs` 的 `view::update_rates_from_camera` 每帧按窗口/相机缩放把每 pawn `update_rate` 写回模拟（视野内 1–5、视野外 15，`camera.rs:30-42`、`sim.rs:1356-1367`），deep dive 指出同一存档换窗口/缩放继续跑会得到不同结果（§3.4、§6.4 坑 2）；`16-veloren` 的 `(seed+tick)%10` 错峰并行必须配累计 dt 与 `discrete_chance`（`npc_ai/mod.rs:97-190`、`ai/mod.rs:89-96`）才不改变每秒事件率；`17-project-alice` 的确定性测试确保无相机式依赖。结论：自研“分频/错峰”本身可确定，但 **LOD 档位必须由逻辑规则固定或随存档保存，不得由渲染相机临时决定**；回放/联机锁定同一档位。
- 证据：`synthesis/themes/06-agent-ai-jobs.md` 共识 8–9、冲突 K4、锚点 12–14、77–81；`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1367`、`camera.rs:13-16, 30-42`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125`；`17-project-alice:tests/determinism_tests.cpp:95-119`。
- 影响范围：05 章调度/倍速、08 章 AI、12 存档与回放、11 性能；专题 05/11/12/14；`CONFLICT_PRESCAN` G14/Q18。
- 建议：蓝图 05/12 把“每实体 update_rate 与离屏档位”列入存档字段或派生白名单（由逻辑刻与实体位置推导）；`CONFLICT_PRESCAN` Q18 追加“相机 LOD 影响可复现性已由 deep dive 静态确认，仍未运行复现”。

## 2026-12-17T19:25 from=theme-06-agent-ai-jobs type=decision-request
- 摘要：给 I-01（可编程生物行为 API）的边界建议（需与 T13 对齐）：脚本只扩展四类——①考虑项/条件纯函数（输入只读 `AgentFacts`/事件，输出 float/bool/枚举）；②权重与效用曲线（数据而非代码）；③`Effect`/任务完成回调（宿主事务内、可按 source 回滚）；④自定义工作/事件/节点元数据（注册到宿主类型表 + 参数 schema 校验）。宿主提供只读快照、派生 RNG（`derive_seed(entity, feature, time_bucket)`）、限时/限调用沙箱、错误告警与降级；**每 tick 核心循环不调脚本**，脚本只在决策边界/事件/任务完成被调用，不得直接改世界或持有实体引用。LLM 同理：仅宏观领袖/外交/编年史提案，候选集约束 + 规则裁决 + 模板 fallback + 落档。
- 证据：`synthesis/themes/06-agent-ai-jobs.md` 行动项 S6、K7、锚点 5/8/23/49/82/96；`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-210`；`07-keeperrl` 80+ Effect 组合；`10-project-porcupine` 字符串函数名无加载期校验与 `11-porcupine-fork` 运行时 C# 编译（反例）；`28-cultivation-world-sim:src/classes/ai.py:50-120`；`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:70-260`；`30-worldbox-llm:server.js:333-344`。
- 影响范围：13 章 Mod/脚本、17 章 LLM 层、I-01 探索、专题 13/17；接口需与专题 04（架构）的定向事件/原型继承对齐。
- 建议：主进程在 I-01 产出前先冻结“脚本可扩展四类 + 不可进每 tick 热路径 + 只读事实快照 + 派生 RNG 流 + 事务 Effect”五条硬约束，并纳入 13 章；对脚本 VM 选型（Rhai/Lua/WASM）只做离线评估，不在蓝图阶段承诺。

## [2026-12-17T18:20] from=research-prior-lessons (代录 by master) type=finding
- 摘要：前作两轮停在半路的主因是 18 条根因（L-01…L-18）而非单一技术栈；双真源/多内核镜像、身份与显示脱节、广度先于深度、验证/数字口径失守四类会直接在新蓝图重演。
- 证据：research-prior-lessons.md §2；E:/worldbox-审查/reports/00-architecture.md；E:/worldbox/docs/research/verification.md
- 影响范围：15-经验教训清单、00-总纲要、16-里程碑路线图、14-测试与验证策略、13-性能工程与基准
- 建议：见 PL-01…PL-25；主进程裁决见 CONFLICT_ADJUDICATION §B。

## [2026-12-17T18:21] from=research-prior-lessons (代录 by master) type=correction
- 摘要：前作数字存在两套不一致的三档 bench 表，蓝图 14 §4.1 前作基线仍用 V1 十年旧规则数字；“9600 万”“SwiftShader 掉帧”无依据。
- 证据：research-prior-lessons.md §4.2–4.3；E:/worldbox/docs/bench.md vs 开发文档详细版.md:404-412
- 影响范围：14/13/15 章
- 建议：建 evidence-ledger.md 唯一来源；采用 V2 20,000 步作基线；无依据数字标 [待验证]（已裁决 DR-02）。

## [2026-12-17T18:22] from=research-prior-lessons (代录 by master) type=decision-request
- 摘要：裁决请求 DR-01…DR-08 已由主进程裁决（双层编号、唯一数字来源、六档状态戳、常量沿用清单、原型迁移门、证据等级、旧脚本迁移）。
- 证据：CONFLICT_ADJUDICATION.md §B；SHARED_CONTEXT.md §6
- 影响范围：R1 全部章节子进程、R3 验证门禁

## [2026-12-17T18:20] from=I-01-scriptable-creature-api type=finding
- 摘要：I-01 探索完成（exploration.md 约 1.8 万汉字）：成熟编程对抗游戏的共同骨架是"只读视图→每刻 Intent/命令→刻末统一裁决→每刻硬预算→超限中止→确定性回放"；Screeps: World 已用 WebAssembly 支持多种语言，Screeps 用 Node vm+fork+超时杀 fork（Node 官方称 vm 非安全边界）；WASM（wasmi/wasmtime 燃料、可禁浮点、NaN 规范化）与 Luau sandbox/Rhai max_operations 是可选沙箱。
- 证据：web_refs/idea-01/（Screeps 文档/architecture.html/商店页、Robocode Book/FAQ、Gladiabots wiki、Halite game_engine/Constants.hpp+Networking.cpp、Lux kits、microRTS AIWithComputationBudget.java、Neural MMO docs、wasmtime/wasmi/mlua/rhai 文档）；repos/idea-01/{warriorjs,microrts,halite3}
- 影响范围：02（crate 依赖/阶段 4b 预留）、05（脚本层定位/不改效用主范式）、12（带脚本 replay/内容哈希/ABI 版本）、13（脚本预算 0.2–0.4ms/4ms）、20/23（Mod/竞技玩法）、I-02/I-03 边界
- 建议：主进程裁决时采纳"B 现在（规则 DSL+端口预留）→ C-lite 条件性原型（wb_script 独立 crate，feature 默认关；Rhai vs mlua+Luau 二选一做 2 周基准/确定性实验）→ D 后置（独立 wb_headless arena，WASM ABI+ELO/幽灵）"；把"脚本燃料/脚本 ABI 版本/脚本 content_hash"补入术语表与《02》/《12》；不将脚本引入默认 4ms 构建与主世界热路径。

## 2026-12-17T20:40 from=theme-14-multiplayer-networking type=finding
- 摘要：专题 14 联机路线裁决（回应 SHARED_CONTEXT Q4 与 CONFLICT_PRESCAN G03）：P0–P1 只做单机确定性；**P2 默认“主机排序的确定性合作锁步”**（意图→排序者赋 `seq/commit_tick=host_tick+D`（D=2）→广播 `CommandBatch`→各端同 `step_world` 重算）；断线/中途加入用“`wb_save` 存档即快照 + `SnapshotMark` + 缓冲重放 + Epoch 门控”（独立快照 lane、48 KiB/块、≤2 块/tick、缓冲 50,000/120 s、`total_bytes≤512 MiB`）；状态同步与权威主机镜像仅作 `state-sync only`/观战/闭源宿主备选；不做 P2P 与预测回滚。另：**禁止“同步全局随机种子”当机制**（Mindustry 源码自认不可靠），改用 `hash(world_seed, sys, entity, tick, salt)` 或每系统命名流。
- 证据：`synthesis/themes/14-multiplayer-networking.md`（§一句话结论、C1–C13、K1–K10、P1–P10、行动项 M1–M6）；`13-widelands:src/network/gamehost.cc:706-721,2105-2180`、`src/logic/game.h:67-107,475-508`；`17-project-alice:src/gamestate/commands.cpp:6118-6166`、`src/gamestate/system_state.cpp:5592-5628`；`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`、`NetServer.java:40,848-851`；`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-160,812-830,930-938`、`src/Shared/Protocol/NetProtocol.cs:15-36`、`src/Shared/Protocol/Packets.cs:267-280`、`src/Server/Net/GameServer.cs:327-350`。
- 影响范围：蓝图 23 章（联机与 Mod）上半、02 技术栈（`wb_net`/`wb_api` crate 与线程模型）、12 存档与重放（`Command` 增 `seq/commit_tick/issuer`、`IntentEnvelope`、`.wbd` 证据包、`--llm-replay` 与外部输入段）、05 调度（倍速/暂停只由排序者发命令）、专题 05/11/12。
- 建议：主进程把 Q4 的答复口径冻结为“P0–P1 单机确定性；P2 主机排序锁步 + 快照 cut-over；状态同步/权威主机镜像为协议层可切换角色”；在 12 章加入 `PartsHash{tick, roster, fauna, custody, jobs, realms, terrain, rng}`、64 tick `SyncRing` 与 `.wbd` 包定义；在 02 章确认 `wb_api` 放命令/意图类型、`wb_net` 依赖 `wb_api+wb_save+wb_sim` 而 `wb_sim` 不依赖 `wb_net`。

## 2026-12-17T20:40 from=theme-14-multiplayer-networking type=correction
- 摘要：三条回查修正/补注：① 预扫描 Q7 已核验——`12-mindustry` **不是锁步**，是服务端权威快照+输入校验+插值+尽力而为的种子同步（`NetClient.java:630-633` 注释自认不可靠）；② 预扫描 Q8 部分核验——Widelands `SyncEntry` 打包注释“高 4 位类型、低 4 位参数字节长度”（`game.h:67-70`）、`SYNCREPORT_INTERVAL=1000`/`CLIENT_TIMESTAMP_INTERVAL=500`/`SERVER_TIMESTAMP_INTERVAL=100`/`NETWORK_PROTOCOL_VERSION=33`（`network_protocol.h:30,38,48,55`）已回读，`RNG::write_state` 二进制格式与 `MapObjectSaver` 序号分配仍未逐行核验；③ 预扫描 Q23 代码路径已核验——`34-worldbox-multiplayer` 的 `CurrentEpoch => IsKing ? _epoch : _appliedEpoch`（`MirrorManager.cs:168-171`）、`_epoch` 仅在 `PumpWorldChange` 自增（`:2806-2827`）、`RoomManager.cs:147-181` 继承只改 `Role/KingId4`、全仓无 `_epoch = _appliedEpoch`，运行时后果仍为 `[推断]`。
- 证据：`synthesis/themes/14-multiplayer-networking.md` K8、锚点 5/12/44/45；`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` §3.7；`reports/13-widelands/DEEP_DIVE_economy_lua_network.md` §3.1–3.7。
- 影响范围：专题 04/05/12/13/20、`CONFLICT_PRESCAN` Q7/Q8/Q23、`12-mindustry` 与 `13-widelands`/`34-worldbox-multiplayer` 的引用口径。
- 建议：`CONFLICT_PRESCAN` Q7 标“已核验：非锁步”；Q8 标“部分核验”；Q23 标“代码路径已核验、运行时后果推断”。另：`16-veloren` 插值文件实际仓库路径为 `common/net/src/sync/interpolation.rs`（报告写作 `common/src/net/src/sync/interpolation.rs`），其他专题引用时以实际路径为准；`22-sands-of-rust` 的 CPU 参考 `src/field.rs:40-61` 用 `time_step % 2`（两相位），与 GPU 四相位已漂移，引用“四相位”时须注明仅 GPU 侧。

## 2026-12-17T19:45 from=theme-05 type=correction
- 摘要：预扫描与蓝图多处引用的“Mindustry 12ms 流场预算”源码实为 8ms：`maxUpdate = Time.millisToNanos(8)`；同项目 `EntityGroup.fixedUpdate`（`EntityGroup.java:101-145`）全仓未被调用，主循环仍是可变 delta（钳 4 帧）。另核验：`08-dwarfcorp` `WorldTime.cs:71` 确用 `ElapsedGameTime.Milliseconds`（Q20 实锤）；`24-alien` 的 `EngineConstants.h` 在 `source/Data/EngineConstants.h`；`06-rim-rs` tick 常量在 `sim.rs:82-84`；`13-widelands` 自动保存 TODO 在 `game.cc:883-886`。
- 证据：`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,500-548`；`12-mindustry:core/src/mindustry/entities/EntityGroup.java:101-145`；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`；`24-alien:source/Data/EngineConstants.h:21,30`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:82-84`；`13-widelands:src/logic/game.cc:883-886`。
- 影响范围：`CONFLICT_PRESCAN` G14/T13/T11、蓝图 13 章性能预算（“Mindustry 12ms”示例）、专题 05/07/11/12、报告 12/13/24/06 的摘要行号。
- 建议：主进程把预扫描/蓝图中的“12ms 流场预算”统一改为“8ms（源码字面值；早期报告写 12ms 需勘误）”；Q20 标“已核验”；`12-mindustry` 的 `fixedUpdate` 标“定义但未调用”。

## 2026-12-17T19:45 from=theme-05 type=finding
- 摘要：共识 C02“倍速=每帧多跑 tick、不改 dt”应限定为**规则层**。项目群存在四种倍速/时间推进家族：①多跑 tick（`06-rim-rs` 60Hz 内 1/3/6/15 刻、`01-ashfolk` 10Hz 五档）；②放大 dt/TimeScale（`23-thrive` `accumulatedLogicTime += delta*WorldTimeScale` 且每帧只跑一次固定逻辑、`16-veloren` `DeltaTime=(dt*time_scale).min(0.2)`、`12-mindustry` 钳 4 帧、`08-dwarfcorp`、`13-widelands` 帧时间）；③跳日期/跳刻（`03-worlds` 无事件跳日、`35-dfhack` `timestream` 质数保护+deficit 补偿）；④行动点回合/月步进（`18-cataclysm-dda`、`27-neighborly`）。②只可作表现层或纯连续玩具；③只可宏层且必须补偿计数器；本作规则层坚持①。
- 证据：`synthesis/themes/05-simulation-loop-scheduling.md`（冲突 05-4、§P1、§P7）；`23-thrive:src/general/base_stage/WorldSimulation.cs:194-217,319`；`16-veloren:common/state/src/state.rs:876-877`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:109-190`；`35-dfhack:plugins/timestream.cpp:100-135,731-755`；`03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496`。
- 影响范围：蓝图 13 章倍速/时钟、02 章“100× 尽力连跑多 tick”、专题 05/11/12/14、`CONFLICT_PRESCAN` C02。
- 建议：在蓝图 13 章明确“规则倍速只多跑 tick；表现可插值；`TimeScale` 不进内核；跳期默认关闭，如启用须有 `TICK_TRIGGERS`+全计数器补偿+‘跳过 vs 逐刻’等价性测试”；把 `23-thrive`/`16-veloren` 的 scale-delta 标为“连续模拟/表现层可用、离散规则不可用”。

## 2026-12-17T19:45 from=theme-05 type=finding
- 摘要：LOD 判定不得用镜头：`06-rim-rs` 由相机缩放决定 pawn 更新率（1–5 vs 15 tick）只可作“玩家始终在场的小队殖民地”参考；蓝图铁律“镜头不改变模拟”与 `00-baseline-review.md` GAP-08 要求改为**按持久模拟状态分区的 LOD**：`Loaded`（在场/可交互，逐刻）/`Settled`（聚落核心，高频）/`Periphery`（边缘，中频）/`Aggregated`（远区聚合，月/年级）；提升/降级只由持久状态触发、写进存档与回放并做守恒断言，渲染/网络同步才可用相机距离。
- 证据：`synthesis/themes/05-simulation-loop-scheduling.md`（冲突 05-2、共识 11）；`06-rim-rs:crates/rimworld_sim/src/camera.rs:16,72-89`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,129`；`16-veloren:server/src/sys/entity_sync.rs:276-296`（同步层按距离）；`13-性能工程与基准.md:189`（按模拟状态分频，不按镜头）；`synthesis/blueprint/00-baseline-review.md` GAP-08。
- 影响范围：蓝图 13 章 LOD/分频、05 生物 AI、08 文明聚合、专题 05/06/08/19。
- 建议：在 13 章把“关注度 LOD”改写为“状态分区 LOD”，并新增“镜头只影响表现/同步，不影响规则频率”的验收条款；`06-rim-rs` 的相机 LOD 仅作对比案例。

## 2026-12-17T19:45 from=theme-05 type=finding
- 摘要：专题 05 给出 C-11 的落地方案——唯一分频注册表 `data/freq.ron`（`wb_data`）：10 tick/s、`YEAR_TICKS=400`、`DAY_TICKS=240`、月=40 刻（0.1 年，10 月/年）；周期表：移动/火/水/战斗 1、感知 2–4、生态 4、家庭 8、聚落 16、政权/经济 40、季节 100、年 400。相位建议 `hash(world_seed, SystemId, stable_id) % period`，**不要**直接用 `entity_id % period`（连续 ID 成批发放会成批同刻触发，`06-rim-rs` 用 hash_offset、`16-veloren` 用 `(seed+tick)%N`、`19-citybound` 用 `instance_id%10`）。周期/相位/桶宽属规则，入 `data_hash`。
- 证据：`synthesis/themes/05-simulation-loop-scheduling.md`（共识 6、§P2、行动项）；`13-性能工程与基准.md:185-203`；`00-总纲要.md:44,51`；`06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,129`；`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254-255`；`04-songs-of-foss:sote/game/entities/world.lua:137-148`；`17-project-alice:src/gamestate/system_state.cpp:5274-5413`。
- 影响范围：蓝图 13 章 §5 分频表、04/06/08 章周期定义、`wb_data` schema、存档 `data_hash`、专题 04/06/08/12。
- 建议：主进程以 05 的表为唯一分频注册表底稿，收口 04（植被 10 tick）与 13/06/08（8/16/40）的冲突；在 13 章补“相位函数必须为 `(id,tick)` 纯函数且入 data_hash”的条款；月结按 `hash(region_id)%40` 错峰，避免 13 章只写 `entity_id % period`。

## 2026-12-17T19:45 from=theme-05 type=finding
- 摘要：`03-worlds` 的 1000 年/秒与“无事件跳日期”不可直接作为蓝图性能论据：其 `CellGroup.CalculateNextUpdateDate` 的自适应跨度为 5 年～约 58.4M 天，`World.Update` 每帧在 0.02s 预算内迭代跳日；但 Q1 未实测，且跳期需像 `35-dfhack` `timestream` 那样维护 `TICK_TRIGGERS` 保护表、生日触发器、`deficit` 误差补偿与全体计数器批量调整。`16-veloren` rtsim 总量/Q9 亦未实测。首版不建议跳期，仅保留“离屏聚合 + 月 40 刻错峰”。
- 证据：`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:13-18,2265-2391`；`03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496`；`03-worlds:Assets/Scripts/2D/GuiManagerScript.cs:24,685-747`；`35-dfhack:plugins/timestream.cpp:100-135,286-289,731-755`；`16-veloren:rtsim/src/rule/architect.rs:27`（32 分频补员已核验）；`synthesis/themes/05-simulation-loop-scheduling.md`（冲突 05-1、§P7）。
- 影响范围：蓝图 13 章“远区积分推进 + 激活补结”（GAP-13）、专题 05/08/12、`CONFLICT_PRESCAN` Q1/Q9。
- 建议：13 章把“远区可积分推进”标注为 Phase 2 可选且默认关闭，并要求若启用必须给形式化规则（保护 tick 表、补偿公式、等价性测试）；Q1/Q9 维持“未实测/推断”。

## 2026-12-17T19:05 from=theme-09 type=correction
- 摘要：`17-project-alice` 的预模拟步数 `NDEBUG` 分支被两份报告写反：源码是 `#ifdef NDEBUG` 时 `steps = alice_economy_presim_days`（发布版 730 天），`#else` 才是 2 步（debug 版只跑 2 步）。DEEP_DIVE 及其 SUMMARY 写的“NDEBUG 下 presim 只跑 2 步、release 不预热”与源码相反。
- 证据：`17-project-alice:src/economy/economy.cpp:1058-1062`（本次已回读 `repos/17-project-alice/` 核验）。
- 影响范围：17-project-alice 的 DEEP_DIVE/SUMMARY、专题 09/12 的「预热/存档复现」结论、任何引用「release 不跑预模拟」的平衡/复现假设。
- 建议：主进程在引用该结论处加勘误；并把「预模拟步数必须进配置、不得依赖构建宏」列入专题 09/12 的避坑红宝书。

## 2026-12-17T19:05 from=theme-09 type=finding
- 摘要：专题 09 裁决经济路线为 T0→T3 分层：T0 库存池+数据配方+最低库存派单（保留草稿 08 §2 的 40 tick 周期与 `floor/target/ceiling`/`custody`）；T1 每聚落 `Market`（16 商品定长 `GoodMap`）+ 供需反馈价格（Q12 定点；alice speed 0.02/smoothing 0.0075、置信度 +1/365、期望/实际双概率 `DELAY=0.1`；修正 veloren `surplus=supply+stocks−demand` 重复计库存）+ 需求看昨日价；T2 Coin 降格为普通 `Good` + 价差阈值触发的贸易路线/商队（抵达回执才入账并传播技术/文化/疫病）；T3 税收→国库→稳定度（0.8/0.2 惯性）。明确不做一般均衡/央行/汇率，不照搬 alice 6913 行 `economy.cpp`，运行期经济必须 tick（veloren 冻结经济只作开局预热选项）。
- 证据：`synthesis/themes/09-economy-trade-production.md`（§共识、§P1–P10、§行动项）；`17-project-alice:src/economy/price.hpp:13-51`、`economy.cpp:4338-4367,5776-5787`；`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`；`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`；`13-widelands:src/economy/request.cc:282-323`；`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`；`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68`。
- 影响范围：蓝图 08 文明经济与政权（§2 经济）、07 劳动建造与物流（配方/预留/搬运优先级）、12 存档（Market/RecipeState/TradeRoute 分区与定点）、13 性能（40 tick 经济周期预算）、专题 06/08/12/13。
- 建议：主进程在 08 章 §2 后追加 T1–T3 渐进式补节（保留现有 T0 代码不动）；明确 `Market.stock` 必须与 `custody.held` 同源对账；把「40 tick 周期内昨日输入冻结 + 价格末尾更新」写进系统阶段顺序；草稿 08 仍只有 T0，勿把 T1–T3 写成既有蓝图文案。

## 2026-12-17T19:05 from=theme-09 type=finding
- 摘要：预扫描疑点 Q10、Q11 已升级为源码级核验：① Q10——Veloren 运行期不 tick 经济，`Economy::tick` 只在 `world/src/site/economy/context.rs:211`（worldgen 循环内）调用，`world/src/lib.rs:169-171` 的 `World::tick` 为空；② Q11——`19-citybound` 的 `Mill::EvaluationRequester` 两个方法均为空函数体（其余 4 种生产 kind 同构，转引 REPORT），且 `Offer` 价格全部硬编码、无价格发现。另：G17 已有明确落地建议（见上一条），Q10 的「是否被管理命令触发」未发现额外入口。
- 证据：`16-veloren:world/src/site/economy/context.rs:37-38,155-165,211`、`world/src/lib.rs:169-171`、`world/src/site/economy/mod.rs:851-852,147-160`；`19-citybound:cb_simulation/src/economy/households/household_kinds/mill/mod.rs:139-142`、`economy/market/mod.rs:55-76`。
- 影响范围：专题 09、专题 19（citybound 可复用性评估）、G17/G10 冲突裁决。
- 建议：在 `CONFLICT_PRESCAN.md` 的 Q10/Q11 标注「已核验（theme-09）」；`19-citybound` 的「微观市场」只作需求/行程效用思想参考，不作为可复用市场实现。


## [2026-12-17T20:05] from=theme-02-ecology-biomes type=finding
- 摘要：给 04 章与专题 01/12 的生态侧修订：①04 群系实为「后匹配覆盖前者」（无 break），且 `bog/marsh/swamp` 因 `has_marsh` 全仓从未置真而永不可达，`rocky-wasteland` 必须排首位兜底；②`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:155-156` 在 `if sand >= sand_max` 分支里算 `clay_aeration_loss`（应比较 clay），是实锤静态 bug；③04 只对 `settled_province` 做月度植被弛豫，未定居区永远停在生成理想值——自研上帝沙盒需改为「活跃/半活跃块 + 年度轮询或扰动标脏」。
- 证据：`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`；`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`；`04-songs-of-foss:sote/game/entities/world.lua:405-420`；`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:147-158,201,228-229,307,342-343`；`reports/04-songs-of-foss/DEEP_DIVE_geology_climate_pipeline.md` 纠偏 1。
- 影响范围：蓝图 04 章（04-气候与生态）、12 章存档（生成结果/动态字段分界）、15 章教训；专题 01/02/12。
- 建议：主进程采纳 「对《新世界盒》生态设计的融合修订」R1–R12（见 `synthesis/themes/02-ecology-biomes.md`）；群系统一「显式 priority + 命中即 break + fallback + 可达性测试」；植物通气三变量分支加属性测试。

## [2026-12-17T20:05] from=theme-02-ecology-biomes type=decision-request
- 摘要：生态章（04 草案）需与 CONTRACTS-R0 §C-01（A-01/D-01）对齐并新增生态字段：热层 `TerrainBase` 为 12 字段零填充 16 B（`biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner`），火/冰唯一权威为 `state`（位 0–1 火、位 2–3 冰、位 4–7 stage；`state.fire==1` ⇔ `Burns` 同格条目），`flags` 不再含火/冰位、无 `rsv`；`recover u8 + grazed u8` 放按 64×64 块懒分配的 `EcoDynamic`（2 B/格，仅发生时存在）；`shadow`（Vec<i8>）、`NPP`、`river_flow` 为派生、不入热层/不入档；同时把「生态→文明」改为只读上一月/季冻结的 `RegionSnapshot{foragers_limit, habitability, carrying_capacity}`，避免 02 的隐式半周期滞后（`update_civ_energy` 用上周期环境、`sim_civs` 读本周期生物量，`src/planet/mod.rs:135-151`）。
- 证据：`synthesis/themes/01-worldgen-terrain.md:67-76,285-300`（16 B + EcoDynamic 裁决）；`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148,184-238`；`04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:52,134-148`；`02-gaia-maker:src/planet/mod.rs:135-151`、`src/planet/biome.rs:284-325`。
- 影响范围：蓝图 04 章 §1.2/§7/§10、08 章文明经济、12 章存档 schema；专题 01/02/05/08/12。
- 建议：主进程裁决是否把 `EcoDynamic` 作为蓝图正式结构（含 `recover` 单位=季度、`grazed` 每 4 tick 衰减 1）；将 `RegionSnapshot` 写入 04/08 的接口契约，禁止文明系统直接读本 tick 生态值。

## [2026-12-17T20:05] from=theme-02-ecology-biomes type=finding
- 摘要：生态确定性与空白项：①23-thrive 的 Auto-Evo 被实锤非确定（`new XoShiRo256starstar()`），24-alien 随机来自主机 `rand()`，02/04/21 有未入档或 `Math.random`；自研生态默认应按 D-07 用「主哈希 `hash(worldSeed, 用途, 代, 区域, 物种[, cell/id, tick])` + 仅顺序抽样用入档 PRNG 子流」；②「蝗灾」在 42 份 SUMMARY 与核心 REPORT 全库零实现（`locust` 检索 0），只能作为自研设计并明确标注；02 的自动瘟疫入口是空函数，事件必须注册触发入口与可观测计数；③06-rim-rs 相机驱动的 `update_rate` 会改变同存档结果，生态 LOD 档位必须由逻辑状态推导并随存档保存（同 theme-06 发现）。
- 证据：`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:69`；`02-gaia-maker:src/planet/sim.rs:97`；`04-songs-of-foss` 运行期 `love.math.random`；`21-sandspiel:crate/src/species.rs:905,1024,1158`；`02-gaia-maker:src/planet/plague.rs:46-95`（空 `cause_plague_random` 见 `:36`）；`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`（转引 theme-06）。
- 影响范围：蓝图 05 章调度、12 章确定性/回放、04 章生态事件、14 章测试；专题 05/10/12。
- 建议：把「禁用 `rand()/Math.random/time()` + 哈希 salt 登记 + LOD 入档」写入 12 章硬约束；蓝图 04 的事件清单中把蝗灾标 `[自研设计]`，不要写成某项目已有实现。

## 2026-12-17T20:40 from=theme-07-pathfinding-spatial-index type=correction
- 摘要：`12-mindustry` 寻路预算常量在两份二手材料中写错：`reports/12-mindustry/REPORT.md`（§15 表、§(9)）与 `APPENDIX.md` 表 131/132 写“`Pathfinder` 流场 `maxUpdate=12ms`、`updateFPS=30`”；回读源码实为 `Pathfinder.java:26 maxUpdate = Time.millisToNanos(8)`、`:28 updateFPS = 60`、`:111 refreshIntervalMs = 100`；`12ms/30FPS` 属于 `ControlPathfinder.java:82,84`（HPA* 控制寻路）。其余 Mindustry 常量（256 队伍缓存、100 ms 节流、1 s 失效检查、`Pathfinder.java:201` “super slow”注释、`ControlPathfinder.java:126-130` 主线程读/后台写的危险注释）回读一致。
- 证据：`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,28,111`；`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:82,84,85`；`reports/12-mindustry/REPORT.md` §15/§(9)；`reports/12-mindustry/APPENDIX.md:131-132`。
- 影响范围：专题 07/05/11、蓝图 13 章预算表、所有引用“流场 12ms 后台预算”的案例。
- 建议：主进程在引用处勘误为“流场 8 ms/场 @60 Hz 循环、HPA* 12 ms/帧 @30 FPS”，并提醒：二手报告里的毫秒常量须回读源码再进预算表。

## 2026-12-17T20:40 from=theme-07-pathfinding-spatial-index type=finding
- 摘要：专题 07 裁决与跨专题要点：①寻路默认“同模拟线程跨 tick 分帧 + 发布式只读”，不学 `12-mindustry` 主线程读、寻路线程写同一 `LongMap`（`ControlPathfinder.java:126-130` 源码注释“very dangerous usage”）；②`06-rim-rs` 对每个工作候选各跑一次 A*（`work.rs:211-233`）是二次瓶颈；工作/目标匹配应先用区域/连通分量预筛（`work.rs:486` 的 region BFS 版本），多候选货源用多源 A*（`13-widelands:src/economy/router.cc:111` `find_nearest`）——供专题 06/09 的工作分配章节引用；③`13-widelands` 寻路状态内嵌图节点，明确“同一经济不可能同时跑两个 RouteAStar”（`routeastar.h:67`），证明并发查询必须让状态归请求所有；④`prototype/sim-core` 已有 `path.rs`（256² A* + 流场）与 `spatial.rs`（10 万点均匀网格哈希）但 `synthesis/blueprint/prototype-results.md` 仍不存在，蓝图 13 章的寻路实测数字目前只能标“待回填”。
- 证据：`synthesis/themes/07-pathfinding-spatial-index.md`（冲突 1–7、C1–C12、§算法速查、行动项 M1–M8）；`06-rim-rs:crates/rimworld_sim/src/work.rs:211,486`；`13-widelands:src/economy/routeastar.h:67`；`prototype/sim-core/src/path.rs:132,273`、`spatial.rs:24`。
- 影响范围：蓝图 02（wb_path crate 与依赖表）、09 章（SA-21…SA-30 的增补）、13 章（预算与实测回填）、专题 05/06/09/11/12。
- 建议：主进程采纳“8×8 空间桶 CSR + 32×32 分区连通 + poll A*（384/2048）+ 共享流场（≤8 场）+ 1 ms/tick PathQueue + 三类失效源”作为 09 章主线；把“工作匹配先分量预筛、禁止每候选 A*”写入 06/07 章硬约束；`prototype-results.md` 产出后回填本专题参数表。

## 2026-12-17T20:20 from=theme-10 type=finding
- 摘要：专题 10 裁决生态演化路线为「三层生态」：① 预设物种目录（SpeciesPrototype 数据表，含 `evolve_from` 加权 DAG）承载“数百种生物”；② 植被功能型 + 顶极/月度弛豫/迟滞相变 + 区域 NPP/承载力慢层承载“生态演替”；③ 仅离屏生态区做年度/代际后台批处理的 Auto-Evo-lite（5–8 个压力、生态位树硬约束剪枝+相对分、叶能量→人口 `pop=energy/individualCost`、灭绝阈值 5、每物种 ≤20 候选、递归 ≤3、默认就地继承父 SpeciesId 只产生 VariantId，跨食性/栖息地/体型档才新建 SpeciesId）。明确不做：24-alien 式 GPU 无适应度开放式演化作主线、Lotka–Volterra 连续方程作运行期生态、每 tick 全量生态、每变体新建物种。
- 证据：`synthesis/themes/10-evolution-artificial-life.md`（共识 1–8、冲突 1/4/6/7、§10.10）；`23-thrive:src/auto-evo/Miche.cs:213-309`、`src/auto-evo/simulation/MichePopulation.cs:399-447`、`src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117`、`simulation_parameters/Constants.cs:1576,1603-1604,1637,1659,1661`；`02-gaia-maker:src/planet/animal.rs:44-158`、`src/planet/sim.rs:198-240`、`assets/planet.params.ron:200-217`；`04-songs-of-foss:sote/game/entities/world.lua:412-415`、`sote/game/economy/diet-breadth-model.lua:65-113`；`01-ashfolk:src/simulation/nature/succession.ts:25-34,72,185-193`；`24-alien:README.md:50`、`source/Data/CellTypeConstants.h:46-63`。
- 影响范围：蓝图 04 气候与生态（生物/群系/演化节）、蓝图 08 文明（种群/承载力耦合）、蓝图 13 性能（分频/Job 预算）、12 存档（Variant/Species/生态位树缓存分区）、专题 02/05/11/12/16。
- 建议：主进程在 04 章新增“三层生态”小节与频率表（逻辑刻/慢层 A/慢层 B/代际/生成期）；把 `SpeciesPrototype / SpeciesVariant / RegionEcology / NicheNode / ExternalEffect` 纳入 `wb_data` 与存档 schema 清单；在 04 章明确“每格/每物种的权威生态状态在 CPU，GPU 仅视觉物理层”；并要求“聚合层必须配套精英个体与事件史”，否则无法支撑“点开查一生”卖点。

## 2026-12-17T20:20 from=theme-10 type=correction
- 摘要：`04-songs-of-foss` 的群系判定语义被 SUMMARY/REPORT 写反：源码是**遍历 `biomes_load_order` 且命中后不 break、后者覆盖前者**（有序表的最后匹配者生效；`rocky-wasteland` 必须排第一才不会被后续覆盖），不是“第一匹配胜出”。这会影响任何照抄“有序范围表第一匹配”到蓝图 04 的写法。
- 证据：`repos/04-songs-of-foss/sote/game/ecology/recalculate-biomes.lua:18-109`（本次回读：循环内仅赋值、无 break）；`reports/04-songs-of-foss/DEEP_DIVE_geology_climate_pipeline_SUMMARY.md` 第 2 条（已纠偏）；`synthesis/themes/10-evolution-artificial-life.md` §10.8/避坑 12。
- 影响范围：蓝图 04 群系规则、专题 01/02/03 中引用 `04-songs-of-foss` 群系表的段落、`synthesis/TERMINOLOGY_GLOSSARY.md` C07 的“加载顺序即优先级”表述。
- 建议：主进程在蓝图 04 群系判定处写明“自研显式 `break` 的第一匹配；`04` 实际是最后匹配覆盖，仅作反例”；在术语表 C07 加注“顺序即优先级，但胜出方向以各项目代码为准（04 为后者覆盖）”。

## 2026-12-17T20:20 from=theme-10 type=correction
- 摘要：两处资料纠错：① `24-alien` README 称 “15 cell types”，源码枚举 `CellType_Count` 为 14 项（含 `CellType_Base` 与 `CellType_Void`，实际功能细胞类型 12 种：Depot/Sensor/Generator/Attacker/Injector/Muscle/Defender/Reconnector/Detonator/Digestor/Memory/Communicator），以代码为准；② `reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md` §8 称 `ConstructorProcessor.cuh:113-114` 的 `processSpawnedSeeds` 用 `return` 而非 `continue` 导致漏处理，本次回读当前快照（commit e3b95be）该函数（`:99-123`）使用的是 `continue`，该缺陷未复现，不应作为避坑证据引用。
- 证据：`24-alien:README.md:50`；`24-alien:source/Data/CellTypeConstants.h:46-63`；`24-alien:source/Engine/Impl/Kernels/ConstructorProcessor.cuh:99-123`；`synthesis/themes/10-evolution-artificial-life.md` 冲突 7/证据锚点 35–37。
- 影响范围：`reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md` §8、专题 10/11/16、蓝图 20 生物图鉴（若引用 ALIEN 细胞类型数）、`CONFLICT_PRESCAN.md` §4.2 术语缺口（24-alien 15 vs 14）。
- 建议：主进程在 `CONFLICT_PRESCAN.md` 术语缺口处标注“已核验：代码 14 项（12 功能）”；在 24-alien DEEP_DIVE 勘误处追加“该 return/continue 缺陷未在当前快照复现”；蓝图生物章节引用时写“12 种功能细胞类型（枚举 14 项）”。

## 2026-12-17T20:20 from=theme-10 type=finding
- 摘要：预扫描 Q4（Thrive Auto-Evo 非确定度）已核验并给出自研修法：Thrive 默认构造器用 `new XoShiRo256starstar().Next64()` 选 `runSeed`，注释明言显式种子不保证整体结果确定；`CalculatePopulation` 仍未传随机种子（TODO）；`FullSpeed` 并行完成顺序影响归约。自研 Auto-Evo-lite 必须：所有随机 `hash(worldSeed, Purpose::AutoEvo.*, generation, regionId, speciesId, sub)`（xxHash64，参考 `23-thrive:src/general/utils/WorldSeed.cs:33,46`）；并行只读、按 `variantId` 排序归约；每代写 `stateHash` 并做“金种子 100 代状态哈希一致”CI；禁用 `thread_rng`/`rand()`/`Math.random`（反例：`24-alien:CudaNumberGenerator.cuh:130` 的原子游标、`21-sandspiel:crate/src/lib.rs:41-48`、`02-gaia-maker:src/planet/sim.rs:96-97` 的 `Sim.rng` 不入档）。
- 证据：`23-thrive:src/auto-evo/AutoEvoRun.cs:53-60,668-702`；`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69`；`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:130`、`resources/docs/evolution.md:50`；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:961-980`；`synthesis/themes/10-evolution-artificial-life.md` 冲突 5/共识 9/附录 D.1；`synthesis/themes/10-evolution-artificial-life.appendix.md` §D。
- 影响范围：`CONFLICT_PRESCAN.md` Q4；蓝图 04 生态（Auto-Evo 随机纪律）、13 性能/调度（Job/归约）、12 存档（种子/派生表/stateHash）；专题 05/12。
- 建议：把“派生随机 + 固定归约顺序 + 代际 stateHash”写入蓝图 13 与 12 的硬性验收条款；在 Q4 处标注“已核验（theme-10）：非确定属实，自研已给修法”。

## 2026-12-17T18:24 from=proto-sim-core type=finding
- 摘要：sim-core 微基准（CA/并行/空间哈希/A*/流场/RNG/存档/实体调度）实测完成，四条影响蓝图的结论：① 2048² 全图单线程 CA 7.74 ms/tick ≈ 大档 8 ms 整步预算的 96%，1024² 1.79 ms ≈ 默认 4 ms 的 45%，必须"活跃块精算 + 远区积分"（静止 2–8 µs、局部笔刷 0.08–0.12 ms、动态期 0.41–0.98 ms）；② A* 384 节点扩展预算只适用 ≤32 格短线（median 8.6 µs，扩展 P50/P95 72/220），长线（~150 格）扩展中位 2525（944/1000 超 384），须用流场（256² BFS 建场 1.96 ms，p95 2.40 ms，回溯 0.5–0.8 µs；共享目标盈亏平衡 ≈5 次长距 A*）；③ 百万实体"分频哈希错峰"只有配合按 (period, phase) 分组存储才划算：分组 0.103 ms vs 全量顺序扫描 0.705 ms vs 预分桶索引 3.09 ms vs 全量+过滤 2.63–3.49 ms；④ 存档 10 万实体 5.34 MiB：手写纯编/解 1.20/1.38 ms、bincode 1.54/2.32 ms，但逐字节 FNV-1a 校验单占 5.52 ms（占总时 80%），校验应改用 CRC32/xxhash/blake3。另：并行 CA（按块双缓冲）2/4/8/20 线程 1.60×/2.8–3.0×/4.7–5.3×/6.4–6.9×，所有线程数与跳过/全量均逐字节一致；空间哈希 10 万点半径查询 1.0–1.1 µs（朴素 81 µs，74×）。
- 证据：`prototype/sim-core/results/run{1,2,3}.txt`（3 次完整运行中位数）、`synthesis/blueprint/prototype-results.md`、`prototype/sim-core/README.md`；机器 i7-12700H（14 核/20 线程，24 MiB L3）/15.8 GiB/Win11，rustc 1.100.1 release；测试期间约 50% 背景负载、run2 有尖峰（波动 >20% 已标注）。
- 影响范围：蓝图《13》§1.3/§1.4/§2/§5/§6、《09》§5/§6/§10、《12》二进制格式校验与 blake3、《02》§3.3/§4；专题 05（分频相位）。
- 建议：主进程在《13》/《09》采纳并标注——"活跃块必须 + 规则避免依赖 tick 奇偶（否则变化块需 2-tick 保留且 3×3 邻块唤醒放大）[待验证]"、"流场共享目标 ≥5 查询即用流场"、"分频实体按相位分组存储、不要用原位 SoA + 桶下标列表"、"存档校验用 CRC/blake3 替代逐字节 FNV-1a"、"<0.3 ms 阶段并行收益有限（8 线程仅 1.9×）"；并在空闲机器上按《13》§12 复测作为正式基线。

## 2026-12-17T21:10 from=theme-04 type=finding
- 摘要：回应 SHARED_CONTEXT Q1：**内核不用 ECS 当数据库**，采用“显式 SoA 列 + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列”；ECS 只存在于 `wb_app` 可见精灵/UI 插值层；Actor 只留作未来联机/跨进程外围服务（不做每实体邮箱）。重访触发三条：① 单步 > 4 ms 且 profiler 显示 ≥30% 耗在多列满载 SoA 的无效读写；② 内容/Mod 要求运行时动态增删组件种类（>50 种新实体类型且字段各异）；③ 第三方 AI 模块以内核系统方式挂接。命中先做 2 周 hecs 0.11.4 在场实体子域对照，不命中不摇摆。
- 证据：`synthesis/themes/04-architecture-paradigms.md` 冲突 1/冲突 7/共识 C04-11/§7；`reports/14-space-station-14/REPORT.md:407-439`（2,233 个 `[Dependency]`、查询仍字典枚举 `EntityManager.Components.cs:2698`）；`reports/16-veloren/notes/rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md`（组件无统一序列化）；`reports/06-rim-rs/notes/rejected/architecture/2026-12-17-ecs-simulation-core-and-central-job-queue.md`；`reports/02-gaia-maker/notes/rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md`；`reports/01-ashfolk/notes/rejected/architecture/2026-12-17-ecs-library-rewrite-for-the-grid.md`；`synthesis/blueprint/ext-research-sim-foundations.md` §1.3/§2.6（SF-03，与 ext 结论一致）。
- 影响范围：`SHARED_CONTEXT.md` Q1；蓝图 02 技术栈与架构 §3.1（需补“被否 ECS 路线最强论据 + 重访条件”）；蓝图 11/13；专题 05/06/11/12/14/19。
- 建议：主进程在 Q1 标“已裁决”，把上述三条重访条件与被否论据写入 02 §3.1；在 02 §2 的测试矩阵加“单线程 vs 8 线程 StateHash 一致 + 切片按固定工作量而非墙钟”两条门禁（来源于 `ext-research-sim-foundations.md` §3.3）。

## 2026-12-17T21:10 from=theme-04 type=correction
- 摘要：baseline 的依赖方向 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path`（C-06/C-07）会误导实现：它暗示 `wb_render` 依赖 `wb_save`、`wb_save` 依赖 `wb_sim`。专题 04 建议改为“分层表 + 一个纯类型契约 crate `wb_api`”：`wb_sim` 依 `wb_core/wb_data/wb_world/wb_path/wb_api`；`wb_save` 与 `wb_render` 都只依 `wb_api`（互不依赖、不依赖 `wb_sim`）；`wb_app` 依 `wb_render + wb_api`（经 `wb_sim` 门面或新增 `wb_engine` 装配拿 `SnapshotFrame`）；`wb_script` 只依 `wb_core + wb_api`；`wb_headless` 依 `wb_sim/wb_save/wb_data/wb_world/wb_path/wb_api/wb_core`（无 Bevy）。
- 证据：`synthesis/themes/04-architecture-paradigms.md` §7.2 依赖表；`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`（模拟 crate 零 Bevy）；`23-thrive:src/general/base_stage/WorldSimulation.cs:36,183`、`MicrobeVisualOnlySimulation.cs:12`（同定义复用表现）；`02-gaia-maker:src/manage_planet.rs:79`、`06-rim-rs:crates/rimworld_app/src/main.rs:116,152`。
- 影响范围：蓝图 02 §3.1/依赖图、蓝图 19 渲染、专题 13（`wb_script`/`wb_mod` 归属）、专题 12（`wb_save` 只消费 `SnapshotFrame`）。
- 建议：主进程把 02 的依赖图改为“表 + `wb_api` 契约层”，并明确 `wb_render`/`wb_save` 不得依赖 `wb_sim`（CI 用 `cargo tree -p wb_sim -e normal` 与 `cargo tree -p wb_render -e normal` 双向门禁）。

## 2026-12-17T21:10 from=theme-04 type=finding
- 摘要：I-01（生物行为脚本/可编程 API）与架构的边界建议：`wb_script` 只依赖 `wb_core + wb_api`，在决策点（`OnThink(interval)`/`OnEvent`/`OnSpawn`/`OnDeath`）接收**只读 `Observation`**（自身组件视图、半径内感知摘要、所属聚落聚合、订阅事件），只能产出白名单 **`Intent`**（Move/Attack/Follow/Interact/Build/Produce/Trade/SetGoal/EmitSignal），经与原生 AI 相同的 `can_*` 校验与 OrderKey 裁决；RNG 只能 `hash(world_seed, script_id, entity_id, tick, purpose)` 派生；每决策 op fuel + 每 tick 脚本总预算（起点 0.1–0.2 ms）封顶；异常/超时/超预算回退原生 AI；脚本状态以 `<script_id, version, blob>` 独立分区进快照。落地顺序 L0 数据 DSL（LifeEvent/Effect/Trait，覆盖 80% 定制）→ L1 沙箱脚本（wasmi/wasmtime 或带 fuel 的 Lua，仅做算法对抗/高级 Mod）→ L2 原生原语（需重编译内核 + `wb_api` 版本化）。
- 证据：`synthesis/ideas/IDEAS_REGISTRY.md:5`（I-01 定义）；`synthesis/themes/04-architecture-paradigms.md` §7.5；`19-citybound` 语义下行与 `cb_planning/src/lib.rs:489,753`；`12-mindustry` 的 `LExecutor`/`@Remote`（报告 §7）；`16-veloren:common/src/rtsim.rs:235`；`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231`（DSL 编译成本地动作）；反例 `10-project-porcupine` 字符串函数名运行时 null、`33-zhulu-rebuild` 补丁空枪。
- 影响范围：I-01 实验室、蓝图 23 联机与 Mod、蓝图 02/19、专题 13/17/19、`TERMINOLOGY_GLOSSARY.md` 脚本绑定（T123）与规则 DSL（T124）。
- 建议：主进程把“Observation/Intent/确定性 RNG/预算/失败回退/状态分区”六条写入 I-01 设计约束；`wb_api` 在 P0 先定 `Observation`/`Intent`/`Event` 三类型再写内核阶段；L1 沙箱的每 tick 预算与 op 上限标为 `[综合推断]`，由原型校准。

## 2026-12-17T21:10 from=theme-04 type=finding
- 摘要：视图层实体策略提醒（供专题 19 与渲染）：Bevy 不会替开发者 despawn 不可见实体；若把 20 万乡民全部 spawn 成 `Sprite`，ECS 提取与可见性开销照样存在。`wb_app` 必须只把“当前档位可见/近景”的稳定 ID 映射为 Bevy 实体（LOD 分档：远景不画个体、中景紧凑精灵、近景全细节），并在 `SnapshotSync` 层维护 `EntityId ↔ bevy::Entity` 映射表；模拟内核始终不感知 Bevy 实体。另：`06-rim-rs`（Bevy 0.19）全仓未用 Event/Observer/States，仅 Resource + `FixedUpdate` + SystemSet 就够；不要因为视图层方便而把模拟语义交给 Bevy 调度器。
- 证据：`synthesis/blueprint/ext-research-rendering-animation.md:246`；`synthesis/themes/04-architecture-paradigms.md` §1.5/§7.2/§7.3；`06-rim-rs:crates/rimworld_app/src/main.rs:116,152,235`；`23-thrive:src/microbe_stage/MicrobeVisualOnlySimulation.cs:12`；`02-gaia-maker:src/manage_planet.rs:79`。
- 影响范围：蓝图 19 渲染/UI、蓝图 13 性能、专题 19、`SHARED_CONTEXT.md` Q2。
- 建议：在 19 章明确“可见实体映射表 + 分档 LOD + 不 spawn 不可见个体”为硬约束；把 `wb_app` 的 Bevy 实体数纳入性能预算（例如 ≤ 5,000 个可见实体），并给 `wb_sim` 保留“切档事件”而非让渲染层直接读内部列。

## 2026-12-17T21:45 from=theme-19 type=finding
- 摘要：专题 19 表现层/工具链裁决：① 硬规则=模拟内核零引擎依赖、可无头、渲染只读快照/增量帧（`06-rim-rs:crates/rimworld_app/src/view.rs:141-152`、`23-thrive:src/engine/common_systems/SpatialAttachSystem.cs:43-70`、`01-ashfolk:src/game/world-mirror.ts:114-125`、`20-powder-toy:src/simulation/Simulation.h:86-116`）；② 表现层契约“状态增量为主、语义下行为辅”：地形/个体/粒子走 revision typed-array 增量帧（`01`/`12`），建筑/道路/聚落走语义事件 + 客户端程序化几何（`19-citybound:cb_browser_ui/src/lib.rs:66-90`、`15-ss14-docs` Appearance/Visualizer）；③ 视图选型：Bevy **0.20.1**（新项目；已按 0.18 动工则精确锁 `=0.18.1`），像素相机自研（移植停更 `bevy_pixel_camera` `pixel_zoom.rs`），L0 瓦片用自研分块 mesh（共享角点+3×3 角块 5 型），精灵先内置 `Sprite` 由原型 B4/B5 实测阈值决定是否自研 48 B 批次，2D 光照自研单 pass（借用 `bevy_light_2d` 衰减/SDF 结构，不做逐墙遮挡），粒子基准用无状态着色器；④ UI：玩家 HUD 用 `bevy_ui`，`bevy_egui` 仅 debug；中文像素字体 Fusion Pixel（OFL，12/24 px，`FontSmoothing::None`）+ Noto 正文，字体句柄 ≤2；图标 Aseprite 像素直出（SVG 只草稿），清单由注册表并集派生；⑤ 神力一律 `PowerOp` 命令 + `powers.ron` + 纯函数 `resolve` 预览 + 单点 `apply` + `Receipt/RefuseReason`，WorldBox 五委托只作外部桥适配；⑥ 调试内建 F3/数据视图/类型化 DevConsole/检查器/编年史/`--play` 脚本回放/截图回归/`--headless bench`。
- 证据：`synthesis/themes/19-rendering-ui-god-tools.md`（§共识 C1–C18、§分歧 1–8、§算法 P1–P8、§证据锚点 1–82）；`synthesis/blueprint/ext-research-rendering-animation.md:10-23,118-127,195-209,340-411,481-501`（RD-01/05/06/10–18/21/23）；`synthesis/blueprint/art-baseline-research.md:9-22,30-90`（8×8 瓦片、28×28 图标、416 帧角块、截图基线 3.5/14/48）；`synthesis/blueprint/ext-research-art-tools-assets.md:10-24`；`synthesis/blueprint/research-weather-disaster-powers.md:774-1011`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-75`；`15-ss14-docs:src/en/robust-toolbox/toolshed.md:29-50`。
- 影响范围：`SHARED_CONTEXT.md` Q2（渲染路径）与 Q6（性能预算）；蓝图 02 技术栈/依赖图、10 渲染与像素美术、11 UI 与图标、13 性能、19/21 章；专题 03/05/11/12/13/14/18/20。
- 建议：主进程在 Q2 标“已裁决（Bevy 0.20.1 或锁 0.18.1 + 自研 pixel_camera/分块瓦片/光照）”，并在 02 写版本锁定 ADR（`=x.y.z` + `Cargo.lock` + 升级独立 PR 重跑截图回归）；把 `prototype/render-demo` B1–B12 列为 Q6 的前置实测；10/11 章按 RD-01/05/06/10–18/21/23 与 ART-11/24/28 改写。

## 2026-12-17T21:45 from=theme-19 type=correction
- 摘要：与 theme-04 的 `wb_api` 契约层建议对齐：专题 19 的 `FrameDelta`/`ViewSource`/`PowerOp`/`PowerHandler`/`Receipt`/`RefuseReason`/`FxEvent`/`OverlayLayer`/`Tool`/`Pickable`/`DebugPanel` 等纯类型应定义在 `wb_api`（不依赖 Bevy 或模拟实现），`wb_sim` 与 `wb_render` 各自实现；`wb_render`/`wb_save` 只依赖 `wb_api`，不得依赖 `wb_sim`（CI 双向 `cargo tree` 门禁）。另三条实现风险写入蓝图：① Bevy 不会自动 despawn 不可见实体，`wb_app` 必须维护 `EntityId↔bevy::Entity` 映射并只映射当前 LOD 档可见实体（建议可见实体上限 ≤5,000 起步）；② 20k×16×24 px 在原生 1080p 约 3.7× 屏幕像素，与“过绘 ≤2.5×”冲突（`ext-research` RD-23），需联动“可见实体上限/过绘上限/LOD 切换”或走 480×270 RT；③ 截图回归基线避开 LOD 滞回门槛（4/16），改 3.5/14/48 并固定档位（`art-baseline` ART-24）；字体每（字体,缩放后字号）各建一张图集（`ext-research` §6.4），字号档位与字体句柄数必须设上限并进原型 B9。
- 证据：`synthesis/themes/19-rendering-ui-god-tools.md`（§行动项 M1/M3/M5/M7/M10、§算法 P1/P4/P8）；`synthesis/blueprint/ext-research-rendering-animation.md:246,481-501,565-575`（§4.7、B9/B10、RD-14/23）；`synthesis/blueprint/art-baseline-research.md:20,78-79`；`synthesis/blueprint/INBOX.md`（theme-04 2026-12-17T21:10 `wb_api` 条目）。
- 影响范围：蓝图 02 §3.1 依赖图、10 §9 预算、11 §6/§9、13 性能、19 渲染；专题 04/11/12/13/19。
- 建议：主进程在 02 依赖表加 `wb_api` 并把 19 章的 trait 草案归入 `wb_api`；13 章预算表补“可见实体上限 × 过绘 × LOD”联动约束与 RT 模式对照；10 章截图基线改 3.5/14/48 并固定档位。

## 2026-12-17T21:45 from=theme-19 type=finding
- 摘要：预扫描疑点 Q20/Q27 核验结论：① Q20（`08-dwarfcorp` 后台线程建 GPU 资源）——`ChunkManager.cs:178`/`VoxelChunk.cs:105-127` 仅以 `PrimitiveMutex` 保护，未做线程归属，风险成立（静态证据，未运行）；自研硬规则=工作线程只产 CPU 顶点数组、主线程创建/上传 GPU 资源。② Q27（`32-worldbox-mcp` 0.5.0/0.6.0 仅静态证据）——专题 19 引用的 32 锚点均为桥自身源码（`PowerDelegateSelector.cs:45-75`、`InvokePowerCommand.cs:157-180`、`MainThreadDispatcher.cs:42-70`，已回读 `repos/`），不依赖真机；WorldBox 内部 `GodPower` 五委托/`current_brush`/暂停三条件为第三方反编译笔记（证据等级中），不得当自研 API 契约；自研用 `PowerOp` 命令 + 稳定能力发现，桥只做适配。③ `16-veloren:server/src/sys/entity_sync.rs:276-297` 已回读确认距离分频 `32/16/8/6/3/2/1` 帧与 `(tick+id)` 错峰，可作渲染/同步 LOD 的旁证（非 2D 像素渲染直接证据）。
- 证据：`synthesis/themes/19-rendering-ui-god-tools.md`（§分歧 6、§预扫描疑点回应、§证据锚点 60–63/78）；`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-70`；`32-worldbox-mcp:docs/game-api-notes.md:187-244`；`08-dwarfcorp:DwarfCorp/World/ChunkManager.cs:178`（报告锚点）。
- 影响范围：蓝图 10/13/19、专题 13/14/20、`CONFLICT_ADJUDICATION.md` Q20/Q27。
- 建议：主进程在裁决表把 Q20 标“静态证据成立（按反例处理）”、Q27 标“桥自身已核验、WorldBox 内部仍为中置信”；把“GPU 资源主线程上传”写入 13 章硬规则。

## 2026-12-17T18:36 from=theme-12 type=finding
- 摘要：专题 12 校核《草案 12-确定性存档与重放》后建议 6 处修订，均不推翻现有骨架：① 存档 19 段加“段目录 TOC + 每段 version/flags/offset/raw_len/section_hash + 尾 file_hash”，meta 段用 JSON 供菜单/迁移说明；新增 `chunks_state`（活跃块/积分模式）、`mods`、`patches` 段；② 头显式写 `format_major/minor` 与三分指纹 `rule_hash / content_hash（含影响模拟的字段值，不只名字）/ generator_fp`；③ 回放补 NWRP v1 文件格式（头含 build/content/rule/gen 哈希 + 内嵌初始快照 + tick/seq 命令 + 周期 StateHash + End；`--record/--verify/--diff`；失步落 desync 包：首分歧 tick/phase/entity + 双份状态 + 最近 32 条同步事件）；④ 迁移补“内容 ID 迁移表（RON old→new/null）+ 每个历史 major 旧档金样夹具”；⑤ 不变量新增 D9 镜头/活跃块不变性、D10 速度/暂停不变性；⑥ §11 扩成“项目群可抄/禁抄”两表（禁抄 Rim-rs serde(default)+DefId 下标、DwarfCorp TypeNameHandling、Mindustry legacy if、Veloren rtsim 版本不符清空、Porcupine Parameter.ToJson 首键）。
- 证据：`synthesis/themes/12-save-determinism-replay.md`（D12-01/02/06/07、A4/A5/A6、行动项 S1）；`synthesis/themes/12-save-determinism-replay.appendix.md` §B（草案逐节校核表）；`12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88,604-676`；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158`；`01-ashfolk:src/simulation/saved-world.ts:204-224,335-344`；`13-widelands:src/logic/replay.cc:53-56,201-268`。
- 影响范围：蓝图 12 章（主改）、13 章（8 MiB 预算/活跃块积分）、14 章（测试矩阵）、专题 05/11/14。
- 建议：主进程把 6 条写入 `synthesis/CONFLICT_ADJUDICATION.md` 的存档/确定性裁决，并在重写 12 章时按附录 B 的表逐节合入；回放格式与 D9/D10 列为 M1–M3 的验收项。

## 2026-12-17T18:36 from=theme-12 type=conflict
- 摘要：新增跨领域冲突 **D12-08：草案 13 的“活跃块精算 / 非活跃块 `Integrated{last_tick}` 积分 + 激活补结 + 按块错相”与确定性不变量冲突**。若积分/补结与逐步精算不等价，或激活顺序影响随机/ID 消耗，则“与相机/帧率无关”失效；`06-rim-rs` 的相机 `update_rate` 也是逻辑更新率随视野变化的先例。裁决：积分必须是 `(权威状态, last_tick, now_tick, chunk_params)` 纯函数且与逐步语义等价；随机用 `hash(seed, sys, chunk_id, tick, salt)`；存档持久化每块 `SimMode/last_tick`；新增 D9 测试（全图常热 vs 默认热块+相机来回移动，同 tick `world_hash` 相同）。若做不到等价，降级为“按预算分帧但每 tick 同函数”的延迟结算（SS14 游标模式）。
- 证据：`synthesis/themes/12-save-determinism-replay.md` D12-08/D12-04；`从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:143-165`；`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42,72-89`；`01-ashfolk:docs/plan.md:48-79`（前作活跃顺序/访问顺序 bug 经草案 12 §2 转述）；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-700`（3ms 预算+游标）。
- 影响范围：专题 05（调度/活跃块/倍速）、专题 11（性能/并行）、专题 12、蓝图 12/13/14 章。
- 建议：在 13 章 `SimMode` 段落写明上述约束；M3 前先在 `wb_headless` 加 D9 原型测试；若积分无法等价，更新 13 章预算模型（承认远区成本 > 0）。

## 2026-12-17T18:36 from=theme-12 type=finding
- 摘要：确定性应分级表述并写入总纲术语：**L1=同构建同平台同种子同命令→逐字节一致（《新世界盒》首版硬门禁）**；**L2=跨平台/跨构建一致（Project Alice 自研 sqrt/acos/sin/cos + 双实例 10 年夹具；Ashfolk 仅同 V8）**；**L3=全定点（仅联机锁步/哈希对比失败时对概率、坐标热点启用，不作默认）**。同时确认 Ashfolk 的 “No per-version save migrations”（`docs/plan.md:689-690` 已核验）是“生成器主导全图地形”的特例，不能作为自研默认；自研默认必须有迁移链 + 旧档夹具。
- 证据：`synthesis/themes/12-save-determinism-replay.md` D12-01/03/04；`17-project-alice:tests/determinism_tests.cpp:77-91`、`src/gamestate/system_state.hpp:890`；`01-ashfolk:src/generation/generation-fingerprint.ts:45-111`、`docs/plan.md:80-101,685-694`；`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`。
- 影响范围：蓝图 00（铁律 5 表述）、02（§5 确定性清单）、12 章、专题 14（联机路线）、术语表 T36/T48。
- 建议：02 章确定性清单加“L1 硬门禁 / L2 目标 / L3 可选”三档与 `build_hash/content_hash/generator_fp/rule_hash` 四指纹；术语表 T45 补“消息回放（Message Replay，SS14）”与 T48 补 RuleHash/GeneratorFingerprint 子类；联机 P1 用权威主机+事件镜像，锁步留 P2。

## 2026-12-17T18:36 from=theme-12 type=correction
- 摘要：回查 `repos/` 发现多个报告/SUMMARY 的锚点路径或行号需校正（供专题/分册/蓝图引用时避免断链）：`17-project-alice` 的 `serialization.cpp`、`commands.cpp` 在 `src/gamestate/` 下（非 `src/serialization/`、`src/network/`）；`05-stella-dei` 的 `planet.zig` 在 `src/simulation/` 下；`26-worldengine` 的 `model/world.py`、根目录 `worldengine/World.proto`；`11-porcupine-fork` 的 `Scheduler.cs` 在 `Assets/Scripts/Models/Scheduler/`；`20-powder-toy` 的 `tpt-rand.cpp` 在 `src/common/`；`22-sands-of-rust` 的 `compute.frag` 在 `shaders/`；`06-rim-rs` `sim.rs` 的 `rng: Rand` 实测在 `:150`（SUMMARY 写 155）。另：`reports/12-mindustry/` 无 `DEEP_DIVE_netcode_entityc*.md`。
- 证据：`synthesis/themes/12-save-determinism-replay.appendix.md` §C（105 条锚点核验台账、路径校正汇总）；各 repo 实际文件存在性与首行文本。
- 影响范围：专题 04/05/11/14/15 与所有引用上述锚点的分册/蓝图。
- 建议：后续做锚点脚本校验时按“符号名检索”而非仅行号；在主进程的锚点审计脚本里允许 `src/gamestate/` 等别名映射，并对缺失 `DEEP_DIVE_netcode_entityc*.md` 的任务引用改为 `REPORT.md` §9–10。

## 2026-12-17T19:05 from=theme-18 type=finding
- 摘要：专题 18 推荐《新世界盒》地图工作台路线：锁定 1024² 方形瓦片 + 64×64 逻辑区 + 256² 粗格气候；生成期“步骤表 + 每步子种子冻结 + 轻物理/数据表”；编辑期“单一写入口 + 临时锁 + 四级重算（T0 单格 / T1 去抖有界 / T2 粗格气候 / T3 快照回滚）+ 命令式逆补丁撤销”；表现层“覆盖层注册表 + 每格标量→调色板 LUT + 分块纹理/GPU shader”；命名“语义 Meaning × 中文名基词库两步法 + 盐值三级去重”。首版不引入 Voronoi/icosphere 作为核心网格。
- 证据：`synthesis/themes/18-map-generators-editors.md`（§一句话结论/§共识/§算法 P1–P8）；`25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`、`src/model/society/names/meanings.ts:163-196`；`26-worldengine:worldengine/generation.py:218-233`；`04-songs-of-foss:sote/game/climate/utils.lua:124-196`；`01-ashfolk:src/simulation/world/water-recomputation.ts:11,101-117`；`32-worldbox-mcp:docs/game-api-notes.md:15-32`；`02-gaia-maker:src/overlay.rs:38-106`；`05-stella-dei:src/simulation/planet.zig:182-188`。
- 影响范围：蓝图 04 气候生态（粗格气候/覆盖层数据源）、13 性能（分块纹理/四级重算预算）、19/新增地图编辑器章、12 存档（生成器版本/指纹/sidecar）、专题 01（生成管线）、03（元素层与覆盖层）、08（疆域/冲突图层）、12（存档字段/版本）、19（渲染/UI）。
- 建议：主进程在蓝图“地图编辑器/覆盖层”章节按此路线落稿；将“冲突/疆域”覆盖层的数据源定为专题 08 的政体/外交/战争状态 + 单位存在 + 边境邻接的派生场（[综合推断]，需 08/19 对齐）；把 T1 有界重算半径列为原型实测项。

## 2026-12-17T19:05 from=theme-18 type=correction
- 摘要：更正三处项目结论：(a) `26-worldengine` 的“雨影”在 0.20.0 未实现——`precipitation.py` 全文不读 elevation/风向/海洋距离，README/copilot 指南的 rain shadow 宣称不实（Q14 已核验属实，非推断）；(b) `04-songs-of-foss` 群系匹配实际是“最后一个匹配覆盖”（`recalculate-biomes.lua:18-109` 无 break），报告正文“第一个匹配者胜出”应改为“有序表 + 最后匹配覆盖，rocky-wasteland 必须排第一”；(c) `25-fantasy-map-generator` 没有全局 undo/redo（仅 7 个绘制编辑器共享的 100 步逆补丁 + 高度图模板 restoreHistory + assistant apply/undo），且全仓无 Web Worker（仅 PWA Service Worker）。
- 证据：`26-worldengine:worldengine/simulations/precipitation.py:31-109`（已回核）；`reports/04-songs-of-foss/DEEP_DIVE_geology_climate_pipeline_SUMMARY.md:10`；`25-fantasy-map-generator:src/controllers/paint-editor.ts:51-63`（已回核）、`reports/25-fantasy-map-generator/REPORT.md:576-581`、`src/app/lifecycle.ts:43`。
- 影响范围：专题 01（26/04 生成）、专题 18、蓝图 04 气候章；凡引用“26 有雨影”“04 首匹配群系”的文字需按此修正。
- 建议：主进程在 `CONFLICT_PRESCAN.md` 顶部修订记录登记；专题 01/02 引用 04 群系顺序时注明“最后匹配覆盖”。

## 2026-12-17T19:05 from=theme-18 type=finding
- 摘要：WorldBox 反编译笔记给出的硬约束（第三方反射，证据中）：方形网格 `WorldTile[,] tiles_map` + `tiles_list`；`WorldTile{main_type, top_type, Height, x, y, _units}`；`zone×64`（`generate_world` 默认 4×4=256²、最大 16×16=1024²）；`TileTypeBase` 自带 `step_action + step_action_chance + force_edge_variation`；`WorldTile.setTileType` 为单一写入口（内部脏标记/邻接重算/统计）；`paint_tile` 是 O(r²) 圆盘逐格写入；另有 5 个 `GodPower` 委托与 `Config.current_brush="circ_N"` 注入。生成算法/图层渲染/撤销实现不可见，不得当作已知。
- 证据：`32-worldbox-mcp:docs/game-api-notes.md:15-32,121-145,207-215`（已回核）；`mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:156-202`；`Commands/Control/GenerateWorldCommand.cs:14-24,55-71`；`Commands/Action/InvokePowerCommand.cs:360-425`。
- 影响范围：蓝图 02 技术栈/17 数据模型/地图编辑器章、专题 13（Mod/反射）、19（GodPower/渲染）。
- 建议：在蓝图“WorldBox 兼容/对标”处采用“zone×64 三级分块 + 双层 tile + 独立 Height + 单入口 setter + 数据化 tile 行为 + 圆盘笔刷”的约束表；不要在任何章节写“WorldBox 的生成算法是……”。

## [2026-12-17T20:10] from=theme-16-social-simulation-narrative type=correction
- 摘要：纠偏专题 06 两处：① `27-neighborly` 的 `GetDivorced/BreakUp` 概率式 `(0.5+(1−r))/2` = `0.75−0.5r`（[0.25,0.75]），并非恒 ≥0.5“已婚者每月必被抽”；仅 `r≤0.5`（romance≤0）时过线（`27-neighborly:plugins/default_events.py:612-630`；`reports/27-neighborly/DEEP_DIVE_social_events_story.md:150-151`）。真正高频源是 `StartDating.partner_already_dating` 对已婚/已恋只给 0.05（仍入分母）、`GetMarried.instantiate` 不检查对方婚姻、`DepartDueToUnemployment` 不检查失业/年龄、无冷却/互斥（深挖 §1.7 #3/#4/#9）。② 该事件系统是**每月**一次（`Simulation.step()` 月步进），不是“每小时”。
- 证据：`synthesis/themes/16-social-simulation-narrative.md` 冲突 5；`27-neighborly:src/neighborly/plugins/default_events.py:400-425,612-630`；`src/neighborly/simulation.py:511-514`；`src/neighborly/systems.py:782-835`。
- 影响范围：专题 06 的 K1/K5 与共识、蓝图 08 章个体 AI/关系、专题 16。
- 建议：主进程在蓝图 08/06 写“概率阈值 + 硬守卫（年龄/婚姻/亲属/冷却/互斥/每季 1 件）”，不要写“恒 ≥0.5”；`CONFLICT_PRESCAN` G07/G19 引用处同步修正。

## [2026-12-17T20:10] from=theme-16-social-simulation-narrative type=finding
- 摘要：专题 16 裁决：① 社会叙事统一为**一份只追加 `EventRecord`（seq/tick/kind/parent_seq/actors/place/importance/tags/data/text_key/args）+ 个体层考虑式 LifeEvent + 宏观层 DF 式多态历史事件/集合 + 分层 `ChronicleEntry`（Permanent/Important/Minor，10 年裁剪，软上限 600/政权、2000 全局）+ 自建 Story Sifting**；② 42 份材料 Story Sifting **零实现**（`27` 明确无；`37` 对 tarn/sifting/metadata 检索 0 命中），首版应做 5–10 条模式 + salience（类型权重/中心度/波及/稀有度/时间跨度）+ 模板/LLM 只读事件 ID；③ Tarn Adams 原则只能写“DF 结构证据 + 二手归纳”，不可伪造一手引文；④ 事件记录应为 `execute → record → notify`（修 `27` 先记录后执行），`seq` 提交时分配（`27` 候选构造即分配 `event_id`，稀疏且非执行序）。
- 证据：`synthesis/themes/16-social-simulation-narrative.md` 冲突 1–8、算法 P1–P5、锚点 1–107；`27-neighborly:src/neighborly/life_event.py:288-339`、`systems.py:782-835`；`36-df-structures:df.history_event.xml:153-175`、`df.history.xml:233-252`、`df.history_collection.xml:28-70`；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；`37-procgen-links:external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`。
- 影响范围：蓝图 06 章（个人史/关系/情绪）、08 章（编年史/王朝/外交）、17 章 LLM、22 章（宏观历史与涌现叙事）、专题 06/08/12/17。
- 建议：蓝图 22 章按“事件账本 → 分层编年史 → Story Sifting → 模板/LLM 润色”落稿；06 章 `Event` 与 22 章 `ChronicleEntry` 统一 `seq/parent_seq/text_key/args/data` 字段；将 `research-humans-labor-civ-economy.md` §4.8 的 `StoryPattern` 预留升级为独立 crate `wb_sim::narrative`。

## [2026-12-17T20:10] from=theme-16-social-simulation-narrative type=finding
- 摘要：规模与存储裁决（供 12/13 章）：按草案 1 年=400 tick、季=100 tick、20k 具名 × 1.5 事件/季估算，百年约 1,000–1,500 万事件；建议事件账本分段列式——热段最近 2 年（约 24 万条、~8 MB）、温段 20 年（~240 万条、~25–40 MB）、冷段按年分块 + zstd（~1,000 万条、~60–120 MB，6–12 B/条），`by_actor` CSR 倒排 + `by_kind` 位图 + `by_place` + `parent→children`；sifting 用 `cursor_seq` 增量、编年史十年裁剪。该容量表为算术推导，需 `wb_headless bench` 实测。
- 证据：`synthesis/themes/16-social-simulation-narrative.md` 算法 P5 与参数表；`从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:146,429,448-458`（1 年=400 tick、季=100 tick、LifeArchive/Event 预算）；`从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:18`（1×=10 tick/s）。
- 影响范围：蓝图 12 存档（事件账本分区/压缩/索引）、13 性能（bench 项 `bench_chronicle_compact`/事件查询）、06/08 章数据结构。
- 建议：12 章为 `events`/`chronicle`/`story_threads`/`relation_edges` 增设独立分区与版本；13 章增补“查某人一生 < 5 ms、按类型+年 < 20 ms、十年裁剪 < 2 ms（目标）”基准与 `wb_headless bench` 用例。

## [2026-12-17T20:10] from=theme-16-social-simulation-narrative type=correction
- 摘要：补充 `27-neighborly` 深挖对蓝图 06 章的硬约束（避免照抄反例）：`get_relationship` 查询自动建边（`helpers/relationship.py:74-97`）；`remove_social_rule` 误调 `add_rule`、`AddSocialRule.apply` 丢 `is_outgoing`（`helpers/relationship.py:206`、`effects/effects.py:216-222`）；`JobRole.check_requirements` 恒真（`components/business.py:308-310`）；规则只在建边时快照、不随目标特质变化重评；`interaction_boost` 恒 1；常去地点只增不减且 `FrequentedBy` 不互逆；`Death` 的 `DepartSettlement` 漏 dispatch、店主死亡不关店；`event_id` 稀疏；`GlobalEventHistory` 强引用；名字带 `(uid)` 污染文本；`to_dict` 丢 `_data`。
- 证据：`reports/27-neighborly/DEEP_DIVE_social_events_story.md` §0/§1.6/§1.8/§2.4/§3.1/§8；`synthesis/themes/16-social-simulation-narrative.md` 避坑 1–25；`27-neighborly:src/neighborly/helpers/relationship.py:200-215`、`components/business.py:305-312`。
- 影响范围：蓝图 06 章（关系/社会规则/个人史）、08 章（职业/企业生命周期）、专题 06/13/20。
- 建议：06 章采用“查询时评估规则 + 单一领域服务（RelationService/JobService）+ `try_get_*` 只读路径”；避坑红宝书收入“查询即写入”“声明了但不接线（check_requirements/NeedState）”“先记录后执行”三条。

## [2026-12-17T20:45] from=theme-17-llm-agent-world-sim type=finding
- 摘要：专题 17 对 Q5（LLM 叙述层定位）给出可落稿裁决：LLM 只作“可选、默认关闭”的叙事/外交表演与独立裁判/低频策略提案/命名与设定重写外挂（`wb_narrative` crate，feature=`narrative`）；规则层独享世界写权；契约 `Proposal → Adjudication → Fact/NarrativeLog`；默认走零 LLM 模板事件层；录制回放把 LLM 输出作为 `ExternalInput`，`NarrativeLog` 不进 `world_hash` 但进存档段 21、外部输入进段 22；每世界日 `max_calls=400`/`max_tokens=300k` 硬熔断；LLM IO 全在后台线程、只在 `Phase::Command` 收割，请求带 `generation=(world_id,epoch)` 以便读档/换世界取消旧结果。依据：28（`src/classes/ai.py:50-120`、`action_mixin.py:74-124`、`event.py:14-40`、`event_storage.py:91-150`、`event_renderer.py:10-42`、`test_mode_fallbacks.py:41-77`）、29（`backend/app/services/ai_service.py:622-701,847-890,924-960`、`game_engine.py:296-318,580-640,743-773`）、30（`server.js:12-26,228-272,326-412`）、33（`Scripts/Interop/LlmEmperorService.cs:68-96,220-262`、`LlmCommentStore.cs:24-46`、`Scripts/Persistence/ZhuluSaveCore.cs:294-306`）、13/17 回放纪律、32/34 权限与单权威。
- 影响范围：蓝图 24-LLM叙述层（新增）、02 技术栈（新 crate `wb_narrative` 依赖 `wb_api/wb_core/wb_save`、不依赖 `wb_sim`）、12 存档（段 21/22、`CommandKind::Narrative`、`Issuer::Narrative`）、14 测试（LLM-T01…T16）、16 路线（LLM 列为 P2 可选）、06/16 专题。
- 建议：主进程把 Q5 关闭为“可选模块 + 默认关闭 + 离线可复现（录制/回放）+ 硬预算熔断”，并把 24 章接口草案（`TaskSpec/ProposalEnvelope/Adjudication/Fact/NarrativeRecord/ExternalInput`）与 D9 不变量合入蓝图；多人默认“房主/排序者统一调用并广播 NarrativeRecord，各端只做本地化展示”（O-07 建议，`[推断]`）。专题 17 主文件：`synthesis/themes/17-llm-agent-world-sim.md`（约 17,550 中文字，95 条锚点）。

## [2026-12-17T20:45] from=theme-17-llm-agent-world-sim type=correction
- 摘要：预扫描 Q15/Q16/Q17 的源码级核验结果（均未运行，仍为静态）：Q15 已确认——`28` 的 `RelationResolver` 在 `src/` 内零外部调用（`src/classes/relation/relation_resolver.py:23,68,177`）、`phase_handle_interactions` 为空壳（`src/sim/simulator_engine/phases/social.py:7-15`）、`MutualAction.step` 用 `loop.create_task` 且无 cancel（`src/classes/mutual_action/mutual_action.py:358-388`）；Q16 已确认——`29` 的 `at_war_with` 全仓仅 `backend/app/services/game_engine.py:851-856` 在同盟防御时写入、无开战入口，裁判提示词枚举 `trade|military|diplomatic`（`ai_service.py:868`）与引擎奖励 `commercial/diplomatique/militaire`（`game_engine.py:624-625`）不一致导致奖励恒 0，旧 `/action` 坏仍为报告推断；Q17 已确认——`30` 服务端把标量大类包成 `{"数值":n}`（`server.js:254-259`）而客户端直接写标量（`public/index.html:560-583`）、warnings 文案称重置为 0 实际继承旧值（`server.js:392-412` vs `:202-219`）、`cors()` 全开且 `DEFAULT_API_KEY` 回退（`server.js:286-300`），但“在线部署可借用默认 Key”仍为静态推断。
- 影响范围：`synthesis/CONFLICT_PRESCAN.md` Q15–Q17、Top-30 #22/#27/#23、G11；07/20 专题；主进程冲突裁决。
- 建议：在 CONFLICT_PRESCAN 对应行追加“专题 17 已静态复核（未运行）”；第 24 章“禁止照抄”收录 28 死路径（RelationResolver/history_influence/空壳相位/孤儿任务/全局表原地改/显示名参数/拒因不回灌/两处绕过网关）、29 死路径（at_war_with 无入口/枚举漂移/静默归零/except: pass/只展示不生效/数据 714 不对称）与 30 死路径（双端 sanitize 漂移/fallbackKeys 死分支/无存档无超时无 max_tokens/开放 schema 键漂移/共享 Key）。

## [2026-12-17T20:45] from=theme-17-llm-agent-world-sim type=finding
- 摘要：跨专题确定性联动：非确定性 LLM 输出必须落快照（`33` 注释“读档重请求会让历史评语翻变，这比没有评语更糟”，`LlmCommentStore.cs:24-46`、`ZhuluSaveCore.cs:294-306`）；`28` 的 29 相位管线同月事件在 `finalize_step` 才入库，后续相位读不到当月新事件（`finalizer.py:16-56`，因果延迟一个月）；`03-worlds` 只有瞬时 toast、无持久编年史（`World.cs:2272-2285`）；`27-neighborly` 只导出不读档、无 Story Sifting。结论：自研应让 `Fact`/`FactLog` 当 tick 可见（`Phase::Event` 产 `FactSlice`），`NarrativeRecord` 下一 tick 生效；叙事与 LLM 结果进快照但 `world_hash` 只覆盖规则事实；零 LLM 的确定性“概率考虑式人生事件”公式（基率+正分项均值、0 否决、≥0.5 阈值加权抽签，`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`）可作为 LLM 缺省/降级基线。
- 影响范围：蓝图 05 调度/相位、12 存档与回放、22 宏观历史与涌现叙事、24 LLM 层、14 测试；专题 05/12/16/17/20。
- 建议：12 章把“叙事日志/外部输入”列为仅进存档不进 `world_hash` 的段落并加 D9 `replay_llm_recorded`；22 章以 `FactLog` + 故事筛选（自建，非 LLM）为地基，LLM 仅做扩写且带 `cited_fact_ids`；16 章测试矩阵纳入 LLM-T01…T16（解析向量/回放 strict/超时/401 熔断/预算耗尽/候选外 ID/读档不重调/注入/代际取消）。

## [2026-12-17T20:45] from=theme-17-llm-agent-world-sim type=finding
- 摘要：材料空白与边界提醒：① `synthesis/ideas/I-01-scriptable-creature-api/` 当前为空目录（无 README/草案），无法与本专题对齐脚本 API；临时边界沿用专题 06 S6（脚本只扩展考虑项/权重/Effect/节点元数据，不进每 tick 热路径，不得直接改世界）；LLM 同理。② `37-procgen-links` 的 Generative Agents 仅有 README 级证据卡（`external/20-generative-agents.md:1-27`，明确未读代码、不含记忆检索/反思机制），只能引用“25 智能体/10 秒一步/fork+replay/API 限流挂起/成本高”，不得写成“已实现记忆流/反思”。③ 32-worldbox-mcp 的多智能体会话层是外部 MCP 桥（4 角色 10 权限位、回合门、有界消息总线、`objective_status` 只给原子指标不评分，`Session/Permission.cs:3-60`、`MessageBus.cs:18-60`、`Commands/Meta/ObjectiveStatusCommand.cs:40-70`），不是游戏内 NPC LLM；可迁移到“AI 导演/多 AI 玩家”，但多人 LLM 权威（房主统一调用并广播 vs 各端本地生成）仍无实测，保持 O-07 开放。④ 三项目均无每世界硬预算熔断与录制回放，专题 17 默认值（并发 4、每日 400 次/300k tokens、单任务超时 20s、解析重试 2）为设计建议，需原型实测校准。
- 影响范围：蓝图 24 章、13 章（Mod/脚本边界）、14 章（测试与基准）、16 章路线；ideas I-01、专题 06/13/14/20。
- 建议：主进程在 I-01 立项前冻结“脚本只扩展四类 + 不进热路径 + 只读快照 + 派生随机流 + 事务 Effect”五条（同专题 06 S6），并让第 24 章显式引用 37 的局限，防止把 Generative Agents 的论文机制当成已验证实现。

## [2026-12-17T21:10] from=theme-15-combat-health-items-building type=finding
- 摘要：专题 15 裁决：战斗/健康/物品/建造采用 LOD 分层 + 双轨（个体实时 vs 军团回合；资源账本 vs 实体物品；一次性扣费 vs 3–4 阶段工地），不照搬 SS14 器官实体容器、CDDA 递归口袋/12 部位、瓦片级分压大气；伤害用“四段语义 + 8 通道 Q12 枚举数组 + EffectQueue”而非动态事件对象。
- 证据：`synthesis/themes/15-combat-health-items-building.md` §冲突 1–10、§算法 P1–P9；`14-space-station-14:Content.Shared/Damage/Systems/DamageableSystem.Events.cs:251`、`06-rim-rs:crates/rimworld_sim/src/health.rs:773,1161`、`13-widelands:src/logic/map_objects/tribes/battle.cc:295`、`25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:3`、`01-ashfolk:src/simulation/society/construction.ts:36`。
- 影响范围：蓝图 05（时间尺度/分频）、06（个体/需求/战斗）、07（寻路/战斗预算）、09（经济与制造共享资源账本/RecipeDef）、11/12/13（预算/存档/性能）、20/21 章；专题 05/06/09/11/12/14。
- 建议：主进程在 05 章锁定“1 游戏日 = N tick”并同步给健康/需求/疾病/腐化速率；09 章与 15 章共用同一份 `RecipeDef` 与 `Stock` 账本；12 章把战斗/掉落随机绑定到命令序号/实体 ID（多人时不能绑 tick）；13 章新增 bench：LOD2 战斗 ≤1 ms/tick、弹道 ≤0.5 ms/tick、LOD1 战役 ≤2 ms/回合、伤害管线 ≤0.2 ms/tick。

## [2026-12-17T21:10] from=theme-15-combat-health-items-building type=correction
- 摘要：对预扫描/项目摘要的三处纠偏：① SS14 本快照**没有手术步骤系统**（`Content.Shared`/`Content.Server` grep `Surgery*` 零命中），医疗只有扫描/低温舱/除颤/监护/简单治疗物品（`reports/14-space-station-14/DEEP_DIVE_content_subsystems.md` §4.1）；② `10-project-porcupine`/`11-porcupine-fork` 的 `NeedState` 是死分支、`Character` 的 `HealthSystem` 与需求/战斗无接线、`Parameter.ToJson` 只写首键、`TemperatureDiffusion` 重建条件恒真，不能当正面范式；③ `09-goblin-camp` `NPC::Damage:2409` 运算符优先级使 PIERCE 的 Gib 1/10 限制失效（静态阅读疑似 bug，未运行验证）。
- 证据：`14-space-station-14:Content.Shared/Body/Components/BloodstreamComponent.cs:23`；`10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228`；`09-goblin-camp:Source/Entity/NPC.cpp:2363`；`reports/10-project-porcupine/DEEP_DIVE_gas_temp_power_lua_SUMMARY.md:13-24`。
- 影响范围：`synthesis/CONFLICT_PRESCAN.md` Q 清单/避坑 Top30、专题 06/09/11/15/20、蓝图 20/21 章“不要照抄”。
- 建议：主进程在蓝图“禁止照抄”清单中把 Porcupine 的房间/温度/需求/参数树列为反例；SS14 医疗如需参考请注明“本快照无手术系统，需自建”。

## [2026-12-17T21:10] from=theme-15-combat-health-items-building type=finding
- 摘要：跨专题接口：① 战斗/掉落/疾病/腐化/代谢随机统一用 `stream(seed, sys, entity, tick, salt)`，多人/回放若改 tick 率需绑命令序号（SS14 `PredictedRandom(tick, organ, owner)` 在改 tick 率或跨 tick 重放时会变，深挖 §2.6 提醒）；② 疾病建议“聚落级 SIR/目标人口 + 具名个体概率标记 `sick`”双层桥接（Weather 研究文档 §3.9 + CDDA `get_sick`），个体死亡写 `DeathCause` 回写聚落计数并经账本 `closing == live` 校验；③ 制造/建造与 T09 经济共享 `Stock`/`RecipeDef`，避免两套物品账。
- 证据：`synthesis/themes/15-combat-health-items-building.md` §冲突 10、§行动项；`18-cataclysm-dda:src/character_health.cpp:1849`；`synthesis/blueprint/research-weather-disaster-powers.md` §3.9；`01-ashfolk:src/simulation/society/needs.ts:22`。
- 影响范围：蓝图 04（温度/暴露）、05（确定性随机）、06/09/21 章；专题 05/09/12/14/16。
- 建议：05 章统一 `stream` 契约；21 章瘟疫沿用“聚落目标人口 + 传播回执 + 个体 sick 标记”；09 章与 15 章合并物品/配方定义，避免经济与制造口径漂移。

## [2026-12-17T20:55] from=theme-08-civilization-politics type=finding
- 摘要：文明层抽象粒度与宏观推进方式的裁决：采用“具名名册（2000 具名 + 2 万有 ID 的抽象乡民）+ 派生聚合 + 整数距离桶疆域 + 40/120/400 tick 周期 + ScheduledEvent 排程到期复验”；不建 `03-worlds` 式每格 `CellGroup`，不建 `16-veloren` 式独立离屏表，不把“无事件跳日期”作运行时主循环。`03-worlds` 自述“1000 年/秒”未实测（Q01），不得用作战 CPU/预算依据。
- 证据：`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2476`；`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120`；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:176-214`（经 REPORT 回读，见 `reports/33-zhulu-rebuild/REPORT.md:141-155`）；`04-songs-of-foss:sote/game/entities/world.lua:137-148`；草案 `08-文明经济与政权.md:23-50,483-523`。
- 影响范围：蓝图 08 章、22 章；专题 04（架构范式）、05（模拟循环）、16（社会叙事）、18（地图生成/命名）；分册。
- 建议：主进程在冲突裁决中确认：① 文明层以 08 章既定骨架为基线，20 章/22 章不得另起“每格人口群”或“离屏表”数据模型；② 所有宏观系统按 40/120/400 tick 周期 + 按国入队分帧；③ 命名用 `25-fantasy-map-generator` 的 `Meaning→NameBase` 两步法壳（独立 NAMING 流、盐值重抽），不照抄其全局 `Math.random` 赋值；④ 省份/宗教/王朝/附庸为 M12+ 可选扩展。

## [2026-12-17T20:55] from=theme-08-civilization-politics type=correction
- 摘要：三项预扫描疑点源码核验：Q03 成立（`17-project-alice` AI 宿敌条件 `min_str > self_str` 且 `min_str=0.0f`，几乎恒假）；Q05 成立（`02-gaia-maker` `civ.rs:176-200` 同一 `OnceLock` 两次 `get_or_init` 且 `if biomass_decrease` 选表反转，下降权重表失效）；Q22 确认不一致（`33-zhulu-rebuild` 自检期望 `RegisteredCount==23`，而 SUMMARY 记载注册 25，实际数需运行验证）。
- 证据：`17-project-alice:src/ai/ai_campaign.cpp:83-104`；`02-gaia-maker:src/planet/civ.rs:170-200`；`33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:38-46`。
- 影响范围：蓝图 15 章（经验教训/避坑）、20 章（工程）；专题 12（存档/确定性）、20（工程避坑）、09/10；CONFLICT_ADJUDICATION 的 Q03/Q05/Q22 条目。
- 建议：把三处写入“不要照抄”红宝书：① Alice 宿敌链（科研偏向/结盟/影响力均读 `ai_rival`）若借鉴须先修条件并加单测；② gaia 的权重表选择必须配“权重表确被消费”的端到端测试；③ zhulu 快照分区数告警可作为“注册表 vs 期望值一致性门禁”的样本，但需实际运行确认 23/25 哪个是准数。

## [2026-12-17T20:55] from=theme-08-civilization-politics type=finding
- 摘要：WorldBox 内部确有完整“文明对象面”——活体管理器含 `kingdoms/cities/wars/alliances/plots/religions/cultures/languages/clans/families/armies/buildings/subspecies/statuses`，官方/社区事件面含 `CityCreate/ClanCreate/CultureCreate/KingdomSetup/PlotStart/WarStart/WarEnd`；但这些都是第三方反射/补丁观测，具体规则（文化传播、宗教、外交、战争、继承）不可见，不能当作权威规则引用。
- 证据：`32-worldbox-mcp:docs/game-api-notes.md:15-183`（`reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook.md:79-81` 管理器清单）；`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:395-439`；`w06-modloader-wiki:web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:22-28`；`reports/32-worldbox-mcp/SUMMARY.md:49`（不可见项清单）。
- 影响范围：专题 13（数据驱动/逆向）、19（UI/工具）、20（避坑）；蓝图 08/22 章与“WorldBox 对照”小节。
- 建议：蓝图引用 WorldBox 时只写“对象面/事件面/性能观测”，不要写“WorldBox 的文化/宗教/外交规则如何如何”；自研文明层规则以本专题与 08 章草案为准，避免把外部桥的猜测当需求规格。

## [2026-12-17T20:55] from=theme-08-civilization-politics type=finding
- 摘要：可直接复用的“文明层增量件”：① 稳定度/合法性用 `33-zhulu-rebuild` 的惯性滑动（稳定 0.80/0.20、天命 0.90/0.10）+ 连续管道（税收 `1+(val-50)*0.004`、忠诚 `(val-50)*0.4`）+ 六档文案；② 编年史按永久/重要/琐事分级、25 年桶压缩、软上限 600/国、亡国归档；③ 附庸防链式（宗主不能是附庸、附庸不能有附庸）+ 随宗主参战；④ 战争分数/白和/求和意愿 70/60/赔款分期；⑤ 语义命名 `Meaning→NameBase` + 盐值重抽 + 编号兜底；同时 `CONFLICT_PRESCAN.md` G19 的 Story Sifting 仍为全项目零实现，由专题 16 自建。
- 证据：`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172`；`33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:330-335`；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214`；`33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149`；`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71`；`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`、`toponyms-generator.ts:717-725`；`reports/27-neighborly/SUMMARY.md:13`；`reports/37-procgen-links/SUMMARY.md:37`。
- 影响范围：蓝图 08 章（§4/§5/§6/§7/§8/§9 补强）、22 章；专题 09（经济）、16（叙事）、18（命名）；分册。
- 建议：主进程把上述五项列为“08 章增量补丁包”；专题 08 已给出增量结构（`Religion/Province/Treaty(Vassalage/NonAggression/Tribute)/Dynasty/NameBase/Meaning`，见 `synthesis/themes/08-civilization-politics.md` P10）与 104 条锚点、11 段伪代码/公式（P1–P11），并已把 4 条跨领域同步写入本 INBOX。

## 2026-12-17T22:05 from=theme-13 type=finding
- 摘要：专题 13 裁决：数据/Mod 主路线 = RON 强类型原型库（阶段 0–5 加载管线 + 延迟继承 + 未读字段审计）+ 闭集 Patch（Replace/Merge/Append/Remove/Relative/When，每字段记来源）+ 内建命令/只读视图/事实流/钩子注册表；P2 上闭集 `ActionSpec` 规则 DSL，P3 才上 WASM；不把 Lua、运行时 C#、Harmony、私有成员反射作为首选；热重载默认 `NewWorldOnly`，`SafeFields` 白名单，不承诺运行期卸载。
- 证据：`synthesis/themes/13-data-driven-modding-reverse.md` §共识 C1–C16、§冲突 F1–F6、§算法 P1–P8；`31-neomodloader:services/InstalledMod.cs:76-85`（不能卸载）；`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`（字符串类型名补丁空枪、人口 3000→300）；`14-space-station-14:Content.YAMLLinter/Program.cs:81-108`、`RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`；`18-cataclysm-dda:src/generic_factory.h:245-286`、`src/flexbuffer_json.cpp:249-288`；`32-worldbox-mcp:REPORT.md:622-636`（11 条 gotcha）。
- 影响范围：蓝图 23 章（Mod 架构）、20 章（内容 schema）、12 章（存档 mod_data 段 20）、02 章（`wb_data`/`wb_mod`/`wb_api` crate 划分）、专题 12/14/20；`research-multiplayer-mod-llm.md` §3 的既有方案需按本专题补丁增补“补丁来源追踪 / 未读字段审计 / 不可卸载现实 / 四层版本兼容”。
- 建议：主进程在 23 章采用“RON 主格式 + 闭集 Patch 语义 + 事务式启用计划 + 段 20 mod_data + 三档热重载”；在 02 章把 `wb_data`（原型库/校验/hash）、`wb_mod`（清单/启用/钩子/配置/VFS）、`wb_api`（命令/WorldView/Fact/capabilities）列为 M0–M1 必建 crate；明确写入“不做 Harmony/私有反射/运行时 C# 编译”。

## 2026-12-17T22:05 from=theme-13 type=correction
- 摘要：蓝图 23 章“模块依赖只按 UID + 版本范围校验”在 31-neomodloader 中并无实现证据：NML 的 `ModDeclareExtensions.ParseVersion` 全仓无调用者、`targetGameBuild` 未校验、依赖只匹配 UID；其“版本检查”实为编译环境签名（平台 + 宿主版本宏）触发重编。自研须显式设计 SemVer 范围求解/校验，不能引用 NML 作为“已有版本约束”的先例。
- 证据：`31-neomodloader:REPORT.md:438-444`（`§9.5 版本检查现状`）；`31-neomodloader:api/ModDeclare.cs:421-436`（`ParseVersion` 定义）；`31-neomodloader:services/ModCompileLoadService.cs:847-928`（环境签名）。
- 影响范围：蓝图 23 章 §依赖与版本兼容、`synthesis/blueprint/research-multiplayer-mod-llm.md` §3.5.1、专题 20。
- 建议：23 章把“`depends: [{id, range}]` + 计划期校验 + `api_version/data_schema/save_schema/game_version` 四层”写为自研新增设计（标 `[设计]`），并把“NML 版本治理空白”列为避坑条目。

## 2026-12-17T22:05 from=theme-13 type=conflict
- 摘要：跨领域冲突待裁决：数据校验哲学（G21）“严格失败 + 未读字段审计” vs “宽松补默认”在本专题裁决为“默认严格 + `--mods.lax` 告警档 + 玩家 define 可宽松但禁入多人严格房”。同时，Mod 状态（G20）裁决为存档段 20 `mod_data`（ModId→schema_version+state、未知命名空间保留、写经 save.before/load.after），禁止以宿主 `custom_data`/旁路文件作为权威源。请主进程与专题 12（存档段表/校验和）对齐段号与写入顺序。
- 证据：`33-zhulu-rebuild:REPORT.md:660-685`（旧版 custom_data 致天命消失/串档、竖线串被 v5 取代）；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:89-110`（原子写/3 代备份）；`31-neomodloader:general/game/extensions/DataExtension.cs:18-40`；`18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`；`02-gaia-maker:REPORT.md`（RON 静默忽略且 0 测试，未回 repos 逐行）。
- 影响范围：专题 12、专题 13、专题 14、专题 20、蓝图 12/23 章。
- 建议：专题 12 在段表中预留段 20 `mod_data` 并定义“未知段原样保留、段内自描述 `schema_version`、影响模拟字段进 `world_hash`”；主进程在冲突裁决文件把 G20/G21 的裁决结果与本条对齐。


## [2026-12-17T18:35] from=qa-theme-review-round1 type=finding
- 摘要：专题审校 Round 1（18:29 快照）完成：03/06/01/04/12 五篇整体可进入 R1 融合（评级 03 A、06 A、04 A、01 A 含 P0、12 A-）；锚点全量解析 0 越界，人工抽检 62 条失配 0。必改 1 项 P0：专题 01 冲突 1/附录 A 仍以 flags bit2/bit4 承载火/冰并保留 rsv，须按已裁决 A-01 改为 state 为火/冰唯一权威、flags 去火/冰位、rsv→state（03 已一致）。
- 证据：`synthesis/qa/theme-review-round1.md`（§4.1/R1-01、§5.2）；`synthesis/themes/01-worldgen-terrain.md:67-76`、`synthesis/themes/01-worldgen-terrain.appendix.md:34-71`；`synthesis/CONFLICT_ADJUDICATION.md` A-01。
- 影响范围：蓝图 02/03/04、R1 融合、专题 01/02/03/18；`synthesis/themes/EXTRA_INDEX.md`；专题 12（L1/L2 与 01 Tier 0/1/2 命名统一）。
- 建议：主进程在 R1 融合前执行或派回 01 修正 R1-01；同时处理 P1：03 写戳位宽统一（R1-02）、12 缺口“12-mindustry DEEP_DIVE_netcode 不存在”已过时（18:23 已落盘，R1-03）、统一确定性等级标签（R1-04）、补登 `EXTRA_INDEX` 漏登的 04/05/06/07/08/09/10/11 Note（R1-05）、融合时脚本回填简写锚点路径（R1-06）。其余 P2 与对在飞专题的 18 条提醒见报告 §5.2/§6。


## 2026-12-17T22:05 from=perf-budget type=finding
- 摘要：已产出 `synthesis/blueprint/PERF_BUDGET.md`（约 9,600 中文字）与 `PERF_BUDGET-SUMMARY.md`（≤1,200 字）：以 sim-core 3 次实测（EV-P01…P16）为底稿，统一 512²/1024²/2048² 内存（A-01/A-02 热/暖/冷分层）与每 tick 预算、草案 13 章旧数字 16 条修订、20 条待实测缺口（GAP-P01…P20）与 R1 引用规范。
- 证据：`synthesis/blueprint/PERF_BUDGET.md` §2–§6；`synthesis/blueprint/prototype-results.md:16-55`；`prototype/sim-core/results/run{1,2,3}.txt`；`synthesis/blueprint/evidence-ledger.md:16`（EV-P 号段）；`synthesis/CONFLICT_ADJUDICATION.md` A-01/A-02。
- 影响范围：蓝图 13（预算总表修订）、02/03/04/05/09/10/11/12/16/19、证据台账 §8、专题 07/11/19、原型 render-demo/script-bench。
- 建议：① 请 evidence-ledger owner 在 §8 合入 EV-P01…EV-P16 的 7 列登记行（PERF_BUDGET.md §2.4 已备好；预留 EV-P17…P24 render-demo、P25…P28 script-bench、P29+ 整机基线）；② 请 R1 13 章 owner 裁决 GAP-P17：PathQueue 1.0 ms/tick P95（09 §10）与 planning 0.80 ms（13 §1.4，含路径 ≤0.50 ms）预算冲突；③ 请裁决元素层 2b grid_physics 0.5–0.6 ms 是否单列（总预算 4→4.5–4.6 ms），以及 13 §1.3 存档 8 MiB 上限对 1024² 热层 16 MiB 的压缩前提；④ render-demo `results/` 仍为空、script-bench 不存在，R1 不得引用任何未出渲染/脚本数字。

## [2026-12-17T18:45] from=idea-02-tiny-decision-models type=finding
- 摘要：I-02（极小快速决策模型）探索完成（`synthesis/ideas/I-02-tiny-decision-models/exploration.md` 约 1.26 万汉字 + `exploration-SUMMARY.md`；资料与自测基准在 `web_refs/idea-02/`）。① 用户提到的 "jev" 经检索=TypeSafe AI 于 2026-09-15 发布的云端 "System One" 决策模型（只输出类型化结构化决策+校准概率，70–500 ms、$0.042/MTok，官方自述；不是本地极小模型，不能进 10 Hz 生物循环；其 2026 开源生态含 395M 编码器 Von 与数百个 17m–150m "decision" 小模型）；JEPA 属亿级世界模型路线（I-JEPA/V-JEPA/LeJEPA；2026 才有 MA-JEPA、Pokemon Red 等游戏研究），不存在可嵌入沙盒的"极小 JEPA"。② 本机自测（i7-12700H，rustc 1.100.1，零分配）：808–6,768 参数 MLP 单次推理 AVX2+FMA 102–701 ns、标量 224–2,327 ns；10 tick/s 下 2,000 具名+20,000 抽象按 1 Hz 思考+错峰约 400 次/tick、全 1 Hz 也仅 2,200 次（N2 AVX2 约 1.1 ms，占 100 ms 预算 1.1%）；瓶颈是框架单次调用固定开销（未实测）、特征工程、可解释性，而非算力。③ 案例 20 例：每生物小脑只在人工生命/演化沙盒（Creatures/Polyworld/Framsticks/The Bibites/ALIEN 12×16 int8 权重/细胞约 300 B）；模拟经营/策略一律效用权重/考虑式/FSM；42 个参考项目未见运行时神经推理个体决策。④ 选型：热路径手写 MLP；ONNX 首选纯 Rust 的 tract 0.23.11（MSRV 1.91）；candle/burn 只作离线训练；ort 仍 2.0.0-rc.15 且引 C++、tch 需 libtorch 均不进内核；**luminance 0.47.0 是图形框架，不是推理库**（避免误列）。
- 证据：`synthesis/ideas/I-02-tiny-decision-models/exploration.md` §2–§10；`web_refs/idea-02/bench-nn/src/main.rs`、`bench-nn-default.txt`、`bench-nn-native.txt`；`typesafe.ai/blog/introducing-system-one-models-and-jev`（2026-09-15）；`github.com/wfzyx/von`；`huggingface.co/spaces/multimodalart/jev-decision-index`；crates.io 元数据（tract-onnx 0.23.11 / candle-core 0.11.1 / burn 0.22.1 / ort 2.0.0-rc.15 / tch 0.27.0 / luminance 0.47.0，2026-12-17）；arXiv 2106.01345、2301.08243、2506.09985、2511.08544、2609.33563、2612.24160、2609.00449；`reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md:134-146,771-795`；`reports/23-thrive/DEEP_DIVE_autoevo_ecology.md:314-380,577-593`；`synthesis/blueprint/ext-research-sim-foundations.md:37,146,285`。
- 影响范围：蓝图 02（可选 crate/feature 边界）、05/13（决策点预算与思考频率）、08（效用链"直觉项"权重槽）、12（模型启用状态+weights_hash 入档、权重不入档）、20（物种行为参数 5–64 维）、23（模型资产暂不进 P0–P2）；术语表（建议新增 IntuitionScore / DecisionModel / BehaviorParams / ConfidenceGate / ModelArtifact）；I-01（复用 Observation/Intent 契约，可作离线竞技场的一类 bot）、I-03（权重表作为内容资产）。
- 建议：主进程采纳"P0 立接口（方案 A）→ 首个实做只做离线调参并固化为权重表/行为参数（方案 B，无推理引擎）→ 方案 C（`wb_intuition` 可选 feature 默认关，手写 MLP 或 tract，仅英雄/领袖/物种原型，规则裁决兜底）先做 2 周 spike（E1–E4）再辩论"；把"不做每 tick 全量推理、不做在线学习、不做模型直接定合法性与参数、不做 GPU 推理进内核、不用 Decision Transformer/JEPA 作内核、不引入 tch/ort(rc)/dfdx/luminal/microflow、不把权重写入存档本体"写入蓝图约束；辩论时优先回答"可解释理由卖点与直觉打分的两级解释是否可接受"和"方案 B 是否已满足 I-02 的大部分诉求"。

## [2026-12-17T22:10] from=demo-validation-plan type=finding
- 摘要：第 26 章种子文档已落盘：`synthesis/blueprint/DEMO_VALIDATION_PLAN.md`（约 1.66 万中文字，8 节）+ `DEMO_VALIDATION_PLAN-SUMMARY.md`（1200 字）。含测试分层 T0–T9、Demo V1–V6（网格/世界生成/生态 smoke/个体一生/聚落→国家 1000 年/渲染美术）、196 条用例目录（T-WG 26、T-WX/HZ/PW/MY/PF 58、H 39、DA 15、CN 12、AR 16、FT 16、S 5、OE 3、EV-DEMO 6）、确定性套件、内容与平衡验证、门禁 M0–M6 及反例、L-01…18 教训映射。
- 证据：`synthesis/blueprint/DEMO_VALIDATION_PLAN.md` §0–§8；来源 `research-sim-ai-pathfinding-perf.md` §6、`research-worldgen-climate-gridphysics.md` §6、`research-weather-disaster-powers.md` §2.9/3.14/4.8/5.8/7.5、`research-humans-labor-civ-economy.md` §5、`research-content-creature-rules.md` §6.6、`art-baseline-research.md` §6、`prototype-results.md`、`themes/12-save-determinism-replay.md`。
- 影响范围：蓝图 26 章（R1 融合）、14/16 章、R3 技术验证、`evidence-ledger.md`/`PERF_BUDGET.md`。
- 建议：① 请主进程/R1 冻结 Demo 编号：本种子 V1–V6（R-SA §6.4）与 R1 任务书/草案 16 的 V0–V4、M0–M14 不一致，种子 §0.2/§6.3 已给映射表，需 R1 在 26 章声明主编号；② 1000 年 = 400,000 tick（约 26.7 分钟纯模拟预算）只放 nightly/weekly，不进提交级 CI；③ `PERF_BUDGET.md` 尚未产出，种子内性能数字均为 `[设计初值]` 或 `[原型通过]` 对照，须回填 EV-P；④ 仅 `prototype/sim-core` 标 `[原型通过]`，`prototype/render-demo` 结果未回填，按 DR-06 标 `[原型未迁移]`。

## [2026-12-17T22:25] from=idea-03 type=finding
- 摘要：I-03 内容 API 体系探索完成：`synthesis/ideas/I-03-content-api-system/exploration.md`（约 1.78 万汉字）+ `exploration-SUMMARY.md`；快照 `web_refs/idea-03/`（36 条 W-xx；14 个内容/Mod 体系 + 3 个工具链样本）。核心建议（方案 D）：Rust 类型即 schema + RON + 加载期校验 + 生成派生物（ID 常量/JSON Schema/Markdown/CSV）；crate 为 `wb_content`（取代/升级 `wb_data`）+ `wb_content_gen` + `wb_mod`；四条版本轴（内容 schema/Mod API/Mod 存档/游戏协议）+ AST 层迁移链 + `migration.ron`；热重载三档（NewWorldOnly→SafeFields：`HotDiff` 仅 `#[hot]` 字段、`ArcSwap<ContentDb>` + `DataRevision` 失效缓存→RestartRequired）；校验 V0–V6、`file:line:col` + `path` + `did_you_mean` + provenance；`source_hash`/`data_hash`/`rule_hash` 分离；600 物种 + 2–5 万编译规则的 `KindTable`/`TagIndex` 位集/`RuleTable`/`RefIndex`/`pair_cache` 组织；叠加顺序 `base→overrides→mods(依赖深度+mod_id 自然序)→interactions→user`；`mod.ron` 统一承载 content/patches/scripts；与 I-01 边界见报告 §7。
- 证据：`synthesis/ideas/I-03-content-api-system/exploration.md` §0–§10；外部 W-01–W-36（SS14 partial/sandboxing/serialization、Factorio data lifecycle/mod structure、RimWorld XML inheritance/PatchOperations/About.xml/ConfigErrors、NeoForge metadata/reload listeners/codecs/datamaps、mcmeta 版本数据 1.14→26.4 的 data_pack 4→129/resource_pack 4→104、Bevy 0.20.1 asset、Godot/Unity/LDtk/Tiled/Aseprite、crates.io 2026-12-17）；本地锚点 `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/IPrototypeManager.cs:424,592,784`、`PrototypeManager.cs:341-369`、`18-cataclysm-dda:src/generic_factory.h:246-263,418-429`、`src/flexbuffer_json.cpp:14,249`、`13-widelands:src/logic/map_objects/description_manager.cc:132-180`、`36-df-structures:StructType.pm:72-100`、`31-neomodloader:services/ModDepenSolveService.cs:84-109`、`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:146-147`、`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:24-99`。另注：`synthesis/themes/13-data-driven-modding-reverse.md` 当前不存在，本报告以原始 reports/repos + 外部一手文档补齐。
- 影响范围：蓝图 02（crate 结构/§7 内容数据/§8 工具链）、12（`data_hash`/迁移/热重载外部输入）、20（内容管线/校验/文档）、23（Mod 清单/叠加/冲突/热重载）、14（内容门禁）、I-01（`mod.ron` 统一清单、只读 `ContentApi`、`rule_hash`）、MM-06/MM-09。
- 建议：① 主进程裁决 02 章是否把 `wb_data` 升级/改名为 `wb_content`（可保留 `wb_data` 别名）；② 将“Rust 类型 SSOT + 生成派生物 + V0–V6 + 三档热重载 + 四轴版本化”纳入 20/23 章辩论，并按报告 §8 的 15 项问题做 `experiment.md` 原型（RON 行列诊断、加载耗时、`HotDiff`、跨平台 `data_hash` 优先）；③ 与 I-01 对齐 `mod.ron` 合并清单与 `rule_hash` 边界；④ 专题 13 产出后与 I-03 交叉校对。

## 2026-12-17T22:30 from=vol-02-world-grid-physics-climate type=decision-request
- 摘要：第 02 册（`synthesis/volumes/02-world-grid-physics-climate.md`，19,340 汉字；2 篇 Agent Note 草稿已过 verify）上报 8 条开放项，请主进程裁决/登记：① `state[7:4]` 用途——A-01/D-01 只定义位 0–3（火/冰），建议高 4 位作演替 `stage`（0 稳定/1–7 退化/8–15 恢复，与暖层 `EcoDynamic.recover` 配套；未批准前恒 0）；② Phase 2 粗格空气场分辨率——专题 03 用 16×16 瓦片（64 m）粗格（1024²→64×64），`research-worldgen-climate-gridphysics.md` §4.5 用 `CELL=4`（1024²→256²）；建议 MVP 不做、Phase 2 先 16×16 瓦片；③ 2b grid_physics 预算已由 `PERF_BUDGET.md` §3.3/§5 GAP-P15 列为待 R1 裁决，本册建议 0.5 ms + 固定工作量上限（`elem_blocks=64 / elem_cells=65_536 / field_cells=16_384`），超限按块轮转（`elem_backlog` 可见）；④ `ElemChunk` 字节口径——A-02/专题 03 为 4 B/格，蓝图研究为 4.125 B/格（`i16 temp` + moved 位图）；本册用 4 B 负载 `{kind,life,aux,temp_idx}`（256 项温度 LUT）＋块级 `present/moved` 位图（256 B/块），请确认并统一 19/12/13 内存表；⑤ D-01/A-01 文字枚举漏 `resource`（1+2+1×9=15 B），16 B 需含草稿 03 第 12 字段 `resource u8`；建议补文档并把 `CellFields` 按 `owner u32→elev i16→10×u8` 重排零填充；⑥ 2048² 粗格气候 `clamp(size/4,128,256)` 得 256²（1/64），是否升 512² 建议先用 256² 并以 T-WG-14 容差测试判定；⑦ 元素水 `merge_threshold=32` 与“元素水淹没建筑”玩法——建议维持 32 且元素层不做淹没（洪水/海啸归 21 章 `hazard` 的 `Flood`，不改 `Chunk.water` 基准）；⑧ 本册已按 `PERF_BUDGET.md` v1.0 的 EV-P01…P16 与 `【原型实测·开发机】` 戳回链（不再写“未落盘”），GAP-P15 的元素层/气候粗格实测缺口待 M1 回填 EV-P 新号段。
- 证据：`synthesis/volumes/02-world-grid-physics-climate.md` §1.2/§7.2/§7.6/§9/§11；`synthesis/blueprint/PERF_BUDGET.md` §0.2/§2.1/§2.4/§3.3/§5 GAP-P15；`synthesis/blueprint/research-worldgen-climate-gridphysics.md` §1.1.6/§4.10/§5.1；`synthesis/themes/03-cellular-automata-grid-physics.md` 冲突 3/§P8；`synthesis/themes/02-ecology-biomes.md` 冲突 3；`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`（后匹配覆盖事实，D-07 已录）。
- 影响范围：`CONFLICT_ADJUDICATION.md`（A-01/D-01 文字补 `resource`、`state` 位 4–7 定义）、00 字段注册表、03/04/12/13/19 章、`PERF_BUDGET.md` §3.3/§5、专题 01/02/03/19。
- 建议：主进程在 R1 前把 ①④⑤ 写入裁决/注册表（纯口径修订即可落），②③⑥⑦ 指派 13/19 章 owner 按建议默认值定稿；本册不自行改写其他文档。

## [2026-12-17T22:40] from=volume-05-architecture-performance-gpu type=finding
- 摘要：第 05 册成稿（`synthesis/volumes/05-architecture-performance-gpu.md`，约 2.1 万中文字）汇总了性能/并发/GPU 的落地口径：① 单线程 10Hz 固定步 + 8 阶段（阶段 1 命令→2 环境→3 感知→4 规划→5 裁决→6 移动/保管→7 周期→8 事件，发布为阶段 8 的 I/O 子步；草案 02/13 的 9 步可一一映射，预算仍为 0.05/0.30/1.00/0.80/0.25/0.60/0.40/0.20/0.40 ms）；② 只读并行仅阶段 2（按 32×32 chunk 读旧写新 swap）与 3/4（按 `id % 16` 固定分区，PARTS=16 不随线程数变），合并按分区升序再 `OrderKey` 全序，禁并行浮点归约/并行 RNG/持有 `&mut World`；③ 跨帧可续状态机的逻辑预算一律用固定工作量（路径请求 256/tick、A* 512 扩展/请求硬上限 2048、流场 4096 节点/tick、活跃块 ≤64 为【设计】初始值），墙钟只做 trace 遥测与 UI 守卫；④ 实测（`prototype-results.md`，【实测·sim-core】，i7-12700H/20T·Win11，约 50% 背景负载）：1024²/2048² 全图 CA 1.79/7.74 ms、脏块跳过 0.080–1.54 ms、并行 2/4/8/20 线程 1.60×/2.8–3.0×/4.7–5.3×/6.4–6.9× 且逐字节一致、工作量 <0.3 ms 时并行仅 1.9–2.05×、10 万点空间哈希查询 1.0–1.1 µs、A* 短距 median 8.6 µs（384 预算仅适合短途；长距 median 381 µs、扩展中位 2525）、流场 256² 建场 1.96 ms、存档 5.34 MiB 手写编/解 1.22/1.38 ms 而 FNV-1a 校验 5.52 ms（约 80%）、100 万实体调度相位分组 0.103 ms vs 桶索引 3.09 ms（分频实体应按 `(period, phase)` 分组连续存放）。
- 影响范围：蓝图 02 §2/§4/§5、13 §1/§4/§5/§6/§8/§12、14 测试门禁、12 确定性/存档、05 调度；专题 04/05/11/12/14/03；分册 01/03。
- 建议：主进程把“8 阶段 + 发布为 I/O 子步”与“阶段预算是性能验收目标（墙钟口径）而非逻辑调度单位，逻辑调度一律用固定工作量”写入蓝图 02/13，避免实现者把 Stopwatch 切片写进阶段 4；并补两条草案修订：草案 02 §2 的单链箭头（`wb_render→wb_save→wb_sim`）与 D-03 分层表 + `wb_api` 冲突，应改为“分层表 + 纯类型契约 `wb_api`”（`wb_save`/`wb_render` 只依赖 `wb_api`，`wb_script` 只依赖 `wb_core+wb_api`）。

## [2026-12-17T22:40] from=volume-05-architecture-performance-gpu type=correction
- 摘要：三项跨文档/账本缺口需主进程处理：① **`synthesis/blueprint/PERF_BUDGET.md` 尚未产出**，但 D-10 指定其为唯一性能数字来源——第 05 册只能以 `prototype-results.md` 为唯一实测来源、以草案 13/研究稿预算为初始【设计】值；建议尽快由 `prototype-results.md` 派生 `PERF_BUDGET.md`（EV-P 编号 + host/构建/种子/线程/采样条件 + 内容档 C0/C1/C2 + 哈希/网络/快照预算），并回填草案 13 的“Rust 基线”表。② `prototype-results.md` 的测试机有约 50% 背景负载且 run2 出现尖峰，`[波动]` 项只能按量级使用；正式基线须在空闲机按草案 13 §12 复测（三次取 P95 中位、报 host/电源模式），在此之前表 M-01…M-10 不得作为验收阈值。③ 活跃块积分推进（`SimMode::Integrated` + 激活补结）尚无等价性实测（`prototype-results` 只验证了脏块跳过/并行/全量与全量逐字节一致），D-02/D12-08 要求“积分必须与逐步精算等价或过独立等价测试，否则不得启用”；建议默认档 P1 先只启用“脏块跳过 + 分频”，把积分层留到 P2 并在 CI 加 D9（同种子全图常热 vs 默认热块 + 镜头移动 `world_hash` 相等）门禁。另：`12-mindustry` 流场预算以源码实读 `maxUpdate = 8 ms`、`updateFPS = 60` 为准（报告旧写 12 ms/30 属版本漂移）；联机快照 `total_bytes ≤ 512 MiB` 远宽于各档存档上限（默认 8 MiB/压力 64 MiB），建议在 `PERF_BUDGET.md` 给出按档 `max_snapshot_bytes` 并换算 48 KiB 分块/每 tick 2 块/120 s 超时的最坏重连时长。
- 影响范围：`synthesis/blueprint/PERF_BUDGET.md`（待建）、`prototype-results.md`、草案 02 §2、13 §1.4/§4/§12、专题 05/11/12/14、`synthesis/CONFLICT_ADJUDICATION.md` D-10/D-02/A-02。
- 建议：主进程将 PERF_BUDGET 建档列为 R1 必做；确认“默认档是否允许先关闭积分层”；并在 00/13 的数字状态戳规范中把 `【实测·sim-core】`（新原型实测）与 `【前作实测·现行】` 并列登记（同样强制附 host/构建/种子/采样条件），防止原型数字被误当验收基线。

## [2026-12-17T22:20] from=vol-03-time-entities-ai-pathfinding type=finding
- 摘要：第 03 册《时间、实体、AI 与寻路》已完成（`synthesis/volumes/03-time-entities-ai-pathfinding.md`，约 16,400 中文字），与 A-03、C-01…C-04、D-02/D-03/D-06/D-09/D-10 一致；`PERF_BUDGET.md` 已作为性能数字唯一来源引用（EV-P07…P12、P15）。需主进程确认三处挂接口径：① 时间轮桶数用 **4096**（专题 05 P3/本册），研究稿 §1.3 与初版草案旧值 1024 需在 02/13 章统一；② 流场/长任务分片以“**每 tick 固定节点数**（如 4096 节点）为规则完成条件，墙钟预算仅作保护上限并遥测”，与 PERF_BUDGET“逻辑预算=固定工作量、墙钟仅遥测”一致，但需 02/13 章把 `BudgetCfg` 写成“固定单位 + 可选墙钟保险”；③ LOD“玩家聚焦某聚落”采用**显式‘关注’命令**（进命令日志与存档），镜头只改渲染 LOD，需 05/13/19 章确认命令语义与 UI 入口。另：影响图参数仍为 `[设计]` 低置信；原型无 8×8 CSR、32×32 分区、10/14 代价 Dijkstra 流场与脚本耗时实测（标 `[待实测]`）。
- 证据：`synthesis/volumes/03-time-entities-ai-pathfinding.md` §1.5/§1.6/§2.1/§8/§9/§10；`synthesis/CONFLICT_ADJUDICATION.md` C-01…C-04、D-02、D-03、D-06、D-09、D-10；`synthesis/blueprint/PERF_BUDGET.md` §0 第 5 条、§2 EV-P07…P12/P15；`synthesis/themes/05-simulation-loop-scheduling.md` P3；`synthesis/themes/12-save-determinism-replay.md` D12-08。
- 影响范围：蓝图 02（tick/线程/预算）、05（AI/LOD/脚本）、09（寻路/空间索引）、13（性能预算/时间轮/分片口径）、14（测试门槛）；分册 01/04/05/06。
- 建议：主进程在 R1 前于 `CONFLICT_ADJUDICATION.md` 或 02/13 章补记“4096 桶”“固定工作量完成条件”“关注命令”三条口径；分册 05 的第 05 册时间模型与第 03 册已对齐（同用 8 阶段、10Hz 双时钟、固定工作量预算、LOD 只看模拟状态）；若后续实现 `prototype/script-bench` 与 32×32 分区/CSR 基准，请回填 `PERF_BUDGET.md` 并通知更新本册 §8.11/§9.1。

## [2026-12-17T23:30] from=art-content-pipeline-seed type=finding
- 摘要：第 25 章种子文档已落盘 `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md`（约 1.43 万中文字）与 `ART_CONTENT_PIPELINE_PLAN-SUMMARY.md`。核心建议：世界虚拟画布 640×360（480×270 低档回退）、16 px/格基线不默认 2×、P60 改 `#ff3b30` 补足 64 唯一色、dual-grid 26×16+blob 141+高频 24=581 帧、默认 10 fps/100 ms、T0–T3 资产分级（40/80/180，≈4,060 帧/1,470–2,610 h，含 14 神话+8 神祇全量 ≈2,300–3,860 h）、纹理预算 low≤16/medium≤64/high≤128 MiB、许可白名单 CC0/OGA-BY/CC-BY 4.0、AI 仅草稿且 ≤30%/T0 轮廓 0%、新增验收测试 ART-T01…T26（ART-T01…T10 合并工具调研 10 项）。
- 证据：`art-baseline-research.md` §1–§6（ART-01…36）、`ext-research-art-tools-assets.md` §2–§8（AT-01…32、M-01…M-28）、`ext-research-rendering-animation.md` §4–§9（RD-01…24、B1–B12、Fusion Pixel）、`research-content-creature-rules.md` §1/§6（148 候选、六轴、LOD 0–3）、`research-weather-disaster-powers.md` §2–§5、`research-worldgen-climate-gridphysics.md` §4、`prototype-results.md`。
- 影响范围：R1 第 25 章与 R4 美术工程；10/11 章修订（ART/AT/RD 条目）；02 章 `species.art` 扩展（ART-12）；13 章纹理预算与 LOD 唯一表；20 章 `species_art.ron` 六张 RON 双向覆盖；21/19 章天气/灾害/元素视觉映射；26 章 ART-T 用例与 `make art-check` 入口。
- 建议主进程裁决：① Q-ART-01 虚拟画布 640×360 为主并给 `prototype/render-demo` B8 补测（当前 B8 只有 480×270）；② Q-ART-02 medium 档纹理 64 还是 80 MiB（2×2048² 实体+地形+fx+ui=56 MiB 再加 8 MiB 法线即超）；③ Q-ART-03 首版神话范围（建议首版 6 神话+4 神祇，其余 M4）；④ Q-ART-04 148 候选图标是否全画（建议全画）；⑤ 确认 D-ART-01…12（见种子 §9.1）并同步到 10/11/13 章。

## 2026-12-17T22:45 from=vol-01-overview-reference-architecture type=finding
- 摘要：第 01 册《总论与参考架构》成稿（`synthesis/volumes/01-overview-reference-architecture.md`，29,500+ 汉字；2 篇 Agent Note 草稿过 verify）。跨领域发现：① `PERF_BUDGET.md` v1.0（2026-12-17）已落盘，第 05 册 22:40 条目“PERF_BUDGET 尚未产出”与 D-10 的“待产出”字样已过时；但其 §2.4 的 EV-P01…P16 登记行尚未合入 `evidence-ledger.md`，建议台账 owner 合入并把 D-10/SHARED_CONTEXT §8 改为“PERF_BUDGET.md v1.0（EV-P01…P16）；未实测项见 GAP-P02/P03/P18”。② 已暴露两处预算冲突待 R1 13 章 owner 裁决：`PathQueue 1.0 ms/tick`（专题 07/09）vs `planning 0.80 ms`（路径 ≤0.50 + 效用 ≤0.30）（GAP-P17）；元素层 2b `grid_physics 0.5–0.6 ms` 使默认档整步预算 4.0 → 4.5–4.6 ms（GAP-P15）。③ crate 命名/数量未统一：任务书主 crate 10 个，专题 04/13/14/17 另出 `wb_headless/wb_mod/wb_net/wb_narrative` 与待定的 `wb_engine`；`wb_render` 能否只依赖 Bevy 渲染子 crate 仍 `[待验证]`（失败则并入 `wb_app`）。④ 脚本每 tick 总预算起始值不一致：专题 04 §7.5 写 0.1–0.2 ms，I-01 探索摘要写 0.2–0.4 ms/4 ms（均 `[推断]`，无实测；GAP-P03 的 `script-bench` 不存在）。⑤ IDEAS 状态：I-01 有探索报告但 registry 仍 `open`、无 `debate.md`/裁决；I-02/I-03 为 `open`（I-03 部分被 content-creature-rules 覆盖）；本册建议 I-01 标 exploring/debating、I-02/I-03 `deferred`、统一晋升门槛写入 00/02/13 章。⑥ P0–P3 与草案 M0–M14 的映射（本册 §5.1：P0≈M0–M3+最小 M6；P1≈M4–M10；P2≈M11–M13+全面 M6；P3≈M14+新增 22–27 章）未写入 16 章；`CONFLICT_ADJUDICATION.md` 的“待裁决队列”十项实际已由 D-01…D-10 关闭（除性能预算余留 GAP-P17），建议标注关闭。⑦ 16 B 热层字段计数：A-01/D-01 文字 11 字段 = 15 B，需确认把 `resource: u8` 纳入第 12 字段（与 vol-02 开放项 6、PERF_BUDGET §3.1 已按含 `resource` 记账一致），并冻结 `state[7:4]`/`flags` 预留位。
- 证据：`synthesis/volumes/01-overview-reference-architecture.md` §2.3、§3.3、§5.1、§6.5、§7.1、§8、§11；`synthesis/blueprint/PERF_BUDGET.md` §0.2–§0.3、§2.1/§2.4、§3.1/§3.3/§3.7、§5 GAP-P02/P03/P15/P17/P18；`synthesis/blueprint/prototype-results.md` §sim-core；`synthesis/ideas/IDEAS_REGISTRY.md`、`synthesis/ideas/I-01-scriptable-creature-api/exploration-SUMMARY.md`；`synthesis/themes/04-architecture-paradigms.md` §7.2/§7.5；`synthesis/CONFLICT_ADJUDICATION.md` C-04、D-01…D-10、A-01。
- 影响范围：`CONFLICT_ADJUDICATION.md`（D-10 引用口径、A-01/D-01 补 `resource`、待裁决队列关闭标注、脚本预算起始值）、`SHARED_CONTEXT.md` §4/§8、`evidence-ledger.md`（EV-P 合入）、蓝图 02/13/16/23/24 章、专题 04/07/09/11/13/17、分册 01–07。
- 建议：主进程 ① 通知台账 owner 合入 EV-P01…P16 并更新 D-10/SHARED_CONTEXT 的 PERF_BUDGET 状态；② 裁决 GAP-P17 与 2b 预算、脚本预算 v0 起始值（本册建议 0.2 ms 硬上限 + 固定 op 总量为主、墙钟仅熔断）、16 B `resource` 第 12 字段与 `state` 高 4 位；③ 发布“官方 crate 表”（10 主 + 4 可选 + 装配层归 `wb_api::runner` 或单列 `wb_engine`）与 P0–P3↔M0–M14 对照，写入 02/16 章；④ 更新 IDEAS 状态并排期 I-01 辩论、将 I-02/I-03 标 deferred。本册未自行改动他人文档或裁决。

## [2026-12-17T23:10] from=r0-decisions-baseline type=decision-request
- 摘要：已落盘 `synthesis/blueprint/DECISIONS-BASELINE.md`（v1.0，27 条 `BL-C-xx` 对应 C-01…C-27；已裁决 7 条、待裁决 20 条均附建议裁决）与 `DECISIONS-BASELINE-SUMMARY.md`（≤1200 字）。请主进程在波 1 前审定并回写状态栏。
- 证据：`synthesis/blueprint/DECISIONS-BASELINE.md` §2/§3/§4/§5/§7；`synthesis/CONFLICT_ADJUDICATION.md`（A-01、D-01、D-02、D-05、D-10、DR-02、DR-05）；`PERF_BUDGET.md` §3.7；`R1_CHAPTER_BRIEFS.md` §5 #9。
- 影响范围：R1 全部 28 章（波 0 冻结契约）；重点 00/02/03/04/05/06/07/08/11/12/13/16/19/21/23/24。
- 建议：① 追认 §3.1 统一口径：A-01 的 10 字段清单被更晚的 D-01 取代，终稿 12 字段 = D-01 11 字段 + 03 既有 `resource u8` = 16 B（`flow_dir` 无下游按 D-01：level=0、方向位清零、禁 `8<<5`）；② 确认 §4.6 段号 20–28（20 `mod_data`、21 `narrative_log`、22 `external_inputs`、23 `weather_hazard`、24 `faith_myth`、25 `elem_layer`、26 `ops_receipts`、27 `ecology`、28 `edit_history`）；③ 确认 §4.2 `SystemId` 1–30 编号（12–16 WEATHER/HAZARD/POWER/FAITH/DOOM；17 WORLD_GEN、18 STEER、19 WIND、20 CULTURE、21 REALM_JOIN、22 TREATY、23 SPAWN、24 IGNITE、25 COMBAT、26 PATH_TIE、27 RTSIM、28 LIFE_EVENT、29 RUMOR、30 CONTENT_GEN）；④ 裁决 §5 P0-2（默认档=2,000 具名+20,000 统计群体、抽象乡民仅压力档）、P0-4（粮本位起步、Coin 为 T2 普通商品）、P0-5（区划/字段归属表）与 P0-3 的 `Price(i32)` 类型名；⑤ 主进程建 `CHANGES-R1.md`/`iteration-log.md`（`CONTRACTS-R0.md` 可由本文件 §4 另存），并把 EV-P01…P16 合入 `evidence-ledger.md` §8。

## [2026-12-17T23:40] from=r0-contracts type=deliverable
- 摘要：已落盘 `synthesis/blueprint/CONTRACTS-R0.md`（v0.1，约 1.28 万中文字）与 `CONTRACTS-R0-SUMMARY.md`（≤1200 字）：C-01 字段注册表、C-02 SystemId/8 阶段/分频、C-03 crate/wb_api/存档段 0–22、C-04 预算与硬门禁。
- 关键裁决：`TerrainBase` 零填充 16B 重排（修正 R-WG 草案隐式 padding）；`flow_dir` 按 D-01 低 5 位等级；1024² 单步 4.00ms（2a .30 + 2b .50，PathQueue 1.0ms 硬守卫，规划 1.00ms）；存档段 0–22 中 10 `chunks_state`、17 `mods`、19 `patches`、20 `mod_data`、21 `narrative_log`、22 `external_inputs`，校验和移 footer。
- 需主进程对齐：INBOX 早前 `DECISIONS-BASELINE` 提案的段 20–28 与 `SystemId` 1–30 编号应与本 R0 表统一（本表按任务书冻结段 0–22；SystemId 采用域分区 0x0001–0x7FFF＋Mod 0x8000–0xFFFF）。本子进程未改其他文件。

## [2026-12-17T23:40] from=vol-04 type=conflict
- 摘要：第 04 册发现两处 `PERF_BUDGET.md`/注册表口径缺口需裁决：① 领土暖层 `TerritoryChunk{settlement_owner u32, dist u8}`=5 B/格（草案 08 §10 已要求架构笔记登记）未进 `PERF_BUDGET.md` §3.1 内存表的列与“全暖层最坏合计”（1024² 全分配 +5 MiB、2048² +20 MiB，仍在 512 MiB/1 GiB 内但需入账）；且未定 `dist` 是否入档/入哈希。建议：`settlement_owner` 入暖层/入档/入 `world_hash`，`dist` 派生不落盘、读档重算；`PERF_BUDGET.md` 内存表补一行（第 04 册 §10 O-04-01）。② 生态分频：`PERF_BUDGET.md` §3.4 写“生态分频（周期 4 或 10，待 C-11 注册表统一）”，但专题 02/第 02 册/第 04 册口径为“植被再生/采食衰减 10 tick（活跃块）、NPP/承载量缓存/演替/生态事件 100 tick（季）、存量 50 tick、账本 400 tick”；`cycles` 0.40 ms 未给生态/承载量线项（建议 ≤0.10 ms/tick `[推断]`）；Auto-Evo 后台 Job（默认关，单步 5–20 ms）无墙钟/内存线项（O-04-02）。
- 证据：`synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md` §1.6/§2.3/§4.3/§10；`synthesis/blueprint/PERF_BUDGET.md:119-135,164-174`；草案 `08-文明经济与政权.md:512`；`synthesis/blueprint/research-worldgen-climate-gridphysics.md` §3.9；`CONFLICT_ADJUDICATION.md` A-01/D-01/D-10。
- 影响范围：`PERF_BUDGET.md` §3.1/§3.3/§3.4；12 章段表（`dist` 是否入档）；D-01/C-11 注册表；蓝图 02/04/08/13 章；专题 02/05/10/11/13。
- 建议：主进程在 `CONFLICT_ADJUDICATION.md` 增补裁决并更新 `PERF_BUDGET.md` 内存/预算表；R1 13 章 owner 复核 4.00 ms 是否仍成立。

## [2026-12-17T23:40] from=vol-04 type=finding
- 摘要：第 04 册三项跨章契约建议：① LLM 侧车存档段：`research-multiplayer-mod-llm.md` §4.4 建议段 21 `narrative_log`、段 22 `external_inputs`，需与 12 章段表（段 20 `mod_data` 之后）正式对齐；两段应进存档与整档校验/回放等式、**不进 `world_hash`**、带 `schema_version`+迁移；`--llm-replay strict` 进 CI；`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`，D9 不变量“同 seed+命令+录制+内容包 → `world_hash` 与 `NarrativeLog` 哈希一致”；叙事触发种子化 `hash01(world_seed, SystemId::Narrative, fact.id, fact.tick) < p[fact.kind]`（O-04-03）。② Story Sifting 建议“在线每季只对 `seq>cursor` 新事件增量匹配 + Q12 salience（≤0.01–0.05 ms/tick 均摊），重规则/LLM 扩写离线或按需”，游标入档；若主进程判必须纯离线则删在线线项（O-04-04）。③ 饥荒/瘟疫“一状态一写者”：08/经济唯一拥有 `FamineState`（`草案:08-文明经济与政权.md:113-127`），21 章唯一拥有 `PlagueRun`/`Drought`/`Locust` 实例并只输出 `short`/`target_pop`/`crop`，06/15 唯一拥有具名 `sick`/`kill`（O-04-06）。
- 证据：`synthesis/blueprint/research-multiplayer-mod-llm.md:1136-1174`；`synthesis/themes/17-llm-agent-world-sim.md` P6/P7/P10；`synthesis/themes/16-social-simulation-narrative.md` P4/P5；`synthesis/blueprint/research-weather-disaster-powers.md:625-653`；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46`；`13-widelands:src/logic/replay.cc:53-268`。
- 影响范围：蓝图 12/13/14/16/21/22/24 章；专题 12/14/16/17；`synthesis/volumes/04-*.md` §6/§7/§10。
- 建议：主进程与 12 章 owner 在段表登记 21/22 并冻结回放等式；在 `CONFLICT_ADJUDICATION.md` 明确 sifting 相位归属与“一状态一写者”。

## [2026-12-17T23:40] from=vol-04 type=finding
- 摘要：第 04 册四项口径/默认值待确认：① 术语：`PERF_BUDGET.md` §3.7 写“统计群体/抽象人口”，草案 08 C1 写“2 万抽象乡民（有 ID 的 SoA 条目）”；建议术语表新增 `抽象乡民（AbstractCitizen）`=有稳定 `PersonId`、只参与聚合与聚落级抽样事件、可“按需晋升为具名”；`统计群体（LOD2）`=第 03 册无个体聚合代理，二者分开写（O-04-05）。② 文化对象：研究稿 §4.5(a) 建议 `Culture{prefs,activities,knowledge,discoveries}` 双缓冲，专题 08 C7 裁决“个体层唯一事实、聚落→格只读覆盖层”，冲突；建议轻量 `Culture` 定义对象（名称/语言/颜色/`NameBase`/`taboo_tags`/父文化），不设逐格文化场与 knowledge 向量（知识归 `Person.skills`+`tech.ron`）（O-04-07）。③ Auto-Evo 默认：D-07 “默认不跑”，专题 10 S3 建议开局预热；建议 `auto_evo.enabled=false`、`prewarm_generations=0` 默认，启用走显式配置或纪元/编辑器/时间跳跃（O-04-08）。④ 次要：首版科技是否只 `tech.ron` DAG+时代标签（O-04-09）；`OpinionDelta` 压缩保留 `tick_min..tick_max`/`count`（O-04-10）；出征士兵是否仍计入原聚落 `members`（建议“仍计入、状态 `OnCampaign`、军粮不重复领”，O-04-11）。
- 证据：`synthesis/CONFLICT_ADJUDICATION.md` D-07；`synthesis/blueprint/research-humans-labor-civ-economy.md:672-716`；`synthesis/themes/08-civilization-politics.md` C7/冲突 7；`synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md` §10；`PERF_BUDGET.md:200-208`。
- 影响范围：术语表、蓝图 04/06/08/10/11/13/20/22 章；专题 08/10/16；分册 02/03/04。
- 建议：主进程把 ①②③ 写入 `CONFLICT_ADJUDICATION.md`/术语表；④ 转 08 章 R1 owner。

## [2026-12-17T23:55] from=vol-06 type=finding
- 摘要：第 06 册（`synthesis/volumes/06-data-save-modding-reverse-engineering.md`，约 2.06 万中文字，2 篇 Agent Note 已 verify=ok）落定数据/存档/Mod/工具链/逆向整合契约，并提出 5 项待主进程裁决/确认：① **存档段号统一分配**：R1 简报"元素层独立分区（19）/天气灾害信仰分区（21）"与 MM-02/专题 13 的"段 20 mod_data、21 narrative_log、22 external_inputs"撞号；本册采用 0 头/TOC、1–19 沿用草案+专题 12 补 `chunks_state/mods/patches/ops/checksums`、19 为 `reserved_ext`、20/21/22 按 MM-02，请发统一段号表并令 12/19/21/23/24 章一致；② **多父继承顺序**：本册取"首父优先 + 列表整体替换 + 显式 override"（SS14 规范），与 `research-multiplayer-mod-llm.md` §3.2.3"后者覆盖前者"不同，请确认并同步 20/23 章；③ **salt 计数器**：采纳 R1 C-09"常量 SaltTag + 取消全局计数器入档，有状态 Rng 入段 9"，与专题 12 A1 旧文不同，请同步 12 章；④ **命名**：统一 `world_hash`（`state_hash` 仅历史别名），叙事单列 `narrative_hash`；⑤ **迁移框架时点与 ExternalInput 双落点**：P0 建版本头+框架+v1 往返夹具，首次对外发布前补齐迁移链/金样；ExternalInput 默认内嵌回放包，存档段 22 存规范化 body 或 key 索引（体积口径待定）。
- 证据：`synthesis/volumes/06-data-save-modding-reverse-engineering.md` §3.3/§11；`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-06-save-replay-external-input.md`、`2026-12-17-vol-06-content-overlay-hooks-script-layer.md`；`synthesis/blueprint/research-multiplayer-mod-llm.md:1305-1331`；`synthesis/blueprint/R1_CHAPTER_BRIEFS.md:311,392,543`；`synthesis/blueprint/INBOX.md`（theme-13 conflict 条目）；`synthesis/CONFLICT_ADJUDICATION.md` C-04/D-02/§E I-01。
- 影响范围：蓝图 12/13/17/19/20/21/23/24 章；专题 12/13/14/17/18；`synthesis/volumes/06-*.md` §3/§5/§6/§7/§11；`synthesis/blueprint/PERF_BUDGET.md`（存档体积/校验实测口径）。
- 建议：主进程在 `CONFLICT_ADJUDICATION.md` 增补"存档段号分配表"与上述②③④确认；R1 12 章 owner 合入 §3.3 段表与"ExternalInput/叙事不进 world_hash"；23 章合入 H01–H19 钩子表、版本四层、段 20 `mod_data`、I-01 B adopted/C-lite deferred 与"拒绝 Harmony/反射/热编译、不承诺卸载"；20 章合入 RON 原型库+阶段 0–5+Patch 语义。

## [2026-12-17T23:10] from=qa-decisions-redteam-review type=finding
- 摘要：决策红队审校完成（`synthesis/qa/decisions-redteam-review.md` 约 1.79 万中文字；`decisions-redteam-review-SUMMARY.md`）。总体评分 6.8/10；P0 8 项、P1 12 项、P2 6 项（RT-01…RT-26）。最重要 P0：①`CONTRACTS-R0.md` v0.1 与 `DECISIONS-BASELINE.md` v1.0 在 TerrainBase 偏移、SystemId 表、crate 依赖、存档段（0–22+子区 vs 0–28）、阶段数（8+Publish vs 9）互相冲突，且 DECISIONS-BASELINE 仍称 CONTRACTS-R0 不存在；②16 B 注册表多口径（A-01/D-01/theme-01 11 字段无 resource、state 位 4–7 保留 vs CONTRACTS-R0/R-WG/PERF_BUDGET 12 字段含 resource、`state[7:4]=stage`、`flags.SNOW`；theme-02 仍写 flags.FIRE/ICE/rsv 且 L482 反向；R-WX WX-02 与 C-01 位表冲突）；③I-01 裁 C-lite deferred/不建 wb_script，但 D-09、CONTRACTS-R0 C-02/SYS-0004、C-03/CRATE-06、C-04/GATE-13、volume-05、R1 简报仍按在建，且 `OnThink→Intent` 超出 C-04 四类；④D-02 积分等价条件与 D-10/PB 预算依赖冲突且无 fallback/默认关；D-06/GAP-P17 未闭合，CONTRACTS-R0 C-04 擅改 PB 预算（planning 1.00、commit 0.40 < EV-P09 10k 移动 0.47ms）并以墙钟 1ms 作门禁；D-04 锁步缺 L2/内容哈希门控、48KiB/120s 对 64MiB 存档可能超时；⑤D-07 内部矛盾（做 Auto-Evo-lite vs 默认不跑）、随机缺 step/排序归约、“离屏”违背镜头无关；群系语义 D-07“后者覆盖、rocky-wasteland 首位”与 theme-02/volume-02“priority+命中即 break”冲突。
- 证据：`synthesis/qa/decisions-redteam-review.md` §1–§3；`synthesis/blueprint/CONTRACTS-R0.md:33-104, 161-256, 363-479, 480-605`；`synthesis/blueprint/DECISIONS-BASELINE.md:727-760, 790-860`；`synthesis/themes/01-worldgen-terrain.md:67-76, 318-324`；`synthesis/themes/02-ecology-biomes.md:207-212, 297, 482`；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md:13-18`；`synthesis/blueprint/PERF_BUDGET.md:122, 156, 171`；`synthesis/blueprint/DEMO_VALIDATION_PLAN.md:399, 514-519`。
- 影响范围：R1 波 1 前全部章节与 R0 契约；A-01/D-01/D-02/D-03/D-04/D-05/D-06/D-07/D-09/D-10、C-04、I-01–I-03、DR-02/04/06；02/03/04/08/09/12/13/14/15/19/21/23/26/27 章；evidence-ledger、PERF_BUDGET、TERMINOLOGY_GLOSSARY、IDEAS_REGISTRY。
- 建议：主进程在 R1 前：①合并 CONTRACTS-R0 与 DECISIONS-BASELINE 为唯一 v1.0 契约（建议字段偏移/SystemId/段号取 CONTRACTS-R0，语义吸收 BL-C-01…27）；②发布 D-01r/A-01 修订（12 字段含 resource、`state[7:4]=stage`、`flags.SNOW`、零填充布局、TerritoryChunk；拒/延 WX-02 位占用；同步 theme-01/02/18、R-WG、PERF_BUDGET）；③D-09/C-02/C-03/C-04/R1 简报统一标 wb_script deferred/预留（不建 crate/不公开 ABI），`OnThink→Intent` 标“超出 C-04 需新裁决”；④D-02 明确 INTEGRATE 默认关、DA-11 严格等价才启用、fallback=DeferredSettlement、删“误差界”哈希替代；⑤正式裁决 GAP-P17/P15：固定工作量配额、墙钟仅遥测、A* 384/2048 仅局部、C-04 预算重分配须确认；⑥D-04 补锁步门控与按档 max_snapshot_bytes/超时；⑦D-07 改写默认关/Background 分区/随机含 step+排序归约、统一 grazed 10 tick；⑧群系语义二选一并同步 D-07/D-08/theme-02/volume-02/04 章；⑨台账 owner 合入 EV-P01…P16（fixture/test/report）、DR-04 增原型戳、更新 I-01–I-03 状态与待裁决队列。

## [2026-12-17T23:30] from=vol-07-engineering-pitfalls-project-matrix type=finding
- 摘要：第 07 册完成（约 3.95 万中文字/16.1 万字符；2 篇 Agent Note 草稿 verify=ok）。产出完整 43 行项目评测矩阵+扩展项目表+六桶聚类、按技术栈/目标学习路径与六周 M0 计划、8 类 66 条避坑红宝书（跨文档统一加 `RB-` 前缀，如 RB-P-01/RB-D-03/RB-ENG-06，避免与裁决 A-01…D-10、基线 C-01…C-27、验证门 M0–M6 冲突）、20 条未解问题 Q-01…Q-20、M0–M6 验证门与验收清单索引，并映射前作 L-01…L-18/K-01…K-16。
- 证据：`synthesis/volumes/07-engineering-pitfalls-project-matrix.md`；`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-07-layered-verify-gate.md`、`2026-12-17-vol-07-redbook-and-project-matrix.md`；`synthesis/blueprint/PERF_BUDGET.md` EV-P01…P16；`synthesis/blueprint/DEMO_VALIDATION_PLAN.md` §6–§8；`synthesis/blueprint/research-prior-lessons.md` L/K/PL。
- 影响范围：蓝图 13/14/15/16/26 章、PR 模板/CONTRIBUTING、后续分册与专题引用、`CONFLICT_ADJUDICATION.md`。
- 建议（跨领域勘误/待裁决）：① 专题 20 主文冲突 5 与摘要仍写“Mindustry 流场 12ms”，D-06 已按源码改为 8ms；专题 07/11 覆盖缺口仍写 `prototype-results.md` 未产出（现已产出）。请主进程同步勘误。② D-10 与 `DEMO_VALIDATION_PLAN.md` §8.4 #4 仍写 `PERF_BUDGET.md` 待产出，实际 v1.0 已产出，EV-P01…P16 待 `evidence-ledger.md` §8 合入；请 owner 合入并裁决 GAP-P17（PathQueue 1.0ms/tick vs planning 0.80ms）、GAP-P18（元素层 0.5–0.6ms 是否单列）与存档 8MiB 对 1024² 热层 16MiB 的压缩前提。③ 验证门 M0–M6（对应 V1–V6）与草案 16 M0–M14、R1 M0–M9+C/A/V 三套编号并存，R1 须二选一并给映射（DEMO_VALIDATION_PLAN §0.2/§6.3）。④ 专题 20 的 9 组裁决建议（G21/G22/G09/G12/G20/G14/G16、冲突 6/7/8/9）尚未进 `CONFLICT_ADJUDICATION.md`，请合入或明确否决。⑤ Bevy 0.20.1 与锁 `=0.18.1` 需在 M0 前最终锁定并写兼容矩阵。

## 2026-12-17T22:05 from=proto-script-bench type=finding
- 摘要：script-bench 脚本 VM 基准（同一整数 think 逻辑：8 事实 + 8 邻域循环 + 5 分支；Rhai 脚本 vs 手写 703 B WAT；三引擎对 131,072 输入与 Rust 真值 0 不一致）实测完成：① 单次调用（含 96 B 视图写入）：Rhai ≈16–18 µs（≈21 ns/op，最大 ≈744 ops），wasmi 0.42 µs（fuel reset 20k/次），wasmtime 0.13–0.15 µs；空函数 0.10/0.074/0.014 µs。② 每 tick 批量 N=100/1000/4000：Rhai 1.66/16.78/73.50 ms（占 4 ms 预算 42%/419%/1837%）；wasmi 0.049/0.445/1.474 ms（1.2%/11%/37%）；wasmtime 0.0118/0.123/0.573 ms（0.3%/3.1%/14%）。③ 0.4 ms 子预算容量：Rhai ≈22–25 次/tick、wasmi ≈810–1080、wasmtime ≈2800–3400；默认档 40 实体 think_rate=5（8 次/刻）→ Rhai 0.13 ms 可用；200 实体 rate=10（20 次）→ Rhai 0.33 ms 占满子预算 83%；大档 800 实体（80 次）→ Rhai 1.33 ms 超 3.3×；竞技场 1000 单位/刻 → Rhai 16.8 ms 不可行、wasmi 0.445 ms、wasmtime 0.123 ms。④ 实例/内存：Rhai Scope ≈0.5 KiB/实例（200 ns 创建）；wasmi 实例 32 µs、69.6 KiB/实例；wasmtime 实例 10 µs、79.2 KiB/实例（均受 1 页 64 KiB 下限支配）→ wasm 每实体一实例不可行（4000 实体≈272/309 MiB），须「每分区共享 1 实例 + 每实体 64 B 状态区按偏移传入」；模块加载期编译（wasmi 6.75 µs/首 178 µs；wasmtime 2.58 ms/首 4.4 ms；Rhai compile 74 µs、Engine 0.18 ms）。⑤ 限额：Rhai `set_max_operations` 10k/50k 对 think 无影响（0 错、≤2% 开销），`spin` 0.21/1.08 ms 确定性报 ErrorTooManyOperations；wasmi fuel 稳态 745–883、`spin` 4.6/23.7 µs 内 OutOfFuel，**但默认 LazyTranslation 使每个 Engine 首调额外 +2905 fuel（预算 1000 时稳态只需 794 却会误报 ResumableOutOfFuel{required_fuel:2905} 并持续失败，直到给足燃料）；改 CompilationMode::Eager（加载 45–57 µs）或预热一次即消除**；wasmtime fuel 658–784、`spin` 3.3/11.1 µs、首调无异常、复跑输出与燃料一致。⑥ 确定性：整数/定点可逐位一致；Rhai 默认 BTreeMap、本构建关闭 ahash/runtime-rng；wasmi 可 floats(false)；燃料/操作数单价随运行时版本变化，存档/回放须记录 runtime 版本与配置；跨平台逐位一致与真实 WorldView 构造成本 `[待验证]`。构建：冷构建（含 wasmtime 51+Cranelift）3 分 57 秒、LTO 重链接 4.5–5 分钟、二进制 17 MB（wasmtime 编译成功，未用 wasmi 替代）。
- 证据：`prototype/script-bench/results/run{1,2,3}.txt`、`results/summary.txt`、`results/probe.txt`、`prototype/script-bench/README.md`、`synthesis/blueprint/prototype-results.md`「script-bench 脚本 VM 基准（2026-12-17）」；机器 i7-12700H（14C/20T，24 MiB L3）/15.8 GiB/Win11，rustc 1.100.1 release；有后台负载（run3 部分指标慢 10–40%，已标 [波动]）。
- 影响范围：I-01 / I-03 辩论；蓝图 13 章（脚本阶段预算与容量）、23 章（Mod/脚本 ABI 与运行时选型）、`exploration.md` §5.3 的容量估算表；C-04（脚本 VM 仅离线评估）与 theme-04 建议的“脚本每 tick 总预算 0.1–0.2 ms”。
- 建议：① 采纳「Rhai 仅点缀档（≤~20 次/tick；40 英雄+神话+领袖 think_rate≥5 时 0.13 ms 可接受）；规模化与竞技场走 wasm（wasmi 作确定性默认后端、wasmtime 作可选加速/竞技场后端），ABI 用只读定长二进制视图 + 整数/定点 + 显式状态偏移」；② 蓝图 13 章脚本子预算 0.4 ms 下按 wasmi ~800 次/刻、wasmtime ~2800 次/刻估算，若选 Rhai 则每调用按 ≤1–2k ops ≈ 20–40 µs 写预算；③ 实现清单写入 wasmi Eager/预热、每 tick 全局燃料截断、运行时版本入回放元数据；④ 未测 Luau/LuaJIT/QuickJS/真实 WorldView/host 导入/多线程分区/跨平台逐位一致，留作辩论前待验证。

## [2026-12-17T23:20] from=r1-ch01 type=conflict
- 摘要：01 章 R1 稿的 X 系列与 13 章 R1 稿 §1.4 内容档口径不一致，需主进程/13/16/20 统一：① 物种——13 §1.4 写 C0=40、C1=150、C2=300+，01 X1（按任务书 §2.2）写首批 40→二批 120→三批 300–500（120 为最低门槛）；② 规则——13 §1.4 写 C2 规则 10,000+，01 X2（按任务书 §2.2 与 R-CR §6.1/§3.5）写编译后可求值规则 20,000–50,000（800–1,200 条手写模板展开，`【推算】[设计估算]`）。另：16 章现状仍为旧 M0–M14；01 的"归属里程碑"列按任务书 §2.17 的 M0–M9/C1–C6/A1–A3/V0–V4 预填，V0–V4 与 26/R-SA V1–V6 的映射待 16/26 收口。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md` §3.1/§7.1/OQ-01-01/OQ-01-03；`13-性能工程与基准.md` §1.4（PB-07a/b/c）；`synthesis/blueprint/research-content-creature-rules.md` §6.1/§3.5；`synthesis/blueprint/R1_CHAPTER_BRIEFS.md` §2.2/§2.17；`synthesis/blueprint/INBOX.md` 2026-12-17T22:10（demo-validation-plan）。
- 影响范围：13（§1.4/PB-07c）、16（C1 内容里程碑与 V 系列）、20（物种/规则批次表与 CN 门禁）、26（demo 编号映射）、00 §2 内容规模表。
- 建议：主进程在波 3 派 16/20 前裁决"规则条数口径"（10,000+ 还是 20,000–50,000）与二批物种数（120 还是 150）；建议 13 §1.4 保留 C0/C1/C2 预算档不变，另加一行"X 系列里程碑门槛（120/300+）与 C2 规则 20k–50k 见 01 §7.1 / 20 章"，或统一改写并同步 PB-07c。

## [2026-12-17T18:55] from=qa-theme-review-round2 type=finding
- 摘要：专题审校 Round 2（18:53 快照）完成：02/05/07/08/09/10/11/13/14/15/16/17/18/19/20 共 15 篇全部通过结构硬门槛（固定 12 小节、CJK 10,365–18,502、锚点表 46–114 行、代码块 7–11、冲突组 6–10、Note verify 双 ok），锚点全量解析 0 缺失、人工抽检 134 条语义失配 0；共 22 项修订（P0×1、P1×7、P2×14）。评级 A×4（08/09/15/19）、A-×11、B×0。
- 证据：`synthesis/qa/theme-review-round2.md`（§4 裁决一致性、§5 跨专题矛盾、§6 逐条 R2-01…R2-22、§7 裁决清单、§8 打回清单）；`synthesis/qa/theme-review-round2-SUMMARY.md`。
- 影响范围：R1 融合与蓝图 02/04/05/07/09/10/11/12/13/14/15/16/18/19/20 章；专题 02/05/07/08/09/10/11/13/14/15/16/17/18/19/20。
- 建议：① **P0 R2-01**：02 的 `TerrainBaseCell`/L117/L297/L370 仍以 `flags` bit2/bit4 承载火/冰、无 `state`、留 `rsv`、`resource` 在热层、`flow_dir` 写“8=无下游”，与 A-01/D-01 冲突，须打回 02 或 R1 按 16 B 注册表重写；② **P1**：裁决 GAP-P17（07 PathQueue 1.0 ms vs 11 规划 0.80 ms）、Mod 存档段号（13 段 20 `mod_data` vs 12 段 12 `mods`）、脚本 VM 定位（13/20 的“P3 可选 WASM”按 §E I-01 标 deferred）、LOD 唯一表/截图基线/2000 实例阈值（19 vs 蓝图 10/art-baseline）、10/15 仍以“视野内/镜头内”定 LOD 违背 C-03；③ 更新 07/11 的 `prototype-results.md` 过时陈述并回链 PERF_BUDGET/EV-P，更新 17 的 I-01 目录过时陈述；④ 另记录 10 L37/L155 与 20 L183 仍写 Mindustry 流场 12 ms（D-06 为 8 ms/60 Hz）。

## [2026-12-17T23:50] from=ext-pixelfx type=finding
- 摘要：`patch-gg/pixelfx` 实为 JS 代码驱动像素特效库（244 个，MIT，非像素字体/GUI 库；仅 3×5/5×7 ASCII 位图字）；实测可运行：`node tools/check.mjs` 全量 244 pass / 0 fail / 4 warn（3m57s），render/act/sheets/compare 成功，Rust 对拍 composite/Bayer 一致。报告 `synthesis/blueprint/ext-research-pixelfx.md`（约 1.5 万中文字）+ SUMMARY；原型 `prototype/pixelfx-demo/`。
- 证据：`repos/ext-pixelfx/README.md:7-26,200-215`、`src/core/fx.js:12-14,100-130`、`src/core/painter.js:9-10,46-77`、`tools/check.mjs:83-216`、`prototype/pixelfx-demo/{check-all.log,bench-out.txt,sheetsize.mjs,port_check.out}`；外部：crates.io 2026-12-17、GitHub 页 HTML。
- 影响范围：蓝图 10（渲染/特效）、19（元素视觉只读映射）、25（特效资产规格与门禁）、13（预算）、14（测试）；专题 19/美术线。
- 建议：① 10/25 采纳 PF-01…PF-24：特效 albedo/emissive 双通道接入单 pass 光照、4×4 Bayer 抖动 vs 真 alpha 烟、显示时钟+派生 RNG、`FxAct` 数据契约（hit-stop 仅表现层、不冻结 10 Hz tick）、`fx_check` 9 条门禁、`fx.ron`+Aseprite JSON 导出；② **预算红线**：全库精灵表原始 RGBA 2.94 GB、76 个 >10 MB、核爆 132 MB、全屏天气单张 65–79 MB（rain PNG 磁盘 2.9 MB/解码 52.7 MB），全屏天气/大场面必须走 WGSL 无状态 pass，仅 ≤2 MiB/≤32 帧/非全屏 one-shot 可烘焙；③ 许可：MIT 兼容须保留 Patch+Hugo Duprez+Hollow Crown 声明，`gallery/fonts` 的 Patch Pixel 字体不在 MIT 禁止使用；Shadertoy 多为 NC-SA 仅参考；④ 不引运行时依赖、不搬 `rig.js`/`onBody` 3D 骨架（侧视 24×38 假人，不适配俯视 3/4 与 16 px/格）。

## [2026-12-18T00:10] from=ext-aiart-pixel-2d type=finding
- 摘要：AI 像素美术/动画与 2D 表现力调研完成（正文约 1.3 万中文字，A01–A89 留档 `web_refs/ext-aiart/`）：AI 仅作草稿/变体/图标/非 T0 基础帧（T0 关键轮廓 0%、总 AI 像素 ≤30% 维持）；2D 走“16 px/格 管线 + HD-2D 光色原则 + 2.5D 法线 + 动态天气”，不做全 3D HD-2D、Spine/Live2D、CRT/色差默认开；新增 AP-01…AP-24 与 `tools/artgen`/`tools/artqa` 规格（Q1–Q16）。
- 证据：`synthesis/blueprint/ext-research-ai-pixel-art-2d-presentation.md` §0/§5/§6；`web_refs/ext-aiart/SOURCES.md`：A17（RD Flow 64 自测真网格/真透明 100%、约 40 色；FLUX.1 dev/Qwen-Image 2.1/Nano Banana 2/GPT Image 2 真网格 0%、1,550–1,700 色，厂商自测待复核）；A16（Burrow：17 h、791 请求→1,804 候选→529 批准≈29%；接缝比 >1.5、部分透明、未去背、帧间调色板漂移为硬门；2 px 环 inpaint + Voronoi；按像素数路由模型）；A20（Pixel Art Fixer，MIT：精确还原 77%、网格对齐 94%）；A63（Dead Cells 3D 骨架→无抗锯齿小尺寸渲染→帧+法线+toon，30 fps、约 50 px）；A65（Sandfox：32×32 法线只“雕刻大形”，画细节=噪声）；A61/A62（Sea of Stars 开发前 6 个月做 100% 动态光照）；A74–A78（Terraria 雨 8–61.5 min 三档、风 0–60 mph 20/16 滞回、雷暴 wind≥20 且 rain≥50%、闪电蓄电 4 s）；A86/A87/A89（Steam 生成式 AI 申报、中国《标识办法》2025-09-01 施行、美国版权局 2025-01 报告）。
- 影响范围：蓝图 10/19/25、02（AI 工具为非构建依赖可选）、13（法线/天气后处理预算）、14（artqa 测试门）、专题 19 与美术线；与 `ART_CONTENT_PIPELINE_PLAN.md` §4.2/§6.6/ART-T21/D-ART-07 对齐（本文增量见 §1.3）。
- 建议：① 25 章在种子文档 §6.6 基础上增 `tools/artgen`（幂等 job JSON+内容哈希+check_cost 预算门+catalog lint+raw/approved 分离）与 `tools/artqa`（色数、网格、alpha 二值、四边透明、接缝比、帧间调色板漂移、脚线/循环、唯一性，硬/警分级），采纳 AP-13…AP-18；② 10 §5.1 按 ART-14/AP-01 改为“法线默认自动生成（elev+材质高度表 Sobel）+ 关键资产手绘”，并加“只雕刻大形、禁高频细节”规则（AP-02）；③ 10 §1/§5 的雨/雾/云影/闪电/风摆/湿面/雪盖全部只读 `weather_snapshot`/`state` 雪位，湿面与雪盖在视图侧派生（AP-03/04/05/10），合并为一个全屏天气 pass 并单列预算（AP-08）；④ 发行前由 `ArtAssetRecord.origin/ai_tools` 汇总生成 Steam 披露清单；离线预生成资产不触发《标识办法》服务提供者义务，若未来做游戏内在线 AI 生成/分享须重评（Q-AP-08，建议法务确认）；⑤ 2D 全局光（Radiance Cascades）、3D 预渲染转像素、GPU 视觉流体列 P2–P3 评估（Q-AP-05/06），不进首版。

## [2026-12-18T00:10] from=ext-aiart-pixel-2d type=decision-request
- 摘要：三处待裁决/同步：① 草案 10 §5.1 “瓦片必须手绘灰度高度图”与 ART-14“默认自动生成、仅崖/山/建筑/巨兽手绘”未裁决；② 25 章种子文档已把 P60 改 `#ff3b30` 解决 P22=P60 重复（ART-01），10 §7.4 是否同步；③ 纹理预算（10 §9.3 high 4096² vs 种子文档 low≤16/medium≤64/high≤128 MiB）需 10/13/25 统一口径。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:274`、`:458-468`、`:602-606`；`synthesis/blueprint/art-baseline-research.md:514`（ART-14）、`:496-500`（ART-01/ART-04）；`synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md:71-86`（§1.3 调色板）、`:463-477`（§6.3 图集预算）；`synthesis/blueprint/ext-research-ai-pixel-art-2d-presentation.md` AP-01/AP-08/AP-17。
- 影响范围：蓝图 10/13/25；`ext-research-rendering-animation.md` RD-17；`art-baseline-research.md` ART-01/04/14。
- 建议：主进程裁决并把结论写入 SHARED_CONTEXT：① 采纳“自动法线为默认、手绘仅关键资产”（AP-01）；② 10 §7.4 用 P60=`#ff3b30` 并声明“源调色板 vs 着色参数”边界（ART-17/AP-19）；③ 预算统一到种子文档一张表（low≤16/medium≤64/high≤128 MiB 含法线与字体，high 仅 `atlas_entities` 4096²）。

## [2026-12-17T23:55] from=r1-ch04 type=conflict
- 摘要：04 章已按 D-07 与 `DECISIONS-BASELINE.md` §3.2.2 写群系判定为“后者覆盖”（`priority` 升序、首条 `priority=0` 无条件兜底、命中继续、后匹配覆盖前者），并加可达性/唯一 priority/遮蔽报告校验。请 03 章 owner 在 `biomes.ron` 语义与 `03 §4.10` 同步：无条件兜底（`meadow`/`rocky-wasteland` 类）置首 `priority=0`，不要把旧草案“其余→草甸”留作末尾规则（在后者覆盖下会覆盖全表）；同时补 C-21 计数 26 = 16 陆地 + 10 水体/冰 与可达性校验（防 `04-songs-of-foss` 的 `bog/marsh/swamp` 永不可达）。另：R-WG §2.3/§3.5 与专题 02 主推“priority 降序 + 命中即 break + 末尾 fallback”，与 D-07 冲突；04 已记反对意见（D-04-01）并请 R2 复核。
- 证据：`CONFLICT_ADJUDICATION.md` D-07；`DECISIONS-BASELINE.md` §3.2.2；专题 02 冲突 2/避坑 1–2；`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`。
- 影响范围：03 §4.10、04 §2.6、R2 审校 A 组。
- 建议：主进程在 R2 前确认群系语义最终口径；03 若已按“命中即 break”写成稿需改回或由主进程改判。


## [2026-12-17T23:40] from=content-bestiary-expanded type=finding
- 摘要：第 20 章正式内容设计稿已落盘：`synthesis/blueprint/CONTENT_BESTIARY_EXPANDED.md`（约 2.16 万中文字，9 节）+ `CONTENT_BESTIARY_EXPANDED-SUMMARY.md`（≤1200 字）+ `data/creatures.sample.ron`（62 条 CreatureDef）+ `data/rules.sample.ron`（96 条 RuleDef）。生物总表 189 条（原 148 保留 144、移除/合并 4、新增 45；12 主类目 A–L；LOD0/1/2/3=15/37/108/29），九条覆盖口径全部达标（普通动物 81、群居/迁徙 64、捕食者 78、幻想 25、亡灵/元素 17、巨兽/龙/海怪 23、智慧种族 12、神祇/天使/恶魔 19、特殊/环境 12）；交互规则 96 条（R-01…R-96，22 类，含六类交互 + 群体警报/驯化骑乘/拟态/领地/啃食作物/传播种子/污染净化/神话灾厄等扩展）；另含 22 个深描、26 群系×物种矩阵、`evolve_from` 加权 DAG（9 谱系 66 边）、6 个群系食物网、命名规范、数值分档表、三层门禁。
- 证据：`synthesis/blueprint/CONTENT_BESTIARY_EXPANDED.md` §0–§9；`synthesis/blueprint/data/creatures.sample.ron`、`data/rules.sample.ron`；上游 `research-content-creature-rules.md` §1/§2/§3/§4/§6、`CONFLICT_ADJUDICATION.md` D-07/C-01…C-03/A-01…A-03/D-01、`ART_CONTENT_PIPELINE_PLAN.md` §3、`synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md` §4.2、`research-worldgen-climate-gridphysics.md` §3.5（26 生境 id）。
- 影响范围：蓝图 20 章（R1-20 直接引用）、04/05 章（物种表/神话状态表引用本文 id）、25 章（`art.template`/T0–T3 对齐）、23 章（Mod 数据样例）、21 章（神祇 `domain_aura`/`max_active`）。
- 建议：① 请主进程裁决 3 个新增开放项：Q-20-1 规则扩展原子（TagOf/HasFlag/Exists/ScaleDamage/Spread/GrazeCell 等 40+ 个）以 `wb_data::dsl::atoms` 为单一真源；Q-20-2 新增 45 条物种的 T0/T1 美术归属按 [ART-P] T0 40 种预算裁剪；Q-20-3 `evolve_from` 权威文件定为 `assets/species/_lineage.ron` 并与 `SpeciesPrototype.evolve_from` 双向校验；② 请 R1-20 注意口径清洗：26 生境 id 中无 `taiga`（→`pine`）与 `cave`（是感知层不是群系），原 [R-CR] 示例中的 `taiga` 需改；③ 样例与完整 Schema 的 10 项差异（十进制 weight、美术模板 extends、变体名 v1/v2 占位、diet 标签化简写等）已在 `creatures.sample.ron` 文件头与文档 §6.2 列明，勿当正式 Schema；④ 本文数值均为 `[设计]` 初值，待 `wb_data --lint` 与 `eco-run` 5000 tick 校准。

## [2026-12-17T23:55] from=r1-ch03-worldgen type=correction
- 摘要：03 章 R1 定稿对生境与风向作两处口径澄清，需要 04 章与主进程同步：① 26 生境 = 16 陆地（含 D-07 要求的 `rocky_wasteland`，seq=0 恒真兜底、后者覆盖）+ 10 水体/冰/湿地（`shallow_sea/deep_sea/reef/stream/river/falls/pond/lake/ice/swamp`）；`estuary` 不单列为规则/BiomeId，改为 `BRACKISH` 标记 + `shallow_sea`（按 R0 §4.9 “estuary 归浅海保 BRACKISH”）；`BiomeId` 0–25 与规则 `seq` 一一对应（0=RockyWasteland…25=Swamp），比 BL-C-21 名单新增 `RockyWasteland`、把 `swamp` 归“水体/冰/湿地”组、把 `estuary` 从规则改为标记，计数仍 16+10=26；② `WIND` 在 `CONTRACTS-R0.md` 的 `C-02/SYS` 表未单列（0x001A–0x001F 为保留区，R0 中 0x0019 是 `REHYDRO`），03/04 的块 ±30° 风摆随机流需主进程分配 SystemId 后再引用；③ 另：03 章把 `BiomeDef` schema、`BiomeId`(26) 与 `BiomeRule` 定义权放在 03 §4.10，生态数值字段（燃料/种子库/成熟年数/`pft_base`/`degrade_to`）仍由 04 `biome.ron` 填写；`OreVein` 侧表与 `pending_hydro` 是否入段 18D 请 12 章确认命名。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md` §1.4/§2.3/§4.10/§4.12/§7.5/§12 Q-03-01/Q-03-12/Q-03-16/Q-03-17；`synthesis/blueprint/CONTRACTS-R0.md` §1.1/§2.2/§3.4；`synthesis/CONFLICT_ADJUDICATION.md` D-07；`synthesis/blueprint/DECISIONS-BASELINE.md` BL-C-21/§4.2；`synthesis/themes/01-worldgen-terrain.md` 避坑 1、`02-ecology-biomes.md` 冲突 2；`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`。
- 影响范围：03/04/09/12 章、专题 01/02/03、`CONTRACTS-R0.md` C-02/SYS 表、`CONFLICT_ADJUDICATION.md` D-07 执行注记。
- 建议：主进程追认 26 生境组成（Q-03-01）并在 R0 C-02/SYS 补 `WIND`（或指定复用规则）；04 章 `biome.ron` 增 `rocky_wasteland` 与 `swamp` 的域标注并把规则求值改为“seq 升序、不 break、后者覆盖”；12 章在段 18D 为 `OreVein`/`WorldHeader`/`pending_hydro` 定子区名与哈希范围。

## [2026-12-17T23:59] from=evidence-ledger-v1.1 type=deliverable
- 摘要：`synthesis/blueprint/evidence-ledger.md` 已升 **v1.1**：§7.2 合入真实 **EV-P01…EV-P16**（与 `PERF_BUDGET.md` §2.1/§2.4 一一对应；来源 `prototype-results.md` §sim-core L7–L78；硬件 i7-12700H/20T·Win11；戳 `【原型实测·开发机】`；未附 fixture/test 时正文须标 `[原型未迁移]`、不得当目标机保证/验收阈值）；§1.2.1 定稿第七类原型戳与 EV-R 辅助戳；新增 **§8 R1 新增数字登记规则（EV-R-xx）**（7 列格式、选戳顺序、RACI、候选草表 C1–C8）；§4 标注 12/13/14/15“R1 处理中”；§9.2 列一致性差异 10 条。摘要文件已同步。按本次可写范围（仅台账/摘要/INBOX 追加）**未创建** `evidence-ledger-additions.md`，替代通道见台账 §8.6。
- 证据：`synthesis/blueprint/evidence-ledger.md` §1.2.1/§7/§8/§9.2；`synthesis/blueprint/PERF_BUDGET.md:52-115`；`synthesis/blueprint/prototype-results.md:7-171`；`synthesis/blueprint/CONTRACTS-R0.md:28,488-518,537,541-568,573-590`；`synthesis/volumes/01-overview-reference-architecture.md:979`、`05-architecture-performance-gpu.md:854`、`06-data-save-modding-reverse-engineering.md:1090`；`synthesis/qa/decisions-redteam-review.md`；`prototype/render-demo/results/bench.json`。
- 影响范围：蓝图 01/02/03/04/05/09/11/12/13/14/16/17/19/26；`PERF_BUDGET.md`/`prototype-results.md`/卷 01/05/06；R1/R2/R3 子进程。
- 建议：① 主进程批准 EV-R 号段（首批于 R1 波次收口分配）并决定是否创建 `synthesis/blueprint/evidence-ledger-additions.md`；② 统一称 EV-P 表在台账“§7.2”（卷 01 §11 #1、卷 06 §12.2、PERF_BUDGET §2.4/§6.5 现称“§8 EV-P”）；③ 同步 `PERF_BUDGET.md`：script-bench 已实测（`prototype-results.md:80-171`，INBOX `proto-script-bench` 22:05）需分配 EV-P25…P28 并更新 §2.2/GAP-P03/GATE-13；`render-demo/results/bench*.json` 已落盘，待 owner 在 PR 追加节后分配 EV-P17…P24；§3.3 旧阶段预算（0.80/0.50、2b 0.5–0.6、总 4.5–4.6）按 R0 C-04 重分配（GAP-P17 已按 R0 §4.2.1 关闭）同步，并裁决 Move 0.40 ms vs EV-P09 外推 1 万移动≈0.47 ms；④ 卷 05 §11.2 #1 仍称 PERF_BUDGET 未产出、卷 01 §11 #1 仍称 GAP-P17 待裁决，请主进程勘误；⑤ DR-04/00 证据等级补“第七类原型戳 + EV-R 辅助戳”；⑥ EV-P01…P16 缺逐项 fixture/test 绑定（PR 仅给命令与 11 单测），请原型 owner 在 M13 前补齐。

## 2026-12-17T23:10 from=theme-13 type=correction
- 摘要：专题 13 按 R2-04 完成修订：WASM/脚本化 mod 运行时由“P3 可选 WASM”改为 **deferred**（远期可选，不在蓝图书范围；不建 `wb_script` crate、不公开 ABI；重访触发条件：P2 完成后有明确性能/安全需求实测，且满足 I-01 verdict 四项条件）；P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集 `ActionSpec` 规则 DSL（I-01 B）；保留 P8/N1/N2 与对比表 WASM/Lua 行作为调研证据与重访草案。存档段 20 `mod_data` 已按 `CONTRACTS-R0` v0.1〔R0:C-03/SAVE-20〕对齐（`schema_version: u32`、`state: BTreeMap<String, Vec<u8>>`；不直接混入 `world_hash`、全部进 `file_hash`，仅影响模拟的注册槽键进哈希；SAVE-17 `mods`、SAVE-19 `patches` 引用）。`prototype-results.md`（sim-core/script-bench，2026-12-17）已产出，旧“未实测”表述已更新。
- 证据：`synthesis/themes/13-data-driven-modding-reverse.md`（修订头注、C5、F1③、P8、对比表、决策树/矩阵、N1/N2、覆盖缺口）；`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-13-data-driven-modding-reverse.md` 第 7 条与重访信号；`synthesis/qa/theme-13-fix-log.md`；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`；`synthesis/blueprint/CONTRACTS-R0.md` v0.1 §3.4；`synthesis/blueprint/prototype-results.md` §sim-core/§script-bench。
- 影响范围：专题 13、20（NICE-4 由 20 负责）、蓝图 13/20/23 章（脚本层表述与重访触发条件）、专题 12（段号以 v0.2 复核为准）。
- 建议：R1 融合时统一写“P0–P2 数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集规则 DSL；WASM/脚本化 mod 运行时 deferred”；`prototype/script-bench` 仅作重访证据归档，不改变 I-01 裁决。

## [2026-12-17T23:55] from=content-world-lore type=finding
- 摘要：世界观/文明/宗教/历法/命名/编年史模板成稿：`synthesis/blueprint/CONTENT_WORLD_LORE.md`（v1.0，约 2.15 万中文字）＋ `CONTENT_WORLD_LORE-SUMMARY.md`（1037 字符）＋ `synthesis/blueprint/data/lore.sample.ron`（124 个顶层条目，RON 括号/引号配平；含 7 时代、12 种族、12 信仰、14 神祇、12 祝福/诅咒、8 节日、8 神话生物、5 末日、10 故事模式、8 编年史模板、8 命名基、12 神力叙事）。默认世界「初火界」：超凡＝「神祇—信仰—神恩 Favor—神力 PowerOp」四层且全部走 `CommandKind::Power(PowerOp)` 同一通道（resolve 纯＋apply 唯一写入），无独立魔法黑箱、无每格新字节、无新周期；26 群系按 D-07（16 陆地＋10 水体/冰，显式 priority + fallback）；12 种族美术全部复用 25 章五轴/9 体型模板。
- 证据：`synthesis/blueprint/CONTENT_WORLD_LORE.md` §0.2、§1.2、§5.1、§7.1、§8；`synthesis/blueprint/data/lore.sample.ron`；上游 `synthesis/CONFLICT_ADJUDICATION.md:45,59-65`（DR-05/D-01/D-05/D-07）、`volumes/04-…md:45,553,956-1095`、`research-weather-disaster-powers.md:826-903,1046-1200`、`ART_CONTENT_PIPELINE_PLAN.md:223-233,393`、`volumes/02-…md:515`。
- 影响范围：蓝图 21 章 §4/§5、22 章 §1–§6、20 章 §6/§7、25 章 §3/§5；`wb_data` 新增原型文件 `races/faiths/deities/blessings/eras/calendar/festivals/origin_myths/dooms/story_patterns/chronicles/name_bases.ron`。
- 建议（请主进程裁决/转交）：① O-LORE-01/02 历法口径——DR-05 的 400/240 与「季=100、月=40、刻=10」不嵌套：本文定「年 400 / 季 100 权威；月=40 仅账期月（复用既有 40 tick 经济周期）且不与季嵌套；刻=10 仅季内显示细分；日=240 仅昼夜相位、不是历法日」，请确认并写入 22 章与 UI 规范；② 41 项必装 PowerOp 计数口径＝A6+B10+C13（不含 nuclear/combo）+D12（对齐 ART 图标表 389-403 行）；③ 本文新增扩展 id `dragonkin`（第 12 种族/半神后裔）与 `colossus`（巨像），请 20 章 owner 登记进 148 候选外「扩展 12–20 种」；④ 22 章请确认 `ChronicleEntry` 追加 4 个内容字段（`calendar/faith/deity/era`）与 `DoomOmen`/`DoomAverted`/`Prophesy`/`KinSlain`/`DragonSlain` 等事件 kind；⑤ 25 章确认首版 6 神话＋4 神使名单（赤龙/海怪/鹏/独眼巨人/凤凰/树精＋太阳/雷/森林之母/瘟疫使者，O-LORE-05）；⑥ 蒸汽/灵能两可选时代默认 `era_steam/era_mythic=false`（O-LORE-03）。

## [2026-12-17T23:55] from=r1-ch06 type=finding
- 摘要：R1-CH06 已落盘（`06-人类个体与家庭.md` v0.4，17,412 汉字；附注 `06-人类个体与家庭.fusion-notes.md`；变更记录 `r1-changes/CH-06.md`）。关单 C-02/C-05/C-10/C-14/C-15，落 GAP-06/10/20 个体侧；共 6 项跨章需协同：① 13 §5 分频注册表新增行——健康/体温/疾病/情绪 40、生育 40、LifeEvent 100、关系漂移 100、断代巡检 4000、LOD 检查 8（相位 `hash(seed, sys, stable_id) % period`）；② `wb_core::sys` 请登记 `RELATION`/`MOOD`/`REPRO`（候选 31–33）；③ 12 章存档段 7/8/12/14 需容纳扩展组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState` 与 `Roster.tier/pregnant_until/mood`，并确认 `world_hash` 覆盖；④ 22 章需统一 `Event` 命名（06 用 `event_id/parent_event_id`，专题 16 用 `seq/parent_seq`）与 `text_key/args/data`；⑤ `DECISIONS-BASELINE §3.2.9` 写“DeathCause 并集 14 变体”，按 BL-C-15 枚举块逐项为 **15**（生态 7 + 人/文明 8），请 27 台账勘误；⑥ `CONTENT_WORLD_LORE.md` 与 08 §4 命名/文化表尚未落盘，06 暂以 `NameRecord`/`CultureId`/`LanguageId` 为接口。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md` §1.2/§1.5/§2.4/§4.4/§4.5/§5.1/§10–§13；`06-人类个体与家庭.fusion-notes.md` §3/§6/§11；`synthesis/blueprint/DECISIONS-BASELINE.md:384-429,715`（BL-C-15 枚举块）、`:878-882`（分频）、`:841-858`（存档段）、`:756-777`（SystemId）；`synthesis/CONFLICT_ADJUDICATION.md` C-01/C-03/D-02/D-05/D-09。
- 影响范围：蓝图 02（类型登记簿/SystemId）、05（needs.ron/Where::Air/RelKind/DeathCause）、07（Location/Job/Reservation 接口）、08（Household/Culture/Faith/继承/难民/口粮）、12（存档段与 world_hash）、13（分频与预算）、21（改信/Displaced/疾病）、22（Event/Chronicle）、27（决策库/台账）、26（H-01…H-13 与新增 T15–T30）。
- 建议：主进程把①③④并入 R1 波次 2 的 13/12/22 章任务卡；② 由 02 章在 `wb_core::sys` 追加；⑤ 由 27 章更正为 15 变体；⑥ 待 08 §4/25 落盘后回填接口。

## [2026-12-18T00:45] from=prototype-content-schema type=finding
- 摘要：内容校验原型 `prototype/content-schema` 完成（serde 1.0.230 + ron 0.8.1，10 集成测试全过）：手写 53 生物/29 规则 0 错 0 警；生成 500 生物/5000 规则（2.79 MiB）全管线 157 ms（IO 109、解析 27、合并 7、校验 9.5、索引 1.1 ms）、常驻堆 8.0 MiB；1000 生物/20000 规则（9.30 MiB）373 ms（IO 220、解析 94、校验 36、索引 5 ms）、27.3 MiB、0 错。匹配 100 查询中位 7.3 µs / 44.6 µs（top5）；20k 规则随机查询候选 ~1400（ev 733+周期 666）→位集 824→when 108→命中 59，折 500 事件/tick 约 22–32 ms，远超 0.5 ms 目标——须 (event×subject_tag) 倒排/原型缓存/条件编译为 ID/周期二次分桶，且规则需规范化为顶层 `All([Tag(...)])` 正合取。
- 证据：`prototype/content-schema/README.md`（§6 结果、§7.3 DSL 必须修改清单）、`results/{validate,demo-errors,run1,run2,run3}.txt`；`synthesis/blueprint/prototype-results.md` 的 `## content-schema 内容校验原型（2026-12-17）`。
- 影响范围：蓝图 20（CreatureDef Schema / 规则 DSL / 内容门禁 / 性能预算）、05（ReactionTable→Condition 升级）、13（内容加载与规则求值预算）、02（RON 格式约定）。
- 建议：① 20 章 DSL 定稿采用闭合枚举写法（`Hunger(Gt(0.30))`、`Dist(Other, Le(9.0))`、`Derived(from: "...")`），修正 R-01/R-05 `Exists` 与 §3.2 语法矛盾、R-12/R-24 混用位置/命名参数、`HasEffect("wet")==false`、`None` 目标、事件名内嵌参数（`killed_by_tag:undead`/`ability:fire_breath`）等问题；② 格式约定写明 RON 0.8 需 `implicit_some`（或全量 `Some(...)`）与语义错误只有“文件+条目+字段路径”无行号；③ 性能预算把“事件索引的候选选择性”列为独立验收项：随机 20k 规则已超 0.5 ms 目标，需补 `(event×tag)` 倒排、`pair_cache`、ID 编译与周期 `(period,phase,tag)` 分桶后再测；④ 内容组织避免“每定义一文件”（Windows 1000 文件 IO 220 ms，占总管线 59%）。

## [2026-12-17T19:10] from=audio-design type=finding
- 摘要：音频方案落盘（`synthesis/blueprint/AUDIO_PLAN.md`，约 1.73 万中文字；摘要 `AUDIO_PLAN-SUMMARY.md`），7 项跨领域结论需主进程/相关章 owner 吸收：① **Bevy 0.20.1 默认 feature 含 `audio`（=`bevy_audio`+`vorbis`，拉入 rodio 0.22）**；采用 `bevy_kira_audio =0.27.1`（kira 0.12，MIT/Apache）必须 `default-features=false` 去掉 `audio`，features 取 `ogg/flac/wav/spatial/settings_loader`（crates.io/docs.rs/GitHub 2026-12-17 核查）；02 章/17 章“未核对”可更新。② **音频资产与 `audio.lock.json` 不得进 `world_hash`/`data_hash`/回放**（否则换音效即废回放），建议单列 `audio_hash` 仅作资源锁；视图 RNG 用独立 `SaltTag::Audio`；`--audio-null` 输出可断言 JSONL。③ **两套响度不可混用**：草案 05 §2.2 的 `Sounds`/`SoundKind`/`loudness` 是模拟听觉（入档、影响 AI）；播放音频为视图浮点参数、不入档；`SoundKind` 枚举放 `wb_api`。④ **Ashfolk 音频不可复用**：`repos/01-ashfolk/src/audio/sounds/README.md:1-5` 明示为 ElevenLabs 制作、不在 MIT 内、“all rights reserved. Please don't reuse”；只可参考其 4 总线/24 声部/参数化环境混合的工程做法。⑤ 25 章建议扩为“美术与音频素材管线”（或音频附录）：48 kHz、短音效 WAV 单声道/长音与音乐 OGG、LUFS 目标、238 条 SFX（含 50 特定生物）+16 曲+10 stinger、三档包体 ≤24/56/112 MB、运行时 ≤32/56/88 MiB、M0–M6 ≈1,170–1,920 h；`assets/audio/` + 同 schema `SOURCES.csv`/`CREDITS.csv` + AI 音频登记（签名音 0% AI、直接条目 ≤30%）。⑥ 13 章内存/性能表建议新增音频行（主线程 ≤0.2 ms/帧、混音线程 ≤3% 单核 @24 声部、不计入模拟 tick 4 ms 预算）。⑦ 13 种 `WeatherKind`/`HazardKind`/`PowerOp`/`Doom` → `sfx_map.ron` 映射见方案 §4/§5；20 章 `species.ron` 建议加 `audio{call,fallback_tag,pitch,aggression,caption_key}`。
- 证据：`synthesis/blueprint/AUDIO_PLAN.md` §1/§2/§5/§6/§7/§8/§9；`repos/01-ashfolk/src/audio/sound-engine.ts:6-16,92-118,482-514`、`voices.ts:1-33`、`ambience-levels.ts:44-76`、`scripts/sound-leveling.ts:10-29`、`sounds/README.md:1-5`；crates.io `bevy/0.20.1`（default=`2d,3d,ui,audio`，`audio=bevy_audio+vorbis`）、`bevy_kira_audio 0.27.1`（2026-10-13，MIT OR Apache-2.0）、`kira 0.12.6`、`bevy_audio 0.20.1`→`rodio ^0.22`、`oddio 0.7.4`（2023-10-15 后停更）；FFmpeg `loudnorm`/`ebur128`；Freesound FAQ、Kenney support、CC0/CC-BY 4.0（均 2026-12-17 访问）。
- 影响范围：蓝图 02/05/06/07/08/10/11/12/13/14/16/17/19/20/21/23/24/25/26 章；专题 19；`assets/` 目录与许可台账；R4 视图/音频工程。
- 建议：主进程裁决 Q-AU-01…10（25 章归属、响度目标 -18 LUFS-I、分层曲 6→3、50 特定生物名单与 20 章首版物种对齐、AI 音频比例、TTS、截图回归 `--audio-null`、外包、Web 原型验收），并把 D-AUD-01/04/05/07/10/12 写入 `CONFLICT_ADJUDICATION.md` 与 25 章；R1-02/12/13/17/25 章 owner 按 AU-01…AU-20 合入。


## [2026-12-17T23:10] from=ext-oss-game-mods type=finding
- 摘要：开源 Mod 生态横向调研完成（`synthesis/blueprint/ext-research-oss-game-mods.md`，约 2.06 万中文字；摘要 `ext-research-oss-game-mods-SUMMARY.md`；来源台账 `web_refs/ext-mods/SOURCES.md`；浅克隆 4 个 WorldBox Mod 于 `repos/ext-mods/`）。核心结论：成熟 Mod 生态靠“内容声明—补丁语义—加载顺序—校验报错—版本协商—存档归属”六件契约，而非脚本能力。可迁移样本：① ChineseName 命名包（`format/id/version/requires{id:minVersion}/priority/supplemental` + `RuleEdits` 补丁 + `PackageMigrations` 重命名链/`rename-conflict` 诊断 + 按世界启用；但世界状态写 `MapStats.custom_data`，为反例）；② PoliticalWorld SDK（`AddonDefinition.RequiredCapabilities`、校验码 `PW1xx`、事件总线递归深度上限+逐订阅者 try/catch、`WorldQuery` 显式上限、`GetWorldSessionId`、`Data/Tags/Migrations` 命名空间化与惰性迁移、`KNOWN_RISKS` 十条）；③ CDDA `mod_interactions/<mod_id>/` 条件跨 Mod 补丁与 `extend/delete/relative`（仅容器、仅已有 copy-from，不支持只 warning）；④ RimWorld `LoadFolders.xml`（IfModActive）+ 12+ 种 PatchOperation（Def 载入后、继承展开前按 Mod 顺序执行）；⑤ KeeperRL `inherit/append/modify append` + 硬 tag 版本匹配 + 失败回退 vanilla；⑥ SoS 整文件 `__OVERWRITE`/单键覆盖/`_IgnoreVanilla.txt` 与 `>ADD/>MUL` 修正器（社区文档）。反例：CW 的 `SmoothLoader._actions` 字符串插步骤、自建线程/每帧 Update、旁路存档迁移函数 `NotImplementedException`；PowerBox 墙钟 `Scheduler`；NML 依赖无版本范围/`targetGameBuild` 未校验/不可卸载。
- 证据：`repos/ext-mods/ChineseName/Source/Naming/Configuration.cs:9-32,429-478`、`Source/Naming/PackageMigrations.cs:10-45`、`Source/Naming/Game/WorldNamingStore.cs:13,249-276`；`repos/ext-mods/PoliticalWorld/src/PoliticalWorld/API/PoliticalWorldAPI.cs:53-70,493-522`、`src/PoliticalWorld/API/Events/PoliticalEventBus.cs:319-392,520-574`、`docs/en/{data-storage,validation-diagnostics,world-lifecycle}.md`、`KNOWN_RISKS.md`；`repos/ext-mods/Cultivation-Way-Core/Code/Save/{CW_SaveManager.cs:11-43,SaveVersionManager.cs:7-12}`、`Code/CW_Core.cs:50-117,210-239`；`repos/18-cataclysm-dda/src/init.cpp:553-625`、`src/generic_factory.h:245-298,869-955`；`repos/35-dfhack/docs/guides/modding-guide.rst:38-98,344-470`；`repos/07-keeperrl/main_loop.cpp:536-546,921-953`、`pretty_archive.cpp:378-430`；`repos/12-mindustry/core/src/mindustry/mod/Mods.java:36,610-620,803-956`、`Scripts.java:19-46`、`ContentParser.java:498-515`；RimWorld Wiki PatchOperations/Mod folder structure（`web_refs/ext-mods/raw/`）；`repos/ext-mods/PowerBox` 的 `Code/Scheduling/Scheduler.cs:11-27`（网页抓取）。
- 影响范围：蓝图 13/20/23/25 章（GM-01…GM-22，详见主报告 §10）；专题 13（补强 C7/C8/C11/C12/C13/C16 的外部实例）、专题 12（段 20 `mod_data` 与 `save_schema`）、专题 20（校验/诊断/治理）。
- 建议：① 23 章采用“Manifest 四层版本（game/api/data/save）+ `depends[{id, range}]` + `required_capabilities`/`provides_capabilities` + `load_if` + `permissions`”；② 补丁采用“对象内继承 `base/mixins` + 独立 `patches/*.ron`（稳定 ID + 闭集 Replace/Merge/Append/Remove/Relative + `when.mod_loaded` + 逐字段 `SourceTrace` + `wb mod trace`）”；③ 20/23 章固定 `content/<type>/` 目录约定与 `DefBase` 公共字段，ID 强制 `mod_id:local`，并提供 `migrations/ids.ron` 重命名链；④ 25 章采用共享 `SpriteSheet`（逐帧 pivot/rect/duration_ms/events，默认 10 fps）与 `assets/LICENSE`；⑤ 开放问题 Q-GM-01…08（内容类型表归属、Relative 舍入/叠加顺序、`load_if` 条件种类、`permissions` 强制时点、`WorldQuery` 默认上限、`mod_data` 模拟边界、纯补丁 Mod、资产覆盖 vs 显式 Patch）请主进程裁决。

## [2026-12-18T00:50] from=theme-11-performance-parallel-gpu type=correction

- 摘要：专题 11 已按 R2-02/R2-05/R2-06 与 `CONTRACTS-R0.md` v0.2 完成修订（`synthesis/themes/11-performance-parallel-gpu.md`；日志 `synthesis/qa/theme-11-fix-log.md`）：① 预算口径改引 R0 v0.2——〔R0:C-04/STG-4〕planning 1.00 ms@1024² = 4u 效用 0.30 + 4p 路径 0.70〔STG-4U/STG-4P〕，`PathQueue` 1.0 ms/tick 为 P95 硬守卫（典型 0.70 ms；〔R0:C-04/GATE-08〕`path_ms_p95 ≤ 1.0 ms`，超限走 `path_backlog`），〔R0:C-04/STG-2〕环境 0.80 = 2a 0.30 + 2b `grid_physics` 0.50〔STG-2A/STG-2B〕，1024² 合计 4.00 ms〔STG-SUM〕；已删除旧“规划 0.80/路径 ≤0.50”与旧清单（冲突 5、P4 参数段、表 A、C13、Agent Note 同步）；② 过时“prototype-results.md 尚未产出/缺失”全部更新为回链 `synthesis/blueprint/prototype-results.md` §sim-core、`PERF_BUDGET.md`、`evidence-ledger.md` v1.1 EV-P01…P16（CA 1024² 1.79 ms/2048² 7.74 ms、脏块跳过 0.408/0.982 ms、并行 2/4/8T 1.60×/2.77×/4.65× 与 1.60×/3.02×/5.25×、流场 1.96 ms、调度 100 万 0.103 ms 等），并保留 `[原型未迁移]` 与 GAP-P09/P15/P18 诚实声明；③ `12-mindustry` 流场统一写 8 ms/60 Hz（`Pathfinder.java:26-28` 源码实读，旧报告 12 ms/30 FPS 已按 D-06 纠偏不再引用）。
- 证据：`synthesis/qa/theme-11-fix-log.md`；`synthesis/blueprint/CONTRACTS-R0.md:625-642,704`（STG-1…STG-SUM、§4.2.1、GATE-08）；`synthesis/blueprint/prototype-results.md:20-55`；`synthesis/blueprint/evidence-ledger.md:399-420`（§7.2 EV-P01…P16）；`synthesis/blueprint/PERF_BUDGET.md` §2.1。
- 影响范围：专题 11 主文与 Agent Note；蓝图 13 章（预算表）、07/09 章（寻路预算一致性）；`synthesis/themes/EXTRA_INDEX.md` 无需追加（未新增 part/appendix）。
- 建议：主进程在 R1 收口时统一核对 07/09/11/13 的 planning 1.00=0.30+0.70 与 PathQueue 1.0 ms 守卫表述。

## [2026-12-18T00:50] from=theme-11-performance-parallel-gpu type=correction

- 摘要：`synthesis/blueprint/PERF_BUDGET.md` §3.3（v1.0）仍保留旧值（规划 0.80/路径 ≤0.50/感知 1.00/commit 0.60/cycles 0.40/events 0.20/publish 0.40；2b grid_physics 0.5–0.6 使总预算 4.5–4.6 ms），与 `CONTRACTS-R0.md` v0.2 §4.2.1/§4.2（planning 1.00=0.30+0.70、PathQueue 1.0 硬守卫、GATE-08、2b 0.50 并入环境 0.80、合计 4.00 ms）冲突（同 `evidence-ledger.md` §9.2 #4 已登记）。专题 11 已按 R0 v0.2 书写并标注“PERF_BUDGET §3.3 旧值待其 owner 同步”；请 PERF_BUDGET owner 在 R1 内把 §3.3/§5 更新为引用 R0 v0.2 编号，避免 02/05/09/13 章照抄旧数字。
- 证据：`synthesis/blueprint/PERF_BUDGET.md:154-162,171,184,255`；`synthesis/blueprint/CONTRACTS-R0.md:625-642,704`；`synthesis/blueprint/evidence-ledger.md:535-541`（§9.2 #4）。
- 影响范围：蓝图 02/05/09/13 章；专题 05/07/09/11；`synthesis/qa/` R1 审校清单。
- 建议：PERF_BUDGET owner 同步后回写 `INBOX.md`；13 章 R1 已按 R0 v0.2 引用，不受影响。

## [2026-12-17T23:55] from=r1-doc-10 type=finding
- 摘要：10 章 R1 已完成并按 SHARED_CONTEXT §9 M-03/M-06 对齐（自动法线默认、P60 `#ff3b30`、纹理 low 16/medium 64/high 128 MiB 且 high 仅 `atlas_entities` 4096²；pixelfx PF-01…PF-24、AI AP-01…AP-24 已落 §5.10/§6.8/§7.11/§13）。上报三项跨章发现：① `prototype/render-demo/results/` 已有 `bench.json`、`bench_run1–3.json`、`selftest.json`、7 张截图（2026-12-17 18:50–18:52），`prototype/render-demo/bevy-bench/` 已建（`bevy = "=0.20.1"`，`src/main.rs` 仍为 `stub`，B4 未出数）；但 `prototype-results.md`（18:25）、`PERF_BUDGET.md` §2.2/§5 GAP-P02、草案 13 §7 仍写 `results/` 为空，EV-P17…EV-P24 未登记。关键原始数（i7-12700H / RTX 3060 Laptop / Vulkan / wgpu 31.0.1 / release opt-level=3 lto=false cgu=16 / 200 帧预热 60 / 无呈现）：rt640 20k 精灵串行 P95 0.846–1.056 ms、GPU 0.140–0.154 ms、1% low 627–952 FPS；20k+128 点光串行 P95 1.157–1.754 ms、GPU 0.408–0.514 ms；过绘 1.14×（仅地形）/2.81×（1k）/9.48×（5k）/34.48×（20k）；4 页分桶 8 draw vs 不分桶 14,990 draw（P95 2.509 ms）；selftest 7/7（640×360 2× 放大 0/921,600 差异、480×270 letterbox、GPU/CPU 地面 0/230,400 差异等）。该原型为 wgpu 直接 48 B 实例批、非 Bevy、无 UI/字体。② `ART_CONTENT_PIPELINE_PLAN.md` §4.2 天气视觉表列 12 类 + 局部天气体，漏列 R-WX §2.2 的 `Gale`（13 种应为 Clear/Cloudy/Overcast/Fog/Rain/Snow/Blizzard/Thunderstorm/Gale/HeatWave/ColdWave/Drought/Sandstorm）；10 §5.7 已补，25/21 需同步。③ 过绘 ≤2.5× 与可见实体 ≤5,000/20k 压测冲突：2.5× 仅 ≈800 个满尺寸 16×24 精灵 + 地形；10 §9.4 裁决分档（low/medium ≤2.5×、high/桌面独显 ≤10×；20k 仅 B4/B5 压测；480×270 不降精灵填充），需 13 §7 与 CONTRACTS-R0 C-04/RENDER-04 同步。
- 证据：`prototype/render-demo/results/{bench.json,bench_run1.json,bench_run2.json,bench_run3.json,selftest.json,bench_run3_stdout.txt}`；`prototype/render-demo/Cargo.toml`、`bevy-bench/Cargo.toml`、`bevy-bench/src/main.rs`；`synthesis/blueprint/prototype-results.md`；`PERF_BUDGET.md` §2.2/§5 GAP-P02；草案 `13-性能工程与基准.md` §7；`synthesis/blueprint/research-weather-disaster-powers.md` §2.2（L149–191）；`synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md` §4.2（L344–355）；`synthesis/blueprint/CONTRACTS-R0.md` C-04/RENDER-04；`synthesis/blueprint/10-渲染与像素美术.fusion-notes.md` §7；`synthesis/blueprint/r1-changes/CH-10.md`。
- 影响范围：`prototype-results.md`、`PERF_BUDGET.md` §2.2/§3.4/§5、`evidence-ledger.md` EV-P17…P24、`CONTRACTS-R0.md` C-04/RENDER-04、蓝图 13 §7、14（B1–B12/截图）、25 §4.2（Gale）、26（V4 渲染用例）、21、02（`wb_render` 子 crate 拆分仍待验证）、R4 渲染/美术。
- 建议：① 主进程/台账 owner 把 render-demo 原始产物正式登记为 EV-P17…EV-P24（附主机/构建/无呈现/非 Bevy 差异），并更新 `prototype-results.md`、`PERF_BUDGET.md` §2.2 与 13 §7（不再写 results 为空）；② 原型 owner 补完 `bevy-bench` B4/B5（Bevy 内置 `Sprite` 20k）与 render-demo 的 B3/B9/B10 完整项、5 个 WGSL 特效增测；③ 13 章 owner 按 10 §9.4 裁决过绘分档并回填 RENDER-04；④ 25/21 章补 `Gale` 天气视觉；⑤ 10 章不自行改上述文件，待主进程合入。

## [2026-12-17T19:20] from=impl-review-i0 type=decision-request
- 摘要：I0（393da1a）审校结论“有条件通过”（P0×3/P1×8/P2×8）；`wb_core` 实现正确、91 测试全绿，但提交时 `CONTRACTS-R0.md` v0.1 已落盘（18:48）而代码未对齐：① `SystemId` 53 项连续编号 vs R0 64 行十六进制表（缺 29、自造 18、别名 6，缺 `FreqSpec/due`）；② `derive_seed/stream` 签名/算法异于 C-02/HASH-01（`salt` 宽度三处不一：契约 u64 / 基线 u16 / 代码 u32），且 `world_seed^sys` 线性异或致 `(135,AI)` 与 `(134,JOB)` 碰撞；③ `EntityId/SlotKey/OrderKey` 与 R0 `PermId/Handle/{tick,phase,priority,id}` 不符；另 `Pcg32` 无 `from_state`、SlotMap 无 alive/压实、`StateHasher` 与 DEV `blake3` 口径冲突、docs 仍称 R0 未落盘、crate 10 vs R0 14、工具链未钉 1.100.1。
- 证据：`game/crates/wb_core/src/sys.rs:80-187`、`rng.rs:210-242`、`ids.rs:103-132`、`slotmap.rs:116-166`、`hash.rs:9`；`synthesis/blueprint/CONTRACTS-R0.md:186-258,341-352,371-384,436-439`；`DECISIONS-BASELINE.md:272`；详版 `synthesis/qa/impl-review-i0.md`。
- 影响范围：I1-wbapi、I1-wbworld、I3-wbsim、I4-wbsave（种子/编号/类型/存档口径）。
- 建议：① I1 开工前派发 `fix-i0-contract` 按 R0 重写 `SystemId`、`derive_seed/stream` 并冻结 `PermId/Handle/OrderKey` 命名与布局（或走 R0 变更流程）；② 主进程裁决 `salt` 宽度（u16/u32/u64）与 `WorldSeed`/`Event` 等命名；③ 钉 `rust-toolchain.toml=1.100.1`、CI 补依赖方向 job 并修正 `ARCHITECTURE.md:86` unsafe grep 假阳性；④ I0 旧 RNG 向量随重对齐重录。

## [2026-12-17T19:12] from=render-demo type=finding
- 摘要：`prototype/render-demo` 渲染基准完成（wgpu 31.0.1 离屏 + Bevy 0.20.1 内置 Sprite 对照；RTX 3060 Laptop/驱动 560.94/Vulkan/i7-12700H/Win11；3 次中位）。① 20k 可见精灵+3 层瓦片（1,330 实例），640×360 虚拟分辨率+最近邻 2×→1280×720、单页图集 48 B 实例化+Y 排序（5 draw）：串行 P50/P95/P99 = 0.741/0.933/1.240 ms（1% low 806 FPS），GPU 场景 0.136/0.138 ms、合计 P95 0.151 ms、流水线 0.189 ms/帧；CPU 分段 P95 = 更新 0.056+排序 0.130+构建 0.183+提交 0.249 ms。② 逐精灵 20k draw 串行 P95 2.74 ms（CPU 提交 1.99 ms，8×）；4 页图集 Y 排序断批 14,990 draw → 串行 P95 2.74 ms、流水线 0.92 ms/帧；按页分桶 8 draw→0.95 ms 但跨页 Y 序失效 → 实体图集必须单页。③ native1280（2× 直绘）20k GPU 场景 0.458/0.507 ms、串行 P50 1.20 ms（rt640 的 3.3× GPU）；rt480×270 模式 B GPU 0.139 ms。简化光照 64/128 点光@640×360 = 0.125/0.263 ms。④ 排序：20k 基数 0.103 ms vs std 0.434 ms；+写键+构建实例 0.31 ms（B6 ≤0.8 达标）；N≤3k 标准排序更快。⑤ 软渲染（单线程 0.20–0.25 Gpix/s）：20k@640×360 19.15 ms（52 FPS）、@1280×720 75 ms（13 FPS）→ 无 GPU 只能 ≤5k。⑥ Bevy 0.20.1 内置 Sprite（1,177 瓦片+20k 精灵，1280×720，Msaa::Off，AutoNoVsync，scale_factor_override=1.0）：最空闲 run 帧 P50 18.69/P95 21.19 ms、1% low 41.9 FPS；5 次中位 32.2 ms（32 并发背景负载双峰 18.7–32.6）；5k 5.93、1k 2.70、0 1.28 ms；主调度 5.1 ms+渲染/呈现 13.7 ms（透明 pass GPU 2.8–3.0 ms，其余约 10 ms 为 extract/queue/prepare 等 CPU）→ 不达 60 FPS，比自研实例化串行口径慢 12–20×。⑦ 像素级自测 7/7 PASS（2× 放大 0/921,600 不一致、瓦片 GPU=CPU 0/230,400 差异、Y 序、受击闪白、480×270 黑边、确定性、光照）；图集 9 MiB、上传 960 KB/帧；20k 全可见=34.5× 虚拟屏（native 31.8 Mpix/帧）。
- 证据：`prototype/render-demo/results/summary_table.md`、`bench_run{1,2,3}.json`、`selftest.txt`、`bevy_20k_run{1..5}.json`、`bevy_scaling_*.json`、`prototype/render-demo/README.md`、`synthesis/blueprint/prototype-results.md` §render-demo。
- 影响范围：蓝图 10（§3.2 批次/单页图集约束、§9.1–§9.2 预算与过绘、§2 像素完美 RT 模式）、13（§7 渲染预算与诊断、§8 基准口径）、02（Bevy 0.20.1 配置要点：Msaa 默认 Sample4 须显式 Off、高 DPI 须 scale_factor_override(1.0)；自研实例批次边界）、PERF_BUDGET（GAP-P17…P24 可由 EV-P17…P24 登记关闭）、证据台账 §8。
- 建议：① RD-05 阈值由实测支持：20k 可见精灵必须自研实例批次（48 B/实例，1 draw）或 LOD 把内置 Sprite 压到约 2k–5k；② RD-23 实测确认：20k 全可见=34.5× 虚拟屏，与「过绘≤2.5× 屏幕像素」冲突（≤2.5× 仅对应可见精灵 ≤约 1,500），10 §9.2 过绘预算改为「相对虚拟分辨率屏幕」或与可见实体上限/LOD 联动；③ 10 §3.2 补「实体图集必须单页（≤1 页）」，否则 Y 排序导致相邻断批（20k→14,990 draw）；④ 默认管线建议 640×360（或 480×270）+ 最近邻整数放大，native 仅作降级；⑤ 20k 场景瓶颈在 CPU 实例构建/提交（非 GPU），CPU 帧预算按 update 0.06+sort 0.13+build 0.18+submit 0.25 ≈ 0.64 ms（P95）+ 同步/呈现开销估算；⑥ 无 GPU 降级仅支持 ≤5k 可见精灵（单线程软渲染 0.20 Gpix/s）；⑦ Bevy 0.20.1 编译 6.2 min/二进制 43.2 MiB 计入工程成本。

## [2026-12-17T19:12] from=render-demo type=correction
- 摘要：本机（共享 `E:\rust\target`、32 并发子任务）release 编译 rustc 1.100.1 出现 `rustc-LLVM ERROR: out of memory`（exit 0xc0000409），最小复现定位为 `soft.rs` 单循环内计算 blit 参数并调用泛型 blit 触发 LLVM 优化 OOM（opt-level=0 正常）；拆两段式 + `#[inline(never)]` 后 opt-level=3 正常。另共享 target 目录并发编译会长时间等待文件锁。
- 证据：`prototype/render-demo/README.md` §5、`src/soft.rs` 注释；独立 target 目录 `E:\rust\target-render-demo` 编译成功（依赖 91 s + 本 crate 4.5 s）。
- 影响范围：所有后续 Rust 原型/构建脚本（prototype/*、wb_* 工程）、主进程构建流程。
- 建议：子进程构建 Rust 时使用独立 `CARGO_TARGET_DIR`（或主进程串行化构建）并设置 `TMP/TEMP=E:\rust\tmp`；遇同类 LLVM OOM 先做最小复现二分（拆分计算与调用/固定参数可绕过），不要误判为内存不足。

## [2026-12-18T00:30] from=qa-volumes-review-round1 type=finding
- 摘要：分册审校 Round 1 完成（`synthesis/qa/volumes-review-round1.md` 约 8,640 汉字；`volumes-review-round1-SUMMARY.md` ≤1200 字）。01–07 均过结构门槛（汉字 16,532–39,455；14 篇 Note 实跑 verify 双 ok；07 与 EXTRA_INDEX 18:58 更新已复核），评级 01 B、02 B、03 B、04 A-、05 B、06 B+、07 A-。共列 VR-01…VR-25。
- 证据：`synthesis/qa/volumes-review-round1.md` §2–§8；`synthesis/volumes/01-…07-*.md`、`EXTRA_INDEX.md`；`synthesis/blueprint/CONTRACTS-R0.md`、`DECISIONS-BASELINE.md`、`PERF_BUDGET.md`、`evidence-ledger.md`、`INBOX.md`。
- 影响范围：主进程（契约合并/存档段号/预算/注册表/SystemId/crate 表裁决）；分册 01–07、04 附录；R1 02/03/04/05/06/07/09/12/13/19/21/23/24/27 章。
- 建议：① 先裁 4 项 P0：R0 C-03/SAVE 0–22 vs DB §4.6 20–28 vs 06 §3.3 混合表（06 自称权威）；阶段预算旧 PB 九行/GAP-P17 待裁 vs R0 C-04（8 阶段 4.00 ms、GAP-P17 已关）；16 B 注册表与 ElemChunk 终稿（R0 vs 02/05）；七册 0 处 `〔R0:…〕` 引用且 R0 未生效、DB 称 R0 不存在（建议合并为唯一 v1.0）。② 其余 P1：crate 表 10+5/14/16（wb_engine/wb_replay/wb_testkit）、wb_api 类型名、SystemId 两套、RNG salt/ctr vs SaltTag、I-01/I-02 回填陈旧（01/05/07）、群系语义（02/04 priority+break vs D-07 后者覆盖）、01 季=120 tick、人口术语、05 L428/03 L884/07 L425 错、powdertoy 锚点 3132–3136 实为 692–702。③ 可打回作者项：VR-13/14/15/17/18/20/21/22/23/24 及局部时间常量；VR-20 需补 01–04 主文 EXTRA_INDEX 登记。

## [2026-12-17T23:58] from=r1-ch06 type=correction
- 摘要：对 23:55 条目⑥的更正：`synthesis/blueprint/CONTENT_WORLD_LORE.md` 已在 R1 并行产出并落盘（2026-12-17 19:05，170 KB）；R1-CH06 已按其 §2.6（建镇门槛 ≥96 人/余粮 1 年/科技 ≥2/≥3 户/间距 ≥24 格）、§5.1（历法 400/100/40/240 不嵌套；月=账期月、日=仅昼夜相位）、§6（命名两步法 `Meaning→NameBase`、`SystemId::NAMING`、三级避重）回填正文 §1.8/§2.4/§2.8/§4.5/§5.6，孕期显示改为"3 季"；`wb_core::sys` 登记项追加 `NAMING`（候选 34）。剩余待 R2：`NameRecord.meaning_id` 与 `taken` 集合入档归属（12/22）、与文化向量/信仰字段逐字段对照（08/21）。
- 证据：`synthesis/blueprint/CONTENT_WORLD_LORE.md` §2.6/§5.1/§6.1–6.3/§9.1；`06-人类个体与家庭.md` §1.8/§2.4/§2.8/§4.5/§5.6/§10/§13 O-06-11；`06-人类个体与家庭.fusion-notes.md` §9 #45/§11。
- 影响范围：06、08、12、21、22、25、27；R1 波次 2 交叉审校。
- 建议：主进程在 R1 合入 06 时以本节为准；12/22 在段表与 `Event`/命名接口回填时覆盖 `meaning_id` 与 `taken`。

## [2026-12-17T23:58] from=r1-doc-10 type=correction
- 摘要：更正上一条（23:55）第 ① 项：`synthesis/blueprint/prototype-results.md` 已于 19:10 更新并新增「render-demo 渲染基准（2026-12-17）」节，已纳入 render-demo 3 次中位与 Bevy 0.20.1 内置 `Sprite` 对照（B4）。**B4 结论：不达标**——20k（+1.2k 瓦片）@1280×720 最乐观 18.7 ms P50 / 21.2 ms P95 / 41.9 FPS 1% low（繁忙 31–33 ms）；5k 为 5.93 ms P50 / 7.78 ms P95；N=0 1.28 ms。自研 wgpu 48 B 实例化 rt640 20k 串行 P50 0.741 / P95 0.933 ms、1% low 806 FPS、GPU 0.151 ms；native 1280×720 1.197/1.551 ms。故 10 章 D-10-07/Q10-02 已改为「内置 `Sprite` 保留 ≤约 2k–5k 可见/低配/远景；20k 走自研 48 B 实例批（单页实体图集）」，§3.3/§3.4 增「实体图集必须单页」约束，§9.4 表改用 3 次中位。**仍未更新**：`PERF_BUDGET.md` §2.2/§5 GAP-P02 与草案 13 §7 仍写 `results/` 为空；EV-P17…EV-P24 未登记；B3（单块脏块重建）、B9（字体/UI）、B10（截图回归完整项）仍缺；render-demo 光照为简化 pass（无阴影/法线）。
- 证据：`synthesis/blueprint/prototype-results.md` §「render-demo 渲染基准（2026-12-17）」（L230–320）；`prototype/render-demo/results/{summary_table.md,bevy_20k_run1..5.json,bevy_scaling_*.json,bench_run1..3.json,selftest.json}`；`synthesis/blueprint/r1-changes/CH-10.md`。
- 影响范围：同 23:55 条目（`PERF_BUDGET.md`、13 §7、14、25、26、02/R4）。
- 建议：主进程按 19:10 版 `prototype-results.md` 登记 EV-P17…EV-P24 并回填 `PERF_BUDGET.md` 与 13 §7；R4 在 `wb_render` 内实现 48 B 实例批（单页实体图集 + 16-bit 基数排序）并复测 B5；补 B3/B9/B10；其余（Gale 漏列、过绘分档同步）同 23:55 条目。

## [2026-12-17T23:59] from=r0-contracts-v02 type=deliverable
- 摘要：已完成 R0 契约 v0.2（`synthesis/blueprint/CONTRACTS-R0.md` 原地更新，2026-12-17）与 `CONTRACTS-R0-SUMMARY.md`（v0.2）、`synthesis/blueprint/r0-v02-changes.md`（修订清单/映射/待 R2 裁决）、`DECISIONS-BASELINE.md` §4 改为 R0 v0.2 索引（+ §3.2.3/7/8 与 BL-C-08/11/23/26 同步注）、`synthesis/CONFLICT_ADJUDICATION.md` 追加 §F。
- 关键裁决：① CONTRACTS-R0 为字段/SystemId/阶段/分频/crate/存档段号/预算唯一权威；② Bevy 0.20.1（`=0.20.1`；触发条件 `=0.18.1`）；③ `wb_script` 保留名不创建（active 13＋reserved 1）；④ `wb_data` 不改名；⑤ I-02 B0 权重表数据机制、无新 crate；⑥ SystemId 补登 10 个（`WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM`＋r1-ch06 的 `RELATION/MOOD/REPRO`，`SYS-008B..0094`，总表 74 行）＋别名映射＋`BATTLE→COMBAT+WAR`＋`freq.ron` 一致性检查＋8 阶段（+Publish 子步）；⑦ 存档段 0–22 统一（`ops` 入段 11；BL-C-26 23–28 作废；R-MM D9–D11 映射见 r0-v02-changes §4）；⑧ GAP-P17：1024² 常规 2.32/峰值 4.00 ms、planning 峰值 0.80=0.30+0.50、PathQueue 1.0 峰值上限/常规 0.20–0.40 摊销、`DEG-01..07`；⑨ 置信度 +410 Q12/周期、信仰结算 owner=21 `FAITH`、`TYPE-23..34` 新类型、时间轮 4096 桶。
- 影响范围：R2 必改 13 章（planning 0.80、时间轮 4096）与 09 章路径口径；其余 R1 open 项列 `r0-v02-changes.md` §6“待 R2 裁决清单”。未改草案章节、CHANGES-R1.md 或其他研究文件。

## [2026-12-18T01:05] from=theme-11-performance-parallel-gpu type=correction

- 摘要：专题 11 已按 **R0 v0.2 终稿（19:11 盘上版；R0-DEC-09/R0-OPEN-09/R0-DEC-11）** 回改并作废此前按 19:07 版写的 planning 1.00=0.30+0.70：1024² 常规 2.32 ms / 峰值 4.00 ms；`C-04/STG-4` Planning 峰值 0.80=4u 0.30+4p 0.50、常规 0.50=0.20+0.30；`PathQueue` 1.0 ms/tick 为峰值上限/硬守卫（常规 0.20–0.40 ms 摊销，>0.40/0.50 节流、>1.0 熔断）；环境峰值 1.10=2a 0.60+2b `grid_physics` 0.50（常规 0.55=0.30+0.25）；感知 0.40/0.70；时间轮 **4096 桶**＋溢出表（`C-02/WHEEL-01`）。专题 11 主文（冲突 5、P4、P7、P8 表 A、C13、场景表、覆盖缺口）与 Agent Note 均已回改；`synthesis/qa/theme-11-fix-log.md` 补记；verify 20 notes ok。
- 证据：`synthesis/blueprint/CONTRACTS-R0.md:621-650,723,846,848,866`；`synthesis/qa/theme-11-fix-log.md`（补记节）；`synthesis/themes/11-performance-parallel-gpu.md`；`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-11-performance-parallel-gpu.md`。
- 影响范围：专题 11；蓝图 09/13 章（须按 `R0-OPEN-09` 回改 planning 0.80、PathQueue 1.0 峰值上限、时间轮 4096 桶）；专题 07 若已写 1.00/0.70 亦须回改。
- 建议：主进程以 19:11 盘上 v0.2 为唯一终稿核对 07/09/11/13；此前 INBOX 中 theme-11 关于 1.00=0.30+0.70 的条目作废，以本条为准。


## 2026-12-17T23:40 from=content-buildings-items-tech type=finding
- 摘要：内容数据设计《建筑/物品/配方/科技/职业》完成：`CONTENT_BUILDINGS_ITEMS_TECH.md`（约 1.7 万汉字）+ `data/items_buildings_tech.sample.ron`（71 条）。交付物品 271（244 主表 + 27 战利品，双轨 Bulk/Entity，16 Good 全覆盖）、建筑 105（含 lore 全部圣地/种族特色）、配方 87（含 6 条生产链图解）、科技 55（E0–E6 共 7 时代，5 固定 + 2 可选，13 文化前后缀变体）、职业 52（JobKind 28 粗桶、JobStep 8 变体、43 技能）、T0 基准价表 24 商品与 T1 弹性/置信度参数。
- 证据：`synthesis/blueprint/CONTENT_BUILDINGS_ITEMS_TECH.md` §1–§9；`synthesis/blueprint/data/items_buildings_tech.sample.ron`；`synthesis/blueprint/CONTENT_BUILDINGS_ITEMS_TECH-SUMMARY.md`；上游 `CONTENT_WORLD_LORE.md` §2/§3/§4.1、`data/creatures.sample.ron`（`drops.rare` 27 个 `*_trophy`）。
- 影响范围：蓝图 07/08/13/20 章内容侧；08 科技学习节拍；20 章物品/战利品交叉引用；13 章内容预算。
- 建议（待裁决/确认）：① 草案 08 §3 `learn_tick` 按 tick 累加（points += Σ craft_skill/tick）会使 20 点科技数刻完成，建议改为 40 tick 经济周期调用或按 tick 但点数 ÷40（否则科技节奏失真）；② D-05 的 16 商品 `GoodMap` 不含 `Potion`，而 `themes/09` P9 的 Good 枚举曾列 `Potion` 且含 `Seed` 而非 `Hide`——本稿以 16 Good 为准（Grain/Flour/Bread/Meat/Fish/Hide/Wood/Plank/Stone/Ore/Ingot/Tool/Weapon/Cloth/Coin/Luxury），另设 8 个 ext 扩展槽（Potion/Seed/Ale/Herb/Leather/Charcoal/Salt/Glass），请主进程统一 09/08 口径；③ `CreatureDef.butcher.tool_req` 的 `"knife"` 需在物品表映射到 `flint_knife`（`ToolKind::Knife`），建议 20 章注明；④ 27 个战利品与 `creatures.sample.ron` 的 `drops.rare` 一一对应，本稿默认 `good: None`（仅实体轨、不进 16 商品 `Luxury` 槽），若需进市场请裁决；⑤ 口粮锚：1 农夫（`grain 8/100t`）≈养 5–6 人，与成人 5–6 营养单位/年一致，建议作为 08/07 平衡断言。


## [2026-12-17T19:20] from=r1-ch16 type=question
- 摘要：第 16 章《里程碑路线图》R1 初融已落盘（24 张卡：M0–M9 闭环 / C1–C6 内容 / A1–A3 美术 / V0–V4 验证；旧 M0–M14 废弃并映射；C-16/22/27 与 GAP-03/14/18/02/13 已处置；已按主进程 19:11 R0 v0.2 终稿与 M-01 同步）。跨章待确认/对齐项 6 条：
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md` §1.4/§1.6/§1.7/§2.2/§10；`16-里程碑路线图.fusion-notes.md` §2/§4/§9；`synthesis/blueprint/r1-changes/CH-16.md` §5–§6；`SHARED_CONTEXT.md` §9 M-01；`CONTRACTS-R0.md` v0.2；`workspace/state/impl_tasks.csv`；`DEMO_VALIDATION_PLAN.md` §0.2。
- 影响范围：14/16/26/13/01/03/04/05/08/10/12/20/21/25 章；主进程状态与后续派发。
- 建议：① **Demo/测试编号归口（O-16-02）**：请 14/26/主进程确认三套编号——16 门禁别名 `V0–V4`、26 章可执行剧本 `V1–V6`、14 章测试 ID `EV-DEMO-01…06` + `OE-01…03`；16 已按 `DEMO_VALIDATION_PLAN.md` §0.2 映射并只挂接不另立。② **I 轴映射（O-16-03）**：实现仓库 `I0–I6`（I0-scaffold `393da1a` + I0-docs done，I1+ queued）↔ `M/C/A/V` 映射表见 16 §1.6，请 R2 对齐或改表驱动；不合并编号（不改 `impl-i*` tag 与 worktree 分支名）。③ **预热/预演换算（O-16-05/06）**：`spin_up_cycles=150`（Gaia Maker 语义）与 `presim_days=730`（Alice `NDEBUG`=730 天、debug=2 步，已按 INBOX 修正）在本作 10 tick/s、400 tick/年、`DAY_TICKS=240` 下对应的 tick/季度数与归属阶段（M1 生成末期 vs M2 气候循环后；M6 生成期 vs 加载期），请 03/04/08/12/13 定；16 的验收要求为参数化入档/同种子可复现/不读墙钟/耗时入冷启动报告。④ **13 章同步**：13 §5 仍写 1024 桶时间轮，R0 v0.2 已冻结 4096 桶（`C-02/WHEEL-01`）请 13 章改；13 §1.4 建议加注「X 系列门槛见 01 §7.1/20 章」（M-01）；16 未复制任何预算数字（仅引 13/R0）。⑤ **V0 示范范围（O-16-08）**：16 规定 V0b 需要 1 个示范神话 `dragon`（05 §6.2 RON）与 V0 示范神力集作为 M9 交付，不计入 C3（18 种）/C5（41 神力）广度，请主进程确认。⑥ **T-MILE 测试族**：16 §9.1 定义 `T-MILE-01…08`（文档/口径自检），请 14/26 在用例索引登记或改名合并。

## [2026-12-18T00:40] from=r1-ch25 type=conflict
- 摘要：25 章 R1 稿落盘（`从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md` 约 2.34 万中文字 + 同名 `.fusion-notes.md`；`r1-changes/CH-25.md`）。跨章待对齐/待裁 7 项：① **M-03 措辞冲突**：「high 仅 `atlas_entities` 4096²」与 10 R1 §9.5/D-10-10「high 不用 4096²、实体 3×2048²（合计 ≤104 MiB）」不一致；25 跟随 10 §9.5 页表（两案均 ≤128 MiB），请主进程/R2 定稿（Q-25-01）。② **节号映射**：10 R1 按种子编号引用 25（§6.5 许可、§6.6 AI、§8 里程碑、§9 M 表、§10.2 R4 任务、§2.2 帧表、§2–§3、§3.4、§5）；25 按任务卡骨架重排为 §1 M 表 / §2 规格+元数据 / §3 调色板 / §4 地形+天气+特效 / §5 动画 / §6 工具链 / §7 许可 / §8 批量管线+AI / §9 工时+预算+M0–M6 / §10 CI 验收；映射表见 25 §1.5/§11，请 10 owner 在 R2 更新（§2.3/§4.1/§10.2 一致）。③ **`AnimEventKind` 缺 `Death`**（10 §6.3 枚举无 `Death`，表用 `(0,"death")`），请 10 增补或统一 `Hurt`+`Corpse`（Q-25-03）。④ **20 章 `art` 字段**：`creatures.sample.ron` 为 `art:(template,tier,size_cells)`，25 定义 `ArtDef{template,palette_series,parts,scale,anims,hit_body}` + `species_art.ron` 六张注册表；请 20 合入时对齐并保持双向校验（Q-25-04）。⑤ **11 章路径**：11 写 `assets/atlas/atlas_ui.png`、`assets/ui/icons.lock.json`，25 统一为 `assets/art/atlas/atlas_ui.*`、`assets/art/atlas/art.lock.json`、`assets/art/licenses/SOURCES.csv`；请 11/R2 统一（Q-25-14）。⑥ 25 §4.2 已补 `Gale`（关闭 10 Q10-08 的 25 侧）；25 §1.3 已给 M-01…M-28 全表（关闭 01 OQ-01-12 的 25 侧）。⑦ 请 26 登记 `ART-T01…T26` + `fx_check` F1–F9 + `artqa` Q1–Q16 + `M25-*` 用例到 V4；`make art-check`/`make art`/`make art-accept` 作为 CI 入口。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md` §1.3/§1.5/§4.2/§11/§14；`25-美术素材规格与像素动画管线.fusion-notes.md` §3/§8/§9；`10-渲染与像素美术.md` §6.3/§6.4/§7.10/§7.11/§9.5/§10.2/§13.2/§14 Q10-08；`11-UI与图标设计规范.md` §5.4–§5.8；`CONTRACTS-R0.md` v0.2 19:11 终稿 C-04/MEM-08、RENDER-04/05；`SHARED_CONTEXT.md` §9 M-03/M-04/M-06；`synthesis/blueprint/data/creatures.sample.ron` 文件头与 `art:` 行。
- 影响范围：10/11/20/25/26/00/27 章与 R0 C-04 预算表、R2 审校 C 组；`assets/art/` 路径约定。
- 建议：① 主进程在 R0 或 SHARED_CONTEXT 裁决 M-03「high 4096²」表述（建议采 10 §9.5 的 3×2048²）；② R2 同步 10 对 25 的节号引用与 11 路径；③ 10 补 `AnimEventKind::Death`；④ 20 以 25 §2.3 `ArtDef` + `species_art.ron` 为准合入；⑤ 26 收口时纳入 ART-T/FX/artqa 用例。


## [2026-12-17T19:45] from=mini-sim-demo type=finding
- 摘要：mini-sim-demo 集成原型完成（纯 std 零依赖，23 单测全过）：16 B 热层 + 64×64 分块/活跃集 + 整数噪声世界生成 + 草/树/水/火 CA + 任务书 8 阶段 + 分频 `due()`/计数预算 + 3 物种/11 规则 + 聚落 Job/库存 + PCG32/SplitMix64/derive_seed + StateHash(FNV-1a)。256×160/320 实体/seed 135/1000 tick 双跑 + 两个独立进程，21 条哈希（481 B）逐字节一致；seed 136 在 tick 0 分叉。
- 证据：`prototype/mini-sim-demo/README.md`；`prototype/mini-sim-demo/results/{run_256x160_1000ticks_seed135,determinism,bench}.json`、`hashseq_seed*.txt`、`external_determinism_check.txt`；`synthesis/blueprint/prototype-results.md` §mini-sim-demo。
- 关键数字：默认回归整步 median 0.240 / P95 0.341 / P99 0.947 ms；终 356（鹿163/狼72/人121），出生 258/死亡 222（全捕食），Burns 峰值 113/焦土 703 格，工单 53 派/50 完，内存估算 1.39 MiB。512 实体基准（3 次试验）：512²/1024² 世界生成 37.6/152.6 ms；整步 median 0.302/0.376 ms、**P95 0.431/0.503 ms（门 2/4 ms PASS）**、P99 4.66/17.30 ms（门 4/8 ms FAIL）；哈希 tick avg 4.72/17.44 ms（16 MiB FNV-1a≈0.96 GB/s）；1024² 内存估算 32.37 MiB（热 16 + A* scratch 12 + occ 4），活跃块 24.5/256=9.6%（512² 28.2/64=44%），计数预算全程 0 耗尽。
- 合同问题：① C-01 `CHUNK=32` vs 任务书/原型 64×64；② 任务书阶段序（Path 在 Move 后、World/CA 第 6）与 C-02 冲突；③ 2b(0.50 ms)+PUB(0.25 ms) 未落位（映射 8 阶段仅 3.25 ms）；④ 每 50 tick 全图 FNV-1a 17.44 ms ≫ STG-8 0.15 ms 且使 GATE-09 P99 必败 → 需裁决 P99 是否含哈希 tick、改增量/分块哈希，并明确 StateHash(FNV) ≠ `world_hash`(blake3)；⑤ 暖层“全零≡未分配”与 world_hash 只哈希已分配块不等价，需归一化/释放；⑥ 计数预算缺 ms 换算与超限轮转（FIRE 取前 N 条会饿死高 key；植被 24 块预算在活跃块 >240 时漏拍）；⑦ 活跃集定义/遥测缺失（512² 44% 打破 ENV-06 ≤10% 假设）；⑧ Job/Reservation/超时回收与匹配接口（出现 3 次 160 tick 超时）；⑨ `resource` 只写不读；⑩ 内置规则表缺 RuleDef 的 All/Any/Not、Effect、逐规则冷却；⑪ 季节/气候仅占位。
- 建议：主进程优先裁决 ④⑤ 两项（直接导致 P99 门禁 FAIL / 哈希口径冲突）及 ②③ 口径；后续压测 2000 具名 + 2b 环境 + 并行整步 P95/P99、路径欠账、1024² 大火与预算轮转、长时种群/库存稳定与空闲机复测。


## [2026-12-18T01:30] from=doc-14-testing type=finding
- 摘要：R1 第 14 章《测试与验证策略》初融落盘（`14-测试与验证策略.md` v0.2，约 19,920 中文字；配套 `14-测试与验证策略.fusion-notes.md`、`r1-changes/CH-14.md`）。已处置 C-15（物种账改引 04 §6.3 `Ledger::check` 13 列恒等式；统一 `wb_core::death::DeathCause` 与 `wb_sim::death::kill` 唯一入口）、C-19（种子表前作基线只引 EV-05 V2 20,000 步；V1 十年数 EV-04 移历史对照并标旧构建；不沿用 20 万抽象乡民作默认档；EV-23/24 订正 9600 万与 SwiftShader）、GAP-15（内容三层门禁+质量门六项+评审清单+数值回归基线表）、GAP-18（`wb_headless scenario` 四类产物+Demo V0–V4+官方三入口+演出诚实性）、GAP-13（测试侧：DA-07/08/11、观察者一致性、积分等价门禁、LOD 非相机）。已扩 L0/L0'/L8/L9、测试 ID 命名空间、D1–D11 确定性矩阵、FT-01…FT-16 故障注入、CI/DoD。按 R0 v0.2 19:11 终稿引用（8 阶段 + `Publish` I/O、`WHEEL-01`=4096、段 0–22、`TYPE-15/16`、GATE-13 保留门禁）；正文不复制预算数字（1024² 常规 2.32/峰值 4.00 ms 等只引 13 §1.3/§8 与〔R0:C-04〕）。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md` §1–§15；`synthesis/blueprint/CONTRACTS-R0.md` v0.2（19:11 后终稿）；`synthesis/blueprint/evidence-ledger.md` v1.1（EV-04/05/09/10/12/13/14/15/18/22/23/24/26/29/30、EV-P16）；`synthesis/blueprint/DEMO_VALIDATION_PLAN.md` §0.2/§1.1/§3.5/§4.1/§4.3/§5.6/§6.3/§8.2；`research-sim-ai-pathfinding-perf.md` §6；`research-prior-lessons.md` §6.4；04 §6/§11；05 §8.4；12 §10；13 §8/§13；01 §8/§11。
- 影响范围：蓝图 12/13/14/16/20/25/26/27 章；专题 20；R0 合同 §5.2 行 14；`evidence-ledger.md` EV-R 候选；`wb_data/seeds.ron` 与 26 章用例总索引。
- 建议（跨章冲突/待裁决，请主进程/owner 处理）：① **Demo 编号**：14/01 主编号 V0–V4 与 26 种子 V1–V6（门 M0–M6）、16 章 M0–M9+C/A/V 并存，请 16/26 收口冻结并令两章映射一致（O-14-01）；② **内容档口径**：01 §7.1（二批 120 物种 / 规则 20,000–50,000）vs 13 §1.4（C1=150 / C2 规则 10,000+），请 13/16/20 统一（O-14-02）；③ **输出名**：01 §8.1/14 用 `events.jsonl`，26 种子 §2.0 用 `events.log`，请 26 统一（O-14-03）；④ **检查点间隔**：12 §10.2 建议 400 tick `StateHash` vs 26 种子 §4.3 建议 200 tick，另有 `HASH` 系统 50 tick；请 12 owner 裁决并分两级写死（O-14-11）；⑤ `FirstDivergence` 是否增 `phase/field` 以对齐 12 `Diverge`（O-14-04）；⑥ 1000 年 400,000 tick 可行性/是否定义宏观倍速替代口径（O-14-05）；⑦ 压力档 200,000 抽象人口去留与 31337 用途由 M13 重定（O-14-06）；⑧ `render-demo`/`script-bench` 结果尚未登记 EV-P（EV-P17…P28 预留），本章 §7/§11 阈值待分配后启用（O-14-09）；⑨ 13 §5.3 旧 1024 桶/旧阶段表述待按 R0 v0.2 同步（O-14-15）；⑩ 台账 owner 请为本章 EV-R 候选 C-14-01…C-14-10 分配正式号（见 fusion-notes §5；含 CI 时间预算 `[设计估算]`、偏离阈值 ±30%/±20%/±25% `[设计初值]`、审计间隔 400/1000、截图容差继承值）；⑪ 内容评审清单人工项是否阻断合并（O-14-13）；⑫ `wb_headless scenario` 与 `wb_app` 截图 `--out` 目录/文件名模板（O-14-14）。

## [2026-12-18T01:45] from=r1-ch20 type=conflict
- 摘要：20 章（内容数据大全-生物图鉴与交互规则）R1 稿完成（主文件 20,356 中文字 + fusion-notes 10,674；审计 `--doc 20` 0 error/4 warn）。需跨章对齐 6 项：① **首批 40 vs 189/201**：04 §9 首批 40 含 12 条 189 总表未收（`fish/salmon/turtle/shrimp/crab/eel/heron/urchin/clam/moray/salamander/swallow`）与 3 别名（`dragon→red_dragon`、`croc→crocodile`、`gull→seagull`）；本章裁决 189 不动、12 条追加入 201 正式清单（`batch1_legacy`）、3 别名走 `migration.ron`，请 04/内容资产 owner 在 R2 对齐（含 `moray`/`salamander` 与 189 合并方案的冲突：本章保留为首批正式物种）。② **05 §6.4 18 神话 ↔ 20 id**：`dragon→red_dragon`、`nine_tailed_fox→kitsune` 为别名；`troll_lord`/`treant_lord` 无独立物种，暂映射 `giantborn`/`treant` 精英变体（请 05 确认或增补候选）。③ **[BEST] §4.3 勘误**：正文写“96 条中 36 条为模板/派生”，但 §4.2 清单与 `data/rules.sample.ron` 实测均为 9 Derived + 87 Handwritten；本章按 9+87 口径写作并请内容资产 owner R2 修正。④ **预算冲突**：R-CR/20 的规则求值 `0.35–0.7 ms/tick` 为 `[设计估算]`，超过 R0 v0.2 `C-04/STG-4U` 1024² 峰值 0.30 ms（常规 0.20）且估算 ≈44k 次/tick > `DEG-05` 20k/tick 阈值；13 章 v0.2 仍按 v0.1 写 planning 1.00=0.30+0.70（R0 要求 R2 回改 0.80=0.30+0.50、PathQueue 1.0 峰值上限）。请 13/16 裁决规则求值子预算归属与阈值，20 章不改 13 数字。⑤ **规则随机域**：R-CR 的 `SystemId::Rule` 在 C-02 无此号；20 采用 `SystemId::PLANNING` + `SALT_RULE(rule_id)`（与 05 §4.2 一致），请 12/05 确认是否需 R0 变更分配独立 SystemId。⑥ **字段范围/写法**：`perception.night_sight` 原型范围 0..=1 但 `creatures.sample.ron` 红龙写 1.2（[BEST] 另有 1.5）→ 建议统一 `[0,2]`；`diet` 的 `Plant(veg|browse|nectar|fungi|aquatic)`（20/样例）与 04 §9 的 `Plant(lichen/Seaweed/Algae/Detritus)`、`Berries/Roots` 需归一化映射；`prey_of` 建议由 `diet` 自动反推。另通知：20 章文件名含 `/`，Windows 上已用“目录 `20-内容数据大全-生物图鉴与交互规则(数百种生物` + 文件 `几万条规则).md`”落在 `blueprint.json` 的字面路径（`existsSync/statSync().isFile()` 为 true），但全量审计 `unauthorized_files` 会列出该目录名，请主进程白名单或统一改名。
- 证据：`从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md` §6.5/§10.4/§14.2/§15；`20-内容数据大全-生物图鉴与交互规则.fusion-notes.md` §1/§3.2–3.4/§5/§6；`04-气候与生态.md` §9；`05-生物与神话生物AI.md` §6.4；`CONTENT_BESTIARY_EXPANDED.md` §4.2/§4.3/§2.13；`data/rules.sample.ron`（Derived 9/Handwritten 87）；`CONTRACTS-R0.md` v0.2 §4.2/§4.3（STG-4U 0.20/0.30、DEG-05 20k/tick、STG-SUM 2.32/4.00）；`prototype/content-schema/README.md` §6/§7.3；`prototype-results.md`「content-schema 内容校验原型」。
- 影响范围：04 §9（首批 id）、05 §6.4（神话 id）、13 §1.4/§2.2（预算与 planning 口径）、16 C1（批次门槛）、12/05（规则随机域）、14/26（CN-* 与内容门）、25（T0 40 预算下 45 条新增物种归属）、SCOPE：`audit_blueprint.mjs` 未授权目录白名单、`CONTENT_BESTIARY_EXPANDED.md` §4.3、`data/creatures.sample.ron`（night_sight）。
- 建议：主进程在 R2 前：① 由 04/20 对齐首批 12 条 + 3 别名（保留 `migration.ron`）；② 05 确认 18 神话映射与 `troll_lord`/`treant_lord` 是否新建物种；③ 内容资产 owner 勘误 [BEST] §4.3 为 9+87（或补齐 27 条 Derived）；④ 13 章回改 planning 0.80=0.30+0.50 并把规则求值子预算与 `rules_evaluated_per_tick` 上限写入 R0/13 表（0.35–0.7 `[设计估算]` 与 0.30 ms 峰值的取舍）；⑤ 12/05 确认规则随机用 `PLANNING` 流；⑥ 统一 `night_sight` 范围与 `Plant(...)` 子类；⑦ `audit_blueprint.mjs` 认领 20 章目录路径或统一改名。
