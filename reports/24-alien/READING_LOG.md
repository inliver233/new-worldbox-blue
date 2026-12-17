# 24-alien 精读台账（READING_LOG）

> 记录本次深访实际读过的文件、方式与所得。路径相对 `repos/24-alien/source/`（除标注 `resources/`、`root:` 外）。"全文"=用 Read 从第 1 行读到末行（或分 2–3 段 Read 覆盖全文件）；"分段"=Read 了主要区段；"检索"=以 `rg`/`grep`/`sed -n` 定位取数，未通读全文。行数为 `wc -l` 实测。统计日期：2026-12-17。

## A. 精读台账（按子系统分组）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
| --- | ---: | --- | --- | --- | --- |
| `Engine/Impl/Kernels/Entities.cuh` | 894 | 全文 | 核心数据模型 | ① `alignas(32) Object` 约 500B，按缓存排序、union typeData；② `LightObject` 40B 邻域镜像并 `static_assert`；③ Cell/NeuralNet/Creature/SpawningPoint 字段与指针引用图；④ `getConnectionIndex` 失败返回 0 的隐患 | `:422,53-59,564-653,664-791,832-874,698-707` |
| `Engine/Impl/Kernels/SimulationData.cuh` | 67 | 全文 | 核心容器 | `SimulationData` 的 14 类成员：实体数组+堆、4 个网格、预处理数据、进程内存、临时队列、双随机生成器、外能指针、时间戳 | `:19-67` |
| `Engine/Impl/Kernels/SimulationData.cu` | 148 | 全文 | 容器生命周期 | ① 随机表 `1<<25`/`1<<20`；② 7:3 混合扩容公式；③ `shouldResize`/`resizeTempObjects`/`resizeAuxiliaryData`（200B/对象启发式）| `:4-37,41-57,59-68,128-148` |
| `Engine/Impl/Kernels/Array.cuh` | 281 | 全文 | 容器 | ① `Array` 原子 bump（`getSubArray`/`getNewElement`）+ `NumOrigEntries`；② `Heap` 32B 对齐分配；③ `UnmanagedArray::tryAddEntry` 满返回 −1；④ `ArrayFillPercentage=0.5`、`ArrayResizePercentage=3.0` | `:10-14,139-169,172-205,259-280` |
| `Engine/Impl/Kernels/ObjectGrid.cuh` | 230 | 全文 | 空间索引 | ① 每整数格单链 `_mapHead`+`LightObject.nextObjectIndex`，`atomicCAS` 入链；② 链深硬编码 10；③ `executeForEach*` 三种并行遍历；④ `cleanup_system` 用 `_mapEntries` 回写 | `:38-73,100-157,196-223` |
| `Engine/Impl/Kernels/EnergyParticleGrid.cuh` | 79 | 全文 | 空间索引 | 每整数格一个 `Energy*` 槽；`set_block` 写 `_map`；`cleanup_system` 清空 | `:33-72` |
| `Engine/Impl/Kernels/SolidGrid.cuh` | 95 | 全文 | 空间索引 | ① 固体占用写入 `OccupancyGrid` 并维护最大可达半径 `_maxReach`；② `calcSolidSearchRadius` 含本步加速度余量 | `:26-39,66-69,82-90` |
| `Engine/Impl/Kernels/OccupancyGrid.cuh` | 188 | 全文 | 空间索引 | ① 8×8 位瓦片（`uint64`）+ 32×32 粗块位图；② 边界复制到 `+w/+h` 区域避免拆区；③ 区域掩码位运算 | `:6-18,50-95,122-175` |
| `Engine/Impl/Kernels/DensityGrid.cuh` | 98 | 全文 | 空间索引/感知 | ① 8×8 槽能量密度浮点 + 每色 8 位自由细胞计数（10 色用 2 个 u64）；② 查询 O(1)；③ 8 位计数上限隐患 | `:5-16,36-69,71-91` |
| `Engine/Impl/Kernels/WorldGeometry.cuh` | 82 | 全文 | 几何 | 环面取模；最小镜像 `fmaf(-size, rintf(disp*invSize), disp)` | `:6-82` |
| `Engine/Impl/Kernels/Base.cuh` | 401 | 全文 | 并行原语 | ① system/block/warp/threadBlock 四种划分；② `alienAtomic*` 封装（64 位需强转）；③ `SystemDoubleLock` 有序加锁；④ `copyChannels` float4 优化 | `:47-113,146-258,279-334,394-401` |
| `Engine/Impl/Kernels/Constants.cuh` | 3 | 全文 | 常量 | `GpuMemoryAlignmentBytes = 32` | `:3` |
| `Engine/Impl/Kernels/CudaNumberGenerator.cuh` | 137 | 全文 | 随机/ID | ① 主机 `rand()` 表 + 设备原子游标；② `randomForAllThreads` warp 合并原子；③ `createEntityId/createLineageId` 原子计数；④ `adaptMaxIds` | `:25-40,82-91,104-111,130` |
| `Engine/Impl/Kernels/ParameterCalculator.cuh` | 180 | 全文 | 参数场 | ① 每个参数循环 `numLayers` 按圆形/矩形权重混合；② `getFirstMatchingLayerOrBase`、`isCoveredByLayers`；③ 权重公式在 core 内为 `1-opacity`，外按 fadeout 线性回升 | `:40-112,147-180` |
| `Engine/Impl/Kernels/ObjectProcessor.cuh` | 719 | 全文 | 物理 | ① SPH 核与导数公式、warp 协同扫描、压力/粘性/融合；② 固体边界对称力；③ 弹簧+角力+撕裂/断连；④ Verlet 两阶段；⑤ 内摩擦/摩擦/辐射/重置密度 | `:86-113,143-352,354-435,437-554,556-639,640-707` |
| `Engine/Impl/Kernels/ObjectConnectionProcessor.cuh` | 667 | 全文 | 连接图/结构操作 | ① 结构操作队列（添加/删除连接/删除对象）与 5 步提交；② 角度扇区插入/删除；③ 交叉连接检查被注释（性能）；④ 参考方向与角度信号互转 | `:52,74-212,214-472,474-493,646-667` |
| `Engine/Impl/Kernels/NeuronProcessor.cuh` | 259 | 全文 | 神经网络 | ① 16 输入（邻接加权 8 + 记忆 4 + 遥测 4）/12 输出；② 记忆门控（输入 0 > 0.1）；③ `[-2,2]` 钳制与 6 种激活；④ 双缓冲信号更新；⑤ 触发相位 | `:48-92,101-132,143-221,223-259` |
| `Engine/Impl/Kernels/CellProcessor.cuh` | 503 | 全文 | 细胞状态/能量 | ① 分桶收集；② 状态机与头部 `frontAngle` 传播（100 tick 周期、200 判死）；③ 能量流（`tick%60`、单次≤2.0、原料能经 Digestor）；④ 衰亡/老化/颜色转换 | `:39-65,92-255,257-287,289-404,406-503` |
| `Engine/Impl/Kernels/ConstructorProcessor.cuh` | 979 | 全文（1-420/420-749/750-979） | 繁殖/构造 | ① 触发/能量检查→变异→构造顺序；② `mutateGenome` 克隆+变异+`mutatedGenomes`；③ 新分支/续建连接改写；④ 构造能量与种子/外能；⑤ `processSpawnedSeeds` 的 `return`、预览 HACK | `:99-119,121-174,246-428,430-665,707-749,755-979` |
| `Engine/Impl/Kernels/ConstructorHelper.cuh` | 149 | 分段（签名+头部） | 构造辅助 | `isFinished`/`createsNewCreature`/`MaxNumCellsToSupply=1e6`/`calcNumConcatenationsToSupply` | `:9-20,29,58,68,86` |
| `Engine/Impl/Kernels/MutationProcessor.cuh` | 2625 | 分段（总流水线、神经/连接、节点/基因操作、元突变、累计） | 变异/进化 | ① 十余类突变按固定顺序；② 节点增删/trim/extend；③ 元突变全表；④ 累计变异/新谱系阈值 0.25；⑤ 双随机低概率 | `:26-28,111-203,204-284,1371-1465,2430-2625` |
| `Engine/Impl/Kernels/GeneGraphProcessor.cuh` | 530 | 全文（1-220/220-530） | 基因组图 | ① union-find 置 void 不可达节点；② 根可达基因 BFS；③ 根外环 DFS 关闭构造器；④ 分离基因上限 2；⑤ 传递细胞数 DFS | `:34-149,151-202,204-289,291-381,383-459,461-530` |
| `Engine/Impl/Kernels/SensorProcessor.cuh` | 885 | 全文（1-340/340-625/620-760/760-885） | 感知 | ① 64 射线采样+固体 6 次二分+遮挡粗块短路；② uint64 打包取最小；③ 重定位 64×64；④ detectedBy 登记/扩容；⑤ 生物密度 log 公式 | `:88-105,112-339,341-432,435-549,570-604,783-885` |
| `Engine/Impl/Kernels/MuscleProcessor.cuh` | 727 | 分段（1-330） | 运动 | ① 6 种模式；② Auto/ManualBending 角度扇区+冲量；③ 初始角回退/链条；④ 常量 MinAngle/MinDistance/AccelerationLimit；⑤ 激活耗能辐射 | `:50-53,59-66,137-330` |
| `Engine/Impl/Kernels/AttackerProcessor.cuh` | 265 | 全文（1-200/200-265） | 攻击 | ① 需 `detectedBy` 白名单；② 能量×强度×食物链矩阵÷防御×谱系/体型保护；③ 吸收顺序 Depot→reserved→usable；④ 成本辐射 | `:39-204,206-265` |
| `Engine/Impl/Kernels/DigestorProcessor.cuh` | 40 | 全文 | 消化 | `rawEnergy` 按 `(1-conductivity)*maxRawEnergyConversion*6` 转 `usableEnergy` | `:29-37` |
| `Engine/Impl/Kernels/EnergyProcessor.cuh` | 593 | 全文 | 能量粒子/外能 | ① 近固体/远固体两路；② 8 线程组线段碰撞反弹（≤3 次）；③ 合并/吸收（吸收率、lastAbsorbedObject）；④ 高能分裂/转自由细胞；⑤ 外能池与辐射源分粒子 | `:75-183,186-258,260-394,396-466,468-522,524-593` |
| `Engine/Impl/Kernels/SpawningPointProcessor.cuh` | 277 | 全文 | 投放点 | ① Collecting 随机键采样；② 造种/认领/换基因组；③ 种子能量估算；④ 基因库滚动扩容 | `:41-118,120-199,202-277` |
| `Engine/Impl/Kernels/FoodHelper.cuh` | 52 | 全文 | 食物链 | 猎物颜色份额混合与滞回（1.5×）与随机舍入 | `:22-44` |
| `Engine/Impl/Kernels/Genome.cuh` | 496 | 全文 | 基因组 | Genome/Gene/Node、20+ 组 MutationRates、NeuralNetGenome 与 CellTypeDataGenome | `:12-18,312-338,457-496` |
| `Engine/Impl/Kernels/SimulationKernels.cu` | 388 | 全文 | 内核编排 | ① 57 个 `__global__` 壳；② `prepare` 队列容量启发式与外能清零；③ `constructor_mutate` 的 shared 数据拷贝；④ 外能注入按需求比例缩放 | `:20-47,49-105,156-203,205-246,248-301,314-343` |
| `Engine/Impl/SimulationKernelsService.cu` | 448 | 全文 | 调度 | ① `launchTimestepKernels` 全顺序与 blockDim；② CUDA Graph 捕获/缓存/启动；③ GC 在图外；④ 预览图；⑤ 参数变化清缓存+resetDensity；⑥ 启动期设备推导 launch 配置 | `:23,68-81,83-174,176-233,250-355,414-448` |
| `Engine/Impl/SimulationKernelsService.cuh` | 104 | 全文 | 调度 | `CudaGraphConfig`/`CudaGraphPreviewConfig` 键与两个 graph 缓存 | `:14-36,101-103` |
| `Engine/Impl/SimulationCudaFacade.cu` | 1099 | 全文 | CUDA 门面 | ① 构造/默认容量/GPU 选择与 ≥7.5；② 渲染缓冲拷贝与几何提取；③ TO 注入/导出；④ 主步进循环节拍；⑤ 扩容复用 GC；⑥ 参数/统计/时间戳同步；⑦ Profiler 上下文 | `:68-112,152-181,197-285,538-626,736-871,928-1099` |
| `Engine/Impl/EngineWorker.cpp` | 731 | 全文 | 线程/交互 | ① GPU 工作线程循环；② 与 UI 抢占握手 `_accessState`；③ TPS 测量/限速/同步渲染；④ 异步 jobs；⑤ 测试接口透传 | `:31-68,90-254,321-433,611-731` |
| `Engine/Impl/SimulationFacadeImpl.cpp` | 496 | 分段（1-140）+ 检索 | 门面实现 | 新模拟起线程；统计/预览/时间控制转发 | `:24-44,97-100,356-404` |
| `Engine/Impl/GarbageCollectorKernelsService.cu` | 123 | 全文 | GC 服务 | 每步压缩指针数组；>50% 触发整堆压缩；copyArrays/swapArrays 给扩容用 | `:16-44,61-123` |
| `Engine/Impl/Kernels/GarbageCollectorKernels.cu` | 322 | 全文 | GC 内核 | 细胞/粒子/生物/基因组/生成点拷贝与指针重映射步骤 | `:15-57,84-100,152-171,188-322` |
| `Engine/Impl/Kernels/GarbageCollectorKernels.cuh` | 64 | 全文 | GC | `cudaCleanupPointerArray` block 局部计数+全局原子段 | `:29-64` |
| `Engine/Impl/KernelLaunchSettingsService.cu` | 68 | 全文 | 启动配置 | `numBlocks=max(1024,128*SM)`；`fluidWarpsPerBlock` 占满率最大化 | `:17-68` |
| `Engine/Impl/Kernels/CudaGeometryBuffers.cu` | 143 | 全文 | CUDA-Vulkan 互操作 | 外部内存 handle 导入/映射；按 allocationId 缓存；回退中转 | `:12-43,45-103,105-143` |
| `Engine/Impl/GeometryKernelsService.cu` | 219 | 全文 | 几何提取 | 两遍提取（计数→写）；裁剪边距；4 遍轮廓平滑；0xA5 互操作验证；环面渲染偏移 | `:16-42,59-89,91-135,137-219` |
| `Engine/Impl/Kernels/DataAccessKernels.cu` | 1388 | 分段（1-110、678-760、1000-1100、1236-1388） | 数据读写 | 区域读回标记 `tempValue1`；TO 容量估算遍历生物/基因组/记忆条目；GPU 容量估算 | `:1-40,1002-1100,1240-1388` |
| `Engine/Impl/Kernels/EditKernels.cu` | 809 | 分段（1-110）+ 检索 | 编辑内核 | 颜色/修改/注入/删除/重连/选择锚点/扁平化/旋转/平移/力/灾变空实现 | `:10-110,206-455,678-753` |
| `Engine/Impl/Kernels/TestKernels.cu` | 360 | 分段（1-60）+ 检索 | 测试内核 | 8 个测试内核：变异、void、去环、建连接、数据有效性 | `:8-60,264` |
| `Engine/Impl/Kernels/ForceFieldKernels.cu` | 113 | 分段（1-90） | 力场 | 径向/向心/线性/Perlin 噪声场与层混合 | `:21-78,80-90` |
| `Engine/Impl/SimulationParametersUpdateService.cu` | 94 | 全文 | 参数/外能 | 层/源位置按速度推进；外能读回写回参数；参数合并保留位置 | `:11-41,44-94` |
| `Engine/Impl/StatisticsService.cu` | 182 | 全文（1-120/120-182） | 宏观历史 | 累积发射采样；>1000 点两两平均+间隔翻倍；灭绝谱系删历史；`setStatisticsHistory` 重建间隔 | `:17-119,122-182` |
| `Engine/Impl/Kernels/SimulationStatistics.cuh` | 388 | 分段（1-200） | 统计 | 设备端 LineageIdMap + 双缓冲累积器 GC；warp 聚合计数器；代表细胞 | `:12-126,132-200` |
| `Engine/Impl/Kernels/LineageIdMap.cuh` | 133 | 分段（1-60）+ 检索 | 统计哈希 | 容量 `1<<18`；开放寻址；键=(colorBitset<<32)\|lineageId | `:17-60` |
| `Engine/Impl/Kernels/MemoryProcessor.cuh` | 228 | 分段（1-140） | 记忆细胞 | 积分器、延迟环形缓冲、记录器、存储 | `:30-140` |
| `Engine/Impl/Kernels/CommunicatorProcessor.cuh` | 202 | 分段（1-120） | 通信细胞 | 发送者方向/距离编码；接收者颜色/谱系过滤 | `:36-120` |
| `Engine/Impl/Kernels/ClusterProcessor.cuh` | 186 | 分段（1-80） | 刚性簇 | 固体最小标签传播（≤30 跳/3 次迭代）与质心/角量累积 | `:17-80` |
| `Engine/Impl/Kernels/KernelLauncher.cuh` | 57 | 全文 | 内核启动 | 非 debug 直接 `<<<>>>`；debug 逐核 `cudaStreamSynchronize` + 计时/trace | `:29-55` |
| `Engine/Impl/Kernels/ConstantMemory.cu` | 3 | 全文 | 常量内存 | `__constant__ cudaSimulationParameters` | `:3` |
| `Engine/Interface/GeometryBuffers.h` | 241 | 全文 | 渲染契约 | 10 类缓冲、顶点字段（含 state 位域与 food 打包）、SharedGeometryMemory、HostGeometryBuffers 回退 | `:26-143,145-241` |
| `Engine/Interface/SimulationFacade.h` | 152 | 分段（1-80）+ 检索 | API 抽象 | 抽象 Facade 职责分区（主数据/渲染互操作/选择编辑/参数/统计/预览/测试） | `:14-100,135` |
| `Engine/Interface/StatisticsEntry.h` | 44 | 全文 | 统计结构 | Object/Lineage 统计字段与颜色分组 | `:5-44` |
| `Engine/Interface/TemporalControlService.h` / `.cpp` | 48 / 144 | 头全文，cpp 1-60 | 时间控制 | 20 步快照队列 + Flashback；每次单步前全量快照 | `h:17-37`, `cpp:9-17,40-60` |
| `Engine/Interface/ArraySizesForGpuEntities.h` | 11 | 全文 | 容量 | objectArray/energyArray/heap/spawningPointArray | `:5-11` |
| `Engine/Interface/KernelLaunchSettings.h` | 10 | 全文 | 启动 | `numBlocks=16384`、`fluidWarpsPerBlock=1` | `:3-10` |
| `Engine/Interface/InspectedEntityIds.h` | 13 | 全文 | 检查窗口 | `MaxInspectedObjects=20` | `:7-13` |
| `Data/SimulationParameters.h` | 216 | 检索（全文件 grep 字段） | 参数 | 全部参数默认值（物理/外能/层/力场/辐射/能量/变异元参数/攻击/消化/防御/注入/肌肉/传感/仓库/重连/引爆/颜色转换） | `:16-213` |
| `Data/SimulationParametersTypes.h` | 195 | 检索（头 60 行结构） | 参数包装 | Base/Enableable/Layer/Source 模板与颜色包装 | `:24-130` |
| `Data/EngineConstants.h` | 34 | 全文 | 常量 | MAX_OBJECT_CONNECTIONS=6、NEURAL 16/12、MAX_COLORS=10、TIMESTEPS_PER_CELL_FUNCTION=6、MAX_LAYERS=20 等 | `:3-34` |
| `Data/CellTypeConstants.h` | 558 | 全文 | 枚举/默认 | ObjectType/CellType/CellState/事件/构造形状/Sensor/Muscle/Attacker/Defender/Injector/Detonator/Reconnector/Memory/Communicator/SpawningPoint 枚举、Channels 与默认值 | `:17-558` |
| `Data/NeuralNetWeight.h` | 43 | 全文 | 量化 | int8 权重，scale 32，±127 饱和 | `:5-43` |
| `Data/ShapeGenerator.h` | 758 | 分段（1-140）+ 检索 | 构造形状 | 8 种形状生成器接口与 Segment/Triangle 实现开头 | `:12-126` |
| `Data/CreatorService.h` / `.cpp` | 56 / 452 | 头 1-50；cpp 检索 | 创作工具 | `ObjectProperties` 与单点/矩形/六边形/圆盘/线/曲线/多边形/自由笔画/图片转图案接口 | `h:13-52`, `cpp:347` |
| `Data/StatisticsHistory.h` | 96 | 全文（Read 到 140 行覆盖） | 历史容器 | 总体颜色与谱系两条独立时间线；互斥锁 | `:11-96` |
| `Data/DataPointCollection.h` | 76 | 全文（Read 到 80 行覆盖） | 统计采样 | ColorOverall/Lineage/LineageColorGroup 数据点与可加/可除操作 | `:11-76` |
| `Data/Descs.h` | 711 | 分段（1-60）+ 检索 | 描述层 | ConnectionDesc/NeuralNetDesc/各类 Desc 与 `MEMBER` 声明 | `:19-60` |
| `Persister/Impl/PersisterWorker.cpp` | 736 | 分段（1-240、240-540） | 持久化/网络 | ① 条件变量请求队列；② Save/Read/Login/下载/上传/替换请求处理；③ 下载缓存；④ 文件名生成 | `:25-34,78-193,197-207,210-294,345-488` |
| `Persister/Interface/SerializerService.cpp` | 2884 | 分段（头部键表、1928-1970、2006-2050、2120-2155、2239-2300）+ 检索 | 序列化 | ① 数字字段键；② zstd+cereal `.sim`；③ 版本校验；④ `.genome` 包装；⑤ `.settings.json` ptree | `:34-120,1860-1970,2010-2050,2122-2155,2239-2300` |
| `Persister/Interface/ZstdStream.h` | 290 | 分段（1-120） | 压缩 | level 13；worker ≤ min(hw,8)；流式压缩/解压 | `:20-26,40-120` |
| `Base/VersionParserService.cpp` | 119 | 全文 | 版本 | 版本格式（3/5 段 alpha/beta）；outdated 规则（major<当前、4.0-alpha<2） | `:13-36,67-81` |
| `Base/Resources.cpp` | 54 | 检索（第 30 行） | 版本常量 | `ProgramVersion = "5.0.0-beta.10"` | `:30` |
| `McpTools/Impl/McpToolsFacadeImpl.cpp` | 186 | 全文（1-80/140-230） | MCP 装配 | 76 工具分 6 组；主线程执行器包装；命令日志最多 1000 条 | `:29-31,58-75,143-178,171-197` |
| `McpTools/Impl/McpToolExecutor.cpp` | 105 | 全文 | MCP 执行 | `_pendingTasks` 队列 + `process()` 主线程执行 + future 50ms 轮询 + 关闭处理 | `:7,24-33,79-102` |
| `Network/McpServer.h` / `.cpp` | 70 / 296 | 头全文；cpp 1-270 | MCP/HTTP | `127.0.0.1:8765/mcp`、协议版本协商、Origin 白名单、JSON-RPC error code、`listTools/callTool`、`deferredHandler` future | `h:31-70`; `cpp:19-154,156-231,254-270` |
| `Rendering/Impl/VulkanContext.cpp` | 1038 | 检索+分段（1-60、820-860） | Vulkan 互操作 | API 1.3；外部内存句柄类型/扩展；`_memorySharingSupported`；光追扩展与子组要求 | `:29-47,201-260,820-860,973-995` |
| `Rendering/Impl/VulkanGeometryBuffers.cpp` | 117 | 分段（1-80） | 渲染缓冲 | 缓冲用途含 storage（供光追）；`shareMemory`→`exportMemory`；`prepareForRendering` 拷贝 staging | `:30-90` |
| `Rendering/Impl/SimulationRenderer.cpp` | 1009 | 分段（1-120）+ 检索渲染步骤 | 渲染编排 | 光栅/光追两图；几何更新回调；16 帧抖动出图；glow/固体细节常量 | `:26-47,54-120,180-200,463-720,962` |
| `Rendering/Impl/RenderGraph.cpp` | 272 | 分段（1-110） | 渲染图 | 中间格式 RGBA16F、屏幕 RGBA8；按步骤分配纹理目标；视图尺寸变化重建 | `:13-16,49-110` |
| `Gui/Impl/MainLoopController.cpp` | 725 | 检索 | 主循环 | 程序状态机；3 个 `TaskProcessor` 后台轮询 | `:93-95,100-165,166-367` |
| `Gui/Impl/PreviewWidget.cpp` | 366 | 分段（1-120）+ 检索 | 预览编辑器 | 基因组变更→重建子基因组/预览数据；按时间预算步进；读取预览数据 | `:70-110,130-167,321-332` |
| `Gui/Impl/StatisticsWindow.cpp` | 1456 | 检索 | 统计 UI | LiveStatisticsService 时间线 vs 整个历史；谱系表/曲线/颜色分布 | `:105,388-720,990-1271` |
| `Gui/Impl/ImageToPatternDialog.cpp` | 52 | 检索 | 工具 | 图片转图案；`TODO: update pattern editor` | `:42-50` |
| `Apps/Alien/Main.cpp` | 95 | 全文 | 入口 | `-d`/`--no-interop`；注册 5 个 Facade Impl；启动与异常处理 | `:40-66` |
| `Apps/Alien-cli/SimulationRunner.cpp` | 149 | 分段（1-145） | CLI 运行器 | 自适应分块（100ms、4×）；实时输出；MCP 会话循环；周期上传 | `:23-35,55-113,116-145` |
| `Engine/Impl/Tests/IntegrationTestFramework.h` / `.cpp` | 59 / 104 | 全文 / 分段（1-90） | 测试基座 | 全局单 Facade 复用；按 worldSize 重建或 clear；能量汇总辅助；近似比较 | `h:17-59`, `cpp:17-53` |
| `Server/main.py` | 1977 | 检索（头 60 行+路由） | 云后端 | FastAPI+SQLAlchemy；Users/Resources/Likes/ActiveSimulatorCount；活跃计数与交接 | `:59-200,363-376,414-456` |

