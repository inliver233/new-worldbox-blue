# `fix-i0-contract` 审校摘要（430f991）

结论：**有条件通过**；P0×0、P1×1、P2×6。详版 `synthesis/qa/impl-review-fix-i0-contract.md`。

复核（worktree 只读）：`cargo fmt --check`、`clippy --workspace --all-targets --locked -D warnings`、`cargo test --workspace --locked`（wb_core 100 单测 + 13 集成/属性 + 6 文档 = 119）全过；`cargo bench -p wb_core` 28 项可跑（StateHasher 5 MiB 6.43 ms > fnv1a_64 4.79 ms > wyhash 1.60 ms）；本地模拟 CI `deps` 门禁（13 包/依赖白名单/禁边/`wb_script`）与 unsafe 扫描通过（0 命中）；FNV-1a 新向量独立 Python 复核吻合。

- **P1-1（阻塞）**：`SlotMap::compact()` 截断尾部槽位后，追加 `insert` 把世代重置为 1，使被截断下标上压实前的旧 `SlotKey(index,1)` **复活并指向新值**（违反文档“旧键保持无效”；“文档测试示例 + insert(100)”即可复现），且 `slotmap_properties.rs` T-01 模型对同键复活是盲的。修法：截断前保留尾部下标的“下一世代下界”，追加时取其值；补回归测试。
- **P2**：① 47 处仍引 R0 **v0.2**，盘上已 **v0.3**（crate/ID/SystemId 表未变，需改版本口径）；② `ARCHITECTURE.md:210`/`lib.rs:17` 写 SystemId“71 行/核心 70 项”，实为 74 行（核心 73 + MOD）；③ 提交主题 90 字符 > DEV §9 的 72；④ 报告“新增单测 7 项”实为 8（总计 +13=100），基准数字与本机复跑 5–30% 偏差且 DEV 6.4 ms vs 报告 6.12 ms；⑤ Q12 属性参考实现与生产 `round_div` 同构、独立性弱；⑥ `compact` 复杂度/分配措辞（BTreeMap O(n log n)、shrink_to_fit 可能重分配）。
- 其余闭合：P1-1/2/3、P1-5(API)、P1-7、P1-8、P2-1/3/5/6(除主题长度) 均与报告一致；P1-6/P2-2/P2-3/ids/rng/sys 部分归 `feat/i1-wbapi`（合并后闭合）。
- **合并建议**：先合 `feat/i1-wbapi`，再 rebase 合本分支；唯一冲突 `wb_core/src/lib.rs`（保留 i1 的 ids/rng/hash/sys 行与示例 + 并入本分支 slotmap 行；勿用“70 项”覆盖 i1 的 73 口径）。P1-1 建议合入前修。
