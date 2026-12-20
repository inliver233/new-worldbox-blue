# patrol-e-tests-gates-r3 — 测试与门禁第三轮只读巡检

> 任务：`patrol-e-tests-gates-r3`（常设巡检 E 线：测试与门禁，第三轮复检 r2 问题 + 当前测试盘点 + 门禁/CI 有效性 + 缺项建议）。
> 仓库：`E:/新worldbox项目调查/game`（**只读**：未改任何文件、未 stage/commit/push、未改 `.git`；全部构建/测试在 `git archive` 导出的仓库外快照 `E:/rust/patrol-e3-out/snap/` 上执行，`CARGO_TARGET_DIR='E:\rust\target-patrol-e3'`，巡检结束已清理该 target）；文档仓 `E:/新worldbox项目调查/参考项目`（仅新增本报告、`-SUMMARY.md` 并追加 1 条 `synthesis/blueprint/INBOX.md`）。
> 工具链：rustc/cargo 1.100.1、Node v24.11.1（Windows 11 + Git Bash）。**未联网**，GitHub Actions 最新 run 状态不可查，CI 结论=workflow 静态审查 + 本地等价复跑。
> 快照口径（**巡检期间 main 推进 3 次，必须分开读**）：
> - **S1 `9933317`**（2026-12-18 03:43:49，merge `fix/patrol-d-r2`）——进入巡检时 main HEAD，**有 9 条测试失败（见 P1-R3-1）**；
> - **S2 `ed70654`**（04:05:58，`fix(sim): state_payload_meta reads v2 payload layout + tests offsets`）——**本轮验证快照（全绿）**；
> - **S3 `f67303a`**（04:16:17，merge `chore/hardening-s-batch-1`，12 文件 +423/−13）——截稿时 main HEAD（`check_layering` 已在其上复跑；未重跑全量 cargo 测试，E 盘一度写满）。
> 只读声明与局限见附录 B。

---

## 0. 结论速览

1. **r2 问题复核**：
   - **P0**：`P0-R2-1`（`96a9a4a` 编译红）已关闭（`b0eeaf6` 修复，之后 main 可编译）；**但出现一次红灯合并**：`9933317`（merge patrol-d-r2）9 条测试失败、`ed70654`（22 分钟后）修复——记为新 **P1-R3-1**。`P0-E3`（`verify_all` 不检 game / SKIP 不阻断）**部分修复**（新增 `arch.gate_config`，37 项），HB-059/065 仍未落地。
   - **P1**：`P1-R2-1` D44 三套门禁白名单已同步一致，但**漏了第 4 面** `check_layering.mjs` 的 `LAY-DEP-03`「default feature 必须关闭 bevy」→ **新 P0**；`P1-R2-2` verify.mjs 已入 main 且 heavy/超时/配置一致性修复生效（残余：SKIP 仍 exit 0、CI 未用 `--strict-skip`、scenario 探针过时）；`P1-R2-3` perf harness **仍 OPEN**（仅 hook 就绪）；`P1-R2-4` 确定性余项**部分**（longrun/soak 真实驱动已入 main；1T vs 8T 仍缺；windows 仅夜间非阻断）；`P1-R2-5` cargo doc **已修复并实测 exit 0**；`P1-R2-6` runbook 矩阵已落盘，**但 patrol-d-r2 合并无报告且带红入 main**，制度未真正阻断。
   - **P2**：已修 3（allow reason、panic 面、TESTING 部分）/部分 2（helper 重复、CI 治理）/仍在 5（命名前缀、TODO、verify_v0 接线、bench/version ToyDriver、台账滞后）；其中 **allow reason 回退 13 处**、**verify_v0 虽入 main 但验收 FAIL 且未接线**。
2. **新发现**：**P0×1 / P1×3 / P2×8**。
   - **P0-R3-1**：文档仓统一门禁 `verify_all.mjs --fast --no-write` 在 main **gate FAIL（exit 1）**：`arch.layering` 报 `P0=1`，规则 `LAY-DEP-03`「wb_app 的 default feature 启用了 bevy（必须默认关闭）」——`crates/wb_app/Cargo.toml:48` `default = ["bevy_view"]` 是 D44/可玩构建的现行裁决，而 `check_layering.mjs:623-624` 未同步；`arch.gate_config` 只校验白名单/禁止边（PASS diffs=0），漏掉 default-feature 规则 → 假绿。
   - **P1-R3-1**：main `9933317` 红灯合并：`wb_headless` lib 2 失败 + `sim_driver` 4 失败 + `wb_sim/tests/session_root` 3 失败（全为 WSIM v2 载荷布局偏移/`state_payload_meta` 读旧布局），`ed70654` 修复；合并报告 `merge-fix-patrol-d-r2-2026-12-18.md` 于 04:15 补写并如实记录 9 失败与语义适配（G1–G9 为最终态 `ed70654` 结果），但 **`9933317` 合并提交本身未过 G3**；ledger 仍停 `9933317` 且 H-59 记 `9933317 FIXED`（未记 `ed70654`/`f67303a`）。
   - **P1-R3-2**：`verify_v0.mjs` 已入 main（自测 29/29 PASS）但**未接 CI/verify.mjs/verify_all**，且 `--skip-cargo --quick` 实跑 **exit 1（FAIL）**：阶段 E `E.capture_compare` 失败——`wb_app --screenshot-script v0` 被拒（`expected hud|screens`）；`tests/screenshots/v0/` 规范基线 0 张；另有 11 项 PENDING（依赖 V0-08 slice-run、CLI `--save/--load`、`wb_app --soak`、`docs/benchmarks/thresholds.json`+`perf_regress.json`）。
   - **P1-R3-3**：CI 提交级 3 个「阻断」job `stage-03/04/06` 实为**空转**（`validate-content`/`replay`/`gen` 子命令不存在 → verify.mjs SKIP → exit 0；`ci.yml` 无 `--strict-skip`、不消费 `summary.result`）；`--full` 现因 V0-18 `longrun` 合入会**真实执行**长跑（3×20,000 + 32,000 tick @512²，driver auto，P95 2ms/P99 4ms），且 stage-10 是阻断 job（共享 runner/负载噪声风险；本轮同机负载下 t15 gen 由 0.89 s 慢到 6.80 s，7.7×）。`verify.mjs` 的 scenario 阶段只探 `demos/`，而实际场景在 `crates/wb_headless/scenarios/{v0_slice,first-minute}.ron` 且 `--driver sim` 可用 → 恒 SKIP。
3. **测试实测（S2 `ed70654`，`cargo test --workspace --locked --no-default-features --no-fail-fast`）**：**2221 passed / 0 failed / 15 ignored**（76 个 result 行；13 个 doctest 套件 22 passed + 2 ignored）；`cargo fmt --check` exit 0；`clippy --all-targets -D warnings` exit 0；`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked` exit 0；heavy `full_stack --ignored` 2 passed；`check_deps_gate.sh` / `check_unsafe_scan.sh` exit 0；`verify.mjs --fast` **PASS_WITH_SKIP exit 0**（PASS 4 / SKIP 3，119.3 s）；`verify.mjs --only deps/docs` PASS、`--only perf-regress` SKIP（exit 0）。
4. **门禁结论**：游戏仓提交级门禁（fmt/clippy/test+heavy/deps/unsafe/docs）在当前 main **可绿**；**文档仓统一门禁 `verify_all --fast` 现为 FAIL**（P0-R3-1）；CI 静态 14 job 结构合法（YAML 可解析），但无 `--strict-skip`、windows 仅夜间 `continue-on-error`、perf/nextest 非阻断、8 个 bench 类 ignored 无任何 CI 入口；合并制度（runbook §5.1 G1–G10）已写入但 `9933317` 红灯合并说明它尚未成为自动闸门。

---

## 1. r2 问题复核（P0×2 / P1×6 / P2×10 逐条）

### 1.1 P0 / P1

