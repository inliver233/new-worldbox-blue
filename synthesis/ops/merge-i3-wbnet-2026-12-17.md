# 合并报告：feat/i3-wbnet → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i3-wbnet` 修复完成：修复提交 `b41e2eb`，最终合并 main `01bcad4` → `93b575b` 零冲突；P1-1 绑定 from 到会话、P1-2 批 seq 链 `seq=prev+1` + 全局命令 seq 适配 wb_api/wb_sim、P1-3 保留 `TimeCtrl` + `TimeControlChannel` 可替换接口并披露、请求 R0 v0.4 补 `CommandKind::{Pause,Step,Speed}`；P2×14 全处置；测试 99（76+13+10）；主进程已接受「时间控制未进 CommandBatch」偏离、根 Cargo.toml overflow-checks 未改（记 open））。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `46f4fda84368a19813523b12174926c3b2d66095`（`46f4fda`，merge feat/content-batch2） |
| 分支 commit（feat/i3-wbnet） | `93b575b`（`Merge branch 'main' into feat/i3-wbnet`；修复 `b41e2eb`） |
| 合并提交（merge commit，--no-ff） | `b574f0c25edfef445d442eb14e01d9ca4858b740`（`b574f0c`） |
| 合并后本地 main | `b574f0c25edfef445d442eb14e01d9ca4858b740`（`b574f0c`） |
| 远端 main（`git ls-remote` 核对） | `b574f0c25edfef445d442eb14e01d9ca4858b740` ✓ 一致 |
| tag | `impl-i3-wbnet-v1` → `b574f0c`（轻量 tag，已推送） |

合并提交信息：`merge(I3): wb_net lockstep command codec, host orderer, peer buffer/epoch, sync ring, wbd report, RTO + review fixes (feat/i3-wbnet)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i3-wbnet` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `93b575b`（含 `b41e2eb`） |
| 审校/修复结论 | 修复提交 `b41e2eb`（P1-1/P1-2/P1-3 + P2×14）；主进程 SendMessage 确认；偏离「时间控制未进 CommandBatch」与「根 Cargo.toml overflow-checks 未改」主进程可接受并记 open。 |
| 预览冲突 | `git merge-tree --write-tree main(46f4fda) feat/i3-wbnet` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i3-wbnet`：**ort 自动合并成功，零冲突**。
- 变更统计：21 files / +12590 −11：`crates/wb_net/src/{lib,codec,command,error,hash,loopback,order,peer,peer_buffer,reliable,time,wbd,wire}.rs`、`examples/bench.rs`、`tests/{lockstep_sim,wire_codec}.rs`、`crates/wb_net/Cargo.toml`、`results/run1..3.txt`、`docs/I3_WBNET_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 5.16s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：52 个测试二进制合计 **1577 passed / 0 failed / 10 ignored** |

- `wb_net` 测试：**99**（lib 76 + `lockstep_sim` 13 + `wire_codec` 10），与指令一致。
- 较合并前（1478 passed / 10 ignored）新增 99 passed；无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`46f4fda..b574f0c  HEAD -> main`、`* [new tag]  impl-i3-wbnet-v1 -> impl-i3-wbnet-v1`、`[push-game] b574f0c -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `b574f0c25edfef445d442eb14e01d9ca4858b740` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/i3-wbnet` ✓；`git branch -d feat/i3-wbnet` ✓（was 93b575b）；`git worktree prune` ✓。

## 6. 合并后 open（记账）

- R0 v0.4 候选：`CommandKind::{Pause,Step,Speed}`（时间控制未进 `CommandBatch`；保留 `TimeCtrl` + `TimeControlChannel` 可替换接口）。
- 根 `Cargo.toml` 未为 `wb_net` 加 `overflow-checks`（主进程接受现状，记 open）。
- 审校侧 `impl-review-i3-wbnet*.md` 可补记 `b41e2eb` 复验节。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 b574f0c25edfef445d442eb14e01d9ca4858b740`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 46f4fda84368a19813523b12174926c3b2d66095`。
