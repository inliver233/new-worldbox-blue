# 23-thrive 精华提炼卡（ESSENCE）

> 每张卡五要素：**机制锚点**（真实路径:行号/符号）→ **设计洞察** → **可迁移模式/伪代码** → **边界与代价** → **对自研落点**。共 18 条，按“架构通用 → 生态/进化 → 性能 → 工程”排列。

---

### E01 固定步长逻辑 + 可变步长表现的“双时钟”
- **机制锚点**：`src/general/base_stage/WorldSimulation.cs:36`（`minimumTimeBetweenLogicUpdates = 1/60.0f`）、`183-214`（`ProcessLogic` 累积与截断）、`340-356`（`ProcessFrameLogic`）；`Constants.cs:20`（`SIMULATION_MAX_DELTA_TIME = 0.2f`）；`doc/architecture.md:108-120`。
- **设计洞察**：模拟的因果关系只由固定步长的逻辑 tick 推进；渲染帧只做颜色/着色器这类无状态表现。低帧率被截断并优雅变慢（而非让物理/生态积分爆炸）。
- **可迁移模式/伪代码**：
  ```
  acc += min(frameDelta, 0.2)
  while acc >= 1/60: tickLogic(1/60); acc -= 1/60
  tickPresentation(frameDelta)   // 只许读状态、不许改状态
  ```
- **边界与代价**：降到 5 FPS 时逻辑进入慢动作；需要把“每帧一次”的脏检查/表现插值放进 `ProcessFrameLogic`，否则视觉滞后；逻辑步内禁止调用渲染 API。
- **对自研落点**：沙盒模拟（WorldBox-like）用 20–30Hz 逻辑 tick 足矣；所有“玩法时间”（冷却、生长、AI 计时）用模拟时间，动画时间用真实时间。

### E02 模拟状态与场景节点单向分离（ECS 为源、Godot 节点为投影）
- **机制锚点**：`doc/architecture.md:27-31`（为何自研 ECS）、`146-176`；`src/microbe_stage/MicrobeVisualOnlySimulation.cs:12-14`；`ThriveWorld.cs:20-26`（Chunk 16384 字节、100 实体/块）；`SpatialAttachSystem`/`MicrobeVisualsSystem` 写 `Godot` 组件与节点。
- **设计洞察**：逻辑层只有值类型组件与系统；表现层是“读取状态后投影”的消费者。同一套物种定义因此可驱动完整模拟、仅视觉模拟和编辑器预览，无渲染也能跑逻辑（测试/头显/服务器）。
- **可迁移模式/伪代码**：`Component[Transform, Renderable, ...]` + `RenderSystem` 每帧把 ECS 数据写入节点池；逻辑系统从不读节点。
- **边界与代价**：出现“系统清单双份维护”（`MicrobeVisualOnlySimulation.cs:436-446` 的 TODO）；节点与实体的生命周期不同步需要显式清理；对简单游戏是过度设计。
- **对自研落点**：实体数 < 500 时可用对象池 + 渲染器；但只要想做“后台演化 / 加速快进 / 无头测试”，数据与表现分离是第一优先级。

### E03 属性声明式系统调度 + 代码生成的时间槽
- **机制锚点**：`src/tools/SystemToSchedule.cs:75-140` 与 `GenerateThreadedSystems.cs:40-160`（`[RunsAfter]`/`[RunsBefore]`/`[ReadsComponent]`/`[WritesToComponent]`/`[RunsOnMainThread]`/`[RuntimeCost]`/`[RunsWithCustomCode]`/`[RunsOnFrame]`）；产物 `src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37`（`SimpleBarrier(2)` 时间槽）、`675-702`（Before/Update/After 三元组）；`doc/architecture.md:120-144`。
- **设计洞察**：系统顺序、数据依赖、并行槽与线程安全约束都被写成可分析的数据，生成器负责求解与拆分，避免“代码顺序即依赖”的隐式耦合。
- **可迁移模式/伪代码**：为每个系统声明 `reads/writes/after/before`；工具拓扑排序 → 输出槽与 barrier；debug 模式下用声明校验运行时实际读写（`WorldSimulation` 的 `DebugGuardComponentWrites`）。
- **边界与代价**：需要代码生成器或运行时拓扑排序与可读错误；属性写错会在运行期（而非编译期）暴露；小项目维护生成器的成本可能高于收益。
- **对自研落点**：先做运行时拓扑排序 + 显式声明，等系统数 > 15 且需要并行时再代码生成。

