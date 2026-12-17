# 16-veloren 专项深挖：rtsim × economy × worldsim × ECS tick

> 独立专项文档，不改动主报告 `REPORT.md`。所有源码锚点来自 `repos/16-veloren/`（commit `d193e7d`，workspace version 0.18.0，`Cargo.toml:1-30`）。凡标 `[推断]`/`[归纳]` 的段落为分析结论而非源码原话；其余论断均给出 `路径:行号`，已逐条回查行号附近符号。与主报告的关系：主报告已给出概览与 20 条精华卡，本文做子系统级加厚：rtsim 规则与事件管线、NPC AI 决策与行为清单、表 ↔ ECS 双域协议、economy 的数学模型与缺陷、worldsim 分步算法与参数、specs ECS/tick 调度链，最后给出可迁移到自研 WorldBox-like 的离屏世界模拟架构蓝图与证据化避坑清单。

---

## 0. 结论速览与阅读地图

**一句话结论**：Veloren 的“玩家不在场时世界持续演化”由两层组成——
1. **worldgen 期离线历史模拟**（`world` crate）：`World::generate` 先跑地形侵蚀/水文（`WorldSim::generate`），再生成文明/站点/路网（`Civs::generate`），再用 Lange-Lerner 式站点经济跑 500 年历史（`sim2::simulate → economy::simulate_economy`），最后撒 Spot/Waypoint（`world/src/lib.rs:133-163`）。这一层在服务器启动时**一次性**跑完，产出“有历史的初始世界”。
2. **运行期常驻高分辨率规则层**（`rtsim` crate + `server/src/rtsim/`）：一张不依赖区块加载的“全国人口表”（`Data`），每 30 TPS 服务器 tick 触发一次 `OnTick`，按 `seed+tick` 错峰、按 10/30/32/100 tick 分频、按 `par_iter_mut` 并行地跑 NPC 大脑、补员、清理、资源恢复；当某 NPC 所在区块因玩家靠近而加载时，`rtsim::tick::Sys` 把它“提升”为 specs ECS 实体交给微观 AI（行为树+物理+寻路），卸载时“溶解”回数据表（`server/src/rtsim/tick.rs:653-724`、`server/src/lib.rs:979-1042`）。

**五个最有工程价值的机制**（详见后文）：
- `Action` 组合子 + 优先级可抢占 `Tree`（`rtsim/src/ai/mod.rs:150-424,656-739`）——“介于协程与决策树之间”的 NPC 大脑写法。
- `SimulationMode::{Simulated, Loaded}` 双态 + `ChunkStates` 网格 + 事件回灌 hook 表（`rtsim/src/data/actor.rs:42-49`、`server/src/rtsim/mod.rs:190-308`）。
- 错峰分频 + 累计 dt + `discrete_chance(dt, p)`（`rtsim/src/rule/npc_ai/mod.rs:97-190`、`rtsim/src/ai/mod.rs:89-96`）。
- `Architect` 死亡队列 → 延迟补员 → 配额兜底闭环（`rtsim/src/rule/architect.rs:27-252`）。
- 站点经济的价值迭代 + 劳动力再配置 + 以物易物贸易（`world/src/site/economy/mod.rs:793-1169,352-765`），但注意它只在 worldgen 跑一次。

---

## 1. rtsim：容器、事件与规则模型

### 1.1 `RtState`：按类型擦除的三张表

`rtsim/src/lib.rs:162-166`：

```rust
pub struct RtState {
    resources: SendSyncAnyMap,   // 全局资源，如 Data、ChunkStates
    rules: SendSyncAnyMap,       // 每个 Rule 类型各自的状态
    event_handlers: SendSyncAnyMap, // 每个 Event 类型 -> Vec<闭包>
}
```

- `RtState::new(data)` 先调 `Data::prepare()`（当前仅 `quests.prepare()` 重建 `related_quests` 反查表，`rtsim/src/data/mod.rs:119`、`rtsim/src/data/quest.rs:107-117`），再 `start_default_rules()`（`rtsim/src/lib.rs:178-192,199-209`）。
- `start_rule::<R>()` 调用 `R::start(self)` 把事件处理器通过 `rtstate.bind::<R, E>(closure)` 注册到 `event_handlers[E]` 的 `Vec` 里（`rtsim/src/lib.rs:211-254`）。`EventHandlersOf<E>` 类型是 `Vec<Box<dyn Fn(&RtState, &World, IndexRef, &E, &mut E::SystemData) + Send + Sync>>`（`:169-176`）；事件处理时闭包内部 `state.rule_mut::<R>()` 取回规则自身状态再包成 `EventCtx`。这是典型的“用类型擦除 AnyMap 模拟 ECS 资源/系统，但不使用 ECS”的做法——`rtsim/src/lib.rs:56-65` 明确解释：rtsim 数据访问是跳跃、不可预测的，优化查找而非迭代，更像“带一大堆业务逻辑的关系数据库”。
- `emit::<E>()` 是**同步立刻执行所有处理器**（`rtsim/src/lib.rs:298-312`），代码自身 TODO 承认“未来应把事件排队到固定 rtsim tick 再执行”（`:305-306`）。这意味着 `OnTick` 一个事件里按注册顺序同步跑完 8 条规则；外部 hook（如 `hook_rtsim_actor_death`）也会在当前服务器 tick 内立刻同步改 rtsim 数据。
- `tick()` 只做三件事：`data.tick += 1`、写 `data.time_of_day`、构造 `OnTick { time_of_day, tick, time, dt }` 并 `emit`（`rtsim/src/lib.rs:314-336`）。`OnTick::SystemData = ActorSystemData`（`rtsim/src/event.rs:31-39`），包含 ECS 只读 `Pos` 存储、`IdMaps`、`ServerConstants`、`WeatherGrid`、`RtsimGizmos`、`AbilityMap`、`MaterialStatManifest` 与 `Mutex<WriteStorage<Inventory>>`（`rtsim/src/ai/mod.rs:119-129`）——即 rtsim 在 tick 时可以**读 ECS 位置/天气/身份映射，甚至改 ECS 库存**，但只通过这几个窄口子。

**事件清单**（`rtsim/src/event.rs:24-91` 与 `server/src/rtsim/event.rs:4-11`）：

| 事件 | 载荷 | 触发源 | 主要处理器 |
|---|---|---|---|
| `OnSetup` | 无 | `RtSim::new` 末尾 `state.emit(OnSetup, …, world, index)`（`server/src/rtsim/mod.rs:135`） | `Migrate`（迁移/飞艇/配额）、`SyncNpcs`（建 actor_grid、站点人口、nearby_sites_by_size） |
| `OnTick` | time_of_day, time, tick, dt | `RtState::tick`（`rtsim/src/lib.rs:314-336`） | `Architect`, `ReplenishResources`, `SyncNpcs`, `SimulateNpcs`, `NpcAi`, `CleanUp` |
| `OnDeath` | actor, wpos, killer | 服务器 `hook_rtsim_actor_death`（`server/src/events/entity_manipulation.rs:1362-1386`） | `Architect::on_death`、`ReportEvents::on_death`、`SyncNpcs::on_death` |
| `OnHealthChange` | actor, cause, new_health_fraction, change | `hook_rtsim_actor_hp_change`（`entity_manipulation.rs:277-292`） | `SyncNpcs`（更新 `presence.health_fraction`，忽略=0 的死亡情形）、`SimulateNpcs`（±情绪） |
| `OnHelped` | actor, saver | `hook_rtsim_actor_helped`（`entity_manipulation.rs:380-388`） | `SimulateNpcs`（道谢 + `FRIEND` 情绪） |
| `OnTheft` | actor, wpos, sprite, site | `hook_pickup_owned_sprite`（`inventory_manip.rs:361-369`；`server/src/rtsim/mod.rs:162-188` 反查所属站点） | `ReportEvents::on_theft` |
| `OnMountVolume` | actor, VolumePos | `hook_character_mount_volume`（`mounting.rs:146-162`） | `SimulateNpcs::on_mount_volume`（驾驶员对乘客说欢迎语） |
| `OnBlockChange` | `Vec<BlockDiff>` | `Server::tick` 的 `on_block_update` 回调（仅当 `old.get_rtsim_resource() != new.get_rtsim_resource()`，`server/src/lib.rs:858-870`） | `DepleteResources`（服务器追加规则） |

### 1.2 默认规则注册顺序与分频总表

`RtState::start_default_rules`（`rtsim/src/lib.rs:199-209`）注册 8 条规则，服务器 `rule::start_rules` 追加 `DepleteResources`（`server/src/rtsim/rule/mod.rs:6-9`）。它们在同一个 `OnTick` 中按**注册顺序**同步执行，所以顺序即依赖：`Architect → ReplenishResources → SyncNpcs → SimulateNpcs → NpcAi → CleanUp → DepleteResources`。

| 规则 | 周期/节流 | 做什么 | 锚点 |
|---|---|---|---|
| `Migrate` | 仅 `OnSetup` | 删除无对应 world site 的站点、为新站点生成 rtsim `Site`、重分配无家 NPC、重建飞艇航线/船长、重算 `Architect.population` 与 `wanted_population` | `rtsim/src/rule/migrate.rs:23-202` |
| `Architect` | 每 32 tick（`ARCHITECT_TICK_SKIP=32`） | 死亡队列 → 配额补员 → 1 游戏日延迟后重生 | `rtsim/src/rule/architect.rs:27,55-252` |
| `ReplenishResources` | 每 tick 轮转 8192 chunk，目标 1 小时回满 | `chunk.res += world_size*dt/(3600*8192)` clamp(0,1) | `rtsim/src/rule/replenish_resources.rs:9-40` |
| `ReportEvents` | 事件驱动（OnDeath/OnTheft） | 生成 `Report` 推给半径 32/24 内 NPC 的 inbox | `rtsim/src/rule/report.rs:19-74` |
| `SyncNpcs` | 每 tick（OnTick）+ 事件 | 更新 actor.current_site、家乡站点共享报告、actor_grid 增量、玩家下线检测 | `rtsim/src/rule/sync_npcs.rs:93-159` |
| `SimulateNpcs` | 每 tick（OnTick）+ 事件 | 维护骑乘链接、按 `NpcActivity` 离线推进位置、贴地、换家、创建任务、写 job | `rtsim/src/rule/simulate_npcs.rs:87-360` |
| `NpcAi` | 每 tick；Loaded 每 tick，Simulated 按 `(seed+tick)%10==0` | 并行跑行为树，产出 controller/inbox/sentiment 修改 | `rtsim/src/rule/npc_ai/mod.rs:97,107-212` |
| `CleanUp` | 每 tick；情绪衰减/NPC 清理/阵营/站点按 seed+tick 错峰 30/100/30/30 | 死亡 NPC 删除、清理 sentiments/reports、报表过期 | `rtsim/src/rule/cleanup.rs:6-9,17-79` |
| `DepleteResources` | 事件驱动（OnBlockChange） | 用 `max_res` 把方块 damage 归一成 0..1 丰度因子增减 | `server/src/rtsim/rule/deplete_resources.rs:7-53` |

**为什么同步顺序有效**（[归纳]）：`SyncNpcs` 在 `NpcAi` 之前跑，保证 AI 读到最新的 `current_site`/`known_reports`；`SimulateNpcs` 在 `NpcAi` 之前跑，保证上一轮 AI 写入的 `controller.activity` 先推进位置、再被本轮 `brain.tick` 覆盖；`NpcAi` 内的 `std::mem::take` 取出 controller 再 `controller.reset(npc)`（`rtsim/src/data/actor.rs:85-92`），意味着 **activity/look_dir 是每轮重算的（除非 AI 每轮都重新 do_*），只有持久字段（job/sentiments/known_reports）跨 tick 保留**。因此“离屏 NPC 正在走向某处”靠的是行为树对象自身的状态（`Brain.action` 常驻 `Npc.brain`，#[serde(skip)] 不持久）每轮重放 `do_goto`，而不是靠 `controller.activity` 持久化。

### 1.3 持久化、版本与迁移

- `Data::CURRENT_VERSION = 11`（`rtsim/src/data/mod.rs:37`）。注释说明版本号**不需要每次字段增删都加**，只在需要“硬清空 rtsim 数据”时递增（`:32-36`）。
- 读写用 `rmp_serde`（MessagePack）`write_named` 保留字段名（`:99-113`）；`read` 时若 `version != CURRENT_VERSION` 返回 `ReadError::VersionMismatch(Box<Data>)`（`:72-76,99-109`）。
- 加载策略（`server/src/rtsim/mod.rs:50-121`）：环境变量 `RTSIM_NOLOAD=1` 跳过加载；`RTSIM_IGNORE_VERSION` 存在时即使版本不匹配也接受（`:56`）；版本不匹配默认打警告并**丢弃重新生成**（`:59-64`）；`should_purge=true` 同样丢弃（`:67-75`）；解析失败把旧文件改名 `*.ron_backup`/`*.ron_backup_N` 后重新 `Data::generate`（`:76-104`）；无文件则 `Data::generate(settings, world, index)`（`:118`）。
- 存档路径：`data_dir/rtsim/data.dat`，或环境变量 `VELOREN_RTSIM` 指定目录（`:140-149`）。
- 存档线程：`RtSim::save` 懒创建一条 `std::thread`，`unbounded` channel 接收 `Data` 克隆，`AtomicFile` 原子覆写（`:310-340, 359-372`）；注释解释不用慢作业池的两条理由：IO 阻塞为主、需要保证保存顺序单调（`:313-317`）。每 60 秒检查一次 `last_saved.elapsed()>60s` 触发（`server/src/rtsim/tick.rs:540-547`），停机时 `save(true)` 等待线程结束（`server/src/lib.rs:1817`）。
- 紧凑编码：`rugged_ser_enum_map` 序列化时**跳过等于默认值的项**（`rtsim/src/data/mod.rs:122-166`），`Nature::Chunk.res` 用 `DEFAULT=1` 且字段名缩短为 `"r"`（`rtsim/src/data/nature.rs:62-65`），`Sentiment` 字段名 `"p"`、`Sentiments` 为 `"m"`（`rtsim/src/data/sentiment.rs:38,105`），`TerrainResource` 用 `"0".."a"`、`Role`/`Profession` 用数字（`common/src/rtsim.rs:388-484`）。[推断] 这是为数百 MB 级世界存档做的体积优化，对自研项目若用 JSON/SQLite 可忽略，但“字段改名+短枚举序号”会影响向前兼容，应谨慎。
- `Migrate` 规则在每次启动做“世界数据 ↔ rtsim 数据”的对账（`rtsim/src/rule/migrate.rs:28-71`）：按 `world_site.origin == site.wpos` 重新绑定 `world_site` 与 `world_site_map`，删掉世界生成已变化的站点，并为新 world site 补生成 rtsim Site。理由注释见 `rtsim/src/data/site.rs:28-42`：两套 site 定义终将合并，目前用 `origin` 匹配是“固有可失败过程”。飞艇在数据里只存“船长+船”Actor，航线不持久，每次启动用 `airship_spawning_locations` 重新绑定（`migrate.rs:147-187`、`rtsim/src/data/airship.rs:14-24`）。

### 1.4 rtsim 持久根 `Data` 与核心结构字段表

`rtsim/src/data/mod.rs:39-70`：

| 字段 | 类型 | 语义 | 容器选型/原因 | 持久化 |
|---|---|---|---|---|
| `version` | u32 | 格式版本（缺省 0） | 标量 | 是 |
| `nature` | `Nature` | 每 chunk 的自然资源丰度因子（0..1） | `Grid<Chunk>` 稠密二维网格按 chunk 索引 | 是 |
| `actors` | `Actors` | 全部 NPC 与玩家角色 | `DenseSlotMap<ActorId, Actor>` + `ActorLinks`；`actor_grid` skip | 是（grid 否） |
| `sites` | `Sites` | rtsim 站点（与 world site 1:1 弱绑定） | `DenseSlotMap<SiteId, Site>` + `world_site_map` skip | 是 |
| `factions` | `Factions` | 阵营 | `DenseSlotMap` | 是 |
| `reports` | `Reports` | 流言（Death/Theft） | `DenseSlotMap` | 是 |
| `architect` | `Architect` | 死亡队列；`population`/`wanted_population` 启动重算 | `VecDeque<Death>`；`EnumMap<TrackedPopulation,u32>` | 队列是，统计否 |
| `quests` | `Quests` | 护送/击杀/信使任务 | `HashMap<QuestId, Quest>` + 反查 `related_quests` skip | 是 |
| `tick` | u64 | rtsim tick 计数 | 标量 | 是 |
| `time_of_day` | `TimeOfDay(f64)` | 游戏内时刻（秒） | 标量 | 是 |
| `should_purge` | bool | 加载后忽略并覆盖 | 标量 | 是 |
| `airship_sim` | `AirshipSim` | 飞艇航线分配/飞行员顺序 | `DHashMap`；`#[serde(skip)]` | 否 |

`Actors`（`rtsim/src/data/actor.rs:775-795`）：`actors: DenseSlotMap<ActorId, Actor>`、`mounts: ActorLinks`（`DenseSlotMap<MountId, ActorLink>` + `mount_map: SecondaryMap<ActorId, Riders>` + `rider_map: HashMap<ActorId, MountId>`，`AddMounting` 防链式骑乘，`:652-701`）、`actor_grid: Grid<GridCell>`（skip，`Grid<GridCell>` 每 chunk 一个 `Vec<ActorId>`）。`nearby()` 查 `LOCALITY` 3×3 chunk 再按半径平方过滤，代码注释自承理论 O(n²) 且半径 >32 不保证正确（`:811-834`）。

`Actor` / `Npc` / `Controller`（`rtsim/src/data/actor.rs:64-83,277-342`）：

| 结构 | 字段 | 类型 | 说明 |
|---|---|---|---|
| `Actor` | `kind` | `ActorKind::{Npc(Npc), Character(Character)}` | NPC 与玩家共用一张表；`Character{id: CharacterId, last_present_at: Option<u64>}` |
| | `seed` | u32 | 姓名/外观/错峰相位/情绪清理相位都由它派生 |
| | `wpos`/`dir` | `Vec3<f32>`/`Vec2<f32>` | 离屏权威位置与朝向 |
| | `body` | `comp::Body` | 决定速度、飞行高度、能否过水 |
| | `role` | `Role::{Civilised(Option<Profession>), Wild, Monster, Vehicle}` | 职业/种族分类 |
| | `home`/`faction` | `Option<SiteId>`/`Option<FactionId>` | 所属站点/阵营 |
| | `presence` | `Option<Presence{health_fraction: f32}>` | None=不在世界；<=0 为死 |
| | `chunk_pos`/`current_site`/`mode` | `#[serde(skip)]` | 运行期缓存；`mode: SimulationMode::{Simulated, Loaded}` |
| `Npc` | `known_reports` | `HashSet<ReportId>` | 已知流言；家乡站点作为公告板扩散 |
| | `personality` | `Personality`（5 个 u8 大五人格） | 如 `Introverted` 跳过社交 |
| | `sentiments` | `Sentiments`（`HashMap<Target, Sentiment>`，i8） | 对 Actor/Faction 的情绪 |
| | `job` | `Option<Job::{Hired(ActorId, Time), Quest(QuestId)}>` | 长期可中断工作 |
| | `controller`/`inbox`/`brain` | `#[serde(skip)]` | 每轮重算；`Brain{action: Box<dyn Action<(), !>>}` |
| `Controller` | `actions` | `Vec<NpcAction>` | 一次性动作 Say/Attack/Dialogue/Msg |
| | `activity` | `Option<NpcActivity>` | Goto/GotoFlying/Gather/HuntAnimals/Dance/Cheer/Sit/Talk |
| | `new_home`/`look_dir`/`job`/`quests_to_create`/`current_airship_pilot_leg` | — | 意图修改，由 SimulateNpcs/tick.rs 消费 |

`Actor::clone` 故意把 `controller/inbox/brain` 置空（`:362-394`），所以存档克隆不会深拷贝动态行为树；`Brain` 首次为 `None` 时在 `NpcAi` 里按 `think().repeat().with_state(DefaultState{...})` 懒创建（`rtsim/src/rule/npc_ai/mod.rs:136-141`）。

---

## 2. rtsim NPC AI：组合子、决策流与具体行为

### 2.1 `Action` trait 与组合子语义

`rtsim/src/ai/mod.rs` 定义 `pub trait Action<S = (), R = ()>: Any + Send + Sync`（`:150-424`），核心四方法：
- `fn tick(&mut self, ctx: &mut NpcCtx, state: &mut S) -> ControlFlow<R>`：推进一帧；`Continue` 未完成、`Break(R)` 完成。
- `fn reset(&mut self)`：重复前复原。
- `fn on_cancel(&mut self, ctx, state)`：被抢占/提前结束时递归清理（内层先于外层）。
- `fn backtrace(&self, bt: &mut Vec<String>)`：调试回溯（`/npc_info` 使用）。

组合子（每个都是实现 `Action` 的小状态机，`#[derive(Copy, Clone)]` 多数，可零成本组合）：

| 组合子 | 构造 | 完成语义 | 锚点 |
|---|---|---|---|
| `Now<F,A>` | `now(|ctx,state| action)` | 首次 tick 时才调用闭包构造子动作（“当前世界的快照”），之后委托；backtrace 未构造时显示 `<thinking>` | `:471-519` |
| `Until<F,A>` | `until(|ctx,state| -> ControlFlow<R1,A>)` | 每次子动作返回 `Break` 后清空子动作、从闭包重新获取；闭包返回 `Break(b)` 则整体完成 | `:524-575` |
| `Just<F,R>` | `just(|ctx,state| r)` | 执行一次闭包立即 `Break(r)` | `:580-613` |
| `Finish` | `finish()` | 立即 `Break(())`，用于决策分支“什么都不做” | `:618-652` |
| `Then<A0,A1>` | `a0.then(a1)` | 顺序：a0 完成后 a1；`on_cancel` 只取消当前阶段 | `:796-843` |
| `AndThen<A0,F,A1>` | `a0.and_then(|r| a1)` | 用 a0 的返回值构造 a1 | `:848-896` |
| `InterruptWith<A0,F,A1>` | `a0.interrupt_with(|ctx,state| Option<A1>)` | 每 tick 先问闭包要否插入子动作，插入后先跑 a1，完成后回到 a0 | `:901-956` |
| `Repeat<A>` | `a.repeat()` | 返回 `ControlFlow<!>`（永不结束），每次 `Break` 后 `reset()` 重来 | `:961-980` |
| `Sequence<I,A>` | `seq(iter_of_actions)` | 迭代器逐个执行，耗尽时 `Break(())`；`Resettable<I>` 保存原始迭代器以便 reset | `:985-1057` |
| `StopIf<A,P>` | `a.stop_if(predicate)` | 谓词 `should(ctx)` 为真则 `on_cancel` 后 `Break(None)`；否则透传 a 的 `Break(Some(r))` | `:1062-1085` |
| `WhenCancelled<A,F>` | `a.when_cancelled(f)` | 仅在 `on_cancel` 时额外调用 f | `:1090-1108` |
| `Map`/`MapState`/`WithState`/`Debug` | `a.map(f)` 等 | 映射返回值/映射状态/给子动作配状态/调试标签 | `:1113-1200` |
| `WithPriority<A>` | `a.with_priority(n)`/`with_important_priority()` | tick 时 `ctx.current_action_priority = max(..., n)` | `:777-791` |
| `Tree<S,F,R>` | `choose(|ctx,state,consider| ...)` | **带优先级的可抢占决策**（见 2.2） | `:661-772` |
| `Either<A,B>` | `a.l()`/`a.r()` 或 `Either::Left/Right` | 类型擦除之外的零分配分支合并，文档建议优先 `Either` 再考虑 `boxed()` | `:438-466,388-402` |

