# Agent Note: 行星场模拟采用 ico-sphere 六邻域与 SoA 双缓冲

Status: implemented

## Problem

`Stella Dei` 的目标是在一颗 3D 球面上模拟温度、液态水、水汽、风、植被与生命，并让玩家实时看到自己调节太阳常数或地形后的结果。若用 UV 球布点，两极顶点过密，扩散模拟会失真；若用斐波那契格点，点均匀但不连通，无法直接形成邻接关系；若用传统三维网格，球面边界和内存开销又不可接受。同时，多线程按点分块更新时，必须保证同一 tick 内所有点基于同一份旧状态读取，否则结果随线程划分方式漂移。

## Decision

1. **拓扑**：`Planet.generate` 使用细分二十面体（icosphere）生成球面点，`utils.zig` 的 `IcosphereMesh.subdivide` 通过 `AutoHashMap(IndexPair)` 去重边中点并归一化到单位球面；`computeNeighbours` 扫描三角形索引，为每个顶点建立最多 6 个邻居的 `[][6]u32` 表，空槽用“指向自身”表示。
2. **尺度换算**：所有扩散公式统一使用 `meanPointArea = 4πr²/N` 与 `meanDistance = sqrt(meanPointArea)`（`planet.zig` 的 `getMeanPointArea`、`simulateTemperature`/`simulateWater` 中的局部常量）。
3. **数据布局**：采用 SoA，温度、水、水汽、植被、降雨、海拔、风速等各为独立切片，核心数组按 `VECTOR_ALIGN` 对齐；`simulationArena` 统一分配与释放。
4. **双缓冲**：温度、液态水、水汽各有 `new*` 缓冲；每个 tick 先把新缓冲初始化为旧值，阶段内只读旧数组、只写新数组，阶段结束 `std.mem.swap` 交换。
5. **固定阶段顺序**：`Planet.simulate` 按 `温度（并行分块）→ swap → 水/风/降雨（并行分块）→ swap → 生命 AI（单线程加锁）→ 植被（并行分块）` 执行，每阶段用最多 `min(线程数, 32)` 个 `Job` 按点连续切块并全部 `wait`。
6. **SIMD 边界**：水循环用 `@Vector(VECTOR_SIZE, f32)` 手写向量化，温度主循环保持标量；`sendWater` 跳过同一向量内部点对点的传输以防丢水。

## Alternatives considered

- **UV 球布点**：实现最简单、纹理坐标天然，但作者在 devlog 中指出两极顶点过密，不适合扩散模拟而放弃。
- **Fibonacci 格点**：点间距最均匀，但只有离散点、没有三角形连接，难以做游戏渲染需要的三角网格；作者研究数日后改用 ico-sphere（自述“实现 ico-sphere 不到一小时”）。
- **Navier-Stokes / 粒子流体**：物理上更真实，源码注释与 devlog 都承认这是“更正确”的方向，但计算代价过高、会挤压玩法开发，作者 2022-05 尝试切换后于 06-04 回退，并在 GitHub issue #3 中明确“水保持平面层近似，粒子模拟太贵且基本无用”。
- **OpenCL GPU 温度内核**：可把温度模拟卸载到显卡，但 Windows 上表现差（注释称测试时疑似缺 DLL），且内核与 CPU 版逐渐失同步，最终以 `USE_OPENCL = false` 禁用。
- **单缓冲原地更新**：省内存、少一次拷贝，但多线程分块时读写依赖不确定；被双缓冲方案取代。

## Consequences

- **收益**：六邻域让热传导、分水、放风、植被扩散都退化成 6 次邻居循环，公式与并行分块共用一个尺度；双缓冲保证同一 tick 的更新与线程数无关。
- **代价与已知上限**：每类场都要维护旧/新两份数组；icosphere 的 12 个原始顶点只有 5 个真实邻居，依赖“自指空槽”的约定；`getNearestPointTo` 仍是 O(N) 暴力扫描，是生命 AI 与鼠标选点的隐含上限；气压梯度风分支被 `if (false)` 禁用，风系统实际是半成品。
- **重访信号**：当点数升到百万级、或需要真正的多层大气/区域风场时，应重新评估分块 LOD、空间索引与是否恢复 GPU 路径。
