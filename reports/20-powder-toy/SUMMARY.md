# 20-powder-toy 精炼摘要

- 项目：The Powder Toy (TPT) | 来源：<https://github.com/The-Powder-Toy/The-Powder-Toy> | commit：`b3e723a7ad4d21e89c3632305d8d16bc5f3512d5`（2026-12-11，浅克隆单提交） | 许可证：GPL-3.0
- 技术栈：C++20 + SDL2 + FFTW3 + Lua(5.1/5.2/LuaJIT) + bzip2 + libcurl + libpng；Meson 构建；软件光栅渲染，无 GPU 计算 | 规模：859 文件（429 .cpp / 272 .h），`src/` 约 95,666 行，195 个元素实现文件，51 个目录
- 架构范式：单线程确定性顺序粒子模拟 + 粗格连续场（CELL=4）+ “Element 属性表 + 函数指针钩子”数据驱动 + `offsetof` 轻量反射 + Lua 运行时覆盖钩子；渲染线程/引力 FFT 线程各一
- 一句话定位：在 612×384 像素网格上跑 195 种元素的物理/化学反应沙盒，配 153×96 粗格气压-风速-环境热场、FFT 牛顿引力、电路、GoL、火柴人小人与 Lua 脚本，围绕玩家造机器/造地形/分享存档的创作循环。
- 成熟度：**活跃**（最近提交 2026-12-11，README 标注 June 2026，版本 100.1.402；代码完整但保留大量 legacy 兼容分支）

## 五大精华
1. **像素网格 + 粗格场的双网格分层**：`CELL=4`，`CELLS=153×96`（14,688 格）跑气压/风速/环境热/重力，`RES=612×384`（235,008 像素）跑粒子/墙/电导；空气 3×3 高斯核 + 散度/梯度/远距平流/涡量约束，在 `BeforeSim` 先于粒子更新（`src/SimulationConfig.h:10-41`、`src/simulation/Air.cpp:260-497`、`src/simulation/Simulation.cpp:3727-3758`）。
2. **定长 56 字节 `Particle` AoS + 侵入式空闲链表 + `pmap` 打包索引**：`NPART=235,008` 常驻 12.55 MiB；`life` 在空闲时当 next 指针，每帧 `Flatten()` 压实活前缀；位置图存 `(id<<9)|type`，能量粒子单列 `photons` 网格（`Particle.h:5-22`、`Simulation.h:38-84`、`Simulation.cpp:1785-1790,1995-2010,3347-3441`）。
3. **“相变 → Update → Move”三阶段 + 四阈值通用相变 + 概率门**：热传导按 `HeatConduct/250` 采样、8 邻域按热容加权等温化、压力修正沸点（`-2.0f*pv`）、点燃按 `Flammable+pv*10 / 1000`；元素私有反应写在各自 `update()` 的 3×3/5×5 邻域循环里（`Simulation.cpp:2292-2409,2411-2862,2864-3345`、`FIRE.cpp:304-317`）。
4. **快照 + 增量差分撤销 + OPS1 持久存档**：`Snapshot` 含 RNG 状态与 `frameCount`；`SnapshotDelta` 对固定字段用连续差异段 `Hunk`、粒子按 14×u32 前缀 diff；磁盘格式为 12 字节头（`OPS1`, version, CELL, blockSize, 解压长度）+ bzip2(BSON)，并保留旧 `PSv/fuC` 解析（`SnapshotDelta.cpp:5-75,182-293`、`GameSave.cpp:466-606,2732-2777`）。
5. **异步/延迟容忍的全局求解器与渲染线程**：`GravityImpl` 用 FFTW 2× 填充 FFT 卷积求引力，在工作线程算、结果延迟一帧、`memcmp` 相同则复用；渲染线程基于只读 `RenderableSimulation` 副本出帧，元素图形缓存用 `shared_mutex`（`gravity/Fft.cpp:102-251`、`GameView.cpp:2735-2837`、`SimulationData.h:136-143`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 双网格（像素个体 + 1/16 粗格场）——把 PDE 成本降 16 倍且保留像素细节（`src/SimulationConfig.h:10-20`）
- [Must] 定长数组 + 空闲链表 + 打包位置图——零堆分配、缓存友好、O(1) 位置反查（`src/simulation/Simulation.h:38-84`、`src/simulation/Simulation.cpp:1751-2010`）
- [Must] 固定顺序单线程步进 + RNG 状态入快照——确定性、可撤销、可回放（`src/common/tpt-rand.cpp:10-24`、`src/simulation/Editing.cpp:14-86`）
- [Must] 元素属性表 + 四阈值转换 + 概率门 + `offsetof` 反射表 + 脚本覆盖钩子（`src/simulation/Element.cpp:57-109`、`src/lua/LuaElements.cpp:403-470`）
- [Should] 快照差分撤销 + 版本化头+压缩块存档（`src/simulation/SnapshotDelta.cpp:5-69`、`src/client/GameSave.cpp:466-606`）

