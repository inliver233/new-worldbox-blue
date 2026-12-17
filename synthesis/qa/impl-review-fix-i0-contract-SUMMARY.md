结论：有条件通过；P0×0、P1×1、P2×6。详见 synthesis/qa/impl-review-fix-i0-contract.md。
复核：fmt/clippy/test（wb_core 119）、bench 28、CI deps/unsafe 门禁、FNV 向量复算均过。
P1-1：SlotMap::compact() 截断后 insert 把世代重置为 1，旧 SlotKey(index,1) 复活指向新值，T-01 测不出；保留尾部世代下界供追加沿用并补测试。
P2：docs 引 R0 v0.2（盘上 v0.3）；SystemId 写 70/71 行（实 74=核心 73+MOD）；提交主题 90>72 字符；报告单测 7 实为 8、基准小偏差；Q12 参考同构；compact 措辞。
合并：先 feat/i1-wbapi 再本分支；仅 wb_core/src/lib.rs 冲突；P1-1 合入前修。
