# Agent Note: 在 WASM 中以场地切段并行扩展落沙模拟

Status: rejected — 切段并行引入边界同步与调度复杂度，且当时 WebAssembly 线程能力不足；改走 GPU 块元胞自动机（见已落地路线）

## Problem

纯 JS 单线程落沙场只有约 100×100，转 WASM 后约 300×300，仍然太小。要扩大场地必须把“每格顺序更新”的计算并行化；当时（项目启动阶段）Web 端可用的并行手段主要是 WebAssembly 线程，而 Noita 演讲给出的经典思路是把二维场地切成若干段、各段分别并行更新。

## Proposal

1. 将 `W×H` 场地切成 `K` 个连续条带/分块，每段交给一个 WASM 线程（或 worker）按传统顺序 CA 规则更新。
2. 段边界保留 1–2 格重叠区；每个 tick 结束时同步边界格（相邻段之间栅栏/交换边界状态），再进入下一 tick。
3. 在 Rust 中实现顺序 CA 规则与分块调度，前端用 Web Worker + SharedArrayBuffer 传递场地。

## Alternatives considered

### Why not GPU 块元胞自动机（最终采用）？

它在规则层面消除跨块顺序依赖：2×2 块内 4 格读取同一结果矩阵、块间不重叠，不需要任何边界栅栏或锁，且直接复用 WebGL 1.0 片元着色器做全屏 map（`shaders/compute.frag:124-175,189-226`）。相比切段并行，实现更短、可移植性更好（WebGL 比 WebAssembly 线程覆盖更广，作者在 `text:17-19` 明确提到当时 WASM 并行“在现状下不太可能”）。局限是规则必须写成整块守恒变换、无法表达顺序裁决（例如多物质交换优先级），而传统顺序 CA 可以。

### Why not 继续优化纯 JS / 单线程 WASM 顺序 CA？

作者自述在 Elm 里撞到性能上限（`text:10-12`），WASM 也只有约 300×300（`text:14-15`）；继续微优化的收益有限，且仍受单线程约束。代价是放弃 GPU 的大规模并行。

### Why not 用 WebGL2 / WebGPU 计算着色器？

项目目标是最大可移植性（`README.md:3`），WebGL 1.0 片元着色器覆盖面最广（作者提到旧 iPhone 6 也可运行，`README.md:47`）；WebGPU 在当时尚未成熟。代价是 WebGL1 的常量循环上界（`shaders/compute.frag:20-21`）限制了规则数。

## Consequences

- 提案被否后，路线转为 GPU BCA：无需线程同步，但放弃了顺序语义与任意物质交互规则；规则匹配成本随规则数线性增长且上限约 255 条。
- 重访信号：如果未来需要支持几十种物质、或需要保留“顺序裁决式”物理（比如沙与水的置换优先级、燃烧蔓延顺序）且仍受 WebGL 平台约束，可重新评估 WebGL2 多 pass 或 WASM + SIMD 分段方案。已落地架构见 [块元胞自动机与步进网格](../../implemented/architecture/2026-12-17-gpu-block-cellular-automata-stepping-grid.md)。
- 教训：先用“是否能从规则层消除依赖”判断并行模型，再决定是否引入线程同步；切段并行只是把串行问题搬到了线程边界。
