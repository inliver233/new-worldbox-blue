# 16-veloren 详实附录（APPENDIX）

> 与 `REPORT.md` 配套：本附录集中给出字段表、参数表、公式/伪代码、端到端调用链、证据锚点索引、术语速查和待核验项。锚点相对 `repos/16-veloren/`，commit `d193e7ddfbada636fdba36e3c854a58d77318f66`。

## A. 核心数据结构字段表

### A.1 `rtsim::data::Data`（持久根，`rtsim/src/data/mod.rs:37-70`）

| 字段 | 类型 | 语义 | 布局/容器与选型 |
|---|---|---|---|
| `version` | `u32` | 存档版本，`#[serde(default)]`（缺省 0）；常量 `CURRENT_VERSION=11` | 标量；只用于"硬清空"判定（`:32-37`） |
| `nature` | `Nature` | 每 chunk 资源丰度修正因子 | `Grid<Chunk>`，`Chunk{ res: EnumMap<TerrainResource,f32> }`；`EnumMap` 定长数组，按资源枚举索引（`rtsim/src/data/nature.rs:14-16,42-66`） |
| `actors` | `Actors` | 全部 NPC 与玩家角色 | `DenseSlotMap<ActorId, Actor>`（slotmap 代际 key，迭代快、按 ID 查 O(1)）+ `ActorLinks` + `#[serde(skip)] actor_grid: Grid<GridCell>`（`rtsim/src/data/actor.rs:775-795`） |
| `sites` | `Sites` | rtsim 站点表；1:1 挂 world site | `DenseSlotMap<SiteId, Site>` + 非持久 `world_site_map: HashMap<Id<WorldSite>, SiteId>`（`rtsim/src/data/site.rs:15-54,73-89`） |
| `factions` | `Factions` | 阵营 | `DenseSlotMap<FactionId, Faction>`（`rtsim/src/data/faction.rs:10-33`） |
| `reports` | `Reports` | 可传播事件 | `DenseSlotMap<ReportId, Report>`（`rtsim/src/data/report.rs:65-80`） |
| `architect` | `Architect` | 死亡队列 + 启动重算的人口/目标人口 | `deaths: VecDeque<Death>`（FIFO 延迟重生）；`population/wanted_population: Population(EnumMap<TrackedPopulation,u32>)` 标 `#[serde(skip)]`（`rtsim/src/data/architect.rs:91-158`） |
| `quests` | `Quests` | 护送/快递任务 | slotmap（`rtsim/src/data/quest.rs`） |
| `tick` | `u64` | rtsim tick 计数（错峰/存在性判定用） | 标量 |
| `time_of_day` | `TimeOfDay` | 游戏内时刻（秒） | 标量；每 tick 由服务器覆盖（`server/src/rtsim/tick.rs:514-518`） |
| `should_purge` | `bool` | 为 true 时加载后丢弃并重新生成 | 标量（`server/src/rtsim/mod.rs:67-74`） |
| `airship_sim` | `AirshipSim` | 航线分配与飞行员；不持久化 | `#[serde(skip)]`；`DHashMap<ActorId,(usize,usize)>` + `DHashMap<usize,Vec<ActorId>>`（`rtsim/src/data/airship.rs:14-24`） |

序列化：`rmp_serde::decode::from_read` / `encode::write_named`（MessagePack，保留字段名）（`rtsim/src/data/mod.rs:99-113`）；`rugged_ser_enum_map` 省略等于默认值的项（`:122-166`）。`Data::prepare()` 目前只调用 `self.quests.prepare()`（`:119`）。

### A.2 `Actor` / `Npc` / `Controller`（`rtsim/src/data/actor.rs`）

| 结构 | 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|---|
| `Actor`（`:315-342`） | `kind` | `ActorKind::{Npc(Npc), Character(Character)}` | 区分 NPC 与玩家 | `Character{id: CharacterId, last_present_at: Option<u64>}`（`:299-305`） |
| | `seed` | `u32` | 确定性种子：名字、外观、tick 错峰、情绪清理错峰、作息偏移 | 由 `RandomPerm::new(seed.wrapping_add(perm))` 使用（`:527-544`） |
| | `wpos` | `Vec3<f32>` | rtsim 权威世界坐标（离屏时由 `SimulateNpcs` 推进） | 加载时与 ECS `Pos` 双向同步 |
| | `dir` | `Vec2<f32>` | 朝向 | 由移动方向更新 |
| | `body` | `comp::Body` | 体型/种属；决定速度、飞行高度、过水限制 | 从配置/生成时确定 |
| | `role` | `Role` | `Civilised(Option<Profession>)/Wild/Monster/Vehicle` | 决定行为树分支与敌我 |
| | `home` | `Option<SiteId>` | 所属站点 | 站点 `population: HashSet<ActorId>` 同步维护 |
| | `faction` | `Option<FactionId>` | 阵营 | 重生时优先同阵营站点 |
| | `presence` | `Option<Presence{health_fraction: f32}>` | `None`=不在世界/下线；`<=0` 视为死亡 | 玩家离线由 `SyncNpcs` 置 None（`rtsim/src/rule/sync_npcs.rs:148-157`） |
| | `chunk_pos` / `current_site` / `mode` | `Option<Vec2<i32>>` / `Option<SiteId>` / `SimulationMode` | 运行期缓存；`mode∈{Simulated,Loaded}` | 均 `#[serde(skip)]`（`:331-341`） |
| `Npc`（`:277-297`） | `known_reports` | `HashSet<ReportId>` | 已知流言 | 持久 |
| | `personality` | `Personality` | 大五人格 5×u8（传染/说法/行为阈值） | 持久；`common/src/rtsim.rs:64-204` |
| | `sentiments` | `Sentiments{ map: HashMap<Target, Sentiment{i8}> }` | 对 Actor/Faction 的态度 | 持久；容量上限 128（NPC）/1024（阵营） |
| | `job` | `Option<Job>` | `Hired(ActorId, Time)` / `Quest(QuestId)` | 持久；每轮由 `Controller.reset` 恢复进 controller |
| | `controller` / `inbox` / `brain` | `Controller` / `VecDeque<NpcInput>` / `Option<Brain>` | 本轮意图、输入消息、行为树对象 | 全 `#[serde(skip)]`；`Actor::clone` 也故意清空（`:362-394`） |
| `Controller`（`:65-83`） | `actions` | `Vec<NpcAction>` | 给 ECS 的一次性动作（Say/Attack/Dialogue/Msg） | `NpcAction` 定义见 `common/src/rtsim.rs:253-266` |
| | `activity` | `Option<NpcActivity>` | 持续活动：`Goto(Vec3,f32)`、`GotoFlying(Vec3,f32,Option<f32>,Option<Dir>,FlightMode)`、`Gather(&'static [TerrainResource])`、`HuntAnimals`、`Dance/Cheer/Sit/Talk` | `common/src/rtsim.rs:235-248` |
| | `new_home` / `look_dir` / `job` / `quests_to_create` | 若干 | 意图副作用，由 `SimulateNpcs` 消费 | `new_home: Option<Option<SiteId>>` 三态 |
| | `current_airship_pilot_leg` | `Option<(usize, AirshipFlightPhase)>` | 飞艇当前航段/阶段 | 注释标明临时字段待迁入 Job |
| `Brain`（`:273-275`） | `action` | `Option<Box<dyn Action<(), !>>>` | 永不完成的循环行为树 | 每轮 `think().repeat().with_state(DefaultState)` 惰性创建 |
| `Actors`（`:775-834`） | `actors` / `mounts` / `actor_grid` | `DenseSlotMap` / `ActorLinks` / `Grid<GridCell>` | 主表、骑乘链接、chunk 级空间索引 | `ActorLinks` 用 `links: DenseSlotMap<MountId,ActorLink>`+`mount_map: SecondaryMap<ActorId,Riders>`+`rider_map: HashMap<ActorId,MountId>`（`:582-604`） |
| `GridCell`（`:577-580`） | `actors` | `Vec<ActorId>` | 每 chunk 的 actor 列表 | `nearby()` 查 3×3 chunk（`LOCALITY`） |

### A.3 `Economy` 与相关（`world/src/site/economy/mod.rs:69-112,33-60`）

| 字段 | 类型 | 语义 | 容器 |
|---|---|---|---|
| `pop` | `f32` | 人口 | 标量 |
| `population_limited_by` | `GoodIndex` | 限制人口的商品 | 默认哨兵 |
| `stocks` | `GoodMap<f32>` | 各商品库存（可存部分） | `[f32; 24]` |
| `surplus` | `GoodMap<f32>` | `supply + stocks - demand` | 同上 |
| `marginal_surplus` | `GoodMap<f32>` | `supply - demand` | 同上 |
| `unconsumed_stock` | `GoodMap<f32>` | `stocks - next_demand`（供商人/贸易） | 同上 |
| `values` | `GoodMap<Option<f32>>` | 本地"价值"（≈价格），`None` 表示无意义/越界 | 同上 |
| `last_exports` / `active_exports` | `GoodMap<f32>` | 上轮已出口 / 本轮在途 | 同上 |
| `labor_values` | `GoodMap<Option<f32>>` | 单位商品的劳动价值 | 同上 |
| `material_costs` | `GoodMap<f32>` | 生产材料成本 | 同上 |
| `labors` | `LaborMap<f32>` | 各职业劳动力占比（≈和 1.0） | `Vec<f32>` 长度=职业数 |
| `yields` / `productivity` | `LaborMap<f32>` | 每工人单位时间产出 / 投入满足率（0..1） | `Vec<f32>` |
| `limited_by` | `LaborMap<GoodIndex>` | 限制该行业生产的商品 | `Vec<GoodIndex>` |
| `natural_resources` | `NaturalResources{ per_area: Vec<AreaResources>, chunks_per_resource, average_yield_per_chunk }` | 距站点不同距离箱的资源统计 | `per_area` 为 Vec，索引 `distance_squared>>16` min 64（`:280-312`） |
| `neighbors` | `Vec<NeighborInformation{id, last_values, last_supplies}>` | 贸易邻站 + 上轮价格/供给快照 | Vec |
| `orders` | `DHashMap<Id<Site>, Vec<TradeOrder{customer, amount: GoodMap<f32>}>>` | 出站订单（每目标一列表，上限 100 条防溢出） | HashMap |
| `deliveries` | `Vec<TradeDelivery{supplier, amount, prices, supply}>` | 本站收到的交割 | Vec |

