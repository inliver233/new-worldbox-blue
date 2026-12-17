# 独立审校报告：`feat/arch-sim-composition-root` + `feat/v0-05-session-bootstrap`（task `review-simroot-bootstrap`）

> **审校对象 A**：分支 `feat/arch-sim-composition-root` @ `050fb27`（worktree `E:/新worldbox项目调查/game-worktrees/arch-sim-composition-root`；基线 `main @ 6164961`；`git diff --stat 6164961 050fb27`：20 文件 / +4988 −179；`crates/wb_api/src/{sim.rs,lib.rs}`、`crates/wb_sim/src/session/{mod,host,tick,systems,view_source,save}.rs`、`crates/wb_sim/src/{lib,command}.rs`、`crates/wb_headless/src/{driver,real_driver,sim_save,cli,lib,runner,toy}.rs`、`crates/wb_sim/tests/session_root.rs`、`crates/wb_headless/tests/sim_driver.rs`、`docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`）。
> **审校对象 B**：分支 `feat/v0-05-session-bootstrap` @ `4efbb70`（worktree `E:/新worldbox项目调查/game-worktrees/v0-05-session-bootstrap`；基线 `main @ d7f7d78`；`git diff --stat d7f7d78 4efbb70`：6 文件 / +2660 −0；`crates/wb_sim/src/session/{mod,bootstrap}.rs`、`crates/wb_sim/src/lib.rs`、`crates/wb_sim/tests/bootstrap.rs`、`crates/wb_sim/examples/bootstrap_bench.rs`、`docs/V0_05_SESSION_BOOTSTRAP_REPORT.md`）。
> **审校时 `main` 头**：`6e43b77`（审校期间 main 从 `46f4fda` 推进到 `6e43b77`，合入 i5-atlas / i3-wbnet / m1-gen-spinup-preview；合并风险按 `6e43b77` 实测，并注明 `46f4fda` 快照差异）。两 worktree 审校结束时 `git status --short` 均为空（只读）。
> **权威依据**：`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（V0-01/02/03/05/06/07/08/17 行、§2、§3.1–§3.2 端口/数据流）、`CONTRACTS-R0.md` v0.3.2 + §8 v0.4 候选（V04-01…10/CE/R/ARENA、§8.1–8.4）、`ARCHITECTURE_LAYERING_GUIDELINES.md`（G1–G12、§7 反模式）、`synthesis/qa/arch-layering-u38.md`（P0-1 契约空转/无组合根、P1-4）、`synthesis/qa/arch-layering-u38-SUMMARY.md`、`synthesis/qa/impl-review-v0-01-wbapi-contracts.md`、`game-worktrees/v0-01-wbapi-contracts/docs/V0_01_WBAPI_CONTRACTS_REPORT.md`、`game-worktrees/i6-powers-handlers/docs/I6_POWERS_HANDLERS_REPORT.md`、两份分支实现报告。
> **审校方式**：只读审查全部新增/修改源码、测试、报告与 diff；对照 `wb_sim::{life,econ,ai,story,poli,wx,command,schedule,freq,budget}`、`wb_world::gen`、`wb_save`、`wb_api`、`wb_core` 真实 API；在各自 worktree 实跑 fmt/clippy/test（`-p wb_api -p wb_sim -p wb_headless` 与 `--workspace`）、`check_layering.mjs`、B 的 release 基准；创建临时 detached worktree 实测 `main + A + B`、再合 `v0-01` 的编译与测试，结束后已 `git worktree remove --force` 清理；未改分支源码、未合并、未改任何既有分支。
> **环境**：`rustc 1.100.1`（`E:\rust\cargo\bin`）；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`；审校目标目录 `E:\rust\target-review-simroot-{a,b}` 与 `E:\rust\target-review-simroot\merge`（审校后已清理，未写 C 盘）。

---

## 0. 结论与评分

| 分支 | 结论 | 可合并 | 评分 | P0 / P1 / P2 |
|---|---|---|---:|---|
| A `feat/arch-sim-composition-root @ 050fb27` | **有条件通过（Conditional Pass）** | **可合并**（P0=0；若 V0-01 先合入须先删 `PowerHandler::apply`，见 A-P1-2） | **7.5 / 10** | 0 / 7 / 14 |
| B `feat/v0-05-session-bootstrap @ 4efbb70` | **通过（Pass，附小修）** | **可合并**（P0=0；建议合并前/即修 `Instant` 越界与 Stress 截断） | **8.0 / 10** | 0 / 3 / 12 |

- **A 定位**：真正把 `wb_sim::SimSession`（别名 `Simulation`）落成组合根：聚合 `WorldMap` + `Scheduler` + `TimingWheel` + `CommandQueue` + `BudgetGuard` + `EditState` + 可插拔 `SimSystem`（内置 econ/life/poli/ai/story），7 个 `wb_api` trait 均有生产实现（其中 `PowerHandler` 仅最小占位），`SimDriver` 上移至 `wb_api::sim`，`wb_headless::RealDriver` 包装之并新增 `--driver sim|real`，`sim_save` 走 WBSeg 容器 + 段 16；35 个新测试有效，fmt/clippy/工作区测试全绿，`check_layering` P0=0。**核心缺口**：未实现 V0-01 的 `GameSession`（V0-01 未合，已知 open，已量化工作量 A-P1-3）；`commit_tick` 未来刻语义失效且被测试固化（A-P1-1）；`PowerHandler` 占位实现与 V0-01/i6-powers-handlers 三方冲突（A-P1-2）；内置系统状态不透明、无法注入 B 的 `BootstrappedState`（A-P1-4）；main 已有 `wb_sim::wx` 未接入（A-P1-5）；时间轮事件弹出即丢弃（A-P1-6）；`SimView` 为活视图非快照（A-P1-7）。
- **B 定位**：`wb_sim::session::bootstrap` 实现完整火种开局：站点选择（Top-16 + 全图补扫 + 贪心间距）、户/成人/配偶/Kin/需求、初始动物群（8 物种内置表）、Genesis/SettlementFounded/FoundHousehold 编年史事件、时间轮 AUTO_SAVE 预约、审计；17 个测试覆盖验收/确定性/边界/全海/孤岛/空白/压力/补扫/动物合法性；基准可复现（计数、站点坐标、指纹与报告逐项一致；本机复测 512² 255.8 ms / 1024² 944.8 ms，bootstrap 自身开销 6.6–8.4 ms，含 gen）。**问题**：`std::time::Instant` 进入 `wb_sim` 库路径被 `check_layering` 判 `LAY-CLK-01 [越界]`（B-P1-1）；Stress 抽象人口 `u16` 静默截断（B-P1-2）；`SettlementId` 1 基与 A/EconState 0 基不一致（B-P1-3，整合项）；`build_from_gen` 不校验尺寸/种子、物种表硬编码、400 硬编码等 P2。

**合并建议**：两分支可**同批/顺序合入**（实测 `main 6e43b77 + A + B` 仅 4 个并集可解冲突：A 3 处 + A/B 的 `session/mod.rs` add/add 1 处；合并树编译通过、`session_root` 21 + `bootstrap` 17 + `sim_driver` 6 全绿）。顺序建议：**先 B（0 冲突）→ 再 A（解 3 处并集冲突 + `mod.rs` 并集）**，或先 A 后 B；**V0-01 合入前必须先处理 A 的 `PowerHandler::apply`**（实测 E0407），并派发 V0-02 收口任务（`GameSession` impl、bootstrap 注入、wx 系统、PowerRuntime 适配、commit_tick、SettlementId 统一、时间轮 AUTO_SAVE）。

| 维度 | A 评分 | B 评分 | 简评 |
|---|---:|---:|---|
| ① 正确性 | 7.0 | 8.5 | A：8 阶段框架真实运行（1/4/7/8 有系统；2/3/5/6 占位），双实例/400 tick/save-restore 确定性可靠；扣分在 commit_tick、PowerHandler 占位、wx 未接、wheel 丢弃、SimView 活视图。B：算法与边界基本自洽；扣分在 Stress u16 截断、Instant 入库路径、build_from_gen 无尺寸校验。 |
| ② 接口一致性（A+B/V0-01/V0-02） | 6.0 | 8.0 | A：未实现 `GameSession`（已知 open，~300–450 LOC）；`SimSession` 不可注入 B 状态；settlement ID 基号不一致；`PowerHandler` 与 V0-01/i6-powers 冲突；`SimDriver` 仍为旧 u64 形状。B：导出无同名冲突；与 A 无调用关系（需整合胶水）；与 V0-01 `StartMode` 映射已在报告写明。 |
| ③ 分层/可维护性 | 8.0 | 7.5 | A：依赖方向 0 违规、`wb_api::sim` 上移合理、无反向依赖；`SimSystem` 偏胖/状态不透明。B：依赖方向正确；`Instant` 在库路径违反 `wb_sim` 文档不变量与 G7/§7 反模式。 |
| ④ 测试充分性/门禁 | 7.5 | 8.5 | A：35 新测有效，但 1 个测试固化错误 commit_tick 语义；缺 commit_tick/wx/wheel/Send/快照测试。B：17 测覆盖广；缺 adults≠2、fauna_scale=0、stress 大值、build_from_gen 不匹配、1024² 双跑、wheel 内容对比。 |
| ⑤ 报告/数字一致性 | 8.5 | 9.0 | A：35 测试、7 trait、哈希域/字段核对一致；"未来 wx 合入后"已过时（main 已合 wx）；`wb_sim` 报告"不依赖 wb_data"不准确（编译边仍在）。B：API/公式/常量/事件号/指纹全部核对一致；基准复跑一致（主机负载差异已解释）。 |
| ⑥ 合并风险 | 8.0 | 9.5 | A：main 6e43b77 下 3 文件文本冲突（均并集）；V0-01 合并触发 E0407；i6-powers 触发 CommandKind/编码冲突。B：main 0 冲突；仅与 A 的 `session/mod.rs` add/add。 |
| **总评** | **7.5 / 10** | **8.0 / 10** | A 可合并为 V0-02 前置组合根；B 可合并；两者合并后需 V0-02 整合收口。 |

---

## 1. 正确性（维度 ①）

### 1.1 A：`SimSession::step_one`/tick 是否真实驱动 8 阶段 — **PASS（附 P1-5/P1-6）**