谓词 `Predicate`（`rtsim/src/ai/predicate.rs`）：`Yes`、`EveryRange`（随机区间倒计时，消耗 `ctx.dt`，`:29-58`）、`Chance<P>`（`pred.should && rng.random_bool(chance)`，`:60-72`）、`timeout(seconds)`（线性递减，`:81-93`）、以及任意 `Fn(&mut NpcCtx)->bool`。`EveryRange::time_hint`/`Timeout::time_hint` 预留给将来调度器做“按事件预算”。

**与 dt 无关的概率**：`NpcCtx::chance(per_second)` 调 `discrete_chance(dt, p)`（`rtsim/src/ai/mod.rs:89-96`）：`dt<=1.0` 时用 `(dt*p).clamp(0,1)`，否则用 `1-(1-p)^dt`；带单测 `test_discrete_chance`（`:98-103`，0.2/s 在 10 秒内 ≈89%）。因为离屏 NPC 拿到的是 10 帧累计 `simulated_dt`（常 >1.0），这个函数保证“每秒 0.2 次”在跳帧和逐帧两种情况下等价。

### 2.2 `Tree`（`choose`）优先级抢占算法

`rtsim/src/ai/mod.rs:661-739` 的实现是关键：

```rust
pub struct Tree<S, F, R> {
    next: F,
    current: Option<(Box<dyn Action<S, R>>, u32 /*base_priority*/, u32 /*override_priority*/)>,
}
// Consider::action: 仅当当前动作的 max(base, override) < 新优先级 时才替换并记入 to_cancel
if !matches!(&mut self.current, Some((_, base, ov)) if (*base).max(*ov) >= priority)
    && let Some((old, _, _)) = self.current.replace((Box::new(action), priority, 0))
{ self.to_cancel.push(old); }
// Tree::tick:
(self.next)(ctx, state, &mut Consider { current: &mut self.current, to_cancel: &mut to_cancel });
for mut old in to_cancel { old.on_cancel(ctx, state); }
// 跑当前动作，期间子动作可通过 WithPriority 写入 ctx.current_action_priority
let old_priority = ctx.current_action_priority; ctx.current_action_priority = 0;
match current.tick(ctx, state) {
    Continue(()) => { *override_priority = ctx.current_action_priority; Continue(()) }
    Break(r) => { self.current = None; Break(r) }
}
ctx.current_action_priority = old_priority;
```

优先级常量：`PRIORITY_URGENT=100`、`PRIORITY_IMPORTANT=50`、`PRIORITY_CASUAL=0`（`:656-658`）。要点：
1. 决策闭包每 tick 都跑，可以按条件 `consider.urgent/important/casual(action)`。
2. 同优先级或更低的新动作**不会**打断正在进行的动作；只有更高优先级才替换并调用旧动作 `on_cancel`。
3. 正在执行的动作内部若包裹了 `with_important_priority()`（如 `do_dialogue` 用了它，`rtsim/src/rule/npc_ai/util.rs:58`），会把 `ctx.current_action_priority` 提升为 50，随后 Tree 把它存进 `override_priority`，于是 **更外层 Tree 在做替换决策时看到的是这个提升后的优先级**（因为 `ctx` 贯穿整个树）。这实现了“对话/任务期间不被 casual 行为打断”的跨层保护。
4. 动作 `Break` 后 `self.current=None`，下一次 tick 重新决策。

### 2.3 顶层 `think()` 与 `humanoid()` 决策树

`NpcAi::start` 注册 `OnTick` 闭包（`rtsim/src/rule/npc_ai/mod.rs:115-209`）：
1. 维护 `last_ticks: VecDeque<f32>`（长度 10，初值全 `1.0/30.0`，`:111-119`）；每 tick 推入 `ctx.event.dt`、弹出最旧；`simulated_dt = sum(last_ticks)`（`:149`）。
2. 过滤出“存活、非 Vehicle、是 Loaded 或 `(seed+tick)%10==0`”的 actor（`:127-129`）；`std::mem::take` 其 `controller/inbox/sentiments/known_reports/brain` 与 gizmos 跟踪句柄，装进 `Vec`（`:122-145`）。`brain` 为 None 时构造 `think().repeat().with_state(DefaultState { socialize_timer: every_range(15..30s), move_home_timer: every_range(400..2000s).chance(0.5) })`（`:136-141`）。
3. `data.actors[*actor_id]` 只读借用 `&*ctx.state.data()`，用 `npc_data.par_iter_mut().for_each(...)` 在 Rayon 上并行执行每个 `brain.action.tick(&mut NpcCtx{...})`（`:152-191`）。
   - **`dt` 传入**：Loaded 用当帧 `ctx.event.dt`；Simulated 用 `simulated_dt`（`:177-181`）。
   - **随机源每 tick 随机种子**：`ChaChaRng::from_seed(rand::rng().random::<[u8;32]>())`（`:182`），不是由 actor.seed 派生——意味着**离屏 AI 不可复现**（与 rtsim 持久化的“确定论”设计相矛盾的现实权衡；不过 AI 决策只影响主观行为，不影响逐步演化的数值模拟）。
   - `inbox.clear()`：未处理完的输入直接丢弃（`:189`），注释承认消息不保证被接收/处理（`rtsim/src/lib.rs:89-90`）。
4. 写回各字段到 `data.actors`（`:193-208`）。

`think()`（`:1766-1781`）：`Body::Humanoid` → `humanoid()`；`Body::BirdLarge` → `bird_large()`；其余按 `Role`：`Civilised` → `socialize()`，`Monster` → `monster()`（16 个 `BipedLarge` 物种中部分有专属刷怪点选择，见 Architect），`Wild`/`Vehicle` → `idle()`。全部 `.repeat()`，状态 `DefaultState` 提供定时器。

`humanoid()`（`:1500-1569`）结构：`choose(|ctx,_,consider| { ... }).interrupt_with(react_to_events)`：
- **骑乘分支**：`mounts.get_mount_link(actor_id)` 有值 → 若 `is_steering`：按坐骑 `Body::Ship` 类型选 `pilot(body)`（AirBalloon）/`airship_ai::pilot_airship()`（DefaultAirship）/`captain()`（SailBoat|Galleon），都 `consider.important(...)`；非掌舵乘客则 `socialize()` important；坐骑不存在 → `finish()` casual。
- **有 `npc.job`**：
  - `Job::Hired(tgt,_)`：`util::actor_exists(tgt)` 则 `hired(tgt)` important（`:615-687`：`follow_actor(tgt,5.0)` + `interrupt_with` 处理雇佣到期 `ctx.time > expires` → `end_hiring` + 去对话说 `npc-dialogue-hire_expired`；对雇主情绪降到 `RIVAL` 时解雇并说 `npc-dialogue-hire_cancelled_unhappy`；若雇主在当前站点的酒馆里，则说 `npc-dialogue-hire_arrive_tavern` 并 `go_to_tavern` 跟过去）。
  - `Job::Quest(qid)`：`Escort{escortee==自己}` 则 `quest::escorted(qid, escorter, to)` important；其他任务类型 `end_quest()`。
- **无工作按职业分派**（casual）：
  - `Adventurer(_) | Merchant` → `adventure()`（`:584-613`）：每 tick 以 25% 概率挑一个“有 workshop 的、不是当前站的”最近站点；记住目标后用 `travel_to_site(tgt, 0.6)`（important）→ 到站后 `villager(tgt)` 重复执行直到 `timeout(wait)`，商人等 15 分钟、其他 3 分钟；出发前说 `npc-speech-moving_on`。
  - `Pirate(is_leader)` → `pirate(is_leader)`（`:372-582`）：船长且在家乡站点时，约每小时一次（`ctx.chance(1/1200)`）尝试发起一次“劫掠”：挑 10 km 内更大站点，筛选同阵营、未受雇的普通海盗 >3 人后 `consider.important(...)`：循环找同伴 `follow_actor(npc,5.0)` 到 6m 内 `send_msg(npc, NpcMsg::RequestHire)` 并等待多种雇佣人数达标 → `travel_to_site(raid_site, 0.8)` → `villager(raid_site)` 待 60–120 秒（**TODO: Replace this with raiding stuff**，`:493`）→ 走回家 → 对雇佣对象发 `EndHire`。非船长且被雇佣则跟随招募者；无家则找最近有 `PirateHideout` 的站点设 new_home。
  - 其余有家 → `villager(home)`；无家 → `idle()`。
- **`react_to_events`**（`interrupt_with` 每 tick 询问，`:1493-1498`）：`check_inbox`（消费 inbox 事件）或 `check_for_enemies`（24m 内 Sentiment::ENEMY 目标则 `attack`）或 `quest::check_for_timeouts`。优先级 important（由动作内部 `with_important_priority` / `do_dialogue` 提权）。

### 2.4 `villager(site)` 作息行为清单

`rtsim/src/rule/npc_ai/mod.rs:746-1077` 是文本最长也最“WorldBox 味”的行为树：`choose(move |ctx, state: &mut DefaultState, consider| { ... })`，按以下顺序**同时注册**多个候选，`Consider` 只接受优先级更高的；后被注册的 casual 仅在前面没有更高优先级时生效（[归纳] 顺序即优先级：先注册 important 的条件满足则占住，后续同优先级 replacement 因 `>=` 不替换；casual 之间先注册者占位）。具体：
1. **迁居判断**（important，`:749-786`）：`move_home_timer` 触发（400–2000s 区间×0.5 概率）且目前在家乡，且家乡“人口/房屋数 > 1.5”时，在所有“人口/房屋比更小”的站点中选最近者，`travel_to_site(new_home, 0.5)` 后 `set_new_home(new_home)`，途中说 `npc-speech-migrating`。
2. **时间/天气读取**（`:788-794`）：`day_period = actor.get_day_period(time_of_day)`（带 ±3600 秒个体偏移，`rtsim/src/data/actor.rs:541-544`）；`is_weekend = time_of_day.day() % 6 == 0`（注意 `day()` 是当天秒数 rem_euclid(86400)，`common/src/resources.rs:41-43`——[推断] 这是一个 bug：`day() % 6` 并非“第几天 %6”，而是“当天秒数 % 6”，几乎永远为 0 以外的值且随时间抖动；原作者大概率想表达 `(time/DAY) % 6`）；`is_evening = Evening`；`is_raining = weather_grid.is_raining(wpos.xy())`。
3. **天黑（非 Guard）**（important，`:796-835`）：若访问站点内有房屋则选一间随机屋的 root_tile 中心，`say("npc-speech-night_time")` → `travel_to_point(house_wpos, 0.65)` → `socialize().repeat().stop_if(is_light)` → `say("npc-speech-day_time")`。
4. **下雨（非 Guard）**（important，`:837-875`）：同理去房屋，停下直到 `!is_raining`，说 `npc-speech-seeking_shelter_rain`/`npc-speech-rain_stopped`。
5. **娱乐**（casual，`:877-935`）：条件 `非 Guard/Chef && (Evening || is_weekend || 5% 随机)`；收集所有 fun activities：竞技场（若 `PlotKind::DesertCityArena`）挑四个看台之一坐下/欢呼/跳舞 100–300 秒；酒馆（`PlotKind::Tavern`）`go_to_tavern` 100–300 秒；随机选一个。
6. **职业本职**（casual，各自 `rng.random_bool(0.8)` 闸门）：
   - `Herbalist`：`find_forest`（`Spiral2d` 随机跳过 1–64、取 24 个 chunk 找 `tree_density>0.75 && surface_veg>0.5`）→ `travel_to_point(forest, 0.5)` → `do_gather([Fruit, Mushroom, Plant])` 重复 10–30 秒。
   - `Farmer`：`find_farm`（站点内随机 `FarmField` plot）→ `travel_to_point(farm, 0.5)` → `do_gather` 30–120 秒。
   - `Hunter`：`say("npc-speech-start_hunting")` → 去森林 → `do_hunt_animals()` 30–60 秒。
   - `Guard`：去站点随机 plaza（`site.plazas()` 的随机 plot 的随机 tile）`travel_to_point(0.4)`，`interrupt_with` 以 0.0003 概率说 `npc-speech-guard_thought`。
   - `Merchant`：说 `npc-speech-merchant_sell_directed`（30% 概率对 8m 内随机 actor）或 `npc-speech-merchant_sell_undirected`，idle 8 秒循环共 60 秒。
   - `Chef`：找酒馆的 `tavern::Detail::Bar`，`travel_to_point(door)` → `goto(bar_pos, WALKING_SPEED=0.35, 2.0)` → 对着房间中心跳 60 秒舞（**TODO: Just dance there for now**，`:1050`）。
7. **兜底**（casual，`:1056-1074`）：去随机 plaza → `socialize()` 重复到 `timeout(30–90s)`。

`socialize()`（`:338-370`）：**仅在 `mode==Loaded` 时**、`socialize_timer.should(ctx)` 且非 `Introverted` 才动作：15% 概率原地跳舞 6 秒；否则从 8m 内 `nearby` 选一个 actor 去 `smalltalk_to(other)`（`:261-336`），之后 idle 4 秒。小对话内容按概率挑：20% 对 NPC 直接结束（防无限对话）；30% 提附近 site（`nearby_sites_by_size`）；30% 提当前站名；30% 报最近 `Role::Monster` 的方向距离；夜晚 60% 说夜晚台词；30% 海盗台词；否则人格通用台词。对话对玩家无等待、对 NPC 等 1.5 秒再说。注意 `is_weekend` 那个 bug 之外，这里的 `ctx.actor.current_site` 由 `SyncNpcs` 每 tick 写入，所以离屏 NPC 的“当前站”也是准确到 chunk 级的。

`go_to_tavern`（`:1079-1173`）：`now` 里解析酒馆房间的 Stage/Bar/Table 细节，先走到 `door_wpos`，再用 `with_state((last_action, EveryRange(5..10s)))` 在三种行为（上台跳舞 20–30s / 坐椅子 30–60s / 去吧台社交 10–25s）中挑一个**与上次不同**的，循环。

`pilot(body)`（`:1175-1214`）：在除当前站外有 `airship_dock_info()` 的站点中随机挑一个，`goto_2d_flying(1.0, 50.0, 150.0, 110.0, ship.flying_height())` 再 `goto_2d_flying(1.0, 10.0, 32.0, 16.0, 30.0)`（降落高度参数），循环。真正的飞艇调度在 `airship_ai::pilot_airship()`（`rtsim/src/rule/npc_ai/airship_ai.rs:1083`），其航线来自 `AirshipFlightPhase::{DepartureCruise, ApproachCruise, Transition, Descent, Docked, Ascent}` 的 `seq(fly_airship(phase, approach))`（`:1266-1328`），并有 `StuckAirshipTracker`（位置历史、倒飞脱困，`BACKOUT_DIST=100.0`，`:88-120`）与每 5 秒的进度广播 `AIRSHIP_PROGRESS_UPDATE_INTERVAL=5.0`（`:40`）。`captain()`（`:1216-1245`）最简单：在相邻 8 个 chunk 中找水面 `goto(wpos,0.7,5.0)` 随机航行，循环。

`bird_large()`（`:1571-1687`）与 `monster()`（`:1689-1764`）：两者都用“持有 bearing 游走”的随机游走器；`bird_large` 遇深海反转、在高树密度区飞更高（height_factor 2.0）、在家乡站点且未离家时按物种选特定 `SiteKind` 的站点作为新家并飞过去；`monster` 每 9–11 分钟（`540 + rng(0..120)` 秒）选一个新漫游点，用 `bearing += (roam - pos)*dt` 做回复力并加随机扰动，目标 24m 前向点，遇深海反转。

### 2.5 社交记忆：`Report`、`Sentiments`、`check_inbox`

- `Report { kind: ReportKind::{Death{actor,killer}, Theft{thief, site, sprite}}, at_tod: TimeOfDay }`（`rtsim/src/data/report.rs:25-63`）；记忆期 `remember_for`：谋杀 15 天、普通死亡 5 天、盗窃 1.5 天（`:33-47`），`CleanUp` 时 `Reports::cleanup` 按 `time_of_day` 过期并 `retain`（`:73-79`）。
- 生成：`ReportEvents::on_death` 对半径 32 内 `actors.nearby(None, wpos, 32.0)` 推 `NpcInput::Report(id)`（`rtsim/src/rule/report.rs:19-46`）；`on_theft` 半径 24（`:48-74`）。代码 TODO 自承应改为“按 chunk 索引报告，NPC 自行查询”，而非往每个 inbox 里推（`:35-37`）。
- 传播：`SyncNpcs::on_tick` 中如果 NPC 当前站在家乡，就把 `npc.known_reports` 并入 `site.known_reports`，并把站点里自己不知道的报告推进 `npc.inbox`（`rtsim/src/rule/sync_npcs.rs:108-124`）。这就是“回到家乡像上公告板一样交换流言”的机制（TODO: Only share new reports / Sites should have an inbox and own AI）。
- `Sentiment`（`rtsim/src/data/sentiment.rs:99-201`）：`positivity: i8`，语义 `value() = positivity / 126.0 ∈ [-1,1]`；阈值常量：`ALLY=0.3, FRIEND=0.6, HERO=0.8, POSITIVE=0.1, NEGATIVE=-0.1, RIVAL=-0.3, ENEMY=-0.6, VILLAIN=-0.8`（`:112-137`）。`change_by(change, cap)` 带饱和加/减并 clamp 到 ±cap（`:143-156`），`limit_below(cap)` 压到阈值下（`:161-171`）。
- 衰减：`decay(rng, dt)` 每 tick 以概率 `chance = 1 / ((value²*0.24 + 1) * (1/25) * DECAY_TIME_FACTOR * dt)`（`DECAY_TIME_FACTOR=2500.0`，`:12-14,173-187`）向 0 退一格（`positivity -= signum`）；为了兼容小概率 RNG，用两个 `random_bool(chance.sqrt())` 的乘积（`:181-184`）。文档给出的常见半衰期：POSITIVE/NEGATIVE ~26 分钟、ALLY/RIVAL ~3.4 小时、FRIEND/ENEMY ~21 小时、HERO/VILLAIN ~47 小时（`:63-68`）。清理时超额度（NPC 128、阵营 1024 条，`:9-10`）按 `|positivity|` 用 BinaryHeap 保留最强烈者（`:77-96`）。
- `check_inbox`（`rtsim/src/rule/npc_ai/mod.rs:1247-1477`）逐条 `retain` 处理 `NpcInput`：
  - `Report(Death{killer, actor})`：仅 `Role::Civilised` 处理；先算 `can_damage_killer`（按双方 Role/Profession 的硬编码矩阵，Pirate/Cultist 互不相恨等，`:1267-1311`）和 `is_victim_inherent_enemy`（市民对怪物等，`:1315-1344`）；然后 `change_by(change, Sentiment::VILLAIN)`，change = 若被杀者是敌人 `+0.25`，否则 `-0.75`（`:1349-1361`）；若被杀者是玩家角色，则对玩家 `limit_below(0.1)` + `NEGATIVE`（别追着玩家打，`:1365-1376`）；5 分钟内（`REPORT_RESPONSE_TIME=300s`，`:1256`）会追到凶手面前说 `npc-speech-witness_murder`/`witness_enemy_murder`/`witness_death`。
  - `Report(Theft)`：若 `site == actor.home`，对窃贼 `change_by(-0.2, ENEMY)`；若自己是农夫且偷的是植物类 sprite 说专属台词。
  - `Interaction(by)` → `talk_to(by)`（对玩家进对话 `dialogue::general`，对 NPC `smalltalk_to`，敌对则拒绝 `npc-speech-reject_rival`，`:219-235`）。
  - `Msg{from, RequestHire}` → 2 秒后说 `npc-response-accept_hire` 并 `set_newly_hired(from, Time(INFINITY))`。
  - `Msg{from, EndHire}` → 若雇主匹配则 `end_hiring()`。
  - `Dialogue(..)` 保留给具体对话动作处理（`:1443`）。

### 2.6 对话、任务、雇佣的协议

