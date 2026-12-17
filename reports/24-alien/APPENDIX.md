# 24-alien 附录：ALIEN 技术速查（字段表 / 常量表 / 算法 / 调用链 / 锚点索引 / 术语）

> 对应主报告 `reports/24-alien/REPORT.md`（章节号以主报告为准）。所有源码锚点相对 `repos/24-alien`，commit `e3b95be987afcb55eebcf9e06156f2adf1a7d92e`。本附录可独立阅读，但未重复主报告的论证过程。

## A. 核心数据结构字段表

### A.1 `Object`（`source/Engine/Impl/Kernels/Entities.cuh:664-791`，`struct alignas(32) Object`，注释称约 500 字节）

| 字段 | 类型 | 推算布局（按声明顺序） | 语义/用途 |
| --- | --- | --- | --- |
| `pos` | `float2` | 8B | 环面世界坐标（`WorldGeometry::correctPosition` 归一） |
| `vel` | `float2` | 8B | 速度（世界单位/步） |
| `density` | `float` | 4B | SPH 密度；`applyForces` 中作质量/惯性因子（`max(0.05f, density)`，`ObjectProcessor.cuh:468`） |
| `type` | `ObjectType`(int) | 4B | `ObjectType_Solid/Fluid/FreeCell/Cell`（`CellTypeConstants.h:36-43`） |
| `stiffness` | `float` | 4B | 弹簧刚度（基因 `stiffness`，0.05..1.0，`CellTypeConstants.h:204-205`） |
| `numConnections` | `uint8_t` | 1B | 0..6（`MAX_OBJECT_CONNECTIONS=6`） |
| `color` | `uint8_t` | 1B | 0..9（`MAX_COLORS=10`） |
| `selected` | `uint8_t` | 1B | 0 未选 / 1 选中 / 2 簇选中 |
| `flags` | `uint8_t` | 1B | bit0 isStatic、bit1 detached、bit2 sticky（`:688-694`） |
| `tempValue1` | `TempValue` union（`uint64` / `uint32+float` / `float2`） | 8B | 本步累计力（`as_float2`）；GC 旧→新偏移（`as_uint64`，`GarbageCollectorKernels.cu:31`）；删除掩码（`as_uint32_float.uint32Part`，`ObjectConnectionProcessor.cuh:148,170`） |
| `tempValue2` | `TempValue` | 8B | 上一半步的力（`verletPositionUpdate` 保存，`ObjectProcessor.cuh:570`）、密度（`tempValue2.x`，`:348,444`）、头更新结果（`as_uint32_float`，`CellProcessor.cuh:204-205`） |
| `locked` | `int` | 4B | 自旋锁；`tryLock()` 用 `atomicExch` + `__threadfence`（`:771-790`） |
| `id` | `uint64_t` | 8B | 稳定 ID（`CudaNumberGenerator::createEntityId`） |
| `connections` | `ObjectConnection[6]` | 6×16=96B | `{Object* object; float distance; float angleFromPrevious}`（`:46-51`）；按环序存放，`getConnection(i)` 用 `(i+numConnections)%numConnections` 做循环（`:709-710`） |
| `typeData` | `ObjectTypeData` union（Solid/Fluid/FreeCell/Cell） | 最大成员 `Cell` | `getEnergy()` 按 type 分派（`:722-735`） |

`Cell`（`:564-653`）主要字段：

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `usableEnergy` / `rawEnergy` | float | 可用能 / 原料能；`getEnergy()` 另加 `constructor.reservedEnergy` 与 Depot 的 `storedUsableEnergy`（`:612-622`） |
| `frontAngle` | float | 前方方向相对 `connections[0]` 的角度；`VALUE_NOT_SET_FLOAT=1e16f` 表示未初始化（`EngineConstants.h:5`） |
| `age` | uint32 | 步龄；`maxCellAge` 判死（`CellProcessor.cuh:471-474`） |
| `cellState` | `CellState`(int) | Ready/UnderConstruction/BeingActivated/Dying/InstantDying（`CellTypeConstants.h:88-96`） |
| `activationTime` | uint32 | >0 时禁止功能（`isCellReady`，`CellProcessor.cuh:61-65`） |
| `headUpdateId` | uint32 | 头部广播序号；低于邻居则改写自己的 `frontAngle`（`CellProcessor.cuh:187-211`） |
| `concatenationIndex` | uint32 | 同一基因组第几次重复搭建 |
| `nodeIndex` / `geneIndex` | uint16 | 对应基因组节点/基因 |
| `constructionId` | uint16 | 同一生物内每个构造分支唯一（`alienAtomicAdd32(&creature->nextConstructionId,1)`，`ConstructorProcessor.cuh:502`） |
| `branchIndex` | uint8 | 分支号 |
| `lastUpdate` | uint8 | 距上次头更新经过的细胞功能步；`>= 2*CELL_UPDATE_INTERVAL` 判死（`CellProcessor.cuh:151`） |
| `headCell` | bool | 每个 concatenation 的首节点、仅 `createsNewCreature` 时置真（`ConstructorProcessor.cuh:898-906`） |
| `constructorAvailable` | bool | 该细胞携带有效 `Constructor` |
| `foodColor:4` / `foodColorShare:4` / `foodShare` | 位域/uint8 | 猎物颜色与份额（渲染+统计），由 `FoodHelper::mixFood` 维护 |
| `cellType` | `CellType`(int) | 0..13 |
| `creature` / `neuralNetwork` | 指针 | 堆上 `Creature*` / `NeuralNet*` |
| `neuralActivity` / `futureNeuralActivity` | `NeuralActivity`（`float signals[8]; float memory[4]`，`__align__(16)`） | 双缓冲：输入读旧、输出写新（`NeuronProcessor.cuh:143-221`） |
| `event` / `eventCounter` / `eventPos` | `CellEvent`(u8) / u8 / float2 | Attacking/Attacked/Detonation 事件与渲染位置 |
| `cellTypeData` | `CellTypeData`（32B union，`static_assert`） | 14 个成员：Base/Depot/Sensor/Generator/Attacker/Injector/Muscle/Defender/Reconnector/Detonator/Digestor/Memory/Communicator/Void（`:405-422`） |
| `constructor` | `Constructor` | 可选构造器：`autoTriggerInterval`(u32)、`constructionAngle`(f32)、`provideEnergy`(u8)、`reservedEnergy`(f32)、`separation`(bool)、`numBranches`(u8)、`numConcatenations`(int)、`spawningPointIndex`(u32)、`geneIndex`(u16)、`lastConstructedCellId`(u64)、`currentOffspring`(u16)、`offspring`(Creature*)、`energyNeeded`、`readyToConstruct`（`:73-104`） |
| 事件/渲染辅助 | `highlightIntensity`、`renderedActivity`、`renderedTimestep`、`renderedDigestion`、`renderedStomach` | 渲染平滑在 `GeometryKernels.cu:216-231` 的 `updateRenderedValues` |

### A.2 `Creature`（`Entities.cuh:448-524`）

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `id` / `ancestorId` | uint64 | 生物 ID / 亲代 ID（“不攻击直系子代”依据，`AttackerProcessor.cuh:138`） |
| `generation` / `numCells` | uint32 | 代际 / 当前细胞数（`numCells` 原子加减，`scheduleDeleteObject`/`constructCell`） |
| `genome` | `Genome*` | 当前基因组（克隆后替换） |
| `mutationState` | `MutationState`(int) | NotMutated / MutationInProgress / Mutated（`CellTypeConstants.h:213-219`）；确保每个新生物只变异一次 |
| `lineageId` | uint32 | 谱系号（跨阈值换新号） |
| `accumulatedMutations` / `accumulatedMutationsInLineage` | float | 全程/本谱系累计变异量（按节点数归一化） |
| `headUpdateId` / `nextConstructionId` | uint32 | 头部广播序号 / 构造分支序号 |
| `creatureState` | `CreatureState`(int) | HostConfirmed / HostUnconfirmed（`CellTypeConstants.h:165-170`） |
| `externalEnergyInflowCellId` | uint64 | 外能“仅首个后代”领取者细胞 ID（CAS 认领，`ConstructorProcessor.cuh:852-872`） |
| `creatureIndex` | uint64 | 临时：GC/读回去重与偏移 |
| `detectedBy` / `numDetectedBy` / `detectedByCapacity` | `SensorDetection*` / u32 / u32 | 被哪些生物（低 16 位 ID）的哪些颜色传感器看到；容量按 `min(4, 2n)` 倍增（`SensorProcessor.cuh:535-543`） |
| `locked` | int | 自旋锁 |
| `genomeColorBitset` | uint32 | 基因组颜色的位图（`updateGenomeColorBitset`，`:482-492`）；统计与过滤用 |

### A.3 `Genome` / `Gene` / `Node`（`Kernels/Genome.cuh`）

| 结构 | 字段（类型） | 说明 |
| --- | --- | --- |
| `Genome`（`:482-496`） | `id`(u64)、`name`(Char64)、`numGenes`(int)、`genes`(Gene*)、`frontAngle`(f32)、`resistanceToInjection`(bool)、`applyMetaMutations`(bool)、`mutationRates`(MutationRates)、`genomeIndex`(u64 临时) | 含 20+ 组突变率（`MutationRates` `:457-480`） |
| `Gene`（`:325-338`） | `name`(Char64)、`shape`(ConstructorShape)、`stiffness`(f32)、`connectionDistance`(f32)、`homogeneousCellType`(bool)、`numNodes`(int)、`nodes`(Node*)、`transitiveNumCells`(u32 临时) | 形状 8 种（Segment/Triangle/Rectangle/Hexagon/Tube/LargeLolli/SmallLolli/Zigzag，`CellTypeConstants.h:151-163`） |
| `Node`（`:312-323`） | `referenceAngle`(f32)、`color`(int)、`restartConstruction`(bool)、`neuralNetwork`(NeuralNetGenome)、`cellType`(CellType)、`cellTypeData`(CellTypeDataGenome)、`constructorAvailable`(bool)、`constructor`(ConstructorGenome) | 每个节点的神经网络 = 192×int8 权重 + 12 bias + 12 激活函数 + 6 连接权重 |

### A.4 其它关键结构

