# I6 神力 handler 生产化与 `CommandKind` 全变体实现审校报告（task `review-i6-powers-handlers`，commit `b65b427`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-powers-handlers`，分支 `feat/i6-powers-handlers`，commit `b65b427`（父 `6164961` = `feat/i6-poli` 合并；`git status --short` 为空）。
> 改动面：15 文件 / +8653 −45：`crates/wb_api/src/{command,power,view,codec,lib}.rs`、`crates/wb_sim/src/powers/{mod,state,shape,handlers,registry,runtime,tests}.rs`、`crates/wb_sim/src/lib.rs`、`crates/wb_headless/tests/powers_world_hash.rs`、`docs/I6_POWERS_HANDLERS_REPORT.md`。
> 权威依据：`从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md`（§1.4/§4.1/§4.2/§4.6）、`12-确定性存档与重放.md` §5.3、`23-多人联机与Mod架构.md` §2.2、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.2（TYPE-04…07/15/16）、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（F-98…F-105/F-111、PLY-13/14、UI-SCR-05）、`game/content/powers.ron`（52 条，main `46f4fda` 合入）、`crates/wb_world/src/edit/*`（19 个 `EditOp` 规范管线）、`crates/wb_api/src/{command,power}.rs`、`crates/wb_net/src/{command,wire}.rs`（main 已合入的联机编解码）、`docs/V0_01_WBAPI_CONTRACTS_REPORT.md`（V0-01 分支）、`docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`（arch 分支）、`docs/I6_POWERS_HANDLERS_REPORT.md`。
> 审校方式：只读审查全部新增/改动源码、测试与报告；在 worktree 内实跑门禁（`CARGO_TARGET_DIR='E:\rust\target-review-powers'`，未写 C 盘）；`git show/diff/merge-tree` 做只读合并面分析；对照 `content/powers.ron` 用脚本逐条比对 52 条元数据；未改 worktree/分支源码、未合并、未做 git 写操作、未访问 `repos/`。审校期间主仓 `game` 正被其他进程合并（审校起点 main 为 `8b3d26e`，随后变为 `3d59423` 且有冲突暂存区，非本审校所为）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）；P0×0 / P1×5 / P2×16。** `CommandKind` 15 变体、确定性小端编解码、52 条注册表与 `content/powers.ron` **逐条一致**、12 个示范 handler 均经 `wb_world::edit::EditState` 规范管线写入、冷却/充能/信仰/限额/Undo/事实/编年史骨架完整、双跑确定性与 `world_hash` 回滚测试真实有效、fmt/clippy/test 全绿（实跑复核 48 个 test binary、1311 passed、0 failed）。但存在 5 条 P1：**(1) `params=0` 哨兵使 4 个示范神力（fire/quake/meteor/spawn_person）在默认参数下行为错误**（fire 完全不点燃、meteor 默认不点燃、spawn_person 默认年龄错误、quake 仅下沉 1 dm）；**(2) `PowerHandler::apply` 契约与 V0-01（移除 `apply`、只读端口 + `PowerService`/`CommandSink`）和 arch 分支（旧签名 `apply(&self, &WorldView, …)`）三方冲突**，且 `WB_API_VERSION` 未升；**(3) 与 main 已合入的 `wb_net` 命令线格式/`PlayerOp` 语义冲突**（`CommandKind::tag()` 0–14、Power=7 vs `wb_net::kind_tag` POWER=0x0001/PAUSE=2/STEP=3/SPEED=4、其余 0xFFFF；`wb_net` 自有 `PlayerOp` 含 `Time`；wire 仅能编码 `Power`）——`git merge-tree` 虽无文本冲突，但合并后联机/回放编码不可用；**(4) 持续效果与蔓延缺失**（`fire` 无最小蔓延；`rain`/`lightning_storm` 的 `WeatherCell`、`quake`/`meteor` 的 `HazardRecord` 为惰性记录，无每 tick 行为/延迟落体/余震；`Resolution` 无 `scheduled`），且与 main `wb_sim::wx` 的 14 类灾害 FSM/天气体是两套并行表，`PowerState`/运行时表未入存档/`world_hash`；**(5) Undo 状态回滚不完整**（`favor` 原值为隐式 0 时撤销不回滚、`released_entities` 账本不回滚导致 `state_fingerprint` 不可逆、零效果 `Applied` 也压入撤销栈）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 正确性（CommandKind/编解码/preview=apply/边界/Undo/确定性） | 7.0 | 编解码严格、往返/截断/非法码/尾随拒绝齐；`resolve` 纯函数与 runtime 预览同源；地形全经 `EditState` 批提交；但默认参数哨兵 4 处行为错误（P1-1）、Undo favor/账本回滚缺口（P1-5）、无持续效果/蔓延（P1-4）、若干目标/半径不一致（P2-2…P2-4）。 |
| 2. 与 content/21 章/R0 对齐 | 8.0 | 52/52 条 id/loc/顺序/类别/半径/强度/消耗/冷却/参数（名/min/max/default）与 `content/powers.ron` **逐字段一致**；12 个 implemented id 全部真实存在；6 分类映射正确（Disaster→Cataclysm，Divine→Faith/Control）；偏差：`Resolution` 字段命名/缺 `scheduled`、`from_wb_data_defs` 忽略 params 且把 `nuclear` 置 enabled（P2-1/P2-6）、若干效果为简化版（P1-4）。 |
| 3. 集成（阶段 1 / SimSession / CommandSink / wb_app） | 5.5 | 仅提供独立 `PowerRuntime::step_command_phase`，未接 `Scheduler` 阶段 1、未接 `wb_app`/`SimSession`/`CommandSink`；与 V0-01、arch、`wb_net` 三方契约冲突（P1-2/P1-3）；与 main `wb_sim::wx` 重复灾害/天气表（P1-4）；arch `SimView` 未实现 `dimensions()` 默认 (0,0) 会使全部神力 `OutOfBounds`（P2-15）。 |
| 4. 性能与预算 | 6.5 | `EditBatch` 按 8192 分块、无浮点/全局 RNG；但无任何基准/预算证据（open-8），悬停预览每次全量重算（r=64 约 16.6k 迭代/12.9k 格）无缓存/节流，大范围地形改造无分帧上限（P2-11）。 |
| 5. API 分层/可维护性/文档 | 7.5 | 模块划分清晰（registry/state/shape/handlers/runtime）、`//!` 文档完整、`#![forbid(unsafe_code)]`、零新依赖、`wb_sim` 不依赖 `wb_save`；但 `PowerHost` 把执行逻辑放进 `wb_api` 默认方法（与 V0-01 收窄方向相反）、`WB_API_VERSION` 未升、测试钩子 pub 面偏宽、52 条定义在 Rust 镜像与 content 双份（P2-1/P2-12）。 |
| 6. 测试有效性与覆盖 | 7.5 | 35 项新增（wb_sim 29 = 25+4 形状、wb_api 4、wb_headless 2）均具实质断言；全绿实跑复核；但默认参数、Undo 信仰/充能/账本、`from_wb_data_defs`、非法子标签解码、跨 crate 线格式、handler.preview 与 runtime 预览一致性等未测（P2-13）。 |
| 7. 报告一致性 | 7.0 | 门禁/测试数/52 条清单/12 handler 表与代码基本一致且 open 项诚实；但“15 变体 × 5 种 Issuer 往返”不实（实际 15 组）、“spawn_person 默认 age=1/fire 默认 intensity=600/meteor 默认 ignites=1”对全 0 参数不成立、“nuclear enabled=false”仅内建表成立、未披露与 V0-01/`wb_net`/arch 的冲突（P2-14）。 |
| **总评** | **7.0 / 10** | **有条件通过**；建议主进程先裁决 P1-1（参数哨兵，合并前修）、P1-2/P1-3（契约与 `wb_net` 线格式统一）、P1-4/P1-5（持续效果/wx 合并与 Undo 完整性，可合并后紧随修复但须在 `wb_app` 接线前闭合）。 |

**门禁复核（本审校实跑，只读）**：
- `cargo fmt --check` → 通过（exit 0）。
- `cargo clippy --workspace --all-targets --locked -- -D warnings` → 通过（exit 0，0 warning）。
- `cargo test --workspace --locked` → 通过（exit 0；48 个 test binary 全部 `test result: ok`，合计 **1311 passed / 0 failed**；其中 `wb_api` 16 passed（含新增 4）、`wb_sim::powers` 29 passed（25 集成 + 4 形状）、`wb_headless` 集成 `powers_world_hash` 2 passed）。
- 日志：`/tmp/review_powers_{clippy,test}.log`（临时目录，仓库外）。

---

## 1. 检查项结论表

