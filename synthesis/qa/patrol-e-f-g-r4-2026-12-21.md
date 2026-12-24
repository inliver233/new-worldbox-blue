# patrol-e-f-g-r4-2026-12-21 — 常设巡检 E/F/G 线 r4（测试与门禁 / 文档-契约-实现一致 / 需求覆盖与 UI 可替换）

> 子进程 `patrol-r4-efg-2`（续作；昨同名子进程 503 中断，证据在 `tmp/recovery/patrol-r4-efg-*`）。只读巡检：未改 game 源码与文档正文，未打印 token，未写 C 盘，未新建 worktree（沿用已有 `game-worktrees/patrol-r4-efg` 只读证据，`E:/rust/target-patrol-r4-efg` 为昨日子进程构建目录，本子进程未重建/未删除——清理归主进程）。
> **快照**：开工 `game main 7da4d06`（2026-12-22 01:14 观测）；巡检中 main 前进到 **`7fad606`**（`merge(app): onboarding port onto main … (feat/onboarding-port-2)`，01:19–01:32 观测，结论以 7fad606 为准，行号除注明外取 main 树）。已有 cargo 证据快照：`790bd4c`（test-790 / clippy-790 / layering-790）、`1f0f62d`（test-1f0 / clippy-1f0）、`b1728a5`（test-b172 / layering-b172 / v0-b）、`6ce60fb`（v0 / ci）。b1728a5 之后 main 仅 +v0flow-port（`7da4d06`）与 +onboarding-port-2（`7fad606`）两个 app 层合并（+715/−…，另 custody 已在 1f0f62d）——对 E/F/G 的既有结论不构成翻转。
> 交付：本报告 + `patrol-e-f-g-r4-2026-12-21-SUMMARY.md`（≤50 行）+ `tmp/recovery/PATROL-r4-e-f-g.md`（清单草稿）+ Agent Note `synthesis/qa/agent-notes/patrol-r4-efg/implemented/testing/2026-12-21-patrol-efg.md`。
> 编号：`ARCH-20261221-51…73`（接 A/B 01–19、C/D 20–50）。计数：**P0=0 / P1=11 / P2=12**（共 23；E 3/6，F 5/2，G 3/4）。
> **收尾尾注（2026-12-22 01:5x 观测，main 再前进到 `d9c08d6`）**：`d9c08d6`（01:41，`merge(app): HUD world_clock derives from single display_phase (D54 DR-3) … (feat/shots-rebaseline-2)`）仅改 `crates/wb_app/src/ui/mod.rs` +20/−8，**未重录 `tests/screenshots/v0/`**（`git diff --name-only 7fad606..d9c08d6 -- tests/screenshots` 为空）→ E.capture_compare 基线仍过期（ARCH-51 不变；重录待后续 shots-rebaseline-3，见 `merge-onboarding-port-2026-12-22.md` §遗留）。`synthesis/ops/merge-onboarding-port-2026-12-22.md` 已落盘：G3 **2648 passed / 0 failed / 17 ignored（98 suites；7da4d06 2630 → +18）**；当前 main `d9c08d6`、未合 **24**、tag **83**（ARCH-57/63/73 的计数按此滚动；结论不变）。`merge-onboarding-port-2026-12-22.md` 称作者未提交 Agent Note、`ONBOARDING-port.md` 仍 WIP、onboarding 截图 5×2 未入仓。

---

## 〇、结论速览

| 线 | 现状一句话 | P0 | P1 | P2 |
|---|---|---:|---:|---:|
| **E 测试与门禁** | 文档仓 `verify_all --fast` **gate PASS**（25 PASS / 0 FAIL / 2 WARN / 10 SKIP，22.3 s）；CI 已含 fmt/clippy/test/deps/unsafe/rustdoc/verify-v0/bevy-view-check（可选）7+1 jobs；main 测试 **2627 passed/0 failed/17 ignored @b1728a5 → 2630 @7da4d06（报告）→ 7fad606 测试 01:32 仍在跑**；**verify_v0 真跑仍 overall=FAIL exit 1**（E.capture_compare 基线过期 + G.budget P99 97.09 ms>8 + G.perf_regress PENDING；F.app_soak 仅 `--soak 30` 降档）；release 60 s soak verdict=FAIL（step p95 4.3556>4.0）；verify_all 仍无 game.* 检查 | 0 | 3 | 6 |
| **F 一致性** | R0 v0.3.2 ↔ 实现四表核心数值**逐项一致**（SystemId 73/73、69 分频、SAVE 23 段、WB_API_VERSION=2、WBH2）；**R0 未登记 16F/16G/16H 与 tag 9「16E 全系统表」8 系统**；**v0.4 草案（12-18 后未改）仍冻结错误 CommandKind 码值/「WB_API_VERSION 保持 1」/PowerHandler 签名**；game README/ARCHITECTURE 仍「I0」；game_merge_status/GAME_DEV 基线滞后；**D54/D55 未回填 directives.csv/ideas.json**（verify_all mismatch=2）；git 事实：main 7fad606、未合分支 25、tag 81、docs merge 报告 71 | 0 | 5 | 2 |
| **G 需求覆盖/可维护/UI 可替换** | GAME_DEV §7.1 计数与逐行解析**算术一致**（F 122/1/68+5、UI 14/0/17、ART 18/0/22、AUD 3/24/1、PLY 8/1/21）但**文字与行注停在 01bda43，其后 22 次合并未回填**；D43 冻结 24 条本体 0 违反（例外登记不全 + 25 未合陈旧分支待 triage）；D52 基本落地（缺 world_hash 一致性测试）、D53 未落地（无 replace_handler）、D54 部分（无 fx/ 粒子与 compose_frame/MotionScale）、D55 未落地；UI traits/registry 齐备但 chronicle/i18n 直引 `wb_sim`、app_shell 2714 行、theme 硬编码 | 0 | 3 | 4 |

**最关键 3 条**
1. **ARCH-20261221-51（E/P1，阻塞可玩）**：`verify_v0` 仍 FAIL（exit 1）——出口机械判据未过：E.capture_compare 10/10 超容差（基线过期，待 `feat/shots-rebaseline-2 @8782a17` 合入重录）、G.budget 1024² step P99 97.09 ms>8 ms、G.perf_regress 缺 perf_regress.json；F.app_soak 用 `--soak 30` 降档 PASS 而 release 60 s 实测 FAIL（ARCH-53）。verify_v0 未真实接入 CI 阻断（ARCH-52）。
2. **ARCH-20261221-60（F/P1，v0.4 发布阻断）**：`CONTRACTS-R0-v0.4-DRAFT.md` 自 12-18 00:43 未改——V04-48 CommandKind 写 0–14（Pause=0…Power=7）而 main 为 0x0001–0x000F（Power=1）；Q-05/Q-18/V04-49 写「WB_API_VERSION 保持 1」而 `wb_api/src/lib.rs:127 = 2`；V04-49 `PowerHandler::apply(&self,&mut dyn PowerHost)` 与实际只读 preview/resolve + `PowerHost` 在 `wb_sim::session::host` 不符；落地状态列大面积过期。r3 已报、未修，若照稿发布将冻结错误线格式判别码。
3. **ARCH-20261221-61 + 67（F/G P1）**：R0 v0.3.2 SAVE-16 只列 16A–16E，main 实际 `SUB_16F_SIM_RUNTIME=6 / SUB_16G_FAUNA=7 / SUB_16H_POWERS=8 / SUB_16E_SIM_SYSTEMS=9`（16E 撞名）+ `SystemDecoders::builtin()` 8 系统（econ/life/poli/ai/story/weather/fauna/powers，WBSS）无契约行；GAME_DEV §7.1 计数口径与行注停在 01bda43，T3/T4/app-stack/T6b/T7/art-pack/life-births/names/onboarding 等 22 次合并未回填，需按 7fad606 重算（见 §3.1）。

---

## 一、E 线：测试与门禁

### 1.1 文档仓 verify_all（`tmp/recovery/patrol-r4-efg-verify_all.log`，2026-12-21 06:50 运行；`synthesis/qa/verify_all_status.json` generated_at 2026-12-20T22:50:44Z）

