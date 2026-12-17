# I4 wb_save 审校摘要（77c7fb7）

结论：**有条件通过**，8.3/10；**P0×0、P1×3、P2×15**。详版 `synthesis/qa/impl-review-i4-wbsave.md`。

复核全绿：fmt/clippy/test（43+9+2=54）；基准复跑与报告一致（1024² 5.47 MiB，写 57.3/读 52.0/校验 13.3/hash 22.3 ms；2048² 239.9/205.3/55.4/90.2 ms；回放 0.0687 ms/tick；迁移 0.100 ms）；零依赖、无 unsafe；段表/子区对齐 R0 §3.4。

P1：① `terrain.rs:339` RLE `pos+len` 溢出 panic；② `decode_18a` 宽高无上限，160 MiB 档可致 32 GiB 分配；③ 缺 `HashCadence`，文档称 StateHash 每 50 tick 且 `compute` 为全图哈希，有违 M-08-2 风险。

主要 P2：`in_world_hash` 标记与 R0/实现不符；仍引 R0 v0.2；段 version 不校验；`PartsHash` 与 main `wb_api`（8×32 B）冲突；21/22 标 Real 实为透传；replay 不验 build_hash、大 tick 可挂起；大图往返无事件；缺 golden；open#1 与零依赖门禁不符。

可合并性 PASS：仅动 wb_save/**＋报告＋Cargo.lock 1 行；临时合并 main 后 54 测全过；合并后需统一 StateHash/PartsHash/Command 到 wb_api 并修 P1。已追加 INBOX 1 条。
