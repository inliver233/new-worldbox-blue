# I1 实现审校报告：`wb_core::blake3` 纯 Rust BLAKE3 + `Digest32`/`StateHasher` 桥接（task `i1-wbblake3`，commit `af70113`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbblake3`，分支 `feat/i1-wbblake3`，commit `af70113`（`impl(I1): wb_core pure-Rust BLAKE3 (official vectors), Digest32 bridge + bench`）；实际父提交/合并基 **`1736fc8`**（`merge(I4): wb_save TOC snapshot/world_hash/replay + review fixes`），不是任务书所写 `85801d1`。审校时 `main` 为 `68ad7c2`。`git diff 1736fc8..af70113 --stat`：5 文件 / +1693 −19（新增 `crates/wb_core/src/blake3.rs` 1365 行、改 `crates/wb_core/src/hash.rs` +145、`crates/wb_core/src/lib.rs` +7/−2、新增 `crates/wb_core/results/blake3_run1.txt`、新增 `docs/I1_WBBLAKE3_REPORT.md`）。未改 `Cargo.toml`/`Cargo.lock`/其他 crate。
> 审校方式：只读审查全部源码/测试/报告/基准；在 worktree 内运行 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test -p wb_core --locked`、`cargo test --workspace --locked`、`cargo test -p wb_core --release --lib bench_blake3 --locked -- --ignored --nocapture`（`CARGO_TARGET_DIR=E:\rust\target-review-wbblake3`，未写 C 盘）。仓库**外**目录 `E:/rust/review-wbblake3-vectors/`、`E:/rust/review-wbblake3-tools/` 做独立复核：① 经代理 `127.0.0.1:7892` 从 BLAKE3 官方仓库下载 `test_vectors/test_vectors.json` 并校验 SHA-256；② Node 脚本解析 `blake3.rs` 内嵌常量逐条对照官方 JSON；③ **净室 Python BLAKE3 参考实现**（按规范独立编写，仅用于复核）先过全部 105 条官方向量，再独立计算 `""`/`"abc"`/`"hello world"`、长向量（65536/65537/131072/1048576 B）与 16 MiB 基准摘要。**未修改 game 仓库任何文件、未执行 git 写操作、未访问 `repos/`**（复核后 worktree `git status --short` 为空）。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md`（下称 R0）v0.3.1 `C-02/SYS-0086 HASH`（`:253`）、`C-03/CRATE-01`（`:470`）、`C-03/TYPE-17`（`:545`）、`C-03/SAVE-04/FOOTER`（`:619` 等）、§2.4 `C-02/HASH-01`（`:436-456`）；`game/docs/DEV_STANDARDS.md` §2.3/§2.4/§4.5（`:66-100,207-208`）；`synthesis/blueprint/TOOLCHAIN_DECISIONS.md` D-18/`blake3 =1.8.9` 行；`docs/I1_WBAPI_REPORT.md` O-16；`docs/I4_WBSAVE_REPORT.md` O-16/P2-14；`PERF_BUDGET.md` EV-P14。

---

## 0. 结论与评分

**结论：通过（Pass），建议直接合入。P0×0 / P1×0 / P2×10，总评 9.2/10。**

`crates/wb_core/src/blake3.rs` 是按 BLAKE3 规范实现的纯 Rust 标量版本：IV、G 函数旋转 16/12/8/7、7 轮＋消息置换 `[2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8]`、64 B 块/1024 B chunk/二叉 Merkle 树、`CHUNK_START/CHUNK_END/PARENT/ROOT/KEYED_HASH/DERIVE_KEY_CONTEXT/DERIVE_KEY_MATERIAL`、64 位 chunk/输出块计数器、block_len、逐字节小端均与规范一致；增量 `Hasher::update`、纯函数 `finalize`/`finalize_xof`、`OutputReader::fill`、keyed/derive_key 全部齐全。**105 条官方 `test_vectors.json` 向量确实在单测中运行且 35×3 全部通过**；内嵌常量与官方 JSON **105/105 逐字符一致**；净室 Python 参考实现独立复算 105 条官方向量 + `""`/`"abc"`/`"hello world"` + 65536/65537/131072/1048576 B + 16 MiB 全部一致。基准复跑 1 MiB **880.7 MiB/s**、16 MiB **877.2 MiB/s**（与报告记录的 874–899 MiB/s 区间相符，摘要 `74cb441f…`/`869b1292…` 逐字节一致）。`#![forbid(unsafe_code)]`、零第三方依赖、无 `unsafe`、无用户可控 panic 路径；`fmt`/`clippy -D warnings`/`cargo test --workspace`（482 passed / 0 failed / 1 ignored / 35 suites）全绿。分支基于 `1736fc8`，与 `main 68ad7c2` 在 `wb_core` 上无差异、无文件重叠，**可直接干净合并**。

