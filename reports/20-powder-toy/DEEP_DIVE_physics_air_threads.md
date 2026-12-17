# The Powder Toy 专项深挖：模拟核心、空气/压力场、元素数据表与线程模型

> **文档定位**：本文是 `reports/20-powder-toy/REPORT.md`（主报告，约 2.3 万字）的**独立专项补充**，不改动主报告。主报告按“0–15 章”全景覆盖项目；本文把镜头拉到最近的焦距，只攻六个主题并给出施工级细节：① `Simulation` 核心（tick 流程、粒子池、`pmap`/`photons`、`elementCount`、线程分区现状）；② `Air` 空气/压力/环境热场（逐段公式、常量、边界与生命周期）；③ 元素数据表（编译期 ID 生成、`Element` 全字段语义与“谁读它”、`Properties` 位、钩子、`pcolors/ptype/ElementData` 等旧符号对照）；④ 热传导/相变/反应（`TransitionPhase` 全文拆解、`FIRE/LAVA/WATR/WTRV` 交互、墙 `WallType`）；⑤ 性能/GPU/渲染（线程模型、渲染线程握手每秒拷贝量、FFT 线程协议、编译器选项、软件光栅、无 GPU 的边界）；⑥ 关键数据结构字段表 + 可迁移算法/参数 + 避坑清单。
>
> **源码基线**：`repos/20-powder-toy/`，commit `b3e723a`（浅克隆 1 条提交，版本 `100.1.402`，2026-12）。路径均相对仓库根；`路径:行号` 全部在写作时用 `Read`/`grep -n`/`nl` 现场核对。
> **口径**：标 `[推断]` 的是按源码推算但未运行验证的结论；标 `[归纳]` 的是从多处代码总结的规律；标 `[旧符号对照]` 的是任务书中提到的历史命名与当前源码的映射（已用 `rg` 全仓确认旧名 0 命中）。
> **证据原则**：凡是任务书点名但当前源码中**不存在**的符号（如 `THREADED` 宏、`SimThread`、`Simulate()`、`InvertE`/`InsideE`/`ClearAir`/`UpdateAir`/`UpdateAirTemp`、`ElementData`、`pcolors`、`ptype`、`gravMass`、`UpdateTick`），本文不编造，而是给出“在现版本里它对应什么”的对照表，并注明检索结果。

---

## 0. 阅读范围与文件清单

本次专项精读/分段阅读的文件（行数用 `wc -l` 实测）：

| 文件 | 行数 | 读法 | 本文用到的核心内容 |
|---|---|---|---|
| `src/SimulationConfig.h` | 66 | 全文 | 网格/空气/光子/温度常量 |
| `src/simulation/ElementDefs.h` | 96 | 全文 | `TYPE_*`/`PROP_*`/`FLAG_*`/`PMAPBITS`/函数签名宏 |
| `src/simulation/ElementCommon.h` | 14 | 全文 | 元素文件统一包含头 |
| `src/simulation/Element.h` / `Element.cpp` | 85 / 290 | 全文 | `Element` 全字段、`GetProperties` 反射表、`legacyUpdate`、`defaultGraphics`、`basicCtypeDraw` 系列 |
| `src/simulation/Particle.h` / `Particle.cpp` | 31 / 62 | 全文 | 56 字节 `Particle`、`FIELD_*`、别名表、`PossiblyCarriesType` |
| `src/simulation/Simulation.h` | 283 | 全文 | `Parts`、`RenderableSimulation`、`Simulation` 全部字段 |
| `src/simulation/Simulation.cpp` | 3988 | 全文（分 5 段） | `SimulationImpl`、`Load/Save`、`eval_move/try_move/do_move/move`、`create_part/kill_part/part_change_type`、`PlanMove`、`UpdateParticles/TransitionPhase/MovementPhase`、`RecalcFreeParticles/Flatten`、`SimulateGoL`、`CheckStacking`、`BeforeSim/AfterSim`、`UpdateGravityMask` |
| `src/simulation/Air.h` / `Air.cpp` | 34 / 575 | 全文 | 空气场全部 |
| `src/simulation/SimulationData.h` / `.cpp` | 175 / 396 | 全文 | 墙表、菜单表、`init_can_move`、`IsHeatInsulator`、`HeatCapacityOf`、`DestructibilityScore`、`builtinGol` |
| `src/simulation/ElementClasses.cpp` / `.h` | 20 / 11 | 全文 | `ELEMENT_NUMBERS` 注册与 `PT_XXX` 枚举 |
| `src/simulation/SimulationSettings.h` | 53 | 全文 | 枚举 `EdgeMode/AirMode/ConvectionMode/GravityMode` 等 |
| `src/simulation/TransitionConstants.h` | 13 | 全文 | `IPL/IPH/ITL/ITH/NT/ST` |
| `src/simulation/StructProperty.h` | 41 | 全文 | 反射类型枚举 |
| `src/simulation/AccessProperty.h/.cpp`、`AccessPropertyParse.cpp` | 23/59/177 | 全文/前 60 行 | 按属性名/偏移写 `Particle` |
| `src/simulation/Editing.cpp` | 1013 | 分段（快照、墙、刷子、Flood） | `CreateSnapshot/Restore`、`GetSample`、`CreateWalls`、`CreatePartFlags`、`CreateParts/CreateBox/FloodParts`、装饰色 |
| `src/simulation/Snapshot.h/.cpp`、`SnapshotDelta.h/.cpp` | 50/45/81/293 | 全文 | 快照字段与 FNV-1a 哈希、差分 Hunk |
| `src/simulation/FrameTime.h/.cpp` | 96/49 | 全文 | 插桩与 0.05 滑动平均 |
| `src/simulation/gravity/Fft.cpp` | 251 | 全文 | FFTW 2D 卷积、异步线程、Exchange 协议 |
| `src/simulation/simtools/*.cpp`（AIR/WIND/HEAT/COOL/VAC/NGRV/PGRV/AMBM/AMBP/MIX） | 约 24–60 | 全文 | 环境类工具对 `pv/vx/vy/hv/gravIn.mass` 的写入口 |
| `src/simulation/elements/meson.build` | 210 | 全文 | 元素编号表与 `disabler()` 占位 |
| `src/simulation/elements/{FIRE,LAVA,WATR,WTRV,GAS,DUST,SAND,LIFE,SPRK,PHOT,TTAN,RSSS,GPMP,ROCK,NONE}.cpp` | 43–426 | 全文 | 元素数据表与 `Update` 反应范式 |
| `src/graphics/Renderer.cpp` / `Renderer.h` / `RendererFrame.h` / `RendererSettings.h` / `ElementGraphics.h` / `gcache_item.h` | 1736/105/18/50/57/16 | 分段 | 渲染顺序、像素模式、火焰累积、`drawing_budget`、绘制缓存 |
| `src/gui/game/GameView.cpp`（关键段）、`GameController.cpp`、`GameModel.cpp` | 2862/1806/1968 | 分段 | 主循环、渲染线程状态机、`UpdateUpTo`、历史快照 |
| `src/PowderToySDL.cpp`、`PowderToySDLCommon.cpp`、`PowderToy.cpp` | 509/16/612 | 分段 | `EngineProcess` 双时间线、SDL 流式纹理 |
| `src/meson.build`、`meson.build`、`meson_options.txt` | — | 分段 | 元素头生成、编译选项、SSE/AVX、LTO |
| `src/lua/LuaElements.cpp`、`LuaSimulation.cpp`、`LuaScriptInterface.cpp` | — | 分段 | 运行时覆盖元素属性/钩子、`canMove` 覆写、事件 |
| `src/FrameSchedule.h`、`src/FpsLimit.h` | 38/37 | 全文 | 帧调度对齐 |

未读部分与原因：`src/simulation/elements/` 其余约 180 个元素文件（按需抽查了 `TTAN/RSSS/GPMP/ROCK/PHOT/NONE`，其余与主报告一致）；`src/client/` 网络与 BSON 解析主体（主报告已覆盖，本文仅在对照 `GameSave` 字段时引用）；`src/gui/` 中与模拟核心无关的窗口/对话框。由于只有 1 条 git 提交，无法从提交历史验证任何“演化原因”，凡涉及时序重构的推断均标 `[推断]`。

---

## 1. 模拟核心 `Simulation`

### 1.1 类层次：`RenderableSimulation` → `Simulation` → `SimulationImpl`