| r2 编号 | 问题 | 现状 | 证据（本轮实测/文件） |
|---|---|---|---|
| **P0-R2-1** | main `96a9a4a` 编译失败（wb_sim 6 errors） | **已关闭（随后又有新红灯窗口）** | `b0eeaf6` 之后 main 可编译；但 **S1 `9933317` 测试红**：`cargo test --workspace --locked --no-default-features --no-fail-fast` = **2210 passed / 9 failed / 15 ignored**（75 suites），3 个 target 失败：`wb_headless --lib`（`sim_save::tests::t0_load_session_bytes_rejects_log_len_exceeding_meta_seq`、`…target_tick_mismatch_with_meta`）、`wb_headless --test sim_driver`（4 个 `save_load_*` / `real_driver_session_can_be_saved_and_restored`，报 `Sim(Decode("target_tick exceeds MAX_RESTORE_TICKS"))`）、`wb_sim --test session_root`（3 个：`restore_rejects_target_tick_over_max_immediately` left `8633314172166913024` right `2`、`decode_state_payload_small_payload_with_huge_log_len_is_rejected`、`state_payload_meta_matches_saved_tick_and_log_len`）。**`ed70654`（04:05:58）修复**：`wb_sim/src/session/save.rs` `state_payload_meta` 按 v2 布局（mode+content_hash+target_tick+epoch+next_auto_seq+view_seq+speed+paused+step_pending+expected_world_hash+log_len）解析，`sim_save.rs` 偏移 93→140、`session_root.rs` 测试偏移同步，`ai/rules.rs` doc link。S2 复跑 **2221/0/15 exit 0**。属 **P1-R3-1**（过程问题） |
| **P0-E3** | `verify_all.mjs` 不检 game、SKIP 不阻断 | **部分修复** | `workspace/scripts/verify_all.mjs` 现 **37 项**（新增 `arch.gate_config`，`L10`）；`gate = totals.fail === 0 ? "PASS" : "FAIL"`、`process.exit(totals.fail > 0 ? 1 : 0)` 未变（SKIP/WARN 仍不阻断）；无 `game.deps_gate`/`game.unsafe_scan`/`game.ci_status`/`game.perf_regress_ready`/`game.golden`；`cargo×4` 仍默认 SKIP（`--with-cargo` 才开），且其 cargo 命令未带 `--no-default-features`（见 P2-R3-6）。本轮 `--fast --no-write` 实跑 **total 37 / PASS 26 / FAIL 1 / WARN 0 / SKIP 10 → gate FAIL，exit 1**（233 s；FAIL 即 P0-R3-1） |
| **P1-R2-1** | D44 未同步三套门禁（wb_app→wb_world/data/path/headless） | **已修（3 面一致）/ 残余第 4 面 → 新 P0** | `check_deps_gate.sh` `A["wb_app"]` 12 项（含 `wb_world wb_data wb_path wb_headless`）exit 0（3.2 s）；`verify.config.json` `directDeps.wb_app` 12 项 + `forbiddenEdges.wb_app=^(wgpu\|winit\|kira\|wb_script)\b`；`check_layering.mjs` `ALLOWED_INTERNAL.wb_app` 12 项、`FORBIDDEN_TRANSITIVE.wb_app` 放行 `wb_headless`；`verify_all arch.gate_config = PASS diffs=0`；`verify.mjs --only deps = PASS`（normal 23/all 23 包、第三方 12 项、13 crate 白名单双向一致、unsafe 399 文件 0 命中）。**但** `check_layering.mjs:623-624` `LAY-DEP-03` 仍禁止 default 启用 bevy，而 main `wb_app/Cargo.toml:48 default = ["bevy_view"]` → P0-R3-1 |
| **P1-R2-2** | i0-verify-entry 未重定基/吞 heavy/吞错/CI 回退/双 GATE-02/perf 探测 | **已修复（已入 main `6362339`）+ 残余** | main `scripts/verify.mjs`：`runTestStage`（:1210）两步 = `cargo test --workspace --no-default-features --locked` + `cargo test -p wb_headless --test full_stack --locked -- --ignored`，守卫 `steps.length < plans.length` → FAIL；超时杀进程树（Windows `taskkill /T /F`；POSIX 进程组）+ 8 s 强制 FAIL；`--strict-skip`（:1426）；`findPerfRegressHarness`（:1097）识别 `crates/wb_headless/tests/perf_regression.rs` + `docs/benchmarks/thresholds.json`；deps 阶段校验 `verify.config.json ↔ check_deps_gate.sh` 直接依赖 + 第三方白名单；`--bin wb_headless`；`--no-default-features` 已加。实测 S2：`--fast` **PASS_WITH_SKIP exit 0**（fmt 13.0 s / clippy 4.3 s / test 96.0 s[91.8+4.2] / deps 4.0 s；SKIP validate-content、replay、scenario）；`--only deps` PASS、`--only docs` PASS、`--only perf-regress` SKIP exit 0。**残余**：SKIP 默认 exit 0、CI 未用 `--strict-skip`、scenario 探针只找 `demos/`（过时）、stage-03/04/06 空转 → P1-R3-3 |
| **P1-R2-3** | perf harness 未合 main/未进 CI | **仍 OPEN（hook 就绪）** | main 无 `crates/wb_headless/tests/perf_regression.rs`、无 `docs/benchmarks/thresholds.json`（`docs/benchmarks/` 仅有 V0-18 `longrun_thresholds.json`）；`git branch --no-merged main` 仍列 `feat/i6-perf-regress`（036b4bd）；CI `perf-regression` job 存在但文件不存在时 echo skip；`verify.mjs --only perf-regress` SKIP 并给原因；`verify_v0` 阶段 G 的 `G.thresholds`/`G.perf_regress` PENDING |
| **P1-R2-4** | 确定性余项：1T vs 8T、跨平台 L2、CLI 子命令、bench ToyDriver | **部分修复** | 已补：`wb_headless longrun\|soak`（V0-18：`gate_eligible`、预算判定、退出码 0/1/2/3；实测 `verify_v0` F.longrun `verdict=PASS gate_eligible=true`）；`sim_driver` 8 测试（含 `cli_driver_sim_runs_and_is_deterministic`、`real_driver_session_can_be_saved_and_restored`）；`session_root` 47 测试；`longrun.rs` 8 测试；`session_codec_roundtrip` 1；`patrol_d_r2_cli` 1。**仍缺**：真实内核 1T vs 8T——`grep threads` 仅 `cli.rs:437 cli_scenario_threads_accepted_and_do_not_change_hash`（默认 toy 驱动）与 `cli_test` 边界测试；`sim_driver.rs`/`full_stack.rs`/`session_root.rs` 0 命中 `threads`；无 `replay --compare-threads/--compare-batch`；跨平台仅 `stage-09-nightly` matrix（ubuntu+windows，`continue-on-error`，仅 schedule/dispatch），阻断 job 仍 ubuntu-only；CLI 仍无 `validate-content`/`replay`/`gen`/`fault`；`bench` 仍 `run_bench::<ToyDriver>(args)`（cli.rs:1141），`version`/`list` 打印 ToyDriver（:893），`scenario` 默认 toy（:1088） |
| **P1-R2-5** | `cargo doc -D warnings` 红（sys.rs:211） | **已修复并实测** | S2 `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked` **exit 0**（1m51 s 冷/增量）；`verify.mjs --only docs` PASS；CI 阻断 `docs` job 使用 `--no-default-features`。**残留**：runbook G8 命令未带 `--no-default-features`（见 P2-R3-2） |
| **P1-R2-6** | 合并 runbook 门禁矩阵/合并后编译闸门未闭环 | **部分修复（文档已写、闸门未自动）** | `synthesis/ops/game_merge_runbook.md` §5.1 已有 **G1–G10 硬阻断矩阵**（:92-101）、§5.2 观察项、§5.3 强制顺序、§9 报告必填字段；`merge-arch-p0-passgrid-merge`、`merge-v0-12-hud-panels`、`merge-fix-simroot-p1-fix`、`merge-v0-T1-seg-encoding`、`merge-fix-patrol-e-r2` 等报告均有 **G1–G9（+G10）表**。**但**：① `9933317`（patrol-d-r2）合并提交本身 G3 为红（9 failed）；修复 `ed70654` 后于 04:15 补写 `merge-fix-patrol-d-r2-2026-12-18.md`（如实记录 9 失败 / 语义适配 / G1–G9 于最终态 `ed70654`，并注明 75 bins、2219 passed/0/16 default），即闸门是合并后补跑而非合并前阻断；② 上述报告无「CI 最新 run 状态 / 离线未验」字段；③ G2/G3/G8 命令与 CI/verify.mjs 的 `--no-default-features` 漂移；④ `fix/patrol-c-r2` 亦无独立 `merge-*.md`。见 P1-R3-1 / P2-R3-2 |

### 1.2 P2（r2 的 10 项）

| r2 编号 | 现状 | 证据 |
|---|---|---|
| P2-R2-1 allow 缺 reason | **回退：13 处无 reason** | 全仓 59 处 `#[allow]` 属性，46 处有 `reason =` 或邻近 `// reason:`，**13 处无**（新代码）：`wb_app/src/app_shell.rs:1359`、`wb_app/src/main.rs:377,935`、`wb_app/src/raster.rs:53,113`、`wb_app/src/screens/mod.rs:15`、`wb_app/src/ui/font.rs:472,511`、`wb_app/src/ui/widgets.rs:10,34`、`wb_save/tests/session_roundtrip.rs:1403`、`wb_sim/src/chronicle/recorder.rs:881`、`wb_world/examples/bench_ecol.rs:150`（10 处在 `wb_app` 新 UI/HUD/字体代码，随 `a074593`/`112b557` 等合入）；`check_layering` 仅计数（`LAY-ALLOW-01`）不校验 reason |
| P2-R2-2 同名类型/panic 面 | **明显改善** | `check_layering`（S3 `f67303a`）：unwrap **0**、expect **4**、panic **0**、unreachable **0**（r2 修后 2/19/2）；dupTypes 40（watchlist 22，r2 37/29）；仍属 H-11 观察项 |
| P2-R2-3 命名前缀 | 略降 | `#[test]` 函数 2215 个，带前缀（`tN_/t0_/cli_/real_driver_/save_load_/session_/simulation_/power_`）1127 = **50.9%**（r2 53.4%） |
| P2-R2-4 TODO | 略降 | `todo_comments=67`（`todo_v03=34`；r2 70/73） |
| P2-R2-5 测试 helper 重复 | 部分（wb_data 已收敛，wb_headless 仍在） | `wb_data/tests/common/mod.rs` 有 `data_dir/load_main`；`wb_headless/tests/` 仍有 4 份：`cli.rs:23 test_dir`、`longrun.rs:28 test_dir`、`sim_driver.rs:18 tmp_dir`、`v0_scenarios.rs:38 tmp_dir` |
| P2-R2-6 TESTING 漂移 | **再次漂移（v1.4 仍过时）** | `docs/TESTING.md` 写「默认 feature 下 …约 1700+ 条测试」「`blake3 =1.8.9`」「`wb_app` … feature `bevy_view`（**默认关**）」「`replay/validate-content/gen/longrun/fault` 子命令仍待实现」「`verify_v0.mjs` 仍在 worktree 未合」——实际：2221 测试（no-default）、无 blake3（第三方 12 项）、`bevy_view` **默认开**、`longrun/soak` 已实现并已入 main、`verify_v0*` 已在 main |
| P2-R2-7 verify_v0 仅 worktree staged | **已入 main，但未接线且验收 FAIL** | `scripts/verify_v0.mjs`、`verify_v0.test.mjs`、`verify_v0`、`verify_v0.README.md` 均在 main；`node --test scripts/verify_v0.test.mjs` **29/29 pass**（4.5 s）；但 `grep verify_v0 .github/ ci.yml scripts/verify.mjs scripts/verify_all.mjs` 无引用；`--skip-cargo --quick` exit 1（见 P1-R3-2） |
| P2-R2-8 CI 治理余项 | 部分 | 已加：阻断 `docs` job、可选 `perf-regression`、pr/nightly matrix（ubuntu+windows，stage-09 非阻断）、`--no-default-features` 统一。仍缺：阻断级 windows、nextest 转正、deny/audit/machete（仍注释块；无 `deny.toml`）、`bevy_view` 编译 job、8 个 bench ignored 的 CI 入口 |
| P2-R2-9 bench/version ToyDriver | 仍在 | `cli.rs:1141 run_bench::<ToyDriver>`、`:893 version` 打印 `ToyDriver::driver_name()`、`:1088 scenario` 默认 `ToyDriver`（`--driver sim\|real` 才走 RealDriver） |
| P2-R2-10 台账滞后 | 仍在且出现失真 | `synthesis/qa/VERIFY_ALL_STATUS.md` 停在 `2026-12-17T14:50:45Z`（36 项，PASS 29/FAIL 0/WARN 3/SKIP 4）；`synthesis/ops/game_merge_status.md` main 记 `53b5d43`；`ARCH_HEALTH_PATROL_LEDGER.md`（mtime 03:45）最新观测 `9933317`，H-59 记「fix/patrol-d-r2（9933317）关闭 D-22… **FIXED**，待 r3 复验」——而 `9933317` 实为 9 红测试（ed70654 才修），且 ledger 未记录 `ed70654`/`f67303a`（`merge-fix-patrol-d-r2` 报告 04:15 补写） |

