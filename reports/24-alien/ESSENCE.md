# 24-alien 精华提炼卡（ESSENCE）

> 每条格式：机制（带真实锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。锚点相对 `repos/24-alien`，commit `e3b95be9`。本文件与 `REPORT.md` / `APPENDIX.md` 互参；编号仅为阅读顺序，不代表重要性排序。

### 精华 1：Desc / TO / GPU 三层数据模型与稳定 ID

- **机制**：外部世界（存档、编辑器、AI 工具、云上传）只操作纯值 `*Desc`（`ContentDesc{objects, energies, creatures, genomes, spawningPoints}`，`source/Data/Descs.h`、`SerializerService.cpp:1913-1921`）；越过边界时经 `DescConverterService`（`source/Engine/Impl/DescConverterService.cpp`，1,791 行）转成扁平 `TOs`（数组 + 堆字节块 + 连接索引，`Kernels/TOs.cuh:545-561`），再由 GPU 侧 `DataAccessKernels.cu`/`EntityFactory.cuh` 写入 `SimulationData`；反向读回用 `cudaGetObjectDataWithoutConnections` 等 + `cudaResolveConnections` 解决索引→ID（`DataAccessKernels.cu:1002-1034`）。删除/压缩/堆搬迁都只改 GPU 侧指针，`Object::id`（u64，由原子计数器发放，`CudaNumberGenerator.cuh:104`）在外部永不变。
- **为什么有效**：三层各自为不同优化目标服务——Desc 为可读可序列化可校验（带默认值的字段号序列化、`hasUniqueIds()` 校验，`EngineWorker.cpp:152-154`）；TO 为跨 PCIe 的扁平缓存友好传输；GPU 为并行与指针图。5.0 借此彻底重写基因组与细胞类型（`RELEASE-NOTES.md` 5.0.0-beta.0），而存档/编辑/MCP 的契约只需跟着改转换层。
- **可迁移模式**：`WorldDesc`（外部）+ `Transfer`（扁平）+ `RuntimeState`（SoA/句柄）+ 双向 Converter；对外只用 ID 寻址，内部用索引/句柄；每次批量注入前先 `estimateCapacityNeeded` + 扩容（`SimulationCudaFacade.cu:261-262,276-277`）。
- **边界与代价**：每层转换有 O(N) 拷贝与分配成本；GPU 只读回容量估算 `cudaEstimateCapacityNeededForTO_step1/2` 要遍历全部对象、生物、基因组、记忆条目（`DataAccessKernels.cu:1240-1336`），保存/检查大世界时明显；ID 唯一性靠调用方保证。
- **自研落点**：WorldBox-like 的“地图/实体/规则/历史”全部以 Desc 为唯一持久与 API 契约；给每个可被外部引用的实体发永不复用的 u64 ID；在引擎边界只开 Converter 一个入口。**这是本项目最值得整条照抄的架构骨架。**

### 精华 2：指针数组 + 碰撞堆 + 标记空槽的 GC 压缩

- **机制**：`Entities{Array<Object*> objects; Array<Energy*> energies; Array<SpawningPoint*> spawningPoints; Heap heap;}`（`Entities.cuh:876-888`）；`Object`（`alignas(32)`、约 500B）、`Energy`、`NeuralNet`、`Creature`、`Genome/Gene/Node`、`SignalEntry` 都在 `Heap`（按 32B 对齐的 bump 分配器，`Array.cuh:172-205`）。删除只把 `objects[i]` 原子置 `nullptr` 并把能量变成粒子（`ObjectConnectionProcessor.cuh:196-212`）；每 tick 由 `cudaCleanupPointerArray`（block 局部计数 + 全局原子段）压缩指针数组（`GarbageCollectorKernels.cuh:29-64`）；堆使用超过 50% 容量才做整堆压缩：旧对象 `tempValue1` 记新偏移 → Step2 重映射 `connections[i].object`、`creature`、`genome`、`neuralNetwork`、`signalEntries`（`GarbageCollectorKernels.cu:15-104,186-322`）。扩容复用同一条 GC 拷贝管线（`SimulationCudaFacade.cu:971-1001`、`SimulationData.cu:142-148`）。
- **为什么有效**：把“删除/回收”与“指针稳定性”拆开——热路径不需要单对象 `free` 和局部指针修补；GC 压缩只在稀疏化到高水位时批量发生，代价摊薄；外部 ID 不受影响。
- **可迁移模式**：CPU 版用 `vector<Entity*>` / 索引表 + 每 N tick compact；对象内部引用用 ID 或句柄表（索引+代数），压缩时 remap；对象大小设 `static_assert` 与预算文档（ALIEN：`static_assert(sizeof(LightObject)==40)`，`Entities.cuh:874`）。
- **边界与代价**：每 tick 的指针数组压缩本身是 O(N) 且有一次 D2H 1 字节判定（`GarbageCollectorKernelsService.cu:27-29`），作者明确因此不能把 GC 放进 CUDA Graph（`SimulationKernelsService.cu:231`）；对象内指针对 GC 的“全部重映射”极敏感，新增指针字段就必须同步改 `cudaCleanupDependentCellData`/Step2（`GarbageCollectorKernels.cu:15-57,84-100`）；`ObjectGrid` 单格链上限 10 会把超密堆叠“隐藏”（`ObjectGrid.cuh:63`）。
- **自研落点**：若自研是网格 + 实体，优先“槽位数组 + 句柄（index, generation）+ 周期压缩”；不要学习 ALIEN 的大量裸设备指针，但可照抄“扩容=拷贝压缩”“旧对象暂存新偏移再二次重映射”的批处理思路。

### 精华 3：固定步长 + 分频系统 + 按配置键缓存整步执行计划（CUDA Graph）