`TradeInformation{ orders: DHashMap<Id<Site>, Vec<TradeOrder>>, deliveries: DHashMap<Id<Site>, Vec<TradeDelivery>> }` 挂在 `world::Index.trade`（`world/src/site/economy/mod.rs:46-50`；`world/src/index.rs:18-28`）。

### A.4 世界底盘 `SimChunk` / `WorldSim`（`world/src/sim/mod.rs`）

| 结构 | 字段 | 类型 | 语义 |
|---|---|---|---|
| `SimChunk`（`:2503-2528`） | `chaos` | `f32` | 地形混乱度（[0.12,1.32]），影响高度与悬崖 |
| | `alt` / `basement` / `water_alt` | `f32` | 地表/基岩/水面高度（已含 `sea_level=140`） |
| | `downhill` | `Option<Vec2<i32>>` | 下游 chunk 中心世界坐标（`None`=海洋边界） |
| | `flux` | `f32` | 汇流面积（drainage） |
| | `temp` / `humidity` | `f32` | 温度/湿度（约 -1..1） |
| | `rockiness` / `tree_density` / `surface_veg` / `spawn_rate` | `f32` | 岩石度、树密度、地表植被、刷怪率 |
| | `forest_kind` | `ForestKind` | 森林类型（Pine/Mangrove/Acacia/Birch/Redwood/Baobab/Frostpine/Palm/Dead…） |
| | `river` | `RiverData` | 河流/湖泊/海洋数据（见 A.5） |
| | `sites` / `place` / `poi` | `Vec<Id<Site>>` / `Option<Id<Place>>` / `Option<Id<PointOfInterest>>` | 站点/地名/兴趣点引用 |
| | `path` | `(Way, Path)` | 最近道路与局部路径信息（`world/src/layer/mod.rs:33-80`） |
| | `cliff_height` / `spot` / `contains_waypoint` | `f32` / `Option<Spot>` / `bool` | 悬崖高度、景点、是否含 waypoint |
| `WorldSim`（`:679-694`） | `seed` / `map_size_lg` / `max_height` / `chunks: Vec<SimChunk>` / `_locations` / `gen_ctx: GenCtx` / `rng: ChaChaRng` / `calendar` | — | 全图 AoS 线性数组；`map_size_lg` 默认 (10,10) 即 1024×1024 chunk |

### A.5 `RiverData`（`world/src/sim/erosion.rs:152-187`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `velocity` | `Vec3<f32>` | 流速（m/分钟；x,y 水平、z 垂直） |
| `spline_derivative` | `Vec2<f32>` | 河道样条在该 chunk 的导数，用于平滑绘制/切线 |
| `river_kind` | `Option<RiverKind>` | `Ocean` / `Lake{ neighbor_pass_pos: Vec2<i32> }` / `River{ cross_section: Vec2<f32> }`（`:94-119`） |
| `neighbor_rivers` | `Vec<u32>` | 邻近过境河流的 chunk 索引 |

### A.6 `State` / `Agent` / `RtSimController` / `RegionMap` / `Astar`

| 结构 | 字段 | 类型 | 说明 |
|---|---|---|---|
| `State`（`common/state/src/state.rs:135-140`） | `ecs` / `thread_pool` / `dispatcher` | `specs::World` / `Arc<rayon::ThreadPool>` / `SendDispatcher<'static>` | 系统必须 `Send`（`try_into_sendable`，`:254-257`） |
| `Agent`（`common/src/comp/agent.rs:632-655`） | `rtsim_controller` | `RtSimController` | 宏观意图（`activity`/`actions`/`personality`/`heading_to`/`look_dir`，`common/src/rtsim.rs:215-223`） |
| | `rtsim_outbox` | `Option<VecDeque<NpcInput>>` | 回传 rtsim 的消息（Report/Interaction/Dialogue/Msg） |
| | `target` / `chaser` / `behavior` / `psyche` / `inbox` / `timer` / `awareness` / `stay_pos` / `multi_pid_controllers` / `mark` | — | 在场微观 AI 状态；`inbox: VecDeque<AgentEvent>` |
| `RegionMap`（`common/src/region.rs:74-115`） | `regions: IndexMap<Vec2<i32>, Region>` / `tracked_entities: BitSet` / `entity_to_region: Vec<Vec2<i32>>` | — | `Region{bitset: specs::BitSet, events: Vec<RegionEvent>}`；key=`pos >> 9`（512 方块） |
| `Astar<S,H>`（`common/src/astar.rs:101-111`） | `iter` / `max_iters` / `max_cost` / `potential_nodes: BinaryHeap<PathEntry<S>>` / `visited_nodes: HashMap<S, NodeEntry<S>, H>` / `closest_node: Option<(S,f32)>` | — | 分帧可中断；`NodeEntry{came_from: S, cost: f32}` |
| `RtSim`（`server/src/rtsim/mod.rs:33-38`） | `file_path` / `last_saved` / `state: RtState` / `save_thread: Option<(Sender<Data>, JoinHandle)>` | — | `ChunkStates(Grid<Option<LoadedChunkState{max_res: EnumMap<TerrainResource,usize>}>>)`（`:374-379`） |

## B. 关键常量与参数表

### B.1 时间/调度

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| `TPS` | `30` | `server-cli/src/main.rs:49` | 服务器目标 tick/秒 |
| `MAX_DELTA_TIME` | `1.0`（秒） | `common/state/src/state.rs:57` | `DeltaTime` 上限，超出进入时间滞后 |
| `SMOOTH_WEIGHT` | `0.05` | `common/src/clock.rs:48` | Clock 统计 EMA 权重 |
| `NUDGE_RATE` | `0.05` | `common/src/clock.rs:51` | 游戏时间向真实时间缓动比例 |
| `MAX_GAME_DT` | `1.0/5.0=0.2`（秒） | `common/src/clock.rs:53` | 单步 game dt 上限 |
| `SIMULATED_TICK_SKIP` | `10` | `rtsim/src/rule/npc_ai/mod.rs:97` | 离屏 NPC AI 跳帧数（按 `(seed+tick)%10`） |
| `ARCHITECT_TICK_SKIP` | `32` | `rtsim/src/rule/architect.rs:27` | 补员规则跳帧数 |
| `MIN_SPAWN_DELAY` | `86400.0`（秒=1 游戏日） | `rtsim/src/rule/architect.rs:29` | 死亡后最短重生延迟；5 倍后允许任意地点重生（`:586`） |
| `RESPAWN_ATTEMPTS` | `30` | `rtsim/src/rule/architect.rs:32` | 按物种过滤选 chunk 的尝试次数 |
| `REPLENISH_TIME` | `3600.0`（秒） | `rtsim/src/rule/replenish_resources.rs:9` | 资源全量恢复目标时长 |
| `REPLENISH_PER_TICK` | `8192` | `rtsim/src/rule/replenish_resources.rs:15` | 每 tick 轮转处理的 chunk 数 |
| `NPC_SENTIMENT_TICK_SKIP` / `NPC_CLEANUP_TICK_SKIP` / `FACTION_CLEANUP_TICK_SKIP` / `SITE_CLEANUP_TICK_SKIP` | `30` / `100` / `30` / `30` | `rtsim/src/rule/cleanup.rs:6-9` | 清理/衰减错峰 |
| `DECAY_TIME_FACTOR` | `2500.0` | `rtsim/src/data/sentiment.rs:14` | 情绪衰减速度因子（越大越慢） |
| `FACTION_MAX_SENTIMENTS` / `NPC_MAX_SENTIMENTS` | `1024` / `128` | `rtsim/src/data/sentiment.rs:9-10` | 情绪映射容量 |
| 对话兜底超时 | `600.0`s（10 分钟） | `rtsim/src/rule/npc_ai/util.rs:49` | `do_dialogue` 防软锁 |
| 问题等待超时 | `60.0`s | `rtsim/src/rule/npc_ai/util.rs:121` | `ask_question` |
| 陈述 ACK 超时 | `30.0`s（先等 1.5s） | `rtsim/src/rule/npc_ai/util.rs:152,177` | `say_statement_with_gift` |
| 对话响应窗口 `REPORT_RESPONSE_TIME` | `300.0`s | `rtsim/src/rule/npc_ai/mod.rs:1256` | 目击报告后的喊话时效 |
| `AIRSHIP_PROGRESS_UPDATE_INTERVAL` | `5.0`s | `rtsim/src/rule/npc_ai/airship_ai.rs:40` | 飞艇进度公告间隔 |
| rtsim 保存间隔 | `60`s | `server/src/rtsim/tick.rs:540-542` | `last_saved.elapsed() > 60s` |
| 角色持久化调度 | `10`s | `server/src/lib.rs:462` | `PersistenceScheduler::every` |
| 区块卸载扫描 | 每 `16` tick 扫 `1/16` | `server/src/sys/terrain.rs:329,352` | `k.x%4 + (k.y%4)*4 == tick` |
| 资源区块生成取消等待注释 | 最多约 `3`s | `server/src/chunk_generator.rs:70-73` | FIXME 多客户端只通知首个 |
| 世界存档/读档 | 读档后 `OnSetup` 对账 | `rtsim/src/rule/migrate.rs:21-205` | 启动一次性 |