无 P0/P1。剩余均为 P2（报告计数笔误、`wb_save`=剩余重复实现与后续统一任务、未合并分支 `i1-wbhash` 的第三份副本、main 上 `wb_world::gen::hash::Hasher256` 草案待切、历史文档待更新、keyed/derive XOF 向量只验 32 B、少量加固建议）；均不阻断本提交合入。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 算法/规范一致性（R0 SYS-0086/CRATE-01/TYPE-17 + BLAKE3 规范） | 9.5 | 常量/置换/压缩/树/flags/计数/小端逐项正确；105 官方向量 + 长向量 + 净室复算全过 |
| 2. 增量、XOF、keyed/derive_key | 9.5 | 任意切分=一次性、finalize 纯函数/后可续写、XOF 跨块分片一致、keyed/derive 与官方向量一致；仅 keyed/derive XOF 仅验 32 B（P2） |
| 3. 性能 | 9.0 | 复跑 880.7/877.2 MiB/s（单线程标量），与报告一致；对照官方 crate 差距已在报告与本审注明（约 4–5×，未引入 SIMD） |
| 4. 测试质量与边界 | 9.3 | 11 常规 + 1 ignored 基准（blake3.rs）+ 2 桥接（hash.rs）+ 2 doctest；1024/1025/2048/2049/65536/65537、finalize 后 update、Digest32/StateHasher 桥接均覆盖；报告计数有笔误（P2） |
| 5. 安全/依赖/无 panic | 9.5 | `forbid(unsafe_code)`、零第三方依赖、`Cargo.lock` 未变；索引越界不可达；`expect`/栈索引为不可达理论点（P2 加固建议） |
| 6. 诚实性/open | 9.5 | open 列表如实（无 SIMD/多线程、`wb_save` 未切、`finish_digest32` 非内容哈希、性能受负载影响、密钥未清零、历史文档未改）；仅测试计数与“既有 11 项”笔误（P2） |
| 7. 可合并性 | 10.0 | 合并基 `1736fc8`；`1736fc8..main` 对 `wb_core` 零改动；与 `af70113` 改动文件零重叠 → 无冲突 |
| **总评** | **9.2 / 10** | 无 P0/P1；直接合并，P2 可合并后批次处理或顺带修正 |

### 问题清单（汇总）

| ID | 级别 | 项 | 位置 | 建议 |
|---|---|---|---|---|
| P2-1 | P2 | 报告测试计数与事实差 1/2：`blake3.rs` 实为 **11 常规 + 1 ignored 基准**，`hash.rs` 新增 2 项、既有 **13** 项（不是 11）→ 新增常规合计 **13** 项（非 12），共 14 个新测试函数；报告三处口径互相矛盾 | `docs/I1_WBBLAKE3_REPORT.md:12,62,79`；实测 `blake3.rs:1039-1364`（12 个 `#[test]` 含 1 `#[ignore]`）、`hash.rs:485-563`（+2；基版本 13） | 合并后修正为“blake3.rs 11 常规 + 1 ignored 基准；hash.rs 既有 13 项不变 + 新增 2 项桥接；2 doctest” |
| P2-2 | P2 | `wb_save::blake3` 仍是 crate 内临时实现（469 行），未切到 `wb_core::blake3`；输出同口径但两份维护 | `crates/wb_save/src/blake3.rs:1-17,253-378`；`container.rs:37`、`world_hash.rs:50`、`replay.rs:37` 等 `use crate::blake3` | 另开后续任务：`wb_save/src/blake3.rs` 改为薄封装 `pub use wb_core::blake3::{Hasher, OUT_LEN, hash};` + 保留 `hex()`（或给 `wb_core::blake3` 加 `hex`）；`wb_save` 金样/测试不变；报告 open#2 已诚实登记 |
| P2-3 | P2 | 未合并分支 `feat/i1-wbhash`（`c063d99`）带**第三份** BLAKE3 副本 `wb_world/src/hash/blake3.rs`（404 行、`Blake3Hasher`）与自身 P1 审校项 | `E:/新worldbox项目调查/参考项目/synthesis/qa/impl-review-i1-wbhash.md` §0/P1-5；分支 `c063d99` 文件 `wb_world/src/hash/blake3.rs` | **合并顺序：先合 `i1-wbblake3`**；合并/重做 `i1-wbhash` 时删除其 `hash/blake3.rs`，改 `pub use wb_core::hash::Blake3Hasher;`（名称完全对应）+ `blake3_hash = wb_core::blake3::hash`；输出逐字节不变，无需改金值 |
| P2-4 | P2 | `main` 上 `wb_world::gen::hash::Hasher256`（`85801d1` 引入）仍是 4×64-bit 草案哈希，非 BLAKE3；`content_hash`/`world_hash_draft`/17 步哈希/金值都基于它 | `main:crates/wb_world/src/gen/hash.rs:1-176`；`main:docs/I6_WORLDGEN_REPORT.md:31,108,214` | 合并后另开任务：定义规范字节编码 → 切 `wb_core::blake3::Hasher`/`hash`，`GEN_VERSION` 2→3，重录 `gen_check.txt`/`gen_hash_p{1,2}.txt`/参数金值与 bench；`wb_world::gen::rng` 不改 |
| P2-5 | P2 | 历史文档仍写“blake3 待 I3/I4 评审引入 / 占位”：`docs/ARCHITECTURE.md:126,216`、`docs/DEV_STANDARDS.md:72,87,208`、`docs/I1_WBAPI_REPORT.md:231`（O-16）；`TOOLCHAIN_DECISIONS.md` D-18 / `TOOLCHAIN_COMPLIANCE_REPORT.md` 未记“O-16 以零依赖纯 Rust 实现闭合（官方 crate 仍为可选授予项）” | 同上；报告 open#6 已自陈 | 合并后由主进程更新文档与 O-16/D-18 状态，无需代码改动 |
| P2-6 | P2 | keyed/derive_key 模式只内嵌并校验 32 B 输出（报告第 12 行亦写明），XOF 超过 32 B 仅 hash 模式对官方 131 B 校验；keyed/derive 的 XOF 长输出路径未与官方向量逐字节核对 | `blake3.rs:717-1001`（表仅 32 B）、`:1057-1075`（keyed 只验 `finalize_xof().fill(32)`）、`:1077-1092`（derive 未测 XOF）、`:1040-1054`（hash 验 131 B） | 低风险（共用 `root_output_block`）：可选补 keyed/derive 131 B 期望后缀或加长 XOF 自洽测试（重新取 131 B 前缀 = 32 B 已知值，无法独立校验后缀）；建议正式把官方 JSON 的 keyed/derive 131 B 加入内嵌或 CI 宿主对照 |
| P2-7 | P2 | 加固建议：`ChunkState::update` 的 `.expect(...)`（逻辑上不可达）+ `push_stack` 无显式栈界检查（`cv_stack: [[u32;8];54]`、`cv_stack_len: u8`，仅 <2^54 chunks 理论可达） | `blake3.rs:299-303`、`:371-372,415-424` | 可选：改为 `if let Some(block) = input.first_chunk::<BLOCK_LEN>() { ... } else { break; }` 去 `expect`；`push_stack` 前加 `debug_assert!(self.cv_stack_len < 54)`（与上游参考实现同界） |
| P2-8 | P2 | keyed/derive_key 的密钥材料留在 `Hasher.key: [u32;8]`，未清零（无 `Drop`/`zeroize`）；`OutputReader::block_counter.wrapping_add(1)` 超过 2^64 输出块后理论回绕未文档化 | `blake3.rs:368-374`、`:520`；报告 open#5 已如实说明 | 后续若把 keyed 用于段 22 `external_inputs` 等密钥场景，再评估 `zeroize` 或显式 `clear()`；当前非阻断 |
| P2-9 | P2 | `StateHasher::finish_digest32`/`write_digest32` 名称易被误当作内容哈希（文档已明确是 64 位诊断状态的 BLAKE3 域分离投影，非对输入字节的 BLAKE3）；无调用方 | `hash.rs:254-276`；报告 open#3 | 保持文档口径；可考虑在后续大版本改名带 `diagnostic_` 前缀或保留现状（已是 `StateHasher` 方法，误用面有限） |
| P2-10 | P2 | 报告对官方 `blake3` crate 对照仅定性（“通常 1–3 GB/s+ / 单核 AVX2 约 1–1.5 GB/s”），本提交未给同机实测；本审引用上轮 `i1-wbhash` 审校同机实测（官方 `blake3 1.8.9` 16 MiB 4.29 ms=3729 MiB/s vs 标量 ~768 MiB/s，4.85×），与本实现复跑 877 MiB/s 对照约 4.2× | `docs/I1_WBBLAKE3_REPORT.md:77`；`synthesis/qa/impl-review-i1-wbhash.md:144`（§2.3/§8.2） | 合并后可在报告/证据台账补一句“同机官方 crate 实测 ~3.7 GiB/s（上轮审校），本标量实现 ~0.88 GiB/s”，并注明为共享负载测量 |