## B. 内建文档与发布说明（非源码，用于对照）

| 文件 | 行数 | 方式 | 要点 |
| --- | ---: | --- | --- |
| `README.md`（仓库根） | 318 | 全文 | 定位/亮点/安装/依赖/许可；“15 cell types”“millions of particles in real time”需与源码核对（已核对，见主报告 §12/§14） |
| `RELEASE-NOTES.md`（根） | ~700 | 分段（1-120）+ 检索 | 5.0.0-beta.0 到 beta.10 的大改：基因模型、神经网络、能量模型、渲染、互操作、性能、AMD；4.x 历史 |
| `AGENTS.md`（根） | 约 140 | 全文（系统注入） | 目录布局、构建/测试清单（EngineTests 约 150s 需 GPU）、代码风格、`external/vcpkg` 约束 |
| `resources/docs/watch-a-world.md` | 160 | 全文 | 典型世界对象数（157K/39K/259K/261K/214K/136K）；500 TPS 示例；控制台模式 |
| `resources/docs/evolution.md` | — | 检索 | 预置世界与长跑快照步数（134M 等）；外能池、变异随机性、参数层 |
| `resources/docs/files.md`、`format-reference.md`、`getting-started.md`、`energy.md`、`cell-types.md`、`generative-art.md` | — | 检索 | 文件类型/CLI/MCP、默认数值（能量、传感器、Digestor、攻击成本 250 等）、文档渲染支持范围 |
| `workspace/templates/*.md`（工作根） | — | 全文 | 任务书、报告/摘要模板（本报告结构依据） |

