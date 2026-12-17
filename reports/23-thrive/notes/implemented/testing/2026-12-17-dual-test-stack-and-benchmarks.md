# Agent Note: 双测试栈（xUnit 纯算法 + gdUnit4 引擎内集成）与可无头运行的游戏基准

Status: implemented

## Problem

Thrive 的代码天然分成两种依赖形态：

1. **纯算法与数据工具**（Hex 坐标数学、存档读写、通用容器、CSV/JSON 解析、路径/危险计算等）：没有 Godot 依赖，但需要快速、可重复、能在 CI 上大量运行。
2. **依赖引擎运行时的模拟逻辑**（`ProcessSystem` 代谢、`AutoEvoRun`/`MichePopulation`、云扩散、阶段与编辑器）：依赖 `SimulationParameters` 注册表、Godot 的 `Node`/`Image`/场景树、原生库（Jolt）以及 JSON 数据文件，用普通 `dotnet test` 起不来或起得很别扭。

只用一种测试方式会付出代价：全塞进引擎测试会让 CI 慢到没人愿意跑、本地反馈以分钟计；全用纯单元测试则无法覆盖“组件组合 + 数据表 + 生成流程”中的集成错误（组件字段拆装、器官数据校验、Auto-Evo 对 `SimulationParameters` 的真实依赖）。同时游戏是实时模拟，correctness 之外还必须有性能口径，否则“加了 20 个系统后从 60 FPS 掉到 20 FPS”只能靠玩家投诉发现。

## Decision

### 1) 两种测试框架按依赖划分

- `doc/testing.md:12-21` 明确规定：无需引擎依赖的代码放 XUnit 测试工程（`test/code_tests`，22 个测试文件，按 `Engine/`、`General/`、`MicrobeStage.Tests/`、`MulticellularStage.Tests/`、`MacroscopicStage.Tests/`、`Saving.Tests/`、`Utils/` 分目录，工程 `ThriveTest.csproj`）；需要 Godot/`SimulationParameters`/native 的集成测试放 gdUnit4（`test/*.tests/`，44 个 `.cs` 文件，覆盖 `auto_evo.tests`、`microbe_stage.tests` 等）。
- 有专门的测试模拟器 `test/utils/TestWorldSimulation.cs`（246 行）用于构造轻量世界/测试实体；Auto-Evo 的集成测试位于 `test/auto_evo.tests/`（如 `MichePopulationTests.cs`，369 行），代谢测试位于 `test/microbe_stage.tests/ProcessSystemTests.cs`（65 行）。
- gdUnit4 测试可以标注 `[SceneTree]`/`[TestSuite]`（见 `test/auto_evo.tests/` 内文件），直接跑在引擎场景树上下文里，从而能加载 `SimulationParameters` 与数据文件。

### 2) 性能以可运行基准固化

- 游戏内基准 `MicrobeBenchmark`（`src/benchmark/microbe/MicrobeBenchmark.cs:19-44`）：阶段一 150 个细胞、10 个物种，按 FPS 动态加压，压力测试上限 2500 实体，目标 60 FPS；后续阶段覆盖 AI 战斗与“微生物死亡吞吐”；`BenchmarkBase`（270 行）统一跑基准并记录结果。另有 `CloudBenchmark` 独立测化合物云。
- 不依赖 Godot 的微基准在 `test/code_benchmarks/`（`ComparerBenchmark.cs`、`FrozenDictionaryBenchmark.cs`、`Program.cs`、`run.sh`），不随测试自动运行（`doc/testing.md:23-25`）。
- 文档另给出剖析路径 `doc/profiling.md`（Mono profiler、重编 Godot + gprof），作为基准之外的诊断手段。

### 3) 调试期守卫代替运行时断言

