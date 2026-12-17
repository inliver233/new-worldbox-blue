# 修复复核日志：巡检 C 线第二轮（`fix-patrol-c-r2`）

- 任务：`fix-patrol-c-r2-p0`（实现修复子进程）；对应巡检报告 `synthesis/qa/patrol-c-code-quality-r2.md`
- 游戏仓 worktree：`E:/新worldbox项目调查/game-worktrees/fix-patrol-c-r2`（分支 `fix/patrol-c-r2`）
- 基线：`main @ 9a12f0e`（= `b0eeaf6` V0-01 合并 + `fix-m14-hash-patrol-c` 合入；`c2c985b` 的 M-14/patrol-C 修复已由 merge runner 合入 main）
- 日期：2026-12-18；零新外部依赖；13/13 crate `#![forbid(unsafe_code)]` 不变

## 0. 结论

| 项 | 结果 |
|---|---|
| P0 修复 | **2/2**：① 新 P0 C2-02 `seed_share/pairs.rs` 无标注 `expect` + 2 处 `unreachable!` → 重写 `insert_json` 为无 panic 写法（`split_first` + `len-1` 索引 + 冲突前缀兜底覆盖，全程无 `expect/unwrap/unreachable`），加 3 个回归测试；② 旧 P0 C-01：基线 `9a12f0e` 已含 `c2c985b` 的修复（`serialize_ron -> Result`、`index.rs` `Q12(2458)`、13 处不变量 `expect` 清零、`Parser::expect`→`expect_byte`），本分支核对后**无残留**（`wb_save/fixture.rs` `TestSim::new` 已为 `Result`；仅余 3 处合规 `expect` + 1 处文档化 `panic!` + 3 处带 `// invariant:` 的 `unreachable!`）。本分支另给 `overlay.rs`/`elem/layer.rs` 两处 `unreachable!` 补 `// invariant:` |
| allow `reason` | 基线缺 reason 9 处（= 报告“新增 9 处”全部）→ **9/9 补 `reason = "..."`**；另删除冗余 allow 1 处（`wb_mod/overlay.rs` 5 参 `register_base_content`）；全仓 49 处 allow 现 **49/49 带 reason**（0 缺失） |
| P1 处理 | **7 项**（见 §2） |
| 测试 | 新增 `#[test]` 3 个（`pairs.rs`：嵌套分组构造/前缀冲突与空段不 panic/缺省哈希省略）；**修复 main 合并后遗留的陈旧金值测试 4 处**（见 §2a）；`cargo test --workspace --locked` 全绿 |
| 门禁 | `cargo fmt --all -- --check` PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` PASS（0 警告）；`check_layering.mjs` P0=0，WARN=62（allow_attr=45 全部带 reason） |
| 可合并性 | **可合并**（无 P0 残留；与已合 main 的 `9a12f0e` 无冲突，本分支 rebase 于其上） |

## 1. 生产 `unwrap/expect/panic/unreachable` 复核（分支 HEAD）

精确扫描（`crates/*/src`、剔除 `tests/`/`examples/`/`benches/`/`*tests.rs`/`bench.rs`/`build.rs`/bin、`#[cfg(test)]` 截断、去注释）：

| 位置 | 形态 | 分类 |
|---|---|---|
| `wb_render/src/atlas/palette.rs:748` | `Ramp::from_codes(...).expect(...)` | 合规：前置 `// invariant:` + 单测 `t0_palette_builtin_ramps_valid` |
| `wb_sim/src/ai/rules.rs:2010` | `Self::build(RULES).expect(...)` | 合规：`# Panics` + `// invariant:` + 单测 |
| `wb_sim/src/econ/state.rs:77` | `.expect("FREQ_TABLE 缺少 …")` | 合规：`# Panics` |
| `wb_sim/src/ai/step.rs:331` | `panic!("AiState::new: …")` | 合规：`# Panics` 文档化编程错误 |
| `wb_world/src/eco.rs:398` | `unreachable!("ensure_block invariant")` | 合规：前置 `// invariant:` |
| `wb_world/src/elem/layer.rs:239` | `unreachable!("ensure_block invariant")` | 本次补前置 `// invariant:` |
| `wb_mod/src/overlay.rs:1771` | `unreachable!("When 由 apply_inner 处理")` | 本次补前置 `// invariant:` |

合计：**生产 unwrap=0、expect=3（全部合规）、panic!=1（文档化）、unreachable!=3（均带 invariant 说明）**；`todo!()/unimplemented!()`=0。

## 2. P1 处理清单

| 报告编号 | 处理 |
|---|---|
| C2-02（含 unreachable 2 处） | `pairs.rs::insert_json` 重写为无 panic；`json_from_pairs` 行为不变（键序/省略 `#NONE#`/嵌套分组）；新增 3 个单测 |
| C2-03（allow 治理，新增 9 处） | 9 处全部补 `reason = "..."`（`wb_api/sim.rs`、`wb_headless/gen_progress.rs`、`wb_net/wire.rs`、`wb_render/atlas/palette.rs`、`wb_sim/session/host.rs`、`wb_sim/wx/hazard.rs`、`wb_sim/wx/weather.rs`×2、`wb_world/gen/bench.rs`）；删除 `wb_mod/overlay.rs` 冗余 allow（5 参 `register_base_content`） |
| C2-04（多真源，部分） | `wb_sim/wx/params.rs` 第三份 `CHUNK_SIZE` 改为 `= wb_world::chunk::CHUNK as u32`（单一真源派生，不重复字面量）；其余（Q12 四套/JSON 5 套）留后续专项 |
| C2-07 / C2-17（宽参，部分） | `wb_headless::gen_progress::build_report_json` 12 参数 → `ReportInputs<'a>` 结构体入参（含字段文档），移除对应 `too_many_arguments` allow；`wb_headless::lib` 重导出 `ReportInputs` |
| C2-08（配置，部分） | 根 `Cargo.toml` 补 `[profile.release.package.wb_mod]`/`[profile.release.package.wb_net]` `overflow-checks = true` |
| C2-09（wb_net 同名类型） | `wb_net` 内重命名消除 4 组跨 crate 同名：`HashCadence`→`NetHashCadence`、`Reader`→`NetReader`、`Writer`→`NetWriter`、`BatchVerdict`→`PeerBatchVerdict`（仅 crate 内引用，clippy/test 全绿；layering `duplicate_type_names` 36→34、`hollow_edges` 8→7）；`PlaceholderDigest32` 切 `wb_core::blake3` 与空壳边 `wb_save` 留后续（会改 `.wbd` 哈希金值，需单独重录） |
| C2-22（测试组织，部分） | `wb_save/src/timeline/tests/{branch,events,keyframe,scrub,view}.rs` 5 个测试文件补 `//!` 模块头 |
| C2-19（P2 顺带） | `.gitignore` 增 `crates/*/results/`（既有已跟踪结果文件未动，留后续 `git rm --cached` 批量处理） |

未处理（留后续/其它线）：C2-01 的旧项已由 main `9a12f0e`（`c2c985b`）关闭；C2-05 双内容树、C2-06 pub 面收口、C2-10 夹具迁移、C2-11 门禁脚本（`check_layering` 测试文件识别在文档仓 `workspace/scripts/check_layering.mjs`）、C2-12 日志规范、C2-13/14/15/16/18/20/21/23 维持报告建议。

## 2a. main 合并后陈旧金值测试修复（保证 `cargo test --workspace` 绿）

`9a12f0e`（m14 合入）把 `GEN_VERSION` 2→3 并重录金值，但 V0-01 合并带来的 4 个测试仍钉 GEN_VERSION=2 旧值，导致 main 基线 `cargo test` 失败（非本任务引入，但阻塞门禁）：

| 文件 | 修复 |
|---|---|
| `crates/wb_world/tests/gen_golden.rs` | 512/1024/2048 三组 `content_hash`/`world_hash_draft`/`step_hashes[0]`/`step_hashes[16]` 更新为 `results/gen_hash_p1.txt`（GEN_VERSION=3）新值 |
| `crates/wb_world/src/gen/progress_tests.rs` | `p11_golden_not_regressed` 4 个金值更新为 GEN_VERSION=3 新值 |
| `crates/wb_headless/tests/full_stack.rs` | `gen_version` 断言 2→3；512/1024 金值常量与注释更新为 GEN_VERSION=3 新值 |
| `crates/wb_world/src/gen/seed_share/tests.rs` | `t17_unicode_and_overlong_inputs` 中 `;gen_version=2;` 替换目标改为 `;gen_version=3;` |

## 3. 门禁结果（分支 HEAD，环境 `CARGO_TARGET_DIR=E:\rust\target-c2fix`，`--offline --locked`）

- `cargo fmt --all -- --check`：**PASS**
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`：**PASS**（0 警告）
- `cargo test --workspace --locked --offline`：**PASS**（1749 passed / 0 failed / 12 ignored，58 个测试二进制/文档测试；日志 `E:/rust/patrol-c2-tools/test-fix-r2b.log`）
- `node workspace/scripts/check_layering.mjs --path <worktree> --json --no-baseline`：`findings_p0=0`，`findings_warn=62`；`allow_attr=45`（prod 44，全部带 reason），`unreachable=3`，`duplicate_type_names=34`（报告快照 36），`hollow_edges=7`（原 8），`unsafe=0`，`tests=1406`

## 4. 备注

- 任务书假设 `c2c985b` “可能已合 main”：实际开始时 main 停在 `96a9a4a`（未含 m14），随后 merge runner 将 `fix/m14-hash-patrol-c` 合入 main（`9a12f0e`）。本分支最初按 96a9a4a 复刻了 C-01 修复，在 m14 合入后已 rebase 到 `9a12f0e` 并丢弃重复项（保留 main 的 m14 版本），当前分支只含 r2 新增修复。
- `main @ 96a9a4a`（powers handlers 合并）曾短暂处于编译失败状态（`wb_sim/src/session/host.rs` 的旧 `PowerHandler` impl 与新 trait 不匹配），随后 `b0eeaf6`（V0-01 合并）已移除该旧 impl 并修复；本分支基线 `9a12f0e` 编译干净。