- 对话会话：`Controller::dialogue_start(target)` 生成随机 `DialogueId` 并 push `NpcAction::Dialogue(target, Dialogue{id, kind: Start})`（`rtsim/src/data/actor.rs:165-177`）；`dialogue_question` 分配全局原子 tag 并附带 `Vec<(u16, Response)>`（`:212-231`）；`dialogue_statement_with_gift`/`dialogue_marker` 同理（`:235-263`）；`dialogue_end`（`:180-186`）。
- 动作侧 `do_dialogue`（`rtsim/src/rule/npc_ai/util.rs:25-59`）：开始对话 → 执行 `f(session)` → 收到 `DialogueKind::End` 停止；10 分钟兜底超时（`timeout(600.0)`）；结束时 `do_idle` + `dialogue_end`；被取消时也 `dialogue_end`；全程 `with_important_priority()`。
- 发问/回应：`DialogueSession::ask_question(question, [(response, action), ...])`（`util.rs:66-129`）：把响应编号 0..n 作为 `response_id`，等 `NpcInput::Dialogue` 中同 `id`、同 `tag`、且 `(response_id, response)` 在白名单内的回应；`ask_yes_no_question` 是两选项特例；回应后等 0.5 秒“思考”；`stop_if(timeout(60.0))` 兜底；然后执行对应分支动作。`say_statement_with_gift` 发 `Statement{given_item}`，等待 `Ack{tag}`（等 1.5 秒再听，`timeout(30)`，`util.rs:139-180`）。
- 服务端/客户端衔接：`server/src/sys/agent/behavior_tree/interaction.rs:73-110` 把玩家/实体间的对话事件写入 `agent.rtsim_outbox.push_back(NpcInput::Dialogue(...))` 或 `NpcInput::Interaction(actor_id)`；`server/src/sys/agent/behavior_tree/mod.rs:598-660` 的 `handle_rtsim_actions` 弹出 `agent.rtsim_controller.actions` 转成 `ControlEvent::Dialogue`/`ControlAction` 等。[推断] 这意味着玩家和已加载 NPC 的面对面对话走 ECS ↔ rtsim 往返（`outbox → inbox`），而两个离屏 NPC 的对话完全在 rtsim 内部以状态机推进、根本不需要实体。
- 任务（`rtsim/src/data/quest.rs`、`rtsim/src/rule/npc_ai/quest.rs`、`dialogue.rs:5-318`）：
  - `Quest { arbiter: ActorId, kind: QuestKind, timeout: Option<Time>, outcome: QuestOutcome{deposit: Option<(ItemResource, f32)>}, res: QuestRes(AtomicU8) }`（`quest.rs:120-149`）；`QuestKind::{Escort{escortee,escorter,to}, Slay{target,slayer}, Courier{instance}}`（`:323-337`）；`resolve(requester, res: bool)` 用 `AtomicU8::compare_exchange(0→2|1)` 保证**单调一次**、且只有 `arbiter` 可结算并拿回押金（`:228-245`）。
  - `Quests`：`id_counter: AtomicU64` 允许并行上下文 `register()` 领号，真正 `create()` 只能在该 tick 结束后由 `SimulateNpcs::on_tick` 消费 `controller.quests_to_create` 完成插入（`data/quest.rs:21-70`、`rule/simulate_npcs.rs:345-348`）；`related_quests: HashMap<ActorId, HashSet<QuestId>>` 是 skip 缓存，在 `prepare()` 重建（`:107-117`）。
  - 任务生成 `quest_request`（`quest.rs:171-457`）：护送任务要求 NPC 无 job、是商人、目标站点距离 1000–5000 且非当前站，用 `ChaChaRng::from_seed([(time/(15*60)) as u8; 32])` 保证同一 15 分钟窗口内报价稳定；奖励 `dist/5.0` 金币、时限 `1.0 + dist/80.0` 分钟；先 `create_deposit(ctx, Coin, reward, ask_yes_no_question(...))` 检查 NPC（或玩家）库存金币足够并预备扣款，接受后创建 `Quest::escort(...).with_deposit(...).with_timeout(...)`，并 `give_marker` 地图标记。击杀任务挑 2500m 内最近且未被其他任务关联的 `Role::Monster`，奖励 1000 金币、60 分钟时限。快递任务用 `roll_courier_quest`（`:832`），奖励由 `CourierQuestInstance::get_reward()` 按距离（上限 `MAX_COURIER_QUEST_DISTANCE=5000.0`）给出 150–1400 金币不等（`:563,587-616`），部分种类要求去 `Spot::GnarlingTotem` 附近取物品（`get_nearest_spot`，`:547-561`），时限 180 分钟。
  - 任务超时：`check_for_timeouts`（`:459-493`）在 `react_to_events` 中每轮检查，`ctx.time > timeout` 则 `resolve_take_deposit(quest_id, false)`，若自己是护送者则去找队员说 `npc-response-quest-timeout`。
  - 押金直接操作 ECS 库存：`create_deposit` 通过 `ctx.system_data.inventories.lock().unwrap().get_mut(npc_entity)` 查重并 `remove_item_amount`（`quest.rs:16-63`）；`finalize_courier_task` 在锁内先验全有再扣（`:122-155`）。这是 rtsim 直接改 ECS 的极少数路径，由 `ActorSystemData.inventories: Mutex<WriteStorage<Inventory>>` 与 `IdMaps::rtsim_entity` 支撑。
- 雇佣：`Job::Hired(hirer, expires)`；`pirate` 的 `NpcMsg::RequestHire` 流程如 2.3；`dialogue::hire`（`dialogue.rs:457-514`）让玩家可雇佣 `Adventurer` 职业 NPC，雇期、跟随、到期解雇都复用同一 `hired()` 动作。`socialize` 的 `Introverted` 人格跳过、`Personality::will_ambush`（agreeableness 与 conscientiousness 都低）等（`common/src/rtsim.rs:121-164`）。

### 2.7 站内与站间寻路（离屏）

- `path_in_site`（`rtsim/src/rule/npc_ai/movement.rs:3-73`）：在 `site.tiles` 的 tile 网格上 4 邻域 `Astar`，`ASTAR_ITERS=1000`；代价 `distance * terrain + building`：`Plaza/Road/Path/Bridge=1.0`、`Empty=3.0`、`Field=8.0`、`Hazard=50.0`、建筑 5.0；只有门 tile 可从道路进建筑（1.0），否则 10000.0，跨 plot 建筑 10000.0（软墙）。启发式为欧氏距离。
- `path_between_sites`（`:75-130`）：用 `world.civs().sites` 与 `track_between(a,b) → Track.cost` 作边权，在站点图上 `Astar::new(250, ...)` 找 `(Id<Track>, reversed)` 序列；若 `world.civs().sites.recreate_id` 找不到则返回 `Pending`（放弃）。
- `traverse_points`（`:334-410`）：在当前位置 `wpos_site` 判定是否在站点内：在则先找路走出站点出口（路径每个节点 `goto_2d(...,1.0,8.0)` 后 `goto_2d(site_exit, speed, 8.0)`），不在站内（路上）则 `goto_2d(next, speed, 8.0)`；`travel_to_site` 用 `tracks.get(track_id).path().nodes` 展开为每 chunk 中心再用 `sim.get_nearest_path` 精修到最近道路位置（`:426-480`）；无站点路径则 `travel_to_point` 直线按 `WAYPOINT=48.0` 切分（`:413-423`）作为兜底。到达目标 16m 内提前停止（`:476`）。
- `goto`/`goto_2d`/`goto_2d_flying`/`follow_actor`（`:180-332`）：`goto` 实际只设一个 waypoint（带地表高度 `get_surface_alt_approx`），距离 12m 内即切换；`follow_actor(actor, dist)` 按 `((dist-d)*0.2).clamp(0.25,1.0)` 调速；`goto_flying` 按 `step_dist` 分步并保持离地 `height_offset`。

### 2.8 `SimulateNpcs`：离屏位置的推进与兜底

`rtsim/src/rule/simulate_npcs.rs:87-360`：
1. **坐骑链接维护**（`:90-118`）：每 tick 遍历 `mounts.ids()`：若坐骑存在且活着，则把骑手 `wpos` 对齐坐骑 wpos；若骑手不存在/死则 `dismount`；若坐骑不存在/死则 `remove_mount`。`mount_activity: SecondaryMap<ActorId, NpcActivity>` 记录当前在骑乘 NPC 的 activity（`:108-110,141-145`），让乘客也“继承”坐骑的活动意图。
2. 对每个存活且 `ActorKind::Npc` 的 actor：
   - 清空非 Loaded 的 `controller.actions`（`retain(|_| matches!(mode, Loaded))`，`:133-135`）——离屏 NPC 的 Say/Attack 不执行（TODO: simulate important NPC actions like attacking，`:132`）。
   - 若 `Simulated` 且不在骑乘：按 activity 推进：
     - `Goto(target, speed_factor)`：`diff=target-wpos`, `dist2=|diff|²`; 若 `dist2>0.5²` 则 `offset = diff * min(1.0, body.max_speed_approx()*speed_factor*dt / sqrt(dist2))`；对 SailBoat/Galleon/Fish 校验目标 chunk `world.sim().get(chunk_pos)` 为 None 或 `river_kind.is_some()`（只能在水中）；DefaultAirship 在 Goto 下不接受（由 GotoFlying 处理）；通过校验才更新 `actor.wpos`，`actor.dir` 朝向目标（`:149-183`）。
     - `GotoFlying(target, speed_factor, height, dir, mode)`（`:185-289`）：DefaultAirship 的 xy 按速度步进；**z 直接设为** `FlightMode::FlyThrough`：`地表高度 + height.unwrap_or(flying_height())`；`FlightMode::Braking(_)`：`max(地表+height.unwrap_or(0), target.z)`。长注释解释：rtsim 离屏移动不碰地形，若不直接设 z 飞艇会贴地/穿山，加载瞬间会卡进地里；`dir` 可覆盖朝向。
     - `Gather/HuntAnimals/Dance/Cheer/Sit/Talk`：离屏下什么都不做（`:290-300`），意味着“采集/打猎”在离屏时没有产量（只有 `DepleteResources` 扣减与 `ReplenishResources` 恢复两个总量闭环）。
   - **贴地与边界钳制**（`:304-326`）：`wpos.xy()` clamp 到 `[0, world_size*RECT_SIZE]`；飞艇/AirBalloon z=`max(当前z, 地表高度)`，其余 `z = 地表高度 + body.flying_height()`。
   - `controller.new_home.take()`：从旧家乡 `population` 移除、加入新家乡、更新 `actor.home`（`:329-343`）。
   - `quests_to_create` 交给 `data.quests.create`（`:346-348`）；`npc.job = controller.job.clone()`（`:350`）。
3. 最后 `actor_inputs` 队列（当前为空 `Vec::new()`，`:120`）留给未来扩展。

### 2.9 `Architect`：死亡 → 配额 → 延迟重生

`rtsim/src/rule/architect.rs`：
- `TrackedPopulation`（`rtsim/src/data/architect.rs:21-47`）：20 类，含 `Adventurers/Merchants/Guards/Captains/OtherTownNpcs/PirateCaptains/Pirates/Cultists/GigasFrost/GigasFire/OtherMonsters/8 种 BirdLarge/Phoenix/Roc/Cockatrice/Other`。`from_body_and_role` 按 `(body, role)` 归类（`:49-88`），`Population` 是 `EnumMap<TrackedPopulation, u32>`（`:91-126`）。
- 目标人口 `wanted_population(world, index)`（`rtsim/src/generate/mod.rs:26-82`）：每个 Settlement 站点按 `town_pop = site.plots().len()` 给 `Guards=town_pop/4`、`Adventurers=town_pop/5`、`OtherTownNpcs=town_pop-guards-adv`、`Merchants=town_pop/6+1`；海盗 `PirateCaptains=海盗窝数量`、`Pirates=10×`；大型鸟 `bird_pop = world_area.div_ceil(2^16)`，每种 `bird_pop.div_ceil(8)`（默认 1024×1024 chunk 世界 ≈16 只/种×8 种）；`GigasFrost=1, GigasFire=1`；`OtherMonsters=(world_area/2^13).clamp(5,1000)`。总量约 `300–2000` 量级（[推断]，按默认地图与平均 plot 数估算，源码未打印固定值）。
- 初始化：`Migrate` 里 `population=Population::default()`，对现存所有 NPC 按 `from_body_and_role` 加一，再对 `architect.deaths` 里的死亡记录 `on_spawn`（`migrate.rs:190-201`）——即 `population` 同时统计“活着的+排队待重生的”。
- `on_death(actor, time_of_day)` 推 `Death{time, body, role, faction}` 到 `deaths: VecDeque`（`data/architect.rs:148-157`）；仅 `actor.npc().is_some()` 才记（`architect.rs:45-53`），玩家不参与。
- `architect_tick`（`architect.rs:55-252`）：`tick % 32 != 0` 直接返回；`count_to_spawn = rng.random_range(1..20)`；先遍历 `(pop, current).zip(wanted).filter(current<wanted)` 补差：为每个缺口构造对应 `(Body, Role)` 和 `Personality`（Guard/Merchant/Captain 用 `random_good`，Cultist/Pirate 用 `random_evil`，其余 `random`，`:265-287`），造一条 `Death{time: tod - MIN_SPAWN_DELAY}` 的“假死亡”记录，`population.on_spawn` 加一、`deaths.push_front`，并把 `count += 缺口`（**注意**：无上限 `count_to_spawn` 可被巨大缺口拉高，下面 `while count>0 && pop_front` 会受 `deaths` 队列长度限制，[推断] 只会在启动或大灾变后发生一次）。
- 取出死亡记录处理（`:226-247`）：若 `population.of_death(death) > wanted.of_death(death)` 则直接 `on_death(&death)`（已有富余，不重生）；若 `death.time.0 + MIN_SPAWN_DELAY > tod.0`（`MIN_SPAWN_DELAY = 86400s` 游戏时间即 1 天，`:29`）则 `push_front` 放回并 `break`（FIFO 延迟队列）；否则 `spawn_npc(...)` 成功则 `count_to_spawn -= 1`，失败则放 `failed_spawn`，循环后逆序 `push_front` 保留。
- `spawn_npc`（`:421-615`）：
  1. `randomize_body`：Humanoid 随机物种/体型，其他保持原 body（`:254-263`）。
  2. 若死亡记录带 `faction` 且该阵营仍在：优先在同阵营的**未加载**（`!site.is_loaded()`）站点中随机选一个，直接在该站 `wpos` 生成带 home+faction 的 NPC（`:425-449`）。
  3. 否则按 Role：
     - `Civilised(prof)` → `spawn_profession`：Pirate(true) 紧不重复地在 `PirateHideout` plot 生成船长，其余在 `is_house()` 的 plot 生成；生成点取 `site.tile_center_wpos(plot.root_tile())` 并设 home/faction（`:329-419`）。
     - `Wild`（大型鸟）→ 按 `Body::BirdLarge` 物种挑固定 `SiteKind`（Phoenix→DwarvenMine、Cockatrice→Myrmidon、Roc→Haniwa、FlameWyvern→Terracotta、CloudWyvern→Sahagin、FrostWyvern→Adlet、SeaWyvern→ChapelSite、WealdWyvern→GiantTree），在匹配 site 的未加载站点中随机生成（`:462-516`）。
     - `Monster` → 随机抽 chunk 最多 `RESPAWN_ATTEMPTS=30` 次，按物种的 chunk 过滤器（Tursus/Gigasfrost/Wendigo 寒冷非水；Gigasfire 沙漠非水；Mountaintroll `alt>500`；Swamptroll `humidity>jungle_hum`；其余仅非水；鱼/甲壳类要求水下；龙/鸟不限制）找合适 chunk 并在地表生成（`:517-577`）。
  4. 兜底：若上述失败且 `death.time + 5×MIN_SPAWN_DELAY < tod`（5 天），则 `spawn_anywhere`（随机非水下 chunk 最多 30 次）或退回 `spawn_profession`（`:586-614`）；`spawn_anywhere` 注释 TODO 承认拿不到 `ChunkStates`，可能在已加载 chunk 里凭空刷出 NPC（`:304-305,560-561`）。

### 2.10 `NpcAi`、`SyncNpcs`、`CleanUp`、`ReplenishResources` 的边界行为

- `SyncNpcs`（`sync_npcs.rs`）：`on_setup` 建 `actor_grid = Grid::new(world.sim().get_size())`、把 actor 加入 home site `.population`、对每个 site 生成 `nearby_sites_by_size`——“只保留 plot 数比当前站更多、且按距离排序后 plot 数严格递增的站点”（“Stalin sort”，`:38-61`）。`on_tick` 每 tick 对所有 actor：更新 `current_site`（从 `sim.get(chunk).sites` 里第一个映射到 rtsim 的 site，`:97-106`）；家乡站点共享报告；`actor_grid` 增量更新（只有 `presence.is_some()` 的 actor 才进网格，`:127-146`，所以死亡 NPC 的 `actor.current_site` 仍更新但不再被 `nearby` 看到）；角色 `last_present_at + 1 < data.tick` 则 `presence=None`（玩家下线判定，`:152-157`）。
- `CleanUp`（`cleanup.rs`）：每 tick：按 `(seed+tick)%30` 衰减 NPC 情绪（`dt * 30`，`:26-31`）；**每 tick 删除** `presence.is_present_and_dead()` 且非 character 的 NPC（并清出 home population，`:36-45`）；按 30/100 错峰清理站点人口、NPC 的 sentiments/reports、阵营、站点报告、以及全局 `Reports::cleanup`（`:48-75`）。[推断] “每 tick 遍历全表 retain 删除死亡 NPC”在数万 NPC 时是 O(N) 扫描，可接受但 UNDONE 注释承认未做渐进。
- `ReplenishResources`（`replenish_resources.rs`）：每 tick 取 `group_count = chunks.len()/8192 + 1` 组中的第 `tick % group_count` 组，对每个 chunk 的每种 `TerrainResource` 加 `world_size*dt/(3600*8192)` 并 clamp 到 1.0（`:20-40`）。目标：1 小时游戏时间全图回满。推导（[归纳]）：每 tick 选中 chunk 的增量 `amount = world_size*dt/(REPLENISH_TIME*REPLENISH_PER_TICK)`；每个 chunk 每 `group_count ≈ world_size/REPLENISH_PER_TICK` tick 被选中一次，故单 chunk 的每 tick 等效速率恰为 `amount * REPLENISH_PER_TICK/world_size = dt/REPLENISH_TIME`，即累计 `REPLENISH_TIME=3600` 秒游戏时间补回 1.0。默认 1024×1024 chunk 时 `group_count=129`，每轮每 chunk 补约 0.00119。源码注释自承“Take 1 hour to replenish resources entirely. Makes farming unviable, but probably still poorly balanced.”，`replenish_resources.rs:5-6`。
- `report.rs`（前面已述）。
- `deplete_resources.rs`（`server/src/rtsim/rule/deplete_resources.rs:9-49`）：仅对 `ChunkStates` 中已加载的 chunk（`Some(Some(chunk_state))`）；对每个 `BlockDiff`：`get_resource_damage(block)` = `1.0 - (Damage / required_mine_damage)`（无 Damage attr 时为 1.0）；`old` 有资源时 `res = (res*max_res - dmg)/max_res`，`new` 有资源时 `res = (res*max_res + dmg)/max_res`，clamp 0..1。这是“玩家挖一块矿 → 该 chunk 该资源丰度按 1/max_res 比例下降、放回方块则加回”的近似守恒，`max_res` 来自区块生成时 `ChunkSupplement.rtsim_max_resources`（`world/src/lib.rs:578-611`）。`hook_block_update` 仅在 `old.get_rtsim_resource() != new.get_rtsim_resource()` 时被调用（`server/src/lib.rs:858-870`），所以普通挖土不会触发，只有破坏/放置 rtsim 资源方块才会。

---

## 3. rtsim ↔ 服务器/ECS 的衔接：加载、卸载与归属

### 3.1 两个方向的职责边界

| 域 | 存储 | 模拟范围 | 主要代码 |
|---|---|---|---|
| **离屏域 rtsim** | `rtsim::Data`（独立持久文件 `data.dat`） | 全图所有 `Actor`：位置直线推进、日程/职业/任务/情绪/流言、补员 | `rtsim/` crate |
| **在场域 ECS** | `specs::World`（服务器内存） | 已加载 chunk 内的 ECS 实体：体素物理、3D 寻路、战斗、HP、背包、交易、驾驶 | `server/src/sys/`、`common/systems/`、`server/agent/` |

两侧通过 4 类通道交互（[归纳]，每条都有锚点）：
1. **身份映射**：ECS 实体挂 `common::rtsim::ActorId` 组件（`VecStorage`，`common/src/rtsim.rs:30-42`、`common/src/event.rs:131-134`；服务器注册组件 `server/src/lib.rs:477`），并登记到 `IdMaps.rtsim_to_ecs: HashMap<rtsim::ActorId, Entity>`（`common/src/uid.rs:46-73,151-153`；`entity_creation.rs:190-196`）。反查 `rtsim_entity(actor_id)` 在 `handle_rtsim_actions`、任务押金等使用。
2. **控制指令 rtsim → ECS**：`RtSimController { activity: Option<NpcActivity>, actions: VecDeque<NpcAction>, personality, heading_to, look_dir }`（`common/src/rtsim.rs:215-223`）。`rtsim::tick::Sys` 每次把 `npc.controller` 的 `personality/look_dir/activity/actions` 拷进 Loaded 实体的 `agent.rtsim_controller`（`server/src/rtsim/tick.rs:699-714`）。
3. **反馈 ECS → rtsim**：`Agent.rtsim_outbox: Option<VecDeque<NpcInput>>`（`common/src/comp/agent.rs:653-654`）在下一轮 `rtsim::tick::Sys` 被 append 到 `npc.inbox`（`tick.rs:711-713`）；另有服务器事件触发的 `hook_*`（死亡/受伤/被救/偷窃/上载具/方块变更/卸载）。
4. **位置/状态回写**：`rtsim::tick::Sys` 遍历 `(&entities, &positions, &bodies, &rtsim_actors, (&mut agents).maybe()).join()`，对每个实体 `actor.wpos = pos.0; actor.body = *body;`；对玩家 `character_mut()` 记 `last_present_at = Some(data.tick)` 并确保 `presence` 存在（`tick.rs:673-696`）。

### 3.2 `server/src/rtsim/tick.rs::Sys` 一次运行的完整顺序

`Sys` 元数据：`NAME="rtsim::tick"`、`ORIGIN=Origin::Server`、`PHASE=Phase::Create`；依赖 `common_systems::phys::Sys`（`server/src/rtsim/mod.rs:381-383`）。`SystemData` 共 23 项（`tick.rs:447-472`），包括 `Read<DeltaTime/Time/TimeOfDay>`、`EventBus<CreateShipEvent/CreateNpcEvent/DeleteEvent>`、`WriteExpect<RtSim>`、`ReadExpect<Arc<world::World>/IndexOwned/SlowJobPool/Calendar/IdMaps/ServerConstants/WeatherGrid/AbilityMap/MaterialStatManifest>`、`ReadStorage<Pos/ActorId/Body>`、`WriteStorage<Agent/Inventory>`、`WriteExpect<RtsimGizmos>`。

`server/src/rtsim/tick.rs:478-725` 的 `run` 逻辑：
1. 写 `data.time_of_day = *time_of_day`（`:512-518`）。
2. 构造 `ActorSystemData { positions: positions.clone(), id_maps, server_constants, weather_grid, inventories: Mutex::new(inventories), rtsim_gizmos, ability_map, msm }` 调 `rtsim.state.tick(&mut asd, &world, index, *time_of_day, *time, dt.0)`（`:520-537`）→ 触发 `OnTick` 全部规则。
3. 若 `last_saved` 为空或超过 60 秒则 `rtsim.save(false)`（`:540-547`）。
4. **提升（Load）**：
   - 先遍历 `data.actors.mounts.iter_mounts()`：若坐骑 `mode==Simulated` 且其 chunk 在 `ChunkStates` 中为 `Some(LoadedChunkState)`，则 `mode=Loaded`，再找 steering 的骑手（`get_steerer_link`）若也是 Simulated 则一并 `Loaded` 并生成 `NpcBuilder`（`with_rtsim(actor_id)`、`agent.rtsim_outbox=Some(Default::default())`），`create_event(mount, mount_actor, steerer)` 发 `CreateShipEvent`（若 `Body::Ship`）或 `CreateNpcEvent`（带 `with_rider(steerer)`）（`:594-651`）。若骑手已 Loaded 而坐骑未 Loaded 会 `error!("Npc is loaded but vehicle is unloaded")`（`:636-639`）。
   - 再遍历全部 actor：`mode==Simulated`、chunk 已加载、且不是任何坐骑的乘客（`get_mount_link(actor_id).is_none()`）→ `mode=Loaded`；若 `actor.character().is_none()`（即非玩家）则 `create_event(actor_id, actor, None)`（`:653-670`）。玩家永远不会被“生成”，因为 `character().is_some()`（`:665-668`）。
   - `create_event` 闭包（`:552-592`）：`Body::Ship(body)` → `CreateShipEvent { pos: Pos(actor.wpos), ori, ship: body, rtsim_actor: Some(id), driver: steering }`；否则 `get_actor_entity_info(actor, &data.sites, index, Some(&calendar_data))` 构造 `EntityInfo`（按 `profession()` 映射 `humanoid_config` 资产与 `BodyBuilder::Exact(actor.body)`，用 `actor.rng(Actor::PERM_ENTITY_CONFIG)` 做 RNG，按职业挂 `Alignment::Npc/Enemy`、`with_economy(economy.as_ref())`（由 `actor.home → sites.get → world_site → index.sites.get(site).trade_information(site)` 取商家初始库存）、`with_lazy_loadout(profession_extra_loadout)`、`with_alias(actor.get_name())`、`with_agent_mark(profession_agent_mark)`），再走 `SpawnEntityData::from_entity_info(...).into_npc_data_inner().to_npc_builder()`，设置 `agent.rtsim_outbox=Some(Default::default())`、`health.set_fraction(presence.health_fraction)`，发 `CreateNpcEvent` 带 `.with_rtsim(actor_id).with_rider(steering)`（`:361-443, 571-590`）。无职业的非人形按 `Body::BirdLarge/BipedLarge` 枚举映射到 `common.entity.wild.aggressive.*` 资产，其他物种 `unimplemented!`（`:393-437`）。
