# D 线（稳定性与健壮性）第二轮严格巡检报告 — `patrol-d-stability-r2`

> 任务：`patrol-d-stability-r2`（常设巡检 D 线第二轮：稳定性与健壮性）。**只读**：未修改游戏仓任何文件、未 commit、未 push；仅新增本报告、`-SUMMARY.md` 并追加 `INBOX.md` 一条。
> 巡检对象：游戏仓 `E:/新worldbox项目调查/game`（main）。
> 巡检时间：2026-12-17 23:30 – 2026-12-18 00:45（本地）。工具：Rust 1.100.1 / cargo 1.100.1（`CARGO_TARGET_DIR='E:\rust\target-patrol-d2'`）；自写只读扫描器（沿用 r1 `scan.py` 去注释/字符串/`#[cfg(test)]`，另将 `*_tests.rs`/`*_bench.rs`/Cargo `[[bin]]` 基准目标计入测试侧）；仓库外探针 crate `E:/rust/patrol-d-tools-r2/probe`（只依赖路径 crate，输出仅写 `E:/rust/patrol-d-tools-r2/`）；用例目录 `E:/rust/patrol-d-tools-r2/cases/`。
> 交付：`synthesis/qa/patrol-d-stability-r2.md`（本文件）+ `patrol-d-stability-r2-SUMMARY.md` + INBOX 追加。

## 0. 结论摘要

**快照说明（重要）**：巡检期间 main 处于极高频合并/重置窗口，HEAD 连续变化：
`53b5d43`（23:23）→ 瞬时合入 V0-05 `4a61c4c` 后 **reset** 回 `53b5d43` → `1f5be7e`（23:39，fix/patrol-e-ci）→ `96a9a4a`（23:48，合 `feat/i6-powers-handlers`，**编译红**）→ **reset** 回 `1f5be7e` → `b0eeaf6`（合 V0-01 wb_api contracts）→ **`9a12f0e`**（合 fix/m14-hash-patrol-c，M-14 哈希单源 + patrol-C 修复，**本报告最终静态/门禁快照**）。
- 本报告静态计数、行号与门禁均以 **`9a12f0e`** 为准（在仓库外临时 worktree 干净检出运行，已清理）；另在 `b0eeaf6` 与 `1f5be7e` 各跑过一轮测试作对照。
- 观察结束时 main 工作树 **不干净**：11 个已修改未提交文件（`full_stack.rs`、`progress_tests.rs`、`seed_share/tests.rs`、`gen_golden.rs` + `results/gen_spinup_run*.txt`、`results/seedshare_*.txt`），内容为 M-14 哈希变更后的金值重录与基准产物刷新（非本巡检产生）。

| 维度 | 结论 | 关键数字 |
|---|---|---|
| 首轮 P0×2 / P1×7 | **全部已修且回归测试在位** | D-01/D-02 + D-03…D-09 逐项 grep+实测确认（§1） |
| 首轮 P2×11 | 4 项已修（D-10/D-12/D-13/D-20）；其余部分/仍在 | D-14/D-15/D-16/D-17/D-18/D-19 未闭环，D-11 仍缺容器级 fuzz（§1、§5.4） |
| 生产 panic 面（`9a12f0e`，剔除测试/基准/`cfg(test)`） | 显著收敛 | `unwrap()` **0**（r1 为 2）；`expect(` **4**（r1 为 8 真实）；`panic!` **2**（+1 新增，已文档化）；`unreachable!` **5**（+3 新增，均为不变量）；`todo!/unimplemented!` **0**；`unsafe` 词元 **0**；`HashMap/HashSet` 仅 `wb_render::atlas` 6+2（仅查找/成员判定，不进迭代序） |
| 门禁（`9a12f0e` 干净检出） | fmt/clippy/check PASS；**test 红** | `cargo fmt` exit 0；`clippy --all-targets -D warnings` exit 0；`cargo check --all-targets` exit 0；`cargo test --workspace` **58 suites / 1,741 passed / 5 failed / 12 ignored**；5 失败均为 M-14 哈希变更后的金值漂移，应用 main 工作树未提交的 11 文件补丁后 5/5 转绿（临时 worktree 实测） |
| 门禁（`b0eeaf6` 干净检出） | 全绿 | 58 suites / 1,725 passed / 0 failed / 12 ignored |
| 新发现 | **P0 = 3，P1 = 4，P2 = 8** | 见 §5：D-21…D-34 |
| 压测/非法输入 | 无 panic/栈溢出（r1 的 D-01 已闭环）；发现 2 类 hang/abort 与 2 类 O(n²) | §3：单字节变异 105 B 存档载荷 → 36 GB 分配 abort（exit 127）；`target_tick=1e9` → 超时挂起；1 MiB 场景字符串 → 28.5–30.8 s；512 KB JSON 字符串 → 13.2 s |
| 新合入模块正面 | 总体良好 | wb_net / timeline / SeedShare v2 / wx / session / powers / mod / atlas / gen-progress 均有显式上限、确定性纪律与成规模测试；容器存档 27,812 截断 + 27,812 单字节变异 0 panic |

**Top 5（按优先级）**：
1. **D-21（P0）** main `9a12f0e` 测试红（5 项金值失败）；修复补丁已在工作树但**未提交** → 立即提交并重跑全量门禁；同时固化「合并后、推送前 fmt+clippy+test 必过」。
2. **D-22（P0）** `SimConfig::validate` 缺上界 → 1 字节变异 `think_period` 即触发 36 GB 分配 **abort**（`SimSession::new`/`restore_from_bytes`）→ 给 `think_period`/`budget_units`/`ai_budget_units` 加上界并回归。
3. **D-24（P1）** `SimSession::restore_from_bytes` 对 `target_tick` 无上界，畸形/恶意载荷重放至 `u64::MAX` 即**挂死**（实测 1e9 tick 超时；~2,087 tick/s）→ 上界 + 与存档 meta tick 对齐校验。
4. **D-25/D-26（P1）** `wb_headless` 场景词法器与 `wb_narrative` JSON 解析器**字符串 O(n²)**（1 MiB→约 30 s；16 MiB 上限下约 2 h；`wb_scenario_check` 无输入上限）→ 改为一次 UTF-8 校验 + 有界解码。
5. **D-27（P1，分支）** `wb_sim::powers::shape_cells` Drag 矩形对 `to` 不裁剪 → 65535² 迭代挂起（随 `feat/i6-powers-handlers` 重合入 main 生效）→ 先校验/裁剪 `to` 到世界边界。

---

## 1. 首轮问题现状复核（P0×2 / P1×7 / P2×11）

> 复核方法：`git grep` / 源码逐项核对 `9a12f0e` + 回归测试名检索 + 实测（`wb_headless`/`wb_scenario_check` 二进制在 `1f5be7e` 构建，与 `9a12f0e` 在相关模块一致）。

