# Agent Note: 月度相位管线与 SQLite 双层事件记忆

Status: implemented

## Problem

修仙模拟器里每个 NPC 的“思考—决策—行动—结算”都可能调用耗时数秒的 LLM，同时世界还有宗门、经济、战争、奇遇、出生死亡等大量宏观规则需要按月推进。若采用事件驱动或边算边改的写法，LLM 的异步延迟会把世界拖入竞态和半完成状态；若把所有事件塞进每个角色自己的内存列表，则既无法分页查询，也无法表达“同一件大事不同角色知道的内容不同”这一社会认知事实。系统需要一种可推理的时间推进结构，以及一份既持久、又能按观察者裁剪的共享事件记忆。

## Decision

项目用“**固定顺序的月度相位管线 + 单步快照上下文 + 集中入库的 SQLite 事件表**”解决上述问题。

- **一步 = 一个月，相位表是唯一顺序真源。** `Simulator.step()` 只是注释与委托，实际执行 29 个注册在 `SIMULATION_PHASES` 的 `SimulationPhase`（`src/sim/simulator_engine/simulator.py:22-48`、`src/sim/simulator_engine/phase_registry.py:135-165`）。顺序为：感知/占洞府 → 长期目标 → 聚会 → 决策 → 提交计划 → 执行动作（含同月补跑）→ 机缘结算 → 世界秘密 → 交互一 → 关系档位 → 死亡 → 宝物/POI → 年龄/觉醒/出生 → 身世 → 被动效果/奇遇/机缘生成 → 自创内容 → 小事件 → 背景板 NPC → 宗门随机事件 → 宗门战争 → 绰号 → 天象 → 城市人口 → 王朝官员 → 交互二 → 年度二阶关系 → 年度维护 → finalize。
- **相位运行器自动 await、支持 reset 中断。** `SimulationPhaseRunner.run()` 顺序调用每个 handler，若返回值可等待则 `await`；每个相位后检查 `runtime.is_reset_requested()`，为真则抛 `SimulationStepAborted` 提前结束并返回空列表（`src/sim/simulator_engine/phase_runner.py:24-43`）。这使读档/重置请求不必等长耗时的 LLM 相位跑完。
- **单步共享上下文持有快照。** `SimulationStepContext.create(world)` 在步首抓取一次 `living_avatars` 列表、空事件列表、`processed_event_ids` 与 `month_stamp`；死亡相位原地 `remove` 死者供后续相位复用；事件通过 `ctx.add_events()` 汇总（`src/sim/simulator_engine/context.py:11-40`、`src/sim/simulator_engine/phases/lifecycle.py:16-64`）。
- **集中入库与观察者传播。** `finalize_step()` 按 `event.id` 去重，为 `is_major=True` 且 `is_story=False`、不属于特殊类型的事件，调用 `append_close_relation_major_observations()` 给亲密关系人（父母/子女/道侣权重 90，义兄弟/师徒 70）追加 `EventObservation`，然后逐条 `EventManager.add_event()` 写入 SQLite，最后 `month_stamp += 1`（`src/sim/simulator_engine/finalizer.py:16-56`、`src/classes/close_relation_event_service.py:15-21,39-90`）。
- **事件表按“事实 / 故事 / 观察”拆分。** `events` 主表存 `month_stamp/content/is_major/is_story/event_type/render_key/render_params/subject_snapshots`；`event_avatars`、`event_sects` 关联；`event_observations` 记录 `observer_avatar_id/subject_avatar_id/propagation_kind/relation_type`，并带 `UNIQUE(event_id, observer_avatar_id, propagation_kind)`（`src/classes/event_storage.py:91-150`）。`add_event` 使用 `INSERT OR IGNORE`，为每个 `related_avatars` 自动补 `self_direct` 观察行，单事件一事务、失败仅记日志返回 `False`（`event_storage.py:178-263`）。
- **读取按观察者与记忆层级过滤。** `EventManager.get_major_events_by_avatar / get_minor_events_by_avatar` 使用 `EventQuery(audience=OBSERVED, memory_scope=MAJOR/MINOR, limit=10)`；命中观察记录时 `render_observed_event()` 把内容改写成观察者视角（如“你得知 X 被 Y 所杀”）；SQLite 与内存后端共享同一查询语义，分页游标为 `"{month_stamp}_{rowid}"`（`src/sim/managers/event_manager.py:159-213`、`src/classes/event_renderer.py:10-42`、`event_storage.py:406-430`）。
- **LLM 故事是附加层，不进长期记忆索引。** 所有 `StoryEventService.maybe_create_story()` 产出的正文都标记 `is_story=True`，按 `StoryEventKind` 在 `config.yml:110-122` 的概率触发，聚会固定 100%（`src/classes/story_event_service.py:16-152`、`docs/specs/story-event-system.md`）。

