# 24-alien 深度调研报告：ALIEN（Artificial Life Environment）

## 0. 元信息与仓库速览

- 项目：ALIEN — Artificial Life Environment；来源 `https://github.com/chrxh/alien`；本地路径 `repos/24-alien`；commit `e3b95be987afcb55eebcf9e06156f2adf1a7d92e`（2026-12-16，`Fix out of range write in sensor kernel`）。仓库为浅克隆，`git log` 只有 1 条，无法据提交历史评估活跃度，只能以 `RELEASE-NOTES.md` 和版本号辅助判断。
- 版本与状态：`source/Base/Resources.cpp:30` 定义 `ProgramVersion = "5.0.0-beta.10"`；`RELEASE-NOTES.md` 顶部记录 5.0.0-beta.10 于 2026-12-14，紧接着是 beta.9、beta.8、beta.0（2026-11-07），再往前是 4.12.x 与更早版本，更新节奏非常紧凑。项目处于**活跃开发中的 5.0 大版本 beta 阶段**，不是归档或半成品教学代码。
- 许可证：BSD 3-Clause（`LICENSE`，Copyright (c) 2023, Christian Heinemann）。
- 规模：仓库共 1051 个文件（不含 `external/vcpkg` 未拉取的子模块），约 14MB。`source/` 下 C++/CUDA 源码（`.h/.cpp/.cu/.cuh`）共 894 个文件、约 163,688 行；另有 81 个 GLSL 着色器头文件（`source/Rendering/Impl/Shaders/`）、`resources/docs/` 下 24 篇约 3,213 行的内置文档、`source/Server/main.py` 约 1,977 行的 Python FastAPI 服务端。
- 模块行数分布（自统计）：Engine 212 文件/58,797 行，Gui 244/42,063，Data 74/19,024，Rendering 117/14,642，McpTools 50/9,055，Persister 72/9,019，Base 59/4,682，Network 28/3,104，Video 14/1,412，Apps 16/1,239，ConsoleUi 8/651。测试目录 103 个 `.cpp`，其中 `source/Engine/Impl/Tests/` 约 659 个 `TEST/TEST_F`（`AGENTS.md` 注明 `EngineTests.exe` 需 GPU、约 150 秒）。
- 技术栈：C++23 + CUDA（经兼容层 `USE_HIP` 可编译为 HIP/ROCm 与 SCALE），CMake + vcpkg 清单模式；渲染为 Vulkan 1.3 + GLSL（含可选硬件光追），UI 为 Dear ImGui + ImPlot；序列化用 cereal + zstd；网络与工具用 Boost、cpp-httplib、OpenSSL、CLI11、MD4C 等（`vcpkg.json`、`README.md` 依赖节）。
- 一句话定位：一个**全 GPU 的 2D 粒子人工生命模拟器**——世界上一切由粒子（Object）组成，可被键合成弹性固体、流体或带 15 种细胞类型（C派）的“细胞”；每个细胞跑一个小神经网络，细胞网组成生物，生物按基因组由构造器细胞逐个细胞搭建后代，突变开启后无适应度函数、靠能量与空间竞争自然选择，数万到数十万对象、数百万粒子规模可实时演化（`README.md`、`resources/docs/getting-started.md:35`）。

> 来源说明：以上“百万粒子实时”是项目自述定位，本报告后续只把能从源码/内置文档核对的数字（世界对象数、TPS 量级等）当结论。

---

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

ALIEN 要回答的不是“做一个游戏”，而是“**无适应度函数的开放式演化需要什么条件**”：能量守恒且循环、软体物理涌现出运动与捕食、基因组可进化、参数在空间上分层（layers）制造多样生境（`README.md:55-60`、`resources/docs/evolution.md:91-120`）。工程上它选择了一条极少见的路线：**模拟内核全部写成 CUDA，CPU 只负责控制面与数据格式转换**；渲染端用 Vulkan，二者通过“共享显存句柄”零拷贝或回退到主机内存中转（`source/Engine/Impl/SimulationCudaFacade.cu:152-181`、`source/Rendering/Impl/VulkanContext.cpp:847`）。

目标可归纳为四条：

1. **数据并行最大化的粒子物理**：所有对象统一为一个约 500 字节的 `Object`（`source/Engine/Impl/Kernels/Entities.cuh:664`，注释见 `:831`），用 SPH 式核函数、Verlet 积分和显式弹簧连接实现软体、流体、附着与断裂。
2. **可进化的“数字生物”**：基因组 `Genome`→`Gene`→`Node`（`source/Engine/Impl/Kernels/Genome.cuh:312-338,482-496`），Node 即一个细胞的蓝图；构造器细胞按形状生成器逐 node 造细胞，子代继承并变异基因组。
3. **能量守恒与生态闭环**：可用能/原料能两级能量、能量粒子、自由细胞、外能池、辐射源与回流的闭环（`source/Engine/Impl/Kernels/EnergyProcessor.cuh:260-394,417-522`）。
4. **可交互与可工具化**：编辑器、基因组编辑器实时预览、统计窗口、浏览器/云端、内置 MCP 服务器让 AI 代理直接建世界和跑实验（`README.md:64-89`，`source/McpTools/Impl/` 76 个工具定义）。

### 1.2 顶层模块图与目录职责

```
                 ┌──────────────────────────── Apps ─────────────────────────────┐
                 │ source/Apps/Alien (GUI 组合根)   source/Apps/Alien-cli (无窗口) │
                 └───────┬───────────────┬──────────────┬───────────────┬────────┘
                         │               │              │               │
                   ┌─────▼─────┐   ┌─────▼─────┐  ┌─────▼──────┐  ┌─────▼──────┐
                   │  Gui      │   │ McpTools  │  │ Persister  │  │ Rendering  │
                   │ ImGui UI  │   │ 76 工具   │  │ 线程/存档  │  │ Vulkan 1.3 │
                   └─────┬─────┘   └─────┬─────┘  └─────┬──────┘  └─────┬──────┘
                         │               │              │               │
            ┌────────────▼───────────────▼──────────────▼───────────────▼───────────┐
            │                           Interface 层（抽象 API）                    │
            │ Engine/Interface  Rendering/Interface  Persister/Interface  Gui/Interface│
            └────────────┬──────────────────┬──────────────────────────────────────┘
                         │                  │  GeometryBuffers（可共享显存句柄）
            ┌────────────▼───────────┐      │
            │ Engine/Impl            │◄─────┘
            │ SimulationFacadeImpl   │  —— 单独 GPU 工作线程 EngineWorker
            │ SimulationCudaFacade   │  —— 持有 SimulationData(主/预览)、几何缓冲、统计
            │ Kernels/*.cu|cuh       │  —— CUDA Graphs 捕获的一整个 timestep
            └────────────┬───────────┘
                         │ 使用
            ┌────────────▼───────────┐      ┌────────────────────────────────────┐
            │ Data (Descs/Genome/参数/│      │ Base (日志/资源/数学/ID/随机数/Profiler)│
            │ 统计历史/基因组图 CPU 版)│      └────────────────────────────────────┘
            └────────────────────────┘
   Network (HTTP/MCP 协议) · Server (Python FastAPI 云后端) · Video (相机路径/录屏) · ConsoleUi
```

目录职责要点（`AGENTS.md` 的 Layout 与 `source/` 实际结构一致）：

| 目录 | 职责 | 代表文件 |
| --- | --- | --- |
| `source/Engine/Interface` | 无 CUDA 依赖的抽象 API 与数据结构 | `SimulationFacade.h`、`GeometryBuffers.h`、`StatisticsEntry.h` |
| `source/Engine/Impl` | CUDA 引擎实现，含 `Kernels/` 约 40 个 `.cuh` 处理器与 10 个 `.cu` 内核文件 | `SimulationCudaFacade.cu`、`SimulationKernelsService.cu`、`Kernels/Entities.cuh` |
| `source/Data` | 纯 CPU 的“描述对象”`*Desc`、基因组、模拟参数、统计历史、校对/编辑服务 | `Descs.h`、`GenomeDesc.h`、`SimulationParameters.h`、`StatisticsService` 配套结构 |
| `source/Gui` | Dear ImGui 界面，不含图形 API 代码 | `AlienGui.cpp`（3,976 行）、`GenomeEditorWidget.*`、`StatisticsWindow.*` |
| `source/Rendering` | Vulkan 渲染管线、光追、纹理与几何缓冲 | `VulkanContext.cpp`、`SimulationRenderer.cpp`、`VulkanGeometryBuffers.*` |
| `source/Persister` | 持久化请求队列与工作线程、cereal/zstd 序列化、本地库与云端下载 | `SerializerService.cpp`（2,884 行）、`PersisterWorker.cpp` |
| `source/McpTools` | 面向 AI 代理的工具集与执行器 | `Mcp*Tools.cpp`、`McpToolExecutor.*` |
| `source/Network` | HTTP 客户端、MCP JSON-RPC 服务与协议、资源树 | `McpServer.*`、`NetworkService.*` |
| `source/Video`、`ConsoleUi`、`Server` | 录屏与相机路径；CLI 控制台控件；Python 云端后端 | `VideoWriter.*`、`main.py` |

### 1.3 分层边界与“描述/传输/内核”三层数据模型

ALIEN 最有辨识度的架构决策是**同一份模拟数据有三种表示，严格分层**：

1. **`*Desc`（CPU 权威描述，`source/Data/Descs.h`）**：`ContentDesc`/`ObjectDesc`/`EnergyDesc`/`CreatureDesc`/`GenomeDesc`/`SpawningPointDesc`，带稳定 `id`、默认值比较与序列化（`Descs.h:19-60`、`SerializerService.cpp:1928-1970`）。存档、剪贴板、编辑器、MCP 工具都操作 Desc。
2. **`*TO`（Transfer Object，主机↔设备传输格式，`source/Engine/Impl/Kernels/TOs.cuh`）**：扁平数组 + 堆字节块（`TOs` 的 `objects/energyParticles/genomes/genes/nodes/creatures/spawningPoints/heap` 及各 `num*` 指针，`TOs.cuh:545-561`），连接以索引表示，读回后再由 `cudaResolveConnections` 解析（`DataAccessKernels.cu:1022`）。
3. **设备内表示（`SimulationData`，`source/Engine/Impl/Kernels/SimulationData.cuh:19-67`）**：`Entities`（`Array<Object*>`、`Array<Energy*>`、`Array<SpawningPoint*>` + `Heap`）、空间网格、常量内存参数、临时进程内存、CUDA 随机数生成器与统计对象。

转换由 CPU 侧 `DescConverterService`（1,791 行，`source/Engine/Impl/DescConverterService.cpp`）与 GPU 侧 `DataAccessKernels.cu`/`EntityFactory.cuh` 双向完成；`EngineWorker` 是唯一入口（`source/Engine/Impl/EngineWorker.cpp:90-101,136-161`）。这种“ID 稳定的描述层 + 可丢弃的设备层”让**编辑器改名/改颜色/改神经网络、存档、AI 工具调用**不必碰内核内部，同时内核可以自由地重排内存（GC 压缩后 ID 不变）。

### 1.4 一次典型运行的数据流/控制流

- 启动：`Apps/Alien/Main.cpp:48-66` 注册五个 Facade 实现（Simulation、Persister、McpTools、Rendering、Gui），调用 `_GuiFacade::setup()` 后进入 `runMainLoop()`。
- 建世界：`MainLoopController::setupSimulation` 读入 `SimulationDesc`，通过 `Persister` 的 `TaskProcessor` 后台线程反序列化后，调 `_SimulationFacadeImpl::newSimulation`（`source/Engine/Impl/SimulationFacadeImpl.cpp:24-44`）——它 `new std::thread(&EngineWorker::runThreadLoop, &_worker)`，GPU 线程就此常驻。
- 每 tick：GPU 工作线程循环（`EngineWorker.cpp:399-433`）在未被 UI 占用（`_accessState == 0`）且模拟运行时，调用 `_simulationCudaFacade->calcTimesteps(1, false)` → `calcTimestepsInternal`（`SimulationCudaFacade.cu:928-969`）→ `SimulationKernelsService::calcTimestep`（`SimulationKernelsService.cu:198-233`）→ 命中缓存则 `cudaGraphLaunch`，随后同步、GC 清理、每 10 步统计与扩容检查。
- 渲染：UI 主线程按帧调用 `tryCopyBuffersFromCudaToRenderer`（`EngineWorker.cpp:60-68`、`SimulationCudaFacade.cu:152-181`），执行几何提取内核把可见区域写进 `GeometryBuffers`，再交给 Vulkan 管线绘制（光栅或光追）。
- 交互：鼠标力 `applyForce_async` 先入队（`EngineWorker.cpp:321-325`），由 GPU 线程在 `processJobs()` 中消费（`:611-625`）；编辑操作则通过 `EngineWorkerGuard` 握手抢占 GPU 线程（`:687-718`）。
- 存档：每 10 tick（`EvolutionStatisticsUpdateInterval = 10`，`SimulationCudaFacade.cu:63,961-964`）更新统计；保存时 UI 通过 `Persister` 请求工作线程，从 Facade 取 Desc 并压缩写盘。

### 1.5 全模块覆盖表

| 顶层模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
| --- | --- | --- | --- | --- | --- |
| `source/Apps/Alien` | GUI 组合根 | `Main.cpp` | 全文（短） | 注入 5 个 Facade Impl；`--no-interop`、`-d` 开关；`_GuiFacade::setup/runMainLoop/shutdown` | 组合根 + 接口定位模式 |
| `source/Apps/Alien-cli` | 无窗口 CLI / MCP / 云上传 | `Main.cpp`、`SimulationRunner.cpp`、`CommandLineParser.cpp` | 全文（`SimulationRunner` 头部 1-145） | 自适应分块步进（100ms 目标、4× 上限）；`--mcp`、`-t`、`--upload-*` | 长跑基准与云实验的批处理技巧 |
| `source/Base` | 通用工具：日志、资源、数学、ID、随机、Profiler、HTTP 无关工具 | `Resources.cpp`、`VersionParserService.cpp`、`KernelProfiler.*`、`KernelTracer.*`、`ZstdStream` 不在此 | 部分 | 版本串解析与 outdated 判定；`ProgramVersion` 单点；profiler 在 debug 下工作 | 版本闸门 + 逐核 profiling 的思路 |
| `source/ConsoleUi` | CLI 控制台控件与实时输出 | `ConsoleSimulationPanel.*`、`ConsoleLiveOutput.*` | 检索级 | 面板/纯文本双输出，`fitsIntoConsole()` | 无界面长跑状态显示 |
| `source/Data` | CPU 描述对象、基因组、参数、规格、统计历史、编辑/校验服务 | `Descs.h`、`SimulationParameters.h`、`Genome.cuh` 对应 `GenomeDesc.h`、`ShapeGenerator.h`、`NeuralNetWeight.h`、`CreatorService.h`、`StatisticsHistory.h`、`DataPointCollection.h`、`CpuGeneGraphProcessor.*` | 核心结构全文/分段；其余检索级 | 纯值 `*Desc`；模板化参数（Base/Layer/Source × Color 向量/矩阵）；8 种构造形状；CPU 侧基因图与 GPU 版一致性测试 | 描述层与 UI 规格同源；参数分层模型 |
| `source/Engine/Interface` | 无 CUDA 抽象：Facade、几何缓冲、统计结构、时间控制 | `SimulationFacade.h`、`GeometryBuffers.h`、`StatisticsEntry.h`、`TemporalControlService.*`、`KernelLaunchSettings.h`、`ArraySizesForGpuEntities.h`、`InspectedEntityIds.h` | 精读 | 接口隔离；`SharedGeometryMemory` 契约；`MaxInspectedObjects=20`；上一步快照队列 | 可替换渲染/引擎实现的边界 |
| `source/Engine/Impl` | CUDA 引擎实现：数据、调度、内核、服务、GC、统计、测试 | 见 §13 清单（约 40 个 `.cuh` + 10 个 `.cu` + 服务容器） | **大量全文精读**（≥28 个文件全文，见 READING_LOG） | 指针数组+堆+GC；CUDA Graph 按 `timestepMod3/executeCellFunction/hasLayers/rigidity/numBlocks` 缓存；约 50 内核/tick；6 tick 细胞功能段；warp/block/thread 三种划分 | 本项目最核心的可迁移资产 |
| `source/Gui` | Dear ImGui 界面（无图形 API 代码） | `GuiFacadeImpl.*`、`MainLoopController.*`、`AlienGui.cpp`、`PreviewWidget.cpp`、`StatisticsWindow.cpp`、`CreatorController.*`、`EditorController.*`、`GenomeEditorWidget.*`、`NeuralNetEditorWidget.cpp` | 部分精读（`MainLoopController`、`PreviewWidget`、`Creator/EditorController` 接口、`StatisticsWindow` 结构） | 程序状态机；预览世界复用模拟内核；统计/基因组/检查窗口 | 编辑器内“真模拟预览”工作流 |
| `source/McpTools` | 面向 AI 代理的 76 个工具 | `McpToolsFacadeImpl.cpp`、`McpToolExecutor.cpp`、`Mcp*Tools.cpp`（15 个文件） | 核心全文；工具表统计 | 工具分 6 组；在主线程任务队列中执行、50ms 轮询 future；命令日志最多 1000 条 | 给模拟器装“可控 MCP 工具面”的范式 |
| `source/Network` | HTTP 客户端、MCP JSON-RPC 服务、资源树/校验 | `McpServer.h/.cpp`、`NetworkService.*`、`McpJson.*`、`McpSchema.*` | `McpServer` 全文精读 | `POST /mcp`、127.0.0.1、Origin 白名单、协议版本协商、`listTools/callTool` | 本地回环服务的安全小细节 |
| `source/Persister` | 持久化工作线程、序列化、本地库、下载缓存 | `PersisterWorker.cpp`、`SerializerService.cpp`、`ZstdStream.h`、`LocalLibraryService.*`、`TaskProcessor.*` | `PersisterWorker` 全文；`SerializerService` 分段；`ZstdStream` 头部 | 单请求队列 + 条件变量；zstd(13, 多线程) + cereal 便携二进制 + 版本串；`.genome` 复用 ContentDesc；下载缓存 | 存档格式与异步 IO 设计 |
| `source/Rendering` | Vulkan 1.3 渲染、光栅/光追、纹理、图片导出 | `VulkanContext.cpp`、`VulkanGeometryBuffers.cpp`、`SimulationRenderer.cpp`、`RenderGraph.cpp`、`RenderSteps.cpp`、`RayTracing*`、`Shaders/*`（81 个） | 分段精读（上下文/缓冲/渲染器/渲染图核心） | 外部内存导出导入；光栅 20+ pass；可选 KHR 光追 + 阴影网格；16 帧抖动出图 | 与模拟解耦的“可见区几何缓冲”契约 |
| `source/Server` | 云端 FastAPI 后端 | `main.py`（1,977 行）、`tests/` | 头部与路由级 | SQLAlchemy 模型（User/Resource/Like/ActiveSimulatorCount）；活跃模拟器上报与交接文件 | 仅作云功能参考，与模拟内核无关 |
| `source/Video` | 相机路径与录屏 | `CameraPath.*`、`RecordingSchedule.*`、`SmoothCurve.*`、`VideoWriter.*` | 未读（仅文件名） | 路径点、平滑曲线、定时录屏 | 低优先级 |
| `external/` | 第三方（字体、ImFileDialog、WinReg、cpp-httplib、cuda/hip 兼容头、imgui_impl_vulkan；vcpkg 子模块未拉取） | — | 未读 | 依赖代码 | 无 |
| `installer/`、`resources/`、`workspace/`（不在仓库） | Inno Setup 安装包；运行时资源（文档、图片、CA 证书） | `installer/*.iss`、`resources/docs/*.md`（24 篇） | 文档检索+重点章节精读 | 内置 Markdown 文档与 `contents.md` 目录 | 游戏内文档系统 |