- **`RenderableSimulation`**（`Simulation.h:86-116`）：只放“渲染器需要看到的模拟状态”——`gravIn/gravOut`、`gravForceRecalc`、`signs`、`currentTick`、`emp_decor`、`player/player2/fighters[MAX_FIGHTERS]`、四张粗格浮点场 `vx/vy/pv/hv`、两张粗格 uchar 图 `bmap/emap`、`Parts parts`、两张像素 int 图 `pmap/photons`、`aheat_enable`、`edgeMode`、`useLuaCallbacks`。关键点：`Renderer::sim` 的类型就是 `const RenderableSimulation *`（`Renderer.h:70`，经 `Renderer.h:101` 附近 `const RenderableSimulation *sim = nullptr;`），而 `Air` 内部的 `ovx/ovy/opv/ohv/bmap_blockair*` 与 `grav`、`rng` 等**不在**这个切片里，所以渲染线程拷贝时不需要拷它们。这是一个“以数据成员划分只读渲染切片”的 C++ 设计：拷贝切片 = 编译器生成的成员逐一拷贝，**依赖 `Parts::operator=` 的自定义语义**（见 1.2）。
- **`Simulation`**（`Simulation.h:118-283`）：公开继承 `RenderableSimulation`，追加引擎私有状态：`grav`（`GravityPtr`）、`air`（`std::unique_ptr<Air>`）、`rng`、`replaceModeSelected/Flags`、`debug_nextToUpdate/debug_mostRecentlyUpdated`、`elementCount[PT_NUM]`、`ISWIRE`、`force_stacking_check`、`emp_trigger_count/etrd_*`、`lightningRecreate`、`gravWallChanged`、`portalp[CHANNELS][8][80]`、`wireless[CHANNELS][2]`、`CGOL/GSPEED/gol[YRES][XRES][5]`、`fvx/fvy`、`Element_LOLZ_lolz[XRES/9][YRES/9]`/`Element_LOVE_love[...]`、`Element_PSTN_tempParts`、`Element_PPIP_ppip_changed`、`pmap_count[YRES][XRES]`、`particle` 相关选项（`gravityMode`, `customGravityX/Y`, `legacy_enable`, `water_equal_test`, `pretty_powder`, `sandcolour*`, `deco_space`）、`elementRecount`、`fighcount`、`frameCount`、`ensureDeterminism`、`NUM_PARTS`。
- **`SimulationImpl`**（`Simulation.cpp:24-42`，`Simulation.cpp:2257-2260`）：匿名命名空间里的私有子类，唯一实现在 `Simulation::Factory()` 返回 `std::make_unique<SimulationImpl>()`。它把最热的三个函数放进 `SimulationImpl`：`Neighbourhood`（8 邻域快照结构，`Simulation.cpp:28-35`）、`GetNeighbourhood`、`MovementPhase`、`TransitionPhase`、以及 `UpdateParticles(start,end) final override`（`Simulation.h:221` 是纯虚）。**为什么要这一层**：`Simulation.h` 对 `FrameTime`、`Snapshot`、`Brush` 都只是前向声明（`Simulation.h:26-36`），实现细节不进头文件；把 `UpdateParticles` 声明为虚函数更像是在为“未来换实现/多线程分片”留接口（与 `Simulation.cpp:512-517` 的 `thread_local CoordStack` 注释 “Future-proofing in case Simulation is later multithreaded” 一致）。当前只有一个实现类，虚调用每帧 1 次，无成本。`Simulation::Factory()` 同时被 `GameModel`（`GameModel.cpp:71`）和 `SaveRenderer`（`SaveRenderer.cpp:13`）使用，说明“模拟对象”可独立于 UI 创建（用于渲染存档缩略图）。

### 1.2 `Parts` 粒子池：定长数组 + 侵入式空闲链表 + 活前缀

`Parts`（`Simulation.h:38-84`）三个成员：`std::array<Particle, NPART> data`（`NPART = 612*384 = 235,008`）、`int active`（已用过的最高槽位 + 1）、`int pfree`（空闲链表头）。方法：

- `Reset()`（`Simulation.cpp:1008-1013`）：`memset(data, 0, sizeof(Particle)*NPART)`、`active=0`、`pfree=-1`。
- `Alloc()`（`Simulation.cpp:1995-2010`）：
  ```cpp
  if (pfree != -1) { auto i = pfree; pfree = data[i].life; return i; }   // 空闲槽：life 字段就是 next 指针
  if (active < NPART) { auto i = active; active += 1; return i; }          // 全新槽
  return -1;
  ```
- `Free(i)`（`Simulation.cpp:1785-1790`）：`data[i].type = PT_NONE; data[i].life = pfree; pfree = i;`——**`life` 字段在粒子死亡后复用为链表 next**，0 字节额外开销。
- `Flatten()`（`Simulation.cpp:3423-3441`）：扫描 `0..active-1`，把死槽（`type==0`）重新串进 `pfree` 链，并把 `active` 收缩到最后一个活粒子之后。注意它不移动粒子、不压缩空隙，只是“把尾部空洞转成空闲链表 + 缩小 active”。
- `Parts::operator=`（`Simulation.h:64-70`）：`std::copy(other.data.begin(), other.data.begin()+other.active, data.begin()); active=other.active; pfree=other.pfree;`——**只拷贝 `other.active` 个**。这就是渲染线程每帧 `*rendererThreadSim = *sim` 时粒子部分的拷贝成本只与“曾经达到过的最大槽位”相关的原因。
- `MaxPartsReached()`（`Simulation.h:80-83`）：`pfree == -1 && active >= NPART`，仅在 `create_gain_photon`（`Simulation.cpp:2014-2017`）与 `create_cherenkov_photon`（`2051-2054`）里用于提前检查（避免先创建后失败）。

**每帧重建 pmap 时与 `Parts` 联动**：`RecalcFreeParticles(do_life_dec)`（`Simulation.cpp:3347-3421`）先 `memset` pmap/pmap_count/photons 三张图，再遍历 `0..active-1` 把活粒子重新写进 `pmap[y][x] = PMAP(i,t)` 或 `photons[y][x] = PMAP(i,t)`；其间统计 `NUM_PARTS`、按需 `elementCount[t]++`；`do_life_dec` 为真时对带 `PROP_LIFE_DEC` 的粒子 `life--`，按 `PROP_LIFE_KILL / PROP_LIFE_KILL_DEC` 杀死 `life<=0` 的粒子（`3398-3415`）；最后 `parts.Flatten()`（`3418`）。

**对自研引擎的启示**：`Alloc/Free/Flatten` 这套“定长池 + 死亡字段复用 + 活前缀压实”是零分配、O(1) 增删、缓存友好的经典组合；代价是**粒子 ID 不稳定**（`Flatten` 后槽位不变但顺序会随死亡/复活改变，而 `SOAP/tmp` 等用 ID 引用的元素必须在本帧重建 pmap 前修好——`Simulation::Load` 里就有专门的 `soapList` 修正，`Simulation.cpp:253-274`，`Save` 侧 `349-411`）。另外注意 `malloc` 只发生在 `Reset`（`memset` 全图）；每帧的 `Flatten` 是 O(active) 纯指针操作 `[归纳]`。

### 1.3 一次 tick 的完整调用链（端到端，带锚点）

**主循环**：`Main()` → `MainLoop()`（`PowderToySDLCommon.cpp:4-16`：`while (Engine::Running()) { auto delay = EngineProcess(); if (delay) SDL_Delay(max(*delay,1)); }`）。

**`EngineProcess()`**（`PowderToySDL.cpp:423-504`）每次循环做五件事：
1. 客户端轮询：`clientTickSchedule.HasElapsed(nowNs)` → `TickClient()`，`Arm(10)`（约 100ms 一次，`429-434`）；`fpsUpdateSchedule` 每 5ms 更新 FPS（`435-440`）。
2. 事件泵：`while (SDL_PollEvent(&event)) EventProcess(event);`（`446-452`）。
3. 计算 `doDraw`（受 `engine.GetEffectiveDrawCap()` 的 DrawLimit 限制，`457-458`）与 `doSimTick`（由 `FpsLimit` 变体决定：`FpsLimitExplicit` 用 `tickSchedule.HasElapsed`，`FpsLimitFollowDraw` 跟随 `doDraw`，`FpsLimitNone` 恒 true，`459-468`）。
4. 调度：`doDraw → engine.Tick()`（`469-472`）；`doSimTick → engine.SimTick()`（`473-484`）；`doDraw → engine.Draw()` 后 `SDLSetScreen(); blit(engine.g->Data());`（`485-490`）。
5. `drawSchedule.Arm(...)`/`tickSchedule.Arm(...)` 计算下次延迟取较小值返回（`492-504`）。

**`FrameSchedule`**（`FrameSchedule.h:4-34`）：`Arm(fps)` 把下次触发点对齐到 `1e9/fps` 纳秒的绝对时间块（`oldStartTimeBlock + 1`），避免逐帧累加漂移；`GetNowNs()` 实际由 `SDL_GetTicks()` 毫秒×1e6 得到（`PowderToySDL.cpp:83-86`），**精度只有 1ms** `[推断：所以 60Hz 的 16.67ms 节拍实际落在 16/17ms 网格上]`。默认 `DefaultFpsLimit = FpsLimitExplicit{60.f}`、`DefaultDrawLimit = DrawLimitExplicit{60}`（`FpsLimit.h:33-34`）。