---

## 2. 当前测试盘点

### 2.1 实测总表

| 快照 | 命令 | 结果 | 耗时 | 说明 |
|---|---|---|---|---|
| S1 `9933317` | `cargo test --workspace --locked --no-default-features --no-fail-fast` | **2210 passed / 9 failed / 15 ignored**（75 result 行） | 9m0 s（冷编译 + 套件） | 3 target 失败（§1.1 P0-R2-1 行）；`ed70654` 修 |
| S2 `ed70654` | 同上 | **2221 passed / 0 failed / 15 ignored**（76 result 行；13 doctest 套件含 22 passed / 2 ignored） | 5m30 s（含 4 文件增量重编；套件运行 ≈90 s） | 绿色验证快照；另一轮 `verify.mjs` 复跑 test 步 91.8 s |
| S2 `ed70654` | `cargo fmt --all -- --check` | exit 0 | 13 s（负载下） | verify.mjs fast 内 |
| S2 `ed70654` | `cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings` | exit 0（0 warning） | 54 s（直接）/ 4.3 s（缓存） | — |
| S2 `ed70654` | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked` | **exit 0** | 1m51 s | 0 warning |
| S2 `ed70654` | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **2 passed / 0 failed** | 8.61 s（负载下）/ 2.16 s（复跑） | t15：1024² seed 3271 gen 6798.2 ms、save 4,828,954 B 294.8 ms、load 813.9 ms、world_hash `12a47da3…`；t16：2×10,000 tick 3745.3 ms（0.1873 ms/tick/instance）——同在 `5a` 空闲时 r2 测 885.8 ms / 785.4 ms，负载敏感 ~4–7.7× |
| S2 `ed70654` | `bash scripts/check_deps_gate.sh` / `check_unsafe_scan.sh` | exit 0（3.2 s）/ exit 0 | — | 13 active + wb_script 未创建；normal 第三方 12 项 |
| S2 `ed70654` | `node scripts/verify.mjs --fast --json` | **PASS_WITH_SKIP exit 0**（PASS 4 / FAIL 0 / SKIP 3） | 119.3 s | fmt 13.0 s / clippy 4.3 s / test 96.0 s（91.8+4.2）/ deps 4.0 s；SKIP=validate-content、replay、scenario |
| S2 `ed70654` | `node scripts/verify.mjs --only deps` / `--only docs` / `--only perf-regress` | PASS / PASS / **SKIP exit 0** | 19 s / 18 s / 8 s | perf SKIP 原因：无 harness |
| S1/S3 main | `node workspace/scripts/verify_all.mjs --fast --no-write --json`（docs 仓） | **gate FAIL，exit 1**：total 37 / PASS 26 / **FAIL 1** / WARN 0 / SKIP 10 | 233.3 s | 唯一 FAIL=`arch.layering`（P0=1 WARN=65，head=9933317a3；S3 复跑 `check_layering` 同 P0，head=f67303a，dirty=false） |
| S2 `ed70654` | `node scripts/verify_v0.mjs --skip-cargo --quick --json` | **overall FAIL，exit 1**（stage：A SKIP、B/C/D/F/G PENDING、E FAIL；checks 4 PASS/1 FAIL/1 WARN/11 PENDING/3 SKIP） | 34.4 s | 见 §3.4 / P1-R3-2 |
| S2 `ed70654` | `node --test scripts/verify_v0.test.mjs` | 29 passed / 0 failed | 4.5 s | 自测通过 |

> 负载/环境注记：运行期间 E 盘两次逼近写满（04:19 仅余 ~375 MB），导致一次 `verify.mjs --fast` 在 `wb_app/tests/save_roundtrip.rs` 失败（`磁盘空间不足 (os error 112)`）并在写 summary 时 `ENOSPC`；清理/他方释放后（89–127 GB 可用）复跑全绿，且 cargo 报 `页面文件太小 (os error 1455)` 增量缓存告警。这些均为并行 37 槽位 + 多个 `E:\rust\target-*` 的环境问题，不是代码缺陷（详见 P2-R3-8）。

### 2.2 每 crate 测试数 / ignored / 慢测 / 密度（S2 `ed70654`，`--no-default-features`）

> 运行时数据来自 `vout-fast2/logs/test.log` 的 76 个 `test result:` 行；prod LOC 来自 `check_layering.mjs --json`（S3 `f67303a`，与 S2 相差 +423 行 hardening 改动）；密度 = 运行时 passed /（prod LOC/1000），仅作覆盖代理（无 llvm-cov 基线）。

| crate | passed | ignored | result 行 | prod LOC | 密度 | 慢测/备注（本轮） |
|---|---:|---:|---:|---:|---:|---|
| wb_sim | 588 | 7 | 11 | 58,777 | 10.0 | lib **8.91 s**（411 tests，5 ignored bench）；`bootstrap.rs` 24 tests 6.22 s；`behaviors.rs` 38；`content_bundle.rs` 26；`chronicle_feed.rs` 25；`session_root.rs` 47（含恢复到真实段、存档往返、目标 tick 上限等）；`arch_passgrid_cell` 8；`seg_api` 2；`content_alignment` 6；ignored=chronicle/econ/poli/story/wx 5 bench |
| wb_world | 346 | 3 | 5 | 29,134 | 11.9 | lib **12.27 s**（322 tests，2 ignored）；`gen_golden.rs` 2+1 ignored（1.85 s）；`property`、`terrain_contract`；ignored=t22b 2048²、gen_golden 2048²、edit::bench |
| wb_render | 194 | 1 | 3 | 24,086 | 8.1 | `real_assets.rs` 入 main（资产校验）；ignored=audio::bench |
| wb_headless | 172 | 2 | 13 | 13,320 | 12.9 | `cli.rs` 33（4.82 s）、`full_stack.rs` 18（16 默认 2.50 s + 2 heavy ignored）、`sim_driver.rs` 8、`v0_scenarios.rs` 12、`longrun.rs` 8（1.93 s）、`powers_world_hash.rs` 2、`patrol_d_r2_cli.rs` 1、`session_codec_roundtrip.rs` 1、`gen_progress` 等 lib 测试 |
| wb_save | 168 | 1 | 5 | 13,274 | 12.7 | `save_contract.rs` 10（**7.75 s**，本轮最慢集成套件之一）；`session_roundtrip.rs` 22；`seg_compat.rs`；ignored=timeline::bench |
| wb_core | 161 | 1 | 6 | 8,243 | 19.5 | 4 个 property 套件（hash/math/q12/slotmap）；ignored=bench_blake3 |
| wb_data | 118 | 0 | 9 | 15,166 | 7.8 | `content_pack`、`lang_pack`（新）、`registry_auras`、`pipeline`、`patch_and_content`、`index_match`、`hash_and_dsl`、`common` 已收敛 |
| wb_net | 104 | 0 | 5 | 9,700 | 10.7 | lockstep、wire_codec、cross_crate_command_codec |
| wb_narrative | 93 | 0 | 3 | 5,878 | 15.8 | — |
| wb_mod | 76 | 0 | 5 | 7,978 | 9.5 | overlay_pipeline、manager_reload、deps_plan |
| wb_app | 75 | 0 | 5 | 15,740 | **4.8** | lib 74（4.09 s，V0-12 HUD/面板/保存读取/无头截图脚本等）+ `tests/save_roundtrip.rs` 1（F5 存档往返；ENOSPC 时唯一失败，空间恢复后通过）；`screenshot_regression.rs` 整文件 `#[cfg(feature="bevy_view")]`（默认 no-default 下 0 tests）；默认 feature 下的 Bevy 路径本轮未编/未跑 |
| wb_path | 72 | 0 | 2 | 7,050 | 10.2 | — |
| wb_api | 54 | 0 | 4 | 11,409 | 4.7 | `contract_ports.rs`、`size_report.rs`；类型/契约层 |
| **合计** | **2221** | **15** | **76** | **219,755** | **10.1** | 另 13 个 doctest 套件：22 passed、2 ignored |

- 与 r2 终态 `7b1268b`（no-default-features **2006 passed / 0 failed / 15 ignored**，67 suites）相比：**+215 passed**、+9 suites、ignored 同为 15；与 r2 快照 `1f5be7e`（default 1701/0/12，57 suites）相比 +520。新增来自：V0-12 HUD/面板（wb_app +69、app_shell 等）、session_root（+26）、bootstrap/content_bundle/chronicle_feed/behaviors/arch_passgrid_cell/content_alignment/seg_api、wb_save session_roundtrip/seg_compat、wb_data lang_pack、wb_headless longrun/sim_driver/v0 等。
- 慢测：单套件 >5 s 的 4 个（wb_world lib 12.27、wb_sim lib 8.91、wb_save save_contract 7.75、wb_sim bootstrap 6.22）；默认套件运行总量 ≈90 s（无 t22 类 2048² 长测——2048² 已全部 `#[ignore]`）。重活 heavy 2 条单独在 verify.mjs test 第二步跑。
- 范围口径：本轮只跑 `--no-default-features`（与 CI 一致）；默认 feature（`bevy_view` 默认开，需编译 Bevy）未跑；r2 曾跑 default=2006/0/16（当时默认 feature 仍是关的，见 `a074593` 之前）。

