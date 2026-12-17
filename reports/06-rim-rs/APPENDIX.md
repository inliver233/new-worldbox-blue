# 06-rim-rs 详实附录（APPENDIX）

> 配合 `REPORT.md` 使用；本附录给可直接施工的字段表、常量表、伪代码/公式、调用链、证据锚点索引、术语速查与未验证项。所有锚点基于 `repos/06-rim-rs` 的 commit `b61b88f`；E 节与多数表格给出完整仓库相对路径（`crates/rimworld_sim/src/sim.rs:729`），正文短写（如 `sim.rs:729`、`mood.rs:319`）默认指 `crates/rimworld_sim/src/` 下同名文件，`crates/rimworld_defs/src/x.rs` 指 `crates/rimworld_defs/src/x.rs`，`crates/rimworld_app/src/x.rs` 指 `crates/rimworld_app/src/x.rs`。`[推断]`/`[归纳]` 表示分析判断。

## A. 核心数据结构字段表

### A.1 `Sim`（`crates/rimworld_sim/src/sim.rs:138-249`，单一大结构，持有全部模拟状态）

| 字段 | 类型 | 语义 | 布局/备注 |
|---|---|---|---|
| `defs` | `Arc<GameDefs>` | 只读 Def 数据库 | 多 crate/前端共享；`Sim::load` 校验 `defs_fingerprint` |
| `map` | `Map` | 地图权威状态 | 见 A.2 |
| `path_grid` | `PathGrid` | 寻路代价网格（派生） | `with_seed`/`refresh_path_grid` 重建 |
| `pawns` | `Vec<Pawn>` | 全部 pawn | 按生成顺序遍历（`for i in 0..pawns.len()`） |
| `next_pawn_id` | `u32` | 下一个 PawnId | 单调递增，无回收 |
| `tick` | `u64` | 当前 tick | `tick()` 开始先 `+= 1` |
| `job_defs` | `JobDefs` | 从 Def 解析的常用 JobDef id | `JobDefs::resolve(&defs)` |
| `wander` | `WanderParams` | 默认游荡参数（等 tick 范围/半径） | 可由树节点参数覆盖 |
| `colonist_mood_offset` | `f32` | 难度 mood 偏移 | 0=普通 |
| `rng` | `Rand` | 全局随机流 | 存档保存 `(seed,iterations,stack)` |
| `projectiles` | `Vec<Projectile>` | 飞行中的弹道 | 每 tick `tick_projectiles` |
| `ground_rest_effectiveness` | `f32` | 无床休息效率（StatDef `valueIfMissing`） | 默认 0.8 |
| `default_update_rate` | `u32` | 新 pawn 的默认 interval 频率 | 初值 `OFFSCREEN_UPDATE_RATE=15` |
| `reservations` / `destinations` | `ReservationManager` / `DestinationManager` | 目标/站位预留 | 见 A.8 |
| `next_job_id` | `u64` | 下一 job 身份 | 每次 `start_job` +1 |
| `regions` | `Regions` | 区域/房间/连通分量（派生） | 可走性改变时重建 |
| `ingest_order` | `IngestionSpotOrder` | 进食站位持久洗牌序 | 存档保存 |
| `use_work_priorities` | `bool` | 玩家是否启用人工优先级（默认 false→humanlike 全按 3） | `work.rs:96-103` |
| `enroute` | `EnrouteManager` | 运往蓝图/框架的在途材料 | 预留清理时释放 |
| `latitude`/`longitude`/`start_day_of_year` | `f32`/`f32`/`i32` | 世界位置与起始日（无世界地图，场景常量） | `[推断]` 近似项 |
| `outdoor_temperature` | `f32` | 室外温度（°C） | 有 `climate` 时每 60 tick 刷新 |
| `climate` | `Option<Climate>` | tile 平均温度（`tile_temperature`） | `None` 表示常温度 |
| `room_temps` | `RoomTemps` | 每房间温度与均衡数据 | 见 A.10 |
| `steady_cycle`/`steady_seed`/`steady_order` | `usize`/`u32`/`Vec<Cell>` | 稳态抽检游标/种子/洗牌序 | `steady_order` 缓存，可重建 |
| `sky_glow_override` / `sky_glow`（在 map） | `Option<f32>` / `f32` | 调试覆盖/本 tick 天空光 | `plant.rs:294` sun_glow |
| `light_key` | `Option<u64>` | 光照网格对应的 `structure_revision` | 缓存键 |
| `room_signatures`/`queued_roof_rooms`/`roof_collapse` | `HashSet<u64>`/`Vec<u64>`/`Vec<Cell>` | 房间形状签名、自动屋顶队列、坍塌缓冲区 | 存档 `room_signatures` 存有序 Vec |
| `last_swings` | `Vec<(PawnId, Swing)>` | 自上次 `take_swings` 的近战结果 | 前端动画 |
| `wild` | `farming::WildPlants` | 野生植物再生状态 | 存档保存 |
| `corpses` | `BTreeMap<ItemId, PawnId>` | 尸体物品→死亡 pawn | 确定性遍历 |
| `power` | `power::PowerGrid` | 电网 | 见 A.11 |
| `research` | `researching::ResearchState` | 研究进度 | 存档保存 |
| `joy_cache` | `joy::JoyCache` | 娱乐相关财富/房间缓存 | 派生 |
| `bill_stacks` | `Mutex<cook::BillStacks>` | 工作台账单 | `#![forbid(unsafe_code)]` 下的内部可变权宜 |
| `recipe_filters` / `stored_counts` | `BTreeMap` | 配方过滤与库存计数（派生） | `update_resource_counts` 重建 |
| `work_query`/`work_query_out` | `Option<WorkTarget>`/`Vec<...>` | 浮菜单 "Prioritize" 查询通道 | 临时 |

### A.2 `Map`（`crates/rimworld_sim/src/map.rs:334-430`）与 `Item`/`Structure`/`Door`/`Constructible`

| 结构 | 关键字段（类型） | 说明 |
|---|---|---|
| `Map` | `terrain: Grid<DefId<TerrainDef>>`, `buildings: Grid<Option<DefId<ThingDef>>>`, `building_stuff: Grid<Option<DefId<ThingDef>>>`, `home: Grid<bool>`, `storage: Storage`, `items: Vec<Item>`, `structures: Vec<Structure>`, `constructibles: Vec<Constructible>`, `doors: Vec<Door>`, `plants: Vec<Plant>`, `plant_grid: Grid<Option<ItemId>>`, `plant_index: HashMap<ItemId, usize>`(skip), `growing: Vec<GrowingZone>`, `growing_at: Grid<Option<usize>>`, `roofs/natural_roofs/build_roof: Option<Grid<...>>`, `under_terrain: Option<Grid<...>>`, `*_designations: Vec<...>`, `item_meta: BTreeMap<ItemId, ItemMeta>`, `mined: Vec<(Cell,i32,f32)>`, `sky_glow: f32`, `light: Option<Grid<LightCell>>`(skip), `*_revision: u64` | 见 `map.rs:334-430`；稠密 Grid + 保序 Vec 混合 |
| `Item` | `id: ItemId(u32)`, `def: DefId<ThingDef>`, `position: Cell`, `stack_count: u32`, `thickness: u32`(污物), `grow_tick: i64`, `rot: f32`, `id_number: i32`, `hit_points: Option<i32>`, `disappear_after: i64`, `forbidden: bool` | `map.rs:26-60`；`is_filth()` = thickness>0 |
| `ItemMeta` | `ingredients: Vec<DefId<ThingDef>>`, `poison_pct: f32`, `poison_cause: PoisonCause{Unknown,IncompetentCook,FilthyKitchen}` | `map.rs:259-279` 熟食隐藏状态 |
| `Structure` | `id: ItemId`, `def: DefId<ThingDef>`, `stuff: Option<DefId<ThingDef>>`, `footprint: Footprint{center: Cell, rot: Rot4, size: (i32,i32)}`, `owners: Vec<PawnId>`, `fuel: f32`, `id_number: i32`, `edifice: bool`, `power: StructurePower` | `map.rs:222-250`；`StructurePower { on, output, stored, switch_on, connect_parent, target_temperature, want_switch_on, high_power, broken_down }`（`map.rs:282-310`） |
| `Constructible` | `id: ItemId`, `stage: ConstructStage{Blueprint,Frame}`, `building: Buildable{Thing(DefId),Floor(DefId)}`, `stuff`, `position`, `rotation: Rot4`, `size: (i32,i32)`, `resources: Vec<(DefId<ThingDef>,u32)>`, `work_done: f32` | `map.rs:96-145`；`footprint()`/`delivered()`/`add_resource()` |
| `Door` | `cell: Cell`, `open: bool`, `ticks_since_open: i32`, `ticks_until_close: i32`, `last_friendly_touch: i64`, `ticks_to_open: i32`, `close_delay: i32`, `id_number: i32`, `powered: bool` | `map.rs:151-215`；常量 `DOOR_CLOSE_DELAY_TICKS=110`、`DOOR_TOUCH_MEMORY_TICKS=120`（`map.rs:148-150`） |
| `GrowingZone` | `cells: Vec<Cell>`, `plant: DefId<ThingDef>`, `allow_sow: bool`, `allow_cut: bool`, `label_number: u32`, `color: Option<[f32;4]>` | `map.rs:317-331` |

### A.3 `Pawn`（`crates/rimworld_sim/src/pawn.rs:56-165`，`Vec<Pawn>`，AoS）

| 字段 | 类型 | 语义 |
|---|---|---|
| `id` / `name` / `kind` / `race` | `PawnId` / `String` / `DefId<PawnKindDef>` / `DefId<ThingDef>` | 身份与 Def 引用 |
| `position` | `Cell` | 权威格坐标（中途为离开的格） |
| `move_costs` / `base_move_speed` / `move_glow_curve` / `move_capacity_factor` | `MoveCosts` / `f32` / `Vec<(f32,f32)>` / `f32` | 当前/基础移动成本、光照曲线、健康能力因子 |
| `step` / `path` / `destination` / `rotation` | `Option<Step>` / `VecDeque<Cell>` / `Option<Cell>` / `Rot4` | 当前步、剩余路径、目的格、朝向 |
| `job` / `job_id` / `think_tree` / `think_trail` | `Option<Job>` / `u64` / `Option<DefId<ThinkTreeDef>>` / `Vec<String>` | 当前任务与调试轨迹 |
| `next_idle_is_wait` / `asleep` / `timetable` | `bool` / `bool` / `Option<Vec<TimeAssignment>>` | 空闲交替、睡眠、24h 日程 |
| `needs` / `skills` / `mood` / `mind` | `Needs` / `Skills` / `Option<MoodState>` / `MindState` | 需求、技能、心情、精神状态 |
| `health` / `apparel` / `equipment` / `stance` / `stance_until` / `drafted` | `Health` / `Vec<WornApparel>` / `Option<Equipped>` / `Option<Stance>` / `u64` / `bool` | 健康、服装护甲、武器、姿态/冷却、征召 |
| `carried` / `carried_pawn` / `carried_by` / `owned_bed` | `Option<Carried>` / `Option<PawnId>` / `Option<PawnId>` / `Option<ItemId>` | 手持、背人、被背、床位 |
| `target_queue` / `target_queue_b` / `count_queue` / `placed_things` | `Vec<ItemId>` / `Vec<ItemId>` / `Vec<u32>` / `Vec<(ItemId,u32)>` | job 目标/原料/数量/已放置 |
| `id_number` / `update_rate` / `tick_delta` / `move_ready_tick` | `i32` / `u32` / `u32` / `u64` | 哈希号、分频、累计 delta、路径就绪 tick |
| `work` / `carrying_capacity` / `stat_overrides` / `filth` / `crawl_break_next` | 混合 | 工作设置、负重、调试覆盖、脚底污物、爬行中断标志 |

