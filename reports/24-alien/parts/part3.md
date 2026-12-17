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