- 调度链真实：`step()`（`crates/wb_sim/src/session/tick.rs:38-185`）→ `Scheduler::run_tick`（`tick.rs:103`）→ `SessionExecutor::run`（`tick.rs:296-312`）在每阶段首个到期条目上执行 `run_command_phase()`（仅 `Phase::Command`）与该阶段注册的 `SimSystem`；阶段序 `Command→Environment→Perception→Planning→Adjudicate→Move→Cycle→Event` 由 `wb_core::sys::Phase` 固定。
- **真正接入的系统**：Phase 4 `AiSystem`（`planning_phase_step`，`systems.rs:365-387`）；Phase 7 `EconSystem`(order10)/`LifeSystem`(20)/`PoliSystem`(30)（`systems.rs:163-199, 242-280, 309-341`）；Phase 8 `StorySystem`（`tick_story`，`systems.rs:408-435`）；Phase 1 命令/时间轮（`tick.rs:218-262`）。**仍是占位**：Phase 2 Environment（无 `wx` 天气/灾害系统）、Phase 3 Perception、Phase 5 Adjudicate、Phase 6 Move 均无注册系统；`ecol`/寻路未接。
- 关键复核：`Scheduler::from_builtin()` 中 `Stagger::IdMod|Hash(_)` 的条目 `system_due` 恒真（`freq.rs:790-801`），Phase 7 全部为 stagger 条目（无 period-1），故每 tick 都有到期条目，Life/Econ/Poli 每 tick 确实被调用（不是 4/10/40 周期才跑）。`due_systems` 统计的是到期调度条目数（~68/tick，含不实际干活的条目），不是系统数（语义差异见 A-P2-11）。
- **确定性**：双实例 60 tick `StepOutcome` 逐字段相等（`session_root.rs:133-153`）、400 tick 双实例哈希一致且 `state_hash@50`/`world_hash@400` 缓存行为符合断言（`session_root.rs:156-177`）、`save→restore→续跑` 60→100 tick 逐 tick `StepOutcome` 与哈希一致（`session_root.rs:471-508`）、pending 命令/神力保留（`:511-530`）。`compute_state_hash`（`host.rs:860-903`）用 `wb_core::blake3` 唯一实现，域分隔 `WB-SIM-WORLD-v1`/`WB-SIM-TERRAIN-v1`/`WB-SIM-PART-v1`，terrain 12 列 16 B/格与报告一致。
- **命令队列结算**：阶段 1 按 `seq` 升序 drain（`tick.rs:250-261`），幂等去重（`host.rs:733-762`，`command.rs:260-267`）、重复提交不重复生效（`session_root.rs:263-280`）、非法 `seq=0`/过去 tick/神力参数拒绝（`:283-329`）。**缺陷**：未来 `commit_tick` 不过滤（A-P1-1）。
- **budget 降级**：每到期条目 1 单位、每系统 1 单位；预算不足 `defer` 并跳过（`tick.rs:271-275, 298-302`），双实例确定性一致（`session_root.rs:533-550`）。缺陷：`over_budget` 在恰好用满时也为真、`break` 后同阶段剩余系统欠计（A-P2-8）。
- **`PowerHandler` 最小实现**：`preview` 只回 `(tick, revision)`；`resolve` 只校验边界/半径≤32/强度≤1000/Drag 终点（`host.rs:1061-1102, 1126-1162`）；`apply` 暂存 `PowerOp` 到 `pending_powers` 并立即回 `Applied{affected=cells.len()}`，下一 tick 阶段 1 自动分配 seq 入队，再由 `apply_world_command`（`tick.rs:316-362`）对所有神力一律 `world.set_moist(+inc)` + `FxKind(1)` + `Receipt::Applied{affected=变化格数}`。**所有 `PowerId` 行为相同**，与 `wb_world::edit::EditState`（已持有但未用）无关。这是明确占位，但与 V0-01/i6-powers-handlers 冲突（A-P1-2）。

### 1.2 A：7 个 trait 实现是否名副其实 — **PASS（附 P1-2/P1-7）**

| trait | 实现 | 复核结论 |
|---|---|---|
| `WorldView` | `SimView`（`view_source.rs:119-164`） | `tile` 12 列镜像 `TerrainBase`（越界零值）；`entity`/`in_rect`/`in_radius` 按 PermId 升序；`settlement_summary` 二分；`visible_chunks` 行主序全块。**但** `SimView` 持 `Arc<RwLock<WorldMap>>` 实时读（A-P1-7），`entity`/`in_rect` 线性扫描。 |
| `ViewSource` | `SimSession`（`view_source.rs:166-182`） | `snapshot(_tick)` 忽略 tick 返回当前；`frame_delta(since)` 仅 `prev_seq == since` 返回否则 `None`（符合"调用方取全量"）；`epoch` ✓。 |
| `PowerHandler` | `SimSession`（`host.rs:1126-1162`） | 最小占位；`apply` 双重回执/口径不一（A-P1-2）。 |
| `HookHost` | `SimSession`（`host.rs:1104-1124`） | `emit_intent` 入队可取走；`emit_command` 走 `apply_command` 失败计 `system_errors`；`rng(purpose)` = `stream(seed, SCRIPT, 0, tick, purpose)` 确定性 ✓。 |
| `SectionWriter` | `SectionBuffer`（`save.rs:52-97`） | 生产实现（收集 `(id,payload)`，`get/sections/into_sections`）✓。 |
| `SnapshotSource` | `SimSession`（`host.rs:1164-1177`） | `encode_snapshot` = `save_bytes`（WSIM 回放型），`content_hash`/`rule_hash` 来自 `SimMeta` ✓。 |
| `SaveSectionProvider` | `SimSession`（`host.rs:1179-1195`） | `write_sections` 写段 16；`read_section(16)` 重建替换 self；未知段忽略 ✓。 |

- `wb_headless::RealDriver`（`real_driver.rs`）：包装 `SimSession`，`--driver sim|real` 走之，默认 `toy`；`SetSpeed/Pause/Resume` 仅改会话控制不入哈希（`real_driver.rs:163-193`，测试 `:416-434`）；其余场景命令按类型映射 `PowerOp`（`:75-107`），未知类型记 `CommandIgnored`；`SimInitError` 不 panic（`:142-157`）。
- `wb_headless::sim_save`（`sim_save.rs`）：`WorldMeta` 由 `SimMeta` 映射 + `SaveBuilder` 写 18A/段 16；`load_session_bytes` 做容器/段校验 + `restore_from_bytes` + `content_hash`/`seed` 比对；文件 I/O 仅宿主层 ✓；字节损坏/截断拒载测试通过（`sim_driver.rs:78-102`）。

### 1.3 B：bootstrap 正确性 — **PASS（附 B-P1-1/2/3、P2）**

- 站点选择（`bootstrap.rs:703-767`）：目标数 `target_site_count` 仅依赖 `(seed, site_range)`（`:540-553`），与面积无关；候选过滤可站立（`water==0 && !is_water_biome`）并按 `(score desc, cell asc)`；不足目标时补扫 Top-256（`:666-687`，打分镜像 gen 步骤 16）；贪心切比雪夫间距 ≥ `min_site_spacing`（`:643-664`）；不足退化、0 处 `NoHabitableSite{mode, land_cells}`（`:740-746`）。
- 户/成人（`:1045-1219`）：`find_standable_near` 环内行主序（`:568-594`）；每户 3–6、每成人 2；性别/年龄/寿命/需求区间与报告一致；`born_tick=-(age×400)` 负值符合 `Person::age` 约定（`roster.rs:280-282`）；需求语义核对无误（`hunger 200..=600` 偏饱、`energy 3000..=4096` 充沛、`social 1800..=2600` 中等）；配偶互指 + Spouse 双向边；额外成人 Kin 双向边；`create_household` 回填 `home`；`life.audit()` 通过。
- 事件：`Genesis`（flags fact_auto+GENESIS+WORLD，args[seed低32,mode,site_count]；第 4 参 household_count 未写，已登记 open，B-P2-5）、每站点 `SettlementFounded`（args[households,adults]）、每户 `FoundHousehold`（actors House+Founder）；事件总数 = 1+S+H（测试 `:456-459`）。
- 动物群（`:920-995`）：8 物种表与栖息群系；陆生可站立/水生 `water>0`；火种模式优先站点切比雪夫半径 20 内、不足回退全图；`stream(seed, IGNITE, species_idx+1, 0, SALT_FAUNA_PICK)` + 线性探测去重；id 单调；`site` ≤32 格最近站点；测试逐只校验合法性（`tests/bootstrap.rs:505-539`）。
- 模式：Normal/Blank/Stress 行为与报告一致；Stress 抽象人口单列、不进 `alive_count`（测试 `:252-272`）。
- 时间轮（`:1525-1536`）：`auto_save_period=400`、`horizon=4000` → 10 条 `WHEEL_KIND_AUTO_SAVE` 逻辑项，`pop_due(399)=0/400=1/4000=9`（测试 `:443-452`）。
- 确定性：所有随机来自 `wb_core::stream(WorldSeed(seed), SystemId::IGNITE, entity, 0, salt)` 五元组；无 HashMap 迭代序、无浮点裁决、无墙钟入状态（`Instant` 只进 `BootstrapTimings`，`deterministic_eq` 排除）；512² 双跑逐人/逐事件/各子系统哈希一致（测试 `:152-191`）；基准 3 次指纹一致（复跑确认）。
- 边界：全海 `Err(NoHabitableSite{land_cells:0})`；孤岛 1 处；三隔离岛 3 处且两两间距 ≥24；64² 可启动；非法配置/尺寸/海平面错误清晰；`enable_sites=false` 补扫退化双跑一致（测试 `:277-500`）。
- **缺陷**：Stress 单组 `u16` 截断（B-P1-2）；`build_from_gen` 不校验世界尺寸/种子（B-P2-1）；`SettlementId` 基号与 A/Econ 不一致（B-P1-3）。

### 1.4 基准数字复核（B 报告 §9） — **通过（数字可复现，差异为主机负载）**

