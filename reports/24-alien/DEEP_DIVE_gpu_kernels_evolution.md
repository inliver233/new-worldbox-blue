# ALIEN 二次深挖：GPU 模拟内核、演化机制与渲染互操作

> **仓库**：`repos/24-alien`（ALIEN — Artificial Life Environment，C++23 + CUDA/HIP + Vulkan 1.3/GLSL + ImGui），检出 commit `e3b95be`。
> **定位**：对 `reports/24-alien/REPORT.md` 的子系统级追加深挖，不重复其整体介绍。本文所有 `路径:行号` 均为仓库内相对路径；`[推断]` 表示据代码结构推得、未经运行验证的结论。
> **覆盖面**：GPU 数据布局与内存模型、核心 CUDA kernel 细节、演化机制、调度/性能、CUDA-Vulkan 互操作、关键字段表、可迁移设计原则与避坑清单。文中数字与公式均直接抄自源码；文档/README 的宣称单独标注来处。

---

## 0. 命名校正：提示词符号与 ALIEN 实际符号的映射

提示词里的若干类型名在 ALIEN 仓库中**并不存在**（对 `source/` 全文检索无同名定义）。先做映射，避免按名索骥走偏：

| 提示词名称 | ALIEN 实际对应物 | 锚点 |
|---|---|---|
| `GpuSimulationData` | `SimulationData`（整体按值放进 `__constant__` 的 `cudaSimulationData`，kernel 以 `const SimulationData&` 或 `SimulationData&` 接收） | `source/Engine/Impl/Kernels/SimulationData.cuh:19-67`、`source/Engine/Impl/Kernels/ConstantMemory.cuh:5-8` |
| `GpuSettings` | `SettingsForSimulation { worldSizeX; worldSizeY; SimulationParameters simulationParameters; KernelLaunchSettings kernelLaunchSettings; }` | `source/Engine/Interface/SettingsForSimulation.h:7-13` |
| 常量内存设置 | `SimulationParameters`（默认值见 `source/Data/SimulationParameters.h`），经 `cudaMemcpyToSymbol` 写入 `cudaSimulationParameters` | `SimulationParameters.h:52-211`、`ConstantMemory.cu:3` |
| `EngineGpuKernels` | `SimulationKernelsService`（编排/图缓存）+ `SimulationKernels.cu`（57 个 `__global__` 入口）+ `Kernels/*Processor*.cuh`（约 22 个设备端处理器） | `source/Engine/Impl/SimulationKernelsService.cu:83-233`、`source/Engine/Impl/Kernels/SimulationKernels.cu` |
| `Neuron` / `Synapse` | **无独立节点/突触对象**：每个细胞自带 `NeuralNet`（12×16 个 int8 权重 + 偏置 + 激活函数 + 6 个连接权重）与 `NeuralActivity`；细胞间“突触权重”即 `connectionWeights[6]` | `source/Engine/Impl/Kernels/Entities.cuh:53-59`、`:424-428` |
| 基因→网络构造 | 基因组 `Node.neuralNetwork`（`NeuralNetGenome`）在 `EntityFactory::createCellFromNode` 中拷入运行时 `NeuralNet` | `source/Engine/Impl/Kernels/EntityFactory.cuh:919-1017` |
| 对象数组 | `Entities { Array<Object*> objects; Array<Energy*> energies; Array<SpawningPoint*> spawningPoints; Heap heap; }` | `source/Engine/Impl/Kernels/Entities.cuh:876-888` |

另有两个“**确实没有**”必须在开头说明（均经 `source/` 全文 grep 验证为 0 命中）：

- **无 pinned memory、无异步拷贝、无多流、无 event**：`cudaHostAlloc`、`cudaHostRegister`、`cudaMallocHost`、`cudaMemcpyAsync`、`cudaEventCreate`、`cudaStreamWaitEvent`、`cudaStreamCreateWithFlags`、`cudaLaunchCooperativeKernel` 全部不存在。主机↔设备全部是同步 `cudaMemcpy`（`source/Engine/Impl/Kernels/Base.cuh:341-365`）；整个引擎只有一个自建 `cudaStream_t _stream`（`SimulationKernelsService.cu:23`），用于模拟步的 CUDA Graph 启动与预览。
- **无多 GPU 分片**：引擎只挑一块 GPU（按设备 UUID 匹配 Vulkan 设备，§5.2），没有多 GPU/peer 访问代码。

`KernelLaunchSettings` 仅两个字段：`numBlocks = 16384`、`fluidWarpsPerBlock = 1`（`source/Engine/Interface/KernelLaunchSettings.h:3-10`）。

---

## 1. GPU 数据布局与内存模型

### 1.1 三层数据模型

ALIEN 的数据在三种形态间转换，边界清晰：

1. **Desc 层（主机、可持久化/可编辑）**：`GenomeDesc/GeneDesc/NodeDesc`（`source/Data/GenomeDesc.h`）、`WorldDesc`、`SimulationParametersDesc` 等，GUI 只改这里。
2. **TO 层（Transfer Object，扁平交换协议）**：`TOs`（`source/Engine/Impl/Kernels/TOs.cuh:545-567`）由 8 个扁平数组 + 计数器组成：`objects / energyParticles / spawningPoints / creatures / genomes / genes / nodes / heap`，外加各 `num*`、`capacities`。记录类型：`ObjectTO`（`:464-486`）、`CellTO`（`:416-454`）、`CreatureTO`（`:488-509`）、`SpawningPointTO`（`:518-543`）、`EnergyTO`（`:14-23`）。TO 内一律用**索引**（连接存 `objectIndex`，细胞/生物存 `creatureIndex/genomeIndex`），因此整段可 `memcpy`。
3. **GPU 运行时层（设备常驻）**：`SimulationData` + `Entities` + `Heap` + 三个空间网格 + 预计算数据。

Desc↔TO 由 `DescConverterService`（`source/Engine/Impl/DescConverterService.cpp`，约 1790 行）完成；TO↔GPU 由 `DataAccessKernels`（`DataAccessKernels.cu`）与 `DataAccessKernelsService.cu` 完成。因为 TO 是唯一序列化面，存档、暂停快照/时间回溯（`TemporalControlService` 保存最近 20 步 TO，`source/Engine/Interface/TemporalControlService.h:17-18`）和“预览世界”都复用同一条路径。

### 1.2 `SimulationData`（实际上的“GpuSimulationData”）字段表

`source/Engine/Impl/Kernels/SimulationData.cuh:19-67`。该结构按值拷入 constant memory，因此成员全部是设备指针/句柄：

| 字段 | 类型 | 作用 |
|---|---|---|
| `timestep` | `uint64_t*` | 设备端步数；`incTimestep` kernel 更新 |
| `world` | `WorldGeometry` | 世界尺寸、环形坐标 wrap、半径上限 |
| `objectGrid` | `ObjectGrid` | 物体空间网格（§2.11） |
| `energyParticleGrid` | `EnergyParticleGrid` | 每整数格 1 个能量粒子的粗网格 |
| `solidGrid` | `SolidGrid` | 固体位图（OccupancyGrid）+ 最大连接半径 |
| `entities` / `tempEntities` | `Entities` | 当前实体 + 扩容用双缓冲 |
| `externalEnergy` | `double*` | 外部能量池（生成种子/构建器按需取用） |
| `numConstructorsNeedingEnergyByColor[10]`、`externalEnergyInflowPerConstructorByColor[10]` | 设备数组 | 每色构建器能量需求与分配 |
| `numSpawnedSeedsNeedingEnergyByColor[10]`、`externalEnergyInflowPerSpawnedSeedByColor[10]` | 设备数组 | 每色种子能量需求与分配 |
| `preprocessedSimulationData` | `PreprocessedSimulationData` | 密度网格 + 活跃辐射源（`PreprocessedSimulationData.cuh`） |
| `processMemory` | `Heap` | 临时/辅助分配区 |
| `structuralOperations` | `UnmanagedArray<StructuralOperation>` | 延迟结构操作队列 |
| `cellTypeOperations[CellType_Count]` | `UnmanagedArray<CellTypeOperation>` | 按细胞类型分桶的细胞函数任务队列 |
| `energyParticlesNearSolids` | `UnmanagedArray<int>` | 靠近固体的粒子索引队列 |
| `mutatedGenomes` | `UnmanagedArray<Genome*>` | 本轮发生变异的基因组，供基因图清理 kernel 使用 |
| `primaryNumberGen` | `CudaNumberGenerator` | 主随机表，`1<<25` 个 int（约 134MB，`SimulationData.cu:28`） |
| `secondaryNumberGen` | `CudaNumberGenerator` | 次随机表，`1<<20` 个 int（约 4MB，`SimulationData.cu:29`） |

初始化顺序（`SimulationData.cu:4-37`）：初始化实体、两套网格与预计算数据 → 分配并清零 `externalEnergy` 与四组每色能量数组 → 初始化 `processMemory`、两块随机表 → 初始化 5 个 `UnmanagedArray`（结构操作/每类型操作/变异基因组/近固体粒子）。

**设备驻留头（device-resident headers）**：`Array<T>` 的容量、长度、原始长度和基址指针**全部放在设备内存**：

```
uint64_t* _capacity; uint64_t* _numEntries; uint64_t* _numOrigEntries; T** _data;   // Array.cuh:20-25
```

设备端多一次解引用（`getArray()` 返回 `*_data`，`Array.cuh:78`），换来两条关键性质：
1. kernel 内部可以直接 `atomicAdd(_numEntries)` 追加元素，无需把计数回传主机；
2. **扩容只改写设备端指针值**，`SimulationData` 中嵌入的 `Array<>` 结构体本身地址不变，已捕获的 `cudaGraphExec_t` 无需重捕获。`swapContent` 同样在设备端交换值（`Array.cuh:126-131`）。

主机侧读取容量/长度是阻塞 D2H：`getCapacity_host/getNumEntries_host/shouldResize_host`（`Array.cuh:96-114`），只出现在每 10 tick 的扩容检查、统计与序列化中，不在每 tick 热路径。
`Array` 溢出时 `getSubArray/getNewElement` 直接 `printf + ABORT()`（`__trap()`，`Array.cuh:139-162`、`Macros.cuh:85-90`）；`UnmanagedArray` 的 `tryAddEntry/tryGetEntries` 失败返回 `-1`（`Array.cuh:259-280`），需要调用方自行处理——这里埋了若干“静默丢弃”问题（§8）。

增长常量：`ArrayFillPercentage = 0.5`、`ArrayResizePercentage = 3.0`（`Array.cuh:12-13`）。

### 1.3 `Entities`、`Heap` 与指针数组

- `Entities` 存**指针数组**（`Object*`、`Energy*`、`SpawningPoint*`），对象本体全部在 `Heap`（`Array<uint8_t>` 子类）中 bump 分配。遍历多一跳，但 GC 只需搬堆内对象并重算指针数组；删除只需把指针槽置空。
- `Heap::getTypedSubArray<T>(n)` 按 `GpuMemoryAlignmentBytes = 32` 对齐（`Array.cuh:172-201`、`Constants.cuh:3`）；`atType<T>(byteOffset)` 直接按偏移取对象（`Array.cuh:112-121`），TO 解析连接即用此。
  - 其对位公式为 `size = size + 32 - (size % 32)`（`Array.cuh:98-99`、`:107-108`）：当 `size` 已是 32 倍数时会**多算 32 字节**。不破坏正确性，只浪费堆空间 [推断]。
- `TempValue` 是 8 字节 union（`uint64_t / uint32_float / float2`，`Entities.cuh:435-440`），被不同子系统分时复用：物理受力累加、GC 写新偏移、TO 导出写临时索引、渲染提取写提取序号。

### 1.4 核心实体字段表

#### 1.4.1 `Object`（`Entities.cuh:664-791`，`struct alignas(32)`）
源码注释称约 500 字节（旁证见 `Entities.cuh:832` 对 `LightObject` 的注释“avoids touching the full ~500-byte Object”）；`static_assert(alignof(Object) <= GpuMemoryAlignmentBytes)` 在 `:792`。成员按缓存优化顺序排列：

| 字段 | 类型 | 含义 |
|---|---|---|
| `pos`, `vel` | `float2` | 位置/速度（环形世界） |
| `density` | `float` | SPH 密度（上一步结果） |
| `type` | `ObjectType` | `Cell / Fluid / Solid / FreeCell` 共 4 种（`CellTypeConstants.h`） |
| `stiffness` | `float` | 连接刚度，基因可调 0.05–1.0 |
| `numConnections` | `uint8_t` | 0..6（`MAX_OBJECT_CONNECTIONS = 6`，`EngineConstants.h:7`） |
| `color` | `uint8_t` | 0..9（`MAX_COLORS = 10`，`EngineConstants.h:14`） |
| `selected` | `uint8_t` | 0 未选 / 1 选中 / 2 簇选中 |
| `flags` | `uint8_t` | bit0 `isStatic`，bit1 `detached`，bit2 `sticky` |
| `tempValue1`, `tempValue2` | `TempValue` | 临时/复用的 8 字节槽 |
| `locked` | `int` | 忙等自旋锁（`getLock/tryLock/releaseLock`，`:764-784`） |
| `id` | `uint64_t` | 稳定实体 ID |
| `connections[6]` | `ObjectConnection{Object* object; float distance; float angleFromPrevious;}`（`:46-51`） | 邻接表；`angleFromPrevious` 保存相对前一连接的夹角 |
| `typeData` | `ObjectTypeData` union（Solid/Fluid/FreeCell/Cell） | 按类型的特化数据 |

行为要点：
- `getConnectionIndex()` 找不到时返回 `0` 而非 -1（`:698-707`）；有意的“温和失败”，但调用方若把 0 当命中会操作错误连接 [推断]。
- `getConnection(i)` 用 `(index + numConnections) % numConnections` 做循环取模（`:714-716`），因此角度/邻接计算不需要边界分支。
- `getEnergy()` 对四种类型分别取能量（`:729-743`）。

#### 1.4.2 `Cell`（`Entities.cuh:564-653`）

| 分组 | 字段 | 说明 |
|---|---|---|
| 能量 | `usableEnergy`, `rawEnergy` | 可用能量 / 原始（食物）能量 |
| 几何/构造 | `frontAngle`, `age`, `cellState`, `activationTime`, `concatenationIndex`, `nodeIndex`, `geneIndex`, `constructionId`, `branchIndex` | `cellState` 5 态：Ready / BeingActivated / UnderConstruction / Dying / InstantDying（`CellTypeConstants.h:88-96`） |
| 更新协议 | `headUpdateId`, `lastUpdate`, `headCell`, `constructorAvailable` | 头细胞更新与“落后过多则死亡”的看门狗 |
| 渲染位域 | `foodColor:4`, `foodColorShare:4`, `foodShare`, `renderedActivity`, `renderedTimestep(u16)`, `renderedDigestion`, `renderedStomach` | 利用填充字节，无锁写入，供渲染提取（§5.4） |
| 类型/网络 | `cellType`, `creature*`, `neuralNetwork*`, `neuralActivity`, `futureNeuralActivity` | `cellType` 14 种（含 Base 与 Void）；`NeuralActivity` 为 8 标准信号 + 4 记忆 |
| 事件 | `event`, `eventCounter`, `highlightIntensity`, `eventPos` | 如 `Attacked`、`ConstructorSuccess` 等 |
| 特化 | `cellTypeData`（32 字节 union，`static_assert` `:422`） | Base/Depot/Sensor/Generator/Attacker/Injector/Muscle/Defender/Reconnector/Detonator/Digestor/Memory/Communicator/Void |
| 可选 | `constructor` | 构建器状态（有 `constructorAvailable` 才有效） |