### 2.3 `#[ignore]` 清单与 CI 覆盖（静态扫描 + 运行态核对）

- 属性：`#[ignore = "..."]` **14 处**，全部带 reason（14/14 ✓）；其中 1 处（`wb_app/tests/screenshot_regression.rs:18`）整文件 `#![cfg(feature="bevy_view")]`，no-default 下不进编译。运行态 no-default ignored = **13 条测试** + **2 条 ignored doctest**（`wb_sim/src/chronicle/recorder.rs:831`、`wb_sim/src/fauna/v005.rs:24`）= 15。

| # | 位置 | 测试 | CI 入口 |
|---:|---|---|---|
| 1–2 | `wb_headless/tests/full_stack.rs:1959,2010` | `t15_heavy_1024_worldgen_save_roundtrip`、`t16_heavy_10000_ticks_dual_instance` | ✅ CI stage-02（verify.mjs test 第二步 `--ignored`）；本轮实测 2 passed |
| 3–5 | `wb_world/src/gen/tests.rs:1181`、`wb_world/tests/gen_golden.rs:80`、`wb_world/src/edit/bench.rs:288` | `t22b_invariants_2048_seed`、`t3_gen_golden_2048_continent_seed_8191`、`bench_edit_suite` | ✅ CI `nightly-ignored`（`cargo test -p wb_world -- --ignored`，schedule/dispatch） |
| 6–13 | `wb_core/src/blake3.rs:1320`、`wb_render/src/audio/bench.rs:324`、`wb_save/src/timeline/bench.rs:420`、`wb_sim/src/{chronicle,econ,poli,story,wx}/bench.rs` | 8 个手写 bench/microbench | ❌ **无任何 CI 入口**（nightly-ignored 仅 wb_world；perf-regression 依赖未合入的 `perf_regression.rs`）；仅本地按 reason 手动跑 |
| 14 | `wb_app/tests/screenshot_regression.rs:18`（cfg-gated） | `t0_app_screenshot_matches_committed_baseline` | ❌ 默认不编译；仅手动 stage-07（xvfb + bevy_view） |

### 2.4 e2e / 确定性 / 边界覆盖变化

- **e2e / 真实驱动**：`wb_app` 首次有实质运行时测试（lib 74：`t0_runtime_menu_new_world_loading_world_pause_flow`、`t0_runtime_v012_save_load_roundtrip_and_error_paths`、`t0_runtime_v012_observer_chronicle_toasts_and_step`、`t0_runtime_v012_power_preview_place_refusal_and_minimap`、`t0_headless_v012_hud_script_writes_panels_and_metrics`、`t0_runtime_deterministic_two_runs_same_hash` 等）；`wb_app/tests/save_roundtrip.rs` 1（F5 存→退→续跑同 hash）；`wb_headless/tests/sim_driver.rs` 8（真实 `SimSession` 存读续跑、损坏拒载、天气/全系统 hash、CLI `--driver sim|real` 与默认 toy）；`wb_sim/tests/session_root.rs` 47（组合根 + 存档恢复 + 边界/恶意载荷）；`wb_headless/tests/longrun.rs` 8（预算判定/`gate_eligible`/退出码）；`session_codec_roundtrip.rs` 1、`patrol_d_r2_cli.rs` 1。**仍有两套链路**：`full_stack.rs` 的 `PipelineSim`（16 默认 + 2 heavy）与 `SimSession` 并行；`full_stack` 尚未切到 `SimSession`。
- **确定性/恢复**：真实内核双实例/存读续跑测试增多（session_root 47、sim_driver 8、wb_app 2 个 runtime 确定性与 save_roundtrip）；金值仍为 `wb_world/tests/gen_golden.rs` 3 组（512/135、1024/3271、2048/8191 ignored）+ 各模块 hash 金值；**1T vs 8T 真实内核仍缺**（唯一 `--threads` hash 相等测试是 toy 驱动 `cli.rs:437`）；`longrun` 真实驱动可跑（`--driver auto` → RealDriver，`gate_eligible=true` 实测）。
- **边界/健壮性**：`session_root.rs` 新增 `restore_rejects_target_tick_over_max_immediately`、`decode_state_payload_small_payload_with_huge_log_len_is_rejected`、`state_payload_meta_matches_saved_tick_and_log_len` 等（曾因 v2 偏移失败，ed70654 修正后通过）；`sim_save` 恶意 log_len/target_tick 测试；`wb_sim/tests/bootstrap.rs` 24、`content_alignment.rs` 6、`arch_passgrid_cell.rs` 8；`wb_headless/tests/patrol_d_r2_cli.rs` 1（解析防护回归）；`wb_data/tests/lang_pack.rs`。HB-044 类 fuzz 式变异仍未见独立文件（session_root/sim_save 的定点变异测试可部分覆盖）。

### 2.5 覆盖率与质量缺口

- 无 `cargo-llvm-cov`/`cargo-mutants` 基线（HB-068）；密度代理 10.1 tests/千 prod 行；结构性低密度：`wb_app` 4.8（但新增 75 测试已显著改善）、`wb_api` 4.7（类型层，合理）、`wb_data` 7.8、`wb_render` 8.1（音频模块仍仅 1 个 ignored bench）。建议先出「0% 命中模块清单」或一次 `cargo llvm-cov --no-default-features --summary-only` 基线（不设门槛），并把 `cargo-mutants --in-diff` 放夜间观察。
- 测试静态指标（`check_layering`，S3 `f67303a`）：files 343、loc 260,279 / prod 219,755、pub_lines 13,902、`#[test]` 静态 1653（脚本口径）、ignored 15、allow_attr 57（prod 54）、todo 67（v0.3 34）、duplicate_type_names 40（watchlist 22）、oversized 118、hollow 4、glob_reexports 13、fs_hits 48、clock_hits 26。WARN 规则分布：LAY-HOLLOW-01 4、LAY-PUB-01 13、LAY-SIZE-01 1、LAY-TYPE-01 22+18、LAY-ALLOW-01 1、LAY-CLK-01 2、LAY-IO-01 1、LAY-PANIC-01 2、LAY-TODO-01 1（合计 65）。

---

## 3. 门禁有效性评估

### 3.1 游戏仓内门禁（main `ed70654` / `f67303a`）

| 门禁 | 文件 | 实测/静态结论 |
|---|---|---|
| GATE-02 依赖门禁 | `scripts/check_deps_gate.sh` | **exit 0（3.2 s）**：`cargo tree --locked --workspace --no-default-features -e normal/all`；白名单 13 active + 12 第三方（arrayvec bitflags cfg-if proc-macro2 quote ron serde serde_core serde_derive syn typeid unicode-ident）；`A["wb_app"]` 含 D44 全部 12 项；`F["wb_headless"]` 禁 `wb_app`、`F["wb_app"]` 禁 wb_script；**注意**：它用 `--no-default-features`，与 `wb_app` 默认 `bevy_view` 不冲突，但 `check_layering` 的 LAY-DEP-03 不这样看（P0-R3-1） |
| unsafe 扫描 | `scripts/check_unsafe_scan.sh` | exit 0；`verify.mjs` 内另扫 399 个 `.rs` 0 命中；`Cargo.toml` `[workspace.lints.rust] unsafe_code = "forbid"` + 各 crate `[lints] workspace=true`（verify deps 校验） |
| 统一验证入口 | `scripts/verify.mjs`（+ `verify.config.json`、`verify.sh/.ps1`） | 15 个阶段（`STAGE_ORDER`）；`--fast` = fmt→clippy→test(+heavy)→deps→validate-content→replay→scenario；`--full` 加 gen-golden→bench→perf-regress→longrun→fault→screenshots→verify-notes；`--docs`/`--bench`/`--perf-regress`/`--gen-golden`/`--screenshots`/`--with-docs` 单独启用。**实测 S2**：`--fast` PASS_WITH_SKIP exit 0（4 PASS/3 SKIP，119.3 s）；`--only deps/docs` PASS、`--only perf-regress` SKIP exit 0。**exit 语义**（:1425-1426）：FAIL→1；`--strict-skip` 时 SKIP→1；默认 `PASS_WITH_SKIP`→0。**弱点**：① CI 未用 `--strict-skip`；② `stageScenario`（:998-1017）只探 `demos/first-minute|first-accident|first-year.{ron,json,txt}`（仓内无 `demos/`），未用已有 `crates/wb_headless/scenarios/{v0_slice,first-minute}.ron`；③ `ensureHeadlessProbe` 用 `cargo run … wb_headless --help` 解析 `COMMANDS:`（命令列表：scenario, bench, gen-progress, longrun/soak, list, version, help） |
| 依赖图双实现一致性 | verify.mjs deps 步骤 5b | 实测：`verify.config.json ↔ check_deps_gate.sh` 直接依赖 13 crate 一致、normal 第三方 12 项一致（`deps.log`）；`arch.gate_config`（docs 仓）再校验三套（含 check_layering）白名单/禁止边 → PASS diffs=0。但仍为「两处实现+一处解析」，且 `arch.gate_config` 未覆盖 LAY-DEP-03 类规则 |
| 场景/内容子命令 | `wb_headless` | `list`/`help` 实测：subcommands = scenario, bench, gen-progress, longrun, soak, list, version, help；**无** validate-content、replay、gen、fault。`scenario` 默认 toy（`--driver sim|real` 走 RealDriver），`bench` 固定 ToyDriver；`list` 显示 `drivers: sim, toy`（`real` 为别名）、`longrun_budget 512=>P1 2.0/P2 4.0 ms; 1024=>4.0/8.0 ms` |
| 验收脚手架 | `scripts/verify_v0.mjs` 等 | 已在 main；**未接任何门禁**；自测 29/29；`--skip-cargo --quick` **exit 1**（详见 §3.4） |
| V0-18 soak | `scripts/soak.mjs`、`docs/benchmarks/longrun_thresholds.json` | 已在 main；`soak.mjs` 未被 CI/verify.mjs 引用；`longrun_thresholds.json` schema v1.1（512² regular 2.0/peak 4.0；1024² 4.0/8.0；gate_eligible 定义） |

