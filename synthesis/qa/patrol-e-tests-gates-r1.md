# E 线（测试与门禁）第一轮严格巡检报告 — `patrol-e-tests-gates-r1`

> **巡检类别**：E（测试与门禁），按 `synthesis/ops/ARCH_HEALTH_PATROL.md` §1 E 类口径执行；对应 U39/D39、U38/U40 与 D37「目的导向」。
> **巡检时间**：2026-12-17 21:19–21:58（本地，UTC+8；13:19–13:58Z）。
> **受检对象**：游戏仓 `E:\新worldbox项目调查\game`（只读）；文档仓 `E:\新worldbox项目调查\参考项目` 的 `workspace/scripts/verify_all.mjs`、`synthesis/ops/merge-*.md`、`synthesis/qa/`、`synthesis/blueprint/{PERF_BUDGET,evidence-ledger,CONTRACTS-R0}.md`。
> **权威快照**：`a74f142`（`merge(I3): wb_sim::ai … (feat/i3-wbai)`，2026-12-17 21:25:57 +0800）。**巡检期间 main 正在被 merge runner 连续推进**：21:19 起始为 `ec15ce0` → `8c0b857` → `5bc164b`（i6-audio，21:22）→ `a74f142`（i3-wbai，21:25）→ `3442e42`（Cargo.toml URL 修正）→ `4d45329`（i6-story）→ `d422a0c`（i1-wbedit）→ `899a1f5`（i2-wbmod）→ `6164961`（i6-poli，21:53）。除注明外，本报告所有测试/LOC/扫描数字均取自 **detached 临时 worktree `E:/新worldbox项目调查/game-worktrees/patrol-e` 上的 `a74f142` 快照**（`CARGO_TARGET_DIR='E:\rust\target-patrol-e'`），巡检结束前已删除该 worktree；后合入分支以合并报告为准并单列说明。
> **只读声明**：除本报告与 `-SUMMARY.md` 外未改任何仓库文件，未 commit、未建改代码分支；临时日志/脚本写在 `E:\rust\patrol-e-*`，结束清理。
> **证据口径**：`文件:行` 指 `a74f142` 树；命令输出均已实跑。所有「测试数」以 `cargo test --workspace --locked -- --list` 与 `cargo test --workspace --locked --no-fail-fast` 的实跑输出为准。

---

## 0. 结论摘要

| 级别 | 数量 | 编号 | 一句话 |
|---|---:|---|---|
| **P0** | 3 | P0-E1 / P0-E2 / P0-E3 | GitHub Actions 的 `dependency-gate` 自 `1736fc8` 起连续 14 次推送全红且合并流程从未检查 CI；`gen→sim→save→replay→load` 端到端链路 0 自动化测试且 `wb_headless` 只有 ToyDriver；docs 仓 `verify_all.mjs` 对 game 仓 0 检查、WARN/SKIP 不阻断、依赖缺失时 9 项可静默 SKIP 仍判 PASS |
| **P1** | 4 | P1-E1…P1-E4 | `docs/TESTING.md` 与 CLI/实现漂移；基准回归 harness 未合并、`#[ignore]`、无 CI/合并门禁调用；合并 runbook 门禁清单缺 deps/unsafe/CI 绿/bench 回归，0 份合并报告记录 CI 状态；确定性与金值覆盖缺口（无 1T vs 8T、无 L2 跨平台、worldgen 金值未钉进测试、无真实 sim 存读续跑） |
| **P2** | 9 | P2-E1…P2-E9 | 测试命名规范漂移、慢测试 `t22` 8.7–11.7s、16/24 个 `#[allow]` 无 reason、71 处生产 TODO、`bench.exe` 例子目标重名冲突、unwrap/expect/panic 生产计数基线、测试夹具重复、CI 治理（仅 ubuntu / nextest 永久非阻断 / deny 未启用）、verify_all WARN 积压 |

**Top 3 发现（最紧急）**

1. **CI 阻断门长期失效且无人发现（P0-E1）**：GitHub Actions 上 `new-worldbox-game` 共 21 次运行：前 7 次 success，自 `1736fc8`（12:27Z）起 **13 次 completed failure + 1 次 in_progress**，失败项全部是 `dependency-gate` job 的 `Dependency direction, whitelist and unsafe-text gate (R0 v0.3 C-03 / GATE-02)` 步骤；`rustfmt`/`clippy`/`test`/`nextest-optional` 均 success。根因有两层：① `ci.yml:223-224` 的 `forbid wb_net`/`forbid wb_narrative` 对**传递闭包**生效，而 `wb_save` 合法依赖 `wb_world`（C-03/CRATE-11/12 允许 `wb_net`/`wb_narrative` 直接依赖 `wb_save`），→ 本地用 `ci.yml:123-233` 原样脚本在 `a74f142` 复跑同样输出两行 `FAIL: wb_net/wb_narrative 依赖树命中禁止项`；② 首次失败后，deps job 没有 `Swatinem/rust-cache`（其它 4 个 job 都有）也没有 `cargo fetch --locked`，在全新 runner 上 `cargo tree --locked --offline` 直接 `error: no matching package named blake3 found`（exit 101）。而 `game_merge_runbook.md:75-100` 的合并门禁只跑 `fmt`/`clippy`/`test --locked`，不含 deps job、unsafe 扫描、CI 状态检查；13 份合并报告无一记录 CI 结果 → 连续 13 次合并在红 CI 上完成。
2. **核心链路无端到端测试（P0-E2）**：`crates/wb_headless/src/toy.rs:126` 是唯一的 `impl SimDriver`；`cli.rs:669` 自述 `drivers: toy (placeholder; real wb_sim adapter pending)`，`runner.rs:541` 同样标注 placeholder；`wb_headless` 只有 `scenario/bench/list/version/help`，**没有** `TESTING.md` §5.3 所列的 `replay`/`validate-content`/`gen`。`wb_sim/src/ai` 合并后也无任何跨 crate 集成测试（`crates/*/tests/` 中只有 `wb_save`、`wb_world` 引用 `wb_world`），`wb_world::worldgen` 在 `crates/wb_world/src` 之外 0 调用者；`wb_save/tests/save_contract.rs:17` 用 `TestSim` 桩而非真实 `wb_sim`。因此 GATE-03/05/06/15 与 `DA-01…DA-11` 均无法验证。
3. **门禁可「静默通过」且不覆盖游戏仓（P0-E3）**：`workspace/scripts/verify_all.mjs`（1092 行）对 game 仓的引用为 **0**（`grep -ic game` = 0）；28 项全部是 docs/state；判定 `verify_all.mjs:1056` 仅 `totals.fail === 0`，`WARN`/`SKIP` 不阻断、`npx/tsx` 不可用时 9 个 notes 项直接记 SKIP（`verify_all.mjs:245-248`）仍可 `gate PASS`；`--fast` 一次跳过 6 项。首轮复跑（13:22:38Z）还是 FAIL（21 PASS/2 FAIL/5 WARN），并发修复后第二轮（13:55:35Z）才变成 24 PASS/0 FAIL/4 WARN——说明该门禁本身也缺少「必需项 SKIP 即失败」的纪律。

---

## 1. 测试盘点

### 1.1 实跑结果与总量（快照 `a74f142`）

命令：`cargo test --workspace --locked --no-fail-fast`（独立 target `E:\rust\target-patrol-e`）

| 指标 | 值 |
|---|---:|
| `--list` 列出的测试总数 | **1051**（常规测试 1036 + doctest 15） |
| 实跑 passed / failed / ignored | **1048 / 0 / 3**（1033 常规 + 15 doctest 通过；ignored 3 = 3 个手写微基准） |
| 测试二进制 / doctest crate 数 | 31 个 test 可执行（含 2 个 0 测试的 bin unittests）+ 13 个 `Doc-tests`（其中 6 个非空） |
| 总 wall time（含增量编译） | 51.9 s（测试本体各二进制 `finished in` 之和 ≈ 26 s；其中 `wb_world` lib 15.19 s、`wb_save` 集成 4.22 s、`wb_sim` lib 4.62 s） |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0，**0 warning** |
| 构建告警 | 2 条 `output filename collision ... examples/bench.exe`（`wb_sim/examples/bench.rs` 与 `wb_narrative/examples/bench.rs` 同名目标，见 P2-E5） |

> **巡检期间的一次假警报（已剔除）**：21:19 在 main 主工作区直接跑 `cargo test --workspace --locked` 时 `wb_render --doc` 报 `error: encountered diff marker`（exit 101）。原因是当时 merge runner 正在把 `feat/i6-audio` 合入 main，`crates/wb_render/src/lib.rs` 顶部暂存了冲突标记（`8c0b857` 修正前）；3 分钟后 `5bc164b` 修正并推送，`git grep '^(<<<<<<<|>>>>>>>)' HEAD` 为 0。**结论**：提交历史无冲突标记缺陷，但暴露了「在并发合并的 main 工作区直接跑门禁」的时序风险（应固定在 detached worktree/commit 上跑；本次权威快照即如此做）。
> 另有 main 工作区未提交的 `Cargo.toml` 一行改动（`repository` 由 `new-worldbox-blue` 改为 `new-worldbox-game`，后来在 `3442e42` 正式提交）——非门禁问题，记录备查。

### 1.2 逐 crate 测试盘点表

| crate | 单测（src） | 集成（tests/） | doctest | 合计 | ignored | `#[ignore]` 明细 | `#[should_panic]` | 生产 LOC | 测试 LOC（inline+test-only+tests/） | 测试/生产 | 备注 |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| `wb_api` | 12 | 1 | 0 | 13 | 0 | — | 0 | 1,407 | 758 | 53.9% | `size_report.rs` 冻结 ABI 尺寸/偏移 |
| `wb_app` | 6 | 0 | 0 | 6 | 0（默认） | `screenshot_regression.rs:16`（`cfg(feature="bevy_view")` 下 1 个，默认 build 不编译） | 0 | 866 | 311 | 35.9% | 视图/装配层，真实渲染回归未进门禁 |
| `wb_core` | 134 | 14 | 8 | 156 | 1 | `blake3.rs:1316`（`bench_blake3_throughput`） | 1（`fixed.rs:828`，`expected="min <= max"`） | 4,052 | 4,942 | 122.0% | blake3 官方向量/XOF/关键路径、Q12、slotmap、rng、hash |
| `wb_data` | 19 | 45 | 1 | 65 | 0 | — | 0 | 11,743 | 2,601 | 22.1% | 内容 schema/DSL/patch/索引/内容哈希；数据驱动测试多 |
| `wb_headless` | 50 | 30 | 1 | 81 | 0 | — | 0 | 6,347 | 3,015 | 47.5% | CLI 集成测试 30 条经 `CARGO_BIN_EXE_wb_headless` 真起进程；但驱动是 ToyDriver |
| `wb_mod` | 0 | 0 | 0 | 0 | 0 | — | 0 | 20 | 0 | — | 快照时为 I0 占位（19 行）；**21:4x 已合入 `899a1f5`：73 测试（lib 21 + deps_plan 13 + manager_reload 9 + overlay_pipeline 30）** |
| `wb_narrative` | 28 | 61 | 0 | 89 | 0 | — | 0 | 5,238 | 2,703 | 51.6% | 裁定器/网关/录制回放/模板/熔断 |
| `wb_net` | 0 | 0 | 0 | 0 | 0 | — | 0 | 18 | 0 | — | I0 占位（17 行），联机阶段尚未开始；GATE-15 待激活 |
| `wb_path` | 64 | 0 | 0 | 64 | 0 | — | 0 | 4,528 | 2,494 | 55.1% | 仅内联单测（无 tests/ 文件）；A*/流场/空间桶/PathQueue |
| `wb_render` | 134 | 0 | 1 | 135 | 1 | `audio/bench.rs:324`（手写音频微基准） | 0 | 13,502 | 4,800 | 35.6% | 94 条 I5 渲染契约 + 39 条 I6 音频；`audio/tests.rs` 独立 1,854 行 |
| `wb_save` | 53 | 10 | 2 | 65 | 0 | — | 0 | 6,627 | 3,011 | 45.4% | 快照 TOC/分段/RLE/哈希/NWRP 回放/金样；使用 `TestSim` 桩 |
| `wb_sim` | 225 | 1 | 0 | 226 | 1 | `econ/bench.rs:591`（经济基准） | 0 | 15,430 | 10,829 | 70.2% | wb_sim lib 224 passed + 1 ignored；含 econ/life/ai（60 条 ai 测试）；`pipeline_smoke.rs` 1 条用闭包执行器 |
| `wb_world` | 134 | 15 | 2 | 151 | 0 | — | 0 | 12,560 | 7,904 | 62.9% | gen（36 条）/elem/terrain/eco/property（5 条手写 proptest 风格） |
| **合计** | **859** | **177** | **15** | **1051** | **3** | 另有 1 条 cfg 门控 ignored | **1** | **82,338** | **43,368** | **52.7%** | 常规测试 1036：unit 82.9% / integration 17.1% |

