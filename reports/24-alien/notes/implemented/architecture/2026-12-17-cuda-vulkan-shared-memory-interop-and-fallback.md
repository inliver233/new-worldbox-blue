# Agent Note: CUDA–Vulkan 共享显存互操作及主机内存回退

Status: implemented

## Problem

模拟在 CUDA 上写出可见区域的几何数据（对象顶点、流体粒子顶点、索引、选中/连接/事件顶点、阴影网格），渲染在 Vulkan 上消费这些缓冲；在 10^5 对象规模下，若每帧经主机内存拷贝（D2H + `memcpy` + upload）会浪费 PCIe 带宽与 CPU。另一方面，不是每台机器的 Vulkan 设备与 CUDA 设备是同一块 GPU、或驱动支持所需扩展；且用户可能想要 `--no-interop`。需要一种“零拷贝优先、不可用时正确回退”的方案，并且要能验证互操作真的生效。

## Decision

- **统一契约**：`source/Engine/Interface/GeometryBuffers.h` 定义 10 类缓冲（`GeometryBufferType_Objects … _ShadowGrid`，`:129-143`）与元素布局（`ElementSizes`/`MinCapacities`，`:148-161`）、`_GeometryBuffers` 抽象接口 `isMemoryShareable()/shareMemory(type)/upload/download`（`:176-220`），以及 `SharedGeometryMemory{win32Handle 或 fd, allocationSize, dedicatedAllocation}`（`:167-173`）。另有 `_HostGeometryBuffers` 供无图形设备的测试（`:223-241`）。
- **Vulkan 导出**：`_VulkanGeometryBuffers::isMemoryShareable()` 返回 `_shareable`，`shareMemory(type)` 调 `VulkanContext::exportMemory(buffer)`（`source/Rendering/Impl/VulkanGeometryBuffers.cpp:30-38`）。`VulkanContext` 用 `VkExternalMemoryBufferCreateInfo` 创建缓冲（Windows `VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT` + `VK_KHR_EXTERNAL_MEMORY_WIN32`，Linux `OPAQUE_FD`，`VulkanContext.cpp:36-40,201-260`），取句柄用 `vkGetMemoryWin32HandleKHR` / fd 导出（`:973-995`），并记录 `dedicatedAllocation`。
- **前提条件与探测**：`_memorySharingSupported = sameGpuAsEngine && hasExtension(extensions, ExternalMemoryExtensionName)`（`VulkanContext.cpp:847`），其中 `sameGpuAsEngine` 由首选 GPU 的 UUID 与渲染器选中的物理设备 UUID 比较（`:838-847`）；不同 GPU 时日志提示“rendering data takes the detour over host memory”（`:857-859`）。启动期 `GeometryKernelsService::isSharedMemoryWorking` 用 `cudaMemset(0xA5)` 写共享缓冲、从 Vulkan 侧 `download` 读回并校验（`source/Engine/Impl/GeometryKernelsService.cu:59-89`），`SimulationCudaFacade::isRenderingInteropWorking` 暴露给上层（`SimulationCudaFacade.cu:857-865`）；`--no-interop` 可强制关闭（`source/Apps/Alien/Main.cpp:39-57`）。
- **CUDA 导入与写入**：`_CudaGeometryBuffers::importSharedMemory` 按 `allocationId` 增量导入（`cudaImportExternalMemory` + `cudaExternalMemoryGetMappedBuffer`，`source/Engine/Impl/Kernels/CudaGeometryBuffers.cu:12-73`），随后 `GeometryKernelsService::extractObjectData` 的内核直接写入这些缓冲（`GeometryKernelsService.cu:137-219`）；`correctPositionsForRendering/restorePositions` 在处理环面边界前后平移/还原（`:91-104`），异常路径保证还原（`SimulationCudaFacade.cu:174-179`）。
- **回退路径**：若 `!geometryBuffers->isMemoryShareable()` 或导入失败，`allocateDeviceBuffers` 分配自己的设备缓冲、内核照常写、`copyDeviceBuffersTo` 用 `cudaMemcpy` D2H 到 `std::vector<uint8_t>` 再 `geometryBuffers->upload` 到 staging（`CudaGeometryBuffers.cu:75-103`）；渲染命令中 `_VulkanGeometryBuffers::prepareForRendering` 把 staging 拷到 device buffer 并加内存屏障（`VulkanGeometryBuffers.cpp:63-90`）。
- **每帧两遍提取**：`getNumRenderObjects` 用 10 个计数器内核统计数量（`GeometryKernelsService.cu:106-135`），主机读回后 `updateNumObjects` 必要时重分配（`GeometryBuffers.h:182`、`SimulationCudaFacade.cu:161-163`），`extractObjectData` 再写数据；提取只覆盖 `GeometryExtractionContext{visibleTopLeft, visibleBottomRight, cullingMargin=max(10, max maxBindingDistance)}`（`GeometryKernelsService.cu:21-28`）；可见区外对象进入 `cudaExtractShadowGrid` 供光追阴影（`:211-218`）。

