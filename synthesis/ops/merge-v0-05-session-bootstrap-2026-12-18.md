# 合并报告：feat/v0-05-session-bootstrap（修复版）→ main（2026-12-18）

- 指令来源：主进程 SendMessage（`v0-05-session-bootstrap` 修复完成：分支 `feat/v0-05-session-bootstrap` @ `ba5eaa0`，合并 main `4a61c4c`；P1 3/3（Instant 移出库路径、Stress 单站点超 65535 拆分、`SettlementId` 1 基计数）、P2 10/12；新增 `SimSession::from_bootstrapped` + 内置系统 `from_state`；可合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `a84e2613b6558435fd64b6852f47ebb617c990e4`（`a84e261`，merge fix/patrol-c-r2） |
| 分支 commit（feat/v0-05-session-bootstrap） | `ba5eaa0`（`fix(v0-05): bootstrap P1×3 ... + P2 quick fixes + merge main`；含先前 `4a61c4c` 本地试合） |
| 合并提交（merge，--no-ff） | `5d1bc457db2878c9660b2ed8cf425d85bf6601fe`（`5d1bc45`） |
| 合并后 main | `5d1bc457db2878c9660b2ed8cf425d85bf6601fe`（`5d1bc45`） |
| 远端 main（`git ls-remote` 核对） | `5d1bc457db2878c9660b2ed8cf425d85bf6601fe` ✓ 一致 |
| tag | `impl-v0-05-session-bootstrap-v1` → `5d1bc45`（轻量 tag，已推送） |

合并提交信息：`merge(v0): V0-05 session bootstrap (seed sites, households/adults spawn, initial fauna, deterministic) + review fixes (feat/v0-05-session-bootstrap)`

## 2. 过程说明（早前暂缓 → 修复后合入）

- 早前按首版消息曾本地预合 `4efbb70` 为 `4a61c4c`（1716 passed），随后按主进程「v0-05 有 P1 修复子进程、暂缓」指令 `git reset --hard 53b5d43` 撤回（未推送）；修复子进程在 worktree 里 `merge main` 曾 fast-forward 分支到 `4a61c4c`，分支历史保留该合并提交，修复提交 `ba5eaa0` 位于其上。
- 本次 `git merge --no-ff feat/v0-05-session-bootstrap`：**ort 自动合并成功，零冲突**（与 main 的以后改动无文件冲突；`wb_sim/src/session/mod.rs` 自动并集含 `bootstrap` 模块 + `host/save/systems/tick/view_source`）。
- 变更统计：8 files / +3228 −3：`wb_sim/src/session/bootstrap.rs`（1625）、`wb_sim/src/session/{mod,host,systems}.rs`、`wb_sim/tests/{bootstrap.rs(923),session_root.rs}`、`wb_sim/examples/bootstrap_bench.rs`、`docs/V0_05_SESSION_BOOTSTRAP_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 58.71s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：59 个测试二进制合计 **1773 passed / 0 failed / 12 ignored** |

- 较合并前（1749 passed / 12 ignored）新增 24 passed（bootstrap 24 测；session_root 21 等）；无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`a84e261..5d1bc45  HEAD -> main`、`* [new tag]  impl-v0-05-session-bootstrap-v1 -> impl-v0-05-session-bootstrap-v1`、`[push-game] 5d1bc45 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `5d1bc457db2878c9660b2ed8cf425d85bf6601fe` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/v0-05-session-bootstrap` ✓；`git branch -d feat/v0-05-session-bootstrap` ✓（was ba5eaa0）；`git worktree prune` ✓。

## 6. 合并后 open

- `SessionConfig.mode` 未驱动 bootstrap；`InitialFauna`/`Content` 待 V0-06/V0-04；`Person` 无姓名等（报告 open）；release 基准 3 次一致（bootstrap_bench）。
- 后续 `fix/simroot-p1-fix` 与 `wb_sim/src/session/*` 合并时按并集保留（`bootstrap` 模块 + `from_bootstrapped`）。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 5d1bc457db2878c9660b2ed8cf425d85bf6601fe`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard a84e2613b6558435fd64b6852f47ebb617c990e4`。