| 编号 | r1 级 | 现状 | 证据（`9a12f0e`） | 回归/实测 |
|---|---|---|---|---|
| **D-01** 解析器深嵌套栈溢出 | P0 | **已修** | `scenario_file.rs` `MAX_NESTING_DEPTH=64`（7 处引用）+ `Parser.depth`；`json.rs:269` `MAX_JSON_DEPTH=64`、`:297` 超限返回 Err | 实测 `deep_2000.ron`/`deep_20000.ron`/`deep_obj_5000.ron`/`deep_json.json` 均 **exit 1** + `nesting too deep: exceeds maximum depth 64`，无栈溢出；单测在 `json.rs:608-626`、`scenario_file.rs` |
| **D-02** pair_cache 跨锁 TOCTOU | P0 | **已修** | `wb_data/src/index.rs:1270-1290` 单次持锁 `get().cloned()`/回填，不再 `map[&key]` 索引；锁中毒 `PoisonError::into_inner` | `t0_pair_cache_concurrent_match_and_clear_never_panics`（8 线程×10k + 并发 clear）存在 |
| **D-03** read_dir 静默吞 IO/UTF-8 | P1 | **已修** | `load.rs:330-331` `SourceSet.io_errors`；`E-IO` 诊断码；`read_bounded_text` 记录 stat/大小/UTF-8/读取错误 | `t0_read_dir_surfaces_io_and_utf8_errors_as_diagnostics` |
| **D-04** 墙钟污染 TickStats 等值 | P1 | **已修** | `queue.rs:338` 手写 `PartialEq`；`:706-708` 仅 `respect_wall_budget` 为真才 `Instant::now()` | `t0_tick_stats_equality_ignores_wall_clock_telemetry` |
| **D-05** 构造器无尺寸上限 | P1 | **已修** | `wb_world/src/grid.rs:146` `MAX_WORLD_EDGE=4096`，`chunk_counts` 拒绝；`EcoLayer::new`/`ElemLayer::new` 同限；`wb_path` `MAX_FLOW_REGION_CELLS=65_536`、`FlowBuilder` 返回 `Result` | `t0_flow_region_size_is_bounded` + grid/eco/elem 边界断言 |
| **D-06** 非法 elem kind debug/release 分叉 | P1 | **已修** | `elem/layer.rs:326/349` 统一 `Err(WorldError::InvalidElemKind(kind))` | `elem/tests.rs:1240-1244`（`ELEM_KIND_COUNT` 与 200） |
| **D-07** wb_narrative 缺 release overflow-checks | P1 | **已修** | 根 `Cargo.toml` `[profile.release.package.*]` 8/8 核心 crate 均 `overflow-checks = true`（含 wb_narrative） | 配置核查 8/8 |
| **D-08** read_ron_dir 无界/符号链接环 | P1 | **已修** | `load.rs:378-384` `MAX_CONTENT_DIR_DEPTH=8`/`MAX_CONTENT_FILES=4096`/`MAX_CONTENT_FILE_BYTES=8 MiB`；`:395` `symlink_metadata` 不跟随符号链接 | `t0_read_ron_dir_bounds_depth_and_file_size` |
| **D-09** `--threads`/`--batch` 无上界 | P1 | **已修** | `cli.rs:211/214` `MAX_THREADS=256`/`MAX_BATCH=1024`；超限 exit 1 | 实测 `--threads 4294967295`、`--batch 4294967295`、`0` 均 exit 1；`cli_threads_and_batch_are_bounded` |
| **D-10** 18A 先分配后验长度 | P2 | **已修** | `terrain.rs:344` 分配前 `min_bytes > rd.remaining()` 直接 `Truncated` | 代码核查（补丁在 `01bcad4` 前已合） |
| **D-11** 容器/解码器 fuzz 式测试缺口 | P2 | **仍在（部分缓解）** | 仍只有 `terrain.rs:955` 18A fuzz 测试；容器/实体/事件/18B/18D/回放/迁移无 fuzz 式变异测试。新模块补充了定向测试：`wb_net` `wire_codec.rs:671/711`（逐截断 + 随机垃圾/翻位不 panic）、SeedShare `tests.rs:1353` `t18_fuzz_like_inputs_never_panic`、session `corrupt_or_empty_payload_is_rejected`、`full_stack.rs:1172` 单字节损坏拒绝 | 本巡检探针：27,812 B 容器存档逐长度截断 27,812/27,812 拒绝、逐字节单翻转 27,812/27,812 拒绝、**0 panic**（见 §3） |
| **D-12** ron 递归上限未显式固定 | P2 | **已修** | `load.rs:81/91` `MAX_RON_RECURSION=64` + `.with_recursion_limit(64)` | `t0_ron_options_reject_deep_nesting_with_diagnostic` |
| **D-13** wb_save/wb_core 双份 BLAKE3 | P2 | **已修** | `wb_save/src/blake3.rs` 缩为 93 行委托 `wb_core::blake3`；`wb_data/src/hash.rs` 已委托 `wb_core::hash::hash_bytes` 并移除第三方 `blake3` 依赖（`9a12f0e`，M-14 闭环） | `blake3.rs:85` `delegates_to_wb_core_blake3` |
| **D-14** `#[allow]` 缺 reason / 无 clippy.toml | P2 | **部分/回退** | `9a12f0e` 共 47 处 `#[allow]`，其中 **22 处缺 `// reason:`**（含新模块：`wb_api/sim.rs:200`、`wb_headless/gen_progress.rs:368`、`wb_net/wire.rs:222`、`wb_render/atlas/palette.rs:111`、`wb_sim/session/host.rs:1211`、`wb_sim/wx/{hazard.rs:651,weather.rs:349,1630}`、`wb_sim/poli/mod.rs:158/374/543/564/910`；旧项 `wb_render/tiles.rs:591`、`wb_sim/freq.rs:317`、`wb_world/elem/step.rs:298/379/674/706/744`、`table.rs:1326`、`gen/bench.rs:508`）；仍无 `clippy.toml`/`disallowed_methods` | 脚本统计 |
| **D-15** Rect::contains 溢出 / Cell::at 截断 / bilinear_i16 | P2 | **部分** | `Rect::contains` 已改减法比较（`types.rs:170-172`）+ 测试；**`Cell::at` 仍 `x as u16`/`y as u16` 静默截断**（`types.rs:72-78`）；**`bilinear_i16` 仍 `(l - 1)` 下溢且不校验 `grid.len() >= l*l`**（`wb_world/src/gen/noise.rs:57-67`） | 代码核查 |
| **D-16** 场景文件大小上限 / AiState::new panic | P2 | **部分（且发现新缺口）** | `cli.rs:751` `MAX_INPUT_BYTES=16 MiB` + `cli_oversized_scenario_file_is_rejected`；`AiState::new` panic 仍为已文档化（`ai/step.rs:331`）。**新问题**：`SimConfig::validate` 未给 `think_period`/`budget_units`/`ai_budget_units` 上界，可致 36 GB 分配 abort（D-22） | §3 探针 |
| **D-17** `let _ =` 静默丢错 | P2 | **仍在** | `wb_world/src/elem/step.rs` 18 处 `let _ =`；`wb_app/src/main.rs:216/218` `create_dir_all`/`remove_file` 仍忽略失败 | 代码核查 |
| **D-18** fixture/generator 编入生产库 / 死代码 | P2 | **部分** | `wb_save/src/lib.rs:80 pub mod fixture`、`wb_data/src/lib.rs:64 pub mod generator` 仍在生产；fixture 生产 expect 已清除（剩余在 `cfg(test)` 内）；`wb_headless/src/report.rs:1519 unix_millis_now` 仍无调用者 | 扫描 + 代码核查 |
| **D-19** CI 不编译 `wb_app --features bevy_view` | P2 | **仍在** | `.github/workflows/ci.yml` 无 `bevy_view` 检查；改进：新增 `scripts/check_deps_gate.sh`、`scripts/check_unsafe_scan.sh` 并接入 CI，且 CI 增加 `--ignored` 重活步骤 | 配置核查 |
| **D-20** serialize_ron expect / Q12 unwrap / 不变量注释 | P2 | **已修**（patrol-C r2，`9a12f0e`） | `generator.rs:165` `serialize_ron` 改返回 `Result<String, String>`；`index.rs:1393` 改 `Q12(2458)` 常量；`flow.rs:412` 去 `unwrap`（`let Some(i) = ... else` 跳过）；`queue.rs:737` 去 `expect`（`let ... else`）；`wb_narrative` 解析器方法改名 `expect_byte` 消除误报 | 扫描：生产 `unwrap` **0**、`expect` 4（均为不变量） |

**首轮修复确认结论**：P0×2 与 P1×7 **全部已修且带回归测试**，无回退；实测复核（§3）确认 D-01/D-09 等边界有效。P2 已修 4 项（D-10/D-12/D-13/D-20），其余 7 项为「部分/仍在」，其中 D-11、D-15、D-18、D-19 建议排入下一修复批次。

---

## 2. 新合入 / 新代码稳定性审查

### 2.1 扫描口径与总览

- 规模（`9a12f0e`，扫描器口径）：`crates/` 共 230,225 行（生产约 170,854、测试约 59,371，含少量 `*_tests.rs`/`*_bench.rs` 误入生产计数，已在下文 panic 面剔除）；13 crate；无 `unsafe` 词元、无 `todo!/unimplemented!`、生产 `thread::spawn` 0、`rand` 0。
- 生产 panic 面（剔除 `tests/`、`benches/`、`examples/`、`tests.rs`、`bench.rs`、`progress_tests.rs`、`seedshare_bench.rs` 与 `#[cfg(test)]` 块）：
  - `unwrap()`：**0**（r1：2）。
  - `expect(`：**4** — `wb_render/atlas/palette.rs:745`（内置 ramp 常量，带 `// invariant:` + 测试）、`wb_sim/ai/rules.rs:2010`（内置 RULES，带 `// invariant:`）、`wb_sim/econ/state.rs:77`（内置 FREQ_TABLE，`# Panics` 文档化）、`wb_world/gen/seed_share/pairs.rs:243`（**新**，静态字段路径构造 JSON 的 `last_mut()`；同文件 `:239/:245` 另有 2 处 `unreachable!`）。
  - `panic!`：**2** — `wb_sim/ai/step.rs:331`（旧，`AiState::new` 已文档化）与 `wb_world/gen/seed_share/mod.rs:165`（**新**：`SeedShareV2::from_params` 的 `unwrap_or_else(|e| panic!(...))`，`# Panics` 已文档化且提供 `try_from_params`/`encode_checked`/`to_json_checked` 受检入口）。
  - `unreachable!`：**5** — `wb_mod/overlay.rs:1772`（**新**，`PatchOp::When` 由 `apply_inner` 前置处理，已核实 `:1367/:1433` 守卫）、`wb_world/eco.rs:398` 与 `elem/layer.rs:238`（旧，`ensure_block` 不变量）、`seed_share/pairs.rs:239/245`（**新**）。
  - 相对 r1 基线（生产 2 unwrap / 8 expect / 1 panic / 2 unreachable）：**unwrap −2；expect +7→但 patrol-C r2 后净为 4（新增项：wb_mod 5 处、wb_render 1 处、wb_world seed_share 1 处；旧 wb_core/wb_data/wb_sim/wb_save 等经修复后减少）**；panic +1（新，已文档化）；unreachable +3（新，均不变量）。**D42「新增 unwrap/expect/panic=0」红线口径**：本批新合入代码确实引入了 1 个新生产 `panic!`（文档化 + 受检替代入口）、若干不变量 `expect!`/`unreachable!`（wb_mod、seed_share pairs、atlas palette）；建议在 `HARDENING_BACKLOG`/ledger 逐条登记并补 `// invariant:`，或将 `SeedShareV2::from_params` 的 panic 改为内部调用点显式 `expect`/文档化辅助（见 D-29）。
