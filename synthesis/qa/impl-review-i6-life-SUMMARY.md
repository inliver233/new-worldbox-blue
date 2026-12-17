# impl-review-i6-life 摘要

- **结论**：有条件通过（Conditional Pass），**8.3 / 10**；无 P0；**2 条 P1**（小改）+ 16 条 P2。
- **对象**：`feat/i6-life` @ `795c18b`（父 `5362bc0`；main `1736fc8`）；7 模块 + 45 测试 + 基准 + 报告。
- **门禁复核（只读实跑）**：`cargo fmt --check` 0；`cargo clippy --workspace --all-targets -- -D warnings` 0；`cargo test --workspace` 0（`wb_sim` 110 passed = 既有 65 + life 45）；`life_bench` release 重跑：确定性哈希 `0x5236c1f65f9ad6c2`(N=500)/`0x469d5f1d887d21ea`(N=2,000) 逐字复现；2,000 具名 138.6 µs（报告 157 µs，超 06 份额 0.10 ms 但如实标注、在 BUD-CYC 0.20/0.30 内）。
- **P1-1**：`events.rs:714-716` + `:759-822`——非户主成员死亡也触发 `inherit_in_household`，改写 `h.head` 并多发 `Inherit`（公开 API 复现：婴儿死亡把户主从 22 岁换成 55 岁长者；与报告 open #7“仅实现户主继承”相反）。
- **P1-2**：`events.rs:1282-1310`——`LIFE_EVENT` 季评估上限 64 无游标/顺延，恒评估最低 64 个 ID；200 人×5 季 `evaluated=320, deferred=680`；默认 2,000 具名时 96.8% 人永不进入评估器（与 06 §4.5“deferred 顺延”不符）。
- **其他关键 P2**：`spawn/birth` 不查 `Loaded` 上限（`roster.rs:502`）；`do_migrate` 不扣路粮（`events.rs:1210-1213`）；`state_hash` 漏 `next_*_id/groups`；`due_with` 硬编码 `SystemId::NEEDS`；死因缺 `Drowning`/显式伤害优先与 `debug_assert`；`temp_q8` 恒 37 ℃；疾病无潜伏期；`FIRST_CHILD` 想法加两次。
- **一致性**：`Person/Roster`（稳定 ID、世代、LOD 4 档 2/4 迟滞、2,000 上限）、`Where/Presence`、8 项 Q12 需求（按 06/BL-C-10 取 0..=4096，覆盖任务书 0..=1000 旧摘要；`HUNGER_CURVE/LUT` 锚点精确）、`HealthState` + 15 `DeathCause`（`code 1..=15`、Ledger 映射）、`MoodState`/`MemorySlots`（3277/2458/492、350/200/50、MTB 1600/320/200）、`RelGraph`（8 类、≤32 边、100 tick 漂移/400 回归、1 跳）、孕期 300/产后 200/扣 2 粮、P0 12 LifeEvent + 4 辅助与单调 `seq`——逐项对齐；`stream` 五参全对；无浮点/HashMap/unsafe/panic 路径。
- **open**：报告覆盖 wb_data 表、DeathCause/HazardKind、22 消费、custody、相位分组、生育力公式校准；P1-1/P1-2 与若干 P2 未披露。
- **可合并性**：`wb_core`/`wb_api` base→main 零变化；分支未动 `Cargo.toml`/`Cargo.lock`；仅 `crates/wb_sim/src/lib.rs` 2–3 处文本冲突（保留 main 导出 + 追加 `pub mod life; pub use life::{LifeConfig, LifeState, tick_life};`）；建议 `main`→`feat/i6-life` 解冲突后合入，随后复跑门禁。
- **建议**：合并前（或紧随）修 P1-1、P1-2 + 补 2 条测试，并顺手修 P2-1/P2-2；预算份额修订 0.10→0.18 ms 或做相位分组。
- 全文：`E:/新worldbox项目调查/参考项目/synthesis/qa/impl-review-i6-life.md`。