| 结构 | 位置 | 字段要点 |
| --- | --- | --- |
| `Energy` | `Entities.cuh:15-44` | `id`(u64)、`pos/vel`(float2)、`color`(u8)、`energy`(f32)、`lastAbsorbedObject`(Object*)、`selected`(u8)、`locked`(int)；`tryLock/releaseLock` 与 Object 同构 |
| `SpawningPoint` | `Entities.cuh:801-829` | `id/pos/vel/color/mode/separation/interval/numConcatenations/autoTriggerInterval/restrictToColors/maxNumGenomes/numGenomes/genomesCapacity/genomes`(SpawningPointGenome*)、`radius`、`timestepsSinceSpawn`、`selected`、`uptakeCandidate`(u64)、`hasSeed`(int)、`newIndex`(u32) |
| `SpawningPointGenome` | `Entities.cuh:794-799` | `genome`(Genome*)、`lineageId`(u32)、`generation`(u32) |
| `NeuralNet` | `Entities.cuh:53-59` | `weights[12*16]`(NeuralNetWeight=int8)、`biases[12]`(f32)、`activationFunctions[12]`(u8)、`connectionWeights[6]`(f32)；`__align__(16)` |
| `NeuralNetWeight` | `source/Data/NeuralNetWeight.h:5-43` | 1 字节 `int8_t rawValue`，量化比例 `NeuralNetWeightScale = 32.0f`，构造时四舍五入并钳到 ±127 |
| `LightObject` | `Entities.cuh:832-858` | 40 字节：`pos/vel/density/type/self/nextObjectIndex/numConnections/flags`；`static_assert(sizeof==40)` |
| `ObjectConnection` | `Entities.cuh:46-51` | `Object* object; float distance; float angleFromPrevious;`（16B） |
| `ArraySizesForGpuEntities` | `Engine/Interface/ArraySizesForGpuEntities.h:5-11` | `objectArray/energyArray/heap/spawningPointArray`（u64，默认 0） |
| `ArraySizesForTOs` | `Engine/Impl/Kernels/TOs.cuh`（字段见 `cudaEstimateCapacityNeededForTO_step2` 使用处 `DataAccessKernels.cu:1258-1335`） | `objects/energyParticles/spawningPoints/creatures/genomes/genes/nodes/heap` |
| `KernelLaunchSettings` | `Engine/Interface/KernelLaunchSettings.h:3-10` | `numBlocks=16384`、`fluidWarpsPerBlock=1` |
| `CudaGraphConfig` | `Impl/SimulationKernelsService.cuh:14-24` | `timestepMod3`、`executeCellFunction`、`hasLayers`、`rigidityEnabled`、`numBlocks` |
| `ObjectVertexData` | `Engine/Interface/GeometryBuffers.h:26-37` | `pos[3]`、`color[3]`、`state`(位域：细胞类型/对象类型/孤立)、`highlightIntensity`、`activity`、`digestion`、`food`(u32) |
| `FluidParticleVertexData` | `GeometryBuffers.h:39-45` | `pos[3]`(z: 0 能量粒子 / 1 流体)、`color[3]`、`glow`、`vel[2]` |
| `StatisticsEntry` / `LineageStatisticsEntry` | `Engine/Interface/StatisticsEntry.h:16-45` | 见主报告 §5.2 |
| `StatisticsHistoryData` | `Data/StatisticsHistory.h:70-77` | `colors: vector<TimedSample<unordered_map<colorBitset, ColorOverallDataPoint>>>`、`lineages: unordered_map<lineageId, vector<LineageSample>>` |
| `SimulationParameters` | `Data/SimulationParameters.h:16-213` | 见附录 B 与主报告 §3.3 |

## B. 关键常量与参数表（源码默认值/上限）

| 常量/参数 | 值 | 位置 | 说明 |
| --- | --- | --- | --- |
| `MAX_OBJECT_CONNECTIONS` | 6 | `Data/EngineConstants.h:7` | 单对象连接上限；同时决定 `connections[6]` 内存与 60 的模技巧 |
| `STANDARD_NEURONS_PER_CELL` / `MEMORY_NEURONS_PER_CELL` / `TELEMETRY_INPUTS_PER_CELL` | 8 / 4 / 4 | `EngineConstants.h:8-11` | `NEURAL_NET_INPUTS=16`（`static_assert` 在 `:13`），`NEURAL_NET_OUTPUTS=12` |
| `MAX_COLORS` | 10 | `EngineConstants.h:14` | 颜色数；`ColorVector/Matrix` 与位掩码 `0x3ff` 依据 |
| `MAX_CELL_MEMORY_ENTRIES` | 32 | `EngineConstants.h:15` | Memory 细胞条目上限 |
| `WARP_SIZE` | 32 | `EngineConstants.h:17` | 线程束 |
| `MAX_FLUID_WARPS_PER_BLOCK` | 16 | `EngineConstants.h:19` | 流体内核每 block warp 候选上限（`KernelLaunchSettingsService.cu:56`） |
| `TIMESTEPS_PER_CELL_FUNCTION` | 6 | `EngineConstants.h:21` | 细胞功能/传感器/肌肉/构造/变异的分频周期 |
| `MAX_LAYERS` / `MAX_SOURCES` | 20 / 40 | `EngineConstants.h:23-24` | 参数层/辐射源上限 |
| `MAX_HISTOGRAM_SLOTS` | 20 | `EngineConstants.h:26` | 统计直方图槽 |
| `TRIGGER_THRESHOLD` | 0.1f | `EngineConstants.h:28` | 手动触发/记忆门控阈值（`NeuronProcessor.cuh:115,185`） |
| `CELL_UPDATE_INTERVAL` | 100 | `EngineConstants.h:30` | 头部广播/确认周期；`lastUpdate>=200` 判死 |
| `PREVIEW_WIDTH/HEIGHT/MAX_CELLS` | 10000 / 200 / 500 | `EngineConstants.h:32-34` | 基因组预览世界 |
| `GpuMemoryAlignmentBytes` | 32 | `Kernels/Constants.cuh:3` | 堆分配对齐粒度（Object `alignas(32)`） |
| `ArrayFillPercentage` / `ArrayResizePercentage` | 0.5 / 3.0 | `Array.cuh:12-13` | 触发扩容/整堆压缩的水位与扩容倍率 |
| `MaxFixedObjectsForCollision` | 10 | `ObjectProcessor.cuh:41` | SPH 每 warp 最多记录的静态对象数 |
| `ArrayFillPercentage`（GC 判定） | 0.5 | `GarbageCollectorKernels.cu:317` | 堆使用 >50% 触发整堆压缩 |
| `MaxOperationsPerCell` | 50 | `ObjectConnectionProcessor.cuh:52` | 结构操作队列中每对象上限（注释） |
| `AttackedEventDuration` / `AttackingEventDuration` | 10 / 6 | `Entities.cuh:547-548` | 攻击事件持续细胞功能步数 |
| `NoFoodColor` | 15 | `Entities.cuh:551` | 无猎物颜色标记 |
| `MaxNodesPerGene` / `MaxGenes` / `MaxMutatedConcatenations` | 2000 / 1000 / 100 | `MutationProcessor.cuh:26-28` | 变异上限（防堆耗尽） |
| `WeightsForNewNodeProbability` / `MaxBranchConnectionIndex` | 0.5f / 2 | `MutationProcessor.cuh:31,37` | 新增节点后给后续细胞随机连接权重的概率 |
| `MinEnergyPerSourceParticle` / `MaxNumParticlesPerSource` | 10.0f / 1000 | `EnergyProcessor.cuh:61-62` | 辐射源注能分粒子 |
| `MaxBouncesPerTimestep` / `MaxSolidScanRadius` | 3 / 8.0f | `EnergyProcessor.cuh:63-65` | 能量粒子对连接线段的反弹次数与扫描半径上限 |
| `SolidScanGroupSize` | 8 | `EnergyProcessor.cuh:31` | 粒子反弹计算的线程组大小 |
| `NumScanRays` / `ScanStep` / `SolidScanStep` / `NumSolidRefinements` / `NumOcclusionRefinements` | 64 / 8.0f / 1.0f / 6 / 2 | `SensorProcessor.cuh:89-97` | 传感器射线数/采样步长/固体二分细分 |
| `RelocationSearchRadius` | 32 | `SensorProcessor.cuh:90` | 重定位搜索 64×64 格 |
| `DistanceScale` | 64.0f | `SensorProcessor.cuh:100` | 打包距离定点分辨率（最大覆盖 1023） |
| `MaxNearbyCreatures` / `NearbyCreatureRadius` | 3 / 4.0f | `SensorProcessor.cuh:102-103` | 检测登记时的邻近生物 |
| `MinDetectedByCapacity` | 4 | `SensorProcessor.cuh:105` | `detectedBy` 初始容量 |
| `MaxSameNearCreatureCells` | 9×9 | `SensorProcessor.cuh:14` | 自身附近细胞缓存上限（射线遮挡） |
| `AccelerationLimit` / `MinAngle` / `MinDistance` / `MaxChainLength` | 0.3f / 30° / 0.4f / 5 | `MuscleProcessor.cuh:50-53` | 肌肉约束 |
| `ConstructorAutoTriggerInterval_Default` | 100 | `CellTypeConstants.h:144` | 构造器默认自动触发间隔 |
| `MaxGenesWithSeparation` / `SeparatedCellDistance` | 2 / 1.65f | `CellTypeConstants.h:147-148` | 分离基因上限 / 分离细胞间距（平滑长度倍数） |
| `Const::DistanceAtHalfSignal` | 128.0f | `CellTypeConstants.h:24` | 传感器/通信距离信号编码的半衰减距离（`DistanceSignal.h`） |
| `DEFAULT` 参数：`timestepSize` / `smoothingLength` / `viscosityStrength` / `pressureStrength` / `friction` / `innerFriction` / `rigidity` / `maxVelocity` / `minObjectDistance` | 1.0 / 0.8 / 0.1 / 0.1 / 0.001 / 0.6 / 0.0 / 2.0 / 0.3 | `SimulationParameters.h:87-99` | 物理默认 |
| `maxAcceleration` / `maxForceDecayProbability` | 0.4f / 0.2f | `SimulationParameters.h:101-102` | 全局加速度上限 / 超力断连概率 |
| `radiationProbability` / `radiationVelocityMultiplier` / `radiationVelocityPerturbation` | 0.03f / 1.0f / 0.5f | `SimulationParameters.h:114-116` | 细胞辐射 |
| `normalCellEnergy` / `minCellEnergy` / `cellDeathProbability` | 100 / 50 / 0.001 | `SimulationParameters.h:121-123` | 能量与死亡默认 |
| `newLineageThreshold` | 0.25f | `SimulationParameters.h:133` | 累计变异分裂谱系阈值 |
| `attackerStrength` / `attackerRadius` / `attackerMaxRawEnergyThreshold` / `attackerCreatureSensorRange` | 0.05 / 2.0 / 2.0 / 5.0 | `SimulationParameters.h:170-173` | 攻击默认 |
| `maxRawEnergyConversion` / `maxRawEnergyThresholdForConduction` | 0.1 / 100.0 | `SimulationParameters.h:177-178` | 消化转化率/传导阈值 |
| `injectorEnergyCost` / `injectorRadius` | 250 / 3.0 | `SimulationParameters.h:185-186` | 注入默认 |
| `sensorRadius` | 255 | `SimulationParameters.h:196` | 传感器默认最大半径（上限常量 `SensorRange_Max=512`，`CellTypeConstants.h:280`） |
| `spawningPointGenomeUptakeInterval` | 10000 | `SimulationParameters.h:130` | Collecting 模式采样周期 |
| `SpawningPointInterval_Default` / `SpawningPointMaxNumGenomes_Default` / `SpawningPointAutoTriggerInterval_Default` / `SpawningPointRadius_Default` | 2000 / 10 / 50 / 1.25 | `CellTypeConstants.h:550-557` | 投放点默认 |
| `EvolutionStatisticsUpdateInterval` | 10 | `SimulationCudaFacade.cu:63` | 统计刷新间隔 |
| `PreviewCapacityGpu` / `PreviewCapacityTO` | {10000,10000,10000000,100} / {1000,1000,1000,10000,10000,10000,10000000} | `SimulationCudaFacade.cu:64-65` | 预览容量 |
| `primaryNumberGen` / `secondaryNumberGen` 大小 | `1<<25` / `1<<20` 个 int | `SimulationData.cu:28-29` | 约 134MB / 4MB |
| `BlocksPerMultiProcessor` / `MinBlocks` | 128 / 1024 | `KernelLaunchSettingsService.cu:48-49` | `numBlocks = max(1024, 128*SM)` |
| `LineageIdMap::Capacity` | `1<<18` | `LineageIdMap.cuh:20` | 统计表槽数 |
| `MaxSamples` / `DefaultTimeStepDelta` | 1000 / 10.0 | `StatisticsService.cu:13`、`StatisticsService.cuh:26` | 时间线压缩阈值/默认采样步 |
| `MaxInspectedObjects` | 20 | `Engine/Interface/InspectedEntityIds.h:7` | 检查窗口对象上限 |
| `MaxNumPreviousTimesteps` | 20 | `Engine/Interface/TemporalControlService.h:17` | 单步回溯深度 |
| `FrameTimeout` | 500ms | `EngineWorker.cpp:28` | 渲染线程等 GPU 线程的最长时间 |
| `MaxCommandLogEntries` / `MaxLogTextLength` | 1000 / 1000 | `McpToolsFacadeImpl.cpp`（`namespace` 常量，`MaxLogTextLength=1000`、`MaxLogTextLines=20`） | MCP 命令日志 |
| `DefaultPort`（MCP） | 8765 | `Network/McpServer.h:49` | 本地 MCP HTTP 端口 |
| `DefaultCompressionLevel` | 13 | `Persister/Interface/ZstdStream.h:20` | `.sim` 压缩级别（worker ≤ min(hw,8)） |
| `MaxMutatedConcatenations` | 100 | `MutationProcessor.cuh:28` | 见上 |
| `MaxNumCellsToSupply` | 1,000,000 | `ConstructorHelper.cuh:9` | 子代细胞数估算上限 |
| `Minimum GPU compute capability` | 7.5 | `SimulationCudaFacade.cu:836-838` | NVIDIA 要求 |
| `Preview world` | 10000×200 | `SimulationCudaFacade.cu:553-554` | 见上 |
| `SpawnedSeedMaxAgeFactor` | 4 | `ConstructorProcessor.cuh:93` | 种子失败超时系数 |

