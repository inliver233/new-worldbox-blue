# I3 wb_sim 审校摘要（284505e）

结论：**有条件通过**；8.4/10；**P0×0、P1×2、P2×15**。详版 `synthesis/qa/impl-review-i3-wbsim.md`。

复核：fmt/clippy/test 全绿（wb_sim 65 测）；bench 复跑同量级；零外部依赖、无 unsafe/unwrap/浮点/墙钟；阶段/73 SystemId/69 条/4096 时间轮/命令队列/BudgetGuard/poll_flow/DEG 均对齐；`FreqSpec` 8 字段、EVO 关闭生效。

P1-1：仍按 R0 v0.2。`INTEGRATE` `enabled=true`（freq.rs:812，v0.3 要 false）；版本 2 拒权威 draft v3。修法：改 false、draft 显式 `enabled:false`、版本/夹具升 3、补断言、报告改 v0.3。

P1-2：`pop_due` 取消过滤作用于整个 `out`（timewheel.rs:357-360）；对已弹出 id 再 `cancel` 后复用 `out` 会删已交付事件。修法：只过滤 `out[before..]`、已弹出不插入＋回归测试。

主要 P2：bench 未计 schedule；装饰/自指测试；`due` period=0 脚注；DEG-03/04 文本滞后；`deferred` 无 outstanding；墙钟触发等价测试缺；Command 占位命名/批次校验/invalidate seq 待确认；缺单 tick 管线集成；与 i1-wbapi 重复定义。

可合并性 PASS（仅改 wb_sim/**＋报告，零冲突）；建议先修两处 P1 再合并（顺序 fix/i0-contract→i1-wbapi→i3-wbsim）；已追加 INBOX 1 条。
