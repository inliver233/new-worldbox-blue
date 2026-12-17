# patrol-e-tests-gates-r2 摘要（E 线：测试与门禁第二轮只读巡检）

- 报告：`synthesis/qa/patrol-e-tests-gates-r2.md`（含逐条证据/命令输出/每 crate 盘点/门禁静态审查/14 项补项建议/复检指标表）。
- 快照：main 在巡检窗口内并发推进 3 次：**S1 `53b5d43`**（23:23）→ **S2 `1f5be7e`**（23:39，merge `fix/patrol-e-ci`，**最后绿色快照**）→ **S3 `96a9a4a`**（23:47，merge `feat/i6-powers-handlers`，**编译红**）。所有测试均在 `git archive` 仓库外快照上运行（`CARGO_TARGET_DIR=E:\rust\target-patrol-e2`）；未联网，Actions 在线 run 不可查。
- 结果概览：**新 P0×1 / 新 P1×6 / 新 P2×10**。首轮复核：P0×3 → 已修 1（P0-E1）/部分 1（P0-E2）/仍开 1（P0-E3）；P1×4 → 基本关闭 1（E1）/部分 1（E4）/仍开 2（E2/E3）；P2×9 → 已修 3（E2/E5/E3 批补）/部分 1（E8）/仍在 5，且 allow reason 回退 9 处。

## 首轮 P0/P1 现状（一句话）
- **P0-E1 CI dependency-gate 红：已修**。main `1f5be7e` 已合 `scripts/check_deps_gate.sh`（exit 0，1 s）+ `check_unsafe_scan.sh`（exit 0）+ ci.yml rust-cache/去 `--offline`/forbid 口径修正。在线 Actions 未验。
- **P0-E2 e2e/真实驱动：部分已补**。`RealDriver` + `--driver sim|real`（53b5d43）；`full_stack` 16+2 ignored（PipelineSim）、`sim_driver` 6、`session_root` 21（SimSession 续跑）、`v0_scenarios` 12、`gen_golden` 2+1 ignored；仍缺 CLI `replay/validate-content/gen/longrun/fault`、`bench` 仍 ToyDriver、perf harness 未合、full_stack 与 SimSession 双链路。
- **P0-E3 verify_all：仍 OPEN**。`--fast` 实跑 total 36 / PASS 25 / FAIL 0 / WARN 1 / SKIP 10 → gate PASS；SKIP 不阻断、`cargo×4` 默认 SKIP、无 game.deps/unsafe/ci_status/perf/golden 检查（HB-059/065）。
- **P1-E1 TESTING 漂移：基本关闭**（main 已 v1.2；残留 §7.1 line 273 过时句与"约 1280+"）。
- **P1-E2 perf harness：仍 OPEN**（`feat/i6-perf-regress @ 036b4bd`：15 tests/3 ignored、thresholds.json 32 指标；main 无 `docs/benchmarks/`、CI 无 perf job）。
- **P1-E3 runbook 门禁矩阵：仍 OPEN**（`game_merge_runbook.md` 无 deps/unsafe/CI/bench 要求；合并报告无 CI 状态）。
- **P1-E4 确定性/金值：部分**（gen_golden + 真实续跑已补；真实内核 1T vs 8T 仍无，线程测试仅 ToyDriver；CI 仅 ubuntu 无 L2）。

## 新 P0
1. **P0-R2-1 main `96a9a4a` 编译失败**：merge `feat/i6-powers-handlers` 后 `wb_sim` lib 6 errors——`crates/wb_sim/src/session/host.rs:1126 impl PowerHandler for SimSession`（trait 需 `Send+Sync`，`SimSession.systems: Vec<Box<dyn SimSystem>>` 非 Sync）、`:1140 Resolution`、`:1152` 与 `session/tick.rs:350 PowerEffects` 被当单元值、`:1143 apply` 签名不兼容、`:1128 PowerPreview` 缺 6 字段。`cargo test`/`clippy -D warnings` exit 101，fmt exit 0；`synthesis/ops/` 无该合并报告。属语义合并冲突（powers 改 `wb_api::power`，arch-sim 在 host.rs 实现旧 trait），合并后无人跑 cargo test/clippy。需立即 revert 或修复，并把合并后门禁写入 merge runner。

