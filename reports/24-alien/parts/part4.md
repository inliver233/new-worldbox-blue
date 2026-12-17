## 15. 架构自测：十个必须能回答的问题

> 以下十题以“新人要在 ALIEN 上加功能/抄架构”为场景，逐题给出带锚点的答案；行号以 `repos/24-alien` commit `e3b95be9` 为准。

### Q1. 入口到第一帧模拟的完整调用链？

1. `main()`（`source/Apps/Alien/Main.cpp:40`）读 `-d`/`--no-interop`，设置 `GlobalSettings`；启动 `FileLogger`/`CrashLogger`，写日志 “starting ALIEN v…”（`:53`）。
2. 注入五个 Facade 实现：`_SimulationFacadeImpl`、`_PersisterFacadeImpl`、`_McpToolsFacadeImpl`、`_RenderingFacadeImpl`、`_GuiFacadeImpl`（`:58-62`）；`_GuiFacade::setup()` → `runMainLoop()`（`:64-65`）。
3. `_GuiFacadeImpl` 的 setup 建立 `WindowController`（GLFW 窗口）、`VulkanContext`、`SimulationRenderer::setup`（创建 `_VulkanGeometryBuffers`、光栅图、可用则光追图，`Rendering/Impl/SimulationRenderer.cpp:54-60`），并启动 `_PersisterFacadeImpl`（`PersisterWorker::runThreadLoop` 线程）。
4. `MainLoopController::process()`（`Gui/Impl/MainLoopController.cpp:100-165`）按 `ProgramState` 推进：FirstTick → LoadingScreen（等待自动存档/启动场景/下载）→ FadeOut/FadeIn → OperatingMode。`setupSimulation(SimulationDesc)` 最终调用 `_SimulationFacadeImpl::newSimulation(timestep, worldSize, parameters)`（`Engine/Impl/SimulationFacadeImpl.cpp:24-44`）：记录 `_origSettings`、`NumberGenerator::setIds(Ids())`、`_worker.newSimulation(...)`（创建 `_SimulationCudaFacade`，其中 `initCuda()` 选卡、`setSimulationParameters`、`SimulationData::init`、默认容量 `resizeObjectsAndTempObjects({100000,100000,10000000,1000})`，`SimulationCudaFacade.cu:68-112`）、`new std::thread(&EngineWorker::runThreadLoop, &_worker)`（`SimulationFacadeImpl.cpp:36`）。
5. 新世界数据经 `EngineWorker::setSimulationData`（`EngineWorker.cpp:150-161`）→ `DescConverterService::convertDescriptionToTO` → `_SimulationCudaFacade::setSimulationData`（`SimulationCudaFacade.cu:271-285`）注入 GPU（`cudaClearData` + `addData` + 统计更新）。
6. 用户按 Space 或 `runSimulation()` 置 `_isSimulationRunning=true`；GPU 线程 `runThreadLoop` 在 `_accessState==0` 时调用 `calcTimesteps(1,false)`（`EngineWorker.cpp:409-412`）→ `calcTimestepsInternal`（`SimulationCudaFacade.cu:928-969`）→ `SimulationKernelsService::calcTimestep`（`SimulationKernelsService.cu:198-233`）→ 未缓存则 `captureTimestepGraph` 捕获并 `cudaGraphLaunch`，`cudaStreamSynchronize`，`cleanupAfterTimestep`。
7. 主线程每帧 `_GuiFacadeImpl::process` → 渲染 `SimulationRenderer::draw(view)`（`SimulationRenderer.cpp:71-80`）→ `updateGeometry(view)` → `_SimulationFacade::tryCopyBuffersFromCudaToRenderer`（`EngineWorker.cpp:60-68`）→ 几何提取写入缓冲 → `RenderGraph::execute` 出图，ImGui 叠加界面。

关键点：**“第一帧模拟”发生在 GPU 工作线程中，而首帧画面由主线程的渲染循环驱动；两者只通过 `EngineWorkerGuard` 的 `_accessState` 握手。**

### Q2. 一次 tick/step 的状态变化顺序与系统依赖？

