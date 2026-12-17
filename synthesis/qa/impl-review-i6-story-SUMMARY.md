结论：有条件通过（可合并）；P0×0、P1×3、P2×13。详版 synthesis/qa/impl-review-i6-story.md。
复核：fmt/clippy/clippy -D 均 exit 0；cargo test --workspace 全过（wb_sim 128 passed/1 ignored；story 58 测试全过）；bench 数字与 results 逐项吻合（append ~0.5µs/条；compact 2k 0.6–0.9ms、100k 31–39ms 超 2ms 如实；sift 1k×8 167–290µs）。
P1-1：promotion_tier 非重要类 ≥70 返回 Important，蓝图 §3.3/§5.1 默认 Permanent（测试固化偏差）。
P1-2：EventLog::append_event 提交期未校验 cause.tick ≤ tick（仅 validate_causes；CauseFutureTick 未在提交用）。
P1-3：EventKind::WorldEvent 映射 MythDeity，应 WorldCreation（连带默认重要性 60、world 标记失效）。
P2 摘要：ChronicleEntry 缺 calendar；DisasterSurvived/Usurped/TabooBroken/Routed 映射歧义；Aggregate.role 与 house_fall 顺序/角色；validate_pattern 漏“可选子句首绑变量”；bench kept 打印失真；tick_story/StoryScheduler 未接 Scheduler/时间轮/16C；权重 PERMILLE 命名错；12 模式 salience 均 4096 致阈值/top20 退化；followup 测试条件断言；text_key 未入哈希；EVENT 流原型用法；报告计数小误；append_event 绕过入账门槛。
合并：基于 b210788；main 现 e557e4f（已合 econ+life，wb_core/wb_api/Cargo.toml 未变）。仅 crates/wb_sim/src/lib.rs 两处 union 冲突（mod 表、pub use）；先 merge main 解 union，再 fmt/clippy/test；建议合入前或紧随修 P1-1/2/3（各 ≤10 行）。
