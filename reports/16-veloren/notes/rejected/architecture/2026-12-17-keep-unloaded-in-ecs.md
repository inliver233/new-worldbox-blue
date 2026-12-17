# Agent Note: 把未加载的 NPC 保留为休眠 ECS 实体

Status: rejected — 全图 NPC 常驻 specs World 的内存与每 tick 过滤成本不可控，且 ECS 组件无法整体序列化，已被 rtsim 独立表方案取代

## Problem

玩家离开区块后，Veloren 需要让 NPC 继续存在并推进状态。一个直觉方案是：既然 NPC 已经是 ECS 实体，就不在区块卸载时删除它们，而是打上"未加载/休眠"标记，只保留最小组件，等区块重新加载时恢复完整行为。这样似乎可以复用现有组件、查询和系统，避免维护第二套数据结构。

## Proposal

- 区块卸载时不再删除 NPC 实体，而是给它加 `Dormant`（或复用 `Anchor`/`SimulationMode`）标记，只保留 `Pos`、`Body`、名字、阵营等最小组件，移除物理与 AI 相关组件。
- 所有系统在查询时过滤 `Dormant` 实体；离屏移动由一个低频系统直接改 `Pos`。
- 存档时把休眠实体序列化进 SQLite（复用 `PersistedComponents` 路径），加载时读回。
- 区块重新加载时移除标记、补回组件，恢复完整行为。

## Alternatives considered

- **rtsim 独立表 + 加载时创建 ECS 实体（最终采纳）** — 最强的理由是表内 NPC 可以独立于 ECS 生命周期做并行遍历、整表 MessagePack 存档与版本化清空，且不必让每个 ECS 系统都过滤休眠实体；实测结构见 `rtsim/src/data/mod.rs:40-70`、`rtsim/src/data/actor.rs:277-342`。
- **按区块懒生成 NPC，不保留个体** — 最强的理由是零额外状态，但会丢失名字、人格、情绪、雇佣关系与 `ActorId`，无法支撑跨区贸易、流言传播与死亡补员（`rtsim/src/rule/architect.rs:421`、`rtsim/src/rule/report.rs:19-74`）。
- **常驻 ECS 但把离屏 NPC 放进单独的 specs `World`** — 最强的理由是仍可复用 ECS 查询与并行调度；被否的原因是仍要为这个"第二 World"做序列化，且 `specs::World` 的组件没有统一 serde 路径，工作量接近直接建表。

## Risks

- **内存**：默认地图 1024×1024 chunk（`world/src/sim/mod.rs:88-93`），`Architect` 的 `wanted_population` 按地图面积给配额（`rtsim/src/data/architect.rs:21-47,136`），全图 NPC 常驻 `specs::World` 会让组件存储常驻内存，与"只在视距内存在"的流式加载目标冲突。
- **每 tick 成本**：每个 ECS 系统都需要额外过滤休眠实体，且 `State::tick` 的 `dispatcher.dispatch`（`common/state/src/state.rs:881`）会遍历全部存储；rtsim 的错峰调度（`rtsim/src/rule/npc_ai/mod.rs:97,129`）反而在独立表里更容易实现。
- **存档**：现有 `PersistedComponents` 只持久化玩家相关组件（`server/src/persistence/mod.rs:32-42`），把全图 NPC 塞进 SQLite 需要新表结构与大量组件序列化；rtsim 表是单个 MessagePack 文件（`rtsim/src/data/mod.rs:99-113`），边界清晰得多。
- **卸载语义**：现有 NPC 实体用 `Anchor::Chunk(key)` 绑定区块（`server/src/sys/terrain.rs:205,224`），区块卸载即删除实体是地形系统的核心假设；改成保留实体需要改动 `server/src/lib.rs:979-1042` 的清理路径与所有依赖实体生命周期的系统。
- **重提条件**：只有在 ECS 获得统一的组件序列化、且需要离屏 NPC 参与精确物理/碰撞时才值得重新评估；即便如此，也应优先评估"表 + 提升"的混合方案，而不是全图常驻 ECS。
