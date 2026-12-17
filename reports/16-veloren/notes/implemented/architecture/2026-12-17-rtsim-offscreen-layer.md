# Agent Note: 最值得抄的架构决策：rtsim 离屏世界模拟层

Status: implemented

## Problem

开放世界模拟游戏有一个绕不开的矛盾：玩家在场时需要 ECS 级的精确模拟（碰撞、AI、动画、网络同步），玩家离开后区块会被卸载，如果世界状态跟着区块一起消失，那么"玩家不在场时世界如何持续演化"就无从谈起。Veloren 的地图默认是 1024×1024 chunk（`world/src/sim/mod.rs:88-93`），不可能把全图 NPC 都常驻为 ECS 实体，也不应该让贸易、人口、资源丰度、流言这些慢变量随区块卸载而冻结。世界生成 crate `world` 只负责一次性静态生成（`world/src/lib.rs:133-163`），它的 `World::tick` 是空的 TODO（`world/src/lib.rs:169-171`），说明在线演化必须有另一个承载者。

## Decision

服务器把"玩家不在场时的世界"放进独立的 `rtsim` crate，以一张全局可持久化的表来承载，而不是挂在 ECS 上。

- **全局表**：`Data` 持有 `nature`、`actors`、`sites`、`factions`、`reports`、`architect`、`quests` 与 `tick/time_of_day` 等字段（`rtsim/src/data/mod.rs:40-70`）。`actors` 用 `DenseSlotMap<ActorId, Actor>`，`Actor` 持久保存 `seed/wpos/role/home/faction/presence` 与 `Npc{known_reports, personality, sentiments, job}`（`rtsim/src/data/actor.rs:277-342`）。
- **事件驱动规则**：`RtState` 持有 `resources/rules/event_handlers`（`rtsim/src/lib.rs:162`），`start_default_rules` 注册 8 条默认规则（`rtsim/src/lib.rs:199-209`），服务器再追加 `DepleteResources`（`server/src/rtsim/rule/deplete_resources.rs:9`）。`RtState::tick` 发出 `OnTick`（`rtsim/src/lib.rs:314-336`），各规则通过 `bind` 订阅 `OnTick/OnDeath/OnTheft/OnBlockChange` 等事件。
- **在线驱动点**：`rtsim::tick::Sys`（`server/src/rtsim/tick.rs:474-476`）在 `Phase::Create` 阶段依赖 `phys` 系统执行，写入 `time_of_day` 后调用 `rtsim.state.tick(...)`（`server/src/rtsim/tick.rs:521-537`）。服务器主循环 `Server::tick` 每帧照常调用 `state.tick` 与 `world.tick`（`server/src/lib.rs:877-916`），rtsim 与区块加载解耦。
- **存在性**：玩家角色用 `Presence` 表示在场/下线（`rtsim/src/rule/sync_npcs.rs:148-157`），离线 NPC 的 `SimulationMode` 在 `Simulated` 与 `Loaded` 间切换（`rtsim/src/data/actor.rs:43`），详见 [双模式笔记](2026-12-17-loaded-simulated-dual-mode.md)。
- **慢变量由规则各自维护**：`Architect` 按死亡队列补员（`rtsim/src/rule/architect.rs:27,55,421`），`ReplenishResources` 恢复区块资源（`rtsim/src/rule/replenish_resources.rs:9-15`），`CleanUp` 衰减情绪与清理站点（`rtsim/src/rule/cleanup.rs:6-9`），`ReportEvents` 生成并传播流言（`rtsim/src/rule/report.rs:19-74`）。
- **持久化**：`Data` 用 MessagePack 序列化到 `data.dat`（`rtsim/src/data/mod.rs:99-113`），版本号 `CURRENT_VERSION=11`（`rtsim/src/data/mod.rs:37`），服务器每 60 秒触发一次保存（`server/src/rtsim/tick.rs:540-547`）。站点经济不在线跑，只在世界生成期由 `sim2::simulate` 一次性完成（`world/src/lib.rs:156`、`world/src/sim2.rs:4`），详见 [Lange-Lerner 经济笔记](../feature/2026-12-17-lange-lerner-site-economy.md)。

## Alternatives considered

- **把未加载 NPC 保留为休眠 ECS 实体** — 最强的理由是单一数据源：复用现有组件、查询和存档路径，不必维护第二套表与双写同步。被否的原因是全图 NPC 常驻 specs `World` 的内存与每 tick 过滤成本不可控，且 `PersistedComponents` 只覆盖玩家相关组件（`server/src/persistence/mod.rs:32-42`）；详见 [被否路线](../../rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md)。
- **纯按区块模拟**（区块加载时才生成/推进 NPC，类似原版 Minecraft 的 spawn chunk 思路）— 最强的理由是零额外状态：实体随区块生灭，无需独立存档和迁移。被否的原因是玩家看不见的地方没有历史：跨区贸易、人口增减、流言传播、资源枯竭都无法发生，正是本决策要解决的"玩家不在场世界冻结"问题。
- **把 rtsim 合进 `world` crate 或填实 `World::tick`** — 最强的理由是少一层 crate 边界，世界与规则同处一地。被否的原因是 `world` 的生成流程是重 CPU 的离线任务并要产出可缓存的 `world.map`（`world/src/sim/mod.rs:548-586`），与每 tick 的在线模拟节奏和生命周期不同；`World::tick` 至今为空（`world/src/lib.rs:169-171`）正是这条路线未被采用的结果。

## Consequences

- **收益**：世界演化与区块加载完全解耦，玩家离线后人口、资源、流言、补员照常推进；规则可插拔，新增玩法只需 `bind` 一个新事件处理器；整层状态是一个可独立序列化的 `Data`，运维可用 `RTSIM_NOLOAD` 跳过加载（`server/src/rtsim/mod.rs:51`）。
- **代价与已知上限**：同一 NPC 在表与 ECS 之间双写，同步逻辑集中在 `server/src/rtsim/tick.rs:673-724`；离屏运动是 `SimulateNpcs` 的粗粒度推进（`rtsim/src/rule/simulate_npcs.rs:87`），不是完整物理；存档版本不匹配时直接清空重生成（`rtsim/src/data/mod.rs:37`、`server/src/rtsim/mod.rs:67-74`）；保存目前仍在主线程调用（`server/src/rtsim/tick.rs:540-547` 留有 `TODO: Use slow jobs`）。当"离屏 NPC 需要精确物理"或"版本升级必须保留关系数据"成为需求时，需要重访本决策。

## Verification

- 表与规则：`rtsim/src/lib.rs:162,199-209,314-336`。
- 在线驱动：`server/src/rtsim/tick.rs:474-476,521-537`；`server/src/lib.rs:877-916`。
- 静态/在线边界：`world/src/lib.rs:133-163,169-171`。
- 持久化：`rtsim/src/data/mod.rs:37,99-113`；`server/src/rtsim/tick.rs:540-547`。
