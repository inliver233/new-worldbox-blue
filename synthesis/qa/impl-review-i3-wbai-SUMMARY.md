# I3 wb_sim::ai 审校摘要（49e7f87）

结论：**有条件通过**；8.1/10；**P0×0、P1×2、P2×18**。详版 `synthesis/qa/impl-review-i3-wbai.md`。

复核：fmt/clippy/test 全绿（wb_sim 118 = 既有 65 + 新 53；wb_core 87；doctest 4）；bench 复跑同量级（98.4/162/167/8.0/171 µs）；零依赖、forbid(unsafe)、无浮点/HashMap/墙钟/库内 unwrap；双实例 10,000 tick 哈希一致；15 原子/44 规则/倒排+周期桶/JobClaim `(score,stable_id)`/GroupAgent+Fenwick 20,000 组/P0 12 LifeEvent 占位/4u 14,000 单元均落地；4096 规则超 4u 如实标 903%。

P1-1：基准在无 `overflow-checks` profile 测得；main 按 D-10 对 wb_sim 启用 `overflow-checks=true`，审校覆盖复跑全项约 1.8–2.2× 变慢（效用 think=1 212 µs=峰值 70.8%；规则128 239 µs；JobClaim 264 µs；Life E=100 17.4 µs；集成 think=1 **314 µs=104.7% 超 4u**）→「预算内」结论失效，合并后须重跑更新报告。

P1-2：本地 `derive_seed`（GAMMA splitmix）≠ `wb_core::rng::derive_seed`（mix64）：同参 0xde17… vs 0x801d…；违反 R0 §2.4 唯一入口，切换将改全部 AI 派生值；报告/注释「逐式一致」不实。

主要 P2：原子/效果/触发器偏差未列全（Effect 7 vs ~48、Trigger 5 vs 9、缺 Role/False 等）；`think_phase` 未走 `due()/hash_phase`；报告 41/3 实为 40/4、「12,000」应为 24,000；冷却折半在 commit_bias 前而报告/测试写反；`RuleCooldowns` 8 槽驱逐未标注；`then` 非首效果未入队；环回退未计 fallbacks；release 回执捏造；claims/tick 分母含 warmup。

可合并性 PASS：仅 `lib.rs` 1 处注释冲突；Cargo/toml/lock 与 wb_sim 其他模块零冲突；合并后须在 main profile 重跑门禁+bench。
