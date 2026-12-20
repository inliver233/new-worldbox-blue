# 合并报告 · `fix/patrol-d-r2`（巡检 D 线 r2 稳定性修复）

- 日期：2026-12-18（merge runner）
- 分支：`fix/patrol-d-r2` @ `2e41d23`（worktree `../game-worktrees/fix-patrol-d-r2`）
- 合并提交：**`9933317a3736fe4c28e0b92ebab8ce95c5292193`**（`--no-ff`，3 文件 import/const 并集冲突）
- 后续合并适配提交：**`ed70654ac90e3630f26f89b9a97d4230af60afb9`**（`fix(sim): state_payload_meta reads v2 payload layout + tests offsets; private doc link`）
- 最终 main：**`ed70654ac90e3630f26f89b9a97d4230af60afb9`**
- 前一个 main：`4f5525d`（`impl-arch-p0-passgrid-merge-v1`）
- tag：`impl-fix-patrol-d-r2-v1` → `ed70654`

## 1. 冲突解决（并集）

| 文件 | 冲突 | 解决 |
|---|---|---|
| `crates/wb_sim/src/session/host.rs` | 常量/重导出块（26 行×2 处） | 并集：保留 `WHEEL_KIND_AUTO_SAVE` 重导出 + `NOTICE_AUTO_SAVE`，并入 `MAX_THINK_PERIOD`/`MAX_BUDGET_UNITS`/`MAX_AI_BUDGET_UNITS`/`MAX_RESTORE_TICKS`；`restore_from_bytes` 文档两段并集 |
| `crates/wb_sim/src/session/mod.rs` | `pub use` 块（15 行） | 并集：保留 `NOTICE_AUTO_SAVE`、`SimSessionDriver`、`StatePayloadMeta`/`state_payload_meta`，并入 4 个 `MAX_*` 常量 |
| `crates/wb_sim/tests/session_root.rs` | `use` 块（9 行） | 并集两侧导入名单 |

## 2. 语义合并适配（合并后门禁暴露 = 主进程已知「r2 需合并自测」类问题）

分支基于旧 main（v0-05/simroot 之前的载荷布局），其新增 `state_payload_meta`、新测试与 `sim_save` 测试按旧 WSIM 头偏移（`target_tick` 37..45、`log_len` 93..97）；main 现状 `encode_state_payload`/`decode_state_payload` 为 v2 布局（builtin 后插入 `mode(u8)+content_hash(32)`，`expected_world_hash` 前插入 `view_seq/speed/paused/step_pending`）。合并后 9 项失败：

- `wb_headless --lib` 2 项（`target_tick mismatch` / `command log length` 断言）、`wb_headless --test sim_driver` 4 项（`load session: Sim(Decode("target_tick exceeds MAX_RESTORE_TICKS"))`）、`wb_sim --test session_root` 3 项（`decode_state_payload_small_payload_with_huge_log_len_is_rejected`、`restore_rejects_target_tick_over_max_immediately`、`state_payload_meta_matches_saved_tick_and_log_len`）；另有 G8 rustdoc 1 项（`RuleIndex::empty` 私有链接）。
- 修复（`ed70654`）：
  - `crates/wb_sim/src/session/save.rs` `state_payload_meta` 按当前 v2 布局解析并校验 `mode<=2`（读 `mode`、`content_hash`、`target_tick`、`epoch`、`next_auto_seq`、`view_seq`、`speed`、`paused`、`step_pending`、`expected_world_hash`、`log_len`），`target_tick>MAX_RESTORE_TICKS` 与 `log_len>MAX_LOG_LEN` 立即拒绝（防畸形载荷挂起的原意保持）。
  - `crates/wb_sim/tests/session_root.rs`：新测试偏移更新为 `target_tick 70..78`、`log_len 140..144`。
  - `crates/wb_headless/src/sim_save.rs` 单测 `log_len` 偏移改 `140..144`。
  - `crates/wb_sim/src/ai/rules.rs:2006` 文档链接 `[`RuleIndex::empty`]` → 普通反引号。
- 与 main 既有测试互证：`session_root` 47 passed、`wb_headless --lib` 88 passed、`sim_driver` 8 passed。

## 3. 门禁（G1–G10，最终态 `ed70654`）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：75 bins，**2219 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

较合并前（2203 passed / 74 bins）→ 2219 passed / 75 bins（+16 passed，+1 bin）。

## 4. 推送与 tag（U35/D35）

- `cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`4f5525d..ed70654  HEAD -> main`、`* [new tag] impl-fix-patrol-d-r2-v1 -> impl-fix-patrol-d-r2-v1`、`[push-game] ed70654 -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `ed70654ac90e3630f26f89b9a97d4230af60afb9` ✓；tag ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/fix-patrol-d-r2` ✓；`git branch -d fix/patrol-d-r2` ✓（was `2e41d23`）；`git worktree prune` ✓。

## 6. 回滚

- 已推送回退：`git -C game revert -m 1 ed70654ac90e3630f26f89b9a97d4230af60afb9`（或先 revert 适配提交）。
- 本地历史锚点：`git -C game reset --hard 4f5525d9ab2fe4606d18f478200a7f8844d07295`。
