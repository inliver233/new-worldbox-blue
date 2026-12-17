## 5. 宏观系统

ALIEN 没有“国家/文明/经济”这类社会学宏观层，它的宏观系统是**生态—能量—谱系**三件套，而且所有宏观量都是从微观对象统计出来的。

### 5.1 无适应度函数的演化选择

- **选择压力来源**：能量守恒（`SimulationParameters.h:121-124`：`normalCellEnergy=100`、`minCellEnergy=50`、`cellDeathProbability=0.001`）、空间/密度竞争（SPH 压力、`maxVelocity=2.0`、`friction=0.001`）、捕食（attacker 需 sensor 标记、能量成本、食物链矩阵）与寿命（`maxCellAge`、`freeCellMaxAge`）；没有全局 fitness 函数，也没有“代际评估”。
- **谱系（Lineage）**：`Creature` 有 `lineageId`、`generation`、`accumulatedMutations`、`accumulatedMutationsInLineage`（`Entities.cuh:448-475`）。每次变异累加 `delta = accumulatedMutations / numberOfNodes`（按节点数归一化，避免大基因组突变率虚高），当 `accumulatedMutationsInLineage > newLineageThreshold`（默认 0.25，`SimulationParameters.h:133`）时调用 `createLineageId()` 开新谱系并清零（`MutationProcessor.cuh:2576-2599`）。谱系是统计与展示单位，不参与繁殖判定。
- **突变速率本身可进化（meta-mutation）**：`Genome::mutationRates` 有约 20 组速率（神经元、连接、细胞类型属性、几何、细胞类型/模式、外观、void、继承/加/删节点、拷贝/移动节点段、卷出/压缩基因、加/复制/删/交换基因、构造器），每组有 `nodeProbability`/`geneProbability` 与 `*Sigma`/`*Probability`（`Genome.cuh:457-480`）。`applyMutations_meta` 在第 0 道上用 `cudaSimulationParameters.<x>MetaMutationsSigma` 作为高斯步长逐个扰动这些概率并钳到 [0,1]（`MutationProcessor.cuh:2430-2574`），默认全部为 0（`SimulationParameters.h:136-163`），实验预设（如 Hanging Garden 的 0.0002，`resources/docs/evolution.md:120`）才打开。**这是“演化可演化性”的直接实现**。
- **空间异质性 = 选择压力地理差异**：参数层让不同区域有不同摩擦、辐射、最小能量、颜色转换规则；`SpawningPoint`/辐射源制造资源热点；`colorTransitionRules` 让对象在达到年龄后变色（`CellProcessor.cuh:105-121`），而颜色又索引几乎所有 `ColorVector/ColorMatrix` 参数（如 `attackerFoodChainColorMatrix`），于是**颜色成为“生态位标签”**。
- **由环境注入的扰动通道**：`SpawningPoint(Collecting)` 周期性地从存活生物中按颜色过滤采样基因组，再作为“种子”投放——可理解为一种“环境驱动的基因流/复活”（`SpawningPointProcessor.cuh:78-118,202-221`）。

### 5.2 谱系统计与宏观历史

- **GPU 侧统计**：`SimulationStatistics`（`source/Engine/Impl/Kernels/SimulationStatistics.cuh:12-126`）在设备上维护：
  - `ObjectStatisticsEntry`：固体/流体/自由细胞/细胞/能量粒子计数与 `totalInternalEnergy`（`StatisticsEntry.h:5-13`），由各内核按 warp 聚合并原子加入（`SimulationStatistics.cuh:27-37`）；
  - 两级哈希表 `LineageIdMap<Entry>`（容量 `1 << 18 = 262,144` 槽，开放寻址线性探测，键 = `lineageId` + 评估出的 `genomeColorBitset`，`LineageIdMap.cuh:17-30`）：每 tick 重建的 `_lineageMap` 与跨 tick 累积的 `_accumulatorMaps[2]`（双缓冲 GC：当累积表装载超过 `AccumulatorGCLoadFactor=0.5` 时把仍存活的谱系重建进另一张表再翻转，`SimulationStatistics.cuh:62-67,114`）。
  - 谱系统计字段：`numCreatures/numGenomes/sumCreatureCells/sumCreatureGenerations/sumGenomeNodes/sumMutationRates/sumCreatureEnergy` + 永不清零的 `numCreatedCreatures/totalMutations/totalAttackedEnergy/totalMuscleActivity`，以及 `representativeCellId`（最高代数个体的代表细胞，用于在统计窗口点开基因组）（`StatisticsEntry.h:16-37`、`SimulationStatistics.cuh:70-92`）。
  - **按基因组颜色分组**：同一谱系内基因组颜色集合不同的个体被拆成多条 `colorGroupEntries`（`StatisticsEntry.h:40-45`），统计窗口可按颜色过滤；灭绝谱系的累积值仍保留到其从着色组消失。
- **CPU 侧历史与压缩**：每 10 tick（`EvolutionStatisticsUpdateInterval`）把 `StatisticsEntry` 读回并交给 `StatisticsService::addDataPoint`（`StatisticsService.cu:17-86`）：
  - 两条时间线相互独立：`colors`（总体按颜色）与 `lineages`（每个谱系一条）；默认采样间隔 `DefaultTimeStepDelta = 10`（`StatisticsService.cuh:26`）；
  - 累积策略：若距上次样本超过 `longtermTimestepDelta/100*(numDataPoints+1)` 就累加样本，超过 `longtermTimestepDelta` 才发射一个均值样本（`StatisticsService.cu:122-144`）——**自适应降采样**，长期运行不会无限增长；
  - 每个时间线超过 `MaxSamples = 1000` 后两两平均压缩并把 `longtermTimestepDelta *= 2`（`:155-170`）；
  - 灭绝谱系在 `addDataPoint` 里被直接删除历史（`:71-79`），另有 `ExtinctLineageAccumulator` 把灭绝前累积量并入存活谱系（`source/Data/ExtinctLineageAccumulator.cpp`）。
