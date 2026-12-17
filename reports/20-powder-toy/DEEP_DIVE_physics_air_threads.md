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
- `UpdateGravityMask()`（`3684-3724`）：从四条边出发的栈式 DFS（只走上下左右 4 邻域）把可达格标 `mask=0xFFFFFFFF`，`WL_GRAV` 格不进入也不扩展，被围住的格子保持 0 → 在 FFT 输入/输出里被 `mask` 置零（`Fft.cpp:107-110, 126-129`）。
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

---

## 2. 空气 / 压力 / 环境热：`Air.h` / `Air.cpp` 全解

### 2.1 双网格与 `Air` 的字段布局

`src/SimulationConfig.h:12-29` 定义了全部网格尺寸：

| 常量 | 值 | 含义 |
|---|---|---|
| `CELL` | 4 | 一个粗格覆盖 4×4 像素 |
| `CELLS` | `Vec2(153, 96)` | 粗格列×行 |
| `XCELLS / YCELLS / NCELL` | 153 / 96 / 14,688 | 粗格数 |
| `RES = CELLS*CELL` | 612×384 | 像素分辨率 |
| `NPART` | 235,008 | 像素数 = 最大粒子槽数 |
| `ISTP` | `CELL/2 = 2` | 高速插值子步像素数 |
| `CFDS` | `4.0f/CELL = 1.0f` | 像素/粗格速度换算系数 |
| `MAX_VELOCITY` | 1e4 | `PlanMove` 速度上限 |
| `AIR_TSTEPP` | 0.3 | 压力时间步（散度→压力） |
| `AIR_TSTEPV` | 0.4 | 速度时间步（梯度→速度） |
| `AIR_VADV` | 0.3 | 远距平流/扩散混合权重 |
| `AIR_VLOSS` | 0.999 | 每步速度衰减（乘性） |
| `AIR_PLOSS` | 0.9999 | 每步压力衰减（乘性） |

**场数组**（`float[YCELLS][XCELLS]`，各 `96*153*4 = 58,752 B`，全部放在 `RenderableSimulation` 基类里以便渲染线程整块拷贝 `[推断：见 §5.2]`）：

| 数组 | 位置 | 语义 |
|---|---|---|
| `vx` / `vy` | `Simulation.h:111-112`（`RenderableSimulation`） | 粗格空气速度（像素/步），`FVX`/`FVY` 风格 |
| `pv` | `Simulation.h:113` | 粗格压力（**任务书所谓“pv 像素表”其实是这张粗格压力场**，见 1.9 与 2.10） |
| `hv` | `Simulation.h:114` | 粗格环境热（开尔文） |
| `fvx` / `fvy` | `Simulation.h:115-116` | 风扇格注入速度（`WL_FAN`） |
| `ovx` / `ovy` / `opv` / `ohv` | `Air.h:20-23` | 双缓冲副本（Jacobi/平滑输出） |
| `bmap` / `emap` | `Simulation.h:107-108` | 粗格墙图 / 墙电激活图（`emap` 每帧递减） |
| `bmap_blockair` / `bmap_blockairh` | `Air.h:24-25` | 粗格空气阻断旗标 / 环境热阻断旗标（`unsigned char`，`14,688 B` 各一） |
| `kernel[9]` | `Air.h:26` | 3×3 平滑核（见 2.2） |

10 个 float 场共约 574 KB；`Air` 自身另有 `ovx/ovy/opv/ohv` 4 个（就是上表的 `ovx..ohv`）——合计约 574 KB。另有引力场 `gravIn.mass`/`gravOut.x/y`（`Vec2` 网格，各约 59 KB×2）与 `gravOut.forceX/forceY`。

**`Air` 参数与默认值**（`Air.h:9-19`，构造 `Air.cpp:553-575`）：`airMode = AIR_ON`、`ambientAirTemp = R_TEMP + 273.15 = 295.15 K`、`edgePressure = 0`、`edgeVelocityX = 0`、`edgeVelocityY = 0`、`vorticityCoeff = 0.1f`、`convectionMode = AIRC_BOUSSINESQ`。注意 `GameSave` 读旧档时 `convectionMode` 在 version<99 默认 `AIRC_LEGACY`，与构造函数默认不同（见 5.9 避坑）。

**`airMode` 5 档**（`Simulation.h` / `Air.cpp:452-472` 与 `Air.cpp:266`）：`AIR_ON`（默认全开）、`AIR_PRESSUREOFF`（输出 `dp=0`）、`AIR_VELOCITYOFF`（`dx=dy=0`）、`AIR_OFF`（三者全 0）、`AIR_NOUPDATE`（`update_air` 整段跳过，不衰减不扩散）。Lua `sim.airMode`（`LuaSimulation.cpp:1233`）。

### 2.2 平滑核 `make_kernel()`（`Air.cpp:8-28`）

`kernel[i+1 + 3*(j+1)] = exp(-2*(i*i+j*j))`（`i,j ∈ {-1,0,1}`），随后整体归一化到和 1：

| 位置 | 原始权重 | 归一化后 |
|---|---|---|
| 中心 (0,0) | `e^0 = 1.0` | `0.61935` |
| 四边 (±1,0)/(0,±1) | `e^-2 = 0.13534` | `0.08382` |
| 四角 (±1,±1) | `e^-4 = 0.01832` | `0.01134` |

原始和 `1 + 4*0.13534 + 4*0.01832 = 1.61460`。该核是**空间低通**（每步把每格与其 8 邻域按上面权重加权平均，权重加起来 1，如果邻格是墙则用本格值替代，见 2.4）。

### 2.3 `update_air()` 五段逐公式（`Air.cpp:260-497`）

整段包在 `if (airMode != AIR_NOUPDATE)`（`266`）。所有循环都作用在**全粗格** `[0, YCELLS) × [0, XCELLS)` 上，但各段对边界格的处理不同。

**段 0：边界 2 圈向环境松弛**（`268-308`）
- 对四列 `x = 0, 1, XCELLS-2, XCELLS-1` 和四行 `y = 0, 1, YCELLS-2, YCELLS-1`：
  - `pv = Mix(edgePressure, pv, 0.8f)`，`Mix(a,b,f) = a + (b-a)*f`（`255-258`）→ 即 `pv ← 0.2*edge + 0.8*pv`，每帧向 `edgePressure` 拉 20%；
  - `vx = Mix(edgeVelocityX, vx, 0.9f)`，`vy = Mix(edgeVelocityY, vy, 0.9f)` → 向边界速度拉 10%。
- 边界 2 圈由 `SetEdgeMode`（`Simulation.cpp:764-798`）管理：`EDGE_VOID`/`EDGE_LOOP` 把最外 1 圈 `bmap` 清 0（开放边界），`EDGE_SOLID` 把最外 1 圈设为 `WL_WALL`（封边）。`update_air` 的边界松弛（2 圈向 `edge*` 拉）与边界墙是两套独立机制：`EDGE_SOLID` 时外圈墙会在段 1 把相邻速度清零并阻断空气，`EDGE_VOID` 时边界压力/速度被每帧拉回 `edgePressure/edgeVelocity`。

**段 1：墙边速度清零**（`310-328`）
- 遍历内区 `j=1..YCELLS-2, i=1..XCELLS-2`：若 `bmap_blockair[j][i]` 非 0 → 把该格 `vx[j][i]`、左右 `vx[j][i±1]`、`vy[j][i]`、上下 `vy[j±1][i]` 全置 0。**墙会“冻结”相邻一格的切向/法向速度**（无滑移边界近似）。

**段 2：散度 → 压力**（`330-341`）
```
dp = vx[y][x-1] - vx[y][x+1] + vy[y-1][x] - vy[y+1][x]   // 中心差分散度（x/y 各自相邻 2 格距离隐含 1）
pv[y][x] = Mix(edgePressure, pv[y][x], AIR_PLOSS)        // 0.9999 衰减 + 向 edgePressure
pv[y][x] += dp * AIR_TSTEPP * 0.5f                       // TSTEPP=0.3, 0.5 来自中心差分 2 格间距
```
遍历 `y=1..YCELLS-2, x=1..XCELLS-2`。注意 `pv[y][x]` 是**原地更新**：每个 `pv` 只读邻居 `vx/vy`，而本段不改 `vx/vy`，所以与遍历顺序无关（Jacobi 性质）。

**段 3：压力梯度 → 速度**（`343-358`）
```
dx = pv[y][x-1] - pv[y][x+1]; dy = pv[y-1][x] - pv[y+1][x]
vx = Mix(edgeVelocityX, vx, AIR_VLOSS) + dx * AIR_TSTEPV * 0.5f   // TSTEPV=0.4
vy = Mix(edgeVelocityY, vy, AIR_VLOSS) + dy * AIR_TSTEPV * 0.5f
if (bmap_blockair[y][x-1] || bmap_blockair[y][x] || bmap_blockair[y][x+1]) vx = 0;
if (bmap_blockair[y-1][x] || bmap_blockair[y][x] || bmap_blockair[y+1][x]) vy = 0;
```
只读 `pv`（本段不改 `pv`），写 `vx/vy` 原地——顺序无关。`AIR_VLOSS=0.999` 每帧削减 0.1% 速度。

**段 4：3×3 核平滑 + 远距平流 + 涡量约束 + 风扇 + 钳制 + airMode**（`360-495`）
对**全图**每个 `(y,x)`（含边界）：
1. 用 `kernel[9]` 加权求和 `dx,dy,dp`：内层 `j,i ∈ {-1,0,1}`，若 `(y+j, x+i)` 在 `(0..YCELLS-1)×(0..XCELLS-1)` 的内区且 `!bmap_blockair[y+j][x+i]` 则取邻格值，否则**用本格值代替**（`362-373`，等价于墙/边界做 Neumann 反射）。
2. **远距平流（"far away"）**（`375-421`）：取源点 `tx = x - dx*advDistanceMult; ty = y - dy*advDistanceMult`（`advDistanceMult = 0.7f`，`Air.cpp:76`）。仅当 `|dx*0.7|>1 或 |dy*0.7|>1` 且源点落在内区 `tx>=2 && tx<XCELLS-2 && ty>=2 && ty<YCELLS-2` 时：沿从 `(x,y)` 到源点的直线以 `max(|dx|,|dy|)` 为主轴、步长 1 格逐步走，**撞墙（`bmap_blockair`）或出界就停在墙前一格**；走满 `stepLimit` 没墙则直接用理论源点。然后若本格不在墙内且 `i = (int)tx` 在 `[2, XCELLS-3)`、`j = (int)ty` 在 `[2, YCELLS-3)` 且小数部分非负：把平滑值 `dx,dy` 按 `1-AIR_VADV` 缩放，再按 `AIR_VADV=0.3` 双线性混合源点四格 `vx/vy`（`(j,i),(j,i+1),(j+1,i),(j+1,i+1)`）：
```
dx ← (1-0.3)*dx + 0.3*[ (1-tx)(1-ty)*vx[j][i] + tx(1-ty)*vx[j][i+1] + (1-tx)ty*vx[j+1][i] + tx*ty*vx[j+1][i+1] ]
```
这相当于“把远处的速度场向前平流/扩散 0.7 格”，减少网格自身色散；对 `dp` **不做**远距平流（`dp` 只保留 3×3 平滑值）。
3. **涡量约束**（`431-443`，仅 `vorticityCoeff > 0 && x∈(1, XCELLS-2) && y∈(1, YCELLS-2)`）：用 `vorticityBmap(sim, y, x)`（`Air.cpp:47-62`）：`w = (dvy/dx - dvx/dy)*0.5`，其中若本格或相邻格被 `bmap_blockair` 标记则该方向导数为 0。计算 `dwx = (|w(y,x+1)| - |w(y,x-1)|)*0.5`、`dwy = (|w(y+1,x)| - |w(y-1,x)|)*0.5`，`norm = hypot(dwx,dwy)`，然后
```
dx +=  vorticityCoeff/5 *  dwy / (norm + 0.001) * w
dy +=  vorticityCoeff/5 * (-dwx) / (norm + 0.001) * w
```
即标准 Fedkiw 涡量约束力，强度 `vorticityCoeff/5`；默认 0.1 → 0.02。`w` 和 `dwx/dwy` 用的是**上一段刚写回 `sim.vx/vy`** 的值（段 3 的输出），而输出写到 `ovx/ovy`，因此这一步是显式/半隐式混合，整段 4 是 Jacobi 式双缓冲。
4. **风扇**：`bmap[y][x] == WL_FAN` 时 `dx += fvx[y][x]; dy += fvy[y][x];`（`445-449`）。风扇速度由玩家用工具设置并存在 `fvx/fvy`（每格常量注入，不随帧衰减）。
5. **钳制**（`451-458`）：`dp, dx, dy` 各钳到 `[MIN_PRESSURE, MAX_PRESSURE]`（±256，见 `Simulation.h` 常量 `MAX_PRESSURE`）。
6. **airMode 开关**（`460-487`）：`AIR_PRESSUREOFF → dp=0`、`AIR_VELOCITYOFF → dx=dy=0`、`AIR_OFF → 全 0`、`AIR_ON/AIR_NOUPDATE` 不变。注意 `AIR_NOUPDATE` 在段 0 入口就整段跳过，根本走不到这里（`266`），所以这里的 `AIR_NOUPDATE` 分支是死代码 `[推断]`。
7. 写 `ovx[y][x] = dx; ovy[y][x] = dy; opv[y][x] = dp;`，循环结束后 `memcpy(vx, ovx), memcpy(vy, ovy), memcpy(pv, opv)`（`490-495`）——**三张图同时整体替换**，避免段 4 内部读到“半新半旧”的邻居。

**数值稳定性**：段 2/3 是无粘的线性化 Euler 方程的标准交错更新（`pv += 0.3*0.5*div(v)`，`v -= 0.4*0.5*grad(p)`）；CFL 条件 `TSTEPP*TSTEPV*(0.5)²*4 = 0.3*0.4*1 = 0.12 < 1`（二维 5 点拉普拉斯最大特征值 4），稳定但会有网格尺度振荡；段 4 的 3×3 平滑与 `AIR_VLOSS/AIR_PLOSS` 提供数值耗散。远距平流系数 0.7 与 `AIR_VADV=0.3` 是手感参数。

### 2.4 `update_airh()` 环境热 / 热对流（`Air.cpp:79-253`）

仅在 `aheat_enable` 且 `willUpdate` 时由 `BeforeSim` 调用（`Simulation.cpp:3736-3737`）。结构比 `update_air` 简单，**没有**双缓冲（最终 `memcpy(hv, ohv, sizeof(hv))` 只换 `hv`）：