| # | 检查项 | 结论 | 关键位置与说明 |
|---:|---|---|---|
| 1 | `CommandKind` 15 变体覆盖 12 章 §5.3 + 23/24 章负载类 | **PASS** | `wb_api/src/command.rs:194-224`：`Pause/Step(u32)/Speed(u8)/Undo(u32)/Load(PathBuf)/SwitchWorld(WorldId)/Export(PathBuf)/Power(PowerOp)/AutoSave/RecordReplay(bool)/SetReplayMarker/Player(PlayerCmd)/Mod(ModCmd)/Narrative(NarrativeCmd)/Net(NetCmd)`，`#[repr(u16)]` 显式 0–14，`#[non_exhaustive]`；与 12 §5.3 L257-263、23 §2.2 一致；`tag()/tag_name()/is_control()` 齐（`:230-290`）。 |
| 2 | 编解码确定性/往返/未知拒绝 | **PASS（P2 小缺口）** | `wb_api/src/codec.rs`（Writer/Reader 严格越界、bool 仅 0/1、长度前缀防伪造大分配、UTF-8 校验、`finish` 拒绝尾随）；`Command::encode/decode`（`command.rs:339-370`）、`PowerOp::encode/decode`（`power.rs:64-146`）；测试 15 变体往返（每变体 1 种 Issuer）、截断 0..len、非法 tag、尾随、10 种 `TargetRef` × 2 `Aim` + 极值 `i32`（`command.rs:1101-1255`）。缺口：未测非法 bool/player_op/narrative_action/net/issuer 子标签；`Load/Export` 路径 `to_string_lossy` 有损（已文档化）；与 `wb_net` 线格式不一致（P1-3）。 |
| 3 | `PowerHandler` preview/resolve/apply + `PowerHost`，预览=执行同源 | **PARTIAL（P1-2/P2-5）** | `wb_api/src/power.rs:779-825`：`PowerHost::{view,tick,revision,execute,record_refused}`；`PowerHandler::{preview,resolve,apply(默认 resolve→execute/record_refused)}`，对象安全保留；`PowerRuntime::preview_readonly` 用实际 `tick` 走 `resolve_op`（`runtime.rs:690-710`），与 `apply` 默认路径同源；`preview_op` 记 `(tick, revision, op_fingerprint)`，`execute_resolution` 比对回执 `stale`（`runtime.rs:1023-1029`）。**但**：handler 自身 `preview()` 固定用 `Tick::ZERO`（`handlers.rs:136-141`），对 tick 相关神力（fire/lightning_storm/meteor）直接调 trait `preview` 与执行不一致；且 `apply` 留在 `wb_api` 与 V0-01 冲突（P1-2）。 |
| 4 | resolve/apply 边界拒绝清晰 | **PASS（P2 小缺口）** | `handlers.rs:52-113` 统一校验：未知/占位 `InvalidParams`、中心越界/层≠0 `OutOfBounds`、半径 0→默认/>max `InvalidParams("radius")`、强度 >1000 `InvalidParams("strength")`、参数越界不 clamp `InvalidParams(name)`；`runtime.rs:600-655` 冷却 `OnCooldown{until}`、`NoCharges`、`FaithTooLow`、`TooManyHazards`（总数 32/天气 24/同类上限）；测试覆盖越界/海/无目标/太远/冷却/资源不足。小缺口：`cancel_hazard` 参数半径上限 128 vs `max_radius=64` 不一致（P2-3）；`TargetRef::Cell` 覆盖中心未在所有 handler 生效（P2-4）；`enabled=false` 未在 `gate_check` 检查（P2-7）。 |
| 5 | 12 示范神力效果正确 | **PARTIAL（P1-1/P1-4）** | raise/lower 圆/线/矩形/格 + 整数衰减、下限 −255 防 `i16` 溢出；rain 加湿 + 灭火 + WeatherCell；lightning_storm `mix64(tick,power,center,salt)` 确定性落雷点燃；fire 陆格点燃跳水面；quake 下沉 + Hazard(Earthquake,ttl20)；meteor 弹坑 + 点燃 + Hazard(Meteor,ttl=fall_ticks)；spawn_person 陆地投放 + `released` 账本；heal 回满 hp + 去 Curse；bless/curse 加 Modifier(200/400t)；cancel_hazard 按 Hazard 目标/半径取消 + `Fact::Cancelled` + 可撤销恢复。**但**：全 0 参数下 fire 不点燃、meteor 不点燃、quake 只下沉 1dm、spawn_person age=0（P1-1）；fire 无蔓延、WeatherCell/Hazard 无每 tick 行为/延迟落体/余震（P1-4）；quake `params[1]` 半径仅校验不使用（P2-2）；bless/curse 固定时长忽略 `blessing_id` 语义（P2-6）。 |
| 6 | 全部地形经 `wb_world::edit` 规范管线/`EditState` | **PASS** | `runtime.rs:1436-1502` `TerrainOp` 12 变体 1:1 映射 `EditOp`（`SetFire/SetIce` 经 `SetState` 掩码，值≤2 防保留码 3）；`runtime.rs:1057-1068` 按 `EDIT_BATCH_MAX` 分块 `EditBatch{cause: EditCause::Power, mode: BestEffort}` → `EditState::apply_batch_with_effects`；`effects.terrain_edits = receipt.changed_cells`；`edit_errors` 审计为 0；未绕过 hash/修订号/dirty/pending_hydro（`t0_raise…` 断言 `has_pending_hydro`）。 |
| 7 | Undo 正确性（地形/表/冷却/消耗/幂等） | **PARTIAL（P1-5/P2-9）** | `runtime.rs:882-959`：地形原值快照（`restore_cell_ops` 9 个 `EditOp`，`SetResource` 高/低半字节、`SetFlow` dir<<5|level 与 `apply.rs:679-735` 一致）、移除创建的灾害/天气/实体、恢复被取消灾害、恢复 `last_used`/`charges`/`favor`、写 `Fact::Undone`、`tick` 不回退；空栈/`n=0`/`n>64` 拒绝；测试 `t0_undo…` 逐字节恢复地形、`t0_powers_change_world_hash_and_undo_restores_it` 恢复 `world_hash`。**缺口**：`prev_favor=None`（隐式 0）时撤销不删除/不恢复 favor 键（`:945-947, 1047`）；`released_entities` 不回滚（`:1099`，且入 `state_fingerprint:1291`）；零效果 Applied 也压栈（`:1235-1253` 注释与条件不符）；恢复的灾害沿用旧 `expire_tick`。 |
| 8 | 幂等/重复应用/双跑确定性 | **PASS（P2）** | `apply_command` `seq <= last_seq → Duplicate(seq)` 不改状态（`:745-747`）；`CommandQueue` 按 seq 排序去重；双实例（正/逆序提交）回执、`world_hash`、`state_fingerprint`、`facts` 全等（`tests.rs:1289-1361`、`powers_world_hash.rs:35-128`）；无浮点/墙钟/HashMap 迭代序/全局 RNG；随机仅 `mix64` 纯函数（`shape.rs:54-60`）。小缺口：`apply_op` 直接调用不更新 `last_seq`/不校验 seq；`tick < self.tick` 时 `expire_tick` 以低 tick 计算（P2-16）。 |
| 9 | 与 content 52 条 / 21 章 / R0 对齐 | **PASS（P2 偏差）** | 脚本逐条比对：52/52 的 `id/loc/顺序/kind→category/base_radius/max_radius/default_strength/cost_faith/cooldown_ticks/params(name,min,max,default)` 与 `content/powers.ron` **完全一致**；12 implemented 与报告一致；40 占位 `Placeholder` 调用安全拒绝 `InvalidParams("power handler not implemented")`（未知 id `InvalidParams("unknown power")`），拒绝记 `PowerRefused` 事实不写冷却；`nuclear` 内建 `enabled=false`、`undoable=false`；`tornado` 同类上限 8、`plague` 2。偏差见 §2/§3。 |
| 10 | 阶段 1 集成 / SimSession / CommandSink 接法 | **FAIL（P1-2/P1-3/P2-15）** | 仅 `PowerRuntime::step_command_phase`（`runtime.rs:872-876`）与 `apply_command`；未接入 `Scheduler`/`Phase::Command`，未接 `wb_app`（报告 open-1 已披露）；与 V0-01（移除 `apply`、`CommandSink`/`PowerService`）、arch（旧签名 `apply` + `pending_powers`）、`wb_net`（tag 表/`PlayerOp`/wire）三方冲突；与 main `wb_sim::wx` 灾害/天气两套表。 |
| 11 | 事实/编年史（PowerUsed/PowerRefused） | **PASS（P2）** | `PowerFact{tick,seq,power,kind:Used|Refused|Undone|Cancelled,center,affected,reason}` 入 `facts`（`runtime.rs:962-1008`）；`enable_story()` 时镜像 22 章 `HistoryEvent`（`ActorRole::Deity`、`as_custom()`、`args=[power,affected,seq,reason_code]`；映射 `fire→Wildfire/quake→Earthquake/meteor→Meteor/rain,lightning_storm→DisasterStruck/spawn_person→Birth/heal,bless→MiracleWitnessed/curse→CurseSent/cancel_hazard→DisasterSurvived/其余 Custom`）；`story_errors()` 审计；测试 `t0_story_fact_events_mirror_power_facts` 验证 6 事实 6 事件与 kind。缺口：Mod/Narrative 来源的 Power、Player peer 不匹配、Load/Export/Mod/Narrative 拒绝不记事实；多灾害取消写多条 `Cancelled` 但 `effects.facts` 恒 1（P2-8）。 |
| 12 | 性能与预算 | **PARTIAL（P2-11）** | 无基准/预算数据（报告 open-8 诚实）；大半径 raise/lower r=64 圆约 12.9k 格 → 拆 2 个 `EditBatch`；悬停预览每次重算全量形状+地形 op，无缓存；`state_fingerprint` 全图扫描仅测试用；无单 tick 神力批提交上限/分帧；`PowerView::in_radius` O(N) 扫实体。 |
| 13 | API 分层/pub 面/文档 | **PASS（P2-12）** | `wb_api` 不暴露 `&mut World`、`wb_sim` 不依赖 `wb_save`/`wb_net`/`wb_render`、零新外部依赖、`#![forbid(unsafe_code)]`、`missing_docs` 零告警；`wb_sim::powers` 公开面合理（registry/state/shape private、runtime 公开）；但 `WB_API_VERSION` 仍 1、`PowerHost` 把执行默认实现放进 `wb_api`、测试用 `power_state_mut/registry_mut/apply_edit/set_entity_hp` 公开、52 条定义 Rust 镜像与 content 双份。 |
| 14 | 测试有效性（35 项） | **PASS（缺口 P2-13）** | 实跑 35 项全过；测试均具实质断言（非烟雾）：`t0_raise_preview_matches_apply_and_is_deterministic`（affected_est=49 与实际相等 + pending_hydro + 双实例 fingerprint）、`t0_fire…`（水格跳过/中心点燃/越界/半径/强度）、`t0_quake…`（冷却 60、ttl 20 过期后可再放、参数越界）、`t0_meteor…`（弹坑/点燃/ttl=fall_ticks）、`t0_undo…`（32×32 全图逐字节恢复 + 取消灾害恢复）、`t0_weather_hazard_ttl_expire_and_limits`（24 天气/32 灾害/同类 1）、`t0_power_host_trait_apply_matches_runtime_path`、headless 双实例 `world_hash`。假阳性/缺口见 §4。 |
| 15 | 报告一致性 | **PARTIAL（P2-14）** | 门禁结果、35 测试数、52 条清单、12 handler 表、open-1…8 与代码基本一致且诚实披露 0 哨兵/wx 合并/wb_app 未接线/无性能证据；4 处不实/过宽：15×5 Issuer、默认参数行为、nuclear enabled、未披露三方契约冲突。 |