- **机制**：`launchTimestepKernels` 用固定顺序排列约 50 个内核（`SimulationKernelsService.cu:83-174`）；变化慢的部分按 `tick % 3`（角力、内摩擦、刚性簇）与 `tick % 6`（全部细胞功能，`EngineConstants.h:21`）、`tick % 100`（头部更新）分频。整步首次以 `cudaStreamBeginCapture` 捕获为 `cudaGraphExec_t`，缓存键 `CudaGraphConfig{timestepMod3, executeCellFunction, hasLayers, rigidityEnabled, numBlocks}`（`SimulationKernelsService.cuh:14-24`、`SimulationKernelsService.cu:176-229`）；参数变化时销毁缓存并 `cudaResetDensity`（`:421-438`）。调试模式旁路图逐核计时（`KernelLauncher.cuh:29-47`）。
- **为什么有效**：固定步长让物理显式积分（Verlet）与神经网络“读旧写新”的同步模型都合法；分频把昂贵逻辑摊到多个 tick；配置键只含极少数离散量，缓存命中近乎 100%，把每步几十次 CPU 端内核发射开销压成一次 `cudaGraphLaunch`。
- **可迁移模式**：自研即便不用 GPU，也建议把“系统管线”建模为 `PipelineVariant(phase= tick%L, flags...)` 的预构建列表；或至少把系统声明为 `{interval, phaseOffset, enabledWhen}` 由调度器按 tick 过滤。伪代码见 `APPENDIX.md` C.1。
- **边界与代价**：引入任何每 tick 可变的内核数量都会破坏缓存键（例如按对象动态决定的内核），必须把开关加入键或拆出图外；图外仍有同步（`cudaStreamSynchronize`，`:228`）；参数频繁修改会反复重捕获（`prepareForSimulationParametersChanges`），所以高频“拖滑块改物理”在 ALIEN 里会比稳态慢。
- **自研落点**：WorldBox-like 的“气候/人口/经济/战斗”等系统按 N tick 分频（例如 1/5/20/100/500），并把这些频率显式写进设计表；用一个 `SystemSchedule` 表驱动，而非散落 `if (tick % n)`。

### 精华 4：统一 `Object` 标签联合 + 按“细胞类型”分桶的操作队列

- **机制**：所有对象是一个 `Object`（`type` + `union ObjectTypeData{Solid,Fluid,FreeCell,Cell}`，`Entities.cuh:655-696`）；`Cell` 再带 `CellType` 与 32 字节 `CellTypeData` union（`:405-422,588,607`）。每种细胞类型在自己的数据里带处理状态与指针（如 `Sensor::lastMatchPos`、`Muscle::initialAngle`、`Memory::signalEntries`）。每 6 tick 的 `collectCellTypeOperations` 遍历对象，把就绪的非 Base 细胞原子追加到 `cellTypeOperations[type]`（`CellProcessor.cuh:39-59`），随后每个 `*Processor` 只遍历自己桶（如 `MuscleProcessor.cuh:59-66`）。
- **为什么有效**：GPU 上“统一 struct + 标签”比多态对象/多数组好：一次线性扫描、一次内存分配、一个 `entities.objects` 就能完成网格重建与物理；分桶队列让“只有少数细胞需要特殊逻辑”的成本与特殊细胞数量成正比，而不是与全部对象数成正比；也天然允许同一对象同时被物理阶段与功能阶段处理。
- **可迁移模式**：`Entity{typeTag; union Payload;}` + `std::array<vector<Handle>, TypeCount> workQueues`，在“感知/决策”阶段前一次性 collect，再逐类型批处理；队列容量按启发式给但**记录溢出**（ALIEN 这里是静默丢，见精华 19）。
- **边界与代价**：union 大小被最大成员绑定（`CellTypeData` 有 `static_assert(sizeof==32)`，注释“a larger size enlarges every cell by 16 bytes”）；所有类型共享 `Object` 字段（`tempValue1/2` 被复用为累计力、GC 偏移、删除掩码等，极易冲突，见 `ObjectProcessor.cuh:345-348`、`ObjectConnectionProcessor.cuh:148,170`）；新增类型要改 8 处（见 `REPORT.md` Q3）。
- **自研落点**：WorldBox-like 的“格子/建筑/单位/掉落物”若数量级上万且需要同一套空间查询，可考虑统一 `Entity` 记录 + 类型负载；否则 CPU 下更推荐 SoA 按类型分表，但“collect 就绪项→分桶批处理”的调度模式通用。

### 精华 5：12×16 的细胞神经网络——邻接加权、记忆门控、遥测输入

- **机制**：8 个标准通道输入 = `Σ 邻细胞 signals[k] * connectionWeights[connIdx]`；4 个本细胞记忆输入 + 4 个遥测（能量比、被攻击、年龄、速度）；12 个输出 = 8 通道写回（供邻居读）+ 4 记忆（只自用）；输入 0 > 0.1 时才更新记忆输出；结果经 6 种激活函数之一并钳到 [-2,2]；每个细胞一轮，`futureNeuralActivity` 统一拷回（`NeuronProcessor.cuh:143-259`）。权重以 int8 存储、比例 32（`Data/NeuralNetWeight.h`）；`connectionWeights[6]`（-1..1）是可进化的连接强度，替代执行顺序（`CellTypeConstants.h:114-115`、`RELEASE-NOTES.md`）。
- **为什么有效**：把“拓扑决定信号路由、每细胞独立小矩阵”做成高度并行的固定尺寸计算（每细胞 192 次乘加，一个 warp 的 12 个 lane 各算一行）；记忆门控让细胞在未激活时保留状态（低功耗的“状态记忆”）；int8 权重把每个神经网压到约 288B，便于移动与克隆。
- **可迁移模式**：若自研需要“可进化的小脑”，用固定维度 `W[O][I]` + bias + 激活表 + 连接权重向量存于基因组节点；计算按实体批处理（CPU 用 SIMD/批矩阵乘）；输入拼装包含“邻居信号、自己记忆、遥测”。
- **边界与代价**：没有隐层、没有反向传播、没有全局注意力；非确定性更新顺序（`calcSignal` 读旧值，天然安全）；`connectionWeights` 只对 `numConnections≤6` 有意义；触发机制（`(tick+creatureId)%interval<6`）与 `TRIGGER_THRESHOLD` 让行为有延迟与错相，调试时要考虑。
- **自研落点**：给“可演化物种/文明”一个低维基因组驱动的控制器即可产生多样化行为；遥测输入里“能量/被攻击/年龄/速度”可直接映射为 WorldBox-like 的“饥饿/受威胁/年龄/移动状态”。

### 精华 6：基因组=基因图（Gene/Node），构造器程序化搭建（8 种形状）

