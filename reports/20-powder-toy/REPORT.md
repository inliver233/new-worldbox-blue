# 20-powder-toy 深度调研报告：The Powder Toy

> 说明：本报告所有路径均相对于 `repos/20-powder-toy/`；行号取自本地检出的单 commit 快照（commit `b3e723a`），随上游演进可能漂移，但符号名可用于二次定位。凡未在源码或注释中直接写明、由笔者根据代码结构与数量关系推出的内容，均标 `[推断]`、`[归纳]` 或 `[自述]`。

## 0. 元信息与仓库速览

- **项目 / 仓库**：The Powder Toy（TPT），<https://github.com/The-Powder-Toy/The-Powder-Toy>；本地路径 `repos/20-powder-toy`；`git log -1` 得 commit `b3e723a7ad4d21e89c3632305d8d16bc5f3512d5`，提交时间 `2026-12-11T12:23:19+01:00`。仓库为浅克隆（`git log --oneline | wc -l` 仅 1 条），因此无法回溯历史决策，只能基于当前快照判断。
- **版本与构建**：`meson.build:1-9` 声明项目版本 `100.1.402`，要求 meson ≥ 0.64；`meson.build:12-16` 设置 `cpp_std=c++20`、`cpp_rtti=false`、`b_ndebug=true`（release 下关闭标准库断言）。依赖由 `meson.build` 按平台解析：`bzip2`（`meson.build:123-134`，源码内还内置了 `src/bzip2/` 包装）、Lua 5.1/5.2 或 LuaJIT（`meson.build:173-202`）、`libcurl`（`meson.build:219-221`）、`fftw3f` 与 `threads`（`meson.build:227-228`）、`libpng16`（`meson.build:258`）。`README.md:1` 标注 "The Powder Toy - June 2026"。
- **规模**：排除 `.git` 共 859 个文件，其中 `.cpp` 429 个、`.h` 272 个，目录 51 个；`src/` 下 C++ 源码合计约 95,666 行（`.cpp` 81,532 行、`.h` 14,134 行，`wc -l` 估算，含内置 bzip2）。主要目录行数：`src/gui` 27,793、`src/simulation/elements` 24,286（195 个元素实现文件）、`src/lua` 11,750、`src/simulation` 核心（不含 elements）9,055、`src/client` 7,597、`src/common` 5,667、`src/graphics` 3,487、`src/tasks` 444。
- **元素与编号**：`src/simulation/elements/meson.build:1-198` 按固定顺序列出 195 个元素名（从 `NONE`、`DUST`、`WATR` 到 `ROCK`、`LITH`、`RSST`、`RSSS`、`BASE`、`SEED`），`meson.build:201-210` 为其顺序分配整数 ID 并生成 `ElementNumbers.h`；`ElementDefs.h:66,84` 规定 `PMAPBITS = 9`、`PT_NUM = 1 << 9 = 512`，因此元素表虽为 512 槽，实际只占用 0–194。`src/meson.build:208-219` 用 `simulation_elem_ids` 通过 configure_file 生成 `ELEMENT_NUMBERS(X)` 宏表，再在 `ElementClasses.cpp:4-20` 展开调用每个元素的初始化函数。
- **许可证 / 维护状态**：`LICENSE` 为 GNU GPL v3（`LICENSE:1-2`）。最近提交在 2026-12 且 README 标注 2026-06 版本，属于**活跃维护**的开源项目；并非实验或归档仓库。按功能成熟度看，空气、热、电路、GoL、Lua、在线存档均已有完整实现，但代码中仍保留大量 `legacy` 兼容分支与个别 TODO（见第 12 章）。
- **一句话定位**：一个 2D 规则粒子（cellular automata 风格）物理沙盒——在 612×384 的像素网格上放置 195 种元素，附带 153×96 的粗格空气气压/风速/环境热场、相变与温度场、FFT 牛顿引力、电线/逻辑电路、生命游戏、火柴人小人与 Lua 脚本扩展，并围绕“构建机器/地形/爆炸”的玩家创作循环组织联网存档社区。

## 1. 项目定位与架构总览

### 1.1 设计目标与问题域

TPT 要解决的核心问题是：**在单核/少核桌面 CPU 上实时（默认 60 步/秒）模拟数十万像素、近百种相互作用规则，同时保持跨平台可重现**。这带来几条贯穿全代码的硬约束：

1. 模拟必须是确定性的：单线程顺序遍历粒子数组，随机数使用可序列化的独立 `RNG`（`src/common/tpt-rand.cpp:10-24` 实现 xoroshiro128+；`tpt-rand.h:35-38` 的状态可整体存取），随机状态随快照与存档保存（`src/simulation/Editing.cpp:40`、`src/client/GameSave.cpp:2693-2695`）。
2. 网格分两级：像素级粒子/墙/电导网格（612×384）负责离散物质与碰撞；粗格（`CELL=4` 像素）的空气、温度、风扇、引力与阻挡图（153×96，14,688 格）负责连续场 PDE。`SimulationConfig.h:10-11` 的注释写明 "CELL, the size of the pressure, gravity, and wall maps. Larger than 1 to prevent extreme lag"。
3. 可扩展性：元素不是硬编码在巨型 switch 里，而是 195 个独立 `.cpp` 各自实现 `Element::Element_XXX()` 填充一张 `Element` 属性表和若干函数指针钩子；Lua 还能在运行时覆盖这些属性与钩子（`src/lua/LuaElements.cpp:403-470`）。

### 1.2 顶层模块图

```
                     +-----------------------------------------------+
  SDL 事件/窗口  --->| src/PowderToySDL.cpp  EngineProcess() 主循环   |
                     |   Tick()/SimTick()/Draw() + FrameSchedule     |
                     +----------------------+------------------------+
                                            |
                     +----------------------v------------------------+
                     | src/gui/game/GameController / GameModel /     |
                     | GameView (MVC + Observer, 工具/画笔/存档 UI)   |
                     +--------+-----------------------+--------------+
                              |                       |
              +---------------v-----------+   +-------v------------------+
              | src/simulation/           |   | src/graphics/Renderer    |
              |  Simulation (Simulation.h)|<--|  只读 RenderableSimulation|
              |  ├─ Parts (粒子数组)       |   |  render_parts / Walls /  |
              |  ├─ Air (气压/风/环境热)   |   |  air / fire / gravlens   |
              |  ├─ Gravity (FFT 线程)     |   +-------^------------------+
              |  ├─ elements/*.cpp (195)  |           | 渲染线程拷贝
              |  └─ SimulationData(元素表) |   +-------+------------------+
              +--------+------------------+   | GameView::RendererThread |
                       |                      +--------------------------+
          +------------+-------------+----------------+
          |                          |                |
  +-------v--------+      +----------v------+  +------v---------+
  | src/lua/       |      | src/client/     |  | src/debug/     |
  | LuaSimulation  |      | GameSave(OPS1)  |  | 调试叠加层      |
  | LuaElements    |      | http/ 在线社区   |  +----------------+
  +----------------+      +-----------------+
```

### 1.3 目录职责表

| 目录 | 行数(约) | 职责 | 代表文件 |
|---|---|---|---|
| `src/` 根 | 1,200+ | 入口、平台、构建配置、模拟常量 | `PowderToy.cpp`、`PowderToySDL.cpp`、`SimulationConfig.h`、`FrameSchedule.h`、`X86KillDenormals.cpp` |
| `src/simulation/` | 9,055 | 模拟核心：主循环、空气、元素表、存档快照、笔刷编辑 | `Simulation.cpp`(3,988 行)、`Air.cpp`(575)、`SimulationData.cpp`(396)、`Editing.cpp`(1,013) |
| `src/simulation/elements/` | 24,286 | 195 个元素的属性、`update`、`graphics`、`create` 钩子 | `FIRE.cpp`、`WATR.cpp`、`STKM.cpp`(2,002)、`PIPE.cpp`(629) |
| `src/simulation/gravity/` | 251+ | 牛顿引力 FFT 求解器与空渲染实现 | `Fft.cpp`、`Gravity.h`、`GravityData.h`、`Null.cpp` |
| `src/graphics/` | 3,487 | 软件光栅渲染器、像素格式、字体 | `Renderer.cpp`(1,736)、`Pixel.h`、`VideoBuffer.h` |
| `src/gui/` | 27,793 | MVC 界面、工具、对话框、文件浏览、渲染窗口 | `game/GameModel.cpp`、`game/GameView.cpp`、`game/GameController.cpp`、`game/tool/*` |
| `src/lua/` | 11,750 | Lua 脚本接口、事件、可覆盖元素、自定义工具 | `LuaSimulation.cpp`(2,290)、`LuaElements.cpp`(909)、`LuaScriptInterface.cpp`(909) |
| `src/client/` | 7,597 | 存档模型与 OPS1 序列化、HTTP、在线 API | `GameSave.cpp`(2,914)、`SaveFile.cpp`、`http/*` |
| `src/common/` | 5,667 | 字符串、向量、平面适配器、RNG、平台抽象 | `tpt-rand.cpp`、`Plane.h`、`Vec2.h`、`Bson.cpp` |
| `src/tasks/` | 444 | 分离线程的后台任务（下载、缩略图等） | `Task.cpp`、`TaskWindow.cpp` |
| `src/debug/` | — | 调试可视化（粒子、人口、风、表面法线） | `DebugParts.cpp`、`AirVelocity.cpp`、`ElementPopulation.cpp` |

### 1.4 分层边界与入口

- **进程入口**：`src/PowderToy.cpp:246-253` 的 `main()` 转调 `Platform::InvokeMain`，`Main()`（`PowderToy.cpp:252` 起）完成参数解析、`X86KillDenormals()`（`PowderToy.cpp:530-533`）、构造 `SimulationData` 与 `GameController` 单例（`PowderToy.cpp:537-540`），随后进入 `EngineProcess()` 主循环。
- **渲染与模拟的解耦边界**：`Simulation.h:86-116` 定义 `RenderableSimulation`，只含渲染需要的字段（空气速度/气压/环境热数组、`bmap`/`emap`、`parts`、`pmap`、`photons`、`signs`、`player*`/`fighters`、`gravOut`）；`Simulation` 在其上追加 `grav`、`air`、`rng`、`portalp`、`wireless`、`gol` 等运行态（`Simulation.h:118-154`）。`Renderer.h:84` 持有的是 `const RenderableSimulation *sim`，渲染线程只需要只读视图。这是一个“**渲染可见状态 / 模拟私有状态**”的显式切分，比把整个 `Simulation` 暴露给渲染器更利于并发（见第 8、10 章）。
- **实现隐藏**：`Simulation::Factory()`（`Simulation.cpp:2257-2260`）返回 `SimulationImpl`，该类只在 `Simulation.cpp:24-42` 的匿名命名空间中声明，提供 `GetNeighbourhood`、`TransitionPhase`、`MovementPhase`、`UpdateParticles` 四个入口，外部只能通过基类 `Simulation` 调用。
- **依赖方向**：`gui → simulation`、`gui → graphics`、`client → simulation`（`GameSave.cpp` 包含 `simulation/Particle.h` 等）、`lua → simulation`、`graphics → simulation`（仅数据结构与 `SimulationData` 元素表、`ElementGraphics.h` 像素模式），`simulation` 不反向依赖 `gui`（唯一例外是 `Simulation.cpp:12` 包含 `gui/game/Brush.h` 以支持笔刷编辑，见 `Editing.cpp` 的 `Brush const &` 重载）。`simulation/gravity/Fft.cpp:5-6` 反向依赖 `Config.h` 与 `prefs/GlobalPrefs.h` 读取 `FftwPlanMeasure` 偏好。

### 1.4b 全模块覆盖表（逐顶层目录/模块一行）