**模拟链**（一次 `SimTick`）：
```
EngineProcess() → Engine::SimTick() (Engine.cpp:196-202 → state_->DoSimTick())
 → Window::DoSimTick() (Window.cpp:275-278 → OnSimTick())
 → GameView::OnSimTick() (GameView.cpp:1817-1821: c->Update(); wantFrame = true;)
 → GameController::Update() (GameController.cpp:917 起)
     · 若开启 DEBUG_FRAMETIME：new FrameTime；sim->frameTime 指向它；FrameTime::Frame frame(...)（917-932）
     · 取鼠标位置 → sim->GetSample(x,y) 供 UI 显示（933-940，实现 Editing.cpp:122-160）
     · if (gameModel->IsSimRunning()) gameModel->UpdateUpTo(NPART); else gameModel->BeforeSim();（942-948）
 → GameModel::UpdateUpTo(int upTo) (GameModel.cpp:1696-1721)
     · if (upTo < sim->debug_nextToUpdate) upTo = NPART;   // 防止乱序/半截
     · if (sim->debug_nextToUpdate == 0) BeforeSim();       // GameModel.cpp:1723-1732
     · sim->UpdateParticles(sim->debug_nextToUpdate, upTo); // 主循环
     · if (upTo < NPART) sim->debug_nextToUpdate = upTo; else { AfterSim(); sim->debug_nextToUpdate = 0; }
 → Simulation::BeforeSim(willUpdate) (Simulation.cpp:3727-3912)  ← 见 1.4
 → SimulationImpl::UpdateParticles(start,end) (Simulation.cpp:2292-2409) ← 见 1.5
 → Simulation::AfterSim() (Simulation.cpp:3914-3926) ← 见 1.4 末
 → GameModel::AfterSim() 触发 CommandInterface 的 AfterSimEvent（GameModel.cpp:1734-1739）
```
渲染链（同一 `EngineProcess` 的 `doDraw`）：
```
engine.Draw() → Window::DoDraw() (Window.cpp:180-230) → GameView::OnDraw() (GameView.cpp:2168)
 → if (wantFrame)：线程化路径 StartRendererThread()/WaitForRendererThread()/AfterSimDraw()/DispatchRendererThread()
   或同步路径 PauseRendererThread()/RenderSimulation(*sim, true)（GameView.cpp:2170-2195）
 → std::copy_n(rendererFrame->data(), ... , g->Data()) (2197)
 → SDLSetScreen(); blit(g->Data()) → SDL_UpdateTexture + SDL_RenderCopy + SDL_RenderPresent (PowderToySDL.cpp:107-115)
```
`Engine::Tick()` 走另一条链（`GameView::OnTick` 处理 UI 控件与工具悬停、`GameController::Update` 在 `SimTick` 里跑模拟；窗口/工具窗口在 `Engine::Tick` 里 `DoTick`）。两条时间线在默认 60/60 下每帧各跑一次，但**允许模拟频率与绘制频率不同**（`FpsLimitExplicit` 与 `DrawLimit` 独立，`PowderToySDL.cpp:457-468`）；绘制被限频而模拟没有时会出现一帧内多次 `SimTick`，画面跳过中间帧 `[推断]`。

**暂停与单步**：`GameModel::IsSimRunning()` 为 `!paused || queuedFrames`（`GameModel.h:349-352`）；`FrameStep(n)` 只是 `queuedFrames += n`（`GameModel.cpp:1222-1225`）；暂停时 `GameController::Update` 走 `BeforeSim()`（不跑粒子、`willUpdate=false`），此时 `GameModel::BeforeSim` 的 `willUpdate = IsSimRunning()` 为 false，`BeforeSimEvent` 不发、`sim->BeforeSim(false)` 只做只读刷新（见 1.4）。`SetPaused(false)` 时若 `sim->debug_nextToUpdate > 0` 会先 `UpdateUpTo(NPART)` 补完剩余粒子（`GameModel.cpp:1121-1132`），防止状态撕裂。

**分片执行接口**：`UpdateParticles(start, end)` 的签名注释为 “Dispatches an update to the range [start, end).”（`Simulation.h:221`），循环体 `for (auto i = start; i < end && i < parts.active; i++)`（`Simulation.cpp:2297`）。**当前唯一的调用者是 `GameModel::UpdateUpTo`**（`GameModel.cpp:1707`），通过 `debug_nextToUpdate` 把一个完整步拆到多次 GUI tick 里（慢放/调试），不是多线程分块。`RecalcFreeParticles` 只在 `debug_nextToUpdate == 0` 时执行（`Simulation.cpp:3769-3770`），保证分片期间 pmap 不被中途重建。

### 1.4 `BeforeSim(willUpdate)` 的 13 步顺序（`Simulation.cpp:3727-3912`）

`BeforeSim` 只在 `willUpdate` 为真时更新物理场与系统，但**无条件**做 sandcolour/gravWall/Recalc/pmap 重建的守护判断。精确顺序：

| 步 | 行号 | 动作 | 关键细节 / 为什么这个顺序 |
|---|---|---|---|
| 1 | 3731-3734 | `FrameTime::Span("Air::update_air")` + `air->update_air()` | 空气先于粒子；用上一帧末尾的 `bmap_blockair`（见 2.6） |
| 2 | 3736-3737 | `if (aheat_enable) air->update_airh()` | 环境热/对流也先于粒子；它读的 `bmap_blockairh` 同上 |
| 3 | 3739 | `DispatchNewtonianGravity()` | `grav->Exchange(gravOut, gravIn, gravForceRecalc)`：提交上一帧的 `gravIn.mass`，取回更早一帧的 `gravOut`（`Simulation.cpp:3946-3953`，`Fft.cpp:209-241`） |
| 4 | 3741-3744 | `for (auto p : gravIn.mass.Size().OriginRect()) gravIn.mass[p] = 0.f;` | 清空质量输入，等粒子在 `UpdateParticles` 里重新累加（`Exchange` 用 `std::swap` 换走了缓冲区） |
| 5 | 3746-3751 | `emp_decor -= emp_decor/25+2`（下限 0）；`etrd_count_valid=false; etrd_life0_count=0` | 装饰与统计重置 |
| 6 | 3753 | `currentTick++` | 仅 `willUpdate` 时递增 |
| 7 | 3755-3757 | `elementRecount \|= !(currentTick%180); if (elementRecount) std::fill(elementCount, 0);` | 每 180 步全量重数元素；清空后由第 8 步的 `RecalcFreeParticles` 重新统计（`RecalcFreeParticles:3386-3387`） |
| 8 | 3759-3761 | `sandcolour_interface = int(20*sin(sandcolour_frame*π/180))`；`sandcolour_frame=(+1)%360`；`sandcolour = int(20*sin(frameCount*π/180))` | 纯装饰：`pretty_powder` 用沙色扰动（`create_part:1951-1963`） |
| 9 | 3763-3767 | `if (gravWallChanged) { UpdateGravityMask(); gravWallChanged=false; }` | 只有 `WL_GRAV` 墙变化才重跑 BFS（`Simulation.cpp:3684-3724`） |
| 10 | 3769-3770 | `if (debug_nextToUpdate == 0) RecalcFreeParticles(willUpdate);` | 重建 pmap/pmap_count/photons；`do_life_dec=willUpdate` |
| 11 | 3772-3784 | `if (willUpdate)`：`emap[y][x]--`（下溢钳 0）；`air->bmap_blockair = (WALL\|WALLELEC\|BLOCKAIR\|(EWALL && !emap))`；`air->bmap_blockairh = (blockair \|\| WL_GRAV) ? 0x8 : 0` | **注意**：这一重算发生在第 1、2 步之后，因此它影响的是下一帧的 `update_air/update_airh`；粒子 `Update` 里对 `bmap_blockairh` 的 `++` 与 TTAN/RSSS 的写入会保留到下一帧 `BeforeSim` 的这一步才被覆盖 |
| 12 | 3787-3790 | `if (force_stacking_check \|\| rng.chance(1,10)) CheckStacking();` | 10 帧一次叠堆扫描（`3620-3682`） |
| 13 | 3793-3908 | 条件门控的全局系统：`elementCount[PT_LOVE/PT_LOLZ]>0` → 9×9 规则阵列（`3793-3860`）；`elementCount[PT_WIRE]>0` → 全图复制 `tmp=ctype`（`3863-3876`）；`Element_PPIP_ppip_changed` → PPIP 状态整理（`3879-3890`）；`elementCount[PT_LIFE]>0 && ++CGOL>=GSPEED` → `SimulateGoL()`（`3894-3897`）；`ISWIRE>0` → 无线频道双缓冲移位（`3900-3908`） | 每个系统都先查计数/标志，避免全图扫描空转 |

`AfterSim()`（`Simulation.cpp:3914-3926`）：`debug_mostRecentlyUpdated = -1`；`if (emp_trigger_count) { Element_EMP_Trigger(this, emp_trigger_count); emp_trigger_count = 0; }`（元素专属逻辑的收尾，源码自嘲 "pitiful attempt at trying to keep code relating to a given element in the same file"）；`frameCount += 1`。`frameCount` 被 `Save` 写进存档（`Simulation.cpp:346`）并影响 `sandcolour` 的相位。