---

## 2. 核心模拟循环与时间调度

### 2.1 单线程驱动 + 单步 GPU 图

- **唯一的 GPU 模拟线程**：`EngineWorker::runThreadLoop`（`EngineWorker.cpp:399-433`）是一段带异常捕获的 `while (!_isShutdown)` 循环：能跑就跑一 tick、测速、限速，然后处理异步作业。没有多流、多 GPU 或多模拟实例并行（`SimulationFacadeImpl::newSimulation` 每次新建一个 `std::thread`，见 `:36`）。
- **一键协同**：UI 线程与 GPU 线程通过 `_accessState`（0=线程自有，1=请求，2=已让出）自旋握手，`EngineWorkerGuard` 构造时置 1 并等待变为 2（最长 500ms 用于渲染拷贝，其余 7 秒超时抛 `GPU worker thread is not reachable`，`EngineWorker.cpp:687-712`）。渲染每帧都要拿一次 guard（`:62`），因此模拟与渲染天然时间片交替。
- **固定步长**：参数 `timestepSize = 1.0f`（`SimulationParameters.h:87`），所有物理更新用 Verlet 位置/速度两步；`timestep` 是设备端 `uint64_t*`，由最后一个内核 `cudaNextTimestep_incTimestep` 自增（`SimulationKernels.cu:340-343`），CPU 侧镜像 `++_simulationTimestep`（`SimulationCudaFacade.cu:941-944`）。**没有可变 dt**，也没有插值。

### 2.2 一个 timestep 内的阶段顺序

`SimulationKernelsService::launchTimestepKernels`（`SimulationKernelsService.cu:83-174`）把约 50 次内核启动按固定顺序编排；关键顺序与原因：

| 顺序 | 内核（`SimulationKernels.cu` 行号） | 作用 | 为什么在此 |
| --- | --- | --- | --- |
| 1 | `prepare`（20） | 重置网格、进程内存并划分临时容量（见 2.3） | 新一帧从头开始 |
| 2 | `physics_init`（49） | 清理对象链接、统计辐射源 | 网格重建前 |
| 3 | `physics_fillGrids`（55） | 建 `ObjectGrid`/`SolidGrid`、按概率辐射、清密度网格 | 后面所有邻居查询依赖网格 |
| 4 | `physics_calcFluidForces`（62） | SPH 压力/粘性/密度、重叠修正、融合，并填密度网格与能量粒子网格 | 用上一帧密度（显式） |
| 5 | `physics_calcFluidBoundaryForces`（71） | 流体与固壁的对称斥力 | 位置已被重叠修正轻推 |
| 6 | （可选）`cudaApplyForceFields`（`ForceFieldKernels.cu:80`） | 层力场（径向/向心/线性/Perlin 噪声） | 有层时才发 |
| 7 | `physics_applyForces`（76） | 超力阈值撕裂连接、加速度截断、速度截断、速度 Verlet | 汇总外力 |
| 8 | `physics_moveEnergyParticlesNearSolids`（84） | 仅对靠近固体的能量粒子做扫掠碰撞反弹 | 复用上一步的 `energyParticlesNearSolids` |
| 9 | `physics_calcConnectionForces`（97，位置更新前） | 弹簧力（`tearOverstretchedConnections=false`） | 第一次力计算 |
| 10 | `physics_verletPositionUpdate`（89） | 位置更新、高能粒子分裂、spawning point 移动 | |
| 11 | `physics_calcConnectionForces`（位置更新后，true） | 第二次力计算并**撕裂超距连接** | 用新位置计算，再更新速度 |
| 12 | `physics_verletVelocityUpdate`（102） | 速度 Verlet | |
| 13 | `energyFlow`（117） | 相连细胞间可用能/原料能流动；辐射源从外能池注能 | 每 tick 一次 |
| 14 | `cellState_substep1/2`（128/134） | 老化、状态迁移、头部信息传播 | 每 tick 一次 |
| 15 | **（每 6 tick）细胞功能大段** | 见下 | `TIMESTEPS_PER_CELL_FUNCTION = 6`（`EngineConstants.h:21`） |
| 16 | `physics_applyInnerFriction`（303，每 3 tick） | 细胞间内摩擦 | `timestepMod3 == 0` |
| 17 | `physics_applyFriction`（308） | 外力摩擦 + 细胞/自由细胞衰亡判定 | 每 tick |
| 18 | 刚性簇（`cudaInitClusterData`…`cudaApplyClusterData`，仅每 3 tick 且层参数 `rigidity != 0`） | 对固体做 3 次最小标签传播求连通簇、累积质心/角动量、整体施加刚体补偿（`ClusterProcessor.cuh`、`SimulationKernelsService.cu:156-165`） | 可选成本 |
| 19 | `structuralOperations_substep1..5`（314-338） | 增删连接、删除对象（释放为能量粒子）、能量粒子转自由细胞 | 最后统一提交结构变更 |
| 20 | `incTimestep`（340） | 设备端时间戳 +1 | |

**分频更新**：`executeCellFunction = timestep % TIMESTEPS_PER_CELL_FUNCTION == 0`（`SimulationKernelsService.cu:76`）；`timestepMod3` 控制角力、内摩擦、刚性簇（`:90-92`）；`CELL_UPDATE_INTERVAL = 100`（`EngineConstants.h:30`）驱动头部更新与构造确认（`CellProcessor.cuh:180,225,236`）；统计每 10 tick（`SimulationCudaFacade.cu:961`）；spawning point 基因组采样默认每 10,000 tick（`spawningPointGenomeUptakeInterval = 10000`，`SimulationParameters.h:130`，`SimulationCudaFacade.cu:484-493`）。细胞功能段内部顺序（`SimulationKernelsService.cu:122-149`）为：信号计算 → 信号写回 → 收集各类型操作 → generator → 处理种子 → **构造器变异** → spawning point 造种 → 基因图清理 → 构造细胞 → 统计能量需求 → 分配外能 → injector → **sensor（必须早于 attacker）** → attacker → depot → muscle → reconnector → detonator → digestor → memory → communicator → void。源码注释明确写 `// Sensor must run before attackers`（`:139`），因为攻击者要靠传感器写下的 `Creature::detectedBy` 白名单。

### 2.3 每个 timestep 的“重置型临时分配”

`cudaNextTimestep_prepare`（`SimulationKernels.cu:20-47`）一次性把 `processMemory` 重置并切分：

- `maxStructureOperations = 1000 + objects.getNumEntries() / 2`，`maxCellTypeOperations = objects.getNumEntries()`（`:27-28`）——结构操作与各细胞类型操作队列容量按对象数启发式给定；
- 每个细胞类型各一个 `UnmanagedArray<CellTypeOperation>`（共 `CellType_Count = 14` 个，`Constants`/`CellTypeConstants.h:46-63`），外加 `mutatedGenomes` 与 `energyParticlesNearSolids`；
- 清零 10 种颜色的构造器能量需求计数与外能流入限额，`externalEnergy` 从常量内存载入设备副本；最后 `saveNumEntries()` 记录本 tick 的 `NumOrigEntries`（GC 指针压缩的“有效集合”基准，见 6.5）。

`processMemory` 容量在扩容时按启发式估算：`(sizeof(StructuralOperation) + sizeof(CellTypeOperation)*CellType_Count + sizeof(Genome*) + 200) * (objects容量 + 1000) + sizeof(int)*energies容量 + 32`（`SimulationData.cu:135-138`）。

### 2.4 CUDA Graphs 缓存：按“形状”复用一整步

`SimulationKernelsService::calcTimestep`（`SimulationKernelsService.cu:198-233`）不用逐内核启动，而是首次捕获整条内核序列为 `cudaGraphExec_t`，按配置键缓存（`SimulationKernelsService.cuh:14-24`）：

```cpp
struct CudaGraphConfig {
    int timestepMod3;          // 每 3 步变化的 kernel 开关
    bool executeCellFunction;  // 是否执行细胞功能段
    bool hasLayers;            // 是否有层 -> 是否跑力场
    bool rigidityEnabled;
    int numBlocks;
    bool operator==(CudaGraphConfig const&) const = default;
    auto operator<=>(CudaGraphConfig const&) const = default;
};
```

- 运行时只做 `map.find` → 命中则 `cudaGraphLaunch(graphExec, _stream)`（`:225`）；未命中才 `cudaStreamBeginCapture`/`EndCapture`/`cudaGraphInstantiate`（`:176-196`）。键的数量上限很小（3 × 2 × 2 × 2 × 1），基本第一次跑过就全命中。
- 由于 `timestep % 3` 与 `% 6` 的相位被纳入键，一个完整周期最多捕获 6 个图，之后稳态零捕获成本。
- **GC 不在图里**：`cleanupAfterTimestep` 在图启动并 `cudaStreamSynchronize` 之后单独以默认流发射（`:228-232`），因为它含“堆使用率 > 50% 才压缩”的运行时分支（见 6.5）。
- **调试模式旁路图**：`GlobalSettings::isDebugMode()` 时直接逐个 `launchKernel`，并在每次启动后同步并记录 `KernelProfiler`/`KernelTracer`（`KernelLauncher.cuh:29-47`、`SimulationKernelsService.cu:209-212`）。
- 参数变化时销毁并清空缓存，并额外发起 `cudaResetDensity`（`SimulationKernelsService.cu:421-438`）——密度是跨帧状态，必须重置。
- 预览世界有独立的一套 `_previewGraphCache` 与 `CudaGraphPreviewConfig`（`:235-355`），键多一个 `detailSimulation`；非细节模式只跑物理 + 构造器，细节模式才跑信号/肌肉/void（`:280-287,325-339`）。

### 2.5 暂停、倍速、TPS 限制与“同步渲染”

- **运行/暂停**：`EngineWorker::_isSimulationRunning` 原子变量（`EngineWorker.cpp:443-452`），循环里仅在该标志为真时跑 tick。
- **TPS 上限/减速**：`_tpsRestriction`（0 表示不限）；`slowdownTPS()` 计算本 tick 耗时与目标 `1e6/tps` 的差，超出时在 `waitAndAllowAccess` 中自旋等待 **同时持续响应 UI 的访问请求**（`EngineWorker.cpp:667-685,637-645`）——限速期间界面仍然流畅。`measureTPS()` 每 200ms 统计一次（`:647-665`）。
- **“与渲染同步”**：设置 `_syncSimulationWithRendering` 后，工作线程不再自主跑 tick，而是在每次渲染拷贝时同步推进 `_syncSimulationWithRenderingRatio`（默认 2）个 tick（`EngineWorker.cpp:409-412,627-635`，`EngineWorker.h:156-157`），此时 `_syncSimulationWithRenderingIfDesired` 在主循环里限速。这是为了让“慢动作/录制”时模拟与画面锁步。
- **快进**：`calcTimesteps(n)` 在一个 guard 内连续跑 n 步并 `syncAndCheck`（`SimulationCudaFacade.cu:928-969`）；CLI 的 `-t` 步数即走此路径（`resources/docs/files.md`）。
- **单步与回溯**：`TemporalControlService` 维护 `std::deque<Snapshot>` 保存最近 `MaxNumPreviousTimesteps = 20` 步的完整 `ContentDesc + 参数 + 时间戳`（`source/Engine/Interface/TemporalControlService.h:17,30-37`），每次单步前先 `createSnapshot()`（`TemporalControlService.cpp:9-17`）。**注意代价**：每步都整世界深拷贝一份 Desc，仅适合暂停时逐步调试，不是运行时功能；另有单独的 `Flashback` 快照。

---

## 3. 世界生成与环境模拟

### 3.1 没有“程序化地图生成”

与 WorldBox 式的噪声大陆/生物群系/文明不同，ALIEN **没有地形生成管线**：新世界默认空（`Simulation > New` 创建空世界，`resources/docs/files.md`），物质由用户用创作工具画出来、由图片转换而来，或打开预置 `.sim`（如 `Evolution/Presets/Hanging Garden/Base` 157K 对象、`Matrix/Base` 39K、`Vortices/Base` 259K，`resources/docs/watch-a-world.md` 中的对象数表）。所谓“环境”由四件事构成：**参数层（layers）**、**力场**、**辐射源/外能池**、**能量粒子与自由细胞**。

### 3.2 世界几何：环形（环面）世界

`WorldGeometry`（`source/Engine/Impl/Kernels/WorldGeometry.cuh:6-82`）：位置按世界尺寸取模，方向用**最小镜像约定** `wrapDisplacement(disp,size,invSize) = fmaf(-size, rintf(disp*invSize), disp)`（`:77`），所有距离/方向都经 `correctPosition`/`correctDirection`。世界是一个无边界环面，`getMaxRadius = min(x,y)/4` 用于限制参数。边界渲染通过“把对象复制到以视图为中心的周期副本”实现（`GeometryKernelsService.cu:30-42`）。

### 3.3 参数分层（Layers）与辐射源（Sources）

`SimulationParameters`（`source/Data/SimulationParameters.h:16-213`）是一个巨大的、带模板包装的纯值结构，通过 `__constant__` 常量内存整体下发给所有内核（`source/Engine/Impl/Kernels/ConstantMemory.cu:3`）。分为 5 类包装（`SimulationParametersTypes.h`）：

- `BaseParameter<T>`：全局单值；
- `BaseLayerParameter<T>` / `LayerParameter<T>`：基值 + 最多 `MAX_LAYERS = 20` 个层的值（`EngineConstants.h:23`）；
- `SourceParameter<T>`：最多 `MAX_SOURCES = 40` 个辐射源各自取值（`EngineConstants.h:24`）；
- 颜色维度：`ColorVector<T>`（10 色，`MAX_COLORS = 10`）与 `ColorMatrix<T>`（10×10，如食物链矩阵）。

层是**空间上平滑混合的参数场**：`ParameterCalculator::calcParameter` 对每个启用的层算权重并与基值加权混合（`ParameterCalculator.cuh:40-52`）；权重：圆形层在 `coreRadius` 内为 `1 - opacity`，向外按 `fadeoutRadius+1` 线性升到 1；矩形层按到矩形距离同理（`:156-180`）；`getFirstMatchingLayerOrBase` 用于离散规则（如颜色转换规则）——取第一个完全覆盖该点的层（`:114-129`）。**摩擦、最小细胞能量、死亡概率、辐射吸收、攻击者强度/能耗/半径/食物链矩阵、传感器半径、肌肉加速度、颜色转换规则、刚度**等几十个参数都可以“按地点不同”。力场也挂在层上（`ForceField_None/Radial/Central/Linear/PerlinNoise`，`ForceFieldKernels.cu:21-78`），其中 Perlin 噪声场带时间演化（`perlinNoise(sx,sy,seed)` 在 `tIndex` 与 `tIndex+1` 间插值，`:55-72`）。层与辐射源可带速度，每 tick 后由 CPU 推进位置并回写常量内存（`SimulationParametersUpdateService.cu:51-78`）。

辐射源 `SpawningPoint` 是另一类“地点对象”（`Entities.cuh:801-829`）；辐射源由 `cudaSimulationParameters` 中的 `sourcePosition/sourceShapeType/sourceCircularRadius/sourceRectangularRect/sourceRadiationAngle/sourceRelativeStrength/sourceVelocity` 描述（`SimulationParameters.h:69-73` 附近、`EnergyProcessor.cuh:524-593`），可按圆形或矩形分布产生能量粒子，并可指定统一发射角度。`calcActiveSources` 在每 tick 开头筛出未被 `disableRadiationSources` 层覆盖的活跃源（`EnergyProcessor.cuh:91-107`）。

### 3.4 能量环境：粒子、自由细胞、外能池、辐射

生态能量链（`EnergyProcessor.cuh`、`ObjectProcessor.cuh:640-707`、`CellProcessor.cuh:289-404`）：

