# Agent Note: SoA 网格、活跃集与增量帧：把世界状态留在 typed array

Status: implemented

## Problem

浮岛世界默认 640×640 格（`src/world/world-grid.ts:10`），每格同时有高度、温度、地面、生物群系、湿度、水位、火、热、燃料、雪、湿、焦、作物、踩踏、占用、冠层燃料等十几项状态，还要每 0.1 秒推进并同步给渲染。若每格一个对象：内存与 GC 不可接受，遍历不缓存友好，也无法 `transfer` 给主线程。另一个问题是火/演替/建筑/寻路在同一张网格上读写，若每个系统都全图扫描，每个 tick 会做十几次 40 万格遍历。

## Decision

- **世界状态按通道拆成 typed array（SoA）**：`TerrainData` 12 个通道、`SurfaceFields` 8 个 Float32Array（`src/world/terrain-data.ts:19-32`、`src/simulation/world/world-state.ts:61-70, 150-230`）；索引统一为 `row*cellsPerSide+column`（`src/world/world-grid.ts:50-60`）。实体（人、动物、建筑、部落）相反地保持为普通对象 + `Map<id, T>`（`src/simulation/society/society.ts:143-151`），因为数量在数百级且需要携带 `Job`、`Mover` 等复杂状态。植物是“SoA 槽位 + 每格侵入式链表 + 空闲栈”（`src/world/vegetation-store.ts:86-129, 638-673`），因为它数量最多（容量=格数×1.25）又需要按格查询。
- **热点用活跃集而不是全图**：`CellSet` 用 `Int32Array` 紧致存成员 + `Uint8Array` 成员位，支持 `add/retain/sort/values/snapshot/restore`（`src/world/cell-set.ts:3-87`）。火系统只保留 `#burning` 与 `#heated` 两个集合，无活跃格时 `update` 为 O(1)（`src/simulation/nature/fire.ts:55-74, 148-151`）；被扰动的格子进入 `WorldState.recovering`（`src/simulation/world/world-state.ts:451-454`）；演替与返绿用预算随机访问（`src/simulation/nature/succession.ts:147-173`）。
- **慢变量用时间切片**：`SurfaceSystem` 每 tick 只处理 `ROWS_PER_TICK=32` 行，并把步长乘以 `rowsPerPass=cellsPerSide/32` 以保持每格时间量一致；按 32 格段缓存“已稳定”跳过（`src/simulation/nature/surface.ts:8-10, 178-235, 277-316`）。
- **变更追踪驱动增量帧**：行级 `RowChangeTracker`（位图 + `takeRuns()`）、区域级 `RegionChangeTracker`（合并包围盒）、植被变化索引 `Set<number>`（`src/world/change-tracking.ts:54-133`、`src/world/vegetation-store.ts:386-407`）。`FrameBuilder` 只把变化行打包为 `PackedRows`（`SURFACE_CHANNELS=4`、`GROUND_CHANNELS=4`，`src/world/terrain-data.ts:1-17`、`src/simulation/frame-packing.ts:44-150`），高度/水位只发包围盒 `RegionPatch`，植被只发变化索引与通道值。`packChangedSurfaceRows` 还会把本帧行与“上次发送缓冲”逐字节比较，进一步只发真正不同的子行（`src/simulation/frame-packing.ts:58-86`）。
- **主线程镜像消费**：`WorldMirror.apply` 把 rows 写回本地 `surface/ground` 并标记变化、把 `heightPatch/waterLevels` 写入 `terrain`、把植被 patch 按索引写回并扩容（`src/game/world-mirror.ts:70-112, 168-193`）；渲染侧 `WorldChangeReader.take()` 一次取走变更并按区域触发纹理/地形补丁/植被更新（`src/rendering/world-changes.ts:22-37`、`src/rendering/world-renderer.ts:428-462`）。

## Alternatives considered

- **ECS 库（bitECS/Koota 等）** — 生态成熟、结构统一、查询自动缓存友好，是很多模拟游戏的正解。项目在 `docs/plan.md:150-181` 调研后否决了“引入 ECS 库并重写”：重数据本身就是上百万格的网格而非实体，已是 SoA typed array；ECS 收益集中在实体组件查询，而 Ashfolk 的实体只有数百个；重写还会打破种子金值与存档。它们只吸收“数据定义、系统固定顺序、属性即数据”的思想（见 `notes/rejected/architecture/2026-12-17-ecs-library-rewrite-for-the-grid.md`）。
- **每格一个 Cell 对象数组 + 事件通知** — 代码最直观，但 40 万对象的内存/GC/缓存代价在 10Hz 下不可接受，也无法直接 `transfer` 或做稀疏差分；`docs/plan.md:7, 34-37` 明确写了“large stores stay in typed arrays”与“Typed-array fields with active sets”。
- **每 tick 全图扫描所有字段** — 实现简单、无需维护活跃集与切片逻辑。但 640² 格 × 十几个字段 × 10Hz × 16× 倍速不可能达标；活跃集与切片正是为此存在。

## Consequences

- **收益**：40 万格世界常驻内存可控（`[推断]` 数十 MB 级，见 `REPORT.md` §6.4 的逐数组估算）；火/演替等只在局部活跃时付出代价；主线程只接收 KB 级增量；每一层都可以直接 `transfer` 或做 `sparseDifference`。
- **代价与已知上限**：① `frame.ts` / `FrameBuilder` / `frameBuffers` 三处需手工同步新增字段（`docs/plan.md:67-68`）；② `RegionChangeTracker` 只保留一个外接矩形，分散编辑会让补丁退化为近似全图（`src/world/change-tracking.ts:108-133`）；③ 行位图按整行（640 格）标记，单格改动的传输粒度偏粗；④ 地表切片意味着雪/湿/燃料回补最多延迟 2 秒游戏时间；⑤ 实体层仍是线性扫描（`src/simulation/society/society.ts:221-246, 398-464`），实体数上千时需引入空间索引。
- **重访信号**：出现“对角编辑导致整图补丁”“单 tick 帧打包耗时上升”“实体查询成为热点”任一信号时，分别升级为多矩形/分块脏区、字段级 diff、实体空间哈希。

## Verification

- 活跃集行为：`src/world/cell-set.ts:31-69`；火的无活跃快速路径：`src/simulation/nature/fire.ts:148-151`。
- 切片与稳定段：`src/simulation/nature/surface.ts:178-235, 277-316`。
- 增量打包与逐字节比较：`src/simulation/frame-packing.ts:58-130`；镜像应用：`src/game/world-mirror.ts:168-193`；渲染消费：`src/rendering/world-changes.ts:22-37`。
- 测试存在性：`src/world/cell-set.test.ts`、`src/simulation/nature/surface.test.ts`、`src/simulation/frame-packing.test.ts`（文件存在，未执行）。
