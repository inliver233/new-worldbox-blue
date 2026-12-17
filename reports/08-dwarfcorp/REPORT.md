# 08-dwarfcorp 深度调研报告：DwarfCorp

## 0. 元信息与仓库速览

- 项目 / 仓库 URL：DwarfCorp（Completely Fair Games）| https://github.com/Blecki/dwarfcorp | 本地路径：`repos/08-dwarfcorp`
- commit：`45a1c39663fce226ea4b4b868f0a43a0570c877a`（`2020-07-04T16:27:21-04:00`，提交信息 "Fix bug in colony screen"）
- 规模：仓库共 2364 个文件（.cs 1058、.json 430、.png 300、.wav 291 等）。其中可读主工程 `DwarfCorp/` 下有 915 个 `.cs`，约 116,108 行，102 个目录；`LibNoise/` 为噪声库 fork，44 个 `.cs`；`DwarfCorpContent/` 有 1112 个文件，其中 JSON 424 个（实体动画、世界规则、文本等）。`FNA/` 为子模块未拉取，本次忽略。
- 许可证：Modified MIT（`LICENSE.txt:1`、`README.md` 末尾 "Licensing" 节）——源码可改可分发，但贴图、模型、音效、音乐等 game content 保留专有权利，不能随 fork 再分发；JSON/XML 规则文件被作者视为"源代码"。
- 维护状态：最后提交 2020-07-04；README 表明是 2012 年以 XNA 起步、后在 Steam/itch.io 销售的商业单机游戏源码，仓库内仍保留大量 "Todo"（全仓 `.cs` 中 `TODO|Todo|FIXME|HACK` 共约 207 处），属"已发售、源码开放、停止活跃开发但可编译"的状态。
- 技术栈：C# + XNA 4.0 / FNA 双构建（`DwarfCorp/DwarfCorpXNA.csproj`、`DwarfCorp/DwarfCorpFNA.csproj`），Newtonsoft.Json，LibNoise（3D Perlin 等），自研 GUI 库（Gum 输入映射），Steamworks（SteamUGC/创意工坊）。
- 一句话定位：受 Dwarf Fortress 与 Minecraft 启发的 3D 体素殖民地经营/策略游戏——玩家经营一家"矮人公司"，在 16×16×16 体素区块构成的地下世界挖掘、建造房间、储存与交易资源、管理带职业/等级/工资/心情/需求的矮人员工，并对抗怪物与土著派系。

## 1. 项目定位与架构总览

### 1.1 顶层模块与目录职责

| 目录 | 规模（.cs/行） | 职责 |
| --- | --- | --- |
| `DwarfCorp/`（根） | 14 / 2158 | `DwarfGame.cs`（XNA Game 子类，主循环）、`Program.cs`/`FNAProgram.cs`（入口）、`GameSettings.cs`（全局可调参数）、`Debugger.cs`（调试开关） |
| `DwarfCorp/GameStates/` | 89 / 15856 | 状态机与各屏幕：`Play/`（游戏内状态、GUI、输入、渲染）、`WorldGeneration/`（Overworld 预览与出征编辑器）、`FrontEnd/`（主菜单、读档、选项）、`Screensaver/Terrain2D.cs`、`YarnSpinner/`（对话） |
| `DwarfCorp/World/` | 192 / 22537 | 世界本体：`Voxels/`（区块、体素、网格构建、渲染）、`ChunkGeneration/`（区块生成）、`Water/`（流体）、`Weather/`、`Zones/`（畜栏/仓库/墓地/飞艇港）、`Designations/`（挖掘/砍伐等标记）、`Economy/`（公司、交易、工资、资源库存、派系）、`Overworld/`（宏观大地图与文明）、`Events/`（定时随机事件）、`Overworld` 与 `Rail/`、`LanguageGenerator/`、`Gambling/`（掷骰小游戏） |
| `DwarfCorp/Components/` | 88 / 10486 | 组件化实体：`GameComponent.cs` 基类、`Systems/ComponentManager.cs` 与渲染器、`AI/`（CreatureAI、DwarfAI、CreatureMovement、CreatureStats、传感器、状态效果）、`Physics/`（AABB 物理、可燃物）、`Graphics/`（精灵、动画、分层矮人外观）、`GUI/` |
| `DwarfCorp/Entities/` | 116 / 10617 | 具体实体：`EntityFactory.cs`（工厂与 mod 钩子）、`Dwarves/`（Dwarf、NonPlayerDwarf）、`Animals/`、`Monsters/`、`Plants/`、`Fixtures/`（门、灯、桌椅）、`Elevators/`、`Steam/`、`Traps/`、`Projectiles/` |
| `DwarfCorp/TaskManagement/` | 94 / 9596 | `Task.cs`/`TaskManager.cs`（任务分配）、`Act.cs`（协程行为树）、`ControlFlow/`（Select/Sequence/Parallel/Repeat/WhileLoop/Wait 等）、`LeafActs/`（PlanAct、FollowPathAct、DigAct、AttackAct…）、`CompoundActs/`、`Tasks/`（KillVoxelTask、CraftResourceTask、SatisfyHungerTask…）、`Blackboard.cs` |
| `DwarfCorp/Tools/` | 33 / 7653 | 数学与噪声封装、`Planning/AStarPlanner.cs` 与 `PlanService.cs`、`ServiceArchitecture/Service.cs`、`Datastructures/OctTree.cs`、`SparseVoxelTree`、`Timer.cs`（含 `DwarfTime`）、`HungarianAlgorithm.cs`、`PerformanceMonitor.cs` |
| `DwarfCorp/Graphics/` | 60 / 10500 | `Instancing/`（实例化渲染）、`Shaders/`、`Primitives/`、`Particles`、`Drawing/Drawer3D`/`Drawer2D`、`SelectionBuffer`、`Cameras/OrbitCamera` |
| `DwarfCorp/Gui/`、`DwarfCorp/Player/` | 96 / 12429，66 / 7632 | 自研 UI 控件与工具；玩家输入、工具（挖掘/建造/放置对象/神圣模式）、`VoxelSelector`、合成 |
| `DwarfCorp/Library/` | 13 / 1131 | 从 JSON 加载的内容库（体素、生物群系、资源、职业、种族、物种、配方、事件、难度、装备、房间等），全部为 `Library` 静态分部类 |
| `DwarfCorp/AssetManagement/` | 26 / 3329 | `AssetManager.cs`、`ModCompiler.cs`、`GameSave/`（SaveGame、ChunkFile）、JSON 序列化设置、纹理/模型加载 |

### 1.2 依赖方向与入口

- 入口 `DwarfCorp/Program.cs` / `FNAProgram.cs` 创建 `DwarfGame`（`DwarfGame.cs:198` 的 `Initialize` 与 `LoadContent`）；`DwarfGame.Update` 每帧驱动 `GameStateManager.Update(DwarfTime.LastTime)`（`DwarfGame.cs:310`），渲染同理经状态栈分发。
- `GameStateManager` 是静态状态栈（`DwarfCorp/GameStates/GameStateManager.cs:8-88`）：`WorldGenerationState → PlayState`，以及主菜单/选项/读档/暂停等。
- 依赖方向大致是：`GameStates → World → Entities/Components/TaskManagement → Tools/Graphics/Library`；`Entities` 通过 `EntityFactory` 按名字字符串创建组件树；`TaskManagement` 只依赖 `Creature`/`CreatureAI` 抽象与 `Blackboard`；`Library` 与 `AssetManager` 是全局静态服务，被几乎所有层读取。

### 1.3 一次典型运行的数据/控制流

1. 主菜单/世界生成界面先在**后台线程**生成 `Overworld`（128×128 宏观地图：高度、温度、降雨、侵蚀、断层、生物群系、土著派系；`World/Overworld/OverworldGenerator.cs:158-283`）。
2. 进入 `WorldManager.CreateNewWorld()`（`World/WorldManager-Loading.cs:271-404`）或 `LoadFromFile()`（同文件 `:85-268`）：创建 `ChunkManager`、`PlanService`、`ComponentManager`、`Factions`、`EventScheduler`、`TaskManager`，生成全部体素区块与初始矮人，然后启动区块/水/更新线程。
3. 每帧 `PlayState.Update → World.Update`（`World/WorldManager.cs:190-343`）：任务更新 → 事件调度 → 时间推进 → 更新系统列表 → `UpdateZones` → 派系 → `ComponentManager.Update`（相机附近根组件）→ `ChunkManager.Update`（派发体素变更事件）。
4. 渲染 `PlayState.Render`（`GameStates/Play/PlayState-Render.cs:14-68`）→ `WorldRenderer.Render`（`World/WorldRenderer.cs:283-490`）：视锥收集可见组件，按"反射 → 选择缓冲 → 天空 → 地形区块 → 标记线框 → 组件（含实例化实体）→ 水 → 粒子 → 后处理 → 2D/指示器"的顺序绘制。

### 1.4 端到端调用链示例（挖掘指令：输入 → 状态变更 → 重建 → 渲染）

以"玩家框选体素下达挖掘指令"为例，串起各层：

1. **输入**：`PlayState.Update`（`GameStates/Play/PlayState-Input.cs:36-384`）在非 GUI 遮挡时调用 `VoxSelector.Update()` / `BodySelector.Update()`（`:362-369`）；`VoxelSelector`（`Player/VoxelSelector.cs`）发出 `Selected/Dragged` 事件，绑定到 `CurrentTool.OnVoxelsSelected/OnVoxelsDragged`（`GameStates/Play/PlayState.cs` 的 `OnEnter` 中注册）。
2. **生成任务**：挖掘工具调用 `World.TaskManager.AddTask(new KillVoxelTask(voxel))`；`AddTask` 按 `Overworld.GetDefaultTaskPriority(TaskCategory.Dig)` 覆盖优先级并用 `Name` 去重（`TaskManagement/TaskManager.cs:28-39`），入队后回调 `task.OnEnqueued(World)`。
3. **建立标记**：`KillVoxelTask.OnEnqueued` 调用 `World.PersistentData.Designations.AddVoxelDesignation(Voxel, DesignationType.Dig, null, this)`（`TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs:103-107`）；`DesignationSet.AddVoxelDesignation` 以 `VoxelHelpers.GetVoxelQuickCompare(Voxel)` 为一个打包的 ulong 键写入 `Dictionary<ulong, List<VoxelDesignation>>`，并 `Voxel.Invalidate()` 让该切片及相邻区块的切片网格缓存失效（`World/Designations/DesignationSet.cs:56-91`；`World/Voxels/VoxelHandle.cs:458-492`）。
4. **分派**：每帧 `WorldManager.Update` → `TaskManager.Update`（窗口巡检 2048 条）；空闲矮人在 `DwarfAI.Update` 无任务分支里先查自己的 `Tasks`，再 `World.TaskManager.GetBestTask(this)`（`Components/AI/DwarfAI.cs:512-525`），经 `CreatureAI.ChangeTask` 调 `task.CreateScript(Creature)` 得到 `KillVoxelAct`（`Components/AI/CreatureAI.cs:673-693`），把任务从 `Tasks` 移入 `CurrentTask`。
5. **规划**：`KillVoxelAct` 组合 `PlanAct`（提交 `AstarPlanRequest` 给 `PlanService`，后台线程跑 `AStarPlanner.FindPath`，经 `MoveType`/`CreatureMovement.GetMoveActions` 展开 3×3×3 邻域）与 `FollowPathAct`（协程按 `MoveAction` 清单移动）；`FollowPathAct` 内部 `Agent.Movement.Speed` 等决定每帧位移（`TaskManagement/LeafActs/FollowPathAct.cs:27-32`）。
6. **世界状态变更**：`KillVoxelAct` 改 `voxel.Type = Library.EmptyVoxelType`；`VoxelHandle.OnTypeSet`（`World/Voxels/VoxelHandle.cs:387-456`）更新 `Types`、清草与贴花、维护 `VoxelsPresentInSlice`、让上方与自身切片失效、沿 y 向下重算 `Sunlight` 直到不透明方块、若"由实变空"则 `RadiusReveal(10)` 揭示战争迷雾并把 `IsPlayerBuilt` 置 false，最后 `NotifyChangedVoxel(new VoxelChangeEvent{Type=VoxelChanged,…})` 入队。
7. **事件回灌**：主线程 `ChunkManager.Update`（`World/Voxels/ChunkManager.cs:248-271`）取出本帧 `ChangedVoxels`，对每个变化体素枚举相交实体并回调 `IVoxelListener.OnVoxelChanged`，再 `World.TaskManager.OnVoxelChanged`（→ `KillVoxelTask` 把可行性缓存置脏；其它任务可能据此取消）。完成的任务在 `TaskManager.Update` 中 `IsComplete` 后移除并 `OnDequeued` 撤销 Designation（`KillVoxelTask.cs:109-114`）。
8. **网格与渲染**：失效切片进入 `ChunkManager.RebuildQueue` 并由 `RebuildEvent` 唤醒 `RebuildVoxelsThread`，只对 `Visible` 区块调用 `VoxelChunk.Rebuild`（`ChunkManager.cs:147-211`）→ 默认走 `VoxelListPrimitive.InitializeFromChunk`，按切片缓存 `SliceCache[localY]` 复用未变 y 层、`RawPrimitive.Concat` 合并（`World/Voxels/VoxelListPrimitive.cs:183-242`）；下一帧 `WorldRenderer.Render → ChunkRenderer.Render` 逐可见区块 `Primitive.Render(device)`（`World/Voxels/ChunkRenderer.cs:52-85`）。`DesignationType.Dig` 的彩色线框则在同一网格构建阶段由 `BuildDesignationGeometry` 生成（`VoxelListPrimitive.cs:332-360`）。

**存档链**：`PlayState-Input.Update` 每帧更新 `AutoSaveTimer`（`TimerMode.Real`，默认 20 分钟，`GameSettings.cs:198`），触发即 `AutoSave()`（`PlayState-Input.cs:380-383`）→ `World.Save` 把 `Paused` 置真并压入 `WaitState`（`World/WorldManager-Saving.cs:14-21`）→ `SaveGame.CreateFromWorld`（Metadata + PlayData + 所有区块 `ChunkFile`）→ `WriteFile` 逐区块写 `Chunks/X_Y_Z.chunk`、`Metadata.json`、`World.json`（`AssetManagement/GameSave/SaveGame.cs:24-34, 163-172`），并保留最近 `MaxSaves=15` 份（`WorldManager-Saving.cs:38-41`）。

以上链路说明它的架构主线：**指令只改"任务 + 标记"这两个逻辑事实，体素数据只被真正的执行行为改写，渲染网格是体素数据的纯函数缓存**——这对任何 WorldBox-like 的"宏观可玩性优先"项目都是可借鉴的分层。

### 1.5 全模块覆盖表（每个顶层目录/主要子模块一行）

| 顶层模块/子目录 | 职责 | 关键文件 | 精读程度 | 核心机制 | 可借鉴点 |
| --- | --- | --- | --- | --- | --- |
| 根 `DwarfCorp/` | 入口、主循环、全局设置、调试 | `DwarfGame.cs`、`Program*.cs`、`GameSettings.cs`、`Debugger.cs` | 分段精读 | XNA Game 循环 + 状态栈 + `DwarfTime`；反射式控制台命令 | 时间倍率模型、`AutoReset` 配置字段、控制台 `SET/LIST` |
| `GameStates/` | 状态机与全部屏幕 | `GameStateManager.cs`、`Play/PlayState*.cs`、`WorldGeneration/*`、`FrontEnd/*` | 精读核心 3 文件 + 检索其余 | 栈式状态机、`PlayState` 输入/渲染/GUI 三 partial、世界生成预览 | `Insert(0)` 栈顶 + `RenderUnderneath` 叠加渲染；输入→工具事件绑定 |
| `GameStates/Play/` | 游戏内交互与 HUD | `PlayState.cs`、`-Input.cs`、`-Render.cs`、`-GUI.cs`、`GodMenu.cs` | 精读 Input/Render，GUI 检索 | Gum 输入动作、右键上下文菜单、切片热键、速度控制、自动存档 | 右键用 `SelectionBuffer` 查实体再查 `ContextCommands` |
| `GameStates/WorldGeneration/` | 出征选点与 Overworld 预览 | `WorldGeneratorState.cs`、`WorldGeneratorPreview.cs`、`EmbarkmentEditor.cs` | 检索（未精读） | 在 Overworld 上选格、预览群系/资源、设公司信息 | 宏观选点→微观出征的两层设计 |
| `World/`（核心） | 世界运行时与规则 | `WorldManager.cs` 及 7 个 partial、`WorldTime.cs`、`WorldRenderer.cs`、`MonsterSpawner.cs` | 精读多文件 | 上帝对象 hub；每帧顺序固定；世界时钟事件 | 用 partial 分文件组织子系统；事件化昼夜/发薪 |
| `World/Voxels/` | 体素存储、区块、网格、渲染 | `VoxelData.cs`、`VoxelHandle.cs`、`VoxelChunk.cs`、`ChunkManager*.cs`、`VoxelListPrimitive.cs`、`ChunkBuilder/GeometryBuilder.cs` | 全文精读 | SoA+位打包+缓存句柄；切片缓存；草更新；两套网格器 | 切片级失效、可见区块 LRU、模板面剔除（新网格器方向） |
| `World/ChunkGeneration/` | 体素世界生成 | `Generate.cs`、`GenerateChunk.cs`、`GenerateCaves.cs`、`GenerateOres.cs`、`GenerateWater.cs`、`GenerateLava.cs`、`GenerateRuins.cs`、`CastSunlight.cs`、`GenerateSurfaceLife.cs` | 精读 5 文件 + 检索 | Overworld 场→分层体素；3D 噪声洞/矿；海平面水/冰；Raw 写入 | 生成期绕过簿记、最后统一投光与入队重建 |
| `World/Water/` | 液体模拟 | `WaterManager.cs`、`Splasher.cs`、`LiquidType.cs`、`LiquidAsset.cs` | 全文精读 `WaterManager` | 0–8 液面 CA、随机访问序、下落优先、水岩成石 | 低成本伪流体；线程安全飞溅队列 |
| `World/Overworld/` | 宏观大地图与文明 | `Overworld.cs`、`OverworldMap.cs`、`OverworldGenerator.cs`、`OverworldImageOperations.cs`、`OverworldFaction.cs`、`OverworldCell.cs`、`BiomeData.cs` | 精读 4 文件 + 检索 | Perlin 高程+Voronoi 断层+水力侵蚀+降雨→群系→派系洪泛扩张 | 宏观场驱动微观生成；图像式域扭曲/Blur |
| `World/Zones/` | 房间/区域 | `Zone.cs`、`Stockpile.cs`、`BuildZoneOrder.cs`、`AnimalPen.cs`、`Graveyard.cs`、`BalloonPort.cs`、`ZoneType.cs` | 全文精读 3 文件 | 体素集合区域；库存 1 箱/32 资源；螺旋摆放；建造订单与资源预留 | 区域=体素集合+实体列表；建造订单状态机 |
| `World/Designations/` | 挖掘/采集等标记 | `DesignationSet.cs`、`DesignationType.cs`、`DesignationTypeProperties.cs` | 精读 1 文件 + 枚举 | ulong 打包坐标→标记列表；标记与 Task 互指 | 标记与任务同生命周期 |
| `World/Economy/` | 公司经济、派系、交易、工资 | `Company.cs`、`Faction.cs`、`Payroll/*`、`Resources/*`、`Factions/Politics.cs`、`TradeEnvoy.cs`、`TradeState/*` | 精读 4 文件 + 检索 | 现金工资流、库存 `ResourceSet`、政治 `Feeling`、商队与贡金 | 发薪/欠薪→Thought→罢工/离职链；事件驱动外交 |
| `World/Events/` | 定时世界事件 | `Scheduler.cs`、`ScheduledEvent.cs`、`Spawn*Event.cs`、`PlagueEvent.cs` | 全文精读 `Scheduler` | 难度预算、预告队列、冷却、时段限制 | 事件导演（Director）模式 |
| `World/Weather/` | 风雨雪 | `Weather.cs`、`Cloud.cs`、`Storm.cs` | 检索 | 由 Overworld 降雨推演风暴；风向驱动着色器 | 视觉风场与逻辑风暴分离 |
| `World/Rail/`、`World/Gambling/`、`World/LanguageGenerator/`、`World/Combat/` | 铁轨与矿车、骰子小游戏、语言生成、攻击定义 | `RailEntity.cs`、`RailHelper-Combinations.cs`、`Gambling.cs`、`TextGenerator.cs`、`Language.cs`、`Attack.cs` | 检索（仅接口/规模） | 铁轨用位掩码组合表；文本模板生成 | 文本模板化命名（人名/食物名/世界名） |
| `Components/`（含 `AI/`、`Physics/`、`Graphics/`、`Systems/`、`GUI/`） | 组件树与实体能力 | `GameComponent.cs`、`Systems/ComponentManager.cs`、`AI/Creature.cs`、`CreatureAI.cs`、`DwarfAI.cs`、`CreatureMovement.cs`、`CreatureStats*.cs`、`Physics/Physics.cs`、`AI/Sensors/*`、`AI/StatusEffects/*`、`Graphics/LayeredSprites/*` | 精读 8 文件 + 检索 | 组件树 + ID 字典 + 延迟增删/消息；需求状态机；行为树 Tick；AABB 物理 | 帧末批量变更；需求/Thought 可解释；算法能力表驱动寻路 |
| `Entities/` | 实体工厂与具体实体 | `EntityFactory.cs`、`Dwarves/Dwarf.cs`、`Animals/*`、`Monsters/*`、`Fixtures/*`、`Elevators/*`、`Plants/*`、`Steam/*`、`Traps/*` | 精读 2 文件 + 检索 | `[EntityFactory]` 反射注册；矮人以 `Physics` 为根挂载多组件 | 子类组装 + 工厂字符串 ID；注意其静态 `World` 反模式 |
| `TaskManagement/` | 任务与行为树 | `Task.cs`、`TaskManager.cs`、`Act.cs`、`ControlFlow/*`、`LeafActs/PlanAct.cs`、`FollowPathAct.cs`、`Tasks/KillVoxelTask.cs`、`Blackboard.cs` | 精读 7 文件+检索 | 任务代价/可行性/优先级；协程行为树；黑板；贪心/匈牙利分配 | Task↔Act 分层；协同程序即状态机 |
| `Tools/` | 数学、噪声封装、规划、服务、计时、树 | `Timer.cs`、`Planning/AStarPlanner.cs`、`PlanService.cs`、`ServiceArchitecture/Service.cs`、`Math/*`、`Datastructures/OctTree.cs`、`HungarianAlgorithm.cs`、`PerformanceMonitor.cs` | 精读 4 文件 + 检索 | `DwarfTime`、加权 A*、线程服务池、匈牙利指派、性能计数器 | 把重算下沉到服务池；自研 `PerformanceMonitor` 指标 |
| `Graphics/` | 渲染后端封装 | `Instancing/*`、`Effects/Shader.cs`、`Primitives/*`、`Drawing/*`、`Particles/*`、`SelectionBuffer.cs`、`Cameras/OrbitCamera.cs` | 精读 3 文件 + 检索 | 硬件实例化+降级；选择缓冲拾取；绘制队列 `Drawer3D/2D` | 实例化抽象与降级；GPU 拾取 |
| `Gui/` | 自研 GUI | `Root.cs`、`Widget.cs`、`TileSheet.cs`、`TextureAtlas.cs`、`Widgets/*` | 检索（未精读） | Widget 树、布局、图集、输入分发 | 自绘 UI 不依赖引擎控件 |
| `Player/` | 玩家工具与输入 | `InputManager.cs`、`VoxelSelector.cs`、`Tools/*`、`Crafting/*` | 检索（未精读） | 工具模式、框选/拖拽、体素/实体选择器 | 选择器→工具事件解耦 |
| `Library/` | 内容库 | `VoxelLibrary.cs`、`ResourceLibrary.cs`、`ClassLibrary.cs`、`BiomeLibrary.cs`、`DesignationLibrary.cs`、`ZoneLibrary.cs` 等 | 精读 2 + 检索其余 | `LoadJsonListFromDirectory<T>`→静态字典；惰性初始化；ID 重排 | 名称主键、内容与代码分层、MetaResource 工厂 |
| `AssetManagement/` | 资源、mod、存档 | `AssetManager.cs`、`AssetManager-ModDiscovery.cs`、`ModCompiler.cs`、`ModMetaData.cs`、`FileUtils-LoadJson.cs`、`FileUtils-SaveJson.cs`、`GameSave/SaveGame.cs`、`GameSave/ChunkFile.cs`、`ContentPaths.cs` | 精读 7 文件 | 多来源路径解析、内存编译 C# mod、Newtonsoft 引用/类型序列化、区块文件 | 内容覆盖顺序、存档名称重映射、mod 钩子特性 |
| `Sound/`、`Ancora/`、`FontBuilder/`、`YarnSpinner/`、`MaybeNullSpeedTest/`、`MXA/`、`FNA_libs/`、`LibNoise/`、`DwarfCorpContent/`、`ManaLampMod/` | 音频封装、辅助库/工具、Yarn 对话、第三方/内容/示例 mod | `SoundManager.cs`、`YarnState.cs`、`DwarfCorpContent/World/**/*.json`、`ManaLampMod/*` | 检索/抽样 | 内容 JSON、对话脚本、示例 mod | 内容是游戏的一半：424 个规则 JSON + 动画 JSON |

