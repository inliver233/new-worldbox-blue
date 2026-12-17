# 合并报告 · `v0-12-hud-panels`（V0-12 HUD/工具栏/观察器/编年史/存读档面板）

- 日期：2026-12-18（merge runner）
- 分支：`feat/v0-12-hud-panels` @ `26bab85`（worktree `../game-worktrees/v0-12-hud-panels`）
- 合并提交：**`112b557c333cdcf93d96d9c3b2b5089a2122ab4f`**（`--no-ff`，0 文本冲突）
- 后续测试互操作修复：**`feae086`**（串行化 + 还原全局语言）、**`a4a75f925f9353271f02f2eef76ebf40c4c8b879`**（`cfg(test)` 下 `CURRENT_LANG` 改 TLS）
- 最终 main：**`a4a75f925f9353271f02f2eef76ebf40c4c8b879`**
- 前一个 main：`49924ed`（`impl-fix-simroot-p1-fix-v1`）
- tag：`impl-v0-12-hud-panels-v1` → `a4a75f9`

## 1. 合并

- `git merge --no-ff feat/v0-12-hud-panels`：ort 自动合并，**0 冲突**（36 files changed, +6932/-412；含 `tests/screenshots/v0_12_01..07_*.png`、`v0_12_hud_metrics.json`、`docs/V0_12_HUD_PANELS_REPORT.md`）。

## 2. 语义合并问题与修复（合并后门禁暴露）

合并后 `cargo test --workspace --locked` 在 `wb_app` lib 测试出现**并行测试竞态**（非本分支独立存在；合并后 main 已含 `assets/fonts`，`cjk_font_available()` 由 false 变 true 暴露）：

- 现象：`state::tests::t0_state_machine_continue_disabled_without_save_and_quit` 断言 `"NO SAVE FOUND"` 却得到 `"未找到存档"`；第二次重跑另一测试 `t0_state_new_world_seed_input_and_validation` 同因失败（`wb_app/src/state.rs:1069`）。
- 根因：`t0_lang_toggle_respects_font_assets_and_l_key_is_inert` 在有字体资产时按 `L` → `toggle_lang()` 写全局 `CURRENT_LANG=Zh` 且末尾未还原；`ui::i18n::tests` 中 `try_set_lang(Zh)` 也临时改全局。`cargo test` 线程并行时其他断言英文文案的测试读到 Zh。
- 修复 1（`feae086`）：`state.rs` 语言切换/断言测试加 `ui::i18n::LANG_TEST_LOCK` 串行，切换测试结束 `set_lang(Lang::En)` 还原（并补断言有字体资产时按 L 后 `st.lang == Zh` 再 toggle 还原）。重跑仍偶发另一测试被 `try_set_lang(Zh)` 窗口命中。
- 修复 2（`a4a75f9`，根治）：`crates/wb_app/src/ui/i18n.rs` 中 `CURRENT_LANG` 生产保持 `AtomicU8` 全局；**`cfg(test)` 下改为 `thread_local! Cell<u8>`**，`current_lang()`/`set_lang()` 按 cfg 分支；单测线程互不污染（集成测试仍用全局原子，行为不变）。
- 验证：`cargo test -p wb_app --lib --locked` 连续 3 次 74 passed / 0 failed。

## 3. 门禁（G1–G10，最终态 `a4a75f9`）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：74 bins，**2199 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

较合并前（2172 passed / 74 bins）→ 2199 passed / 74 bins（+27 passed）。

## 4. 推送与 tag（U35/D35）

- `cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`49924ed..a4a75f9  HEAD -> main`、`* [new tag] impl-v0-12-hud-panels-v1 -> impl-v0-12-hud-panels-v1`、`[push-game] a4a75f9 -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `a4a75f925f9353271f02f2eef76ebf40c4c8b879` ✓；tag ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/v0-12-hud-panels` ✓；`git branch -d feat/v0-12-hud-panels` ✓（was `26bab85`）；`git worktree prune` ✓。

## 6. 回滚

- 已推送回退：`git -C game revert -m 1 a4a75f925f9353271f02f2eef76ebf40c4c8b879`（或依次 revert `a4a75f9`/`feae086`/merge）。
- 本地历史锚点：`git -C game reset --hard 49924ed97e6e24e65626069b9995418f6e8e57fd`。
