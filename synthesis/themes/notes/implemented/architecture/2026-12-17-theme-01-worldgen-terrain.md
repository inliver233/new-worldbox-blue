# Agent Note: 专题 01 推荐技术路线：世界生成：地形、板块构造、水文与气候

Status: implemented

## Problem

《新世界盒》需要一个从 `seed` 确定性生成 1024² 地形、气候、水文与群系的生成期管线，并满足四条硬约束：① 生成结果可复现、可分享种子；② 玩家用神力改地形后，河湖/湿度能局部重算而不是全图重跑；③ 每格稳态内存受 00 总纲的 16 B/格预算约束（基线审查 C-01 已被 02/03/04/08 叠加击穿到 25 B/格）；④ 运行期只做固定步长模拟，不能把逐刻 PDE 放进主循环。调研的 16 个相关项目给出三条互斥路线：以 04-songs-of-foss、02-gaia-maker、26-worldengine、05-stella-dei 为代表的「科学模型」（板块/EBM/侵蚀/ Holdridge），以 25-fantasy-map-generator、03-worlds、13-widelands 为代表的「程序化噪声 + 步表」，以及 02/05 的「运行期连续场」。同时 C-02（确定性 vs 浮点）与 C-03（03 与 04 的水文/风场双语义）尚未裁决。

## Decision

采用**生成期一次性求解的分层管线 + 轻物理气候 + 数据表群系 + 有界局部重算**，具体如下（锚点均为回读核验过的源码）：

