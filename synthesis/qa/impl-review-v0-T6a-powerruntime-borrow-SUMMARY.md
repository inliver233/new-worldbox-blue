# V0-T6a `PowerRuntime` 借用化重构 · 独立审校摘要（任务 `review-t6a`）

**结论：有条件通过（Conditional Pass，作为 T6 收尾基线与 T5 集成输入），不可按现状直接合并 main｜总评 7.4/10（分支自身 7.9 / 合并就绪 6.3）｜P0×0 / P1×6 / P2×13。** 详版 `synthesis/qa/impl-review-v0-T6a-powerruntime-borrow.md`。

**对象**：`feat/v0-T6a-powerruntime-borrow @ d6e7bc6`（1 ahead of `f90f873`；main 审校时 `f67303a`，50 ahead；16 文件 +1825 −252；零新依赖、`wb_api` 零改动、`handlers.rs`/`state.rs`/`shape.rs` 零改动）。

**独立复核（只读 worktree `game-worktrees/review-t6a` + `E:\rust\target-review-t6a`，用后已清理）**
- `cargo fmt --check` 通过；`cargo test -p wb_sim --lib powers --locked` **33 passed**；`--test powers_session` **9 passed**；`--test session_root` **21 passed**；`--test bootstrap` **24 passed**；`cargo test -p wb_headless --test powers_world_hash --locked` **2 passed**（合计 89 项 0 失败）。未复跑 clippy 与全 workspace（报告称 2117 passed，未独立复核）。
- `git merge-tree --write-tree main d6e7bc6` 试合：**5 文件冲突**（`session/mod.rs`1 hunk、`session/systems.rs`2、`session/tick.rs`1(345-410)、`tests/bootstrap.rs`1、`tests/session_root.rs`1）；`host.rs`/`lib.rs`/`powers/*` 自动合并但需语义并集。

**借用化核心（通过）**
- `PowerRuntime` 已无 `WorldMap/EditState/StoryState` 字段（`runtime.rs:344-367`）；`new_for_session` 仅 `WorldMap::memory_estimate` 校验不分配世界（`:377-409`）。`SimSession` 与 `PowerSystem` 共用同一 `Arc<RwLock<WorldMap>>`、同一 `EditState`、同一 `PowerRuntime`（`host.rs:485-492,616-623`；`tick.rs:261-274`；`system.rs:82-84`）；`SessionPowerHost::from_session` 克隆 `Arc` 非地图（`host.rs:1471-1490`）。无 `unsafe`（`#![forbid(unsafe_code)]` 保持）；锁序无重入/死锁路径。
- 52 神力：12 示范 + 40 占位 handler 源码与基线逐字一致；33 项既有单测仅改导入别名（`PowerHarness as PowerRuntime`）全绿；行为有意差异 3 处：`spawn_person` `PermId` 高区基址 `0x4000_…`（`runtime.rs:55,1278`）、`state_fingerprint` 去地形/加 `active_seq`+`next_*_id`+`history.len()` 且联合指纹新种子 `"PWRWRLD1"`（非逐字节同值，确定）、`has_fire` 门控（无火时 8-tick 扫描 O(1) 改进）。会话 `preview.affected_est` 改按 handler 计划计数（`rain` 等口径变化）。

**P1×6**
- **P1-1（存档必失败）**：`save.rs:342-372` `put_command` 非 Power 写 255、`get_command` 拒绝；`Undo`/控制命令入 `command_log`（`tick.rs:272`）→ `save_bytes` 成功而 `restore_from_bytes` 必 `Decode("unknown command kind tag")`（现有测试未覆盖 Undo+存档）。
- **P1-2（队列/时钟）**：`tick.rs:253` 仍用 `drain_into`（不看 `commit_tick`）+ `runtime.rs:869-874` 以 `cmd.commit_tick` 推内部时钟 → 未来刻命令提前结算、运行时冷却/TTL/火蔓延时钟跳到会话 tick 前；main 已修 `drain_due_into`（A-P1-1），分支 `session_root.rs:694-712` 仍断言旧语义；合并必须取 main 并改测试。
- **P1-3（API 危险）**：`SessionPowerHost::{apply_power,apply_op,apply_command,undo}`（`host.rs:1515-1538`）直写世界但不进 `command_log`/`stats` → 用后 `save_bytes→restore_from_bytes` 哈希不符（重放型存档）。
- **P1-4（T6 验收/合并必改）**：新 `PowerSystem` 路径只推 `FxEvent`（`tick.rs:269,343-354`），不推 `SessionEvent::{PowerUsed,PowerRefused}`（分支基线无 `session_events`）；越界在 `SimSession::apply_command` 提前 `Err(PowerRefused)` 不入队（`host.rs:935-938`），提交期拒绝事件语义需与 T4 B-P1-1 统一。
- **P1-5（火蔓延回归）**：`has_fire` 只由自身点火/harness `apply_edit` 置位，`mark_fire` 为 `pub(crate)` 且会话不调用（`runtime.rs:413,579-581,1257-1259`）→ wx Wildfire/真实段恢复等外部火源永不蔓延。
- **P1-6（控制面静默 Applied）**：有 `PowerSystem` 时 `Pause/Step/Speed/SwitchWorld/AutoSave/RecordReplay/SetReplayMarker/Narrative/Net` 被 `PowerRuntime::apply_command` 返回 `Applied` 并写入无人读取的 `PowerRuntime.control/epoch`（`runtime.rs:917-1016`；`tick.rs:261-268`），相对 main 旧 `Refused(NotAllowedInState)` 是行为变化，且违反 T6 卡「Pause/Step/Speed 在 submit 拒绝」。