1. **辐射源注能**：若 `externalEnergyInflowForSources > 0`，从外能池 `*data.externalEnergy`（double，设备全局指针）按颜色取能，每源每色把能量分成 `numParticles = clamp(energy/10, 1, 1000)` 个粒子（`MinEnergyPerSourceParticle=10`、`MaxNumParticlesPerSource=1000`，`:61-62,468-508`）。外能池可设 `Infinity`，此时视为无限（`:512-514`）。外能若有限，构造器造细胞与种子也要从池中按颜色限额取能（`SimulationKernels.cu:179-203`、`ConstructorProcessor.cuh:229-244`）。
2. **细胞/自由细胞辐射**：每 tick 以 `radiationProbability = 0.03` 抽样（`SimulationParameters.h:114`），由 `radiationType1_strength`（达最低年龄后按比例）与 `radiationType2_strength`（可用/原料能超阈值后）把能量以粒子形式抛出（`ObjectProcessor.cuh:640-707`）。
3. **粒子运动与碰撞**：粒子位置落在每个整数格一个槽的 `EnergyParticleGrid` 中；同一格内的粒子合并（能量加权速度，`mergeParticleInto`，`EnergyProcessor.cuh:270-287`），碰到非流体/非固体对象则按 `radiationAbsorption` 被吸收进细胞的**原料能 rawEnergy**（可带“食物颜色”追踪），静态对象除静态 Digestor 外不吸收，粒子记忆 `lastAbsorbedObject` 防止 absorbed 反复（`:289-339`）。靠近固体的粒子走专门的扫掠反弹：8 线程一组，按“连接线段（两条相连固体之间）”做线段-运动相交，最多 3 次反弹（`MaxBouncesPerTimestep=3`，`:61-65,129-258`）。高速粒子（> `particleSplitEnergy`，默认 50）以每 tick 1% 概率对半分裂（`:341-373`）。
4. **粒子↔自由细胞**：`particleTransformationAllowed` 开时，能量 ≥ `normalCellEnergy` 的粒子变成无基因组的 `FreeCell`（可被消化、会老化死亡/辐射，成为食物链底层）（`:375-394`）。
5. **颜色与食物链**：对象有 10 种 `color`，攻击能量乘以 `attackerFoodChainColorMatrix[attackerColor][preyColor]`（`AttackerProcessor.cuh:105-108,160-161`）；被吃下的原料能携带“猎物颜色份额”在细胞间流动（`FoodHelper::mixFood`，`FoodHelper.cuh:22-44`），用于统计/渲染。

**没有“水/温度/气压/化学”元胞自动机**：环境物理就是 SPH 流体 + 弹性固体 + 能量粒子，环境参数就是分层参数场、力场与辐射源。

---

## 4. 实体、AI 与任务系统

### 4.1 四类对象与统一存储

`ObjectType_` 为 `Solid / Fluid / FreeCell / Cell`（`CellTypeConstants.h:35-43`）。四者都是同一个 `struct alignas(32) Object`（`Entities.cuh:664-791`），`typeData` 是由 `Solid/Fluid/FreeCell/Cell` 组成的 `union ObjectTypeData`（`:655-661`）；`Cell` 自身又内嵌 `CellTypeData`（32 字节 union，`static_assert` 在 `:422`）与 `Constructor`。对象列在本 tick 的**对象指针数组** `Array<Object*> objects` 中，真正的结构体内存位于 `Heap heap` 的碰撞分配器里——也就是说，**热循环遍历的是指针数组（间接 AoS），对象本体按 32 字节对齐在堆上**（`Entities.cuh:876-888`、`Array.cuh:172-205`）。

### 4.2 对象的连接图与“软体”

每个对象最多 6 条连接（`MAX_OBJECT_CONNECTIONS = 6`，`EngineConstants.h:7`），`ObjectConnection { Object* object; float distance; float angleFromPrevious; }`（`Entities.cuh:46-51`）：**连接存储的是静息长度与相邻连接之间的角度**，而不是显式的几何变换。弹簧力与角力在 `ObjectProcessor::calcConnectionForces`：

- 线力：`force += dir * (actualDistance - bondDistance) * (stiffness² + connectedStiffness²) / 6`（`ObjectProcessor.cuh:513-516`）；
- 角力（每 3 tick）：当实际夹角 θ 偏离 `angleFromPrevious` 时，用两邻边的垂线方向 `r1,r2` 施加力偶，`g = 5e-4 * |Δθ| * stiffness²`，并将反作用力原子加到相邻两个对象上（`:517-547`）；
- 断裂：位置更新后的第二次力计算检查 `actualDistance > min(maxBindingDistance[c1], maxBindingDistance[c2])`（默认 3.6，`SimulationParameters.h:99`），则 `scheduleDeleteConnectionPair`（`ObjectProcessor.cuh:505-512`）；力过大（超过 `maxForce`）时以 `maxForceDecayProbability = 0.2` 概率断开该对象全部连接（`:437-455`）；
- 粘连/融合：SPH 扫描时若两对象速度差 ≥ `objectFusionVelocity`（默认 0.1）、双方连接数 < 6、至少一方 `sticky`，就调度 `AddConnectionPair`（`ObjectProcessor.cuh:272-275`）；流体永不连接（`ObjectConnectionProcessor.cuh:76-78`）。
- 连接的插入要维护环形角度序：`tryAddConnectionWithRelAngle_oneWay`（`ObjectConnectionProcessor.cuh:307-418`）按新方向找到所在扇区、按比例切分 `angleFromPrevious`；删除时把角度并入下一扇区（`:474-493`）。连接结构修改不是当场做，而是写入 `structuralOperations` 队列，在 tick 末尾的 5 个 substep 里统一加锁执行（`:130-212`、`SimulationKernels.cu:314-338`）。`StructuralOperation` 每对象每 tick 上限 50 条（`MaxOperationsPerCell = 50`，`ObjectConnectionProcessor.cuh:52`）。

### 4.3 细胞类型一览（15 类，实际处理器 13 个）

`CellType_`：`Base, Depot, Sensor, Generator, Attacker, Injector, Muscle, Defender, Reconnector, Detonator, Digestor, Memory, Communicator, Void`（外加 `CellType_Count`，`CellTypeConstants.h:46-63`）。每个类型的数据是固定大小 P状态 + P基因蓝图（`Genome.cuh:20-310`）的镜像：

| 类型 | 核心机制（源码） |
| --- | --- |
| **Base** | 无特殊功能，神经网络的通用信号中继/结构细胞 |
| **Depot** | 储能：`storageLimit≈200`、`storedUsableEnergy`，在 `DepotProcessor.cuh` 中与相连细胞按 2.0 的传输单位搬运可用能 |
| **Sensor**（`SensorProcessor.cuh`） | 4 种模式：DetectEnergy / DetectSolid / DetectFreeCell / DetectCreature。每次触发由整 block 并行发 **64 条扫描射线**（`NumScanRays=64`，`:89`），能量/自由细胞/生物按 `ScanStep=8` 步进采样，固体沿射线用 1 单位粗扫 + 6 次细分（`NumSolidRefinements=6`，`:94-96`）；结果按 `(距离<<32 | 角度 | 密度)` 的 `uint64` 打包取最小（`pack`，`:78`、`alienAtomicMin64`）；写神经通道 0=发现、1=角度、2=规模/密度、3=距离（`CellTypeConstants.h:269-276`）。支持“重定位扫描”（复用上次匹配位置附近 64×64 网格，`RelocationSearchRadius=32`，`:90,151-165`）与遮挡检测（生物连接/固体）。被 DetectCreature 标记的猎物会登记到 `Creature::detectedBy` 白名单，供攻击者判定“可见”。 |
| **Generator**（`GeneratorProcessor.cuh`） | 方波/锯齿波信号发生器，输出到通道 0，可叠加（additive），`min/max/timeOffset/period` 可进化 |
| **Attacker**（`AttackerProcessor.cuh`） | 两种模式：攻自由细胞或攻其他生物的细胞。**必须先被自身传感器“看到”**（`otherCell->creature->isDetectedBy(creatureIdPart, color)`，`:146`）；沿圆锥可见性检查（`existsOwnIntersectingObjectInBetween`）；伤害 = 目标可攻击能量 × `attackerStrength × 6` × 食物链颜色矩阵 ÷ 防御者强度 × 同谱系保护 × 体型保护（`:98-171`）。攻击成本作为能量粒子辐射出去（`:197-199`）。同生物不攻击、不攻击直系子代（`ancestorId == creature->id`，`:138`）。 |
| **Injector** | 向相邻/范围内细胞注入一段基因组（`geneIndex`），花费 250 能；Defender(anti-injector) 提高其成本 |
| **Muscle**（`MuscleProcessor.cuh`） | 6 种模式：自动/手动弯曲、角度弯曲、自动/手动爬行、直接运动。通过修改 **连接上的角度或长度** 并施加切向冲量/加速度驱动身体；`AccelerationLimit=0.3`、`MinAngle=30°`、`MinDistance=0.4`（`:50-53`）；激活消耗的能量以辐射形式发出（`radiate`）。`frontAngle` 从头部沿连接图传播得到（见 4.4）。 |
| **Defender** | 抗攻击/抗注入，按相连防御细胞数量指数增强（`powf(strength+1, n)`，`AttackerProcessor.cuh:154-157`） |
| **Reconnector** | 在半径内寻找固体/自由细胞/生物并自动建立连接（`ReconnectorProcessor.cuh`），重新“粘合”断裂的身体 |
| **Detonator** | 倒计时后爆炸（冲击波事件、连锁概率 0.2），用于攻击/破坏 |
| **Digestor**（`DigestorProcessor.cuh:29-37`） | 每细胞功能步把 `rawEnergy` 的至多 `(1-conductivity) × maxRawEnergyConversion × 6` 转为 `usableEnergy`；`conductivity` 决定向相邻消化器传导多少原料能（`CellProcessor.cuh:358-401`） |
| **Memory**（`MemoryProcessor.cuh`） | 4 种模式：信号延迟（环形缓冲，延迟 0..32）、记录器、存储、积分器；可读写 8 通道中由 `channelBitMask` 选定的通道，存储挂在堆上（`SignalEntry*`） |
| **Communicator**（`CommunicatorProcessor.cuh`） | 发送者向范围 ≤20 内的异体接收者广播“方向+距离”编码到通道；可限制接收者颜色/谱系 |
| **Void**（`VoidProcessor.cuh`） | 构造完成后立刻死亡，用作基因组的“占位/逻辑空节点”，配合基因图清理 |

### 4.4 信号传播与神经网络控制器（基因→网络→输出）

这是“AI”的全部——**没有行为树/效用 AI/GOAP/寻路**，每个细胞是一个 12×16 的前馈小网络，连接权重来自相邻细胞，见图（`NeuronProcessor.cuh`）：

- **输入 16 维**（`NEURAL_NET_INPUTS = 16`，`EngineConstants.h:8-13`）：
  - 0..7：8 个标准通道。每通道 `input[k] = Σ_j neighborSignals[k] * connectionWeights[connIdx_j]`（`:154-168`）——即**沿连接把邻细胞的通道 k 信号按“连接权重”加权相加**，连接权重 `connectionWeights[6]` 是每个节点可进化的 `[-1,1]` 浮点（`CellTypeConstants.h:114-115`，`MutationProcessor.cuh:254-284`）。这替代了旧版的“执行顺序/神经递质”模型。
  - 8..11：4 个**记忆神经元**（`MEMORY_NEURONS_PER_CELL = 4`），本细胞上一轮输出。
  - 12..15：4 个**遥测输入**（`NeuronProcessor.cuh:223-240`）：能量（`usableEnergy/normalCellEnergy`，封顶 2）、是否被攻击（0/1）、年龄（`age/100000`，封顶 1）、速度（`|v|*20`，封顶 2）。
- **输出 12 维**：前 8 个写回本细胞的 `signals[0..7]`，后 4 个写回 `memory[0..3]`（只供下一轮自身使用，不传给邻居）。
- **门控**：输入 0（通道 0）超过 `TRIGGER_THRESHOLD = 0.1` 时，才重新计算 4 个记忆输出；否则保持不变（`:183-189`）。
- **计算**：每个 warp 的 12 个 lane 各算一行点积（`__unroll` 16 维）+ bias → 激活函数 → **钳制到 [-2, 2]**（`:190-218`）。权重用 `int8` 存储、缩放 32（`source/Data/NeuralNetWeight.h`，范围 -4..+3.97），12×16=192 字节 + 12 bias + 12 激活函数类型 + 6 连接权重 ≈ 276→288 字节/细胞（`NeuralNet`，`Entities.cuh:53-59`）。激活函数 6 种：Tanh、BinaryStep、Identity、Abs、Gaussian、Mod（`:242-259`）。
- **两阶段更新**：`calcSignal`（每 block 32 线程 × 多细胞，按块划分）写 `futureNeuralActivity`；然后 `setSignal` 全量拷回 `neuralActivity` 并计算渲染用 `highlightIntensity`（`:67-92`）。因为输入读的是 `neuralActivity`，同一轮内所有细胞用**上一轮的信号**——这是一个显式的同步离散时间步。
- **其他细胞类型**消费信号通道的约定见 `CellTypeConstants.h` 的 `namespace Channels`：如 `CellTypeActivation=0`、Generator 输出=0、Sensor 发现=0/角度=1/密度=2/距离=3、Muscle 角度=1、Attacker 成功=2、Injector 成功=1、Constructor 成功=4、Communicator 角度=1/距离=3 等。触发方式：自动（按 `autoTriggerInterval` 与生物 id 错相：`(timestep + creature->id) % interval < 6`，`NeuronProcessor.cuh:101-111`）、手动（`|signals[0]| >= 0.1`，`:113-119`）。

### 4.5 基因组 → 构造器 → 生物（繁殖）

**基因组结构**（`Genome.cuh`）：`Genome { id, name, numGenes, Gene* genes, frontAngle, resistanceToInjection, applyMetaMutations, MutationRates mutationRates }`；`Gene { name, shape, stiffness, connectionDistance, homogeneousCellType, numNodes, Node* nodes, transitiveNumCells }`；`Node { referenceAngle, color, restartConstruction, NeuralNetGenome neuralNetwork, CellType cellType, CellTypeDataGenome cellTypeData, constructorAvailable, ConstructorGenome constructor }`（`:312-496`）。即：**基因=形状+刚度+连接距离+节点列表；节点=一个细胞的全部属性**；节点可选带 `Constructor`（构造器不再是独立细胞类型，而是细胞的附加能力，`RELEASE-NOTES.md` 5.0.0-beta.0）。

**构造流程**（`ConstructorProcessor.cuh` + `ConstructorHelper.cuh` + `Data/ShapeGenerator.h`）：

1. 每个构造器细胞看自己基因/子基因的进度（`getConstructorIndices`）；当 `!isFinished`、已到触发时间、能量足够时 `mutateCell`（`:246-271`）——**先变异宿主基因组，再克隆给子代**（`:269` 注释）；只有 `createsNewCreature(constructor)`（即 `geneIndex == 0 && separation`，见 `ConstructorHelper.cuh:58`）且该生物 `mutationState == NotMutated` 时才执行一次 `cloneGenome` + `MutationProcessor::applyMutations`（`ConstructorProcessor.cuh:314-343`），之后 `mutatedGenomes` 队列在后续基因图内核里被清理（`SimulationKernelsService.cu:133`）。
2. `construct`（每次每构造器细胞由 1 个线程执行，`LaunchConfig{numBlocks, 1}`）：`findOrCreateNewCreature` 找到/克隆 `Creature`，按形状生成器逐节点算位置（`ShapeGenerator` 8 种形状：Segment/Triangle/Rectangle/Hexagon/Tube/LargeLolli/SmallLolli/Zigzag，`CellTypeConstants.h:151-163`，`ShapeGenerator.h:112-126` 起），从堆分配 `Object`，按 `EntityFactory::createCellFromNode` 初始化（神经网络、连接、类型数据），并按 `requiredNodeId` 连接追加连接（`ConstructorProcessor.cuh:378-420` 起、`ConstructorHelper.cuh:89`）。
3. 构造消耗的 `usableEnergy = normalCellEnergy`（默认 100/细胞，`SimulationParameters.h:122`）由宿主支付；`provideEnergy` 可取 `CellOnly / TransitiveCells / Free`（`CellTypeConstants.h:172-179`）。`numConcatenations` 控制同一基因组重复搭建次数（`MaxMutatedConcatenations=100`），`hasInfiniteConcatenations` 用于“无限”模式（只按一遍能量计费，`SpawningPointProcessor.cuh:180-192`）。
4. 新细胞从 `UnderConstruction` 开始：只有邻接 `BeingActivated` 时才能进入激活链（`CellProcessor.cuh:143-147`）；`CELL_UPDATE_INTERVAL=100` tick 的头部广播确认宿主（`headCell` 来自第一个节点），若在确认期内头部细胞 `lastUpdate >= 2*100` 未更新则判死（`:151-157`）——这就是“断头即死”的机制。
5. 头部的 `frontAngle` 及 `headUpdateId` 沿连接图传播：非头细胞比较邻居的 `headUpdateId`，用角度几何把邻居的 `frontAngle` 换算成自身系（`CellProcessor.cuh:175-215`）——`frontAngle` 决定“前方”，所有传感器/肌肉的角度信号都相对它（`ObjectConnectionProcessor.cuh:654-667`）。
6. 构造器成功时置 `signals[ConstructorSuccess]=1`，否则 0（`ConstructorProcessor.cuh:286,310`），并预算能量需求，让外能池按颜色注入（见 3.4）。

**Spawning points（用于演化实验的“种子投放点”）**（`SpawningPointProcessor.cuh`）：`Fixed` 与 `Collecting` 两种模式。`tryCreateSeed` 从自身保存的基因组列表随机取一个，克隆成“种子细胞”，其构造器按该基因组造出整只生物；`Collecting` 模式会用随机密钥（`calcUptakeKey`，mix/hash，`Mutator` 风格）从世界中挑选符合颜色过滤的存活生物、采样其基因组存入列表（每 `spawningPointGenomeUptakeInterval=10000` tick 一次，`SimulationCudaFacade.cu:484-493`）。这相当于**一个由环境施加的“复活/迁移”选择通道**，也能把已灭绝谱系重新引入（`RELEASE-NOTES.md` beta.10）。