- `getEnergy()` = `usableEnergy + rawEnergy`，若 `constructorAvailable` 则加 `constructor.reservedEnergy`，若为 Depot 再加 `storedUsableEnergy`（`:608-622`）。
- `getRenderedActivityTarget()`：被攻击（`Attacked` 且计数 >0）时直接 255，否则取 `signals[0]` 正半轴映射 0..255；`getRenderedDigestionTarget()`：仅有 `Attacked` 事件时按 `eventCounter*255/AttackedEventDuration` 衰减（`:620-636`）。渲染层只消费这些已写好的字节，不参与模拟判断。

#### 1.4.3 `NeuralNet` / `NeuralActivity`（`Entities.cuh:53-59`、`:424-428`）

```cpp
struct __align__(16) NeuralNet {
    NeuralNetWeight weights[NEURAL_NET_OUTPUTS * NEURAL_NET_INPUTS]; // 12*16 int8，scale=32.0（NeuralNetWeight.h:42）
    float biases[NEURAL_NET_OUTPUTS];          // 12
    ActivationFunction activationFunctions[12];
    float connectionWeights[MAX_OBJECT_CONNECTIONS]; // 6
};
struct __align__(16) NeuralActivity { float signals[STANDARD_NEURONS_PER_CELL]; float memory[MEMORY_NEURONS_PER_CELL]; }; // 8 + 4
```

常量（`EngineConstants.h:8-13`）：`STANDARD_NEURONS=8`、`MEMORY_NEURONS=4`、`TELEMETRY=4`、`NEURAL_NET_INPUTS=16`、`NEURAL_NET_OUTPUTS=12`。因此输入 16 维 = 8 邻居信号 + 4 自身记忆 + 4 遥测；输出 12 维 = 8 信号 + 4 记忆。整张权重点积仅 192 字节，`__align__(16)` 便于向量化/共享内存拷贝 [推断]。

#### 1.4.4 `LightObject`（`Entities.cuh:832-874`，`static_assert(sizeof == 40)`）
邻居扫描的 40 字节镜像：`pos, vel, density, type, self, nextObjectIndex, numConnections, flags`。`ObjectGrid::set_block` 在插入时用 `initFrom(Object*)` 填充（`ObjectGrid.cuh:38-73`）。SPH 热循环因此顺序读取 40 字节记录，而不是随机追逐约 500 字节的 `Object`，这是 ALIEN 最关键的内存带宽优化。

#### 1.4.5 `Creature`（`Entities.cuh:448-524`）

`id, ancestorId, generation, numCells, genome*, mutationState, lineageId, accumulatedMutations, accumulatedMutationsInLineage, headUpdateId, nextConstructionId, creatureState, externalEnergyInflowCellId, creatureIndex, detectedBy*, numDetectedBy, detectedByCapacity, locked, genomeColorBitset`。
- `genomeColorBitset` 在基因组每次替换后重算（`:539-549`），用于 O(1) 的颜色匹配过滤（传感器/攻击）。
- `detectedBy` 为动态数组（`SensorDetection`），传感器 `registerDetection` 在自旋锁内倍增扩容（`SensorProcessor.cuh:523-549`）。
- `creatureIndex` 是 TO 导出/GC 去重哨兵；`getLock()` 为 `atomicExch` 自旋（`:512-523`）。

#### 1.4.6 `Energy` 与 `SpawningPoint`
- `Energy`（`Entities.cuh:15-44`）：`id, pos, vel, color, energy, lastAbsorbedObject, selected, locked`（`tryLock/releaseLock`，原子交换 + `__threadfence`）。
- `SpawningPoint`（`Entities.cuh:801-829`）：位置/速度、`color`、`mode`（Fixed/Collecting）、`separation`、`interval`、`numConcatenations`、`autoTriggerInterval`、`restrictToColors`、`maxNumGenomes/numGenomes/genomesCapacity/genomes*`、`radius`、`timestepsSinceSpawn`、`uptakeCandidate`（高 32 位随机键 + 低 32 位细胞索引）、`hasSeed`、`newIndex`（GC 重映射）。

#### 1.4.7 基因组结构（`Genome.cuh:312-496`）
- `Genome`：`id, name, numGenes, genes*, frontAngle, resistanceToInjection, applyMetaMutations, mutationRates, genomeIndex`。
- `Gene`：`name, shape`（8 种形状）、`stiffness`、`connectionDistance`、`homogeneousCellType`、`numNodes, nodes*`、`transitiveNumCells`。
- `Node`：`referenceAngle, color, restartConstruction, neuralNetwork`（`NeuralNetGenome`：192 int8 权重 + 12 偏置 + 12 激活函数 + 6 连接权重）、`cellType, cellTypeData, constructorAvailable, constructor`。
- `MutationRates`（`:457-480`）：约 26/27 个率值，覆盖神经元、连接、细胞类型属性、几何、构造器，多个率有“节点概率/基因概率”两个变体。

### 1.5 ID 分配、回收与空洞

- **统一计数器**：`Ids { uint64_t entityId; uint32_t lineageId; }`（`source/Base/Ids.h:5-9`），注释明确：cells、particles、creatures、genomes 共用一个 64 位计数器。
- **设备端分配**：`CudaNumberGenerator::createEntityId()` = `alienAtomicAdd64`（`CudaNumberGenerator.cuh:104`），`createLineageId()`（`:105`）。调用集中在 `EntityFactory`：`createSpawnedSeed`（`EntityFactory.cuh:742` 附近）、`createEnergy`（`:838`）、`createFreeCell`（`:855`）、`createCellFromNode`（`:942`）。
- **永不回收**：删除只置空指针，不把 ID 放回池。这保证 `ancestorId`、`lastAbsorbedObject`、谱系统计等引用不会撞上“复用了旧号的新实体”。64 位空间实际上永不回绕 [推断]。
- **加载适配**：从 TO 恢复后，`cudaAdaptNumberGenerator`（`DataAccessKernels.cu:1165-1213`）扫描 TO 中全部对象/粒子/生物/基因组 ID 做 `atomicMax`，回写设备计数器；主机 `NumberGenerator::adaptMaxIds`（`EngineWorker.cpp:140-143`）同步主机镜像。`SimulationCudaFacade` 装载前用 `hasUniqueIds()` 校验（`EngineWorker.cpp:152`）。
- **空洞**：删除留下的 `nullptr` 由每 tick 的 GC 指针压缩填平（§1.6）。堆内对象不原地删除，堆的“空洞”由条件整堆压缩处理。

### 1.6 删除与 GC：每 tick 指针压缩 + 条件整堆压缩

**删除入口**：
- 模拟内部统一 `scheduleDeleteObject`（`ObjectConnectionProcessor.cuh:116-128`）：入队 `structuralOperations`，`creature->numCells--`；随后 `processDeleteObjectOperations`（`:196-212`）用 `atomicExch` 置空指针，并按 `object->getEnergy()` **生成一个能量粒子**（死亡物质回流 [推断]：能量不凭空消失）。
- 编辑器：`cudaRemoveSelectedEntities`（`EditKernels.cu:111-143`）直接置空。

**每 tick GC**：`GarbageCollectorKernelsService::cleanupAfterTimestep`（`GarbageCollectorKernelsService.cu:16-44`）：

1. `cudaCleanupGrids`：清三个网格的 `_mapHead` 等（`CleanupGrids` 还通过 `_mapEntries` 复位 `ObjectGrid/SolidGrid/EnergyParticleGrid` 的格头）。
2. 保存指针数组的原始长度。
3. `cudaCleanupPointerArray<T>`（`GarbageCollectorKernels.cuh:29-64`）：每 block 在 shared 里计数，对非空指针 `atomicAdd` 写入新数组；block 0 最后用 `newEntityArray.getSubArray(numEntities)` 把新数组长度设为有效数。
4. `cudaSwapPointerArrays`（`GarbageCollectorKernels.cu:109-118`）：在设备端交换新旧数组内容。
5. `cudaCheckIfCleanupIsNecessary`（`GC.cu:315-322`）：**只有堆使用量 > 容量 × 0.5** 才返回 true（与 `ArrayFillPercentage=0.5` 一致）。
6. 主机 `cudaDeviceSynchronize()`（`GarbageCollectorKernelsService.cu:28`）+ `copyToHost(_cudaBool)`（`:29`）——**每 tick 一次阻塞同步点**。
7. 条件整堆压缩（14 个 kernel）：`cudaPrepareHeap` → `cudaCleanupParticles` → `cudaCleanupSpawningPoints` → `cudaPrepareCleanupCreaturesAndGenomes` → `cudaCleanupGenomesStep1/Step2` → `cudaCleanupCreaturesStep1/Step2` → `cudaCleanupCellsStep1/Step2` → `cudaCleanupDependentCellData` → `cudaSwapHeaps`（`GarbageCollectorKernelsService.cu:30-43`）。`GC.cu:248` 的函数名拼作 `cudacudaCleanupGenomesStep2`，为笔误但不影响行为 [推断]。

**整堆压缩（搬运 + 重映射）**：
- `CellsStep1` 扫描旧堆中的对象，在 `tempEntities.heap` 中用 `getTypedSubArray` 分配新位置，并把 `newOffset` 写回旧对象的 `tempValue1`（`GC.cu:15-37`）。
- `CellsStep2` 将所有连接重写为 `newHeapStart + connectedObject->tempValue1`，并把 `constructor.offspring` 等悬空指针清空（`GC.cu:39-57`）。
- `DependentCellData` 把独立的 `NeuralNet` 与记忆信号项（`SignalEntry`）搬到新位置（`GC.cu:84-100`）。
- **基因组/生物去重**：`genomeIndex` / `creatureIndex` 哨兵协议——初值 `VALUE_NOT_SET`，`atomicCAS` 置 0 表示“正在复制”，完成后写新偏移（`GC.cu:186-258`、`:276-313`）。同一基因组被多个生物/种子引用时只复制一份。
- `SpawningPoint` 清理复制其基因组并重映射构造器中记录的生成点索引（`GC.cu:120-144`、`:260-274`）。

**两级空洞压缩的取舍**：指针数组压缩是 O(N) 且必须每 tick 做（保持遍历稠密）；整堆压缩是 O(N+E) 且要重写所有指针，因此只在 50% 占用率触发。这与“无统一寻址/无托管内存”的约束相匹配；代价是每 tick 一次设备同步 + 一次 D2H 布尔量。另有两处例外：`cleanupAfterDataManipulation`（`GarbageCollectorKernelsService.cu:61-88`）在装载/编辑后**总是**做整堆压缩；预览模式图内清理只做指针数组 + 网格（`launchCleanupForPreviewInGraph`，`:46-58`）。

### 1.7 扩容策略

`resizeArraysIfNecessary` 每 10 tick 才检查一次（静态计数器见 `SimulationCudaFacade.cu:932`；调用点 `:948-951`），流程（`SimulationCudaFacade.cu:971-1001`）：

1. `resizeTempObjects`：对每个数组，若 `entries + delta > capacity*0.5`，目标容量 `(capacity + delta) * 3`（`SimulationData.cu:141-148`）。细胞/粒子容量按 `calcArraySizes` 相互借 30%：`cell = desiredCell*0.7 + max(desiredCell, desiredParticle)*0.3`，粒子对称（`SimulationData.cu:41-46`），避免一方突增拖累另一方。
2. `copyArrays`：借 GC 将现有实体**全量压实**进 `tempEntities`（相当于强制 GC）。
3. `resizeObjectsByMatchingTempObjects`：把 `entities` 各数组 resize 到临时数组容量。
4. `swapArrays`：交换 `entities` 与 `tempEntities`。
5. `resizeAuxiliaryData`：重设 `objectGrid`/`energyParticleGrid` 容量，并按经验公式重算 `processMemory`（`SimulationData.cu:128-139`）：
   `(sizeof(StructuralOperation) + sizeof(CellTypeOperation)*CellType_Count + sizeof(Genome*) + 200) * (cellsCap + 1000) + sizeof(int)*energyCap + 32`。
   这是上界估计；若实际用量超界，`Heap::getSubArray` 会 `ABORT()` [推断]。

初始容量按 `ArraySizesForGpuEntities { objectArray; energyArray; heap; spawningPointArray; }`（`source/Engine/Interface/ArraySizesForGpuEntities.h:5-11`）给出：`{100000, 100000, 10000000, 1000}`（即 10 万对象、10 万能量粒子、10MB 堆、1000 生成点，`SimulationCudaFacade.cu:107`）；预览 `PreviewCapacityGpu{10000, 10000, 10000000, 100}`（`SimulationCudaFacade.cu:64`）。`PreviewCapacityTO{1000, 1000, 1000, 10000, 10000, 10000, 10000000}`（`SimulationCudaFacade.cu:65`）只有 7 个值，而 `ArraySizesForTOs` 有 8 个字段（`creatures, genomes, genes, nodes, objects, energyParticles, heap, spawningPoints`，`ArraySizesForTOs.h:5-15`），因此预览 TO 的 `spawningPoints` 容量为 0 [推断 bug]。

### 1.8 TO/Desc 同步链

**导出（GPU→TO）** `DataAccessKernelsService::getData`（`DataAccessKernelsService.cu:37-53`）严格按序：
`cudaClearDataTO` → `cudaPrepareCreaturesAndGenomesForConversionToTO` → `cudaGetGenomeData` → `cudaGetCreatureData` → `cudaGetObjectDataWithoutConnections` → `cudaResolveConnections` → `cudaGetParticleData` → `cudaGetSpawningPointData`。
先清空 TO，再给生物/基因组标号（去重）并写数据，再写对象（暂不写连接），再解析连接，最后写粒子与生成点。

- 连接解析技巧：`createObjectTO` 把连接目标暂存为堆内字节偏移 `objectIndex`（`DataAccessKernels.cu:366`），并把 TO 索引写进 `object->tempValue1`（`:371`）；`cudaResolveConnections` 通过 `heap.atType<Object>(objectIndex).tempValue1` 反查 TO 索引（`:1022-1034`）。
- 容量预估：`estimateCapacityNeededForTO` 跑两个计数 kernel，`cudaDeviceSynchronize()` + `copyToHost` 决定 TO 容量（`DataAccessKernelsService.cu:27-35`）；计数同样用 `creatureIndex/genomeIndex` 哨兵保证每生物/基因组只计一次（`DataAccessKernels.cu:1240-1336`）。

**导入（TO→GPU）** `addAndSelectSimulationData`（`SimulationCudaFacade.cu:256-269`）：
`copyDataTOtoGpu`（8 个计数器 + 8 个数组 = 16 次独立阻塞 `cudaMemcpy`，`SimulationCudaFacade.cu:873-913`）→ `estimateCapacityNeededForGpu`（`cudaEstimateCapacityNeededForGpu`，`DataAccessKernels.cu:1338-1388`）→ 扩容 → `removeSelection` → `addData`（`DataAccessKernelsService.cu:103-117`）：
`saveNumEntries` → `adaptNumberGenerator` → `getArraysBasedOnTO`（`*cellArray = heap.getTypedSubArray<Object>(*to.numObjects)`，`DataAccessKernels.cu:1090-1093`）→ `setGenome/Creature/SpawningPoint/Cell+ParticleDataFromTO` → `cleanupAfterDataManipulation`（整堆压缩）→ `rolloutSelection`。
注：`cudaEstimateCapacityNeededForGpu` 在 block 0 里先按 `sizeof(Object)+32` 计入全部对象，随后循环里又对每个对象再加一次，堆估算重复计数（偏保守，不影响正确性 [推断]）。

**主机侧 TO 提供者**：`_TOProvider`（`TOProvider.cu:28-88`）在主机缓存并由 `new[]` 分配；`_CudaTOProvider`（`CudaTOProvider.cu:31-77`）复用/增长设备 TO 缓冲。

### 1.9 CPU-GPU 传输与流：实测结论