### E04 更新期间禁止结构修改：CommandBuffer + 删除队列
- **机制锚点**：`src/general/base_stage/WorldSimulation.cs:711-740`（`Create` 在非生成/初始化时抛 `InvalidOperationException`）、`447-486`（`CommandBuffer` 池：`StartRecordingEntityCommands`/`FinishRecordingEntityCommands`/`ApplyRecordedCommands`）、`21-50`（`QueuedForDelete`、`UnsavedEntities`、`availableRecorders`/`nonEmptyRecorders`）。
- **设计洞察**：把“是否允许改结构”变成由世界状态强制的不变量，并用录制-回放（命令缓冲）统一处理系统产生的创建/删除请求，避免并行遍历时的迭代器失效与竞态。
- **可迁移模式/伪代码**：`world.BeginCommandBuffer(buf)` → 系统 `buf.Create(...)`、`buf.Remove(...)` → tick 末尾 `world.ApplyRecordedCommands()`；删除走 `DestroyEntity`/`QueuedForDelete` 在逻辑步末统一执行。
- **边界与代价**：多一层缓冲与延迟：同一 tick 内新建的实体不能立即被其他系统查询；`CommandBuffer` 必须及时 `Dispose`/归还池。
- **对自研落点**：即便不用 ECS，也应在“遍历集合”期间禁止增删，或统一在 tick 边界应用“变更列表”。

### E05 后台物理与可降级状态机（慢子系统不拖死主循环）
- **机制锚点**：`src/general/base_stage/WorldSimulationWithPhysics.cs:24-37`（`PhysicsEvaluationPeriod=1` 与 `PhysicsRecoveryInterval=90`）、`55-62`（5 档 `PhysicsSteppingState` 枚举）、`127-158`（`OnStartPhysicsRunIfTime` 与后台物理入口）、`211-284`（`RecordPhysicsPerformance`/`ApplyPhysicsSteppingState`）；`doc/architecture.md:225-233`。
- **设计洞察**：用“后台推进、主线程同步”的异步步进，加上 5 档自适应（评估 1s，恢复需 90s），在物理负载高时逐步少算物理，而不是让帧率崩溃。
- **可迁移模式/伪代码**：`state = Eval(elapsed)`：短评→正常→限流→跳过→恢复冷却；每逻辑步只把结果快照搬到主世界；关键逻辑不与物理强耦合。
- **边界与代价**：物理慢下来会让“碰撞/吞噬”短暂缺席，逻辑必须容忍异步结果；主线程仍要搬运结果；调试难度大。
- **对自研落点**：小规模项目最好让物理/碰撞成为逻辑的一部分（确定性、可回放）；若要引入昂贵服务（寻路、流体），照搬“评估-降级-恢复冷却”的模式。

