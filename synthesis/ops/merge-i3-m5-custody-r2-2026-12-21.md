# 合并报告 · `feat/i3-m5-custody-r2`（i3-m5 custody/jobs/build 合 main；P1-6 + P2-15 修复）

- 日期：2026-12-21（train-driver-wave4）
- 分支：`feat/i3-m5-custody-r2` @ `269030836e35e14c810eb27f5c2bca9fd20aba4a`（自 `feat/i3-m5-custody-jobs-build @35cec72` 切出：`910447e` 4 docs LF 归一 → `1e5653a` 合 main `6ce60fb` → `84132e7` P1-6 → `7653786` P2-15 → `42937f3`/`9a1b052` 文档 → `4bc5124` 再合 main `790bd4c` → `2690308` 文档同步；22 文件 +13194 −1）
- 合并提交：**`1f0f62dbb3f45cd8cfcc4ace36689f35c9ecb720`**（`--no-ff`，零冲突；分支已含 `790bd4c` 为祖先）
- 前一个 main：`790bd4c`（`impl-robustness-port-v1`）
- tag：`impl-i3-m5-custody-r2-v1` → `1f0f62d`
- 依据：`tmp/recovery/CUSTODY-r2.md`；审校 `impl-review-i3-m5-custody-recheck-2026-12-21-SUMMARY.md`（8.1/10 修后可合，P0×0 / P1×1 新 P1-6 / P2×6）

## 1. 内容（审校 P1-6 及同批修复）

- **P1-6 阶段运料单（Haul）取消/失败/等待超时后工地永久停滞 + 工人空转**（`crates/wb_sim/src/custody/sim.rs`）：
  - `finish_job_cancelled`：Haul 失败且工地仍在 `job.build_stage` → `reset_stage_jobs(site, tick)` 并返回，不进入 Build 补发。
  - `reset_stage_jobs`：`hauls_posted/builds_posted=false`、清 `stage_hauls/stage_builds`，取消同阶段在途 Haul/Build 单；下一 `SETTLEMENT` 周期 `post_stage_jobs` 整体重发。
  - `post_stage_jobs`：运料需求按「阶段需求 − `custody.held(Location::Site(site_id), kind)`」只补差量；Haul 单补写 `build_stage`。
  - `ensure_stage_build_jobs`：仅 `stage_hauls` 全部 `Done`（已回收终态视为 Done）才补发；补发 Build 单带 `pre_reqs = stage_hauls` 并维护 `children`/`parent` 互链。
- **回归测试**：`t46_stage_haul_cancelled_or_failed_recovers`、`t47_stage_haul_wait_timeout_and_carry_zero_recover`、`t48_build_cancel_repair_carries_pre_reqs`、`t49_state_hash_covers_remaining_authoritative_fields`（custody 49 passed / 0 failed / 1 ignored）。
- **P2-15**：`state_hash` 覆盖 `MaterialStats` 9 表（含 imported/eaten/exported/wear）、`next_person`、`Reservation.target`+`max_claims`、`Job` 全字段、结构化 `CustodyEvent`/`JobEvent` 编码；**P2-16** 报告计数更正。
- `crates/wb_sim/src/lib.rs` 并集：保留 main 全部模块/re-export 并加 `pub mod custody` + `pub use custody::{CustodyConfig, CustodySim, CustodyTickStats, demo_world as custody_demo_world, step_custody}`。
- custody 模块仍未接线 session（`session/` 无 custody 引用）；接线另起 `i3-m5-custody-wire`。

## 2. 门禁（1f0f62d）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w4-clippy-cust.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2625 passed / 0 failed / 17 ignored**（96 suites；`tmp/recovery/train-w4-test-cust.log`；790bd4c 2576 → +49） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w4-deps-cust.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w4-unsafe-cust.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`790bd4c..1f0f62d HEAD -> main`、`[new tag] impl-i3-m5-custody-r2-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `1f0f62dbb3f45cd8cfcc4ace36689f35c9ecb720` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/i3-m5-custody-r2` 已 `remove --force`（干净）；分支 `feat/i3-m5-custody-r2` 已 `branch -d`（was `2690308`）。源分支 `feat/i3-m5-custody-jobs-build @35cec72` 保留待批清理。

## 5. 遗留（追踪，不阻塞）

- P2-17 `SettlementId::NONE` 工单不进 `job_cycle`；P2-18 `free_capacity` 近似；P2-19 `try_preempt` 事后失败不回滚；P2-20 `cancel_build` 溢出半径 12 vs 6；P2-21 `custody_bench` 20×20 仍 ~1.3–1.9× 目标、需安静环境复跑。
- `i3-m5-custody-wire`：session 注册、`JOB_CLAIM` 单一派发、存档段 9/11、外部集成测试。

## 6. 回滚

- `git -C game revert -m 1 1f0f62d`；本地锚点 `790bd4c`。