## 避坑与不要照抄 Top 3
- **legacy 双轨物理**：`legacy_enable` 下保留 `legacyUpdate`/`updateLegacy`/`run_stickman_legacy`/`FLAG_OLDSTKM` 整套旧规则（`Element.cpp:111-228`、`FIRE.cpp:326-403`、`STKM.cpp:1433-1886`），维护成本高；新项目用规则版本迁移代替双轨。
- **热路径全图堆分配**：`water_equal_test` 开启后每液体粒子每帧 1/200 概率调 `flood_water`，每次 `new char[XRES*YRES]`（235KB）并清零（`Simulation.cpp:3132-3136,700-702`，默认关）；应复用缓冲/分帧。
- **跨元素硬编码反应网**：`FIRE.cpp:165-320`、`SPRK.cpp:56-150`、`Simulation.cpp:1190-1502` 内置大量跨元素特判，新增元素常需改多个文件；改数据表/按元素注册处理器。

## 独特亮点（其他项目没有的）
- 同格多规则多色 Game of Life：每格 5×`uint32_t` 位打包邻域表（规则 21 位 + 计数 + 来源方向），按多数决出生并遗传颜色（`Simulation.cpp:3443-3618`）。
- 光子按 30 位波长掩码传播、玻璃折射/全反射、法线由 8 邻域边界插值估计（`Simulation.cpp:2957-3101,1671-1746`、`SimulationConfig.h:54-64`）。
- 玩家火柴人/AI 斗士用 Verlet 4 点骨架 + 4 相步态状态机 + 13 个经验 PD 参数，玩家与 AI 共用同一运动学（`STKM.cpp:527-1262`、`FIGH.cpp:62-200`）。
- 环面边界（`EDGE_LOOP`，`remainder_p` 回绕）、STASIS 冻结墙、EHOLE 吞放、FAN 墙注入风速、GRAV 墙用 BFS 生成引力遮蔽 mask。
- 19 种粗格墙（`WL_ERASE=0 … WL_STASIS=18`）用一张 4 像素单元图同时承担阻挡、导电、侦测、风扇、引力遮蔽五类职责，语义由墙类型标志位在 `init_can_move`/`IsWallBlocking` 中统一解释（`SimulationData.cpp:50-74`、`Simulation.cpp:1073-1096`）。
- 环境与热/风/涡量/引力透镜等显示模式与玩法共享同一套粗格场，不额外维护可视化副本（`Renderer.cpp:1051-1133`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 底层“像素/体素规则 + 粗格环境场（风/温/湿/魔力/疾病）”是性价比最高的分层，先在粗格上做场，再让实体/单元采样。
- 把“物质/物种”做成可反射的属性表 + 阈值 + 可选钩子，并允许脚本覆盖，能撑起长期 Mod 生态；但反应规则应数据化，别走 TPT 的硬编码老路。
- 确定性优先：单线程固定阶段 + RNG 可存取 + 全量快照/差分，先保证可撤销/可复现，再把渲染与慢场求解器（FFT/扩散）异步化。
- 撤销/存档用“全量快照 + 差分” + “版本化头 + 压缩块 + 元素 ID 重映射”，并注意把影响模拟的开关也纳入快照。
- 小规模智能体可用“指令位 + 状态机 + 局部碰撞 + 卡住计数”，无须一开始上行为树/寻路；规模上来再替换决策层。
- 把“上帝工具”做成与 UI 解耦的函数指针表（`SimTool`）并让脚本复用同一套笔刷迭代器，新增一种神力只需加一个源文件并在列表中登记名称，这是投入产出比很高的扩展点（`src/simulation/simtools/`、`src/lua/LuaTools.cpp:304-311`）。

## 局限与未验证项
- 浅克隆仅 1 条提交，无法追溯历史决策；未构建/运行，所有内存与拷贝字节数为静态估算（`[推断]`）；未读 `LuaSimulation.cpp` 主体、`client/http/*`、`PIPE.cpp`、STKM 部分片段、约 180 个元素文件；无公开基准数据。
- 置信度：高（核心模拟/存档/渲染均读源码全文或大段） | 精读指数：★★★★★ | 原文报告：`reports/20-powder-toy/REPORT.md`（约 2.3 万中文字；另有 APPENDIX.md、ESSENCE.md、READING_LOG.md、notes/）

## 关键源码路径
- `src/SimulationConfig.h:10-41` — 双网格与空气/热常量
- `src/simulation/Simulation.cpp:2292-2409` — `UpdateParticles` 七阶段主循环
- `src/simulation/Simulation.cpp:2411-2862` — `TransitionPhase` 热传导/相变/爆炸
- `src/simulation/Simulation.cpp:2864-3345` — `MovementPhase` 与粉/液/气/能量运动
- `src/simulation/Simulation.cpp:2139-2252` — `PlanMove` 连续碰撞
- `src/simulation/Air.cpp:260-497` — 气压/风速场
- `src/simulation/gravity/Fft.cpp:102-251` — 异步 FFT 牛顿引力
- `src/simulation/elements/FIRE.cpp:56-320` — 元素 `Update` 反应范式
- `src/graphics/Renderer.cpp:24-48,242-970,1390-1428` — 渲染顺序/像素模式/火焰
- `src/gui/game/GameView.cpp:1153-1204,2735-2837` — 输入、渲染线程
- `src/client/GameSave.cpp:466-606,2732-2777` — OPS1 存档
- `src/simulation/SnapshotDelta.cpp:182-293` — 快照差分
- `src/lua/LuaElements.cpp:403-470` — Lua 覆盖元素属性与钩子