- `node workspace/scripts/verify_all.mjs --fast` → **37 checks / 22.3 s / PASS 25 · FAIL 0 · WARN 2 · SKIP 10 → gate PASS（exit 0）**；`VERIFY_ALL_STATUS.md` gate=PASS（快照同）。
- PASS 关键项：notes.agents 27 / themes 20 / volumes 14（tree+format 各 PASS，archived 三项 SKIP fast）；audit.blueprint E0/W255（28/28 章）；state.json.* 9 项（themes=20, volumes=7, ideas=13, probes=180 done=155, blueprint phases=6, r1_chapters 25 all_done, ext_sources 4）；state.csv.*（directives 53 行、tasks 47、impl_tasks 122）；dir.qa_core 11/11、r2_deliverables 12/12、ideas_verdicts 13/13、contracts_r0 **v0.3.2**、prototype 19 dirs；`arch.gate_config` diffs=0（三套配置与 D44/D49 一致）；`docs.contracts_refs` tokens=3097 unresolved=0；`docs.extra_index_counts` 50/0。
- **WARN 2**：`arch.layering` P0=0 WARN=67（`tmp/recovery/patrol-r4-efg-layering-b172.json` @b1728a5：status WARN、crates 13、files 395、loc 315,395 / prod 268,606、pub_lines 15,953、unsafe 0、unwrap 0、**expect 1**、panic 0、allow_attr 76（prod 73）、todo 87、glob_reexports 13、hollow_edges 3、undeclared 0、dup 48（watchlist 22）、oversized 145（hard 56）、tests 1,863、ignored 17；findings 71 = P1 39 + P2 32）；`state.ideas_sync` ideas=13 verdicts=13/13 **mismatch=2**（I-11 status=exploring 但有 verdict；I-13 同）。
- SKIP 10：notes.*.archived ×3、audit.reports、audit.deep、docs.links_spotcheck（fast 模式）；cargo.fmt/clippy/test/doc 4 项需 `--with-cargo`（未启用）。
- **仍无任何 game 仓检查**（`workspace/scripts/verify_all.mjs` 无 `verify_v0` 引用、无 game.* 项）——r3 P1-R3-2 的「verify_v0 接入 verify_all」未做；r3 P1-R2-9「verify_all 覆盖不足」延续。

### 1.2 game CI 覆盖（`.github/workflows/ci.yml` @main，290 行）

- 触发：push main / pull_request main / workflow_dispatch（输入 `bevy_check`，默认 false）；`permissions: contents: read`；concurrency 取消 PR 旧跑；`env INSTA_UPDATE=no / PROPTEST_CASES=64 / RUST_BACKTRACE=1`。
- **jobs（9 个）**：`pin-toolchain`（读 rust-toolchain.toml，channel 1.100.1，components rustfmt/clippy，经 outputs 传给后续 job）、`fmt`（`cargo fmt --all -- --check`）、`clippy`（`--workspace --all-targets --locked -- -D warnings`，默认无 bevy）、`test`（`cargo test --workspace --locked`）、`deps`（`bash scripts/check_deps_gate.sh`，GATE-02）、`unsafe`（`bash scripts/check_unsafe_scan.sh`）、`rustdoc`（`cargo doc --workspace --no-deps --no-default-features --locked`，RUSTDOCFLAGS=-D warnings）、`verify-v0`（见 §1.4）、`bevy-view-check`（仅 workflow_dispatch + bevy_check=true）。
- 全部 `runs-on: ubuntu-latest`（Windows 无真实 CI）；无 nightly/ignored/bench/perf 回归 job；`verify_ci_local.sh` 本地镜像含 verify-v0 步骤。
- 观察：`test` job 无 `--no-fail-fast`，`clippy` 无 `--no-default-features`（D49 后默认已空，等价）；无 `nextest`（TESTING v1.4 所述 `nextest-optional` job 不存在）。

### 1.3 测试总数与门禁实测（main 快速推进）

| 快照 | 来源 | passed | failed | ignored | 说明 |
|---|---|---:|---:|---:|---|
| `6ce60fb` | `verify-v0-rerun`（docs 报告 §0） | 2550 | 0 | 16 | 92 二进制 |
| `790bd4c` | `tmp/recovery/patrol-r4-efg-test-790.log` | 2576 | 0 | 16 | 含 fmt exit 0 / clippy exit 0（`-790-gates.log`、`-clippy-790.log`） |
| `1f0f62d` | `patrol-r4-efg-test-1f0.log` | 2625 | 0 | 17 | fmt/clippy exit 0（`-1f0-gates.log`）；+custody 49 测试 |
| `b1728a5` | `patrol-r4-efg-test-b172.log` | **2627** | 0 | 17 | 83 `Running` 套件 + doctest（22 passed/2 ignored），96 条 `test result:` 行全 ok；clippy（1f0 后改动 3 crate）exit 0；deps exit 0；unsafe 0 命中 |
| `7da4d06` | `synthesis/ops/merge-v0flow-port-2026-12-21.md` G3 | **2630** | 0 | 17 | 97 suites；b1728a5 → +3（v0_flow 2 集成 + power_id_for 1 单测）；fmt/clippy/deps/unsafe exit 0 |
| `7fad606` | `synthesis/ops/merge-onboarding-port-2026-12-22.md` G3 | **2648** | 0 | 17 | 98 suites；7da4d06 2630 → +18（onboarding 集成 6 + 单测）；`-p wb_app` 199/0/0；作者未提交 Agent Note、截图 5×2 未入仓；`tmp/recovery/train-w5-test-onboard.log` 01:32 采时仍在跑（35 套件 703/0/4） |
| `d9c08d6` | `git log --first-parent 7fad606..main`（01:41） | — | — | — | `merge(app): HUD world_clock derives from single display_phase (D54 DR-3) … (feat/shots-rebaseline-2)`：仅 `crates/wb_app/src/ui/mod.rs` +20/−8，**未重录 `tests/screenshots/v0/`** |

- b1728a5 每 crate passed/ignored（suites）：wb_sim 823/6（19）、wb_world 339/3（4）、wb_headless 214/3（15）、wb_render 195/1（2）、wb_app 178/0（8）、wb_save 174/1（6）、wb_core 154/1（5）、wb_data 125/0（9）、wb_net 104/0（4）、wb_narrative 93/0（2）、wb_mod 80/0（5）、wb_path 72/0（1）、wb_api 54/0（3）、doctest 22/2。
- `#[test]` 源计数 @7fad606：2,642 处（含 cfg(test) 表驱动展开前的宏用例数，与运行数 2627–2630 量级一致）；`#[ignore` 27 处（运行期 17 ignored）。
- 17 ignored 构成（b172 日志）：8 个 bench（blake3 bench、audio_bench、timeline bench、chronicle_feed_bench、custody bench、econ_bench_suite、poli bench、story_bench、wx bench、edit bench —— 实为 10 项 `bench*`）、heavy 2（t15_heavy_1024_worldgen_save_roundtrip、t16_heavy_10000_ticks_dual_instance）、`perf_regression_vs_thresholds`、2048² 慢测 2（t22b_invariants_2048_seed、t3_gen_golden_2048_continent_seed_8191）、doctest 2（chronicle/recorder、fauna/v005）。均无 CI 入口（ARCH-56）。
- 旧日志说明：`patrol-r4-efg-test.log`（passed 2550 / failed 0 / ignored 16）为 `6ce60fb` 同期的 verify_v0 A.test 结果，与上表首行一致。

### 1.4 verify_v0 是否接入 CI / verify_all（r3 P1-R3-2）