1. **边界 2 圈重置为 `ambientAirTemp`**（`84-102`）：`hv[i][0,1,XCELLS-2,XCELLS-1]` 与 `hv[0,1,YCELLS-2,YCELLS-1][i]` 直接赋值（不是 `Mix`，是硬重置）。
2. **全图每格**（`103-251`）：
   - 3×3 核卷积 `dh`（温度）、`dx/vy`（速度）——邻格在 `(0..YCELLS-1)×(0..XCELLS-1)` 内区且 `!(bmap_blockairh[y+j][x+i] & 0x8)` 才取邻值，否则取本格值（`108-124`）。`dx,dy` 只用来估计平流源点。
   - **远距温度平流**（`127-170`）：与 `update_air` 的远距段同构——源点 `(x - dx*0.7, y - dy*0.7)`，条件 `|dx*0.7|>1 || |dy*0.7|>1` 且源点在 `[2, XCELLS-2) × [2, YCELLS-2)`；沿直线步进，遇 `!(in bounds)` 或 `bmap_blockairh & 0x8` 停在前一格；走满则 `tx = x - dx*0.7, ty = y - dy*0.7`。
   - 双线性混合（`171-181`）：若本格 `!(bmap_blockairh[y][x] & 0x8)` 且 `i ∈ [0, XCELLS-1)`、`j ∈ [0, YCELLS-1)`、`tx,ty >= 0`：`dh ← (1-0.3)*dh + 0.3 * 双线性( hv[j..j+1][i..i+1] )`；若四个采样格中任一 `bmap_blockairh & 0x8`，该采样项用 `odh = dh`（平滑值）替代——**墙内不提供热量采样**。
   - 若本格 `bmap_blockairh[y][x] & 0x8`（完全阻断格，如 `WL_WALL/WL_GRAV`）→ `dh = hv[y][x]` 保持原值（`184-186`）。
   - 温度钳制到 `[MIN_TEMP, MAX_TEMP] = [0, 9999]`（`ElementDefs.h:5-6`）。
   - 写 `ohv[y][x] = dh`；`dvx = vx[y][x]; dvy = vy[y][x]`（**对流直接改 `vx/vy` 原地**）。
   - **对流**（仅内区 `x∈[2, XCELLS-2) && y∈[2, YCELLS-2)`，`190-231`）：`GetGravityField(x*CELL, y*CELL, -1.0f, -1.0f, convGravX, convGravY)`：
     - `AIRC_LEGACY`（`195-206`）：`weight = ((hv[y][x]-hv[y][x-1])*convGravX + (hv[y][x]-hv[y-1][x])*convGravY) / 5000.0f`；仅当 `weight > 0` 且上方格 `!(bmap_blockairh[y-1][x]&0x8)` 时 `dvx += weight*convGravX; dvy += weight*convGravY`——**只推“更热的一侧”**，有点旧版 bug 味道的近似。
     - `AIRC_BOUSSINESQ`（`207-229`）：重力场模长 `gravMagn = hypot(gx, gy)`；**若 `gravMagn > 10`，`convGravX /= 0.1f*gravMagn; convGravY /= 0.1f*gravMagn;`**——即把重力向量缩放到模长 10（不是“归一化到 0.1 倍”，主报告 §3.3 的表述需更正；`/ (0.1*mag) * g` 的长度为 `mag/(0.1*mag)=10`）。`weight = (hv[y][x] - ambientAirTemp) / 10000.0f`；**只从上方封顶** `if (weight > 0.01f) weight = 0.01f;`（负值不封底，冷空气下沉由负 weight 实现）；`dvx += weight*convGravX; dvy += weight*convGravY`。
     - `default`：不对流。
   - **速度钳制**到 `[MIN_PRESSURE, MAX_PRESSURE] = [-256, 256]`（`ElementDefs.h:10-11`）后写回 `vx[y][x]=dvx; vy[y][x]=dvy`（`233-240`）——注意这里写的是 `sim.vx/vy` 的**原地**值，不是 `ovx/ovy`；`update_airh` 在 `BeforeSim` 里的次序是 `update_air` 先、`update_airh` 后（`Simulation.cpp:3731-3737`），所以这里的对流增量要到下一帧 `update_air` 才被平滑。
3. `memcpy(hv, ohv, sizeof(hv))`（`252`）——整张温度场一次替换。
- **与 `update_air` 的耦合次序**：`update_air` 先跑（段 0-4 基于旧 `vx/vy/hv`），`update_airh` 后跑（3×3 卷积用的是 `update_air` 刚写回的 `vx/vy`，然后对流又原地改 `vx/vy`）。所以 `update_airh` 的对流增量会在下一帧被 `update_air` 的平滑/粘性/远距平流处理，而不会被本帧的压强投影（`update_air` 段 2/3）消除——这是有意的“浮力注入”路径 `[推断：若改成先 update_airh 再 update_air，热对流会被粘性/压力投影立刻抵消一部分，手感差别大]`。

### 2.5 `Clear` / `ClearAirH` / `Invert` / `ApproximateBlockAirMaps`

- **`Air::Clear()`**（`Air.cpp:64-69`）：把 `pv` 填 `edgePressure`、`vx` 填 `edgeVelocityX`、`vy` 填 `edgeVelocityY`（全图 `std::fill`）。调用者：`GameController::ResetAir()`（`GameController.cpp:801-810`，同时清 `PressureInTmp3` 粒子的 `tmp3`）、`Simulation::clear_sim()`（`Simulation.cpp:1063` 附近）。**不清 `hv`、不清 `bmap_blockair*`、不清 `fvx/fvy`**。
- **`Air::ClearAirH()`**（`Air.cpp:71-74`）：把 `hv` 填 `ambientAirTemp`。调用者：`GameModel::ResetAHeat()`（`GameModel.cpp:1174-1177`）、`clear_sim()`。
- **`Air::Invert()`**（`Air.cpp:499-514`）：全图 `pv = -pv; vx = -vx; vy = -vy`（温度 `hv` 不取反）。入口：键 `I` → `GameController::InvertAirSim()`（`GameController.cpp:295-297`）→ `sim->air->Invert()`；`GameView.cpp:1618` 附近有按键处理。作用：一键把压力/速度反向（“负压/反重力”玩法）。`Clear` 名字的旧符号是任务书里的 `ClearAir`；`Invert` 对应任务书的 `InvertE`。
- **`Air::ApproximateBlockAirMaps(Rect<int> targetBlocks)`**（`Air.cpp:516-551`）：读档/贴图后重建 `bmap_blockair` 与 `bmap_blockairh` 的“近似版”：
  1. 对 `targetBlocks` 中每个粗格按与 `BeforeSim:3777-3780` 相同公式写 `bmap_blockair` 与 `bmap_blockairh`（但注意这里用 `sim.bmap[y][x]==WL_EWALL && !sim.emap[y][x]` 判断）；
  2. 再遍历所有活粒子：`PT_TTAN || PT_RSSS` 的格置 `bmap_blockair=1, bmap_blockairh=0x8`（注释说“真实 TTAN 只在数量足够时阻断，但那样贵，所以先阻断一帧，若不该阻断下一帧自然放开”）；
  3. 对热绝缘体（`IsHeatInsulator(part)`）或 `HeatConduct <= rng()%250` 的粒子，若该格尚未 `&0x8` 则 `bmap_blockairh++`（累加到低 3 位，与运行时 `TransitionPhase` 的 `++` 同逻辑）。
  只在读档/贴图时调，故其“随机近似”只影响第一帧的保温效果。
- **`bmap_blockair` / `bmap_blockairh` 的一生**（汇总）：
  - **每帧 `BeforeSim` 末尾重算**（`Simulation.cpp:3772-3784`，仅 `willUpdate`）：`bmap_blockair = (bmap==WL_WALL || WL_WALLELEC || WL_BLOCKAIR || (WL_EWALL && !emap))`；`bmap_blockairh = (bmap_blockair || bmap==WL_GRAV) ? 0x8 : 0`。所以 `WL_GRAV` 墙会**阻断环境热**但不阻断空气（`bmap_blockair` 不算 `WL_GRAV`）。
  - **粒子步中的写入**：`TransitionPhase` 尾部对每个通过热逻辑的粒子执行 `if (!(bmap_blockairh[y/CELL][x/CELL] & 0x8)) bmap_blockairh[y/CELL][x/CELL]++;`（`Simulation.cpp:2800` 附近）——低 3 位计数 0..7，`++` 从 7→8 恰好在第 4 位进位成 `0x8`，这是一条**位域自锁**：低 3 位累计满 8 就自动变成“完全阻断”的 `0x8`，之后 `&0x8` 视为完全阻断，直到下一帧 `BeforeSim` 重算覆盖。`TTAN/RSSS` 在自身 `Update` 里直接把该格写成 `1/0x8`（`ApproximateBlockAirMaps` 的注释与分支 `Air.cpp:539-548`），同样是为一帧后的空气场准备。
  - **`update_airh` 读 `&0x8`**（完全阻断）决定是否采样/保留；`update_air` 只读 `bmap_blockair`（布尔化，低 3 位非零即视为阻断——注意 `bmap_blockairh` 的 `++` 不影响 `bmap_blockair`）。
  - **一帧延迟**：由于重算发生在 `update_air/update_airh` 之后，粒子本帧写入的 `bmap_blockairh` 只对**下一帧**的空气/环境热生效；而 `BeforeSim` 的重算会把 `TTAN/RSSS` 那帧的写入抹掉，靠下一帧粒子 `Update` 再写——所以 `TTAN/RSSS` 的阻断在 `update_airh` 视角里始终是“上一帧结束时的场”，有 1 帧滞后（`ApproximateBlockAirMaps` 的注释也承认这点）。这是最容易被自研项目抄错的时序。

### 2.6 空气与粒子的耦合点（带行号）

| 耦合 | 位置 | 公式/语义 |
|---|---|---|
| `AirLoss` | `Simulation.cpp:2341-2343` | 粒子每帧把自己所在粗格的 `vx/vy` 乘 `elements[t].AirLoss`（默认 1；<1 时粒子“拖慢空气”） |
| `AirDrag` | 同上 | `vx[cell] += elements[t].AirDrag * parts[i].vx`（默认 `-0.0f*CFDS` 的负零；FIRE `0.04*CFDS`、WATR `0.01*CFDS` 等正值把粒子动量泵给空气）；注意符号：正 `AirDrag` 加速空气，负值给空气减速 |
| `HotAir` | `Simulation.cpp:2345-2354` | 非 GAS/NBLE：`pv[cell] += 4.0f*HotAir`；GAS/NBLE：`if (pv<3.5) pv += 4*HotAir*(3.5-pv)` |
| `Advection` | `Simulation.cpp:2367-2372` | `parts[i].vx += elements[t].Advection * vx[cell] + pGravX`（`vy` 同理）；`Advection` 默认 0，WATR 0.6、WTRV 1.0、FIRE 0.9、SAND 0.4（元素文件为准） |
| `Diffusion` | `Simulation.cpp:2374` | 每轴 `+= Diffusion*(2*rng.uniform01()-1)` |
| `aheat` 交换 | `Simulation.cpp:2451-2461` | `alpha=min(0.04, 0.4*hc)`；见 1.12 |
| 热传导门 | `Simulation.cpp:2446-2447` | `rng.chance(int(HeatConduct*gel_scale), 250)` |
| 压力修正相变 | `Simulation.cpp:2509-2517` | `ctemph/ctempl -= 2.0f*pv[cell]` |
| 绝热体 `PROP_NOAMBHEAT` | 同上 | 不与环境热交换 |
| `bmap_blockair` 墙判定 | `eval_move:1177-1185`、`UpdateParticles:2317-2330`、`PlanMove:2223` | 墙阻挡/处死/`WL_DESTROYALL` 阻挡 |
| `WL_FAN` | `Air.cpp:445-449` | 段 4 `dx += fvx[cell]`（风扇只加在气流上，不直接推粒子） |
| `WL_EWALL` | `BeforeSim:3777`、`UpdateParticles:2326` | `emap==0` 时当 `WL_WALL` 处理并阻断空气；`emap` 由 `set_emap` 置 16、每帧 `--`；`EWALL` 用 `!emap` 判“未激活”，而 `STASIS/DETECT` 用 `emap<8` 判“未激活/可触发”，墙电点燃用 `emap==12` |
| 工具写入 | `simtools`：`AIR`/`WIND`/`VAC`/`HEAT`/`COOL`/`NGRV`/`PGRV`/`AMBM`/`AMBP`/`MIX` | 直接写 `vx/vy/pv/hv/gravIn.mass`，不走物理 |
| `GPMP` | `GPMP.cpp:66` | `sim->gravIn.mass[Vec2{x,y}/CELL] = 0.2f*(temp-273.15)`——**又一处写 `gravIn.mass` 的地方**（主报告 §3.5 只提了读档与 NGRV/PGRV，需补） |

### 2.7 任务书旧符号 → 当前源码对照（`rg` 0 命中已核实）

| 任务书符号 | 现状 | 证据 |
|---|---|---|
| `AIR_CELL` | 不存在；粗格尺寸常量是 `CELL=4`（`SimulationConfig.h:12`） | `rg "AIR_CELL"` 0 命中 |
| `InvertE` | `Air::Invert()`（`Air.cpp:499`），键 `I` → `GameController::InvertAirSim()`（`GameController.cpp:295-297`） | 无 `InvertE` |
| `InsideE` | 不存在；等价概念是 `InCellBounds(x, y)` 宏/函数（`Air.cpp:154, 402`）与 `InBounds` | 无 `InsideE` |
| `ClearAir` | `Air::Clear()`（清 pv/vx/vy 到 edge 值，`Air.cpp:64`）+ `Air::ClearAirH()`（清 hv 到 ambient，`Air.cpp:71`） | 无 `ClearAir` |
| `UpdateAir` | `Air::update_air()`（`Air.cpp:260`），在 `BeforeSim` 第 1 步调用 | 无 `UpdateAir` |
| `UpdateAirTemp` | `Air::update_airh()`（`Air.cpp:79`），`aheat_enable` 时在 `BeforeSim` 第 2 步调用 | 无 `UpdateAirTemp` |
| `AirData` | 不存在这个类型；空气场直接是 `RenderableSimulation` 的成员数组（`Simulation.h:109-116`）+ `Air` 类（`Air.h:7-32`）持有 `ovx/ovy/opv/ohv` 与参数 | 无 `AirData` |
| `gravMass` | `Simulation` 内是 `GravityInput gravIn.mass`（`Simulation.h`，`GravityInput` 在 `Gravity.h`）；`GameSave::gravMass`（`GameSave.h:97`）与 Lua `sim.gravityMass`（`LuaSimulation.cpp:209`）保留旧名 | 见 2.6 |
| `UpdateTick` | 不存在；tick 调度是 `EngineProcess()` + `FrameSchedule`（`PowderToySDL.cpp:423-504`） | 无 `UpdateTick` |

### 2.8 参数表与迁移建议（空气/压力/环境热）

| 参数 | 值 | 可迁移做法 |
|---|---|---|
| 粗格 `CELL=4` | 4×4 像素/格 | 自研若像素分辨率为 400×300 左右，粗格 4 或 8 均可；4 格是手感/性能平衡点，压力波能“挤过”1 像素的洞但读不到精确地形 |
| `AIR_TSTEPP=0.3`、`AIR_TSTEPV=0.4`、`0.5` 因子 | 显式 Euler 时间步 | 保持 `TSTEPP*TSTEPV < 1`；低于 0.3 会更粘，高于 0.5 容易振铃 |
| `AIR_VLOSS=0.999`、`AIR_PLOSS=0.9999` | 指数衰减 | 速度比压力衰减快 10 倍，符合粘性阻尼直觉；若想要“余波”更长可把两者都调到 0.9995 |
| 远距平流 `advDistanceMult=0.7`、`AIR_VADV=0.3` | 0.7 格前瞻、30% 混合 | 这是 TPT 气味/风感的来源；做 WorldBox-like 可省掉远距段，只保留 3×3 核 + 涡量，视觉差异主要在烟/火 |
| 涡量 `vorticityCoeff=0.1` | `coeff/5=0.02` | 想省算力可默认 0（Lua/HUD 可调）；对大尺度火焰/烟才有肉眼增益 |
| 风 fan `fvx/fvy` | 每格常量 | 风扇只在段 4 把 `fvx/fvy` 加到平滑后的 `dx,dy` 上，本帧值随 `memcpy` 写回 `vx/vy`；下一帧段 3 的 `Mix(edgeVelocity, vx, AIR_VLOSS)` 会衰减它（0.999/步），所以风扇效果是“每帧都重新加”，不需要额外维护 |
| 环境热交换 `alpha=min(0.04, 0.4*hc)` | 每帧最多 4% 温差 | 做“测温”而非“精确热容”足够；注意它忽略 16 像素热容，热量总数不守恒 |
| Boussinesq `weight=(hv-ambient)/10000`、上限 0.01、重力模上限 10 | 每帧浮力加速度上限 `0.01*10=0.1` 格/帧² | 重力小（默认 `M_GRAV=0.667`）时几乎不封顶；自研若用 9.8 的“物理重力”必须先归一化 |
| `AIRC_LEGACY` vs `AIRC_BOUSSINESQ` | 默认 Boussinesq | 旧档兼容选 LEGACY；新项目直接抄 Boussinesq |
| `bmap_blockairh` 0x8 位 | 完全阻断 + 低 3 位计数 | 建议自研用两个独立字段（`block_air` bool + `heat_insulation` uint8）代替位复用，少踩 7→8 进位陷阱 |