- **宏观 UI**：`StatisticsWindow`（1,456 行）从 `StatisticsHistory`（整个历史）或 `LiveStatisticsService`（本次会话最近 1k–100k 步）重建曲线，用 ImPlot 画 Creatures/Genes/Nodes/Mutations 等指标（`StatisticsWindow.cpp:591-720,1245-1271`），并显示“每千步变化率”的参考窗口（`:495-560`）。`RELEASE-NOTES.md` beta.8 起称为 Statistics（原 Evolution dashboard）。

### 5.3 宏观与微观的耦合点

| 宏观概念 | 微观载体 | 耦合频率/方式 |
| --- | --- | --- |
| 能量总量守恒 | `externalEnergy`（double）+ 所有对象 `usableEnergy/rawEnergy/energy` + 能量粒子 | 每 tick：能量在对象/粒子/外能池间转移；`StatisticsEntry.totalInternalEnergy` 每 10 tick 汇总 |
| 谱系 | `Creature::lineageId`（uint32） | 变异累计跨阈值时分叉；每 10 tick 进 GPU 哈希表 |
| 代际 | `Creature::generation` | 仅由构造器在 `findOrCreateNewCreature` 克隆子代时 +1（`EntityFactory::cloneCreature` 路径） |
| 物种/生态位 | 基因组颜色集合 `genomeColorBitset` | 每 10 tick 统计；攻击/吸收/传感器按颜色过滤 |
| 栖息地 | 参数 layer 与辐射源（最多 20 层/40 源） | 每次参数求值实时按位置混合（`ParameterCalculator`） |

---

## 6. 关键数据模型与数据结构

### 6.1 内存布局总原则：指针数组（SoA-of-pointers）+ 堆内 AoS

```
SimulationData
 ├─ entities.objects   : Array<Object*>   容量 = 对象上限（7/10*max(对象,粒子)+3/10）
 ├─ entities.energies  : Array<Energy*>   容量 = 粒子上限（同公式）
 ├─ entities.spawningPoints : Array<SpawningPoint*>
 ├─ entities.heap      : Heap (Array<uint8_t>)  —— 所有 Object/Energy/NeuralNet/Creature/Genome/Gene/Node/SignalEntry 的字节池
 ├─ world : WorldGeometry (int2 size, float2 sizeFloat, invSizeFloat)
 ├─ objectGrid : ObjectGrid  (_mapHead: int[w*h], _mapEntries: Array<int>, _records: Array<LightObject>)
 ├─ energyParticleGrid : EnergyParticleGrid (_map: Energy*[w*h], _mapEntries: Array<int>)
 ├─ solidGrid : SolidGrid  (OccupancyGrid _solids, float* _maxReach)
 ├─ preprocessedSimulationData : DensityGrid + ActiveRadiationSources
 ├─ 临时队列：structuralOperations、cellTypeOperations[CellType_Count]、mutatedGenomes、energyParticlesNearSolids（都在 processMemory 里，每 tick 重置）
 ├─ processMemory : Heap
 ├─ primaryNumberGen/secondaryNumberGen : CudaNumberGenerator
 └─ externalEnergy、各颜色计数数组、timestep
```

为什么不直接 `Array<Object>`？三个可从代码直接读出的理由：

1. **对象有大量互相引用**（`ObjectConnection::object`、`Cell::creature`、`Cell::neuralNetwork`、`Creature::genome`、`Genome::genes`、`Gene::nodes`、`SpawningPoint::genomes`、`Memory::signalEntries`、`Creature::detectedBy`），全部是设备指针；若对象在 `Array` 中原地压缩，所有指针都要重算。用“指针数组 + 不移动的堆块”时，**GC 只要重建指针数组并搬堆块、重映射指针即可，`id` 完全稳定**。
2. **堆块拥有统一生命周期**：对象删除时只把 `objects[i]` 原子置 `nullptr`（`ObjectConnectionProcessor.cuh:204-208`），堆内存不单独释放；稀疏化到阈值后整堆压缩（6.5）。这消除了单对象 `free` 与碎片。
3. **统一的“块分区”遍历**：`calcBlockPartition`（`Base.cuh:67-79`）把 `numEntities` 均分给 `gridDim.x` 个 block，block 内线程再从 `startIndex` 连续读取——对指针数组是连续 8 字节读，对堆内对象是各 block 处理的连续区间，缓存局部性可控。

### 6.2 核心结构字段表（一）：`Object` 与 `Cell`（`source/Engine/Impl/Kernels/Entities.cuh`）

`struct alignas(32) Object`（`:664-791`），注释“Members are ordered for cache optimization”，并说明约 500 字节（`:831`）：

| 字段 | 类型 | 偏移/大小（按声明推算） | 语义 |
| --- | --- | --- | --- |
| `pos` / `vel` | `float2` / `float2` | 8 + 8 | 世界坐标（环面）、速度（单位/步） |
| `density` | `float` | 4 | SPH 密度（多 tick 平滑值，见 8.3） |
| `type` | `ObjectType`（int） | 4 | Solid/Fluid/FreeCell/Cell |
| `stiffness` | `float` | 4 | 弹簧刚度（来自基因） |
| `numConnections` | `uint8_t` | 1 | 实际连接数 0..6 |
| `color` | `uint8_t` | 1 | 0..9（`MAX_COLORS`） |
| `selected` | `uint8_t` | 1 | 0/1/2（2=簇选中） |
| `flags` | `uint8_t` | 1 | bit0 isStatic、bit1 detached、bit2 sticky |
| `tempValue1/2` | `TempValue`（union：uint64 / uint32+float / float2） | 8+8 | 跨 kernel 的临时通道：累计力 `as_float2`、密度 `tempValue2.x`、GC 回填偏移 `as_uint64` 等 |
| `locked` | `int` | 4 | 自旋锁/`tryLock`（`atomicExch`，`:771-790`） |
| `id` | `uint64_t` | 8 | 稳定实体 ID（来自 `CudaNumberGenerator::createEntityId`） |
| `connections` | `ObjectConnection[6]` | 6×16=96 | `{Object* object; float distance; float angleFromPrevious}` 环形有序 |
| `typeData` | `ObjectTypeData`（union） | 最大成员 `Cell` | 按类型复用 |