### E06 表现节点与物理体的惰性创建 + 标记-清扫回收
- **机制锚点**：`src/engine/common_systems/PhysicsBodyCreationSystem.cs:21-42`（`[RunsOnMainThread]`、`[RuntimeCost(2)]`、“不并行”注释）、`64-150`（`BeforeUpdate` 清标记、`Update` 按需创建/改形状、`AfterUpdate` 删除未标记 body）；`src/engine/common_systems/SpatialAttachSystem.cs:25-100`（`GraphicalInstance` 挂树与 `AfterUpdate` 回收）；`WorldSimulationWithPhysics.cs:55-62`（`CreatedBodies` 管理与 `DestroyBody`）。
- **设计洞察**：逻辑层只写“想要什么”（`PhysicsShapeHolder.Shape`、`SpatialInstance.GraphicalInstance`），真正的 Jolt body 与场景节点由专门的主线程系统在有数据时懒创建、在不再出现时按标记清扫回收；逻辑系统不需要手动释放资源，也不会在实体销毁后留下悬挂句柄。
- **可迁移模式/伪代码**：`BeforeUpdate: all.Marked=false; Update: if (shape != null && body == null) body = Create(...); body.Marked=true; AfterUpdate: free all !Marked`。
- **边界与代价**：创建都在主线程且没有内建限流（`PhysicsBodyCreationSystem` 不并行），大批量生成的成本只能靠上游（`SpawnSystem` 每帧 1 个）约束；新逻辑系统若在本 tick 依赖刚写入的 body，须排在创建系统之后。
- **对自研落点**：任何“昂贵外部对象”（渲染节点、碰撞体、寻路代理、音频源）都用这种“数据标记 + 主线程懒创建 + 清扫”模式，并在生成端限速。

### E07 Miche 生态位树：把“生态位”写成可插入的竞争树
- **机制锚点**：`src/auto-evo/Miche.cs:28-53`（`Pressure/Children/Parent/Occupant`、`locked/Readonly`）、`213-309`（`InsertSpecies`：`Score<=0` 剪枝、叶空占据、累加相对分 `>0` 替换）、`311-329`（`DeepCopy` 并发只读副本）、`388-406`（`InsertWorkingMemory` 复用字典）；`src/auto-evo/selection_pressure/SelectionPressure.cs:50-73`（`WeightedComparedScores`）。
- **设计洞察**：不用线性适应度，而是让物种沿“生存硬约束 → 资源利用 → 捕食/内共生”的路径逐步证明自己能在某个生态位取代现任；每个节点是一个可替换的“竞争关卡”。
- **可迁移模式/伪代码**：
  ```
  WeightedComparedScores(new, old, w=1):
    if new <= 0: return -1
    if old == 0: return w
    return (new/old)*w if new > old else -(old/new)*w
  ```
- **边界与代价**：插入顺序影响结果（依赖物种迭代/并发顺序）；`Miche.GetHashCode` 包含可变 `Occupant`（`Miche.cs:370` TODO）导致不能当字典键；权重调参不直觉。
- **对自研落点**：生态位数量少、资源种类有限的 2D 沙盒可直接用“资源-环境-天敌”三层树；每层权重体现“活下来 > 吃得好”。

### E08 选择压力评分 = 多因子乘积 + 边际递减 + 同源玩法参数
- **机制锚点**：`src/auto-evo/selection_pressure/CompoundCloudPressure.cs:103-179`（`speed^0.6`、`(pow(storage+1,0.8)-1)/0.8`、昼夜活动修正、`activityScore`/`focusScore`、化学感受器、被动比例 0.1、侵略/恐惧/机会主义惩罚、ATP 维持约束）；`165-176`（`min(compoundATP/TotalConsumption,1)`）；`Constants.cs:1498-1502`（行为上限 400）、`1603`（2400）。
- **设计洞察**：适应度是“乘法式的短板模型”：任何一项为 0 或过低都拉垮总分，且各项与真实玩法数值同源（AI 行为、代谢 ATP 产能直接进公式），因此选择结果和玩家体感一致。
- **可迁移模式/伪代码**：`score = base(speed, capacity); score *= behaviorFactor; score *= min(ATP/need, 1)`。
- **边界与代价**：参数多、难调；单位/量纲不一致时乘性容易过度放大；缓存键必须包含全部输入（`SimulationCache.cs:147-177` 的哈希键）。
- **对自研落点**：从 3 个因子开始（速度/体量、能量收支、环境容忍）；用“同源参数”原则保证模拟与玩家看到的数值一致。

