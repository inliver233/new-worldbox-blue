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
