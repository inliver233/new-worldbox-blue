# 修复复核日志：巡检 D 线第二轮（`fix-patrol-d-r2`）

- 任务：`fix-patrol-d-r2`（实现修复子进程）；对应巡检报告 `synthesis/qa/patrol-d-stability-r2.md`
- 游戏仓 worktree：`E:/新worldbox项目调查/game-worktrees/fix-patrol-d-r2`（分支 `fix/patrol-d-r2`）
- 基线：`main @ a84e261`（= `195a3c5` GEN_VERSION=3 金值重录 + `abcab95` patrol-C r2 合并；已含 `9a12f0e`）
- 日期：2026-12-18；零新外部依赖；`#![forbid(unsafe_code)]` 不变；未 push / 未 merge main
- 环境：Rust 1.100.1；`CARGO_TARGET_DIR='E:\rust\target-patrold2'`（`CARGO_INCREMENTAL=0`、`CARGO_PROFILE_DEV_DEBUG=0`，因 E 盘一度仅剩 5 GB）

## 0. 结论

| 项 | 结果 |
|---|---|
| P0 ① D-21 main 金值红 | **基线 main `a84e261` 已绿**：干净 worktree 上 `cargo test --workspace --locked --no-fail-fast` → 58 suites / 1,749 passed / 0 failed / 12 ignored（`195a3c5` 已把 4 处 GEN_VERSION=3 金值测试 + 结果文件重录并入 main）；本分支**无需再重录金值**，全部金值测试保持通过 |
| P0 ② D-22 `SimConfig` 缺上界 → 36 GB abort | **已修**：`SimConfig::validate` 增加 `think_period ∈ 1..=4096`（`MAX_THINK_PERIOD`）、`budget_units`/`ai_budget_units ∈ 1..=1_000_000`；`AiState::new`/`build_think_groups` 防御性 clamp；`JobBoard::new_clamped` 替换 `AiState::new` 的 panic 路径；变异 `think_period` 载荷返回 `Err(InvalidConfig)` 不 abort；测试 3 个 |
| P0 ③ D-23 main 编译红 | **main `a84e261` 编译/测试全绿**（本分支 fmt/clippy/check/test/deps/unsafe 全过）；`feat/i6-powers-handlers@9920b93` 仍未合 main（见 §4） |
| P1 D-24 restore `target_tick` 挂起 | **已修**：`decode_state_payload`/`state_payload_meta` 拒绝 `target_tick > MAX_RESTORE_TICKS(10_000_000)`；`load_session_bytes` 重放前校验 `payload.target_tick == saved_meta.tick` 且 `log_len <= saved_meta.seq`；`load_session_file` 预检 `MAX_SAVE_FILE_BYTES(300 MiB)`；测试 4 个 |
| P1 D-25 场景词法器 O(n²) + `wb_scenario_check` 无上限 | **已修**：`lex_string` 普通字符改 ASCII 快路径 + 有界 4 字节 UTF-8 解码（`next_utf8_char`）；`wb_scenario_check` 读前 `metadata().len() <= 16 MiB` 预检；`--out` 预校验 `validate_safe_path`（D-33 一并）；测试 3 个 |
| P1 D-26 `wb_narrative::parse_json` O(n²) | **已修**：`parse_string` ASCII 快路径 + 有界 UTF-8 解码（`decode_utf8_at`）；`parse_json` 增 `MAX_INPUT_BYTES=1 MiB`、`MAX_STRING_BYTES=256 KiB`；测试 3 个 |
| P1 D-27 powers Drag 越界 | **不适用于 main**（`crates/wb_sim/src/powers` 不在 main）；分支 `feat/i6-powers-handlers@9920b93` `shape.rs:102-111` 仍为未裁剪矩形循环，待 `i6-powers-fix` 处理（§4） |
| 生产 panic 面（D42 红线） | **全零**：`unwrap()=0`、`expect(=0`、`panic!(=0`、`unreachable!(=0`、`todo!/unimplemented!=0`、`unsafe` 词元=0（剔除 tests/benches/examples/`*_tests.rs`/`*_bench.rs`/`#[cfg(test)]` 扫描；基线 3 expect + 2 panic + 3 unreachable 全部消除） |
| 附带 P2（D-28 部分） | `decode_state_payload` 的 `Vec::with_capacity` 按「声明条数 vs 剩余字节/最小条目字节」取小；`load_session_file` 预检文件大小 |
| 新增测试 | **16 个 `#[test]`**（wb_sim 7、wb_narrative 3、wb_headless scenario_file 2、sim_save 3、wb_scenario_check CLI 1） |
| 门禁 | `cargo fmt --all -- --check` PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` PASS；`cargo test --workspace --locked --no-fail-fast` **59 suites / 1,765 passed / 0 failed / 12 ignored**；`scripts/check_deps_gate.sh` PASS；`scripts/check_unsafe_scan.sh` PASS |
| 可合并性 | **可合并**（基于 main `a84e261`；无 P0/P1 残留；仅 D-27 在 powers 分支，非本分支范围） |

## 1. P0 修复

### 1.1 D-21（main 金值红）— 基线核对，无需修改

- main `a84e261` = `195a3c5`（`test(gen): adopt GEN_VERSION=3 (M-14 blake3) goldens in main-added tests + re-record gen/seedshare results`）与 `abcab95`（patrol-C r2）合并。
- 本分支起始（未改任何代码）跑全量测试：**58 suites / 1,749 passed / 0 failed / 12 ignored**（日志 `/e/rust/patrol-d-r2-tools/test1.log`）。
- 报告中 5 项金值失败（`progress::progress_tests::p11_golden_not_regressed`、`seed_share::tests::t17_unicode_and_overlong_inputs`、`gen_golden::t3_gen_golden_512_continent_seed_135`、`t3_gen_golden_1024_watershed_seed_3271`、`wb_headless::full_stack::t01_worldgen_512_seed135_gold_and_invariants`）在 `a84e261` 已转绿；本分支未改动任何金值常量/结果文件，最终全量测试仍全部通过。

### 1.2 D-22（`SimConfig` 缺上界 → 36 GB 分配 abort）

| 文件 | 修改 |
|---|---|
| `crates/wb_sim/src/session/host.rs` | 新增 `MAX_THINK_PERIOD`（= `crate::ai::MAX_THINK_PERIOD` = 4096）、`MAX_BUDGET_UNITS = 1_000_000`、`MAX_AI_BUDGET_UNITS = 1_000_000`；`SimConfig::validate` 对 `think_period`/`budget_units`/`ai_budget_units` 做上下界校验，超界返回 `SimError::InvalidConfig` |
| `crates/wb_sim/src/ai/utility.rs` | 新增 `pub const MAX_THINK_PERIOD: u32 = 4096`；`build_think_groups` 将 `period` clamp 到 `1..=MAX_THINK_PERIOD`（消除 `vec![Vec::new(); period as usize]` 巨量分配） |
| `crates/wb_sim/src/ai/mod.rs` | 重导出 `MAX_THINK_PERIOD` |
| `crates/wb_sim/src/ai/step.rs` | `AiState::new` 对 `think_period` clamp 到 `1..=MAX_THINK_PERIOD`；`JobBoard` 构造改 `JobBoard::new_clamped(...)`，删除 `panic!("AiState::new: {err}…")`；文档更新（无 `# Panics`） |
| `crates/wb_sim/src/ai/claim.rs` | 新增 `JobBoard::new_clamped(n_slots, seed, actor_capacity)`：`n_slots.min(MAX_SLOTS)`、`actor_capacity.max(1)`，不 panic |
| `crates/wb_sim/src/session/mod.rs` | 重导出新常量与 `state_payload_meta`/`StatePayloadMeta` |