- 全部传输为同步 `cudaMemcpy`（`copyToDevice/copyToHost`，`Base.cuh:341-365`）；`CudaMemoryManager` 仅包装 `cudaMalloc/cudaFree` 并以 `std::map<void*, uint64_t>` 记账（`CudaMemoryManager.cuh:26-50`）。
- 唯一自建流 `_stream`（`SimulationKernelsService.cu:23`）用于模拟步的 graph 启动；其余 kernel 经 `launchKernelOnDefaultStream`（`KernelLauncher.cuh:52-55`）发到默认流。GC、统计、几何提取、数据拷贝也都在默认流上，所以 `_stream` 与默认流之间没有任何并发，只是“命名空间”的区分 [推断]。
- 没有 pinned memory、没有 `cudaMemcpyAsync`、没有多流重叠、没有 CUDA event；profiling 用主机 wall-clock（`KernelProfiler.cpp:97-116`）。
- 含义：ALIEN 用“单流 + 每步 `cudaStreamSynchronize(_stream)` + 每 tick `cudaDeviceSynchronize()`”换取极简、可预测的时序；代价是所有 D2H（GC 布尔量、外能、容量检查、统计）都完整暴露延迟。对自研 WorldBox-like，这是最优先可改进点（§7）。

---

## 2. 核心 CUDA kernel

### 2.1 每 tick 的启动顺序（`launchTimestepKernels`，`SimulationKernelsService.cu:83-174`）

`launchTimestepKernels` 中有 53 个直接 `launchKernel(` 调用点，加上 `launchGeneGraphKernels` 内的 5 个，满配（细胞功能步 + 刚性开启）最多 **58 次 kernel 启动**。`numBlocks` = `settings.kernelLaunchSettings.numBlocks`（默认 16384，由 `KernelLaunchSettingsService` 覆盖，见 §4.5）。`timestepMod3 = timestep % 3`；`executeCellFunction = (timestep % TIMESTEPS_PER_CELL_FUNCTION == 0)`，`TIMESTEPS_PER_CELL_FUNCTION = 6`（`EngineConstants.h:21`）。

| # | kernel | 启动配置 {blocks, threads} | 运行频率 | 作用 |
|---|---|---|---|---|
| 1 | `cudaNextTimestep_prepare` | {1,1} | 每步 | 清理/准备 |
| 2 | `cudaNextTimestep_physics_init` | {numBlocks,8} | 每步 | 物理初始化 |
| 3 | `cudaNextTimestep_physics_fillGrids` | {numBlocks,64} | 每步 | 重建 `objectGrid`/`solidGrid`/密度/辐射源 |
| 4 | `cudaNextTimestep_physics_calcFluidForces` | `{max(1,numBlocks/w), w*32}` | 每步 | SPH 流体/接触力 |
| 5 | `cudaNextTimestep_physics_calcFluidBoundaryForces` | 同上 | 每步 | 世界边界力 |
| 6 | `cudaApplyForceFields` | {numBlocks,8} | 仅 `hasLayers` | 图层力场（径向/中心/线性/Perlin） |
| 7 | `cudaNextTimestep_physics_applyForces` | {numBlocks,16} | 每步 | 力→加速度/速度限幅，清 `tempValue1` |
| 8 | `cudaNextTimestep_physics_moveEnergyParticlesNearSolids` | `{max(1,numBlocks/16),128}` | 每步 | 近固体粒子清理/回收队列 |
| 9 | `cudaNextTimestep_physics_calcConnectionForces` | {numBlocks,16} | 每步（角度力仅 mod3==0） | 弹簧力、撕裂、角度力 |
| 10 | `cudaNextTimestep_physics_verletPositionUpdate` | {numBlocks,16} | 每步 | 位置积分，保存当前力 |
| 11 | `cudaNextTimestep_physics_calcConnectionForces` | {numBlocks,16} | 每步（第二遍，仅撕裂） | 连接力 |
| 12 | `cudaNextTimestep_physics_verletVelocityUpdate` | {numBlocks,16} | 每步 | 速度积分（平均力） |
| 13 | `cudaNextTimestep_energyFlow` | {numBlocks,32} | 每步 | 细胞间能量流（§2.3） |
| 14 | `cudaNextTimestep_cellState_substep1` | {numBlocks,8} | 每步 | 状态迁移/老化/头更新 |
| 15 | `cudaNextTimestep_cellState_substep2` | {numBlocks,8} | 每步 | 同上后半 |
| — | **`executeCellFunction` 分支（`timestep % 6 == 0`）** | | | |
| 16 | `cudaNextTimestep_signal_calcSignal` | {numBlocks,32} | 每 6 步 | 神经网络前向（1 warp/细胞） |
| 17 | `cudaNextTimestep_signal_setSignal` | {numBlocks,8} | 每 6 步 | future→current，写高亮/活动 |
| 18 | `cudaNextTimestep_cellType_prepare_substep1` | {numBlocks,8} | 每 6 步 | 收集每类型操作队列 |
| 19 | `cudaNextTimestep_cellType_generator` | {numBlocks,8} | 每 6 步 | 能量生成器细胞 |
| 20 | `cudaNextTimestep_constructor_processSpawnedSeeds` | {numBlocks,8} | 每 6 步 | 新种子状态/孵化 |
| 21 | `cudaNextTimestep_constructor_mutate` | {numBlocks,16} | 每 6 步 | 主基因组变异（16 线程/块） |
| 22 | `cudaNextTimestep_spawningPoints_createSeeds` | {1,64} | 每 6 步 | 生成点按能量产种子 |
| 23–27 | `cudaNextTimestep_geneGraph_voidNodesUnreachableFromLastNode` / `removeCyclesNotThroughRoot` / `removeUnreachableGenesFromRoot` / `limitGenesWithSeparation` / `updateTransitiveNumCells` | {numBlocks,16} ×5 | 每 6 步 | 基因图 5 趟清理/更新 |
| 28 | `cudaNextTimestep_constructor_construct` | {numBlocks,1} | 每 6 步 | 每个构建器仅线程 0 推进构造 |
| 29 | `cudaNextTimestep_constructor_countConstructorsNeedingEnergy` | {numBlocks,8} | 每 6 步 | 统计每色构建器能量需求 |
| 30 | `cudaNextTimestep_constructor_prepareExternalEnergyInflow` | {1,1} | 每 6 步 | 按需求比例分配外部能量 |
| 31 | `cudaNextTimestep_constructor_provideExternalEnergy` | {numBlocks,8} | 每 6 步 | 把外部能量加到 `reservedEnergy` |
| 32 | `cudaNextTimestep_cellType_injector` | {numBlocks,8} | 每 6 步 | 注射器 |
| 33 | `cudaNextTimestep_cellType_sensor` | {numBlocks,64} | 每 6 步 | 传感器（必须先于攻击者） |
| 34 | `cudaNextTimestep_cellType_attacker` | {numBlocks,4} | 每 6 步 | 攻击者 |
| 35 | `cudaNextTimestep_cellType_depot` | {numBlocks,4} | 每 6 步 | 储能细胞 |
| 36 | `cudaNextTimestep_cellType_muscle` | {numBlocks,8} | 每 6 步 | 肌肉（6 种模式） |
| 37 | `cudaNextTimestep_cellType_reconnector` | {numBlocks,8} | 每 6 步 | 重连器 |
| 38 | `cudaNextTimestep_cellType_detonator` | {numBlocks,64} | 每 6 步 | 雷管 |
| 39 | `cudaNextTimestep_cellType_digestor` | {numBlocks,8} | 每 6 步 | 消化细胞 |
| 40 | `cudaNextTimestep_cellType_memory` | {numBlocks,8} | 每 6 步 | 记忆细胞（读/写） |
| 41 | `cudaNextTimestep_cellType_communicator` | {numBlocks,64} | 每 6 步 | 通信细胞 |
| 42 | `cudaNextTimestep_cellType_void` | {numBlocks,8} | 每 6 步 | 虚空细胞 |
| 43 | `cudaNextTimestep_physics_applyInnerFriction` | {numBlocks,16} | 每 3 步 | 内部摩擦 |
| 44 | `cudaNextTimestep_physics_applyFriction` | {numBlocks,16} | 每步 | 全局摩擦 |
| 45–52 | `cudaInitClusterData`、`cudaFindClusterIteration`×3、`cudaFindClusterBoundaries`、`cudaAccumulateClusterPosAndVel`、`cudaAccumulateClusterAngularProp`、`cudaApplyClusterData` | {numBlocks,8} ×8 | 每 3 步且刚性开启 | 刚性簇求解 |
| 53–57 | `cudaNextTimestep_structuralOperations_substep1..5` | {numBlocks,8} ×5 | 每步 | 延迟结构操作（删除/加连接等） |
| 58 | `cudaNextTimestep_incTimestep` | {1,1} | 每步 | 步数 +1 |

**顺序即数据依赖**：`fillGrids` 必须在所有物理查询前；`sensor` 必须在 `attacker` 前（源码注释明示，`SimulationKernelsService.cu:143`）；`mutate` 必须在 `geneGraph` 清理与 `construct` 前；构建器能量分配是 `count → prepare（单线程）→ provide` 三段式；结构操作全部在末尾，使本步内只“排队”不“改拓扑”。

### 2.2 物理：SPH、连接力、角度力、撕裂、Verlet、摩擦、刚性簇

#### 2.2.1 SPH 与接触力（`ObjectProcessor.cuh:143-352`）
- **并行化**：`fluidWarpsPerBlock` 个 warp/block，每个 warp 处理一个对象；对象自身字段先缓存进寄存器（`:155-163`）以减少重复访存。
- **邻域**：流体平滑长度取 `smoothingLength×2`（`:166`）；扫描半径 `ceil(h*2)`，截断 `2h`；`isCellInRange` 做角落剔除（`:119-124`），`calcScanPos` 用乘法近似代替除法（`:128-140`）。
- **核函数**：二维三次样条 `calcKernel`，归一化常数 `3/(2π)`（`:86-99`）及导数（`:101-113`）。
- **对象配对**：只做 fluid-fluid 与 nonfluid-nonfluid（`:207`）；同一生物不同 `constructionId` 的细胞在距离小于阈值时施加 ×2 排斥（`:213-217`），防止构造中的分支自穿插。
- **静态物体**：单独收集，只考虑最近的一个（`:291-342`）；共享内存 `fixedCells[16][10]`、`MaxFixedObjectsForCollision=10`（`:41`）——**每格最多记 10 个** [推断：超出的静态物体会被忽略]。
- **重叠修正**：`posDelta * minObjectDistance/5`（`:236-239`）。
- **压强**：用上一步 `density`（`:252-255`），避免同一步内读写竞争。
- **融合**：`|velDelta| ≥ cellFusionVelocity && numConnections < 6 && sticky && !isStatic` → `scheduleAddConnectionPair`（`:272-275`）。
- **warp 归约**：`cg::reduce` 汇总力（`:283-287`）。
- **写入临时力**：`tempValue1 += (F_pressure*pressureStrength*density + F_viscosity*viscosityStrength)*2`（`:345-347`）；`tempValue2.x = density`（`:348` 附近）。

#### 2.2.2 边界力（`ObjectProcessor.cuh:354-435`）
对靠近世界边界的对象施加对称的 0.3 系数回复力（经环形世界处理），并在固体上通过 `atomicAdd` 施加反作用力（`:415-422`），保证动量近似守恒。

#### 2.2.3 断裂判定（`:437-456`）
`checkForces`：若 `|force| > maxForce` 且 `random < 0.2`，删除该对象的所有连接（撕裂）。这是“超阈值 + 概率”混合判定，避免恰好在阈值上的连接瞬间全断。

#### 2.2.4 力→运动（`:458-478`）
`acc = force / max(0.05, density) * 0.5`；加速度限幅 `maxAcceleration`（默认 0.4）；速度限幅 `maxVelocity`（默认 2）；清零 `tempValue1`。

#### 2.2.5 连接力、角度力、撕裂（`ObjectProcessor.cuh:480-554`）
- **弹簧力**：沿方向 `dir * deviation * (k1² + k2²) / 6`（`:516`）——两侧刚度平方和，使高刚度连接非线性变硬。
- **撕裂**：第二遍（`secondPass=true`，即 #11 号 kernel）中，若 `distance > min(maxBindingDistance[color1], maxBindingDistance[color2])` 且通过指针比较 `connectedObject > object` 保证每对只删一次，则断开连接（`:505-512`）。
- **角度力**（仅 `timestep % 3 == 0`）：`g = 5e-4 * |angleDiff| * k²`，`strength = g / max(|r|², 0.1)`（`:517-547`）；用 `stiffness` 平方抑制抖动。

#### 2.2.6 Verlet 积分（`:556-589`）
- 位置：`pos += vel*dt + f*dt²/2`，并把当前 `f` 存 `tempValue2`（`:556-574`）。
- 速度：`v += (f_new + f_old)/2 * dt`（`:576-589`）——标准 velocity-Verlet，用两次力求值（#9 和 #11 之间夹一次位置更新）[推断：第二遍 calcConnectionForces 既是“新力”也是撕裂判定]。

#### 2.2.7 摩擦与细胞衰减（`:591-638`）
- 内部摩擦（每 3 步）：调用内部摩擦逻辑（`:591-622`）。
- 全局摩擦：`vel *= (1 - friction)`（`:624-638`），默认 `friction=0.001`。

#### 2.2.8 刚性簇（`ClusterProcessor.cuh:23-186`，每 3 步、且任一刚性参数非 0）
`SimulationKernelsService.cu:156-165` 启动 8 个 kernel：`cudaInitClusterData` 初始化簇数据（`:23-41`）→ 3 次 `cudaFindClusterIteration` 做标签最小传播，每次最多 30 跳（`:43-75`）→ `cudaFindClusterBoundaries`（`:77-95`）→ `cudaAccumulateClusterPosAndVel`（`:97-156`）→ 角动量累积 → `cudaApplyClusterData`（`:158-186`）：`vel = vel*(1-rigidity) + tangential*rigidity`，其中 `rigidity` 再乘 `stiffness²`。这是用连通簇的刚体化“整体旋转”替代求解约束，代价可控、适合 SIMT [推断]。

#### 2.2.9 力场（`ForceFieldKernels.cu:23-113`）
图层（`numLayers>0`）时 #6 号 kernel；支持 Radial / Central / Linear / PerlinNoise 四种力场，经 `blendLayerValue` 混合图层参数（`:78-113`）。

### 2.3 能量流、辐射与粒子

#### 2.3.1 能量粒子管线（`EnergyProcessor.cuh`）
- `updateGrid`（`:75-81`，用 `getNumOrigEntries`）→ `fillDensityGrid`（`:83-89`，用 `getNumEntries`）→ `calcActiveSources`（`:91-107`，单线程按图层筛选活跃辐射源）。
- `moveParticlesFarFromSolids`（`:110-127`）：若 `solidGrid.hasSolid(pos + disp/2, scanRadius)` 则用 `tryAddEntry` 把索引入队到 `energyParticlesNearSolids`（**失败返回 -1 时该粒子本步不处理** [推断]），否则直接移动并尝试合并/吸收。
- `moveParticlesNearSolids`（`:129-145`）：8 线程 `cg::tiled_partition<8>` 一组处理；常量（`:61-68`）：`MinEnergyPerSourceParticle=10`、`MaxNumParticlesPerSource=1000`、`MaxBouncesPerTimestep=3`、`BounceClearance=0.01`、`MaxSolidScanRadius=8`。
- 反弹（`:154-183`）：`vel = relVel - n*2*dot(relVel,n) + connVel`；`findFirstConnectionHit`（`:186-258`）用组内 lane 分配 + `cg::reduce` 最小比例 + ballot/`__ffsll`/shfl 找到第一个命中连接的固体。
- 合并/吸收（`:260-339`）：距离平方 < 0.5 合并；否则看目标位置的对象。`absorbIntoObject` 跳过 fluid/solid/静态（消化器除外）；受 `radiationAbsorption` 影响；能量 < 0.01 全吸收；加到 `rawEnergy` 并 `mixFood(NoFoodColor)`；记录 `lastAbsorbedObject`。
- 分裂与转化：`splitHighEnergyParticles`（`:341-373`，1% 概率、能量 > `particleSplitEnergy`(默认 50) 时一分为二并加扰动）；`transformIntoFreeCells`（`:375-394`，`energy >= normalCellEnergy` 时变为 FreeCell）；`radiate`（`:396-415`，至少保留 1 能量）。
- 生成：`createEnergyParticle`（`:417-466`）含按权重选择辐射源位置、外部能量回流因子/上限、`createEnergy`；`provideExternalEnergyForSources`（`:468-508`）；`takeExternalEnergy`（`:510-522`，处理 `Infinity` 语义）；`calcPositionAndVelocityInSource`（`:524-593`）。