### 4.6 没有“任务/寻路”，但有分单元格的“工作队列”

- 每个细胞类型每 6 tick 的“任务调度”实际上是 `CellProcessor::collectCellTypeOperations`（`CellProcessor.cuh:39-59`）把“就绪”（非 UnderConstruction/BeingActivated、`activationTime==0`）的细胞指针追加进 `cellTypeOperations[type]`（原子 bump 分配），随后各 Processor 按类型遍历。Detonator 特判：激活态/冲击波进行中即使未就绪也执行（`:48-53`）。
- 失败即不执行：`tryAddEntry` 队列满时直接返回 −1（`UnmanagedArray::tryAddEntry`，`Array.cuh:259-269`；`ConstructorProcessor`/`Attacker` 等的调度在容量不足时静默丢弃）——容量按对象数启发式给（2.3），属于已知的规模边界。
- 空间索引：对象网格 `ObjectGrid`（每整数格一条单链，最多走 10 跳，`ObjectGrid.cuh:62-68,134,212`）、能量粒子网格 `EnergyParticleGrid`（每整数格 1 个粒子槽，`EnergyParticleGrid.cuh:33-55`）、固体占用位图 `SolidGrid`（`OccupancyGrid` 8×8 位瓦片 + 32×32 粗块位图，`OccupancyGrid.cuh:6-18`）、密度网格 `DensityGrid`（8×8 槽，按颜色计数能量与自由细胞，`DensityGrid.cuh:5-98`）。
- 群体/小队行为：无内建；但可进化的 `Communicator`（广播方向/距离）+ `Memory` + `Sensor` 在个体层面组合出“共享信息”的群体雏形（`CommunicatorProcessor.cuh`）。
## 5. 宏观系统

ALIEN 没有“国家/文明/经济”这类社会学宏观层，它的宏观系统是**生态—能量—谱系**三件套，而且所有宏观量都是从微观对象统计出来的。

### 5.1 无适应度函数的演化选择

- **选择压力来源**：能量守恒（`SimulationParameters.h:121-124`：`normalCellEnergy=100`、`minCellEnergy=50`、`cellDeathProbability=0.001`）、空间/密度竞争（SPH 压力、`maxVelocity=2.0`、`friction=0.001`）、捕食（attacker 需 sensor 标记、能量成本、食物链矩阵）与寿命（`maxCellAge`、`freeCellMaxAge`）；没有全局 fitness 函数，也没有“代际评估”。
- **谱系（Lineage）**：`Creature` 有 `lineageId`、`generation`、`accumulatedMutations`、`accumulatedMutationsInLineage`（`Entities.cuh:448-475`）。每次变异累加 `delta = accumulatedMutations / numberOfNodes`（按节点数归一化，避免大基因组突变率虚高），当 `accumulatedMutationsInLineage > newLineageThreshold`（默认 0.25，`SimulationParameters.h:133`）时调用 `createLineageId()` 开新谱系并清零（`MutationProcessor.cuh:2576-2599`）。谱系是统计与展示单位，不参与繁殖判定。
- **突变速率本身可进化（meta-mutation）**：`Genome::mutationRates` 有约 20 组速率（神经元、连接、细胞类型属性、几何、细胞类型/模式、外观、void、继承/加/删节点、拷贝/移动节点段、卷出/压缩基因、加/复制/删/交换基因、构造器），每组有 `nodeProbability`/`geneProbability` 与 `*Sigma`/`*Probability`（`Genome.cuh:457-480`）。`applyMutations_meta` 在第 0 道上用 `cudaSimulationParameters.<x>MetaMutationsSigma` 作为高斯步长逐个扰动这些概率并钳到 [0,1]（`MutationProcessor.cuh:2430-2574`），默认全部为 0（`SimulationParameters.h:136-163`），实验预设（如 Hanging Garden 的 0.0002，`resources/docs/evolution.md:120`）才打开。**这是“演化可演化性”的直接实现**。
- **空间异质性 = 选择压力地理差异**：参数层让不同区域有不同摩擦、辐射、最小能量、颜色转换规则；`SpawningPoint`/辐射源制造资源热点；`colorTransitionRules` 让对象在达到年龄后变色（`CellProcessor.cuh:105-121`），而颜色又索引几乎所有 `ColorVector/ColorMatrix` 参数（如 `attackerFoodChainColorMatrix`），于是**颜色成为“生态位标签”**。
- **由环境注入的扰动通道**：`SpawningPoint(Collecting)` 周期性地从存活生物中按颜色过滤采样基因组，再作为“种子”投放——可理解为一种“环境驱动的基因流/复活”（`SpawningPointProcessor.cuh:78-118,202-221`）。

### 5.2 谱系统计与宏观历史

- **GPU 侧统计**：`SimulationStatistics`（`source/Engine/Impl/Kernels/SimulationStatistics.cuh:12-126`）在设备上维护：
  - `ObjectStatisticsEntry`：固体/流体/自由细胞/细胞/能量粒子计数与 `totalInternalEnergy`（`StatisticsEntry.h:5-13`），由各内核按 warp 聚合并原子加入（`SimulationStatistics.cuh:27-37`）；
  - 两级哈希表 `LineageIdMap<Entry>`（容量 `1 << 18 = 262,144` 槽，开放寻址线性探测，键 = `lineageId` + 评估出的 `genomeColorBitset`，`LineageIdMap.cuh:17-30`）：每 tick 重建的 `_lineageMap` 与跨 tick 累积的 `_accumulatorMaps[2]`（双缓冲 GC：当累积表装载超过 `AccumulatorGCLoadFactor=0.5` 时把仍存活的谱系重建进另一张表再翻转，`SimulationStatistics.cuh:62-67,114`）。
  - 谱系统计字段：`numCreatures/numGenomes/sumCreatureCells/sumCreatureGenerations/sumGenomeNodes/sumMutationRates/sumCreatureEnergy` + 永不清零的 `numCreatedCreatures/totalMutations/totalAttackedEnergy/totalMuscleActivity`，以及 `representativeCellId`（最高代数个体的代表细胞，用于在统计窗口点开基因组）（`StatisticsEntry.h:16-37`、`SimulationStatistics.cuh:70-92`）。
  - **按基因组颜色分组**：同一谱系内基因组颜色集合不同的个体被拆成多条 `colorGroupEntries`（`StatisticsEntry.h:40-45`），统计窗口可按颜色过滤；灭绝谱系的累积值仍保留到其从着色组消失。
- **CPU 侧历史与压缩**：每 10 tick（`EvolutionStatisticsUpdateInterval`）把 `StatisticsEntry` 读回并交给 `StatisticsService::addDataPoint`（`StatisticsService.cu:17-86`）：
  - 两条时间线相互独立：`colors`（总体按颜色）与 `lineages`（每个谱系一条）；默认采样间隔 `DefaultTimeStepDelta = 10`（`StatisticsService.cuh:26`）；
  - 累积策略：若距上次样本超过 `longtermTimestepDelta/100*(numDataPoints+1)` 就累加样本，超过 `longtermTimestepDelta` 才发射一个均值样本（`StatisticsService.cu:122-144`）——**自适应降采样**，长期运行不会无限增长；
  - 每个时间线超过 `MaxSamples = 1000` 后两两平均压缩并把 `longtermTimestepDelta *= 2`（`:155-170`）；
  - 灭绝谱系在 `addDataPoint` 里被直接删除历史（`:71-79`），另有 `ExtinctLineageAccumulator` 把灭绝前累积量并入存活谱系（`source/Data/ExtinctLineageAccumulator.cpp`）。
- **宏观 UI**：`StatisticsWindow`（1,456 行）从 `StatisticsHistory`（整个历史）或 `LiveStatisticsService`（本次会话最近 1k–100k 步）重建曲线，用 ImPlot 画 Creatures/Genes/Nodes/Mutations 等指标（`StatisticsWindow.cpp:591-720,1245-1271`），并显示“每千步变化率”的参考窗口（`:495-560`）。`RELEASE-NOTES.md` beta.8 起称为 Statistics（原 Evolution dashboard）。

### 5.3 宏观与微观的耦合点

| 宏观概念 | 微观载体 | 耦合频率/方式 |
| --- | --- | --- |
| 能量总量守恒 | `externalEnergy`（double）+ 所有对象 `usableEnergy/rawEnergy/energy` + 能量粒子 | 每 tick：能量在对象/粒子/外能池间转移；`StatisticsEntry.totalInternalEnergy` 每 10 tick 汇总 |
| 谱系 | `Creature::lineageId`（uint32） | 变异累计跨阈值时分叉；每 10 tick 进 GPU 哈希表 |
| 代际 | `Creature::generation` | 仅由构造器在 `findOrCreateNewCreature` 克隆子代时 +1（`EntityFactory::cloneCreature` 路径） |
| 物种/生态位 | 基因组颜色集合 `genomeColorBitset` | 每 10 tick 统计；攻击/吸收/传感器按颜色过滤 |
| 栖息地 | 参数 layer 与辐射源（最多 20 层/40 源） | 每次参数求值实时按位置混合（`ParameterCalculator`） |

---

## 6. 关键数据模型与数据结构

### 6.1 内存布局总原则：指针数组（SoA-of-pointers）+ 堆内 AoS

```
SimulationData
 ├─ entities.objects   : Array<Object*>   容量 = 对象上限（7/10*max(对象,粒子)+3/10）
 ├─ entities.energies  : Array<Energy*>   容量 = 粒子上限（同公式）
 ├─ entities.spawningPoints : Array<SpawningPoint*>
 ├─ entities.heap      : Heap (Array<uint8_t>)  —— 所有 Object/Energy/NeuralNet/Creature/Genome/Gene/Node/SignalEntry 的字节池
 ├─ world : WorldGeometry (int2 size, float2 sizeFloat, invSizeFloat)
 ├─ objectGrid : ObjectGrid  (_mapHead: int[w*h], _mapEntries: Array<int>, _records: Array<LightObject>)
 ├─ energyParticleGrid : EnergyParticleGrid (_map: Energy*[w*h], _mapEntries: Array<int>)
 ├─ solidGrid : SolidGrid  (OccupancyGrid _solids, float* _maxReach)
 ├─ preprocessedSimulationData : DensityGrid + ActiveRadiationSources
 ├─ 临时队列：structuralOperations、cellTypeOperations[CellType_Count]、mutatedGenomes、energyParticlesNearSolids（都在 processMemory 里，每 tick 重置）
 ├─ processMemory : Heap
 ├─ primaryNumberGen/secondaryNumberGen : CudaNumberGenerator
 └─ externalEnergy、各颜色计数数组、timestep
```

为什么不直接 `Array<Object>`？三个可从代码直接读出的理由：

1. **对象有大量互相引用**（`ObjectConnection::object`、`Cell::creature`、`Cell::neuralNetwork`、`Creature::genome`、`Genome::genes`、`Gene::nodes`、`SpawningPoint::genomes`、`Memory::signalEntries`、`Creature::detectedBy`），全部是设备指针；若对象在 `Array` 中原地压缩，所有指针都要重算。用“指针数组 + 不移动的堆块”时，**GC 只要重建指针数组并搬堆块、重映射指针即可，`id` 完全稳定**。
2. **堆块拥有统一生命周期**：对象删除时只把 `objects[i]` 原子置 `nullptr`（`ObjectConnectionProcessor.cuh:204-208`），堆内存不单独释放；稀疏化到阈值后整堆压缩（6.5）。这消除了单对象 `free` 与碎片。
3. **统一的“块分区”遍历**：`calcBlockPartition`（`Base.cuh:67-79`）把 `numEntities` 均分给 `gridDim.x` 个 block，block 内线程再从 `startIndex` 连续读取——对指针数组是连续 8 字节读，对堆内对象是各 block 处理的连续区间，缓存局部性可控。

### 6.2 核心结构字段表（一）：`Object` 与 `Cell`（`source/Engine/Impl/Kernels/Entities.cuh`）

`struct alignas(32) Object`（`:664-791`），注释“Members are ordered for cache optimization”，并说明约 500 字节（`:831`）：

| 字段 | 类型 | 偏移/大小（按声明推算） | 语义 |
| --- | --- | --- | --- |
| `pos` / `vel` | `float2` / `float2` | 8 + 8 | 世界坐标（环面）、速度（单位/步） |
| `density` | `float` | 4 | SPH 密度（多 tick 平滑值，见 8.3） |
| `type` | `ObjectType`（int） | 4 | Solid/Fluid/FreeCell/Cell |
| `stiffness` | `float` | 4 | 弹簧刚度（来自基因） |
| `numConnections` | `uint8_t` | 1 | 实际连接数 0..6 |
| `color` | `uint8_t` | 1 | 0..9（`MAX_COLORS`） |
| `selected` | `uint8_t` | 1 | 0/1/2（2=簇选中） |
| `flags` | `uint8_t` | 1 | bit0 isStatic、bit1 detached、bit2 sticky |
| `tempValue1/2` | `TempValue`（union：uint64 / uint32+float / float2） | 8+8 | 跨 kernel 的临时通道：累计力 `as_float2`、密度 `tempValue2.x`、GC 回填偏移 `as_uint64` 等 |
| `locked` | `int` | 4 | 自旋锁/`tryLock`（`atomicExch`，`:771-790`） |
| `id` | `uint64_t` | 8 | 稳定实体 ID（来自 `CudaNumberGenerator::createEntityId`） |
| `connections` | `ObjectConnection[6]` | 6×16=96 | `{Object* object; float distance; float angleFromPrevious}` 环形有序 |
| `typeData` | `ObjectTypeData`（union） | 最大成员 `Cell` | 按类型复用 |

`Cell`（`:564-653`）是最大的 union 成员，包含：

| 字段组 | 类型/字段 | 说明 |
| --- | --- | --- |
| 能量 | `usableEnergy`、`rawEnergy`（float） | 可用能/原料能；`getEnergy()` 还加 `constructor.reservedEnergy` 与 Depot 的 `storedUsableEnergy`（`:612-622`） |
| 状态 | `cellState`（int）、`age`、`activationTime`、`headUpdateId`、`concatenationIndex` | 见枚举 `CellState_Ready/UnderConstruction/BeingActivated/Dying/InstantDying`（`CellTypeConstants.h:88-96`） |
| 位置信息 | `frontAngle`（float）、`nodeIndex`、`geneIndex`、`constructionId`、`branchIndex`、`lastUpdate`、`headCell`、`constructorAvailable` | `frontAngle` 由头部传播；`lastUpdate` 超过 200 tick 判死（`CellProcessor.cuh:151`） |
| 渲染内嵌 | `foodColor:4`、`foodColorShare:4`、`foodShare`、`renderedActivity`、`renderedDigestion`、`renderedStomach`、`renderedTimestep`、`highlightIntensity` | 复用 padding，避免额外原子 |
| 指针 | `Creature* creature`、`NeuralNet* neuralNetwork` | 均指向堆内 |
| 神经 | `neuralActivity`、`futureNeuralActivity`（`NeuralActivity`：8 signals + 4 memory，`align(16)`，`:424-428`） | 双缓冲，实现同步更新 |
| 事件 | `event`、`eventCounter`、`eventPos` | Attacking/Attacked/Detonation，持续 6/10/… 个细胞功能步（`:547-548`） |
| 类型数据 | `CellTypeData cellTypeData`（32 字节 union，`static_assert`） | 见 4.3 的 14 个成员 |
| 构造器 | `Constructor constructor` | 可选；含 `geneIndex`、`autoTriggerInterval`、`constructionAngle`、`provideEnergy`、`reservedEnergy`、`separation`、`numBranches`、`numConcatenations`、`spawningPointIndex`、`lastConstructedCellId`、`currentOffspring`、`offspring`、`energyNeeded`、`readyToConstruct`（`:73-104`） |

`NeuralNet`（`:53-59`）`__align__(16)`：`weights[12*16]`（每项 1 字节 int8）、`biases[12]`（float）、`activationFunctions[12]`（uint8）、`connectionWeights[6]`（float）——约 288 字节，**单独放在堆上而不是内联在 Cell 里**，因为基因组克隆/变异/GC 重映射需要按值复制它，且它只被 `NeuronProcessor` 每 6 tick 访问（`DataAccessKernels.cu:1272`、`GarbageCollectorKernels.cu:91`）。`LightObject`（`:832-858`）是为邻域扫描专门保留的 **40 字节镜像** `{pos, vel, density, type, self, nextObjectIndex, numConnections, flags}`，`static_assert(sizeof(LightObject)==40)`，避免邻居扫描触达完整 500 字节对象（`.cuh` `ObjectGrid.cuh:205` 注释）。

### 6.3 核心结构字段表（二）：`Genome` / `Gene` / `Node` / `Creature`（`source/Engine/Impl/Kernels/Genome.cuh`、`Entities.cuh`）

