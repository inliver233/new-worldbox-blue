# fix-patrol-e-r2 — 工具链/门禁修复记录（E 线 r2 P1×6 / P2×10）

> 任务：`fix-patrol-e-r2`（工具链/门禁修复子进程）。输入：`synthesis/qa/patrol-e-tests-gates-r2.md`（E 线第二轮，P0×1 / P1×6 / P2×10）。
> 日期：2026-12-18。工作根：`E:/新worldbox项目调查/参考项目`（docs 仓，**只 commit 不 push**）；游戏仓 `E:/新worldbox项目调查/game`：**不动 main 工作区**（巡检后 main 被并发推进到 `9a12f0ef` 且工作区处于其他 merge 的冲突中态），全部改动在 worktree `E:/新worldbox项目调查/game-worktrees/fix-patrol-e-r2`（分支 `fix/patrol-e-r2`，基于 `b0eeaf6`，**未 merge / 未 push**）。
> 游戏分支提交：`1f7891b`（`fix(ci): D44 deps gate allow wb_app->lower + verify.mjs heavy/timeout/perf fixes + rustdoc -D warnings zero + CI docs/perf jobs + allow reasons + wb_data test helpers + TESTING v1.3`）；docs 仓提交：本记录所在 commit（`git log -1 -- workspace/scripts synthesis/ops/game_merge_runbook.md`）。

## 0. 基线绿灯确认（当前 main `b0eeaf6`）

`96a9a4a` 的 wb_sim 6 个编译错误已由 `b0eeaf6`（V0-01 合并 + `03a2593` arch-sim PowerHandler 只读适配）处理。在 `fix-patrol-e-r2` worktree（`b0eeaf6`）用独立 `CARGO_TARGET_DIR='E:\rust\target-fixpatrol-e-r2'` 实跑：