完整顺序见 §2.2 表。用“依赖句”概括：`prepare`（重置网格/队列/外能计数）→ `physics_init`（清链环、活跃源）→ `fillGrids`（建对象链/固体位图/密度网格，辐射抽样）→ `calcFluidForces`（读邻域与上一帧密度→写 `tempValue1/2` 与密度网格，调度融合）→ `calcFluidBoundaryForces`（流体-固体对称力）→（有层）力场 → `applyForces`（超力撕裂、加速度/速度上限）→（靠近固体的能量粒子单独扫掠）→ `calcConnectionForces(false)` → `verletPositionUpdate`（位置、粒子分裂、spawning point 移动）→ `calcConnectionForces(true)`（再次算连接力并撕裂超距）→ `verletVelocityUpdate` → `energyFlow`（可用/原料能传导，辐射源取外能）→ `cellState_substep1/2`（老化、状态迁移、头更新）→ 若 `tick % 6 == 0`：`signal_calcSignal`→`signal_setSignal`→细胞类型功能段（`collectCellTypeOperations` 依赖前一步状态；sensor 必须在 attacker 前，`SimulationKernelsService.cu:139` 注释）→（每 3 tick）内摩擦 → `applyFriction + decay` →（每 3 tick 且有刚度层）刚性簇 → `structuralOperations_substep1..5`（连接增删、删除对象、能量粒子→自由细胞）→ `incTimestep`。依赖的“跨 tick 状态”只有：`density`（显式）、`frontAngle/headUpdateId`、`neuralActivity`、事件计数 `eventCounter`、`spawningPoint.timestepsSinceSpawn`、`externalEnergy`、`*NumberGenerator` 游标——所以参数改变时必须 `cudaResetDensity`（`SimulationKernelsService.cu:436-437`）。

### Q3. 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

以“新增一种细胞类型 `Exploder`”为例，ALIEN 的改动面（全部可由现有代码结构推出）：

| 步骤 | 文件 | 改动 |
| --- | --- | --- |
| 1. 枚举与常量 | `source/Data/CellTypeConstants.h` | 在 `CellType_` 的 `CellType_Void` 前加枚举；`CellTypeStrings` 加名；若要参数，在 `namespace Const` 与 `namespace Channels` 加通道/范围常量 |
| 2. 运行时/基因组数据 | `source/Engine/Impl/Kernels/Entities.cuh`（`CellTypeData` union 新成员、`CellTypeData` 必须仍 ≤32 字节，`static_assert` 在 `:422`）；`Kernels/Genome.cuh`（`CellTypeDataGenome` 新成员） | 字段与默认值 |
| 3. 处理器 | 新建 `source/Engine/Impl/Kernels/ExploderProcessor.cuh`，仿照 `DetonatorProcessor.cuh`/`VoidProcessor.cuh`：`static void process(SimulationData&, SimulationStatistics&)` 从 `data.cellTypeOperations[CellType_Exploder]` 取细胞逐个处理（`CellProcessor.cuh:39-59` 的收集机制对任何非 Base 类型自动生效——**无需改收集器**） |
| 4. 内核壳 | `Kernels/SimulationKernels.cu` 加 `__global__ void cudaNextTimestep_cellType_exploder(...)`；`Kernels/SimulationKernels.cuh` 声明 | 一行转发 |
| 5. 调度 | `Engine/Impl/SimulationKernelsService.cu` 的 `launchTimestepKernels` 细胞功能段加一次 `launchKernel`（顺序即依赖，放在需要的前后）；`launchPreviewKernels` 视需要加 | 注意 launch settings 的 blockDim |
| 6. 描述层与转换 | `source/Data/Descs.h` + `Descs.cpp`（`ExploderDesc` 与 `CellDesc` variant 成员）、`source/Engine/Impl/DescConverterService.cpp`（Desc↔TO）、`Kernels/TOs.cuh`（`ExploderTO`，加进 `CellTO` union），`Kernels/EntityFactory.cuh`（`createCellFromNode`/`changeObjectFromTO` 填字段） | 否则存档/编辑/MCP 看不到它 |
| 7. 编辑/校验/UI/MCP | `Data/DescValidationService`、`GenomeDescEditService`、`SimulationParametersSpecification.h`（若加参数）、`Gui/Impl/NodeEditorWidget.cpp`/`MutationRatesDialog` 的相关分支、`McpGenomeEditTools` 等 | 数据驱动能省一部分，但枚举 switch 仍散落多处 |
| 8. 变异 | `Kernels/MutationProcessor.cuh`（`chooseRandomCellTypeExceptVoid`、`resetCellTypeToDefault`、`forEachCellTypeProperty`、`setRandomCellTypeProperties`） | 否则新类型不可进化出来 |