| 结构 | 关键字段（类型） | 说明 |
| --- | --- | --- |
| `Genome`（`Genome.cuh:482-496`） | `id`(u64)、`name`(Char64)、`numGenes`(int)、`Gene* genes`、`frontAngle`(f32)、`resistanceToInjection`(bool)、`applyMetaMutations`(bool)、`MutationRates mutationRates`、`genomeIndex`(u64, 临时) | 克隆时整树复制；`genomeIndex` 用于 GC/读回时的去重标记（0 = 正在初始化，`VALUE_NOT_SET_UINT64` = 未访问） |
| `Gene`（`:325-338`） | `name`(Char64)、`shape`(ConstructorShape)、`stiffness`、`connectionDistance`、`homogeneousCellType`(bool)、`numNodes`、`Node* nodes`、`transitiveNumCells`(u32, 临时) | `transitiveNumCells` 供构造器估算子代细胞总数（增殖预算、种子能量） |
| `Node`（`:312-323`） | `referenceAngle`、`color`、`restartConstruction`、`NeuralNetGenome neuralNetwork`、`cellType`、`CellTypeDataGenome cellTypeData`、`constructorAvailable`、`ConstructorGenome constructor` | 每个 Node ≈ 288+ 字节神经网络 + 类型数据；基因图清理会把不可达节点设为 `CellType_Void` |
| `Creature`（`Entities.cuh:448-524`） | `id`、`ancestorId`、`generation`、`numCells`、`Genome* genome`、`mutationState`、`lineageId`、`accumulatedMutations`(f32)、`accumulatedMutationsInLineage`(f32)、`headUpdateId`、`nextConstructionId`、`creatureState`、`externalEnergyInflowCellId`、`creatureIndex`(临时)、`detectedBy`(指针+num+capacity)、`locked`、`genomeColorBitset`(u32) | `detectedBy` 是 `SensorDetection{uint16 creatureIdPart; uint16 restrictToColors}[]` 动态数组（堆上），重置在 `resetSensorDetections`（`SensorProcessor.cuh:121-132`）；`locked` 是自旋锁 |

### 6.4 容器选型

| 容器 | 位置 | 关键实现 | 适用原因 |
| --- | --- | --- | --- |
| `Array<T>` | `Array.cuh:16-170` | 设备端存 `T** _data`、`uint64_t* _capacity/_numEntries/_numOrigEntries`；`getNewElement()`/`getSubArray()` 用 `alienAtomicAdd64` 原子 bump；超容量 `ABORT()` | 无锁并行追加；`NumOrigEntries` 记录扩容前边界，给 GC 压缩与“只遍历旧对象”的 pass 用（如 `processSpawnedSeeds`、`updateGrids` 的 `energies`） |
| `Heap : Array<uint8_t>` | `Array.cuh:172-205` | `getTypedSubArray<T>(n)` 按 `GpuMemoryAlignmentBytes=32` 向上取整；`atType<T>(address)` 用字节偏移还原对象 | 统一字节池，支持多态对象与非 POD（带指针）结构；**只分配不释放**，靠整堆压缩回收 |
| `UnmanagedArray<T>` | `Array.cuh:208-281` | 数据在 `processMemory` 中，只存 `_numEntries/_size/_data`；`tryAddEntry`/`tryGetEntries` 满时回滚并返回 −1 | 每 tick 重置的临时队列；失败可感知但不抛错（丢弃操作） |
| `ObjectGrid` | `ObjectGrid.cuh` | `_mapHead[int]` 以 `-1` 表示空；`_records: Array<LightObject>` 链式 `nextObjectIndex` | O(1) 邻域查询；每格最多 10 条（`set_block`/遍历都硬编码 `level < 10`，`ObjectGrid.cuh:63,134,178,212`） |
| `EnergyParticleGrid` | `EnergyParticleGrid.cuh` | `_map: Energy*[w*h]`，每整数格唯一粒子 | O(1) 合并碰撞；同一格多粒子后到者覆盖前者（数组里仍保留所有粒子，靠 `mergeOrAbsorb` 在 0.5 距离内合并） |
| `OccupancyGrid` | `OccupancyGrid.cuh` | `uint64_t _tiles[]`（每 tile 8×8 位图）+ `uint32_t _blocks[]`（每 32 位描述 32 个 32×32 粗块，`markBlocksNear` 标记 3×3 邻域块） | 位图面积查询 + 粗层快速跳过空区；边界复制到 `x+w,y+h` 避免区域拆分 |
| `DensityGrid` | `DensityGrid.cuh` | 槽 8×8；`float _energyParticleDensities[]`；`uint64_t _freeCellDensities1/2[]` 每色 8 位计数 | 传感器/渲染的 O(1) 密度查询，无需遍历 |
| `LineageIdMap<Entry>` | `LineageIdMap.cuh` | 容量 `1<<18`，开放寻址线性探测，`_numUsedSlots` 原子计数 | GPU 上无锁统计表；`entries` 永不移除，整表 reset 或双缓冲重建 |
| `HashMap`/`HashSet` | `HashMap.cuh`/`HashSet.cuh` | 每槽自旋锁位（`entry.getLock`），`contains` 最多 10 步 | 用于基因组分析/编辑器辅助；因最大探测步数 10 属于“有界哈希”近似 |

### 6.5 未被使用槽位与 GC 压缩（“槽位处理”）

**删除不即时释放内存**：`scheduleDeleteObject` 写入 `DelObject` 操作并原子减少 `creature->numCells`（`ObjectConnectionProcessor.cuh:116-128`）；tick 末尾 `processDeleteObjectOperations` 用 `atomicExch` 把 `objects[objectIndex]` 置 `nullptr`，并把对象能量转成一颗能量粒子（`:196-212`）。`CellProcessor::decay` 的衰亡、自由细胞老化、`VoidProcessor` 的立即死亡都走此路径。

**每 tick 的指针数组压缩**（`GarbageCollectorKernelsService::cleanupAfterTimestep`，`GarbageCollectorKernelsService.cu:16-44`）：

1. `cudaCleanupGrids` 清空网格表项（`ObjectGrid::cleanup_system` 用 `_mapEntries` 回写 `-1`，`ObjectGrid.cuh:196-203`；能量网格与固体网格同理）。
2. `cudaPreparePointerArraysForCleanup` 重置 `tempEntities.*`。
3. `cudaCleanupPointerArray<Energy*>` / `<Object*>`（`GarbageCollectorKernels.cuh:29-64`）：每个 block 先数本 block 非空指针数 → 由线程 0 `tempArray.getSubArray(n)` 一次拿到连续区间 → 再原子 `atomicAdd(&numEntities,1)` 写入；无效槽被丢弃。**这是 block-local 前缀和 + 全局原子段分配**。
4. `cudaSwapPointerArrays` 交换 `entities` 与 `tempEntities` 的指针数组。
5. `cudaCheckIfCleanupIsNecessary`：仅当 `heap.getNumEntries() > heap.getCapacity() * 0.5`（`ArrayFillPercentage`，`Array.cuh:12`）时，主机读回 `_cudaBool` 再决定是否压缩整堆（`GarbageCollectorKernelsService.cu:27-43`）。**每次 tick 都有一次 1 字节 D2H 同步**，这是把 GC 排除在 CUDA Graph 之外的直接原因（见 12）。
6. **整堆压缩**（仅高水位时）：`cudaCleanupParticles`/`cudaCleanupSpawningPoints` 把有效粒子/点拷入新堆；`cudaPrepareCleanupCreaturesAndGenomes` 把所有 `creature->creatureIndex`、`genome->genomeIndex` 置 `VALUE_NOT_SET_UINT64`；`cudaCleanupGenomesStep1/Step2` 用 `alienAtomicExch64(&genome->genomeIndex, 0)` 原子认领（0=正在初始化，非 0 非哨兵=已被复制，写回原偏移）避免重复复制；`cudaCleanupCreaturesStep1/2` 同理，并复制 `detectedBy`；`cudaCleanupCellsStep1` 把每个 Object 拷到新堆并在**旧对象 `tempValue1.as_uint64` 里记下新偏移**，然后更新指针数组；`cudaCleanupCellsStep2` 用旧对象里的偏移重映射所有 `connections[i].object` 并清 `constructor.offspring`；`cudaCleanupDependentCellData` 重映射 `neuralNetwork` 与 Memory 的 `signalEntries` 并复制其内容；`cudaSwapHeaps` 交换堆（`GarbageCollectorKernels.cu:15-322`）。注意复制对象本身用 `*newObject = *object` 按值拷贝，**所有内部设备指针要么在 Step2 重映射，要么在 DependentCellData 中重映射**。

**扩容路径**（`SimulationCudaFacade::resizeArrays`，`SimulationCudaFacade.cu:971-1001`）：每 10 次 `calcTimesteps` 检查一次 `shouldResize`（`SimulationData.cu:49-57`）——指针数组、堆任一使用量超过 `capacity * 0.5` 就扩容：先 `resizeTempObjects` 按 `(capacity+delta)*3.0` 分配临时新数组（`ArrayResizePercentage=3.0`，`Array.cuh:13`、`SimulationData.cu:142-148`），再 `copyArrays`（即一次全量 GC 拷贝到新尺寸的 `tempEntities`），`resizeObjectsByMatchingTempObjects`，`swapArrays`；同时调用 `resizeAuxiliaryData` 重算 `processMemory` 上界（`SimulationData.cu:128-139`）。也就是说**扩容=复用 GC 拷贝管线**，没有单独的“迁移”代码。

### 6.6 设备随机数与 ID

`CudaNumberGenerator`（`CudaNumberGenerator.cuh`）不是 PRNG 状态机，而是**启动时一次性由主机 `rand()` 生成的整数表**（`primaryNumberGen.init(1 << 25)` 约 134MB，`secondaryNumberGen.init(1 << 20)` 约 4MB，`SimulationData.cu:28-29`），设备端通过一个全局原子索引 `_currentRandomNumberIndex` 顺序取数并与掩码取模（`getRandomNumber`，`:130`）。`randomForAllThreads()` 由 warp 的 0 号线程一次 `atomicAdd(..., warp.size())`，再用 `shfl` 广播起点（`:82-91`）——把每个随机数的全局原子争用降到 1/warp。低概率事件用双生成器组合（`isRandomEvent`：`p < 0.001` 时 `primary < p*1000 && secondary < 0.001`，`MutationProcessor.cuh:2609-2616`）。ID 也在这里：`createEntityId()` 用 `alienAtomicAdd64`、`createLineageId()` 用 `alienAtomicAdd32`（`:104-105`）；加载外部数据后主机调用 `adaptMaxIds` 抬升计数器（`EngineWorker.cpp:140-141`）。**可复现性**：随机表来自主机 `rand()` 且取数顺序依赖 GPU 线程调度，因此**ALIEN 不是确定性模拟**；内置文档也明确写“Mutations happen by chance, so two runs of the same world can develop differently”（`resources/docs/evolution.md:50`）。

---

## 7. 架构范式与解耦机制

### 7.1 范式占比判断

- **数据驱动的 GPU 批处理（主体，~60%）**：Engine 全部是“遍历实体数组 → 执行函数”的 SIMD/SIMT 风格，没有 OOP 虚函数、没有 ECS 框架、没有事件总线。`CellType` 是整数枚举 + 统一 `Object` 上的 switch/分发表（`CellProcessor.cuh:47-56`、各 Processor 独立 `.cuh`），可以看作**“标签联合（tagged union）+ 按标签分桶的批处理”**。
- **分层门面（~25%）**：`*Facade`（SimulationFacade / RenderingFacade / PersisterFacade / McpToolsFacade / GuiFacade）是手写抽象基类 + `Interface/Impl` 拆分（`AGENTS.md` Layout）。UI 只 `#include <Engine/Interface/SimulationFacade.h>`，`Apps/Alien/Main.cpp:53-61` 在组合根注入具体 Impl；测试可替换为 `HostGeometryBuffers` 等（`GeometryBuffers.h:223`）。
- **描述对象/数据驱动配置（~15%）**：`SimulationParameters` 用模板包装的强类型描述 + `SimulationParametersSpecification.h` 声明 UI 元数据（名称、范围、单位、分组、专家可见性、三角函数），`SimulationParameters.cpp`/`ParametersValidationService`/`SettingsParserService` 做校验与 JSON 解析；基因组编辑同样是 Desc 操作（`GenomeDescEditService`、`GenomeDescAccessService`、`DescValidationService`、`GenomeIssue` 自动修复）。

### 7.2 如何避免“系统爆炸”

1. **按“内核阶段”而非“对象类”组织代码**：一个 `SimulationKernels.cu` 里 57 个 `__global__` 壳，绝大多数只有一行，转发到 `XxxProcessor::static` 内联函数（`Kernels/*.cuh`）。新增一种细胞类型只需：加枚举 + 在 `CellTypeData`/`CellTypeDataGenome` 加成员（`static_assert` 守住 32 字节）+ 新建一个 `XxxProcessor.cuh` + 在 `SimulationKernels.cu` 与 `launchTimestepKernels` 各加一行。16 个细胞类型共约 40 个 `.cuh`，每个 150–900 行。
2. **配置集中在常量内存**：所有可调参数在 `SimulationParameters` 一处声明，UI、MCP、序列化、校验全部反射同一结构；内核只读 `cudaSimulationParameters`，`ParameterCalculator` 统一处理“按位置/颜色/层”的取值（`ParameterCalculator.cuh:40-112`）。**代价**：每个需要位置相关参数的调用点都要内联展开 20 层循环（见 8.4）。
3. **两套规则引擎由 Data 侧承载**：基因图的清理/环检测在 GPU 上有 `GeneGraphProcessor.cuh`（530 行），CPU 侧有 `CpuGeneGraphProcessor`（`source/Data/CpuGeneGraphProcessor.*`）供编辑器预览、校验与基因组图 UI 使用，保证编辑时无需启动模拟；`AGENTS.md` 的测试列表里专门有 `GeneGraphProcessorParityTests.cpp`（CPU/GPU 一致性）。
4. **预览世界复用同一内核**：编辑器里的“实时预览”不是另写物理，而是第二个 `SimulationData`（`PREVIEW_WIDTH=10000, PREVIEW_HEIGHT=200`，`EngineConstants.h:32-34`；容量 `PreviewCapacityGpu{10000,10000,10000000,100}`，`SimulationCudaFacade.cu:64`），一套简化内核图 `launchPreviewKernels`（`SimulationKernelsService.cu:250-355`）；preview 参数把摩擦调小、最大速度 0.02、关闭辐射（`:545-556`）。
5. **没有插件系统/Mod 钩子**：扩展点是源码级（新增 Processor）与 MCP/Desc 级（外部代理编辑 Desc/参数）；服务器上的社区内容只有 `.sim`/`.genome` 数据文件，不支持脚本模组。

### 7.3 端到端调用链（示例 A：用户在编辑模式下“画一团流体”）

1. 鼠标事件 → `CreatorController`（`source/Gui/Impl/CreatorController.h:32-62`）收集笔刷点；`CreatorService::createFreehandStroke/createDisc/...` 生成 `ContentDesc`（CPU 侧 `ObjectDesc` 列表和连接关系）（`source/Data/CreatorService.h:40-52`）。
2. `_SimulationFacade::addAndSelectSimulationData(ContentDesc&&)`（`SimulationFacade.h:34`）→ `SimulationFacadeImpl.cpp` → `EngineWorker::addAndSelectSimulationData`（`EngineWorker.cpp:136-148`）：`getMaxIds()` → `NumberGenerator::adaptMaxIds` → `assignNewEntityIds()`（CPU 侧重算 ID）→ `DescConverterService::convertDescriptionToTO`（`DescConverterService.cpp`，约 1.8k 行）生成 `TOs`（带 `numObjects` 等指针和扁平堆字节）。
3. `_SimulationCudaFacade::addAndSelectSimulationData`（`SimulationCudaFacade.cu:256-269`）：把 `TOs` 拷到设备（`copyDataTOtoGpu`，`:873-892`），`estimateCapacityNeededForGpu` 计算需要多少对象槽与堆字节（`DataAccessKernels.cu:1338-1388`），必要时 `resizeArrays`；`removeSelection`；`DataAccessKernelsService::addData` 调 `cudaSetCellAndParticleDataFromTO`/`cudaSetGenomeDataFromTO`/`cudaSetCreatureDataFromTO`（`DataAccessKernels.cu:1095-1147`），`EntityFactory` 在堆上分配并填充 `Object/NeuralNet/Creature/Genome`，并 `cudaAdaptNumberGenerator` 抬升 ID 计数；`syncAndCheck()`；`updateSpawningPointsPresent()`、`updateStatistics()`。
4. 渲染下一帧：`SimulationRenderer::draw` → `updateGeometry(view)` → `_SimulationFacade::tryCopyBuffersFromCudaToRenderer` → GPU 线程 `copyBuffersFromCudaToRenderer`（`SimulationCudaFacade.cu:152-181`）：`correctPositionsForRendering`（按可见矩形与环面偏移修正）、`getNumRenderObjects`（8 个提取内核只写计数器，`GeometryKernelsService.cu:106-135`）、`geometryBuffers->updateNumObjects`；若 `isMemoryShareable()` 则 `_cudaGeometryBuffers->importSharedMemory`（导入 Vulkan 导出的 NT handle/fd，`CudaGeometryBuffers.cu:45-73`）并由 CUDA 直接写进 Vulkan 顶点/索引/光追缓冲；否则退化为设备缓冲 + D2H + `upload` 暂存。随后 `restorePositions`。
5. Vulkan 在命令缓冲中执行 `_RenderGraph::execute`（`RenderGraph.cpp:49-97`）：先 `geometryBuffers->prepareForRendering`（中转时把 staging 拷到 device buffer），然后按当前参数选择光栅图或光追图（`SimulationRenderer.cpp:194-200`）逐 pass 绘制到屏幕。

### 7.4 端到端调用链（示例 B：生物繁殖触发一次基因组变异并影响走后代的统计）

