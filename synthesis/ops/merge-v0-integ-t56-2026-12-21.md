# 合并报告 · `feat/v0-integ-t56`（V0-T5 fauna save view + V0-T6a PowerRuntime borrow 集成）

- 日期：2026-12-21（train-driver-wave1）
- 分支：`feat/v0-integ-t56` @ `0643417`（`5873c69` T6a 集成 + `0bbecbd` T5 集成 + `0643417` agent note；含原 `d6e7bc6`/`f602f94`）
- 合并提交：**`e8ee520`**（`--no-ff`，零冲突）
- 前一个 main：`cd4809f`（`impl-content-registry-addendum-v1`）
- tag：`impl-v0-integ-t56-v1` → `e8ee520`

## 1. 内容

- `wb_sim::fauna::snapshot`（编解码，1019 行）+ `fauna/system` 快照视图；`wb_sim::powers/{runtime,system,harness}` 借用化（不复制 WorldMap）+ `session` power phase；`session/{host,systems,tick,view_source}` 并集；`tests/fauna_save_view.rs`、`tests/powers_session.rs`、`session_root` 适配。
- 审校依据：`impl-review-v0-T5-fauna-save-view`（7.0 有条件通过，P0=2/P1=3 集成必改项）、`impl-review-v0-T6a`（7.4 有条件通过，P0=0/P1=6）；T6 收尾（PowerUsed/PowerRefused 事件、PowerState 入段、Undo/控制命令、drain_due_into）按审校结论留待 T6/T2 收尾任务。

## 2. 门禁（e8ee520）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2293 passed / 0 failed / 15 ignored**（日志 `tmp/recovery/train-w1-test-t56.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |

较上一合并 2263 → 2293 passed（+30）。

## 3. 推送与 tag

- `env -u GH_TOKEN bash workspace/scripts/push_game_github.sh --tags`：`cd4809f..e8ee520 HEAD -> main`、`[new tag] impl-v0-integ-t56-v1`，exit 0。

## 4. 清理

- `git worktree remove ../game-worktrees/v0-integ-t56 --force` ✓；`git branch -d feat/v0-integ-t56` ✓（was `0643417`）。

## 5. 回滚

- `git -C game revert -m 1 e8ee520`；本地锚点 `cd4809f`。
