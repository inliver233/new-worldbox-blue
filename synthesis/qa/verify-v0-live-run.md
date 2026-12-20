# V0 实跑 QA 快照（任务 `verify-v0-live-run`）：verify_v0 / 无头场景 / longrun / wb_app / 可玩性

> 任务：`verify-v0-live-run`（QA 实测子进程，只读运行）｜日期：2026-12-18 04:00–04:40（UTC+8）
> 被测快照：`game` 仓 `main` @ **`9933317a3736fe4c28e0b92ebab8ce95c5292193`**（`merge(fix): patrol d r2 (fix/patrol-d-r2)`），在临时 detached worktree `E:/新worldbox项目调查/game-worktrees/verify-v0-live` 上实跑（只读；未改 main/分支源码；worktree 结束已清理）。
> 说明：任务开始时 main 工作树处于 merge 中（`4f5525d`，`UU crates/wb_sim/src/session/{host,mod}.rs` 等）；等 main 合并提交完成后取 `9933317` 快照。QA 期间 main 又前进到 `f67303a`（`merge(chore): hardening S batch 1`，仅 hardening 小改动：bench/fuzz/文档/小修，16 文件 +444/−22）；本报告全部数字对应 `9933317`。
> 构建：`CARGO_TARGET_DIR=E:\rust\target-v0live`，`cargo build --release --locked -p wb_headless -p wb_app`（release，cargo/rustc 1.100.1；Node v24.11.1；Windows 11 / Git Bash，20 逻辑核）。
> 诚实纪律：本报告只写**本次实跑观测**与只读源码核对；未运行的检查一律标「未运行」；不采信旧报告数字。

---

## 0. 一页速览（TL;DR）

1. **`node scripts/verify_v0.mjs --skip-cargo`：`overall=FAIL`，exit 1**（非旧报告的 `PASS_WITH_WARNINGS`/exit 0）。原因：阶段 **E FAIL**（`wb_app --screenshot-script v0` 被当前 CLI 拒绝：`invalid --screenshot-script: v0 (expected hud|screens)`，exit 2；脚本尚未按 main 的 `hud|screens` 校准）与阶段 **F FAIL**（`longrun` 真实驱动门禁 `verdict=FAIL`，512² p99 **59.29 ms > 4 ms**）。其余：A SKIP、B PENDING、C PENDING、D PENDING、G PENDING。检查 20 项：**PASS 4 / FAIL 2 / PENDING 11 / SKIP 3**；`complete=false`；耗时 37.9 s（内部 31.2 s）。
2. **无头场景（`--driver sim`）仍是 legacy runner**（V0-08 未合）：`v0_slice` exit **2**，20 条断言 **0 pass / 2 fail（`tick_reached` 240 vs 239、`screenshot:120:Near` 缺失）/ 18 未求值（8 `not_evaluated` + 1 `state_hash_changed`（needs scenario-check）+ 9 `pending_requirements`）**（512² 3.97 s；1024² 4.03 s）；`first-minute` exit **2**，13 条断言 **0 pass / 1 fail / 12 未求值（7 `not_evaluated` + 1 `state_hash_changed` + 4 `pending_requirements`）**（512² 0.77–1.44 s）。5 件产物（metrics/trace/events/asserts/manifest）齐全，但**无截图、无 .wbs 存档**；Bootstrap/Save/Load 命令为 `CommandIgnored`。
3. **神力在 headless 中全部是「空效果 Applied」**：`RealDriver::map_power_command` 只读 `x`/`y`，忽略场景的 `center:[x,y]`（全部落到 (0,0)），且 `power_id` 用 `fnv1a(name)%4000+1` 而非内容 id；8 次 Power 命令（含越界 `(5000,5000)` lightning_storm）全部 `Receipt::Applied { effects: PowerEffects 全 0 }`，**越界未被拒**。`SimSession` 未接 `wb_sim::powers::PowerRuntime`（自有占位 handler）；`wb_app` 神力面板明确显示 `CAST: V0-07 PENDING` 且不改世界。
4. **longrun 门禁**：`--driver auto` 选 `sim`，`gate_eligible=true, gate_status=ELIGIBLE`，但 **verdict FAIL**：512²/2000 tick **p99 55.16 ms**（peak 4 ms；另一次 59.29 ms）；1024²/2000 tick **p99 158.62 ms**（peak 8 ms）。P95 很好（0.073–0.079 ms ≤ 2/4 ms），是**稀疏尖峰**（2000 tick 中 33 tick 超 regular，最大 195.7 ms @1024² tick 1899；512² 最大 87.3 ms @tick 1549）；panics=0/errors=0；Windows `rss_supported=false`。
5. **`validate-content` 子命令在 main 不存在**：`wb_headless validate-content --dir content --json`（及 `--content C0 --lint`）→ exit 1 `unknown subcommand`（`feat/i6-headless-validate-content` 未合）。
6. **wb_app（headless-cpu，release）可跑**：`--headless --screenshot-script hud --size 1024` exit 0（1.82 s，7 张 1280×720 PNG，双跑 7/7 逐字节一致）；`--screenshot-script screens` exit 0（3 张）；`--headless --screenshot-dir`（无 script）exit 0（10 张 flat）。`--smoke` 仍走旧 `DemoWorld` 128×128。**UI 默认全英文**（`Lang::En`；`assets/fonts` 中文字体资产存在但默认未启用；主菜单仅 4 按钮 NEW WORLD/CONTINUE/SETTINGS/QUIT，无独立「读取」）；角色美术仍为**程序化 `FirstAtlas`**，`assets/art/*`、`assets/ui/*` 未接线（`v0-10b-assets-bind` 未合）。
7. **存档/读档偏「回放式」**：`wb_app` 存档只写地形 18A + 元数据 + 实体位置（1024² 4,829,716 B = 4.83 MiB ≤ 8 MiB）；`restore_from_bytes` 是「按 seed/size/style 重新生成 17 步 + 回放 `plan.tick` 个 tick + 校验 content_hash/实体/state_hash」的过渡方案，**未编码 roster/life/AI/故事/神力冷却/天气/灾害**，无自动存档证据。
8. **世界「活着」存疑**：headless `SimSession` 人口 64 →（tick 101 仍 64）→（tick 201 为 30）→ 240 tick **0**，longrun 64→0（tick 300 前）；`metrics.events=0`；app `GameSession` 240 tick 也 64→16（50 tick 时 48），编年史多为 DEATH/INHERITED，未见出生。观察器 `NAME/REASON/TARGET` 为空；无天气/昼夜视觉；`events.jsonl` 43 条含 20 条 `AssertionFailed`（legacy 断言失败被写入事件流）。
9. **V0-P01…P18 实测判定（保守）**：**已满足 0 ｜ 部分 14 ｜ 未满足 3（P05/P08/P15）｜ 未运行 1（P14）**。
10. **Cargo 门禁**：`fmt --check` exit 0（27.3 s）；`clippy --workspace --all-targets --locked -- -D warnings` exit 0（181.6 s，0 warning）；`check_deps_gate.sh` exit 0（19.0 s）；`check_unsafe_scan.sh` exit 0；`verify_v0 --self-test` **29/29 pass**（2.79 s）。`cargo test --workspace` **未能完成**：E 盘被并发构建占满（04:20 时 1.9T 用满、仅剩 52 MB；`E:/rust` 下有 58 个 target 目录），rustc 报 `IO failure on output stream: no space on device`；已终止该后台任务并删除本次新建的 `E:\rust\target-v0live-full`（释放回 32 GB），因此 **A.test 状态未知**。