- **管线与随机**：固定阶段顺序（布局/宏观掩码 → 高程细节 → 侵蚀（可关）→ Priority-Flood 填洼 → 高程降序单趟 MFD → 河湖/河网 → 温度 → 降水/湿度/风 → 群系 → 土壤/资源/植被 → 写 SoA/哈希），每阶段冻结独立子种子，局部随机用 `hash(stage_seed, x, y, purpose)`。依据：`26-worldengine:worldengine/generation.py:218-233`（100 个冻结子种子与“0.19.0 后不要改”注释）、`04-songs-of-foss:sote/libsote/world-generator.lua:171-227`、`25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`、`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-968`。禁止全局替换 RNG（25 的 `Math.random = Alea(seed)` 与 04 运行期 `love.math.random` 是反例）。
- **气候**：1024² 世界用 256² 粗格求解，再做双线性上采样并叠加高程递减（4.3 或 6.5 ℃/km 写入配置）。粗格公式采用 04 的参数化轻物理：纬向分段基温、ITCZ/Hadley/地中海项、大陆度双向扫描 `sigmoid(6·lat/90)^6` 融合（`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116`）、内陆/距海干燥、雨影平方、湿度与风速标量（`04-songs-of-foss:sote/game/climate/climate-simulation.lua:82-115,117-128,244-275`）；风带水汽扫描直接采用 25 的公式（水面 +5、陆地损耗、地形雨 `diff·(h/70)²`、翻山倾倒阈值 85，`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52`）。不做完整 Navier-Stokes/地幔求解；EBM（02 的 `src/planet/heat_transfer.rs:57-72` 查表辐射平衡）只作为“气候变化/行星改造”二阶段的可选重算作业。
- **水文**：把 `flow_dir`（低 5 位 `min(31, ilog2(flux))` 为河流等级，**level=0 即无下游、方向位清零**；level>0 时高 3 位为方向码 0–7，禁止 `8<<5` 溢出写法）作为唯一真源；填洼用 Priority-Flood，汇流按高程严格降序单趟 MFD（高差权重），大流量（≥6000，04 阈值）不蒸发（`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-294`）；河湖阈值表写进 00 常量表（参考 04 的 2000/6000、25 的 30/100、26 的 0.02）。编辑只走 `WorldMap::edit`，写 `EditLog`，静默 0.7s 去抖后按脏区 bbox 外扩 24 格（可配 12–64、单次 ≤2 ms 分帧）做 `rehydro`，边界保留已知海/出口作为汇（草稿 `03-世界生成与地形.md:537-552`；01 的 `src/simulation/world/water-recomputation.ts:11,112-116` 是去抖参考，但不要照抄其全图重算）。
- **群系**：数据表驱动，推荐“温度×湿度二维矩阵 + 有序谓词覆盖 + 显式 priority + 显式 fallback + 可达性测试”。矩阵参考 25 的 5×26 与 26 的 Holdridge 7×8（`26-worldengine:worldengine/simulations/biome.py:24-36`、`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,278-280`）；并修正 04 的隐式“后匹配覆盖前者”语义（`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` 循环无 `break`）。
- **每格预算与确定性裁决（已按 `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1 `C-01` 与 `CONFLICT_ADJUDICATION.md` A-01 / D-01 冻结）**：`Chunk` 仅保留 16 B TerrainBase（R0 v0.3.1 `C-01` 12 字段零填充：`biome@0, resource@1, elev@2-3, water@4, moist@5, temp@6, veg@7, tree@8, flags@9, flow_dir@10, state@11, owner@12-15`，无隐式 padding，`size_of::<TerrainBase>() == 16`、`align_of == 4`）；`resource` 高 4 位矿种/低 4 位丰度（精确储量走侧表 `resources`）；`state u8` 为火/冰唯一权威（位 0–1 火、位 2–3 冰、位 4–7 `stage`），`flags` 移除火/冰位并改写为 `FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7`（bit7=`SPARE7` 预留），`rsv → state`。`recover/grazed`（及可选第三字节 `aux`）放 2–3 B/格、按 64×64 块懒分配的 EcoDynamic；`shadow`、`river_flow`、`Field.dist`、`settlement_owner` 为派生/稀疏，不进热层。确定性按 D-02 统一为 L1/L2/L3：**L1（首版硬门禁）**=同构建×同平台×同种子×同命令 → 逐字节一致，生成期用「每阶段冻结子种子 + 哈希值噪声（只用 +−×÷/floor）+ 固定 sin/cos/exp/pow LUT + 量化写回」实现（`草案:03-世界生成与地形.md:110-124`），运行期 `f32` 仅出现在白名单公式、`world_hash` 先量化浮点；**L2（目标）**=跨平台/跨构建一致（生成期哈希噪声+LUT+量化即此方向，运行期靠自研查表/固定 libm）；**L3（可选）**=全定点，仅联机锁步或哈希对比失败时对热点启用。`WorldGenSpec{seed, gen_version, params_hash, stage_subseeds, quantile_thresholds, wind_dir}` 必须入档并带内容指纹。
- **网格与规模**：v1 用方形瓦片网格（4/8 邻域可配，界面保留拓扑无关邻居抽象），1024² 默认、512² 低配、2048² 后续流式；区块 64×64；球面/icosphere/Voronoi 不进入 v1。

## Alternatives considered

- **全物理科学模型（04 板块 + 02 EBM + 05 热/水汽 + 26 Holdridge + 16 SPL 侵蚀）** — 最强论据：输出在气候-生态-文明间最自洽，雨影、垂直带、雪球/温室反馈可直接成为玩法（`02-gaia-maker/src/planet/new.rs:100-114` 预热 150 周期；`16-veloren:world/src/sim/erosion.rs:744-750` 的 100 步侵蚀）。否定原因：证据显示“物理”宣称普遍超过实现——26 的 README 宣称雨影但 `precipitation.py:31-109` 不读 elevation/风向；05 的温室项量纲错 10⁹（`src/simulation/planet.zig:819-822`）且分块并行写共享 `newTemperature[邻居]`；02 无风带/季节/洋流且 `Sim.rng` 不存档；04 的板块/原始气候在无源码 `libSOTE.dll`（`sote/libsote/libsote.lua:16-67` 仅 50 个参数可见）。其生成期成本与调参难度对默认沙盒不划算，故只保留其“轻物理子集”，把完整 EBM/水汽列为二阶段。
- **纯程序化噪声 + 模板/Voronoi 步表（25、03、13、13 式中点位移）** — 最强论据：实现快、可控、无外部库、不会出现物理量纲 bug；25 的 46 步 `{id, run}` 可单步重跑、13 的直方图均衡让水位/陆地比例成为稳定旋钮、03 的 15 大陆椭圆+9 层 Perlin 几十行就出类地行星。否定原因：缺雨影/干湿带会让文明选址、农业、河流玩法失去地理依据；25 无 Worker、全局替换 `Math.random`；Voronoi 在 CPU 上对瓦片游戏过重（37 亦提醒“加物理/加多边形不等于更好”）。故只取其宏观形状与步表纪律，必须叠加轻气候与 MFD 水文。
- **运行期连续场（02/05 路线，逐周期解 EBM/水汽）** — 最强论据：玩家改海平面/CO₂/火山后世界持续响应，是“行星改造”玩法的核心（`02-gaia-maker/src/planet/mod.rs:135-151` 每周期 11 阶段）。否定原因：与固定步长主循环、存档体积、确定性（并行写共享数组）冲突；本作默认玩法是上帝沙盒而非气候工程。保留为显式“气候重算作业”：只在大尺度神力触发时对粗格跑一次并重新上采样，不逐刻跑 PDE。
- **单层 20–25 B/格把所有字段塞进 Chunk（04/08 叠加方案）** — 最强论据：字段集中、访问直观、不改现有 `Chunk` 结构即可满足 04 的 `state/recover/grazed/shadow` 与 08 的 `dist/settlement_owner`。否定原因：基线 C-01 已实锤四份文档各算“16 B 正好触顶”却叠加到 25 B/格；2048² 稳态 100 MiB 且临时数组翻倍，且多数字段稀疏/可派生。故采用 16 B TerrainBase + 懒分配动态层 + 派生不入档。

## Consequences

- **收益**：生成管线阶段可单测/可单步重跑/可热图计时；粗格气候把 1024² 的气候计算降到约 1/15；MFD+填洼让河网、湖泊与 `flow_dir` 一次性得到，编辑后可局部 `rehydro`；16 B TerrainBase（含 `state` 火/冰唯一权威）守住内存与哈希预算；L1 硬门禁保证同构建同平台同种子同命令逐字节一致，生成期按 L2 方向设计（可分享种子），运行期保留 f32 的灵活度；`flow_dir=0` 即无下游修掉草稿 03 的溢出位打包缺陷。
- **代价与已知上限**：轻气候不含洋流/季节内迁移（后续加 12 采样/年）；单趟 MFD 不是物理管流，阈值需按地图尺度标定；`rehydro` 的边界不变量实现难度高（堵河成湖测试是必做项）；LUT 与量化会牺牲少量数值精度；生成仍可能因 1M 格侵蚀/湖泊迭代而达到秒级，必须分阶段预算；不使用 GPU 时 2048² 生成时间待实测。
- **触发重访的信号**：① 玩家神力需要“改气候/改海平面并让世界持续演化”成为主线玩法 → 启用二阶段 EBM 粗格重算或运行期连续场；② 目标地图到 2048²+ 且单次生成 >10s → 引入 chunk 流式/GPU 噪声预览（须 CPU 对拍）；③ 需要跨平台锁步多人 → 把 L1 白名单公式升级为 L3 全定点/Q12 或补齐 L2 查表/自研数学；④ 群系规则超过 ~60 条或需要多因子软混合 → 从矩阵+谓词切到 03 式 `presence` 归一；⑤ 发现 `rehydro` 边界误差导致湖泊/河流不守恒 → 退化为“预算内全图重算 + 去抖”或改用 04 式动态湖泊状态机。
