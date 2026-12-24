# V0 验收复测（任务 `verify-v0-rerun`）：verify_v0 @ main `6ce60fb`

> 子进程 `verify-v0-rerun`（只读实测）｜2026-12-21 06:48–07:40（UTC+8）｜被测快照：`game` main **`6ce60fb3c865d9babf50c61ed2009653282a041d`**（`merge(powers): V0-T6b powers e2e onto main`，06:44:37 +0800）；detached worktree `game-worktrees/verify-rerun`（dirty_files=0），`CARGO_TARGET_DIR=E:\rust\target-verify-rerun`，收尾已删 worktree 与 target。跑动期间 main 前进到 `790bd4c`（robustness-port），未评估。
> 被测脚本：`scripts/verify_v0.mjs` @ `6ce60fb`（最后改动 `d2f0531` `fix/verify-v0-calibration` 合并；sha256 `1190e0e8…3d2f`）；`--self-test` 38/38 pass。
> 对比：`tmp/recovery/VERIFY-baseline.md`（@`9dc0e00`）、`synthesis/qa/verify-v0-live-run.md`（@`9933317`）。详版：`E:/新worldbox项目调查/tmp/recovery/VERIFY-rerun-6ce60fb.md`；证据副本：`synthesis/qa/verify-v0-rerun-2026-12-21/`。

## 0. 一页速览

**`overall=FAIL`、exit 1、`complete=false` 不变；失败组成换了：**

| 运行 | 命令 | overall / exit | 阶段 (7) | 检查 (20) | wall |
|---|---|---|---|---|---|
| run 1 | `node scripts/verify_v0.mjs --skip-cargo --json --out …/verify-rerun-out --target-dir …`（release 二进制，`cargo build --release -p wb_headless -p wb_app --locked` 2m13s） | FAIL / 1 / complete=false | PASS 1(D) / FAIL 3(C,E,F) / PENDING 2(B,G) / SKIP 1(A) | **PASS 8 / FAIL 3 / WARN 1 / PENDING 5 / SKIP 3** | 10m59s（duration_ms 659,131） |
| run 2 | `node scripts/verify_v0.mjs --json --out …/verify-rerun-out-full --target-dir … --timeout 1800`（含阶段 A；B–G 用 debug 二进制） | FAIL / 1 / complete=false | PASS 2(A,D) / FAIL 3(C,E,F) / PENDING 2(B,G) / SKIP 0 | **PASS 11 / FAIL 3 / WARN 1 / PENDING 5 / SKIP 0** | 15m8s（duration_ms 907,023） |
| baseline @`9dc0e00`（对照） | `--skip-cargo`（dev）/ 全量 | FAIL / 1 | SKIP 1 / PENDING 4(B,C,D,G) / FAIL 2(E,F)（全量 PASS 1(A)） | PASS 4 / FAIL 2 / PENDING 11 / SKIP 3（全量 PASS 7 / FAIL 2 / PENDING 11） | 24 s / 6m38s |