---

## 1. 算法与规范一致性（检查项 1）— **PASS**

对照 BLAKE3 官方规范（BLAKE3-team/BLAKE3 `reference_impl.rs`/spec §2）逐项核对：

| 规范项 | 代码位置 | 核对结果 |
|---|---|---|
| `OUT_LEN=32 / BLOCK_LEN=64 / CHUNK_LEN=1024 / KEY_LEN=32` | `blake3.rs:40-46` | 一致 |
| 标志位 `CHUNK_START=1, CHUNK_END=2, PARENT=4, ROOT=8, KEYED_HASH=16, DERIVE_KEY_CONTEXT=32, DERIVE_KEY_MATERIAL=64` | `blake3.rs:48-54` | 一致 |
| IV 8 字（SHA-256 IV） | `blake3.rs:57-66` | `6A09E667 BB67AE85 3C6EF372 A54FF53A 510E527F 9B05688C 1F83D9AB 5BE0CD19` 一致 |
| G 函数：`a+=b+mx; d=rotr(d^a,16); c+=d; b=rotr(b^c,12); a+=b+my; d=rotr(d^a,8); c+=d; b=rotr(b^c,7)` | `blake3.rs:71-80` | 旋转 16/12/8/7，一致 |
| 每轮 4 列 G（0,4,8,12 / 1,5,9,13 / 2,6,10,14 / 3,7,11,15）+ 4 对角 G（0,5,10,15 / 1,6,11,12 / 2,7,8,13 / 3,4,9,14），消息对 `(m0,m1)…(m14,m15)` | `blake3.rs:84-93` | 一致 |
| 消息置换 `[2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8]` | `blake3.rs:98-116` | 显式赋值 16 项逐项一致 |
| 压缩：状态 `[cv0..7, IV0..3, counter_lo, counter_hi, block_len, flags]`；7 轮（首轮 + 6 次置换轮）；前馈 `state[i]^=state[i+8]; state[i+8]^=cv[i]`；返回 16 字 | `blake3.rs:120-156` | 一致（`counter as u32`/`(counter>>32) as u32` 小端分字） |
| 块解析：64 B 按小端 16×u32；密钥 32 B 按小端 8×u32 | `blake3.rs:168-186` | 一致 |
| chunk 状态：`CHUNK_START` 仅首块、`CHUNK_END` 末块（空输入=0 长度末块，单块时两者兼具）、`chunk_counter` 作为压缩计数器、block_len=0..=64、非末满块提前压缩 | `blake3.rs:225-329` | 一致；快速路径 `while input.len() > BLOCK_LEN` 严格大于，保留末块作 `CHUNK_END`，逻辑正确（`:299-316`） |
| 父节点：左右 CV 拼 16 字块、`counter=0`、`block_len=64`、`PARENT`、key 作为输入链值 | `blake3.rs:332-348` | 一致 |
| Merkle 树：`add_chunk_chaining_value` 按 `total_chunks` 尾零位合并；`cv_stack` 54 槽；`finalize_xof` 从栈顶到底折叠 | `blake3.rs:415-434,487-505` | 与参考实现逐行同构 |
| 根输出：`ROOT` 标志、`block_counter`（输出块计数）作为 64 位计数器、每次 64 B 小端；XOF 无限扩展 | `blake3.rs:211-221,509-542` | 一致；`block_counter` 从 0 起 |
| `keyed_hash`：密钥字 + `KEYED_HASH` | `blake3.rs:399-401,552-556` | 一致（35 官方向量全过） |
| `derive_key`：先以 `DERIVE_KEY_CONTEXT` 对上下文求 32 B 上下文密钥，再以 `DERIVE_KEY_MATERIAL` 吸收输入 | `blake3.rs:405-412,559-563` | 与官方 `blake3` crate `derive_key` 的 `&str` 上下文 API 一致（35 官方向量全过） |
| 小端整数辅助 `update_u8/u16/u32/u64` | `blake3.rs:455-477` | `to_le_bytes`，单测 `integer_helpers_match_little_endian_bytes` 锁定 |
| 与 R0 一致性 | R0 `C-02/SYS-0086`（`:253`）“纯函数 `blake3`（禁全图 FNV）”、`C-03/TYPE-17`（`:545`）`world_hash: [u8; 32]`、`C-03/CRATE-01`（`:470`）`wb_core` 提供 `blake3` 包装、仅 `std`/`core`（+哈希基础库） | 满足：`wb_core` 零第三方依赖提供 32 B `blake3`；R0 §2.4 `C-02/HASH-01`（`:436-456`）本身是 RNG 派生规则（`derive_seed`/`stream`/salt），不约束 BLAKE3 细节，与本次改动无冲突；`docs/DEV_STANDARDS.md` §4.5（`:207-208`）哈希口径遵循 |