### A.4 健康（`crates/rimworld_sim/src/health.rs:30-61`）与心情（`mood.rs:34-156`、`655-704`）

| 结构 | 字段（类型） | 语义 |
|---|---|---|
| `Hediff` | `def: DefId<HediffDef>`, `part: Option<usize>`, `severity: f32`, `age_ticks: i64`, `comps: HediffComps` | 伤病/状态；`part` 指向 `BodyDef.parts` 下标 |
| `HediffComps` | `initialized: bool`, `severity_per_day: f32`, `disappears_after: i64`, `tend_ticks_left: i32`, `tend_quality: f32` | 首次 200-tick comp 时掷定 |
| `Health` | `hediffs: Vec<Hediff>`, `downed: bool`, `dead: bool` | 派生状态由 `check_health_state` 计算 |
| `DamageResult` | `parts_hit: Vec<usize>`, `total_damage: f32`, `destroyed: Vec<usize>`, `deflected: bool` | 一次伤害的结果 |
| `Armor` / `ArmorLayer` | `layers: Vec<ArmorLayer>`, `natural: ArmorLayer`, `penetration: f32`；层含 `groups/sharp/blunt/heat` | 由 `armor_of` 构造（`sim.rs:974-1015`） |
| `MoodState` | `level: f32`, `memories: Vec<Memory>`, `situational: Vec<Situational>`(skip), `situational_dirty`(skip), `instant_cache: Option<(u64,f32)>`(skip), `last_light_tick: i64`, `last_outdoor_tick: i64`, `observe_in: i32`(skip) | 心情状态 |
| `Memory` | `def`, `stage: usize`, `age: i32`, `mood_power_factor: f32`, `mood_offset: i32`, `permanent: bool`, `duration_override: i32` | 记忆想法 |
| `MentalBreaker` | `cooldown: i32`, `below_extreme: i32`, `below_major: i32`, `below_minor: i32` | 崩溃阈值计数器 |
| `MindState` | `breaker: MentalBreaker`, `mental_state: Option<MentalState>`, `think_data: BTreeMap<i32,i64>` | 精神崩溃与 ChancePerHour 记忆 |
| `MentalState` | `def: DefId<MentalStateDef>`, `age: i32`, `caused_by_mood: bool`, `force_recover_after: i32` | 进行中的精神状态 |
| `Needs` / `Need` | `list: Vec<Need>`, `rates: NeedRates{hunger_rate, rest_fall_rate_factor, rest_rate_multiplier}`, `rest_ticks_at_zero: u32`, `joy: JoyState`；`Need{def, kind, level, max, want_eat}` | 按 `NeedDef.listPriority` 排序 |
| `Skills` | `levels: BTreeMap<String,i32>`, `xp: BTreeMap<String,f32>`, `xp_today`, `passions: BTreeMap<String,Passion>`, `last_midnight_reset: i64` | 技能 0–20、经验、热情 |

### A.5 预留（`crates/rimworld_sim/src/reservation.rs:27-67, 251-266`）

| 结构 | 字段（类型） | 语义 |
|---|---|---|
| `Target` | `Item(ItemId)` / `Cell(Cell)` / `Ceiling(Cell)` / `Floor(Cell)` / `Pawn(PawnId)` | 预留对象；Ceiling/Floor 与站位 Cell 分层 |
| `Claimant` | `pawn: PawnId`, `has_faction: bool` | 预留者；当前所有有阵营者都视为玩家阵营 |
| `Reservation` | `claimant`, `job: JobId`, `target: Target`, `max_pawns: i32`, `stack_count: i32` | `stack_count=-1 (STACK_ALL)` 表示整堆 |
| `ReservationManager` | `rows: Vec<Reservation>` | 线性表；`can_reserve/reserve/release/release_claimed_by/release_all_claimed_by/release_all_for_target/release_others_on/reservers_of` |
| `Destination` | `cell: Cell`, `pawn: PawnId`, `job: Option<JobId>`, `obsolete: bool` | job 结束后 `job=None` 仍占位 |
| `DestinationManager` | `rows: Vec<Destination>` | `can_reserve(cell,searcher,drafted_only)`/`reserve`/`release_claimed_by` |

### A.6 区域/房间/温度/电网/存档结构

| 结构 | 字段（类型） | 语义 |
|---|---|---|
| `Region`（`region.rs:93-103`） | `id: RegionId`, `kind: RegionType{Normal,Portal,ImpassableFreeAir}`, `extents: Rect`, `cell_count: usize`, `links: Vec<usize>` | 12×12 块内 4 连通同类型分量；门为单格 Portal |
| `Link`（`region.rs:113-117`） | `regions: [Option<RegionId>;2]` | 边界段 `Span{root,north,len}` 连接两区域 |
| `Regions`（`region.rs:119-131`） | `grid: Grid<Option<RegionId>>`, `regions: Vec<Region>`, `links: Vec<Link>`, `room_of: Vec<Option<usize>>`, `component_of: Vec<Option<usize>>` | `room_of`: Normal+ImpassableFreeAir 经链接不穿门成室，门自成一室；`component_of`: 含门连通 |
| `RoomTemps`（`crates/rimworld_sim/src/sim/temperature.rs:26-46`） | `temps: Vec<f32>`, `cycle: Vec<usize>`, `data: Vec<RoomData>`, `roof_revision: Option<u64>`；`RoomData{cells, doorway, uses_outdoor, no_roof, thin_roof, equalize: Vec<Cell>}` | 每房间温度、墙均衡采样游标/数据 |
| `PowerNet`（`crates/rimworld_sim/src/sim/power.rs:34-46`） | `transmitters: Vec<ItemId>`, `traders: Vec<ItemId>`, `batteries: Vec<ItemId>`, `cells: Vec<Cell>` | 一个电网 |
| `PowerGrid`（`crates/rimworld_sim/src/sim/power.rs:56-66`） | `nets: Vec<PowerNet>`, `pending: Vec<PowerAction>`, `children: BTreeMap<ItemId, Vec<ItemId>>` | 延迟动作队列 + 连接父子关系 |
| `PowerAction` | `RegisterTransmitter(ItemId, Footprint)` / `DeregisterTransmitter(ItemId, Footprint)` / `RegisterConnector(ItemId)` / `DeregisterConnector(ItemId)` | 在 `update_power_nets` 三遍处理 |
| `SaveGame`（`crates/rimworld_sim/src/sim/save.rs:40-90`） | `version: u32`, `defs_fingerprint: u64`, `tick: u64`, `map: Map`, `pawns: Vec<Pawn>`, `next_pawn_id: u32`, `rng: Rand`, `reservations`, `destinations`, `next_job_id: JobId`, `ingest_order`, `use_work_priorities: bool`, `enroute`, `wander`, `default_update_rate: u32`, `latitude: f32`, `outdoor_temperature: f32`, `wild`, `start_day_of_year: i32`, `climate: Option<Climate>`, `longitude: f32`, `next_temperature_refresh: u64`, `room_signatures: Vec<u64>`, `queued_roof_rooms: Vec<u64>`, `roof_collapse: Vec<Cell>`, `steady_cycle: usize`, `steady_seed: u32`, `room_temps: Option<RoomTemps>`, `corpses: Vec<(ItemId,PawnId)>`, `power: PowerGrid`, `research: ResearchState`, `projectiles: Vec<Projectile>`, `bills: BillStacks` | 仅权威状态；派生重建 |

## B. 关键常量与参数表

