# 合并报告：feat/i5-wbrender → main（2026-12-17）

- 指令来源：主进程 SendMessage（修复完成 `cce7a1d`，P1×2/P2×12 已修，wb_render 94 测、wb_app 6 测，截图 `tests/screenshots/i5_wbrender.png`；排 i2-wbdata、i1-wbblake3 之后；合并报告需确认 main 上 wb_render/wb_app 测试数与截图 sha256）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2`（`7ccccd7`，merge feat/i1-wbblake3） |
| 分支 commit（feat/i5-wbrender） | `cce7a1d`（`fix(I5): close review P1x2 + P2 batch; merge main (lock aligned)`） |
| 合并提交（merge commit，--no-ff） | `4122a556e1824f4ac4f1b55b7b4505110e28785d`（`4122a55`） |
| 合并后本地 main | `4122a556e1824f4ac4f1b55b7b4505110e28785d`（`4122a55`） |
| 远端 main（`git ls-remote` 核对） | `4122a556e1824f4ac4f1b55b7b4505110e28785d` ✓ 一致 |
| tag | `impl-i5-wbrender-v1` → `4122a55`（轻量 tag，已推送） |

合并提交信息：`merge(I5): wb_render camera/zoom, chunk visibility, 48B sprite batches, lighting contracts + wb_app skeleton + review fixes (feat/i5-wbrender)`

## 2. 预检与冲突解决

- 预检：main 干净；`i5-wbrender` worktree 干净；commit `cce7a1d` 与指令一致；审校（初评 fb3d3e9 有条件通过 8.3/10 P1×2）修复提交 `cce7a1d` 含 P1×2 + P2 batch；主进程批准明文。
- `git merge --no-ff feat/i5-wbrender`：**2 处冲突**，按 runbook §4 解决：
  1. **`Cargo.lock`**：`git checkout --theirs Cargo.lock` 取分支版（含 Bevy 0.20.1 399 包 + `wb_save→wb_world`），其余冲突解决后 `cargo generate-lockfile` 重建，`cargo metadata --locked` 通过；与分支版 `Cargo.lock` 的差异**仅** `wb_data` 依赖条目新增 `blake3/ron/serde/wb_api`（来自已合并的 i2-wbdata），**无任何第三方包版本变化**（`serde=1.0.230`、`ron=0.12.3`、`blake3=1.8.9`、`bevy=0.20.1` 保持；共 412 包）。
  2. **`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`**：双方各自追加章节 —— 保留 HEAD 侧「§4 I2 wb_data 依赖引入补记」与分支侧「§7 I5 追加：Bevy 0.20.1 首次引入记录」**两段并存**（并集，无删减）。
- 其余文件（根 `Cargo.toml` `[workspace.dependencies] bevy = "=0.20.1"`、`crates/wb_app/Cargo.toml`、`wb_render/**`、`wb_app/**`）自动合并成功。
- 变更统计：30 文件 / +13948 −25（`wb_render` 源码 anim/camera/instance/lighting/tiles/ui/palette/quality/shaders 等、`wb_app` 主程序与截图回归、`tests/screenshots/i5_wbrender.png` 361,610 B、`docs/I5_WBRENDER_REPORT.md`、`Cargo.lock`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`）。
- **附带异常处理**：合并前主仓库工作区出现一处非本次合并产生的未提交改动（根 `Cargo.toml` `repository` 由 `new-worldbox-blue` 改为 `new-worldbox-game`，mtime 21:08）。为避免带入合并提交，合并前已 `git stash push` 暂存（`stash@{0}`）；**未提交、未回滚**，请主进程裁决是否落盘该 URL 修正（报告 `merge-i1-wbblake3-2026-12-17.md` §9 亦有记录）。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 9.93s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：43 个测试二进制合计 **860 passed / 0 failed / 2 ignored** |

- 较合并前（759 passed / 2 ignored）新增 101 passed：**wb_render lib 94 passed + 1 doctest**（95）、**wb_app lib 6 passed**（6）；`wb_app/tests/screenshot_regression.rs` 在默认 feature（`bevy_view` 关）下 0 tests（`#[cfg(feature = "bevy_view")]`），故不计入默认门禁。
- ignored 2 项 = wb_data release bench + wb_core `bench_blake3_throughput`。

## 4. 截图与基线

- `tests/screenshots/i5_wbrender.png`：361,610 B，**sha256 = `38e4545b60cd84f78b4c537772a648a7ed72f5f274a982ea2646fd47eda62dfd`**（与提交内文件一致；合并未改动）。
- 说明：截图回归测试（`wb_app --features bevy_view --test screenshot_regression -- --ignored`）依赖 GPU/窗口 + 首次编译 Bevy，本次默认门禁未运行（与分支报告口径一致）；如需可在后续 GPU runner 复跑并对比 sha256。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`7ccccd7..4122a55  HEAD -> main`、`* [new tag]  impl-i5-wbrender-v1 -> impl-i5-wbrender-v1`、`[push-game] 4122a55 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `4122a556e1824f4ac4f1b55b7b4505110e28785d` ✓；远端 tags = `impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`、`impl-i5-wbrender-v1`。

## 6. 清理

- `git worktree remove ../game-worktrees/i5-wbrender` ✓；`git branch -d feat/i5-wbrender` ✓（was cce7a1d）；`git worktree prune` ✓；主仓库 `git status --short` 空。
- 备注：`stash@{0}`（上述 stray Cargo.toml 改动）保留未动。

## 7. 合并后待办

- `i6-audio`（`1e0d138`）依赖本分支：`crates/wb_render/src/lib.rs` 需取 i5 版并加 `pub mod audio;`（合并时按 runbook 并集处理）。
- 审校遗留 P2 已在 `impl-review-i5-wbrender.md`/报告登记；`bevy_view` 可选 CI job 待主进程裁决（Linux 系统依赖 + ~399 包白名单）。
- `Cargo.toml` 的 `repository` URL 修正待主进程裁决（见 §2）。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 4122a556e1824f4ac4f1b55b7b4505110e28785d`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2`。