> 说明：LOC 由脚本按「首个顶层 `#[cfg(test)]` 之前为生产」「`#[cfg(test)] mod tests/bench;` 声明的 `src/**/tests.rs|bench.rs` 算测试」「`[[bin]] path="src/gen/bench.rs"` 算生产目标」切分；`examples/` 3,536 行、`benches/` 1,204 行未计入生产 LOC。
> 后续合并（`6164961` 起，合并报告自述）：47 个测试二进制 **1276 passed / 0 failed / 6 ignored**（`merge-i6-poli-2026-12-17.md:41`；i6-poli 新增 48 passed +1 ignored；此前 i2-wbmod 1228 passed/5 ignored、i1-wbedit 1155 passed/5 ignored、i6-story 1108 passed/4 ignored）。**ignored 从 3 增至 6**，增量均为各分支手写 release 基准。

### 1.3 纯单元 vs 集成/e2e 比例与端到端缺口

- **单元 859（82.9%）/ 集成 177（17.1%，含 doctest 后 18.4%）**。集成测试集中在 `wb_narrative`(61)、`wb_data`(45)、`wb_headless`(30)、`wb_world`(15)、`wb_core`(14)、`wb_save`(10)；`wb_path`/`wb_render`/`wb_sim` 的测试全在 `src` 内联。
- **真正的跨 crate e2e（gen→sim→save→replay→load）数量 = 0**。逐项证据：
  - `crates/wb_headless/src/toy.rs:126` 是 workspace 唯一 `impl SimDriver for ToyDriver`；`cli.rs:669`、`runner.rs:541` 明示「placeholder driver; real wb_sim adapter pending」；30 条 CLI 集成测试全部驱动 ToyDriver（`cli_scenario_*` / `toy_driver_*`），哈希是玩具状态链而非生产 `StateHash`/`world_hash`（`runner.rs:543`）；`--threads` 只写进报告（不改变结果，因为玩具不用线程）。
  - `crates/wb_save/tests/save_contract.rs:17` 的 `build_sim` 返回 `wb_save::TestSim`（`wb_save/src/fixture.rs` 自建桩），不是 `wb_sim` 的真实世界/阶段；`record_replay`/`ReplaySim` 只在该桩上验证。
  - `crates/wb_sim/tests/pipeline_smoke.rs` 的 `run_instance` 用闭包 `exec` 代替真实 phase 系统，只把 `Scheduler`/`TimingWheel`/`CommandQueue`/`BudgetGuard`/`ChecksumObserver` 串起来，不接触 `wb_save`、`wb_world::worldgen` 或 `wb_api` 真实世界。
  - `wb_world::worldgen::generate` 在 `crates/wb_world/src` 之外 **0 调用者**（`grep -rn worldgen crates --include=*.rs | grep -v crates/wb_world/src` 为空）；`wb_save` 只引用 `wb_world::WorldGrid` 类型。
  - `wb_headless` CLI 无 `replay`、`validate-content`、`gen` 子命令（`cli.rs:70-130` USAGE 只有 `scenario|bench|list|version|help`），而 `docs/TESTING.md` §5.3/§7 把它们列为提交级门禁命令。
- **`gen→sim→save→replay→load` 的核心不变量（GATE-03/05/06/15、DA-01…DA-11）因此没有任何一条被自动化验证**：例如「读档→跑 100 tick 与不读档 `world_hash` 一致」「同 seed 同命令可重放一致」「`data_hash` 失配拒载」「工作线 1T vs 8T 一致」「LOD 切换顺序不影响 `world_hash`」。

### 1.4 关键不变量 × 测试覆盖（每 crate 3–5 条）

| crate | 关键不变量（3–5） | 是否已有测试 | 证据（测试名示例） |
|---|---|---|---|
| `wb_core` | ① blake3 官方向量/XOF 全长一致 ② Q12 半远离零舍入与边界 ③ slotmap 世代复用不串句柄 ④ `stream()/derive_seed` 同键同值、不同键独立 ⑤ `OrderKey` 全序 tie-break | ✅ 全有 | `official_vectors_hash_mode_all_35_lengths_full_xof`（blake3.rs）、`q12_properties`(2)、`slotmap_properties`(5)、`t0_rng_*`、`t0_order_key_*` |
| `wb_api` | ① 冻结类型尺寸/布局 ② `SystemId`/ID 宽度与 12 域 ③ 命令规范排序/去重/批量 ④ `StateHash` 部件首分歧 ⑤ Save/Snapshot trait 可实施 | ✅ 基本有（契约占位型） | `size_of_frozen_contract_types`、`id_layouts_match_contract_widths`、`command_issuer_batch_and_intents`、`state_hash_parts_first_diff`、`save_and_snapshot_traits_are_implementable` |
| `wb_data` | ① `data_hash` 与文件顺序/重载无关 ② RON 未知字段报错带 `file:line:col` ③ patch/extends 继承顺序 ④ 索引查询与求值 oracle 相等 ⑤ 诊断一次报全所有错误 | ✅ 全有 | `t0_data_hash_deterministic_across_reloads_and_file_order`、`t0_parse_error_carries_file_line_col_and_suggestion`、`t0_patch_ledger_roundtrip…`、`t0_index_*`（11 条集成）、`t6_rule_health_and_dsl_errors_are_reported` |
| `wb_world` | ① 热层 16 B 字段/偏移与位语义 ② dirty/活跃集 == 暴力膨胀 oracle ③ 生成管线 17 步确定性 + 10 种子不变量 ④ 元素层/eco 层步进与稠密 oracle 一致 ⑤ 生成金值哈希钉死 | ⚠️ ①–④ 有；**⑤ 无钉值测试**（`content_hash` 只在 `results/gen_hash_p1.txt`/`gen_check.txt` 落盘，`gen/tests.rs` 中 0 个 64-hex 字面量，只测 `assert_ne!(content_hash,[0;32])`、`a==b`、`recompute==out`） | `layout_sizes_and_offsets_match_contract`、`proptest_active_set_equals_bruteforce_dilation`、`t22_invariants_ten_seeds`、`proptest_eco_layer_matches_dense_oracle` |
| `wb_path` | ① A* 代价 == Dijkstra ② Unknown ≠ No（预算耗尽/未达） ③ 路径校验拒非法步/层 ④ 流场/空间桶 == oracle ⑤ PathQueue 固定工作量配额与分帧等价 | ✅ 全有（64 条） | `t0_astar_shortest_cost_matches_dijkstra`、`t0_astar_unreachable_is_no_not_unknown`、`t0_verify_path_rejects_illegal_step_and_layer`、`t0_flow_*`、`t0_path_queue_*` |
| `wb_render` | ① 相机连续缩放锚点保持/像素吸附 ② 分块可见性裁剪 ③ 48 B 实例排序稳定 ④ 64 色板/光照参数 ⑤ 音频确定性与静音不改决策 | ✅ 全有（134 条） | `t0_camera_*`、`t0_tiles_*`、`t0_instance_*`、`t0_palette_*`/`t0_lighting_*`、`determinism_same_events_same_decisions`（audio） |
| `wb_save` | ① 1024²/2048² 快照往返逐字节一致 ② 单 bit 篡改被检出且报明确错误 ③ 版本拒绝 + minor 前向兼容 ④ `world_hash` 范围（narrative/external 不入但 file_hash 入） ⑤ 回放记录/校验/首分歧 + 迁移框架 | ✅ ①–⑤ 有（在 `TestSim` 桩上）；**真实 sim 续跑等价（GATE-05）缺** | `t0_roundtrip_1024_byte_identical`、`t0_tamper_one_bit_detected_with_specific_error`、`t0_version_rejection_and_minor_forward_compat`、`t0_narrative_and_external_not_in_world_hash_but_in_file_hash`、`t0_replay_consistent_and_tamper_reports_first_divergence`、`t0_golden_world_hash_and_container_bytes` |
| `wb_sim` | ① 8 阶段调度 + 4096 桶时间轮 + 分频到期 ② 命令乱序/重复不影响结果 ③ 预算 `BudgetGuard` 不超支 ④ 经济/生命/AI 效用与 claim 确定性 ⑤ 双实例 300 tick 合成哈希一致 | ✅ ③ 部分、①–②④⑤ 有；**无真实系统级 `world_hash`/存读一致性** | `t3_pipeline_smoke_double_instance_and_command_order_independent`、`t0_claim_dual_instance_300_tick_determinism_and_invariants`、`t1_baseline_golden_hash` |
| `wb_narrative` | ① 裁定器纯函数确定性 ② schema/代数校验拒绝 ③ 录制键域分离且稳定 ④ 预算熔断/半开恢复 ⑤ 回放命中原样返回、未命中回退模板 | ✅ 全有（89 条） | `adjudicator_is_pure_and_deterministic`、`recording_key_changes_on_each_domain`、`breaker_threshold_and_half_open`、`replay_hits_recorded_output_byte_identical` |
| `wb_headless` | ① CLI 参数解析/错误码契约 ② 场景产物 7 件齐全且 JSON 合法 ③ 两跑同哈希、10k tick 确定性 ④ 断言失败 exit 2 + FirstDivergence ⑤ bench 报告契约字段齐全 | ⚠️ ①–⑤ 有但**全部在 ToyDriver 占位语义上**；`invariants` 四账是占位（`report.rs:320`），断言 `--threads` 不改变哈希是因为玩具不用线程 | `cli_scenario_toy_creates_all_outputs_and_valid_json`、`cli_scenario_10k_ticks_deterministic`、`cli_scenario_assertion_fail_exit_2_and_first_divergence`、`bench_report_has_all_contract_fields` |
| `wb_app` | ① 参数解析 ② 默认图集缓存与场景一致 ③ demo 世界确定性 ④ 场景钳制边界 ⑤ 截图与基线逐字节一致 | ⚠️ ①–④ 通过；⑤ 存在但 `#[ignore]` + `bevy_view` feature 默认关，默认门禁 0 测试 | `t0_app_demo_world_deterministic_and_queries`、`t0_app_screenshot_matches_committed_baseline`（cfg 门控） |

### 1.5 确定性 / 回放 / 边界 / 非法输入 / 金值 / happy-path 专项

- **确定性/回放相关测试名**：78/1032 命中 `determin|identical|same_seed|golden|byte_identical|replay|resume`，66 命中 `dual|thread|replay|resume|roundtrip|reload`；覆盖 wb_core rng/hash、wb_data data_hash、wb_world gen 双实例、wb_path dual、wb_save 往返/回放、wb_narrative 裁定器/录制、wb_sim claim 300 tick、wb_headless toy 确定性。**缺口**：真实核 1T vs 8T、跨进程/跨平台 L2、真实 sim 存读续跑等价。
- **边界/非法输入/负面测试**：146/1032 测试名命中 `reject|invalid|error|corrupt|tamper|truncat|boundary|overflow|panic|refuse|deny|fail|unknown|malformed|negative`（约 14%）；`wb_save`、`wb_data`、`wb_path`、`wb_narrative`、`wb_headless` 的边界/坏输入测试较强（典型：`t0_corruption_every_region_detected_with_explicit_code`、`t0_malicious_18a_dimensions_rejected_via_container`、`t0_varint_rejects_overlong_overflow_and_truncation`、`cli_scenario_missing_or_bad_inputs_exit_1`）。
- **金值/脆弱断言**：① `wb_save/tests/save_contract.rs:634-678` 冻结了 5 个值（`world_hash` 64-hex、`state_hash_light` 64-hex、容器长度 `34_265`、`file_hash` 64-hex、重编码逐字节），注释写明改动须显式更新；② `wb_sim/src/econ/tests.rs:458-467` `GOLDEN_HASH = 0x68cc_c791_55c5_b022`；③ `wb_core` blake3 官方/公开向量、`wb_data` blake3 已知向量、`wb_narrative` `digest_matches_blake3_official_empty_vector`。这些是**有意的确定性金值**（不随环境变化），不是时间/性能阈值；但 worldgen 的 `content_hash` 金值**没有**任何测试钉住（只在 `results/gen_hash_p1.txt` 与 `gen_check.txt`），属于金样管理缺口（§4.2 要求「金样校验进 CI」）。
- **仅测 happy path 的模块**：`wb_app`（6 条单测，错误路径基本没有；截图回归缺席）；`wb_headless` 的 `bench` 路径（报告字段齐全性测试为主，无性能阈值断言）；`wb_render/src/shaders.rs`（WGSL 文本常量，无编译期校验，测试仅字符串非空类）；`wb_mod`/`wb_net` 快照时无测试（`wb_mod` 已于 899a1f5 补齐 73 条；`wb_net` 仍 0）。
- **`#[ignore]` 全清单（a74f142 默认 build 3 条 + cfg 门控 1 条）**：`wb_core/src/blake3.rs:1316`、`wb_render/src/audio/bench.rs:324`、`wb_sim/src/econ/bench.rs:591`、`wb_app/tests/screenshot_regression.rs:16`（`#![cfg(feature = "bevy_view")]`）。均为基准/需 GPU 的手工入口，按 `TESTING.md` §3.3 约定合法；但 CI 没有任何 job 周期性运行它们（`#[ignore]` 的 bench 与 `screenshot_regression` 实际长期未跑）。
- **慢测试（>5 s）**：仅 **1 条**：`wb_world::gen::tests::t22_invariants_ten_seeds`（10 组种子含 2048²，单测独立计时 8.66–11.74 s；在并行套内该二进制合计 7.73–15.19 s）。次慢：`t10_flow_encoding_and_river_class` 3.5 s、`t36_validator_and_repair_behaviour` 3.2 s、`t31` 2.9 s、`t32` 2.8 s；`wb_save` 集成套件整体 4.2–4.3 s；`wb_sim` lib 225 测整体 4.6 s。仓库没有任何测试超时/预算机制（`TESTING.md` §2 写了 T0 ≤60 s、T3 ≤3 min 等预算，但无脚本执行）。
- **doctest 数**：15 条（8 wb_core + 1 wb_data + 1 wb_headless + 1 wb_render + 2 wb_save + 2 wb_world）；`wb_sim`/`wb_path`/`wb_narrative`/`wb_app`/`wb_mod`/`wb_net` 0 条。