---

## 3. 元素数据表：`Element` / `SimulationData` / `elements/*.cpp`

### 3.1 构建期生成链与元素编号

- **唯一清单**：`src/simulation/elements/meson.build:1-150` 的 `simulation_elem_names` 数组（196 项，其中第 147 项是 `disabler()` 占位，其余 195 个是真实元素名）。
- **ID 生成规则**（`elements/meson.build:202-212`）：`elem_id` 从 0 递增，**无论是否 `disabler()` 都 +1**；`if not is_disabler(elem_name)` 才加入 `simulation_elem_ids += [[elem_name, elem_id]]` 与源文件列表。所以 `disabler()` 占住 146 号但无代码，下一个 `EMBR` 得 147。
- **头文件生成**：`src/meson.build:208-218` 的 `configure_file` 把 `simulation/ElementNumbers.template.h` 的 `@element_numbers@` 替换成 `X(NAME, id) \` 行，输出 `ElementNumbers.h`；模板只有 `#define ELEMENT_NUMBERS(X)` 一个宏。
- **枚举与注册**：`ElementClasses.h:6-9` 用 `ELEMENT_NUMBERS` 生成 `constexpr int PT_<NAME> = id;`；`Element.h:82-84` 生成 `void Element_<NAME>();` 声明；`ElementClasses.cpp:8-20` 生成 `elements[id].Element_<NAME>();` 调用；每个 `elements/<NAME>.cpp` 定义 `void Element::Element_<NAME>()` 逐字段赋值。
- **关键 ID 表**（从 0 起，按 `simulation_elem_names` 顺序）：`PT_NONE=0, PT_DUST=1, PT_WATR=2, PT_OIL=3, PT_FIRE=4, PT_STNE=5, PT_LAVA=6, PT_GUNP=7, PT_NITR=8, PT_CLNE=9, PT_GAS=10, PT_PLEX=11, PT_GOO=12, PT_ICEI=13, PT_METL=14, PT_SPRK=15, PT_SNOW=16, PT_WOOD=17, PT_NEUT=18, PT_PHOT=31, PT_SAND=44, PT_LIFE=78（旧 GoL 元素）, PT_ELEC=136, PT_EXOT=145, （146 空位）, PT_EMBR=147, PT_WIRE=156, PT_BASE=194, PT_SEED=195`。`PT_NUM = 1 << 9 = 512`（`ElementDefs.h:84`）。
- **旧编号兼容**：`ElementDefs.h:65` 还有 `OLD_PT_WIND = 147`——`EMBR` 恰好占了这个旧编号，故 `GameSave.cpp` 读档时对 `PT_EMBR` 做版本区分/重映射（见 4.11、5.9）。
- **`Identifier` 是字符串**（`Element.cpp:5` 默认 `"DEFAULT_INVALID"`），形如 `"DEFAULT_PT_SAND"`；Lua `element()`、`GameSave` 的 `OPS1` 格式、`LuaElements.cpp:401` 都通过它找 ID（`FindingElement` 等），不是用枚举名。

### 3.2 `Element` 字段全表（声明 `Element.h:20-70`，默认值 `Element.cpp:4-51`）

| 字段 | 类型 | 默认 | 语义 / 消费点 |
|---|---|---|---|
| `Identifier` | `ByteString` | `"DEFAULT_INVALID"` | 脚本/存档用名，`"DEFAULT_PT_XXX"` |
| `Name` | `String` | `""` | 菜单显示名 |
| `Colour` | `RGB` | `0xFF00FF` | 菜单/默认渲染色 |
| `MenuVisible/MenuSection/MenuSort` | int | 0 | 菜单分组（`SC_POWDERS` 等）、排序 |
| `Enabled` | int | 0 | 0 时 `create_part` 拒绝；`Load` 时可能临时 disable |
| `Advection` | float | 0 | 粒子被空气速度带动的比例（`UpdateParticles:2367`） |
| `AirDrag` | float | `-0.0f*CFDS` | 粒子对空气速度的反馈（`2341-2343`） |
| `AirLoss` | float | 1.0 | 粒子对空气速度的衰减（`2341`） |
| `Loss` | float | 1.0 | 粒子自身速度每帧乘数（`2363-2364`，SPNG 可豁免） |
| `Collision` | float | 0.0 | 撞墙/撞粒子反弹时的速度系数（`MovementPhase:3121, 3141, 3229` 等） |
| `Gravity` | float | 0.0 | 元素在 `GRAV_VERTICAL` 模式下的垂直重力（像素/步²，正值向下）；`GetGravityField`（`2085-2122`）按 `gravityMode` 把 `particleGrav` 缩放/旋转为 `pGravX/Y`（垂直时 `pGravY = particleGrav`、径向时 `= particleGrav*(d/d-0.01)`、自定义时乘 `customGravityX/Y`、关闭时 0），再加 `newtonGrav * gravOut.forceX/Y[cell]` |
| `NewtonianGravity` | float | 1.0 | 受 FFT 牛顿引力场的权重（0 时不受引力） |
| `Diffusion` | float | 0.0 | 每帧每轴随机速度 `±Diffusion` |
| `HotAir` | float | `0.0f*CFDS` | 对 `pv` 的加热/加压（`2345-2354`） |
| `Falldown` | int | 0 | 0=不下落/气体固体，1=粉末，2=液体（`MovementPhase` 分派） |
| `Flammable` | int | 0 | 被火点燃概率参数（`FIRE` 的 5×5 邻域：`rng.chance(int(Flammable+pv*10),1000)`）；`LEGACY` 模式也用 |
| `Explosive` | int | 0 | 位掩码：bit1(0x2) 受 `pv>2.5` 爆炸（`TransitionPhase` 后处理）、其它位用于 `BOMB` 等 |
| `Meltable` | int | 0 | 融点档位（0–5 的粗分类，旧语义：`SAND/STNE` = 5）；当前主要热相变走 `HighTemperatureTransition`，`Meltable` 主要给旧/工具逻辑与属性面板看 |
| `Hardness` | int | 30 | 硬度（`DestructibilityScore` 的输入之一；“破坏”类工具/`BOMB` 类元素的判定）；与 `WOOD→SAWD` 无关（那是速度 >5 的撞击特例，`try_move:1211-1217`） |
| `PhotonReflectWavelengths` | uint | `0x3FFFFFFF` | 光子波长掩码（`PHOT` 与表面交互时按位与） |
| `Weight` | int | 50 | 密度/重量（0–100）：`GAS=1`、`FIRE=2`、`WATR=30`、`SAND/STNE=90`、`DUST=85`、`SPRK=100`、`LIFE=100`；用于浮力/换位（轻者上、重者下）与 `flood_water` 水位均衡 |
| `HeatConduct` | uchar | 128 | 热传导率；`rng.chance(HeatConduct, 250)` 作为**参与热逻辑的概率门**（`2446-2447`） |
| `HeatCapacity` | float | 1.0 | 每像素体积热容（`HeatCapacityOf`：EFAULT 默认 1；不允许 0？校验在 `SimulationData::HeatCapacityOf`） |
| `Description` | `String` | `"No description"` | HUD/菜单说明 |
| `Properties` | uint | `TYPE_SOLID` | 状态位+能力位，见 3.3 |
| `CarriesTypeIn` | uint | 0 | 允许用笔刷改 `ctype` 的字段位掩码（如 `1U << FIELD_CTYPE`；`LuaSetProperty`/`CtypeDraw`/`ChangeType` 用） |
| `LowPressure/HighPressure` | float | `IPL=-257` / `IPH=257` | 压力相变阈值（`pv` 单位） |
| `LowTemperature/HighTemperature` | float | `ITL=-1` / `ITH=10000` | 温度相变阈值（开尔文）；`TransitionConstants.h` |
| `*Transition` | int | `NT=-1` | 相变目标元素 ID；`NT` 无、`ST=PT_NUM=512` 特殊（当前元素的特例分支） |
| `Update` | 函数指针 | `nullptr` | 每帧回调，返回非 0 跳过移动（见 1.5） |
| `Graphics` | 函数指针 | `&Element::defaultGraphics` | 渲染回调（填充 `colr/colg/colb/cola/firea/firer/fireg/fireb` 等） |
| `Create` | 函数指针 | `nullptr` | `create_part` 末尾调用（随机初值、变体） |
| `CreateAllowed` | 函数指针 | `nullptr` | `create_part`/`part_change_type` 前调用，false 拒绝 |
| `ChangeType` | 函数指针 | `nullptr` | 类型变更前后（新旧类型各调一次）与 `kill_part`（`to=PT_NONE`）调用 |
| `CtypeDraw` | 函数指针 | `nullptr` | 笔刷 `p==-2` 点在已有粒子上的“画 ctype/v”回调（`create_part:1889-1891`） |
| `IconGenerator` | 函数指针 | `nullptr` | 自定义菜单图标（仅 `NONE.cpp:46`） |
| `DefaultProperties` | `Particle` | 全 0，`temp = R_TEMP+273.15 = 295.15` | 新粒子的模板（`create_part` 整颗拷贝） |

另外 `Element` 还提供 4 个静态工具：`defaultGraphics`、`legacyUpdate`（`Element.cpp:113+`，`legacy_enable` 时的旧热/反应逻辑）、`basicCtypeDraw`、`ctypeDrawVInTmp`、`ctypeDrawVInCtype`（后面三个是给 `CtypeDraw` 复用的默认实现）。

### 3.3 `Properties` 位标志全表（`ElementDefs.h:13-33`）

| 位 | 值 | 名称 | 语义/使用点 |
|---|---|---|---|
| 0 | 0x1 | `TYPE_PART` | 粉末类；`UpdateParticles` 的 `WL_ALLOWPOWDER` 放行；`Falldown=1` 惯例；渲染沙色 |
| 1 | 0x2 | `TYPE_LIQUID` | 液体；`WL_ALLOWLIQUID` 放行；液体热对流；相变沸点压力修正 |
| 2 | 0x4 | `TYPE_SOLID` | 固体；默认值；`EHOLE` 判定中 `TYPE_SOLID` 不放行 |
| 3 | 0x8 | `TYPE_GAS` | 气体（含等离子体）；`WL_ALLOWGAS` 放行；凝结压力修正 |
| 4 | 0x10 | `TYPE_ENERGY` | 能量粒子存 `photons` 表；`WL_ALLOWENERGY` 放行；`eval_move` 能量特例 |
| 0-4 | 0x1F | `STATE_FLAGS` | 上述 5 态掩码；元素通常只取其一（如 `TYPE_LIQUID\|PROP_CONDUCTS\|...`），`STATE_FLAGS` 用于 `Properties & STATE_FLAGS` 归类判断 |
| 5 | 0x20 | `PROP_CONDUCTS` | 可导电（`SPRK` 传导扫描） |
| 6 | 0x40 | `PROP_PHOTPASS` | 光子可穿过（玻璃等，可折射） |
| 7 | 0x80 | `PROP_NEUTPENETRATE` | 中子可穿透 |
| 8 | 0x100 | `PROP_NEUTABSORB` | 吸收中子（否则默认反射） |
| 9 | 0x200 | `PROP_NEUTPASS` | 中子穿过（玻璃等） |
| 10 | 0x400 | `PROP_DEADLY` | 对火柴人致命 |
| 11 | 0x800 | `PROP_HOT_GLOW` | 高温发光（渲染正弦加亮，`Renderer.cpp:363`） |
| 12 | 0x1000 | `PROP_LIFE` | GoL 类型（`PT_LIFE` 等） |
| 13 | 0x2000 | `PROP_RADIOACTIVE` | 放射性 |
| 14 | 0x4000 | `PROP_LIFE_DEC` | `life` 每帧减 1（`RecalcFreeParticles:3399`） |
| 15 | 0x8000 | `PROP_LIFE_KILL` | `life<=0` 时杀死 |
| 16 | 0x10000 | `PROP_LIFE_KILL_DEC` | `life` 递减到 0 时杀死 |
| 17 | 0x20000 | `PROP_SPARKSETTLE` | 允许火花落定（`SPRK` 行为） |
| 18 | 0x40000 | `PROP_NOAMBHEAT` | 不与环境热交换（`2453`） |
| 20 | 0x100000 | `PROP_NOCTYPEDRAW` | 画在其上时不改 `ctype`（BCLN/CLNE） |

**粒子 `flags` 位**（`ElementDefs.h:35-40`）：`FLAG_STAGNANT=0x1`（本帧移动失败，下一帧液体搜索半径 10）、`FLAG_SKIPMOVE=0x2`（跳过一帧移动，仅 PHOT）、`FLAG_MOVABLE=0x8`（旧存档 SPNG 兼容）、`FLAG_PHOTDECO=0x8`（旧存档 PHOT 兼容，与 MOVABLE 同值不同元素）、`FLAG_OLDSTKM=0x8`（旧 STKM 兼容）——**同值复用**说明老存档兼容的取舍。

### 3.4 钩子签名与调用统计（`Element.h:62-70`，`ElementDefs.h:48-62`）

```cpp
int  (*Update)(Simulation *sim, int i, int x, int y, int surround_space, int nt, Parts &parts, PlaneAdapter<...> pmap);
// 返回非0：粒子本帧已处理，跳过后续 legacyUpdate/移动
void (*Graphics)(GRAPHICS_FUNC_ARGS);
void (*Create)(Simulation *sim, int i, int x, int y, int t, int v);
bool (*CreateAllowed)(Simulation *sim, int i, int x, int y, int t);
void (*ChangeType)(Simulation *sim, int i, int x, int y, int from, int to);
bool (*CtypeDraw)(Simulation *sim, int i, int t, int v);
std::unique_ptr<VideoBuffer> (*IconGenerator)(int width, Vec2<int> height);
```
按 `elements/*.cpp` 统计（按 `grep -hE` 统计 `elements/*.cpp` 中的字段赋值）：**Update 145、Graphics 90、Create 26、ChangeType 5、CreateAllowed 5、CtypeDraw 14、IconGenerator 1**（195 个元素文件——其中 NONE 只有 IconGenerator）。`Graphics` 有 3 处显式 `Graphics = nullptr`（`DRAY.cpp`、`DUST.cpp`、`SAWD.cpp`）；`CtypeDraw` 14 个元素用了 `basicCtypeDraw`/`ctypeDrawVInTmp`/`ctypeDrawVInCtype` 之一。
**调用时机**：`Update` 在 `UpdateParticles:2389-2390`；`Graphics` 在 `Renderer::render_parts` 缓存未就绪或每帧时（`Renderer.cpp:347-357`，只读）；`Create`/`CreateAllowed`/`ChangeType`/`CtypeDraw` 见 1.11；`IconGenerator` 在菜单/元素图标生成（`ElementTool`/`Renderer` 的 `gcache` 准备）。

### 3.5 `DefaultProperties` 与 `Create` 的分工