### 3.2 GitHub Actions `.github/workflows/ci.yml` 静态检查（main `ed70654`）

- **YAML 合法性**：`python yaml.safe_load` 通过；**14 个 job**、触发 `push[main]`、`pull_request`、`workflow_dispatch`（`full`、`screenshots`）、3 个 `schedule`（`0 18 * * *` 夜间、`0 2 * * 0` 周/发布、`0 19 * * *` nightly-ignored）；`concurrency`（PR cancel-in-progress）；`CARGO_TERM_COLOR`/`RUST_TOOLCHAIN 1.100.1`/`INSTA_UPDATE=no`/`PROPTEST_CASES=64`（insta/proptest 仍未引入）。

| job | 触发/阻断 | 实际执行 | 评价 |
|---|---|---|---|
| stage-01-fmt-clippy | push/PR，阻断 | `verify.mjs --only fmt,clippy --json`（clippy 带 `--no-default-features`） | ✅ 本地等价 PASS |
| stage-02-test | push/PR，阻断 | `verify.mjs --only test --json` = `cargo test --workspace --no-default-features --locked` + heavy `full_stack --ignored` | ✅ 本地等价 PASS（2221+2） |
| stage-03-content-gate | push/PR，阻断 | `verify.mjs --only validate-content` → 无子命令 **SKIP exit 0** | ⚠️ **空转**（永远绿） |
| stage-04-determinism-quick | push/PR，阻断 | `verify.mjs --only replay` → 无子命令 **SKIP exit 0** | ⚠️ **空转** |
| stage-05-bench-smoke | push/PR，阻断 | `verify.mjs --only bench`（release，`--profile small --ticks 2000 --json`，ToyDriver） | ✅ 冒烟；非真实驱动 |
| stage-06-gen-golden | push/PR，阻断 | `verify.mjs --only gen-golden` → 无 `gen` 子命令 **SKIP exit 0** | ⚠️ **空转**（金值实际在 stage-02 的 gen_golden 测试里覆盖） |
| stage-07-screenshots | 仅 dispatch+screenshots，阻断 | `xvfb-run verify.mjs --only screenshots`（`wb_app --features bevy_view --screenshot`） | 手动；覆盖 `--screenshot-script` 等新 UI 不通 |
| stage-08-static-gates | push/PR，阻断 | `check_deps_gate.sh` + `check_unsafe_scan.sh` + `verify.mjs --only deps` | ✅ 本地等价 PASS |
| docs | push/PR，阻断 | `RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps --no-default-features --locked` | ✅ 实测 exit 0 |
| stage-09-nightly | schedule 0 18 / dispatch full，**continue-on-error** | matrix ubuntu+windows：`verify --full --release --skip screenshots,verify-notes --keep-going --json` | ⚠️ 非阻断；`--full` 现含**真实 longrun**（3×20k+32k）与 4 个 SKIP（validate-content/replay/gen/fault）+ scenario SKIP |
| stage-10-weekly-release | schedule 0 2 * * 0 / dispatch full，**阻断** | ubuntu：`verify --full --release --skip screenshots --keep-going --json` | ⚠️ 现含真实 longrun（预算 2/4 ms）；GH runner 噪声 + 共享负载风险；verify-notes 在 CI 无文档仓 → SKIP exit 0 |
| nextest-optional | push/PR，continue-on-error | nextest 0.9.154 `--no-default-features` + doctest | 观察项，非阻断 |
| perf-regression | schedule/dispatch，continue-on-error | 若 `crates/wb_headless/tests/perf_regression.rs` 与 `docs/benchmarks/thresholds.json` 存在则 `cargo test -p wb_headless --release --test perf_regression --locked -- --ignored --nocapture`，产物 `target/perf_regress.json`；否则 echo skip | 目前**恒 skip**（文件不存在）；合 feat/i6-perf-regress 后自动启用 |
| nightly-ignored | schedule/dispatch，**阻断**（仅该 job） | `cargo test -p wb_world --locked -- --ignored --nocapture` | 覆盖 wb_world 3 条；其余 8 个 bench ignored 无入口 |

**结论**：CI 结构完整且 YAML 合法，但（a）提交级 3 个阻断 job 空转（P1-R3-3）；（b）无 `--strict-skip`/不检查 `summary.result`，SKIP 不会失败；（c）无 bevy_view 编译校验、无 deny/audit/machete、阻断级无 windows；（d）**在线 Actions 是否绿本轮未验**（无网）；按本地等价复跑，提交级应绿（除文档仓门禁 P0-R3-1 不在 CI 内）。

### 3.3 文档仓统一门禁 `verify_all.mjs` / `check_layering.mjs`（只读实跑）

- **结构**：`workspace/scripts/verify_all.mjs` 14 组 → **37 项**（含 `arch.gate_config`，L1028）；退出码仅取决于 FAIL（`gate = totals.fail === 0 ? "PASS" : "FAIL"`）；WARN/SKIP 不阻断；`--fast` 跳过 archived×3、audit.reports、audit.deep、docs.links_spotcheck（记 SKIP）；`cargo.fmt/clippy/test/doc` 默认 SKIP（仅 `--with-cargo` 开）。**缺 `game.deps_gate`/`game.unsafe_scan`/`game.ci_status`/`game.perf_regress_ready`/`game.golden`/`game.verify_v0`**（HB-065）；无「必需项 SKIP→FAIL / PASS_WITH_SKIP / WARN 预算」（HB-059）。
- **本轮 `--fast --no-write --json` 实跑**（生成 `2026-12-17T20:02:22Z`，耗时 **233.3 s**）：total 37 / **PASS 26 / FAIL 1 / WARN 0 / SKIP 10** → **gate FAIL（exit 1）**。
  - 唯一 **FAIL = `arch.layering`**：`status=FAIL P0=1 WARN=65 crates=13 loc=260217 pub=13902 unsafe=0 hollow=4 dupTypes=40 oversized=118 unwrap=0 expect=4 panic=0 todo=67 head=9933317a3`；`fix: 存在 P0 架构违规…`。
  - `arch.gate_config` = **PASS diffs=0**（"三套配置与 D44 一致（wb_app 允许 9 个下层 + mod/net/narrative；wb_headless→wb_app 仍禁止）… verify.config: wb_app=[…]"）。
  - 其余：notes agents/themes/volumes tree+format 6 项 PASS（25–53 s/项，`npx tsx` 开销大）；`audit.blueprint` PASS（28/28 章、0 forbidden、0 broken links）；state.json/csv 7 项 PASS；dir 5 项 PASS；docs.contracts_refs/state.ideas_sync/docs.extra_index_counts PASS；`notes.*.archived`、`audit.reports`、`audit.deep`、`docs.links_spotcheck`、`cargo×4` = 10 SKIP。
- **`check_layering.mjs --json` 复跑（head=`f67303a`，dirty=false）**：**FAIL P0=1 WARN=65**；files 343、loc 260,279 / prod 219,755、pub 13,902、unsafe 0、unwrap 0、expect 4、panic 0、unreachable 0、allow 57（prod 54）、todo 67（v0.3 34）、dup 40（watchlist 22）、oversized 118、hollow 4、tests 1653、ignored 15、glob 13、fs 48、clk 26。
  - **P0 唯一项（P0-R3-1）**：`{"id":"LAY-DEP-03","severity":"P0","crate":"wb_app","detail":"wb_app 的 default feature 启用了 bevy（必须默认关闭）","file":"crates/wb_app/Cargo.toml","suggestion":"default = []；bevy 仅经 --features bevy_view 启用"}`。
  - 来源：`crates/wb_app/Cargo.toml:48 default = ["bevy_view"]`（随 `a074593 merge(i5): first playable screen` 01:37:56 合入 main；D44 注释与 ci.yml 注释均明确「wb_app 的 bevy_view 默认开启（可玩构建，V0-P01/FHE-T01），CI 用 --no-default-features」），而 `workspace/scripts/check_layering.mjs:623-624` 仍按「默认关」判 P0；`fix/patrol-e-r2`（`6362339` 03:10:09 合入）更新了 `ALLOWED_INTERNAL.wb_app` 12 项与 `FORBIDDEN_TRANSITIVE.wb_app` 放行 `wb_headless`，却只把 bevy 交给 LAY-DEP-03「管」，漏改该规则。
  - 影响：自 `6362339` 起，任何合并后按 runbook G10 跑 `verify_all --fast` 都会 FAIL（exit 1）；`arch.gate_config` 因仅校验白名单/禁止边而报 diffs=0，无法发现此冲突；主进程若以 `verify_all` gate 为门禁会误以为「红」或忽略之。
- 备注：`verify_all` `--fast` 233 s 开销主要来自 6 个 notes 检查（~200 s）；`--with-cargo` 的 4 个 cargo 命令（`cargo fmt/clippy --workspace --all-targets --locked/test --workspace --locked/doc --workspace --no-deps --locked`）不带 `--no-default-features`，在 `bevy_view` 默认开启后会编译 Bevy，既慢又与 CI 口径不一致（本轮未跑 `--with-cargo`）。

### 3.4 `verify_v0.mjs`（V0 验收脚手架）与 `soak.mjs`

