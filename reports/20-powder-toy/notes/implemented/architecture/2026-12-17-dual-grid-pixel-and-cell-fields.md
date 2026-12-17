# Agent Note: 像素网格与粗格环境场双网格分层（本项目最值得抄的架构决策）

Status: implemented

## Problem

The Powder Toy 需要在单线程、默认 60 步/秒的前提下，同时对 235,008 个像素格子（612×384）做粒子碰撞/相变/移动，并模拟随空间扩散、平流、受墙阻挡的气压、风速、环境热与牛顿引力场。

如果在与粒子同分辨率的像素网格上直接求解这些连续场，每帧要对 235,008 格做多遍 3×3 邻域模板（stencil）运算，是粒子遍历之外又一笔 O(N) 大开销；若为了省成本完全不模拟场，爆炸冲击波、风洞、对流、热气流与引力透镜等玩法就不存在了。

（源码注释直接给出取舍：`src/SimulationConfig.h:10-11` 的 "CELL, the size of the pressure, gravity, and wall maps. Larger than 1 to prevent extreme lag"。）

## Decision

项目把所有“需要邻域模板/全局扩散/平流的连续场”放在 1/`CELL` 分辨率的粗格网格上，把离散个体与碰撞留在像素网格上，两套网格共享同一坐标系并用 `x / CELL` 对齐。

**网格与尺寸**（编译期常量）：

- 像素网格：`RES = CELLS * CELL = (612, 384)`，`NPART = XRES * YRES = 235,008`（`src/SimulationConfig.h:11-20`）。
- 粗格网格：`CELL = 4`，`CELLS = (153, 96)`，`NCELL = 14,688`（`src/SimulationConfig.h:11-17`）。像素/粗格面积比为 16:1。
- 派生常量：`ISTP = CELL/2 = 2`（粒子连续碰撞插值步长）、`CFDS = 4.0f/CELL`（空气力换算，当前为 1.0）（`src/SimulationConfig.h:32-33`）。

**哪些数据放在粗格**（均为 `[YCELLS][XCELLS]` 行优先 C 数组，便于整块 `memset`/`memcpy`）：

- 风速/气压/环境热：`vx, vy, pv, hv`（`src/simulation/Simulation.h:100-103`）；
- 风扇速度：`fvx, fvy`（`src/simulation/Simulation.h:146-147`）；
- 墙与电导：`bmap, emap`（`unsigned char`，`src/simulation/Simulation.h:105-106`）；
- 空气/环境热阻挡标志：`Air::bmap_blockair, bmap_blockairh`（`src/simulation/Air.h:22-23`），每帧由 `bmap`/`emap` 派生（`src/simulation/Simulation.cpp:3775-3784`）；
- 牛顿引力：`GravityInput{mass, mask}` / `GravityOutput{forceX, forceY}` 也是同尺寸的粗格 `PlaneAdapter`（`src/simulation/gravity/GravityData.h:9-30`）。

**每帧先后顺序**：先更新场，再更新粒子。

1. `Simulation::BeforeSim` 在粒子循环之前调用 `air->update_air()`、`air->update_airh()` 与 `DispatchNewtonianGravity()`（`src/simulation/Simulation.cpp:3729-3739`）。
2. `Air::update_air` 以 3×3 高斯核（`exp(-2*(i²+j²))` 归一化，`src/simulation/Air.cpp:8-27`）、压力-速度交错推进、远距平流与涡量约束更新 `pv/vx/vy`（`src/simulation/Air.cpp:260-497`）。
3. `SimulationImpl::UpdateParticles` 对每个粒子直接读取所在粗格：
   - 粒子速度以 `AirLoss` 衰减并叠加 `AirDrag * parts[i].vx` 对空气的反作用（`src/simulation/Simulation.cpp:2341-2342`）；
   - `HotAir` 元素向 `pv[cell]` 注入压力（`:2344-2355`）；
   - `vx += Advection * vx[cell] + pGravX`、`vy += Advection * vy[cell] + pGravY`（`:2366-2367`）；
   - 相变阶段读取 `pv[cell]` 做爆炸/压力阈值/沸点修正（`:2511-2516, 2787-2829`）；
   - 重力方向统一经 `GetGravityField` 返回（`:2085-2122`），其中牛顿项按 `gravOut.forceX/Y[Vec2{x,y}/CELL]` 取最近粗格。
4. 渲染时空气/压力/温度/涡量视图也直接读同一套粗格数组并放大为 4×4 色块（`src/graphics/Renderer.cpp:1051-1133`）；`Renderer::RenderBackground()` 只调用 `draw_air()`，使粗格场成为粒子/墙之下的背景层（`src/graphics/Renderer.cpp:19-22`）。

