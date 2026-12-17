# Agent Note: 固定步长 + 分频系统 + 按配置键缓存的整步 CUDA Graph

Status: implemented

## Problem

一个模拟 tick 需要依次执行约 50 次 GPU 内核（物理、能量流、信号、各细胞类型、结构操作提交等），其中既有每 tick 必须算的（位置/速度积分、能量传导、状态迁移、摩擦），也有低频逻辑（角力、内摩擦、刚性簇每 3 步；细胞功能段、构造器、传感器、攻击、记忆等每 6 步；头部广播与构造确认每 100 步）。若每 tick 在 CPU 上逐个 `<<<>>>` 启动，启动开销与命令提交在单步预算里占比可观；若把所有系统每 tick 都跑，则细胞功能段的成本会直接乘 6。更麻烦的是，调试崩溃时需要逐个内核定位，而正式运行又需要低开销。

## Decision

- **固定步长与相位分频**：`timestepSize = 1.0f`（`source/Data/SimulationParameters.h:87`），设备端 `*data.timestep` 由最后一个内核自增（`source/Engine/Impl/Kernels/SimulationKernels.cu:340-343`）。`launchTimestepKernels` 以固定顺序编排内核（`source/Engine/Impl/SimulationKernelsService.cu:83-174`）；`executeCellFunction = (timestep % TIMESTEPS_PER_CELL_FUNCTION == 0)`，其中常量 `TIMESTEPS_PER_CELL_FUNCTION = 6`（`source/Data/EngineConstants.h:21`、`SimulationKernelsService.cu:76`）；角力、内摩擦、刚性簇只在 `timestepMod3 == 0`（`:90-92`）；头部更新与构造确认按 `CELL_UPDATE_INTERVAL = 100`（`CellProcessor.cuh:180,225,236`）；统计每 10 步（`SimulationCudaFacade.cu:63,961`）。
- **按配置键缓存整步图**：`CudaGraphConfig{timestepMod3, executeCellFunction, hasLayers, rigidityEnabled, numBlocks}`（`source/Engine/Impl/SimulationKernelsService.cuh:14-24`）作为 `std::map` 键；首次遇到某配置时 `cudaStreamBeginCapture` → `launchTimestepKernels` → `cudaStreamEndCapture` → `cudaGraphInstantiate` 存入 `_graphCache`（`SimulationKernelsService.cu:176-196,216-222`）；之后 `cudaGraphLaunch(graphExec, _stream)` + `cudaStreamSynchronize`（`:225-228`）。键空间至多 3×2×2×2×1 个，稳态全部命中。
- **调试模式旁路**：`GlobalSettings::isDebugMode()` 时直接 `launchTimestepKernels`，由 `KernelLauncher` 在每个内核后 `cudaStreamSynchronize` 并记录 `KernelProfiler`/`KernelTracer`（`source/Engine/Impl/Kernels/KernelLauncher.cuh:29-47`、`SimulationKernelsService.cu:209-212`）。
- **图外步骤**：GC 在图同步之后走默认流（`SimulationKernelsService.cu:231-232`）；参数变化时销毁并清空缓存、额外 `cudaResetDensity`（`:421-438`）；预览世界有独立的 `CudaGraphPreviewConfig{timestepMod3, executeCellFunctions, detailSimulation, numBlocks}` 与 `_previewGraphCache`（`:235-355`）。
- **与主机节拍配合**：主机 `calcTimestepsInternal` 每步做参数变更检查、时间戳镜像、同步，每 10 步做一次统计读取与扩容检查（`SimulationCudaFacade.cu:928-969`）；TPS 限速在 `EngineWorker::slowdownTPS` 中自旋并持续响应 UI（`EngineWorker.cpp:637-685`）。

## Alternatives considered

- **每 tick 在 CPU 上逐个启动内核，不做图** — 最强论据：实现最简单、任意动态增减内核、报错定位直接。被否：正式路径启动开销大；ALIEN 选择把它只留给 debug 模式（`KernelLauncher.cuh:29-47`），并保留 CUDA Graph 缓存作为常规路径。
- **所有系统每 tick 全跑，取消分频** — 最强论据：行为更“连续”、没有 6 步延迟、测试更直白。被否：细胞功能段（传感器 64 射线、构造器、变异、攻击、记忆等）成本远高于物理段，乘 6 不可接受；ALIEN 以 `TIMESTEPS_PER_CELL_FUNCTION=6` 换取实时规模，代价是细胞动作以 6 tick 为离散步（`NeuronProcessor.cuh:101-111`、`CellProcessor.cuh:293-310` 的 `tick%60`）。
- **持久内核（persistent kernel）一次启动跑完多步** — 最强论据：彻底消除启动与同步开销，可跨步融合。被否：ALIEN 不在仓库中实现该方案；从现有代码看，每步需要与主机交换参数/统计/编辑指令并支持暂停/单步/预览切换（`SimulationCudaFacade.cu:928-969`、`EngineWorker.cpp:399-433`），持久内核会让这些交互复杂化；单步同步 + 图缓存已满足需求。

## Consequences

- **收益**：稳态每步仅一次图启动；分频把昂贵细胞逻辑摊薄 6 倍；同一套 `launchTimestepKernels` 既可用于捕获也可用于 debug，避免两份内核清单；预览图复用同一函数并可按 `detailSimulation` 裁剪。
- **代价与已知上限**：图内内核数量与顺序必须只依赖 `CudaGraphConfig`，任何按运行时数据决定的内核都无法入图（因此 GC 被排除，产生每步同步）；参数变化会清空缓存并重捕获（频繁拖滑块改物理参数有额外成本，`prepareForSimulationParametersChanges`）；分频带来可观察的“6 步节奏”与 100 步头部更新延迟，传感器/攻击的时序需按此理解（`SimulationKernelsService.cu:122-149` 的注释 `Sensor must run before attackers`）；`cudaStreamSynchronize` 使单步无法流水。**重访信号**：若单步中主机同步占比显著（需 `KernelProfiler` 数据），应把 GC 改为设备工作队列/条件图，或把每 10 步的主机工作减少。
- **迁移到自研**：CPU 版等价物是“分频系统表 + 预构建的管线变体（按 phase/flags 索引）”；把“每 tick 变化的内核集合”视为设计异味；调试开关要能绕过优化路径以便逐系统计时。
