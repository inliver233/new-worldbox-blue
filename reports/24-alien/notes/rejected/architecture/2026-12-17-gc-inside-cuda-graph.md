# Agent Note: 把垃圾回收放进 CUDA Graph 的固定位置（未采纳）

Status: rejected — 整堆压缩是依赖堆使用率的条件分支，且含主机读回判定，无法作为无分支的图内节点；GC 被保留在图的同步之后单独发射。

## Problem

每一步模拟结束后都可能需要回收：先压缩 `entities.objects`/`entities.energies` 指针数组，再在堆使用超过容量 50% 时整堆拷贝与重映射指针（`source/Engine/Impl/GarbageCollectorKernelsService.cu:16-44`）。若把回收内核也编排进 CUDA Graph（`source/Engine/Impl/SimulationKernelsService.cu:176-196` 的捕获流程），就能与其余约 50 个内核一起以单个 `cudaGraphLaunch` 发射，避免图外启动；且调试/追踪时内核清单完整。

## Proposal

曾拟议：在 `launchTimestepKernels` 末尾（`cudaNextTimestep_incTimestep` 之后或之前）加入 `cleanupAfterTimestep` 的全部内核：网格清理、指针数组压缩、交换数组，以及条件触发的整堆压缩序列（粒子/生成点/基因组/生物/细胞拷贝与指针重映射、交换堆）。若条件不满足，则图内以“设备端判断 + 提前退出”的方式跳过压缩内核。

## Alternatives considered

- **图内设备端条件跳过** — 最强论据：不需要主机读回，单个图即可完成“按需压缩”。当时未采纳（`[推断]` 原因来自源码注释与实现形态）：整堆压缩内核在 `cudaCheckIfCleanupIsNecessary` 之后需要一次主机 `copyToHost(_cudaBool)` 来决定是否发射（`GarbageCollectorKernelsService.cu:27-43`），条件不在图中；若改成设备端每内核自检，则每次都要对全部对象/粒子/生物/基因组做无意义的遍历或空转，且整堆拷贝需要先在主机侧按新尺寸准备临时堆（`resizeTempObjects`），不是固定图能覆盖的。
- **图外紧跟同步后发射（现状）** — 最强论据（当时被采纳）：实现与条件逻辑简单、与扩容共用 `copyArrays/swapArrays` 路径；代价是每步一次 `cudaStreamSynchronize`、GC 判定一次 D2H 1 字节、以及 GC 内核的逐次启动开销。这正是被否决方案的直接成本来源。

## Risks

- 若未来必须把 GC 纳入图：需先把“是否压缩”迁移到设备端持久工作队列，并让堆容量/临时堆在主机侧提前预留（无动态重分配），否则图的固定拓扑会被运行时分支破坏；同时要处理 `applyCataclysm`/注入/读档等会改变堆容量的主机侧操作对图的失效（当前由 `prepareForSimulationParametersChanges` 清缓存，`SimulationKernelsService.cu:421-438`）。
- 该否决也暴露一个可观测成本：每 tick 一次 `cudaDeviceSynchronize` + 1 字节 D2H 位于 `GarbageCollectorKernelsService.cu:27-29`（且 `SimulationKernelsService.cu:231` 注释“Garbage collection cannot be part of the graph due to dynamic behavior”）。若后人只追求“把 GC 放进图”，请先量化这 1 字节同步与图外发射的开销占比（`KernelProfiler` + 主机计时），再决定是否值得重构。
