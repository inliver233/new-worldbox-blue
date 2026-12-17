# Agent Note: 否决“分块并行直写共享双缓冲”的同步方案

Status: rejected — 跨块写-写竞争导致非确定性，且无法满足回放与多人扩展需求

## Problem

Stella Dei 的 `Planet.simulate` 每步提交 `min(threads.len, 32)` 个按点分块的任务，各块把邻居传热、径流、水汽平流与植被扩散直接累加进共享的 `newTemperature`、`newWaterMass`、`newWaterVaporMass`、`vegetation` 数组（`repos/05-stella-dei/src/simulation/planet.zig:791, 1165, 1373, 1434`）。双缓冲保证了“读旧缓冲、写新缓冲”，看起来线程安全，于是成为最省事的并行方案。自研项目评估是否照搬这一做法。

## Proposal

（冻结的提案，仅作反面记录）在自研的球面模拟核中沿用“按索引连续分块 + 每块直写共享 `new*` 数组 + 末尾 swap”的模式：每个 worker 取一段 `[start, end)` 处理温度传导、径流、植被扩散，写邻居时直接 `newArr[nb] += delta`，主线程等待全部完成后 `std.mem.swap`。理由是无需额外内存、代码与单线程版几乎一致、Stella Dei 已用它跑到 16 万点。

## Alternatives considered

- **每块私有累加器 / 归约**——每个分块只写自己的 `newArr[i]` 完整值；邻居增量写入该块的私有 delta 缓冲，屏障后按索引归并。这会增加一次 O(N×6) 的归并写，但结果与线程调度无关，可确定性回放；因此否掉“直写共享缓冲”。
- **owner-computes（按目标格收集贡献）**——每个分块只负责更新自己的顶点，反向读取 6 邻居的旧值计算流入/流出。无需归并，最干净，但邻居关系在径流里是“按水位差”的双向判断与 `sendWater` 向邻居写回，需要改写成通量对（flux pair）形式；评估后认为可接受，作为首选替代实现。
- **单线程 SIMD 优先**——Stella Dei 的水/温度循环本身已向量化（`src/simulation/planet.zig:970-1020`），单线程 + SIMD 在 16 万点时可能已够用，并行只是锦上添花；最强论据是彻底避免竞争与任务池复杂度。但若后续扩大到 n=8/多物种，仍需要并行；因此保留 owner-computes 作为并行路线，而不是把“共享直写”合法化。
- **回放一致性靠“容忍微小差异”**——最强论据是沙盒不是竞技游戏。但 Stella Dei 自身 `SimulationOptions.timeScale` 注释已承认高倍率下“lots of bugs”（`src/simulation/planet.zig:687`），而写竞争会让同一 seed 跑出不同结果，存档与调试都失去基准；因此不接受。

## Risks

- 若重提“直写共享缓冲”，必须同时满足：所有被写索引与分块区间严格属于同一块（需要证明邻居哈希不越界）、或加入原子操作并接受确定性质疑；目前两者都不满足。
- 否决该方案的原因来自静态代码与并发语义分析，未在 Stella Dei 上实测线程竞争频率 [推断]；若改为单线程执行则本否决不适用——单线程下双缓冲仍成立，这也正是自研首版保留的形态。
- 重访条件：自研团队明确放弃确定性/回放，且通过基准证明 owner-computes 的归并开销不可接受时，再评估本方案。
