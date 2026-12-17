# I2 wb_data 审校摘要（5c713d1）

结论：**有条件通过**；8.0/10；**P0×0、P1×5、P2×12**。详版 `synthesis/qa/impl-review-i2-wbdata.md`。

复核：fmt/clippy/`test --workspace`/`test -p wb_data --release` 全绿（51 测试＋1 doctest）；release 基准复跑吻合（500/5000 6.90µs、1000/20000 28.4µs、TagNormalized 6.40µs；加载 +1–6% 噪声）；`merge-tree main feat/i2-wbdata` 零冲突，合并树 `--locked` 测试全绿；47+40 原子、45E+18W、阶段 0–5、复合倒排/周期桶/编译求值/pair_cache、三层哈希均真实；§7.6 ≤5µs 未达如实披露。

- P1-1：原子集=原型 47+40；20 章 HasFlag/HasTrait/InShade/EventArg 比较与 7 个效果原子缺失未披露；事件 key 未规范化；缺无 subject 标签告警。
- P1-2：RecipeDef/GoodDef/BiomeDef/PowerDef/Reaction/SpeciesPrototype 为自拟占位，与 03/07/08/20/21 章定稿不一致且报告未披露。
- P1-3：阶段 2/3 Patch 在 resolve 前作用于原始定义 → 继承字段/继承标签/变体 id 不可补丁；与阶段表相反。
- P1-4：ron 0.8.1 / serde、blake3 未精确锁，未按 TOOLCHAIN（ron=0.12.3、serde_ignored 等）；main CI deps 门禁必失败（20 个三方包＋wb_data 白名单）。
- P1-5：finish_parsed 空文件集算哈希、load_sources 重复算 data/rule_hash；直接调 finish_parsed 的 source_hash 错误；bench 绕开真实加载。
- P2 要点：字段类型差、wb_api/Layer 同名异义、deny_unknown_fields 非 serde_ignored、Log 缺 faith、随机流未对齐、Index 非 Sync、run_smoke 重试与 panic helper、data_hash 口径夸大、报告「1513」笔误且基于 R0 v0.2、Patch 命名/账本差、缺 proptest、TagNormalized 合成相关性。

合并：建议 `fix/toolchain-docs`（CI 依赖授予）→ `feat/i2-wbdata`（补 P1-3/4/5、报告升 v0.3）→ `feat/i2-wbmod`。INBOX 已追加 1 条。