1. 每 6 tick 的细胞功能段：`collectCellTypeOperations` 把就绪的构造器细胞入队（`CellProcessor.cuh:39-59`）→ `cudaNextTimestep_constructor_mutate`（blockDim=16，即 `NEURAL_NET_INPUTS`，`SimulationKernels.cu:156-167`，用 `__shared__` 复制 `SimulationData` 避免每线程把参数结构拷到栈）→ `ConstructorProcessor::checkReadyAndMutate`（`ConstructorProcessor.cuh:121-154`）检查触发与能量（`checkHostEnergyAndRequestExternalEnergyIfNeeded`）→ `mutateCell` → `mutateGenome`（`:314-343`）：若 `createsNewCreature` 且 `creature->mutationState == NotMutated`，则 `atomicExch` 置为 `Mutated`、`EntityFactory::cloneGenome` 克隆到堆、`MutationProcessor::applyMutations`（`MutationProcessor.cuh:111-203`）跑 `applyMutations_meta`（若开启）与全部节点/基因级突变（每个 block 16 线程协作：lane 0..11 各管一个神经输出行、0..5 管连接权重、整基因操作按 lane 轮转、`atomicAdd_block` 累加变异量），之后 `updateAccumulatedMutationsAndLineageId` 更新累计值并可能 `createLineageId()`，`data.mutatedGenomes.tryAddEntry(clonedGenome)`。
2. 同一功能段稍后 `launchGeneGraphKernels`（`SimulationKernelsService.cu:58-65`）：5 个内核（blockDim=16，每 block 处理一个基因组）依次执行 `voidNodesUnreachableFromLastNode`、`removeCyclesNotThroughRoot`、`removeUnreachableGenesFromRoot`、`limitGenesWithSeparation`、`updateTransitiveNumCells`（`GeneGraphProcessor.cuh`、`SimulationKernels.cu:205-246`），确保变异后的基因组仍是一棵从根可达、无环、节点规模可计算的构造图。
3. `constructor_construct`（blockDim=1，每 block 一个构造器细胞）→ `constructCell` → `findOrCreateNewCreature`/`tryConstructCell` → `EntityFactory::createCellFromNode` 在堆上造出带该基因组的 `Cell`，`Creature::generation` 在克隆生物时递增。
4. 后续 tick：新细胞的信号、能量与攻击结果被 `SimulationStatistics` 统计，每 10 tick 以 `LineageIdMap` 汇总后读回 CPU，`StatisticsService::addDataPoint` 写入 `_lineageStates[lineageId]` 时间线（`StatisticsService.cu:62-70`）。当 `accumulatedMutationsInLineage > 0.25`，下一次变异时其 `lineageId` 变为新值，从此在统计窗口里表现为新谱系。
5. 保存：用户 `Ctrl+S` → `MainLoopController` 发 `SaveSimulationRequest` 给 `_PersisterWorker`（`PersisterWorker.cpp:210-240`）：工作线程先调用 `_SimulationFacade::getSimulationData()`（读回整世界 Desc）、`getStatisticsHistory().getCopiedData()` 等填入 `SimulationDesc`，`SerializerService::serializeSimulationToFiles` 用 `zstd::ofstream`（多线程 level 13）写 `.sim`（`SerializerService.cpp:1928-1946`）。

---

## 8. 性能优化、并发与 GPU

### 8.1 并行层次：单 GPU、单流、单工作线程

- **线程模型**：主线程（UI + Vulkan 渲染）、`EngineWorker` GPU 线程、`PersisterWorker` 持久化线程、MCP HTTP 服务线程（`McpServer` 内 `std::thread _thread`，`McpServer.h`）、以及 UI 侧的 3 个 `TaskProcessor` 轮询（`MainLoopController.cpp:93-95`）。**没有多 GPU 协同**：`checkAndReturnGpuInfo` 只选一块卡（排序键 `(discrete, computeCapability, totalGlobalMem, multiProcessorCount)`，`SimulationCudaFacade.cu:809-830`），且要求计算能力 ≥ 7.5（`:836-838`）；`README.md` 明确 ALIEN 在同一块卡上计算和渲染。
- **单 CUDA 流 + CUDA Graphs**：`SimulationKernelsService` 只有一个 `_stream`（`cudaStreamCreate`，`SimulationKernelsService.cu:23`），所有 timestep 内核按序入流；GC 与几何提取走默认流。**没有跨流并发、没有持久内核**——每一步末尾 `cudaStreamSynchronize`（`:228`），每 10 步一次 `resizeArraysIfNecessary`（`SimulationCudaFacade.cu:948-951`）和参数/外能读回（`cudaMemcpy` externalEnergy，`SimulationParametersUpdateService.cu:80-88`）。
- **网格规模**：`numBlocks = max(1024, 128 × SM数)`（`KernelLaunchSettingsService.cu:46-51`）。对 A100/H100 级（108–132 SM）约 13,824–16,896 blocks，而接口默认值恰为 `numBlocks = 16384`（`KernelLaunchSettings.h:5`）。每个内核的 `blockDim` 按工作量手工指定（8/16/64/128/32 等，`SimulationKernelsService.cu:94-171`）。`fluidWarpsPerBlock` 不写死，而是启动时跑 `cudaOccupancyMaxActiveBlocksPerMultiprocessor` 对 `cudaNextTimestep_physics_calcFluidForces` 遍历 1..16 warps/block，选“驻留 warp 数最大且 tie 取最小 block”的配置（`KernelLaunchSettingsService.cu:53-68`）。
- **Profiler**：debug 模式下每个内核 `cudaDeviceSynchronize` 后计时写 `KernelProfiler` + `KernelTracer`（`KernelLauncher.cuh:29-47`）；`reportProfilingContext` 记录 GPU 名、SM 数、显存、`objects (used/capacity)`、`objects per block`、流体内核寄存器/共享内存/驻留 warp 表等（`SimulationCudaFacade.cu:1003-1072`）。

### 8.2 两类核心并行模式

1. **线程划分（system thread partition）**：`calcSystemThreadPartition`（`Base.cuh:62-65`）——每个线程以 `blockDim*gridDim` 步长跨线遍历，适合无共享的逐实体更新（摩擦、老化、状态迁移、能量流、结构操作处理）。
2. **块划分（block partition）**：`calcBlockPartition`（`:67-79`）——每个 block 拿一段连续区间，block 内线程用 `calcThreadBlockPartition`（`:101-113`）再切；用于需要 `__shared__` 跨线程协作的 pass（`ObjectGrid::set_block`、`CleanupPointerArray`、`NeuronProcessor::calcSignal`（一个 warp 一细胞循环）、构造器/传感器/攻击者/通信器（一个 block 一细胞））。
3. **warp 划分**：`calcWarpPartition`（`:83-99`）——一个 warp 处理一个对象，`blockDim` 必须是 32 的倍数；SPH 流体计算 `calcFluidForces` 用 `warpIndexInBlock = threadIdx.x / 32` 与 `MAX_FLUID_WARPS_PER_BLOCK=16` 的共享数组（`ObjectProcessor.cuh:145-169`）。**一个 warp 内用 32 个 lane 并行扫邻域、`cg::reduce` 归约出压力/粘性/密度**（`:194-287`），避免了逐邻域原子加，只有与固体交互时才 `atomicAdd` 到固体 `tempValue1`。`EnergyProcessor::moveParticleAndBounceOffSolids` 用 8 线程 `cooperative_groups::thread_block_tile<8>` 扫“连接线段”求最早碰撞（`EnergyProcessor.cuh:131-211`）。

### 8.3 物理与算法上的优化要点

- **SPH 邻域扫描**：以对象所在整数格为中心，扫描半径 `ceil(smoothingLength*2)` 的方格（流体平滑长度 ×2，`ObjectProcessor.cuh:166`），先 `isCellInRange` 用“格到点最短距离平方 ≤ cutoff²”剪掉角落（`:119-124`），再用浮点乘法 `calcScanPos` 避免 GPU 上昂贵的整数除法（`:128-140`）；每条链最多读 10 个 `LightObject`（一次 40 字节向量化加载，`:205`）。**每对象每次邻域扫描的代价 O((2·2h+1)²·10) 量级**。
- **显式压力用上一帧密度**：`cellPressure = objectDensity`（`ObjectProcessor.cuh:252-255`）注释明说 “using the density from last time step”；避免了同帧内全局密度归约的同步。重叠修正 `minObjectDistance/5` 按邻域累加（`:236-239`）。
- **时间换空间的减法**：力与角力的反作用力都用 `atomicAdd` 写 `tempValue1.as_float2`（`:542-545`），角度只有在 `timestepMod3 == 0` 才计算（`SimulationKernelsService.cu:90`），内摩擦与刚性簇同样每 3 步一次。
- **密度网格**：`DensityGrid` 以 8×8 槽分色计数（每色 8 位，支持 10 色），传感器查询 O(1)（`DensityGrid.cuh:36-69`），但**每槽每色 8 位最大 255**，靠 object 数量级的槽粒度避免溢出（[推断] 这是隐含上限）。
- **运算符特化与迭代不变量**：`performEnergyFlow` 每步只处理每个细胞与 `connections[timestep % numConnections]` 的一个邻居，并利用 `60` 是所有可能连接数（1..6）的公倍数把 64 位取模换成 32 位（`CellProcessor.cuh:294-310`）；`layer` 权重计算内联在 `ParameterCalculator`；`copyChannels` 用 `float4` 两次拷贝 8 通道（`Base.cuh:394-401`）；`NeuronProcessor` 用 `#pragma unroll` 16 维点积并按 `laneId < 12` 每线程算一行（`NeuronProcessor.cuh:180-218`）。
- **对象-连接数上限 6**：既限制 `Object` 大小（`connections[6]` 内联 96 字节），也让 `calcConnectionForces` 的最坏情况可预期；同时 `Object` 32 字节对齐，保证“对象头部永不跨 32 字节扇区”（`Entities.cuh:663`）。

### 8.4 代价与可观测的瓶颈

- **参数分层求值成本**：每个位置相关的参数都要循环 `numLayers`（≤20）并算环面距离、权重（`ParameterCalculator.cuh:40-52`）；在 `calcFluidForces` 中 `cellFusionVelocity`、`applyFriction` 的摩擦、`CellProcessor::decay` 的最小能量/死亡概率/最大年龄都是**逐对象、每个参数一次 20 层循环**。这意味着开启 20 层时热路径常数显著抬升；默认 `numLayers = 0` 时循环零次。
- **同步点**：每 tick 一次 `cudaStreamSynchronize` + GC 后的 1 字节 D2H + 每 10 tick 的统计读回与 `resizeArraysIfNecessary` 的多次 `cudaMemcpy`（`getNumEntries_host` 等）以及 `cudaMemcpyToSymbol` 参数更新检查（只在参数变化时）。**单步无法与下一 tick 流水**。
- **对象大小 ≈500B 的内存带宽**：每个对象每 tick 在 `updateGrids`、`fillGrids`、`applyFriction`、`structuralOperations` 等多遍扫描中都被整块读出写回；`Object` 体积大是 8.3 中“邻域只读 40B LightObject”和“Cell 字段按缓存优化排序”的直接原因。
- **性能量级（文档可核对数字）**：内置文档给出典型世界对象数 39K（Matrix/Base）～259K（Vortices/Base）（`resources/docs/watch-a-world.md`），并说明“At 500 time steps per second, one million time steps take about half an hour”（`resources/docs/watch-a-world.md:116`）；`RELEASE-NOTES.md` 5.0.0-beta.10 写 “engine: faster simulation of large worlds”，但仓库中**没有可复现的 TPS 基准或硬件对照表**（`KernelProfiler` 只在 debug 模式产出）。因此“百万粒子实时”只能视为设计目标/自述，而非可验证结论。
- **其它可核实的小优化**：`cudaNextTimestep_constructor_mutate` 把 `SimulationData` 拷进 `__shared__` 避免每线程栈拷贝（`SimulationKernels.cu:158-164`）；`cudaPreparePointerArraysForCleanup` 等单线程 kernel 用 `LaunchConfig{1,1}`；`getNumEntries_host()` 这类 D2H 在渲染/宿主路径上多处出现（`EngineWorker::measureTPS` 仅用原子量，不涉及）。
## 9. 存档、序列化、数据驱动与 Mod

### 9.1 文件格式与版本策略

| 文件 | 内容 | 实现 |
| --- | --- | --- |
| `*.sim` | 完整模拟：对象、能量粒子、生物与基因组、模拟参数、统计历史、时间步、视图中心/缩放 | `SimulationDesc` → `SerializerService::serializeSimulationToFiles`（`SerializerService.cpp:1928-1946`），`zstd::ofstream`（level 13、多线程 ≤8 worker，`ZstdStream.h:20-26`）包裹 cereal `PortableBinaryOutputArchive`；先写版本字符串 `Const::ProgramVersion`，再写 `SimulationDesc`（`serializeSimulation`，约 `:1928` 前段） |
| `*.genome` | 单个基因组 | 用一个“构造器细胞包住基因组”的 `ContentDesc` 再走同一 `serializeDescription`（`SerializerService.cpp:2010-2030`、`wrapGenome/unwrapGenome`）：**基因组文件就是只有一个构造器细胞的模拟描述** |
| `*.settings.json` | 一组模拟参数（含层与辐射源） | `boost::property_tree` JSON，键由 `SerializationKey(id, "name")` 常量表定义（`SerializerService.cpp:34-120`、`serializeSettings` `:2274`） |
| 剪贴板/程序化内容 | `ContentDesc` 片段 | `serializeContentToFile` 同一容器（`:2122-2135`） |
| `*.flight.json` / `*.png` / `*.mp4` | 相机路径 / 图片 / 视频 | `source/Video`、`Rendering/Interface/PictureService` |

**版本校验**：`deserializeDescription` 先读版本串，再 `VersionParserService::isVersionValid`（格式须为 `major.minor.patch` 或 `major.minor-alpha/beta.N`，`VersionParserService.cpp:13-36`），再 `isVersionOutdated`——**主版本号低于当前（5）即拒绝**，另外对 `4.0-alpha.0/1` 特判拒绝（`:67-81`）；`RELEASE-NOTES.md` 明确写 “simulation and genome files of version 4 can no longer be loaded”。即 ALIEN 的策略是**不做迁移、直接版本闸门**（大版本间格式断代），"新版本读旧版本"只在同一 major 内相对宽松（不比较 minor/patch）。序列化字段用带稳定数字 ID 的 `SerializationScope`/`SPLIT_SERIALIZATION` 宏逐成员读写，默认值由 `defaultObject` 提供以便省略缺省字段（`SerializerService.cpp:1860-1925`），这给同 major 内增字段留了余地。

### 9.2 确定性、快照与回放

- **非确定性**：见 6.6，随机数来自主机 `rand()` 表 + 原子游标，多线程并发顺序导致每次运行不同；文档也承认（`resources/docs/evolution.md:50`）。
- **快照/回放**：`TemporalControlService`（`source/Engine/Interface/TemporalControlService.h`）用 `ContentDesc` 保存：
  - “上一步”最多 20 个（`MaxNumPreviousTimesteps = 20`），单步前 `createSnapshot()` 整世界深拷贝（`TemporalControlService.cpp:9-17`）；
  - `Flashback` 单份，加载世界时自动创建（`createFlashback`，`:40-47`），可回退所有对象与时间步（不撤销部分参数修改，文档 `watch-a-world.md` 有说明）。
  - 这不是事件溯源或增量回放，而是**全量描述快照**，成本与对象数成正比；`calcSnapshot` 走 `_SimulationFacade::getSimulationData()`（整世界 FROM GPU），所以 20 步回溯只适合暂停状态（单步执行），与源码调用点一致（`calcSingleTimestep` 只在暂停时由 UI 调用）。
- **联机/云端**：无多人同步协议；`PersisterWorker` 负责上传/下载 `.sim` 到自建服务器（`NetworkService`、`LocalLibraryService`），保存时生成 `prefix_<timestep>[-i].sim` 文件名（`PersisterWorker.cpp:197-207`）。

### 9.3 数据驱动与 Mod

- **参数 UI 由规格表驱动**：`SimulationParametersSpecification.h` + `SpecificationEvaluationService`/`SpecificationFilterService` 为每个参数声明文字、范围、单位、所属标签、是否专家项、是否按颜色/按层/按源显示，GUI（`SimulationParametersMainWindow`、`SpecificationGuiService`）与 MCP 的 `get/set_simulation_parameters`（`McpParameterTools.cpp` 13 个工具）都读同一规格——**加参数只写一处结构 + 规格**。
- **无脚本 Mod**：没有 Lua/Python 嵌入式脚本；用户可扩展的内容只有 `.sim`/`.genome`/`.settings.json`/`.flight.json` 和 `resources/docs` 文档；外部自动化通过 MCP（JSON-RPC over HTTP）或 `alien-cli` 驱动（见 10.3）。
- **AI 代理工具面**：`McpTools/Impl` 共 **15 个工具文件、76 个 `McpTool{}` 定义**（自统计），分 6 组（`McpToolsFacadeImpl.cpp:154-167`）：Temporal control（8）、Simulations and files（4+3）、World editing（创造 9、选择 10、编辑 10、缩放/倍增 3、批量 1、基因组 4、基因组编辑 2）、Inspection and view（4+4）、Simulation parameters（13）、Documentation（1）。工具分两类：`handler` 同步直返，或 `deferredHandler` 回调（`McpServer.h:31-45`）；`McpToolExecutor` 在主循环线程的 `_pendingTasks` 队列里执行（`McpToolExecutor.cpp:24-33,79-102`），把“MCP 线程收到请求”转成“UI/引擎线程上安全地调用 Facade”，并以 50ms 轮询 future 同步返回（`:88-101`）。`McpServer` 用 cpp-httplib 在 `POST /mcp` 提供 JSON-RPC（协议版本 `2025-11-25/2025-06-18/2025-03-26`，`McpServer.cpp:22-24`），默认端口 8765（`McpServer.h:49`），在 `alien-cli --mcp` 与 GUI 控制台模式均可用（`resources/docs/files.md`）。

---

## 10. 表现层与交互/网络

### 10.1 几何提取与 CUDA–Vulkan 互操作

**渲染数据流**（`_SimulationCudaFacade::copyBuffersFromCudaToRenderer`，`SimulationCudaFacade.cu:152-181`；`GeometryKernelsService.cu`）：