`Cell`（`:564-653`）是最大的 union 成员，包含：

| 字段组 | 类型/字段 | 说明 |
| --- | --- | --- |
| 能量 | `usableEnergy`、`rawEnergy`（float） | 可用能/原料能；`getEnergy()` 还加 `constructor.reservedEnergy` 与 Depot 的 `storedUsableEnergy`（`:612-622`） |
| 状态 | `cellState`（int）、`age`、`activationTime`、`headUpdateId`、`concatenationIndex` | 见枚举 `CellState_Ready/UnderConstruction/BeingActivated/Dying/InstantDying`（`CellTypeConstants.h:88-96`） |
| 位置信息 | `frontAngle`（float）、`nodeIndex`、`geneIndex`、`constructionId`、`branchIndex`、`lastUpdate`、`headCell`、`constructorAvailable` | `frontAngle` 由头部传播；`lastUpdate` 超过 200 tick 判死（`CellProcessor.cuh:151`） |
| 渲染内嵌 | `foodColor:4`、`foodColorShare:4`、`foodShare`、`renderedActivity`、`renderedDigestion`、`renderedStomach`、`renderedTimestep`、`highlightIntensity` | 复用 padding，避免额外原子 |
| 指针 | `Creature* creature`、`NeuralNet* neuralNetwork` | 均指向堆内 |
| 神经 | `neuralActivity`、`futureNeuralActivity`（`NeuralActivity`：8 signals + 4 memory，`align(16)`，`:424-428`） | 双缓冲，实现同步更新 |
| 事件 | `event`、`eventCounter`、`eventPos` | Attacking/Attacked/Detonation，持续 6/10/… 个细胞功能步（`:547-548`） |
| 类型数据 | `CellTypeData cellTypeData`（32 字节 union，`static_assert`） | 见 4.3 的 14 个成员 |
| 构造器 | `Constructor constructor` | 可选；含 `geneIndex`、`autoTriggerInterval`、`constructionAngle`、`provideEnergy`、`reservedEnergy`、`separation`、`numBranches`、`numConcatenations`、`spawningPointIndex`、`lastConstructedCellId`、`currentOffspring`、`offspring`、`energyNeeded`、`readyToConstruct`（`:73-104`） |

`NeuralNet`（`:53-59`）`__align__(16)`：`weights[12*16]`（每项 1 字节 int8）、`biases[12]`（float）、`activationFunctions[12]`（uint8）、`connectionWeights[6]`（float）——约 288 字节，**单独放在堆上而不是内联在 Cell 里**，因为基因组克隆/变异/GC 重映射需要按值复制它，且它只被 `NeuronProcessor` 每 6 tick 访问（`DataAccessKernels.cu:1272`、`GarbageCollectorKernels.cu:91`）。`LightObject`（`:832-858`）是为邻域扫描专门保留的 **40 字节镜像** `{pos, vel, density, type, self, nextObjectIndex, numConnections, flags}`，`static_assert(sizeof(LightObject)==40)`，避免邻居扫描触达完整 500 字节对象（`.cuh` `ObjectGrid.cuh:205` 注释）。

### 6.3 核心结构字段表（二）：`Genome` / `Gene` / `Node` / `Creature`（`source/Engine/Impl/Kernels/Genome.cuh`、`Entities.cuh`）

| 结构 | 关键字段（类型） | 说明 |
| --- | --- | --- |
| `Genome`（`Genome.cuh:482-496`） | `id`(u64)、`name`(Char64)、`numGenes`(int)、`Gene* genes`、`frontAngle`(f32)、`resistanceToInjection`(bool)、`applyMetaMutations`(bool)、`MutationRates mutationRates`、`genomeIndex`(u64, 临时) | 克隆时整树复制；`genomeIndex` 用于 GC/读回时的去重标记（0 = 正在初始化，`VALUE_NOT_SET_UINT64` = 未访问） |
| `Gene`（`:325-338`） | `name`(Char64)、`shape`(ConstructorShape)、`stiffness`、`connectionDistance`、`homogeneousCellType`(bool)、`numNodes`、`Node* nodes`、`transitiveNumCells`(u32, 临时) | `transitiveNumCells` 供构造器估算子代细胞总数（增殖预算、种子能量） |
| `Node`（`:312-323`） | `referenceAngle`、`color`、`restartConstruction`、`NeuralNetGenome neuralNetwork`、`cellType`、`CellTypeDataGenome cellTypeData`、`constructorAvailable`、`ConstructorGenome constructor` | 每个 Node ≈ 288+ 字节神经网络 + 类型数据；基因图清理会把不可达节点设为 `CellType_Void` |
| `Creature`（`Entities.cuh:448-524`） | `id`、`ancestorId`、`generation`、`numCells`、`Genome* genome`、`mutationState`、`lineageId`、`accumulatedMutations`(f32)、`accumulatedMutationsInLineage`(f32)、`headUpdateId`、`nextConstructionId`、`creatureState`、`externalEnergyInflowCellId`、`creatureIndex`(临时)、`detectedBy`(指针+num+capacity)、`locked`、`genomeColorBitset`(u32) | `detectedBy` 是 `SensorDetection{uint16 creatureIdPart; uint16 restrictToColors}[]` 动态数组（堆上），重置在 `resetSensorDetections`（`SensorProcessor.cuh:121-132`）；`locked` 是自旋锁 |