5. **同步（已在场实体）**（`:673-724`）：对每个带 `ActorId` 的 ECS 实体回写 wpos/body、更新玩家 `last_present_at`/`presence`；`Loaded`：把 `npc.controller` 的 personality/look_dir/activity/actions 写入 `agent.rtsim_controller`，把 `agent.rtsim_outbox` 追加进 `npc.inbox`；`Simulated` 且非玩家：`delete_emitter.emit(DeleteEvent(entity))`（兜底删除“本不该还活着的实体”，例如区块已卸载但实体仍在）。

### 3.3 区块加载/卸载四个钩子的调用时机

- **`hook_load_chunk(key, max_res, world)`**（`server/src/rtsim/mod.rs:190-215`）：由服务器 `sys::terrain::Sys` 在把新生成的 chunk 插入 `TerrainGrid` 时调用（`server/src/sys/terrain.rs:168-175`：仅当 `terrain.insert` 返回 `None` 即真新 chunk 才调）。作用：`ChunkStates.0[key] = Some(LoadedChunkState{max_res})`（`max_res` 来自 `ChunkSupplement.rtsim_max_resources`）；并遍历 `chunk.sites` 增加对应 rtsim `Site.count_loaded_chunks += 1`。
- **`hook_unload_chunk(key, world)`**（`server/src/rtsim/mod.rs:217-237`）：由 `Server::tick` 在 `state.apply_terrain_changes` 之后读取 `terrain_changes().removed_chunks` 逐个调用（`server/src/lib.rs:928-936`）。作用：`ChunkStates[key]=None`；`count_loaded_chunks = saturating_sub(1)`。
- **`hook_rtsim_entity_unload(actor_id)`**（`server/src/rtsim/mod.rs:246-255`）：在 `Server::tick` 计算 `to_delete`（位置所在 chunk 已卸载且无 Anchor 庇护的非玩家实体，`server/src/lib.rs:979-1024`）后、实际删实体前调用，把 `actor.mode` 设回 `Simulated`（若已是 Simulated 会 `error!("Unloaded already unloaded entity")`，`:250-252`）。随后同一 tick 末尾或下一 tick 的 `rtsim::tick::Sys` 会因 `Simulated` 发 `DeleteEvent` 兜底。
- **`hook_block_update(changes)`**（`server/src/rtsim/mod.rs:241-244`）：由 `Server::tick` 传给 `State::tick` 的 `on_block_update` 回调在 `apply_terrain_changes` 末尾调用（`server/src/lib.rs:858-870, 906`），仅当有资源的 `BlockDiff` 才发给 rtsim `OnBlockChange`。
- 另有 `hook_character_mount_volume`（`mounting.rs:146-162`）、`hook_pickup_owned_sprite`（`inventory_manip.rs:361-369`）、`hook_rtsim_actor_hp_change`（`entity_manipulation.rs:277-292`）、`hook_rtsim_actor_helped`（`:380-388`）、`hook_rtsim_actor_death`（`:1362-1386`，带 `should_delete` 门槛：若删除被防御性跳过则不触发死亡 hook，避免 rtsim 重生出“两个同 ActorId 实体”，注释 `entity_manipulation.rs:1363-1367`）。

### 3.4 `ChunkStates` 与 `LoadedChunkState`；为什么需要 `count_loaded_chunks`

`pub struct ChunkStates(pub Grid<Option<LoadedChunkState>>)` + `LoadedChunkState { max_res: EnumMap<TerrainResource, usize> }`（`server/src/rtsim/mod.rs:374-379`）。初始化 `Grid::populate_from(world.sim().get_size().as_(), |_| None)`（`server/src/rtsim/mod.rs:125-128`）。用途三处：
1. `rtsim::tick::Sys` 的 Load 判定（见 3.2）和 `DepleteResources` 的“是否已加载”判断（`deplete_resources.rs:14`）。
2. `Site.is_loaded()`（`count_loaded_chunks>0`）让 `Architect` 避开玩家正看着的站点重生（`architect.rs:345,432,495`；“避免在玩家眼前凭空刷人”）。
3. 注释提到的未来用途：`Architect::spawn_anywhere` 目前拿不到 `ChunkStates`，TODO 希望借此避免在已加载 chunk 重生（`architect.rs:304-305,560-561`）。

### 3.5 玩家角色（Character）在 rtsim 中的生命周期

- 登录/选角：`server/src/state_ext.rs:845-873` 在 `PresenceKind::Character(char_id)` 时查 `data.actors` 里 `character().id == char_id` 的 Actor，找不到就 `create_actor(Actor::new_character(char_id, !(char_id.0 as u32), player_pos, Body::default(), SimulationMode::Loaded))`（注释：默认 Body 只是临时占位，很快被 `rtsim::tick::Sys` 的同步回写覆盖；seed 用 `!(char_id.0 as u32)` 是一个 TODO 的“烂种子”），并挂 ECS 组件 + `IdMaps.add_rtsim`。
- 离屏/下线：`SyncNpcs::on_tick` 用 `last_present_at + 1 < data.tick` 判定下线并 `presence=None`（`sync_npcs.rs:152-157`）；下线后的玩家 `Actor` 仍留在 `actors` 表里（`CleanUp` 不删 `character().is_some()`，`cleanup.rs:36`），可被其他 NPC 的 `known_reports`/`sentiments` 引用，也可被 `Report`/`Quest` 指向（如外卖/护送委托人）。
- 永不溶解：`rtsim::tick::Sys` 对 `Simulated` 的删除兜底判断 `actor.character().is_none()`（`tick.rs:718`），注释“Never try to 'dissolve' players back into the rtsim matrix”。
- 位置更新：玩家 ECS `Pos` 经 `tick.rs:673-696` 回写到 `actor.wpos`，所以 `villager`/`pirate` 的 `actor_exists`/距离判断对玩家有效。

### 3.6 端到端调用链 ①：玩家杀死一个离屏 NPC（或加载区内的 rtsim NPC）

[已加载 NPC] 玩家攻击 → `server/src/events/entity_manipulation.rs:1362-1386` 在实体死亡且 `should_delete` 时调 `data.rtsim.hook_rtsim_actor_death(&world, index, actor, wpos, killer)` → `server/src/rtsim/mod.rs:279-297` `state.emit(OnDeath{...})` → 同步按注册顺序跑：
- `Architect::on_death`：`data.architect.on_death(actor, data.time_of_day)` 推 `Death` 到 `deaths: VecDeque`（`rtsim/src/rule/architect.rs:45-53`）。
- `ReportEvents::on_death`：`data.actors.nearby(None, wpos, 32.0)` 的每个 NPC `inbox.push_back(NpcInput::Report(id))`，`Report` 写入 `data.reports`（`rtsim/src/rule/report.rs:19-46`）。
- `SyncNpcs::on_death`：`presence.health_fraction = 0.0`（`rtsim/src/rule/sync_npcs.rs:82-91`）。
随后本 tick 或下一 tick：`CleanUp`（`cleanup.rs:36-45`）在 `is_present_and_dead() && character().is_none()` 时从 `data.actors` 移除该 NPC（并清出 `home.population`）；`rtsim::tick::Sys` 的同步循环对 `Loaded` 实体不删（ECS 实体由 `DeleteEvent` 删，见 entity_manipulation 输出）；如果该实体仍在 ECS 中且未删，它已无 actor；`SyncNpcs` 的 `actor_grid` 因为 `presence.is_some()` 为否在下一次移动/清理时从网格移除（`sync_npcs.rs:127-146`：只有设过 `chunk_pos` 且 `presence.is_none()` 时会把 `None` 赋给 `chunk_pos` 并 `swap_remove`）。约 1 天内（`MIN_SPAWN_DELAY=86400` 游戏秒），每 32 tick 的 `architect_tick` 在 `tod - death.time > 1 天` 时调用 `spawn_npc`，在同 faction 的未加载站点或有房屋的 plot 上生成新的 `Actor`（`rtsim/src/rule/architect.rs:226-247,421-615`）。新 Actor 若生成在未加载 chunk 就是 `Simulated`；若生成在某个已加载 chunk 则下一次 `rtsim::tick::Sys` 的 Load 循环会提升为 ECS 实体。

### 3.7 端到端调用链 ②：玩家挖一个带 `TerrainResource` 的方块

`Server::tick` → `state.tick(dt, false, metrics, server_constants, on_block_update)` → 某系统（如玩家交互/物品使用）写入 `BlockChange` → tick 末尾 `self.state.apply_terrain_changes(on_block_update)`（`server/src/lib.rs:906`）→ `apply_terrain_changes_internal` 对每个修改点构造 `BlockDiff{wpos, old, new}` 收集到 `updated_blocks` 并调 `block_update(&self.ecs, updated_blocks)`（`common/state/src/state.rs:708-757,843`）→ `on_block_update` 检查 `any(|c| c.old.get_rtsim_resource() != c.new.get_rtsim_resource())` 后调 `rtsim.hook_block_update(&world, index, changes)`（`server/src/lib.rs:858-870`）→ `state.emit(OnBlockChange{changes})` → `DepleteResources` 规则用 `ChunkStates` 的 `max_res` 和 `Block::get_attr::<sprite::Damage>()/required_mine_damage()` 计算 `res` 增量写 `data.nature.chunks[key].res[res]`（`server/src/rtsim/rule/deplete_resources.rs:9-49`）。该因子的两个消费者：
- 区块下次重新生成时 `ChunkGenerator::generate_chunk` 先 `rtsim.get_chunk_resources(key)`（`server/src/chunk_generator.rs:64-68` → `server/src/rtsim/mod.rs:343-350`）传给 `World::generate_chunk(..., rtsim_resources, ...)`，对每个候选资源方块 `dynamic_rng.random_bool(rtsim_resources[res].clamp(0,1))` 决定是否保留，同时累加 `supplement.rtsim_max_resources[res]`（`world/src/lib.rs:578-611`）。
- `ReplenishResources` 每 tick 分片恢复 `res`（`replenish_resources.rs:20-40`）。
[推断] 因此“采空一片矿区”的可观察效果是：离开区块再回来，矿石/植物按剩余比例随机缺失；等待游戏内 1 小时可缓慢恢复；在区块仍加载时方块被挖是即时变化（但 `res` 只在下次生成时体现）。

---

## 4. economy：站点经济模型、交易算法与缺陷

> 入口：`world/src/sim2.rs:4-7` 仅调用 `simulate_economy(index)`；`simulate_economy` 在 `World::generate` 第 3 段被调用（`world/src/lib.rs:155-156`）。运行期服务器**不会**再调用 `Economy::tick`——全仓搜索 `Economy::tick` 仅见 `world/src/site/economy/context.rs:211`。这是理解经济的关键事实：**economy 是一个 worldgen 阶段的离线历史模拟器**；运行期它的状态作为“世界初始设定”（初始价格、初始库存、人口、`Labor` 比例）被冻结保存于 `Index.sites[site].economy`，并通过 `get_available_stock()`（`world/src/site/economy/mod.rs:167-172`）、`get_site_prices()`（`:323-346`）、`Index::get_site_prices`（`world/src/index.rs:91-97`）供商人 loadout 与玩家交易 UI 使用（`server/src/rtsim/tick.rs:370-392`、`server/src/events/trade.rs:35-51`、`server/src/events/invite.rs:334-340`）。

### 4.1 数据结构与数据驱动

- `Good`（`common/src/trade.rs:327-344`）：`Territory(BiomeKind) | Flour | Meat | Terrain(BiomeKind) | Transportation | Food | Wood | Stone | Tools | Armor | Ingredients | Potions | Coin | RoadSecurity | Recipe`。
- `GoodIndex::VALUES` 固定 24 项（`world/src/site/economy/map_types.rs:23-54`）：Territory(Grassland/Forest/Lake/Ocean/Mountain)、RoadSecurity、Ingredients；产成品 Flour/Meat/Wood/Stone/Food/Tools/Armor/Potions/Transportation/Recipe；Coin；非受控资源 Terrain(Lake/Mountain/Grassland/Forest/Desert/Ocean)。`GoodMap<V>` 是 `[V; 24]` 定长数组，`Index<GoodIndex>` 零开销（`:69-120`）。
- `Labor`：`common.professions` RON 表加载 `RawProfession { name, orders: Vec<(Good,f32)>, products: Vec<(Good,f32)> }`（`:162-167,285-317`）；`LABOR: Vec<Profession>` 为 `lazy_static`；名为 `"_"` 的条目是 `DUMMY_LABOR`，不参与职业列表，其 `orders` 代表“每人消耗”（`orders_everyone()`，`:306-351`）。`LaborMap<V>` 是 `Vec<V>` 长度 `*LABOR_COUNT`（`:191-202`）。仓库中未直接找到 `common.professions` 资产文件内容，[推断] 其单位是“每个工人/每 tick 的投入与产出”，因为 `tick` 里需求量按 `orders * workers`、产出按 `products * workers` 计算。
- `Economy` 字段（`world/src/site/economy/mod.rs:68-112`）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `pop` | f32（初始 32.0） | 站点人口（非整数） |
| `population_limited_by` | GoodIndex | 最近一次限制人口增长的 good（食物=FOOD_INDEX 或 default） |
| `stocks` | `GoodMap<f32>` | 当前库存；初始 Coin=`STARTING_COIN=1000.0`，其余 100.0 |
| `surplus` / `marginal_surplus` | `GoodMap<f32>` | `supply + stocks - demand` / `supply - demand`（`:851-852`） |
| `unconsumed_stock` | `GoodMap<f32>` | `stocks - next_demand`（`:1159-1168`），供贸易与商人抽样 |
| `values` | `GoodMap<Option<f32>>` | 价值/价格（4=starved,2=balanced,0.1=extra,None=way too much，`:82-85`）；初始 Coin=2.0 |
| `last_exports` / `active_exports` | `GoodMap<f32>` | 上轮净出口 / 本轮进行中的出口（未确认） |
| `labor_values` | `GoodMap<Option<f32>>` | 每单位商品的劳动+材料成本（劳动价值论） |
| `material_costs` | `GoodMap<f32>` | 每单位材料成本 |
| `labors` | `LaborMap<f32>` | 各职业人口占比，初始 0.01（合计约 1.0） |
| `yields` / `productivity` / `limited_by` | `LaborMap<...>` | 每工人产量 / 上轮产能利用率 0..1 / 制约原料 |
| `natural_resources` | `NaturalResources{per_area: Vec<AreaResources>, chunks_per_resource, average_yield_per_chunk}` | 按 `distance_squared>>16` 分箱（≤64）累计资源；`add_chunk` 按群系/树密度/湿度/海拔给 8 种 Biome Good 加权（`:280-312`），`cache_economy` 汇总（`:213-232`） |
| `neighbors` | `Vec<NeighborInformation{id, last_values, last_supplies}>` | 相邻站点上次报价与可供量 |
| `orders` / `deliveries` | `DHashMap<Id<Site>, Vec<TradeOrder>>` / `Vec<TradeDelivery>` | 每供应方的待处理订单 / 发往本站的到货 |

`TradeOrder { customer: Id<Site>, amount: GoodMap<f32> }`（正=买入/客户要、负=卖出/客户给），`TradeDelivery { supplier, amount, prices, supply }`（`:32-50`）；`TradeInformation { orders: DHashMap<Id<Site>, Vec<TradeOrder>>, deliveries: DHashMap<Id<Site>, Vec<TradeDelivery>> }` 挂在 `Index.trade` 上充当全局“贸易中转站”（`:46-50`、`world/src/index.rs:17-26`）。

### 4.2 单站 `Economy::tick(site_id, dt)` 的 12 步

`world/src/site/economy/mod.rs:767-1169`（文档注释说明是 Lange-Lerner 式“社会主义计算”近似模型）：

1. `collect_deliveries()`（`:723-765`）：把 `deliveries` 入账 `stocks`，与邻居交换 `last_values/last_supplies`，结算 `last_exports`。
2. 由 `get_orders()`（每职业投入表）与 `get_orders_everyone()` 计算 `demand[g]`：`Σ_labor orders[l][g] * labors[l] * pop + Σ_all orders_everyone[g] * pop`（`:807-816`）；`INTER_SITE_TRADE` 时 `demand[Coin] += STARTING_COIN`（使花费金币提高其“价值”，`:817-819`）。
3. 由 `get_production()` 计算 `supply`：`stocks + Σ_labor yields[l] * labors[l] * pop`（`:828-839`）；`get_production` 里带**规模效应**：`scale = (1 + labor_ratio) * min(3.0, 1 + total_workers/100)`（`:252-270`）。
4. `surplus[g] = supply[g] + stocks[g] - demand[g]`、`marginal_surplus[g] = supply[g] - demand[g]`（`:851-852`）。[注：`supply` 已含 `stocks`，所以 `surplus` 实际是 `stocks + stocks + production - demand`，与第 1 步注释“Surplus stock compared to demand orders”有偏差——[推断] 这是源码的真实写法而非笔误（因为 `values` 更新用 `1 - surplus/demand` 需要包含两倍库存的稳定化），但对自研项目若照搬要注意这个公式是“库存+供给+库存-需求”。]
5. `plan_trade_for_site(&site_id, transportation_capacity=stocks[Transportation], &mut potential_trade)`（`:352-573,860-863`）生成 `trade: GoodMap<f32>` 与写入 `self.orders[neighbor]`；`active_exports = -trade`（`:863`）。`trade` 中正数加到 `supply`、负数加到 `demand`（`:866-876`）。
6. **价值更新**（`:886-910`）：`old_surplus = if Coin { stocks[Coin]-demand[Coin] } else { surplus[g] }`；`val = 2^(1 - old_surplus/demand[g])`；`smooth=0.8` 做 EMA：`values[g] = Some(0.8*old + 0.2*val)`，若 `val` 不在 `(0.001, 1000)` 则 `None`。
7. **劳动力再配置**（`:912-954`）：`labor_ratios[l] = values[output_good].unwrap_or(0) * productivity[l]`；商户职业取 `all_trade_goods ∪ {output_good}` 中最大绝对值；`labor_ratio_sum = Σ.max(0.01)`；`labors[l] = 0.8*labors[l] + 0.2 * (labor_ratios[l].max(labor_ratio_sum/1000.0) / labor_ratio_sum)`——**每职业保底 1/1000 份额**（文档解释让经济能在新商品出现时快速转向）。
8. **生产**（`:956-1095`）：对 `direct_use_goods()`（不可储存商品，`decay_rate` 对应的 `!storable`，`world/src/site/economy/cache.rs:52-86`）先把 `stocks[g]=0`；对每个职业 `l`：`(labor_productivity, limited_by) = min over input goods of (stocks_before[g]/demand[g]).min(1.0)`（缺料限制，`:980-999`）；按 `labor_productivity` 扣减投入库存 `stocks[g] -= used`（direct_use 不扣）、累加 `total_materials_cost += used * labor_values[g]`；商户职业处理贸易：`trade<0` 的商品从 `stocks` 扣除（若不够则按比例缩放 `orders` 中该商品的量并 `debug!("NEG STOCK")`，`:1023-1053`），`trade>0` 记入 `produced_goods`；然后 `yields[l] = labor_productivity * rate`、`stocks[stock] += labor_productivity * rate * workers`；`wages=1.0`，`total_labor_cost = workers * wages`，按产出比例做 `cost_weight` 分摊 `material_costs` 与 `total_labor_values`（`:1070-1094`）。
9. 全员消耗：`stocks[g] -= min(needed, available)`（`:1097-1103`）；`labor_values = total_labor_values / total_outputs`（若产量 >0.01，否则 None，`:1106-1113`）。
10. 库存衰减：`stocks[g] *= 1.0 - decay_rate(g)`（`:1116-1119`）；`replenish(dt)`：`stocks[g] = max(stocks[g], average_yield_per_chunk[g] * chunks)`（自然再生保底，`:272-278,1121-1122`）。
11. 人口（`:1124-1141`）：`NATURAL_BIRTH_RATE=0.05`、`DEATH_RATE=0.005`；仅当 `surplus[FOOD_INDEX] > 0.0` 时 `birth_rate=0.05` 否则 0；`pop += dt/DAYS_PER_YEAR * pop * (birth_rate - DEATH_RATE)`（`DAYS_PER_YEAR=12*DAYS_PER_MONTH=360`，`:28-29`）。
12. 计算 `unconsumed_stock = stocks - next_demand`（`:1146-1168`）。

### 4.3 跨站贸易三步