- 本机复跑 `cargo run --release -p wb_sim --example bootstrap_bench --locked`（`CARGO_TARGET_DIR=E:\rust\target-review-simroot-b`）：
  - 512² seed 3271：`sites=4 households=18 adults=36 animals=76 events=23 chronicle=23 wheel=10 land_cells=138820`，指纹 `0xe242e07bd755c80d`，3 次 `identical`；median `gen=247.6ms spawn=0.1ms fauna=1.4ms runtime=0.7ms total=255.8ms`（报告 226.9 ms）。
  - 1024² seed 3271：同计数，`land_cells=568857`，站点 `(109,240)/(263,251)/(215,299)/(11,147)`、`households 6/5/3/4`、`adults 12/10/6/8`、score `160/160/160/159`，物种计数 `[12,4,16,8,16,8,8,4]`，指纹 `0x9db798fb54189544`，3 次 `identical`；median `gen=936.4ms spawn=0.1ms fauna=5.8ms runtime=0.7ms total=944.8ms`（报告 1192.2/1223.8 ms）。
- 结论：**计数、站点、指纹与报告逐项一致**；`total_us` 含 gen（`build_inner:1563-1570` `gen_us + elapsed(total_start)`，`total_start` 在 gen 后），bootstrap 自身开销 = 944.8−936.4 ≈ 8.4 ms（含 `count_land_cells`），与报告"6.8 ms（fauna 6.0 + spawn 0.1 + runtime 0.7）"一致。报告 1223.8 ms 与本次 944.8 ms、以及 I6 报告 695.5 ms 的差值全部来自 gen（release 下 `wb_world` 保留 `overflow-checks=true` + 主机负载）；报告已如实写"本机本次负载下 1.19 s"，**无虚报**。

---

## 2. 两者合并后的接口一致性（维度 ②）

### 2.1 A + B 实测合并（`main 6e43b77 + A + B`，临时 detached worktree，已清理）

- **冲突**：A 对 main 3 处（`crates/wb_headless/src/cli.rs` 2 处：import 并集 + `List` 输出行；`crates/wb_headless/src/lib.rs` 1 处：`pub use driver` 与 `gen_progress` 并集；`crates/wb_sim/src/lib.rs` 1 处：`wx` re-export 与 A 的 `use` 行并集）；B 对 main **0 冲突**；A+B 之间 **1 处 add/add**（`crates/wb_sim/src/session/mod.rs`，并集：A 的 `host/save/systems/tick/view_source` + B 的 `pub mod bootstrap` 与 re-export）。全部为机械并集，无逻辑冲突。
- **编译/测试**：合并树 `cargo check -p wb_api -p wb_sim -p wb_headless --all-targets --locked` 通过（0 error）；`cargo test -p wb_sim --test session_root --test bootstrap` → 21 + 17 全绿；`cargo test -p wb_headless --test sim_driver` → 6 全绿。
- **同名冲突**：无。A 导出 `SimConfig/SimSession/Simulation/SimStep…`（`SimConfig/SimSession/SimSystem/SimContext/SimError/SimMeta/SimStats/StepOutcome/SimView/SimViewSource/SectionBuffer/{Ai,Econ,Life,Poli,Story}System`）；B 导出 `BootstrapConfig/BootstrapMode/BootstrapReport/BootstrapTimings/BootstrappedState/BootstrapContent/BootstrapError/SessionBuilder/InitialFauna/AnimalSpawn/FaunaSpecies/FaunaDiet/FireseedSite/...`；`bootstrap` 函数名与模块名同处但 Rust 合法。
- **但两者目前互不调用**（接口未打通，A-P1-4）：A 的 `SimSession::new/from_gen_output/from_world` 自行 `generate` 并按 `SimConfig` 新建内置系统（`host.rs:368-514`），内置系统构造函数只收标量、状态私有（`systems.rs:145-161, 202-240, 344-363, 390-406` 仅 `new` + 只读 `state()`），无 `from_state`/下钻，**无法把 B 的 `BootstrappedState.{gen_output,life,ai,story,econ,wheel,fauna}` 注入 `SimSession`**；B 的 `wheel`（10 条 AUTO_SAVE）即使注入也会被 A 的 `pop_due` 丢弃（A-P1-6）；B 的 `scheduler` 与 A 自建同源（`Scheduler::from_builtin()`），无害；B 的 `InitialFauna` 在 A 中无消费者/无 `WorldView` 投影（V0-06 前需 `FaunaSystem` 或会话字段）。
- **参数/默认不一致（整合时统一）**：A `SimConfig` 默认 `persons=64`、`settlements=1`、`think_period=1`、`AiSystem::new` 强制 `n_slots=max(n_actors,16)`；B 用 `adult_count`（36）、`site_count`（4）、`think_period=5`、`n_slots=adult_count.max(1)`（B-P2-8）；A 默认 `LifeSystem::new` 随机投放（不查可站立/水体、`born_tick=0` 全员 0 岁、lifespan=70，`systems.rs:211-233`）只能作夹具，真实开局必须走 B 的 `SessionBuilder`。
- **`SettlementId` 基号**：B 用 1 基（`bootstrap.rs:1068, 1206, 1238`），A `EconSystem::snapshot_settlements` 用 0 基（`systems.rs:188-193` ← `econ/state.rs:92` `Settlement::new(i as u16)`）；R0 `C-01/W-03` 约定 `settlement_owner 0 = 无`（1 基更合理）。合并后 `person.settlement = 1..=4` 与 Econ 聚落 `0..=3` 对不上（B-P1-3 / A-P2-3）。

### 2.2 与 V0-01 `GameSession`/`SessionConfig`/`ChronicleView` 的衔接 — **未实现（已知 open，已量化）**

- **实测**：把 `feat/v0-01-wbapi-contracts @ 45353a2` 合入 A+B 树：文本冲突仅 `wb_api/src/lib.rs`（并集可解）；但 `cargo check` 失败 1 处：`error[E0407]: method 'apply' is not a member of trait 'PowerHandler'`（A `host.rs:1143`；测试 `session_root.rs:346, 356, 519` 亦调用 `handler.apply`）。V0-01 的 `PowerHandler` 只有 `preview`/`resolve`（`v0-01-wbapi-contracts/crates/wb_api/src/power.rs:157-168`）。
- **A 的 `SimSession` 未实现 `wb_api::session::GameSession`/`SessionDriver`/`SessionSaveSource`**（报告 §8 已列）。逐项工作量量化（约 **300–450 LOC + 测试，1–2 人日**，不含 Chronicle/存档真实编码）：
  1. `config(&self) -> &SessionConfig`：需存 `SessionConfig`（或 `SimConfig` 扩展 `mode: StartMode`/`content_hash`）并做 `SessionConfig ↔ SimConfig/BootstrapConfig` 映射（`style u8↔Style`、`StartMode↔BootstrapMode`）；
  2. `tick(&self) -> Tick`：已有 `tick_value()`（`host.rs:536`），trait 方法转发即可；
  3. `phase(&self) -> SessionPhase`：需新增字段并在 `new/step/set_paused` 维护 `Preparing→Running↔Paused`；
  4. `step_one(&mut self) -> TickReport`：把 `StepOutcome` 映射为 `TickReport{tick=next_tick, due_systems, deferred, fx, events}`（注意 `due_systems` 语义差异 A-P2-11；`events` 来自 `drain_session_events` 缓冲）；
  5. `submit(&mut self, cmd) -> Receipt`：**签名冲突**——固有 `submit` 现返回 `Result<(), SimError>`（`host.rs:770-772`），V0-01 trait 要求 `-> Receipt`；建议删固有 `submit`（保留 `apply_command`），trait 实现提交时做纯 `resolve` 返回 `Applied{stale}`/`Refused` 并入队（V0-01 审校 P2-6 的"立即回执 vs 阶段 1 生效"需统一）；
  6. `drain_session_events(&mut self) -> Vec<SessionEvent>`：新增缓冲，在命令回执/`WorldCreated`/`Chronicle` 处填 `PowerUsed/PowerRefused/Chronicle/Notice`；
  7. `chronicle(&self) -> &dyn ChronicleView`：需 `SimChronicle` 包装 `StoryState`（V0-17）；当前 `StoryState` 被封在 `Box<dyn SimSystem>` 内不可取（A-P1-4），需 `SimSystem::as_any`/typed accessor 或状态上提；
  8. `save_source(&self) -> &dyn SessionSaveSource`：适配器实现 `meta() -> SaveMetaView` + `write_sections`（复用 `save_bytes`/`SectionBuffer`）；V0-03 再换真实分段；
  9. `SimSessionDriver` 实现 `SessionDriver::{new_session, restore_session}`（`restore_session` 需 V0-03 `LoadedSession`→WSIM 或真实段）；
  10. 删 `PowerHandler::apply` 与 `pending_powers` 链路（A-P1-2）。
- **V0-02 文档要求对照**：满足 `SimSession`/`SimView`/`SimViewSource`/`step_one`/`StateHash@50`/`world_hash@400`/`save_sections` 骨架/8 阶段调度/内置 5 系统；**未满足** `GameSession`（上）、`GenOutput` 元数据（只存 `SimMeta` 子集，无 stats/sites/regions；B 的 `gen_output` 合并后可用）、`step_weather`/`step_hazards`（wx 未接，A-P1-5）、bootstrap（B 提供但未接入，A-P1-4）。
- 与 V0-01 其他类型：`ChronicleView`/`ContentSource`/`SaveCodec`/`EntityExtView` 均未接（A 报告 §8 已列；`SimView` 未覆盖 `entity_ext`，V0-06 需要）；`SessionConfig.content_hash` 与 A `SimMeta.content_hash` 来源不同（A 来自 gen header 或 terrain 摘要，`host.rs:388, 416-439`），V0-04 内容包后需统一到 `ContentBundle.data_hash`。

### 2.3 与 V0-07 `i6-powers-handlers` 的 `PowerService` 关系 — **重复且冲突（A-P1-2 / 整合 I-5）**