## C. 核心算法伪代码/公式（≥3 段）

### C.1 一个 timestep 的调度（CUDA Graph 缓存 + 分频）

```
function calcTimestep(settings, data, stats, timestep, forceCellFn):
    config = {
        timestepMod3: timestep % 3,
        executeCellFunction: forceCellFn || timestep % 6 == 0,
        hasLayers: params.numLayers > 0,
        rigidityEnabled: any rigidity(param) != 0,
        numBlocks: settings.kernelLaunchSettings.numBlocks
    }
    if debugMode:                      # 逐核计时/追踪
        launchTimestepKernels(config, ...); streamSync(_stream)
    else:
        if config not in graphCache:
            graphCache[config] = capture(lambda: launchTimestepKernels(config, ...))
        cudaGraphLaunch(graphCache[config], _stream)
        streamSync(_stream)
    cleanupAfterTimestep()             # 不在图内：指针数组压缩 + 条件整堆压缩
```
锚点：`SimulationKernelsService.cu:68-81,176-233`；`launchTimestepKernels` 顺序见 `:83-174`。

### C.2 SPH 流体-细胞压力/粘性（warp 协同）

对对象 i（一个 warp 协作），平滑长度 `h`（流体 `2*base`），扫描半径 `R = ceil(2h)`，截断 `cutoff = 2h`：

```
kernel(q)   = (2/3 - q^2 + 0.5 q^3) * 3/(2π),      q < 1
            = (2 - q)^3 / 6 * 3/(2π),              1 ≤ q < 2
            = 0,                                   q ≥ 2
kernel_d(q) = (-2q + 1.5 q^2) * 3/(2π),            q < 1
            = -0.5 (2 - q)^2 * 3/(2π),             1 ≤ q < 2

每个 lane 扫其分到的格子，累加（仅同“流体性”且未 detached、距离 ≤ cutoff）：
    density    += m_j * kernel(d/h) / h^2
    F_pressure += (p_i - p_j 的对称形式) * kernel_d(d/h)/h^3 * m_j   # p = 上一帧 density
    F_viscosity+= (v_i - v_j)/rho_j * d * kernel_d(d/h)/h^3/(d^2+0.25) * m_j
warp reduce -> lane0:
    tempValue1 += (F_pressure * pressureStrength * density + F_viscosity * viscosityStrength) * 2
    tempValue2.x = density
```
锚点：`ObjectProcessor.cuh:86-113,143-352`（`calcKernel`/`calcKernel_d`、`factor` 公式在 `:251-268`、`applyForces` 加速度 `tempValue1/density*0.5` 与截断在 `:458-478`）。

### C.3 细胞神经网络前向（12×16）

```
inputs[0..7]  = Σ_{j 连接的细胞, 未在建} neighbor[j].signals[k] * connectionWeights[j]
inputs[8..11] = own.memory[k]
inputs[12..15]= telemetry(energy, attacked, age, speed)   # 见 NeuronProcessor.cuh:223-240
gateOpen = inputs[0] > 0.1
for row in 0..11:
    if row >= 8 and not gateOpen: future.memory[row-8] = memory[row-8]; continue
    s = bias[row] + Σ_{col=0..15, not(row>=8 && col==0)} weights[row*16+col] * inputs[col]
    s = clamp(activation[row](s), -2, 2)
    if row < 8: future.signals[row] = s else future.memory[row-8] = s
after all cells: signals ← future.signals; memory ← future.memory
```
锚点：`NeuronProcessor.cuh:143-221`。权重 `int8/32`（`NeuralNetWeight.h`），激活函数 6 种（`:242-259`）。

### C.4 基因组变异流水线与谱系分裂

```
applyMutations(data, stats, creature, genome):
    acc = 0
    if genome.applyMetaMutations: applyMutations_meta(genome)      # 扰动各组 mutationRates
    for each group in [neurons, connections, cellTypeProperties, geometry, cellTypeMode,
                       cellType, customization, nodeCustomization, void, constructor]:
        对每 node/gene 按概率抽样（16 线程 block 协作），累加 |delta| 到 acc
    if any node-structure mutation: extendGene / addNode → setWeightsForNewLastNodes → trimGene / deleteNode → correctGenome
    if copyNodeSection: ... → correctGenome
    if moveNodeSection: ... → correctGenome
    if rollOutGene || compactGene: ... → correctGenome
    if any gene mutation: addGene / duplicateGene / deleteGene / swapGene
    delta = acc / numberOfNodes
    creature.accumulatedMutations += delta; creature.accumulatedMutationsInLineage += delta
    stats.addMutations(lineageId, genomeColorBitset, delta)
    if creature.accumulatedMutationsInLineage > newLineageThreshold(0.25):
        creature.lineageId = createLineageId(); creature.accumulatedMutationsInLineage = 0
```
锚点：`MutationProcessor.cuh:111-203,2576-2599`。

### C.5 指针数组压缩 + 条件整堆压缩（GC）

```
# 每 tick，图外
cleanupAfterTimestep:
    grid.cleanup_system()                      # 用 _mapEntries 回写空表项
    tempEntities.{energies,objects,spawningPoints}.reset()
    compactPointerArray(entities.energies -> tempEntities.energies)   # block 局部计数 + 全局原子段
    compactPointerArray(entities.objects  -> tempEntities.objects)
    swap(entities.*, tempEntities.*)
    if heap.numEntries > 0.5 * heap.capacity:  # 设备判定 → D2H 1 字节
        tempEntities.heap.reset()
        copy Particles / SpawningPoints (含 genomes) / Cells genemap
        for cells: mark creatureIndex/genomeIndex = UNSET
        copyGenomes(Step1: atomicExch idx 0=claim, 复制 Genome/Gene/Node/SignalEntry; Step2: 写回指针)
        copyCreatures(Step1/Step2, 含 detectedBy)
        copyCells(Step1: 拷对象并在旧对象 tempValue1 记新偏移; Step2: 用偏移重映射 connections, 清 offspring)
        copyDependentCellData(neuralNetwork, memory.signalEntries)
        swap heaps
```
锚点：`GarbageCollectorKernelsService.cu:16-44`、`GarbageCollectorKernels.cuh:29-64`、`GarbageCollectorKernels.cu:15-322`。

### C.6 能量粒子合并/吸收

```
mergeOrAbsorb(particle):
    other = energyParticleGrid.get(particle.pos)           # 该整数格唯一粒子
    if other && other != particle && |p.pos - other.pos|^2 < 0.5:
        lock both; target.vel = 能量加权; target.energy += p.energy; p.energy = 0; p = null
    else if obj = objectGrid.getFirst(p.pos + p.vel):
        absorbIntoObject(obj, p):  吸收比例 = radiationAbsorption(pos,color)
            cell.rawEnergy += e * factor (若粒子能量<0.01 全给); FoodHelper::mixFood(cell, ..., 0, NoFoodColor)
            p.energy -= e; 若剩余 < NEAR_ZERO 则销毁；否则记录 lastAbsorbedObject 防止连续吸收
```
锚点：`EnergyProcessor.cuh:260-339`。`absorbIntoObject` 跳过流体/固体/静态（静态 Digestor 除外）/在建细胞。