- **规划** `plan_trade_for_site`（`:352-573`）：`missing_goods = surplus<0 且非 Transportation` 按价值降序；`extra_goods = surplus>0` 加 `Coin=stocks[Coin]`；对每个邻居按 `last_values/last_supplies` 计算“用余货支付的价格比”排序；对每个缺口商品按邻居报价升序买 `buy_target = min(amount, supply)`，运输消耗 `transportation_effort(g)`（来自 `common.economy.trading_goods` RON，`world/src/site/economy/cache.rs:42-93`，缺省 1.0）：`collect = buy_target*effort`，若超 `collect_capacity` 则按余量缩减并记入 `potential_trade`；支付环节从 `good_payment[neighbor]`（按 `last_val/self.values` 比值排序的余货）逐个用 `amount2 = min(extra, balance/price2)` 抵扣，运输回程 `dispatch = amount2*effort2` 受 `dispatch_capacity` 约束；`balance -= amount2*price2`、`extra_goods[g2] -= amount2`、`neighbor_orders[g2] -= amount2`；未付清的 `balance/price` 从 `buy_target` 扣回；`amount -= buy_target`。生成 `TradeOrder{customer: site_id, amount: neighbor_orders}` 存到 `self.orders[neighbor]`（`o.len() < 100` 防溢出，`:546`）。最后 `result[Transportation] = -(transportation_capacity - min(collect,dispatch) + max(missing_collect,missing_dispatch))`。
- **撮合** `trade_at_site(site_id, orders, deliveries)`（`:576-720`）：先算本站 `next_demand` 与 `order_stock_ratio[g] = total_orders[g] / (stocks[g]-next_demand[g])`（仅 `stocks>demand` 的商品有值，`Some`，`:600-614`）；`prices[g] = values[g].unwrap_or(0).max(MINIMUM_PRICE=0.1)`；对每个 `TradeOrder`：把正数（客户要买的商品）按本站价格**升序**“先卖低价值品”，把负数（客户拿来换的商品）按价格**降序**“先买高价值品”；`allocated_amount = amount / max(order_stock_ratio[g], 1.0)`（库存越紧张分到越少）；用客户拿来换的 `sorted_buy` 商品逐项抵 `balance`，`stocks[g2] += amount2`，`balance -= amount2*price2`；`paid_amount = min(allocated_amount - balance/price, stocks[g])`；从库存扣 `paid_amount` 记入 `good_delivery[g]`；未用完的 `sorted_buy` 负量作为“退回未售出” `good_delivery[g] += -amount`；生成 `TradeDelivery { supplier: site_id, prices, supply, amount: good_delivery }` push 到 `deliveries[customer]`（`:690-714`）。代码里有 `info!("BUG ...")` 防御性日志（`:674-685`）与注释 `TODO: rework using unconsumed_stock`（`:584`）。
- **收件**：`context.rs::tick` 一开始把 `index.trade.deliveries.drain()` 分发给各站 `economy.deliveries`（`world/src/site/economy/context.rs:198-208`）；各站在下一步 `collect_deliveries` 入账。

### 4.4 离线历史模拟的调度与并行

`world/src/site/economy/context.rs`：
- 常量：`TICK_PERIOD = 3.0 * DAYS_PER_MONTH = 90 天`、`HISTORY_DAYS = 500 * DAYS_PER_YEAR = 180000 天`（`:37-38`）；循环 `0..(HISTORY_DAYS/TICK_PERIOD) as i32` = **2000 步**（`:155-165`），每步 `tick(index, TICK_PERIOD, env)`，每 5 步可选写 CSV（`GENERATE_CSV=false` 关闭，`:30,162-164`）。
- `tick`（`:197-236`）：①派发 deliveries；②`index.sites.par_iter_mut().for_each(|(id, site)| if site.do_economic_simulation() { site.economy_mut().tick(id, dt) })`——只有 `SiteKind::Refactor|CliffTown|SavannahTown|CoastalTown|DesertCity` 参与经济（`world/src/site/mod.rs:161-170`），**所有城镇用 `rayon` 并行**；③把每站 `orders` 汇总到 `index.trade.orders[provider]`；④对每个 `(site, orders)`（即作为供应方撮合）调该站 `trade_at_site(...)` 生成 `deliveries`；⑤`index.time += dt`。
- 经济邻居来自 `Civs::generate` 末尾：`track_map` 里每对有路相连的站点若双方 `do_economic_simulation()`，则按 `track.path.len()` 当 cost 互相 `add_neighbor`（`world/src/civ/mod.rs:657-679`）；每个 chunk 归到“欧氏距离最近的非 Myrmidon 可模拟站点”，`add_chunk(ch, distance_squared)` 累计资源（`world/src/civ/mod.rs:687-711`）；最后 `cache_economy()`。
- 站点自身经济初始化在 `Site::generate_city` 等的 `Site::default()` 之后按需生成（`Site.economy: Option<Box<Economy>>`，`economy_mut()` 懒创建，`world/src/site/mod.rs:212,229`）。`WorldSite::generate_city` 的构建概率表 `Lottery`: house 64 / guard tower 5 / field 25 / workshop 5 / airship dock 15 / tavern 15 / barn 5，最多 `size*200` 次迭代（`world/src/site/mod.rs:1269-1287`）。
- `world/src/civ/econ.rs` 是**另一套未接线的市场模型**（`SellOrder/BuyOrder/Belief{price,confidence}` 与 `buy_units` 按价排序撮合，`mod.rs:1` `#![expect(dead_code)]` 且未在 `sim2` 中调用；`econ.rs:1-81`）。[推断] 是历史遗留/实验代码，不应作为参考实现。

### 4.5 与 rtsim / 玩家交互的经济耦合

- 商人 loadout：`server/src/rtsim/tick.rs:40-141` `trader_loadout(loadout_builder, economy: Option<&SiteInformation>, permitted, permitted_quality, coin_range)`：
  - 取 `econ.unconsumed_stock` 为 `stockmap: HashMap<Good,f32>`（`:54-56`）；
  - 若干**临时硬编码补丁**：`Ingredients`、`Wood` `max(10_000)*100_000` 上限 `2_000_000`（缺省 `1_000_000`）；`Recipe` 至少 `10_000`；`Food` 至少 `10_000`（注释：econsim 把所有食物都花在人口上导致玩家买不到食物，等 NPC 房屋限制人口后再删，`:83-90`）；`Potions` 做 `powf(0.25)` 降供；`Coin` `min(random_range(coin_range))`；随后对除 Coin 外所有商品乘 `0.1`（假设约 10 个商人分一个镇库存，`:101-105`）；
  - `TradePricing::random_items(&mut stockmap, slots as u32, true, true, 16, permitted)` 随机抽物品，过滤质量，放进背包+4 个 `sturdy_red_backpack`（总 slot 数 `backpack.slots().len() + 4 * bag1.slots().len()`），按质量/标签/名字排序后 `transfer` 塞满（`:107-171`）；
  - 不同职业的 `permitted` 过滤与金币区间：Merchant（除 Ingredients/Tools/Armor/Wood 外，1000..3000）、Farmer/Chef（Food|Coin，500..1400）、Herbalist/Alchemist（Potions/Stone/Wood/Ingredients/Coin，500..1400）、Blacksmith（Armor|Coin，500..1400）、Hunter（Tools|Coin，500..1400）（`:213-324`）。
- 玩家与商人交易价格：`SitePrices::balance(offers, inventories, who, reduce)`（`common/src/trade.rs:403-453`）：把物品按 `TradePricing::get_materials(name)` 的材料向量 × 站点 `values[material]` 求和 × 数量，`reduce=true`（玩家卖给商人）再乘 `Good::sell_discount(quality)`：基础折扣 Tools/Armor/Ingredients/Wood/Stone 为 0.9、Food/Potions 为 1.0、Coin/Recipe 为 1.0（`trade.rs:352-391`），质量折扣 Low 1.0、Common 0.9、Moderate 0.8、High 0.6、Epic/Legendary 0.5、Artifact/Debug 0.0。注意这里的 `values` 是 `Economy::get_site_prices()` 归一化后的“价格分数”，而不是原始 `values`（`economy/mod.rs:323-346`：`labor_values` 归一化与 `values` 归一化各取一半后加权平均，最低 0.1）。
- 玩家交易协议：`PendingTrade { parties: [Uid;2], offers: [HashMap<InvSlotId,u32>;2], phase: TradePhase::{Mutate,Review,Complete}, accept_flags: [bool;2] }`（`common/src/trade.rs:79-206`）；用 `InvSlotId` 引用而非转移物品，避免断线复制；`Mutate→Review→Complete` 两方都接受才推进；`Trades` 资源维护 `trades: HashMap<TradeId, PendingTrade>`、`entity_trades: HashMap<Uid, TradeId>`，`in_immutable_trade` 阻止交易中改背包（`trade.rs:211-312`）。服务端 `notify_agent_prices` 把站点价格推给 `AgentEvent::UpdatePendingTrade`（`server/src/events/trade.rs:35-51`）。

### 4.6 已知缺陷与未完成项（源码证据）

| 位置 | 现象 | 影响/解读 |
|---|---|---|
| `economy/mod.rs:147-160` | FIXME：同一价格公式几乎对所有站点通用，“所有城市所有商品价格相同”，注释解释若要做地区差价需重平衡且会与旅行商人冲突 | 运行时所有站点价格同构；对 WorldBox 类游戏“地区差价”是必要玩法，需另行设计 |
| `economy/mod.rs:584` | `TODO: rework using economy.unconsumed_stock`（`trade_at_site` 仍用 stocks-next_demand 近似） | 到货后库存语义可能重复扣减 |
| `economy/mod.rs:546-550` | 每邻居订单 >100 丢弃并 warn | 长期贸易可能静默丢单 |
| `economy/mod.rs:674-685` | 负数库存时打印 `BUG` 并强行 `paid_amount = stocks` | 数值误差兜底，说明以物易物账目并不完全守恒 |
| `economy/mod.rs:860-863` | `active_exports = -trade` 带 `TODO: check for availability?` | 出口计划可能超过实际可用量 |
| `economy/mod.rs:1023-1053` | 商户扣货时若库存不够则按比例缩减全局 `orders` | 计划与执行偏差 |
| `economy/mod.rs:958` | `TODO: Should we recalculate demand after labor reassignment?` | 劳动力已重配但本轮需求仍用旧需求 |
| `economy/mod.rs:1084-1086` | 多产出商品的 `material_costs` 按产出比重分摊，TODO 承认无良方 | 多产品职业成本失真 |
| `economy/mod.rs:63-65` | `Transportation` 容量用全局而非分站点，TODO 自承 dispatch/collect 不平衡 | 运输运力约束可能被全局平均化 |
| `world/src/site/economy/context.rs:37-38` | `dt=90 天` 的单步与 `HISTORY_DAYS=500 年` 离线模拟 | 一次生成 2000 步×每站并行；服务器启动耗时一部分来自此步（[推断]，与默认地图/站点数相关，源码无计时数据） |
| `server/src/rtsim/tick.rs:57-105` | 上线补丁（食物/配方最低 10000、Ingredients/Wood 放大 10 万倍、Coin 截断、整体 0.1） | 说明“worldgen 离线经济 → 运行期商人库存”衔接处靠手工补丁 |
| `world/src/civ/econ.rs:1` | 整套 `SellOrder/Belief/buy_units` 模型 `dead_code` 未接线 | 弃用/实验遗留，不要误读为主经济 |
| `world/src/site/economy/mod.rs:793-1169` | 服务器运行期不 tick economy，只读快照 | **价格不随运行期玩家行为变化**（只有 `unconsumed_stock` 被商人 loadout 读取）；要让经济“活着”，必须把它接入 rtsim 规则层（[推断] 这是自研项目必须改的第一点） |

---

## 5. worldsim：地形生成、侵蚀/水文、站点与道路

### 5.1 生成管线与阶段回调

`World::generate(seed, opts, threadpool, report_stage)`（`world/src/lib.rs:133-163`）在 `threadpool.install(|| ...)` 内顺序执行：
1. `Index::new(seed)`：加载 colors/features 资产、`wildlife_spawns`、`sites: Store<Site>`、`trade: TradeInformation`、`noise: Noise`（`world/src/index.rs:18-26,60-70`）。
2. `WorldSim::generate(seed, opts, threadpool, stage_report)`（`world/src/sim/mod.rs:759-1717`）。
3. `Civs::generate(seed, &mut sim, &mut index, calendar, stage_report)`（`world/src/civ/mod.rs:230-714`）。
4. `sim2::simulate(&mut index, &mut sim)` → `simulate_economy(index)`（`world/src/sim2.rs:4-7`）。
5. `Spot::generate(&mut sim)`（`world/src/lib.rs:158-159`）。
`WorldGenerateStage::{WorldSimGenerate(WorldSimStage::Erosion{progress,estimate}), WorldCivGenerate(WorldCivStage::{CivCreation(i,n), SiteGeneration}), EconomySimulation, SpotGeneration}`（`world/src/lib.rs:94-100`）通过回调给服务器 `ServerInitStage::WorldGen(stage)` 报告进度（`server/src/lib.rs:306-322`）；侵蚀阶段用最近两次进度差值做 ETA 估算（`sim/mod.rs:1344-1365`）。

`WorldOpts { seed_elements: bool, world_file: FileOpts, calendar: Option<Calendar> }`（`sim/mod.rs:458-463`）；`FileOpts::{Generate(GenOpts), Save, LoadOrGenerate{name,opts,overwrite}, LoadLegacy, Load, LoadAsset}`（`:167-198`）；`GenOpts { x_lg, y_lg, scale, map_kind, erosion_quality }` 默认 `10,10,2.0,Square,1.0`（`:145-165`）；`DEFAULT_WORLD_CHUNKS_LG = MapSizeLg::new(Vec2{x:10,y:10})` 即 1024×1024 chunk（`:83-93`）；默认地图资产 `DEFAULT_WORLD_MAP="world.map.veloren_0_18_0_0"`、`DEFAULT_WORLD_SEED=130626853`（`:580-586`）。`WorldFile` 版本枚举 `Veloren0_5_0=0, Veloren0_7_0=1`，`ModernMap = WorldMap_0_7_0 { map_size_lg, continent_scale_hack, alt, basement }`，逐版本 `into_modern()` 迁移（`:485-668`）；`FileOpts::LoadOrGenerate` 在 `./maps/<name>.bin` 查找并比对 `continent_scale_hack/map_size_lg`，不一致则 `panic!` 除非 `overwrite`（`:325-394`）。`WorldFile` 用 bincode `legacy()` 配置读写（`:295,341,449`）。[推断] 世界文件只存 `alt` 与 `basement` 两张高度图（每 chunk 一个 `Alt=f32`），加载后下游所有河流/群系/气候重新计算——这使世界生成缓存极小（默认地图 1M chunk × 2 × 4B ≈ 8MB），但依赖噪声/算法版本一致，注释 `:520-537`、`:352-360` 明确“不检测 map 失配、非同 seed 失败”。

### 5.2 `WorldSim::generate` 分步与参数

`world/src/sim/mod.rs:759-1717` 关键步骤与常量：

| 步骤 | 内容 | 关键参数 | 锚点 |
|---|---|---|---|
| 种子展开 | `ChaChaRng::from_seed(seed_expan::rng_state(seed))` | `continent_scale = scale * 5000/32 * RECT_SIZE.x`（默认 scale 2.0、RECT_SIZE 32 → 约 10000） | `:775-779` |
| 噪声源 `GenCtx` | turb_x/y SuperSimplex, chaos RidgedMulti(7 oct), alt HybridMulti(8 oct), hill SuperSimplex, temp Fbm(6 oct, pers 0.5), humid Billow(9 oct, pers 0.4), small BasicMulti(2), rock HybridMulti(10 oct, pers=lacunarity^-0.75), tree BasicMulti(12 oct, pers 0.75), rock_strength Fbm(10 oct), uplift Worley(euclidean, freq=1/(RECT*128)) | `uplift_scale=128.0`, `turb_wposf_div=8.0` | `:781-841` |
| 缩放因子 | `grid_scale = 1.0/(4.0/gen_opts.scale)`；`k_fs_scale(theta,n)=grid_scale^(-2θn)`、`k_da_scale(q)=grid_scale^(-2q)`、`height_scale/time_scale/delta_t_scale=grid_scale^n` | `n_approx=1.0`；`max_erosion_per_delta_t = 64.0*delta_t_scale(1.0)`；`n_steps = (100.0*erosion_quality) as usize`；`n_small_steps=0`；`n_post_load_steps=0` | `:846-893` |
| 基础高程/混沌 | `uniform_noise` 并行求 `alt_base`（Square: `alt_nz(wpos/10000).clamp(-1,1)-0.05` ×0.35；Circle: 额外径向衰减 `0.2-0.6*|2p-1|^0.75`）与 `chaos ∈ [0.12, 1.32]` | hill 两层 1500m/400m；`map_edge_factor` 边缘衰减 | `:906-1009` |
| 初始高程 `alt_old` | `alt_main = |alt_nz(wpos/2000)|^1.35` + 小噪声项 + 正弦项；`alt = (alt_base + alt_main*chaos^1.2) * edge + sea/scale*edge - sea/scale` | `CONFIG.sea_level=140.0`, `mountain_scale=2048.0` | `:1018-1089` |
| 海洋/抬升/参数函数 | `get_oceans`；`old_height = alt_old*mountain_scale*height_scale`；`theta_func=0.4`；`kf_func`: 海洋 `1e-4`、陆地 `1e-6` × scale；`kd_func` 均 `1e-2/4` × scale；`g_func=1.0`；`epsilon_0_func`: 海洋 `2.078e-3/4`，陆地按 `ustrength` 在 `[5.3e-5, 2.078e-3]/4` 插值；`alpha_func`: 海洋 `3.7e-2`、陆地 `[1.6e-2, 4.2e-2]` × scale；`uplift_fn`: `erosion_factor(height) * max_erosion_per_delta_t` | 经验标定（注释列 San Gabriel、Oregon Coast、Frog Hollow 等实测值） | `:1091-1337` |
| 侵蚀 | `do_erosion(...)` 运行 `n_steps=100` 步；地图文件已有 `alt/basement` 则跳过 | `do_erosion`: `dt=max_uplift/1e-3`，`q=0.2`, `q_=1.5`, `k_da=2.5*k_da_scale(q)`，`kdsed=1.5e-2/4*k_d_scale`，`k_fs_mult_sed=4.0`，`p=1.0`，`min_erosion_height=0.0`，`sediment_thickness=1e-4*dt` | `sim/mod.rs:1367-1422`；`erosion.rs:699-811,2524-2683` |
| 水文 | `get_oceans → downhill → get_lakes(&mut dh)` 得 `(boundary_len, indirection, water_alt_pos, maxh)`；`get_multi_rec → get_multi_drainage` 得 `flux_old`；`water_height_initial` 由湖泊/海洋 pass 高度决定；`fill_sinks` 填洼得 `water_alt`；`get_rivers` 按 `drainage` 与 `CONFIG.rainfall_chunk_rate=1/(512*32*32)` 计算 `RiverData` | `CONFIG.river_roughness=0.06125, river_max_width=2.0, river_min_height=0.25, river_width_to_depth=8.0`；`mins_per_sec=1/scale²` | `sim/mod.rs:1474-1692`；`erosion.rs:219-360,1738-1824,2332-2523` |
| `SimChunk::generate` | 并行组装 `SimChunk`：温度 `cdf_irwin_hall([1,2,1],[temp_uniform, 1-alt_uniform, rock_nz])*2-1`；湿度 `cdf_irwin_hall([1,1,0.75],[humid_uniform, flux_uniform, 1])` 再按高温蒸发衰减；`tree_density` logistic + `(humidity-0.15).max(0)*1.15/temp.max(0.75) * (0.25+flux*0.05)`；沙丘/土壤起伏 warp；`rockiness`；`forest_kind` 取 `proclivity` 最大；`get_biome` 阈值链 | `MIN_TREE_HUM=0.15`, `DUNE_SCALE=24, DUNE_LEN=96, SOIL_SCALE=16` | `sim/mod.rs:2547-2785,2793-2824` |
| `generate_cliffs` | 随机 `size.product()/10` 个起点沿最陡梯度走 ≤64 步成崖线，对 4 格半径内 chunk 做 `tree_density *= 1-1/(1+d)`、`cliff_height=lerp(44,0,-1+d/3.5)`（非近水） | `cliff_height` 阈值 25 用于 Adlet 选址等 | `sim/mod.rs:1866-1910` |
| `seed_elements` | 100 个 `Location`（16×16 chunk 网格）→ 25 轮“入侵”扩散；每 16 chunk 撒 waypoint 并沿 downhill 滑到水边/坡底（最多 64 步） | `loc_count=100, cell_size=16, invasion_cycles=25, WAYPOINT_EVERY=16, SLIDE_THRESHOLD=5.0` | `sim/mod.rs:1913-2070` |

**`SimChunk` 字段表**（`world/src/sim/mod.rs:2503-2528`）：
`chaos, alt, basement, water_alt, downhill: Option<Vec2<i32>>(指向下坡 chunk 的 wpos 中心), flux, temp, humidity, rockiness, tree_density, forest_kind: ForestKind, spawn_rate, river: RiverData, surface_veg, sites: Vec<Id<Site>>, place: Option<Id<Place>>, poi: Option<Id<PointOfInterest>>, path: (Way, Path), cliff_height, spot: Option<Spot>, contains_waypoint: bool`。`is_underwater()` = `water_alt > alt || river.river_kind.is_some()`（`:2787-2789`）；`get_base_z() = alt - chaos*50 - 16`（`:2791`）。`Way { offset: Vec2<i8>, neighbors: u8 }`（位图 8 邻接，`sim/way.rs:3-17`）；`Path { width: f32 (默认 5.0) }`（`:20-34`）。

**`RiverData` 字段**（`world/src/sim/erosion.rs:152-187`）：`velocity: Vec3<f32>`（m/分钟，即 voxel/秒）、`spline_derivative: Vec2<f32>`、`river_kind: Option<RiverKind>`（`Ocean | Lake{neighbor_pass_pos} | River{cross_section: Vec2<f32>}`，`:100-120`）、`neighbor_rivers: Vec<u32>`。注释注明结构约 57–64 字节，已提示可压缩成 u8。

**采样与查询 API**：`get(cpos)` 边界检查 + `vec2_as_uniform_idx(map_size_lg, cpos)` 线性索引（`sim/mod.rs:2072-2081`）；`get_wpos(wpos)` 转 chunk（`:2105-2109`）；`get_base_z` 对 3×3 邻域取最小值且要求邻域内非水的项（`:2123-2147`）；`get_interpolated` 用 Catmull-Rom 四次采样（`:2149-2180`）；`get_interpolated_monotone` 用 Steffen 单调样条（用于河床，`:2191-2250`）；`get_interpolated_bilinear`（`:2255-2298`）；`get_surface_alt_approx(wpos)=max(alt,water_alt)`（`:2094-2099`）；`get_nearest_way(s)` 用 8 邻域 chunk 的 `Way` 偏移构造二次贝塞尔并二分找最近点（`:2300-2410`）；`get_nearest_path` = `get_nearest_way(|c| Some(c.path))`（`:2412-2414`）；`get_nearest_spot` 用 `Spiral2d` 全图扫（`:2418-2431`）；`make_forest_lottery` 按 `ForestKind::proclivity(env)` × 64m 尺度 `FastNoise2d` 权重（`:2436-2457`）。

**`get_map`（世界地图缩略图）**：`MapConfig::orthographic` + 全部 chunk 的 `ColumnGen` 采样（并行 `map_init`）→ `get_horizon_map` 计算两方向地平线 → `map_config.generate` 逐像素调用 `sample_pos`/`sample_wpos` 写入 RGBA（高 13 位存海拔，`:1849-1850`）；`sites/pois/possible_starting_sites` 由 `World::get_map_data` 后填，其中 `possible_starting_sites` 评分：`Refactor` 基础 2.0、Settlement 1.0、非城镇 0；`OPTIMAL_STARTER_TOWN_SIZE=30.0` plots 的 size_score（两侧幂函数）；pos_score 偏好地图中心；对 Spiral 半径 10 的群系难度 `20/(20+difficulty^4/5)` 按距离加权连乘（`world/src/lib.rs:210-297`）。[推断] 评分函数可作为自研“出生点推荐”算法的直接参考。