**结论**：ALIEN 的“注册”是编译期枚举 + 多处 switch/union，没有注册表；新类型必须改 ~8 处。**发布前还应加测试**：`Engine/Impl/Tests/CellTypeMutationCoverageGuard.cpp` 就是防止新增类型漏掉变异路径的守护测试（文件名即证据）。

### Q4. 典型智能体从感知到行动/完成任务的完整决策链？

以“一个带 Sensor + Muscle + Attacker + Digestor 的小生物追捕猎物并进食”为例（全部为细胞级、离散时间）：

1. **感知**（每 6 tick，`SensorProcessor.cuh:112-220`）：触发条件：自动（`(timestep + creature->id) % autoTriggerInterval < 6`，`NeuronProcessor.cuh:101-111`）或 `|signals[0]| ≥ 0.1`；`processDetection` →（可选重定位扫描 `relocateLastMatch`）`initialScan`：block 内 64 条射线按模式采样，打包 `(distance<<48 | density<<32 | angle<<16 | misc)` 取最小距离（`pack` `:831-837`）；`publishMatch` 把相对 `frontAngle` 的角度/密度/距离写入通道 0..3（`writeSignal` `:847-853`），并记录 `lastMatchPos/lastMatchCreatureIdPart`；若 `tagForAttackers` 且 DetectCreature，`registerDetections` 把“本生物 id 低 16 位 + 颜色过滤”登记到最近的 1+3 只匹配生物的 `Creature::detectedBy`（`:435-481`）。
2. **决策**（`NeuronProcessor.cuh:143-221`）：下一轮细胞功能步的 `calcSignal` 把“邻接细胞 8 通道信号 × connectionWeights 之和 + 本细胞 4 记忆 + 4 遥测（能量、被攻击、年龄、速度）”→12×16 点积+bias→激活（Tanh/BinaryStep/Identity/Abs/Gaussian/Mod）→钳到 [-2,2]，写入 `futureNeuralActivity`；`setSignal` 拷回（`:67-92`）。**肌肉细胞**读通道 0 激活与通道 1 角度信号，**攻击者**读通道 0 是否超阈值（手动触发，`isManuallyTriggered`）。
3. **运动**（`MuscleProcessor.cuh:137-250`）：例如 `AutoBending` 按激活值在 `[minAngle,maxAngle]` 内旋转相邻连接的角度（`maxAngleDeviation`、最小 30°），并对身体施加垂直方向的冲量（`muscleBendingAcceleration`）；激活消耗的能量以辐射形式抛出（`radiate`）。
4. **攻击**（`AttackerProcessor.cuh:39-204`）：若 `isManuallyTriggered` 且 `rawEnergy < attackerMaxRawEnergyThreshold(2.0)` 且 `usableEnergy - attackerEnergyCost ≥ minCellEnergy`：遍历 `attackerRadius` 内对象，排除固体/流体/静态/被自身连接遮挡者（`existsOwnIntersectingObjectInBetween`）；对目标细胞要求 `otherCell->creature->isDetectedBy(creatureIdPart, color)`——**没有传感器登记就看不见、打不到**；伤害 = `calcAttackableEnergy(otherCell) × min(1, attackerStrength × 6) ÷ defendStrength(接相连 Defender 数指数增强) × 食物链颜色矩阵[自身色][目标色] × (同谱系? 1-relatedLineageProtection) × (目标更大? 1-sizeProtection)`；`absorbAttackableEnergy` 依次从 Depot 存储、构造器保留能、可用能中 `atomicAdd` 扣除（`:218-231`）；吸收总量进自身 `rawEnergy`，写 `signals[AttackerSuccess] = min(1, sum/10)`（`:202`），并辐射 `attackerEnergyCost`。
5. **消化**（`DigestorProcessor.cuh:29-37`）：`rawEnergy` 的至多 `(1 - rawEnergyConductivity) × maxRawEnergyConversion(0.1) × 6` 每轮转为 `usableEnergy`；原料能传导优先给相连 Digestor（`CellProcessor.cuh:358-401`）。
6. **能量分配与死亡**：`performEnergyFlow` 每步在 `timestep % numConnections` 选一个邻居按“低于正常能量则平差、高于正常且对方需要则给足到 normal、单次上限 2.0”规则流动（`CellProcessor.cuh:317-355`）；`usableEnergy < minCellEnergy` 或超过 `maxCellAge` 进入 Dying，按 `cellDeathProbability` 死亡并把剩余能量抛成粒子（`:451-478`、`ObjectConnectionProcessor.cuh:196-212`）。
7. **繁殖完成“任务”**：若它是 `Constructor`（`constructorAvailable`），达到 `autoTriggerInterval`/信号触发且能量足够后按 §7.4 链克隆、变异并构建子代；子代在 100 tick 的 `CELL_UPDATE_INTERVAL` 内由头部激活确认，否则被回收。

