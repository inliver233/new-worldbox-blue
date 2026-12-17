# Agent Note: 最值得抄的架构决策：Desc / TO / GPU 三层数据模型与稳定 ID

Status: implemented

## Problem

模拟器同时被四类“外部世界”操作：存档/读档、编辑器与剪贴板、内置 MCP 工具（AI 代理）、云端上传/下载。如果这些入口直接读写 GPU 端对象（指针图、约 500 字节的 `Object`、堆内 `NeuralNet`/`Creature`/`Genome`），那么任何一次内核布局重构、GC 压缩或新增字段都会破坏四类入口；反之，如果为了外部稳定而在 GPU 端保留“对外布局”，又会牺牲并行与缓存优化空间。ALIEN 在 5.0 大版本里重写了基因组模型（Gene/Node）与细胞类型体系（Constructor 不再是细胞类型），需要一种让“外部契约”与“运行时表示”解耦的边界（`RELEASE-NOTES.md` 5.0.0-beta.0）。

## Decision

项目以三类表示划分所有权，并在唯一入口处做双向转换：

- **`*Desc`（外部权威、纯值、可序列化）**：`ContentDesc{_objects, _energies, _creatures, _genomes, _spawningPoints}` 与 `SimulationDesc{_statistics, _realTime, _zoom, _center, _worldSize, _simulationParameters, _timestep, _mainData}` 定义在 `source/Data/Descs.h` 与 `source/Engine/Interface/SimulationFacade.h` 外围；连接以 `ConnectionDesc{objectId, distance, angleFromPrevious}` 表达（`source/Data/Descs.h:18-24`）；所有外部接口（GUI 编辑器、`McpTools` 工具、`Persister` 存档、云上传）只操作 Desc。
- **`*TO`（扁平传输层）**：`TOs` 含 `objects/energyParticles/spawningPoints/creatures/genomes/genes/nodes/heap` 指针数组与容量计数（`source/Engine/Impl/Kernels/TOs.cuh:545-561`）；连接在 TO 中以数组索引表示，读回后用 `cudaResolveConnections` 把索引还原成对象 id（`source/Engine/Impl/Kernels/DataAccessKernels.cu:1022-1034`）；容量由 `cudaEstimateCapacityNeededForTO_step1/step2` 预扫描（`:1240-1336`）与 `cudaEstimateCapacityNeededForGpu`（`:1338-1388`）估算。
- **GPU 运行时层**：`SimulationData` 持有 `Entities{Array<Object*>, Array<Energy*>, Array<SpawningPoint*>, Heap}`、网格与临时队列（`source/Engine/Impl/Kernels/SimulationData.cuh:19-67`）；对象本体在堆上，GC 压缩只搬堆内内存并重映射指针（`source/Engine/Impl/Kernels/GarbageCollectorKernels.cu:15-57,186-322`），不改 `Object::id`。
- **双向转换**：CPU 侧 `DescConverterService`（`source/Engine/Impl/DescConverterService.cpp`，1,791 行）负责 Desc↔TO；GPU 侧 `EntityFactory`（`source/Engine/Impl/Kernels/EntityFactory.cuh`）与 `DataAccessKernels` 负责 TO↔Runtime。入口方法为 `EngineWorker::addAndSelectSimulationData`/`setSimulationData`/`getSimulationData`/`getSelectedSimulationData`/`getInspectedSimulationData`/`getPreviewData`（`source/Engine/Impl/EngineWorker.cpp:90-161`）。
- **稳定 ID**：实体 ID 由设备端 `CudaNumberGenerator::createEntityId`（64 位原子加，`source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104`）发放；主机侧注入前 `NumberGenerator::adaptMaxIds` 抬升计数器避免复用（`source/Engine/Impl/EngineWorker.cpp:140-141`、`:152-154` 对 `hasUniqueIds()` 的校验）；读回后的 Desc 永久以 id 互相引用。
- **容量安全**：注入前 `estimateCapacityNeededForGpu` → `resizeArraysIfNecessary`（`source/Engine/Impl/SimulationCudaFacade.cu:261-262,276-277`），必要时走 GC 拷贝管线扩容（`:971-1001`）。

## Alternatives considered

- **以 GPU 运行时结构为唯一数据模型，直接暴露给外部并做快照序列化** — 最强论据：少一层转换，零拷贝、实现短，早期游戏引擎常这样做。被否：外部契约会被内存布局绑死；`Object` 内嵌约 500 字节大 union 与裸设备指针，无法跨版本、无法在无 GPU 的测试/编辑器里构造；ALIEN 5.0 重写基因组与细胞类型的事实证明运行时布局会大幅演进，需要一层稳定契约吸收变动。
- **以 JSON/文本描述作为内部运行时状态** — 最强论据：调试、版本控制、Mod 友好、跨语言。被否：实体内存量级 10^5 且每 6 tick 全量反射/解析不现实；ALIEN 把 JSON 仅用于 `.settings.json`（`SerializerService.cpp:2274-2286`）与向 AI 提供工具结果，内部仍走二进制 Desc/TO。
- **仅用“ID + 类型标签”让外部按需查询，不做整包 Desc 转换** — 最强论据：对局部编辑（改一个细胞）最省。被否：存档、编辑器预览、云上传需要整世界快照；ALIEN 以整包为主，局部修改另设 `changeCell/changeParticle/changeSpawningPoint` 走 TO 单条注入（`source/Engine/Interface/SimulationFacade.h` 的 `change*` 方法）。

## Consequences

- **收益**：外部四类入口共享同一契约；5.0 大改内部表示时存档/工具/编辑器的改动集中在转换层；测试可在无 GPU 下用 Desc 构造用例（`source/Engine/Interface/TestData/DescTestDataFactory.cpp`）；AI 工具（76 个）无需理解内核细节。
- **代价与已知上限**：每次整包读回/注入是 O(N) 的转换与拷贝，保存 259K 对象世界还要叠加 `getSimulationData()` 的 GPU 读回与容量估算扫描（`source/Engine/Impl/Kernels/DataAccessKernels.cu:1240-1336`）；GPU 堆与 Desc 两份内存并存；新增字段/类型必须同时改 Desc、TO、DescConverter、EntityFactory（Q3 清单中约 4 个文件），漏改会静默丢字段。**重访信号**：若出现“高频局部更新”（例如每 tick 通过 Desc 同步成千上万实体），应把该路径改为专用 TO 增量接口，而不是继续扩 `change*` 单条接口。
- **迁移到自研**：把 Desc（外部契约+存档+API）、Transfer（扁平/批量）、Runtime（SoA/句柄）三层和“对外只用稳定 id”作为硬规则；先写 Converter 与 ID 唯一性校验，再写内核。
