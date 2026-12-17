# 合并报告：feat/i6-timeline → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-timeline` 修复完成：commit `87557f6`，含 merge main `3442e42` 零冲突；P1×2 全修、P2 14/14（完整 10/部分 4）；wb_save lib 113 passed/1 ignored（timeline 60/1）、集成 10、doctest 3（+15）；排在已入队分支之后合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `d7f7d78a7aa737e0d269ba9b4266cd11fa577d90`（`d7f7d78`，merge feat/i1-wbhash） |
| 分支 commit（feat/i6-timeline） | `87557f6`（`fix(I6): wb_timeline P1×2 + P2 quick fixes + merge main`） |
| 合并提交（merge commit，--no-ff） | `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4`（`f888a23`） |
| 合并后本地 main | `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4`（`f888a23`） |
| 远端 main（`git ls-remote` 核对） | `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4` ✓ 一致 |
| tag | `impl-i6-timeline-v1` → `f888a23`（轻量 tag，已推送） |

合并提交信息：`merge(I6): wb_save::timeline KeyframeIndex, TimelineScrubber, event bookmarks/causal chain, BranchNamespace + review fixes (feat/i6-timeline)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i6-timeline` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `87557f6` |
| 审校/修复结论 | 初评 `impl-review-i6-timeline*.md`；修复提交 `87557f6`（P1×2 全修、P2 14/14（完整 10/部分 4）；`docs/I6_TIMELINE_REPORT.md`）；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main(d7f7d78, 含 i1-wbhash 的 WBH2) feat/i6-timeline` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i6-timeline`：**ort 自动合并成功，零冲突**；`crates/wb_save/src/lib.rs` 自动并集（`pub mod timeline;` + `pub use timeline::{...}` 追加；原有 `blake3/codec/container/entities/error/fixture/migrate/replay/sections/terrain/world_hash`、`pub use wb_api::{PartsHash, StateHash}` 与 `world_hash` 导出全部保留；i1-wbhash 的 WBH2/HashCadence 重导出未受影响）。
- 变更统计：18 files / +5364：`crates/wb_save/src/timeline/{mod,keyframe,scrub,events,branch,view,bench}.rs`、`tests/{mod,keyframe,scrub,events,branch,view}.rs`、`wb_save/src/lib.rs` +11、`results/timeline_run1..3.txt`、`docs/I6_TIMELINE_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 15.19s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：47 个测试二进制合计 **1372 passed / 0 failed / 7 ignored** |

- `wb_save`：**lib 113 passed / 1 ignored**（timeline 60 passed / 1 ignored）、`save_contract` 10 passed、doctest 3 passed —— 与指令逐项一致（较合并前 +15 passed +1 ignored）。
- 较合并前（1311 passed / 6 ignored）合计 +61 passed +1 ignored；无既有回归（i1-wbhash WBH2 `save_contract` 金样测试仍全过）。

## 4. timeline 基准复核（`cargo test --release --locked -p wb_save --lib timeline::bench::tests::bench_timeline_run -- --ignored --exact --nocapture`）

exit 0（release，samples=3）：

| 指标 | 本机复核值 |
|---|---|
| keyframe index_build / lookup | 26.100 µs / 41.11 ns |
| scrub 128×128/1k kf40 | avg 2661.1 µs，worst 2.770 ms |
| scrub 128×128/1k kf400 | avg 3016.0 µs，worst 2.956 ms |
| scrub per-tick slope | 1.972 µs/tick（TestSim 最小夹具） |
| scrub 1024²/20k kf400 | 0 步 80.409 ms；worst 105.617 ms（min 92.963，max 107.321）；delta 25.208 ms |
| event index build 10k | 3.583 ms |

- 量级与报告（0 步 71.7 ms、399 步最坏 92.9 ms、增量 23.5 ms、1.4 µs/tick）同量级（共享负载下偏高 10–40%）；bench 不写 results 文件（运行后工作区干净）。0 步成本由「关键帧快照解码 + 起点 world_hash 校验」主导的结论复现。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`d7f7d78..f888a23  HEAD -> main`、`* [new tag]  impl-i6-timeline-v1 -> impl-i6-timeline-v1`、`[push-game] f888a23 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-timeline` ✓；`git branch -d feat/i6-timeline` ✓（was 87557f6）；`git worktree prune` ✓。

## 7. 合并后 open

- 审校侧 `impl-review-i6-timeline*.md` 可补记 `87557f6` 复验节（盘上未确认存在复验节，以主进程 SendMessage 为准）。
- P2 部分 4 项按报告登记；scrub 延迟由「快照解码 + 全图 hash」主导，UI 侧应后台线程/缓存（见 `docs/I6_TIMELINE_REPORT.md` §与 save-bench 对照）。
- 后续 `wb_save` 合并者（如 `i6-pipeline-roundtrip`、`i6-realdriver`）注意与 `timeline` 模块并集及 WBH2 口径。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 f888a23f166ed78c6e1eebcc2edf731df9b5a3c4`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard d7f7d78a7aa737e0d269ba9b4266cd11fa577d90`。