| 顶层模块/目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/`（根） | 入口、平台层主循环、全局常量、配置模板 | `PowderToy.cpp`、`PowderToySDL.cpp`、`SimulationConfig.h`、`FrameSchedule.h`、`FpsLimit.h`、`X86KillDenormals.cpp`、`Config.template.h` | 是（`SimulationConfig.h`/`FrameSchedule.h`/`FpsLimit.h`/`X86KillDenormals.cpp` 全文；`PowderToySDL.cpp`/`PowderToy.cpp` 分段） | 双 schedule（sim/draw）节拍对齐；denormal 刷零；编译期常量网格 | 双节拍解耦、浮点 denormal 防护 |
| `src/simulation/` | 模拟核心：主循环、元素表、空气、快照、编辑 | `Simulation.cpp/h`、`SimulationData.cpp/h`、`Air.cpp/h`、`Element.cpp/h`、`ElementDefs.h`、`ElementGraphics.h`、`Editing.cpp`、`Snapshot*.cpp/h`、`Particle.h/cpp`、`StructProperty.h`、`Stickman.h`、`Sample.h`、`WallType.h`、`SimulationSettings.h`、`MenuSection.h`、`CoordStack.h`、`BuiltinGOL.h`、`CustomGOLData.h`、`FrameTime.cpp/h`、`AccessProperty.*`、`GOLString.*`、`SaveRenderer.*`、`Sign.*`、`SimTool.*`、`ToolClasses.*` | 是（绝大多数核心文件全文） | 单线程顺序粒子更新；Transition/Movement 两阶段；概率门；掩码/位打包 | 全套底层网格与规则引擎设计 |
| `src/simulation/elements/` | 195 个元素实现（每个 .cpp 一个 `Element::Element_XXX()`） | `WATR.cpp`、`DUST.cpp`、`OIL.cpp`、`GAS.cpp`、`FIRE.cpp`、`SPRK.cpp`、`STKM.cpp`、`FIGH.cpp`、`PLNT.cpp`、`SEED.cpp`、`CLNE.cpp`、`LIFE.cpp`、`PIPE.cpp`、`meson.build` | 部分: 前 11 个中 6 个全文，其余抽读；其余 ~180 个未读 | 属性表 + `update`/`graphics`/`create` 钩子；5×5 邻域随机反应 | “元素=配置+钩子”的扩展范式；跨元素硬编码的教训 |
| `src/simulation/gravity/` | 牛顿引力 FFT 求解器 | `Fft.cpp`、`Gravity.h`、`GravityData.h`、`GravityPtr.h`、`Null.cpp` | 是（全文） | 2× 填充二维实数 FFT 卷积；异步 worker 线程延迟一帧；memcmp 跳过 | 延迟容忍的全局场求解器模式 |
| `src/simulation/simtools/` | 11 个环境/工具笔刷（HEAT/COOL/AIR/VAC/PGRV/NGRV/MIX/CYCL/AMBM/AMBP/WIND） | `HEAT.cpp`、`WIND.cpp`、`meson.build` 等 | 抽读（HEAT/WIND/meson 全文） | `SimTool` 函数指针表；直接改 `temp` 或粗格 `vx/vy` | 工具即数据（同一套画笔/线条/矩形分发） |
| `src/graphics/` | 软件光栅渲染器与像素格式 | `Renderer.cpp/h`、`ElementGraphics.h`、`Pixel.h`、`RasterDrawMethods*.h`、`VideoBuffer.h`、`RendererFrame.h`、`RendererSettings.h`、`Graphics.cpp`、`Gradient.cpp` | 是（`Renderer.cpp/h` 全文；其余抽读） | 位掩码像素模式；graphicscache；火焰累积图；引力透镜 | 低成本 2D 粒子渲染管线与显示模式 |
| `src/gui/` | 全部界面：MVC、工具、对话窗、文件浏览、渲染窗口 | `game/GameModel.*`、`game/GameView.*`、`game/GameController.*`、`game/tool/*`、`game/Brush.h`、`interface/*`、`render/*`、`dialogues/*` 等 | 分段精读（`game/` 核心 + `tool/ElementTool.cpp`；其余目录检索） | Observer 通知；工具分派；渲染线程；撤销历史 | 编辑器工具系统与 UI 解耦思路 |
| `src/lua/` | Lua 脚本 API、事件、可覆盖元素/工具、Socket/HTTP | `LuaSimulation.cpp`、`LuaElements.cpp`、`LuaEvent.cpp`、`LuaScriptInterface.cpp`、`LuaTools.cpp`、`luascripts/` | 抽读 + 检索（`LuaElements.cpp:403-470` 等关键段） | 运行时覆盖 `Element` 属性与 `Update/Graphics/Create` 钩子；BEFORESIM/AFTERSIM 事件 | 面向 mod 的反射式属性桥 |
| `src/client/` | 存档模型、OPS1 序列化、HTTP 社区客户端 | `GameSave.cpp/h`、`SaveFile.cpp`、`SaveInfo.cpp`、`http/*`、`ThumbnailRendererTask.cpp` | 分段精读（`GameSave.cpp` 关键段；头文件全文） | OPS1 头 + bzip2 + BSON；PSv 旧格式迁移；缺失元素映射 | 版本化二进制存档与降级策略 |
| `src/common/` | 基础库：字符串、Vec2、Plane 适配器、RNG、Bson、平台 | `tpt-rand.h/cpp`、`Plane.h`、`Vec2.h`、`String.*`、`Bson.*`、`platform/*` | 是（`tpt-rand.*` 全文；其余检索/引用） | xoroshiro128+ 可存取状态；PlaneAdapter 2D 视图 | 可序列化 RNG；平面容器适配器 |
| `src/tasks/` | 后台任务（线程 + 轮询） | `Task.cpp/h`、`TaskWindow.cpp`、`AbandonableTask.*` | 是（`Task.h`、`Task.cpp` 全文） | `std::thread(...).detach()` + mutex 保护进度字段 + 主线程 Poll | 简单的“主线程轮询后台线程”模式 |
| `src/debug/` | 调试叠加层 | `DebugParts.*`、`ElementPopulation.*`、`AirVelocity.*`、`ParticleDebug.*`、`SurfaceNormals.*` | 仅目录/签名检索 | 调试渲染器实现统一 Draw 接口 | 可插拔调试视图 |
| `src/prefs/` | 全局偏好设置 | `Prefs.cpp/h`、`GlobalPrefs.h` | 未读（仅引用点） | 键值偏好（`FftwPlanMeasure` 等） | 配置中心 |
| `src/resampler/` | 音频重采样（预留/工具） | `resampler.cpp/h` | 未读 | 与模拟无关 | — |
| `src/bzip2/` | 内置 bzip2 流封装（供存档压缩） | `bz2wrap.cpp/h` | 仅引用 | `BZ2WCompress`/`BZ2WDecompress` | 自带压缩封装便于跨平台 |
| `android/` | Android 打包脚本与工程模板 | `build-apk.py`、`powder-jar.py`、`meson.build` 等 | 未读 | gradle/meson 交叉构建 | — |
| `cross-examples/` | 交叉编译 ini 示例 | `mingw.ini`、`macaa64.ini`、`android.ini` | 未读 | meson cross file | — |
| `resources/` | 图标、字体、打包模板、credits 生成 | `font.bz2`、`icon_*.svg`、`gencredits.py`、`to-array.py` | 未读（仅目录） | 资源转 C 数组/打包 | — |
| `subprojects/` | meson wrap 依赖（预编译 tpt-libs 等） | `tpt-libs-prebuilt-*.wrap` | 未读（仅目录） | 预编译第三方库（SDL2/FFTW/Lua…） | 依赖可复现构建 |
| `.github/` | CI 与发布脚本 | `CONTRIBUTING.md`、`prepare.py`、`workflows/` | 未读（仅目录） | GitHub Actions 多平台构建 | — |

### 1.5 一次典型运行的数据流/控制流

1. 平台层 SDL 事件 → `EngineProcess()`（`PowderToySDL.cpp:423-504`）按 `FrameSchedule` 决定是否 `engine.SimTick()` / `engine.Draw()`。
2. `Engine::Tick()` 驱动 GUI 层 `GameController::Update()`（`GameController.cpp:917-950`），后者调用 `gameModel->UpdateUpTo(NPART)`（若模拟在运行）或 `gameModel->BeforeSim()`（暂停时仍刷新 pmap/空气显示）。
3. `GameModel::UpdateUpTo`（`GameModel.cpp:1696-1721`）在 `debug_nextToUpdate == 0` 时调用 `BeforeSim()` → `sim->BeforeSim(true)`；再 `sim->UpdateParticles(0, NPART)`；最后 `AfterSim()`。
4. `Simulation::BeforeSim`（`Simulation.cpp:3727-3912`）先跑 `air->update_air()`、`air->update_airh()`、`DispatchNewtonianGravity()`，然后 `RecalcFreeParticles()` 重建 `pmap`/`photons` 并做寿命衰减、`Parts::Flatten()`，更新墙阻挡图，按需执行堆叠检查、LOVE/LOLZ、WIRE、PPIP、GoL 与无线频道。
5. `SimulationImpl::UpdateParticles`（`Simulation.cpp:2292-2409`）顺序遍历 `parts[0 .. active)`，每个粒子依次做越界/墙判定、风场反作用、邻域快照、速度更新、`TransitionPhase`、元素自带 `Update`、`legacyUpdate`、`MovementPhase`。
6. `AfterSim`（`Simulation.cpp:3914-3926`）处理延迟 EMP 触发器并 `frameCount++`。
7. 绘制时 `GameView::OnDraw()`（`GameView.cpp:2168-2197`）在 threaded rendering 允许时启动/唤醒渲染线程，拷贝 `*rendererThreadSim = *sim` 后渲染到 `RendererFrame`，主线程 `std::copy_n` 到窗口缓冲交 SDL 呈现；鼠标事件则在 `GameView::OnMouseDown` 里调用 `GameController::HistorySnapshot()` → 工具 `Draw` → `Simulation::CreateParts` 直接改写 `parts/pmap`。

## 2. 核心模拟循环与时间调度

### 2.1 平台主循环：SimTick 与 Draw 两条时间线

`src/PowderToySDL.cpp:423-504` 的 `EngineProcess()` 是整个程序的时间驱动器：

- 客户端定时：`clientTickSchedule.HasElapsed(nowNs)` 时执行 `TickClient()` 并 `Arm(10)`（约 100ms 间隔，`PowderToySDL.cpp:427-441`）；FPS 统计每 5ms 更新一次 `engine.SetFps(...)`。
- 事件泵：`while (SDL_PollEvent(&event)) EventProcess(event);`（`PowderToySDL.cpp:449-453`）。
- 绘制节拍：`effectiveDrawLimit = engine.GetEffectiveDrawCap()`，`doDraw = !effectiveDrawLimit || drawSchedule.HasElapsed(nowNs)`（`PowderToySDL.cpp:457-458`）。
- 模拟节拍：取决于 `FpsLimit` 变体（`src/FpsLimit.h:4-18`）：`FpsLimitExplicit` 用 `tickSchedule.HasElapsed(nowNs)`；`FpsLimitFollowDraw` 直接复用 `doDraw`；`FpsLimitNone` 时 `doSimTick` 恒为真（`PowderToySDL.cpp:459-468`）。默认是 `FpsLimitExplicit{60.f}`（`src/FpsLimit.h:33`）。
- `doDraw` 时 `engine.Tick()`（GUI 逻辑 + `GameController::Update()` + 工具/窗口更新），`doSimTick` 时 `engine.SimTick()`，`doDraw` 时 `engine.Draw()` + `SDLSetScreen()`（`PowderToySDL.cpp:469-490`）。
- 帧调度器 `FrameSchedule::Arm(fps)`（`src/FrameSchedule.h:23-36`）把下一次触发时间对齐到 `1e9/fps` 纳秒的时间块边界上（`oldStartTimeBlock + 1`），避免逐帧漂移；`HasElapsed` 用 `nowNs >= startNs`。函数返回距当前时刻的延迟，`EngineProcess` 取 draw/sim 两个延迟中的较小值做 sleep（`PowderToySDL.cpp:492-504`）。

**关键发现**：模拟与绘制是**两条独立节拍**，但通过 `FpsLimitFollowDraw` 与 `FpsLimitExplicit` 两种模式兼容不同刷新率屏幕；默认 60Hz 下二者大致同步。绘制可被 `DrawLimit` 单独限频，而模拟仍按 `FpsLimitExplicit` 跑，此时会出现一个绘制帧内多次 `SimTick`、画面跳步的现象 `[推断]`（依据 `PowderToySDL.cpp:457-464` 两个独立 schedule）。

### 2.2 单一步进 `UpdateUpTo(start, upTo)`

`GameModel::UpdateUpTo(int upTo)`（`GameModel.cpp:1696-1721`）是模拟的“步进函数”：

```cpp
void GameModel::UpdateUpTo(int upTo)
{
    FrameTime::Span span(frameTime.get(), "GameModel::UpdateUpTo");
    if (upTo < sim->debug_nextToUpdate) upTo = NPART;
    if (sim->debug_nextToUpdate == 0) BeforeSim();
    sim->UpdateParticles(sim->debug_nextToUpdate, upTo);
    if (queuedFrames) queuedFrames--;
    if (upTo < NPART) sim->debug_nextToUpdate = upTo;
    else { AfterSim(); sim->debug_nextToUpdate = 0; }
}
```

- **没有可变的 `dt`**：每次 `UpdateParticles` 固定“一步”，物理系数（`ISTP=2`、`AIR_TSTEPP` 等）都是按帧常量。加速靠每绘制帧调用更多步或由 `FpsLimitNone` 不限速跑（`FpsLimit.h:15-18`），减速/慢放靠 `debug_nextToUpdate` 把一个完整步拆到多次 GUI tick 里：`specials/src/simulation/Simulation.cpp:3769` 中 `if (debug_nextToUpdate == 0) RecalcFreeParticles(...)` 就是为分片执行守护的。
- **暂停与单步**：`paused` + `queuedFrames`（`GameModel.h:72-73, 340-352`）实现：`IsSimRunning() { return !paused || queuedFrames; }`；`FrameStep(frames)` 只是 `queuedFrames += frames`（`GameModel.cpp:1222-1225`）；暂停时按下单步会让 `UpdateUpTo` 跑完整一轮后 `queuedFrames--`。`SetPaused(false)` 若发现 `debug_nextToUpdate > 0`（暂停前处于分片慢放中途），会先 `UpdateUpTo(NPART)` 补齐剩余粒子（`GameModel.cpp:1121-1131`），防止状态撕裂。
- **分片调试**：`debug_nextToUpdate` 并非仅为慢放——它也让 `UpdateParticles(start,end)` 对区间 `[start,end)` 幂等执行 `[推断]`，便于调试器逐段检查；`Simulation.h:221` 注释 "Dispatches an update to the range [start, end)." 是这一契约的来源。注意这**不是**多线程分块，当前代码库的粒子更新始终在 GUI/模拟主线程。

### 2.3 一帧内部：BeforeSim → UpdateParticles → AfterSim 的固定顺序

**BeforeSim（`Simulation.cpp:3727-3912`）严格按以下顺序执行**（`willUpdate=false` 暂停态只做部分只读刷新）：

1. `air->update_air()`（`3732-3734`）：先算空气气压/风速，使粒子在下一步能读到本帧最新的 `pv/vx/vy`。
2. `if (aheat_enable) air->update_airh()`（`3736-3737`）：环境热场与空气对流。
3. `DispatchNewtonianGravity()`（`3739`）：把上一帧累积的 `gravIn.mass` 投递给 FFT 线程并取回上次结果；随即清零 `gravIn.mass`（`3741-3744`）。
4. `currentTick++`；`elementRecount |= !(currentTick % 180)`，每 180 步全量重数元素计数（`3753-3757`）。
5. `sandcolour_interface`/`sandcolour` 用 `sin(frameCount*π/180)*20` 计算装饰色波动（`3759-3761`）。
6. 若 `gravWallChanged`，用 `UpdateGravityMask()` 以 BFS 从边界重算哪些粗格受引力影响（`3763-3767`，实现见 `Simulation.cpp:3684-3724`）。
7. `RecalcFreeParticles(willUpdate)`（`3769-3770`）：三张 `memset` 清空 `pmap/pmap_count/photons`，顺序遍历所有粒子重新写入 (type,id) 打包值，统计 `NUM_PARTS`/`elementCount`，并做 `PROP_LIFE_DEC`/`PROP_LIFE_KILL` 的寿命衰减，最后 `parts.Flatten()`（实现见 `3347-3441`）。
8. `emap` 每个粗格减 1（最低 0），并根据 `bmap` 推导 `air->bmap_blockair` / `bmap_blockairh`（`3775-3784`）：只有 `WL_WALL`、`WL_WALLELEC`、`WL_BLOCKAIR` 与未通电的 `WL_EWALL` 阻断空气；再加 `WL_GRAV` 阻断环境热（置 `0x8`）。
9. 以 `rng.chance(1, 10)` 概率或强制标志执行 `CheckStacking()`（`3787-3790`），处理同一像素叠了 >5 个粒子的情况（`3620-3682`）。
10. 特殊系统按元素计数门控：LOVE/LOLZ 9×9 规则阵列（`3793-3860`）、WIRE 的 `tmp=ctype` 复制（`3863-3876`）、PPIP 状态整理（`3879-3890`）、GoL（`elementCount[PT_LIFE]>0 && ++CGOL>=GSPEED` 时 `SimulateGoL()`，`3894-3897`）、无线频道双缓冲移位（`3900-3908`）。

**AfterSim（`Simulation.cpp:3914-3926`）**：清 `debug_mostRecentlyUpdated = -1`；若 `emp_trigger_count` 非零则 `Element_EMP_Trigger(...)`（把元素专属逻辑收回元素文件，注释自嘲 "pitiful attempt at trying to keep code relating to a given element in the same file"，`3920-3922`）；`frameCount += 1`。

**PostSim（`GameModel::AfterSim`，`GameModel.cpp:1734-1739`）**：再向 Lua 发 `AfterSimEvent`；BeforeSim 前发 `BeforeSimEvent`（`GameModel.cpp:1723-1732`）。

### 2.4 单粒子主循环的七个阶段

`SimulationImpl::UpdateParticles(int start, int end)`（`Simulation.cpp:2292-2409`）的内循环是全模拟最热的路径。对每个 `i ∈ [start, min(end, parts.active))`：

1. **空槽跳过**（`2299-2303`），记录 `debug_mostRecentlyUpdated = i`。
2. **离屏处死**：`x < CELL || y < CELL || x >= XRES-CELL || y >= YRES-CELL` 时 `kill_part(i)`（`2310-2314`）——四周留出 `CELL=4` 像素的安全边。
3. **墙内非法粒子处死 / STASIS 冻结 / DETECT 触发**（`2317-2338`）：根据 `bmap[y/CELL][x/CELL]` 的墙类型与粒子 `Properties` 位决定是否 kill（`WL_ALLOWLIQUID` 只留 `TYPE_LIQUID` 等，STKM/STKM2/FIGH 例外）；`WL_STASIS && emap<8` 直接 `continue` 不更新；`WL_DETECT` 触发 `set_emap`。
4. **风场反作用与热空气**（`2341-2355`）：`vx[cell] = vx[cell]*AirLoss + AirDrag*parts[i].vx`（y 同理）。即粒子速度以 `AirLoss` 衰减并叠加 `AirDrag < 0` 的拖动项；`HotAir` 非零时向 `pv` 注入：气体（GAS/NBLE）在 `pv<3.5` 时按 `4.0f*HotAir*(3.5-pv)` 拉高压力，其它元素直接 `pv += 4.0f*HotAir`（BHOL/WHOL 类）。
5. **邻域快照 `GetNeighbourhood(i)`**（`2262-2290`）：读取 8 邻域 `pmap` 到 `surround[8]`，统计 `surround_space`（空格数）与 `nt`（非同类型格数）；非固体且有重力/牛顿引力的粒子在此计算 `pGravX/pGravY`（调 `GetGravityField`）。
6. **速度更新**（`2360-2374`）：`vx *= Loss; vy *= Loss`（SPNG 可动特例除外）；`vx += Advection*vx[cell] + pGravX`；`Diffusion` 非零时加 `Diffusion*(2*rng.uniform01()-1)` 的随机扰动（气体扩散）。
7. **相变 → 元素 `Update` → legacy → 移动**（`2376-2407`）：`TransitionPhase(i, neighbourhood)` 返回是否发生类型转换，若类型变 0 直接跳过；若已发生转换则 `continue`（本帧不再调用新类型的 Update 或移动）；否则调用 `elements[t].Update`（若返回非零则 `continue`）；`legacy_enable` 时再调 `Element::legacyUpdate`；若粒子仍存活且不处于转换态、`vx==0 && vy==0` 则跳过移动，否则 `MovementPhase`。

**顺序的原因与代价**：把“相变”放在元素 `Update` 之前，意味着温度/压力驱动的转换能先于元素自定义逻辑起作用；`transitionOccurred` 后跳过 `Update` 与移动保证“同帧不重复处理”；`legacy_enable` 是一条老版本兼容路径（旧热传导与旧反应表），默认通常关闭 `[推断]`（由 `GameSave` 默认值与 UI 控制，见 `GameSave.cpp:640-644`）。代价是：转换立即返回导致元素失去本帧的 `Update` 机会，元素作者必须清楚这一语义（`FIRE.cpp:61-164` 在 `Update` 里按 `parts[i].type` 分派 FIRE/PLSM/LAVA 就是这种约定的体现）。

### 2.5 分频与概率门（降低平均成本的统一手法）

| 机制 | 位置 | 频率/概率 | 说明 |
|---|---|---|---|
| 元素计数全量重扫 | `Simulation.cpp:3755` | 每 180 步 | `elementRecount |= !(currentTick%180)`，配合增量增删 `elementCount` |
| 叠堆检查 | `Simulation.cpp:3787-3790` | 1/10 帧或强制 | `rng.chance(1, 10)`；`force_stacking_check` 由加载/恢复设置 |
| GoL 代际 | `Simulation.cpp:3894-3897` | 每 `GSPEED` 帧 | `++CGOL >= GSPEED`，`GSPEED` 默认 1（`Simulation.h:143`） |
| 热传导触发 | `Simulation.cpp:2449` | 概率 `HeatConduct*gel_scale / 250` | `rng.chance(int(HeatConduct*gel_scale), 250)` |
| 液态均衡 | `Simulation.cpp:3132-3136` | `Falldown==2 && chance(1,200)` | 且受 `water_equal_test` 开关控制，默认关 |
| 沙色噪声 | `create_part` | 每粒子创建时 | `pretty_powder` 时用 `sandcolour` 正弦干扰 |
| 无线频道移位 | `Simulation.cpp:3900-3908` | `ISWIRE>0` 时逐帧 | 双缓冲 `wireless[q][0]=wireless[q][1]` |
| EMP 衰减 | `Simulation.cpp:3746-3749` | 逐帧 | `emp_decor -= emp_decor/25+2` |

这些概率门都消耗 `Simulation::rng`，因此 **改变 `rng` 消费次数的代码改动会改变所有后续随机结果**——这是确定性维护中最容易踩的隐性耦合 `[归纳]`。

## 3. 世界生成与环境模拟

TPT 没有“世界生成”管线（没有噪声地形/板块/气候生成器）：空白存档即空网格，地形由玩家或存档粒子构成。它真正的“环境模拟”是粗格场 + 粒子规则，下面按子系统拆解。

### 3.1 两级网格与常量

`src/SimulationConfig.h:10-23,32-41` 定义了全部核心尺寸与物理常量：

| 常量 | 值 | 含义 |
|---|---|---|
| `CELL` | 4 | 粗格边长（像素）；`SimulationConfig.h:11` |
| `CELLS` | (153, 96) | 粗格数，`XCELLS*YCELLS = 14,688` |
| `RES` | (612, 384) | 像素网格；`XRES=612, YRES=384` |
| `NPART` | `XRES*YRES = 235,008` | 粒子槽上限 |
| `WINDOW` | RES + (17, 40) = 629×424 | 含工具栏/菜单的总窗口像素 |
| `ISTP` | `CELL/2 = 2` | 运动插值步长（像素/子步） |
| `CFDS` | `4.0f/CELL = 1.0f` | 空气力换算因子（当前 CELL=4 恰为 1） |
| `MAX_VELOCITY` | `1e4f` | 速度上限裁剪（PlanMove） |
| `AIR_TSTEPP` | `0.3f` | 压力对速度的耦合时间步 |
| `AIR_TSTEPV` | `0.4f` | 速度散度对压力的耦合时间步 |
| `AIR_VADV` | `0.3f` | 风速远距平流权重 |
| `AIR_VLOSS` | `0.999f` | 速度耗散 |
| `AIR_PLOSS` | `0.9999f` | 压力耗散 |
| `M_GRAV` | `6.67300e-1f` | 牛顿引力常数（缩放后） |
| `R_TEMP` | `22` | 室温（℃），实际绝对温度加 273.15 |
| `MAX_TEMP/MIN_TEMP` | 9999 / 0 | 温度钳制（`ElementDefs.h:5-6`） |
| `MAX_PRESSURE/MIN_PRESSURE` | ±256 | 压力/速度钳制（`ElementDefs.h:10-11`） |
| `CHANNELS` | `(9999-73)/100+2 = 101` | 无线/传送门温度分频道数（`Simulation.h:24`） |
| `MAXSIGNS / MAX_FIGHTERS` | 16 / 100 | 告示牌与 FIGH 上限（`SimulationConfig.h:29`、`Stickman.h:5`） |

**为什么用 CELL=4**：`SimulationConfig.h:10` 注释直言 "Larger than 1 to prevent extreme lag"。把气压/风速/环境热这类需要 5 点/9 点 stencil 的 CVD 场放在 1/16 的格子上，既能用较低成本做全局扩散，又允许粒子通过 `x/CELL` 采样得到局部风与温度；代价是空间分辨率只有 4 像素（气压显示是 4×4 色块，`Renderer.cpp:1129-1131`）。

### 3.2 空气：压力与速度场（`Air` 类）

`Air.h:7-34` 的字段：`vx/vy/pv/hv` 实际存放在 `RenderableSimulation`（`Simulation.h:100-103`），`Air` 额外持有 `ovx/ovy/opv/ohv` 四个双缓冲、`bmap_blockair`/`bmap_blockairh`、九点高斯核 `kernel[9]`、`airMode`、`ambientAirTemp`、`edgePressure/edgeVelocityX/edgeVelocityY`、`vorticityCoeff`、`convectionMode`。构造函数把 `airMode=AIR_ON`、`ambientAirTemp=R_TEMP+273.15`（295.15K）、`vorticityCoeff=0.1f`、`convectionMode=AIRC_BOUSSINESQ`（`Air.cpp:553-575`）。

**核函数**：`Air::make_kernel`（`Air.cpp:8-27`）计算 `kernel[i+3j] = exp(-2*(i²+j²))`（i,j∈{-1,0,1}）并归一化，即 3×3 高斯平滑；`Simulation::make_kernel` 仅在构造时调用一次（`Air.cpp:564`）。

**`Air::update_air()`（`Air.cpp:260-497`）的五段式**（`airMode != AIR_NOUPDATE` 才执行）：

1. **边界松弛**（`270-299`）：四边各 2 格用 `Mix(edgePressure, pv, 0.8)` 拉向边界值；`vx/vy` 用 `0.9` 权重拉向 `edgeVelocityX/Y`。`Mix(a,b,f) = a + (b-a)*f`（`255-258`）。
2. **墙边速度清零**（`301-315`）：对 `bmap_blockair[j][i]` 非零格，清零自身及上下左右相邻的 `vx/vy`（压力不在此清，留给下一步散度处理）。
3. **速度散度 → 压力**（`317-327`）：`dp = vx[y][x-1]-vx[y][x+1] + vy[y-1][x]-vy[y+1][x]`；`pv = Mix(edgePressure, pv, AIR_PLOSS) + dp*AIR_TSTEPP*0.5`。这是离散可压缩欧拉方程的“速度散度产生压力”项，耗散 `AIR_PLOSS=0.9999` 让压力缓慢回归边压。
4. **压力梯度 → 速度**（`329-346`）：`dx = pv[y][x-1]-pv[y][x+1]`，`dy = pv[y-1][x]-pv[y+1][x]`；先 `vx/vy = Mix(edgeVelocity, ·, AIR_VLOSS)`，再 `+= dx*AIR_TSTEPV*0.5`；若相邻三格中任一为 `bmap_blockair` 则对应分量清零（`x-1/x/x+1` 决定 `vx`，`y-1/y/y+1` 决定 `vy`）。
5. **平滑 + 远距平流 + 涡量 + 风扇 + 上限 + airMode 裁剪**（`348-495`）：
   - 用 9 点 `kernel` 对 `vx/vy/pv` 加权平均（墙格用自身值代替邻居），得 `dx/dy/dp`；
   - `advDistanceMult = 0.7f`（`Air.cpp:77`）；若 `|dx*0.7|>1 || |dy*0.7|>1`，尝试从 `(x - dx*0.7, y - dy*0.7)` 回取速度/压力来源；回取路径按主轴每次走 1 格，逐格检查 `bmap_blockair`，中途遇墙即截断（`378-418`）；若走满无墙则采用目标点；
   - 在 `[0,1]` 双线性权重 `tx,ty` 上把远距值以 `AIR_VADV=0.3` 混入：`dx = dx*(1-AIR_VADV) + AIR_VADV*Σ w_i*near_i`（`423-439`）。目的是让高速气流“拉伸/搬运”远处动量而不产生逐格 stencil 的数值耗散；
   - **涡量约束**（`442-451`）：`w = vorticityBmap(sim,y,x)`（`Air.cpp:47-62`，中心差分 `0.5*((vy[y][x+1]-vy[y][x-1]) - (vx[y+1][x]-vx[y-1][x]))`，遇墙置零），`dwx/dwy` 为 `|w|` 的梯度，`dx += vorticityCoeff/5 * dwy/(hypot(dwx,dwy)+0.001)*w`，`dy += vorticityCoeff/5 * (-dwx)/(norm+0.001)*w`——重建被数值耗散抹掉的小尺度旋涡；
   - **风扇墙**：`bmap==WL_FAN` 时 `dx += fvx[y][x]; dy += fvy[y][x]? ` 源码为 `dy += fvy[y][x]`（`453-457`）；
   - 钳制 `dp/dx/dy` 到 `±256`（`459-464`）；
   - 按 `airMode` 清零对应分量：`AIR_ON` 不变、`AIR_PRESSUREOFF` 清 `dp`、`AIR_VELOCITYOFF` 清 `dx/dy`、`AIR_OFF` 全清、`AIR_NOUPDATE` 不在外层执行（`467-486`）；
   - 写入 `ovx/ovy/opv`，循环结束后三张 `memcpy` 回 `vx/vy/pv`（`488-495`）。**双缓冲是必需的**：stencil 在同一遍中读邻居的旧值，避免顺序相关的各向异性 `[归纳]`。

**空气每帧被清空残值的边界**：`Air::Clear()` 用 `edgePressure/edgeVelocityX/Y` 填满全场（`Air.cpp:64-69`）；`Invert()` 取反（`499-513`）。`ApproximateBlockAirMaps(Rect)`（`516-551`）在加载存档时近似填充两张阻挡图：墙类按 `bmap` 判定；`PT_TTAN/PT_RSSS` 先当一帧阻挡（注释承认 "Real TTAN would only block if there was enough TTAN"，简化）；热绝缘体或 `HeatConduct <= rng()%250` 的粒子令 `bmap_blockairh++`（最高位以外累加，`0x8` 表示完全阻断）。

### 3.3 环境热场（`hv`）与对流

`Air::update_airh()`（`Air.cpp:79-253`）仅在 `aheat_enable` 时每帧调用（`Simulation.cpp:3736-3737`）：

- 边界 2 圈 `hv` 重置为 `ambientAirTemp`（`84-97`）。
- 3×3 核加权扩散（若邻居 `bmap_blockairh & 0x8` 则用自身值），再做与风场同款的远距平流（`advDistanceMult=0.7`，权重 `AIR_VADV`，遇 `blockairh&0x8` 截断），限制到 `[0, MAX_TEMP]` 写入 `ohv`（`98-189`）。
- **对流**：`convectionMode` 三态（`SimulationSettings.h:21-27`）：
  - `AIRC_LEGACY`：`weight = ((hv[y][x]-hv[y][x-1])*convGravX + (hv[y][x]-hv[y-1][x])*convGravY)/5000`，`weight>0` 且上方非阻断时把 `weight*convGrav` 加到 `dvx/dvy`（`203-213`）；
  - `AIRC_BOUSSINESQ`（默认）：`weight = (hv - ambientAirTemp)/10000`，上限 0.01；重力大小若 `>10` 则归一化到 0.1 倍；`dvx += weight*convGravX`（`214-236`）——热空气逆重力上升的线性浮力近似；
  - 重力方向来自 `sim.GetGravityField(x*CELL, y*CELL, -1.0f, -1.0f, ...)`（`199`），即对流既响应全局重力模式也响应牛顿引力。
- 限幅 `±MAX_PRESSURE` 后写回 `vx/vy`，结束 `memcpy(hv, ohv)`（`242-252`）。
- `ClearAirH()` 把 `hv` 填为 `ambientAirTemp`（`Air.cpp:71-74`）；`PROP_NOAMBHEAT` 元素既不吸放环境热（`Simulation.cpp:2452`）。

**代价评估**：`update_air` + `update_airh` 各对 14,688 格做 2~3 遍 9 点 stencil + 远距追踪，是 O(NCELL) 约 10^5 次浮点运算/帧；相较 235,008 粒子的逐粒子循环，环境场开销小一个量级 `[推断]`（按 4~6 遍×14.7k 与 23.5 万粒子×数十次运算估算）。

### 3.4 温度场与热传导

温度不是全局场（除非开 `aheat_enable`），而是每个粒子/空气格各存一个 `float temp`（开尔文，`Particle.h:10`、`Simulation.h:103` `hv`）。热传导在 `SimulationImpl::TransitionPhase` 的 `if (!legacy_enable)` 分支内（`Simulation.cpp:2448-2506`）：

1. **触发概率**：`if (t && !sd.IsHeatInsulator(parts[i]) && rng.chance(int(elements[t].HeatConduct*gel_scale), 250))`（`2449`）。`HeatConduct` 是 0–251 的整数、默认 128（`Element.h:43`、`Element.cpp:32`）；GEL 用 `parts[i].tmp*2.55` 缩放（`2422-2425`）。`IsHeatInsulator` 判定 `HeatConduct==0`、HSWC 非激活、PIPE 无 `PFLAG_CAN_CONDUCT`（`SimulationData.cpp:351-354`）。低导热元素（如 WATR 29，`WATR.cpp:32`）平均约 8 帧才触发一次传导 `[推断]`。
2. **与空气交换**（`2452-2461`，仅 `aheat_enable` 且无 `PROP_NOAMBHEAT`）：`dtemp = hv[cell] - parts[i].temp`，`hc = HeatCapacityOf(parts[i])`（默认 1.0，`Element.h:44`；PIPE/PPIP 为管道 + 内容物之和，`SimulationData.cpp:356-362`）；`alpha = min(0.04f, 0.4f*hc)`；`parts[i].temp += alpha*dtemp/hc`，`hv[cell] -= alpha*dtemp`，钳制 `[MIN_TEMP, MAX_TEMP]`（`restrict_flt`）。这是守恒的显式松弛（系数 α/hc ≤ 0.04 保证稳定）。
3. **8 邻域等温化**（`2463-2506`）：收集 8 邻居中非绝缘、非豁免对（FILT 与 BRAY/PHOT/BIZR、ELEC 与 DEUT、HSWC(tmp=1) 与 FILT 等不导热，`2479-2486`）；计算 `c_heat = Σ T_i*C_i`、`hc_total = Σ C_i`；`pt = restrict_flt(c_heat / hc_total, MIN_TEMP, MAX_TEMP)`；**然后把 `parts[i]` 与全部参与邻居的 `temp` 都赋为 `pt`**（`2502-2506`）。这是“加权平均拉平”而非成对热通量，粒子的热容越大越“拽”平均温度；但 9 个格子被设成同一个值时，总热能 `Σ T_i*C_i` 会被改变（除非所有 C_i 相等）——这是**非严格能量守恒**的近似，注释未强调 `[归纳]`。
4. **压力修正沸点/凝点**（`2508-2516`）：液体若高温转为气体（或 LNTG/SLTW），`ctemph = pt - 2.0f*pv[cell]`；气体若低温转为液体（或 WTRV），`ctempl = pt - 2.0f*pv[cell]`。高压提高沸点、降低凝点。
5. **相变判定**（`2523-2671`）：比较 `ctemph >= HighTemperature` 与 `ctempl < LowTemperature`，按转换目标做一般转换或 `ST`（特殊代码）分支：ICEI/SNOW 解冻回 `ctype` 记录的原物质、SLTW→SALT/WTRV 1:4 随机、BRMT(TUNG)→LAVA、CRMC 需超过 `压力修正+HighTemperature`、RIME→ACID/WATR、WTRV 冷凝为 RIME(pt<273) 或 DSTW、LAVA 冷却回 `ctype` 或 STNE(pt<973)、THRM/PLUT 特殊处理等。
6. **相变后处理**（`2673-2722`）：ICEI/LAVA/SNOW 记录 `ctype=原类型`；进入气体态时 `pv += 0.50f`（体积膨胀推动气压）；调用 `part_change_type`；FIRE/PLSM/CFLM 重置 `life=rng.between(120,169)`；LAVA 映射 `ctype`（BRMT→BMTL、SAND→GLAS…）并设 `life=rng.between(240,359)`；LAVA 的 `life` 每帧由温度重算 `int(restrict_flt((temp-700)/7, 0, 400))`（`2725-2727`）。
7. **高温/低温试探未触发时**（`2740-2744`）：把 `bmap_blockairh` 最低位累加（非 `0x8` 时 `++`），供环境热判定该粗格是否绝缘。
8. **PT_LIFE 每帧强制 `temp -= 50`**（`2748-2751`），让生命游戏格保持“高温”视觉。
9. 若整段 `rng.chance` 未命中，只做 `temp` 钳制（`2744`）。

**补充**：`legacy_enable` 打开时上述现代传导不执行，改由 `Element::legacyUpdate`（`Element.cpp:111-228`）用旧版 5×5 邻域、固定概率（如 WTRV↔WATR 1/1000、WATR+FIRE/LAVA 1/10）与旧版压力阈值（WTRV 在 `pv>4` 变 DSTW、OIL 在 `pv<-6` 变 GAS 等）实现（`Simulation.cpp:2395-2396`）。

**其他温度耦合**：`GetSample` 的 `SimulationSample` 也暴露 `AirTemperature`（`Sample.h:12`）；装饰色 `COLOUR_GRAD` 用 `sin((temp-40)*0.05)*16` 抖动（`Renderer.cpp:457-463`）；`PROP_HOT_GLOW` 在渲染时把接近 `HighTemperature` 的颜色按正弦梯度加亮（`Renderer.cpp:363-370`）。

### 3.5 重力：全局模式与 FFT 牛顿引力

`GetGravityField(x, y, particleGrav, newtonGrav, pGravX, pGravY)`（`Simulation.cpp:2085-2122`）实现四种 `gravityMode`（`SimulationSettings.h:29-36`）：

- `GRAV_VERTICAL`：`pGravY = particleGrav`；
- `GRAV_OFF`：0；
- `GRAV_RADIAL`：`dx = x-XCNTR, dy = y-YCNTR; pGravD = 0.01 - hypot(dx,dy); pGravX = particleGrav*dx/pGravD`（y 同）；
- `GRAV_CUSTOM`：`particleGrav * customGravityX/Y`；
- 若 `newtonGrav != 0`，再加 `newtonGrav * gravOut.forceX/Y[Vec2{x,y}/CELL]`（粗格引力场，按最近粗格采样）。

**牛顿引力子系统**（`gravity/Fft.cpp`）：

- `Gravity::Create()` 返回 `GravityImpl`（`Fft.cpp:240-251` 附近/`Gravity.h:12`）；`Simulation` 默认 `grav == nullptr`，只有 `EnableNewtonianGravity(true)`（`Simulation.cpp:3969-3985`）才创建并延迟初始化。
- **输入/输出**：`GravityInput{mass, mask}` 与 `GravityOutput{forceX, forceY}` 都是粗格 `PlaneAdapter`（`GravityData.h:9-30`），`mask` 默认全 `0xFFFFFFFF`，被 `WL_GRAV` 墙“遮蔽”的格子 mask 为 0（`UpdateGravityMask`，`Simulation.cpp:3684-3724`：从边界做四邻域 BFS，遇到 `WL_GRAV` 格不扩展，相当于这些格子及其围成的封闭区域被屏蔽）。
- **FFT 卷积求场**：`blocks = CELLS * 2 = (306,192)`（`Fft.cpp:16`，2× 填充减轻循环卷积 wrap-around，但注释承认仍会 wrap，`Fft.cpp:14-15`）；`transSize = (306/2+1)*192 = 29,568`（`19`）；`scaleFactor = -M_GRAV/(NCELL*4)`（`22`）。`Init()`（`136-210`）用 FFTW 建立 3 个 plan：`massForward = fftwf_plan_dft_r2c_2d(192,306,...)`、`forceXInverse/forceYInverse = c2r_2d`（`152-155`）；核函数按点质量场 `kernelX[p] = scaleFactor*d.X/|d|³`（`174-175`）并前向变换（`158-163`）。`Work()`（`102-134`）把粗格质量按 `mask` 拷贝进 2× 填充缓冲→前向 FFT→频域点乘 `kernelXT/kernelYT`→逆 FFT→把结果拷回 `gravOut.forceX/Y`（mask=0 处置 0）。
- **异步延迟一帧的流水线**：`GravityImpl` 自带 `std::thread thr`（`Fft.cpp:186-207`）与 `stateMx/stateCv` 条件变量；`Gravity::Exchange(gravOut, gravIn, forceRecalc)`（`209-238`）先 `Wait()` 等上一次计算完，若 `copyGravOut` 则 `std::swap` 取回输出；再用 `memcmp` 比较 `mass` 与 `mask` 是否与上次输入相同（`NCELL*sizeof(float)`/`sizeof(float)`），若 `forceRecalc` 或不同则 `swap` 输入、`copyGravOut=true`、`Dispatch()` 唤醒线程。也就是说 **本帧的质量分布影响的是下一帧或更晚的引力场**；如果质量/掩码完全不变，则跳过重算直接复用上次结果。`Simulation::BeforeSim` 每帧调用 `DispatchNewtonianGravity()`（`Simulation.cpp:3946-3953`），随后清零 `gravIn.mass`（由粒子在 UpdateParticles 里重新累加）。
- **质量输入 `gravIn.mass` 的来源与生命周期**：`gravIn.mass` 是**每帧瞬态输入**。每帧 `BeforeSim` 在 `DispatchNewtonianGravity()` 之后立刻把整张 `gravIn.mass` 清零（`Simulation.cpp:3741-3744`）；写入它的位置只有：读档/粘贴时从存档拷入（`Simulation.cpp:319-326`，随后 `ResetNewtonianGravity` 触发重算），以及 NGRV/PGRV 两个环境工具在笔刷经过时每帧写入 `strength * ±5.0f`（`src/simulation/simtools/NGRV.cpp:14-18`、`PGRV.cpp:14-18`，描述分别为 "Creates a short-lasting negative/positive gravity well"）。`Gravity::Exchange` 用 `std::swap(gravIn.mass, fftGravity->gravIn.mass)` 把本帧质量分布交给工作线程（`Fft.cpp:231-234`），调用者拿到的是工作线程上一帧的旧输入缓冲，因此紧接着的清零不会破坏已提交的计算。由于 `Exchange` 用 `memcmp` 比较“本次输入 vs 上次输入”（`Fft.cpp:225-229`），工具停止写入后下一帧质量全 0 与上次不同，会再派发一次全零输入把引力场清掉；也就是说**静态质量不会持续存在**，牛顿引力井只在 NGRV/PGRV 工具作用或读档的第一帧/存档显式带 `hasGravityMaps` 时生效。这是“短时引力井”语义的直接实现。

- `Simulation.cpp:3969-3985` 的 `EnableNewtonianGravity` 与 `3955-3967` 的 `ResetNewtonianGravity` 负责在启用/恢复快照时同步 `gravOut` 与 `gravForceRecalc`；不变量注释见 `Simulation.h:89`（"when grav is empty, this is in its default-constructed state"）。
- 渲染层 `render_gravlensing`（`Renderer.cpp:60-80`）在 `DISPLAY_WARP` 下按 `gravOut.forceX/Y` 对像素做 R/G/B 三通道不同偏移（0.75、0.875、1.0 倍）的引力透镜采样。

### 3.6 元素行为规则：粉 / 液 / 气 / 固 / 能量

元素的物理行为由 `Element` 表中的系数驱动（字段见 6.2），核心运动分派在 `MovementPhase`（`Simulation.cpp:2864-3345`）与 `PlanMove`（`2139-2252`）。

**（1）统一碰撞计划 `PlanMove`**：输入粒子当前位置与速度，输出 `fin_x/fin_y`（插值终点）、`clear_x/clear_y`（最后一个可通行点）、对应浮点坐标及裁剪后的 `vx/vy`。

- 若 `max(|vx|,|vy|) < ISTP`（2）或为 NaN：不插值，`fin = pos + v`（`2154-2164`）；
- 否则先以 `MAX_VELOCITY=1e4` 限幅，`dx = vx*ISTP/mv, dy = vy*ISTP/mv`，循环每次前进 `ISTP` 像素，调用 `eval_move(t, fin_x, fin_y, nullptr)` 检查：
  - `eval == 0`（不能进）、或 `can_move[t][TYP(pmap[fin])] == 3 && eval == 1`（特殊吞噬）、或光子遇到任何粒子、或 `WL_DESTROYALL` 墙、或进入/离开闭合 EHOLE 状态变化 → 停在 `clear_x = fin - dx`（`2221-2232`）；
  - `EDGE_LOOP` 边界模式下用 `remainder_p` 对坐标做环面回绕（`2188-2198`）；
  - 若全程无阻挡，则按原速度 `pos + v` 做终点并 `clear = fin - dx`（`2199-2220`）；`UpdateEmap=true` 时途经 `WL_DETECT` 会顺带 `set_emap`（`2233-2237`）。
- 这样高速粒子不会“穿墙”，且 `clear_*` 给后续的分轴/对角滑移提供“最后安全点”。

**（2）`eval_move` 与 `can_move` 矩阵**：`eval_move(pt, nx, ny, *rr)`（`Simulation.cpp:1104-1188`）越界返回 0；读取 `pmap[ny][nx]` 并用 `parts[ID(r)].type` 覆盖 `TYP`（容忍 pmap 中类型陈旧）；返回 `can_move[pt][destType]` 的 4 值编码（`SimulationData.cpp:102-106` 注释：0=不动/反弹，1=交换，2=共存，3=额外检查）。值为 3 时逐元素特判：LCRY/GPMP 对光子是否共用、INVIS 按 `pv` 是否超过 `tmp`（默认 4.0）决定、PVOD/VOID 按 `life==10` 与 `ctype/tmp&1` 决定、SWCH 对 TRON 是否 `life>=10`。最后检查墙：`IsWallBlocking(nx, ny, pt)` 返回 0；闭合 EHOLE 对非固体粒子返回 2（`1180-1186`）。

`can_move` 的初始化 `SimulationData::init_can_move()`（`SimulationData.cpp:99-247`）是**规则数据化的核心技巧**：默认所有对为 1（交换）；`Weight` 规则——若 `elements[moving].Weight <= elements[dest].Weight` 或目标是 GEL 则置 0（轻的不能穿过重的、同类型不互换，`126-127`）；光子默认 2（`118-119`）；中子按 `PROP_NEUTPASS/NEUTABSORB/NEUTPENETRATE` 设 2/1/1（`130-137`）；能量粒子之间 2（`138-139`）；STKM/STKM2/FIGH 对液体/气体/空/传送门/出生点 2，其余 0（`144-152`）；SPRK 全 0（`155`）；所有粒子与 VACU/BHOL/NBHL 交换（1）以被吞噬（`159-161`）；对 INVS/PVOD/VOID 为 3；对 EMBR 0；能量粒子可穿 VIBR/BVBR；粉末不能挤走 SAWD（`183-185`）；PROT/GRVT 可穿大多数（`195-199`）；最后逐个特例（DEST 不可穿 DMND/CLNE…、ELEC 可穿 LCRY/EXOT/GLOW、PHOT 可穿 BIZR 系列、WHOL 吃 ANAR 等，`203-246`）。这张表在启动时一次算好，大小 `512×512×1B = 256 KiB`。

**（3）移动分派 `MovementPhase` 的三条主分支**（`Simulation.cpp:2864-3345`）：

- **STKM/STKM2/FIGH**（`2891-2956`）：头粒子直接 `x += vx; y += vy`，可穿任何东西；`EDGE_LOOP` 时回绕并修正腿部坐标；更新 `pmap` 或 `photons`（STKM 类型带 `TYPE_ENERGY`，故入 `photons`，`2951-2954`）。
- **`TYPE_ENERGY`**（`2957-3101`）：PHOT 若带 `FLAG_SKIPMOVE` 清标志并返回；当 `eval_move` 判可穿且 `fin` 落点是 GLAS/BGLA 而自身不是（或反之）时，做**折射/全反射**：调用 `get_normal_interp<true>(REFRACT|t, x, y, vx, vy)` 求表面法线（`Simulation.cpp:1671-1750`，基于 8 邻域边界与渐变插值，`SURF_RANGE/NORMAL_INTERP` 等常量在 `SimulationConfig.h:54-60`）；`nn = GLASS_IOR - GLASS_DISP*(r-30)/30`（`GLASS_IOR=1.9, GLASS_DISP=0.07`），平方后用 `ct1 = v·n`、`ct2 = 1 - nn²(1-ct1²)` 判定全反射或折射并改写 `vx/vy`（`2988-3011`）。随后 `do_move`；若失败则按 `get_normal_interp` 法线反射 `v -= 2(v·n)n`、置 `FLAG_STAGNANT`（下一帧才真正移动，保证快速粒子反射/折射正确，注释 `3087`），并处理光子波长反射掩码：`parts[i].ctype &= elements[hit].PhotonReflectWavelengths`（对 LITH 按 `ctype/4` 给单色掩码、对 SEED 按颜色基因决定 R/G/B 通道，`3042-3062`）；若波长耗尽则 `kill_part`。`NEUT` 碰撞时 1/10 概率被吸收（`3029-3033`）；撞到空 PIPE/PPIP 则转入管道（`3036-3040`）。
- **`Falldown == 0`（气体与固体，非粉末）**（`3102-3128`）：`do_move(fin)`；失败则把 `fin` 夹到 `x±ISTP, y±ISTP`，尝试沿 x 镜像 `2x-fin_x` 或沿 y 镜像 `2y-fin_y` 反弹，并按 `Collision` 衰减对应速度；都失败则两轴都乘 `Collision`。
- **`Falldown > 0`（粉末 1 / 液体 2）**（`3129-3344`）：
  - 若开启 `water_equal_test` 且 `Falldown==2` 且 `rng.chance(1,200)`，先调用 `flood_water(x,y,i)`（`3132-3136`，实现见 3.6(4)）；
  - 主尝试 `do_move(fin_xf, fin_yf)`；失败后尝试“只保留 x 位移”`do_move(fin_xf, clear_yf)` 或“只保留 y 位移”`do_move(clear_xf, fin_yf)`，成功则两轴速度乘 `Collision`（`3138-3151`）；
  - 仍失败：若 `clear` 位置变化或邻域存在异类/空位，且速度 > 0.01，则做**对角滑移**：`r = rng.between(0,1)*2-1`（±1），`dx = vx - vy*r, dy = vy + vx*r`，归一化到 `max(|dx|,|dy|)=1` 后尝试 `clear + (dx,dy)`，失败再试旋转 90° 的方向 `(dy*r, -dx*r)`（`3152-3185`）；
  - **竖直重力下的液体铺展**（`Falldown > 1 && !grav && gravityMode==GRAV_VERTICAL && vy > |vx|`，`3186-3235`）：`rt = (!stagnant || nt) ? 30 : 10`（同类型聚集且停滞时只找 10 格，降低“水塘内部”开销；`GEL` 用 `tmp*0.20+5`，`3191-3197`）；沿 `r` 方向在 `[clear_x-rt, clear_x+rt]` 内扫描，遇到非本类型格就尝试 `do_move(j, fin_yf)` 或 `do_move(j, clear_yf)`；找到水平位移 `s==1` 后再沿垂直方向从 `ny+r` 扫描 `[ny-rt, ny+rt]`，尝试落下；都失败则设置 `FLAG_STAGNANT`；最后速度乘 `Collision`；
  - **非垂直重力（径向/自定义/牛顿）**（`3236-3333`）：取 `GetGravityField` 并把重力向量归一化到最大分量 1；先沿垂直于重力的方向走 `rt` 步（`nxf += r*pGravY; nyf += -r*pGravX`，后续步叠加 `2*pGrav - prev_pGrav` 以让径向重力下的液滴沿曲率运动，注释 `3264-3266`），遇到异类或墙则 `do_move` 并停止；水平成功后再沿重力方向试探 `rt` 步；失败则回退 `clear` 或置 `FLAG_STAGNANT`；
  - 每次移动后都 `vx *= Collision; vy *= Collision`，`Collision` 默认 0（见 `Element.cpp:17`），即默认完全无弹性 `[推断]`：成功滑动后速度归零，下一帧靠 `Advection` 与重力重新加速；气体用负 `Collision`（如 GAS 为 -0.1，`GAS.cpp:16`）获得反向弹跳。

**（4）液体均衡 `flood_water`（可选）**（`Simulation.cpp:692-762`）：每次调用 `new char[XRES*YRES]`（235,008 字节）并清零（`700-702`），用 `CoordStack` 做横向扫描线 flood-fill：向左右扩展到非 `Falldown==2` 或已访问；对扫描线中每一格，若上方 `(y-1) > originalY` 且为空，则在 `[x, x2]` 随机选位（优先随机位、否则原位）尝试 `eval_move` 并 `move` 上去；把上下相邻的液体行压栈继续。它是“水位均衡”的经典 TPT 算法，但**每次调用都堆分配并清零 235KB**，是显著的性能陷阱（见第 12 章）。

**（5）元素系数（摘自 `Element::Element_XXX()` 与头文件）**：

| 属性 | WATR | DUST | OIL | GAS | FIRE | SPRK | 语义 |
|---|---|---|---|---|---|---|---|
| 菜单/属性 | LIQUID\|CONDUCTS\|LIFE_DEC\|NEUTPASS\|PHOTPASS（`WATR.cpp:35`） | TYPE_PART（`DUST.cpp:33`） | LIQUID\|NEUTPASS（`OIL.cpp:32`） | GAS\|NEUTPASS（`GAS.cpp:33`） | GAS\|LIFE_DEC\|LIFE_KILL（`FIRE.cpp:39`） | SOLID\|LIFE_DEC（`SPRK.cpp:40`） | `Properties` 位 |
| `Advection` | 0.6 | 0.7 | 0.6 | 1.0 | 0.9 | 0.0 | 风速带入系数 |
| `AirDrag` | 0.01*CFDS | 0.02 | 0.01 | 0.01 | 0.04 | 0 | 粒子对空气的反作用/阻力 |
| `AirLoss` | 0.98 | 0.96 | 0.98 | 0.99 | 0.97 | 0.90 | 风场衰减 |
| `Loss` | 0.95 | 0.80 | 0.95 | 0.30 | 0.20 | 0.00 | 自身速度衰减 |
| `Collision` | 0 | 0 | 0 | -0.1 | 0 | 0 | 碰撞反弹系数 |
| `Gravity` | 0.1 | 0.1 | 0.1 | 0.0 | -0.1 | 0 | 全局重力加速度（FIRE 为负→上浮） |
| `Diffusion` | 0 | 0 | 0 | 0.75 | 0 | 0 | 随机扩散幅度 |
| `HotAir` | 0 | 0 | 0 | 0.001*CFDS | 0.001 | 0.001 | 对气压热空气贡献 |
| `Falldown` | 2 | 1 | 2 | 0 | 1 | 0 | 0=气/固 1=粉 2=液 |
| `Weight` | 30 | 85 | 20 | 1 | 2 | 100 | 轻重排序（`can_move` 依据） |
| `HeatConduct` | 29 | 70 | 42 | 42 | 88 | 251 | 导热概率/250 |
| `Flammable` | 0 | 10 | 20 | 600 | 0 | 0 | 被点燃概率（/1000 加权压力） |
| `Hardness` | 20 | 30 | 5 | 1 | 1 | 1 | 抗爆炸/破坏分数 |
| 高温转换 | 373K→WTRV（`WATR.cpp:43-44`） | 无 | 333K→GAS（`OIL.cpp:40-41`） | 573K→FIRE（`GAS.cpp:41-42`） | 2773K→PLSM（`FIRE.cpp:48-49`） | 无 | `HighTemperature[Transition]` |
| 低温/高压转换 | 273.15K→ICEI（`WATR.cpp:41-42`） | 无 | 无 | 高压 6→OIL（`GAS.cpp:37-38`） | 无 | 无 | 对应阈值 |

从表中能读出设计意图：**粉末与液体用 `Falldown>0` 走 `MovementPhase` 的滑移分支；气体 `Falldown=0` 且 `Diffusion` 大、`Weight` 极小；能量粒子是 `TYPE_ENERGY` 走独立分支**。元素自己的 `Update` 值通常只负责“与邻居的反应”，运动由通用引擎完成。

### 3.7 化学反应与元素转换

TPT 的转换分三层，越往后越“元素私有”：

1. **通用相变表**（`TransitionPhase`，见 3.4）：每个 `Element` 有 `LowPressure/HighPressure/LowTemperature/HighTemperature` 四个阈值与四个 `*Transition` 目标（默认 `IPL/IPH/ITL/ITH` 即“永不触发”，`Element.cpp:39-46`、`TransitionConstants.h:4-13` 定义 `IPL=MIN_PRESSURE-1=-257`、`IPH=257`、`ITL=-1`、`ITH=10000`、`NT=-1` 无转换、`ST=PT_NUM=512` 特殊代码）。**压力转换**在 `TransitionPhase` 末尾（`Simulation.cpp:2796-2860`）：`pv > HighPressure` 时转 `HighPressureTransition`（BMTL→BRMT 有压力细分）；`pv < LowPressure && gravtot <= LowPressure/4` 时转低压目标；`gravtot > HighPressure/4` 时也按高压目标处理（高引力等效高压，`gravtot = |forceX|+|forceY|` 取粗格值，`2798-2799`）。
2. **爆炸/点燃通用规则**：`(elements[t].Explosive & 2) && pv[cell] > 2.5f` 时直接变成 FIRE（`life=180..259`，温度=`FIRE.DefaultProperties.temp + Flammable/2`，`pv += 0.25*CFDS`）（`Simulation.cpp:2787-2794`）。**被点燃**发生在 FIRE/SPRK/LAVA/PHOT 等“火源”元素的 `Update` 里：例如 `FIRE.cpp:304-317` 对 5×5 邻域内 `(surround_space || Explosive) && Flammable` 的目标按 `rng.chance(Flammable + pv*10, 1000)` 转化为 FIRE，并设 `life=180..259`、温度=`FIRE.DefaultProperties.temp + Flammable/2`，若 `Explosive` 则再加压 `0.25*CFDS`。
3. **元素私有反应**：写在各 `elements/*.cpp` 的 `update()` 里，典型模式是扫描 3×3 或 5×5 的 `pmap` 邻域并做随机概率判定。例：
   - WATR（`WATR.cpp:49` 起）：邻域 SALT 时 1/50 概率把 SALT 溶掉等 `[WATR.cpp:56-60]`；被 FIRE/LAVA 邻接时按概率变 WTRV；进入导电（`PROP_CONDUCTS`）但导电由 SPRK 逻辑完成。
   - FIRE/PLSM/LAVA（`FIRE.cpp:56-324`）：除点燃外还硬编码了大量高温化学——THRM 被烧成 LAVA(BMTL/THRM) 并 `pv += 50`（`176-193`）；COAL/BCOL 在 FIRE/PLSM 下 `life>100 && chance(1,500)` 减为 99（`195-203`）；LAVA(IRON)+COAL→METL（`206-212`）；LAVA(STNE/NONE)+COAL→SLCN（`213-219`）；LAVA(QRTZ)+LAVA(CLST)→2×LAVA(CRMC)（`225-234`）；LAVA(SLCN)+O2→SAND/CLST/PQRT/STNE（`235-260`）；LAVA(SLCN)+LAVA(METL/BMTL)→NSCN+PSCN（`261-267`）；LAVA(SLCN)+LAVA(SALT)→LITH（`268-281`）；LAVA(HEAC)+HEAC→LAVA（`282-289`）；LAVA(ROCK)+LAVA(GOLD)→LAVA(GOLD) 金矿脉（`290-297`）；LAVA(SALT) 给 GLAS 的 `life++`（`298-301`）；以及 LAVA(ROCK) 在高压下“变质出矿”（`FIRE.cpp:101-160`：`pres>=25 chance(1,12500)` 按压力档位生成 BRMT/CNCT/GOLD/QRTZ/TTAN/IRON/URAN/TUNG，Gold 在 `pres<-200` 且 `temp>PTNM.HighTemperature` 时 1/20000 生成 PTNM，STNE/空 ctype 的 LAVA 在 `pres>=30` 时生成 ROCK 壳）。
   - SPRK（`SPRK.cpp:56-150` 及后续）：`life<=0` 时按 `ctype` 决定火花寿命（WATR 64、SLTW 54、SWCH 14，普通 4，`71-76`），并 `part_change_type` 回 `ctype`；否则按 `ctype` 分派到具体元件更新：NTCT/PTCT→`Element_NTCT_update`、ETRD 在 `life==1` 时找最近可放电体并 `CreateLine(..., PT_PLSM)` 画电弧（`97-116`）、NBLE 被电成 PLSM（`117-129`）、TESC 生成 LIGH（`130-150`），以及 PSCN/NSCN 激活（文件后部）。
   - 碰撞期反应在 `try_move`（`Simulation.cpp:1190-1502`）里：`eval_move==0` 时按“移动粒子类型 + 目标类型”处理，例如 WOOD 被高速粒子撞成 SAWD（`1210-1216`）、PHOT 遇 GLOW 变 ELEC/遇 FILT 过滤波长/遇 C5…、PHOT+INVIS→NEUT、PHOT+BIZR→ELEC、PHOT+H2→PROT+ELEC、NEUT+GLAS→PHOT、ELEC+GLOW→PHOT、PROT+INVIS→NEUT（注释 `//@ ...` 为“反应文档”式标注，`Simulation.cpp:1212-1310` 区域）；`VOID/PVOD` 吞噬、`BHOL/NBHL` 吃掉、`WHOL/NWHL`、`DEUT` 遇 ELEC 等（`1380-1450` 区域）。
4. **`legacyUpdate` 与 `updateLegacy`**：老版本反应表，仅在 `legacy_enable` 下生效（`Element.cpp:111-228`、`FIRE.cpp:326+`、`STKM.cpp:1263,1513` 等）。

**观察**：反应逻辑没有统一的“配方表”，而是“通用相变表 + 通用点燃/爆炸 + 每元素私有代码”。这让新元素可以任意复杂，但跨元素反应散落在各文件（FIRE 文件知道 20 多种其他元素），添加/修改一种元素的反应往往要改多个文件（见第 12 章）。

### 3.8 电路与电子

- **电导属性**：`PROP_CONDUCTS`（`ElementDefs.h:19`）标记可导电元素（METL、WATR、PSCN、NSCN、CNCT、INWR、ETRD、SWCH…）。`BeforeSim` 中的“墙电导”用 `emap[YCELLS][XCELLS]` 表示：电火花在 `TransitionPhase` 中（`Simulation.cpp:2752-2784`）对 `PROP_CONDUCTS` 或 `PT_SPRK` 的粒子，计算其“相邻的粗格”（根据 `x%CELL` 落在边界时取相邻格），若该粗格 `emap==12` 且粒子无 life 且非 STASIS，则把粒子转成 `PT_SPRK`（`life=4, ctype=原类型`）；若 `SPRK` 所在粗格是 DETECT/EWALL/ALLOWLIQUID/WALLELEC/ALLOWALLELEC/EHOLE 则 `set_emap`。
- **`set_emap`**（`Simulation.cpp:927-982`）：`is_wire_off(x,y)` 判断该粗格是否是 `WL_WALLELEC` 且无电（`is_wire` 见 `855-860`）；沿水平扫描整行连续可导电墙并把 `emap[y][x]=16`，再按“T 形/垂直”形状判断向上/下相邻行是否也应为导线并递归填充（`955-981`）；`is_wire_off` 为假时直接返回。`emap` 在每次 `BeforeSim` 递减 1（`3779-3780`），`16` 约等于 16 帧的可见通电时长。
- **无线与频道**：`wireless[CHANNELS][2]` 双缓冲（`Simulation.h:140`）在 `BeforeSim` 末整体移位（`3900-3908`）；`portalp[CHANNELS][8][80]` 保存传送门粒子快照（`Simulation.h:139`）；`temp` 决定频道号（渲染器 `EFFECT_DBGLINES` 中 `tmp=(temp-73.15)/100+1`，`Renderer.cpp:906`）。`ISWIRE` 计数控制还需移位多少帧。
- **WIRE**：`BeforeSim` 遍历所有粒子把 `PT_WIRE` 的 `tmp=ctype`（`3863-3876`），仅当 `elementCount[PT_WIRE]>0` 时执行——用元素计数做门控避免全图扫描。
- **GoL 规则编码**：`builtinGol[24]` 在 `SimulationData.cpp:13-48` 以 `{name, oldId, ruleset, colour1, colour2, newId, description}` 定义 24 条规则；源码注释（`SimulationData.cpp:14-23`）说明 ruleset 位布局：bits 0..8 = stay 邻居数掩码，bits 9..16 = begin 邻居数掩码（x-8），bits 17..20 = 状态数-2（4 bit），共 21 位。自定义规则的字符串解析在 `GOLString.cpp`（`ParseGOLString`/`SerialiseGOLRule`，被 `GameModel::CheckCustomGol` 调用，`GameModel.cpp:1674-1694`）。

### 3.9 Game of Life：位打包邻域计数

`Simulation::SimulateGoL()`（`Simulation.cpp:3443-3618`）是一个值得单独研究的“多规则多颜色元胞自动机”实现：

- 仅当 `elementCount[PT_LIFE] > 0` 且 `++CGOL >= GSPEED` 时在 `BeforeSim` 调用（`3894-3897`），`CGOL` 在函数开头清零（`3446`）。
- **第一遍（写邻居列表）**：跳过非 `PT_LIFE` 与离边 `CELL` 的粒子。对每个活格，取 `golnum`（`ctype`；内置规则则换成 `builtinGol[golnum]` 的 ruleset 并把 `golnum += 1`，`3460-3466`）。若 `part.tmp2 == int((ruleset>>17)&0xF)+1` 即“正处于可繁殖/存活阶段”才处理；对 8 邻域（考虑 `XRES-2*CELL` 的环形回绕，`3479-3480`）写入 `gol[ay][ax]` 的 5 槽数组：每槽一个 packs：bits 20..0 存 `golnum`（bits 0..19 ruleset 或 ruleset id，bits 17..20 状态数-2），bits 23..21 存“同种细胞计数-1”（3 bit），bits 26..24 存 `yy&3`、bits 25? 实际 `((yy&3)<<26) | ((xx&3)<<24) | golnum`（`3504`），bits 30..28 存该格总邻居计数-1（`3487`）。同一格每命中一种新类型就占用下一个槽，最多 5 种；注释解释（`3507-3513`）：若出现第 6 种，由于已存在 5 种占先，它在本邻域最多 3 个，不可能在后面的“多数规则”投票中胜出，故丢弃。
- **第二遍（判定生死/出生）**（`3526-3606`）：对每个无粒子的空位或 `PT_LIFE` 格读取 `gol[y][x]`：
  - 总邻居数 `neighbours = nl0 ? ((nl0>>28)&7)+1 : 0`（`3540`）；
  - 活细胞：若 `ruleset` 对应“存活掩码”的 `neighbours` 位为 0 且 `tmp2 == 状态数` 则 `tmp2 -= 1` 进入死亡倒计时（多状态规则中间态用 `tmp2` 计帧，`3551-3555`）；
  - 空格：遍历 5 个槽，找 `begin` 掩码置位且 `(计数-1)+1 >= majority`（多数决，`3561`）且 `golnum` 最小者，`create_part(-1, x, y, PT_LIFE, golnumToCreate | 0x200000)`，并从其来源邻居复制 `dcolour` 与 `tmp`（颜色遗传，`3581-3597`）；
  - 清理 `neighbourList` 为 0（`3600-3603`）。
- **第三遍**（`3607-3618`）：`PT_LIFE` 且 `tmp2 <= 0` 的粒子 `kill_part`。Stasis 墙内会跳过 `tmp2` 递减（`3520-3523`）实现冻结。
- 复杂度：两遍全图 `XRES*YRES`（235k 格）+ 每个生命粒子的 8 邻域，比逐粒子 `Update` 更可控 `[归纳]`；每格 `gol[YRES][XRES][5]` 占 `384*612*5*4 = 4.7 MB` 内存（常驻 `Simulation`）。

### 3.10 墙（`bmap`/`emap`）类型与阻挡语义

- **存储**：`bmap[YCELLS][XCELLS]`、`emap[YCELLS][XCELLS]` 均为 `unsigned char`（`Simulation.h:105-106`），即墙是 4×4 像素粗格。
- **墙类型表**：`SimulationData::LoadWalls()`（`SimulationData.cpp:50-74`）硬编码 19 项（`UI_WALLCOUNT=19`，`SimulationData.h:58`），每项 `wall_type{colour, eglow, drawstyle, textureGen=Renderer::WallIcon, name, identifier, descs}`（`WallType.h:8-17`）。ID 0..18 与常量 `WL_ERASE=0 … WL_STASIS=18` 一一对应（`SimulationData.h:37-56`）：ERASE、CONDUCTIVE WALL(WALLELEC)、EWALL、DETECTOR、STREAMLINE、FAN、LIQUID WALL、ABSORB WALL/DESTROYALL、WALL、AIRONLY、POWDER、CONDUCTOR(ALLOWALLELEC)、EHOLE、GAS、GRAVITY WALL、ENERGY WALL、AIRBLOCK WALL、ERASEALL、STASIS WALL。对应的“物体侧/电侧”操作码 `O_WL_*` 定义在 `SimulationData.h:18-35`（如 `O_WL_ALLOWLIQUID=128`, `O_WL_GRAV=142`, `O_WL_ALLOWENERGY=145`）。
- **阻挡判定** `IsWallBlocking(x, y, type)`（`Simulation.cpp:1073-1096`）：`WL_ALLOWGAS` 只放气体、`WL_ALLOWENERGY` 只放能量（STKM 除外）、`WL_ALLOWLIQUID` 只放液体、`WL_ALLOWPOWDER` 只放粉末、`WL_ALLOWAIR/WALL/WALLELEC` 全挡、`WL_EWALL` 未通电全挡、`WL_DETECT` 挡固体（所以其它粒子能穿过 DETECTOR 触发它）。`WL_STREAM` 不挡任何东西（在移动扫描中作为“隐形墙”允许通过，`MovementPhase:3216,3293`）；`WL_ERASE/WL_ERASEALL/DESTROYALL` 在 `eval_move`/移动中以“吞噬/删除”语义处理（`PlanMove:2224` 把 `WL_DESTROYALL` 视为阻挡，`UpdateParticles:2317-2330` 对 `WL_DESTROYALL` 处死等）。
- **每帧派生**：`bmap_blockair` 与 `bmap_blockairh`（`Simulation.cpp:3775-3784`）只由 `bmap` 与 `emap` 推导，`Air::update_air` 只读它们，避免在热循环里重复判墙类型。
- **渲染**：`Renderer::DrawWalls()`（`Renderer.cpp:1135-1388`）按 `drawstyle` 与墙 ID 特判绘制 4×4 纹理，通电（`emap>0`）时用 `eglow` 色；`Renderer::WallIcon`（`Renderer.cpp:82-210`）为 UI 生成图标纹理；`WallTool` 与 `Simulation::CreateWalls/FloodWalls`（`Editing.cpp` 第 171 行起）负责落笔。

### 3.11 小结：环境与规则的可迁移骨架

TPT 的“世界模拟”可看作三层：**(a) 粗格连续场**（气压、风速、环境热、引力）每帧先做全局 stencil；(b) **像素网格规则层**（粒子、墙、电导）顺序扫描、局部邻域反应、概率门；(c) **元素私有钩子**（Update/Graphics/Create）只写“例外逻辑”。其世界不是“生成”出来的，而是“规则涌现”的——这正是 WorldBox-like 若引入温度/风/疾病/魔法传播等底层场时最值得借鉴的分层。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：没有通用实体层，实体就是“粒子 + 旁挂结构”

TPT 没有 ECS/Actor 框架，也不存在独立于网格的实体 ID 池：**所有“东西”都是一粒 `Particle`**，占据 `parts[i]` 槽位，由 `pmap[y][x]` / `photons[y][x]` 做位置反查（`Simulation.h:43-45,108-110`）。只有三类特殊“活物”在小范围内带旁挂数据：

- **STKM / STKM2（玩家火柴人）与 FIGH（AI 斗士）**：它们本身是 `TYPE_ENERGY` 粒子（`STKM.cpp:40` 注释 "STKM is an energy particle to avoid stacking issues"），从而放进 `photons` 网格、不受普通粒子叠堆冲突影响，头部粒子只记录位置/速度/生命值（`life`=HP，`ctype`=当前元素能力）。它们的骨架（4 个腿部点、速度、加速度、输入指令）存在 `Simulation` 的 `playerst player, player2` 与 `fighterst fighters[MAX_FIGHTERS]` 中（`Simulation.h:96-98`、`Stickman.h:5-45`），通过 `parts[i].tmp`（FIGH 存 `fighters[]` 下标，`FIGH.cpp:60,66-71`）或固定单例（STKM 用 `sim->player`）关联。`createAllowed` 保证同一时刻只有一个 STKM/STKM2（`STKM.cpp:83-86`）。
- **`playerst` 字段**（`Stickman.h:7-33`）：`comm`（本帧指令位）、`pcomm`（上帧指令）、`pdir`（朝向）、`elem`（当前能力元素）、`downVec`（“下”方向单位向量，随重力方向转动）、`legs[4]/legsp[4]/accs[4]`（四个骨架点的当前位置/上一帧位置/加速度；0、2 为髋/上身？实为左右两腿的膝与脚：`simJoint(legs[0],legs[1],5)`、`simJoint(legs[2],legs[3],5)`、`simJoint(head,legs[0],6)`、`simJoint(head,legs[2],6)`，`STKM.cpp:613-617`）、`spwn`、`frames`（LIGH 帧数/盾强度）、`rocketBoots`、`fan`、`gaitState/gaitTimer`（步态状态机 0..3 与计时）、`jumpAllowed/isJumping/dashAllowed`、`swimCounter/isSwimming`、`legacy`。`fighterst` 追加 `frustration`、`prevLife`、`prevScore`（`Stickman.h:37-44`）。
- **植物/种子/其他带“基因”的元素**不再旁挂：把状态打包进 `Particle` 的通用字段 `ctype/tmp/tmp2/tmp3/tmp4/life` 位域中（见 4.3）。

**销毁与分配**：`Parts`（`Simulation.h:38-84`）是 `std::array<Particle, NPART> data` + `active` + `pfree` 组成的**侵入式空闲链表**：`Free(i)` 把 `data[i].type=PT_NONE` 并把 `data[i].life` 当作 next 指针存入 `pfree`（`Simulation.cpp:1785-1790`）；`Alloc()` 优先弹出 `pfree` 链头，否则使用 `active++`（`1995-2010`）；当空闲链表与 `active` 都耗尽时返回 -1（`MaxPartsReached()`，`Simulation.h:80-83`）。每帧 `RecalcFreeParticles` 末尾调用 `Parts::Flatten()`（`Simulation.cpp:3423-3441`）：把非空粒子向左压实到前缀 `[0, active)`，沿途把空洞 `j` 的 `data[j].life` 串成新的空闲链表，并把最后一个指针置 -1。这样**粒子遍历永远只扫活的前缀**，且不需要 `std::vector` 搬移对象 `[归纳]`；代价是任何外部持有的粒子下标在 `Flatten` 后可能失效（所以存档/加载后再统一重建 SOAP 链接与 `pmap`，`Simulation.cpp:237-274`）。

### 4.2 STKM 的感知—决策—行动链（以玩家火柴人为例）

`Element_STKM_run_stickman`（`STKM.cpp:1266-1430`）是 STKM/STKM2/FIGH 的每帧入口（`update` 调它，`STKM.cpp:71-74`；FIGH 自己实现 `update` 后同样调用 `Element_STKM_movement`）。其流水线为：

1. **感知**：`Element_STKM_interact`（`STKM.cpp:413-525`）检查头部 3×3 邻域里的粒子并累计 `damage`：电火花/闪电（±10）、高温或低温粒子（`temp>=373.15 || <=173.15`，1/5 概率）、`PROP_RADIOACTIVE`（1/5）、BASE 按浓度 `life/700`、`PROP_DEADLY`、DEST 爆炸（+10 并给 DEST 加寿命/温度/压力）、BOMB 爆炸（+20，调 `Element_BOMB_explode`）；盾牌（`elem==PT_SHLD1`）用 `frames` 抵消伤害；AMTR 会把能力改成 PHOT，BHOL/VOID 直接致死，PRTI 走旧传送逻辑。随后主函数 1266-1430 还会遍历邻域寻找可“吸收”的元素：踩到可吸收粒子就把 `playerp->elem` 换成该元素（`Element_STKM_set_element`，`STKM.cpp:1340`、`1946-2002`），比如踩到 LIGH 获得电击、踩到 ACEL/DCEL 获得加速/减速；FIGH 的僵尸感染（`ctype==PT_DCEL && chance(1,20)`）、被 FIGH 踢击等也在这一段（`1330-1380`）。HP 归零调用 `die()`（`STKM.cpp:359-410`）：按头部图形撒出当前能力元素（粉尘/火焰/激光…）并 `kill_part`。
2. **决策**：玩家由键盘写入 `player.comm` 位（1 左、2 右、4 跳/上、8 动作/下），AI 由 FIGH 的 `update` 写入 `figh->comm`（`FIGH.cpp:137-200`）。两者共用同一套运动学。
3. **行动**：`Element_STKM_movement`（`STKM.cpp:527-1262`）以 `dt=0.7` 做 Verlet 积分（`verletStep`，`STKM.cpp:112-117`：`newp = curr*2 - old + accel*dt²`）；先由 `GetGravityField` 取局部重力（支持反重力 `GPMP`、径向重力、牛顿引力），把重力投影到 `downVec`；头部受反重力（`gravLen>1` 时不额外上浮）与腿的重力共同作用；对 4 个腿部点做 4 轮约束求解（`simAngle` 角度约束 + `simJoint` 距离约束，`STKM.cpp:603-618`），再把约束修正量补回头部速度 `parts[i].vx += dummyHead.X - parts[i].x`（`620-621`）。随后根据腿部浸没液体数量判定游泳（>2 条腿或 2 腿+头，带 `swimCounter=100` 宽限，`STKM.cpp:627-653,681-720`）；否则走**步态状态机**（`0/2` 支撑相、`1/3` 摆动相，`STKM.cpp:805-827`）：支撑腿伸展、摆动腿收缩并做角度/角速度 PD 控制（13 个经验参数 `paramsBest/paramsFast/paramsSlow`，`STKM.cpp:64-69`，`STKM.cpp:837-877`），通过弹簧 `simSpring` 把反作用力施加给双腿与头部；腿部碰撞用 `collide()`（`STKM.cpp:209-323`）做**逐像素步进的线段碰撞**，返回上一安全点；冰/玻璃等滑面与游泳/“lazy leg”允许沿 X 或 Y 滑移（`244-297`）。跳跃在落地/墙面接触时把速度直接设为 `-verticalCoeff*downVec + horizontalCoeff*horizVec`（`STKM.cpp:905-960`），松键可“截断”跳跃高度（`879-902`）；`comm&8` 动作键根据能力发射粒子、给导体打火、开风扇或冲刺（ARAY dash 逐格试探 `try_move` 与 `collide` 找最远距离，`STKM.cpp:1021-1060`）。最后 `parts[i].ctype = playerp->elem` 回写。

**FIGH 的 AI（`FIGH.cpp:62-292`）** 是一个无寻路、无规划的**反应式状态机**：
- 目标选择：比较 `player` 与 `player2`（若在场且不是 INVIS）的腿部中点到自己的腿部中点距离，取最近者（`FIGH.cpp:83-105`）。
- 威胁评估：`shootable = Properties & (GAS|PART|LIQUID)`，`harmful = DEADLY|RADIOACTIVE || temp>=373.15 || temp<=173.15`，`dangerous = LIGH || (shootable && harmful)`（`FIGH.cpp:111-118`）。
- 站位：用 `cutoff = min(70, min(4/(1-loss), sqrt(400/g)))`（抛射物射程的经验公式，`FIGH.cpp:120-135`）定义理想交战距离，`score = |dist - cutoff| + cutoff` 越小越好；`horizSign/vertSign` 是目标相对方向在自己 `downVec/horizVec` 坐标系下的投影（`FIGH.cpp:107-109`）。
- 行动：若在朝向侧且 `|horizSign|` 落在 `spread+cutoff` 的 5 像素窗口、`|vertSign|<10` 就设置 `comm=8` 发射（`FIGH.cpp:137-141`）；受伤时按 `chance(20, life)` 触发随机反应——随机转向/跳/游、翻转方向（`148-172`）；否则追向 STKM（近身跳击，`173-177`）；若连续多帧 `score` 不下降则 `frustration++`，超过 10 后按 2/3 概率朝目标方向移动/跳/下潜，否则随机（`179-200` 及后续）。
- 落脚**没有 A*/流场寻路**：所有“寻路”都退化为“朝目标方向发指令 + 碰撞检测 + 卡住计数”。

