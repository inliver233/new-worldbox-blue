# I0 实现审校摘要（393da1a）

结论：**有条件通过**；P0×3、P1×8、P2×8。详版 `synthesis/qa/impl-review-i0.md`。

复核：fmt/clippy/test 全绿（91 测试）；零第三方依赖、无 unsafe；核心向量独立复算吻合。

- **P0**：① SystemId 53 项连续编号 vs `CONTRACTS-R0` 64 行十六进制表：缺 29（含 `MOD`）、自造 18、别名 6，缺 `FreqSpec/due`；② `derive_seed/stream` 参数/顺序/算法异于 R0，`salt` 宽度不一，`world_seed^sys` 致 `(135,AI)` 与 `(134,JOB)` 混叠；③ `EntityId/SlotKey/OrderKey` 与 R0 `PermId/Handle/OrderKey` 布局不符。
- **P1（8）**：docs 仍称 R0 未落盘、crate 10 vs 14；工具链未钉 1.100.1、CI 无 `--locked`；CI 缺依赖 job、unsafe grep 误报；`Pcg32` 无 `from_state`；SlotMap 无压实且 `capacity()` 名实不符；`StateHasher` 与 `blake3` 冲突；无 benches；缺属性/反例测试。
- **P2（8）**：Q12 API/文档瑕疵；`SIN_LUT[128]≠0`、`fast_ln` 近 1；`wyhash_light("",0)==0` 哨兵；`OrderKey` 允许 `NONE`；提交规范/许可证/DEV 口径。

**I1 前置**：先派发 `fix-i0-contract` 闭合 P0 与 P1-1…6，再启 `I1-wbapi`（R0 TYPE-01…22）与 `I1-wbworld`（`WORLDGEN` 子种子、TerrainBase 16B、基准）。