### 6.4 容器选型

| 容器 | 位置 | 关键实现 | 适用原因 |
| --- | --- | --- | --- |
| `Array<T>` | `Array.cuh:16-170` | 设备端存 `T** _data`、`uint64_t* _capacity/_numEntries/_numOrigEntries`；`getNewElement()`/`getSubArray()` 用 `alienAtomicAdd64` 原子 bump；超容量 `ABORT()` | 无锁并行追加；`NumOrigEntries` 记录扩容前边界，给 GC 压缩与“只遍历旧对象”的 pass 用（如 `processSpawnedSeeds`、`updateGrids` 的 `energies`） |
| `Heap : Array<uint8_t>` | `Array.cuh:172-205` | `getTypedSubArray<T>(n)` 按 `GpuMemoryAlignmentBytes=32` 向上取整；`atType<T>(address)` 用字节偏移还原对象 | 统一字节池，支持多态对象与非 POD（带指针）结构；**只分配不释放**，靠整堆压缩回收 |
| `UnmanagedArray<T>` | `Array.cuh:208-281` | 数据在 `processMemory` 中，只存 `_numEntries/_size/_data`；`tryAddEntry`/`tryGetEntries` 满时回滚并返回 −1 | 每 tick 重置的临时队列；失败可感知但不抛错（丢弃操作） |
| `ObjectGrid` | `ObjectGrid.cuh` | `_mapHead[int]` 以 `-1` 表示空；`_records: Array<LightObject>` 链式 `nextObjectIndex` | O(1) 邻域查询；每格最多 10 条（`set_block`/遍历都硬编码 `level < 10`，`ObjectGrid.cuh:63,134,178,212`） |
| `EnergyParticleGrid` | `EnergyParticleGrid.cuh` | `_map: Energy*[w*h]`，每整数格唯一粒子 | O(1) 合并碰撞；同一格多粒子后到者覆盖前者（数组里仍保留所有粒子，靠 `mergeOrAbsorb` 在 0.5 距离内合并） |
| `OccupancyGrid` | `OccupancyGrid.cuh` | `uint64_t _tiles[]`（每 tile 8×8 位图）+ `uint32_t _blocks[]`（每 32 位描述 32 个 32×32 粗块，`markBlocksNear` 标记 3×3 邻域块） | 位图面积查询 + 粗层快速跳过空区；边界复制到 `x+w,y+h` 避免区域拆分 |
| `DensityGrid` | `DensityGrid.cuh` | 槽 8×8；`float _energyParticleDensities[]`；`uint64_t _freeCellDensities1/2[]` 每色 8 位计数 | 传感器/渲染的 O(1) 密度查询，无需遍历 |
| `LineageIdMap<Entry>` | `LineageIdMap.cuh` | 容量 `1<<18`，开放寻址线性探测，`_numUsedSlots` 原子计数 | GPU 上无锁统计表；`entries` 永不移除，整表 reset 或双缓冲重建 |
| `HashMap`/`HashSet` | `HashMap.cuh`/`HashSet.cuh` | 每槽自旋锁位（`entry.getLock`），`contains` 最多 10 步 | 用于基因组分析/编辑器辅助；因最大探测步数 10 属于“有界哈希”近似 |

### 6.5 未被使用槽位与 GC 压缩（“槽位处理”）

**删除不即时释放内存**：`scheduleDeleteObject` 写入 `DelObject` 操作并原子减少 `creature->numCells`（`ObjectConnectionProcessor.cuh:116-128`）；tick 末尾 `processDeleteObjectOperations` 用 `atomicExch` 把 `objects[objectIndex]` 置 `nullptr`，并把对象能量转成一颗能量粒子（`:196-212`）。`CellProcessor::decay` 的衰亡、自由细胞老化、`VoidProcessor` 的立即死亡都走此路径。

**每 tick 的指针数组压缩**（`GarbageCollectorKernelsService::cleanupAfterTimestep`，`GarbageCollectorKernelsService.cu:16-44`）：

1. `cudaCleanupGrids` 清空网格表项（`ObjectGrid::cleanup_system` 用 `_mapEntries` 回写 `-1`，`ObjectGrid.cuh:196-203`；能量网格与固体网格同理）。
2. `cudaPreparePointerArraysForCleanup` 重置 `tempEntities.*`。
3. `cudaCleanupPointerArray<Energy*>` / `<Object*>`（`GarbageCollectorKernels.cuh:29-64`）：每个 block 先数本 block 非空指针数 → 由线程 0 `tempArray.getSubArray(n)` 一次拿到连续区间 → 再原子 `atomicAdd(&numEntities,1)` 写入；无效槽被丢弃。**这是 block-local 前缀和 + 全局原子段分配**。
4. `cudaSwapPointerArrays` 交换 `entities` 与 `tempEntities` 的指针数组。
5. `cudaCheckIfCleanupIsNecessary`：仅当 `heap.getNumEntries() > heap.getCapacity() * 0.5`（`ArrayFillPercentage`，`Array.cuh:12`）时，主机读回 `_cudaBool` 再决定是否压缩整堆（`GarbageCollectorKernelsService.cu:27-43`）。**每次 tick 都有一次 1 字节 D2H 同步**，这是把 GC 排除在 CUDA Graph 之外的直接原因（见 12）。
6. **整堆压缩**（仅高水位时）：`cudaCleanupParticles`/`cudaCleanupSpawningPoints` 把有效粒子/点拷入新堆；`cudaPrepareCleanupCreaturesAndGenomes` 把所有 `creature->creatureIndex`、`genome->genomeIndex` 置 `VALUE_NOT_SET_UINT64`；`cudaCleanupGenomesStep1/Step2` 用 `alienAtomicExch64(&genome->genomeIndex, 0)` 原子认领（0=正在初始化，非 0 非哨兵=已被复制，写回原偏移）避免重复复制；`cudaCleanupCreaturesStep1/2` 同理，并复制 `detectedBy`；`cudaCleanupCellsStep1` 把每个 Object 拷到新堆并在**旧对象 `tempValue1.as_uint64` 里记下新偏移**，然后更新指针数组；`cudaCleanupCellsStep2` 用旧对象里的偏移重映射所有 `connections[i].object` 并清 `constructor.offspring`；`cudaCleanupDependentCellData` 重映射 `neuralNetwork` 与 Memory 的 `signalEntries` 并复制其内容；`cudaSwapHeaps` 交换堆（`GarbageCollectorKernels.cu:15-322`）。注意复制对象本身用 `*newObject = *object` 按值拷贝，**所有内部设备指针要么在 Step2 重映射，要么在 DependentCellData 中重映射**。