- **CI：已接入（名义）**——ci.yml `verify-v0` job（`:210-258`）：`node scripts/verify_v0.mjs --skip-cargo --target-dir out/v0/empty-target --out out/v0 --json > out/v0.summary.json`，打印各阶段状态并上传 artifact（v0_acceptance.json/html、summary）。但 `runs-on: ubuntu-latest`、空 target、`--skip-cargo`、无 rust 编译、无预构建二进制：能力探测只走静态口径；`patrol-r4-efg-ci.json`（`--target-dir patrol-r4-efg-emptytarget`、空 out，模拟 CI）**overall=PASS_WITH_WARNINGS、exit 0、PASS 5 / FAIL 0 / PENDING 12 / SKIP 3**、duration 913 ms，stages：A SKIP、B–G 全 PENDING；脚本对「能力未就绪」诚实记 PENDING → exit 0。**结论：CI 绿 ≠ 验收通过**，真实 FAIL 只能靠本地带二进制跑出来（ARCH-52）。
- **verify_all：未接入**（见 §1.1）。
- **verify_v0 真实运行（带二进制）**：
  - `@6ce60fb`（release 二进制；`verify-v0-rerun-2026-12-21.md`）：overall FAIL exit 1；PASS 8 / FAIL 3（C.dual_run 假 FAIL、E.capture_compare、F.app_soak 600 s 真 FAIL）/ WARN 1 / PENDING 5 / SKIP 3。
  - `@6ce60fb` 之后合入 `fix/verify-v0-fix`（b1728a5）：修 C.dual_run（file_exists detail 去 out 目录）、B/G 假 PENDING（cli USAGE + detectLegacyRunner 现实证据）、G.perf_regress 改文件判据、C.save_resume_hash 接受场景内 DA-06 证据；`verify_v0.test.mjs` 42 条全过。
  - `@b1728a5` 实跑（`patrol-r4-efg-v0-b.json`，`--skip-cargo`，release target 已有 debug 二进制，`--soak-seconds 30`，out `patrol-r4-efg-v0out-b`）：**overall=FAIL exit 1 complete=false**；stages A SKIP / B PASS / C PASS / D PASS / **E FAIL / F PASS / G FAIL**；checks PASS 14 / FAIL 2 / PENDING 1 / SKIP 3；duration 54.1 s。
    - B.capability PASS（drivers toy/sim/real，builtin_scenarios=true，source runtime+static）；B.scenario_run PASS（19/19，hash 0x7bbc75138b2e4c94，1024² 240 tick，8.1 s）；B.first_minute PASS（13/13，hash 0x4c05532461850d52，512² 120 tick）。
    - C.dual_run PASS（hash/hash_raw + trace/events sha256 双跑一致）；C.save_resume_hash PASS（场景内 save@120 → load@121 → 续跑到 240 world_hash 逐字节一致 `ea484112…c1508`；注：headless CLI 仍无 `--save/--load`，flags save=false/load=false）。
    - D.da06_assertion / D.preserved_state（population=35、events=905）/ D.save_artifact PASS（3 个 WBSV 存档：2,206,658 B；5,739,189 B ×2，均 ≤8 MiB）。
    - **E.capture_compare FAIL**：10 张截图全部超容差（阈值 max_channel_diff ≤2 / changed ≤0.5% / MAD ≤2）：01_main_menu changed=3.213% MAD=3.78；02_new_world changed=1.863% MAD=2.4515；03_world_near_day changed=94.345% MAD=69.12；04 night 94.281%；05 mid 94.351%；06 far 94.185%；07 power 93.898%；08 observer 93.835%…（基线为旧渲染，待 `feat/shots-rebaseline-2` 重录合入）。E.baseline_validation PASS（10 张 1280×720 全 PASS）、E.baselines_present PASS（期望 10 张齐全）。
    - F.app_soak PASS（实跑 `--soak 30`：ticks 360/300、fps p95 74.53、step p95 3.5252、p99 4.5240、max 4.5982、peak_rss 96.4 MiB、growth 10.31、panic 0、errors 0、verdict=PASS）——**仅 30 s 降档**，非 V0-P14 的 600 s；F.longrun PASS（sim driver，2000/2000 tick，512²，P95 0.238 ms≤2、P99 1.0803 ms≤4、gate_eligible=true、panics 0）。
    - **G.budget FAIL**：1024² step_p95 0.9874≤4 PASS；**step_p99 97.0914 > 8 FAIL**；peak_rss_mib=null PENDING（metrics 缺该字段）；save_bytes 5,739,189≤8,388,608 PASS。G.perf_regress **PENDING**（`docs/benchmarks/thresholds.json` v1.1 32 指标 + `crates/wb_headless/tests/perf_regression.rs` 已就位，但无 perf_regress.json；查找 WB_PERF_REGRESS_REPORT / PERF_REGRESS_OUT / targetDir / repo target / out）。G.longrun_thresholds PASS（v1.1：512² P95≤2/P99≤4；1024² P95≤4/P99≤8）。G.thresholds PASS（32 指标，source 齐全）。
  - `@6ce60fb` 基线（`patrol-r4-efg-v0.json`，full 600 s soak，`--soak-seconds 600`，out `patrol-r4-efg-v0out`）：overall FAIL；stages A SKIP / B PENDING / C FAIL / D PASS / E FAIL / F FAIL / G PENDING；PASS 9 / FAIL 3 / PENDING 5 / SKIP 3，duration 626.8 s；scenario_runner_wired=false（旧脚本误判，b1728a5 已修）。
  - `verify_v0 --self-test`：@6ce60fb 38/38 → b1728a5 42/42（`merge-verify-v0-fix-2026-12-21.md`）。

### 1.5 release 60 s soak（`tmp/recovery/patrol-r4-efg-soak60-rel.json`，2026-12-21 07:50 于 `patrol-r4-efg` @b1728a5 release target）

```
wb_app.exe --soak 60 --metrics patrol-r4-efg-soak60-rel.json --seed 3271 --size 1024  (release 构建 1m18s exit 0)
wall_ms=60003.95 frames=8105 ticks=1350/600 fps_p50=135.73 fps_p95=142.11(p99 143.23)
step_ms p50=0.3126 p95=4.3556 p99=5.493 max=25.2949
tick_debt: regular_budget_ms=4.0 over_budget_ticks=81 total_debt_ms=133.5957 max_debt_ms=21.2949@tick1200
peak_rss_mib=100.711 rss_growth_mib=15.48 panic_count=0 errors=0
state_hash=df8a03fc63e98332 world_hash=30067415…8ea4 population 47 settlements 4 story_events 16148
gate_eligible=true gate_status=ELIGIBLE verdict=FAIL reasons=["step_ms p95 4.3556 ms > 预算 4.0 ms"]
```
- 对照：verify_v0 30 s 降档 PASS（step p95 3.525 ms）与 600 s @6ce60fb FAIL（step p95 18.61 / RSS 增长 144.3 MiB）。**60 s 已 FAIL（p95 超 4 ms 约 9%）**——soak 时长越长越差（story_events 累计增长与 step 耗时同向，见 verify-rerun）。`fix/soak-perf-fix @c878c8b` 未合 main；recovery 中 `soak-fix-after-60.out`（12-22 01:19，非 main 构建探针）：step p95 2.4984 / p99 3.2398 / max 33.18 / rss 99.9 / growth 14.54 / verdict=PASS —— 修复分支方向有效但需审校合入（ARCH-53）。

### 1.6 基线截图 / 阈值文件

- `tests/screenshots/v0/` 10 张 PNG + README（01_main_menu、02_new_world、03_world_near_day、04_world_near_night、05_world_mid、06_world_far、07_power_effect、08_observer_panel、09_chronicle_panel、10_save_load_panel；1280×720，每张 3,687,468 B）——**入仓基线过期**（E.capture_compare 10/10 超容差），重录在 `feat/shots-rebaseline-2 @8782a17`（未合）。
- `tests/screenshots/` 另有 flat 10 张旧截图 + `v0_10_*` 10 张 + `v0_12_*` 7 张 + `v0_daynight_*` + `v0_first_screen_*` 及 metrics JSON（历史产物，未清）。
- 阈值：`docs/benchmarks/longrun_thresholds.json` v1.1（512² TIER-01 P95≤2/P99≤4、rss 192；1024² TIER-02 P95≤4/P99≤8、rss 512）；`docs/benchmarks/thresholds.json` v1.1（32 指标；gate_refs：step_p95_regression_pct 10、alloc_per_step_p95 0、unknown_rate_max 0.05、rules_eval_ratio_max 2）；verify_v0 内 LIMITS（E：max_channel_diff≤2 / changed≤0.5% / MAD≤2；G：P95≤4 / P99≤8 / RSS≤512 MiB / save≤8 MiB）。
- `perf_regression.rs` 存在（ignored 测试 `perf_regression_vs_thresholds`），需 release `--ignored` 运行后写 perf_regress.json；共享机探针 `tmp/recovery/verify-rerun3-probe/perf_regress.json`：33 总 / 8 pass / 25 regression / 15 noisy / noise_tolerant=false（如 wb_world_gen_512_ms 207.76 vs 基线 180.45，ratio 1.151）——噪声大，需空闲机基线或容忍度校准（ARCH-59）。

### 1.7 E 线建议
1. 合 `feat/shots-rebaseline-2` 重录 `tests/screenshots/v0/` 并同步 README；复跑 verify_v0 E 应 PASS（ARCH-51）。
2. 合 `fix/soak-perf-fix`（审校）后重测 release 60 s/600 s soak 与 longrun；G.budget 的 P99 97 ms 需区分「场景含 bootstrap/存档检查点/并发负载」与稳态性能（ARCH-53/59）。
3. CI 增 `verify-v0` 真实二进制档（nightly 或 workflow_dispatch：`cargo build --release -p wb_headless -p wb_app` + 跑 verify_v0 + perf_regression + `--ignored` heavy）或让 verify-v0 job 在 `--skip-cargo` 下只作静态能力校验并把「PENDING 12」明确标注非验收；verify_all 增 `game.verify_v0` / `game.ci_config` / `game.test_totals` 检查（ARCH-52）。
4. `docs/TESTING.md` 升 v1.5：实测 2630+（@7da4d06）、去掉 blake3 依赖叙述、nextest 说明、已实现子命令（validate-content/real driver/longrun/soak/screenshot-script v0）；修 check_layering expect 正则（ARCH-55/58）。

---

## 二、F 线：文档—契约—实现一致性

### 2.1 CONTRACTS-R0 v0.3.2（mtime 12-18 00:37，1062 行）↔ main 实现

