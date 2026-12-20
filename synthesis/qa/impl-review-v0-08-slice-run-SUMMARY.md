# V0-08 真实驱动可跑 `v0_slice` · 独立审校摘要（任务 `review-v0-08-slice-run`）

**结论：有条件通过（Conditional Pass，作为 T7 蓝本/原型），不可按现状直接合并到 main｜总评 7.8/10（分支自身 8.5 / 合并就绪 6.5）｜P0×0 / P1×5 / P2×11。** 详版 `synthesis/qa/impl-review-v0-08-slice-run.md`。

**对象**：`feat/v0-08-slice-run @ c9acc18`（worktree `game-worktrees/v0-08-slice-run`，基线 `53b5d43`；1 ahead；9 文件 +2432 −72；仅 `crates/wb_headless/**` + 报告；零新依赖；未改 `wb_sim/wb_save/wb_api` 语义）。审校时 main `4f5525d → 9933317 → ed70654`（1 ahead / 116 behind）。

**独立复核（实跑，`CARGO_TARGET_DIR=E:\rust\target-review-v008`）**
- `fmt --check` 通过；`clippy -p wb_headless --all-targets --locked -- -D warnings` 通过（exit 0）；`cargo test --release -p wb_headless --locked` 全绿（lib 70 / cli 33 / full_stack 16+2 ignored / real_scenario 4 / sim_driver 6 / v0_scenarios 12 / doctest 1，与报告一致）。
- `wb_headless scenario v0_slice --seed 3271 --size 1024 --driver sim --json` → **15 PASS / 0 FAIL / 4 PENDING**，exit 0；`hash=0x12904c659626b525`、`world_hash=25b52696…c1fb45`、存档 **4,829,437 B**（`WBSV`）、trace 28 事件、`commands_applied=6`、`population=0`、`due_systems=13733`、`budget 62/512`——与报告逐项一致。
- `first-minute` → **11 / 0 / 2**，`hash=0xff53173b965fb0d0`、`world_hash=d0b05f96…09dc56`、存档 1,347,024 B；`wb_scenario_check --driver sim` 同结果（`driver=real`）；toy 干跑回归 `v0_slice` 5/0/14 一致。
- 耗时受主机高负载影响约 3×（v0_slice gen 1916ms vs 655ms、loop 98.8s vs 28.8s、total 183.9s vs 60.2s；p50 63.9µs vs 40.7µs），结果/哈希/字节数不变（报告已注明 host 波动）。
- 断言真执行：真实 `SimSession` 生成/推进、6 条 `PowerUsed` + 越界 `PowerRefused(OutOfBounds)`、真实存档写读、DA-06 存读续跑 vs 连续跑 32B `world_hash` 逐字节一致（`save_load.equal=true`）、双实例逐 tick `state_hash`/事件/指标/检查点一致、`file_exists` 两阶段写出后实查；**无打桩/软通过**。4 PENDING（`bootstrap_population`、`births_observed`、`deaths_observed`、`powers_used`）+ 1 截图 pending 行与报告一致、原因如实（缺 `bootstrap`/`content`，`REAL_CAPABILITIES` 只声明 5 项）。

**试合 main（临时 detached worktree，已清理）**
- 冲突仅 **2 文件 9 hunk**（`cli.rs`×1 imports、`real_driver.rs`×8）；`lib.rs`/`scenario_runner.rs`/`wb_scenario_check.rs`/`tests/v0_scenarios.rs` 自动合并，新文件直接加入。
- 机械解冲突（保留 main `cached_hash` + 分支 `cached_world_hash`、`ScenarioCommand`、去 cli 未用 `RealDriver` 导入、`from_parts` 补 `cached_hash`）+ 8 处 `Command→ScenarioCommand` 后：`cargo check -p wb_headless --all-targets --locked` 通过（仅 `commands_total` dead_code warning → clippy -D warnings 会挂）；并入 `main@ed70654` 后 **real_scenario 4/4、sim_driver 8/8、v0_scenarios 12/12 全过**。
- 插曲：`main@9933317` 自身 `state_payload_meta` 偏移 bug 导致存读失败，已被 `ed70654` 修复，与本分支无关。

**主要问题**
- **P1**：① 不可直接合（116 behind，9 冲突 + 8 处重命名 + dead field）；② `wb_headless scenario` 缺 `--strict`（T7 验收要求 `--strict` exit 0，当前未知选项 exit 1；`RealRunSpec.strict_pending` 恒 false）；③ `dual_run_eq` 逐 tick 全量 `compute_world_hash`（57–99s），T7 须改逐 tick 轻量 + 检查点全量；④ T7 须接 `GameSession`/`SimSessionDriver`/`Bootstrap`/`Spawn`/content/chronicle 才能把 4+2 PENDING 转 PASS（目标 19/19、13/13）；⑤ `PowerId` 仍用 FNV，main 已有 `builtin_id`/PowerRegistry 且 `v0_slice.ron` 改 `lightning_storm`，T6 接 `PowerRuntime` 后会失配。
- **P2**：CLI `--driver sim` 校验失败 `--json` stdout 空且 stderr 误导（实测复现）；`--dual` 无 `dual_run_eq` 断言时分歧不 fail；Load 未校验恢复 tick==当前 step；`session_mut` 未失效 `cached_world_hash`；`world_hash_count` 公式自指；`commands_total` 死字段；测试缺 DA-06/dual 负例与 `--strict`/Load 错位；`total_ms` 不含最终写出/占位指标；报告依赖表过期（V0-01/03/04/05/06/17 已合 main）与笔误；`save_file_written` 旧档残留风险；`wb_scenario_check --driver sim` command_line 写 `real`。

**建议（请主进程裁决/派发）**
① 不合独立态；按 `V0_INTEGRATION_WIRING_PLAN.md` T7 在最新 main rebase（机械解法见详版 §5.1），补 `--strict`、删 `commands_total`、改 dual 对照策略、PowerId 换 `builtin_id`、接 `GameSession`/Bootstrap/content/chronicle，复跑并更新报告后再合并复审。② 报告中的 hash/耗时/存档字节需在 rebase 后按新 main 重测。

**证据**：`synthesis/qa/impl-review-v0-08-slice-run.md` §0–§8、本摘要；分支 `c9acc18`、main `9933317`/`ed70654`；日志与产物 `E:/rust/target-review-v008/{test-release.log,clippy.log,merge-check*.log,merge-test2.log,out-review/}`；临时 detached worktree `_review-v008-merge` 已清理。
**影响范围**：仅新增 `synthesis/qa/impl-review-v0-08-slice-run.md`、`-SUMMARY.md` 并追加 INBOX 1 条；未改 game 仓/worktree/分支/main 任何跟踪文件，未合并、未推送、未访问 `repos/`。