- 资源上限/DoS 面：新模块普遍显式设限（详见 2.2–2.9），但发现 3 个「上限缺口」：`SimConfig::validate`（D-22）、`restore_from_bytes` 的 `target_tick`（D-24）、`decode_state_payload` 的 `with_capacity`（D-28）；以及 2 个 O(n²) 解析路径（D-25/D-26）。
- 确定性：生产 `HashMap/HashSet` 仅 `wb_render::atlas`（6+2，见 2.9，无迭代序泄漏）；`std_time` 仅 `wb_headless`（报告/遥测）、`wb_path::queue`（守卫模式遥测）、`wb_world::gen::progress`（预算调度）；`Arc/Mutex/RwLock` 仅在 `wb_sim::session`（锁顺序核查无嵌套，见 2.3）；`AtomicU64` 仅 `wb_world::grid` 实例号（文档声明不入哈希，核实仅用于增量哈希缓存绑定）。
- 模糊/边界测试：新增 `wb_net` 逐截断/随机垃圾不 panic、SeedShare `t18_fuzz_like_inputs_never_panic`、session 损坏载荷拒绝、`full_stack` 单字节损坏拒绝、`gen_golden`/`progress_tests` 分步与一次性逐字节一致；容器级 fuzz 式测试仍缺（D-11）。

### 2.2 `wb_headless` 新模块（main 已合：real_driver / scenario_runner / gen_progress / sim_save / wb_scenario_check）

- `real_driver.rs`（main 版 467 行，0 生产 unwrap/expect）：`SimParams` → `SimConfig` 时 `persons.min(4096)`；`map_power_command` 把 `x/y` 夹到 `u16::MAX`、`radius.min(MAX_POWER_RADIUS=32)`、`strength.min(1000)`；`parse_style` 未知回退；`real_driver_from_config` 走 `SimSession::new` 返回 `Result`，非法配置报错不 panic（有单测 `real_driver_invalid_config_reports_error_without_panic`）。**注意**：`feat/i6-realdriver` 分支上更长的 `real_driver.rs` 有 3 处生产 `.expect()`（`:312` `Scheduler::from_builtin`、`:625` `WorldMap::new(64,64)`、`:668`），合并前需复核（D-32）。
- `scenario_runner.rs`（1,204 行）：`validate_scenario_file` 校验命令 `path` 参数不得含 `..` 且过 `validate_safe_path`；`run_scenario_check` 对未满足依赖的断言诚实记 `pending`；`--out` 写出经 `execute_scenario` 内部 `validate_safe_path`（实测 `--out ../out2` 被拒为 RUNTIME-ERROR，未越界写文件）。
- `gen_progress.rs`（780 行）：`--size` 交给 `GenParams::validate`（实测 `100/4096/65536` 均 exit 1）；`--preview` 夹取 `1..=1024`（`--preview 0x10` 拒绝；`999x999` 接受并夹到上限，内存 ≤ 1024²×4 ≈ 4 MiB）；`--out/--preview-out` 过 `validate_safe_path`（`../x` 拒绝）；`--budget-ms 4294967295` 被接受但仅影响分块粒度（单次块最多 1024 次循环上限、`step_chunk` 至少推进一个阶段）；`--json` 报告含 `max_chunk_ms/total_ms/finish_ms` 等墙钟遥测（不进哈希，属报告元数据）。`--no-verify` 关闭对照；实测 64² 生成 17 步 `chunks=16`、`progress_bps=10000`、`preview-out` 写出 16×16×4=1024 B。
- `sim_save.rs`（167 行）：`load_session_bytes` 先 `SaveReader::open` 容器校验再取段 16；`load_session_file` 用 `std::fs::read` **无文件大小预检**（D-28 附项）；`verify_session_bytes`/`inspect_session_bytes` 正常。
- `bin/wb_scenario_check.rs`（112 行）：`std::fs::read_to_string(f)` **无 16 MiB 上限**（与 `wb_headless::read_text` 不一致，D-25/D-33）；`--out` 未预校验（底层仍拒 `..`）；`v0_slice.ron` 干跑 5 passed / 0 failed / 14 pending，exit 0；`first-minute.ron --strict` 6 passed / 7 pending，exit 2（诚实策略，符合设计）。

### 2.3 `wb_sim::session`（组合根 / V0-02 + V0-05 注入 + V0-01 适配）

- 规模约 4,300 行（host 1,200 / save 492 / systems 447 / tick 362 / view_source 182 + mod）；生产 0 unwrap/expect/panic。
- **锁**：`Arc<RwLock<WorldMap>>` + `Mutex<Vec<PowerOp>>` + `Mutex<ViewState>`；全部 `unwrap_or_else(|e| e.into_inner())` 恢复中毒锁；`step` 持 world 写锁完成整 tick 后释放，再锁 `view_state` 发布 FrameDelta；`apply_power` 先 `with_world`（读锁）释放后再锁 `pending_powers`；`run_command_phase` 在 world 写锁内短暂 `lock().take()` 取 pending——两侧均无「持 A 等 B」嵌套，未发现死锁面。
- **配置校验**（`host.rs:145-166`）：`size ∈ 64..=2048` 且 32 倍数、`persons ≤ 4096`、`settlements 1..=8`、`budget_units/ai_budget_units/think_period ≥ 1`——**均缺上界**（`think_period` 1.5e9 → 36 GB 分配 abort，见 §3 与 D-22）；`restore_from_bytes` 的 `target_tick` 无上界（D-24）。
- **状态载荷（WSIM v1）**：`save_bytes`/`decode_state_payload` 严格版本/尾随字节校验，长度上限 `log_len ≤ 4,000,000`、`pending_len ≤ 1,000,000`、`powers_len ≤ 1,000,000`；但 `Vec::with_capacity(log_len)` 先于剩余字节检查（D-28，97 B → 384 MB 虚拟分配）。`restore_from_bytes` 重放日志后校验 `expected_world_hash`（探针：截断 105/105 拒绝、非 `target_tick` 字段单字节变异全部拒绝无 panic）。
- **V0-05 bootstrap**：`bootstrap.rs` 目前**不在 main**（曾随瞬时合并 `4a61c4c` 出现后被 reset；分支 `ba5eaa0` 已把库路径墙钟计时清零，`BootstrapTimings` 恒 0，消除等值比较风险）。
- **与 powers 的接口**：`b0eeaf6` 把 `PowerHost::apply_power` 放在 `wb_sim::session::host`，`impl PowerHandler for SimSession` 仍按旧 `wb_api::power` 形状（`Resolution` 单元值、2 字段 `PowerPreview`）；一旦 `feat/i6-powers-handlers` 重合入会再次编译失败（D-23）。

### 2.4 `wb_sim::powers`（分支 `feat/i6-powers-handlers`，`3f8fc36`；未在 `9a12f0e` main）

- 约 6,400 行（含 1,647 行测试）；生产 0 unwrap/expect/panic/unreachable、0 浮点、0 HashMap、0 Instant；`MAX_HAZARDS=32`、`MAX_WEATHER_CELLS=24`、`MAX_UNDO_DEPTH=64`、`normalized_radius` 校验 `> max_radius → InvalidParams`、`limit_check` 限额、`shape_cells` 输出行主序去重。
- **D-27（P1）**：`shape.rs:102-111` Drag 矩形分支 `for y in y0..=y1 { for x in x0..=x1 }`，`to` 来自 `PowerOp.aim` 未校验/未裁剪；handlers 只 `check_center` 校验 `center`，`resolve_op` 的 `gate_check` 也不校验 `aim`。`center=(0,0), radius=1, aim=Drag{to:(65535,65535)}` 会做 65,536² ≈ 4.29e9 次迭代（`push` 虽过滤越界，但循环本身不裁剪）→ CPU 挂起。对比：`wb_sim::session::host::resolve_power_op` 已校验 Drag `to` 越界（`Refused OutOfBounds`），powers runtime 应复用同一校验；另 `bresenham` 线形最坏 65,536 步可接受。
- 该模块合并还改动了 `wb_api::power`（`PowerHandler: Send + Sync`、`apply(&self, &mut dyn PowerHost, ...)`、`Resolution`/`PowerEffects`/`PowerPreview` 字段扩展），与 arch-sim 的 `SimSession` 适配冲突——这正是 `96a9a4a` 编译红的原因（D-23）。

### 2.5 `wb_net`（9,398 生产行，已合 `b574f0c`）