| 门禁 | 结果 | 备注 |
|---|---|---|
| `cargo fmt --all -- --check` | **exit 0** | 4 s |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** | 0 warning（首跑 2m01s 冷编译） |
| `cargo test --workspace --locked --no-fail-fast` | **exit 0** | 0 failed；修复后全量 1725 passed / 0 failed / 12 ignored（58 个 result 行），heavy `full_stack --ignored` 2 passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`（修改前） | **exit 101** | 见 §2（不止 `sys.rs:211`，`wb_core` 失败后 `wb_world` 暴露 39 条，随后 `wb_render`/`wb_data`/`wb_sim`/`wb_narrative`/`wb_headless` 继续暴露） |

## 1. ① D44 三套门禁同步（P1-R2-1）

依据 `synthesis/blueprint/CONTRACTS-R0.md` §8.5 D44（`V04-CRATE-01`）：`wb_app` 允许依赖下层 `wb_core/wb_api/wb_data/wb_world/wb_path/wb_sim/wb_save/wb_render/wb_headless`（按 feature 保留 `wb_mod/wb_net/wb_narrative`）；`wb_headless→wb_app` 等下层反向依赖仍禁止；`wb_script` 仍禁止。

| 门禁 | 文件 | 改动 |
|---|---|---|
| GATE-02 脚本（game） | `game/scripts/check_deps_gate.sh` | `A["wb_app"]` 增 `wb_world wb_data wb_path wb_headless`；保留 `F["wb_headless"]=…|wb_app…`、`F["wb_app"]=ENG|wb_script`；注释标注 D44 |
| verify 配置（game） | `game/scripts/verify.config.json` | `directDeps.wb_app` 同步 12 项；新增 `forbiddenEdges.wb_app="^(wgpu|winit|kira|wb_script)\\b"`；`forbiddenEdges.wb_headless` 保留 `wb_app`；`allowedWorkspace` 已含全部 13 crate |
| 分层门禁（docs） | `workspace/scripts/check_layering.mjs` | `ALLOWED_INTERNAL.wb_app` 增 4 项；`FORBIDDEN_TRANSITIVE.wb_app` 负向先行断言加入 `headless$`（允许 wb_headless；仍禁 `wb_script`/wgpu/winit/kira；bevy optional 由 LAY-DEP-03 管） |
| 统一门禁（docs） | `workspace/scripts/verify_all.mjs` | 新增检查项 `arch.gate_config`（第 37 项）：解析三套配置，断言 `wb_app` 允许列含 D44 九项、三处 `wb_headless→wb_app` 与 `wb_script` 禁止保留、`verify.config.json` 尚未合入 main 时记 WARN（不误报 FAIL），不一致 WARN（`--strict-docs` 升 FAIL） |

实跑结果：

- `bash scripts/check_deps_gate.sh`：**exit 0**（13 active + wb_script 未创建；normal 白名单 19 包；R0 v0.3 方向合规）。
- `node scripts/verify.mjs --only deps --json`：**PASS**（normal 28 包 / all 32 包；13 crate 直接依赖方向 + 禁止边；`verify.config.json ↔ check_deps_gate.sh` 直接依赖白名单一致（13 crate）；unsafe 文本扫描 303 个 `.rs` 0 命中）。
- `check_layering.mjs --json`（`GAME_REPO=fix-patrol-e-r2`）：**P0=0**，WARN=72（见 §6 指标变化）。
- `verify_all.mjs --fast --no-write --json`（`GAME_REPO=fix-patrol-e-r2`）：**total 37 / PASS 26 / FAIL 0 / WARN 1（仅 arch.layering）/ SKIP 10 → gate PASS**，`arch.gate_config = PASS diffs=0`。
- 说明：对**未合入本修复分支的 current main** 跑同一检查时 `arch.gate_config = WARN diffs=3`（旧 `A["wb_app"]` 缺 4 项 + 尚无 `scripts/verify.config.json`）——这是预期提示，合并 `fix/patrol-e-r2` 后转 PASS。

## 2. ② cargo doc -D warnings 断链修复（P1-R2-5）

清点：多轮 `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` 累计暴露 **65 条错误**（首轮 40：`wb_core` 1 + `wb_world` 39；修 `wb_core` 后依赖 crate 暴露 17；后续 2/5/1），全部修复（100%，超出 ≥60% 要求）：

| crate | 典型问题 | 修法 |
|---|---|---|
| wb_core | `sys.rs:211` `[`mix64`](crate::hash::mix64)` 冗余显式链接 | 改为 `[`mix64`]` |
| wb_world（39） | `r#gen` 在 intra-doc link 被解析为 `r`+fragment；`Pipeline::step*` 是私有方法；`edit` 模块文档链接私有 `op/log/hydro`；`op.rs` 未导入 `EditLogEntry/EditState::apply/apply_observed/EditLog`；`BridgeSink`、`ElemLayer::new`、`parts`、`step` 函数/模块歧义、`BIOME_RULES` 未限定路径 | 用别名模块 `crate::worldgen::…`；私有项改纯 code span；未导入项补 `crate::edit::…` 路径；`step` 改纯 code 或消歧；`gen_golden` 等不动 |
| wb_render（7） | `[40,300]`/`[80,250]` 被当作 Markdown 链接；私有 `events_gen` 链接；`SmallVec<CueId>` 未加 code span 被当 HTML；`[`vec`]` 与宏歧义 | 加 code span/去链接 |
| wb_data（2） | `[待验证]` 被当链接；`[`docs/SCHEMA_CREATURE_RULES_DRAFT.md`]` 被当链接 | 改 code span / 纯文本 |
| wb_sim（5） | `BudgetGuard`、`NATURAL_SPAWN_TABLE`、`sift` 函数/模块歧义 | 补 `crate::budget::BudgetGuard` 路径 / 纯 code |
| wb_narrative（1） | `[`Deref`]` 未导入 | 指向 `core::ops::Deref` |
| wb_headless（1） | `[`bench`]` 与 attribute macro 歧义 | 纯 code |

最终：`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` **exit 0（0 warning，独立 26.4 s；verify.mjs `--only docs` PASS）**。CI 新增阻断 `docs` job。

## 3. ③ verify.mjs（i0-verify）修复：不吞 heavy / 不吞超时与错误

将 `feat/i0-verify-entry @ a4889f6` 的 `scripts/verify.mjs` + `verify.config.json` + `verify.sh/.ps1` + `docs/I0_VERIFY_ENTRY_REPORT.md` 引入 `fix/patrol-e-r2` 分支（未触碰 i0 worktree），并修：

