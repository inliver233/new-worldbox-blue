# 23-thrive 深度调研报告：Thrive

> 调研对象：`repos/23-thrive`（只读）。本报告所引路径均相对该仓库根目录，行号以当前检出提交为准；标注 `[推断]`/`[归纳]` 的句子为分析结论，未标注者为源码/文档直接可证事实。

## 0. 元信息与仓库速览

- **项目 / 仓库 URL / 本地路径 / commit**：Thrive（开源《孢子》精神续作，Revolutionary Games Studio）｜`https://github.com/Revolutionary-Games/Thrive`｜`repos/23-thrive`｜`7e8722702d5be6afd0a8746c1bb76f99085747ae`，提交时间 `2026-12-17T10:29:02+02:00`，标题 “Shorten AGENTS.md to reduce token usage (#7692)”。本地 `.git` 为浅克隆（`git log --oneline` 仅 1 条），因此无法从本地历史判断长期提交节奏。
- **规模**（`find . -type f -not -path './.git/*'` 实测，含 vendored 依赖）：共 **8789** 个文件；按扩展名：`.cs` 1803、`.uid` 1669（Godot 4 脚本 UID 元数据，可忽略）、`.hpp` 1311（绝大多数来自 `third_party/` 的 Jolt/boost 等 C++ 头）、`.import` 1212、`.png` 871、`.tscn` 452、`.gdshader` 35、`.json` 40。目录体积：`third_party/` 24MB、`locale/` 18MB、`src/` 17MB、`assets/` 8.9MB、`test/` 1.1MB、`simulation_parameters/` 1.0MB、`doc/` 384KB。`src/` 按子目录的 `.cs` 数量：`microbe_stage` 303、`engine` 216、`general` 183、`gui_common` 84、`tutorial` 70、`auto-evo` 66、`multicellular_stage` 55、`macroscopic_stage` 50、`awakening_stage` 49、`saving` 44、`thriveopedia` 33、`space_stage` 21、`industrial_stage` 20、`society_stage` 14、`modding` 10、`steam` 9、`stage_starters` 6、`ascension_stage` 5、`benchmark` 5、`native` 4、`tools` 3。核心模拟/数据代码集中在 `src/microbe_stage`（约 109 个根级 `.cs` 加 66 个系统/组件文件）、`src/auto-evo`、`src/engine`、`src/general`。
- **许可证 / 维护状态**：GPLv3（`LICENSE.txt:1-7`，“GNU General Public License … version 3”）。项目仍在活跃开发：`Thrive.csproj:2-5` 使用 `Godot.NET.Sdk/4.8.0`、`net11.0`、`LangVersion 15`，`simulation_parameters/common/patch_notes.yml:7` 记录了 0.6.1 版本说明；`AGENTS.md`、`doc/` 下有大量持续维护的工程规范（`doc/testing.md`、`doc/architecture.md` 等），说明团队工程化程度较高。早期/未完成部分仍不少：宏观与文明阶段为原型（见 §5.6）。
- **技术栈**：C#（Godot 4.8 + .NET 11）+ Arch ECS（仓库内 `third_party/Arch` 本地工程引用，`Thrive.csproj:104-106`、`third_party/Directory.Build.props`）+ 原生 C++ 模块（Jolt Physics、GDExtension，`src/native`、`src/extension`，`doc/architecture.md:247-266`）+ JSON 数据驱动参数（`simulation_parameters/`）+ 双测试栈（xUnit 纯 C# 测试与 gdUnit4 Godot 内测试，`doc/testing.md:12-21`）。
- **一句话定位**：一个把“单细胞代谢—细胞群落—多细胞—宏观生物—文明—太空”整个演化链做进同一套数据模型里的进化模拟游戏；当前完整度最高、最值得借鉴的是**微生物/多细胞阶段的 ECS 实时模拟 + Miche 生态位 Auto-Evo 自动进化 + 化合物云流体场**。

## 1. 项目定位与架构总览

### 1.1 设计目标与分层原则

`AGENTS.md:1-6` 给出了官方架构一句话：“Thrive is an evolution simulation game. It uses Godot 4 and C# for presentation and gameplay, ECS for most simulation, and native C++ for performance and the GDExtension.” 并明确 `src/` 按“首次需要该功能的阶段”组织（stage ownership）：多细胞才需要但微生物已用的功能放在 `microbe_stage`（同见 `doc/architecture.md:225-233`）。`doc/architecture.md:27-31` 写明玩法代码用 Entity Component System，“只使用 Godot Nodes 来显示事物、播放声音和展示 GUI”。

这意味着它有三条硬边界：

1. **模拟层（纯 C# + Arch ECS）**：`src/engine/ThriveWorld.cs`、`src/general/base_stage/WorldSimulation*.cs`、各阶段的 `*WorldSimulation` 与 `systems/`、组件 `components/`、`src/auto-evo/`。
2. **数据层（游戏世界对象）**：`src/general/GameWorld.cs`（Species、PatchMap、世界效果、Auto-Evo 结果）、`simulation_parameters/SimulationParameters.cs`（注册表）与 `simulation_parameters/Constants.cs`（平衡常量）。
3. **表现层（Godot 场景/节点）**：`*Stage.tscn`、`*Editor.tscn`、HUD、`gui_common/`、`thriveopedia/`、`tutorial/`；模拟系统通过 `SpatialAttachSystem`/`MicrobeVisualsSystem` 等把 Godot 节点挂到实体上。

### 1.2 顶层模块图

```
                    ┌───────────────────────── Godot 场景树 / 输入 / 渲染 (表现层) ─────────────────────────┐
                    │  MainMenu → MicrobeStage / MicrobeEditor / MulticellularEditor / MacroscopicStage ...  │
                    └───────────────▲──────────────────────────────▲──────────────────────────────▲──────────┘
                                    │ _Process(delta)               │ 事件/GUI 调用                 │ 节点挂载
┌───────────────────────────────────┴──────────────────────────────┴──────────────────────────────┴─────────┐
│ 阶段层 src/microbe_stage, multicellular_stage, macroscopic_stage, awakening/society/industrial/space ...     │
│   MicrobeStage : CreatureStageBase<Entity, MicrobeWorldSimulation>                                           │
│   MicrobeWorldSimulation : WorldSimulationWithPhysics  (系统~70个：ProcessSystem, MicrobeAISystem, ...)      │
│   MicrobeEditor / HexEditorComponentBase / EditorActionHistory (命令式撤销/MP 计算)                          │
└───────────────┬──────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ 继承/组合                                     │ 读写
┌───────────────▼──────────────────────────────┐  ┌────────────▼────────────────────────────────────────────┐
│ 引擎层 src/engine 与 general/base_stage       │  │ 世界数据层 src/general/GameWorld, Species, PatchMap      │
│   WorldSimulation (固定 60Hz + 帧逻辑)         │  │   Auto-Evo (src/auto-evo): MicheTree / 选择压力 / 突变   │
│   WorldSimulationWithPhysics (Jolt 自适应步长) │  │   TimedWorldOperations + world_effects (世代级世界效果)   │
│   ThriveWorld (Arch World 工厂)                │  │   DayNightCycle, generation history, statistics          │
│   TaskExecutor (托管线程 + Arch JobScheduler)  │  └────────────┬────────────────────────────────────────────┘
│   GenerateThreadedSystems (源码生成并行时间表)  │               │ 只读 JSON 注册表
│   attributes/* (RunsAfter/Reads/Writes/Cost)   │  ┌────────────▼────────────────────────────────────────────┐
└───────────────┬──────────────────────────────┘  │ 数据/配置层 simulation_parameters/                       │
                │                                 │   SimulationParameters (compounds/organelles/biomes/...)  │
┌───────────────▼──────────────────────────────┐  │   Constants.cs (976 个 const，2718 行)                    │
│ 原生层 src/native (Jolt Physics, TaskSystem)  │  └─────────────────────────────────────────────────────────┘
│ 与 src/extension (GDExtension, xatlas ...)    │  ┌─────────────────────────────────────────────────────────┐
└──────────────────────────────────────────────┘  │ 持久化 src/saving: Save / TarHelper / serializers / 升级   │
                                                  └─────────────────────────────────────────────────────────┘
```

### 1.3 目录职责表

| 目录 | 职责 | 代表文件 |
|---|---|---|
| `src/engine` | 与玩法无关的引擎级设施：ECS 世界创建、固定步长世界基类、任务执行器、缓存、输入、调试覆盖层、设置 | `ThriveWorld.cs`、`TaskExecutor.cs`、`attributes/*`、`DebugOverlays.cs` |
| `src/general` | 跨阶段游戏数据：物种、世界、昼夜、世界效果、难度、图鉴、基础 Stage/Editor/HUD 类 | `GameWorld.cs`、`Species.cs`、`base_stage/WorldSimulation.cs`、`world_effects/*` |
| `src/microbe_stage` | 微生物阶段全部玩法：代谢、器官、化合物云、繁殖、吞噬、AI、编辑、Patch | `MicrobeStage.cs`、`MicrobeWorldSimulation.cs`、`systems/ProcessSystem.cs`、`systems/MicrobeAISystem.cs`、`CompoundCloudPlane.cs` |
| `src/auto-evo` | 自动进化：Miche 树、选择压力、突变策略、迁移、人口模拟、结果与历史 | `AutoEvoRun.cs`、`Miche.cs`、`simulation/MichePopulation.cs`、`steps/ModifyExistingSpecies.cs` |
| `src/multicellular_stage` | 多细胞阶段：CellType、细胞布局、生长/配子/细胞间基质系统 | `MulticellularSpecies.cs`、`systems/MulticellularGrowthSystem.cs` |
| `src/macroscopic_stage` | 宏观阶段（3D 元球生物、编辑器）；使用 `DummyWorldSimulation`，原型 | `MacroscopicStage.cs:11` |
| `src/awakening_stage` / `society_stage` / `industrial_stage` / `space_stage` / `ascension_stage` | 觉醒/社会/工业/太空/飞升阶段的早期原型（建造、科技、城市、舰队等） | `SocietyStage.cs`、`SpaceStage.cs`、`CraftingRecipe.cs` 等 |
| `src/saving` | 存档/读档：tar 容器、二进制归档注册、存档升级链路 | `Save.cs`、`TarHelper.cs`、`serializers/ThriveArchiveManager.cs`、`serializers/EntityWorldSerializers.cs` |
| `simulation_parameters` | 所有 JSON 数值/注册表与 `Constants.cs` 常量 | `microbe_stage/organelles.json`、`bio_processes.json`、`common/auto-evo_parameters.json`、`Constants.cs` |
| `src/native` + `src/extension` | Jolt 物理封装、C/PInvoke 桥、GDExtension（xatlas 等） | `physics/PhysicalWorld.cpp`（1643 行）、`core/TaskSystem.cpp`（651 行） |
| `test/` | 22 个 XUnit 纯 C# 测试文件 + 44 个 gdUnit4 阶段测试文件 + 基准/测试工具 | `test/auto_evo.tests/*`、`test/microbe_stage.tests/*`、`test/utils/TestWorldSimulation.cs` |

### 1.4 入口与一次典型运行的数据流

- 主场景：`project.godot:19` `run/main_scene="res://src/general/MainMenu.tscn"`；游戏内场景由 `SceneManager` 在 `MainGameState` 枚举（`src/saving/MainGameState.cs:10-51`：`MicrobeStage`、`MicrobeEditor`、`MulticellularEditor`、`MacroscopicStage`、`MacroscopicEditor`、`SocietyStage`、`IndustrialStage`、`SpaceStage`、`AscensionCeremony`）间切换。
- 一帧的主控制流：`MicrobeStage._Process`（`src/microbe_stage/MicrobeStage.cs:420`）→ 基类 `CreatureStageBase._Process` 做重生计时与性能采样（`src/general/base_stage/CreatureStageBase.cs:103-160+`）→ 上报玩家位置后调用 `WorldSimulation.ProcessAll(delta)`（`MicrobeStage.cs:448`）→ `ProcessLogic`（固定步长，`WorldSimulation.cs:183`）与 `ProcessFrameLogic`（表现，`WorldSimulation.cs:340`）→ 物理独立后台步进 → 回到 `_Process` 更新教程事件/HUD；同时 `StageBase._Process` 每帧调用 `GameWorld.Process(delta * timescale)` 只推进 `DayNightCycle`（`src/general/base_stage/StageBase.cs:181`；`GameWorld.cs:382-386`）。

### 1.5 全模块覆盖表（顶层目录 + `src/` 全部子目录，一行一模块）

| 模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/microbe_stage` | 微生物阶段全部玩法模拟、组件、系统、编辑器、Patch 管理 | `MicrobeStage.cs`、`MicrobeWorldSimulation.cs`、`systems/ProcessSystem.cs`、`CompoundCloudPlane.cs`、`PatchManager.cs` | 是（核心文件全文+其余分段） | Arch ECS 60Hz 系统 + 化合物云 SIMD 网格 + 代谢/繁殖/吞噬/AI | 代谢、云流体、细胞繁殖、Patch→Spawner 映射 |
| `src/multicellular_stage` | 多细胞阶段：CellType、细胞布局、生长/配子/基质/延迟群落系统 | `MulticellularSpecies.cs`、`systems/MulticellularGrowthSystem.cs`、`CellType.cs` | 部分（结构+检索） | 多细胞复用 `MicrobeWorldSimulation`，新增 4 个系统（生长、配子、细胞间基质、延迟群落） | 由单细胞系统复用扩展出群体形态 |
| `src/auto-evo` | 自动进化：Miche 树、选择压力、突变策略、迁移、种群模拟、历史结果 | `AutoEvoRun.cs`、`Miche.cs`、`simulation/MichePopulation.cs`、`steps/ModifyExistingSpecies.cs` | 是 | 生态位树竞争 + 能量分配 + 定向突变 + 可并发步骤 | Miche 生态位模型、突变策略、后台预测 |
| `src/engine` | 引擎级基础设施：ECS 世界、固定步长、任务执行器、属性、调试 UI、设置、输入 | `ThriveWorld.cs`、`TaskExecutor.cs`、`WorldSimulation`（在 general/base_stage）、`attributes/*`、`PauseManager.cs` | 是（部分） | ECS 薄封装、线程池 + Arch JobScheduler、声明式系统元数据 | 属性驱动的线程安全声明、CommandBuffer 池 |
| `src/general` | 跨阶段数据与基类：GameWorld、Species、Patch、昼夜、世界效果、难度、编辑器基类、HUD 基类 | `GameWorld.cs`、`Species.cs`、`base_stage/WorldSimulation*.cs`、`world_effects/*`、`base_stage/EditorBase.cs` | 是（核心全文） | 世代级 `IWorldEffect` 管线、物种/历史数据模型、Stage/Editor 模板方法 | 双时钟（固定逻辑/世代跳跃）、效果注册表 |
| `src/gui_common` | 通用 GUI 控件与主题（富文本、提示、下拉、图表等） | `CustomRichTextLabel.cs` 等 84 个文件 | 否（未精读） | Godot 控件扩展与通用组件 | 非本次重点，不含模拟逻辑 |
| `src/tutorial` | 新手教程状态机与事件定义 | `TutorialState` 相关文件（70 个 `.cs`） | 否（仅知被 Stage 事件驱动） | 事件驱动教程（`TutorialState.SendEvent`） | 可借鉴其事件驱动的教程钩子 |
| `src/saving` | 存档读档：tar 容器、归档注册表、序列化器、版本升级链、存档 GUI | `Save.cs`、`TarHelper.cs`、`serializers/ThriveArchiveManager.cs`、`serializers/EntityWorldSerializers.cs`、`SaveUpgrader.cs` | 部分（核心分段） | `.tar.gz` 三文件 + 二进制显式序列化 + 实体引用重映射 | 显式版本化二进制存档 + ECS 世界逐块序列化 |
| `src/thriveopedia` | 游戏内百科/图鉴 | 33 个 `.cs` | 否 | 数据展示 | 非核心 |
| `src/macroscopic_stage` | 宏观 3D 生物阶段（元球网格、皮肤、相机、编辑器），使用 `DummyWorldSimulation` | `MacroscopicStage.cs:11`、`MacroscopicMetaball.cs`、`MacroscopicSpecies.cs` | 否（确认其为原型） | 非 ECS 的简化实现；`DummyWorldSimulation` 占位 | 验证“阶段可插拔但模拟不统一”的代价 |
| `src/awakening_stage` | 觉醒阶段原型：建造、制作配方、装备、科技、世界资源 | `CraftingRecipe.cs`、`StructureDefinition.cs`、`TechWeb.cs`、`InteractableSystem.cs` | 否 | 物品/配方/结构定义 + 交互系统 | 数据驱动的配方/结构注册 |
| `src/society_stage` | 社会阶段原型：社会生物、资源容器、建筑、科技进度、市民移动系统 | `SocietyStage.cs`、`CitizenMovingSystem.cs`、`SocietyStructureSystem.cs` | 否 | 简化战略层 + 少量 ECS 系统 | 早期阶段，参考价值有限 |
| `src/industrial_stage` | 工业阶段原型：城市、建造队列、单位 | `IndustrialStage.cs`、`CitySystem.cs`、`UnitType.cs` | 否 | 战略层占位 | 同上 |
| `src/space_stage` | 太空阶段原型：星球、舰队、空间结构 | `SpaceStage.cs`、`SpaceFleet.cs`、`SpaceStructureDefinition.cs` | 否 | 战略层占位 | 同上 |
| `src/ascension_stage` | 飞升结局过场 | `AscensionCeremony.cs` | 否 | 过场 | 无 |
| `src/benchmark` | 游戏内性能基准场景（微生物/云） | `microbe/MicrobeBenchmark.cs`、`microbe/CloudBenchmark.cs`、`BenchmarkBase.cs` | 是（样本） | 阶段化压力测试（150 细胞→2500 上限、AI 战斗、死亡吞吐）并收集 FPS | 内置基准做性能回归 |
| `src/modding` | Mod 加载与接口：`IMod`、`ModInterface` 事件、Steam Workshop | `ModLoader.cs`、`ModInterface.cs`、`IModInterface.cs` | 部分（接口检索） | C#/Harmony 程序集或 PCK；事件钩子 | Mod 事件钩子设计 |
| `src/native` | C++ 原生层：Jolt 物理封装、C 互操作、原生任务系统、CPU 检测 | `physics/PhysicalWorld.cpp`（1643 行）、`interop/CInterop.cpp`、`core/TaskSystem.cpp` | 否（仅结构与行数） | 原生物理后台步进 + P/Invoke | 物理与托管解耦、线程配额同步 |
| `src/extension` | GDExtension：xatlas 展开、DebugDrawer 等 | `atlas/xatlas.cpp`、`nodes/DebugDrawer.cpp` | 否 | Godot 原生扩展 | 无 |
| `src/tools` | 开发工具：`GenerateThreadedSystems` 生成并行时间表 | `GenerateThreadedSystems.cs`（1084 行）、`SystemToSchedule.cs`、`ThreadedRunSimulator.cs` | 部分（核心函数） | 反射解析属性→生成调度代码→模拟验证负载 | 可借鉴的“编译期调度表”思路 |
| `src/stage_starters` | 新游戏启动器与阶段预设 | 6 个 `.cs` | 否 | 启动新游戏参数 | 无 |
| `src/steam` | Steam 集成（成就、Workshop） | 9 个 `.cs` | 否 | Steamworks 封装 | 无 |
| `simulation_parameters` | JSON 注册表 + `Constants.cs` | `SimulationParameters.cs`、`Constants.cs`、`microbe_stage/*.json`、`common/auto-evo_parameters.json` | 是（部分） | 启动加载并校验注册表；976 个 const 平衡常量 | 数据驱动定义 + 集中式常量（需警惕膨胀） |
| `test` | 测试代码：XUnit 纯 C#、gdUnit4 Godot 测试、基准、测试工具 | `test/auto_evo.tests/*`、`test/microbe_stage.tests/*`、`test/code_tests/*`、`test/utils/TestWorldSimulation.cs` | 是（样本） | 双测试栈 + 轻量 `TestWorldSimulation` 可运行世界 | 测试替身与双栈策略 |
| `doc` | 工程文档：架构、Auto-Evo、存档、测试、风格、性能剖析 | `architecture.md`、`auto_evo.md`、`saving_system.md`、`testing.md` | 是（多篇） | 决策与规范的一手来源 | 文档与代码同仓维护 |
| `Scripts` | 开发 CLI：构建、检查、测试运行、翻译抽取、原生库下载 | `Program.cs`、`CodeChecks.cs`、`TestRunningHelpers.cs` | 否（仅入口） | `dotnet run --project Scripts -- test/check` | 统一开发入口 |
| `third_party` | vendored 依赖：Arch、Arch.Extended、JoltPhysics、FastNoiseLite、boost、godot-cpp 等 | `Arch/`、`JoltPhysics/`、`Directory.Build.props` | 否 | Arch 用本地 fork 覆盖 NuGet 引用 | 注意许可证与升级成本 |
| `RevolutionaryGamesCommon` | 子模块：SharedBase 归档/工具库、启动器共享 | `SharedBase/Archive/*` | 部分（归档 API 检索） | `IArchivable`/`ISArchiveWriter` 基础设施 | 可独立复用的二进制归档库 |
| `ThriveScriptsShared` | 脚本与游戏共享的常量/工具 | 项目引用 | 否 | 少量共享类型 | 无 |
| `assets`、`locale`、`shaders`、`addons`、`lib`、`merge_drivers`、`podman`、`native_libs` | 美术/音频/翻译/着色器/编辑器插件/平台脚本 | `.tscn`、`.gdshader`、`gdUnit4`、`.po` | 否 | 资产与本地化 | 着色器与模拟共享常量（流体场）属于需要关注点 |

## 2. 核心模拟循环与时间调度

### 2.1 三层时钟：固定逻辑 60Hz、每帧表现、后台物理

Thrive 把“游戏逻辑”和“画面表现”拆成两个入口，由 `WorldSimulation.ProcessAll(float delta)` 统一驱动（`src/general/base_stage/WorldSimulation.cs:154-174`）：

1. **逻辑时钟（固定步长）**：`ProcessLogic` 中 `accumulatedLogicTime += delta * WorldTimeScale`（`WorldSimulation.cs:194`）；若累积时间不足 `minimumTimeBetweenLogicUpdates`（默认 `1 / 60.0f`，`WorldSimulation.cs:36`）则直接返回 `false`，本帧不做模拟。单次模拟前若累积时间超过 `Constants.SIMULATION_MAX_DELTA_TIME = 0.2f`（`simulation_parameters/Constants.cs:20`），会被**截断**到 0.2 秒并记录 `missedUpdates`，注释写明这是“防止卡顿造成模拟不稳定尖峰，代价是极低帧率下游戏变成慢动作”（`WorldSimulation.cs:201-217`）。当 `WorldTimeScale > 1` 且连续追不上时打印 `"World time scale is higher than we have processing power for"`（`WorldSimulation.cs:207-213`），并在 `GetAndResetTrackedSimulationSpeedRatio` 中以 `successfulUpdates / (successful + missed)` 向 UI 报告实际速度比（`WorldSimulation.cs:580-594`）。**注意**：一次 `ProcessLogic` 只执行一次固定逻辑，余量被清零（`accumulatedLogicTime = 0`，`WorldSimulation.cs:319`），所以“加速”不是多跑 tick，而是提高 `WorldTimeScale` 让每次固定逻辑的 `delta` 变大。
2. **帧逻辑（可变步长）**：`ProcessFrameLogic` 只跑“确实需要帧精度”的表现相关系统；当前生成的帧逻辑仅包含 `colourAnimationSystem`、`microbeShaderSystem`、`tintColourApplyingSystem` 三个系统（`MicrobeWorldSimulation.generated.cs:675-702` 注释“低帧系统数，暂不并行”）（`MicrobeWorldSimulation.generated.cs:675-702`）。文档明确要求帧逻辑**不得读取物理状态**，因为下一次物理步可能已在另一线程运行（`WorldSimulation.cs:333-339`）。
3. **物理时钟（后台线程 + 自适应降级）**：`WorldSimulationWithPhysics` 在 `OnStartPhysicsRunIfTime` 里把物理步进放到后台线程 `Physics.ProcessPhysicsOnBackgroundThread(physicsDelta)`（`src/general/base_stage/WorldSimulationWithPhysics.cs:129-158`），下一帧开始前用 `WaitForStartedPhysicsRun()` 等待上一轮完成。每次物理运行耗时与真实经过时间在 `RecordPhysicsPerformance` 中比较（`WorldSimulationWithPhysics.cs:206-260+`）：每 1 秒评估一次（`PhysicsEvaluationPeriod = 1`，第 27 行），若“物理耗时 > 真实经过时间”就把 `PhysicsSteppingState` 降一档：`FullSpeed → ThirtyUpdatesPerSecond → TenUpdatesPerSecond → HalfSimulationTime → QuarterSimulationTime`（第 55-62 行），并把 Jolt 步长从 `1/60` 调到 `1/30`、再到 `1/10`（`ApplyPhysicsSteppingState`）；后两档不改步长而是把传给物理的 `delta` 乘以 `0.5`/`0.25`（第 135-140 行）。性能恢复时每 90 秒（`PhysicsRecoveryInterval`，第 32 行）尝试升回一档，若 FPS 恢复得很好则在 0.2 秒后快速升档（第 223-253 行）。[归纳] 这是一个“按实测负载自动降级物理精度/频率”的 LOD 机制，防止物理拖垮整个模拟。

### 2.2 分频与并发：由属性生成的时间表（不是运行时调度器）

Thrive 没有用通用任务图，而是用**源码生成**把系统依赖编译成静态的“时间槽（Timeslot）”序列：

- 每个系统在类上声明 `[RunsAfter]`/`[RunsBefore]`、`[ReadsComponent]`/`[WritesToComponent]`、`[RunsOnMainThread]`、`[RuntimeCost(n)]`、`[RunsConditionally]`、`[RunsWithCustomCode]`、`[RunsOnFrame]` 等（`src/engine/attributes/*.cs`）；系统内的查询方法用 Arch 的 `[Query(Parallel = true)]` 标注实体级并行。
- 工具 `src/tools/GenerateThreadedSystems.cs`（配合 `SystemToSchedule.cs`，1084 行）通过反射解析这些属性，生成 `MicrobeWorldSimulation.generated.cs`（`doc/architecture.md:163-176`）。生成器把系统分配到 2 条线程的多个时间槽，槽间用 `SimpleBarrier(2)` 同步（`MicrobeWorldSimulation.generated.cs:11-37`）。`TargetThreadCount = 2` 是硬编码常量（`src/tools/GenerateThreadedSystems.cs:25`），注释解释“拆太多任务只会因上下文切换降低性能”。
- 运行时决定是否走多线程：`MicrobeWorldSimulation.OnProcessFixedLogic` 计算 `availableThreads = TaskExecutor.Instance.ParallelTasks`，若设置开启“游戏过程中跑 Auto-Evo”则**预留 1 条线程**给 Auto-Evo（`--availableThreads`）；若关闭多线程或开启严格组件访问检查，则强制 `availableThreads = 1`；只有 `availableThreads > TargetThreadCount + 1`（即 >3）才调用 `OnProcessFixedWithThreads`，否则退化到 `OnProcessFixedWithoutThreads`（`src/microbe_stage/MicrobeWorldSimulation.cs:419-446`）。生成文件里两种模式都是“系统列表线性调用 `BeforeUpdate/Update/AfterUpdate`”，多线程版只是把不同时间槽分发到一个 `Task` 和主线程（`MicrobeWorldSimulation.generated.cs:17-199` vs `411-668`）。
- 开发者可用的调试开关：`UseCheckedComponentAccess`（临时禁用并行查询并让未声明组件的访问抛异常）、`MeasureThreadWaits`、`DebugGuardComponentWrites`（`GenerateThreadedSystems.cs:27-60`；`doc/architecture.md:178-222`）。

### 2.3 结构修改：命令缓冲、销毁队列与 “Invoke” 后置回调

由于系统可能在多线程运行，更新期间**禁止增删实体/组件**（`doc/architecture.md:126-144`）。`WorldSimulation` 提供了四套延迟机制：

- **CommandBuffer 池**：`StartRecordingEntityCommands()` 从 `availableRecorders` 队列取或新建，`FinishRecordingEntityCommands()` 归还；非空的 recorder 放进 `nonEmptyRecorders`；Update 结束后由 `ApplyRecordedCommands()` 逐个 `Playback(EntitySystem)`（`WorldSimulation.cs:447-518`，第 232、276-279、541-576 行）。DEBUG 下若 recorder 未归还或重复归还会抛异常。
- **销毁队列**：`DestroyEntity` 只是把实体放入 `QueuedForDelete`（`WorldSimulation.cs:135-149`），更新前/后 `ProcessDestroyQueue()` 调用 `PerformEntityDestroy`（先 `OnEntityDestroyed` 钩子清理物理/信号/殖民地索引，再 `EntitySystem.Destroy`，`WorldSimulation.cs:696-709`、`743-850`）。
- **后置回调队列**：`Invoke(Action)` 入队 `queuedInvokes`，在命令应用与销毁处理之后统一执行（`WorldSimulation.cs:286-292`、`305-317`），用于需要在世界回到一致状态后执行的逻辑。
- **不保存实体集合**：`EntitiesToNotSave`（`UnsavedEntities`，`src/general/base_stage/UnsavedEntities.cs:16`）记录“濒死但还要播动画”的实体，存档时被跳过（`WorldSimulation.cs:21-25`、`640-652`）。

此外 `CheckWorldConsistency(checkpoint)` 在每个阶段（逻辑开始、命令应用后、系统更新后、销毁后、Invoke 后、帧逻辑后）可开启 ECS 世界一致性检查，并打印“数据从哪个 checkpoint 开始变坏”（`WorldSimulation.cs:227-284`、`711-730`），配合 `EntityWorldConsistencyChecks` 定位数据损坏。

### 2.4 世代级“大时间”：进入编辑器就是一次 5000 万年跳跃

游戏内实时模拟的 delta 只影响族群生灭；真正的宏观时间由**进入编辑器**触发：

- `EditorBase.EditorTimeStep => 1`（`src/general/base_stage/EditorBase.cs:206`）；进入编辑器时 `ElapseEditorEntryTime()` 调用 `GameWorld.OnTimePassed(EditorTimeStep)`（`EditorBase.cs:1029-1031`）。
- `GameWorld.OnTimePassed` 先把 `TotalPassedTime` 设为 `CalculateNextTimeStep(timePassed) = TotalPassedTime + timePassed * Constants.EDITOR_TIME_JUMP_MILLION_YEARS * 1000000`（`GameWorld.cs:534-543`），其中 `EDITOR_TIME_JUMP_MILLION_YEARS = 50`（`Constants.cs:1692`），即每次进入编辑器（`EditorBase` 传 `EditorTimeStep = 1`）推进约 5000 万年；随后执行 `TimedEffects.OnTimePassed(timePassed, TotalPassedTime)`。`AutoEvoExploringTool` 也以 `gameWorld.OnTimePassed(1)` 手动推进（`AutoEvoExploringTool.cs:625`）。
- `TimedWorldOperations` 按注册顺序遍历全部 `IWorldEffect`（`src/general/TimedWorldOperations.cs:46-75`），每个效果拿到 `elapsed` 与 `totalPassed` 两个时间尺度自行决定变化速率。

### 2.5 端到端调用链（一）：从一帧输入到细胞分裂与渲染

1. **输入与玩家位置**：`MicrobeStage._Process`（`MicrobeStage.cs:420`）读取玩家实体 `WorldPosition` 并调用 `WorldSimulation.ReportPlayerPosition(position)`（`MicrobeStage.cs:436`）→ `WorldSimulation.ReportPlayerPosition` 记录 `PlayerPosition` 并触发 `OnPlayerPositionSet`（`WorldSimulation.cs:560-566`）→ `MicrobeWorldSimulation.OnPlayerPositionSet` 通知 `CountLimitedDespawnSystem`、`SpawnSystem`、`MicrobeTerrainSystem`、`CompoundCloudSystem`（`MicrobeWorldSimulation.cs:468-478`）。玩家输入组件 `MicrobeControl` 由 `PlayerMicrobeInput` 写入，AI 则由 `MicrobeAISystem` 写入。
2. **固定逻辑步**：`ProcessAll` → `ProcessLogic` → `OnProcessFixedLogic` → 生成的系统序列。以代谢为例：`CompoundAbsorptionSystem`（`systems/CompoundAbsorptionSystem.cs:33-61`，并行查询）把 `CompoundCloudSystem` 中玩家半径内的化合物转入 `CompoundBag`；随后 `ProcessSystem.Update`（`systems/ProcessSystem.cs:1300-1358`，`[Query(Parallel=true)]`，但类标记 `[RunsOnMainThread]`，见第 28-38 行）对每个实体调用 `ProcessNode`（第 1340 行）→ `RunProcess`（第 1412 行）计算环境输入系数、空间约束、消耗输入、产出 ATP/葡萄糖，并标记 `bag.SetUseful`；之后 `OsmoregulationAndHealingSystem` 扣除渗透压 ATP、回血并处理 ATP 归零伤害（`systems/OsmoregulationAndHealingSystem.cs:67-104`）。
3. **繁殖与分裂**：`MicrobeReproductionSystem.Update`（`systems/MicrobeReproductionSystem.cs:305-356`）→ `HandleNormalMicrobeReproduction`（第 369 行）先扣基础繁殖成本，再给每个器官 `GrowOrganelle` 喂化合物，满 1.0 后 `SplitQueuedOrganelles` 复制器官并调用 `Organelles.OnOrganellesChanged` 重建代谢；全部完成后 `ReadyToReproduce`（第 554 行）：AI 细胞在实体上限内直接 `CellProperties.Divide` 生成子细胞，并通过 `GameWorld.AlterSpeciesPopulationInCurrentPatch(..., +50, "REPRODUCED")` 改写本 Patch 的种群统计（第 587-601 行；`Constants.cs:1303`）；玩家细胞则只置 `AllOrganellesDivided = true` 并触发 `OnReproductionStatus` 回调，由 HUD 打开编辑器（见 §5.4）。
4. **结构修改后处理**：系统内部通过 `StartRecordingEntityCommands` 录制生成/附加/销毁，在系统序列结束后 `ProcessLogic` 依次执行 `ApplyRecordedCommands`、`ProcessDestroyQueue`、`queuedInvokes`，最后 `OnProcessPhysics` 启动后台 Jolt 步进（`WorldSimulation.cs:229-320`、`668-672`）。
5. **表现**：`ProcessFrameLogic` → 颜色/着色器/染色系统（`MicrobeWorldSimulation.generated.cs:675-702`）；实体视觉节点由 `MicrobeVisualsSystem`、`SpatialAttachSystem`、`SpatialPositionSystem` 在固定/帧逻辑里挂到 `visualsParent`（`MicrobeWorldSimulation.cs:207-213`，`Init` 传入的 Godot 节点），窗口渲染由 Godot 完成。

## 3. 世界生成与环境模拟

Thrive 的“世界”不是瓦片地形，而是**区域（region）—生态区（patch，即 biome 实例）**的图结构；每个 patch 拥有一套可长期变化的化合物/温度/光照/压力条件与一个物种种群字典（`src/microbe_stage/Patch.cs:35-47`、`109-135`）。

### 3.1 Patch 地图生成管线（`PatchMapGenerator.Generate`，`src/microbe_stage/PatchMapGenerator.cs:12-229`）

1. **规模**：按 `WorldSize` 取 region 顶点数：Small `random.Next(4, 6)`、Medium `7..8`、Large `10..11`（第 25-43 行），最小中心距 `minDistance = 180`（第 45 行）。
2. **区域构成**：每 region 先建类型：第一个必为 `Sea`，第二个必为 `Continent`，之后按 `GetRandomRegionType` 按世界大小/温度随机（第 68-88 行、231-267 行）。Continent 至少含一个 Coastal 或（启用彩蛋且掷中时）Banana，并可加 Estuary/Tidepool；Sea/Ocean 至少含一个表层 biome（`GetRandomSurfaceBiomeType`）与 Seafloor，中间按深度顺序添加 Mesopelagic/Bathypelagic/Abyssopelagic，且有概率生成 Vents；任意 region 有 1/2 概率加 Cave（第 91-161 行）。
3. **预定义 biome 的深度区间**（`NewPredefinedPatch`，约 829-940 行）：Epipelagic/Coastal/Estuary/IceShelf 0–200m，Tidepool 0–10m，Mesopelagic 200–1000m，Cave 200–1000m，Bathypelagic 1000–4000m，Abyssopelagic 与 Seafloor 4000–6000m，Vents 2500–3000m。深度决定海底光照、压力与昼夜可用性。
4. **二维布局与图连通**：region 坐标用随机尝试 + 最小间距检查生成（`GenerateCoordinates`，`Constants.PATCH_GENERATION_MAX_RETRIES` 上限，第 466-498 行）；region 间先用 **Delaunay 三角剖分**得到稠密图（第 201 行 `DelaunayTriangulation`，定义在 342 行），再 `SubtractEdges` 随机删边到 `edgeCount = random.Next(vertexCount, max(vertexCount+1, 2*vertexCount-4))`，每次删边后用 DFS `CheckConnectivity` 保证图连通（第 196-202 行、353-420 行）；然后 `LinkRegions` 建邻接、`ConnectPatchesBetweenRegions` 仅连接同层或顶层 patch，最后 `CreateAdjacenciesFromPatchData()` 写入 `Patch.Adjacent`（第 204-215 行）。
5. **patch 内物理量**：每个 patch 的压力由平均深度按液体静压公式计算（`CalculatePressure`，第 305-319 行：`hydrostaticPressure = liquidDensity * gravityAcceleration * depthInMeters`，默认 `g=9.81`）；海底光照按 `sunlightAmount = pow(0.977237220956, depth) `降衰减（约每米乘 0.977，约 200m 处衰减到 ~0.01，注释说 0m→1、200m→0.01 并在 0.01 处截断，第 571-574 行）。
6. **环境随机化**：`ApplyPatchEnvironmentVariation`（第 1003-1037 行）按 `WorldGenerationSettings` 的化合物等级（None/VeryLow/Low/Average/High/VeryHigh）对 Hydrogensulfide、Glucose、Iron、Ammonia、Phosphates、Radiation 的 `Amount` 与 `Density` 乘随机系数（`ApplyCompoundVariation`，第 1081-1137 行），表层 patch 再叠加温度区间随机（Cold/Temperate/Warm，第 1039-1079 行），并记录 `StartingTemperatureValue` / `StartingSunlightValue` 供后续 patch 事件做基准。
7. **起始点**：`ConfigureStartingPatch` 按玩家选择的生命起源把 `Map.CurrentPatch` 设为 Vents（Vent）、Tidepool（Pond）或随机 patch（Panspermia），并把玩家物种以 `INITIAL_SPECIES_POPULATION = 100`（`Constants.cs:490`）放入（第 920-945 行）。

[归纳] 该生成器**没有**侵蚀、水文、气候环流等真实地形模拟；它用“图 + 深度 + 随机参数”换取可快速生成、可在文本/2D 图上展示且可被 Auto-Evo 以图算法消费的生态拓扑。对自研世界模拟而言，这是“宏观层用图、微观层用网格”的典型双尺度折中。

### 3.2 世代级世界效果（`TimedWorldOperations` + `IWorldEffect`）

`GameWorld` 构造时注册一串按顺序执行的效果（`src/general/GameWorld.cs:73-108`）：

| 顺序 | 效果名 | 类 | 作用 |
|---|---|---|---|
| 1 | `photosynthesis_production` | `PhotosynthesisProductionEffect` | 按各 patch 物种的光合/呼吸过程总速率与种群数量，计算 O₂/CO₂ 收支并缓慢修正 biome 环境值 |
| 2 | `volcanism` | `VolcanismEffect` | 火山向 CO₂、温度等 |
| 3 | `ammonia_production` | `AmmoniaProductionEffect` | 氨的缓慢补给 |
| 4 | `nitrogen_control` | `NitrogenControlEffect` | 氮平衡调节 |
| 5-10 | `global_glaciation_event`、`meteor_impact_event`、`underwater_vent_eruption`、`runoff_event`、`upwelling_event`、`current_dilution_event` | `patch_events/*` | 定期触发带持续时间的 patch 级事件 |
| 11 | `patch_events_manager` | `PatchEventsManager` | **必须最后注册**（`GameWorld.cs:85` 注释），把当前激活事件汇总成温度加法/固定值与光照乘法 |
| 12-16 | `sulfide_consumption`、`compound_diffusion`、`iron_oxidation`、`marine_snow`、`reduce_glucose` | 对应类 | 硫化物消耗、跨 patch 化合物扩散、铁氧化、海雪密度、葡萄糖递减 |

- `TimedWorldOperations.OnTimePassed` 对每个效果 try/catch；Release 下某个效果抛异常只打印错误继续执行（`TimedWorldOperations.cs:50-74`），DEBUG 下直接 rethrow。注意 `TimedWorldOperations` 只在 `GameWorld.OnTimePassed` 时运行（不是每 tick）：它把 `elapsed` 与 `totalPassed` 传给各效果，由效果自己决定变化速率（`TimedWorldOperations.cs:36-46` 注释说明这是编辑器里的时间跳跃，与实时局内时间不同）。`RegisterEffect(name, effect, last=true)` 在 `last=false` 时把效果插到倒数第二个位置（`TimedWorldOperations.cs:80-92`）。
- `PhotosynthesisProductionEffect` 的速率缩放：对每个 patch 的每个物种计算每个相关过程的有效速度（`ProcessSystem.CalculateEffectiveProcessSpeedForEffect`），输入系数 0.8、输出系数 1.2、整体乘 `modifier = 0.000012f`（`src/general/world_effects/PhotosynthesisProductionEffect.cs:56-60`、`93-132`），再写回环境。即每次 5000 万年跳跃只做极小步长的环境修正，避免数值爆炸。
- `CompoundDiffusionEffect` 只处理 `CompoundDefinition.Diffusible == true` 的化合物；每个 patch 先按与邻居的“渴望移动量”算出，再按 `targetPatches` 等分给每个邻居并同时从源 patch 扣除（`src/general/world_effects/CompoundDiffusionEffect.cs:57-144`），保持总量守恒。
- `PatchEventsManager` 将 `StartingTemperatureValue + Σ TemperatureAmbientChange`（或事件指定固定值）写回 `Temperature`，`StartingSunlightValue * Π SunlightAmbientMultiplier` 写回 `Sunlight`（`src/general/world_effects/patch_events/PatchEventsManager.cs:54-93`）。

### 3.3 昼夜与光照

`DayNightCycle`（`src/general/DayNightCycle.cs`）提供解析式光照曲线：`DayLightFraction = max(-(FractionOfDayElapsed - 0.5)^2 * daytimeMultiplier + 1, 0)`（第 54-61 行注释与属性），`daytimeMultiplier = 2^(2 / daytimeFraction)`（第 78-82 行），底部由 `CalculateAverageSunlight` 对整日积分得到平均值（第 84-190 行，注释承认这是“相对昂贵的操作”）。`Process(delta)` 按 `FractionOfDayElapsed = (FractionOfDayElapsed + delta / realTimePerDay) % 1` 推进（第 149-153 行），`DEFAULT_DAY_LENGTH = 180` 秒（`Constants.cs:34`，可被世界生成设置覆盖）。模拟侧 `Patch.UpdateCurrentSunlight(multiplier)` 与 `UpdateAverageSunlight` 改写 patch 的 `CurrentCompoundAmounts[Sunlight]`（`Patch.cs:581-600`），`ProcessSystem` 的 `GetAmbient(Compound.Sunlight, CompoundAmountType.Current)` 会读取它，因此光合作用随昼夜变化。

### 3.4 局内流体与化合物云（二维网格 + SIMD + 多线程）

这是 Thriv 微观环境物理的核心，也是最有迁移价值的部分：

- **数据结构**：`CompoundCloudPlane` 是一张可随玩家移动而循环包裹的二维网格，每个格点存 `Vector4 Density`（4 个化合物通道）与 `Vector4 OldDensity`（双缓冲），`PlaneSize = Settings.CloudSimulationWidth`（`Settings.cs:726`：`CLOUD_EXTENT / CloudResolution`，默认分辨率 2，`CLOUD_SIZE = 300`、`CLOUD_EXTENT = 600`，`Constants.cs:186-187`；`Settings.CloudResolution` 默认 2 见 `Settings.cs:394`）。每张平面由 `Constants.CLOUDS_IN_ONE = 4`（`Constants.cs:180`）个化合物共享，整个平面按 `CLOUD_PLANE_SQUARES_PER_SIDE = 3` 切成 3×3 块，边缘宽度 `CLOUD_PLANE_EDGE_WIDTH = 2`（`Constants.cs:182-183`）；`UpdatePosition` 在新位置越界时对移出的边带执行 `PartialClearDensity` 循环复用（`CompoundCloudPlane.cs:336-367`）。
- **扩散（`PartialDiffuse`，`CompoundCloudPlane.cs:916-981`）**：五点为 `new = center*(1-d) + (up+down+left+right)*d/4`，其中 `d = delta * Constants.CLOUD_DIFFUSION_RATE`（`0.007`，`Constants.cs:189`）；内部区域用 AVX2 `Vector256` 一次处理 2 个格点（每个 Vector4 4 个 float，共 8 个 float），标量尾部兜底；边缘仍用原始标量版本 `PartialDiffuseScalar`（第 986 行起）。网格上下/左右环绕（`y==0 ? planeSize-1 : y-1`）。
- **平流与衰减（`PartialAdvect`/`ProcessPixelAdvection`，第 1156-1316 行）**：每个像素取 `FluidCurrentsSystem.VelocityAt(worldPos)`，若速度绝对值之和小于 `CURRENT_COMPOUND_CLOUD_ADVECT_THRESHOLD = 0.15`（`Constants.cs:450`）视为 0；否则 `velocity *= VISCOSITY`（`0.0525f`，第 48 行），用双线性权重把 `decayed = currentDensity * decayRates` 拆到 4 个目标格点（第 1310-1315 行），并用 `(uint)floorX >= (uint)planeSize` 的技巧做环绕（第 1283-1292 行）。同一遍循环里还把密度乘以 `255 / CLOUD_MAX_INTENSITY_SHOWN`（`Constants.cs:192`）用 SSE2 `PackUnsignedSaturate` 压成 RGBA 字节供 `Image` 纹理更新（第 1206-1240 行），即**模拟与贴图打包共用一个 pass**。
- **多线程**：`CompoundCloudSystem._Process` 每 `Settings.Instance.CloudUpdateInterval`（默认 0.04s，`Settings.cs:386`）调用 `UpdateCloudContents`（`CompoundCloudSystem.cs:154-167`、`462-496`）：先 `DiffuseEdges`，再对每张平面 `QueueDiffuseCloud`（3×3 块各一个 Task）与 `QueueAdvectCloud`（按行切片任务），`Task.WaitAll` 后 `UpdateTexture()`。`MicrobeWorldSimulation.cs:263` 有一条明确 TODO：“clouds currently only allow 2 thread to absorb at once”。
- **吸收（`AbsorbCompounds`，`CompoundCloudPlane.cs:776-860`）**：`fractionToTake = 1 - 0.5^(delta / CLOUD_ABSORPTION_HALF_LIFE)`（`Constants.CLOUD_ABSORPTION_HALF_LIFE = 0.02291666666f` s，`Constants.cs:741`，即约每 23ms 吸走一半存量），乘实体吸收倍率；若存储空间不足则按比例缩小；用 `Interlocked.CompareExchange` 对 `Vector4.X/Y/Z/W` 原子扣减（`TakeCompoundInterlocked`，第 642-680 行），成功后把 `taken * ABSORPTION_RATIO` 写回 `CompoundBag`。吸收时还要过滤“非有用且非 AlwaysAbsorbable”的化合物（第 826 行附近），代谢系统通过 `bag.SetUseful` 决定能吸收什么。
- **流体场（`FluidCurrentsSystem`，`src/microbe_stage/systems/FluidCurrentsSystem.cs`）**：加载两张噪声贴图 `CurrentsNoise1.png`/`CurrentsNoise2.png`；`VelocityAt(position)` 计算 `scaledPosition = position * POSITION_SCALING * inverseScale`、`scaledTime = currentsTimePassed * CURRENTS_TIMESCALE * chaoticness`，取两张图在 `(x±t, y±t)` 的 RG 分量，`currentsVelocity = (tex1*2-1) * tex2 * speed`（第 70-87 行）；常量 `CURRENTS_TIMESCALE = 0.25f`、`POSITION_SCALING = 0.9f` 必须与 `CurrentsParticles.gdshader` 保持一致（第 26-28、75 行注释）。`Update` 查询（`[Query(Parallel=true)]`，但系统标记 `[RunsOnMainThread]`）把 `VelocityAt * MAX_FORCE_APPLIED_BY_CURRENTS * delta * effectStrength` 累加到 `ManualPhysicsControl.ImpulseToGive`（第 138-162 行），由物理控制统一下发。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：Arch ECS + 结构体组件 + 同文件扩展方法

- **World 创建**：所有 ECS 世界必须通过 `ThriveWorld.Create()`（`src/engine/ThriveWorld.cs:20-26`），默认 `chunkSizeInBytes = 16384`、`minimumAmountOfEntitiesPerChunk = 100`、`archetypeCapacity = 2`、`entityCapacity = 64`，内部调用 `Arch.Core.World.Create(...)`。首次创建前加锁扫描程序集里所有实现 `IArchivableComponent` 或带 `[ComponentIsReadByDefault]` 的未抽象类型并注册到 `ComponentRegistry`（第 28-58 行），并断言检测到的组件数不少于 75（第 53-54 行）。
- **组件是纯数据 struct**：不带方法（除构造函数），复杂操作放在同文件的 `static class XxxHelpers` 的 `this ref Xxx` 扩展方法里（`doc/architecture.md:43-72`）。原因是 struct 避免堆分配、提升缓存局部性，但 C# 值拷贝代价高，因此到处用 `ref`（`doc/architecture.md:60-72`）。
- **Query 驱动**：系统以 `BaseSystem<World, float>` 派生，查询方法用 `[Query]`/`[Query(Parallel = true)]` 与 `[All<...>]`/`[None<...>]` 描述实体过滤，例如 `MicrobeReproductionSystem.Update` 的查询要求 `All<CellProperties, MicrobeSpeciesMember, BioProcesses, WorldPosition, MicrobeEnvironmentalEffects, Engulfable, Engulfer>` 且 `None<AttachedToEntity, MulticellularSpeciesMember, GameteCell>`（`MicrobeReproductionSystem.cs:305-316`）。
- **实体句柄**：组件里用 `Entity`（Arch 的 id+worldId+version 句柄）互相引用，如 `Engulfer.EngulfedObjects`、`MicrobeAI.FocusedPrey`、`MicrobeColony.Members`；导航通过 `EntityReference<T>` 或 `Entity.Null` 哨兵。

核心组件职责一览（字段表见 §6.1）：

| 组件 | 位置 | 作用 |
|---|---|---|
| `WorldPosition` | `src/engine/common_components/WorldPosition.cs:10-37` | 位置 `Vector3` + 旋转 `Quaternion`，所有空间系统的根 |
| `Physics` / `ManualPhysicsControl` / `PhysicsShapeHolder` | `src/engine/common_components/` | 原生 Jolt 刚体句柄、冲量与速度控制、形状 |
| `Health` | `src/engine/common_components/Health.cs` | 血量、死亡/死亡已处理标志、受伤冷却 |
| `CellProperties` | `src/microbe_stage/components/CellProperties.cs:16-94` | 细胞颜色、膜类型/刚度、温度、半径（细菌按 `BACTERIA_CELL_SCALE=0.5` 缩放，第 79 行） |
| `OrganelleContainer` | `components/OrganelleContainer.cs:15-170+` | 已放置器官布局、酶/毒素统计、鞭毛/纤毛组件缓存、分化与视觉脏标志 |
| `CompoundStorage` / `CompoundAbsorber` | `components/CompoundStorage.cs:10-23`、`CompoundAbsorber.cs:10-59` | 化合物袋、吸收半径/速率/是否只吸有用物 |
| `BioProcesses` | `components/BioProcesses.cs:9-53` | 活动过程列表 `List<TweakedProcess>`、统计、ATP 产出速度修饰 |
| `MicrobeAI` | `components/MicrobeAI.cs:15-96` | AI 记忆：下次思考时间、目标点、锁定猎物、上一 tick 吸收的化合物（用于梯度）、配偶回应等 |
| `MicrobeControl` | `components/MicrobeControl.cs` | 玩家或 AI 下达的移动方向、状态（`MicrobeState`）、喷射/粘液盾等 |
| `Engulfer` / `Engulfable` | `components/Engulfer.cs`（410 行） | 吞噬者与可吞噬物的状态机（`PhagocytosisPhase`） |
| `MicrobeColony` / `MicrobeColonyMember` | `components/MicrobeColony.cs`（1817 行） | 细胞群落（同一物种多个细胞绑定成实体组）与成员关系 |
| `SpeciesMember` / `MicrobeSpeciesMember` | `components/MicrobeSpeciesMember.cs:1-37` | 实体所属物种（`SpeciesMember` 通用；`MicrobeSpeciesMember` 额外指向 `MicrobeSpecies`） |
| `Spawned` / `TimedLife` | `engine/common_components/` | 实体权重、被限制生成/延迟销毁的元数据 |

### 4.2 AI：定时“思考”+ 物种行为权重 + 阈值决策

`MicrobeAISystem`（`src/microbe_stage/systems/MicrobeAISystem.cs:47`，`[RunsOnMainThread]`，`[RuntimeCost(23)]`）是每个 AI 微生物的大脑：

- **节流**：`Update` 每帧递减 `ai.TimeUntilNextThink`，只有 ≤0 时才思考；思考后重置为 `MICROBE_AI_THINK_INTERVAL + (rand*0.1 - 0.05)`（`MICROBE_AI_THINK_INTERVAL = 0.3f` 秒，`Constants.cs:471`；`MicrobeAISystem.cs:197-203`）。即每个 AI 每秒只思考约 3.3 次，且抖动 ±0.05s 避免全体同帧思考。
- **物种行为向量**：`Species.Behaviour`（`Species.cs:96-101`）包含五个 0–400 的维度：`Activity`、`Aggression`、`Fear`、`Focus`、`Opportunism`（上限见 `Constants.cs:1498-1502`，`MAX_SPECIES_* = 400`）。`ChooseActions` 读取这五个值作为行为参数，并受信号分子（`BecomeAggressive` 使侵略×1.5、恐惧×0.75、活动×1.25）、夜晚（对依赖昼夜变化化合物的物种乘 `GetActivityNightModifier`）和 strain（压力）修正（`MicrobeAISystem.cs:254-320` 区段）。
- **决策优先级**（按 `ChooseActions` 执行顺序）：① 附近捕食者 → `FleeFromPredators`，并可能排队 `FleeFromMe` 信号（第 318-340 行附近）；② 粘液盾（`MucocystShield`）状态维护；③ 辐射过高 → 远离放射性块；④ 硫化氢中毒 → 随机转向游走；⑤ ATP 低于阈值时设置 `ATPThreshold` 并可能休息；⑥ `CheckForHuntingConditions` 判断是否捕猎（受 Aggression/Opportunism/毒液/纤毛/规模影响）；⑦ 否则 `SeekCompounds` 按化合物云梯度找食物。每个 AI 从 `thinkRandoms` 池取随机数；`BeforeUpdate` 构建按物种分组的微生物/块缓存（`microbesBySpecies`、`chunkDataCache`、`terrainChunkDataCache`），避免每个实体每次思考都全量扫描（`MicrobeAISystem.cs:80-99`、`150-160+`）。
- **梯度觅食**：`MicrobeAI` 组件保存 `PreviouslyAbsorbedCompounds` 与 `CompoundsSearchWeights`（`MicrobeAI.cs:47-59`）；AI 把上一 tick 每种化合物的吸收量当作当前朝向的“气味梯度”，随机转向后比较吸收变化，决定是否继续靠近（`MoveWithRandomTurn`，`MicrobeAI.cs:171-188`）。这是低成本、无需路径规划的化学趋向性模拟。
- **群体信息素**：`CommandSignaler` 组件 + `EntitySignalingSystem` 实现 `MicrobeSignalCommand`（`FleeFromMe`、`BecomeAggressive` 等）；`EntitySignalingSystem` 在时间表中早于 AI 运行（生成序列 Timeslot 1，`MicrobeWorldSimulation.generated.cs:28-29`），AI 读取 `ReceivedCommand` 并调节行为。
- **群落**：同一物种的细胞可由 `ColonyBindingSystem`、`ColonyCompoundDistributionSystem`、`ColonyStatsUpdateSystem` 组合成 `MicrobeColony`，只有 leader 运行 AI 与移动（`MicrobeReproductionSystem.Update` 用 `None<MicrobeColonyMember>`/`AttachedToEntity` 排除成员；`MicrobeAISystem.microbesQuery` 用 `WithNone<AttachedToEntity>`，见第 71-72 行）。群落聚合的化合物存储由 `ColonyCompoundBag` 统一分配（`ColonyCompoundDistributionSystem` 在 Timeslot 4，生成文件第 61 行）。

### 4.3 实体生成、预算与宏观—微观耦合

- **生成系统**：`SpawnSystem`（`src/microbe_stage/systems/SpawnSystem.cs:24`）持有若干 `Spawner`（`ShuffleBag<Spawner>` 随机选择），每帧最多生成 `MAX_SPAWNS_PER_FRAME = 1` 个（`Constants.cs:1818`），间隔 `interval = 1.0f` 秒（`SpawnSystem.cs:38`），另外每 `DESPAWN_INTERVAL = 0.08f` 秒（`Constants.cs:1839`）做一次超距反生成（`SpawnSystem.cs:140-176`）。`Spawner` 子类 `MicrobeSpawner` 负责生成微生物、细菌群、配子；`ChunkSpawner` 生成化合物块；`CompoundCloudSpawner` 向 `CompoundCloudSystem` 注入云（`Spawners.cs:1740-1930`）。
- **实体预算（实体权重）**：`Spawned` 组件带 `EntityWeight`；预算用“总权重”而非实体数：`MICROBE_BASE_ENTITY_WEIGHT = 2`、`ORGANELLE_ENTITY_WEIGHT = 0.1`、`FLOATING_CHUNK_ENTITY_WEIGHT = 1`、群落成员乘 `0.95`（`Constants.cs:1830-1834`、`430`）。默认上限 `NORMAL_MAX_SPAWNED_ENTITIES = 300`（`Constants.cs:1809`，可在设置 `Settings.MaxSpawnedEntities` 调整，`Settings.cs:444-445`）。`IsUnderEntityLimitForReproducing` 在总权重超过上限某个比例时阻止 AI 繁殖（`SpawnSystem.cs:273-276`）。**生成/反生成半径**：`MICROBE_SPAWN_RADIUS = 350`、`CLOUD_SPAWN_RADIUS = 350`（`Constants.cs:402-407`），反生成半径在生成半径基础上加 `DESPAWN_RADIUS_OFFSET` 再平方保存（`MICROBE_DESPAWN_RADIUS_SQUARED`），避免边界抖动。
- **Patch → Spawner 的宏观—微观映射**（`src/microbe_stage/PatchManager.cs`）：`UpdateSpawners` 依次处理云 spawner、块 spawner、细胞 spawner（第 111-123 行）。`HandleCellSpawns` 对当前 patch 的 `SpeciesInPatch` 按种群降序：
  - 种群来自 `patch.GetSpeciesGameplayPopulation(species)`（玩家死亡/繁殖会即时写入 `gameplayPopulations`，见 `Patch.cs:431-460`），为 0 则跳过；
  - 生成密度公式：`density = max(log(population / MICROBE_SPAWN_DENSITY_POPULATION_MULTIPLIER) * MICROBE_SPAWN_DENSITY_SCALE_FACTOR, 0)`（第 253-255 行），其中 `MICROBE_SPAWN_DENSITY_POPULATION_MULTIPLIER = 1 / 25.0f`、`MICROBE_SPAWN_DENSITY_SCALE_FACTOR = 0.022f`（`Constants.cs:164-170`）——即 **种群的对数缩放**；
  - 玩家物种额外乘 `PLAYER_SPECIES_SPAWN_MULTIPLIER = 0.5f`，若带粘连器官则 `0.7f`（`Constants.cs:104`、`122`；`PatchManager.cs:257-278`）。
  - 云与块密度同样乘 `CompoundDensity` 难度系数与 `CLOUD_SPAWN_DENSITY_SCALE_FACTOR = 10000`（`Constants.cs:140`；`PatchManager.cs:175-225`）。
  [归纳] 这条链路是 Thrive 最干净的“宏观种群 → 微观个体密度”耦合：Auto-Evo 每代改写 `Patch.SpeciesInPatch`，进入 stage 或迁移 patch 时 `PatchManager` 重算 spawner 列表与密度，玩家在局内看到的个体数量只是种群的对数体现。

### 4.4 任务系统

- `TaskExecutor`（`src/engine/TaskExecutor.cs:19`）是单例：自建托管工作线程池 + 把 Arch 的并行查询接到 `Schedulers.JobScheduler(Math.Clamp(ParallelTasks - 2, 2, 4), null)`（第 59-68 行），并向原生层同步 `NativeThreadCount`（第 100-110 行）。线程数 `M=ParallelTasks` 可配置，下限 `MinimumThreadCount = RunAutoEvoDuringGamePlay ? 2 : 1`、上限 `CPUCount`（第 74-76 行）；`RunTasks(List<Task>, runExtraTasksOnCallingThread, catchErrors)` 把任务分发到线程池并等待（第 197-260 行），Auto-Evo `FullSpeed` 模式与物理/云任务共用它。
- 原生侧另有 `TaskSystem`（`src/native/core/TaskSystem.cpp`，651 行）负责 Jolt 内部与并行任务；C# 通过 `NativeInterop.NotifyWantedThreadCountChanged` 告知期望原生线程数（`TaskExecutor.cs:100-110`）。[推断] 托管线程与原生线程分开计数，是为了避免“两边各开满核数导致超额订阅”。
## 5. 宏观系统

Thrive 的“宏观”分成两层：一是**生态宏观**（Patch 图上的种群、灭绝、迁移、环境变化、Auto-Evo），覆盖微生物与多细胞阶段；二是**文明宏观**（觉醒/社会/工业/太空），目前只是原型（§5.6）。最成熟、最具创新性的是 Auto-Evo。

### 5.1 Auto-Evo 总览：一套“每代在后台跑完”的生态位进化系统

官方文档 `doc/auto_evo.md:1-75` 把它定位为“Auto-Evo 不是单一算法，而是 Thrive 的核心长期问题；当前用 Miche Algorithm 求解”。设计约束写在开头：必须能在玩家 PC 上实时运行，同时生成足够多样的可用生物。核心对象与流程：

- **入口**：`AutoEvo.CreateRun(GameWorld, AutoEvoGlobalCache)` 创建 `AutoEvoRun`，若设置 `RunAutoEvoDuringGamePlay` 为真就立即 `Start()`（`src/auto-evo/AutoEvo.cs:8-18`；默认 true 见 `src/engine/Settings.cs:403`）。`GameWorld.IsAutoEvoFinished` 在需要时 `CreateRunIfMissing()` 并启动（`GameWorld.cs:584-595`、`1130-1135`）。
- **后台运行模型**：`AutoEvoRun` 是一个状态机（`GatheringInfo → Stepping → Ended`，`AutoEvoRun.cs:72-89`），`Start()` 把 `Run` 作为 `Task` 投给 `TaskExecutor`（第 220-230 行）；`Run()` 循环调用 `Step()` 直到 `Aborted` 或完成（第 587-618 行）。`Step()` 每次只做一个子步骤，注释要求“单步应当很快（5-20 毫秒），以便中止操作能快速生效”（第 638-642 行）；单步超过 `AUTO_EVO_SINGLE_STEP_WARNING_TIME = 0.4f` 秒时打印警告（`Constants.cs:1690`；`AutoEvoRun.cs:558-582`，仅在 `AUTO_EVO_TRACK_STEP_TIME` 开启时计时，该常量为 false，`Constants.cs:1689` 附近）。`RunDuration`、`PeakMemoryUsage`（仅 Auto-Evo 探索工具启用，`TrackMemoryInfo`）、`CompletionFraction`、`Status` 用于 UI 进度显示（`AutoEvoRun.cs:120-203`）。`OneStep()`/`Continue()` 供探索工具的“单步/继续”按钮使用（第 232-289 行）。
- **外部效果（External Effects）**：局内玩家死亡/繁殖等即时人口变化不直接改 `Patch` 的模拟人口，而是记录到当前 run 的 `ExternalEffects`（“Species may not be messed with while running”，`AutoEvoRun.cs:91-94`；`GameWorld.AlterSpeciesPopulation` 第 642-682 行）；在结果应用前由 `CalculateAndApplyFinalExternalEffectSizes` 换算成常数增量（第 336-379 行），再 `ApplyExternalEffects` 写入结果（第 772-809 行）。玩家物种即使没有结果也保留，以便繁殖奖励能“救活”它（第 788-796 行）。
- **步骤队列**：`GatherInfo(Queue<IRunStep>, long seed)` 生成有序步骤（`AutoEvoRun.cs:449-503`）：
  1. 每个 Patch 一个 `GenerateMiche`（共享同一个 `generateMicheCache`，因此这些步骤不能并发，见 `GenerateMiche.cs:8-12`）；
  2. 每个 Patch 一个 `ModifyExistingSpecies`（各自独立 `SimulationCache`，种子 `WorldSeed.Derive(seed, WorldSeed.Domain.AutoEvoModifySpecies, patch.ID)`）；
  3. 每个物种（仅 `MicrobeSpecies`/`MulticellularSpecies`）一个 `MigrateSpecies`（独立缓存，种子按 species.ID 派生）；
  4. 以上为连续可并发步骤（`IRunStep.CanRunConcurrently`），之后必须顺序执行：`CalculatePopulation`（收集能量信息）、`RegisterNewSpecies`、玩家物种变化钳制 `LambdaStep`（按 `PlayerAutoEvoStrength` 缩放，第 516-551 行）、`RemoveInvalidMigrations`。
  5. 并发约束：`IRunStep.cs:7-22` 说明修改可修改 Miche 树的步骤（`GenerateMiche`、`ModifyExistingSpecies`、带替换物种的 `CalculatePopulation`、`RegisterNewSpecies`）不能同时操作同一 patch 的树；只需只读树的步骤用 `GetReadOnlyMicheForPatch`（`RunResults.cs:547`）。
  6. `FullSpeed` 模式会一次取出最多 1000 个连续的 `CanRunConcurrently` 步骤交给 `TaskExecutor.RunTasks`（`AutoEvoRun.cs:668-702`），用于加载界面等“要立刻算完”的场景；正常游戏内则一次一个步骤以便让出线程与快速响应中止。
- **结果**：`RunResults`（`src/auto-evo/RunResults.cs`，1954 行）用 `ConcurrentDictionary<Species, SpeciesResult>` 收集每个物种的结果（第 33 行；`SpeciesResult` 字段包括 `NewPopulationInPatches`、`OldPopulationInPatches`、`MutatedProperties`、`SpreadToPatches`、`NewlyCreated`、`SplitOff`、`SplitOffPatches`、`SplitFrom`、`EnergyResults`，第 1689-1747 行）。应用在 `RunResults.ApplyResults(GameWorld, skipMutations)`：注册新物种、对已有物种就地 `ApplyMutation`、写入基础人口、迁移、物种分裂（`ApplyBasePopulations`/`ApplyMigrations`/`ApplySpeciesSplit`，第 458-510、1527-1624 行）；`skipMutations` 为 true 时跳过玩家突变的写回（自由建造/预测）。随后 `AutoEvoRun.UpdateMap` 更新全局时间、汇总全局人口、每个 Patch `RecordSnapshot(true)`（保留灭绝物种为 0 的历史），最后 `RemoveExtinctSpecies`（`AutoEvoRun.cs:750-770`；`Patch.cs:549-566`）。

### 5.2 Miche 树：把“生态位”写成可插入的竞争树

- **数据结构**：`Miche`（`src/auto-evo/Miche.cs:28-53`）是树节点，只有 `readonly SelectionPressure Pressure`、`readonly List<Miche> Children`、`Miche? Parent`、`Species? Occupant`、私有 `locked` 与 `Readonly`。有子节点则无占用者；叶节点可被一个物种占据。`Miche.DeepCopy()` 用于给并发步骤提供只读副本（第 311-329 行），`Lock/SetReadOnly` 防止加入模拟后改结构（第 334-355 行）。注意 `GetHashCode` 把可变的 `Occupant` 算进哈希，代码里自己留了 TODO（第 370 行），这也是 `ModifyExistingSpecies` 必须在插入前 `CaptureLeafOccupants`、用列表保存叶节点引用的原因（`ModifyExistingSpecies.cs:220-227`、`88-100`）。
- **生成**（`GenerateMiche.cs:43-73`）：每个 Patch 建一棵动态树：
  - 根 `RootPressure(weight 1)`（只做“必须要有细胞核”的检查/突变策略，`RootPressure.cs:15-19`）；
  - 链式约束：`MetabolicStabilityPressure(10.0)` → `GeneralAvoidPredationSelectionPressure(1.0)` → `EnergyConsumptionPressure(0.4)` → `EnvironmentalTolerancePressure(3)`（权重来自 `AutoEvoGlobalCache.cs:50-54`）；
  - 自养分支：`PhosphatePressure(0.03)` → `AmmoniaPressure(0.03)`（繁殖所需化合物），再按该 Patch 实际拥有的资源挂分支：Glucose（`Amount > 0`）、Iron（存在 ironSmallChunk/ironBigChunk）、HydrogenSulfide（化合物或三种硫块）、Radiation（radioactiveChunk）、Sunlight（`Ambient >= 0.25`）、Temperature（`Ambient > 60` 且非 LAWK）（`GenerateMiche.cs:95-221`）；
  - 捕食/内共生分支：`PredatorRoot(2.0)` 下为 Patch 中每个物种挂 `PredationEffectivenessPressure(targetSpecies, 8.0)`；仅当可捕食目标多于 1 个时保留 `predationGlucose` 子分支；若玩家物种正在内共生该目标，再挂 `EndosymbiosisPressure(1.0)`（第 223-256 行）。
  - 权重含义（`AutoEvoGlobalCache.cs:48-109`）：基础生理约束权重最高（代谢稳定 10、环境耐受 3、捕食根 2、能量消耗 0.4），具体食物来源 0.45–2.0，繁殖微量元素（磷/氨）仅 0.03。这决定了“活下来”绝对优先于“吃得更好”。
- **插入/竞争**（`Miche.InsertSpecies`，`Miche.cs:213-309`）：对每个节点先 `Pressure.Score(species, patch, cache)`；若 `<= 0` 立即剪枝返回 false（第 226-230 行）。叶且空则直接占据。否则对当前子树全部占用者计算本节点压力的相对分 `WeightedComparedScores(myScore, Score(currentSpecies))` 并累加到祖先传下来的 `scoresSoFar`（用按深度复用的字典，`InsertWorkingMemory`，第 388-406 行）。到叶节点时若新物种对现任占用者的累计相对分 `> 0`，则替换占用者（第 277-294 行）。`WeightedComparedScores` 的语义（`SelectionPressure.cs:50-73`）：新物种失败 `-1`；旧分数为 0 则返回权重；新 > 旧返回 `new/old * Weight`；新 < 旧返回 `-(old/new) * Weight`；相等 0。`dry=true` 时只判断能否插入而不修改（迁移与预测用）。
- **能量**：每个叶节点的选择压力负责回答 `GetEnergy(Patch)`——该生态位“可被利用的总能量”。`CompoundCloudPressure.GetEnergy = Density * Amount * AUTO_EVO_COMPOUND_ENERGY_AMOUNT(2400)`（`CompoundCloudPressure.cs:181-189`；`Constants.cs:1603`）；`ChunkCompoundPressure.GetEnergy = Amount^AUTO_EVO_CHUNK_AMOUNT_NERF(0.01) * Density * AUTO_EVO_CHUNK_ENERGY_AMOUNT(9e7)`（`ChunkCompoundPressure.cs:130-148`；`Constants.cs:1604-1605`）。代码注释解释：对化合物块做 `amount^0.01` 的“可达性惩罚”，因为大块可被大量细胞靠排放（venting）白嫖，按体积/表面积直觉加一个亚线性指数；作者也承认这不完全自洽并留了 TODO（第 138-145 行）。

### 5.3 选择压力与适应度：把“玩法数值”写成物种评分函数

以 `CompoundCloudPressure.Score`（`CompoundCloudPressure.cs:103-179`）为例，适应度并非线性资源量，而是多条因子的乘积：

1. `score = speed^0.6 + (pow(nominalStorageCapacity + 1, 0.8) - 1) / 0.8`：速度与“递减收益”的存储容量（第 125-129 行）。
2. 昼夜：若开启昼夜且该物种依赖随昼夜变化的化合物，则夜间活动力 `activity *= clamp(activity / AI_ACTIVITY_TO_BE_FULLY_ACTIVE_DURING_NIGHT, 0.7, 1)`（第 131-140 行）。
3. 行为向量：`activityScore = (activity / MAX_SPECIES_ACTIVITY)^0.4`；`focusScore = 1 + (Focus / 400)^0.4 * AUTO_EVO_MAX_FOCUS_CLOUD_BONUS`；再与化学感受器得分叠加，并按“主动觅食—被动吸收”混合：`score = (score + chemoreceptorScore) * activityScore * focusScore + score * (1 - activityScore * focusScore) * AUTO_EVO_PASSIVE_COMPOUND_COLLECTION_FRACTION(0.1)`（第 142-151 行）。
4. 机会成本：侵略越高越影响吃云（`1 - aggression/400 * AUTO_EVO_MAX_AGGRESSION_GATHERING_PENALTY`），恐惧、机会主义同理（第 153-161 行）。
5. 生存约束：按该物种的实际代谢把资源换算成 ATP，若不足以覆盖维持消耗则整体乘 `min(compoundATP / TotalConsumption, 1)`（第 163-176 行）。

`ChunkCompoundPressure.Score`（`ChunkCompoundPressure.cs:107-272`）结构类似，但改用速度 `^0.4`、能吞噬时给机会主义加成，不能吞噬则乘 `AUTO_EVO_CHUNK_LEAK_MULTIPLIER(0.2)` 且受侵略惩罚；能吞噬性判断要求 `baseHexSize >= chunk.Size * ENGULF_SIZE_RATIO_REQ(1.5)`（第 165-212 行；`Constants.cs:1091`）。[归纳] 这套设计把“AI 行为参数”直接耦合进自然选择：物种若进化出高侵略但又不捕食，在吃云生态位就会吃亏，于是压力会推着突变策略去调整行为。

`SimulationCache`（`SimulationCache.cs:147-177`）把 `(pressure, species, patch)` 的评分缓存到 `Dictionary<ulong, float>`：key 由 `pressure.GetHashCode() << 32 | species 的缓存键`（`GetSpeciesCacheKey`，基于 `Species.AutoEvoAttemptCache`，`Species.cs:66-71`），乘两个大素数并加 `patch.ID` 混淆；用 `CollectionsMarshal.GetValueRefOrNullRef` 避免重复查找。缓存还覆盖能量平衡、速度、基础 hex 尺寸、化合物转化分、捕食分数、过程速度、自供给限制等（第 49-79 行）。种子的稳定性与缓存失效由 `SetSpeciesReplacements` 清空缓存保证（第 108-115 行）。

### 5.4 突变策略与每代变异：定向生成 + MP 预算 + 剪枝

- **突变策略挂在选择压力上**：每个 `SelectionPressure` 构造时带一个 `List<IMutationStrategy<Species>> Mutations`（`SelectionPressure.cs:14-22`）。例如 `CompoundCloudPressure` 的突变列表包括 `RemoveOrganelle(_ => true)`、`AddOrganelleAnywhere.ThatUseCompound(compound)`、加化学感受器、升级化学感受器、对 Activity/Aggression/Fear/Focus/Opportunism 各 ±150 的 `ChangeBehaviorScore`、`AddCellWithOrganelle` 等（`CompoundCloudPressure.cs:25-45`）；`ChunkCompoundPressure` 还加 `ChangeMembraneType("single"/"double")` 与液泡（`ChunkCompoundPressure.cs:27-53`）。策略是“被价值函数选中后才尝试的定向变异”，避免盲搜。
- **预算**：`ModifyExistingSpecies.GenerateMutations` 从 `BASE_MUTATION_POINTS(100) * AIMutationMultiplier` 出发（`ModifyExistingSpecies.cs:183-191`、`230-231`；`Constants.cs:1331`），沿 Miche 路径递归（`depth` 递增），每个策略在路径栈 `pressureStack` 上重复最多 `AUTO_EVO_MAX_MUTATION_RECURSIONS = 3` 轮（`Constants.cs:1661`），并限制 `maxVariants = MAX_VARIANTS_IN_MUTATIONS = 25`（`Constants.cs:1488`；捕食压力下还要除以物种数，最低 5，第 486-505 行附近）；当候选数超限时混合“按适应度排序取前一半”与“随机取一半”以兼顾收敛与多样性（第 576-605 行）。
- **剪枝**：`PruneMutations` 对候选逐层用压力栈中新旧分数比较：在新压力上失败而旧物种通过 → 直接淘汰（-1）；在新压力上通过而旧物种失败 → 保留（1）；否则累加 `WeightedComparedScores`，累计 `>= 0` 才保留（`ModifyExistingSpecies.cs:361-400`）。注释说明“不淘汰对分数无影响的变体，可以注入更多样性”（第 393-395 行附近）。
- **每代尝试上限**：每个物种生成完所有突变后，去重（删掉与父本相同的）、打乱、只保留 `TotalMutationsToTry = 20`（`ModifyExistingSpecies.cs:30`、`195-218`）作为“本轮尝试的突变体”。`MutationsPerSpecies` 配置（默认 5，`simulation-evo_parameters.json`）是每个叶节点前 K 名数量（`ModifyExistingSpecies.cs` 调用 `GetTopMutations(..., MutationsPerSpecies, ...)`）。
- **验证与落地**：`MutationTest` 把所有候选插入可修改 Miche 树（第 220-252 行），`FinalApply` 只保留仍是占用者且未重复的突变体；调用 `MichePopulation.CalculatePopulationInPatch` 估算初始人口，`> AUTO_EVO_MINIMUM_VIABLE_POPULATION(5)` 才执行昂贵的 `OnEdited()`、命名、着色并 `results.AddPossibleMutation`（`ModifyExistingSpecies.cs:254-320`；`Constants.cs:1576`）。被拒突变的叶节点恢复原占用者（第 330-336 行）。多细胞化：只要物种有 Binding Agent 器官就尝试 `GenerateMulticellularVersion` 生成多细胞突变体（第 671-710 行）。
- **分裂/物种形成**：`RunResults` 有 `NewSpeciesType.SplitDueToMutation` / `FillNiche` 等分类；`ApplySpeciesSplit` 处理父种与子种的人口分配与历史记录替换（`RunResults.cs:50-61`、`1551+`）。

### 5.5 人口模拟、迁移与生态结果

- **种群由能量决定**：`MichePopulation.Simulate`（`MichePopulation.cs:15-48`）先 `CopyInitialPopulationsToResults` 把各 Patch 现有模拟人口（并叠加传入的迁移）拷入结果，然后按 `StepsLeft` 迭代 `RunSimulationStep`（每次遍历所有要运行的 Patch）。对每个 Patch：`TryPreparePatchStep` 重建物种集合、叶节点列表与能量字典（第 240-283 行）；对每个叶节点 `CalculateLeafSpeciesScores` 计算每个物种沿叶→根路径的适应度：路径上任一压力 `rawScore <= 0` 则该物种在此叶得 0；否则逐级累加 `rawScore / occupantScore * Weight`，若 `StrictNicheCompetition` 为真则把每级得分平方 `score *= score`（第 289-374 行，第 363-364 行）；平方让“对现任占用者优势越大”的物种获得超线性份额。`AccumulateLeafEnergy` 把该叶节点总能量按 `score / totalScore` 分给各物种并累加到物种总能量（第 376-397 行）。最后 `WritePatchPopulationResults`：`newPopulation = (long)(energy / individualCost)`，单个体成本 `= TotalConsumptionStationary + TotalMovement * Activity / MAX_SPECIES_ACTIVITY`（第 71-83、399-447 行）；没有任何叶节点占据且非玩家的物种人口清零，低于最小可存活人口（5）的也清零（第 418-437 行）。
- **单次人口模拟的复杂度**：[归纳] 设某 Patch 有 S 个物种、L 个叶节点、树深 D，每轮为 O(L × S × D) 次压力评分（多数被 `SimulationCache` 命中），每个 Patch 重复 `StepsLeft` 轮；整个 Run 对所有 Patch 各做一次，再对每物种做一次迁移尝试（O(物种 × Patch × 邻居数)，受 `MoveAttemptsPerSpecies` 限制）。
- **迁移**（`MigrateSpecies.cs:41-156`）：玩家物种跳过（由玩家在编辑器 Patch 地图里手动迁移）；每个 AI 物种有 `MoveAttemptsPerSpecies`（默认 8，`auto-evo_parameters.json`）次尝试；源 Patch 需人口 `>= AUTO_EVO_MINIMUM_MOVE_POPULATION(50)`（`Constants.cs:1580`）；先随机尝试空邻居，再尝试非空但物种尚未存在的邻居；迁移量在源人口的 `[AUTO_EVO_MINIMUM_MOVE_POPULATION_FRACTION(0.1), AUTO_EVO_MAXIMUM_MOVE_POPULATION_FRACTION(0.4)]` 区间内随机（`Constants.cs:1581-1582`）；用**只读** Miche 树做 `dry` 插入验证能否在目标 Patch 立足（说明迁移判断基于“突变前”的树，`IRunStep` 注释/`MigrateSpecies.cs:10-15`）；每个目标 Patch 最多接收一次迁移（数据模型限制，第 53-56 行）。
- **Patch 人口与历史**：`Patch` 用 `PatchSnapshot currentSnapshot`（`BiomeConditions`、`SpeciesInPatch`、`RecordedSpeciesInfo`、`EventsLog`、`ActivePatchEvents`）加 `Deque<PatchSnapshot> history`，`history` 上限 `PATCH_HISTORY_RANGE = 10`（`Patch.cs:25-33`、`549-566`；`Constants.cs:1981`）。除了模拟人口还有 `gameplayPopulations` 覆盖层：局内死亡/繁殖即时改它，`DiscardGameplayPopulations` 在 Auto-Evo 应用结果时丢弃（`Patch.cs:431-460`；`RunResults.cs:505` 附近）。`PatchMap.UpdateGlobalPopulations` 汇总到 `Species.Population`，`RemoveExtinctSpecies` 移除零人口（可为玩家保留一行，`PatchMap.cs:313-345`）。
- **世代历史与谱系**：`GameWorld.GenerationHistory` 是 `Dictionary<int, GenerationRecord>`（`GameWorld.cs:40-42`），`AddCurrentGenerationToHistory` 把 Auto-Evo 结果写入当前代（第 390-404 行）；`EvolutionaryTree`（Swigiyama 布局依赖，`Thrive.csproj` 引用）与 `PieChart` 等 UI 读取历史绘制进化树。`GameWorld.TotalPassedTime` 按进入编辑器的 5000 万年步进（§2.4）。
- **编辑器预测**：`EditorAutoEvoPrediction`（`src/microbe_stage/editor/EditorAutoEvoPrediction.cs:9-140`）在玩家编辑物种时，以 `AUTO_EVO_PREDICTION_UPDATE_INTERVAL = 0.95s`（`Constants.cs:1679`）的防抖启动一次 `EditorAutoEvoRun`（继承 `AutoEvoRun`，带 `EnsurePatchesHaveSpecies` 与替换物种），让玩家在编辑界面看到“其他物种不变时我的新物种会怎样”的预测；预测未完成/被取消时不显示错误。进入编辑器后 `EditorBase.OnEditorReady`（`src/general/base_stage/EditorBase.cs:896-...`）会先 `ElapseEditorEntryTime()` 推进世界时间，再处理 `run.Results`（`CalculateAndApplyFinalExternalEffectSizes`、`EnsureIsNotExtinct`（把玩家从灭绝边缘救回，第 922-925 行附近）、`RegisterNewSpeciesForSummary`、`StorePreviousPopulations`、`LogResultsToTimeline`），然后 `ApplyAutoEvoResults()`（第 1175-1186 行）真正应用并 `ResetAutoEvoRun()`。`EditorBase.OnEditorReady` 之后玩家在编辑器内的修改只影响自己的物种，退出编辑器时 `SetupEditedSpecies` 把 `Generation += 1`（第 1071 行附近）。

### 5.6 世界生成设置、难度与宏观文明阶段的真实完成度

- `WorldGenerationSettings` 控制地图大小、温度、各化合物丰度、生命起源、昼夜开关/日长、`AIMutationMultiplier`、`PlayerAutoEvoStrength`、`CompoundDensity`、`DayNightCycleEnabled`、`LAWK`（仅现实已知器官开关）等（字段被 `PatchMapGenerator`、`AutoEvoGlobalCache`、`AutoEvoRun`、`PatchManager` 直接读取）。
- 宏观文明阶段确实存在类与场景，但**没有生态模拟**：`MacroscopicStage` 继承 `CreatureStageBase<MacroscopicCreature, DummyWorldSimulation>`（`MacroscopicStage.cs:11`），即用空壳模拟器跑 3D 元球生物表现；`GameProperties.StartNewAwareStageGame`/`StartNewAwakeningStageGame`/`StartSocietyStageGame`/`StartIndustrialStageGame`/`StartSpaceStageGame` 只是各自构造预设物种/状态（`GameProperties.cs:183-304`）。觉醒阶段有制作配方/装备/科技/结构/世界资源的 JSON 定义与 `InteractableSystem`；社会/工业/太空各有少量系统（如 `CitizenMovingSystem` 171 行、`SocietyStructureSystem` 156 行、`CitySystem`、`SpaceStructureSystem`），规模远小于微生物与 Auto-Evo。`MacroscopicStage.cs:375-378` 在玩家进入 Aware 阶段时直接弹出占位提示 “You are now aware. This prototype has nothing extra yet, please move to the Awakening Stage.”；`MicrobeStage.cs:1260` 也留有 “TODO: remove this entirely once macroscopic stage is no longer a prototype”。
- [归纳] 对自研项目而言，Thrive 的教训是：**宏观阶段不是“先把 UI 和文明做全”，而是只要底层物种/人口/地图数据模型统一，后面的阶段可以逐段用占位模拟器接上**；但占位期会留下双轨代码（`MicrobeWorldSimulation` 与 `DummyWorldSimulation`），这是可预见的维护代价。

## 6. 关键数据模型与数据结构

### 6.1 组件字段表（ECS 内存布局：struct 值类型，按 Archetype 分 Chunk 存储）

`ThriveWorld.Create` 的默认参数 `chunkSizeInBytes = 16384`、`minimumAmountOfEntitiesPerChunk = 100`、`archetypeCapacity = 2`、`entityCapacity = 64`（`ThriveWorld.cs:20-21`）表明实体按 Arch Archetype-Chunk 紧凑排列；组件都是值类型 `struct`，字段中引用类型（`CompoundBag`、`List<...>`、`Dictionary<...>`、`Membrane`、`Species`）只存指针。下表为精读后整理的源码级字段表：

| 组件（文件:行） | 字段 | 类型 | 语义 / 备注 |
|---|---|---|---|
| `WorldPosition`（`engine/common_components/WorldPosition.cs:10-37`） | `Position` / `Rotation` | `Vector3` / `Quaternion` | `Vector3` 为 12 字节、`Quaternion` 16 字节；必须用构造函数初始化旋转 |
| `CellProperties`（`microbe_stage/components/CellProperties.cs:16-94`） | `Colour` | `Godot.Color` | 细胞基础颜色（8 字节 4×float 或半精度，视 Godot 构建） |
| | `UnadjustedRadius` | `float` | 未乘细菌缩放前的半径；属性 `Radius` 对 `IsBacteria` 乘 `Constants.BACTERIA_CELL_SCALE(0.5)`（第 79 行） |
| | `MembraneType` / `MembraneRigidity` | 引用 / `float` | 膜类型（含 `CanEngulf`、`DissolverEnzyme` 等）与刚度（影响速度/血量/摆动） |
| | `Temperature` | `float` | 当前细胞温度；备注说明放这里是因为 `OrganelleContainer` 已太大（第 33-43 行） |
| | `CreatedMembrane` | `Membrane?` | 运行时表现对象，不存档（第 49、84-93 行） |
| | `IsBacteria` / `HeatInitialized` / `ShapeCreated` | `bool` ×3 | 细菌缩放、热量初始化、形状脏标志；`HeatInitialized` 与 `ShapeCreated` 不写入存档（第 84-93 行） |
| `OrganelleContainer`（`components/OrganelleContainer.cs:15-171`） | `Organelles` | `OrganelleLayout<PlacedOrganelle>?` | 已放置器官（Hex 布局，可存档）；组件本身由器官在加载时重建（第 19-23 行） |
| | `AvailableEnzymes` / `AvailableToxinTypes` | `Dictionary<Enzyme,int>?` / `Dictionary<ToxinType,int>?` | 消化/毒素统计缓存 |
| | `SlimeJets` / `ThrustComponents` / `RotationComponents` / `ActomyosinComponents` | `List<...>?` | 器官组件缓存列表（不存档，加载后重建） |
| | `ActiveCompoundDetections` / `ActiveSpeciesDetections` | `HashSet<(...)>` | 化学感受器感知集合 |
| | `AgentVacuoleCount` / `IronBreakdownEfficiency` / `MucocystCount` / `RadiationProtection` / `HeatCollection` / `HexCount` / `OxygenUsingOrganelles` | `int` | 汇总统计，供代谢、毒素、吞噬、免疫等系统直接读 |
| | `HydrogenSulfideProtection` / `HasSignalingAgent` / `HasBindingAgent` / `HasAxon` / `AllOrganellesDivided` / `OrganelleVisualsCreated` / `OrganelleComponentsCached` | `bool` | 能力与脏标志；`AllOrganellesDivided` 故意不存档以便读档后玩家还能触发编辑器（第 140-150 行） |
| | `OrganellesCapacity` / `AverageToxinToxicity` / `RotationSpeed` | `float` | 容量、平均毒性、旋转速度（越低越快） |
| `CompoundStorage`（`components/CompoundStorage.cs:10-23`） | `Compounds` | `CompoundBag` | 化合物袋（引用类型，存档序列化整袋） |
| `CompoundAbsorber`（`components/CompoundAbsorber.cs:10-59`） | `TotalAbsorbedCompounds` | `Dictionary<Compound,float>?` | 本 tick 吸收量（AI 梯度与教程用） |
| | `AbsorbRadius` / `AbsorbSpeed` / `AbsorptionRate` / `OnlyAbsorbUseful` | `float` ×3 + `bool` | 吸收半径、限速（未实现，非 0 会抛 `NotImplementedException`）、倍率、只吸有用物 |
| `BioProcesses`（`components/BioProcesses.cs:9-53`） | `ActiveProcesses` | `List<TweakedProcess>?` | 合并后的活动过程列表（每个过程类型一条，带 Rate 与 SpeedMultiplier） |
| | `ProcessStatistics` / `ATPProductionSpeedModifier` / `OverallSpeedModifier` | 引用 / `float` / `float` | 统计展示（仅玩家）、ATP 产出速度修饰（负值禁用）、全局速度修饰 |
| `MicrobeAI`（`components/MicrobeAI.cs:15-96`） | `TimeUntilNextThink` / `PreviousAngle` / `TargetPosition` / `PursuitThreshold` / `ATPThreshold` | `float`/`Vector3` | 思考计时、游走朝向、目标点、追猎阈值、休息 ATP 阈值 |
| | `FocusedPrey` / `RespondingToMateCallFrom` | `Entity` | 锁定的猎物、回应配偶呼叫的实体句柄 |
| | `LastSmelledCompoundPosition` | `Vector3?` | 上次嗅到的化合物位置 |
| | `PreviouslyAbsorbedCompounds` / `CompoundsSearchWeights` | `Dictionary<Compound,float>?` | 上一 tick 吸收量（梯度）与搜索权重 |
| | `TimeSinceGameteShoot` / `GameteShootAttemptTimer` / `TimeUntilMateCallCheck` / `HasBeenNearPlayer` | `float`/`bool` | 配子与交互计时/标记 |
| `MicrobeSpeciesMember`（`components/MicrobeSpeciesMember.cs:9-23`） | `Species` | `MicrobeSpecies` | 用 `[ComponentIsReadByDefault]` 标记“虽被读但可并发写特定字段”（见 attributes） |

`CompoundBag` 自身字段（`src/microbe_stage/CompoundBag.cs:11-61`）：

| 字段 | 类型 | 语义 / 容器选型 |
|---|---|---|
| `Compounds` | `Dictionary<Compound, float>` | 化合物存量；`Compound` 是 `ushort` 枚举，哈希为整数，极小；json/存档序列化此字典 |
| `compoundCapacities` | `Dictionary<Compound, float>?` | 按化合物特化的容量（液泡等器官提供）；为空时使用 `NominalCapacity`；从 `NominalCapacity` 起累加（第 138-160 行） |
| `nominalCapacity` | `float` | 默认容量；负值抛异常（第 45-55 行） |
| `usefulCompounds` | `HashSet<Compound>`（不存档） | 每 tick 由 `ProcessSystem` 的 `bag.ClearUseful()` 后按过程输入输出重新 `SetUseful` 计算；“有用”决定能否吸收、能否存放（第 15-16、108-117、237-256 行） |
| `tempCompounds` | `List<Compound>` | 复用临时列表，避免 `ClampNegativeCompoundAmounts`/`FixNaNCompounds` 每次分配（第 18-21、404-446 行） |

`CompoundBag` 的关键约定：`GetCapacityForCompound` 若化合物“非有用且非 AlwaysAbsorbable”直接返回容量 0（第 108-117 行）；`AddCompound` 截断到容量并返回实际加入量（第 206-224 行）；`TakeCompound` 是 `min(existing, amount)` 并扣减（第 180-189 行）；`ClampNegativeCompoundAmounts` 把浮点误差造成的负值清零；`FixNaNCompounds` 是 issue #3201 的 mitigation，并留 TODO（第 423-446 行）。

### 6.2 Auto-Evo 数据结构字段表

| 结构（锚点） | 字段 | 类型 | 语义 |
|---|---|---|---|
| `Miche`（`Miche.cs:28-53`） | `Pressure` | `readonly SelectionPressure` | 当前节点对应的选择压力（同一 `AutoEvoGlobalCache` 实例跨 run 共享；压力内部曾假设无运行时状态，见 `DeepCopy` 注释第 313 行） |
| | `Children` | `readonly List<Miche>` | 子节点；空即有叶 |
| | `Parent` | `Miche?` | 父指针，用于 `BackTraversal` 从叶到根 |
| | `Occupant` | `Species?` | 叶占用者（非叶必须为 null） |
| | `locked` / `Readonly` | `bool` | 加入模拟后锁结构；只读副本用于并发 dry-run |
| `SelectionPressure`（`SelectionPressure.cs:10-37`） | `Weight` | `readonly float` | 路径评分权重 |
| | `Mutations` | `readonly List<IMutationStrategy<Species>>` | 本压力驱动定向突变策略 |
| `SpeciesResult`（`RunResults.cs:1689-1747`） | `Species` | `Species` | 结果所属物种 |
| | `NewPopulationInPatches` / `OldPopulationInPatches` | `Dictionary<Patch, long>` | 新/旧种群 |
| | `MutatedProperties` | `Species?` | 就地突变后的本体 |
| | `SpreadToPatches` | `List<SpeciesMigration>` | 迁移列表 |
| | `NewlyCreated` / `SplitOff` / `SplitFrom` / `SplitOffPatches` | 枚举与引用 | 物种形成/分裂关系 |
| | `EnergyResults` | `Dictionary<Patch, SpeciesPatchEnergyResults>?` | 能量归因（编辑器显示“为什么我的物种能/不能活”） |
| `SimulationCache`（`SimulationCache.cs:41-95`） | `cachedPressureScores` | `Dictionary<ulong, float>` | 压力评分缓存（哈希 key） |
| | `cachedSimpleEnergyBalances` | `Dictionary<ulong, EnergyBalanceInfoSimple>` | 能量平衡缓存 |
| | `cachedProcessSpeeds` / `cachedProcessLists` | `Dictionary<ulong, ProcessSpeedInformation>` / `Dictionary<int, List<TweakedProcess>>` | 过程速度/活动过程列表缓存（键为物种缓存键） |
| | `cachedBaseSpeeds` / `cachedBaseHexSizes` / `predationScores` / `cachedPredationToolsRawScores` / `cachedSupplyLimits` | 多个 `Dictionary` | 按物种/条件缓存，避免 auto-evo 重复调用昂贵的代谢/捕食计算 |

`RunResults` 还用 `Dictionary<Patch, Miche> micheByPatch` 与只读副本 `readonlyMicheByPatch` 管理每 Patch 树（`RunResults.cs:43-48`、`523-565`），并用局部锁保证取树本身线程安全。

### 6.3 关键枚举、容器与内存布局要点

- **`Compound : ushort`**（`simulation_parameters/microbe_stage/Compound.cs:16-60`）：`Invalid=0`、`ATP=1`（必须保持 1）、`Ammonia=2` … `Luciferase=15`、`LastInbuiltCompound=15`、`MaxInbuiltCompound=8096`、`FirstCustomCompound=8097`、`MaxCompoundType=65535`。注释明确：新值只能追加、不能删除；16 位是为了“处理大量化合物数据时节省空间”；为 Mod 预留 8097+ 的编号空间。**这是数据驱动 + 紧凑存储的典型结合**。
- **`BiomeConditions`**：用 5 个 `Dictionary<Compound, BiomeCompoundProperties>`（`compounds` 作为长期基准 + `current`/`average`/`maximum`/`minimum`）承载不同时间语义；四个派生字典用 `DictionaryWithFallback` 包装，未显式设置的化合物回退到长期基准，避免复制四份完整字典（`src/microbe_stage/BiomeConditions.cs:16-62`）。`Pressure` 默认 101325 Pa，`StartingSunlightValue`/`StartingTemperatureValue` 供 patch 事件按基准重算（第 64-115 行）。
- **`MainGameState`**：`Invalid`、`MicrobeStage`、`MicrobeEditor`、`MulticellularEditor`、`MacroscopicStage`、`MacroscopicEditor`、`SocietyStage`、`IndustrialStage`、`SpaceStage`、`AscensionCeremony`（`src/saving/MainGameState.cs:10-51`），注释强调“只允许在末尾追加”。
- **`WorldSimulation` 内的队列/池**：`Queue<Entity> QueuedForDelete`、`Queue<CommandBuffer> availableRecorders`、`HashSet<CommandBuffer> nonEmptyRecorders`、`Queue<Action> queuedInvokes`、`UnsavedEntities EntitiesToNotSave`（`WorldSimulation.cs:21-50`）。选择 `Queue`/`HashSet` 而非 `List` 是因为删除与命令回放需要去重与 O(1) 附加；`UnsavedEntities` 必须在 `Entities` 字段之前声明，否则保存顺序错乱（第 21-24 行注释）。
- **线程本地工作内存**：`MicrobeReproductionSystem` 用 `ThreadLocal<List<PlacedOrganelle>> organellesToSplit`、`ThreadLocal<List<Compound>> compoundWorkData`、`ThreadLocal<List<Hex>>` ×2、`ThreadLocal<HashSet<Hex>>`（`MicrobeReproductionSystem.cs:57-61`）；`MulticellularGrowthSystem` 用 `ThreadLocal<List<Compound>>`（`MulticellularGrowthSystem.cs:51`）。因为 `[Query(Parallel = true)]` 会多线程调用 Update，这些临时容器必须每线程一份。
- **数值字段**：所有生态量、过程速率、温度等使用 32 位 `float`；人口用 `long`；时间用 `double`（`TotalPassedTime`、`elapsed`/`totalPassed`）；`MichePopulation` 的注释也提到“能量求和可能很高，也许该用 double”（`MichePopulation.cs:273-275`）。

### 6.4 关键常量参数表（均可在源码复核）

| 常量（`simulation_parameters/Constants.cs` 行号） | 值 | 作用 |
|---|---|---|
| `SIMULATION_MAX_DELTA_TIME`（20） | 0.2 s | 单次逻辑更新的最大累积时间（防止卡顿导致模拟不稳定） |
| `DEFAULT_DAY_LENGTH`（34） | 180 s | 默认一个游戏日的实时秒数 |
| `INITIAL_COMPOUND_TIME`（50） | 40 s | 初始化合物按“可维持 40 秒”配置 |
| `PLAYER_SPECIES_SPAWN_MULTIPLIER` / `_BINDING_AGENTS`（104、122） | 0.5 / 0.7 | 玩家物种的生成密度折扣 |
| `MICROBE_SPAWN_DENSITY_SCALE_FACTOR`（164） | 0.022 | 种群→生成密度的对数缩放系数 |
| `MICROBE_SPAWN_DENSITY_POPULATION_MULTIPLIER`（170） | 1/25 | 对数公式中的种群归一化 |
| `CLOUDS_IN_ONE`（180） | 4 | 单张云平面同时模拟的化合物数（`Vector4` 四通道） |
| `CLOUD_PLANE_SQUARES_PER_SIDE`（182） | 3 | 云平面按 3×3 分块并行 |
| `CLOUD_PLANE_EDGE_WIDTH`（183） | 2 | 块边缘宽度（扩散 halo） |
| `CLOUD_SIZE` / `CLOUD_EXTENT`（186-187） | 300 / 600 | 云平面覆盖半边世界尺寸（默认分辨率 2 时网格 300×300） |
| `CLOUD_DIFFUSION_RATE`（189） | 0.007 | 五点半扩散系数（每秒） |
| `CLOUD_MAX_INTENSITY_SHOWN`（192） | 1000 | 云密度→8 位纹理映射上限 |
| `CLOUD_SPAWN_DENSITY_SCALE_FACTOR`（140） | 10000 | 云/块的生成密度乘数 |
| `CLOUD_SPAWN_AMOUNT_SCALE_FACTOR`（145） | 0.75 | 云生成量乘数 |
| `CURRENT_COMPOUND_CLOUD_ADVECT_THRESHOLD`（450） | 0.15 | 低于此速度不做云平流 |
| `CLOUD_ABSORPTION_HALF_LIFE`（741） | 0.02291666666 s | 吸收半衰期（约 1/43.6 s） |
| `MICROBE_AI_THINK_INTERVAL`（471） | 0.3 s | AI 思考间隔（±0.05s 抖动） |
| `MAX_SPECIES_AGGRESSION/FEAR/ACTIVITY/FOCUS/OPPORTUNISM`（1498-1502） | 400 各 | 物种行为向量上限（也是行为突变步长上限的来源） |
| `MAX_SPECIES_PERSONALITY_MUTATION`（1566） | 40 | 行为性格单次突变上限 |
| `ATP_COST_FOR_OSMOREGULATION`（1295） | 1.0 | 每 hex 每单位时间渗透压 ATP 成本基数 |
| `BASE_MUTATION_POINTS`（1331） | 100 | 玩家/AI 每代基础 MP |
| `MAX_VARIANTS_PER_MUTATION` / `MAX_VARIANTS_IN_MUTATIONS`（1487-1488） | 50 / 25 | 单策略变体上限与整轮候选上限 |
| `AUTO_EVO_MINIMUM_VIABLE_POPULATION`（1576） | 5 | 低于此人口即灭绝 |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION`（1580） | 50 | 允许迁移的最小源人口 |
| `AUTO_EVO_MAX_MUTATION_RECURSIONS`（1661） | 3 | 可重复突变策略的最大递归次数 |
| `AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE`（1659） | 1 | 阈值压力满分后停止继续突变 |
| `AUTO_EVO_COMPOUND_ENERGY_AMOUNT`（1603） | 2400 | 云能量 = density × amount × 该系数 |
| `AUTO_EVO_CHUNK_ENERGY_AMOUNT` / `_CHUNK_AMOUNT_NERF`（1604-1605） | 9×10⁷ / 0.01 | 块能量 = amount^0.01 × density × 该系数 |
| `AUTO_EVO_PREDICTION_UPDATE_INTERVAL`（1679） | 0.95 s | 编辑器预测防抖间隔 |
| `AUTO_EVO_SINGLE_STEP_WARNING_TIME`（1690） | 0.4 s | Auto-Evo 单步超时警告阈值 |
| `EDITOR_TIME_JUMP_MILLION_YEARS`（1692） | 50 | 每次进入编辑器/一代推进的百万年数 |
| `PATCH_HISTORY_RANGE`（1981） | 10 | 每个 Patch 保留的历史快照数 |
| `CREATURE_DEATH_POPULATION_LOSS` / `CREATURE_REPRODUCE_POPULATION_GAIN`（1302-1303） | -30 / +50 | 局内个体死亡/繁殖对 Patch 种群的即时变化 |
| `NORMAL_MAX_SPAWNED_ENTITIES` / `TINY_MAX_SPAWNED_ENTITIES`（1806-1809） | 300 / 80 | 场景实体预算（权重）默认值与最低档 |
| `MAX_SPAWNS_PER_FRAME` / `DESPAWN_INTERVAL`（1818、1839） | 1 / 0.08 s | 每帧最多生成 1 个实体，反生成检查间隔 |
| `MICROBE_SPAWN_RADIUS` / `CLOUD_SPAWN_RADIUS`（402、407） | 350 | 生成半径（反生成半径更大并平方存储） |
| `MICROBE_BASE_ENTITY_WEIGHT` / `ORGANELLE_ENTITY_WEIGHT` / `FLOATING_CHUNK_ENTITY_WEIGHT`（1830-1834） | 2 / 0.1 / 1 | 实体预算权重 |
| `MICROBE_COLONY_MEMBER_ENTITY_WEIGHT_MULTIPLIER`（430） | 0.95 | 群落成员权重折扣 |
| `ENGULF_SIZE_RATIO_REQ`（1091） | 1.5 | 吞噬者尺寸需 ≥ 目标尺寸 × 1.5 |
| `COMPOUND_DIFFUSE_BASE_MOVE_AMOUNT_SIMPLE` / `_BASE_MOVE_AMOUNT`（1698-1700 附近） | 0.8 / 1 | 跨 Patch 扩散系数（简单/距离平方根模型） |
| 世界效果执行间隔 | 无此常量 | — | `TimedWorldOperations` 没有固定执行间隔：只在 `GameWorld.OnTimePassed`（编辑器时间跳跃）时运行（见 §3.2） |

[归纳] 从常量分布可以看出：**微秒到秒级的行为**（AI 思考 0.3s、云更新 0.04s、吸收半衰期 0.023s）与**百万年级的进化时间**（5000 万年/代）被明确分成两套时钟；跨尺度的耦合只通过“每代 Auto-Evo + 世界效果”这一条窄通道发生。

## 7. 架构范式与解耦机制

### 7.1 多范式共存与各自边界

| 范围 | 范式 | 证据 |
|---|---|---|
| 局内实体模拟（微生物/多细胞） | **ECS + 源码生成的系统时间表** | `doc/architecture.md:32-176`；`MicrobeWorldSimulation.generated.cs`；`ThriveWorld.cs` |
| 物种/生态/历史/世界规则 | **OOP 领域对象 + 注册表**（`Species` 继承树、`Patch`、`GameWorld`、`SelectionPressure` 继承树） | `Species.cs:18`、`Patch.cs:11`、`Miche.cs:28`、`SelectionPressure.cs:10` |
| 游戏流程/场景/UI | **Godot 节点 + 继承模板方法**（`StageBase`、`CreatureStageBase<TSim>`、`EditorBase`；`[GodotAbstract]` 强制子类实现） | `StageBase.cs:9-10`、`CreatureStageBase.cs:15`、`EditorBase.cs`、`engine/attributes/GodotAbstractAttribute.cs` |
| 编辑器操作 | **Command 模式**（可逆动作、可合并、从历史重算 MP 成本） | `src/microbe_stage/editor/EditorAction.cs:7`、`EditorActionHistory.cs:21`、`EditorBase.cs:1192-1206` |
| 跨模块通知 | **C# 委托回调组件 / 静态事件 / Mod 事件接口** | `MicrobeEventCallbacks`（如 `OnReproductionStatus`、`OnOrganelleDuplicated`）、`ModInterface.TriggerOnMicrobeSpawned`、`StageBase` 对 Tutorial/Achievements 的事件调用 |
| 数据/平衡 | **JSON 注册表 + C# 常量** | `SimulationParameters.cs:109-180`、`Constants.cs` |
| 原生性能关键 | **C++ + P/Invoke**（Jolt 物理、xatlas 等） | `doc/architecture.md:247-266`、`src/native` |

### 7.2 模拟—表现分离的三种形态

1. **完整模拟**：`MicrobeWorldSimulation` 在 `Init(visualDisplayRoot, cloudSystem, spawnEnvironment)` 接收一个 Godot 节点作为视觉根，但系统内部只有 `SpatialAttachSystem`、`MicrobeVisualsSystem`、`SoundEffectSystem` 等表现型系统会碰 Node；其余逻辑系统只读组件（`MicrobeWorldSimulation.cs:207-261`）。
2. **视觉-only 模拟**：`MicrobeVisualOnlySimulation : WorldSimulation`（`MicrobeVisualOnlySimulation.cs:12-14`）只挂视觉/物理展示相关系统，提供 `CreateVisualisationMicrobe`、`CreateVisualisationColony`、`ApplyNewVisualisationMicrobeSpecies`、`CalculateMicrobePhotographDistance` 等方法（第 114-380 行），供编辑器预览、PhotoStudio 等使用；它“不打算被保存”（`WriteToArchive` 抛 `NotSupportedException`，第 472-475 行）。维护代价是两边系统清单需手工同步（第 436-446 行有 TODO 提示 `HasSystemsWithPendingOperations` 需与完整模拟对齐）。
3. **空壳模拟**：`DummyWorldSimulation`（`general/base_stage/DummyWorldSimulation.cs`，108 行）用于宏观阶段原型；`CreatureStageBase<TSimulation>` 只约束 `TSimulation : class, IWorldSimulation, new()`（`CreatureStageBase.cs:15`），所以阶段可以注入不同模拟实现。

这种分离让编辑器/照片/图鉴能复用同一套物种定义与视觉生成代码，而不必启动整个 AI/物理/云系统；代价是存在“系统清单双份维护”的隐性耦合，作者用 TODO 和注释（`MicrobeWorldSimulation.cs:122-124`）标出。

### 7.3 解耦手段：属性声明、脏标志、Helper 扩展类、命令缓冲

- **系统间依赖显式化**：`RunsAfter/RunsBefore/ReadsComponent/WritesToComponent/RuntimeCost` 让“时间表”由生成器求解，而不是散落在代码顺序里（`src/tools/SystemToSchedule.cs:75-140`）。组件写入/读取属性既用于并行冲突检查，也用于运行时 `DebugGuardComponentWrites` 校验（`GenerateThreadedSystems.cs:40-120`）。
- **组件 Helper 扩展**：组件 struct 内无业务方法，所有多步操作放在同文件 `static class XxxHelpers`（如 `CellPropertiesHelpers.Divide`、`ReapplyCellTypeProperties`，`CellProperties.cs:214-343`、`536-591`），既保持组件可拷贝/可序列化，又统一了“改组件必须走这里”的入口。`doc/architecture.md:45-60` 明确这是为了避免各处不一致地改字段。
- **脏标志与缓存标志**：组件内嵌 `AllOrganellesDivided`、`OrganelleVisualsCreated`、`OrganelleComponentsCached`（`OrganelleContainer.cs:139-167`）与 `ShapeCreated`、`HeatInitialized`（`CellProperties.cs:53-61`），让系统跳过无变化工作；`ProcessSystem` 用 `bag.ClearUseful()` + 过程输入输出重新标记“有用物”，用一个 `HashSet` 统一控制吸收/存放白名单（`ProcessSystem.cs:1340-1352`；`CompoundBag.cs:237-256`）。
- **数据驱动加载与校验**：`SimulationParameters._Ready` 在 `ModLoader` 之前加载（注释说明加载顺序原因，`SimulationParameters.cs:101-109`），把 `compounds.json`、`enzymes.json`、`biomes.json`、`organelles.json`、`membranes.json`、`backgrounds.json`、`bio_processes.json`、`meteors.json`、`species_names.json`、`auto-evo_parameters.json`、`day_night_cycle.json` 等分别反序列化为 `Dictionary<string, T>`；每个 `RegistryType` 实现 `Check(name)` 做完整性校验，例如 `OrganelleDefinition.Check` 检查名称、描述、密度 ≥ 100、`InitialComposition` 必须是云类化合物、Hexes 非空且第一个 Hex 必须是 `(0,0)`、无重复 Hex、默认升级唯一等（`OrganelleDefinition.cs:563-700`）。加载后 `Resolve(SimulationParameters)` 解析过程引用并缓存旋转 hex、图标、场景（`OrganelleDefinition.cs:714-820`）。`BioProcess` 的 `Inputs`/`Outputs` 是 `Dictionary<CompoundDefinition, float>`（`BioProcess.cs:21-24`），即 JSON 里用化合物名索引。
- **静态注册表 + 数据文件**：`simulation_parameters/microbe_stage/bio_processes.json` 定义每个代谢过程（例：`respiration: {oxygen:1, glucose:0.10 -> atp:70, carbondioxide:1}`，`glycolysis` 等）；`compounds.json` 定义化合物的云/气体/环境/可扩散/可吸收/衰减率等属性（`mucilage` 例子 `DecayRate: 0.99`、`IsAbsorbable: false`）；`organelles.json` 定义每个器官的 Hex 形状、过程、组件、升级、解锁条件、MP 成本、密度、初始组成（例 `rusticyanin` 走 `iron_chemolithoautotrophy`，`pilus` 走 `AvailableUpgrades.injectisome`）。
- **架构分层的例外**：`Auto-Evo` 虽在概念上依赖 `GameWorld`，但其步骤与 `Miche` 是普通类，不依赖 Godot 节点（只用到 `GD.Print`/`LocalizedString`/`SimulationParameters` 注册表），因此可在无场景的后台线程和纯 XUnit 测试中运行（`test/code_tests/` 虽主要测工具类，但 Auto-Evo 主体测试放进 gdUnit4，原因是它们需要 `SimulationParameters` 与 native/Godot 运行时，见 `doc/testing.md:14-21`）。`[归纳]` 若自研项目用一种语言/引擎，可把 Auto-Evo 做成完全引擎无关的纯 C#/Rust 库，借 `GameWorld` 快照做输入。

## 8. 性能优化、并发与 GPU

### 8.1 多线程的分层策略

- **系统级并行（时间槽）**：`GenerateThreadedSystems` 把系统分成多个槽，槽间 `SimpleBarrier(2)`，系统内可再 `[Query(Parallel = true)]` 做实体级并行（`MicrobeWorldSimulation.generated.cs:11-199`；`doc/architecture.md:108-144`）。`TargetThreadCount = 2`、仅在 `availableThreads > 3` 时启用（§2.2）。
- **Arch 实体级并行**：Arch 的 `World.SharedJobScheduler` 由 `TaskExecutor` 统一创建为 `new JobScheduler(Math.Clamp(ParallelTasks - 2, 2, 4), null)`（`TaskExecutor.cs:59-68`），线程数 2–4；`ProcessSystem`、`MicrobeAISystem`、`CompoundAbsorptionSystem`、`FluidCurrentsSystem` 虽标 `[Query(Parallel = true)]`，同时被标 `[RunsOnMainThread]`，注释说明“这是 Arch ECS 并行处理的限制”（`ProcessSystem.cs:28-32`、`MicrobeAISystem.cs:24-27`、`CompoundAbsorptionSystem.cs:14-17`、`FluidCurrentsSystem.cs:19`）。[归纳] 这说明实体级并行被 Arch 的“并行查询需在主线程调度”约束；真正的并行主要来自顶层的多时间槽 + 后台 Auto-Evo + 物理 + 云任务。
- **托管与原生线程配额**：`TaskExecutor.ParallelTasks` 由设置 `ThreadCount`/`RunAutoEvoDuringGamePlay`/`AssumeCPUHasHyperthreading` 计算（`TaskExecutor.cs:74-76`、`292-306`），并 `NativeInterop.NotifyWantedThreadCountChanged` 同步原生任务系统（第 100-110 行、`SetNativeThreadCount`）；`MicrobeWorldSimulation.OnProcessFixedLogic` 在局内 Auto-Evo 开启时为它预留 1 条托管线程（`MicrobeWorldSimulation.cs:422-425`）。
- **后台线程**：物理 `ProcessPhysicsOnBackgroundThread`（`WorldSimulationWithPhysics.cs:151-157`）；云 `QueueDiffuseCloud`/`QueueAdvectCloud` 用 `Task` 塞进列表后 `Task.WaitAll`（`CompoundCloudSystem.cs:462-496`、`CompoundCloudPlane.cs:409-443`）；Auto-Evo 通过 `TaskExecutor.AddTask` 跑在独立 Task 上（`AutoEvoRun.cs:220-230`、`587-618`）；`FullSpeed` 时并发排队最多 1000 个步骤任务（第 668-702 行）。

### 8.2 算法与内存层面的优化（均有源码证据）

1. **SIMD 扩散**：`PartialDiffuse` 内层用 `Avx2.IsSupported` 分支，`Vector256` 一次算 128 位×2，即 2 个格点 × 4 化合物（`CompoundCloudPlane.cs:948-970`）；边缘用标量 `PartialDiffuseScalar`。`PartialAdvect` 用 `Vector128` 打包 4 个 float→4 字节纹理（`Sse2.PackSignedSaturate`/`PackUnsignedSaturate`，第 1206-1240 行），同时对“总密度 < 1 的像素”跳过平流（第 1250-1251 行）。
2. **FrozenDictionary 缓存**：云平面把 3×3 块的 81 个世界偏移向量预计算进 `FrozenDictionary<int, Vector2>`（`CompoundCloudPlane.cs:53-66`），注释引用论坛基准说“改 256 项平坦数组在多数测试中反而更慢”；`test/code_benchmarks/FrozenDictionaryBenchmark.cs` 存在对应基准。`SimulationCache` 用哈希后的 `ulong` key 与 `CollectionsMarshal` 降低字典开销（`SimulationCache.cs:147-177`）。
3. **原子吸收**：吸收用 `Interlocked.CompareExchange` 更新 `Vector4` 的分量（`CompoundCloudPlane.cs:469-540`、`642-680`），允许多个目标线程同时从同一云格取化合物而不丢更新；吸收半衰期公式避免逐帧乘系数误差（第 782 行）。
4. **零分配约定**：`doc/style_guide.md:445-475` 要求每帧/高频代码避免分配，特别提醒接口类型的 `foreach` 与 LINQ 隐式分配；代码里大量 `List`/`Dictionary` 工作内存字段（`MichePopulation.WorkingMemory`，`MichePopulation.cs:452-460`；`Miche.InsertWorkingMemory`，`Miche.cs:388-406`；`ModifyExistingSpecies` 的多个工作集合，`ModifyExistingSpecies.cs:39-76`；`CompoundBag.tempCompounds`，`CompoundBag.cs:18-21`；`MicrobeReproductionSystem` 的 `ThreadLocal` 列表，`MicrobeReproductionSystem.cs:57-61`）；`MicrobeReproductionSystem` 注释明确“手写循环替代枚举器，因为 profiling 显示 reproduction system 的枚举器分配很多”（第 396-399 行）。
5. **缓存与增量**：`AutoEvoGlobalCache` 跨 run 共享所有 `SelectionPressure` 实例（`AutoEvoGlobalCache.cs:6-109`），避免每代重建权重与突变策略表；`SimulationCache` 按 run 缓存压力分数/能量平衡/过程速度等；`PatchManager` 只为变化的项改密度，未标记的 spawner 被移除（`PatchManager.cs:256-...`）；`Spawned`/`SpawnSystem` 用“实体权重”代替简单实体计数（§4.3）。
6. **物理自适应降级**：`WorldSimulationWithPhysics` 的状态机（§2.1）与 `usePhysicsOnMainThread` 开关（`WorldSimulationWithPhysics.cs:18-22`）。
7. **实体预算与逻辑 LOD**：距离玩家超过反生成半径即反生成；`SpawnSystem.Update` 每帧最多 1 个生成，`IsUnderEntityLimitForReproducing` 防止超预算；AI 按 0.3s 思考间隔降频；`MicrobeAISystem` 每帧在 `BeforeUpdate` 构建按物种/块的缓存避免重复扫描（§4.2）。
8. **`Map` 与 `HashSet` 的选择**：SPAWN 密度/集合使用 `HashSet`/`Dictionary<Species, long>`；`MichePopulation` 用 `Dictionary` 做叶评分；`WorkerMemory` 复用。

### 8.3 GPU 与原生物理的边界

- 模拟主循环中**没有 GPU 计算**：云/流体的计算全在 CPU，GPU 只负责把 CPU 结果通过 `Image`/`ImageTexture` 更新（`CompoundCloudPlane.UpdateTexture`，`CompoundCloudPlane.cs:445-453`）和着色器渲染；`CameraFollow`/`SpatialPositionSystem` 等只是把模拟坐标同步给 Godot 节点。
- 着色器与 CPU 共享公式：流体噪声采样公式必须在 `CurrentsParticles.gdshader` 与 `FluidCurrentsSystem.VelocityAt` 中一致（`FluidCurrentsSystem.cs:26-28`、`75`）；云贴图亮度/UV 通过 `MaterialOverride` 参数更新（`CompoundCloudPlane.cs:153-157`）。
- 原生物理：Jolt 在 `src/native/physics/PhysicalWorld.cpp`（1643 行），C# 通过 `PhysicalWorld`/`NativePhysicsBody`/`PhysicsShape` 封装（`WorldSimulationWithPhysics.cs:11-120`）。`doc/architecture.md:267-307` 警告：Release 下 Jolt 基本不做错误检查，非法 shape/参数不会立即报错，而是对象行为异常、穿模或后续崩溃；因此物理开发必须用 debug 原生库，凸包形状（膜、Godot 资源转换）必须保证点构成真实 3D 体积、尺寸远大于 Jolt 默认 1mm 的 hull tolerance。
- 性能剖析：`doc/profiling.md` 只给出 Mono profiler 与重编 Godot + gprof 的办法；没有内建火焰图。`src/benchmark/microbe/MicrobeBenchmark.cs:19-44` 是官方性能基准：阶段一 150 细胞/10 物种，按 FPS 动态加压，压力测试直到 2500 实体或阈值 0.5，另有 30s AI 战斗与“微生物死亡吞吐”阶段，目标 60 FPS；`CloudBenchmark` 独立测云。`test/code_benchmarks/` 是脱离 Godot 的微基准（`ComparerBenchmark.cs`、`FrozenDictionaryBenchmark.cs`、`Program.cs`），不随测试自动运行（`doc/testing.md:23-25`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档容器与版本策略

- **文件格式**：Thrive 存档就是扩展名不同的 `.tar.gz`，内含三个条目：`save_info` 的 JSON、完整二进制归档、`screenshot.png`（`doc/saving_system.md:202-209`；`Save.cs:24` 定义 `SAVE_SCREENSHOT = "screenshot.png"`；`TarHelper.cs:9-27` 用 `System.Formats.Tar.PaxTarEntry` 写入）。截图与 info 单独存放是为了读档菜单可以只读元数据与缩略图（`Save.LoadJustInfoFromSave`、`LoadInfoAndRawScreenshotFromSave`，`Save.cs:149-212`）。
- **二进制归档**：`RevolutionaryGamesCommon/SharedBase/Archive` 提供 `ISArchiveWriter`/`ISArchiveReader`/`DefaultArchiveManager`/`SArchiveMemoryWriter/Reader`；每个可序列化类实现 `IArchivable`（或 `IArchiveUpdatable`），显式 `WriteToArchive/ReadFromArchive`；每个类有独立 `SERIALIZATION_VERSION`，读取时 `if (version is > SERIALIZATION_VERSION or <= 0) throw new InvalidArchiveVersionException(...)`，再按 `if (version > 1) ...` 兼容旧字段（`doc/saving_system.md:16-160`；大量类重复此模式，如 `CompoundCloudPressure.ReadFromArchive`，`CompoundCloudPressure.cs:64-93`）。需要被多处引用的对象设置 `CanBeReferencedInArchive => true`，读取时先 `reader.ReportObjectConstructorDone(instance, referenceId)` 再读字段以支持环引用（`doc/saving_system.md:70-95`；`Miche.ReadFromArchive`，`Miche.cs:72-87`）。
- **注册表驱动**：`ThriveArchiveManager` 在构造函数里注册所有类型（第三方、引擎类型、枚举、基础对象、注册表类型、其他对象、组件、世界效果、教程、Auto-Evo、编辑器、化石），例如实体世界/实体引用由 `EntityWorldSerializers` 处理，组件由 `RegisterComponentParts()` 注册（`src/saving/serializers/ThriveArchiveManager.cs:20-40`、`83-99`）。未注册类型读写时会因 `unknown type` 报错（文档提醒）。
- **内存写入与文件写入**：`Save.WriteToArchive` 写名字、`Info`、`GameState`、`SavedProperties`、各阶段/编辑器对象、`MicrobeStage`、`MicrobeEditor`、`MulticellularEditor`、`JukeboxPlaybackState` 等（`Save.cs:254-270`）；写文件时用 `SArchiveMemoryWriter(saveArchiveData, archiveManager, false)` 生成二进制 blob（第 292 行附近），再由 `TarHelper` 打包。
- **旧存档升级**：`SaveUpgrader` + `ISaveUpgradeStep`（142 行 + 113 行）在读取前按版本执行升级步骤；此外对象自身也做版本兼容，例如 `MicrobeWorldSimulation.ReadFromArchive`：`version < 2` 给所有 `CellProperties` 实体补 `SpecializationFactor{TotalSpecializationBonus=1}`，`version < 3` 通过 `ApplySizePenaltyToOldMulticellularCells` 给旧多细胞细胞补尺寸惩罚并重算容量/过程速度（`MicrobeWorldSimulation.cs:135-185`、`333-364`）；`MulticellularSpecies.ReadFromArchive` 在旧版本把 `Sporulation` 迁移回 `Budding` 等（`MulticellularSpecies.cs:193-253` 区段）；`Patch.ReadFromArchive` 为旧版本补 `StartingSunlightValue/StartingTemperatureValue`（`Patch.cs:196-250` 区段）。
- **ECS 世界持久化**：`EntityWorldSerializers.WriteEntityWorldToArchive` 写 `world.Id`、`world.Size`，然后遍历 `foreach (var archetype in world) foreach (var chunk in archetype)` 的每个实体，跳过 `manager.SkipSavingEntity(entity)`（即 `UnsavedEntities`/死亡队列），逐实体写组件类型与数据（`EntityWorldSerializers.cs:86-...`）。实体引用写成 `(Id, WorldId, Version)` 三元组；读取时用 `Entity.MakeHackedEntity(id, worldId, version)` 造旧引用，再经 `OldToNewEntityMapping` 映射为新世界创建的实体（第 27-84 行）。世界读写上下文由 `WorldSimulation.ActivateWorldOnReadContext`/`DeactivateWorldOnReadContext` 挂到 `ISaveContext.ProcessedEntityWorld`（`WorldSimulation.cs:601-622`）。基础属性（不保存实体、最小逻辑步长、`RunAI`、玩家位置、`WorldTimeScale`）由 `WriteBasePropertiesToArchive`/`ReadBasePropertiesFromArchive` 写入/读回（`WorldSimulation.cs:640-666`）。
- **不保存的运行时状态**：脏标志/视觉节点/物理 shape 不保存，由系统在加载后重建（`doc/architecture.md:146-160`）；`CompoundBag.usefulCompounds` 明确不保存（`CompoundBag.cs:15-16`）；`CellProperties.CreatedMembrane/ShapeCreated` 不写（`CellProperties.cs:84-93`）；`OrganelleContainer` 的组件缓存列表不保存，加载时由器官组件重新添加（`OrganelleContainer.cs:19-58`）。

### 9.2 数据驱动与 Mod

- **数据驱动**：除了 `SimulationParameters` 注册表与 `Constants.cs`，`simulation_parameters/early_stage/*.json`（觉醒阶段的配方、装备、结构、科技、世界资源）、`industrial_stage/units.json`、`space_stage/space_structures.json`、`common/difficulty_presets.json`、`day_night_cycle.json`、`achievements.json` 等也由 `SimulationParameters` 统一加载（`SimulationParameters.cs:130-180` 区段；字段列表见第 33-66 行）。`organelles.json`/`biomes.json` 是最大最复杂的两个表（`biomes.json` 约 193KB，`organelles.json` 约 41KB），每次调整平衡都可能改 JSON。
- **Mod 系统**（`src/modding/`）：`IMod` 接口（`Initialize(IModInterface, ModInfo)`、`Unload()`、`CanAttachNodes(Node)`；并提示 `Harmony` 加载异常 `HarmonyLoadException`，`IMod.cs:9-47`），说明 Mod 可以是带 C# 程序集的 DLL 或仅 PCK 的资源包（`FullModDetails.MayContainCode`，`FullModDetails.cs:34-46`）；`IModInterface` 暴露场景切换、伤害、玩家/微生物/块/毒素生成、微生物死亡等事件委托（`IModInterface.cs:21-49`），`ModInterface` 是静态入口，游戏各处调用 `ModLoader.ModInterface.TriggerOnMicrobeSpawned/TriggerOnMicrobeDied/TriggerOnChunkSpawned`（如 `MicrobeDeathSystem.cs:310-314`、`Spawners.cs:1825`、`MicrobeDeathSystem.cs:409` 等地）。Steam 侧有 `ModUploader`/`WorkshopData` 支持创意工坊。**没有脚本语言层**，也无沙箱，Mod 与游戏同进程运行。
- **Mod 数据缺口**：`ThriveWorld.cs:39` 对 ECS 组件扫描留了 `// TODO: extend this to mod components`，即当前 Mod 还不能简单注册新的 ECS 组件类型；这是扩展新玩法时的硬限制（新组件必须属于主程序集并在 75 个核心组件之后被识别）。
- **确定性/随机流**：`WorldSeed.Derive(seed, WorldSeed.Domain.X)` 为不同子系统派生独立随机流（`GameWorld.cs:70` 的世界事件随机；`AutoEvoRun.cs:476-486` 的每 Patch/物种 Auto-Evo 种子），注释 `GameWorld.cs:82` 说明“每个效果在注册顺序上从根分配种子，自己持有运行时随机流”。`StageBase` 使用 `XoShiRo256starstar`（`StageBase.cs:29`），`AutoEvoRun` 使用 `XoShiRo256starstar`，`MigrateSpecies` 用 `XoShiRo128starstar`，`MicrobeReproductionSystem` 等用系统内随机。**但 Auto-Evo 明确不保证整体确定性**：`AutoEvoRun.cs:57-60` 写明“显式种子只决定突变与迁移的随机流，不让整个 Auto-Evo 结果确定”；`CalculatePopulation.cs:67-69` 还留着“TODO: allow passing in a random seed”，并直接 `new XoShiRo256starstar()`；并发步骤完成顺序也会影响执行顺序时间。**存读档/回放若要严格确定性，需要重新设计**。
## 10. 表现层、输入与交互

### 10.1 数据流向：ECS → Godot 节点（单向、按需创建、批量同步）

Thrive 的表现层不是“每个实体一个 Godot 节点”的 1:1 映射，而是**逻辑实体与视觉实体分离**：

- 逻辑世界的组件只有数据；表现系统按组件数据创建 `SpatialInstance` 节点，`SpatialAttachSystem`（`src/engine/common_systems/SpatialAttachSystem.cs:25`，`[RunsOnMainThread]`、`[RuntimeCost(5)]`）负责把 `SpatialInstance.GraphicalInstance` 挂到场景树：`BeforeUpdate` 清 `Marked`，`Update` 中遇到新节点 `AddChild`、已存在则标记，`AfterUpdate` 把未标记节点 `QueueFree`（`SpatialAttachSystem.cs:43-100`）。
- **物理体按需惰性创建**：`PhysicsBodyCreationSystem`（`src/engine/common_systems/PhysicsBodyCreationSystem.cs:21`，`[RunsOnMainThread]`、`[RuntimeCost(2)]`，注释说明“不并行，因为没用 Jolt 的并行 body add”）查询同时带 `Physics` 与 `PhysicsShapeHolder` 的实体：当 `shapeHolder.Shape != null` 且尚无 `physics.Body` 时调用 `WorldSimulationWithPhysics.CreateMovingBody/CreateStaticBody`；若 `UpdateBodyShapeIfCreated` 为真则 `ChangeBodyShape`。`BeforeUpdate` 清 `Marked`、`AfterUpdate` 删除未标记的 body（`PhysicsBodyCreationSystem.cs:64-150`）；实体销毁时由 `OnEntityDestroyed` 立即销毁。逻辑系统因此只能在 `PhysicsBodyCreationSystem` 已运行后的步骤里假设 `physics.Body` 存在。
- **视觉生成使用独立模拟**：编辑器预览/图鉴/照片模式通过 `MicrobeVisualOnlySimulation` 构建一次性可视化实体（`CreateVisualisationMicrobe` 等，`MicrobeVisualOnlySimulation.cs:114-260`），完全不运行 AI、代谢、云系统。[归纳] 这是“模拟-表现分离”在工程上最实在的收益：同一个物种定义既能生成可游玩的细胞，也能生成编辑器里的静态模型，无需复制细胞拼装代码。
- **表现层读取而非回写**：颜色、`CellProperties.MembraneType`、`OrganelleContainer.Organelles` 的 hex 布局等是逻辑数据；`MicrobeVisualsSystem`/`SpatialPositionSystem` 把它们复制到节点上（写 `Godot` 组件与节点），逻辑系统从不读节点状态。`CellProperties.CreatedMembrane` 与 `ShapeCreated` 这类运行时对象被明确标注为非序列化字段（`CellProperties.cs:84-93`），说明作者把“形状重算”视为表现层缓存而非模拟状态。

### 10.2 表现层的性能合同（来自 Style Guide 与代码注释）

- 节点与物理体用“每 tick 标记-清扫”而非各系统手动销毁：`SpatialAttachSystem` 在 `AfterUpdate` 回收未标记的 `Node3D`，`PhysicsBodyCreationSystem` 在 `AfterUpdate` 回收未标记的 `NativePhysicsBody`。两者都是 `[RunsOnMainThread]`，物理体创建不并行（`PhysicsBodyCreationSystem.cs:35-36` 注释）——因此“大量实体同时生成”的创建成本直接落在主线程上，只能靠上游生成限额（`SpawnSystem` 每帧 1 个）间接约束。
- 每个帧级（`[RunsOnFrame]`）系统必须便宜：`ProcessFrameLogic` 只跑颜色/着色器/染色系统（`MicrobeWorldSimulation.cs:468-478`；`doc/architecture.md:108-120`）。注释明确“高成本系统不要用 `RunsOnFrame`，否则卡的帧会拉长逻辑/物理步”。
- 避免在 UI 每帧轮询：`EditorBase`、`StageBase` 用事件/脏标志更新界面（如 `StageBase` 的 `HUD` 响应）；`MicrobeStage` 中 `HUD.UpdatePopulationBar` 等只在人口变化事件/定时器触发。
- 音效由专门的表现系统负责（如 `MicrobeMovementSoundSystem`、`MicrobeCollisionSoundSystem`，位于 `src/microbe_stage/systems/`），它们只在表现层注册，不进入逻辑时间槽的核心依赖。

### 10.3 世界级表现同步

- **云的纹理**：CPU 算完 `Density` 网格后写入 `Image`→`ImageTexture`，每个云平面一个纹理；`CompoundCloudPlane` 的 `MaterialOverride` 参数控制化合物颜色、`MaxIntensity` 与可见性（`CompoundCloudPlane.cs:146-185`）。云平面不挂在物理体上，只是跟随相机的 3×3 分块世界对象。
- **流体粒子**：视觉上的洋流粒子由 `FluidCurrentDisplay : GpuParticles3D`（`src/microbe_stage/FluidCurrentDisplay.cs:7`）用 GPU 粒子 + 着色器参数驱动（`ApplyBiome` 把 `WaterCurrents.Speed/Chaoticness/InverseScale/Colour/ParticleCount` 写入 `ShaderMaterial`，第 106-132 行；`_Process` 只跟随相机位置并设 `SpeedScale = WorldTimeScale`，第 77-102 行），不读模拟状态；CPU 侧的 `FluidCurrentsSystem.VelocityAt` 负责给细胞/云提供物理速度场，其公式与 shader 注释要求一致（`FluidCurrentsSystem.cs:70-87`，第 75 行注释）。
- **相机与坐标**：`CameraFollowSystem`（`src/engine/common_systems/CameraFollowSystem.cs:19-24`，`[ReadsComponent(typeof(WorldPosition))]`、`[RunsAfter(typeof(PhysicsUpdateAndPositionSystem))]`、`[RunsAfter(typeof(AttachedEntityPositionSystem))]`、`[RunsOnMainThread]`）在固定逻辑里读取 `CameraFollowTarget` 与 `WorldPosition` 更新相机目标；`WorldPosition` 是唯一权威坐标，Godot 节点变换只是投影。
- **Patch 地图**：`PatchMap` 是纯数据图（节点+边），编辑器或 HUD 由 `PatchMap` + `PatchMapDrawer` 绘制，不依赖 ECS。

### 10.4 输入与交互

- 输入是**属性驱动的分发器**，不是节点脚本里散落的 `_Input`：`doc/input_system.md:1-120` 说明 `InputManager`（`public partial class InputManager : Node`，`src/engine/input/InputManager.cs:17`）用反射扫描方法上的 `[RunOnKey]`/`[RunOnKeyDown]`/`[RunOnKeyUp]`/`[RunOnKeyChange]`/`[RunOnKeyToggle]`/`[RunOnAxis]`/`[RunOnAxisGroup]` 等属性，把 Godot `InputMap` 动作（`InputManager.cs:240-250` 对 `InputMap.HasAction` 的校验）分发给对应方法；`InputManager.RegisterReceiver`（`InputManager.cs:106`）管理接收者，非静态接收者继承 `NodeWithInput`/`ControlWithInput`（`src/engine/input/NodeWithInput.cs:6`、`ControlWithInput.cs:6`）。属性还有丰富开关：`OnlyUnhandled`、`RunWhilePaused`（`InputManager.cs:346`, `724`）、`Priority`（第 993 行按优先级排序）、`InvokeAlsoWithNoInput` 与 `LookMode`（`doc/input_system.md` 的 Look mode 节）。
- 按键方案与重绑定：`src/engine/input/key_mapping/` 下 `NamedInputGroup`（`IRegistryType`，`NamedInputGroup.cs:8`）、`InputBindingGroup`、`InputBindingEditor`、`InputBindingControl`、`SpecifiedInputKey` 构成按键分组与绑定编辑；`IConditionalInputReceiver` 用于隐藏标签页等暂不活跃的接收者，`ControllerTypeDetection`/`ControllerDeadzoneConfiguration` 处理手柄类型与死区。`InputManager` 还按阶段程序化启用/禁用输入集（输入属性与 `IConditionalInputReceiver` 配合）。
- 玩家输入经 `PlayerMicrobeInput`（`src/microbe_stage/PlayerMicrobeInput.cs`，560 行）从属性分发器收到移动/视角/喷射毒素/排黏液/切换粘液盾等动作，然后**直接写玩家实体的 `MicrobeControl` 组件**：移动轴 `[RunOnAxis]` + `[RunOnAxisGroup(InvokeAlsoWithNoInput = true, TrackInputMethod = true)]` 把结果写 `control.MovementDirection`（`PlayerMicrobeInput.cs:62-132`），开火/喷黏液写 `control.QueuedToxinToEmit`/`QueueSecreteSlime`/`EmitToxin`（第 164-206 行），粘液盾写 `control.State`；`MicrobeMovementSystem` 是唯一消费 `MicrobeControl` 并施加物理控制的系统（`src/microbe_stage/systems/MicrobeMovementSystem.cs:13-17`、`213-371`）。[归纳] 这是“输入 → 统一控制组件 → 玩法系统”的单向流：玩家只是 `MicrobeControl` 的另一个写入者（AI 通过 `MicrobeAIHelpers` 调 `SetMoveSpeed`/`SetMoveSpeedTowardsPoint` 也写同一组件，`MicrobeControl.cs:329-358`；`MicrobeAISystem.cs:371` 等），运动/吞噬代码只有一份。
- 编辑器交互：`EditorBase`/`HexEditorComponent` 基于 Hex 网格的 `Hex`/`HexLayout<T>`/`HexEditorComponent`（`Hex` 是轴向坐标 `(q, r)` 结构体，带六邻居偏移表与邻居向量，`src/general/Hex.cs:7-45`；`HexLayout<T>` 在 `src/general/HexLayout.cs:18`）；放置器官时 `EditorAction` 记录操作，`EditorActionHistory` 支持撤销/重做与“从历史重算 MP 成本”；`EditorBase.EnqueueAction` 先按 `WhatWouldActionsCost` 检查 MP 再 `history.AddAction(action)` 并通知撤销/重做状态变化（`src/general/base_stage/EditorBase.cs:562-583`）；`CalculateMutationPointsLeft` 从历史重算 MP（`EditorBase.cs:1192-1205`）。`ActionName` 枚举分类动作，`EditorAction` 是抽象基类加子类层级（`src/microbe_stage/editor/EditorAction.cs:7`）。
- 教程系统：`TutorialState`（`src/tutorial/TutorialState.cs`，701 行）保存所有 `TutorialPhase` 并通过 `SendEvent(TutorialEventType, args)` 接收事件（`MicrobeStage.cs:470-476` 等把玩家朝向、化合物、收集量等事件发给教程）；各阶段实现 `TutorialPhase.CheckEvent`（`src/tutorial/TutorialPhase.cs:94`），GUI 由 `MicrobeTutorialGUI` 展示（`MicrobeStage.cs:46`、`372`）。教程不侵入玩法逻辑，只订阅；`MicrobeEventCallbacks` 组件让单个实体携带 `OnReproductionStatus`、`OnOrganelleDuplicated` 等委托（`src/microbe_stage/components/MicrobeEventCallbacks.cs`）。

### 10.5 HUD 与调试/可视化

- 微生物阶段 HUD（`MicrobeHUD`）显示 ATP/化合物、种群、进程进度、环境面板、化合物列表（`src/microbe_stage/MicrobeHUD.cs`）；`DebugOverlays`（`src/engine/DebugOverlays.cs`，含 `Inspector`、`PerformanceMetrics`、`FPSCounter`、`EntityLabel`、`SceneTreeDumper` 等分部类）提供性能指标、调试面板、碰撞形状、实体标签、场景树转储等开关。游戏内说明文本来自注册表 `HelpTexts`（`src/general/HelpTexts.cs:7`）与 Thriveopedia 页面系统（`src/thriveopedia/`）。
- 调试辅助：`CheckWorldConsistency`（`WorldSimulation.cs:711-740`）在每次逻辑步检查点（开始、命令回放后、销毁队列处理后、系统更新后、queued invokes 后）调用 `EntityWorldConsistencyChecks.CheckWorld`，由 `PerUpdateChecksEnabled`（默认 `true`，`src/engine/EntityWorldConsistencyChecks.cs:28`）控制，捕获“更新期间直接 Create 实体”等破坏 ECS 一致性的操作；另有 `GenerateThreadedSystems.UseCheckedComponentAccess` 与 `DebugGuardComponentWrites` 编译期开关（当前均 `false`，`src/tools/GenerateThreadedSystems.cs:33`, `55`）可在生成的系统代码里插入组件访问/写入守卫（开启后禁用多线程）。`WorldSimulation.CreateEmptyEntity` 在 `Processing == true` 时抛 `InvalidOperationException`（`WorldSimulation.cs:358-367`）。

## 11. 可迁移设计清单（对自研生态/进化模拟的借鉴）

以下按“必须 / 应该 / 可选”分层；每条给出 Thrive 锚点与移植时的改写建议。默认目标是“WorldBox-like 的 2D 沙盒 + 物种/生态自动演化”。

### 11.1 必须（缺了会重写）

| # | 设计 | Thrive 锚点 | 为什么必须 | 自研落点建议 |
|---|---|---|---|---|
| M1 | **固定步长逻辑 + 可变步长表现的双时钟** | `WorldSimulation.cs:183-233`；`Constants.cs:20`；`doc/architecture.md:108-144` | 决定论、可测、暂停/快进、慢动作都靠它；混合速率会让生态演化不可重现 | 逻辑 tick 固定（如 20–30Hz），表现插值放在渲染帧；逻辑累积器设最大补偿次数防死亡螺旋 |
| M2 | **模拟状态与场景节点分离，节点只是视图** | `doc/architecture.md:146-163`；`MicrobeVisualOnlySimulation.cs:12-14`；`SpatialAttachSystem` | 几千实体用节点承载会卡；读档/无头模拟/测试都需要无渲染运行 | 纯数据组件 + 渲染器每帧拉取；节点池复用；逻辑不读渲染对象 |
| M3 | **按代（generation）运行自动进化，而不是每 tick 微进化** | `AutoEvoRun` 状态机 `AutoEvoRun.cs:72-89`；`EditorBase` 进入编辑器触发 | 进化是慢过程；把突变/选择与局内实时模拟解耦，性能与设计都清晰 | 局内只记“影响种群的即时事件”，退出/换日/换季时跑一次批量 Auto-Evo |
| M4 | **生态位树（Miche）+ 选择压力评分，而非简单线性适应度** | `Miche.cs:213-309`；`GenerateMiche.cs:43-73`；`SelectionPressure.cs:50-73` | 自然支持多资源竞争、专化 vs 泛化、捕食链与“祖先路径约束”（不能跳过代谢直接吃糖） | 先做 2–3 个压力：资源、温度/环境、捕食/天敌；权重分层；始终“硬约束 > 资源收益” |
| M5 | **能量守恒式人口模型：可用能量 ÷ 单个体成本** | `MichePopulation.cs:376-447`；`CompoundCloudPressure.cs:181-189` | 种群有上限、有竞争反馈、不会指数爆炸；可以做出“生产力下降→种群下降”的因果链 | 每个资源/地块每代有可更新能量；物种竞争按相对适应度分配；低于阈值灭绝 |
| M6 | **定向突变策略 + 预算 + 剪枝** | `SelectionPressure.cs:14-22`；`CompoundCloudPressure.cs:25-45`；`ModifyExistingSpecies.cs:361-400` | 随机突变在几十个基因维度上搜不到有用解；定向才能让每次进化“看起来合理” | 每个性状由“谁会推动它变化”负责（资源压力推动代谢，捕食压力推动防御），每次只试 10–20 个变体，用父本做基线筛选 |
| M7 | **延迟结构修改（命令缓冲 / 队列）** | `WorldSimulation.cs:374-388`, `447-486`, `822-893`；`CommandBuffer.cs`；`WorldSimulation.cs:358-367`, `447-486`, `711-740` | 遍历中删/建实体是并行模拟的头号崩溃源；也是崩溃安全的前提 | 所有系统输出“删除请求/生成请求/组件修改命令”，在 tick 边界统一应用；更新中直接创建在 debug 下直接报错 |
| M8 | **确定性随机流按子系统派生** | `WorldSeed.Derive`（`GameWorld.cs:70`、`AutoEvoRun.cs:476-486`） | 方便复现 bug、存档一致、多人/回放的基础；否则 A 子系统的调用次数变化会扰动 B | 每个子系统/地块用独立的种子派生；记录种子与版本号；避免共享 `Random` |
| M9 | **数据驱动注册表 + 启动校验** | `SimulationParameters.cs:109-180`、`OrganelleDefinition.cs:563-700` | 平衡与内容扩展不改代码；校验能阻止“名字拼错/循环引用”上线 | JSON/TOML 定义物种、环境、过程；启动时做引用完整性与数值范围校验 |
| M10 | **显式“跨代/跨存档”的字段与运行时缓存分离** | `CompoundBag.cs:15-16`；`CellProperties.cs:84-93`；`OrganelleContainer.cs:19-58` | 存档体量、版本兼容、加载后重建的正确性 | 所有字段标注 `[Persist]`/`[Transient]`；transient 由“重建系统”在加载后派生 |

### 11.2 应该（显著提升上限与开发效率）

| # | 设计 | Thrive 锚点 | 价值 | 注意事项 |
|---|---|---|---|---|
| S1 | 属性声明式系统调度 + 代码生成 | `SystemToSchedule.cs:75-140`；`GenerateThreadedSystems.cs:40-120` | 新系统只需写属性；自动得到顺序/并行/线程安全校验 | 需要生成器或运行时拓扑排序；先保证无环并给出可读错误 |
| S2 | 用“数据驱动行为的物种”而不是“脚本/硬编码物种” | `Species`/`MicrobeSpecies` 组件（`MicrobeSpecies.cs:80-140`）；`OrganelleDefinition.cs` | 突变只需改数据；存档即存物种 | 组件爆炸要小心（42 个组件）；跨组件不变量放在 Helper 与校验器里 |
| S3 | 代谢过程图（输入→输出、酶、速度） | `ProcessSystem.cs`；`bio_processes.json` | 让“能量/资源经济”成为可配置核心玩法，产生涌现行为（发酵、光合、化能） | 注意过程速率与细胞状态的耦合；每个 tick 全量重算比增量安全但更贵 |
| S4 | 需求/资源网格（云/扩散/平流）+ 原子写入 | `CompoundCloudPlane.cs:336-367`、`469-540`、`776-860` | 空间异质性带来生态位；平流/洋流实现“环境变化”；原子更新便于多线程 | 小规模用标量即可；SIMD 是达到 300×300×4 才需要的优化 |
| S5 | 每代快照/历史链 + 可查询的“为什么” | `Patch.cs:25-33`、`549-566`；`RunResults.SpeciesResult.EnergyResults`；`GameWorld.GenerationHistory` | 演化树 UI、图鉴、调试、回放都依赖历史；玩家需要“为什么我灭绝了” | 历史快照会膨胀；用压缩/只存差异；限制 `PATCH_HISTORY_RANGE` 类上限 |
| S6 | 编辑器预览用“无副作用的预测运行” | `EditorAutoEvoPrediction.cs:9-140`；`RunResults.ApplyResults` 的 `skipMutations` | 玩家改动前先看到后果；避免“改完才知道灭绝” | 预测必须可取消、可超时、不写世界；明确缓存失效条件 |
| S7 | 事件回调让系统外部（教程/成就/Mod/UI）订阅 | `MicrobeEventCallbacks.cs`；`IModInterface.cs:21-49`；`TutorialState` | 玩法核心不带 UI 逻辑；外部扩展点稳定 | 回调内不要做重活；注意生命周期（实体销毁时清空委托） |
| S8 | 双测试栈 + 可复用的测试模拟器 | `test/utils/TestWorldSimulation.cs`；`doc/testing.md:12-21` | 纯算法用快测，涉及引擎/数据的用集成测 | 集成测试排除在常规 `dotnet test` 外时要进 CI，否则会腐烂 |
| S9 | 可运行性能基准 + 压力曲线 | `MicrobeBenchmark.cs:19-44` | 性能回退能在 PR 被发现；有“60FPS 下多少细胞”的明确目标 | 基准需能无头运行并输出机器可读结果 |
| S10 | 存档显式版本升级（对象自升 + 全局升级步） | `SaveUpgrader.cs`；`MicrobeWorldSimulation.cs:135-185`；`Patch.cs:196-250` | 长期项目必然改数据；读旧档不崩是口碑 | 每个类独立版本 + 只在读取分支；用测试覆盖“旧版本→当前”转换 |
| S11 | 数值方法：固定步长扩散、半衰期衰减、NA 防护 | `CompoundCloudPlane.cs:782`；`CompoundBag.cs:404-446` | 长时间运行不漂移、不 NaN | NaN 修复是 mitigation，最好从源头（如除零）加断言 |
| S12 | 可配置的难度/起始条件与“仅现实器官”开关 | `WorldGenerationSettings`；`OrganelleDefinition.LAWK` | 内容与教学分层；相似但不同的模式共用代码 | 配置维度多了会组合爆炸；先做少量影响大的 |

### 11.3 可选 / 视规模再引入

- **ECS 框架**（Arch）：当实体 < 500 且系统 < 10 时，用对象数组 + 简单遍历更省心；ECS 的收益在“千级实体 + 多系统并行 + 组件组合”。
- **代码生成并行时间表**：单线程已够时先不做；保留 `[RunsAfter]` 注释即可。
- **SIMD 网格**：网格 < 64×64 时标量足够；先保证算法正确和跨平台。
- **CMD/JSON 注册表 + 热重载**：`SimulationParameters` 是启动时加载，不支持运行时热重载（需重启游戏），对沙盒项目可后置。
- **C++ 物理（Jolt）**：只有需要刚体/软体/3D 碰撞时；2D 网格或自研运动学即可覆盖大多数沙盒模拟。
- **后台线程 Auto-Evo**：若一代模拟 < 50ms，直接同步在主线程跑即可；超过 100ms 再考虑异步 + 进度 UI。
- **Operator/属性系统**（`ProcessSystem` 的速度修饰）：作为平衡杠杆很灵活，但调试难度高；自研可先用简单乘法表。
- **Mod 系统 / 创意工坊**：先留“数据目录 + 可选脚本”的扩展点即可。
- **多细胞/宏观阶段**：等微生物阶段生态闭环稳定后再扩；Thrive 用 `CreatureStageBase<TSimulation>` 抽象换来后期阶段接入，但 `DummyWorldSimulation` 也证明过早做会留双轨。

### 11.4 迁移时的反例提醒（不要照搬的东西）

1. **不要照搬“每代自动进化 + 玩家手工建造”两套并行的物种体系而缺少统一“基因组”**：Thrive 玩家在编辑器改的是 `MicrobeSpecies` 本体，AI 突变也是同一本体，这反倒做得好；但玩家改动绕过了 Miche 的压力评分，因此用 `PlayerAutoEvoStrength` 钳制、`EnsureIsNotExtinct` 等补丁式机制，逻辑分散在 `EditorBase`、`AutoEvoRun`、`PatchManager` 多处（`EditorBase.cs:896-...`、`AutoEvoRun.cs:516-551`）。自研时把“玩家影响”建模为一种外部效果源，别散落。
2. **不要照搬 `SimulationCache` 的 `ulong` 哈希键设计**：它省内存但可读性差、扩展条件（比如加一个维度）必须记得改哈希且容易撞缓存；自研用 `(pressureId, speciesId, patchId, extraKey)` 的结构化键或每压力独立字典。
3. **不要让“预测/工具/真实模拟”三个变体走手工系统列表**：`MicrobeVisualOnlySimulation` 有 TODO 提示与完整模拟同步（`MicrobeVisualOnlySimulation.cs:436-446`）；自研用“系统标记 + 列表筛选”生成变体。
4. **不要把世界规则写成每次触发器都要查所有 Patch 的全局扫描**：Thrive 只在进入编辑器（5000 万年跳跃）时调用一次 `TimedWorldOperations`，所以各效果内部直接遍历所有 Patch 是可接受的（如 `PhotosynthesisProductionEffect`、`CompoundDiffusionEffect`）；自研中若把世界效果做成每日/每季触发且资源种类与 Patch 数量大，就要改成增量更新。
5. **不要忽略无头测试与确定性**：Thrive 的 Auto-Evo 测试跑在 gdUnit4 里（需要完整引擎与数据），CI 重；而结果又因并发/随机不可复现（`AutoEvoRun.cs:57-60`）。自研把 Auto-Evo 做成纯函数（旧状态→新状态 + 记录 seed）才能廉价测试与回放。

## 12. 避坑清单（带真实证据与触发条件）

| # | 坑 | 证据锚点 | 触发条件 / 症状 | 规避 |
|---|---|---|---|---|
| P1 | 在系统更新期间直接创建/销毁实体 | `WorldSimulation.cs:358-367`（`CreateEmptyEntity` 在 `Processing == true` 时抛 `InvalidOperationException("Can't use entity create at this time, use deferred create")`）；`doc/architecture.md:126-143`（“it is not safe to create, destroy or modify entity components during an update run”） | 任何 `Update` 中 `world.Create` 立刻崩溃；`DestroyEntity` 是安全的（内部排队，`WorldSimulation.cs:374-388`）但直接 `EntitySystem.Destroy` 不是 | 用 `CommandBuffer`（`StartRecordingEntityCommands`/`FinishRecordingEntityCommands`）做延迟创建；销毁走 `DestroyEntity`；生成请求交给 `SpawnSystem` |
| P2 | 忘记 `RunsAfter`/`RunsBefore` 或声明读写冲突 | `MicrobeWorldSimulation.generated.cs` 的时间表；`[RunsWithCustomCode]` 警告（`GenerateThreadedSystems.cs:120-160`） | 系统读取了上一 tick 的组件；或并行槽里两个系统写同一组件导致 `DebugGuardComponentWrites` 报错（debug 构建） | 新系统必须声明 `ReadsComponent`/`WritesComponent`，并显式给 `RunsAfter`；加系统后重跑代码生成 |
| P3 | 用 Godot 物理/节点承载玩法模拟 | `doc/architecture.md:27-31`（“Why does it use its own ECS?”） | 把移动/碰撞/吸收写进 `Node` 回调后，无法固定步长、无法并行、读档难、用引擎物理导致数值不稳定 | 逻辑自己算，物理只在需要时作为碰撞/查询工具；见 Note `rejected/architecture/...` |
| P4 | 在 `ProcessFrameLogic`（每帧）里做重计算 | `doc/architecture.md:108-120`（只允许颜色/着色器类系统）；`MicrobeWorldSimulation.cs:468-478` | 帧率波动会直接改变模拟结果或把逻辑步拖长 | 所有玩法逻辑放 `ProcessLogic`（固定步长）；帧级只做纯表现 |
| P5 | 主线程等待后台物理完成而卡死/掉帧 | `WorldSimulationWithPhysics.cs:181-263`（`ProcessPhysics` 与 `UseBackGroundThread` 分支）；状态机 `PhysicsSteppingState` | 物理慢时若用 `WaitForTask` 会卡在主线程；状态机的 5 档降级正是为长 `elapsed` 时减少物理并最终跳过 | 保留“可降级的后台物理”或干脆把物理做成逻辑的一部分（小规模项目） |
| P6 | 后台任务/系统里假设墙上时钟、或把 `delta` 当固定值 | `WorldSimulation.cs:192-214`（`accumulatedLogicTime` 截断到 `SIMULATION_MAX_DELTA_TIME`，低帧率慢动作）；`WorldSimulationWithPhysics.cs:127-137`（`physicsTimeSinceLastRun += delta / WorldTimeScale`，物理耗时按墙上时间对比模拟时间）；`WorldSimulation.cs:334-337` 的 XML 注释（`ProcessFrameLogic` 不得读任何物理状态，因为后台物理线程可能已在运行下一轮） | 低帧率时“1 秒”被拉成数秒，AI 思考间隔/云更新与真实秒不一致；在帧级系统读物理状态会拿到撕裂数据 | 逻辑计时全部用模拟时间（`delta * WorldTimeScale`）并明确 `WorldTimeScale`；帧级系统不读物理；耗时统计按“物理耗时 vs 模拟 delta”比较 |
| P7 | 玩家输入绕过 `MicrobeControl` 直接改位置/速度，或从 AI 与玩家分别写两套控制字段 | `PlayerMicrobeInput.cs:62-132` 只写 `MicrobeControl.MovementDirection`；`MicrobeMovementSystem.cs:13-17` 是唯一消费处，且“只有归一化会写回 MovementDirection”；`MicrobeControl.cs:19-23` 注释说明 `QueuedToxinToEmit` 是专门为多线程 AI 决定的“延迟意图” | 新增控制方式时若直接写物理速度，会被 `MicrobeMovementSystem` 下一 tick 覆盖；若绕开 `Queued*` 在多线程 AI 里直接开火，会与主线程冲突 | 所有意图（玩家/AI）只写 `MicrobeControl` 的意图字段；需要多线程安全的命令用 `Queued*` 字段延后到主线程执行 |
| P8 | 以为 `RunsOnMainThread` 的并行查询真的并行 | `ProcessSystem.cs:28-32` 注释“Arch 不保证处理顺序/并行受限制”；`CompoundAbsorptionSystem.cs:14-17` | 加 `[Query(Parallel=true)]` 以为提速，实际仍单线程；或误以为可以跨线程访问 Godot API | 要并行就把系统拆到不同时间槽；真正线程安全的是纯数学/云系统 |
| P9 | 同步的云扩散/平流在低帧率下炸掉 | `CompoundCloudSystem.cs:462-496` 用 `Task.WaitAll`；`CloudUpdateInterval=0.040f`；`CompoundCloudPlane` 扩散使用 `delta` | 帧率低于 25Hz 时云仍按固定间隔排队，`WaitAll` 阻塞主线程导致雪崩 | 用异步续接/工作队列而不是 `WaitAll`；或调低云更新频率 |
| P10 | 在 `DeepCopy`/克隆后继续改原 Miche 树 | `Miche.cs:311-329`（`DeepCopy` 注释：压力目前假定没有可变状态）；`Lock()`/`SetReadOnly`；`ModifyExistingSpecies` 只能改专属副本 | 多个步骤共享 `AutoEvoGlobalCache` 的 `SelectionPressure` 实例；若压力对象加了运行时缓存/状态，会串数据或数据竞争 | 选择压力保持无状态；运行态（如统计）放 `SimulationCache` |
| P11 | 把 `Species`（引用类型）塞进组件并在并行系统里改它 | `MicrobeSpeciesMember.cs:9-23` 的 `[ComponentIsReadByDefault]` 与注释；`MicrobeReproductionSystem` 只在主线程改物种 | 并行系统中写 `species.gameplayPopulations` 导致数据竞争或种族条件 | 组件内只读物种引用；改种群走 `AlterSpeciesPopulation` 且在主线程；Auto-Evo 不直接写物种（用 `ExternalEffects`） |
| P12 | 改组件字段绕过 Helper，忘记维护缓存与脏标志 | `CellProperties.cs:214-343`（`Divide`）、`536-591`（重套属性）；`OrganelleContainer.cs:19-58`；`ComplexOrganelle` 的伴随数据 | 直接 `organelles.Add(new PlacedOrganelle(...))` 而不走 `AddOrganelle` 导致 `OrganelleContainer` 派生统计/组件未更新，出现“细胞不能繁殖/不发光/速度错” | 统一通过 Helper 入口修改；加 debug 断言校验派生值 |
| P13 | 以为存档就是序列化所有字段 | `doc/saving_system.md:160`（非存档字段约定）；`CompoundBag.cs:15-16`；`CellProperties.cs:84-93`；`WorldSimulation.cs:21-24` | 存了 `CreatedMembrane`/`Node` 等 Godot 对象会失败或产生悬挂引用；少了 transient 的重建系统导致读档后黑屏/无形状 | 显式列持久字段；加载后强制所有“重建型”系统跑一遍 |
| P14 | 改了注册表数据/常量后旧存档不兼容 | `Patch.cs:196-250`；`MicrobeWorldSimulation.cs:135-185`；`SimulationParameters._Ready` 一次性加载 | 旧存档里 `BiomeConditions.current` 缺字段或新枚举值越界 → 读取时异常或植物变黑 | 每个数据类带版本 + 升级分支；用“旧档读取”测试覆盖 |
| P15 | 资源加载顺序/`SimulationParameters` 在 Mod 之前 | `SimulationParameters.cs:101-109` 注释；`ModLoader` 在 `_Ready` 里先加载模组再加载数据 | 在注册表未就绪时访问 `SimulationParameters.Instance` 得到空表 | 把注册表作为显式依赖传入系统/编辑器；启动顺序写进注释与测试 |
| P16 | 把“并行步骤”当“确定性结果” | `AutoEvoRun.cs:57-60`；`CalculatePopulation.cs:67-69`（`new XoShiRo256starstar()` TODO）；`FullSpeed` 并发任务（`AutoEvoRun.cs:668-702`） | 同一种子两次运行结果不同，破坏测试与回放 | 每个 run 步骤显式接收 `Random`；按固定顺序合并结果；避免并发改变归约顺序 |
| P17 | 用 `float` 累加高量级能量导致精度问题 | `MichePopulation.cs:273-275` 注释（建议能量用 `double`）；`CompoundCloudPlane` 纹理压到 8 位 | 几百个物种的能量累加误差、云密度低值被量化成 0 导致低丰度化合物永不扩散 | 生态量用 `double`；显示用 8 位但模拟用 float32/更高；检查阈值而非精确 0 |
| P18 | 一次生成大量实体/物理体 | `SpawnSystem.Update`（每帧 1 个）；`SpatialAttachSystem`/`PhysicsBodyCreationSystem` 的主线程节点/物理体创建（`SpatialAttachSystem.cs:25-100`；`PhysicsBodyCreationSystem.cs:21-150`）；`PatchManager.HandleCellSpawns` | 贸易/AI 危机时瞬间生成几百实体 → 主线程创建节点/物理体造成帧时间尖刺 | 生成预算/排队（像 Thrive 一样每帧限额）；预热对象池 |
| P19 | 把“所有物种都跑遍每 pressure”当默认 | `MichePopulation.Simulate`（O(L×S×D)）；`SimulationCache` 缓存键设计；`GatherInfo` 为每个物种各建 `SimulationCache` | Patch 多、物种多、每代时间线性爆→单步 > 0.4s 警告（`AUTO_EVO_SINGLE_STEP_WARNING_TIME`） | 缓存、剪枝、限制每 Patch 叶节点数；异步 + 进度显示 |
| P20 | 勘察时把 README/文档宣传语当实现 | `README.md` 的愿景（“spore-like”“open source”）、`doc/architecture.md:5-10` 的“Thrive 不打算成为另一个大战略游戏”；宏观文明阶段大量原型（`MacroscopicStage.cs:11`、`GameProperties.cs:183-304`） | 误以为宏观阶段已完成或游戏已能做文明模拟 | 以源码与测试为准；灰度区分“已有可玩实现/原型/占位” |
| P21 | 忽略 `SimulationParameters.Check` 失败只打日志 | `SimulationParameters.cs:136-180`；各 `RegistryType.Check` | 改 JSON 后 `Check` 报错但游戏仍启动，在运行中才崩 | 启动校验失败要阻断或至少在测试中作为失败 |
| P22 | 用 `double` 做物理/时间却在 `float` 模拟 | `WorldSimulation.cs` 的 `totalPassed` 是 `double` 而 `delta` 是 `float`；`WorldPosition` 用 `Vector3`（float） | 长时间运行的坐标抖动（float 24 位精度） | 大世界坐标做局部原点平移（floating origin） |
| P23 | 忽视 `[GodotAbstract]` 与场景继承约定 | `GodotAbstractAttribute.cs`；`StageBase.cs:9-10`；子类必须覆写方法 | 新增阶段/编辑器继承后运行时才报“必须实现” | 抽象基类强制编译/启动期检查，别用反射 | 
| P24 | 期望“线程数设置”随意调大线性提速 | `TaskExecutor.cs` 计算 `ParallelTasks` 基于 `ThreadCount`、是否超线程、Auto-Evo 预留 1 线程（`MicrobeWorldSimulation.cs:422-425`）；`JobScheduler` 最多 4 | 调大线程后卡顿反而增加（缓存竞争、同步开销） | 线程数默认按物理核心；把“模拟线程”与“任务线程”分开计数 |

## 13. 关键源码导读（按文件，附阅读建议）

以下 20 个文件是理解 Thrive 的最短路径（前 15 个我已逐行读完全文，后 5 个为分段精读），推荐阅读顺序如下：

1. **`src/engine/ThriveWorld.cs`**（59 行，全文）——ECS 世界的创建参数、实体容量与 `chunks` 配置、世界级资源与调试属性注入；仅 59 行就能看清 Arch 的 `World` 如何被封装。
2. **`src/general/base_stage/WorldSimulation.cs`**（895 行，全文）——整个模拟生命周期的骨架：`ProcessAll`/`ProcessLogic`（固定步长）/`ProcessFrameLogic`（帧级）/`CreateEmptyEntity`/`DestroyEntity`/`CommandBuffer`/保存读取钩子/`CheckWorldConsistency`。**先读它再看任何系统**。
3. **`src/general/base_stage/WorldSimulationWithPhysics.cs`**（281 行，全文）——后台物理状态机（5 档 `PhysicsSteppingState`、评估期 1s、恢复期 90s）、`CreatedBodies` 管理、主线程/后台线程切换；是“实时模拟里塞慢子系统”的教科书案例。
4. **`src/microbe_stage/MicrobeWorldSimulation.cs`**（约 500 行，分段）——系统注册、每帧与每逻辑步入口、固定 60Hz 的 `_physicsProcess`、云系统的驱动次序；配合 `MicrobeWorldSimulation.generated.cs`（约 215 行）看自动生成的时间槽。
5. **`src/microbe_stage/systems/ProcessSystem.cs`**（约 1650 行，分段）——代谢核心：`ProcessNode`/`RunProcess`、输入输出修饰、环境系数、速度修饰、ATP 生产、`CompoundBag` 交互（`ClearUseful`/`SetUseful`/容量）；读懂它是理解玩法经济的关键。
6. **`src/microbe_stage/CompoundBag.cs`**（453 行，全文）——化合物存量与容量、有用物白名单、负值/NaN 清理；小而完整的数据类型设计范例。
7. **`src/microbe_stage/components/CellProperties.cs`**（622 行，全文）——细胞组件与全部 Helper（`Divide`、重套属性、生长、分裂）；“组件不带方法、Helper 统一修改”的范本。
8. **`src/microbe_stage/systems/MicrobeReproductionSystem.cs`**（633 行，全文）——繁殖/分裂的完整流程（成本、器官生长、配子/群落、通知回调、玩家进编辑器）；展示了几乎所有横切关注点。
9. **`src/microbe_stage/systems/MicrobeAISystem.cs`**（约 900 行，分段）与 **`components/MicrobeAI.cs`**（194 行，全文）——AI 的数据、决策优先级、感知与移动；看“每帧只做缓存扫描、按 0.3s 思考”的性能设计。
10. **`src/auto-evo/AutoEvoRun.cs`**（810 行，全文）——Auto-Evo 调度器：步骤队列、并发与顺序划分、种子、外部效果、结果应用、时间推进；**读 Auto-Evo 从这里进**。
11. **`src/auto-evo/Miche.cs`**（407 行，全文）——Miche 树结构与插入/复制/锁/只读化；`InsertSpecies` 的剪枝与相对分累加是核心算法。
12. **`src/auto-evo/simulation/MichePopulation.cs`**（461 行，全文）——人口模拟：初始拷贝、每步能量分配（`CalculateLeafSpeciesScores`/`AccumulateLeafEnergy`）、最终人口与灭绝判定。
13. **`src/auto-evo/selection_pressure/CompoundCloudPressure.cs`**（206 行，全文）——一个完整的选择压力：突变策略、`Score` 公式、`GetEnergy`、存档版本；另一个 `ChunkCompoundPressure.cs`（291 行，全文）可对照看同构设计。
14. **`src/auto-evo/steps/GenerateMiche.cs`**（257 行，全文）——树的构建代码与权重表的最终来源；对照 `AutoEvoGlobalCache.cs`（110 行，全文）。
15. **`src/microbe_stage/CompoundCloudPlane.cs`**（约 1320 行，分段）——网格云的全部：数据布局、扩散（AVX2）、平流（SSE2 打包纹理）、原子吸收、半衰期；性能优化章节的实物证据。
16. **`src/general/world_effects/CompoundDiffusionEffect.cs`**（231 行，全文）与 **`PhotosynthesisProductionEffect.cs`**（164 行，全文）——两个典型的世界效果；配合 `TimedWorldOperations.cs`（93 行，全文）与 `IWorldEffect.cs`（24 行，全文）理解全局规则如何挂接。
17. **`src/general/base_stage/EditorBase.cs`**（约 1250 行，分段）——编辑器主流程：进入时推进时间、收束 Auto-Evo 结果、保存/读档、应用结果、与命令历史/UI 的交互；是“回合制流程”的入口。
18. **`src/general/GameWorld.cs`**（约 1140 行，分段）——全局领域根：种群修改、世界效果注册表、代际历史、Auto-Evo 工厂、`WorldSeed`。
19. **`src/saving/serializers/EntityWorldSerializers.cs`**（约 500 行，分段）与 **`src/general/base_stage/WorldSimulation.cs:601-666`**——ECS 存档与实体引用重映射。
20. **`doc/architecture.md`**（约 320 行，分段）——上述所有设计动机的官方说明；先读懂代码再读文档，能看出哪些是承诺、哪些是实况。

**按需查阅**：`src/microbe_stage/PatchManager.cs`（生成密度与反生成）、`src/microbe_stage/PatchMapGenerator.cs`（世界生成与海洋学）、`src/microbe_stage/Spawners.cs`（实体刷怪）、`src/microbe_stage/editor/EditorActionHistory.cs`（编辑操作与 MP 重算）、`src/engine/TaskExecutor.cs`（线程配置）、`simulation_parameters/Constants.cs`（全部平衡参数）、`simulation_parameters/microbe_stage/*.json`（内容表）、`test/code_benchmarks/` 与 `src/benchmark/microbe/MicrobeBenchmark.cs`（性能口径）。

## 14. 局限、未验证项与成熟度判断

### 14.1 项目整体成熟度

- **微生物阶段**：玩法闭环完整（游动、吞噬、代谢、进化、编辑器、存档、教程、Auto-Evo、世界事件、昼夜、流体、多细胞初步），代码规模与测试覆盖在开源独立游戏中属上游（8188 文件、约 347 个自动化测试、CI 驱动的 benchmark 设置）。`doc/architecture.md`、`doc/auto_evo.md`、`doc/saving_system.md`、`doc/testing.md` 等文档与代码高度同步（我抽检的每个引用行号/符号都对得上）。
- **多细胞阶段**：可玩但仍在迭代（`MulticellularGrowthSystem`、`CellType`、`MulticellularSpecies` 存在，生长/分裂/循环逻辑有 TODO 与 `[SuppressMessage]` 注释；`CreatureStageBase` 为通用基类）；Auto-Evo 支持多细胞物种（`AUTO_EVO_CUTOFF_CELL_COUNT`、`AUTO_EVO_MAX_CELL_COUNT`）。
- **宏观（觉醒及以后）阶段**：大量是原型/占位（见 §5.6 与 `doc/architecture.md:5-10` 的自我定位）。不要据此认为 Thrive 已有文明级模拟。
- **稳定性/确定性**：Auto-Evo 明确不保证确定性（并发 + 未设种子的 `Random` 点）；`doc/auto_evo.md` 说 Miche 是“目前的选择”，未来可能换算法。存档有版本升级与测试，但数据驱动热重载不存在。

### 14.2 我未能验证或只做了静态阅读的部分

1. **未运行游戏/测试**（按任务约束不允许运行项目代码或构建）；因此以下均为静态推断，未经实测：`MicrobeWorldSimulation.generated.cs` 的实际系统执行顺序与耗时、Auto-Evo 单步真实耗时分布、`FullSpeed` 并发在典型 CPU 上的加速比、云 SIMD 与标量的实际差距、`PhysicsSteppingState` 降级在真实负载下的触发频率。
2. **`.csproj`（net11.0、LangVersion 15、Godot.NET.Sdk/4.8.0）**：这是仓库当前快照的配置；net11 与 Godot 4.8 属于预览/未来版本，非我本机验证环境；具体 NuGet 版本号未逐一列出（见 `Thrive.csproj`）。
3. **测试数量**：我用文件计数与 `[Test]`/`[TestCase]` 计数估计约 347 个测试用例、22 个 xUnit 文件与 44 个 gdUnit4 文件，未运行 `dotnet test` 核对。
4. **`doc/profiling.md` 的旧工具链**：文档描述 Mono profiler 与 gprof；是否仍适用于 .NET 11 未验证。
5. **Mod 系统**：README/文档说支持 C# Mod 与 PCK Mod；我读过 `IMod.cs`/`IModInterface.cs`/`ModLoader.cs` 的公开接口，但未完整追踪 `ModLoader` 加载程序集、Harmony 补丁与 Steam 创意工坊路径；`ThriveWorld.cs:39` 的 `TODO: extend this to mod components` 说明 ECS 组件扩展尚不完整。
6. **`PatchMapGenerator` 的完整连通性与边缘情况**：读过 `Generate`、`SelectTargetPatch`、`PlacePatch`、Delaunay 与随机删边、静压/光照计算；但 `ApplyPatchEnvironmentVariation` 的随机范围与“if 0 chunks on map, add meteor”分支（`PatchMapGenerator.cs` 注释 `4. If no chunks were placed on the map, add classic meteor`）未逐行验证。
7. **代码行号可能偏移**：本报告全部锚点来自当前工作副本；不同提交可能偏移 1–5 行，符号名更稳定。
8. **Auto-Evo 的 `StrictNicheCompetition` 实际影响**：代码读了平方逻辑（`MichePopulation.cs:362-364`），但官方文档未解释设计动机；我在 §5.5 的解读是[推断]。
9. **`AUTO_EVO_CHUNK_AMOUNT_NERF` 的数学自洽性**：作者注释承认非严格，未推导出解析解。
10. **多细胞阶段细节**：`MulticellularGrowthSystem`（约 600 行）仅分段读了主流程，未逐行核对每个阶段（`GrowthState` 等）的转移条件。
11. **网络/多人**：仓库没有多人玩法（仅 Steam 创意工坊/成就/云存档）；未核对 `SteamClient` 具体行为。

### 14.3 证据强度分级

- **强（代码直接证明，附精确锚点）**：双时钟、系统生成与线程门槛、CommandBuffer 约束、代谢公式与常量、云算法（扩散/平流/原子吸收）、Miche 生成/插入/评分/人口/灭绝、Auto-Evo 步骤队列与并发划分、存档容器与对象版本升级、`MicrobeAISystem` 优先级、Patch 图生成参数、Benchmark 设计、测试栈划分。
- **中（代码 + 注释 + 官方文档互相印证）**：为什么选 ECS 而不是 Godot 节点（`doc/architecture.md`）、为何 `RunsOnMainThread`（Arch 限制 + 注释）、性能取舍（`FrozenDictionary` 注释 + benchmark 文件）、昼夜与光照公式（`DayNightCycle.cs` + 注释）。
- **弱（推断/归纳，已在文中标注）**：复杂度的精确量级、某些设计动机的“为什么”（如 `StrictNicheCompetition`）、生态涌现的具体表现（无法静态验证）、自研迁移建议的收益大小。
## 15. 架构自测：十个必须能回答的问题

以下十问是任何团队要“照抄或借鉴 Thrive 做生态/进化模拟”前必须先答的题；每题给出 Thrive 的答案与源码锚点，并附“对自研的追问”。

**Q1. 一帧里到底哪些东西在跑？逻辑与表现怎么分时？**
答：由阶段节点驱动模拟。`MicrobeStage._Process(delta)` 每帧调用 `WorldSimulation.ProcessAll(delta)`（`src/microbe_stage/MicrobeStage.cs:420-452`）；`ProcessAll` 在一个帧里依次调用 `ProcessLogic(delta)` 与 `ProcessFrameLogic(delta)`（`WorldSimulation.cs:154-176`）。`ProcessLogic` 把时间累进 `accumulatedLogicTime += delta * WorldTimeScale`，不足 `minimumTimeBetweenLogicUpdates`（默认 `1/60.0f`，`WorldSimulation.cs:36`；可用 `SetLogicMaxUpdateRate` 调整，第 572-575 行）直接返回；单帧累积超过 `SIMULATION_MAX_DELTA_TIME = 0.2f`（`Constants.cs:20`）时截断并记 `missedUpdates`（极端低帧率下进入慢动作），随后按顺序执行一致性检查、命令回放、销毁队列、系统的固定步逻辑（`OnProcessFixedLogic`）与物理推进（`WorldSimulation.cs:183-326`）。`MicrobeWorldSimulation.OnProcessFixedLogic` 根据 `TaskExecutor.Instance.ParallelTasks`（Auto-Evo 开启时减 1；`RunGameSimulationMultithreaded` 关闭或启用组件检查时强制为 1）与 `TargetThreadCount + 1` 比较，决定走多线程时间槽 `OnProcessFixedWithThreads` 还是单线程 `OnProcessFixedWithoutThreads`（`src/microbe_stage/MicrobeWorldSimulation.cs:419-446`；`Settings.cs:410`）。`ProcessFrameLogic` 只跑 `[RunsOnFrame]` 的纯表现系统（`MicrobeWorldSimulation.cs:448-451`、`468-478`；`doc/architecture.md:108-120`）。物理按 5 档 `PhysicsSteppingState` 在 `OnProcessPhysics` 中推进（主线程或后台线程；`WorldSimulationWithPhysics.cs:181-284`）；世代级世界效果**不在每帧跑**：`GameWorld.OnTimePassed` 仅在进入编辑器（`EditorBase.cs:1031` 调用）或 Auto-Evo 探索工具（`AutoEvoExploringTool.cs:625`）时被调用，它推进 `TotalPassedTime` 并调用 `TimedEffects.OnTimePassed`（`GameWorld.cs:534-539`；`TimedWorldOperations.cs:46-75`）；昼夜则由 `StageBase._Process` 每帧调 `GameWorld.Process(delta)` → `LightCycle.Process(delta)` 推进（`StageBase.cs:181`；`GameWorld.cs:382-385`；`DayNightCycle.cs:149-155`），并按 `LIGHT_LEVEL_UPDATE_INTERVAL` 调用 `OnLightLevelUpdate`/`UpdateGlobalLightLevels` 写回各 Patch 的光照（`StageBase.cs:183-188`；`GameWorld.cs:1062-1068`）。
自研追问：你的逻辑 tick 多长？低帧率时补偿上限多少？哪些系统被允许跑在渲染帧？

**Q2. 系统之间的执行顺序和并发由什么决定？为什么不靠人肉排序？**
答：系统类上的 `[RunsAfter]`/`[RunsBefore]`/`[ReadsComponent]`/`[WritesToComponent]`/`[RunsOnMainThread]`/`[RuntimeCost]` 等属性交给工具 `GenerateThreadedSystems`（`src/tools/GenerateThreadedSystems.cs`）做拓扑排序，输出 `MicrobeWorldSimulation.generated.cs` 里的 `TimeSlot`s 与 `SimpleBarrier(2)` 做时间槽同步；再按 `RunsBefore` 把每个系统拆成 Before/Update/After 三元组（`MicrobeWorldSimulation.generated.cs:675-702`；`doc/architecture.md:120-144`）。`RuntimeCost` 用于均衡槽内成本；`[RunsWithCustomCode]` 表示系统承担主循环职责并从常规列表移除（`SystemToSchedule.cs`、`GenerateThreadedSystems.cs:120-160`）。线程数门槛：`TargetThreadCount = 2` 且 `availableThreads > 3` 才启用多线程，否则全部同步执行（`MicrobeWorldSimulation.cs:333-346`；`doc/architecture.md:126-144`）。
自研追问：新系统如何声明自己的读写与顺序？谁来发现“并行槽里有写冲突”？

**Q3. 更新期间能创建/销毁实体吗？如果不行，怎么生怎么死？**
答：不能直接 `CreateEmptyEntity`（在 `Processing == true` 时抛 `InvalidOperationException("Can't use entity create at this time, use deferred create")`，`WorldSimulation.cs:358-367`）；但 `DestroyEntity` 本身是安全的（只入队 `QueuedForDelete`，`WorldSimulation.cs:374-388`）。需要结构修改的系统用 `CommandBuffer`：`StartRecordingEntityCommands` 从 `availableRecorders` 池借出，`FinishRecordingEntityCommands` 放回 `nonEmptyRecorders`，在 `ApplyRecordedCommands` 阶段统一执行；删除走 `DestroyEntity`/`QueuedForDelete`（入队 `QueuedForDelete`，在逻辑步末统一 `Delete`，`WorldSimulation.cs:374-388`, `447-486`, `822-893`），并可 `QueueForDeletion` + `QueueEntityForDeletionIfDead` 保护重复删除。实体的“生成”由专门的系统负责（微生物 `SpawnSystem` 每帧最多 `MAX_SPAWNS_PER_FRAME=1` 个、`DESPAWN_INTERVAL=0.08f` 检查反生成，`SpawnSystem.cs:140-182`；`Constants.cs:1818`、`1839`）。
自研追问：遍历中删实体会不会跳过元素？生成请求的缓冲边界在哪？

**Q4. 物种、种群、能量、代谢之间的关系如何避免循环依赖？**
答：数据与算法分层：① 物种是静态定义（`Species`/`MicrobeSpecies`，`Species.cs:37-137`、`MicrobeSpecies.cs`）加三个动态量（人口、存档基因、谱系）；② 局内个体通过 `MicrobeSpeciesMember` 只读引用物种（`MicrobeSpeciesMember.cs:9-23`），种群即时变化通过 `GameWorld.AlterSpeciesPopulation(species, gameWorld, patch, delta, reason)` 写 `Patch.gameplayPopulations`（`GameWorld.cs:642-682`；`Patch.cs:431-460`），不直接改 `Species.Population`（那是 Auto-Evo 的“模拟人口”）；③ 代谢在个体内由 `ProcessSystem` 把化合物 bag 与 ATP 结算（`ProcessSystem.cs`），物种层面的能量由 Auto-Evo 用 `MichePopulation` 独立模拟（`MichePopulation.cs:88-189`），两者通过“每代 FromGameplay 数值”和“外部效果”对齐；④ `ExternalEffects` 暂存局内变化，在 Auto-Evo 应用结果时统一换算并合并（`AutoEvoRun.cs:336-379`、`772-809`）。[归纳] 这套“**模拟层双账本**”让局内死亡/繁殖可以立刻反馈（10 秒内看见种群变化）又不至于破坏长时间进化模拟。
自研追问：物种人口和实体数量谁是权威？两者如何对账？玩家干预如何进入自动演化而不会破坏一致性？

**Q5. 自动进化（Auto-Evo）一次跑多久、在哪个线程、会卡 UI 吗？**
答：`AutoEvoRun` 在后台 `Task`（经 `TaskExecutor` 排队，使用至少 2 条托管线程）上运行，`GatherInfo` 把步骤入队（每 Patch `GenerateMiche`、每 Patch `ModifyExistingSpecies`、每物种 `MigrateSpecies`、以及顺序步骤 `CalculatePopulation`/`RegisterNewSpecies`/玩家钳制/`RemoveInvalidMigrations`；`AutoEvoRun.cs:449-503`）。常规模式下一次 `Step()` 只执行一个子步骤并在 `Run()` 循环里让出（`AutoEvoRun.cs:587-618`），单步目标 5–20ms、>0.4s 打印警告（`Constants.cs:1690`）。连续可并发的步骤（实现 `IRunStep.CanRunConcurrently` 且不共享可写 Miche 树，`IRunStep.cs:7-22`）可打包成最多 1000 个任务并行跑（`FullSpeed`、加载阶段用，`AutoEvoRun.cs:668-702`）。GameWorld 每帧 `HandleAutoEvoRun` 检查 `IsAutoEvoFinished` 并在完成后应用结果；`EditorAutoEvoPrediction` 用 0.95s 防抖在编辑器里跑预测（`Constants.cs:1679`、`EditorAutoEvoPrediction.cs:54-80`）。**性能指标**：`AutoEvoRun.Metrics` 记录每步耗时，`PeakMemoryUsage` 可选（探索工具）；`GameWorld.IsAutoEvoFinished` 在 Auto-Evo 设置关闭时直接返回 true（`GameWorld.cs:584-595`）。
自研追问：一代进化在你的目标机器上要多久？超过 100ms 是否异步、可取消、有进度条？预测与真实运行是同一套代码吗？

**Q6. 选择压力的“分数”要满足什么性质才能得到合理的进化？**
答：Thrive 的经验性质：① **硬约束先剪枝**：`Score <= 0` 立即出局（`Miche.cs:226-230`）；② **相对比较而非绝对阈值**：`WeightedComparedScores` 让“新物种比旧物种好多少”决定保留，`old=0` 视为填满空生态位（`SelectionPressure.cs:50-73`）；③ **多因子相乘、不是相加**：`CompoundCloudPressure.Score` 把速度、容量、昼夜活性、行为专注度、侵略/恐惧机会成本与“ATP 是否够维持”连乘（`CompoundCloudPressure.cs:103-179`），任一短板会拉垮整体；④ **权重分层**：全局缓存里生理硬约束权重（10、3、2、0.4）远高于具体资源（0.03–2.0），见 `AutoEvoGlobalCache.cs:48-109` 与 `GenerateMiche.cs:95-256`；⑤ **带边际递减的收益**：速度 `^0.6`、容量 `(pow(cap+1, 0.8)-1)/0.8`、块能量 `amount^0.01`（`CompoundCloudPressure.cs:125-129`；`ChunkCompoundPressure.cs:130-148`）；⑥ **与玩法参数同源**：行为分数上限 400 与 AI 行为同一个范围（`Constants.cs:1498-1502`）；⑦ **确定性、可缓存**：评分是 `(pressure, species, patch)` 的纯函数（`SimulationCache.cs:147-177`）。
自研追问：你的适应度是否会被“无限堆一个属性”支配？突变步长和守卫因子编码在谁身上？

**Q7. 突变和物种形成怎么防止“炸搜索空间”或“完全没变化”？**
答：**定向而非盲搜**：每个 `SelectionPressure` 携带自己的 `Mutations` 策略列表（`SelectionPressure.cs:14-22`），例如吃云压力只推动“用该化合物的器官/化学感受器/相关行为”（`CompoundCloudPressure.cs:25-45`），捕食压力推动“膜类型/液泡/吞噬相关”（`ChunkCompoundPressure.cs:27-53`）。**预算与变异数量控制**：基础 MP 100（`Constants.cs:1331`）作为突变权重；策略递归深度 ≤3（`Constants.cs:1661`）；每轮候选上限 25（`Constants.cs:1488`），每条策略变体上限 50（`Constants.cs:1487`）；每个物种每代最多尝试 20 个突变（`ModifyExistingSpecies.cs:30`），每个叶节点只保留前 `MutationsPerSpecies`（默认 5）个顶尖突变；`PruneMutations` 用“父本在新/旧压力上的胜负”剪枝（`ModifyExistingSpecies.cs:361-400`）；去重（与父本相同则丢弃）、打乱、再抽检；只有 `FinalApply` 后仍占据叶且人口 >5 的突变体才成为新物种（`ModifyExistingSpecies.cs:254-320`；`Constants.cs:1576`）。**生态位存在上限**：树的叶节点数由资源/行为组合决定，已占据的叶需要新物种在相对分上胜过现任（`Miche.cs:277-294`）。**物种形成**：`RunResults` 用 `SplitOff`/`SplitFrom`/`SplitOffPatches` 区分“原地替换成新物种”与“从父种分出子种”；多细胞化在存在 Binding Agent 时自动尝试（`ModifyExistingSpecies.cs:671-710`）。
自研追问：每次进化你能保证“大多数代只有小幅变化，偶尔出现新物种”吗？会被“突变噪声淹没”吗？

**Q8. 世界环境（昼夜、洋流、火山、光合、扩散、陨石）怎么进入自动演化？**
答：环境是“数据 + 定时效果”的组合：`BiomeConditions` 用 `compounds` 基准与 `current`/`average`/`maximum`/`minimum` 四个带回退的字典表达时间变化（`BiomeConditions.cs:16-115`）；`TimedWorldOperations` 只在 `GameWorld.OnTimePassed(timePassed)` 时按注册顺序调用所有 `IWorldEffect.OnTimePassed(elapsed, totalPassed)`（进入编辑器时 `EditorBase` 传 `EditorTimeStep=1`，即一次 5000 万年；`TimedWorldOperations.cs:46-75`；`GameWorld.cs:534-539`；`EditorBase.cs:1031`），`GameWorld` 注册顺序固定：`PhotosynthesisProductionEffect` → 火山 → 氨生产 → 氮控制 → 6 个 `PatchEventsManager` 事件 → `PatchEventsManager` 本身（**必须最后**）→ `SulfideConsumptionEffect` → `CompoundDiffusionEffect` → 铁氧化 → 海雪 → 还原葡萄糖（`GameWorld.cs:73-108`）。`IWorldEffect` 只有 `OnRegisterToWorld()` 与 `OnTimePassed(elapsed, totalTimePassed)` 两个方法，并继承 `IArchivable` 以显式 `WriteToArchive`/`ReadFromArchive` 保存自身状态（`IWorldEffect.cs:6-24`；`PatchEventsManager.cs:34-55`；`CompoundDiffusionEffect.cs:31-47`）。昼夜由 `DayNightCycle` 产出光照：`daytimeMultiplier = 2^(2/daytimeFraction)`（`CalculateDayTimeMultiplier`，第 78-82 行），`DayLightFraction` 用 `CalculatePointwiseSunlight` 计算 `max(1 - daytimeMultiplier * (x - 0.5)^2, 0)`（第 54-58、167-170 行），`Process(delta)` 以 `delta / realTimePerDay` 推进 `FractionOfDayElapsed` 并回绕（第 149-155 行）；`GameWorld.UpdateGlobalLightLevels` 把 `LightCycle.DayLightFraction` 写到每个 Patch（`GameWorld.cs:1062-1068`；`Patch.cs:589`），`MicrobeStage.DaylightInfo` 暴露给系统（`MicrobeStage.cs:167`）。Patch 级事件（温度加减/固定、光照倍率、化合物加减、陨石）由 `PatchEventsManager` 在 `OnTimePassed` 里汇总激活事件后应用（`PatchEventsManager.cs:54-94`）。Auto-Evo 读取的是 Patch 当前 `BiomeConditions`，而**环境变化不直接改写 Miche 树**——下一次 `GenerateMiche` 才反映新环境，这符合“每代重新评估”。
自研追问：环境修改是每 tick 直接改数值，还是走“定时效果 + 派生字段”？环境变化如何影响种群参数而不被自动进化“瞬间适应”？

**Q9. 存档怎么保证“读得回、可升级、不存垃圾”以及“不是所有东西都需要存”？**
答：容器是 `.tar.gz`（`save_info` JSON + 二进制 archive + `screenshot.png`，`doc/saving_system.md:202-209`；`TarHelper.cs:9-27`）；二进制由 `DefaultArchiveManager` 注册的类型表 + 每个类的 `IArchivable` 显式写读、独立版本号与 `CanBeReferencedInArchive` 引用映射（`doc/saving_system.md:16-160`；`Miche.cs:72-87`；`CompoundCloudPressure.cs:64-93`）；ECS 世界由 `EntityWorldSerializers` 按 archetype/chunk/entity 写组件并跳过 `UnsavedEntities`，读取时重建实体并把旧实体引用 `(Id,WorldId,Version)` 通过 `OldToNewEntityMapping` 重映射（`EntityWorldSerializers.cs:27-120`）；`Save` 顶层写 `Info`/`GameState`/`SavedProperties`/各阶段/编辑器/回放状态（`Save.cs:254-292`）；旧档兼容既由 `SaveUpgrader` 升级步骤，也由各对象自身的 `version < N` 分支处理（`MicrobeWorldSimulation.cs:135-185`、`Patch.cs:196-250`）；明确不保存的东西：`CompoundBag.usefulCompounds`、`CellProperties.CreatedMembrane/ShapeCreated`、`OrganelleContainer` 的组件缓存、Godot 节点/物理体，加载后由系统重建（`CompoundBag.cs:15-16`；`CellProperties.cs:84-93`；`OrganelleContainer.cs:19-58`；`doc/architecture.md:146-160`）。**注意**：`Save` 只按当前类型写，修改注册表 JSON 后能否读旧档取决于这些兼容分支与 `Check` 对默认值的处理（`SimulationParameters.cs:136-180`）。
自研追问：你的存档是“全量快照 + 版本 + 迁移函数”还是“事件日志重放”？保存“派生缓存”会带来什么麻烦？

**Q10. 对于新玩法，扩展点在哪？哪些硬编码意味着必须改核心？**
答：四类扩展点：(a) **数据表**：`simulation_parameters/*.json` + `SimulationParameters` 注册类型（化合物、酶、生物群系、器官、膜、过程、陨石、阶段数据）与 `SimulationParameters.Check` 校验（`SimulationParameters.cs:109-180`；`OrganelleDefinition.cs:563-700`），改数据不改代码，但新增化合物/过程可能需要改 `Compound` 枚举或 `BioProcess` 解析（`Compound.cs:16-60`）；(b) **世界效果**：实现 `IWorldEffect` 并加入 `GameWorld` 的 `worldEffects` 列表（`IWorldEffect.cs:7-23`；`GameWorld.cs:73-108`），自定义定时操作写 `ITimedWorldOperation` 并在 `GameWorld.WorldTimedEffects` 注册容器；(c) **事件/Mod**：`IModInterface` 的生成/死亡/毒素/场景切换回调（`IModInterface.cs:21-49`）与 `MicrobeEventCallbacks` 组件；(d) **选择压力**：继承 `SelectionPressure`、在 `AutoEvoGlobalCache` 实例化并在 `GenerateMiche` 里挂进树（`AutoEvoGlobalCache.cs:48-109`；`GenerateMiche.cs:95-256`），但**所有压力必须先加进 `AutoEvoGlobalCache`**——不是数据驱动，属于硬编码。硬编码点还包括：系统必须在 `MicrobeWorldSimulation` 构造/Init 时注册（`MicrobeWorldSimulation.cs:207-261`）、新 ECS 组件必须在 `ThriveWorld.cs:39` 的扫描清单中（注释 `TODO: extend this to mod components`）、阶段/编辑器必须继承 `StageBase`/`EditorBase`（`[GodotAbstract]`）、`MainGameState` 枚举只能在末尾追加（`MainGameState.cs:10-51`）。
自研追问：如果“新资源 / 新物种 / 新压力 / 新事件”各要改几个文件？能否把压力与事件也做成 JSON 或脚本？

### 15.1 十问速查表

| 问题 | 一句话答案 | 主锚点 |
|---|---|---|
| Q1 时间/帧 | 固定 1/60 逻辑步 + 可变帧级纯表现 + 后台物理 | `WorldSimulation.cs:36-39`, `183-214`、`340-356`、`Constants.cs:20` |
| Q2 调度 | 属性声明 → 代码生成时间槽与 Barrier → 2 线程门槛 | `MicrobeWorldSimulation.generated.cs:11-199`、`SystemToSchedule.cs:75-140` |
| Q3 结构修改 | 更新中禁止 Create；CommandBuffer + 删除队列；生成系统限额 | `WorldSimulation.cs:374-388`, `447-486`, `822-893`、`711-740` |
| Q4 数据关系 | 物种静态定义 + 双账本（gameplay 与 simulated 人口）+ ExternalEffects | `GameWorld.cs:642-682`、`AutoEvoRun.cs:336-379` |
| Q5 Auto-Evo 运行 | 后台任务、单步 5–20ms、可取消、FullSpeed 并发、编辑器 0.95s 预测 | `AutoEvoRun.cs:449-503`、`587-618`、`668-702` |
| Q6 评分性质 | 硬约束剪枝 → 相对比较 → 多因子相乘 → 权重分层 → 边际递减 → 同源参数 → 可缓存纯函数 | `Miche.cs:226-230`、`SelectionPressure.cs:50-73`、`CompoundCloudPressure.cs:103-179` |
| Q7 突变控制 | 定向策略 + MP 预算 + 递归/变体上限 + 剪枝 + 去重 + 前 K + 人口门槛 | `ModifyExistingSpecies.cs:30`、`254-320`、`361-400` |
| Q8 环境 | 基准+派生字典、按序定时效果、昼夜闭合公式、每代重生成 Miche | `BiomeConditions.cs:16-115`、`GameWorld.cs:73-108`、`DayNightCycle.cs:149-153` |
| Q9 存档 | tar.gz 三件套、显式版本、引用重映射、跳过 transient、加载后重建 | `TarHelper.cs:9-27`、`EntityWorldSerializers.cs:27-120`、`CompoundBag.cs:15-16` |
| Q10 扩展点 | JSON 注册表 / IWorldEffect / IModInterface / SelectionPressure；硬编码点：组件扫描、系统列表、Cache、枚举 | `SimulationParameters.cs:109-180`、`IWorldEffect.cs:7-23`、`ThriveWorld.cs:39` |

### 15.2 自测结论

- Thrive 把“**数据（JSON/常量）— 规则（系统/效果）— 时间（固定步长/每代/百万年）— 表现（Godot 节点）**”四层分得相当清楚；最值得学习的是**把“生态位竞争”建模成可组合的树 + 把“进化”建模成带预算的定向突变**，以及**在架构早期就把‘模拟不能依赖渲染/输入’写进代码生成器与调试守卫**。
- 最应该避免的是：把玩法状态塞进场景节点、把系统顺序交给代码书写顺序、在每帧路径做重计算、把自动进化结果当成确定性的（不可复现会拖累测试与调试）、以及在生态闭环完成前过早铺开后续阶段（双轨 `DummyWorldSimulation`）。
- 对“WorldBox-like 自研生态/进化模拟”的最小可行顺序（[归纳]）：(1) 固定步长 tick + 纯数据世界 + 无渲染可运行；(2) 网格资源/环境 + 生物“需求-行为-繁殖-死亡”闭环；(3) 代际批量评估：环境容量 → 物种适应度 → 种群；(4) 定向突变 + 预算 + 剪枝；(5) 存档与版本；(6) 背景线程与性能基准；(7) 编辑器式玩家干预与预测；(8) 最后才是表现与 UI 加厚。Thrive 的这一顺序并非刻意按此实施，但它的代码依赖关系恰好支持这个自底向上路径（§13 的 20 个文件即按此排列）。