- `feat/i6-powers-handlers @ b65b427` 已实现：`PowerHandler: Send + Sync`，`preview(&dyn WorldView, &PowerOp)` / `resolve(&dyn WorldView, &PowerOp, Tick)` / `apply(&self, host: &mut dyn PowerHost, op, tick) -> Receipt`（默认 `resolve→host.execute`），新增 `PowerHost` trait（`wb_api/src/power.rs:779-820`）；`wb_sim::powers::{PowerRuntime, PowerRegistry(52), handlers(12 示范+占位), state(冷却/充能/信仰/撤销), shape, registry}`（`wb_sim/src/powers/mod.rs`）；`PowerRuntime::step_command_phase(&mut CommandQueue, tick)` 消费阶段 1 命令；`CommandKind` 扩为 15 变体（`wb_api/src/command.rs:194-225`）并带 `Command::encode/decode`。
- A 的 `resolve_power_op`（`host.rs:1061-1102`）+ `apply_world_command`（`tick.rs:316-362`）+ `impl PowerHandler for SimSession`（`host.rs:1126-1162`）与之**功能重复**（都占阶段 1 `Power` 命令、都校验边界/半径/强度、都产 `Receipt`/`FxEvent`），但语义远弱（只写 `moist`、无冷却/撤销/事实/EditState、`PowerId` 无意义）；且三方 `PowerHandler` 形状互不兼容（main 3 方法 / V0-01 2 方法 / i6-powers `PowerHost` 版）→ A 的 impl 在任一方合入后都必须删/改。
- A 的 `save.rs` 私有 `Command` 编解码（`put_command/get_command`，`save.rs:342-372`）与 i6-powers 的 `Command::encode/decode` 重复；且对非 `Power` 变体写 tag 255、解码拒绝 255 → i6-powers 合入后含 `Pause/Step/Speed/Undo/AutoSave/...` 的 `command_log` 会产出**不可解码存档**（A-P2-1）；`apply_world_command` 对非 `Power` 一律 `Refused(NotAllowedInState)` 仍记日志并推进 `applied_through`。
- **整合建议**：V0-07 以 `wb_sim::powers::PowerRuntime` 为唯一神力核（对外可再包一层 `PowerService` 别名以对齐 V0 文档）；`SimSession` 持有 `PowerRuntime`（或通过 `SimSystem`/字段），实现 `PowerHost`（`view()/tick()/revision()/execute()/record_refused()`），阶段 1 改调 `PowerRuntime::step_command_phase(&mut self.commands, tick)` 并收集 `Vec<Receipt>`；删除 A 的 `resolve_power_op`/`apply_world_command` 神力分支/`pending_powers`；`PowerHandler` 只保留 `PowerRuntime` 的只读 `preview/resolve`；`save.rs` 复用 `Command::encode/decode`；`SimSession` 在 `apply_command` 中不再做神力校验（由 runtime 阶段 1 统一回执，或提交时调用 `PowerRuntime::resolve_op` 预校验）。

---

## 3. 分层 / 可维护性（维度 ③）

- **A**：
  - 依赖方向 0 违规：`wb_sim` 未新增 Cargo 依赖边（无 `wb_save`/`wb_headless`/`wb_render`）；`wb_headless::sim_save` 在宿主层调 `wb_save::{SaveBuilder, SaveReader, load}`（允许）；`wb_api::sim` 仅依赖 `wb_api::command::Command`；`check_layering --since 6164961` → `P0=0, WARN=12`（既有 hollow 4、pub 通配 6、allow 1、TODO 1，均非 A 新增的 P0）。
  - `wb_api::sim` 上移符合 `ARCHITECTURE_LAYERING_GUIDELINES.md` G2/§7 第 3 项；但形状是旧 `wb_headless` 适配契约（`init/step/state_hash()->u64/metrics`、`Sized`），非 G2 目标的 `SimDriver/SimControl`（`state_hash()->StateHash`、`view_source/power_handler/save_provider`），也未登记 R0 v0.4 候选（A-P2-6）；`SimDriver: Sized` 不可 `dyn`，`GameSession` 才是对象安全共享契约。
  - `wb_headless::driver` 保留重导出兼容 + `TraceEventJson` 扩展 trait（`TraceEvent::to_json` 需 import trait，ergonomics breaking，A-P2-13）；`ToyDriver` 未降级 `feature="fixtures"`（A-P2-5）；`runner::build_notes` 仍写 placeholder（A-P2-7）。
  - `pub` 面：新增 pub 均有 `///` 文档（`missing_docs` 风格一致）；`SimSystem` 12 方法偏胖且内置状态不可下钻（A-P1-4/A-P2-12）；`host.rs` 1199 行、`save.rs` 492 行接近/超过 G6 建议 800 行（host.rs 超）；`view_source.rs` 注释与 `mod.rs` 表一致。
- **B**：
  - 依赖方向 0 违规（`wb_sim` 无新依赖）；`check_layering --since d7f7d78` → `P0=0, WARN=5`，但新增 **`LAY-CLK-01`：`wb_sim/src/session/bootstrap.rs:58` 7 处 `Instant` [越界]**（B-P1-1），且违背 `wb_sim/src/lib.rs` 文档不变量"`Instant` 只出现在基准示例"；`wb_sim` 库路径无 `unwrap/expect/panic/std::fs/HashMap/浮点`（仅 `Instant`）。
  - `bootstrap.rs` 1598 行单文件超 G6 建议 800 行（可拆 `sites.rs`/`fauna.rs`/`people.rs`/`content.rs`，P2 维护性）；`pub` 面均有文档；`BootstrapContent` 硬编码 8 物种（B-P2-2，已登记过渡）。
  - `wb_sim::session` 模块文档（B 版）描述"当前只落地 bootstrap，V0-02 增量接入"，与 A 合并后需合并两段模块文档（并集解决时保留 A 的 trait 表 + B 的 bootstrap 说明）。

---

## 4. 测试充分性 / 门禁（维度 ④）

### 4.1 复跑结果（独立 target 目录）

| 检查 | A `050fb27` | B `4efbb70` |
|---|---|---|
| `cargo fmt --all -- --check` | 通过（exit 0） | 通过（exit 0） |
| `cargo clippy -p wb_api -p wb_sim -p wb_headless --all-targets --locked -- -D warnings` | 通过（0 warning） | `-p wb_sim` 通过（0 warning） |
| 目标 crate `cargo test --locked` | 通过：`wb_api` 15 单测 + 1 size_report；`wb_headless` 55 单测（含新 5 `real_driver`）+ 30 cli + 6 `sim_driver`；`wb_sim` 332 passed/3 ignored + 1 `pipeline_smoke` + 21 `session_root`；doc 1 | 通过：`wb_sim` 332 passed/3 ignored + 17 `bootstrap` + 1 `pipeline_smoke` |
| `cargo test --workspace --locked` | 通过（exit 0，0 failed） | 通过（exit 0，0 failed） |
| `node workspace/scripts/check_layering.mjs --path <wt> --since <base>` | P0=0，WARN=12（无 A 新增 P0） | P0=0，WARN=5（含新增 `LAY-CLK-01 wb_sim Instant 7 处 [越界]`） |
| 新测试计数核对 | 3 + 21 + 5 + 6 = **35** ✓（与报告一致） | **17** ✓（与报告一致） |
| release 基准 | — | 复跑一致（见 §1.4） |

### 4.2 测试有效性评估

- **A**：21 个集成测试覆盖面好且能区分错误实现：双实例逐 tick `StepOutcome` 相等、400 tick 节奏缓存、save→restore→续跑逐 tick 对拍、pending 命令/神力保留、重复 seq 幂等、非法命令拒绝（seq=0/半径/强度/越界/Drag 越界/过去 tick）、预算耗尽双实例一致、自定义系统注册/重名/移除、内置关闭、段 16 往返、篡改期望哈希/截断/空载荷拒载、`ViewSource` frame_delta seq 语义、`HookHost` 确定性。**假阳性 1 处**：`world_hash_changes_with_commands_and_submitted_commit_ticks`（`session_root.rs:674-692`）名为测试 commit tick，实际断言 `commit_tick=5` 的命令在 tick 1 即生效并让哈希变化（`assert_ne!(ha, hb)`），把 A-P1-1 的错误语义固化为通过条件；`builtin_systems_can_be_disabled_and_replaced` 名不副实（只测禁用）；`real_driver_maps_power_command_to_world_change` 只比哈希不同未直接断言 `moist` 变化（弱，但哈希含 terrain，非假阳性）。**缺失**：未来 commit_tick 等待、wx 阶段、wheel `pop_due` 事件处理、`SimSession: Send`/`Box<dyn GameSession>` 编译断言、快照语义（持有 `SimView` 跨 tick 后 `tile` 是否不变）、`from_world`、`entity_ext`、`SimConfig.ai_budget_units` 生效。
- **B**：17 测试覆盖验收（1024² seed 3271）、512² 双跑全字段比对、不同种子、64² 极小、空白/压力、全海、孤岛/三岛、出生点可站立、非法配置 6 类 + 生成错误 2 类、输出结构 + 时间轮 pop_due、补扫退化双跑、动物逐只合法性、户/关系/需求完整性、面积无关区间（0..64 种子 + 256²/512²）、不可站立候选过滤；均能区分错误实现（例如 `same_seed_two_runs_are_identical` 逐人比对 cell/home/partner/born/needs/sex 与逐事件）。**缺失**：`adults_per_household=1/3`（Kin 边未测）、`fauna_scale=0`、`auto_save_period=0`、Stress `>65535×sites` 截断、`build_from_gen` 尺寸/种子不匹配、1024² 双跑确定性（仅 512²）、两次构建 wheel 事件内容比对（只比 len/next_serial）、`Blank` 全海/0 动物、`Genesis` 第 4 参；`households_relations_and_needs_are_complete` 用 `site.adults / site.households` 整数除法（对默认 2 无影响）。

---

## 5. 合并风险（维度 ⑤）

