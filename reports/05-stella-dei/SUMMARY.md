# 05-stella-dei 精炼摘要

- 项目：Stella Dei | 来源：https://github.com/zenith391/Stella-Dei（itch.io: https://zenith391.itch.io/stella-dei）| commit：`006940ad6bf31d7d7dac9188d3bd8f26521268c2`（2024-11-08）| 许可证：GPL-3.0
- 技术栈：Zig（`2024.5.0-mach`）+ 手写 OpenGL 绑定（4.0 core，回退 3.3）+ GLSL 330 + NanoVG + GLFW + miniaudio + 可选 Tracy / OpenCL（关闭）；自研线程池 | 规模：527 文件（核心 `src/` 6033 行 Zig、589 行 GLSL；`deps/` 为内嵌库）| 核心目录：`src/simulation`、`src/states`、`src/shaders`
- 架构范式：过程式 OOP + 编译期反射（tagged union 状态机、`inline for` 分发）+ SoA 数据布局，非 ECS；模拟层与 OpenGL 耦合
- 一句话定位：SimEarth 启发的高度实验性 3D 行星沙盒原型——测地 icosphere 上做温度/水/水汽/风/降水/植被/兔子的连续物理模拟，玩家用 7 个工具改动行星
- 成熟度：实验原型/停滞（itch 自述 "highly experimental prototype"；GitHub 最后推送 2024-11-09，48 star，7 open issues；本地历史压成 1 个提交；文明等核心玩法未实现）

## 五大精华
1. **测地 icosphere 网格**：12 顶点二十面体 `numSubdivisions` 次细分（每边中点归一化），`[][6]u32` 邻接表 + 6 方向枚举（空槽自指），`10·4^n+2` 点、`20·4^n` 面；Release 主玩法 n=7（163,842 点 / 327,680 面）（`src/utils.zig:66-195`、`src/simulation/planet.zig:204-232, 622-664`）。
2. **SoA + Arena + 双缓冲物理层**：高程/水温/水汽/植被/风等按点切片，关键数组 `alignedAlloc` 对齐，温度与水各有一对 `new*` 缓冲每步 `std.mem.swap`；全部来自 `simulationArena`（`src/simulation/planet.zig:258-276, 1454-1528`）。
3. **"玩具但成体系"的气候公式**：热容混合（地面 700/水 4184）、6 邻居热传导、`max(0, dot(n,sun))` 日照、Stefan-Boltzmann 辐射 + 粗糙温室（水汽/CO2）、Tetens 饱和蒸气压 comptime 查表、RH 蒸发/降水、按水位差分配径流、科里奥利+阻力+水汽平流、植被扩散与全局 CO2/O2 交换（`src/simulation/planet.zig:702-1184, 1249-1282, 1402-1452`）。
4. **Zig 性能手法**：`@Vector` SIMD（`suggestVectorLength`）+ `@splat/@select/@reduce`、`@setFloatMode(.optimized)`、comptime LUT 与 `@embedFile` 着色器、自研 `Job(ResultType)`/`EventLoop` 线程池按点分块并行、Tracy 区域剖析、法线每 10 帧后台重算（`src/loop.zig`、`planet.zig:943-1020`）。
5. **渲染与数据可视化**：三平面+视差+噪声立方体贴图地形、独立水面 icosphere、Bloom 后处理、Rayleigh 式大气散射、5 种数据视图（温度/水汽/风/降水），NanoVG 即时 UI 与 F3 单点物理量面板（`src/shaders/terrain.fs`、`postprocess.fs`、`src/states/play.zig:838-1069`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 测地网格 + 6 邻居表：球面模拟绕开极点畸变、邻接规则（`src/simulation/planet.zig:204-232`）
- [Must] SoA 对齐切片 + 双缓冲交换：缓存友好且便于向量化（`src/simulation/planet.zig:258-276, 1490-1522`）
- [Must] 最小气候公式包（热传导/蒸发/降水/径流/风/植被）：约 600 行即可让行星"活"（`src/simulation/planet.zig:702-1184`）
- [Must] 数据视图模式 + 单点调试面板：体验与调试双赢（`src/simulation/planet.zig:182-188`、`src/states/play.zig:986-1046`）
- [Should] 自研线程池 + 按点分块任务；法线类低优先级任务降频后台算（`src/loop.zig:12-204`、`planet.zig:517-527`）
- [Should] "seed + 网格参数重建几何、只存动态数组"的紧凑存档与 5 类数据视图着色器，实现成本低、收益直观（`src/states/play.zig:1073-1137`、`src/shaders/terrain.fs:118-153`）

