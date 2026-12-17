# Agent Note: 用块元胞自动机与四相位步进网格在 GPU 片元着色器上并行更新落沙场

Status: implemented

## Problem

传统逐格顺序落沙模拟必须按固定顺序读写邻居，天然串行：纯 JS 约 100×100、WASM 约 300×300 就到顶，Web 端无法得到足够大的可交互场地。需要一种每格更新彼此独立、能直接映射到 WebGL 1.0 片元着色器“对纹理做 map”的 CA 规则形式，且不能依赖原子操作、动态循环或计算着色器。

## Decision

1. 采用块元胞自动机（BCA）：每步以对齐的 2×2 块为单位应用“图案 → 结果”规则，块内 4 格读取同一结果矩阵的各自列，块间不重叠，因此无写冲突。规则表在 `src/rules.rs:23-61`，手写 9 条、由 `with_symmetry`（`src/rules.rs:14-21`）自动补镜像共 18 条。
2. 用四相位步进网格轮换块锚点的奇偶类：`timedGridIndex` 按 `time_step mod 4` 对 `gid∈{1..4}` 做恒等 / 1↔4,2↔3 / 1↔3,2↔4 / 1↔2,3↔4 四种置换（`shaders/compute.frag:72-122`），`gridIndex` 以翻转 y 后的坐标奇偶定 `gid`（`shaders/compute.frag:46-69`），`neighborhood` 按 `gid` 取四个偏移（`shaders/compute.frag:124-175`）。
3. 邻域打包为 `mat4` 四列，规则扫描用 `pattern == nh` 比较（`shaders/compute.frag:189-226`）；未匹配时用 `nh * vectorId(gid)` 取回自身列保持不动；命中时按 `gid` 取 `rules` 纹理同偏移的结果列。
4. 每帧 `Render::frame` 依次跑 update（`temp_fb`→`state_fb`）、copy（`state_fb`→`temp_fb`）、display（`state_fb`→画布）三个全屏 pass（`src/lib.rs:208-269`），状态纹理为 RGBA FLOAT（`src/lib.rs:163-169`），相位与 uniform 由 `src/lib.rs:209-229` 传入。

## 约束与代价

- GLSL ES 1.00 要求循环上界为常量，因此规则扫描硬编码 `MAX_RULES_TEXTURE_SIZE = 512.`（`shaders/compute.frag:20-21,194-197`），规则数上限约 255 条。
- 规则匹配依赖浮点值精确相等；编码 `(idx+0.5)/n`（`src/cell.rs:29-32`）同时充当调色板 texel 中心坐标，换取 display 查表精确，但跨平台过滤/精度需谨慎（`shaders/display.frag:12-17`）。
- 无活性块跳过，全图每格每步都做 4 次邻域采样和线性规则扫描。

## Alternatives considered

### Why not 传统顺序 CA（CPU/JS 或 WASM）？

顺序规则依赖读写顺序，单线程场地上限小（作者自述约 100×100 / 300×300，`text:10-16`），且无法利用 GPU 的海量片元并行；但它能表达需要顺序裁决的规则（如多物质优先级、比重交换），本项目的 BCA 只能表达“整块变换”。WorldBox-like 若要存档/确定性/实体耦合，仍应以 CPU 顺序 CA 为主。

### Why not 把场地切段后多线程并行（Noita 式）？

作者在 `text:17-19` 记录了该方案：切段并行会引入边界同步与复杂调度，在当时的 WebAssembly 线程支持下达不到可用性；BCA 用块划分从规则层面消除依赖，不需要显式分段与锁。

### Why not 用 WebGL2/WebGPU 计算着色器？

项目目标是“最大可移植性”（`README.md:3`），WebGL 1.0 覆盖最广（含旧 iPhone），且作者已有 GLSL 片元着色器经验；代价是常量循环上界、无 `texelFetch`、无整数存储纹理与共享内存，规则数与性能受限。

## Consequences

- 收益：整场一步变成一次全屏 `map`，可处理远大于 CPU 方案的画布；状态与渲染解耦（`shaders/display.frag` 可独立替换）；规则是数据，新增沙规则不用改着色器。
- 代价：规则数受 512 常量与线性扫描限制；无法表达非守恒或需要顺序的规则；“一块一规则”对规则作者有整块一致性约束；GPU 无法打印/断点，调试需借 CPU 参考实现（见 [CPU 参考实现笔记](../testing/2026-12-17-cpu-reference-field-for-shader-parity.md)）。
- 后续演进方向（未落地）：规则分层匹配、活性块跳过、交换 FBO 去掉 copy pass、迁 WebGL2/WebGPU。