- **对 `main`**：审校时 `main @ 6e43b77`。`git merge-tree --write-tree main 4efbb70` → **无冲突**（0 文件）；`main 050fb27` → **3 文件冲突**：`crates/wb_headless/src/cli.rs`（2 hunk：`use crate::gen_progress::…` vs `use crate::real_driver::RealDriver`；`List` 输出的 subcommands/drivers 行——保留 `gen-progress` 子命令 + A 的新 drivers 文案）、`crates/wb_headless/src/lib.rs`（`pub use driver` 与 `pub use gen_progress` 并集）、`crates/wb_sim/src/lib.rs`（`pub use wx::{…}` 与 A 的 `use` 注释行并集，保留 `pub mod session;` 与 `pub use session::{…}`）。均为并集可解；实测合并树编译通过、关键测试全绿。注：对 `46f4fda` 旧 main 仅 `wb_sim/src/lib.rs` 1 处冲突；main 在审校期间推进导致冲突面增加，合并前需以最新 main 再复核。
- **A 与 B**：仅 `crates/wb_sim/src/session/mod.rs` add/add 1 处（并集）；无逻辑/符号冲突；合并后仍需 V0-02 整合胶水（§2.1/§2.2）。
- **与 `feat/v0-01-wbapi-contracts @ 45353a2`**：文本冲突仅 `wb_api/src/lib.rs`（并集）；**编译冲突 1 处** `E0407 method 'apply' is not a member of trait 'PowerHandler'`（A `host.rs:1143`；测试 `session_root.rs:346/356/519` 用 `handler.apply`）→ 必须先删 A 的 `apply` 实现与 `pending_powers` 或 rebase 适配；另 V0-01 合入后 A 需补 `impl GameSession`（§2.2 工作量）。
- **与 `feat/i6-powers-handlers @ b65b427`**：`wb_api/src/power.rs` 的 `PowerHandler` 语义/签名不同（`PowerHost` 版）+ `CommandKind` 15 变体 + `Command::encode/decode` → A 的 `impl PowerHandler for SimSession`、`resolve_power_op`、`apply_world_command` 神力分支、`save.rs` 私有 `Command` 编解码均冲突/重复（§2.3）；`wb_sim/src/lib.rs` 两边都加 `pub mod`/`pub use`（并集）；`wb_sim/src/powers/` 与 A 的 `session/` 无文件重叠。建议合入顺序：**i6-powers 与 V0-01 的神力契约先裁决**（`PowerHandler` 最终形状 + 是否保留 `apply`），A 只做 `PowerHost`/`PowerService` 适配。
- **与 `v0-03-save-roundtrip`（分支当前 tip 与 V0-01 同 `45353a2`）**：A 的 `save.rs` WSIM 回放型段 16 与 V0-03 真实分段（5/7/8/11/14/16/18/18D）是两套；A 报告已承诺"保持 `SaveSectionProvider`/`SnapshotSource`/`sim_save` 公共签名不变替换"。风险：A `SimSession` 状态不透明（A-P1-4）使 V0-03 无法编码 `LifeState/StoryState/AiState/EconState`，需先做状态可访问/上提。
- **与 `v0-06-fauna-behavior`（`096e541`，未改 sim）**：B 的 `InitialFauna`/`AnimalSpawn`/`BootstrapContent` 需迁移到 `wb_sim::fauna::FaunaState`；A 的 `SimView` 需实现 `entity_ext`；`wb_sim/src/session/systems.rs` 与 `session/mod.rs`、`lib.rs` 可能并集冲突。
- **与 `v0-17-chronicle-feed`（tip 同 V0-01）**：需 `SimChronicle` 访问 `StoryState`（A-P1-4）；B 已写入 `Genesis/SettlementFounded/FoundHousehold` 三类 `HistoryEvent`（带 `place`/`actors`/`args`）可直接投影。
- **与 `main` 的 `wb_sim::wx`（已合 `096e541`）**：A 未注册任何天气/灾害系统（A-P1-5），合并后需补 `WeatherSystem`（Phase::Environment）+ `parts.weather` 映射；`wb_sim/src/lib.rs` 并集时保留 `wx` 导出。
- **其他在飞分支**：`v0-04-content-bundle`/`content-fix-lab` 改 `wb_data`/`content/`，不触及 `wb_sim::session`；`v0-14-input-script`/`v0-16-verify-scaffold` 与 `wb_headless` 可能并集（无直接重叠）；`i5-first-screen`/`i6-realdriver`（未提交 worktree）与 `wb_headless/src/real_driver.rs` **同名文件**：A 已新增 `real_driver.rs`，合并 `i6-realdriver` 时应以 A 的 `RealDriver`（包装 `SimSession`）为准，收编其场景/断言逻辑，避免第二套循环（A 报告 §8 已注明）。

---

## 6. 报告与实现 / 数字一致性（维度 ⑥）

- **A 报告（`docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`）**：35 测试（3+21+5+6）、7 trait 映射、8 阶段流程、哈希域/12 列/parts 映射、`StepOutcome` 字段、错误路径（`SimConfig` 校验/`apply_command` 拒绝/`restore_from_bytes` 空/损坏/篡改/未知段/`RealDriver` 失败）、`sim_save` 流程、`wb_headless --driver` 行为均与代码逐项核对一致。**不一致/过时**：§5.1/§8 写"未来 `wx`/`ecol` 合入后注册为 `SimSystem`"——`wx` 已在 main（`096e541`）合入，合并后并非"未来"；§10.5 "当前不依赖 `wb_data`"——`wb_sim/src/lib.rs:99` 仍保留 `use wb_data as _;` 编译边（报告意思应为"未实际使用"，措辞需改）；§1 "无 R0 类型冲突" 成立，但未登记 `wb_api::sim` 的 R0 v0.4 候选（V0-01 报告有登记）；§10.6 已自认 `build_notes` placeholder；§9 测试名单 21+6+5+3 全部与实测名一致。
- **B 报告（`docs/V0_05_SESSION_BOOTSTRAP_REPORT.md`）**：流程、公式（站点/户/性别年龄/需求/动物/模式/时间轮）、常量、API 列表、`EventKind` 编号（Genesis=77/importance 90、SettlementFounded=48、FoundHousehold=14 核对一致）、`GenParams::default()`=1024/3271/Watershed 核对一致、事件数公式 1+S+H、测试 17 名单与断言逐条核对一致、基准计数/站点坐标/指纹/3 次一致复跑逐项一致；`total_us` 含 gen 已注明；报告 1223.8 ms vs 本次 944.8 ms 为负载差异（gen 占 98–99%），bootstrap 开销 6.8 vs 8.4 ms 一致。**小项**：§3 "Genesis 77" 等无误；§11 #10 表述易混（B-P2-12）；§11 #2/#4/#7/#8/#9 均如实登记 open；未提及 `Instant` 触发的 `LAY-CLK-01` 门禁警告（B-P1-1）。

---

## 7. 问题清单（P0 / P1 / P2）

### 7.1 P0（阻塞合并）— **0（A：0；B：0）**

### 7.2 P1（合并后 / 下游消费前必须闭合）

**A 分支（7）**

| ID | 位置 | 问题 | 建议 |
|---|---|---|---|
| A-P1-1 | `wb_sim/src/session/host.rs:733-748, 750-761`；`wb_sim/src/session/tick.rs:250-261`；`wb_sim/src/command.rs:294-299`；`tests/session_root.rs:674-692` | 未来 `commit_tick` 语义失效：`apply_command` 只拒 `commit_tick < tick`，`drain_into` 不过滤 `commit_tick`，`commit_tick=5` 的命令在下一 tick 即生效；测试反过来把提前生效写成断言（`assert_ne!(ha, hb)`）。`CommandQueue` 模块文档已标 `(commit_tick, phase, priority, seq)` 排序为 TODO，但会话层直接暴露了错误行为，且与 `wb_net` 的 `commit_tick ∈ [from,to]`/`apply_batch` 语义冲突。 | 阶段 1 只消费 `commit_tick <= tick` 的命令（保留 pending 直到到刻；`drain_into` 增加 `now_tick` 过滤或会话层分拣）；补测试：`commit_tick=5` 在 tick 1..4 哈希不变、tick 5 生效；改写现有测试名称与断言。 |
| A-P1-2 | `wb_sim/src/session/host.rs:1126-1162`；`tick.rs:316-362`；`save.rs:342-372`；对照 `v0-01-wbapi-contracts/.../power.rs:157-168`、`i6-powers-handlers/.../power.rs:779-820`、`command.rs:194-225` | `PowerHandler` 占位与三方契约冲突：只写 `moist`、忽略 `PowerId`/`EditState`；`apply` 暂存 + 下 tick 第二份回执（双重回执，`affected` 口径不一）；V0-01 移除 `apply`（实测合并 `E0407`）；i6-powers 改为 `apply(&self, &mut dyn PowerHost, …)` + `PowerRuntime`；`save.rs` 私有 `Command` 编解码对非 `Power` 变体写 255、解码拒绝（i6-powers 15 变体后不可解码）。 | 删除 A 的 `resolve_power_op`/`apply_world_command` 神力分支/`pending_powers`/`impl PowerHandler`；阶段 1 改调 `PowerRuntime::step_command_phase`（V0-07 `PowerService`），`SimSession` 实现 `PowerHost`；`save.rs` 复用 `Command::encode/decode` 或补全变体；提交回执与阶段 1 回执二选一并文档化。 |
| A-P1-3 | `wb_sim/src/session/{host,tick,systems,view_source}.rs`；`wb_api/session.rs`（V0-01） | 未实现 `wb_api::GameSession`/`SessionDriver`/`SessionConfig`/`TickReport`/`ChronicleView`/`SessionSaveSource`（V0-01 未合，已知 open）。 | 按 §2.2 十项清单在 V0-01 合入后补 `impl`（~300–450 LOC + 测试）；`SimChronicle` 与 V0-17 协同；先加 `SimSystem::as_any`/typed accessor 或上提状态。 |
| A-P1-4 | `wb_sim/src/session/systems.rs:145-161, 202-240, 344-363, 390-406`；`host.rs:368-514` | 内置系统状态封装在 `Box<dyn SimSystem>` 且只有 `new`+只读 `state()`；`SimSession::new/from_gen_output/from_world` 只按 `SimConfig` 重建系统 → 无法注入 B 的 `BootstrappedState`（life/ai/story/econ/wheel/fauna），无法取 `&StoryState`/`&LifeState` 给 V0-03/V0-17；`LifeSystem::new` 随机投放不查可站立/水体、`born_tick=0`、lifespan=70 只能作夹具。 | 新增 `SimSession::from_bootstrapped(BootstrappedState, SimConfig)`（或 `from_parts`）+ `LifeSystem/AiSystem/StorySystem/EconSystem::from_state`（或 `SimSystem::as_any` 下钻）；`InitialFauna` 增 `FaunaSystem`/会话字段；真实开局一律走 `SessionBuilder`，`LifeSystem::new` 标注为夹具或删除。 |
| A-P1-5 | `wb_sim/src/session/systems.rs`（无 Weather）；`host.rs:459-479, 895-896`；main `wb_sim/src/wx/*`（`096e541`） | main 已合 `wb_sim::wx`（`WeatherState`/`step_weather`/`step_hazards` 14 灾害），A 未注册任何 Environment 系统，`parts.weather`/`parts.elements` 恒零；报告"未来 wx 合入后"已过时。 | 新增 `WeatherSystem`（`Phase::Environment`，order 10）包装 `wx::WeatherState`，`step` 调 `step_weather`/`step_hazards`，`state_hash` 映射 `parts.weather`，注册进内置系统；补测试断言天气阶段推进/哈希变化。 |
| A-P1-6 | `wb_sim/src/session/tick.rs:246-248` | 时间轮 `pop_due` 结果 `wheel_out` 被丢弃（仅计数 `wheel_events`）；B 预约的 10 条 `AUTO_SAVE` 合并后到期无任何效果，`StepOutcome` 不暴露事件内容。 | `StepOutcome` 暴露 `Vec<WheelEvent>`（或处理 `AUTO_SAVE` 置自动存档标志/发 `SessionEvent`）；补测试断言到期事件被处理。 |
| A-P1-7 | `wb_sim/src/session/view_source.rs:46-53, 97-116, 166-169` | `SimView` 持 `Arc<RwLock<WorldMap>>` 实时读，`snapshot(_tick)` 忽略 tick；跨 tick 持有的视图 `tick()` 旧值而 `tile()` 已变（非快照语义，与 V0-01 `snapshot(tick)`/`view()`"发布快照"契约不符）；`view()` 每次全量重建。 | Phase 8 末尾发布不可变快照（双缓冲/脏块拷贝/`Arc<SimView>` 持地形快照），或至少在 trait 文档与报告明确 `tile()` 为实时读、`tick()` 仅为投影时刻；补快照语义测试。 |