- **机制**：`Genome{genes: Gene[]}`；`Gene{shape, stiffness, connectionDistance, homogeneousCellType, nodes: Node[]}`；`Node{referenceAngle, color, restartConstruction, neuralNetwork, cellType, cellTypeData, constructorAvailable, constructor}`（`Kernels/Genome.cuh:312-496`）。构造器细胞按 `ConstructorShape`（Segment/Triangle/Rectangle/Hexagon/Tube/LargeLolli/SmallLolli/Zigzag）用 `ShapeGenerator` 逐节点算角度与需要的附加连接节点（`Data/ShapeGenerator.h:12-126`）；`ConstructorProcessor::construct` 每构造器细胞由单线程运行，`continueConstructionOnBranch` 把“上一个新建细胞与宿主的连接”改写成“新细胞连接宿主+上一细胞”（`ConstructorProcessor.cuh:525-665`），从而沿分支链延伸；`GeneGraphProcessor` 在变异后清理不可达节点（并查集，`:34-149`）、删除根外环（DFS，`:204-289`）、限制分离基因数（`:291-381`）、计算 `transitiveNumCells`（`:461-530`）。
- **为什么有效**：把“身体形态”与“细胞功能/神经网”统一在可复制、可变异、可解析的图结构里，构造器按图递归搭出任意拓扑的软体生物；基因图清理保证“任何变异后仍然可构造、不会无限构造”（`removeCyclesNotThroughRoot` + `limitGenesWithSeparation` + `MaxMutatedConcatenations`）。
- **可迁移模式**：程序化生成器不应是硬编码蓝图，而是“基因（形状+参数+节点列表）+ 确定性解释器（`ShapeGenerator`）+ 后置校验/修复（`GeneGraphProcessor`、`correctGenome`）”；`restartConstruction` 让同一基因可重复拼接出更长身体。
- **边界与代价**：基因图拓扑/形状的解释器与物理连接布局强耦合（`referenceAngle`、`requiredNodeId`、`connectionDistance`）；构造器 kernel 每 block 仅 1 线程（`SimulationKernelsService.cu:134`）是明显性能尖峰；`MaxNodesPerGene=2000/1000 genes` 等硬上限存在（`MutationProcessor.cuh:26-28`）；CPU 版与 GPU 版算法必须严格一致（`CpuGeneGraphProcessor` + `GeneGraphProcessorParityTests.cpp`）。
- **自研落点**：WorldBox-like 若要做“可进化的物种/建筑”，建议把“模板=节点图+形状生成器+可选插槽”作为数据驱动层；但若只需要固定物种，不必引入基因图复杂度——用 `SpeciesDesc` 表即可（见 `REPORT.md` §11 的 Must/Should 分层）。

### 精华 7：变异流水线、元突变与“累积变异量→新谱系”阈值

- **机制**：`MutationProcessor::applyMutations`（`MutationProcessor.cuh:111-203`）在 16 线程 block 内按固定顺序执行十余类突变：神经权重/偏置/激活函数、连接权重、细胞类型属性、几何、类型/模式、外观、void、构造器、增删节点/基因、拷贝/移动节点段、卷出/压缩基因、整基因复制/删除/交换；每个变异以 `|delta|` 累加到 `accumulatedMutations`，再除以节点数得 `delta`，累加进 `Creature::accumulatedMutations(InLineage)`；`InLineage > newLineageThreshold(0.25)` 时 `createLineageId()`（`:2576-2599`）。`applyMutations_meta` 在第 0 道用 `<x>MetaMutationsSigma` 高斯扰动各组 `mutationRates`，使“突变率本身”可进化（`:2430-2574`，默认 sigma=0）。`GeneGraphProcessor` 清理变异结果（见精华 6）。
- **为什么有效**：所有变异率都按基因组存储（`Genome.mutationRates`）而不是全局，于是不同支系可以选择“更保守/更激进”；`accumulatedMutations` 按节点数归一化避免大体型偏差；元突变让“演化可演化性（evolvability）”成为可选项而非常量。谱系阈值把连续突变离散成“可统计、可命名”的谱系。
- **可迁移模式**：变异配置放基因组内、提供“元变异”；每个新个体只变异一次并用 `mutationState` 原子状态机保证（`ConstructorProcessor.cuh:322-328`）；用粒度化的“变异计量”驱动谱系/文化/文明分裂（在 WorldBox-like 可映射为 faction 的分裂阈值）。
- **边界与代价**：变异实现 2,625 行，为 GPU block 协作写了很多 `__shared__`/`__syncthreads()` 与 `atomicAdd_block`（尤其整基因操作要串行屏障），单基因组变异成本不低；`isRandomEvent` 需要双随机表；`applyMutations_connections` 固定遍历 6 个连接权重（无连接时也耗）；硬上限存在。变异率太高会破坏可构造性（靠 `correctGenome`/`GeneGraphProcessor` 兜底）。
- **自研落点**：若做“文明/物种演化”，可直接借用三件套：① 每个个体/文明一份可遗传参数表；② 变异计数驱动“新文化/新国家”分裂；③ 元突变参数（默认关）用于长期实验。不必一次实现 20 种结构突变。

### 精华 8：能量四本账 + 守恒外能池 + 颜色食物链矩阵

- **机制**：能量分为 `usableEnergy`、`rawEnergy`、构造器 `reservedEnergy`、Depot `storedUsableEnergy`；`getEnergy()` 汇总（`Entities.cuh:612-622`）。`performEnergyFlow` 每步每细胞只与 `connections[tick % numConnections]` 一个邻居按阈值规则传导可用能（单次 ≤2.0，不低于 `minCellEnergy`，`CellProcessor.cuh:289-355`），原料能只经 Digestor 转化并沿相连 Digestor 传导（`:358-401`、`DigestorProcessor.cuh:29-37`）。所有攻击/注入/肌肉/反射消耗都以 `EnergyProcessor::radiate` 或 `createEnergyParticle` 抛回为能量粒子（`EnergyProcessor.cuh:396-466`）；能量粒子可被吸收为原料能（`absorbIntoObject`，带吸收率与食物颜色，`:289-339`），高能粒子可分裂（`:341-373`），≥`normalCellEnergy` 可转自由细胞（`:375-394`）。外能池 `externalEnergy` 支持按颜色流入（构造器/种子/源）与回流比例（`SimulationKernels.cu:179-203`、`EnergyProcessor.cuh:448-457`）；颜色 × 颜色的 `attackerFoodChainColorMatrix` 决定攻击能量转换效率（`AttackerProcessor.cuh:105-108,160-161`）。
- **为什么有效**：多本账让“食物链/消化/建造/防守”有清晰的质量与能量守恒边界——系统不会凭空生能量（有限外能池下总能量守恒），颜色矩阵把“生态位”变成策略矩阵（谁吃谁更划算），能量粒子作为“通量载体”把局部消耗重新变成可被他人吸收的资源（闭合循环，等价于 ALIEN 中的“营养循环”）。
- **可迁移模式**：资源系统用“多个有语义的账本 + 显式转换率 + 外部总池 + 回收通道”，而不是单一 `money` 标量；用颜色/阵营矩阵表达“转化效率/税率/克制关系”。
- **边界与代价**：每步仅与一个邻居传导（延迟传播，大生物能量扩散慢）；能量流动阈值逻辑复杂且含多处原子回滚（`atomicAdd` 后判断 `orig<min` 再退回，`CellProcessor.cuh:345-353`）；外能池需要每 10 步 D2H 读回（`SimulationParametersUpdateService.cu:80-88`）；Depot 单细胞上限默认 200/500。
- **自研落点**：WorldBox-like 的“食物/木材/金币/魔力”可设计成“可用/原料/储备”的账本；若做生态，设“全局能量池 + 辐射源/阳光注入 + 生物回收”，并以颜色/阵营矩阵定义捕食/贸易效率——这会自然形成 ALIEN 式的动态平衡，而无需写死资源刷新。

