# Agent Note: 错峰跳帧调度：让全图 NPC 与维护规则摊平到每一 tick

Status: implemented

## Problem

rtsim 表里挂着全图 NPC，数量由 `Architect` 的 `wanted_population` 按地图面积计算（`rtsim/src/data/architect.rs:21-47,136`），远大于同时在线玩家能看到的实体数。如果每个服务器 tick（30 TPS，`server-cli/src/main.rs:49`）都对全部离屏 NPC 跑行为树，CPU 会随世界面积线性上涨；如果所有慢规则（补员、清理、资源恢复、区块卸载扫描）都选在同一 tick 触发，又会出现周期性尖峰。同时，服务器 dt 会因卡顿抖动，跳帧后行为速率不能跟着变慢。

## Decision

Veloren 用"按 tick 取模分批 + 累计 dt + 并行遍历"的组合把成本摊到每个 tick。

- **离屏 NPC 10 分频**：`SIMULATED_TICK_SKIP = 10`（`rtsim/src/rule/npc_ai/mod.rs:97`）。`NpcAi` 每 tick 只挑出 `Loaded` 或 `(seed + tick) % 10 == 0` 的 actor 思考（`rtsim/src/rule/npc_ai/mod.rs:129`）；`seed` 来自持久的 `Actor.seed`（`rtsim/src/data/actor.rs:315`），因此不同 NPC 的相位稳定且分散。
- **累计 dt 保持速率**：`NpcAi` 用长度为 10 的 `last_ticks` 队列累计最近 10 tick 的 dt 作为离屏 `simulated_dt`（`rtsim/src/rule/npc_ai/mod.rs:111-149`），在 `par_iter_mut()` 中并行执行思考（`rtsim/src/rule/npc_ai/mod.rs:155-190`）。
- **其余规则各自取模**：`Architect` 每 32 tick（`rtsim/src/rule/architect.rs:27,55`）；`CleanUp` 对 NPC 情绪 30 tick、NPC 清理 100 tick、阵营 30 tick、站点 30 tick（`rtsim/src/rule/cleanup.rs:6-9`）；`ReplenishResources` 每 tick 只轮转 8192 个 chunk、目标 3600 秒回满（`rtsim/src/rule/replenish_resources.rs:9-15`）；区块卸载扫描每 16 tick 只扫 `k.x%4 + (k.y%4)*4 == tick` 的四分之一分片（`server/src/sys/terrain.rs:329`）；实体同步按距离平方分 7 档、以 `tick + entity.id()` 错峰（`server/src/sys/entity_sync.rs:276-297`）。
- **与 dt 无关的概率**：`discrete_chance(dt, p_per_sec)` 在 `dt<=1` 时用 `dt*p`，否则用 `1-(1-p)^dt`，让"每秒概率"在跳帧下保持等价（`rtsim/src/ai/mod.rs:89-96`）。
- **主循环的时间上限**：`State::tick` 用 `MAX_DELTA_TIME = 1.0` 截断单帧 dt（`common/state/src/state.rs:57`），`Clock` 另有 `MAX_GAME_DT=0.2` 与 `NUDGE_RATE=0.05` 把游戏时间向真实时间缓动（`common/src/clock.rs:48-53`）。

## Alternatives considered

- **每 tick 全量模拟所有离屏 NPC** — 最强的理由是状态最新、逻辑最简单，没有任何延迟。被否的原因是成本与全图 NPC 总数成正比，30 TPS 下无法承受；错峰让每 tick 只处理约十分之一。
- **独立后台线程按固定墙钟频率跑 rtsim** — 最强的理由是与主循环彻底解耦，主循环零成本。被否的原因是游戏时间可暂停/加速，墙钟线程难以与 `time_of_day`、dt、存档保持一致；放在 `OnTick` 里统一用累计 dt 更简单，并且能沿用 `par_iter_mut`。
- **所有规则统一每 N tick 全量跑一次** — 最强的理由是不用为每条规则设计相位。被否的原因是第 N 个 tick 会同时触发所有规则形成尖峰；按 `seed/tick` 或 `k.x%4+k.y%4` 分散相位后每 tick 负载近似恒定。

## Consequences

- **收益**：rtsim 每 tick 成本被切成约 1/10（AI）、1/32（补员）、1/30–1/100（清理）等固定份额，世界面积增大时增长平缓；`par_iter_mut` 利用多核；累计 dt 保证跳帧不改变行为速率。
- **代价与已知上限**：离屏 NPC 的反应延迟最多约 10 tick（1/3 秒），对"目击→报告→传播"这类链式反应会叠加；`seed` 必须稳定，若某天改成每次重生成 seed 会破坏相位分散；清理/补员的低频意味着死亡与资源恢复有最长 1 个游戏日的延迟（`MIN_SPAWN_DELAY=86400`，`rtsim/src/rule/architect.rs:29`）；`last_ticks` 初始化用 `1/30` 常量（`rtsim/src/rule/npc_ai/mod.rs:111`），与真实 TPS 耦合。当需要"离屏即时反应"时需重访。

## Verification

- AI 分频与并行：`rtsim/src/rule/npc_ai/mod.rs:97,111-149,155-190`。
- 规则分频：`rtsim/src/rule/architect.rs:27,55`；`rtsim/src/rule/cleanup.rs:6-9`；`rtsim/src/rule/replenish_resources.rs:9-15`；`server/src/sys/terrain.rs:329`；`server/src/sys/entity_sync.rs:276-297`。
- 概率与时间上限：`rtsim/src/ai/mod.rs:89-96`；`common/state/src/state.rs:57`；`common/src/clock.rs:48-53`；`server-cli/src/main.rs:49`。