**仍 FAIL 3 项（run1/run2 同）**
1. **`C.dual_run` —— 假 FAIL（新）**：`metrics.hash=0x7bbc75138b2e4c94`、`hash_raw`、`checkpoints`（`0x64f41d364bfeaf21`/`0x71d12eca90173423`/`0x7bbc75138b2e4c94`）、`trace.jsonl` sha256（`0785ca301a65b64a`）两跑一致；唯 `events.jsonl` sha256 不同（`98ff999a…` vs `92bcd4d2…`）。逐行定位：905 行中仅 6 条 `AssertionPassed`（`artifacts_{metrics,trace,events,asserts,manifest}`、`save_file_written`）的 `detail` 写了 `checked \`<out>/headless/run1/…\`` vs `run2`（`crates/wb_headless/src/scenario_runner.rs:909` `candidate.display()`）；路径归一后两份 events.jsonl 逐字节相等。**V0-P16 确定性实际成立**。
2. **`E.capture_compare` —— 基线过期（FAIL 原因换置）**：`wb_app --screenshot-script v0 --screenshot-dir <out>/screenshots/current` 被接受、exit 0，成功采 10 张（1280×720，各 3,687,468 B；release≡debug 逐字节一致）。但入仓 `tests/screenshots/v0/*.png` 10 张仍是 `8190d5b`（02:45 shots-baseline-v0 旧渲染）录制；`7ad0725`（05:01 app-stack：真实资产 + daynight 单 pass 光照 + lit palette）后渲染已变 → **10/10 超容差**（阈值 ≤2 / ≤0.5% / ≤2）：01 `3.213%/MAD 3.78`、02 `1.863%/2.45`、03–10 `changed 93.8–95.1%`、MAD 16.85–69.12。`INTEG-app-stack.md` §63/§83 已自注「重录待做」；`feat/shots-rebaseline` worktree 在 `6ce60fb` 已就位（干净）。`E.baselines_present` 与 `E.baseline_validation` 已 PASS（10/10 规范基线）。
3. **`F.app_soak` —— 真 FAIL（新；PENDING→FAIL）**：`wb_app --soak 600 --metrics … --seed 3271 --size 1024` 已实现并实跑（exit 0，wall 600 s）。run1（release，并发负载）：**FAIL** — `step_ms p95 18.6117 > 4`、`rss_growth 144.328 MiB > 128`；`fps p95 96.46` PASS（p50 55.52）、`peak_rss 228.625` PASS、panic 0/errors 0、ticks 6086/6000；`story_events=425,310`；world_mem 16.95→125.87 MB。run2（debug）：**FAIL** — `step p95 10.8049 > 4`、`rss_growth 86.172` WARN(>64)、`fps p95 70.84`（p50 51.53）、`ticks_completed 5237 < 6000`、story 316,041。独立 release 探针：30 s FAIL（step p95 4.2768，p50 0.229，story 6,612）；90 s FAIL（step p95 4.9528，p50 0.490，story 30,265，growth 20.21，fps p95 140.5）；30 s debug PASS（step p95 3.51，fps 73.4）。→ step 随 `story_events` 线性增长（`tick_story` 日志/调度，`crates/wb_sim/src/story/mod.rs:474`），600 s 口径必 FAIL。

**PENDING 5 项（run1/run2 同）**：`B.scenario_run`、`B.first_minute`、`G.budget`（**均为假 PENDING**，脚本 `scenario_runner_wired=false` 误判，见 §2）；`G.perf_regress`（分支检查过时 + harness 2 项回归）；`C.save_resume_hash`（CLI 无 `--save/--load`，设计如此）。

**相对 baseline 的转 PASS**：`A.test` **2550 passed / 0 failed / 16 ignored / 92 二进制**（2262→2550）；`B.scenario_run` 实质（exit 0，**19/19 断言 pass**，hash `0x7bbc75138b2e4c94`，pop 35，births 63，deaths 14，powers 6/refused 2，`save_load_roundtrip=identical` world_hash `ea484112d61e9fd3…`）；`B.first_minute` 实质（exit 0，**13/13 pass**，hash `0x4c05532461850d52`）；`D.da06_assertion`/`D.save_artifact`/`D.preserved_state` PASS（3 个 WBSV：5,739,189 / 5,739,189 / 2,206,658 B，magic WBSV；pop 35、events 905）；`E.baselines_present`/`E.baseline_validation` PASS；`F.longrun` **FAIL→WARN**（run1 release 并发 p99 2.0122、p95 0.689、over 21；run2 debug p99 2.2708；**独立空闲 release 3/3 PASS**：p99 0.9137/0.8757/0.8242、p95 0.3477/0.3142/0.3110、max 10.32/6.45/6.45、over 5、gen 174.9–175.7 ms、hash `0x22bce22297f4b708`）；`G.thresholds` PASS（v1.1，32 项，source 32/32 在）。`G.longrun_thresholds` PASS 不变。`A.fmt`（6.4 s）/`A.clippy`（23.5 s，0 warning）PASS。
**仍 PENDING/待修**：`G.perf_regress`（见 §3-4）、`G.budget`（反事实 FAIL：1024² 场景 step p95 2.31 PASS / step p99 138.36 > 8 FAIL / `peak_mib=0.0` 缺失 / save 5.74 MB PASS；受 tick0 bootstrap、@120/@240 存档与并发负载影响，非稳态）、`C.save_resume_hash`。

**自检**：`node scripts/verify_v0.mjs --self-test` → 38 tests / 38 pass。

## 1. 关键根因（证据锚点）