### 精华 9：三件套空间索引 + 密度网格：把邻域/可见性查询变 O(1) 桶

- **机制**：`ObjectGrid`（整数格 → `LightObject` 单链 ≤10，`ObjectGrid.cuh:38-73`）、`EnergyParticleGrid`（整数格 → 唯一粒子，合并/吸收用，`EnergyParticleGrid.cuh:33-63`）、`SolidGrid`（`OccupancyGrid`：8×8 位瓦片 + 32×32 粗块位图 + `_maxReach`，`SolidGrid.cuh:26-95`、`OccupancyGrid.cuh:13-95`）、`DensityGrid`（8×8 槽：浮点能量密度 + 按色 8 位自由细胞计数，`DensityGrid.cuh:5-98`）。每 tick 开头由 `updateGrids`/`fillDensityGrid`/`updateGrid` 重建（`SimulationKernels.cu:55-69`）。查询接口按调用场景分：`executeForEach(pos,radius,...)`（线程独立扫方格）、`executeForEach_block`（block 协作扫）、`executeForEachSolidRecord`（圆形裁+固体过滤+lane 分担）、`getFirst(pos)`（O(1)）。
- **为什么有效**：把“空间查询”做成每 tick 重建的便宜数组（O(N) 写 + O(1) 读），换来热循环里极低的查询常数；固体用位图 + 粗块短路，让传感器射线与粒子反弹能跳过大片空区（`findSolidAlongRay` `SensorProcessor.cuh:785-822`）；密度网格让传感器/渲染无需遍历即可知道“哪块有东西”。
- **可迁移模式**：网格世界（WorldBox-like 本身就是格子！）可直接让“地块数组”兼任索引：每格存对象头 + 计数 + 标志位；为频繁查询的属性（资源密度、人口、敌对）维护粗粒度位图/汇总层，做到“细格 O(1) 查、粗块跳过空区”。
- **边界与代价**：每 tick 重建成本与对象数成正比；每格链上限 10（超出的对象对邻域“隐形”）；`DensityGrid` 8 位计数有回绕风险；`EnergyParticleGrid` 一坑一粒子会导致同格粒子在网格中互相覆盖（虽在 `mergeOrAbsorb` 距离阈值 0.5 内合并，但相距 0.6–1.0 的同格粒子会丢失索引、仅靠链表无兜底——`[推断]`，未逐行核对 `EnergyParticleGrid::executeForEach` 的兜底遍历）。
- **自研落点**：用“分层网格（8/32/粗块位图）+ 每格 cell 列表”的组合；查询 API 分“单线程点查/范围扫/粗筛”，并把重建作为固定 tick 阶段而非增量脏标记（简单可靠，ALIEN 的选择）。

### 精华 10：传感器：64 射线 + uint64 最小打包 + 重定位扫描 + 可见性白名单

- **机制**：`SensorProcessor`（`SensorProcessor.cuh`）：每个 ready 传感器由整 block 并行发 `NumScanRays=64` 条射线（随机种子角 `seedAngle`，`:167-220,635-638`）；四种模式（能量/自由细胞按 `DensityGrid` 查询、固体沿射线粗扫 1 单位+6 次二分、生物按对象链表匹配）共享 `scanRays` 框架（`:295-339`）；所有命中打包成 `uint64 = distance(16b, 定点 ×64) << 48 | density(16b×100) << 32 | angle(16b) << 16 | misc(16b，生物 id 低 16 位)`（`:831-837`），用 `alienAtomicMin64` 取最近；遮挡检测靠 `SolidGrid` 粗块短路（`findSolidAlongRay`）与自身连接相交（`isRayBlockedByCreatureConnections`）；结果写 4 个通道（发现=1、角度/180、密度、`DistanceSignal::encode`）；`lastMatchPos/lastMatchCreatureIdPart` 支持下轮重定位扫描（64×64 网格，`relocation`，`:341-387`）；DetectCreature 且 `tagForAttackers` 时把自身生物的 id 低 16 位 + 颜色掩码登记到被看见生物的 `Creature::detectedBy`（`:435-549`）。
- **为什么有效**：固定 64 射线在 block 内完全并行，最坏距离由“最近命中”剪枝（`isBeyondBestMatch`，`:824-829`）与固体短路压住；把多字段结果压进 64 位使“取最小距离”成为一次原子操作，不需要锁或多级归约；重定位扫描让持续追踪目标的成本远低于全局重扫。
- **可迁移模式**：CPU 版可用“方向采样 + 距离排序 + 粗块跳过”；关键设计是“**把复合结果压成一个可比较的整数**（距离为主键）”“**重复目标走局部重定位**”“**感知结果显式写成‘谁被谁看见’的注册表**，让下游（攻击）只做 O(1) 检查”。
- **边界与代价**：64 射线/8 单位步长的采样会漏掉小目标（尤其细长/随机朝向目标）；`DistanceScale=64` 的距离定点上限 1023（超过即饱和，`pack` 里 `min(65535, dist*64)`），而 `sensorRadius` 上限 512；同格链 10 上限影响 `matchCreature`；`detectedBy` 动态数组需 ⌈lock⌉ 自旋、容量倍增，每 6 tick 清空。
- **自研落点**：WorldBox-like 的侦查/视野/仇恨可用“粗网格可见性 + 每生物一个‘已知敌人注册表’”，不必每帧重算全图；射线数量与步长作为质量/性能参数显式配置。