**B 分支（3）**

| ID | 位置 | 问题 | 建议 |
|---|---|---|---|
| B-P1-1 | `wb_sim/src/session/bootstrap.rs:58, 1250-1252, 1449-1520`；`wb_sim/src/lib.rs` 文档 | `std::time::Instant` 进入 `wb_sim` 库路径（7 处），`check_layering` 报 `LAY-CLK-01 非墙钟 crate 出现 Instant/SystemTime [越界]`；违背 `wb_sim` 根文档"`Instant` 只出现在基准示例"与指南 §7 反模式"库路径 Instant"（虽仅遥测、不入指纹/哈希）。 | 把计时移到 `examples/bootstrap_bench.rs`（外层包 `Instant`，或 `SessionBuilder::build_untimed` 返回无 timings 状态）；或 `#[cfg(feature="telemetry")]`/注入 `Clock`；`BootstrapTimings` 默认零、`build()` 不含 `Instant`。 |
| B-P1-2 | `wb_sim/src/session/bootstrap.rs:1235-1236`（对照 `validate:287-291`） | Stress 抽象人口按站点均分后 `u16::try_from(count).unwrap_or(u16::MAX)` 静默钳制：`validate` 允许 `stress_abstract_population <= 500_000`，单站点 `> 65535` 时 `report.abstract_population` 小于配置值且无错，`member_lo` 只推进 65535。 | `validate` 增加按 `site_count` 的上界（或把超额拆多组 `GroupAgent`），或超限返回 `Err(InvalidConfig)`；补 `stress_abstract_population=100_000`、`(1,1)` 边界测试。 |
| B-P1-3 | `bootstrap.rs:1068, 1206, 1238`；A `systems.rs:188-193`、`econ/state.rs:92`；R0 `C-01/W-03` | `SettlementId` 基号不一致：B 用 1 基（符合 R0 "0 = none"），A `EconSystem::snapshot_settlements` 暴露 0 基 `SettlementId(s.id)`；合并后 `person.settlement=1..=4` 与 Econ 聚落 `0..=3` 对不上，`SimView::settlement_summary` 报 0..=3。 | 统一 1 基：A `EconSystem::snapshot_settlements` 映射 `SettlementId(s.id+1)`（或 `EconState` 改 1 基），并改 `session_root.rs:215` 的 `SettlementId(0)` 断言；加跨模块一致性测试（person/group settlement 在 econ/poli/view 中存在）。 |

### 7.3 P2（可维护性 / 文档 / 测试 / 边界）

**A（14）**
1. **A-P2-1** `save.rs:346-365`：非 `Power` `CommandKind` 编码 tag 255 无负载、解码拒 255；`tick.rs:358-360` 非 Power 一律 `Refused(NotAllowedInState)` 仍记日志/推进 seq → 与 i6-powers 15 变体冲突（见 A-P1-2）。
2. **A-P2-2** `host.rs:87-88, 160-162` + `systems.rs:351-357` + `host.rs:473-477`：`SimConfig.ai_budget_units` 校验但从未使用，`AiSystem::new` 固定 `AI_WORK_UNITS_PER_TICK`。
3. **A-P2-3** `systems.rs:188-193`：0 基 SettlementId 与 B/R0 不一致（并入 B-P1-3 统一）。
4. **A-P2-4** `real_driver.rs:275-285`：`state_hash()` 每次全图 BLAKE3（1024² ≈ 12 MB/次）且截断 8 字节；`--dual` 每 tick 调两次（`runner.rs:382-384`），与 V0-08 `StateHash` 32B 口径不符 → 缓存 `state_hash()/world_hash()`，V0-08 返回完整 `StateHash`。
5. **A-P2-5** `cli.rs:851-854`、`toy.rs`：`ToyDriver` 仍为默认且公开，未按 arch-p0-sim-kernel A2/G7 降 `feature="fixtures"`/examples。
6. **A-P2-6** `wb_api/src/sim.rs`：`wb_api::sim` 未登记 R0 v0.4 候选；`SimDriver: Sized` 非对象安全、`state_hash()->u64`、缺 `view_source/power_handler/save_provider`，与 G2 目标 `SimDriver/SimControl` 不同（仅完成上移）。
7. **A-P2-7** `runner.rs:541` 对 `--driver sim` 仍输出 "placeholder driver; real wb_sim adapter pending"；`real_driver.rs:206-211` `CommandQueued` detail 把自增后的 `sim.next_command_seq()` 打成 `power={}`（诊断字段错位）。
8. **A-P2-8** `tick.rs:152` `over_budget = deferred>0 || budget.is_exhausted()`：恰好用满也报超预算；`tick.rs:271-275` 预算不足 `break` 跳过同阶段其余系统且只计 1 次 defer。
9. **A-P2-9** `host.rs:823-826` `state_tick/world_tick == u64::MAX` 死条件；`host.rs:1197-1199` `_assert_sim_driver_bound`、`real_driver.rs:390-392` `let before=…; let _=before;`、`real_driver.rs:326-330` `commands_total` 只写不读，死代码。
10. **A-P2-10** 存档恢复细节：`host.rs:945-1002` 不恢复 `view_state.seq`（恢复后 frame_seq 从 1 重计）、`epoch` 在哈希校验后才赋值（epoch≠1 必拒载）、不恢复 `hook_intents/speed/paused/step_pending/stats`；`sim_save.rs:63` highwater 全零；`sim_save.rs:91-111` 未比对 `saved_meta.tick` 与恢复 tick。
11. **A-P2-11** `tick.rs:297` / `StepOutcome.due_systems` 为到期调度条目数（~68/tick），非 V0-01 `TickReport.due_systems`"到期并执行的系统数"（5）；映射时需换算/改名。
12. **A-P2-12** `systems.rs:69-138` `SimSystem` 12 方法偏胖；`view_source.rs:124-152` `entity/in_rect/in_radius` 线性扫描（V0 规模可接受，V1 需索引）；`host.rs` 1199 行超 G6 800 行建议。
13. **A-P2-13** 文档小项：报告 §10.5 "不依赖 wb_data"（编译边仍在 `lib.rs:99`）；`save.rs:4` "LEB128 无关"表述；`TraceEventJson` 使 `TraceEvent::to_json` 需显式 import（外部 ergonomics breaking）。
14. **A-P2-14** 测试缺口：无未来 commit_tick 等待、无 wx 阶段、无 wheel 事件内容、无 `SimSession: Send`/`Box<dyn GameSession>` 断言、无 `SimView` 快照语义、无 `from_world`、`builtin_systems_can_be_disabled_and_replaced` 未测替换、`world_view` 只测 1 格部分列。

**B（12）**
1. **B-P2-1** `bootstrap.rs:1460-1463`：`build_from_gen` 不校验 `gen_out.world` 尺寸/种子与 `cfg.worldgen` 一致，报告 `size/seed` 与真实世界/RNG 可能不一致。
2. **B-P2-2** `bootstrap.rs:410-512`：8 物种表硬编码 Rust（G9；已登记 V0-04 前占位，V0-04 须替换并加映射）。
3. **B-P2-3** `bootstrap.rs:1097`、`tests/bootstrap.rs:569`：硬编码 `400` tick/年，应使用 `TICKS_PER_YEAR`。
4. **B-P2-4** `bootstrap.rs:1207-1212`：`SettlementFounded` 用 `ActorRole::Subject` + `PermId::from_raw(settlement.raw())`，raw 与 PersonId 同空间（person 1 与 settlement 1 同为 raw 1）；建议专用 role 或按 EventKind 解释。
5. **B-P2-5** `bootstrap.rs:1496-1504`：`Genesis` 第 4 参 household_count 未写（已登记 open）；V0-17 模板若引用会读 0。
6. **B-P2-6** `bootstrap.rs:1524`：Blank 模式 `EconState::new(seed,1,0)` 仍建 1 个 0 人口聚落（已登记 open），与 `site_count=0` 不一致。
7. **B-P2-7** `bootstrap.rs:987`：水生动物 `cell.layer` 用 `Layer::Ground`（鱼在 `water>0` 格）。
8. **B-P2-8** `bootstrap.rs:1523`：`think_period=5`/`n_slots=adult_count.max(1)` 与 A 默认（1/`max(n,16)`）不一致，整合时统一为配置项。
9. **B-P2-9** `bootstrap.rs:940-948`：Blank×`fauna_scale` 最大 4096 倍，2048² 下单物种目标可达 1.6 万，全图扫描×8 物种 + BTreeSet 探测可能明显耗时；建议钳制总量/粗采样。
10. **B-P2-10** `bootstrap.rs:708`：`select_fireseed_sites` 连带校验 `worldgen` 且不校验 `world` 尺寸与 `cfg.worldgen.size`；`bootstrap.rs` 1598 行超 G6 建议拆分。
11. **B-P2-11** 测试缺口：`adults_per_household=1/3`、`fauna_scale=0`、`auto_save_period=0`、Stress 大值截断、`build_from_gen` 不匹配、1024² 双跑、wheel 事件内容比对、Blank 全海/0 动物；`households_relations_and_needs_are_complete` 整数除法。
12. **B-P2-12** 报告 §11 #10 表述易混；未记录 `LAY-CLK-01` 门禁警告；`InitialFauna` 水生 `Layer` 未说明。