- `DefaultProperties` 是 `Particle`（56B）模板：`create_part:1941` **整颗赋值**，随后只覆盖 `type/x/y`。所以元素文件里写 `DefaultProperties.temp = R_TEMP + 400 + 273.15f`（FIRE）、`DefaultProperties.tmp = ...`（初始私有状态）就决定了所有新粒子的初值。
- 需要**随机**初值的（如 `LIFE` 的 `tmp` 来自 `v`、`SAND` 无、`GUNP` volatile 等）放 `Create` 钩子：`Create` 可以读 `v`（笔刷/Lua 传入）与 `sim->rng`，也可以在此按概率改 `type`（返回前用 `part_change_type` 会触发计数；直接写 `parts[i].type` 可省一次计数但会漂移，参见 1.7）。
- `DefaultProperties` 的 `dcolour` 默认 0（自然色），`pretty_powder` 在 `create_part:1952-1965` 给 `TYPE_PART` 覆写随机沙色 `dcolour`（`(rng.between(0,149)<<24) | rgb`，alpha 通道存的是“装饰强度”0-149）。
- `LIFE.cpp` 的 `Create` 示例（`LIFE.cpp:91-110`）：`v == -1 → 0`；`skipLookup = v & 0x200000`；`v &= 0x1FFFFF`；`parts[i].ctype = v`（`ctype` 存 GoL 规则号）。若 `v < NGOL` 则从 `SimulationData::builtinGol[v]` 取 `colour/colour2/ruleset` 写到 `dcolour/tmp` 并换算规则；`tmp` 在 GoL 里是**第二颜色（RGB 打包）**，`tmp2` 是状态倒计时，`dcolour` 是第一颜色。`Graphics`（`LIFE.cpp:45-89`）据此着色。

### 3.6 `StructProperty` 反射与 Lua/工具栏访问

- **`Element::GetProperties()`**（`Element.cpp:55-111`）：`static DoOnce` 里构造 **38 项** `StructProperty{name, type, offsetof(Element, field)}`：`Name、Colour、Color(别名)、MenuVisible、MenuSort、MenuSection、Enabled、Advection、AirDrag、AirLoss、Loss、Collision、Gravity、NewtonianGravity、Diffusion、HotAir、Falldown、Flammable、Explosive、Meltable、Hardness、PhotonReflectWavelengths、CarriesTypeIn、Weight、Temperature(→DefaultProperties.temp)、HeatConduct、HeatCapacity、Description、State(Removed)、Properties、LowPressure、LowPressureTransition、HighPressure、HighPressureTransition、LowTemperature、LowTemperatureTransition、HighTemperature、HighTemperatureTransition`。类型为 `Integer/Float/UChar/UInteger/String/Colour/TransitionType/Removed` 之一。
- **`Particle::GetProperties()`**（`Particle.cpp:6-24`）：14 项 `type、life、ctype、x、y、vx、vy、temp、flags、tmp、tmp2、tmp3、tmp4、dcolour`；别名表 `GetPropertyAliases`（`26-34`）为 `pavg0→tmp3`、`pavg1→tmp4`、`dcolor→dcolour`；`PossiblyCarriesType`（`36-61`）给出 6 个可能带类型的索引 `FIELD_LIFE/FIELD_CTYPE/FIELD_TMP/FIELD_TMP2/FIELD_TMP3/FIELD_TMP4`（`FIELD_TMP=9、TMP2=10、TMP3=11、TMP4=12`，`Particle.h:29-33`）。
- **访问入口**：Lua `LuaSetProperty`（`LuaScriptInterface.cpp:295-325`）通过 `AccessProperty::Set/Get` 按名字写 offset；`property()`（`LuaElements.cpp:546`）查表；`PropertyTool` 用同一张表；`FindingElement`/`GetElements()` 用于按 Identifier 查 ID。**这层反射让“元素属性表 + 脚本覆盖”无需重新编译**，也是 `GameSave`/OPS 序列化能按名字读写属性（若支持）的基础。
- **`SimulationData`（ExplicitSingleton）**：`elements[512]`（`GetElements()` 的只读数组）、`graphicscache[512]`（`gcache_item[PT_NUM]`，`SimulationData.h:131` + `gcache_item.h:3-16`：每元素缓存 `isready/pixel_mode/cola/colr/colg/colb/firea/firer/fireg/fireb` 十项——缓存的是**最近一次 `Graphics` 回调输出的颜色/模式**，不是位图）、`wtypes` 墙表（19 项）、`msections`（16 个菜单分区）、`can_move[512][512]`、`builtinGol[24]`、`elementGraphicsMx`（`std::shared_mutex`，`SimulationData.h:136-143` 注释：Lua 脚本修改元素图形时用 `unique_lock`，渲染读缓存用 `shared_lock`，见 `GameView.cpp:2155` 与 `SaveRenderer.cpp:22-24`）。辅助方法：`IsHeatInsulator`（`SimulationData.cpp:351-354`：`HeatConduct == 0`，或 `HSWC` 且 `life != 10`，或 `PIPE/PPIP` 且 `tmp` 未带 `PFLAG_CAN_CONDUCT`）、`HeatCapacityOf`（356-362：`PIPE/PPIP` 且 `ctype` 是元素时返回“管+内容物”热容之和，否则 `HeatCapacity`）、`DestructibilityScore`（365-396，0–100 的破坏难度分：能量 10 → 气体 20 → 液体 30 → 粉末 40 → 可燃 50 → 有压力阈值 60 → 有温度阈值 70 → `Hardness>0` 80 → `VIBR/RSSS/HEAC` 90 → 其余 100，`CLNE/PCLN` 直接 100）、`IsElementOrNone`/`IsElement`/`IsWallBlocking`。

### 3.7 Lua 覆盖与 `customCanMove`

- 脚本 API：`element()`（`LuaElements.cpp:401`）新建/修改自定义元素：通过 `SimulationData::CRef()` 拿到单例并直接改 `elements[id]` 的 `Element` 字段（`elements` 成员在 `const` 引用之外由 `SimulationData` 单例本身持有，脚本运行在模拟/主线程，与渲染线程的并发只经 `elementGraphicsMx` 协调 `graphicscache` 失效）。`luaUpdateWrapper`（`LuaScriptInterface.cpp:80-130`）包住 Lua 接管 `Update` 的元素。
- **`luaUpdateWrapper`**（`LuaScriptInterface.cpp:80-130`）：给被脚本接管 `Update` 的元素包一层，支持 `UPDATE_AFTER=0`（在元素原生 Update 后执行）、`UPDATE_REPLACE=1`（完全替换）、`UPDATE_BEFORE=2`（之前执行）（`LuaScriptInterface.h:48-50`）。返回约定与非 Lua 一致（非 0 跳过移动）。
- **`InitCustomCanMove`**（`LuaScriptInterface.cpp:191-204`）：给自定义元素在 `can_move` 矩阵补默认行列（按 `Properties` 状态位），并置 `customCanMove` 的 `0x80` 标记；`InitCanMove` 重跑时不覆盖这些格。`sim.canMove(x,y)`（`LuaSimulation.cpp:1356`）读/写单格。
- 脚本修改图形时通过 `elementGraphicsMx` 的 `unique_lock` 失效 `graphicscache`（避免渲染线程读到半改位图）。

### 3.8 旧符号对照 & 新增元素步骤

| 任务书符号 | 现状 |
|---|---|
| `ElementData` | 不存在；元素定义是 `Element` 结构体数组 `SimulationData::elements[512]`（`GetElements()`） |
| `update_func` 函数指针 | 现名 `Update`（签名 `int(*)(Simulation*, int i, int x, int y, int surround_space, int nt, Parts&, PlaneAdapter&)`，`Element.h:62`）；`legacyUpdate` 是 `Element` 静态旧逻辑 |
| `pcolors`（生成表调色板） | 不存在；每个元素自带 `Element::Colour`；`GameSave.cpp:60-203` 的 `palette` 是旧存档元素 ID 重映射表（不是颜色表） |
| `ptype` | 不存在；`TYP(r)` 宏从 `pmap` 取类型位 |
| `DEFAULT_PT_*` 常量 | 仅作为 `Identifier` 字符串内容存在，枚举是 `PT_<NAME>`（`ElementClasses.h` 生成） |
| `Properties/STATE_FLAGS` 等 | 保留原名（`ElementDefs.h:13-33`） |

**新增一个元素的完整步骤**（按本仓机制）：
1. 在 `simulation_elem_names` 里追加名字（**只能追加在末尾**，否则所有旧编号与存档、`OPS1`/Lua 元素 ID 全错位；本仓唯一允许的占位是既有的 `disabler()`，新增不应插队）。若要与旧存档/旧 MOD 编号对齐，可在列表末尾加 `disabler()` 占位。
2. 新建 `elements/XXX.cpp`，实现 `void Element::Element_XXX()`：设 `Identifier="DEFAULT_PT_XXX"`、`Name`、`Colour`、`MenuVisible/Section/Sort`、`Enabled=1`、物理参数（`Falldown/Gravity/Loss/Collision/AirDrag/AirLoss/Weight`）、`DefaultProperties.*`、`HeatConduct/HeatCapacity`、`Properties`（必须包含一个状态位 `TYPE_*`，否则 `TYPE_SOLID` 默认）、四阈值+转换、可选钩子函数（`Update/Graphics/Create/...`）。
3. 若需要新行为：`Update` 里读 `parts[i]`/`pmap` 并 `return` 非 0 跳过移动；用 `part_change_type`/`create_part`/`kill_part` 改世界；调用 `sim->rng`（**用同一 `RNG`** 才能复现）。
4. 若需要自定义 `can_move`：在 `SimulationData.cpp` 的 `init_can_move` 里加特例（或让 Lua 脚本通过 `sim.canMove` 覆盖）；若需要**导电/光子/中子**，在 `Properties` 加 `PROP_CONDUCTS/PROP_PHOTPASS/PROP_NEUTPASS` 并在 `SPRK.cpp`/`PHOT`/`try_move` 里查对应位。
5. 若元素有相变，就在 `LP/LT/HP/HT` 四组阈值与目标里填；若需要**压力修正沸点**，目标须是 `TYPE_GAS`/`TYPE_LIQUID` 且 `Transition != ST`。
6. 若涉及 `ctype` 绘制，设 `CarriesTypeIn` 与 `CtypeDraw = &Element::basicCtypeDraw`（或自写）；若涉及笔刷变体 `v`，在 `Create` 里消费 `v`。
7. 需要在 `GameSave` 旧档兼容/重映射？在 `GameSave.cpp` 的 OPS1/palette 与 `GameSave::PressureInTmp3` 里按需登记。
8. 若要进菜单：`MenuSection` 取 `SimulationData::msections` 的 16 个分区之一（`LoadMenus`，`SimulationData.cpp:76-97`：Walls、Electronics、Powered Materials、Sensors、Force、Explosives、Gases、Liquids、Powders、Solids、Radioactive、Special、Game Of Life、Tools、Favorites、Decoration tools，对应常量在 `ElementCommon.h`）；`MenuVisible=1`。
9. **避坑**：不要直接写 `parts[i].type`（计数漂移，见 1.7）；不要改 `sim.vx/vy/pv/hv` 后又期望本帧空气物理立刻响应（空气在本帧开头已更新完）；不要把新元素插到列表中间；新 `Update` 中递归调用 `create_part` 要防槽耗尽/递归深度；新元素 `Enabled=0` 时 `create_part` 直接拒绝；`DefaultProperties` 没设 `temp` 时是 22°C（295.15K），不是 0。

---

## 4. 热传导、相变与反应网

### 4.1 `TransitionPhase` 的公式表与热力学取舍

| 步骤 | 公式 | 备注/取舍 |
|---|---|---|
| 液体热对流 | `offset = clamp(round(x + gx), x-1, x+1)`（`gx = GetGravityField(x,y,-2,-2)`） | 同类型邻格且本粒子更热 → 交换 `temp`；GEL 需 `gel_scale = tmp*2.55 > 1 + rng.between(0,254)` 才参与（`2422-2443`） |
| 热传导概率门 | `rng.chance(int(HeatConduct * gel_scale), 250)` | `HeatConduct` 0–255：128 时约 51% 帧参与；`HeatConduct==0` 的绝缘体（`IsHeatInsulator`）恒不参与；GEL 的 `tmp` 会放大/缩小此门 |
| 环境热交换 | `dtemp = hv - temp`；`hc = HeatCapacityOf(p)`；`alpha = min(0.04, 0.4*hc)`；`temp += alpha*dtemp/hc`；`hv -= alpha*dtemp` | `alpha/hc <= 0.4 < 1` 保证不越过平衡；`PROP_NOAMBHEAT` 跳过；源码注释承认忽略 16 像素空气热容（`2451-2461`） |
| 8 邻域等温 | `pt = Σ(temp_k * hc_k) / Σ hc_k`（k 含自身与可导热邻居） | 所有参与粒子 `temp = pt`，**总内能 = pt * Σhc 与原来 Σ(temp*hc) 相等**——等一下，其实这一步是**守恒的**：因为 `Σ hc_k * pt = Σ hc_k*temp_k`，前提是 `pt` 未被 `restrict_flt` 钳制（`2494` 有 `restrict_flt(..., MIN_TEMP, MAX_TEMP)`，极端温度时才会不守恒）；真正“非守恒”的是**上文 `aheat` 交换直接忽略空气热容**、以及**只对通过 `rng.chance` 门的粒子做这一步**（其余粒子本帧不参与，邻居可能参与并把它的温度拉向平均）`[推断]`。更准确地说：等温化对“参与集合”守恒，但参与集合是随机抽样且不保证包含邻居的邻居，宏观上不等价于守恒热传导 |
| 跳过导热的配对 | `ISOLATOR`、FILT↔BRAY/BIZR/BIZRG/PHOT、ELEC↔DEUT、HSWC(tmp=1)↔FILT | `2470-2477` |
| 压力修正阈值 | `ctemph = pt - 2*pv`（液体→气体 或 LNTG/SLTW）；`ctempl = pt - 2*pv`（气体→液体 或 WTRV） | 判定条件分别是 `ctemph >= HighTemperature`（沸腾）与 `ctempl <= LowTemperature`（凝结）。`pv>0` 时两者都被减 `2*pv`：`ctemph` 降低而 `HighTemperature` 不变 → 更难满足 → **高压升高沸点**；`ctempl` 降低而 `LowTemperature` 不变 → 更易满足 → **高压升高凝结温度（露点）**。两者方向一致；`pv<0`（低压/真空）则反向：更易沸腾、更低温度就凝结。`[推断：在 22°C 水沸点这段公式给出的偏移是线性的 2K/压力单位]` |
| 高温相变 | `HighTemperatureTransition != NT && ctemph >= HighTemperature` | `Transition == ST` 走元素特例；否则 `t = transition`；出口 `part_change_type` |
| 低温相变 | `LowTemperatureTransition != NT && ctempl <= LowTemperature` | 同上 |
| 压力/重力相变 | `pv > HighPressure` 或 `pv < LowPressure && gravtot <= LowPressure/4` 或 `gravtot > HighPressure/4`（`gravtot = |gravOut.forceX|+|gravOut.forceY|`，用**上一帧 FFT 引力输出**） | 若 `Transition == ST` 且 `t==BMTL`：`pv>2.5 → BRMT`，`pv>1.0 && tmp==1 → BRMT`；`gravtot>0.625 → BRMT`，`>0.25 && tmp==1 → BRMT`（`2812-2841`） |
| 相变出口 | `if (part_change_type(i,x,y,t)) return true;` | `part_change_type` 返回 true 表示“新类型被拒并杀死了粒子”，此时直接返回 `true`；`t==PT_BRMT` 时清空 `ctype/tmp/tmp2/tmp3/tmp4`（防止 PIPE→BRMT 继承 ctype）；`t==PT_FIRE` 时 `life = rng.between(120,169)` |