**扩容路径**（`SimulationCudaFacade::resizeArrays`，`SimulationCudaFacade.cu:971-1001`）：每 10 次 `calcTimesteps` 检查一次 `shouldResize`（`SimulationData.cu:49-57`）——指针数组、堆任一使用量超过 `capacity * 0.5` 就扩容：先 `resizeTempObjects` 按 `(capacity+delta)*3.0` 分配临时新数组（`ArrayResizePercentage=3.0`，`Array.cuh:13`、`SimulationData.cu:142-148`），再 `copyArrays`（即一次全量 GC 拷贝到新尺寸的 `tempEntities`），`resizeObjectsByMatchingTempObjects`，`swapArrays`；同时调用 `resizeAuxiliaryData` 重算 `processMemory` 上界（`SimulationData.cu:128-139`）。也就是说**扩容=复用 GC 拷贝管线**，没有单独的“迁移”代码。

### 6.6 设备随机数与 ID

`CudaNumberGenerator`（`CudaNumberGenerator.cuh`）不是 PRNG 状态机，而是**启动时一次性由主机 `rand()` 生成的整数表**（`primaryNumberGen.init(1 << 25)` 约 134MB，`secondaryNumberGen.init(1 << 20)` 约 4MB，`SimulationData.cu:28-29`），设备端通过一个全局原子索引 `_currentRandomNumberIndex` 顺序取数并与掩码取模（`getRandomNumber`，`:130`）。`randomForAllThreads()` 由 warp 的 0 号线程一次 `atomicAdd(..., warp.size())`，再用 `shfl` 广播起点（`:82-91`）——把每个随机数的全局原子争用降到 1/warp。低概率事件用双生成器组合（`isRandomEvent`：`p < 0.001` 时 `primary < p*1000 && secondary < 0.001`，`MutationProcessor.cuh:2609-2616`）。ID 也在这里：`createEntityId()` 用 `alienAtomicAdd64`、`createLineageId()` 用 `alienAtomicAdd32`（`:104-105`）；加载外部数据后主机调用 `adaptMaxIds` 抬升计数器（`EngineWorker.cpp:140-141`）。**可复现性**：随机表来自主机 `rand()` 且取数顺序依赖 GPU 线程调度，因此**ALIEN 不是确定性模拟**；内置文档也明确写“Mutations happen by chance, so two runs of the same world can develop differently”（`resources/docs/evolution.md:50`）。

---

## 7. 架构范式与解耦机制

### 7.1 范式占比判断

- **数据驱动的 GPU 批处理（主体，~60%）**：Engine 全部是“遍历实体数组 → 执行函数”的 SIMD/SIMT 风格，没有 OOP 虚函数、没有 ECS 框架、没有事件总线。`CellType` 是整数枚举 + 统一 `Object` 上的 switch/分发表（`CellProcessor.cuh:47-56`、各 Processor 独立 `.cuh`），可以看作**“标签联合（tagged union）+ 按标签分桶的批处理”**。
- **分层门面（~25%）**：`*Facade`（SimulationFacade / RenderingFacade / PersisterFacade / McpToolsFacade / GuiFacade）是手写抽象基类 + `Interface/Impl` 拆分（`AGENTS.md` Layout）。UI 只 `#include <Engine/Interface/SimulationFacade.h>`，`Apps/Alien/Main.cpp:53-61` 在组合根注入具体 Impl；测试可替换为 `HostGeometryBuffers` 等（`GeometryBuffers.h:223`）。
- **描述对象/数据驱动配置（~15%）**：`SimulationParameters` 用模板包装的强类型描述 + `SimulationParametersSpecification.h` 声明 UI 元数据（名称、范围、单位、分组、专家可见性、三角函数），`SimulationParameters.cpp`/`ParametersValidationService`/`SettingsParserService` 做校验与 JSON 解析；基因组编辑同样是 Desc 操作（`GenomeDescEditService`、`GenomeDescAccessService`、`DescValidationService`、`GenomeIssue` 自动修复）。

### 7.2 如何避免“系统爆炸”