1. 先 `correctPositionsForRendering`：把周期世界的对象平移到一个“以可见区域为中心、大小为世界尺寸”的副本区间，保证边界无缝（`GeometryKernelsService.cu:30-42,91-97`）；提取完再 `restorePositions`（`:99-104`）。断点异常时 `catch (...) { restorePositions; throw; }`（`SimulationCudaFacade.cu:174-177`）。
2. 两遍提取的理由：`getNumRenderObjects` 只写 10 个计数器（对象/流体粒子/位置/线索引/三角索引/选中对象/连接箭头/攻击事件/爆炸事件/阴影网格节点，`GeometryBuffers.h:11-24`），主机读回后 `geometryBuffers->updateNumObjects(numRenderObjects, request.shadowGrid)` 按需扩容（最小容量 `{100000,100000,1000,10000,100000,100000,100000,10000,10000,10000}`，`GeometryBuffers.h:161`）；再 `extractObjectData` 真正写顶点与索引（`GeometryKernelsService.cu:137-219`）。
3. **视锥裁剪**：`GeometryExtractionContext{visibleTopLeft, visibleBottomRight, cullingMargin}`，`cullingMargin = max(10, 所有颜色 maxBindingDistance)`（`GeometryKernelsService.cu:21-28`），可见区域外的对象只进入 `cudaExtractShadowGrid` 的阴影累积网格（双线性分摊各对象的圆盘面积/色调到节点，供光追光照用，`GeometryBuffers.h:101-127`、`GeometryKernelsService.cu:211-218`）。
4. **顶点格式**（`GeometryBuffers.h:26-89`）：`ObjectVertexData{pos[3], color[3], state(int: 位域 0..7 细胞类型 / 8..15 对象类型 / 16 孤立), highlightIntensity, activity, digestion, food(u32: 低 24 位猎物颜色、高 8 位进食/胃填充)}`；`FluidParticleVertexData{pos[3](z: 0 能量粒子 / 1 流体), color[3], glow, vel[2]}`；另有 `LocationVertexData`、`AttackEventVertexData`、`DetonationEventVertexData`、`ShadowGridNodeData`（定点数缩放 `FixedPointScale=1024`）。
5. **固体轮廓平滑**：`SolidOutlineSmoothingPasses = 4` 遍 `cudaSmoothSolidOutlines` 交替在顶点数据与临时位置间平滑（`GeometryKernelsService.cu:16-19,153-155`）；`GeometryKernels.cu` 里还有圆盘/描边/发光/胃填充渲染值的逐帧平滑（`ActivityResponseTimesteps=30.0`、`DigestionResponseTimesteps=20`、`StomachEmptyingTimesteps=300` 等常量，`GeometryKernels.cu:20-31`）。
6. **零拷贝路径**：Vulkan 侧把 10 类几何缓冲创建为带 `VkExternalMemoryBufferCreateInfo` 的可导出内存（Windows `VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT`，Linux `OPAQUE_FD_BIT`；`VulkanContext.cpp:36-40,201-260,973-995`），导出 `SharedGeometryMemory{win32Handle/fd, allocationSize, dedicatedAllocation}`（`GeometryBuffers.h:167-173`；`VulkanGeometryBuffers.cpp:35-38` 调 `VulkanContext::exportMemory`）。CUDA 侧 `cudaImportExternalMemory` + `cudaExternalMemoryGetMappedBuffer` 导入（`CudaGeometryBuffers.cu:12-43,45-73`），按 `allocationId` 缓存导入，只在缓冲重分配时重新导入。**前提**：Vulkan 物理设备与 CUDA 设备相同且扩展可用（`VulkanContext.cpp:847` `_memorySharingSupported = sameGpuAsEngine && hasExtension(...)`），启动时 `isSharedMemoryWorking` 写 0xA5 图案并从 Vulkan 侧读回验证（`GeometryKernelsService.cu:59-89`）；失败或 `--no-interop` / 不同 GPU 时走 `allocateDeviceBuffers` + `copyDeviceBuffersTo`（经主机 `std::vector<uint8_t>` 中转，`CudaGeometryBuffers.cu:75-103`；`Main.cpp:39-57`）。
7. **Vulkan 渲染**：`VulkanContext` 要求 Vulkan 1.3（`VulkanContext.cpp:29`）、geometry shader 支持与首选 GPU UUID 匹配（`:820-840`）；`SimulationRenderer` 支持两套 `RenderGraph`：光栅图（`createRasterGraph`，约 20+ 步，含 metaballs、blur、glow 多级降/升采样、tone mapping、background、grid lines、选中对象、连接箭头、细胞类型覆盖、去噪等，`SimulationRenderer.cpp:463-760`）与可选光追图（`createRayTracingGraph`，VK_KHR_acceleration_structure + ray_query，`VulkanContext.cpp:43-47`、`SimulationRenderer.cpp:962`）；`isRayTracingActive` 决定选图（`:189-200`）。光追出图默认 16 帧抖动累积抗锯齿（`NumRayTracedPictureFrames = 16`，`:26`）。渲染布局中间格式 `R16G16B16A16_SFLOAT`、屏幕格式 `R8G8B8A8_UNORM`（`RenderGraph.cpp:13-16`）。UI 用 Dear ImGui（`Gui/Impl` 不含图形 API 代码，由 `Rendering` 按帧提交 ImGui DrawData；`source/Rendering/Impl/VulkanFrameRenderer.*`）。
8. **BD 性能取舍**：`GeometryKernelsService` 与 `SimulationKernelsService` 各用 `launchKernelOnDefaultStream` 同步发射，无 graph 缓存；提取发生在每帧渲染时，引擎线程在 `tryCopyBuffersFromCudaToRenderer` 中以 500ms `FrameTimeout` 获取访问权（`EngineWorker.cpp:62`），若 GPU 线程长时间不可达则本帧跳过更新（`SimulationFacade.h:24-30` 的接口注释）。

### 10.2 UI 与实验工具（源码可核对）

- `source/Gui/Impl` 244 个文件/42k 行：主窗口 `AlienGui.cpp`（3,976 行）、`MainLoopController.cpp`（状态机 FirstTick→LoadingScreen→FadeOut→FadeIn→OperatingMode→ScheduleExit→Exiting，`MainLoopController.h:66-79`）、菜单栏、空间/时间控制窗、`StatisticsWindow`、`InspectionWindow`（1,501 行，逐对象/生物/基因组检查）、`EditorController`/`CreatorController`（选择、移动、旋转、复制粘贴、施加力、画笔/矩形/六边形/圆盘/线/曲线/多边形、图片转图案 `CreatorService::createPatternFromImage`，`CreatorService.cpp:347`）、`GenomeWindow`/`GenomeTabWidget`/`GeneGraphWidget`/`NeuralNetEditorWidget`（1,257 行，神经网络编辑）、`MutationRatesDialog`、`SimulationParametersMainWindow`、`BrowserWindow`（云端与本地库浏览）、`RecorderWindow`/`RecorderController`（相机路径与录屏）、`DocumentationWindow`（内置 Markdown 文档，F1）。
- **基因组实时预览**：`PreviewWidget` 把编辑中的基因组拆成子基因组（`GenomeDescEditService::createSubGenomesForPreview`，`PreviewWidget.cpp:99`），生成 `PreviewDesc` 并 `setPreviewData` 到专属预览世界，按帧 `calcTimestepsForPreview(duration, detailSimulation)` 并 `getPreviewData` 取回（`PreviewWidget.cpp:130,145,167`）；“细节模拟”模式额外跑信号、肌肉和 void（`SimulationKernelsService.cu:325-339`），且预览模式下构造器最多造一个子代并把种子移走（`ConstructorProcessor.cuh:303-306` 的 HACK 注释）。预览世界固定 10000×200、最多 500 细胞（`EngineConstants.h:32-34`），因此重建与步进成本可控。
- **内置文档**：`resources/docs/` 24 个 `.md`（约 3,213 行），`contents.md` 定义目录，`MD4C` 渲染；文档即 UI 内的“教程 + 参考”。

### 10.3 CLI、云端与网络

- `alien-cli`（`source/Apps/Alien-cli`）：`-i/-o/-t`（步数）、`--mcp/--mcp-port`、`-u/-p`、`--upload-name/--upload-interval`、`-d`、`--plain`（`resources/docs/files.md`、`CommandLineParser.cpp`）。`SimulationRunner::calcTimestepsWithLiveOutput`（`SimulationRunner.cpp:55-113`）采用**自适应分块**：以 100ms 状态刷新为目标，按块耗时缩放下一块大小（`calcNextChunkSize`，`MaxChunkGrowth=4`，`:23-35`），每块内 `calcTimesteps(chunk)` 一次提交多步以摊薄 CPU 侧同步与统计读回开销——这是无渲染长跑的关键技巧；同时也说明界面/CLI 的统计每 100ms 才刷新。
- 云端后端 `source/Server/main.py`（Python FastAPI + SQLAlchemy）：用户/资源/点赞/活跃模拟器计数接口（`/reportactivesimulator`、`/getactivesimulatorcount` 等，`main.py:363-376`），供浏览器上传/下载与社区功能；`Dockerfile` 打包 `alien-cli` 供云 GPU 运行（`README.md`、`resources/docs/files.md`）。
- 网络层 `source/Network`：`NetworkService`（HTTP 客户端）、`McpServer`（本地 MCP HTTP 服务）、资源树/校验。**没有游戏状态同步/预测回滚**。

---

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：ALIEN 是 GPU 粒子沙盒，不是网格世界模拟；以下按“机制→为什么→落地要点→锚点→适配代价”给出可搬运的部分，并标注直接照搬会碰壁之处。

### Must（强烈建议借鉴）

1. **“描述层 / 传输层 / 运行时层”三层数据模型** — 为什么：编辑器、存档、AI 工具（MCP）、云上传都只碰 `*Desc`（稳定 ID、可 JSON、可校验），GPU 内部布局可以随时为性能重构而不破坏外部契约；ALIEN 5.0 甚至借此彻底换了基因组与细胞类型体系。落地要点：`EntityDesc{id, type, pos, vel, ...}` + `Converter(Desc↔TO)` + `GameState`（SoA/AoS 由引擎自选）；外部 API 永远用 ID 寻址。锚点：`source/Data/Descs.h:19`、`source/Engine/Impl/Kernels/TOs.cuh:545`、`source/Engine/Impl/SimulationFacadeImpl.cpp:136-161`。适配代价：中——需写双向转换并保证 ID 唯一（ALIEN 有 `hasUniqueIds()` 校验，`EngineWorker.cpp:152`）。
2. **固定步长 + 分频系统 + “配置键缓存”式调度** — 为什么：世界模拟必须可暂停/单步/倍速/回溯；把变化频率低的系统按 `tick % N` 分频，并让整步计划按“相位/开关组合”缓存，可把每帧的调度开销降到一次查表。落地要点：`SimulationKernelsService::buildGraphConfig`（3×2×2×2 键）→ 在 CPU 版即“预编译的 SystemPipeline 模板”；细胞/智能体决策以固定间隔（ALIEN 是 6 tick）执行。锚点：`SimulationKernelsService.cu:68-81,198-233`、`EngineConstants.h:21`。适配代价：低。
3. **统一网格分桶 + 粗粒度位图做邻域/可见性查询** — 为什么：百万级实体的局部交互（碰撞、感知、攻击、渲染裁剪）都要邻域查询；ALIEN 的“整数格链表 + 粗层位图 + 面积掩码 + 块内并行扫描”在 GPU 上可复用，在 CPU 上可退化为 `DenseGrid<SmallVec>`。落地要点：见附录 B 的 `ObjectGrid/OccupancyGrid/DensityGrid` 参数；WorldBox-like 的 cell 网格尺寸（如 32×32 或 8×8）同理。锚点：`ObjectGrid.cuh:38-73,196-203`、`OccupancyGrid.cuh:13-95`。适配代价：低–中。
4. **“删除=标记空槽，周期压缩 + 稳定 ID”** — 为什么：并行/批量删除不能立刻搬动内存；稳定 ID 让外部引用（选中、检查窗、MCP 命令、存档）不失效。落地要点：`alive` 标记或 `nullptr` 槽 → 每 tick/每 N tick 局部压缩指针数组 → 高水位时整块压缩；外部只用 `id` + 查找表。锚点：`GarbageCollectorKernelsService.cu:16-44`、`GarbageCollectorKernels.cuh:29-64`、`ObjectConnectionProcessor.cuh:196-212`。适配代价：中。
5. **“能量分级（可用能/原料能）+ 守恒外能池 + 回收/辐射”经济模型** — 为什么：ALIEN 的开放演化靠“没有免费午餐”：攻击/肌肉/构造/注入都要花能量且以粒子形式回到世界；外能池可设上限使总能量守恒；这比 WorldBox 式“凭空生成资源”更能形成长期生态闭环。落地要点：`usable/raw`、`Digestor` 转化、`externalEnergy` 双精度池 + 按颜色流入限额（`prepareExternalEnergyInflow` 按需求比例缩放，`SimulationKernels.cu:179-203`）。锚点：`Entities.cuh:564-622`、`EnergyProcessor.cuh:417-522`。适配代价：中。
6. **可进化参数（meta-mutation）与谱系统计的去重/降采样** — 为什么：如果要做“宏观历史/文明演化”，谱系表 + 自适应时间线压缩是可直接搬运的“历史记录”方案（每时间线 ≤1000 个样本、超限两两平均、灭绝即删历史）；再配合“突变率本身可突变”，无需 fitness 函数也能产生适应。锚点：`SimulationStatistics.cuh:12-126`、`StatisticsService.cu:122-170`、`MutationProcessor.cuh:2430`。适配代价：中（WorldBox-like 的“文明”可把 `lineageId` 换成 factionId）。

### Should（值得考虑）

7. **“基因组=基因图(基因→节点)”而非平面属性表**：`Node` 承载一个实体类型 + 神经网络 + 可选构造器；`Gene` 承载形状/刚度/连接距离；构造器按 8 种形状程序化摆放节点并自动连接（`ShapeGenerator.h`、`ConstructorProcessor.cuh:378-420`）。对 WorldBox-like 的“建筑/生物模板程序化生成”很有参考价值；配合 `GeneGraphProcessor`（可达性/去环/传染细胞数）保证程序化结果可建造。锚点：`Genome.cuh:312-338`、`GeneGraphProcessor.cuh:34-202`。适配代价：高（需自写构造器与清理器）。
8. **每实体小神经网络 + 邻接加权求和 + 记忆/遥测输入**：适合“每个市民/每栋建筑有简单可进化的决策器”；ALIEN 用 int8 权重压体积、用 `TRIGGER_THRESHOLD` 门控记忆更新（`NeuralNetWeight.h`、`NeuronProcessor.cuh:143-221`）。在 CPU 上可批量矩阵乘；WorldBox-like 若实体数上万需 SIMD/批处理。适配代价：中。
9. **带“空间异质性层”的参数系统**：`BaseLayerParameter`（基值+最多 20 个圆形/矩形层，核心区带不透明度、外部平滑淡出）+ 层速度（移动的生态区）+ `ColorVector/Matrix` 按颜色定规则（食物链、转换）。可直接用于“气候带/污染区/魔法区”等区域效果。锚点：`ParameterCalculator.cuh:40-180`、`SimulationParameters.h:62-84`。适配代价：低–中。
10. **渲染与模拟解耦：只传“可见区域+裁剪边界”的几何缓冲；共享内存优先、回退中转**：对自研引擎，CPU 模拟则直接传结构化顶点缓冲（ALIEN 的 `ObjectVertexData` 字段位域设计可抄）；若将来上 GPU，`cudaImportExternalMemory` + `parity 检查` 模式可参考。锚点：`GeometryBuffers.h:26-143`、`GeometryKernelsService.cu:59-89`、`CudaGeometryBuffers.cu:45-73`。适配代价：中。
11. **AI 代理/MCP 工具面**：把“创建、查询、参数修改、时间控制、保存/加载、文档检索”做成受控工具，工具在主线程队列执行并返回结果（`McpToolExecutor.cpp:79-102`）；对自研游戏的“AI 导演/自动化测试/关卡生成”极有借鉴。锚点：`source/McpTools/Impl/`、`McpServer.h`。适配代价：中。
12. **存档策略：版本闸门 + 同 major 内字段号序列化 + 压缩**；以及“基因组文件=单细胞描述”的包装技巧（`.genome` 复用 `.sim` 容器）。锚点：`SerializerService.cpp:1928-1970,2010-2050,2256-2272`、`VersionParserService.cpp:67-81`。适配代价：低。

### Nice（锦上添花）

13. **内置文档（Markdown 资源 + 内容索引）作为游戏内帮助**；14. **预览沙箱复用同一模拟内核**（编辑器内小世界 10000×200）；15. **调试模式逐核计时（KernelProfiler）与崩溃追踪**；16. **记录/回放式“上一步/Flashback”快照**；17. **CLI 自适应分块步进**（100ms 目标，`SimulationRunner.cpp:23-35,55-113`）用于长跑/云实验。

---

## 12. 避坑、失败教训与未竟之处

以下全部来自源码/文档的直接证据，并给出触发条件：