- 生产 0 unwrap/expect/panic；无浮点/无墙钟（`now: Tick` 由调用方注入）/无 HashMap（25 处 BTreeMap）；`wire.rs` 上限齐全：`MAX_NET_MSG_BYTES=256 KiB`（encode/decode 双侧）、`MAX_COMMANDS_PER_BATCH=4096`（解码先校验 count 再预留）、`MAX_CMD_PAYLOAD_BYTES=4096`、`MAX_REJECT_LIST=1024`；`order.rs` `MAX_COMMIT_DELAY=64`、`ClientSeqWindow` 滑窗去重；`reliable.rs` `MAX_RETRIES_LIMIT=64`；`wbd.rs` `WBD_MAX_BYTES=256 KiB/COMMANDS=256/RING=64`；`HostPeer::step` 丢弃未注册来源/主机自身来源帧（防冒用/放大），`scratch_intents` 每步清空；`commit_tick = host_tick + D ≤ 64` 限制在途桶深度。
- 测试：`wire_codec.rs` 10 个（含 `every_truncated_prefix_of_valid_messages_is_rejected`、`random_garbage_and_bit_flips_never_panic`、`wbd_report_rejects_corruption_and_limits`）、`lockstep_sim.rs` 大规模确定性回放；合计约 99 测试通过。正面评价：新模块中边界/恶意帧测试最完整。
- 备注：D43 将 wb_net 列为 CUT，但代码已合 main 且质量良好，稳定性上无新增 P0/P1。

### 2.6 `wb_save::timeline`、SeedShare v2、段 16 / 16C

- `timeline`（约 2,100 生产行 + 约 1,500 测试行）：生产 0 unwrap/expect/panic；`KeyframeIndex` 拒绝非升序/重复 tick/blob 越界；`EventIndex` 因果链 `MAX_CAUSAL_DEPTH=256` + 环保护；`BranchMeta` 名称 `MAX_BRANCH_NAME_BYTES=256`；`ScrubOptions.max_tick_gap = MAX_REPLAY_TICK_GAP` 限重放间隔，`verify_base_hash/verify_state_hashes` 可选；损坏关键帧快照返回 `CorruptKeyframe`（测试 `t0_scrub_corrupt_keyframe_snapshot_error`）；无墙钟（bench 仅 `cfg(test)`）、无 HashMap。正面。
- SeedShare v2（`wb_world/src/gen/seed_share/*`，约 2,200 生产行）：`MAX_INPUT_BYTES=16 KiB`、`MAX_DEPTH=8`、`MAX_STR_LEN=128`、`MAX_NUM_LEN=512`；`from_wb2` UTF-8 panic 已修（`4d22782`）；`t18_fuzz_like_inputs_never_panic`、`t12_hashes_full_and_truncated` 等测试；`from_params` 为新增文档化 panic（D-29），`try_from_params`/`decode`/`from_json` 全为 `Result`。`pairs.rs` 的 `expect/unreachable` 只在 `pub(crate)` 静态字段表路径上，非外部输入可达。正面。
- 段 16（`wb_sim::session::save`）见 2.3；`wb_headless::sim_save` 见 2.2。

### 2.7 `wb_sim::wx`（weather/hazard FSM，已合 `096e541`）

- 约 5,200 生产行 + 3,704 行测试；生产 0 unwrap/expect/panic、0 浮点、0 HashMap、0 墙钟；整数固定点 + 饱和运算（`saturating_*` 大量使用）；`hazard.rs:651`/`weather.rs:349/1630` 的 `#[allow(too_many_arguments)]` 缺 reason（D-14）。未做输入级 fuzz，但无 panic 面与外部解析入口，风险低。正面。

### 2.8 `wb_mod`（已合 `899a1f5`，7,886 生产行）

- 生产 5 `expect`（`deps.rs:521` 非空剩余、`manager.rs:123` 刚设置、`manifest.rs:306/309` 静态版本范围、`patch.rs:766` `m.len()==1` 守卫）+ 1 `unreachable`（`overlay.rs:1772`，`apply_inner` 已处理 `When`，核实 `:1367/:1433`）；均不变量守卫、不可由外部输入触发，但缺 `// invariant:`（D-29）。
- 上限：`MAX_MODS=1024`、`MAX_MOD_ID_LEN=64`、`moddata` `MAX_ENTRIES=1_000_000`/`MAX_STR_LEN=1 MiB`/`MAX_BLOB_LEN=64 MiB`/`MAX_TOTAL_DATA_BYTES=64 MiB`；RON 走 `ron_options()`（递归 64）。**缺口**：`parse_manifest`（`manifest.rs:519`）与 `parse_patch_list`（`patch.rs:374`）无文本大小上限，`PatchList.ops` 数量与字符串长度无上限（D-30）；无 fuzz 式测试。`moddata` 编解码建议补截断/变异用例。

### 2.9 `wb_render::atlas`（已合 `8b3d26e`，约 9,000 生产行）

- 自写 JSON 子集解析器 `atlas/json.rs`：`MAX_DEPTH=64`（超限报错）、无转义字符串走切片快路径（O(n)）；`as_u64` 限有限整数 ≤ 2^53；无输入大小上限（调用方读文件，建议加 16 MiB 预检）。
- `HashMap/HashSet` 6+2 处：`atlas_meta.rs:550` `seen_names` 仅用于重复帧名检测（问题顺序由 `frames: Vec` 驱动）；`registry.rs:153` `frames: HashMap<String, usize>` 仅 `contains_key/get/len`；`species_frames`/`icons` 均为 `BTreeMap`（`icons.keys()` 用于 `missing_in_atlas` 诊断顺序 → 确定）；`:724` `present: HashSet` 仅成员判断。**未发现迭代序泄漏**，但建议纳入 `clippy.toml` `disallowed-methods` 防回归。
- 生产 `expect` 1 处（`palette.rs:745`，内置 ramp，带 `// invariant:` + 测试 `t0_palette_builtin_ramps_valid`）；`anim.rs` `MAX_EVENTS_PER_TICK=64`、帧数/时长校验、`MAX_CREATURE_CANVAS=64×48`、`MAX_MYTHIC_CANVAS=64×64`、`MAX_HIT_RECTS=16`。正面。

### 2.10 `wb_world::gen::progress` / `wb_api` V0-01 / content pack

- `gen::progress`（已合 `6e43b77`）：`preview_frame`/`JobOptions` 尺寸夹取到 `MAX_PREVIEW_DIM`/`MAX_GRID_DIM`；`step_chunk` 至少推进一个阶段（budget=0 不死循环）；17 阶段原子，分块只决定每次推进几个阶段，输出与一次性 `generate()` 逐字节一致（`progress_tests` 多 seed/预算断言，另有 `p11_golden_not_regressed` 金值）；`Instant` 仅用于预算/遥测；`center_map` 整数映射无溢出。**D-31（P2）**：`StepReport`（`progress.rs:542`）与 `ChunkOutcome` 派生 `PartialEq` 且包含 `step_elapsed_us`/`elapsed_us` 墙钟字段（同 r1 D-04 类别）；当前测试只比字段，但任何整结构等值断言会随机失败——建议手写 `PartialEq` 忽略遥测或拆分 `Telemetry`。
- `wb_api` V0-01（`b0eeaf6` 合入约 4,000 行）：新 `session.rs`/`save.rs`/`content.rs`/`chronicle.rs`/`view.rs` 以 trait/数据契约为主；生产 0 unwrap/expect/panic；`tests/contract_ports.rs` 829 行。`wb_api/sim.rs:200` 有 1 处 `#[allow(dead_code)]` 缺 reason（D-14）。
- 内容包（`content/` 150 文件，101 物种/163 concrete/12 配方…）：`wb_data` `content_pack` 3 测试 + `registry_auras` 4 测试通过；`load.rs` 有界读取/`E-IO` 诊断；`wb_data/src/hash.rs` 已切 `wb_core` 单源 BLAKE3（`9a12f0e`）。正面。

### 2.11 确定性风险汇总（新代码）

| 面 | 检查结果 | 判定 |
|---|---|---|
| HashMap/HashSet 迭代序 | 仅 `wb_render::atlas` 6+2 处，均为查找/成员/诊断用；输出顺序由 `Vec`/`BTreeMap` 驱动 | 通过（建议 clippy 规则固化） |
| 墙钟进入裁决/哈希 | 主库无：`wb_world::gen::progress` 仅预算/遥测；`wb_path::queue` 仅守卫模式；`wb_headless` 报告元数据；`wb_sim::session` 无 `Instant`（main）；`wb_save::timeline` 无 | 通过（但 `StepReport` 等值隐患 D-31；V0-05 分支已清零 timings） |
| 浮点 | `wb_sim`/`wb_path`/`wb_api` 生产 0 浮点（含新 `wx`/`powers`/`session`）；`wb_world::gen/*` 白名单 f64；`wb_render` 允许 | 通过 |
| 全局 RNG / 线程 | 无 `rand`、无生产 `thread::spawn`；`mix64`/`det_hash` 纯函数；`wb_sim::session` 的 `Arc/RwLock/Mutex` 仅共享世界/视图，锁顺序无嵌套 | 通过 |
| 原子实例号 | `wb_world/grid.rs:123 NEXT_MAP_INSTANCE_ID` 仅作增量哈希缓存绑定，不入哈希/存档（已核实 `hash/state.rs` 用途） | 通过（文档化） |
| 分步/预算确定性 | `GenerationJob` 分块边界不影响输出（17 阶段原子，测试断言逐字节一致）；`wb_headless --threads` 不变 hash | 通过 |
| 回放确定性 | `wb_save::timeline` scrub 校验 tick 单调/`max_tick_gap`/哈希；`wb_net` lockstep 确定性回放测试 | 通过 |