1. **按“内核阶段”而非“对象类”组织代码**：一个 `SimulationKernels.cu` 里 57 个 `__global__` 壳，绝大多数只有一行，转发到 `XxxProcessor::static` 内联函数（`Kernels/*.cuh`）。新增一种细胞类型只需：加枚举 + 在 `CellTypeData`/`CellTypeDataGenome` 加成员（`static_assert` 守住 32 字节）+ 新建一个 `XxxProcessor.cuh` + 在 `SimulationKernels.cu` 与 `launchTimestepKernels` 各加一行。16 个细胞类型共约 40 个 `.cuh`，每个 150–900 行。
2. **配置集中在常量内存**：所有可调参数在 `SimulationParameters` 一处声明，UI、MCP、序列化、校验全部反射同一结构；内核只读 `cudaSimulationParameters`，`ParameterCalculator` 统一处理“按位置/颜色/层”的取值（`ParameterCalculator.cuh:40-112`）。**代价**：每个需要位置相关参数的调用点都要内联展开 20 层循环（见 8.4）。
3. **两套规则引擎由 Data 侧承载**：基因图的清理/环检测在 GPU 上有 `GeneGraphProcessor.cuh`（530 行），CPU 侧有 `CpuGeneGraphProcessor`（`source/Data/CpuGeneGraphProcessor.*`）供编辑器预览、校验与基因组图 UI 使用，保证编辑时无需启动模拟；`AGENTS.md` 的测试列表里专门有 `GeneGraphProcessorParityTests.cpp`（CPU/GPU 一致性）。
4. **预览世界复用同一内核**：编辑器里的“实时预览”不是另写物理，而是第二个 `SimulationData`（`PREVIEW_WIDTH=10000, PREVIEW_HEIGHT=200`，`EngineConstants.h:32-34`；容量 `PreviewCapacityGpu{10000,10000,10000000,100}`，`SimulationCudaFacade.cu:64`），一套简化内核图 `launchPreviewKernels`（`SimulationKernelsService.cu:250-355`）；preview 参数把摩擦调小、最大速度 0.02、关闭辐射（`:545-556`）。
5. **没有插件系统/Mod 钩子**：扩展点是源码级（新增 Processor）与 MCP/Desc 级（外部代理编辑 Desc/参数）；服务器上的社区内容只有 `.sim`/`.genome` 数据文件，不支持脚本模组。

### 7.3 端到端调用链（示例 A：用户在编辑模式下“画一团流体”）

1. 鼠标事件 → `CreatorController`（`source/Gui/Impl/CreatorController.h:32-62`）收集笔刷点；`CreatorService::createFreehandStroke/createDisc/...` 生成 `ContentDesc`（CPU 侧 `ObjectDesc` 列表和连接关系）（`source/Data/CreatorService.h:40-52`）。
2. `_SimulationFacade::addAndSelectSimulationData(ContentDesc&&)`（`SimulationFacade.h:34`）→ `SimulationFacadeImpl.cpp` → `EngineWorker::addAndSelectSimulationData`（`EngineWorker.cpp:136-148`）：`getMaxIds()` → `NumberGenerator::adaptMaxIds` → `assignNewEntityIds()`（CPU 侧重算 ID）→ `DescConverterService::convertDescriptionToTO`（`DescConverterService.cpp`，约 1.8k 行）生成 `TOs`（带 `numObjects` 等指针和扁平堆字节）。
3. `_SimulationCudaFacade::addAndSelectSimulationData`（`SimulationCudaFacade.cu:256-269`）：把 `TOs` 拷到设备（`copyDataTOtoGpu`，`:873-892`），`estimateCapacityNeededForGpu` 计算需要多少对象槽与堆字节（`DataAccessKernels.cu:1338-1388`），必要时 `resizeArrays`；`removeSelection`；`DataAccessKernelsService::addData` 调 `cudaSetCellAndParticleDataFromTO`/`cudaSetGenomeDataFromTO`/`cudaSetCreatureDataFromTO`（`DataAccessKernels.cu:1095-1147`），`EntityFactory` 在堆上分配并填充 `Object/NeuralNet/Creature/Genome`，并 `cudaAdaptNumberGenerator` 抬升 ID 计数；`syncAndCheck()`；`updateSpawningPointsPresent()`、`updateStatistics()`。
4. 渲染下一帧：`SimulationRenderer::draw` → `updateGeometry(view)` → `_SimulationFacade::tryCopyBuffersFromCudaToRenderer` → GPU 线程 `copyBuffersFromCudaToRenderer`（`SimulationCudaFacade.cu:152-181`）：`correctPositionsForRendering`（按可见矩形与环面偏移修正）、`getNumRenderObjects`（8 个提取内核只写计数器，`GeometryKernelsService.cu:106-135`）、`geometryBuffers->updateNumObjects`；若 `isMemoryShareable()` 则 `_cudaGeometryBuffers->importSharedMemory`（导入 Vulkan 导出的 NT handle/fd，`CudaGeometryBuffers.cu:45-73`）并由 CUDA 直接写进 Vulkan 顶点/索引/光追缓冲；否则退化为设备缓冲 + D2H + `upload` 暂存。随后 `restorePositions`。
5. Vulkan 在命令缓冲中执行 `_RenderGraph::execute`（`RenderGraph.cpp:49-97`）：先 `geometryBuffers->prepareForRendering`（中转时把 staging 拷到 device buffer），然后按当前参数选择光栅图或光追图（`SimulationRenderer.cpp:194-200`）逐 pass 绘制到屏幕。

### 7.4 端到端调用链（示例 B：生物繁殖触发一次基因组变异并影响走后代的统计）