| 领域 | 常量/参数 | 值 | 含义/锚点 |
|---|---|---|---|
| 时间 | `TICKS_PER_SECOND` / `TICKS_PER_HOUR` / `TICKS_PER_DAY` / `START_HOUR` | 60 / 2,500 / 60,000 / 6 | `sim.rs:88-95` |
| 分频 | `OFFSCREEN_UPDATE_RATE` | 15 | `rimworld_sim/src/camera.rs:16` |
| 分频 | 相机缩放 `SIZE_RANGE_MIN/MAX`、起始 `24` | 11 / 60 / 24 | `rimworld_sim/src/camera.rs:13-14`、`rimworld_app/src/camera.rs:20-23` |
| 分频 | `ZoomRange` 阈值 | 12、13.8、42、57 | `rimworld_sim/src/camera.rs:30-42` |
| 周期 | `NEED_INTERVAL_TICKS` | 150 | `needs.rs:12` |
| 周期 | `BODY_HEAT_INTERVAL` | 250 | `sim.rs:96` |
| 周期 | `PATH_START_LATENCY_TICKS` / `PATH_RECHECK_INTERVAL_TICKS` / `JOB_OVERRIDE_CHECK_TICKS` | 2 / 30 / 211 | `sim.rs:99-103` |
| 周期 | 技能 hash 间隔 / Hediff comp / 出血 / 愈合 | 200 / 200 / 60 / 600 | `sim.rs:1372`、`1106`、`1036-1037` |
| 周期 | 需求 | 150 | `sim.rs:1445` |
| 周期 | 植物长 tick | 2,000 | `plant.rs:17` |
| 周期 | 物品罕见 tick/腐坏 | 250 | `crates/rimworld_sim/src/sim/rot.rs:8` |
| 周期 | 房间温度均衡 | 每 120 tick（`%120==7`） | `crates/rimworld_sim/src/sim/temperature.rs:10-11`、`294-297` |
| 周期 | 门温度均衡 | 375（关）/ 34（开） | `crates/rimworld_sim/src/sim/temperature.rs:20-22` |
| 周期 | 热源推送 | 60 正常 / 250 罕见×4.1667 | `crates/rimworld_sim/src/sim/lighting.rs:9-12` |
| 周期 | 稳态抽检比例 | `0.0006×area`（约 36 次/天/格） | `crates/rimworld_sim/src/sim/steady.rs:13-15` |
| 周期 | 野生植物抽检比例 / MTB 单位 | `0.0001×area`；`wildPlantRegrowDays×60,000`，检查 10,000 tick | `crates/rimworld_sim/src/sim/farming.rs:520-556` |
| 周期 | ChancePerHour 最小间隔 | 2,500 tick | `think.rs:355-365` |
| 预留 | `MAX_FOOD_RESERVERS` | 10 | `sim.rs:109` |
| 预留 | `STACK_ALL` | -1 | `reservation.rs:25` |
| 寻路 | `IMPASSABLE` / `MAX_MOVE_TICKS` / `DIAGONAL_FACTOR` / `HEURISTIC_CELL_COST` / `COLONIST_HEURISTIC_STRENGTH` | 10,000 / 450 / 1.41421 / 13.0 / 1.0 | `path.rs:13-23` |
| 寻路 | A* 重开余量 | `ceil(cardinal×0.8)` | `path.rs:346-349` |
| 寻路 | `cost_paid_per_tick` | `max(1, total/450)` | `path.rs:164-166` |
| 寻路 | urgency 倍率 | Amble ×3 下限60；Walk ×2 下限50；Jog ×1；Sprint ×0.75 | `path.rs:149-156` |
| 区域 | `REGION_SIZE` | 12 | `region.rs:22` |
| 工作 | `MAX_PRIORITY` / `DEFAULT_PRIORITY` / `INITIAL_ACTIVE_WORKS` | 4 / 3 / 6 | `work.rs:24-28` |
| 工作 | giver 分数式 | `naturalPriority + (4-priority)×100000` | `work.rs:152-154` |
| 工作 | 搜索半径/初值 | 可达 9999、不可达 99999、全局初值 2.147e9、格子初值 99999、region 回退阈值 30 | `work.rs:30-35`、`425` |
| 工作 | `work_priority` 权重 | Anything 5.5 / Work 9.0 / Sleep 3.0 / Joy 2.0 | `work.rs:177-187` |
| 需求 | 食物/休息下降、休息恢复 | 2.6666667e-5 / 1.5833333e-5 / 0.005714286 每 150 tick | `needs.rs:14-18` |
| 需求 | 休息阈值 | 0.01 / 0.14 / 0.28；入睡 ≤0.75；醒 1.0 | `needs.rs:20-26` |
| 健康 | 致死总伤 / 清醒意识 / 痛休克默认阈值 | 150 / 0.3 / 0.8 | `health.rs:15-19` |
| 健康 | 止血/新鲜缺失时长 | 90,000 tick（约 1.5 天） | `health.rs:23-24` |
| 健康 | 包扎质量抖动 | ±0.25，夹到 `max_quality` | `health.rs:1118` |
| 健康 | 温度安全带/恢复 | comfy ±10；恢复 `severity×0.027` 夹 [0.0015,0.015] | `health.rs:1015-1025` |
| 健康 | 营养不良 | `0.0011325×(0.8+0.4t)` 每 150 tick | `health.rs:954-960` |
| 心情 | 初始心情 / 记忆老化步 | 0.5 / 150 | `mood.rs:15-20` |
| 心情 | 崩溃阈值 | `(t×1/7, t×0.5714286, t)`；低于阈值需 2000 tick；冷却 15,000 tick；MTB 0.5/0.8/4 天 | `mood.rs:563-621` |
| 心情 | `seek` 步长 | `rise×0.06` / `fall×0.06` 每 150 tick | `mood.rs:380-395` |
| 环境 | 房间均衡系数 | 墙 0.00017、采样比例 0.2、薄顶 5e-5、无顶 0.0007 | `crates/rimworld_sim/src/sim/temperature.rs:13-19` |
| 环境 | 门均衡系数 | 间隔 375/34，速率 1.0 | `crates/rimworld_sim/src/sim/temperature.rs:20-23` |
| 环境 | 气候缓存 | 60 tick | `climate.rs:9` |
| 环境 | 季节变化 | 赤道 3°C、南北纬最大 28°C、冷峰第 11 个十二分之一、日 ±7°C | `climate.rs:16-66` |
| 光 | 衰减 | `Lerp(1-d/r, 1/d², 0.4)`，距离单位 0.01 格 | `light.rs:89-120` |
| 电网 | 连接距离 / 最小储能开机 / 自放电 | 6 / 5.0 / 5.0 W | `crates/rimworld_sim/src/sim/power.rs:17-21` |
| 电网 | 开关机比例 | 每 `max(200/n,30)` tick 开 `max(round(n×0.05),1)`；每 20 tick 关约 5% | `crates/rimworld_sim/src/sim/power.rs:601-633` |
| 电力单位 | `WATTS_TO_WATT_DAYS_PER_TICK` | 1.6666667e-5 | `crates/rimworld_sim/src/sim/power.rs:16` |
| 地图 | 岩石/屋顶阈值 | 岩 >0.7；厚顶 >0.7×1.14；薄顶 >0.7×1.04；屋顶组 ≥20 格 | `native_mapgen.rs:24-26`、`384-397` |
| 地图 | 矿脉密度 | 4/8/11/15/16 每万格 | `native_mapgen.rs:78-88` |
| 地图 | 矿中心间距/尝试 | 平方距离 >25（5 格）、最多 1000 次 | `native_mapgen.rs:541-547` |
| 地图 | `map_seed` | `hash_combine(stable_hash(world_seed), tile×397)` | `native_mapgen.rs:140-156` |
| 战斗 | 闪避/近战地形抽签 | 0.04（结果不直接用，用于对齐抽签） | `crates/rimworld_sim/src/sim/combat.rs:177-180` |
| 战斗 | 射击精度段 | 3/12/25/40 格 | `ranged.rs:107-116` |
| 战斗 | 弹道拦截面 | 距离² ≥20.25（4.5 格）时 50% 落地/失准 | `crates/rimworld_sim/src/sim/ranged.rs:961-968` |
| 战斗 | 非目标拦截概率 | `0.5×clamp(bodySize,0.1,2.0)`（倒地远距 ×0.5） | `crates/rimworld_sim/src/sim/ranged.rs:987-1003` |
| 植物 | 光合/生长最小光 | `growMinGlow/growOptimalGlow` Def 字段；休息时段 0.25–0.8 之外 | `plant.rs:127-162` |
| 存档 | `SAVE_VERSION` | 1 | `crates/rimworld_sim/src/sim/save.rs:28` |
| 存档 | 指纹算法 | FNV-1a（偏移 `0xcbf29ce484222325`，素数 `0x0100_0000_01b3`），16 张表 defName | `crates/rimworld_sim/src/sim/save.rs:92-124` |
| 渲染 | `CELL_SIZE` | 32 世界单位/格 | `rimworld_app/src/view.rs:18` |
| 渲染 | 拖拽阈值/键盘平移 | 6.0 px / 700.0 px/s | `rimworld_app/src/camera.rs:17`、`34` |

## C. 核心算法伪代码/公式（≥3 段，均来自源码转写）

### C.1 固定 tick 与 pawn 间隔调度（`sim.rs:729-882`、`1356-1460`）

```
fn Sim::tick():
    tick += 1; t = tick
    map.sky_glow = sky_glow_override.unwrap_or(outdoor_glow())
    refresh_outdoor_temperature()        # 60 tick 缓存
    resolve_queued_roofs(); collapse_marked_roofs(); tick_room_temperatures()  # %120==7
    for i in 0..pawns.len():
        if pawns[i].health.dead: continue
        if is_hash_interval_tick(t, id_number, 250): push_body_heat(i)
        if pawns[i].carried_by.is_some(): interval_part(i); continue
        refresh_move_costs(i)
        if job is AttackMelee: melee_tick(i)
        predator_tick(i); stance_tick(i)
        busy = stance.is_some()
        ev = if busy || joy_tick_checks(i) { None } else { tick_job(i, t) }
        if path_failed was set: ev = Failed
        dispatch ev -> end_job/ingest_pick_up/... (40+ handlers)
        handle_door_contact(i); sync_carried_pawn(i); verb_tick(i)
        if lying_awake && !moving && !job.forced && is_hash_interval_tick(t, id, 211):
            check_for_job_override(i)
        interval_part(i)
    for f in [tick_projectiles, tick_doors, tick_fuel, tick_power_comps, tick_heat_pushers,
              tick_temp_control, tick_door_temperatures, tick_rot, tick_plants, tick_wild_plants,
              process_exits, wild_animal_spawner_tick, tick_power_nets, tick_resource_counter,
              tick_breakdowns, tick_steady_effects, sync_corpses]: f()
    update_power_nets(); refresh_light()

fn interval_part(i):
    tick_delta += 1
    rate = clamp(update_rate, 1, 15)
    if tick_delta >= rate || is_tick_interval(t, hash_offset(id_number), rate):
        delta = tick_delta; tick_delta = 0; tick_interval(i, delta)

fn tick_interval(i, delta):
    if is_hash_interval_tick_delta(t, id, 200, delta): skills.interval(...)
    clean/haul/goto_build/build/sow/roof/mine/deconstruct/floor/smooth/harvest/research/joy/do_bill/
    attack_static/melee intervals (each checks its own hash interval)
    if Wait job expired (hash-aligned): end_job(true)
    health_interval(i, delta); if dead: return
    mind_state_interval(i, delta)
    if job.is_none() && carried_by.is_none(): find_and_start_job(i)
    if downed && moving LayDown && !can_crawl: end_job(false)
    if is_hash_interval_tick_delta(t, id, 150, delta):
        mood_need_interval(i); needs.interval(resting, hunger_factor, rng)
        joy_need_interval(i); malnutrition_interval(i)
        if exhausted && !asleep: start_involuntary_sleep(i)
```

### C.2 A* 搜索与移动代价（`path.rs:332-420`、`107-166`）

公式：
- `cardinal = clamp(60 / MoveSpeed, 1, 450)`，`diagonal = clamp(cardinal × 1.41421, 1, 450)`（`MoveCosts::from_move_speed`）。
- `step_cost(dir, cell_cost, urgency) = min(base + cell_cost, 450)`，再按 urgency 缩放并取整（`step_cost`，`path.rs:142-158`）。
- 启发式：`h(c) = ((dx+dz) - 0.58579004·min(dx,dz)) × 13.0 × heuristic_strength`，其中 `dx=|goal.x-c.x|, dz=|goal.z-c.z|`（`path.rs:349-354`）。
- 重开条件：Closed 节点仅当 `old_g > g + ceil(card×0.8)` 时重开（`path.rs:346-349`）。

```
fn search(grid, start, goal, is_dest, costs, strength):
    if is_dest(start): return empty path
    nodes = vec![Node{g:u32::MAX, f:0, h:0, parent:MAX, status:None}; area]   # O(area) 初始化
    frontier = 4-ary min-heap (game sift order)
    nodes[start] = Open{g:0}; frontier.push(start, 0)
    while (ci, f) = frontier.pop():
        if nodes[ci].Closed || f != nodes[ci].f: continue
        if is_dest(cell(ci)): reconstruct parents -> reverse -> Path{cells, cost:g}
        if expanded >= area: break
        cur = cell(ci)
        for dir in [N,S,E,W,NE,SE,SW,NW]:
            if !grid.can_step(cur, dir): continue
            next = cur + dir; ni = index(next)
            step = grid.raw_cost(next) + (diag if dir diagonal else card)
            g = nodes[ci].g + step
            match nodes[ni].status:
                None => h = heuristic(next)
                Open if nodes[ni].g <= g => continue
                Closed if nodes[ni].g <= g + reopen_margin => continue
            f = max(g + h, 0)
            nodes[ni] = Open{g, f, h, parent: ci}; frontier.push(ni, f)
        expanded += 1; nodes[ci] = Closed
    return NoPath
```

`can_step(from, dir)`：目标可走；对角步要求两正交侧格可走且不是 `fillPercent > 0.99` 的 full-fill 建筑（`path.rs:67-81`）。

### C.3 思考树求值与工作选择（`think.rs:222-575`、`work.rs:129-173, 534-656`）

