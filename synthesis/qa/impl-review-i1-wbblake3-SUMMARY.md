# I1 `wb_core::blake3` 实现审校摘要（task `i1-wbblake3`，commit `af70113`）

**结论：通过（Pass），建议直接合入；总评 9.2/10；P0×0 / P1×0 / P2×10。** 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbblake3`，分支 `feat/i1-wbblake3`，commit `af70113`，实际合并基 **`1736fc8`**（任务书写的 `85801d1` 不准确；`main` 审校时为 `68ad7c2`）。改动 5 文件 / +1693 −19：新增 `crates/wb_core/src/blake3.rs`（1365 行）、`crates/wb_core/results/blake3_run1.txt`、`docs/I1_WBBLAKE3_REPORT.md`；改 `hash.rs`（Digest32 桥接/`hash_bytes`/`StateHasher::{write_digest32,finish_digest32}`）与 `lib.rs`（`pub mod blake3` + 导出）。未改依赖/`Cargo.lock`/其他 crate。

**通过项**：算法逐项对齐 BLAKE3 规范（IV、G 旋转 16/12/8/7、7 轮＋置换 `[2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8]`、64 B 块/1024 B chunk、`CHUNK_START/END/PARENT/ROOT/KEYED_HASH/DERIVE_KEY_CONTEXT/DERIVE_KEY_MATERIAL`、64 位计数器/block_len、小端、父节点 `counter=0,block_len=64`、54 槽 CV 栈、根输出 `block_counter`+`ROOT`）；增量任意切分=一次性、`finalize`/`finalize_xof` 纯函数且可继续 update、XOF 跨块分片一致、keyed/derive_key 齐备；与 R0 v0.3.1 `C-02/SYS-0086`/`C-03/CRATE-01`/`C-03/TYPE-17` 及 `DEV_STANDARDS.md` §4.5 一致（§2.4 `HASH-01` 为 RNG 派生规则，无冲突）。**105 条官方向量确实在跑且 35×3 全过**：仓库内经代理下载官方 `test_vectors.json`（31,922 B，SHA-256 `dcb91ea8…f624`，与报告一致），Node 脚本逐条对照 `blake3.rs` 内嵌常量 **105/105 一致**；净室 Python 参考实现先过 105/105 官方向量，再独立复算 `""`=`af1349b9…3262`、`"abc"`=`6437b3ac…9d85`、`"hello world"`=`d74981ef…9e24`（含 64 B XOF）、65536/65537/131072/1048576 B 与 16 MiB 摘要（`869b1292…9579`），与本实现/内嵌/基准逐字节一致。性能复跑（release，单线程）：1 MiB **880.7 MiB/s**（1.135 ms）、16 MiB **877.2 MiB/s**（18.240 ms），落在报告 874–899 区间；对照官方 crate 差距报告已定性注明（同机上轮实测官方 `blake3 1.8.9` 3729 MiB/s ≈ 本实现 4.2×，未引入 SIMD）。测试实测：`blake3.rs` 11 常规+1 ignored 基准、`hash.rs` +2 桥接、2 doctest；边界 1024/1025/2048/2049/65536/65537、finalize 后 update、Digest32/StateHasher 桥接均覆盖。`#![forbid(unsafe_code)]`、零第三方依赖、无用户可控 panic 路径、`fmt` 0、`clippy --workspace --all-targets --locked -D warnings` 0、`cargo test --workspace --locked` **35 suites / 482 passed / 0 failed / 1 ignored**（与报告一致）；worktree clean，未改 game 仓库/未做 git 写/未访问 `repos/`。

**P2（均不阻断合并）**：
1. 报告测试计数笔误：`blake3.rs` 实为 11 常规+1 基准、`hash.rs` 既有 13（非 11）+新增 2 → 新增常规 13（非 12），`docs/I1_WBBLAKE3_REPORT.md:12,62,79` 三处自相矛盾。
2. `wb_save::blake3`（469 行）仍是重复临时实现，输出同口径；另开任务改为薄封装 `pub use wb_core::blake3::{Hasher, OUT_LEN, hash}` + 保留 `hex`（`wb_save` 金样/测试不变）。
3. 未合并分支 `feat/i1-wbhash`（`c063d99`）带第三份 BLAKE3 副本（`wb_world/src/hash/blake3.rs`）：**先合 `i1-wbblake3`**，合并/重做 `i1-wbhash` 时删除该副本，改用 `wb_core::hash::Blake3Hasher`/`wb_core::blake3::hash`（输出不变）。
4. `main` 上 `wb_world::gen::hash::Hasher256`（`85801d1`）仍是草案哈希：另开任务切 `wb_core::blake3`，bump `GEN_VERSION` 2→3 并重录 `gen_check.txt`/`gen_hash_p1/p2.txt` 金值。
5. 历史文档仍写“blake3 待引入/占位”（`ARCHITECTURE.md:126,216`、`DEV_STANDARDS.md:72,87,208`、`I1_WBAPI_REPORT O-16`、TOOLCHAIN D-18）→ 合并后更新。
6. keyed/derive XOF 只验 32 B（hash 模式验 131 B）；7. `ChunkState::update` 不可达 `.expect`、`push_stack` 理论栈界可加 `debug_assert`；8. keyed 密钥未清零（报告 open#5 已述）；9. `finish_digest32` 命名误用风险（已文档化非内容哈希）；10. 官方 crate 性能对照未同机实测（建议补实测引用）。

**可合并性**：`git merge-base main af70113 = 1736fc8`；`1736fc8..main` 对 `wb_core` 零改动，且 main 改动文件（`wb_headless`/`wb_sim/econ`/`wb_world/gen`/docs）与本提交 5 文件零重叠 → **无冲突直接合并**。合并后建议更新上述文档/O-16，并排 `wb_save` 切换、`wb_world::gen` 切换、`i1-wbhash` 去重（详见长报告 §9）。

详版：`synthesis/qa/impl-review-i1-wbblake3.md`（含独立验证附录 §12）。