---

## 2. P0 / P1 逐条（文件:行 + 建议）

### P0：无

### P1-1（建议合并前修）：`params=0` 哨兵使 4 个示范神力默认参数行为错误

- **位置**：
  - `crates/wb_sim/src/powers/handlers.rs:100-113`（`param()`：仅 `v == 0 && def.min > 0` 取默认，`min == 0` 时 `0` 为字面值）；
  - `handlers.rs:441` `fire` `intensity = param(op, meta, 0)`（content：`intensity min 0 max 1000 default 600`）→ 默认 `params=[0;4]` 得 `intensity=0` → `eff=0` → `roll < 0` 恒假 → **默认 fire 一格都不点燃**；
  - `handlers.rs:493` `quake` `magnitude = param(0)`（min 0 default 700）→ 默认 `magnitude=0` → `want = 1 + 0 = 1` → **默认 quake 每格只下沉 1 dm**（仍生成 Hazard）；
  - `handlers.rs:550` `meteor` `ignites = param(1) != 0`（min 0 max 1 default 1）→ 默认 `params[1]=0` → **默认 meteor 不点燃**；
  - `handlers.rs:633` `spawn_person` `age = param(1)`（min 0 max 2 default 1）→ 默认 `age=0`（幼）而非默认 1；
  - `crates/wb_sim/src/powers/mod.rs:76-86` `make_power_op` 返回 `params: [0; 4]`（报告 §6 亦规定 UI `params 0=默认`）；
  - `crates/wb_sim/src/powers/tests.rs:647-651` 注释写“默认参数（全 0）→ count 1 / age 1”，但只断言 `affected==1`，**未断言 age**，实际为 0；`t0_fire…`/`t0_quake…`/`t0_meteor…`/headless 测试全部显式填了 `params`，掩盖问题。
- **影响**：UI/场景脚本按契约发 `PowerOp{params:[0;4]}`（`make_power_op`/`default_op`）时，fire 完全无效、meteor 无点燃、quake 强度趋零、spawn_person 年龄错误；报告 §4 表格与 open-5 均称默认值 600/700/1/1，与代码不符。这是“12 示范神力效果正确”的直接反例，也是 `open-5` 未闭环前不应默认合并的语义坑。
- **建议（择一，需 R0 v0.4 登记）**：
  1. 首选：`PowerOp.params` 改为显式可选（如 `[Option<i32>;4]` 或新增 `params_set_mask: u8`），`None`/未置位=默认、`Some(0)`=字面 0；同步 `encode/decode`、`make_power_op`、UI 采样、测试；
  2. 最小改动：约定 `i32::MIN` 为“取默认”哨兵（`param()` 先判 `v == i32::MIN`，再按范围校验），`make_power_op` 填 `[i32::MIN;4]`，并补 `ignites`/`age` 显式 0 用例；
  3. 若暂不改类型：至少让 `param()` 对 `min == 0 && default != 0` 的 `0` 取默认（`fire.intensity`/`quake.magnitude`/`meteor.ignites`/`spawn_person.age`），但会失去字面 0 语义（`ignites=false`/`age=child` 无法表达）——需同时为这些参数定义显式“关闭值”（如 `ignites` 用 `-1` 或 `2` 之外语义），不如 1/2 干净。
  - 测试：为 12 个 handler 各加“全 0 参数/默认构造器 → 与显式默认值结果逐字段相等”断言；修正 `tests.rs:647` 注释并断言 `age==1`。

### P1-2：`PowerHandler::apply` 契约与 V0-01 / arch 分支三方冲突，`WB_API_VERSION` 未升

- **位置**：
  - 本分支：`crates/wb_api/src/power.rs:779-797`（新增 `PowerHost`）、`:800-825`（`PowerHandler` 仍含 `apply(&self, host: &mut dyn PowerHost, op, tick)` 默认实现，执行逻辑留在 `wb_api`）；`crates/wb_api/src/lib.rs:62` `WB_API_VERSION = 1` 未变（尽管 `PowerPreview/PowerEffects/Resolution` 从占位/unit 扩字段、`PowerHandler::apply` 签名改义、新增 15 变体，属破坏性变更）；
  - V0-01 分支（`game-worktrees/v0-01-wbapi-contracts/docs/V0_01_WBAPI_CONTRACTS_REPORT.md:156, 172, 185, 197, 236`）：**明确移除 `apply`**，`PowerHandler` 收窄为只读 `preview`/`resolve`；写世界唯一路径为 `GameSession::submit(Command{kind: Power})` → `wb_sim::session::PowerService`（阶段 1 执行 `preview = resolve = apply`）→ `CommandSink`；并称“唯一破坏性调整是 `PowerHandler::apply` 移除”；
  - arch 分支（`game-worktrees/arch-sim-composition-root/crates/wb_sim/src/session/host.rs:1126-1162`）：`impl PowerHandler for SimSession` 仍是旧签名 `apply(&self, &dyn WorldView, op, tick)`（把 op 压 `pending_powers`）；main 当前 `crates/wb_api/src/power.rs:140-157` 也是旧签名（`apply(&self, view, op, tick)`）。
- **影响**：三个分支都从 `6164961` 分叉并各自修改同一 trait；`git merge-tree main b65b427` 当前无文本冲突（main 尚未合 V0-01/arch），但**一旦 V0-01 或 arch 合入 main，必然冲突/语义分裂**；若先合本分支，V0-01 的 `CommandSink`/`PowerService` 方案与 arch 的 `SimSession::apply` 都需改写；`WB_API_VERSION` 未升违反 R0“删除/改义必须升 major/版本规则”。
- **建议（请主进程裁决）**：
  - 推荐以 V0-01 方向为准：`PowerHandler` 只保留 `preview` + `resolve`（纯只读端口，`wb_api` 不承载执行逻辑）；把 `PowerHost`/`apply` 默认实现移出 `wb_api`，`PowerRuntime::apply_op`/`apply_command`（本分支已具备）作为 `wb_sim` 内部写路径，由 `wb_sim::session::PowerService`（V0-07）或 `SimSession` 包装；`Resolution`/`PowerPreview`/`PowerEffects` 字段落地按 R0 v0.4 统一登记并 bump `WB_API_VERSION`（或明确 pre-1.0 例外）。
  - 若主进程改采本分支 `PowerHost` 方案：须同步修改 V0-01 报告/`V04-V006`、arch `SimSession::apply`（旧签名→`PowerHost`）与 `CommandSink` 接口，并 bump 版本。
  - 无论哪种，`PowerHandler::preview` 对 tick 相关神力应通过 runtime 包装（见 P2-5）。

### P1-3：与 main 已合入 `wb_net` 的命令线格式 / `PlayerOp` 冲突

