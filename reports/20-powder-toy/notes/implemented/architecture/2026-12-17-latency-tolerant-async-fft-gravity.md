# Agent Note: 延迟一帧的异步 FFT 牛顿引力求解器

Status: implemented

## Problem

The Powder Toy 的“牛顿引力”（玩家用 NGRV/PGRV 工具制造短时引力井）需要根据一张 153×96 的粗格质量分布，求出每个粗格上的引力加速度向量。

直接对每个质量格向所有格求和是 O(N²)（14,688² ≈ 2.16 亿对/帧），在 60 步/秒下不可行；即使改成单帧全算完的 O(N log N) FFT，卷积与两次逆变换也会占掉主线程可观时间并造成帧抖动。同时引力是慢变量：玩家画一个引力井后，多一帧延迟几乎不可感知。

需要在“主线程每帧节奏不被打断”的前提下提供全局引力场，并保证撤销/存档能恢复该状态。

## Decision

引力子系统以 FFT 卷积在独立工作线程中求场；主线程与工作线程通过双缓冲输入/输出交换，**本帧提交的质量分布影响的是后续帧的 `gravOut`**，主线程用 `Wait()` 等上一次计算完成后取回上一帧结果；输入未变时用 `memcmp` 跳过重算。

**数据与尺寸**：

- 输入 `GravityInput{mass, mask}`、输出 `GravityOutput{forceX, forceY}` 均为 `PlaneAdapter<std::vector<T>, CELLS.X, CELLS.Y>`（`src/simulation/gravity/GravityData.h:9-30`），默认 `mask` 全 `0xFFFFFFFF`。
- `blocks = CELLS * 2 = (306, 192)`（2× 填充以减轻循环卷积 wrap-around；注释承认仍会 wrap，`src/simulation/gravity/Fft.cpp:14-16`）。
- `transSize = (blocks.X / 2 + 1) * blocks.Y = 154 * 192 = 29,568`（`:19`）。
- `scaleFactor = -M_GRAV / (NCELL * 4)`，`M_GRAV = 6.67300e-1f`、`NCELL = 14,688`（`:22`、`src/SimulationConfig.h:8,17`）。

**初始化（`GravityImpl::Init`，`src/simulation/gravity/Fft.cpp:136-210`）**：

- 读取偏好决定 FFTW 计划标志：`FftwPlanMeasure`（默认由构建配置给出；非 emscripten 默认 `FFTW_MEASURE`，`src/simulation/gravity/meson.build:1-7`、`Fft.cpp:138-140`）。
- 用 `fftwf_malloc` 分配对齐缓冲；建立 `massForward = fftwf_plan_dft_r2c_2d(192, 306, ...)`、`forceXInverse/forceYInverse = c2r_2d`（`:143-155`）。
- 点质量核：`kernelX[p] = scaleFactor * d.X / |d|³`、`kernelY[p] = scaleFactor * d.Y / |d|³`，`d = p - CELLS`，`d == (0,0)` 时为 0；随后 `r2c` 变换为 `kernelXT/kernelYT`（`:165-183`）。
- 启动线程 `thr = std::thread(...)`（`:186-207`），循环等 `stateCv` 的 `working || shouldStop`；被唤醒且未停止时执行 `Work()`，完成后 `working=false` 并 `notify_one`。

**计算（`GravityImpl::Work`，`:102-134`）**：

```
massBig[CELLS + p] = mask[p] ? mass[p] : 0          // 2x 填充区保持 0
fftwf_execute(massForward)                          // massBigT = r2c(massBig)
forceXBigT[i] = massBigT[i] * kernelXT[i]           // 卷积定理逐频点乘
forceYBigT[i] = massBigT[i] * kernelYT[i]
fftwf_execute(forceXInverse); fftwf_execute(forceYInverse)
forceX[p] = mask[p] ? forceXBig[p] : 0; forceY[p] 同
```

**交换（`Gravity::Exchange`，`:209-238`）**：

```
if !initDone: Init(); initDone = true               // lazy init（会同步耗时）
Wait()                                              // 等 worker 完成上一轮
if copyGravOut: copyGravOut = false; std::swap(gravOut, worker.gravOut)
if forceRecalc || memcmp(worker.in.mass, in.mass) || memcmp(worker.in.mask, in.mask):
    copyGravOut = true
    std::swap(in.mass, worker.in.mass)              // 提交本帧输入，取回 worker 旧输入缓冲
    worker.in.mask = in.mask
    Dispatch()                                      // working=true; notify_one
```

**与模拟的接缝**：

- `Simulation::BeforeSim` 在空气更新之后调用 `DispatchNewtonianGravity()`（`src/simulation/Simulation.cpp:3739`），随后清零 `gravIn.mass`（`:3741-3744`）——质量输入是每帧瞬态的。
- 写入 `gravIn.mass` 的地方只有：读档/粘贴时从 `save->gravMass` 拷入（`Simulation.cpp:319-326`，`hasGravityMaps` 为真）以及 NGRV/PGRV 工具每次笔刷经过时 `gravIn.mass[cell] = strength * ±5.0f`（`src/simulation/simtools/NGRV.cpp:14-18`、`PGRV.cpp:14-18`）。
- `WL_GRAV` 墙及其围成的封闭区域由 `UpdateGravityMask` 用边界 BFS 标记 `mask=0`（`Simulation.cpp:3684-3724`）；`Work` 对 `mask=0` 的格把质量置 0 且输出置 0，所以引力场被“引力墙”屏蔽。
- `EnableNewtonianGravity(bool)` 延迟创建/销毁 `grav`（`Simulation.cpp:3969-3985`）；`ResetNewtonianGravity` 在恢复快照/加载引力图后同步 `gravOut` 并置 `gravForceRecalc=true`（`:3955-3967`）。
- 快照与存档都包含 `gravIn.mass/mask` 与 `gravOut.forceX/Y`（`src/simulation/Editing.cpp:33-36`；`Simulation.cpp:441-447`、`:319-326`）。