- **B/G 假 PENDING**：`scripts/verify_v0.mjs:905-908` 在运行期 help 存在时 `hasScenarioRunnerWired = /built-in scenario files/.test(headlessHelpText)`；`crates/wb_headless/src/cli.rs` USAGE 已无该字样（`4b2915a` T7 port 重写 USAGE 丢失；`git log --all -S "built-in scenario files"` 仅 `c9acc18`/`3476767` 含）。静态 `real_scenario=true`（`real_scenario.rs` 存在、`cli.rs:19` `use crate::real_scenario::{RealRunSpec, run_real_scenario}`、`cli.rs:1142` 调用、`--driver sim` 走 `run_real_scenario`）被运行期 `false` 覆盖；`detectLegacyRunner`（`verify_v0.mjs:1164`）`scenarioRunnerWired === false ? true` 直接判 legacy。metrics 实据：`not_evaluated=0, pending_requirements=0, legacy_detail=0`；`detectLegacyRunner(metrics,{scenarioRunnerWired:true}).legacy=false`、`classifyAssertions` 19 pass/0 fail/0 pending。run1 实测 `--driver sim --scenario-file crates/wb_headless/scenarios/v0_slice.ron` exit 0、`status=pass`、`first_divergence=null`；`first-minute` exit 0；`asserts.txt` 尾行 `# summary: 19 passed, 0 failed, 0 pending (of 19)` + `[PENDING] screenshot@120:… requires wb_app capture`（仅非断言提示）。
- **C 假 FAIL**：同上 `scenario_runner.rs:883-912` `file_exists` 断言 detail `checked \`{candidate}\` (driver=real)`；run1/run2 同内容归一后相等（247,874 文本字节）；metrics.json 除 `assertions[4..8,18].detail` 与计时字段外全同。
- **E 基线过期**：见 §0-2；`INTEG-app-stack.md` §60/§63/§83；`dbc925c` 删 `crates/wb_app/tests/screenshots/` stray PNG；新鲜采集 sha256：01 `c3ec511d52383711`、02 `dc7185ffa5b62aaa`、03 `6ae33e1c83f04cd5`、04 `c73f01133c021c70`、05 `c564614ec60e3a07`、06 `8b0c5d5fbf841e85`、07 `fac692883700a2a6`、08 `fd735e77bdd6b26a`、09 `1e2157064ecdcfa7`、10 `ebad25a2a1f5c349`（证据 `verify-v0-rerun-2026-12-21/screenshots_current_sha256.txt` vs `baselines_sha256.txt`）。
- **F.app_soak**：`crates/wb_app/src/soak.rs`（固定 60 Hz 步进，`last_tick_ms` 采样；`wb_app --soak` 已由 `feat/app-soak` 合入，`app_flags.soak=true`，无需 bevy）；600 s release `frame_ms p95 33.29`、`step_ms {p50 6.80, p95 18.61, p99 34.73, max 105.74}`、`tick_debt over 4783`、RSS 84.30→228.63 MiB、`mem_growth_proxy.world_mem_bytes 16.95→125.87 MB`。`story_event_count = inner.event_count()`（`wb_app/src/session/mod.rs:892`）随 `StoryState.log` 增长；`wb_headless longrun` 不经过 app 的 story log 增长路径，故无此问题。
- **F.longrun**：perf-spike（`94a9d82` light StateHash@50 + 增量地形 Merkle 缓存 + MacroLife 缓存）已解上次 FAIL；共享机并发时 p99 2.01–2.27 落 WARN（regular 2.0 余量 ~2×）。

## 2. 仍需处理 Top 5（→ 主进程裁决/派单）

