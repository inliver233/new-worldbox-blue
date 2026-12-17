# Agent Note: 两级 Voronoi 网格（grid→pack）与声明式生成管线

Status: implemented

## Problem

程序化世界生成要在可承受的浏览器内存里同时满足三件互相拉扯的事：物理场（高程、温度、降水）需要在规则、可比较的格点上扫掠；社会场（文化、国家、省份、道路）需要不规则、有面积感的单元；渲染与编辑则需要稳定可寻址的单元编号，且重生成不能丢用户锁定的内容。如果用一套等距格点走到底，领土边界会呈锯齿、河流宽度与流域感失真；如果一开始就用不规则 Voronoi，纬度带、风带、经纬方向扫掠都会失去按行索引的便利，且网格点数随地形密集度漂移，导致同一 seed 在不同地形下结果不可复现。FMG 的解法是把「采样点阵」与「最终多边形」拆成前后两级，并用一条 46 步的声明式管线把两级与全部物理、社会步骤串起来。

## Decision

**第一级 `grid` 只负责几何与物理量。** `Grid.generate` 用 `Alea(seed)` 替换全局 `Math.random`，把 5 种采样（`square/hexPointy/hexFlat/diamond/triangle`）的晶格经抖动放到 `width×height` 平面上，再由 `calculateVoronoi` 生成 `cells` 与 `vertices`（`src/model/graph/grid-generator.ts:31-48`；`src/model/graph/lattice.ts:5-8, 55-124`；`src/model/graph/voronoi.ts:166-178`）。`grid.cells` 直接用 typed array 存 `h/t/f/conf` 与 `temp/prec`，按行优先入索引，于是温度可以按「纬度—海拔」逐行计算（`src/model/physical/temperature-generator.ts:12-61`），降水可以沿每行一个风源扫掠（`src/model/physical/precipitation-generator.ts:33-120`）。

**第二级 `pack` 负责可居住世界的多边形。** `Pack.generate` 丢弃深海格，对湖只保留每 4 格中的 1 格，在近海相邻格之间按 `splitDistance` 插中点，再对筛选后的点重新跑一次 `calculateVoronoi`，并写入 `cells.g`（来源 grid cell）与截断为 `Uint16` 的 `area`（`src/model/graph/pack-generator.ts:17-65`）。此后所有社会与经济数组（`s/pop/biome/culture/state/province/religion/burg/good/market/haven/harbor/development/prosperity/routes`）都生活在 `pack.cells` 上（`src/types/packed-graph.ts:21-82`）。

**生成是声明式管线而非主循环。** `GenerationPipeline` 把全部步骤声明为 `{id, run(ctx)}` 数组（`src/model/generation-pipeline.ts:38-85`），由通用 `Pipeline.run` 顺序执行、计时、等待懒加载 `Promise`，没有「每帧 tick 世界」的循环（`src/model/pipeline.ts:13-49`）。同一套步骤还被 `ErasePipeline` 与 Keep/Risk/Resample 等手工路径复用（`src/model/generation-pipeline.ts:97-140`；`docs/architecture/generation-pipeline.md:181-208`）。**这是本项目最值得抄的架构决策**：世界状态只由「一份有序步骤清单」决定，重生成、局部重算和测试都可以从清单的任意子集出发。

## 机制细节

- 确定性来自两步：入口处 `Math.random = Alea(seed)` 覆盖全局随机（`grid-generator.ts:32`），以及生成期间不并发、不插队。代价是新增任何随机调用都会改变后续所有结果，所以顺序本身是协议。
- `Pack.markChanged` 在数据变更时失效 `quadtreeCache` 等 WeakMap 缓存（`pack-generator.ts:69-71, 78-108`），把「改数组」与「改空间索引」绑成一处。
- 重生成不丢用户成果靠 `lock` 标记与 `MapRestoration` 快照，生成后按位置恢复（见 [图层与视口物化笔记](./2026-12-17-layer-registry-and-viewport-materialization.md) 同目录；另见 `REPORT.md` 第 7 章）。

## Alternatives considered

1. **单级 Voronoi（直接用不规则网格做物理）**：省掉一次 Delaunay/Voronoi 计算，但温度、降水、风带都依赖按行/按列的稳定索引与均匀密度；不规则点的近邻跨度不均，行扫会漏格或重复计格。FMG 保留 `grid` 作为「规则采样场」，说明这一便利在实现中被认为不可放弃（`grid-generator.ts:31-48` 与 `lattice.ts:55-124` 的按行索引可证）。
2. **单级等距格点（square/hex）走到底**：物理上最省事、邻接关系恒定，但陆地边界与国土边界会呈现规则格点的人工感，`pack` 用 `area`、多边形和抖动中点正是为了消除这种规则感（`pack-generator.ts:21-23, 60-64`）。此条为对源码结构的归纳，项目文档未单独记录「曾在两者间取舍」的过程。
3. **实时模拟循环（每帧 tick 政治/经济）**：FMG 不采用，外交、经济、人口均为一次性生成或按需重算（`docs/architecture/architecture.md:187-221`；`docs/domain/economy.md` 的「一日冻结」）。实时 tick 会让 1 万–10 万格地图在浏览器里无法保持交互帧率，且难以保证同 seed 可复现。

## Consequences

收益：物理按规则行扫 O(points)，社会按不规则多边形有面积感；两级数组职责清晰，序列化只需写点列与 typed array（`src/services/io/save.ts:123-124`）；管线可拆可测，任一步骤可单独重跑。代价：内存里同时维护两套图，加载时 `Grid.rebuildGraph` 后必须重跑 `Pack.generate` 与 `Features.markupPack`（`src/services/io/load.ts:270-463`）；两次 Voronoi 与手写 `calculateVoronoi` 带来维护成本；`area` 的 `Uint16` 截断、`h` 的 `Uint8` 夹紧等值域约束在写入点静默生效；全局 `Math.random` 替换使随机序列对调用顺序极度敏感，新增步骤需要重新校准既有世界的观感。重访信号：若引入 Web Worker 并行生成或把 `grid` 改成非行优先存储，必须先解决按行扫掠与全局 RNG 两个前提。
