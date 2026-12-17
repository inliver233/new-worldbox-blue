# 合并报告 · `fix/patrol-e-r2`（巡检 E 线 r2 修复）

- 日期：2026-12-18（merge runner）
- 分支：`fix/patrol-e-r2` @ `7b1268b`（worktree `../game-worktrees/fix-patrol-e-r2`）
- 合并提交：**`63623390`**（`--no-ff`，`crates/wb_world/src/lib.rs` 1 处冲突并集解决）
- 后续修复提交：**`86c07c4f8e670624dd44a3c27d54c9ef8bb60f4c`**（`docs(rustdoc): fix stale intra-doc links...`；修复 main 既有 rustdoc 债务以恢复 G8）
- 最终 main：**`86c07c4f8e670624dd44a3c27d54c9ef8bb60f4c`**
- 前一个 main：`b364a6e`（`impl-fix-content-alignment-fix-v1`）
- tag：`impl-fix-patrol-e-r2-v1` → `86c07c4`

## 1. 冲突解决

`crates/wb_world/src/lib.rs`（模块表文档行）：
- HEAD 已含 `eco`（含 `block_slices` 说明）、`ecol`、`elem` 三行；分支基于旧 main 只有 `eco` 简版 + `elem`。
- 按 runbook §4「文档两节并集保留 / 以 main 为准」取 HEAD 侧完整行（含 `ecol` 与 `aux` 说明），无代码语义改动。
- 其余自动合并干净。

## 2. 门禁（G1–G10，主进程指定复跑）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（0 warning） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：71 bins，**2132 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16 heavy） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 首次 **exit 101**（main 既有债务，见 §2.1）→ 4 处 doc-link 修复后 **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |
| G10 | 参考项目仓 verify_all（如改 docs 仓） | 报告写入 `synthesis/ops/`；state-steward 负责 docs 推送（本步未改 game 仓以外代码） |

### 2.1 G8 既有债务修复（`86c07c4`）

合并后首次 G8 失败并非本合并引入（`git diff b364a6e..6362339` 仅触及 `wb_world/src/lib.rs` 一行文档，而报错来自 ecol/powers 既有文档链接）：

1. `crates/wb_world/src/ecol/evo.rs`：`[`TraitSet::mutate`]`/`[`TraitSet::apply`]` 为不可解析链接 → 改普通反引号代码。
2. `crates/wb_world/src/lib.rs`：`[`step`]` 与模块 `step` 同名歧义 → 改 `step` 普通反引号。
3. `crates/wb_sim/src/powers/mod.rs`：`[`shape`]` 指向私有模块 → 改 `shape`。
4. `crates/wb_sim/src/powers/runtime.rs`：`[`PowerRuntime::gate_check`]`/`[`limit_check`]` 指向私有方法 → 改普通反引号。

仅注释文字 4 行（+4/-4），`cargo fmt --check` exit 0，G8 exit 0；其余门禁不受影响（注释无编译产物差异）。

## 3. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`b364a6e..86c07c4  HEAD -> main`、`* [new tag] impl-fix-patrol-e-r2-v1 -> impl-fix-patrol-e-r2-v1`、`[push-game] 86c07c4 -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `86c07c4f8e670624dd44a3c27d54c9ef8bb60f4c` ✓；tag `impl-fix-patrol-e-r2-v1` → `86c07c4` ✓。

## 4. 清理

- `git worktree remove ../game-worktrees/fix-patrol-e-r2` ✓；`git branch -d fix/patrol-e-r2` ✓（was `7b1268b`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 86c07c4f8e670624dd44a3c27d54c9ef8bb60f4c`（或先 revert doc-fix 再 revert merge）。
- 本地历史锚点：`git -C game reset --hard b364a6eebb69b117a286b14e3b9474d48110d9e8`。
