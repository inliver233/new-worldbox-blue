# fix-i0-contract 审校摘要（430f991）

结论：有条件通过；P0×0、P1×1、P2×6。详见 `synthesis/qa/impl-review-fix-i0-contract.md`。

复核：fmt/clippy/test（wb_core 119 项）、bench 28 项、本地 CI deps/unsafe 门禁、FNV 向量独立复算均通过。

- **P1-1**：`SlotMap::compact()` 截断后 `insert` 世代重置为 1，旧 `SlotKey(index,1)` 复活并指向新值（违背“旧键保持无效”；T-01 模型测不出）。修法：截断前保留尾部“下一世代下界”，追加时沿用，并补回归测试。
- **P2**：docs 仍引 R0 v0.2（盘上 v0.3，表未变）；SystemId 行数误写 70/71（实 74=核心 73+MOD）；提交主题 90 字符>72；报告 slotmap 新单测 7 实为 8、基准数字小偏差；Q12 参考实现与生产同构；compact 措辞。
- **合并**：先合 `feat/i1-wbapi` 再 rebase 本分支；仅 `wb_core/src/lib.rs` 冲突（保留 i1 行+并入本分支 slotmap 行）；P1-1 建议合入前修。