### B.2 空间/流式加载/网络

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| `TERRAIN_CHUNK_BLOCKS_LG` | `5` | `common/src/terrain/mod.rs:46` | chunk 水平 32×32 方块 |
| `DEFAULT_WORLD_CHUNKS_LG` | `(10,10)` | `world/src/sim/mod.rs:88-93` | 默认 1024×1024 chunk（约 32768×32768 方块） |
| `MIN_VD` | `6`（chunk） | `server/src/lib.rs:169` | 服务端对每个玩家至少加载的半径，防视距作弊 |
| `UNLOAD_THRESHOLD` | `2`（chunk） | `server/src/sys/terrain.rs:676` | 防跨边界抖动 |
| `MAX_VD` | `1<<7=128`（chunk） | `server/src/sys/terrain.rs:672` | 硬上限防溢出 |
| `REGION_LOG2` / `REGION_SIZE` / `TETHER_LENGTH` | `9` / `512` 方块 / `16` 方块 | `common/src/region.rs:51,62-64` | Region=16×16 chunk；跨区滞回 |
| `ZONE_SIZE` | `32`（chunk） | `common/src/lod.rs:7` | LOD zone=1024 方块 |
| `MAX_BLOCK_CACHE` | `64_000_000`（方块） | `server/src/terrain_persistence.rs:23` | 实验性地形持久化 LRU 上限 |
| 实体同步距离分频 | `>500²:32, >300²:16, >200²:8, >120²:6, >64²:3, >24²:2, else 1`（tick） | `server/src/sys/entity_sync.rs:282-296` | 距离为平方世界单位；`tick+entity.id()` 错峰 |
| 慢作业全局上限 | `num_cpu/2 + num_cpu/4`（≥1） | `common/state/src/state.rs:409-412` | 初始 `SlowJobPool` 全局并发 |
| 慢作业分类上限 | `CHUNK_GENERATOR: n/2+n/4`、`CHUNK_SERIALIZER: n/2`、`CHUNK_DROP/RTSIM_SAVE/WEATHER: 1` | `server/src/lib.rs:422-429` | 按名限流 |
| 实体同步/区块 channel 容量 | `10_000` | `server/src/lib.rs:433-438` | `crossbeam_channel::bounded::<SerializedChunk>` |
| `SAFE_ZONE_RADIUS` | `200.0` | `server/src/sys/terrain.rs:54` | 安全区半径（terrain 模块常量） |

### B.3 世界生成/侵蚀/河流/群系

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| `sea_level` / `mountain_scale` | `140.0` / `2048.0` | `world/src/config.rs:61-62` | 海平面与山高比例尺 |
| 温度阈值 | `snow_temp=-0.8, temperate=-0.4, tropical=0.4, desert=0.8` | `world/src/config.rs:64-67` | 群系与蒸发 |
| 湿度阈值 | `desert_hum=0.15, forest_hum=0.5, jungle_hum=0.75` | `world/src/config.rs:69-71` | 群系判定 |
| `rainfall_chunk_rate` | `1/(512*32*32)` | `world/src/config.rs:73` | 每 m² 每（模拟）分钟降雨（约地球年均 1m/年） |
| `river_roughness` | `0.06125` | `world/src/config.rs:74` | 河道能量损失经验系数 |
| `river_max_width` / `river_min_height` / `river_width_to_depth` | `2.0` / `0.25` / `8.0` | `world/src/config.rs:75-77` | 河流宽度/最小显示高/宽深比 |
| `GenOpts` 默认 | `x_lg=10,y_lg=10,scale=2.0,erosion_quality=1.0,map_kind=Square` | `world/src/sim/mod.rs:147-165` | 地图规模与侵蚀质量 |
| `max_erosion_per_delta_t` | `64.0 * delta_t_scale(1.0)` | `world/src/sim/mod.rs:889-890` | 每步最大抬升 |
| `n_steps` | `(100.0 * erosion_quality) as usize` | `world/src/sim/mod.rs:891` | 侵蚀步数（默认 100） |
| 侵蚀 `q` / `q_` / `k_da` | `0.2` / `1.5` / `2.5 * k_da_scale(q)` | `world/src/sim/erosion.rs:744-750` | 泥石流面积/指数/系数 |
| `theta_func`（SPL 凹度） | `0.4` | `world/src/sim/mod.rs:1146` | 固定 |
| `kf`（河道可蚀性） | 陆地 `1e-6`、海洋 `1e-4`（×scale） | `world/src/sim/mod.rs:1154-1166` | 陆地与海洋分支 |
| `kd`（坡面扩散） | `1e-2/4`（×scale） | `world/src/sim/mod.rs:1174-1182` | 海陆同值 |
| ε₀（裸岩产量） | 陆地 `((1-ustrength)*(2.078e-3-5.3e-5)+5.3e-5)/4`，海洋 `2.078e-3/4` | `world/src/sim/mod.rs:1207-1256` | 按岩石强度插值 |
| α（土壤衰减） | `ustrength*(4.2e-2-1.6e-2)+1.6e-2` | `world/src/sim/mod.rs:1309` | 按岩石强度插值 |
| `g_func`（沉积） | `1.0`（保证收敛 G≤1） | `world/src/sim/mod.rs:1184-1200` | — |
| 抬升 `uplift_fn` | `erosion_factor(height) * max_erosion_per_delta_t` | `world/src/sim/mod.rs:1312-1330` | 与 `(alt-0.5)^2` 相关 |
| 河流 `mins_per_sec` | `1/(continent_scale_hack^2)` | `world/src/sim/erosion.rs:243` | 默认 scale=2 时 1/4；控制成河频率 |
| 温度/湿度合成权重 | temp `[1.0,2.0,1.0]`（temp_noise, 1-alt, rock）；humid `[1.0,1.0,0.75]`（base, flux, 1.0） | `world/src/sim/mod.rs:2579-2595` | `cdf_irwin_hall` 加权 |
| 沙丘/土壤起伏 | `DUNE_SCALE=24.0,DUNE_LEN=96.0,SOIL_SCALE=16.0` | `world/src/sim/mod.rs:2708-2724` | 短地质时间尺度微地形 |
| 群系阈值 | `alt>500 && chaos>0.3 && tree_density<0.6 → Mountain`；`tree_density>0.65 && humidity>0.65 && temp>0.45 → Jungle`；savannah `[0.05..0.55, 0.3..1.6]`；taiga `[0.2..1.4, -0.7..-0.3]`；`tree_density>0.4 → Forest` | `world/src/sim/mod.rs:2793-2824` | `get_biome` |
| `DEFAULT_WORLD_CHUNKS_LG`/地图缓存 | `world.map.veloren_0_18_0_0`，seed `130626853` | `world/src/sim/mod.rs:580-586` | 默认地图资产与群系种子 |
| 文明初始数 | `(3 << (x+y)) >> 16`，默认 48 | `world/src/civ/mod.rs:34-42` | — |
| 区块 z-cache 边框 | `grid_border=4`（→40×40 采样生成 32×32） | `world/src/lib.rs:354-358` | 防止层依赖越界 |

### B.4 经济

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| `DAYS_PER_MONTH` / `DAYS_PER_YEAR` | `30` / `360` | `world/src/site/economy/mod.rs:28-29` | 经济时间单位 |
| `TICK_PERIOD` | `3*30=90` 天 | `world/src/site/economy/context.rs:37` | 每 3 个月一步 |
| `HISTORY_DAYS` | `500*360=180000` 天 | `world/src/site/economy/context.rs:38` | 2000 步历史 |
| `INTER_SITE_TRADE` / `GENERATE_CSV` | `true` / `false` | `world/src/site/economy/mod.rs:27,30` | 开关 |
| `MINIMUM_PRICE` / `STARTING_COIN` | `0.1` / `1000.0` | `world/src/site/economy/mod.rs:161-162` | 最低价与初始币量 |
| 价值平滑 `smooth` | `0.8` | `world/src/site/economy/mod.rs:900,946` | EMA 系数（老值权重） |
| 价值公式 | `val = 2^(1 - old_surplus/demand)` | `world/src/site/economy/mod.rs:899` | 超 (0.001,1000) 置 None |
| 劳动下限 | `labor_ratio_sum/1000` | `world/src/site/economy/mod.rs:952` | 防行业死锁 |
| 自然生育/死亡 | `NATURAL_BIRTH_RATE=0.05` / `DEATH_RATE=0.005`（每年） | `world/src/site/economy/mod.rs:1125-1126` | 仅食物 surplus>0 时出生 |
| `GoodIndex::LENGTH` | `24` | `world/src/site/economy/map_types.rs:25-56` | 固定商品槽位 |
| 订单列表上限 | `100` | `world/src/site/economy/mod.rs:546` | 防无界增长 |
| 贸易 `MIN_SELL_PRICE` | `1.0` | `world/src/site/economy/mod.rs:372` | 邻站买价阈值 |
| 站点经济开关 | `SiteKind::should_do_economic_simulation` | `world/src/site/mod.rs:161,231-233` | 仅聚落类站点参与 |

### B.5 寻路/AI/杂项

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| rtsim 站内 A* 迭代 | `ASTAR_ITERS=1000` | `rtsim/src/rule/npc_ai/movement.rs:5` | 4 邻接 tile |
| rtsim 站间 A* 迭代 | `250` | `rtsim/src/rule/npc_ai/movement.rs:102,119` | 站点图 |
| 体素 A* `max_iters` / 每帧 poll | `500/5,000/25,000/75,000`；`250/400/500/750` | `common/src/path.rs:1035-1065` | 按 `PathLength` 四档 |
| 方向/跳跃惩罚 | `+last_dir_count*0.01`；`+2.0*(dz+1).max(0)` | `common/src/path.rs:875-883` | 让路径更直、少跳 |
| `Chaser` 缓存状态 | `MAX_CACHED_STATES=10` | `common/src/path.rs:513` | — |
| 优先级常量 | `PRIORITY_URGENT=100, IMPORTANT=50, CASUAL=0` | `rtsim/src/ai/mod.rs:656-658` | `choose` 抢占 |
| 默认社交/回家计时 | `every_range(15.0..30.0)`；`every_range(400.0..2000.0).chance(0.5)` | `rtsim/src/rule/npc_ai/mod.rs:136-141` | `DefaultState` |
| `WALKING_SPEED` | `0.35` | `rtsim/src/rule/npc_ai/mod.rs:744` | 慢走系数 |
| 社交/闲逛时长 | 广场停留 `30..90`s；冒险者访站 `3 分钟`/商人 `15 分钟`；竞技场/酒馆 `100..300`s；海盗劫掠 `60..120`s | `rtsim/src/rule/npc_ai/mod.rs:595-601,888,923,495,553` | 日常节奏 |
| 情绪变化量 | 受伤 `-0.1`/治疗 `+0.05`/被救 `+0.3`；目击杀普通人 `-0.75`、杀敌人 `+0.25`；偷窃 `-0.2` | `rtsim/src/rule/simulate_npcs.rs:58-83`；`rtsim/src/rule/npc_ai/mod.rs:1351-1409` | 硬编码（TODO） |
| 报告记忆 | 谋杀 15 天 / 死亡 5 天 / 偷窃 1.5 天 | `rtsim/src/data/report.rs:33-46` | 报告过期 |
| 流言推送半径 | 死亡 32 / 偷窃 24 / 敌人检索 24 | `rtsim/src/rule/report.rs:23,53`；`rtsim/src/rule/npc_ai/mod.rs:1488` | `nearby` 3×3 chunk |
| `CURRENT_VERSION` | `11` | `rtsim/src/data/mod.rs:37` | rtsim 存档格式版本 |
| `MAX_ITEMS`?（无） | — | — | 无此项 |
| `RTSIM_NOLOAD` / `RTSIM_IGNORE_VERSION` / `VELOREN_RTSIM` / `VELOREN_TERRAIN` | 环境变量 | `server/src/rtsim/mod.rs:51,56,141`；`server/src/terrain_persistence.rs:45-46` | 运维开关 |
| 经济 CSV 输出 | `GENERATE_CSV=false` 默认关闭 | `world/src/site/economy/mod.rs:30,1280-1291` | 调试用 |
| 单次事件/命令 | `/npc_info` 等 | `server/src/cmd.rs` | 仅检索 |

