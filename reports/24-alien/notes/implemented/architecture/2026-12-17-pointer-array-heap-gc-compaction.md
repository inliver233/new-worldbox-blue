# Agent Note: 指针数组 + 32 字节对齐堆 + 标记空槽的 GC 压缩

Status: implemented

## Problem

GPU 上每次 tick 都可能删除成百上千个对象（细胞衰亡、攻击致死、爆裂、自由细胞老化）并新建对象（构造器繁殖、能量粒子转自由细胞、粒子分裂）。若立即释放单个对象，既会在并行写入时产生竞争与碎片，又必须重算所有指向它的指针（`ObjectConnection::object`、`Cell::creature`、`Cell::neuralNetwork`、`Creature::genome`、`Genome::genes`、`Gene::nodes`）。但同时，对象之间需要大量直接引用，且总数在 10^5 量级，不能用“全局 id → 指针哈希”做热路径寻址。ALIEN 需要一种“删除便宜、引用稳定时快、偶尔批量整理”的存储方案。

## Decision

- **对象存堆、指向对象的句柄存数组**：`Entities` 为 `Array<Object*> objects; Array<Energy*> energies; Array<SpawningPoint*> spawningPoints; Heap heap;`（`source/Engine/Impl/Kernels/Entities.cuh:876-888`）。`Heap` 是 `Array<uint8_t>` 的字节池，`getTypedSubArray<T>(n)` 按 `GpuMemoryAlignmentBytes=32` 向上取整做原子 bump 分配（`source/Engine/Impl/Kernels/Array.cuh:172-205`、`Constants.cuh:3`）。`Object` 为 `alignas(32)` 约 500 字节（`Entities.cuh:664`，注释 `:831`），`LightObject` 40 字节只读镜像用于邻域扫描（`:832-874`）。
- **删除 = 置空槽 + 把能量变成粒子**：`scheduleDeleteObject` 写入 `structuralOperations` 并原子减少 `creature->numCells`（`source/Engine/Impl/Kernels/ObjectConnectionProcessor.cuh:116-128`）；tick 末 `processDeleteObjectOperations` 用 `alienAtomicExch(&objects[objectIndex], nullptr)` 置空，并用 `EnergyProcessor::createEnergyParticle` 释放对象能量（`:196-212`）。
- **每 tick 压缩指针数组**：`cleanupAfterTimestep` 先清网格，再让 `cudaCleanupPointerArray<Object*>`/`<Energy*>` 以“block 内 count → 线程 0 一次 `tempArray.getSubArray(n)` → block 内原子写入”的方式把非空指针压入 `tempEntities`，随后交换数组（`source/Engine/Impl/GarbageCollectorKernelsService.cu:16-26`、`GarbageCollectorKernels.cuh:29-64`）。
- **高水位才做整堆压缩**：仅当 `heap.getNumEntries() > heap.getCapacity() * ArrayFillPercentage(0.5)` 时（`GarbageCollectorKernels.cu:315-322`，主机读回 1 字节判断，`GarbageCollectorKernelsService.cu:27-29`）执行：有效粒子/生成点先拷入新堆；`creatureIndex/genomeIndex` 置哨兵后原子认领去重复制 `Genome/Gene/Node/SignalEntry` 与 `Creature`（含 `detectedBy`）；`cudaCleanupCellsStep1` 把对象拷到新堆并在旧对象的 `tempValue1.as_uint64` 记录新字节偏移；`Step2` 用该偏移重映射每个 `connections[i].object` 并清 `constructor.offspring`；`cudaCleanupDependentCellData` 拷贝并重映射 `neuralNetwork` 与 `Memory::signalEntries`；最后交换堆（`GarbageCollectorKernels.cu:15-104,152-322`）。
- **扩容复用 GC 管线**：`SimulationData::resizeTempObjects` 按 `(capacity + delta) * ArrayResizePercentage(3.0)` 分配临时数组（`SimulationData.cu:141-148`、`Array.cuh:12-13`），`copyArrays` 做全量压缩拷贝，`resizeObjectsByMatchingTempObjects` + `swapArrays` 完成切换（`SimulationCudaFacade.cu:971-1001`）。扩容检查每 10 次 `calcTimesteps` 一次（`:948-951`）。

## Alternatives considered

- **索引代际（index + generation）+ 空闲链表，对象原地存储** — 最强论据：无需重映射指针，CPU 上成熟（槽位复用、O(1) 删除、无 GC 停顿）。在 ALIEN 的 GPU 上下文里被否：对象内仍需多级指针（`Creature*`、`Genome*`、`NeuralNet*`、`SignalEntry*`），要么全部改成 `(index, generation)` 句柄并在每次解引用多做一次查表与代数校验（热循环代价高），要么在堆内再分配；而且对象与堆块大小不一（`Node`/`SignalEntry` 变长），固定槽做不了。最终采用“指针 + 周期压缩”的简单模型。
- **每步把 GC 放进 CUDA Graph 的固定位置** — 最强论据：避免图外启动与主机同步，内核序列更完整。被否：整堆压缩是条件分支（取决于堆使用率），且拷贝/去重逻辑依赖运行时主机判断；源码注释明确写 `Garbage collection cannot be part of the graph due to dynamic behavior`（`source/Engine/Impl/SimulationKernelsService.cu:231`）。详见 rejected 笔记 [GC 放进 CUDA Graph](../../rejected/architecture/2026-12-17-gc-inside-cuda-graph.md)。
- **对象本身放进 `Array<Object>`，压缩时整体搬移并由 id 重解析引用** — 最强论据：无间接寻址、缓存最优。被否：所有跨对象引用都是 id 时需要每步查表；若保留指针则每次压缩都要全量重解析；ALIEN 选“指针数组间接 + 堆块稳定地址”，让频繁的每 tick 压缩只动 8 字节指针、不动对象本体。

## Consequences

- **收益**：删除无锁竞争、无需单对象 `free`；指针数组压缩每步 O(N) 且可高度并行；对象本体只在稀疏到 50% 以下时批量搬一次；`id` 与外部引用不受影响；扩容与压缩共享一套经过测试的拷贝/重映射逻辑。
- **代价与已知上限**：每 tick 压缩后仍有 1 字节 D2H（GC 判定）与主机同步；任何新增的堆内指针字段都必须同时加入 `cudaCleanupCellsStep2` 或 `cudaCleanupDependentCellData`，否则压缩后悬垂——这是最危险的维护面（`GarbageCollectorKernels.cu:39-57,84-100`）；`Object` ≈500B 的体积使“指针数组间接”对带宽不友好，靠 `LightObject` 与字段排序缓解；`ObjectGrid` 每格链上限 10（`ObjectGrid.cuh:63`）不属 GC 但同属“槽位/上限”风险。**重访信号**：若新增对象内指针或字段使 `sizeof(Object)` 显著增长（`static_assert` at `Entities.cuh:792`/`:422` 会拦截部分情况），或堆压缩频率升高到影响 TPS，应重估“对象自包含 vs 外部索引”。
- **迁移到自研**：CPU 版可采用“槽数组 + 句柄(index,generation) + 定期压缩/空闲链”；关键是**把重映射写在一处并配测试**（对每类内部引用做压缩前后一致性断言），以及**上限要可观测**（ALIEN 的静默丢/隐形是反例，见主报告 §12）。