### 2.12 错误处理与静默丢错

- 新代码总体 `Result` 化良好：`scenario_runner` 断言诚实 `pending`；`sim_save` 区分 `Sim/Build/Load/Invalid/Io`；`wb_mod` 诊断码 + `BuildFailure` 事务（提交点后不再失败）；`SeedShare` 错误码细分；`wb_net` `NetError` 分类；`wb_data` `E-IO`。
- 静默丢错残留：`wb_world/elem/step.rs` 18 处 `let _ =`（旧）；`wb_app/main.rs:216/218`（旧）；新代码 `let _ =` 多集中在测试/基准/驱动，但 `wb_sim::powers::runtime.rs` 多处 `edit_errors/story_errors = saturating_add(1)` 为计数而非丢弃错误（可接受）；`wb_headless/gen_progress.rs` 忽略 `--budget-ms` 过大值可接受。

### 2.13 边界测试缺口（新模块）

1. `wb_mod`：`manifest`/`patch` 文本超限、超多 ops、深嵌套、非 UTF-8、`moddata` 截断/变异、`overlay` 8 种 PatchOp 的越界/类型错配（已有部分）→ 补 fuzz 式用例。
2. `wb_save` 容器/实体/事件/回放/迁移：补容器级 fuzz 式变异+截断（D-11）。
3. `wb_render::atlas` JSON：超长字符串（1 MiB）、超多帧/页、深度 64 边界（已有 depth 测试）、非法数字（NaN/Inf/超大）。
4. `wb_sim::session`：`SimConfig` 极值（`think_period`/`budget`/`persons`）、`restore_from_bytes` 极值 `target_tick`/`log_len`、WSIM 载荷截断+变异（本次探针已覆盖大部分，建议固化为仓内测试）。
5. `wb_sim::powers`（分支）：Drag `to` 越界、`radius=u16::MAX`、`Undo(u32::MAX)`、`MAX_HAZARDS/MAX_WEATHER_CELLS` 满载。

### 2.14 在飞分支快扫（仅 panic 面与新增文件，未做全量审校）

对 10 个分支 worktree 用同一扫描器快扫（基线为 `b0eeaf6`/`9a12f0e` 生产集合，差异为新增）：
- `feat/i6-realdriver`（`06f570d`）：`wb_headless/src/real_driver.rs` 新增 3 处生产 `.expect()`（`:312` 内置调度表、`:625` `WorldMap::new(64,64)`、`:668`）→ 合并前应改 `Result`/`// invariant:`（D-32）。
- `feat/i5-first-screen`（`e31ad1f`）：`wb_app` 新增约 5 处 `.expect("checked")`（`app_shell.rs:237`、`headless.rs:42`、`main.rs:548/593`、`session/mod.rs:435` 附近），均有前置检查但属生产 `expect`，需 `// invariant:` 或 `if let`（D-32）；另 `wb_app` 依赖方向问题由 E 线已报（check_deps_gate/layering 需同步）。
- `feat/i6-evo-observatory-p0`（`536bb49`）：`wb_sim/src/observatory/codec.rs` 6 处 `expect(` 实为解析器方法 `self.expect(b'"')`（同 wb_narrative 旧误报），非 panic 面；建议随 wb_narrative 改名 `expect_byte`。
- `v0-18-soak-longrun`（`5c7db0e`）、`i3-m5-custody-jobs-build`（`256dbb5`）、`i6-audio-kira`（`3510428`）、`i6-eco`（`a4f65de`）、`i6-perf-regress`（`036b4bd`）、`v0-05-session-bootstrap`（`ba5eaa0`）、`i6-worldgen`（`572a37c`）：相对各自基线无新增生产 `unwrap/expect/panic`（差异仅旧代码行号漂移或基线已含项）。
- `feat/i6-powers-handlers`（`3f8fc36`）：0 新增 panic 面；见 2.4 的 D-27 与 D-23 兼容问题。
- `fix/m14-hash-patrol-c`（`c2c985b`）：已合 main（`9a12f0e`），见 §1。

---

## 3. 压测与非法输入抽检（实测记录）

> 二进制来源：`wb_headless.exe`、`wb_scenario_check.exe` 由 `1f5be7e` 构建（`CARGO_TARGET_DIR='E:\rust\target-patrol-d2'`，dev opt-level=1）；`patrol_probe.exe` 由仓库外探针 crate 链接 `1f5be7e` 的 `wb_sim/wb_save/wb_headless/wb_api/wb_world/wb_core/wb_narrative` 构建。所有输出写到 `E:/rust/patrol-d-tools-r2/`，未写游戏仓。

| # | 输入/操作 | 结果 | 判定 |
|---|---|---|---|
| 1 | `wb_headless scenario` + 深嵌套 RON/JSON：`deep_2000.ron`、`deep_20000.ron`、`deep_obj_5000.ron`、`deep_json.json` | 全部 **exit 1**，`nesting too deep: exceeds maximum depth 64`，无栈溢出 | D-01 修复确认 |
| 2 | 空文件/随机二进制/非 UTF-8/未知字段/负 ticks/`checkpoints` 非单调或超 ticks | 全部 exit 1 且有受控诊断 | 通过 |
| 3 | 17 MiB 场景字符串（`huge_field.ron`）经 `wb_headless` | exit 1：`is 17825824 bytes, exceeds maximum 16777216` | D-16 修复确认 |
| 4 | `--threads 4294967295/0`、`--batch 0/4294967295`、`--ticks 10000001`、`--size 100`、`--driver bogus`、`--content C9` | 全部 exit 1 | D-09 修复确认 |
| 5 | `--out .`、`--out ..`、`--out ../x` | 全部 exit 1（`must name a directory/file below a root` / `contains ..`） | 通过 |
| 6 | `scenario` 中 `Save` 命令 `path: "../evil.save"`（ticks 5） | exit 0，未在 `out/` 或上级生成文件（toy 驱动忽略 Save；`scenario_runner` 校验路径） | 通过 |
| 7 | `gen-progress`：`--size 100/4096/65536`、`--preview 0x10`、`--out ../x`、`--preview-out ../x` | 全部 exit 1；`--preview 999x999` 接受（≤1024，夹取）；`--size 64 --no-verify --no-preview --budget-ms 0` exit 0（`chunks=16`、`progress_bps=10000`）；`--preview-out` 16×16 写出 1024 B | 通过 |
| 8 | **1 MiB 场景字符串**（`huge_1m.ron`）：`wb_headless` 30,789 ms；`wb_scenario_check` 1 MB 28,544 ms、2/4/8 MB 均 >60 s 超时（exit 124） | **超线性（O(n²)）解析**；16 MiB 上限下约 2 h；`wb_scenario_check` 无大小上限 | **D-25（P1）** |
| 9 | `wb_narrative::parse_json` 长字符串：64 KB 128 ms、256 KB 2,519 ms、512 KB 13,155 ms | **O(n²)**（4× 规模 ≈ 16× 时间）；`parse_json` 无输入大小上限 | **D-26（P1）** |
| 10 | `wb_scenario_check`：`v0_slice.ron`（5 pass/0 fail/14 pending，exit 0）、`first-minute.ron --strict`（6 pass/7 pending，exit 2）、`deep_20000.ron`/`garbage.ron`/`missing.ron` exit 1；`--out ../out2` 被运行时拒绝（RUNTIME-ERROR，exit 2，未写文件） | 无 panic；`--out` 未预校验（仅报错码不同） | 通过（附 D-33 小项） |
| 11 | **WSIM 状态载荷截断**：对 105 B `SimSession::save_bytes()` 逐长度 0..105 调用 `restore_from_bytes` | 105/105 返回 `Err`，0 panic | 正面 |
| 12 | **WSIM 载荷单字节变异**（跳过 `target_tick` 字节 37..45，共 97 个位置 XOR 0x5A） | 在 i=35（`think_period` 高字节）→ `memory allocation of 36238786584 bytes failed`，**abort exit 127** | **D-22（P0）** |
| 13 | **`target_tick` 放大**：`restore_from_bytes` 置 `target_tick=1_000_000_000` | 10 s 超时（exit 124）；标定：1,000 tick = 447 ms、10,000 tick = 4,792 ms（≈2,087 tick/s@64²）→ 1e9 ≈ 5.5 天，`u64::MAX` 无限 | **D-24（P1）** |
| 14 | **`log_len=4,000,000` + 截断载荷（97 B）** | 0 ms 返回 `Err(unexpected end of payload)`；`size_of::<Command>()=88`、`<(u64,Command)>=96`、`PowerOp=56` → `with_capacity(4M)` 预留约 384 MB 虚拟内存（另有 pending 1M×88 B、powers 1M×56 B） | **D-28（P2）** |
| 15 | **WBSV 容器存档**（64²，27,812 B）：往返、逐长度截断 27,812 次、逐字节单翻转 27,812 次 | 往返 Ok(tick=0)；截断 27,812/27,812 拒绝；变异 27,812/27,812 拒绝；**0 panic** | 正面（容器校验强） |