1. 每 6 tick 的细胞功能段：`collectCellTypeOperations` 把就绪的构造器细胞入队（`CellProcessor.cuh:39-59`）→ `cudaNextTimestep_constructor_mutate`（blockDim=16，即 `NEURAL_NET_INPUTS`，`SimulationKernels.cu:156-167`，用 `__shared__` 复制 `SimulationData` 避免每线程把参数结构拷到栈）→ `ConstructorProcessor::checkReadyAndMutate`（`ConstructorProcessor.cuh:121-154`）检查触发与能量（`checkHostEnergyAndRequestExternalEnergyIfNeeded`）→ `mutateCell` → `mutateGenome`（`:314-343`）：若 `createsNewCreature` 且 `creature->mutationState == NotMutated`，则 `atomicExch` 置为 `Mutated`、`EntityFactory::cloneGenome` 克隆到堆、`MutationProcessor::applyMutations`（`MutationProcessor.cuh:111-203`）跑 `applyMutations_meta`（若开启）与全部节点/基因级突变（每个 block 16 线程协作：lane 0..11 各管一个神经输出行、0..5 管连接权重、整基因操作按 lane 轮转、`atomicAdd_block` 累加变异量），之后 `updateAccumulatedMutationsAndLineageId` 更新累计值并可能 `createLineageId()`，`data.mutatedGenomes.tryAddEntry(clonedGenome)`。
2. 同一功能段稍后 `launchGeneGraphKernels`（`SimulationKernelsService.cu:58-65`）：5 个内核（blockDim=16，每 block 处理一个基因组）依次执行 `voidNodesUnreachableFromLastNode`、`removeCyclesNotThroughRoot`、`removeUnreachableGenesFromRoot`、`limitGenesWithSeparation`、`updateTransitiveNumCells`（`GeneGraphProcessor.cuh`、`SimulationKernels.cu:205-246`），确保变异后的基因组仍是一棵从根可达、无环、节点规模可计算的构造图。
3. `constructor_construct`（blockDim=1，每 block 一个构造器细胞）→ `constructCell` → `findOrCreateNewCreature`/`tryConstructCell` → `EntityFactory::createCellFromNode` 在堆上造出带该基因组的 `Cell`，`Creature::generation` 在克隆生物时递增。
4. 后续 tick：新细胞的信号、能量与攻击结果被 `SimulationStatistics` 统计，每 10 tick 以 `LineageIdMap` 汇总后读回 CPU，`StatisticsService::addDataPoint` 写入 `_lineageStates[lineageId]` 时间线（`StatisticsService.cu:62-70`）。当 `accumulatedMutationsInLineage > 0.25`，下一次变异时其 `lineageId` 变为新值，从此在统计窗口里表现为新谱系。
5. 保存：用户 `Ctrl+S` → `MainLoopController` 发 `SaveSimulationRequest` 给 `_PersisterWorker`（`PersisterWorker.cpp:210-240`）：工作线程先调用 `_SimulationFacade::getSimulationData()`（读回整世界 Desc）、`getStatisticsHistory().getCopiedData()` 等填入 `SimulationDesc`，`SerializerService::serializeSimulationToFiles` 用 `zstd::ofstream`（多线程 level 13）写 `.sim`（`SerializerService.cpp:1928-1946`）。

---

## 8. 性能优化、并发与 GPU

### 8.1 并行层次：单 GPU、单流、单工作线程

- **线程模型**：主线程（UI + Vulkan 渲染）、`EngineWorker` GPU 线程、`PersisterWorker` 持久化线程、MCP HTTP 服务线程（`McpServer` 内 `std::thread _thread`，`McpServer.h`）、以及 UI 侧的 3 个 `TaskProcessor` 轮询（`MainLoopController.cpp:93-95`）。**没有多 GPU 协同**：`checkAndReturnGpuInfo` 只选一块卡（排序键 `(discrete, computeCapability, totalGlobalMem, multiProcessorCount)`，`SimulationCudaFacade.cu:809-830`），且要求计算能力 ≥ 7.5（`:836-838`）；`README.md` 明确 ALIEN 在同一块卡上计算和渲染。
- **单 CUDA 流 + CUDA Graphs**：`SimulationKernelsService` 只有一个 `_stream`（`cudaStreamCreate`，`SimulationKernelsService.cu:23`），所有 timestep 内核按序入流；GC 与几何提取走默认流。**没有跨流并发、没有持久内核**——每一步末尾 `cudaStreamSynchronize`（`:228`），每 10 步一次 `resizeArraysIfNecessary`（`SimulationCudaFacade.cu:948-951`）和参数/外能读回（`cudaMemcpy` externalEnergy，`SimulationParametersUpdateService.cu:80-88`）。
- **网格规模**：`numBlocks = max(1024, 128 × SM数)`（`KernelLaunchSettingsService.cu:46-51`）。对 A100/H100 级（108–132 SM）约 13,824–16,896 blocks，而接口默认值恰为 `numBlocks = 16384`（`KernelLaunchSettings.h:5`）。每个内核的 `blockDim` 按工作量手工指定（8/16/64/128/32 等，`SimulationKernelsService.cu:94-171`）。`fluidWarpsPerBlock` 不写死，而是启动时跑 `cudaOccupancyMaxActiveBlocksPerMultiprocessor` 对 `cudaNextTimestep_physics_calcFluidForces` 遍历 1..16 warps/block，选“驻留 warp 数最大且 tie 取最小 block”的配置（`KernelLaunchSettingsService.cu:53-68`）。
- **Profiler**：debug 模式下每个内核 `cudaDeviceSynchronize` 后计时写 `KernelProfiler` + `KernelTracer`（`KernelLauncher.cuh:29-47`）；`reportProfilingContext` 记录 GPU 名、SM 数、显存、`objects (used/capacity)`、`objects per block`、流体内核寄存器/共享内存/驻留 warp 表等（`SimulationCudaFacade.cu:1003-1072`）。

### 8.2 两类核心并行模式

