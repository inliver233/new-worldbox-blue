# Agent Note: 按粒子区间开多个模拟线程并行更新（THREADED / SimThread 分区）

Status: rejected — 源码中不存在任何多线程粒子分片机制，且其前提（相邻粒子共享 pmap/parts/单一 RNG）与项目的确定性目标冲突

## Problem

任务书假设 The Powder Toy 有 `THREADED` 宏、`SimThread`/`simThr` 线程分区与 `UpdateParticles(start,end)` 的并行分块调度，并可能配合奇数/偶数扫描来降低相邻粒子的写冲突。实际核对 v100.1.402（commit `b3e723a`）：`rg "THREADED|SimThread|simThr"` 在 `src/` 0 命中；`SimulationImpl::UpdateParticles(start, end)` 只有唯一调用者 `GameModel::UpdateUpTo`（`src/gui/game/GameModel.cpp:1696-1721`），用于 `debug_nextToUpdate` 的慢放/调试分片；`Simulation` 的 `getCoordStackSingleton` 只是 `thread_local`，注释明确写 "Future-proofing in case Simulation is later multithreaded"（`src/simulation/Simulation.cpp:512-517`）。仓库唯一的模拟相关并发是渲染线程、FFT 引力线程、`Task` detach 线程与 libcurl worker。那么，若要用多线程加速粒子步，可行方案是什么、为何没做？

## Proposal

（被否决的方案）在 `UpdateParticles` 外层按 `i` 的槽位区间创建 `std::thread` 线程池，让每个线程处理 `[k*chunk, (k+1)*chunk)` 的粒子；或按 `SimConfig` 的 `THREADED` 宏/线程数选项分片。为降低写冲突可叠加奇偶扫描（`currentTick%2` 决定先扫奇格还是偶格）或按粗格分区。期望把 235,008 粒子的遍历从单核摊到多核。

## Alternatives considered

- **实际源码的替代**：保留粒子步单线程，只把渲染（`rendererThread`，`GameView.cpp:2735-2837` 的 `RenderableSimulation` 快照 + 状态机）与 FFT 牛顿引力（`GravityImpl::thr`，`Fft.cpp:186-241` 的条件变量协议 + `memcmp` 跳过未变质量 + 延迟一帧）异步化；编译器侧 `-ftree-vectorize -ffast-math`、`/fp:fast` 与 `X86KillDenormals`。这是仓库里实际存在的并发边界。
- **为何分片方案被否决**：`Update` 回调直接读写 `pmap/photons/parts` 并调用 `part_change_type/kill_part/create_part`，粒子 A 的移动/相变可能立刻杀死或改写粒子 B；`pmap` 为全局 `int[YRES][XRES]`（无 chunk/dirty 机制），`elementCount`、`NUM_PARTS`、`pfree` 空闲链表都是全局标量；`RNG` 是单一全局序列。并行化会破坏“存档 `rngState` + 顺序扫描”的确定性复现（`Simulation::Save` `Simulation.cpp:346-347`），并需要在几乎每次写 `pmap/parts` 时加原子/分区元数据，复杂度和结果漂移都不可接受。
- **奇偶扫描**：`UpdateParticles` 无任何奇偶分支（`Simulation.cpp:2297` 单一顺序循环）；`Air` 的双缓冲 `ovx/ovy/opv`（`Air.cpp:490-495`）是 Jacobi 场更新而非奇偶扫描。

## Risks

若将来真的引入线程分片，至少要：给 `RNG` 每线程独立流（改变现有结果）、把 `pmap/parts` 改成按块分区或延迟合并、把 `elementCount/NUM_PARTS/pfree` 改为线程局部再归并、处理 `Sample/Snapshot/渲染快照` 的读取一致性；在这些前提满足前，保持单线程粒子步是更稳妥的选择。