---

## 2. 门禁有效性

### 2.1 docs 仓 `workspace/scripts/verify_all.mjs`（28 项）实跑与评估

- **磁盘上的旧报告** `synthesis/qa/VERIFY_ALL_STATUS.md` 生成于 `2026-12-17T12:48:11Z`：28 项、PASS 21 / FAIL 1 / WARN 6 / SKIP 0、gate FAIL（`dir.ideas_verdicts` 缺 I-07 verdict）。
- **本次只读复跑 #1**（`node workspace/scripts/verify_all.mjs --no-write --json`，13:22:38Z，41.4→46.7 s）：28 项、PASS 21 / **FAIL 2** / WARN 5 / SKIP 0、gate **FAIL**：
  - `state.csv.impl_tasks` FAIL：`header=9 cols; 缺少表头列：output; 多余表头列：commit,merge_commit,evidence`（实际 CSV 已改为 9 列新表头，脚本期望 `output` 列）；
  - `dir.ideas_verdicts` FAIL：缺 `synthesis/ideas/I-09-arena-programming/verdict.md`；
  - WARN：`audit.reports` 37/43、`audit.deep` 35/43、`state.csv.directives` 21/40 行列数异常、`dir.r2_deliverables` 0/9、`docs.links_spotcheck` checked=123 broken=8。
- **本次只读复跑 #2**（13:55:35Z，41.4 s）：28 项、PASS 24 / **0 FAIL** / WARN 4 / SKIP 0、gate **PASS**。期间并发的修复：`verify_all.mjs:565-566` 已改为接受 9 列 `impl_tasks` 表头（脚本 mtime 21:37）、`I-09-arena-programming/verdict.md` 落盘、`directives.csv` 行格式修正。→ **门禁状态乐观，但依赖并发修复且没有版本绑定**。
- **有效性评估**（对 28 项逐组）：
  1. `notes.*`（9 项）：有效（23/20/14 notes 的 tree/format/archived 全过），但靠 `npx --yes tsx` 动态拉包运行，网络/包缺失会 SKIP（`verify_all.mjs:245-248`）→ 门禁可静默失效。
  2. `audit.blueprint`（1 项）：有效（28/28 章，0 缺失/0 禁词/锚点 428 全有效），但报告是 `E0/W255`——WARN 不计入 gate。
  3. `audit.reports` / `audit.deep`（2 项）：仅产出 WARN，**从不阻断**（37/43、35/43 长期挂 WARN）。
  4. `state.json.*`（7 项）：有效（结构可解析）；只是 JSON 合法/顶层键，不校验内容正确性。
  5. `state.csv.*`（3 项）：有效但契约易漂移（impl_tasks 表头变更后曾 FAIL）。
  6. `dir.*`（5 项）：存在性检查；`dir.r2_deliverables` 0/9 仅 WARN。
  7. `docs.links_spotcheck`（1 项）：仅文档 .md 相对链接，broken=8 仅 WARN。
- **无常驻检查**：`grep -ic game verify_all.mjs` = **0**；整个 28 项里没有任何一项运行 `cargo fmt/clippy/test`、检查 `game` 的 `unsafe`/依赖白名单/CI 状态/基准/commit。
- **阻断语义**：`verify_all.mjs:1056` `gate = totals.fail === 0 ? "PASS" : "FAIL"`；`process.exit(totals.fail > 0 ? 1 : 0)`（:1090）。`SKIP` 永不阻断、`WARN` 永不阻断；`--fast` 可一次跳过 6 项（archived notes ×3、audit_reports、audit_deep、links）。

### 2.2 game 仓 CI（`.github/workflows/ci.yml`）

| job | 步骤/命令 | 是否阻断 | 现状（GitHub Actions 实查） |
|---|---|---|---|
| `fmt` (`rustfmt`) | `cargo fmt --all -- --check` | 阻断 | success |
| `clippy` | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 阻断 | success |
| `test` | `cargo test --workspace --locked`（含 doctest） | 阻断 | success（快照本地复跑 1048 passed/0 failed/3 ignored） |
| `nextest-optional` | `cargo nextest run --workspace --locked --no-fail-fast` + `cargo test --workspace --doc --locked` | **`continue-on-error: true` 非阻断** | success；`nextest` 本地未装 |
| `deps` (`dependency-gate`) | ① 依赖白名单 ② `wb_script` 保留名 ③ 直接依赖白名单 ④ 禁止边（传递闭包 `cargo tree -p`） ⑤ unsafe 文本扫描 | 阻断 | **连续 14 次失败**（见下） |
| `ci-gates`（cargo-deny/audit/machete）、`nightly-gungraun` | 注释掉（需 `deny.toml`） | — | 未启用；仓库无 `deny.toml` |
| 基准回归 / 性能阈值 / 截图回归 / 跨平台矩阵 | **不存在** | — | 无 bench job；仅 ubuntu-latest；无 schedule/`workflow_dispatch` |

**GitHub Actions 运行实查**（REST API `/repos/inliver233/new-worldbox-game/actions/runs`，共 21 次）：

| 区间 | commit | 结论 | 失败 job / 原因 |
|---|---|---|---|
| 10:59Z–12:26Z，7 次 | `393da1a`…`a7c7d46`（I0/I1/I3-wbsim/wbpath/I4?） | success | — |
| 12:27Z #1 | `1736fc8`（merge i4-wbsave） | failure | `dependency-gate`：`FAIL: wb_net 依赖树命中禁止项 …`、`FAIL: wb_narrative 依赖树命中禁止项 …`（exit 1）——传递闭包命中 `wb_world` |
| 12:37Z–13:33Z，12 次 | `85801d1`…`d422a0c`（worldgen/headless/econ/life/wbdata/blake3/render/narrative/audio/ai/story/edit/…） | failure | `dependency-gate`：`error: no matching package named blake3 found … offline mode`（exit 101）——deps job 无缓存、无 `cargo fetch`，全新 runner 上空 registry 跑 `cargo tree --locked --offline` |
| 13:38Z，1 次 | `3442e42`（Cargo.toml URL 修正） | in_progress（`dependency-gate` 已 completed failure） | 同 `no matching package named blake3` |

- **本地复现**：把 `ci.yml:123-233` 脚本原样抽出在 `a74f142` 快照执行 → 输出两行 `FAIL: wb_net 依赖树命中禁止项 …` / `FAIL: wb_narrative 依赖树命中禁止项 …` + `依赖门禁失败`（exit 非 0）。原因：`ci.yml:202-203` 允许直连 `wb_save`，而 `wb_save` 依赖 `wb_world`（`crates/wb_save/Cargo.toml:16-19`），`ci.yml:223-224` 的 forbid 正则把面积扩大到传递闭包并包含 `wb_world`/`wb_path`。合同 `CONTRACTS-R0.md:481-482` 的 CRATE-11/12「允许依赖（直接）：`wb_core`、`wb_api`、`wb_save`；禁止：不依赖 `wb_sim` 内部、不依赖 `bevy_*`」——**门禁实现与合同不一致**，应当按「直接依赖」判 forbid 或把经 `wb_save` 传递的 `wb_world`/`wb_data` 排除。
- **合并门禁 vs CI 的割裂**：`synthesis/ops/game_merge_runbook.md:75-100` §5 的固定门禁只有 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked`；「可选（主进程要求时）：按 main profile 复测 bench」。**没有** `deps` 门禁、没有 unsafe 文本扫描（只有编译期 `forbid(unsafe_code)` 间接生效）、没有 CI 状态检查。全量检索 `synthesis/ops/merge-*.md`：0 份记录 `dependency-gate` / `GitHub Actions` / `actions/runs`；只有 `merge-i2-wbdata-2026-12-17.md` 因改过 `ci.yml` 白名单而提及 `ci.yml`。→ 13 次后续合并在红 CI 上持续进行，无人发现。

### 2.3 合并报告中门禁记录抽查（真实性与一致性）

7 份合并报告（i1-wbblake3、i2-wbdata、i3-wbnarrative、i5-wbrender、i6-econ、i6-life、i6-audio；以及之后的 i3-wbai、i6-story、i1-wbedit、i2-wbmod、i6-poli）均记录了三项本地结果，抽查与复跑一致：例如 `merge-i6-audio-2026-12-17.md:43-46` 记 `988 passed / 0 failed / 3 ignored`，与我在 `5bc164b` 快照的复跑（988/0/3）一致；`merge-i3-wbai-2026-12-17.md:46` 记 `1048 passed / 0 failed / 3 ignored`，与我在 `a74f142` 的复跑（1048/0/3）一致；`merge-i6-poli-2026-12-17.md:41` 记 `1276 passed / 0 failed / 6 ignored`。**记录本身真实**，但：
- 只覆盖 3 项；`deps`/unsafe/CI 绿/bench 回归/截图/跨平台均无记录；
- 「ignored」项只报数量，不列名（6 个 ignored 均来自各 crate 手写 bench，需在报告里列出以证明不是被误标慢测/失败测试）；
- 报告中的「测试二进制数」口径不稳定（37→41→43→44→47 个，含空 bin 与 doctest crate），建议在模板中统一定义。

### 2.4 检查清单缺项汇总（对照 `TESTING.md` §7 / `CONTRACTS-R0` GATE-01…15）

| 检查项 | 现状 | 缺口 |
|---|---|---|
| 架构分层/依赖方向 | 仅 `ci.yml` deps job（**且当前全红**）；merge runbook、verify_all 均无 | 本地/合并门禁无分层检查；合同与 forbid 口径冲突未修 |
| bench 回归 | **无任何门禁/duty 调用**（perf_regression 分支未合并、`#[ignore]`） | 无 CI bench；无合并前 bench；无阈值执行 |
| 依赖白名单 | 仅 ci.yml（坏） | 未进入 runbook；无 `deny.toml`/`cargo deny/audit/machete` |
| 禁止 unsafe | 编译期 `[workspace.lints.rust] unsafe_code="forbid"` + 各 crate `#![forbid(unsafe_code)]`（有效）；文本扫描在 deps job（坏） | 合并门禁无 unsafe 扫描（编译期可兜底）；`unsafe` 文本命中仅注释 |
| 文档链接 | verify_all `docs.links_spotcheck`（WARN；broken=8；仅覆盖 docs 仓 7 类目录） | game 仓 `docs/*.md` 无链接检查；broken=8 仅 WARN |
| 确定性 L0/L1/L2 门禁 | 有 in-process 确定性测试（wb_world gen 双实例、wb_save 往返/回放、wb_sim claim 300 tick、wb_headless toy）；**无 L1 整机 1T vs 8T、无 L2 跨平台（CI 仅 ubuntu）、无 GATE-03 激活** | 真实内核确定性与跨平台门禁缺席 |
| 金样/快照门禁 | 仅 wb_save/econ 手写金值断言；无 `insta`（未引入）；worldgen 金值只落盘不测试 | 生成金值、回放哈希金样未进门禁 |
| 覆盖率/变异 | 无（见 §4） | 无覆盖率基线；无 `cargo-mutants` |
| 内容校验门 | `wb_data::validate()` 有 45 条集成测试；CLI `validate-content` 不存在 | `TESTING.md` §5.3 的 `wb_headless validate-content --content C0 --lint` 无入口 |
| 截图回归 | `wb_app/tests/screenshot_regression.rs`（feature+ignore+需 Bevy 首次编译） | 默认门禁 0 测试；CI 无 GPU runner |