---

## 8. 整合建议（面向主进程裁决）

1. **合并顺序**：先合 **B**（对 `main 6e43b77` 0 冲突；建议顺手或合并即修 B-P1-1 `Instant` 越界、B-P1-2 Stress 截断）→ 再合 **A**（解 `cli.rs`/`wb_headless/lib.rs`/`wb_sim/lib.rs` 3 处并集 + `session/mod.rs` 并集），或同批合并；**V0-01 合入前必须先处理 A 的 `PowerHandler::apply`**（删 impl + `pending_powers` + 改 2 测试），否则编译失败（实测 E0407）。
2. **V0-02 收口任务（合并后立即派发，A+B+main 基础上）**：
   - `SimSession::from_bootstrapped`（注入 B 的 `gen_output/life/ai/story/econ/wheel/fauna`）+ 系统 `from_state`/状态访问器（A-P1-4）；
   - `impl wb_api::session::GameSession + SessionDriver`（V0-01 合入后；§2.2 十项，~300–450 LOC）；
   - 神力改 `PowerRuntime`/`PowerService` + `PowerHost`（A-P1-2）；`save.rs` 复用 `Command::encode/decode`；
   - `commit_tick` 过滤 + 测试改正（A-P1-1）；`WeatherSystem`（A-P1-5）；时间轮事件/AUTO_SAVE 处理（A-P1-6）；`SettlementId` 统一 1 基（B-P1-3/A-P2-3）；`SimView` 快照化（A-P1-7，可与 V0-10 协同）；`entity_ext`（V0-06）。
3. **R0/契约登记**：`wb_api::sim::{SimDriver,SimParams,StepReport,TraceEvent}` 与 `wb_api::sim::SimDriver::Command` 登记 R0 v0.4 候选；注明 `SimDriver` 为无头/CLI 适配、V0 共享契约以 `GameSession` 为准（G2 的 `SimDriver/SimControl` 形状待 V0-01 后裁决）。
4. **V0-07 与 `i6-powers-handlers`**：以 `PowerRuntime` 为唯一 `PowerService`（可 `pub type PowerService = PowerRuntime` 或薄封装对齐文档）；`PowerHandler` 最终形状以 i6-powers 的 `PowerHost` 版为准（`Send+Sync` + `apply(&mut dyn PowerHost)`），V0-01 报告 §3 `V04-V006` 的"只读 preview/resolve"描述需与 i6-powers 合并裁决后统一更新；`SimSession` 只实现 `PowerHost`，不再自行实现 `PowerHandler`。
5. **V0-03/V0-17/V0-06 协同**：V0-03 真实分段编码需 `SimSession` 暴露 `LifeState/EconState/AiState/StoryState`（与 A-P1-4 同一改造）；V0-17 `SimChronicle` 同源；V0-06 接 `InitialFauna→FaunaState` 与 `SimView::entity_ext`；V0-08 `RealDriver` 改用 `GameSession` + 完整 `StateHash`（A-P2-4）。
6. **B 的报告/文档**：合并时把 `BootstrapTimings` 移出库路径后更新报告 §2/§5/§9；`SettlementId` 约定写入 `session/mod.rs` 模块文档。

---

## 9. 复核命令与证据