## D. 端到端调用链（带锚点）

**链 1：玩家编辑模式画物体 → GPU 数据 → 渲染**

`CreatorController`（`Gui/Impl/CreatorController.h:32-62`） → `CreatorService::createDisc/createFreehandStroke/...`（`Data/CreatorService.h:40-52`） → `_SimulationFacade::addAndSelectSimulationData(ContentDesc&&)`（`Engine/Interface/SimulationFacade.h:34`） → `_SimulationFacadeImpl::addAndSelectSimulationData`（`Impl/SimulationFacadeImpl.cpp:119-124`） → `EngineWorker::addAndSelectSimulationData`（`Impl/EngineWorker.cpp:136-148`：`getMaxIds` → `NumberGenerator::adaptMaxIds` → `assignNewEntityIds` → `DescConverterService::convertDescriptionToTO`） → `_SimulationCudaFacade::addAndSelectSimulationData`（`Impl/SimulationCudaFacade.cu:256-269`：`copyDataTOtoGpu` → `DataAccessKernelsService::estimateCapacityNeededForGpu`（`Kernels/DataAccessKernels.cu:1338-1388`）→ `resizeArraysIfNecessary` → `removeSelection` → `addData`（`cudaSetGenomeDataFromTO`/`cudaSetCreatureDataFromTO`/`cudaSetCellAndParticleDataFromTO`，`:1095-1147`）→ `cudaAdaptNumberGenerator`（`:1165`） → `syncAndCheck()` → `updateStatistics()`）。

渲染：`MainLoopController::processOperatingMode`（`Gui/Impl/MainLoopController.cpp:319-335`）→ `SimulationRenderer::draw(RenderView)`（`Rendering/Impl/SimulationRenderer.cpp:71-80`）→ `VulkanFrameRenderer::drawScene` 的前置回调 `updateGeometry`（`:180-188`）→ `_SimulationFacade::tryCopyBuffersFromCudaToRenderer`（`Impl/SimulationFacadeImpl.cpp:65-67`） → `EngineWorker::tryCopyBuffersFromCudaToRenderer`（`EngineWorker.cpp:60-68`，`EngineWorkerGuard(this, FrameTimeout)`） → `_SimulationCudaFacade::copyBuffersFromCudaToRenderer`（`SimulationCudaFacade.cu:152-181`：`correctPositionsForRendering` → `getNumRenderObjects` → `geometryBuffers->updateNumObjects` → `isMemoryShareable()? importSharedMemory+extractObjectData : allocateDeviceBuffers+extractObjectData+copyDeviceBuffersTo` → `restorePositions`） → `RenderGraph::execute`（`Rendering/Impl/RenderGraph.cpp:49-97`）→ `VulkanGeometryBuffers::prepareForRendering`（`Rendering/Impl/VulkanGeometryBuffers.cpp:62-90`）。

**链 2：按 Space 运行 → 每 tick 计算 → 统计/保存**

`EngineWorker::runSimulation`（`EngineWorker.cpp:443-446`，置 `_isSimulationRunning=true`） → `runThreadLoop`（`:399-433`） → `_simulationCudaFacade->calcTimesteps(1,false)`（`SimulationCudaFacade.cu:183-186`） → `calcTimestepsInternal(1,false,false)`（`:928-969`）：`checkAndProcessSimulationParameterChanges`（`:1074-1088`）→ `SimulationKernelsService::calcTimestep`（`SimulationKernelsService.cu:198-233`）→ `++_simulationTimestep` → `syncAndCheck` → 每 10 次 `resizeArraysIfNecessary`（`:948-951,538-543`）→ `SimulationParametersUpdateService::updateSimulationParametersAfterTimestep`（`SimulationParametersUpdateService.cu:44-94`，推进层/源位置并读回外能）→ 每 10 步 `updateStatistics()`（`SimulationCudaFacade.cu:471-482` → `StatisticsKernelsService::updateStatistics` → `StatisticsService::addDataPoint`，`StatisticsService.cu:17-86`）与 `takeUpGenomesBySpawningPointsIfDue`（`:484-493`）。
保存：`SaveSimulationRequest` → `PersisterWorker::processRequests`（`PersisterWorker.cpp:131-193`）→ `processRequest(SaveSimulationRequest)`（`:210-261`：从各 Facade 取 `getStatisticsHistory().getCopiedData()`、`getRealTime()`、`getZoom/Center`、`getWorldSize`、`getSimulationParameters`、`getCurrentTimestep`、`getSimulationData()`，调 `SerializerService::serializeSimulationToFiles`，zstd/cereal，`SerializerService.cpp:1928-1946`）。

**链 3：MCP 工具调用**

HTTP `POST /mcp`（`Network/McpServer.cpp:196-206`，127.0.0.1、Origin 白名单 `:137-153`）→ `McpServer::handleMessage`（`:254` 起，JSON-RPC：initialize/tools/list/tools/call）→ `callTool`（`:104-135`）→ 工具 `handler`/`deferredHandler` → 若 deferred：`McpToolExecutor` 把任务入 `_pendingTasks`（`McpTools/Impl/McpToolExecutor.cpp:79-102`），主循环 `process()`（`:24-33`）在 UI 线程执行，回调 `promise.set_value`，HTTP 线程 50ms 轮询 future（`ResultPollInterval`，`:7`）→ 返回 `{content:[{type:text},...], isError}`；`_McpToolsFacadeImpl::addCommandLogEntry` 记录日志（`McpToolsFacadeImpl.cpp:171-197`）。

## E. 证据锚点索引（符号 + 路径:行号，逐条核对）