### 5.3 `Civs::generate`：文明、选址、路网、资源归属

`world/src/civ/mod.rs:230-714`：
1. 命名：`peak_naming`、`biome_naming` 若 features 开启（`:242-249`）；`name_biomes` 对群系做 flood fill（`:843` 起）并按面积阈值起名。
2. 文明数：`initial_civ_count = ((3 << (x_lg+y_lg)) >> 16).max(1)`（默认 10+10 → 48，`:34-41`）。
3. `birth_civ`（`:789-831`）：按 `rng(0..64)` 选主城类型（CliffTown 9/64、DesertCity 9/64、SavannahTown 6/64、CoastalTown 10/64、其余 Refactor）；`avoid town_enemies 60`；`(0..100)` 次找 `find_site_loc` 计算 `town_attributes_of_site` 评分取前 4 个中最优；建 `Place`、`Site`、`Civ{capital, homeland}`。
4. 其它站点：`for _ in 0..initial_civ_count*3`（默认 144 次），`attempt(5, ...)` 按 `rng(0..116)` 的权重表选 `SiteKind`（GiantTree 5、Gnarling 11、ChapelSite 5、Adlet 7、PirateHideout 11、JungleRuin 7、RockCircle 10、TrollCave 11、Camp 6、Haniwa 4、Terracotta 5、DwarvenMine 6、Cultist 4、Sahagin 5、VampireCastle 6、GliderCourse 6、其余 13 → Myrmidon），各带 `avoid_all_of(该类型 enemies, 40)` 邻近约束（`:273-465`）。
5. `find_site_loc`（`:1571-1604`）：`MAX_ATTEMPTS=10000`，在 `location_hint` 矩形内随机抽点，`site_kind.is_suitable_loc` + `proximity_reqs.satisfied_by` + `exclusion_radius_clear`；若不满足则从该点 `downhill` 继续试。`SiteKind::is_suitable_loc` 的类型专属条件（`:1766-1900` 附近）：城镇需 potable_water（或 CliffTown 的 aquifer）&& building_materials && heating && on_land；Gnarling 要求平地、temp∈(-0.3,0.4)、tree_density>0.75；Adlet 要求 temp<-0.2 && cliff_height>25；DwarvenMine 要求 Forest|Desert、非崖、非近水、平地；Haniwa 平地+temp 区间等。
6. 站点落地与绘图（`:471-650`）：对每个 `sim_site` 用 `ctx.reseed().rng` 调 `WorldSite::generate_city/cliff_town/...`（`Refactor` 城市大小 `Lerp::lerp(0.03,1.0,rng^5)` 偏小），插入 `index.sites`，记 `sim_site.site_tmp`，并将 site 写入 `radius_chunks = ceil(site.radius()/RECT_SIZE.x)` 的 Spiral 覆盖内所有 `SimChunk.sites`（`:641-648`）。`Site::radius()` 由 tile 边界绝对值最大 + 5（GiantTree 为 25）乘 `TILE_SIZE` 得到（`world/src/site/mod.rs:244-266`）。
7. 经济邻居与资源（`:657-711`，已述 4.4）。
8. 飞艇航线：`airships.generate_airship_routes(ctx.sim, index)`（`:682`；实现 `world/src/civ/airship_travel.rs`，文档头部提到用 `delaunator` 做三角剖分）。
9. 道路 `Track` 生成：`find_path`（`:1446-1485`）在站点间做 `Astar::new(100_000, ...).with_max_cost(max_path_cost)`，启发式欧氏距离；`walk_in_all_dirs` 8 方向代价 = `1.0 + hill_cost + water_cost + wild_cost`，`hill_cost=((alt_b-alt_a).abs()/5)^2`、`water_cost=(water_alt-alt+8).clamp(0,8)*3`、`wild_cost = 0 if 已在 path 上 else 3.0`；若 `loc_suitable_for_walking` 为 false（任一 8 邻域 chunk `river.near_water()`）则在 4 个正方向尝试跳 4–5 chunk 建桥，代价 `120.0 + (i-4)*10.0`（`:1493-1553`）；`loc_suitable_for_walking` 要求该点及其 8 邻域都不近水（`:1556-1565`）。`route_between` 在站点图上用 `Astar::new(100, ...)` 求最便宜的 `Track` 路径（`:764-787`）。
10. `Track { cost: f32, path: Path<Vec2<i32>> }`（`:1736-1746`）；`Civs.track_map: DHashMap<Id<Site>, DHashMap<Id<Site>, Id<Track>>>`（FxHasher64 选型注释：不防 DOS、跨机确定、8 字节键最快，`:50-54`）。
11. 地形属性评分 `TownSiteAttributes`（`:1606-1720`）：在 `RESOURCE_RADIUS=1` 范围统计 river/lake/ocean/tree/rock/farmable 等 chunk 计数，得出 `food_score/mining_score/forestry_score/trading_score` 与 4 个布尔属性；`score()` = `1.5*log2(food+1) + 2.0*log2(forestry+1) + log2(mining+1) + log2(trading+1)`。

### 5.4 `Site` 的数据结构与生成/渲染流程

`world/src/site/mod.rs:203-214`：
```rust
pub struct Site {
    pub origin: Vec2<i32>,          // 世界坐标（block）
    name: Option<String>,
    pub tiles: TileGrid,            // 站点内 tile 网格（TileKind/Plot 引用/hard_alt）
    pub plots: Store<Plot>,         // 房屋/道路/广场/功能建筑等
    pub plazas: Vec<Id<Plot>>, pub roads: Vec<Id<Plot>>,
    pub economy: Option<Box<Economy>>,
    pub kind: Option<SiteKind>,
}
```
- `SiteKind` 24 种（`world/src/site/mod.rs:107-132`），`meta()` 映射为 `SiteKindMeta::{Settlement(SettlementKindMeta::...), Dungeon(DungeonKindMeta::...)}`（`:135-159`）；`marker()` 提供地图标记（`:172-200`）。
- `PlotKind`（`world/src/site/plot/mod.rs:147-190+`）：House、AirshipDock、GliderRing/Platform/Finish、Tavern、Coastal*、Workshop、DesertCityMultiPlot/Temple/Arena/AirshipDock、SeaChapel、JungleRuin、Plaza、Castle、Cultist、Road、Gnarling、Adlet、Haniwa、GiantTree、CliffTower、Sahagin、Citadel、Savannah*、Barn、Bridge、PirateHideout、RockCircle、TrollCave、Camp、DwarvenMine、TerracottaPalace 等（每类有独立 plot 子模块，`world/src/site/plot/` 下 30+ 文件，最大的 3.4k 行）。
- `generate_city`（`:1242-1630`）：`demarcate_obstacles` → `make_initial_plaza_default` → `Lottery`（house 64、guard tower 5（其 plot 创建代码已注释掉，`:1364-1385`，实际等同空转，但仍消耗概率与尝试）、field 25、workshop 5（保底 1，上限 `size*5`）、airship dock 15、tavern 15、barn 5）迭代 `size*200` 次，每次 `find_roadside_aabr(rng, 4..(size+1)^2, Extent2::broadcast(size))` 找路边地块，失败则 `make_plaza` 扩广场；各 plot `generate(...)` 后 `create_plot` + `blit_aabr(TileKind::Building, plot, hard_alt)`。
- 道路：`create_road`（`:339` 起）在 tile 网格上 `Astar`（`MAX_ITERS=4096`，曼哈顿启发），代价 `1 + |alt差|/TILE_SIZE + (转向?1:0) + 障碍 +1000 / 非空非路 +25`（`:349-390`）。
- 运行时区块生成：`World::generate_chunk`（`world/src/lib.rs:339-614`）在每次加载 chunk 时对 `sim_chunk.sites` 调 `site.render(&mut canvas, &mut dynamic_rng)`（`:509-512`）把站点 tile/plot 写进体素 chunk，并对 `Gnarling/Adlet` 调 `apply_supplement`（`world/src/site/mod.rs:3328-3343`）。`Site::render`（`:3173-3327`）把站点包围盒内的 tile 先 `render_tile`，然后收集涉及该 chunk 的 plots（含 GiantTree 全部），按 `(render_ordering(), id)` 排序后用 `render_collect` 生成的 `prim_tree/fills/entities` 填方块与实体；`plot.terrain_surface_at` 处理地表贴图；`apply_supplement` 可追加实体生成器（如怪物窝）。
- 区块生成中 rtsim 资源的消耗流程见 3.7。

### 5.5 三套 `Site` 的关系（历史包袱）

- `world::site::Site`（`Index.sites: Store<Site>`）承载几何/Plot/经济，`world::civ::Site`（`Civs.sites: Store<civ::Site>`）承载文明选址、`site_tmp: Option<Id<world::site::Site>>` 互指（`civ/mod.rs:1748-1755`）。`rtsim::data::Site` 又是第三套，`world_site: Option<Id<WorldSite>>` 在 `Migrate` 中按 `origin` 重建映射（`rtsim/src/data/site.rs:28-42`）。源码多处注释称将来会合并（`data/site.rs:30-31`、`civ/mod.rs:1751`、`world/src/site/mod.rs:253-254`）。
- 对自研项目的启示：**站点/定居点应当单一真相源**，rtsim 与经济只存 `SiteId` 外键，不要复制三份；若必须分层，至少用稳定 ID（而非坐标 `origin`）做绑定。[推断]

### 5.6 `world` 运行期的唯一动态入口与缺口

- `World::tick(&self, _dt: Duration) { // TODO }`（`world/src/lib.rs:169-171`）：world 层运行期**没有任何动态演化**；`WorldSim` 的 alt/water_alt/river/群系、`Index.sites` 的 plots/tiles/economy 在服务器整个生命周期里都是只读的（`World` 以 `Arc<World>` 存入 ECS，`server/src/lib.rs:540-543`）。唯一可变的是 rtsim `Data.nature.chunks` 与各类 `Site.count_loaded_chunks`（skip 字段）。
- 因此 [推断] “世界状态随时间改变”在 Veloren 里只有四个来源：① rtsim 的 NPC/站点/阵营/报告/任务/资源丰度；② 玩家/实体对方块的改动（`TerrainPersistence` 实验性持久化，`server/src/lib.rs:403-421` 注释“may break, be disabled, or otherwise change under your feet at any time”）；③ 天气网格 `WeatherGrid`（`server/src/weather/`，独立规则）；④ 持久化的玩家角色数据（`server/src/persistence/`，SQLite + 71 个 migration 文件，`server/src/migrations/`）。植被/建筑/河流/站点不随游戏进程演化。

---

## 6. ECS 与 tick：specs、系统、调度与时间

### 6.1 `State` 与 `specs::Dispatcher` 的组织

`common/state/src/state.rs:135-140`：`State { ecs: specs::World, thread_pool: Arc<rayon::ThreadPool>, dispatcher: SendDispatcher<'static> }`。`State::new` 用 `DispatcherBuilder::new().with_pool(Arc::clone(&pools))` → `add_systems(&mut builder)` → `build().try_into_sendable().unwrap_or_else(|_| panic!("Thread local systems not allowed"))`（`:241-272`）。线程池 `State::pools(GameMode)`：线程名 `rayon-s-{i}`/`rayon-c-{i}`，服务器/客户端主任务线程把优先级设为 50（Linux 设 `Realtime(RoundRobin)`），至少 `MIN_RECOMMENDED_RAYON_THREADS=2` 线程（`:145-201`）。

`State::setup_ecs_world`（`:277-442`）注册组件与资源：
- **同步组件（server→clients）**：`Body, Hardcore, Heads, Player, Stats, SkillSet, ActiveAbilities, Buffs, Auras, EnteredAuras, Energy, Combo, Health, Poise, CanBuild, LightEmitter, PickupItem, ThrownItem, Scale, Is<Mount/Rider/VolumeRider/Leader/Follower/Interactor>, Interactors, Mass, Density, Collider, Sticky, Immovable, CharacterState, CharacterActivity, Object, Group, Shockwave, ShockwaveHitEntities, ProjectileHitEntities, Beam, Arcing, Pool, Alignment, LootOwner, Admin, Stance, Teleporting, GizmoSubscriber, FrontendMarker`（`:288-336`）。
- **client→server**：`Controller`（`:338-339`）。
- **server→all but one**：`PhysicsState`（`:341-342`）。
- **双向**：`Pos, Vel, Ori, Inventory`（`:344-348`）。
- **普通未同步**：`PreviousPhysCache, PosVelOriDefer`（`:350-352`）。
- **客户端本地**：`LightAnimation`、`InterpBuffer<Pos/Vel/Ori>`（`:354-359`）。
- **服务器本地**：`Last<Pos/Vel/Ori>`、`Agent`、`WaypointArea`、`ForceUpdate`、`InventoryUpdateBuffer`、`Waypoint`、`MapMarker`、`Projectile`、`Melee`、`ItemDrops`、`ChatMode`、`Faction`、`Invite`、`PendingInvites`、`VolumeRiders`、`DeathEffects`、`RiderEffects`、`SpectatingEntity`（`:361-382`）。
- **同步资源**：`TimeOfDay(0.0), Calendar, WeatherGrid::new(zero), Time(0.0), ProgramTime(0.0), TimeScale(1.0)`（`:384-390`）。
- **未同步资源**：`DeltaTime(0.0), PlayerEntity, TerrainGrid::new(map_size_lg, default_chunk), BlockChange, ScheduledBlockChange, AreasContainer<BuildArea/NoDurabilityArea/BattleModeChangeArea>, TerrainChanges, EventBus<LocalEvent>, GameMode, EventBus<Outcome>, CachedSpatialGrid, EntitiesDiedLastTick, RtsimGizmos`（`:392-407`）；`SlowJobPool::new(slow_limit = (num_cpu/2 + num_cpu/4).max(1), 10_000, thread_pool)`（`:409-412`）；`GroupManager, SysMetrics, PhysicsMetrics, Trades, PlayerPhysicsSettings, VolumeRiders`（`:414-420`）。插件 `PluginMgr.load_event(&ecs_world, game_mode)` 失败则 `PluginMgr::default()`（`:422-439`）。

服务端追加系统（`server/src/lib.rs:350-366`）：`add_local_systems`、`sys::msg::add_server_systems`、`sys::add_server_systems`、`rtsim::add_server_systems`、`weather::add_server_systems`。`server/src/sys/mod.rs:32-49` 的依赖声明：`melee::Sys` 依赖 `projectile::Sys`；`agent::Sys` 无依赖；`terrain::Sys` 依赖 `msg::terrain::Sys`；`waypoint, teleporter, invite_timeout, persistence, object, wiring, chunk_serialize, chunk_send, item, server_info` 无依赖。`run_sync_systems(ecs)`（`:51-60`）在服务器 tick 后段顺序 `run_now::<sentinel::Sys>`、`subscription::Sys`、`terrain_sync::Sys`、`entity_sync::Sys`。

`common/ecs/src/system.rs` 的 `common_ecs::System` trait 是 specs::System 的包装：要求 `NAME`、`ORIGIN`、`PHASE`，运行数据被 `Job<T>` 包一层以收集 `CpuTimeline`（`ParMode::{None,Single,Rayon,Exact}`）；`dispatch::<T>(builder, deps)` 用 `T::sys_name() = "{ORIGIN}_{NAME}_sys"` 注册，`Job::run` 超过 500ms 打 `warn!("slow system execution")`（`:263-294`）。`Phase` 注释 `//TODO: make use of the phase of a system for advanced scheduling and logging`（`:16`）——实际调度只靠 specs 的显式依赖名（[推断] Phase 目前只是标签）。`gen_stats`（`:163-213`）按时间线把多系统并行度折算成每核占用，用于 `/metrics` 诊断。

### 6.2 `State::tick` 与时间推进

`common/state/src/state.rs:847-925`：
```rust
pub fn tick(&mut self, dt: Duration, update_terrain: bool, mut metrics, server_constants, block_update) {
    // 时间推进（用 time_scale 缩放）
    let time_scale = self.ecs.read_resource::<TimeScale>().0;
    TimeOfDay.0 += dt.as_secs_f64() * server_constants.day_cycle_coefficient * time_scale;
    Time.0      += dt.as_secs_f64() * time_scale;
    ProgramTime.0 += dt.as_secs_f64();                          // 不受 time_scale
    DeltaTime.0 = (dt.as_secs_f32() * time_scale as f32).min(MAX_DELTA_TIME); // MAX_DELTA_TIME = 1.0
    self.dispatcher.dispatch(&self.ecs);                        // 所有系统（并行，按依赖）
    self.maintain_ecs();                                        // ecs.maintain()
    if update_terrain { self.apply_terrain_changes_internal(true, block_update); } // client 侧
    // 处理 LocalEvent（Jump/ApplyImpulse/Boost/CreateOutcome）
    ...
}
```
`MAX_DELTA_TIME = 1.0` 与原因注释：超过则物理开始落后于真实时间以避免跳过碰撞等重要物理事件（`:52-57,873-877`）。`TimeScale` 是暂停/加速的统一旋钮：影响 `TimeOfDay/Time/DeltaTime`，**不影响 `ProgramTime`、也不影响依赖 tick 计数的节流**（`Tick`、`tick % N`、`seed+tick`、rtsim 分频都按服务器 tick 数，不随 TimeScale 变慢——[推断] 若把 `TimeScale=0` 暂停，rtsim 的 10 tick 分频仍会以 30 TPS 触发，只是 `dt.0=0` 使位置不动、累计 `simulated_dt=0` 使 `chance()` 为 0、`timeout()` 不减；`CleanUp`/`ReplenishResources` 等按 tick 的规则会继续按固定相位运行但增量为 0）。`replenish_amount` 含 `dt` 所以暂停时也为 0。

`server/src/lib.rs:792-1259` 的 `Server::tick(_input, dt)` 顺序（代码顶部有 1–9 步骤注释 `:825-844`）：
1. `Tick.0 += 1`、`TickStart = now`；读服务器 `Settings.calendar_mode.calendar_now()` 刷新 `Calendar` 资源（`:793-805`）。
2. `#[cfg(feature="hot-site")]` 热重载世界库并 `reload_chunks_inner`（`:807-823`）。
3. `handle_new_connections`（`:854`）。
4. `self.state.tick(dt, false, Some(&mut state_tick_metrics), &server_constants, on_block_update)`（`:877-883`）。
5. `maintain_links()`（挂载链维护）；`self.handle_events()` 处理服务器事件并收集 `frontend_events`（`:892-895`）。
6. `update_region_map()`（`RegionMap.tick(pos, vel, presence, entities)`，`common/src/region.rs:104`）；`self.state.apply_terrain_changes(on_block_update)`（`:903-906`）。
7. `sys::run_sync_systems(self.state.ecs_mut())`（`:911`）。
8. `self.world.tick(dt)`（空实现，`:916`）。
9. 若“断开所有玩家且不持久化”则再 `run_now::<terrain::Sys>`（`:924-926`）。
10. 卸载钩子：对 `terrain_changes().removed_chunks` 调 `rtsim.hook_unload_chunk`（`:929-936`）。
11. 防止 Anchor 链：检测 `Anchor::Entity` 指向另一个 `Anchor::Entity` 的实体，删除其 `Anchor` 组件并 `error!`（`:948-977`；注释解释链式卸载可能跨无界 tick，且 DB 错误踢人时需有限 tick 清理）。
12. 计算 `to_delete`：带 `Pos`、无 `Presence` 的实体中，`Anchor::Chunk(hc)` 要求当前 chunk 与 hc 都已卸载；`Anchor::Entity(e)` 要求目标不存活；无 Anchor 则当前 chunk 已卸载；`VolumeRider` 以所乘载具位置为准（`:981-1024`）；随后对带 `ActorId` 的调 `hook_rtsim_entity_unload`（`:1026-1035`），再逐个 `delete_entity_recorded`（`:1038-1042`）。
13. 持久化消息（角色加载/创建/更新响应）、`CharacterUpdater` 等（`:1055-1221`）；指标（`:1222-1258`）。
14. 服务器循环外 `Server::cleanup()` 调 `self.state.cleanup()`（清空 `TerrainChanges`，`common/state/src/state.rs:933-937`）与 `TerrainPersistence::maintain`；`server-cli/src/main.rs:322-334` 每轮 `server.tick(...)` 后 `server.cleanup()`。

**`State::apply_terrain_changes_internal`**（`common/state/src/state.rs:671-844`）：
- 取出 `BlockChange.blocks` 与到期 `ScheduledBlockChange`（`TimerQueue` 按 `Time*1000` 毫秒轮询，`:685-705`）。
- `terrain.map(wpos, |old| updated_blocks.push(BlockDiff{wpos, old, new}); new)` 逐点写入，收集真实 `BlockDiff`（只保留成功项；`during_tick` 时 `modified_blocks` 回填旧值供客户端同步，`:708-753`）。
- `if !updated_blocks.is_empty() { block_update(&self.ecs, updated_blocks) }`（`:755-757`）→ 服务器的 rtsim hook。
- 非 during_tick（服务器）时，对受影响位置周围 `(-1..=h+1)` 及水平 4 邻接的方块检查 `SpriteAdjecencyRequirement`（AllSolid/AnySolid，按旋转矩阵与多格高度 `solid_height` 查找支撑），不满足则 bonk 或转 vacant（`:759-841`）。
- 写回 `TerrainChanges.modified_blocks`（`:843`）。

### 6.3 主循环的时钟与节拍

`server-cli/src/main.rs:49` `const TPS: u64 = 30;`；`server_loop`（`:287-442`）`Clock::new(Duration::from_secs_f64(1.0/TPS as f64))`（`:299`），循环内 `server.tick(Input::default(), clock.game_dt())`（`:324`），末尾 `clock.tick()`（在 `server_loop` 循环体内，区间 `:287-442`，未逐行确认精确行号）。`common/src/clock.rs`：
- `Clock { target_dt, real_time, game_time, last_tick, last_work, tick, average_dt, average_busy, average_variance, last_real_dt, last_game_dt }`（`:6-34`）。
- 常量：`SMOOTH_WEIGHT=0.05`（EMA 权重）、`NUDGE_RATE=0.05`、`MAX_GAME_DT=1.0/5.0=0.2s`（`:47-53`）。
- `tick()`（`:97-179`）：更新 `average_busy/average_dt/average_variance`；`spin_sleep::sleep(target_dt - busy_time)`；`last_game_dt = (average_dt + (real_time-game_time)*NUDGE_RATE).min(MAX_GAME_DT)` 且 `game_time = game_time.min(real_time)`——**游戏时间向真实时间缓动而非跳变**，单帧 dt 上限 0.2s；第一次 tick 将线程优先级设 90（Linux `Realtime(Fifo)`）。
- 结果：典型 dt≈1/30s；服务器 `State::tick` 得 `dt*time_scale` 截断到 1.0s；`rtsim::tick::Sys` 用 `dt.0` 即此值。

