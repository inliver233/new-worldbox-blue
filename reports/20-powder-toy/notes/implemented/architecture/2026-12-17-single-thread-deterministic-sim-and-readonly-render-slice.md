# Agent Note: 单线程确定性模拟 + 只读切片渲染线程

Status: implemented

## Problem

模拟既要实时、又要可复现：玩家可以随时暂停/单步/撤销重做，存档能够被重新加载并得到一致结果，Lua 脚本能读写任意模拟状态，内置的 `Snapshot::Hash()` 还要能用于校验。

如果把粒子更新拆成多线程分块并行，就会遇到：相邻粒子跨块读写 `pmap` 与 `parts` 的数据竞争、更新顺序依赖导致结果随线程数变化、随机数 `Simulation::rng` 的消费顺序不确定、快照/撤销无法精确复现。另一方面，渲染（`Renderer::render_parts` 对 23.5 万像素加发光/火焰效果）又确实吃掉帧时间，如果和模拟串在同一线程会拉低模拟步频与输入响应。

项目需要一种“模拟保持严格顺序与确定性、同时把渲染移出主线程”的结构。

## Decision

模拟主循环固定在 GUI/模拟主线程上顺序执行；渲染通过复制一份“渲染可见状态”的切片到独立线程；只有少数可延迟的全局求解器（牛顿引力 FFT）使用后台线程。

**确定性模拟（单线程）**：

- 每帧顺序固定为 `BeforeSim → UpdateParticles(0, NPART) → AfterSim`（`src/gui/game/GameModel.cpp:1696-1721`；`src/simulation/Simulation.cpp:3727-3926`）。`UpdateParticles` 按 `i = start..min(end, parts.active)` 顺序遍历（`src/simulation/Simulation.cpp:2295-2297`）。
- 没有可变时间步：`SimulationConfig.h` 的全部物理常量按“每帧一步”定义（`ISTP=2`、`AIR_TSTEPP=0.3f` 等，`src/SimulationConfig.h:32-41`）。
- 随机源为每个 `Simulation` 自有的 `RNG rng`（`src/simulation/Simulation.h:124`），实现是 xoroshiro128+，状态为 `std::array<uint64_t,2>`（`src/common/tpt-rand.h:7-26`、`tpt-rand.cpp:10-24`）；`chance(n,d)` 定义为 `next() % d < (unsigned)n`（`tpt-rand.cpp:44-49`）。
- RNG 状态写入 `Snapshot`（`src/simulation/Editing.cpp:40`、`src/simulation/Snapshot.h:45`）与 `GameSave`（`src/simulation/Simulation.cpp:347`、`src/client/GameSave.cpp:2693-2695`）；`ensureDeterminism` 存档在写出时强制带上压力/环境热（`src/simulation/Simulation.cpp:457-462`）。
- `tpt-rand.h:34-38` 规定：模拟只用 `Simulation::rng`，渲染用 `Renderer::rng`，其它用独立实例或全局 `interfaceRng`。
- `Simulation::UpdateParticles(int start, int end)` 的分段接口用于暂停慢放/调试（`GameModel::UpdateUpTo` 用 `debug_nextToUpdate` 记录进度，`GameModel.cpp:1696-1721`），不是并行分块；`getCoordStackSingleton()` 用 `thread_local` 并注释 "Future-proofing in case Simulation is later multithreaded"（`src/simulation/Simulation.cpp:512-517`），说明当前没有多线程化模拟。

**只读渲染切片 + 渲染线程**：

- `RenderableSimulation` 只包含渲染需要的字段：`vx/vy/pv/hv`、`bmap/emap`、`parts`、`pmap`、`photons`、`signs`、`player/player2/fighters`、`gravIn/gravOut`、`currentTick`、`emp_decor`、`aheat_enable`、`edgeMode`（`src/simulation/Simulation.h:86-116`）。模拟私有状态（`air`、`grav`、`rng`、`portalp`、`wireless`、`gol`、`elementCount`）不在其中（`src/simulation/Simulation.h:118-176`）。
- `class Simulation : public RenderableSimulation`（`src/simulation/Simulation.h:118`）；`Renderer` 只持有 `const RenderableSimulation *sim`（`src/graphics/Renderer.h:84`）。
- `GameView` 维护 `std::unique_ptr<RenderableSimulation> rendererThreadSim`、`std::thread rendererThread`、条件变量 `rendererThreadCv` 与状态 `rendererThreadState`（`src/gui/game/GameView.h:158-181`）；线程循环 `RendererThread()` 在 `GameView.cpp:2735-2753` 等待 `rendererThreadOwnsRenderer`，被唤醒后调用 `RenderSimulation(*rendererThreadSim, false)`。
- 主线程 `DispatchRendererThread()` 做三件事：`ren->ApplySettings(*rendererSettings)`；`*rendererThreadSim = *sim`（基类切片拷贝）；`rendererThreadSim->useLuaCallbacks = false`；然后置 `rendererThreadOwnsRenderer = true` 并 `notify_one()`（`src/gui/game/GameView.cpp:2818-2829`）。
- 启用条件：`ThreadedRenderingAllowed()` 返回 `GetThreadedRendering() && !GetPaused() && !commandInterface->HaveSimGraphicsEventHandlers()`（`src/gui/game/GameController.cpp:1790-1793`）；`OnDraw()` 在允许时走 `StartRendererThread/WaitForRendererThread/AfterSimDraw/DispatchRendererThread` 路径，否则回退到同一线程渲染（`src/gui/game/GameView.cpp:2168-2197`）。
- 元素图形缓存 `SimulationData::graphicscache` 由渲染线程写入、主线程修改元素图形属性时也会写；用 `mutable std::shared_mutex elementGraphicsMx` 保护：主线程写时 `unique_lock`（如 `src/lua/LuaElements.cpp:420`），渲染线程在 `RenderSimulation` 外层加 `std::unique_lock lk(sd.elementGraphicsMx)`（`src/gui/game/GameView.cpp:2152-2157`），注释见 `src/simulation/SimulationData.h:136-143`。

