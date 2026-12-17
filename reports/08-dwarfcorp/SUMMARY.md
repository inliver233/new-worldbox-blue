# 08-dwarfcorp 精炼摘要

- 项目：DwarfCorp | 来源：https://github.com/Blecki/dwarfcorp | commit：`45a1c39`（2020-07-04） | 许可证：Modified MIT（源码可改，贴图/模型/音频为专有内容）
- 技术栈：C# + XNA 4.0 / FNA 双构建；Newtonsoft.Json；LibNoise；自研 GUI 与 YarnSpinner 对话；Steamworks | 规模：仓库 2364 文件，主工程 915 个 `.cs` 约 11.6 万行（102 目录），内容 424 个规则 JSON
- 架构范式：OOP + 组件组合树（`GameComponent`/`ComponentManager`）+ 协程行为树（`Act`）+ 全局任务队列 + 数据驱动 `Library` + 多线程服务（非 ECS）
- 一句话定位：受 Dwarf Fortress 与 Minecraft 启发的 3D 体素矮人殖民地经营游戏：挖掘、建造房间、库存/交易、带职业/等级/工资/想法/需求的矮人员工与事件化世界
- 成熟度：已发售、源码开放、停止活跃开发（最后提交 2020-07；全仓 TODO 约 207 处，新旧网格器并存、部分半成品重构）

## 五大精华
1. **Task + Act 两级 AI**：`Task` 只做全局可比较的"该做/谁做/代价/可行性/完成判定"（`TaskManagement/Task.cs:9-55`；`TaskManager.cs:63-99, 186-313`），`Act` 用 C# 迭代器实现协程行为树（`Act.cs:20-70`；`Select.cs:37-59`），`CreatureAI.ChangeTask` 负责从任务生成行为树（`CreatureAI.cs:673-693`），等待寻路/电梯/动画零成本。
2. **体素 SoA + 缓存句柄 + 切片网格缓存**：16³ 区块每体素 5 字节位打包（`VoxelData.cs:12-41`；`VoxelConstants.cs:10-76`）；`VoxelHandle` 内联坐标缓存（`VoxelHandle.cs:26-72`）；`OnTypeSet` 统一处理草/贴花/阳光/探索/事件（`:387-456`）；失效只到 y 切片与邻块边界（`:463-507`），`SliceCache[16]` 复用（`VoxelListPrimitive.cs:183-242`）。
3. **体素图加权 A* 服务**：能力表 `Actions[MoveType]{CanMove,Cost,Speed}` 生成 3×3×3 邻接（`CreatureMovement.cs:23-185, 321-421`）；`f=g'+w*(h+非载具100)`（`AStarPlanner.cs:343, 713-719`）；`MaxExpansions=10000`、可取消、`PlanService` 2 线程池（`PlanService.cs:73-109`）；Dig 邻接已注释，挖掘只作任务。
4. **可解释心情链与现金流**：五需求阈值（`CreatureStats-Status.cs:13-67`）；`Happiness=50+ΣThought`（`DwarfThoughts.cs:58-66`）；欠薪/朋友死亡→罢工→4 小时离职（`DwarfAI.cs:458-528, 609-622`；`WorldManager-Employees.cs:97-120`）。
5. **难度预算事件导演与名称主键存档**：`Scheduler` 用 `CurrentDifficulty/TargetDifficulty/预报衰减/冷却` 排事件（`Scheduler.cs:10-148`）；内容为 JSON 目录、mod 优先覆盖（`AssetManager.cs:55-62, 207-218`）；区块存档存 5 字节数组 + ID→名映射表按名重映射（`ChunkFile.cs:17-97`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 任务-行为两层与协程行为树：全局分配与单个体执行解耦（`TaskManagement/Task.cs:9-55`；`Act.cs:20-70`；`CreatureAI.cs:673-693`）
- [Must] 体素/地块 SoA + 位域 + 脏切片缓存 + 空层计数跳过（`VoxelData.cs:12-41`；`VoxelHandle.cs:463-507`；`ChunkUpdate.cs:32-35`）
- [Must] 能力表驱动的异步可取消加权 A* 与目标区域抽象（`CreatureMovement.cs:321-421`；`AStarPlanner.cs:168-360`；`PlanService.cs:73-109`）
- [Must] JSON 内容库 + 名称主键 + 覆盖顺序 + 按名重映射存档（`FileUtils-LoadJson.cs:62-84`；`AssetManager.cs:55-62`；`ChunkFile.cs:54-97`）
- [Should] 难度预算事件导演（`Scheduler.cs:10-148`）；需求/Thought 可解释心情（`CreatureStats-Status.cs:13-67`；`DwarfThoughts.cs:58-66`）