| 契约项 | R0 v0.3.2 文本 | main 实测（7fad606） | 判定 |
|---|---|---|---|
| SystemId 总表 | C-02/SYS 73 项（`r0-sys.txt` 73 行） | `wb_core/src/sys.rs` 枚举常量 73 个与 R0 快照 **73/73 raw 值+名称全等**（diff=[]）；`SystemId::COUNT/ALL=73`；`CONTRACT_TABLE` 73 行（其中 3 行因 rustfmt 多行排版，正则只抓到 70 行但值在）；assert `COUNT==73` | ✓ 一致（`CONTRACT_TABLE` 注释写「v0.2 §2.2 全表」措辞小旧） |
| 分频表 | 69 条 | `DEFAULT_FREQ_SPECS.len()==69`（62 周期系统 + 7 多档 variant） | ✓ |
| 存档段号 | SAVE-00…22 共 23 段 | `wb_save/src/sections.rs` `SECTION_COUNT=23`，`SECTION_DEFS` 23 段名与 R0 00…22 逐一对应（magic…external_inputs；`r0-save.txt` 23 行） | ✓ |
| 段 16 子区 | 只列 **16A 政权 / 16B 聚落经济+ecology_state / 16C 天气灾害 / 16D 信仰神话 / 16E 可选世界规则** | `wb_api/src/save/seg.rs:161-175`：`SUB_16E_RULES=5`（WBRU）、**`SUB_16F_SIM_RUNTIME=6`**、**`SUB_16G_FAUNA=7`**、**`SUB_16H_POWERS=8`**、**`SUB_16E_SIM_SYSTEMS=9`**（注释：tag 9 避开 16A–16H 已用 tag 1–8；WBSS + version u16 + count + (name, bytes)*，由 `wb_sim::session::v0_save` 定义）；`wb_save/src/sections.rs:87-96` 仅 SUB_16A…16E_RULES 与 18A…18D（16F/G/H 未在 wb_save 命名） | **✗ R0 未登记 16F/16G/16H 与 tag 9；且「16E」被同时用于 RULES(5) 与 SIM_SYSTEMS(9) 撞名**（ARCH-61） |
| 16E 系统表 8 系统 | R0 无 | `wb_sim/src/session/v0_save.rs:516-536` `SystemDecoders::builtin()` 8 项：econ、life、poli、ai、story、weather、fauna、powers（`dec_*` 各走 `SimSystem::decode_state`；`encode_sim_systems` 对无解码器自定义系统报 `E-SAVE-SIM-SYSTEM-UNKNOWN`）；`v0_save.rs` 1600+ 行（1584 行 @ecfd0ba）；`crates/wb_sim/src/{ai,econ,life,poli}/codec.rs` 引 `SUB_16E_SIM_SYSTEMS`；`wb_headless/tests/session_codec_roundtrip.rs:84` 断言该子区 | **✗ 契约缺行**（R0 §8.6 / SAVE-16 与 v0.4-DRAFT 均无；v0.4 DRAFT `:164` 仅提「04 生态表 → 16E/18B 正式子区名」的旧口径） |
| WB_API_VERSION | R0 §3 仅版本规则（`:553`）、§8.6 无 D47 行；D45/Q-18 文本「保持 1」；D47「接受 =2」 | `wb_api/src/lib.rs:127 pub const WB_API_VERSION: u32 = 2;`、`:345 assert_eq!(WB_API_VERSION, 2)`；`:123-126` 文档注释仍「首版取 1 … TODO(v0.3)」；`CONTRACTS-R0-v0.4-DRAFT.md:389,402` 仍「保持 1」 | 代码 ✓ / **v0.4 草案 ✗（ARCH-60/65）** |
| WBH2 域 | HASH-01：`WBH2 ‖ domain ‖ …` | `wb_api/src/session.rs:49 WORLD_HASH_TAG = b"WBH2"`、`:51` sim 域标签、`:361` 组合公式；`wb_save/src/world_hash.rs` WBH2；`wb_save/src/replay.rs` NWRP v2 用 WBH2；v0-b DA-06 连续跑与 save/load 续跑 world_hash 逐字节一致 `ea484112d61e9f…c1508` | ✓ 一致 |
| Chunk 168 B（r3 F3-P0-02 / D45 C-15） | 文档 168 B；`03:937`「v0.4 发布后代码对齐 168 B」 | `wb_world/src/chunk.rs` 仍 152 B / 预算 156（r3 记录，本轮未复测 chunk.rs；main 无 chunk 变更提交） | 仍未对齐（r3 遗留，r4 F 线沿用但未另开号；见报告 §5 附注） |

### 2.2 game/docs 报告数字 vs 实测

- `game/README.md:6` 仍「当前处于 I0 脚手架（经 fix-i0-contract 审校修复）阶段」、`docs/ARCHITECTURE.md:3-4`「状态：I0（2026-12-17）」「CONTRACTS-R0.md v0.3」——r3 P1-02 未修（ARCH-62）。
- `game/docs/TESTING.md` v1.4（2026-12-18 r2）：写「约 1700+ 条测试」「wb_data 直接依赖 blake3 =1.8.9」「nextest-optional job 非阻断」「scenario/bench 驱动为 ToyDriver 占位；真实 wb_sim 适配器在飞；replay/validate-content/gen 子命令 [规划]」「CI 10 阶段」——与 main 实测（2627–2630 测试、wb_data 无 blake3、ci.yml 9 jobs 无 nextest、validate-content/real driver/longrun/soak/--screenshot-script v0 均在 main）不符（ARCH-55）。
- `synthesis/ops/merge-*.md` 报告数字抽查：merge-v0flow-port（7da4d06：2630/0/17，97 suites）、merge-onboarding-port-2026-12-22（7fad606：2648/0/17，98 suites）、merge-verify-v0-fix（b1728a5：2627/0/17，96 suites）、merge-i3-m5-custody-r2（1f0f62d：2625/0/17）、merge-i6-art-polish-r2（c36aebb：2308/0/15，80 suites）——与本轮日志可对上；onboarding-port 报告注明作者未提交 Agent Note、`tmp/recovery/ONBOARDING-port.md` 仍 WIP 检查点版、截图 `onboarding-port2-shots/{zh,en}`（5 张×2）未入仓。
- docs 仓 `verify_all` 的 `audit.blueprint` E0/W255、`docs.contracts_refs` 3097/0；R0 v0.3.2 版本号被 verify_all `dir.contracts_r0` 读取为 v0.3.2 ✓。

### 2.3 状态文件与 git 事实（2026-12-22 01:14–01:32 观测）

| 项 | 观测值 | 状态文件所写 | 判定 |
|---|---|---|---|
| `git -C game log --oneline -1 main` | `7fad606`（01:19 起） | `GAME_DEV_REQUIREMENTS.md:25-26` 写 `01bda43`（2026-12-21 02:50）/ 44 未合；`game_merge_status.md` 顶部写 `53b5d43`（12-17）刷新段只到 `01bda43` | 滞后 |
| `git branch --no-merged main \| wc -l` | **25**（chore/hardening-s-batch-2/3、feat/app-assets-wire、app-menu-v0、arch-ai-dsl-unify、i0-verify-entry、i6-audio-assets-mvp、i6-audio-kira、i6-baseline、i6-headless-validate-content、i6-perf-regress、i6-realdriver、onboarding-v0-min、p07-entity-ext、shots-rebaseline-2、t8d-finish、v0-08-slice-run、v0-14-input-script、v0-16-verify-scaffold、v0-T2-session-save、v0-T7-real-scenario、v0-flow-script、v0-integ-t2-fix、fix/app-power-id、fix/soak-perf-fix） | 44（03:01 快照） | 滞后（其中约半数已被 port 分支取代） |
| 本地分支总数 / 已合 | 53 / 28 | — | — |
| tag 数 | **81**（最新含 impl-v0flow-port-v1、impl-verify-v0-fix-v1 等） | — | — |
| git 历史 merge 提交数 | 225 | — | — |
| docs 仓 `synthesis/ops/merge-*.md` | **71 份** | game `docs/` 下 merge 名报告仅 5 份 | 位置不统一（ARCH-66） |
| 01bda43 后 first-parent | 29 提交（其中 22 合并：robustness/t2-audit/v0-T7-port-fix/art-pack/life-births/names/T6b/ci-workflow/hardening-r3/perf-spike/content-balance/v0-app-stack/t56-audit T5T6a/T3T4 integration/perf-regress-port/validate-content/art-polish/t56 audit fixes/verify-v0-calibration/t2-audit 等） | GAME_DEV §7.1 未回填 | 滞后 |
| worktree | `git worktree list` 57 行（含 40+ 未清理树；`patrol-r4-efg` b1728a5 detached 仍在） | — | 卫生项（归 A/B 线） |
| main 工作树 | clean（status 0 行） | — | ✓ |

### 2.4 D48–D55 裁决回填状态

