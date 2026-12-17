# Agent Note: GPU 集成测试基座、对拍测试与“覆盖守护”测试

Status: implemented

## Problem

模拟器的核心逻辑几乎全在 CUDA 内核里：物理、神经网络、构造、变异、基因图清理、能量、传感器、GC。这些逻辑有两个特殊测试难点：一是需要真实 GPU（`AGENTS.md` 写明 NVIDIA CUDA GPU 必需，`EngineTests.exe` 需 GPU 且约 150 秒）；二是同一规则常有两套实现（GPU 内核与 CPU 编辑器服务），且细胞类型/变异类型会持续增加，容易漏测。若测试只做“能编译/能跑”，回归会藏在大规模并行与随机变异里。

## Decision

- **全局单 Facade 的集成测试基座**：`IntegrationTestFramework`（`source/Engine/Impl/Tests/IntegrationTestFramework.h:17-59`、`IntegrationTestFramework.cpp:17-53`）在 `_globalContext` 里复用同一个 `_SimulationFacadeImpl`：若请求的 `worldSize` 与当前不同则 `closeSimulation()` + `newSimulation(0, worldSize, _parameters)`，否则 `clear()` + 重置预览数据/时间戳并重设参数；默认关闭 `radiationType1_strength`（`:40-52`）；提供 `getEnergy(ContentDesc)` 汇总所有账本能量（usable/raw/reserved/Depot/自由细胞/固体/流体/粒子，`:56-83`）用于能量守恒类断言，以及近似比较 `approxCompare*`（`.h:28-42`）。
- **测试数据来自 Desc**：测试先用 CPU 侧 `DescTestDataFactory` 构造 `ContentDesc`，经 Facade 注入 GPU；断言通过 `getSimulationData()` 读回 Desc 后比较——与生产路径一致（三层模型使无 GPU 的纯数据测试也可行：`BaseTests`、`DataTests`、`EngineInterfaceTests` 在 `AGENTS.md` 中标 <1s）。
- **测试内核显式暴露**：Facade 提供 `testOnly_mutate/voidUnreachableNodes/removeUnusedGenes/removeGeneCycles/limitGenesWithSeparation/createConnection/createConnectionWithAbsAngle/cleanupAfterTimestep/cleanupAfterDataManipulation/resizeArrays/isDataValid/calcTimestepWithCellFunctions/calcTimestepWithCellFunctionsForPreview/zeroTransferData/syncNumberGenerator`（`source/Engine/Interface/SimulationFacade.h`、`EngineWorker.cpp:514-608`），由 `TestKernels.cu` 的 8 个内核实现（`source/Engine/Impl/Kernels/TestKernels.cu:8-360`）；每个 `testOnly_*` 后基本都 `syncAndCheck()` 并 `resizeArraysIfNecessary()`（`SimulationCudaFacade.cu:628-734`）。
- **对拍测试（CPU vs GPU）**：CPU 侧存在 `CpuGeneGraphProcessor`（`source/Data/CpuGeneGraphProcessor.*`），GPU 侧是 `GeneGraphProcessor.cuh`，测试套件包含 `GeneGraphProcessorParityTests.cpp`（`source/Engine/Impl/Tests/`），以同一输入比较两边结果。
- **覆盖守护测试**：测试文件包含 `CellTypeMutationCoverageGuard.cpp`（命名即表明用途：确保每种细胞类型都被变异路径覆盖）、`CellTypeMutationTests.cpp`、`CellTypeModeMutationTests.cpp`、`NeuronMutationTests.cpp`、`ConnectionMutationTests.cpp`、`AccumulatedMutationTests.cpp`、`MetaMutationTests.cpp` 等（`source/Engine/Impl/Tests/`，`Engine/Impl/Tests` 约 659 个 `TEST/TEST_F`）。
- **分层的测试清单与耗时**：`AGENTS.md` 列出 `BaseTests/DataTests/EngineInterfaceTests/McpToolsTests/NetworkTests/PersisterTests/VideoTests`（均 <1–2s）与 `EngineTests`（约 150s，需要 GPU，不可取消）；并提醒“结构体/常量内存/内核 `.cuh` 改动需 clean rebuild，否则陈旧内核残留会让弱测试误通过”。
- **Debug 模式便于定位**：`EngineTests.exe -d --gtest_filter=Suite.Test` 逐核同步并写 `KernelProfiler`/`KernelTracer`；`GlobalSettings::setDebugMode(true)` 触发 profiler 初始化（`EngineWorker.cpp:307-319`、`SimulationKernelsService.cu:209-212`）。

## Alternatives considered

- **只做 CPU 模拟的单元测试，GPU 仅做冒烟测试** — 最强论据：快、无需 GPU、CI 友好（Linux 无显卡环境也能跑）。被否（部分保留）：核心逻辑（物理/神经/构造/变异/GC）只存在于 CUDA；ALIEN 把无 GPU 的测试留给 Base/Data/EngineInterface/McpTools/Network/Persister/Video 套件，GPU 逻辑另建 `EngineTests` 并在 `AGENTS.md` 中要求 GPU 环境执行。
- **每次测试都 `newSimulation`（不共享 Facade）** — 最强论据：测试间完全隔离，无状态泄漏。被否：`newSimulation` 会新建 GPU 线程并重建 `SimulationData`（含 1<<25 随机表 ~134MB 与随机表主机生成，`SimulationData.cu:28-29`、`SimulationFacadeImpl.cpp:24-44`），数百测试会非常慢；框架改为按 `worldSize` 复用、仅 `clear()` + 重置时间戳/预览/参数（`IntegrationTestFramework.cpp:30-53`）。
- **对拍测试只保留 GPU 实现、CPU 实现仅用于编辑器** — 最强论据：减少维护两套算法的成本。被否：编辑器预览与基因组校验需要无模拟运行的 CPU 计算；且两套实现漂移会直接表现为“编辑器能造、模拟造坏”；ALIEN 保留两者并用对拍测试约束。

## Consequences

- **收益**：659 个 GPU 集成测试把物理/神经/构造/变异/GC 的行为固定下来；`getEnergy` 与“能量守恒”测试把四本账模型钉住；CPU/GPU 对拍保护基因图清理；覆盖守护让新增细胞类型不会漏掉变异路径；共享 Facade + `clear()` 让整套 GPU 测试可压在约 150 秒内。
- **代价与已知上限**：需要 NVIDIA（或 AMD）GPU 与 Vulkan，CI 覆盖不完整（`AGENTS.md` 提供的 Linux 无头环境只跑各测试二进制，不跑 GUI）；全局单 Facade 是测试间共享状态，测试必须自己 `clear()` 干净（框架帮做一部分）；测试通过 `getSimulationData()` 读回整个世界，大用例成本高；未覆盖的隐患正是本次发现的“静默丢/循环 `return`”这类——说明行为测试对罕见条件仍不足；结构体/内核头改动若无 clean rebuild 会产生“假绿”。**重访信号**：新增非确定性随机或变更 RNG 后，所有依赖具体数值的测试需要重审；若测试时长显著增长，应把世界尺寸与参数覆盖拆小（框架已按 `worldSize` 重建）。
- **迁移到自研**：借鉴三件事——①“描述层构造用例 + 运行后读回比较”的集成测试风格；② 对双实现（GPU/CPU、运行时/编辑器）写对拍测试；③ 用“覆盖守护测试”把‘新增枚举值必须补某条路径’变成可执行约束。