## 避坑与不要照抄 Top 3
- **后台线程直接创建/销毁 GPU 网格**（`ChunkManager.cs:178`；`VoxelChunk.cs:105-127`）：仅靠 `PrimitiveMutex`；工作线程应只产 CPU 顶点数组、主线程上传。
- **`catch (Exception) { }` 静默吞更新系统异常**（`WorldManager.cs:225-232`）+ **`WorldTime.Update` 用 `ElapsedGameTime.Milliseconds`**（`WorldTime.cs:71`）+ **任务以 `Name` 当 ID**（`TaskManager.cs:33`；`Task.cs:27-30`）。
- **静态全局（`Library`/`GameSettings.Current`/`EntityFactory.World`）与 `TypeNameHandling.Auto` 存档**（`EntityFactory.cs:31-32`；`FileUtils-SaveJson.cs:47-69`）：不可多实例、难单测、有反序列化风险；另有 `CreatureAI.Chat` 三元条件写反（`:787`）、旧/新网格器双轨（`Debugger.cs:37`）、逐体素扫 Designation（`VoxelListPrimitive.cs:334-335`）。

## 独特亮点（其他项目没有的）
- 3D 体素世界的 2.5D 切片视图：裁剪平面 + 幽灵半透明 + 逐层去雾（`WorldRenderer.cs:336-345, 389-408, 591-612`）；GPU 选择缓冲拾取（`:327-364`）。
- 物理层自带 SAT 最小平移向量、低速休眠与"梯度脱困"后备（`Physics.cs:150-240, 338-433, 443-539`），是体素角色控制器的一套完整手写样板。
- 事件"难度预算"：负难度和平事件为后续危机充值（`Scheduler.cs:31-47, 49-63`）。
- 草边缘（fringe）+ 四边翻转 AO 的纯 CPU 体素质感管线（`VoxelListPrimitive.cs:449-459, 660-842`）。
- 电梯队列长度计入寻路代价（`CreatureMovement.cs:571`）；员工监管上限 `Σ管理岗智力+4`（`WorldManager-Employees.cs:87-95`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 用"宏观场（高程/气候/文明）+ 微观地块"两层生成，宏观层用低成本图像算法；种子统一驱动两层以便分享/回放。
- 小人 AI 用 Task（分桶+代价）与协程行为树；大规模寻路换流场/分层；概率事件用 dt/周期 tick 而非按帧掷骰。
- 数据定义内容、名称做稳定 ID、显式注册表存对象图；兼容旧档靠名称重映射而非数字 ID。
- 心情/社会用可读 Thought 列表 + 阈值事件；国家层可借"预算导演"统一调度危机与机遇。
- 表现层"一份数据多视图"（地形/政治/地下层）；网格重建放主线程分帧，GPU 资源绝不跨线程。

## 局限与未验证项
- 未编译/未运行；所有运行时后果为源码级判断，标 `[推断]` 处为结构分析。未精读：`Gui/`、`Sound/`、`World/Rail/`、`Gambling/`、`YarnSpinner/`、大量 `Entities/` 与 `LeafActs/CompoundActs` 细节、`GenerateRuins/GenerateSurfaceLife` 等；这些不影响主架构结论，但具体规则数值未核实。
- `WorldTime.Update` 的 `.Milliseconds`、`CreatureAI.Chat:787` 条件写反、`ChunkFile.Remap` 缺失类型落点、`VoxelType.ID` 跨平台顺序等为静态分析结论；`FNA/` 子模块未拉取。详见 `READING_LOG.md` 末尾与 `APPENDIX.md` §G。

## 关键源码路径
- `DwarfCorp/World/WorldManager.cs:190-343` — 每帧世界更新顺序
- `DwarfCorp/World/Voxels/VoxelHandle.cs:26-72, 387-507` — 缓存句柄、写入副作用与切片失效
- `DwarfCorp/World/Voxels/ChunkManager.cs:147-271` — 重建线程、可见 LRU、体素变化事件
- `DwarfCorp/World/Water/WaterManager.cs:142-270` — 0–8 液面液体 CA
- `DwarfCorp/World/Overworld/OverworldGenerator.cs:158-283, 365-419` — 宏观生成与侵蚀
- `DwarfCorp/Components/AI/DwarfAI.cs:335-549` — 矮人 AI 主循环
- `DwarfCorp/TaskManagement/TaskManager.cs:63-99, 186-313` — 任务选择与分配
- `DwarfCorp/Tools/Planning/AStarPlanner.cs:168-360` — 加权可取消 A*
- `DwarfCorp/World/Events/Scheduler.cs:10-148` — 难度预算事件导演
- `DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97` — 区块存档按名重映射
- `DwarfCorp/World/WorldRenderer.cs:283-490` — 渲染管线/选择缓冲/切片
- `DwarfCorp/World/Overworld/OverworldMap.cs:10-18, 63-101` — 宏观噪声参数、高度查表与侵蚀合成公式
- `DwarfCorp/Components/AI/CreatureMovement.cs:321-421, 423-880` — 能力表驱动的移动邻接与"跳/爬/飞/电梯"规则
- `DwarfCorp/Components/Physics/Physics.cs:109-297, 338-433` — 固定子步物理、休眠与碰撞

## 置信度与推荐精读指数
- 置信度：高（约 55 个核心文件全文/分段精读，关键结论均带 `路径:行号`；未运行验证，推断处已标注） | 精读指数：★★★★（3D 体素殖民地模拟的少见完整开源样本，架构与反例都很有价值） | 原文报告：`reports/08-dwarfcorp/REPORT.md`（约 17,659 中文字符；另见 `ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/` 5 篇 Agent Note）