**结论：PASS。** 无算法偏差；所有常量与流程均能被 105 官方向量与长向量端到端锁定。

## 2. 增量、XOF、keyed/derive_key（检查项 2）— **PASS**

- **增量 `update`**（`blake3.rs:438-453`）：按 chunk 切分，满 1024 B 才把已完成 chunk 的 CV 并入树；任意分片调用与一次性一致——单测 `incremental_update_matches_oneshot_across_split_patterns`（`:1139-1168`）对 66,000 B 数据用 14 种切分（1/2/3/7/63/64/65/127/1023/1024/1025/2048/4096/9973）+ 2,500 B 逐字节 + 空写入校验；`extra_long_vectors_65536_to_1mib`（`:1121-1137`）对 65,536/65,537/131,072/1,048,576 B 用 997 B 分块（刻意跨块/跨 chunk）验证与一次性一致。边界 1023/1024/1025、2048/2049、65536/65537 均被官方向量及边界测试覆盖。
- **`finalize` 纯函数**（`blake3.rs:480-484`）：`&self`、不修改累加器；`finalize_xof` 返回 `OutputReader`（旧状态快照），finalize 后继续 `update` 结果变化且旧 reader 不受影响——`finalize_is_pure_and_update_after_finalize_continues`（`:1208-1250`）覆盖重复 finalize、finalize 后继续 update、XOF 快照、Clone 分叉独立、`Default == new`。
- **XOF**（`blake3.rs:509-542`）：`OutputReader::fill` 支持任意长度/分片/跨 64 B 输出块续读；`output_reader_small_fills_match_single_fill_across_blocks`（`:1252-1284`）对 0/1/63/64/65/1024/1025/3072 B 输入以步长 1/3/17/2/64/5/31/7/70 分片读取 200 B，与整块读取一致且前缀=finalize；>131 B（512 B）重复确定。官方 hash 模式向量校验完整 131 B XOF。
- **keyed/derive_key**：`Hasher::new_keyed`/`new_derive_key`、一次性 `hash_keyed`/`hash_derive_key` 与官方 35+35 向量一致；`keyed_and_derive_key_modes_are_distinct_from_default_hash`（`:1286-1313`）验证两模式与默认 hash 互异、不同 key/context 不同、增量与一次性一致。
- 轻微覆盖缺口见 P2-6（keyed/derive XOF 只验 32 B），不构成正确性问题。

## 3. 官方 `test_vectors.json` 105 条与独立复核（检查项 3）— **PASS**

**确实在跑**：`cargo test -p wb_core --locked --lib` 输出 `133 passed; 0 failed; 1 ignored`，其中包含 `official_vectors_hash_mode_all_35_lengths_full_xof`、`official_vectors_keyed_mode_all_35_lengths`、`official_vectors_derive_key_mode_all_35_lengths`、`public_known_vectors_empty_abc_and_hello_world`、`extra_long_vectors_65536_to_1mib` 全部 `ok`；`cargo test -p wb_core --locked` 的 doctests 8/8 通过（含 `blake3.rs:23` 与 `:356` 两项）。

**独立核验方法与结果**（全部在仓库外执行）：