- 状态：`scripts/verify_v0.mjs`（7 阶段 A–G）、`verify_v0.test.mjs`、`verify_v0`、README 已随 V0-16/16b（`bff651d`）入 main；自测 **29/29 pass**。**未被 `.github/workflows/ci.yml`、`scripts/verify.mjs`、`workspace/scripts/verify_all.mjs` 任何一处调用**（`grep verify_v0` 仅文档/自身 README）。
- 实测（S2，`--skip-cargo --quick --json`，34.4 s）：**overall FAIL / exit 1**；stages：A SKIP（skip-cargo）、B PENDING、C PENDING、D PENDING、**E FAIL**、F PENDING、G PENDING；checks 20 项 = 4 PASS / 1 FAIL / 1 WARN / 11 PENDING / 3 SKIP；capabilities：`scenario_runner_wired=false`、`builtin_scenarios=false`、`has_real_driver=true`、`has_v0_scenario=true`、`has_first_minute=true`、`has_longrun=true`、`headless_flags.save/load=false`、`app_flags.soak=false`、`screenshot_script=true`。
  - **E FAIL（`E.capture_compare`）**：`wb_app --screenshot-script v0` 失败 `exit=2 invalid --screenshot-script: v0 (expected hud|screens)`；`E.baselines_present` PENDING（`tests/screenshots/v0/` 0 张；`tests/screenshots/` 下 17 张 flat v0_* 回退通过 `E.baseline_validation`）。
  - **PENDING 依赖清单（bones）**：B/C/D 依赖 **V0-08 slice-run**（real_scenario + scenario_runner 接线到 scenario CLI；当前 `wb_headless scenario v0_slice --driver sim` 走 legacy runner，17 条断言未求值）；C 另依赖 `wb_headless --save/--load`（CLI 无）；D 依赖 V0-03 `SimSession` 真实段 + V0-08；F 依赖 `wb_app --soak`（无）；G 依赖 `docs/benchmarks/thresholds.json` + `perf_regress.json`（feat/i6-perf-regress 未合，`docs/benchmarks/` 只有 `longrun_thresholds.json`）。
  - F.longrun（`--size 512 --ticks 200 --driver auto`）：`verdict=PASS gate_eligible=true`（quick 模式 WARN 提示非完整结论）。
- 结论：验收脚手架本身质量高（诚实 PENDING、自测覆盖好），但**在 main 上目前是红的且无人调用**——若不尽快对齐 `--screenshot-script` 名称/基线目录并接入夜间或 `verify.mjs --full`，V0 出口验收将无法自动化（P1-R3-2）。另注：v0-14 审校（INBOX）建议采纳 `--screenshot-script hud|screens|<file.json>` 双模并同步 verify_v0 能力探测，与上一致。

### 3.5 合并 runbook / 合并报告 / 台账

- `synthesis/ops/game_merge_runbook.md` §5.1 硬阻断矩阵 G1–G10 齐备（G1 fmt、G2 clippy、G3 test、G4 heavy、G5 deps、G6 unsafe、G7 verify config、G8 rustdoc、G9 `cargo check --all-targets` 语义合并检查、G10 docs verify_all）；§5.2 观察项；§5.3 强制顺序；§9 报告必填 G1–G10 逐项 + CI 状态/离线声明。
- 近期报告：`merge-arch-p0-passgrid-merge`（含 G1–G9 表，2203 passed/0/16）、`merge-v0-12-hud-panels`（G1–G9）、`merge-fix-simroot-p1-fix`（G1–G9）、`merge-v0-T1-seg-encoding`（G1–G9）、`merge-fix-patrol-e-r2`（G1–G10）、`merge-fix-patrol-d-r2`（04:15 补写；如实记录 9 失败/适配，G1–G9 于最终态 `ed70654`，2219 passed/0/16 default）、`merge-hardening-s-batch-1`（G1–G9，`f67303a`：2221 passed/0/16 default，76 bins；并记录首次门禁因 E 盘满失败、清理 `/e/rust/target-*` 后重跑）——矩阵已在用；**不足**：① `9933317` 合并提交本身 G3 红（9 failed），闸门是合并后补跑+适配（push 的是 `ed70654`），非合并前阻断；② 均无 CI run 状态/「离线未验」行；③ `fix/patrol-c-r2` 无 `merge-*.md`；④ G2/G3/G8 命令未带 `--no-default-features`（与 CI/verify.mjs 不一致；在 `bevy_view` 默认开后会编 Bevy；§5.2 还写「默认 feature 关」）。
- 台账：`VERIFY_ALL_STATUS.md` 停在 14:50Z（36 项）；`game_merge_status.md` 停在 `53b5d43`；`ARCH_HEALTH_PATROL_LEDGER.md` 最新观测 `9933317` 且 H-59 记 `9933317 FIXED`——需更新为 `ed70654`/`f67303a` 并记录 9933317 红灯事件。

---

## 4. 缺的检查项建议（按优先级）

| # | 建议 | 现状 | 落点 | 判据/语义 |
|---:|---|---|---|---|
| C1 | **修复 D44 第 4 面（P0-R3-1）**：`check_layering` `LAY-DEP-03` 允许 `wb_app` default 含 `bevy_view`（与 CONTRACTS-R0 D44/可玩构建一致），并把「default-feature 规则」纳入 `arch.gate_config` 一致性断言 | ❌ P0=1 | `workspace/scripts/check_layering.mjs:623-624`、`verify_all.mjs checkGateConfigSync`、runbook G10 | `verify_all --fast` gate PASS；`arch.gate_config` 覆盖 default-feature；不再误报 |
| C2 | **合并后自动闸门（C1/G9）**：merge runner 在合并结果上强制 G1–G9（含 `cargo test --no-default-features` + heavy + `cargo check --all-targets`），失败即 `reset --hard` 不推送；禁止无报告合并 | ❌ 9933317 反例 | merge runner / runbook §5.3 / 报告模板 | 0 红灯合并入 main；报告含 G1–G10 + CI 状态/离线声明 |
| C3 | **verify_v0 接线与对齐（P1-R3-2）**：对齐 `--screenshot-script` 命名（`v0` 或探测 `hud\|screens`）；补 `tests/screenshots/v0/` 基线或改口径；把 `verify_v0 --json` 作为 `verify.mjs --full` 的 `v0` 阶段 / 夜间 job / `verify_all` 项；输出 PENDING 依赖清单到台账 | ❌ FAIL + 未接线 | `scripts/verify_v0.mjs`、`wb_app` CLI、`verify.mjs`、`ci.yml`、`verify_all.mjs` | verify_v0 无 FAIL；PENDING 逐项带 task 依赖与解除条件；夜间可见 |
| C4 | **CI 提交级去空转（P1-R3-3）**：stage-03/04/06 改用 `--strict-skip` 或按能力断言（有子命令必须 PASS，无子命令则 FAIL/显式待办）；`verify.mjs` scenario 阶段改探 `crates/wb_headless/scenarios/*.ron` + `--driver sim`；stage-10 的 longrun 阈值先观察一轮再阻断 | ❌ 3 个空转 job；scenario 恒 SKIP | `ci.yml`、`scripts/verify.mjs` | 阻断 job 不空转；scenario 在 `--driver sim` 下真实运行（legacy runner 亦可断言退出码/产物） |
| C5 | **真实内核 1T vs 8T 确定性（GATE-03）**：在 `sim_driver.rs`/`session_root.rs` 加 `--threads 1` vs `8`（或 `SimConfig.threads`）双跑比较 StateHash/world_hash；`wb_headless replay --compare-threads/--compare-batch` 实现后接入 verify | ❌ 仅 toy | `crates/wb_headless/tests/sim_driver.rs` 或新 `determinism.rs`；`verify.mjs replay` | 1T==8T 逐字节一致；默认测试 ≤1 s；进 stage-04 不空转 |
| C6 | **跨平台金值 L2**：把 `strict` 版 goldens（gen_golden/wire/save 金值）在 windows-latest 上设阻断或至少把 stage-09 windows 从 `continue-on-error` 提级观察；新增跨平台金值汇总测试 | 🟡 nightly 非阻断 | `ci.yml` stage-09 | windows job success；gen_golden 512/1024 与 ubuntu 一致 |
| C7 | **perf harness 合入与噪声治理**：合 `feat/i6-perf-regress`（036b4bd）后在 main release 重跑 32 指标；先 `continue-on-error` 观察 1–2 轮；CI runner 噪声大（本轮共享负载 t15 慢 7.7×）建议用 `PERF_REGRESS_NOISE_TOLERANT=1` 或放宽倍数再收紧 | ❌ 未合 | 分支 + `docs/benchmarks/thresholds.json` + `ci.yml` perf-regression | 32 指标有基线；0 regression；报告 artifact |
| C8 | **覆盖率与变异基线（HB-068）**：引入 `cargo-llvm-cov`（dev-only）产一次 `--summary-only` 基线 + 0% 模块清单；夜间 `cargo-mutants --in-diff`（内核 crate，不设门槛） | ❌ 无 | `docs/TESTING.md` §7、CI 夜间可选 | 有基线文件；每轮可对比；不设百分比门槛 |
| C9 | **8 个 bench ignored 的夜间入口**：`nightly-ignored` 扩为按白名单 crate 跑 `--ignored`（或单独 `bench-ignored` job，release，continue-on-error），避免 bench 代码腐化 | ❌ 只 wb_world | `ci.yml` nightly-ignored | 13/13 runtime ignored 有入口；失败通报不阻断 |
| C10 | **`verify_all` 硬化（HB-059/065）**：必需项 SKIP→FAIL/`PASS_WITH_SKIP`、WARN 预算；新增 `game.deps_gate`/`game.unsafe_scan`/`game.ci_status`/`game.perf_regress_ready`/`game.golden`/`game.verify_v0`；`--with-cargo` 命令加 `--no-default-features` | ❌ | `workspace/scripts/verify_all.mjs` | 必需 SKIP=0；game.* 全 PASS；gate 语义明确 |
| C11 | **测试卫生门禁（GR-16/GR-44）**：`check_layering` 将 `#[allow]` 无 reason 升 WARN/FAIL（当前 13 处无 reason）；`#[ignore]` 必带 reason 已满足（14/14）；`#[test]` 计数 ratchet | 🟡 | `check_layering.mjs` LAY-ALLOW-02 / LAY-TEST-01 + `verify_all` | allow 无 reason=0；ignore 无 reason=0；测试数不降 |
| C12 | **`bevy_view` 编译检查**：CI 加 `cargo check -p wb_app --features bevy_view --locked`（不跑 GPU）或 nightly 观察；同时让 runbook G2/G3/G8 与 CI 统一 `--no-default-features`（或显式两套） | ❌ | `ci.yml` + runbook §5.1 | 0 warning 可编译；命令口径一致 |
| C13 | **TESTING/文档同步**：`docs/TESTING.md` v1.5（2221 测试、无 blake3、`bevy_view` 默认开、`longrun/soak` 已实现、verify_v0 已入 main 且未接线、`--strict-skip`/空转 job/known gaps）；runbook §5.2 删「默认 feature 关」 | ❌ 4 处过时 | `docs/TESTING.md`、`game_merge_runbook.md` | 0 漂移（可加 GR-34 脚本校验命令存在性） |
| C14 | **台账刷新与报告补全**：补 `merge-fix-patrol-d-r2` 报告；更新 `VERIFY_ALL_STATUS.md`、`game_merge_status.md`、`ARCH_HEALTH_PATROL_LEDGER.md`（ed70654/f67303a、H-59 更正）；`verify_all --fast` 耗时优化（notes 检查缓存/复用） | ❌ | 上述文件 | 台账=main；报告含 G 矩阵 + CI 状态 |

