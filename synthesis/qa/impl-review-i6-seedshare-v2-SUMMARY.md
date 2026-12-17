# I6 SeedShare v2 审校摘要（`review-i6-seedshare-v2`，commit `df3f7b5`）

**结论：有条件通过（Conditional Pass），8.2/10；P0×1 / P1×1 / P2×8。** 详版 `synthesis/qa/impl-review-i6-seedshare-v2.md`。

**核心结论**：83 键经脚本逐字段核对精确覆盖 `GenParams` 10 标量 + `GenTuning` 68 调参（无遗漏/多余/重复，`pairs.rs` 同序）；wb2/JSON 共用字段表与 `validate_card`，逐字段往返（浮点位精确、完整 64 hex 不截断、`tuning_profile` 一致、`wb1`/旧 schema 提示、`hydro_erosion`/自定义 `biome_rules` 闭集拒绝）；`gen_content_hash` 仅同版本 Warn 不硬拒绝，符合 I-07 裁决；零新依赖、零契约改动、未污染其他模块。

**P0×1**
- **P0-1** `crates/wb_world/src/gen/seed_share/mod.rs:229`：`SeedShareV2::from_wb2` 对非 `wb2:` 且第 16 字节落在多字节 UTF-8 字符内的输入 **panic**（实测 `"a"×15+"é"`、`"a"×14+"🌍"`；`decode()` 不触发；t17/t18 只测 `decode` 故漏检）。修法：`actual: preview(trimmed)`（已按字符边界截 32 B），顺手改 `InvalidSyntax`，补 `from_wb2` 回归+fuzz。

**P1×1**
- **P1-1** `docs/I6_SEEDSHARE_V2_REPORT.md:258-269`：§7 基准表 **run1 列**（10.2/99.1/29.4/121.5/117.1；custom 10.3/88.6/29.9/112.9/113.2）与提交的 `results/seedshare_run1.txt`（6.2/45.2/17.7/61.2/51.5；custom 6.0/42.2/17.0/56.4/50.7）不一致，结论句“编码 ~6–10 µs / run1 偏慢”源于旧数据；run2/3 一致。修法：按 results 文件重写 run1 列与结论（或重跑提交）。

**P2×8（要点）**：① `encode`/`from_params` 不校验 `GenParams`，`wind_dir=7` 静默变 `west`、NaN 产不可解卡（`mod.rs:150-169,498-500`）；② wb2 超长未知键整串回声（15,000 字符键 → 消息 15,016 B，违报告“≤32 B 预览”，`parse.rs:122-125`）；③ `from_wb2` 非前缀错误类型与 `from_json` 不一致；④ `to_gen_meta_pairs` 6 键仅 `seed_schema` 在 R0 v0.4 候选，`seed_gen_version` 重复 `gen_version`、`seed_card` ~2KB 入库、文本对 vs 18D 二进制，待登记对齐；⑤ 裁决 P0 收尾项 open：`wb_headless seed show/check` 未实现（`cli.rs` 无 seed 子命令）、4 预设卡仅 `tests.rs:1532` 夹具、未接 perf-regress；⑥ 测试缺口：fuzz 未覆盖 `from_wb2`/`from_json`、极端 f64、header 其余 6 字段、超长未知键；`json.rs:12-13` 注释“≤32 B”不准（极端 f64 ~326 B，512 仍够）；⑦ `_default_rules_len` 死代码、`validate_card` 手抄 `GenTuning::validate` 范围（漂移风险）；⑧ 报告措辞（t02“68 调参”实为 67；极端 f64 卡可至 ~2.6 KB）。

**门禁复核**：`cargo fmt --all -- --check` ✅；`cargo clippy --workspace --all-targets --locked -- -D warnings` ✅；`cargo test --workspace --locked` ✅ **768 passed / 0 failed / 1 ignored**（含 23 条 seed_share 测试与 doctest；与报告一致）；`merge-tree main(899a1f5) df3f7b5` 零冲突（树 `5511849`）。

**基准复核**：`wb_world_seedshare_bench --check` 与 `results/seedshare_check.txt` **逐字节一致**；3 次复跑（µs/op，default/custom）：encode 6.1/5.9、6.1/5.9、6.2/5.5；decode 45.9/41.5、43.7/41.9、42.3/39.3；to_json 29.6/17.0、17.9/17.0、16.2/16.8；from_json 58.0/98.8、59.5/59.2、56.8/55.2；roundtrip 51.9/52.9、51.6/48.4、48.5/49.0；字节 2028/1615、2044/1631 一致；量级与提交 run2/3 吻合（报告 run1 列失配见 P1-1）。

**评分**：字段覆盖/往返 9.5｜闭集校验/健壮性 7.0｜契约/裁决 8.5｜API/分层/可维护性 8.5｜测试 8.0｜基准/门禁 8.0｜报告一致性 7.0 → **总评 8.2/10**。

**是否可合并**：修 P0-1（一行+回归测试）并更正 P1-1 报告 run1 列后**可合并**；当前不建议直接合并。P2-5（CLI/预设公开化/perf-regress）建议另开后续任务并标注 I-07 P0 收尾。

**修复复验（`i6-seedshare-fix`，commit `4d22782`，详版 §10）**：P0-1（`from_wb2` UTF-8 边界 panic）✅ 已修（`preview(trimmed)` + `t17` 边界回归 + `t18` 三入口 fuzz）；P1-1 ✅ 报告 §7 run1 列/结论与 `results/seedshare_run1.txt` 逐格一致（30 单元核对，结果文件未改）；P2-1/2/3/6/7/8 ✅ 已修（新增 `try_from_params`/`encode_checked`/`to_json_checked`、未知键截断 ≤64 B、`from_wb2` 非前缀 → `InvalidSyntax`、t24–t27 新测试 + t13/t17/t18 扩展、死代码清理、报告措辞）；P2-4/P2-5 📌 登记后续。与 `main 6164961` 零冲突 merge（`2e9a049`）；门禁：fmt ✅、clippy -D warnings ✅、`cargo test --workspace --locked` **1304 passed / 0 failed / 6 ignored**（`wb_world` 207 passed，seed_share 27/27）、bench `--check` 逐字节一致。**结论：可合并 `feat/i6-seedshare-v2`（`4d22782`）。**