---

## 4. 稳定性门禁建议（自动检查项）

建议落地为 `workspace/scripts/patrol_d_check.py`（或并入 `verify_all`/CI 的 `game.stability` 项），全部只读、可在合并后提交上运行并输出 JSON + 阈值告警：

1. **红线计数 ratchet（基线文件 `patrol_d_baseline.json`）**：逐 crate 统计生产（剔除 `tests/`、`benches/`、`examples/`、`tests.rs`、`bench.rs`、`*_tests.rs`、`*_bench.rs` 与 `#[cfg(test)]` 块）的 `unwrap()/expect(/panic!/unreachable!/todo!/unimplemented!/unsafe/HashMap|HashSet/std::time::Instant|SystemTime/thread::spawn/rand::`；当前基线（`9a12f0e`）：`unwrap=0, expect=4, panic=2, unreachable=5, todo=0, unimplemented=0, unsafe=0, HashMap/HashSet=8（仅 wb_render::atlas，白名单）, std_time=白名单(wb_headless/report,runner,gen_progress; wb_path/queue; wb_world/gen/progress), thread_spawn=0`。**新增任何一项即 FAIL**，白名单项须带 `// invariant:` 或 `# Panics` 文档（可用正则检查 `expect(`/`panic!`/`unreachable!` 前 2 行或同行是否含 `invariant:`/`# Panics`）。
2. **`#[allow]` 必须有 `// reason:`**：当前 47 处 / 22 处缺失（建议先清零再 ratchet 到 0）。
3. **深嵌套/畸形解析回归探针**（子进程，超时 10 s）：`scenario_file` 2000/20000 层 RON、5000 层 JSON 对象/数组 → 期望 exit 1 且 stderr 含 `nesting too deep`，绝不 127/栈溢出；`wb_data` 200 层 RON → `E-PARSE-*`。
4. **超大输入/长字符串回归探针**：1 MiB 场景字符串应在 `< 200 ms` 内完成（当前 ~30 s，修复 D-25 后启用）；`wb_scenario_check` 17 MiB 文件应 exit 1（当前超时，修复 D-33 后启用）；`--threads 4294967295`、`--batch 4294967295`、`--ticks 10000001`、`--size 100` 均 exit 1。
5. **存档/载荷健壮性探针**：对 64² `SimSession::save_bytes()` 做逐截断 + 变异（含 `think_period`/`target_tick`/`log_len` 字段）断言全部返回 `Err`、无 abort、单次调用 < 1 s（覆盖 D-22/D-24/D-28）；对 WBSV 容器做逐截断/单字节翻转（可在仓内测试中固化为 `t0_container_fuzz_style_*`，即 D-11）。
6. **合并后门禁**：merge runner 在 `main` 上 commit 后、push 前必须跑 `cargo fmt --check` → `cargo clippy --workspace --all-targets --locked -- -D warnings` → `cargo test --workspace --locked --no-fail-fast` → `bash scripts/check_deps_gate.sh` → `bash scripts/check_unsafe_scan.sh`，任一非 0 则**不推送**并写 `merge-*.md` 记录 SHA 与结果（本次 `96a9a4a` 编译红进 main、`9a12f0e` 金值红未提交即为例证）。
7. **金值漂移流程**：当 `GEN_VERSION`/哈希算法/冻结调参变更时，PR 必须同提交更新全部金值文件（`gen_golden.rs`、`progress_tests.rs`、`seed_share/tests.rs`、`full_stack.rs`）并在报告说明，CI 比对「失败测试名 ⊆ 金值白名单」。
8. **CI 补项**：`cargo check -p wb_app --features bevy_view`（D-19）；`cargo doc --workspace --no-deps -- -D warnings`（E 线已报 `sys.rs:211`）；对 `wb_headless`/`wb_scenario_check` 跑 §3 探针（1/2/3/4/10 子集）；`clippy.toml` 加 `disallowed-methods`（`HashMap::iter/keys/values/iter_mut/into_iter`、`std::time::Instant::now`、`SystemTime::now`）并在核心 crate 启用。
9. **测试 ignore 纪律**：`--ignored` 列表必须全部带可运行说明（当前 12 个均带 `run ... --ignored` 说明，保持）；新增 ignore 需 `// reason:` 且进 nightly。
10. **确定性检查**：`--threads` 不变 hash、`gen-progress --verify` 逐字节一致、`wb_save` 回放/时间轴 scrub 哈希校验（已有测试，纳入门禁摘要）。

---

## 5. 问题清单（新发现 + 首轮遗留）

> 编号沿用 `ARCH-20261217-Dnn` 序列：新发现为 `ARCH-20261218-D21…D34`。严重级：P0 立即修（崩溃/abort/门禁红/数据或确定性破坏）；P1 近期修（挂起/资源放大/关键边界/静默错）；P2 改进。

### 5.1 P0（3 项）

| 编号 | 证据 | 影响 | 最小修法 |
|---|---|---|---|
| **ARCH-20261218-D21**（P0）main `9a12f0e` 测试红：5 项金值失败 | `cargo test --workspace --locked`：`wb_world` lib `progress::progress_tests::p11_golden_not_regressed`（`progress_tests.rs:514`，`1c49dd3e…` vs `5fc84003…`）、`seed_share::tests::t17_unicode_and_overlong_inputs`（`tests.rs:1329`）、`gen_golden::t3_gen_golden_512_continent_seed_135`、`t3_gen_golden_1024_watershed_seed_3271`、`wb_headless::full_stack::t01_worldgen_512_seed135_gold_and_invariants`（`full_stack.rs:583` left 3 right 2）。根因：`9a12f0e` M-14 BLAKE3 单源 + `GEN_VERSION 2→3` 改变生成哈希。修复补丁已存在于 main 工作树（11 文件未提交：4 测试文件金值重录 + 7 基准/检查结果文件）；在临时 worktree 应用后 5/5 转绿（实测 2+2+16 passed）。 | 最新 main 提交不可作为绿色基线；任何依赖全量测试的合并/发布/验收都会失败；未提交修改若被 reset/覆盖会丢失金值更新 | 立即提交工作树补丁（金值重录）并在提交后重跑全量门禁；merge runner 落实 §4-6；把 `GEN_VERSION` 变更 + 金值重录写进合并报告 |
| **ARCH-20261218-D22**（P0）`SimConfig::validate` 缺上界 → 36 GB 分配 abort | `wb_sim/src/session/host.rs:145-166` 仅检查 `think_period >= 1`、`budget_units >= 1`、`ai_budget_units >= 1`；`AiSystem::new`（`session/systems.rs:351-355`）→ `AiState::new` → `build_think_groups(seed, think_period, …)` 按 `think_period` 分配。实测：对 105 B WSIM 载荷单字节变异 `i=35`（`think_period` 高字节 `0x01→0x5B`，值 1,509,949,441）→ `memory allocation of 36238786584 bytes failed`，**abort exit 127**。`SimSession::new` 与 `restore_from_bytes`（pub API，解析不可信字节；`load_session_bytes` 对攻击者重算哈希的合法容器同样到达）均可触发。 | 畸形/恶意存档或配置导致进程 abort（不可捕获），与 r1 D-01 同类 | `validate()` 增上界：`think_period ∈ 1..=4096`（或 1024）、`budget_units/ai_budget_units ∈ 1..=1_000_000`；`AiState::new`/`build_think_groups` 对 `think_period` 做防御性 clamp/上限（`MAX_THINK_PERIOD` 常量）；`decode_state_payload` 校验后返回 `InvalidConfig`；补单测（`think_period=u32::MAX` 返回 `Err`，`restore_from_bytes` 变异不 abort） |
| **ARCH-20261218-D23**（P0，过程/已缓解）瞬时 main `96a9a4a` 编译红 + `feat/i6-powers-handlers` 分支仍不兼容 | `96a9a4a`（23:48 合 powers）`cargo check` 6 errors：`session/host.rs:1126 impl PowerHandler for SimSession`（`SimSystem` 非 `Sync`）、`:1140 Resolution` 与 `:1152`/`tick.rs:350` `PowerEffects` 当单元值、`:1143 apply` 签名不兼容（旧 `&dyn WorldView` vs 新 `&mut dyn PowerHost`）、`:1128 PowerPreview` 缺 6 字段。已 reset 回 `1f5be7e` 后合 `b0eeaf6`；但分支 `feat/i6-powers-handlers@3f8fc36` 的 `host.rs` 仍是旧 trait 实现（`git show 3f8fc36:…/host.rs` 核实），重合将再次失败；`synthesis/ops` 无该 merge 报告 | 合并门禁失效：文本不冲突的语义冲突直接进 main；若未被及时 reset，后续所有分支基于红 main | 合并前在分支侧把 `impl PowerHandler for SimSession` 适配到新 `wb_api::power`（或由 `PowerRuntime` 接管并删旧实现），`cargo check/test` 通过后再合；merge runner 在 commit 后立刻跑 fmt/clippy/test，红则不推/不保留；补 `merge-i6-powers-handlers-*.md` 记录 |

### 5.2 P1（4 项）

