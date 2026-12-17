# I2 wb_data 实现审校摘要（5c713d1）

结论：**有条件通过**；总评 **8.0/10**；**P0×0、P1×5、P2×12**。详版 `synthesis/qa/impl-review-i2-wbdata.md`。

复核：worktree 内 `fmt --check`、`clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test -p wb_data --release` 全绿（wb_data 51 测试＋1 doctest）；release 基准复跑与报告吻合（500/5000 6.90µs、1000/20000 28.4µs、TagNormalized 6.40µs；加载 +1–6% 噪声）；`merge-tree main feat/i2-wbdata` 零冲突，合并树 `--locked` 测试全绿。DSL 47+40 原子、45E+18W 码、阶段 0–5、复合倒排/周期分桶/条件编译/pair_cache、三层哈希均真实实现；§7.6 ≤5µs 未达如实披露。

- **P1-1**：47+40 原子=原型子集；20 章 §3.2/§3.7 的 `HasFlag/HasTrait/InShade/EventArg==STR` 及 7 个效果原子缺失未披露；事件 key 未规范化为 `(EventKind, SymbolId)`；无 subject 标签约束告警未接入 validate。
- **P1-2**：`RecipeDef/GoodDef/BiomeDef/PowerDef/Reaction/SpeciesPrototype` 为自拟最小 schema，与 03/07/08/20/21 章定稿（如 `facility/work_ticks/spoil_ticks:Option`、ItemDef 22 类、BiomeId 26）不一致，报告未披露为占位。
- **P1-3**：阶段 2/3 Patch 在 `resolve_creatures` 之前作用于 `creature_raw` → 继承字段/继承标签/变体 id 无法打补丁，与阶段表相反。
- **P1-4**：`Cargo.toml` 为 `ron="0.8"`（0.8.1）/`serde="1"`/`blake3="1"` 未精确锁；TOOLCHAIN 要求 `ron="=0.12.3"`、`serde="=1.0.230"`、`serde_ignored/serde_path_to_error/thiserror`，`blake3` 归 wb_core；main CI `deps` 门禁必失败（20 个第三方包 + wb_data 直接依赖白名单）。
- **P1-5**：`finish_parsed` 用空文件集算哈希、`load_sources` 重复算 data/rule_hash（20k ≈+71ms）；直接调 `finish_parsed` 得空 `source_hash`；bench 绕开真实加载路径。
- **P2 要点**：类型细节差（lifespan/priority i32/BrainModel/Spores/Myth 等）；wb_api 内容 ID/Layer 同名异义；未读字段用 deny_unknown_fields 非 serde_ignored；Log 缺 faith、Spread rumor；随机流未对齐 stream/PLANNING；Index 含 RefCell 非 Sync；run_smoke salt 重试与 panic helper；data_hash 口径夸大；报告 1513 笔误/基于 R0 v0.2/未列上述缺口；Patch 命名/账本差；缺 proptest/回归；必填集与 TagNormalized 合成相关性。

可合并性：零冲突，合并树编译/测试全绿；建议顺序 `fix/toolchain-docs`（CI 依赖授予表）→ `feat/i2-wbdata`（并做 P1-3/4/5 补丁、报告升 v0.3）→ `feat/i2-wbmod`（基于 5c713d1）。INBOX 已追加 1 条。