```
fn eval_inner(node, ctx, depth, trail):
    match node.class:
      "ThinkNode_Priority": return first eval(child) that yields Some
      "ThinkNode_PrioritySorter":
          working = shuffle_by_random_insert(children, rng)
          loop:
              best = argmax over working where priority(c)>0 && c>=minPriority (strict >)
              if none: return None
              if let Some(res) = eval(working[best]): return Some(res)
              working.remove(best)
      "ThinkNode_Tagger": (job, tag) = eval_children; tag.or(node.tagToGive)
      "ThinkNode_Subtree": eval(defs.think_trees[treeDef].root)
      "ThinkNode_SubtreesByTag": trees where insert_tag == insertTag, sort desc insert_priority,
                                 first eval != None wins
      "ThinkNode_Conditional*": holds = condition(class, node, pawn) (None -> unsupported)
                                 if holds != invert: eval_children else None
      "ThinkNode_ChancePerHour_Constant":
          if tick < last_try+2500: None
          think_data[key] = tick
          seed = hash(hash(hash_offset(id), abs_tick/2500), hash(key, 26504059))
          rng.push_state_seeded(seed); ok = rng.mtb_event_occurs(mtb, 2500, 2500); rng.pop_state()
          if ok: eval_children else None
      "JobGiver_*": leaves (GetRest/GetFood/GetJoy/SeekSafeTemperature/Work/Manhunter/Orders/Wander...)
      _: ctx.unsupported.insert(class); None

fn giver_lists(defs, settings, manual, humanlike):
    enabled = [t for t in work_types if effective_priority(t) > 0]
    threshold = min priority among enabled t that has any non-emergency giver
    score(t) = natural_priority(t) + (4 - effective_priority(t)) * 100000
    stable-sort enabled by score desc
    emergency = [g in t.givers_by_priority for t in enabled, if g.emergency && prio(t) <= threshold]
    normal    = [g ... if !g.emergency || prio(t) > threshold]

fn try_issue_job(ctx, list, providers):
    last_prio = -999; remembered = None
    for g in list:
        if g.priority_in_type != last_prio && remembered.is_some(): break
        giver = providers(g) or NoWork
        if !pawn_can_use(g, giver, ctx): continue
        if (job, queue) = giver.non_scan_job(ctx): return WorkJob
        found = None
        if g.scan_things:
            set = giver.potential_things(ctx) or [i for i in map.items if giver.thing_request(i)]
            target = choose among set by (priority?, distance, reachability, validator)
        if g.scan_cells: target = best cell among giver.potential_cells(ctx)
        if target: remembered = (target, g, giver)
        if remembered and (job,queue) = giver.job_on_target(remembered): return WorkJob
        last_prio = g.priority_in_type
    return None
```

### C.4 房间温度与环境热（`crates/rimworld_sim/src/sim/temperature.rs:48-56, 106-133, 294-350`）

```
diff_adjusted(outdoor, t):
    d = outdoor - t
    return d                                if |d| < 100
    return sign(d)*100 + 5*(d - sign(d)*100) otherwise
each 120 ticks when (tick-1) % 120 == 7:
    for room r:
        if data[r].uses_outdoor: temps[r] = outdoor; continue
        if data[r].doorway: continue
        thin = 0 if thin_roof < 0.001 else diff_adjusted(outdoor,t)*thin_roof*5e-5*120
        open = 0 if no_roof  < 0.001 else diff_adjusted(outdoor,t)*no_roof*0.0007*120
        wall = wall_equalization(r, t, outdoor)
               # sample n = ceil(len(equalize_cells)*0.2) cells cyclically (cycle[r]++):
               # sum of (temp(neighbor room) - t) or (t + (outdoor-t)*0.5) - t when outside any room
               # wall = (sum/n) * count * 120 * 0.00017 / room_cells
        temps[r] = clamp(t + thin + open + wall, -273.15, 1000)

push_heat(cell c, energy):
    rooms = [room_at(c)] if room_at(c) else [room_at(n) for n in 8 neighbors if any]
    share = energy / len(rooms)
    for r in rooms: if !uses_outdoor(r): temps[r] = clamp(temps[r] + share / cells(r), -273.15, 1000)
```

`uses_outdoor`：房间任一格在地图边缘或 `open_sky_cells >= ceil(cells × 0.25)`（`crates/rimworld_sim/src/sim/temperature.rs:220-232`）。

### C.5 伤害与护甲结算（`health.rs:773-922`、`1161-1180`；`sim.rs:934-1015`）

```
fn apply_damage(health, defs, body, scale, bleed_factor, damage_def, amount, part, depth, armor, rng):
    if amount<=0 || health.dead: return empty
    dd = defs.damages[damage_def]
    p = part if valid & not missing else random_not_missing_part(depth, rng)   # weighted by coverage_abs
    dmg = amount; blunted=false
    if dd.armor_category:
        for layer in armor.layers.rev():                       # apparel outer -> inner
            if layer covers body.parts[p].groups:
                _ = round_random(dmg*0.25, rng)                # item wear roll, result unused
                blunted |= apply_armor(&dmg, penetration, layer.rating(cat), cat, rng)
                if dmg < 0.001: return deflected
        blunted |= apply_armor(&dmg, penetration, armor.natural.rating(cat), cat, rng)
        if dmg < 0.001: return deflected
        if blunted && Blunt exists: dd = defs.damages[Blunt]
    if outside non-core part && dmg >= part_health(p):
        over = (dmg - hp) / max_health(p)
        (lo,hi) = dd.overkill_pct_to_destroy_part
        if !rng.chance(inverse_lerp(lo, hi, over)): dmg = hp - 1
    hdef = hediff_skin/solid/default(dd, part_def[p])
    health.add_injury(Hediff{def:hdef, part:p, severity:dmg})
    if dd.harm_all_layers_until_outside && depth==Inside: add injury to each outer parent (severity>=1)
    return DamageResult

fn apply_armor(dmg, pen, rating, category, rng):
    r = max(rating - pen, 0); roll = rng.value()
    if roll < r*0.5: dmg = 0
    elif roll < r: dmg = round_random(dmg/2, rng); return category=="Sharp"
    return false
```

### C.6 随机数与 MTB（`rand.rs:11-25, 94-186`）

```
murmur_hash(seed, input):
    k = rotl(input * 0xCC9E2D51, 15) * 0x1B873593
    h = rotl(seed ^ k, 13) * 5 + 0xE6546B64
    h ^= 0xA8F3B65A; h ^= h>>16; h *= 0x85EBCA6B; h ^= h>>13; h *= 0xC2B2AE35; h ^= h>>16
    return h as i32

Rand::value() = float( (int() as f64 + 2^31) / (2^32 - 1) )
Rand::range(min,max): if max<=min: min; width=max-min; min + abs(int() % width)   # width 1 still draws
Rand::shuffle(list): for n from len down to 2: k = range_inclusive(0, n-1); swap(k, n-1)
Rand::mtb_event_occurs(mtb, unit, check_ticks):
    if mtb==inf: false; if mtb<=0: true; if unit<=0||check_ticks<=0: false
    chance = check_ticks / (mtb*unit)
    if chance < 1e-4: while chance<1e-4: chance*=8; gate/=8
                      if value() > gate: return false
    return value() < chance
```

### C.7 地图生成（`native_mapgen.rs:247-274, 344-441, 675-749`）

```
generate(defs, TileInput{world_seed,tile,size,hilliness,biome,...}):
    seed = hash_combine(stable_string_hash(world_seed), tile*397)
    rng = Rand::new(0); rng.push_state_seeded(seed)
    rock_types = forced_rocks or natural_rock_types(defs, biome, tile)   # stream seeded tile*397
    rock_noises = for each rock_type: seed = rng.range(0, i32::MAX);
                  Perlin(freq=0.005, lacunarity=2, persistence=0.5, octaves=6, seed, Medium)
    # Elevation/Fertility step (own sub-stream hash(seed, 826504671))
    base = Perlin(range_f32(0.015,0.0225), 2, 0.5, 3, range(0,i32::MAX), High)
    m = Displace(base, detail_freq=range_f32(0.03,0.06), strength=range_f32(5,10),
                 octaves=range_inclusive(4,5), seed=rng.int())
    m = RotateY(StretchX(m, range_f32(1.0,1.15)), range_f32(0.0,180.0))
    m = Displace(m, warp_freq=range_f32(0.01,0.02), warp_strength=range_f32(0,15),
                 warp_octaves=range_inclusive(3,4), seed=rng.int())
    m = ScaleBias(RotateY(StretchX(m, range_f32(1.0,1.15)), range_f32(0,180)), 0.5, 0.5)
    elevation = m.at(c) * hilliness.elevation_factor()
    fertility = ScaleBias(Perlin(0.021, 2, 0.5, 6, rng.range(0,i32::MAX), High), .5, .5).at(c)
    # Rocks step (own sub-stream hash(seed, 1182952823))
    for c: if e > 0.7: rock = argmax rock_noises; roof = Thick if e>0.7*1.14 else Thin if e>0.7*1.04
    remove roof groups (4-neighbor flood) with size < 20
    scatter_ores(...)   # count = round(width^2 / round(10000/per_10k)); 1000 tries; lump via irregular_lump
    # Terrain step (own sub-stream hash(seed, 262606459))
    per cell: patch makers (Perlin thresholds within fertility range) ->
              e in (0.55,0.61) & !noGravel -> gravel; e>=0.61 -> natural terrain of rock ->
              biome.terrains_by_fertility threshold -> Sand; rock forces natural terrain if supportsRock
```

### C.8 植物生长与太阳光（`plant.rs:117-208, 294-330`；`crates/rimworld_sim/src/sim/farming.rs:389-460`）

```
each plant p with (tick % 2000) == (id_number mod 2000):
    if !check_make_leafless(p, props, temp, now): remove (died)
    if temp > min_growth && temp < max_growth:              # growth_season_now
        if p.stage == Growing && !resting(day_percent):     # resting: !(0.25..=0.8).contains(day_percent)
            per_tick = 1/(60000*grow_days)
                       * (fertility*sensitivity + (1-sensitivity))
                       * (inverse_lerp(min_growth, min_optimal, temp) if temp<min_optimal else
                          inverse_lerp(max_growth, max_optimal, temp) if temp>max_optimal else 1)
                       * inverse_lerp(growMinGlow, growOptimalGlow, glow)
            growth = min(1, growth + per_tick*2000)
    age += 2000
    if limited_lifespan && age > lifespan: hit_points -= ceil(0.005*2000); die at <=0
```

`sun_glow`：以纬度旋转“太阳位置”向量、按年积日余弦加季节倾角 `curve2(latitude,(70,0.2),(75,1.5))`，再按 `(day_percent-0.5)*360°` 绕 Y 旋转求高度角（`plant.rs:294-330`）。

### C.9 电网 tick 与心情崩溃（`crates/rimworld_sim/src/sim/power.rs:577-636`；`mood.rs:563-653`；`crates/rimworld_sim/src/sim/mood.rs:364-400`）