---

## 1. 环境与快照

| 项 | 值 |
|---|---|
| 日期（本地） | 2026-12-18 04:00–04:40 +0800（UTC 2026-12-17T20:00–20:40Z） |
| OS / Shell | Windows 11 Home China 10.0.26100 / Git Bash |
| Node / Rust | Node v24.11.1；cargo 1.100.1 (3acc79c0c 2026-11-05)；rustc 1.100.1 (20ddd0171 2026-11-25) |
| 被测提交 | `game` main `9933317a3736fe4c28e0b92ebab8ce95c5292193`（`merge(fix): patrol d r2`） |
| 工作树 | `E:/新worldbox项目调查/game-worktrees/verify-v0-live`（detached；只读；`out/` 为 gitignore；执行 `wb_app` 时在 worktree 根生成 `saves/slot1.wbsv`，已在清理时删除） |
| 构建 | `CARGO_TARGET_DIR=E:\rust\target-v0live`；`cargo build --release --locked -p wb_headless -p wb_app`；wb_headless.exe 2,189,312 B；wb_app.exe 40,908,800 B |
| 证据副本 | `synthesis/qa/verify-v0-live-run/`（v0_acceptance JSON/HTML、longrun 报告、场景 metrics/asserts、app metrics、scenario_check 干跑 JSON、截图 sha256 列表） |
| 备注 | 任务开始时 main 工作树处于 merge 中（HEAD `4f5525d`，含 `UU`），故先 `git worktree add --detach … main` 取 `4f5525d`，合并完成后 `git checkout --detach 9933317` 并重建 release（6m36s）。worktree 中 4 个 `docs/*.md` 显示 modified 仅 CRLF/LF 行尾噪声（未编辑）。 |

---

## 2. `node scripts/verify_v0.mjs --skip-cargo` 实跑（阶段 A–G）

命令（在 worktree 根，已设 `CARGO_TARGET_DIR=E:\rust\target-v0live`）：

```bash
node scripts/verify_v0.mjs --skip-cargo --target-dir 'E:\rust\target-v0live' \
  --out out/qa-v0-live/verify_skip --json > out/qa-v0-live/verify_skip.json 2> out/qa-v0-live/verify_skip.err
# 结果：exit 1；overall=FAIL；complete=false；duration_ms=31206（wall 37891 ms）
# 阶段 7：SKIP=1(A) / PENDING=4(B,C,D,G) / FAIL=2(E,F) / PASS=0
# 检查 20：PASS=4 / FAIL=2 / PENDING=11 / SKIP=3 / WARN=0
```

产物副本：`synthesis/qa/verify-v0-live-run/v0_acceptance_skip_cargo.json` / `.html`。

### 2.1 能力探测（runtime+static，预构建 release 二进制）

```json
{
  "source": "runtime+static", "runtime_probed": true,
  "runtime_drivers": ["toy","sim","real"],
  "runtime_subcommands": ["scenario","bench","gen-progress","longrun","soak","list","version","help"],
  "has_real_driver": true, "has_v0_scenario": true, "has_first_minute": true, "can_run_scenario": true,
  "scenario_runner_wired": false, "builtin_scenarios": false, "has_longrun": true,
  "headless_flags": {"driver":true,"save":false,"load":false,"dual":true,"scenario_file":true,"json":true},
  "app_flags": {"screenshot":true,"screenshot_script":true,"soak":false,"play":false,"auto_start":false,
                "seed":true,"size":true,"metrics":true,"out":false,"screenshot_dir":true,"headless":true,
                "shot_set":false,"screen":true,"ticks":true,"frames":true,"save_path":true,"can_capture_matrix":true},
  "app_bevy_view_feature": true,
  "binaries": {"headless":"E:/rust/target-v0live/release/wb_headless.exe","app":"E:/rust/target-v0live/release/wb_app.exe"}
}
```

### 2.2 阶段逐条状态

| 阶段 | 状态 | 耗时 | 检查项实测 |
|---|---|---:|---|
| **A 门禁** | **SKIP** | 1 ms | `A.fmt`/`A.clippy`/`A.test` 均 SKIP（`--skip-cargo`）。另见 §4 单独门禁：fmt PASS、clippy PASS、deps PASS、unsafe PASS、test 未完成（磁盘满）。 |
| **B headless 场景** | **PENDING** | 5502 ms | `B.capability` **PASS**（real/sim driver + v0_slice 可用，但 `scenario_runner_wired=false` → 注明 legacy）。`B.scenario_run` **PENDING**：legacy runner（exit 2；total=20、pass=0、fail=2、not_evaluated=8、pending_requirements=9、断言未求值 17 条；5/5 产物：metrics 11730 B / trace 7455 B / events 18008 B / asserts 6015 B / manifest 1567 B；screenshots 0；1024²/240t 耗时 4028 ms；hash `0x964f6e22f91e50dd`）。`B.first_minute` **PENDING**：legacy（exit 2；total=13、pass=0、fail=1（`tick_reached` 120 vs 119）、pending 12；5/5 产物；screenshots 0；512²/120t 1436 ms）。 |
| **C 双跑确定性** | **PENDING** | 5711 ms | `C.dual_run` **PASS**：1024² v0_slice（sim 驱动）两跑 `hash`/`hash_raw` 一致 `0x964f6e22f91e50dd`；`trace.jsonl` sha256 两跑 `607712ad3cf6ca94`、`events.jsonl` sha256 `4cba94ed25aeab1b` 一致（注记：legacy runner，仅证明当前 sim 驱动可复现，V0-P16 完整结论待 V0-08）。`C.save_resume_hash` **PENDING**：CLI 无 `--save/--load`。 |
| **D DA-06** | **PENDING** | 8 ms | `D.da06_assertion` PENDING（`save_load_roundtrip`、`save_file_written` 为 `pending_requirements`）。`D.save_artifact` PENDING（输出中无 `.wbs`）。`D.preserved_state` PENDING（连续运行 population=0、events=43）。 |
| **E 截图基线** | **FAIL** | 3843 ms | `E.baseline_validation` **PASS**：17 张 flat 预备基线（`01_main_menu.png`…`10_world_speed2_after_ticks.png` + `v0_12_01_hud.png`…`v0_12_07_minimap_overview.png`，排除 `i5_wbrender.png`）全部 1280×720、≥10240 B、非纯色（UI 低色数放宽）。`E.baselines_present` **PENDING**：规范 `tests/screenshots/v0/` 下 0 张 PNG（仅 README）。`E.capture_compare` **FAIL**：verify_v0 选择 `--screenshot-script v0` 采集，wb_app 返回 exit 2 `invalid --screenshot-script: v0 (expected hud|screens)`。 |
| **F soak** | **FAIL** | 4264 ms | `F.app_soak` **PENDING**（wb_app 无 `--soak`）。`F.longrun` **FAIL**：driver=sim、gate_eligible=true、gate_status=ELIGIBLE；`verdict=FAIL`，`step_ms p99 59.2898 ms > peak limit 4.0000 ms`；P95 0.0871 ms ≤ 2 ms；panics 0、errors 0、ticks 2000/2000；RSS SKIP（`rss_supported=false`）。 |
| **G 性能预算** | **PENDING** | 3 ms | `G.longrun_thresholds` **PASS**（`docs/benchmarks/longrun_thresholds.json` v1.1：512² 2/4 ms、1024² 4/8 ms）。`G.thresholds` PENDING（`docs/benchmarks/thresholds.json` 不存在）。`G.perf_regress` PENDING（无 `perf_regress.json`；`feat/i6-perf-regress` 未合）。`G.budget` PENDING（阶段 B 为 legacy 运行，不作预算证据）。 |