#### 2.3.2 细胞间能量流（`CellProcessor.cuh:289-404`）
- 并行：系统线程划分遍历对象；每个细胞每步**只选一条连接**：`i = (timestep % 60) % numConnections`（`static_assert(MAX_OBJECT_CONNECTIONS <= 6)`，使 60 能被 1..6 整除，避免 64 位取模，`:294-298`）。
- **可用能量流**（`:317-355`）：
  - 自己低于 `normalCellEnergy` 且高于邻居 → 流量 `(E - E_n)/2`；
  - 自己高于 `normalCellEnergy` 时：若双方“需要能量”状态相同且自己更高 → `(E - E_n)/2`；若邻居 NeedsEnergy（Ready + 有构造器 + 未完成）而自己没有且 `E > normal` → 把超出 `normal` 的部分全部给邻居；
  - 单次上限 `min(2.0, flow)`；发送前 `atomicAdd(&usableEnergy, -flow)`，若原值低于 `minCellEnergy` 则回滚（`:346-353`）。
- **原始能量流**（`:357-402`）：仅双方 Ready 且邻居 `rawEnergy < maxRawEnergyThresholdForConduction`；只有当邻居是 Digestor（或双方都是）才流动，流量由 `rawEnergyConductivity * maxRawEnergyConductivity * 3` 决定；消化器之间按转化率加权把原始能量拉平；流动时通过 `FoodHelper::mixFood` 把“猎物颜色份额”带入消化器（`FoodHelper.cuh:14-53`，带抖动与 1.5 滞回，`MaxFoodColorShare=15`）。
- 外部能量：`cudaNextTimestep_constructor_prepareExternalEnergyInflow`（`SimulationKernels.cu:179-198`）按颜色计算 `factor = min(1, externalEnergy/totalNeeded)` 并从池中扣除；`provideExternalEnergy`（`ConstructorProcessor.cuh:229-244`）把它加到 `reservedEnergy`。

#### 2.3.3 对象的辐射（`ObjectProcessor.cuh:640-708`）
对每个非静态 Cell/FreeCell，以 `primaryNumberGen.randomForAllThreads() < radiationProbability` 触发：
- **type2（能量阈值）**：`usableEnergy > radiationType2_energyThreshold[color]` 时向 `radiation1` 加 `radiationType2_strength[color]`；`rawEnergy` 同理加 `radiation2`。
- **type1（年龄阈值）**：`age > radiationType1_minimumAge[color]` 时按位置/颜色参数化地把 `radiationType1_strength` 同时加到 `radiation1` 与 `radiation2`。
- 乘上对应能量后，按 `strength / radiationProbability * random()*2` 缩放并夹到 `能量-1`（`:684-687`）。
- 若有辐射量：生成能量粒子，速度 `object->vel * radiationVelocityMultiplier + unitVector(random*360) * radiationVelocityPerturbation`；位置 `pos + normalize(particleVel)*1.5 - particleVel`（减去 particleVel 是因为本步内粒子还会被移动一次，`:690-695`）；随后 `createEnergyParticle`，并从细胞 `usableEnergy`/`rawEnergy`（或 FreeCell 能量）扣除（`:699-705`）。
即：辐射不是“环境场作用于细胞”，而是**细胞按概率把自身能量转化为带速度的粒子**（能量体发射）[推断]。环境辐射源则通过 `ActiveRadiationSources` / `SpawningPoint` 等另行处理。

### 2.4 神经网络与信号（`NeuronProcessor.cuh`）

- **调用**：`calcSignal`（`:48-65`，blockDim=32 = 1 warp/细胞，`calcBlockPartition` 分配；跳过 `UnderConstruction`）。参数 `firstCell/initMatrices` 未使用（死参数 [推断]）。硬件节拍：每个细胞每 `TIMESTEPS_PER_CELL_FUNCTION=6` 步执行一次；信号每周期只传播 1 个细胞（文档 `resources/docs/neural-networks.md:11-16`）。
- **输入装配**（`processCell`，`:143-221`）：共享内存 `float sharedInput[16]`。
  - lane 0..7：`sum over connections (connectedCell.neuralActivity.signals[lane] * connectionWeights[connIdx])`，跳过非 Cell 与 `UnderConstruction`（`:154-169`）；
  - lane 8..11：自身 `neuralActivity.memory[lane-8]`（`:170-173`）；
  - lane 12..15：遥测 `calcTelemetryInput`（`:173-176`）。
  - 遥测语义（`:223-240`）：Energy = `min(2, usableEnergy/normalCellEnergy)`；Attacked = 有攻击事件则 1；Age = `min(1, age/100000)`；Speed = `min(2, |vel|*20)`。
- **矩阵乘**（`:179-220`）：lane `row`（0..11）负责一行：`sum_col weights[row*16+col].getValue() * sharedInput[col] + bias[row]`，权重是 int8、scale=32（`NeuralNetWeight.h:42`）；经 `applyActivationFunction`（`:242-259`：Tanh / BinaryStep / Identity / Abs / Gaussian `exp(-2x²)` / Mod）后夹到 `[-2,2]`，写入 `futureNeuralActivity`。
- **门控**：第 0 路输入是记忆门的门控（`isMemoryRow && sharedInput[0] <= TRIGGER_THRESHOLD(0.1)`）时记忆保持原值；门开时记忆行不把第 0 列计入（`:183-202`）。
- `setSignal`（`:67-92`）：future→current 拷贝；`highlightIntensity = |Δsignal0|*255/2`，被攻击时叠加；`clearSignal`（`:94-100`）清零。
- 触发判定：`isAutoTriggered`（`:101-111`）`(timestep + creature->id) % max(6, autoTriggerInterval) < 6`（预览只用 timestep）；`isManuallyTriggered`（`:113-119`）`|signals[0]| >= 0.1`。

### 2.5 传感器（`SensorProcessor.cuh`）

常量（`:88-105`）：`NumScanRays=64`、`RelocationSearchRadius=32`、`ScanStep=8.0`、`RayBlockingTestLength=10`、`SolidScanStep=1`、`SolidHitRadius=0.75`、`NumSolidRefinements=6`、`NumOcclusionRefinements=2`、`DistanceScale=64`、`MaxNearbyCreatures=3`、`NearbyCreatureRadius=4`、`MinDetectedByCapacity=4`、`MaxSameNearCreatureCells=81`。

流程：block 划分 `process`（`:112-119`）→ `resetSensorDetections`（`:121-132`）→ 每个被触发的传感器细胞：
1. `initialScan`（`:167-220`）：用 `objectGrid.executeForEach_block` 半径 4 找同生物细胞（上限 81 个，**超出截断** [推断]），并扫描固体/能量/自由细胞/生物；
2. `scanRays`（`:295-339`）：64 条射线，带随机起始偏移；当射线不可能优于当前最佳时提前退出（`isBeyondBestMatch`，`:825-829`）；经 `SolidGrid` 整块跳过做遮挡；
3. `relocateLastMatch`（`:341-387`）：64×64 网格细化；`findSolidAlongRay`（`:785-822`）：32×32 block 跳过 + 8×8 tile 步进 + 二分细化（6 次）；
4. `publishMatch`（`:406-426`）：写 `SensorFoundResult / SensorAngle / SensorMass / SensorDistance` 四个通道，并记录 `lastMatchPos`/`creatureIdPart`；`publishNoMatch`（`:428-432`）；
5. `registerDetections`（`:435-482`）：为攻击者标记 + 通过 `registerDetection` 把被探测生物写入 `Creature::detectedBy`（自旋锁 + 倍增扩容，`:523-549`）；最多记录 3 个最近生物。
- 64 位打包与最近者选择（`:831-845`）：`distance(16b, *64)<<48 | density(16b,*100)<<32 | angle(16b)<<16 | misc(16b)`，用 `atomicMin64` 取最近；`writeSignal`（`:847-853`）把 4 个通道写进细胞信号；`calcCreatureDensityFromNumCells`（`:876-885`）：`0.25*log2(max(8,n)/30)+0.5`。
- 匹配规则 `matchEnergy/matchFreeCell/matchCreature`（`:551-604`）、`isMatchingCreature`（`:606-633`，颜色/细胞数/谱系）、`isRayBlockedByCreatureConnections`（`:646-668`）。

### 2.6 肌肉、攻击者与其它细胞类型

- **肌肉**（`MuscleProcessor.cuh`）：6 种模式（`:137-566`）：AutoBending、ManualBending、AngleBending、AutoCrawling、ManualCrawling、DirectMovement；`AccelerationLimit=0.3`、`MinAngle=30`、`MinDistance=0.4`、`MaxChainLength=5`（`:50-53`）。修改 `angleFromPrevious` 时用 `atomicAdd` + 计数原子，`applyAcceleration`（`:669-686`）把加速度沿链（≤5 节）摊开，`radiate`（`:600-607`）消耗 `muscleEnergyCost`；`isLeftSide` 由 `frontAngle<0` 判定。
- **攻击者**（`AttackerProcessor.cuh:39-204`）：需 `isManuallyTriggered && rawEnergy < attackerMaxRawEnergyThreshold(2.0)`（`:45`）；检查能量成本；半径扫描 `executeForEach`；`existsOwnIntersectingObjectInBetween` 做视线遮挡；对自由细胞/生物两种模式；转移量 = `attackableEnergy * min(1, attackerStrength*6)`（`:206-216`）；要求目标细胞已被本生物探测到且颜色在允许集合（`otherCell->creature->isDetectedBy(creatureIdPart, color)`，`:146`）；防御者 `powf(1+strength, countDefenderCells)`（`:155-157`，自细胞 + 直接连接细胞，`:248-265`）；食物链矩阵 `attackerFoodChainColorMatrix`（`:160`）；同谱系保护（`:164-166`）；体型保护（`:168-171`）；吸收顺序 depot → reserved → usable（`:218-231`）；`mixFood`（`:188-189`）；`AttackerSuccess = min(1, sum/10)`（`:202`）。
- **通信器**（`CommunicatorProcessor.cuh:60-202`）：发送者扫描半径 ≤20、单向前向 100° 锥，近者胜，写距离类信号。
- **记忆细胞**（`MemoryProcessor.cuh:50-228`）：4 种模式（读/写/自增等）。
- **雷管**（`DetonatorProcessor.cuh:62-137`）：倒计时→`Explode` 半径 10；链式爆炸概率 0.2；冲击波 8 个周期，半径×8，流量 `1.2*sqrt(r/d)`（常量 `:15-18`）。
- **重连器**（`ReconnectorProcessor.cuh:34-166`）、**注射器**（克隆生物、劫持构造器的 `geneIndex`、成本 250×防御者）、**生成器**（`GeneratorProcessor.cuh`，方波/锯齿波）、**消化器**（`DigestorProcessor.cuh`）、**仓库**（`DepotProcessor.cuh`）、**虚空细胞**（`VoidProcessor.cuh`：重分配能量、`InstantDying`、恢复肌肉角度带 20 次锁重试）。
- **生成点**（`SpawningPointProcessor.cuh`）：Fixed/Collecting 两模式；`selectGenomesForUptake`（`:78-102`）用 splitmix 哈希键 `calcUptakeKey`（`:241-248`）做 `atomicMax` 选择容纳入侵的基因组；`takeUpGenomes`（`:104-118`）、`tryCreateSeed`（`:202-221`）、`addGenome` FIFO 环（`:250-277`）、`exchangeGenome`（`:159-178`）、`calcEnergyForSpawnedCreature`（`:181-192`）。

### 2.7 构建器（Constructor，`ConstructorProcessor.cuh` + `ConstructorHelper.cuh` + `ShapeGenerator.h`）

- **每个活细胞都可带构造器**：`Node.constructor` 在 `EntityFactory::createCellFromNode` 中复制到 `Cell.constructor`（`EntityFactory.cuh:919-1017`）。
- **整体构造流程**：
  1. `processSpawnedSeeds`（`:99-119`）：处理新种子（**bug：`:113-114` 用了 `return` 而非 `continue`**，导致同一 block 中首个处理的种子之后的种子被跳过 [推断]）；
  2. `checkReadyAndMutate`（`:121-154`，blockDim 16）：主基因组变异；
  3. `construct`（`:156-174`，每 block 仅线程 0）：推进当前分支构造；
  4. `constructCell`（`:273-312`）：按 `CreateConstructionData` 创建单个细胞；预览模式有一段 hack（`:303-306`）；
  5. `mutateCell`（`:246-271`）与 `mutateGenome`（`:314-343`）：只有 `createsNewCreature`（发生细胞分离或 `geneIndex==0`，`ConstructorHelper.cuh:58-61`）时才变异；`atomicExch(mutationState, NotMutated→Mutated)` 抢占；克隆基因组 → `MutationProcessor::applyMutations` → `creature->genome = cloned` → 更新 `genomeColorBitset` → `data.mutatedGenomes.tryAddEntry`（**失败返回 -1 被忽略** [推断]）。
- **新细胞/分支**：
  - `findOrCreateNewCreature`（`:345-376`）：`cloneCreature` + 统计 `incCreatedCreature`；
  - `createConstructionData`（`:378-428`）：用 `ShapeGenerator` 从 `restart` 节点重放所需几何数据；
  - `tryConstructCell`（`:430-452`）：加锁；
  - `startConstructionOnNewBranch`（`:454-523`）：分离距离 = `smoothingLength * SeparatedCellDistance(1.65)`；`existCrossingConnections` 防交叉；`checkAndReduceHostEnergy`；`constructCellIntern`（`:707-752`）→ `EntityFactory::createCellFromNode`；`tryAddConnectionWithRelAngle`；头细胞；最后一个 node 时激活；
  - `continueConstructionOnBranch`（`:525-665`）：中点位置，`getObjectsToConnect` 用 `objectGrid` 半径 `attackerCreatureSensorRange`(默认 5)，并改写连接；此处使用 `getConnectionIndex`（找不到返回 0）[推断：可能误连 0 号连接]；
  - `createConstructionData` 的角度规则来自 `ShapeGenerator.h:54-71`（按 `referenceAngle`、`requiredNodeAngle1/2` 等定角度）。
- **能量协议**：`calcReservedEnergyToProvide`（`:754-766`）、`checkHostEnergyAndRequestExternalEnergyIfNeeded`（`:768-793`）、`checkAndReduceHostEnergy`（`:795-819`）、`hasEnergyForConstructionOrRequestExternalEnergy`（`:821-841`）、`calcAvailableEnergyForConstruction`（`:843-850`：`reserved + max(0, usable - normalCellEnergy)`）；外部能量申请用 `isExternalEnergyInflowAllowed`（`:852-871`）对 `creature->externalEnergyInflowCellId` 做 CAS 抢占，保证每生物一步只一个细胞申请。
- **失败清理**：`isSpawnedSeedWaitingForEnergy`（`:874-881`）；`hasSpawnedSeedFailed`（`:908-932`：`maxAge = (numNodes*numConcatenations+1)*triggerInterval*4`，`SpawnedSeedMaxAgeFactor=4`）；`returnEnergyToExternalPoolAndDie`（`:968-979`：除 `Infinity` 外把能量退回外部池）。
- `ConstructorHelper`（`ConstructorHelper.cuh`）：`MaxNumCellsToSupply=1e6`（`:9`）、`isFinished`（`:29-56`）、`calcNumCellsToSupply`（`:63-69`）、无限重复用 `0x7fffffff`（`:78-81`）、`getConstructorIndices`（`:89-118`）、`getLastConstructedCell`（按 id 在 connections 里找，`:120-132`）、`hasLostConstruction`（`:134-137`）、`confirmOffspring`（`:139-149`）。