- `decode_state_payload` 本身已调用 `config.validate()?`，故畸形载荷的 `think_period` 高字节变异（字节 32..36）在构造模拟前即返回 `Err(InvalidConfig)`，不再进入 `AiSystem::new` 分配。

### 1.3 D-23（main 编译红 / powers 兼容）— 仅核对

- main `a84e261`：`cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 全部通过（§0 门禁）。
- `feat/i6-powers-handlers` 未合 main；本分支不涉及 powers（见 §4）。

## 2. P1 修复

### 2.1 D-24 `restore_from_bytes` `target_tick` 挂起

- `crates/wb_sim/src/session/host.rs`：新增 `pub const MAX_RESTORE_TICKS: u64 = 10_000_000`（与 `wb_headless::scenario_file::MAX_TICKS` 对齐）。
- `crates/wb_sim/src/session/save.rs`：
  - `decode_state_payload` 读 `target_tick` 后 `if target_tick > MAX_RESTORE_TICKS { return Err(SimError::Decode("target_tick exceeds MAX_RESTORE_TICKS")); }`（在 `SimSession::new`/重放前拒绝）。
  - 新增 `pub fn state_payload_meta(bytes) -> Result<StatePayloadMeta, SimError>`（仅解析 WSIM 头：magic/version/config 校验 + `target_tick`/`log_len`，不分配日志、不重放）。
- `crates/wb_headless/src/sim_save.rs`：
  - `load_session_bytes` 在 `restore_from_bytes` 之前：`state_payload_meta(payload)?`，校验 `meta.target_tick == saved_meta.tick`（否则 `Invalid("target_tick mismatch …")`）且 `meta.log_len as u64 <= saved_meta.seq`（否则 `Invalid("command log length exceeds …")`）。
  - `load_session_file`：`std::fs::metadata` 预检 `len() <= MAX_SAVE_FILE_BYTES (300 MiB)`，再整读。
- 效果：`target_tick = 1e9 / u64::MAX` 立即 `Err`（测试断言 < 2 s 返回）；与容器 meta tick 不一致的载荷在重放前拒绝。

### 2.2 D-25 `wb_headless::scenario_file` O(n²) + `wb_scenario_check` 无上限

- `crates/wb_headless/src/scenario_file.rs`：
  - 新增 `next_utf8_char(src, pos) -> Result<(char, usize), String>`：ASCII 快路径（`b < 0x80` 直接返回），非 ASCII 按首字节长度仅检查 `pos..pos+len`（≤4 字节）并 `from_utf8`，O(1)。
  - `lex_string` 普通字符分支改用 `next_utf8_char`，删除每字符 `from_utf8(&self.src[self.pos..])` 的 O(n²) 全尾切片校验。
- `crates/wb_headless/src/bin/wb_scenario_check.rs`：
  - 读文件前 `std::fs::metadata(f)` 预检 `len() <= wb_headless::cli::MAX_INPUT_BYTES (16 MiB)`，超限打印 `exceeds maximum` 并 exit 1；
  - `--out` 在读取前用 `wb_headless::runner::validate_safe_path` 预校验，非法直接 exit 1（D-33 附项）。
- 实测（测试）：1 MiB 场景字符串解析 < 5 s（旧 ~30 s；新实现实际毫秒级）；`wb_scenario_check` 16 MiB+1 文件 exit 1。

### 2.3 D-26 `wb_narrative::value::parse_json` O(n²) + 无上限

- `crates/wb_narrative/src/value.rs`：
  - 新增 `pub const MAX_INPUT_BYTES: usize = 1024 * 1024`、`pub const MAX_STRING_BYTES: usize = 256 * 1024`；
  - `parse_json` 入口 `input.len() > MAX_INPUT_BYTES` → `ParseError { pos: 0, msg: "input too large" }`；
  - `parse_string`：循环内 `out.len() > MAX_STRING_BYTES` → `"string too long"`；ASCII 字节快路径 `out.push(b as char)`；非 ASCII 用 `decode_utf8_at` 有界解码（≤4 字节），删除 `from_utf8(&self.bytes[start..])` 全尾扫描。
- 实测（测试）：256 KiB 字符串 < 1 s（旧 ~2.5 s）；`MAX_INPUT_BYTES`/`MAX_STRING_BYTES` 边界拒绝与恰好上限接受；多字节（中文/emoji/𝄞）往返正确。

### 2.4 D-27 powers Drag 越界 — 不适用 main（分支待修）

- main `a84e261` 无 `crates/wb_sim/src/powers/`（`ls crates/wb_sim/src` 仅 `ai/ econ/ life/ poli/ story/ wx/ session/` 等）。
- 分支 `feat/i6-powers-handlers@9920b93`（已 merge main）`crates/wb_sim/src/powers/shape.rs:96-113` 仍为：
  - `Aim::Drag { to } if op.radius == 0` → `bresenham(cx, cy, tx, ty, …)`（最坏 65,536 步，可接受）；
  - `Aim::Drag { to }` → `for y in y0..=y1 { for x in x0..=x1 { push(x, y, …) } }`，`to` 未裁剪（`(65535,65535)` → 65,536² 次迭代）。
- 游戏仓当前无 `i6-powers-fix` 分支/worktree；本任务不修改该分支。**待 `i6-powers-fix` 合入前修复**：在 `shape_cells` 循环前把 `tx/ty` 裁剪到 `[0,width-1]`/`[0,height-1]`（或 `check_aim` 返回 `OutOfBounds`/`InvalidParams`，与 `session::host::resolve_power_op` 同口径），并补 `to=(65535,65535)` 回归测试。
- D-23 的 `impl PowerHandler for SimSession` 兼容问题同样留在 powers 分支（main 无 powers 模块，故 main 绿）。

## 3. 新增生产 panic 面消除（红线归零）

扫描口径：`crates/` 剔除 `tests/`、`benches/`、`examples/`、`tests.rs`、`bench.rs`、`*_tests.rs`、`*_bench.rs`，剥离注释/字符串并截断 `#[cfg(test)]` 块。结果：`unwrap=0, expect=0, panic=0, unreachable=0, todo=0, unimplemented=0, unsafe=0`。