---

## 5. 问题清单

### 5.1 P0（当前未关闭 1 条）

| ID | 问题 | 证据 | 建议处置 |
|---|---|---|---|
| **P0-R3-1** | **文档仓统一门禁 `verify_all --fast` 在 main FAIL（exit 1）**：`arch.layering` 报 `LAY-DEP-03` P0「wb_app 的 default feature 启用了 bevy（必须默认关闭）」——`wb_app/Cargo.toml:48 default=["bevy_view"]` 为 D44/可玩构建裁决（`a074593` 01:37 合入），`check_layering.mjs:623-624` 未同步；`fix/patrol-e-r2`（6362339）只同步了白名单/禁止边；`arch.gate_config` 未覆盖该规则而报 diff=0 | `verify_all_fast.json`（total 37 / PASS 26 / FAIL 1 / WARN 0 / SKIP 10 / gate FAIL / exit 1；`arch.layering` P0=1 WARN=65 head=9933317a3）；`check_layering --json`（head=f67303a，dirty=false，P0=1 同项）；`crates/wb_app/Cargo.toml:48`；`workspace/scripts/check_layering.mjs:623-624` | 改 `check_layering` LAY-DEP-03：允许 `wb_app` 的 `default` 含 `bevy_view`（与 D44/`ci.yml` 注释一致；仍禁止其他 crate 或非 optional bevy）；把 default-feature 规则加入 `arch.gate_config`；复跑 `verify_all --fast` 应为 27 PASS/0 FAIL gate PASS；更新 runbook G10 |

### 5.2 P1（新 3 条 + r2 遗留 1 条）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-R3-1** | **红灯合并进入 main：`9933317`（merge fix/patrol-d-r2，03:43:49）9 条测试失败**，`ed70654`（04:05:58）修复；`merge-fix-patrol-d-r2-2026-12-18.md` 于 04:15 补写（如实记录 9 失败 + 语义适配 + 最终态 `ed70654` 的 G1–G9）——即 runbook §5.1 G3/G9 是**合并后补跑**而非合并前阻断（`9933317` 未过 G3）；ledger 仍停 `9933317` 且 H-59 记 FIXED；根因是语义合并（T1 seg v2 载荷布局 × patrol-d-r2 的 save/meta 改动）后 `state_payload_meta` 读旧布局、测试偏移未更新 | `test-nodefault.log`：2210 passed / 9 failed / 15 ignored，失败 `sim_save` 2、`sim_driver` 4（`Sim(Decode("target_tick exceeds MAX_RESTORE_TICKS"))`）、`session_root` 3；`git show ed70654`（4 文件 +21/−9：`state_payload_meta` 读 v2 布局、`sim_save.rs` 偏移 93→140、`session_root.rs` 偏移）；`synthesis/ops/merge-fix-patrol-d-r2-2026-12-18.md` §2/§3（报告自述「合并后门禁暴露」、9 项失败、ed70654 修复、G1–G9；tag `impl-fix-patrol-d-r2-v1` → ed70654） | 补写/回填完成，但需把 G1–G4/G9 变成**合并后自动步骤**（在 9933317 这样的合并结果上直接失败并自动 `reset`/修复后再合并，而非人工发现后补适配再 push）；ledger 更正 H-59 并登记 `ed70654`/`f67303a`；保留并扩展 WSIM v2 布局的 meta/偏移契约测试防再漂 |
| **P1-R3-2** | **`verify_v0.mjs` 验收脚手架在 main 上 FAIL 且未接任何门禁**：`--skip-cargo --quick` exit 1（stage E `E.capture_compare`：`wb_app --screenshot-script v0` 被拒 `expected hud\|screens`；`tests/screenshots/v0/` 0 张）；11 项 PENDING 依赖 V0-08 slice-run、CLI `--save/--load`、`wb_app --soak`、`docs/benchmarks/thresholds.json`+`perf_regress.json`；`verify_v0` 未被 ci.yml/verify.mjs/verify_all 引用 | `verify_v0_quick.json`（overall FAIL exit 1；stages A SKIP/B PENDING/C PENDING/D PENDING/E FAIL/F PENDING/G PENDING；totals 4 PASS/1 FAIL/1 WARN/11 PENDING/3 SKIP；capabilities `scenario_runner_wired=false`、`app_flags.soak=false`、`headless_flags.save/load=false`）；`node --test verify_v0.test.mjs` 29/29；grep 无引用 | 对齐 `--screenshot-script`（wb_app 增 `v0` 脚本或 verify_v0 探测 `hud\|screens`）；补/改 `tests/screenshots/v0/` 规范基线；将 `verify_v0 --json` 接入 `verify.mjs --full` 的 `v0` 阶段与夜间 job（或 verify_all `game.verify_v0`）；在 `V0_INTEGRATION_WIRING_PLAN`/台账登记 PENDING 依赖清单 |
| **P1-R3-3** | **CI 提交级 3 个阻断 job 空转 + `--full` 新增长跑阻断风险 + scenario 探针过时**：`stage-03/04/06`（validate-content/replay/gen-golden）因无子命令 SKIP→exit 0（`ci.yml` 无 `--strict-skip`、不消费 `summary.result`）；`--full` 现含真实 `longrun`（512² 20k×3 + 32k ticks，driver auto，预算 2/4 ms）且 stage-10 阻断（共享 runner/负载噪声风险；本轮负载下 heavy t15 gen 0.89→6.80 s）；`verify.mjs` scenario 阶段只探 `demos/`，而 `crates/wb_headless/scenarios/{v0_slice,first-minute}.ron` 存在且 `--driver sim` 可跑（legacy runner） | `verify.mjs:998-1017`、:1425-1426；`ci.yml` stage-03/04/06/09/10；`verify-fast2.json`（SKIP validate-content/replay/scenario）；`ls crates/wb_headless/scenarios/`；`wb_headless list`（subcommands 无 validate-content/replay/gen/fault） | 必需阶段用 `--strict-skip` 或能力断言（缺子命令应 FAIL/显式待办登记而非绿）；scenario 阶段改用仓内场景文件 + `--driver sim`；stage-10 的 longrun 先 `continue-on-error` 观察一轮并记录 p95/p99，再决定阻断；实现 `replay`/`gen`/`validate-content`/`fault` 后各 stage 自动转真门禁 |
| P1-R2-3（遗留） | perf 回归 harness 未合 main（`feat/i6-perf-regress` 036b4bd；main 无 `perf_regression.rs`/`thresholds.json`；CI perf job 与 verify.mjs 均 SKIP） | 见 §1.1 / §3.1–3.2 | 合分支 → main release 复测 32 指标 → 观察 1–2 轮 → 转阻断（C7） |

> 说明：P1-R2-4（1T vs 8T/跨平台/CLI 子命令/bench ToyDriver）仍为部分，归入 §1.1 与 §4 C5/C6/C8。

### 5.3 P2（8 条）

| ID | 问题 | 证据 |
|---|---|---|
| P2-R3-1 | `#[allow]` 缺 reason 回退 **13 处**（10 处 wb_app 新代码 + `wb_save/tests/session_roundtrip.rs:1403`、`wb_sim/src/chronicle/recorder.rs:881`、`wb_world/examples/bench_ecol.rs:150`）；`check_layering` 只计数不校验 | §1.2 P2-R2-1；全仓 59 处 allow，46 有 reason/注释，13 无 |
| P2-R3-2 | `docs/TESTING.md` v1.4 过时（约 1700+ 测试 / blake3 1.8.9 / bevy_view 默认关 / longrun 等待实现 / verify_v0 仍在 worktree） | `docs/TESTING.md` 行 6、271-277；实测 2221 测试、12 第三方、default 开、longrun 已实现、verify_v0 已入 main |
| P2-R3-3 | 8 个 bench ignored 无 CI 入口（blake3/audio/timeline/chronicle/econ/poli/story/wx；nightly-ignored 只 wb_world）；14/14 ignore 带 reason（✓） | §2.3；`ci.yml` nightly-ignored :366-381 |
| P2-R3-4 | 台账滞后/失真：`VERIFY_ALL_STATUS.md` 14:50Z（36 项）；`game_merge_status.md` 53b5d43；`ARCH_HEALTH_PATROL_LEDGER.md` 9933317 且 H-59 FIXED 未反映 9933317 红灯 | §3.5 |
| P2-R3-5 | 卫生余项：TODO 67（v0.3 34）；命名前缀 50.9%（1127/2215）；`wb_headless/tests` 4 份 `test_dir/tmp_dir`；dupTypes 40（watchlist 22）；oversized 118 | §2.5 / §1.2 |
| P2-R3-6 | `verify_all --fast` 233 s（6 个 notes 检查 ~200 s）；`--with-cargo` 4 个 cargo 命令缺 `--no-default-features`（default 开 bevy 后会编 Bevy）；runbook G2/G3/G8 同漂移、§5.2 仍写「默认 feature 关」 | §3.3、§3.5；`workspace/scripts/verify_all.mjs` `checkCargoGates`；`game_merge_runbook.md:92-101,108` |
| P2-R3-7 | CI 治理余项：阻断级仅 ubuntu（windows 仅 stage-09 非阻断）、nextest continue-on-error、无 deny/audit/machete、无 bevy_view 编译 job、stage-07 仅手动 | §3.2 |
| P2-R3-8 | 运行环境：E 盘反复写满（04:19 仅 375 MB）致 `verify.mjs --fast` ENOSPC / `wb_app` save 测试 `os error 112`；cargo `页面文件太小 (os error 1455)`；20+ `E:\rust\target-*` 并存 | 本轮日志；建议主进程定期清理旧 target/配额（本轮已清理自有 `E:\rust\target-patrol-e3`，剩余日志 38 MB） |