1. **heavy 不再被吞**：`test` 阶段改为两步——① `cargo test --workspace --locked`；② `cargo test -p wb_headless --test full_stack --locked -- --ignored`（t15 1024² gen+save 往返 / t16 2×10,000 tick）。任一步 FAIL/超时 → 阶段 FAIL → 退出码 1；并加守卫（`steps.length < plans.length` 不得静默 PASS）。
2. **超时/错误不吞**：`runStep` 超时改为杀进程树（Windows `taskkill /T /F`；POSIX `detached` + 进程组 SIGTERM→SIGKILL）+ 8 s 强制结算 FAIL；spawn error / 非 0 退出均 FAIL；原先 `child.kill("SIGTERM")` 只杀 cargo 不杀测试子进程且无兜底结算。
3. **perf-regress 探测**：识别 `crates/wb_headless/tests/perf_regression.rs` + `docs/benchmarks/thresholds.json`，以 `cargo test -p wb_headless --release --test perf_regression --locked -- --ignored --nocapture` 运行（不再只找 `scripts/perf_regress.*`）。
4. **deps 双实现一致性**：deps 阶段对比 `verify.config.json` 与 `scripts/check_deps_gate.sh` 的直接依赖白名单（漂移即 FAIL）。
5. **`--bin wb_headless`**：修复 `cargo run -p wb_headless` 在出现第二二进制 `wb_scenario_check` 后 “could not determine which binary” 导致 probe 失败（原 i0 版会误报 `wb_headless 无法启动`）。
6. **`--strict-skip` 与 `result`**：summary 增 `result: PASS | PASS_WITH_SKIP | FAIL`；默认 SKIP 仍 exit 0（保持 i0 CI 未实现阶段自动 SKIP 的语义），`--strict-skip` 时任一 SKIP → exit 1；文档/帮助更新。
7. **CI 取并集不丢能力**：`ci.yml` 保留 main 现有 `fmt`/`clippy`/`test`（含 heavy）/`nextest-optional`/`deps`/`nightly-ignored`，仅在 `deps` 增加 `node scripts/verify.mjs --only deps --json` 步骤，新增 `docs`（阻断）与 `perf-regression`（可选观察）job；未采用 i0 的 10-stage 重写（避免丢 heavy/nightly）。

实跑 `node scripts/verify.mjs --fast --json`（worktree）：

```text
result=PASS_WITH_SKIP exit=0 total=3m07s
PASS fmt 10.0s | PASS clippy 2.6s | PASS test 2m40s（1725 passed / 0 failed / 12 ignored + heavy 2 passed）
PASS deps 9.3s | SKIP validate-content / replay / scenario（原因：wb_headless 尚无对应子命令 / 无 demos 夹具）
Counts: PASS=4 FAIL=0 WARN=0 SKIP=3
```

`--only perf-regress`：SKIP（harness 未合 main，原因明确，exit 0）；`--only docs`：PASS（exit 0）。

## 4. ④ perf harness 接 CI/verify（P1-R2-3）

- 核查：`crates/wb_headless/tests/perf_regression.rs`、`docs/benchmarks/thresholds.json` **仍不在 main**（`feat/i6-perf-regress @ 036b4bd`，`git branch --no-merged main` 仍列）。按"只读看"未复制其文件本体，避免与后续合并冲突。
- 已接入：
  - `verify.mjs` 的 `perf-regress` 阶段已识别该 harness（见 §3 第 3 点）；合入分支后 `--full`/`--perf-regress` 自动执行。
  - `.github/workflows/ci.yml` 新增 `perf-regression` 可选 job（`schedule`/`workflow_dispatch`，`continue-on-error: true`）：若两文件存在则运行 `cargo test -p wb_headless --release --test perf_regression --locked -- --ignored --nocapture`，否则打印 skip 不失败；上传 `perf_regress.json` artifact。
  - **噪声说明**（写入 ci.yml 注释与本记录）：`thresholds.json` 基线来自共享开发机 i7-12700H 3 次中位，GitHub runner 波动大；先观察 1–2 轮再转阻断；本地可 `PERF_REGRESS_NOISE_TOLERANT=1`（超阈值且波动>10%、≤1.25× 上限降级 WARN）；release profile 必需。