1. **下载官方真源**：`curl -x http://127.0.0.1:7892 https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/master/test_vectors/test_vectors.json` → `E:/rust/review-wbblake3-vectors/test_vectors.json`，31,922 B，`sha256sum = dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624`（与报告所述一致）；JSON 含 35 个 `cases`，`key="whats the Elvish word for friend"`（32 B）、`context_string="BLAKE3 2019-12-27 16:29:52 test vectors context"`（47 B），每例 `hash`/`keyed_hash`/`derive_key` 均为 262 hex（131 B）。
2. **Node 脚本对照内嵌常量**（`E:/rust/review-wbblake3-tools/check_vectors.mjs`）：解析 `blake3.rs:574-1001` 三张表 `OFFICIAL_HASH_131`/`OFFICIAL_KEYED_32`/`OFFICIAL_DERIVE_32`，逐条对比官方 JSON：**35+35+35 = 105 条，mismatches=0**；无缺失、无多余长度；hash 表为完整 131 B，keyed/derive 表为前 32 B（与文件注释一致）。
3. **净室 Python 参考实现**（`E:/rust/review-wbblake3-tools/ref_blake3.py`，按规范独立编写，约 100 行，含 keyed/derive/XOF）：先以官方 JSON 校验自身：`clean-room python checked 105 official entries, mismatches=0`（hash/keyed/derive 均比对完整 131 B）；再独立计算公开向量与长向量：
   - `""` = `af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262`
   - `"abc"` = `6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85`
   - `"hello world"` = `d74981efa70a0c880b8d8c1985d075dbcbf679b99a5f9914e5aaf96b831a9e24`；64 B XOF = `d74981efa70a0c880b8d8c1985d075dbcbf679b99a5f9914e5aaf96b831a9e24 a020ed55aed9a6ab2eaf3fd70d2c98c949e142d8f42a10250190b699e02cf9eb`
   - 输入 `i%251`：65536 = `68d647e619a930e7b1082f74f334b0c65a315725569bdc123f0ee11881717bfe`；65537 = `7c99f9840a73dfcb6e5bfe4ff6d1558acab7e015640790c26411818bdbe17eca`；131072 = `306baba93b1a393cbd35172837c98b0f59a41f64e1b2682ae102d8b2534b9e1c`；1048576 = `74cb441fd087764ca9c3694da742ebe30cbeb3060a17009ca81825c7a8d10343`；16777216 = `869b1292c8bed5bdb2e0075e0c50ccf8b24b33a0f81071c86206bd8fdb269579`
   - 以上与 `blake3.rs` 的 `EXTRA_HASH_32`（`:1005-1022`）、公开向量测试（`:1094-1119`）以及基准输出的摘要 **全部逐字符一致**。
4. **实现侧运行结果**：105 官方向量测试 + 公开向量 + 长向量 + 增量/边界测试在 `cargo test` 中全部通过；基准测试内置“一次性 == 65536 分块增量”断言通过。

**结论：真跑、可独立复算，105/105 通过。**

## 4. 性能（检查项 4）— **PASS（达标，差距已注明）**

- 本审复跑（`CARGO_TARGET_DIR=E:\rust\target-review-wbblake3`，release：`opt-level=3, lto=thin, codegen-units=1`，`wb_core` `overflow-checks=true`；单线程 `hash()`；每档 3 采样取中位）：

| 档位 | 报告记录（3 次进程） | 本审复跑（1 次进程） | 摘要 |
|---|---|---|---|
| 1 MiB | 896.5 / 893.4 / 898.4 MiB/s（中位 1.115/1.119/1.113 ms） | **880.7 MiB/s**（1.135 ms；3 采样 871.5/880.7/903.5） | `74cb441f…d10343` 一致 |
| 16 MiB | 878.8 / 874.2 / 898.7 MiB/s（中位 18.207/18.302/17.803 ms） | **877.2 MiB/s**（18.240 ms；3 采样 861.7/877.2/894.2） | `869b1292…269579` 一致 |

  与报告区间（1 MiB 893–898、16 MiB 874–899）相符（本审 1 MiB 略低约 1.5–2%，共享机负载波动所致，在报告已陈述的 520–560 MiB/s 高负载与 896 MiB/s 低负载范围内）。`results/blake3_run1.txt` 三次 invocation 与报告表格逐项吻合。
- 方法学：基准位于 `blake3.rs:1315-1364`（`#[ignore]`），数据在计时外生成，`std::hint::black_box` 防止优化消除，3 采样取中位，先校验一次性=增量；计时只含 `hash()`，口径清楚。
- **对照官方 `blake3` crate**：报告 §6（`:77`）注明官方实现带 AVX2/AVX-512 与多线程“通常 1–3 GB/s+”，本实现标量 ~0.88–0.90 GiB/s 落在“数百 MB/s～接近 1 GB/s”可接受区间，并说明自研 SIMD 需 `unsafe` 与 `forbid(unsafe_code)` 冲突、未来可替换为官方 crate 薄封装。差距属实：上轮同机审校（`impl-review-i1-wbhash.md:144`）实测官方 `blake3 1.8.9` 16 MiB **4.29 ms = 3729 MiB/s** vs 标量 **768 MiB/s**（4.85×）；以本实现 877 MiB/s 对照约 **4.2×**。本审未另编官方 crate 测例，接受报告“[推断]/通常”口径，但建议合并后把实测差距补入报告或证据台账（P2-10）。是否引入 `blake3 =1.8.9` 属主进程依赖裁决（`DEV_STANDARDS.md` §2.4 仅授予“经评审后可选”，当前零第三方依赖仍成立）。

## 5. 测试质量与边界（检查项 5）— **PASS（计数笔误 P2-1）**

