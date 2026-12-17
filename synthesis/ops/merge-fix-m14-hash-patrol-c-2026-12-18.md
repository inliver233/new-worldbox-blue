# 合并报告：fix/m14-hash-patrol-c → main（2026-12-18）

- 指令来源：主进程 SendMessage（`fix-m14-hash-patrol-c` @ `c2c985b`，较高优先级；A：`wb_api` 重导出 `HashCadence`；NWRP 升 v2，旧 v1/WBH1 回放显式 `ReplayVersionUnsupported`；`wb_data` 删第三方 blake3 改 `wb_core::blake3`，`wb_narrative` 同步；`Gen` 的 `Hasher256` 改 `wb_core::blake3` 编码兼容层 + **`GEN_VERSION` 2→3**；B：patrol-C P0/P1 质量修复；主进程指示：合并后其它测试旧 gen 金值以该分支 GEN_VERSION=3 为准，必要时重录 results 并记录）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `b0eeaf6c7cce414b56144e78daf11d4bfc145876`（`b0eeaf6`，merge feat/v0-01-wbapi-contracts） |
| 分支 commit（fix/m14-hash-patrol-c） | `c2c985b`（`fix(arch): finish M-14 hash single-source ... + patrol-C P0/P1 quality fixes + tests`，基线 `01bcad4`） |
| 合并提交（merge，--no-ff） | `9a12f0efa436902f5e4b6c0c284a43b6cee74f6e`（`9a12f0e`，父 `b0eeaf6` + `c2c985b`） |
| 金值与结果适配提交 | `195a3c5e8c16ca93675c2fa8aa477bdf87f4b4ea`（`195a3c5`，`test(gen): adopt GEN_VERSION=3 (M-14 blake3) goldens in main-added tests + re-record gen/seedshare results`） |
| 合并后 main | `195a3c5e8c16ca93675c2fa8aa477bdf87f4b4ea`（`195a3c5`） |
| 远端 main（`git ls-remote` 核对） | `195a3c5e8c16ca93675c2fa8aa477bdf87f4b4ea` ✓ 一致 |
| tag | `impl-fix-m14-hash-patrol-c-v1` → `195a3c5`（轻量 tag，已推送） |

## 2. 预检与冲突解决（20 个文件，全部并集/取 main 语义）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/fix-m14-hash-patrol-c` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `c2c985b` |
| 主进程批准 | ✓ SendMessage 明文 |

分支基线为 `01bcad4`（较早），与 main 后续 20 个文件冲突：

- **`.github/workflows/ci.yml`**：保留 main 的 `run: bash scripts/check_deps_gate.sh`（patrol-e-ci 的脚本化门禁）；并同步更新 `scripts/check_deps_gate.sh` 的白名单/注释为 M-14 后口径（移除第三方 `blake3` 及 build 依赖 `cc/find-msvc-tools/rustversion/shlex/constant_time_eq/cpufeatures`，normal 白名单 = `arrayvec bitflags cfg-if proc-macro2 quote ron serde serde_core serde_derive syn typeid unicode-ident`）。门禁脚本实跑通过。
- **`crates/wb_api/src/lib.rs`**：保留 main（v0-01）的 `chronicle/command/content/ids/power/save/session/sim/ui/view` 导出块（含 `pub use session::{…}`、`pub use save::{…}`），并追加分支的 **`pub use wb_core::hash::HashCadence;`**（M-14 唯一规范类型，`wb_api::HashCadence` 路径可达）。
- **`crates/wb_save/src/lib.rs`**：导出并集 —— 保留 main 的 `apply_replay_command`、`record_replay`，加入分支的 `NWRP_VERSION_LEGACY_WBH1`。
- **`crates/wb_api/src/command.rs`**：doc 注释取 main（提及 `SessionSaveSource`）。
- **其余 16 个文件**（`wb_core/src/{blake3,fixed}.rs`、`wb_data/src/{generator,validate}.rs`、`wb_mod/src/overlay.rs`、`wb_narrative/src/gateway.rs`、`wb_path/src/{flow,queue,region,spatial}.rs`、`wb_sim/src/story/{causal,chronicle,sift}.rs`、`wb_world/src/edit/{apply,log}.rs`、`wb_world/src/gen/climate.rs`）：均为 patrol-E 快修（main）与 patrol-C 质量修（分支）对同一批 `#[allow(clippy::too_many_arguments)]` 的 reason 注释/属性写法差异 —— **取 main 侧**（已通过 fmt/clippy；语义相同）。
- **语法适配（1 处）**：`crates/wb_save/src/replay.rs` 测试 `t0_replay_apply_command_canonical_semantics_and_drain_clears_water_flags` 中 `TestSim::new(64,64,8,11)` 补 `.expect("valid TestSim dimensions")`（分支把 `TestSim::new` 改为 `Result`；main 的 pipeline-roundtrip 新测试仍按旧签名调用，17 处同类中仅此 1 处遗漏）。