### 精华 11：肌肉以“连接角度/长度”为驱动量；头部 frontAngle 拓扑传播

- **机制**：连接上存 `distance` 与 `angleFromPrevious`（`Object` 的 `connections`，`Entities.cuh:46-51`）。`MuscleProcessor` 6 种模式：自动/手动弯曲（改相邻两连接的角度扇区并给身体施加切向冲量，`MuscleProcessor.cuh:137-330`）、角度弯曲、自动/手动爬行（`tryChangeConnectionDistance` 改长度）、直接运动（`applyAcceleration`）；有 `MinAngle=30°`、`MinDistance=0.4`、`AccelerationLimit=0.3`、`MaxChainLength=5` 约束（`:50-53`）；激活消耗以辐射发射（`radiate`）。`frontAngle` 由头部沿连接图按角度几何传播到每个细胞（`CellProcessor.cuh:175-215`），传感器角度信号与肌肉角度信号都相对它解释（`ObjectConnectionProcessor.cuh:654-667`）。
- **为什么有效**：把“运动”表达为对约束（弹簧静息长度/角度）的修改，而不是施加位置/速度；于是软体物理自然产生柔性运动、变形与“肌肉对抗流体”的效果；能量成本与激活强度/执行比例挂钩（`radiate(activation*executedFraction)`），让运动与体型/能量形成真实代价。头部方向传播让无中心化生物也能有一致朝向。
- **可迁移模式**：物理约束 + 目标约束（角度/长度）驱动实体动作，是软体/链式生物的高效做法；在网格世界可类比为“改变地块/建筑的连接状态或产出约束”。
- **边界与代价**：肌肉只对“相连细胞”有效，且需要有效弯曲连接（`hasValidBendingConnections`）；`frontAngle` 未初始化（`VALUE_NOT_SET_FLOAT`）时传感器/肌肉直接不工作（`SensorProcessor.cuh:139-141`、`MuscleProcessor.cuh:145-147`）；每个肌肉每 6 tick 做较多三角函数与原子角度修改，计算量随肌肉数线性。
- **自研落点**：如果 WorldBox-like 的单位是网格/多边形实体而非软体，可只借“朝向由领队/头部传播”和“动作以约束/速度而非瞬移表达”；若要做“可变形生物/载具”，连接约束模型可直接参考。

### 精华 12：SpawningPoint——把“进化实验”做成世界内可配置工具

- **机制**：`SpawningPoint`（`Entities.cuh:801-829`）是一个可移动/可带速度的地点，带颜色、`mode`（Fixed/Collecting）、`separation`、`interval`、`numConcatenations`、`restrictToColors`、`maxNumGenomes` 与基因组列表。`SpawningPointProcessor`：每 tick `createMissingSeeds` 在无种子时按间隔从基因库随机克隆一个基因组造“种子细胞”（`tryCreateSeed`，`:202-221`）；种子由 `ConstructorProcessor::processSeparatingSeed/processBoundConstructor` 认领并开始构造（`ConstructorProcessor.cuh:934-966`）；`Collecting` 模式每 `spawningPointGenomeUptakeInterval` tick 用随机键（`calcUptakeKey` 混合哈希）从符合颜色过滤的存活生物中抽一只，把其基因组（带 lineageId/generation）加入库并按 `maxNumGenomes` 滚动淘汰（`SpawningPointProcessor.cuh:78-118,250-277`）。外能池可按 `externalEnergyInflowForSpawningPoints` 为种子供能（`SimulationKernels.cu:179-197`、`ConstructorProcessor.cuh:874-889`）。
- **为什么有效**：它把“实验控制变量”变成游戏内实体：固定投放点反复用同一基因库投放（测适应度），收集模式让环境自动“保存当前最成功基因型”并重新投放（生态位迁移/复活）；`restrictToColors` 可限定区域物种，`separation` 决定完全新生物还是绑定构造器。无需外部脚本即可搭建长期进化实验（配合 `Evolution/Presets`）。
- **可迁移模式**：任何“无限/持续演化实验”都需要“采样—存档—再投放”的闭环；自研可做成“创世碑/祭坛/裂隙”类世界对象（定期刷出某物种/某模板、收集幸存者模板）。
- **边界与代价**：基因库容量默认 10（`SpawningPointMaxNumGenomes_Default`），`interval` 默认 2000 tick；`Collecting` 采样是随机而非“最优”；所有基因组克隆进堆会增加 GC 压力；种子失败（`hasSpawnedSeedFailed`）靠年龄公式判超时（`ConstructorProcessor.cuh:908-932`）。
- **自研落点**：WorldBox-like 的“怪物刷新点/文明传播源/神迹”可直接用同一抽象：一个带模板库 + 过滤规则 + 节拍的世界对象，而不是把刷怪写进 AI 系统。

### 精华 13：宏观统计：GPU 哈希表 + 双缓冲累积器 + 自适应降采样时间线

- **机制**：设备端 `SimulationStatistics`（`SimulationStatistics.cuh:12-126`）每 10 tick 聚合：`ObjectStatisticsEntry` 计数 + 能量总量；`LineageIdMap<Entry>`（`1<<18` 槽，开放寻址，键 = `lineageId | genomeColorBitset<<32`，`LineageIdMap.cuh`）同时维护“本 tick 存活谱系表”与“跨 tick 累积表”（双缓冲，装载 >0.5 时把活谱系重建到另一张再翻转）；累积字段永不清零（`numCreatedCreatures/totalMutations/totalAttackedEnergy/totalMuscleActivity`），但按“当前基因组颜色集合”拆成多个 `colorGroupEntries`（`StatisticsEntry.h:16-45`）；读取前把散列槽压成稠密数组（`compactLineageSlot`）。CPU 侧 `StatisticsService::addDataPoint`（`StatisticsService.cu:17-86`）为总体颜色与每个谱系维护独立时间线：`DefaultTimeStepDelta=10`，超过 `longtermTimestepDelta/100*(n+1)` 才累加、超过 `longtermTimestepDelta` 才发射均值样本，时间线 > `MaxSamples=1000` 两两平均并把间隔 ×2（`:122-170`）；灭绝谱系历史直接删除（`:71-79`），另有 `ExtinctLineageAccumulator` 把累积量并入存活谱系（`Data/ExtinctLineageAccumulator.*`）。
- **为什么有效**：统计完全在 GPU 上按 tick 聚合（每 10 步才读回一次），避免 CPU 每帧遍历；谱系表用“键=谱系+颜色位图”同时支持按谱系和按颜色筛选；双缓冲让“删除灭绝谱系”不需要逐槽清理；自适应降采样保证“134M tick 的长跑”仍然只有 1000 点/时间线，可交互绘图且可存档。
- **可迁移模式**：宏观历史不要存全量事件日志；用“聚合计数器 + 压缩时间线（每时间线固定点数，指数降采样）”；把“探索性筛选维度”（颜色位图）与“主键”组合成复合键；灭绝实体可“并账”到存活实体而非丢弃。
- **边界与代价**：谱系表容量 262,144 槽（超出 `NoLineageSlot=-1` 可能丢条目）；8 位颜色计数 / 按颜色拆分使统计条目随颜色组合爆炸（10 色 → 最多 1024 种组合）；累积器 GC 需要重建整表；`StatisticsHistory::getCopiedData` 持锁拷贝，保存大数据时会阻塞统计更新；时间线值是有损平均（UI 看到的是“桶均值”）。
- **自研落点**：WorldBox-like 的“国家/文明/物种历史”直接采用“每 10 tick 聚合 + 每谱系 ≤1000 点指数降采样 + 灭绝并账”；在 UI 里用 `Entire history / Last N steps` 双模式（ALIEN `StatisticsWindow.cpp:591-595`）。