| 报告项（基线 `a84e261`） | 修复 |
|---|---|
| `wb_render/src/atlas/palette.rs:748` `Ramp::from_codes(..).expect(..)` | `default_ramps` 改为 `let mut out` + 闭包 `r`：`if let Ok(ramp) = Ramp::from_codes(id, codes) { out.push(ramp); }`（非法条目跳过，不 panic；`t0_palette_builtin_ramps_valid` 仍校验全部条目） |
| `wb_sim/src/ai/rules.rs:2010` `Self::build(RULES).expect(..)` | `from_builtin()` 改 `Self::build(RULES).unwrap_or_else(|_| Self::empty())`；新增 `fn empty()`（空规则索引，恒可构造） |
| `wb_sim/src/econ/state.rs:77` `spec_for` `.expect(..)` | 改三级兜底：`variant==0 && enabled` → 任意 `enabled` → 常量兜底 `FreqSpec { period: 1, phase_in_step: 7, enabled: true, … }`，不 panic |
| `wb_sim/src/ai/step.rs:331` `panic!("AiState::new: …")` | `JobBoard::new_clamped` 钳制构造，删除 panic 分支（见 §1.2） |
| `wb_world/src/gen/seed_share/mod.rs:165` `from_params` `.unwrap_or_else(|e| panic!(..))` | `SeedShareV2::from_params` 改返回 `Result<Self, SeedShareError>`（委托 `try_from_params`）；`from_params_with_header` 改 `Result`；`encode`/`to_json` 改返回 `Result<String, SeedShareError>`（委托 `encode_checked`/`to_json_checked`）；文档示例与调用点（tests.rs、seedshare_bench.rs）同步更新；t26 改为断言 `from_params(&bad_wind)` 返回 `Err(InvalidParams)` |
| `wb_mod/src/overlay.rs:1771` `PatchOp::When => unreachable!(..)` | 改返回 `Err(PatchErr::new(diag::E_PATCH_OP, "When 必须由 apply_inner 处理…"))` |
| `wb_world/src/eco.rs:398` `ensure_block` `unreachable!` | 改 `get_or_insert_with(|| Box::new(EcoBlock::new()))`（`was_none` 时 `allocated += 1`），无 panic |
| `wb_world/src/elem/layer.rs:239` `ensure_block` `unreachable!` | 同上：`get_or_insert_with(|| Box::new(ElemChunk::new()))`，`was_none` 时同时初始化 `moved` 并 `allocated += 1` |