**`ST` 特例表（从源码分支归纳，`2520-2765`）**：
- `ICEI/SNOW`：`ctype` 非法时补 `PT_WATR`；低温 `LiquidNitrogen` 效应等分支。
- `SLTW`：低温 `1/4 → SALT`、否则 `WTRV`（`2557-2560`）。
- `BRMT`：`ctype==TUNG` 且 `ctemph >= TUNG.HighTemperature` → `LAVA`（先 `parts[i].type = PT_TUNG` 保留材质）；无 `ctype` 时 `ctemph >= BRMT.HighTemperature` → `LAVA`。
- `CRMC`：`pres = max((pv[y][x] + pv[y±2/CELL] + pv[x±2/CELL]) * 2, 0)`，`ctemph < pres + HighTemperature` 时 `s=0`（压力抑制熔化）。
- `RIME`：低温→`DSTW`/`SNOW` 等；`WTRV`：低温→`RIME/DSTW`（`LowTemperatureTransition` 为 `ST`）；高温且 `ctype==FIRE` 时 `temp -= temp/1000`（`2700` 附近）。
- `LAVA`：按 `ctype` 决定冷却产物（`ROCK/GOLD/` 等），`life` 与 `temp` 同步（`life = int(restrict((temp-700)/7, 0, 400))`）。
- `THRM/PLUT`：1/500 概率 `→ LAVA(BMTL)` 并 `pv += 50`（`THRM` 于 `2790` 左右）。
- 通用 `Liquid→Gas` 生成时 `pv[cell] += 0.50f`（体积膨胀产生压力，`2800` 附近）；`FIRE/PLSM/CFLM` 存活时 `life = rng.between(120,169)`。

**后处理**：
- `bmap_blockairh`：若 `!(bmap_blockairh[y/CELL][x/CELL] & 0x8)` 则 `++`（低 3 位累加，见 2.5 的位域自锁）。
- 墙电触发（`Simulation.cpp:2755-2784`）：按粒子像素坐标换算所在粗格（`nx = x/CELL`，若 `x%CELL >= CELL/2` 进位；`ny` 同理），若 `emap[nx][ny] == 12 && !parts[i].life && bmap[ny][nx] != WL_STASIS` → `part_change_type(i,x,y,PT_SPRK); parts[i].life = 4; parts[i].ctype = t`（非 SPRK 粒子被“墙电”点燃）；若 `t == SPRK` 且该格墙属于 `WL_DETECT/EWALL/ALLOWLIQUID/WALLELEC/ALLOWALLELEC/EHOLE` → `set_emap(nx,ny)`（自己导电时激活周围墙）。
- 基础爆炸：`(Explosive & 2) && pv > 2.5f` → `life = rng.between(180,259)`、`temp = FIRE.DefaultProperties.temp + Flammable/2`、`t = PT_FIRE`、`part_change_type`、`pv += 0.25f*CFDS`（`2779-2786`）。

**热力学取舍小结**：这套系统是“**统计性热扩散**”而非保能量求解器——传导有 `HeatConduct/250` 的概率门、等温化只看 8 邻域、忽略空气热容、压力-温度耦合只通过单一 `-2*pv` 线性项，且相变可以凭空生成/消灭热量（`DefaultProperties.temp` 写死新粒子温度）。迁移到自研时，若需要“热量守恒/可解释”，应改成**通量式**（`q = k*(T_a - T_b)`，各自 `-= / +=`）并显式处理空气热容；若只要“好玩、稳定、便宜”，TPT 这套 50 行的组合基本可以直接搬。

### 4.2 核心元素交互速查（源码数字）

| 元素 | `Properties` | `Advection/AirDrag/AirLoss/Loss/Collision/Gravity/HeatConduct/HeatCap/Weight` | 关键 `Update` 行为（概率与条件） |
|---|---|---|---|
| `FIRE` | `TYPE_GAS\|PROP_LIFE_DEC\|PROP_LIFE_KILL` | 0.9 / 0.04*CFDS / 0.97 / 0.20 / 0.0 / -0.1 / 88 / 1 / 2；`DefaultProperties.temp = R_TEMP+400+273.15` | `Element_FIRE_update`（`FIRE.cpp:56`）：5×5 邻域，对 `Flammable>0` 的邻居 `rng.chance(int(Flammable + pv*10), 1000)` 点燃 → `life = rng.between(180,259)`、`temp = FIRE.default + Flammable/2`、`part_change_type(PT_FIRE)`（`313` 行）；`life<=1` 时 `FIRE→SMKE`（`temp<625`）或 `FIRE+O2+H2→WTRV(FIRE)`；`PLSM` 在 `Element_FIRE_update` 里同样处理 |
| `LAVA` | `TYPE_LIQUID\|PROP_LIFE_DEC` | 0.3 / 0.02 / 0.95 / 0.80 / 0 / 0.15 / **60** / 1 / 45（`Hardness=2`）；`temp = R_TEMP+1500+273.15` | `Update = &Element_FIRE_update`（`LAVA.cpp:50`，与 FIRE 共用，因此也会点燃相邻可燃物）；`ctype` 变体：`ROCK` 压力分档变质（`pres≥25` 且 1/12500：≤50→`BRMT/CNCT`，≤75→`GOLD/QRTZ`，≤100 且 `temp≥5000`→`TTAN/IRON`，else→`URAN/NONE/TUNG`；`pres≤-9 → STNE`）；`GOLD` 且 `pres<-200` 1/20000→`PTNM`；`pres≥30` 生成 `ROCK`；`LowTemperature = MAX_TEMP, LowTemperatureTransition = ST` → 所有冷却凝固都走 `TransitionPhase` 的 LAVA 特例，`life = rng.between(240,359)` 且随温度刷新（`LAVA.cpp:75`） |
| `WATR` | `TYPE_LIQUID\|PROP_CONDUCTS\|PROP_LIFE_DEC\|PROP_NEUTPASS\|PROP_PHOTPASS` | 0.6 / 0.01 / 0.98 / 0.95 / 0 / 0.1 / **29** / 1 / 30；`temp = R_TEMP-2+273.15`；`LowTemperature 273.15→ICEI`、`HighTemperature 373→WTRV` | 3×3 邻域（`WATR.cpp:49-100`）：`SALT` 1/50→`SLTW`（且 1/3 把 `SALT` 也变 `SLTW`）；`RBDM/LRBD` 1/100 且（`legacy_enable` 或 `temp>273.15+12`）→ 自身变 `FIRE`（`life=4, ctype=WATR`，`RBDM` 不灭）；遇非 `ctype=WATR` 的 `FIRE` 直接杀死火；1/30 自身也被蒸发杀死；`SLTW` 1/2000→`SLTW`（稀释）；`ROCK` 侵蚀（`WATR` 速度 ≥0.5 且 1/1000）→ `SAND`(1/3)/`STNE`(2/3) |
| `WTRV` | `TYPE_GAS`（无 `PROP_LIFE_DEC`；`CarriesTypeIn = 1 << FIELD_CTYPE`） | 1.0 / 0.01 / 0.99 / 0.30 / -0.1 / -0.1 / 48 / 1 / 1；`Diffusion 0.75`、`HotAir 0.0003`；`temp = R_TEMP+100+273.15`；`LowTemperature 371, LowTemperatureTransition = ST`（走 `RIME/DSTW` 特例） | `temp > 1273` 且 `ctype==FIRE` 时 `temp -= temp/1000`（缓慢放热）；`RBDM` 1/100 反应；低温凝结由 `TransitionPhase` 的 WTRV `ST` 分支按 `temp`/`pv` 选择 `RIME` 或 `DSTW`（`WTRV.cpp:45+` 的 update 只做少量高温/特殊交互） |
| `GAS` | `TYPE_GAS\|PROP_NEUTPASS` | 1.0 / 0.01 / 0.99 / 0.30 / -0.1 / 0 / 42 / 1 / 1（`Diffusion=0.75`）；`HotAir = 0.001f*CFDS`、`Flammable = 600`、`temp = R_TEMP+2+273.15` | `HighPressure = 6 → PT_OIL`、`HighTemperature = 573 → PT_FIRE`（`GAS.cpp:37-42`）；`UpdateParticles:2345-2350` 对 GAS/NBLE 的 `pv<3.5` 特判注入 |
| `DUST` | `TYPE_PART` | 0.7 / 0.02 / 0.96 / 0.80 / 0 / 0.1 / **70** / 1 / 85；`Falldown=1`、`Flammable=10`、`Hardness=30`、`Graphics=nullptr` | 无 `Update` 钩子（纯粉末，靠 `Falldown=1` 移动 + `TransitionPhase` 热/压相变；`Flammable=10` 让它可被火点燃）；`Graphics=nullptr` 走默认渲染 |
| `LIFE` | `TYPE_SOLID\|PROP_LIFE` | 0 / 0 / 0.90 / 0 / 0 / 0 / **40** / 1 / 100；`Falldown=0`、`temp = 9000`、`MenuVisible=0` | 无 `Update`（由 `BeforeSim` 门控的 `SimulateGoL` 负责）；`Create` 把 `v`（规则号/自定义 ruleset）写入 `ctype` 并按 `builtinGol` 填 `dcolour/tmp`；`Graphics` 按 `ctype`（规则号或位编码 ruleset）着色，多状态按 `tmp2` 插值 |
| `SPRK` | `TYPE_SOLID\|PROP_LIFE_DEC` | 0 / 0 / 0.90 / 0.00 / 0 / 0 / **251** / 1 / 100；`CarriesTypeIn = 1U << FIELD_CTYPE` | `Element_FIRE_update` 先跑（`SPRK.cpp:61`——**SPRK 也能点燃可燃物**），再 `update`：`life<=0` 时按 `ctype` 恢复原元素——非法 `ctype` 兜底为 `PT_METL`，`life` 重置为 4，`WATR→64`、`SLTW→54`、`SWCH→14`、`RSST` 直接 `kill_part`；`ctype` 为 `WATR/SLTW/PSCN/NSCN/ETRD/INWR` 时把 `temp` 重置回 `R_TEMP+273.15`（`SPRK.cpp:63-89`）。传导过程：5×5 邻域找 `PROP_CONDUCTS` 接收者 `tryConduct()`（`sender/receiver` 规则，约 `293-360`；`PSCN/NSCN` 按温度 373K 分好坏，`ETRD` 用 `parts_avg(...,PT_INSL)` 跨绝缘体并 `CreateLine` 放电），`QRTZ` 受 `pv>8` 影响；SPRK 自身每步 `temp += rng.between(-4,15)` 当 `temp<3595`（`193-194`，自发热）；对 `WATR` 等还有 `temp=473` 的煮沸（`244, 272`）。 |

**`try_move` 里的内建反应**（不依赖元素 `Update`，在移动碰撞时结算，见 1.11）：`PHOT` 撞 `GLOW/FILT/C5/BMTL`；`NEUT` 撞 `WATER` 减速/`NEUT` 撞 `NEUT`/`PROP_NEUTPENETRATE`、`ELEC`/`PROT` 湮灭；`ELEC` 撞 `PROP_CONDUCTS` 转 `SPRK`；`VOID` 吞噬一切（`ctype` 过滤）；`BHOL` 吞粒子 `tmp++/life--`；`WHOL` 吐出；`DEUT` 聚变；`VIBR` 振动；`CNCT` 导线连接；`PCLN/CLNE` 写 `ctype` 等。**具体概率/数值请看 `Simulation.cpp:1190-1500`，迁移时建议只抄“能量粒子穿透/反应表”这一层，把元素专属反应迁到元素脚本** `[推断]`。

### 4.3 双轨热模拟：`legacy_enable`

- `legacy_enable=true` 时：`TransitionPhase` 整体跳过（`2419`），`UpdateParticles:2395-2396` 调 `Element::legacyUpdate(this, i, x, y, surround_space, nt, parts, pmap)`（`Element.cpp:113+`）——一套集中的 `switch (t)` 旧热/反应逻辑（`WTRV`/`LAVA`/`FIRE`/`WATR` 等约 250 行），不使用 `pv/hv`；同时各元素自己的 `Update` 里若有 `if (legacy_enable)` 分支也会走旧路（例如 `FIRE.cpp` 的 `updateLegacy` 被 `Update` 开头按 `legacy_enable` 分派）。`legacy_enable` 存档保存、可在 Lua/prefs 切换。自研项目不要双轨——直接选一套并做好版本迁移。

### 4.4 Wall 与 `wall_type`：19 种墙全表（`SimulationData.cpp:50-74`，`WallType.h:8-17`）

`wall_type` 字段：`RGB colour`、`RGB eglow`（`emap` 激活时叠加的火光色）、`int drawstyle`、`textureGen` 函数指针、`String name/descs`、`ByteString identifier`（`"DEFAULT_WL_XXX"`）。

| ID | 常量 | 菜单名 / identifier | 粒子阻挡规则（`IsWallBlocking`/`UpdateParticles`） | 空气/环境热（`bmap_blockair*`） | 其它 |
|---|---|---|---|---|---|
| 0 | `WL_ERASE` | ERASE / `DEFAULT_WL_ERASE` | 不阻挡；画墙时擦除 | 否 | 工具墙 |
| 1 | `WL_WALLELEC` | CONDUCTIVE WALL / `DEFAULT_WL_CNDTW` | 阻挡一切 | `blockair=1, blockairh=0x8` | 导电墙 |
| 2 | `WL_EWALL` | EWALL / `DEFAULT_WL_EWALL` | `emap==0` 时阻挡一切；`emap>0` 放行 | `emap==0` 时 `blockair=1` | 电激活则透明；`emap` 倒计时 `16→0` |
| 3 | `WL_DETECT` | DETECTOR / `DEFAULT_WL_DTECT` | 阻挡 `TYPE_SOLID`（`1092`）；粒子进入时 `emap<8 → set_emap` | 否 | 生成电信号 |
| 4 | `WL_STREAM` | STREAMLINE / `DEFAULT_WL_STRM` | 不阻挡粒子 | 否 | 渲染流线，`MovementPhase` 液体扫描把 `WL_STREAM` 当可通过（`3222` 附近） |
| 5 | `WL_FAN` | FAN / `DEFAULT_WL_FAN` | 不阻挡粒子 | 否 | `update_air` 段 4 加 `fvx/fvy` |
| 6 | `WL_ALLOWLIQUID` | LIQUID WALL / `DEFAULT_WL_LIQD` | 仅 `TYPE_LIQUID` 可入；其它在 `UpdateParticles:2321` 处死 | 否 | 描述为 “Conductive.”，`SPRK` 激活时 `set_emap` 会把该格计入（`2781`） |
| 7 | `WL_DESTROYALL` | ABSORB WALL / `DEFAULT_WL_ABSRB` | 阻挡并**吸收/销毁**粒子（`UpdateParticles:2320` 处死；`PlanMove:2223` 阻挡） | 否 | 空气可过 |
| 8 | `WL_WALL` | WALL / `DEFAULT_WL_WALL` | 阻挡一切（`IsWallBlocking:1087`） | `blockair=1, blockairh=0x8` | |
| 9 | `WL_ALLOWAIR` | AIRONLY WALL / `DEFAULT_WL_AIR` | 仅…空气本不是粒子；`UpdateParticles:2319` 对任何粒子都在此处死、`IsWallBlocking` 阻挡一切 | 否（名字反直觉：**墙本身不阻断空气**） | |
| 10 | `WL_ALLOWPOWDER` | POWDER WALL / `DEFAULT_WL_POWDR` | 仅 `TYPE_PART` 可入，其它处死 | 否 | |
| 11 | `WL_ALLOWALLELEC` | CONDUCTOR / `DEFAULT_WL_CNDTR` | 放行一切粒子（`IsWallBlocking` 不列它） | 否 | 导电并激活邻墙（`2782`） |
| 12 | `WL_EHOLE` | EHOLE / `DEFAULT_WL_EHOLE` | 未通电（`!emap`）时：非固体粒子可**进入**（`eval_move:1184` 返回 2），但进入后**不能离开**（`try_move:1463-1464` 若本格是未通电 EHOLE 且目标不是 → 返回 0）——即“单向吸收陷阱”；通电（`emap>0`）后放行，粒子可离开。`PlanMove` 用 `closedEholeStart` 在穿越“通电/未通电 EHOLE 边界”时停下（`2180, 2224`） | 否 | 可堆叠到 1500 个才触发黑洞（`CheckStacking:3634-3641`）；激活时 `SPRK` 调 `set_emap`（`2781`） |
| 13 | `WL_ALLOWGAS` | GAS WALL / `DEFAULT_WL_GAS` | 仅 `TYPE_GAS` 可入 | 否 | |
| 14 | `WL_GRAV` | GRAVITY WALL / `DEFAULT_WL_GRVTY` | 不阻挡粒子 | `blockair=0, blockairh=0x8`（**阻断环境热但不阻空气**） | FFT 引力屏蔽罩：`UpdateGravityMask` 标 `mask`，框内 `gravOut` 置零 |
| 15 | `WL_ALLOWENERGY` | ENERGY WALL / `DEFAULT_WL_ENRGY` | 仅 `TYPE_ENERGY` 可入（`STKM/STKM2/FIGH` 也不可，`1082`） | 否 | |
| 16 | `WL_BLOCKAIR` | AIRBLOCK WALL / `DEFAULT_WL_NOAIR` | 放行粒子（`IsWallBlocking` 不列它） | `blockair=1, blockairh=0x8` | 只挡空气不挡粒子 |
| 17 | `WL_ERASEALL` | ERASEALL / `DEFAULT_WL_ERASEA` | 擦除墙、粒子与 signs | 否 | 工具墙 |
| 18 | `WL_STASIS` | STASIS WALL / `DEFAULT_WL_STASIS` | 不阻挡；`bmap==WL_STASIS && emap<8` → 粒子 `continue` **整帧冻结**（`Simulation.cpp:2335-2337`）；`RecalcFreeParticles` 对它也不减 `life`；`TransitionPhase` 的墙电点燃跳过它 | 否（`blockair` 公式不含） | 通电（`emap>=8`）后解冻 |