`common/src/resources.rs`：`DAY=86400.0`（`:7`）；`TimeOfDay(pub f64)` 有 `day()`（当天秒数 mod 86400）、`get_sun_dir/get_moon_dir`、`day_period()`（`:10-43`）；`Time(pub f64)` 是“tick（物理）时间”累计、提供 `add_seconds/add_minutes/add_days`（`:50-58`，注意 `add_days` 除以 `day_cycle_coefficient`，源码注释“applies in 'game time' and does not respect either real time or in-game time of day”）；`ProgramTime(pub f64)` 真实时间；`TimeScale(pub f64)`；`DeltaTime(pub f32)`；`Secs(pub f64)`（`:45-88`）。`common/src/time.rs`：`DayPeriod::{Night, Morning, Noon, Evening}` 由 `time_of_day.rem_euclid(86400)` 划界：<6h Night、<11h Morning、<16h Noon、<19h Evening、否则 Night（`:11-26`）；`DAYS_IN_MONTH=40.0`（`:34`）；`MoonPeriod`（`:36-42`）。`common/src/calendar.rs` 定义 `Calendar`（服务器 `Settings.calendar_mode.calendar_now()` 生成，`server/src/lib.rs:799-805`；[推断] 用于节日/日历事件，本次未深读该文件）。

### 6.4 `tick` 频率/节流汇总（与主报告 2.2 的交叉印证，本文补全 rtsim 内部细节）

| 机制 | 周期/节流 | 时间依据 | 锚点 |
|---|---|---|---|
| 服务器 tick | 30 TPS | `Clock` target_dt=1/30 | `server-cli/src/main.rs:49,299` |
| `TimeScale` | 乘到 TimeOfDay/Time/DeltaTime | 不乘 Tick 计数 | `common/state/src/state.rs:867-877` |
| `DeltaTime` 上限 | 1.0s | 防物理跳步 | `common/state/src/state.rs:57,876-877` |
| `Clock` 游戏 dt 上限 | 0.2s | 缓动回真实时间 | `common/src/clock.rs:48-53,174-176` |
| rtsim `OnTick` | 每服务器 tick | `rtsim::tick::Sys` Phase::Create | `server/src/rtsim/tick.rs:521-537` |
| 离屏 NPC AI | 每 10 tick，`(seed+tick)%10` 错峰，累计 `simulated_dt` | `SIMULATED_TICK_SKIP=10` | `rtsim/src/rule/npc_ai/mod.rs:97,111-149` |
| `Architect` | 每 32 tick | `ARCHITECT_TICK_SKIP=32` | `rtsim/src/rule/architect.rs:27,56` |
| `CleanUp` | 情绪 30 / NPC 清理 100 / 阵营 30 / 站点 30 tick 错峰；死亡 NPC 每 tick | `seed+tick` | `rtsim/src/rule/cleanup.rs:6-9,26-75` |
| `ReplenishResources` | 每 tick 8192 chunk 轮转；每 chunk 累计 3600 游戏秒补满 | `REPLENISH_TIME=3600` | `rtsim/src/rule/replenish_resources.rs:9-40` |
| rtsim 存档 | 每 60 秒墙钟 | `last_saved.elapsed()>60s` | `server/src/rtsim/tick.rs:540-547` |
| 区块卸载扫描 | 每 16 tick，`k.x%4 + (k.y%4)*4 == tick%16` | 四分之一分片 | `server/src/sys/terrain.rs:329-352` |
| 区块卸载滞回 | view_distance + `UNLOAD_THRESHOLD=2`，最低 `MIN_VD=6` | 防边界抖动 | `server/src/sys/terrain.rs:661-682`；`server/src/lib.rs:166-172` |
| 节流网络更新 | `Tick(u64)` “doesn't account for dt” | — | `server/src/lib.rs:171-172` |
| `PersistenceScheduler` | 每 10 秒墙钟 | `SysScheduler::every` | `server/src/lib.rs:459-462`；`server/src/sys/mod.rs:62-97` |
| `RegionMap` | 每 tick | — | `server/src/lib.rs:1277-1285`；`common/src/region.rs:104` |

### 6.5 加载/卸载的阈值与双轨并行的理由

- `convert_to_loaded_vd(vd, max_vd)`（`server/src/sys/terrain.rs:661-682`）：`(vd.clamp(MIN_VD, max_vd) + UNLOAD_THRESHOLD).min(MAX_VD=128)`。
- `prepare_player_presences`（`:732-790` 起）：收集带 `Presence` 的玩家（`Client` 与实体分开成两个列表），按 `(pos.x, pos.y, Reverse(vd²))` 排序后用 `partition_point` 在 X 轴上二分，再对每个候选检查 `chunk_in_vd`——用排序代替 KD-tree（注释解释 KD-tree 开销对 ≤1000 玩家不划算，`:778-782`）。
- 新 chunk 发送给附近玩家：对 `new_chunks.par_iter()` 同样用 `partition_point` 找 X 区间再过滤 `chunk_in_vd`（`:287-327`）。
- 为什么 rtsim 不把“加载”做成直接切换模拟器：[归纳] 3.1–3.3 表明 rtsim 与 ECS 并非二选一，而是**双轨并存**：一个 rtsim NPC 在加载时成为 ECS 实体，但 `rtsim::tick::Sys` 仍然在 `NpcAi` 中每 tick 为 Loaded NPC 跑行为树，只是 `dt` 改为当帧 `ctx.event.dt`（`npc_ai/mod.rs:177-181`），并且 `SimulateNpcs` 跳过其位置推进（`simulate_npcs.rs:137`），位置由 ECS 物理决定后回写 `actor.wpos`。这样**加载/卸载不改变 NPC 的决策代码**，只是“谁来执行位置与动作”：离屏由 `SimulateNpcs` 直线推进 + `controller.actions` 丢弃；在场由 ECS 的 `agent::Sys` 行为树读取 `rtsim_controller.activity` 用物理/寻路执行，并把 `Dialogue/Interaction` 通过 `rtsim_outbox` 写回。这避免了“两套 AI 行为不一致”的经典难题，代价是 Loaded NPC 的思考频率比 Simulated 高 10 倍，需要 `dt` 无关的 AI 代码——`npc_ai/mod.rs:93-96` 注释明确要求“AI code should be broadly DT-independent”。

### 6.6 端到端调用链 ③：玩家靠近 → chunk 加载 → rtsim NPC 实体化 → 交互 → 卸载溶解

1. 客户端上报 view distance/移动，服务器 `subscription::Sys` 发出 `ChunkRequest`（`server/src/lib.rs:376` 的 `Vec<ChunkRequest>` 资源）。
2. `server/src/sys/terrain.rs:120-130` 把请求交给 `ChunkGenerator::generate_chunk` → 慢作业池 `"CHUNK_GENERATOR"` 线程 `world.generate_chunk(index, key, rtsim_resources, cancel, time)`（`server/src/chunk_generator.rs:43-85`）。
3. 生成完成回到 `terrain::Sys::run`：`chunk_generator.recv_new_chunk()` → `terrain.insert` 返回 None（新 chunk）→ `terrain_changes.new_chunks.insert` + `data.rtsim.hook_load_chunk(key, supplement.rtsim_max_resources, &world)`（`server/src/sys/terrain.rs:136-175`）→ `ChunkStates[key] = Some(LoadedChunkState{max_res})`、`site.count_loaded_chunks += 1`（`server/src/rtsim/mod.rs:190-215`）。
4. `rtsim::tick::Sys`（**同一 tick 的调度顺序或下一 tick**，取决于系统依赖，terrain::Sys 无依赖、rtsim::tick 依赖 phys）：Load 循环发现 `actor.mode==Simulated && ChunkStates[chunk].is_some()` → `mode=Loaded` → `create_event` → `CreateNpcEvent` / `CreateShipEvent`（带 `rtsim_actor: Some(id)`、`with_rider`、`with_economy`、`with_lazy_loadout` 等）。
5. `server/src/events/entity_creation.rs:129-196,336-346` 处理事件：`entity.with(rtsim_actor).with(RepositionToFreeSpace{...})` 构建实体，`IdMaps.add_rtsim(rtsim_actor, entity)` → ECS 实体进入世界；`reposition` 由下一轮 `terrain::Sys` 的 `repositioned` 段落回地面（`terrain.rs:240-269`）。
6. 之后每 tick `server/src/sys/agent/mod.rs::Sys::run`（`par_join`）为每个带 `Agent` 的实体跑 `BehaviorTree::root()`；`handle_rtsim_actions` 弹出 `rtsim_controller.actions`（Say/Attack/Dialogue）；`idle` 节点读 `rtsim_controller.activity` 的 `Goto` 调 `path_toward_target`（在体素网格寻路）、`GotoFlying` 对飞艇用 `PidControllers` 高度控制、`Gather`/`Dance`/`Cheer`/`Sit`/`HuntAnimals`/`Talk` 转成本地动作（`server/agent/src/action_nodes.rs:273-640`）。
7. 交互：玩家的 `Interaction`/对话事件被 `behavior_tree/interaction.rs:73-110` 写到 `agent.rtsim_outbox`；敌人攻击/受伤等事件走 `ServerEvent`（`entity_manipulation.rs`）→ `hook_rtsim_actor_hp_change`/`hook_rtsim_actor_death`。
8. 每 tick `rtsim::tick::Sys` 的同步段把 ECS `Pos/Body` 回写到 `actor.wpos/body`，把 `npc.controller` 写回 `agent.rtsim_controller` 并把 `rtsim_outbox` 追加到 `npc.inbox`（`tick.rs:673-724`）。
9. 玩家离开 → `terrain::Sys` 每 16 tick 扫描发现 chunk 不在任何玩家 vd 内 → `terrain.remove(key)` 收集到 `removed_chunks`（`terrain.rs:336-403`）→ `Server::tick` 第 10 步调 `rtsim.hook_unload_chunk(key, &world)`（`server/src/lib.rs:928-936`）→ `ChunkStates[key]=None`、`count_loaded_chunks -= 1`。
10. `Server::tick` 第 12 步计算 `to_delete`（`server/src/lib.rs:979-1024`）：没有 `Presence` 组件的实体（NPC 没有 `comp::Presence`，只有玩家有——**这是判断“玩家/NPC”的关键组件差异**，`:986`），其 chunk 已卸载且无存活 `Anchor::Entity` → 收集；对带 `ActorId` 的调 `rtsim.hook_rtsim_entity_unload(*actor)` 把 `mode` 设回 `Simulated`（`server/src/rtsim/mod.rs:246-255`）；再删实体。
11. 下一轮 `rtsim::tick::Sys` 看到 actor 为 `Simulated` 且位置在 `ChunkStates=None` 的 chunk，不再 Load；由 `SimulateNpcs` 接着直线推进位置、`NpcAi` 每 10 tick 继续跑行为树。如果该 actor 被生成在别的已加载 chunk 或有残留实体，同步段兜底 `delete_emitter.emit(DeleteEvent(entity))`（`tick.rs:716-721`）。

---

## 7. 可迁移到自研 WorldBox-like 的离屏世界模拟架构

> 面向单机/轻联网的 2D/2.5D WorldBox 式游戏（引擎无关，以下用 Rust 风格伪代码描述）。目标：地图远大于屏幕，玩家只渲染局部，但“全图文明、人口、经济、任务、历史”持续演化并且可存档/迁移。

### 7.1 分层蓝图（借鉴 Veloren 的 4 层 + 1 根）

```
┌──────────────────────────────────────────────────────────────────────┐
│ L4 表现/交互层（客户端或前端）                                           │
│   地图视图、像素精灵、UI、事件日志、上帝之手工具                         │
├──────────────────────────────────────────────────────────────────────┤
│ L3 在场模拟层（ECS，仅“活跃区”）                                        │
│   specs/Bevy ECS：Pos、Vel、Agent、Health、Inventory、Controller          │
│   仅玩家视野 ± 缓冲区（ViewDistance + hysteresis）内实体是 ECS 实体      │
│   负责：瓦片物理、精细寻路、战斗、物品、动画                            │
├──────────────────────────────────────────────────────────────────────┤
│ L2 离屏规则层 rtsim（常驻、全图低分辨率、表驱动，不用 ECS）               │
│   Data { actors: SlotMap<ActorId, Actor>, sites, factions, reports,     │
│          quests, nature: Grid<Chunk>, tick, clock }                    │
│   每 tick 调 RtState.tick OnTick → 规则链（错峰/分频/并行）              │
│   规则：SyncActors、SimulateMovement、NpcBrain、Architect(补员)、        │
│         Reports/Sentiment、CleanUp、Replenish、DepleteResources          │
│   双态 Actor.mode::{Simulated, Loaded} + ChunkStates 网格                │
├──────────────────────────────────────────────────────────────────────┤
│ L1 世界底盘（基本只读）                                                  │
│   WorldSim：ChunkSim（地形/高程/水文/温度/湿度/群系/道路/站点覆盖）        │
│   Sites（站点几何+plots） + Economy 快照 + Tracks（站点图）+ POI/Spot     │
├──────────────────────────────────────────────────────────────────────┤
│ L0 生成期离线模拟（只在开新世界时跑一次，可后台线程 + 进度条）             │
│   地形生成/侵蚀 → 定居点选址/道路 → 经济历史模拟（可选）→ 人口初始化       │
└──────────────────────────────────────────────────────────────────────┘
```

与 Veloren 的差异建议（针对 WorldBox-like）：
- **经济必须留在 L2/L1 可写层**并在运行期按低频（如每游戏日/每月）推进，而不是像 Veloren 只在 worldgen 跑一次；否则玩家/事件无法改变物价与城市兴衰。可在 `OnTick` 中每 N 个游戏小时调一次 `economy.tick(dt)`，用与 `Architect` 相同的分频（每站错峰）。
- 2D 游戏不需要 Veloren 的 `comp::Body` 体素体；角色外观/速度用配置表 `SpeciesDef { max_speed, flying, water_bound, ... }` 即可，`NpcActivity::Goto/GotoFlying` 足够表达；如需“进建筑”可把站内 tile A*（`path_in_site`）移植为站点内小网格寻路。
- 如果引擎已有成熟 ECS（Bevy/Heaps/自研），L2 **不要**用 ECS——Veloren `rtsim/src/lib.rs:56-65` 解释了理由：离屏数据是稀疏、跳跃式按 ID 访问，SlotMap + 业务规则函数比 archetype 遍历更合适、也更容易序列化迁移。L2 只用 ECS 作为“外部只读查询/少数写回”（如 Veloren 的 `ActorSystemData`）。
- 把“上帝之手”实现为 **L2 的 Event**（如 `OnSmite{wpos, radius, power}`、`OnSpawnArmy{...}`、`OnPlague{site}`）：与 `OnDeath/OnTheft` 走同一 `emit` 通道，规则订阅后修改 `Data` 并在下次同步时反映到 ECS 与地图。这是 Veloren 架构里最自然的扩展点（[推断]，它没有“上帝之手”但事件模型天然支持）。

### 7.2 L2 规则层伪代码（Rust 风格）

```rust
// —— 每 tick 入口（服务器 30/20 TPS）——
pub fn server_tick(state: &mut GameState, dt: f32) {
    // 1. 时间资源
    state.time.advance(dt * state.time_scale);            // TimeOfDay / Time
    state.delta = (dt * state.time_scale).min(MAX_DELTA); // 防跳步
    // 2. 在场层（ECS）先跑，或与离屏规则有明确顺序（见"坑"）
    ecs_dispatch(state);                                   // physics, agent_bt, combat, items
    // 3. 离屏层
    state.rtsim.tick(&mut ActorSystemData { pos: ecs_pos, weather: .. }, &state.world, dt);
    // 4. 双向同步：Load/Unload/回写
    sync_rtsim_ecs(state);
    // 5. 地形改动回灌（方块/瓦片变更 → 资源丰度）
    apply_terrain_changes(state, |diff| rtsim.hook_block_update(diff));
    // 6. 清理/存档（60s 墙钟或每游戏日）
}

// —— rtsim.tick ——
fn tick(&mut self, sys: &mut ActorSystemData, world: &World, dt: f32) {
    self.tick_no += 1;
    for rule in &mut self.rules {
        rule.on_tick(self, sys, world, TickCtx { dt, tick: self.tick_no, .. });
    }
    // 顺序即依赖： Sync→Simulate→Brain→Architect→CleanUp（与 Veloren 类似）
}
```

### 7.3 L2 规则实现清单（逐条映射 Veloren 证据 → 自研实现）

1. **`SyncActors`（≈`SyncNpcs`）**：每 tick 更新 `current_site`（根据位置查 `SimChunk.sites`）、维护 `actor_grid`（chunk 级 `Vec<ActorId>` 或 `spatial_hash`）、流言共享（可选“回家乡/到酒馆即交换”）。代码原则：**只做 O(1) 增量**；`nearby()` 限定 3×3 chunk 且半径 ≤32 chunk。
2. **`SimulateMovement`（≈`SimulateNpcs`）**：只处理 `Simulated`；按 `activity` 直线步进（速度×dt，方向朝目标）；水上单位校验所在 chunk 是水；飞行单位 z=地形高度+offset；xy clamp 到地图；跨 chunk 更新 `chunk_pos` 与 grid；坐骑/载具链接维护（骑手位置=载具位置）。**不要**在离屏做碰撞/寻路；堵了就靠 `timeout` 重选目标（Veloren 的 `stop_if(timeout(...))` 与 `monster/bird` 的 10 秒卡住重选）。
3. **`NpcBrain`（≈`NpcAi`）**：把 NPC 按 `(seed+tick)%K==0` 分 K 批（K=10 对 30TPS 是 3Hz 思考；WorldBox-like 可 K=20~60 以省性能，配合累计 `dt`）；`std::mem::take` 出可变字段后 `par_iter_mut`（或按世界分片并行）跑行为树；每次思考前 `controller.reset(npc)`；把“短期意图 activity”与“长期状态 job/sentiments/known_reports”分开——前者每轮重算，后者持久化。行为树用组合子（`then/and_then/repeat/stop_if/interrupt_with/choose`）而非大 match 状态机；用“条件满足才会被选”的 `choose` + 优先级（urgent/important/casual）表达打断（见 2.2）。
4. **`Architect`（补员/配额）**：`Deaths: VecDeque<Death{time, kind, faction}>`；每 32 tick 检查人口配额缺口（按站点/群落/野怪类型），缺口造“假死亡”补足；队列按 FIFO 取出，若 `now < death.time + 1 游戏日` 放回；按类型选重生点（同阵营未加载站点 / 房屋 plot / 物种适生 chunk）；连续失败 5 天则 `spawn_anywhere` 兜底。**注意用 `site.is_loaded()`（玩家视野内不刷）**，并按地图面积算种群密度上限，避免人口爆炸。
5. **`Reports/Sentiment`**：`Report { kind, at_tod }` 有过期时间（可配）；`Sentiments: small_map<Target, i8>` 有阈值常量、饱和 `change_by`、概率衰减、超限按强度淘汰。用于“村民记得谁杀了人/谁偷了东西/是否敌对”，配合 `known_reports` 的“家乡公告板”传播流言。
6. **`CleanUp`**：错峰清理；死亡 Actor 立即/延后从表删除并从站点人口与 grid 移除；`Reports::cleanup` 按时间过期；限制情绪条目数与流言条目数（Veloren `TODO: Limit number of reports` 未做，自研应做）。
7. **`ReplenishResources` + `DepleteResources`**：`Nature.chunks[cpos].res: EnumMap<Resource, f32>`（只存“修正因子”而非总量，初始 1.0）；玩家破坏/采集时按 `1/max_res` 扣减，自然恢复按 `dt/REPLENISH_TIME` 分片轮转；区块生成/重建时按 `res` 概率决定是否生成资源节点（Veloren `random_bool(res)`，注释 TODO：应生成精确数量而非掷骰——自研可用确定性散列实现）。
8. **`Migrate`（启动对账）**：数据版本号 + `ReadError::VersionMismatch`；启动时把数据表的世界实体 ID 与当前世界生成结果对账（按稳定 ID，而不是坐标），删除孤立的、为新生成对象补建；不可迁移时“备份旧档 + 重新生成”，并保留 `should_purge` 手动清空开关。
9. **`Economy`（运行期版本，自研新增）**：保留 Veloren 的 `GoodMap` 定长数组、`Labor` RON 表、价值 EMA + 劳动力再配置 + 缺料限制 + 以物易物贸易三步；但**必须修掉**：地区差价（按到资源地距离/运输成本调整）、`surplus` 公式重复计入库存的问题、按站点而非全局的运输容量、运行期每 N 个游戏日 tick 并随玩家行为（生产/消费/破坏）调整 stock。WorldBox-like 可简化：人口增长只受食物+住房+安全限制（Veloren 自己注释希望用 NPC 房屋限制人口，`server/src/rtsim/tick.rs:83-90`）。
10. **任务与对话（可选）**：把 `Quest { arbiter, kind, timeout, deposit, res(Atomic) }` 作为 L2 数据；用 `AtomicBool/U8` 保证一次结算防重复发奖；任务只在 `Simulated` 大脑中推进，玩家相关对话由 ECS/前端桥接（`outbox/inbox` 双向队列）。若自研不做对话，至少保留“事件驱动的目标 + 押金/奖励 + 超时”——是所有随机任务的简化骨架。

### 7.4 双域同步协议设计（不要照抄 Veloren 的具体实现，照抄其原则）

- **身份**：ECS 实体挂 `Option<ActorId>` 组件；`HashMap<ActorId, Entity>` 双射 `IdMaps`；生成与销毁都要保持两表一致（Veloren 在 `entity_creation.rs`、`state_ext.rs`、`rtsim::tick` 三处维护）。
- **提升（Load）条件**：`actor.mode==Simulated && chunk_states[cpos].is_some() && 非骑乘乘客`；载具先提升、乘客作为 rider 一起生成；玩家永不从 rtsim “生成”实体；提升时把 rtsim 的 `health_fraction/presence` 带到 ECS `Health`。
- **降级（Unload）条件**：ECS 实体所在 chunk 卸载且没有 Anchor 挂靠（或锚定对象已死）→ 先记 `rtsim.mode=Simulated`，再删实体；下一 tick 若发现“Simulated 却还有实体”则兜底删。
- **每 tick 双向写**（`Loaded` 时）：rtsim → ECS：`activity/actions/look_dir/personality`；ECS → rtsim：`wpos/dir/body`；反馈 `outbox → inbox`；事件型 `hook_*` 同步 emit。
- **事件回灌清单**（WorldBox-like 需要的最小集）：`OnDeath(actor, wpos, killer)`、`OnHealthChange`、`OnHelped`、`OnTheft`、`OnBlockChange`、`OnMount`、`OnPlayerInteract`、`OnGodPower`。全部通过 `rtsim.hook_*` 的窄接口进入，不要让 rtsim 直接读 ECS 存储（除 `ActorSystemData` 那种只读/受限写）。