## C. 核心算法伪代码/公式（≥3 段）

### C.1 地形侵蚀（Stream Power Law + 泥石流/坡面扩散 + 土壤双层）

来源：`world/src/sim/erosion.rs:699-750,2522-2590`；`world/src/sim/mod.rs:849-893,1101-1330`；注释给出的物理式见 `world/src/sim/erosion.rs:756-789`。

```
# 每次 do_erosion 的输入：oldh(alt), oldb(basement), n=1, theta=0.4, m=theta*n,
# kf（陆 1e-6 / 海 1e-4）, kd（1e-2/4）, epsilon_0(岩石强度插值)/4, alpha(岩石强度插值),
# g=1.0, uplift(x, y), dt = max_uplift/1e-3, max_uplift = 64*delta_t_scale(1)
for step in 0..n_steps(=100*erosion_quality):
    # 1) 汇流面积（多流向）
    area[i] = 1.0                       # base_area
    for i in mstack (按高程降序):
        for (k, r) in mrec_downhill(i): area[r] += area[i] * mwrec[i][k]

    # 2) 河流下切：SPL  ∂h/∂t ∝ -kf * area^m * slope^n
    #    坡面扩散：∂h/∂t ∝ kd * ∇²h
    #    泥石流沉积：梯度受 q=0.2 / q_=1.5 控制（k_da = 2.5*k_da_scale(q)）
    #    土壤/基岩： -∂z_b/∂t = ε₀ * exp(-α H)   （H=法向土层厚度）
    for i in 陆地:
        h[i] += dt * ( uplift[i]
                       - kf[i] * area[i]^m[i] * max(slope(i), 0)^n[i]
                       + kd[i] * laplacian(h, i)
                       + debris_flow_deposition(i, q, q_)
                       - soil_production(ε₀[i], α[i], H[i]) )
        clamp h[i] >= min_erosion_height(=0.0) 且 保留 bedrock 约束
    # 3) 海洋/边界不侵蚀；每步按 chunk 高度更新下游
```

注：上面是代码注释与常数所反映的结构化伪代码；`erode()` 内部对 `mrec/mwrec`（多流向权重）、`sed_weight` 等有更细的分支（`world/src/sim/erosion.rs:699` 起），精确到逐项系数需细读 `erode` 主体（未逐行，见 §G）。

### C.2 河流生成（按高程降序 + 体积流量 + 样条导数）

来源：`world/src/sim/erosion.rs:219-300`；`world/src/sim/mod.rs:1474-1592`。

```
fill_sinks -> water_alt（填洼后的水面高度）
rivers = [RiverData::default(); chunks]
mins_per_sec = 1 / continent_scale_hack^2
chunk_area_factor = RECT_SIZE.x * RECT_SIZE.y * mins_per_sec
for chunk_idx in newh (按高程降序):
    if downhill[chunk_idx] < 0:                  # 边界/海洋
        river.river_kind = Ocean; continue
    d = downhill[chunk_idx]; dxy = pos(d) - pos(chunk_idx)
    vol_flow = drainage[chunk_idx] * chunk_area_factor * CONFIG.rainfall_chunk_rate
    # 河道断面按矩形近似：cross_section = f(vol_flow, slope, roughness)
    # 以入流流量加权计算 spline_derivative（“动量/总入流质量”）
    river[chunk_idx] = River { velocity, spline_derivative, cross_section, ... }
```

### C.3 离屏 NPC 的 10 tick 错峰循环（rtsim `NpcAi` + `SimulateNpcs`）

来源：`rtsim/src/rule/npc_ai/mod.rs:107-212`；`rtsim/src/rule/simulate_npcs.rs:87-360`。

```
on OnTick(time_of_day, tick, time, dt):
    last_ticks.push_front(dt); truncate to 10; simulated_dt = sum(last_ticks)
    # Phase A：思考（每 tick 约 1/10 离屏 NPC + 全部在场 NPC）
    npc_data = take_out( [ (id, controller, inbox, sentiments, known_reports, brain)
        for actor in actors
        if actor.alive and role != Vehicle
           and (actor.mode == Loaded or (actor.seed + tick) % 10 == 0) ] )
    parallel for each in npc_data:
        controller.reset(npc)       # 清空本轮 activity/look_dir，恢复 job
        brain.action.tick(NpcCtx{ data, world, index, time_of_day, time, actor, npc,
            controller, inbox, sentiments, known_reports, dt = Loaded ? dt : simulated_dt,
            rng = random, ... })
        inbox.clear()               # 未处理的输入丢弃
    write_back(npc_data)

    # Phase B：SimulateNpcs（每 tick）
    for each mount link: 维持 rider.wpos = mount.wpos 或解除链接
    for actor in actors (alive):
        controller.actions.retain(|_| actor.mode == Loaded)
        if actor.mode == Simulated and not riding:
            match controller.activity:
              Goto(target, speed):
                 if dist > 0.5: step = speed(body)*speed*dt; new = wpos + dir*min(1,step/dist)
                                   船/鱼仅当目标 chunk 为河流才移动
              GotoFlying(target, speed, height, dir, mode):
                 水平按 dt 推进；z = terrain_alt + height（FlyThrough）或 max(alt+height, target.z)（Braking）
            clamp xy∈[0,world)；z = surface_alt + flying_height（飞艇取 max）
        if controller.new_home: 更新站点 population 并写 actor.home
        for quest in take(controller.quests_to_create): data.quests.create(...)
        npc.job = controller.job.clone()
```

### C.4 站点经济一轮 tick（Lange-Lerner）

来源：`world/src/site/economy/mod.rs:767-1169`；`world/src/site/economy/context.rs:197-236`。

```
# 世界生成期：for 2000 steps: tick(index, dt=90天)
tick(index, dt):
    for (site_id, deliveries) in index.trade.deliveries.drain(): site.economy.deliveries.extend(deliveries)
    index.sites.par_iter_mut(): if site.do_economic_simulation(): site.economy.tick(site_id, dt)
    for site: move site.economy.orders into index.trade.orders[provider]
    for (provider, orders) in index.trade.orders: provider.economy.trade_at_site(provider, orders, &mut deliveries)

Economy::tick(site_id, dt):
    collect_deliveries()                          # 上轮交割入 stocks，交换邻居 last_values/last_supplies
    orders = get_orders()                         # 各职业投入 (good, amount/worker)
    production = get_production()                 # 各职业产出 (good, rate) × 规模经济
    demand[g] = Σ_labor orders[l][g]*labors[l]*pop + orders_everyone[g]*pop (+ COIN=STARTING_COIN)
    supply[g] = stocks[g] + Σ_labor yields[l]*labors[l]*pop
    surplus[g] = supply[g] - demand[g]; marginal_surplus = supply - demand
    trade = plan_trade_for_site(site_id, stocks[TRANSPORTATION], &mut potential_trade)
    for (g,a) in trade: if a>0: supply[g]+=a else demand[g]+=-a
    old_surplus[g] = (g==COIN ? stocks[COIN]-demand[COIN] : surplus[g])
    for g: val = 2^(1 - old_surplus[g]/demand[g]);
           values[g] = (0.001<val<1000) ? 0.8*old + 0.2*val : None
    for labor: labor_ratios[labor] = value[out] * productivity[labor]   # 商人取所贸易商品最大值
    for labor: labors[labor] = 0.8*labors + 0.2*(ratio / sum).max(sum/1000 / sum)
    for labor:
        labor_productivity = min_{g in orders[labor]} (stocks_before[g] / demand[g])
        consume used = amount*workers*labor_productivity; deplete stocks
        yields[labor] = labor_productivity * rate
        stocks[out] += labor_productivity * rate * workers
    consume orders_everyone (direct-use goods 不可存)
    labor_values = total_labor_cost / total_output
    stocks[g] *= 1 - decay_rate(g)
    replenish(): stocks[g] = max(stocks[g], avg_yield_per_chunk[g] * chunks[g])
    pop += dt/DAYS_PER_YEAR * pop * ((surplus[FOOD]>0 ? 0.05 : 0) - 0.005)
    unconsumed_stock[g] = stocks[g] - next_demand[g]
```

### C.5 通用 A* 分帧搜索

来源：`common/src/astar.rs:158-264`。

```
poll(iters, heuristic, neighbors, satisfied) -> PathResult<S>:
    limit = min(max_iters, iter + iters)
    while iter < limit:
        if potential_nodes is empty: return None(closest_path)
        e = potential_nodes.pop()                 # 最小 cost_estimate
        (node_cost, came_from) = visited_nodes[e.node]
        if satisfied(e.node): return Path(path_to(e.node), node_cost)
        if e.cost_estimate > max_cost: return Exhausted(closest_path)
        for (nbr, step_cost) in neighbors(e.node):
            if nbr == came_from: continue
            new_cost = node_cost + step_cost
            if new_cost < visited[nbr].cost:
                visited[nbr] = {came_from: e.node, cost: new_cost}
                h = heuristic(nbr); cost_estimate = new_cost + h
                if closest_node is None or h < closest_node.h: closest_node = (e.node, h)
                if not previously_visited: potential_nodes.push({cost_estimate, nbr})
        iter += 1
    return Exhausted(closest_path) if iter >= max_iters else Pending
```