### E09 定向突变策略挂在选择压力上 + 预算/剪枝
- **机制锚点**：`SelectionPressure.cs:14-22`（`Mutations` 列表）；`CompoundCloudPressure.cs:25-45`（=204 行内定义新增器官/行为 ±150/膜等策略）；`ChunkCompoundPressure.cs:27-53`；`ModifyExistingSpecies.cs:30`（`TotalMutationsToTry=20`）、`183-218`（MP 预算、去重打乱限制）、`361-400`（`PruneMutations` 按压力栈剪枝）、`254-320`（`FinalApply` 人口 >5 才成种）；`Constants.cs:1331`（100 MP）、`1487-1488`（50/25 上限）、`1661`（递归 3）。
- **设计洞察**：进化搜索不靠盲随机，而是“谁需要变，谁提供变异策略”；再用小预算（20 个突变/物种/代）、逐级剪枝和人口门槛防止搜索爆炸与无用物种。
- **可迁移模式/伪代码**：`for pressure in path(root→leaf): for mut in pressure.Mutations: generate variants ≤ budget; prune by pressure stack; keep top K`。
- **边界与代价**：突变策略与评分函数强耦合（改评分要同步改策略）；“20 个突变/代”使稀有创新需要多代才出现；多细胞化等结构性变化要靠专门钩子（`ModifyExistingSpecies.cs:671-710`）。
- **对自研落点**：把“可演化性状”注册成（触发条件, 变异函数, 代价），每代只跑少量候选。

### E10 能量守恒式人口模型：可用能量 ÷ 单个体成本
- **机制锚点**：`MichePopulation.cs:15-48`（`Simulate`）、`88-189`（`CalculateLeafSpeciesScores`：路径相对分累加、`StrictNicheCompetition` 平方）、`207-234`（`AccumulateLeafEnergy`：按分占比分叶能量）、`399-447`（`WritePatchPopulationResults`：`newPop = energy/cost`；无叶占位的非玩家清零；`<5` 清零）；`CompoundCloudPressure.cs:181-189`（`GetEnergy = Density*Amount*2400`）；`ChunkCompoundPressure.cs:130-148`（`Amount^0.01*Density*9e7`）。
- **设计洞察**：物种人口不是“繁殖率积分”，而是生态位能量的分配结果——有上限、有竞争、有灭绝阈值，天然给出“生产力变化 → 人口变化”的因果链。
- **可迁移模式/伪代码**：见上；成本 = 静止维持消耗 + 运动消耗 × 活动度/最大活动度。
- **边界与代价**：`StrictNicheCompetition` 平方使优势物种赢家通吃（`MichePopulation.cs:362-364`）；能量用 `float` 精度风险（第 273-275 行注释）；`CalculatePopulation` 未设种子（`CalculatePopulation.cs:67-69` TODO）导致不可复现。
- **对自研落点**：哪怕不用 Miche，也可用“地块产能 → 按适应度份额 → 人口 = 能量/成本”的三步模型。

