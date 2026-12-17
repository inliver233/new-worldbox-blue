# 合并报告：fix/patrol-e-ci → main（2026-12-17）

- 指令来源：主进程 SendMessage（`fix/patrol-e-ci` @ `4527786`；修 dependency-gate（forbid 作用整棵树误伤合法链 + cargo tree --offline 缺缓存）→ `scripts/check_deps_gate.sh` + `scripts/check_unsafe_scan.sh`、去 `--offline`、按合同口径调禁止边、两次 cargo 调用重建依赖图；CI 补 rust-cache、`ci.yml` 加 nightly-ignored 作业/workflow_dispatch/concurrency；P1 3 项、P2 4 项；可合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `53b5d43754561c4b5438702b663fefc77b55fdf3`（`53b5d43`，merge feat/arch-sim-composition-root） |
| 分支 commit（fix/patrol-e-ci） | `4527786`（`ci: fix dependency-gate (forbid closure false positives, offline fetch) + patrol-E quick fixes + report`） |
| 合并提交（merge commit，--no-ff） | `1f5be7e71a9be1ec52517715a557d713a1a36055`（`1f5be7e`） |
| 合并后本地 main | `1f5be7e71a9be1ec52517715a557d713a1a36055`（`1f5be7e`） |
| 远端 main（`git ls-remote` 核对） | `1f5be7e71a9be1ec52517715a557d713a1a36055` ✓ 一致 |
| tag | `impl-fix-patrol-e-ci-v1` → `1f5be7e`（轻量 tag，已推送） |

合并提交信息：`ci: fix dependency-gate (forbid closure false positives, offline fetch) + patrol-E quick fixes + report`

## 2. 预检与冲突解决

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/fix-patrol-e-ci` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `4527786`（基线 `f888a23`） |
| 主进程批准 | ✓ SendMessage 明文 |

- 预览冲突：`git merge-tree` → 仅 `crates/wb_path/src/flow.rs` 1 处；`.github/workflows/ci.yml`、`wb_data/src/validate.rs`、`wb_path/src/queue.rs`、`wb_world/src/edit/apply.rs` 自动合并成功。
- 冲突解决（runbook §4 并集）：`crates/wb_path/src/flow.rs` `FlowBuilder::new` 文档注释 —— 保留 main 的 `/// # Errors` 文档段 + 分支的 `// reason:` 说明行（供 `#[allow(clippy::too_many_arguments)]` 解释），不改代码。
- 变更统计（分支相对基线）：含 `.github/workflows/ci.yml`、`scripts/check_deps_gate.sh`、`scripts/check_unsafe_scan.sh`、`docs/PATROL_E_CI_FIX_REPORT.md`（及 patrol-E 快速修复：`wb_core/src/{blake3,fixed}.rs`、`wb_data/src/{generator,validate}.rs`、`wb_mod/src/overlay.rs`、`wb_narrative/src/gateway.rs` + `examples/bench_narrative.rs` 重命名等）。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 16.70s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：57 个测试二进制合计 **1701 passed / 0 failed / 12 ignored** |
| `bash scripts/check_deps_gate.sh` | **exit 0**：依赖门禁通过（13 active + wb_script 未创建；normal 白名单 19 包、dev 空；R0 v0.3 依赖方向合规） |
| `bash scripts/check_unsafe_scan.sh` | **exit 0**：unsafe 文本扫描通过 |

- 较合并前（1699 passed / 10 ignored）passed +2、ignored +2；无既有回归。
- 备注：`--locked` 与脚本均直接使用；`scripts/check_deps_gate.sh` 空缓存/负例验证由修复方与审校在分支侧完成。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`53b5d43..1f5be7e  HEAD -> main`、`* [new tag]  impl-fix-patrol-e-ci-v1 -> impl-fix-patrol-e-ci-v1`、`[push-game] 1f5be7e -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `1f5be7e71a9be1ec52517715a557d713a1a36055` ✓。
- 在线验证待办（分支报告）：推送后在线验证 dependency-gate 与 nightly-ignored 工作流。

## 5. 清理

- `git worktree remove ../game-worktrees/fix-patrol-e-ci` ✓；`git branch -d fix/patrol-e-ci` ✓（was 4527786）；`git worktree prune` ✓。

## 6. 合并后注意

- `i0-verify-entry` 若后续合并会改 `.github/workflows/ci.yml`：以本分支的 rust-cache/nightly-ignored/concurrency + 新 scripts 与 i0 的 10 阶段 ci.yml 并集保留（主进程已指示）。`fix/patrol-e-ci` 的 `scripts/` 与 `i0-verify-entry` 的 `scripts/verify.*` 文件不重名。
- `v0-05-session-bootstrap` 本地曾试合 `4a61c4c`（1716 passed）后按主进程「暂缓」指令 `reset --hard 53b5d43` 撤回（未推送）；`feat/v0-05-session-bootstrap` 分支因修复子进程 `merge main` fast-forward 现指向 `4a61c4c`（本地对象保留），待其修复完成后另行合并。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 1f5be7e71a9be1ec52517715a557d713a1a36055`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 53b5d43754561c4b5438702b663fefc77b55fdf3`。