### C.6 离散化概率（与 dt 无关）

来源：`rtsim/src/ai/mod.rs:89-96`。

```
discrete_chance(dt, p_per_sec):
    if dt <= 1.0: return clamp(dt * p_per_sec, 0, 1)
    n = 1 - clamp(p_per_sec, 0, 1)
    return 1 - n^dt
# 单测：dt=10, p=0.2 → 0.894（assert ~0.89）
```

## D. 端到端调用链

### D.1 玩家挖掉一个"rtsim 资源方块"→ 世界记忆更新 → 后续区块生成按比例出现 → 定时恢复

1. 玩家挥镐/爆炸导致方块改动：某系统调用 `State::set_block(pos, new_block)` → 写入 `BlockChange.blocks`（`common/state/src/state.rs:580-582`）。
2. 本 tick 结束或 `Server::tick` 中 `state.apply_terrain_changes(on_block_update)`（`server/src/lib.rs:906`；`common/state/src/state.rs:660-844`）：从 `BlockChange` 取出条目，`terrain.map(pos, |old| { updated_blocks.push(BlockDiff{wpos, old, new}); *new })`（`:713-721`）；收集邻接受影响方块并处理邻接精灵失效（`:764-841`）；把 `BlockDiff` 列表回调给 `on_block_update`。
3. `Server::tick` 里的 `on_block_update`（`server/src/lib.rs:858-870`）：若任一 diff 的 `old.get_rtsim_resource() != new.get_rtsim_resource()`，则 `rtsim.hook_block_update(&world, index, changes)` → `RtSim::hook_block_update` → `self.state.emit(OnBlockChange{changes}, …)`（`server/src/rtsim/mod.rs:241-244`）。
4. `DepleteResources` 的 `OnBlockChange` handler（`server/src/rtsim/rule/deplete_resources.rs:9-49`）：从 `ChunkStates.0.get(key)` 拿 `Some(LoadedChunkState{max_res})` 与 `data.nature.chunk_resources_mut(key)`；对 `old` 的 rtsim 资源按 damage 比例扣减 `res = ((res*max_res - dmg)/max_res).clamp(0,1)`；对 `new` 的 rtsim 资源加回。
5. 之后该 chunk 被卸载再加载：`ChunkGenerator::generate_chunk` 先 `rtsim.get_chunk_resources(key)`（`server/src/chunk_generator.rs:66`）→ 慢作业调用 `world.generate_chunk(index, key, Some(rtsim_resources), should_continue, Some(time))`（`world/src/lib.rs:339-347`）。在 `generate_chunk` 末尾，对每个候选 rtsim 资源方块 `supplement.rtsim_max_resources[res] += 1`，并以 `dynamic_rng.random_bool(rtsim_resources[res].clamp(0,1))` 决定存留（`world/src/lib.rs:578-611`）；`TerrainChunk` 回主线程插入 `TerrainGrid` 并 `hook_load_chunk(key, supplement.rtsim_max_resources, &world)`（`server/src/sys/terrain.rs:168-175`）。
6. 与此同时 `ReplenishResources` 每 tick 取 `REPLENISH_PER_TICK=8192` 个 chunk 线性增加 `res`（`rtsim/src/rule/replenish_resources.rs:25-40`），约 1 小时回满。最后 rtsim `save` 每 60 秒把含 `nature` 的 `Data` 拷给保存线程写 `data.dat`（`server/src/rtsim/tick.rs:540-547`；`server/src/rtsim/mod.rs:310-372`）。

### D.2 服务器启动 → 第一帧 rtsim tick → 离屏 NPC 被加载/卸载

1. `main` → `server_loop`（`server-cli/src/main.rs:287`）；`Clock::new(1/30)`（`:299`）；`server.tick(Input::default(), clock.game_dt())`（`:324`）。
2. `Server::tick`（`server/src/lib.rs:792`）：`Tick += 1` → 更新 `Calendar`（`:799-805`）→ `handle_new_connections`（`:854`）→ `state.tick(...)`（`:877-883`）→ `handle_events` → `apply_terrain_changes`（`:906`）→ `run_sync_systems`（`:911`）→ `world.tick(dt)`（`:916`，空）。
3. `State::tick`（`common/state/src/state.rs:847-925`）：推进时间→`DeltaTime` 截断→`dispatcher.dispatch`（`:881`）。`rtsim::tick::Sys::run`（`server/src/rtsim/tick.rs:478`）以 `Phase::Create` 执行，前置依赖 `common_systems::phys::Sys`（`server/src/rtsim/mod.rs:381-383`）：写 `data.time_of_day`（`:514-518`）→ `rtsim.state.tick(...)`（`:521-537`）→ `RtState::tick` 发 `OnTick`（`rtsim/src/lib.rs:314-336`），依次调用各规则 `OnTick` handler（NpcAi/SimulateNpcs/SyncNpcs/ReplenishResources/CleanUp/Architect）。
4. 新的 NPC 生成：`Data::generate`（首次无档）在 `RtSim::new` 中执行（`server/src/rtsim/mod.rs:118-120`）→ `rtsim/src/generate/mod.rs:85-164` 建 16 阵营、每 world site 一 rtsim site、飞艇与船长、`wanted_population`；`RtState::new` 注册 8 条规则并 `emit(OnSetup)`（`server/src/rtsim/mod.rs:135`）；`Migrate`/`SyncNpcs` 的 `OnSetup` handler 完成对账。
5. 区块加载：客户端发 `ChunkRequest` → 某 tick `sys::terrain` 把请求交给 `ChunkGenerator::generate_chunk`（`server/src/sys/terrain.rs:120-130`）→ 慢作业完成 → 回收插入 `TerrainGrid`，调 `hook_load_chunk`（`:136-175`）；同一 tick 的 `rtsim::tick::Sys` 下一次运行时（或同 tick 稍后，取决于 dispatch 顺序）发现 `ChunkStates[key].is_some()` 就把该 chunk 内的 `Simulated` NPC 改 `Loaded` 并 emit `CreateNpcEvent`（`server/src/rtsim/tick.rs:653-670`）；`entity_creation` 系统消费事件生成 ECS 实体。卸载：`sys::terrain` 把远离玩家的 chunk 移除（`server/src/sys/terrain.rs:329-403`）→ `TerrainChanges.removed_chunks` → 下个 `Server::tick` 调 `hook_unload_chunk`（`server/src/lib.rs:928-936`）并删除 `to_delete` 实体、`hook_rtsim_entity_unload`，模式回 `Simulated`（`:979-1042`）。

### D.3 玩家与 NPC 对话/雇佣（跨 rtsim 与 ECS 的消息往返）

1. 玩家在客户端触发交互 → `ClientGeneral` 消息 → 服务器 `events/interaction.rs` → 写入 NPC 的 `Agent.rtsim_outbox`（`common/src/comp/agent.rs:654`）。若该 NPC 为离屏 `Simulated`，没有 ECS 实体，则不能对话（玩家只能看到已加载 NPC）。
2. rtsim tick 将 outbox 写入 `npc.inbox`（`server/src/rtsim/tick.rs:711-713`）。
3. 下轮 `NpcAi` 的 `check_inbox` 保留 `NpcInput::Dialogue`（`rtsim/src/rule/npc_ai/mod.rs:1441-1443`）；`humanoid()` 的 `interrupt_with(react_to_events)` 调 `check_inbox`（`:1493-1498,1568`），`talk_to` 检测到目标是玩家后 `do_dialogue(tgt, dialogue::general)`（`:219-235`）；`do_dialogue` 发 `NpcAction::Dialogue(Start)`（`rtsim/src/rule/npc_ai/util.rs:25-56`）。
4. 离屏时 `controller.actions` 保留；加载后由 `rtsim::tick::Sys` 拷进 `agent.rtsim_controller.actions`（`server/src/rtsim/tick.rs:704-710`）；在场 `behavior_tree::handle_rtsim_actions` 弹出 `NpcAction::Dialogue` → `controller.push_event(ControlEvent::Dialogue(uid, dialogue))`（`server/src/sys/agent/behavior_tree/mod.rs:646-657`）；客户端 UI 展示，玩家选择 → 响应包以 `Dialogue<true>` 形式经 `NpcInput::Dialogue` 回到 `npc.inbox` → `ask_question`/`kill` 校验 `id/tag/response_id`（`rtsim/src/rule/npc_ai/util.rs:58-129`）。
5. 选择 `hire` → `Controller::set_newly_hired(player_actor, Time::INFINITY)`（`rtsim/src/data/actor.rs:144-146`）→ `SimulateNpcs` 每 tick 把 `controller.job` 写回 `npc.job`（`rtsim/src/rule/simulate_npcs.rs:349-350`）→ 下一次 `humanoid()` 走 `Job::Hired` 分支 `hired(target)`（`rtsim/src/rule/npc_ai/mod.rs:1527-1536`）→ `follow_actor`（`rtsim/src/rule/npc_ai/movement.rs:208-234`）→ 离屏时 `SimulateNpcs` 走 `Goto` 移动、加载时 `action_nodes` 的 `idle` 节点用体素 A* 跟随。
6. 玩家离开区块 → NPC 卸载并回 `Simulated`，跟随行为继续在 rtsim 表里以 `hired(tgt)` 执行（目标位置 `ctx.data.actors.get(tgt).wpos` 由玩家 `Character` 的 `last_present_at`/`Presence` 与 ECS 回写维护）。

### D.4 方块被改动后的存档/持久化路径（补充）