**`emap` 与 `set_emap`（`Simulation.cpp:927-990`）**：`set_emap(x,y)` 是**扫描线填充 + 递归**：先沿 `x` 向左右扩展同一行的可激活动连通段（`is_wire_off` 判定），把整段 `emap[y][x] = 16`；再向上/下相邻行递归寻找“端点是墙”的线段（支持 2 格宽的导线路径与上下拐角），把电信号的“已通电墙”区域按 45° 扩张填满。`emap` 每帧 `--`（下限 0），故**激活持续 16 帧**；`emap==12` 时 `TransitionPhase` 会点燃站在上面的非 SPRK 粒子（见 4.1）——即墙从被激活到能点燃粒子的延迟是 4 帧 `[推断：16→12`。`UpdateParticles:2338` 的 `WL_DETECT && emap<8` 触发新一次 `set_emap`。
**`UpdateGravityMask`（`Simulation.cpp:3684-3724`）**：从四边把可达格 `mask=0xFFFFFFFF`（BFS/队列）；遇 `WL_GRAV` 不扩（框内格子保持 0）→ `Fft.cpp:107-110, 126-129` 在 input/output 中把 `mask==0` 的格乘 0，实现“引力墙内无引力”。只有 `gravWallChanged` 为真（画/擦 `WL_GRAV` 时置位）才在 `BeforeSim` 重跑。
**`O_WL_*` 旧编号**（`SimulationData.h:18-35`）：`O_WL_WALLELEC=122, O_WL_EWALL=123, O_WL_DETECT=124, O_WL_STREAM=125, O_WL_FAN=127, O_WL_ALLOWLIQUID=128, O_WL_DESTROYALL=129, O_WL_ERASE=130, O_WL_WALL=131, O_WL_ALLOWAIR=132, O_WL_ALLOWSOLID=133, O_WL_ALLOWALLELEC=134, O_WL_EHOLE=135, O_WL_ALLOWGAS=140, O_WL_GRAV=142, O_WL_ALLOWENERGY=145, O_WL_FANHELPER=255`；`GameSave` 读旧档时把旧墙 ID 映射到新的 `WL_*`。

### 4.5 热/墙迁移建议与避坑

1. **热传导“概率门 + 等温化”**：迁移时保留 `rng.chance(HeatConduct, 250)` 的门控（把“传导率”变成“参与频率”），单步成本 O(8)；若要严格守恒改通量式并维护热容。
2. **压力修正相变的符号**：`ctemph/ctempl -= 2*pv` 同时作用，别忘了只对“产物是气体/液体的液体/气体”生效（`2509-2517` 的 `IsElementOrNone` 条件）。
3. **空气场更新顺序**：新加的“压力/温度交互”若写在元素 `Update` 或 `TransitionPhase`，其对 `pv/hv` 的写要等到下一帧 `update_air/update_airh` 才被物理扩散（`BeforeSim` 先空气后粒子），设计“即燃即爆”时要意识到 1 帧延迟。
4. **墙表用数据驱动**：`wall_type` 数组 + `IsWallBlocking`/`UpdateParticles` 两处硬编码分支（`WL_ALLOW*` 按 `Properties` 位判定、`WL_WALL/WALLELEC/ALLOWAIR/DESTROYALL` 无条件处死）。新墙类型要同时改这两处 + `bmap_blockair*` 公式 + `eval_move` 的 `WL_EHOLE` 特例。
5. **`emap` 是 8 位计时器**：既用于“激活持续 16 帧”、又用于 `emap<8`（STASIS/DETECT/EWALL 的“未激活”）与 `emap==12`（墙电点燃）三套语义；`set_emap` 的扫描线算法假定“墙是线性/矩形连通”，异形墙会漏填。
6. **`Option`**：`WL_ALLOWAIR` 名字表示“允许空气”但 `UpdateParticles` 对所有粒子处死——它其实是“空气墙”（只让空气过），`WL_BLOCKAIR` 才是“砖墙只挡空气”。两个名字极易搞反。
7. **`WL_GRAV` 与 `bmap_blockairh`**：引力墙不挡空气却挡环境热，`BeforeSim` 的 `bmap_blockairh = (blockair || WL_GRAV) ? 0x8 : 0` 是唯一来源。

---

## 5. 并发、渲染、性能与“GPU 计算尝试”

### 5.1 线程全景表

| 线程 | 入口/文件 | 职责 | 与模拟线程的同步 |
|---|---|---|---|
| 主线程（GUI + 模拟 + 输入） | `PowderToy.cpp` `MainLoop` → `PowderToySDL.cpp:423-504` `EngineProcess` | 事件泵、`Tick`（UI 工具）、`SimTick`（BeforeSim/UpdateParticles/AfterSim）、`Draw`（当渲染线程不可用时的同步渲染 + 拷贝到屏幕） | 唯一可以写 `sim` 的线程 |
| `rendererThread` | `GameView.cpp:2735-2837`；4 状态 `rendererThreadAbsent/Running/Paused/Stopping` | 后台把 `rendererThreadSim` 渲染成 `RendererFrame`（629×384×4≈966KB） | 主线程持 `rendererThreadMx` 与条件变量 `rendererThreadCv`；`DispatchRendererThread()` 每帧 `*rendererThreadSim = *sim`（`RenderableSimulation::operator=`，深拷贝字段 + `parts.active×56B`）；渲染线程 `ThreadedRenderingAllowed()` 三条件：`threadedRendering && !paused && !HaveSimGraphicsEventHandlers()` |
| `GravityImpl::thr` | `Fft.cpp:186-207` 构造/循环；`Exchange` `209-241` | 后台 FFT 求解牛顿引力（`gravIn.mass` → 卷积 → 力场） | `stateMx/stateCv`：`Exchange` 里 `Wait()` 上一轮完成 → `swap` 输出 → `memcmp` 比较 `mass/mask`，与上次相同则跳过重算 → `std::swap(gravIn.mass, fftGravity->gravIn.mass)` → `Dispatch()`；**因此粒子看到的 `gravOut` 是上一帧提交的质量的求解结果（延迟 1 帧）**；首次 `Init()` 是同步等待，源码 `TODO: hide the wait somehow`（`Fft.cpp:213-219`） |
| `Task::Start()` | `src/tasks/Task.cpp:15` | detached 线程：缩略图/文件 IO 等一次性任务 | 无共享模拟状态（`[推断]`：只读取文件、写独立结果对象） |
| libcurl worker | `src/client/http/requestmanager/Libcurl.cpp:145,193` | 网络下载 | 回调队列投递到主线程 |

**确认没有的并发机制**：`THREADED` 宏、`SimThread`、`simThr` 在 `src/` 命中 0；`UpdateParticles` 的分段参数只被 `debug_nextToUpdate`（暂停/慢放/调试）使用（1.3）；`getCoordStackSingleton()` 用 `thread_local` 保护，注释 “Future-proofing in case Simulation is later multithreaded”（`Simulation.cpp:512-517`）——说明“并行粒子模拟”在 v100.1.402 只是未来设想，**从未实现**。所有粒子/元素 `Update` 回调里**可以随意假设单线程**（静态局部变量、全局 `elementGraphicsMx` 只在 Lua 改图形时加锁）。

### 5.2 渲染线程协议（`GameView.cpp:2168-2200, 2735-2837`）

- **每帧主线程**：`OnDraw()` 读 `c->ThreadedRenderingAllowed()`（`2172`）：允许 → `StartRendererThread()`（若 absent 则 `make_unique<RenderableSimulation>()` + `make_unique<RendererFrame>()` 并建线程；若 paused 则改 Running）、`WaitForRendererThread()`、`*rendererThreadResult = ren->GetVideo()`（把渲染器的 `video` 换到主线程可读帧）、`DispatchRendererThread()`（把新 `sim` 快照交给渲染线程后立刻返回）。不允许 → `PauseRendererThread()` 并同步 `RenderSimulation(*sim, true)`（`2188`）。
- **`DispatchRendererThread()`**：加锁，等渲染线程上一轮结束（若正在跑则等 condition），`*rendererThreadSim = *sim;`（`RenderableSimulation` 子对象拷贝：`vx/vy/pv/hv` 4×58,752≈235KB、`bmap/emap` 2×14,688≈29.4KB、`pmap/photons` 2×940,032≈1.88MB、`parts` 的 `active×56B`（满池 13.2MB）、`gravIn/Out`、`fighters/signs/player` 等，合计**约 2.4MB 固定 + 13MB 最坏**），并设 `rendererThreadSim->useLuaCallbacks = false`（渲染线程里绝不回调 Lua，避免跨线程 Lua 状态）；随后 notify 渲染线程。
- **为什么每帧全量拷贝而不是加锁读**：让渲染线程看到的是一致快照，主线程在 `SimTick` 里改 `sim` 不会撕裂渲染（尤其是 `pmap` 与 `parts` 的对应关系、`emap` 等）；代价是每帧一次约 2.4MB+ 的 `memcpy`（60fps 约 150MB/s，可接受）`[推断]`。
- **渲染线程状态机**：`Absent`（未建）→ `Running`（循环等待 dispatch → 渲染 → 等待下一次）→ `Paused`（保留线程但不渲染）→ `Stopping`（析构时置位、notify、`join()`）。`RenderSimulation(*rendererThreadSim, false)` 的第二个参数 false 表示不再分配/不跑 Lua 回调。
- **`elementGraphicsMx`**：`std::shared_mutex`（`SimulationData.h:136-143`）；渲染读 `graphicscache` 时持 `shared_lock`（`SaveRenderer.cpp:22-24` 的 `SaveRenderer` 路径、`GameView.cpp:2155` 的 Lua 改元素图形持 `unique_lock`）。`render_parts` 在 `makeReady && sim->useLuaCallbacks` 时才写缓存（`Renderer.cpp:347-357`），渲染线程 `useLuaCallbacks=false` 故**只读** `graphicscache`，首次未就绪的位图由主线程同步渲染或用 `Graphics` 回调现场算 `[推断]`。

### 5.3 渲染管线（`Renderer.cpp`）

`Renderer::RenderSimulation(const Simulation *sim, bool update) `（`Renderer.cpp:24-48`）顺序固定：

1. `draw_grav`（引力场可视化，按 `displayGrav`）；
2. `DrawWalls`（`1135-1388`：墙图 `bmap` + 墙纹理 `wtypes[].textureGen`，`emap` 激活用 `eglow` 叠加）；
3. `render_parts`（`242-970`，主体）：
   - `update` 为真时遍历粒子（`i < parts.active`）：若 `graphicscache[t].isready` 直接用缓存位图；否则调 `elements[t].Graphics`（带 `GraphicsFuncContext`：`colr/colg/colb/cola/firer/fireg/fireb/firea/firea2/firea3`），把渲染结果按 `p_mode`（`PMODE_*`：`PMODE_NONE/FLAME/PHOT/...`）、`FIRE_*`、`EFFECT_*` 位掩码写进 `graphicscache`（`Renderer.cpp:347-357`，需 `makeReady && sim->useLuaCallbacks`）；`PROP_HOT_GLOW` 粒子按 `temp` 做正弦加亮（`363`）；
   - 像素绘制：按粒子 `type` 和 `dcolour`（装饰色，alpha 0-149）叠加到 `video`；带 `drawing_budget = 1,000,000`（`255`）的像素预算，超预算降级（跳过部分粒子防卡帧）；
   - 同时把每个粒子的“火焰贡献”累加到 `fire_r/fire_g/fire_b[YCELLS][XCELLS]`（`923-955`），供第 4 步扩散。
4. `render_fire`（`~971-1050`）：对 `fire_r/g/b` 做一次 3×3 扩散 `r = (r*8 + Σ8邻)/16`，再 `max(0, r-4)` 衰减；再用预计算的 `fire_alpha` 12×12 高斯核（`prepare_alpha`，`1623-1648`，带 `TODO: implement size`）把火光以加法混合画到 `video` 上。
5. `draw_air`（`1051-1133`）：5 种空气显示模式（压力/速度/涡量/环境热/无）下的伪彩色场。
6. `draw_other`（`DISPLAY_PERS` 的持久化粒子、`render_parts` 中 `parts.active` 之外的“装饰”）、`draw_grav_zones`（引力区）、`DrawSigns`、`DISPLAY_WARP` 的引力透镜（`gravlensing`）。
- **帧缓冲**：`RendererFrame`（`RendererFrame.h:6-8`）= `PlaneAdapter` over `WINDOW.X * RES.Y = 629*384 = 241,536` 个 `pixel`（4B）= **966,144 B ≈ 966KB**（宽 629 含 17 像素工具栏，高 384 只含模拟区；`WINDOW = RES + Vec2(BARSIZE=17, MENUSIZE=40)` 是整窗 629×424，`SDLSetScreen` 用逻辑尺寸 `WINDOWW×WINDOWH` 的流式纹理，菜单区由界面另画 `[推断]`）；`persistentVideo`、`warpVideo` 同量级，三张常驻。
- **`RenderView`（`src/gui/render/RenderView.cpp`）**：不是渲染核心，而是“渲染/显示设置”窗口（显示模式、空气模式、渲染线程开关等）；`OnDraw` 里 `PauseRendererThread()` 后同步渲染预览到小窗（与 `Renderer` 共用 `PopulateTables`）。
- **`ApproximateAccumulation`**（`Renderer.cpp:50-58`）：对 `vx/vy` 场的“粗化显示”做 15 次采样/模糊（仅显示用）；`PopulateTables`（`1650-1713`）：预计算 `fire_alpha`、显示用颜色 LUT 等。