### 精华 14：渲染与模拟解耦：可见区几何缓冲 + 共享显存互操作 + 中转回退

- **机制**：引擎侧 `GeometryBuffers` 抽象出 10 类缓冲（`GeometryBuffers.h:129-143`）：对象顶点（pos/color/state 位域/highlight/activity/digestion/food）、流体粒子、位置标记、选中对象、线索引、三角索引、连接箭头、攻击事件、爆炸事件、阴影网格节点；每帧 `getNumRenderObjects` 先计数（10 个计数器）再 `extractObjectData` 按可见矩形+裁剪边距（`max(10, maxBindingDistance)`）提取（`GeometryKernelsService.cu:21-28,106-219`），并做 4 遍固体轮廓平滑；`correctPositionsForRendering/restorePositions` 处理环面边界（`:91-104`）。渲染侧 `_VulkanGeometryBuffers` 创建可导出外部内存的缓冲（Windows `OPAQUE_WIN32` / Linux `OPAQUE_FD`，`VulkanContext.cpp:36-40,201-260`），引擎 `_CudaGeometryBuffers` 用 `cudaImportExternalMemory` 导入并让 CUDA 直接写顶点（`CudaGeometryBuffers.cu:12-73`），启动时用 0xA5 图案读写校验（`GeometryKernelsService.cu:59-89`）；若不同 GPU 或无扩展/`--no-interop`，回退为设备缓冲 + D2H + `upload`（`CudaGeometryBuffers.cu:75-103`、`Main.cpp:39-57`）。渲染端 `SimulationRenderer` 有光栅（约 20+ pass，metaballs/blur/glow/tone-mapping/覆盖层等，`SimulationRenderer.cpp:463-720`）与可选光追图（KHR acceleration structure + ray query，`:962`；16 帧抖动出图，`:26`）。
- **为什么有效**：渲染只读“可见区”而不是全图，且只消费固定布局的顶点流，因此模拟与渲染可各自优化（ALIEN 甚至在每帧渲染时用 `GeometryRequest{visibleWorldRect, shadowGrid}` 决定提取范围）；零拷贝互操作把“每帧几十 MB 顶点”从 PCIe 往返变成 GPU 内写入；布局用 `state` 位域与 `food` 位打包把渲染所需的一切压进 48–64 字节顶点。
- **可迁移模式**：自研应先定义“渲染消费的最小顶点/实例契约”（位置、颜色、状态位、活动度、指示器），几何层只负责把模拟裁剪/提取成它；优先“同设备直接写渲染缓冲”或 CPU 端结构化缓冲，而不是让渲染层读模拟对象。
- **边界与代价**：互操作前提是同 GPU + 扩展 + 验证通过，失败即回退（有主机拷贝成本）；`GeometryKernelsService` 与模拟共用默认流，在每帧 `tryCopyBuffersFromCudaToRenderer` 里占 GPU 线程 500ms 超时窗口（`EngineWorker.cpp:62`）；提取是 O(N) 全对象扫描（非空间索引）；多 10 类缓冲与 `MinCapacities` 常驻显存（`GeometryBuffers.h:161`）；Vulkan 1.3 + geometry shader 是硬门槛（`VulkanContext.cpp:29`）。
- **自研落点**：WorldBox 式 2D 游戏可把“地块层（tilemap）+ 动态实体实例缓冲 + 覆盖层（选中/建造预览/文字）”分离；ALIEN 的 `ObjectVertexData` 字段设计（尤其 `state` 位域与 `food` 打包）可直接作为“一个顶点携带渲染全部语义”的参考。

### 精华 15：AI 代理（MCP）工具面与“主线程任务队列”桥接