没有全局规划器/黑板；所谓“任务”是**局部反射式**的：传感器→网络→肌肉/攻击器/构造器，所有“计划”都由基因组结构与连接权重隐式编码。

### Q5. 实体如何存储、索引、查找、销毁？

- **存储**：`Object`（≈500B，32 字节对齐，`Entities.cuh:663-791`）以 AoS 存于 `entities.heap`（32 字节对齐的 bump 字节池，`Array.cuh:172-205`）；对象在 `Array<Object*> objects` 中占一个槽（`Entities.cuh:876-888`）。`Energy`（约 40B，含自旋锁 `locked`，`:15-44`）与 `SpawningPoint`（`Array<SpawningPoint*>` + 堆上 `genomes` 数组）同理。`Creature`/`Genome`/`Gene`/`Node`/`NeuralNet`/`SignalEntry` 只在堆中，由 `Cell::creature/genome` 等指针引用。
- **索引**：每 tick 开头重建三张空间索引：`ObjectGrid`（整数格 → `_records` 单链，经 `_mapHead[w*h]` 与 `LightObject.nextObjectIndex`，最多 10 跳，`ObjectGrid.cuh:38-73,206-223`）；`EnergyParticleGrid`（整数格 → 单个 `Energy*`，`EnergyParticleGrid.cuh:33-63`）；`SolidGrid`（`OccupancyGrid` 位图 + 32×32 粗块位图 + `_maxReach`，`SolidGrid.cuh:26-95`、`OccupancyGrid.cuh:50-95`）。密度信息另在 `DensityGrid`（8×8 槽，浮点能量密度 + 按色 8 位计数，`DensityGrid.cuh:71-91`）。ID 查找：`getInspectedSimulationData` 走 `InspectedEntityIds` 固定 20 个 id 的 `DataAccessKernels`（`InspectedEntityIds.h:7`、`DataAccessKernels.cu:715,760`），没有全局 id→指针哈希表；运行时定位靠指针/索引。
- **查找**：邻域查询 `executeForEach`/`executeForEach_block`/`executeForEachInCell` 扫 `(2r+1)²` 个整数格（`ObjectGrid.cuh:100-157`）；固体有更省的块级短路查询（`executeForEachSolidRecord`，`:114-145`；`hasSolidNearBlockOf`）；单点查询 `getFirst(pos)` 用于能量粒子吸收（`energyParticleGrid` 合并与 `objectGrid.getFirst`，`EnergyProcessor.cuh:260-268`）。
- **销毁**：调度 `DelObject`（减少 `creature->numCells`、记操作，`ObjectConnectionProcessor.cuh:116-128`）→ tick 末 `processDeleteObjectOperations` 原子置 `objects[i]=nullptr` 并把 `getEnergy()` 转成能量粒子（`:196-212`）→ 紧接着 `cleanupAfterTimestep` 的 `cudaCleanupPointerArray<Object*>` 压缩指针数组（`GarbageCollectorKernels.cuh:29-64`）→ 堆使用率 >50% 时整堆压缩并重映射所有指针、重新计算 `creatureIndex/genomeIndex`（`GarbageCollectorKernels.cu:186-322`）。**注意**：指针数组的 `NumOrigEntries` 仍保存压缩前边界，`prepare` 里 `saveNumEntries()` 给本 tick 用；`cleanupAfterTimestep` 后 `entities.objects.getNumEntries()` 才变短。

