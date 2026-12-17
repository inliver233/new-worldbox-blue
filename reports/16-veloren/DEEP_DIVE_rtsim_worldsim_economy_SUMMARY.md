# 16-veloren 专项深挖摘要：rtsim × economy × worldsim × ECS tick

> 配套正文：`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy.md`（约 1.6 万中文字，890 行；另含 34 条带锚点避坑、3 条端到端调用链、2 个架构蓝图）。本摘要 ≤1500 字。

## 摘要

Veloren（Rust，0.18.0，commit d193e7d，30 TPS 服务器）的“玩家不在场时世界仍演化”= **生成期离线历史** + **运行期 rtsim 规则层**，二者都与 ECS 在场模拟解耦：

- **rtsim**（`rtsim/` crate）是一个表驱动、非 ECS 的全图低分辨率模拟器：`RtState` 用三张 `AnyMap`（资源/规则状态/事件处理器）组织，`emit` 同步分发 `OnDeath/OnTheft/OnBlockChange/OnHealthChange/OnHelped/OnMountVolume/OnTick` 等事件；默认注册 8 条规则（`Migrate/Architect/ReplenishResources/ReportEvents/SyncNpcs/SimulateNpcs/NpcAi/CleanUp`），服务器再加 `DepleteResources`。`Data` 含 `actors/sites/factions/reports/quests/architect/nature`，MessagePack 持久化，60 秒后台线程原子写盘，`CURRENT_VERSION=11` 不匹配则丢弃重建。
- **NPC AI**：自研 `Action` 组合子（`then/and_then/repeat/stop_if/interrupt_with/seq`）加 `choose`（`Tree`/`Consider`）优先级抢占（`PRIORITY_URGENT=100/IMPORTANT=50/CASUAL=0`，`with_priority` 跨层提权）；离屏 NPC 每 `SIMULATED_TICK_SKIP=10` tick 思考一次，按 `(seed+tick)%10` 错峰，用最近 10 tick 累计 `simulated_dt` 驱动 dt 无关的 `discrete_chance`/`timeout`，并行用 `mem::take` + `par_iter_mut`。
- **双域同步**：`Actor.mode::{Simulated, Loaded}` + `ChunkStates(Grid<Option<LoadedChunkState{max_res}>>)`。玩家使区块加载 → `hook_load_chunk` → `rtsim::tick::Sys` 把 chunk 内 `Simulated` NPC 提升为 ECS 实体（`CreateNpcEvent`/`CreateShipEvent`，带 `RtSimController` 活动/动作与商人 loadout）；每 tick 双向写位置与 `rtsim_outbox/inbox`；区块卸载 → `hook_unload_chunk` → `Server::tick` 的 `to_delete` 收集无 `Presence` 的 ECS 实体，先 `hook_rtsim_entity_unload` 置回 `Simulated` 再删。玩家永不溶解。
- **economy**（`world/src/site/economy/`）：Lange-Lerner 式价值迭代 `val=2^(1-surplus/demand)` + EMA 0.8、劳动力按价值×产能再配置并保底 1/1000、产能受最紧缺投入限制 `min(stock/demand)`、三步站间贸易（规划/撮合/收件），`GoodMap` 定长 24 数组、`Labor` 来自 RON 表。**只在 worldgen 运行**（`TICK_PERIOD=90 天`、`HISTORY_DAYS=500 年`→2000 步，站点并行）；运行期只是快照：价格/库存供商人 loadout 与交易 UI 读取。
- **worldsim**（`world/src/`）：`World::generate` = `WorldSim::generate`（噪声高程 → 100 步耦合侵蚀 stream-power/hillslope diffusion/泥石流/双层基岩-土壤 → 多接收者汇流 → 填洼湖泊 → 河流 → 气候/群系/悬崖 → 100 Location/waypoint）→ `Civs::generate`（48 文明、~144+ 站点选址/绘图、Track 路网 A*、飞艇航线、给站点喂资源）→ 经济历史 → `Spot`。World 文件只存 alt/basement；运行期 `World::tick` 为空。
- **ECS/tick**：`common/state/src/state.rs` 的 `State { specs::World, Rayon pool, SendDispatcher }`；`State::tick` 推进 `TimeOfDay/Time/ProgramTime/DeltaTime`（`DeltaTime=(dt*time_scale).min(1.0)`）→ `dispatcher.dispatch` → `maintain` → `LocalEvent`；`Server::tick` 分 14 步（tick→calendar→连接→state.tick→事件→RegionMap→地形变更+on_block_update 回灌 rtsim→同步系统→world.tick→卸载钩子→Anchor 链检查→to_delete→持久化→指标）。`Clock`（target 1/30s、`MAX_GAME_DT=0.2`、`NUDGE_RATE=0.05`）把游戏时间缓动回真实时间。

