# Agent Note: Loaded/Simulated 双模式与区块加载/卸载的提升降级

Status: implemented

## Problem

rtsim 表里的 NPC 需要两种截然不同的模拟精度：玩家视距内要用 ECS 实体做精确 AI、碰撞、对话和网络同步；视距外只需低成本地推进位置与意图，并且能随服务器停机整体存档。同一个 NPC 必须跨这两种状态保持身份（`ActorId`、名字、人格、情绪、雇佣关系、任务），不能一加载就换一个人。服务器还要在区块加载/卸载的边界上处理"提升为实体"和"降级回表"的时机与去重。

## Decision

`Actor.mode` 只有两个取值 `Simulated` 与 `Loaded`（`rtsim/src/data/actor.rs:43`），提升与降级由服务器 `rtsim::tick::Sys` 与地形系统协作完成。

- **权威的区块存在性**：`ChunkStates(Grid<Option<LoadedChunkState>>)` 记录每个已加载区块，`LoadedChunkState{ max_res: EnumMap<TerrainResource, usize> }` 记录该区块生成时的资源上限（`server/src/rtsim/mod.rs:374-379`）。`hook_load_chunk` 在区块插入地形后写入它（`server/src/rtsim/mod.rs:190-197`），`hook_unload_chunk` 在卸载时清空（`server/src/rtsim/mod.rs:217`）。
- **提升**：`rtsim::tick::Sys` 每 tick 遍历 `data.actors.actors`，对 `mode == Simulated` 且所在 chunk 的 `ChunkStates` 为 `Some(Some(_))` 的 NPC，把 `mode` 设为 `Loaded` 并 `create_event` 生成 ECS 实体（`server/src/rtsim/tick.rs:653-670`）。骑乘中的 NPC 由载具负责生成，不单独提升。
- **降级**：服务器把远离玩家的实体放入 `to_delete` 并调用 `hook_rtsim_entity_unload`（`server/src/lib.rs:979-1042`、`server/src/rtsim/mod.rs:246-255`），NPC 的 `mode` 回到 `Simulated`；区块卸载由 `sys::terrain` 的 16 分频扫描触发（`server/src/sys/terrain.rs:329`），服务器随后调用 `hook_unload_chunk`（`server/src/lib.rs:928-936`）。
- **在场时只由 ECS 驱动、离屏时只由表驱动**：`SimulateNpcs` 的 `on_tick` 只移动 `Simulated` 且未骑乘的 actor，且把 `Loaded` 的 `controller.actions` 清空（`rtsim/src/rule/simulate_npcs.rs:87` 起）；`NpcAi` 每 tick 只对 `Loaded` 的 actor 与 `(seed+tick)%10==0` 的离屏 actor 跑行为树（`rtsim/src/rule/npc_ai/mod.rs:97,129`），详见 [错峰调度笔记](2026-12-17-staggered-tick-scheduling.md)。
- **双向同步**：提升后 `rtsim::tick::Sys` 把 `personality/activity/actions` 等拷进 `Agent.rtsim_controller`，并把 ECS 侧的 `rtsim_outbox` 回灌 `npc.inbox`（`server/src/rtsim/tick.rs:673-724`）。玩家角色以 `ActorKind::Character` 存在表内，`Presence` 由 `SyncNpcs` 根据 `last_present_at` 维护（`rtsim/src/rule/sync_npcs.rs:93,148-157`）。
- **锚定语义**：NPC 实体用 `Anchor::Chunk(key)` 绑定区块（`server/src/sys/terrain.rs:205,224`），区块卸载即删实体；表里的 actor 不受影响。

## Alternatives considered

- **ECS 实体常驻，只切换"是否同步"** — 最强的理由是没有创建/销毁与状态拷贝，同步逻辑更少。被否的原因是常驻实体让所有系统每 tick 遍历全图 NPC，且实体数据与 rtsim 表重复；实体卸载路径（`Anchor::Chunk`）本来就是 Veloren 现有区块系统的核心假设（`server/src/sys/terrain.rs:205,224`）。
- **加载时按模板重新生成同种 NPC，不保留个体** — 最强的理由是没有双写和身份保持的成本。被否的原因是名字、人格、情绪、已知流言、雇佣/任务状态都会丢失，且 `Architect` 的死亡补员与 `Report` 传播需要稳定 `ActorId`（`rtsim/src/rule/architect.rs:421`、`rtsim/src/rule/report.rs:19-74`）。
- **不做提升/降级，离屏 NPC 永远只按粗粒度表模拟，玩家看到的由 ECS 另行生成** — 最强的理由是彻底避免同步。被否的原因是玩家会看到"表里那个 NPC"与"眼前这个 NPC"不一致（位置、关系、任务），无法把两套状态合并成一个世界。

## Consequences

- **收益**：玩家视距内获得完整 ECS 行为，视距外只付出表操作成本；同一 `ActorId` 跨模式保持全部持久属性；卸载即删实体的既有地形锚定逻辑无需改动。
- **代价与已知上限**：提升/降级窗口内有双写与一次状态拷贝（`server/src/rtsim/tick.rs:673-724`）；提升依赖 `ChunkStates` 与地形系统的顺序（`rtsim::tick::Sys` 依赖 `phys`，`server/src/rtsim/mod.rs:381-383`）；骑乘、玩家角色、飞艇等特殊 actor 需要额外分支；离屏移动是 `Goto/GotoFlying` 的直线推进而非寻路（`rtsim/src/rule/simulate_npcs.rs:87` 起）。当需要"离屏也走真实道路"或"跨模式保持精确碰撞"时需重访。

## Verification

- 模式与表结构：`rtsim/src/data/actor.rs:43,277-342`。
- 提升/降级与同步：`server/src/rtsim/tick.rs:653-724`；`server/src/rtsim/mod.rs:190-197,217,246-255,374-379`；`server/src/lib.rs:928-936,979-1042`。
- 驱动边界：`rtsim/src/rule/simulate_npcs.rs:87`；`rtsim/src/rule/npc_ai/mod.rs:97,129`；`rtsim/src/rule/sync_npcs.rs:93,148-157`。