### Q6. 寻路/空间查询怎么做、复杂度与缓存？

- **没有寻路**：ALIEN 的世界是连续 2D 环面 + 粒子物理，没有导航网格/A*/流场；生物“朝哪走”由神经网络输出角度信号经肌肉弯曲/爬行产生（`MuscleProcessor.cuh`），感知靠射线与邻域（`SensorProcessor.cuh:167-338`）。
- **空间查询复杂度**：
  - 邻域扫描 `calcFluidForces`：每个对象由一个 warp 处理，扫 `(2·ceil(2h)+1)²` 个整数格（默认 `smoothingLength = 0.8`，流体 ×2→h=1.6，扫描半径 4 → 9×9=81 格，`ObjectProcessor.cuh:186-194`），每格内链 ≤10 条 `LightObject`；实际最坏 ~810 次邻居判断/对象/步，但被 `isCellInRange` 圆裁剪与“同类型才交互”过滤；平均取决于局部密度。**缓存**：邻居只读 40B `LightObject`（`static_assert(sizeof(LightObject)==40)`，`Entities.cuh:874`），对象自身字段先读入寄存器（`ObjectProcessor.cuh:155-163` 注释“writes inside the scan would force a reload”）。
  - 传感器：每次触发最多 64 条射线（`NumScanRays=64`）×（长度/8）步（`ScanStep=8.0f`），遮挡用 `SolidGrid` 块级短路 + 二分细分（6 次找固体距离、2 次遮挡），`findSolidAlongRay` 无固体的块一步跳过（`SensorProcessor.cuh:783-822`）；最坏路径长度 `sensorRadius`（默认 255，`SimulationParameters.h:196`）→ 每射线 ~32 次采样 × 每采样 O(1) 密度/链表查询。重置后 `relocateLastMatch` 只在 64×64 局部网格按列扫描（`RelocationSearchRadius=32`）。
  - 攻击/通信：`executeForEach(pos, radius)` 扫方形格（半径 `attackerRadius=2`、`communicator.range≤20`）。
  - 渲染裁剪：CPU 不遍历对象，GPU 上 `cudaExtractObjectData` 线性扫全部对象并按可见矩形+`cullingMargin` 过滤（`GeometryKernelsService.cu:21-28,137-219`）——**O(N) 而非空间索引**，靠并行摊平。
- **缓存**：`Object` 32 字节对齐 + 字段重排（`Entities.cuh:663-666`）；`NeuralNet` 独立堆块避免污染对象热数据（`DataAccessKernels.cu:1272` 的容量估算与 `GarbageCollectorKernels.cu:91` 的重映射）；`DensityGrid` 以 64 格槽聚合把“点查询”降为一次全局读。

### Q7. 世界如何生成、随机性/种子如何管理？

- **世界生成**：无程序化生成器。空世界 + 用户笔刷/几何图元/图片转粒子（`CreatorService.h:40-52`、`CreatorService.cpp:347` `createPatternFromImage`），或加载预置 `.sim`。环境“生境”由层（`layerForceField*`、`layer*` 参数）、辐射源（`sourcePosition` 等）与 `spawningPoint`（基因组投放点）手工/脚本/预置配置产生（`SimulationParameters.h:62-84`、`Entities.cuh:801-829`）。初始随机场景来自内置 `Evolution/Presets` 与社区 `.sim`（`resources/docs/evolution.md:15-24`）。
- **随机性**：不是带种子的 PRNG 状态机，而是**固定随机表 + 全局原子游标**：`CudaNumberGenerator::init(size)` 要求 `size` 是 2 的幂，`std::has_single_bit` 断言（`CudaNumberGenerator.cuh:27`），主机用 `rand()` 填充 `vector<int>` 并 `cudaMemcpy`（`:35-36,114-128`）；设备端 `getRandomNumber()` 为 `_array[atomicAdd(&_currentRandomNumberIndex,1u) & _indexMask]`（`:130`）。主表 `1<<25`（~134MB）/副表 `1<<20`（~4MB）（`SimulationData.cu:28-29`）。`randomForAllThreads()` 用 warp 内 0 号线程一次原子加、`shfl` 广播（`:82-91`）；低概率事件用 `primary < p*1000 && secondary < 0.001` 双采样（`MutationProcessor.cuh:2609-2616`）。
- **种子/可复现**：主机没有“seed”参数可设（`rand()` 未 `srand` 时等价 C 默认种子，但**设备取数顺序由 GPU 并行调度决定**，且 `_currentRandomNumberIndex` 在每次 `newSimulation` 时 `cudaMemset` 归零，`CudaNumberGenerator.cuh:34`）；结果是**同一起始世界多次运行结果不同**，文档承认（`resources/docs/evolution.md:50`）。**可复现替代方案**[归纳]：若要“同种子可复现”，需把随机游标改为按 `(timestep, entityId, purpose)` 哈希的 stateless 随机，或每对象/每内核独立计数器。ALIEN 的 ID 生成也是原子计数器（`createEntityId`，`:104`），所以加载外部数据后必须 `adaptMaxIds` 抬升（`EngineWorker.cpp:140-141`、`CudaNumberGenerator.cuh:107-111`）。

