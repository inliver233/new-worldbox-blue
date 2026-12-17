# Agent Note: 第 02 册决策：16 B 热层注册表、生成期管线、轻物理气候与有界 rehydro

Status: implemented

## Problem

《新世界盒》的底层世界同时被四份草案与多个专题指认，存在三处会导致返工的硬矛盾：① 每格字段预算——草案 02/03/04/08 各自追加字段，实际从 13 B 叠加到 20–25 B/格，却都写“合计 16 B 正好触顶”，2048² 下内存与 `world_hash` 失控；② 确定性口径——文档声称“裁决用整数/定点”，但火蔓延 `powf(1.5)`、转向 `cos/sin`、承载力 `f32` 乘积与 `f32` 随机门直接进入裁决；③ 水文/气候双语义——草稿 03 的 `flow_dir`+`rehydro`+固定风向 与 草稿 04 的“切河后每 400 tick 水位 −1”、流量等级 0–4、`hash(seed,"wind")` 四选一互相冲突，且 `flow_dir` 用“8=无下游”会在高 3 位打包中溢出（`8<<5=256` 变 0=东向）。此外世界生成路线（完整板块/EBM 科学模型 vs 纯程序化噪声/Voronoi 步表）存在根本分歧，若干“科学模型”项目的物理宣称经回码核验与实现不符。需要一组可施工、可测试、与主进程 A-01/A-03/D-01/D-02/D-07/D-08 裁决一致的底层约定。

## Decision

本决策由分册 `synthesis/volumes/02-world-grid-physics-climate.md` 承载并作为 R1 修订 03/04/13 章的依据，事实如下（锚点均为专题回读核验的源码）：

### 1) 每格字段分层注册表（A-01/D-01 落地，16 B 热层）

- 热层 `TerrainBase` 固定 16 B/格、12 字段：`owner u32, elev i16, biome u8, water u8, moist u8, temp i8, veg u8, tree u8, state u8, flags u8, flow_dir u8, resource u8`。行视图 `#[repr(C)] CellFields` 按 `owner → elev → 10×u8` 重排以保证零填充，`size_of::<CellFields>() == 16` 与 Hot 字节和 = 16 进 CI。A-01/D-01 的文字枚举漏了 `resource`（合计 15 B），本决策按草稿 03 的完整 12 字段记账并已在 `INBOX.md` 报告口径勘误。
- `state` 是火/冰唯一权威：位 1:0 火（0 无/1 燃烧/2 焦土/3 保留）、位 3:2 冰（0 无/1 薄/2 厚/3 保留）；`flags` 移除 ICE/FIRE 位，改为 `FRESH/BRACKISH/SNOW/BRIDGE/spare/ROAD/LAKE_OUTLET/spare`。`state[7:4]` 的演替阶段用途列为开放项 1，未获主进程批准前恒 0。
- `flow_dir`：高 3 位方向 0–7、低 5 位 `min(31, ilog2(flux))`；**`level=0` 即无下游、方向位清零**，禁止“8=无下游”。`RiverClass`（None/Creek/Trunk/Great/Mega，阈值 `T/3T/9T/27T`，`T = clamp(land/300, 64, 4096)`）为派生函数，删除 `river_flow` 稀疏表。
- 暖层：`EcoDynamic`（64×64 超块懒分配，`recover u8` 季度、`grazed u8`，2 B/格）、`ElemChunk`（32×32 区块，4 B/格 + `present/moved` 位图，归 19 章）、`Territory`（聚落占用块，`settlement_owner u32`，`dist` 派生）。冷层/派生：`ClimateGrid`（`C=clamp(size/4,128,256)`）、`shadow i8`、`HeatSources/Burns` 稀疏表；均不入热层。
- 内存与哈希：1024² 热层 16 MiB、2048² 64 MiB；`world_hash` 覆盖热层 12 列 + 暖层已分配块 + 实体表定点字段 + `WorldHeader/WorldGenSpec`，不含派生缓存与容器顺序。

### 2) 确定性分级（D-02 落地，L1/L2/L3）

- **L1（首版硬门禁）**：运行期同构建×同平台×同种子×同命令逐字节一致；裁决只用整数/Q12/Q16 定点/千分比 `chance`/查表；`f32` 只进白名单非裁决字段；并行只做“只读输入→分区私有→有序提交”；预算用固定工作量（块/格/节点数），墙钟只作遥测。
- **L2（目标）**：生成期同种子+同 `WorldGenSpec`+同 `gen_version` 跨平台/跨构建一致；值噪声只用 `+ − × ÷ floor sqrt`，`sin/cos/exp/pow` 走固定 1024 项 Q16 LUT，中间 `f64`，写回前量化；`content_hash` 只哈希量化后的整数列 + `gen_version`。
- **L3（可选）**：仅联机锁步/哈希对比失败时把白名单热点改全定点/Q12 表。
- 浮点替换表：火蔓延 `SPREAD_LUT[256]` + 千分比；转向 `DIR8` 表；承载力 Q10 整数 + `range_fit`；季节水深千分比；元素层温度 `temp_idx` 查表。CI 禁用 `rand()/thread_rng()/Math.random()/time()` 进入模拟，禁用 `HashMap` 迭代参与写入/哈希。