| # | 符号/事实 | 锚点 |
| --- | --- | --- |
| 1 | `ProgramVersion = "5.0.0-beta.10"` | `source/Base/Resources.cpp:30` |
| 2 | `struct alignas(32) Object` 起始 | `source/Engine/Impl/Kernels/Entities.cuh:664` |
| 3 | `Position/vel/density/type` 字段 | `source/Engine/Impl/Kernels/Entities.cuh:667-670` |
| 4 | `static_assert(sizeof(CellTypeData) == 32` | `source/Engine/Impl/Kernels/Entities.cuh:422` |
| 5 | `NeuralNet`（weights/biases/activation/connectionWeights） | `source/Engine/Impl/Kernels/Entities.cuh:53-59` |
| 6 | `struct __align__(8) LightObject` 与 40 字节解释 | `source/Engine/Impl/Kernels/Entities.cuh:831-874` |
| 7 | `Object::getConnectionIndex` 找不到返回 0 | `source/Engine/Impl/Kernels/Entities.cuh:698-707` |
| 8 | `Creature` 结构（lineageId/accumulatedMutations/detectedBy） | `source/Engine/Impl/Kernels/Entities.cuh:448-524` |
| 9 | `Cell`（usableEnergy/rawEnergy/neuralActivity/constructor） | `source/Engine/Impl/Kernels/Entities.cuh:564-653` |
| 10 | `SimulationData` 字段清单 | `source/Engine/Impl/Kernels/SimulationData.cuh:19-67` |
| 11 | 随机表 `primaryNumberGen.init(1 << 25)` / secondary `1 << 20` | `source/Engine/Impl/Kernels/SimulationData.cu:28-29` |
| 12 | `calcArraySizes` 7/10+3/10 混合公式 | `source/Engine/Impl/Kernels/SimulationData.cu:41-46` |
| 13 | `ArrayFillPercentage=0.5, ArrayResizePercentage=3.0` | `source/Engine/Impl/Kernels/Array.cuh:10-14` |
| 14 | `Heap::getTypedSubArray` 32B 向上取整 | `source/Engine/Impl/Kernels/Array.cuh:176-184` |
| 15 | `UnmanagedArray::tryAddEntry` 满返回 -1 | `source/Engine/Impl/Kernels/Array.cuh:259-269` |
| 16 | `ObjectGrid::set_block`：`atomicCAS(&_mapHead[slot], -1, ...)` + 10 跳链 | `source/Engine/Impl/Kernels/ObjectGrid.cuh:38-73` |
| 17 | `ObjectGrid` 链遍历 `level < 10` | `source/Engine/Impl/Kernels/ObjectGrid.cuh:212` |
| 18 | `ObjectGrid::cleanup_system` | `source/Engine/Impl/Kernels/ObjectGrid.cuh:196-203` |
| 19 | `EnergyParticleGrid::set_block` 每整数格一个粒子 | `source/Engine/Impl/Kernels/EnergyParticleGrid.cuh:33-55` |
| 20 | `OccupancyGrid`：TileSize=8、BlockSize=32、MaxAreaSize=17 | `source/Engine/Impl/Kernels/OccupancyGrid.cuh:16-18` |
| 21 | `DensityGrid` SlotSize=8；`addFreeCell` 位打包 | `source/Engine/Impl/Kernels/DensityGrid.cuh:5-16,79-91` |
| 22 | `calcSystemThreadPartition`/`calcBlockPartition`/`calcWarpPartition` | `source/Engine/Impl/Kernels/Base.cuh:62-99` |
| 23 | `SystemDoubleLock::tryLock` | `source/Engine/Impl/Kernels/Base.cuh:279-314` |
| 24 | `WorldGeometry` wrap 公式 `fmaf(-size, rintf(...))` | `source/Engine/Impl/Kernels/WorldGeometry.cuh:76-77` |
| 25 | `CudaNumberGenerator::randomForAllThreads` | `source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:82-91` |
| 26 | `getRandomNumber` 原子游标取表 | `source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:130` |
| 27 | `createEntityId/createLineageId` | `source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-105` |
| 28 | `ObjectProcessor::calcKernel` 三次样条核 | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:86-113` |
| 29 | `calcFluidForces_reconnectCells_correctOverlap`：warp 划分+扫描 | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:143-352` |
| 30 | 压力因子/粘性公式与融合调度 | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:251-275` |
| 31 | `calcConnectionForces` 弹簧力公式与撕裂 | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:480-554` |
| 32 | `checkForces` 超力断连（`maxForceDecayProbability`） | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:437-456` |
| 33 | `verletPositionUpdate`/`verletVelocityUpdate` | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:556-589` |
| 34 | `radiation()`：`radiationProbability` 抽样与粒子发射 | `source/Engine/Impl/Kernels/ObjectProcessor.cuh:640-707` |
| 35 | `scheduleDeleteObject` 减 `creature->numCells` | `source/Engine/Impl/Kernels/ObjectConnectionProcessor.cuh:116-128` |
| 36 | `processDeleteObjectOperations` `atomicExch(nullptr)` + 能量粒子 | `source/Engine/Impl/Kernels/ObjectConnectionProcessor.cuh:196-212` |
| 37 | `tryAddConnectionWithRelAngle_oneWay` 角度扇区插入 | `source/Engine/Impl/Kernels/ObjectConnectionProcessor.cuh:307-418` |
| 38 | 被注释掉的 crossing 检查（`!!! Performance intensive !!!`） | `source/Engine/Impl/Kernels/ObjectConnectionProcessor.cuh:319-322` |
| 39 | `NeuronProcessor::processCell`（输入装配/点积/门控/钳制） | `source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-221` |
| 40 | `calcTelemetryInput` 能量/被攻击/年龄/速度 | `source/Engine/Impl/Kernels/NeuronProcessor.cuh:223-240` |
| 41 | `isAutoTriggered` 相位 `(timestep + creature->id) % interval` | `source/Engine/Impl/Kernels/NeuronProcessor.cuh:101-111` |
| 42 | `CellProcessor::performEnergyFlow` 能量流动与 `timestep % 60` | `source/Engine/Impl/Kernels/CellProcessor.cuh:289-404` |
| 43 | `CellProcessor::decay` 能量/年龄判死 | `source/Engine/Impl/Kernels/CellProcessor.cuh:440-503` |
| 44 | `headUpdate_calcFutureValue` 头部角度传播 | `source/Engine/Impl/Kernels/CellProcessor.cuh:175-255` |
| 45 | `collectCellTypeOperations` 队列收集 | `source/Engine/Impl/Kernels/CellProcessor.cuh:39-59` |
| 46 | `ConstructorProcessor::checkReadyAndMutate` | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:121-154` |
| 47 | `mutateGenome` 克隆 + `applyMutations` + `mutatedGenomes` | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:314-343` |
| 48 | `constructCell`/`createConstructionData` | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:273-428` |
| 49 | `continueConstructionOnBranch` 连接改写 | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:525-665` |
| 50 | `processSpawnedSeeds` 中 `return;`（循环内提前退出） | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:99-119` |
| 51 | 预览 HACK：`object->pos.y += PREVIEW_HEIGHT/3` | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:303-306` |
| 52 | `processBoundConstructor` 认领 spawning point | `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:952-966` |
| 53 | `MutationProcessor::applyMutations` 总流水线 | `source/Engine/Impl/Kernels/MutationProcessor.cuh:111-203` |
| 54 | `applyMutations_neurons` | `source/Engine/Impl/Kernels/MutationProcessor.cuh:204-252` |
| 55 | `applyMutations_meta` 元突变 | `source/Engine/Impl/Kernels/MutationProcessor.cuh:2430-2574` |
| 56 | `updateAccumulatedMutationsAndLineageId` 新谱系阈值 | `source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599` |
| 57 | `isRandomEvent` 双生成器 | `source/Engine/Impl/Kernels/MutationProcessor.cuh:2609-2616` |
| 58 | `GeneGraphProcessor::voidNodesUnreachableFromLastNode` | `source/Engine/Impl/Kernels/GeneGraphProcessor.cuh:34-149` |
| 59 | `removeCyclesNotThroughRoot` DFS 去环 | `source/Engine/Impl/Kernels/GeneGraphProcessor.cuh:204-289` |
| 60 | `limitGenesWithSeparation` | `source/Engine/Impl/Kernels/GeneGraphProcessor.cuh:291-381` |
| 61 | `updateTransitiveNumCells` | `source/Engine/Impl/Kernels/GeneGraphProcessor.cuh:461-530` |
| 62 | `SensorProcessor::initialScan` 64 射线 | `source/Engine/Impl/Kernels/SensorProcessor.cuh:167-220` |
| 63 | `pack`/`unpack`/`writeSignal` | `source/Engine/Impl/Kernels/SensorProcessor.cuh:831-853` |
| 64 | `registerDetection` `detectedBy` 扩容 | `source/Engine/Impl/Kernels/SensorProcessor.cuh:523-549` |
| 65 | `calcCreatureDensityFromNumCells` 对数公式 | `source/Engine/Impl/Kernels/SensorProcessor.cuh:876-885` |
| 66 | `AttackerProcessor::processCell` 攻击判定/食物链矩阵 | `source/Engine/Impl/Kernels/AttackerProcessor.cuh:39-204` |
| 67 | `countDefenderCells` 相连防御者 | `source/Engine/Impl/Kernels/AttackerProcessor.cuh:248-265` |
| 68 | `MuscleProcessor::autoBending` | `source/Engine/Impl/Kernels/MuscleProcessor.cuh:137-250` |
| 69 | `DigestorProcessor::processCell` 转化阈值 | `source/Engine/Impl/Kernels/DigestorProcessor.cuh:29-37` |
| 70 | `FoodHelper::mixFood` 颜色份额滞回 | `source/Engine/Impl/Kernels/FoodHelper.cuh:22-44` |
| 71 | `EnergyProcessor::moveParticleAndBounceOffSolids` | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:155-183` |
| 72 | `findFirstConnectionHit` 8 线程组归约 | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:186-211` |
| 73 | `mergeOrAbsorb`/`absorbIntoObject` | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:260-339` |
| 74 | `splitHighEnergyParticles` | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:341-373` |
| 75 | `transformIntoFreeCells` | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:375-394` |
| 76 | `createEnergyParticle` 外能回流/源选择 | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:417-466` |
| 77 | `provideExternalEnergyForSources` 分粒子 | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:468-508` |
| 78 | `takeExternalEnergy` 原子扣减/Infinity | `source/Engine/Impl/Kernels/EnergyProcessor.cuh:510-522` |
| 79 | `SpawningPointProcessor::selectGenomesForUptake` | `source/Engine/Impl/Kernels/SpawningPointProcessor.cuh:78-102` |
| 80 | `tryCreateSeed`/`addGenome` | `source/Engine/Impl/Kernels/SpawningPointProcessor.cuh:202-277` |
| 81 | `cudaNextTimestep_prepare`（队列容量启发式、外能计数清零） | `source/Engine/Impl/Kernels/SimulationKernels.cu:20-47` |
| 82 | 构造器变异 kernel 的 `__shared__ SimulationData` 拷贝 | `source/Engine/Impl/Kernels/SimulationKernels.cu:156-167` |
| 83 | `cudaNextTimestep_cellType_*` 转发 | `source/Engine/Impl/Kernels/SimulationKernels.cu:248-301` |
| 84 | `launchTimestepKernels` 全顺序（含 `sensor before attackers` 注释） | `source/Engine/Impl/SimulationKernelsService.cu:83-174` |
| 85 | `executeCellFunction = timestep % TIMESTEPS_PER_CELL_FUNCTION == 0` | `source/Engine/Impl/SimulationKernelsService.cu:76` |
| 86 | `calcTimestep` 图缓存/`cudaGraphLaunch`/GC 在同步后 | `source/Engine/Impl/SimulationKernelsService.cu:198-233` |
| 87 | `CudaGraphConfig` 字段 | `source/Engine/Impl/SimulationKernelsService.cuh:14-24` |
| 88 | `launchPreviewKernels` 简化图 | `source/Engine/Impl/SimulationKernelsService.cu:250-355` |
| 89 | `prepareForSimulationParametersChanges` 清缓存 + `cudaResetDensity` | `source/Engine/Impl/SimulationKernelsService.cu:421-438` |
| 90 | `cleanupAfterTimestep` 调用序列与 `cudaCheckIfCleanupIsNecessary` 判定 | `source/Engine/Impl/GarbageCollectorKernelsService.cu:16-44` |
| 91 | `cudaCleanupPointerArray`（block 局部计数 + 段分配） | `source/Engine/Impl/Kernels/GarbageCollectorKernels.cuh:29-64` |
| 92 | `cudaCleanupCellsStep1/2`、`cudaCleanupGenomesStep1/2`、`cudaCheckIfCleanupIsNecessary` | `source/Engine/Impl/Kernels/GarbageCollectorKernels.cu:15-57,186-322` |
| 93 | 初始化 `_cudaSimulationData->resizeObjectsAndTempObjects({100000,100000,10000000,1000})` | `source/Engine/Impl/SimulationCudaFacade.cu:106-108` |
| 94 | `copyBuffersFromCudaToRenderer` | `source/Engine/Impl/SimulationCudaFacade.cu:152-181` |
| 95 | `calcTimestepsInternal` 统计/容量/参数更新节拍 | `source/Engine/Impl/SimulationCudaFacade.cu:928-969` |
| 96 | `resizeArrays` 复用 GC 拷贝管线 | `source/Engine/Impl/SimulationCudaFacade.cu:971-1001` |
| 97 | `checkAndProcessSimulationParameterChanges` 写常量内存 | `source/Engine/Impl/SimulationCudaFacade.cu:1074-1088` |
| 98 | GPU 选择排序键与 `>=705` 校验 | `source/Engine/Impl/SimulationCudaFacade.cu:809-838` |
| 99 | `EngineWorker::runThreadLoop` | `source/Engine/Impl/EngineWorker.cpp:399-433` |
| 100 | `EngineWorkerGuard` 握手与 500ms/7s 超时 | `source/Engine/Impl/EngineWorker.cpp:687-718` |
| 101 | `measureTPS`/`slowdownTPS`/`waitAndAllowAccess` | `source/Engine/Impl/EngineWorker.cpp:637-685` |
| 102 | `new std::thread(&EngineWorker::runThreadLoop, &_worker)` | `source/Engine/Impl/SimulationFacadeImpl.cpp:36` |
| 103 | `TaskProcessor` 三个后台处理器 | `source/Gui/Impl/MainLoopController.cpp:93-95` |
| 104 | `KernelLaunchSettingsService::calcNumBlocks`（128/SM, min 1024） | `source/Engine/Impl/KernelLaunchSettingsService.cu:46-51` |
| 105 | `calcFluidWarpsPerBlock` 占满率选择 | `source/Engine/Impl/KernelLaunchSettingsService.cu:53-68` |
| 106 | `CudaGeometryBuffers::importSharedMemory` | `source/Engine/Impl/Kernels/CudaGeometryBuffers.cu:45-73` |
| 107 | `importExternalMemory` Win32/Fd 句柄 | `source/Engine/Impl/Kernels/CudaGeometryBuffers.cu:12-34` |
| 108 | `GeometryKernelsService::isSharedMemoryWorking` 0xA5 校验 | `source/Engine/Impl/GeometryKernelsService.cu:59-89` |
| 109 | `extractObjectData` 与 4 遍轮廓平滑 | `source/Engine/Impl/GeometryKernelsService.cu:137-219` |
| 110 | `GeometryBufferType_` 10 类缓冲 | `source/Engine/Interface/GeometryBuffers.h:129-143` |
| 111 | `SharedGeometryMemory` 结构 | `source/Engine/Interface/GeometryBuffers.h:167-173` |
| 112 | Vulkan 外部内存句柄类型/扩展名 | `source/Rendering/Impl/VulkanContext.cpp:36-40` |
| 113 | `_memorySharingSupported = sameGpuAsEngine && hasExtension(...)` | `source/Rendering/Impl/VulkanContext.cpp:847` |
| 114 | `_VulkanGeometryBuffers::shareMemory` → `exportMemory` | `source/Rendering/Impl/VulkanGeometryBuffers.cpp:35-38` |
| 115 | `SimulationRenderer::draw` 两阶段回调 | `source/Rendering/Impl/SimulationRenderer.cpp:71-80` |
| 116 | `isRayTracingActive`/`selectGraph` | `source/Rendering/Impl/SimulationRenderer.cpp:189-200` |
| 117 | `RenderGraph::execute` | `source/Rendering/Impl/RenderGraph.cpp:49-97` |
| 118 | `SerializeSimulationToFiles` zstd 流 | `source/Persister/Interface/SerializerService.cpp:1928-1946` |
| 119 | `deserializeDescription` 版本校验 | `source/Persister/Interface/SerializerService.cpp:2256-2272` |
| 120 | `serializeGenomeToFile` 包装成 ContentDesc | `source/Persister/Interface/SerializerService.cpp:2010-2030` |
| 121 | `isVersionOutdated`（major<5 拒绝、4.0-alpha<2 拒绝） | `source/Base/VersionParserService.cpp:67-81` |
| 122 | `ZstdStream` `DefaultCompressionLevel=13`、`recommendedWorkerCount` | `source/Persister/Interface/ZstdStream.h:20-26` |
| 123 | `PersisterWorker::processRequest(SaveSimulationRequest)` 取数顺序 | `source/Persister/Impl/PersisterWorker.cpp:210-261` |
| 124 | `PersisterWorker::processRequest(ReadSimulationRequest)` | `source/Persister/Impl/PersisterWorker.cpp:263-294` |
| 125 | `generateFilename` `prefix_<timestep>[-i].sim` | `source/Persister/Impl/PersisterWorker.cpp:197-207` |
| 126 | `TemporalControlService::MaxNumPreviousTimesteps=20`、`Snapshot` | `source/Engine/Interface/TemporalControlService.h:17,30-37` |
| 127 | `TemporalControlService::calcSingleTimestep` 先快照再步进 | `source/Engine/Interface/TemporalControlService.cpp:9-17` |
| 128 | `McpServer` `Endpoint="/mcp"`、协议版本、`DefaultPort=8765` | `source/Network/McpServer.cpp:22-24`、`source/Network/McpServer.h:49` |
| 129 | `isOriginAllowed` | `source/Network/McpServer.cpp:137-153` |
| 130 | `McpToolExecutor::executeInProcess` 任务队列 + 50ms 轮询 | `source/McpTools/Impl/McpToolExecutor.cpp:79-102` |
| 131 | `McpToolsFacadeImpl::createTools` 分组 | `source/McpTools/Impl/McpToolsFacadeImpl.cpp:143-178` |
| 132 | `StatisticsService::updateTimeline`/`emitSample` 自适应降采样 | `source/Engine/Impl/StatisticsService.cu:122-170` |
| 133 | `SimulationStatistics::LineageMapCapacity` 等 | `source/Engine/Impl/Kernels/SimulationStatistics.cuh:12-126` |
| 134 | `LineageIdMap::Capacity = 1 << 18` | `source/Engine/Impl/Kernels/LineageIdMap.cuh:20` |
| 135 | `DataAccessKernels` `cudaEstimateCapacityNeededForTO_step2` | `source/Engine/Impl/Kernels/DataAccessKernels.cu:1253-1336` |
| 136 | `cudaGetObjectDataWithoutConnections` 区域过滤 + `tempValue1` 标记 | `source/Engine/Impl/Kernels/DataAccessKernels.cu:1002-1020` |
| 137 | `cudaApplyCataclysm` 空实现（整段注释） | `source/Engine/Impl/Kernels/EditKernels.cu:722-753` |
| 138 | `SimulationFacade::applyCataclysm` 仍暴露 | `source/Engine/Interface/SimulationFacade.h:86` |
| 139 | `HashMap::contains` 10 步 Workaround 注释 | `source/Engine/Impl/Kernels/HashMap.cuh:61,79` |
| 140 | `HashMap::insertOrAssign` 自旋锁 | `source/Engine/Impl/Kernels/HashMap.cuh:34-57` |
| 141 | `SimulationRunner::calcTimestepsWithLiveOutput` 自适应分块 | `source/Apps/Alien-cli/SimulationRunner.cpp:55-113` |
| 142 | `SimulationRunner.cpp` `calcNextChunkSize`（100ms、MaxChunkGrowth=4） | `source/Apps/Alien-cli/SimulationRunner.cpp:23-35` |
| 143 | `PreviewWidget::updatePreview` 检测基因组变化/重载预览 | `source/Gui/Impl/PreviewWidget.cpp:70-110` |
| 144 | `PreviewWidget::calcPreview` 调 `calcTimestepsForPreview` | `source/Gui/Impl/PreviewWidget.cpp:130-167` |
| 145 | `IntegrationTestFramework` 全局单 Facade 上下文/按 worldSize 重建 | `source/Engine/Impl/Tests/IntegrationTestFramework.cpp:17-53` |
| 146 | 文档 500 TPS 与对象数 | `resources/docs/watch-a-world.md:116`、`resources/docs/evolution.md:15-19` |
| 147 | 文档“两次运行可不同” | `resources/docs/evolution.md:50` |
| 148 | `SimulationParameters` 默认值区（物理/辐射/能量/攻击/传感器） | `source/Data/SimulationParameters.h:87-196` |
| 149 | `EngineConstants.h` 全部常量（6/16/10/32/6/20/40/100 等） | `source/Data/EngineConstants.h:3-34` |
| 150 | `CellTypeConstants.h` 枚举与默认（攻击、防御、注入、肌肉、通信、spawning point） | `source/Data/CellTypeConstants.h:27-558` |

> 说明：第 1–150 条中，1–76 与 81–143 在本报告中被直接引用或由阅读上下文核对；`resources/docs/evolution.md:15-19` 等为内置文档行号。

## F. 术语 / 枚举速查

| 术语/枚举 | 值/成员 | 解释 | 锚点 |
| --- | --- | --- | --- |
| `ObjectType_` | Solid(0), Fluid(1), FreeCell(2), Cell(3), Count | 运行时对象类型 | `CellTypeConstants.h:36-43` |
| `CellType_` | Base, Depot, Sensor, Generator, Attacker, Injector, Muscle, Defender, Reconnector, Detonator, Digestor, Memory, Communicator, Void, Count（共 14 + 哨兵） | 细胞功能类型（注意 README 写 15 个，源码 14 个） | `CellTypeConstants.h:46-63` |
| `CellState_` | Ready, UnderConstruction, BeingActivated, Dying, InstantDying | 细胞生命周期状态 | `CellTypeConstants.h:88-96` |
| `CellEvent_` | No, Attacking, Attacked, Detonation | 渲染/遥测事件 | `CellTypeConstants.h:119-125` |
| `ActivationFunction_` | Tanh, BinaryStep, Identity, Abs, Gaussian, Mod | 12 个输出神经元的激活函数 | `CellTypeConstants.h:99-108` |
| `ConstructorShape_` | Segment, Triangle, Rectangle, Hexagon, Tube, LargeLolli, SmallLolli, Zigzag | 基因的形状生成器 | `CellTypeConstants.h:151-163` |
| `ProvideEnergy_` | CellOnly, TransitiveCells, Free | 构造器能量供给方式 | `CellTypeConstants.h:172-179` |
| `ProvideEnergyGenome_` | CellOnly, TransitiveCells | 基因里可选的两档 | `CellTypeConstants.h:181-187` |
| `SensorMode_` | DetectEnergy, DetectSolid, DetectFreeCell, DetectCreature | 传感器模式 | `CellTypeConstants.h:306-314` |
| `LineageRestriction_` | No, RelatedLineage, UnrelatedLineage | 传感器/通信器按谱系过滤 | `CellTypeConstants.h:297-304` |
| `MuscleMode_` | AutoBending, ManualBending, AngleBending, AutoCrawling, ManualCrawling, DirectMovement | 肌肉模式 | `CellTypeConstants.h:338-348` |
| `AttackerMode_` | FreeCell, Creature | 攻击对象 | `CellTypeConstants.h:364-370` |
| `DefenderMode_` | DefendAgainstAttacker, DefendAgainstInjector | 防御模式 | `CellTypeConstants.h:380-386` |
| `InjectorMode_` | InjectOnlyEmptyCells, InjectAll | 注入模式（`CellTypeConstants.h:405-411`；`Injector` 处理器另有实现） | `CellTypeConstants.h:405-411` |
| `DetonatorState_` | Ready, Activated, Exploded | 引信状态 | `CellTypeConstants.h:427-433` |
| `ReconnectorMode_` | Solid, FreeCell, Creature | 重连对象 | `CellTypeConstants.h:443-450` |
| `MemoryMode_` | SignalDelay, SignalRecorder, SignalStorage, SignalIntegrator | 记忆模式 | `CellTypeConstants.h:481-489` |
| `SignalRecorderState_` | Idle, Recording, Reading | 记录器状态 | `CellTypeConstants.h:496-502` |
| `CommunicatorMode_` | Sender, Receiver | 通信模式 | `CellTypeConstants.h:521-527` |
| `GeneratorMode_` | SquareSignal, SawtoothSignal | 信号发生器模式 | `CellTypeConstants.h:242-248` |
| `SpawningPointMode_` | Fixed, Collecting | 投放点模式 | `CellTypeConstants.h:537-543` |
| `LayerShapeType_` / `ForceField_` | Circular/Rectangular；None/Radial/Central/Linear/PerlinNoise | 层形状/力场 | `SimulationParametersTypes.h:174-193`、`ForceFieldKernels.cu:21-78` |
| `Channels`（各细胞） | `CellTypeActivation=0`、`GeneratorOutput=0`、`SensorWithRelocationScan=0`、`SensorFoundResult=0`、`SensorAngle=1`、`SensorMass=2`、`SensorDistance=3`、`MuscleAngle=1`、`AttackerSuccess=2`、`InjectorSuccess=1`、`ConstructorSuccess=4`、`ReconnectorSuccess=2`、`MemoryReadWriteAction=0`、`CommunicatorAngle=1`、`CommunicatorDistance=3` | 8 通道信号含义 | `CellTypeConstants.h:17-20,137-140,225-228,269-276,324-327,359-362,396-399,438-441,460-463,507-511` |
| `TelemetryInputs` | Energy=0, Attacked=1, Age=2, Speed=3 | 遥测输入通道（映射到输入 12..15） | `CellTypeConstants.h:27-33`、`NeuronProcessor.cuh:223-240` |
| `ObjectType_Cell` 的 `typeData` 成员 | `base/depot/sensor/generator/attacker/injector/muscle/defender/reconnector/detonator/digestor/memory/communicator/voidCell` | 与 `CellType_` 一一对应 | `Entities.cuh:405-421` |
| “粒子 vs 对象” | `Object`（固体/流体/自由细胞/细胞）与 `Energy`（能量粒子） | README 的“particles”通常指 Object；“energy particles”是 `Energy` | `Entities.cuh:15-44,655-661` |
| `particle`（变量） | 多指 `Energy*`；`cudaCleanupParticles` 也清理 Energy | 注意歧义 | `GarbageCollectorKernels.cu:152-171` |
| `T0/TO` | Transfer Object，`TOs` 里扁平数组 + 堆字节 | 主机↔设备传输格式 | `TOs.cuh:545-561` |
| “簇（cluster）” | 固体连通簇，仅用于刚性补偿与编辑器选择（`includeClusters`） | 不是生物群体 | `ClusterProcessor.cuh`、`Entities.cuh:526-538` |
| `separation` | 构造器属性：通过 genes+constructors 以前缀表示的嵌套“构建发生分离” | 构造完成后子代与亲代脱离 | `Entities.cuh:80`、`ConstructorHelper.cuh:58`、`ConstructorProcessor.cuh:465-466,586,616-633` |
| `provideEnergy` | CellOnly / TransitiveCells / Free | 构造器能量支付策略 | `Entities.cuh:78`、`ConstructorProcessor.cuh:759-896` |

## G. 未验证项与待核验清单

1. **`Object` 的精确 `sizeof` 未编译验证**：主报告依据 `Entities.cuh:831` 注释“~500-byte Object”；字段偏移是按声明顺序与对齐推算。若需精确值，应在带 CUDA 的构建树中 `static_assert(sizeof(Object)==...)` 或打印。
2. **“百万粒子实时”**：仓库无基准数据；仅有内置文档的 39K–259K 对象数与 500 TPS 示例（`resources/docs/watch-a-world.md:116`、`resources/docs/evolution.md:15-19`）。待核验：在 RTX 40 系列上运行 `Evolution/Presets/Vortices/Base` 的 TPS 与 `KernelProfiler` 逐核耗时（需编译+GPU，本次不做）。
3. **`processSpawnedSeeds` 中的 `return`（`ConstructorProcessor.cuh:114`）**：主报告标为 `[推断]` 的潜在 bug/延迟；未运行测试验证其是否导致可观察的种子处理丢失。核验方法：构造两个同线程分区内的分离种子、其中一个 `hasSpawnedSeedFailed()` 为真，观察另一个是否在本 tick 未被 `processSeparatingSeed` 更新。
4. **`applyCataclysm` 是否在 GUI 有入口**：本报告确认内核为空、Facade 暴露（`EditKernels.cu:722-753`、`SimulationFacade.h:86`），但未在 `Gui/Impl` 中检索其所有调用点以确认 UI 是否禁用/隐藏；核验：`rg "applyCataclysm" source/Gui source/McpTools`。
5. **DensityGrid 8 位计数回绕**：`DensityGrid.cuh:79-91` 每色每槽 8 位，>255 回绕属 `[推断]`；未做数值实验。
6. **20 层参数的开销倍率**：`ParameterCalculator::calcParameter` 对每个位置相关参数循环 `numLayers`，未量化开启 20 层后的 TPS 下降；核验：用 `KernelProfiler` 对比 `numLayers=0` 与 20。
7. **CPU/GPU 基因图一致性**：存在 `CpuGeneGraphProcessor` 与 `GeneGraphProcessorParityTests.cpp`，本次未读其实现与断言；迁移时若重写基因图清理，需要参考其等价性约束。
8. **MutationProcessor 未逐行读完**：`applyMutations_cellTypeProperties`/`geometry`/`customization`/`constructor`/`rollOutGene`/`compactGene`/`copyNodeSection`/`moveNodeSection` 等仅读取函数名与部分片段（`MutationProcessor.cuh:285-620,801-1165,1533-2306`）；主报告对其行为描述限于流水线级。
9. **Rendering 光追细节**：`RayTracingSteps.cpp`、`RayTracingComputePipeline.cpp`、`RayTracingLayout.cpp`、`Shaders/*`（81 个头文件生成的 GLSL）未展开；"光追可选/回退"结论来自 `VulkanContext.cpp:43-47,847` 与 `SimulationRenderer.cpp:189-200`。
10. **网络层 `NetworkService` 与 `Server/main.py` 协议细节**：仅看 `McpServer`、`PersisterWorker` 片段与 `main.py` 路由；未逐项核对 HTTP 端点/认证/上传分片协议。
11. **`DescConverterService.cpp`（1,791 行）**：未精读；其“Desc↔TO”行为按接口与被调用点描述。迁移时它是“描述层”关键参考，应补齐。
12. **`SimulationKernelsService::calcTimestep` 的 `reportProfilingContext()` 每步调用开销**：`SimulationCudaFacade.cu:939` 无条件调用，但内部先 `KernelProfiler::isEnabled()` 提前返回（`:1005-1007`）；常态开销可忽略，debug 下会 `cudaGetDeviceProperties` 等，未实测。
13. **`ObjectGrid` 单格 10 链上限**：主报告 Q5/§12 标 `[推断]`；未找到对超限的日志或测试。核验：构造 >10 个重叠对象后的传感器检测。
14. **`neuralNet` 的 288 字节计算**：按字段（192+48+12+24=276，`__align__(16)`→288）推算，未编译验证（可能 280/288，取决于 padding）。
15. **`README.md:50` “15 cell types”与代码 14 个枚举的差异**：已核对 `CellTypeConstants.h:46-81`；未追踪 README 是否把 `Constructor` 或 `CellType_Count` 计入。
16. **外部资料**：本次未联网核对论文（`Heinemann 2008`，README 引用）与 ALIEN 网站；所有结论来自仓库源码/内置文档/发布说明。

## H. 读源码时最反直觉的 12 个事实（每条带锚点与含义）

1. **“网络”输入不是本细胞状态，而是邻居信号的加权和**：`NeuronProcessor::processCell` 里 8 个标准通道输入是 `Σ neighbor.signals[k] * connectionWeights[j]`，本细胞自己的信号不会直接回灌（除非经网络输出再作为邻居输入在下一轮回来）（`source/Engine/Impl/Kernels/NeuronProcessor.cuh:154-168`）。含义：单个细胞的“感受野”由连接拓扑和 6 个 `connectionWeights` 决定，记忆输出用输入 0 门控（`:183-189`）。
2. **判断“是否被看到”是攻击的前置条件**：`AttackerProcessor` 在 Creature 模式下要求 `otherCell->creature->isDetectedBy(creatureIdPart, otherObject->color)` 才扣血（`source/Engine/Impl/Kernels/AttackerProcessor.cuh:146`）；`detectedBy` 每 6 tick 由 `resetSensorDetections` 清空（`SensorProcessor.cuh:121-132`）再由带 `tagForAttackers` 的 DetectCreature 传感器写入（`:162-164,435-481`）。含义：攻击者离开或关掉 Sensor、或者传感器被关掉 `tagForAttackers`，就变成“瞎打不着”。
3. **头部细胞决定全生物的“前方”且断头即死**：`headCell` 的 `frontAngle = creature->genome->frontAngle`（`CellProcessor.cuh:235-242`），非头细胞按邻居 `headUpdateId` 传播角度（`:175-215`）；头部 `lastUpdate` 超过 `2*CELL_UPDATE_INTERVAL=200` 个细胞功能步（约 1200 tick）未更新则 `CellState_Dying`（`:151-153`）；新生物的头部若在 100 tick 确认周期内未 `BeingActivated` 会因 `CreatureState_HostUnconfirmed` 判死（`:154-157`）。含义：生物的“朝向”是拓扑属性不是几何属性；繁殖必须完成整个激活链。
4. **能量不是 USABLE 一种，而是“可用能/原料能/储备能/仓库能”四本账**：`Cell::getEnergy()` 汇总 `usableEnergy + rawEnergy + constructor.reservedEnergy + (Depot? storedUsableEnergy) `（`Entities.cuh:612-622`）；攻击吸收顺序是 Depot→reserved→usable（`AttackerProcessor.cuh:218-231`）；能量流动只传导 `usableEnergy`（上限 2.0/步，`CellProcessor.cuh:345-354`）与 `rawEnergy`（进入 Digestor 才转化，`DigestorProcessor.cuh:29-37`）。含义：一个细胞“吃饱”后不会自动变成可用能，必须靠 Digestor，否则只是原料。
5. **外能池不是无限背景资源，而是可守恒的第五本账**：`externalEnergy` 是设备端 `double`（`SimulationData.cu:14`），来源有 `externalEnergyInflowForSources/Constructor/SpawningPoints`，回收有 `externalEnergyBackflowFactor`（`EnergyProcessor.cuh:448-457`）与种子失败归还（`ConstructorProcessor.cuh:968-979`）；初值为 0 时一切靠世界内初始能量。含义：做“开放演化”实验时，它既决定总能量，也决定能量是否集中注入到源/构造器；`Infinity<float>::value` 特判为无限（`EnergyProcessor.cuh:512-514`）。
6. **“自由细胞”没有任何 AI，却承担食物链底层**：`FreeCell` 只有 `energy/age/event`（`Entities.cuh:553-562`），靠粒子能量 ≥ `normalCellEnergy` 时由 `transformIntoFreeCells` 生成（`EnergyProcessor.cuh:375-394`），因能量低于 `minCellEnergy` 或 `maxCellAge` 判死。含义：Who-eats-whom 的“植物/腐殖质”就是无基因组的自由细胞。
7. **同一个“世界”其实有两个 `SimulationData`**：主世界与预览世界（`_cudaSimulationData` 与 `_cudaPreviewData`，`SimulationCudaFacade.cu:81-95`），预览有独立参数集（`:545-556`）、独立统计对象、独立步数，编辑器每次调 `calcTimestepsForPreview` 会临时 `cudaMemcpyToSymbol` 写入预览参数再写回主参数（`:568-602`）。含义：内存预算里常驻两份随机表（约 2×138MB）与两份网格，低显存卡要注意。
8. **显示用的 `tick` 可能不等于设备端 `timestep`**：设备端由 `cudaNextTimestep_incTimestep` 自增 `*data.timestep`（`SimulationKernels.cu:340-343`），主机侧 `++_simulationTimestep` 在 `calcTimestepsInternal` 手动镜像（`SimulationCudaFacade.cu:941-944`）；`setCurrentTimestep` 直接 `copyToDevice` 覆盖（`:521-529`）。含义：任何外部改动都必须同步两边；阅读 `calcTimestepsForPreview` 时可见注释 “SimulationData::timestep is already updated in the kernels”（`:580`、`:597`）。
9. **`maxForce` 不是硬上限，而是“可能断连”的阈值**：`checkForces` 在力超过 `maxForce` 时以 `maxForceDecayProbability=0.2` 的概率调度删除全部连接（`ObjectProcessor.cuh:449-454`），而不是把力截断；真正的硬上限是 `maxAcceleration=0.4` 与 `maxVelocity=2.0`（`:101,96,468-475`）；`maxBindingDistance`（默认 3.6）才是连接撕裂的几何阈值（`:505-512`）。含义：力过大首先导致“散架”，其次才是限速。
10. **“分离（separation）”不是细胞类型，而是构造器的属性**：`Constructor::separation` 与 `geneIndex` 共同决定 `createsNewCreature`（`ConstructorHelper.cuh:58`），从而决定是否新建 `Creature`、是否克隆/变异基因组（`ConstructorProcessor.cuh:322-328,355-361`）。含义：5.0 的基因图里“物种/个体”的边界由构造器的 `separate` 标志画出；`limitGenesWithSeparation` 限制最多 `MaxGenesWithSeparation=2` 个不同基因以分离方式搭建（`GeneGraphProcessor.cuh:291-381`、`CellTypeConstants.h:147`）。
11. **存档里的“统计历史”远大于游戏状态本身**：`StatisticsHistoryData` 保存所有颜色时间线 + 每个谱系独立时间线（`StatisticsHistory.h:70-77`），且每条时间线上限 1000 点（`StatisticsService.cu:13,155-170`）；`SimulationDesc` 同时保存 `_statistics` 与 `_mainData`（`PersisterWorker.cpp:221-228`）。含义：保存 259K 对象的世界时，CPU 侧耗时相当一部分花在 `getStatisticsHistory().getCopiedData()` 的拷贝上（且 `StatisticsHistory::getCopiedData` 持锁，`StatisticsHistory.h:79-92`）。
12. **GPU 内核“队列满”不是错误而是正常路径**：`UnmanagedArray::tryAddEntry/tryGetEntries` 满时原子回滚并返回 −1（`Array.cuh:259-280`），调度方多直接忽略（如 `scheduleAddConnectionPair` 不检查返回值，`ObjectConnectionProcessor.cuh:74-84`）。含义：ALIEN 把“容量启发式”当作性能保护而不是强一致保证；自研系统若需要“操作不丢”，必须换成可溢出的队列或重试计数。

## I. 把 ALIEN 模式落到自研 WorldBox-like 的最小原型蓝图

> 面向“网格世界 + 实体 AI + 宏观演化”的 CPU（可选 GPU 加速）引擎。以下为 `[归纳]` 的组合建议，并非 ALIEN 现有代码，但每个部件在 ALIEN 中有对应锚点可查。

### I.1 状态分层与模块边界

```
GameState (runtime, SoA + free-list)        ← 对应 ALIEN Entities/Heap
  ├─ cells[]      网格/位置单元 + 地块属性（对应 Object + DensityGrid）
  ├─ entities[]   生物/建筑/物品（稳定 u64 id；空槽用 alive=false）
  ├─ agents       行为体 = 实体 + 小型可进化控制器（对应 NeuralNet）
  ├─ projects[]   建造/生产任务队列（对应 Constructor 的施工流）
  ├─ environment  tick、层参数、资源池、随机状态
  └─ history      谱系/阵营统计与降采样时间线（对应 SimulationStatistics + StatisticsService）
WorldDesc (persistent, 对应 *Desc) — 所有外部接口（存档/编辑器/AI/Mod）只用它
  ├─ EntityDesc{id,type,pos,props,tags}
  ├─ Genome/FactionDesc、RulesDesc（对应 SimulationParameters + GenomeDesc）
  └─ HistoryDesc（对应 StatisticsHistoryData）
Converter: WorldDesc ↔ Transfer（对应 DescConverterService / TOs）
Systems: 固定步长 + 分频（dirty/tick%N）的 pipeline（对应 launchTimestepKernels）
```

### I.2 更新循环模板（CPU 版，按 ALIEN 顺序抽取）

```
onTick(t):
  phase = t % LCM(分频周期)            # ALIEN: %3 角力/内摩擦/刚性, %6 细胞功能, %10 统计, %100 头更新
  rebuildSpatialIndexes()             # 对应 ObjectGrid/SolidGrid/EnergyParticleGrid
  applyForcesAndIntegrate()           # 物理/移动（ALIEN: SPH + Verlet）
  energyFlow()                        # 资源流动/转化（对应 performEnergyFlow + Digestor）
  updateStates()                      # 出生/成长/死亡状态机（对应 CellState + decay）
  if phase.senseDecision():           # 每 N tick 统一“思考”，避免每 tick 全量 AI
      gatherSensors(); runControllers(); queueActions()
  applyActions()                      # 攻击/建造/注入/通信（对应 cellType 段）
  commitStructuralOps()               # 统一提交连接增删/删除/生成（对应 substeps 1..5）
  compactSparseSlots()                # 指针/索引压缩（对应 GC pointer-array 压缩）
  if phase.stats(): sampleHistory()   # 每 10 tick 上 GPU/CPU 聚合，时间线自适应降采样
  t += 1
```

### I.3 数据与性能预算（按 ALIEN 教训设定的安全检查表）

| 检查项 | ALIEN 的做法/数值 | 自研建议 |
| --- | --- | --- |
| 实体热数据大小 | `Object` 约 500B，邻域扫描只读 40B `LightObject`（`Entities.cuh:831-874`） | 把“邻域查询需要的字段”拆成紧凑数组（SoA），大对象只在命中后读；每类实体设 `static_assert` 尺寸门禁 |
| 邻域查询 | 每 tick 重建网格；格内单链最多 10（`ObjectGrid.cuh:63`） | 网格单元 ≤ 32×32 格；每格实体数设硬上限并记录溢出计数，超限时退化到二级桶 |
| 删除/搬运 | 标记空槽 → 每 tick 压缩指针数组 → 50% 水位整堆压缩（`GarbageCollectorKernelsService.cu:16-44`） | 用“句柄表 + 代数（generation）”或索引压缩；外部只存 `{id,generation}` |
| 随机性 | 一次性随机表 + 原子游标，运行不可复现（`CudaNumberGenerator.cuh:130`） | 若要存档回放：`rng = hash(seed, tick, entityId, purpose)` 的无状态随机，或每系统独立 PCG 流 |
| 参数分层 | 20 层 × 每次求值循环（`ParameterCalculator.cuh:43`） | 在网格上预计算“参数场瓦片”（每 N 格一份），实体查表而非逐实体循环层 |
| 每个 tick 同步 | ALIEN 每步 D2H 1 字节（GC 判定）+ 同步（`SimulationKernelsService.cu:228`） | 把条件决策做在设备/模拟侧，CPU 每 N 步（而非每步）取回控制量 |
| 存档 | zstd(13) + 版本闸门（`SerializerService.cpp:1928`、`VersionParserService.cpp:67`） | 同 major 字段号序列化 + 显式迁移函数；存档中记录 `tick`、规则版本、世界种子、RNG 状态 |
| AI 工具面 | 76 个工具，经主线程队列执行（`McpToolExecutor.cpp:79-102`） | 把 `查询/创建/改规则/步进/存档/截图` 做成幂等工具；所有写操作走同一条命令队列，便于回放与撤销 |

### I.4 可验证的验收断言（自研实现后照做）

1. 删除 N 个实体后，所有外部引用（选中、编辑器窗口、AI 工具句柄）仍能通过 `id` 正确找到或报告“已删除”，不会误命中复用的槽。
2. 连续 10^5 tick 后，历史时间线样本数 ≤ 1000（对 ALIEN 即 `MaxSamples`，`StatisticsService.cu:13,155-170`）。
3. 打开/关闭“参数分层”前后，同一随机种子的结果一致（若采用无状态随机）；关闭时开销曲线为常量或对数级。
4. 存档→读档→再跑 1000 tick，与不存档连跑 1000 tick 在确定性 RNG 下逐实体一致（ALIEN 因随机表不可复现，此项需先改 RNG 才成立）。
5. 新增一种细胞/物种/建筑类型时，按 Q3 清单改动的文件数与测试通过数为清单的实际值（ALIEN 约为 8 处 + `CellTypeMutationCoverageGuard` 类守护测试）。

### I.5 “不要照抄”的三条底线

- **不要把“每步全量快照”当作通用回溯**（ALIEN 只用于暂停单步，见 `TemporalControlService.h:17,30-37`）。
- **不要依赖有界探测/静默丢弃**（`HashMap.cuh:61,79`、`ObjectConnectionProcessor.cuh:74-114`）——在自研系统中这些应可观测（计数器/日志/断言）。
- **不要把“对象 ID”与“内存下标/指针”混用**：ALIEN 用指针在热路径换速度，用 `id` 在外部层换稳定；自研若两者混用，压缩/扩容后必出悬垂引用（对照 `GarbageCollectorKernels.cu:15-57` 的重映射逻辑）。
