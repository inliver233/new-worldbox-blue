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