**`willUpdate=false` 路径（暂停）**：`BeforeSim` 里有两段 `if (willUpdate) { ... }`——第一段包住第 1–7 步（`3729-3757`，含 `update_air/update_airh/重力/清 mass/emp_decor/currentTick++/elementRecount`），第二段包住第 11–13 步（`3772-3908`，即 `emap` 递减、`bmap_blockair/bmap_blockairh` 重算、`CheckStacking`、LOVE/LOLZ、WIRE、PPIP、GoL、wireless）。两段之间的 `sandcolour`（`3759-3761`）、`gravWallChanged → UpdateGravityMask`（`3763-3767`）、`if (debug_nextToUpdate == 0) RecalcFreeParticles(willUpdate)`（`3769-3770`）**不受 `willUpdate` 保护**，所以暂停时每帧仍重建 pmap/photons（`do_life_dec=false`，`life` 不衰减），保证笔刷编辑后画面与交互立即正确；`emap` 不递减、`bmap_blockair*` 不刷新（墙不会趁暂停“解冻”）。`willUpdate` 由 `GameModel::BeforeSim` 传入 `IsSimRunning()`（`GameModel.cpp:1723-1732`），即 `!paused || queuedFrames>0`。

### 1.5 `UpdateParticles(start, end)` 逐粒子七阶段（`Simulation.cpp:2292-2409`）

循环 `for (i = start; i < end && i < parts.active; ++i)`，空槽 `continue`（`2299-2303`）；`debug_mostRecentlyUpdated = i`（`2304`，供调试 HUD 显示当前处理位置）。对每个粒子：

1. **离屏处死**（`2310-2314`）：`x < CELL || y < CELL || x >= XRES-CELL || y >= YRES-CELL` → `kill_part(i)`。四周 `CELL=4` 像素是安全边（对应粗格边界墙，`SetEdgeMode` 在 `764-798`）。
2. **非法墙内处死 / STASIS 冻结 / DETECT 触发**（`2317-2338`）：若 `bmap[y/CELL][x/CELL]` 非 0 且属于 `WL_WALL / WL_WALLELEC / WL_ALLOWAIR / WL_DESTROYALL`，或 `WL_ALLOWLIQUID` 而粒子非 `TYPE_LIQUID`、`WL_ALLOWPOWDER` 非 `TYPE_PART`、`WL_ALLOWGAS` 非 `TYPE_GAS`、`WL_ALLOWENERGY` 非 `TYPE_ENERGY`、`WL_EWALL && !emap` → `kill_part`（`t` 为 `PT_STKM/PT_STKM2/PT_FIGH` 时豁免，`2327`）。`WL_STASIS && emap<8` → `continue`（**整帧不更新、不移动**）。`WL_DETECT && emap<8` → `set_emap(x/CELL, y/CELL)`。
3. **空气反作用与热空气**（`2341-2355`）：`vx[y/CELL][x/CELL] = vx*elements[t].AirLoss + elements[t].AirDrag*parts[i].vx`（vy 同）。`HotAir != 0` 时：GAS/NBLE 在 `pv<3.5` 时 `pv += 4.0f*HotAir*(3.5f-pv)`，其它元素直接 `pv += 4.0f*HotAir`（源码注释：给黑洞/白洞这类粒子把 `HotAir` 加到压力图）。注意 `AirDrag` 为负值（默认 `-0.0f*CFDS`）时表现为阻力、正值（如 FIRE `0.04f*CFDS`、WATR `0.01f*CFDS`）表现为把粒子动量“泵”进空气。
4. **邻域快照 `GetNeighbourhood(i)`**（`2262-2290`）：外层 `nx=-1..1`、内层 `ny=-1..1`（列优先顺序填 `surround[8]`），`surround_space += !TYP(r)`（空格数），`nt += (TYP(r)!=t)`（非同类型格数，**含空格**，注释在 `Simulation.cpp:32`）；若 `!(TYPE_SOLID) && (Gravity || NewtonianGravity)` 则调 `GetGravityField(x,y, Gravity, NewtonianGravity, pGravX, pGravY)`（`2085-2122`）。
5. **速度更新**（`2360-2374`）：`vx *= Loss; vy *= Loss`（SPNG 且 `FLAG_MOVABLE` 例外）；`vx += Advection*vx[cell] + pGravX`；`vy += Advection*vy[cell] + pGravY`；`Diffusion` 非零时加 `Diffusion*(2*rng.uniform01()-1)` 的随机扰动（气体扩散）。
6. **相变 `TransitionPhase(i, neighbourhood)`**（`2376-2384`）：返回 `transitionOccurred`；若粒子被杀死（`parts[i].type==0`）`continue`；否则 `if (transitionOccurred) t = parts[i].type;`（`2380-2383`）——只有发生相变时局部 `t` 才切到新类型，随后 `Update` 钩子用这个 `t` 取函数指针。
7. **元素 `Update` 钩子**（`2387-2393`）：`if (elements[t].Update) { if ((*(elements[t].Update))(this, i, x, y, neighbourhood.surround_space, neighbourhood.nt, parts, pmap)) continue; x = int(parts[i].x+0.5f); y = int(parts[i].y+0.5f); }`——**返回非 0 表示“本粒子本帧已处理完毕”，直接 `continue` 跳过 legacyUpdate 与移动**；`x,y` 在回调后重读（元素可直接改 `parts[i].x/y`）。`if (legacy_enable) Element::legacyUpdate(...)`（`2395-2396`）。
8. **收尾判定**（`2398-2407`）：`parts[i].type == PT_NONE` → continue；`transitionOccurred` → continue（**发生相变的粒子本帧不再移动**）；`!vx && !vy` → continue（静止粒子不调 `MovementPhase`）；否则 `MovementPhase(i, neighbourhood)`。

**关键语义**：`TransitionPhase` 在元素 `Update` **之前**运行——热/压力驱动的相变优先于元素自定义逻辑；`Update` 拿到的 `neighbourhood` 是“速度更新后、相变前”的快照（相变/Update 改动了邻居后 `surround` 可能过期，`MovementPhase` 内部会重算 x,y，但 `neighbourhood.pGravX/Y` 仍是旧位置的 `[推断]`）。`Update` 返回非 0 时粒子**不会**进入 `MovementPhase`——所以“只靠 `Update` 自己移动”的元素（如 `STKM/STKM2/FIGH` 的头部移动在 `MovementPhase` 里由专门分支完成，`Update` 只管输入/腿；`PHOT` 的折射也在 `MovementPhase` 的 ENERGY 分支）需要明白这一点。统计上 195 个元素里有 145 个设置了 `Update` 钩子（见 3.5）。

### 1.6 扫描顺序：没有“奇数/偶数扫描”，也没有 `THREADED`/`SimThread`

这是本次深挖需要**明确纠正任务书前提**的一点：

- **没有奇偶/棋盘格/蛇形扫描**：`UpdateParticles` 的唯一遍历就是 `for (i = start; i < end && i < parts.active; i++)`（`Simulation.cpp:2297`）。全仓 `rg -n -i "odd|even|alternat|checker|serpentine" src/simulation/Simulation.cpp src/simulation/Air.cpp src/simulation/Simulation.h` 无相关命中（仅两处注释含 "even" 的英文词）。`Air::update_air` 的平滑/平流段用 `ovx/ovy/opv` 双缓冲做 Jacobi（`Air.cpp:348-495`），但**不是**奇偶扫描；`TransitionPhase` 的 8 邻域热平衡是单趟顺序。
- **没有 `THREADED` 宏、`SimThread`、`simThr`**：`rg -n "THREADED|SimThread|simThr" src` 命中数为 0（只有 `src/PowderToySDL.cpp` 的 `SDL_Init`、`src/common/platform/Windows.cpp` 的 `COINIT_MULTITHREADED` 等无关字符串）。粒子模拟**完全在 GUI/模拟主线程**执行；唯一并发是渲染线程（`GameView::rendererThread`）、FFT 引力线程（`GravityImpl::thr`）、`Task` 的 detach 线程（`src/tasks/Task.cpp:15`，用于缩略图/文件读取）与 libcurl 工作线程（`src/client/http/requestmanager/Libcurl.cpp:145,193`）。
- **没有 `Simulate()`**：当前“一步模拟”不是单个 `Simulate()` 函数，而是 `BeforeSim → UpdateParticles → AfterSim` 三段（`Simulation.h:225-226, 221`）；`SimulateGoL()` 保留旧名（`Simulation.h:222`，`Simulation.cpp:3443`）。`UpdateParticles` 的 `start/end` 分段参数是旧线程分区的“遗迹”`[推断]`，现在只服务于 `debug_nextToUpdate` 分片。
- **为什么可以没有奇偶扫描**：TPT 的粒子行为不是“全局同步的元胞自动机规则”，而是每个粒子在自己的 `Update` 里直接读写 `pmap/parts` 并可能立刻移动/转换/杀死自己或邻居。顺序扫描 + 立即写入意味着**后处理的粒子看到的是前面粒子已改动过的世界**（顺序依赖）。TPT 用以下手段抵消顺序带来的偏置：
  - 液体横向铺展/对角滑移时随机选左右方向 `auto r = rng.between(0,1)*2 - 1`（`Simulation.cpp:3156`）；
  - 停滞检测 `FLAG_STAGNANT`：上一帧没动成的液体，本帧搜索半径从 `rt=30` 降到 `10`（`3189-3197, 3240-3243`）；
  - 概率门（`rng.chance`）让大量反应平均化，不依赖固定相位；
  - 高能粒子用 `PlanMove` 的 `ISTP=2` 子步插值，避免“一帧穿墙”。
