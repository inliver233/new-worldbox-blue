# Agent Note: 行星环境模拟采用最小气候-生态闭环与五类数据视图

Status: implemented

## Problem

自研 WorldBox-like 如果一开始就做“完整气候 + 文明”，在可玩性验证前会背上巨大复杂度。需要一套小而闭环的环境模拟：玩家能改地形/水/植被后立刻看到温度、降雨、植被、动物的连锁反应，并且能直观看到模拟内部状态以便调参。Stella Dei 用约 600 行 Zig 给出了这样的最小闭环，同时暴露了哪些公式只能当原型。

## Decision

自研首版环境层按 Stella Dei 的“单值每格 + 全局大气标量 + 固定 Pass 顺序”实现，并把其经验参数明确标记为可调原型值：

- **Pass 顺序固定**：`simulate()` 依次执行 温度（copy→分块→swap）→ 水（条件 `dt < 15000`：memcpy→液态流动/RH 蒸发/降水/风→swap）→ 生命（`timeScale < 100000`）→ 植被（`src/simulation/planet.zig:1454-1629`）。每阶段之间用任务屏障同步（`jobs[i].wait()`，`src/simulation/planet.zig:1472-1487`）。
- **温度**：热容按水量在 700/4184（或冰 2093）J·kg⁻¹·K⁻¹ 间用 `approxExp(-water/2e6)` 混合，每点质量 `area×0.1m×5513`（`src/simulation/planet.zig:702-714`）；6 邻居显式传导仅从热到冷、导热系数放大 10 倍（`src/simulation/planet.zig:754-794`）；日照 `max(0, dot(n,solarVec))`（`src/simulation/planet.zig:797-808`）；长波辐射 `σT⁴·0.93` 与粗糙温室 `min(0.9E, (h2o·4+co2·40)·ln(E)·64000)`（`src/simulation/planet.zig:811-825`）。
- **水循环**：理想气体分压 + comptime 生成的 1000 项 Tetens 饱和蒸气压 LUT（`src/simulation/planet.zig:1249-1282, 1324-1335`）；RH<1 且 T>273.15K 蒸发；按水位差向 6 邻居分配径流，份额 `min(0.00002·dt/(6·iter), 1/7)`（`src/simulation/planet.zig:963, 1337-1377`）；RH>0.95 且 T<373.15K 凝结成雨并按天累计 `rainfall`（`src/simulation/planet.zig:1072-1082`）。
- **风**：切平面二维速度，仅保留科里奥利项 + 阻力 + 黏度衰减，以及“把 1/4 水汽平流到最右邻居”的粗略半拉格朗日（`src/simulation/planet.zig:1086-1183`）；气压梯度力处于 `if (false)` 死代码（`src/simulation/planet.zig:1043-1065`），首版不复刻。
- **植被与气体**：每格 `vegetation ∈ [0,1]`，水过深（`waterMass ≥ 1e6`）衰减、向更高邻格扩散、以 `gas = veg·dt·0.1/area` 消耗全局 `averageCO2Mass` 生成 `averageO2Mass`、过热衰减（`src/simulation/planet.zig:1402-1452`）；用维恩位移由太阳常数反推 `plantColorWavelength` 供 shader 染色（`src/simulation/planet.zig:1411-1418`）。
- **可观测性作为一等功能**：`DisplayMode` 提供 Normal/Temperature/WaterVapor/WindMagnitude/Rainfall 五种视图（`src/simulation/planet.zig:182-188`；`src/shaders/terrain.fs:131-153`），F5 循环切换（`src/states/play.zig:734-737`）；F3 面板显示单点 17 项物理量（`src/states/play.zig:986-1046`）。
- **工具先于“神迹”**：首版只做 7 个编辑工具（抬/降地形 ±0.4/±0.2 km、加水/排水/植被/放兔；`src/states/play.zig:87-99, 616-653`），不做解锁/技能树。

必须遵守的适配规则（must）：

- 所有经验系数（导热×10、温室 64000、0.1m 地壳、`shareFactor`）**must** 放在可调配置表，不照抄硬编码。
- `waterMass` 的单位 **must** 全局统一（见 [缺陷审查清单](../testing/2026-12-17-stella-dei-defect-audit-checklist.md) 的“0.52mm 深水”问题），阈值以“水深 mm”表达而非裸质量单位。
- 并行写回 **must** 按块归约，不能像 Stella Dei 那样跨块 `+=`。

## Alternatives considered

- **semi-Lagrangian 网格平流 / 浅水方程**——物理更真实、能产生真实风带与洋流。最强论据是水汽与热量平流可守恒。但需要 CFL 条件与插值，复杂度高且首版价值有限；Stella Dei 的显式径流 + 邻格平流已足以产生“靠海多雨、内陆干”的可玩现象，故不选。
- **全部按“全局平均气候”抽象（无每格场）**——实现最省，类似文明策略游戏的全局温度/降雨。最强论据是性能与平衡好调。但玩家抬高一座山后看不到地形雨/温度变化，失去沙盒反馈；Stella Dei 的数据视图已证明每格场是核心体验，故不选。
- **照搬 `simulation.cl` 的 OpenCL 后端**——理论上可用 GPU 加速。最强论据是温度/水阶段天然数据并行。但 Stella Dei 的 `.cl` 已与 CPU 实现分叉（`src/simulation/simulation.cl:35-38, 75-84` 与 `src/simulation/planet.zig:681-690, 811-825` 字段/公式不一致），且 `USE_OPENCL = false`（`src/simulation/planet.zig:12`）；首版维持 CPU SIMD，后端留接口，故不选。

## Consequences

- **收益**：约 600 行即可形成“地形→温度/水→植被→兔子”的闭环，且五种视图与单点面板让每项参数可被肉眼校验；`extern struct` 的 `SimulationOptions` 为未来 GPU 后端预留了 ABI 形状（`src/simulation/planet.zig:681-690`）。
- **代价与已知上限**：公式量纲并不严格（温室项、水汽面密度），无潜热、无反照率、无垂直大气分层；`dt ≥ planetRotationTime/4`、`dt ≥ 86400/4`、`dt ≥ 15000`、`timeScale ≥ 100000` 四道分档阈值决定哪些系统被跳过（`src/simulation/planet.zig:752, 972, 1495, 1566`），调大时间倍率会静默关闭子系统，必须在 UI 明确提示。`averageCO2/CO2` 为全局标量且分块并行扣减，存在竞争与不可复现。
- **重访信号**：当玩家可操作尺度降到单格/城市级，或需要跨时间倍率保持守恒时，必须重写为分层（气候带/网格带）与更严格守恒格式。数据与伪代码见 `reports/05-stella-dei/APPENDIX.md` C 节，架构基础见 [测地行星核心](../architecture/2026-12-17-geodesic-icosphere-planet-core.md)。

## Verification

- 公式与阈值可在 `src/simulation/planet.zig:702-880, 951-1184, 1402-1452` 逐行核对；视图映射见 `src/shaders/terrain.fs:76-153`。
- 效果数字（1 质量单位 ≈0.52mm、`1e6` ≈520m [推导]）的推导过程见 `reports/05-stella-dei/REPORT.md` 第 3.4 与第 4.2 节。
