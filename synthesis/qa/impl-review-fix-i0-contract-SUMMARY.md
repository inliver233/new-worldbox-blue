# fix-i0-contract 审校摘要（430f991）

结论：有条件通过；P0×0、P1×1、P2×6。详见 synthesis/qa/impl-review-fix-i0-contract.md。
复核：fmt/clippy/test（wb_core 119）、bench 28、CI deps/unsafe 门禁、FNV 向量复算均通过。
P1-1：SlotMap::compact() 截断后 insert 世代重置为 1，旧 SlotKey(index,1) 复活指向新值（违背文档、T-01 测不出）；保留尾部世代下界供追加沿用并补回归测试。
P2：docs 引 R0 v0.2（盘上 v0.3）；SystemId 行数 70/71（实 74=核心 73+MOD）；提交主题 90 字符>72；报告单测 7 实为 8、基准小偏差；Q12 参考同构；compact 措辞。
合并：先 feat/i1-wbapi 再本分支；仅 wb_core/src/lib.rs 冲突（保留 i1 行并入 slotmap 行）；P1-1 合入前修。