### 7.5 性能与确定性工程要点（从 Veloren 源码反推）

- **错峰相位**：所有“每 N tick 一次”的规则用 `(seed + tick) % N == 0` 或 `tick % N == 0`；大批量维护任务（资源恢复、区块扫描）用“分片指针” `tick % group_count`，保证每 tick 成本恒定。
- **累计 dt**：跳帧 AI 拿“距离上次思考的累计 dt”；所有概率/计时器必须 `dt` 化（`discrete_chance`、`EveryRange` 递减 `ctx.dt`、`timeout` 递减），禁止假设固定帧长。Veloren 的 `last_ticks` 初值是硬编码 `1/30`（`npc_ai/mod.rs:111`）——自研应初始化成 `target_dt`。
- **并行**：可并行的只有“互不写共享表”的纯计算：Veloren 从 `data` `mem::take` 出每个 NPC 私有字段进 `Vec` 再 Rayon 并行、写回；经济模拟 `sites.par_iter_mut()`；注意 `Quests` 用原子计数器 `register()` 保证并行领取 ID 不冲突。不要在并行段里改全局 HashMap（Veloren 用 `AtomicU64` 的妥协示例）。
- **空间索引**：chunk 级网格 `Grid<Vec<ActorId>>` 够用；自研若改成 `SpatialHash<ActorId>` 注意“每个 actor 移动时增量更新、死亡时移除”（Veloren `actor_grid` 只纳入 `presence.is_some()`，并在 `SyncNpcs` 里每 tick 检测 `chunk_pos` 变化才 `swap_remove`+`push`）。
- **内存/存档体积**：rtsim 数据每 60 秒全量 `Data::clone` 发送到 IO 线程写文件——对 WorldBox-like（单机、数据小）可以每游戏日/退出时全量序列化；若数据大，借鉴 `rugged_ser_enum_map` 只存非默认值。
- **确定性**：Veloren 的 rtsim AI 用每 tick 随机种子（不可复现），但世界生成与 `Economy` 用 `seed` 派生的 `ChaChaRng`。WorldBox-like 若要有“回放/联机一致”，应给每个决策点派生确定性 RNG `rng(actor.seed, tick, purpose)`（如 Veloren `Actor::rng(perm)` 的用法，`rtsim/src/data/actor.rs:527-529`），而不是 `rand::rng()`。

### 7.6 数据模型速查（移植最小集）

```rust
// —— L2 核心（全部可 serde）——
struct Data {
    version: u32,
    actors: SlotMap<ActorId, Actor>,
    sites: SlotMap<SiteId, Site>,
    factions: SlotMap<FactionId, Faction>,
    reports: SlotMap<ReportId, Report>,
    quests: HashMap<QuestId, Quest>,
    nature: Grid<ChunkResources>,   // res: EnumMap<Resource, f32>
    architect: Architect,           // deaths: VecDeque<Death>
    tick: u64, time_of_day: f64,
}
struct Actor {
    kind: ActorKind,                // Npc{..., controller, inbox, brain(skip)} | Character{last_present_at}
    seed: u32, wpos: Vec3<f32>, dir: Vec2<f32>,
    body: BodyId, role: Role, home: Option<SiteId>, faction: Option<FactionId>,
    presence: Option<Presence>,     // Presence{health_fraction: f32}
    #[serde(skip)] mode: SimMode,   // Simulated | Loaded
    #[serde(skip)] current_site: Option<SiteId>,
}
struct Npc {
    known_reports: HashSet<ReportId>, personality: Personality,
    sentiments: Sentiments, job: Option<Job>, // Hired(ActorId, Time) | Quest(QuestId)
}
```

---

## 8. 避坑清单（每条带源码证据与触发条件）

### 8.1 rtsim 层

1. **事件“立刻同步执行”而非排队**：`RtState::emit` 直接遍历处理器（`rtsim/src/lib.rs:298-312`，自带 TODO）。后果：在 `OnTick` 中发出的 `OnDeath/OnBlockChange` 会重入修改正在遍历的 `Data`；外部 `hook_*` 在服务器 tick 中同步改 rtsim 状态。自研建议：事件入队、在 rtsim tick 的统一阶段按类别排序后消费（或至少规定“hook 只入队”）。
2. **AI 不可复现**：每 tick 随机种子 `ChaChaRng::from_seed(rand::rng().random())`（`rtsim/src/rule/npc_ai/mod.rs:182`）；`Sentiment::decay` 也用 `rand::rng()` 在 `cleanup.rs:21` 现造的 `rng`。做回放/联机时需改为确定性种子。
3. **`is_weekend` 判定用了 `time_of_day.day() % 6`**（`rtsim/src/rule/npc_ai/mod.rs:789`）——`day()` 是当天秒数（`common/src/resources.rs:41-43`），不是第几天；[推断] 这导致“周末休闲”几乎是随机噪声而非每 6 天一次。自研的时间/日历应提供 `day_index()` 与 `is_weekend()` 明确 API 并单测。
4. **O(n²) 或全表扫描热点**：`Actors::nearby` 只查 3×3 chunk 且半径>32 不保证（`rtsim/src/data/actor.rs:811-814`）；`check_for_enemies` 每 tick 对每个思考中的 NPC 扫附近 actor（`npc_ai/mod.rs:1480-1491` 自带 TODO）；`CleanUp` 每 tick `actors.retain` 全表删死亡（`cleanup.rs:36-45`）；`SyncNpcs::on_tick` 每 tick 遍历全部 actor 更新 current_site/grid（`sync_npcs.rs:95-158`）。NPC 数量 >1 万后这些是首要 CPU 热点；自研应把“死亡列表”增量维护、把 `current_site` 更新放在移动后只在 `chunk_pos` 变化时做、把 `nearby` 改为候选差分（源码 TODO 也这么说）。
5. **`Architect` 补员不知道 `ChunkStates`**：`spawn_anywhere`/Monster 重生只随机选 chunk，可能刷在玩家眼前的已加载 chunk（`rtsim/src/rule/architect.rs:304-305,560-561` TODOs）。自研应把 ChunkStates 传进选点，排除已加载 chunk 或至少加最小距离。
6. **`Architect` 逻辑依赖“死亡与配额同表”**：补员用 `population.of_death(&death)` 与 `wanted_population.of_death(&death)` 比较，`population` 在 `Migrate` 里只算一次（活人+deaths）；运行期新生成（例如任务/脚本刷怪）若不走 `population.on_spawn` 会导致配额漂移。自研应集中“生成/销毁 Actor”到唯一入口并更新计数。
7. **`SimulateNpcs` 不处理攻击/交互动作**：`controller.actions.retain(|_| matches!(mode, Loaded))` 直接丢弃离屏动作（`simulate_npcs.rs:132-135`，TODO）；因此离屏 `NpcAction::Attack` 不会产生伤害，离屏“打猎/采集”也不会掉落资源或消耗 `Nature`（`simulate_npcs.rs:290-300` 是空分支）。自研若要让“离屏战争/采集”影响世界，需要在 L2 里把动作翻译成数值事件（例如 `Attack` → 对目标 `presence.health_fraction -= dmg`；`Gather` → 调 `DepleteResources` 等）。
8. **`SimulateNpcs` 用 `world.sim().get(...).is_none_or(...)` 判定水域**（`simulate_npcs.rs:160-173`）：地图外返回 `None` 也视为“可通行”，所以船会开出地图边界直到被后面 `clamped` 拉回；自研若禁止船出界应显式判 `None` 为不可通行。
9. **离线移动贴地与跨区块跳变**：`z = surface_alt + flying_height` 每 tick 重算（`simulate_npcs.rs:319-324`），NPC 不会随地形逐步爬升，加载时 ECS `RepositionToFreeSpace` 会做 `try_find_ground/try_find_space/find_accessible_pos` 纠正（`server/src/sys/terrain.rs:240-269`）。自研在从 L2 提升到 L3 时也要做一次“合法落点”修正，避免卡墙。
10. **`Migrate` 用 `origin` 坐标绑定两套 Site**（`rtsim/src/rule/migrate.rs:29-38`）：世界生成变更（半径、位置微调、地图版本升级）就会使 rtsim Site 被删重建，连带 NPC 重分配。自研必须用稳定 `SiteId`（持久 UUID/递增 ID），而非坐标/名字匹配。
11. **`Data::CURRENT_VERSION` 不匹配 = 全部 rtsim 状态被丢弃重建**（`server/src/rtsim/mod.rs:58-64`）：对玩家是“世界记忆清空”；自研应提供分级迁移（字段级 serde default + 显式 migration 函数）而不是硬重置，或把重置做成显式 UI 选项。
12. **Save 线程 `Data::clone()` 全量拷贝**（`server/src/rtsim/mod.rs:326`）：数据变大后克隆开销随 NPC/站点数线性上涨；自研可用 `Arc` 不可变快照或“先序列化到内存再发送”。

### 8.2 economy 层

13. **经济只在 worldgen 运行**（`world/src/lib.rs:155-156`；`world/src/sim2.rs:4-7`；`context.rs:173-176` 是唯一入口）：运行期价格/库存/人口是静态快照；若不改造，WorldBox 的“城市兴衰/物价波动”不会发生。
14. **`surplus` 公式重复加了一次 `stocks`**（`economy/mod.rs:851`：`supply[g] + stocks[g] - demand[g]`，而 `supply = stocks + production`，`:828-839`）；后果是 `surplus` 实际 `2*stocks + production - demand`，导出的 `values = 2^(1 - surplus/demand)` 与 `population_growth = surplus[Food]>0` 的阈值都偏向库存；同包中还写 `marginal_surplus = supply - demand` 作为对照（`:852`）。自研应把 `stocks` 与 `production` 分开命名（`available = stocks + production`），避免此类隐蔽重复。
15. **同价化 FIXME**（`:147-160`）：几乎全部站点价格趋同；有 `minimum price 0.1`、`smoothing 0.8` 等硬编码。
16. **订单列表上限 100 静默丢弃**（`:546-550`）；负数库存 BUG 日志（`:674-685`）；`active_exports` 计划可能超库存（`:860-863` TODO）。对自研：每一笔订单/交付都应有守恒校验（总库存 + 在途 ≠ 凭空生成），并写测试。
17. **运行期商人 loadout 靠一大堆魔法补丁**（`server/src/rtsim/tick.rs:57-105`：食物/配方最低库存、原料 ×10 万、金币截断、整体 ×0.1），说明“离线经济产出 → 实体物品”适配层脆弱；自研应让经济产出直接以“可交易物品清单/数量”导出，而不是靠临时常数拍平。
18. **`Good` 数量膨胀**：`Good` enum 里 `Territory(BiomeKind)/Terrain(BiomeKind)` 实际是“资源倾向”而非可交易物品，`GoodIndex` 又硬编码 24 长度；`TradePricing::good_from_name` 注释吐槽“Territory 等抽象商品居然挂在具体物品上”（`common/src/trade.rs:364-371` FIXME）。自研把“资源/商品/货币”分开建表，不要混在一个 enum 里。
19. **`world/src/civ/econ.rs` 是死代码**（模块头 `#![expect(dead_code)]`，`world/src/civ/mod.rs:4` 私有 `mod econ;` 无调用者）——参考实现时别把它当主经济。

### 8.3 worldsim / ECS 层

20. **`World::tick` 是空的**（`world/src/lib.rs:169-171`）：别指望 `World` 自己演化；所有运行期演化都在 rtsim/天气/持久化层。
21. **`WorldFile` 只存 alt/basement**（`sim/mod.rs:485-561`）：加载后所有河流/湖泊/群系/站点/经济都重新计算；噪声库版本、参数、顺序任何改动都会让同 seed 地图变化（`sim/mod.rs:520-527` 明确“不检测 map 失效”）。自研要么存全量结果，要么像 Veloren 一样固定并版本化生成算法（bulk 版本号 + 缓存）。
22. **`continent_scale_hack` 与 `grid_scale` 的耦合**：`scale` 同时影响大陆尺度、`grid_scale`、侵蚀步长缩放 `delta_t_scale`、河流形成频率 `mins_per_sec=1/scale²`（`sim/mod.rs:775-779,849-893`；`erosion.rs:243`）；源码 `FIXME: This is a hack!`（`sim/mod.rs:223-227`）。自研如调参要同时改所有依赖 scale 的公式，最好把缩放集中在配置派生函数里。
23. **`MapConfig`/`MapSample` 渲染与 `WorldSim` 路径耦合**（`sim/map.rs:73-291`）：地图缩略图要全图遍历所有 chunk 调 `ColumnGen::get`（`sim/mod.rs:1779-1806`，`// TODO: Parallelize again.` 在 `:1832`）——大图生成小地图是 O(n_chunks) 且部分串行，注意生成耗时。自研可在 worldgen 时顺手输出小地图，避免启动时重算。
24. **`SimChunk::get_biome` 阈值链硬编码**（`sim/mod.rs:2793-2824`），`savannah_hum_temp/taiga_hum_temp` 是局部数组；改群系需改代码而非数据。
25. **`Civs::generate` 的选址 10000 次随机采样 + `attempt(5)` 重试**（`civ/mod.rs:1571-1604,273-275`）在默认 1024×1024 图上耗时不可忽视；`find_site_loc` 的 FIXME 指出有 `close_to_one_of` 时应该从附近 chunk 采样而非全图随机（`:1567-1570`）。自研应加空间局部性。
26. **`Track` 与 `find_path` 的 A* 启发式可高估**：注释承认既有桥代价 1.0 覆盖多 chunk 时启发式可能非最优（`civ/mod.rs:1456-1461`）；对“路网最短路”要求严格的游戏应修正启发式或改用 Dijkstra。
27. **`ChunkStates` 的 `max_res` 在 `hook_load_chunk` 时写入**（`server/src/rtsim/mod.rs:196-198`）；`sys/terrain.rs:168-175` 只在 `terrain.insert` 返回 `None`（真新 chunk）时调 `hook_load_chunk`——即“已加载 chunk 被重新生成/热重载”不会刷新 `max_res`；`reload_chunks`（`server/src/cmd.rs`，未读）可能留下旧 `max_res` [推断]。自研注意 load/unload 钩子配对。
28. **Anchor 链禁止**（`server/src/lib.rs:938-977`）：实体 A 锚定实体 B 且 B 又锚定实体时会被强行删 `Anchor` 并在 debug 下 `panic!`；设计“挂载/载具/骑乘/绑定实体”时要保证锚定深度 ≤1。
29. **`to_delete` 的判定依据是“没有 `comp::Presence`”**（`server/src/lib.rs:986`）：Presence 是玩家专用组件；NPC 一旦所在区块卸载就会在同一个 tick 被删除并回写 `Simulated`。自研若引入“被玩家召唤/任务刷出的临时 NPC”，要用类似 `Anchor` 的机制保住它，否则玩家走远就消失。
30. **`TerrainPersistence` 是实验特性**（`server/src/lib.rs:403-421`：“may break, be disabled, or otherwise change under your feet at any time”）：Veloren 的方块修改默认**不持久化**，重进世界（重启服务器）方块回到生成态；只有玩家角色数据（SQLite `server/src/persistence/` + 71 个迁移）持久化。自研若需“玩家改地形永久保留”，必须自己做“区块 diff 持久化（像 Veloren 的 terrain_persistence 思路：按 chunk 存 changed blocks + apply_changes）”，或至少把玩家建造的持久实体化。
31. **`TimeScale` 不缩放 tick 计数与节流相位**（`common/state/src/state.rs:867-877`；`server/src/lib.rs:171-172` 注释“Note this doesn't account for dt”）：如果游戏有“暂停/加速”，所有 `tick % N` 的节流仍按墙钟 tick 走——加速 5× 时 rtsim AI 仍 3Hz（不是 15Hz），暂停时 `CleanUp` 等仍运行（但 dt=0 使数值不变）。自研若希望“加速即等比加速离屏模拟”，要把节流也改用累计游戏时间或让 `TimeScale` 进入 rtsim 的 phase 计算。
32. **无玩家在线时全图都在离屏模拟**：rtsim 的加载判定仅看 `ChunkStates`（由玩家 vd 驱动），因此**没有玩家在线或玩家在别处时所有 chunk 都未加载，全部 NPC 都在 `Simulated`**；这让“空服务器”时世界也能照常演化（`SimulateNpcs` 直线 + `NpcAi` 3Hz）——[推断] 自研单机版可照搬“无观察者时全图离屏模拟，只有镜头附近提升到 ECS”。

### 8.4 通用设计坑（来自 Veloren 文档注释与 TODO 汇总）

33. **不要假设不变式**：`rtsim/src/lib.rs:67-93` 列出 9 条“不能假设”的清单：对象/NPC 下 tick 可能消失、职业可变、位置可能跳变、载具可能无人驾驶、骑乘关系可能已失效、消息可能不被确认/接收、双向关系可能不对称等。自研 L2 所有按 ID 查找必须返回 `Option`/`ok_or`，在 `match None` 时静默跳过并继续（Veloren 的代码全都用 `if let Some(...) && let Some(...)` 链式守卫）；**禁止 unwrap/expect**（Veloren 少量 `expect` 都是“刚创建”的确定性场景）。
34. **稳定器优先**：文档哲学要求规则“以稳定为默认、带阻尼与硬上限防止失控”（`rtsim/src/lib.rs:95-118`：例如两派负情绪应有硬上限 `Sentiment::change_by(cap)`；经济里 EMA `smooth=0.8`、劳动力下限 `sum/1000`、价格 `2^(1-surplus/demand)` 天然有界）。自研在写任何反馈回路时先定钳制。

---

## 9. 未验证项与待核验清单

- **存档体积/性能数字**：仓库未提供默认 1024×1024 世界 `data.dat` 大小或 rtsim tick 耗时样本；`metrics` 只显示代码采样点，无实测数据。相关结论（如 300–2000 NPC 量级）是 [推断]。
- **`common.professions` RON 内容**：未在 `assets/` 中核对各职业的 `orders/products` 具体数值（本次仅在 `map_types.rs` 看到加载方式）；若需精确复现经济需读该资产。
- **`Calendar`**（`common/src/calendar.rs`）：只读了资源创建与使用点，未读实现细节（节日/事件如何影响 `Economy`/rtsim 的 `is_weekend` 本应基于它）。
- **`Spot` 生成与 `Spot::generate`**（`world/src/lib.rs:159`、`common/src/spot.rs`）：未深读生成算法与对商队/任务的影响（`get_nearest_spot` 依赖它）。
- **`airship_travel.rs`（2652 行）**：只读了调用点与 AI 头部，未读 Delaunay 航线生成与 `AirshipDockingApproach` 计算细节。
- **`server/src/cmd.rs` 管理命令**（如 `reload_chunks`、`kill_npcs`、`spawn` 如何与 rtsim 交互）：未读；`reload_chunks` 对 `ChunkStates` 的影响（第 27 条）属 [推断]。
- **`server/src/sys/entity_sync.rs`、`subscription.rs`**：未深读（主报告已覆盖其节流与 RegionMap 订阅）；本文 6.4 表格直接引用主报告结论并只复核了 `terrain.rs`。
- **`server/src/weather/`**：未读；天气如何写入 `WeatherGrid` 与 rtsim 的 `is_raining` 交互只确认了接口（`rtsim/src/rule/npc_ai/mod.rs:794`）。
- **`server/agent/src/behavior_tree` 细节**：只读了 `mod.rs` 的 `handle_rtsim_actions` 与 `action_nodes.rs` 的 `idle`/`Goto`/`GotoFlying` 片段，未读全部节点（主报告 4.4 已给出更高层梳理）。
- **`common/src/region.rs::tick` 的完整实现**：只读到签名与结构体，未逐行读 tick 的滞回细节（主报告已引 `REGION_LOG2=9`/`TETHER_LENGTH` 等）。
- **`server-cli/src/main.rs`** 主循环末尾 `clock.tick()` 精确行号未逐行确认（见 6.3）。

---

## 10. 一页纸结论（供主智能体/专题汇总直接摘用）

- **Veloren 离屏演化 = 生成期离线历史（地形侵蚀 + 文明选址 + 500 年经济）+ 运行期 rtsim 规则层（表驱动、非 ECS、事件驱动、10/30/32/100 tick 错峰）+ Loaded/Simulated 双态与 ChunkStates/ECS 双向同步**（`world/src/lib.rs:133-163`；`rtsim/src/lib.rs:56-65,199-209`；`server/src/rtsim/tick.rs:447-725`）。
- **NPC AI 的写法**是最值得抄的：`Action` 组合子（then/and_then/repeat/stop_if/interrupt_with/choose/seq）把“长时行为+打断+超时+随机”表达成可组合闭包；`Tree`/`Consider` 用 `max(base, override)` 优先级做可抢占决策；`with_important_priority` 让对话/任务在任意嵌套层级防打断（`rtsim/src/ai/mod.rs:150-424,656-739`；`rtsim/src/rule/npc_ai/util.rs:58`）。
- **调度三件套**：`(seed + tick) % N` 错峰、累计 `simulated_dt` + `discrete_chance(dt,p)` 保证 dt 无关、`std::mem::take` + `par_iter_mut` 并行（`rtsim/src/rule/npc_ai/mod.rs:97-190`；`rtsim/src/ai/mod.rs:89-96`）。
- **补员闭环**：死亡队列 `Death` + 配额 `TrackedPopulation::wanted_population` + 1 游戏日延迟 + 按阵营/房屋/物种适生地选点 + 5 日兜底（`rtsim/src/rule/architect.rs:27-252,421-615`；`rtsim/src/generate/mod.rs:26-82`）。
- **经济**：Lange-Lerner 价值迭代 `val=2^(1-surplus/demand)` + EMA 0.8、劳动力再配置带 1/1000 保底、缺料限制 `min(stock/demand)`、三步站间贸易（`world/src/site/economy/mod.rs:767-1169,352-765`；`context.rs:197-236`）；但**只在 worldgen 运行 2000 步（每步 90 游戏日）**，运行期是冻结快照，必须移植为运行期低频规则。
- **worldsim**：侵蚀（stream power + hillslope diffusion + 泥石流 + 土壤/基岩，`n_steps=100`）、多接收者汇流、`fill_sinks` 湖泊、`get_rivers` 按排水量算河宽流速、`SimChunk` 气候/群系、`Civs` 选址/`Track` 路网、`Spot`/waypoint（`world/src/sim/mod.rs:759-1717`；`world/src/sim/erosion.rs:219-360,699-811`）。
- **最需要自研改造的三点**：①经济接入运行期；②rtsim 事件队列化/确定性 RNG/增量清理网格；③地形/建筑持久化（Veloren 默认不持久化方块）。