| 编号 | 证据 | 影响 | 最小修法 |
|---|---|---|---|
| **ARCH-20261218-D24**（P1）`restore_from_bytes` 对 `target_tick` 无上界 → 重放挂起 | `wb_sim/src/session/host.rs:945-970` `decode_state_payload` 读 `target_tick: u64` 无校验，`for t in 0..payload.target_tick { let _ = sim.step(); }`。实测：`target_tick=1_000_000_000` 10 s 超时（exit 124）；标定 1,000 tick=447 ms、10,000 tick=4,792 ms（≈2,087 tick/s@64²）→ 1e9 ≈ 5.5 天、`u64::MAX` 无限；最终才因哈希不符返回 `Err`。`load_session_bytes` 已有 `saved_meta.tick` 却未用于校验。 | 构造/损坏的存档载荷（攻击者重算容器哈希，或直接调用 pub API）使读档/游戏无限挂起（DoS） | `restore_from_bytes` 增 `MAX_RESTORE_TICKS`（如 `10_000_000`，与 `wb_headless::MAX_TICKS` 对齐）并拒绝超限；`load_session_bytes` 先解析/校验 `payload.target_tick == saved_meta.tick` 且 `log.len() <= saved_meta.seq` 再重放（或在 `restore_from_bytes` 接收 `expected_tick: Option<u64>` 重载）；补单测（`target_tick=u64::MAX` 立即 `Err`、`target_tick != meta.tick` 拒绝） |
| **ARCH-20261218-D25**（P1）`wb_headless::scenario_file::lex_string` 字符串 O(n²) + `wb_scenario_check` 无输入上限 | `crates/wb_headless/src/scenario_file.rs:881` 每读一个普通字符执行 `std::str::from_utf8(&self.src[self.pos..])`（对整个剩余切片做 UTF-8 校验）→ O(n²)。实测：`wb_headless scenario --scenario-file huge_1m.ron`（name 为 1 MiB `A`）**30,789 ms**；`wb_scenario_check` 1 MB 28,544 ms、2 MB/4 MB/8 MB 均 >60 s 超时；`bin/wb_scenario_check.rs:75` `std::fs::read_to_string` 无 `MAX_INPUT_BYTES`。`wb_headless::read_text` 上限 16 MiB → 最坏约 2 小时 CPU。 | 场景文件/外部导入（含未来编辑器/共享场景）可造成分钟–小时级 CPU 挂起；`wb_scenario_check` 对超大文件无拒绝 | 词法器入口一次性校验 UTF-8（`input` 已是 `&str` 或 `read_text` 已验；`lex()` 首行 `str::from_utf8(&self.src)` 失败即返回），`lex_string` 普通字符走 ASCII 快路径（`b < 0x80` 直接 `out.push(b as char)`），非 ASCII 仅对 `self.pos..self.pos+4` 有界解码；`wb_scenario_check` 读文件前 `metadata().len()` 预检 16 MiB；补测试（1 MiB 字符串 < 200 ms、2 MiB 文件拒绝） |
| **ARCH-20261218-D26**（P1）`wb_narrative::value::parse_json` 字符串同样 O(n²) | `crates/wb_narrative/src/value.rs:436` `from_utf8(&self.bytes[start..])` 每字符全校验剩余切片；`parse_json`（`:276`）只有 `MAX_DEPTH=32`、无输入大小/字符串长度上限。实测探针：64 KB 128 ms、256 KB 2,519 ms、512 KB 13,155 ms（4× 规模 ≈ 16× 时间）。调用方：`provider.rs:85`（LLM 提供方输出）、`types.rs:723/768`（叙事输出）、`recording.rs:236`（回放行）。 | LLM/外部文本（不可信）长字符串造成秒–分钟级阻塞（512 KB 约 13 s，1 MB 约 50 s），叠加网关超时/CPU 占用 | 同 D-25：ASCII 快路径 + 4 字节有界解码（输入是 `&str` 时可直接按 `bytes` 判断 <0x80）；`parse_json` 增加 `MAX_INPUT_BYTES`（如 1 MiB）与字符串长度上限（如 256 KiB）；补测试（512 KB < 100 ms） |
| **ARCH-20261218-D27**（P1，分支 `feat/i6-powers-handlers@3f8fc36`）`shape_cells` Drag 矩形不裁剪 `to` | `crates/wb_sim/src/powers/shape.rs:102-111`：`Aim::Drag { to }` 且 `radius>0` 时 `x0=min(cx,tx)..=max(cx,tx)`、`y0..=y1` 直接双循环，仅 `push` 内过滤越界；`handlers.rs` 只 `check_center` 校验 `center`，`normalized_radius` 只校验 radius，`runtime.rs:600 gate_check` 不校验 `aim`。`PowerOp{center:(0,0), radius:1, aim:Drag{to:(65535,65535)}}` → 65,536² ≈ 4.29e9 次迭代（实测等价循环成本为秒–分钟级 CPU；debug 更久）。对比：`session/host.rs::resolve_power_op` 已校验 Drag `to` 越界。 | `PowerOp` 来自 UI/命令队列/网络/场景，越界 `to` 可挂起游戏 tick；该模块重合入 main 后生效 | 在 `shape_cells` 循环前把 `tx/ty` 夹到 `[0,width-1]`/`[0,height-1]`（或 `check_aim` 返回 `OutOfBounds`/`InvalidParams`，与 `resolve_power_op` 同口径）；`bresenham` 同样可先裁剪端点；补测试（`to=(65535,65535)` 在 64² 世界即时返回且结果为空/裁剪） |

### 5.3 P2（8 项）

| 编号 | 证据 | 影响/说明 | 最小修法 |
|---|---|---|---|
| **ARCH-20261218-D28**（P2）状态载荷 `with_capacity` 放大 + 存档文件无大小预检 | `wb_sim/src/session/save.rs:456-477`：`log_len ≤ 4,000,000` 后 `Vec::with_capacity(log_len)`；实测 97 B 载荷声明 `log_len=4,000,000` → `size_of::<(u64,Command)>()=96` → 预留 384 MB 虚拟内存（另有 pending 1M×88 B、powers 1M×56 B）。`wb_headless/src/sim_save.rs:160-161` `load_session_file` 用 `std::fs::read` 整读，无 `metadata().len()` 预检 | 有界但放大约 4×10⁶ 倍；低内存环境/重复调用可能 OOM abort；超大存档文件先整读再被 `MAX_SECTION_RAW` 拒绝 | `with_capacity(len.min(cur.remaining() / MIN_ITEM_BYTES))`（如 Command 最小 10 B，`(u64,Command)` 最小 18 B，PowerOp 最小 12 B）；`load_session_file` 预检 `MAX_SAVE_FILE_BYTES`（如 300 MiB）；补测试（小载荷大 `log_len` 不预分配） |
| **ARCH-20261218-D29**（P2）新生产 panic 面登记与注释（D42 追踪） | `wb_world/gen/seed_share/mod.rs:165` 新 `panic!`（`from_params`，已文档化 + `try_from_params` 替代）；`wb_world/gen/seed_share/pairs.rs:243` expect + `:239/:245` unreachable（`pub(crate)` 静态字段表路径）；`wb_render/atlas/palette.rs:745` expect（带 `// invariant:`）；`wb_mod` 5 expect（`deps.rs:521`、`manager.rs:123`、`manifest.rs:306/309`、`patch.rs:766`）+ `overlay.rs:1772` unreachable（不变量，已核实） | 均为不可由外部输入触发的不变量，但属新增生产 panic 面（D42 红线「新增=0」需逐条登记/豁免）；`from_params` 使调用方误用即 panic | 在 `HARDENING_BACKLOG`/ledger 登记；每条补 `// invariant:`（或 `// reason:` + 测试名）；`manifest.rs:306/309` 改 `const` 静态解析结果；`pairs.rs` 用 `if let`/`let ... else` 替代 expect/unreachable；`from_params` 保留但文档强调 `try_from_params` |
| **ARCH-20261218-D30**（P2）`wb_mod` manifest/patch 解析无大小/条目/字符串上限 | `manifest.rs:519` `ron_options().from_str::<ModManifest>`、`patch.rs:374` `from_str::<PatchList>`；无 `MAX_MOD_FILE_BYTES`、无 `PatchList.ops` 数量上限、无字符串长度上限（`moddata` 有 1M 条目/1 MiB 串/64 MiB 总限，manifest/patch 没有） | 恶意/超大 Mod 文件可造成大内存/长解析；`deny_unknown_fields` + 递归 64 已挡部分畸形 | 在 `parse_manifest`/`parse_patch_list` 入口限文本大小（如 1 MiB/8 MiB）、`ops.len() ≤ 4096`、路径/字符串长度上限（如 4 KiB）；补超限用例 |
| **ARCH-20261218-D31**（P2）`StepReport`/`ChunkOutcome` 派生 `PartialEq` 含墙钟遥测 | `wb_world/src/gen/progress.rs:542-557` `#[derive(Clone, Debug, PartialEq)] pub struct StepReport { …, pub step_elapsed_us: u64, pub elapsed_us: u64, … }`；`ChunkOutcome`（`:563`）同理 | 同 r1 D-04 类别：当前测试只比字段，但任何 `assert_eq!(report_a, report_b)` 会随机失败；`gen_progress` 报告 JSON 亦含墙钟值（不进哈希） | 手写 `PartialEq` 只比较确定性字段（step/progress_bps/kind/snapshot/…），或把遥测拆 `Telemetry`；补等值测试 |
| **ARCH-20261218-D32**（P2）在飞分支新增生产 `expect` | `feat/i6-realdriver@06f570d` `wb_headless/src/real_driver.rs:312/625/668`（3 处，main 版 0 处）；`feat/i5-first-screen@e31ad1f` `wb_app` `app_shell.rs:237`、`headless.rs:42`、`main.rs:548/593`、`session/mod.rs:435`（约 5 处 `.expect("checked")`） | 合并后将成为新生产 panic 面；`i6-realdriver` 合并还会覆盖 main 精简版驱动 | 合并前改为 `Result`/`ok_or` 或 `let ... else`，确属不变量则补 `// invariant:` 并登记；审校清单增加「生产 unwrap/expect 增量=0」 |
| **ARCH-20261218-D33**（P2）`wb_scenario_check` 输入/输出入口一致性 | `bin/wb_scenario_check.rs:75` 无 16 MiB 上限（并入 D-25 修复）；`:52-58` `--out` 未 `validate_safe_path` 预校验（实测 `--out ../out2` 运行时才拒，exit 2 而非 usage exit 1）；`wb_headless gen-progress --size` 接受任意 u32 依赖 `GenParams::validate`（行为正确，文档可注明） | 入口健壮性不一致；错误码语义偏差 | 复用 `wb_headless::cli::read_text` 与 `validate_safe_path`；usage 错误统一 exit 1 |
| **ARCH-20261218-D34**（P2）首轮遗留项 | D-11 容器级 fuzz 式测试缺失；D-14 `#[allow]` 22/47 缺 reason + 无 clippy.toml；D-15 `Cell::at` 截断（`types.rs:72-78`）、`bilinear_i16` `l==0` 下溢与越界（`noise.rs:57-67`）；D-17 `elem/step.rs` 18 处 `let _ =`、`wb_app/main.rs:216/218`；D-18 `fixture`/`generator` 仍 `pub mod`、`unix_millis_now` 死代码；D-19 CI 无 `bevy_view` 编译 | 见 §1 逐项 | 按 §1 逐项切 1 个编码子任务：容器 fuzz 测试；allow 清零 + clippy.toml；`Cell::at` `u16::try_from` + `bilinear_i16` 校验；`let _ =` 加 `debug_assert`/处理；`fixture`/`generator` 加 `#[cfg(any(test, feature = "testkit"))]` 或迁 `wb_testkit`；删死代码；CI 增 `cargo check -p wb_app --features bevy_view` |

