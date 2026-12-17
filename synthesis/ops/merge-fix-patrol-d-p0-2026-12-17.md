# 合并报告：fix/patrol-d-p0 → main（2026-12-17）

- 指令来源：主进程 SendMessage（`fix/patrol-d-p0` @ `9820324`；巡检 D 线 P0×2 + P1×7 + P2 3 项修复：`wb_headless` 解析器深度上限、`wb_data` `pair_cache` TOCTOU 竞态；API 变更〔Flow 构造器、`ElemLayer`、`SourceSet`〕主进程已接受；新增 14 测试）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4`（`f888a23`，merge feat/i6-timeline） |
| 分支 commit（fix/patrol-d-p0） | `9820324`（`fix(stability): patrol-D P0 (headless parser depth limit, wb_data pair_cache race/panic) + P1 quick fixes + tests`） |
| 合并提交（merge commit，--no-ff） | `01bcad4bd1ada1bbf24216db049f1a0c0d998e55`（`01bcad4`） |
| 合并后本地 main | `01bcad4bd1ada1bbf24216db049f1a0c0d998e55`（`01bcad4`） |
| 远端 main（`git ls-remote` 核对） | `01bcad4bd1ada1bbf24216db049f1a0c0d998e55` ✓ 一致 |
| tag | `fix-patrol-d-p0-v1` → `01bcad4`（轻量 tag，已推送） |

合并提交信息：`fix(stability): patrol-D P0 (headless parser depth limit, wb_data pair_cache race/panic) + P1 quick fixes + tests`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/fix-patrol-d-p0` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `9820324`（基于 `3442e42`） |
| 主进程批准 / API 变更 | ✓ SendMessage 明文接受 Flow 构造器、`ElemLayer`、`SourceSet` 变更（最小增量，报告 `docs/PATROL_D_FIX_REPORT.md` 已记） |
| 预览冲突 | `git merge-tree`：仅 `crates/wb_world/src/lib.rs` 1 处冲突（`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`、`grid.rs`、`eco.rs` 自动合并成功） |

- 冲突解决（runbook §4 并集）：`crates/wb_world/src/lib.rs` 导出段 —— 保留 main 的 `pub use hash::{…}` 全量导出，同时保留分支的 `pub use grid::{MAX_WORLD_EDGE, MemoryStats, WorldGrid, WorldMap};`（`MAX_WORLD_EDGE` 为分支在 `grid.rs` 新增常量，已随 `grid.rs` 自动合入）。
- 变更统计：23 files / +1264 −122：`wb_data/src/{index,load,validate}.rs` + `tests/{index_match,pipeline}.rs`（pair_cache 竞态与 load 加固）、`wb_headless/src/{cli,json,scenario_file}.rs` + `tests/cli.rs`（解析器深度上限）、`wb_path/src/{flow,lib,queue,types}.rs` + `benches/path_bench.rs`（Flow 构造器/`SourceSet` 等 API 变更）、`wb_world/src/{eco,error,grid,lib}.rs` + `elem/{layer,tests}.rs`（`ElemLayer`/`MAX_WORLD_EDGE`）、`Cargo.toml`（新增 `[profile.release.package.wb_narrative] overflow-checks = true`）、`docs/{PATROL_D_FIX_REPORT,TOOLCHAIN_COMPLIANCE_REPORT}.md`。
- `Cargo.toml` 核对：`repository = "https://github.com/inliver233/new-worldbox-game.git"` 保留正确；分支新增的 `wb_narrative` release overflow-checks 已并入。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 16.05s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：47 个测试二进制合计 **1386 passed / 0 failed / 7 ignored** |

- 较合并前（1372 passed / 7 ignored）新增 **14 passed**，与指令「新增 14 测试」一致；无既有回归。
- 压测（巡检 D 线）由修复方/审校在分支侧完成（指令称「fmt/clippy/release 压测通过」），本次合并门禁按标准执行。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`f888a23..01bcad4  HEAD -> main`、`* [new tag]  fix-patrol-d-p0-v1 -> fix-patrol-d-p0-v1`、`[push-game] 01bcad4 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `01bcad4bd1ada1bbf24216db049f1a0c0d998e55` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/fix-patrol-d-p0` ✓；`git branch -d fix/patrol-d-p0` ✓（was 9820324）；`git worktree prune` ✓；工作区干净。

## 6. 合并后注意

- API 变更（Flow 构造器、`ElemLayer`、`SourceSet`）已进 main；尚未合并的 `i3-wbnet`、`i6-realdriver`、`i6-pipeline-roundtrip` 等若引用 `wb_path::Flow` / `wb_world::elem::ElemLayer` 需适配。
- `[profile.release.package.wb_narrative] overflow-checks = true` 已加入；`wb_narrative` 基准口径变为 OC profile（D-10 一致）。
- `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 自动合并（新增/微调 2 行），无冲突。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 01bcad4bd1ada1bbf24216db049f1a0c0d998e55`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard f888a23f166ed78c6e1eebcc2edf731df9b5a3c4`。