### 3) 世界生成：固定步表 + 冻结子种子 + 轻物理 + 数据表

- 17 步参考管线（validate/StageSeeds → 宏观掩码 → 细节 → 热侵蚀 → 可选水力侵蚀 → Priority-Flood → 流量累积 → 河床/河网/湖泊 → 海岸 → 温度 → 湿度 → 生境 → 过渡混合 → 资源 → 淡咸 → 写热层/统计/`content_hash` → 可选站点/道路）；每步独立子种子槽（`StageSeed` 0–15，16–31 预留，冻结映射），可单步重跑、带耗时与热图；`gen_version`、`data_hash`、`content_hash`、四指纹入档。
- 气候采用**轻物理 + 数据表**（D-08）：统一 `temperature()`（north −12/south 34、`lapse_c_per_m=0.35` 单源并注明“压缩高程等效”、`sea_blend` 8 格/0.5、噪声 2.0℃、季节用 `temp_at()` 查询不写回 `temp`）；唯一 `sweep_line` 雨影（`base_vapor 200, refill 40, rain_k 12, lee_dry 18, recover 3`，收敛 8 格，生成期 3 行平滑、编辑期按 `dirty_lines` 差值）；`moist = moist_base + 60·coast + 50·river − shadow_s`，删除 `biome.base_moist` 双重计湿；`wind.dir` 默认 West 入 `WorldHeader`，块 ±30° 摆动只影响火/气味。`ClimateGrid`（128²/256²）双线性上采样 + 每季 NPP；粗格高程必须累加除以陆地格数（修正 `04-songs-of-foss` 的“最后 tile 高程 ÷ 格数”缺陷）。
- 水文：优先队列填洼 + 高程严格降序逆拓扑流量累积（MFD 权重分流量、`flow_dir` 存最陡下游）+ 阈值成河/河口反推/湖塘瀑布；`04` 的 `flux<6000 不蒸发` 被吸收为运行期不做逐 tick 蒸发、只随季节 `flow_permille`。不采用 `26-worldengine` 的递归雨滴（最坏 O((WH)²)）。
- 群系：数据表 26 条规则（16 陆地 + 10 水体/冰），显式 `priority` 降序 + 命中即 `break` + 唯一 `fallback` + 可达性/覆盖率校验。按 D-07 记录事实：`04-songs-of-foss` 的 `recalculate-biomes.lua:18-109` 无 break、为“后匹配覆盖前者”，`rocky-wasteland` 必须首位；草稿 04 的“第一匹配”写法与主报告旧表述一并更正。
- 编辑：所有修改走 `WorldMap::edit` + 逆补丁 + `EditLog`；四级重算 T0 单格即时 / T1 有界 `rehydro`（自适应 bbox 24→48→96→128 + 溢出升级到全图；按固定 `hydro_cells_per_tick = 4096` 分帧，`HydroJob` 可续跑；重算中 `snapshot()` 拒绝）/ T2 粗格气候重算 / T3 全量管线 + 里程碑快照；删除“切河后每 400 tick 水位 −1”。

## Alternatives considered

- **把 20–25 B/格直接塞进单个 `Chunk`** — 最强论据：字段集中、访问直观、不改现有结构即可满足 04/08 的 `state/recover/grazed/shadow/dist/settlement_owner`。被否：稳态 2048² 达 100 MiB 且生成期临时数组翻倍；这些字段多为稀疏或可派生（`shadow`、`river_flow`、`dist`），16 B 热层 + 暖层懒分配 + 派生缓存把典型稳态压在 18–22 MiB（1024²），并让 `world_hash` 范围可枚举。
- **全链路定点化（L3 提前为首版默认）** — 最强论据：任意平台/编译器/线程数逐字节一致，联机与云存档最省心。被否为默认：噪声、三角、指数全需查表，调参与美术/物理迭代成本高；首版只需 L1 硬门禁，生成期用哈希噪声 + LUT 达 L2 目标即可覆盖种子分享；L3 保留给锁步热点（`ext-research-sim-foundations.md` §6.4）。
- **全物理科学模型（04 板块 + 02 EBM + 05 热/水汽 + 26 Holdridge + 16 SPL）** — 最强论据：气候—生态—文明自洽，雨影/垂直带/雪球—温室反馈可直接成为玩法。被否为默认：`26-worldengine` 的 README 宣称雨影而 `precipitation.py:31-109` 不读海拔/风向；`05-stella-dei` 温室项量纲错 10⁹（`planet.zig:819-822`）且并行写共享数组；`02-gaia-maker` 无风带/季节/洋流且 `Sim.rng` 不入档；`04` 的板块在无源码 `libSOTE.dll`。只保留其轻物理子集，完整 EBM/水汽/碳循环列为二阶段可选重算作业并强制量纲/守恒测试。
- **纯程序化噪声 + 模板/Voronoi 步表（25/03/13 路线）** — 最强论据：快、可控、无物理 bug；13 的直方图均衡让海陆比例成为可靠旋钮。被否为唯一路线：没有雨影/干湿带，文明选址、农业与河流失去地理依据；Voronoi 对瓦片游戏 CPU 过重（专题 18 冲突 2）。故保留其步表纪律、模板思想与直方图均衡，叠加轻物理气候与 MFD 水文。
- **编辑后静默去抖 + 全图重算水文（`01-ashfolk` 式）** — 最强论据：实现简单、天然一致、无边界不变量风险。被否：768²+ 全图重算在实装中静态推断有数十至百毫秒卡顿；自研改用有界 bbox + 溢出升级 + 固定工作量分帧，仅极端情况（大湖/改海）才整图重算。