1. **GC 被排除在 CUDA Graph 之外，且每 tick 一次同步 D2H 判定** — 证据：`// Garbage collection cannot be part of the graph due to dynamic behavior`（`SimulationKernelsService.cu:231`）；`cudaCheckIfCleanupIsNecessary` 写设备 bool 后 `cudaDeviceSynchronize()+copyToHost`（`GarbageCollectorKernelsService.cu:27-29`）；整堆压缩也走 `launchKernelOnDefaultStream` 并逐步同步。**触发**：每 tick 无条件执行；意味着每步至少两次同步，无法把 CPU 参数/统计更新重叠进 GPU 队列。**教训**：把“条件分支”做成设备侧持久队列/工作列表，而不是每步读回布尔。
2. **`applyCataclysm` 是空实现但仍暴露在公开 Facade 与 CLI 管线** — 证据：`cudaApplyCataclysm` 函数体整段被注释（`EditKernels.cu:722-753`），但 `SimulationFacade::applyCataclysm`（`SimulationFacade.h:86`）、`SimulationCudaFacade::applyCataclysm`（`SimulationCudaFacade.cu:188-195`）仍存在且按 `power` 循环发射空内核并 `syncAndCheck`。**触发**：任何按名称调用“灾变/大灭绝”的脚本或外部工具会“成功但无效果”，且白白同步 power 次。**教训**：删除或显式抛 `NotImplemented`。
3. **结构操作队列满时静默丢弃（可能丢连接/丢删除）** — 证据：`scheduleAddConnectionPair` 不检查 `tryAddEntry` 返回值（`ObjectConnectionProcessor.cuh:74-84`）；`scheduleDeleteConnectionPair` 满时直接 `return`（`:103-114`）；容量启发式 `maxStructureOperations = 1000 + objects/2`（`SimulationKernels.cu:27`），每细胞类型操作队列容量 = 对象数（`:28`）。**触发**：高连接翻涌（大量粘连/撕裂/死亡同时发生）或对象数骤降。后果：某条删除连接丢失→原本应断开的连接残留；某条新增丢失→融合延迟。**教训**：队列满要记计数/告警或重试到下一 tick，容量按“最坏每对象事件数”设计而非按对象数。
4. **每个整数格只保留最多 10 个对象链接（`level < 10`）** — 证据：`ObjectGrid::set_block` 的链接循环 `for (level=0; level<10; ++level)` 到 10 次即停（`ObjectGrid.cuh:63-68`），遍历同样 `level < 10`（`:134,178,212`）。**触发**：[推断] 当一格内对象 >10（高密度堆叠、导入重叠数据、极小世界/极大对象）时，超出的记录不进入邻居扫描，传感器/攻击者/融合/防重叠都“看不见”它们。**教训**：链表深度上限必须显式校验/告警，或改用多级/可扩容链。
5. **`Object::getConnectionIndex` 找不到时返回 0**（`Entities.cuh:698-707`，`//CUDA_CHECK(false);` 被注释）— **触发**：几何/连接在构造过程中被并发修改导致查找失败时，调用方（如 `continueConstructionOnBranch` 用其拿 `lastToHostConnectionIndex`，`ConstructorProcessor.cuh:581-583`）会误改 0 号连接。**教训**：查找失败应返回 -1 并显式处理。
6. **`HashMap::contains` 最多探测 10 步（注释明写 Workaround）** — 证据：`for (int i = 0; i < 10; ++i ...)  // Workaround: 10 is set to avoid too long runtime`（`HashMap.cuh:61,79`）。**触发**：装载率高或哈希碰撞多时返回假阴性（“存在”被当作不存在）。**教训**：有界探测必须配合装载率上限或扩容。
7. **`processSpawnedSeeds` 中的 `return` 而非 `continue`** — 证据：`if (constructor.diesAfterOffspring() && hasSpawnedSeedFailed(data, object)) { returnEnergyToExternalPoolAndDie(data, object); } else if (...) {...}` 之后是 `return;`（`ConstructorProcessor.cuh:113-114`）——单线程按步长遍历多个对象时，一旦遇到一个失败的分离种子就 `return` 出整个内核调用，**跳过该线程负责的其余对象**。**触发**：存在多个待处理种子且其中有失败/到龄的。后果：这些对象本 tick 的 `processSeparatingSeed`/`processBoundConstructor` 被跳过，下一 tick 才可能处理（[推断] 属于遗漏 bug 或已知容忍的延迟；测试未覆盖）。**教训**：循环体内的提前退出优先 `continue`。
8. **预览模式的 HACK 直接改物理位置** — 证据：`// HACK for preview mode: Do not construct more than one offspring + move seed away`（`ConstructorProcessor.cuh:303-306`），`object->pos.y += PREVIEW_HEIGHT/3`。**触发**：任何在预览世界复用构造逻辑的改动都会被这一分支影响；且预览与正式模拟共用内核导致的“特判”会持续累积。**教训**：预览特判应显式参数化而非散落 HACK。
9. **构造器使用 `LaunchConfig{numBlocks, 1}`（每 block 仅 1 线程）** — 证据：`SimulationKernelsService.cu:134`、`ConstructorProcessor::construct` 开头 `if (threadIdx.x != 0) return;`（`ConstructorProcessor.cuh:156-160`）。这是为了用 block 独占做锁与串行构造，但意味着 `numBlocks`（≥1024）之外的构造器会串行排队，且网格有 1024–16k 个 block 时大量 warp 空转。**触发**：对象数量大、构造器多（每 6 tick）。**代价**：构造成为周期性尖峰，而非均摊。**可迁移教训**：全局串行资源（如“唯一建造队列”）应改为设备工作队列而非“一 block 一线程”。
10. **硬上限与静默截断**：`MutationProcessor` 的 `MaxNodesPerGene=2000`、`MaxGenes=1000`、`MaxMutatedConcatenations=100`（`MutationProcessor.cuh:26-28`）；`ConstructorHelper::MaxNumCellsToSupply = 1'000'000`（`ConstructorHelper.cuh:9`）；`MAX_OBJECT_CONNECTIONS=6`；`MAX_LAYERS=20`、`MAX_SOURCES=40`；`MaxInspectedObjects = 20`（`InspectedEntityIds.h:7`）；`LineageIdMap::Capacity = 1<<18`。**触发**：超限后变异/构造/检查窗口被截断或不生效，且多数没有用户可见错误。**教训**：对外可编辑的容量上限要有验证与提示（ALIEN 在 `ParametersValidationService`/`DescValidationService` 做了一部分）。
11. **单步回溯成本与全量快照**：`TemporalControlService` 每次单步都 `createSnapshot()` 深拷贝整个 `ContentDesc`，队列最多 20（`TemporalControlService.h:17,30-37`、`TemporalControlService.cpp:9-17`）。**触发**：大世界（259K 对象）暂停后连续单步，内存与拷贝耗时线性增长；也说明 `getSimulationData()` 会走 GPU 读回与 O(N) 容量估算（`cudaEstimateCapacityNeededForTO_step1/2`，`DataAccessKernels.cu:1240-1336`）。**教训**：若要“倒带 20 步”，应做命令日志/增量快照而非全量拷贝。
12. **DensityGrid 每槽每色 8 位计数**（`DensityGrid.cuh:52-65,85-89`）：一槽 8×8=64 位置，每色计数最多 255；在极端密集（>255 个同色自由细胞挤在 64 格内）时计数会回绕，导致传感器密度读数错误。**触发**：[推断] 高密度实验场景。**教训**：窄位域计数需溢出处理或更宽字段。
13. **随机表体积与一次性开销**：主随机表 `1<<25` 个 int ≈ 134MB + 次表 ≈ 4MB，在 `SimulationData::init` 里同步 `cudaMemcpy`（`SimulationData.cu:28-29`、`CudaNumberGenerator.cuh:25-40`）；且每次打开预览/新模拟都要建两套 `SimulationData` 及其随机表（预览也有 `SimulationData::init`）。**触发**：低显存卡（且 README 要求 ≥ compute capability 7.5）。**代价**：基础显存常驻 ~140MB+，`_cudaPreviewData` 另有 `PreviewCapacityGpu`（10k 对象/10k 粒子/10MB 堆，`SimulationCudaFacade.cu:64`）。
14. **文档与代码不一致**：`README.md:50` 写 “15 cell types”，但 `CellType_` 枚举实际只有 14 个值（`CellType_Base`..`CellType_Void`，`CellType_Count` 是哨兵；`CellTypeStrings` 也是 14 项，`CellTypeConstants.h:46-81`）；5.0 已把 Constructor 从细胞类型改为细胞的可选能力（`RELEASE-NOTES.md` 5.0.0-beta.0）。README 还把“millions of particles in real time”当亮点，但文档给出的预置世界对象数是 39K–259K、典型速度量级 500 TPS，无法从仓库核对百万粒子实时。**教训**：以源码枚举为准，不把 README 营销语当结论。
15. **性能预算依赖编译期/结构体尺寸断言**：`static_assert(sizeof(CellTypeData)==32, "... a larger size enlarges every cell by 16 bytes")`、`static_assert(sizeof(LightObject)==40)`（`Entities.cuh:422,874`）、`static_assert(alignof(Object) <= 32)`（`:792`）。一旦加字段破坏断言，必须重新评估内存带宽与缓存布局；`AGENTS.md` 还提醒“结构体/常量内存/内核 `.cuh` 改动必须 clean rebuild，否则陈旧内核残留会让弱测试误通过”。**教训**：对内存热点结构做尺寸门禁是好实践，但要配套“每对象字节预算”的文档。
16. **不要照抄的部分**：
    - 不要照搬 `SimulationData` 里“每个细胞类型一个队列数组 + 每 tick `prepare` 手工重置”的硬编码结构（新增类型要改多处 `prepare`/`launchTimestepKernels`/`collectCellTypeOperations`）；轻量架构可用注册表。
    - 不要照搬 `getConnectionIndex` 返回 0、有界 HashMap 探测、静默丢弃队列这些“省事但不安全”的默认值。
    - 不要照搬“每步全量快照”的回溯与“每 tick 一次 D2H 同步”的 GC 判定。
    - 不要在没有 GPU 预算的世界模拟里照搬“GPU 上 AoS 大对象+指针堆”：CPU 缓存不友好，应改为 SoA/索引句柄。

---

## 13. 关键源码导读路径

1. `source/Engine/Impl/Kernels/Entities.cuh:664-791` — `struct alignas(32) Object` 与 `Cell/NeuralNet/Creature/SpawningPoint` 全部字段；`:832-858` 的 `LightObject`（40 字节邻域镜像，`static_assert`）。
2. `source/Engine/Impl/Kernels/SimulationData.cuh:19-67` + `SimulationData.cu:4-57,128-148` — `SimulationData` 容器清单、随机表初始化（1<<25/1<<20）、指针/粒子数组 7:3 混合扩容公式。
3. `source/Engine/Impl/SimulationKernelsService.cu:83-174` — 一个 timestep 的 ~50 个内核顺序与 `blockDim`；`:198-233` CUDA Graph 缓存与 GC 位置；`:68-81` `CudaGraphConfig` 键构造；`:250-355` 预览内核图。
4. `source/Engine/Impl/Kernels/SimulationKernels.cu:20-47` — `cudaNextTimestep_prepare` 的队列容量启发式与每 tick 重置；`:156-203` 构造器变异/构造/外能注入内核。
5. `source/Engine/Impl/Kernels/ObjectProcessor.cuh:143-352` — SPH 流体-细胞力（warp 协同扫描、核函数、融合）；`:480-554` 弹簧+角力+撕裂；`:640-707` 辐射；`:86-99` 三次样条核函数 `calcKernel`。
6. `source/Engine/Impl/Kernels/ObjectConnectionProcessor.cuh:74-212` — 结构操作队列与 5 步提交；`:307-418` 连接插入的角度扇区算法；`:474-493` 删除连接。
7. `source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-221` — 12×16 神经网络前向（邻接加权、记忆门控、遥测输入、`[-2,2]` 钳制）；`:101-119` 触发语义。
8. `source/Engine/Impl/Kernels/ConstructorProcessor.cuh:273-428` — 子代构造入口、`mutateGenome` 克隆+变异、`createConstructionData` 形状生成；`:430-665` 新分支/续建与连接改写；`:755-872` 构造能量与外部能量请求；`:874-979` 种子失败/应激活/死亡归还能量。
9. `source/Engine/Impl/Kernels/MutationProcessor.cuh:111-203` — 变异总流水线（节点→基因→岩出/压缩→整基因）；`:204-284` 神经/连接突变；`:2430-2574` 元突变；`:2576-2599` 累计变异与谱系分裂。
10. `source/Engine/Impl/Kernels/GeneGraphProcessor.cuh:34-149,151-202,204-250` — 不可达节点置 void（并查集）、根可达基因、根外环检测。
11. `source/Engine/Impl/Kernels/CellProcessor.cuh:129-255` — 细胞状态机与头部 `frontAngle` 传播；`:289-404` 能量流（`timestep % 60` 技巧）；`:440-503` 衰亡判定。
12. `source/Engine/Impl/Kernels/EnergyProcessor.cuh:110-183,186-258,260-394,417-522` — 粒子近固体/远固体两路更新、线段反弹、合并/吸收、高能粒子分裂、粒子→自由细胞、外能池取能。
13. `source/Engine/Impl/GarbageCollectorKernelsService.cu:16-44` + `GarbageCollectorKernels.cu:15-57,186-322` — 纯指针数组压缩 vs 高水位整堆压缩、指针重映射步骤。
14. `source/Engine/Impl/SimulationCudaFacade.cu:152-181,256-285,928-1001,1074-1099` — 渲染缓冲拷贝、TO 注入流程、主步进循环内统计/参数/扩容节拍、参数变更下发布。
15. `source/Engine/Impl/EngineWorker.cpp:399-433,687-718,627-685` — GPU 工作线程循环、UI 抢占握手、TPS 计量与限速/同步渲染。
16. `source/Engine/Impl/Kernels/CudaGeometryBuffers.cu:12-103` + `source/Rendering/Impl/VulkanContext.cpp:847` — CUDA/Vulkan 外部内存导入导出与回退。
17. `source/Engine/Impl/Kernels/DataAccessKernels.cu:1240-1388` — TO 容量估算（遍历生物/基因组/记忆条目）与 GPU 侧容量估算；`:1002-1056` 区域读回。
18. `source/Persister/Interface/SerializerService.cpp:1928-1970,2256-2272` + `source/Persister/Interface/ZstdStream.h:20-26` — `.sim` 压缩与版本校验；`source/Persister/Impl/PersisterWorker.cpp:210-260` 保存请求工作线程。
19. `source/McpTools/Impl/McpToolsFacadeImpl.cpp:143-178` + `source/McpTools/Impl/McpToolExecutor.cpp:79-102` — 76 个工具的分组装配与主线程队列执行。
20. `source/Rendering/Impl/SimulationRenderer.cpp:71-200,463-720,962` — 光栅/光追图选择、几何更新钩子；`source/Rendering/Impl/RenderGraph.cpp:49-97` 渲染图执行。

---

## 14. 局限与未验证项

- **未运行任何程序/测试**：受任务纪律限制，未执行 `EngineTests.exe`（GPU 集成测试 150 秒）、未做性能基准；“百万粒子实时”只能标注为项目自述。所有 TPS/对象数为文档数字（`resources/docs/watch-a-world.md`）或源码常量推算。
- **浅克隆历史**：`git log` 仅 1 条提交，无法统计提交频率、贡献者活跃度或从历史 diff 验证设计演进；版本演进依据 `RELEASE-NOTES.md` 与 `ProgramVersion`。
- **未逐行通读的子系统**：`MutationProcessor.cuh` 2,625 行只精读了总流水线、神经/连接突变、节点增删/trim/元突变与累计谱系段；`CellTypeProperties/Geometry/Customization/Constructor` 等具体变异函数（约 `:285-620, 800-989, 1062-1165, 1533-2305`）仅看函数签名与结构，未逐条核表达式。`SensorProcessor.cuh` 885 行只精读了头 340 行与 620-760 行（射线生成、遮挡/固体细分、打包），未精读 `relocateLastMatch`（`:341-405`）与 `matchEnergy/matchCreature` 全部细节。`ConstructorProcessor.cuh` 420-979 已读主要分支，`:750-820` 的 `calcReservedEnergyToProvide` 一带部分跳读。`GeometryKernels.cu` 1,162 行只读了常量与内核清单，未读 `cudaExtractObjectData` 内部颜色/描边算法。`McpTools` 76 个工具只统计了数量与分组，未逐个核对 Schema。`Gui` 42k 行只读了 `PreviewWidget`、`StatisticsWindow`、`MainLoopController` 与若干控制器的结构。`Rendering` 的 81 个着色器与光追 Step（`RayTracingSteps.cpp` 104 行、`RayTracingComputePipeline.cpp`）未展开。`Server/main.py` 仅看路由与头 60 行。`Video`、`ConsoleUi` 未读。`DescConverterService.cpp`（1,791 行）未精读，仅根据接口与调用点描述其职责。
- **推断项汇总**：`ObjectGrid` 单格 10 链上限对超密场景的影响（12.4）为 `[推断]`；`DensityGrid` 8 位计数回绕为 `[推断]`；`processSpawnedSeeds` 的 `return` 是否有意为之标为 `[推断]`（更可能是 bug 或已知延迟）；“对象 ≈500 字节”来自源码注释（`:831`）而非编译器 `sizeof` 实测；`Object` 的字段偏移为按声明顺序推算，未考虑编译器对齐填充（实际由 32 字节对齐与成员自身对齐决定，完整大小以编译期为准）。
- **文档/代码不一致处**：README 的 “15 cell types” 与枚举 14 项（`CellTypeConstants.h:46-63`）；`README.md:31-33` 的“数百万粒子实时”与内置文档 39K–259K 对象、500 TPS 量级不在同一数量级（粒子网格压缩/合并后对象与“粒子”语义不同，无法据此核对）。`SimulationKernelsService.cu:231` 注释写明 GC 不能进图，与 README 无冲突。
- **可验证但本次未验证的风险**：`cudaApplyCataclysm` 空实现是否被 UI 隐藏（`EditKernels.cu:722-753` 全注释，但 `SimulationFacade.h:86` 仍声明；是否存在 UI 入口本次未在 GUI 中追到底）；`applyMutations_connections` 的 `MAX_OBJECT_CONNECTIONS` 6 个连接权重对只有 0..5 连接的对象是否总有意义（固定数组长度 6，多出的无副作用）；`MutationProcessor::isRandomEvent` 与 `generateGaussian` 是否在所有设备路径可调用（未见调用点列表完整核对）。
- **与自研 WorldBox-like 的适配判断**：第 11/12 章的迁移建议基于“机制对照”，例如“用 `lineageId` 类比 factionId”“MCP 工具面照搬”属于 `[归纳]`；未评估在 CPU/Unity/Godot 等目标引擎上的实际吞吐。

---

*报告完。所有锚点均为 `repos/24-alien` 下文件在 commit `e3b95be9` 的行号；行号随版本可能偏移，以符号名与路径为准。*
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