**代价与边界**：这种设计对 2 个玩家火柴人 + 最多 100 个 FIGH 足够便宜（每个 FIGH 每帧只做常数级距离/碰撞查询），但无法表达多步规划、路径绕障或任务队列；`MAX_FIGHTERS=100` 与 `fighters[]` 直接数组也限制了规模（`Stickman.h:5`）。

### 4.3 生物/生长：把“基因”打包进粒子字段

- `PT_PLNT`（植物/树）的字段约定写在 `PLNT.cpp:43-47` 注释中：`ctype` 的 bit0 = 树或普通植物（`1` 为树模式，`PLNT.cpp:52-53`），bits 1..2 phase（2 bit）、bits 3..5 direction（3 bit）、bits 6..11 colour（6 bit）、其余 8 bit 为水量；`life` 作生长计数；`tmp..tmp4` 共 5×(若干位) 作分支位掩码与新相位。树生长只在 `278.15K < temp <= 343.15K` 进行，超出 `>373.15` 或 `<223.15` 则清零基因（`PLNT.cpp:55-70`）。
- `PT_SEED`（种子）字段约定见 `SEED.cpp:49-53`：`ctype/tmp..tmp4` 含义与 PLNT 相同，额外用 `ctype` 最高位表示“是否已与另一颗种子杂交”；`life` 作计时器；种子落在沙上并加水后长成树（`SEED.cpp:34` 描述）。
- 反应规则：PLNT 常规模式吸收邻域 WATR 等；SEED 与邻域种子交换基因 `[SEED.cpp:60+ 未逐行细读，标注未验证]`。