- 实测测试计数：`crates/wb_core/src/blake3.rs` 有 12 个 `#[test]`（11 常规 + 1 `#[ignore]` 基准）；`crates/wb_core/src/hash.rs` 有 15 个（基版本 13 + 新增 2 桥接）；新增合计 **13 项常规 + 1 ignored 基准 + 2 doctest**。报告写“13 项单测（12 常规 + 1 基准）”（`:12`）、“新增 12 项常规单测 + 1 项基准”（`:79`）和“既有 11 项测试”（`:62`）与实际差 1–2，属文档笔误（P2-1），不影响功能。
- 边界覆盖：
  - 长度 0..=130 全部两两不同+确定性；1023/1024/1025、2047/2048/2049、65535/65536/65537 各不同；顺序敏感 `"ab"≠"ba"`、`"a\0"≠"a"`（`empty_and_boundary_lengths_are_distinct_and_deterministic:1182-1206`）；
  - 官方向量覆盖 0/1/2/3/4/5/6/7/8/63/64/65/127/128/129/1023/1024/1025/2048/2049/3072/3073/4096/4097/5120/5121/6144/6145/7168/7169/8192/8193/16384/31744/102400；额外 65536/65537/131072/1048576；
  - finalize 后 update、XOF 快照、Clone 分叉、Default==new（`:1208-1250`）；
  - `OutputReader` 小片/跨块读取（`:1252-1284`）；
  - Digest32 对象安全 + `Box<dyn Digest32>` + 与 `hash_bytes` 一致（`hash.rs:485-521`）；`StateHasher` 旧 `finish()` 向量不变 + `write_digest32`/`finish_digest32` 语义（`hash.rs:524-563`）；
  - 增量 14 种分片+逐字节+空写入（`:1139-1168`）；整数 LE 辅助（`:1170-1180`）；keyed/derive 区分度（`:1286-1313`）。
- 缺项均为低风险：keyed/derive XOF >32 B（P2-6）；可选加 `Hasher` 的 Send/Sync 静态断言与 `update` 恰好 1024×k 整数倍后再追加（已被 split=1024、官方 1024/2048/… 覆盖）——无新增。

## 6. 安全、依赖、无 panic（检查项 6）— **PASS**

- `#![forbid(unsafe_code)]`：`crates/wb_core/src/lib.rs:64`；`wb_core` 全部源码/测试/bench 无 `unsafe` 代码（仅注释与 bench 的 `#![forbid]`）。
- 零第三方依赖：`crates/wb_core/Cargo.toml` `[dependencies]` 为空；commit 未改 `Cargo.toml`/`Cargo.lock`；`Cargo.lock` 仍仅 13 个 workspace 包；CI `deps` 门禁（normal/dev 白名单均空）继续通过。
- 无 panic 路径（按长度/索引逐项走查）：
  - `ChunkState::update`：`block_len` 只增到 64；`block[start..start+take]` 的 `end ≤ 64`；`&input[take..]` 的 `take ≤ input.len()`；最后 `block[..input.len()]` 时 `input.len() ≤ 64`（while 条件 `> BLOCK_LEN` 退出后剩余 ≤64，若缓冲路径后 input 为空则提前返回）；`.expect("while 条件保证 input.len() > BLOCK_LEN")`（`:300-302`）不可达（P2-7 可选消除）。
  - `Hasher::update`：`want = CHUNK_LEN - len()` 在 `len()≤1024` 下不溢出；循环每轮至少消费 1 字节（否则 `len==1024` 先 flush 后 want=1024），必然终止；`chunk_counter + 1` 仅在 2^64 chunks 理论溢出（输入需 ~2^74 字节，不可达）。
  - `push_stack`/`pop_stack`：栈深 ≤54（<2^54 chunks 不可达）；`total_chunks & 1 == 0` 时栈必有元素（与参考实现同构，102400 B/1 MiB/16 MiB 多级树测试通过）。
  - `OutputReader::fill`：`out.len()-offset`/`BLOCK_LEN - buf_pos` 均非负；空输出循环不进入；`block_counter.wrapping_add(1)` 确定性回绕，仅 2^64 输出块理论可达。
  - `words_from_le_bytes`/`words_from_key_bytes`：`as_chunks` 对定长数组无 panic。
  - 全部算术用 `wrapping_*`/`rotate_right`/`^`，在 `wb_core` release `overflow-checks=true` 下无溢出 panic。
- 确定性：纯整数运算、显式 `from_le_bytes`/`to_le_bytes`，无浮点/平台随机/时间/环境依赖；`Send + Sync` 自动成立（纯数据）。
- 零 `unsafe` 也意味着无法使用 `std::arch` SIMD；与本任务范围一致。

## 7. `hash.rs` 桥接与 `lib.rs` 导出（检查项 7）— **PASS**

- `Digest32` trait 签名不变（`hash.rs:126-132`）；`impl Digest32 for crate::blake3::Hasher`（`:137-145`）`update`/`finalize` 转发正确，对象安全（`Box<dyn Digest32>` 测试覆盖，`:499-513`）。
- `pub use crate::blake3::{Hasher as Blake3Hasher, OutputReader as Blake3OutputReader};`（`hash.rs:135`）；`hash_bytes`（`:152-154`）= `crate::blake3::hash`；`lib.rs:66` `pub mod blake3;`、`:79-83` 导出 `Blake3Hasher`/`Blake3OutputReader`/`hash_bytes`；`wb_core::blake3` 仍可直接访问全部类型。门面满足 I1 报告 O-16 预期名称（`Blake3Hasher`）与 R0 C-02/SYS-0086 的 `blake3` 口径。
- 旧 API 兼容：`StateHasher` `write_*`/`finish`/`len_bytes` 未改，全部旧向量保留（`hash.rs:388-396` 等）；新增 `write_digest32`（`=write_bytes(digest)`）与 `finish_digest32`（`BLAKE3("wb_core/StateHasher/v1\0"‖seed_le‖len_le‖finish_le)`，纯函数、非内容哈希且文档/报告明确，open#3）——无现有调用方，不改变既有语义。
- 模式文档、模块文档、`hasher` 示例（doctest 2 项）均与实现一致；`hash.rs` 模块文档已从“占位”更新为“BLAKE3 桥接”，与 R0 v0.3 口径对齐。