## Alternatives considered

- **事件总线 / 每实体独立记忆列表（Actor 风格）。** 这是很多 Agent 模拟器（如 Stanford Generative Agents 式“记忆流 + 检索”）的直觉做法：每个角色只维护自己的观察记录，写入即分发、无需关系传播规则。其最强论点是认知模型自然、支持复杂检索与反思。被否的原因：在本项目中绝大多数事件是规则批量产生的（战斗、修炼、出生、宗门行动），逐实体复制存储会放大内存与一致性维护成本；项目只需要“最近 10 条大事 + 10 条小事”的窗口式记忆，用一张全局表 + 观察者关联表即可按需裁剪，并且分页/清理/存档都是现成的 SQL。代价是只支持 1 跳传播与固定条数截断，没有摘要或向量检索。
- **把 LLM 故事正文直接并入普通事件流（不设 `is_story`）。** 优点是前端与查询链路更简单，少一个布尔字段。被否的原因（spec 明确记录）：故事若进入长期记忆，会被下一轮 prompt 当作事实反复引用，放大幻觉且造成事件栏刷屏；同时故事入口散落在各业务文件、频率过高、无法统一调参（`docs/specs/story-event-system.md:24-60`）。最终选择“先结算事实事件，再按类型概率追加 `is_story=True` 故事”的两层结构。
- **按相位各写各的副作用、不设 `StepContext`。** 早期可能是“一个巨大的 `step()` + 局部变量”。被否的原因：共享状态（在世角色、事件去重）会散落；抽成 `SimulationPhaseRunner` + `SimulationStepContext` 后，新增相位只需注册函数，`step()` 保持扁平，且每个相位后能统一检查 reset（`src/sim/simulator_engine/context.py:13-15` 注释）。代价是相位表与索引需要手维护、重排。

## Consequences

- **收益**：单步内所有并发点被限制在相位内部，世界状态写入是串行的；事件只有一个写入点（`finalize_step`），存档/读档/清理/前端分页都围绕同一套事件表；不同角色对同一事件拥有不同视角与知情范围，NPC prompt 的记忆是“角色所知”而非“上帝所知”。
- **代价与已知上限**：当月事件在 `finalize_step` 才入库，所以同一 step 的后续相位读取 `event_manager` 时看不到本月新事件（月粒度因果延迟）；传播只走 1 跳亲密关系，没有“同区域目击”传播；相位 9/26 的 `phase_handle_interactions` 已退化为空函数，仍占据相位表位置（`src/sim/simulator_engine/phases/social.py:7-14`）；SQLite 单连接 + `RLock` 限制多进程写入；事件总量增长依赖 `cleanup()`，存档 JSON 只保留最近 1000 条（`static/config.yml:221-222`）。新增相位若插错位置会改变因果顺序，必须同步更新索引与测试。
- **重访信号**：当需要“同一月内日内连锁反应”（如战斗中死亡立刻触发同月后续交互）或需要多跳/区域目击传播时，应把事件可见性改为“step 内事件视图 + 显式传播规则”，而不是继续依赖月结算；当 NPC 规模或事件量增大到单表查询变慢时，再引入归档表或分区。

## Verification

- `src/sim/simulator_engine/phase_registry.py:135-165` 的 29 个相位名称与 `src/sim/simulator_engine/simulator.py:26-46` 的流程注释一一对应。
- `tests/test_event_storage.py`、`tests/test_save_load_events.py`、`tests/systems/` 下各系统测试覆盖事件写入/查询与相位行为；`tests/test_backend_phase2_architecture.py` 等分层测试约束服务端/领域边界。
- 2026-12-17 精读 `src/classes/event_storage.py:1-420` 确认 `_build_observations_for_event()`（`:260`）自动补 `self_direct`，`_parse_cursor/_make_cursor`（`:406,:420`）实现复合游标。