- **机制**：`McpTools/Impl` 15 个文件、76 个 `McpTool{}`（自统计），分 6 组（`McpToolsFacadeImpl.cpp:154-167`）：Temporal control（8）、Simulations and files（4+3）、World editing（创造 9、选择 10、编辑 10、缩放/倍增 3、批量 1、基因组 4、基因组编辑 2）、Inspection and view（4+4）、Simulation parameters（13）、Documentation（1）。`McpServer` 用 cpp-httplib 在 `127.0.0.1:8765/mcp` 提供 JSON-RPC 2.0（`POST`，`McpServer.cpp:21-24,196-206`），校验 Origin 只允许 localhost/127.0.0.1/::1（`:137-153`），协商协议版本 `2025-11-25 / 2025-06-18 / 2025-03-26`（`:24,56-64`）；工具可有同步 `handler` 或异步 `deferredHandler`（`McpServer.h:31-45`）。`McpToolExecutor` 把每次调用包装成任务放入 `_pendingTasks`（`McpToolExecutor.cpp:79-102`），由 GUI/CLI 主循环每帧 `process()` 在安全线程执行（`:24-33`）；HTTP 线程以 50ms 间隔轮询 future（`ResultPollInterval=50ms`，`:7,88-101`）。所有调用写入最多 1000 条的命令日志（`McpToolsFacadeImpl.cpp:171-197`）。
- **为什么有效**：不用为 AI 单独开“远程控制线程”——工具一律回到持有 Facade 的主线程执行，避免了 GPU/渲染状态并发；异步工具通过 future 在 HTTP 线程阻塞等待，工具内部可继续走 `Persister` 的请求-轮询模式（如 `save_simulation` 走 `Read/SaveSimulationRequest`，`McpSimulationTools.cpp:151-177`）；文档工具直接读内置 Markdown，让代理能先查用法（`Instructions` 在 `McpToolsFacadeImpl.cpp:29-31`）。
- **可迁移模式**：任何编辑器/模拟器暴露给 LLM 都建议“工具注册表（name/group/description/inputSchema/handler|deferred）+ 主线程执行队列 + 结果/错误统一封装 + 调用日志”；`listTools/callTool/initialize` 的 JSON-RPC 协议可直接复用。
- **边界与代价**：仅本机回环，无认证（Origin 白名单只防浏览器跨站，不防本机进程）；同步工具会让 HTTP 线程等主线程帧；工具粒度/描述/参数校验需手写（`McpSchema` 辅助）；76 个工具中存在与 GUI 功能重复的维护面（两处改）[推断]；命令日志截断到 1000 条/1000 字符。
- **自研落点**：WorldBox-like 的“AI 导演 / 自动测试 / 关卡生成”用同一模式：把 `创建/删除/查询/改规则/步进/截图/存档/读文档` 暴露成工具；让 LLM 先读内置规则文档再动手（ALIEN 的 `read_documentation` 是很好的防幻觉设计）。

### 精华 16：存档：zstd + 便携二进制 + 版本闸门 + “基因组=单细胞描述”

- **机制**：`.sim` = zstd（默认 level 13、多线程 worker ≤ min(hw,8)，`ZstdStream.h:20-26`）包裹 cereal `PortableBinaryOutputArchive`；首字段是 `Const::ProgramVersion`（`SerializerService.cpp:2239-2244`），读取时 `isVersionValid`（须 `major.minor.patch` 或 `major.minor-alpha/beta.N`）与 `isVersionOutdated`（major<当前即拒，另有 4.0-alpha.0/1 特例）不通过就抛 “Version not supported.”（`VersionParserService.cpp:13-81`）；字段以 `SerializationKey(id, "name")` 数字 ID 逐成员读写并带默认值比较（`SerializerService.cpp:34-120,1860-1925`），同 major 内加字段可兼容。`.genome` 用 `wrapGenome` 包装成一个构造器细胞的 `ContentDesc` 再走同一路径（`:2010-2030`）；参数另存为 `.settings.json`（boost property_tree）；`.sim` 同时保存 `statistics`、`realTime`、`zoom/center`、`worldSize`、`simulationParameters`、`timestep`、`mainData`（`PersisterWorker.cpp:216-228`）。写盘在 `PersisterWorker` 专用线程（条件变量队列，`:25-34,131-193`），读档在 `initSimulation` 时关旧世界、建新世界、`setSimulationData`、`setStatisticsHistory`、`setRealTime`（`:263-294`）。
- **为什么有效**：把“版本不兼容”前移为明确错误而非静默读坏；同 major 内数字键字段 + 默认值跳过让字段增删可控；zstd 多线程让大世界（tens of MB）写盘不阻塞主线程；`.genome` 复用 `.sim` 容器减少一套格式与解析器。
- **可迁移模式**：二进制/JSON 均可，但要有“魔数/版本首字段 + 明确兼容规则 + 默认值省略 + 每类对象版本号（如 ALIEN 的 `SerializationKey`）”与独立 I/O 线程/队列；存档内容清单从“游戏状态 + 参数 + 统计历史 + 视角”一次列全。
- **边界与代价**：没有真正的数据迁移：大版本变更直接拒绝旧档（5.0 拒绝 4.x）；`isVersionOutdated` 只看 major 与一个特例，同 major 内字段类型改变没有防护；`serializeSimulationToFiles` 实时从 Facade 读取（`getSimulationData()` 走 GPU 读回 + 容量估算 + D2H），保存期间世界可能被暂停/重建，需 UI 配合；读档 `initSimulation` 会 `closeSimulation()` 重建 GPU 线程与随机表（`PersisterWorker.cpp:275-285`）。
- **自研落点**：WorldBox-like 存档应记录 `seed/RNG 状态`（ALIEN 没有，见精华 18 的教训）、规则版本、世界尺寸、实体/地块/阵营/历史时间线；把“拒绝旧版本”换成“显式迁移表”更利于玩家长期存档，但可先学 ALIEN 的“单入口校验 + 明确报错”。

### 精华 17：编辑器内“真模拟预览”与预览沙箱

- **机制**：`PreviewWidget` 在基因组编辑器中把当前基因组拆成子基因组（`GenomeDescEditService::createSubGenomesForPreview`，`Gui/Impl/PreviewWidget.cpp:92-104`），生成 `PreviewDesc` 并 `setPreviewData` 到引擎的**第二个** `SimulationData`（`_cudaPreviewData`，固定 10000×200 世界，`SimulationCudaFacade.cu:545-556`、`EngineConstants.h:32-34`）；每帧按时间预算 `calcTimestepsForPreview(duration, detailSimulation)`（`PreviewWidget.cpp:130-167`），引擎用独立的简化内核图 `launchPreviewKernels`（非细节只跑物理+构造器，细节加信号/肌肉/void，`SimulationKernelsService.cu:250-355`）， preview 参数关闭辐射、摩擦/速度调小（`SimulationCudaFacade.cu:545-556`）；构造器在预览下最多造一个子代并把种子移走（HACK，`ConstructorProcessor.cuh:303-306`）；预览也支持“上一步”恢复（`PreviewWidget.cpp:321-332`）。
- **为什么有效**：编辑器无需另写一套“生物预览物理”，只需准备一个缩小的 `SimulationData` 与参数覆盖；用户在编辑基因组时直接看到“造出来的生物长什么样、动得像不像”，极大降低基因组设计的试错成本；预览步进按真实时间预算而非固定步数，保证 UI 帧率。
- **可迁移模式**：给任何复杂编辑器配一个“沙箱世界”，复用主模拟内核但用独立小状态与参数覆盖；用时间预算而不是固定步数驱动；细节级别（detailSimulation）切换系统集合与 `CudaGraphPreviewConfig`。
- **边界与代价**：预览常驻一份完整 `SimulationData`（含第二套随机表 ~138MB 与容量 10k 对象/10k 粒子/10MB 堆，`SimulationCudaFacade.cu:64,81-92`）；预览与主世界共享 `SimulationKernelsService` 的 `_stream` 与若干单例，必须按顺序切换 `cudaMemcpyToSymbol` 参数再切回（`:568-602`）；预览特判（HACK）散落在构造逻辑里。
- **自研落点**：WorldBox-like 的“单位/建筑/规则编辑器”同样值得内嵌小沙箱（如 64×64）实时跑；即便不共享 GPU 内核，也可复用同一 `World` 类 + `RuleOverrides`，并按帧预算推进。