```
power_net_tick(net):
    gain = sum(energy_per_tick(trader) for trader where power.on)
    stored = sum(battery.stored)
    if stored + gain >= -1e-7:
        reserve = stored - 5.0 if batteries nonempty && stored >= 0.1 else stored
        if reserve + gain >= 0:
            wanting = traders with !on && switch_on && !broken_down
            if wanting nonempty && tick % max(200/len(wanting), 30) == 0:
                k = max(round(len(wanting)*0.05), 1)
                for _ in 0..k: pick random w; e = energy_per_tick(w);
                               if !on && gain+stored >= -(e+1e-7): on = true; gain += e
            change_stored_energy(batteries, gain)     # surplus shuffled & shared by min acceptable; deficit shared evenly
    else if tick % 20 == 0:
        drawing = traders where on && energy_per_tick < 0
        k = max(round(len(drawing)*0.05), 1); turn off k random drawing traders

mental_breaker_interval (per pawn interval, delta):
    if cooldown > 0 && !asleep: cooldown -= delta
    thresholds = threshold * (1/7, 0.5714286, 1.0)
    update_counters(mood, thresholds): each counter += 150 if mood < threshold else 0
    desired = Extreme if below_extreme >= 2000 else Major if below_major >= 2000 else Minor if below_minor >= 2000 else None
    if cooldown <= 0 && test_mood_break(rng): pick break via Reservoir(commonality), enter mental state
    # recover: age += 30 per 30-tick hash; >=max_ticks or (>=min && mtb_event_occurs(recovery_mtb_days, 60000, 30))
    #          or force deadline or (recover_from_sleep && !awake)
```

### C.10 工作 giver 选目标的公式（`work.rs:383-421, 486-526`）

- 无优先级时 `closest_thing_global`：`d = dist_sq(position, thing_pos)`，跳过 `d > max_dist²` 或 `d >= closest` 或不可达/未通过 validator；严格更近才替换（`work.rs:395-419`）。
- 有优先级时：若 `p < best_prio` 或 (`approximately(p, best_prio)` 且 `d >= closest`) 则跳过；否则替换（`work.rs:409-418`）。
- `closest_thing_reachable`：将每个候选登记到它所有“可触及区域”，从 pawn 所在 region 做 BFS，每到一区域检查其候选并取最近；若在 `seen_regions >= 30` 时仍未找到，回退 `closest_thing_global(max=9999, reachable=true)`（`work.rs:486-526`）。

## D. 端到端调用链（≥1 条，均带锚点）

### D.1 右键移动命令（输入→状态→渲染→存档）

1. `Update` 的 `CameraInputSet` 产出 `PointerClicks.secondary`（`rimworld_app/src/camera.rs:50-62`、`93-100`）。
2. `UiSet::Widgets` 的 `map_float_menu` 构建菜单（`rimworld_app/src/ui/mod.rs:686-702`）；选中 "Go here" 后 `perform` 调 `sim.apply(Command::MoveTo{pawn,target})`（`rimworld_app/src/ui/float_menu.rs:157-185`）。
3. `Sim::apply`（`crates/rimworld_sim/src/sim.rs:654-682`）：
   - `order_destination`（`sim.rs:630-651`）若目标被占则按 Chebyshev 环找最近可走未占格；
   - `plan_path`（`sim.rs:602-611`）→ `find_path`（`path.rs:280-302`）→ A* `search`（`path.rs:332-420`）；
   - `drop_carried`（`sim.rs:2577`）→ `start_job(Job{ kind: Goto{target}, forced:true, urgency: Jog }, false)`（`sim.rs:1576`）。
4. 后续每个 Bevy `FixedUpdate`：`tick_sim`（`rimworld_app/src/main.rs:235-241`）→ `Sim::tick`（`sim.rs:729-882`）→ pawn 循环 `tick_job`（`sim.rs:3860`）→ `tick_movement`（`sim.rs:4124-4187`）→ `setup_next_step`（`sim.rs:4192-4258`）→ `Step` 推进（`path.rs:164-166` 每 tick 付款）→ 到达后 `path.is_empty()` 清 `destination` → 下一 tick `Ended(true)` → `end_job`（`sim.rs:1488-1513`）起 `Wait(1)` 或重新思考。
5. 渲染：`view.rs` 的 `sync_pawns`（`rimworld_app/src/view.rs:141-152`）每帧 `pawns().find(id)` → `Pawn::visual_position()`（`pawn.rs:171-184`）→ `sim_to_world`（`view.rs:31-34`）→ `Transform`；纹理/朝向由 `update_pawn_sprites`（`rimworld_app/src/graphics.rs:941-980`）更新；相机变化时 `update_rates_from_camera`（`view.rs:154-182`）写回 `set_update_rate`（`sim.rs:3375`）。
6. 存档：`quick_save_load`（`rimworld_app/src/main.rs:196-233`）Ctrl+F5 → `sim.0.save()`（`crates/rimworld_sim/src/sim/save.rs:154-195`）→ JSON 写 `saves/quicksave.json`；`SaveGame` 含 `pawns/map/rng/reservations/destinations/...`（`save.rs:40-90`）。Ctrl+F9 → `Sim::load`（`save.rs:199-253`）重建 `path_grid/regions/job_defs` 并恢复，清空 UI 状态（`main.rs:215-226`）。

### D.2 框选拖拽建仓库区

`Update` 的 `UiSet::End` 后 `DesignatorSet`（`rimworld_app/src/ui/designator.rs:722-733`）运行 `designator_input`（`736-812`）：`PointerClicks.primary_drag_end` → `drag_cells` 得格集 → `designate`（`666-712`）：
- `Des::Zone(k)` → `sim.zone_add(k, sel.selected_zone(), cells)`（`crates/rimworld_sim/src/sim/zones.rs:298`）写入 `Map.storage`/`growing`；`Des::Order(d)` → `sim.designate_cells(d, cells)`（`crates/rimworld_sim/src/sim/designators.rs:292-360`）；`Des::Build(def)` → `sim.can_place_blueprint`/`sim.place_blueprint_rotated`（`crates/rimworld_sim/src/sim/construction.rs:986`）。
- 同帧 `designator_preview`（`ui/designator.rs:814-870`）只读 `sim.zone_cells(z)` 绘制边缘；下一 tick `think_for`（`sim.rs:3475`）→ `JobGiver_Work`（`think.rs:550`）→ `try_issue_job`（`work.rs:534`）→ `HaulGeneral`（`work.rs:308` 附近 `impl WorkGiver`）生成搬运 job。

### D.3 思考到挥砍（战斗链）

`melee_interval`（`crates/rimworld_sim/src/sim/combat.rs:59-140`）→ `melee_swing_with`（`148-239`）→ `random_element_by_weight`（`region.rs:525`）选动词 → `dodge_chance`（`combat.rs:167-180`）→ `damage_pawn_full`（`sim.rs:934-973`）→ `armor_of`（`sim.rs:974-1015`）→ `health::apply_damage`（`health.rs:773-922`）→ `check_health_state`（`sim.rs:1164-1213`）；结果 `Swing` 收入 `last_swings`，前端 `take_swings`（`crates/rimworld_sim/src/sim/combat.rs:242-244`）取走。

## E. 证据锚点索引（符号 + 路径:行号，≥30 条，已逐条核对存在）

> 路径缩写：`crates/rimworld_sim/src/` = `crates/rimworld_sim/src/`；`crates/rimworld_app/src/` = `crates/rimworld_app/src/`；`crates/rimworld_defs/src/` = `crates/rimworld_defs/src/`。