### 2.8 基因图清理（`GeneGraphProcessor.cuh`，每 6 步、仅在被变异过的基因组上）

5 个 pass，与 `launchGeneGraphKernels`（`SimulationKernelsService.cu:58-65`）一一对应：

1. `voidNodesUnreachableFromLastNode`（`:34-73`）：并查集 `voidUnreachableNodes`（`:75-149`）标记从最后节点不可达的 void 节点；至少保留 1 个基因；
2. `removeCyclesNotThroughRoot`（`:204-289`）：DFS 回边将 `constructorAvailable` 置 false；
3. `removeUnreachableGenesFromRoot`（`:151-202`）：并行 BFS（多轮扫描）标记从根不可达的基因；
4. `limitGenesWithSeparation`（`:291-381`）：DFS 限制带 separation 的基因 ≤ `MaxGenesWithSeparation=2`（`CellTypeConstants.h:147`）；
5. `updateTransitiveNumCells`（`:461-530`）：DFS 后序累计 `transitiveNumCells`，上限 1e6；
6. `removeMarkedGenes`（`:383-459`）压缩删除被标记的基因。

### 2.9 变异管线（`MutationProcessor.cuh`）

上限（`:26-28`）：`MaxNodesPerGene=2000`、`MaxGenes=1000`、`MaxMutatedConcatenations=100`；`WeightsForNewNodeProbability=0.5`（`:31`）。

`applyMutations`（`:111-202`）流水线（按顺序，各自只对“被选中”的基因组/生物生效）：
`meta` → `neurons` → `connections` → `cellTypeProperties` → `geometry` → `cellTypeMode` → `cellType` → `customization` → `nodeCustomization` → `void` → `constructor` →（同步）`extendGene/addNode/setWeightsForNewLastNodes/trimGene/deleteNode/correctGenome` → `copyNodeSection+correctGenome` → `moveNodeSection+correctGenome` → `rollOut/compact+correctGenome` → `add/duplicate/delete/swapGene` → `updateAccumulatedMutationsAndLineageId`。

- `applyMutations_neurons`（`:204-252`）：两套率（节点/基因），lane 0..11 = 12 个输出；每输出 16 个权重增量，夹在 `[-2,2]`（定点权重范围）；偏置与激活函数也可变异；累计突变用 `atomicAdd_block(&accumulatedMutations, ...)`；
- `applyMutations_connections`（`:254-282`）：`connectionWeights` 夹 `[-1,1]`；
- `applyMutations_cellTypeProperties`（`:451-564`）：数值型用 `relDelta*(max-min)` 变异，位集/枚举/信号项可变异，信号项在堆上分配；
- `applyMutations_meta`（`:2430-2574`）：用 18 个 meta 参数 sigma 只变异 `nodeProbability/geneProbability`，夹 `[0,1]`；
- 结构编辑（`:1371-1485`）：`extendGene/addNode/trimGene/deleteNode` 按安全方向迭代，至少保留 1 个节点；`correctGenome` 修正 void 边界；
- `setRandomNeuralNetwork`（`:1113` 附近，密度 1/16；文档 `mutations.md` 说约 12/192）；
- `updateAccumulatedMutationsAndLineageId`（`:2576-2599`）：`delta = accumulated/numNodes` 累加到生物总计与谱系总计，`stats.addMutations`；若 `accumulatedMutationsInLineage > newLineageThreshold`（默认 0.25，`SimulationParameters.h:133`）→ 分配新 `lineageId` 并清零谱系累计；
- `generateGaussian`（`:2601-2607`）Box-Muller；`isRandomEvent`（`:2609-2616`，用次随机数生成器）疑似未使用（死代码 [推断]）。

### 2.10 细胞生命周期、死亡与繁殖

`CellProcessor.cuh`：

- `collectCellTypeOperations`（`:39-59`）：每个细胞类型各自维护 worklist，按 `cellType` 入对应 `cellTypeOperations[CellType_Count]` 队列（Detonator 特殊处理）。
- 状态子步（`:67-90`）：`isCellReady`（`:61-65`）；每步执行状态机。
- 老化（`:92-127`）：`age++`，按规则改色，更新 `activationTime`。
- 状态迁移（`:129-173`）：`BeingActivated → Ready`；`UnderConstruction` 在 `connections[0]` 为 `BeingActivated` 时转 `BeingActivated`；`lastUpdate >= 2*CELL_UPDATE_INTERVAL(100)` 判 `Dying`；构造头细胞在 `timestep % 100 == 1` 且 HostUnconfirmed 时判 `Dying`。
- **头更新看门狗**（`:175-255`）：`timestep % 100 == 0` 时重置 `creatureIndex` 并对每个生物做 `atomicExch` 使 `headUpdateId` 只增一次；`% 100 == 1` 头细胞获得 `genome.frontAngle`；非头细胞累加 `lastUpdate`，收到传播来的 `headUpdateId` 则清零；`% 100 == 0` 时 `confirmOffspring`。
- `updateCellEvents`（`:257-287`）。
- `decay`（`:440-503`）：`InstantDying` → `scheduleDeleteObject`；`Dying` → 按 `cellDeathProbability`（默认 0.001）死亡（预览模式另有规则）；`usable < minCellEnergy(默认 50)` → `Dying`；`age > maxCellAge(默认为 Inf)` → `Dying`；FreeCell 对称处理。

**繁殖/新生链条**：`SpawningPoint`（`collect` 到基因组池）→ `createSeeds` 生成静态 `SpawnedSeed`（`EntityFactory::createSpawnedSeed`，`Base` 类型 + `constructor.geneIndex=0`）→ 构建器（constructor）按基因图逐细胞 `createCellFromNode` 构造 → 分离（separation）时 `mutateGenome` 变异 → 新生物 `cloneCreature`（`generation+1`、`ancestorId` 记录）→ `confirmOffspring` 确认。

### 2.11 空间索引与环境网格

#### `ObjectGrid`（`ObjectGrid.cuh`）
- `_mapHead: int[w*h]`（`memset 0xff` = -1 空，`:17-18`），`_records: Array<LightObject>`，`_mapEntries: Array<int>`。
- `reset()` 复位 `_mapEntries`（`:29`）。
- `set_block`（`:38-73`）：每 block 通过 `_mapEntries.getSubArray` 申请共享槽，然后对 `_mapHead[slot]` 做 `atomicCAS(-1, globalIndex)` 成为桶头；插入已有桶时沿 `nextObjectIndex` 做最多 **10 层** CAS（`:63`）——**第 10 层之后的对象会被静默丢弃出网格** [推断]。
- 遍历：`executeForEach(pos,radius,detached,fn)`（`:101-110`）；`executeForEach_block`（`:148-157`）；`executeForEachInRing_block`（`:160-194`，雷管冲击波）；`executeForEachSolidRecord`（`:116-145`）；`executeForEachInCell` 在 v2 中实时读取 `slotObject->pos`（注释：“Read fields live: this runs after positions changed since the map was built”，`:217`）。
- 链遍历同样封顶 10（`:63,134,178,212`；`ObjectProcessor.cuh:201` 也如此）。**注意这同时是性能与正确性折中**：桶链长上限 10 意味着对象极度密集的格子中，部分对象不参与邻居查询 [推断]。
- `cleanup_system` 只复位被触碰过的 `_mapHead` 项（`:196-203`）。

#### `EnergyParticleGrid`（`EnergyParticleGrid.cuh`）
每整数格 1 个 `Energy*`：`_map` 设备数组，初始化由主机零值 `cudaMemcpy`（`:19-20`）；`set_block` 为**普通赋值** `_map[mapEntry] = entity`（并发写同一格时后写覆盖先写 [推断]）；`get(pos)`（`:57-63`）；清理走 `_mapEntries`。

#### `OccupancyGrid`（`OccupancyGrid.cuh:13-188`）
- `TileSize = 8`（`uint64` 位图的 `(y%8)*8+(x%8)` 位），`BlockSize = 32`（粗粒度 `uint32_t* _blocks` 位图），`MaxAreaSize = 17`。
- `set()` 在靠近下边界时把位复制到 `+worldSize` 处，使环形 wrap 查询无需分支（`:51-66`）；`markBlocksNear` 3×3（`:132-140`）；`isAnySetNearBlockOf` 在最后一行/列块直接返回 true（`:73-81`）；`isAnySet(min,max)` 用 tile 循环 + `getAreaMask`（`:83-95,163-175`）；`wrap` 加减 `size` 快速路径（`:178-181`）。

#### `SolidGrid`（`SolidGrid.cuh:9-95`）
`OccupancyGrid _solids` + `float _maxReach`（`atomicMax`）。`calcReach` = 连接半径一半 + `|vel|*dt`（`:83-90`）；`calcSolidSearchRadius = maxReach + 0.5 + maxAcceleration*dt`（`:66-69`）；`set_block` 只登记固体（`:26-39`）。

#### `DensityGrid`（`DensityGrid.cuh:6-98`）
`SlotSize=8`；`_energyParticleDensities: float`；`_freeCellDensities1/2: uint64`（每色 8 位：颜色 0-7 在 word1，8-9 在 word2 低 16 位，总数在 bits16-23）；密度 = 计数/64（`:41,53`）；`addFreeCell` 用 `alienAtomicAdd64(1ull << (color*8))`（`:79-91`）——**每色 8 位计数有溢出/进位风险**（格子内同色自由细胞 >255 时 [推断]）。总计数 bits16-23 也可能溢出 [推断]。预计算数据 `PreprocessedSimulationData = DensityGrid + ActiveRadiationSources`（`PreprocessedSimulationData.cuh`）。

#### `WorldGeometry`（`WorldGeometry.cuh:7-82`）
环形世界：`wrapCoordinate`（±size 快速路径）、`wrapDisplacement = fmaf(-size, rintf(disp*invSize), disp)`（`:77`）、`getMaxRadius = min(w,h)/4`。

#### 环境网格更新频率
`fillGrids` 每步重建 `objectGrid`/`solidGrid`/密度与辐射源；能量粒子网格每步 `updateGrid` + `fillDensityGrid`。辐射“源”由 `ActiveRadiationSources` 在 `calcActiveSources` 中按图层筛选（`EnergyProcessor.cuh:91-107`）。

### 2.12 结构操作与删除管线（`ObjectConnectionProcessor.cuh`）

延迟操作队列 `structuralOperations`，每个 tick 末尾 5 个 substep 按序执行：加连接（`AddConnection`）、删连接（`RemoveConnection`）、删除对象（`DeleteObject`）等；`scheduleDeleteObject`（`:116-128`）负责把对象从生物计数中移除并入队；`processDeleteObjectOperations`（`:196-212`）清指针并生成能量粒子；`processAddConnectionOperations` / `scheduleAddConnectionPair`（`:307-418,420-472`）、`processRemoveConnectionOperations`、`processRemoveAllConnectionOperations` 等。连接操作先做**全部检查**（`isAddConnectionPossible` 等），再以 `ObjectGrid` 半径查找候选对。`MaxOperationsPerCell=50` 等常量存在但未使用（死代码 [推断]）。

### 2.13 参数化：图层、来源与颜色矩阵（`ParameterCalculator.cuh`）

仿真参数不是单值，而是模板化的时空函数，定义在 `source/Data/SimulationParametersTypes.h`：

| 类型 | 结构 | 说明 |
|---|---|---|
| `BaseParameter<T>` | `T value` | 纯标量 |
| `EnableableBaseParameter<T>` | `value + enabled` | 可开关标量 |
| `LayerParameter<T>` | `T layerValues[MAX_LAYERS]` | 仅按图层 |
| `BaseLayerParameter<T>` | `T baseValue; EnableableValue<T> layerValues[MAX_LAYERS]` | 基础值 + 20 个可开关图层覆盖 |
| `SourceParameter<T>` / `PinnableSourceParameter<T>` | `sourceValues[MAX_SOURCES]`（40 个） | 按辐射源/生成点位置取值 |
| `ColorVector<T>` / `ColorMatrix<T>` | 每色 / 每颜色对 | 例如 `attackerFoodChainColorMatrix`（`SimulationParameters.h:167`） |

`ParameterCalculator::calcParameter`（`ParameterCalculator.cuh:40-112`）的设备端求值：
- 从 `baseValue` 出发，遍历 `numLayers` 个已启用图层；
- 计算世界坐标到图层中心的环形修正方向 `world.getCorrectedDirection(layerPos - worldPos)`；
- 按图层形状求权重（`calcWeight`，`:147-180`）：圆形用 `coreRadius`/`fadeoutRadius+1`/`opacity`，矩形用半边长 `layerCoreRect`；核心区权重 `1-opacity`，衰减区线性过渡到 1；
- 混合公式 `result = result*weight + layerValue*(1-weight)`（权重 1 保留基础值，0 完全采用图层值）；对 `ColorVector` 只取 `[color]`，对 `ColorMatrix` 取 `[color1][color2]`。
- 另有 `blendLayerValue`（在算力场时逐层累积，不必存数组，供 `ForceFieldKernels.cu:78-113` 使用）、`getFirstMatchingLayerOrBase`（返回第一个覆盖该点的图层号或 -1，`:114-129`）、`isCoveredByLayers`（布尔图层覆盖判定，`:131-145`）。

调用点示例：摩擦 `ObjectProcessor.cuh:635`、能量流下限 `CellProcessor.cuh:346`、辐射 type1 强度 `ObjectProcessor.cuh:678`。图层/来源位置每步由 `SimulationParametersUpdateService::updateSimulationParametersAfterTimestep` 推进（`SimulationParametersUpdateService.cu:42-94`），顺序由 `layerOrderNumbers/sourceOrderNumbers/layerIds/sourceIds` 维护（`SimulationParameters.h:20-24`）。代价：每次求值对每个启用图层做一次坐标修正、权重与混合，即 O(启用图层数)；`numLayers=0` 时仅一次比较（默认关闭），开满 20 层时每个被参数化的高频调用（如每对象的摩擦）成本 ×20 [推断]。

---

## 3. 演化机制

### 3.1 基因组：从 TLS 表示到运行时细胞

基因组的运行时形态已在 §1.4.7；构造过程：

1. **构造逻辑**：构建器在 `ConstructorProcessor.cuh:454-665` 中沿 `Gene` 的节点图推进；`ShapeGenerator.h` 给出几何生成：`ShapeGeneratorResult { angle; numAdditionalConnections; requiredNodeId[3]; requiredNodeAngle1/2[3]; }`（`:6-14`），支持 8 种形状（`:73-95`），`generateNextConstructionData`（`:54-71`）产出下一节点相对角度。
2. **基因到细胞的映射**：`Node.nodeIndex`、`Gene.geneIndex` 被写入每个新建 `Cell`；`Node.neuralNetwork`（`NeuralNetGenome`）拷贝到运行时 `NeuralNet`；`Node.cellType/cellTypeData/constructor` 同理。
3. **网络构造**：每个 Node 自带完整的 12×16 神经网络基因型（192 个 int8 权重 + 12 偏置 + 12 激活函数 + 6 连接权重）。连接权重在每次 `calcSignal` 时以“连接序号 `connIdx`”索引，所以连接顺序（`angleFromPrevious` 维护的环形顺序）影响突触强度语义 [推断]。
4. **清理**：每次变异后 `GeneGraphProcessor` 去掉从最后节点不可达的节点/基因、删除环、限制 separation 基因数、更新 `transitiveNumCells`，避免无效基因组膨胀。

### 3.2 变异与“适应度选择”