## 十条核心发现

1. **rtsim 是“带业务逻辑的关系数据库”**（`rtsim/src/lib.rs:56-65`）：故意不用 ECS，按 ID 稀疏访问；同步 `emit` 立即执行所有规则处理器，顺序即依赖。
2. **离屏 NPC 大脑 = 可抢占的组合子状态机**：`Action::tick -> ControlFlow`，`Tree` 以 `max(base, override)` 优先级决定是否打断当前动作并 `on_cancel`（`rtsim/src/ai/mod.rs:150-424,661-739`）。
3. **错峰+累计 dt 是离屏性能核心**：`(seed+tick)%10`、`SIMULATED_TICK_SKIP=10`、`simulated_dt` 累计、`discrete_chance(dt,p)`（`rtsim/src/rule/npc_ai/mod.rs:97-190`；`rtsim/src/ai/mod.rs:89-96`）。
4. **Loaded/Simulated 双轨但同一套大脑**：加载后 NPC 仍由 `NpcAi` 每 tick 跑行为树，只是位置由 ECS 物理执行、`SimulateNpcs` 跳过；卸载时靠 `to_delete`+`hook_rtsim_entity_unload` 写回 `Simulated`（`server/src/rtsim/tick.rs:653-724`；`server/src/lib.rs:979-1042`）。
5. **`Architect` 以“死亡队列+配额”维持世界人口**：`wanted_population` 由站点 plots/海盗窝/地图面积算出，死亡 1 游戏日后按阵营未加载站点/房屋/物种适生 chunk 重生，5 日兜底（`rtsim/src/rule/architect.rs:27-252,421-615`；`rtsim/src/generate/mod.rs:26-82`）。
6. **资源只存“修正因子”**：每 chunk 每 `TerrainResource` 一个 0..1 的 `Nature.res`；`DepleteResources` 按方块 damage/`max_res` 扣减，`ReplenishResources` 每分钟分片恢复，目标 1 游戏小时回满；区块生成时按 `res` 掷骰保留资源方块（`rtsim/src/data/nature.rs:42-66`；`server/src/rtsim/rule/deplete_resources.rs:9-49`；`rtsim/src/rule/replenish_resources.rs:9-40`；`world/src/lib.rs:578-611`）。
7. **社会经济是 worldgen 期 2000 步离线模拟，运行期冻结**：这是 Veloren 的现状，也是自研必须改造的第一点（`world/src/sim2.rs:4-7`；`world/src/site/economy/context.rs:37-38,155-236`）。
8. **经济模型可作为公式参考但有缺陷**：`surplus = supply + stocks - demand` 且 `supply` 已含 `stocks`（重复计入库存，`:828-852`）；全站价格趋同 FIXME（`:147-160`）；负数库存“BUG”日志与按比例缩放订单（`:674-685,1023-1053`）。
9. **worldsim 的侵蚀/水文参数高度经验化且与 `scale` 耦合**：`FIXME: This is a hack!`（`sim/mod.rs:223-227`）、`do_erosion` 100 步（`:891`），WorldFile 只缓存 alt/basement（`:485-561`），`World::tick` 空实现（`world/src/lib.rs:169-171`）。
10. **时间与暂停语义需自研补课**：`TimeScale` 不缩放 `tick % N` 节流与 rtsim 分频（`common/state/src/state.rs:867-877`；`server/src/lib.rs:171-172`）；rtsim AI 用每 tick 随机种子不可复现（`rtsim/src/rule/npc_ai/mod.rs:182`）；`is_weekend = time_of_day.day() % 6` 是对“当天秒数”取模（同一文件 `:789`，[推断] 为 bug）。