这类“在 56 字节粒子内做位域协议”的做法零额外内存，但**字段语义没有机器可校验的 schema**，只能靠注释（见第 12 章）。

### 4.4 任务/调度系统

- **模拟内没有任务/事件队列**：所有延迟行为靠 `life` 倒计时、`tmp` 计时器与概率（如 FIRE 的 `life=120..169`、SPRK 的 `life<=0` 回退、LAVA 的 `life` 由温度重算）。双缓冲 `wireless`/`portalp`、`CGOL` 计数、`ISWIRE` 计数是少数全局延迟状态。
- **后台任务**在 `src/tasks/`：`Task::Start()` 用 `std::thread([this]{ doWork_wrapper(); }).detach()`（`src/tasks/Task.cpp:5-18`），工作线程只写 `thProgress/thDone/thSuccess/thStatus/thError`（由 `taskMutex` 保护，`Task.cpp:75-120` 区域），主线程在 `TaskWindow`/`GameModel` 中周期性 `Poll()` 读取并通知 `TaskListener`。用于下载存档、生成缩略图、HTTP 请求等；它与模拟完全隔离，没有取消/优先级机制（另有 `AbandonableTask` 子类处理放弃）。
- **线程 RNG 分工**：`tpt-rand.h:33-38` 注释要求“模拟用 `Simulation::rng`、渲染器用 `Renderer::rng`、其它优先用独立实例，只有万不得已才用全局 `interfaceRng`”，这是可重现性的纪律来源。

## 5. 宏观系统

**不适用**：TPT 没有国家、文明、文化、宗教、经济、贸易、人口、政治、战斗宏观层，也没有跨地图的“历史演化”。其世界是单地图、无叙事、无 NPC 国家的物理沙盒；玩家（或 Lua 脚本）就是唯一的“上帝”。

但有一组可类比的**“环境宏观场 ↔ 微观粒子”耦合机制**值得在 WorldBox-like 中借鉴其层级关系：

1. **粗格场作为“宏观层”**：气压/风速（`Air::update_air`）、环境热（`update_airh`）、重力势（`Fft.cpp`）以 153×96 粗格存在，每帧在粒子之前整体更新（`BeforeSim`），粒子只做局部采样（`vx[y/CELL][x/CELL]`、`pv[y/CELL][x/CELL]`、`hv[y/CELL][x/CELL]`、`gravOut.forceX/Y`）。这与 WorldBox 用“格子/区块级气候、温度、湿度、魔力”驱动“像素级/实体级反应”的层级是同构的。
2. **场对粒子的三种耦合方式**，TPT 都给出了样例：
   - **推动/平流**：`vx += Advection*vx[cell] + pGravX`（`Simulation.cpp:2366-2367`）；
   - **阈值触发相变**：`pv > HighPressure` 或 `T < LowTemperature`（`Simulation.cpp:2800-2829`、`2523-2671`）；
   - **概率加权反应**：`Flammable + pv*10` 决定点燃概率（`FIRE.cpp:304-305`）、`c_heat/hc_total` 决定温度（`2494-2506`）。
3. **“宏观”系统的分频与门控**：`elementCount[]` 用于跳过没有对应元素的全局扫描（如 WIRE、LOVE/LOLZ、GoL，`Simulation.cpp:3793,3863,3894`），每 180 步全量重数（`3755`）。在 WorldBox-like 中，人口/经济/外交这类宏观系统可按“每 N 帧 + 脏区块”调度，而 TPT 的 `elementCount` 门控正是“按品类开关系统”的雏形。
4. **频道/端口全局数组**：`wireless[CHANNELS][2]`、`portalp[CHANNELS][8][80]`（`Simulation.h:139-140`、`CHANNELS=101`）是 `Simulation` 内少数“全局登记表”，用于跨位置的逻辑连接（温度分频道），可类比“城市/省份 ID 表”的粗粒度实现。

**宏观层缺失的教训**：TPT 证明了把“环境物理”做深可以撑起 15 年以上的玩家创作生态，但**没有任何宏观抽象**也意味着不存在“文明/生态总览、离屏模拟、人口统计”这类 LOD 能力——WorldBox-like 必须在 TPT 式的微观规则之上另建“区域聚合层/总览层”，并明确聚合层的更新频率与回写微观的耦合点。

## 6. 关键数据模型与数据结构

### 6.1 `Particle`（`src/simulation/Particle.h:5-22`）——56 字节 AoS

| 字段 | 类型 | 语义（结合用法） |
|---|---|---|
| `type` | `int` | 元素 ID（0=空，`PT_NONE`）；`PT_NUM=512` |
| `life` | `int` | 通用寿命/倒计时；**空闲链表的 next 指针**（`Simulation.cpp:1788`）；SPRK 剩余步数、FIRE 剩余寿命、STKM HP、LAVA 寿命、WIRE 等复用 |
| `ctype` | `int` | “携带的类型”：SPRK 下的原元素、LAVA/PIPE 的内容物、ICEI 的来源、PHOT 波长掩码、SEED/PLNT 基因等（`Particle.cpp:10`；`Element::CarriesTypeIn` 指示哪些字段允许被“画上类型”） |
| `x, y` | `float` | 浮点坐标（像素中心，取整 `int(x+0.5f)`）；连续运动与渲染共用 |
| `vx, vy` | `float` | 浮点速度（像素/帧） |
| `temp` | `float` | 温度（K），默认 `R_TEMP+273.15=295.15`（`Element.cpp:54`） |
| `tmp3, tmp4` | `int` | 元素私有临时量；`tmp3` 另用于存档中“旧存档的压力”兼容（`GameSave::PressureInTmp3`，`Simulation.cpp:241-244`） |
| `flags` | `int` | 位标志：`FLAG_STAGNANT=1`、`FLAG_SKIPMOVE=2`、`FLAG_MOVABLE=FLAG_PHOTDECO=FLAG_OLDSTKM=8`（兼容共用，`ElementDefs.h:35-42`） |
| `tmp, tmp2` | `int` | 元素私有临时量（如 PLNT 分支掩码、PHOT 跳过移动？、FIGH `tmp`=fighters 下标） |
| `dcolour` | `unsigned int` | 装饰色 ARGB（高位 alpha，`Renderer.cpp:314-317`；`create_part` 的 `pretty_powder` 也写入，`Simulation.cpp:1951-1963`） |

- 内存布局：14 个 4 字节字段连续排列，**56 字节**；`parts.data` 是 `std::array<Particle, NPART>`（`Simulation.h:43`），`NPART=235,008`，常驻 **13,160,448 字节 ≈ 12.55 MiB**。`SnapshotDelta.cpp:71-75` 用 `static_assert(sizeof(Particle) % 4 == 0)` 把 `Particle` 当 14 个 `uint32_t` 逐属性 diff（因为全部字段都是 4 字节）。
- 属性反射表：`Particle::GetProperties()`（`Particle.cpp:5-24`）用 `offsetof` 给出 `type/life/ctype/x/y/vx/vy/temp/flags/tmp/tmp2/tmp3/tmp4/dcolour` 的名称、类型、偏移；Lua 的 `partProperty`、属性工具、渲染器 `FindingElement` 都按偏移读写（`Renderer.cpp:500-518`、`LuaElements.cpp:13-53`）。`FIELD_TYPE=0, FIELD_LIFE=1, FIELD_CTYPE=2, FIELD_TMP=9, FIELD_TMP2=10, FIELD_TMP3=11, FIELD_TMP4=12`（`Particle.h:25-31`）是属性表下标而非结构体字段序。
- **选型理由**：AoS 便于每粒子顺序访问所有字段（主循环对每个粒子要读 type/x/y/vx/vy/temp）；`std::array` 无动态分配、可整体 `memset`（`Parts::Reset`，`Simulation.cpp:1008-1013`）；把空闲链表嵌在 `life` 里省掉额外 `vector<int>` 或标记位图 `[归纳]`。

### 6.2 `Element`（`src/simulation/Element.h:15-85`）——静态属性表

| 分组 | 字段（类型） | 默认值（`Element.cpp:4-55`） | 作用 |
|---|---|---|---|
| 身份/菜单 | `Identifier`(ByteString)、`Name`(String)、`Colour`(RGB)、`MenuVisible/MenuSection/MenuSort/Enabled`(int) | `"DEFAULT_INVALID"`, `""`, 洋红, 0/0/0/0 | UI 与存档按 `Identifier`（`DEFAULT_PT_XXX`）/`Name` 查找（`SimulationData.cpp:316-341`） |
| 物理系数 | `Advection`, `AirDrag`, `AirLoss`, `Loss`, `Collision`, `Gravity`, `NewtonianGravity`, `Diffusion`, `HotAir`(float)；`Falldown`(int) | 0, `-0.0f*CFDS`(即 `-0.0`), 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, `0.0f*CFDS`, 0 | 见 3.6 表；`NewtonianGravity` 是牛顿引力权重（STKM 设 0） |
| 反应属性 | `Flammable`, `Explosive`, `Meltable`, `Hardness`(int)；`PhotonReflectWavelengths`(unsigned int) | 0,0,0,30, `0x3FFFFFFF` | 点燃概率、爆炸位、旧版熔化、破坏分数、光子反射掩码（30 位波长） |
| 热 | `HeatConduct`(unsigned char)；`HeatCapacity`(float) | 128；1.0 | 导热概率/250；体积热容（不能为 0，`Element.h:44` 注释） |
| 类型位 | `Properties`(unsigned int)、`CarriesTypeIn`(unsigned int) | `TYPE_SOLID`(4)；0 | `TYPE_*` 五态 + `PROP_*` 标志；`CarriesTypeIn` 位掩码指示哪些字段携带“子类型” |
| 转换阈值 | `LowPressure/HighPressure/LowTemperature/HighTemperature`(float) + 对应 `*Transition`(int) | `IPL(-257)/IPH(257)/ITL(-1)/ITH(10000)`，过渡 `NT(-1)` | 通用相变表（第 3.4、3.7 节） |
| 函数钩子 | `Update`、`Graphics`、`Create`、`CreateAllowed`、`ChangeType`、`CtypeDraw`、`IconGenerator`（函数指针 / `unique_ptr` 工厂） | `Update=nullptr`, `Graphics=&defaultGraphics`, 其余 null | 见 7 章 |
| 默认粒子 | `DefaultProperties`(Particle) | 全 0，`temp=R_TEMP+273.15` | 每次 `create_part` 用它整块赋值（`Simulation.cpp:1939`） |

- 表本身：`SimulationData::elements` 是 `std::array<Element, PT_NUM>`（`SimulationData.h:130`），`GetElements()` 的 `DoOnce` 静态对象里对 `ELEMENT_NUMBERS` 宏展开的每个 `(name,id)` 调用 `elements[id].Element_##name()`（`ElementClasses.cpp:4-20`）。这段初始化用 `.cpp` 中的成员函数充当“构造脚本”，没有外部 JSON/XML 规则文件。
- `can_move[PT_NUM][PT_NUM]`（`char`，256 KiB，`SimulationData.h:134`）是启动时由 `init_can_move()` 预计算的碰撞/交换矩阵（见 3.6(2)），把“轻重/穿透/吞噬”等规则从热路径搬到了启动期。
- `graphicscache[PT_NUM]`（`gcache_item`，`SimulationData.h:131`、`gcache_item.h`）：缓存“无动态、无随机”的元素 `Graphics` 回调结果，避免每帧调用；只有当 `useLuaCallbacks`（存在 Lua 脚本时）才写入缓存并加 `elementGraphicsMx` 独占锁（`Renderer.cpp:330-362`、`SimulationData.h:136-143`）。

### 6.3 `Air`（`src/simulation/Air.h:7-34`）

| 字段 | 类型/尺寸 | 语义 |
|---|---|---|
| `sim` | `Simulation &` | 反向引用 |
| `airMode` | `int` | `AIR_ON/PRESSUREOFF/VELOCITYOFF/OFF/NOUPDATE`（`SimulationSettings.h:11-19`） |
| `ambientAirTemp`、`edgePressure`、`edgeVelocityX/Y`、`vorticityCoeff`、`convectionMode` | float/int | 边界与物理参数（默认 295.15K、0、0、0、0.1f、`AIRC_BOUSSINESQ`） |
| `ovx/ovy/opv/ohv` | `float[YCELLS][XCELLS]` ×4 | 更新缓冲（58,752 B ×4） |
| `bmap_blockair`、`bmap_blockairh` | `unsigned char[YCELLS][XCELLS]` ×2 | 空气阻断、环境热阻断（`bmap_blockairh` 最高位 `0x8`=完全阻断，其余位=导热衰减计数） |
| `kernel[9]` | `float[9]` | 3×3 高斯核（`exp(-2(i²+j²))` 归一化） |

`Simulation` 侧与空气共享的数据：`vx/vy/pv/hv`（`float[YCELLS][XCELLS]`，`Simulation.h:100-103`），`fvx/fvy` 风扇速度（`Simulation.h:146-147`）。所有场数据都是 `[YCELLS][XCELLS]` 的 C 数组（行优先、Y 在外层），便于 `memset`、`memcpy` 与整块遍历，也是 AoS 式“每格连续访问” `[归纳]`。

### 6.4 `RenderableSimulation` / `Simulation` 主要字段（`Simulation.h:86-176`）

| 字段 | 类型 | 大小/说明 |
|---|---|---|
| `vx, vy, pv, hv` | `float[YCELLS][XCELLS]` ×4 | 每张 58,752 B，共 235 KB |
| `bmap, emap` | `unsigned char[YCELLS][XCELLS]` ×2 | 墙/电导，每张 14,688 B |
| `parts` | `Parts` | 13.16 MB |
| `pmap, photons` | `int[YRES][XRES]` ×2 | 每张 940,032 B（0.90 MiB），存 `PMAP(id, type)` |
| `pmap_count` | `unsigned int[YRES][XRES]` | 940 KB，叠堆计数（`Simulation.h:153`） |
| `gol` | `unsigned int[YRES][XRES][5]` | 4.70 MB，GoL 邻域列表（`Simulation.h:144`） |
| `portalp` | `Particle[CHANNELS][8][80]` | 101×8×80×56 = 3.62 MB（即使不用传送门也常驻，见第 12 章） |
| `wireless` | `int[CHANNELS][2]` | 808 B |
| `part`（继承） | `playerst player/player2; fighterst fighters[100]` | 旁挂火柴人状态 |
| `gravIn/gravOut` | 粗格 `PlaneAdapter` | mass/mask 输入、forceX/Y 输出（各 14,688×4 B） |
| `elementCount[PT_NUM]` | `int[512]` | 增量计数，供门控使用 |
| `currentTick`, `frameCount`, `NUM_PARTS`, `CGOL`, `GSPEED`, `ISWIRE`, `emp_decor` 等 | int/uint64 | 全局计时/状态 |
| `rng` | `RNG`（`uint64_t s[2]`） | 模拟随机源（仅 `Simulation` 持有，不在 `RenderableSimulation`） |
| `grav` | `GravityPtr` | 牛顿引力求解器（延迟创建） |
| `air` | `std::unique_ptr<Air>` | 空气子系统 |

由于 `RenderableSimulation` 是 `Simulation` 的基类，渲染线程拷贝赋值时按基类切片拷贝（不含 `grav/air/rng/portalp/wireless/gol/elementCount`），但**包含全部 `parts/pmap/photons/场数组`**——这正是 8 章要核算的每帧拷贝成本。

### 6.5 其他关键容器与表

- **`builtinGol[NGOL=24]`**（`SimulationData.h:135`、`SimulationData.cpp:13-48`）：`BuiltinGOL{String name; int oldtype; int ruleset; RGB colour, colour2; int goltype; String description;}`（`BuiltinGOL.h:6-15`）。
- **`wtypes`（`std::vector<wall_type>`）** 19 项、`msections`（`std::vector<menu_section>`）16 项（`SimulationData.cpp:50-97`、`MenuSection.h:12-27`：`SC_WALL=0 … SC_DECO=15`）。
- **`CoordStack`**（`CoordStack.h:25-70`）：`unsigned short (*stack)[2]`，固定容量 `XRES*YRES`（235,008 项，约 940 KB），构造时 `new`，`push` 越界抛 `CoordStackOverflowException`；`Simulation::getCoordStackSingleton()`（`Simulation.cpp:512-517`）用 `thread_local` 单例，注释 "Future-proofing in case Simulation is later multithreaded"。它被 flood-fill（`flood_prop`、`FloodINST`、`flood_water`、`FloodParts`、`ApplyDecorationFill`）复用，避免每次分配栈。
- **`PlaneAdapter`**（`common/Plane.h`，被 `GravityData.h`、`GameSave.h`、`Brush.h` 使用）：给一维 `std::vector` 套上二维下标视图；存档的 `blockMap/pressure/...` 都是 `PlaneAdapter<std::vector<T>>`，以便按 `blockSize` 动态调整尺寸并用 `[x,y]` 读写。
- **`RNG`**（`common/tpt-rand.h:7-26`、`tpt-rand.cpp:10-24`）：xoroshiro128+，`State = std::array<uint64_t,2>`，提供 `gen()/operator()()/between(l,u)/chance(n,d)/uniform01()/uniform01Double()`；`chance(n,d)` 实现为 `next() % d < (unsigned)n`（`tpt-rand.cpp:44-49`），因此 `n>=d` 时恒真、`n<0` 恒假。