- **代价**：更新顺序 = 槽位顺序 = 分配/死亡历史顺序，`Flatten` 后仍保留相对顺序；改变 `rng` 的消费次数或槽位顺序会改变结果（主报告也提到）。顺序依赖在源码注释里有直接证据：C5 光子反应注释 “probably particle order dependent”（`Simulation.cpp:1280`）；`Air` 的 `TransitionPhase` 对 8 邻域的热平衡按 `j=0..7` 顺序赋值（结果与顺序无关，因为是先算总和再一次写回 `2494-2506`）。
- **若要并行**：最小可行方向不是“按 `i` 区间分块跑 `UpdateParticles`”（相邻粒子跨块写 `pmap/parts/rng`，结果不确定），而是把**只读场**（空气、环境热、引力、GoL）并行/异步（项目已把引力放后台线程、渲染放后台线程），把粒子步保持单线程 `[推断]`。

### 1.7 `elementCount` 与计数门控

- 声明：`int elementCount[PT_NUM];`（`Simulation.h:130`），`PT_NUM=512`。
- 增量维护点：`create_part` 末尾 `elementCount[t]++`（`Simulation.cpp:1972`）；`part_change_type` 旧类型 `--`（有 `>0` 且非零守卫 `1817-1818`）、新类型 `++`（`1819`）；`kill_part` `elementCount[t]--`（`1779`）；`create_part` 复用已有槽 `p>=0` 时旧类型 `--`（`1933-1934`）。
- 全量重数：`clear_sim` 把 `elementRecount=true`（`Simulation.cpp:1050`）；`BeforeSim` 每 180 tick `elementRecount |= !(currentTick%180)` 并在为真时 `fill(elementCount,0)`（`3755-3757`）；随后 `RecalcFreeParticles` 在 `elementRecount` 为真时对每个 `Enabled` 的活粒子 `elementCount[t]++`（`3386-3387`），末尾 `elementRecount=false`（`3419-3420`）。`Simulation` 构造函数也先 `fill 0` 并 `elementRecount=true`（`3932-3933`）。
- 门控用途（避免全图扫描）：`BeforeSim` 里 `elementCount[PT_LOVE]>0 || elementCount[PT_LOLZ]>0`（`3793`）、`elementCount[PT_WIRE]>0`（`3863`）、`elementCount[PT_LIFE]>0`（`3894`）；`gameController`/元素里的 `elementCount[PT_SPAWN]`（`ElementTool.cpp` 的 `PlopTool::Click`）；Lua `sim.elementCount(id)`（`LuaSimulation.cpp:1345-1353`）。
- 计数漂移实例（源码实证）：`TransitionPhase` 的 BRMT(带 `ctype==PT_TUNG`) 高温分支（`Simulation.cpp:2563-2574`）先写 `parts[i].type = PT_TUNG`，再令 `t = PT_LAVA`，随后统一调用 `part_change_type(i, x, y, t)`（`2792`）。`part_change_type` 按“当前 `parts[i].type`”减计数（此时已是 `TUNG`），于是 `elementCount[BRMT]` 没减、`elementCount[TUNG]` 被多减、`elementCount[LAVA]` 加了——直到 ≤180 帧后的全量重数修正。这是“增量计数 + 直接改 type 字段”混用的账目偏差 `[推断：不影响物理，只影响 `elementCount` 门控与 Lua 查询的短暂准确性]`。任何元素代码直接写 `parts[i].type` 而不走 `part_change_type` 都有同样问题；用 `part_change_type` 或等 180 帧重数兜底。周期全量重数正是为这类漂移准备的。

### 1.8 `pmap`/`photons` 打包与“部分地图”

- **`pmap[YRES][XRES]` 与 `photons[YRES][XRES]`** 都是 `int`（`Simulation.h:109-110`），大小 `612*384*4 = 940,032 B` 各一份。约定：
  - `PMAPBITS = 9`（`ElementDefs.h:66`），`PMAPMASK = (1<<9)-1 = 511`，`PT_NUM = 1 << 9 = 512`（`ElementDefs.h:84`）。
  - `ID(r) = r >> 9`、`TYP(r) = r & 511`、`PMAP(id,typ) = (id<<9) | (typ & 511)`、`PMAPID(id) = id<<9`（`ElementDefs.h:68-83`）。
  - 文件尾 `static_assert(uint32_t(XRES) <= (UINT32_C(1) << (31 - PMAPBITS)) / uint32_t(YRES), "not enough space in pmap")`（`Simulation.cpp:3988`）：保证 `id<<9 | type` 不溢出 31 位正 int（`NPART=235,008` 需 18 位 + 9 位 type = 27 位，上限 `2^(31-9)/384 ≈ 10,922` 列，`612` 远小于此）。
  - **能量粒子（`TYPE_ENERGY`）单独进 `photons`**：`create_part:1945-1948`、`move:1556-1559`、`part_change_type:1822-1833`、`kill_part:1767-1773`、`RecalcFreeParticles:3370-3371` 都会在两张表间搬移。非能量粒子在 `pmap`。这解释了为什么 `eval_move` 只看 `pmap`——光子/能量粒子与普通粒子可以“共格”（`can_move` 返回 2）。
  - **pmap 中的 type 可能陈旧**：`eval_move` 里 `r = (r & ~PMAPMASK) | parts[ID(r)].type;`（`Simulation.cpp:1112-1114`）用粒子真实 type 覆盖 pmap 的 type 位；`try_move` 里也直接读 `parts[ID(r)]`。这是防御性写法（元素可能直接写 `parts[i].type` 而没更新 pmap）。
  - **“部分地图”不是分块地图**：`pmap` 是全图常驻的 `int[YRES][XRES]`，没有 chunk/dirty-rect；`RecalcFreeParticles` 每帧 `memset(pmap, 0, sizeof(pmap)); memset(pmap_count, 0, sizeof(pmap_count)); memset(photons, 0, sizeof(photons));`（`3349-3352`，共约 2.82 MB/帧的固定清零）。**真正的“部分/区域”概念**有两处：① `Simulation::Load` 用 `pasteArea = RES.OriginRect() & RectSized(partP, save->blockSize*CELL)` 与 `PlaneAdapter` 只索引粘贴区（`Simulation.cpp:53-97`）；② `Save(bool includePressure, Rect<int> partR)` 按粒子坐标矩形换算粗格块 `blockR = RectBetween(partR.TopLeft()/CELL, partR.BottomRight()/CELL)`（`340-343`），支持只保存/复制子区域。
  - **`pmap_count[YRES][XRES]`**（`unsigned int`，`Simulation.h:153`，940KB）：`RecalcFreeParticles` 中对每个非 `PT_THDR/PT_EMBR/PT_FIGH/PT_PLSM` 的粒子 `pmap_count[y][x]++`（`3379-3380`），用于 `CheckStacking` 的叠堆检测（阈值 >5 触发概率，>1500 或 EHOLE 内 >1500 强制，转成 `PT_NBHL` 黑洞并 `tmp = count - NPART` 钳 51200，`Simulation.cpp:3620-3682`）。

### 1.9 `RecalcFreeParticles`、`Flatten`、`SimulateGoL` 的补充细节

