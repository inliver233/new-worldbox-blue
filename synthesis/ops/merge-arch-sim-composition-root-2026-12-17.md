# 合并报告：feat/arch-sim-composition-root → main（2026-12-17）

- 指令来源：主进程 SendMessage（`arch-sim-composition-root` @ `050fb27`；`wb_api` 新增 `sim` 模块（`SimDriver`/`SimParams`/`StepReport`/`TraceEvent` 上移）；`wb_sim` 新增 `session/{host,tick,systems,view_source,save}.rs` 并导出 `SimSession`/`Simulation` 别名；`wb_headless` 增 `RealDriver`/`sim_save`/`--driver sim|real`；7 trait 实现；新增 35 测试；可合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `3d59423e46b6879af6e0b86d5f95b368a6aa0ab6`（`3d59423`，merge feat/v0-slice-scenarios） |
| 分支 commit（feat/arch-sim-composition-root） | `050fb27`（`feat(arch): wb_sim::Simulation composition root implementing wb_api traits + shared SimDriver in wb_api + tests`） |
| 合并提交（merge commit，--no-ff） | `53b5d43754561c4b5438702b663fefc77b55fdf3`（`53b5d43`） |
| 合并后本地 main | `53b5d43754561c4b5438702b663fefc77b55fdf3`（`53b5d43`） |
| 远端 main（`git ls-remote` 核对） | `53b5d43754561c4b5438702b663fefc77b55fdf3` ✓ 一致 |
| tag | `impl-arch-sim-composition-root-v1` → `53b5d43`（轻量 tag，已推送） |

合并提交信息：`merge(arch): wb_sim::Simulation composition root implementing wb_api traits + shared SimDriver in wb_api + tests (feat/arch-sim-composition-root)`

## 2. 预检与冲突解决（3 处，全部并集）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/arch-sim-composition-root` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `050fb27`（基线 `6164961`） |
| 主进程批准 | ✓ SendMessage 明文（合并树预览显示 3 处冲突，均按并集解决） |

冲突文件与解决（均按 runbook §4 取并集，未删任一侧）：

1. **`crates/wb_headless/src/cli.rs`**
   - imports：保留 main 的 `use crate::gen_progress::{GenProgressArgs, parse_gen_progress_args, run_gen_progress_command};`（来自 m1-gen-spinup-preview）+ 分支的 `use crate::real_driver::RealDriver;`。
   - `List` 输出：`subcommands` 合并为 `scenario, bench, gen-progress, list, version, help`（含 `gen-progress`）；`drivers` 用分支更新文案 `toy (deterministic fixture), sim/real (wb_sim::session::SimSession via RealDriver)`。
2. **`crates/wb_headless/src/lib.rs`**
   - 模块：`pub mod scenario_runner;`（v0-slice-scenarios）与 `pub mod sim_save;`（本分支）并存。
   - re-export：`pub use driver::{SimDriver, SimParams, StepReport, TraceEvent, TraceEventJson};`（并集，含分支新增 `TraceEventJson`）+ 保留 `pub use gen_progress::{GEN_PROGRESS_SCHEMA, GenProgressArgs, VerifyInfo, build_report_json, parse_gen_progress_args, run_gen_progress_command};`。
3. **`crates/wb_sim/src/lib.rs`**
   - 导出末尾：保留 `pub use wx::{…}`（i6-wx）与 `use wb_core as _;`，采用分支新注释「保留对尚未实际使用的依赖 crate 的编译边」，后接 `use wb_data as _; use wb_path as _;`。
- 其余自动合并：`wb_sim/src/session/mod.rs`（新 `session` 模块）、`wb_sim/src/command.rs`、`wb_headless/src/runner.rs`、`wb_headless/src/driver.rs`、`wb_api/src/sim.rs`（新增）等。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 8.56s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：56 个测试二进制合计 **1699 passed / 0 failed / 10 ignored** |

- 较合并前（1664 passed / 10 ignored）新增 **35 passed**，与指令「新增 35 测试」一致；无既有回归。
- 变更统计：20 files / +4988 −179：`wb_api/src/sim.rs`（285）、`wb_sim/src/session/{mod,host,tick,systems,view_source,save}.rs`、`wb_sim/tests/session_root.rs`（692）、`wb_headless/src/{real_driver.rs(467),sim_save.rs,cli.rs,lib.rs,driver.rs,runner.rs,toy.rs}`、`wb_headless/tests/sim_driver.rs`（281）、`wb_sim/src/{command.rs,lib.rs}`、`docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`3d59423..53b5d43  HEAD -> main`、`* [new tag]  impl-arch-sim-composition-root-v1 -> impl-arch-sim-composition-root-v1`、`[push-game] 53b5d43 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `53b5d43754561c4b5438702b663fefc77b55fdf3` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/arch-sim-composition-root` ✓；`git branch -d feat/arch-sim-composition-root` ✓（was 050fb27）；`git worktree prune` ✓。

## 6. 合并后待办（分支报告）

- 待：V0-01 `GameSession` 适配、V0-03 真实分段存档（当前确定性回放型）、EntityExtView/完整神力。
- 下一位 `v0-05-session-bootstrap` 与 `wb_sim::session/mod.rs` 为 add/add 冲突，按并集（bootstrap 子模块 + host/tick/systems/view_source/save）解决。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 53b5d43754561c4b5438702b663fefc77b55fdf3`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 3d59423e46b6879af6e0b86d5f95b368a6aa0ab6`。
