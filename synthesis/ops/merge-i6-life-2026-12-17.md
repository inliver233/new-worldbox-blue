# 合并报告：feat/i6-life → main（2026-12-17）

- 指令来源：主进程 SendMessage【主进程裁决 · 批准合并 `feat/i6-life`】（审校有条件通过 8.3/10，P1×2 已修 + P2 13 项已修；跟进指令 U35/D35：门禁通过后必须推送并核对远端 main hash）。
- 按 `synthesis/ops/game_merge_runbook.md` 执行。
- 仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `68ad7c23e3112400e2a6de12580451c68b61dd2f`（`68ad7c2`，merge feat/i6-econ） |
| 分支 commit（feat/i6-life） | `647c41817ff103cdeac63f7201c16f8d9f33578b`（`647c418`，含 merge main `fe29d50` ← `68ad7c2`、`d99793a`） |
| 合并提交（merge commit，--no-ff） | `e557e4f4f5b94f6878a1baae80dae967dbd43f4d`（`e557e4f`） |
| 合并后本地 main | `e557e4f4f5b94f6878a1baae80dae967dbd43f4d`（`e557e4f`） |
| 远端 main（`git ls-remote` 核对） | `e557e4f4f5b94f6878a1baae80dae967dbd43f4d`（`e557e4f`，与本地一致 ✓） |

合并提交信息：
`merge(I6): wb_sim::life Person/Roster, needs, health/death, mood/memory, relations, lifecycle & P0 LifeEvents + review fixes (feat/i6-life)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且工作区干净 | ✓（`git status --short` 空） |
| `game-worktrees/i6-life` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `647c418` |
| main 已为分支祖先（分支已含 `68ad7c2`） | ✓（`merge-base --is-ancestor main feat/i6-life` = 0；快照式合并，零冲突） |
| 审校结论 | 有条件通过 8.3/10；P0×0、P1×2、P2×16（`synthesis/qa/impl-review-i6-life.md` / `-SUMMARY.md`）；修复提交 `647c418` 含 P1-1（仅户主死亡触发 `inherit_in_household` + 户主变更 + t46）、P1-2（`LIFE_EVENT` 季评估确定性轮转 `eval_cursor`/`last_eval_tick` + t44/t47）、P2 13 项；life 测试 48、wb_sim 165（164 passed + 1 ignored） |
| 主进程批准 | ✓ SendMessage 明文 |

## 3. 冲突与解决

- `git merge --no-ff feat/i6-life`：**ort 策略自动合并成功，零冲突**（`main` 68ad7c2 已是分支祖先）。
- 合并后 `crates/wb_sim/src/lib.rs` 导出核对：
  - `pub mod`：`budget; command; econ; freq; life; phase; schedule; timewheel;`（13 行、8 个模块全部在位，econ 与 life 并存）
  - `pub use`：`life::{LifeConfig, LifeState, tick_life};` 追加，`budget/command/econ/freq/phase/schedule/timewheel` 全部保留。
- 变更统计：14 files changed, 8607 insertions(+)（`crates/wb_sim/src/life/*` 7 文件 8106 行、`examples/life_bench.rs`、`results/life_run1..3.txt`、`wb_sim/src/lib.rs` +3、`docs/I6_LIFE_REPORT.md`）。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 2.10s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：37 个测试二进制合计 **679 passed / 0 failed / 1 ignored** |

- `wb_sim` lib 测试：**164 passed / 1 ignored**（= 165；ignored 为 release 性能基准，符合 `TESTING.md` 约定）；life 相关 48 项全过。
- 较合并前（631 passed）新增 48 项，与 life 测试数吻合；无既有测试回归。
- 未执行 `cargo bench`（指令只要求 fmt/clippy/test --locked）。

## 5. 推送（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh`（token 由脚本从 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读取，未写入任何文件/日志/`.git/config`，未打印）。
- 输出：`To https://github.com/inliver233/new-worldbox-game.git` / `68ad7c2..e557e4f  HEAD -> main` / `[push-game] e557e4f -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：`git ls-remote ... refs/heads/main` = `e557e4f4f5b94f6878a1baae80dae967dbd43f4d` = 本地 `rev-parse HEAD` ✓。
- 里程碑 tag：本次未打（I6 尚未完整；`impl-i1` 等里程碑 tag 待主进程指令）。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-life` ✓（干净，无强制）
- `git branch -d feat/i6-life` ✓（`Deleted branch feat/i6-life (was 647c418)`）
- `git worktree prune` ✓；主仓库 `git status --short` 为空。

## 7. 合并后待办 / 遗留（非阻断）

- 审校遗留 open 项（`wb_data` 表消费、`DeathCause/HazardKind` 映射、custody、相位分组、生育力公式校准等）已在 `impl-review-i6-life.md` 登记。
- 预算份额：life 2,000 具名 §06 份额 0.10 ms 略超但仍在 BUD-CYC 0.20/0.30 ms 内，报告已如实标注；可随主进程裁决调份额或做相位分组。
- 后续 `feat/i3-wbai` / `feat/i6-poli` / `feat/i6-story` / `feat/i6-wx` 合入时预计与 `crates/wb_sim/src/lib.rs` 冲突：按 runbook §4 取并集（`econ`/`life` 及各自模块导出全部保留）。

## 8. 回滚

- 本地未推送回退：`git -C game reset --hard 68ad7c23e3112400e2a6de12580451c68b61dd2f`（仅本地；现已推送，勿用）。
- 已推送回退：`git -C game revert -m 1 e557e4f4f5b94f6878a1baae80dae967dbd43f4d`（保留历史，门禁通过后再推）。