## C. 精读统计与未读说明

- **全文精读的核心源码文件（"全文"列）**：`Entities.cuh`、`SimulationData.cuh`、`SimulationData.cu`、`Array.cuh`、`ObjectGrid.cuh`、`EnergyParticleGrid.cuh`、`SolidGrid.cuh`、`OccupancyGrid.cuh`、`DensityGrid.cuh`、`WorldGeometry.cuh`、`Base.cuh`、`Constants.cuh`、`CudaNumberGenerator.cuh`、`ParameterCalculator.cuh`、`ObjectProcessor.cuh`、`ObjectConnectionProcessor.cuh`、`NeuronProcessor.cuh`、`CellProcessor.cuh`、`ConstructorProcessor.cuh`、`GeneGraphProcessor.cuh`、`SensorProcessor.cuh`、`AttackerProcessor.cuh`、`DigestorProcessor.cuh`、`EnergyProcessor.cuh`、`SpawningPointProcessor.cuh`、`FoodHelper.cuh`、`Genome.cuh`、`SimulationKernels.cu`、`SimulationKernelsService.cu`、`SimulationKernelsService.cuh`、`SimulationCudaFacade.cu`、`EngineWorker.cpp`、`GarbageCollectorKernelsService.cu`、`GarbageCollectorKernels.cu`、`GarbageCollectorKernels.cuh`、`KernelLaunchSettingsService.cu`、`CudaGeometryBuffers.cu`、`GeometryKernelsService.cu`、`SimulationParametersUpdateService.cu`、`StatisticsService.cu`、`KernelLauncher.cuh`、`ConstantMemory.cu`、`GeometryBuffers.h`、`StatisticsEntry.h`、`TemporalControlService.h`、`ArraySizesForGpuEntities.h`、`KernelLaunchSettings.h`、`InspectedEntityIds.h`、`EngineConstants.h`、`CellTypeConstants.h`、`NeuralNetWeight.h`、`StatisticsHistory.h`、`DataPointCollection.h`、`VersionParserService.cpp`、`McpToolsFacadeImpl.cpp`、`McpToolExecutor.cpp`、`McpServer.h`、`Apps/Alien/Main.cpp`、`IntegrationTestFramework.h` 等 —— **约 60 个文件标为全文**（其中短文件居多），覆盖引擎核心数据、物理、神经/构造/变异/感知/能量、调度与 GC、互操作、存档、MCP 与测试基座。
- **精读文件数（全文+分段）**：约 **85 个源码/文档文件**（不含仅 grep 的文件）。
- **未读或仅检索的部分**：
  - `Engine/Impl/DescConverterService.cpp`（1,791 行）只看了接口与调用点，未通读；
  - `Engine/Impl/Kernels/MutationProcessor.cuh` 的 `cellTypeProperties`/`geometry`/`customization`/`copyNodeSection`/`moveNodeSection`/`rollOutGene`/`compactGene` 具体实现（约 1,500 行）未逐行读；
  - `Engine/Impl/Kernels/ShapeGenerator.h` 758 行只读了前 140 行（Triangle 起）；
  - `Engine/Impl/Kernels/MuscleProcessor.cuh` 后半（330-727：crawling/direct movement 细节）未读；
  - `Engine/Impl/Kernels/MemoryProcessor.cuh` 140-228、`CommunicatorProcessor.cuh` 120-202 未读；
  - `Rendering/Impl/` 的光追 Step、着色器（81 个 `.h` 内嵌 GLSL）与 `RenderSteps.cpp` 未读；
  - `Gui/Impl/` 约 40 个窗口/控制器只检索（`AlienGui.cpp` 3,976 行未读）；
  - `Persister/Interface/SerializerService.cpp` 的 `loadSave` 各 Desc 字段（约 1,500 行）未逐行；
  - `source/Server/main.py` 其余路由、`tests/`、`source/Video/`、`source/ConsoleUi/`、`external/` 未读；
  - `installer/`、`workspace/` 脚本未读。
