# 合并报告：feat/i6-pipeline-roundtrip → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-pipeline-roundtrip` 修复完成：分支 `feat/i6-pipeline-roundtrip`，commit `c5e5230`，已合并 main `899a1f5` 零冲突；P1×3 关闭：队列恢复水位、t11 改用 `WorldMap::edit` 并保留 `set_*` 对照、`set_water` 清除 BRACKISH + Replay 统一权威 apply；P2×12 处理；`full_stack` 16 过 + 2 ignored；排在 `fix/patrol-d-p0`、`i6-seedshare-v2` 之后）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `1a8754d1843cf3c1caba938b23518832d05dbbce`（`1a8754d`，merge feat/i6-seedshare-v2） |
| 分支 commit（feat/i6-pipeline-roundtrip） | `c5e5230`（`fix(I6): pipeline roundtrip P1×3 + P2 quick fixes + merge main`） |
| 合并提交（merge commit，--no-ff；已含 WBH2 金值重录 amend） | `bef6e666b9988bd90e909200da7dcc784a9aa415`（`bef6e66`） |
| 合并后本地 main | `bef6e666b9988bd90e909200da7dcc784a9aa415`（`bef6e66`） |
| 远端 main（`git ls-remote` 核对） | `bef6e666b9988bd90e909200da7dcc784a9aa415` ✓ 一致 |
| tag | `impl-i6-pipeline-roundtrip-v1` → `bef6e66`（轻量 tag，已推送） |

合并提交信息：`merge(I6): full-stack pipeline roundtrip (gen→world→sim→save/load→replay→hash) integration tests + world/save fixes + review fixes (feat/i6-pipeline-roundtrip)`

## 2. 预检与冲突解决

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i6-pipeline-roundtrip` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `c5e5230` |
| 主进程批准 | ✓ SendMessage 明文 |
| 预览冲突 | `git merge-tree`：1 处冲突 `crates/wb_save/src/blake3.rs`（其余 `wb_save/src/lib.rs`、`wb_world/src/gen/mod.rs`、`wb_world/src/grid.rs` 自动合并） |

### 2.1 冲突：`crates/wb_save/src/blake3.rs`（并集，保留 main 版 + 分支测试）

- 原因：分支基于 `899a1f5`（i1-wbhash 合并前），其 `blake3.rs` 为自己写的「委托 `wb_core::blake3` + 本地 `hex()`」版本；main（`d7f7d78` i1-wbhash）已把 `wb_save/src/blake3.rs` 改为经 `wb_world::hash` 统一重导出 `wb_core::blake3`（`BLAKE3_OUT_LEN as OUT_LEN, Blake3Hasher as Hasher, blake3_hash as hash, blake3_hex as hex`）+ 官方向量/桥接测试。
- 解决：**保留 main 的模块头与导出**（继续单源 `wb_core::blake3 ← wb_world::hash::blake3 ← wb_save::blake3`），**追加分支的 `delegates_to_wb_core_blake3` 测试**（校验 `wb_save` 视图与 `wb_core::hash::hash_bytes` 逐字节一致）；修正合并后缺失的 `}` 并 `cargo fmt --check` 通过。无功能语义丢失。

### 2.2 合并后门禁发现的语义问题（WBH2 金值过期）及处理 —— **请主进程知悉**

- 首次 `cargo test --workspace --locked`：**2 failed**（`crates/wb_headless/tests/full_stack.rs`）：
  - `t07_save_load_midrun_400_plus_400_determinism`：`world_hash` 常量 `T07_FINAL_WORLD_HASH` 旧值 `154080b6…e231` → 合并后实际 `701087d24671ed39e3cde187111337970b8d46a221504f6ee9dc7d0b4fa25cab`；
  - `t09_replay_nwrp_1000_ticks_record_verify_and_per_tick_hash_chain`：`T09_CHAIN` 旧值 `0x82b3_faca_f987_8bc1` → 合并后实际 `0x89d9_143b_5862_8d9d`（即 `9932992698260819357`）。
- 原因判定：分支在基线 `899a1f5`（WBH1 口径）录制的钉死金值；main 已合入 `i1-wbhash`（`d7f7d78`），`wb_save::world_hash` 升 `WBH2`、`wb_save::state_hash_light`/`parts_hash_light` 的 terrain 分片改嵌 `wb_world::hash::world_layer_hash` —— 两者字节口径按设计变化，**不是**合并冲突解决或分支功能缺陷。两测试中除金值常量外的全部断言（存读续跑逐 tick 一致、双跑链一致、录制检查点一致、回放 verify、tampered 检测等）均通过。
- 处理：按测试内注释「哈希口径变更时同步重录」重录这两个常量（保留旧值注释与「合并 i1-wbhash 后重录」说明），`git commit --amend --no-edit` 并入合并提交（未推送前）。重跑 `full_stack`：**16 passed / 0 failed / 2 ignored**；全量 `cargo test --workspace --locked --no-fail-fast` 仅此 2 项失败，处理后全绿。
- 若主进程认为金值重录需单独复核，可基于本报告复核 `crates/wb_headless/tests/full_stack.rs:87-97`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 3.19s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：48 个测试二进制合计 **1433 passed / 0 failed / 9 ignored** |

- `full_stack`：**16 passed / 0 failed / 2 ignored**（与指令一致）；较合并前（1414 passed / 7 ignored）净增 19 passed + 2 ignored（full_stack 16 + 其他新增 3；ignored +2 为 full_stack 的 2 个 `#[ignore]` 长程/基准用例）。
- 无既有测试回归（WBH2 `save_contract` 金样等全过）。

## 4. 变更统计

17 files / +2792 −589：`crates/wb_headless/tests/full_stack.rs`（新增 full-stack 集成测试）、`crates/wb_save/src/{fixture,replay,lib,blake3}.rs`、`crates/wb_sim/src/command.rs`、`crates/wb_world/src/{chunk,grid,gen/mod,gen/steps_final,edit/*,tests/property}.rs`、`docs/I6_PIPELINE_ROUNDTRIP_REPORT.md`。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`1a8754d..bef6e66  HEAD -> main`、`* [new tag]  impl-i6-pipeline-roundtrip-v1 -> impl-i6-pipeline-roundtrip-v1`、`[push-game] bef6e66 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `bef6e666b9988bd90e909200da7dcc784a9aa415` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-pipeline-roundtrip` ✓；`git branch -d feat/i6-pipeline-roundtrip` ✓（was c5e5230）；`git worktree prune` ✓。

## 7. 合并后待办

- **金值重录记录**（§2.2）：后续若再有 `world_hash`/`state_hash_light` 口径变更，需同步重录 `full_stack.rs` 两常量及其它钉死金值（可在 follow-up 文档中登记 `T07/T09` 新值）。
- 审校侧 `impl-review-i6-pipeline-roundtrip*.md` 可补记 `c5e5230` 复验节。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 bef6e666b9988bd90e909200da7dcc784a9aa415`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 1a8754d1843cf3c1caba938b23518832d05dbbce`。
