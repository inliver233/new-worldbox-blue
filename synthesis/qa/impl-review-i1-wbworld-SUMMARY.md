# I1 wb_world 实现审校摘要（9f9c76d）

结论：**有条件通过**；总评 **8.8/10**；**P0×0、P1×2、P2×10**。详版 `synthesis/qa/impl-review-i1-wbworld.md`。

复核：worktree 内 fmt/clippy/test 全绿（`wb_world` 56 测试＝47 单测＋8 集成＋1 doctest；`wb_core` 87＋4）；零第三方依赖、`forbid(unsafe_code)`、库路径无 unwrap/浮点/HashMap/墙钟。独立编译复核尺寸：`TerrainBase` 16/4、`ChunkHot` 16384、`ChunkMeta` 152、`Chunk` 16536、`EcoDynamic` 8200、`ElemChunk` 4096、`ElemMoved` 128，全部吻合 R0 v0.2 §1。基准 3 次可复现（分配 5.1–5.8/20.2–21.4 ms、块主序 0.8–1.4/2.9–3.4 ms、`refresh_active` 0.012–0.015/0.048–0.049 ms），校验和与 `revision=5120` 独立复算一致，未超预算。**32×32 块结论正确**：R0 `C-01/K-01/INV-02` 与 PB §3.1 均冻结 32×32（`ChunkHot` 16 KiB），64×64 仅 `ECO_BLOCK`；任务书 64×64 有误，报告 §8 已诚实说明。

- **P1-1**：`Chunk/WorldGrid::set_water(...,0)` 不清/不拒既有 `flags.FRESH`，可经唯一写入口制造违反 `C-01/INV-04` 的非法格且无事务兜底（`chunk.rs:378-384`、`grid.rs:340-344`、测试 `grid.rs:1002-1016`）。修法：自动清 `FRESH` 或返回 `Err(FreshWithoutWater)`，并更新报告 INV-04 行、补测试。
- **P1-2**：缺属性/随机种子测试（R0 `INV-03` 与 IMPLEMENTATION_PHASE_PLAN I1 明列；现仅固定向量）。修法：零依赖 std-only xorshift 性质测试（随机写序列 `validate_all==Ok`、dirty 位/`revision`/活跃集与暴力 3×3 膨胀对照等）。
- **主要 P2**：`Chunk` 公开 `local` 索引 setter 缺 `# Panics`；R0 `C-01/K-05` owner 模块路径（`terrain` vs `chunk`）；`WorldGrid` vs R0/ARCHITECTURE 的 `WorldMap` 命名；Eco 尺寸断言过松；`MemoryStats` 漏计生态槽位 Vec 2–8 KiB；报告“3 次采样”与 example 5/7/5/7 不一致且 checksum 未断言；`ChunkMeta` 2 B 隐式 padding；报告 §6 INV 表述偏乐观/§0 `SystemId` 74 行笔误，`world_hash` 需规定全零块规范化（与 INBOX 已知冲突一致）；`WorldGrid` 缺 `last_tick` 可写口且 `clear_dirty` 命名歧义；提交信息 `impl(I1)` 不合 Conventional Commits。

可合并性：仅改 `crates/wb_world/**` 与 `docs/I1_WBWORLD_REPORT.md`，与 `fix/i0-contract`、`feat/i1-wbapi`、`feat/i2-wbdata`、`feat/i3-wbsim` 无文件路径重叠；合并后重跑门禁即可。