## Alternatives considered

- **始终经主机内存中转（设备缓冲 → D2H → Vulkan staging → device）** — 最强论据：实现简单、与 GPU 品牌/驱动无关、天然可跨卡。被否：每帧数十 MB 顶点流的主机往返是明显带宽与延迟成本；但保留为互操作不可用时的回退路径（`CudaGeometryBuffers.cu:75-103`、`Main.cpp:39-57`）。
- **模拟与渲染都用 OpenGL/CUDA 图形互操作（旧版本路线）** — 最强论据：旧版 ALIEN 曾用 OpenGL + CUDA 互操作（`RELEASE-NOTES.md` 旧版本条目提及“better rendering performance due to OpenGL-CUDA interoperability”）。被否：5.0 改用 Vulkan 1.3 着色器渲染与可选硬件光追（`RELEASE-NOTES.md` 5.0.0-beta.0），需要 storage buffer、geometry shader 与大尺寸纹理；随之改用 Vulkan 外部内存句柄。
- **渲染直接读模拟对象（共享 `SimulationData` 或每帧传全量对象）** — 最强论据：无需几何缓冲布局契约，渲染能做任意效果。被否：渲染线程与 GPU 工作线程分属不同 API/同步域；按可见区提取 + 固定顶点流让渲染与模拟可独立演进，也支持光栅/光追两套管线与 `--no-interop` 测试（`GeometryBuffers.h:26-143`、`SimulationRenderer.cpp:189-200`）。

## Consequences

- **收益**：同卡且扩展可用时零拷贝写入；不可用时自动回退且行为一致（启动图案校验 + `isMemoryShareable` 判定）；缓冲布局是显式契约，光追可从同一 storage buffer 派生场景（`VulkanGeometryBuffers.cpp:9-12` 的用途位含 `STORAGE_BUFFER`）；`_HostGeometryBuffers` 让几何测试无需 GPU。
- **代价与已知上限**：多 10 类缓冲与 `MinCapacities` 常驻显存（`GeometryBuffers.h:161`）；`cudaExternalMemory` 导入缓存依赖 `allocationId`，缓冲重分配时必须重新导入（`CudaGeometryBuffers.cu:53-72`）；`GeometryKernelsService` 在默认流同步发射且与模拟共用 GPU 线程 500ms 获取窗口（`EngineWorker.cpp:28,62`）；`extractObjectData` 是 O(N) 全对象扫描，不是空间索引；Vulkan 1.3 + geometry shader 是硬门槛（`VulkanContext.cpp:29,838-845`）；Windows 上句柄归属与 Linux fd 归属不同（`CudaGeometryBuffers.cu:27-32`），移植时易错。**重访信号**：若渲染成为帧率瓶颈（提取 O(N) 或 pass 数），应给提取加可见区空间剔除或把几何提取与模拟图合并/异步化。
- **迁移到自研**：先定“渲染消费的最小顶点/实例契约”（ALIEN 的 `ObjectVertexData` 位域与 `food` 打包可参考，`GeometryBuffers.h:26-45`），让几何层负责裁剪与 LOD；若未来上 GPU，用外部内存句柄 + 启动自检 + 主机回退三件套。
