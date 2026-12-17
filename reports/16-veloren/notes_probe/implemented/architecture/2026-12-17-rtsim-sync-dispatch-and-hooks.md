# Agent Note: rtsim 同步事件分发与服务器窄钩子表——用"立即 emit + hook_*"连接两个域

Status: implemented

## Problem

离屏模拟（`rtsim::Data` 表）与在场模拟（specs ECS）是两套存储与两套调度。玩家的击杀、拾取、治疗、上载具、挖方块等行为发生在 ECS/服务器事件层，必须尽快进入离屏世界的记忆（`Report`/`Sentiments`/`Architect.deaths`/`Nature.res`）并触发后续规则；而 rtsim 的规则链（`NpcAi` 等）每 tick 要反过来控制已加载的实体的行为。若让 rtsim 直接读写整个 ECS，或让服务器事件直接改 `Data` 内部字段，两个域的耦合面会失控，且持久化迁移困难。

## Decision

Veloren 用一套"同步 `emit` + 窄 `hook_*` 方法 + `ActorSystemData` 只读/受限写口"作为唯一桥接：

- **`RtState` 三张 AnyMap**：`resources/rules/event_handlers`（`rtsim/src/lib.rs:162-166`）；规则在 `start_rule::<R>()` 时通过 `rtstate.bind::<R, E>(closure)` 把处理闭包按事件类型 `E` 存进 `Vec`（`rtsim/src/lib.rs:169-176,211-254`）。
- **`emit` 立即同步执行所有处理器**（`rtsim/src/lib.rs:298-312`），不排队；`tick()` 仅 `data.tick += 1`、写 `time_of_day` 并 `emit(OnTick{...})`（`:314-336`）。因此 `OnTick` 内规则按注册顺序同步执行：`Migrate`(OnSetup) → `Architect` → `ReplenishResources` → `ReportEvents` → `SyncNpcs` → `SimulateNpcs` → `NpcAi` → `CleanUp`，服务器再追加 `DepleteResources`（`rtsim/src/lib.rs:199-209`；`server/src/rtsim/rule/mod.rs:6-9`）。
- **服务器侧窄钩子**：`server/src/rtsim/mod.rs:151-308` 提供 `hook_character_mount_volume / hook_pickup_owned_sprite / hook_load_chunk / hook_unload_chunk / hook_block_update / hook_rtsim_entity_unload / hook_rtsim_actor_hp_change / hook_rtsim_actor_death / hook_rtsim_actor_helped`，内部只做字段翻译（如 `hook_pickup_owned_sprite` 用 `world.sim().get(cpos).sites` 反查 `site`，`server/src/rtsim/mod.rs:162-188`）后 `self.state.emit(...)`。
- **调用时机固定在服务器事件/tick 的明确位置**：死亡/受伤/被救/上载具/偷窃在 `server/src/events/*.rs` 的 `ServerEvent::handle` 里；方块变更由 `Server::tick` 传给 `State::tick` 的 `on_block_update` 在 `apply_terrain_changes` 末尾回调，且仅当 `old.get_rtsim_resource() != new.get_rtsim_resource()`（`server/src/lib.rs:858-870,906`）；卸载钩子在 `Server::tick` 读取 `removed_chunks` 后调用（`server/src/lib.rs:928-936`）；死亡钩子带 `should_delete` 门槛，避免"没真删实体却触发重生"造成同 `ActorId` 双实体（`server/src/events/entity_manipulation.rs:1362-1367`）。
- **反向通道**：`rtsim::tick::Sys`（`server/src/rtsim/tick.rs:447-725`）在 `rtsim.state.tick(...)` 之后做 Load 提升（`ChunkStates` 判定 → `CreateNpcEvent/CreateShipEvent`）、同步已加载实体（`agent.rtsim_controller <- npc.controller`，`npc.inbox <- agent.rtsim_outbox`）并回写 `actor.wpos/body`。`OnTick` 的 `SystemData` 是 `ActorSystemData`（`rtsim/src/ai/mod.rs:119-129`），只暴露只读 `Pos` 存储、`IdMaps`、`WeatherGrid` 等与 `Mutex<WriteStorage<Inventory>>`（任务押金用）。

## Alternatives considered

- **把 rtsim 做成 specs ECS 的另一组系统，共享同一个 `World`** — 最强理由是单一调度器、系统依赖自动排序、组件复用。被否（`rtsim/src/lib.rs:56-65`）：rtsim 的数据访问按 ID 稀疏跳跃，不需要 archetype 遍历；更重要的是必须能独立持久化为简单表、可跨版本迁移，ECS 存储布局不适合存档。
- **事件排队到下一个 rtsim tick 统一处理** — 最强理由是消除同步重入与"系统正在借用时被改"的风险；源码 TODO 也承认这点（`rtsim/src/lib.rs:305-306`）。现状选同步是为了简单与即时性（玩家击杀立刻进入记忆，下一 tick 就能被 AI 读到），代价是重入时序靠调用点纪律保证。
- **服务器直接调用规则方法而非事件绑定** — 源码 TODO 提过"显式调用 rule 处理器更少模块化但数据依赖更简单"（`rtsim/src/lib.rs:233-235`）。被否原因是规则与事件解耦后可以任意增删规则（`start_rule` 失败只 log error 不拖垮整体，`:211-219`），满足文档"disable a rule without the overall system collapsing"（`:107-108`）。

## Consequences

- **收益**：两个域的接口面窄且可审计（9 个 hook + 1 个 `OnTick` + 3 个 `SystemData` 字段）；规则可插拔；`rtsim/src/lib.rs:67-93` 的"9 条不要假设"清单明确了所有跨 ID 访问必须容错。
- **代价与上限**：`emit` 同步重入没有事务/排队保护，`OnTick` 中事件的顺序与副作用取决于注册顺序；外部 `hook_*` 在服务器 tick 中同步修改 rtsim `Data`，与 `rtsim::tick::Sys` 的运行次序仅是"依赖 `phys::Sys`"的弱约束；每次 `hook_block_update` 触发一次 `Vec<BlockDiff>` 的完整事件。若未来需要"多线程 rtsim 规则"或"事件溯源/回放"，必须先改成队列化分发。
- **重访信号**：新增规则需要依赖其他规则在同一事件内的写入结果；或出现 hook 在 ECS 迭代中修改 rtsim 引发借用冲突/次序 bug 时。

## Verification

- `rtsim/src/lib.rs:162-166,169-176,199-209,211-254,298-312,314-336`
- `server/src/rtsim/mod.rs:151-308`；`server/src/lib.rs:858-870,906,928-936`
- `server/src/events/entity_manipulation.rs:277-292,380-388,1362-1386`；`server/src/events/inventory_manip.rs:361-369`；`server/src/events/mounting.rs:146-162`
- `rtsim/src/ai/mod.rs:119-129`；`server/src/rtsim/tick.rs:447-725`
