# 合并报告：feat/i6-poli → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-poli` 复验通过，可合并；对象分支 `feat/i6-poli` @ `46a0b23`；P1 2/2、P2 14/14（13/14 部分修）；poli 48 测；merge-tree 无冲突；排在 i2-wbmod 之后）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a`（`899a1f5`，merge feat/i2-wbmod） |
| 分支 commit（feat/i6-poli） | `46a0b23`（`docs(I6): wb_poli fix record in I6_POLI_REPORT (P1-1/P1-2/P2 batch, gates, bench profile)`，含 `5715d69` merge main `ec15ce0`、`06a6c67` 重录基准） |
| 合并提交（merge commit，--no-ff） | `6164961599703cb0ccc2e85d624c30e496b875ae`（`6164961`） |
| 合并后本地 main | `6164961599703cb0ccc2e85d624c30e496b875ae`（`6164961`） |
| 远端 main（`git ls-remote` 核对） | `6164961599703cb0ccc2e85d624c30e496b875ae` ✓ 一致 |
| tag | `impl-i6-poli-v1` → `6164961`（轻量 tag，已推送） |

合并提交信息：`merge(I6): wb_sim::poli settlement/territory/realm/diplomacy/war/migration + review fixes (feat/i6-poli)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i6-poli` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `46a0b23` |
| 审校/复验结论 | 初评 8.5/10（P1-1 `cycle_war` 复活已结算战争 / P1-2 合并后 profile 复测）；修复 `841af7f`+`5715d69`+`46a0b23`（P1 2/2、P2 14/14（13/14 部分修），3 项 open 不阻塞：`where_of` 映射、压力基准、TAX 写者）；`impl-review-i6-poli-fix.md` + 主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main feat/i6-poli` exit 0 零冲突（`wb_sim/src/lib.rs` 自动并集） |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i6-poli`：**ort 自动合并成功，零冲突**；合并后 `crates/wb_sim/src/lib.rs` 模块：`ai; budget; command; econ; freq; life; phase; poli; schedule; story; timewheel;`（11 个模块全部在位）；`pub use poli::{...}` 追加，旧导出全部保留。
- 变更统计：14 files / +8044（`crates/wb_sim/src/poli/{mod,settlement,territory,realm,diplomacy,migration,culture,bench,tests}.rs`、`wb_sim/src/lib.rs` +7、`results/poli_run1..3.txt`、`docs/I6_POLI_REPORT.md`）。零删除行。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 5.06s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：47 个测试二进制合计 **1276 passed / 0 failed / 6 ignored** |

- `wb_sim` lib：**332 passed / 3 ignored**（合并前 284 passed / 2 ignored；+48 passed = poli 48 测、+1 ignored = poli bench）；`pipeline_smoke` 1 passed。
- 较合并前（1228 passed / 5 ignored）新增 48 passed +1 ignored；无既有回归。

## 4. release 基准复核（`POLI_BENCH_RUN=1..3 cargo test --release --locked -p wb_sim --lib poli::bench -- --ignored --nocapture`）

三次进程 exit 0，main profile（`overflow-checks=true`）下复现：

| run | reps_ms（3 次中位） | median_ms | us/tick | events_per_run | state_hash |
|---|---|---|---|---|---|
| 1 | 10.797 / 9.660 / 9.207 | 9.660 | 0.966 | **469** | `0xd2a0f65683986e8c` |
| 2 | 9.909 / 6.942 / 7.886 | 7.886 | 0.789 | **469** | `0xd2a0f65683986e8c` |
| 3 | 10.816 / 10.109 / 10.224 | 10.224 | 1.022 | **469** | `0xd2a0f65683986e8c` |

- 与指令/报告一致：`events_per_run=469`、金哈希 `0xd2a0f65683986e8c` 三次逐位一致；lifecycle 0.789–1.022 µs/tick（~0.4–0.5% of 200 µs BUD-CYC）。
- 说明：基准运行会重写 `crates/wb_sim/results/poli_run{1,2,3}.txt`；为保持提交历史与分支证据一致，复核后已 `git checkout --` 还原这三份 tracked 文件（上表为本机复核值，报告记录）。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`899a1f5..6164961  HEAD -> main`、`* [new tag]  impl-i6-poli-v1 -> impl-i6-poli-v1`、`[push-game] 6164961 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `6164961599703cb0ccc2e85d624c30e496b875ae` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-poli` ✓；`git branch -d feat/i6-poli` ✓（was 46a0b23）；`git worktree prune` ✓。

## 7. 合并后 open（不阻塞）

- `where_of` 映射、压力基准、TAX 写者 3 项 open；P2 13/14 部分修已入报告；审校侧 `impl-review-i6-poli*.md` 复验节已有。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 6164961599703cb0ccc2e85d624c30e496b875ae`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a`。