### E11 环境是数据 + 定时效果；每代重新生成生态位树
- **机制锚点**：`src/general/world_effects/IWorldEffect.cs:6-24`（只有 `OnRegisterToWorld` 与 `OnTimePassed`，且继承 `IArchivable`）；`TimedWorldOperations.cs:46-92`（`OnTimePassed` 顺序调用 + `RegisterEffect` 的 `last` 插入）；`GameWorld.cs:73-108`（注册顺序：光合→火山→氨→氮→6 个 patch 事件→patch events manager 最后→H2S 消耗→扩散→铁氧化→海雪→还原葡萄糖）；`GameWorld.cs:534-540`（`OnTimePassed` 只在编辑器时间跳跃/探索工具时调用）；`PhotosynthesisProductionEffect.cs:48-144`；`CompoundDiffusionEffect.cs:52-205`；`PatchEventsManager.cs:54-94`；`DayNightCycle.cs:78-82`, `149-155`, `167-170`（每帧 `Process`）；`GenerateMiche.cs:95-256`（按 patch 资源条件挂分支）。
- **设计洞察**：世代级规则是可插拔的 `IWorldEffect` 列表，只在“5000 万年”时间跳跃时按固定顺序各跑一次；实时变化（昼夜光照）交给每帧的 `DayNightCycle` + `UpdateGlobalLightLevels`。环境变化不直接改 Miche 树，Auto-Evo 每代重建才“看到”新环境。
- **可迁移模式/伪代码**：`onTimeJump(elapsed): foreach effect in order: effect.OnTimePassed(elapsed, total)`；环境以基准字典 + 派生（current/average/min/max）表达（`BiomeConditions.cs:16-115`）。
- **边界与代价**：`TimedEffects` 注册顺序敏感（patch events manager 必须最后，`GameWorld.cs:84` 注释）；效果内部就是遍历所有 Patch 的全量扫描（只在时间跳跃时发生，所以规模变大后每次进入编辑器会更慢）；新效果必须实现 `IArchivable` 显式写读自身状态（`PatchEventsManager.cs:34-55`）。
- **对自研落点**：用“每日/每季”调度器驱动季节、灾害、资源再生；每个效果声明读写哪些数据，便于调度与分析。

### E12 世代级时间跳跃 + 编辑器作为“回合边界”
- **机制锚点**：`EditorBase.cs:896`（`OnEditorReady`）、`1029-1031`、`1071`、`1175-1186`；`Constants.cs:1692`（`EDITOR_TIME_JUMP_MILLION_YEARS = 50`）；`AutoEvoRun.cs` 的 `GatherInfo`（每 Patch `GenerateMiche`）与 `RunResults.ApplyResults`；`GameWorld.cs:390-404`（`GenerationHistory`）。
- **设计洞察**：把“一代 = 进入编辑器一次 = 5000 万年”作为显式回合：时间推进、Auto-Evo 结果收束、玩家编辑、下一轮后台 run，各阶段职责清晰。
- **可迁移模式/伪代码**：`EnterEditor → elapse(timeJump) → ensure Run finished → ApplyResults → edit → ExitEditor → start new Run`。
- **边界与代价**：局内（两编辑器之间）发生的种群变化需要 `ExternalEffects` 暂存，且有 `EnsureIsNotExtinct` 等补丁；编辑器预测需要额外 run（`EditorAutoEvoPrediction`，0.95s 防抖）。
- **对自研落点**：用“回合/纪元推进”作为自动演化的触发点；把玩家操作当作一种外部效果，而不是直接改模拟结果。

### E13 双账本 + 外部效果：局内即时反馈与长期进化解耦
- **机制锚点**：`Patch.cs:431-460`（`gameplayPopulations`）；`GameWorld.cs:642-682`（`AlterSpeciesPopulation` 只改 gameplay 数值）；`AutoEvoRun.cs:91-94`（“Species may not be messed with while running”）、`336-379`（`CalculateAndApplyFinalExternalEffectSizes`）、`772-809`（`ApplyExternalEffects`）；`RunResults.cs:505` 附近（`DiscardGameplayPopulations`）。
- **设计洞察**：局内（玩家/微生物死亡、繁殖）与 Auto-Evo 使用的“模拟人口”分两本账，外部变化在结果应用时折算回模拟人口；续作在一代内可立即看到种群反馈，又不干扰后台计算的稳定性。
- **可迁移模式/伪代码**：`patch.gameplayPopulations[sp] += delta`（即时）；`autoEvoRun.ExternalEffects.Add(...)`；`ApplyResults` 时把 gameplay 覆盖层合并并丢弃。
- **边界与代价**：折算系数与“何时丢弃”需要小心（`RunResults.cs:505` 附近）；玩家物种无结果时也要保留（`AutoEvoRun.cs:788-796`）。
- **对自研落点**：模拟人口与“展示/即时变动人口”分开存；对玩家行为给一个统计窗口再合并。