| 裁决 | 主题 | 回填位置 | 状态 |
|---|---|---|---|
| D48 | I-09 / V1_SCOPE_PLAN（V1a/V1b 等） | directives.csv ✓、CLAUDE.md ✓（:44,:125）、queue ✓、V1_SCOPE_PLAN | ✓ |
| D49 | wb_app default=[] / bevy_view opt-in | directives.csv ✓、CLAUDE.md ✓（:45,:126）、AGENTS ✓、queue ✓、check_layering/verify.config 同步（`arch.gate_config` PASS） | ✓（r3 P0 已闭） |
| D50 | 并发 40 / 在飞 30+ | directives.csv ✓、CLAUDE.md ✓、queue ✓ | ✓ |
| D51 | 子进程授权最大化（U43） | directives.csv ✓、CLAUDE.md ✓（:47,:128）、AGENTS ✓ | ✓ |
| D52 | I-10 Art Pack / Theme Swap（adopted_partial） | directives.csv ✓（:53）、ideas.json ✓（status=adopted_partial）、I-10 verdict.md ✓、IDEAS_REGISTRY ✓、queue ✓ | ✓ 回填；实现见 §3.4 |
| D53 | I-12 Logic Swap（adopted_partial） | directives.csv ✓（:54）、ideas.json ✓、I-12 verdict.md ✓、IDEAS_REGISTRY ✓、queue ✓ | ✓ 回填；实现未做（ARCH-68） |
| **D54** | I-11 First-Minute Magic（adopted_partial） | `synthesis/ideas/I-11-first-minute-magic/verdict.md` ✓；**directives.csv 无 D54 行（末行 D53）**；**ideas.json I-11 status='exploring'**（note「待主进程裁决」）；**queue.md 仍「I-11 辩论落盘…待主进程裁决」**；CLAUDE/AGENTS 无 D54 | **✗ 未回填**（verify_all `state.ideas_sync` mismatch=2 之一，ARCH-64） |
| **D55** | I-13 Auto-Balance（adopted_partial） | `synthesis/ideas/I-13-auto-balance/verdict.md` ✓、IDEAS_REGISTRY ✓（12-21 05:18 更新）；**directives.csv 无 D55**；**ideas.json I-13 status='exploring'**；queue.md 未更新 | **✗ 未回填**（ARCH-64） |

### 2.5 F 线建议
1. 在 `doc-r0-v04-publish` 前整体刷新 `CONTRACTS-R0-v0.4-DRAFT.md`：V04-48 判别码改 `Power=0x0001, Pause=0x0002, Step=0x0003, Speed=0x0004, Undo=0x0005, Load=0x0006, SwitchWorld=0x0007, Export=0x0008, AutoSave=0x0009, RecordReplay=0x000A, SetReplayMarker=0x000B, Player=0x000C, Mod=0x000D, Narrative=0x000E, Net=0x000F`；Q-05/Q-18/V04-49 改 `WB_API_VERSION=2`（D47 接受）；PowerHandler 改 `preview/resolve` 只读 + `PowerHost` 在 `wb_sim::session::host`；落地状态列按 main 重刷（ARCH-60）。
2. R0 v0.3.2（或 v0.4 注记）增补 SAVE-16 子区行：16F SimSession 运行时（tag 6）、16G FaunaState（tag 7）、16H PowerState（tag 8）、**16I 或改名 `SimSystems`（tag 9，WBSS v1，8 系统名 econ/life/poli/ai/story/weather/fauna/powers；`SystemDecoders` 扩展规则）**；消除 16E 双关；16E_RULES(WBRU) 注明尚无生产写出方（ARCH-61）。
3. 修 `wb_api/src/lib.rs:123-126` 注释；README/ARCHITECTURE 去 I0；game_merge_status/GAME_DEV §0 基线刷新为 7fad606 + 未合 25 + tag 81；D54/D55 入 directives.csv、ideas.json（status=adopted_partial）、queue.md、CLAUDE.md（ARCH-62/63/64/65）。

---

## 三、G 线：需求覆盖与可维护性 / UI 可替换

### 3.1 GAME_DEV_REQUIREMENTS §7.1 计数是否需更新

- **逐行解析 @ 当前文件（mtime 12-21 03:17）**：F 196 = 已实现-最小 122 / 待合 1（F-171）/ 缺口 68 / 延后 5（F-192…196）；UI-SCR 31 = 已实现-最小 14（01–10,12,13,17,20）/ 缺口 16 / V1 1（UI-SCR-15）= 0 待合；ART 40 = 18/0/22；AUD 28 = 3（02/03/07）/24/1（AUD-26）；PLY 30 = 8（04/06/13/14/17/22/25/27）/1（PLY-21）/21。**与 §7.1 表逐格一致（算术无错）**。
- **但计数口径与行注过期**（快照 01bda43；其后 22 次合并未回填；「未合分支不计入」）：
  - 已合入 main 的分支成果被仍记「待合/缺口」或旧注：v0-app-stack（7bdd596：app-three-r1+T8d+cjk+daynight+soak+shots+app-menu）、T6b powers（6ce60fb）、T3/T4（db43093）、T7（1011ab4/153c02d）、art-pack（7564bc5）、life-births（bc0caf3）、life-names（1627c4d）、T2 audit（0816a42）、validate-content（fe52f15）、perf-regress（ecfd0ba）、robustness（790bd4c）、custody/jobs/build（1f0f62d）、onboarding（7fad606）。
  - 行注过时举例：ART-01/ART-06 「真实图集绑定 v0-10b 未合 / app 未绑定」（main `wb_app/src/assets.rs` 2306 行 + `ArtBank`/`world_art()`/`real_art()` 已接）；PLY-06「真驱 runner 待 T7」（T7 已合）；§7.1 说明行 ART「wb_app 仍程序化图集未绑定」、NFR「verify_v0 脚本（未接 CI）」、「longrun 512² p99 33–59 ms」（已合 perf-spike，v0-b longrun P99 1.08 ms）；UI-SCR-14 教学 Overlay（`wb_app/src/onboarding.rs` + `hud/onboarding.rs` + `panels/help.rs` + `tests/onboarding.rs` 已于 7fad606 合入，仍 `[缺口]`/V1）；UI-SCR-26 语言切换（`ui/i18n.rs` + `--lang` + `assets/fonts` CJK 已在 main，仍 `[缺口]`）。
- **「应改为」建议（不改正文，交 `game-dev-requirements` 重排）**：以 main `7fad606` 重算后：
  - 表头与基线：`§7.1` 快照日期与 main 写时改 `7fad606`、未合 25；删除「未合分支不计入」或附「已合 port 分支计入」注。
  - **UI-SCR：至少 14 → 16（+14 教学 Overlay、+26 语言与本地化切换已具备最小实现：`i18n.rs`/`--lang`/`cjk-font`/`onboarding` 均在 main；01–10/12/13/17/20 保留），缺口 17 → 15**；UI-SCR-05/09/10/12 等注内「无自动存档/观察器空」按 main 现状改写（T2/T5/T4/T6b 已合）。
  - **F**：建议复评以下仍 `[缺口]`/`[待合]` 行（有已合代码支撑最小实现）：F-46/61/62/182（custody/jobs/build 1f0f62d 合入 M5 最小闭环：items/reserve/jobs/sim/works/stockpile/vessel 共 ~9k 行 + 3,082 行测试；按「已实现-最小（custody 模块已合，未接 V0 主循环）」标注）、F-171（perf-regress 已合：`thresholds.json` 32 指标 + `perf_regression.rs`；main 可写「已实现-最小（harness 已合，报告需 release 运行）」）、F-170/PLY-06（T7 real scenario 已合，注更新）。租估 **F 122 → 约 126–129（待合 1 → 0–1）、缺口 68 → 约 61–64**；具体以逐行复核为准。
  - **ART**：维持 18/0/22，但 ART-01/03/06/19/22/30/33 注中「app 未绑定/程序化图集」改为「ArtBank 真实资产已接（v0-app-stack + art_pack overlay），artqa/美术审校未在现行 main 复跑」。
  - **AUD**：AUD-01 等 24 条仍 `[待合]` 属实（i6-audio-kira / i6-audio-assets-mvp 未合），AUD-26 缺口保持。
  - **PLY**：维持 8/1/21，注中「0/8、longrun 33–59 ms」按 U40 八步与 7fad606 重写。
  - **NFR 行**：删「verify_v0 脚本（未接 CI）」，改「verify-v0 job 已入 ci.yml（--skip-cargo 静态档，PENDING 不阻断）；verify_all 尚未消费」。
  - §0 基线行（`:25-26`）与 §7.3.1 表（44 未合）整体替换为 7fad606 / 25 未合（`GAME_DEV_REQUIREMENTS.md:1004` 等 §7.3.1 100+ 行全部过期）。
- 对应 **ARCH-20261221-67**。

### 3.2 D43 冻结 24 条是否被违反

