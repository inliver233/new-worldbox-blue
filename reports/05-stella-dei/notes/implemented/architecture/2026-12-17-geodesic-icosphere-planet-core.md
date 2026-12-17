# Agent Note: 球面世界核心采用测地 icosphere + SoA 双缓冲数据层

Status: implemented

## Problem

自研 WorldBox-like 需要表示一颗可长期连续演化的行星表面。传统经纬网格在极点处单元面积塌缩、邻居数随纬度变化；对象式逐格存储（AoS）在 10 万级单元、每 tick 多 Pass 环境下缓存不友好、难以向量化。Stella Dei（commit `006940ad`）给出了一套已跑通的球面数据层：其实现与缺陷共同构成我们选型的依据。

## Decision

自研球面世界的底层网格与数据布局采纳 Stella Dei 的做法，并在实现时修正其并发缺陷：

- **测地 icosphere 网格**：从 12 顶点 20 面的正二十面体反复细分，边中点归一化并去重（`repos/05-stella-dei/src/utils.zig:37-103`），n 级得到 `10·4^n+2` 顶点、`20·4^n` 三角面。主玩法默认半径 5000 km、Release n=7（163,842 点 / 327,680 面，`src/states/play.zig:206-210`）。
- **固定 6 邻居表**：`verticesNeighbours: [][6]u32`，遍历三角形索引收集，空槽以自索引 `i` 作哨兵（`src/simulation/planet.zig:177, 204-232`）；方向枚举 `Direction` 的 6 个值直接映射槽位（`src/simulation/planet.zig:622-664`）。12 个原二十面体顶点只有 5 个真实邻居，遍历时必须以 `nb == i` 跳过。
- **SoA 切片 + arena**：`Planet` 不持有逐格对象，而以 `[]f32` / `[]Vec3` 切片按字段存放 `elevation`、`waterMass`、`waterVaporMass`、`temperature`、`vegetation`、`rainfall`、`airVelocity` 等；温度、水、高程等数组用 `alignedAlloc(f32, VECTOR_ALIGN, N)` 对齐以支持 `@Vector` 读写（`src/simulation/planet.zig:258-276, 25-31`）。全部模拟切片与实体由单个 `ArenaAllocator` 管理、`deinit` 一次性释放（`src/simulation/planet.zig:104-106, 1638-1653`）。
- **双缓冲**：`temperature/newTemperature`、`waterMass/newWaterMass`、`waterVaporMass/newWaterVaporMass` 每步先拷贝当前值到 `new*`，只向 `new*` 写入，末尾 `std.mem.swap` O(1) 切换（`src/simulation/planet.zig:1458-1463, 1490-1522`）。
- **CPU 侧模拟与 GPU 上传分离为“重排缓冲”**：`bufData` 每帧按 `pos3+normal3+extra+water+veg` 重排，经 5 次 `bufferSubData` 上传（`src/simulation/planet.zig:537-577`）；高程在视觉上 ×10 夸张（`src/simulation/planet.zig:438`）。自研版本把该层进一步下沉为不依赖 GL 的纯数据核，由渲染适配器读取切片（这是对 Stella Dei 把 `gl.*` 直接写进 `Planet` 的修正，见 `src/simulation/planet.zig:243-248, 381-397`）。

强制约束（must / never）：

- 新增每格字段 **must** 进入 arena 并按“是否参与向量循环”决定是否对齐分配。
- 并行阶段 **never** 直接对共享 `new*` 数组做邻居读-改-写；必须在块内归约后合并（参见 [分块并行共享缓冲被否决](../../rejected/architecture/2026-12-17-chunk-parallel-shared-buffer.md)）。
- 邻居索引 **must** 处理哨兵自指与 5 度顶点。

## Alternatives considered

- **经纬度规则网格**——实现最简单、可直接贴等距圆柱贴图（Stella Dei 的 `loadFromImage` 即用经纬投影查图，`src/simulation/planet.zig:425-435`），最强论据是生态/文明逻辑可按行列索引。但极点单元格面积趋零、邻居数不定，跨极移动需特殊分支；Stella Dei 已在 `loadFromImage` 里暴露了经纬换算的别扭（`latitude = acos(z)*2`），故不选。
- **立方体球（quad-sphere / cubemap 6 面）**——6 个规则网格拼接，索引简单、天然分 6 块。最强论据是每面可用规则 2D 数组。但面边界处邻居需跨面映射，且 Stella Dei 已经证明 icosphere 的 6 邻居表可与三平面渲染、法线计算配合工作，切换收益不足以抵消重写成本，故保留 icosphere。
- **AoS（`[]Cell` 结构体数组）**——代码最直观，单格字段集中。最强论据是调试与序列化方便（Stella Dei 的 `Lifeform` 即 AoS）。但每 tick 的多 Pass 向量循环会拉入大量无关字段，且无法直接用 `@Vector` 连续加载；Stella Dei 的 SoA+`loadSimdVector` 写法（`src/simulation/planet.zig:943-949, 970-1020`）已可直接借鉴，故不选 AoS 作为地形/气候层布局。

## Consequences

- **收益**：球面单元近似等面积、邻接规则且 6 槽定长，温度传导、径流、植被扩散都能写成定长 6 邻居循环；SoA+对齐使 SIMD 与 `@memcpy`/`swap` 成为可能；arena 让多轮生成/重开无碎片。该结论支撑了 [气候生态最小闭环](../feature/2026-12-17-planet-climate-ecology-loop.md) 与 [缺陷审查清单](../testing/2026-12-17-stella-dei-defect-audit-checklist.md)。
- **代价与已知上限**：icosphere 没有面中心数据，所有量都落在顶点上（Stella Dei 用 `meanPointArea` 把每点近似为面积相等的格子，`src/simulation/planet.zig:399-401, 489-495`）；n=7 时每点约 1917 km²、间距约 44 km [推导]，想表达小尺度文明/建筑需要额外的高分辨率叠加层或降低半径。n=8（主菜单 655,362 点）的全量 CPU 上传已是每帧约 8.5MB，若字段继续增加 **must** 重访“只上传脏块 + 视锥剔除”的渲染路径。双缓冲只解决读写分离，不解决跨块写冲突，这一上限直接决定了并行方案的边界。

## Verification

- 网格规模与邻居规则可由 `src/utils.zig:7-24, 66-103` 与 `src/simulation/planet.zig:204-232` 直接核对；默认细分见 `src/states/play.zig:206-208`。
- 对齐分配与双缓冲交换见 `src/simulation/planet.zig:258-276, 1490-1522`。
- 详细字段表与内存估算见 `reports/05-stella-dei/APPENDIX.md` 的 A.1/A.2 节与 `reports/05-stella-dei/REPORT.md` 第 6 章。
