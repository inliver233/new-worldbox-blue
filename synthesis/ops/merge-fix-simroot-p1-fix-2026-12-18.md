# 合并报告 · `fix/simroot-p1-fix`（simroot P1×3 r2 修复）

- 日期：2026-12-18（merge runner）
- 分支：`fix/simroot-p1-fix` @ `4eeaf00`（worktree `../game-worktrees/simroot-p1-fix`）
- 合并提交：**`49924ed97e6e24e65626069b9995418f6e8e57fd`**（`--no-ff`，1 处冲突解决）
- 前一个 main：`d12b3fd`（`impl-v0-T1-seg-encoding-v1`）
- tag：`impl-fix-simroot-p1-fix-v1` → `49924ed`

## 1. 合并顺序与冲突解决

- 首次在 `86c07c4` 上试合通过全部门禁（2156 passed），但主进程随后要求 `v0-T1-seg-encoding` 排在 `simroot-p1-fix` 之前；因未推送，`git reset --hard 86c07c4` 撤回后先合 T1（`cc376d6` + doc fix `d12b3fd`），再重做本合并。
- 冲突：`crates/wb_headless/src/real_driver.rs`（测试 `real_driver_maps_power_command_to_world_change`，8 行块）。
  - HEAD：`let sim = d.session().unwrap(); let before = sim.snapshot_state_hash().world_hash; let _ = before; let cmds = vec![ScenarioCommand::new(`（main 类型统一后的规范名）。
  - 分支：死代码 `before` 行删除 + 旧名 `Command::new(`。
  - 解决：取分支的清理（删除无用 `before` 行），并把命令构造名统一为 main 规范名 **`ScenarioCommand::new(`**（`scenario_file` 仍保留 `pub use ScenarioCommand as Command` 兼容别名，二者等价；语义无变化）。

## 2. 门禁（G1–G10，T1 之上重跑）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：74 bins，**2172 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0**（0 warning） |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

较 T1 合并前（2148 passed / 73 bins）→ 2172 passed / 74 bins（+24 passed，+1 bin）；无既有回归。

## 3. 推送与 tag（U35/D35）

- `cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`d12b3fd..49924ed  HEAD -> main`、`* [new tag] impl-fix-simroot-p1-fix-v1 -> impl-fix-simroot-p1-fix-v1`、`[push-game] 49924ed -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `49924ed97e6e24e65626069b9995418f6e8e57fd` ✓；tag ✓。

## 4. 清理

- `git worktree remove ../game-worktrees/simroot-p1-fix` ✓；`git branch -d fix/simroot-p1-fix` ✓（was `4eeaf00`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 49924ed97e6e24e65626069b9995418f6e8e57fd`。
- 本地历史锚点：`git -C game reset --hard d12b3fdd9388747804e027815cf8a106712dd436`。