**阻挡语义**：墙是粗格级对象（19 种 `wall_type`，`src/simulation/SimulationData.h:37-58`、`src/simulation/SimulationData.cpp:50-74`）。`bmap_blockair` 只对 `WL_WALL`/`WL_WALLELEC`/`WL_BLOCKAIR`/未通电 `WL_EWALL` 为真；`bmap_blockairh` 额外包含 `WL_GRAV`（`src/simulation/Simulation.cpp:3781-3782`）。空气方程只查这两张派生 0/1 图，不再在热循环中判断 19 种墙类型。

**为什么不用插值**：粒子按 `x / CELL` 取最近粗格（整数除法），粗格内部不做双线性插值；换来的是极低采样成本与“块状风场”，精度损失由 3×3 核平滑与远距平流补偿。

## 数据布局与每帧时序（速查）

```
粗格 (153×96)                         像素格 (612×384)
  pv[cy][cx]  ← update_air (3×3 核)      pmap[y][x] = (id<<9)|type
  vx/vy[cy][cx] ← 压力梯度 + 平流/涡量    parts[i] (56B)
  hv[cy][cx]  ← update_airh + 对流       bmap[y/CELL][x/CELL]  ← 墙（粗格）
  bmap/emap   ← 玩家/墙工具              emap 每帧 -1
        │                                       ▲
        └──────── 粒子读 px=x/CELL, py=y/CELL ──┘
```

## Alternatives considered

- **在 612×384 像素网格上直接求解空气/热场**：空间精度最高、无需 `x/CELL` 对齐，概念上也最统一；但每帧场计算量是粗格方案的 16 倍（235,008 格 vs 14,688 格的同规模 stencil），在默认 60 步/秒与 2010 年代单核桌面 CPU 的预算下不可行，且粒子本身已经占满每帧预算。源码注释明确以此为由引入 `CELL=4`（`src/SimulationConfig.h:10-11`）。
- **完全模拟风的拉格朗日粒子（每帧移动风粒子）**：能表达更细的涡旋；但需要额外的粒子池与空间加速结构，且与“格子世界 + 确定性顺序遍历”的粒子体系不一致，难以保证与 `pmap` 式 O(1) 邻域查询同等简单；当前粗格欧拉场只需每格常数次访问。
- **给每个像素缓存一份“所属粗格”下标或四叉树/空间哈希**：可省掉 `x/CELL` 除法并支持非均匀网格；但 `CELL=4` 是 2 的幂（编译器将除法化为移位），一次除法成本可忽略；再引入索引结构反而增加每帧维护成本。当前方案直接以位移/除法采样。

## Consequences

- **收益**：
  - 空气/热/引力场每帧成本与 `NCELL=14,688` 成正比，而不是 `NPART=235,008`；用同一套数组即可驱动玩法（风推粒子、热对流、爆炸加压）与可视化（压力/速度/温度/涡量/引力透镜）。
  - 墙、电导、风扇、空气阻挡天然与粗格场对齐，`IsWallBlocking` 与 `bmap_blockair` 只需在粗格粒度判定（`src/simulation/Simulation.cpp:1073-1096,3775-3784`）。
  - 粒子采样只有一次整数除法与一次数组访问，热路径简单、可预测。
- **代价与已知上限**：
  - 场的空间分辨率是 4 像素：风/温/压梯度在 4×4 块内是常数，细尺度效果（沙粒级微风、细管内的温度梯度）无法表达；显示模式也是 4×4 色块（`src/graphics/Renderer.cpp:1129-1131`）。
  - 粗格内不插值：粒子跨越粗格边界时风速/温度会“阶跃” `[归纳]`；若把小网格缩小到 2 或 1，成本按 (CELL 反比)² 上升。
  - 若 WorldBox-like 的地图远大于 612×384，`CELLS` 的绝对值与 `SimulationConfig.h` 的编译期常量（数组直接内嵌在 `Simulation` 中）会成为扩展障碍；需要把尺寸参数化并改用 `std::vector`/区块稀疏存储。
  - 重访信号：当需要的场分辨率细于 4 像素、或地图规模使 `NCELL` 超过约 10^5 时，应重新评估分块可变的 `CELL` 或分块 LOD。

## Verification

- 常量与尺寸：`src/SimulationConfig.h:11-20`（`CELL=4`、`CELLS=(153,96)`、`NPART=235,008`）。
- 场数组定义：`src/simulation/Simulation.h:100-106,146-147`；`src/simulation/Air.h:18-23`；`src/simulation/gravity/GravityData.h:9-30`。
- 每帧“场先于粒子”的顺序：`src/simulation/Simulation.cpp:3727-3758` 与 `:2292-2409`。
- 粒子读粗格：`src/simulation/Simulation.cpp:2341-2342,2366-2367,2085-2122`。
- 粗格背景渲染：`src/graphics/Renderer.cpp:19-22`（`RenderBackground → draw_air`）、`:1051-1133`。
- 对照实验：在 `src/gui/game/GameController.cpp:917-950` 的 `Update` 中临时跳过 `air->update_air` 只会让风速/气压静止而粒子仍运行——说明场与粒子解耦；该观察来自代码依赖关系而非本次实测 `[推断]`。
