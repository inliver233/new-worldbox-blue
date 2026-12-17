# I6 wb_sim::econ 审校摘要（c9ecdd7）

结论：**有条件通过**；8.5/10；**P0×0、P1×2、P2×12**。详版 `synthesis/qa/impl-review-i6-econ.md`。

复核（worktree `i6-econ`，`CARGO_TARGET_DIR=E:\rust\target-review-econ`）：`fmt --check` / `clippy --workspace --all-targets -D warnings` / `test --workspace` 全绿（wb_sim 108 passed / 1 ignored；econ 43+1；release econ 43 passed / 1 ignored）。确定性金值 `0x075dea6882474977` 复现；4 场景 10k tick 双实例逐字节一致、异种子不同、3 份 `econ_run*.txt` 与审校重跑确定性指标（稳态 39/34/34/33‰、max 250‰、缺货 0‰、积压 54–106‰、贸易 490/2090/5942/6187、税账恒等式、冲击 6.4×/484 周期恢复）逐位一致；基准计时在共享机负载下偏高但同量级（`bench_price_200x8` 18.63 → 重跑 19.72 µs；s8_2000 1.583 → 2.549 µs，报告 open-7 已披露）。

一致性：16 核心商品不含 Potion、`GoodMap<T>([T;16])`、`Price(i64)`、speed 82/smooth 31/置信度 +410/周期、`expm1` 截断、EMA 0.8/0.2、双概率、专精 0.75× 锚 + 补货弹性、40 tick 结算、T0 配方/派单/工人、T1 结算、T2-lite、T3-lite 税/国库/稳定度均真实实现；open-1..8（desired 字面式、wb_data、T2/T3 完整版、custody/Scheduler 集成）披露诚实。

P1-1：源码 4 处注释写 `desired = max(0, plan_target_eff − c)`（mod.rs:29-31、market.rs:13-15/167、settlement.rs:370-371），与代码 `settlement.rs:600`（`target − c`）及报告 §4.2/open-1 相反 → 改为 `target − c`（零行为改动，避免误导 open-1 裁决）。
P1-2：`try_trade` 给买方加库存（state.rs:503-504）未复位买方 `scan_failed` → 缺料订单被空闲工人跳过至下一个 40 tick 周期末（≤40 tick 延迟，守恒无影响）；补 `b.scan_failed = false;` + 回归测试并重录金值。

主要 P2：年度税以 `tick/40 % 10` 触发而非 `YEAR_LEDGER` due()；`active_goods` 15 vs 8（已 open）；Market SoA / 无 `reserved` / 未用共享 `RecipeDef` 命名；`fee_paid/tariff_in/out` 惰性未披露；`new_exp_pb` demand==0 口径；8 聚落静默 clamp 未列 open；公开 API 溢出（`Price(i64::MAX)`、pop≳1.07M/8.59M）；`Instant` 位于 wb_sim 测试内（DEV_STANDARDS:120，建议迁 examples/econ_bench.rs）；报告"略高 10–30%"实为 +52%/+34%/+1.5%/+11%、open-1 反例无日志；`t1_determinism_sweep_all_scenarios` 只跑 2/4 场景、`GOLDEN_HASH_PLACEHOLDER` 命名、卖方独记 trade stats；税用上周期稳定度；T2 阈值式表述差异。

可合并性 PASS：基于 5362bc0（main 410b7f1 祖先）；`lib.rs` 预计 2 处文本冲突（文档段 + re-export 段），`Cargo.toml`/`Cargo.lock` 零冲突；静态核对 main 的 `freq` 重导出（`wb_core::sys::FreqSpec` 同 8 字段/`due` 同签名）兼容。合并顺序：`feat/i6-econ` 先入 main（保留 main 导出并追加 `pub mod econ;` / `pub use econ::{EconState, step_economy};`）→ 复跑门禁 → `feat/i3-wbai`（也会改 `lib.rs`，保留两者）。`#[ignore]` 基准合适（TESTING.md:102；debug 全跑过慢），报告"43 常规 + 1 ignored"诚实。