- **位置**：
  - 本分支：`crates/wb_api/src/command.rs:194-249` `CommandKind::tag()` 返回 0–14（`Power=7`、`Pause=0`、`Step=1`、`Speed=2`、`Undo=3`…）；`Command::encode/decode`（`:339-370`）用该 tag；`PlayerOp` 新增 `{Power, Spawn, Realm, Ping}`（`:88-105`），`encode_player_op` tag 0–3（`:525-560`）；
  - main `crates/wb_net/src/command.rs:48-75`：`kind_tag::{POWER=0x0001, PAUSE=0x0002, STEP=0x0003, SPEED=0x0004}`，`command_kind_tag()` 对非 `Power` 一律 `0xFFFF`；`wb_net/src/command.rs:123-149` 定义**另一个** `PlayerOp { Power, Time(TimeCommand), Ping }`（tag Power=0/Time=1/Ping=2）；`wb_net/src/wire.rs:605-650` `encode_command/decode_command` 仅接受 `CommandKind::Power`，其他返回 `BadTag`；`wb_net/src/order.rs:494` 与 `time.rs:217` 注释明说等 `wb_api` 补齐 `CommandKind::{Pause,Step,Speed}` 后替换。
- **影响**：`git merge-tree main b65b427` 无文本冲突（`wb_net` 只 `use wb_api::CommandKind` 并带 `_` 通配），合并后**不会编译失败但语义断裂**：① 同一 `Command` 经 `wb_api::Command::encode`（Power=7）与 `wb_net::wire::encode_command`（Power=1）字节不同，回放/网络不一致；② `wb_net` 对 Pause/Step/Speed/Undo/Player/Mod/Narrative/Net 返回 `0xFFFF`/`BadTag`，无法联机/回放；③ `wb_net::command::PlayerOp` 与 `wb_api::PlayerOp` 同名异体（前者有 `Time` 无 `Spawn/Realm`，后者相反），`TimeCommand` 映射未收口。
- **建议（合并前或紧随修）**：
  - 以 `wb_api::CommandKind::tag()`/`Command::encode/decode` 为**单一事实源**：`wb_net::command::kind_tag` 改为引用 `CommandKind::tag()`（或删除重复常量）；`wb_net::wire::encode_command/decode_command` 改为委托 `Command::encode/decode`（或按同一 tag 表补全 15 变体与 `PlayerOp` 变体）；
  - 统一 `PlayerOp`：删除 `wb_net` 自有定义，把 `Time(TimeCommand)` 作为 `wb_api::PlayerOp` 的变体（或映射到 `CommandKind::{Pause,Step,Speed}`）；统一 `player_op_tag`；
  - 补跨 crate 往返测试（`wb_net` 编 → `wb_api` 解、反之，覆盖 15 变体与 4 种 `PlayerOp`）；同步 `wb_net` 报告/测试。

### P1-4：持续效果/蔓延缺失 + 与 main `wb_sim::wx` 两套并行表

- **位置**：
  - `handlers.rs:431-472` `fire` 仅生成 `SetFire 1`，**无任何蔓延/燃烧步进**（本分支与 main 均无 `fire_spread`/`step_fire`；`wb_world::elem` 的元素燃烧未接入）；任务书期望“fire 点燃+蔓延最小”；
  - `handlers.rs:311-357` `rain` 只立即 `SetMoist`/灭火一次，`WeatherRecord`（`runtime.rs:1152-1168`）仅存表 + TTL，`advance_tick`（`:589-597`）只做到期清理与回充，**无每 40 tick 降水/灭火**；`lightning_storm`（`handlers.rs:368-416`）只立即落雷一次，无持续环状连击；
  - `handlers.rs:483-528` `quake` 无余震/`ScheduledOp`；`handlers.rs:539-598` `meteor` 无 `fall_ticks` 预警→落地延迟（`HazardRecord` 创建即生效）；`wb_api::Resolution`（`power.rs:658-691`）无 21 §4.1 的 `scheduled: Vec<ScheduledOp>`，`PowerEffects.scheduled` 恒 0；
  - main 已合入 `crates/wb_sim/src/wx/{weather,hazard,params}.rs`（13 `WeatherKind`/14 `HazardKind` FSM、天气体 ≤24、灾害 7 态、`TimingWheel`、`BudgetGuard`）；本分支 `PowerRuntime` 自带 `Vec<HazardRecord>`/`Vec<WeatherRecord>`（`runtime.rs:332-358`），两套表互不可见（`cancel_hazard`/`WorldView::hazard` 看不到 wx 灾害，wx 也看不到神力生成的灾害/天气）；`PowerState`/运行时表未入存档/`world_hash`（`wb_sim` 不依赖 `wb_save`；报告 open-4/open-8 已披露）。
- **影响**：12 示范神力只实现“瞬时落点效果”，持续型神力（降雨/雷暴/地震/陨石）在施放后无后续世界行为；`fire` 不蔓延使“引火”只能烧一片静态火格；与 main 的 wx 子系统重复且不互通，接入真实模拟/UI 时会出现灾害/天气“两套账”，且读档后神力冷却/信仰/灾害/天气/实体全部丢失。
- **建议**：
  - 最小闭环（本任务或紧随）：实现确定性最小火蔓延（按 tick 从活跃燃格向 4/8 邻陆格 `SetFire 1`、水/湿/雪抑制、按 `mix64` 或固定盐，经 `EditState` 批提交并计入 `terrain_edits`；或明确挂接 `wb_world::elem` 燃烧）；`rain`/`lightning_storm` 在 `advance_tick` 中按 40 tick/周期对 `WeatherRecord` 生效（或直接生成 `wb_sim::wx` 的 `WeatherCell`）；`meteor` 用 `ScheduledOp`/时间轮在 `fall_ticks` 后落地；`quake` 余震 ≤3 入时间轮；
  - 与 `wb_sim::wx` 合并：`PowerRuntime` 的 `hazards`/`weather` 改为调用 `wx` 的 `HazardTable`/`Weather`（或 `wx` 提供 `spawn_from_power`/`cancel` 接口），`PowerView::hazard/hazards_in_radius` 查 wx；`PowerState` 入段 16C 与 `world_hash`（由组合根/`SaveSectionProvider` 提供）；
  - 在 `Resolution` 增补 `scheduled` 或明确 R0 v0.4 偏差（报告 §9 已提 R0 候选，应把 `scheduled` 缺省列为偏差而非“落地”）。

### P1-5：Undo 状态回滚不完整（favor 隐式 0 / `released_entities` 账本 / 零效果入栈）

- **位置**：
  - `runtime.rs:1047` `prev_favor = self.power_state.favor.get(&FaithId(0)).copied()`；`:1226-1232` Faith 模式扣 `favor` 并 `insert`；`:945-947` 撤销时仅 `if let Some(f) = entry.prev_favor { insert }` —— 若施放前 `favor` 无键（`favor_of` 默认 0），撤销后**不删除键/不恢复 0**，favor 仍为扣减后的值；测试 `t0_cooldown_charges_and_faith_cost_modes` 先 `set_favor(100)`（`prev_favor=Some`），未覆盖隐式 0；`t0_undo…` 只用 Free 模式；
  - `runtime.rs:1099` `spawn_person` 每次投放 `released_entities += count`；`:924-925` 撤销只 `entities.retain` 移除实体，**不回退 `released_entities`**；`:1291` `state_fingerprint` 包含 `released_entities` → 撤销后 `state_fingerprint` 不能恢复施放前（headless 测试只比 `wb_save::world_hash`，其仅覆盖地形 map，`powers_world_hash.rs:30-32` 传空 extras）；
  - `runtime.rs:1235-1253` 注释“只对 undoable 且确有变更/创建的条目”，实际条件仅 `if meta.undoable`：fire 全 0 参数/空效果、对已满湿度降雨等 `Applied{affected:0}` 也压栈，使 `Undo(n)` 弹出空条目、`history_len` 与玩家直觉不符；另 `undo` 恢复 `removed_hazards` 时沿用旧 `expire_tick`（若已过期，下一次 `advance_tick` 立即清掉，属可接受但应注明）。
- **建议**：
  - `prev_favor` 改为记录 `Option<i16>` 并区分“无键”；撤销时 `None` → `favor.remove(&FaithId(0))`（与 `prev_charges` 同构）；或统一保存整段 `PowerState` 快照（`last_used/charges/charge_ready/favor` 的条目原值）做精确回滚；
  - `UndoEntry` 记录 `created_entities` 的数量或 `released_delta`，撤销时 `released_entities -= created_entities.len()`（饱和减）；若 `next_entity_id` 保持单调则不回退（注明）；补 `state_fingerprint` 撤销后恢复断言（`state_fingerprint` 当前还含 `tick/last_seq`，测试需先统一口径或只比子集）；
  - 仅当 `affected > 0 || !created_* .is_empty() || !removed_hazards.is_empty() || !terrain_before.is_empty()` 时压栈（或明确“每次 Applied 一条”的语义并改注释）；补 Faith/Charges/空效果 Undo 测试。

---

## 3. 与 content / 21 章 / R0 对齐结果

### 3.1 52 条元数据逐字段比对（脚本，`content/powers.ron` @ main `46f4fda` vs `registry.rs::POWER_DEFS`）