**GPU**：全仓**没有** OpenCL/CUDA/Vulkan compute/GLSL 着色器/GPU 粒子计算。唯一与 GL 相关的代码是 `SDLClose`（`PowderToySDL.cpp:158-171`）在窗口带 `SDL_WINDOW_OPENGL` 标志时做的 NVIDIA-460/EGL 退出规避，而本版本 `SDL_CreateWindow` 只传 `FULLSCREEN/RESIZABLE` 标志（`PowderToySDL.cpp:238-251`），故该分支是历史遗留 `[推断]`。渲染是纯 CPU 软件光栅 + `SDL_CreateTexture(SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, WINDOWW, WINDOWH)` + `SDL_UpdateTexture` + `SDL_RenderCopy` + `SDL_RenderPresent`（`PowderToySDL.cpp:107-115, 277-283`）；`SDL_RenderSetIntegerScale`/`SDL_HINT_RENDER_SCALE_QUALITY` 决定缩放插值（`257, 260`）。FFT 用 FFTW3（CPU），重力线程是唯一的“重计算异步化”尝试。

### 5.4 编译器/平台优化与性能技巧

- **构建基础**（`meson.build`）：C++20、`cpp_rtti=false`、`b_ndebug=true`；`x86_sse` 选项（`auto` → 按构建机 CPU 取 SSE2..AVX512）生成 `-msse2/-msse3/-mssse3/-msse4.1/-msse4.2/-mavx/-mavx2/-mavx512f...` 或 MSVC `/arch:SSE2/AVX/AVX2/AVX512`（`meson.build:147-171, 325-340`）。
- **优化选项**（`meson.build:260-305`）：GCC/Clang release `-ftree-vectorize -funsafe-math-optimizations -ffast-math -fomit-frame-pointer`；MSVC `/Oy- /fp:fast /GS` 链接 `/OPT:REF /OPT:ICF`；可选 `-flto=thin`（GCC）与 MSVC `/GL /LTCG`（LTO 选项）。
- **`X86KillDenormals`**（`meson.build:16` `x86_kill_denormals = is_x86 and x86_sse_level != 0`；`X86KillDenormals.cpp:5-9`：`_MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON); _MM_SET_DENORMALS_ZERO_MODE(_MM_DENORMALS_ZERO_ON);`，在 `PowderToy.cpp:530-533` 调用）——**关闭 denormal 慢路径**，对大量趋近 0 的速度/压力场至关重要（`AIR_VLOSS=0.999` 会让速度长时间处于极小区间）。
- **无手写 SIMD intrinsics**：只有 `immintrin.h` 用于上条的特权指令；其余全靠 `-ftree-vectorize` 自动向量化。`-ffast-math` 下 `std::isnan(mv)`（`PlanMove:2154`）理论上可能被优化掉 `[推断：实际 GCC/Clang 对 `isnan` 仍保留检查，但这是可移植性隐患]`。
- **缓存/预算**：
  - `graphicscache[512]`（按元素类型缓存渲染位图）避免每帧调 `Graphics` 回调；
  - `can_move[512][512]` 查表 O(1) 判碰撞；
  - `elementCount` 门控避免绝大多数系统全图扫描（1.7）；
  - 概率门（`rng.chance(1,10)` 叠堆检查、`rng.chance(1,200)` 水位均衡、`rng.chance(HeatConduct,250)` 热传导、`rng.chance(1,10)` 液面等）把 O(N) 稀有事件摊到多帧；
  - `drawing_budget=1e6` 控制单帧绘制上限；
  - 每帧 `RecalcFreeParticles` 的 2.82MB `memset`（`pmap/pmap_count/photons`）是最大固定开销之一——因此 `pmap` 只存 32 位打包值、`pmap_count` 用 `unsigned`、只对 `TYPE_ENERGY` 单独维护 `photons`；
  - `flood_water`/`flood_prop`/`FloodParts` 每次调用堆分配约 235KB 的 `bitmap`（`Simulation.cpp` 的相关函数里 `new uint8_t[NPART]`），是液体大量流动时的 GC/分配抖动源 `[推断]`；
  - **`portalp[101][8][80]`**（`Simulation.h`，`Particle[CHANNELS][8][80]`）≈ `101*8*80*56B ≈ 3.62MB` 常驻，只被 `PRTI/PRTO` 传送门用；
  - **`gol[YRES][XRES][5]`** 的 `uint32_t` 数组 ≈ `384*612*5*4 ≈ 4.70MB` 常驻，只被 `SimulateGoL` 用；
  - `FrameTime` 插桩：RAII `Span` 6 处（`Simulation.cpp:3349, 3732`、`GameModel.cpp:1698, 1725, 1736`、`GameController.cpp:932`），`frameTime->frame` 做 0.05 指数滑动平均（EMA），HUD 显示（`GameView.cpp:2636-2647`），需 `DEBUG_FRAMETIME` flag；`DEBUG_*` 模块定义在 `GameController.h:17-25`。
- **确定性与复现**：`Simulation::Save` 存 `rngState`（`Simulation.cpp:346-347`）；`ensureDeterminism` 时强制写压力/环境热；`Snapshot::Hash` 用 FNV-1a（`Snapshot.cpp:3-45`）；`SnapshotDelta` 用 Hunk/Diff，`ParticleUint32Count=14`（`SnapshotDelta.cpp:71-72`）；`RNG` 是单一全局序列（`src/common/tpt-rand.h`）。**任何并行化都会破坏“单 RNG 顺序决定世界”的确定性**，这是项目选择全单线程粒子步的根本约束 `[推断]`。
- **性能估算**（`[推断]`，未实测）：满池 235,008 粒子时每帧粒子循环至少 `235008 × ~20 次内存访问` ≈ 几 ms 级别（现代 CPU 4-8 核单线程）；空气 153×96=14,688 格 × 约 9 邻居 × 5 段 ≈ 百万次浮点运算/帧，是 FFT 之外第二大固定开销；渲染 612×384 像素叠加 + 火焰模糊也在这个量级。TPT 能在 2010 年代的笔记本上 60fps，靠的是**粗格 4/4、概率门、`elementCount` 门控、图形缓存**四件套，而不是多线程或 SIMD。

### 5.5 对 WorldBox-like 自研的性能建议

1. 先照搬 1.5 的“单线程顺序循环 + 活跃前缀 + 侵入式空闲链表”，把并行留到“字段只读、单元格独立”的空气/热扩散层（TPT 的 FFT 线程范式）。
2. 粗格 `CELL=4` 的空气/压力/温度网格与像素级粒子网格分离——这是 TPT 性能与手感的核心；不要让每个像素都跑压力/热扩散。
3. 给渲染做**只读快照 + 后台线程**（`RenderableSimulation` 风格的纯 POD 子结构 + 每帧一次 memcpy），比加锁读主状态简单且无撕裂；代价是拷贝带宽，需测。
4. 编译器侧：`-ffast-math`、自动向量化、`-flto`/`/GL`、`X86KillDenormals` 这类“零代码改动”收益先拿；手写 SIMD 放到 profile 后再考虑。
5. 用“**概率门 + 帧间隔轮询**”代替“全图每帧扫”（`elementCount` + `currentTick%180`），并保持全局 RNG 单序列以换存档复现/快照比对能力。

---

## 6. 字段表汇总、可迁移算法与避坑清单

### 6.1 关键数据结构字段表（汇总，便于施工查表）

**`Particle`（`Particle.h:15-30`，14×4B = 56B）**

| 字段 | 类型 | 语义 |
|---|---|---|
| `type` | `int` | 元素 ID（`PT_*`）；0=空槽 |
| `life` | `int` | 寿命/倒计时；空槽时复用为 `pfree` 链表 next；SPRK 存剩余传导步数 |
| `ctype` | `int` | “内容物类型”：SPRK 记录被激活元素、PIPE 记录内容、PHOT 存波长掩码、CLNE 记录复制类型、LAVA 记录材质 |
| `tmp` | `int` | 元素私有：LIFE 存第二颜色（RGB 打包）；GEL 存缩放参数；INVIS 存耐压；VOID/BHOL 存过滤位；其余各异 |
| `tmp2` | `int` | 元素私有：LIFE 状态倒计时、其他 |
| `tmp3` | `int` | 元素私有；旧存档压力曾放这里（`GameSave::PressureInTmp3`）；别名 `pavg0`（`Particle.cpp:29-30`），`tmp4` 别名 `pavg1` |
| `tmp4` | `int` | 元素私有（部分元素） |
| `x, y` | `float` | 像素坐标（亚像素，`int(x+0.5f)` 取格） |
| `vx, vy` | `float` | 像素/帧速度 |
| `temp` | `float` | 粒子温度（开尔文，默认 `R_TEMP+273.15=295.15`；封顶 `MAX_TEMP=9999`、下限 `MIN_TEMP=0`） |
| `flags` | `uint32_t` | `FLAG_*`（STAGNANT/SKIPMOVE/MOVABLE/PHOTDECO/OLDSTKM） |
| `dcolour` | `uint32_t` | 装饰色（低 24 位 RGB + 高 8 位 alpha 0-149）；`FLAG_PHOTDECO` 等旧兼容 |

**`Neighbourhood`（`Simulation.cpp:28-35`）**：`unsigned r[8]; unsigned surround_space; unsigned nt; float pGravX, pGravY;`（`r[8]` 是 `pmap` 原始 int 值）。
**`PlanMoveResult`（`Simulation.cpp:2139` 返回类型）**：`fin_x, fin_y, clear_x, clear_y; fin_xf, fin_yf, clear_xf, clear_yf; vx, vy`。
**`wall_type`（`WallType.h:8-17`）**：见 4.4。
**`gcache_item`（`gcache_item.h:3-16`）**：`int isready, pixel_mode, cola, colr, colg, colb, firea, firer, fireg, fireb;`——`SimulationData::graphicscache[512]` 每元素一份，缓存最近一次 `Graphics` 回调的输出（颜色、alpha、火焰色、`pixel_mode`），`Renderer.cpp:347-357` 只写不读位图；绘制时 `render_parts` 用缓存的颜色直接刷像素。
**`Simulation` 字段**：见 1.1 与 1.4；`Snapshot` 字段（`Snapshot.h`）：`Air` 动态部分、BlockMap、ElecMap、BlockAir、BlockAirH、Fan、Particles、Portal、Wireless、players、fighters、Grav、FrameCount、RngState；`SnapshotDelta`：Hunk/Diff（`ParticleUint32Count=14`）；`GameSave` 字段（`GameSave.h:61-150`）：版本、`pauseCount`、`frameCount`、`hasPressure/hasAmbientHeat`、`particles`、`signs`、`blockMap/fanVel/pressure/velocity/ambientHeat/blockAir/blockAirh`、`gravity`、`gravMass`（旧字段）、`hasRngState`、`EnsureDeterminism` 等；`playerst`/`fighterst`：`legs[4]/legsp[4]/accs[4]`、`elem`、`pcomm`、`dcolour` 等。
**`GravityInput/Output`（`GravityData.h:9-31`）**：`GravityPlane<T> = PlaneAdapter<std::vector<T>, CELLS.X, CELLS.Y>`；`GravityInput { GravityPlane<float> mass; GravityPlane<uint32_t> mask; }`（`mass` 初值 0，`mask` 初值 `0xFFFFFFFF`）；`GravityOutput { GravityPlane<float> forceX, forceY; }`（初值 0）。`Fft.cpp` 另有输入填充缓冲 `massBig`（2× 尺寸）与输出缓冲。

### 6.2 可迁移到 WorldBox-like 元素/网格物理的算法与参数（清单）

1. **双网格**：像素粒子 + `CELL=4` 粗格空气/热/墙（2.1）。自研若世界更大（如 1024×1024 像素），粗格 4×4 时 65k 格，仍可 60fps 单线程 `[推断]`。
2. **五段式空气求解**（2.3）：边界 2 圈松弛（`Mix` 0.8/0.9）→ 墙边清零 → 散度→压力（`*0.3*0.5`、`AIR_PLOSS=0.9999`）→ 梯度→速度（`*0.4*0.5`、`AIR_VLOSS=0.999`）→ 3×3 核（中心 0.619/边 0.084/角 0.011）平滑 + 远距平流（0.7 格、0.3 混合）+ 涡量（`coeff/5`）+ 风扇 + `±256` 钳制 + 双缓冲。**参数可直接抄**；若嫌贵可去掉远距平流和涡量。
3. **`bmap_blockair` / `bmap_blockairh`**：两种阻断旗标分离（空气 vs 环境热），每帧在粒子步之前按墙重算，粒子可写但只影响下一帧（2.5 的一帧延迟）。
4. **温度/相变**（4.1）：`HeatConduct/250` 概率门、`aheat` 交换 `alpha=min(0.04, 0.4*hc)`、8 邻域热容加权等温、压力修正阈值 `-2*pv`、四阈值+转换表、`ST` 特例钩子。**参数**：`R_TEMP=22°C`（295.15K）、`IPL=-257/IPH=257/ITL=-1/ITH=10000`。
5. **速度/重力**：`Loss` 乘性衰减、`Advection*vx + pGrav`、`Diffusion` 随机扰动、`Collision` 反弹系数、`Falldown` 0/1/2 三态分派的移动策略、`FLAG_STAGNANT` 停滞检测（`rt 30→10`）、`ISTP=2` 子步 `PlanMove`、`can_move[512][512]` 4 值碰撞矩阵。
6. **元素数据表 + 钩子**（3.2-3.5）：一张扁平属性表 + `Update/Graphics/Create/CreateAllowed/ChangeType/CtypeDraw/IconGenerator` 函数指针；`Properties` 位标志；`DefaultProperties` 模板；`CarriesTypeIn`。可直接映射到数据驱动 ECS/资源表。
7. **粒子池**（1.2）：定长数组 + `life` 复用空闲链表 + `active` 活前缀 + `Flatten`；渲染线程 `operator=` 只拷 `active`。
8. **pmap 打包**（1.8）：`(id<<9)|type`，能量粒子单列 `photons`，`pmap_count` 叠堆计数，每帧 `RecalcFreeParticles` 重建（2.82MB memset，可用 dirty 列表优化）。
9. **墙表**（4.4）：`wall_type` 数据数组 + `bmap/emap` 8 位计时器 + 扫描线 `set_emap`；新墙只需加一行并改 `IsWallBlocking`/`bmap_blockair*` 两处判定。
10. **GoL 位打包**（1.9）：`gol[Y][X][5]` 5 槽位打包多规则/多状态一代更新（`NGOL=24`），可迁移为“多规则生命游戏/元胞层”的零分配批量求解器。
11. **异步 FFT 引力**（5.1）：输入/输出双缓冲 + `swap` + `memcmp` 跳过未变 + 延迟一帧；若自研只做局部重力（向下 `Gravity` 常量），可直接放弃牛顿引力场，只留 `GetGravityField` 的 `Gravity` 分量与自定义重力模式 `GRAV_VERTICAL/CUSTOM_*`。
12. **确定性序列化**：`RNG` 单序列 + 存档存 `rngState` + `Snapshot::Hash`（FNV-1a）+ `SnapshotDelta` 差分（`ParticleUint32Count=14`）——对做“存档复现/联机同步/回放”很有参考价值。
13. **渲染**：只读快照 + 后台线程 + 软件光栅 + `graphicscache` + `drawing_budget` + 火焰 3×3 扩散/12×12 高斯；自研用 GPU 的话可只保留“逐元素 `Graphics` 回调 → 位图缓存”这层。