## Consequences

- **收益**：热层 16 B/格与 1024²=16 MiB、2048²=64 MiB 重新守住，`size_of` 与位占用断言把“新增字段”从口头约定变成 CI 失败；`flow_dir` 位打包与 `RiverClass` 让水文只有一套语义、可局部重算、可测试（无环/连通/堵河成湖/修桥湖消/溢出升级等价）；生成期管线可单步重跑、可金值回归（`content_hash`）、子种子冻结后新增步骤不扰动旧世界；轻物理气候去掉三套重复语义（递减率、海洋保温、湿度双重计湿），并把“科学宣称”显式降级为轻物理近似；确定性 L1/L2/L3 与固定工作量预算让回放/并行有可验收边界。
- **代价与已知上限**：`rehydro` 的边界不变量（把边界有水的格与已指向区域外的河格作为已知汇）实现难度高，必须靠 T-WG-11/12/13 验收；单趟 MFD 不是物理管流，阈值需按地图尺度标定；LUT 与量化损失少量数值精度；轻气候不含洋流/季节内迁移；`state[7:4]` 演替阶段与 `resource` 口径需主进程确认；性能数字引用 `PERF_BUDGET.md` v1.0 的 EV-P01…P04（`【原型实测·开发机】`，约 50% 背景负载，需空闲机复测，GAP-P01），生产级网格物理/气候管线实测缺口见 GAP-P15。
- **重访触发信号**：① 玩家神力需要“改气候/海平面后世界持续演化”成为主线 → 启用二阶段 EBM 粗格重算或运行期连续场；② 目标地图到 2048²+ 且单次生成 >10 s → chunk 流式/GPU 噪声预览（须 CPU 对拍）；③ 需要跨平台锁步多人 → 把白名单热点升级为 L3 定点；④ 群系规则超 ~60 条或需要多因子软混合 → 从“priority+谓词”切到 `presence` 归一（仅派生权重）；⑤ `rehydro` 边界误差导致河湖不守恒 → 退化为“固定工作量全图重算 + 去抖”或引入动态湖泊状态机；⑥ 实测（PERF_BUDGET §5 GAP-P15 或 `wb_headless bench`）显示 `environment` 0.30 ms 与 2b 元素预算冲突 → 按第 02 册 §11 开放项 3 重裁。

## Verification

- 结构断言：`cargo test -p wb_world` 覆盖 T-WG-01（`size_of::<CellFields>() == 16`、Hot 字节和）、T-WG-06（`RiverClass` 边界）、T-WG-07（26 条规则可达）；数据 lint 校验 `priority` 唯一、`fallback` 存在、`degrade_to` 无环。
- 生成复现：同种子/SEED 矩阵下 `--threads 1` 与 `--threads 8` 的 `content_hash` 一致（T-WG-02）；`gen_golden.json` 金值（T-WG-03）；L2 目标由 Windows/Linux 双平台 CI 复核。
- 水文/编辑：T-WG-04（河网无环）、T-WG-05（无孤立积水）、T-WG-09/10（雨影形成与编辑局部性）、T-WG-11/12/13（堵河成湖、修桥湖消、溢出升级与全图重算逐格一致）；`snapshot()` 在 `HydroJob` 未完成时返回 `RecomputePending`。
- 确定性：`wb_headless` 双实例 2000 tick 逐拍 `world_hash`；D9 相机/活跃块不变性测试（同 tick 哈希与相机无关）。
- 关联决策：元素层与尺度换算见同目录 [2026-12-17-vol-02-element-grid-physics.md](2026-12-17-vol-02-element-grid-physics.md)；完整推导、参数表与旧草案 20 条修改清单见 `synthesis/volumes/02-world-grid-physics-climate.md`。