- **52/52 完全一致**：`id`、`loc`、顺序（`PowerId.0 == 下标`）、`base_radius`、`max_radius`、`default_strength`、`cost_faith`、`cooldown_ticks`、`params`（`name/min/max/default` 及顺序）全部一致，无任何差异行。
- **分类映射**：content `Terrain→Terrain`、`Weather→Weather`、`Disaster→Cataclysm`、`Life→Life`；`Divine` 按 id 细分：`bless/curse/consecrate/relic_grant/ruin_relic/doom_start → Faith`，`pause_step_speed/undo/combo/cancel_hazard → Control`；与 21 §4.2 六分类（E1/E2 Faith、E10 Control）一致；`PowerCategory::ALL` 顺序 Terrain/Weather/Cataclysm/Life/Faith/Control 与 21 枚举顺序一致。
- **12 个 implemented id 对齐**：`raise/lower/rain/lightning_storm/fire/quake/meteor/spawn_person/heal/bless/curse/cancel_hazard` 全部在 content 52 条中真实存在，且与 21 章 §4.2 表（行 1/2/7/11/17/18/22/30/38/E1/E2/E10）名称/分类一致；其余 40 条为 `Placeholder`（`unimplemented`），`nuclear` `enabled=false/undoable=false`。
- **偏差/注意**：
  - `from_wb_data_defs`（`registry.rs:1629-1659`）只覆盖 `base_radius/max_radius/default_strength/cost_faith/cooldown_ticks/category` 并**强制 `meta.enabled = true`**（`:1646`）——用 `content/powers.ron` 覆盖后 `nuclear` 会从 `enabled=false` 变 `true`；且**不覆盖 `params`**（content `PowerParamDef` 未映射），未来内容改参数时 registry/handler 仍用镜像旧值；测试 `t0_registry_from_wb_data_defs_overrides_known_ids` 未测 `nuclear`/params（P2-1）。
  - `handlers.rs:52-58` `meta_of()` 读 `builtin_meta(op.power)` 而非运行时 `registry.meta()`，因此 `set_meta`/`from_wb_data_defs` 覆盖的半径/强度/参数对 handler 不生效（`set_meta` 注释 `:1613` 已承认“handler 半径校验仍读内建表”）；冷却/充能/信仰走 `registry.meta()`，两处元数据来源不一致（P2-1）。
  - `wb_data::PowerDef` 无 `enabled`/`handler`/`status` 字段（schema `crates/wb_data/src/schema/content.rs:225-253`），内容驱动状态/handler 映射需后续 R0/schema 决定（报告 open-3 已披露）。
- **21 章语义简化（非元数据）**：
  - `Resolution`（`power.rs:658-691`）字段名与 21 §4.1（`21-天气灾害与神话神力.md:579-588`）不一致：`terrain_ops` vs `terrain`、`hazard_ops` vs `hazards`、`weather_ops` vs `weather_cells`，缺 `scheduled`，多 `shape/cells/cancel_hazards`（R0 v0.4 候选可接受，但须登记并统一命名/补 `scheduled`，P2-6）；
  - `raise/lower` 衰减用 `1000 − d²·1000/r²` 线性平方衰减、量级 `1 + r/8 + strength/250` dm（r=30/600 → 中心 6 dm、边缘 3 dm），21 §4.2 写“余弦衰减、`(14+0.25×ra_m)×(strength/600)`”；`quake` 用全向下 `Lower`（无 21 的 `jolt=(u01−0.45)×2×M×10` 上下抖动/5×5 模糊/±12 dm 上限）；`meteor` 用 `2 + strength/100` 深度（无碗形/口缘/汽化/落水 `SetWater`）；`bless/curse` 固定 200/400 tick（21 为 blessing 表 `duration_ticks`）；`spawn_person` 无 `hunger Q12=1024`；`heal` 只回 hp/去 Curse（无 hunger/warmth/瘟疫聚落治愈）。报告已标注“示范/最小实现”，但表头“规格”易被误读为对齐，建议在报告与 R0 候选注明“简化版，完整公式见 21 §4.2 待补”（P2-6）。
  - `WeatherKind` 13 态/HazardKind 14 判别值与 21 §1.4 逐字一致（`power.rs:482-575`）。

### 3.2 40 占位“安全拒绝”语义

- `PowerStatus::Placeholder`：`gate_check`（`runtime.rs:604-606`）先返回 `InvalidParams("power handler not implemented")`，`UnimplementedHandler::resolve`（`handlers.rs:826-836`）同样拒绝；未知 `PowerId` 返回 `InvalidParams("unknown power")`；均写 `PowerFactKind::Refused` 事实（`record_refusal`）、不写 `last_used`、不生成灾害/天气、`edit_state.revision` 不变（`t0_placeholder_and_unknown_power_refused_with_fact` 验证）；`preview_readonly` 返回 `legal=false, refuse=Some(InvalidParams(...))`，UI 可列出/置灰。语义正确。

### 3.3 R0 v0.4 候选增量核对（报告 §9）

1. `CommandKind` 15 变体 + 0–14：与 12 §5.3 + 23/24 章一致；但**与 `wb_net` 既有 tag 表冲突**（P1-3），且 `WB_API_VERSION` 未升（P2-12）。
2. `wb_api::power` 字段/类型：`PowerEffects` 7 字段与 21 §4.1 完全一致；`PowerPreview` 8 字段一致；`Resolution` 命名/缺 `scheduled` 偏差（P2-6）；`PowerHost` + `PowerHandler::apply` 改签名与 V0-01 `V04-V006`（移除 `apply`）直接冲突（P1-2）。
3. `WorldView` 默认方法 `dimensions()/hazard()/hazards_in_radius()` + `HazardView`：向后兼容；但 arch `SimView` 未覆写 `dimensions()`（默认 `(0,0)`），接入时全部神力会 `OutOfBounds`（P2-15）；`wb_api::view.rs:257-270`。
4. `wb_sim::powers`：`PowerState` 比 21 多 `favor/cost_mode`（合理扩展），但未入段 16C/`world_hash`（P1-4）；`SimControl` 不进哈希符合 12 章 D10。
5. `EventKind` 建议追加 `PowerUsed/PowerRefused/PowerUndone`：当前用现有 `EventKind` 映射 + `PowerFact` 自有日志 + `Custom` 兜底，测试验证镜像；可接受，待 22 章 owner 决定是否新增枚举（报告 §9.5 已提）。

---

## 4. 测试有效性复核（35 项）

- **实跑**：`wb_sim::powers` 29（`tests.rs` 25 + `shape.rs` 4）、`wb_api` 16（原 12 + 新 4）、`wb_headless::powers_world_hash` 2；全过（见 §0 门禁）。
- **有效性评估**：
  - 强断言、非烟雾：`t0_raise_preview_matches_apply_and_is_deterministic`（`pv.affected_est==49`、实际 `affected==49`、`terrain_edits==affected`、`has_pending_hydro`、双实例回执/`state_fingerprint` 相等）；`t0_lower_respects_floor_and_extreme_values`（−255 下限、`i16::MAX` 溢出 BestEffort 不 panic、邻格仍下沉）；`t0_rain…`（moist 上升、火灭、WeatherCell、冷却 8/until=8、拒绝不生成天气体、2 条 Refused 事实）；`t0_fire…`（水格跳过/中心点燃/affected_est==affected/越界/半径/强度）；`t0_quake…`（冷却 60、tick 60 旧灾害过期、参数越界）；`t0_meteor…`（弹坑下沉/点燃/ttl=fall_ticks=30/冷却）；`t0_spawn_person…`（陆地/水拒/count/radius/目标类型/越界）；`t0_heal…`（hp 回满/去 Curse/空区域 NoTarget/半径越界/冷却）；`t0_bless_curse…`（Modifier/冷却 40/Person 目标/缺失目标/空区域/错误目标）；`t0_cancel_hazard…`（按 ID/按半径/无目标/越界/不存在/撤销恢复）；`t0_cooldown_charges_and_faith…`（Charges 2 次耗尽→回充→NoCharges；Faith 不足/扣 80/再拒；Free 不扣）；`t0_command_queue…`（队列排序/去重/控制面/Undo/非法倍速）；`t0_command_dispatch…`（SwitchWorld/Net epoch/Mod/Load/Export/Narrative 展示 vs 效果/Player peer/Mod 发 Power/Step 0）；`t0_undo…`（全图 32×32 逐字节恢复、栈空/0/65/超栈拒绝、取消灾害恢复）；`t0_stale_preview…`（revision 变化→stale=true、未预览→false）；`t0_determinism…`（12 神力双实例正/逆序提交回执/`state_fingerprint`/facts 相等、`edit_errors==0`）；`t0_story_fact_events…`（6 事实 6 事件、kind 映射、arg0=PowerId）；`t0_drag_line_and_rect…`（Line 5 格/Rect 6 格/角点裁剪 6 格）；`t0_edge_cases…`（半径/ttl/强度/越界/层/默认半径 45 裁剪 32×32）；`t0_weather_hazard_ttl_expire_and_limits`（TTL 99/100、219/220；天气 24 上限；灾害 32 上限；同类 1 上限；超限不丢既有）；`t0_power_host_trait_apply_matches_runtime_path`（经 `&mut dyn PowerHost` 直调 handler.apply 与 runtime 同源，冷却由 execute gate 拒）；headless（8 神力经 `CommandQueue` 阶段 1 → `world_hash` 变、双实例正/逆序一致、控制面不改哈希、`Undo(8)` 恢复 h0 且表清空、编辑 revision>0；越界/占位拒绝不改哈希；降雨改哈希/撤销恢复）。
  - **假阳性/盲区（P2-13）**：
    1. 默认全 0 参数未测 → 漏掉 P1-1（`tests.rs:647` 注释声称 age=1 却未断言，实际 0）；
    2. Undo 未测 Faith 隐式 0、Charges、`released_entities`/`state_fingerprint` 恢复（只测 Free 地形 + `last_used` 清空）→ 漏掉 P1-5；
    3. `from_wb_data_defs` 未测 `nuclear` enabled/params 保留 → 漏掉 P2-1；
    4. `Command::decode` 只测截断/非法 command tag/尾随，未测非法 bool（RecordReplay=2）、非法 issuer tag、player_op/narrative_action/net 子标签；
    5. 未测 `wb_net` 与本分支编码互操作（P1-3）；
    6. 未测 `handler.preview()` 与 runtime `preview_readonly` 在 tick 相关神力上的一致性（P2-5）；
    7. 未测 `cancel_hazard` `params[0]` 128 > `max_radius` 64；未测 `SwitchWorld(WorldId::ZERO)` 重复；未测 `enabled=false`；
    8. 未测 `preview.affected_est == affected` 在 EditState 拒绝 op（`i16::MAX` 溢出）时的差异（P2-10）；
    9. `t0_command_encode_decode_roundtrip_all_variants` 实际 15 组（每变体 1 种 Issuer），报告写“15 × 5 种 Issuer”不实（P2-14）；
    10. headless `world_hash` 只覆盖 `WorldMap`（extras 传空），不覆盖运行时表/`PowerState`；“Undo 恢复原哈希”不等于全状态恢复。