---

## 3. 基准与回归防护

### 3.1 `crates/*/results/` 与 `docs/*_REPORT.md` 的可重复性

- **结果文件总数 38 个**（快照）：`wb_core` 1（`blake3_run1.txt`，单文件内含 3 次 invocation 记录）、`wb_data` 3（run1..3）、`wb_headless` 3、`wb_narrative` 3、`wb_path` 1（`run1.txt`，文件头声明「每项 3 次中位（队列 3 次完整运行取中位）」）、`wb_render` 6（run1..3 + audio_run1..3）、`wb_save` 3、`wb_sim` 10（`run1.txt` + econ/life/ai 各 run1..3）、`wb_world` 8（gen_run1..3、elem_run1..3、gen_check、gen_hash_p1/p2）。
- **「3 次完整运行取中位」口径不一致**：`wb_data`/`wb_headless`/`wb_narrative`/`wb_render`/`wb_save`/`wb_world::gen`/`wb_sim::{econ,life,ai}` 有独立 run1..3 文件；而 `wb_core::blake3`、`wb_path`、`wb_sim`（调度）只有单个 `run1.txt`（内部 3 次重复取中位）。这满足「进程内 3 次取中位」，但不满足 `TESTING.md` §6.1「先多轮中位、再对 3 次完整运行取中位」。后续 `perf_regression` 阈值直接引用这些数字——口径不完全等价，须注明。
- **测量环境**：`wb_core/results/blake3_run1.txt` 自述测量期「宿主机有 32 个并发子智能体」、高负载时 520–560 MiB/s、负载回落后 893–898 MiB/s；其它 results 同样在共享开发机（20 逻辑核，i7-12700H）测得；`PERF_BUDGET.md` §5 GAP-P01 仍开放（空闲机正式复测未做）。→ 这些是**回归参照（量级）**而非验收阈值（DR-06），报告里大多已按要求标 `【实测·开发机】`/`[原型未迁移]`。

### 3.2 回归阈值 harness 现状

- **已存在但未合并**：分支 `feat/i6-perf-regress`（worktree `game-worktrees/i6-perf-regress`），commit `943909c`（`test(I6): perf regression harness + thresholds.json vs EV-P baselines`），包含：
  - `crates/wb_headless/tests/perf_regression.rs`（1,509 行，`#![forbid(unsafe_code)]`，手写 `Instant` 计时，逐项 3–5 次中位，超阈值打印 `PERF_REGRESSION <name> base= cur= ratio=` 并 fail；噪声 `(max-min)/median>20%` 打 `PERF_NOISY`，默认严格模式超阈值即 fail，`PERF_REGRESS_NOISE_TOLERANT=1` 可降级；输出 `$CARGO_TARGET_DIR/perf_regress.json`）；
  - `docs/benchmarks/thresholds.json`（32 项指标：wb_world gen 3、elem 2、wb_save 9、wb_sim 6、wb_path 10、wb_headless toy 2；`samples` 3–5，`max_ratio` 1.10–2.00，默认 1.1；`gate_refs` 写 `step_p95_regression_pct: 10`、`alloc_per_step_p95: 0`、`unknown_rate_max: 0.05`）。
  - 该测试**默认 `#[ignore]`**，运行命令 `cargo test -p wb_headless --release --test perf_regression -- --ignored --nocapture`。
- **未接线**：`main` 上无此测试（截至 21:53 `6164961` 未合并）；CI 无 bench job；merge runbook 只在「主进程要求时」可选跑 bench；`thresholds.json` 的 `alloc_per_step_p95=0` 无对应指标（分配计数器因 `unsafe_code=forbid` 无法放 `Counting` 全局分配器，测试头注释承认），`unknown_rate_max=0.05` 也只按相对回归守（wb_path 当前 fixture unknown 31.5%，已知欠账）。
- **任务书提到的 `wb_perf_regress` 分支**：不存在；实际分支名是 `feat/i6-perf-regress`。分支从 `68ad7c2`（i6-econ）拉出，落后 main 十余个合并；合并前需先 rebase/merge main 并重跑阈值（基线可能已随 wb_sim 新增 ai/poli 模块变化——thresholds 只覆盖 6 个 crate 的 32 项，不覆盖 wb_render/wb_narrative/wb_ai/wb_poli 等）。

### 3.3 `PERF_BUDGET.md` §5 GAP 与门禁映射

- §5 共 **23 条 GAP（GAP-P01…P23）**；与门禁直接映射：GAP-P18（`wb_headless bench` 整机基准）→ GATE-09/10/11（「待激活」）、GAP-P09（真实 AI 成本）→ STG-3/4、GAP-P04（多线程确定性）→ GATE-03、GAP-P11（零分配）→ GATE-07、GAP-P13（存档压缩/体积）→ GATE-11、GAP-P02/P22（渲染）→ GATE-12。
- **状态漂移**：`PERF_BUDGET.md:5`（v1.2）仍写「`wb_headless bench` 仍不存在（GAP-P18，预留 EV-P88+）」；而 `wb_headless`（I4）已合入 main，`bench` 子命令与 `BenchReport` 已实现（`crates/wb_headless/src/bench.rs` 582 行），只是**驱动为 ToyDriver 占位**（`docs/I4_WBHEADLESS_REPORT.md:10` 自述「当前所有 hash/性能数字均为玩具驱动占位，不是生产 StateHash 或验收阈值」）。建议把 GAP-P18 状态改为「CLI 骨架已有、真实 wb_sim 驱动待接入；EV-P88+ 仍预留」。
- **GATE 激活状态**（`CONTRACTS-R0.md:746-760`）：GATE-01 已激活（编译期）；GATE-02 已激活（但 CI 实现坏，见 P0-E1）；GATE-03 待激活、GATE-04 部分、GATE-05 待激活、GATE-06 待激活、GATE-07 待激活、GATE-08 待激活、GATE-09/10/11 待激活、GATE-12 部分、GATE-13 已激活（保留名部分）、GATE-14 「已激活（代码规则可起）」但未见 `#![deny(clippy::disallowed_methods)]`（`crates` 中 0 处 `disallowed_methods`）→ 需确认；GATE-15 待激活。**当前 15 个 GATE 中真正持续执行的只有 GATE-01（编译期）与 GATE-02（CI 坏）**。
- **`evidence-ledger` EV-P 引用一致性**：game `docs/*.md` 共 39 处 `EV-P` 引用、14 个不同编号（EV-P01/P03/P05/P06/P08/P10/P12/P13/P14/P15/P16/P17/P25/P29），全部命中 `synthesis/blueprint/evidence-ledger.md` 已分配的 EV-P01…EV-P87（`comm -23` 结果为空）；台账内共 89 个不同 `EV-P` 编号（含范围写法与 §7.2 正式行 02 个）；台账已预留 EV-P88+ 给 `wb_headless bench` 整机基线。**引用一致，无越界/未登记编号**。但 `PERF_BUDGET.md:5` 写「真源以台账 §7.2.6 为准」而 `thresholds.json` 的 32 项基线与 EV-P 的绑定未登记新 EV-P（只是「从 results 文件抄中位」）——若作为正式回归基线，建议在台账登记一条 EV-P 或标注「回归守卫≠验收」。

---

## 4. 测试质量与反模式

| 检查项 | 结果 | 证据/说明 |
|---|---|---|
| `assert!(true)` / 恒真断言 | 0 | `grep -rnE 'assert!\(true\)'` 0 命中 |
| 注释掉的断言 | 0 | `^\s*//\s*assert` 0 命中 |
| 空测试 / 无断言测试 | 0 空测试；启发式 5 个无直接 `assert/expect/panic` 的 `#[test]`：`wb_render/audio/bench.rs::audio_bench`（bench）、`wb_sim/econ/bench.rs::econ_bench_suite`（bench）、`wb_core/fixed.rs::clamp_panics_in_debug_when_bounds_reversed`（`#[should_panic]`）、`wb_save/src/blake3.rs::t0_official_vectors`（调用辅助断言）、`wb_world/src/error.rs::implements_std_error`（仅辅助） | 全仓 5,746 次 `assert*!` 调用；绝大多数测试有实质断言 |
| 测试间顺序依赖 / 全局状态 | 未发现 `static mut`；`wb_app/src/lib.rs:471` `OnceLock<AtlasData>`（只读缓存，确定性）；`wb_data/src/index.rs:478` `Mutex<PairCache>`（内部缓存，D 线细查）；测试无共享可变全局 | `cli.rs` 集成测试用按用例名隔离的 `CARGO_TARGET_TMPDIR/wb_headless_cli_tests/<name>`，每例前置 `remove_dir_all+create_dir_all`，并行安全 |
| 时间依赖 | 测试体内无 `Instant::now`/`elapsed()` 断言；`Instant` 只在 benches/examples/CLI 报告（`wb_headless/src/bench.rs`、`runner.rs`）与 `blake3.rs` 的 `#[ignore]` bench 中使用；`SystemTime` 只用于 `report.rs:1520` 的 `timestamp` 元数据 | 无墙钟阈值断言 |
| 随机种子未固定 | 测试均有固定种子/确定性伪随机循环（`wb_core/tests/slotmap_properties.rs:95`、`wb_world/tests/property.rs:153/212/556/644/714` 名为 `proptest_*` 但为手写确定性 PRNG，非 `proptest` crate） | `Cargo.toml` 无任何 dev 依赖；`proptest`/`insta` 未引入（`TESTING.md` 已注「尚未引入」） |
| 网络端口硬编码 | 0（无 `TcpListener/TcpStream/UdpSocket/127.0.0.1`；`wb_narrative/tests/narrative.rs:820` 只是字符串黑名单断言） | — |
| 外部二进制/环境依赖 | `wb_headless/tests/cli.rs` 30 条经 `env!("CARGO_BIN_EXE_wb_headless")` 起子进程（合法）；无网络访问 | — |
| flaky 可能性 | 低：无并发时序断言、无网络、无墙钟阈值；唯一风险是共享负载下的慢测试（`t22`）与 `#[ignore]` 手工 bench 的测量噪声（`PERF_REGRESS_NOISE_TOLERANT` 已设计） | `wb_headless` 测试写临时文件到 `CARGO_TARGET_TMPDIR`（默认 target 目录下，不写仓库） |
| 测试辅助代码重复 | `wb_data/tests/` 4 个文件各自复制 `load_main`/`data_dir`（各 4 份）；benches 中 `median`/`median3`/`round`/`permute` 等重复 2 份；无 `tests/common/`、无 `wb_testkit`、无根 `tests/`（只有 `tests/screenshots/` 一张 PNG）；无 `tests/fixtures/` | 对照 `TESTING.md` §3.1 规划目录尚未落地 |
| 测试命名与组织 | 命名规范漂移：`t0_` 423、`t1_` 13、`t6_` 21、`t3_` 1、`t4_` 1、`t2_/t5_/t7_/t8_/t9_` 0；`proptest_` 6、`cli_` 42、`toy_` 4、`bench_` 6、`snapshot_` 0；**未带 `t#_` 层前缀者约 559/1032（54%）**（含 `wb_core` blake3 官方向量、wb_narrative adjudicator/recording、wb_render audio 等） | `TESTING.md` §3.2 要求 `[层前缀]_[对象]_[行为]`；层前缀统计显示 T2/T3/T4/T5/T7/T8/T9 层几乎无标注，无法从名字映射到测试金字塔 |
| 用例 ID 对齐 | 138 处引用 `T-WG/T-WX/H-xx/DA/CN/AR/FT/MOD-T/S/OE` 等 ID，只在 `wb_core/src/sys.rs`、`wb_headless/src/{runner,scenario_file}.rs`、`wb_headless/tests/cli.rs`、`wb_sim/src/freq.rs` 5 个文件出现 | 无 `docs/coverage-map.md` 生成脚本；`TESTING.md` §9 要求的「MUST→用例 ID」对照表不存在 |
| doctest | 15 条（见 §1.5），全部通过 | 覆盖率低但存在 |
| 覆盖率工具 | **不可用**：未安装 `cargo-llvm-cov`、`cargo-nextest`、`llvm-tools-preview` component、`cargo-insta`、`cargo-deny/audit/machete`；`cargo-miri.exe` 存在但 miri component 未安装 | 建议：`rustup component add llvm-tools-preview` + `cargo install cargo-llvm-cov --locked`（装到 E 盘/cargo bin），先用 `cargo llvm-cov --workspace --locked --text` 出「整块没测过的模块」清单（不设百分比门槛，符合 `TESTING.md` §2 可选增强）；本地可先装 `cargo-nextest 0.9.154` 使 CI 的 `nextest-optional` 转正有依据 |
| 基准正确性自检 | 各手写 bench 有 warmup/正确性校验说明（如「跳过==全量」「并行==串行」写在 bench 注释）；`wb_world_gen_bench --check` 有确定性/不变量自检 | 可接受 |

