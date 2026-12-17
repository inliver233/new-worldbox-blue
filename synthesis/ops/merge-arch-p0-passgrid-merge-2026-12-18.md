# 合并报告 · `arch-p0-passgrid-merge`（passgrid 收尾：Layer/Cell/FieldLayer/TimeConsts 统一）

- 日期：2026-12-18（merge runner）
- 分支：`feat/arch-p0-passgrid-merge` @ `e8deb24`（worktree `../game-worktrees/arch-p0-passgrid-merge`）
- 合并提交：**`78c5320dfcafd8026fa604c4909d314babb46998`**（`--no-ff`，1 处 6 行冲突）
- 后续修复：**`4f5525d9ab2fe4606d18f478200a7f8844d07295`**（移除未用导入 `wb_sim::phase::DAY_TICKS` 以过 clippy）
- 最终 main：**`4f5525d9ab2fe4606d18f478200a7f8844d07295`**
- 前一个 main：`a4a75f9`（`impl-v0-12-hud-panels-v1`）
- tag：`impl-arch-p0-passgrid-merge-v1` → `4f5525d`

## 1. 冲突解决

`crates/wb_app/src/session/mod.rs`（`use` 段，6 行）：
- HEAD（v0-12 之后）：`use wb_sim::life::{LifeConfig, LifeEventKind, LifeState, PersonSpec, Sex, Where, tick_life}; use wb_sim::phase::DAY_TICKS;`
- 分支：`use wb_sim::life::{LifeConfig, LifeState, PersonSpec, Sex, Where, tick_life};`
- 并集取 HEAD（含 `LifeEventKind` 与 `DAY_TICKS`）。但合并后 `DAY_TICKS` 在该文件已无使用（文件改用 `wb_core::TimeConsts::DAY_TICKS`）→ clippy `unused_imports` 失败 → `4f5525d` 删除该 import（保留 `LifeEventKind`）。

## 2. 门禁（G1–G10，最终态 `4f5525d`）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（首次 101 未用 import，修复后 0） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：74 bins，**2203 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

较合并前（2199 passed / 74 bins）→ 2203 passed / 74 bins（+4 passed）。

## 3. 推送与 tag（U35/D35）

- `cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`a4a75f9..4f5525d  HEAD -> main`、`* [new tag] impl-arch-p0-passgrid-merge-v1 -> impl-arch-p0-passgrid-merge-v1`、`[push-game] 4f5525d -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `4f5525d9ab2fe4606d18f478200a7f8844d07295` ✓；tag ✓。

## 4. 清理

- `git worktree remove ../game-worktrees/arch-p0-passgrid-merge` ✓；`git branch -d feat/arch-p0-passgrid-merge` ✓（was `e8deb24`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 4f5525d9ab2fe4606d18f478200a7f8844d07295`（或先 revert `4f5525d`）。
- 本地历史锚点：`git -C game reset --hard a4a75f925f9353271f02f2eef76ebf40c4c8b879`。