> 注：patrol-C r2 合入后 `seed_share/pairs.rs` 的 `expect` + 2 处 `unreachable!` 已消除；本表为 `a84e261` 上残留的全部 8 处生产 panic 面。

## 4. 待处理 / 未修项（明确范围外或留后续）

| 项 | 状态 |
|---|---|
| D-27 powers `Drag` 越界（`shape.rs:102-111`） | **未修**（不在 main；分支 `feat/i6-powers-handlers@9920b93` 仍存在，待 `i6-powers-fix`） |
| D-23 powers `PowerHandler` trait 兼容 | 不在本分支；main 绿；待 powers 分支合并前适配 |
| D-11 容器级 fuzz 测试 / D-14 allow reason / D-15 `Cell::at` 截断 & `bilinear_i16` / D-17 `let _ =` / D-18 fixture 生产可见 / D-19 CI `bevy_view` / D-30 `wb_mod` manifest/patch 上限 / D-31 `StepReport` PartialEq 墙钟 / D-32 在飞分支 expect / D-33 `gen-progress --size` 文档 / D-34 首轮遗留 | 均为报告 P2，不在本任务（P0×2 + P1×4 + 新 panic 红线）范围；D-33 的 `wb_scenario_check` 入口一致性已顺带修复；D-28 的 `with_capacity`/存档文件预检已顺带修复 |