**结论**：测试「干净度」很好（无装饰断言、无空测、无时间/网络依赖、无未固定随机），主要问题不在单测本身，而在**测试金字塔上层（集成/e2e/契约级）缺失**与**门禁没有真正接线**。

---

## 5. 质量指标基线（快照 `a74f142`）

| 指标 | 值 | 说明/命令 |
|---|---:|---|
| 生产代码 LOC（不含测试/bench/examples） | **82,338** | 153 个生产 `.rs` 文件 + 1 个 `[[bin]]` 基准目标（`wb_world/src/gen/bench.rs`） |
| 内联测试 LOC（`#[cfg(test)]` 之后） | 24,835 | 61 个源文件含内联 `#[cfg(test)]` |
| 独立测试文件 LOC（`src/**/tests.rs|bench.rs`） | 9,241 | `#[cfg(test)] mod tests/bench;` 声明 |
| `tests/` 目录 LOC | 9,276 | 16 个集成测试文件 |
| 测试/生产 LOC 密度 | **52.7%**（43,368 / 82,338） | 最高 wb_core 122.0%、wb_sim 70.2%、wb_world 62.9%；最低 wb_data 22.1%、wb_render 35.6%、wb_app 35.9% |
| 测试数（默认构建） | **1051**（1036 常规 + 15 doctest；passed 1048 / ignored 3） | 后合并 `6164961`：1276 passed / 6 ignored（47 二进制） |
| `clippy -D warnings` | **0 warning**（exit 0） | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `cargo fmt --check` | exit 0 | — |
| `unsafe` 关键字（生产代码） | **0** | 3 处命中全在文档注释（`wb_core/src/rng.rs:5`、`wb_render/src/audio/director.rs:3`、`wb_sim/src/ai/mod.rs:20` 的「无 `unsafe`」自述）；编译期 `[workspace.lints.rust] unsafe_code="forbid"` + 各 crate `#![forbid(unsafe_code)]` |
| `#[allow(...)]` | **24**：`clippy::too_many_arguments` 22、`clippy::should_implement_trait` 1（`wb_core/src/fixed.rs:253`）、`clippy::module_inception` 1（`wb_render/src/audio/mod.rs:39`） | 其中 16 处无 `// reason:` 注释：wb_path 8、wb_data 3、wb_core 2、wb_narrative 1、wb_render 1、wb_world 1；无 `allow(unsafe_code/dead_code/unused)` 滥用 |
| 生产 `unwrap()` / `expect()` / `panic!` / `unreachable!` | **28 / 14 / 1 / 2**（粗略 grep，切分 `#[cfg(test)]`、排除 test-only 文件/bench/examples/bin） | 分布：wb_core 10/1/0；wb_save 10/2/0；wb_world 6/1/0；wb_data 1/3/0；wb_narrative 0/4/0；wb_path 1/1/0；wb_sim 0/2/1；其余 0（D 线有细查，口径可能略异） |
| `todo!()` / `unimplemented!()`（生产） | 0 | — |
| TODO/FIXME/HACK/XXX（生产注释） | **71**：`TODO(v0.3)` 41（全部在 `wb_api` 契约占位类型/文档，已列 `docs/I1_WBAPI_REPORT.md` open 项）；`TODO(merge)` 24（`wb_sim::ai` 对齐项，汇总于 `docs/I3_WBAI_REPORT.md` §7）；`TODO` 7；FIXME/HACK/XXX **0** | `wb_data` 的 `TODO` 为块注释/doc 注释 |
| `dbg!`（生产） | 0 | `println!/eprintln!/print!` 40 处全部是合法 CLI 输出：`wb_headless/src/cli.rs` 28、`wb_app/src/main.rs` 10、`wb_data/src/lib.rs` 2（doc example）；库路径无打印 |
| 断言调用总数 | 5,746 | `assert!/assert_eq!/assert_ne!` |

---

## 6. 问题清单（P0 / P1 / P2）

> 格式：编号（级别，类别 E）｜证据｜影响｜最小修法｜建议子任务切分。

### P0

#### P0-E1 CI `dependency-gate` 连续 14 次推送失败，且合并门禁从不检查 CI
- **证据**：GitHub Actions API 共 21 次 run：7 success（至 `a7c7d46` 12:26Z），13 failure + 1 in_progress（自 `1736fc8` 12:27Z 起全部在 `dependency-gate` 步骤失败；`rustfmt/clippy/test/nextest-optional` 均 success）。失败日志两类：① `1736fc8`：`FAIL: wb_net 依赖树命中禁止项 /^(bevy|…|wb_world|…)\b/`、`FAIL: wb_narrative 依赖树命中禁止项 …`（exit 1）；② 之后全部：`error: no matching package named blake3 found … offline mode`（exit 101）。本地按 `ci.yml:123-233` 原样执行在 `a74f142` 复现 ①（`FAIL: wb_net …`、`FAIL: wb_narrative …`、`依赖门禁失败`）。`ci.yml:152-153/182/211` 用 `cargo tree --locked --offline`，而 deps job（`ci.yml:111-119`）没有 `Swatinem/rust-cache`（其余 4 个 job 有）也没有 `cargo fetch --locked`；`ci.yml:223-224` 的 forbid 用传递闭包且含 `wb_world/wb_path`，与 `CONTRACTS-R0.md:481-482`（CRATE-11/12 允许直接依赖 `wb_save`）及 `wb_save/Cargo.toml:16-19`（`wb_save → wb_world/wb_data`）冲突。`game_merge_runbook.md:75-100` §5 只列 fmt/clippy/test；全部 `merge-*.md` 中 0 份记录 CI/gate 状态。受影响合并：i6-contract 之后 13 个（`1736fc8`…`3442e42`）。
- **影响**：唯一自动化跨切面门禁（依赖方向/白名单/`wb_script` 保留名/unsafe 扫描）事实上长期失效，坏依赖（`wb_net→wb_save→wb_world` 传递）与任何违规都无人拦截；「CI 红」变成常态，门禁公信力归零。
- **最小修法**：`ci.yml` deps job：① 在「Dependency direction…」步骤前加 `cargo fetch --locked`（或去掉 `--offline`，或给 deps job 补 `Swatinem/rust-cache@v2`）；② `forbid wb_net`/`forbid wb_narrative` 改为只检查**直接依赖**（`--depth 1`）或从 forbid 正则移除经 `wb_save` 合法传递的 `wb_world`、`wb_data`；若合同本意就是传递禁止，则须改合同与 `wb_save` 依赖（不推荐）。③ 合并 runbook §5 增加 `deps/unsafe` 本地复跑命令（等价脚本）与「CI 最新 run 为 success 或记录失败原因并由主进程豁免」的硬条件；merge 报告模板增加 CI run id/conclusion 行。
- **子任务切分**：T1 `fix-ci-deps-gate`（只改 `.github/workflows/ci.yml`，push 后确认 run 绿）；T2 `update-merge-runbook-gates`（runbook §5/§9 + 报告中 CI 字段 + 模板）；T3 `ops-gate-script`（把 deps/unsafe 检查收成 `workspace/scripts/check_game_gates.sh` 供本地/verify_all 调用）。

#### P0-E2 `gen→sim→save→replay→load` 端到端链路 0 自动化测试；`wb_headless` 只有 ToyDriver
- **证据**：`crates/wb_headless/src/toy.rs:126` 是唯一 `impl SimDriver`；`cli.rs:669`「drivers: toy (placeholder; real wb_sim adapter pending)」；`runner.rs:541-543` 自述占位、hash 非生产 `StateHash`；USAGE（`cli.rs:70-130`）仅 `scenario|bench|list|version|help`，无 `replay`/`validate-content`/`gen`（与 `TESTING.md` §5.3/§7 列出的命令不符）；`wb_save/tests/save_contract.rs:17` 用 `TestSim` 桩；`wb_sim/tests/pipeline_smoke.rs` 用闭包 `exec` 不触真实系统；`wb_world::worldgen` 在 `crates/wb_world/src` 之外 0 调用者；`wb_save` 只依赖 `wb_world::WorldGrid` 类型；`wb_headless/src/report.rs:320` invariants 为占位。GATE-03/05/06/15、DA-01…DA-11 全部「待激活」或未验证。
- **影响**：项目最核心的「生成→模拟→存档→回放→读档」不变量（确定性、存档往返、回放一致、`world_hash` 范围、读档续跑等价）没有任何自动化保护；`wb_headless bench` 的验收数字是玩具数字（`docs/I4_WBHEADLESS_REPORT.md:10` 亦承认）。
- **最小修法**：① 在 `crates/wb_headless/src/` 增加 `RealDriver`（实现 `SimDriver`，内部用 `wb_api`/`wb_sim` 最小真实循环 + `wb_world::worldgen` 生成世界 + `wb_save::SaveBuilder` 快照），并补 `replay`/`validate-content` 子命令（或最简：`scenario` 增加 `--driver real`）；② 在仓库根新增 `tests/e2e_pipeline.rs`（或 `wb_headless/tests/` 集成）跑一条最小链路：`generate(512, seed 7) → 100 tick 真实调度 → SaveBuilder 编码 → SaveReader 解码 → 续跑 100 tick → 断言 `world_hash` 与非中断路径逐字节一致`，同时覆盖双实例逐 tick 一致与 `data_hash` 失配拒载；③ 为 `wb_world::gen` 增加金值钉值测试（`gen_hash_p1` 的 3 个 `content_hash` + `content_hash_world` 复算）。
- **子任务切分**：T1 `wb-headless-real-driver`（最小 SimDriver + `--driver real` + 1 条 e2e 测试）；T2 `e2e-gen-save-resume-test`（独立测试文件，含 GATE-05/06 断言）；T3 `wb-headless-replay-validate-content`（CLI 子命令 + 与 `TESTING.md` 对齐）。

#### P0-E3 docs 仓统一门禁 `verify_all.mjs` 对 game 仓 0 检查，且 WARN/SKIP 不阻断、可静默失效
- **证据**：`grep -ic game workspace/scripts/verify_all.mjs` = 0（1092 行里没有一项跑 `cargo`、没有读 `game/` 下任何文件）；`verify_all.mjs:1056` 仅 `totals.fail===0` 才 PASS（:1090 exit code 同）；`verify_all.mjs:245-248` 当 `npx/tsx` spawn 失败时 9 个 notes 项记 `SKIP`；`--fast` 跳过 6 项；WARN 永不阻断（audit.reports 37/43、audit.deep 35/43、links broken=8、r2_deliverables 0/9 长期挂着）。两次实跑（13:22:38Z FAIL 2 项；13:55:35Z PASS 0 FAIL 4 WARN）之间靠并发改脚本/补 verdict 才转绿，说明门禁没有版本绑定且 FAIL 项本身悬置过一段时间。
- **影响**：「统一验证入口」名不副实——游戏仓的门禁（fmt/clippy/test/deps/unsafe/CI/perf）没有任何机器检查入口；docs 仓的 28 项门禁可以因为环境缺 `tsx`/`node` 整组 SKIP 而仍 PASS；WARN 积压无人跟进。
- **最小修法**：① 给 `verify_all.mjs` 新增 `game.*` 检查组（见 §7.2）；② 新增策略：必需项（notes、game.*）`SKIP` 必须升级为 `FAIL`（或至少 `FAIL` 若 cause 是 spawn-error/timeout，只有 `--fast` 显式允许 SKIP 并在 `gate` 中降级为 `PASS_WITH_SKIP` 且 exit 2）；③ 为 WARN 设上限/清单（如 `warnBudget`），超限即 FAIL。
- **子任务切分**：T1 `verify-all-game-checks`（新增 6–8 项 + 伪代码见 §7.2）；T2 `verify-all-skip-policy`（SKIP 语义 + `--fast` 标记）；T3 `verify-all-warn-burndown`（清 4 条 WARN 或登记豁免）。