### 5.4 首轮遗留状态汇总

- 已关闭：D-01、D-02、D-03、D-04、D-05、D-06、D-07、D-08、D-09、D-10、D-12、D-13、D-20。
- 部分/仍在：D-11（fuzz 缺口）、D-14（allow reason 回退至 22/47）、D-15（Cell::at/bilinear_i16）、D-16（read_text 已限；SimConfig 上界缺口并入 D-22）、D-17、D-18、D-19。

### 5.5 Top 5（建议主进程派发顺序）

1. **D-21**：提交 main 工作树金值重录补丁 → 重跑 fmt/clippy/test 并记录 SHA（最高优先，恢复绿色基线）。
2. **D-22**：`SimConfig::validate` 上界 + `AiState`/`build_think_groups` 防御 + `restore_from_bytes` 变异不 abort 回归（P0 崩溃面）。
3. **D-24**：`restore_from_bytes` 的 `target_tick`/`log_len` 上界 + 与 `saved_meta.tick` 对齐校验（挂起面）。
4. **D-25 + D-26**：两处 O(n²) 字符串解析改线性 + 输入大小上限（`wb_headless` 场景 + `wb_narrative` JSON；后者影响 LLM 路径）。
5. **D-23 + D-27**：`feat/i6-powers-handlers` 重合前适配 `PowerHandler` 新 trait 并裁剪 Drag `to`；同时给 merge runner 加合并后编译/测试门禁。

---

## 6. 对首轮修复的确认（正面结论）

- **P0×2 均真实修复且实测**：深嵌套场景/JSON（2000/20000/5000 层）全部 exit 1 无栈溢出；`pair_cache` 单锁 + 并发测试在位。
- **P1×7 均真实修复**：`E-IO` 诊断、`TickStats` 等值、`MAX_WORLD_EDGE`/`MAX_FLOW_REGION_CELLS`、`InvalidElemKind`、`overflow-checks` 8/8、`read_ron_dir` 深度/文件数/大小/符号链接防护、`--threads/--batch` 上界（实测拒绝）。
- **新代码正面**：`wb_save` 容器/段/实体/事件/18A 校验与上限完整（27,812 B 存档全截断/全单字节变异 0 panic）；`wb_net` 边界测试最完整且上限齐全；`timeline`/SeedShare v2/`wx`/`session`/`powers`/`atlas` 均无生产 `unwrap`、无浮点/墙钟/HashMap 迭代序（`atlas` 除外且仅查找）；`wb_headless` 新 CLI 参数全部有界或经 `GenParams::validate`；`wb_data` 已切 BLAKE3 单源、`serialize_ron`/`Q12`/`flow`/`queue`/`narrative expect_byte` 等 patrol-C 修复随 `9a12f0e` 落地，生产 `unwrap` 归零、真实 `expect` 降至 4。
- **正面流程**：`96a9a4a` 编译红被及时发现并 reset；`9a12f0e` 的金值重录已在工作树完成（只差提交）。

---

## 7. 复检清单（下一轮 D 线）与附录

### 7.1 必跑命令（只读；仓库外临时 worktree 或 `git archive` 快照，避免受工作树脏文件影响）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-patrol-d2'
cd "E:/新worldbox项目调查/game" && git rev-parse --short HEAD && git status --porcelain   # 记录 SHA + 是否脏
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast 2>&1 | tee /e/rust/patrol_d2_test.log
# 汇总 test result 行：failed 必须 0；ignored 必须带原因
bash scripts/check_deps_gate.sh && bash scripts/check_unsafe_scan.sh
# 稳定性探针（仓库外工具）：深嵌套、1 MiB 场景字符串、WSIM 截断/变异/think_period/target_tick、WBSV 截断/变异
```

### 7.2 下一轮复检指标

| 指标 | 本轮基线（`9a12f0e`） | 期望 |
|---|---|---|
| main 提交全量测试 | 1,741 passed / **5 failed** / 12 ignored（工作树补丁后 5/5 转绿） | failed=0 且工作树干净 |
| 生产 `unwrap()` / 真实 `expect(` / `panic!` / `unreachable!` | 0 / 4 / 2 / 5 | unwrap=0；新增项全部带 `// invariant:`/`# Panics` 并登记；D-29 清点 |
| `#[allow]` 无 reason | 22 / 47 | 0 |
| `SimConfig::validate` 极值 | `think_period=1.5e9` → 36 GB abort | 返回 `InvalidConfig`（D-22） |
| `restore_from_bytes` `target_tick=1e9` | 超时挂起 | 立即 `Err`（D-24） |
| 1 MiB 场景字符串 / 512 KB JSON 字符串 | ~30 s / 13.2 s | < 200 ms / < 100 ms（D-25/D-26） |
| `wb_scenario_check` 2 MiB 场景 | >60 s 超时 | exit 1 拒绝（D-25/D-33） |
| 容器存档截断/变异 | 27,812/27,812 拒绝，0 panic | 保持；并固化为仓内 fuzz 式测试（D-11） |
| `feat/i6-powers-handlers` Drag `to` 越界 | 未测（代码存在 4.29e9 循环） | 校验/裁剪并补测试（D-27） |
| `wb_net`/`timeline`/SeedShare/wx/atlas/session | 0 新 P0/P1（除 D-22/D-24/D-28/D-31） | 保持 |

### 7.3 证据与清理

- 扫描与日志：`E:/rust/patrol-d-tools-r2/scan.py`、`scan_summary.txt`、`head/scan.py`、`head/scan.json`、`head/summary9a.txt`、`br/*/scan.json`（10 个分支）、`test_head.log`（`b0eeaf6`：1,725/0/12）、`test_9a.log`（`9a12f0e`：1,741/5/12）、`clippy_head.log`、`clippy_9a.log`、`fmt.log`、`wip.patch`（main 工作树未提交补丁副本）、`cases/`（畸形/深嵌套/超大场景用例）、`probe/`（探针 crate）。
- 临时 worktree：`E:/新worldbox项目调查/game-worktrees/_patrol-d2-check`（`1f5be7e`）与 `_patrol-d2-head`（`b0eeaf6`→`9a12f0e`）**已 `git worktree remove --force` 清理**；未改动 `game` 仓任何文件（main 工作树的 11 个修改文件均为巡检期间其他进程产生，非本巡检）。
- 未读 `repos/`；未联网；未做任何 git 写操作（除创建/删除自己的临时 worktree 元数据）。
