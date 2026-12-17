# I6 timeline 审校摘要（33815e5）

结论：**有条件通过**，8.1/10；**P0×0、P1×2、P2×14**。详版 `synthesis/qa/impl-review-i6-timeline.md`。

复核全绿：fmt/clippy/test 全过（`wb_save` lib 98 passed/1 ignored；timeline 45 passed/1 ignored；集成 10；doctest 3）；报告 §8 基准 14 项中位与 `results/timeline_run1..3.txt` 精确一致；独立复跑 3 次同量级（1024² 0 步 72.2 vs 71.7 ms；事件索引 3.6 vs 3.7 ms；查询 2.1/0.77/0.11 µs；因果链 0.71 vs 0.68 µs；机器有并行负载，1024² 399 步/斜率噪声大）；与 `main 5e37b6e` `merge-tree` 零冲突，合并树 `cargo test -p wb_save --locked` 98+10+3 全过；零外部依赖、无 unsafe、无 HashMap、无墙钟（bench 除外）。

P1：① `scrub.rs:271` 外部表/无 `record_index` fallback `partition_point(r.tick <= kf.tick)` 丢弃关键帧 tick 上的 `Cmd`（NWRP 录制为 `Keyframe@T` 后跟 `Cmd@T`）→ 静默错误 `state_hash`；探针 19/59 seed 不一致，现有测试 seed 0x3030 侥幸通过；改 `r.tick < kf.tick` 已验证 0/59 + 45 测全过。② `ReplayCursor.expected_hash`（录制值=该 tick 命令前）与 `ScrubReport.state_hash`（应用 `commit_tick==T` 命令后）在命令落于录制 tick 时错位，`check(scrub(T).state_hash)` 假失配（seed 7 tick 40 复现）；`tests/keyframe.rs:262-272`、`tests/scrub.rs:6-23` 与报告 §3:98 依赖 seed 无命令巧合。

主要 P2：`ExternalInput` 默认静默忽略（`ReplayOptions` 默认拒绝，12 §10.2 进回放等式）；`HashMismatch` 无 `FirstDivergence` 部件定位且检查点校验默认全关；`record_replay` 只产纯哈希链关键帧、scrub 文档无提示；`bench.rs:4/415` 基准命令短名+`--exact` 匹配 0 测试；bench 查找含 RNG/构建含 clone；`query` “最窄候选”注释不实；`KeyframeRef` arena 偏移 vs BranchMeta/报告“文件偏移预留”语义含混、BranchMeta 字段与草案 12 §10.5 提案有差；`SeedDerivation` 非规范 payload、`importance` 未校验、占位 `decode` 恒 Ok；根/模块再导出不完整；`pub mod bench` 进入发布库公开 API；`nearest_with_snapshot` O(n) 与“全部二分”表述不符；`from_parts` End 用 `end_tick` 建 hash_points；commit 类型 `impl(I6)` 违 DEV_STANDARDS §9；测试缺口（P1 回归、ExternalInput、End.end_tick、非单调记录、256 钳制等）。

可合并性 PASS：仅动 `crates/wb_save/**`（新增 timeline + lib.rs +6）＋报告，无 Cargo.lock；建议合并前或紧随补丁修 P1-1/P1-2 并补回归测试；已追加 INBOX 1 条（from=`impl-review-i6-timeline`）。
