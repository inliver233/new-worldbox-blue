# 合并报告：feat/v0-01-wbapi-contracts → main（2026-12-18）

- 指令来源：主进程 SendMessage（`v0-01-wbapi-contracts` 修复完成、可合并：分支 `feat/v0-01-wbapi-contracts` @ `03a2593`，修复 `b205c9e` + 合并 main `53b5d43`；**必须最先合**；v0-17/v0-03/v0-04 依赖它）。随后主进程修正口径：**PowerHandler 最终口径以 main `b0eeaf6` 现状为准（只读 `preview`+`resolve`，无 `apply`；执行在 `wb_sim` 的 `PowerHost::apply_power`/`PowerRuntime`）**；`i6-powers-fix` 将按此适配后另合。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `1f5be7e71a9be1ec52517715a557d713a1a36055`（`1f5be7e`，merge fix/patrol-e-ci） |
| 分支 commit（feat/v0-01-wbapi-contracts） | `03a2593`（`merge main into feat/v0-01-wbapi-contracts: union wb_api lib (save/session/sim), make arch-sim PowerHandler read-only (PowerHost::apply_power), keep main WBH2 goldens + V0-01 fixes docs`；含修复 `b205c9e`） |
| 合并提交（merge commit，--no-ff） | `b0eeaf6c7cce414b56144e78daf11d4bfc145876`（`b0eeaf6`） |
| 合并后本地 main | `b0eeaf6c7cce414b56144e78daf11d4bfc145876`（`b0eeaf6`） |
| 远端 main（`git ls-remote` 核对） | `b0eeaf6c7cce414b56144e78daf11d4bfc145876` ✓ 一致 |
| tag | `impl-v0-01-wbapi-contracts-v1` → `b0eeaf6`（轻量 tag，已推送） |

合并提交信息：`merge(v0): V0-01 wb_api contract increment (GameSession/TickReport/SessionEvent, ChronicleView, ContentSource/Bundle, SaveCodec ports, EntityExtView, tables/resolve_name) + review fixes (feat/v0-01-wbapi-contracts)`

## 2. 前置事件（`96a9a4a` i6-powers 试合失败 → reset，未推送）

- 在 v0-01 到达前，曾按队列把 `feat/i6-powers-handlers`（`b65b427`）合到 `1f5be7e` 上得本地 `96a9a4a`：**编译失败**（`wb_sim/src/session/host.rs` 6 errors：旧 `PowerHandler` 三方法签名/`Resolution`/`PowerEffects`/`PowerPreview` 字段 + `SimSession` 非 `Send+Sync`），因 `i6-powers-handlers` 的 `wb_api::PowerHandler` 生产版（含 `apply(&mut dyn PowerHost)`）与 arch-sim 最小 `PowerHandler` 语义重叠。按主进程「v0-01 必须最先合」与「冲突无法自动解决则停并回报」，**未推送**；`git reset --hard 1f5be7e` 撤回该试合（未推送，分支 `feat/i6-powers-handlers` 保留），等主进程通知的 `i6-powers-fix` 按 main 口径（只读 `preview`+`resolve`、执行走 `PowerHost::apply_power`/`PowerRuntime`）适配后再合。

## 3. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/v0-01-wbapi-contracts` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `03a2593` |
| 审校/修复结论 | 修复 `b205c9e`（P1×4 全修、P2 12+3）+ `03a2593`（merge main：`wb_api/src/lib.rs` 并集、`SimSession` PowerHandler 改只读 + `PowerHost::apply_power`、保留 main WBH2 金值）；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main(1f5be7e) feat/v0-01-wbapi-contracts` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文（修正口径：main `b0eeaf6` 现状即最终形态） |

- `git merge --no-ff feat/v0-01-wbapi-contracts`：**ort 自动合并成功，零冲突**。
- 变更统计：20 files / +3998 −70：`wb_api/src/{session,chronicle,save,content,view,command,power,lib}.rs` + `tests/{contract_ports,size_report}.rs`、`wb_save/src/world_hash.rs`（`compose_world_hash` 单源）、`wb_world/src/hash/{mod,world,tests}.rs` + `lib.rs`、`wb_sim/src/session/{host,mod,tick}.rs` + `tests/session_root.rs`、`docs/V0_01_WBAPI_CONTRACTS_REPORT.md`。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 14.50s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：58 个测试二进制合计 **1725 passed / 0 failed / 12 ignored** |

- 指令预期 1723 passed / 10 ignored（基于 `53b5d43`）；本 main 基线还含 patrol-e-ci（+2 ignored 等），实测 1725/0/12，无失败、无回归。
- `wb_api` 新增 `contract_ports` / `size_report` 测试通过；`full_stack` 金值保持 WBH2。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`1f5be7e..b0eeaf6  HEAD -> main`、`* [new tag]  impl-v0-01-wbapi-contracts-v1 -> impl-v0-01-wbapi-contracts-v1`、`[push-game] b0eeaf6 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `b0eeaf6c7cce414b56144e78daf11d4bfc145876` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/v0-01-wbapi-contracts` ✓；`git branch -d feat/v0-01-wbapi-contracts` ✓（was 03a2593）；`git worktree prune` ✓。

## 7. 合并后注意

- **PowerHandler 契约（最终口径）**：`wb_api::PowerHandler` = 只读 `preview` + `resolve`（无 `apply`）；执行由 `wb_sim` `PowerHost::apply_power` / `PowerRuntime` 负责（同一解析核，preview=resolve=apply 同源）。`i6-powers-fix` 按此适配（去 handler 上 apply，保留 12 handler/registry/cooldown 等指向 `PowerHost::apply_power`）后再合。
- 下游 `v0-17-chronicle-feed`、`v0-03-save-roundtrip`、`v0-04-content-bundle` 基于旧 `45353a2`，合并时按主进程指示做最小适配（新字段默认/真实值、勿覆盖新默认方法；>30 行或语义不明则停并回报）。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 b0eeaf6c7cce414b56144e78daf11d4bfc145876`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 1f5be7e71a9be1ec52517715a557d713a1a36055`。