## 8. open 诚实性（检查项 8）— **PASS（P2-1 计数笔误）**

报告 `docs/I1_WBBLAKE3_REPORT.md` §9 的 6 条 open 与实现/审校结论一致且坦诚：① 无 SIMD/多线程 `hash_many`（未宣称）；② `wb_save::blake3` 仍临时实现（未声称已切换；本审确认输出口径一致）；③ `finish_digest32` 非内容哈希；④ 性能受并发负载影响，给出 520–560 与 893–898 两组对照；⑤ 密钥未清零；⑥ 历史文档 `ARCHITECTURE.md`/`DEV_STANDARDS.md` 未改（范围外）。与代码/测试/基准原始输出逐项核对未发现夸大或造假；唯一偏差是测试计数笔误（P2-1）与官方 crate 性能对照未同机实测（P2-10）。

## 9. 可合并性与使用建议（检查项 9）— **PASS（无冲突）**

### 9.1 基线事实与冲突分析

- 分支 `feat/i1-wbblake3` 父提交 `1736fc8`；`1736fc8` 是 `main`（`68ad7c2`）的祖先（`git merge-base main af70113 = 1736fc8`）。
- `git diff --stat 1736fc8..main -- crates/wb_core` 为**空** → `main` 自 `1736fc8` 后对 `wb_core` 零改动；`wb_core` 已含 `i1-wbapi`/`fix-i0` 修改（`7550a77` 及更早即已合入 `1736fc8`）。任务书“基于 main `85801d1`”与实际合并基不符，但无影响。
- `1736fc8..main` 改动文件集中在 `wb_headless`、`wb_sim/src/econ`、`wb_world/src/gen`、`docs/{I4_WBHEADLESS,I6_ECON,I6_WORLDGEN}_REPORT.md`（见 `git diff --name-only 1736fc8..main`）；与 `af70113` 的 5 个文件（`wb_core/src/blake3.rs` 新增、`hash.rs`、`lib.rs`、`wb_core/results/blake3_run1.txt` 新增、`docs/I1_WBBLAKE3_REPORT.md` 新增）**零重叠**。
- 结论：`git merge --no-ff feat/i1-wbblake3` 到 `main 68ad7c2` **无冲突**；`Cargo.lock` 无变化；合并后无需解冲突或改代码。主进程按惯例合并、跑 `fmt`/`clippy`/`test --workspace`/基准、更新 `tasks.csv`/报告状态即可。

### 9.2 合并顺序建议

1. **立即合并 `feat/i1-wbblake3` 到 `main`**（可排在当前在飞分支之前/之后，只要没有其他分支同时改 `wb_core/src/hash.rs`/`lib.rs`；当前已合并分支均不动 `wb_core`，未合并的 `feat/i1-wbhash` 也不动 `wb_core`）。
2. **合并 `feat/i1-wbhash` 前/时**：该分支（`c063d99`，已由 `impl-review-i1-wbhash.md` 审校，有条件通过）自带 `wb_world/src/hash/blake3.rs`（404 行）。由于 `i1-wbblake3` 先合入，重做/合并 `i1-wbhash` 时删除该文件，改为：
   - `crates/wb_world/src/hash/blake3.rs`：`pub use wb_core::hash::Blake3Hasher;`（或 `wb_core::blake3::Hasher` 别名）；`pub fn blake3_hash(d: &[u8]) -> [u8;32] { wb_core::blake3::hash(d) }`；`impl Digest32 for Blake3Hasher` 已由 `wb_core` 提供，无需重复；
   - 注意 `i1-wbhash` 自身 P1（`elem.rs` 假合并、`StateHashCache` 实例绑定、与 `wb_save` 双口径、覆盖缺口）仍按该报告处理；本提交只消除其 P1-5“blake3 落点/验证门禁”中的落点与长向量问题。
3. **后续统一任务（建议拆成 2 个小任务，不动已合并语义）**：
   - **T-A `wb_save` 切换**：把 `crates/wb_save/src/blake3.rs` 改为薄封装 `pub use wb_core::blake3::{Hasher, OUT_LEN, hash};` + 保留 `pub fn hex(&[u8])->String`（`wb_save` 的错误/诊断与 `tests/save_contract.rs` 使用 `wb_save::blake3::{hash,hex,Hasher}`，`crate::blake3::{self, Hasher}` 路径不变）；`wb_save::blake3::Hasher` 从“无 Clone/Debug/XOF”升级为 `wb_core::blake3::Hasher`（超集，API 兼容）；旧 `wb_save` 官方向量测试可以删或保留（`wb_core` 已有 105 条），`save_contract` 金样因 BLAKE3 确定性逐字节不变，预期零改动。切前顺带核对 `wb_save` 对 `OUT_LEN`/`hex`/`Hasher` 的全部引用（`grep` 已确认只有 `Hasher/hash/hex/OUT_LEN`）。
   - **T-B `wb_world::gen` 哈希切 BLAKE3**（针对 `main` 上 `85801d1` 后的 `crates/wb_world/src/gen/hash.rs`）：当前 `Hasher256` 是 4×64-bit 草案哈希（`main:docs/I6_WORLDGEN_REPORT.md:108,214` 已登记待 blake3）。接入时固定域分离与字段宽度编码（沿用其现有逻辑到字节流），改为 `wb_core::blake3::Hasher`/`hash`，**bump `GEN_VERSION` 2→3** 并重录 `gen_check.txt`、`gen_hash_p1/p2.txt`、参数金值与 `wb_world` bench；`world_hash_draft` 亦可顺势换 `wb_core::blake3`（若与 `wb_save`/`wb_world::hash` 口径统一在主进程另裁）。