- 常规：`TerrainChanges.modified_blocks` 是本 tick 的 `BlockDiff` 列表（`common/state/src/state.rs:843`），服务器同步系统据此通知客户端；rtsim 只关心资源类型变化；`terrain_persistence`（实验 feature）在 chunk 卸载时把 `Chunk` 以 bincode 写盘（`server/src/terrain_persistence.rs:36-89`）。
- 角色：`CharacterUpdater` 以约 10 秒的调度批量写 SQLite（`server/src/lib.rs:440-462`）；rtsim `Data` 60 秒快照（见 D.1 第 6 步）；世界地图只在 `WorldSim::generate` 首次生成时保存（`world/src/sim/mod.rs:1424-1434`）。

## E. 证据锚点索引（符号 + 路径:行号，均已核对存在）

> 以下条目全部在本 commit 的文件中存在且行号附近包含对应符号（用 Python 逐一 window 检查）。路径相对 `repos/16-veloren/`。

| # | 符号/内容 | 路径:行号 |
|---:|---|---|
| 1 | `const TPS: u64 = 30;` | `server-cli/src/main.rs:49` |
| 2 | `fn server_loop` / `Clock::new` / `server.tick` / `clock.tick()` | `server-cli/src/main.rs:287,299,324,437` |
| 3 | `Server::new` | `server/src/lib.rs:258` |
| 4 | `Server::tick` | `server/src/lib.rs:792` |
| 5 | `MIN_VD: u32 = 6` | `server/src/lib.rs:169` |
| 6 | `State::server` + 系统接线 | `server/src/lib.rs:350-366` |
| 7 | `PersistenceScheduler::every(Duration::from_secs(10))` | `server/src/lib.rs:462` |
| 8 | `SlowJobPool` 各作业限流配置 | `server/src/lib.rs:422-429` |
| 9 | 实验性 `TerrainPersistence` 告警 | `server/src/lib.rs:403-420` |
| 10 | `run_sync_systems` / `self.world.tick(dt)` | `server/src/lib.rs:911,916` |
| 11 | `Hook rtsim chunk unloads` → `hook_unload_chunk` | `server/src/lib.rs:928-936` |
| 12 | `to_delete` + `hook_rtsim_entity_unload` | `server/src/lib.rs:979-1042` |
| 13 | `on_block_update` → `rtsim.hook_block_update` | `server/src/lib.rs:858-870` |
| 14 | `State::tick` | `common/state/src/state.rs:847` |
| 15 | `dispatcher.dispatch(&self.ecs)` | `common/state/src/state.rs:881` |
| 16 | `MAX_DELTA_TIME` | `common/state/src/state.rs:57` |
| 17 | `State::setup_ecs_world` | `common/state/src/state.rs:277` |
| 18 | `apply_terrain_changes_internal` / `BlockDiff` | `common/state/src/state.rs:671,126` |
| 19 | `Job<T>::run` >500ms 告警 | `common/ecs/src/system.rs:279-293` |
| 20 | `pub fn dispatch` 系统接线 | `common/ecs/src/system.rs:249` |
| 21 | `add_local_systems` 依赖网 | `common/systems/src/lib.rs:24-46` |
| 22 | `RtState` 默认规则 | `rtsim/src/lib.rs:162,199-209` |
| 23 | `RtState::emit` / `tick` | `rtsim/src/lib.rs:298-312,314-336` |
| 24 | `SIMULATED_TICK_SKIP = 10` | `rtsim/src/rule/npc_ai/mod.rs:97` |
| 25 | 错峰过滤 `(seed+tick)%10` | `rtsim/src/rule/npc_ai/mod.rs:129` |
| 26 | `par_iter_mut()` 并行思考 | `rtsim/src/rule/npc_ai/mod.rs:155-190` |
| 27 | `fn humanoid` / `fn think` / `fn villager` / `fn check_inbox` | `rtsim/src/rule/npc_ai/mod.rs:1500,1766,746,1247` |
| 28 | `fn check_for_enemies` | `rtsim/src/rule/npc_ai/mod.rs:1479` |
| 29 | `SimulateNpcs::on_tick` | `rtsim/src/rule/simulate_npcs.rs:87` |
| 30 | `SyncNpcs` `on_tick` / `actor_grid` 更新 | `rtsim/src/rule/sync_npcs.rs:93,126-146` |
| 31 | `Architect` `ARCHITECT_TICK_SKIP` / `architect_tick` | `rtsim/src/rule/architect.rs:27,55` |
| 32 | `spawn_npc` | `rtsim/src/rule/architect.rs:421` |
| 33 | `ReplenishResources` 常量 | `rtsim/src/rule/replenish_resources.rs:9-15` |
| 34 | `CleanUp` 错峰常量 | `rtsim/src/rule/cleanup.rs:6-9` |
| 35 | `Migrate` `OnSetup` | `rtsim/src/rule/migrate.rs:21-205` |
| 36 | `ReportEvents` `on_death/on_theft` | `rtsim/src/rule/report.rs:19-74` |
| 37 | `Action` trait | `rtsim/src/ai/mod.rs:150` |
| 38 | `PRIORITY_URGENT/IMPORTANT/CASUAL` | `rtsim/src/ai/mod.rs:656-658` |
| 39 | `pub fn choose` / `Tree::tick` | `rtsim/src/ai/mod.rs:661-739,764` |
| 40 | `discrete_chance` | `rtsim/src/ai/mod.rs:89-96` |
| 41 | `path_in_site` / `path_between_sites` / `travel_to_site` | `rtsim/src/rule/npc_ai/movement.rs:3,75,426` |
| 42 | `do_dialogue` 600s 超时 | `rtsim/src/rule/npc_ai/util.rs:25-56,49` |
| 43 | `SimulationMode` | `rtsim/src/data/actor.rs:43` |
| 44 | `Controller` 定义 | `rtsim/src/data/actor.rs:65` |
| 45 | `Npc` 持久/跳过字段 | `rtsim/src/data/actor.rs:277-297` |
| 46 | `Actor` 定义 | `rtsim/src/data/actor.rs:315` |
| 47 | `Actors` / `nearby()` | `rtsim/src/data/actor.rs:776-783,814-834` |
| 48 | `CURRENT_VERSION=11` | `rtsim/src/data/mod.rs:37` |
| 49 | `Data` 结构 | `rtsim/src/data/mod.rs:40-70` |
| 50 | `from_reader` / `write_to`（rmp_serde） | `rtsim/src/data/mod.rs:99-113` |
| 51 | `Nature` / `Chunk.res` | `rtsim/src/data/nature.rs:14,42-66` |
| 52 | `Sentiment` 常量与 `decay` | `rtsim/src/data/sentiment.rs:109-138,173-187` |
| 53 | `Report::remember_for` | `rtsim/src/data/report.rs:33` |
| 54 | `Architect` 定义 | `rtsim/src/data/architect.rs:136` |
| 55 | `AirshipSim` 不持久 | `rtsim/src/data/airship.rs:14` |
| 56 | `site.cleanup` / `is_loaded` | `rtsim/src/data/site.rs:62-69` |
| 57 | `RtSim::new` 读档与回退 | `server/src/rtsim/mod.rs:41-138` |
| 58 | `hook_load_chunk` / `hook_unload_chunk` | `server/src/rtsim/mod.rs:190,217` |
| 59 | `hook_rtsim_entity_unload` | `server/src/rtsim/mod.rs:246-255` |
| 60 | `RtSim::save` / `save_thread` | `server/src/rtsim/mod.rs:310-372` |
| 61 | `add_server_systems` 依赖 phys | `server/src/rtsim/mod.rs:381-383` |
| 62 | `rtsim::tick::Sys` `NAME/PHASE` | `server/src/rtsim/tick.rs:474-476` |
| 63 | `RtSim::state.tick` | `server/src/rtsim/tick.rs:521-537` |
| 64 | 每 60s 保存 | `server/src/rtsim/tick.rs:540-547` |
| 65 | 提升 NPC → `CreateNpcEvent` | `server/src/rtsim/tick.rs:653-670` |
| 66 | ECS↔rtsim 同步 | `server/src/rtsim/tick.rs:673-724` |
| 67 | `trader_loadout` 硬编码补丁 | `server/src/rtsim/tick.rs:40-141,67-96` |
| 68 | `DepleteResources` | `server/src/rtsim/rule/deplete_resources.rs:7-53` |
| 69 | `sys::terrain::Sys::run` | `server/src/sys/terrain.rs:112` |
| 70 | 区块卸载 16 分频 | `server/src/sys/terrain.rs:329-352` |
| 71 | `convert_to_loaded_vd` | `server/src/sys/terrain.rs:661-682` |
| 72 | `prepare_player_presences` | `server/src/sys/terrain.rs:732` |
| 73 | `ChunkGenerator::generate_chunk` | `server/src/chunk_generator.rs:43-84` |
| 74 | 实体同步距离分频 | `server/src/sys/entity_sync.rs:276-297` |
| 75 | `subscription::Sys` | `server/src/sys/subscription.rs:24-79` |
| 76 | Region 常量 | `common/src/region.rs:51,62-64` |
| 77 | `RegionMap` | `common/src/region.rs:74` |
| 78 | `pub trait ServerEvent` | `server/src/events/mod.rs:55` |
| 79 | `do_command` | `server/src/cmd.rs:134` |
| 80 | `hook_rtsim_actor_hp_change/helped/death` | `server/src/events/entity_manipulation.rs:283,384,1369` |
| 81 | `BehaviorTree::root` | `server/src/sys/agent/behavior_tree/mod.rs:84` |
| 82 | `handle_rtsim_actions` | `server/src/sys/agent/behavior_tree/mod.rs:599` |
| 83 | `path_toward_target` | `server/agent/src/action_nodes.rs:94` |
| 84 | `World::generate` / `World::tick`（空） | `world/src/lib.rs:133-163,169-171` |
| 85 | `generate_chunk` | `world/src/lib.rs:339-614` |
| 86 | `defragment` / rtsim 资源掷骰 | `world/src/lib.rs:572,578-611` |
| 87 | `get_lod_zone` | `world/src/lib.rs:617-794` |
| 88 | `DEFAULT_WORLD_CHUNKS_LG` | `world/src/sim/mod.rs:88-93` |
| 89 | `n_steps=(100.0*erosion_quality)` | `world/src/sim/mod.rs:891` |
| 90 | `theta_func` / `kf_i` / `kd_i` | `world/src/sim/mod.rs:1146,1154,1180` |
| 91 | `epsilon_0_i` / `alpha_i` / `uplift_fn` | `world/src/sim/mod.rs:1255,1309,1312-1330` |
| 92 | `SimChunk` 定义 | `world/src/sim/mod.rs:2503-2528` |
| 93 | `get_biome` | `world/src/sim/mod.rs:2793-2824` |
| 94 | `WorldFile` / `DEFAULT_WORLD_MAP` | `world/src/sim/mod.rs:548-586` |
| 95 | `do_erosion` | `world/src/sim/erosion.rs:2524` |
| 96 | `erode` 常量 `q/q_/k_da` | `world/src/sim/erosion.rs:744-750` |
| 97 | `get_rivers` / `mins_per_sec` | `world/src/sim/erosion.rs:219,243` |
| 98 | `sim2::simulate` | `world/src/sim2.rs:4` |
| 99 | `CONFIG` | `world/src/config.rs:60-94` |
| 100 | `Site`（world）/`economy_mut`/`do_economic_simulation` | `world/src/site/mod.rs:204,229,231` |
| 101 | `Economy` 结构 | `world/src/site/economy/mod.rs:69-112` |
| 102 | `Economy::tick` / `trade_at_site` | `world/src/site/economy/mod.rs:793,576` |
| 103 | 价值公式 `2.0f32.powf` | `world/src/site/economy/mod.rs:899` |
| 104 | 出生/死亡率 | `world/src/site/economy/mod.rs:1125-1141` |
| 105 | `TICK_PERIOD` / `HISTORY_DAYS` | `world/src/site/economy/context.rs:37-38` |
| 106 | `simulate_return` / `tick(index,dt)` | `world/src/site/economy/context.rs:151,197` |
| 107 | `GoodIndex::VALUES`（24 项） | `world/src/site/economy/map_types.rs:25-56` |
| 108 | `default_professions` | `world/src/site/economy/map_types.rs:285` |
| 109 | `initial_civ_count` / `Civs` | `world/src/civ/mod.rs:34,44-59` |
| 110 | `track_between` / `neighbors` / `Track` | `world/src/civ/mod.rs:736,748,1736` |
| 111 | `World::pathfinding` 未实现 | `world/src/pathfinding.rs:12-34` |
| 112 | `PersistedComponents` / `run_migrations` | `server/src/persistence/mod.rs:32-42,166-181` |
| 113 | `TerrainPersistence` / `MAX_BLOCK_CACHE` | `server/src/terrain_persistence.rs:23-31` |
| 114 | `EventBus` | `common/src/event.rs:591` |
| 115 | `RtSimController`（`common`） | `common/src/rtsim.rs:216` |
| 116 | `NpcActivity` / `NpcAction` / `NpcInput` | `common/src/rtsim.rs:235,253,342` |
| 117 | `TerrainResource` / `Role` / `Profession` | `common/src/rtsim.rs:388,444,458` |
| 118 | `Personality` / `PersonalityTrait` | `common/src/rtsim.rs:45,65` |
| 119 | `Agent` 组件 | `common/src/comp/agent.rs:632-655` |
| 120 | `Astar` 结构 / `poll` | `common/src/astar.rs:101,158` |
| 121 | `find_path` / 预算表 | `common/src/path.rs:825,1035-1065` |
| 122 | `SlowJobPool` 独立线程池 | `common/src/slowjob.rs:48,129-159` |
| 123 | `Clock` 常量与 `tick` | `common/src/clock.rs:48-53,97-179` |
| 124 | `lod::ZONE_SIZE` / `ObjectKind` | `common/src/lod.rs:7,22-69` |
| 125 | `TERRAIN_CHUNK_BLOCKS_LG` | `common/src/terrain/mod.rs:46` |
| 126 | `Block::get_rtsim_resource` | `common/src/terrain/block.rs:335` |
| 127 | `Client::tick` / `SPT` | `client/src/lib.rs:2251,3499` |
| 128 | `voxygen::run` | `voxygen/src/run.rs:13` |
| 129 | `mesh_worker` | `voxygen/src/scene/terrain/mod.rs:243` |
| 130 | `GreedyMesh` | `voxygen/src/mesh/greedy.rs:391` |
| 131 | `LodData` | `voxygen/src/render/pipelines/lod_terrain.rs:36` |
| 132 | `wasmtime::component::bindgen!` | `common/state/src/plugin/module.rs:33-66` |