ALIEN **没有显式的 fitness 函数或选择算子**。选择完全由生态动态完成（隐式适应度）：能量获取/消耗、死亡概率、捕食、辐射、构造失败等决定谁能存活并留下后代 [推断]。可配置的“压力旋钮”包括 `cellDeathProbability`、`minCellEnergy`、`normalCellEnergy`、`maxCellAge`、`radiation*`、`attacker*`、`newLineageThreshold` 等（`SimulationParameters.h:119-185`）。

变异发生点：
- `constructor_mutate`（每个细胞函数步，即 6 tick）对“产生新生物”的构建器触发 `mutateGenome`；`createsNewCreature = separation || geneIndex==0`（`ConstructorHelper.cuh:58-61`）。也就是说**子代只在分支分离或根基因时变异**；
- `mutateCell` 可对单个细胞变异（`:246-271`）；
- 变异通过 `MutationProcessor::applyMutations` 完成（§2.9），累积量记入 `Creature::accumulatedMutations`；当 `accumulatedMutationsInLineage > newLineageThreshold` 时产生新 `lineageId`（`MutationProcessor.cuh:2576-2599`）——这既是谱系统计的分界，也是“物种形成”的粗粒度代理。
- `MutationRates` 中多数率带两个变体（按节点/按基因），并由 meta 参数 sigma（默认全 0，需用户开启，`SimulationParameters.h:136-163`）控制其自身变异；`applyMetaMutations` 控制 genome 是否参与。

### 3.3 种群与生态互动

- **生成点**（SpawningPoint）是种群入口：Collecting 模式接收生物播撒的基因组；`selectGenomesForUptake` 通过 `atomicMax` 的随机键实现均匀抽样；`restrictToColors` 过滤；`exchangeGenome` 与 `addGenome` 维护 FIFO 池；`tryCreateSeed` 消耗能量与 `externalEnergy` 生成种子。
- **互动网络**：传感器（64 射线检测能量/自由细胞/生物）→ 神经网络输出 → 肌肉（运动）+ 攻击者（捕食）+ 通信器（信息）+ 记忆细胞 + 注射器（水平基因转移/劫持）+ 重连器/消化器/仓库等。攻击受 `attackerFoodChainColorMatrix` 控制；注射者克隆目标基因组并改写构造器。
- **谱系统计**：`SimulationStatistics`、`LineageIdMap`（`source/Engine/Impl/Kernels/LineageIdMap.cuh:16-133`：容量 `1<<18` 开放寻址，Knuth 哈希 2654435761，`atomicCAS` 插入）；统计项含每谱系/每生物对象数、能量、突变数、攻击能量、肌肉活动等（`StatisticsEntry.h`）。每 10 tick 更新一次（`EvolutionStatisticsUpdateInterval=10`，`SimulationCudaFacade.cu:63`；调用点 `:484-493` 的 `takeUpGenomesBySpawningPointsIfDue` 也按此节奏）。GC 在负载 0.5 触发（`SimulationStatistics.cu:87-92`、`SimulationStatistics.cuh:114`、`.cu:107-111`）；`StatisticsService.cpp:13` 的 `MaxSamples=1000`，时间线用减半压缩（`:124-169`），灭绝谱系会从样本中移除（`:49-68`）。

### 3.4 随机数与确定性

- **设备 RNG**（`CudaNumberGenerator.cuh`）：
  - `init(size)` 要求总数为 2 的幂（`:27`）；主机生成随机 `int` 表并用 `cudaMemcpy` 上传；
  - 主机端填充序列：`getRandomNumbers_host` 用 C `rand()`，结果缓存在静态 `std::map<int, vector<int>>` 并加互斥锁（`:114-128`）；**全仓库没有 `srand` 调用**，因此主机表取决于 CRT 默认种子（通常为 1）——表内容在单次运行间可复现；
  - 设备端取数：`atomicAdd(_currentRandomNumberIndex, 1u) & _indexMask`（`:130`）——**消费顺序由线程调度决定**，因此**多线程竞争下不可复现**；
  - `randomForAllThreads()` 先在线程块/warp 内 `cg::coalesced_threads` + shfl 做“一次取数、广播”（`:82-91`），减少原子竞争；
  - 两张表：主表 `1<<25`、次表 `1<<20`（`SimulationData.cu:28-29`）；“低概率事件”通过主次两个随机数组合判定（注释 `SimulationData.cuh:51-52`）。
- 文档也承认：两次运行可产生不同结果（`resources/docs/evolution.md:50`）。**结论：ALIEN 的随机是“统计可复现、逐次不保证”**；没有“种子输入 + 确定性调度”的严格复现机制。对 WorldBox-like：若需回放/联机一致，必须改为“按实体/按 tick 的确定性哈希 RNG”（例如 `hash(seed, timestep, entityId, counter)`），避免 `atomicAdd` 全局索引。

---

## 4. 调度与性能

### 4.1 线程模型

- `SimulationFacadeImpl::newSimulation` 创建一个 `std::thread(&EngineWorker::runThreadLoop)`（`source/Engine/Impl/SimulationFacadeImpl.cpp:36`）。
- `EngineWorker::runThreadLoop`（`EngineWorker.cpp:399-433`）：每轮 `selectDeviceForCurrentThread`；若 `!syncSimulationWithRendering && _accessState == 0` 则 `calcTimesteps(1, false)`（一步）；随后 `measureTPS`（200ms 窗口，`:647-665`）、`slowdownTPS`（`:667-685`）、处理作业队列。主循环（GUI 渲染线程）通过 `EngineWorkerGuard` 自旋锁（`:687-712`，渲染拷数 500ms 超时，其余 7s 超时）取得 `_accessState` 并触发拷贝。原子变量 `_accessState`（0/1/2）见 `EngineWorker.h:156-158`。
- 所以 ALIEN 是“**模拟线程 + 渲染线程**”两线程模型：模拟线程连续跑步，渲染线程周期性取帧；通过 `syncSimulationWithRendering` 可切换为与渲染同步。

### 4.2 CUDA Graph 与缓存

- 键 `CudaGraphConfig { timestepMod3; executeCellFunction; hasLayers; rigidityEnabled; numBlocks; }`（`SimulationKernelsService.cuh:14-24`）；预览键 `CudaGraphPreviewConfig { timestepMod3; executeCellFunctions; detailSimulation; numBlocks; }`（`:27-36`）。
- 捕获：`cudaStreamBeginCapture(_stream, cudaStreamCaptureModeGlobal)` → `launchTimestepKernels` → `cudaStreamEndCapture` → `cudaGraphInstantiate` → 存入 `_graphCache[config]`（`SimulationKernelsService.cu:176-196`）。
- 执行：`calcTimestep`（`:198-233`）：普通模式查缓存→缺失则捕获→`cudaGraphLaunch(graphExec, _stream)`→`cudaStreamSynchronize(_stream)`。**debug 模式**（`GlobalSettings::isDebugMode()`）绕过图，逐 kernel 启动并 `cudaStreamSynchronize`（`:169-174`），以便 KernelTracer 精确定位崩溃 kernel。
- 缓存失效：`prepareForSimulationParametersChanges`（`SimulationKernelsService.cu:421-438`）销毁全部 `graphExec` 并重置密度等；参数改动因此触发一次重捕获。`numBlocks`、图层、刚性、`timestep%3`、`timestep%6` 任一变化都换键，缓存上限很小（组合数有限 [推断]）。
- GC 在图外（`:231-232`）：注释明确“由于动态行为 GC 不能放进图里”——因为需 `cudaDeviceSynchronize` + 主机分支决定是否整堆压缩。

### 4.3 每 tick 的同步点（主机侧阻塞）

按时间顺序列出每步/周期性同步（均为阻塞，不重叠）：

| 时机 | 同步操作 | 锚点 |
|---|---|---|
| 每 tick | `syncAndCheck()` = `cudaDeviceSynchronize()` + `cudaGetLastError` | `SimulationCudaFacade.cu:867-871, 945` |
| 每 tick | 图启动后的 `cudaStreamSynchronize(_stream)` | `SimulationKernelsService.cu:228` |
| 每 tick | GC：`cudaDeviceSynchronize()` + `copyToHost(_cudaBool)` | `GarbageCollectorKernelsService.cu:28-29` |
| 每 tick（条件） | 外能回写：若存在外部能量/回流/生成点，则每 tick D2H `externalEnergy`（`cudaMemcpy`），有变化再 `cudaMemcpyToSymbol` 整个 `SimulationParameters` | `SimulationParametersUpdateService.cu:81-91`、`:955-959` |
| 每 tick（条件） | 参数变化：`memcpyToSymbol` + `prepareForSimulationParametersChanges` | `SimulationCudaFacade.cu:1074-1088` |
| 每 10 tick | 容量检查 `shouldResize_host`（多次 D2H）；需要则整堆复制/扩容 | `SimulationCudaFacade.cu:948-951, 971-1001`；`SimulationData.cu:49-57` |
| 每 10 tick | 统计更新（含 D2H 读取）；`takeUpGenomesBySpawningPointsIfDue` | `SimulationCudaFacade.cu:63, 484-493`、`:948-969` 尾部 |
| 每 10 tick | 统计累加器 GC 判定 `isLineageAccumulatorGCNeeded`（D2H） | `SimulationStatistics.cu:87-92` |
| 参数变更时 | 销毁 graphExec、重置密度 | `SimulationKernelsService.cu:421-438` |

可见每 tick 至少 3 次同步（图启动同步、`syncAndCheck`、GC 布尔量），外加 `_stream` 与默认流混用导致的隐式串行。对大规模模拟，这是最大的调优空间。

**参数更新**：`SimulationParametersUpdateService::integrateChanges` 把 GUI 改动整合进 `SimulationParameters` 再 `cudaMemcpyToSymbol`；其中有一处复制粘贴 bug：第 29 行 `numRadiationSources = min(numLayers, numLayers)`（应为 `numSources`），见 `SimulationParametersUpdateService.cu:29`。图层位置/辐射源每步由 `updateSimulationParametersAfterTimestep` 推进（`:42-94`）。

### 4.4 分频（每个 kernel 多久跑一次）

| 频率 | 内容 |
|---|---|
| 每 tick | 物理、能量流、细胞状态、摩擦、结构操作、incTimestep、GC、参数更新、外能 D2H |
| 每 3 tick（`timestep % 3 == 0`） | 角度力（`calcConnectionForces` 的 `angular=true`）、内部摩擦、刚性簇 8 kernel |
| 每 6 tick（`TIMESTEPS_PER_CELL_FUNCTION`） | 全部细胞类型函数、神经网络、构建器、基因图清理、突变、传感器/攻击者/肌肉等（`executeCellFunction`） |
| 每 10 tick | 扩容检查、演化统计、`takeUpGenomesBySpawningPointsIfDue` |
| 每 100 ticks | 细胞头更新（`timestep % 100 == 0/1`）与 `confirmOffspring`（`CellProcessor.cuh:175-255`） |
| 每 60 ticks 循环（逐连接） | 细胞能量流选连接：`i = (timestep % 60) % numConnections`（`CellProcessor.cuh:294-298`） |

分频全部通过 `CudaGraphConfig` 键在捕获期固化，因此不同余数的图互不干扰。

### 4.5 启动配置与 GPU 选择

- `KernelLaunchSettingsService`：`numBlocks = max(1024, SM_count * 128)`（`KernelLaunchSettingsService.cu:46-51`）；`fluidWarpsPerBlock` 通过对 `cudaNextTimestep_physics_calcFluidForces` 在 1..16 warps/block 间的占用率扫描选出（`:53-68`）。
- 默认 `numBlocks=16384`（仅当 `SettingsForSimulation` 未覆盖时，或远小于 SM 推导值时 [推断]）。
- `SimulationKernelsService` 在初始化时完成 CUDA 设备选择（`SimulationCudaFacade.cu:783-844`）：优先 `preferredGpu`、按显存/名称等打分；Vulkan 侧用设备 UUID 匹配同一 GPU（`VulkanContext.cpp:768-776, 801-862`），并尽量让 Vulkan 打分偏向引擎 GPU（+1000）。
- 网格块大小多为 8/16/32/64；只有 `constructor_construct` 每 block 1 线程、`prepare`/`incTimestep` 单线程。`calcFluidLaunchConfig`：`blocks = max(1, numBlocks / warpsPerBlock)`、`threads = warpsPerBlock * 32`（`SimulationKernelsService.cu:45-49`）；近固体粒子：`blocks = max(1, numBlocks/16)`、`threads = 128`（`:52-57`）。

### 4.6 Profiling 与文档中的性能数字

- **KernelProfiler**（仅 debug 模式，`KernelProfiler.h:23-79`、`KernelProfiler.cpp:97-116,143-201`）：记录每次 kernel 起止 wall-clock（含 launch/sync），每 1 秒重写报告文件；按 Simulation/Rendering/Other 分类；每 kernel 给出 calls、total ms、avg µs、占比、blocks、threads。报告“定期重写，进程被杀也能保留”。
- **KernelTracer**（`KernelTracer.cpp:11-121`）：无缓冲文件，10 项环形缓冲、160 字节记录；先写一条 "running" 记录，以便定位挂起的 kernel。
- **KernelLauncher 的 debug 分支**（`KernelLauncher.cuh:29-47`）：每次启动后 `cudaDeviceSynchronize` + 记入 profiler/tracer。CLI 的 `--debug/-d` 打开（`App/Alien-cli/CommandLineParser.cpp:43-51`）；`--plain` + `-t` 是“测量 TPS 最准确模式”；`runSimulation` 用 wall time 算 TPS（`App/Alien-cli/Main.cpp:214-232`）。
- **Profiling 上下文报告**（`SimulationCudaFacade.cu:1003-1072`）：GPU 名、CC/SM 数、显存、已申请 MB、numBlocks、世界大小、smoothingLength、对象数/粒子数/堆用量与容量、每 block 对象数、流体 kernel 的常驻 warp/SM 表、寄存器/shared/local 用量，用于判断是否 memory-bound。
- **文档中的数字/宣称**（无公开基准表，均为自述）：
  - README：“millions of particles in real time”（`README.md:33,41`）；“15 cell types”（`README.md:50`，实际枚举为 14 个含 Base/Void，`CellTypeConstants.h` [推断：口径差异]）；“hundreds of thousands of objects”（`README.md:94`）。
  - `resources/docs/watch-a-world.md:26-31`：对象数从 39K 到 261K 的示例；`:116`：“At 500 time steps per second, one million time steps take about half an hour”。
  - `resources/docs/evolution.md:15-19`：134M/78M/45M/38M/17M/19M 步时间点快照（长跑规模证明）。
  - `RELEASE-NOTES.md:5`（“faster simulation of large worlds”）、`:74`（“simulation kernels optimized, especially for Blackwell GPUs”）、`:281`（“memory consumption reduced (~10%)”）。
  - 结论：README 的“百万粒子实时”是自述且无机器配置/分辨率说明；本项目**没有可复现的官方 benchmark 表**。可迁移的量化只有“5 步/s 至 500 步/s 量级视规模”和“每 tick 3+ 次同步”的架构事实。

### 4.7 预览（Preview）模式

`_settingsForPreview` 关闭摩擦（0.01）、把 `maxVelocity` 降到 0.02、辐射清零、世界 10000×200、`numBlocks=16`（`SimulationCudaFacade.cu:545-556`）；`calcTimestepsForPreview` 临时把预览参数拷入 constant memory，跑完恢复（`:568-602`）；有独立 `_previewGraphCache`（`SimulationKernelsService.cu:235-412`）与图内清理；预览渲染只取 `PreviewCapacityGpu` 规模的子集。这是“同构模拟、不同规模”的复用，避免为预览写第二套内核。

### 4.8 架构层面的瓶颈观察（据代码结构，[推断]）

