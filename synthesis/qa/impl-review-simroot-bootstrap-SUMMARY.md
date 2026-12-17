# `feat/arch-sim-composition-root` + `feat/v0-05-session-bootstrap` · 独立审校摘要（task `review-simroot-bootstrap`）

**结论**
- **A `feat/arch-sim-composition-root @ 050fb27`**：**有条件通过（Conditional Pass）｜可合并（P0=0）｜7.5/10｜P0×0 / P1×7 / P2×14**。若 V0-01 先合入，合并前须先删 `PowerHandler::apply`（实测 `E0407`）。
- **B `feat/v0-05-session-bootstrap @ 4efbb70`**：**通过（Pass，附小修）｜可合并（P0=0）｜8.0/10｜P0×0 / P1×3 / P2×12**。建议合并前/即修 `Instant` 越界与 Stress 截断。
- 详版：`synthesis/qa/impl-review-simroot-bootstrap.md`。

**复核（独立 target，只读；main 审校时为 `6e43b77`）**
- A：`fmt --check` 通过；`clippy -p wb_api -p wb_sim -p wb_headless --all-targets --locked -D warnings` 通过；目标 crate 测试全绿（新测 3+21+5+6=35 ✓；`wb_sim` 332 passed/3 ignored）；`cargo test --workspace --locked` exit 0；`check_layering --since 6164961` P0=0 WARN=12。
- B：`fmt --check` 通过；`clippy -p wb_sim` 通过；`wb_sim` 332 passed/3 ignored + `bootstrap` 17 + `pipeline_smoke` 1；`cargo test --workspace --locked` exit 0；`check_layering --since d7f7d78` P0=0 WARN=5，**新增 `LAY-CLK-01 wb_sim Instant 7 处 [越界]`**（`bootstrap.rs:58` 等）。
- 基准复跑（B，release）：512² median total 255.8 ms（gen 247.6 / fauna 1.4 / spawn 0.1 / runtime 0.7），指纹 `0xe242e07bd755c80d`；1024² total 944.8 ms（gen 936.4 / fauna 5.8 / spawn 0.1 / runtime 0.7），指纹 `0x9db798fb54189544`；计数 4 处/18 户/36 成人/76 动物/23 事件/10 预约、站点坐标 `(109,240)/(263,251)/(215,299)/(11,147)`、`land_cells 568857` 与报告逐项一致，3 次 identical。**total 含 gen**；bootstrap 自身开销 ≈ 6.6–8.4 ms（报告 6.8 ms）；报告 1223.8 ms 与本次 944.8 ms、I6 695.5 ms 的差异来自 gen（占 98–99%，主机负载 + `wb_world` release `overflow-checks=true`），无虚报。
- 合并实测（临时 detached worktree @ main `6e43b77`，已清理）：A 与 main 3 文件文本冲突（`wb_headless/src/cli.rs`×2、`wb_headless/src/lib.rs`、`wb_sim/src/lib.rs`，均并集）；B 与 main 0 冲突；A+B 仅 `wb_sim/src/session/mod.rs` add/add 1 处；合并树 `cargo check -p wb_api -p wb_sim -p wb_headless --all-targets --locked` 通过，`session_root` 21 + `bootstrap` 17 + `sim_driver` 6 全绿。再合 `v0-01 @ 45353a2`：仅 `wb_api/src/lib.rs` 文本冲突（并集），但 `cargo check` 报 `E0407 method 'apply' is not a member of trait 'PowerHandler'`（A `host.rs:1143`，测试 `session_root.rs:346/356/519`）。