| # | 符号/主题 | 路径:行号 |
|---|---|---|
| 1 | `Sim` 结构体 | `crates/rimworld_sim/src/sim.rs:138` |
| 2 | `Sim::with_seed` | `crates/rimworld_sim/src/sim.rs:257` |
| 3 | `Sim::apply` / `Command` | `crates/rimworld_sim/src/sim.rs:654`、`crates/rimworld_sim/src/sim.rs:116` |
| 4 | `Sim::tick` | `crates/rimworld_sim/src/sim.rs:729` |
| 5 | `Sim::spawn_pawn` | `crates/rimworld_sim/src/sim.rs:487` |
| 6 | `Sim::damage_pawn_full` | `crates/rimworld_sim/src/sim.rs:934` |
| 7 | `Sim::armor_of` | `crates/rimworld_sim/src/sim.rs:974` |
| 8 | `Sim::push_body_heat` | `crates/rimworld_sim/src/sim.rs:1016` |
| 9 | `Sim::health_interval` | `crates/rimworld_sim/src/sim.rs:1033` |
| 10 | `Sim::hediff_interval` | `crates/rimworld_sim/src/sim.rs:1084` |
| 11 | `Sim::check_health_state` | `crates/rimworld_sim/src/sim.rs:1164` |
| 12 | `Sim::die` | `crates/rimworld_sim/src/sim.rs:1132` |
| 13 | `Sim::interval_part` | `crates/rimworld_sim/src/sim.rs:1356` |
| 14 | `Sim::tick_interval` | `crates/rimworld_sim/src/sim.rs:1370` |
| 15 | `Sim::end_job` / `find_and_start_job` | `crates/rimworld_sim/src/sim.rs:1488`、`1516` |
| 16 | `Sim::start_job` / `cleanup_job` | `crates/rimworld_sim/src/sim.rs:1576`、`1562` |
| 17 | `Sim::check_for_job_override` | `crates/rimworld_sim/src/sim.rs:2275` |
| 18 | `Sim::ingest_pick_up` / `haul_pick_up` | `crates/rimworld_sim/src/sim.rs:2318`、`2874` |
| 19 | `Sim::refresh_path_grid` / `rebuild_regions` | `crates/rimworld_sim/src/sim.rs:3202`、`3216` |
| 20 | `Sim::spawn_item` | `crates/rimworld_sim/src/sim.rs:3226` |
| 21 | `Sim::think_for` | `crates/rimworld_sim/src/sim.rs:3475` |
| 22 | `Sim::tick_job` / `tick_movement` | `crates/rimworld_sim/src/sim.rs:3860`、`4124` |
| 23 | `Sim::setup_next_step` | `crates/rimworld_sim/src/sim.rs:4192` |
| 24 | `JobKind` / `SowStage` 等 | `crates/rimworld_sim/src/job.rs:57`、`284` |
| 25 | `ThinkResult` / `ThinkContext` | `crates/rimworld_sim/src/think.rs:207`、`162` |
| 26 | `think` / `eval` / `eval_inner` | `crates/rimworld_sim/src/think.rs:222`、`251`、`279` |
| 27 | `condition` / `priority` | `crates/rimworld_sim/src/think.rs:667`、`645` |
| 28 | `seek_safe_temperature` | `crates/rimworld_sim/src/think.rs:587` |
| 29 | `work_giver_for` | `crates/rimworld_sim/src/think.rs:832` |
| 30 | `get_food` / `exit_map_random` | `crates/rimworld_sim/src/think.rs:1041`、`1128` |
| 31 | `WorkSettings` | `crates/rimworld_sim/src/work.rs:40` |
| 32 | `giver_lists` | `crates/rimworld_sim/src/work.rs:129` |
| 33 | `WorkGiver` trait | `crates/rimworld_sim/src/work.rs:257` |
| 34 | `closest_thing_global` | `crates/rimworld_sim/src/work.rs:383` |
| 35 | `closest_thing_reachable` | `crates/rimworld_sim/src/work.rs:486` |
| 36 | `try_issue_job` | `crates/rimworld_sim/src/work.rs:534` |
| 37 | `ReservationManager::can_reserve` | `crates/rimworld_sim/src/reservation.rs:84` |
| 38 | `ReservationManager::reserve` | `crates/rimworld_sim/src/reservation.rs:170` |
| 39 | `DestinationManager` | `crates/rimworld_sim/src/reservation.rs:264` |
| 40 | `PathGrid` / `PathError` | `crates/rimworld_sim/src/path.rs:27`、`175` |
| 41 | `MoveCosts::from_move_speed` | `crates/rimworld_sim/src/path.rs:110` |
| 42 | `MoveCosts::step_cost` | `crates/rimworld_sim/src/path.rs:142` |
| 43 | `cost_paid_per_tick` | `crates/rimworld_sim/src/path.rs:164` |
| 44 | `Frontier`（4 叉堆） | `crates/rimworld_sim/src/path.rs:218` |
| 45 | `find_path` / `find_path_touch` / `search` | `crates/rimworld_sim/src/path.rs:280`、`304`、`332` |
| 46 | `region.rs` `Regions::build` | `crates/rimworld_sim/src/region.rs:152` |
| 47 | `assign_rooms` / `flood` | `crates/rimworld_sim/src/region.rs:181`、`202` |
| 48 | `Regions::traverse` | `crates/rimworld_sim/src/region.rs:442` |
| 49 | `Map` 结构体 | `crates/rimworld_sim/src/map.rs:334` |
| 50 | `Map::build_path_grid` | `crates/rimworld_sim/src/map.rs:1278` |
| 51 | `Map::spawn_item` / `add_to_stack` | `crates/rimworld_sim/src/map.rs:504`、`539` |
| 52 | `Map::remove_plant` / `set_terrain` / `take_from_item` | `crates/rimworld_sim/src/map.rs:953`、`1023`、`1260` |
| 53 | `Pawn` 结构体 / `visual_position` | `crates/rimworld_sim/src/pawn.rs:56`、`171` |
| 54 | `Cell`/`GridSize`/`Grid<T>` | `crates/rimworld_sim/src/grid.rs:21`、`76`、`107` |
| 55 | `hash_combine_int` / `hash_offset` / `is_hash_interval_tick_delta` | `crates/rimworld_sim/src/hash.rs:8`、`16`、`28` |
| 56 | `murmur_hash` / `Rand` / `mtb_event_occurs` / `Reservoir` | `crates/rimworld_sim/src/rand.rs:11`、`30`、`158`、`197` |
| 57 | `netsort::sort` | `crates/rimworld_sim/src/netsort.rs:14` |
| 58 | `native_mapgen::generate` | `crates/rimworld_sim/src/native_mapgen.rs:344` |
| 59 | `map_seed` / `natural_rock_types` / `elevation_module` | `crates/rimworld_sim/src/native_mapgen.rs:154`、`184`、`247` |
| 60 | `scatter_ores` / `terrain_step` | `crates/rimworld_sim/src/native_mapgen.rs:479`、`675` |
| 61 | `Plant` / `tick_long` / `sun_glow` | `crates/rimworld_sim/src/plant.rs:19`、`180`、`294` |
| 62 | `Needs` / `NeedKind` / `HungerCategory` | `crates/rimworld_sim/src/needs.rs:150`、`32`、`89` |
| 63 | `MoodState` / `total_mood_offset` / `seek` | `crates/rimworld_sim/src/mood.rs:121`、`319`、`380` |
| 64 | `MentalBreaker` / `select_break` / `MentalState::tick_should_recover` | `crates/rimworld_sim/src/mood.rs:554`、`623`、`678` |
| 65 | `Hediff` / `Health` | `crates/rimworld_sim/src/health.rs:30`、`57` |
| 66 | `HealthView::capacity` / `should_be_dead` | `crates/rimworld_sim/src/health.rs:571`、`620` |
| 67 | `apply_damage` / `apply_armor` | `crates/rimworld_sim/src/health.rs:773`、`1161` |
| 68 | `temperature_givers` / `tend` / `health_interval` | `crates/rimworld_sim/src/health.rs:1008`、`1086`、`1189` |
| 69 | `MeleeVerb` / `melee_verbs` / `dodge_chance` | `crates/rimworld_sim/src/combat.rs:13`、`26`、`167` |
| 70 | `hit_report` / `decide_shot` / `covers` | `crates/rimworld_sim/src/ranged.rs:409`、`531`、`334` |
| 71 | `Sim::tick_room_temperatures` / `push_heat` / `wall_equalization` | `crates/rimworld_sim/src/sim/temperature.rs:294`、`106`、`333` |
| 72 | `Sim::power_net_tick` / `change_stored_energy` | `crates/rimworld_sim/src/sim/power.rs:577`、`638` |
| 73 | `Sim::refresh_light` / `tick_heat_pushers` | `crates/rimworld_sim/src/sim/lighting.rs:88`、`121` |
| 74 | `Sim::tick_steady_effects` / `tick_rot` | `crates/rimworld_sim/src/sim/steady.rs:35`、`crates/rimworld_sim/src/sim/rot.rs:29` |
| 75 | `Sim::save` / `load` / `forget_unsaved_state` / `SAVE_VERSION` | `crates/rimworld_sim/src/sim/save.rs:154`、`199`、`133`、`28` |
| 76 | `Sim::tick_plants` / `tick_wild_plants` / `outdoor_glow` | `crates/rimworld_sim/src/sim/farming.rs:389`、`494`、`62` |
| 77 | `Sim::mood_need_interval` / `mind_state_interval` | `crates/rimworld_sim/src/sim/mood.rs:280`、`336` |
| 78 | `Sim::melee_interval` / `melee_swing_with` | `crates/rimworld_sim/src/sim/combat.rs:59`、`148` |
| 79 | `Sim::stance_tick` / `try_cast_shot` / `impact` | `crates/rimworld_sim/src/sim/ranged.rs:505`、`630`、`1013` |
| 80 | `Sim::designate_cells` | `crates/rimworld_sim/src/sim/designators.rs:292` |
| 81 | `Sim::zone_add` / `zone_delete_cells` | `crates/rimworld_sim/src/sim/zones.rs:298`、`371` |
| 82 | `Sim::place_blueprint_rotated` | `crates/rimworld_sim/src/sim/construction.rs:986` |
| 83 | `Scenario` `starting_things` / `spawn_starting_food` | `crates/rimworld_sim/src/scenario.rs:11`、`66` |
| 84 | `ThinkNodeSpec` / `ThinkTreeDef`（defs） | `crates/rimworld_defs/src/think.rs:15`、`82` |
| 85 | `merge_into` / `resolve_all`（defs） | `crates/rimworld_defs/src/inherit.rs:39`、`81` |
| 86 | `load_packs`（defs） | `crates/rimworld_defs/src/loader.rs:45` |
| 87 | `ActivePackages` / `parse_document`（defs） | `crates/rimworld_defs/src/xml.rs:100`、`143` |
| 88 | `DefTable` / `DefDatabase`（defs） | `crates/rimworld_defs/src/database.rs:19`、`41` |
| 89 | `DefId` / `GameDefs` / `from_database` | `crates/rimworld_defs/src/typed.rs:18`、`3362`、`3396` |
| 90 | `main` / `tick_sim` / `quick_save_load` | `crates/rimworld_app/src/main.rs:32`、`235`、`196` |
| 91 | `boot` / `Args::parse` | `crates/rimworld_app/src/boot.rs:189`、`65` |
| 92 | `sync_pawns` / `update_rates_from_camera` | `crates/rimworld_app/src/view.rs:141`、`154` |
| 93 | `CameraIntent` / `CameraInputSet` / `spawn_camera` | `crates/rimworld_app/src/camera.rs:38`、`83`、`111` |
| 94 | `UiSet` / `UiPlugin` / `load_font` | `crates/rimworld_app/src/ui/mod.rs:633`、`662`、`716` |
| 95 | `designator_input` / `designate` / `DesignatorSet` | `crates/rimworld_app/src/ui/designator.rs:736`、`666`、`722` |
| 96 | `float_menu::perform` | `crates/rimworld_app/src/ui/float_menu.rs:157` |
| 97 | `sync_item_sprites` / `spawn_textured_terrain` / `sync_pawn_views` / `update_pawn_sprites` | `crates/rimworld_app/src/graphics.rs:316`、`499`、`806`、`941` |
| 98 | `ScriptPlugin`（PreUpdate） | `crates/rimworld_app/src/script.rs:242-250` |
| 99 | `AutoTestPlugin` | `crates/rimworld_app/src/autotest.rs:38-48` |
| 100 | `rimworld_sim::camera::CameraView::update_rate` | `crates/rimworld_sim/src/camera.rs:84-89` |

（注：E 节各条已用脚本核对文件存在且行号范围合法；“Sim::...”符号仅写模块名时按同节上下文理解。）

## F. 术语/枚举速查