1. **同步墙**：每 tick 至少 3 次主机-设备同步（§4.3）。在对象数不大时，吞吐上限往往由“同步往返延迟”而非算力决定。
2. **启动开销**：正常模式用 CUDA Graph 把满配最多 58 次 kernel 启动合并成一次 `cudaGraphLaunch`；但 `--debug` 模式每个 kernel 后同步，TPS 与正常模式不可比（`KernelLauncher.cuh:29-47`）。测 TPS 时应使用 `--plain`（`CommandLineParser.cpp:50`）。
3. **显存带宽优先**：40 字节 `LightObject` 邻居镜像（`Entities.cuh:832-874`）、192 字节 int8 权重（`NeuralNetWeight.h:42`）、`TempValue` 分时复用、`Object` 按 32 字节对齐避免首成员跨扇区（`Entities.cuh:663` 注释）。`reportProfilingContext`（`SimulationCudaFacade.cu:1003-1072`）专门输出每 block 对象数、流体 kernel 的常驻 warp/SM 与寄存器/shared/local 用量，说明作者是按 memory-bound 与占用率调参。
4. **过订阅块数**：`numBlocks = max(1024, SM*128)` 远大于同时驻留能力，形成块队列；配合 8/16 线程的小 block，把细粒度工作铺满 SM，代价是每块固定开销高。
5. **原子与上限**：SPH 用 warp `cg::reduce`；对象网格用 CAS 链（链长上限 10）；粒子/统计用原子表；稠密区会退化，需要另设上限或回退路径。
6. **固定底座**：132 MiB 的双随机表意味着“每世界实例”无法低成本多开；如果做“多世界并行”，要重新设计 RNG 存储（例如按块的小型状态而非全局大表）。

---

## 5. 渲染互操作（CUDA-Vulkan 零拷贝）

### 5.1 几何缓冲区与顶点数据

- 10 类 `GeometryBufferType_`（`source/Engine/Impl/Geometry/GeometryBuffers.h:129-143`）：对象、流体粒子、位置、连线索引、三角形索引、选中连接、攻击事件、爆炸事件、阴影网格等；配套 `ElementSizes[]`/`MinCapacities[]`（`:148-161`）。
- 顶点结构（`GeometryBuffers.h:26-99`）：`ObjectVertexData`（pos[3], color[3], state, highlight, activity, digestion, food）、`FluidParticleVertexData`、`LocationVertexData` 等。`state` 把 `cellType | objectType<<8 | isolated<<16` 打包（`GeometryKernels.cu:291` 附近 [推断]），让 shader 一次拿到多种语义。
- 缓冲容量策略：`updateNumObjects` 把容量设为 `max(numObjects*2, MinCapacities)` 并 `++allocationId`（`GeometryBuffers.cpp:40-55`）；`allocationId` 变化是 CUDA 侧重导入（re-import）共享内存的唯一触发条件（§5.2）。

### 5.2 CUDA-Vulkan 零拷贝链路

1. **Vulkan 侧导出共享内存**（`source/Rendering/Impl/VulkanContext.cpp`）：
   - 平台句柄类型：Win32 `VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT`；POSIX `OPAQUE_FD_BIT`（`:35-41`）；
   - `createBuffer` 时附加 `VkExternalMemoryBufferCreateInfo` / `VkExportMemoryAllocateInfo` / 专用分配信息（`:195-273`）；
   - `exportMemory`（`:296-305`）与 `exportSharedHandle`（`vkGetMemoryWin32HandleKHR` / `vkGetMemoryFdKHR`）：注释指出 NVIDIA 驱动在句柄仍被引用时关闭会导致问题，因此句柄保持打开直到 buffer 销毁（`:968-997`，注释在 `:970-971`）；
   - 是否支持共享：`_memorySharingSupported = sameGpuAsEngine && hasExtension(ExternalMemoryExtensionName)`（`:846-847`），`sameGpu` 基于 VkPhysicalDeviceIDProperties 的 UUID 与引擎 GPU UUID 比较（`:768-776`），Vulkan 设备打分对同 GPU 加 1000（`:823`）。
   - `_VulkanGeometryBuffers::_shareable = isMemorySharingSupported() && GlobalSettings::isInterop()`（`source/Rendering/Impl/VulkanGeometryBuffers.cpp:115-117`）；共享/上传（`:35-61`）与 `prepareForRendering`（`:63-87`，staging→device 拷贝 + barrier）、`reallocate`（`:94-113`）。
2. **CUDA 侧导入**（`source/Engine/Impl/CudaGeometryBuffers.cu`）：
   - `cudaImportExternalMemory`（不透明 Win32/FD 句柄）→ 专用分配标志 → `cudaExternalMemoryGetMappedBuffer`（`:12-103`）；
   - 只有 `allocationId` 变化时才重新导入（`:52-70`）；
   - 主机回退路径：`allocateDeviceBuffers` + `copyDeviceBuffersTo`（逐 buffer `cudaMemcpy` D2H + 上传）。
3. **数据流**：`SimulationCudaFacade::copyBuffersFromCudaToRenderer`（`SimulationCudaFacade.cu:152-181`）：
   `checkAndProcessSimulationParameterChanges` → `correctPositionsForRendering` → `getNumRenderObjects`（9 个计数 kernel，先传 nullptr 再 D2H 计数，`GeometryKernelsService.cu:106-135`）→ `updateNumObjects` → 若可共享：`importSharedMemory` + `extractObjectData` + `syncAndCheck`；否则：设备缓冲 + `extractObjectData` + 同步 + `copyDeviceBuffersTo` → `restorePositions` → `syncAndCheck`。
   - `_shareable` 为真时，Vulkan 缓冲区就是 CUDA 写入的同一块显存，**零拷贝**；为假时退回“CUDA 写设备缓冲再由 Vulkan 上传”的两段拷贝。
4. **互操作自检**：`checkInterop`（`RenderingFacadeImpl.cpp:46-66`）在初始化时把 `0xA5A5A5A5` 写进导入缓冲（`GeometryKernelsService.cu:59-89`：64 个 uint32 `cudaMemset` 进导入缓冲），再从 Vulkan 侧读回验证，决定是否启用 interop；失败自动回退主机共享路径。`GlobalSettings` 中 interop 默认关闭（`GlobalSettings.cpp:212` 附近），GUI 提供 `--no-interop`（`Apps/Alien/Main.cpp:43-46`）；`setUpRendering` 时传入引擎 GPU UUID（`RenderingFacadeImpl.cpp:71`）。

### 5.3 渲染数据提取（`GeometryKernels.cu`、`GeometryKernelsService.cu`）

`GeometryKernelsService::extractObjectData`（`GeometryKernelsService.cu:137-219`）一次提交的 kernel 序列：
`cudaExtractObjectData` → 4 趟固体轮廓平滑（`SolidOutlineSmoothingPasses=4`，`:18`） → 流体粒子数据 → 位置 → 生成点位置 → 选中 → 线索引 → 三角索引 → 选中连接 → 攻击事件 → 爆炸事件 → 阴影网格。

关键实现（`GeometryKernels.cu`）：
- `cudaCorrectPositionsForRendering`（`:63-86`）：环形世界的渲染位置校正，避免跨边界连线；
- `getObjectColor`（`:105-141`）/`getVertexColor`（`:143-173`）：颜色与状态到顶点色的映射；
- `updateRenderedValues`/`approach`（`:216-230`）：活动/消化/胃容量等显示值以固定响应步数（30/20/20/300）逼近目标，产生平滑动画；
- `getStomachTarget`（`:194-213`）、`getFood`（`:241-254`）；
- `getRandomValue`（`:257-264`）：Knuth/murmur 哈希，用于视觉抖动（非模拟随机数）；
- `cudaExtractObjectData`（`:267-326`）：`atomicAdd` 取输出索引；`zOffset` 由 `creature id % 1000 / 2000` 得到 [推断：按生物分层绘制]；写 `state` 打包字段；`tempValue1 = idx`（供后续连线/选中提取用）；
- `cudaSmoothSolidOutlines`（`:470-481`）、`cudaExtractLineIndices`（`:483-516`）、`cudaExtractTriangleIndices`（`:518-565`）、`cudaExtractFluidParticleData`（`:567-637`）、阴影网格 kernel（`:1036-1130`）。

`SimulationRenderer::draw`（`SimulationRenderer.cpp:71-79`）→ `VulkanFrameRenderer::drawScene` 保存回调，在真正渲染时执行（带 fence 等待）；`updateGeometry`（`:180-187`）调用 `tryCopyBuffersFromCudaToRenderer`；`SimulationRenderer::selectGraph` 在光线追踪相关图失败时回退（`:194-221`）；`renderPictureInternal`（`:114-178`）。

### 5.4 GUI 与主循环

- `MainLoopController::process`（`source/Gui/Impl/MainLoopController.cpp:100-138`）驱动每帧：渲染、更新、模拟推进；`SimulationView::draw` → `drawSimulation`（`SimulationView.cpp:48-49`）。
- `EngineWorker::tryCopyBuffersFromCudaToRenderer`（`EngineWorker.cpp:60-68`）用 500ms 超时的 `EngineWorkerGuard` 获取访问权后拷贝帧数据。
- 渲染 shader 有约 80 个头文件（`source/Rendering/Impl/Shaders/`），把对象/流体/连线/选中/阴影/攻击与爆炸事件分别绘制；`MainLoopController` 通过 `RenderingFacade` 抽象与 Vulkan 解耦。
- 纹理/缓冲的“零拷贝”仅用于 geometry buffers；窗口/ImGui 等仍走各自常规路径。

### 5.5 渲染-模拟数据契约（迁移时值得照抄）

1. **渲染不修改模拟真值**：提取在 `EngineWorkerGuard` 保护下进行（渲染线程短暂取得访问权）；提取前 `correctPositionsForRendering`、提取后 `restorePositions`，把环形世界的跨边界坐标在屏幕空间线性化，又不污染存储坐标（`SimulationCudaFacade.cu:152-181`）。
2. **复用 scratch 传递提取索引**：`cudaExtractObjectData` 把写入序号存回 `object->tempValue1`（`GeometryKernels.cu:267-326`），后续连线/三角形索引 pass 直接读取；下一次物理步会覆盖该槽，无需清理。
3. **显示值平滑与派生量预计算**：`renderedActivity/renderedDigestion/renderedStomach` 等显示缓存带独立响应常数（30/20/20/300 步，`GeometryKernels.cu:216-230`）；颜色、状态、食物份额在模拟侧就打包进位域/`state` 字，渲染 kernel 不回查基因组或细胞类型表，消除渲染期的随机访问。
4. **重分配握手**：缓冲容量按 `max(num*2, MinCapacities)` 预留且每次变化都递增 `allocationId`（`GeometryBuffers.cpp:40-55`）；CUDA 侧只在 `allocationId` 变化时重新导入外部显存（`CudaGeometryBuffers.cu:52-70`）。两边以该单调 ID 为唯一契约键，避免悬空映射。

---

## 6. 常量、默认参数与数据结构速查

### 6.1 全局常量（`source/Data/EngineConstants.h:7-34`）

| 常量 | 值 | 用途 |
|---|---|---|
| `MAX_OBJECT_CONNECTIONS` | 6 | 邻接表上限（`Object::connections[6]`） |
| `STANDARD_NEURONS_PER_CELL` / `MEMORY_NEURONS_PER_CELL` / `TELEMETRY_*` | 8 / 4 / 4 | 神经网络 I/O 维度 |
| `NEURAL_NET_INPUTS` / `NEURAL_NET_OUTPUTS` | 16 / 12 | 输入 8+4+4；输出 8+4 |
| `MAX_COLORS` | 10 | 颜色数 |
| `MAX_CELL_MEMORY_ENTRIES` | 32 | 记忆细胞容量 |
| `WARP_SIZE` / `MAX_FLUID_WARPS_PER_BLOCK` | 32 / 16 | 流体 warp 配置上限 |
| `TIMESTEPS_PER_CELL_FUNCTION` | 6 | 细胞函数/神经网络分频 |
| `MAX_LAYERS` / `MAX_SOURCES` | 20 / 40 | 图层与辐射源上限 |
| `TRIGGER_THRESHOLD` | 0.1 | 手动触发/记忆门阈值 |
| `CELL_UPDATE_INTERVAL` | 100 | 头更新间隔 |
| `PREVIEW_WIDTH/HEIGHT/MAX_CELLS` | 10000 / 200 / 500 | 预览世界 |

`CellTypeConstants.h` 关键值：`ObjectType` 4 种；`CellType` 14 种（含 Base、Void）；`CellState` 5 种；`ActivationFunction` 6 种；`CellEvent` 4 种；`ConstructorShape` 8 种；`ProvideEnergy` 3 种；`MaxGenesWithSeparation=2`、`SeparatedCellDistance=1.65`（`:147-148`）；连接权重 [-1,1]（`:114-115`）；基因刚度 0.05–1.0、连接距离 0.5–1.5；信号通道常量（如 `CellTypeActivation=0`、`ConstructorSuccess=4`、`SensorFoundResult=0`、`SensorAngle=1`、`SensorMass=2`、`SensorDistance=3`、`MuscleAngle=1`、`AttackerSuccess=2`、`InjectorSuccess=1`、`ReconnectorSuccess=2`、`MemoryReadWriteAction=0`、`CommunicatorAngle=1`、`CommunicatorDistance=3`）。

### 6.2 `SimulationParameters` 默认值摘录（`source/Data/SimulationParameters.h`）

| 参数 | 默认 | 行号 |
|---|---|---|
| `timestepSize` / `smoothingLength` | 1.0 / 0.8 | `:87-88` |
| `viscosity` / `pressure` / `friction` / `innerFriction` / `rigidity` | 0.1 / 0.1 / 0.001 / 0.6 / 0 | `:89-93` |
| `maxVelocity` / `maxForce` / `minObjectDistance` / `maxBindingDistance` | 2 / 0.8 / 0.3 / 3.6 | `:96-99` |
| `objectFusionVelocity` / `maxAcceleration` / `maxForceDecayProbability` | 0.1 / 0.4 / 0.2 | `:100-102` |
| `radiationAbsorption` / `radiationProbability` / `radiationVelocityMultiplier` / `perturb` | 1.0 / 0.03 / 1.0 / 0.5 | `:107-116` |
| `maxCellAge` | Inf | `:119` |
| `minCellEnergy` / `normalCellEnergy` / `cellDeathProbability` | 50 / 100 / 0.001 | `:121-123` |
| `maxRawEnergyConductivity` / `maxRawEnergyConversion` / `maxRawEnergyThresholdForConduction` | 3.0 / 0.1 / 100 | `:176-178` |
| `attackerEnergyCost` / `attackerStrength` / `attackerRadius` | 0 / 0.05 / 2 | `:166-171` |
| `attackerMaxRawEnergyThreshold` / `attackerCreatureSensorRange` | 2.0 / 5.0 | `:172-173` |
| `defenderAntiAttacker` / `defenderAntiInjector` | 0.5 / 0.5 | `:181-182` |
| `injectorEnergyCost` / `injectorRadius` | 250 / 3 | `:185-186` |
| `muscleEnergyCost` / `muscleAcceleration` | 0 / 1.0 | `:189-190` |
| `sensorRadius` | 255 | `:196` |
| `depotEnergyTransferUnit` / `depotStorageLimit` | 2.0 / 500 | `:199-200` |
| `reconnectorRadius` | 2 | `:203` |
| `detonatorRadius` / `detonatorChainExplosionProbability` | 10 / 0.2 | `:206-207` |
| `externalEnergy` | 0 | `:52` |
| `externalEnergyInflowForConstructor` / `...ForSpawningPoints` / `...ForSources` | 50 / 50 / 100 | `:53,56,57` |
| `BackflowFactor` / `BackflowLimit` | 0 / Inf | `:58-59` |
| `newLineageThreshold` | 0.25 | `:133` |
| meta-mutation sigmas | 全 0 | `:136-163` |