**P2×13 要点**：revision 域不一致（`self.revision` vs `edit.revision()`；`host.rs:1319/1543`、`runtime.rs:1206-1212`）；`apply_power` 文档称等价 `apply_op` 实无 seq 去重（`runtime.rs:807-817`）；`runtime.rs:14`/`powers/mod.rs:14` 过期 `StoryState` 注释；指纹布局/`has_fire` 不入指纹；`snapshot_entities` `flags=age` 且不计人口（`system.rs:101`）；`apply_power` 全门禁 vs `apply_command` 仅边界门禁不一致；`MAX_POWER_RADIUS=32` vs `meta.max_radius≤64`；`recharge` 每 tick 分配 Vec 扫 52 条（`state.rs:101-122`）；`facts`/`receipts` 无界且全量入哈希；构造尺寸不校验运行世界；`PowerSystem::encode_state/decode_state` 空实现（真实段 T2 会丢 `PowerState`）；硬编码 `PowerRegistry::builtin()`（未接 `ContentBundle`/`from_wb_data_defs`）；`PowerHarness` 公开面编入生产库。

**集成必改（integ-t56）**：`tick.rs` 以 main 为底（`drain_due_into`、wheel/auto-save、`session_events`、`chronicle.ingest_story`）+ 嵌 PowerSystem 路径 + 推 `PowerUsed/PowerRefused`（与 T4 桥去重）+ `push_power_fx`；`systems.rs` trait 取 main 一份（main 已有 `as_any/as_any_mut` 且全系统实现）仅加 `PowerSystem`；`host.rs` 保留 main 新字段/`terrain_snap`/`cached_terrain_digest`/`session_events`/`chronicle` 并叠加分支委托/注册/`SessionPowerHost`（与 T4 去重 `system_as*`）；系统数 6→7（再并 T5 fauna 为 8），改 `bootstrap.rs`/`session_root.rs`/`powers_session.rs:644-645`；`ports.rs::submit` 改经 `preview_readonly` 门禁；`save.rs` 扩展命令编码；命令面收窄；`has_fire` 覆盖外部火源；重录 state_hash/world_hash 金值。

**T6 收尾清单（后续 T6 卡）**：① `SessionEvent::{PowerUsed,PowerRefused}` + 提交期拒绝事件语义裁决（与 T4 去重）；② `PowerState` + `PowerSystem::encode_state/decode_state` 入真实段 16C/16E（冷却/充能/信仰入档）；③ `put_command/get_command` 支持 `Undo`/控制命令（修 P1-1）；④ `drain_due_into` + 会话 tick 口径 + 删/禁 `apply_world_command` 占位；⑤ `Pause/Step/Speed` 在 submit 拒绝、其余控制面路由/拒绝；⑥ `ports.rs::submit` 与 `PowerHost::apply_power` 门禁统一；`SessionPowerHost` 改为入队或标测试专用；⑦ `PowerFact`/回执 → `ChronicleBridge`/`StoryState`/`SimChronicle`（`history_event_for` 现 `pub(crate)`）；⑧ `PowerRegistry::from_wb_data_defs(&bundle)` + `PowerId` 映射；⑨ `hazards/weather` 与 `wx::{HazardTable,Weather}` 单源 + `PartsHash.weather`；⑩ 半径口径统一；⑪ `spawn_person` 实体并入 `LifeSystem` 名册/人口/`EntityExtView`；⑫ `stale` 标记与 revision 域统一、`affected_est` UI 对齐；⑬ `recharge` 早退、`facts/receipts` 上限、文档清理、`PowerHarness` 收窄。

**报告一致性**：分支报告 §1/§2/§3/§4/§5 核心声明属实（独立实跑一致）；**漏报** P1-1/P1-2/P1-3/P1-5/P1-6 及 P2-2/P2-3；「state_fingerprint 口径」措辞易误读为逐字节同值（实为布局/种子变化）；clippy 与全 workspace 未独立复核。

**证据**：`synthesis/qa/impl-review-v0-T6a-powerruntime-borrow.md` §0–§11；日志 `game-worktrees/review-t6a-test-{lib,int,headless}.log`；`git merge-tree` 树 `d944c941…`；对照 `V0_INTEGRATION_WIRING_PLAN.md` §3 W4/§4.2 T6、`impl-review-v0-08-slice-run-SUMMARY.md`、`impl-review-v0-T3-T4*.md`。