- A：`cd game-worktrees/arch-sim-composition-root`，`CARGO_TARGET_DIR=E:\rust\target-review-simroot-a`：`cargo fmt --all -- --check`（0）；`cargo clippy -p wb_api -p wb_sim -p wb_headless --all-targets --locked -- -D warnings`（0）；`cargo test -p wb_api -p wb_sim -p wb_headless --locked`（全绿）；`cargo test --workspace --locked`（exit 0）；`node workspace/scripts/check_layering.mjs --path <wt> --since 6164961 --no-baseline`（P0=0，WARN=12）。
- B：`cd game-worktrees/v0-05-session-bootstrap`，`CARGO_TARGET_DIR=E:\rust\target-review-simroot-b`：`cargo fmt --all -- --check`（0）；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings`（0）；`cargo test -p wb_sim --locked`（335 lib 332+3 ignored、bootstrap 17、pipeline_smoke 1）；`cargo test --workspace --locked`（exit 0）；`cargo run --release -p wb_sim --example bootstrap_bench --locked`（复测数字见 §1.4）；`check_layering --since d7f7d78 --no-baseline`（P0=0，WARN=5，含 `LAY-CLK-01 wb_sim Instant 7 处 [越界]`）。
- 合并实测：临时 detached worktree `review-simroot-merge` @ `main 6e43b77`：`git merge --no-commit 050fb27`（3 文件冲突，并集解决）→ `git merge --no-commit 4efbb70`（`session/mod.rs` add/add，并集解决）→ `cargo check -p wb_api -p wb_sim -p wb_headless --all-targets --locked`（exit 0）→ `cargo test -p wb_sim --test session_root --test bootstrap`（21+17 通过）→ `cargo test -p wb_headless --test sim_driver`（6 通过）→ 再 `git merge --no-commit 45353a2`（仅 `wb_api/src/lib.rs` 文本冲突，并集后 `cargo check` 报 `E0407 method 'apply' is not a member of trait 'PowerHandler'`）。结束后 `git worktree remove --force` 并删除 `E:\rust\target-review-simroot*`。
- 只读对照：`wb_sim/src/{command,command.rs:194-225(i6-powers),schedule,freq,budget,phase,econ/state,life/roster,life/needs,story/event}.rs`、`wb_core/src/sys.rs`、`wb_headless/src/{runner,cli,driver,real_driver,sim_save}.rs`、`wb_save/src/{container,terrain}.rs`、`wb_net/src/command.rs`、`v0-01-wbapi-contracts/crates/wb_api/src/{power,session}.rs`、`i6-powers-handlers/crates/wb_api/src/{power,command}.rs`、`i6-powers-handlers/crates/wb_sim/src/powers/*`、`V0_PLAYABLE_SLICE.md`、`CONTRACTS-R0.md`、`ARCHITECTURE_LAYERING_GUIDELINES.md`、`arch-layering-u38.md`、两份分支报告。

---

## 10. 最终裁决建议

- **A `feat/arch-sim-composition-root`**：**可合并（Conditional Pass，7.5/10，P0=0，P1×7/P2×14）**。建议作为 V0-02 前置组合根合入（先于或同批于 B）；若 `v0-01-wbapi-contracts` 先合入，合并 A 前须先删 `PowerHandler::apply` 并修测试。合并后立即派发 V0-02 收口（§8.2），重点 A-P1-1/2/3/4/5/6/7。
- **B `feat/v0-05-session-bootstrap`**：**可合并（Pass，8.0/10，P0=0，P1×3/P2×12）**。建议合并前（或合并即）修 B-P1-1（`Instant` 移出库路径）与 B-P1-2（Stress 上界/拆分）；B-P1-3 与 A 一并统一 1 基。
- **两分支合并**：文本/编译兼容，无同名冲突；但合并后必须补一层整合胶水（`from_bootstrapped`/状态访问器、`SettlementId` 统一、wheel/AUTO_SAVE、`PowerHandler`→`PowerRuntime`），否则 B 的 bootstrap 只是独立库、A 的 `SimSession` 不会使用火种开局，`SimSession` 也不会成为 V0-02 要求的 `GameSession`。

---

## 11. 修复复验（fix task `v0-05-bootstrap-fix`，分支 `feat/v0-05-session-bootstrap`）

> 修复方回执（待主进程/复审确认）：在 worktree `game-worktrees/v0-05-session-bootstrap` 上 `git merge main`（`53b5d43`，0 冲突；`session/mod.rs` 自动并集保留 host/save/systems/tick/view_source + bootstrap），再提交修复。`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo test --workspace --locked` exit 0（57 个 `test result: ok`，0 failed）；`wb_sim` `bootstrap` 24 passed（原 17 + 7）、`session_root` 21 passed；`check_layering --since d7f7d78` P0=0 且 `wb_sim` 不再命中 `LAY-CLK-01`；release 基准 3 次 `identical`。

### 11.1 P1（3/3 已修）

| ID | 状态 | 修复摘要 | 复验证据 |
|---|---|---|---|
| B-P1-1 | **已修** | `bootstrap.rs` 移除 `std::time::Instant` / `elapsed_us` / 所有分阶段计时；`BootstrapTimings` 字段保留且恒为 `default()`（全 0）；`examples/bootstrap_bench.rs` 在示例层用 `Instant` 外包 `generate` 与 `build_from_gen` | `check_layering` 不再报 `wb_sim` `LAY-CLK-01`；测试 1 断言 `timings == default`；clippy 0 warning |
| B-P1-2 | **已修** | `populate_stress_groups` 将单站点超 `u16::MAX` 的 `count` 拆成多个 `GroupAgent`（id 递增、member_lo 连续、同 settlement），合计恒等于配置值，不再 `unwrap_or(u16::MAX)` 钳制 | 新测 18：100_000（`site_range=(1,1)`）与 500_000 均 `abstract_population == total`、存在满 65535 组、组 count 和相等、audit ok |
| B-P1-3 | **已修** | `EconSystem::snapshot_settlements` 将内部 0 基 `s.id` 映射为 1 基 `SettlementId(s.id + 1)`；`session_root.rs:215` 断言改为 `SettlementId(1)` 且 `0` 为 None；`session/mod.rs` 写明 1 基约定 | `session_root` 21/21；新测 23 验证站点 `SettlementId(index+1)` 在 `SimView` 中 `Some`、`0` 为 `None` |

### 11.2 P2（12 项中修 10 项 + 文档；2 项登记保留）

- **已修**：B-P2-1（`build_from_gen` 校验 `header.size/seed` + world 尺寸；测试 21）、B-P2-3（`TICKS_PER_YEAR` 替换硬编码 400）、B-P2-4（`SettlementFounded` 1 基 raw 按 EventKind 解释，代码注释+报告）、B-P2-5（Genesis 第 4 参 `household_count`，`arg_len=4`；测试 22；指纹变更见报告 §9）、B-P2-7（水生 `Layer::Ground` 水格 + `water>0` 文档说明）、B-P2-9（单物种动物目标钳制 `MAX_FAUNA_PER_SPECIES=4096`）、B-P2-10（`select_fireseed_sites` 校验 world 尺寸；拆分文件保留登记）、B-P2-11（新增 7 测覆盖 adults=1/3、fauna_scale=0、auto_save_period=0、Blank 零动物、Stress 大值、build_from_gen 不匹配、wheel 内容逐项一致）、B-P2-12（报告更新 + 本节）。
- **保留登记**：B-P2-2（8 物种硬编码，待 V0-04）、B-P2-6（Blank 仍 1 个 0 人口 Econ 聚落）、B-P2-8（`AiState` think_period=5 不随 `SimConfig`）、B-P2-10 文件拆分、B-P2-11 的 1024² 双跑（由基准 3 次指纹一致覆盖）。

### 11.3 `BootstrappedState → SimSession` 注入接口（响应 A-P1-4 的增量部分）

- 新增 `SimSession::from_bootstrapped(state: BootstrappedState, config: SimConfig) -> Result<Self, SimError>`（`crates/wb_sim/src/session/host.rs`）：校验 `config.validate()` + `state.seed == config.seed` + `header.{seed,size}`/`world` 尺寸 == `config.size`；直接注入 `gen_output.world`（`header` → `SimMeta`）、`life`/`ai`/`story`/`econ`（`*System::from_state`，AI 预算用 `config.ai_budget_units`）、`wheel`、`scheduler`、`tick`；`poli` 按 `(seed, size/32)` 新建；`bootstrap_fauna()`/`bootstrap_report()` 只读保留 `InitialFauna`/报告。
- 新增 `EconSystem/LifeSystem/AiSystem/StorySystem/PoliSystem::from_state`（+`AiSystem::from_state_with_budget`、`*System::state_mut`）。
- 新测 23：注入后 `population/event_count` 与逐系统 `state_hash` 等于 bootstrap 原值、5 系统、`settlement_count`、1 基聚落、401 tick 后 tick 400 消费 1 条 AUTO_SAVE；新测 24：双实例 8 tick 逐 tick `StepOutcome` 与 `state_hash` 一致、seed/尺寸不匹配报 `InvalidConfig`。
- 未改 `host.rs` 之外既有行为；`SimView` 快照化、`GameSession`、`PowerRuntime`、`commit_tick`、`WeatherSystem`、wheel 事件暴露等 A 分支 P1 仍属 V0-02 收口范围。

### 11.4 修复后基准（release，3 次中位）

- 计时方式：库路径无 `Instant`，示例层分别包 `generate` 与 `build_from_gen`。
- 512² seed 3271：gen 146.8 ms / bootstrap 1.9 ms / total 148.9 ms；指纹 `0xd244a1b786125658`；计数 sites=4 households=18 adults=36 animals=76 events=23 chronicle=23 wheel=10 land_cells=138820。
- 1024² seed 3271：gen 639.0 ms / bootstrap 5.9 ms / total 645.9 ms；指纹 `0x2fe83178ca7c8596`；站点坐标 `(109,240)/(263,251)/(215,299)/(11,147)`、`land_cells 568857` 与旧值逐项一致。
- 指纹变化仅因 Genesis 第 4 参写入 `household_count`（`arg_len 3→4` 进入 `story.state_fingerprint`）；3 次 `identical`。

**修复结论**：P1×3 全部闭合，P2×10/12 已修（余 2 项 + 文件拆分登记），注入接口与测试齐备，全门禁通过，**可合并**（仍待 V0-02 收口 A 分支 7 项 P1）。

---

## 12. 修复复核：A 分支 P1×7 / P2×14（fix task `simroot-p1-fix`，分支 `fix/simroot-p1-fix`）

> 基线 `main @ b0eeaf6`（V0-01 契约增量已合入）；worktree `game-worktrees/simroot-p1-fix`。实现报告 §12（`docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`）。`feat/v0-05-session-bootstrap` 仍未合 main，本分支不依赖 `bootstrap`/`from_bootstrapped`，衔接步骤已写入实现报告 §12.5。门禁：`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过（exit 0）；`cargo test --workspace --locked` 全绿（58 个 `test result: ok`，exit 0）；`session_root` 21→34、`sim_driver` 6→8、`wb_sim` 单测 +2、`real_driver` 单测 +1。

### 12.1 P1（A 分支 7/7）

| ID | 状态 | 修复摘要 | 复验证据 |
|---|---|---|---|
| A-P1-1 | **已修** | `CommandQueue::drain_due_into(now_tick)` 只消费 `commit_tick <= tick`（未来刻保留 pending）；`restore_pending` 恢复未来刻 pending；过去刻仍拒绝；旧错误语义测试改写为 `future_commit_tick_command_waits_until_its_tick` | `command.rs` 新测 2；`session_root`：`future_commit_tick_command_waits_until_its_tick`（tick 1..4 哈希=对照、tick 5 生效）、`commit_tick_equals_current_tick_applies_next_step_and_past_is_rejected`、`future_pending_command_survives_save_restore`、`commit_tick_past_and_duplicate_through_trait_submit` |
| A-P1-2 | **部分闭合（过渡）** | `PowerHost::apply_power` 与阶段 1 回执 `affected` 口径一致；`save.rs` 未知 `CommandKind` 显式报错（不写 255）；`GameSession::submit` 立即回执 + 阶段 1 `PowerUsed/PowerRefused` 权威事件。完整 `PowerRuntime` 仍待 `feat/i6-powers-handlers` 合并 | `power_handler_trait_roundtrip`、`game_session_trait_object_reports_events_and_chronicle` |
| A-P1-3 | **已修** | `ports.rs`：`impl GameSession`/`SessionSaveSource` for `SimSession`、`SimSessionDriver: SessionDriver`；`chronicle.rs`：`impl ChronicleView for StoryState`（`SimChronicle`）；`session_config`/`phase`/`session_events` 字段与 `WorldCreated`/`PowerUsed`/`PowerRefused`/`Chronicle`/`Notice` 事件；`TickReport.due_systems = systems_run` | `game_session_trait_object_reports_events_and_chronicle`、`session_save_source_and_restore_via_loaded_session` |
| A-P1-4 | **部分闭合（待 v0-05 合并）** | `SimSystem::{as_any, as_any_mut, as_chronicle}` + `SimSession::{system_as, econ_state, life_state, ai_state, story_state, poli_world, weather, hazards}`；`LifeSystem::new` 标注夹具。`from_bootstrapped` 注入待 v0-05 合并（§12.5 列出需补字段/注册 `WeatherSystem`） | `builtin_system_states_are_downcastable` |
| A-P1-5 | **已修** | `WeatherSystem`（`Phase::Environment`, order 10）包装 `wx::Weather`+`HazardTable`，调 `step_weather`/`step_hazards`，`state_hash` 映射 `PartsHash.weather`，内置系统 5→6 | `weather_system_runs_in_environment_phase_and_is_deterministic`、`save_restore_preserves_weather_and_all_system_hashes`、`sim_driver::save_load_preserves_weather_and_all_system_hashes` |
| A-P1-6 | **已修** | `StepOutcome.wheel_due: Vec<ScheduledOp>` + `auto_save_due` + `SessionEvent::Notice{NOTICE_AUTO_SAVE}` | `wheel_due_events_are_exposed_and_auto_save_is_flagged` |
| A-P1-7 | **已修** | `SimView` 持不可变地形快照 `Arc<Vec<TerrainBase>>`；每 tick 末按脏块 `Arc::make_mut` 写时复制；跨 tick 旧视图不变 | `view_is_immutable_snapshot_across_ticks`、`world_view_covers_all_terrain_columns` |

### 12.2 P2（14 项中修 10 项 + 4 项登记/他分支覆盖）

- **已修**：A-P2-1（命令编码错误路径 + 载荷 v2）、A-P2-2（`ai_budget_units` 生效）、A-P2-4（`RealDriver` 哈希缓存）、A-P2-7（`CommandQueued` power id + `build_notes` 真实驱动说明）、A-P2-8（`over_budget`/同阶段欠计）、A-P2-9（死代码清理）、A-P2-10（载荷 v2 恢复 `view_seq/speed/paused/step_pending/epoch/content_hash/mode`、`epoch` 先于重放、`sim_save` 校验 tick）、A-P2-11（`systems_run` 与 `due_systems` 分离）、A-P2-13（报告/注释措辞）、A-P2-14（+18 测试覆盖全部列出缺口）。
- **登记**：A-P2-3 由 `feat/v0-05-session-bootstrap` 修复分支覆盖（避免重复改动）；A-P2-5（ToyDriver fixtures 降级，CLI 兼容待裁）；A-P2-6（`wb_api::sim` R0 v0.4 候选登记，文档项）；A-P2-12（`host.rs` 仍 >800 行，端口已拆 `ports.rs`/`chronicle.rs`）。

### 12.3 行为变化与衔接

- 内置系统 5→6（`weather` 首位）：`system_names()` 变化、`parts.weather` 非零、`world_hash` 与 `--driver sim` 64 位哈希投影变化；测试均自洽/双实例对照，无硬编码金值需重录。
- 存档载荷 `WSIM` v1→v2（旧 v1 不接受）。
- 与 `v0-05` 合并要点：`from_bootstrapped` 补初始化 4 个新字段 + 注册 `WeatherSystem`；`systems.rs`/`session/mod.rs` 并集；详见实现报告 §12.5。
- 仍 open：`PowerRuntime`/52 神力（待 i6-powers-handlers）、`GameSession::submit` 与固有 `SimSession::submit` 同名（返回类型不同，V0-02 可改名）、`SessionConfig.mode` 未驱动 bootstrap、`content_hash` 取生成头（V0-04 统一）、`hook_intents` 不入档、`highwater` 全零（V0-03）。

**复核结论**：A 分支 P1×7 全部处理（6 项完全闭合，A-P1-2/A-P1-4 的跨分支部分明确登记待 i6-powers/v0-05 合并）；P2×10/14 已修 + 4 项登记；新增 18 测试；fmt/clippy/workspace tests 全绿；**可合并 main**（合并后 v0-05 分支需按 §12.5 做 4 处衔接）。