**谁在调用 `gravOut`**：`GetGravityField` 的牛顿项（`Simulation.cpp:2117-2121`）、气压相变的 `gravtot`（`:2798-2799`）、`render_gravlensing`（`Renderer.cpp:60-80`）与 `draw_grav`（`:1015-1039`）。

## Alternatives considered

- **主线程同步求解（贪心或全量直接求和）**：实现最短、无并发；但 14,688² 对/帧的 O(N²) 求和不可接受，即使裁剪到一定半径，玩家画多个引力井时仍会成倍增加主循环时间，且没有“延迟隐藏”的余地。
- **主线程同步 FFT**：O(N log N) 可接受，但每次卷积+两次逆变换的固定开销直接压在模拟帧上，且 `FFTW_MEASURE` 计划首次执行会阻塞；异步版把等待分摊到帧间，且 `memcmp` 跳过“质量未变”的帧。
- **使用 GPU compute / OpenCL 求引力**：吞吐最高；但项目是跨平台桌面（Windows/macOS/Linux/Android/Emscripten，`meson.build` 的 host_platform 分支），维护多套 GPU 后端与回退路径的成本、以及驱动差异带来的确定性/兼容问题，在作者看来不划算；目前全仓库没有 GPU 计算代码。
- **每帧都在主线程清零 `gravIn.mass` 并靠“工具每帧重写”维持质量**：与此方案冲突——异步版把“本帧输入”与“上次输入”分开（双缓冲 `swap`），靠 `memcmp` 知道何时需要重算；如果改成同步版，就不再需要 `copyGravOut` 与 `working` 状态机。

## Consequences

- **收益**：
  - 主线程只付出一次 `Wait()`（通常 worker 已算完）+ 两次 `memcmp`（NCELL×4B = 58,752 B 与 mask 同量级）+ 可能的一次指针 `swap`，FFT 计算与计划初始化都在 worker；静态场景（输入不变）零重算。
  - 引力场与主模拟解耦：同屏多个引力井的 FFT 成本与井数量无关；`WL_GRAV` 墙通过 `mask` 实现“引力屏蔽”，BFS 只做一次（`gravWallChanged` 时，`Simulation.cpp:3763-3767`）。
  - 输入/输出都在 `Snapshot` 与 `GameSave` 中，撤销/存读档可以恢复引力状态（除“是否启用”本身不在快照里，见 `Editing.cpp:76-78` TODO）。
- **代价与已知上限**：
  - **一帧延迟**：本帧的 `gravOut` 反映的是上一帧（或更早）的质量；对短时引力井这类工具玩法足够，对需要立即响应的物理（例如用引力牵引同帧碰撞）会不准确 `[推断]`。
  - **首次启用卡顿**：`Exchange` 里 `lazy init` 同步执行 `Init()`（`FFTW_MEASURE` 计划），注释 "this takes a noticeable amount of time; TODO: hide the wait somehow"（`Fft.cpp:213-218`）——首次开启牛顿引力或加载带引力图的存档会有一次卡顿。
  - **循环卷积 wrap-around**：2× 填充只是减轻，不是消除（`Fft.cpp:14-15`）；靠近地图边缘的引力井会有轻微“从另一侧回来”的伪影 `[归纳]`。
  - **状态一致性责任**：快照恢复后必须调用 `ResetNewtonianGravity` 并置 `gravForceRecalc=true`（`Simulation.cpp:3955-3967`）；若将来把 `grav` 的启用状态纳入快照，需要同时处理 worker 的 `working/copyGravOut`。
  - 重访信号：当引力需要与粒子同帧强耦合、或需要支持多种全局势场（光照/湿度/人口流）时，可把此结构抽成通用 `AsyncFieldSolver`，并把首次初始化挪到加载画面/后台预热。

## Verification

- 常量与核：`src/simulation/gravity/Fft.cpp:14-27,165-183`。
- 工作线程与交换：`src/simulation/gravity/Fft.cpp:102-134,186-210,209-251`。
- 每帧派发与清零：`src/simulation/Simulation.cpp:3739-3744,3946-3967`。
- 质量写入点：`src/simulation/Simulation.cpp:319-326`、`src/simulation/simtools/NGRV.cpp:14-18`、`PGRV.cpp:14-18`、`src/simulation/Simulation.cpp:3684-3724`（mask）。
- 快照/存档载入与恢复：`src/simulation/Editing.cpp:33-36`、`src/simulation/Simulation.cpp:441-447`。
- `src/simulation/gravity/meson.build:1-7` 显示 emscripten 下关闭 `FFTW_MEASURE` 的原因（计划计时问题）。