### 6.6 关键常量参数表（汇总）

| 参数 | 值 | 位置 | 用途 |
|---|---|---|---|
| `CELL / CELLS / RES / NPART` | 4 / 153×96 / 612×384 / 235,008 | `SimulationConfig.h:11-20` | 双网格尺寸 |
| `ISTP / CFDS / MAX_VELOCITY` | 2 / 1.0 / 1e4 | `SimulationConfig.h:32-34` | 插值步长、空气力系数、限速 |
| `AIR_TSTEPP / AIR_TSTEPV / AIR_VADV / AIR_VLOSS / AIR_PLOSS` | 0.3 / 0.4 / 0.3 / 0.999 / 0.9999 | `SimulationConfig.h:37-41` | 空气方程系数 |
| `M_GRAV` | 0.673 | `SimulationConfig.h:8` | FFT 引力缩放 |
| `MAX_TEMP / MIN_TEMP / MAX_PRESSURE` | 9999 / 0 / ±256 | `ElementDefs.h:5-11` | 温度/压力钳制 |
| `PMAPBITS / PT_NUM` | 9 / 512 | `ElementDefs.h:66,84` | 位置图打包 |
| `SURF_RANGE / NORMAL_MIN_EST / NORMAL_INTERP / NORMAL_FRAC` | 10 / 3 / 20 / 16 | `SimulationConfig.h:54-60` | 光子表面法线估计 |
| `GLASS_IOR / GLASS_DISP` | 1.9 / 0.07 | `SimulationConfig.h:61-62` | 玻璃折射率/色散 |
| `REFRACT` | `0x80000000` | `SimulationConfig.h:64` | 法线方向标志位 |
| `R_TEMP` | 22 | `SimulationConfig.h:66` | 室温（℃） |
| `vorticityCoeff` / `convectionMode` | 0.1f / `AIRC_BOUSSINESQ` | `Air.cpp:560-561` | 涡量/对流默认 |
| `advDistanceMult` | 0.7f | `Air.cpp:77` | 远距平流距离 |
| `CHANNELS` | 101 | `Simulation.h:24` | 无线/传送门频道 |
| `MAX_FIGHTERS` / `MAXSIGNS` | 100 / 16 | `Stickman.h:5`、`SimulationConfig.h:29` | 实体/告示牌上限 |
| `NGOL` | 24 | `SimulationConfig.h:49` | 内置 GoL 规则数 |
| 默认 `graphicscache`、`can_move` | 512×? / 256 KiB | `SimulationData.h:131,134` | 预计算表 |

## 7. 架构范式与解耦机制

### 7.1 范式占比

- **数据驱动（属性表 + 函数指针钩子）**：主导。元素的行为由 `Element` 表的 30 多个字段 + 7 个函数指针决定，195 个元素各自填充；没有脚本式规则 DSL（除 GoL 规则的字符串）。
- **OOP/继承**：少量，用于界面（`ui::Window/View`、`Tool`、`SimTool` 子类）与 `Simulation : RenderableSimulation`、`SimulationImpl`。模拟核心是过程式 C++：`Simulation` 的成员函数 + 匿名命名空间实现类。
- **ECS / Actor / 事件总线**：无 ECS、无 Actor；`CommandInterface::HandleEvent` 只有一个简单的 Lua 事件分发（`BeforeSimEvent`/`AfterSimEvent`，`LuaEvent.cpp:65-66`），不是通用总线。
- **MVC + Observer**：GUI 层 `GameModel`（状态/模型）↔ `GameView`（视图）↔ `GameController`（输入/命令），`GameModel::AddObserver` 注册后逐项 `Notify...Changed`（`GameModel.cpp:722-741`）。

### 7.2 元素扩展的注册流程（数据驱动核心）

1. 在 `src/simulation/elements/meson.build:1-198` 的 `simulation_elem_names` 列表中追加名字（顺序即元素 ID，**只能在末尾追加**以保持存档兼容）。
2. 新建 `XXX.cpp`，实现 `void Element::Element_XXX()`：设置属性字段、可选 `Update/Graphics/Create/CreateAllowed/ChangeType/CtypeDraw` 函数指针；`Update` 签名为统一宏 `UPDATE_FUNC_ARGS`（`sim, i, x, y, surround_space, nt, parts, pmap`，`ElementDefs.h:47-48`）。
3. meson 生成 `ElementNumbers.h`（`ELEMENT_NUMBERS(X)`），`ElementClasses.cpp` 自动调用 `elements[id].Element_XXX()`（`src/meson.build:208-219`、`ElementClasses.cpp:4-20`）；`Element.h:82-84` 用 `ELEMENT_NUMBERS` 声明 `Element_XXX()` 成员函数。
4. 若需要碰撞特例，在 `SimulationData::init_can_move()` 里加规则（`SimulationData.cpp:99-247`）；若需要渲染特殊效果，在 `ElementGraphics.h` 里的 `PMODE_*`/`EFFECT_*` 位上扩展并在 `Renderer::render_parts` 增加分支（`Renderer.cpp:736-921`）。
5. 若需要与其它元素反应：通常在“主动方”元素自己的 `Update` 中写邻域判定并调用 `sim->part_change_type/kill_part/create_part`；热/压相变尽量用 `Element` 的阈值字段而非写死。
6. Lua 层可进一步在运行时覆盖：`LuaElements.cpp:403-470` 读取元素表字段并写回；若给了 `Update/Graphics/Create` 函数，则把 `elements[id].Update` 等替换为 `luaUpdateWrapper/luaGraphicsWrapper/luaCreateWrapper` 并在 `lsi->customElements[id]` 保存回调（`LuaElements.cpp:433-460`）。`useLuaCallbacks` 为真时 `Renderer::render_parts` 在持有 `sd.elementGraphicsMx` 独占锁的前提下写 `graphicscache`（`Renderer.cpp:347-361`、`GameView.cpp:2152-2157`）。

### 7.3 避免“系统爆炸”的机制

- **统一运动引擎**：所有非能量粒子的移动由 `PlanMove/MovementPhase/eval_move/can_move` 处理，元素无需写自己的移动代码；差异仅由 9 个浮点系数 + `Falldown` 表达（`Element.h:26-35`）。
- **统一相变引擎**：温度/压力四阈值 + 通用相变代码（`Simulation.cpp:2411-2862`）覆盖绝大多数“X 遇热变 Y / 高压变 Z”的需求；“稀有例外”用 `ST` 宏集中在一个 `if/else` 链里。
- **重复逻辑集中、特例外置**：`FIRE.cpp` 的 `Element_FIRE_update` 被 SPRK/LAVA/其他火源复用（`SPRK.cpp:61` 直接调用 `Element_FIRE_update(UPDATE_FUNC_SUBCALL_ARGS)`）；`Element_BOMB_explode`、`Element_FILT_interactWavelengths` 等跨文件函数通过 `elements/XXX.h` 暴露（`Simulation.cpp:13-19` 包含 `elements/EMP.h`、`LOLZ.h`、`STKM.h`、`PIPE.h`、`FILT.h`、`PRTI.h`、`PLNT.h`）。
- **用“门控”而不是“回调”**：`BeforeSim` 里针对特定元素系统的逻辑多数放在 `Simulation.cpp`（LOVE/LOLZ、WIRE、PPIP、GoL），以 `elementCount[...] > 0` 作为开关，而不是注册通用系统接口——简单但把元素知识散到了模拟核心（如 `Simulation.cpp:3793-3860` 直接操作 `Element_LOVE_RuleTable`）。
- **代价**：跨元素反应硬编码较严重（`FIRE.cpp:165-320` 直接引用 20+ 种元素；`SPRK.cpp` 的 `switch(ct)` 覆盖十几类元件；`Simulation.cpp:1190-1502` 的 `try_move` 也内置了一大批 `//@ A + B -> C` 反应）。新增元素往往要修改多个既有文件，而非只写一个新文件 `[归纳]`。

### 7.4 依赖注入与配置

- 单例：`SimulationData::CRef()/Ref()`（`ExplicitSingleton`，`SimulationData.h:127`），全局偏好 `GlobalPrefs::Ref()`（`Fft.cpp:138` 读取 `FftwPlanMeasure`）。单例不是线程安全的通用注册表，但 `elementGraphicsMx` 的读写锁是对“渲染线程读元素图形属性、主线程写”的唯一保护（`SimulationData.h:136-143`）。
- 配置来源：`Config.template.h` 在构建时由 meson `configure_file` 生成 `Config.h`（`@DEBUG@`、`@SNAPSHOT@`、`@MOD@`、`X86_KILL_DENORMALS` 等开关）；`GlobalPrefs` 存用户偏好（FPS、撤销历史上限、CustomGOL 等，`GameModel.cpp:1660-1672`）。
- **热重载/插件**：没有动态库插件机制；扩展靠 Lua 控制台脚本（`src/lua/luascripts/`）与 `expElements`/custom tools。

### 7.5 一个值得学习的“反射式属性系统”

`StructProperty{ByteString Name; PropertyType Type; intptr_t Offset;}`（`StructProperty.h:12-36`）配合 `Element::GetProperties()`（`Element.cpp:57-109`）和 `Particle::GetProperties()`（`Particle.cpp:5-24`），使同一张表同时服务：
1. Lua 元素表读写（`LuaElements.cpp:421-440, 529-590`）；
2. Lua 粒子属性读写（`LuaSimulation.cpp:416-477`）与属性工具（`PropertyTool`）；
3. 游戏内“查找元素”过滤（`Renderer.cpp:490-518`）；
4. 旧字段改名别名：`Particle::GetPropertyAliases()`（`pavg0→tmp3`、`pavg1→tmp4`、`dcolor→dcolour`，`Particle.cpp:26-34`），以及 `StructProperty::Removed` 类型（`Element.cpp:94` 的 `"State"` 已移除，仅保留占位以防脚本报错）。

这套“`offsetof` + 类型枚举 + 版本迁移表”的轻量反射，对 WorldBox-like 的“符文/控制台/Mod 改实体属性”非常可直接借鉴。

## 8. 性能优化、并发与 GPU

### 8.1 线程划分总览

| 线程 | 创建点 | 职责 | 与模拟的关系 |
|---|---|---|---|
| 主线程（GUI/模拟） | `Main()`/`EngineProcess` | 事件泵、`GameController::Update`、`Simulation::BeforeSim/UpdateParticles/AfterSim`、工具编辑、`OnDraw` 的主线 | 唯一修改 `Simulation` 的线程 |
| 渲染线程 `rendererThread` | `GameView::StartRendererThread` → `std::thread([this]{ RendererThread(); })`（`GameView.cpp:2755-2785`，循环在 `2735-2753`） | 在只读副本 `rendererThreadSim` 上调用 `RenderSimulation(*rendererThreadSim, false)` | 主线程每帧 `*rendererThreadSim = *sim` 后 `notify_one`；渲染完成通过 `rendererThreadOwnsRenderer` 归还渲染器 |
| 牛顿引力线程 `GravityImpl::thr` | `GravityImpl::Init`（`Fft.cpp:186-207`） | 等 `stateCv` 被 `Dispatch()` 唤醒后执行 `Work()`（FFT 卷积），完成后 `working=false` 并 `notify_one` | 延迟一帧的属性；主线程 `Exchange()` 里 `Wait()`/`swap` |
| 后台任务线程 | `Task::Start()` 的 `std::thread(...).detach()`（`Task.cpp:15`） | 下载、缩略图等 | 不碰 `Simulation` |
| HTTP 工作线程 | `src/client/http/requestmanager/Libcurl.cpp:193` | libcurl 多路复用 | 不碰 `Simulation` |
| Lua 脚本线程？ | 无 | Lua 通过 `CommandInterface` 在主线程执行 | 与主线程同线程，修改模拟需经过锁与事件（见 9.4） |

**没有多线程粒子模拟**：`UpdateParticles(start,end)` 的分段接口只用于暂停慢放/调试（`GameModel::UpdateUpTo`），当前全部在 GUI 主线程调用（`GameController.cpp:942-946`）。`getCoordStackSingleton()` 用 `thread_local` 注释 "Future-proofing in case Simulation is later multithreaded"（`Simulation.cpp:512-517`），说明作者**曾考虑过**将来把 Simulation 多线程化，但当前并未做分块并行。GPU 计算：全仓库无 OpenCL/CUDA/Vulkan compute/SYCL 代码；唯一的“加速卡式”异步计算是 CPU 上的 FFTW 引力线程，以及可选的 `X86KillDenormals()`。

### 8.2 渲染线程模型与每帧拷贝成本

`GameController::ThreadedRenderingAllowed()`（`GameController.cpp:1790-1793`）给出开启条件：

```cpp
return gameModel->GetThreadedRendering() && !GetPaused() && !commandInterface->HaveSimGraphicsEventHandlers();
```

即：用户开启“线程化渲染”、未暂停、且没有 Lua 的 `Graphics` 事件处理器（因为 Lua 回调需要主线程的 Lua 状态机）。`GameView::OnDraw()`（`GameView.cpp:2168-2197`）在允许时：

1. `StartRendererThread()`（首次创建 `rendererThreadSim = std::make_unique<RenderableSimulation>()`、`rendererThreadResult = std::make_unique<RendererFrame>()`，并启动线程）；
2. `WaitForRendererThread()` 等上一帧渲染完成（`rendererThreadOwnsRenderer == false`）；
3. `AfterSimDraw(*sim)` 让 Lua/UI 处理事件；
4. `*rendererThreadResult = ren->GetVideo()` 把刚渲完的帧换到主线程的 `rendererFrame`；
5. `DispatchRendererThread()`：`ren->ApplySettings(*rendererSettings); *rendererThreadSim = *sim; rendererThreadSim->useLuaCallbacks = false; rendererThreadOwnsRenderer = true; notify_one()`（`GameView.cpp:2818-2829`）；
6. 主线程 `std::copy_n(rendererFrame->data(), ...)` 到 `Graphics` 缓冲（`GameView.cpp:2197`），逐帧 `SDLSetScreen()`。

**拷贝确实每帧全量发生**：`*rendererThreadSim = *sim` 调用编译器生成的 `RenderableSimulation::operator=`。`Parts::operator=` 只复制 `active` 个 `Particle`（`Simulation.h:64-70`，`std::copy(other.data.begin(), other.data.begin()+other.active, data.begin())`），但 `vx/vy/pv/hv`（235 KB）、`bmap/emap`（29 KB）、`pmap/photons`（2×940 KB = 1.88 MB）、`fighters`（100 个 `fighterst`）、`signs`（vector 深拷贝）都是全量。按 `sizeof` 估算，**即使 active=0 也约 2.2 MB/帧；若场景有 5 万粒子再 +2.8 MB**`[推断]`（按 `Particle=56B`、`int[384][612]=940,032B` 计算）。这解释了为什么线程化渲染默认只在未暂停时工作，且遇到 Lua 图形回调会被禁用（见第 12 章代价讨论）。`Renderer::render_parts` 里 `graphicscache` 的写发生在渲染线程；`RenderSimulation` 外层加 `std::unique_lock lk(sd.elementGraphicsMx)`（`GameView.cpp:2152-2157`），而主线程修改元素图形属性时也取 `unique_lock`（`LuaElements.cpp:420`），其它读取者取 `shared_lock`，这是该并发模型的关键同步点（`SimulationData.h:136-143`）。

### 8.3 单线程内的时间/空间预算手段

1. **双网格降维**：把需要 stencil 的物理场放到 1/16 格子上（`CELL=4`，`SimulationConfig.h:10-11`）。`update_air` 每帧对 14,688 格各做约 3 遍 3×3 邻域运算；同样算法若在 235,008 像素上做代价约 16 倍 `[推断]`。粒子采样时只做 `x/CELL` 下标除法。
2. **概率门替代全量精确计算**：热传导 `rng.chance(HeatConduct*gel_scale, 250)`（`Simulation.cpp:2449`）——低导热粒子大多数帧直接跳过相变块；FIRE 点燃 `rng.chance(Flammable + pv*10, 1000)`（`FIRE.cpp:304-305`）；水均衡 `chance(1,200)`；叠堆检查 `chance(1,10)`；`WATR+SLTW` `chance(1,2000)` 等。这些随机采样让“慢过程”的平均每帧成本从 O(元素数×邻域) 降到 O(命中数×开销)，同时天然产生“速率”语义。
3. **元素计数门控**：`elementCount[PT_WIRE]>0` 才扫全图 WIRE（`Simulation.cpp:3863`）、`elementCount[PT_LIFE]>0` 才跑 GoL（`3894`）、`elementCount[PT_LOVE/PT_LOLZ]>0` 才跑 9×9 规则（`3793`）、`emp_trigger_count` 才跑 EMP（`3918-3922`）、`ISWIRE>0` 才移位无线频道（`3900`）。`elementCount` 在 `create_part/kill_part/part_change_type` 中增量维护，每 180 帧全量重数纠错（`3755-3757`）。
4. **预计算表**：`can_move[512][512]` 在 `SimulationData` 构造时一次算好（`SimulationData.cpp:99-247, 343-349`），热路径的 `eval_move` 只做一次查表（`Simulation.cpp:1122`）。
5. **连续碰撞的短步长**：`PlanMove` 以 `ISTP=2` 像素为子步进行插值（`Simulation.cpp:2174-2238`）；快粒子（`MAX_VELOCITY=1e4`）最多需 5000 次子步，但绝大多数粒子速度很小（`< ISTP` 时走 2154-2164 的快速分支）。
6. **`Parts::Flatten` 的活前缀**：每帧最多 O(active) 遍历，不留空洞；`RecalcFreeParticles` 还用 `pmap_count` 同时统计叠堆并在下一次 `CheckStacking` 中使用（`Simulation.cpp:3379-3380`）。
7. **GoL 的位打包邻域表**（`Simulation.cpp:3443-3618`）：每格 5 个 `uint32_t` 同时编码“规则号/邻居计数/优势来源方向”，2 遍 O(RES) 扫描即可完成全图规则判定，避免对每个活格做 8 邻域重复读取。
8. **Graphics 缓存**：对返回“可缓存”的静态 `Graphics` 回调，第一次计算后写入 `graphicscache[t]`，之后每帧直接取（`Renderer.cpp:330-342`、`FIRE.cpp:419-420` 返回 0 表示动态不缓存）。`Renderer::render_parts` 设置 `drawing_budget = 1000000`（`Renderer.cpp:255`），对 SPARK/FLARE/LFLARE 这类可能画很多像素的效果做预算封顶。
9. **浮点环境**：`X86KillDenormals()`（`X86KillDenormals.cpp:5-9`）在 x86 上设置 `_MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON)` 与 `_MM_SET_DENORMALS_ZERO_MODE(_MM_DENORMALS_ZERO_ON)`（`PowderToy.cpp:530-533` 在 `USE_BLUESCREEN` 之后调用），避免温度/速度场里接近 0 的次正规数导致数百倍慢路径 `[推断]`；这是 3D 游戏里常见但在 CA 模拟里少见的细节。
10. **FFT 引力的跳过重算与异步**：`Gravity::Exchange` 用 `memcmp` 比较 `mass` 和 `mask`，相同则复用上次 `gravOut`（`Fft.cpp:225-229`）；FFT 在工作线程执行，主线程只做 `Wait()` 与 `swap`（`Fft.cpp:209-238`），正常每帧延迟约一帧。`FFTW_MEASURE` 默认开启（`Fft.cpp:138-140`）以换取执行期速度（首次计划耗时较长）。
11. **帧时间插桩**：`FrameTime::Span`（`FrameTime.h:43-60`、`FrameTime.cpp:7-60`）对每个阶段（`Simulation::RecalcFreeParticles`、`Air::update_air`、`GameModel::BeforeSim/UpdateUpTo/AfterSim` 等，`Simulation.cpp:3349`、`3732`、`GameModel.cpp:1698,1725,1736`）做 RAII 计时，按名称做 0.05 指数滑动平均，供 HUD 显示（`GameView.cpp:2636-2647`）。这是作者定位瓶颈的主要工具，但没看到公开的基准数据 `[自述]`。

### 8.4 没有 GPU 计算：现状与作者的空间

- 全仓库检索不到 OpenCL/CUDA/Vulkan compute 或 GLSL compute shader；`src/graphics/` 是纯 CPU 软件光栅（`VideoBuffer`/`RasterDrawMethods`），最终由 SDL 呈现；`android/`、emscripten 构建也是 CPU 实现。
- 唯一与“GPU 式异步”相似的是 `GravityImpl` 的“提交-等待-延迟消费”双缓冲流水线（`Fft.cpp:52-88, 102-134, 209-238`），以及把重活交给后台线程、主线程只在下一帧取结果的做法。这可以视为**“没有 GPU 时的 GPU 思维”**：把可延迟一帧的全局场计算从关键路径剥离。
- 作者的未竟优化线索：`Fft.cpp:107-111` 注释 "used to be a membwand but we'd need a new buffer for this, not worth it just to make this unalinged copy faster"；`Fft.cpp:213-218` "lazy init … this takes a noticeable amount of time; TODO: hide the wait somehow"；`Renderer.cpp:1626` "TODO: implement size"；`Simulation.cpp:1581-1607` 关于光子法线方向数目的 TODO。这些是明确的“已知性能/正确性债务”锚点（详见第 12 章）。

### 8.5 对 WorldBox-like 的性能启示

- **世界模拟的“热路径”几乎总是逐格/逐实体顺序循环**：在 10 万级单元上，单线程顺序扫描 + 定点数/float 紧凑数组的吞吐往往够用；真正稀缺的是“可延迟的全局场”（风、温度、引力、光照、湿度、疾病传播）如何低成本更新 —— TPT 的答案是粗格 + 概率门 + 异步延迟一帧。
- **框选巨量实体时**，先做“计数门控”（本项目 `elementCount`），再决定是否启动昂贵的系统扫描；比每个实体挂脚本回调更省。
- **确定性优先于并行**：TPT 把模拟锁在单线程、RNG 状态写进快照/存档，换来“存档可复现、撤销可回放、Lua 可预测”；如果 WorldBox-like 需要多人/回放，这条路比一开始就多线程更稳。并行化应优先放在渲染（拷贝只读快照）与可延迟求解器（FFT），而不是打散粒子遍历顺序。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档模型 `GameSave`（`src/client/GameSave.h:55-149`）

| 类别 | 字段 |
|---|---|
| 尺寸/版本 | `blockSize`(粗格数)、`blockContent`(Rect)、`version`(Version<2>)、`fromNewerVersion/fromUnstableVersion` |
| 容量开关 | `hasPressure`、`hasAmbientHeat`、`hasBlockAirMaps`、`hasGravityMaps`、`ensureDeterminism`、`hasRngState`、`rngState`、`frameCount` |
| 粒子 | `particlesCount`、`std::vector<Particle> particles` |
| 粗格图（按 blockSize 的 `PlaneAdapter<std::vector<T>>`） | `blockMap`(u8)、`fanVelX/Y`(f)、`pressure`(f)、`velocityX/Y`(f)、`ambientHeat`(f)、`blockAir/blockAirh`(u8)、`gravMass/gravForceX/gravForceY`(f)、`gravMask`(u32) |
| 选项 | `waterEEnabled`、`legacyEnable`、`gravityEnable`、`aheatEnable`、`paused`、`gravityMode`、`customGravityX/Y`、`airMode`、`ambientAirTemp`、`edgePressure/edgeVelocityX/Y`、`vorticityCoeff`、`convectionMode`、`edgeMode` |
| 其它 | `signs`（告示牌）、`authors`（作者 JSON）、`stkm`（`StkmData`：rocketBoots/fan 的玩家与 FIGH 索引列表）、`pmapbits` |

注意 `Particle` 序列化时对字段里“携带的子类型”做元素 ID 重映射：`CarriesTypeIn` 位掩码指示哪些字段（`Particle::PossiblyCarriesType()` 给出的 `life/ctype/tmp/tmp2/tmp3/tmp4`，`Particle.cpp:36-62`）需要按 `paletteLookup` 重映射，因此**增删元素会改变 ID**，老存档靠 `paletteLookup` 做新旧 ID 翻译（`GameSave.cpp:180-196`）。缺失元素由 `MissingElements` 记录并可在加载时发通知（`GameSave.cpp:197-203`）。

### 9.2 格式：OPS1 与 PSv 两代

`GameSave::Expand(data)`（`GameSave.cpp:206-238`）按魔数分派：
- `fuC`（0x66 0x75 0x43）或 `PSv`（0x50 0x53 0x76）→ `readPSv`（`GameSave.cpp:1345-…`，旧格式，含 77.0 之前版本）；
- `OPS` + 第 4 字节 `'1'` → `readOPS`（`GameSave.cpp:466-…`）；版本号更高则抛 `WrongVersion`；
- 其它 → `Corrupt`。

**OPS1 头（12 字节）与体**（写出在 `serialiseOPS`，`GameSave.cpp:2732-2777`；读出在 `readOPS`，`466-606`）：
- `header[0..3] = 'O','P','S','1'`；
- `header[4]` = 存档版本主号（`effectiveVersion[0]`）；
- `header[5]` = `CELL`（必须等于当前 4，否则 `InvalidDimensions`，`567-568`）；
- `header[6..7]` = `blockS.X, blockS.Y`（粗格数，须在 `CELLS` 范围内且不越界，`570-575`）；
- `header[8..11]` = 解压后 BSON 长度（u32 LE），读取端限制 `toAlloc > 209715200 (200MB)` 拒绝（`585-587`）；
- 之后是 **bzip2 压缩的 BSON**（`BZ2WCompress`/`BZ2WDecompress`，`GameSave.cpp:591, 2743`）。

**BSON 顶层字段**（`readOPS` 用 `getAddressIfUser`/`copyIf*` 读取，`GameSave.cpp:629-655`）：`parts`、`partsPos`（粒子位置差分/流式编码，最多 `(blockS*CELL)` 级，`938-1074` 处重建粒子列表）、`wallMap`、`pressMap`、`vxMap`、`vyMap`、`ambientMap`、`blockAir`、`gravity`、`fanMap`、`soapLinks`，以及 `legacyEnable`、`gravityEnable`、`aheat_enable`、`waterEEnabled`、`paused`、`gravityMode`、`customGravityX/Y`、`airMode`、`ambientAirTemp`、`edgePressure`、`edgeVelocityX/Y`、`vorticityCoeff`、`ensureDeterminism`、`rngState`（按原始字节存 `RNG::State`，`2693-2695`）、`frameCount`、`signs`、`authors`。顶部还有 `origin{minorVersion, releaseType}` 用于判定“来自更新版本/非稳定版”（`610-627`）。

**版本迁移**：
- 读旧版时 `Simulation::Load` 对旧版本做语义补丁：`save->version < Version(93,0)` 且 `ctype==SPC_AIR` 的 STKM 设置 `fan=true`；`< Version(88,0)` 的 `OLD_SPC_AIR` 同理（`Simulation.cpp:172-180, 188-196, 208-216`）；
- `GameSave::PressureInTmp3(type)` 旧存档把压力藏在 `tmp3`，加载时按 `includePressure` 决定是否清零（`Simulation.cpp:241-244`）；
- 旧 `fuC/PSv` 存档在 `readPSv` 中按 77.0 前后格式解析（`GameSave.cpp:1345-1372`：版本 >97 视为无效；`saveData[4]` 等）；
- 元素 ID 迁移靠 `paletteLookup` 与 `MissingElements`；
- 新版 OPS 存档被旧版本读取时 `fromNewerVersion` 标记，UI 可显示警告（`GameSave.cpp:623-627`、`PowderToy.cpp` 的 `ALLOW_FAKE_NEWER_VERSION` 构建开关）。