- **确定性测试**：`lightning_storm` 仅在 tick=3 双实例比对，未验证不同 tick 产生不同落雷（`shape.rs` 单测验证 `det_hash` 对 tick 敏感，可接受）；fire/meteor 同样只单 tick；`mix64` 盐值固定、无全局 RNG 已审阅确认。

---

## 5. 性能与预算复核

- **无基准/预算证据**（报告 open-8 已承认）：未新增 `bench.rs`/`results/*`，未给 `PowerRuntime` 每 tick/每命令 µs；`PERF_BUDGET.md` 阶段 1 预算（`Phase::Command` 20/50 µs，`crates/wb_sim/src/budget.rs:539`）未对照。
- **静态成本**：
  - `shape_cells`（`shape.rs:63-118`）对圆/矩形按 `(2r+1)²` 迭代，r=64 → 16641 次迭代 + 约 12.9k 格 `Vec<Cell>`；`handlers` 再生成等量 `TerrainOp`（每 op ~24–32 B）；`runtime` 再转 `EditOp`、`BTreeSet<(y,x)>` 快照 `TerrainBase`（约 20 B/格）、按 8192 分块提交；一次 r=64 raise 约数百 KB 临时分配 + 12.9k 次 `apply`（单 op 校验/写）；可接受单次命令但无分帧/上限。
  - `preview_readonly` 每次悬停调用 `resolve_op` 全量重算（不缓存上次 `(op, revision)` 结果），60 fps 悬停大半径会持续分配；`preview_op` 额外 `op.encode()` + hash（`runtime.rs:193-198`）。
  - `PowerView::in_radius`/`in_rect` O(N_entities) 线性扫 + 排序；`visible_chunks` 构造全部 chunk 列表；实体数量大时（与 `wb_sim::life::Roster` 合并后）需索引。
  - `state_fingerprint` 全图逐格写哈希，仅测试/审计用（报告已注明），勿放热路径。
  - 无浮点、无墙钟、无 HashMap 迭代、无 panic/`unwrap`（非测试路径检查：`handlers/runtime/registry/state/shape` 无 `unwrap/expect/panic/unsafe/Instant/f32/HashMap`；`Vec::with_capacity`/`sort_by_key` 确定）。
- **建议**：补 `wb_sim` powers 微基准（raise r=30/64、fire r=38、rain r=45、lightning_storm r=55、spawn_person 16、cancel 32 灾害），对照 `Phase::Command` 预算并写入报告；对 `preview_readonly` 加 `(revision, op_fingerprint)` 单条缓存或限制预览步进；大范围地形改造按 `MAX_POWER_TERRAIN_OPS_PER_TICK` 分帧/时间轮续做（与 open-8 对应）；`PowerView` 实体查询换 `Roster` 空间索引。

---

## 6. 集成与可合并性

- **worktree 状态**：`i6-powers-handlers` `git status --short` 为空，HEAD `b65b427`；主仓 `game` 审校起点 main `8b3d26e`（较任务书 `46f4fda` 又合入 wx/net/atlas 等），审校期间被其他进程切到 `3d59423` 且有合并暂存冲突（`wb_api/src/lib.rs`、`wb_headless/src/{cli,lib}.rs`、新增 `wb_api/src/sim.rs`）——**非本审校所为，未触碰**。
- **文本合并**：`git merge-tree --write-tree main b65b427`（main=`8b3d26e`）→ exit 0、tree `d88148e`、**无文本冲突**；`wb_sim/src/lib.rs` 的 wx 导出块与本分支 `pub use powers::{…}` 可自动合并（需人工确认导出顺序）。
- **语义合并风险（高）**：
  1. `wb_net` 命令 tag/`PlayerOp`/wire 冲突（P1-3）：合并后编译可通过但联机/回放编码断裂，须在合并前或紧随统一；
  2. `PowerHandler` 与 V0-01/arch 冲突（P1-2）：若 V0-01 先合，本分支 `apply`/`PowerHost` 需改；若本分支先合，V0-01 的“移除 apply”与 arch 的 `SimSession::apply` 需改；
  3. `wb_sim::wx` 已合入 main：`PowerRuntime` 自建 `hazards/weather` 表与 wx 重复（P1-4），`cancel_hazard`/`hazard()` 与 wx 不互通；`PowerState` 未入存档；
  4. arch `SimView` 未实现 `WorldView::dimensions()`（默认 `(0,0)`），若直接接入本分支 handler 会全部 `OutOfBounds`；
  5. `wb_app` 未接线（报告 open-1），UI-SCR-05/PLY-13/14 仍无消费方；`wb_headless` 仅在新增测试中用 `PowerRuntime`，未接入真实 `real_driver`/CLI。
- **合并建议顺序**：主进程先裁决 P1-1（参数哨兵，改 `wb_api::PowerOp`/handlers/tests，建议本分支合并前修）与 P1-2/P1-3（契约/线格式统一）；合并时 `git merge main` 解 `wb_sim/src/lib.rs` 导出；紧随修 P1-4（最小火蔓延 + 挂 wx/`ScheduledOp` + `PowerState` 入档）与 P1-5（Undo 完整性）；`wb_app` 接线作为后续 V0/UI 任务。
- **是否可合并**：**可合并（有条件）**——文本无冲突、门禁全绿、核心契约与 12 示范 handler 可用；但 **P1-1 强烈建议合并前修**（否则 UI 默认施放 fire/meteor 无效），P1-2/P1-3 须由主进程在合并前后裁决收口，P1-4/P1-5 在 `wb_app` 接线前闭合。

---

## 7. P2 汇总（文件:行 + 建议）

