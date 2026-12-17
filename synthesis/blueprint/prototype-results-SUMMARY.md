# 原型结果摘要（2026-12-17）

环境：i7-12700H（14C/20T，24MiB L3）/15.8GiB/Win11/rustc 1.100.1；日志见 `prototype/*/results/`，明细见 `prototype-results.md`。

## sim-core（3 次中位；11 单测过）
- CA 1024²/2048² 全量 1.79/7.74 ms/tick；脏块跳过 静止 2.1/8.1 µs、笔刷 80/124 µs、动态 0.41/0.98 ms、降雨 0.77/1.54 ms（最高 57×）；与全量/并行逐字节一致；并行 2/4/8/20 线程 1.60×/2.9×/4.9×/6.7×。
- 空间哈希 10 万点查询 1.0–1.1 µs（朴素 81 µs）；插入 33 ns。A* 256²：短距 median 8.6 µs（扩展 P50/P95 72/220）、长距 381 µs（扩展中位 2525，944/1000 超 384）；流场 1.96 ms、回溯 0.5–0.8 µs。
- RNG PCG32 109 ms/1e8；存档 10 万实体 5.34 MiB：编解 1.22/1.38 ms，FNV 校验另 5.52 ms；bincode 1.54/2.32 ms。调度 100 万条：全量 0.705 ms、相位分组 0.103 ms（6.3×）。
- 结论：2048² 全量 CA 占 8 ms 预算 96% → 须活跃块+远区积分；A* 384 只适短线，长线用流场；校验改 CRC/blake3；分频错峰须配相位分组。

## script-bench（rhai 1.27 / wasmi 2.0.6 / wasmtime 51；同一整数 think，131072 输入与真值全一致；3 次中位）
- 单次调用（含 96 B 视图）：Rhai ≈16–18 µs（≈21 ns/op，最大 ≈744 ops）；wasmi 0.42 µs；wasmtime 0.13–0.15 µs；空函数 0.10/0.074/0.014 µs。
- 每 tick 批量 N=100/1000/4000：Rhai 1.66/16.78/73.50 ms；wasmi 0.049/0.445/1.474 ms；wasmtime 0.0118/0.123/0.573 ms（占 4 ms：Rhai 42%/419%/1837%；wasmi 1.2%/11%/37%；wasmtime 0.3%/3.1%/14%）。
- 0.4 ms 容量：Rhai ≈22–25 次/tick；wasmi ≈810–1080；wasmtime ≈2800–3400。40 实体 think_rate=5（8 次/刻）Rhai 0.13 ms 可接受；200 实体 rate=10（20 次）0.33 ms 占子预算 83%；竞技场 1000 单位/刻 Rhai 16.8 ms 不可行，wasmi 0.445 ms、wasmtime 0.123 ms。
- 加载/实例/内存：Rhai Engine 0.18 ms、compile 74 µs、Scope 0.5 KiB/实例；wasmi Module 7 µs、实例 32 µs、69.6 KiB/实例；wasmtime Module 2.6 ms、实例 10 µs、79.2 KiB/实例（1 页 64 KiB 下限）。wasm 每实体一实例不可行（4000≈272/309 MiB），应共享实例+每实体 64 B 状态区。
- 限额：Rhai 10k/50k ops 对 think 无影响，spin 0.21/1.08 ms 报 ErrorTooManyOperations；wasmi fuel 稳态 745–883，spin 4.6/23.7 µs 内 OutOfFuel，但默认 LazyTranslation 每个 Engine 首调额外 +2905 fuel（预算 1000 会误杀；Eager 加载 45–57 µs 或预热消除）；wasmtime fuel 658–784，spin 3.3/11.1 µs，首调无异常。
- 结论：Rhai 仅适点缀档（≤~20 次/tick）；规模化/竞技场选 wasm（wasmi 确定性默认、wasmtime 可选加速），共享整数/定点 ABI，每调用+每 tick 双层预算，记录运行时版本。未测 Luau/LuaJIT/QuickJS、真实 WorldView 构造、host 导入、多线程分区、跨平台逐位一致 `[待验证]`。