### P1

#### P1-E1 `docs/TESTING.md` 与实现/CLI 漂移
- **证据**：`docs/TESTING.md` v1.1 头部仍写「当前仓库零第三方依赖、`Cargo.toml` 未引入任何测试 crate」（现 `wb_data` 引 `serde/ron/blake3`，`wb_app` 可选 `bevy`，`Cargo.lock` 有 20 个第三方包）；§5.3/§7 列出的命令 `wb_headless replay --seed … --compare-threads 1,8`、`validate-content --content C0 --lint`、`gen --seed 3271 --size 1024 --threads 1,8`、`cargo test --test determinism_double_instance_200_ticks` 在 CLI/仓库中均不存在；§3.1 规划的 `tests/common/`、`tests/fixtures/`、`tests/fixtures/golden/`、`demos/`、`cases/`、`fixtures/`、`reports/bench/` 均未创建（仓库只有 `tests/screenshots/`）；§3.2 命名约定执行率约 45%。
- **影响**：测试与门禁的「单一事实来源」文档过期，新任务/审校按文档执行命令会直接报错或跑空，降低规范可信度。
- **最小修法**：把 `TESTING.md` 更新到「现行实现」口径（明确 `[已完成]/[进行中]/[规划]`，把不存在的命令标 `[规划]` 并挂到 I3/I4/I6 任务），并把「零第三方依赖」改为「默认 feature 零第三方；内核 crate 仅 wb_data 引 serde/ron/blake3，wb_mod 引 serde/ron；wb_app 可选 bevy」；同时增补一节「现行门禁实况」列出 verify_all/ci.yml/runbook 的真实命令。
- **子任务切分**：单任务 `docs-testing-realign`（文档）+ `ci-test-doc-command-check`（脚本校验文档里出现的 `wb_headless <cmd>` 真实存在）。

#### P1-E2 基准回归 harness 未合并、未接入门禁
- **证据**：`feat/i6-perf-regress` `943909c` 含 `crates/wb_headless/tests/perf_regression.rs`（1509 行）+ `docs/benchmarks/thresholds.json`（32 指标），但未合 `main`；测试默认 `#[ignore]`；CI 无 bench job；runbook §5 只在「主进程要求时」可选跑 bench；阈值基线来自 `crates/*/results/*.txt`，其中 wb_core/wb_path/wb_sim 只有单文件 3 次进程内重复；`thresholds.json` 的 `gate_refs.alloc_per_step_p95: 0` 无实际指标；wb_sim 已将 `run1.txt` 作为 6 个阈值来源，但 `wb_sim` 后续新增 ai/poli 模块不在阈值集合内；`PERF_BUDGET.md:5` 仍写 `wb_headless bench` 不存在（GAP-P18），与 I4 实现状态不一致。
- **影响**：没有回归阈值执行点，性能退化只能在人工复测时发现；GATE-09/10/11 永远「待激活」。
- **最小修法**：review/合并 `feat/i6-perf-regress`（先 merge main、重跑 32 项阈值）；在 `ci.yml` 增加 `perf-regression` job（`ubuntu-latest` 上跑 release 基线，`continue-on-error: true` 观察一轮后转阻断，或设 `schedule` nightly）；runbook §5 把 perf_regression 设为「合并前必跑（超阈值需主进程批准）」；更新 `PERF_BUDGET.md` GAP-P18/GATE-09 行；补齐 wb_core/wb_path/wb_sim 的 run2/run3 文件或在 thresholds 注明「单文件 3 次进程内中位」。
- **子任务切分**：T1 `merge-i6-perf-regress`；T2 `ci-perf-regression-job`；T3 `perf-budget-gap-sync`（文档）。

#### P1-E3 合并门禁清单缺 deps/unsafe/CI 绿/bench 回归（制度层）
- **证据**：`game_merge_runbook.md:75-100` §5 三条命令；`merge-*.md` 无一份记录 deps/unsafe/CI/bench（除个别分支按主进程要求复测 bench 并写在报告 §5）；`docs/DEV_STANDARDS.md` §10/§14 虽要求「禁止 unsafe/依赖授予表/CI 绿」，但合并执行 checklist（C1–C6，runbook §2）不含这些。
- **影响**：门禁只存在于 CI 且 CI 坏（P0-E1）；制度上允许合并者「只跑 fmt/clippy/test」。这与 U38/U40 的高质量要求冲突。
- **最小修法**：runbook §2 预检加 C7「CI 最新 run 为 green（或已登记豁免）」、C8「deps 门禁本地脚本 exit 0」；§5 增加 `bash workspace/scripts/check_game.gates.sh`（deps+unsafe+可选 bench）一行；merge 报告模板加「门禁矩阵：fmt/clippy/test/deps/unsafe/CI/bench」表。
- **子任务切分**：同 P0-E1 的 T2/T3（可合并执行）。

#### P1-E4 确定性与金值覆盖缺口（真实内核/跨平台/金样钉值）
- **证据**：① 无真实内核 1T vs 8T 一致性测试（`wb_headless/tests/cli.rs` 的 `cli_scenario_threads_accepted_and_do_not_change_hash` 用 ToyDriver，`--threads` 无效；`wb_world`/`wb_sim` 无并行路径——尚无 rayon/线程实现，`Cargo.lock` 无 rayon）；② CI 仅 `ubuntu-latest`，无 windows 矩阵 → L2 跨平台不测（`TESTING.md` §5.1 要求 windows+ubuntu 同种子 2000 tick 对比 `state_hash`）；③ `wb_world::gen` 的 `content_hash` 金值未在测试中钉值（`gen/tests.rs` 0 个 64-hex；只在 `results/gen_hash_p1.txt`/`gen_hash_p2.txt`）；④ `wb_save` 的「写→读→续跑 100 tick 的 `world_hash` 与原实例一致」（GATE-05）无真实 sim 测试（TestSim 无法验证）；⑤ `wb_save` 金样测试（`save_contract.rs:634-678`）注释说「格式或哈希覆盖变更必须显式更新」，但无脚本/门禁强制该流程。
- **影响**：GATE-03/05/06/15 无法激活；未来引入并行/跨平台时缺少回归防线；生成算法漂移只能靠人眼看 results 文本。
- **最小修法**：① 加 `wb_world/tests/gen_golden.rs`（3–4 个 `content_hash` 字面量断言 + `step_hashes[0..17]` 首尾摘要）；② 加 `wb_save/tests/save_resume_real_sim.rs`（配合 P0-E2 的 RealDriver 或最小真实 sim）；③ CI 加 `windows-latest` + `ubuntu-latest` 的 `test` job（至少 `wb_headless scenario`/`wb_save`/`wb_world` 子集）记录 L2 差异；④ 在 `verify_all` 加「golden 字面量变更需提交说明」的轻量检查（或文档规则）。
- **子任务切分**：T1 `gen-golden-test`；T2 `save-resume-real-sim-test`；T3 `ci-cross-platform-l2`。

### P2

#### P2-E1 测试命名规范漂移
- **证据**：`--list` 1032 个测试名中仅 `t0_`423 / `t1_`13 / `t6_`21 / `t3_`1 / `t4_`1 带层前缀（约 45%）；`cli_`42、`toy_`4、`proptest_`6、`bench_`6，其余 ~54% 无层前缀（wb_core blake3/hash/rng、wb_narrative adjudicator/recording/gateway、wb_render audio、wb_data 等）。`TESTING.md` §3.2 规定 `[层前缀]_[对象]_[行为]`。
- **影响**：无法从测试名检索测试金字塔层级/用例 ID（T-WG/WX/H/DA…）；coverage-map 脚本无从生成。
- **最小修法**：新测试强制 `t0_…` 前缀 + 注释写用例 ID；存量在 `docs/coverage-map.md` 生成时用映射表补齐；不要求重命名存量（避免无谓 churn）。

#### P2-E2 慢测试 `t22_invariants_ten_seeds`（>5 s，无预算门禁）
- **证据**：`wb_world/src/gen/tests.rs:1141-1165`，10 组种子含 2048²，独立计时 8.66–11.74 s（并行套内 7.7–15.2 s 的绝大部分）；未 `#[ignore]`；全仓无测试耗时预算脚本（`TESTING.md` §2 写了 T0 ≤60 s 等但无实现）。
- **影响**：`cargo test -p wb_world` 每次 ~8–15 s；随种子增加会恶化；开发者可能为省时跳过 `wb_world` 测试。
- **最小修法**：把 2048²/10 种子用例标 `#[ignore = "nightly: 10 seeds incl 2048"]` 或拆成 `t22_invariants_four_styles`（512² 快集）+ `t22b_invariants_large`（ignored）；在 CI 加 `cargo test --workspace --locked -- --ignored`（nightly）步骤。

#### P2-E3 16/24 个 `#[allow]` 缺 `reason`
- **证据**：24 处 `#[allow(...)]` 中 16 处无 `// reason:`（wb_path 8、wb_data 3、wb_core 2、wb_narrative 1、wb_render 1、wb_world 1）；全部是 `clippy::too_many_arguments`（22）与 2 个单例。无 `allow(unsafe_code/dead_code/unused)`。
- **影响**：无法区分「必要例外」与「压警告」；审校负担。
- **最小修法**：给 16 处补一行 `// reason: …`；或全局 `clippy::too_many_arguments` 阈值配置 + 逐处 reason 校验脚本（grep `#!?\[allow\(` 必须同/前行含 reason）。

#### P2-E4 生产 TODO 71 处未接入 open-items 门禁
- **证据**：`TODO(v0.3)` 41（wb_api 契约占位，已列 I1 报告）、`TODO(merge)` 24（wb_sim::ai，I3 报告 §7）、`TODO` 7；无 FIXME/HACK/XXX。
- **影响**：随合并递增，可能被遗忘；`wb_api` 的 `TODO(v0.3)` 若在报告 open 项外新增则无追踪。
- **最小修法**：加轻量脚本统计并按文件/marker 归类输出到 `docs/open-items.md`（或 verify_all WARN 项），对 `TODO(v0.3)`/`TODO(merge)` 只要求报告节存在。

#### P2-E5 例子目标重名 `bench.exe`
- **证据**：`crates/wb_sim/examples/bench.rs` 与 `crates/wb_narrative/examples/bench.rs` 均为 `bench` 目标，`cargo test`/`clippy --all-targets` 输出 `warning: output filename collision at …/examples/bench.exe`（cargo 称未来可能成 hard error）；`wb_data/examples/bench_wbdata.rs`、`wb_sim/examples/bench.rs`、`wb_render/examples/bench_render.rs` 等命名不统一（`wb_sim` 另有 `life_bench.rs`、`ai_bench.rs`）。
- **影响**：共享 target 目录下后编译者覆盖前者；未来 cargo 升级可能直接失败。
- **最小修法**：重命名 `wb_sim/examples/bench.rs → bench_sim.rs`、`wb_narrative/examples/bench.rs → bench_narrative.rs`（同步 `docs/*_REPORT.md` 运行命令）。

#### P2-E6 生产 panic-prone 计数基线（待 D 线细查对齐）
- **证据**：见 §5（unwrap 28 / expect 14 / panic! 1 / unreachable! 2；其中 `wb_core` 10 unwrap、`wb_save` 10/2、`wb_world` 6/1）。粗略 grep，切分按首个顶层 `#[cfg(test)]`。
- **影响**：库内 `unwrap/expect` 在坏输入下可能 panic；需与 D 线结果对齐并确定白名单/容量有界性。
- **最小修法**：与 D 线台账合并去重；为每个生产 `unwrap/expect` 加 `// SAFETY/invariant:` 说明或改 `Result`；加 clippy lint `unwrap_used`/`expect_used` 设为 warn（仅内核 crate）。

#### P2-E7 测试辅助代码重复与夹具未集中
- **证据**：`wb_data/tests/{hash_and_dsl,index_match,patch_and_content,pipeline}.rs` 各有 `load_main`/`data_dir`（4 份）；benches 中 `median/median3/round/permute/parse_u64` 重复；无 `tests/common`/`wb_testkit`；`tests/` 根只有 `screenshots/`。
- **影响**：夹具/断言口径分叉；新测试复制粘贴。
- **最小修法**：抽 `wb_testkit` 内部 crate 或 `crates/<c>/tests/common/mod.rs`；bench 公共 `median` 放 `wb_core/src/bench_support` 或各 bench 共用 include。