- `RecalcFreeParticles(do_life_dec)`（`Simulation.cpp:3347-3421`）内的顺序：三张图 memset → `NUM_PARTS=0` → 遍历 `0..parts.active-1` → 若 `type==0` 跳过 → 越界（`x,y` 不在 `[0,XRES/YRES)`）仍计入 `NUM_PARTS` 但不写图 → `TYPE_ENERGY` 写 photons、其余写 pmap（`INVIS`/`FILT` 不覆盖已有 pmap 条目，`3376-3377`，因为粒子可以合法叠在它们内部）→ `pmap_count` 例外 → `elementCount` 重数 → `do_life_dec` 分支：非法 type 直接 `kill_part`（`3392-3395`）；`PROP_LIFE_DEC` 且 `life>0` 且不在冻结的 STASIS 墙内 → `life--`，若归零且带 `PROP_LIFE_KILL_DEC|PROP_LIFE_KILL` → kill；否则 `life<=0 && PROP_LIFE_KILL` → kill（`3399-3415`）→ `parts.Flatten()`。
- `SimulateGoL()`（`Simulation.cpp:3443-3618`）：三遍。第一遍只处理“`tmp2 == 状态数`”的成熟 `PT_LIFE` 格，对 8 邻域（按 `XRES-2*CELL` 环形回绕，`3479-3480`）把“规则号 + 邻居计数 + 来源方向”塞进 `gol[ay][ax][0..4]` 的 5 个 `uint32_t` 槽（`3485-3513`，位布局见主报告/`Simulation.cpp:3486-3513` 注释）；第二遍遍历全图空位/生命格，按 `ruleset >> neighbours` 的存活位与 `ruleset >> (neighbours+8)` 的出生位判定，出生取 `(计数-1)+1 >= majority` 且 `golnum` 最小的规则，并复制来源邻居的 `dcolour/tmp`（`3526-3606`）；第三遍杀 `tmp2<=0` 的生命粒子（`3607-3617`）。`GSPEED` 默认 1、`CGOL` 计数在 `BeforeSim` 门控（`Simulation.cpp:3894-3897`）；`STASIS` 冻结时 `tmp2` 不减（`3520-3523, 3541`）。
- `CheckStacking` 的随机阈值细节（`3643`）：`pmap_count > 1500 || (unsigned)rng.between(0,1599) <= (pmap_count+100)`，即叠到 6 个起每帧约 `(count+100)/1600` 的概率触发；EHOLE 内阈值 1500 且仅当 `>1500` 强制（`3634-3642`）。
- `UpdateGravityMask()`（`3684-3724`）：从四边 BFS 标 `mask=0xFFFFFFFF`，遇 `WL_GRAV` 不扩，圈内格子保持 0 → 在 FFT 输入/输出里被 `mask` 置零（`Fft.cpp:107-110, 126-129`）。
- `clear_sim()`（`Simulation.cpp:1015-1071`）：杀死所有粒子、清零 `bmap/emap/pmap/fvx/fvy/photons/wireless/gol/portalp`、清 `fighters/player/player2`、清 LOLZ/LOVE/PSTN 缓存、`elementCount` 全 0、`elementRecount=true`、`fighcount=0`、`ResetNewtonianGravity({},{})`、`air->Clear(); air->ClearAirH();`、`SetEdgeMode(edgeMode)`。注意它**不重置** `airMode/ambientAirTemp/edgePressure/edgeVelocity*/vorticityCoeff/convectionMode/gravityMode/legacy_enable/water_equal_test`——这些由 `GameModel::ClearSimulation`（`GameModel.cpp:1227-1255`）从 prefs/默认重新赋值。

### 1.10 `Load`/`Save` 对核心状态的覆盖

- `Simulation::Load(save, includePressure, blockP)`（`Simulation.cpp:44-338`）：先 `RecalcFreeParticles(false)`；把粘贴区已有粒子按位置索引（`PlaneAdapter`），遍历 `save->particles[0..particlesCount)` 逐个 `create_part(-3, x, y, type)`（`-3` 跳过 pmap 占用检查）再整体 `parts[i] = tempPart` 覆盖（保留存档里的 life/ctype/tmp/temp/flags/dcolour）；对 `PT_STKM/PT_STKM2/PT_FIGH/PT_SOAP` 做重建（腿、`player.elem=PT_DUST`、旧存档 `SPC_AIR/OLD_SPC_AIR` 兼容、`FLAG_OLDSTKM` 清 dcolour）；`GameSave::PressureInTmp3(type) && !includePressure` 时清 `tmp3`（`241-244`）；`parts.active = NPART` 强制全扫，随后 `RecalcFreeParticles(false)` 压实；SOAP 链接重映射（`255-274`）；signs 追加（≤`MAXSIGNS=16`）；粗格 `bmap/fvx/fvy/pv/vx/vy/hv/blockair/blockairh/grav*` 按 `targetBlocks` 写入；`includePressure=false` 时压力/环境热不读；无 `hasBlockAirMaps` 时调 `air->ApproximateBlockAirMaps(targetBlocks)`（`334-337`）。
- `Simulation::Save(includePressure, partR)`（`340-479`）：写 `frameCount`、`rngState = rng.state()`（`346-347`）；按 `partR` 过滤粒子并减去 `blockP*CELL` 偏移；SOAP 链接按新下标重映射（缺失则清链接位）；signs；粗格四图（`blockMap/fanVel/pressure/velocity/ambientHeat/blockAir/blockAirh/grav*`）；`includePressure || ensureDeterminism` 时强制 `hasPressure/hasAmbientHeat=true`（`457-461`）；`SaveSimOptions`（`481-498`）保存 `gravityMode/customGravityX/Y/airMode/ambientAirTemp/edgePressure/edgeVelocityX/Y/vorticityCoeff/convectionMode/edgeMode/legacyEnable/waterEEnabled/gravityEnable/aheatEnable`。**注意** `ensureDeterminism` 与 `rngState` 的配合：`rngState` 总是写，但读档时 `GameModel` 只有 `hasRngState` 才恢复、否则 `sim->rng = RNG()`（`GameModel.cpp:858-866`）；`GameSave::hasRngState` 注释 “only written by readOPS, never read”（`GameSave.h:81`），说明这是给 OPS 序列化往返用的 `[推断]`。

### 1.11 粒子创建/类型变更/移动的四层接口（按源码精确签名）

**`int create_part(int p, int x, int y, int t, int v)`**（`Simulation.cpp:1839-1974`，声明 `Simulation.h:209`）：
- 入口校验：`x/y` 越界、`t<=0 || t>=PT_NUM`、`!elements[t].Enabled` → 返回 `-1`（`1847`）。
- `p` 的四种语义：
  1. `p == -1`（工具/脚本自建新粒子）：进入“新槽”分支（`1893-1919`）用 `parts.Alloc()` 取槽、`NUM_PARTS++`；若 `(x,y)` 已有粒子，要求 `eval_move(t,x,y,nullptr) == 2`（可共存）才允许，否则返回 `-1`；若目标格有阻挡墙且 `eval_move==0` 也返回 `-1`（`1903-1907`）。
  2. `p == -2`（**笔刷 `PlopTool` 路径**）：`1886-1899` 先做三件事——若 `pmap[y][x]` 已有粒子且该元素有 `CtypeDraw` 钩子，就调它把笔刷的 `ctype/v` 画到被点粒子并返回 `-1`（不新建）；若 `IsWallBlocking` 返回 `-1`；若目标格已有 `photons` 且新元素是能量粒子也返回 `-1`；之后同样走 `parts.Alloc()` 新槽（`1908-1919`）。
  3. `p == -3`（跳过 pmap 占用检查，`Load` / SING 爆炸等内部用）：同样 `parts.Alloc()` 新槽，但不做 `pmap` 占用校验（`1893-1900`）。
  4. `p >= 0`（复用某个槽）：清旧格 `pmap/photons`、记 `oldType = parts[p].type`、若旧类型有 `ChangeType` 则调 `ChangeType(this, p, oldX, oldY, oldType, t)`、旧类型计数 `--`、`i = p`（`1920-1936`）。
- `t == PT_SPRK` 的特例（`1852-1871`）：除 `p==-3`（以及 `p==-2` 且目标格元素带 `CtypeDraw` 的笔刷场景）外，先查目标格 `pmap`：有粒子时只有 `eval_move(t,x,y)==2` 才允许，无粒子但有墙时按 `eval_move==0` 拒绝，然后 `parts.Alloc()` 新槽。
- 通用钩子：`CreateAllowed(this, p, x, y, t)` 返回 false → `-1`（`1888-1892`）。
- 初始化：`parts[i] = elements[t].DefaultProperties;`（**整颗 `Particle` 模板拷贝**，`1941`），再设 `type/x/y`（`1942-1944`）；写 `pmap` 或 `photons`（按 `TYPE_ENERGY`，`1946-1950`）；`pretty_powder` 时粉末类（`TYPE_PART`）随机沙色写 `dcolour`（`1952-1965`，`sandcolour_interface` 用于笔刷 `p==-2`，否则 `sandcolour`）；调 `Create(this, i, x, y, t, v)` 钩子（`1967-1968`）；调 `elements[t].ChangeType(this, i, x, y, oldType, t)`（`1969-1970`）；`elementCount[t]++`（`1972`）；返回 `i`。
- `v` 由 `Create` 钩子消费作变体参数（例如 `LIFE` 用 `v` 设 `tmp = v-1`）；类型/位置之外的状态全部来自 `DefaultProperties` 模板 + 钩子。
- 注意：`create_part` **只写 `pmap/photons`，不更新 `pmap_count`**（叠堆计数由每帧 `RecalcFreeParticles` 重算）。

**`bool part_change_type(int i, int x, int y, int t)`**（`Simulation.cpp:1794-1835`，声明 `Simulation.h:210`）：
- 入口：`x/y` 越界、`i>=NPART`、`t` 越界、`!parts[i].type`（槽为空）→ 返回 `false`（未改）。
- `!elements[t].Enabled || t == PT_NONE` → 先 `kill_part(i)` 再返回 `true`（**这就是返回值的语义：`true` 表示粒子已被杀死**）。
- 先调 `CreateAllowed(this, i, x, y, t)`，返回 false 则放弃（返回 `false`，粒子不变）——这是“目标元素拒绝在此处生成”的门。
- 依次调旧类型的 `ChangeType(this, i, x, y, oldType, t)` 与新类型的 `ChangeType(this, i, x, y, oldType, t)`（`1812-1815`）。
- 记账：`elementCount[oldType]--`（仅当 `oldType` 合法且计数非 0，`1817-1818`）、`elementCount[t]++`（`1819`）。
- `parts[i].type = t;`；按新类型是否为 `TYPE_ENERGY` 写 `photons` 或 `pmap`，并把另一张表里属于 `i` 的条目清 0（`1822-1834`）。
- **不重置** `life/ctype/tmp/tmp2/temp/flags/vx/vy`（调用者决定）；`part_change_type` 也不做 `pmap_count` 更新。
- 调用点在 `TransitionPhase` 的 `2707`（相变）、`2775`（SPRK 导电触发）、`2792`（统一相变出口）、`2854`（爆炸/高压分支）；元素内部也大量调用。