### 2.3 自检

`node --test scripts/verify_v0.test.mjs` → **29 tests / 29 pass / 0 fail**（2.79 s）。

---

## 3. 关键命令逐项实跑（预构建 release 二进制）

所有产物原始日志/JSON 在 worktree `out/qa-v0-live/`（随 worktree 清理），已选关键证据复制到 `synthesis/qa/verify-v0-live-run/`。

### 3.1 `wb_headless list` / `version`

- `list`：`subcommands: scenario, bench, gen-progress, longrun, soak, list, version, help`；`drivers: toy …, sim/real (wb_sim::session::SimSession via RealDriver; gate eligible when gen.ran=true); available=sim, toy`；`longrun_budget: 512=>TIER-01 regular 2.0ms/peak 4.0ms; 1024=>TIER-02 regular 4.0ms/peak 8.0ms`；exit 0。
- `version`：`wb_headless 0.1.0 (schema_version=1, driver=toy)`。

### 3.2 `scenario v0_slice --driver sim`（seed 3271 / size 512 / 240 tick）

```bash
wb_headless scenario v0_slice --scenario-file crates/wb_headless/scenarios/v0_slice.ron \
  --driver sim --seed 3271 --size 512 --ticks 240 --out out/qa-v0-live/v0_slice_512 --json
```

- **exit 2，wall 3965 ms**（metrics `elapsed_ms=383.7`）；stderr 末行 `assertions failed for scenario v0_slice … hash=0x17bee356dc6d6756`。
- 断言（20）：**pass 0 / fail 2 / 未求值 18**（verify_v0 归类）；asserts.txt 的 `actual` 分布：`not_evaluated` 8、`pending_requirements` 9、`state_hash_changed` 1（`hash_ne without expected`，需 scenario-check）、`tick_reached` 1、`screenshot` `missing` 1。
  - fail：`tick_reached`（metric tick=240，断言期望 239，off-by-one）；`screenshot:120:Near`（`screenshots/v0_slice_120_Near.png` 缺失，wb_headless 无截图能力）。
  - not_evaluated（8）：`no_error`、`tick_milestones`、`artifacts_metrics`、`artifacts_trace`、`artifacts_events`、`artifacts_asserts`、`artifacts_manifest`、`dual_deterministic`（asserts.txt 逐条写明 `evaluated by scenario-check (scenario_runner); legacy scenario runner does not evaluate it`）；`state_hash_changed`（same: needs scenario-check）。
  - pending_requirements（9）：`bootstrap_population`、`births_observed`、`deaths_observed`、`powers_used`、`powers_refused`、`world_hash_cadence`、`world_hash_count_metric`、`save_load_roundtrip`、`save_file_written`（全部 `requires_driver=real`）。