**保存/粘贴与局部存档**：`Simulation::Save(includePressure, Rect<int> partR)`（`Simulation.cpp:340-479`）把 `[partR]` 内的粒子（坐标相对化）、告示牌、粗格图与选项拷入 `GameSave`，并保存 `rng.state()`、`frameCount`、`stkm` 的火箭靴/风扇状态；`Simulation::Load(save, includePressure, blockP)`（`44-338`）按 `blockP*CELL` 偏移粘贴，处理 STKM/FIGH/SOAP 的 ID 重建（`soapList` 映射）、`CreateAllowed` 校验、旧粒子清除（`removeExistingParticles`）、再 `RecalcFreeParticles` 与 `ApproximateBlockAirMaps`（若存档没带 `blockAir` 图）、`gravWallChanged=true`。`PlaceSave` 工具栏走的就是 `GameController::PlaceSave` → `Simulation::Load`（`GameController.cpp:253-…`）。

### 9.3 快照与增量撤销（`Snapshot`/`SnapshotDelta`）

- **`Snapshot`**（`Snapshot.h:13-50`）是完整状态快照：`AirPressure/AirVelocityX/AirVelocityY/AmbientHeat`（`vector<float>`）、`Particles`（`vector<Particle>`，只到 `parts.active`）、`GravForceX/Y/Mass/Mask`、`BlockMap/ElecMap/BlockAir/BlockAirH`、`FanVelocityX/Y`、`PortalParticles`、`WirelessData`、`players`(2)、`fighters`(100)、`signs`、`fighcount`、`FrameCount`、`RngState`、`Authors`。`CreateSnapshot()`（`Editing.cpp:14-42`）直接从 `Simulation` 拷出；`Restore()`（`Editing.cpp:44-86`）先清空 `parts.data` 的 `type`、再逐字段拷回、`ResetNewtonianGravity`、`parts.active = NPART` 后 `RecalcFreeParticles(false)` 重建 `pmap` 与空闲链表。
- **`Snapshot::Hash()`**（`Snapshot.cpp:3-45`）对全部字段（排除 `signs` 与 `Authors`）做 FNV-1a 32 位哈希，`Simulation.cpp:2010?`/`LuaSimulation.cpp:2010` 暴露给 Lua（`sim->CreateSnapshot()->Hash()`），可用于测试/回放比对确定性。
- **`SnapshotDelta`**（`SnapshotDelta.h:9-81`、`SnapshotDelta.cpp:5-69` 大段注释）：双向差分 `d = B - A`。对固定尺寸字段（所有 `HunkVector<T>`：空气、重力、墙图、风扇、无线、portal、players、fighters）用“连续差异段 `Hunk{offset, diffs{old,new}}`”压缩；对 `Particles` 取新旧快照的公共前缀 `min(size)` 以 `uint32_t` 逐属性 diff（`ParticleUint32Count = 56/4 = 14`，`SnapshotDelta.cpp:71-75, 210-216`），尾部多余粒子进 `extraPartsOld/extraPartsNew`；对 `signs/Authors/FrameCount/RngState/fighcount` 用 `SingleDiff`（仅变化时保存 old/new）。`Forward(old)` 生成新快照、`Restore(new)` 生成旧快照（`221-293`），全程不修改入参。
- **历史管理**：`GameModel` 持有 `std::deque<HistoryEntry> history` 与 `historyPosition`（`GameModel.h:95`），`HistoryPush`（`GameModel.cpp:612-643`）在压入新全量快照时把上一条全量快照变成 `current` 与前一条的 delta（`prev.delta = SnapshotDelta::FromSnapshots(*rebaseOnto, *last); prev.snap.reset()`）；`HistoryRestore/Forward`（`569-610`）用 delta 在相邻快照间前后恢复；`undoHistoryLimit`（`GameModel.cpp:645-654`）限制历史长度，超出从 `deque` 前端弹出。**撤销只在“用户操作前”打点**：`GameView::OnMouseDown` 第一帧点击时 `c->HistorySnapshot()`（`GameView.cpp:1188`），工具修改前保存当前状态；`GameController::HistoryRestore()`（`GameController.cpp:174-194`）在首次撤销时先用 `beforeRestore` 保存当前状态以便重做回到“撤销前”。注意 `Snapshot` 不含“牛顿引力是否启用”“当前选中工具/画笔”“自定义 GoL”等编辑器设置（`Editing.cpp:76-78` 的 TODO 也承认重力启用态没进历史）。

### 9.4 Lua：数据驱动与 Mod 化

- **API 规模**：`LuaSimulation.cpp` 2,290 行提供 `Tpt.el`、`sim` 全局对象的读写方法（`LuaSimulation.cpp` 的 `static int ...(lua_State*)` 列表：`ambientHeatSim/heatSim/newtonianGravity/paused/partCount/velocityX/velocityY/ambientHeat/pressure/gravityMass/gravityMask/gravityField/elecMap/wallMap/fanVelocityX/fanVelocityY/partNeighbors/partChangeType/partCreate/partID/partPosition/partProperty/partKill/partExists/createParts/createLine/createBox/floodParts/createWalls/createWallLine/createWallBox/floodWalls/toolBrush/toolLine/toolBox/decoBrush/decoLine/decoBox/decoColor/floodDeco/clearSim/clearRect/resetTemp/resetPressure/saveStamp/loadStamp…`，`LuaSimulation.cpp:21-992` 区域）；`LuaElements.cpp` 909 行负责元素表与粒子属性的读写；`LuaTools.cpp` 431 行支持用户定义工具（`perform/click/drag/draw/drawLine/drawRect/drawFill/select` 回调，`LuaTools.cpp:304-311`）。
- **运行时改元素**（`LuaElements.cpp:403-470`）：`sim->element(id, table)` 遍历 `Element::GetProperties()` 按 `offsetof` 写入；若表含 `Update/Graphics/Create` 函数则保存 `LuaSmartRef` 并替换为包装函数；传 `false` 还原内置实现；`AssertMutableToolsEvent` 确保不在模拟中途改。
- **可缓存图形**：当 `elements[t].Graphics` 被换成 Lua 包装时，返回 0 强制不缓存；渲染线程在 `useLuaCallbacks` 为真时不吃缓存的并发路径，因此 `ThreadedRenderingAllowed()` 在存在图形事件处理器时返回 false（`GameController.cpp:1792`）。
- **事件**：`BeforeSimEvent`/`AfterSimEvent` 在 `GameModel::BeforeSim/AfterSim` 中通过 `CommandInterface::Ref().HandleEvent(...)` 派发（`GameModel.cpp:1729,1738`），Lua 侧事件常量见 `LuaEvent.cpp:65-66`。
- **自定义 GoL**：`ParseGOLString`/`SerialiseGOLRule`（`GOLString.cpp`），用户可在控制台/UI 添加 `CustomGOLData{rule, colour1, colour2, nameString}`，以 `rule` 为键排序后二分查找（`SimulationData.cpp:249-266`），并持久化到偏好 `CustomGOL.Types`（`GameModel.cpp:1660-1672`）。
- **脚本安装/分发**：Lua 脚本存放在用户目录（`Client::Ref().GetScriptsDir()` 等，见 `LuaScriptInterface.cpp`），支持 `io.open` 读写的沙箱限制由 `LuaFileSystem` 控制；`LuaHTTP`/`LuaSocketTCPHttp`/`LuaSocketTCPWebsocket` 让脚本可联网（Mod 生态的一部分）。

**确定性约束**：Lua 可以任意修改 `Simulation`；`EnsureDeterminism`（`GameSave.cpp:2689-2691`、`Simulation.cpp:457-462`）在保存时强制写入 `hasPressure/hasAmbientHeat` 并记录 `rngState`，但**快照哈希只覆盖模拟状态**；Lua 回调若在渲染线程与主线程之间共享状态（如读写全局表），需要脚本作者自行注意（框架只禁止在模拟中途改元素定义 `[推断]`）。

## 10. 表现层与交互/网络

### 10.1 渲染管线总览（`Renderer.h`、`Renderer.cpp`）

`Renderer` 继承 `RendererSettings`（渲染模式/显示模式/颜色模式/装饰等级等位掩码，`RendererSettings.h`）和 CRTP 的 `RasterDrawMethods<Renderer>`（像素写入原语：`DrawPixel/BlendPixel/AddPixel/AddFirePixel/AddPixel` 等，`RasterDrawMethods.h`/`RasterDrawMethodsImpl.h`）。成员：`video`(`RendererFrame`，输出帧)、`persistentVideo`（持久显示模式累积图，WINDOW.X×RES.Y）、`warpVideo`（引力透镜暂存）、`fire_r/g/b[YCELLS][XCELLS]`（每粗格火焰累积色）、`fire_alpha[CELL*3][CELL*3]`（`prepare_alpha(CELL, 1.0f)` 预计算的高斯核，`Renderer.cpp:1623-1641, 1711`）、`stats`（统计：`foundParticles`、`hdispLimitMin/Max`）。

`Renderer::RenderSimulation()`（`Renderer.cpp:24-48`）严格按以下顺序叠加：

1. `draw_grav()`（若 `gravityFieldEnabled`：每粗格按 `gravOut.forceX/Y` 画 4 步白色短线，`Renderer.cpp:1015-1039`）；
2. `DrawWalls()`：4×4 纹理画墙与通电发光（`1135-1388`）；
3. `render_parts()`：粒子（含 `photons` 顶上不画普通粒子、stickmen 延迟到最后），写火焰累积图（`242-970`）；
4. `DISPLAY_PERS` 时把 `video` 每像素乘以衰减（`RGB::Decay()`，`30-35`）；
5. `render_fire()`：把每粗格的火焰色用 `fire_alpha` 3×3 扩散叠加到 4×4 像素块，并更新下一帧的累积值（`1390-1428`）；
6. `draw_other()`：EMP 全屏蓝紫叠加（`972-994`）；
7. `draw_grav_zones()`：牛顿引力遮蔽区显示（`996-1013`）；
8. `DrawSigns()`：告示牌文字（`212-240`）；
9. `DISPLAY_WARP` 时 `render_gravlensing(video)` 三通道位移（`60-80`）。
10. 之前 `GameView::RenderSimulation` 会先 `ren->Clear()`（持久模式恢复 `persistentVideo`，否则清零）与 `RenderBackground()`（`GameView.cpp:2143-2158`）。

此外 `draw_air()`（`1051-1133`）在显示空气模式时用粗格颜色填 4×4 块：`DISPLAY_AIRP` 用 `PressureToColour`（正压红/负压蓝，`1041-1049`）；`DISPLAY_AIRV` 用 `RGB(|vx|, pv, |vy|)`；`DISPLAY_AIRH` 用 `HeatToColour`（热表×0.7）；`DISPLAY_AIRC` 自定义；`DISPLAY_AIRW` 用 `4*Air::vorticity`（正红负蓝，`1115-1122`）。空气显示模式的调用点很干净：`Renderer::RenderBackground()` 只有一行 `draw_air();`（`Renderer.cpp:19-22`），即空气/压力/温度/涡量色块先作为**背景**铺满 612×384 画面，再在 `RenderSimulation()` 中叠加引力线、墙、粒子与火焰（`Renderer.cpp:24-48`）。因此空气颜色不会盖住粒子，粒子之间透出的“底色”正是被 4×4 放大的粗格场。

### 10.2 `render_parts()` 的渲染规则

对 `sim->parts[0 .. active)` 顺序遍历（`Renderer.cpp:960-963`），每个粒子调用 `renderPart(i, deferStickmen=true)`（`284-957`）：

1. 若 `stickmen` 类型（STKM/STKM2/FIGH）先入 `stickmen` 列表延迟到最后画（`288-292`、`966-969`），避免被其它粒子覆盖。
2. 若该像素在 `photons` 上有一个非 stickman 的能量粒子，而当前粒子不是能量，则跳过（能量粒子在“上层”，`300-303`）。
3. 默认 `pixel_mode = PMODE_FLAT`，`cola=255`，颜色取元素 `Colour`；读 `dcolour` 的 alpha/R/G/B（`305-317`）；`decorationLevel == decorationAntiClickbait` 时把几乎透明的杂乱装饰清掉（`319-328`）。
4. 取 `graphicscache[t]`（若已缓存）或调用 `elements[t].Graphics(gfctx, cpart, nx, ny, &pixel_mode, &cola, &colr, &colg, &colb, &firea, &firer, &fireg, &fireb)`（`330-362`）。`GraphicsFuncContext` 提供 `ren`、`sim`、独立 `rng`、pipe 子调用上下文（`Renderer.h:19-26`）。
5. `PROP_HOT_GLOW` 温度接近 `HighTemperature-800` 时用 `sin` 梯度加亮（`363-370`）。
6. 根据当前 `renderMode` 对 `pixel_mode` 降级：`FIRE_ADD` 无则加 `PMODE_GLOW`、`FIRE_BLEND` 无则加 `PMODE_BLUR`、`PMODE_BLUR` 无则退化为 `PMODE_FLAT`、`PMODE_GLOW` 无则降级为 `PMODE_BLEND`；再与 `renderMode` 按位与裁剪（`372-383`）。
7. `colorMode` 覆盖颜色：`COLOUR_HEAT` 按 `heatTable` 1024 级映射并将发光模式改为 BLUR/FLAT（`386-400`）、`COLOUR_LIFE` 用 `sin(sqrt(life)*0.4)` 灰阶（`401-416`）、`COLOUR_BASC` 纯元素色（`417-423`）、`COLOUR_DEST` 用 `DestructibilityScore` 灰阶（`424-436`）；`COLOUR_GRAD` 用温度正弦抖动（`457-463`）；装饰色按 alpha 混合 `col = (deca*decr + (256-deca)*col)>>8`（`439-455`）；`FindingElement` 高亮匹配粒子、其余变暗（`~485-535`）。
8. 按 `pixel_mode` 位依次应用绘制原语（`537-955`）：`EFFECT_LINES`（SOAP 连线）、`PSPEC_STICKMAN`（画头/颈/腿/火箭靴/护盾，使用 `cplayer->legs[]` 与 `downVec`，`551-735`）、`PMODE_FLAT`（直接写 `video[{nx,ny}]`）、`PMODE_BLEND`、`PMODE_ADD`、`PMODE_BLOB`（中心 + 4 邻 223 alpha + 4 对角 112 alpha）、`PMODE_GLOW`（中心 192 alpha + 4 邻 96 + 半径到 6 的十字与菱形小 alpha，`762-785`）、`PMODE_BLUR`（±3 的菱形低 alpha 累积，`786-800`）、`PMODE_SPARK`（按 `life*4 + flicker` 指数衰减的十字星芒，受 `drawing_budget` 限制，`801-818`）、`PMODE_FLARE/LFLARE`（按速度与 flicker 的衰减星芒，`819-864`）、`EFFECT_GRAVIN/GRAVOUT`（用 `orbitalparts_get` 画轨道式引力粒子，`865-900`）、`EFFECT_DBGLINES`（鼠标悬停显示 wifi/portal 通道连线，`901-921`）；最后按 `FIRE_BLEND/FIRE_ADD/FIRE_SPARK` 把 `firea/firer/g/b` 混入 `fire_r/g/b[cell]`（`922-955`）。
9. `render_fire()`（`1390-1428`）对每个粗格：用 `fire_alpha` 在 `[-CELL, 2*CELL)` 范围叠色到视频帧；然后 `r = r*8 + Σ 3×3 邻格 r; r /= 16; fire_r = r>4 ? r-4 : 0` 做** 3×3 扩散 + 衰减**（g/b 同）。`fire_alpha` 核由 `expf(-0.1f*(i*i+j*j))` 在 `[-CELL,CELL)` 卷积 `CELL×CELL` 的种子块形成（`1623-1641`）。

**设计要点**：
- 渲染是**无状态纯函数**（除 `graphicscache` 与 `fire_r/g/b` 累积），输入只有只读 `RenderableSimulation` 与 `RendererSettings`；所以能复制一份 `RenderableSimulation` 给渲染线程。
- 元素把“怎么画”拆成“颜色 + `pixel_mode` 位掩码”回调，通用渲染器再按位组合效果——新增视觉风格只在 `ElementGraphics.h` 加位、在 `render_parts` 加一段。
- 显示模式（热量/压力/空气/持久/涡量/引力透镜/blob）是同一渲染器的正交开关，而不是多套渲染器。

### 10.3 交互：笔刷、工具与端到端调用链

**笔刷**：`Brush`（`gui/game/Brush.h`）用两个 `PlaneAdapter<std::vector<unsigned char>> bitmap/outline` 在 `[-r, r]` 区间内描述形状，迭代器 `begin/end` 只枚举 `bitmap` 为真的偏移（`Brush.h:16-54`），因此所有工具只需 `for (ui::Point off : brush)` 即可适配任意形状（`Editing.cpp:768-773`、`simtools/WIND.cpp:25-33`）。`Brush` 有方形/圆形/三角形默认笔刷与用户自定义。

**工具**：`ui::Tool` 基类（`tool/Tool.h`）提供 `Click/Draw/DrawLine/DrawRect/DrawFill/Drag` 虚函数；`ElementTool::Draw` 直接调用 `sim->CreateParts(-2, x, y, ToolID, brush, -1)`（`tool/ElementTool.cpp:6-8`）；`WallTool`/`DecorationTool`/`SignTool`/`PropertyTool`/`GOLTool`/`SampleTool` 各自覆盖；环境工具是 `SimTool`，用函数指针 `perform/performDrawLine/performDrag` 表注册（`simtools/HEAT.cpp:15-36`、`simtools/WIND.cpp:14-37`、`SimTool.h`、`ToolCommon.h`、`mesh` 生成 `ToolNumbers.h`）。`GameController::DrawPoints`（`GameController.cpp:399-418`）与 `DrawLine/DrawRect/DrawFill`（`363-397`）是工具分派入口，它们读取 `gameView->ShiftBehaviour()/CtrlBehaviour()/AltBehaviour()` 写入 `activeTool` 的标志并调用 `Draw`/`DrawLine`。

**端到端调用链 A：鼠标按下放置元素（输入 → 状态 → 渲染 → 存档）**

1. SDL 事件：`PowderToySDL.cpp` 的 `EventProcess` 收 `SDL_MOUSEBUTTONDOWN` → `engine.onMouseDown(x,y,button)`（`PowderToySDL.cpp:367-381`：`case SDL_MOUSEBUTTONDOWN:` 读 `event.button.x/y/button` 后调 `engine.onMouseDown(mousex, mousey, mouseButton)`），引擎再调 `GameView::OnMouseDown`。
2. `GameView::OnMouseDown(x,y,button)`（`GameView.cpp:1153-1204`）：记录 `currentMouse`；若 `altBehaviour` 改中键（`1156-1157`）；在模拟区域内根据按键选 `toolIndex`（左 0/右 1/中 2，`1173-1180`）；`c->SetLastTool(lastTool)`；`isMouseDown = true`；**`c->HistorySnapshot()`（`1188`）** 写入撤销点；按 `drawMode` 调用 `c->DrawPoints(toolIndex, lastPoint, currentPoint, false)` 或 `DrawFill`（`1189-1201`）。
3. `GameController::HistorySnapshot()`（`GameController.cpp:196-202`）→ `HistoryPush(sim->CreateSnapshot())`：`Simulation::CreateSnapshot()`（`Editing.cpp:14-42`）拷贝全部状态（含 `RngState`、`FrameCount`）→ `GameModel::HistoryPush`（`GameModel.cpp:612-643`）把上一快照与本次快照之间做 `SnapshotDelta::FromSnapshots` 并存入 `history` `deque`。
4. `GameController::DrawPoints`（`399-418`）→ `activeTool->Draw(sim, brush, newPos)` → `ElementTool::Draw`（`ElementTool.cpp:6-8`）→ `Simulation::CreateParts(-2, x, y, c, brush, flags)`（`Editing.cpp:742-775`）：对 `brush` 的每个偏移调用 `CreatePartFlags(-2, x, y, c, flags)`（`Editing.cpp:358-406`）。
5. `CreatePartFlags` 根据 `flags`（`REPLACE_MODE`/`SPECIFIC_DELETE`/默认）决定替换/删除/新建，最终 `create_part(p=-2, x, y, TYP(c), ID(c))`（`Simulation.cpp:1839-1974`）：
   - 边界与元素启用校验（`1845-1846`）；
   - 若是 `PT_SPRK` 且非 `p==-3`，特殊处理给导电体/INST 打火并返回（`1848-1871`）；
   - `p==-2` 时：若 `pmap[y][x]` 非空且目标元素有 `CtypeDraw` 钩子（如 CLNE/BCLN），调用 `CtypeDraw` 改目标的 ctype 并返回（`1873-1881`）；否则若目标被墙阻止或光子已存在且新粒子是能量则失败（`1882-1885`）；
   - 调 `CreateAllowed` 钩子（1888-1892）；
   - `p == -2` 一律走 `parts.Alloc()` 分配新粒子（`1909-1914`）；
   - `parts[i] = elements[t].DefaultProperties; parts[i].type = t; parts[i].x = x; parts[i].y = y;`（`1939-1942`）；
   - 写 `pmap[y][x] = PMAP(i,t)` 或 `photons`（`1945-1948`）；
   - `pretty_powder` 时给粉末写带随机 alpha 的 `dcolour`（`1951-1963`）；
   - 调 `Create` 钩子（如 FIRE 设 `life=rng.between(120,169)`，`FIRE.cpp:423-426`；SPARK 等）、`ChangeType` 钩子（旧类型→新类型回调，STKM 初始化腿），`elementCount[t]++`，返回下标（`1966-1973`）。
6. 下一次 `EngineProcess` 的 `SimTick` → `GameController::Update` → `GameModel::UpdateUpTo(NPART)` → `BeforeSim`（重建 `pmap`、跑空气/热/引力、GoL 等）→ `UpdateParticles(0, NPART)`（新粒子经历 3.2 的七阶段）→ `AfterSim`。
7. 下一次 `Draw` → `GameView::OnDraw`（`GameView.cpp:2168-2197`）：若开启线程化渲染，`WaitForRendererThread()` → `DispatchRendererThread()` 里 `*rendererThreadSim = *sim` → 渲染线程 `RenderSimulation(*rendererThreadSim, false)` → `Renderer::Clear()`、`RenderBackground()`、`RenderSimulation()`（`render_parts` 用更新后的 `parts/pmap` 画像素）→ `WaitForRendererThread()` → `rendererFrame = rendererThreadResult` → 主线程 `std::copy_n(rendererFrame->data(), ..., g->Data())` → `engine.Draw()` 完成窗口绘制、`SDLSetScreen()` 呈现。
8. 存档路径：`GameController::Save`/`TakeSave` → `Simulation::Save(includePressure, RES.OriginRect())`（`Simulation.cpp:340-479`）→ 运行时的 `parts/pmap/bmap/场` 被拷入 `GameSave`（含 `rngState`、`frameCount`）→ `GameSave::Serialise()`（`GameSave.cpp:263-278`）→ `serialiseOPS()` 产出“OPS1 头 + bzip2(BSON)”（`2732-2777`）→ 写文件或上传服务器。注意**撤销/重做走的是 `Snapshot`/`SnapshotDelta` 内存路径**；到磁盘/网络才走 OPS1/bzip2/BSON 路径——两套序列化相互独立（见 9.2、9.3）。

**右键菜单/工具选择、键盘事件**：`GameView::OnKeyPress`（`GameView.cpp:1360` 起）处理快捷键（撤销 Ctrl+Z 调 `c->HistoryRestore()`、重做 `c->HistoryForward()`，`1425-1427`）；`OnMouseUp`（`1220-…`）完成矩形/直线/选区操作。UI 布局在 `GameView::OnDraw` 中绘制（菜单、工具栏、提示、调试 HUD）。

### 10.4 调试/可观测工具

- `src/debug/` 的调试叠加层（`DebugParts`、`ElementPopulation`、`AirVelocity`、`ParticleDebug`、`SurfaceNormals`）实现统一 `Draw()` 接口，由主界面按调试标志调用 `[各文件未逐行读，仅目录/签名]`。
- 渲染器内置调试显示：`DISPLAY_PERS` 持久轨迹、`DISPLAY_WARP` 引力透镜、`EFFECT_DBGLINES` 通道连线、`COLOUR_HEAT/LIFE/GRAD/DEST` 着色、`FindingElement` 搜索高亮（`Renderer.cpp:386-436, 901-921, 1598-1609`）。
- `Renderer::ApproximateAccumulation()`（`Renderer.cpp:50-58`）连续 15 次 `render_parts(); render_fire(); Clear();` 让火焰/发光累积图收敛到“伪稳态”，由 `SaveRenderer.cpp:36`（存档缩略图）与 `PowderToyRenderer.cpp:60` 在 `sim->Load(...)` 后调用（`PowderToyRenderer.cpp:52-62`）。
- `FrameTime` HUD（`GameView.cpp:2636-2647` 遍历 `frameTime->GetLastSpans()` 显示各 span 的 µs 平均）是项目自带的主要性能观测手段；`SimulationSample`（`Sample.h:5-21`、`Editing.cpp:122-160` `GetSample`）给状态栏/悬挂提示提供光标下的粒子、墙、空气压力/温度/速度、引力矢量与粒子总数。

### 10.5 网络与多人

- **无实时多人/联机同步**：全仓库检索 `multiplayer|netplay|rollback|lockstep|replay` 无匹配；没有客户端预测/回滚、没有帧同步协议。游戏是单机沙盒 + 在线社区存档。
- 网络设施：`src/client/http/`（libcurl 多路复用线程，`Libcurl.cpp:145-147, 193-194`）、`Client`/`ClientListener`、`SaveInfo`/`User`/`Comment`/`Search` 等 API 模型；游戏内操作有 `ExecVoteRequest`（投票，`GameModel::Tick` 轮询 `CheckDone`，`GameModel.cpp:661-686`）与登录/上传/下载；`GameController::Save` 收集元数据（标题/描述/标签）后上传 `[未逐行读 client 上传实现]`；`ThumbnailRendererTask` 用后台线程渲染缩略图。
- `LuaSocketTCPHttp`/`LuaSocketTCPWebsocket`/`LuaHttp` 让 Lua Mod 能联网；`Config.template.h` 的 `SERVER/STATICSERVER/UPDATESERVER/ENFORCE_HTTPS/SECURE_CIPHERS_ONLY` 是发布/更新/在线服务器的编译期配置。
- **确定性带来的潜在能力**：因为单线程、RNG 可保存、`Snapshot::Hash()` 可计算，若要做“指令日志回放”（把玩家输入/工具调用记录后重放）或“共享种子挑战”，现有架构已具备基础，但项目本身没有实现这类功能 `[推断]`。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 分组：Must = 不抄会走大弯路；Should = 强烈建议；Nice = 有余力再上。每条给出“机制—为什么—落地要点—来源锚点—适配代价”。括号中的“适配代价”以“低（<1 人周概念验证）/中（需改动数据层或工具链）/高（牵涉架构重写）”粗略估计 `[自述]`。

### Must

1. **像素网格 + 粗格场双网格分层**（最值得抄）
   - 机制：离散个体（粒子/单元）放在 1× 像素网格；风、气压、温度、引力等需要邻域模板的连续场放在 `CELL=4` 的 1/16 粗格上；粒子每帧只读所在粗格的值与相邻粗格。
   - 为什么：把 O(N×stencil) 的全局 PDE 成本降到 1/16，同时保留像素级的碰撞与视觉细节；粗格与像素的 4×4 映射让“背景色块 + 前景粒子”渲染天然成立。
   - 落地要点：`struct CellField { static constexpr int CELL=4; std::vector<float> vx,vy,pv,hv; };` 每帧在粒子之前更新，粒子用 `x/CELL` 采样；字段与粒子网格尺寸均为编译期常量，用 `std::array`/裸数组 + `memset` 整块清零；`bmap_blockair` 由墙图派生并缓存。
   - 锚点：`src/SimulationConfig.h:10-20,32-41`；`src/simulation/Air.h:7-34`；`src/simulation/Simulation.h:100-106`；`src/simulation/Air.cpp:260-497`；`src/simulation/Simulation.cpp:2341-2342,2366-2367`。
   - 适配代价：低（WorldBox-like 可先用 1/4 或 1/8 粗格做“风/温度/魔力/疾病”叠加层）。