- 冻结集（MVP_SCOPE_TRIAGE §0.3 / GAME_DEV §8.7）：I-09 竞技场 F-192…196、I-08 P2 F-191、I-05 D-lite F-121、4096² F-14、内容规模阶梯 F-127（batch2/3）、SHOULD/MAY F-183/184、Mod 钩子/热重载/分发 H01–H19/F-130/F-180/UI-SCR-13、联机 UI-SCR-20/PLY-21、LLM PLY-22、回放剪辑/成就 UI-SCR-23/24、编辑器 UI-SCR-31/F-186、Coin F-81、F-12 P2 等。
- main 实测：无 `wb_arena`/wasmi（A/B 线正向确认）、无 `assets/audio`、无 Mod UI/联机大厅/编辑器/成就代码、content batch2/3 未扩（F-127 维持）、4096² 未做、I-08 P2 铸造器无——**24 条冻结本体 0 违反**。
- 例外/边界：(a) 12-21 合入的非 V0 收尾分支——`c36aebb` i6-art-polish-r2、`ecfd0ba` i6-perf-regress-port、`790bd4c` robustness-port、`1f0f62d` i3-m5-custody-r2、`0292f58` content-balance-v0、`94a9d82` perf-spike、`7feebc8`/`2434e6c` hardening-r3——均属 D43「已在进行/已完成的收尾分支照常合入后入 backlog/V1」允许范围；但 ledger 仅 H-51 登记 content-batch2（60 物种随包入 main）与 i3-wbnet；其余未见集中例外登记（建议补一条）。(b) 未合 25 支中约半数（v0-08-slice-run、v0-14-input-script、v0-T2-session-save、v0-T7-real-scenario、v0-flow-script、v0-integ-t2-fix、app-menu-v0、onboarding-v0-min、t8d-finish、i6-perf-regress、i6-realdriver、hardening-s-batch-2/3、fix/app-power-id 等）已被 main 上的 port 分支覆盖或废弃，属 V0 收尾分支——建议 triage（归档/删）而非长期挂「未合」。(c) `feat/i6-audio-*` 未合（不违反冻结；AUD 24 条待合保持）。
- 对应 **ARCH-20261221-73**。

### 3.3 UI 可替换性（wb_app 面板/屏幕模块化、assets 可剥离 art-pack）

**正向（已具备）**
- `wb_api/src/ui/mod.rs`：`trait UiBackend`（`:63`）、`trait Screen`（`:865`）、`trait Panel`（`:876`）、`PanelRegistry`（`:889`）、`ScreenRegistry`（`:940`）；A/B r4 正向确认 `main.rs:152 Box<dyn UiBackend>`。
- `wb_app/src/screens/mod.rs` 1041 行：`MainMenuScreen`（:110）、`NewWorldScreen`（:200）、`LoadingScreen`（:352）、`WorldHudScreen`（:421）均 `impl Screen`。
- `wb_app/src/panels/`：`ChroniclePanel`（chronicle.rs:230）、`HelpPanel`（help.rs:95）、`InspectorPanel`（inspector.rs:19）、`PowerPickerPanel`（power_picker.rs:28）、`SaveLoadPanel`（save_load.rs:18）均 `impl Panel`；panels/mod.rs 234 行。
- `wb_app/src/hud/`：mod/bottom_bar/minimap/onboarding/speed_bar/toast/top_bar 7 模块；`input/`：backend/event/keymap/mod/router/state 6 模块（V0-14 已入 main 7bdd596）。
- **assets 可剥离 art-pack（D52）**：`art_pack.rs` 769 行（`ArtPack`/`PackSource`，overlay 语义：CLI `--art-pack <dir>` > `WB_ART_PACK` > 默认 `assets/`；`pack.json` name/version/license/credits/art_version/overrides 校验；缺目录/坏 JSON → exit 2，overrides 缺/版本不符 → 警告回退）；`assets.rs` 2306 行（`ArtBank`、`real_art()`、`world_art()`、`ART_DIR_REL="assets/art"`、加载叠加图集/图标/字体/FX）；`docs/ART_PACK.md`；`tools/art/validate_artpack.mjs`、`tools/art/make_fixture_artpack.mjs`；`tests/fixtures/artpacks/fixture-palette-swap/{pack.json,art/atlas/{decor,terrain}.png}`；`crates/wb_app/tests/art_pack.rs` 6 个测试（默认包加载、partial pack 覆盖一页+元数据、pack 切换改变 UI 渲染且确定性、损坏包回退+警告、binary 经 CLI/env 换包无需改码、CLI 错误与 env 回退）。
- D46/D52 带来的真实资产绑定：`app_shell.rs:260 art: crate::assets::world_art()`、`headless.rs:210 CpuUiBackend::with_art(crate::assets::real_art())`（v0-app-stack 已合）——GAME_DEV 旧注「程序化图集/未绑定」过时；`default_atlas()` 仍在（回退路径）。

**残余（可维护性）**
- UI 层仍直引 `wb_sim`：`panels/chronicle.rs:16 use wb_sim::story::{ActorRole, EventCategory, EventKind, HistoryEvent}`、`ui/i18n.rs:136/140/145/163 wb_sim::content::LocBundle / load_lang_dir`、`session/bridge.rs`、`tour.rs`、`soak.rs` 等——UI 面板/文案不是纯 `wb_api` 视图契约消费者，替换或复用面板需连带 wb_sim 类型（A/B r4 P1-03 延续）。
- `app_shell.rs` **2,714 行**（A/B r4 时 2,036，+678），仍为 god file；`ui/mod.rs` 1,388 行；任务/面板注册集中。
- `ui/theme.rs:5` 仅注释「主题：全部 UI 颜色集中于此，便于后续 theme.ron / 换肤替换」——未加载 `assets/ui/theme.ron`（D46 主题数据化未接）；`i18n.rs` 既读 `LocBundle` 又保留硬编码表。
- art_pack 缺少 D52 明示的「同存档同 tick 序列 core 与夹具包 world_hash 逐字节一致」断言（`tests/art_pack.rs` 仅 UI 渲染字节与确定性，无 world_hash/state_hash 对照）（ARCH-71）。
- 对应 **ARCH-20261221-72 / 71**。

### 3.4 IDEAS D52–D55 落地状态

| 裁决 | V0 范围要求 | main 落地 | 状态 |
|---|---|---|---|
| **D52** I-10 Art Pack | `--art-pack`/`WB_ART_PACK` overlay + `pack.json`；只读校验脚本；palette-swap 夹具包；确定性单测；**同存档同 tick 序列 core 与夹具包 world_hash 逐字节一致** | 7564bc5 已合：art_pack.rs/assets.rs、validate_artpack.mjs、fixture-palette-swap、art_pack.rs 6 测试 | **基本落地**（缺 world_hash 一致性测试）（ARCH-71，P2） |
| **D53** I-12 Logic Swap | V0 最薄演练：`PowerRegistry::replace_handler` 或等价 + wb_sim 测试证明替换 handler 不改内核即生效 + A/B 对照 state_hash；（可低成本补 `SimSystem impl_id/module_manifest`；零 R0 改动） | `PowerRegistry` 仅 `handler(id)` 只读 getter、`set_meta`、`from_content_bundle`、`runtime_id_by_name`；全分支 `git grep replace_handler` 0 命中；无替换 API/测试 | **未落地**（ARCH-68，P1） |
| **D54** I-11 First-Minute Magic | V0-1…V0-8：① 四时段色偏+单一相位 → `daynight-tint` 已合（`wb_app/src/daynight.rs`）；② 神力回执六件套+微震/闪白 → T6b/回执已合、`fx/` 无；③ 人名/人话原因/观察器 → life-names 已合（`wb_sim::life::names`）部分；④ 编年史模板 → T4 已合；⑤ 雨区化+粒子 → **无 `wb_app/src/fx/`**；⑥ 去开发态/图标化/toast → 部分（onboarding/HelpPanel 已合）；⑦ 首帧 3 秒钩子/加载页/主菜单背景 → MainMenu/Loading 屏幕已合；⑧ **`compose_frame` 同源 + MotionScale** → main grep 0 命中 | **部分落地**（缺 V0-5/V0-8；且未回填）（ARCH-69/64，P1） |
| **D55** I-13 Auto-Balance | V0 零 Rust 静态指标+预算/基线（`balance_sweep` 类脚本）；先修尺子/结构再调参 | main 无 balance_sweep 脚本（仅 `content/tools/check_ron_balance.mjs`）；`feat/balance-static-tools` tip=7da4d06=main（无提交）；`0292f58 fix/content-balance-v0` 为内容修复（火/流星生命周期、V0 神力参数） | **未落地**（ARCH-70，P2） |

---

## 四、问题清单（ARCH-20261221-51…73）

> 字段：id｜category｜severity｜triage｜证据｜建议。E 线 51–59，F 线 60–66，G 线 67–73。P0=0。

### E 线（3 P1 / 6 P2）