### Q8. 存档/读档/版本迁移覆盖哪些状态、如何一致？

- **覆盖状态**（`SimulationDesc`，由 `PersisterWorker::processRequest(SaveSimulationRequest)` 组装，`PersisterWorker.cpp:216-228`；`SerializerService.cpp` 的 `loadSave`）：`_statistics`（`StatisticsHistoryData`：`colors` 时间线 + 每谱系 `lineages` 时间线，`StatisticsHistory.h:70-77`）、`_realTime`、`_zoom`、`_center`、`_worldSize`、`_simulationParameters`（含 layers/sources 与全部基值）、`_timestep`、`_mainData`（`ContentDesc`：`objects/energies/creatures/genomes/spawningPoints`，`SerializerService.cpp:1913-1921`）。**不保存**：GPU 侧 `density`、`neuralActivity`（会在读档后从状态重建/初始化）、`detectedBy`（每 6 tick `resetSensorDetections` 清空重填，`SensorProcessor.cuh:121-132`）、随机游标位置、GPU 堆布局（由内存布局重建）、`StructuralOperation`/`cellTypeOperations` 临时队列、统计累积器的内部活跃槽（由 `_statistics` 重建，见 `setStatisticsHistory` `StatisticsService.cu:98-119`）。
- **一致性机制**：
  1. 读档统一走 `_PersisterWorker::processRequest(ReadSimulationRequest)`（`PersisterWorker.cpp:263-294`）：反序列化 → `validateAndCorrect` 校正参数（`SerializerService.cpp:1961`）→ 若 `initSimulation`：`closeSimulation()` → `newSimulation(timestep, worldSize, params)` → `setSimulationData(mainData)`（内部清空 GPU 数据并 `addData`，`SimulationCudaFacade.cu:271-285`）→ `setStatisticsHistory` → `setRealTime`。**在保存/加载期间模拟被关闭重建**（`PersisterWorker` 持有请求队列，UI 先暂停/关闭当前世界；保存时则通过 Facade 的只读接口在 GPU 线程上取一致快照，`EngineWorkerGuard` 保证不撕裂）。
  2. ID 与连接：`ObjectDesc` 有稳定 `id`，连接按对象 id 保存（`ConnectionDesc{objectId, distance, angleFromPrevious}`，`Descs.h:18-24`）；TO 里连接转成数组索引，`EntityFactory::createObjectFromTO` 解析成指针；`NumberGenerator::adaptMaxIds` 防止新旧 ID 冲突（`EngineWorker.cpp:140-141`）。
  3. 内存：`estimateCapacityNeededForGpu` + `resizeArraysIfNecessary` 先扩到足以容纳所有对象/生物/基因组/节点/记忆条目（`DataAccessKernels.cu:1338-1388`、`SimulationCudaFacade.cu:276-277`）。
  4. 统计历史：`StatisticsHistory` 时间线在 `setStatisticsHistory` 时重建 `longtermTimestepDelta`（按已有样本跨度/数量计算，`StatisticsService.cu:108-117`），然后恢复时间。