> 覆盖率说明：精读（全文/关键路径逐段）约 30 个核心文件，涵盖主循环、体素容器、生成、水、任务、AI、寻路、物理、渲染、内容、存档、mod；GUI、铁轨、赌博、音频等边缘子系统仅做接口/规模级检索，详见 `READING_LOG.md` 与第 14 章。

## 2. 核心模拟循环与时间调度

### 2.1 帧循环与时间模型

- 主循环是标准 XNA `Game.Update/Game.Render` 可变步长，没有全局固定 tick；每帧把 `Microsoft.Xna.Framework.GameTime` 包装为 `DwarfTime`：`Speed`（倍速）、`IsPaused`、`ElapsedGameTime`、`ElapsedRealTime`（`Tools/Timer.cs` 内 `DwarfTime.Update`，`:127-170`）。单帧游戏时间被钳制在 `MaximumElapsedGameTime = 60.0/10.0` 秒（`Timer.cs:153`），`EnableSlowMotion` 时再乘 0.1（`:132`）。即"变速=缩放 dt"，并非逻辑固定步长。
- 暂停分两层：`WorldManager.Paused` 只跳过游戏逻辑，但仍执行 `ComponentManager.UpdatePaused`（派发暂停态逻辑）、`ChunkManager.Update`、`SoundManager.Update`、`Weather.Update`（`WorldManager.cs:214-323`）；倍速由 PlayState 的 `GameSpeedControls` 修改 `DwarfTime.LastTime.Speed`（`GameStates/Play/PlayState-GUI.cs:754-776`），暂停键切换 `World.Paused`（`PlayState-Input.cs:226-232`）。
- 世界时钟 `WorldTime`（`World/WorldTime.cs:14-118`）从 1432-04-01 08:00 起、`Speed=100`，每帧执行 `CurrentDate.Add(TimeSpan(..., (int)(t.ElapsedGameTime.Milliseconds * Speed)))`，并触发 `Dawn/NewNight/NewDay` 事件（`NewDay` 用于发工资）。注意这里用的是 `TimeSpan.Milliseconds`（毫秒分量，0–999）而非 `TotalMilliseconds`，是可疑实现，见第 12 章。
- 物理是唯一显式的固定步长：`Physics.FixedDT = 1/60`，`MaxTimesteps = 5`（`Components/Physics/Physics.cs:39-40`）。

### 2.2 更新顺序与分频

- `WorldManager.Update` 的固定顺序（`WorldManager.cs:190-343`）：`IndicatorManager/HandleAmbientSound → TaskManager.Update(PlayerFaction.Minions) → 食物告警定时器 → GamblingState → EventScheduler.Update → Time.Update → （未暂停）ParticleManager → TutorialManager → 遍历 UpdateSystems → UpdateZones → 死亡哀悼（给所有矮人加 -25 心情 Thought）→ 释放卡住的矮人 → 清理失效预留 → 选中圈 → Designations.Cleanup → Factions.Update → 新员工到岗 → ComponentManager.Update → MonsterSpawner.Update`；末尾每秒/每游戏小时调用 `TrackStats`。
- `UpdateSystems` 是一组 `EngineModule`（`WorldManager.cs:134`），在加载时通过 `AssetManager.EnumerateModHooks(typeof(UpdateSystemFactoryAttribute), …)` 从主程序集与 mod 程序集反射收集（`WorldManager-Loading.cs:163-164`），例如电梯系统 `ElevatorUpdateSystem`。每个系统调用都包在 `try { } catch (Exception) { }` 里**静默吞异常**（`WorldManager.cs:227-231`），调试方便但生产环境易掩盖故障。
- 分频/节流普遍用 `Timer`（`Tools/Timer.cs`，支持 `TimerMode.Game` 与 `TimerMode.Real`）：`ComponentManager` 只更新相机周围 `EntityUpdateDistance=128` 的根实体（`GameSettings.cs:171`、`ComponentManager.cs:255-265`）；每帧全量遍历的 `TaskManager.Update` 用 `workGroupSize=2048` 的滑动窗口（`TaskManagement/TaskManager.cs:109-136`）；`ChunkUpdate` 每 0.1 游戏秒仅处理一个区块（`ChunkManager.cs:98, 232-246`）。
- 后台线程：`ChunkManager.StartThreads` 启动 `RebuildVoxelsThread`（网格重建）、`AutoScaleThread` 水更新、`ChunkUpdateThread`（`ChunkManager.cs:140-145`）；`PlanService` 是 2 线程的服务池（`NumPathingThreads = 2`，`GameSettings.cs:262`）；`OverworldGenerator.Generate` 与 `WorldManager.StartLoad` 各用独立线程。

### 2.3 线程、定时器与频率清单（均带锚点）

| 名称 | 周期/模式 | 作用 | 锚点 |
| --- | --- | --- | --- |
| `DwarfTime` 帧 dt | 每帧（可变，钳制 6s×Speed） | 全局游戏时间；`Speed=0` 即暂停的 `IsPaused` | `Tools/Timer.cs:127-153` |
| `Physics` 固定步 | `FixedDT=1/60`，每帧最多 `MaxTimesteps=5` 步 | 移动/碰撞/重力 | `Components/Physics/Physics.cs:35-36, 162-176` |
| `ChunkUpdateTimer` | 0.1 游戏秒 | 每次推进一个区块的草衰变/扩散 | `World/Voxels/ChunkManager.cs:98, 232-246` |
| 水更新 `AutoScaleThread` | 自适应线程 | 全图液体 CA + `RebuildLiquids` | `World/Voxels/ChunkManager.cs:123`；`World/Water/WaterManager.cs:142-152` |
| `RebuildVoxelsThread` | 事件驱动（`AutoResetEvent`） | 重建可见且失效区块的网格，超 `MaxLiveChunks=10` 按最久未可见淘汰 | `ChunkManager.cs:147-211`；`GameSettings.cs:216` |
| `PlanService` | 2 线程请求池 | 异步 A* 寻路 | `Tools/Planning/PlanService.cs:75`；`GameSettings.cs:262` |
| `BehaviorTimer` | 随机 3–8 秒 | 生物"环境感知/进食/繁殖"等低频行为 | `Components/AI/CreatureAI.cs:26, 324-363` |
| `_preEmptTimer` | 4 真实秒 | 抢占检查与喝药水 | `CreatureAI.cs:27, 185-236` |
| `checkFoodTimer` | 60 真实秒 | "没食物了"公告 | `World/WorldManager.cs:33, 201-207` |
| `HandleThreatsTimer` | 1 真实秒 | 派系把威胁批量转 `KillEntityTask` 并贪心分配 | `World/Economy/Factions/Faction.cs:22, 52-58, 108-122` |
| `EventScheduler` | 每游戏小时 | 难度衰减、弹出到期事件、维持最多 2 条预告 | `World/Events/Scheduler.cs:122-147` |
| `AutoSaveTimer` | 20 真实分钟 | 自动存档 | `GameSettings.cs:198`；`PlayState-Input.cs:380-383` |

**发现**：
- 整套模拟没有"逻辑 tick"，而是"每帧按 dt 连续推进 + 用 `Timer` 把低频行为降到秒级"。优点是接入物理/动画直观；代价是倍速时（`Speed` 变大）所有 dt 同步放大，行为树 `Tick()` 仍每帧只走一步，于是"完成同一段动作所需的游戏内时间"随倍速缩短或物理子步被 `MaxTimesteps=5` 截断（`Physics.cs:165` 用 `Math.Min(5, dt/FixedDT)`）——高倍速下实体移动与 AI 步进不再守恒。[推断]
- 线程间通信刻意收窄：区块失效走 `Mutex + Queue`（`ChunkManager.cs:25-52`）、体素变化走 `lock(ChangedVoxels)` 列表交换（`:73-81, 250-255`）、水飞溅走 `Mutex + LinkedList`（`WaterManager.cs:48-59`）、组件增删走带锁的 `Additions/Removals`（`ComponentManager.cs:50-51, 188-204`），而**主线程负责所有"消费"**（`ComponentManager.Update`、`ChunkManager.Update`）。但 `RebuildVoxelsThread` 仍直接 `chunk.Rebuild(GameState.Game.GraphicsDevice)`（`ChunkManager.cs:178`）在后台线程创建/销毁 GPU 缓冲，只靠 `VoxelChunk.PrimitiveMutex` 与渲染互斥（`VoxelChunk.cs:89-92, 122-126`）——这是该架构最大的并发风险点（见第 12 章）。

## 3. 世界生成与环境模拟

### 3.1 两阶段管线：宏观 Overworld → 体素区块

**阶段 A：Overworld（128×128，`World/Overworld/Overworld.cs:7-35`）**，在 `OverworldGenerator.GenerateWorld`（`OverworldGenerator.cs:158-283`）中按序执行：

1. **高度查找表**：`OverworldMap.GenerateHeightMapLookup`（`OverworldMap.cs:63-91`）用 4 层 LibNoise Perlin（`Frequency=0.7, Lacunarity=0.8, OctaveCount=4, Persistence=0.2`，`OverworldMap.cs:10-18`）混合 mountain×continent + hill + smallnoise，再量化成 0.1 的"悬崖阶梯"。
2. **气候**：温度按纬度 `y/Height` 线性生成后，用 `OverworldImageOperations.Distort` 做域扭曲平滑（`OverworldGenerator.cs:194-201`）。
3. **断层/板块感**：`Voronoi` 随机生成 3 条折线（`NumFaults=3`，`OverworldGenerationSettings.cs:11`），逐像素求到最近折线的距离作为 Faults，再 Distort（`OverworldGenerator.cs:321-363`）。
4. **水力侵蚀**：`Erode` 模拟 1000 场雨（`NumRains=1000`，每场随机采样 3 点取最高处为起点、沿最陡下坡走最多 250 步、速度 `0.1*g + 0.7*v + 随机` 的粒子，把侵蚀量累加到 Erosion 场）（`OverworldGenerator.cs:365-419`）。之后 Blur。
5. **最终高度**：`CreateHeightFromLookupWithErosion`：`h = lookup * Faults * Erosion + Weathering` 并 clamp 到 [0,1]（`OverworldMap.cs:93-101`）。
6. **降雨**：按行扫描，水面上增湿、陆地按 `rainAmount = moisture*0.017*h + moisture*0.0006` 递减并蒸发（`OverworldGenerator.cs:285-313`）。
7. **生物群系**：`Library.GetBiomeForConditions(temp, rainfall, height)` 查 JSON 定义的群系（`OverworldGenerator.cs:233-237`）；火山用 `4 次采样取最高点 + 半径 11 的 sin³ 地形隆起`，中心 2 格挖成湖并改 Waste 群系（`:109-156`）。
8. **文明**：`NumCivilizations=5` 个派系用 `GenerateOverworldFaction` 落子，`Politics.Initialize` 初始化两两关系；`SeedCivs` 每派系随机占一格，`GrowCivs` 用曼哈顿邻接"洪泛式"扩张直到稳定（`OverworldGenerator.cs:243-258, 579-609`）。

**阶段 B：体素世界（16×16×16 区块）**，`Generation.Generator.Generate`（`World/ChunkGeneration/Generate.cs:18-66`）全量顺序生成（非流式，加载期完成）：

1. `GenerateChunk`（`GenerateChunk.cs:20-84`）：每个 (x,z) 通过 `OverworldMap.WorldToOverworld = worldXZ/16 + origin`（`OverworldMap.cs:257-260`）映射回宏观格，线性插值 Height 与 Biome；y=0 填基岩；石线以下按 `biomeData.SubsurfaceLayers[].Depth` 分层填体素；表层填 `SoilLayer.VoxelType`，并用 `NoiseGenerator` 以 `ClumpSize / ClumpThreshold` 成簇撒草（`GrassDecal`）；海平面以下填 `ShoreVoxel`，海面高度按 `SeaLevel + 1/worldDepth` 归一化。体素类型名全部来自 `Library.GetVoxelType(name)`（JSON 内容驱动）。
2. **光照**：顶层区块 `CastSunlight` 投下直射阳光（决定体素的 Sunlight 位，用于地表草、洞穴判定、海面水）。
3. `GenerateRuin`（`GenerationRuinsRate=0.15`）、全区块 `GenerateOres → GenerateCaves → GenerateWater → GenerateLava`（`FastGen` 开关可跳过，`Generate.cs:45-56`）：
   - **矿**：对每种 `SpawnClusters=true` 的 VoxelType，在 3D 噪声上按 `|noise| < Rarity * fade`（fade 随深度线性衰减）判定（`GenerateOres.cs:41-59`）。
   - **洞穴**：沿 `CaveLevels` 每层用 3D 噪声 `noise > CaveSize` 判定，厚度由第二噪声乘 `CaveHeightScaleFactor`（`GenerateCaves.cs:27-45`）；如果在邻居处碰到阳光（会破地表）则截断（`:78-90`）；按 y 与 `HellLevel` 切换 Cave/Hell 群系。
   - **水/岩浆**：海平面以下且 `IsEmpty && Sunlight` 的体素填满液体（水或岩浆，寒冷群系顶层结冰）（`GenerateWater.cs:19-41`）。
4. `GenerateSurfaceLife` 按群系 `Vegetation` 列表（ClumpSize/Threshold/SizeVariance/SpawnProbability 等，如 `DwarfCorpContent/World/Biomes/Grassland.json`）放植物，并 `EnqueueInvalidColumn` 触发邻列重建。

**每块内部的体素布局**（`World/ChunkGeneration/` 下），`biome.SoilLayer`、`SubsurfaceLayers`、`WaterSurfaceIce`、`ShoreVoxel` 等字段说明体素世界完全由群系 JSON 参数化。`Overworld.zLevels = 4`（`Overworld.cs:21`）表示纵深的区块层数。

### 3.2 体素数据结构与位打包

- `VoxelConstants`（`World/Voxels/VoxelConstants.cs:10-76`）：区块边长 16（`ChunkSizeX/Y/Z=16`，`XDivShift=4`，`DataIndexOf = Y*256 + Z*16 + X`，`MaximumVoxelTypes=256`）。每个体素用 **5 个 byte 的 SoA 数组**（`VoxelData.cs:16-40`）：`Types`、`Grass`（高 4 位草型/低 4 位衰减）、`Decal`（低 5 位）、`Liquid`（高 2 位液体类型/低 6 位液面 0–8）、`RampsSunlightExploredPlayerBuilt`（低 5 位坡道类型 + Sunlight/Explored/PlayerBuilt 三个标志位）；另有每切片统计 `LiquidPresent[]`、`VoxelsPresentInSlice[]` 与 `SliceCache[]`。
- `VoxelHandle`（`World/Voxels/VoxelHandle.cs:11-131`）是值类型句柄：`GlobalVoxelCoordinate Coordinate` + 三个 `[JsonIgnore]` 缓存字段（`_cache_Chunk`、`_cache_Index`、`_cache_Local_Y`）；构造时 `UpdateCache` 手工内联移位取模计算所属区块、在平坦 `ChunkMap` 数组中的下标（`(chunkY)*dimX*dimZ + chunkZ*dimX + chunkX`）与体素下标，无效坐标置 `_cache_Chunk=null`（`IsValid` 即判空）。`[OnDeserialized]` 时用 `StreamingContext.Context`（WorldManager）重建缓存（`:114-118`）。所有读写（TypeID/RampType/GrassType/Liquid…）都通过缓存下标直接访问区块字节数组，写属性时会 `NotifyChangedVoxel` 入队。
- `VoxelChunk`（`World/Voxels/VoxelChunk.cs:9-134`）持有 Data、`GeometricPrimitive Primitive`、`Mutex PrimitiveMutex`、每 y 的 `MoteRecords[]`、液体图元、动态光，以及两个 `HashSet<GameComponent>`：`Components` 与 `RootEntities`（`:27-28`）——即**以区块为桶的实体空间索引**。

### 3.3 环境模拟：草扩散与液体元胞自动机

- **草**：`ChunkUpdate.RunUpdate` 每次推进一个区块，逐切片跳过空层；草在无阳光时消失，可 Decay 的草逐 tick 递减 `GrassDecay` 直至变成 `BecomeWhenDecays`；空体素若 `GrassSpreadsHere` 且有同群系的曼哈顿邻格草，`RandEvent(0.1f)` 概率扩散（`World/Voxels/ChunkUpdate.cs:14-110`）。这是 3D 版"草地蔓延"，带群系隔离与实体/上方遮挡判定。
- **液体**：`WaterManager`（`World/Water/WaterManager.cs:13-271`）把液体做成**逐体素 0–8 液面高度**的离散 CA：`maxWaterLevel=8`、`inWaterThreshold=5`、`waterMoveThreshold=1`。`UpdateWater` 在独立线程遍历所有区块，对每块逐 y、用 16 种预生成随机排列打乱 (x,z) 访问顺序以避免固定方向偏置（`:66-76, 161`），有 `LiquidPresent[y]==0` 的切片直接跳过（`:159`）。规则：
  - 液面 ≤ 1 时以 1% 概率蒸发；
  - 下方是空体素则下落（能装满就全下，装不下就补满下方、剩余留在原格），水/岩浆相遇生成 Stone 并清液（`HandleLiquidInteraction`，`:78-87`）；
  - 否则若液面 > 1，按随机置换的 4 个曼哈顿邻格寻找更低液面的空格，搬运 `currentLevel * spreadRate`（水 0.5、岩浆 0.1–0.2）（`:231-267`），并 `break` 只流一格。
  - 每次 `UpdateWater` 后对每块 `RebuildLiquids()` 重建液体网格。`CreateSplash` 把飞溅特效/音效/火焰事件塞入线程安全队列，由主线程 `Splasher.Splash` 消费（`WaterManager.cs:89-127`；`WorldManager.cs:319`）。