## 3. 合并后金值适配（GEN_VERSION 3 + WBH2，主进程已预授权）

分支 `GEN_VERSION` 2→3、`Hasher256`→`wb_core::blake3` 后，main 在分支 fork 之后合入的测试仍带 GEN_VERSION=2 旧金值，首次全量测试失败 5 项；按主进程规则「以分支重录后的 GEN_VERSION=3 新值为准」更新（提交 `195a3c5`）：

- `crates/wb_headless/tests/full_stack.rs`：`GOLD_CONTENT_HASH` 512/135 → `1c49dd3e…2bdb4`；`GOLD_WORLD_HASH_DRAFT` → `26b21e9b…1af7d6`；`GOLD_CONTENT_HASH_1024` 1024/3271 → `30067415…f8ea4`；`GOLD_WORLD_HASH_DRAFT_1024` → `13b30af6…cfb6b7`；`assert gen_version == 3`。
- `crates/wb_world/src/gen/seed_share/tests.rs`：t17 的 `;gen_version=2;` 替换字面量 → `;gen_version=3;`（encode 现产 `gen_version=3`）。
- `crates/wb_world/src/gen/progress_tests.rs` `p11_golden_not_regressed`：512/135、1024/3271 的 content/world_draft 更新为 GEN_VERSION=3 金值。
- `crates/wb_world/tests/gen_golden.rs`：512/135、1024/3271、2048/8191 的 content_hash/world_hash_draft/`step_hashes[0]`/`step_hashes[16]` 全部更新为 `gen_hash_p1.txt`（M-14 分支重录）中的 GEN_VERSION=3 值（2048 为 `#[ignore]` 慢测）。
- `results/` 重录（GEN_VERSION=3；GEOM 同、哈希变）：`gen_progress_512.json`、`gen_progress_1024.json`（`wb_headless gen-progress --size … --json --out …`）、`gen_spinup_run{1,2,3}.txt`（`wb_world_gen_bench --spinup --run N`）、`seedshare_check.txt` 与 `seedshare_run{1,2,3}.txt`（`wb_world_seedshare_bench --check/--run N`）。
- `WBH2`：`wb_save::world_hash` 仍 WBH2；NWRP 升 **v2**，旧 v1/WBH1 回放返回 `ReplayVersionUnsupported`（显式拒绝）；`wb_save` 金样（`file_hash=c392dd61…2174`、`bytes.len()==34265`）不变。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 9.65s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：58 个测试二进制合计 **1746 passed / 0 failed / 12 ignored**（金值更新后） |
| `bash scripts/check_deps_gate.sh` | **exit 0**（13 active + wb_script 未创建；normal 白名单 12 包、dev 空；依赖方向合规） |
| `bash scripts/check_unsafe_scan.sh` | **exit 0** |

- 期间遇到的一次 `io error when listing tests: Os { code: 112 }` 为 **E 盘满**（0 B 可用）；已清理 `/e/rust/target-*` 中已完成的过期构建缓存（~71 GB 释放），随后测试全绿。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`b0eeaf6..195a3c5  HEAD -> main`、`* [new tag]  impl-fix-m14-hash-patrol-c-v1 -> impl-fix-m14-hash-patrol-c-v1`、`[push-game] 195a3c5 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `195a3c5e8c16ca93675c2fa8aa477bdf87f4b4ea` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/fix-m14-hash-patrol-c` ✓；`git branch -d fix/m14-hash-patrol-c` ✓（was c2c985b）；`git worktree prune` ✓。

## 7. 生效口径摘要（主进程要求写明）

- **GEN_VERSION = 3**（`wb_world::gen`）；**WBH2**（`wb_save::world_hash`，`wb_world::hash::compose_world_hash` 单源）；**NWRP v2**（旧 v1/WBH1 显式 `ReplayVersionUnsupported`）；**M-14 哈希单源**：`wb_core::blake3` 唯一实现，`wb_data` 不再直依赖第三方 blake3；`wb_api::HashCadence` 重导出（定义于 `wb_core::hash`）。
- 后续分支合并若带旧 GEN_VERSION=2 金值（`5fc84003…`/`8d786c4f…`/`a223e452…`/`f21699d3…`）或旧 seedshare/gen-progress 结果，一律以 main 的 GEN_VERSION=3 + WBH2 为准覆盖并重录、在报告中记录。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 9a12f0efa436902f5e4b6c0c284a43b6cee74f6e`（合并提交；金值适配 `195a3c5` 可单独 revert；保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard b0eeaf6c7cce414b56144e78daf11d4bfc145876`。
