# V0-T5 Fauna 持久化编解码 + `SimView::entity_ext` · 独立审校摘要（任务 `review-t5`）

**被审**：`feat/v0-T5-fauna-save-view @ f602f94`（基线 `main@4f5525d`，ahead 1 / behind 5；对照 `main@f67303a`）。**结论**：**有条件通过（Conditional Pass）｜评分 7.0/10｜P0 = 2 / P1 = 3 / P2 = 9**；详版 `synthesis/qa/impl-review-v0-T5-fauna-save-view.md`；Agent Note `synthesis/qa/agent-notes/review-t5/implemented/testing/2026-12-21-v0-T5-review.md`（tree/format verify 均 ok）。

**验收实况**：编解码（`WBFA`/`WBSF` 全字段覆盖、`state_hash` 逐位一致、严格拒载、确定性、原子 `decode_state`、`SUB_16G_FAUNA` 辅助）与 `SimView::entity_ext`（13 字段、O(log n) 二分、快照不可变、人+动物混合排序）**通过**；但任务卡 T5 的核心接线在分支**未做**（分支报告 §8.1–8.3 自认，依赖 T2/T3/T4）：`from_bootstrapped`/`from_world_inner` 不注册 `FaunaSystem`（`host.rs:503-530,661-679,730`）→ 默认会话 0 动物、240 tick Agent 验收不可达；`save_bytes/restore_from_bytes` 仍是回放型不写 16G（`session/save.rs:346`、`host.rs:1225/1242`）→ save@120→load 不可达；tick 未调 `append_fauna_events`（`fauna/system.rs:160-162`、`tick.rs`）→ 动物编年史事件为 0。`behaviors` 38 passed 保持绿。

**P0（2）**
- **P0-1 未注册 FaunaSystem**：`host.rs:503-530`（`from_world_inner`）、`:661-679`（`from_bootstrapped`）无 fauna push，`bootstrap_fauna` 仅存不用；系统表仍 6 项。
- **P0-2 真存档路径未接 16G**：`session/save.rs:346`、`host.rs:1225/1242`；手工注册的 `FaunaSystem` 读档即丢；`encode_fauna_subzone/decode_fauna_subzone` 已备好待 T2。

**P1（3）**
- **P1-1 解码内存放大/缺上界**：`fauna/snapshot.rs:694-707,724-725,750,768-769,776,783,844-845`（`fauna/state.rs:532-549`）——`width/height` 未限（65535² → `SpatialIndex` ≈ 384 MiB）、`with_capacity` 按声明计数（~85+48+48 MiB）、`next_id ≤ 1<<24`（16+64 MiB）；与 main `f67303a` D-28 容量钳制规范不一致。
- **P1-2 verify-v0 空字段仅部分改善**：`fauna/view.rs:161,163,173` 恒 `name_key=0`/人类 `target=None`/`facing=EAST`，`SimView::resolve_name` 未实现 → NAME 恒空、人类 TARGET 恒空；人类 `Move` 仅 `Presence::InTransit`；且 `wb_app` 观察器（main `app_shell.rs:921-927,961,977,978`）用自有 `GameSession`、不消费 `entity_ext`（T8d）。
- **P1-3 FaunaEvent→编年史桥未接**：`tick.rs` 无 `append_fauna_events` 调用，`last_events` 无消费者（T4）。

**P2 要点（9）**：无 `tests/fauna_session.rs`（计划门禁 `--test fauna_session` 落空）；`decode_state` 吞 `FaunaError` 原因（`system.rs:148-149`）；`ext_entities` 不去重（`view_source.rs:95,174-180`）；`build_view` 每次两遍遍历 fauna+线性物种查找+排序（`host.rs:840-844`）；物种名 >255 B 可编码不可解码（`snapshot.rs:306,339`）；人类动作静态派生与 app WALKING 口径不一致（`view.rs:140-150`）；`from_state` 重置 `total_events=0`（`system.rs:67-73`）；`state_hash` 不含 `free` 顺序（`state.rs:1060-1094`，main 既有）；fmt/clippy/全 workspace 未复核。

**本地复核**：临时 worktree `review-t5 @ f602f94`（`E:\rust\target-review-t5`，`--locked`）：`fauna_save_view` **16 passed**、`behaviors` **38 passed**、`wb_sim --lib fauna::snapshot` **5 passed**；worktree 与 target 已清理。**漂移**：`git merge-tree --write-tree main feat/v0-T5-fauna-save-view` 无文本冲突；语义漂移为 D-28 加固规范与系统数/金值（`session_root.rs:87/627/847` 6→7、`"fauna" => parts.elements` 改变注册 fauna 会话 `world_hash`）。

**集成必改项（4）**
1. **注册（P0-1）**：`from_bootstrapped` 用 `fauna_system_from_initial_fauna` push（与 T3 已有注册去重防 `DuplicateSystem`）；非 bootstrap 路径 `enable_builtin_systems` 时 push 空 `FaunaSystem::with_builtin(seed,size,size)`；更新 `session_root.rs` 6→7 / `system_names()` 全序、`tests/bootstrap.rs` 与受影响金值。
2. **接 16G 真存档（P0-2）**：T2 `write_sections` 写 `SUB_16G_FAUNA`（`encode_fauna_subzone` 勿重复写 tag）；`restore_session/restore_from_loaded` 解码并替换/注册 `FaunaSystem`（缺失且期望 fauna 时报错），纳入 `world_hash` 校验；补 save@120→load 动物数/`state_hash`/续跑一致测试。
3. **解码加固（P1-1）**：`width/height` 限 ≤2048（或比对传入尺寸）；`entries/events/last_events/free` 容量按 `remaining()/MIN_RECORD` 钳制；`next_id` 收紧；补小载荷大计数拒绝测试（对齐 main D-28/patrol-D r2）。
4. **事件桥 + 验收口径（P1-2/P1-3）**：T4 `ChronicleBridge` 在 `StorySystem::step` 后、`ingest_story` 前从 `last_events()` 调 `append_fauna_events`（读档重置游标防重复入账）；T8d 让 `wb_app` 观察器消费 `world_view().entity_ext` + `resolve_name`，验收如实标注 NAME（`name_key=0`）与人类 TARGET（恒 `None`）在 V0 仍为空，不记为 T5 已修复。

**证据/清理**：分支 `f602f94`、main `f67303a`；对照 `V0_INTEGRATION_WIRING_PLAN.md` §4.1/§4.2/§5.2、`verify-v0-live-run*.md`、`impl-review-v0-T3-T4*.md`、分支报告 §8；临时 worktree 与 `E:\rust\target-review-t5` 已清理，未改分支源码、未 push。