2. **定长粒子数组 + 侵入式空闲链表 + 位置图（pmap）**
   - 机制：`std::array<Particle, NPART>` 预分配，`life` 字段在空闲时当 next 指针，`Flatten()` 每帧把活粒子压实到 `[0, active)`；`pmap[y][x] = (id<<9)|type` 提供 O(1) 位置反查；能量粒子单独用 `photons` 网格（可与其他粒子叠放）。
   - 为什么：顺序遍历的缓存命中极高、零堆分配、无指针失效与 GC；`active` 前缀保证空世界也几乎零成本；`id+type` 打包一个 int 即可同时拿到实体与类型。
   - 落地要点：`struct Grid { int w,h; std::vector<T> cells; }`；`uint32_t loc = (id << 9) | (type & 511)`；任何移动/生成/销毁都同步维护 `pmap` 与 `active/pfree`；每帧 `RebuildLocator()`（对应 `RecalcFreeParticles`）兜底并顺带做寿命衰减。
   - 锚点：`src/simulation/Simulation.h:38-84`；`src/simulation/Simulation.cpp:1751-1790,1839-1974,1995-2010,3347-3441`；`src/simulation/ElementDefs.h:66-85`。
   - 适配代价：中（需要让所有生成/销毁/移动路径都经过统一的 `create/move/kill/changeType` 四原语）。

3. **“场先于粒子”的确定性固定顺序 + 单线程模拟**
   - 机制：`BeforeSim`（场更新、重建位置图、寿命衰减、墙阻挡派生、按元素计数门控的全局系统）→ `UpdateParticles(0, active)`（每粒子：越界/墙判定 → 风场反作用 → 邻域 → 速度 → 相变 → 元素 `Update` → 移动）→ `AfterSim`；每步无 `dt`、全顺序执行，RNG 状态可快照。
   - 为什么：确定性（存档/撤销/回放/Lua 可预测）、调试可重放、没有数据竞争；帧率低时“变慢”而不是“物理爆炸”。
   - 落地要点：把一帧写成显式阶段函数列表；禁止元素回调里调用随机数顺序不确定的并行；每个系统带 `willUpdate`/计数门控；给 `start,end` 分段接口便于慢放/断点（但别误用为并行分块）。
   - 锚点：`src/gui/game/GameModel.cpp:1696-1721`；`src/simulation/Simulation.cpp:2292-2409,3727-3926`；`src/common/tpt-rand.cpp:10-24`；`src/simulation/Editing.cpp:40`；`src/simulation/Snapshot.cpp:3-45`。
   - 适配代价：低（单线程原型起步最简单）。

4. **元素属性表 + 四阈值转换 + 概率门**
   - 机制：每种物质是 `Element` 表的一行：9 个物理系数 + `Falldown` 分类 + `Properties` 位 + `HeatConduct/HeatCapacity` + 压力/温度四阈值与目标 + 函数钩子；`can_move` 矩阵启动时预计算。热传导、点燃、水均衡等慢过程用 `rng.chance(p, denom)` 采样而不是每帧精确计算。
   - 为什么：新增物质主要是“填一行表 + 写一个可选的 `Update`”，无需改引擎；采样概率把平均成本压到与“事件率”成正比，且天然提供速率/统计味道。
   - 落地要点：`struct ElementDef { float advection, airDrag, loss, collision, gravity, diffusion; int falldown; uint32_t properties; float tempHigh, tempLow, presHigh, presLow; int transHigh, transLow, transPHigh, transPLow; std::function<void(Sim&, int id)> update; };` 默认转换阈值取“永不触发”的哨兵；通用相变在移动/热量阶段之后统一判断。
   - 锚点：`src/simulation/Element.h:15-85`；`src/simulation/Element.cpp:4-109`；`src/simulation/TransitionConstants.h:4-13`；`src/simulation/Simulation.cpp:2411-2862,2449,2787-2860`；`src/simulation/SimulationData.cpp:99-247`；`src/simulation/elements/FIRE.cpp:304-317`。
   - 适配代价：中（若 WorldBox-like 用“像素/体素 + 元素”底层）。

5. **快照 + 增量差分撤销历史**
   - 机制：操作前拍全量 `Snapshot`（含 RNG 状态、frameCount）；历史里保存相邻快照的 `SnapshotDelta`（固定字段按连续差异段 `Hunk`，粒子按 14×u32 公共前缀 diff，小字段用 `SingleDiff`），`Restore/Forward` 双向重建；undo 栈用 `deque` 限长。
   - 为什么：沙盒玩家高频撤销/重做；全量快照对大世界太贵，而只存“操作日志”又难以覆盖物理模拟的副作用；差分快照是折中，且能保证状态完全一致。
   - 落地要点：快照字段全部选 POD/vector；差分器按“字段类型静态大小 vs 动态大小”分类；粒子按公共前缀 + 尾部增量处理；操作入口（鼠标按下/工具调用前）统一 `PushHistory()`；注意把**影响模拟的全局开关**也放进快照（TPT 漏了牛顿引力启用态，见 `Editing.cpp:76-78` TODO）。
   - 锚点：`src/simulation/Snapshot.h:13-50`；`src/simulation/SnapshotDelta.h:9-81`；`src/simulation/SnapshotDelta.cpp:5-69,71-75,182-293`；`src/simulation/Editing.cpp:14-86`；`src/gui/game/GameModel.cpp:559-643`；`src/gui/game/GameController.cpp:174-222`；`src/gui/game/GameView.cpp:1188`。
   - 适配代价：中。

6. **数据驱动的“元素/物种表 + 统一接口”注册机制（含脚本覆盖）**
   - 机制：每个元素一个源文件实现 `Element_XXX()`；构建期生成 ID 宏表；`offsetof` 属性反射表同时服务脚本/工具/过滤/存档迁移；Lua 可运行时改表项与替换 `Update/Graphics/Create` 钩子。
   - 为什么：可读、可 diff、可增量编译；脚本扩展不需要重新编译；反射表让 UI/控制台/过滤器自动支持新字段。
   - 落地要点：`template<class T> struct Field { const char* name; Type type; size_t offset; };` 每个组件/物种声明 `static constexpr auto fields`；加载器/脚本引擎/Lua 通过 `memcpy`/`offsetof` 读写；新增物种时按“列表追加 + 默认值表”注册，旧存档靠 ID 映射表迁移。
   - 锚点：`src/simulation/Element.cpp:57-109`；`src/simulation/StructProperty.h:12-36`；`src/simulation/ElementClasses.cpp:4-20`；`src/meson.build:208-219`；`src/lua/LuaElements.cpp:403-470`；`src/simulation/Particle.cpp:5-34`。
   - 适配代价：中。

### Should

7. **异步“延迟一帧”的全局场求解器（FFT 引力/湿度/人口扩散等）**
   - 机制：独立 worker 线程 + 双缓冲输入输出；主线程每帧提交输入（`swap` 指针），取回上次结果用于本帧；若输入 `memcmp` 未变则跳过计算；首次启用允许同步初始化（可后续改为预热）。
   - 为什么：把重计算的全局场从关键路径移除；一帧延迟对“重力/气候/舆情”这类慢变量几乎不可感知；纯 CPU 也能获得接近“GPU 流水线”的收益。
   - 落地要点：`struct AsyncSolver { InBuf in; OutBuf out; bool busy; void Exchange(...) { Wait(); swap(out, worker.out); if (dirty) { swap(in, worker.in); Notify(); } } };`；主线程每帧只读 `out`；在快照里同时保存 in/out 与 dirty 标志。
   - 锚点：`src/simulation/gravity/Fft.cpp:52-88,102-134,186-251`；`src/simulation/gravity/GravityData.h:9-30`；`src/simulation/Simulation.cpp:3739-3744,3946-3967`。
   - 适配代价：中（需要把该场做成可序列化状态；注意确定性：编辑器撤销时 worker 状态要与快照一致）。

8. **渲染线程 + 只读模拟副本 + 图形缓存读写锁**
   - 机制：主线程维护完整模拟；每帧把“渲染可见状态”通过基类切片拷贝到渲染副本，工作线程在其上渲染到帧缓冲；主线程只取结果而不等待渲染完成（等上一帧完成）；共享的元素图形缓存用 `shared_mutex` 保护。
   - 为什么：把几十毫秒的渲染从模拟/输入延迟里剥离；副本隔离避免数据竞争；`graphicscache` 让静态图形只算一次。
   - 落地要点：定义只读 `RenderWorld`（数组 + 计数器 + 渲染需要的只读场），与 `World` 分离；拷贝用 memcpy 友好的 POD 数组；对“全动态”对象（粒子/光照）不做深拷贝或使用双缓冲；把脚本回调等不可线程化功能设为自动回退到单线程渲染。
   - 锚点：`src/simulation/Simulation.h:86-116`；`src/gui/game/GameView.cpp:2143-2197,2735-2837`；`src/gui/game/GameController.cpp:1790-1793`；`src/simulation/SimulationData.h:136-143`。
   - 适配代价：中（注意拷贝带宽：TPT 每帧约拷贝 ≥2.2MB；大世界需改成区块级脏拷贝或双缓冲）。

9. **墙/区域规则图（粗格）+ 每帧派生的“阻挡位图”**
   - 机制：墙体/边界按粗格存储（`bmap` + 电导 `emap`），墙语义由“允许哪类实体”的标志位决定；每帧从 `bmap` 派生 `blockair/blockairh`，热循环只读派生的 0/1 图。
   - 为什么：规则少、实现便宜；粗格墙与粗格风场天然对齐；派生图让最热的空气方程避免反复判断墙类型。
   - 落地要点：`enum WallKind { Wall, AllowGas, AllowLiquid, ... }` + `bool blocksLayer(wall, layerMask)`；墙作用在 4×4 格而不是像素，交互足够平滑；电导/门/开关做成 `emap` 的计数衰减。
   - 锚点：`src/simulation/SimulationData.h:37-58`；`src/simulation/SimulationData.cpp:50-74`；`src/simulation/Simulation.cpp:1073-1096,3775-3784`；`src/simulation/Air.cpp:301-315,329-346`。
   - 适配代价：低。

10. **位打包的小状态（GoL 邻域表、基因位域）**
    - 机制：把“多个小整数 + 类型”塞进一个 `uint32_t`（GoL 的 5 槽邻域表：规则 21 位、计数 3 位、来源方向 4 位、邻居数 3 位）；把生物基因打包进 `ctype/tmp..tmp4`。
    - 为什么：每个格/每个粒子的状态内存与带宽压到最低；GoL 全图仅 4.7MB 即可支持 24+ 自定义多态规则与颜色遗传。
    - 落地要点：新增位域用 `struct { uint32_t a:3, b:5, ...; }` 或显式掩码常量并配 `static_assert`；给打包字段写注释 schema；为“可读性/脚本访问”提供解码函数而不是直接暴露位。
    - 锚点：`src/simulation/Simulation.cpp:3443-3618`；`src/simulation/SimulationData.cpp:13-48`；`src/simulation/elements/PLNT.cpp:43-47`；`src/simulation/elements/SEED.cpp:49-53`。
    - 适配代价：低—中。

11. **玩家/AI 共用的“骨架 + 指令位 + 状态机”角色模型**
    - 机制：角色头部是一个实体，旁挂 Verlet 骨架（4 点）、动作指令位（左/右/跳/下/动作）与 4 相步态状态机；玩家键盘与 AI 都只写指令位；AI 用距离/危险/射程公式 + 卡住计数决策。
    - 为什么：小规模智能体不需要寻路/行为树；同一套运动学同时服务玩家与 AI，行为可预测、可调试；Verlet 骨架在重力场/可破坏地形上有趣且便宜。
    - 落地要点：`struct Body { Vec2f legs[4], prev[4]; uint8_t cmd; int gait; ElementId power; };`；AI 用 `score = |dist-cutoff|+cutoff` 这类“理想距离”评分与 `frustration` 计数器；后续可把指令生成替换为效用/行为树，不动运动学层。
    - 锚点：`src/simulation/Stickman.h:7-44`；`src/simulation/elements/STKM.cpp:527-1262`；`src/simulation/elements/STKM.cpp:64-69,209-323,805-960`；`src/simulation/elements/FIGH.cpp:62-200`。
    - 适配代价：中。

12. **两套存档路径：运行时快照（内存/撤销/回放）与版本化持久存档（头 + 压缩块）**
    - 机制：`Snapshot`（纯内存、完整、含 RNG）与 `GameSave`（OPS1：12 字节头 + bzip2+BSON，按“粗格块+粒子流”编码，带版本、缺失元素映射、确定性标志）；旧版格式保留 `PSv` 解析器与版本分支。
    - 为什么：撤销需要快而全（内存）；分享/存档需要小、可跨平台、可迁移、容错（旧版本读新档给警告而非崩溃；200MB 上限防炸弹）；两者分离让各自演进。
    - 落地要点：持久格式头放魔数/版本/格子尺寸/块尺寸/解压后长度；负载用成熟格式（BSON/JSON/平铺二进制）+ `bzip2/zstd`；`Origin` 记录版本与 release 类型；字段读取用“可选字段 + 默认值”，新字段不破坏旧档；元素 ID 用 `CarriesTypeIn` 字段重映射 + 缺失元素替换策略。
    - 锚点：`src/client/GameSave.h:55-149`；`src/client/GameSave.cpp:206-238,466-606,585-587,2732-2777`；`src/simulation/Simulation.cpp:44-338,340-479`。
    - 适配代价：中。

### Nice

13. **环境工具即数据（`SimTool` 函数指针表 + 笔刷迭代器）**
    - 机制：11 个环境工具（HEAT/COOL/AIR/VAC/PGRV/NGRV/MIX/CYCL/AMBM/AMBP/WIND）都只是填 `SimTool` 的 `perform/performDrawLine/performDrag` 指针；笔刷用 `for (offset : brush)` 适配所有形状。
    - 为什么：把“上帝操作”从 UI 里拆出来，Lua 也能用同一套笔刷；新增神力只写一个文件 + 注册名。
    - 锚点：`src/simulation/simtools/meson.build:1-21`；`src/simulation/simtools/HEAT.cpp:7-36`；`src/simulation/simtools/WIND.cpp:9-37`；`src/gui/game/Brush.h:16-54`；`src/simulation/Editing.cpp:742-775`；`src/lua/LuaTools.cpp:304-311`。
    - 适配代价：低。

14. **`X86KillDenormals`（次正规数冲刷为零）与 `FrameTime` 阶段插桩**
    - 机制：x86 启动时设置 MXCSR 的 FTZ/DAZ；用 RAII `Span` 对 `BeforeSim/UpdateAir/Recalc/UpdateParticles/AfterSim` 等阶段做滑动平均计时并在 HUD 展示。
    - 为什么：长时浮点场模拟容易出现次正规数拖慢；阶段计时是后续优化（多线程/GPU/粗格粒度）的唯一可信依据。
    - 锚点：`src/X86KillDenormals.cpp:5-9`；`src/PowderToy.cpp:530-533`；`src/simulation/FrameTime.h:43-60`；`src/simulation/FrameTime.cpp:7-60`；`src/gui/game/GameView.cpp:2636-2647`。
    - 适配代价：低。

15. **内置/自定义元胞自动机规则（`builtinGol` + `CustomGOLData` 字符串解析）**
    - 机制：规则用 21 位整数编码（存活/出生邻居掩码 + 状态数），内置 24 条，自定义规则经 `ParseGOLString` 解析并可与内置规则在同一张“邻居资格表”里竞争、按多数决出生并遗传颜色。
    - 为什么：在同一个粒子阵列里支持多套“规则 + 颜色基因”的细胞自动机，且对玩家免费提供可编辑规则。
    - 锚点：`src/simulation/SimulationData.cpp:13-48,249-266`；`src/simulation/GOLString.cpp`；`src/simulation/Simulation.cpp:3443-3618`；`src/simulation/BuiltinGOL.h:6-15`。
    - 适配代价：低。

## 12. 避坑、失败教训与未竟之处

### 12.1 来自源码注释/代码的 TODO/FIXME/HACK

| 位置 | 原文/含义 | 触发条件与影响 |
|---|---|---|
| `src/simulation/gravity/Fft.cpp:213-218` | "lazy init … this takes a noticeable amount of time; TODO: hide the wait somehow" | 首次 `EnableNewtonianGravity(true)` 或首次读带引力图的存档时，`Exchange()` 同步调用 `Init()`（含 `FFTW_MEASURE` 计划），造成一次可感知的卡顿 `[推断]`。若 WorldBox-like 做“开局预热”，需在加载画面期间异步初始化。 |
| `src/simulation/gravity/Fft.cpp:107-111` | "used to be a membwand but we'd need a new buffer for this, not worth it just to make this unalinged copy faster" | 质量拷贝逐格 `massBigP[p + CELLS] = gravIn.mass[p]`，放弃非临时存储优化；说明作者评估过 SIMD 对齐优化但认为不值（见 rejected note）。 |
| `src/simulation/Simulation.cpp:1581-1607` | `direction_to_map` 的 TODO：增补方向会带来不准确，不加又有对角面问题，"For now, don't add them" | 光子法线估计的 8 方向近似在某些对角表面会被吸收而非反射；属于已知精度问题而非性能问题。 |
| `src/simulation/Simulation.cpp:2683-2686` | "hackish, if tmp isn't 0 the FIRE might turn into DSTW later … some elements rely on properties staying constant" | 通用相变在“转为 FIRE”时手工清 `tmp=0` 并特判 SEED 清 `ctype/tmp2..4`，只为不破坏元素依赖；新增元素若依赖通用相变保留字段需逐一排查。 |
| `src/simulation/Editing.cpp:76-78` | "TODO: maybe track settings like Newtonian gravity enable state in the history" | 撤销/重做快照不包含“牛顿引力是否启用”等模拟设置，撤销后可能出现“状态回到旧帧但引力仍开/关”的不一致。 |
| `src/gui/game/GameModel.cpp:176-177` | TODO: AmbientHeat / PrettyPowder enum | 偏好项类型不严谨（用 int 而非枚举），HTTP/配置层的小技术债。 |
| `src/graphics/Renderer.cpp:1626` | `prepare_alpha` 的 "TODO: implement size" | 火焰 Alpha 核的 `size` 参数未生效，永远按 `CELL` 计算。 |
| `src/graphics/Renderer.cpp:1571-1575` | 自动热显示上下限收缩/扩张用 0.05 滑动 | “快速闪烁”问题的经验修补，属于渲染调参而非 bug。 |
| `src/gui/game/GameView.cpp:2114` | "TODO: have tools decide on draw mode" | 绘制模式仍有集中式 if 判断，扩展新工具类型需要改 View。 |
| `src/simulation/SimTool.cpp:15` | "TODO: maybe do something with the result" | 工具执行返回值未用。 |

### 12.2 真正的性能陷阱与设计债务

1. **`flood_water` 的每次调用堆分配（可选开关）**：`water_equal_test` 默认 0（`Simulation.h:159` `int water_equal_test = 0;`），打开后每个液体粒子每帧以 `chance(1,200)` 概率调用 `flood_water`（`Simulation.cpp:3132-3136`），而 `flood_water` 每次 `new char[XRES*YRES]`（235,008 字节）并 `std::fill` 清零（`Simulation.cpp:700-702`），再用 `CoordStack` 做全连通区域扫描线填充。一个 10,000 格的水池打开该选项后，每帧期望 50 次调用 × 235KB 分配清零 + 扫描，堪称灾难 `[推断]`。**教训**：任何“全图位图”在热路径里复用（TPT 自己只在编辑期的 flood-fill 里用 `malloc(XRES*YRES)`，那是低频操作；但 `flood_water` 放进了每帧的液体更新）。迁移时如需水均衡，用复用 buffer + 脏区块 + 分帧处理。
2. **`portalp` 常驻 3.62 MB**：`Particle portalp[CHANNELS][8][80]`（`Simulation.h:139`）即使从不使用传送门也占用 101×8×80×56 ≈ 3.62 MB，并且在 `Snapshot`（`Editing.cpp:28`）与 `SnapshotDelta` 中随之拷贝/差分；`RenderableSimulation` 切片不含它，所以不增加渲染线程拷贝。WorldBox-like 应把这类“低频大数组”改成按需分配或只存被占用槽位。
3. **渲染线程每帧全量拷贝**：`*rendererThreadSim = *sim`（`GameView.cpp:2821`）复制 `pmap/photons`（1.88 MB）+ 空气场（0.24 MB）+ `fighters/signs` + `active` 个粒子；高粒子数场景下每帧拷贝数 MB。作者用“只暂停时不启用 / 有 Lua 图形回调时不启用”规避部分问题，但对大世界不是长久之计。迁移建议：改为“渲染只读，不拷贝”——主线程写模拟时用双缓冲或区块级增量（脏块复制），或把模拟也放到独立线程通过无锁三缓冲交换。
4. **单线程模拟的吞吐天花板**：全部粒子顺序更新意味着 23.5 万粒子满载时每帧都做全量遍历（`active` 最大 = NPART）；虽然 `RecalcFreeParticles` 的 `memset` 三张大图（pmap 940KB×2 + pmap_count 940KB）每帧都做（`Simulation.cpp:3350-3352`），在“世界很空”时也有约 2.8MB 的固定清零成本 `[推断]`。这不是错误，但说明“空世界也非零成本”，优化空间包括按活跃包围盒清脏区。
5. **`SimulationImpl::UpdateParticles` 的超大函数体**：`TransitionPhase`（约 450 行）与 `MovementPhase`（约 480 行）用大量 if/else 内联特例（`Simulation.cpp:2411-2862, 2864-3345`），指令缓存与维护成本高；且新增特例易漏 `legacy_enable` 或 `EDGE_LOOP` 分支。
6. **跨元素硬编码反应造成的“隐式耦合网”**：`FIRE.cpp:165-320` 直接引用 THRM、COAL、BCOL、QRTZ、CLST、O2、SLCN、METL、BMTL、NSCN、PSCN、SALT、LITH、HEAC、ROCK、GOLD、GLAS、IRON… 等二十余种元素；`SPRK.cpp:56-150` 的 `switch(ct)` 分派到 NTCT/PTCT/ETRD/NBLE/TESC 等；`Simulation.cpp:1219-1461` 的 `try_move` 又内置 PHOT/NEUT/ELEC/PROT/BIZR 与 VOID/BHOL/WHOL/DEUT/VIBR/CNCT 的特判。改一个元素的反应语义要跨 3~5 个文件搜寻，这违背了“元素一个文件”的初衷（`Simulation.cpp:3920` 的自嘲注释也承认“pitiful attempt”）。迁移建议：把“反应配方”做成独立数据表（`{reactantA, reactantB, conditions, productA, productB, probability}`），引擎按 `pmap` 邻域查表或按元素维护稀疏反应链；至少把跨文件调用收敛到元素自己的文件中。
7. **双轨 legacy 代码**：`legacy_enable` 打开后走 `Element::legacyUpdate`（`Element.cpp:111-228`）、`FIRE.cpp:326-403 updateLegacy`、`STKM.cpp:1433-1886` 的 `run_stickman_legacy`/`interact_legacy`、`simJointLegacy`（`STKM.cpp:120-126`）、`FLAG_OLDSTKM/FLAG_MOVABLE/FLAG_PHOTDECO`（`ElementDefs.h:35-42`）、`OLD_SPC_AIR/SPC_AIR` 与多个版本分支（`Simulation.cpp:172-180`、`GameSave.cpp:1349-1372`）。这些是为兼容 2010 年代的旧存档而保留的“第二物理引擎”，维护成本高且容易与新逻辑不一致。**不要照抄双轨**：新项目应把规则版本化（存档记录规则版本，旧版本走迁移或冻结的规则集），而非在每帧热路径里保留 legacy 分支。
8. **字段复用无 schema**：`tmp/tmp2/tmp3/tmp4/ctype/life` 在不同元素里有几十种语义（PLNT 基因、PHOTO/FIGH 索引、PIPE 内容物、存档压力兼容、空闲链表指针……），没有类型系统或工具检查；冲突举例：`Simulation.cpp:241-244` 用 `tmp3` 兼容旧存档压力，而 `Particle.cpp:29` 又把 `pavg0` 别名到 `tmp3`。迁移时应在每个元素定义里声明自己使用的私有字段（甚至用 `struct` 联合体或独立的 `std::unordered_map<EntityId, …>` 侧表），至少要有静态检查/文档生成。
9. **GoL 的 5 槽限制**：`SimulateGoL` 每格最多记录 5 种 `PT_LIFE` 规则，第 6 种被丢弃（依据多数决不可能胜出的数学论证，`Simulation.cpp:3507-3513`）。如果改成“每种规则带权重/非多数决”的出生规则，该优化就不再成立。这是“优化与语义强绑定”的例子。
10. **`water_equal_test` 与 `pretty_powder` 等“遗留美化/均衡开关”**：大量旧存档依赖其开关状态，`GameSave` 需要保存它们并在加载时适配（`GameSave.cpp:640-655`）。说明**任何影响物理外观的开关都要进入存档**，否则老存档回放会变样 `[归纳]`。
11. **依赖顺序的隐性假设**：粒子顺序更新意味着“同一帧内先处理的粒子会先移动/反应”（例如 `try_move` 里对 C5 光子的注释 "probably particle order dependent"，`Simulation.cpp:1280`；`Flatten` 后下标变化可能改变后续帧的更新顺序）。这是确定性的来源，也是“同场景不同操作顺序会产生不同结果”的来源；跨平台浮点差异（`sin/exp/hypot/pow`）也可能破坏严格一致 `[推断]`。
12. **`Simulation.cpp` 单文件 3,988 行** + `GameSave.cpp` 2,914 行 + `STKM.cpp` 2,002 行：构建/阅读成本高，是十年演化的自然结果。新项目不必规避开如此大的文件，但应按“场/元素引擎/存档/渲染”分文件。

### 12.3 “不要照抄”清单

- 不要把 `legacy_enable` 双轨物理直接搬进新引擎（迁移规则版本即可）。
- 不要照抄 `flood_water` 在每帧热路径里 `new` 整图位图；用复用缓冲/分帧/局部均衡。
- 不要沿用“元素字段 `tmp/tmp2/tmp3/tmp4` 全局复用”的无 schema 约定，至少给每个元素私有字段起名并用结构体/注释/静态断言约束。
- 不要照抄“跨元素硬编码在 FIRE/SPRK/try_move 里”的反应组织方式，用数据表或按元素注册处理器。
- 不要假定 `portalp` 式常驻大数组可接受（按需分配）。
- 不要在没有双缓冲/脏块机制的情况下照抄“整份模拟拷贝给渲染线程”。

### 12.4 未竟之处（作者可能继续做的方向）

- 删除/隔离 legacy 分支；统一跨元素反应表；粒子模拟多线程化（`getCoordStackSingleton` 的 `thread_local` 注释 `Simulation.cpp:512-517` 暗示了未来方向）；FFT 初始化隐藏等待（`Fft.cpp:217` TODO）；更省的渲染拷贝；更细的空气分辨率（需要权衡性能）。
- 从项目自身的外围看：`src/resampler/`、`android/`、`emscripten` 构建等平台适配是长期工作；`Renderer::prepare_alpha` 的 `size` 未实现（`Renderer.cpp:1626`）；`FrameTime` 没有公开的基准数据。

## 13. 关键源码导读路径