**第三方后台线程**（不碰模拟）：`tasks::Task::Start` 用 detached `std::thread`（`src/tasks/Task.cpp:5-18`）；HTTP 的 libcurl worker（`src/client/http/requestmanager/Libcurl.cpp:145-147,193`）。

## Alternatives considered

- **把 `UpdateParticles` 按粒子区间拆给多个线程并行**：最直接的吞吐提升；但会打破确定性（`pmap/parts` 的读写顺序、`rng` 消费顺序、`Flatten` 结果都随调度变化），与撤销快照/回放/RNG 可复现的既有契约冲突，而且需要把 56B 的 AoS 粒子数据与三张 `int`/`uint` 全图改成同步/分块结构。项目只在接口上预留 `start,end` 分段（`Simulation.h:221`）与 `thread_local` 栈（`Simulation.cpp:512-517`），并未实施。
- **把完整 `Simulation` 对象指针交给渲染线程，用锁保护**：省掉每帧拷贝；但渲染要读 `parts/pmap/photon` 等大量数组，逐字段加锁会把锁竞争摊到热路径，粗粒度锁又会阻塞模拟推进；更糟的是 `Renderer::render_parts` 会回调 `elements[t].Graphics` 并写 `graphicscache`，需要处理重入。项目选择复制只读切片，渲染线程完全不碰模拟可变状态。
- **渲染线程与模拟线程双缓冲交换整个模拟状态（不拷贝）**：理论上零拷贝；需要两套完整的 `Simulation` 状态并处理“渲染滞后一帧/输入回滚”，对 `Scene` 内的 Lua 指针（`player/player2/fighters` 可能被元素代码引用）与 `Part` 下标稳定性要求高；当前实现以一次 memcpy 级拷贝换取简单与安全（见 Consequences 的代价）。
- **把模拟改成事件驱动/按活跃区块（chunk）跳过空区**：可减少空世界的固定成本；但与 `parts` 顺序数组、依赖 `pmap` 全量重建的 `RecalcFreeParticles` 不兼容，是更大的重构。

## Consequences

- **收益**：
  - 单线程顺序 + 可保存 RNG 使模拟可复现：`Snapshot::Hash()`（`src/simulation/Snapshot.cpp:3-45`）能在 Lua 中校验（`src/lua/LuaSimulation.cpp:2010`），撤销/重做能恢复后续随机序列；存档含 `rngState`/`frameCount` 并支持 `ensureDeterminism`。
  - 渲染线程在大多数情况下把绘制从模拟线程剥离；`graphicscache` 让静态元素每帧只查表。
  - 渲染线程只读切片，数据竞争面被压缩到 `elementGraphicsMx` 与 `rendererThreadState/Cv` 几处同步点。
  - 暂停/单步/慢放共用同一分段接口（`debug_nextToUpdate`，`GameModel.cpp:1696-1721`），无需第二套步进逻辑。
- **代价与已知上限**：
  - **每帧整份拷贝**：`*rendererThreadSim = *sim` 走编译器生成的赋值；`Parts::operator=` 只拷贝 `active` 个 `Particle`（`src/simulation/Simulation.h:64-70`），但 `pmap/photons`（2×940,032 B = 1.88 MB）、`vx/vy/pv/hv`（4×58,752 B ≈ 0.24 MB）、`bmap/emap`、`fighters/signs` 都是全量拷贝；按类型大小估算即使在空世界也约 2.2 MB/帧，再加 `active×56B` 粒子，满载 23.5 万粒子时约 15.4 MB/帧 `[推断]`。
  - 渲染线程在 `HaveSimGraphicsEventHandlers()` 为真（Lua 注册了图形回调）或暂停时自动禁用；若脚本触发了图形事件处理器，线程化渲染的全部收益消失。
  - 若要在渲染线程上做“模拟后的同一帧合成”，必须等一帧或与 `rendererThreadResult` 交换（`GameView.cpp:2182-2184`），画面会比主线程模拟晚一小步 `[推断]`。
  - 重访信号：若每帧拷贝时间超过渲染本身、或需要同时对大世界（>10 万粒子）开 Lua 图形回调，应改为“区块级脏拷贝 / 双缓冲交换 / 把渲染并入模拟线程的批渲染”。

## Verification

- 单线程顺序：`src/simulation/Simulation.cpp:2292-2409`、`src/gui/game/GameModel.cpp:1696-1721`。
- 确定性锚点：`src/common/tpt-rand.cpp:10-24,44-49`；`src/simulation/Editing.cpp:40`；`src/client/GameSave.cpp:2693-2695`；`src/simulation/Snapshot.cpp:3-45`。
- 渲染切片与线程：`src/simulation/Simulation.h:86-116,118-176`；`src/graphics/Renderer.h:84`；`src/gui/game/GameView.cpp:2143-2197,2735-2837`；`src/gui/game/GameController.cpp:1790-1793`。
- 锁：`src/simulation/SimulationData.h:136-143`；`src/gui/game/GameView.cpp:2152-2157`；`src/lua/LuaElements.cpp:420`。