| id | sev | triage | 问题 | 证据 | 建议 |
|---|---|---|---|---|---|
| **ARCH-20261221-51** | P1 | **阻塞可玩** | `verify_v0` 仍 overall=FAIL exit 1（@b1728a5：14 PASS/2 FAIL/1 PENDING/3 SKIP）；verify_all 无 game.* 检查 | `patrol-r4-efg-v0-b.json`（E.capture_compare 10/10 超容差；G.budget step_p99 97.0914>8；G.perf_regress PENDING）；§1.1 verify_all 日志 | 合 `shots-rebaseline-2` 重录基线；修/降 G.budget P99 口径（稳态 vs 场景含检查点）；产出 perf_regress.json（空闲机）；verify_all 增 `game.verify_v0` 摘要检查 |
| **ARCH-20261221-52** | P1 | 非阻塞 | CI `verify-v0` job 空转诚实绿（ubuntu、空 target、--skip-cargo → PASS_WITH_WARNINGS exit 0，PENDING 12 不阻断） | `.github/workflows/ci.yml:210-258`；`patrol-r4-efg-ci.json`（PASS 5/PENDING 12/SKIP 3） | 增真实二进制 job（nightly/wf_dispatch：release build + verify_v0 + perf_regression + `--ignored`）；或 job 内断言非 PENDING 门槛；文档明示 CI 绿≠验收 |
| **ARCH-20261221-53** | P1 | **阻塞可玩** | release 60 s soak @1024² verdict=FAIL：step p95 4.3556 > 4.0 ms（over_budget_ticks 81/1350，max 25.29）；600 s 更差（6ce60fb step p95 18.61、rss 增长 144.3） | `patrol-r4-efg-soak60-rel.json`；`verify-v0-rerun-2026-12-21.md` §0；`soak-fix-after-60.out`（非 main 探针 PASS p95 2.4984） | 审校并合 `fix/soak-perf-fix @c878c8b`；复测 release 60/600 s 与 longrun；把 soak 指标纳入 verify_v0 F.app_soak（600 s 档） |
| **ARCH-20261221-54** | P2 | 非阻塞 | verify_all fast 2 WARN：`arch.layering` P0=0/WARN=67（expect 1、dup 48、oversized 145/56、hollow 3、allow 76、todo 87）+ `state.ideas_sync` mismatch=2；cargo.* 全 SKIP | `patrol-r4-efg-verify_all.log`；`patrol-r4-efg-layering-b172.json` summary | 修 ideas.json（见 64）；`--with-cargo` 纳入夜间；WARN 基线存档+delta |
| **ARCH-20261221-55** | P2 | 非阻塞 | `game/docs/TESTING.md` v1.4 过期（1700+ 测试、wb_data blake3、nextest-optional、ToyDriver/规划子命令） | `git show main:docs/TESTING.md` 行 3/6/23/41 | 升 v1.5：2630+@7da4d06、实测命令（含 `--no-default-features` 口径与 D49）、已实现子命令、CI 9 jobs、ignored/bench 入口 |
| **ARCH-20261221-56** | P2 | 非阻塞 | 17 ignored（10 bench、2 heavy t15/t16、perf_regression_vs_thresholds、2 2048² 慢测、2 doctest）无 CI 入口 | `patrol-r4-efg-test-b172.log` ignored 清单 | 增 nightly workflow：`--ignored`（release）+ perf harness + 2048 金值 |
| **ARCH-20261221-57** | P2 | 非阻塞 | 测试计数漂移（2550→2576→2625→2627→2630→2648）+ onboarding-port-2 合并报告迟到（01:5x 才落盘 `merge-onboarding-port-2026-12-22.md`，且报告自述作者未提交 Agent Note/截图未入仓） | merge-v0flow-port / merge-onboarding-port-2026-12-22 / merge-verify-v0-fix 报告；`train-w5-test-onboard.log` | 合并报告与 G1–G10 随合并当拍落盘；文档统一引用最新实测（2648@7fad606）；补 onboarding Agent Note 与截图入仓 |
| **ARCH-20261221-58** | P2 | 非阻塞 | check_layering 报 expect 1 与「生产 expect=0（hardening-r3 7feebc8）」口径不一致（`\.expect\(` 误计 `self.expect(`） | layering-b172 summary expect=1；A/B r4 P2-19 | 修 `check_layering.mjs` 正则（排除 `self.expect(`/`expect(` 方法调用），复跑 expect=0 |
| **ARCH-20261221-59** | P2 | 非阻塞 | G.budget `peak_rss_mib=null → PENDING`；perf_regress 报告 25/33 regression、15 noisy（共享机） | `patrol-r4-efg-v0-b.json` G.budget details；`verify-rerun3-probe/perf_regress.json` summary | metrics 补 peak_rss_mib；perf 基线在空闲机重录或加 noise_tolerant；文档写清噪声容忍口径 |

### F 线（5 P1 / 2 P2）

| id | sev | triage | 问题 | 证据 | 建议 |
|---|---|---|---|---|---|
| **ARCH-20261221-60** | P1 | **阻塞可玩**（v0.4 发布阻断） | `CONTRACTS-R0-v0.4-DRAFT.md`（mtime 12-18 00:43）仍冻结错误值：CommandKind 0–14（Pause=0…Power=7）vs main 0x0001–0x000F（Power=1,Pause=2…）；WB_API_VERSION「保持 1」vs 2；PowerHandler::apply(&self,&mut dyn PowerHost) vs 只读 preview/resolve + PowerHost 在 wb_sim；落地状态列过期 | DRAFT `:3,:151,:152,:222,:265,:389,:402`；`wb_api/src/lib.rs:127`；`wb_api/src/power.rs:798-810`；`wb_sim/src/session/host.rs:1542-1547`；r3 F3-P1-01/02/03 | doc-r0-v04-publish 前整体刷新：判别码按 `wb_api/src/command.rs:190-250` 重写；D47=2 写入注记/Q-05/Q-18/V04-49；签名按实际；落地状态列逐条按 main 重标 |
| **ARCH-20261221-61** | P1 | **阻塞可玩**（存档格式契约） | R0 v0.3.2 未登记 16F/16G/16H 子区与 tag 9「16E SimSession 全系统表」8 系统；16E 双关撞名；WBRU 无生产写出方 | `wb_api/src/save/seg.rs:161-175`；`wb_sim/src/session/v0_save.rs:63-64,516-536,660-700`；R0 `:613` SAVE-16 | R0（或 v0.4）增补 16F/16G/16H 与 16E(9)/改名 16I SimSystems 行（WBSS v1、8 系统名、SystemDecoders 扩展与 `E-SAVE-SIM-SYSTEM-UNKNOWN` 语义）；`wb_save/src/sections.rs` 子区名表同步；注明 WBRU 预留 |
| **ARCH-20261221-62** | P1 | 非阻塞 | `game/README.md:6`「当前处于 I0 脚手架」、`docs/ARCHITECTURE.md:3-4`「状态：I0 / R0 v0.3」 | `git show main:README.md`、`main:docs/ARCHITECTURE.md` | 改为现行状态（13 crate 全实现、v0.3.2 + D44–D49、main 7fad606 快照日期），crate 表去「I0 占位」 |
| **ARCH-20261221-63** | P1 | 非阻塞 | 状态文件滞后 git 事实：game_merge_status 顶部 53b5d43、刷新段只到 01bda43；GAME_DEV `:25-26` 写 01bda43/44 未合；实测 d9c08d6（7fad606→d9c08d6 +2 合并）/24 未合/83 tag/71 份 docs merge 报告 | `synthesis/ops/game_merge_status.md:1-12`；`GAME_DEV_REQUIREMENTS.md:25-26`；§2.3 表 | 主进程/steward 刷新三处至 d9c08d6（24h 内 4 次合并：1f0f62d→7da4d06→7fad606→d9c08d6），并设「观测时刻」戳；未合 24 支 triage |
| **ARCH-20261221-64** | P1 | 非阻塞 | D54/D55 未回填：directives.csv 末行 D53；ideas.json I-11/I-13 status='exploring'；queue.md 写「待主进程裁决」；CLAUDE/AGENTS 无 D54/D55；verify_all state.ideas_sync mismatch=2 | `workspace/state/directives.csv` tail；`workspace/state/ideas.json`；`queue.md:256`；`verify_all.log` WARN | 追加 D54/D55 行（主进程裁决，adopted_partial，指向 I-11/I-13 verdict.md）；ideas.json 改 status=adopted_partial + note/verdict_at；queue 同步；复跑 verify_all 使 mismatch=0 |
| **ARCH-20261221-65** | P2 | 非阻塞 | `wb_api/src/lib.rs:123-126` WB_API_VERSION 注释「首版取 1 … TODO(v0.3)」与 :127=2 矛盾；R0 v0.3.2 无 WB_API_VERSION 值行 / §8.6 无 D47 行 | lib.rs:123-127；R0 grep WB_API_VERSION 仅 :553/:835 | 注释改「v0.4 起 =2（D47）」；R0 §8.6 加 D47 行或 v0.4 注记 |
| **ARCH-20261221-66** | P2 | 非阻塞 | merge 报告位置不统一：docs 仓 `synthesis/ops/` 71 份 vs game `docs/` 仅 5 份 merge 命名；runbook 口径与落盘不一致 | `ls synthesis/ops/merge-*.md \| wc -l`=71；`git ls-tree main:docs \| grep -i merge`=5 | 统一以 docs 仓 `synthesis/ops/merge-<branch>-<date>.md` 为真源并在 game docs 写指针，或反之；runbook 增校验 |