- 复杂度：每个水更新周期 O(所有含液体的切片 × 256)，无液面差压力、无"水位平衡"求解；岩浆靠更低扩散率自然变慢。[推断] 这种"下落优先、横向只流一格"的规则在纯数值上不是守恒的（横向最多搬走 `level*0.5` 向下取整），但能避免无限振荡。

### 3.4 世界生成关键常量参数表

| 参数 | 默认值 | 含义 | 锚点 |
| --- | --- | --- | --- |
| Overworld 尺寸 | 128×128 | 宏观格网；1 格 = 16 体素（±16 地形高差映射） | `World/Overworld/Overworld.cs:15-16`；`OverworldMap.cs:257-260` |
| `zLevels` | 4 | 可建模的纵向区块层数 | `Overworld.cs:21` |
| Perlin 参数 | F=0.7, Lacunarity=0.8, Octave=4, Persistence=0.2 | 四种频率叠加的高度查表 | `OverworldMap.cs:10-18`；`:63-91` |
| 降雨模拟 `NumRains` | 1000 | 每次 3 采样、最长 250 步的水力侵蚀 | `OverworldGenerationSettings.cs:9`；`OverworldGenerator.cs:179-181, 402` |
| 断层 `NumFaults` | 3 | 3 条 Voronoi 折线 | `OverworldGenerationSettings.cs:11`；`:321-340` |
| 海平面 `SeaLevel` | 0.17 | 归一化高度阈值 | `OverworldGenerationSettings.cs:12` |
| 文明数 `NumCivilizations` | 5 | Overworld 土著派系 | `OverworldGenerationSettings.cs:7`；`:249-251` |
| 火山 `NumVolcanoes` | 3 | 4 候选取最高 + 半径 11 隆起 | `OverworldGenerator.cs:109-156` |
| 区块尺寸 | 16×16×16（4096 体素） | SoA 数组长度 | `VoxelConstants.cs:10-13` |
| 最大体素类型 | 256 | `Types` 为 byte；ID 0=`_empty`、1=`_designation` | `VoxelConstants.cs:28`；`Library/VoxelLibrary.cs:79-106` |
| 最大草/贴花类型 | 16 / 32 | 位打包上限 | `VoxelConstants.cs:33,41` |
| 坡道类型 | 5 bit（0–31） | 与日光/探索/玩家建造共用一个 byte | `VoxelConstants.cs:46-61` |
| 液体液面 | 0–8（6 bit；类型 2 bit） | `maxWaterLevel=8`、`threeQuarter=6`、`half=4`、`quarter=2`、`inWaterThreshold=5` | `VoxelConstants.cs:63-67`；`Water/WaterManager.cs:18-24` |
| 草扩散概率 | 0.1 / 每次区块更新 | 需同群系、上方无实体/方块 | `World/Voxels/ChunkUpdate.cs:64-96` |

### 3.5 生成阶段的线程与性能事实

- 整个体素世界一次性生成：`Generator.Generate` 对 `WorldSizeInChunks.X*Y*Z` 三重循环全部 `GenerateChunk`，再按"顶部区块 →（非 FastGen）所有区块的矿/洞/水/岩浆 → 顶部区块的植被"顺序执行（`ChunkGeneration/Generate.cs:22-63`）。World 尺寸由出征格 `Overworld.InstanceSettings.Cell.Bounds` 决定（`WorldManager-Loading.cs:80-82`），`Overworld.zLevels=4` 意味着 y 方向 4 个区块 = 64 体素高。加载时 `WorldRenderer.PersistentSettings.MaxViewingLevel` 被设为全高（`WorldRenderer.cs:79`）。
- 生成期大量使用 `RawSetType/RawSetGrass` 绕过失效/光照/事件簿记（`VoxelHandle.cs:350-385`），最后由 `CastSunlight` 统一投光并 `EnqueueInvalidColumn`；这避免了每放一块就重建网格，但也意味着生成代码若误用普通 setter 会付出 O(区块重建) 代价——注释明确警告 "Should only be used by ChunkGenerator as it can break geometry building"。
- 洞穴与矿脉都复用同一个 `Settings.CaveNoise`（另一个 LibNoise 噪声器）做 3D 判定；矿脉用 `new Random(voxelType.ID)` 作为噪声偏移种子以保证同种矿在不同世界的分布形态稳定（`GenerateOres.cs:49-50`），而 `GenerateCaves` 用 `CaveLevels`（每层一条水平"洞带"）加噪声厚度，并逐体素检查是否触及有阳光的邻居以免把地表挖穿（`GenerateCaves.cs:47-90`）。

## 4. 实体、AI 与任务系统

### 4.1 组件化实体（不是 ECS，是"组件树"）

- 基类 `GameComponent`（`Components/GameComponent.cs:16-200`）：`uint GlobalID`（ComponentManager 自增分配）、`ParentID` + `CachedParent`、`List<GameComponent> Children`、标志位 `Flags`（Visible/Active/Dead/ShouldSerialize/RotateBoundingBox/DontUpdate）、`Tags`、`Name`。序列化时把子节点写成 `SerializableChildren` ID 列表，反序列化后重建。`ComponentManager` 头注释直言："所有游戏对象（矮人、树、灯、狼獾）都只是一组组件的集合，组件构成一棵树"（`Components/Systems/ComponentManager.cs:18-22`）。
- `ComponentManager`（`ComponentManager.cs:23-330`）：`Dictionary<uint, GameComponent>` 存所有组件；`AddComponent/RemoveComponent` 只入 `Additions/Removals` 队列（带 Mutex），在每帧 `Update` 末尾 `AddRemove()` 批量生效，避免遍历时修改集合；`ReceiveMessageLater` 把组件消息延迟到帧末递归派发（`:176-186, 280-308`）。`Update` 只更新相机附近 `EntityUpdateDistance`（128）包围盒内的根实体，然后对每个根 `Update` 与 `ProcessTransformChange`。
- 实体装配示例 `Dwarf`（`Entities/Dwarves/Dwarf.cs:17-62`）：以 `Physics`（0.5³ 的 AABB、质量 1、重力 (0,-10,0)、`OrientMode.RotateY`）为根，挂载 `Dwarf`（Creature）自身、`EnemySensor(10,5,10)`、`DwarfAI`、`Inventory`、`Equipment`、`Flammable`、`DwarfThoughts`，后续 `CreateCosmeticChildren` 再挂 `SelectionCircle`/Shadow/Sprite/MinimapIcon 等；并在构造末尾按职业与能力配置 `Movement`（是否可爬墙、传送、乘矿车等）、`Stats` 与姓名（`TextGenerator`）。`Creature` 通过 `Parent.EnumerateAll().OfType<T>()` 惰性查找同树下的 AI/Physics/Inventory/Sprite（`Components/AI/Creature.cs:94-101`）。
- 工厂 `EntityFactory`（`Entities/EntityFactory.cs:21-129`）：用 `[EntityFactory("name")]` 特性 + 反射收集到 `Dictionary<string, Func<Vector3, Blackboard, GameComponent>>`，`CreateEntity<T>(id, location)` 调用并把根组件挂到 `RootComponent`；`CreateResourcePiles` 把库存资源实体化。注释自承这是 hack（"Creatures create a physics component and add themselves to it. Instead hierarchy should be creature -> physics -> everything else." `:83-87`）。
- 实体空间索引：每个组件根据 `GetBoundingBox` 被加入所覆盖区块的 `Components`（以及根实体的 `RootEntities`）哈希集；`WorldManager-OctTree.cs` 中的 `AddGameObject/RemoveGameObject` 在包围盒变化时迁移（`World/WorldManager-OctTree.cs:11-82`）。各类查询（视锥、包围盒、碰撞）先按区块枚举再过滤。文件名含 "OctTree"，但实际实现是分区块哈希桶 + 一个按需构建的局部四叉树用于寻路时查传送门对象。[推断]
- 物理 `Physics`（`Components/Physics/Physics.cs`）：AABB 质点 + 重力/阻尼/恢复/摩擦，支持碰撞模式 All/None/UpDown/Sides 与 `OrientMode`，`IsSleeping` 休眠省算力；`FixedDT=1/60`、`MaxTimesteps=5`。

### 4.2 需求、心情与性格

- `CreatureStats`（`Components/AI/CreatureStats.cs:18-167`）用**属性调整器栈** `List<StatAdjustment>` 汇总基础属性：Dexterity/Constitution/Strength/Wisdom/Charisma/Intelligence/Size 各自求和；派生量如 `MaxSpeed=Dexterity`、`BaseDigSpeed=Strength+Size`、`MaxHealth=(Str+Con+Size)*10`、`HungerGrowth=Size*0.025`、`BuildSpeed=(Int+Dex)/10`。职业/等级 `CreatureClass.Levels[]` 提供 `BaseStats`、`Pay`、`XP`、`ExtraWeapons`（JSON 定义，如 `DwarfCorpContent/World/Classes/Miner.json`）。`AllowedTasks` 是 `TaskCategory` 位掩码，决定该矮人可接哪些任务类别（`IsTaskAllowed`）。
- 需求状态 `Status`（`Components/AI/CreatureStats-Status.cs:13-67`）：Hunger（满足 95/不满 15）、Energy（99/15）、Happiness（49/20）、Health（0.8/0.15）、Boredom（满足 20/不满 15，上限 35），由 `IsSatisfied/IsDissatisfied/IsCritical` 驱动决策。
- 心情 `DwarfThoughts`（`Components/AI/DwarfThoughts.cs:13-81`）：`List<Thought>`，每条有描述、过期时间与 `HappinessModifier`；每帧清理过期项，并把 `Happiness.CurrentValue = 50 + Σ 心情修正`（`:58-66`）。来源包括"刚睡过 +5""最近挨饿 -3""朋友死了 -25"（`WorldManager.cs:244`）、"很久没发工资 -25×天数"（`DwarfAI.cs:609-622`）。`AddThought` 对同描述去重并弹出飘字指示器。`Thought` 还用于爱好/脚本（`DwarfAI.cs:602`）。
- 状态效果与疾病：`StatusEffects/` 下有 `Disease`、`StatBuff`、`ThoughtBuff`、`OngoingHealBuff` 等组件（本次仅目录级确认，未逐行读）。

### 4.3 行为树 + 任务分配（"Task → Act"两级 AI）

AI 分工很清晰：**TaskManager 负责"做什么"（多层黑板式的全局工作队列），每个矮人把选中 Task 的 `CreateScript` 变成一棵 Act 行为树负责"怎么做"**。

**第一层：Task（全局任务）**
- `Task`（`TaskManagement/Task.cs:9-55`）：字段 `Category`、`Priority`（NotSet/Eventually/Low/Medium/High/Urgent，`TaskManagement/Enums.cs:7-15`）、`MaxAssignable`、`AssignedCreatures`、`BoredomIncrease/EnergyDecrease`（做这件事对无聊/精力的每秒修正）、失败记录；虚方法 `ComputeCost(creature)`、`IsFeasible(creature)`、`IsComplete(world)`、`CreateScript(creature)`、`ShouldRetry/ShouldDelete`、`OnVoxelChange`、`OnEnqueued/OnDequeued/OnCancelled`。
- `TaskManager`（`TaskManagement/TaskManager.cs:11-136`）：`List<Task> Tasks`。`AddTask` 用 `Name` 去重（TODO 自承 "do not depend on task name as ID" `:33`），并从 Overworld 默认表覆盖优先级（`:30-31`）。`GetBestTask(creature, minPriority)` 线性扫描全部任务：过滤职业不允许、已满员、已完成、不可行（`Feasibility`）、优先级不升；代价 `task.ComputeCost(creature) * (1 + AssignedCreatures.Count)`，取优先级最高中代价最小者（`:63-99`）。`AssignTasksGreedy` 为批量任务（如威胁列表生成的一批 `KillEntityTask`）预计算"每个生物×每个任务"的代价矩阵并排序，然后随机轮转生物逐个认领，直到无任务可派或达到 `maxToAssign`（`:186-300`）。`Update` 用 `workGroupSize=2048` 的滑动窗口每帧只巡检一部分任务（`:109-136`）。
- 具体任务示例 `KillVoxelTask`（`TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs:10-118`）：`MaxAssignable=3`，类别 Dig；`ComputeCost = 距离² + 10*|世界高 - 体素y|`（偏向浅层）；`IsFeasible` 带脏标记缓存，由 `OnVoxelChange` 置脏；`OnEnqueued/OnDequeued` 同步增删 `DesignationSet` 的 Dig 标记；`CreateScript` 返回 `KillVoxelAct`。这体现"任务↔标记↔世界状态"三者联动的一致做法。

**第二层：Act（协程行为树）**
- `Act`（`TaskManagement/Act.cs:12-71`）：每个 Act 的 `Run()` 返回 `IEnumerable<Status>`（Running/Fail/Success），被包成 `IEnumerator`，`Tick()` 即 `MoveNext()`；每个叶子/组合节点都是 C# 迭代器状态机，**天然可挂起等待**（下一帧再 Tick），比手写状态机简洁得多。组合节点在 `ControlFlow/`：`Select`（依次尝试直到成功，`Select.cs:37-59`）、`Sequence`、`Parallel`、`Repeat`、`WhileLoop`、`Wait`、`Not`、`Condition`、`Wrap`、`SeqComp`。
- 寻路集成：`PlanAct`（`LeafActs/PlanAct.cs:13-426`）构造时向 `PlanService` 提交异步请求并 `yield return Running` 等待；最多等待 4 次超时（`MaxTimeouts=4`），`MaxExpansions=10000`，启发权重随机 1–3（`:44-56`）；拿到路径写入 `Blackboard`（`CreatureAI.Blackboard`）。失败后可用 `ComputeGreedyFallback` 做贪心局部寻路。`Blackboard`（`TaskManagement/Blackboard.cs`）是字符串键 → 任意对象，充当行为树节点的"黑板"。
- 执行：`FollowPathAct`（`LeafActs/FollowPathAct.cs:10-606`）按路径逐步执行：走廊/爬梯/乘矿车用 `Translate` 插值，跳跃用抛物线 `Jump(...)`，电梯 `RideElevator` 需排队等待 `ReadyToBoard`，并在每步 `yield return`。速度 = `CreatureMovementAdjust(0.75) * Dexterity * movement.Speed(type) * SpeedAdjust`（`:27-32`）。其余叶子包括 `DigAct`、`PlaceVoxelAct`、`SleepAct`、`AttackAct`、`WanderAct`、`FlyWanderAct`；复合行为如 `GoToEntityAct`、`FindAndEatFoodAct`、`GoToChairAndSitAct`、`KillEntityAct`、`MournGraves`。

**每帧 AI 决策（`DwarfAI.Update`，`Components/AI/DwarfAI.cs:335-549`）**
1. `DeleteBadTasks`（清理失效任务与超过 1 分钟的失败记录）。
2. `PreEmptTasks`（`CreatureAI.cs:185-236`）：每 4 真实秒检查一次，若背包有适用药水先喝；若 `Tasks` 里有比当前更高优先级且可行的任务则抢占；否则向 `TaskManager.GetBestTask(this, (int)当前优先级)` 询问全局任务并切换。
3. 反应式需求：着火 → `LongWanderAct("Freak out!")`；健康不满 → `GetHealedTask`；精力不满/危急 → `SatisfyTirednessTask`（High/Urgent）；饥饿且库存有 Edible → `SatisfyHungerTask`（Medium/Urgent）；被欠薪 → 去取钱；无聊 → `ChooseIdleTask(true)` 按加权表挑一个休闲任务（`IdleTasks` 静态表，每项含 `Chance` 权重与 `Available` 谓词，如 Walk/Relax/Binge drink/Binge eat/Train/Research/Mourn/Craft/Heal 等，`:44-329`）。
4. 若当前有任务：`CurrentAct` 为空则 `currentTask.CreateScript(Creature)` 重建；`currentAct.Tick()`；失败则记录并依据 `ShouldRetry` 重新入列；任务完成/取消则 `ChangeTask(null)`。期间按任务的 `BoredomIncrease/EnergyDecrease` 每秒修正无聊/精力。
5. 无任务时：若 Happiness 满足则解除罢工；若在罢工，累计不满时长超过 `HoursUnhappyBeforeQuitting=4` 就发公告并离职（`LeaveWorld`）；否则若 Happiness 不满且 15% 概率，"立刻罢工"（注释自承几乎每次都很快罢工，`:499-502`）；最后 `GetEasiestTask(Tasks)` → `TaskManager.GetBestTask` → 都没有则 `ActOnIdle()`（先离开水，再按 `IdleTasks` 加权表挑）。
6. 附加：水下窒息判定（`DrownChance=0.01`，不会游泳者 30 伤害，会游者 1 点，`DwarfAI.cs:532-542`）；位置约束钳制。

- 战斗感知：`EnemySensor` 周期检测附近敌人并回调 `Sensor_OnEnemySensed` 把威胁加入 `Faction.Threats`（`CreatureAI.cs:147-158`）；`OrderEnemyAttack` 为每个敌人建 `KillEntityTask`（`:503-517`）；`FightOrFlight` 按血量、敌我数量等计算"战或逃"（`:608-630` 起）。

### 4.4 寻路

- 图模型（`Tools/Planning/AStarPlanner.cs:40-52`）：节点是体素，边是 `MoveAction`（`SourceState → DestinationState`，含 `MoveType` 与 `CostMultiplier`）；`MoveState` = 体素 + 载具类型 + 轨道实体（`Components/AI/MoveAction.cs:11-73`）。`MoveType` 有 15 种：Walk/Jump/HighJump/Climb/Swim/Fall/Fly/DestroyObject/ClimbWalls/EnterVehicle/RideVehicle/ExitVehicle/RideElevator/Teleport/Dig（`MoveType.cs:10-36`）。
- 邻接生成 `CreatureMovement.GetMoveActions`（`Components/AI/CreatureMovement.cs:321` 起）：读取 3×3×3 邻域（`GetNeighborhood`，`:289-298`），根据该生物 `Actions: Dictionary<MoveType, ActionStats>` 中 `CanMove` 开关与体素状态生成可走边（例如站立且可走/可游 → Walk/Swim；顶上有空间 → Jump/HighJump；可飞 → Fly；可爬墙 → ClimbWalls；遇到可挖方块且开启自动挖掘 → Dig，代价 50000；可乘轨道车/电梯 → EnterVehicle/RideVehicle/RideElevator；可达传送门 → Teleport）。不同生物只改这张能力表（如 Dwarf 构造中开 `ClimbWalls`、`Teleport` 并改代价）。
- 搜索：标准 A*（开放集 `HashSet<MoveState>` + `PriorityQueue` 按 f 出队；`cameFrom`、`gScore` 字典）（`AStarPlanner.cs:168-360`）。`g' = g + GetDistance(a,b,moveType)*CostMultiplier`，`GetDistance = |a-b|² * actionCost + actionCost`（`:713-718`）；`f = g' + weight * (goal.Heuristic(v) + (非载具 ? 100 : 0))`（`:343`）。`weight` 是加权 A*（1 最优，>1 次优但快）。每 10 次扩展调用一次 `continueFunc` 支持取消（`:255`），超过 `maxExpansions` 返回 `MaxExpansionsReached`。
- 目标用 `GoalRegion` 抽象：`AdjacentVoxelGoalRegion2D`、`VoxelGoalRegion`、`SphereGoalRegion`、`EdgeGoalRegion`（`PlanAct.GetGoal`，`Tools/Planning/`）。`FindPath` 会在 `goal.IsReversible() && OpennessHeuristic(goal) < OpennessHeuristic(start)` 时尝试反向搜索（`AStarPlanner.cs:674`）。规划前还会从玩家派系 `OwnedObjects` 建局部 `OctTreeNode` 以便枚举传送门（`:179-184`）。
- 线程化：`PlanService : Service<AstarPlanRequest, AStarPlanResponse>`（`Tools/Planning/PlanService.cs:73-109`，线程数 `NumPathingThreads=2`），请求携带 `PlanSubscriber`，服务线程在每次取消检查时验证订阅者仍有效；`CreatureAI` 反序列化时重建订阅（`CreatureAI.cs:47-51`）。

## 5. 宏观系统

### 5.1 派系、公司与劳动力市场