1. **线程划分（system thread partition）**：`calcSystemThreadPartition`（`Base.cuh:62-65`）——每个线程以 `blockDim*gridDim` 步长跨线遍历，适合无共享的逐实体更新（摩擦、老化、状态迁移、能量流、结构操作处理）。
2. **块划分（block partition）**：`calcBlockPartition`（`:67-79`）——每个 block 拿一段连续区间，block 内线程用 `calcThreadBlockPartition`（`:101-113`）再切；用于需要 `__shared__` 跨线程协作的 pass（`ObjectGrid::set_block`、`CleanupPointerArray`、`NeuronProcessor::calcSignal`（一个 warp 一细胞循环）、构造器/传感器/攻击者/通信器（一个 block 一细胞））。
3. **warp 划分**：`calcWarpPartition`（`:83-99`）——一个 warp 处理一个对象，`blockDim` 必须是 32 的倍数；SPH 流体计算 `calcFluidForces` 用 `warpIndexInBlock = threadIdx.x / 32` 与 `MAX_FLUID_WARPS_PER_BLOCK=16` 的共享数组（`ObjectProcessor.cuh:145-169`）。**一个 warp 内用 32 个 lane 并行扫邻域、`cg::reduce` 归约出压力/粘性/密度**（`:194-287`），避免了逐邻域原子加，只有与固体交互时才 `atomicAdd` 到固体 `tempValue1`。`EnergyProcessor::moveParticleAndBounceOffSolids` 用 8 线程 `cooperative_groups::thread_block_tile<8>` 扫“连接线段”求最早碰撞（`EnergyProcessor.cuh:131-211`）。

### 8.3 物理与算法上的优化要点

- **SPH 邻域扫描**：以对象所在整数格为中心，扫描半径 `ceil(smoothingLength*2)` 的方格（流体平滑长度 ×2，`ObjectProcessor.cuh:166`），先 `isCellInRange` 用“格到点最短距离平方 ≤ cutoff²”剪掉角落（`:119-124`），再用浮点乘法 `calcScanPos` 避免 GPU 上昂贵的整数除法（`:128-140`）；每条链最多读 10 个 `LightObject`（一次 40 字节向量化加载，`:205`）。**每对象每次邻域扫描的代价 O((2·2h+1)²·10) 量级**。
- **显式压力用上一帧密度**：`cellPressure = objectDensity`（`ObjectProcessor.cuh:252-255`）注释明说 “using the density from last time step”；避免了同帧内全局密度归约的同步。重叠修正 `minObjectDistance/5` 按邻域累加（`:236-239`）。
- **时间换空间的减法**：力与角力的反作用力都用 `atomicAdd` 写 `tempValue1.as_float2`（`:542-545`），角度只有在 `timestepMod3 == 0` 才计算（`SimulationKernelsService.cu:90`），内摩擦与刚性簇同样每 3 步一次。
- **密度网格**：`DensityGrid` 以 8×8 槽分色计数（每色 8 位，支持 10 色），传感器查询 O(1)（`DensityGrid.cuh:36-69`），但**每槽每色 8 位最大 255**，靠 object 数量级的槽粒度避免溢出（[推断] 这是隐含上限）。
- **运算符特化与迭代不变量**：`performEnergyFlow` 每步只处理每个细胞与 `connections[timestep % numConnections]` 的一个邻居，并利用 `60` 是所有可能连接数（1..6）的公倍数把 64 位取模换成 32 位（`CellProcessor.cuh:294-310`）；`layer` 权重计算内联在 `ParameterCalculator`；`copyChannels` 用 `float4` 两次拷贝 8 通道（`Base.cuh:394-401`）；`NeuronProcessor` 用 `#pragma unroll` 16 维点积并按 `laneId < 12` 每线程算一行（`NeuronProcessor.cuh:180-218`）。
- **对象-连接数上限 6**：既限制 `Object` 大小（`connections[6]` 内联 96 字节），也让 `calcConnectionForces` 的最坏情况可预期；同时 `Object` 32 字节对齐，保证“对象头部永不跨 32 字节扇区”（`Entities.cuh:663`）。

### 8.4 代价与可观测的瓶颈

- **参数分层求值成本**：每个位置相关的参数都要循环 `numLayers`（≤20）并算环面距离、权重（`ParameterCalculator.cuh:40-52`）；在 `calcFluidForces` 中 `cellFusionVelocity`、`applyFriction` 的摩擦、`CellProcessor::decay` 的最小能量/死亡概率/最大年龄都是**逐对象、每个参数一次 20 层循环**。这意味着开启 20 层时热路径常数显著抬升；默认 `numLayers = 0` 时循环零次。
- **同步点**：每 tick 一次 `cudaStreamSynchronize` + GC 后的 1 字节 D2H + 每 10 tick 的统计读回与 `resizeArraysIfNecessary` 的多次 `cudaMemcpy`（`getNumEntries_host` 等）以及 `cudaMemcpyToSymbol` 参数更新检查（只在参数变化时）。**单步无法与下一 tick 流水**。
- **对象大小 ≈500B 的内存带宽**：每个对象每 tick 在 `updateGrids`、`fillGrids`、`applyFriction`、`structuralOperations` 等多遍扫描中都被整块读出写回；`Object` 体积大是 8.3 中“邻域只读 40B LightObject”和“Cell 字段按缓存优化排序”的直接原因。
- **性能量级（文档可核对数字）**：内置文档给出典型世界对象数 39K（Matrix/Base）～259K（Vortices/Base）（`resources/docs/watch-a-world.md`），并说明“At 500 time steps per second, one million time steps take about half an hour”（`resources/docs/watch-a-world.md:116`）；`RELEASE-NOTES.md` 5.0.0-beta.10 写 “engine: faster simulation of large worlds”，但仓库中**没有可复现的 TPS 基准或硬件对照表**（`KernelProfiler` 只在 debug 模式产出）。因此“百万粒子实时”只能视为设计目标/自述，而非可验证结论。
- **其它可核实的小优化**：`cudaNextTimestep_constructor_mutate` 把 `SimulationData` 拷进 `__shared__` 避免每线程栈拷贝（`SimulationKernels.cu:158-164`）；`cudaPreparePointerArraysForCleanup` 等单线程 kernel 用 `LaunchConfig{1,1}`；`getNumEntries_host()` 这类 D2H 在渲染/宿主路径上多处出现（`EngineWorker::measureTPS` 仅用原子量，不涉及）。