- **1T vs 8T 基准缺口（P1-R2-4 仍在）**：真实内核（`SimSession`/`RealDriver`）`--threads 1` vs `--threads 8` 确定性对比与性能基准仍未实现（只有 ToyDriver CLI `--threads` 测试）；`wb_headless replay/validate-content/gen/longrun/fault`、`bench`/`version` 固定 ToyDriver、CI 仅 ubuntu 均未闭。已在 `docs/TESTING.md` §7.1 与 ci.yml 注释显式登记。

## 5. ⑤ 合并 runbook 门禁矩阵（P1-R2-6）

` synthesis/ops/game_merge_runbook.md` 更新：
- §0 铁律 5 指向 §5.1 矩阵；新增 §5.1 **硬阻断矩阵 G1–G10**（fmt / clippy / `test --workspace --locked --no-fail-fast` / heavy `full_stack --ignored` / `check_deps_gate.sh` / `check_unsafe_scan.sh` / `verify.mjs --only deps` 配置一致性 / rustdoc `-D warnings` / **G9 合并后语义编译检查 `cargo check --workspace --all-targets`** / G10 docs 仓 `verify_all --fast --no-write`），逐项 CI job 对应与判据、失败回滚规则、CI 最新 run 状态记录要求；
- §5.2 可选/观察项（nextest、perf-regression、nightly-ignored、bevy_view 编译/截图、cargo-deny/audit/machete、验收基准复测）；
- §5.3 合并后推送前强制顺序（先 G9+G1–G8 全绿才推送）；
- §9 合并报告必填字段（G1–G10 逐项结果、CI 状态/离线声明、观察项）；§10 禁止事项禁止跳过任一硬门禁。

## 6. ⑥ P2 处理（≥5）

| P2 | 状态 | 处置与证据 |
|---|---|---|
| P2-R2-1 `#[allow]` 缺 reason 回退 9 处 | **已修** | 全仓扫描 48 处 `#[allow]` 均补 `reason = "…"`（保留既有邻近 `// reason:` 文案；无 reason 的 9 处补齐语义化理由）；复扫 0 处缺失；`cargo clippy -D warnings` 通过 |
| P2-R2-2 同名类型/panic 面（含 `_tests.rs` 误计） | **部分已修** | `check_layering.mjs` `isTestPath` 增 `*_tests.rs`（如 `gen/progress_tests.rs`）；重跑 panic 口径：unwrap 10→**2**、expect 80→**19**、panic=2、unreachable=5（`wb_world` 62 expect 假涨归零、真实 prod 1 expect/1 panic/4 unreachable）；同名类型 37（watchlist 29）、新模块 expect 仍在 |
| P2-R2-5 测试 helper 重复 | **部分已修** | `wb_data/tests/common/mod.rs` 收敛 4 份 `data_dir()/load_main()`（hash_and_dsl/index_match/patch_and_content/pipeline）；`wb_headless` 2 份 `tmp_dir` 未动 |
| P2-R2-6 TESTING 过时 | **已修** | `docs/TESTING.md` v1.3：line 6 测试数改 1700+；§7.1 更新 heavy 步、`docs`/`perf-regression` job、verify.mjs、`wb_headless` 子命令与 `--driver sim|real`、`gen-progress`；已知缺口同步 r2 |
| P2-R2-8 CI 治理余项 | **部分已修** | 新增阻断 `docs` job、可选 `perf-regression` job、deps 加 verify.mjs 配置一致性步；仍仅 ubuntu、nextest 观察、无 deny/audit/machete、无 bevy_view job |
| P2-R2-10 台账滞后 | **未修** | 属 state steward / merge runner；本轮未改写 `VERIFY_ALL_STATUS.md`/`game_merge_status.md`（并发冲突风险），建议合并后由 steward 刷新 |

完成 4 项 + 部分修 2 项（≥5 达标）。其余 P2-R2-3（命名前缀）、P2-R2-4（TODO 70）、P2-R2-7（verify_v0 仅 worktree staged）、P2-R2-9（bench/version ToyDriver）未动，留原 owner。

## 7. ⑦ 门禁与校验汇总（最终分支状态）