> 体积估算：`SimulationParameters` 含 13 个基础参数 + 20 组按层/源/颜色数组（`MAX_LAYERS=20`、`MAX_SOURCES=40`、`MAX_COLORS=10`），放进 `__constant__`（设备常量区上限 64KB）估算约 30–50KB [推断，未运行 sizeof 验证]。

### 6.3 数据结构快速索引

| 结构 | 文件:行 | 备注 |
|---|---|---|
| `SimulationData` | `SimulationData.cuh:19-67` | 按值进 constant memory |
| `Entities` | `Entities.cuh:876-888` | 三组指针数组 + Heap |
| `Array<T>` / `Heap` / `UnmanagedArray` | `Array.cuh:16-170 / 172-205 / 207-280` | 设备驻留头；对齐 32 |
| `Object` / `Cell` / `Creature` / `Energy` / `SpawningPoint` | `Entities.cuh:664-791 / 564-653 / 448-524 / 15-44 / 801-829` | |
| `NeuralNet` / `NeuralActivity` | `Entities.cuh:53-59 / 424-428` | int8 权重 |
| `LightObject` | `Entities.cuh:832-874` | 40B 邻居镜像 |
| `Genome` / `Gene` / `Node` / `MutationRates` | `Genome.cuh:312-338 / 340-455 / 482-496 / 457-480` | |
| `TOs` / 各 TO 记录 | `TOs.cuh:545-567 / 14-23,416-543` | 索引化交换格式 |
| `ObjectGrid` / `OccupancyGrid` / `SolidGrid` / `EnergyParticleGrid` / `DensityGrid` | 同名 `.cuh` | 空间/环境网格 |
| `CudaNumberGenerator` | `CudaNumberGenerator.cuh:21-137` | 2^25 主表、原子索引 |

### 6.4 显存预算粗算（均为 [推断]，未用运行期日志核对）

| 项 | 依据 | 估算与含义 |
|---|---|---|
| 主随机表 | `1<<25` 个 int × 4B（`SimulationData.cu:28`） | 128 MiB（源码注释标“~134 MB”）；不论世界大小固定占用 |
| 次随机表 | `1<<20` 个 int × 4B（`SimulationData.cu:29`） | 4 MiB |
| 对象指针数组 | 初值 100,000 × 8B（`SimulationCudaFacade.cu:107`） | 0.8 MB |
| 对象堆 | 初值 `heap = 10,000,000` 字节（同上） | 10 MB；按 `Object ≈ 500B` 仅够约 2 万对象，10 万对象需约 50MB；堆在用量 > 容量×0.5（5MB）时触发扩容，新容量 `(cap+delta)*3`（`SimulationData.cu:141-148`），所以实际会很快涨到数十 MB |
| 能量粒子 | 初值 100,000 格 × `Energy ≈ 48B` | 约 4.8 MB |
| `NeuralNet` | 每细胞一份，约 300B | 10 万细胞约 30MB 量级（若在堆内则与对象堆合并计算） |
| `processMemory` | 上界公式 `(sizeof(StructuralOperation)+sizeof(CellTypeOperation)*CellType_Count+sizeof(Genome*)+200)*(cellsCap+1000) + sizeof(int)*particlesCap + 32`（`SimulationData.cu:135-138`） | 每细胞容量对应常数项约数百字节 × `CellType_Count(14)`，100k 容量下可达 70–120MB 量级，是容易被忽视的大头 [推断] |
| 统计 | `LineageIdMap` `1<<18` 槽（`LineageIdMap.cuh`）；`_lineageStatisticsEntries` 容量 `2<<18`（`SimulationStatistics.cuh`） | 哈希表数 MB；统计条目按每条数十字节估算可达数十 MB [推断] |
| 渲染缓冲 | 10 类 geometry buffer、容量 `max(num*2, MinCapacities)`（`GeometryBuffers.cpp:40-55`） | 随实体数与顶点结构而定；Vulkan 与 CUDA 共享同一块分配时只计一份 |

这张表解释了两个设计现象：一是 RNG 表（132 MiB）对 10 万对象级模拟是最大固定开销；二是 `processMemory` 上界随容量线性增长，扩容不仅影响主数组，也影响临时内存。

---

## 7. 可迁移到自研 WorldBox-like 的 GPU 大规模模拟设计原则

以下“原则”以 ALIEN 的实际取舍为素材，面向“自研 WorldBox-like（格子世界 + 大量单位/生态模拟 + 可视化）”的 GPU 架构：

1. **SoA 与 AoS 分层**：热循环（邻域/物理）读 40B 的 `LightObject` 镜像；冷数据（500B 的 `Object`/`Cell`）只在需要时按指针访问。迁移做法：为每类实体建紧凑“热视图”（pos/vel/density/type/flags 等 32–64B），主结构体保持字段按访问频率排序与 32B 对齐（`alignas(32)` 避免跨扇区）。
2. **扁平索引 + 双缓冲导出格式（TO 思想）**：把“运行时指针图”与“持久化/交换格式”彻底分离。存档、撤销、预览世界、网络传输都只认索引化扁平数组；GPU 内指针永不出设备。可显著减少序列化与调试成本。
3. **设备驻留数组描述符**：容量/长度/基址放设备内存，使 kernel 可自己追加元素、扩容只改指针值晶，且对 CUDA Graph 友好。前提是把“主机需读长度”的调用压缩到低频（扩容/统计/存档）。
4. **显式内存池 + 分代 GC**：指针数组每步压缩（O(N)、必做）+ 堆按占用率阈值整堆压实（O(N+E)、条件做）。若使用“槽位+代际 ID”的稳定句柄，则可省掉堆压实与指针重写，代价是额外间接层；ALIEN 选择了直接指针 + 重写，换取访问速度。对 WorldBox-like 若单位数量在 10^5–10^6，建议直接使用索引句柄（u32 槽位 + 复用代际）或分区池，避免全堆重写 [推断]。
5. **数组按“主实体”分桶并跨类借容量**：`calcArraySizes` 让 cell/particle 容量互相借 30%，扩容时统一走 GC 路径（`resizeTempObjects → copy → swap`），把扩容实现的复杂度压到一套代码里。
6. **空间索引用“格子网格 + 位图粗筛”**：`ObjectGrid`（哈希桶 + 40B 记录）用于对象邻居查询；`OccupancyGrid`（8×8 tile + 32 粗块双层位图）用于“某区域有无固体”的快速布尔查询；`SolidGrid` 额外缓存最大可达半径；`DensityGrid` 把每色计数压进 64 位字。迁移时可按查询类型分别建索引，而不是一个万能网格。
7. **固定频率分相（tick 相位）**：把昂贵的逻辑（神经/构建/感知/统计）放到 `% 6`、`% 10`、`% 100` 相位；CUDA Graph 缓存键显式包含相位余数，避免动态分支。相位表本身就是一张“系统设计说明书”。
8. **确定性与可复现性单独设计**：ALIEN 的 `atomicAdd` 随机索引天然不可复现。自研时若需要回放/存档一致，用无锁的唯一随机流：`hash(worldSeed, timestep, entityId, purpose)` 生成随机数，而非全局原子计数器。
9. **主机-设备传输批量化、异步化**：ALIEN 的同步传输是明显短板。自研应使用 pinned staging buffer + 至少两条流（模拟 + 拷贝/渲染提取）+ CUDA event，将每 tick 的 `externalEnergy`、计数读回合并为周期性的批量 D2H。
10. **零拷贝渲染适合“大而静态”的缓冲**：ALIEN 用 Vulkan 外部内存导出 + CUDA 导入，省去整帧显存→主机→显存拷贝；同时保留“CUDA 设备缓冲 + 主机上传”的完整回退路径，并在启动时做写读校验（0xA5 模式）来自动判定是否启用。自研若有 Vulkan/DX12 渲染，值得照搬这套“能力探测 + 自检 + 回退”结构。
11. **每个细胞自带小网络**：12×16 int8 权重仅 192 字节，整个 `NeuralNet`（含偏置、激活函数、6 个连接权重）约 300 字节/细胞，10 万细胞也只是约 30MB 量级的权重数据；相比“全局 brain 对象”，它把神经计算嵌入细胞数据流，省去对象管理。自研若要“每个单位一个小决策网络”，可考虑同样思路（固定小矩阵、量化权重、每单位自带）。
12. **演化不设适应度函数**：ALIEN 把选择交给能量收支 + 死亡概率 + 捕食/被食 + 辐射 + 构造成功率组成的“物理生态”。这适合沙盒而非目标优化；若自研需要定向进化，需另加显式 reward/选择层。
13. **把“可被上帝之手覆盖的常量”做成参数化类型**：`BaseLayerParameter<T>` 让基础值可在世界任意位置被至多 `MAX_LAYERS=20` 个图层（圆形/矩形、衰减半径、不透明度）覆盖，且 `numLayers=0` 时求值近乎零成本（`ParameterCalculator.cuh:40-52`）。自研若希望后期无痛加入“区域重力/温度/辐射带”，应尽早采用这种“基础值 + 图层 + 颜色”的统一参数封装，而不是在 kernel 里堆特判。
14. **同构预览与快照**：预览世界复用同一 `SimulationData`、同一套 kernel 与同一 `CudaGraphPreviewConfig`，只改 `numBlocks`、容量、世界尺寸与参数；加 TO 快照（`TemporalControlService` 最近 20 步）即可实现“长世界预览 + 时间回溯”，无需第二套模拟器。自研应坚持“一个模拟内核，多套规模/配置”。
15. **缓存键显式列举**：把影响启动序列的全部条件（相位余数、开关、块数）收进 `CudaGraphConfig` 并作 map key，可以杜绝“复用错图”的隐蔽 bug；代价是组合数，ALIEN 通过枚举受限组合（`timestep%3`、`%6`、图层开/关、刚性开/关、块数）控制规模（`SimulationKernelsService.cuh:14-24`）。

---

## 8. 避坑清单（基于 ALIEN 源码证据）

| 类别 | 问题（证据） | 影响/建议 |
|---|---|---|
| 逻辑 bug | `processSpawnedSeeds` 用 `return` 而非 `continue`（`ConstructorProcessor.cuh:113-114`） | 同 block 内首个种子处理后的后续种子被跳过 [推断]；逐线程 `continue` |
| 逻辑 bug | `SimulationParametersUpdateService.cu:29`：`numRadiationSources = min(numLayers, numLayers)` | 应为 `numSources`；层数少于源数时丢源 |
| 逻辑 bug | `getConnectionIndex` 未找到返回 0（`Entities.cuh:698-707`），`continueConstructionOnBranch` 等直接使用 | 可能误改 0 号连接；应返回 -1 并检查 |
| 静默截断 | `ObjectGrid::set_block` 链长上限 10，超出对象不入网（`ObjectGrid.cuh:38-73`，遍历同样限 10） | 高密区对象被邻居查询“看不见” [推断] |
| 静默丢失 | `structuralOperations`/`energyParticlesNearSolids` 的 `tryAddEntry` 返回 -1 被忽略（`EnergyProcessor.cuh:110-127`、`ConstructorProcessor.cuh:314-343`） | 结构操作/GC 队列溢出时丢任务；应扩容重试或断言 |
| 并发覆盖 | `EnergyParticleGrid::set_block` 普通赋值 `_map[mapEntry] = entity`（`EnergyParticleGrid.cuh`） | 同格多粒子互相覆盖 [推断] |
| 计数溢出 | `DensityGrid::addFreeCell` 每色 8 位计数（`DensityGrid.cuh:79-91`） | 同格同色 >255 或总计数 >255 时溢出/进位 [推断] |
| 内存越界 | `Heap::getTypedSubArray` 对齐公式在已对齐时多算 32B（`Array.cuh:98-99`） | 堆空间浪费；估算 `processMemory` 时未计入 [推断] |
| 初始化缺口 | `PreviewCapacityTO` 7 个值对应 8 字段（`SimulationCudaFacade.cu:64-65`） | `spawningPoints` 容量为 0 [推断] |
| 硬崩溃 | `Array::getSubArray/getNewElement` 溢出直接 `ABORT()`（`Array.cuh:139-162`） | 热路径容量规划不足即崩溃；`processMemory` 上界估计需留裕量 |
| 无效优化/死代码 | `HashMap.cuh` 的 `at()` 在循环内重新声明 `index`，探测失效（`HashMap.cuh:80`）；`HashSet` 未被包含使用；`cudaApplyCataclysm` 函数体整体注释但 API 仍循环同步（`EditKernels.cu:722-753`、`SimulationCudaFacade.cu:188-195`）；`isRandomEvent`（`MutationProcessor.cuh:2609-2616`）、`initMatrices` 参数、`MaxOperationsPerCell`、`MAX_HISTOGRAM_SLOTS`、`__constant__ kernelLaunchSettings` 声明未定义（`ConstantMemory.cuh:7`） | 维护成本与误读风险；死代码应清理或注明 |
| 同步开销 | 每 tick ≥3 次设备同步（`SimulationKernelsService.cu:228`、`SimulationCudaFacade.cu:945`、`GarbageCollectorKernelsService.cu:28`），外能每 tick D2H（`SimulationParametersUpdateService.cu:86-91`） | 主机-设备往返成瓶颈；批量/异步化 |
| 图缓存失效粒度粗 | 任何参数变化都 `prepareForSimulationParametersChanges` 销毁全部 graphExec（`SimulationKernelsService.cu:421-438`） | 每 tick 改参数（如推拉物体）会反复重捕获；应只对“影响图结构”的参数失效 |
| 随机不可复现 | 设备 RNG 用全局原子索引（`CudaNumberGenerator.cuh:130`）；主机表无 `srand`（同进程内固定、取决于 CRT） | 逐次结果不同；用确定性哈希流替代 |
| 估算误差 | `cudaEstimateCapacityNeededForGpu` 重复计对象（`DataAccessKernels.cu:1338-1388` [推断]） | 估算偏保守，浪费显存 |
| 性能测量 | Profiler 仅 debug 模式且 wall-clock 含同步（`KernelProfiler.h:23`、`KernelLauncher.cuh:29-47`）；无官方基准表 | TPS 数字不可直接对比 |
| 显存预留 | `processMemory` 上界随 `cellsCap` 线性预留（`SimulationData.cu:135-138`） | 100k 容量下可达 70–120MB 级 [推断]，扩容成本高；应改为按需增长 |
| 预览初始化 | `PreviewCapacityTO` 7 值填 8 字段（`SimulationCudaFacade.cu:65`、`ArraySizesForTOs.h:5-15`） | 预览 TO 的 `spawningPoints` 容量为 0；涉及生成点的预览导出有越界风险 [推断] |

---

## 9. 置信度、未验证项与延伸阅读

- **高置信**：所有字段表、常量、kernel 顺序、启动配置、GC 流程、TO 流程、CUDA Graph 逻辑、Vulkan 导出/导入调用链、互操作自检，均逐行读源码核对。
- **中置信（结构推得，未运行）**：`[推断]` 标记的溢出/截断/竞态后果、`processMemory` 越界、预览容量 bug、`sizeof(Object)` 约 500B（依赖注释）、`SimulationParameters` 常量内存大小、`LightObject` 优化收益。
- **未验证/未运行**：未在本机编译（项目需 CUDA + Vulkan + CMake/vcpkg，环境不满足）；未采集真实 TPS；未验证 `RELEASE-NOTES` 与 README 数字的硬件前提；`DensityGrid` 位段细节只读了关键函数；`DescConverterService`（1791 行）仅按调用点阅读，未逐字段比对 Desc↔TO 映射。
- **延伸阅读**：`reports/24-alien/REPORT.md`（总体结构、模块清单、运行方式）、`resources/docs/evolution.md`、`mutations.md`、`neural-networks.md`、`watch-a-world.md`；源码入口建议从 `SimulationCudaFacade.cu` → `SimulationKernelsService.cu` → `Kernels/SimulationKernels.cu` → 各 `*Processor.cuh` 顺着读。

---

*本文为专项深挖文档，不改动主报告与索引。*