### E14 云网格：扩散 + 平流 + 原子吸收 + SIMD/纹理回写
- **机制锚点**：`CompoundCloudPlane.cs:41-66`（`Vector4 Density/OldDensity`、3×3 分块、`FrozenDictionary` 81 邻域）、`916-981`（AVX2 五点扩散）、`1156-1316`（平流+SSE2 压字节纹理）、`469-540`（`Interlocked.CompareExchange` 原子吸收）、`336-367`（`GetTotalMass`/`DistributeMass`）；`Constants.cs:180-192`, `741`；`FluidCurrentsSystem.cs:20-28`, `138-162`（CPU/Shader 公式同步）。
- **设计洞察**：化合物场是二维网格（每格 4 化合物），每 tick 做显式扩散与速度场平流，吸收用 CAS 避免并发丢失；数据经过 8 位纹理只是为了显示，模拟精度保留在 CPU。
- **可迁移模式/伪代码**：`new = old + D*dt*laplacian(old)`；`advect: sample(pos - v*dt)`；`absorb: take = density*(1 - 0.5^(dt/halfLife))`。
- **边界与代价**：显式扩散系数受稳定性条件（D*dt 上限）限制；8 位纹理量化会把低密度截成 0；`Task.WaitAll` 在低帧率可能出现（`CompoundCloudSystem.cs:462-496`）；内存 300×300×4×2×float ≈ 2.9MB/平面。
- **对自研落点**：资源网格用“扩散率 + 半衰期 + 边界”三参数即可；不要一上来就 SIMD。

### E15 性能：零分配约定 + 缓存 + 基准
- **机制锚点**：`doc/style_guide.md:445-475`；`MicrobeReproductionSystem.cs:57-61`（`ThreadLocal` 工作集）、`396-399`（手写循环替代枚举器注释）；`MichePopulation.cs:452-460`（`WorkingMemory`）；`Miche.cs:388-406`（`InsertWorkingMemory`）；`SimulationCache.cs:147-177`（`CollectionsMarshal` + ulong 键）；`CompoundCloudPlane.cs:53-66`（`FrozenDictionary` 邻域，注释引用基准）；`src/benchmark/microbe/MicrobeBenchmark.cs:19-44`（150 细胞/10 物种、2500 上限、60FPS 目标）；`test/code_benchmarks/`（`FrozenDictionaryBenchmark`、`ComparerBenchmark`）。
- **设计洞察**：高频路径零分配（复用列表/字典、`ThreadLocal` 临时容器）、热点数据哈希/冻结缓存、用基准把性能目标写成代码。
- **可迁移模式/伪代码**：每系统持有可复用工作集；在关键阵列上做 micro-benchmark；基准有明确阈值（FPS/实体数）。
- **边界与代价**：`SimulationCache` 的 `ulong` 键脆弱（加维度必须改哈希）；工作集若被重入则出错（并行查询必须配 ThreadLocal）；基准覆盖不到全部路径。
- **对自研落点**：先写一个“1000 实体、N 系统”的基准与目标；避免在每 tick 分配 `List`/闭包；热路径用结构体数组。

