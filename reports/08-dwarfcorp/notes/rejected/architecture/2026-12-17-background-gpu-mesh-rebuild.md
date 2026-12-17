# Agent Note: 在后台线程创建/销毁体素 GPU 网格（被否路线）

Status: rejected — 以 Mutex 保护后台线程直接调用 GraphicsDevice 创建/销毁顶点缓冲，在现代渲染 API 与并发环境下不可靠，不应在新项目中复现。

## Problem

体素区块的网格重建是 DwarfCorp 最重的 CPU 工作之一：每块 16×16×16、逐面剔除并计算顶点光照，若有几十个区块同时失效，主线程会明显卡顿。项目需要在不每个进程只跑一个渲染线程的前提下把重建挪出主循环，同时保证渲染线程不会读到正在替换的 `GeometricPrimitive`。

## Proposal

`ChunkManager` 启动一个 `RebuildVoxelsThread`（`DwarfCorp/World/Voxels/ChunkManager.cs:120-121, 140-145`）：它等待 `AutoResetEvent`，从 `RebuildQueue` 取出失效区块；若区块 `Visible` 为真则调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)`（`ChunkManager.cs:170-197`）。`VoxelChunk.Rebuild` 在后台线程中 `new VoxelListPrimitive()` / `GeometryBuilder.CreateFromChunk` 并 `Primitive.Dispose()` 旧对象，仅用 `PrimitiveMutex.WaitOne()/ReleaseMutex()` 与主线程的 `ChunkRenderer.Render → chunk.Render → Primitive.Render(device)` 互斥（`DwarfCorp/World/Voxels/VoxelChunk.cs:19, 87-92, 105-127`）。常驻 GPU 网格超过 `MaxLiveChunks=10` 时，在后台线程按 `RenderCycleWhenLastVisible` 对 `liveChunks` 排序并 `DiscardPrimitive()`（`ChunkManager.cs:182-192`）。线程退出靠 `ExitThreads` 与 `RebuildEvent.Set()`（`ChunkManager.cs:279-289`）。

## Alternatives considered

- **后台线程只生成顶点/索引数组，GPU 缓冲的创建与上传回到主线程（渲染线程）** — 最强论据是把 XNA/DirectX9 时代偶然能工作的做法改成不依赖图形设备线程模型的显式分工：CPU 侧并行，GPU 上传在主线程限时处理，跨 API 安全且更易测量主线程预算。DwarfCorp 当时没有采用，可能是因为旧 XNA `VertexBuffer.SetData` 习惯在同线程 `new` 后立刻可用，以及重构 920 行的 `VoxelListPrimitive` 与 `GeometryBuilder` 两套实现成本较高（`DwarfCorp/World/Voxels/VoxelChunk.cs:112-120` 的二选一分支也说明网格器尚在迁移中）。
- **主线程同步重建 + 分帧预算（每帧只重建 N 个可见区块）** — 最强论据是彻底无锁、无并发崩溃、行为确定、实现最简单；但单帧在大量区块同时失效（如一次大爆炸或读档后）时仍需更长时间，且不能利用多核。DwarfCorp 已有 3 个后台线程（网格、水、区块更新，`ChunkManager.cs:120-124`）和 `PlanService` 线程池，因此倾向保留重建线程。

## Risks

- **图形设备线程模型风险**：XNA/DirectX9 下部分驱动 tolerated（被容忍）了跨线程资源创建，而 FNA/SDL2/OpenGL core 或现代 API 通常要求上下文线程亲和；一旦不满足，表现为偶发崩溃、缓冲失效或画面撕裂，且仅在多区块同时重建或窗口事件时触发，难以稳定复现。
- **锁粒度与死锁风险**：`PrimitiveMutex` 只保护 Primitive 的替换与渲染，但 `DiscardPrimitive()` 还会清 `SliceCache[y]` 与 `MoteRecords[y]`（`VoxelChunk.cs:42-55`），而主线程的 `InvalidateSlice` 也对 `Data.SliceCache` 加锁（`:31-40`），两组锁顺序不同造成潜在竞态；`liveChunks` 列表在后台线程内维护，但区块的生命周期在加载/卸载时由主线程改变（`ChunkManager.cs:279-289` 的 `Destroy` 需要 Join）。
- **若重提此路线须满足的条件**：目标平台与图形后端明确支持资源创建的上下文共享；或改为"工作线程产出 CPU 数据、主线程上传"；并有针对多区块同时重建的自动化压力测试与帧时间基线。