- 默认开启的 `EntityWorldConsistencyChecks.PerUpdateChecksEnabled`（`src/engine/EntityWorldConsistencyChecks.cs:28`）在每个逻辑步检查点调用 `CheckWorldConsistency`（`src/general/base_stage/WorldSimulation.cs:711-740`），把“更新期创建实体”等破坏 ECS 一致性的操作在开发与测试中直接暴露；另有 `GenerateThreadedSystems.UseCheckedComponentAccess`/`DebugGuardComponentWrites` 编译期开关（`src/tools/GenerateThreadedSystems.cs:33`, `55`，当前 `false`）可插入组件读写守卫。
- `SimulationParameters` 的各 `RegistryType.Check`（如 `src/microbe_stage/OrganelleDefinition.cs:563-700`）在启动时校验数据表完整性，使 JSON 改动错误能在测试加载阶段暴露。

## Alternatives considered

- **只用 gdUnit4 一套框架** — 最强理由是所有测试都接近真实运行时、无“测不到集成”的担忧；但每个测试都要起引擎场景树、加载 1MB+ 的 JSON 注册表，本地与 CI 反馈都慢，且纯工具类测试被迫承担引擎生命周期风险，因此按依赖拆成两套。
- **只用 XUnit，把引擎对象都 mock 掉** — 最快，但 `ProcessSystem`/`MichePopulation`/`CompoundCloudPlane` 的依赖面大（`SimulationParameters.Instance`、Godot `Image`/`Node`、native 物理），mock 维护成本高于收益，且测不到真实数据表约束。
- **不做基准，只靠人工试玩观察帧率** — 零成本；但性能回退会被归因为“玩家机器差”而忽略，且没有可比较的“60 FPS 下多少细胞”目标，因此保留可运行基准代码（基准本身不强制接入 CI，这是已知缺口）。
- **在游戏启动时做全局 `Debug.Assert` 替代守卫系统** — 断言在 Release 下被剥除，且难以表达“哪些系统在运行时被允许写哪些组件”这种跨系统契约，因此用可选开启的守卫系统。

## Consequences

- **收益**：纯算法测试毫秒级反馈、可进快速 CI；集成测试拥有真实 `SimulationParameters` 与引擎环境，能发现数据校验、组件装配、Auto-Evo 依赖等集成错误；基准提供了可回归的性能目标（150 细胞/10 物种、2500 上限、60 FPS）；`TestWorldSimulation` 让“跑几十 tick 后还剩多少实体/人口”这类断言可写。
- **代价与已知上限**：
  - 两套框架、两套运行方式（`dotnet test` vs 引擎内运行器），新人需要知道“什么测放哪”；当前没有强制把 gdUnit4 测试作为提交门禁的证据（任务约束下未运行）。
  - Auto-Evo 不保证确定性（`src/auto-evo/AutoEvoRun.cs:57-60`），集成断言只能写成存在性/范围而非精确值，回归检测能力被削弱。
  - `test/code_benchmarks` 不随测试自动跑；游戏基准需要启动引擎/场景。
  - 何时重访：若核心模拟被抽取为无引擎依赖的库，可把更多 Auto-Evo/代谢测试迁到 XUnit；若 CI 能稳定跑无头引擎，应把 gdUnit4 测试纳入门禁并记录耗时。

## Verification

- 文档依据：`doc/testing.md:12-21`（划分理由）、`23-25`（微基准不随测试运行）、`doc/profiling.md`。
- 目录与文件：`test/code_tests/`（`ThriveTest.csproj`、22 个测试文件）、`test/*.tests/`（44 个 `.cs`）、`test/utils/TestWorldSimulation.cs`、`test/auto_evo.tests/MichePopulationTests.cs`、`test/microbe_stage.tests/ProcessSystemTests.cs`、`test/code_benchmarks/`。
- 基准：`src/benchmark/microbe/MicrobeBenchmark.cs:19-44`、`src/benchmark/BenchmarkBase.cs`。
- 数据校验与守卫：`simulation_parameters/SimulationParameters.cs:136-180`、`src/microbe_stage/OrganelleDefinition.cs:563-700`、`src/general/base_stage/WorldSimulation.cs:711-740`、`src/engine/EntityWorldConsistencyChecks.cs:28`。