- 产物：`metrics.json`、`trace.jsonl`、`events.jsonl`、`events.log`、`summary.txt`、`asserts.txt`、`manifest.json`；**无 screenshots/、无 save/*.wbs**。
- `metrics.metrics`：`tick=240, population=0, settlements=1, realms=0, events=0, commands=8, duplicates=0, due_systems=13733, deferred=0, budget_used=63, budget_max=512, steps=240`；`step_ms {p50 0.0221, p95 0.0631, p99 11.6264, max 91.2541, mean 0.861}`；`driver="sim"`；`notes` 注明 hash 仅取 `SimSession::snapshot_state_hash().world_hash` 前 8 字节、`data_hash/content_hash/rule_hash/fixture_sha256` 仍为 FNV 占位。
- 事件（43）：`CommandIgnored 3`（`Bootstrap`@0、`Save`@120、`Load`@121）、`CommandQueued 8`、`SessionControl 1`（SetSpeed 1）、`Receipt 8`、`TickMilestone 3`、`AssertionFailed 20`。
  - **8 条 Receipt 全为 `Applied` 且 `PowerEffects{terrain_edits:0, weather_cells:0, hazards:0, scheduled:0, favor_delta:0, modifiers:0, facts:0}`**；tick 112 的越界 `lightning_storm (5000,5000)` 也是 `Applied affected=17`——原因：`RealDriver::map_power_command`（`crates/wb_headless/src/real_driver.rs:80-112`）只读 `x`/`y` 不读场景的 `center:[x,y]`，且 `power_id=fnv1a_16(name)%4000+1` 不是内容注册 id；`SimSession` 的 `PowerHost::apply_power` / 命令路径未接 `wb_sim::powers::PowerRuntime`（`crates/wb_sim/src/session/host.rs:1475-1566` 自解析并默认效果）。
  - `TickMilestone`：`tick=1 pop=64 settlements=1 events=0`、`tick=101 pop=64 …`、`tick=201 pop=30 …` → 终态 `population=0`（约 240 tick 内灭绝），`events` 恒 0。
- `wb_slice_512_metrics.json` / `v0_slice_512_asserts.txt` 已存档。

### 3.3 `scenario first-minute --driver sim`（512² / 120 tick）

- **exit 2，wall 770 ms**（verify_v0 内 1436 ms）；hash `0x32a0d6d7570dc72a`。
- 断言 13：**pass 0 / fail 1（`tick_reached` 120 vs 119）/ 未求值 12**（`not_evaluated` 7：`no_error`、`events_non_empty`、`tick_milestones`、`dual_deterministic`、`artifacts_metrics`、`artifacts_trace`、`artifacts_manifest`；`state_hash_changed` 1；`pending_requirements` 4：`bootstrap_population`、`powers_used`、`powers_not_refused`、`save_load_roundtrip`）。
- metrics：`tick=120, population=64, settlements=1, events=0, commands=3, steps=120`。
- 产物 5/5 + summary/events.log；无截图、无存档。

### 3.4 `wb_scenario_check` 干跑（扩展断言求值器，仅 ToyDriver）

- `wb_scenario_check crates/wb_headless/scenarios/v0_slice.ron --out out/qa-v0-live/v0_slice_dry --json` → **exit 0**；19 检查 **10 pass / 9 pending**（pending 即 9 条 `requires_driver: real`）。
- `first-minute.ron` 干跑 → **exit 0**；13 检查 **9 pass / 4 pending**。
- 说明：扩展断言的求值代码存在，但**未接到 `wb_headless scenario --driver sim`**（V0-08 未合）。存档：`v0_slice_dry_scenario_check.json`、`first_minute_dry_scenario_check.json`。

### 3.5 `longrun`（真实驱动门禁）

```bash
wb_headless longrun --size 512  --ticks 2000 --driver auto --seed 3271 --out out/qa-v0-live/longrun512  --json  # exit 2, wall 3.54 s
wb_headless longrun --size 1024 --ticks 2000 --driver auto --seed 3271 --out out/qa-v0-live/longrun1024 --json  # exit 2, wall 8.36 s
```

| 指标 | 512² / 2000 tick | 1024² / 2000 tick | 预算（512 TIER-01 / 1024 TIER-02） |
|---|---:|---:|---|
| driver / gate | `sim` / `gate_eligible=true`, `ELIGIBLE` | `sim` / `gate_eligible=true`, `ELIGIBLE` | — |
| verdict | **FAIL**：p99 55.1611 ms > peak 4.0 ms | **FAIL**：p99 158.6188 ms > peak 8.0 ms | — |
| step_ms p50 / mean / p95 | 0.0194 / 0.979 / **0.0725** | 0.0195 / 2.682 / **0.0792** | p95 ≤ 2 / ≤ 4 ms（PASS） |
| step_ms p99 / max | **55.16** / 87.29 ms | **158.62** / 195.73 ms | p99 ≤ 4 / ≤ 8 ms（**FAIL**） |
| over_budget_ticks / total_debt | 33 / 1829.2 ms | 33 / 5179.1 ms | — |
| 最大尖峰 tick | tick 1549（debt 85.29 ms） | tick 1899（debt 191.73 ms） | — |
| gen | ran=true，283.3 ms；world_mem 4,235,808 B；land 138,820；tree 16,551；biome_kinds 25 | ran=true，1042.7 ms | — |
| live_entities start→end (max) | 64 → **0** (64) | 64 → **0** | — |
| panics / errors / ticks | 0 / 0 / 2000 | 0 / 0 / 2000 | 0 / 0 / 2000 |
| RSS | `rss_supported=false`（N/A，不伪造） | 同左 | Windows N/A |
| 直方图 | 1857 tick <0.05 ms；33 tick 0.5–1 ms；32 tick >8 ms | （类似稀疏尖峰） | — |

- verify_v0 内再跑一次 512²：p99 **59.2898 ms**（波动 55–59 ms），同判 FAIL。
- 报告存档：`longrun_512_2000.json`、`longrun_1024_2000.json`。
- 备注：`longrun` 的 `driver_metrics` 里 `population=0/events=0`，`live_entities` 从 64 掉到 0（与 v0_slice 一致）；`events_total` 仅统计 RealDriver `StepReport.events`（非完整事件流）。

### 3.6 `validate-content`

```bash
wb_headless validate-content --dir content --json   # exit 1: error: unknown subcommand `validate-content` (expected scenario, bench, gen-progress, longrun, list, version or help)
wb_headless validate-content --content C0 --lint    # exit 1 同上
```

main 尚无该子命令（`crates/wb_data/src/validate.rs` 有库函数 `validate_content`；CLI 在未合分支 `feat/i6-headless-validate-content`）。**errors/warnings 无法由该命令给出（未运行/不适用）**。

### 3.7 `wb_app`（headless-cpu；未启动窗口，避免挂起 GUI）

```bash
wb_app --headless --screenshot-script hud --screenshot-dir out/qa-v0-live/app_hud_1024 \
  --metrics out/qa-v0-live/app_hud_1024/metrics.json --seed 3271 --size 1024
wb_app --headless --screenshot-script screens --screenshot-dir out/qa-v0-live/app_screens \
  --metrics out/qa-v0-live/app_screens/metrics.json --seed 3271 --size 1024
wb_app --headless --screenshot-dir out/qa-v0-live/app_flat --metrics out/qa-v0-live/app_flat/metrics.json --seed 3271 --size 512
wb_app --smoke
```

| 命令 | exit | 耗时 | 结果 |
|---|---:|---:|---|
| `--headless --screenshot-script hud --size 1024` | 0 | 1.82 s | 7 张 PNG（`v0_12_01_hud`、`02_observer`、`03_chronicle`、`04_powers`、`05_save`、`06_paused`、`07_minimap_overview`），每张 1280×720 / 3,687,468 B；metrics：`backend=headless-cpu, gen_ms=1013.4, load_ms=1015.8, first_frame_ms=1572.3, ticks=240, population=16, settlements=4, ai_actors=48, story_events=39, ai_decisions=11520, state_hash=5d2b791a270c7104, content_hash=300674…8ea4, instances=0, draw_calls=1, lod=OVERVIEW, zoom=0.0391, px_per_cell=0.625, frames=34, avg_frame_ms=0, fps=0`；第二次同参数重跑 **7/7 PNG sha256 逐字节一致**；写出 `saves/slot1.wbsv` 4,829,716 B。 |
| `--headless --screenshot-script screens` | 0 | 2.18 s | 3 张 PNG：`v0_12_screens_01_main_menu`、`02_new_world`、`03_loading`（均 1280×720 / 3,687,468 B）。 |
| `--headless --screenshot-dir`（无 script，512²） | 0 | ~2 s | 10 张 PNG（`01_main_menu`…`10_world_speed2_after_ticks`）；metrics：`gen_ms=548.0, load_ms=550.1, ticks=50, pop=48, instances=1005, draw_calls=3, lod=TILES, zoom=1.0, px_per_cell=16.0, state_hash=ff24b9c4418b7266`。 |
| `--screenshot-script v0`（headless 或否） | **2** | 即时 | `invalid --screenshot-script: v0 (expected hud|screens)`（parse 阶段即退，不会进 Bevy 窗口）。 |
| `--smoke` | 0 | 即时 | `wb_app smoke: seed=3271 world=128x128 cells visible_chunks=4 instances=991 draw_calls=2 …`（仍是旧 DemoWorld 128×128 夹具）。 |
| `--screenshot <path>`（不带 `--headless`） | 未运行 | — | 会启动 Bevy 窗口（GUI），按任务要求不启动；headless 路径用 `--headless --screenshot`/`--screenshot-dir` 验证。 |

**截图目检（headless CPU 软光栅 2× 最近邻 1280×720）**：

- `v0_12_screens_01_main_menu.png`：标题 `NEW WORLD BOX / A LIVING WORLD SIMULATION`、`V0.1 FIRST SCREEN`；按钮 **NEW WORLD / CONTINUE / SETTINGS / QUIT**（4 个，无独立「读取/LOAD」）；状态行 `SAVE FOUND`（因 `saves/slot1.wbsv` 存在）；底部快捷键提示；**全英文**。
- `02_new_world.png`：`NEW WORLD`，SEED 输入框 `3271` + RANDOM，SIZE `512X512`/`1024X1024`（选中 1024），STYLE 4 项（选中 WATERSHED），PRESET `FHE DEFAULT TEMPERATE LAND 58%`，START/BACK；**全英文**。
- `03_loading.png`：`GENERATING WORLD`，`SEED 3271 SIZE 1024 STYLE WATERSHED`，进度条 9/17 `CLIMATE`，TIP 行；正常。
- `v0_12_01_hud.png`：顶栏 `WORLD 3271 / 1024 WATERSHED`、`Y1 AUTUMN D11 00:00 / 1X T240`、`POP 16 / ENT 995 / DC 3`；世界视图为程序化像素地形（大面积灰/蓝 + 树 + 人物精灵），底栏 `OBSERVE / PLACE / POWERS`、`VIEW / FOLLOW / LOCATE / LAYERS / PIN`、`1X 2X 5X 10X` 与暂停/逐步、`SPEED 1X ACH --`、`16.0PX 100%`、`DET TILES DETERMINISTIC`；右下小地图（真实 `bake_thumbnail` + 视口框）；**全英文**。
- `v0_12_02_observer.png`：`OBSERVER: PERSON #1`：NAME **空**、ID #1、SEX MALE、AGE 26 Y、STAGE ADULT、ACTION WALKING、REASON 空、TARGET 空、HEALTH 20%、MOOD 500/1000、POS 71,69、HOME HH #1、SETTLE SET #1 + HUNGER/ENERGY/SOCIAL/SAFETY/HEALTH 条；LOCATE/FOLLOW 按钮。**姓名/原因/目标无数据**（`—` 占位在该字体下不显示）。
- `v0_12_03_chronicle.png`：`CHRONICLE (39)`，过滤 ALL/LIFE/WORLD/DISASTER；列表 10 条均为 `LIFE DEATH / LIFE FAMILY`（如 `PERSON #39 DIED`、`PERSON #41 INHERITED`），带日期时间；`DETAIL: PERSON #41 INHERITED / CELL 958,69` + LOCATE 按钮；未见出生/神力/天气条目（240t 观测窗内）。
- `v0_12_04_powers.png`：`POWERS (12)`、`V0 SUBSET 12 / CONTENT PENDING`，网格 12 项（SPAWN PERSON/RAIN/FIRE/LIGHTNING/EARTHQUAKE/VOLCANO/TSUNAMI/HEAL/HARM/FUND/MEDIATE/UNDO），选中 RAIN，预览圈 + `RAIN: LAND OK`；说明文字 **`RAIN: BRING RAIN OVER AN AREA (V0-07 PENDING)`**、**`SELECT POWER / CLICK LAND TO PREVIEW (CAST: V0-07 PENDING)`**。
- `v0_12_05_save.png`：`SAVE / LOAD` 面板：SLOT `slot1.wbsv`、SEED 3271、SIZE 1024X1024、TICK 240、DATE、POP 16、ENT 16、BYTES 4829716；toast `WORLD SAVED: 4829716 BYTES`；SAVE/LOAD/CLOSE。SAVE/LOAD、CLOSE 按钮可点；未见自动存档提示。
- `v0_12_06_paused.png` / `07_minimap_overview.png`：暂停态与 FIT 全图（大陆/雪原/山脉/森林/河流/海洋可辨，`0.6PX 4%`，LOD OVERVIEW，小地图叠加）。
- **与提交基线对比**：`tests/screenshots/` 的 flat `01`–`10` 是 V0-12 之前旧 UI（无 HUD/底栏，`N: NEW WORLD`、`ENT 999`，`NO SAVE FOUND`），与当前界面/像素均不同（sha256 全 DIFF）；提交的 `v0_12_*.png` 为 **512² CONTINENT**（metrics `state_hash=50193359aa55b868`），本次为 1024² WATERSHED（`state_hash=5d2b791a270c7104`），字节自然不同，且说明无规格化 `tests/screenshots/v0/` 矩阵。

**代码核对（只读）**：

- 神力：`crates/wb_app/src/app_shell.rs:753-754,1797,1839`、`panels/power_picker.rs:4`、`ui/powers.rs:10` 明确「待 V0-07 接线」诚实 toast、不改世界/state_hash；`wb_app` 全部 `grep wb_sim::powers/PowerHost/apply_power/PowerRuntime` = 0 命中。
- 美术/字体：`wb_app` 全部走 `crate::atlas::first_atlas()`（`app_shell.rs:227`、`headless.rs:43`、`main.rs:211/654`、`raster.rs`、`scene.rs`）——程序化 512×512 图集；`assets/art/*.png`、`assets/ui/*` 未被加载（`grep assets/art` 0 命中）；`ui/font.rs` 使用内置 5×7 ASCII 位图，`cjk_font_available()` 仅探测 `assets/fonts/bitmap8.json|fusion-pixel-12px.ttf`（盘上存在：assets 共 56 文件），`i18n.rs` 默认 `Lang::En`，`L` 键 / `try_set_lang(Zh)` 为运行期入口；`app_shell.rs:253` 以 `state.lang` 设语。headless 脚本不切语言 → 截图全英文。
- 存档：`crates/wb_app/src/session/mod.rs:919-1035`：`save_bytes` = `wb_save::SaveBuilder`（地形 18A + `WorldMeta` + 实体位置 `TestEntity` + `AppSaveMeta` JSON）；`restore_from_bytes` 走 `LoadJob::restore_from_bytes` → **`finish_restore` 按 seed/size/style 重新生成 17 步 + 回放 `plan.tick` 个 tick + 校验 content_hash/tick/实体/state_hash**（注释自述「`AiState`/`StoryState` 尚无真实段编码…过渡方案（V0-03 前）」）；`save_roundtrip.rs` 集成测试存在（F5 存档→退出→Continue→`state_hash`/tick/pop/entities 一致），本次因磁盘/时间未复跑。
- 会话：`wb_app` 用自有 `crates/wb_app/src/session/GameSession`（直接调 `tick_life`/`step_economy`/`tick_story`/`planning_phase_step` + 手写移动胶水），**未消费 `wb_sim::session::SimSession`**；`grep fauna|wx::|powers|poli::` 在 `wb_app/src/session/mod.rs` = 0 命中。headless 侧 `SimSession` 与 app `GameSession` 是两套真源。
- 世界活体：app 240 tick `population` 16（4 聚落，初始约 48）；headless SimSession 240 tick 0（64 起）。编年史 39 条里可见的 10 条为死亡/继承；未见出生。

### 3.8 其他门禁

| 命令 | 结果 | 耗时 |
|---|---|---:|
| `cargo fmt --all -- --check`（full verify_v0 内） | **exit 0**（无格式差异） | 27.3 s |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`（full verify_v0 内） | **exit 0**，dev profile finished 2m58s，0 warning | 181.6 s |
| `bash scripts/check_deps_gate.sh`（PATH 含 cargo） | **exit 0**：「依赖门禁通过：13 active + wb_script 保留未创建；normal 第三方白名单=[arrayvec bitflags cfg-if proc-macro2 quote ron serde serde_core serde_derive syn typeid unicode-ident]、dev 第三方白名单=[]；R0 v0.3 依赖方向合规。」 | 19.0 s |
| `bash scripts/check_unsafe_scan.sh` | **exit 0**：「unsafe 文本扫描通过。」 | <1 s |
| `cargo test --workspace --locked` | **未完成**：磁盘满（见 §4） | — |
| `node --test scripts/verify_v0.test.mjs` | **29/29 pass** | 2.79 s |

---

## 4. full `verify_v0`（含 cargo）与磁盘事件（诚实记录）

- 尝试命令：`node scripts/verify_v0.mjs --target-dir 'E:\rust\target-v0live-full' --out out/qa-v0-live/verify_full --json`（后台，约 04:11 启动）。
- 进展（来自 `out/qa-v0-live/verify_full/logs/`）：
  - `A.fmt`：**exit 0**，27,256 ms（PASS）。
  - `A.clippy`：**exit 0**，181,554 ms（PASS，0 warning）。
  - `A.test`：编译/链接中，04:20 左右 E 盘空间从 59 GB 跌至 **52 MB**（`df`: 1.9T/1.9T 用满；`E:/rust` 下同时存在 **58 个** target 目录，并发构建；我们的 `target-v0live-full` 当时 3.6 GB），rustc 报 `rustc-LLVM ERROR: IO failure on output stream: no space on device`（`bevy_camera`/`bevy_light` 编译失败）。随后已 `taskkill /PID 114288 /T /F` 终止该后台 verify_full 进程树，并 `rm -rf E:/rust/target-v0live-full`（本次新建的临时构建目录，可再生成），E 盘恢复约 32 GB 可用。
- 结论：**full verify_v0 未产出最终 JSON**；阶段 B–G 以 §2 的 `--skip-cargo` 实跑为准（Phase A fmt/clippy 已由本次 full 运行日志实证 PASS；test 未完成、状态未知；B–G 在 full 中未运行）。
- 教训：并发 37 槽位 `cargo` 构建把 E 盘打满会令所有构建/写盘失败（含 Claude 临时目录），建议主进程/调度侧做磁盘配额（限制同时在飞 target 目录/清理旧 target，或把 `CARGO_TARGET_DIR` 拆到不同盘/先 `cargo clean`）。

---

## 5. V0-P01…P18 实测判定（`9933317`）

> 分类：**已满足** = 本次实跑/截图/命令全部满足验收条件；**部分** = 有实测证据但有关键条件缺；**未满足** = 实测显示未达或链路未接线；**未运行** = 验收动作本身未执行。
> 统计：**已满足 0 ｜ 部分 14 ｜ 未满足 3（P05、P08、P15）｜ 未运行 1（P14）**。

| ID | 状态 | 实测证据（本次） | 关键缺口 |
|---|---|---|---|
| **V0-P01** 主菜单（继续/新世界/读取/设置/退出；≤3 s、中文正常） | **部分** | `--headless --screenshot-script screens` 产出 `v0_12_screens_01_main_menu.png`；菜单有 NEW WORLD / CONTINUE / SETTINGS / QUIT，`SAVE FOUND` 状态行、按钮可用态；headless 启动+渲染即时（1.8–2.2 s 含全套）。 | 无独立「读取」按钮（仅 Continue）；**全英文**（默认 `Lang::En`；中文串+`assets/fonts` 在位但未在默认/截图路径启用）；未启动 Bevy 窗口，未测真实启动到可交互 ≤3 s；`--screenshot-script v0` 不存在。 |
| **V0-P02** 新世界页 + 生成进度 | **部分** | `02_new_world.png`：seed 3271 可编辑、512/1024（默认 1024）、style、preset、START/BACK；`03_loading.png`：进度条 9/17 `CLIMATE`、seed/size/style、TIP；headless 1024² `gen_ms=1013.4`、`load_ms=1015.8`、`first_frame_ms=1572.3`（<3 s）。 | 全英文；未用交互输入（ScriptedInput）实跑改种子/点开始；无 Bevy 窗口帧时间；进度节流/Esc 取消未验证。 |
| **V0-P03** 1024² 世界生成首屏（≥8 生境、植被、生物精灵、火种聚落） | **部分** | 1024² Watershed 真实生成（headless gen 1013 ms；longrun gen 1042.7 ms；512² longrun 25 biome kinds present、land 138,820、tree 16,551）；`v0_12_01_hud.png`/`07_minimap_overview.png` 可见像素地形（大陆/海洋/河流/雪/山/森林等可辨）、树、人物精灵；metrics settlements=4、population 16。 | **程序化图集**（`FirstAtlas`），`assets/art` 真实像素资产未接线；**无可见火种聚落/建筑**（仅树与人）；近/中/远 3 缩放截图未按真实资产产出；首屏具体落在灰色地带（视觉一般）。 |
| **V0-P04** HUD 年/季/日/时段与速度（1×/2×/5×/10×、暂停、逐步、实测倍率） | **部分** | 顶栏 `Y1 AUTUMN D11 00:00`、`1X T240`；速度条 `1X 2X 5X 10X` + 暂停/逐步按钮；`SPEED 1X ACH --`；headless `ticks=240`；源码有输入路由（`Space`/`Digit1..`/`.`）。 | `speed_achieved` 无实测值（显示 `--`、metrics 无字段）；headless 脚本未按 2×/5×/10× 实测倍率；暂停/逐步交互未在自动脚本验证；全英文。 |
| **V0-P05** 昼夜与天气（四时段色偏；雨视觉+影响） | **未满足** | 仅见单一时刻 `D11 00:00` 截图，无四时段对比；无天气视觉；headless `events=0`、无天气事件；app 神力面板明示 `V0-07 PENDING`（雨无处施放）；无天气面板/日志。 | 天气/光照视觉绑定与神力降雨链路均未接线/未验证。 |
| **V0-P06** 生物行为（移动/觅食/躲捕/出生或死亡 ≥3 类） | **部分** | 移动：观察器 `ACTION WALKING`、app 实体位置/`ai_decisions=11520`；死亡：编年史 `PERSON #N DIED`、headless pop 64→30→0、app 64→16@240t；`story_events=39`。 | **仅 2 类可证（<3）**：无出生（人口单调下降至 0）、未见觅食/捕食/躲避；app 未接 `wb_sim::fauna`/wx；headless 无 `births_observed`/`deaths_observed` 真实求值。 |
| **V0-P07** 观察器（姓名/性别/年龄/动作/原因/目标/需求/健康/位置） | **部分** | `v0_12_02_observer.png`：真实个体 ID/性别/年龄/阶段/动作(WALKING)/健康 20%/心情/位置/家/聚落 + 4 需求条 + 健康条；LOCATE/FOLLOW。 | **NAME / REASON / TARGET 为空**（`—` 占位在该字体不渲染；`Person` 无姓名数据；动作原因/目标未导出）；全英文。 |
| **V0-P08** 神力 5 项（预览圈/回执 toast/可见后果/非法落点被拒说明） | **未满足** | 预览圈可画（`RAIN: LAND OK`），面板 12 项；但面板明示 `CAST: V0-07 PENDING`——点击只出「待接线」toast、**不改世界**（grep `wb_sim::powers` in wb_app = 0）；headless 场景 8 次 Power 全为 `Applied` 且 `PowerEffects` 全 0，越界 `(5000,5000)` 未拒（`center` 被忽略、id 错配），`SimSession` 未接 `PowerRuntime`。 | 神力执行/拒绝原因/冷却/撤销/可见后果全链未接线。 |
| **V0-P09** 编年史/事件面板（出生/死亡/神力/天气/世界创建，可点定位，toast） | **部分** | `v0_12_03_chronicle.png`：`CHRONICLE (39)`、过滤 ALL/LIFE/WORLD/DISASTER、列表带日期与 `PERSON #N DIED/INHERITED`、`DETAIL` + `CELL 958,69` + LOCATE；app 源码映射 Genesis+16 类 LifeEvent；toast 队列存在。 | 观测窗口内只有死亡/继承；无神力/天气条目（未接线）；无名、英文模板；点击定位/滚动交互未自动验证；未见 toast 新事件提示（仅存档 toast）。 |
| **V0-P10** 存档（手动槽、自动存档、成功与元数据） | **部分** | `v0_12_05_save.png` + toast `WORLD SAVED: 4829716 BYTES`；真实 WBSV 4,829,716 B（1024²，≤8 MiB）；面板显示 SLOT/SEED/SIZE/TICK/DATE/POP/ENT/BYTES；`GameSession::save_to` 走 `wb_save::SaveBuilder`。 | 无自动存档证据（时间轮未接？未验证）；存档仅地形+元数据+实体位置（非完整状态，见 P12）；无损坏档 UI 实测；全英文。 |
| **V0-P11** 读档/继续（同世界同 tick；续跑 200t 与不中断 world_hash 一致 DA-06） | **部分** | 主菜单 `SAVE FOUND`/Continue 可启用（`02` 截图 `SAVE FOUND`）；`crates/wb_app/tests/save_roundtrip.rs` 存在（F5→退出→Continue→tick/pop/实体/state_hash 一致）；`Continue` 走分帧 `LoadJob`。 | **未复跑该测试**（磁盘满/未构建 debug）；恢复是「重新生成 17 步 + 回放 tick」的过渡实现（非真状态恢复）；headless `v0_slice` Save/Load 为 `CommandIgnored`（DA-06 断言 pending；C.save_resume_hash PENDING；D 全 PENDING）；无 200 tick 续跑对比实测。 |
| **V0-P12** 存读档后人物/地形改动/冷却/事件日志都在 | **部分** | 存档文件含地形 18A + 实体位置；`finish_restore` 校验 tick/实体/content_hash/state_hash；`state_hash` 由确定性重放保证。 | 存档**未编码** roster/life/ai/story/powers 冷却/天气/灾害/事件日志；无逐项状态比对 JSON；app 无地形编辑（神力未接）故「地形改动保留」不可测；`t0_*` wb_save 真实段测试未在本次运行。 |
| **V0-P13** 镜头（拖拽/键盘平移、滚轮连续缩放锚点保持、近/远景） | **部分** | app 有 `pan_screen`/`zoom_at_screen`/`zoom_step`/`zoom_fit` 与 Bevy 输入处理（拖拽/滚轮/WASD/方向键/Fit）；flat tour 产出 zoom 1.0/0.5/0.25/FIT/2.0 截图；`07_minimap_overview` 全图 0.6 px/格；`wb_render::camera` 锚点契约在 main。 | 未找到/未复跑 app 级「锚点漂移 ≤1 RT 像素」单测；交互 GUI 拖拽/滚轮未实测；全英文提示。 |
| **V0-P14** 连续游玩 10 分钟（混合倍率/神力/缩放/面板/存读档）不崩不卡不死内存增长 | **未运行** | 仅跑过 headless `longrun` 2000 tick（3.5–8.4 s，panics 0/errors 0）；app headless hud tour 240 tick（1.8 s）。 | `wb_app --soak` 不存在；无 10 分钟混合操作 soak、无 RSS 增长/FPS 采样；神力/缩放/存读档混合路径未跑。 |
| **V0-P15** 1× ≥60 FPS、单步 P95 ≤4 ms@1024²、RSS ≤512 MiB | **未满足** | 实测 1024²/512² `longrun` P95 0.079/0.073 ms（达标）；但 **P99 158.62 ms@1024²、55.16–59.29 ms@512²**（远超 peak 8/4 ms）→ gate verdict **FAIL**；33/2000 tick 超 regular，最大 195.7 ms；app metrics `fps=0`（headless 未测帧率）；RSS `rss_supported=false`（Windows N/A）。 | 稀疏尖峰未解（疑似哈希 cadence/全图 digest 等，需 profile）；无 app 帧率实测；无 RSS 实测；`thresholds.json`/`perf_regress.json` 缺（G PENDING）。 |
| **V0-P16** 同 seed 同命令序列两启动：world_hash/截图逐像素一致 | **部分** | `C.dual_run` PASS：1024² v0_slice 双跑 hash 一致 `0x964f6e22f91e50dd`，trace sha256 一致、events sha256 一致；app headless hud tour 双跑 **7/7 PNG sha256 逐字节一致**（`5d2b791a270c7104`）。 | 仍是 legacy runner（断言未求值）；app 截图仅 headless-cpu，Bevy 窗口截图未比；缺 `--screenshot-script v0` 全流程双跑；v0_slice 真实断言双跑待 V0-08。 |
| **V0-P17** `wb_headless scenario v0_slice` exit 0、四类产物齐全 | **部分** | 真实 `--driver sim` 跑完 512²/1024² 240 tick；产出 metrics/trace/events/asserts/manifest（5 件）+ summary/events.log；1024 双跑 hash 一致。 | **exit 2（非 0）**；20 断言 0 pass（2 fail + 8 not_evaluated + 9 pending_requirements）；**无截图/shot 占位、无 `save/*.wbs`**；`tick_reached` 期望 239 vs 实测 240 口径不一致；Bootstrap/Save/Load 被忽略。 |
| **V0-P18** 截图矩阵 ≥8 张入仓并过容差 | **部分** | `tests/screenshots/` 有 17 张 flat 基线（10 旧 + 7 张 v0_12）通过 verify_v0 尺寸/体积/非纯色校验；本次 headless 可稳定产出 10（flat）/7（hud）/3（screens）张 1280×720 PNG 且双跑逐字节一致。 | **规范 `tests/screenshots/v0/` 0 张**（`E.baselines_present` PENDING，缺夜景/神力效果等命名）；`--screenshot-script v0` 不存在（E.capture_compare FAIL）；flat 10 张为旧 UI（与当前界面不同，需重录）；程序化占位美术 + 全英文；无容差对比通过记录。 |

---

## 6. Top 缺口清单（按阻塞度排序）

1. **神力端到端未接线（P0）**：app `CAST: V0-07 PENDING`；`SimSession` 未消费 `wb_sim::powers::PowerRuntime`；`RealDriver` 不解析 `center:[x,y]`、power 名用 FNV hash 当 id → 8 次神力全为 0 效果 Applied、越界不拒。直接阻塞 V0-P08、P05（雨）与 v0_slice 的 `powers_used/powers_refused`。
2. **V0-08 scenario 真实运行器未合（P0）**：`wb_headless scenario --driver sim` 仍走 legacy `runner::execute_scenario`，扩展断言全部未求值、`Bootstrap`/`Save`/`Load` 被忽略、无截图/存档；`tick_reached` 239 vs 240 口径错。阻塞 V0-P17/P11/P12/P16 与 verify_v0 B/C/D/G.budget。
3. **longrun 稀疏尖峰导致性能门禁 FAIL（P0）**：512² p99 55–59 ms > 4 ms、1024² p99 158.6 ms > 8 ms（P95 仅 0.07–0.08 ms，33/2000 tick 超预算，最大 195.7 ms @1024² tick 1899）；阻塞 V0-P15 与 verify_v0 F；`docs/benchmarks/thresholds.json`/`perf_regress.json` 缺（`feat/i6-perf-regress` 未合）、app `--soak` 缺 → V0-P14 未运行。
4. **双组合根/世界活体/内容与资产未绑（P0）**：wb_app 用自有 `GameSession`（未用 `SimSession`/powers/fauna/wx），与 headless 两套真源；人口 64→0（SimSession ≤300 tick）/48→16（app 240 tick）、无出生、events=0、编年史几乎全死亡；`assets/art`(56 文件真实像素美术)/`assets/ui`/`assets/fonts` 未接线（仍 `FirstAtlas` 程序化 + 5×7 ASCII 全英文），默认 `Lang::En` 无中文截图；观察器 NAME/REASON/TARGET 空。影响 V0-P01–P07/P09/P18 与「真正可玩」。
5. **存读档过渡实现与非标基线与校验缺口（P1）**：app 存档仅地形+元数据+实体位置、读档靠 seed 重演+回放 tick（未编码 roster/life/ai/powers/wx/事件；无自动存档）；`tests/screenshots/v0/` 0 张、flat 01–10 过期、`verify_v0` 对 `--screenshot-script v0` 失败（应适配 `hud|screens` 或补 `v0` 脚本/`--shot-set`）；`validate-content` 子命令不存在（`feat/i6-headless-validate-content` 未合）；`cargo test --workspace` 因 E 盘被并发构建占满未跑完（A.test 未知）。
6. **工程环境风险**：E 盘 1.9T 在 37 并发构建下可瞬间打满（58 个 target 目录；本次 52 MB 事件令 rustc 崩、Claude 临时目录写入失败）；需主进程做 target 清理/并发构建配额。

---

## 7. 给主进程的 5 条建议（最优先补齐顺序）

1. **先打通神力单链（最小闭环）**：把 `wb_sim::powers::PowerRuntime` 接进 `SimSession` 的命令阶段（替换占位 PowerHandler/回执），修 `RealDriver::map_power_command`（读 `center:[x,y]`、`wb_sim::powers::builtin_id(name)` 取名→id、保留半径/强度、越界交 `resolve_power_op` 拒绝），然后把 `wb_app` 神力面板/投放接到会话写路径（去掉 `V0-07 PENDING`），并让 `v0_slice` 的 `powers_used≥5`/`powers_refused≥1` 真实求值；验收：app 点击降雨/点燃后 `state_hash` 变化 + toast `Applied/Refused(reason)`。
2. **合入并校准 V0-08 真实场景链路与 `verify_v0`**：`feat/v0-08-slice-run` 收编 `real_scenario.rs`/`scenario_runner` 到 `wb_headless scenario --driver sim`（Bootstrap/Save/Load/SetSpeed 映射、19/13 条断言真实求值、产出 `save/v0_slice_120.wbs` 与截图占位、修正 `tick_reached` 240/239 口径），并校准 `verify_v0` 阶段 E（识别 main 的 `--screenshot-script hud|screens` 或新增 `v0` 脚本/`--shot-set` + 规范 `tests/screenshots/v0/` 10 张并重录过期 flat 01–10），使 `E` 不再因脚本名误判 FAIL。
3. **立刻 profile 并修 longrun p99 尖峰 + 补性能门禁**：定位 33/2000 超预算 tick 的来源（优先看全图 hash cadence / chunk digest / 周期系统，如 tick 1549/1899 这类整百附近），用增量/分帧/搬移或预算化处理把 512² p99 ≤4 ms、1024² p99 ≤8 ms；同时合 `feat/i6-perf-regress`（`thresholds.json`+`perf_regress.json`）并在 `wb_app` 加 `--soak <sec> --metrics`（FPS/step/RSS/增长/panic）作为 V0-P14/P15 唯一门禁证据。
4. **收敛到单一会话真源 + 绑定真实资产/中文字体 + 修世界活体**：让 `wb_app` 的 `GameSession` 改用 `wb_sim::session::SimSession`（含 bootstrap/fauna/wx/powers，消除两套真源），渲染/UI 消费 `assets/art`（terrain/creatures/fx/icons）与 `assets/ui`、`assets/fonts`（bitmap8/fusion-pixel + Noto 子集）并默认/可切换中文（P01–P03/P07/P18）；同时修「人 64→0/48→16、无出生、事件 0」的生命平衡与事件生产（确保 births/deaths/powers/weather 在 240–600 tick 可观察），补全 `Person` 姓名 + 观察器 reason/target。
5. **替换回放式存读档并补齐可复跑验收证据**：把 V0-03 `SessionSaveSource`（roster/life/ai/powers 冷却/wx/事件日志）接进 `SimSession` 与 `wb_app`，去掉「seed 重生成+回放 tick」作为主路径，接自动存档；补 `validate-content` 子命令（合 `feat/i6-headless-validate-content`）与损坏档 UI 验证；最后在**磁盘有余量**的窗口补跑 `cargo test --workspace --locked`（并建立 target 目录清理/构建配额，避免 37 并发把 E 盘打满）与一次完整 `verify_v0`（含 cargo）刷新出口 JSON。

---

## 8. 复现与环境清理

- 复现要点：
  ```bash
  export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'
  export CARGO_TARGET_DIR='E:\rust\target-v0live'
  git -C "E:/新worldbox项目调查/game" worktree add --detach "E:/新worldbox项目调查/game-worktrees/verify-v0-live" 9933317
  cd "E:/新worldbox项目调查/game-worktrees/verify-v0-live"
  cargo build --release --locked -p wb_headless -p wb_app
  node scripts/verify_v0.mjs --skip-cargo --target-dir 'E:\rust\target-v0live' --out out/qa-v0-live/verify_skip
  node --test scripts/verify_v0.test.mjs
  ```
- 本次创建的临时资源已清理：`git worktree remove`（verify-v0-live）、worktree 内 `out/qa-v0-live/` 与 `saves/`、`E:\rust\target-v0live-full`（磁盘满后立即删除）；`E:\rust\target-v0live` 在报告完成后删除（可再生成）。关键证据已复制到 `synthesis/qa/verify-v0-live-run/`（232 KB，不含大 PNG）。
- 局限：未启动 Bevy 窗口（依据任务要求不挂起 GUI），所有视觉证据来自 `--headless` CPU 软光栅路径（与 Bevy 窗口路径共用 `AppRuntime`/`UiFrame`/真实生成与模拟，但不是 GPU 管线）；未复跑 `wb_app` 集成测试（`save_roundtrip`）与 workspace 全量测试（磁盘所限）；`9933317` 之后 main 已前进到 `f67303a`（hardening 小改，预计不改变上述结论，需复跑确认）。

---

## 9. 证据路径索引

- 本报告：`synthesis/qa/verify-v0-live-run.md`；摘要：`synthesis/qa/verify-v0-live-run-SUMMARY.md`；证据副本目录：`synthesis/qa/verify-v0-live-run/`
  - `v0_acceptance_skip_cargo.json` / `.html`（verify_v0 完整结果）
  - `longrun_512_2000.json`、`longrun_1024_2000.json`
  - `v0_slice_512_metrics.json`、`v0_slice_512_asserts.txt`、`first_minute_512_metrics.json`、`first_minute_512_asserts.txt`
  - `v0_slice_dry_scenario_check.json`、`first_minute_dry_scenario_check.json`
  - `app_hud_1024_metrics.json`、`app_screens_metrics.json`、`screenshots_sha256.txt`（本次 headless 截图哈希：hud 7 张双跑一致、screens 3 张、flat 10 张）
- game 仓只读源码位置：`crates/wb_headless/src/{cli.rs,runner.rs,real_driver.rs,longrun.rs,scenario_runner.rs}`、`crates/wb_headless/scenarios/{v0_slice.ron,first-minute.ron}`、`crates/wb_sim/src/session/host.rs`、`crates/wb_sim/src/powers/{mod.rs,runtime.rs}`、`crates/wb_app/src/{app_shell.rs,atlas.rs,headless.rs,tour.rs,ui/i18n.rs,ui/font.rs,session/mod.rs}`、`crates/wb_app/tests/save_roundtrip.rs`、`tests/screenshots/`、`scripts/{verify_v0.mjs,soak.mjs,check_deps_gate.sh,check_unsafe_scan.sh}`。
