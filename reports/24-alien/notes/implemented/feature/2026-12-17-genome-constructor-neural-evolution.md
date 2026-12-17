# Agent Note: 基因组→构造器→神经网络的开放式演化模型

Status: implemented

## Problem

项目目标是研究“无适应度函数的开放式演化”（`README.md`、`resources/docs/evolution.md:91-120`）：世界里的数字生物必须能自行生长出身体（拓扑与细胞分工）、自行控制运动与取食、并把可遗传的“蓝图”传给后代且在传递中产生有意义的新变异。若用预定义物种/固定行为模板，演化会退化为参数微调；若用外部适应度函数，则不再是“自然选择”。同时，这套机制必须在 GPU 上每秒处理数十万对象，不能引入解释器或动态脚本。

## Decision

- **基因组 = 基因图（Genome → Gene → Node）**：`Genome{genes, mutationRates, frontAngle, ...}`；`Gene{shape, stiffness, connectionDistance, homogeneousCellType, nodes}`；`Node{referenceAngle, color, restartConstruction, neuralNetwork, cellType, cellTypeData, constructorAvailable, constructor}`（`source/Engine/Impl/Kernels/Genome.cuh:312-338,457-496`）。8 种构造形状（Segment/Triangle/Rectangle/Hexagon/Tube/LargeLolli/SmallLolli/Zigzag）由 `ShapeGenerator` 逐节点给出角度与需追加连接的节点号（`source/Data/ShapeGenerator.h:12-126`、`CellTypeConstants.h:151-163`）。
- **构造器是细胞的可选能力**：`constructorAvailable` + `Constructor`（含 `geneIndex`、`separation`、`numConcatenations`、`provideEnergy`、`autoTriggerInterval`），而非独立细胞类型（`Entities.cuh:73-104`、`RELEASE-NOTES.md` 5.0.0-beta.0）。`ConstructorProcessor::checkReadyAndMutate` 先判断触发与能量，再 `mutateGenome`（仅在 `createsNewCreature` 且生物未变异时克隆基因组并 `MutationProcessor::applyMutations`，之后把克隆加入 `mutatedGenomes`），然后 `construct` 每个构造器一线程地逐节点造细胞（`source/Engine/Impl/Kernels/ConstructorProcessor.cuh:121-174,246-428`）；`continueConstructionOnBranch` 通过改写宿主/上一细胞/新细胞之间的连接把新节点沿形状链插入（`:525-665`）；`GeneGraphProcessor` 在变异后做 5 步清理：不可达节点置 void（并查集）、根可达基因、根外环检测（DFS 关闭回边构造器）、分离基因上限 `MaxGenesWithSeparation=2`、传递细胞数（`:34-149,151-202,204-289,291-381,461-530`）。
- **每个细胞一个小神经网络（12×16）**：8 标准通道输入是邻接细胞信号的 `connectionWeights` 加权和，另 4 记忆 + 4 遥测（能量/被攻击/年龄/速度）；12 输出（8 信号 + 4 记忆，记忆输出受输入 0 > `TRIGGER_THRESHOLD=0.1` 门控）；6 种激活函数，输出钳到 [-2,2]（`source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-259`、`EngineConstants.h:8-13`）。权重以 int8 存储、比例 32（`source/Data/NeuralNetWeight.h`）。
- **能量与颜色约束选择**：没有 fitness；能量四本账 + 外能池守恒 + 攻击/肌肉/构造的能量代价 + `attackerFoodChainColorMatrix` + `minCellEnergy/maxCellAge/cellDeathProbability` 构成选择压力（`Entities.cuh:612-622`、`AttackerProcessor.cuh:105-108,160-171,197-199`、`SimulationParameters.h:119-124`）。
- **变异与元突变**：`MutationRates` 随基因组存储（约 20 组）；`applyMutations_meta` 以 `<x>MetaMutationsSigma` 高斯扰动这些概率（默认 0，`SimulationParameters.h:136-163`、`MutationProcessor.cuh:2430-2574`）；`accumulatedMutations` 按节点数归一化累计，`accumulatedMutationsInLineage > newLineageThreshold(0.25)` 时分配新 `lineageId` 并清零（`MutationProcessor.cuh:2576-2599`）。
- **不依赖确定性随机**：随机表由主机 `rand()` 生成、GPU 原子游标消费；文档明确两次运行可能不同（`resources/docs/evolution.md:50`、`CudaNumberGenerator.cuh:114-130`）。

## Alternatives considered

- **固定物种/行为模板 + 可调参数（常见“沙盒刷怪”做法）** — 最强论据：可预测、易平衡、易调试，CPU/GPU 都简单。被否：与项目“研究开放式演化”的目标矛盾；ALIEN 需要身体形态与行为一起变异，而不是在读者画好的模板上调数值。
- **以外部适应度函数驱动遗传算法（GA 评估-选择-繁殖）** — 最强论据：收敛快、指标可控、可作为优化器。被否：ALIEN 关心的是“无适应度函数时选择能否自然涌现”；适应度函数会把演化变成优化，且需要暂停世界做批量评估，做不到持续生态。
- **基于脚本/规则语言的可进化行为（如指令序列、树或马尔可夫网）** — 最强论据：表达力强、可解释（有成熟 ALife 工作用指令栈）。被否：在 GPU 上对 10^5 细胞解释变长代码不可行；ALIEN 用固定尺寸的 12×16 小网络（int8 权重 192B）换取全并行与低内存，并用 `connectionWeights` 让拓扑影响信号路由。代价是单个细胞智能很低，但靠群体和演化补偿。

## Consequences

- **收益**：身体形态、细胞类型、神经权重、突变率都在同一基因组里且可遗传/可变异；`GeneGraphProcessor` 保证任意变异后仍可构造且不会无限构造；构造、变异全在 GPU 内核完成，没有解释器开销；同一套机制支撑 `Evolution/Presets` 中 17M–134M tick 的长实验（`resources/docs/evolution.md:15-24`）。
- **代价与已知上限**：`MutationProcessor.cuh` 达 2,625 行、十余类变异耦合紧密，新增节点属性/细胞类型需同时改变异、清理、构造、序列化多处（主报告 Q3 约 8 处）；`MaxNodesPerGene=2000`、`MaxGenes=1000`、`MaxMutatedConcatenations=100` 等硬上限；构造器内核实为每 block 1 线程（`SimulationKernelsService.cu:134`），构造是周期性尖峰；`processSpawnedSeeds` 中的 `return;`（`ConstructorProcessor.cuh:114`）是已发现的循环控制隐患（`[推断]` 可导致同线程后续对象被跳过）；非确定性随机使“同种子复现”目前不成立。**重访信号**：若研究目标要求可控可复现实验，应先把 RNG 改为 stateless/种子化；若要支持更多细胞类型/形态，优先把变异与属性访问从手写 switch 改为表驱动。
- **迁移到自研**：WorldBox-like 不必照搬全图基因组；可先采纳“可遗传参数表 + 每 N tick 决策 + 变异计数分裂”，仅当需要“程序化可进化形态”时再引入 Node/形状生成器 + 后置图清理（见 `ESSENCE.md` 精华 6、7 的 Should/Nice 分级）。