| 术语/枚举 | 取值/成员 | 语义 | 锚点 |
|---|---|---|---|
| `Command` | `MoveTo { pawn: PawnId, target: Cell }` | 前端唯一外部命令 | `sim.rs:115-118` |
| `JobKind` | `Goto`, `Wait`, `LayDown`, `Ingest`, `Clean`, `Haul`, `HaulToContainer`, `FinishFrame`, `Sow`, `BuildRoof`, `Deconstruct`, `Mine`, `AffectFloor`, `SmoothWall`, `Rescue`, `FeedPatient`, `TendPatient`, `FixBrokenDown`, `Research`, `DoBill`, `Joy`, `Flick`, `Refuel`, `WaitCombat`, `Hunt`, `Flee`, `Equip`, `PredatorHunt`, `ExitMap`, `IngestInPlace`, `PlaceNoCostFrame`, `AttackStatic`, `AttackMelee`, `Harvest` 等 | 每个 JobDriver 的数据与阶段 | `job.rs:57-282` |
| 阶段枚举 | `SowStage`, `DeconstructStage`, `MineStage`, `RefuelStage`, `RoofStage`, `FeedStage`, `FixStage`, `ResearchStage`, `DoBillStage`, `JoyStage`, `FlickStage`, `TendStage`, `PlantWorkStage`, `ContainerStage`, `BuildStage` 等 | 驱动状态机 | `job.rs:284-470+` |
| `JobEvent` | `None`, `Ended(bool)`, `ArrivedAtFood`, `ArrivedAtChewSpot`, `DoneChewing`, `ArrivedAtFoodInPlace`, `ArrivedAtCorpse`, `ArrivedAtExit`, `ArrivedAtFilth`, `CleanTargetLost`, `ArrivedAtHaulSource`, `ArrivedAtHaulCell`, `ArrivedAtContainerSource`, `ArrivedAtContainer`, `ArrivedAtFrame`, `ArrivedToSow`, `ArrivedToRoof`, `ArrivedToFloor`, `ArrivedToWall`, `ArrivedAtPatient`, `ArrivedAtBedWithPatient`, `ArrivedAtFoodForPatient`, `ArrivedToFeed`, `FedPatient`, `ArrivedToTend`, `TendDone`, `ArrivedAtFuel`, `ArrivedToMine`, `ArrivedToDeconstruct`, `ArrivedToFlick`, `ArrivedToEquip`, `ArrivedToPlaceFrame`, `HuntTick`, `Flicked`, `ArrivedToResearch`, `ArrivedForJoy`, `ArrivedAtIngredient`, `ArrivedAtTableWithIngredient`, `ArrivedToWorkBill`, `BillTableUsed`, `ArrivedAtComponent`, `ArrivedToFix`, `Fixed`, `ArrivedToRefuel`, `RefuelDone`, `ArrivedToHarvest`, `HarvestTargetLost`, `Failed`, `PatherError` | driver→Sim 的返回值 | `sim.rs:3743-3801` |
| `LocomotionUrgency` | `Amble`, `Walk`, `Jog`(默认), `Sprint` | 移动速度档 | `path.rs:85-93` |
| `Rot4` | `North`, `East`, `South`(默认), `West` | 朝向 | `job.rs:16-21` |
| `RegionType` | `Normal`, `Portal`, `ImpassableFreeAir` | 区域类型 | `region.rs:33-41` |
| `Target`（预留） | `Item(ItemId)`, `Cell(Cell)`, `Ceiling(Cell)`, `Floor(Cell)`, `Pawn(PawnId)` | 预留对象 | `reservation.rs:27-38` |
| `PowerAction` | `RegisterTransmitter`, `DeregisterTransmitter`, `RegisterConnector`, `DeregisterConnector` | 电网延迟动作 | `crates/rimworld_sim/src/sim/power.rs:49-54` |
| `OrderDesignator` | `Cancel`, `Deconstruct`, `Mine`, `HarvestWood`, `CutPlants`, `Harvest`, `Hunt`, `SmoothSurface`, `RemoveFloor` | 命令设计器 | `crates/rimworld_sim/src/sim/designators.rs:28-39` |
| `ZoneKind` / `ZoneRef` | `Stockpile`, `DumpingStockpile`, `Growing`；`Stockpile(ZoneId)`/`Growing(usize)` | 区域类型 | `crates/rimworld_sim/src/sim/zones.rs:13-29` |
| `TimeAssignment` | `Anything`, `Work`, `Sleep`, `Joy`, `Meditate`（见 `work_priority`） | 日程分配 | `work.rs:177-187` |
| `NeedKind` / `HungerCategory` / `RestCategory` / `JoyCategory` | Food/Rest/Joy；Fed<Hungry<UrgentlyHungry<Starving；Rested<Tired<VeryTired<Exhausted；Empty<VeryLow<Low<Satisfied<High<Extreme | 需求分类 | `needs.rs:30-34`、`89`、`114-170` |
| `ConstructStage`/`Buildable` | `Blueprint`/`Frame`；`Thing(DefId)`/`Floor(DefId)` | 蓝图/框架 | `map.rs:68-94` |
| `PoisonCause` | `Unknown`, `IncompetentCook`, `FilthyKitchen` | 食物中毒原因 | `map.rs:255-263` |
| `RotStage` | `Fresh`, `Rotting`, `Dessicated` | 腐坏阶段（`crates/rimworld_sim/src/sim/rot.rs`、`crates/rimworld_sim/src/sim/corpses.rs`） | `sim.rs:3530-3533` |
| `Debug`/设计器类名 | `ThinkNode_Priority`, `Tagger`, `Subtree`, `SubtreesByTag`, `PrioritySorter`, `ChancePerHour_Constant`, `Conditional*`, `JobGiver_*` | 思考树节点 XML 类 | `think.rs:1-17`、`279-575` |
| 设计器 `Des` | `Order`, `Zone`, `ZoneDelete`, `Build`, `Floor`（`ui/designator.rs`） | 前端当前工具 | `ui/designator.rs:666-712` |
| 渲染层 `UiSet` | `Begin`, `Widgets`, `End` | UI 帧阶段 | `crates/rimworld_app/src/ui/mod.rs:633-638` |

## G. 未验证项与待核验清单

1. **未运行代码**：本环境不允许 build/运行仓库；所有结论来自静态源码阅读，没有执行 `cargo test`、`--check`、`--play` 或基准。`#[test]` 数量（414）与 `COMPATIBILITY TODO`（308）、`DIFFERENTIAL VERIFIED`（6）为 grep 计数，未逐条租评定其正确性。
2. **无 RimWorld 安装**：无法验证 `real_*` 集成测试与 `differential_*` 回放；无法验证 Def 解析在真实 `Data/Core` 上的 warning 数量与 `docs/status.md` 的“已实现”范围。
3. **未精读模块**：`rimworld_assets/src/unity/*`（Unity 序列化/BCn 解码）、`rimworld_defs/src/typed.rs` 全量 Def 字段（仅读 `DefId`/`GameDefs` 与部分结构）、`crates/rimworld_app/src/ui/{architect,gizmo,inspect,tabs,work_tab,schedule_tab,colonist_bar}.rs` 只读头部/调用点；`crates/rimworld_sim/src/{cooking,construction,mining,researching,roofing,flooring,deconstructing,refueling,rescuing,tending,hunting,predation,wildlife,crawling,collapse,apparel,filth,corpses,butchering,joy,placing,work_settings}.rs` 只读文件头与符号清单，未逐行核对数值/公式；`crates/rimworld_sim/tests/*.rs` 24 个文件未逐个审阅。
4. **近似与注释不一致**：`sim.rs:1160-1163` 的注释称“no corpse is spawned”，但 `die()` 实际调用 `spawn_corpse_hunted`（`sim.rs:1132-1158`），说明注释可能滞后；`docs/architecture.md` 模块列表旧于实际目录；`README.md:41-55` 与 `docs/status.md:60-73` 的范围差异已在 §12 记录。
5. **推断项**：所有性能复杂度、线程化可行性、迁移到 WorldBox-like 的代价与建议均为 `[推断]`/`[归纳]`；未做量化基准。
6. **锚点时效**：所有行号针对 commit `b61b88f`；后续改动可能偏移，请以符号名检索。
7. **外部资料**：`docs/research.md`（被大量引用）未发布；`THIRD_PARTY_NOTICES.md` 仅确认 libnoise 梯度表来源；未联网查证 RimWorld 1.6.4871 行为。
8. **枚举/字段完整性**：`JobKind`、`JobEvent`、`Def` 列表为源码当前版本的全集摘录；`Sim` 字段表中“派生/临时”字段的标注部分为阅读判断，未见作者文档确认。

## H. 源码精读札记（消化后的中文要点）

### H.1 模拟循环与确定性是怎么“焊死”的

读 `sim.rs` 最深的感受是：这不是一个通用的游戏循环，而是为“逐 tick 行为对齐”反向定制的调度器。`tick()`（`sim.rs:729-882`）把 pawn 循环与地图级系统按原游戏 `MapUpdate` 的相对顺序排列，注释直接标注对应的原类名（`PowerNetManager`、`GlowGridUpdate_First` 等）。`interval_part`（`1356-1367`）用相机分频 `update_rate`（1–15）与 `hash_offset(id_number)` 对齐，保证不同 pawn 的 60/150/200/250/600 tick 周期工作摊到不同 tick；每个周期的处理顺序在 `tick_interval`（`1370-1460`）里写死，任意新增系统都必须明确“放在哪个 hash 间隔、在需求前还是后”，否则原游戏的抽签顺序与副作用顺序就会偏移。对自研项目来说，这种把“调度表”当作显式设计产物的做法比“每帧遍历所有实体、各自 if 计时”可控得多：确定性、可回放、可差分的根基就在这里。代价是每条逻辑都要额外记录 delta 与对齐相位，调试时需要工具显示“当前 tick 命中哪些 hash 桶”。

### H.2 ThinkTree 解释器与 WorkGiver 调度：数据驱动与行为的边界

`rimworld_defs/src/think.rs` 只保留节点的 `class`、`subNodes` 与“其余参数 XML”，不预先枚举所有节点类型；`rimworld_sim/src/think.rs` 的解释器按 `class` 字符串 `match`，认识的就执行，不认识的就返回 `None` 并把类名记进 `ctx.unsupported`。这让“新增一个原游戏节点”变成“在 `eval_inner` 加一个分支”，也让“暂时没实现”安全降级为“该 giver 没找到工作”。更关键的设计是 `ThinkNode_PrioritySorter` 的 `priority()` 与 `work.rs` 的 `work_priority()` 把“时间表”直接变成行为权重（Work 时间 9.0、Anything 5.5、Sleep 3.0、Joy 2.0，`work.rs:177-187`），于是“日程→优先级→行动”是一条公式链，而不是散落的 if。`WorkGiver` trait（`work.rs:257-342`）把原游戏 `WorkGiver_Scanner` 的契约拆成 `should_skip / non_scan_job / potential_things / thing_request / region_request / prioritized / allow_unreachable / has_job_on_thing / job_on_thing / thing_priority / potential_cells / ...`，调度器 `try_issue_job`（`534-656`）只认这套接口，不认具体职业。这样做的隐藏成本是：每个 giver 都要自己写“候选集合 + 可达性策略”，没有统一的“空间查询 DSL”；同时 `priorityInType` 的“记住目标再遇优先级变化就中止”规则是复刻原游戏报错行为，阅读时不看注释很难猜。迁移时可保留“接口 + 列表排序 + 预留”骨架，但应补上空间索引与更清晰的错误上报。

### H.3 预留与目标：没有中央队列也能互斥

`ReservationManager`（`reservation.rs:84-249`）用扁平 `Vec<Reservation>` 表达“谁（claimant）为哪个 job 占了多少（stack_count，-1=全部）某个目标（Item/Cell/Ceiling/Floor/Pawn），最多允许多少个占用者（max_pawns）”。`can_reserve` 按“同目标、去重 pawn、max_pawns 一致、数量不超堆”逐行判定；`DestinationManager`（`264-320`）单独管理“站位意图”，job 结束不释放格、直到新目标替换，解决“两人抢同一个站位”。这套机制的可迁移价值在于：它把并发冲突从“锁/队列”变成“查询时的一致性检查”，天然适配单线程或按区域分片的并行（只要预留表按区域分片即可）。代价是每行都线性扫描、且 `Target` 的语义分散在 `start_job` 的大 `match`（`sim.rs:1585-1780`）里，新增 JobKind 若忘了预约（或清理），就会出现“抢同一目标”或“永久占用”的隐蔽 bug——`cleanup_job`（`sim.rs:1562-1570`）的对称配对是必须坚持的纪律。

### H.4 寻路、区域与空间索引的真实取舍

`path.rs` 的 A* 不是算法课上的通用实现，而是“和原游戏同样的堆、邻居顺序、启发式常数、重开阈值”。`Frontier`（`path.rs:218-266`）手工写 4 叉堆以复刻堆序；`SEARCH_NEIGHBORS` 固定 N,S,E,W,NE,SE,SW,NW；启发式用 `0.58579004` 的 octile 近似乘 13；Closed 节点要“明显更优”才重开（`ceil(cardinal×0.8)`）。这些细节对普通游戏没有意义，却是差分回放能对上的前提。`region.rs` 的 12×12 区域划分 + 门作为 Portal region + `assign_rooms` 把 `Normal` 与 `ImpassableFreeAir`（水/低障碍）合成同一房间，是一个很聪明的副产物：它让“空气可以越过水面但过不了墙”的规则直接由区域类型与连通性表达，温度与光照也因此有了房间粒度。对自研项目的启示：若地图上同时有“可通行”“阻挡视线但不阻挡空气/水”等多种介质，给每格打一个小的 `RegionType` 位集合，再用不同“接受函数”做洪泛（`flood`，`region.rs:202-224`），比写几套专门的洪泛更容易保持一致。

### H.5 温度、光照、电网与稳态：抽样 + 脏键