### G 线（3 P1 / 4 P2）

| id | sev | triage | 问题 | 证据 | 建议 |
|---|---|---|---|---|---|
| **ARCH-20261221-67** | P1 | 非阻塞 | GAME_DEV §7.1 计数与逐行解析算术一致但口径/行注停在 01bda43（22 次合并未回填）；F-46/61/62/171/182、UI-SCR-14/26、ART-01/06 等注与 main 不符 | 逐行解析结果（§3.1）；`GAME_DEV_REQUIREMENTS.md:25-26,930-952,1004` | 按 §3.1「应改为」重排：§7.1 表基线改 7fad606/25 未合；UI-SCR 14→约 16（+14/26）；F 122→约 126–129；注去「程序化图集/未绑定」「verify_v0 未接 CI」「longrun 33–59 ms」；§7.3.1 旧表替换；保持 `[已实现]`=0 |
| **ARCH-20261221-68** | P1 | 非阻塞 | D53（I-12 Logic Swap）V0 最薄演练未落地：PowerRegistry 无 replace/register handler API，无 A/B state_hash 测试 | `wb_sim/src/powers/registry.rs:1522-1686`（仅 handler()/set_meta()/from_content_bundle）；全分支 grep `replace_handler` 0 | 增 `PowerRegistry::replace_handler(id, Arc<dyn PowerHandler>)`（或 `with_handler`）+ wb_sim 集成测试（替换 handler 不改内核生效、state_hash/行为 A/B 一致）；可选 `SimSystem::impl_id/module_manifest` |
| **ARCH-20261221-69** | P1 | 非阻塞 | D54（I-11 First-Minute Magic）V0 8 项部分落地：缺 V0-5 粒子/雨区化（无 `wb_app/src/fx/`）与 V0-8 `compose_frame` 同源 + `MotionScale`；D54 未回填 | `git ls-tree main crates/wb_app/src` 无 fx/；grep `compose_frame\|MotionScale\|FxDirector\|particles` 0 命中；`verdict.md` §三 | 按 D54「先可玩、后魔法」：先补 V0-8 `raster::compose_frame` + MotionScale（P0 前置），再排 V0-5 粒子薄片；同时见 64 回填 |
| **ARCH-20261221-70** | P2 | 非阻塞 | D55（I-13 Auto-Balance）未落地：无 balance_sweep 脚本；`feat/balance-static-tools` 无提交（tip=main） | `git ls-tree main` 仅 content/tools/check_ron_balance.mjs；`git log -1 feat/balance-static-tools`=7da4d06 | 按 D55 V0 范围落零依赖 Node 静态指标+预算脚本与基线（不改 Rust），或主进程裁决 DEFERRED 并登记 |
| **ARCH-20261221-71** | P2 | 非阻塞 | D52 Art Pack 基本落地但缺「同存档同 tick 序列 core 与夹具包 world_hash 逐字节一致」确定性单测 | `crates/wb_app/tests/art_pack.rs` 6 测试无 world_hash/state_hash 断言；verdict D52 §V0 | 增 1 条集成测试：同 seed 连续跑 N tick，默认包 vs fixture-palette-swap 的 world_hash/state_hash 相等 + 渲染字节不同 |
| **ARCH-20261221-72** | P2 | 非阻塞 | UI 模块化正向但残余：panels/chronicle.rs 与 ui/i18n.rs 直引 wb_sim 内部；app_shell.rs 2714 行；theme.rs 颜色硬编码未加载 theme.ron | `panels/chronicle.rs:16`；`ui/i18n.rs:136`；app_shell.rs 行数；`ui/theme.rs:5` | 面板/文案改经 `wb_api::ui` 视图契约（或 `wb_app::game_view` 门面）；拆 app_shell；theme 读 `assets/ui/theme.ron` 走 ThemeProvider |
| **ARCH-20261221-73** | P2 | 非阻塞 | D43 冻结 24 条本体 0 违反；但 12-21 非 V0 收尾合并仅 H-51 记 2 项例外，其余未见登记；未合 25 支中约半数已被 port 分支取代/废弃，长期挂「未合」 | §3.2；`git branch --no-merged main` 25 支；ledger H-51 | 在 ledger/GAME_DEV 补一条「D43 例外登记（收尾合入清单：art-polish/perf-regress/robustness/custody/content-balance/perf-spike/hardening-r3）」；对 25 支做 triage（归档 `v0-*` 旧分支、`fix/app-power-id`、`i6-realdriver` 等） |

---

## 五、r3 遗留与跨线附注

- r3 E P0「verify_all gate FAIL（arch.layering P0=1 LAY-DEP-03）」：**已闭**（D49 `785dd4d`：`wb_app default=[]` → b172 layering P0=0；verify_all gate PASS）。
- r3 E P1-R3-2「verify_v0 未接 CI/verify_all」：**部分**——CI 名义接入（静态档，ARCH-52），verify_all 未接入（ARCH-51）。
- r3 E P1-R3-3「CI stage-03/04/06 空转」：ci.yml 已重写为 9 jobs（无 stage-03/04/06 旧 job）；`verify-v0` 空转等价问题仍在（ARCH-52）。
- r3 F3-P0-02「Chunk 168 B」：文档 168 vs 代码 152/156 仍未对齐（本轮未单独开号，建议随 R0 v0.4 发布处理）；r3 P1-02（README/ARCH I0）→ ARCH-62；r3 P1-05（看板滞后）→ ARCH-63；r3 P1-03/04/07 等随本轮 60/61/65 覆盖。
- r3 G：`[已实现]`=0 保持；r3 §5.2 的 57 条建议已被 12-21 03:02 的 `GAME_DEV_REQUIREMENTS` 更新部分吸收（F 122/1/68、UI 14/0/17、ART 18/0/22、AUD 3/24/1、PLY 8/1/21 与逐行解析一致）；本轮请重排以 7fad606 为基线（ARCH-67）。
- A/B/C/D r4 的 P0（01 双组合根、02 PowerRuntime 未接、09 存档契约、20 Drag 未裁剪、21 LoadJob tick、22 skip_value 递归、23 expect、24 Fauna decode 上界）：**不在本轮 E/F/G 范围**；仅记录 C/D 23 的 `expect` 计数在 b172 layering 已为 1（`2434e6c`/`7feebc8` 合入后 hardening 修复），`wb_app`/`wb_headless` 是否仍有生产 expect 需 C/D r5 复核（check_layering 正则误计见 ARCH-58）。

---

## 六、复跑命令与证据索引

- 证据目录 `E:/新worldbox项目调查/tmp/recovery/`：`patrol-r4-efg-verify_all.log`、`patrol-r4-efg-ci.json`、`patrol-r4-efg-v0.json`、`patrol-r4-efg-v0-b.json`、`patrol-r4-efg-soak60-rel.json`、`patrol-r4-efg-layering-b172.json`、`patrol-r4-efg-layering-790.json`、`patrol-r4-efg-test-{790,1f0,b172}.log`、`patrol-r4-efg-clippy-{790,1f0}.log`、`patrol-r4-efg-{790,1f0}-gates.log`、`patrol-r4-efg-deps.log`、`patrol-r4-efg-unsafe.log`、`patrol-r4-efg-relbuild.log`、`patrol-r4-efg-soak60-rel.log`、`patrol-r4-efg-r0-sys.txt`、`patrol-r4-efg-r0-save.txt`、`patrol-r4-efg-{content,builtin}-powers.txt`、`verify-rerun3-probe/perf_regress.json`、`train-w5-test-onboard.log`。
- 复跑：`node workspace/scripts/verify_all.mjs --fast --no-write`（docs 仓）；`node scripts/verify_v0.mjs --skip-cargo --json --out <out> --target-dir <target>`（game）；`node scripts/verify_v0.mjs --self-test`；`cargo test --workspace --locked --no-fail-fast`（G3）；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`bash scripts/check_deps_gate.sh`；`bash scripts/check_unsafe_scan.sh`；`git -C game branch --no-merged main | wc -l`；`git -C game tag | wc -l`；`node workspace/scripts/check_layering.mjs --json --no-baseline`。
- 只读声明：本子进程未修改 game 仓任何文件、未 commit/merge/push、未打印 token、未写 C 盘；唯一写入 = 本报告、`-SUMMARY.md`、`tmp/recovery/PATROL-r4-e-f-g.md`、Agent Note 目录。`game-worktrees/patrol-r4-efg`（b1728a5 detached）与 `E:/rust/target-patrol-r4-efg`（11 GB）为昨日子进程遗留，本子进程未再使用/未删除，请主进程清理。