1. **重录 `tests/screenshots/v0/` 10 张规范基线**（P0，不改 `LIMITS`）：用当前 `wb_app --screenshot-script v0 --out tests/screenshots/v0 --seed 3271 --size 1024`（`feat/shots-rebaseline` worktree 在 `6ce60fb` 已就位）重录并同步 `tests/screenshots/v0/README.md` 的 sha/色数数字，复核 07_power_effect（T6b 后效果）；顺手清理/标注旧 flat 17 张。之后 `E.capture_compare` 预期 PASS（新鲜采集 10/10 双跑逐字节一致）。
2. **校准 `verify_v0.mjs`（2 处假阴性）**（P0）：① `scenario_runner_wired`：运行期 help 不含 `built-in scenario files` 时改认 `run_real_scenario`/`RealRunSpec` 或 `list` 的 v0 场景 token；更稳：`detectLegacyRunner` 不单凭 `wired=false`，以 metrics 实际计数/notes 证据为准；或 wb_headless USAGE 恢复 `(built-in scenario files: v0_slice, first-minute)`。修后 `B.scenario_run`/`B.first_minute` → PASS，`G.budget` 转实算。② `C.dual_run`：`scenario_runner.rs:909` detail 改相对路径/`<out>` 占位（推荐，events 可跨 out 目录比对），或 verify_v0 比对前归一 outDir。修后 `C.dual_run` → PASS。
3. **修 `F.app_soak` 性能/内存增长**（P0，业务）：`tick_story` 的 EventLog/调度/importance 评分随 story_events（~600–700/s）与时间增长 → 600 s step p95 18.6 ms、RSS +144 MiB；app 每帧 UI/世界场景重建放大了帧耗时（fps p50 55.5 release / 51.5 debug）。需 profile 并修（story 日志窗口化/按重要度裁剪、索引/调度去 O(n)、app 渲染缓存），再复测 600 s，保证 step p95 ≤ 4 ms、growth ≤ 64/128 MiB、fps p50 ≥ 60（ticks 跑满 6000）。
4. **`G.perf_regress` 判据过时 + harness 2 项回归**（P1，需裁决）：`PERF_REGRESS_BRANCH='feat/i6-perf-regress'` 非 HEAD 祖先（实际并入的是 `feat/i6-perf-regress-port`：`55dedbe`/`ecfd0ba` 在 HEAD 祖先）→ 永久 PENDING；应改判据（按 thresholds.json + `crates/wb_headless/tests/perf_regression.rs` 存在或 port 提交/分支）。`6ce60fb` release 实跑 harness（22.3 s，`PERF_REGRESS_OUT=…/perf_regress-6ce60fb.json`）：33 outcomes **31 pass / 2 regression / 11 noisy**：`wb_sim_command_sort_10k_ms` 2.022→2.5321（1.25×）、`wb_headless_cli_toy10k_wall_ms` 17.33→37.82（2.18×，受共享负载影响）；`thresholds.json port_notes` 已记 GEN_VERSION 2→3 / CommandKind 1→15 / D-10 漂移（基线仍 572a37c 旧中位）→ 按现行口径刷新基线或先降耗再空闲复测（GAP-P01）。
5. **`F.longrun` 余量 + `G.budget`/`C.save_resume_hash` 口径**（P2）：longrun 空闲 3/3 PASS 但 p99 对 regular 2.0 余量仅 ~2×（并发即 WARN；@400 全量 WBH2/存档点 max 6–10 ms）；`G.budget` 转实算后需定「场景 step vs 稳态 step」口径并修 `metrics.peak_mib=0.0`（真实驱动未填 RSS）；`C.save_resume_hash` 可接受维持 PENDING（D 已覆盖机械证据）或加 CLI `--save/--load`。

## 3. 诚实边界/局限

- run1 期间共享机有其它 agent 并发构建/soak（CPU load 8–100%）：release 600 s soak 的 step p95 18.61/growth 144.3 含并发放大（run2 debug 10.80/86.2 更低亦 FAIL）；独立低负载 30 s/90 s release 探针 step p95 4.28/4.95 仍 >4 且随 story_events 增长 → 方向不变，绝对值待空闲机复测。
- run2 的 B–G 用 debug 二进制（全量路径 `cargo build -q --locked -p wb_headless` 后 `findBinaryInTarget` 先取 `debug/`）；哈希/断言/截图与 release 逐位一致，性能数字不与 run1 横比。
- `G.budget` 反事实为脚本外 `evaluatePerfBudget` 手算；`perf_regression` 单次运行（11 noisy）。
- 未评估 `6ce60fb` 之后 main 的 `790bd4c`（robustness-port）。

## 4. 产物

- 详版：`E:/新worldbox项目调查/tmp/recovery/VERIFY-rerun-6ce60fb.md`
- 证据：`tmp/recovery/verify-rerun-out/`（run1：`v0_acceptance.json`=60,962 B、`logs/`、`headless/{run1,run2,first_minute}/` + `save/*.wbs`、`screenshots/current/`、`soak/`）、`tmp/recovery/verify-rerun-out-full/`（run2 + `logs/A.{fmt,clippy,test}.log`）、`tmp/recovery/verify-rerun-probe/`（3× longrun、30/90 s soak、`perf_regress-6ce60fb.json`+log）、`tmp/recovery/verify-rerun-build.log`；副本 `synthesis/qa/verify-v0-rerun-2026-12-21/`。
- 已清理：`game-worktrees/verify-rerun`、`E:\rust\target-verify-rerun`。
- Agent Note：`synthesis/qa/agent-notes/verify-v0-rerun/implemented/testing/2026-12-21-verify-v0-rerun.md`（verify-agent-note-tree / -format 结果见回执）。