**`void kill_part(int i)`**（`Simulation.cpp:1751-1783`，声明 `Simulation.h:208`）：
- `i<0 || i>=NPART` 直接返回；算 `x,y`；若 `t = parts[i].type` 非 0 且 `elements[t].ChangeType` 存在 → 调 `ChangeType(this, i, x, y, t, PT_NONE)`（`1762-1765`，让粒子知道自己将消失，例如 `SOAP` 解链、`STKM` 清理）；`pmap`/`photons` 用 `if … else if` 清掉属于 `i` 的条目（`1767-1773`）；`t == PT_NONE` 返回；`elementCount[t]--`；`parts.Free(i)`（`data[i].type = PT_NONE; data[i].life = pfree; pfree = i;`，`1785-1790`——空闲链表的 next 指针就存在 `life` 字段）；`NUM_PARTS -= 1`（但不缩减 `parts.active`）。
- 与 `move` 的关系：`move` 把粒子移出 `[CELL, XRES-CELL)` 时调 `kill_part`（`1558-1561`）。

**`int eval_move(int pt, int nx, int ny, unsigned *rr) const`**（`Simulation.cpp:1104-1188`，声明 `Simulation.h:207`）：
- 越界返回 0；`r = pmap[ny][nx]`，非 0 时把 type 位换成 `parts[ID(r)].type`（`1111-1113`）并用 `rr` 回传；`pt` 或 `TYP(r)` 越界返回 0。
- 查 `can_move[pt][TYP(r)]`（无目标粒子时 `TYP(r)==0` 即 NONE，`can_move[pt][0]` 在初始化时置为 2/1 之类表示“可入空格”）。**返回 1 表示“特殊反应/吃掉”，需进入 `try_move` 硬编码链；返回 2 表示“可共存/穿过”；返回 0 表示阻挡**。
- `result == 3` 时按目标类型 `TYP(r)` 精算（`1124-1174`）：`LCRY` 对 PHOT 的 `life>5 ? 2 : 0`；`GPMP` 对 PHOT 的 `life<10 ? 2 : 0`；`INVIS` 按 `pv` 是否超出 `tmp`（0 时默认 4.0）抵抗；`PVOD`（`life==10` 时按 `ctype/tmp&1` 判同色）；`VOID`（按 `ctype/tmp&1`）；`SWCH`（`TRON` 且 `life>=10` 可穿）；`default` → 1。
- 墙判定（`1177-1185`）：`bmap[ny/CELL][nx/CELL]` 非 0 时先 `IsWallBlocking(nx, ny, pt)`（按墙类型与该元素 `Properties` 判定，阻挡则返回 0）→ `WL_EHOLE && !emap && 双方都不是 TYPE_SOLID` 时返回 2；否则仍返回 `result`。

**`int try_move(int i, int x, int y, int nx, int ny)`**（`Simulation.cpp:1190-1500`，声明 `Simulation.h:206`）：返回非 0 表示“粒子已移动或被处理（调用方随后可 `move`）”：
- 原地或越界直接返回 1；先 `eval_move(parts[i].type, nx, ny, &r)`（`1198`）。
- 半透银镜特例：`!e && PHOT` 撞 `BMTL` 或从 `BMTL` 出来且 `rng.chance(1,2)` → `e = 2`（`1201-1203`）。
- `!e`（不能进）分支（`1208-1262`）：仍有副作用——`WOOD` 被高速（`|v|>5`）粒子撞成 `SAWD`（`1211-1217`）；对 `TYPE_ENERGY` 粒子做 PHOT 与目标的热交换（非 `legacy_enable`，`COAL/BCOL` 直接传 `temp`，否则取平均；`IsHeatInsulator`/`FILT` 跳过，`1222-1230`）；`NEUT/ELEC` 撞 `CLNE/PCLN/BCLN/PBCN` 时若 `ctype==0` 写下 `ctype = parts[i].type`（记录复制哪种粒子，`1231-1235`）；能量粒子撞 `PRTI`（粒子进入传送门）→ 存入 `portalp[通道][方向][0..79]`，通道由 `(temp-73.15)/100+1` 得 `tmp` 并钳到 `[0,CHANNELS-1]`，记录方向 `count`，存不下则不存；存入后 `kill_part(i)`（`1236-1252`）。
- `e == 2`（共存）分支（`1264` 起）：按 `parts[i].type` 的特例——`PHOT` 穿行时与目标粒子的交互：`GLOW`（`life==0` 且 1/30 概率点亮 `life=120` 并 `create_gain_photon`）、`FILT`（`Element_FILT_interactWavelengths` 过滤波长）、`C5`（能量叠加与动量合成，`1274-1305`，注释见 `1280`：“shoot the photon off at a 90 degree angle instead (probably particle order dependent)”）。
- `e == 1` 或 `e == 0` 的“目标被吃/反应”链（`1400-1498`）：`NEUT`、`ELEC`、`PROT`、`BIZR/BIZRS/BIZRG`、`VOID`、`BHOL/WHOL`、`DEUT`、`VIBR`、`CNCT`、`PCLN` 等硬编码交互，以及通用的 `elements[i].Properties & TYPE_ENERGY` 与 `PROP_NEUTPENETRATE` 等；命中后一般 `kill_part` 目标或 `part_change_type` 并返回 1/0。**具体配对参数以源码 `try_move` 正文为准，本节只给入口结构**。
- 未命中特例时：调 `move(i, x, y, nx, ny)` 的等价动作并返回 `e`（调用方据返回码决定是否再 `move`）。

**`int do_move(int i, int x, int y, float nxf, float nyf)`**（`Simulation.cpp:1503-1534`）：把浮点目标 `(nxf, nyf)` 四舍五入为 `nx, ny`；`EDGE_LOOP` 时用 `remainder_p` 把越界坐标环形折返（`1506-1522`，注意这里写的是 `x < CELL` 的四个边界）；调 `try_move(i, x, y, nx, ny)`；若返回非 0 再 `move(i, x, y, nxf, nyf)`，`move` 返回 false（被 `kill_part`）则返回 `-1`；返回 `try_move` 的结果。**`do_move` 是 `MovementPhase` 的“移动一步”原语**。
**`bool move(int i, int x, int y, float nxf, float nyf)`**（`Simulation.cpp:1536-1563`）：纯落子——更新 `parts[i].x/y = nxf/nyf`；若整数格变化：清旧格 `pmap/photons` 中属于 `i` 的条目；若 `nx/ny` 越出 `[CELL, XRES-CELL)` → `kill_part(i)` 返回 false（注意 `move` 自己**也做一次**离屏边界检查，而不是只在 `UpdateParticles` 开头）；否则写新格 `photons`/`pmap`，返回 true。**不做碰撞判定**。

**`PlanMoveResult PlanMove<EdgeUpdate>(const Sim &sim, int i, int x, int y)`**（`Simulation.cpp:2139-2253`，`EdgeUpdate` 模板参数默认 `true`，`2262` 处另有 `const Simulation` 的显式实例化供只读预览）：
- 返回 `{fin_x, fin_y, clear_x, clear_y, fin_xf, fin_yf, clear_xf, clear_yf, vx, vy}`（`2242-2252`）。
- 若 `mv = max(|vx|,|vy|) < ISTP || isnan(mv)`：不插值，`clear = 当前格`，`fin = 当前 + v`（`2154-2164`）。
- 否则：先把速度钳到 `MAX_VELOCITY=1e4`；以 `ISTP=2` 像素的步长沿速度方向逐段 `mv -= ISTP` 插入检查点，直到剩余路程 `<= 0`；每个检查点 `eval_move(t, fin_x, fin_y, nullptr)`，遇阻碍（`0`、`can_move==3 && eval==1`（会被吃）、`PHOT` 遇任何粒子、`WL_DESTROYALL`、是否处于“开启的 EHOLE”状态发生变化）就把 `clear` 记为上一检查点并停止（`2154-2240`）；`EdgeUpdate` 时在检查点触发 `WL_DETECT` 的 `set_emap`；`EDGE_LOOP` 下检查点也做环形折返。
- **关键语义**：`PlanMove` 只做“前瞻”，不改世界；它让 >2 像素/帧 的高速粒子在最远 `MAX_VELOCITY` 路程上按 2 像素粒度判障，避免一帧穿墙。`MovementPhase` 一进来就调用 `PlanMove<true>(*this, i, x, y)` 并回写钳制后的 `vx/vy`（`2875-2886`），然后 `Falldown` 分派用 `fin_*` 与 `clear_*` 做移动/反弹/滑移。

