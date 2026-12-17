# 合并报告：feat/i6-seedshare-v2 → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-seedshare-v2` 修复完成：分支 `feat/i6-seedshare-v2`，修复提交 `4d22782` + 合并 main `6164961` → `2e9a049`；P0-1（`from_wb2` 多字节 panic）、P1-1（报告基准表）已修；P2 修 6 项；测试 23→27；排在 `fix/patrol-d-p0` 之后）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `01bcad4bd1ada1bbf24216db049f1a0c0d998e55`（`01bcad4`，merge fix/patrol-d-p0） |
| 分支 commit（feat/i6-seedshare-v2） | `4d22782`（`fix(I6): SeedShare v2 P0 (from_wb2 UTF-8 panic) + P1 (report bench truth) + P2 fuzz/validation fixes + merge main`） |
| 合并提交（merge commit，--no-ff） | `1a8754d1843cf3c1caba938b23518832d05dbbce`（`1a8754d`） |
| 合并后本地 main | `1a8754d1843cf3c1caba938b23518832d05dbbce`（`1a8754d`） |
| 远端 main（`git ls-remote` 核对） | `1a8754d1843cf3c1caba938b23518832d05dbbce` ✓ 一致 |
| tag | `impl-i6-seedshare-v2-v1` → `1a8754d`（轻量 tag，已推送） |

合并提交信息：`merge(I6): SeedShare v2 complete param card (closed-set validation, wb2/json parse, roundtrip, fuzz) + review fixes (feat/i6-seedshare-v2)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i6-seedshare-v2` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `4d22782` |
| 审校/修复结论 | P0-1（`from_wb2` 多字节 panic）、P1-1（报告基准表）已修；P2 修 6 项（P2-4/P2-5 入后续）；测试 23→27（t24–t27；t17/t18 覆盖 `from_wb2`/`from_json` Unicode 边界 + 600 轮 fuzz）；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main(01bcad4) feat/i6-seedshare-v2` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i6-seedshare-v2`：**ort 自动合并成功，零冲突**（分支仅新增 `crates/wb_world/src/gen/seed_share/*`、`gen/seedshare_bench.rs`、`results/seedshare_*`、`wb_world/Cargo.toml` 新 `[[bin]]`、`gen/{mod,params}.rs` 小改、报告；与 main 的 `wb_world/src/{lib,hash,grid,elem}` 改动无重叠）。
- 变更统计：15 files / +5126：`crates/wb_world/src/gen/seed_share/{mod,parse,json,pairs,error,tests}.rs`、`src/gen/seedshare_bench.rs`、`src/gen/{mod,params}.rs`、`crates/wb_world/Cargo.toml`（`[[bin]] wb_world_seedshare_bench`，`test = false`）、`results/seedshare_{run1..3,check}.txt`、`docs/I6_SEEDSHARE_V2_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 7.10s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：47 个测试二进制合计 **1414 passed / 0 failed / 7 ignored** |

- `wb_world`：lib **239 passed / 1 ignored**（合并前 212 → 新增 27 = SeedShare v2 27 测）、property 5、terrain_contract 10、doctest 6 passed。
- 较合并前（1386 passed / 7 ignored）新增 **28 passed**（27 seedshare 测 + 1 doctest）；无既有回归。

## 4. SeedShare v2 自检复核（`cargo run --release --locked -p wb_world --bin wb_world_seedshare_bench -- --check`）

exit 0：`wb_world_seedshare_bench --check: OK`；`gen_version=2 schema_version=2`、`fields=83`、`wb2_len=2028`、`json_len=1615`；default / custom 规范卡样例 + 往返自检通过（输出含 `default_wb2`、`default_json`、`custom_wb2` 等规范样例；`--check` 逐字节一致与指令「bench --check 逐字节一致」相符）。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`01bcad4..1a8754d  HEAD -> main`、`* [new tag]  impl-i6-seedshare-v2-v1 -> impl-i6-seedshare-v2-v1`、`[push-game] 1a8754d -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `1a8754d1843cf3c1caba938b23518832d05dbbce` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-seedshare-v2` ✓；`git branch -d feat/i6-seedshare-v2` ✓（was 4d22782）；`git worktree prune` ✓。

## 7. 合并后 open

- P2-4/P2-5 遗留（按报告登记）；审校侧 `impl-review-i6-seedshare*` 可补记 `4d22782` 复验节。
- 未改 `GenParams`/`GEN_VERSION`/哈希口径/wb_save（报告 §最小改动），与 `wb_world::hash`（WBH2）无耦合。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 1a8754d1843cf3c1caba938b23518832d05dbbce`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 01bcad4bd1ada1bbf24216db049f1a0c0d998e55`。