**A P1（7）**
- **A-P1-1** `commit_tick` 语义失效：未来刻命令在下一 tick 即被 `drain_into` 消费（`host.rs:742-744`、`tick.rs:250-261`、`command.rs:294-299`），测试 `session_root.rs:674-692` 反把提前生效写成断言；与 `wb_net` 的 `commit_tick` 批语义冲突。→ 阶段 1 只消费 `commit_tick <= tick`，改测试。
- **A-P1-2** `PowerHandler` 占位（`host.rs:1126-1162`、`tick.rs:316-362`）只写 `moist`、忽略 `PowerId`/`EditState`、`apply` 暂存 + 下 tick 二次回执；与 V0-01（移除 `apply`，合并即 E0407）及 `i6-powers-handlers`（`PowerHandler: Send+Sync` + `apply(&mut dyn PowerHost)` + `PowerRuntime` 12 handler/52 注册表/冷却/撤销/事实）三方冲突；`save.rs:342-372` 私有 `Command` 编解码对非 Power 变体写 tag 255、解码拒绝 → i6-powers 15 变体后不可解码。→ 删 A 神力分支/`pending_powers`，`SimSession` 持 `PowerRuntime` 并实现 `PowerHost`，阶段 1 调 `PowerRuntime::step_command_phase`；`save.rs` 复用 `Command::encode/decode`。
- **A-P1-3** 未实现 `wb_api::GameSession`/`SessionDriver`/`SessionConfig`/`TickReport`/`ChronicleView`/`SessionSaveSource`（V0-01 未合，已知 open）。工作量量化 **~300–450 LOC + 测试（1–2 人日）**：SessionConfig/Phase 存储、`submit` 签名冲突（固有 `submit -> Result` vs trait `-> Receipt`）、事件缓冲、`SimChronicle`、`save_source` 适配、`SessionDriver`、删 `PowerHandler::apply`。
- **A-P1-4** 内置系统状态封装在 `Box<dyn SimSystem>` 且只有 `new`+只读 `state()`（`systems.rs:145-161, 202-240, 344-363, 390-406`；`host.rs:368-514`）→ 无法注入 B 的 `BootstrappedState`、无法取 `&StoryState/&LifeState` 给 V0-03/V0-17；`LifeSystem::new` 随机投放不查可站立/水体、`born_tick=0` 只能作夹具。→ 增 `SimSession::from_bootstrapped` + `from_state`/`as_any`，真实开局走 B。
- **A-P1-5** main 已合 `wb_sim::wx`（`096e541`）未接入：无 Weather/Hazard 系统，`parts.weather/elements` 恒零，报告"未来 wx 合入后"已过时；V0-02 要求 `step_weather`/`step_hazards`。→ 增 `WeatherSystem`（Phase::Environment）并映射 `parts.weather`。
- **A-P1-6** 时间轮 `pop_due` 结果 `wheel_out` 被丢弃（`tick.rs:246-248`）→ B 预约的 10 条 AUTO_SAVE 到期无效果。→ `StepOutcome` 暴露事件或处理 AUTO_SAVE。
- **A-P1-7** `SimView` 持 `Arc<RwLock<WorldMap>>` 活视图、`snapshot(_tick)` 忽略 tick（`view_source.rs:46-53, 97-116, 166-169`），跨 tick 后 `tick()` 旧值而 `tile()` 已变（非快照语义）。→ 发布不可变快照或明确文档+测试。

**B P1（3）**
- **B-P1-1** `std::time::Instant` 在 `wb_sim` 库路径（`bootstrap.rs:58, 1250-1252, 1449-1520`）→ `check_layering` `LAY-CLK-01 [越界]`，违背 `wb_sim` 文档不变量与指南 §7；虽仅遥测不入指纹。→ 计时移到 `examples/bootstrap_bench.rs` 或 feature/Clock 注入。
- **B-P1-2** Stress 抽象人口 `u16` 静默截断（`bootstrap.rs:1235-1236`；`validate:287-291` 允许 ≤500_000）→ 单站点 >65535 时 `report.abstract_population` 小于配置值无报错。→ validate 上界或拆多组；补边界测试。
- **B-P1-3** `SettlementId` 基号：B 1 基（`bootstrap.rs:1068, 1206, 1238`，合 R0 `W-03` 0=none）vs A `EconSystem` 0 基（`systems.rs:188-193` ← `econ/state.rs:92`）→ 合并后户/人 settlement 与 Econ 聚落对不上。→ 统一 1 基（A 映射 +1），改 `session_root.rs:215` 断言。

