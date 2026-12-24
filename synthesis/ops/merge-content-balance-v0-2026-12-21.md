# 合并报告 · `fix/content-balance-v0`（火/陨石生命周期 + V0 神力效果/参数 + 测试对齐）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/content-balance-v0` @ `ecfe7ae`（16 文件 +1173 −253，含 `content/{powers,hazards,onboarding,manifest}.ron`、`powers/{handlers,registry,runtime,harness}.rs`、测试与 Agent Note）
- 合并提交：**`0292f58`**（`--no-ff`，2 文件冲突手工解）
- 前一个 main：`b6582b8`（`impl-perf-spike-v1`）
- tag：`impl-content-balance-v0-v1` → `0292f58`
- 依据：`tmp/recovery/REVIEW-fixes-a.md`（可合（带条件）8.0/10，P0=0/P1=1/P2=6）

## 1. 冲突与解

| 文件 | 解 |
|---|---|
| `crates/wb_sim/src/session/v0_save.rs` | **取 main 版**（保留 main 的 `"fauna"`/`"powers"` 解码臂：`decode_sim_systems(bytes, seed, size)`，`data.is_empty()` 校验，`PowerSystem::new(seed,size,size,…)`）；丢弃分支旧 `"powers"` 臂 |
| `crates/wb_sim/src/powers/tests.rs` | 并集：main/`hardening-r3` 的 `t0_drag_to_far_corner_resolves_bounded_and_clipped` + 分支 content-balance 测试块（文件末尾各占一端，手工闭合+拼接） |

## 2. P1-1 落改（合并时顺手）

- `crates/wb_sim/src/session/v0_save.rs` `restore_from_loaded_inner`：在规范再编码交叉校验之后，若存档地形含燃格（`state & STATE_FIRE_MASK == 1`），调用 `session.powers_state_mut().mark_fire()` 重新置位火态（`has_fire` 不入指纹/编码，不影响逐字节回放；燃烧集合由 `spread_fire` 惰性全图重建）。
- 回归测试 `crates/wb_sim/tests/save_v0_roundtrip.rs::restore_reactivates_fire_spread_when_saved_terrain_has_burning_cells`：施放 `fire` → 存档 → 恢复 → 连续跑/恢复跑各 400 tick 逐 tick（`StepOutcome`）与世界逐格一致且燃格数演化（已证伪：注释 `mark_fire()` 时该测试 FAIL，恢复即生效）。save_v0_roundtrip 13 passed。

## 3. 门禁（0292f58）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-cb.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2382 passed / 0 failed / 16 ignored**（84 suites；`tmp/recovery/train-w3-test-cb.log`；b6582b8 2373 → 2382 = +9） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-cb.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-cb.log`） |

定向：`save_v0_roundtrip` 13、`powers_session` 9、`content_alignment` 6、`wb_sim --lib powers::` 43、`wb_save` 130+1+10 全 passed。

## 4. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`b6582b8..0292f58 HEAD -> main`、`[new tag] impl-content-balance-v0-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `0292f5821180e9b5b3ca76e44ad6627965ec5a45` = tag → MATCH。

## 5. 清理

- worktree `game-worktrees/content-balance-v0` 已移除；分支 `fix/content-balance-v0` 已 `branch -d`（was `ecfe7ae`）。（该 worktree 的 `docs/V0_05_SESSION_BOOTSTRAP_REPORT.md` 未提交改动为 CRLF 行尾噪音。）

## 6. 遗留（追踪）

- P2-1 `wx::HAZARD_DEFS` Earthquake 与 `hazards.ron` 数值不一致（未消费）；P2-2 `cost_faith` 仅 Faith 模式生效；P2-3 火只点燃有燃料格；P2-5 `spread_fire` ops 未按 `cell_key` 排序（确定性仍成立）；P2-6 quake 文案/aftershock 残留，留后续。
- T6b 合入时 `v0_save.rs` `"powers"` 臂将改接 `decode_state`（WBPW），并按其 `has_fire` 编码自动携带火态。

## 7. 回滚

- `git -C game revert -m 1 0292f58`；本地锚点 `b6582b8`。