| 检查 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0（0 warning） |
| `cargo test --workspace --locked --no-fail-fast` | **1725 passed / 0 failed / 12 ignored**（58 suites） |
| `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **2 passed / 0 failed**（t15/t16，1.9 s 本机负载下） |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0**（0 warning） |
| `bash scripts/check_deps_gate.sh` | exit 0 |
| `bash scripts/check_unsafe_scan.sh` | exit 0 |
| `node scripts/verify.mjs --fast --json` | **PASS_WITH_SKIP exit 0**（PASS 4 / FAIL 0 / SKIP 3） |
| `node scripts/verify.mjs --only deps` / `--only docs` / `--only perf-regress` | PASS / PASS / SKIP（harness 未合） |
| docs `verify_all.mjs --fast --no-write --json`（GAME_REPO=worktree） | **37 total / PASS 26 / FAIL 0 / WARN 1 / SKIP 10 → gate PASS**；`arch.gate_config=PASS diffs=0` |
| docs `check_layering.mjs --json`（GAME_REPO=worktree） | **P0=0 WARN=72**；unsafe=0；unwrap=2 expect=19 panic=2 unreachable=5；allow=42；todo=70；dupTypes=37；oversized=91 |
| 对 current main（未合本分支）的 `arch.gate_config` | WARN diffs=3（预期，合并后 PASS） |

环境事件记录：① 首次 docs `verify_all --fast --no-write` 出现 `notes.themes.format FAIL`（`npm error code ECOMPROMISED`，并发 `npx tsx` 缓存竞态，环境问题非本改动；后续 GAME_REPO 实跑通过）；② 运行期间 E 盘曾报满（`df` 0 MB 可用，37 并发子进程产物叠加），按 D20 清理本任务自有 `E:\rust\target-fixpatrol-e-r2`（4.5 GB）后恢复约 9.8 GB，**提醒主进程关注 E 盘余量与并发 target 清理**。

## 8. 是否可合并与后续

- **game `fix/patrol-e-r2 @ 1f7891b` 可合并**（以 `b0eeaf6` 为基；合并前 runbook §5.1 G1–G10 复跑）：合入后 `scripts/verify.mjs|verify.config.json|verify.sh|verify.ps1` 落地、`ci.yml` 增 `docs`/`perf-regression` job、D44 三套门禁一致、rustdoc 绿、heavy 进 verify。注意：`feat/i0-verify-entry` 的文件应与本分支取并集/以本分支为准（已含其全部能力 + 修复），避免重复维护。
- **docs 仓改动已 commit，未 push**（按要求）。
- 后续建议（主进程派发）：① 合并 `feat/i6-perf-regress` 后在 main 复跑 32 指标并把 `perf-regression` job 转阻断观察；② 补真实内核 1T vs 8T 确定性/基准测试；③ `verify.mjs` 在 main 合并后把 `--strict-skip` 用于发布/合并门禁；④ 按 runbook 新矩阵执行合并后编译/测试闸门（禁止 `96a9a4a` 类编译红入 main）。

---

## 9. 第二轮复修（2026-12-18，任务 `patrol-e-r2-fix`；对应审校 `impl-review-simroot-e-r2.md` §2 B 部分 P0/P1/P2 = 0/3/6）

- 分支/worktree：`fix/patrol-e-r2` @ `E:/新worldbox项目调查/game-worktrees/fix-patrol-e-r2`；`git merge main`（main `4cf6d20`：V0-04 content bundle + V0-03 session save roundtrip）→ **merge commit `87cb3f3`**（16 冲突全取 main：15 个 allow reason / `gen_progress` `ReportInputs` / `wb_api/sim.rs` 等 + `scripts/check_deps_gate.sh` 取 main 保留 `--no-default-features` + D44；合并后重放 2 条被 main 覆盖的 doc 修复）+ **修复 commit `9bb4dd6`**（10 文件）。未 push / 未 merge 到 main。
- **P1×3（3/3 修）**：
  - B-P1-R1：`scripts/verify.mjs` workspace 级 cargo（metadata/tree/clippy/test/docs）统一 `--no-default-features`；`ci.yml` docs job 同步；`verify.mjs --only deps` 在合并树 **PASS**（normal/all 23 包、第三方白名单 12 项、0 违规；原 266 违规消除）。
  - B-P1-R2：修 main 新增 3 条 rustdoc（`chronicle/templates.rs` `render_template_text`、`session/bootstrap.rs` `SITE_FALLBACK_TOP_K`、`session/mod.rs` `bootstrap()`）+ 恢复 2 条合并被覆盖 doc 修复（`wb_render/audio/mod.rs` `events_gen`、`wb_sim/wx/weather.rs` `NATURAL_SPAWN_TABLE`）；`cargo doc -D warnings`（no-default-features 与默认 bevy）均 **exit 0**。
  - B-P1-R3：恢复 i0 **10 阶段** CI 并并集 main 能力（stage-01..10；stage-02 经 verify test 含 heavy；stage-08 = check_deps_gate.sh + check_unsafe_scan.sh + verify deps；stage-09 夜间 ubuntu+windows、stage-10 周/发布前；辅助 docs/nextest-optional/perf-regression/nightly-ignored；共 14 job，PyYAML 通过）；I0 报告 §3/§4/§5/§6/§8 与附 2 同步。
- **P2×6（6/6 处理）**：normalThirdParty 同步 12 项 + config↔sh 第三方白名单校验；perf artifact path `target/perf_regress.json`；allow 计数 49（修正口径）；I0 报告口径修正；16 冲突取 main；开放项登记（`--fast` 默认 SKIP、P1-R2-4、`verify_v0.mjs` staged、`wb_headless` tmp_dir）。另更新 `docs/TESTING.md` v1.4。
- **额外合并回归修复**：main 新增 `wb_scenario_check` 二进制后 `verify.mjs` bench 阶段 `cargo run -p wb_headless` 缺 `--bin wb_headless` 失败（exit 101）→ 已补；`--only bench` PASS（47.8s）。
- **门禁（`CARGO_TARGET_DIR=E:\rust\target-e2`）**：fmt 0；clippy（no-default-features / 默认 bevy）均 0；test `--no-default-features --locked` **1920 passed / 0 failed / 14 ignored**（64 suites）；默认 feature **1920/0/15**；heavy `full_stack --ignored` **2 passed**；rustdoc（两种 feature）0；`check_deps_gate.sh` 0；`verify.mjs --fast` **PASS_WITH_SKIP exit 0**（fmt/clippy/test+deps PASS；validate-content/replay/scenario SKIP）；`--only deps/docs/bench` PASS、`--only perf-regress` SKIP（exit 0）。
- 复验结论：**P0/P1/P2 = 0/0/6 处理完成，可合并 main**（基线 `4cf6d20`；main 再前进则按 runbook G1–G10 复跑）。

### 9.1 复验补充：第二次 merge main（`3474e3c` @ `cbcc580`，最终 `7b1268b`）

- main 在复验期间推进至 v0-16/16b `verify_v0*` + content lang pack + V0-18 `soak.mjs`/`longrun` + V0-06 fauna；再次 `git merge main`：`scripts/verify.config.json`/`scripts/verify.mjs` add/add 冲突（取本分支），随后把 main 更新的 `stageLongrun`（对齐 V0-18 真实 CLI）合入 verify.mjs，并补修 main V0-06 的 2 条 rustdoc（`fauna/species.rs`、`fauna/view.rs`）。`scripts/verify_v0*`/`verify_v0`/`soak.mjs` 取 main 最新。
- 最终门禁（`7b1268b`）：fmt 0；clippy no-default-features 0 / 默认 bevy 0；test no-default-features **2006 passed / 0 failed / 15 ignored**（67 suites）；默认 **2006/0/16**；heavy `full_stack --ignored` 2 passed；`cargo doc -D warnings`（两种 feature）0；`check_deps_gate.sh` 0；`verify.mjs --fast` PASS_WITH_SKIP exit 0；`--only deps` PASS；`--only bench` PASS。先前 `9bb4dd6` 的 1920 计数已被本轮 2006 取代。
- commit 链：`87cb3f3`（merge 4cf6d20）→ `9bb4dd6`（P1×3+P2）→ `cbcc580`（merge 3474e3c）→ **`7b1268b`**（V0-06 rustdoc + I0 报告）。未 push / 未 merge 到 main。最终 main 已再前进到 `7241d83`，合并时按 runbook G1–G10 复跑。