## 新 P1
1. **P1-R2-1 D44 未同步三套门禁**：`game/scripts/check_deps_gate.sh`（`A["wb_app"]` 旧 8 项）、`docs workspace/scripts/check_layering.mjs`（`ALLOWED_INTERNAL.wb_app` 缺 wb_world/data/path/headless；`FORBIDDEN_TRANSITIVE.wb_app` 禁 wb_headless）、i0 `verify.config.json` 同缺。`feat/i5-first-screen @ e41b7fb` 已加 `wb_app→wb_world/wb_sim/wb_save` → 合并即 triggering `check_deps_gate` FAIL 与 LAY-DEP-01 P0。
2. **P1-R2-2 i0-verify-entry（a4889f6）未重定基**：verify.mjs 1288 行（`--only deps` 实测 PASS 715 ms，normal 28/all 32 包、307 .rs 0 unsafe）；但重写 ci.yml 的 stage-02 只跑 `cargo test --workspace --locked`，**丢弃当前 full_stack `--ignored` 重活步骤与 nightly-ignored**；fast 模式 3 阶段自动 SKIP 仍 exit 0；docs 阶段基线 FAIL；GATE-02 两套实现（verify.mjs vs check_deps_gate.sh）漂移风险；perf-regress 探测 `scripts|tools/perf_regress.*` 识别不了 `crates/wb_headless/tests/perf_regression.rs`。
3. **P1-R2-3 perf harness 未合 main/未进 CI**（同首轮 P1-E2）。
4. **P1-R2-4 确定性余项**：真实内核 1T vs 8T 无测试；CI 无 windows/L2；CLI 5 个子命令缺失；bench ToyDriver。
5. **P1-R2-5 `cargo doc -D warnings` 失败**：`wb_core/src/sys.rs:211` 冗余显式链接（exit 101，1 error）→ `verify_all --with-cargo` 的 cargo.doc 必 FAIL。
6. **P1-R2-6 合并门禁制度未闭环**：runbook/模板缺矩阵、合并报告无 CI 状态、96a9a4a 编译红进 main。

## 关键数字（S2 `1f5be7e`，最后绿色快照）
- `cargo test --workspace --locked --no-fail-fast`：**1701 passed / 0 failed / 12 ignored**（57 result 行；增量 71 s）；fmt exit 0；clippy `-D warnings` exit 0（0 warning/0 collision）；deps/unsafe 脚本 exit 0；full_stack `--ignored` 2 passed 1.27 s（t15 1024² gen 885.8 ms/save 4.83 MB；t16 2×10k tick 785.4 ms）。
- S1 `53b5d43`：1699/0/10（132 s 含冷编译）。S3 `96a9a4a`：编译失败。
- 每 crate passed/ignored：wb_sim 393/4、wb_world 278/3、wb_render 186/1、wb_core 156/1、wb_headless 134/2、wb_save 128/1、wb_net 99/0、wb_narrative 89/0、wb_data 76/0、wb_mod 73/0、wb_path 67/0、wb_api 16/0、wb_app 6/0（+1 cfg-gated GPU screenshot）；doctest 21。
- ignored 12 条全部带 reason（13 个 `#[ignore =` 含 cfg-gated screenshot）；10 个 bench 类 ignored 无任何 CI 入口（nightly-ignored 仅 wb_world 3 条）。
- verify_all `--fast`：25 PASS / 0 FAIL / 1 WARN（arch.layering P0=0 WARN=71）/ 10 SKIP → gate PASS。check_layering：P0=0、WARN=71、unsafe=0、unwrap=10/expect=80/panic=2（含 `_tests.rs` 误计）、allow 42（**9 处新代码无 reason**）、todo 73、dupTypes 36、oversized 89、hollow 8、files 261、loc 201,273/prod 166,674。
- `verify_v0.mjs`（3,239 行+727 行自测）仅 staged 在 `game-worktrees/v0-16-verify-scaffold/scripts/`，未提交分支/main/CI。

## Top 5 立即补项
1. 恢复 main 绿色：revert/fix `96a9a4a`（host.rs/tick.rs PowerHandler 适配新 wb_api::power；新 wb_api::power 签名/PowerEffects/Resolution/PowerPreview），合并后 cargo test/clippy 通过才推；写入 merge runner 门禁（C1/C2）。
2. 同步 D44 到 `check_deps_gate.sh` / `check_layering.mjs` / `verify.config.json` 并加一致性检查（C3）；`i5-first-screen` 合并前 `check_layering --strict` P0=0。
3. 收口 `verify_all`（HB-059/065：必需 SKIP→FAIL、game.deps_gate/unsafe/ci_status/perf/golden）；修 `sys.rs:211` 后启用 cargo.doc（C4/C6）。
4. 合 `feat/i6-perf-regress @ 036b4bd` 并接 nightly perf job（先观察）；补真实内核 1T vs 8T 测试与 windows-latest 快集（C7/C8/C9）。
5. 重定基 `feat/i0-verify-entry`：ci.yml 并集（保留 rust-cache/nightly-ignored/concurrency/full_stack heavy）；GATE-02 单一来源；SKIP 语义收紧；修 9 处 allow reason 并把 GR-16/GR-44/GR-34 纳入门禁（C5/C13）。

## 复检要点（下一轮）
- main 最新 HEAD 可 `cargo test --workspace --locked --no-fail-fast` 绿且无编译错；`cargo doc -D warnings` exit 0；Actions `dependency-gate`/`test`/`nightly-ignored` 在线 success；
- `check_deps_gate.sh` 含 D44（wb_app→wb_world 等）；合并 `i5-first-screen` 后 `check_layering --strict` P0=0；
- `verify_all --with-cargo` 4/4 PASS 且必需 SKIP=0；`game.*` 检查存在；
- main 有 `docs/benchmarks/thresholds.json` + perf CI job；存在真实内核 1T vs 8T 测试与 windows job；
- `verify_v0` 入 main 并被 verify_all/CI 调用；ignored 全部带理由、bench ignored 有 nightly 入口；allow 无 reason=0。
