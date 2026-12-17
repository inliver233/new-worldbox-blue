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