1. **P2-1 `from_wb_data_defs`/`set_meta` 与 handler 元数据不一致**：`registry.rs:1646` 强制 `enabled=true`（覆盖 `nuclear=false`）、`:1634-1657` 忽略 content `params`；`handlers.rs:52-58` `meta_of` 读 `builtin_meta` 而非运行时 registry（覆盖半径/强度/参数不生效）。建议：保留 `enabled`（或按 content/约定 `nuclear=false`）、映射 `params`、`meta_of` 改为经 `PowerHost`/registry 注入或让 handler 接受 `&PowerMeta`；补测试。
2. **P2-2 quake `params[1]` radius 只校验不使用**：`handlers.rs:494` `_param_radius = param(op, meta, 1)?`（content 70–225 default 100）；实际半径取 `op.radius`/base 64。报告 §4 写“参数校验”，但用户设 `params[1]=225` 无效果。建议：用 `param_radius` 作为半径（与 `op.radius` 约定明确优先级），或从 content/参数表移除该参数。
3. **P2-3 `cancel_hazard` 半径上限不一致**：`handlers.rs:771-782` 允许 `params[0]` 到 128，而 `op.radius > max_radius(64)` 拒绝；content `cancel_hazard` `max_radius=64`、`params.radius max=128` 本身冲突。建议统一上限（registry/content 对齐 64 或 128）并在 handler 用同一校验。
4. **P2-4 `TargetRef::Cell` 覆盖中心未普遍生效**：报告 §4 通用校验称 `Cell(c)` 覆盖中心；实际仅 `spawn_person`（`handlers.rs:620-624`）、`heal/bless/curse`（`target_center` `:186-193`）、`cancel_hazard`（`:792-796`）使用；`raise/lower/rain/lightning_storm/fire/quake/meteor` 仍用 `op.center`，`shape_cells`（`shape.rs:71-72`）也用 `op.center`；且 `heal/bless/curse` 的 `cells`/`bbox` 以 `op.center` 计算、实体目标以 `c` 计算，预览 bbox 与实体范围可能错位。建议：统一 `effective_center(op)` 并传入 `shape_cells`；或对不适用的 `target` 明确 `NoTarget`。
5. **P2-5 `PowerHandler::preview` 固定 `Tick::ZERO`**：`handlers.rs:136-141` `preview_of` 调 `resolve(view, op, Tick::ZERO)`；`fire`/`lightning_storm`/`meteor` 的 `det_hash` 依赖 tick，直接调用 trait `preview` 得到的 `affected_est`/`bbox` 与真实 tick 执行不一致；`runtime.preview_readonly` 成功路径自行按实际 tick 重算（`runtime.rs:690-709`），失败路径仍取 handler.preview 的 `affected_est`（`Tick::ZERO`）。建议：`PowerPreview` 的 `tick` 由 runtime 填；handler 的 `preview` 若需 tick 应增加 `preview_at(view, op, tick)` 或让 `resolve` 接受 `tick`（已是）并由 runtime 统一调用；文档明确“仅 runtime 预览同源”。
6. **P2-6 21 章类型/公式简化偏差**：`Resolution` 字段命名（`terrain_ops/hazard_ops/weather_ops` vs `terrain/hazards/weather_cells`）与缺 `scheduled`（`power.rs:658-691` vs 21 `:579-588`）；`raise/lower` 衰减/量级、`quake` 无上下抖动/5×5 模糊/±12 dm、`meteor` 无碗形/口缘/落水 `SetWater`、`bless/curse` 固定时长忽略 `blessing_id`、`spawn_person` 无 hunger、`heal` 无 hunger/warmth/瘟疫聚落治愈、`cancel_hazard` 直接删除记录而非置 `Cancelled` 态。建议：报告/R0 候选明确标“示范简化版，完整公式待 V1”，并把 `scheduled` 列入 R0 v0.4 增量。
7. **P2-7 来源/状态校验缺口**：`runtime.rs:765-788` `PlayerCmd` 在 `Issuer::Local` 下不校验 `pc.player`（`Issuer::Player(peer)` 才校验 `peer == pc.player`）；`ModCmd.mod_id == Issuer::Mod(id)`、`NarrativeCmd.narrative_id == Issuer::Narrative(id)` 未校验（23 §2.2 要求）；`SwitchWorld(WorldId::ZERO)` 因 `world_id==ZERO` 哨兵可重复绑定不拒绝（`:815-825`）；`gate_check`（`:600-625`）未检查 `meta.enabled`（`nuclear` 仅靠 Placeholder 拒绝，未来已实现但 disabled 的神力可被施放）。
8. **P2-8 事实记账边缘**：`runtime.rs:756-866` 对 Mod/Narrative 来源的 `Power`、Player peer 不匹配、Load/Export/Mod/Narrative 拒绝不写 `PowerRefused` 事实；`record_refusal` 用 `active_seq`（`:962-972`），经 `handler.apply(&mut rt)` 直调时 seq=0；多灾害 `cancel_hazard` 循环每条写 `Cancelled` 事实（`:1190-1204`），但 `effects.facts` 固定 1（`:1261`）；`undo` 对每条 entry 写 `Undone` 事实（`:948-956`）。建议：统一拒绝事实入口（含来源非法）、`effects.facts` 按实际写入数计。
9. **P2-9 Undo 细节**：`runtime.rs:1235-1253` 注释与条件不符（零效果也压栈，见 P1-5）；`undo` 恢复 `removed_hazards` 用旧 `expire_tick`（`:926`）可能立即过期；`state_fingerprint`（`:1285-1375`）不含 `receipts/history/control/world_id/next_*_id/last_preview`，撤销后 tick/last_seq 不回退导致指纹不恢复；`undo` 恢复地形不恢复 `eco`/`temp`（神力未改，可接受但注明）。
10. **P2-10 预览估计与执行偏差**：`Resolution::affected_est`（`power.rs:692-703`）按计划 op 数计，`execute_resolution` 的 `terrain_changed` 取 `EditState` 实际改变数；BestEffort 拒绝溢出/越界 op 时实际 < 预估（`tests.rs:302-333` 的 `i16::MAX` 场景，测试未断言相等）；`preview_readonly` 失败路径 `PowerPreview::refused`/handler.preview 用未规范化 `op.radius`；`preview_from_resolution`（`handlers.rs:116-133`）对 `PowerShape::Cell` 强制 `hit_circle radius 0`，但 `cancel_hazard` 目标 Hazard 用 `h.radius` 却 shape=Cell → 预览 `hit_circle` 半径 0 与 `res.radius` 不一致。建议：预估改为按可执行 op 过滤（与 handler 同条件）或文档注明“上限估计”；统一 `hit_circle` 规则。
11. **P2-11 性能/预算缺口**：见 §5（无基准、预览全量重算、无分帧/缓存、O(N) 实体扫描）。
12. **P2-12 API 卫生**：`wb_api/src/lib.rs:62` `WB_API_VERSION` 仍 1（破坏性变更未升）；`wb_api::PowerHandler::apply` 默认实现把执行逻辑放在契约 crate（与 V0-01 收窄相反）；`PowerRuntime::{power_state_mut,registry_mut,apply_edit,set_entity_hp}` 为测试公开；`POWER_DEFS` 52 条 Rust 镜像与 content 双份（当前一致，长期漂移风险）；`PowerView::visible_chunks` 全量分配、`settlement_summary` 恒 `None`（与真实模拟合并前占位，已注明）。
13. **P2-13 测试缺口**：见 §4 十条（默认参数、Undo 状态、from_wb_data_defs、子标签解码、wb_net 互操作、handler.preview、cancel 半径、SwitchWorld ZERO、enabled、溢出 affected_est、15×5 Issuer、headless 哈希仅 map）。
14. **P2-14 报告不实/过宽**：报告 §7.1 “15 变体 × 5 种 Issuer 往返”实为 15 组（`command.rs:1144-1163`）；§4 表 `spawn_person age 默认 1`、`fire intensity 默认 600`、`meteor ignites 默认 1` 对 `params=[0;4]` 不成立；§3 `nuclear enabled=false` 在 `from_wb_data_defs` 后不成立；§5 “撤销…恢复 favor”在隐式 0 不成立；§7.2 “preview=apply 逐值相等”仅干净地图；未披露 V0-01/`wb_net`/arch 冲突（建议在报告 §9/§10 补“R0/跨分支冲突”小节）。
15. **P2-15 集成接线**：`PowerRuntime` 未接 `Scheduler`/`Phase::Command`（`phase.rs:50` 仅定义阶段；全仓 grep 无 `PowerRuntime` 调用点除自身测试/headless 测试）；未接 `wb_app`/`wb_render`（报告 open-1）；未接 `SimSession`/`CommandSink`；`PowerState`/表未入存档/`world_hash`；arch `SimView` 缺 `dimensions()`；`wb_sim` 不依赖 `wb_save` 符合分层，需组合根注入存档/哈希 provider。
16. **P2-16 小项**：`apply_op` 不校验 `seq`/不更新 `last_seq`、`tick < self.tick` 时 `advance_tick` 不降 tick 但 `expire_tick`/冷却以传入低 tick 计算（`runtime.rs:724-733, 589-597`）；`apply_command` 的 `_ => NotAllowedInState` 对 `#[non_exhaustive]` 兜底（`:863-865`）；`Command::encode` `Load/Export` 路径有损（已文档化）；`Command::decode` 只做结构校验不校验 `strength<=1000`/半径语义（语义在 resolve 校验，可接受）；`step_command_phase` 内 `advance_tick` 与 `apply_command` 重复调用（同 tick 幂等，无害）；`meta_of` 错误信息对未知 id 与占位均为 `InvalidParams`（可接受）；`POWER_DEFS` 里 `tornado` 同类上限 8、`plague` 2 与 content 无对应字段，属自拟初值应标 `[设计初值]`。

---

## 8. 复核结果与证据