- `Faction`（`World/Economy/Factions/Faction.cs:12-25`）是运行时派系容器：`ParentFactionName/ParentFaction` 指回 Overworld 的派系描述，`Economy: Company` 管资金，`Minions: List<CreatureAI>` 管成员，`OwnedObjects: List<GameComponent>` 管归属物，另有 `TradeEnvoys`、`WarParties`、`Threats`。文件头注释自承需拆分（"Need to trim and refactor, see if can be split into normal faction / player faction." `Faction.cs:11`）。
- **公司经济**：玩家派系初始资金 300（`WorldManager-Loading.cs:342`）；`Company` 仅 `Funds` + `Information` + `Faction`（`Economy/Company.cs:5-17`）。每日事件 `Time.NewDay += time => PayEmployees()`（`WorldManager-Loading.cs:222` 载入路径、`:369` 新游戏路径）。`PayEmployees`（`World/WorldManager-Employees.cs:97-140`）遍历玩家所有员工：过度资历者获 -10 心情 Thought；清除旧的"已付薪"Thought；累加薪资，若累计 `>= Economy.Funds` 则公告"没钱了"并给欠薪 Thought（`DwarfAI.OnNotPaid`，`DwarfAI.cs:609-622`，欠薪越久 -25×天数）；否则 `AddMoney` 并发薪。`CollectPay` 行为是员工从公司金库取钱的动作（`Economy/Payroll/CollectMoney.cs:38-66`），模拟"公司→员工钱包"的现金流转。
- **招聘/解雇**：`Hire` 按关卡与 `Applicant.Level.Pay*4` 预付 4 小时薪水并把到岗时间压入 `PersistentData.NewArrivals`（`WorldManager-Employees.cs:23-37`），`WorldManager.Update` 每帧检查 `Time.CurrentDate >= ArrivalTime` 后 `HireImmediately` 在 Balloon Port 生成矮人（`:39-78`）；`FireEmployee` 退 4 小时薪水（`:80-85`）。还实现了监管上限：`CalculateSupervisionCap = Σ(管理岗 Intelligence) + 4`，`RequiresSupervision` 职业计数不得超过它（`:87-95`）——这是一种轻量的"组织管理学"规则，而非单纯人口上限。
- **Prestige/等级**：`CreatureStats.XP/LevelIndex` 与 `CreatureClass.Levels[]`（`Name/Pay/XP/BaseStats/ExtraWeapons/HealingPower`，`Components/AI/CreatureClass.cs:9-41`）；升级 `LevelUp` 替换 base stats 并追加武器（`CreatureStats.cs:139-156`）；`DwarfAI.AddXP` 在 `IsOverQualified` 时公告"想升职"（`DwarfAI.cs:551-573`）。

### 5.2 贸易、政治与战争

- **贸易**：`TradeEnvoy : Expedition`（`Economy/Factions/TradeEnvoy.cs:16-34`）带 `TradeMoney`、`TradeGoods`、`WaitForTradeTimer`、`TributeDemanded`，由 `TradeEnvoys` 列表在 `Faction.Update` 中逐帧推进（`Faction.cs:61-63`）；交易 UI 是 `TradeState/TradePanel.cs`（440 行）与 `Balance.cs` 的横条，由 `TradeYarnCommand` 接入 Yarn 对话脚本。
- **政治**：`Politics`（`Economy/Factions/Politics.cs:12-36`）以 `Feeling` 标量 + 最多 8 条 `RecentEvents` 表示关系；`GetCurrentRelationship` 阈值 `<-0.5` Hateful、`<0.5` Indifferent、否则 Loving（`:38-49`）。`Initialize` 对每对派系：同族 +0.5；种族 `NaturalEnemies` 命中则 -10 并置 `IsAtWar=true`；`GoodWill` 低于 -0.8 同样开战（`:58-130`）。`Overworld.Politics` 以按字典序拼接的 `"A & B"` 为键按需创建（`Overworld.cs:57-69`）。`OverworldFaction.GoodWill` 是玩家行为对派系的累计好感（`OverworldGenerator.GenerateFactionColors` 中以 `100*GoodWill` 展示，`OverworldGenerator.cs:96-107`）。
- **战争/使节事件**：`World/Events/` 下 `SpawnWarPartyEvent`、`SpawnTradeEnvoyEvent`、`PlagueEvent`、`SpawnEntityEvent` 均由 JSON 实例化（如 `DwarfCorpContent/World/Events/SendTradeEnvoy.json` 含 `PartyFaction`、`FactionFilter{Hostility,Specification,Claim}`、`TributeDemanded`、`Difficulty=-10`、`AllowedTime=OnlyDayTime`、`CooldownHours=4`——`$type` 字段在 `TypeNameHandling.Auto` 下反序列化为具体 C# 子类）。这是"内容定义事件、代码只提供事件类型骨架"的典型数据驱动。

### 5.3 事件调度器：难度预算模型

`Events.Scheduler`（`World/Events/Scheduler.cs:10-148`）是本项目最值得单独拎出的宏观设计：

- 状态：`CurrentDifficulty=5`、`TargetDifficulty=5`、`MaxDifficulty=30`、`DifficultyDecayPerHour=0.5`、`MaxForecast=2`、`MinSpacingHours=1`、`MaxSpacingHours=4`、`MinimumStartTime=8`、`Forecast: List<EventEntry{Event, Date}>`、`ActiveEvents`。
- 每游戏小时（`Update` 按 `now.Hour` 去重，`:122-147`）：`TargetDifficulty = 0.1*MaxDifficulty + 0.9*TargetDifficulty`（向 3 缓慢收敛）；`CurrentDifficulty = max(Current-0.5, 0)`；到期的 `Forecast[0]` 被 `PopEvent → ActivateEvent`：`CurrentDifficulty += event.Difficulty`（`Difficulty=-10` 的贸易使节实际上**降低**当前难度，为后续更硬的事件腾出预算）并 `Trigger(world)`。
- 补充预告 `AddRandomEvent`（`:82-119`）：用 `ForecastDifficulty(now)` 预测（对未来每项先按小时衰减再累加其 Difficulty，`:49-63`），在"`forecast + event.Difficulty <= TargetDifficulty`"的事件里按 `Likelihood` 加权抽签（最多 100 次重试）；排除与上一条同名；`CombatModifier==0`（和平难度）时只抽 `SpawnOnTranquil`；时间按 `MIN_START + randInt(1,4)` 或"上一条日期 + CooldownHours + randInt(1,4)"，并按 `AllowedTime` 推迟到白天/夜晚。
- 触发条件与产出：事件触发由游戏小时驱动；预告会被显示在控制台 "FORECAST" 面板（`PlayState-Input.cs:415-418`）。这样"怪物袭击/商队"不是纯随机炸弹，而是有上限、有冷却、按难度预算排队。

### 5.4 怪物、气候、语言与外交杂项

- `MonsterSpawner`（`World/MonsterSpawner.cs:11-153`）维护 `SpawnFactions` 与 `SpawnEvent` 队列，`Update` 检查 `World.CanSpawnWithoutExceedingSpeciesLimit` 后经 `SpawnFaction.GenerateRandomSpawn(num, pos)` 在地表下寻体素生成；`Faction.GenerateRandomSpawn` 依 `Race.CreatureTypes` 随机选实体并转移效忠（`Faction.cs:154-180`）。
- 天气 `Weather`（`World/Weather/Weather.cs:11-98`）：`CurrentWind` 是时间函数 `(sin(t*0.001), 0, cos(t*0.0015))` 归一化；`CreateForecast` 依 Overworld 的 `Rainfall` 采样生成未来若干天的 `Storm{Type=Rain/Snow, Intensity, WindSpeed}`；`WorldRenderer` 把 `CurrentWind` 传给着色器做植被摆动（`WorldRenderer.cs:386-388`）。
- 语言/文本：`LanguageGenerator/TextGenerator.cs`（378 行）与 `Language.cs` 用模板原子串随机生成人名、世界名、食物名（如 `_makeMeal` 用 `Templates.food`，`ResourceLibrary.cs:144-152`）；`Dwarf.Stats.FullName = TextGenerator.GenerateRandom("$firstname", " ", "$lastname")`（`Dwarf.cs:43`）。
- 对话：`CreatureAI.Chat`（`CreatureAI.cs:735-813`）把世界、员工、心情"怨言/好事"、性格（由 `RandomSeed` 定）、工资、公司名写入 `Yarn.MemoryVariableStore`，再 `GameStateManager.PushState(new YarnState(...))` 进入 YarnSpinner 脚本对话；这是把"员工状态"映射为对话变量的直接样本。

**本章发现**：
1. 宏观层与微观层的耦合点几乎全部经过 `Overworld` 上暴露的字段/查询：`DefaultTaskPriorities`（任务默认优先级，`TaskManager.AddTask` 读取）、`Natives/ Politics`（难度、事件派系过滤）、`InstanceSettings.Origin`（体素↔Overworld 坐标换算）。这意味着"改变世界规模/难度"只需改 Overworld 与 Library，而无需动 AI 代码。
2. 经济是"现金流"而非"资源换算"：钱只存在于 `Company.Funds` 与 `CreatureStats.Money`，发薪/收钱以 `CreatureAct` 表现（`CollectPay`、`DepositMoney`），资源价值仅在交易与统计中出现（`TrackStats` 的 "Resource Value" `WorldManager.cs:176`）。
3. 事件系统的难度预算与冷却（`Scheduler.cs:12-30, 82-119`）可直接迁移为 WorldBox-like 的"世界事件导演"（Director）。

## 6. 关键数据模型与数据结构

### 6.1 区块与体素（SoA + 值句柄）

**`VoxelData`（`World/Voxels/VoxelData.cs:12-41`）字段表：**

| 字段 | 类型 | 长度/布局 | 语义与位域 |
| --- | --- | --- | --- |
| `Types` | `byte[]` | 4096 | 体素类型 ID（0=空；索引 `Y*256+Z*16+X`，y 最外层/x 最内层） |
| `Grass` | `byte[]` | 4096 | `[1111 0000]` 草型(0–15) + `[0000 1111]` 衰减计数（`VoxelConstants.cs:30-37`） |
| `Decal` | `byte[]` | 4096 | 低 5 位贴花类型（0–31），高 3 位空闲（`:39-44`） |
| `Liquid` | `byte[]` | 4096 | `[11]` 液体类型(None/Water/Lava) + `[6 bit]` 液面 0–8（`:63-67`） |
| `RampsSunlightExploredPlayerBuilt` | `byte[]` | 4096 | 低 5 位坡道(0–31)；bit5 阳光；bit6 已探索；bit7 玩家建造（`:46-61`） |
| `LiquidPresent` | `int[16]` | 每 y 一层 | 该层非空液体格计数（0 则跳过该切片；由 LiquidType setter 维护） |
| `VoxelsPresentInSlice` | `int[16]` | 每 y 一层 | 该层实心体素计数（草更新跳过空层） |
| `SliceCache` | `RawPrimitive[16]` | 每 y 一层 | 该 y 层已构建的网格缓存（锁 `Data.SliceCache` 访问） |

- 选型理由：5×4096=20KB/区块的紧凑字节 SoA，使网格构建按切片扫描时访问模式连续；`VoxelHandle` 缓存 `_cache_Chunk` 引用与 `_cache_Index`，每次属性读写只做一次数组下标（`VoxelHandle.cs:26-72, 163-334`）。[推断] 代价是句柄持有裸指针式缓存：任何把体素句柄跨区块重建保存下来的代码在反序列化后依赖 `[OnDeserialized]` 重新 `UpdateCache`（`:114-118`）。
- `VoxelHandle` 本身字段表：`Coordinate: GlobalVoxelCoordinate`（公共只读，`readonly`，`:79`）；`_cache_Chunk: VoxelChunk`、`_cache_Index: int`、`_cache_Local_Y: int`（`[JsonIgnore]`，`:17-24`）。等值比较只用 `Coordinate`（`:134-158`），`GetHashCode` 用坐标哈希，因此可安全做字典键（如 `DesignationSet` 用独立打包键 `GetVoxelQuickCompare` 以省 GC）。

**`ChunkFile`（`AssetManagement/GameSave/ChunkFile.cs:17-97`）字段表：**

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `ID` / `Origin` | `GlobalChunkCoordinate` / `GlobalVoxelCoordinate` | 区块坐标与原点 |
| `Liquid/Types/GrassType/RampsSunlightExplored/Decals` | `byte[]` | 与 `VoxelData` 五数组一一对应（JSON 中为 base64） |
| `VoxelTypeMap/GrassTypeMap/DecalTypeMap` | `Dictionary<int,string>` | 保存时记录"ID→名字"；加载时 `Remap` 重新映射到当前内容库 ID（`:54-71`） |

版本迁移思路是"**按名字重映射数字 ID**"而非保存 schema 版本：`Remap` 只在 `StoredMap` 与 `NewMap` 同名项 ID 不同时建替换表并线性扫一遍体素数据；存的类型已不存在则保留旧 ID（可能落到别的类型，[推断] 属边界缺陷）。区块体数据本身不含版本号；版本校验只在 `Metadata.Version` 级（`WorldManager-Loading.cs:106-107`）。

### 6.2 组件与任务

**`GameComponent`（`Components/GameComponent.cs:16-200`）字段表：**

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `Name` | `string` | 调试/序列化名 |
| `GlobalID` | `uint` | 全局唯一 ID（`ComponentManager.MaxGlobalID++` 分配，`:188-197`） |
| `ParentID` / `CachedParent` | `uint` / `GameComponent` | 父引用序列化为 ID，惰性解析（`:22-43`） |
| `Flags` | `[Flags] enum Flag : 0` | `Visible=1, Active=2, Dead=4, ShouldSerialize=8, RotateBoundingBox=64, DontUpdate=128` |
| `Tags` | `List<string>` | 字符串标签（"Dwarf"、"Teleporter"、"Train"、"Research" 等） |
| `SerializableChildren` / `Children` | `List<uint>` / `List<GameComponent>` | 前者仅序列化期使用（`:47-72`） |
| `World` / `Manager` | `WorldManager` / `ComponentManager` | `[JsonIgnore]`，反序列化由 `StreamingContext` 注入 |

- `ComponentManager` 的 `Dictionary<uint, GameComponent>` 在 `Update` 中只遍历"相机周围 128 格包围盒内与区块 `RootEntities` 相交的根实体"（`ComponentManager.cs:253-265`），因此组件树的更新成本与相机附近的实体数相关，与全图实体数无关。移动/跨区块时通过 `WorldManager.AddGameObject/RemoveGameObject` 把实体登记进所覆盖区块的 `HashSet`（`World/WorldManager-OctTree.cs:11-82`）。

**`Task`（`TaskManagement/Task.cs:9-55`）字段表：**

| 字段 | 类型 | 默认/语义 |
| --- | --- | --- |
| `Category` | `TaskCategory`（位标志，`Enums.cs:17-46`） | Dig/Chop/Harvest/Attack/BuildBlock/BuildZone/CraftItem/TillSoil/Gather/Wrangle/Plant/Research/Guard/Brew… |
| `Priority` | `TaskPriority` | NotSet=-1, Eventually=0, Low=1, Medium=2, High=3, Urgent=4 |
| `MaxAssignable` | `int` | 默认 1；如 `KillVoxelTask` 为 3 |
| `AssignedCreatures` | `List<CreatureAI>` | 已分配者；`CleanupInactiveWorkers` 清死/非激活 |
| `Name` | `string` | **兼任身份键**（`Equals/GetHashCode` 基于 Name，`:26-30`；`AddTask` 弃同名） |
| `BoredomIncrease` / `EnergyDecrease` | `float`（每秒） | 执行时对无聊/精力的修正 |
| `AutoRetry` / `ReassignOnDeath` / `WasCancelled` | `bool` | 失败重试策略、主人死亡后是否回队列（`CreatureAI.Cleanup`，`:715-726`） |
| `FailureRecord` / `Hidden` / `Tag` | `FailureRecord` 等 | 失败原因记录、UI 隐藏 |

**`Act`（`TaskManagement/Act.cs:20-70`）**：`Status{Running,Fail,Success}`、`Children: List<Act>`、`IsInitialized`、`[JsonIgnore] Enumerator: IEnumerator<Status>`、`LastTickedChild`、`IsCanceled`。所有叶子/组合节点通过 C# 迭代器实现 `Run()`，`Tick()` 等价于一次 `MoveNext`。`Blackboard`（`TaskManagement/Blackboard.cs`）为键值字典，用于 `PlanAct` 写 `"Path"`/`"NoPath"`、`GoToEntityAct` 写目标句柄等，使同一行为树节点可以参数化复用。

### 6.3 容器与内存布局小结

| 数据 | 容器 | 原因/代价 |
| --- | --- | --- |
| 全图区块 | 平坦数组 `VoxelChunk[]`，`(Y*dimX + Z)*dimX + X` | O(1) 下标、缓存友好；`VoxelHandle` 可内联索引（`ChunkManager-Data.cs:21-26, 60-65`） |
| 实体 | `Dictionary<uint, GameComponent>`（组件管理器）+ 每区块两个 `HashSet<GameComponent>` | 按 ID 查 + 按空间查；`HashSet` 去重但对象指针开销大 |
| 任务/设计 | `List<Task>` 线性扫；`Dictionary<ulong, List<VoxelDesignation>>` | 实现简单；O(N) 扫描靠每帧 2048 窗口与优先级过滤缓解 |
| 寻路 open/closed | `PriorityQueue<MoveState>` + `HashSet<MoveState>` + `Dictionary<MoveState, …>` | 标准 A*；每请求新建，委托给线程池 |
| 实例化渲染 | 每类型 `FixedInstanceArray`（`List<InstanceData>` + 排序缓冲） | 按距离排序、每 1–2 秒重排（`sortTimer`） |
| 内容库 | 各 `Library` 静态 `Dictionary<string, T>` + `List<T>`（按 ID 排序） | 以名称为主键；`VoxelType.ID` 在加载时按 JSON 目录顺序重编（`VoxelLibrary.cs:74-110`） |

## 7. 架构范式与解耦机制

- **主导范式是"OOP + 组件组合树 + 协程行为树 + 数据驱动 + 少量服务化线程池"，不是 ECS**：[归纳] 没有系统—组件注册表，只有 `UpdateSystems`（`EngineModule`）这种粗粒度模块钩子；组件之间通过 `Parent.EnumerateAll().OfType<T>()` 查找而非组件位掩码。好处是每个实体（树、门、灯、矮人、怪物）可以有不同的组件组合与 `CreateScript` 任务脚本；代价是每帧每实体一次树遍历查找、对象引用环与序列化图复杂（`FileUtils.GetStandardSerializer` 用 `PreserveReferencesHandling.Objects` + `ReferenceLoopHandling.Serialize`，`FileUtils-SaveJson.cs:47-69`）。
- **解耦机制 1：`WorldManager` 是 pure hub**。所有子系统字段挂在一个 partial 类上（`WorldManager.cs:21-74`、`-Zones.cs`、`-Resources.cs`、`-OctTree.cs`、`-Employees.cs`、`-Saving.cs`、`-Loading.cs`）。没有接口隔离，则单测困难；但 `partial` 分文件使"每块子系统一个文件"可读性尚可。[推断] 迁移时应保留"World 作为服务定位器"的便利，用接口或系统列表替代静态字段。
- **解耦机制 2：任务/行为与领域逻辑分离**。`Task`/`Act` 只调用 `Library`、`World`、`Creature` 的公开属性；具体"如何挖"在 `KillVoxelAct`，"如何换工作"在 `TaskManager`；`CreatureAI.PreEmptTasks` 只关心 `Priority` 与 `IsFeasible`。新任务只需要新建一个 `Task` 子类并在 `CreateScript` 里拼行为树。
- **解耦机制 3：数据驱动的 `Library` 静态分部类**。Voxel/Biome/Resource/Class/Race/Species/Craft/Zone/Designation/Event/Difficulty/Equipment 各自一个 `.cs`，在首次 `Initialize*()` 时 `FileUtils.LoadJsonListFromDirectory<T>(路径, null, 取名函数)`（如 `VoxelLibrary.cs:73-76`、`ResourceLibrary.cs:20-32`）。内容 JSON 的目录与 C# 类型字段一一对应（如 `Miner.json` 的 `Actions` 位标志字符串经 `StringEnumConverter` 解析）。
- **解耦机制 4：属性/特性驱动的扩展点**。`AssetManager.EnumerateModHooks(AttributeType, ReturnType, ArgumentTypes)`（`AssetManager.cs:136-151`）扫描所有已加载程序集（主程序 + mod）的静态方法并按特性 + 签名匹配，被用于 `[EntityFactory]`（`EntityFactory.cs:35-46`）、`[UpdateSystemFactory]`（`WorldManager-Loading.cs:163-164`）、`[ContextCommand]`（`PlayState.cs:87-88`）；`[MetaResourceFactory("Ale")]` 则在 `ResourceLibrary.cs:70-113` 用反射注册到 `MetaResourceFactories` 字典，处理烹饪/酿酒的派生资源。
- **事件/消息**：`GameComponent.ReceiveMessageLater` 在帧末递归分发（`ComponentManager.cs:176-186, 280-290`）；体素变化事件 `VoxelChangeEvent` 由 `ChunkManager.NotifyChangedVoxel` 排队（`ChunkManager.cs:73-81`）；`WorldTime` 的 `Dawn/NewNight/NewDay` 是普通 C# event（`WorldTime.cs:21-28`）。没有通用全局事件总线。
- **服务化**：`Service<TReq, TRes>`（`Tools/ServiceArchitecture/Service.cs`）给出请求队列 + 工作线程 + 订阅者清理的通用模板，`PlanService` 是唯一主要实现（`PlanService.cs:73-109`）。

## 8. 性能优化、并发与 GPU