1. `src/SimulationConfig.h:8-66` — 所有网格尺寸、空气/热/速度常量、光子/玻璃参数、`R_TEMP`；先读它再看任何模拟代码。
2. `src/simulation/Particle.h:5-31` — 56 字节粒子布局与属性表下标；配合 `Particle.cpp:5-62`（offsetof 属性表、别名、`PossiblyCarriesType`）。
3. `src/simulation/Element.h:15-85`、`Element.cpp:4-109` — 元素表字段、默认值与反射表；再看 `Element.cpp:111-228`（legacyUpdate 旧规则）。
4. `src/simulation/Simulation.h:38-116` — `Parts`（空闲链表/Flatten）与 `RenderableSimulation`（渲染可见状态）；`Simulation.h:118-283` 看仿真私有状态与接口。
5. `src/simulation/Simulation.cpp:2292-2409` — `UpdateParticles` 七阶段主循环，全项目最热路径。
6. `src/simulation/Simulation.cpp:2411-2862` — `TransitionPhase`：热传导概率门、8 邻域等温化、温度/压力相变、`ST` 特例、爆炸规则。
7. `src/simulation/Simulation.cpp:2864-3345` — `MovementPhase`：能量折射/反射、固气反弹、粉液滑移、液体铺展、非垂直重力移动。
8. `src/simulation/Simulation.cpp:2139-2252`、`1104-1188` — `PlanMove` 连续碰撞与 `eval_move`/`can_move` 4 值语义；`SimulationData.cpp:99-247` 看 `can_move` 预计算。
9. `src/simulation/Simulation.cpp:3727-3926` — `BeforeSim`/`AfterSim` 的阶段顺序与门控（空气→引力→重算 pmap→阻挡图→堆叠→GoL）。
10. `src/simulation/Air.cpp:260-497`、`79-253` — 气压/风场五段式（散度→压力→梯度→速度→核平滑+远距平流+涡量）与环境热对流。
11. `src/simulation/Simulation.cpp:3443-3618` — GoL 位打包邻域表与多数决出生；配合 `SimulationData.cpp:13-48` 规则表。
12. `src/simulation/gravity/Fft.cpp:102-251` — 2× 填充 FFT 卷积、核生成、异步 `Exchange`（延迟一帧 + memcmp 跳过）。
13. `src/simulation/elements/FIRE.cpp:56-426` — 元素 `Update` 的典型范式：5×5 邻域随机反应 + 自身相变 + `graphics` 返回 0（不缓存）+ `create` 随机寿命。
14. `src/simulation/elements/STKM.cpp:527-1262`（辅以 `527-735` 步态与 `64-69` 参数）— Verlet 骨架、步态状态机与碰撞；`FIGH.cpp:62-200` 看反应式 AI。
15. `src/graphics/Renderer.cpp:24-48,242-330,537-970,1390-1428` — `RenderSimulation` 顺序、粒子 `pixel_mode` 位组合、火焰累积与扩散；`ElementGraphics.h:4-58` 是全部渲染模式位。
16. `src/gui/game/GameView.cpp:2143-2197,2735-2837` — 渲染线程与只读副本拷贝；`GameController.cpp:1790-1793` 看启用条件。
17. `src/gui/game/GameView.cpp:1153-1204` → `GameController.cpp:196-222,399-418` → `tool/ElementTool.cpp:6-17` → `Editing.cpp:742-809,358-406` → `Simulation.cpp:1839-1974` — 端到端工具落笔链。
18. `src/client/GameSave.cpp:206-238,466-606,2732-2777` — OPS1 头/bzip2/BSON 与新旧格式分派；`GameSave.h:55-149` 字段表。
19. `src/simulation/SnapshotDelta.cpp:5-69,182-293`、`Editing.cpp:14-86`、`GameModel.cpp:559-643` — 快照差分与撤销/重做。
20. `src/lua/LuaElements.cpp:403-470` — Lua 运行时覆盖元素属性与 `Update/Graphics/Create` 钩子；`GameModel.cpp:1723-1739` 看 `BeforeSimEvent/AfterSimEvent` 派发。
21. `src/X86KillDenormals.cpp:5-9`、`FrameTime.cpp:7-60`、`PowderToySDL.cpp:423-504` — 浮点环境、阶段计时与双节拍主循环。

## 14. 局限与未验证项

- **仓库历史不可用**：本地是浅克隆（`git log --oneline` 仅 1 条 `b3e723a`），无法追溯某项设计何时引入、被否方案的历史、提交者意图；第 12 章引用的是当前代码中的 TODO/注释证据。
- **未读/只抽读的文件**：`src/lua/LuaSimulation.cpp`（仅检索函数清单）、`LuaScriptInterface.cpp`、`src/client/http/*`、`GameSave.cpp` 中 `readPSv` 与 `partsPos` 编解码的逐行细节、`PIPE.cpp`（629 行）管道/PPIP 逻辑、`STKM.cpp` 中 1056-1330 与 1435-1880 的锁链与 legacy 段、其余约 180 个元素 `.cpp`、`src/gui/` 下非 `game/` 的对话框与控件、`src/prefs/`、`src/resampler/`、`android/`、`resources/`、`subprojects/`、`.github/`。
- **未构建、未运行**：本报告所有性能数字（拷贝字节数、内存占用）均为按类型大小/常量的静态估算并标 `[推断]` 或 `[自述]`；没有实测帧率、各阶段耗时或基准测试；`FrameTime` 插桩虽在代码里，但仓库未附基准数据。
- **未验证的行为**：`applyDecoration` 的 `DECO_SMUDGE` 与线性/伽马色彩空间细节只确认了主流程；`draw_air` 的调用点已确认为 `RenderBackground()`（`Renderer.cpp:19-22`）；`Simulation::clear_sim` 尾部（约 1058-1072 行）未逐行读；`GameModel::SetPaused` 的 `UpdateUpTo` 补齐逻辑已读；`SaveRenderer`/缩略图路径只读了调用点。
- **推断项**：Blob/Glow 视觉效果的“性能影响”、`water_equal_test` 在高水量场景的实际帧率下降、渲染线程拷贝在不同 active 数量下的真实耗时、FFT 初始化卡顿时长——均需在目标硬件上实测。
- **版本漂移**：本报告行号基于 commit `b3e723a`（项目版本 `100.1.402`）；上游后续提交可能移动行号，请以符号名（如 `SimulationImpl::UpdateParticles`、`Air::update_air`）为最终定位依据。
- **文档与代码一致性**：`README.md` 是面向玩家的功能宣传（"simulates air pressure and velocity, heat, gravity and a countless number of interactions"），本报告未将其作为结论依据，全部结论来自源码与注释。

## 15. 架构自测：十个必须能回答的问题

> 每题先给“一句话答案”，再给带锚点的证据链；标注 `[未验证]` 的部分是只到目标准备度、未逐行确认的环节。

### (1) 入口到第一帧模拟的完整调用链？

**答案**：`main()` → `Platform::InvokeMain` → `Main()` 构造单例与 `GameController`/`GameView` → `EngineProcess()` 主循环 → `engine.SimTick()` → `Engine::Tick` 调 `GameController::Update()` → `GameModel::UpdateUpTo(NPART)` → `BeforeSim()` → `Simulation::BeforeSim` → `SimulationImpl::UpdateParticles(0, NPART)` → `Simulation::AfterSim` → `GameModel::AfterSim`。

- 入口：`src/PowderToy.cpp:246-253`（`main` 转 `Platform::InvokeMain`）、`PowderToy.cpp:252` 起 `Main`；`PowderToy.cpp:530-533` 调 `X86KillDenormals()`；`PowderToy.cpp:535-539` 构造 `SimulationData`/`GameController`、`engine.ShowWindow(gameController->GetView())`、`gameController->InitCommandInterface()`。
- 主循环：`src/PowderToySDL.cpp:423-504` 的 `EngineProcess()`；`PowderToySDL.cpp:482` `engine.SimTick()`；`PowderToySDL.cpp:471` `engine.Tick()`；`PowderToySDL.cpp:487` `engine.Draw()`。
- 第一帧模拟：`GameModel::UpdateUpTo(0→NPART)` 在 `debug_nextToUpdate==0` 时进入 `BeforeSim()`（`GameModel.cpp:1703-1705`），`sim->BeforeSim(willUpdate)` 在 `GameModel.cpp:1731`；`GameView::RenderSimulation` 首次绘制由 `GameView::OnDraw`（`GameView.cpp:2168-2197`）触发。
- `[未验证]`：`ui::Engine::SimTick()` 到 `GameController::Update()` 的这一跳在 `src/gui/interface/` 的 Engine 实现里（未逐行读），但 `GameController::Update` 的调用点与内容已在 `GameController.cpp:917-950` 确认。

### (2) 一次 tick/step 的状态变化顺序与系统依赖？

**答案**（均在同一帧内、由 `BeforeSim → UpdateParticles → AfterSim` 固定顺序完成）：

1. `air->update_air()`（读 `bmap/emap/fvx/fvy` 与旧 `vx/vy/pv`，产出新 `vx/vy/pv`）→ `air->update_airh()`（读 `vx/vy`、`hv`、`gravOut`，产出新 `hv/vx/vy`）（`Simulation.cpp:3732-3737`；`Air.cpp:260-497,79-253`）。
2. `DispatchNewtonianGravity()`：取回上一帧 FFT 结果 `gravOut`、提交本帧 `gravIn.mass/mask`（`Simulation.cpp:3739-3744`；`Fft.cpp:209-238`）。
3. `currentTick++`、每 180 步重数 `elementCount`（`Simulation.cpp:3753-3757`）。
4. `RecalcFreeParticles(willUpdate)`：清空并重建 `pmap/pmap_count/photons`、按 `parts.active` 扫描、对 `PROP_LIFE_DEC/KILL` 减寿/处死、`Parts::Flatten()`（`Simulation.cpp:3347-3441`）；注意暂停态（`willUpdate=false`）也会重建位置图但不减寿。
5. 若有 `gravWallChanged` 则 `UpdateGravityMask()`（`Simulation.cpp:3763-3767,3684-3724`）。
6. 由 `bmap` 派生 `bmap_blockair`/`bmap_blockairh` 并 `emap--`（`Simulation.cpp:3775-3784`）。
7. 按概率/强制做 `CheckStacking()`（`3787-3790`）；LOVE/LOLZ、WIRE、PPIP、GoL（`++CGOL >= GSPEED`）、无线移位（`3793-3908`）。
8. `UpdateParticles(0, NPART)`：对每个粒子：越界/墙判定 → `vx/vy` 受风场反作用与 `HotAir` 影响 → 取 8 邻域与重力 → 速度 `Loss/Advection/Diffusion` → `TransitionPhase`（热传导→相变→爆炸→压力/引力相变）→ 元素 `Update` → 可选 `legacyUpdate` → `MovementPhase`（`Simulation.cpp:2292-2409`）。
9. `AfterSim`：延迟的 EMP 触发、`frameCount++`（`Simulation.cpp:3914-3926`）。
10. 帧末 `GameModel::AfterSim` 向 Lua 发 `AfterSimEvent`（`GameModel.cpp:1734-1739`）。

**系统依赖图**：`bmap/emap/fvx/fvy → Air → vx/vy/pv → 粒子速度/相变/移动 → (下帧) pmap/parts`；`gravOut(上一帧) → 粒子重力/空气对流/相变阈值`；`本帧的 parts/rng/空气场/引力 → 下一帧 parts`。所有系统单向依赖上一帧或本帧更早阶段的数据，无环（除 FFT 反馈延迟一帧）。

### (3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

**新增粒子元素**（最短路径）：
1. `src/simulation/elements/meson.build:1-198` 的 `simulation_elem_names` **末尾追加**名字（决定 ID，不能插队）；
2. 新建 `src/simulation/elements/XXX.cpp`，实现 `void Element::Element_XXX()`（字段 + 可选 `update/graphics/create/createAllowed/changeType/ctypeDraw`），模板见 `WATR.cpp:5-47`、`DUST.cpp:3-45`、`FIRE.cpp:9-54`；
3. 由 `src/meson.build:208-219` 生成 `ElementNumbers.h`，`ElementClasses.cpp:4-20` 自动调用；
4. 需要碰撞/穿透特例时改 `SimulationData.cpp:99-247` 的 `init_can_move()`；需要新像素效果时在 `ElementGraphics.h:4-38` 加位并在 `Renderer.cpp:537-955` 加分支；
5. 需要与已有元素反应：在主动方 `update` 里写邻域判定（参考 `FIRE.cpp:165-320`、`WATR.cpp:49-101`），或改 `Simulation::try_move`（`Simulation.cpp:1190-1502`）——后者是全局文件，是当前设计的痛点。
6. 若要让元素能被 `ctype` 携带/被存档重映射，设置 `CarriesTypeIn = 1u << FIELD_CTYPE` 等（`FIRE.cpp:40`、`CLNE.cpp:35`）并在 `GameSave.cpp:180-196` 逻辑内（自动）。

**新增环境/上帝工具**：在 `src/simulation/simtools/meson.build:1-21` 的 `simulation_tool_names` 追加名，新建 `XXX.cpp` 实现 `SimTool::Tool_XXX()` 与 `perform/performDrawLine/performDrag`（模板 `HEAT.cpp:7-36`、`WIND.cpp:9-37`），工具注册表由 `ToolNumbers.h`/`ToolClasses.cpp` 生成（`src/meson.build` 的 `tool_numbers_x` 段，`src/meson.build:230` 之后）。

**新增存档字段/事件**：在 `GameSave.h:55-149` 加字段，在 `readOPS`（`GameSave.cpp:629-655`）用 `copyIf*` 容错读取并在 `serialiseOPS`（`GameSave.cpp:2680-2730`）写出；Lua 事件则在 `LuaEvent.cpp` 的常量表与 `CommandInterface::HandleEvent` 分派点添加（`GameModel.cpp:1729,1738` 是触发示例）。

### (4) 典型智能体从感知到行动/完成任务的完整决策链？

**答案**：TPT 只有“火柴人/斗士”两类智能体，没有任务系统。以 FIGH 为例：

1. **感知**：`FIGH::update` 读 `sim->player/player2` 与自身的腿部中点算距离（`FIGH.cpp:75-105`）；读自身 `elem` 的 `Properties`、`DefaultProperties.temp`、`Loss/Gravity` 评估武器危险度与射程 `cutoff`（`FIGH.cpp:111-135`）；读 `parts[i].life` 与 `prevLife` 判断受伤（`FIGH.cpp:148`）。
2. **决策**：若目标在场且朝向与 `|horizSign|` 落在 `spread+cutoff-5..+5` 窗口、`|vertSign|<10` → `comm=8`（发射）；受伤 → 随机转向/跳；未受伤 → 朝目标方向走/跳；`score` 连续不下降 → `frustration++`，>10 后随机化行为（`FIGH.cpp:137-200`）。
3. **行动**：`Element_STKM_run_stickman` 调 `Element_STKM_interact` 处理踩踏吸收/伤害（`STKM.cpp:413-525,1266-1430`），再调 `Element_STKM_movement` 把 `comm` 位翻译成头部/腿部加速度与约束求解，`collide()` 处理碰撞，最终由 `MovementPhase` 写回 `parts[i].x/y` 与 `photons`（`STKM.cpp:527-1262`；`Simulation.cpp:2891-2956`）。
4. **完成/消亡**：HP ≤ 0 时 `die()` 撒出能力粒子并 `kill_part`（`STKM.cpp:359-410,1383-1388`）；“任务”概念不存在——玩家的火柴人靠玩家键鼠指令，没有目标/计划/工作队列。

### (5) 实体如何存储、索引、查找、销毁？

- **存储**：`Simulation::parts` 为 `std::array<Particle, NPART>`（`Simulation.h:43`），`Particle` 56 字节；特殊角色骨架在 `Simulation::player/player2/fighters[100]`（`Simulation.h:96-98`、`Stickman.h:5-44`）；告示牌在 `std::vector<sign> signs`（`Simulation.h:91`）；传送门快照在 `portalp`（`Simulation.h:139`）。
- **索引**：`pmap[y][x]`（普通粒子）与 `photons[y][x]`（`TYPE_ENERGY` 粒子）存 `PMAP(id, type) = (id<<9)|(type&511)`（`ElementDefs.h:66-85`、`Simulation.cpp:3358-3384`）；`ID(r)` 取下标、`TYP(r)` 取类型；`pmap_count[y][x]` 记录叠堆数（`Simulation.h:153`、`3379-3380`）。
- **查找**：按位置查找 O(1) 读 `pmap/photons`（`GetSample`，`Editing.cpp:122-160`；`delete_part`，`Simulation.cpp:2124-2136`）；按类型查找靠线性扫 `parts[0..active)`（如 `BeforeSim` 的 WIRE 扫描 `3863-3876`、`LOVE/LOLZ` `3793-3860`），或用 `elementCount[t]` 判断“是否值得扫”（`Simulation.cpp:350,3863,3894`）；按内容查找用 flood-fill（`FloodFillPmapCheck`、`flood_prop`、`FloodParts`，`Simulation.cpp:500-583`、`Editing.cpp:881-1013`）。
- **销毁**：`kill_part(i)`（`Simulation.cpp:1751-1783`）：先调元素 `ChangeType` 钩子（通知旧类型→`PT_NONE`）、清 `pmap`/`photons` 中指向 i 的项、`elementCount[t]--`、`parts.Free(i)`、`NUM_PARTS--`。`Parts::Free` 把 `data[i].type=PT_NONE`、`data[i].life=pfree`、`pfree=i`（`1785-1790`）。`part_change_type`（`1794-1835`）在改类型时同步更新 `pmap/photons`、元素计数与两侧 `ChangeType` 钩子，并在新类型 `CreateAllowed` 拒绝时返回 false（保持原粒子）。
- **稳定性注意**：`Parts::Flatten()` 每帧压实会移动粒子下标，`parts[i]` 的下标只在“帧内”稳定；跨帧引用必须用坐标/重新查找或像 SOAP 那样在加载后整体重建（`Simulation.cpp:253-274`）。

### (6) 寻路/空间查询怎么做、复杂度与缓存？

- **无寻路**：没有 A*/Dijkstra/流场；FIGH 与 STKM 的行动全部是“朝目标方向发指令 + 局部碰撞”。
- **空间查询**：
  - 邻域查询：8 邻域直接读 `pmap[y+dy][x+dx]` 或 `photons`（`GetNeighbourhood`，`Simulation.cpp:2262-2290`）；更远的反应半径（2 格）直接循环 `rx,ry∈[-2,2]` 读 `pmap`（`FIRE.cpp:165-320`、`Element.cpp:114-228`）。复杂度 O(1) 每粒子。
  - 线段/移动查询：`PlanMove` 以 `ISTP=2` 像素步进查 `eval_move`（`Simulation.cpp:2139-2252`），最坏 O(v/2) 步；STKM 的 `collide()` 逐像素步进 O(max(|dx|,|dy|))（`STKM.cpp:209-323`）。
  - 连通块/洪泛：`flood_prop`/`FloodParts`/`flood_water` 用 `CoordStack` + 整图 `char[XRES*YRES]` 位图做扫描线 flood fill（`Simulation.cpp:519-583,692-762`；`Editing.cpp:881-1013`），单次最坏 O(XRES·YRES) ≈ 235k。
  - `can_move[pt][dest]` 是启动期预计算的 512×512 查表，`eval_move` 中 O(1)（`SimulationData.cpp:99-247`、`Simulation.cpp:1122`）。
- **缓存**：`graphicscache[PT_NUM]`（渲染用）、`can_move`（碰撞）、`pmap/pmap_count`（每帧重建）、`bmap_blockair*`（每帧派生）、`FrameTime` 的滑动平均；没有通用的空间哈希/四叉树/区块索引。

### (7) 世界如何生成、随机性/种子如何管理？

- **无程序化世界生成**：`Simulation` 构造即 `clear_sim()` 得到空网格（`Simulation.cpp:1015-1072,3930-3944`）；世界来自玩家绘制、加载存档/粘贴（`Simulation::Load`，`Simulation.cpp:44-338`）或 Lua 脚本（`LuaSimulation.cpp` 的 `createParts/createBox/...`）。
- **随机性**：模拟唯一随机源是 `Simulation::rng`（`RNG`，xoroshiro128+，`common/tpt-rand.cpp:10-24`）；渲染器有独立 `Renderer::rng`（`Renderer.h:45`）；禁止用全局 `interfaceRng` 做模拟（`tpt-rand.h:34-38`）。元素与引擎通过 `rng.chance(n,d)`、`rng.between(l,u)`、`rng.uniform01()` 消耗随机数（`tpt-rand.h:19-23`）。
- **种子/状态管理**：`RNG` 的 128 位状态随 `Snapshot`（`Editing.cpp:40`、`Snapshot.h:45`）与 `GameSave`（`GameSave.cpp:2693-2695`、`Simulation.cpp:347`）保存；`GameSave::ensureDeterminism` 标记“该存档需要确定性回放”，写出时强制 `hasPressure/hasAmbientHeat`（`Simulation.cpp:457-462`、`GameSave.cpp:2689-2691`）；`RNG::seed(sd)` 把两半都设为种子（`tpt-rand.cpp:63-67`）。没有“地图种子输入框”，因为不存在生成器。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

- **覆盖状态**：粒子数组（`parts/partsPos`，含全部 14 个字段）、粗格 `wallMap/pressMap/vxMap/vyMap/ambientMap/blockAir/gravity/fanMap`、`soapLinks`（SOAP 连接）、`signs`、`authors`、`stkm`（火箭靴/风扇/玩家能力元数据）、`rngState`、`frameCount`、`pmapbits`、全部模拟选项（重力模式/自定义重力/airMode/ambientAirTemp/edgePressure/edgeVelocityX/Y/vorticityCoeff/convectionMode/edgeMode/legacyEnable/waterEEnabled/gravityEnable/aheatEnable）与 `ensureDeterminism`（`GameSave.h:55-149`、`GameSave.cpp:629-655,2680-2730`、`Simulation.cpp:340-498`）。
- **一致性保障**：`Simulation::Load` 清旧粒子（`removeExistingParticles`，`Simulation.cpp:86-97,150`）、按 `CreateAllowed`/`SPAWN` 唯一性过滤（`124-148`）、`parts.active=NPART` + `RecalcFreeParticles(false)` 重建 `pmap/photon` 与空闲链表（`246-251`）、重建 SOAP 下标映射（`253-274`）、若无 `blockAir` 图则 `ApproximateBlockAirMaps`（`334-337`）；`readOPS` 校验尺寸、CELL、200MB 解压上限（`GameSave.cpp:567-587`）；`MapPalette()` 做元素 ID 迁移与缺失元素替换（`GameSave.cpp:180-204,227`）。
- **版本迁移**：`origin` 块记录 `minorVersion`/`releaseType`（`GameSave.cpp:610-627`）；旧 `PSv/fuC` 由 `readPSv` 解析（`GameSave.cpp:1345-1372`）；旧 STKM 的 `SPC_AIR/OLD_SPC_AIR` 语义修正与 `FLAG_OLDSTKM`（`Simulation.cpp:172-180,188-198`）；`PressureInTmp3`（`241-244`）；`CarriesTypeIn` 字段重映射（`GameSave.cpp:185-195`）；`StructProperty::Removed` 兼容旧字段名（`Element.cpp:94`）。**不足**：快照历史不含牛顿引力启用态（`Editing.cpp:76-78` TODO）；没有显式的 schema 版本号用于逐字段迁移，而是靠 `version` 分支 + 可选字段默认值。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

- **瓶颈一：每帧全量粒子循环（`UpdateParticles`）**。作者手段：固定 56 字节 AoS、`Flatten` 活前缀（`Simulation.cpp:3423-3441`）、把场放粗格（`SimulationConfig.h:10-11`）、概率门减少重活（`2449`、`FIRE.cpp:304-305`）、`PlanMove` 对慢粒子走快速分支（`Simulation.cpp:2154-2164`）、`ISTP=2` 子步插值而非每像素（`2174-2198`）、`elementCount` 跳过空系统（`3863,3894`）、`pmap_count` 复用叠堆统计（`3379-3380`）、`X86KillDenormals`（`X86KillDenormals.cpp:5-9`）。
- **瓶颈二：全局场（空气/热/引力）**。作者手段：1/16 粗格（`CELL=4`）；空气 3 遍 3×3 stencil + 远距平流一步回溯而非迭代（`Air.cpp:348-439`）；环境热按需 `aheat_enable` 开关（`Simulation.cpp:3736-3737`）；引力 FFT 在工作线程异步计算、`memcmp` 跳过未变输入（`Fft.cpp:186-251`）。
- **瓶颈三：渲染**。作者手段：`graphicscache` 缓存静态 `Graphics` 结果（`Renderer.cpp:330-362`）；`pixel_mode` 位掩码与 `renderMode` 裁剪（`372-383`）；`drawing_budget=1e6` 限制 SPARK/FLARE 循环（`255,805,833,856`）；火焰用粗格 `fire_r/g/b` 累积 + 3×3 扩散（`1390-1428`）；`RendererThread` 把渲染移出主线程（`GameView.cpp:2735-2837`）。
- **瓶颈四：编辑/撤销/加载**。撤销用差分 `SnapshotDelta`（`SnapshotDelta.cpp:5-69`）；SOAP/flood 用 `CoordStack` 单例复用（`Simulation.cpp:512-517`）；`GameSave` 用 bzip2 压缩。
- **已知未解决**：FFT 首次初始化同步等待（`Fft.cpp:213-218` TODO）、渲染线程每帧整份拷贝（`GameView.cpp:2821`）、`flood_water` 热路径分配（`Simulation.cpp:700-702`，默认关）、单线程模拟（`getCoordStackSingleton` 注释 `Simulation.cpp:512-517` 暗示打算多线程）、跨元素硬编码导致的重构成本。**没有公开的实测数字**；`FrameTime` HUD 是作者提供的观测入口（`GameView.cpp:2636-2647`）。

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

1. **新环境工具（最省力）**：照 `src/simulation/simtools/HEAT.cpp`、`WIND.cpp` 新建 `XXX.cpp` 并在 `simtools/meson.build:1-21` 注册——不改模拟核心即可直接改 `pv/vx/vy/hv/gravIn.mass/parts[].temp` 或 `parts`；`HEAT.cpp:22-33` 展示温度修改、`WIND.cpp:25-33` 展示粗格风速修改、`NGRV/PGRV.cpp:14-18` 展示质量写入。Lua 也可用 `sim:toolBrush`/`decoBrush` 自定义工具回调（`LuaTools.cpp:304-311`）。
2. **`BeforeSim`/`AfterSim` 的 Lua 事件**：`CommandInterface` 的 `BeforeSimEvent/AfterSimEvent`（`GameModel.cpp:1729,1738`、`LuaEvent.cpp:65-66`）允许脚本每帧读全局状态（`sim:pressure/velocityX/partNeighbors/partProperty/...`，`LuaSimulation.cpp:177-477`）并施加改变，适合做“神迹天气/新冠病毒传播/魔法扩散”等不改变 C++ 的玩法。
3. **新增元素/物质**：按 (3) 的 1–6 步；若只是给已有行为换皮，可用 Lua `sim:element(id, {...})` 改属性并挂 `Update/Graphics/Create` 回调（`LuaElements.cpp:403-470`）。
4. **新像素渲染效果**：在 `ElementGraphics.h` 加 `PMODE_*`/`EFFECT_*` 位并在 `Renderer::render_parts` 加分支（`Renderer.cpp:537-955`）；或在元素 `Graphics` 回调里返回 `pixel_mode` 位组合（`Renderer.cpp:345-362`）。
5. **新全局场**：仿照 `Air` 增加一个 `unique_ptr<XxxSystem>` 到 `Simulation`（参考 `Simulation.h:122` `air`、`Simulation.cpp:3936` 构造），在 `BeforeSim` 开头调用其 `update`（`Simulation.cpp:3732-3737`），并在 `RenderableSimulation` 加展示用字段（若渲染要读）、在 `Snapshot/GameSave` 加序列化（参考 `Editing.cpp:17-36`、`GameSave.cpp:629-655`）。
6. **HUD/调试**：`SimulationSample`（`Sample.h`、`Editing.cpp:122-160`）与 `src/debug/` 叠加层、`Renderer` 显示模式（`Renderer.cpp:1439-1526` 的 `renderModePresets`）。

**最小侵入原则**：优先走“工具/元素文件 + 注册表”，其次走 Lua 事件，最后才改 `Simulation.cpp` 核心；任何需要跨帧保存的状态都应同时考虑 `Snapshot`（撤销）与 `GameSave`（存档）两处。