## 5. 新增测试（16 个）

| 文件 | 测试 | 覆盖 |
|---|---|---|
| `crates/wb_sim/tests/session_root.rs` | `simconfig_validate_rejects_out_of_range_fields` | `think_period`/`budget_units`/`ai_budget_units` 上界+下界拒绝与边界接受（D-22） |
| 同上 | `restore_mutated_think_period_returns_err_without_alloc_abort` | 字节 32..36 全 `0xFF` 与高字节 XOR 0x5A → `Err(InvalidConfig)`，不 abort（D-22 探针复现） |
| 同上 | `restore_rejects_target_tick_over_max_immediately` | `target_tick = 1e9 / u64::MAX / MAX+1` 立即 `Err(Decode)`（< 2 s），原载荷仍可恢复（D-24） |
| 同上 | `decode_state_payload_small_payload_with_huge_log_len_is_rejected` | 小载荷声明 4,000,000 条日志 → 立即 `Err`（D-28 附） |
| 同上 | `state_payload_meta_matches_saved_tick_and_log_len` | `state_payload_meta` 与 `sim.tick()`/`applied_through()` 一致（D-24） |
| 同上 | `ai_state_clamps_extreme_think_period_and_slots_without_panic` | `AiState::new(…, u32::MAX, usize::MAX)`、`build_think_groups`、`JobBoard::new_clamped` 不 panic（D-22） |
| 同上 | `econ_spec_for_missing_system_returns_fallback_without_panic` | `spec_for(未知 SystemId)` 兜底；内置 `ECONOMY` 不变（红线） |
| `crates/wb_narrative/src/value.rs` | `parse_json_large_string_is_linear_time` | 256 KiB 字符串 < 1 s（D-26） |
| 同上 | `parse_json_multibyte_string_roundtrip_fast_path` | 中文/emoji/𝄞 有界解码正确 |
| 同上 | `parse_json_rejects_oversized_input_and_string` | 1 MiB 输入、256 KiB+1 字符串拒绝；恰好上限接受 |
| `crates/wb_headless/src/scenario_file.rs` | `t0_large_string_lexes_in_linear_time` | 1 MiB 场景字符串 < 5 s（D-25） |
| 同上 | `t0_multibyte_string_lexes_and_roundtrips` | 多字节字符串解析正确 |
| `crates/wb_headless/src/sim_save.rs` | `t0_load_session_bytes_rejects_target_tick_mismatch_with_meta` | 容器 meta.tick 与段 16 `target_tick` 不一致 → `Invalid`（D-24） |
| 同上 | `t0_load_session_bytes_rejects_log_len_exceeding_meta_seq` | `log_len > saved_meta.seq` → `Invalid`（D-24） |
| 同上 | `t0_load_session_file_reports_missing_and_garbage_errors` | 缺文件 `Io` / 垃圾 `Load` |
| `crates/wb_headless/tests/patrol_d_r2_cli.rs` | `wb_scenario_check_rejects_unsafe_out_and_oversized_file` | `--out ../evil` exit 1 + `invalid \`--out\``；16 MiB+1 文件 exit 1 + `exceeds maximum`（D-25/D-33） |

## 6. 门禁与证据

- 命令（worktree 根）：
  - `cargo fmt --all -- --check` → PASS
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` → PASS
  - `cargo test --workspace --locked --no-fail-fast` → **59 suites / 1,765 passed / 0 failed / 12 ignored**
  - `bash scripts/check_deps_gate.sh` → PASS（13 active + wb_script 保留；白名单合规）
  - `bash scripts/check_unsafe_scan.sh` → PASS
- 日志：`/e/rust/patrol-d-r2-tools/test1.log`（基线 main 全量 58/1,749/0）、`test_final.log`（修复后 59/1,765/0）；扫描脚本副本 `/e/rust/patrol-d-r2-tools/scan.py`。
- 生产 panic 扫描复核：`unwrap=0 expect=0 panic=0 unreachable=0 todo=0 unsafe=0`。
- 未 push、未 merge main；仅提交到分支 `fix/patrol-d-r2`（commit 见游戏仓 `git log`）。
