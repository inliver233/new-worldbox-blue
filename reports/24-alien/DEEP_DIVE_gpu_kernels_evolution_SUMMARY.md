# ALIEN 专项深挖摘要：GPU 模拟内核与演化机制

配套正文：`DEEP_DIVE_gpu_kernels_evolution.md`（约 1.2 万中文字，全部锚点为仓库 `repos/24-alien` commit `e3b95be` 源码行号）。

## 摘要

ALIEN 是“全 GPU 个体生态模拟器”（C++23 + CUDA/HIP + Vulkan 1.3）。经源码核对，提示词中的 `GpuSimulationData`、`GpuSettings`、`EngineGpuKernels`、`Neuron`、`Synapse` 在仓库中不存在，实际对应 `SimulationData`、`SettingsForSimulation`、`SimulationKernelsService`、`NeuronProcessor`，以及每个细胞自带的 `NeuralNet`（12×16 int8 权重）与 `NeuralActivity`。数据分三层：Desc（主机）↔TO（8 个扁平索引数组）↔GPU 运行时（`SimulationData`/`Entities`/`Heap`/三套网格）。`Array` 的容量/长度/基址全部驻留显存，使 kernel 可原子追加、扩容只改指针值、CUDA Graph 无需重捕获。每 tick 满配最多 58 次 kernel 启动：物理、能量流、细胞状态每步；角度力与刚性簇每 3 步；细胞类型函数、神经网络、构建器、变异与基因图清理每 6 步；统计与扩容检查每 10 步；头更新每 100 步。GC 每 tick 压缩指针数组，堆占用过半才整堆压实（14 个 kernel，哨兵去重基因组/生物），并带每 tick 的 `cudaDeviceSynchronize`。全仓库无 pinned memory、无 `cudaMemcpyAsync`、无多流重叠，每 tick 至少 3 次同步，外部能量还按 tick 做 D2H。RNG 是 128MiB 预生成表 + `atomicAdd` 全局索引，仓库无 `srand`/无种子机制，故逐次运行不可复现。渲染经 Vulkan 外部内存导出 + CUDA 导入实现零拷贝，带 0xA5 模式自检与主机回退路径；渲染缓冲按 2 倍预留并以 `allocationId` 握手重分配。

## 10 条核心发现

1. **命名校正**：无 `GpuSimulationData/GpuSettings/EngineGpuKernels/Neuron/Synapse`；对应 `SimulationData`、`SettingsForSimulation`、`SimulationKernelsService`、每细胞 `NeuralNet`。
2. **设备驻留数组头**：`Array` 的容量/长度/基址在显存；kernel 可原子追加，扩容只改设备指针值，CUDA Graph 不用重捕获（`Array.cuh:20-25`）。
3. **两级 GC**：每 tick 指针数组压缩 + 堆用量 >50% 才整堆压缩（14 kernel，哨兵协议去重基因组/生物）；代价是每 tick `cudaDeviceSynchronize` + D2H 布尔量。
4. **稳定 ID 只增不回收**：64 位统一计数器覆盖细胞/粒子/生物/基因组；加载时 `atomicMax` 适配；删除仅置空指针，靠 GC 压实空洞。
5. **空间索引多样**：`ObjectGrid`（哈希桶 + 40B `LightObject` 镜像，链长上限 10 会静默丢弃）；`SolidGrid`（双层位图 + maxReach）；`EnergyParticleGrid`（每格 1 粒子、非原子覆盖）；`DensityGrid`（每色 8 位计数，有溢出风险）。
6. **物理细节**：SPH 每 warp 一对象、2h 截断；弹簧力与按指针序的单次撕裂；每 3 步角度力与刚性簇；velocity-Verlet；能量流每细胞每步按 `timestep % 60` 选一条连接。
7. **神经网络**：每 6 步、1 warp/细胞做 12×16 int8 点积；输入为 8 路邻居信号×连接权重 + 4 记忆 + 4 遥测；记忆行由信号 0 超过阈值 0.1 门控；传感器 64 射线并用 64 位打包 + `atomicMin` 取最近。
8. **演化无显式适应度**：选择由能量收支、死亡概率、捕食、辐射、构造失败等“物理生态”隐式完成；构建器按基因图造细胞，分离或根基因时才变异（上限 2000 节点/1000 基因）；谱系累计突变超过 0.25 产生新 `lineageId`；基因图 5 趟清理。
9. **调度特征**：CUDA Graph 以 `{timestep%3, %6, hasLayers, rigidity, numBlocks}` 为键缓存，debug 模式逐 kernel 同步；每 tick 至少 3 次同步、无异步拷贝；RNG 表 128MiB+4MiB 且全局原子索引，结果不可复现。
10. **互操作链路**：Vulkan 外部内存导出 + CUDA 导入，`allocationId` 握手，0xA5 自检失败即回退主机路径；提取含 4 趟轮廓平滑与显示值平滑、`tempValue1` 暂存索引；README 的“百万粒子/500 TPS”为自述，无官方基准表。

> 避坑清单（18 项，含 `return/continue` bug、预览容量少一项、`processMemory` 预留过大、同步墙等）见正文 §8；可迁移设计原则 15 条见 §7。