4. **文档收尾**：合并后更新 `docs/ARCHITECTURE.md:126,216`、`docs/DEV_STANDARDS.md:72,87,208`、`docs/I1_WBAPI_REPORT.md:231`（O-16 → 已由 `wb_core::blake3` 纯 Rust 零依赖实现闭合；官方 `blake3 =1.8.9` 仍为可选授予项/经评审再引入）、`TOOLCHAIN_DECISIONS.md` D-18 与 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md`；同步 `synthesis/blueprint/SHARED_CONTEXT.md`（若登记实现状态）。同时把 P2-1 计数笔误一并修在 `docs/I1_WBBLAKE3_REPORT.md`。
5. **性能/依赖裁决（主进程）**：当前纯 Rust 标量满足零第三方依赖与 `forbid(unsafe_code)`，~0.88 GiB/s；若 1024²/2048² `world_hash`（标量下 23 ms / 94 ms）需要压低到 5–7 ms / 20–25 ms，可在依赖授予表评审通过后引入 `blake3 =1.8.9` 替换 `wb_core::blake3` 内部（API/输出不变，金样不变）；这属后续独立裁决，不影响本次合并。

## 10. 门禁复核（本审实跑）

环境：`rustc 1.100.1` / `cargo 1.100.1`；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-wbblake3`（未写 C 盘）。

| 门禁 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all --check` | 通过（rc=0） |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（rc=0，全部 13 crate 0 warning） |
| wb_core 测试 | `cargo test -p wb_core --locked` | lib **133 passed / 0 failed / 1 ignored**；集成测试（hash_properties 等）与 8 doctests 全过 |
| 全工作区测试 | `cargo test --workspace --locked` | **35 suites / 482 passed / 0 failed / 1 ignored**（与报告 §8 一致） |
| 基准（release） | `cargo test -p wb_core --release --lib bench_blake3 --locked -- --ignored --nocapture` | 1 MiB 880.7 MiB/s（1.135 ms）、16 MiB 877.2 MiB/s（18.240 ms），摘要与报告/官方参考一致 |
| 分支清洁 | `git status --short`（worktree） | 空（审校全程未改文件） |

## 11. P2 详情与修改建议

汇总见 §0 表；要点补充：
- **P2-1**：修正 `docs/I1_WBBLAKE3_REPORT.md:12,62,79` 的测试计数（实为 blake3.rs 11 常规+1 ignored 基准、hash.rs 既有 13+新增 2、2 doctest；全 wb_core lib 133 passed + 1 ignored）。
- **P2-2**：`wb_save/src/blake3.rs` 现有公开面 `OUT_LEN`、`Hasher::{new,update,update_u8/u16/u32/u64,finalize}`、`hash`、`hex`；`wb_core::blake3` 已全部覆盖除 `hex` 外，`hex` 保留在 `wb_save::blake3` 或迁入 `wb_core::blake3` 皆可（`wb_save/tests/save_contract.rs:662-669` 使用 `wb_save::blake3::hex`）。切换后 `wb_save` 重复的官方向量单测可精简，`wb_core` 的 105 条作为唯一向量门禁。
- **P2-3/P2-4/P2-5**：见 §9.2 合并顺序与文档收尾。
- **P2-6**：keyed/derive XOF 长输出；若不想扩大 `blake3.rs` 体积，可在 CI 或测试里读取宿主对照，但当前内嵌方式已保证测试离线。可选。
- **P2-7**：`ChunkState::update` 去 `.expect`、`push_stack` 加 `debug_assert!(self.cv_stack_len < 54)`（与官方参考实现同界）。
- **P2-8**：密钥清零仅在未来使用 keyed 模式存敏感材料时需考虑；当前 `hash`/`derive_key` 主路径无影响。
- **P2-9**：`finish_digest32` 已文档化为诊断投影；可在合并后统一口径时评估是否改名/标注。
- **P2-10**：报告补同机官方 crate 对照实测（可引 `impl-review-i1-wbhash.md` §2.3/§8.2 的 4.29 ms/3729 MiB/s）或标 `[推断]`。

## 12. 独立验证附录（仓库外，均未触碰 game 仓库）

- 官方向量文件：`E:/rust/review-wbblake3-vectors/test_vectors.json`，31,922 B，SHA-256 `dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624`。
- 内嵌常量对照脚本：`E:/rust/review-wbblake3-tools/check_vectors.mjs` → `cases: 35`、`embedded counts: 35 35 35`、`checked 105 vector entries; mismatches=0`。
- 净室参考：`E:/rust/review-wbblake3-tools/ref_blake3.py` → `clean-room python checked 105 official entries, mismatches=0`；公开向量见 §3。
- 复跑基准原始输出（节选）：`[bench] 1mib median: 1.135 ms => 880.7 MiB/s / 923.4 MB/s (digest=74cb441f…d10343)`；`[bench] 16mib median: 18.240 ms => 877.2 MiB/s / 919.8 MB/s (digest=869b1292…269579)`。
- 全工作区测试汇总：`suites=35 passed=482 failed=0 ignored=1`。