- **版本迁移**：无迁移代码；`deserializeDescription` 以 `Const::ProgramVersion` 为首字段，`isVersionValid` + `isVersionOutdated`（major 低于 5 拒绝，4.0-alpha.0/1 拒绝，`VersionParserService.cpp:67-81`）直接抛 “Version not supported.”。**同 major 内**依赖 `SerializationScope` 逐字段读写（字段缺失时可跳过或取默认值，`SerializerService.cpp:1860-1925`）来兼容新增字段。`.settings.json` 用 `SettingsParserService` 键名表解码（`SerializerService.cpp:2274-2286`）。
- **网络下载缓存**：`DownloadCache` 按资源 id 缓存反序列化后的 `SimulationDesc`（`PersisterWorker.cpp:359-386`）。

### Q9. 最大性能瓶颈在哪、作者用什么手段解决（证据）？

按源码可证实程度排序：

1. **GPU 侧内存带宽与邻域扫描**（`Object` ≈500B；`calcFluidForces` 每对象每步扫 `(2r+1)²` 格 × ≤10 链）。作者手段：`LightObject` 40B 邻域镜像（`Entities.cuh:832-874`）；对象字段先读寄存器（`ObjectProcessor.cuh:155-163`）；`isCellInRange` 圆裁剪（`:119-124`）；`calcScanPos` 避免整数除法（`:126-140`）；warp 协同归约代替逐邻域原子（`:282-287`）；有效对象按类型过滤“流体只与流体、非流体只与非流体”（`:207`）；连接上限 6 与 32 字节对齐（`Entities.cuh:663-664`）。
2. **每步内核启动与调度开销**（~50 个内核/步）。作者手段：CUDA Graph 按 6 相位缓存（`SimulationKernelsService.cu:176-229`）；`timestep % 3/6` 分频角力、内摩擦、刚性簇、细胞功能（`:90-92,76`）；每 3 步才做角力与刚性（`:90-92`）；细胞功能只在 6 步一次（`EngineConstants.h:21`）；预览模式用简化图（`:250-355`）。
3. **同步/读回**：每步 `cudaStreamSynchronize`（`:228`）+ GC 的 1 字节 D2H 判定（`GarbageCollectorKernelsService.cu:27-29`）+ 每 10 步统计读回与容量检查（`SimulationCudaFacade.cu:948-964`）。作者手段：统计/容量检查降到 10 步一次；统计时间线自适应降采样到 1000 点（`StatisticsService.cu:155-170`）；CLI 用 100ms 目标的自适应分块（`SimulationRunner.cpp:23-35,79`）；TPS 限速期间继续响应 UI（`EngineWorker.cpp:637-685`）。**未解决**：GC 判定仍是每步 D2H。
4. **参数分层求值**：每个位置相关参数循环 `numLayers`（`ParameterCalculator.cuh:43-50`），`calcFluidForces`/`applyFriction`/`decay` 等热路径每对象一次。作者手段：默认 `numLayers=0` 时零开销；`ParameterCalculator::blendLayerValue` 支持按需叠加（`:88-95`）。**风险**：打开 20 层后的常数开销未在仓库中量化。
5. **构造与变异的尖峰**：构造内核 `LaunchConfig{numBlocks,1}`（每 block 一线程，`SimulationKernelsService.cu:134`）与变异内核 16 线程/block（`:131`），只在每 6 步一次；预览模式限制构造（`ConstructorProcessor.cuh:303-306`）。**代价**：构造器多时并行度差。
6. **渲染侧**：可见区几何提取是 O(N) 扫全对象（`GeometryKernelsService.cu:137-219`），但每帧一次且与模拟错时；零拷贝互操作避免主机中转（`CudaGeometryBuffers.cu:45-73`）；光追可关、可降级（`VulkanContext.cpp:847`、`SimulationRenderer.cpp:189-200`）；`borderlessRendering` 用模运算 shader 而不是复制世界。
7. **可观测数字**：文档 500 TPS 量级、对象 39K–259K（`resources/docs/watch-a-world.md:116`、`resources/docs/evolution.md:15-19`）；`KernelProfiler` debug 输出逐核耗时（`KernelLauncher.cuh:30-46`）但不随仓库提供基准数据。**没有证据支持“百万粒子实时”**。

### Q10. 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