## F. 术语/枚举速查

### F.1 rtsim 侧

| 名称 | 取值/说明 | 位置 |
|---|---|---|
| `SimulationMode` | `Simulated`（离屏表内）/ `Loaded`（ECS 实体） | `rtsim/src/data/actor.rs:42-49` |
| `Role` | `Civilised(Option<Profession>)`、`Wild`、`Monster`、`Vehicle` | `common/src/rtsim.rs:444-453` |
| `Profession` | Farmer、Hunter、Merchant、Guard、Adventurer(u32 等级 0..3)、Blacksmith、Chef、Alchemist、Pirate(bool=leader)、Cultist、Herbalist、Captain | `common/src/rtsim.rs:458-484` |
| `NpcActivity` | `Goto`、`GotoFlying`、`Gather(&'static [TerrainResource])`、`HuntAnimals`、`Dance`、`Cheer`、`Sit`、`Talk` | `common/src/rtsim.rs:235-248` |
| `NpcAction` | `Say(Option<ActorId>, Content)`、`Attack(ActorId)`、`Dialogue(ActorId, Dialogue)`、`Msg{to,msg}` | `common/src/rtsim.rs:253-266` |
| `NpcInput` | `Report(ReportId)`、`Interaction(ActorId)`、`Dialogue(ActorId, Dialogue<true>)`、`Msg{from,msg}` | `common/src/rtsim.rs:342-348` |
| `NpcMsg` | `RequestHire`、`EndHire` | `common/src/rtsim.rs:352-358` |
| `DialogueKind` | `Start / End / Statement{msg,given_item,tag} / Ack{tag} / Question{tag,msg,responses} / Response{tag,response,response_id} / Marker(Marker)`；`Dialogue<const IS_VALIDATED>` 用类型区分是否服务器校验 | `common/src/rtsim.rs:274-323` |
| `Target`（情绪对象） | `Actor(ActorId)` / `Faction(FactionId)` | `rtsim/src/data/sentiment.rs:23-27` |
| `Sentiment` 常量 | `ENEMY=-0.6, FRIEND=0.6, HERO=0.8, VILLAIN=-0.8, RIVAL=-0.3, ALLY=0.3, NEGATIVE=-0.1, POSITIVE=0.1`（内部 i8 约 ×126） | `rtsim/src/data/sentiment.rs:109-138` |
| `ReportKind` | `Death{actor,killer}`、`Theft{thief,site,sprite}` | `rtsim/src/data/report.rs:50-63` |
| `Job` | `Hired(ActorId, Time)`、`Quest(QuestId)` | `rtsim/src/data/actor.rs:347-354` |
| `TrackedPopulation` | Adventurers、Merchants、Guards、Captains、OtherTownNpcs、PirateCaptains、Pirates、Cultists、GigasFrost、GigasFire、OtherMonsters、CloudWyvern…Cockatrice、Other | `rtsim/src/data/architect.rs:21-47` |
| `TerrainResource` | Grass, Flower, Fruit, Vegetable, Mushroom, Loot, Plant, Stone, Wood, Gem, Ore（serde 重命名 0..a） | `common/src/rtsim.rs:387-411` |
| rtsim 事件 | `OnSetup`、`OnTick{time_of_day,time,tick,dt}`、`OnDeath{actor,wpos,killer}`、`OnHelped{actor,saver}`、`OnHealthChange{actor,cause,new_health_fraction,change}`、`OnTheft{actor,wpos,sprite,site}`、`OnMountVolume{actor,pos}`；服务器附加 `OnBlockChange{changes}` | `rtsim/src/event.rs:24-88`；`server/src/rtsim/event.rs:1-11` |

### F.2 world 侧

| 名称 | 取值/说明 | 位置 |
|---|---|---|
| `BiomeKind` | Ocean、Lake、Snowland、Mountain、Desert、Jungle、Savannah、Taiga、Forest、Grassland（`Void` 为 Good 默认哨兵） | `world/src/sim/mod.rs:2793-2824`；`common/src/trade.rs:345` |
| `RiverKind` | `Ocean`、`Lake{ neighbor_pass_pos }`、`River{ cross_section }` | `world/src/sim/erosion.rs:94-119` |
| `SiteKind` | GiantTree、Gnarling、ChapelSite、AdventurerGuild、Savannah、DesertCity、CliffTown、DwarvenMine、PirateHideout、Myrmidon、Haniwa、Terracotta、Sahagin、Adlet、Cultist、JungleRuin、RockCircle、TrollCave、Camp 等 20+ 种（`world/src/site/mod.rs:107-200`） | 同左 |
| `PlotKind` | House、Tavern、GiantTree、Haniwa、DesertCityMultiPlot、DesertCityArena、SavannahHut、TerracottaPalace、AirshipDock、CoastalHouse、CliffTownAirshipDock 等 | `world/src/site/plot/mod.rs:147` |
| `Good` | Territory(BiomeKind)、Flour、Meat、Terrain(BiomeKind)、Transportation、Food、Wood、Stone、Tools、Armor、Ingredients、Potions、Coin、RoadSecurity、Recipe | `common/src/trade.rs:328-345` |
| `GoodIndex` 24 槽 | Territory×5(草地/森林/湖/海/山)、RoadSecurity、Ingredients；Flour、Meat、Wood、Stone、Food、Tools、Armor、Potions、Transportation、Recipe、Coin；Terrain×6(湖/山/草/森林/沙漠/海洋) | `world/src/site/economy/map_types.rs:25-56` |
| `FileOpts` | Generate / Save / LoadOrGenerate / LoadLegacy / Load / LoadAsset | `world/src/sim/mod.rs:167-198` |
| `WorldGenerateStage` | WorldSimGenerate(Erosion{progress,estimate}) → WorldCivGenerate(CivCreation/SiteGeneration) → EconomySimulation → SpotGeneration | `world/src/lib.rs:94-100,133-163`；`world/src/sim/mod.rs:670-677`；`world/src/civ/mod.rs:222-228` |
| `lod::ObjectKind` | GenericTree、Pine、Dead、House、GiantTree、Mangrove…、AirshipDock、CoastalHouse 等 26 种 | `common/src/lod.rs:22-48` |