## 补充机制速览

- **NPC 行为清单**：`villager` 按个体偏移的昼夜/天气作息（天黑进屋、下雨躲雨、傍晚/周末/5% 随机去竞技场或酒馆、各职业 0.8 概率做本职：采药/种田/打猎/守卫巡逻/商人叫卖/酒馆厨师，兜底广场社交 30–90s）；`pirate` 船长每小时一次招募同阵营海盗并跨站劫掠（当前为 `villager` 占位，TODO）；`adventure` 商人/冒险者随机远行；飞艇由 `airship_ai::pilot_airship` 按 `AirshipFlightPhase` 六阶段与 `StuckAirshipTracker` 调度。
- **社会记忆**：`Report`（Death/Theft，过期 15/5/1.5 游戏日）推给半径 32/24 内 NPC，回家乡时并入站点“公告板”并向同乡扩散；`Sentiment` 用 i8（-126..126）存 8 档阈值（ENEMY=-0.6、FRIEND=0.6 等），饱和 `change_by`、按 `DECAY_TIME_FACTOR=2500` 概率衰减，NPC 上限 128 条/阵营 1024 条按绝对值淘汰。
- **任务/雇佣**：`Quest{arbiter, kind: Escort|Slay|Courier, timeout, deposit, res(AtomicU8)}` 只能由 `arbiter` 一次结算；押金经 `ActorSystemData.inventories` 直接读写 ECS 库存；`Job::{Hired, Quest}` 驱动 `hired()/escorted()` 动作。
- **组件/时间**：`State` 注册 60+ 组件按同步方向分层（server→client、client→server、双向、server-local）；`DeltaTime=(dt*time_scale).min(1.0)`；`Time`（受 time_scale）、`TimeOfDay`（再乘 `day_cycle_coefficient`）、`ProgramTime`（不受 time_scale）；`DayPeriod` 以 6/11/16/19 小时划界。
- **迁移/存档**：rtsim 版本不匹配默认丢弃重建、解析失败改名为 `ron_backup`；`Migrate` 启动对账按 `world_site.origin == site.wpos` 重绑 site 并重建飞艇航线/船长与配额；块内字段缩短（"r"/"p"/"m"）与 `rugged_ser_enum_map` 跳过默认值。
- **性能取舍**：Rayon 并行只用于互不写共享表的段（NPC 大脑 `mem::take` 后 `par_iter_mut`、经济 `sites.par_iter_mut`）；`Quests` 用 `AtomicU64` 并行领号、tick 末统一插入；rtsim 存档用独立 `std::thread`+`AtomicFile` 而非慢作业池（IO 阻塞且需单调）。

## 关键源码锚点

- `rtsim/src/lib.rs:162-209,298-336` — RtState 与规则注册/emit/tick
- `rtsim/src/ai/mod.rs:150-424,661-772` — Action 组合子与 Tree 抢占
- `rtsim/src/rule/npc_ai/mod.rs:97-212,746-1077,1247-1569` — 调度、villager 作息、check_inbox、humanoid
- `rtsim/src/rule/architect.rs`、`simulate_npcs.rs`、`sync_npcs.rs`、`cleanup.rs`、`replenish_resources.rs`、`report.rs`
- `server/src/rtsim/mod.rs`、`tick.rs`；`server/src/sys/terrain.rs:120-175,329-403,661-682`；`server/src/lib.rs:792-1042`
- `world/src/site/economy/{mod.rs,context.rs,map_types.rs,cache.rs}`；`common/src/trade.rs`
- `world/src/sim/{mod.rs,erosion.rs,util.rs,way.rs}`；`world/src/civ/mod.rs`；`world/src/site/mod.rs`；`world/src/lib.rs`
- `common/state/src/state.rs`；`common/ecs/src/system.rs`；`common/src/clock.rs`；`server-cli/src/main.rs:49,287-442`

## 置信度

高（关键子系统全文精读+行号逐条回查）；未验证项见正文 §9（`common.professions` 数值、`Calendar`/`Spot`/`airship_travel`/`cmd.rs`/天气系统未深读）。
