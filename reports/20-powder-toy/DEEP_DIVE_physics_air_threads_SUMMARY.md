# The Powder Toy 专项深挖摘要（模拟核心 / 空气场 / 元素表 / 热与反应 / 线程与渲染）

> 配套全文：`DEEP_DIVE_physics_air_threads.md`（约 1.7 万中文字）。基线 `repos/20-powder-toy`，commit `b3e723a`（v100.1.402）。主报告未改动。

## 摘要（约 380 字）

本次把 TPT 模拟层拆到函数与公式级。模拟是**单线程顺序循环**：`BeforeSim(willUpdate)` 先跑粗格空气 `update_air`、环境热 `update_airh`、提交异步 FFT 引力，再每帧重建 `pmap/photons/pmap_count` 并重算墙阻断旗标；随后 `UpdateParticles(start,end)` 逐粒子做“离屏/墙内处死 → 空气反作用与 HotAir → 邻域快照 → 速度更新 → TransitionPhase 热/相变 → 元素 Update 钩子 → 收尾 → MovementPhase”，最后 `AfterSim`。双网格为 612×384 像素与 153×96 粗格（CELL=4）。`Air` 是五段显式 Euler 压力/速度求解 + 3×3 核平滑 + 远距平流 + 涡量约束 + 风扇；环境热独立成场，含 LEGACY/Boussinesq 两种对流。元素表是 195 项 `Element` 数组，ID 由 meson 列表顺序生成（`disabler()` 占位 146），属性通过位标志、7 个钩子与 `DefaultProperties` 模板组织，并支持 Lua 运行时覆盖。仓库**没有**多线程粒子分片、没有奇偶扫描、没有 GPU 计算；唯一的并发是渲染线程、FFT 引力线程、任务线程与网络线程。

## 10 条核心发现

1. **无“奇数/偶数扫描”、无 `THREADED/SimThread/simThr/Simulate()`**：遍历就是 `for (i=start; i<end && i<active)`；`UpdateParticles(start,end)` 的区间参数仅被 `debug_nextToUpdate` 分片慢放/调试使用（`Simulation.cpp:2292-2409`，`GameModel.cpp:1696-1721`）。
2. **粒子顺序确定且顺序相关**：后处理粒子看到前面粒子改动后的世界；靠随机方向、`FLAG_STAGNANT`（液体横搜半径 30→10）、概率门抵消偏置。单 RNG 序列 + 存档 `rngState` 是复现基础。
3. **`pmap/photons` 9 位 type 打包**：`(id<<9)|type`，`PT_NUM=512`，能量粒子单列 `photons`；`pmap_count` 计数叠堆（>1500 强制或 `(count+100)/1600` 概率）转黑洞；每帧 `RecalcFreeParticles` 三张图 memset 约 2.82MB。
4. **`elementCount` 是增量计数 + 每 180 帧全量重数**：门控 LOVE/LOLZ/WIRE/LIFE 等；直接写 `parts[i].type` 会账目漂移（BRMT→TUNG 分支实证，`Simulation.cpp:2563-2574`），周期重数正是兜底。
5. **`Air` 五段式与参数**：边界 2 圈 `Mix(0.8/0.9)` → 墙边清零 → 压力 `+= 0.3*0.5*div(v)`（ploss 0.9999）→ 速度 `+= 0.4*0.5*grad(p)`（vloss 0.999）→ 3×3 核（中心 0.6194/边 0.0838/角 0.0113）+ 远距平流 0.7 格×0.3 + 涡量 `coeff/5` + 风扇 + ±256 钳制，Jacobi 双缓冲写回（`Air.cpp:260-497`）。
6. **Boussinesq 对流重力是“模长上限 10”而非 ×0.1**：`g /= 0.1*|g|`；`weight=(hv-ambient)/10000` 仅上封顶 0.01（`Air.cpp:217-229`）。主报告 §3.3 表述需更正。
7. **`bmap_blockairh` 时序与位域**：每帧 `BeforeSim` 在空气更新**之后**重算（只给 0 或 0x8），粒子步的 `++` 与 TTAN/RSSS 写入只对下一帧生效；低 3 位累计到 8 会进位成 `0x8` 自锁。`WL_GRAV` 挡环境热不挡空气。
8. **热传导是概率门 + 等温化**：`rng.chance(HeatConduct,250)` 决定本帧是否参与；8 邻域热容加权等温在参与集合内守恒，但 `aheat` 忽略空气热容、只抽样部分粒子，宏观非严格守恒；压力修正 `ctemph/ctempl -= 2*pv`（高压升沸点与凝点）（`Simulation.cpp:2446-2517`）。
9. **元素体系**：`Element.h` 字段 + `Properties`（`TYPE_*` 0-4、`PROP_*` 5-20）+ 7 钩子（Update 145、Graphics 90、Create 26、ChangeType 5、CreateAllowed 5、CtypeDraw 14、IconGenerator 1）+ `DefaultProperties` 整颗拷贝；`Element::GetProperties` 38 项（含 Color 别名、State 占位）；`part_change_type` 返回 true 表示“粒子已被杀”，且不重置 life/ctype。
10. **并发与渲染**：粒子/空气全在主线程；`rendererThread` 每帧 `RenderableSimulation` 深拷贝（约 2.4MB 固定 + active×56B），渲染线程 `useLuaCallbacks=false`；`GravityImpl::thr` 用 `swap+memcmp` 跳过未变质量、延迟 1 帧；无 GPU 计算；GCC `-ffast-math -ftree-vectorize`、MSVC `/fp:fast /OPT:REF`、x86 关 denormal。

## 与主报告的差异 / 增量

- 纠错：Boussinesq 上限应为“模长 10”；`GPMP.cpp:66` 也写 `gravIn.mass`；`Element::GetProperties` 为 38 项；`Particle` 无 `pavg` 字段（`pavg0/pavg1` 是 `tmp3/tmp4` 别名）。
- 对照：任务书中的 `InvertE/InsideE/ClearAir/UpdateAir/UpdateAirTemp/ElementData/pcolors/ptype/AirData/gravMass/UpdateTick` 在当前版本均不存在，文件 §2.7、§3.8 给出替换对照。

## 验收对照

| 要求 | 落点 |
|---|---|
| ① Simulation 核心 | §1.1–1.13、§1.8（pmap）、§1.9（pv/GoL） |
| ② 空气/压力/Air | §2.1–2.8（公式、边界、生命周期、旧符号、参数） |
| ③ 元素数据表 | §3.1–3.8（生成链、字段、位标志、钩子、反射、Lua） |
| ④ 热传导/反应/Wall | §4.1–4.5（TransitionPhase、FIRE/LAVA/WATR/WTRV/GAS/SPRK、19 种墙、emap、set_emap） |
| ⑤ 性能/GPU/渲染 | §5.1–5.5（线程全景、渲染线程协议、管线、编译优化、无 GPU） |
| ⑥ 字段表/迁移/避坑 | §6.1–6.6（字段表、算法清单、取舍、20 条避坑、纠错、未验证项） |