**关键 P2 要点**
- A：`SimConfig.ai_budget_units` 校验但未使用（`host.rs:160-162`/`systems.rs:351-357`）；`RealDriver::state_hash` 每次全图 BLAKE3 且截断 8B（`real_driver.rs:275-285`，V0-08 需 32B）；`ToyDriver` 未降 fixtures/默认仍 toy；`wb_api::sim` 未登记 R0 v0.4 且 `SimDriver: Sized`/`u64` 非 G2 目标形状；`build_notes` 对 sim 仍写 placeholder、`CommandQueued` detail `power=` 打印错值（`real_driver.rs:206-211`）；`over_budget`/`break` 语义（`tick.rs:152, 271-275`）；`restore` 不恢复 `view_state.seq`/epoch 后置（`host.rs:982-1000`）；`due_systems` 为调度条目数（~68）非系统数；测试缺口（commit_tick/wx/wheel/Send/快照）。
- B：`build_from_gen` 不校验世界尺寸/种子（`bootstrap.rs:1460-1463`）；8 物种硬编码（`:410-512`，V0-04 须替换）；`400` 硬编码（`:1097`）；`SettlementFounded` 用 `ActorRole::Subject`+`PermId::from_raw(settlement)` 与 PersonId raw 同空间（`:1207-1212`）；`Genesis` 第 4 参未写；Blank 仍建 1 个 0 人口 Econ 聚落（`:1524`）；水生动物 `Layer::Ground`（`:987`）；`think_period=5`/`n_slots` 与 A 默认不一致（`:1523`）；Blank×fauna_scale 上限性能（`:940-948`）；`bootstrap.rs` 1598 行超 G6；测试缺口（adults≠2、fauna_scale=0、auto_save_period=0、Stress 大值、build_from_gen 不匹配、1024² 双跑、wheel 内容对比）。

**对 V0-07 / 其他分支的冲突提示**
- **V0-01 `feat/v0-01-wbapi-contracts @ 45353a2`**：文本仅 `wb_api/src/lib.rs`（并集）；**编译冲突** `PowerHandler::apply` 被移除（A `host.rs:1143` + 测试 `session_root.rs:346/356/519`）→ 合并 A 前必须先删；V0-01 合入后 A 需补 `impl GameSession`（A-P1-3）。V0-01 报告 §3 `V04-V006` 的 `PowerHandler` 只读描述需与 i6-powers 合并裁决。
- **V0-07 `feat/i6-powers-handlers @ b65b427`**：`PowerHandler` 三方形状互斥（main 3 方法 / V0-01 2 方法 / i6-powers `PowerHost` 版）+ `CommandKind` 15 变体 + `Command::encode/decode` → A 的 `impl PowerHandler for SimSession`、`resolve_power_op`、`apply_world_command` 神力分支、`save.rs` 私有编码全部冲突/重复；建议以 `wb_sim::powers::PowerRuntime` 为唯一 `PowerService`，`SimSession` 只实现 `PowerHost`。
- **V0-03 / V0-06 / V0-17**：A 的 WSIM 回放型段 16 与 V0-03 真实分段是两套；`SimSession` 状态不透明（A-P1-4）阻塞 V0-03 编码与 V0-17 `SimChronicle`；B 的 `InitialFauna`/`BootstrapContent` 需迁移到 V0-06 `FaunaState`；`SimView` 需覆盖 `entity_ext`。
- **`feat/i6-realdriver`（未提交 worktree）**：与 A 新增的 `wb_headless/src/real_driver.rs` 同名，应以 A 的 `RealDriver`（包装 `SimSession`）为准收编，避免第二套循环。
- **main 推进**：审校期间 main `46f4fda → 6e43b77`，A 冲突面 1→3 文件（B 仍 0）；合并前以最新 main 复核。

**合并建议**：先 B（0 冲突，顺手修 B-P1-1/2）→ 再 A（3 处并集 + `session/mod.rs` 并集），或同批；V0-01 合入前先处理 A 的 `PowerHandler::apply`。合并后立即派发 V0-02 收口（`from_bootstrapped` + `GameSession` + `PowerRuntime/PowerHost` + `commit_tick` + `WeatherSystem` + wheel/AUTO_SAVE + SettlementId 1 基 + `SimView` 快照化 + `entity_ext`）。
