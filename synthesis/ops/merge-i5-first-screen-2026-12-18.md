# 合并报告：feat/i5-first-screen → main（2026-12-18）

- 指令来源：主进程 SendMessage（`i5-first-screen` 修复完成、可合并：分支 `feat/i5-first-screen` @ `a93e4ce`，已 merge main `a84e261` 零冲突；P0 1/1（F5 highwater/存档修复：存→退→Continue 读回 tick/人口/实体/state_hash 一致）；P1 修 5、P1-5 延后、P2 11；D44 deps 门禁过；`wb_app/src/session.rs`→`session/mod.rs`；可合并；**最高优先**，`v0-12`/`v0-10b` 依赖它先合）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `bbbaabebd834ca724597b65215c53ee28815763b`（`bbbaabe`，merge fix/arch-passgrid-cell-fix） |
| 分支 commit（feat/i5-first-screen） | `a93e4ce`（`fix(i5): first-screen P0 (F5 highwater/save) + P1×7 ... + merge main + P2 quick fixes`） |
| 合并提交（merge，--no-ff） | `a07459314f87ecd4778d78b4bbbe5803de346359`（`a074593`） |
| 合并后 main | `a07459314f87ecd4778d78b4bbbe5803de346359`（`a074593`） |
| 远端 main（`git ls-remote` 核对） | `a07459314f87ecd4778d78b4bbbe5803de346359` ✓ 一致 |
| tag | `impl-i5-first-screen-v1` → `a074593`（轻量 tag，已推送） |

合并提交信息：`merge(i5): first playable screen (menu -> new world gen -> world view with camera/zoom/HUD skeleton) + screenshots & headless metrics + review fixes (feat/i5-first-screen)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i5-first-screen` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `a93e4ce` |
| 主进程批准 | ✓ SendMessage 明文（最高优先） |

- 预览冲突：`git merge-tree` exit 0 零冲突（`Cargo.lock`/`Cargo.toml`/`wb_api/src/ui.rs`/`scripts/check_deps_gate.sh`/`.github/workflows/ci.yml` 等自动合并）。
- `git merge --no-ff feat/i5-first-screen`：**ort 自动合并成功，零冲突**。
- 变更统计：44 files / +9884 −160：`wb_app/src/{app_shell,atlas,headless,metrics,raster,scene,state,tour,lib,main}.rs`、`wb_app/src/screens/mod.rs`、`wb_app/src/session/{mod,bridge,tick_clock}.rs`、`wb_app/src/ui/{mod,font,i18n,theme}.rs`、`wb_app/src/{input,game_view,audio}/mod.rs`、`wb_app/tests/{save_roundtrip,screenshot_regression}.rs`、`crates/wb_api/src/ui.rs`、`crates/wb_app/Cargo.toml`、`Cargo.toml/lock`、`.github/workflows/ci.yml`、`scripts/check_deps_gate.sh`、`docs/I5_FIRST_SCREEN_REPORT.md`、`tests/screenshots/01..10_*.png`（10 张）+ `v0_first_screen_metrics.json`（删除 `i5_wbrender.png`）。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 2m 07s`，无 warning；含 Bevy 依赖重编译） |
| `cargo test --workspace --locked` | **exit 0**：62 个测试二进制合计 **1855 passed / 0 failed / 15 ignored** |

- 较合并前（1816 passed / 14 ignored）新增 39 passed +1 ignored（wb_app 新增测试 + 截图回归 1 个 `#[ignore]`）；无既有回归。
- 说明：本机首次 `test` profile 重编 Bevy 约 11 min 22 s（首次编译较久），随后测试快速通过。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`bbbaabe..a074593  HEAD -> main`、`* [new tag]  impl-i5-first-screen-v1 -> impl-i5-first-screen-v1`、`[push-game] a074593 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `a07459314f87ecd4778d78b4bbbe5803de346359` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/i5-first-screen` ✓；`git branch -d feat/i5-first-screen` ✓（was a93e4ce）；`git worktree prune` ✓。

## 6. 合并后待办

- `v0-12-hud-panels`（审校 7.5/10，P0=0/P1×5）暂不合，等 `v0-12-fix` 合并本分支并解冲突后另行通知；`v0-10b-assets-bind` 审校中（以本分支结构为准并集）。
- 截图基线：本次 `tests/screenshots/` 由 10 张新图 + `v0_first_screen_metrics.json` 取代旧 `i5_wbrender.png`；后续 `v0-10b` 重生成 01..10 截图。
- 审校侧 `impl-review-i5-first-screen*.md` 可补记 `a93e4ce` 复验节。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 a07459314f87ecd4778d78b4bbbe5803de346359`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard bbbaabebd834ca724597b65215c53ee28815763b`。