### 精华 18：值得警惕的“设计代价”清单（反面精华）

- **每步同步的 GC 判定**：`cudaCheckIfCleanupIsNecessary` 写设备 bool，随后 `cudaDeviceSynchronize()` + 1 字节 D2H（`GarbageCollectorKernelsService.cu:27-29`），导致 GC 无法进入 CUDA Graph（`SimulationKernelsService.cu:231`）且每 tick 强制 CPU-GPU 同步。→ 自研：条件回收用设备端队列/计数，读回放到 N tick 的统计点。
- **空实现仍暴露的 API**：`cudaApplyCataclysm` 函数体全部被注释（`EditKernels.cu:722-753`），但 `SimulationFacade::applyCataclysm` 仍可被调用（`SimulationFacade.h:86`、`SimulationCudaFacade.cu:188-195`），并按 `power` 空转同步。→ 自研：`NotImplemented` 要显式抛错，不要留“成功但没效果”的接口。
- **静默丢弃与未检查返回值**：`scheduleAddConnectionPair` 不检查 `tryAddEntry`（`ObjectConnectionProcessor.cuh:74-84`）、`scheduleDeleteConnectionPair` 满时直接返回（`:103-114`）、`getConnectionIndex` 找不到返回 0 且 `CUDA_CHECK(false)` 被注释（`Entities.cuh:698-707`）、`HashMap::contains` 只探测 10 步（`HashMap.cuh:61,79`）。→ 自研：满队列/查找失败要有计数、断言或重试，而不是 0 或丢弃。
- **`return` 当 `continue` 用**：`processSpawnedSeeds` 循环中失败种子分支是 `return;`（`ConstructorProcessor.cuh:113-114`），[推断] 会跳过本线程其余对象。→ 自研：循环内提前退出写 `continue` 并加测试。
- **不可复现的随机**：随机表来自主机 `rand()`，设备侧按原子游标消费（`CudaNumberGenerator.cuh:114-130`），文档承认多次运行不同（`resources/docs/evolution.md:50`）。→ 自研：若涉及回放/联机/平衡研究，采用种子化、可序列化的确定 RNG。
- **硬编码上限与可扩展性**：`ObjectGrid` 链 10（`ObjectGrid.cuh:63`）、`MaxNodesPerGene/MaxGenes`（`MutationProcessor.cuh:26-28`）、`MaxInspectedObjects=20`、`MAX_LAYERS=20/MAX_SOURCES=40`、`LineageIdMap 1<<18`；新增细胞类型需改 8 处。→ 自研：上限显式配置 + 超限告警；扩展点注册化。

### 精华 19：隐藏的“架构级好习惯”清单（小而值钱）

- **结构体尺寸与布局断言**：`static_assert(sizeof(CellTypeData)==32, "... enlarges every cell by 16 bytes")`（`Entities.cuh:422`）、`static_assert(sizeof(LightObject)==40)`（`:874`）、`static_assert(alignof(Object)<=GpuMemoryAlignmentBytes)`（`:792`）。→ 自研：对热数据结构加尺寸/对齐断言与说明注释。
- **“成员按缓存优化排序”并写进注释**：`Object`/`Cell` 头部注释与字段顺序（`Entities.cuh:566,666`）；`LightObject` 注释解释为何要 40 字节（`Entities.cuh:831,873`）。→ 自研：热结构分离“常读字段”与“冷字段”，并用 `static_assert` 守门。
- **把昂贵操作挪出热路径**：`cudaNextTimestep_constructor_mutate` 把 `SimulationData` 拷贝到 `__shared__` 避免每线程栈拷贝（`SimulationKernels.cu:158-164`）；`performEnergyFlow` 用 `tick%60` 把 64 位除法换 32 位（`CellProcessor.cuh:294-310`）；`calcScanPos` 用乘法代替整数除法（`ObjectProcessor.cuh:126-140`）；`isRayBlockedByCreatureConnections` 用“同侧剪枝”（`SensorProcessor.cuh:648-664`）；统计聚合“每 warp 一次原子/计数器”（`SimulationStatistics.cuh:27-37`、`CudaNumberGenerator::randomForAllThreads`）。→ 自研：为整数除法、全量扫描、原子争用做同样规避。
- **“可降级”的并行设计**：`KernelLaunchSettings` 由设备属性推导（`KernelLaunchSettingsService.cu:28-68`），`fluidWarpsPerBlock` 用 `cudaOccupancyMaxActiveBlocksPerMultiprocessor` 选驻留 warp 最大的 block 大小；`/proc` 启动时探测互操作并回退；调试模式旁路 CUDA Graph。
- **“描述—传输—内核”三层 + 一致性守护测试**：`GeneGraphProcessorParityTests.cpp`（CPU/GPU 一致）、`CellTypeMutationCoverageGuard.cpp`（新细胞类型必须覆盖变异路径）、`IntegrationTestFramework` 用全局单 Facade 按 worldSize 重建（`IntegrationTestFramework.cpp:29-53`）。→ 自研：对“必须两边一致”的逻辑（规则计算、图校验、存档转换）写对拍测试与覆盖守护。

### 精华 20：可整体照抄的“最小组合”

若只挑 5 个机制在自研 WorldBox-like 中第一版落地：① Desc/TO/Runtime 三层 + 稳定 ID（精华 1）；② 固定步长 + 分频系统表（精华 3）；③ 网格分桶 + 粗块位图（精华 9）；④ 聚合统计 + 指数降采样时间线（精华 13）；⑤ 运行期规则参数表（Base/Layer × 颜色）与数据驱动规格（`REPORT.md` §3.3、§9.3）。这套组合不含 GPU/基因图/神经网络，也能立即获得“可存档、可编辑、可回放、可统计、可调参”的工程基础；之后再按需加入“可进化代理（精华 5/6/7）”与“工具面（精华 15）”。
