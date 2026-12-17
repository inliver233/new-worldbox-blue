# I4 wb_headless 审校摘要（4f05154）

结论：**有条件通过**，8.2/10；**P0×0、P1×4、P2×15**。详版 `synthesis/qa/impl-review-i4-wbheadless.md`。

复核全绿：fmt/clippy/test（40 lib + 21 集成 + 1 doctest = 62）；10k tick 双跑同哈希 `0x635f3c9c14eefac2`、trace 逐字节一致；零第三方依赖（仅 7 个 workspace crate）、`#![forbid(unsafe_code)]` 且 main CI unsafe 扫描干净；`--json` stdout 纯 JSON；`MetricsReport` 14 §4.4 必填字段齐全。

P1：① 13 §8.1/26 §2 的 `bench --json <file>` 被拒（`--json` 仅布尔，`cli.rs:364,734`；实测 exit 1）；② `--scenario <name>` 语义与 14 §10.1/26 §1.1 冲突，实现用作文件路径（`cli.rs:265-268,571-576`；O-9 已登记）；③ `BenchReport.host` 缺 `power_mode`（`report.rs:18-31,51-66`；13 §8.3:629）；④ 退出码 0 判据未执行：请求 screenshots 仍 exit 0 无 PNG、具名断言全 skipped 仍 pass（`runner.rs:106-115,300-301,367`）。

主要 P2：未知字段不按 `deny_unknown_fields` 拒绝且 warning 丢弃（T-14-09）；未登记断言 ID 不报错；`FirstDivergence` 8 字段 vs 五项；`build.target` 恒 `unknown`；`--ticks` 无上限可大分配 abort；路径仅拒 `..`；`--batch/--dual` 缺；manifest 缺 `build`；json 接受前导零等。

可合并性 PASS：仅动 `crates/wb_headless/**`+报告，与 main `b210788` 零冲突；`merge-tree` 干净、临时合并 `cargo test --workspace` 全过；建议先合本分支再合 i4-wbsave，适配器另起任务基于合并后 main。