### 6.3 取舍对照（至少 2 条）

| 取舍 | TPT 的选择 | 代价 | 反面选择 |
|---|---|---|---|
| 顺序确定性 vs 粒子并行 | **全单线程顺序扫描**，用随机方向/概率门/停滞检测抵消偏置；只把 FFT 与渲染丢到后台（1.6, 5.1） | 无法利用多核跑粒子；结果依赖 `rng` 消费顺序与槽位顺序（改元素更新顺序会改手感/存档） | 分块并行 + 局部确定（每块独立 RNG）——速度快但边界交换复杂、结果不可复现 |
| 概率门 vs 精确物理 | 热传导用 `rng.chance(HeatConduct,250)`、叠堆 `1/10` 检查、水位 `1/200`；等温化非严格守恒、忽略空气热容（4.1） | 不守恒、不可解释、极端温度/压力下漂移 | 通量式热传导 + 显式 CFL 求解——可解释但慢、参数敏感、易发散 |
| 硬编码反应网 vs 数据化 | `try_move` 与 `TransitionPhase` 里大量 `if (t == PT_...)` 硬编码（4.2，约 400 行）；新元素想加反应要改 `Simulation.cpp` | 耦合重、新增元素难、`ST` 特例与特判散落多处 | 反应表/脚本驱动（TPT 自己也在用 Lua `element()` 覆盖缓解但不彻底） |
| 双轨 `legacy_enable` vs 版本迁移 | 保留旧热模拟第二套代码路径（4.3：`Element::legacyUpdate` + 元素内 `updateLegacy`） | 两套逻辑都要维护、行为不一致 | 只保留新逻辑 + 存档迁移脚本 |
| 位域复用 vs 独立字段 | `ElementDefs.h:35-40` 中 `FLAG_MOVABLE/PHOTDECO/OLDSTKM` 同值 0x8 按元素类型解释；`bmap_blockairh` 低 3 位计数 + 0x8 完全阻断（2.5） | 省内存（`unsigned char` 图）但可读性差、7→8 会自锁 | 独立 bool/uint8 字段——多 1-2 字节/格，但无隐式语义 |
| 软件光栅 vs GPU | 纯 CPU `SDL_UpdateTexture(STREAMING)`，无 GPU compute（5.3） | CPU 绘制 60fps 上限、与模拟争抢核心 | GPU 纹理/计算着色器——性能上限高但移植/兼容性成本高（TPT 面向 XP/低端机） |

### 6.4 避坑清单（每条带锚点）

1. **直接写 `parts[i].type` 会账目漂移**：`TransitionPhase` 的 BRMT→TUNG 分支（`Simulation.cpp:2563-2574`）先写 `type = PT_TUNG` 再 `part_change_type(LAVA)`（`2792`），导致 `elementCount[BRMT]` 不减、`elementCount[TUNG]` 多减；靠 180 帧重数（`3755-3757`）兜底。新代码一律用 `part_change_type`（它会计数并调 `CreateAllowed/ChangeType`、搬 `pmap↔photons`）。
2. **`part_change_type` 返回 `true` 不是成功，而是“粒子被杀了”**（目标 `Enabled==0` 或 `PT_NONE` 时 `kill_part` 后 `return true`，`Simulation.cpp:1800-1804`；注释在 `2857-2860` 明确指出这个语义反转，调用者须据此 `return true`）。`create_part` 返回 `-1` 才是失败。
3. **`part_change_type` 不重置 `life/ctype/tmp/temp/flags/vx/vy`**（`1822-1834`）；`create_part` 则整颗覆盖 `DefaultProperties`（`1941`）。从 A 变 B 后沿用 A 的 `life` 是常见 bug 源；SPRK 必须手动设 `life/ctype`（如 `2774-2775` 的 `life=4, ctype=t`）。
4. **`kill_part` 用 `if … else if` 清两张表**（`1767-1773`）：先看 `pmap` 再 `photons`；且要求 `ID == i`。若粒子类型/位置不一致就会留“幽灵条目”，所以 `move` 也在新格写表前清旧格（`1543-1554`）。
5. **`move` 会自己判离屏处死**（`1558-1561`），而 `PlanMove`/`do_move` 的 `EDGE_LOOP` 折返坐标要与 `move` 的边界一致（`[CELL, XRES-CELL)`）；不一致会导致边缘粒子一帧消失。
6. **`eval_move` 对 `pmap` 里过期的 type 有防御**（`1111-1113` 用 `parts[ID(r)].type` 覆盖），但 `can_move` 索引仍用 `TYP(r)`——若不在 `move/part_change_type` 里维护 `pmap`，`can_move` 会查到旧类型。`pmap` 每帧由 `RecalcFreeParticles` 全量重建（`3347`），所以最多错 1 帧 `[推断]`。
7. **`bmap_blockairh` 的 0x8 位与低 3 位复用**（2.5）：`BeforeSim` 每帧重算只给 0 或 0x8；粒子 `Update` 的 `++` 会把 7 推成 8（自锁为“完全阻断”）；`update_airh` 用 `&0x8` 判定、`ApproximateBlockAirMaps` 也用它。自研请拆成 bool + uint8。
8. **空气先于粒子更新**（`BeforeSim:3729-3737`）：粒子 `Update`/`TransitionPhase` 写 `vx/vy/pv/hv` 只影响下一帧；`TransitionPhase` 的 `pv += 0.50f`、`explosive` 的 `pv += 0.25*CFDS` 都是给下一帧空气“憋压”。反过来 `HotAir` 是每帧在粒子循环开头对 `pv` 直接加（`2345-2354`），本帧就被 `update_air` 之后的其他粒子读到 `pv`（如 `PVOD/INVIS/LAVA` 判定），时序要分清。
9. **`update_airh` 原地改 `vx/vy` 且依赖 `update_air` 先跑**（5.2/2.4）：`BeforeSim` 顺序是 `update_air → update_airh`；关闭 `aheat_enable` 时只有 `update_air`。改顺序会改变对流手感。
10. **`Air` 构造默认 `convectionMode = AIRC_BOUSSINESQ`**（`Air.cpp:562`），但读旧存档（version<99）时 `GameSave` 默认 `AIRC_LEGACY`（`GameSave.cpp`）；同理 `GameSave::vorticityCoeff` 只在 `(0.0001, 1.0)` 开区间才写出（`GameSave.cpp:2593`），设成 0 或 1.0 存档会丢。自研序列化别用“非默认才写 + 开区间”这种组合。
11. **`Simulation::clear_sim()` 不清空气/环境热/选项参数**（1.9 末）：`ClearSimulation` 里要另调 `air->Clear(); air->ClearAirH()` 并重设 `airMode/ambientAirTemp/edge*/vorticityCoeff/convectionMode/gravityMode/legacy_enable/water_equal_test`（`GameModel.cpp:1227-1255`）。漏掉会“清屏后还残留上一局的风”。
12. **`bmap_blockair` 与 `WL_ALLOWAIR` 的反直觉命名**（4.4）：`WL_ALLOWAIR` 墙在所有粒子进入时处死（`UpdateParticles:2319`），空气本身不是粒子；`WL_BLOCKAIR` 放行粒子但阻断空气（`bmap_blockair=1`）。`WL_GRAV` 挡环境热不挡空气。
13. **`emap` 三个阈值语义**（4.4）：`<8`（STASIS 冻结 / DETECT 触发）与 `==12`（墙电点燃粒子）与 `!emap`（EWALL 阻挡）同时存在；`set_emap` 的扫描线只填“与导线同行的可激活段 + 上下邻行端点”，写异形墙电路会漏。
14. **`-ffast-math` 与 `isnan`**（5.4）：`PlanMove:2154` 依赖 `std::isnan(mv)` 在 `-ffast-math` 下仍有效 `[推断：编译器通常保留 `__builtin_isnan`，但 `-ffinite-math-only` 可将其优化为 false]`——自研如用 `-ffast-math`，不要用 `isnan` 做速度合法性检查，改用显式钳制。
15. **`Simulation::Load` 的 `-3` 创建与覆盖顺序**（1.10）：先 `create_part(-3, …)` 再 `parts[i] = tempPart` 整颗覆盖，意味着元素的 `Create` 钩子效果会被存档值盖掉（读档不重跑随机初值），而 `ChangeType` 钩子仍以 `oldType=PT_NONE` 被调用一次——读写档往返（OPS 测试）依赖这一点。
16. **`GameSave::hasRngState` 只写不读**（`GameSave.h:81`，1.10）：存档总存 `rngState`，但 `GameModel` 的读档路径根据 `hasRngState` 决定是否恢复；普通 `.tpt` 存档不设该位时读档用新 `RNG()`，想要“同存档同演化”需确认该位为真。
17. **`portalp[101][8][80]` 的 `tmp = (temp-73.15)/100+1`**（`try_move:1243-1250`）：温度量化到 100K 一档，共 `CHANNELS = int(MAX_TEMP-73)/100+2 = 101` 档；直接写 `tmp` 越界会越界访问`[推断：代码只钳了 0..CHANNELS-1]`。
18. **`Renderer::prepare_alpha` 的 `TODO: implement size`**（`Renderer.cpp:1623-1648`）：12×12 高斯核尺寸是硬编码的，改窗口/分辨率时需同步改。
19. **`FrameSchedule` 的毫秒级时钟**（`PowderToySDL.cpp:83-86`、1.3）：`GetNowNs()` 用 `SDL_GetTicks()*1e6`，60Hz 节拍实际抖动；自研做“固定步长”请用单调高精度时钟并累加器。
20. **`X86KillDenormals` 仅 x86 且 `x86_sse != none` 才有**（`meson.build:16`）：ARM/禁用 SSE 时速度场趋近 0 会有 denormal 性能悬崖 `[推断]`。

### 6.5 与主报告的纠错 / 增量

| 主报告位置 | 主报告表述 | 本次核对 | 建议 |
|---|---|---|---|
| §3.3 Boussinesq 重力上限 | “归一化到 0.1 倍” | `Air.cpp:217-223`：`convGravX /= 0.1f*gravMagn; convGravY /= 0.1f*gravMagn;`，结果是**重力向量模长被钳到 10**（`|g|/(0.1|g|)=10`），方向不变；并非“×0.1” | 更正为“重力场模长上限 10（超限时按比例缩放）” |
| §3.5 谁写 `gravIn.mass` | “只有读档与 NGRV/PGRV 写” | 除 `Simulation::Load` 与 `simtools/NGRV、PGRV` 外，**`GPMP.cpp:66` 也写**：`sim->gravIn.mass[Vec2{x,y}/CELL] = 0.2f*(temp-273.15)`；此外 `UpdateParticles` 的引力累加、`DispatchNewtonianGravity` 的交换 | 补上 `GPMP` 这一处 |
| §2/§3 元素属性反射 | 写“36 项” | `Element::GetProperties()` 共 **38 项**（含 `Color` 别名与 `State` 的 Removed 占位） | 更正为 38（含 1 别名 + 1 占位，有效 36） |
| 任务书对当前版本的假设 | `Simulate()`、`THREADED`、`SimThread/simThr`、奇偶扫描、`InvertE/InsideE/ClearAir/UpdateAir/UpdateAirTemp`、`ElementData`、`pcolors/ptype`、`AirData`、`gravMass`、`UpdateTick` | 全部**不存在**（见 1.6、2.7、3.8 的对照表与 `rg` 0 命中） | 新增本文作为“现版本符号对照 + 真实结构”依据 |
| 主报告 §3.4 热传导“守恒” | 未细说 | `TransitionPhase` 的等温化在参与集合内热容加权守恒（`2492-2506`），但 `aheat` 交换忽略空气热容（`2457` 注释）、概率门抽样、`restrict_flt` 钳制使宏观不守恒（4.1） | 补充“统计性热扩散，非严格守恒” |

### 6.6 未验证项与证据边界

- **未运行**：仓库无构建产物，所有性能数字（拷贝量/每帧开销）是**按数组尺寸计算**的 `[推断]`，未实测 fps。
- **未读全文**：195 个元素文件中的约 180 个只抽查（`FIRE/LAVA/WATR/WTRV/GAS/DUST/SAND/LIFE/SPRK/PHOT/TTAN/RSSS/GPMP/ROCK/NONE`），`try_move` 硬编码反应表逐对概率（`Simulation.cpp:1265-1498`）未逐行转录，只给结构与代表例；`GameSave.cpp` 的 palette/OPS1 重映射只核对了 `O_WL_*` 与 `vorticityCoeff` 两处；`LuaSimulation.cpp` 只核对了常见字段名。
- **单条 git 提交**：无法验证“为何这样设计”的历史动因（例如 `UpdateParticles(start,end)` 是否为旧线程分片遗迹），凡涉及时序/历史的结论都标 `[推断]`。
- **平台差异**：MSVC 与 GCC/Clang 的 `-ffast-math`/`/fp:fast` 对 `isnan`、`std::round`、`std::clamp` 的具体代码生成未实测。
- **主报告内部一致性**：`REPORT.md` 对 `Element::GetProperties` 项数、Boussinesq 上限、`gravIn.mass` 写入点的三处偏差已在 6.5 列出，本文不改主报告，仅在此提示。

---

## 附录 A：本文引用的核心锚点速查

| 主题 | 锚点 |
|---|---|
| 主循环/调度 | `src/PowderToySDL.cpp:423-504`；`src/PowderToySDL.cpp:83-86`；`src/FrameSchedule.h:4-34`；`src/FpsLimit.h:33-34` |
| 模拟 tick | `GameView.cpp:1817-1821`；`GameController.cpp:917-948`；`GameModel.cpp:1696-1739`；`Simulation.cpp:3727-3912`（BeforeSim）、`3914-3926`（AfterSim） |
| 粒子循环 | `Simulation.cpp:2292-2409`（UpdateParticles）、`2262-2290`（GetNeighbourhood）、`2411-2862`（TransitionPhase）、`2864-3345`（MovementPhase） |
| 创建/变更/移动 | `Simulation.cpp:1751-1783`（kill）、`1794-1835`（part_change_type）、`1839-1974`（create_part）、`1104-1188`（eval_move）、`1190-1500`（try_move）、`1503-1534`（do_move）、`1536-1563`（move）、`2139-2253`（PlanMove） |
| 地图重建/GoL | `Simulation.cpp:3347-3421`（RecalcFreeParticles）、`3423-3441`（Flatten）、`3443-3618`（SimulateGoL）、`3620-3682`（CheckStacking）、`3684-3724`（UpdateGravityMask） |
| 空气 | `Air.h:7-32`；`Air.cpp:8-28`（kernel）、`64-74`（Clear/ClearAirH）、`79-253`（update_airh）、`260-497`（update_air）、`499-514`（Invert）、`516-551`（ApproximateBlockAirMaps）、`553-575`（ctor） |
| 元素表 | `src/simulation/elements/meson.build:1-215`；`src/meson.build:208-218`；`Element.h:20-85`；`Element.cpp:4-111`；`ElementDefs.h:13-40, 55-90`；`SimulationData.cpp:44-247, 345-396` |
| 渲染/并发 | `Renderer.cpp:24-48, 50-58, 242-970, 1051-1133, 1135-1388, 1623-1713`；`GameView.cpp:2168-2200, 2735-2837`；`Fft.cpp:107-129, 186-241`；`X86KillDenormals.cpp:5-9`；`PowderToySDL.cpp:107-115, 277` |
| 编译 | `meson.build:15-16, 147-171, 260-340`；`src/meson.build:16, 147` |

> 本文完。正文约 1.7 万中文字，与 `DEEP_DIVE_physics_air_threads_SUMMARY.md` 配套阅读。