环境系统的共同模式是“不要每 tick 扫全图”。房间温度每 120 tick 才均衡（`sim/temperature.rs:294`），热源按正常 60 / 罕见 250 tick 推送（`sim/lighting.rs:121-140`），稳态风化每 tick 只抽 `ceil(area×0.0006)` 个格（`sim/steady.rs:39-55`），野生植物再生只抽 `ceil(area×0.0001)` 格（`sim/farming.rs:521-527`），光照只在 `structure_revision` 变化时用 Dijkstra 泛洪重算（`sim/lighting.rs:88-115`），房间均衡数据只在 `roof_revision` 变化时重建（`sim/temperature.rs:214-252`）。这些手段把“每 tick 全图 O(area)”变成“常数抽样 + 事件驱动重算”，对于自研世界模拟非常值得直接借鉴。尤其注意 `diff_adjusted`（`sim/temperature.rs:48-56`）对 >100°C 温差的分段线性压缩，以及 `RoomTemps::push_heat` 对“不在任何房间的格把热量均分给八邻房间”的优雅近似——两者都是便宜且能产生合理涌现的模型。

### H.6 健康与战斗：部位树、能力聚合与抽签顺序

`health.rs` 没有 HP 条，而是由 `Hediff`（可挂部位）+ `BodyDef` 部件树 + `PawnCapacityDef` 能力聚合 + `PainShockThreshold` 等阈值推导 downed/dead。`worker_level`（`health.rs:492-569`）用 `tag_efficiency`/`limb_efficiency` 把断指、断肢、失明等翻译成 `Moving/Manipulation/Eating/Consciousness` 的能力分数，再由 `capacity()` 叠加 hediff stage 的 `capMods`；`state_key`（`924-952`）只在 hediff 的“定义/部位/阶段/严重度/致死标记”变化时才触发 `check_health_state`（`sim.rs:1164-1213`），避免每 60 tick 都重算 downed/dead。战斗侧，`sim/combat.rs:177-180` 那个看似无用的 `rng.chance(0.04)` 是最能说明项目方法论的一行：它不为玩法服务，只为“让随机数计数器和原游戏对齐”。自研若不做逐对拍，应删掉这类抽签，否则它会变成沉默的随机扰动；若要做回放一致性，则必须保留所有这类“看似无用”的调用并写注释说明。

### H.7 需求、心情与植物：慢变量驱动行为

需求只有 Food/Rest/Joy 三类（`needs.rs`），下降速率极慢（食物 2.67e-5/tick），每 150 tick 结算一次；`mood.rs` 的心情由 `Memory` 与 `Situational` 分组求均值再乘 `stacked_effect_multiplier` 的幂次（`total_mood_offset`，`mood.rs:319-349`），`instant_level` 是 base + 偏移/100（`351-373`），实际 `level` 再用 `seek` 以每小时速率逼近（`380-395`）。`MentalBreaker`（`554-653`）用“低于阈值累计 2000 tick + MTB 0.5/0.8/4 天”决定轻微/中/重度崩溃，并用 `Reservoir` 按 commonality 选具体 break。植物的生长则把 `day_percent`（0.25–0.8 之外休息）、光照、温度、肥力四个因子相乘后按长 tick 累积（`plant.rs:180-208`）。这些都是“慢变量→阈值/权重→离散决策”的经典结构，迁移到 WorldBox-like 的文明/生态时，可把“需求”替换为“粮食/安全/信仰/繁荣”等宏观变量，但保留“慢更新 + 阈值事件 + 权重抽取”的骨架。

### H.8 存档、数据与工程纪律

`sim/save.rs` 的“只存权威状态 + 加载时重建派生 + `defs_fingerprint` 拒绝错配 + `forget_unsaved_state` 清缓存”是一套非常务实的最小存档方案；`forget_unsaved_state` 这个函数尤其值得学：它承认“有些缓存是运行期副产物，存档前要主动丢掉，才能让读档后的行为与继续运行一致”。`rimworld_defs` 的 XML 继承（`inherit.rs:39-100`）把“数据继承”与“类型化”彻底分开，使得添加 Def 字段不必改加载器；而 `loader.rs:59-61` 的 `files.sort()` 与 `DefTable` 保序又提醒我们：一旦用表下标当 ID，加载顺序就成了存档兼容性的隐含契约。工程上，`unsafe_code = "forbid"`、无 `unsafe`、`COMPATIBILITY TODO` 统一前缀、`DIFFERENTIAL VERIFIED`/`STATIC VERIFIED` 标签、白名单 `.gitignore` + Git hooks 防资产泄漏、`--check`/`--play`/`--screenshot` 支持无人值守验证，这些“流程性资产”与算法同等重要。

## I. 对自研 WorldBox-like 的落地映射（五大支柱 × 取舍）

### I.1 底层网格与环境物理

- **直接可用**：`Grid<T>` 行主序稠密数组（`grid.rs:107-160`）+ 少量“按需分配的 `Option<Grid<...>>`”（屋顶/光照）；`PathGrid` 由地形/建筑/植物/物品/框架派生（`map.rs:1278-1341`）；`Regions` 12×12 粗分区 + `RegionType` 多位语义（`region.rs:33-45`、`181-199`）；`diff_adjusted` 与 `push_heat`（`sim/temperature.rs:48-56`、`106-133`）；灯光 Dijkstra + 结构版本缓存（`light.rs:52-137`、`sim/lighting.rs:88-115`）；电网“网络-交易者-电池”每 tick 结算（`sim/power.rs:577-734`）；稳态/再生按比例抽样（`sim/steady.rs:39-55`、`sim/farming.rs:521-527`）。
- **需要改造**：WorldBox-like 的“元素/流体/温度”通常是每格连续量，而本项目是“房间聚合温度 + 少量热源”。如果要在像素/元胞级模拟沙、水、火、熔岩，应保留“房间级粗模 + 元胞级细模”的双层结构：粗模每 120 tick、细模每 tick 只更新活跃格（事件/脏标记）；`RegionType` 可扩展为位集合（可走/透光/透气/透水/可建）以驱动不同洪泛。
- **不要照抄**：`IMPASSABLE=10000`、`HEURISTIC_CELL_COST=13`、`0.58579004`、`2.5e-5` 等原游戏魔数；以及“每次建筑/物品变动就整图 `build_path_grid` + 可能整图 `Regions::build`”（`sim.rs:3202-3223`）——WorldBox-like 地图更大、变化更频繁，应改为分块（chunk）脏标记重建。

### I.2 实体与 AI 调度

- **直接可用**：固定 60Hz 逻辑步 + 实体 `id_number` hash 错峰 + 相机分频 LOD（`hash.rs:8-40`、`sim.rs:1356-1467`、`rimworld_sim/src/camera.rs:67-108`）；“优先级排序行为树 + 叶子 giver + 权重函数”的决策骨架（`think.rs:279-575`、`work.rs:177-187`）；`WorkSettings` 优先级公式与 `giver_lists` 稳定排序（`work.rs:40-173`）；`Reservation`/`Destination` 声明式互斥（`reservation.rs`）；`JobKind`+阶段枚举的显式状态机（`job.rs`）与 `JobEvent` 回调（`sim.rs:3743-3801`）。
- **需要改造**：本项目只有几十~几百个 pawn，索引与预留全是线性表；WorldBox-like 的“上千单位/文明 agent”需要 `id→slot` 映射、按区域分桶的预留/目标、空间哈希/四叉树做邻域查询，以及工作扫描的候选缓存（避免 `work.rs:211-233` 的“每候选一次 A*”）。`think_for` 每次重建大量 Vec（`sim.rs:3484-3686`）也应改为按 tick 缓存或 SoA 视图。
- **不要照抄**：`Sim` 单一大结构体（60+ 字段、4k 行 `sim.rs`）与 `bill_stacks: Mutex`（`sim.rs:239-242`）；`Pawn.target_queue` 这类“把 job 数据挂在 Pawn 上”的耦合（建议放进统一 Task/Order 结构）；为对齐原游戏而做的“无副作用抽签”（`sim/combat.rs:177-180`）——除非你要做原游戏差分级复刻。

### I.3 宏观历史演化

- 本项目没有世界地图/国家/文明/宗教/贸易/战争（`docs/status.md:60-66`），可迁移的只有“殖民地级”规则：`scenario.rs` 的剧本数据；`ResearchState`/`ResearchGiver` 的进度与成本因子；`bills.rs`/`cook.rs` 的生产账单；`mental_break`/`ThoughtDef` 的“阈值→加权抽取事件”；`generate_wild_plants` 的密度驱动再生。对 WorldBox-like 的宏观层，建议借鉴其“**变量慢更新 + 阈值触发 + 权重随机事件 + 结果写回局部实体**”的模式（例如饥荒由 食物供给/人口 的慢变量跨过阈值后，用 `Reservoir` 选一个事件，再在局部地图生成掠夺/迁徙/死亡），但不要照抄其慢性子数据与 RimWorld 专属的 Thought/Need 命名。
- **数据驱动迁移**：`Def` + 继承 + `MayRequire` 条件内容包的组合，可用来做“不同时代/文化/事件包的规则表”；把“事件触发条件”也数据化为条件树 + 权重，`ThinkNode_Conditional*`/`PrioritySorter` 的求值方式可直接复用为“世界事件选择器”。

### I.4 数据驱动、存档与 Mod

- **直接可用**：XML/JSON 的 `Name/ParentName/Abstract/Inherit` 继承合并算法（`rimworld_defs/src/inherit.rs:39-131`）；`MayRequire/MayRequireAnyOf` 的内容包过滤（`xml.rs:100-139`）；“通用 Def 树 + 类型化视图”双层（`typed.rs`、`database.rs`）；`SAVE_VERSION` + `defs_fingerprint` + 派生状态重建 + `forget_unsaved_state`（`sim/save.rs`）；`--check`/`--play`/`--screenshot` 的验证入口。
- **需要改造**：本项目 `DefId` 序列化为表下标，存档无法跨 Def 数据迁移（`save.rs:8-10`）；Mod 仅靠 `insertTag/insertPriority` 插入思考树与非正式的白名单内容包，没有脚本/程序集级 Mod API。自研应：DefId 持久化为“内容命名空间 + defName + 内容版本”，存档带迁移函数与快照测试；类型化视图生成尽量用宏/工具减少手写 4k 行；Mod 采用数据 + 受限脚本（沙箱）而非 native 扩展。
- **不要照抄**：把 `HashMap` 用于任何影响遍历顺序的场景；把 `files.sort()` 顺序当隐式 ID 契约；把 `serde(default)` 当作版本迁移。

### I.5 性能与并行

- **本项目现状**：单线程、`unsafe` 禁用、无基准；用 hash 错峰、相机 LOD、抽样、region 剪枝、派生缓存把“小地图（100×100 测试图 / 250×250 原图规模）”跑通；`README.md:143-152` 仅提示 `--release`。 
- **自研建议**：[推断] 先保持“单线程确定性核心 + 事件/命令日志”，把并行限定在纯函数批处理（光照/温度/路径分块、渲染/物理插值），并为每块注入独立 `Rand` 子流与确定性归并顺序；对 `Pawn`/`Item` 用 SoA 热字段与槽位池；空间索引用分块网格 + 每块缓存（对应 `Regions`，但按脏块重建）；A* 用可复用节点池/分层寻路/流场；思考上下文做 tick 级缓存。何时重访“单线程”决定：当单 tick 超过 16ms 且 profiler 指向模拟而非渲染时，再做“确定性并行”改造，否则会先付出确定性与调试成本的代价。