## 避坑与不要照抄 Top 3
- 分块并行对 `newTemperature[邻居]`、`newWaterMass[目标]`、`vegetation[邻居]` 读-改-写无同步 → 写-写竞争、非确定性；上传与模拟并发被注释合理化为"几乎看不出"（`planet.zig:791, 1373, 1434, 468-470`）
- 持 `lifeformsLock` 遍历时 `aiStep` 生育调用 `addLifeform` 再次加锁 → 非递归互斥锁死锁 [推断]；遍历中 `orderedRemove` + 提前 return 掩盖指针失效（`planet.zig:1570-1578, 1632`、`life.zig:188-230`）
- `getNearestPointTo` O(N) 暴力扫描被每只兔子每 tick/相机/鼠标调用（`planet.zig:667-679`、`life.zig:73`），16 万点下是首要瓶颈；模拟代码内嵌 GL 调用导致无法无头运行；107 处 TODO，地质/陨石/OpenCL 均为死代码或过期实现，且物理量纲与阈值不统一，不可当作可信气候模型直接套用。
- 另需注意：任务池每帧为每个分块堆分配 `Job` 与闭包参数（作者 TODO 改 FixedBufferAllocator，`planet.zig:1471`）；`EventLoop.events` 非原子读取；存档路径硬编码 `saves/abc` 且无读档、主菜单 Load/Settings 为空壳。

## 独特亮点（其他项目没有的）
- 用维恩位移反推恒星温度决定植被吸收波长与颜色（`planet.zig:1411-1418`）；温室项与理想气体分压/RH 模型虽粗糙但概念完整；`SimulationOptions` 为 `extern struct` 预留 OpenCL ABI；Arena + 双缓冲 + SIMD 组合在同类沙盒很少见。
- 开局文字演出（"A long time ago…"）与主菜单实时旋转地球贴图、以及"神迹工具栏 + 单点物理读数"的交互框架，已接近可演示 demo 的完成度，适合作为自研原型的外观与交互基线。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 球面世界优先用细分二十面体而非经纬格，并把"网格/邻居/物理"做成不依赖 GL 的纯数据核，渲染另配适配器。
- 宏微观耦合可先做"每点植被 ↔ 全局 CO2/O2 + 全局太阳参数"这类极简闭环，再扩展文明层。
- 并行更新采用 owner-computes 或每块私有累加器归约，保证确定性与可回放。
- 实体层需稳定 ID、空间索引、延迟增删，避免裸 AoS ArrayList 的查找/删除/扩容陷阱。
- 存档从第一天支持版本号、实体与派生场完整序列化；数学常数与规则尽早外置为数据表，避免重蹈 107 处 TODO 与硬编码参数。

## 局限与未验证项
- 未运行/编译；并发竞争、死锁、`fullLoopTime` 含睡眠均为代码级 [推断]，未复现；未通读 `deps/` 第三方库与 `skybox/sun/entity` 着色器；GitHub 7 个 open issues 与 itch 构建未逐一核对；README 的 "civilizations/解锁神迹" 与源码不符，一律以源码为准。

## 关键源码路径
- `src/simulation/planet.zig:238-405` — 行星生成与 GPU 布局
- `src/simulation/planet.zig:716-880` — 温度模拟
- `src/simulation/planet.zig:951-1184` — SIMD 水/汽/风/降水
- `src/simulation/planet.zig:1454-1629` — 模拟阶段与任务调度
- `src/simulation/life.zig:72-231` — 兔子 FSM AI
- `src/loop.zig:12-204` — Job/EventLoop
- `src/utils.zig:66-195` — IcosphereMesh
- `src/states/play.zig:1073-1137` — 存档
- `src/shaders/terrain.fs:1-158` — 地表与数据视图
- `src/shaders/postprocess.fs:32-104` — 大气散射

## 置信度与推荐精读指数
- 置信度：高（核心 Zig 源码 20+ 文件全文精读、逐行核对；未运行验证） | 精读指数：★★★★☆（气候/网格/并行设计极具参考价值，但需甄别原型级缺陷） | 原文报告：`reports/05-stella-dei/REPORT.md`（约 11500 中文字符，含 15 章 + 十个架构自测问题）
- 配套材料：`APPENDIX.md`（字段表/常量表/公式伪代码/80 条锚点/深读札记）、`ESSENCE.md`（15 条精华卡）、`READING_LOG.md`（逐文件台账）、`notes/`（3 篇 implemented + 1 篇 rejected 决策笔记）、`EXTRA_INDEX.md`（额外文档索引）。