### 5.4 Top 5 立即补项

1. **修 P0-R3-1（check_layering LAY-DEP-03 × D44 default bevy_view）**：更新规则 + `arch.gate_config` 增加 default-feature 断言 + runbook G10；复跑 `verify_all --fast --no-write` 应为 **27 PASS / 0 FAIL / 0 WARN / 10 SKIP → gate PASS**。这是当前唯一使文档仓统一门禁为红的问题。
2. **收口 P1-R3-1 的制度缺口**：`merge-fix-patrol-d-r2` 报告已于 04:15 补写（如实记录 9 失败 + `ed70654`）；下一步把合并后 G1–G4/G9 变成 **merge runner 自动强制步骤**（在合并结果上直接失败即回滚/修复后再合，不推送红灯提交）；报告增加 CI 状态/「离线未验」字段；更正 ledger H-59 并登记 `ed70654`/`f67303a`；保留 WSIM v2 布局 meta/偏移契约测试。
3. **收口 P1-R3-2（verify_v0）**：对齐 `--screenshot-script` 名称与 v0 基线目录；接入 `verify.mjs --full`/夜间/`verify_all`；把 11 项 PENDING 的依赖任务（V0-08 slice-run、V0-03 CLI `--save/--load` 或 scenario 内 Save/Load 断言、`wb_app --soak`、thresholds.json/perf_regression）写入 V0 接线计划与台账。
4. **处理 P1-R3-3（CI 空转/长跑风险/scenario）**：stage-03/04/06 用 `--strict-skip` 或能力断言；`verify.mjs` scenario 改用 `crates/wb_headless/scenarios/*.ron` + `--driver sim`；stage-10 longrun 先观察一轮；合 `feat/i6-perf-regress` 并复测阈值；补真实内核 1T vs 8T 测试。
5. **卫生与一致性**：修 13 处 allow reason；`docs/TESTING.md` v1.5 与 runbook 命令口径同步（`--no-default-features`）；刷新 `VERIFY_ALL_STATUS.md`/`game_merge_status.md`/`ARCH_HEALTH_PATROL_LEDGER.md`；关注 E 盘 target 清理与 pagefile。

### 5.5 复检指标表

| 指标 | r2 快照 S2 `1f5be7e` | r2 终态 `7b1268b`（fix/patrol-e-r2） | r3 S1 `9933317` | r3 S2 `ed70654`（验证快照） | r3 S3 `f67303a`（最新观测） | 目标/阈值 |
|---|---|---|---|---|---|---|
| cargo test（no-default-features） | —（default 1701/0/12，57 行） | 2006 / 0 / 15（67 suites） | **2210 / 9 / 15**（75 行） | **2221 / 0 / 15**（76 行） | 未重跑（+423 行 hardening） | failed=0；ignored 全带 reason |
| cargo test（default features） | 1701 / 0 / 12 | 2006 / 0 / 16 | 未跑 | 未跑（默认 bevy 开） | — | 可选；CI 用 no-default |
| `cargo fmt --check` | exit 0 | exit 0 | exit 0（verify） | exit 0 | — | 0 |
| `clippy -D warnings`（no-default） | exit 0 / 0 warn | exit 0 | —（编译红已修） | exit 0 | — | 0 warning |
| `cargo doc -D warnings`（no-default） | exit 101（sys.rs:211） | exit 0（两种 feature） | — | **exit 0**（1m51 s） | — | exit 0 |
| heavy `full_stack --ignored` | 2 passed（1.27 s） | 2 passed | 未跑（先红） | **2 passed**（2.16–8.61 s，负载敏感） | — | 2 passed |
| `check_deps_gate.sh` / `check_unsafe_scan.sh` | exit 0 / 0 | 0 / 0 | 未跑 | **0（3.2 s）/ 0** | — | 0；D44 三面一致 + 第 4 面（P0-R3-1） |
| `verify.mjs --fast` | 未合 | PASS_WITH_SKIP exit 0 | — | **PASS_WITH_SKIP exit 0**（4 PASS/3 SKIP，119.3 s） | — | 必需 SKIP=0（待 C4） |
| `verify_all --fast --no-write`（docs） | 25 PASS / 0 FAIL / 1 WARN / 10 SKIP → PASS | worktree：26 PASS / 0 FAIL / 1 WARN / 10 SKIP → PASS | **26 PASS / 1 FAIL / 0 WARN / 10 SKIP → FAIL exit 1** | 同（Cargo.toml 未变） | 同（check_layering P0=1,WARN=65） | FAIL=0，`arch.gate_config` PASS；目标 27 PASS |
| `arch.layering`（check_layering） | P0=0 WARN=71 | P0=0 WARN=72；unwrap 2/expect 19/panic 2；allow 42/49 | P0=1 WARN=65；unwrap 0/expect 4/panic 0；allow 57 | 同 | P0=1 WARN=65（head f67303a，dirty false） | P0=0；allow 无 reason=0 |
| 测试数量/行数 | 1701（13 crates） | 2006 | 2219（名义） | 2221 + 22 doctest | — | 不降 |
| verify_v0 | staged 未提交 | staged/未接线 | 已入 main | self-test 29/29；quick **FAIL exit 1**（E） | — | 无 FAIL、无 PENDING 或逐项依赖登记；接入夜间/verify |
| perf harness | 分支未合 | 分支未合（hook） | 分支未合 | 分支未合；`--only perf-regress` SKIP | — | main 有 harness + 观察 job |
| 1T vs 8T 真实内核 | 缺 | 缺 | 缺 | 缺（仅 toy `cli.rs:437`） | — | 有测试且一致 |
| ignored 带 reason / 有 CI 入口 | 12/12 + 1 cfg；10 bench 无入口 | 14/14；8 bench 无入口 | 14/14 | 13 runtime + 2 doc = 15；8 bench 无入口 | — | 100% 有入口（C9） |
| 合并报告 G 矩阵 | 多数缺 | runbook G1–G10 落盘 | **9933317 合并提交 G3 红（9 failed）** | `merge-fix-patrol-d-r2` 04:15 补写（G1–G9 于 ed70654） | `merge-hardening-s-batch-1` 报告：G1–G9 于 f67303a，2221/0/16（default） | 每合并有报告 + G1–G10 + CI 状态；合并结果上自动阻断红灯 |

---

## 附录 A：复跑命令（只读/仓库外产物）

```bash
# 1) 干净快照（仓库外）
mkdir -p /e/rust/patrol-e3-out/snap && cd "E:/新worldbox项目调查/game" \
  && git archive <sha> | tar -x -C /e/rust/patrol-e3-out/snap
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' \
       CARGO_TARGET_DIR='E:\rust\target-patrol-e3'
cd /e/rust/patrol-e3-out/snap
cargo test --workspace --locked --no-default-features --no-fail-fast     # ed70654: 2221/0/15
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked
cargo test -p wb_headless --test full_stack --locked -- --ignored --nocapture   # 2 passed
bash scripts/check_deps_gate.sh && bash scripts/check_unsafe_scan.sh
node scripts/verify.mjs --fast --json --out E:/rust/patrol-e3-out/vout-fast2
node scripts/verify.mjs --only deps,test,docs,perf-regress --json --out E:/rust/patrol-e3-out/vout-x
node scripts/verify_v0.mjs --skip-cargo --quick --json --out E:/rust/patrol-e3-out/v0-out
node --test scripts/verify_v0.test.mjs                                  # 29/29
# 2) 文档仓统一门禁（只读）
cd "E:/新worldbox项目调查/参考项目"
node workspace/scripts/verify_all.mjs --fast --no-write --json
node workspace/scripts/check_layering.mjs --json
```

## 附录 B：只读声明、清理与局限

- 未修改 `E:/新worldbox项目调查/game` 任何文件、未 stage/commit/push、未改 `.git`；巡检期间观察到 main 工作树曾出现 3 个未提交修改（`wb_headless/src/sim_save.rs`、`wb_sim/src/session/save.rs`、`wb_sim/tests/session_root.rs`，04:0x，随后以 `ed70654` 提交），我未触碰；全部测试基于 `git archive` 快照。
- 产物仅写仓库外 `E:/rust/patrol-e3-out/`（快照、日志、JSON；约 38 MB，保留作证据）；`E:/rust/target-patrol-e3`（6.6 GB）已于巡检结束按 D20 清理（E 盘曾写满）。未读取 `repos/`，未改 docs 仓既有文件（仅新增本报告、`-SUMMARY.md` 并追加 `INBOX.md` 1 条）。
- 局限：① main 高频推进（`9933317`→`ed70654`→`f67303a`），S3 `f67303a` 仅做 `check_layering`/文档静态读，未重跑 cargo 测试；其后 `merge-hardening-s-batch-1-2026-12-18.md` 报告记录 `f67303a` default features 下 G3 = 76 bins、2221 passed / 0 failed / 16 ignored（与本轮 S2 no-default 2221/0/15 一致，差 1 为 cfg-gated screenshot），可作旁证（未由本巡检独立复跑）；② 未联网，GitHub Actions 最新 run 状态未知，CI 结论为静态审查 + 本地等价复跑；③ 只跑 `--no-default-features`（CI 口径），默认 feature/`bevy_view` 与 `verify.mjs --screenshots`、`--full`（bench/longrun/verify-notes）未实跑；④ `verify_all --with-cargo` 未跑（会触发 Bevy 编译，且 `arch.layering` 已 FAIL）；⑤ 覆盖率为测试密度代理，无 llvm-cov 基线；⑥ 运行期间 E 盘写满/页面文件不足引发一次 `verify.mjs --fast` 假失败（ENOSPC），已在空间恢复后复跑通过并记录；⑦ 巡检窗口内并发子进程新增了 `merge-fix-patrol-d-r2`/`merge-hardening-s-batch-1` 等报告，本报告已按其 mtime 与内容更新（04:15 / 04:38）。

> 报告生成：2026-12-18 04:4x（+08:00）；验证快照 main `ed70654`；截稿时 main `f67303a`。