- **分块与脏切片缓存**：区块 16³；网格按 y 切片缓存在 `VoxelData.SliceCache[16]`，`VoxelHandle.InvalidateVoxel` 只失效对应 y 层及相邻区块的边界切片（`VoxelHandle.cs:463-507`）；`VoxelListPrimitive.InitializeFromChunk` 对缓存命中的切片直接复用 `RawPrimitive` 并 `RawPrimitive.Concat`（`VoxelListPrimitive.cs:192-236`）。这使"挖一格只重建 1 层"。
- **只重建可见区块 + LRU 淘汰**：`ChunkRenderer.Update` 每帧用视锥求交 `GetChunksIntersecting` 维护 `RenderList`，新可见区块 `InvalidateChunk`，不可见区块置 `Visible=false`、`RenderCycleWhenLastVisible` 记录最近可见周期（`ChunkRenderer.cs:87-132`）；重建线程跳过 `!chunk.Visible`，`liveChunks` 超过 `MaxLiveChunks=10` 时按最久可见排序丢弃最早者的 GPU primitive（`ChunkManager.cs:177-192`）。这是"几何缓存受内存上限约束"的显式 LOD 变体。
- **增量/延迟处理**：`ComponentManager.Update` 的 `AddRemove()` 与 `ReceiveMessage()` 延迟到帧末（`ComponentManager.cs:276-308`）；`ChunkManager.UpdateChunks` 每 0.1 游戏秒处理一个区块的草（`ChunkUpdate.cs:14-27`）；`TaskManager.Update` 每帧 2048 条的滑动窗口（`TaskManager.cs:109-136`）。
- **休眠**：`Physics.AllowPhysicsSleep=true`，`Velocity.LengthSquared()<0.05` 持续 5 真实秒则 `IsSleeping=true`（`Physics.cs:97, 130-155`）；`ComponentManager` 中注释掉了 4 个实体变换更新线程（`ComponentManager.cs:83-90`），改为主线程单次 `ProcessTransformChange`。
- **实例化渲染**：`InstanceRenderer` 以字符串类型名索引 `InstanceGroup`；`FixedInstanceArray` 在 `HardwareInstancingSupported` 时用 `DynamicVertexBuffer` + `InstancedVertex.VertexDeclaration` + `DrawInstancedPrimitives`（`FixedInstanceArray.cs:204-214, 255-303`），不支持则回退为逐实例 `effect.World = instance.Transform; DrawIndexedPrimitives`（`:216-244`）；实例按距离排序并定时重排（`:150-170`）。`TiledInstanceGroup` 用 1024 槽位缓冲（`InstanceQueueSize=1024`，`TiledInstanceGroup.cs:22`）与纹理图集合并多图，给草叶/微粒等"大量小四边形"用。
- **动态光上限**：`WorldRenderer.FillClosestLights` 每帧把所有 `DynamicLight` 按与相机距离排序，只取最近 15 盏写进 `LightPositions[16]`，其余置零（`WorldRenderer.cs:237-267`）；`Shader.CurrentNumLights` 限制循环次数。
- **并发风险（实测于代码）**：`RebuildVoxelsThread` 调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)` 与 `Primitive.Dispose()`（`ChunkManager.cs:178-190`；`VoxelChunk.cs:105-127`），`AutoScaleThread` 同时遍历所有区块读写液体数据；两者与主线程 `ChunkRenderer.Render → chunk.Render` 共享 `PrimitiveMutex`，而水线程与主线程之间只有 `SliceCache` 的 `lock`（`VoxelChunk.cs:35-39`）——没有全局世界锁。[推断] 这在 XNA/DirectX9 下能跑是因为多数 GPU 资源创建恰好被延迟/序列化，但在并发渲染环境下属于高度脆弱点，不建议照搬到现代引擎。
- **没有 SIMD/Job System/GPU 模拟**；多线程仅用于：区块网格重建、水更新、草更新、路径规划、世界生成与存档 I/O（见 §2.3 表）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档流程与格式

- 触发：手动存档（`PlayState-GUI.cs:280`）与自动存档（`PlayState-Input.cs:380-383`，`AutoSaveTimeMinutes=20`）；均调用 `WorldManager.Save`，暂停世界并压入 `WaitState`，在独立线程执行 `SaveThreadRoutine`（`WorldManager-Saving.cs:14-63`）。
- 落盘目录：`<游戏目录>/Saves` 默认由 `DwarfGame.GetSaveDirectory()` 给出（`DwarfGame.cs:128-134`），实际路径为 `Worlds/<Overworld.Name>/<originX-originY>/`（`Overworld.GetInstancePath`，`Overworld.cs:25-28`；`WorldManager-Saving.cs:33-41`）。每次存档写入：
  1. `NewOverworldFile`（Overworld 宏观数据，可能含 PNG 纹理）；
  2. `Metadata.json`（`MetaData`：版本、时间、`RendererSettings`、相机、玩家公司等，`WorldManager-Loading.cs:93-103`）；
  3. `World.json`（`PlayData`：`Components: ComponentSaveData{SaveableComponents, RootComponent}`、`Tasks`、`PersistentData`、`Camera`、`Stats`、`Factions`、`ConversationMemory`、`TutorialSaveData`，`WorldManager-Loading.cs:179-235`）；
  4. `Chunks/X_Y_Z.chunk`（每个区块一个 JSON，含 5 个 byte 数组和 3 张 ID→名映射表，`SaveGame.cs:26-32`；`ChunkFile.cs:17-52`）；
  5. `screenshot.png`（128×128 缩略图，渲染线程在 `WorldRenderer.Screenshots` 消费，`WorldManager-Saving.cs:44-51`）。
- 序列化器（`AssetManagement/FileUtils-SaveJson.cs:13-70`）：Newtonsoft.Json，`TypeNameHandling.Auto`、`TypeNameAssemblyFormat=Simple`、`PreserveReferencesHandling.Objects`、`ReferenceLoopHandling.Serialize`、`ConstructorHandling.AllowNonPublicDefaultConstructor`、`Formatting.Indented`；`StandardConverters` 包含 `BoxConverter/Vector3Converter/MatrixConverter/TextureContentConverter/RectangleConverter/MoneyConverter/ColorConverter/StringEnumConverter/Rail.CompassConnectionConverter/NewAnimationFrameConverter`。`TypeNameSerializationBinder` 把 `$type` 的程序集名映射为 `AssetManager.GetSourceModOfType(type).IdentifierString`，加载时 `GetTypeFromMod(typeName, assemblyName)` 在对应 mod 程序集里解析（`:25-45`），因此 **mod 自定义的组件/任务类型可以被原样写进存档并在重新加载时实例化**（前提是同一个 mod 已启用）。
- 版本控制：`Program.Version` 与 `Program.CompatibleVersions` 白名单校验存档元数据（`WorldManager-Loading.cs:106-107`；`SaveGame.GetLatestSaveFile` 也用它过滤 `:148-160`）；没有自动迁移代码。[推断] 实际兼容性靠"新增字段保持默认值 + 删字段被 Newtonsoft 忽略 + ChunkFile 按名字重映射 ID"来维持。
- 非确定性：没有固定随机种子快照/回放；`MathFunctions.Random` 为全局 `Random`，`ChunkUpdate`/`WaterManager` 的随机由多线程各自取用，且 `Dictionary`/`HashSet` 遍历顺序影响 `TaskManager.GetBestTask` 的同分裁决。因此**不是确定性模拟**，不能做回放或锁步多人。

### 9.2 数据驱动内容库

- 全部内容位于 `DwarfCorpContent/World/` 子目录：`Biomes/`、`Classes/`、`DecalTypes/`、`Designations/`、`Difficulties/`、`Diseases/`、`Events/`、`GrassTypes/`、`Races/`、`ResourceItems/`、`Rooms/`、`Species/`、`Voxels/`（424 个 JSON）及 `DwarfCorpContent/Entities/` 下 100+ 动画 JSON。
- 加载器 `FileUtils.LoadJsonFromAbsolutePath<T>` / `LoadJsonListFromDirectory<T>` / `LoadJsonListFromMultipleSources<T>`（`AssetManagement/FileUtils-LoadJson.cs:10-85`）将目录内所有文件反序列化为 `List<T>` 并以 `Name` 去重。`AssetManager.EnumerateAllFiles` 按 `DirectorySearchList` 顺序枚举（`AssetManager.cs:207-218`），而 `DirectorySearchList` 中已启用 mod 在前、`BaseContent` 在最后（`AssetManager.cs:55-62`）；`LoadJsonListFromDirectory` 采用"重复名不加入"（`FileUtils-LoadJson.cs:62-84`），故**同名 mod 条目优先，覆盖基础内容**（`FileUtils-LoadJson.cs:44-60` 的 `LoadJsonListFromMultipleSources` 注释亦明言 "should be overriden by the mod"）。纹理/模型路径解析同样按 mod 顺序 `ResolveContentPath` 查找（`AssetManager.cs:160-179`）。
- `Library` 采用"惰性初始化 + 一次性静态字典"：各 `InitializeXxx()` 由 `if (XxxInitialized) return;` 守卫（如 `ResourceLibrary.cs:15-32`，`VoxelLibrary.cs:68-111`）；`VoxelLibrary` 在初始化时**按目录枚举顺序重编 VoxelType.ID**（`_empty=0`、`_designation=1`、其余从 2 递增），并校验总数 `<= 256`（`VoxelLibrary.cs:79-108`）。`VoxelType` 字段覆盖图形 UV 瓦片、过渡纹理、资源释放、血量、生成概率、`SpawnClusters`、坡度、`BuildRequirements`、音效资源等（`World/Voxels/VoxelType.cs:22-68`）。
- 资源派生（MetaResource）：`ResourceLibrary` 的 `[MetaResourceFactory("Ale"/"Meal"/"GemTrinket"/"Trinket"/"Bread"/"Normal")]` 静态方法按配方类别把原料合成新 `Resource`（价格/名字/图形/品质带），如 `_makeTrinket` 由原料价值 × 3 × 品质系数（品质 = `(Dexterity+Intelligence)/15 * Rand(0.5,1.75)`，分 7 档命名，`ResourceLibrary.cs:157-197`）。这是"数据定义原子物品 + 少量代码工厂定义组合规则"的折中。

### 9.3 Mod 机制

- 发现：`AssetManager.DiscoverMods` 合并两类来源——Steam 订阅（`SteamUGC.GetItemInstallInfo`）与本地 `GameSettings.LocalModDirectory="Mods"` 下的每个含 `meta.json` 的目录（`AssetManager-ModDiscovery.cs:19-76`；`GameSettings.cs:204-205`）。`ModMetaData` 字段：`Name/Description/PreviewURL/Tags/ChangeNote/SteamID/NeedsUpdateFromSteam/Source/Directory`，`IdentifierString` 对本地 mod 返回 `"/"+Directory`、Steam mod 返回 SteamID 字符串（`ModMetaData.cs:16-50`）。
- 代码 mod：`AssetManager.Initialize` 对每个启用 mod 目录顶层的 `.cs` 文件调用 `ModCompiler.CompileCode(csFiles)`（`AssetManager.cs:71-82`）；编译器用 `CodeDomProvider.CreateProvider("CSharp")`、`GenerateInMemory=true`，引用 `mscorlib/System/System.Core/System.Data.Linq/DwarfCorp.exe/Newtonsoft.Json` 及 XNA 程序集，失败时打印编译错误并返回 null（`ModCompiler.cs:13-70`）。可运行示例 `ManaLampMod/`（`meta.json` + `ManaLamp.cs` + JSON 内容）。
- mod 能做什么：新增/覆盖 JSON 内容（世界规则、物品、房间、事件）；用 `[EntityFactory]` 注册新实体；用 `[UpdateSystemFactory]` 插入每帧系统；`[ContextCommand]` 增加右键命令；其自定义类型可随存档序列化（Binder 机制见 §9.1）。没有脚本沙箱：mod 代码以完整 .NET 权限在游戏进程内运行——单机离线场景可接受，但加载不可信 mod 等于执行任意代码。
- 兼容性约定：官方没有任何稳定 API 文档；README 也说明内容资产不可再分发；mod 元数据与 `$type` 绑定的程序集标识使"禁用一个曾用于存档的 mod"会导致反序列化类型解析回退 `Type.GetType`（`AssetManager.cs:106-121`），[推断] 无法加载其类型。

## 10. 表现层与交互/网络

### 10.1 渲染管线与模拟的耦合

- 渲染与模拟的边界：渲染只读 `World`/`ComponentManager`/`ChunkManager` 状态；`ComponentRenderer.Render` 只调用每个 `GameComponent.Render`（`Components/Systems/ComponentRenderer.cs:41-69`）；`WorldRenderer.Update` 每帧做相机、天空时间、动态光收集与 `ChunkRenderer.Update`（`WorldRenderer.cs:144-157`）。
- **固定顺序管线**（`WorldRenderer.Render`，`WorldRenderer.cs:283-490`）：
  1. 用 `Camera.GetDrawFrustum()` 从区块索引枚举可见组件（`:290-292`）；
  2. 计算 `lastWaterHeight`（遍历所有区块找最高含水 y，注释自嘲 "Seriously, every single frame??" `:306-313`）；
  3. `WaterRenderer.DrawReflectionMap`（反射相机矩阵 `GetReflectedCameraMatrix`，`:175-187, 322-324`）；
  4. **SelectionBuffer 通道**：把地形网格、组件、实例化物体用 ID 颜色画到离屏 RT，供鼠标点选查询（`:327-364`；`Graphics/SelectionBuffer.cs`；`ComponentManager.FindRootBodiesInsideScreenRectangle` 读取，`ComponentManager.cs:155-174`）；
  5. 主通道：`GraphicsDevice.Clear(FogColor)` → 天空盒 → `Draw3DThings`（地形区块）→ `Drawer3D.Render`（设计标记框）→ `ComponentRenderer.Render` → `InstanceRenderer.Flush(Normal)` → `WaterRenderer.DrawWater` → `ParticleManager.Render`（`:377-434`）；
  6. 后处理：Bloom（`BloomComponent`，预设 `BloomSettings.PresetSettings[5]`）与 FXAA（`:436-457`）；
  7. 2D 覆盖层：2D 绘图、`IndicatorManager.Render`（飘字/血条等）（`:468-486`）；最后 GUI（`PlayState-Render.cs:46-67`，含小地图 `MinimapRenderer`）。
- **切片视图（2.5D 化 3D）**：用 `MaxViewingLevel`（可逐层升降，`PlayState-Input.cs:337-358`）生成一个裁剪平面 `slicePlane`：`DefaultShader.ClipPlane` + `ClippingEnabled` 把高于该层的世界裁掉，同时 `GhostClippingEnabled` 给上方地形"幽灵半透明"效果（`WorldRenderer.cs:336-345, 389-408`）。这是该项目把 3D 体素世界"读"成 DF 式 2D 切片的关键技巧：同一个世界，玩家平移镜头就可看不同深度。
- **体素网格生成（生产路径）**：`VoxelChunk.Rebuild` 判断 `Debugger.Switches.UseNewVoxelGeoGen`（默认 `false`，`Debugger.cs:37`）→ 走旧 `VoxelListPrimitive.InitializeFromChunk`（920 行，`VoxelListPrimitive.cs`）而不是新的 `GeometryBuilder.CreateFromChunk`（`VoxelChunk.cs:105-127`）。旧路径逐体素按 `BoxPrimitive`（每面 UV 取自地形图集）构建，带 `BuildDesignationGeometry`、坡道角点更新 `UpdateCornerRamps/UpdateNeighborEdgeRamps`、草边缘（fringe）与过渡纹理 `ComputeTransitionTexture`（`VoxelListPrimitive.cs:183-360`）；新路径则是"模板实体（`TemplateSolidShapes SoftCube/HardCube/LowerSlab`）+ 面剔除 `FaceCullType` + `VertexLighting` 缓存 + 切片缓存"的通用网格器（`Voxels/ChunkBuilder/GeometryBuilder.cs:19-143, 235-298`）。两套并存是半成品重构的直接证据。
- **批处理**：地形=每区块一个 `GeometricPrimitive`（逐区块 draw call，带 `PrimitiveMutex`）；实体=组件各自 `Render`（`LayeredCharacterSprite` 等）；大量重复小物件（植被/石英/粒子）走实例化（§8）；GUI 用 `TextureAtlas` 合并图集 + 自研 `Gui.TileSheet`。

### 10.2 表现层特点：分层精灵与程序化外观

- 矮人的外观不是建模，而是 `Components/Graphics/LayeredSprites/` 的分层 2D 精灵（`DwarfBuilder`、`DwarfLayerLibrary`、`DwarfLayerStack`）：`Dwarf.CreateCosmeticChildren` 中 `DwarfSprites.DwarfBuilder.CreateDwarfCharacterSprite(manager, Stats)`（`Dwarf.cs:144`），按职业/装备/调色板叠加 `layer-types.json`、`palettes.json`、`dwarf-animations.json` 等环境定义（`DwarfCorpContent/Entities/Dwarf/Layers/`）。`LayeredSimpleSprite`/`LayeredCharacterSprite` 做逐层绘制与动画切换；`Creature.CurrentCharacterMode` setter 根据动画是否存在选择对应动画名（`Creature.cs:102-118`）。[推断] 这样做是因为 3D 低模与骨骼动画成本高，而 2D 分层能表达"装备变化即外观变化"。
- **UI**：自研 `DwarfCorp/Gui/`（`Root`/`Widget`/`TileSheet`/`TextureAtlas`/`AutoGridPanel` 等，`DwarfGame.cs:220-243` 初始化 Gum 输入与 `ConsoleGui`），`PlayState-GUI.cs` 1676 行负责主界面、工具条、员工面板、小地图、调试控制台（`ConsoleGui` 可切换显示 `FORECAST` 难度预告，`PlayState-Input.cs:409-418`）。
- **选择与工具**：`VoxelSelector`（体素框选/拖拽，`Player/VoxelSelector.cs`）与 `BodySelector`（基于 `SelectionBuffer` 读取鼠标下 ID），由 `PlayState` 绑定到 `CurrentTool`；工具集在 `Player/Tools/`、`Player/Crafting/`、`World/Rail/`（铁轨工具）、`Play/GodMenu.cs`（上帝菜单）。
- **网络**：完全不适用——单机游戏，无多人同步、无回滚/确定性网络；唯一的"远程"交互是 Steam 创意工坊 mod 订阅（`AssetManager-ModDiscovery.cs:21-33`）。存档只用于本地继续游戏与自动备份。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（直接决定世界模拟的骨架）

1. **16³ SoA 区块 + 位打包体素 + 值类型句柄**
   - 为什么：WorldBox-like 需要大范围可编辑地形；SoA 让"按切片扫描网格"与"按字段读写"都缓存友好，位打包把每体素压到 5 字节，`VoxelHandle` 缓存区块指针后每次访问 O(1)（`World/Voxels/VoxelData.cs:16-40`；`VoxelHandle.cs:26-72, 163-334`；`VoxelConstants.cs:10-76`）。
   - 落地要点：`struct VoxelHandle { Coord; VoxelChunk chunk; int index; byte localY; }`；区块存储用 `byte[] Types/Grass/Decal/Liquid/Flags`；维护每层 `LiquidPresent[]/VoxelsPresentInSlice[]` 让下游跳过空层（`ChunkUpdate.cs:32-35`；`WaterManager.cs:159`）。对 2D WorldBox-like 可退化为 `Chunk(16×16)`+单层数组，但句柄缓存与空层跳过应保留。
   - 适配代价：低；需改坐标/切片为 2D 或 2.5D。
   - 注意：WorldBox-like 实体远多于 DwarfCorp（成百上千单位），应把 `VoxelHandle` 的 `[OnDeserialized]` 重建缓存替换为"句柄只存全局坐标、访问时查区块"或引入世代/版本号校验，避免悬垂缓存 [推断]。

2. **"体素数据 → 切片网格缓存 → 可见区块"三级渲染缓存**
   - 为什么：挖掘/建造必须只重建受影响切片；`VoxelData.SliceCache[16]` 按 y 层缓存 + 邻区块边界切片失效（`VoxelHandle.cs:463-507`；`VoxelListPrimitive.cs:183-242`），渲染端只画视锥内的 `RenderList`（`ChunkRenderer.cs:87-132`）。
   - 落地要点：`InvalidateVoxel` 只失效 (chunk, y) 与边界邻居的同层；重建线程只处理 `Visible` 区块；GPU 缓冲数量上限 `MaxLiveChunks`（`ChunkManager.cs:177-192`）。2D 可简化为"每区块一块网格 + 改一格重建整块，配合 LRU/脏列表合并"。
   - 适配代价：低—中。关键是把重建放工作线程，但**GPU 上传回到主线程**（见第 12 章对 DwarfCorp 做法的警示）。

3. **"任务 + 标记"与"行为树（协程）"的分层 AI**
   - 为什么：全局决策（去哪、做什么）与局部执行（怎么走过去、怎么挥镐）频率与失败模式完全不同。`Task` 负责 `IsFeasible/ComputeCost/IsComplete/CreateScript`（`TaskManagement/Task.cs:9-55`）；`Act` 是 C# 迭代器协程，`Tick()` 即 `MoveNext`，可任意挂起等待寻路/动画/计时（`Act.cs:20-70`；`Select.cs:37-59`）。
   - 落地要点：`class Task { Category; Priority; MaxAssignable; Assigned; ComputeCost(); IsFeasible(); CreateScript() }`；`class Act { IEnumerable<Status> Run() }` + `Select/Sequence/Parallel/Repeat/Wait`；`Blackboard` 在节点间传路径与目标。WorldBox-like 的大规模"小人"可保留该结构，但把 `GetBestTask` 的 O(N) 扫描换成"按类别/地块分桶 + 优先队列 + 缓存成本"。
   - 适配代价：低（纯代码模式，无引擎依赖）。

4. **异步、可取消、加权 A* 寻路服务（3D 邻域 + 动作代价）**
   - 为什么：体素世界的寻路慢且必须可被打断；`PlanService` 用固定 2 线程池处理 `AstarPlanRequest`，搜索每 10 次扩展检查订阅是否仍有效（`AStarPlanner.cs:255-261`；`PlanService.cs:73-109`），`weight` 控制最优/速度权衡（`:162-165, 343`）。
   - 落地要点：节点=`VoxelHandle`(+载具状态)；`MoveType` 枚举扩展动作；邻居由 `CreatureMovement.GetMoveActions` 从 3×3×3 邻域生成；`GoalRegion` 抽象目标（相邻/进入/半径/边界，`PlanAct.GetGoal`）；失败后回退贪心局部步进 `ComputeGreedyFallback`（`PlanAct.cs:104-160`）。2D 版可直接用 8 邻域 + 跳/爬能力表。
   - 适配代价：中；但收益大。

5. **数据驱动的 JSON 内容库 + 名称重映射存档**
   - 为什么：WorldBox-like 的核心卖点是海量内容组合；DwarfCorp 的 Voxel/Biome/Resource/Class/Race/Species/Event/Difficulty 全部是 `Library` 加载的 JSON（`Library/*.cs`；`FileUtils-LoadJson.cs:62-84`），而存档只存数字 ID + "ID→名字"映射表（`ChunkFile.cs:26-33, 54-97`），使内容库调整后旧存档仍能尽量迁移。
   - 落地要点：内容目录 + `Dictionary<string,T>`；存档时写名称映射，读档时 `Remap`；配合"按名覆盖"的 mod 层级（先 mod 后 base，同名先到先得，`AssetManager.cs:55-62, 207-218`；`FileUtils-LoadJson.cs:62-84`）。
   - 适配代价：低。

6. **带难度预算与冷却的世界事件导演（Director）**
   - 为什么：`Scheduler` 用 `TargetDifficulty/CurrentDifficulty/DifficultyDecayPerHour/MaxForecast` 排队事件，使"商队/袭击/瘟疫"既不扎堆也不缺席（`World/Events/Scheduler.cs:12-30, 82-148`）。
   - 落地要点：每小时/每回合更新一次；预测时先按时间衰减已有预告再加新事件难度；按 `Likelihood` 加权抽样并过滤 `Difficulty` 超预算者；事件内容写在 JSON（`DwarfCorpContent/World/Events/*.json`）。可直接作为 WorldBox-like 的"宏观事件引擎"。
   - 适配代价：低。

### Should（显著提升质量或省力）

7. **需求-心情-想法聚合**：`Status` 五个需求（Hunger/Energy/Happiness/Health/Boredom）带 `Satisfied/Dissatisfied/Critical` 阈值（`CreatureStats-Status.cs:13-67`）；`DwarfThoughts` 用 `Happiness = 50 + Σ 到期 Thought` 计算（`DwarfThoughts.cs:58-66`），并驱动罢工/离职（`DwarfAI.cs:458-528`）。实现极简但可解释、可测试；迁移时给每个 Thought 加来源标签与衰减曲线即可。
8. **实体组件树 + 帧末批量增删与消息队列**：`ComponentManager` 把 `AddComponent/RemoveComponent` 延迟到 `AddRemove()`（`ComponentManager.cs:188-204, 292-308`），避免修改遍历集合；`ReceiveMessageLater` 递归派发。任何"实体很多且会互相影响"的模拟都需要这种延迟变更。
9. **空间索引挂在区块上**：`VoxelChunk.Components/RootEntities` 哈希集 + 包围盒迁移（`VoxelChunk.cs:27-28`；`WorldManager-OctTree.cs:11-82`），配合 `EntityUpdateDistance` 只更新相机附近（`ComponentManager.cs:253-265`）。WorldBox-like 可改为每 8×8/16×16 地块的实体桶 + 区域活跃 LOD。
10. **占位/预留机制**：`GameComponent.IsReserved/ReservedFor`（`WorldManager.cs:267-269` 清理死者的预留；`Zone.GetNearestBodyWithTag` 过滤预留 `Zone.cs:86-105`）。这是避免多个矮人同时抢同一张桌子/床/材料的最小手段；WorldBox-like 里对应"多单位争抢资源/配偶/床位"。
11. **3D 世界的 2.5D 切片视图**：`MaxViewingLevel` + 裁剪平面 + 幽灵半透明（`WorldRenderer.cs:336-345, 389-408`；`PlayState-Input.cs:337-358`）。如果我们的世界是 3D 但玩家按 2D 心智游玩，这是比"真 3D 相机"更可读的方案。
12. **SelectionBuffer GPU 拾取**：把 ID 编码为颜色渲染到离屏 RT，再按像素读 ID（`WorldRenderer.cs:327-364`；`ComponentManager.cs:155-174`）。对大量可选实体的点击/框选极省 CPU 遍历。
13. **实例化渲染 + 降级路径**：`FixedInstanceArray` 在有硬件实例化时用 `InstancedVertex`/`DrawInstancedPrimitives`，否则逐实例绘制（`FixedInstanceArray.cs:204-244, 255-310`）；`InstanceRenderer` 以类型名分组 `Flush`（`InstanceRenderer.cs:12-50`）。
14. **物理休眠 + 固定子步上限**：低速 5 秒休眠（`Physics.cs:97, 130-155`），每帧最多 5 个 1/60 子步（`Physics.cs:35-36, 165`）。2D 版可把物理改成自写简单积分，但保留"休眠"与"子步上限"。
15. **内容派生工厂**：`[MetaResourceFactory]` 把"原料+规则→产物"从数据表提升为代码工厂（品质、价格、姓名、图形组合，`ResourceLibrary.cs:106-197`）。适合 WorldBox-like 的"武器/料理/饰品"组合系统。

### Nice（有启发但不必照搬）

16. **Mod 内嵌 C# 编译与 `$type` 绑定**：`ModCompiler` 用 CodeDom 内存编译（`ModCompiler.cs:13-70`），`TypeNameSerializationBinder` 按 mod 标识解析类型（`FileUtils-SaveJson.cs:25-45`）。现代项目应换成 Lua/WASM/数据驱动脚本，而不是信任任意程序集。
17. **`EngineModule`/`UpdateSystemFactory` 钩子列表**：`World.UpdateSystems` 每帧顺序调用（`WorldManager.cs:134, 225-232`；`WorldManager-Loading.cs:163-164`），可做 mod 级系统扩展，但应加异常隔离与耗时统计。
18. **Yarn 对话与变量注入**：`CreatureAI.Chat` 把员工状态映射为对话变量（`CreatureAI.cs:735-808`），启发"用剧情脚本驱动可复用的 NPC 交互"。
19. **分层 2D 精灵拼装角色外观**：`DwarfBuilder.CreateDwarfCharacterSprite`（`Dwarf.cs:144`；`Components/Graphics/LayeredSprites/`）。WorldBox-like 若大量单位用像素小人，可借鉴"装备/职业/调色板分层叠加"而无需每单位一张图。
20. **`Service<TReq,TRes>` 通用请求池**：`Tools/ServiceArchitecture/Service.cs` 可作为"把重计算从主线程剥离"的轻量模板（本仓库仅 `PlanService` 采用）。

## 12. 避坑、失败教训与未竟之处

以下每条都给出真实锚点、触发条件与"迁移时的正确做法"。

1. **`catch (Exception) { }` 静默吞掉更新系统异常**
   - 证据：`World/WorldManager.cs:225-232` 中 `foreach (var updateSystem in UpdateSystems) { try { updateSystem.Update(gameTime); } catch (Exception) { } }`；另有 `Program` 级捕获与 Sentry 上报，但此循环连日志都没有。
   - 触发条件：任一 `EngineModule`（电梯更新系统等）抛异常时表现为"系统悄悄停摆"，无堆栈。
   - 对策：至少记录一次并限频；每个系统独立 try 且带名字与耗时。

2. **后台线程直接创建/销毁 GPU 资源**
   - 证据：`ChunkManager.RebuildVoxelsThread`（`World/Voxels/ChunkManager.cs:147-211`）在后台线程调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)`（`:178`），内部 `new GeometricPrimitive()`、`Primitive.Dispose()`（`VoxelChunk.cs:105-127`），仅用 `PrimitiveMutex`（`VoxelChunk.cs:19, 87-92, 122-126`）与渲染互斥。`Physics.cs:123` 的注释也在质疑游戏线程模型。
   - 触发条件：多区块同时重建时与主线程渲染/Dispose 竞争；在 DX11/OpenGL 核心模式或现代 .NET 上大概率崩溃/闪烁。
   - 对策：工作线程只产出顶点/索引数组（`RawPrimitive`），GPU 缓冲的创建与上传放主线程或渲染线程队列（WorldBox-like 2D 网格量小更应直接主线程）。

3. **`WorldTime.Update` 使用 `TimeSpan.Milliseconds` 而非 `TotalMilliseconds`**
   - 证据：`World/WorldTime.cs:63-71`：`CurrentDate.Add(new TimeSpan(0,0,0,0,(int)(t.ElapsedGameTime.Milliseconds * Speed)))`。`Milliseconds` 是 0–999 的毫秒分量，当 `ElapsedGameTime` ≥1 秒（卡顿恢复或高倍速+大 dt）时丢失整秒部分。
   - 触发条件：单帧 dt 超过 1 秒（加载后首帧、窗口拖拽、`Speed` 高且帧率低），游戏时钟会"倒车/跳变"。
   - 对策：用 `TotalMilliseconds`（取 double 再截断）。

4. **任务用 `Name` 当唯一 ID**
   - 证据：`TaskManagement/TaskManager.cs:33-34` 的 TODO 明说 "do not depend on task name as ID"，随后 `if (!Tasks.Any(t => t.Name == task.Name))`；`Task.cs:27-30` 的 `Equals/GetHashCode` 也基于 `Name`。
   - 触发条件：两个不同体素的同类挖掘任务名 `"Mine Block " + 坐标` 尚可区分，但任何未填唯一 Name 的任务互相覆盖；`Tasks.Contains(task)`/`CancelTask` 可能误删同名任务。
   - 对策：任务用显式 `Id`（或对象引用相等），名称仅用于显示。

5. **未定义/越界的体素 ID 会直接抛异常或读错类型**
   - 证据：`Library/VoxelLibrary.cs:116-120` `GetVoxelType(short id)` 直接返回 `VoxelTypeList[id]`，不检查范围；`VoxelHandle.Type` getter 在库查不到时抛 `InvalidOperationException`（`VoxelHandle.cs:201-208, 455`）。
   - 触发条件：加载删除了某体素类型的旧存档（`ChunkFile.Remap` 对已不存在的名字保留旧数字 ID，`ChunkFile.cs:54-71`），或 mod 改动 ID 顺序。
   - 对策：存档按名字存、加载时对缺失类型回退到安全类型并记录日志；`GetVoxelType` 做越界检查。

6. **渲染路径两套并存，生产走旧实现**
   - 证据：`VoxelChunk.Rebuild`（`VoxelChunk.cs:105-127`）按 `Debugger.Switches.UseNewVoxelGeoGen` 选择；默认值为 `false`（`Debugger.cs:37`），即线上走 920 行的旧 `VoxelListPrimitive`（其中 `VoxelListPrimitive.cs:310` 还留有 `var x = 5;` 死代码）；新 `GeometryBuilder` 只在调试开关下使用，两套光照/斜坡/过渡纹理逻辑重复且分叉。
   - 触发条件：任何只在新网格器修的功能（如坡道/过渡）在正常游玩中不生效；性能优化投错版本。
   - 对策：迁移时只保留一套网格生成器；用"数据驱动模板 + 面剔除"重写。

7. **每次网格重建逐体素扫描全部 Designation**
   - 证据：`VoxelListPrimitive.cs:334-335` `// Todo: Store designations per chunk.` 后 `foreach (... Designations.EnumerateDesignations(v).ToList())`；新 `GeometryBuilder.cs:158-159` 同样有该 TODO。`DesignationSet.EnumerateDesignations(Voxel)` 查字典再 `ToList()`。
   - 触发条件：玩家一次性下达大量挖掘/建造标记时，每次切片重建对 4096 体素各做一次字典查找 + 列表分配。
   - 对策：Designation 挂到区块（`VoxelChunk`）或体素句柄相邻表中，标记变更只失效对应切片。

8. **设计标记/任务/体素的一致性靠手工 `OnEnqueued/OnDequeued`**
   - 证据：`KillVoxelTask.OnEnqueued/OnDequeued` 增删 `Designations`（`KillVoxelTask.cs:101-114`）；`WorldManager.OnVoxelDestroyed` 在体素被销毁时遍历所有已建 `Zones` 调用 `RemoveVoxel`（`WorldManager.cs:366-387`）。一旦任务被 `CancelTask` 之外路径直接移除或异常中断（如 `DwarfAI.Update` 异常捕获后 `ChangeTask(null)`，`DwarfAI.cs:448-453`），标记可能残留或任务悬空。
   - 触发条件：行为抛异常、任务被替换/取消、存档中途。
   - 对策：把"标记 ↔ 任务 ↔ 世界状态"做成同一实体的不同视图（或状态机 + 一致性校验器每 N 秒对账）。

9. **`DwarfAI.Update` 不调用 `base.Update`**
   - 证据：`Components/AI/DwarfAI.cs:337` 注释掉了 `//base.Update(gameTime, chunks, camera);`，而基类 `CreatureAI.Update`（`CreatureAI.cs:312-447`）负责 `BehaviorTimer` 驱动的种族善恶转化、附近资源自动拾取进食（`:343-356`）、繁殖 `HandleReproduction`、`DrownChance` 设置项等。矮人自身另写了部分逻辑（如溺水硬编码 `0.01f`，`DwarfAI.cs:532`，而非 `GameSettings.Current.DrownChance`，`CreatureAI.cs:432`）。
   - 触发条件：修改基类 AI 行为后矮人"不跟着变"；矮人不会自动吃地上食物（只靠饿时的任务）。注释说明这是有意覆写，但两处逻辑重复且参数分叉。
   - 对策：用组合（Behaviour 列表/策略注入）替代继承覆写；参数统一走配置。

10. **"罢工几乎立刻发生"的数值失控**
    - 证据：`DwarfAI.cs:499-509` 注释自承："This can probably be tweaked. As it stands, dorfs go on strike almost immediately every time." Happiness 不满时每帧以 0.15 概率触发罢工（注意是**每帧**，不是每秒，dt 无关——高帧率下更快）。
    - 触发条件：任意不满事件（欠薪/饥饿/朋友死亡）立即把 Happiness 压到阈值以下；帧率越高越容易罢工。
    - 对策：概率类事件用 `1 - exp(-rate*dt)` 或固定在周期 tick 掷骰；对"重大负面"给宽限期。

11. **每帧遍历全图找水面与 UpdatePaused 全量遍历**
    - 证据：`WorldRenderer.Render` 中 `if (lastWaterHeight < 0)` 才扫，但随后 `WaterRenderer.GetVisibleWaterHeight` 每帧计算（`WorldRenderer.cs:306-319`，注释 "Seriously, every single frame??"）；`ComponentManager.UpdatePaused` 遍历全部 `Components.Values`（`ComponentManager.cs:310-320`），暂停时所有实体仍每帧 `UpdatePaused`。
    - 触发条件：世界变大、实体变多时暂停态反而掉帧。
    - 对策：缓存全局最高水面；暂停时只更新 UI/被选中实体。

12. **`WorldManager.Update` 内的空指针风险与"~ 每帧重复广播"**
    - 证据：`WorldManager.cs:249-252` 直接对 `minion == null` 抛 `InvalidProgramException`；`:251-253` 每帧遍历所有员工并调用 `IsTaskAllowed(Dig)` 设置 `Movement.SetCan(MoveType.Dig, ...)`；`:237-245` 对每个死亡员工向所有员工 `AddThought("A friend died recently.", -25)`（依赖 `DwarfThoughts.AddThought` 按描述去重 `DwarfThoughts.cs:43-51`）。
    - 触发条件：任何意外的空 `minion` 使整帧 `World.Update` 崩溃（而非跳过该实体），且异常会冒泡到 `DwarfGame.Update` 的 `#if !DEBUG` try 块上方。
    - 对策：防御式空检查 + 事件化（死亡事件 → 订阅者加 Thought），而非每帧轮询。

13. **`CreatureAI.Chat` 的三元表达式条件写反**
    - 证据：`CreatureAI.cs:787`：`CurrentTask.HasValue(out var currentTask) ? "Nothing" : currentTask.Name`。有任务时传 "Nothing"，无任务时对 null/无效 structure 解引用 `.Name`（`MaybeNull<T>` 语义下 `currentTask` 为空，运行时会抛或被 catch 吞掉，`:809-812`）。
    - 触发条件：与任何 NPC 对话且当前无任务时抛 `NullReferenceException`，被 catch 后对话初始化失败（表现为"点了对话没反应"）。
    - 对策：条件取反并先判空。

14. **静态全局状态与 `EntityFactory` 静态 `World`**
    - 证据：`EntityFactory.cs:31-32` `// Todo: Dear god. Kill these statics!`；`Library` 全是静态字典与静态 `Initialized` 标志（`VoxelLibrary.cs:68-71` 等），`GameSettings.Current` 也是全局（`GameSettings.cs:275`）。单次游玩进程没问题，但无法同时加载两个世界/做无头测试（[推断] 需重启进程或反射重置静态字段）。
    - 触发条件：自动化测试、服务器同时跑多个世界实例、热重载 mod。
    - 对策：把 Library/Settings/World 作为显式依赖注入；若保留静态，至少提供 `Reset()`。

15. **序列化依赖 `TypeNameHandling.Auto` + 反射 binder**
    - 证据：`FileUtils-SaveJson.cs:47-69` 允许 JSON 中的 `$type` 决定实例化类型，`GetTypeFromMod` 找不到则 `Type.GetType(T, true)` 回退（`AssetManager.cs:106-121`）。
    - 触发条件：存档被手改/来自不可信来源可触发任意类型实例化与反序列化 gadget 风险（[推断] 单机存档威胁较小，但网络/云存档共享场景需警惕）；重命名类/程序集即破坏旧档。
    - 对策：显式类型注册表（白名单）+ 稳定类型标识符，不用 `AssemblyQualifiedName`。

16. **`GameStateManager` 堆积与 `WaitState` 阻塞存档**
    - 证据：`WorldManager.Save` 压入 `WaitState` 并设 `Paused = true`（`WorldManager-Saving.cs:14-21`），存档期间整个游戏暂停；`DwarfGame.DoLazyAction` 用 `_lazyActions` 把需要在主线程做的事回投（`DwarfGame.cs:145-151`），`WorldManager-Loading` 大量 `while (!actionComplete) Thread.Sleep(10)` 忙等（`WorldManager-Loading.cs:130-138`）。
    - 触发条件：存档/加载时的线程编排脆弱，加载线程忙等主线程执行 lazy action；如果主线程同时卡住则死等。
    - 对策：加载用 `await`/帧驱动状态机，而非跨线程 `Thread.Sleep` 忙等。

17. **`DwarfAI` 里若干"魔法数"与 TODO 化行为**
    - 证据：`DwarfAI.cs:501` `MathFunctions.Rand(0,1) < 0.15f` 罢工概率；`DwarfAI.cs:532` 溺水 `0.01f`；`DwarfAI.cs:396` 仅在 `!Tasks.Any(t => t.BoredomIncrease < 0)` 时才加休闲任务；`IdleTasks` 的 `Chance` 为权重（`GameSettings.cs:228-259` 集中了一批 `IdleBehavior_*`、`Boredom_*`、`Energy_*` 参数）。大部分可调但部分硬编码。
    - 触发条件：调平衡时需在代码与设置两处改。
    - 对策：全部参数进配置表。

18. **"不要照抄"清单**
    - 不要照抄 16×16×16 区块 + 多后台线程 + `Mutex` 的原生 D3D9 渲染方式（现代 2D WorldBox-like 用单线程主循环 + 双缓冲网格足够）。
    - 不要照抄 `WorldManager` 这个"上帝对象 + 静态 Library + 全局 Random"的组合；保留其分层思想（任务/行为/内容/渲染缓存），换掉依赖注入与可测性差的壳。
    - 不要照抄 `TypeNameHandling.Auto` 存档、`Name` 当主键、`catch {}`、继承覆写而非组合的 AI 组织方式。
    - 不要照抄"两套网格器并存"。若要重构，先删旧再上新的。

## 13. 关键源码导读路径

1. `DwarfCorp/DwarfGame.cs:272-320` — XNA 主循环入口：`Update` 驱动 `GameStateManager.Update(DwarfTime.LastTime)`、`_lazyActions` 回投主线程。
2. `DwarfCorp/Tools/Timer.cs:60-175` — `DwarfTime` 的可暂停/倍速时间模型与 `MaximumElapsedGameTime=6s` 钳制。
3. `DwarfCorp/World/WorldManager.cs:190-343` — 每帧世界更新顺序（任务→事件→时间→系统→区域→派系→组件→区块事件）。
4. `DwarfCorp/World/WorldManager-Loading.cs:85-268` — 读档全流程：Metadata 版本校验、ChunkManager.LoadChunks、ComponentManager 重建、TaskManager 恢复、启动线程。
5. `DwarfCorp/World/WorldManager-Saving.cs:14-63` — 存档流程与 `WaitState` 线程、`NewOverworldFile`、每区块文件、自动存档清理。
6. `DwarfCorp/World/Voxels/VoxelData.cs:12-41` + `VoxelConstants.cs:8-78` — 体素 SoA 字段与位域打包常量。
7. `DwarfCorp/World/Voxels/VoxelHandle.cs:26-130, 163-334, 387-507` — 缓存句柄、属性位读写、`OnTypeSet` 的光照传播/揭示/事件与切片失效。
8. `DwarfCorp/World/Voxels/ChunkManager.cs:147-271` — 网格重建线程、LRU 可见区块、`ChangedVoxels` 事件派发；`ChunkUpdate.cs:14-110` 草衰变/扩散。
9. `DwarfCorp/World/Water/WaterManager.cs:142-270` — 0–8 液面离散液体 CA（下落/横流/蒸发/水岩反应）。
10. `DwarfCorp/World/Voxels/VoxelListPrimitive.cs:183-360` — 生产路径网格构建：切片缓存、坡道、设计标记、草边缘/过渡纹理；对照 `World/Voxels/ChunkBuilder/GeometryBuilder.cs:19-143, 235-298` 的模板面剔除新路径。
11. `DwarfCorp/World/Overworld/OverworldGenerator.cs:158-283, 365-419, 579-609` — 宏观世界管线：高度查表→断层→侵蚀→降雨→群系→火山→文明落子与扩张。
12. `DwarfCorp/World/ChunkGeneration/GenerateChunk.cs:20-84` + `GenerateCaves.cs:27-90` + `GenerateOres.cs:18-60` — 用 Overworld 场与 3D 噪声把宏观转成体素（分层、草、水、洞、矿）。
13. `DwarfCorp/Components/Systems/ComponentManager.cs:92-308` + `Components/GameComponent.cs:16-200` — 组件树、ID 地图、帧末批量增删/消息、相机邻近更新。
14. `DwarfCorp/Components/AI/DwarfAI.cs:335-549` — 矮人每帧 AI：需求反应、预付/欠薪、罢工/离职、任务获取、行为 Tick、失败重试、溺水。
15. `DwarfCorp/Components/AI/CreatureStats.cs:18-156` + `CreatureClass.cs:9-41` + `CreatureStats-Status.cs:13-67` + `DwarfThoughts.cs:43-72` — 属性调整器栈、职业等级、五需求阈值与心情求和。
16. `DwarfCorp/TaskManagement/TaskManager.cs:28-313` — 任务去重、`GetBestTask` 代价式、贪心批量分配 `AssignTasksGreedy`、匈牙利算法 `CalculateOptimalAssignment`（`HungarianAlgorithm.cs`）。
17. `DwarfCorp/Tools/Planning/AStarPlanner.cs:168-360, 670-728` + `PlanService.cs:73-109` — 体素图加权 A*、取消检查、动作代价、线程化寻路服务。
18. `DwarfCorp/TaskManagement/Act.cs:20-70` + `ControlFlow/Select.cs:13-59` + `LeafActs/PlanAct.cs:13-200` + `LeafActs/FollowPathAct.cs:10-200` — 协程行为树与"规划→执行"叶子。
19. `DwarfCorp/World/Events/Scheduler.cs:12-148` — 难度预算/预告/冷却的事件导演。
20. `DwarfCorp/World/WorldRenderer.cs:283-490` + `ChunkRenderer.cs:87-132` + `Graphics/Instancing/FixedInstanceArray.cs:150-310` — 渲染管线顺序、选择缓冲、视锥区块更新、实例化与降级。
21. `DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97` + `SaveGame.cs:24-34` + `FileUtils-SaveJson.cs:13-69` — 按名字重映射的区块存档与 Newtonsoft 引用/类型序列化配置。
22. `DwarfCorp/AssetManagement/AssetManager.cs:47-218` + `FileUtils-LoadJson.cs:62-84` + `ModCompiler.cs:13-70` — 内容层叠顺序、JSON 列表加载、mod 代码内存编译。

## 14. 局限与未验证项

- **全文精读的核心文件（Read 通读完整文件）**：`DwarfGame.cs`（1–360 关键段）、`GameStateManager.cs`、`WorldManager.cs`、`WorldManager-Loading.cs`、`WorldManager-Saving.cs`、`WorldManager-Employees.cs`（1–120+）、`WorldManager-Resources.cs`（1–120）、`WorldManager-OctTree.cs`（1–140）、`WorldTime.cs`（1–120）、`WorldRenderer.cs`（1–490）、`Overworld.cs`、`OverworldMap.cs`、`OverworldGenerator.cs`、`OverworldGenerationSettings.cs`、`VoxelData.cs`、`VoxelConstants.cs`、`VoxelHandle.cs`、`VoxelChunk.cs`、`ChunkManager.cs`、`ChunkManager-Data.cs`、`ChunkUpdate.cs`、`VoxelListPrimitive.cs`、`GeometryBuilder.cs`、`WaterManager.cs`、`ChunkRenderer.cs`、`GenerateChunk.cs`、`Generate.cs`、`GenerateCaves.cs`（1–90）、`GenerateOres.cs`、`GenerateWater.cs`、`ComponentManager.cs`、`GameComponent.cs`（1–220）、`Body.cs`（1–40, 120–180）、`Physics.cs`、`CreatureMovement.cs`、`MoveType.cs`、`MoveAction.cs`、`CreatureAI.cs`、`DwarfAI.cs`、`CreatureStats.cs`、`CreatureClass.cs`、`CreatureStats-Status.cs`、`DwarfThoughts.cs`、`Dwarf.cs`、`EntityFactory.cs`、`Task.cs`、`TaskManager.cs`、`Act.cs`、`Select.cs`、`PlanAct.cs`（1–200）、`PlanService.cs`、`AStarPlanner.cs`（关键段 160–360, 560–729）、`KillVoxelTask.cs`、`FollowPathAct.cs`（1–120+）、`DesignationSet.cs`（1–150）、`Zone.cs`、`Stockpile.cs`、`BuildZoneOrder.cs`（1–110）、`Faction.cs`（1–180）、`Politics.cs`（1–120）、`Scheduler.cs`、`SaveGame.cs`、`ChunkFile.cs`、`FileUtils-SaveJson.cs`、`FileUtils-LoadJson.cs`、`AssetManager.cs`（44–260）、`AssetManager-ModDiscovery.cs`、`ModMetaData.cs`、`ModCompiler.cs`（1–60）、`VoxelLibrary.cs`（1–122）、`ResourceLibrary.cs`（1–60, 100–240）、`GameSettings.cs`、`GameStateManager.cs`、`PlayState.cs`（1–130）、`PlayState-Input.cs`、`PlayState-Render.cs`、`FixedInstanceArray.cs`（150–310）、`TiledInstanceGroup.cs`（1–110）、`InstanceRenderer.cs`、`ComponentRenderer.cs` 等约 60 个文件（其余为检索级阅读）。
- **已精读/大段精读的文件**（逐段或覆盖关键路径）：`DwarfGame.cs`（100–320 行）、`Timer.cs` 内 `DwarfTime`、`WorldManager.cs` 全文、`WorldManager-Loading.cs`、`WorldManager-Saving.cs`、`WorldManager-Employees.cs`(1-120)、`WorldManager-Resources.cs`(1-120)、`WorldManager-OctTree.cs`(1-140)、`VoxelData.cs`、`VoxelConstants.cs`、`VoxelHandle.cs` 全文、`VoxelChunk.cs`、`ChunkManager.cs`、`ChunkManager-Data.cs`、`ChunkUpdate.cs`、`WaterManager.cs`、`ChunkRenderer.cs`、`WorldRenderer.cs`（1–490）、`GeometryBuilder.cs`、`VoxelListPrimitive.cs`(1-360)、`GenerateChunk.cs`、`Generate.cs`、`GenerateCaves.cs`(1-90)、`GenerateOres.cs`、`GenerateWater.cs`、`OverworldGenerator.cs`（大部分）、`OverworldMap.cs`（大部分）、`Overworld.cs`、`OverworldGenerationSettings.cs`、`ComponentManager.cs`、`GameComponent.cs`(1-220)、`Physics.cs`(1-260 及 grep)、`CreatureMovement.cs`（构造表/代价/邻域）、`MoveAction.cs`、`MoveType.cs`、`CreatureAI.cs`(1-630, 630-815)、`DwarfAI.cs` 全文、`CreatureStats.cs`、`CreatureClass.cs`、`CreatureStats-Status.cs`、`DwarfThoughts.cs`、`Dwarf.cs`(1-90)、`Task.cs`、`TaskManager.cs` 全文、`Act.cs`、`Select.cs`、`KillVoxelTask.cs`、`PlanAct.cs`(1-200)、`AStarPlanner.cs`(160-360, 560-729)、`PlanService.cs`、`FollowPathAct.cs`(1-120 及 grep)、`DesignationSet.cs`(1-150)、`Zone.cs`、`Stockpile.cs`(grep)、`BuildZoneOrder.cs`(1-110)、`Faction.cs`(1-180)、`Politics.cs`(1-120)、`Scheduler.cs`、`ScheduledEvent.cs`(grep)、`Weather.cs`(grep)、`SaveGame.cs`、`ChunkFile.cs`、`FileUtils-SaveJson.cs`、`FileUtils-LoadJson.cs`、`AssetManager.cs`(44-260)、`AssetManager-ModDiscovery.cs`、`ModMetaData.cs`、`ModCompiler.cs`(1-60)、`VoxelLibrary.cs`(1-122)、`ResourceLibrary.cs`(1-60, 100-240)、`DwarfGame.cs` 部分、`PlayState-Render.cs`、`PlayState-Input.cs`(330-419)、`PlayState.cs`(1-130)、`FixedInstanceArray.cs`(150-310)、`TiledInstanceGroup.cs`(1-110)、`InstanceRenderer.cs`、`ComponentRenderer.cs`、`ResourceLibrary.cs`、`GameSettings.cs`(1-120, 150-290)。
- **未逐行读的子系统**：`Gui/`（96 文件自研 UI 框架）、`Sound/`、`World/Rail/`（铁轨组合与矿车寻路，约 2000 行）、`World/Gambling/`、`World/LanguageGenerator/`（仅接口级）、`GameStates/YarnSpinner/` 对话引擎、`Player/Crafting/` 具体工具、`Entities/` 下大量动物/怪物/机关实体、`TaskManagement/LeafActs` 与 `CompoundActs` 多数执行细节、`Generation/GenerateRuins.cs` & `GenerateSurfaceLife.cs`、`StatusEffects/` 与 `Diseases`、`World/Overworld/ColonyCell.cs` 等。这些不影响主架构结论，但具体数值/规则未核实。
- **推断项**：所有标 `[推断]` 的表述（如并发风险的实际崩溃概率、`ChunkFile.Remap` 对缺失类型的落点、`IsDirty` 缓存语义、静态状态对测试的影响等）为基于代码结构的分析，未经编译/运行验证；本次纪律不允许构建或运行项目。
- **文档与代码不一致处**：`README.md` 提及 `DwarfCorpFNA.sln`，实际仓库根仅见 `DwarfCorp.sln`（`ls` 结果）；`WorldManager-OctTree.cs` 名称暗示八叉树但实现以区块哈希桶为主；`ChunkManager-Data.cs:18` 留有 "Todo: Add Y axis" 但代码已支持 3D 区块。未发现 README 把未实现功能宣传为已实现的情况，但也未对 README 全部声明逐条核验。
- **行号漂移**：锚点行号基于 commit `45a1c39` 当前工作树；模板要求"符号名"优先，本文均已同时给出符号名与行号。数值（如 `NumCivilizations=5`、`MaxLiveChunks=10`、`NumPathingThreads=2`）均直接读自对应文件，但部分 UI 层默认值可能被 `GameSettings` 存档覆盖。
- **统计口径**：`.cs` 行数按 `find ... -exec cat | wc -l` 估算，包含空行与注释；"约 207 处 TODO"仅统计 `DwarfCorp/` 下的 `TODO|Todo|FIXME|HACK` 字面出现次数，未纳入全部 `##Todo` 变体；中文"字数"以 CJK 字符计。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`Program.Main`（`DwarfCorp/Program.cs`）构建 `DwarfGame` → XNA `Initialize`（`DwarfGame.cs:198-209`）创建 `SpriteBatch` → `LoadContent`（`:211-265`）调 `AssetManager.Initialize(Content, GraphicsDevice, GameSettings.Current)`（`:214`），按 `GameSettings.Current.DisplayIntro` 压入 `IntroState` 或 `MainMenuState`（`:251-258`）→ 每帧 `DwarfGame.Update`（`:272-320`）先 `DwarfTime.LastTime.Update(time)`（`:309`）再 `GameStateManager.Update(DwarfTime.LastTime)`（`:310`）→ `GameStateManager` 把 `NextState` 提为 `CurrentState`（`GameStateManager.cs:57-71`）→ `PlayState.Update`（`PlayState-Input.cs:36`）→ `World.Update(gameTime)`（`:360`）→ `WorldManager.Update`（`WorldManager.cs:190`）。`WorldManager` 自身在 `WorldManager-Loading.cs:72-84` 的 `LoadThreaded` 中由 `CreateNewWorld`/`LoadFromFile` 创建并启动各线程，完成后才 `LoadStatus=Success`，`PlayState` 进入第一帧完整模拟。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
没有固定 tick，每帧依次：`IndicatorManager/AmbientSound` → `TaskManager.Update`（任务巡检/完成移除）→ 食物告警 timer → `GamblingState` → `EventScheduler.Update`（小时触发的难度衰减/弹事件/补预告）→ `Time.Update`（推进日期、触发 `Dawn/NewNight/NewDay`，`NewDay` 的回调是 `PayEmployees`）→（未暂停）`ParticleManager` → `TutorialManager` → `UpdateSystems`（mod 钩子，含电梯）→ `UpdateZones` → 哀悼/释放卡住矮人/清理预留 → `Designations.Cleanup` → `Factions.Update`（清死亡成员、每秒 `HandleThreats`、推进商队/战团）→ 新员工到岗 `HireImmediately` → `ComponentManager.Update`（相机 128 格内根实体 `Update`，内含每个 `CreatureAI`/`DwarfAI` 的 `Tick`，`Physics.Update` 也在组件树中被调用）→ `MonsterSpawner.Update` →（无论暂停）`Splasher.Splash`、`ChunkManager.Update`（派发体素变化事件）、`SoundManager.Update`、`Weather.Update`（`WorldManager.cs:190-343`）。组件树内部的顺序是：`ComponentManager.Update` 只对相机附近根实体调用 `body.Update`（`ComponentManager.cs:253-265`）；`GameComponent.Update` 定义在 `Components/Body.cs:128-141`——先处理自身 `AnimationQueue`，再按 `Children` 顺序递归调用未标 `DontUpdate` 的子组件；`Physics.Update` 先 `base.Update`（即先更新子组件 `Creature`/`DwarfAI`），再执行自身的固定子步物理（`Physics.cs:109-111`）。因此在同一帧内，一个矮人的 AI 决策先于它这一帧的物理位移结算。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
绝大多数只需加 JSON：
- 新方块：在 `DwarfCorpContent/World/Voxels/` 放 `<Name>.json`（字段见 `VoxelType.cs:22-68`），`Library.GetVoxelType(name)` 自动加载并分配 ID（`VoxelLibrary.cs:73-110`）。
- 新群系：`World/Biomes/*.json`（`BiomeData` 字段如 `SoilLayer/SubsurfaceLayers/GrassDecal/Vegetation`，`Grassland.json` 为样例）；生成器按 `GetBiomeForConditions` 选群系（`OverworldGenerator.cs:233-237`）。
- 新物种/职业/生物：`World/Species/<name>.json`、`World/Classes/<name>.json`（`CreatureClass` 字段 `Actions/Levels/Weapons/StartingEquipment`）；实体工厂在 `Entities/` 的 C# 中加 `[EntityFactory("Name")]` 方法（`EntityFactory.cs:35-46`），或由 mod 的 .cs 提供（`ModCompiler.cs:13-70`）。
- 新物品/资源：`World/ResourceItems/*.json`（`ResourceType`）；组合产物加 `[MetaResourceFactory("…")]` 静态方法（`ResourceLibrary.cs:106-197`）。
- 新建筑（房间）：`World/Rooms/*.json`（`ZoneType` 含 `RequiredResources`、`Outline` 等，`Zone.cs:222-249`、`BuildZoneOrder.cs:48-56`）；逻辑子类可继承 `Stockpile/Zone` 并用 `[ZoneFactory("…")]` 注册（`Stockpile.cs:20-24`）。
- 新事件：`World/Events/<name>.json`（含 `$type`，如 `SendTradeEnvoy.json`）映射到 `World/Events/*Event.cs` 子类；调度器按 `Likelihood/Difficulty/AllowedTime/CooldownHours` 抽取（`Scheduler.cs:82-119`）。
- 新任务/行为：在 `TaskManagement/Tasks` 或 `LeafActs` 新增 `Task`/`Act` 子类并在触发处 `AddTask`。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以矮人挖矿为例：`DwarfAI.Update`（每帧）→ `DeleteBadTasks` 清除失效 → `PreEmptTasks`（每 4 真实秒）检查更高优先级任务 → 需求检查（火/血/精力/饥饿/欠薪/无聊）→ `CurrentTask` 为空则 `GetEasiestTask(Tasks)` → `TaskManager.GetBestTask(this)` → 选中 `KillVoxelTask` → `CreatureAI.ChangeTask` 调 `task.CreateScript(Creature)` 得 Act 树 → 每帧 `currentAct.Tick()`（`DwarfAI.cs:399-455`）；Act 树里 `PlanAct` 异步寻路（`PlanService` → `AStarPlanner.FindPath` → `CreatureMovement.GetMoveActions`），成功后 `FollowPathAct` 沿 `MoveAction` 逐步 `yield` 移动；到达后 `KillVoxelAct` 播放挥镐、按 `BaseDigSpeed` 扣 `VoxelHealth`（`VoxelHandle.Type.StartingHealth` 起算），扣到 0 时把体素类型设为空，`VoxelHandle.OnTypeSet`（`VoxelHandle.cs:387-456`）触发光照/揭示/事件；`KillVoxelTask.IsComplete` 变真后 `TaskManager.Update` 移除任务并 `OnDequeued` 清标记（`TaskManager.cs:122-133`）。感知侧：`EnemySensor` 把附近敌人回调入 `Faction.Threats`（`CreatureAI.cs:147-158`），`DwarfAI` 每秒 `OrderEnemyAttack` 转成 `KillEntityTask`（`:357, 503-517`）；`FightOrFlight` 由血量/敌方伤害/敌我数量决定战或逃（`:608-651`）。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`ComponentManager.Components: Dictionary<uint, GameComponent>`（`ComponentManager.cs:31`），ID 单调递增；每个实体是树，根通常是 `Physics` 或夹具组件（`Dwarf.cs:20-38`）。索引：`VoxelChunk.Components` 与 `RootEntities` 两个 `HashSet<GameComponent>`（`VoxelChunk.cs:27-28`），在包围盒变化时由 `WorldManager.AddGameObject/RemoveGameObject/AddRootGameObject/RemoveRootGameObject` 维护（`WorldManager-OctTree.cs:11-82`），用于视锥/包围盒/碰撞查询（`WorldManager-OctTree.cs:84-140`）。查找：按 ID `FindComponent`（`ComponentManager.cs:322-328`）、按类型 `GetRoot().GetComponent<T>()`、按标签 `EnumerateAll().OfType<T>()` 或 `Faction.FindNearestItemWithTags`（`Faction.cs:124-152`）。销毁：`component.Die()` 置 Dead 标志并触发 `OnDestroyed` 事件（`Zone.cs:113-116`），`ComponentManager.RemoveComponent` 入延迟队列、帧末 `RemoveComponentImmediate` 递归移除子组件并通知各 `EngineModule.ComponentDestroyed`（`ComponentManager.cs:199-226, 292-308`）；`WorldManager.Update`/`Faction.Update` 周期清理死实体引用（`Faction.cs:52-58`），`Zone.Update` 清死 `ZoneBodies`（`Zone.cs:251-254`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路：`PlanService` 请求池（2 线程）→ `AStarPlanner.Path`（`AStarPlanner.cs:168-360`）：闭集 `HashSet<MoveState>`、开集 `PriorityQueue<MoveState>`、`cameFrom`/`gScore` 字典；每扩展一次调 `mover.GetMoveActions` 取 3×3×3 邻域内的可行边（`CreatureMovement.cs:321-421`），边代价 `GetDistance`=欧氏距离²×动作成本+动作成本（`:713-719`）；`weight` 加权（`PlanAct` 每次随机 1–3，`PlanAct.cs:55`）；最多 `MaxExpansions=10000`、等待超时 4 次（`PlanAct.cs:49, 53`）；每 10 次扩展检查订阅是否仍有效以取消（`AStarPlanner.cs:255-261`）。空间查询：以区块为桶，先由 `GlobalVoxelCoordinate.FromVector3` 求出覆盖的区块范围，仅遍历这些区块的 `HashSet`（`WorldManager-OctTree.cs:84-140`）；`WorldManager.EnumerateIntersectingObjects(frustum, filter)` 用于每帧渲染收集（`WorldRenderer.cs:290-292`）。缓存：`Cover` 了 `SliceCache`（网格）与 `VoxelHandle` 的块/下标缓存；寻路结果不跨任务缓存（每次重新规划）[推断：`PlanAct` 每次 Run 重置 Path 为 null，`PlanAct.cs:169-172`]。

**(7) 世界如何生成、随机性/种子如何管理？**
两阶段见 §3.1。随机性：`Overworld.Create` 以 `r.Name.GetHashCode()` 作 `Seed`（`Overworld.cs:41-55`）；`OverworldGenerator.Random = new Random(Overworld.Seed)`（`OverworldGenerator.cs:38`），用于火山/侵蚀起点/文明落子/群系等；`OverworldMap.heightNoise.Seed = Overworld.Seed`（`:167`）；体素生成 `ChunkGeneratorSettings(MathFunctions.Random.Next(), 0.02f, Overworld)`（`WorldManager-Loading.cs:360`）——体素层的噪声种子来自全局 `MathFunctions.Random`，**不随 Overworld.Seed 固定**，因此同一个 Overworld 名称重新开局时体素洞穴/矿脉可能不同[推断]；`new Random(voxelType.ID)` 作为矿脉噪声偏移种子以稳定每种矿形态（`GenerateOres.cs:49`）。选择/命名随机走全局 `MathFunctions.Random`，`Dwarf` 有 `RandomSeed` 用于性格与外观（`CreatureStats.cs:113`；`CreatureAI.cs:781-783`）。没有种子快照/回放系统。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：Overworld 宏观文件（`NewOverworldFile`，`WorldManager-Saving.cs:35-36`）、`Metadata.json`（版本、时间、`RendererSettings`、相机、公司等）、`World.json`（`PlayData`：全部 `ShouldSerialize` 组件树与根 ID、`TaskManager` 及其 `Tasks`、`PersistentData`（Zones/Designations/SelectedMinions/NewArrivals/Cached*）、`Factions`、`Stats`、`ConversationMemory`、`TutorialSaveData`）、每区块 `Chunks/X_Y_Z.chunk`（五个体素数组 + 三张 ID 名字表）、以及 `screenshot.png`、`WorldManager` 重新创建 `ChunkManager`、`ComponentManager`、`TaskManager`、`PlanService` 并重建 `PlanSubscriber`（`CreatureAI.OnDeserialize`，`CreatureAI.cs:47-51`）。一致性：`ComponentManager.GetSaveData` 只序列化 `ShouldSerialize` 组件并写 `SerializableChildren`（`ComponentManager.cs:57-72, 61-72`），反序列化时按 ID 重建父子（`GameComponent.PostSerialization`，`GameComponent.cs:67-72`）；`SaveGame.WriteFile` 写完 Metadata 与 World 后再继续；版本仅 `Program.Version`/`CompatibleVersions` 白名单（`WorldManager-Loading.cs:106-107`）；内容迁移靠 `ChunkFile.Remap` 按名映射（`ChunkFile.cs:54-71`）。未覆盖/风险：正在执行的 Act 不序列化（`Enumerator` `[JsonIgnore]`），读档后由 `currentTask.CreateScript` 重建（`DwarfAI.cs:406-418`）；`TaskManager.AddTask` 用 Name 去重；`MaxLiveChunks` 丢弃的 GPU 缓存在读档后按需重建。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
证据显示作者主要担心三类：
- **体素网格重建**：用 `SliceCache[16]` 切片缓存 + 邻区块边界失效（`VoxelHandle.cs:463-507`）、只重建 `Visible` 区块、`MaxLiveChunks=10` 淘汰（`ChunkManager.cs:177-192`）、单独重建线程（`:147-211`）、`ChunkUpdate` 每 0.1 游戏秒 1 区块的草更新（`ChunkManager.cs:98, 232-246`）。但每体素扫描 Designation 仍是热点（见 §12-7）。
- **任务与寻路**：`TaskManager.Update` 每帧只巡检 2048 条（`TaskManager.cs:110-136`）；`GetBestTask` 线性扫描但在 `DwarfAI` 只在无任务时调用（`DwarfAI.cs:514-517`）；寻路面下放到 2 线程池并允许取消与 `weight` 权宜（`PlanService.cs:75`；`AStarPlanner.cs:255-261, 343`）。
- **实体与渲染**：`ComponentManager.Update` 只更新相机附近 128 格内根实体（`ComponentManager.cs:253-265`）；`Physics` 低速休眠 5 秒（`Physics.cs:130-155`）；实例化渲染合批（`FixedInstanceArray.cs:204-214, 289-304`）；动态光只取最近 15 盏（`WorldRenderer.cs:237-267`）；`Drawer3D`/`Drawer2D` 队列化绘制；`PerformanceMonitor` 指标（`GameStateManager.cs:73-84` 控制台 STATS）。
- **水**：独立线程自适应频率 + `LiquidPresent[y]==0` 跳过空切片（`WaterManager.cs:142-160`），但 `UpdateWater` 每次遍历**所有**区块（`:147`）且每次 `RebuildLiquids`，大世界时是隐性 O(世界体积) 成本。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
- **纯数据**：新增 JSON（方块/物品/群系/事件/房间）即可进入内容库，无需改 C#（见 (3)）。
- **事件导演**：`World/Events/*Event.cs` 继承 `ScheduledEvent` 覆盖 `Trigger/Update/Deactivate/ShouldKeep`（`ScheduledEvent.cs:193-222`），配 JSON `$type` 即被 `Scheduler` 抽取，可做"上帝降灾/赐福"事件；`Event` 基类已有 `GetSpawnLocation/GetFaction` 辅助（`:146-190`）。
- **mod 钩子**：`[EntityFactory]` 生成新实体、`[UpdateSystemFactory]`（`EngineModule`）每帧系统、`[ContextCommand]` 右键命令（`PlayState-Input.cs:100-121`）；内置 `GodMenu`/`GodModeTool` 已演示"工具模式"（`PlayState-Input.cs:262-271`；`Player/Tools/GodModeTool.cs`）。
- **任务/行为**：新增 `Task` 子类 + `Act` 树，挂到 `World.TaskManager.AddTask` 或 `CreatureAI.AssignTask`，利用 `Task.Priority` 抢占现有工作。
- **最小侵入的"神迹"**：在 `UpdateSystems` 里注册一个每帧模块，直接改 `VoxelHandle.Type`/`Liquid`/`Creature.Stats`/`Faction.Economy.Funds` 并 `World.MakeAnnouncement`；或加一个 `ScheduledEvent` 子类调用同一批 API。注意 `WorldManager.UpdateSystems` 里异常被吞（`WorldManager.cs:227-231`），给系统加日志。

## 16. 精读补充：具体机制与代码级发现

以下为二次精读（`CreatureMovement.cs` 全文、`Physics.cs` 全文、`VoxelListPrimitive.cs` 全文、`Stockpile.cs` 全文、`PlayState-Input.cs` 1–330、`GameStateManager.cs`、`Dwarf.cs` 90–196、`GameSettings.cs` 全文）得到的细节，供实现时对照。

### 16.1 移动动作的生成规则（`Components/AI/CreatureMovement.cs:321-880`）

- **上下文四元组**：`inWater = LiquidLevel > inWaterThreshold(5)`；`standingOnGround = 下方非空`；`topCovered = 上方非空`；`hasNeighbors = 水平 8 邻中有实心`（`HasNeighbors`，`:300-311`）。这些决定可生成的边集合（`:337-341`）。
- **生成后统一校验**（`:365-420`）：目标体素必须 `(Dig || 载具状态 || 空 || 含液体)`；再对 `Storage.NeighborObjects` 中与目标包围盒相交的对象：若是 `Door` 且门所属派系与自身政治关系为 `Hateful`，且会 `DestroyObject`，则生成一条 `MoveType.DestroyObject` 边并**阻塞**普通移动；否则若 `LiquidType != Lava` 才放行。即寻路本身就知道"敌对的门可破门通过，岩浆格不可进"。
- **传送**：仅当 `Can(MoveType.Teleport)` 时，对 `teleportObjects` 中距离平方 `< TeleportDistanceSquared` 的对象生成 `Teleport` 边（`:347-360`）。矮人默认开启该能力（`Dwarf.cs:47-52`）。
- **轨道车**：若当前在轨（`VehicleType == Rail`），只生成 `ExitVehicle` 与沿 `RailHelper.EnumerateForwardNetworkConnections` 的 `RideVehicle` 边后 `yield break`（`:434-477`）。
- **梯子/电梯**：`CanClimb` 时，若当前体素里有 `Tags.Contains("Climbable")` 的对象，生成向上（与不在地面时向下）的 `Climb` 边（`:487-517`）；`RideVehicle` 能力同时开关电梯：对同高程的活跃 `ElevatorShaft`，遍历其所有出口生成 `RideElevator`，`CostMultiplier = elevator.GetQueueSize() + 1.0f`（`:550-573`）——**把排队人数计入代价**，是很少见的寻路细节。
- **飞行**：`CanFly && !inWater` 时枚举整个 3×3×3 邻域的空格生成 `Fly` 边（`:579-603`）。
- **下落**：不在地面且不在水，生成向下一格的 `Fall`（`:605-617`）。
- **爬墙**：`CanClimbWalls && !topCovered` 时，从水平四邻找一面实心墙作为 `ActionVoxel`，生成向上/向下的 `ClimbWalls`（`:620-660`）。
- **行走/游泳**：`(CanWalk && standingOnGround) || (CanSwim && inWater)` 时生成四邻 `Walk/Swim`；**仅当 `hasNeighbors == false`（周围没有实心阻挡）时**才额外生成四个对角 8 邻边（`:664-756`）。这条规则避免斜穿墙角。
- **跳跃**：`!topCovered && (standingOnGround || 水中可游 || isClimbing)` 时，对 8 个水平方向：若**同层**邻格是实心（即台阶），则生成跳到其**上方一层**的 `Jump` 边（`Diff=(dx,2,dz)`，`:761-795`）。`HighJump` 的代码被注释掉（`:773-782`）。跳跃只支持"上一格台阶"，不支持原地跳或跳远。
- **挖掘边被整体注释**：`CanDig` 分支 `/* … */`（`:797-869+`）。因此在当前版本里 A* **不会**生成 `MoveType.Dig` 边；`MoveType.Dig` 的 `Cost=50000` 配置（`:81-88`）与 `Dwarf.java` 式能力设置仍在，但寻路不会用——矮人的挖掘完全由 `KillVoxelTask` 驱动的 `DigAct/KillVoxelAct` 完成。迁移时应决定是"把挖掘纳入寻路"（代价高、路径可能穿墙破坏玩家建筑）还是"只作为任务"——DwarfCorp 明确选了后者且在代码里留下了被否的路线。

### 16.2 物理步进与碰撞（`Components/Physics/Physics.cs:120-297, 338-540`）

- 每帧取 `dt = ElapsedGameTime.TotalSeconds`；`velocityLength = max(|Velocity|, 1)`；`numTimesteps = min(5, max((int)(dt/FixedDT), 1))`；然后循环 `numTimesteps * velocityLength` 次：`Move(FixedDT / velocityLength)` → 重新取 `CurrentVoxel`（变了就置 `queryNeighborhood`）→ `HandleCollisions` → 出界则反弹/死亡 → 夹紧到世界包围盒 → `|Vy|<0.1` 时施加 `Friction` → `ApplyForce(Gravity, FixedDT/velocityLength)` → 阻尼 `Velocity += (-Velocity*(1-LinearDamping))*FixedDT`。`Dwarf` 的 `LinearDamping=0.999`、`Gravity=(0,-10,0)`（`Dwarf.cs:20-21`）。
- 若身体中心落在实心体素内部，走备用的梯度解法 `ResolveTerrainCollisionGradientMethod`：以体素中心方向的反向梯度 + 速度 + 曼哈顿邻居空/实符号之和，每次推 `localGradient * 0.01f`（`Physics.cs:412-433`），注释称"比盒碰撞便宜且问题更少，只在边缘有效"。
- 盒碰撞用分离轴（SAT）求最小平移向量 MTV：三轴 `TestAxisStatic` 取重叠较小的方向，`Penetration = sqrt(mtvDistance) * 1.001`（`:443-539`），然后把位置推 `NEnter * Penetration * 0.5`，并施加法向冲量 `dot(V,-N)*N*60*dt` 与摩擦（`Collide`，`:338-364`）。这是完整的"体素网格 AABB 角色控制器"的自写版本。
- 液体中每帧 `CheckLiquids`：`LiquidLevel > 5` 时给向上 `25` 的浮力并把速度压到 `(0.9x, 0.5y, 0.9z)`、标记 `IsInLiquid`（`:299-314`），并触发 `splat` 粒子。
- 旋转：`OrientMode.RotateY` 用 `atan2(Vx, -Vz)` 求朝向并用 `Quaternion.Slerp(…, 0.1f)` 平滑（`:268-287`）；`LookAt` 用于弹道/抛射物。

### 16.3 旧网格器的光照/探索/草边缘细节（`World/Voxels/VoxelListPrimitive.cs`）

- `BuildVoxelGeometry`：先画 Designation（`BuildDesignationGeometry`），再 `if (IsExplored && IsEmpty) return; if (!IsExplored && Sunlight) return;`——即**未被探索但被阳光照到的体素不建网格**（战争迷雾外太空），已探索的空体素不建；未探索且无阳光的仍建（被"未探索邻格"染黑）（`:289-316`）。
- **顶点光照缓存**：`BuildVoxelFaceGeometry` 用 `GetCacheKey(V, voxelVertex)`（按顶点三向位偏移到相邻体素坐标，`GetCacheKey` `:258-272`）查 `Cache.LightCache`，未命中则 `CalculateVertexLight(V, voxelVertex, Chunk.Manager)` 缓存（`:417-431`）；`Cache` 每次 `InitializeFromChunk` 新建、按切片复用（`:188-189, 202`）。
- **四边翻转平滑 AO**：若对角顶点环境光之和 `Ambient[0]+Ambient[2] > Ambient[1]+Ambient[3]`，改用 `Primitive.FlippedIndexes`，用对角线剖分来平滑明暗渐变（`:449-459, 649-657, 872-880`）。
- **顶面**：`BuildVoxelTopFaceGeometry` 先判 `IsFaceVisible(Top)`，计算"4 个顶点中有几个邻接已探索体素"（`exploredVerts`，用了 `EnumerateVertexNeighbors2D` 与 `ExploredCache`）；`exploredVerts != 0` 才画顶面（基础贴图固定 UV 索引 `UVs.Uvs[11]`，`baseUVBounds` 内缩 0.001 防渗色），并追加草 `BuildGrassFringeGeometry`（`V.GrassType != 0`）与贴花 `BuildDecalGeometry`（`V.DecalType != 0`）；否则画"纯黑探索遮罩面"（若 `!HideSliceTop`）（`:462-599`）。代码注释自问："Apparently being unexplored hides all grass and decals. Is that the behavior we actually want?"（`:574`）。
- **草边缘（fringe）**：对四个方向，当邻格无遮挡（`!neighbor.Valid || aboveNeighbor 为空`）时画水平 fringe（用 `FringeIndicies` 重排 4 顶点，外扩 0.5 格，`slopeTweak.Y` 为 -0.5 或 +0.125 以贴合坡道）；若邻格被上方方块挡住则画竖直 fringe（抬高 0.5 格并内缩 0.05）；用 `FringePrecedence` 解决两格草纹理相邻时谁画边缘（`:660-842`）；随后处理 4 个对角角落（`:777-841`）。这是一套纯 CPU 的"风格化体素质感"管线，解释了为什么旧网格器有 920 行。

### 16.4 仓库与区域（`World/Zones/Stockpile.cs`、`Zone.cs`）

- `Stockpile` 字段：`ResourceCapacity`（=体素数×`ResourcesPerVoxel=32`，`RecalculateMaxResources` `:289-294`）、`Resources: ResourceSet`、`BlacklistResources`（默认 `Corpse/Money`，`:51-55`）、`WhitelistResources`、`Boxes: List<GameComponent>`（视觉木箱）；`IsAllowed(type)` 的白/黑名单逻辑（`:63-80`）。
- 视觉：`HandleBoxes`（每帧由 `Update` 调）令 `numBoxes = clamp(Resources.TotalCount / 32, 1, Voxels.Count)`，总数为 0 时 0；少了按 `Voxels[i]` 位置 `EntityFactory.CreateEntity("Crate")` 并 `AddBody` + 下落缓动，多了 `KillBox` 播下沉缓动后 `Die`（`:108-147`）。`SpiralVoxels` 从区域中心按"右转优先"的螺旋把区域体素排成摆放顺序（遇空洞则回退原列表并补齐遗漏，`:191-248`），每次 `AddVoxel` 重算（`:296-301`）。
- `Update`：`HandleStockpilesTimer`（5.5 **真实**秒）检查黑名单物品仍在库存则创建 `TransferResourcesTask` 移出（避免重复任务），再 `HandleBoxes`（`:33, 315-336`）；`Destroy` 把库存资源实体化成地面 `ResourceEntity` 堆并逐个递减 `CachedResourceTagCounts`（`:264-287`）。
- `Zone` 基类：`Voxels: List<VoxelHandle>`、`ZoneBodies: List<GameComponent>`、`IsBuilt`、`TypeName`；`OnBuilt` 在区域四角与四边写 `zone-nw/ne/sw/s/e/w/n/s` 贴花（`Zone.cs:222-249`）；`Destroy` 先杀 `ZoneBodies` 再清体素贴花并 `RemoveVoxel`（`:118-141`）；`WorldManager.OnVoxelDestroyed` 会在体素被移除时通知每个已建 `Zone.RemoveVoxel`（`WorldManager.cs:366-387`）。`BuildZoneOrder` 是建造订单：`ToBuild`、`PutResources: ResourceSet`、`VoxelOrders`、`WorkObjects`、`BuildProgress`、`ResourcesReservedFor`；`MeetsBuildRequirements` 对每种 `RequiredResources` 要求 `max((int)(count*VoxelOrders.Count*0.25), 1)` 个对应标签材料（`BuildZoneOrder.cs:48-56`）。

### 16.5 矮人组件逐帧更新与状态修正（`Entities/Dwarves/Dwarf.cs:147-194`）

- `Dwarf.Update` 每帧**移除再重建**名为 `"status"` 的 `StatAdjustment`：`Stats.FindAdjustment("status")` → `RemoveStatAdjustment("status")` → `Reset()` → 按状态填负值（精力不满：力量/智力/敏捷各 -2；饥饿：智力/敏捷各 -1）→ `if (!IsAllZero) Stats.AddStatAdjustment(statAdjustments)`（`:155-191`）。这实现了"状态→临时属性减益"的动态叠加，但每帧 `List.RemoveAll` + `Add` 会产生 GC 压力[推断]，更好的做法是原地改值。
- 饥饿：未睡时 `Hunger.CurrentValue -= dt * Stats.HungerGrowth`（`HungerGrowth=Size*0.025`，`CreatureStats.cs:69`）；睡着时回血 `+0.2/s`；`Health.CurrentValue = (Hp - MinHealth)/(MaxHealth - MinHealth)`（`:161-166`）。饥饿归零后每次以**真实时间** `(DateTime.Now - LastHungerDamageTime).TotalSeconds > HungerDamageRate (10s)` 扣血（`:183-187`）——注意用 `DateTime.Now` 而非游戏时间：暂停或低倍速时仍会扣血[推断，`Update` 在暂停时不调用，但高倍速时仍按真实秒]，也是应避免的模式。

### 16.6 输入与状态机细节（`PlayState-Input.cs:36-330`、`GameStateManager.cs`）

- `PlayState.Update` 通过 `DwarfGame.GumInput.FireActions(Gui, …)` 把 GUI 事件转为游戏动作：左键单击双击阈值 0.25 真实秒内双击 → 相机 `ZoomTo(CursorLightPos)`（`:86-96`）；右键：`ComponentManager.FindRootBodiesInsideScreenRectangle(new Rectangle(x,y,1,1))`（读 SelectionBuffer）→ 过滤 `ContextCommands.Where(c => c.CanBeAppliedTo(body, World))` → 弹出 `ContextMenu`（`:98-122`）；`Ctrl/Shift+0..9` 存取相机快照（位置/目标/视图矩阵/切片层）（`:128-153`）；`Esc` 多级回退（取消教程 → 关面板 → 回"选择单位"工具 → 关暂停菜单 → 开暂停菜单）（`:160-177`）；`Pause` 键切换 `World.Paused` 并同步 `GameSpeedControls.Pause/Resume`，`TimeForward/TimeBackward` 加减速度（`:226-244`）；`SliceSelected` 把切片层设为鼠标体素 `Y+1`（进入"切面视图"），`Ctrl` 还原 `rememberedViewValue`；`Unslice` 恢复全高（`:282-302`）；长按上下键每 0.5 真实秒降/升一层（`:337-358`）。
- `GameStateManager`：`StateStack` 采用 `Insert(0)` 作为栈顶；`PushState` 立即 `OnEnter`；`PopState` 调 `OnPopped` 并让新的栈顶 `OnEnter`；`Update` 用 `NextState` 延迟一帧切换并通知 `CurrentState.OnCovered()`（`:18-71`）；`Render` 从栈底到栈顶遍历，`RenderUnderneath` 或栈顶/当前态才画（`:88-103`）——这让暂停菜单/读档可见于 `PlayState` 之上。
- `GameSettings.Load` 反序列化后遍历字段上的 `AutoResetFloat/Bool` 特性，把设计者不希望被玩家存档永久改掉的字段强制回默认（`GameSettings.cs:301-371`），并在 `ConsoleCommandHandler` 中提供 `SHOW/LIST/SET/SAVESETTINGS` 控制台命令（`:373-429`）。这是一种轻量的"调试可改、重启复位"的开关设计。