### F.3 服务器/网络/插件

| 名称 | 说明 | 位置 |
|---|---|---|
| `Anchor` | `Chunk(key)` / `Entity(e)`；NPC 随区块卸载，实体锚定的会在目标死后删除 | `server/src/sys/terrain.rs:205,224`；`server/src/lib.rs:948-1024` |
| `TerrainChanges` | `new_chunks / modified_chunks / removed_chunks: HashSet<Vec2<i32>>` + `modified_blocks: HashMap<Vec3<i32>, Block>` | `common/state/src/state.rs:109-123` |
| `LocalEvent` | `Jump`、`ApplyImpulse`、`Boost`、`CreateOutcome` | `common/src/event.rs:36-48` |
| `Phase` / `Origin` / `ParMode` | Create/Review/Apply；Common/Client/Server/Frontend(name)；None/Single/Rayon/Exact(u32) | `common/ecs/src/system.rs:8-31` |
| `PathResult` | `None(path)`、`Exhausted(path)`、`Path(path,cost)`、`Pending` | `common/src/astar.rs:47-62` |
| `TraversalConfig.is_target_loaded` | 目标 chunk 是否已加载，决定未知方块视为可走还是寻路失败 | `common/src/path.rs:84-108,785-860` |
| `PluginData` | `name`、`modules: Vec<PathBuf>`、`dependencies: HashSet<String>` | `common/state/src/plugin/mod.rs:26-32` |
| WIT package | `veloren:plugin@0.0.1`（types / animation / events / information / actions / server-plugin …） | `plugin/wit/veloren.wit:1-80` |

## G. 未验证项与待核验清单

1. **运行时实测**：未运行服务器/客户端（纪律禁止执行仓库脚本/构建），因此所有"性能"判断来自代码结构（错峰/预算/并行）与作者注释，未测实际 TPS、rtsim 每 tick 耗时、NPC 实际数量、区块生成耗时。
2. **`rtsim` 是否覆盖"全图每个 NPC 每 tick 的成本"**：`Data::generate` 的 `wanted_population` 只给出初始配额与世界面积公式；玩家与生物群系刷出的普通野生动物（`world/src/layer/wildlife.rs`）走 ECS `ChunkSupplement` 而非 rtsim，二者都常驻时的总量未核实。
3. **站点经济是否在任何在线路径被 tick**：`World::tick` 为空、`sim2::simulate` 仅在世界生成调用；但未逐行读完 `server/src/cmd.rs`（6650 行）与全部 `server/src/events/*`，不排除管理命令或调试命令会手动调用经济/重置世界。
4. **`erode()` 主体逐行公式**：报告中的侵蚀参数（q/q_/k_da/θ/kf/kd/ε₀/α/uplift）来自 `world/src/sim/mod.rs:1146-1330` 与 `world/src/sim/erosion.rs:699-750` 的顶部注释；`erode` 主循环内部的沉积/悬移分项与迭代收敛条件未逐行验证，伪代码 C.1 为结构化转写。
5. **`get_multi_rec` / `fill_sinks` / `get_lakes` 的精确复杂度**：已确认它们是全图多流向汇流/填洼步骤并被 `threadpool` 包裹（`world/src/sim/erosion.rs:2332,1825`），但未细读其堆/栈实现。
6. **客户端渲染细节**：`voxygen` 只读了 `run.rs`、`mesh/greedy.rs`、`scene/terrain/mod.rs` 与 `lod_terrain.rs` 片段；`ChunkMeshState` 是否在工作线程池中排队、LOD 切换阈值等未核实；报告第 10 章相应表述已标 [推断]。
7. **网络协议细节**：未读 `network/protocol/src/quic.rs` 全文，报文分片/重传/优先级（`prio.rs`）未核实；仅确认同步包结构与距离降频逻辑。
8. **`airship_ai.rs` 状态机**：仅读头部常量与 `AirshipRouteContext` 结构；航线腿切换、停靠吸引/制动参数未逐行确认。
9. **`rtsim/src/rule/npc_ai/quest.rs` / `dialogue.rs` 全部分支**：仅核对押金/对话校验等关键函数；具体任务种类列表（`QuestKind`）与奖励/超时细节未完整列出。
10. **`max_res` 与资源刷新一致性**：`DepleteResources` 仅在 chunk 处于 `ChunkStates` 为 `Some` 时更新（`server/src/rtsim/rule/deplete_resources.rs:14`）；未核实"离屏区域被修改"的所有路径（如爆炸/法术是否都在已加载 chunk 内）。
11. **`rust-toolchain` / 构建可复现性**：未读 `rust-toolchain` 内容与 `flake.nix`；`Cargo.toml` 使用 `edition = "2024"` 与 nightly feature（如 `#![feature(never_type, binary_heap_drain_sorted)]`，`rtsim/src/lib.rs:139`），实际工具链版本需另行确认。
12. **许可证/第三方资产**：`LICENSE` 为 GPL-3.0-or-later，但 `assets/` 中美术/音乐/字体的单独许可未逐项核查。
13. **`common/src/path.rs` 的 `rrt_pathfinding` feature**：代码中 `#[cfg(feature = "rrt_pathfinding")]` 包裹 RRT 航路代码；未确认默认是否启用及由哪个 crate 定义该 feature。
14. **行号漂移**：仓库活跃提交（最新 2026-12-16），`rtsim/src/rule/npc_ai/mod.rs` 等大文件行号可能随版本变化；建议以"符号名 + 文件路径"为主索引。

## H. 机制速查（一句话版与阅读顺序建议）

| 机制 | 一句话解释 | 先读文件 |
|---|---|---|
| 静态世界生成 | 只在开图时跑一次：噪声→侵蚀→河流→群系→文明→站点→道路→飞艇→经济，产物是可缓存的 `world.map` 与内存 `World` | `world/src/lib.rs:133-163` |
| 离线世界模拟 | 服务器每 tick 跑 `rtsim`，与区块是否加载无关；所有 NPC、站点、资源丰度、情绪、流言都在一张可持久化的表里 | `rtsim/src/lib.rs:314-336` |
| 双模式实体 | 区块在视距内时 NPC 提升为 ECS 实体（Loaded），离开视距后降级回表内（Simulated），同一个 `ActorId` 跨模式不变 | `server/src/rtsim/tick.rs:653-724` |
| 错峰调度 | 离屏 NPC 按 `(seed+tick)%10` 分十批思考，累计 10 tick 的 dt；补员每 32 tick、清理每 30/100 tick、区块卸载扫描每 16 tick 分 16 片 | `rtsim/src/rule/npc_ai/mod.rs:97-129` |
| 事件总线规则 | 规则通过 `bind::<Rule, Event>` 订阅 `OnTick/OnDeath/OnTheft/OnBlockChange`，新增玩法不必改主循环 | `rtsim/src/lib.rs:298-312` |
| 组合式 AI | 行为不是状态机图而是 `Action` 组合子：`then/choose/repeat/stop_if/interrupt_with/until`，优先级 100/50/0 抢占 | `rtsim/src/ai/mod.rs:150-764` |
| 死亡与补员 | 死去的 NPC 进入 `Architect.deaths` 队列，至少等 1 个游戏日，再按阵营/站点/物种配额挑地点重生，维持世界人口 | `rtsim/src/rule/architect.rs:421-600` |
| 资源消耗与再生 | 玩家挖走资源方块时按 `max_res` 折算成 0..1 的丰度因子存进 `Nature.chunks[key].res`；下次生成区块按概率决定资源是否出现；`ReplenishResources` 约 1 小时回满 | `server/src/rtsim/rule/deplete_resources.rs:9-49`；`rtsim/src/rule/replenish_resources.rs:9-40` |
| 流言与情绪 | 目击死亡/偷窃生成带过期时间的 `Report`，在 32/24 方块半径内传播；情绪按人格与关系增减并缓慢衰减，影响对话、攻击与交易 | `rtsim/src/rule/report.rs:19-74`；`rtsim/src/data/sentiment.rs:173-187` |
| 站点经济 | 世界生成期用 2000 步（每步 3 个月、共 500 年）跑 Lange-Lerner 规划式价格：价值 = 2^(1-剩余/需求)，劳动力按价值×生产率 EMA 调整，站间用道路上的运输能力做贸易 | `world/src/site/economy/mod.rs:793-1169` |
| 寻路两级 | 站点内部用 32×32 tile 的 4 邻 A*（1000 步上限），站点之间用 `Track` 路网 A*（250 步上限）；体素层另有 9 邻、四档预算、可中断的 A* | `rtsim/src/rule/npc_ai/movement.rs:3-130`；`common/src/path.rs:825-1072` |
| 存档与迁移 | rtsim 快照为 MessagePack，版本号不符直接清空重生成；世界地图用 bincode 带版本枚举缓存；角色进 SQLite 并带 71 个迁移脚本 | `rtsim/src/data/mod.rs:37-113`；`server/src/persistence/mod.rs:166-181` |
| 客户端预测 | 客户端 `tick` 以 60 SPT 固定步进，`Clock` 把游戏时间向真实时间缓动并设上限 0.2s，防止卡顿后时间跳变 | `common/src/clock.rs:48-53,97-179`；`client/src/lib.rs:3499` |

阅读顺序建议：先读 `rtsim/src/lib.rs` 与 `rtsim/src/rule/npc_ai/mod.rs` 理解"离线世界怎么转"；再读 `server/src/rtsim/tick.rs` 与 `server/src/lib.rs` 理解"在线与离线怎么切换"；然后读 `world/src/sim/mod.rs` 与 `world/src/site/economy/mod.rs` 理解"地图和经济是一次性生成还是持续模拟"；最后按需读 `common/src/path.rs`、`common/src/region.rs`、`server/src/sys/terrain.rs` 补齐寻路、网络与流式加载细节。每张表的行号都以 commit `d193e7ddfbada636fdba36e3c854a58d77318f66` 为准，若后续版本行号漂移，用"符号名 + 文件路径"检索即可复现定位。