**`can_move[PT_NUM][PT_NUM]` 矩阵**（`SimulationData.cpp:99-247` 的 `init_can_move`；成员 `unsigned char can_move[512][512]`，`SimulationData.h`）：
- 取值语义：`0` 阻挡、`1` 交互（碰撞/交换/反应，`try_move` 里对 `1` 有完整硬编码表）、`2` 共存/穿过、`3` 由 `eval_move` 按目标类型精算（见上）。`eval_move` 的 `default: result = 1` 注释写明“若真有未知的 3，`try_move` 会按 1 解释”。
- `init_can_move` 先按 `Properties` 写默认：同 `TYPE_PART` 0、液体撞粉末 1、气体 2、能量撞固体/液体/粉末 2 等，再逐对覆盖特殊配对（PIPE/GLAS/PHOT/NEUT/SING/VOID/BHOL/WHOL/DEUT/VIBR/CNCT/WIRE/SPRK/INVIS/FILT/LCRY/GPMP/PVOD/SWCH 等）。
- Lua 扩展：`InitCustomCanMove`（`LuaScriptInterface.cpp:191-204`）给自定义元素补默认行/列，并以 `0x80` 位标记 `customCanMove` 防止 `InitCanMove` 重跑覆盖。

### 1.12 `TransitionPhase` 与 `MovementPhase` 的骨架（细节见 §4）

- **`TransitionPhase(i, neighbourhood)`**（`Simulation.cpp:2411-2862`）：返回 `bool transitionOccurred`。整个热量/相变体在 `if (!legacy_enable)` 内（`2419`），关闭热模拟时直接返回 false。顺序：① 液体热对流（`2423-2443`）：按 `GetGravityField(x,y,-2.0f,-2.0f,convGravX,convGravY)` 的指向钳到 ±1 格，若邻格同类型液体且本粒子更热则交换 `temp`（GEL 用 `tmp*2.55f` 缩放门限）；② 热传导门：`t && !IsHeatInsulator(parts[i]) && rng.chance(int(elements[t].HeatConduct * gel_scale), 250)`（`2446-2447`），不通过则 **跳过整个热交换与相变判定**（`transitionOccurred=false`）——所以 `HeatConduct` 既是传导率也是“本帧是否参与热逻辑”的概率门；③ `aheat_enable && !(PROP_NOAMBHEAT)` 时与环境热 `hv` 交换：`dtemp = hv - temp; hc = HeatCapacityOf(particle); alpha = min(0.04f, 0.4f*hc); temp += alpha*dtemp/hc; hv -= alpha*dtemp`（`2451-2461`，注释自认“完全忽略一个粗格里有 16 个空气像素及其热容”）；④ 8 邻域热平衡（`2464-2506`）：收集可导热的邻居（跳过 `IsHeatInsulator`、FILT 与 BRAY/BIZR/BIZRG、ELEC 与 DEUT、HSWC(tmp==1) 与 FILT），`c_heat = Σ temp_i*hc_i`、`hc_total = Σ hc_i`，`pt = clamp(c_heat/hc_total)`，**把本粒子与所有参与邻居的 `temp` 全设为 `pt`**（非严格守恒：等权平均后各粒子热容不同却同温，总内能会变）；⑤ 压力修正相变阈值：`ctemph = pt; ctempl = pt;` 若“液体且 `HighTemperatureTransition` 为元素或 NONE 且其产物是 `TYPE_GAS`（或 `LNTG/SLTW`）”则 `ctemph -= 2.0f*pv`；若“气体且 `LowTemperatureTransition` 为元素/NONE 且产物是 `TYPE_LIQUID`（或 `WTRV`）”则 `ctempl -= 2.0f*pv`（`2509-2517`）——**外压（正 `pv`）降低沸点、提高凝结温度 `[推断：pv 符号按 TPT 约定正为高压]`**；⑥ 巨型 `if/else if` 按 `t` 分派特例（ICEI/SNOW `ctype=0` 修正为 WATR、SLTW→SALT/WTRV 1/4、BRMT(TUNG)→LAVA、CRMC 压力修正、RIME/DSTW、WTRV、LAVA、THRM/PLUT、BMTL→BRMT 等），随后通用规则：`elements[t].HighTemperatureTransition != NT && ctemph >= HighTemperature` → 高温相变（`ST` 特例走特殊路径）；`LowTemperatureTransition != NT && ctempl <= LowTemperature` → 低温相变（`2520-2765`）；⑦ 相变出口 `part_change_type(i,x,y,t)`（`2792`）与 `transitionOccurred = true`；⑧ 后处理（`2795-2862`）：气体生成的 `pv += 0.50f`、FIRE/PLSM/CFLM 的 `life = rng.between(120,169)`、LAVA `life = int(restrict((temp-700)/7,0,400))`、`PT_LIFE` `temp -= 50`、`bmap_blockairh++`（当非 0x8）、`emap==12` 的墙电触发、`Explosive&2 && pv>2.5` 爆炸 → 压力冲击波、`gravtot > HighPressure/4` / `LowPressure` / 引力转换等。
- **`MovementPhase(i, neighbourhood)`**（`Simulation.cpp:2864-3345`）：入口统一 `PlanMove<true>`（`2876`）并回写 `vx/vy`；`stagnant = flags & FLAG_STAGNANT`，随后清该位（`2888-2889`）；分派：
  - `STKM/STKM2/FIGH`（`2892-2958`）：头部直接 `x += vx; y += vy` 穿过一切，`EDGE_LOOP` 折返并调整腿；越界处死；不查碰撞。
  - `TYPE_ENERGY`（`2959-3101`，含 `PHOT` 的折射/全反射/波长过滤/`FLAG_STAGNANT` 反射、`FLAG_SKIPMOVE`、`PIPE` 传送、玻璃界面 `get_normal_interp` + `GLASS_IOR/GLASS_DISP` 的色散）；`Update` 里已自行处理并 `continue` 的元素不会走到这里；走到这里的是 `Update` 返回 0 的能量粒子（`PHOT` 折射、`PIPE` 传输等，细节见 §4）。
  - `Falldown == 0`（`3102-3127`）：**气体与固体**——用 `do_move(fin)` 尝试，失败则把 `fin` 钳在 ±ISTP 内做镜像反弹尝试（水平/垂直/双向），速度乘 `elements[t].Collision` 弹性系数。
  - 其余（`Falldown == 1` 粉末、`== 2` 液体，`3128-3345`）：`water_equal_test && Falldown==2 && rng.chance(1,200)` 先试 `flood_water(x,y,i)`（整片水位均衡，见 §4）；`do_move(fin)` 失败则依次尝试水平/垂直滑移；当 `Falldown>1 && 垂直重力模式 && vy > |vx|`（`3186`）时做**液体横向铺展**：`rt = (!stagnant || neighbourhood.nt) ? 30 : 10`（若上一帧卡住且周围全是同类，搜索半径降到 10——“30 gives slightly less water lag”），`GEL` 用 `rt = tmp*0.20+5`；沿重力方向 `r` 在 `[clear_x-rt, clear_x+rt]` 扫描可落点，再沿 `ny+r` 竖直扫；成功则移位，失败置 `FLAG_STAGNANT`（`3232`）。非垂直重力模式（自定义重力/0 重力）走 `3236-3345` 的同类逻辑（用 `pGravX/pGravY` 与速度的投影比较，`rt = (!stagnant || nt) ? 30 : 10`），同样失败置 `FLAG_STAGNANT`。

### 1.13 只读/调试接口与重置入口

- **`Simulation::GetSample(int x, int y, Sample &sample)`**（`Editing.cpp:122-160`）：把 `(x,y)` 像素处的 `pmap/photons/bmap/vx/vy/pv/hv` 与粒子 `type/ctype/tmp/temp/life/vx/vy/flags/dcolour` 填进 `Sample`（`Sample.h`），供 `GameController::Update` 悬停信息（`GameController.cpp:933-940`）等。
- **`Simulation::ResetAir()`** 不在 `Simulation` 上，而是 `GameController::ResetAir()`（`GameController.cpp:801-810`）：`sim->air->Clear()` + 对 `GameSave::PressureInTmp3(type)` 的粒子清 `tmp3`（旧存档把压力存 `tmp3` 的兼容）。**`GameModel::ResetAHeat()`**（`GameModel.cpp:1173-1176`）：`sim->air->ClearAirH()`。
- `Simulation::ClearSim()` 对应 `Simulation::clear_sim()`（见 1.9 末）；`GameModel::ClearSimulation`（`GameModel.cpp:1227-1255`）在 clear 后重设选项。
- `Element_EMP_Trigger`、`Element_PPIP_...` 等 `Simulation*` 首参的自由函数在 `AfterSim`/`BeforeSim` 与元素 `Update` 中调用（`Simulation.h` 声明段）。
- `Simulation::Factory()` 返回 `std::make_unique<SimulationImpl>()`（`Simulation.cpp:2257-2260`）；`Simulation` 抽象基类提供只读接口，`SimulationImpl` 持有可变实现（渲染线程的 `const Simulation` 只读切片靠这个层次）。`SimulationImpl::UpdateParticles` 是 `final override`（`Simulation.h:221`）。