- **门禁实跑**（`CARGO_TARGET_DIR='E:\rust\target-review-powers'`）：
  - `cargo fmt --check` → 0（FMT_OK）。
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` → 0（Finished dev profile，0 warning）。
  - `cargo test --workspace --locked` → 0（48 test binary ok，1311 passed / 0 failed；`wb_api` 16、`wb_sim::powers` 29、`wb_headless::powers_world_hash` 2）。
- **内容对齐复核**：脚本解析 `content/powers.ron` 52 条与 `POWER_DEFS` 52 条，逐条比 9 个字段 + params 四元组，0 差异；12 implemented id 全部命中；类别映射核对通过。
- **合并面**：`git merge-tree --write-tree main b65b427`（main=`8b3d26e`）exit 0、无冲突；语义冲突见 §6（`wb_net`/V0-01/arch/`wx`）。
- **只读约束**：未修改 worktree 任何文件（`git status --short` 空）、未改分支、未合并、未做 git 写、未访问 `repos/`；仅新增本报告 + `-SUMMARY.md` + 追加 INBOX 1 条（docs 仓库）。

---

## 9. 给主进程的建议（裁决项）

1. **合并前修 P1-1**（参数 0 哨兵）：在 R0 v0.4 登记 `PowerOp.params` 显式可选/哨兵方案，改 `wb_api::PowerOp`/`handlers::param`/`make_power_op`/测试，确保 `make_power_op` 默认行为 = content 默认值（fire 600/quakes 700/meteor ignites=1/spawn_person age=1）；同步修正报告 §4/open-5。
2. **裁决 P1-2**：推荐采纳 V0-01 的只读 `PowerHandler`（仅 `preview`/`resolve`）+ `wb_sim::session::PowerService`/`CommandSink` 写路径，移除本分支 `wb_api::PowerHost`/`apply` 默认实现（把 `apply_op`/`execute_resolution` 留在 `wb_sim::powers::PowerRuntime`，由 `PowerService` 调用）；同步 arch `SimSession::apply` 与 V0-01 报告；bump `WB_API_VERSION` 或明确 pre-1.0 例外；在 R0 v0.4 登记 `Resolution` 命名/`scheduled`/`PowerHost` 处置。
3. **合并前/紧随修 P1-3**：以 `wb_api::CommandKind::tag()` + `Command::encode/decode` 为唯一线格式；让 `wb_net::command::kind_tag`/`wire::{encode,decode}_command` 委托/对齐；统一 `PlayerOp`（合并 `Time`）；补跨 crate 往返测试与 `wb_net` 回归。
4. **紧随修 P1-4/P1-5**：最小火蔓延 + `WeatherCell`/`Hazard` 持续效果/延迟落体/余震（`ScheduledOp` 或直接挂 `wb_sim::wx`）+ `PowerState`/表入 16C/`world_hash`；Undo favor/`released_entities`/零效果入栈修复与测试。
5. **P2 批量**：P2-1（from_wb_data_defs/params/enabled/meta_of）、P2-2/P2-3（quake radius、cancel radius）、P2-4（TargetRef::Cell 统一）、P2-5（preview tick）、P2-14（报告更正）建议随修复批次完成；其余入 hardening backlog。
6. **后续任务**：40 占位 handler 补全（按 21 §4.2，报告 open-2 建议拆 `i6-powers-b/c`）；`wb_app` UI-SCR-05 神力面板 + `PowerTool` 预览/施放接线（open-1）；与 `wb_sim::wx`/`life::Roster`/`poli` 合并（open-4）；参数显式化后的回放/网络兼容（open-5）。

---

## 10. 审校记录

- 审校时间：2026-12-17；审校对象 `feat/i6-powers-handlers @ b65b427`（worktree `E:/新worldbox项目调查/game-worktrees/i6-powers-handlers`）。
- 阅读：`docs/I6_POWERS_HANDLERS_REPORT.md` 全文；`wb_api/src/{command,power,view,codec,lib}.rs`；`wb_sim/src/powers/{mod,state,shape,handlers,registry,runtime,tests}.rs`；`wb_headless/tests/powers_world_hash.rs`；`wb_world/src/edit/{op,apply}.rs` 相关段；`content/powers.ron`；21/12/23 章相关段；`CONTRACTS-R0.md` TYPE-04…16；`V0_01_WBAPI_CONTRACTS_REPORT.md` 相关段；`ARCH_SIM_COMPOSITION_ROOT_REPORT.md` 相关段；main `wb_net/src/{command,wire}.rs` 相关段；`wb_sim/src/{phase,command}.rs` 相关段。
- 结论：**有条件通过（7.0/10），P0=0 / P1=5 / P2=16；可合并（有条件）**。

---

## 11. 修复复验（`i6-powers-fix`，commit `e546005`；基于 `b65b427` + 合并 `main @ a84e261`）

> 修复分支：`feat/i6-powers-handlers` worktree `E:/新worldbox项目调查/game-worktrees/i6-powers-handlers`；修复报告：`game/docs/I6_POWERS_HANDLERS_REPORT.md` §11。主进程最终裁决：`PowerHandler` 以 **main `b0eeaf6` 口径**为准（只读 `preview` + `resolve`，无 `apply`；写路径由 `wb_sim::session::PowerHost::apply_power` / `wb_sim::powers::PowerRuntime` 执行同一 resolve 结果），`wb_net` 线格式以 main 既有 `kind_tag`/`WBN1` 为权威，持续效果以 `wb_wx` 为准（允许明确降级 + TODO）。

### 11.1 P1×5 处理结论

| 编号 | 处理 | 证据/测试 |
|---|---|---|
| P1-1 | **已修**：`PARAM_USE_DEFAULT = i32::MIN` 哨兵；`param()` 取 content 默认值，字面 `0` 合法；`make_power_op`/`default_op` 填哨兵 | `t01_default_params_all_12_handlers_use_content_defaults`（12 神力默认/字面 0/非法参数） |
| P1-2 | **已修（按 main b0eeaf6 最终口径）**：`wb_api::PowerHandler` 只读 `preview`+`resolve`（去除 `apply`/`PowerHost`）；`PowerRuntime::{apply_op,apply_command}` 执行同一 resolve；`SimSession` 适配新 `PowerPreview`/`Resolution` 并保留 `PowerHost::apply_power`；`WB_API_VERSION` 1→2 | `t0_handler_resolve_and_runtime_apply_are_same_source`、`session_root::power_handler_trait_roundtrip`、`wb_api` 对象安全测试 |
| P1-3 | **已修**：`CommandKind` 15 标签与 `wb_net::command::kind_tag` 逐值对齐（`Power=0x0001/Pause=0x0002/Step=0x0003/Speed=0x0004` + 追加至 `0x000F`）；`TargetRef` 标签 `1..=10` 对齐；`wb_net::wire::encode_command` 委托 `Command::encode`，`decode_command` 全 15 变体；`PlayerOp` 标签统一 + `player_op_to_api` | `wb_net/tests/cross_crate_command_codec.rs`（4 项：字节一致/15 标签常量/PlayerOp 转换/目标往返） |
| P1-4 | **部分修 + 明确降级**：新增每 8 tick 最小确定性火蔓延（经 `EditState`）；`MAX_HAZARDS`/`MAX_WEATHER_CELLS` 改为 `wx` 常量别名；**运行时 `hazards`/`weather` 表与 `wb_sim::wx` 单表合并仍顺延**（已在报告中标注降级/TODO，open-4）；`PowerState` 入档/`world_hash` 仍 open | `t01_fire_spreads_deterministically_every_8_ticks`；报告 §5/§10/§11 |
| P1-5 | **已修**：`prev_favor=None` 撤销移除 `favor` 键；`UndoEntry.released_delta` 回退 `released_entities`；新增 `prev_charge_ready` 回滚；仅 `undoable && affected>0` 入撤销栈 | `t01_undo_restores_favor_charges_released_ledger_and_skips_zero_effect` |

### 11.2 P2 处理（12/16 已修，其余顺延）

已修：P2-1（`from_wb_data_defs` 保留 `enabled`，params/meta_of 部分顺延）、P2-2（quake `params[1]` 有效半径）、P2-3（cancel_hazard 上限统一 128）、P2-4（`TargetRef::Cell` 统一覆盖中心）、P2-5（失败预览统一 `refused`，tick=0 文档化）、P2-6（报告标注简化公式）、P2-7（`enabled` 检查、`SwitchWorld(ZERO)`、`Issuer::Mod/Narrative` id 一致性）、P2-8（`effects.facts=1+Cancelled`、来源非法拒绝写事实）、P2-9（零效果入栈、charge_ready 回滚）、P2-10（`hit_circle` 规则、`affected_est` 上限说明）、P2-12（`WB_API_VERSION=2`）、P2-14（报告更正）；另 P2-16 修 `apply_op` seq 去重/低 tick 有效刻。顺延：P2-11（基准/预览缓存）、P2-13 部分（子标签解码等）、P2-15（`PowerRuntime` 接 `SimSession`/`wb_app`/`CommandSink`）、P2-1 params 注入（受 `&'static` 元数据与只读 trait 限制）。

### 11.3 合并与门禁（修复轮实测）

- `git merge main`（`b0eeaf6` → `9a12f0e` → `a84e261`）：冲突仅 `crates/wb_api/src/{command,power,lib,view}.rs`，按并集解决（保留 V0-01 `CommandSink`/`chronicle`/`save`/`session` 与 i6-powers 全部实现）；`wb_headless/tests/full_stack.rs` WBH2 金值以 main 为准未改且通过。
- `cargo fmt --check` → 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` → 通过（0 warning）；`cargo test --workspace --locked` → 通过（**1792 passed / 0 failed**，60 test binary；含 `wb_sim::powers` 33、`wb_api` 33、`wb_net` 103+、`wb_headless::powers_world_hash` 2；最终计数见修复提交说明/报告 §8）。
- **结论：可合并；P1×5 中 4 项完全闭合、P1-4 持续效果/wx 单表为明确降级顺延（不阻塞合并，须在组合根/`wb_app` 接线前闭合）；P2 已修 12/16。**