1. **参数级“上帝权力”**（最强、最小侵入）：`SimulationParameters` 中已有大量可按层/按颜色/按源配置的量——`layer*ForceField*`（重力/风/旋涡/Perlin 湍流）、`friction`、`maxVelocity`、`maxBindingDistance`、`radiation*`、`externalEnergy*`、`colorTransitionRules`、`attacker*`、`cellDeathProbability`、`maxCellAge`、`spawningPoint*`。只需通过 UI/MCP 改参数（`setSimulationParameters` + `checkAndProcessSimulationParameterChanges`，`SimulationCudaFacade.cu:1074-1088`），且**层与源的位置/速度每步由 CPU 推进**（`SimulationParametersUpdateService.cu:51-78`）→ 可直接做“移动的陨石带/魔法区/瘟疫区”。代价：参数变更清空 CUDA Graph 缓存并 `cudaResetDensity`（`SimulationKernelsService.cu:421-438`），频繁改参会有一次重捕获。
2. **世界编辑操作（不改内核）**：Facade 已提供 `addAndSelectSimulationData`（批量加对象/连接/基因组）、`applyForce_async`（推/吸力）、`removeSelectedObjects`、`relaxSelectedObjects`、`uniformVelocitiesForSelectedObjects`、`glueSelectedObjects`、`cutConnections`、`makeSticky`、`setStatic`、`colorSelectedObjects`、`injectGenomeToSelectedCreatures`、`changeCell/changeParticle/changeSpawningPoint`（`SimulationFacade.h:24-100`）。这些分别落到 `EditKernels.cu`（38 个内核）与 `DataAccessKernels.cu`；MCP 的 `McpCreatorTools/McpEditTools/McpSelectionTools` 已把大部分暴露为工具（76 个工具中的 30+）。
3. **新增“事件/灾变类”玩法**：照 `DetonatorProcessor.cuh`（倒计时→冲击波事件→能量释放）与 `VoidProcessor.cuh`（立即死亡）写新 Processor 并在 `SimulationKernels.cu`/`SimulationKernelsService.cu` 各加一行（改动面见 Q3 的 1–5 步；若不需要存档/编辑可先不碰 Desc/TO，作为内部细胞类型）。
4. **新增可投放的“生物/建筑模板”**：走 `GenomeDesc` 工具（`GenomeDescEditService`、`McpGenomeTools/McpGenomeEditTools`、基因组编辑器）生成 `.genome` 或用 `CreatorService` 生成 `ContentDesc`，再经 `addAndSelectSimulationData` 投放；或用 `SpawningPoint`（`CreateSpawningPointDialog`/`McpCreatorTools`）做持续投放。
5. **外部 AI 导演**：`McpTools` 的 `get/set_simulation_parameters`、`create_simulation`、`save/load`、`temporal`（暂停/单步/改速）、`view`（截图）、`inspection` 等 76 个工具 + `McpDocumentationTools::read_documentation` 已构成“上帝代理”的完整闭环（`McpToolsFacadeImpl.cpp:143-178`、`resources/docs/ai-agents.md`）；新增能力最省事是加一个 `McpTool{}` 条目并复用 Facade。
6. **不建议的侵入点**：直接改 `launchTimestepKernels` 插“每 tick 全局规则”会破坏 `CudaGraphConfig` 缓存键语义（需要把新开关加入 `CudaGraphConfig` 并在 `prepareForSimulationParametersChanges` 时失效缓存）；直接改 `Object` 大小会触碰 `static_assert` 与内存带宽预算（`Entities.cuh:422,664,874`）。这是本项目“最小侵入=参数层 + 编辑/TO 层 + 新细胞类型”的边界。

---

### 15.11 十题之外：三条“一句话真相”

- **ALIEN 的“世界规则”是可编程的参数场，不是脚本**：新增玩法优先想“能否表达为按层/按颜色的参数 + 一个已有或新增的细胞类型”。
- **ALIEN 的“智能”是连接图上的一层 12×16 感知-动作反射**，不是规划系统；它的复杂度来自演化而非架构。
- **ALIEN 的“可靠性边界”在外部层（Desc/TO/版本/ID/存档）**，内核层则默认“对象不可变 ID、槽位可空、指针由 GC 重映射”。

