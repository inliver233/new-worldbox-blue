# 原型结果摘要（2026-12-17）

环境：i7-12700H（20T，24MiB L3）/15.8GiB/Win11/rustc 1.100.1；明细见 `prototype-results.md`。

## sim-core（3 次中位）
- CA 1024²/2048² 全量 1.79/7.74 ms/tick；脏块跳过静止 2.1/8.1 µs、笔刷 80/124 µs、动态 0.41/0.98 ms、降雨 0.77/1.54 ms；跳过=全量=并行逐字节一致。
- 空间哈希 10 万点查询 1.0–1.1 µs；A* 256² 短距 8.6 µs、长距 381 µs（944/1000 超 384）；流场 1.96 ms。
- 存档 10 万实体 5.34 MiB 编/解 1.22/1.38 ms；百万实体调度全量 0.705 vs 相位分组 0.103 ms。
- 结论：2048² 须活跃块+远区积分；A* 384 只适短线、长线用流场；校验改 CRC/blake3；分频错峰须配相位分组。

## script-bench（rhai 1.27 / wasmi 2.0.6 / wasmtime 51；同一整数 think，131072 输入与真值全一致；3 次中位）
- 单次调用：Rhai ≈16–18 µs（≈21 ns/op，最大 ≈744 ops）；wasmi 0.42 µs；wasmtime 0.13–0.15 µs。
- 批量/tick N=100/1000/4000：Rhai 1.66/16.78/73.50 ms（占 4 ms 42%/419%/1837%）；wasmi 0.049/0.445/1.474 ms（1.2%/11%/37%）；wasmtime 0.0118/0.123/0.573 ms（0.3%/3.1%/14%）。
- 0.4 ms 容量：Rhai ≈22–25 次/tick；wasmi ≈810–1080；wasmtime ≈2800–3400。40 实体 rate=5 → Rhai 0.13 ms；200 实体 rate=10 → 0.33 ms；竞技场 1000 单位/刻 Rhai 16.8 ms 不可行，wasmi 0.445 ms、wasmtime 0.123 ms。
- 实例/内存：Rhai Scope 0.5 KiB；wasmi 32 µs、69.6 KiB/实例；wasmtime 10 µs、79.2 KiB/实例；wasm 每实体一实例不可行（4000≈272/309 MiB），宜共享实例+每实体 64 B 状态区。
- 限额：Rhai 10k/50k ops spin 0.21/1.08 ms 报 ErrorTooManyOperations；wasmi fuel 745–883、spin 4.6/23.7 µs 内 OutOfFuel，但默认 LazyTranslation 每 Engine 首调额外 +2905 fuel（预算 1000 会误杀，Eager/预热消除）；wasmtime fuel 658–784、spin 3.3/11.1 µs 正常。
- 结论：Rhai 仅适点缀档（≤~20 次/tick）；规模化/竞技场选 wasm（wasmi 默认、wasmtime 加速），整数/定点 ABI、每调用+每 tick 双层预算、记录运行时版本。未测 Luau/LuaJIT/QuickJS、真实 WorldView、host 导入、多线程分区、跨平台逐位一致 `[待验证]`。
