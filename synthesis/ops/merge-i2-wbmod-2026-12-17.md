# 合并报告：feat/i2-wbmod → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i2-wbmod` 复验通过，可合并；对象分支 `feat/i2-wbmod` @ `1c89032`；P1 2/2、P2 12/14 闭合，残留仅 P3；wb_mod 73 测 + wb_data 64 测全过；merge-tree 仅 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 1 处文档冲突）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `3442e4299777c61fadaa6a8e4e9677cef49ceb3a`（`3442e42`，chore: Cargo.toml repository URL） |
| 分支 commit（feat/i2-wbmod） | `1c89032`（merge main `7ccccd7`，含修复 `53094d3`） |
| 合并提交（merge commit，--no-ff） | `899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a`（`899a1f5`） |
| 合并后本地 main | `899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a`（`899a1f5`） |
| 远端 main（`git ls-remote` 核对） | `899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a` ✓ 一致 |
| tag | `impl-i2-wbmod-v1` → `899a1f5`（轻量 tag，已推送） |

合并提交信息：`merge(I2): wb_mod manifest/deps plan, 5-stage overlay, 8 PatchOps, transactional enable, mod_data codec + review fixes (feat/i2-wbmod)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i2-wbmod` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `1c89032` |
| 审校/复验结论 | 复验（`1c89032`）通过：P1 2/2、P2 12/14 闭合（P2-8/10 披露合理），残留仅 P3；`impl-review-i2-wbmod-SUMMARY.md` §复验结论；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree`：仅 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 1 处文档冲突；`Cargo.lock` 自动合并成功 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i2-wbmod`：1 处冲突按 runbook §4 解决 —— `docs/TOOLCHAIN_COMPLIANCE_REPORT.md`：**保留两节**，顺序为 `§4 I2 wb_data 补记` → `§5 I2 wb_mod 依赖引入补记`（分支侧）→ `§7 I5 Bevy 0.20.1 引入记录`（main 侧），无删减。
- `Cargo.lock` 自动合并结果核对：`wb_mod` 依赖 `ron/serde/wb_data` 在位；`wb_save` 依赖 `wb_api/wb_core/wb_data/wb_world` 在位（main 的 `wb_save→wb_world` 保留）；`cargo metadata --locked` 通过。
- 变更统计：24 files / +9989 −18（`crates/wb_mod/src/{lib,manifest,deps,overlay,patch,manager,moddata,reload,sysid,version,diag,hash}.rs`、`tests/{common/mod,deps_plan,manager_reload,overlay_pipeline}.rs`、`examples/bench_wbmod.rs`、`results/run1..3.txt`、`crates/wb_mod/Cargo.toml`、`Cargo.lock`、`docs/I2_WBMOD_REPORT.md`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`）。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 6.20s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：47 个测试二进制合计 **1228 passed / 0 failed / 5 ignored** |

- `wb_mod` 测试：**73**（lib 21 + `deps_plan` 13 + `manager_reload` 9 + `overlay_pipeline` 30）；`wb_data` 测试 64 + 1 doctest 全过。
- 较合并前（1155 passed / 5 ignored）新增 73 passed；无既有回归。

## 4. 基准复核（`cargo run --release --locked -p wb_mod --example bench_wbmod`）

exit 0（release；baseline raw_defs=53 / concrete 64 / rules 29 / files 67）：

| mods | resolve_ms | apply_ms | validate_ms | hash_ms | ok | content_hash |
|---|---|---|---|---|---|---|
| 1 | 0.002 | 2.276 | 0.307 | 2.231 | true | `816ec044c4c264ac` |
| 10 | 0.014 | 2.554 | 0.337 | 2.325 | true | `12730f701a7008b8` |
| 50 | 0.115 | 2.644 | 0.336 | 2.278 | true | `1bb376be59898f6e` |

- 与审校复核值（resolve 0.002/0.013/0.100；apply 2.060/1.939/2.109；validate 0.328/0.330/0.320；hash 2.205/1.851/2.069）同量级（本机共享负载下 apply/hash 略高 +10–26%）；三档 `ok=true`，内容哈希 4 次一致（审校记录口径）。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`3442e42..899a1f5  HEAD -> main`、`* [new tag]  impl-i2-wbmod-v1 -> impl-i2-wbmod-v1`、`[push-game] 899a1f5 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a` ✓；远端 tags 新增 `impl-i2-wbmod-v1`。

## 6. 清理

- `git worktree remove ../game-worktrees/i2-wbmod` ✓；`git branch -d feat/i2-wbmod` ✓（was 1c89032）；`git worktree prune` ✓。

## 7. 合并后待办 / open（不阻塞，主进程裁决 P2-10/P2-5 记录于此）

- 主进程裁决：P2-10 / P2-5 不阻塞合并，作为 open 记录。
- 残留 P3：`ReloadPolicy` 默认值文档等（复验报告 §复验结论）；P2-8/P2-10 披露合理。
- 审校侧：`impl-review-i2-wbmod*.md` 复验节已含 `1c89032` 记录。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 899a1f5cbbc0d7ec05ef6550d9bb92a59165cf1a`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 3442e4299777c61fadaa6a8e4e9677cef49ceb3a`。
