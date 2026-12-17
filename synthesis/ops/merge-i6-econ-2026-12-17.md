# 合并报告：feat/i6-econ → main（2026-12-17）

- 指令来源：主进程 SendMessage【主进程裁决 · 批准合并 `feat/i6-econ`】（审校有条件通过 8.5/10；P1×2 已修）。
- 按 `synthesis/ops/game_merge_runbook.md` 执行。
- 仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `d99793a1db62b77173bc3c13837ae4f1d98eb6cf`（`d99793a`） |
| 分支 commit（feat/i6-econ） | `814c5bf65b1b6b7194a78f1d3e389daeca2df443`（`814c5bf`） |
| 合并提交（merge commit，--no-ff） | `68ad7c23e3112400e2a6de12580451c68b61dd2f`（`68ad7c2`） |
| 合并后 main | `68ad7c23e3112400e2a6de12580451c68b61dd2f`（`68ad7c2`） |

合并提交信息：
`merge(I6): wb_sim::econ T0 stock/recipes + T1 Q12 market + T2-lite trade + T3-lite tax/treasury/stability + review fixes (feat/i6-econ)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且工作区干净 | ✓（`git status --short` 空） |
| `game-worktrees/i6-econ` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `814c5bf` |
| 审校结论 | 有条件通过 8.5/10；P0×0、P1×2、P2×12（`synthesis/qa/impl-review-i6-econ.md`）；修复提交 `814c5bf` 含 P1-1（desired 注释统一为 `max(0, target−c)` 口径）、P1-2（`try_trade` 买方导入后复位 `scan_failed` + 回归测试）、YEAR_LEDGER 年度税、溢出钳制、报告 v1.1 |
| 主进程批准 | ✓ SendMessage 明文 |
| 分支是否已含旧 main | 含 `1736fc8`（落后于旧 main `d99793a`，即缺 i4-wbheadless 合并） |

## 3. 冲突与解决

- `git merge --no-ff feat/i6-econ`：**ort 策略自动合并成功，零冲突**（审校预期的 `crates/wb_sim/src/lib.rs` 2 处文本冲突未发生：main 侧 i4-wbheadless 未改 `wb_sim/src/lib.rs`）。
- 合并后 `crates/wb_sim/src/lib.rs` 导出核对：`pub mod budget; command; econ; freq; phase; schedule; timewheel;` 与 `pub use budget/command/econ/freq/phase/schedule/timewheel` 均保留，全部模块在位。
- 变更统计：13 files changed, 4632 insertions(+), 1 deletion(-)（`crates/wb_sim/src/econ/*` 7 文件 + `results/econ_run1..3.txt` + `docs/I6_ECON_REPORT.md` + `wb_sim/src/lib.rs` +6/−1）。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 2.73s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：37 个测试二进制合计 **631 passed / 0 failed / 1 ignored** |

- `wb_sim` 测试套件：117 项 = **116 passed / 1 ignored**（ignored 为 release 性能基准，符合 `TESTING.md` 约定）；econ 相关 47 项全过。
- 未执行 `cargo bench`（本次指令只要求 fmt/clippy/test --locked；P2/open 项如基准 profile 复测留在 ST §6 登记）。

## 5. 推送

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh`（token 由脚本从 `.secrets/gh_token.txt` 读取，未落盘、未打印）。
- 输出：`To https://github.com/inliver233/new-worldbox-game.git` / `d99793a..68ad7c2  HEAD -> main` / `[push-game] 68ad7c2 -> inliver233/new-worldbox-game main`；**exit 0**。
- 里程碑 tag：本次未打（I6 尚未完整；`impl-i1` 等里程碑 tag 待主进程指令）。
- 远端 main hash 核对：推送时远端 main = `68ad7c2`（`d99793a..68ad7c2`）；后续 `feat/i6-life` 合并推送时经 `git ls-remote` 核对远端已前进至 `e557e4f`（含本合并 `68ad7c2`）。按 U35/D35，游戏仓每次合并门禁通过后均必须经 `workspace/scripts/push_game_github.sh` 推送。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-econ` ✓（worktree 干净，无强制）
- `git branch -d feat/i6-econ` ✓（`Deleted branch feat/i6-econ (was 814c5bf)`）
- `git worktree prune` ✓；主仓库 `git status --short` 为空。

## 7. 合并后待办 / 遗留（非阻断）

- 审校 P2 系列（年度税触发用 `tick/40 % 10` 而非 `YEAR_LEDGER due()`、`Instant` 位于 wb_sim 测试、公开 API 溢出边界等 12 条）已在 `impl-review-i6-econ.md` 登记，可在后续 polish 任务处理。
- `econ` 报告 v1.1 数字为 worktree 原 profile 口径；如主进程要求，可另立「合并后按 main profile 复测基准并更新报告」任务。
- 后续 `feat/i3-wbai` / `feat/i6-life` / `feat/i6-poli` 合入时预计与 `crates/wb_sim/src/lib.rs` 冲突：按 runbook §4 取并集（`econ`/`ai`/`life`/`poli` 模块导出全部保留）。

## 8. 回滚

- 本地未推送回退：`git -C game reset --hard d99793a1db62b77173bc3c13837ae4f1d98eb6cf`（仅本地；现已推送，勿用）。
- 已推送回退：`git -C game revert -m 1 68ad7c23e3112400e2a6de12580451c68b61dd2f`（保留历史，门禁通过后再推）。