### E16 显式存档：对象自述版本 + 引用重映射 + 瞬态重建
- **机制锚点**：`doc/saving_system.md:16-160`（`IArchivable` 显式写/读、`SERIALIZATION_VERSION`、`CanBeReferencedInArchive`、`ReportObjectConstructorDone`）；`ThriveArchiveManager.cs:20-40`, `83-99`；`EntityWorldSerializers.cs:27-120`（按 archetype/chunk 写、跳过未保存实体、`(Id,WorldId,Version)` → `OldToNewEntityMapping`）；`Save.cs:24`, `254-292`；`TarHelper.cs:9-27`（PaxTarEntry）；`MicrobeWorldSimulation.cs:135-185`（<2/<3 升级）；`Patch.cs:196-250`；`CompoundBag.cs:15-16`、`CellProperties.cs:84-93`、`OrganelleContainer.cs:19-58`（瞬态不存、加载重建）。
- **设计洞察**：不依赖反射的“所有字段自动存”，而是每个类显式写读并带版本，升级既在全局 `SaveUpgrader` 也在对象自己的版本分支里；ECS 实体用带版本句柄引用并在读档时重映射。
- **可迁移模式/伪代码**：`WriteToArchive: 写已知字段 + 版本`；`Read: 校验版本 → 若旧版本补默认 → 读字段 → ReportObjectConstructorDone`；读档后跑 `RebuildTransientSystems`。
- **边界与代价**：每加字段都要改 Write/Read（易漏）；存档容器三件套（info/二进制/截图）是为了读档菜单；瞬态重建遗漏会导致黑屏/无形状。
- **对自研落点**：用 schema 版本化 JSON/二进制 + 迁移函数；实体引用一律用稳定 ID；把“运行时缓存”标为 `[Transient]` 并集中重建。

### E17 数据驱动注册表 + 启动校验
- **机制锚点**：`SimulationParameters.cs:101-109`（`_Ready` 在 Mod 前加载）、`130-180`（各表加载）；`OrganelleDefinition.cs:563-700`（`Check` 校验规则）、`714`（`Resolve`）；`Compound.cs:16-60`（`ushort` 枚举与 Mod 预留区间 8097–65535）；`bio_processes.json`、`compounds.json`、`organelles.json`、`biomes.json`、`auto-evo_parameters.json`。
- **设计洞察**：单位、过程、器官、生物群系、环境事件等都是数据；启动时逐个 `Check`（名字唯一、Hex 从原点开始、引用存在、默认升级唯一）。新内容 = 改 JSON，而不是改系统。
- **可迁移模式/伪代码**：`load("organelles.json") → dict<string, OrganelleDefinition> → foreach check(name, def)`；数值常量集中在 `Constants.cs` 并记录单位。
- **边界与代价**：`Check` 失败通常只打日志；不是热重载（要重启）；`Compound` 是紧凑枚举，新化合物类型必须改代码；JSON 体积大（`biomes.json` ~193KB）且手工编辑易错。
- **对自研落点**：先用 YAML/JSON + 启动校验；稳定后再做编辑器工具，不要过早做热重载。

### E18 双测试栈：xUnit 纯算法 + gdUnit4 引擎内集成（含测试世界与基准）
- **机制锚点**：`doc/testing.md:12-21`（xUnit 用于无引擎依赖代码，gdUnit4 用于需场景/注册表/native 的测试）；`test/code_tests/`（22 个文件，XUnit）；`test/*.tests/`（44 个文件，gdUnit4）；`test/utils/TestWorldSimulation.cs`；`src/benchmark/microbe/MicrobeBenchmark.cs`、`CloudBenchmark`；`test/code_benchmarks/`。
- **设计洞察**：把可测性分层：纯算法（Hex 数学、存档序列化、工具类）用毫秒级 xUnit；涉及 `SimulationParameters`/Godot/native 的 Auto-Evo、代谢、云放 gdUnit4。测试模拟器让“几十 tick 后还剩多少实体”这类集成断言可写。
- **可迁移模式/伪代码**：`[Test] class CsvParserTests`；`[SceneTree] class MichelePopulationTests`（见 `test/auto_evo.tests/MichePopulationTests.cs`）；`TestWorldSimulation.CreateTestMicrobe()`。
- **边界与代价**：gdUnit4 测试依赖 Godot 运行时与数据文件、启动慢；Auto-Evo 的不确定性让断言需要放宽（存在性/范围）；无头 CI 需配置。
- **对自研落点**：把核心模拟做成不依赖引擎的库（最可测）；引擎层用少量集成测试覆盖“组件装配/存档往返”；尽早加基准。

---

**速用索引**：架构 E01–E06；Auto-Evo/生态 E07–E13；性能与表现 E14–E15；数据与工程 E16–E18。
