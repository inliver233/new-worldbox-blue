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

`run` 逻辑（`tick.rs:478-725`）：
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
8. **生产**（`:956-1095`）：对 `direct_use_goods()`（不可储存商品，`decay_rate` 对应的 `!storable`，`cache.rs:52-86`）先把 `stocks[g]=0`；对每个职业 `l`：`(labor_productivity, limited_by) = min over input goods of (stocks_before[g]/demand[g]).min(1.0)`（缺料限制，`:980-999`）；按 `labor_productivity` 扣减投入库存 `stocks[g] -= used`（direct_use 不扣）、累加 `total_materials_cost += used * labor_values[g]`；商户职业处理贸易：`trade<0` 的商品从 `stocks` 扣除（若不够则按比例缩放 `orders` 中该商品的量并 `debug!("NEG STOCK")`，`:1023-1053`），`trade>0` 记入 `produced_goods`；然后 `yields[l] = labor_productivity * rate`、`stocks[stock] += labor_productivity * rate * workers`；`wages=1.0`，`total_labor_cost = workers * wages`，按产出比例做 `cost_weight` 分摊 `material_costs` 与 `total_labor_values`（`:1070-1094`）。
9. 全员消耗：`stocks[g] -= min(needed, available)`（`:1097-1103`）；`labor_values = total_labor_values / total_outputs`（若产量 >0.01，否则 None，`:1106-1113`）。
10. 库存衰减：`stocks[g] *= 1.0 - decay_rate(g)`（`:1116-1119`）；`replenish(dt)`：`stocks[g] = max(stocks[g], average_yield_per_chunk[g] * chunks)`（自然再生保底，`:272-278,1121-1122`）。
11. 人口（`:1124-1141`）：`NATURAL_BIRTH_RATE=0.05`、`DEATH_RATE=0.005`；仅当 `surplus[FOOD_INDEX] > 0.0` 时 `birth_rate=0.05` 否则 0；`pop += dt/DAYS_PER_YEAR * pop * (birth_rate - DEATH_RATE)`（`DAYS_PER_YEAR=12*DAYS_PER_MONTH=360`，`:28-29`）。
12. 计算 `unconsumed_stock = stocks - next_demand`（`:1146-1168`）。

### 4.3 跨站贸易三步

- **规划** `plan_trade_for_site`（`:352-573`）：`missing_goods = surplus<0 且非 Transportation` 按价值降序；`extra_goods = surplus>0` 加 `Coin=stocks[Coin]`；对每个邻居按 `last_values/last_supplies` 计算“用余货支付的价格比”排序；对每个缺口商品按邻居报价升序买 `buy_target = min(amount, supply)`，运输消耗 `transportation_effort(g)`（来自 `common.economy.trading_goods` RON，`cache.rs:42-93`，缺省 1.0）：`collect = buy_target*effort`，若超 `collect_capacity` 则按余量缩减并记入 `potential_trade`；支付环节从 `good_payment[neighbor]`（按 `last_val/self.values` 比值排序的余货）逐个用 `amount2 = min(extra, balance/price2)` 抵扣，运输回程 `dispatch = amount2*effort2` 受 `dispatch_capacity` 约束；`balance -= amount2*price2`、`extra_goods[g2] -= amount2`、`neighbor_orders[g2] -= amount2`；未付清的 `balance/price` 从 `buy_target` 扣回；`amount -= buy_target`。生成 `TradeOrder{customer: site_id, amount: neighbor_orders}` 存到 `self.orders[neighbor]`（`o.len() < 100` 防溢出，`:546`）。最后 `result[Transportation] = -(transportation_capacity - min(collect,dispatch) + max(missing_collect,missing_dispatch))`。
- **撮合** `trade_at_site(site_id, orders, deliveries)`（`:576-720`）：先算本站 `next_demand` 与 `order_stock_ratio[g] = total_orders[g] / (stocks[g]-next_demand[g])`（仅 `stocks>demand` 的商品有值，`Some`，`:600-614`）；`prices[g] = values[g].unwrap_or(0).max(MINIMUM_PRICE=0.1)`；对每个 `TradeOrder`：把正数（客户要买的商品）按本站价格**升序**“先卖低价值品”，把负数（客户拿来换的商品）按价格**降序**“先买高价值品”；`allocated_amount = amount / max(order_stock_ratio[g], 1.0)`（库存越紧张分到越少）；用客户拿来换的 `sorted_buy` 商品逐项抵 `balance`，`stocks[g2] += amount2`，`balance -= amount2*price2`；`paid_amount = min(allocated_amount - balance/price, stocks[g])`；从库存扣 `paid_amount` 记入 `good_delivery[g]`；未用完的 `sorted_buy` 负量作为“退回未售出” `good_delivery[g] += -amount`；生成 `TradeDelivery { supplier: site_id, prices, supply, amount: good_delivery }` push 到 `deliveries[customer]`（`:690-714`）。代码里有 `info!("BUG ...")` 防御性日志（`:674-685`）与注释 `TODO: rework using unconsumed_stock`（`:584`）。
- **收件**：`context.rs::tick` 一开始把 `index.trade.deliveries.drain()` 分发给各站 `economy.deliveries`（`context.rs:198-208`）；各站在下一步 `collect_deliveries` 入账。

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
