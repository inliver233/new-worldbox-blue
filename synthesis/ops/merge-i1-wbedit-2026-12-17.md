# 合并报告：feat/i1-wbedit → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i1-wbedit` 修复完成：branch `feat/i1-wbedit`，新 commit `1fd8e95`，合并 main `1d331e0`；P1-1/P1-2 闭合 + P2 6 项、EditOp 共 19 个；edit 测试 46 项、wb_world lib 164 通过；排在已入队分支之后）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `4d45329d744296321b85c14fdae188c907177306`（`4d45329`，merge feat/i6-story） |
| 分支 commit（feat/i1-wbedit） | `1fd8e95`（`fix(I1): close wbedit review P1-1/P1-2 + P2 batch; gen-aligned rehydro flux/water-only flow_dir, 19 EditOps, merge main`） |
| 合并提交（merge commit，--no-ff） | `d422a0cc6d2750db7ed2b2673801461c4ef0db57`（`d422a0c`） |
| 合并后本地 main | `d422a0cc6d2750db7ed2b2673801461c4ef0db57`（`d422a0c`） |
| 远端 main（`git ls-remote` 核对） | `d422a0cc6d2750db7ed2b2673801461c4ef0db57` ✓ 一致 |
| tag | `impl-i1-wbedit-v1` → `d422a0c`（轻量 tag，已推送） |

合并提交信息：`merge(I1): wb_world::edit canonical edit ops, invariants, dirty/effects, edit log, pending_hydro/rehydro + review fixes (feat/i1-wbedit)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支 | ✓（工作区仅 stray `Cargo.toml` 改动，未纳入提交） |
| `game-worktrees/i1-wbedit` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `1fd8e95`（含 `1d331e0` merge main `e557e4f`） |
| 审校结论 | 初评（`ad0a891`）：有条件通过 8.4/10，P0×0、P1×2、P2×13（`synthesis/qa/impl-review-i1-wbedit.md` / `-SUMMARY.md`）；修复提交 `1fd8e95` 闭合 P1-1（`pending` 分片中途重编辑重置 cursor + 回归测试）与 P1-2（rehydro `flow_level` 改 gen 对齐 flux / 仅水格写 `flow_dir`）+ P2 6 项、EditOp 19 个；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main feat/i1-wbedit` exit 0 零冲突（`wb_world/src/lib.rs` 自动并集） |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i1-wbedit`：**ort 自动合并成功，零冲突**；合并后 `crates/wb_world/src/lib.rs` 模块：`chunk; eco; edit; elem; error; r#gen; grid; terrain;`（`pub mod edit;` 与导出均在位，`WorldMap`/`gen`/`elem` 等保留）。
- 变更统计：12 files / +7903：`crates/wb_world/src/edit/{mod,op,apply,hydro,log,bench,tests}.rs`（7 文件，`tests.rs` 3908 行）、`crates/wb_world/src/lib.rs` +7、`results/edit_run1..3.txt`、`docs/I1_WBEDIT_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 6.48s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：44 个测试二进制合计 **1155 passed / 0 failed / 5 ignored** |

- `wb_world`：**lib 180 passed / 1 ignored**（合并前 lib 134 → 新增 46 项 edit 测试，与「edit 测试 46 项」一致）；`property` 5 passed、`terrain_contract` 10 passed、doctest 3 passed。
- 较合并前（1108 passed / 4 ignored）合计 +47 passed +1 ignored（46 edit 单测 + 1 doctest/edit 示例计数；ignored 为 edit bench `#[ignore]`）；无既有回归。
- 未跑 `edit` 基准（指令未强制；报告载 10k 单格 12.3ms、全图刷 110ms、分片排空 66.9ms、`rehydro_full` 67.7ms 略高于 60ms 记 open）。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`4d45329..d422a0c  HEAD -> main`、`* [new tag]  impl-i1-wbedit-v1 -> impl-i1-wbedit-v1`、`[push-game] d422a0c -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `d422a0cc6d2750db7ed2b2673801461c4ef0db57` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/i1-wbedit` ✓；`git branch -d feat/i1-wbedit` ✓（was 1fd8e95）；`git worktree prune` ✓。

## 6. 合并后待办（来自指令的 Open 项）

- `SetFertility` 的 `EcoDynamic.aux` 子编号走 INBOX 契约变更；`EditLog` 多格 op 有损（记录/说明）；`rehydro_full` 67.7ms 略高于 60ms 预算记 open；局部 flux 近似。
- 审校侧：`impl-review-i1-wbedit*.md` 可补记 `1fd8e95` 复验节。
- 后续 `i1-wbhash`（未合并）会与 `wb_world/src/lib.rs` 交互（并集保留 `edit` 与 `hash`）。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 d422a0cc6d2750db7ed2b2673801461c4ef0db57`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 4d45329d744296321b85c14fdae188c907177306`。