#### P2-E8 CI 治理缺项（跨平台/定时/nextest/deny）
- **证据**：`ci.yml` 5 个 job 全部 `runs-on: ubuntu-latest`；无 `schedule`/`workflow_dispatch`/`matrix`；`nextest-optional` `continue-on-error: true` 永久非阻断（`ci.yml:88-109`）；`ci-gates`（cargo-deny/audit/machete）与 `nightly-gungraun` 注释未启用（`ci.yml:250-299`），无 `deny.toml`；无 `cargo-mutants`/`cargo-llvm-cov` 步骤。
- **影响**：无夜间大样本/跨平台 L2/依赖漏洞治理/覆盖率观测；nextest 永远不转正。
- **最小修法**：加 `schedule: cron` nightly job（含 `--ignored` bench、跨平台 L2、perf_regression）；`deny.toml` 落盘后启用 `cargo-deny`（先 `continue-on-error` 观察一轮）；安装 nextest 后把 nextest 升为阻断（`cargo test --doc` 保留）。

#### P2-E9 `verify_all` WARN 积压与首轮状态报告过时
- **证据**：当前 4 条 WARN：`audit.reports` 37/43（6 个网页类目标）、`audit.deep` 35/43（8）、`dir.r2_deliverables` 0/9、`docs.links_spotcheck` broken=8；磁盘 `VERIFY_ALL_STATUS.md` 仍为 12:48:11Z 版本（FAIL 1 于 I-07，现已不存在）；`state.csv.directives` 此前 21/40 行列数异常，13:55 复跑已消失。
- **影响**：WARN 长期挂起等于没有信号；状态文件与实况不一致。
- **最小修法**：每次轮次末由 state-steward 重跑 `node workspace/scripts/verify_all.mjs` 刷新三件套；为 6 个网页类目标登记豁免（`audit.reports` 已有 warn 口径，文档化）；修 8 条历史日志断链；推进 R2 交付物落盘。

---

### 6.1 Top 5 最应马上补的测试 / 门禁

1. **修 CI `dependency-gate` + 把 deps/unsafe/CI 绿纳入合并门禁**（P0-E1/P1-E3）：`cargo fetch --locked`（或去 `--offline`）+ 修 `forbid wb_net/wb_narrative` 口径 → push 确认 GitHub Actions 绿；runbook §5 加 deps/unsafe 本地脚本与 CI 状态检查；merge 报告模板加门禁矩阵表。
2. **`gen→sim→save→replay→load→resume` 跨 crate e2e 测试**（P0-E2/P1-E4）：`tests/e2e_pipeline.rs` 断言「生成 512² seed 7 → 100 tick → 快照 → 解码 → 续跑 100 tick」的 `world_hash` 与非中断路径逐字节一致；并给 `wb_headless` 加 `RealDriver`（`--driver real`）与 `replay`/`validate-content` 子命令。
3. **合并 `feat/i6-perf-regress` 并接入 CI bench 回归**（P1-E2）：重放 32 项阈值、加 `perf-regression` job（nightly/先非阻断再转阻断），补 wb_core/wb_path/wb_sim 的 3 次完整运行文件或注明口径；同步 `PERF_BUDGET.md` GAP-P18/GATE-09 状态。
4. **补齐确定性/金值测试**（P1-E4）：`wb_world/tests/gen_golden.rs` 钉住 `content_hash`（seed 135/3271/8191）+ `step_hashes` 摘要；`wb_save/tests/save_resume_real_sim.rs`（GATE-05）；CI 加 windows+ubuntu 双平台 L2 对比并记录差异。
5. **扩 `verify_all.mjs` 覆盖 game 仓 + 修 SKIP 语义**（P0-E3）：新增 `game.fmt/clippy/test/deps/unsafe/ci_status/perf_regress/bench_artifacts/golden` 等检查，必需项 `spawn-error`/`timeout` 记 `FAIL`，`--fast` 标记 `PASS_WITH_SKIP` 且 exit 2。

---

## 7. 复检清单

### 7.1 可自动化指标表（复检用；`a74f142` 基线 → `6164961` 最新）

| 指标 | 复检值（a74f142） | 通过判据 | 采集命令 |
|---|---:|---|---|
| `cargo fmt --all -- --check` | exit 0 | exit 0 | 同左 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0，0 warning | exit 0 且 stderr 无 `warning:`（忽略 examples 名冲突修复后） | 同左 |
| `cargo test --workspace --locked --no-fail-fast` | 1048 passed / 0 failed / 3 ignored（44 行 result） | failed=0；ignored 全为 bench/GPU 白名单；timeout 内完成 | 同左（解析 `test result:` 行求和） |
| `cargo test --workspace --locked -- --list` | 1051（1036 + 15 doctest） | ≥ 基线（允许合理波动，下降需解释） | 同左 |
| 每 crate 测试数 | 见 §1.2 表 | 新增模块必须带测试（≥ 每模块 1 正 1 负） | `--list` 按 crate 聚合 |
| ignored 数 | 3（默认）；6（6164961） | 仅 bench/GPU 白名单；新增 ignored 需注释理由 | `grep -rn '#\[ignore' crates --include='*.rs'` |
| `#[should_panic]` | 1 | 变更需说明 | grep |
| `unsafe`（生产） | 0 | 必须 0 | `grep -rnE '\bunsafe\b' crates/*/src crates/*/tests` 排除原注释/属性（同 ci.yml 文本扫描） |
| `dbg!`（生产） | 0 | 必须 0 | grep |
| `#[allow(...)]` | 24（16 无 reason） | 每处必须有 `reason:`；总数不增长或需批准 | grep `#!?\[allow\(` 并检查同行/前一行 `reason` |
| TODO/FIXME | TODO 71；FIXME 0 | FIXME/HACK/XXX = 0；TODO 新增需登记 open item | grep |
| 生产 unwrap/expect/panic | 28 / 14 / 1（粗口径） | 不增长；与 D 线台账对齐 | 脚本切分 `#[cfg(test)]` |
| 慢测试（>5 s） | 1 条（`t22_invariants_ten_seeds` 8.7–11.7 s） | ≤1 条且已登记；单测 ≤30 s | 逐 test 计时脚本（或 nextest slow-timeout） |
| 测试/生产 LOC 密度 | 52.7%（43,368 / 82,338） | ≥ 50%（不强制但下滑需解释） | 脚本切分 |
| 覆盖率（llvm-cov 区域/行，若安装） | 未运行（工具未装） | 无硬阈值；每模块至少被覆盖（0% 模块 = FAIL） | `cargo llvm-cov --workspace --locked --summary-only` |
| doctest 数 | 15 | 不降 | `--list` 中 `Doc-tests` 段 |
| 门禁项通过数 | fmt 1/1、clippy 1/1、test 1/1、deps 0/1（本地复现失败）、unsafe 编译期 1/1、CI 0/1、perf_regress 0/1（未合并）、bench3runs 部分、golden 部分 | 必需项全 1；CI 绿/依赖门禁/perf harness 合入 | 见 §7.2 |
| `verify_all.mjs` | 第二轮 24 PASS / 0 FAIL / 4 WARN / 0 SKIP（gate PASS） | FAIL=0 且必需项 SKIP=0 | `node workspace/scripts/verify_all.mjs --no-write --json` |
| 合并报告门禁记录完整率 | 0/7 记录 deps/unsafe/CI；7/7 记录 fmt/clippy/test | 100% 记录 fmt/clippy/test/deps/unsafe/CI（bench 可选） | grep merge-*.md |
| EV-P 引用一致性 | 39 处 / 14 编号，0 缺失 | 全部在台账已分配区间内 | `comm` 两集合 |
| 结果文件三跑中位 | 38 个 results；wb_core/wb_path/wb_sim 主基准仅单文件 | 每个阈值来源有 3 次独立运行或标注「进程内 3 次中位」 | 脚本核对 thresholds.json `source` |

### 7.2 建议并入 `workspace/scripts/verify_all.mjs` 的检查项（≥6，含伪代码）

> 原则：全部只读、退出码语义与现脚本一致；新增 `game` group；每项输出 `count`（如 `1048p/0f/3i`）与 `evidence`。`ROOT` 为文档仓；`GAME_ROOT = resolve(ROOT, '../game')`（或环境变量 `WB_GAME_ROOT` 覆盖）。

```js
// 1) game.cargo_fmt —— 格式门（必需项）
function checkGameFmt({ timeout }) {
  const r = runCommand({ command: 'cargo', args: ['fmt', '--all', '--', '--check'], cwd: GAME_ROOT, env: cargoEnv(), timeout });
  addItem('game.cargo_fmt', 'game', 'game: cargo fmt --all -- --check', r.exitCode === 0 ? 'PASS' : 'FAIL',
    { evidence: clip(r.stderr || r.stdout || 'ok', 200), exitCode: r.exitCode, durationMs: r.durationMs,
      fix: 'cargo fmt --all 后重跑' });
}

// 2) game.cargo_clippy —— 静态检查门（-D warnings，必需项）
function checkGameClippy({ timeout }) {
  const r = runCommand({ command: 'cargo', args: ['clippy', '--workspace', '--all-targets', '--locked', '--', '-D', 'warnings'],
                         cwd: GAME_ROOT, env: cargoEnv(), timeout, logStdout: false });
  const warns = (r.stderr.match(/^warning: /gm) || []).length;
  addItem('game.cargo_clippy', 'game', 'game: cargo clippy --workspace --all-targets --locked -- -D warnings',
    r.exitCode === 0 && warns === 0 ? 'PASS' : 'FAIL',
    { count: `warnings=${warns}`, evidence: clip(lastLines(r.stderr, 3), 220), durationMs: r.durationMs });
}

// 3) game.cargo_test —— 全量测试门（解析 passed/failed/ignored；超时=FAIL）
function checkGameTest({ timeout }) {
  const r = runCommand({ command: 'cargo', args: ['test', '--workspace', '--locked', '--no-fail-fast'],
                         cwd: GAME_ROOT, env: cargoEnv(), timeout, logStdout: false });
  const text = r.stdout + '\n' + r.stderr;
  const sum = { p: 0, f: 0, i: 0 };
  for (const m of text.matchAll(/test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored/g)) {
    sum.p += +m[1]; sum.f += +m[2]; sum.i += +m[3];
  }
  const failedNames = [...text.matchAll(/^test (\S+) \.\.\. FAILED$/gm)].map(m => m[1]);
  const status = r.exitCode === 0 && sum.f === 0 && sum.p > 0 ? 'PASS' : 'FAIL';
  addItem('game.cargo_test', 'game', 'game: cargo test --workspace --locked --no-fail-fast', status,
    { count: `${sum.p}p/${sum.f}f/${sum.i}i`, evidence: clip(failedNames.join(', ') || lastLines(text, 2), 240),
      durationMs: r.durationMs, command: 'cargo test --workspace --locked --no-fail-fast' });
}

// 4) game.deps_gate —— 依赖方向/白名单/保留名/unsafe 文本扫描（本地等价脚本，必需项）
function checkGameDepsGate({ timeout }) {
  const r = runCommand({ command: 'bash', args: [resolve(ROOT, 'workspace/scripts/check_game_deps_gate.sh')],
                         cwd: GAME_ROOT, env: cargoEnv(), timeout });
  const ok = r.exitCode === 0 && /依赖门禁通过/.test(r.stdout);
  addItem('game.deps_gate', 'game', 'game: 依赖白名单/依赖方向/保留名/unsafe 扫描', ok ? 'PASS' : 'FAIL',
    { evidence: clip((r.stdout.match(/FAIL:[^\n]+/g) || []).join(' | ') || lastLines(r.stdout, 2), 240) });
}

// 5) game.ci_status —— GitHub Actions 最新 main run 必须 success（需 GH_TOKEN 环境；无 token 记 FAIL 或 SKIP→FAIL）
function checkGameCiStatus({ timeout }) {
  const token = process.env.GH_TOKEN || readFileSafe(resolve(ROOT, '../.secrets/gh_token.txt'));
  if (!token) return addItem('game.ci_status', 'game', 'game: GitHub Actions main 最新 run', 'FAIL',
    { evidence: '无 GH_TOKEN/.secrets/gh_token.txt；CI 门不可验证按 FAIL', fix: '注入 token 或确认 CI 状态' });
  const res = runCommand({ command: 'curl', args: ['-s', '-m', '20', '-H', `Authorization: Bearer ${token}`,
    '-H', 'Accept: application/vnd.github+json',
    'https://api.github.com/repos/inliver233/new-worldbox-game/actions/runs?branch=main&per_page=1'], timeout });
  const j = extractJson(res.stdout);
  const run = j?.workflow_runs?.[0];
  addItem('game.ci_status', 'game', 'game: GitHub Actions main 最新 run', run?.conclusion === 'success' ? 'PASS' : 'FAIL',
    { count: `${run?.head_sha?.slice(0,8) || '?'} ${run?.conclusion || '?'}`, evidence: `run=${run?.id} ${run?.html_url || ''}` });
}

// 6) game.perf_regress_ready —— 回归 harness 存在性 + 阈值文件 + 最近一次 perf_regress.json
function checkGamePerfRegress() {
  const harness = resolve(GAME_ROOT, 'crates/wb_headless/tests/perf_regression.rs');
  const thresholds = resolve(GAME_ROOT, 'docs/benchmarks/thresholds.json');
  const report = resolve(GAME_ROOT, 'target/perf_regress.json'); // 或 CARGO_TARGET_DIR
  const missing = [harness, thresholds].filter(p => !existsSync(p));
  if (missing.length) return addItem('game.perf_regress_ready', 'game', 'game: 性能回归 harness/阈值', 'FAIL',
    { evidence: `缺少: ${missing.map(relPosix).join(', ')}`, fix: '合并 feat/i6-perf-regress 或落盘 thresholds.json' });
  const t = JSON.parse(readFileSync(thresholds, 'utf8'));
  const rep = existsSync(report) ? JSON.parse(readFileSync(report, 'utf8')) : null;
  const regress = rep ? (rep.outcomes || []).filter(o => o.status === 'regression') : null;
  addItem('game.perf_regress_ready', 'game', 'game: 性能回归 harness/阈值/最近报告',
    (regress && regress.length === 0) ? 'PASS' : (rep ? 'FAIL' : 'WARN'),
    { count: `${t.metrics.length} metrics`, evidence: rep ? `regressions=${regress.length}` : 'thresholds 存在；无最近 perf_regress.json（需下游 job 产出）' });
}

// 7) game.bench_results_3runs —— 每个 thresholds.source 指向的 results 文件存在且三跑/注明口径
function checkGameBenchArtifacts() {
  const t = JSON.parse(readFileSync(resolve(GAME_ROOT, 'docs/benchmarks/thresholds.json'), 'utf8'));
  const missing = [...new Set(t.metrics.map(m => (m.source || '').split(/[\s(]/)[0]))]
    .filter(src => src && !existsSync(resolve(GAME_ROOT, src)));
  addItem('game.bench_results_3runs', 'game', 'game: 基准 results 产物与阈值来源一致性',
    missing.length ? 'WARN' : 'PASS', { count: `${t.metrics.length} metrics`,
    evidence: missing.length ? `缺来源: ${missing.join(', ')}` : '全部来源存在' });
}

// 8) game.golden_pinned —— worldgen 金值测试存在且 64-hex 字面量 ≥3（P1-E4 复检）
function checkGameGoldenPinned() {
  const testFile = resolve(GAME_ROOT, 'crates/wb_world/tests/gen_golden.rs');
  const ok = existsSync(testFile) && (readFileSync(testFile, 'utf8').match(/[0-9a-f]{64}/g) || []).length >= 3;
  addItem('game.golden_pinned', 'game', 'game: worldgen 金值钉值测试', ok ? 'PASS' : 'FAIL',
    { evidence: ok ? 'gen_golden.rs 含 ≥3 个 64-hex 金值' : '缺 wb_world/tests/gen_golden.rs（gen 金值仅 results/*.txt）' });
}

// 9) 策略改动：必需项 SKIP 升级 FAIL；--fast 显式标记
// 在 main() 汇总处：
//   const REQUIRED = new Set(['notes.agents.tree','notes.agents.format','audit.blueprint',
//     'game.cargo_fmt','game.cargo_clippy','game.cargo_test','game.deps_gate','game.ci_status']);
//   const badSkip = items.filter(it => it.status === 'SKIP' && REQUIRED.has(it.id));
//   for (const it of badSkip) it.status = 'FAIL';
//   const gate = totals.fail === 0 ? (opts.fast ? 'PASS_WITH_SKIP' : 'PASS') : 'FAIL';
//   process.exit(totals.fail > 0 ? 1 : (opts.fast ? 2 : 0));
```

> 落地顺序建议：先做 1–4（把 CI 与本地门禁接起来，立即产生约束），再做 5–8（CI 状态、perf、金值），最后做 9（策略收紧）。`game.cargo_test` 可设 `timeout: 300000`（当前 52 s wall，含增量编译；冷启动 1.5 min 内可接受），`game.cargo_clippy` 可设 `timeout: 240000`。

### 7.3 复检动作清单（下轮巡检核验）

- [ ] GitHub Actions `new-worldbox-game` main 最新 run 为 success（含 `dependency-gate`）；给出 run id/时间。
- [ ] `game_merge_runbook.md` §2/§5/§9 与 `merge-*.md` 报告新增 deps/unsafe/CI/bench 字段（抽查 ≥2 份）。
- [ ] `crates/wb_headless` 出现 `RealDriver` 与 `replay`/`validate-content`（或明确登记为延期并写入 TESTING.md）；`tests/e2e_pipeline.rs` 存在并绿。
- [ ] `feat/i6-perf-regress` 已合 main；`thresholds.json` 32 项有最近报告且无 regression；CI 有 perf job（阻断或 nightly）。
- [ ] `wb_world/tests/gen_golden.rs` 钉住 ≥3 个 `content_hash`；wb_save 真实 sim 续跑测试存在；CI 有 windows 矩阵或 L2 报告。
- [ ] `verify_all.mjs` 新增 `game.*` 检查（≥6 项）、必需项 SKIP 记 FAIL；`node workspace/scripts/verify_all.mjs --no-write --json` 输出 gate PASS 且 SKIP=0；WARN ≤ 基线（4）。
- [ ] 指标复核：测试数 ≥ 1276（6164961 基线）且 failed=0；ignored 全部在 bench/GPU 白名单；unsafe=0、dbg=0、FIXME=0；`#[allow]` 无 reason 数=0；`examples/bench.exe` 冲突告警消失；`t22` 慢测已处理。
- [ ] `docs/TESTING.md` 与 `ci.yml`/`wb_headless --help` 命令一致（无「文档有、CLI 无」或反之）。

---

## 附：本次巡检执行的只读命令与关键输出摘要

| 命令 | 输出摘要 |
|---|---|
| `git -C game log --oneline -20` / `git worktree list` | main `ec15ce0`→`6164961`（巡检期间持续合并）；`i6-perf-regress` worktree 在 `943909c` |
| `cargo fmt --all -- --check`（a74f142 快照） | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0，0 warning（仅 examples/bench.exe 冲突告警） |
| `cargo test --workspace --locked --no-fail-fast` | 1048 passed / 0 failed / 3 ignored，real 51.9 s（5bc164b 快照为 988 passed / 3 ignored） |
| `cargo test --workspace --locked -- --list` | 1051 tests（31 个 test bin + 13 doctest crate） |
| 逐测试计时（`wb_world` gen 36 条） | `t22_invariants_ten_seeds` 8.66–11.74 s；其余 <3.6 s |
| `bash <ci.yml deps 脚本>`（a74f142） | `FAIL: wb_net 依赖树命中禁止项 …`、`FAIL: wb_narrative 依赖树命中禁止项 …`、`依赖门禁失败` |
| GitHub API `actions/runs`（new-worldbox-game） | 21 runs：7 success，13 failure，1 in_progress；失败均为 `dependency-gate` |
| GitHub API `actions/runs/<id>/jobs`（5bc164b/a74f142/d422a0c） | `rustfmt/clippy/test/nextest-optional` 全 success；`dependency-gate` failure；`1736fc8` 日志 `FAIL: wb_net/wb_narrative …`；其后日志 `no matching package named blake3 found` |
| `node workspace/scripts/verify_all.mjs --no-write --json` | #1 13:22:38Z：28 项 21 PASS/2 FAIL/5 WARN gate FAIL；#2 13:55:35Z：24 PASS/0 FAIL/4 WARN gate PASS |
| `grep -ic game workspace/scripts/verify_all.mjs` | 0 |
| `grep -rn 'EV-P[0-9]+' game docs` vs `evidence-ledger.md` | 39 处 / 14 编号，全部在台账内（0 缺失） |
| 脚本扫描（扫描 `game-worktrees/patrol-e` 的 a74f142） | prod 82,338 行；测试 43,368 行；unsafe 0；allow 24（16 无 reason）；unwrap 28/expect 14/panic 1；TODO 71；FIXME/HACK 0；dbg 0 |

> 报告完。巡检人：`patrol-e-tests-gates-r1`（独立只读巡检子进程）。配套摘要见 `synthesis/qa/patrol-e-tests-gates-r1-SUMMARY.md`。

---

## 修复复核（2026-12-17，`fix-patrol-e-ci`）

> 分支 `fix/patrol-e-ci`（game worktree `E:/新worldbox项目调查/game-worktrees/fix-patrol-e-ci`），commit `4527786`（基线 main `f888a23`）；未 push / 未合并。详细报告见 game 仓 `docs/PATROL_E_CI_FIX_REPORT.md`。

- **P0-E1 已修（待在线验证）**：
  - 根因 1 禁止边误伤：`wb_net`/`wb_narrative` 允许直接依赖 `wb_save`（CRATE-11/12），`wb_save` 合法依赖 `wb_world`（CRATE-10）→ 传递闭包 forbid 不再禁止 `wb_world`/`wb_data`（与 `check_layering.mjs` 的 `FORBIDDEN_TRANSITIVE` 口径一致）；其余禁止项保留传递闭包检查，直接越界由直接白名单逐 crate 拦截。
  - 根因 2 offline 缺 fetch：`cargo tree --locked` 去掉 `--offline`；`deps` job 补 `Swatinem/rust-cache@v2`；门禁脚本化为 `scripts/check_deps_gate.sh`（2 次 cargo 调用重建依赖图；全新空 `CARGO_HOME` 冷跑 13.6 s、热跑约 4.1 s）与 `scripts/check_unsafe_scan.sh`。
  - 本地验证：旧脚本复现 `FAIL: wb_net/wb_narrative 依赖树命中禁止项`（exit 1）与空 `CARGO_HOME` `no matching package named blake3 found`（exit 101）；新脚本在全新空 `CARGO_HOME` 通过（exit 0）；合成负例（直接/闭包越界、未授予包、`wb_script`）均正确 FAIL；`.github/workflows/ci.yml` YAML 解析通过（本机无 actionlint）。`cargo fmt --all -- --check` exit 0；`cargo clippy --workspace --all-targets --locked -- -D warnings` 0 warning；`cargo test --workspace --locked --no-fail-fast` **1374 passed / 0 failed / 9 ignored**；ignored 套件 `cargo test -p wb_world --locked -- --ignored` 全部通过。
  - 仍待在线：push/PR 后主进程确认 GitHub Actions `dependency-gate`（全新 runner + 缓存）与 `nightly-ignored`（`workflow_dispatch`/schedule）为 success。
- **顺带修复**：
  - P1-E1：`docs/TESTING.md` 升至 v1.2（修正“零第三方”表述、§5.3 命令标 `[现行]/[规划]`、新增 §7.1 现行门禁实况）；`docs/ARCHITECTURE.md`/`docs/DEV_STANDARDS.md` 依赖门禁节同步。
  - P1-E4（部分）：新增 `crates/wb_world/tests/gen_golden.rs`，钉住 3 组 `content_hash`/`world_hash_draft`/首尾 step hash（512/135、1024/3271 默认；2048/8191 ignored）。
  - P1-E3（部分）：提供 `scripts/check_deps_gate.sh` + `scripts/check_unsafe_scan.sh` 本地/合并门禁脚本（未改 docs 仓 runbook/模板、未改 `verify_all.mjs`/`check_layering.mjs`；建议 merge runner 在 runbook §5 追加这两条命令与 CI 最新 run 检查）。
  - P2-E2：`t22` 拆为 10 个 512²/1024² 快种子 + `t22b_invariants_2048_seed`（`#[ignore]`，由 `nightly-ignored` 跑）。
  - P2-E3：当前 main 上 25 处无 reason 的 `#[allow]` 全部补 `// reason:`（全仓 33 处均带 reason）。
  - P2-E5：`wb_sim`/`wb_narrative` 的 `examples/bench.rs` 改名 `bench_sim.rs`/`bench_narrative.rs`（同步报告命令；`output filename collision` 告警消失）。
  - P2-E8（部分）：ci.yml 新增 `workflow_dispatch`/`schedule`/`concurrency` + `nightly-ignored` job。
- **未处理 / 留给其他任务**：P0-E2（在飞 `i6-realdriver`/`i6-pipeline-roundtrip` 等）、P0-E3（`gate-tooling-arch`/docs 仓）、P1-E2（perf harness 未合并）、P1-E4 其余（跨平台 L2、真实 sim 续跑、金样流程）、P2-E1/E4/E6/E7/E9。
