# 19-citybound 详实附录（APPENDIX）

> 本附录与 `REPORT.md` 互为补充：A 字段表、B 参数表、C 算法公式/伪代码、D 端到端调用链、E 证据锚点索引、F 术语/枚举速查、G 未验证项。所有路径相对 `repos/19-citybound/`，行号已用脚本核对存在。简体中文正文。

## A. 核心数据结构字段表

### A.1 时间与调度

| 结构 | 字段（名称: 类型） | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `Time` | `id: TimeID`, `current_instant: Instant(u32)`, `sleepers: CVec<(Instant, SleeperID)>`, `speed: u16` | 全局 tick 时钟、定时唤醒表、倍速 | `Compact, Clone`；sleepers 按 `-(t.iticks())` 降序即唤醒时间升序（尾部最早） | `cb_time/src/actors/mod.rs:17-23, 58-67` |
| `Ticks` / `Instant` / `Duration` | `Ticks(u32)`, `Instant(u32)`（tick 数），`Duration(u32)`（秒） | 1 tick = 1/3 模拟秒；Duration 以秒计 | Copy 值类型；`Ord` 用于二分 | `cb_time/src/units.rs:4-103` |
| `TimeOfDay` / `TimeOfDayRange` | `minutes_of_day: u16`；`start, end: TimeOfDay` | 日内时刻（0 对应 07:00）；跨午夜区间判断 | Copy；`contains` 处理 `start > end` | `cb_time/src/units.rs:105-245` |
| `TaskEndScheduler` | `id`, `task_ends: CVec<(Instant, HouseholdID, MemberIdx)>` | 成员任务到期队列 | 按 `-(end.iticks())` 降序，`pop()` 到期项 | `cb_simulation/src/economy/households/tasks/mod.rs:37-89` |

### A.2 规划与建造框架

| 结构 | 字段（名称: 类型） | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `Gesture<GI>` | `intent: GI` | 一次玩家意图（道路/分区/建筑/植被） | `Compact, Clone` | `cb_planning/src/lib.rs:27-36` |
| `Plan<GI>` | `step_id: StepID(Uuid)`, `gestures: CHashMap<GestureID, Gesture<GI>>` | 一个编辑步骤内的全部手势 | 哈希 Map，值 Compact | `cb_planning/src/lib.rs:50-72` |
| `VersionedGesture<GI>` | `(Gesture<GI>, StepID)` 元组结构体 | 手势最新版本 + 所属步骤 | Copy-ish Compact | `cb_planning/src/lib.rs:74-75` |
| `PlanHistory<GI>` | `gestures: CHashMap<GestureID, VersionedGesture<GI>>`, `steps: CVec<StepID>` | 有序步骤 + 手势当前版本 | `steps` 用于 `update_for` 找首个分歧索引与 `in_order/newer_step` | `cb_planning/src/lib.rs:77-208` |
| `Project<GI>` | `undoable_history: CVec<Plan<GI>>`, `ongoing: Plan<GI>`, `redoable_history: CVec<Plan<GI>>` | 单用户项目的三段历史 | `set_ongoing_step` 清空 redo；`start_new_step` 把 ongoing 推入 undo 并换新 | `cb_planning/src/lib.rs:230-329` |
| `KnownHistoryState` / `KnownProjectState` / `KnownPlanResultState` | `known_steps: CVec<StepID>`；`known_last_undoable/known_ongoing/known_first_redoable: COption<StepID>`；`known_prototype_ids: PrototypesSpatialGrid<PK>` | 客户端上次知道的摘要，用于求增量 | 均为 `Compact, Clone`（`KnownProjectState` 含 `Default`） | `cb_planning/src/lib.rs:210-220, 331-346, 645-648` |
| `PlanHistoryUpdate<GI>` | `steps_to_drop: CVec<StepID>`, `steps_to_add: CVec<StepID>`, `gestures_to_add: CHashMap<GestureID, VersionedGesture<GI>>` | 历史增量 | `is_empty()` 判空 | `cb_planning/src/lib.rs:215-228` |
| `ProjectUpdate<GI>` | 枚举：`None`, `ChangedOngoing(Plan<GI>)`, `ChangedCompletely(Project<GI>)`, `Removed` | 项目级增量 | 枚举 Compact | `cb_planning/src/lib.rs:348-354` |
| `Prototype<PK>` | `id: PrototypeID(u64)`, `kind: PK`, `representative_position: P2` | 推导产物（道路/地块/植物）。`PrototypeID::from_influences`/`add_influences` 用 FNV seed | Map 值 + 空间网格成员 | `cb_planning/src/lib.rs:611-643` |
| `PrototypesSpatialCell` / `PrototypesSpatialGrid<PK>` | `content_hash: PrototypeID`, `members: CVec<PrototypeID>`；`cells: CHashMap<(i32,i32), PrototypesSpatialCell>`, `marker: PhantomData<PK>` | 100m 单元内容哈希跳差 + 有序成员归并 | `members` 有序（二分搜索/插入） | `cb_planning/src/lib.rs:356-472` |
| `PlanResult<PK>` | `prototypes: CHashMap<PrototypeID, Prototype<PK>>`, `grid: PrototypesSpatialGrid<PK>` | 一次推导全部原型 | 双索引（Map + 空间网格） | `cb_planning/src/lib.rs:475-479` |
| `PlanResultUpdate<PK>` | `prototypes_to_drop: CVec<PrototypeID>`, `new_prototypes: CVec<Prototype<PK>>` | 结果增量 | — | `cb_planning/src/lib.rs:650-654` |
| `Action` / `ActionGroups` / `IndependentActions` | `Construct(PrototypeID)` / `Morph(PrototypeID, PrototypeID)` / `Destruct(PrototypeID)`；`ActionGroups(CVec<IndependentActions>)`；`IndependentActions(CVec<Action>)` | 建造动作三组 | 组内可并行/无依赖，组间顺序执行 | `cb_planning/src/lib.rs:656-744` |
| `Construction<PK>` | `id: ConstructionID<PK>`, `constructed: CHashMap<PrototypeID, CVec<ConstructableID<PK>>>`, `pending_constructables: CVec<ConstructableID<PK>>`, `queued_action_groups: ActionGroups`, `new_prototypes: CHashMap<PrototypeID, Prototype<PK>>` | 施工协调 Actor | 仅 pending 为空时 `remove(0)` 领组 | `cb_planning/src/construction/mod.rs:47-160` |
| `PlanManager<Logic>` | `id`, `master_plan: PlanHistory<GI>`, `master_result: PlanResult<PK>`, `projects: CHashMap<ProjectID, Project<GI>>`, `implemented_projects: CHashMap<ProjectID, Project<GI>>`, `ui_state: PlanManagerUIState<Logic>{ previews: CHashMap<ProjectID, PreviewSet<Logic>> }` | 规划与预览缓存 | `PreviewSet{history, result: COption<PlanResult>, actions: COption<ActionGroups>}` | `cb_planning/src/plan_manager/mod.rs:23-32`；`interaction/mod.rs:11-37` |

### A.3 交通

| 结构 | 字段（名称: 类型） | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `Lane` | `id: LaneID`, `construction: ConstructionInfo{length: f32, path: LinePath, progress: f32, unbuilding_for: Option<ConstructionID>, disconnects_remaining: u8}`, `connectivity: ConnectivityInfo{interactions: CVec<Interaction>, on_intersection: bool}`, `microtraffic: Microtraffic`, `pathfinding: PathfindingCore` | 一段有向车道 Actor | 路径是曲线弧线折线（`descartes::LinePath`） | `cb_simulation/src/transport/lane/mod.rs:11-18`；`transport/construction/mod.rs:108-115` |
| `SwitchLane` | `id: SwitchLaneID`, `construction: ConstructionInfo`, `connectivity: SwitchConnectivityInfo{left: Option<(LaneID,N,N)>, right: Option<(LaneID,N,N)>, left_distance_map: CVec<(N,N)>, right_distance_map: CVec<(N,N)>}`, `microtraffic: TransferringMicrotraffic` | 相邻平行车道间的变道带 | 距离映射用于两坐标系间插值 | `lane/mod.rs:42-48, 74-123`；`lane/connectivity.rs:21-27` |
| `Interaction` | 枚举：`Previous{previous: LaneID, previous_length: N}`；`Next{next: LaneID, green: bool}`；`Conflicting{conflicting: LaneID, start: N, conflicting_start: N, end: N, conflicting_end: N, can_weave: bool}`；`Switch{via: SwitchLaneID, to: LaneID, is_left: bool, start: N, end: N}` | 车道拓扑边 + 让行关系 | 复制值、无堆分配 | `lane/connectivity.rs:29-54` |
| `Microtraffic` | `obstacles: CVec<(Obstacle, LaneLikeID)>`, `cars: CVec<LaneCar>`, `timings: CVec<bool>`, `green: bool`, `yellow_to_green`, `yellow_to_red` | 车道内交通状态与信号相位 | cars 位置单调不减 | `microtraffic/mod.rs:19-27` |
| `Obstacle` | `position: OrderedFloat<f32>`, `velocity: f32`, `max_velocity: f32` | 一维车道坐标中的障碍 | `far_ahead()` 为 `INFINITY` 哨兵 | `microtraffic/mod.rs:53-74` |
| `LaneCar` | `trip: TripID`, `as_obstacle: Obstacle`, `acceleration: f32`, `destination: PreciseLocation`, `next_hop_interaction: Option<u8>` | 车辆值（身份=行程） | `Deref` 到 `Obstacle`；紧凑 AoS | `microtraffic/mod.rs:79-109` |
| `TransferringLaneCar` | `as_lane_car: LaneCar`, `switch_position: f32`, `switch_velocity: f32`, `switch_acceleration: f32`, `cancelling: bool` | 变道中的车 | 横向动力学 | `microtraffic/mod.rs:111-132` |
| `PathfindingCore` | `location: Option<Location>`, `hops_from_landmark: u8`, `learned_landmark_from: Option<LinkID>`, `routes: CHashMap<Location, StoredRoutingEntry>`, `routes_changed: bool`, `tell_to_forget_next_tick: CVec<Location>`, `query_routes_next_tick: bool`, `routing_timeout: u16`, `attachees: CVec<AttacheeID>` | 每 Link 的路由缓存 | 哈希 Map；`attachees` 为挂接建筑 | `pathfinding/mod.rs:273-284` |
| `StoredRoutingEntry` | `outgoing_idx: u8`, `distance: f32`, `distance_hops: u8`, `learned_from: LinkID` | 路由表条目 | Copy | `pathfinding/mod.rs:336-342` |
| `Location` / `PreciseLocation` | `landmark: LinkID`, `link: LinkID`；`location: Location`, `offset: f32` | 目的地二元组（地标+具体 link）；精确位置加偏移 | `Deref` | `pathfinding/mod.rs:286-325` |
| `Trip` | `id: TripID`, `rough_source: RoughLocationID`, `rough_destination: RoughLocationID`, `source: Option<PreciseLocation>`, `destination: Option<PreciseLocation>`, `listener: Option<TripListenerID>` | 一次出行的 Actor | 一次性（`Fate::Die`） | `pathfinding/trip/mod.rs:15-23` |
| `TripResult` / `TripFate` | `location_now: Option<RoughLocationID>`, `fate: TripFate`；7 变体枚举 | 出行结果与失败原因 | Copy | `pathfinding/trip/mod.rs:25-41` |
| `TripCreator` | `id: TripCreatorID`, `time: TimeID`, `lanes: CVec<LaneID>` | 调试批量生成 Trip | Sleeper；`lanes.len()>1` 后 `wake_up_in(Ticks(50))` | `pathfinding/trip/mod.rs:193-238` |
| `CarRenderInfo` | `position: [f32;2]`, `direction: [f32;2]`, `trip: TripID` | 下行渲染数据 | 每帧全量打包 | `transport/ui/mod.rs:13-18` |

### A.4 土地与建筑

| 结构 | 字段（名称: 类型） | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `ZoneIntent` / `ZoneConfig` / `LandUse` | `boundary: EditArcLinePath`, `config: ZoneConfig{land_use: LandUse, max_height: Option<u8>, set_back: Option<u8>}` | 分区手势与配置 | 6 种 LandUse 枚举 | `land_use/zone_planning/mod.rs:18-54` |
| `Lot` | `area: Area`, `original_area: Area`, `original_lot_id: u32`, `zone_configs: CVec<ZoneConfig>`, `road_boundaries: CVec<LinePath>` | 地块几何与用途、临路边界 | `Area` 含 primitives（边界曲线） | `zone_planning/mod.rs:56-63` |
| `BuildingIntent` / `LotPrototype` / `LotOccupancy` | `lot: Lot`, `building_style: BuildingStyle`；`lot`, `occupancy: Vacant | Occupied(BuildingStyle)` | 建筑手势与地块原型 | `zone_planning/mod.rs:117-133` |
| `VacantLot` | `id: VacantLotID`, `lot: Lot`, `based_on: PrototypeID` | 可开发空置地块 Actor | Compact | `land_use/vacant_lots/mod.rs:21-26` |
| `Building` | `id: BuildingID`, `units: CVec<Unit(Option<HouseholdID>, UnitType)>`, `lot: Lot`, `location: Option<PreciseLocation>`, `style: BuildingStyle`, `being_destroyed_for: COption<CBConstructionID>`, `started_reconnect: bool` | 建筑 Actor（住户绑定+道路挂接） | 单元数由 `units_for_style` 固定 | `land_use/buildings/mod.rs:24-48, 63-72, 295-313` |
| `BuildingStyle` / `UnitType` | FamilyHouse/GroceryShop/Field/Mill/Bakery/NeighboringTownConnection；Dwelling/Retail/Agriculture/Mill/Bakery/NeighboringTownTrade | 风格与单元类型 | `can_appear_in` 决定可落分区 | `land_use/buildings/mod.rs:27-60` |
| `Plant` / `PlantPrototype` | `id: PlantID`, `proto: PlantPrototype{vegetation_type: VegetationType, position: P2}` | 植被 Actor 与原型 | 5 种 VegetationType | `environment/vegetation/mod.rs:18-77` |
| `ArchitectureRule` 及子规则 | Building(BuildingRule{corpi: CVec<RuleRef<CorpusRule>>, lot}); Corpus{fundament, n_floors: Variable<u8>, floor_rules: CVec<Choice<RuleRef<FloorRule>>>, roof}; Fundament{major_axis_angle_rel_to_road, offset_on_minor_axis, width, max_length, padding}; Floor{height, widen_by_next, extend_by_next, front/back/left/right: RuleRef<FacadeRule>}; Facade::Face(Choice<Material>, CVec<Choice<RuleRef<FacadeDecorationRule>>>) / Subdivision(CVec<WeightedRule>); Roof{height, gable_depth_front/back, roof_material, gable_material}; Paving; LotBoundary; LotGround | 规则树，由 `Config` + serde 反序列化自 YAML | `Variable<T>{{Random(min,max,ident:ArrayString<16>), Constant(T)}}`；`Choice<T>{{Random(CVec<T>,ident), Specific(T)}}`；`Name = ArrayString<16>` | `land_use/buildings/architecture/language.rs:13-78, 247-733`；`cb_util/src/config_manager/mod.rs:6-7` |
| `BuildingGeometry` / `BuildingGeometryCollector` | `meshes: HashMap<BuildingMaterial, Mesh>`, `props: HashMap<BuildingProp, Vec<Instance>>`；收集器含 `sculptures: HashMap<Material, Sculpture>` | 材质→网格、道具→实例列表 | std HashMap（客户端非持久化） | `architecture/mod.rs:38-81`；`materials_and_props.rs:1-55` |

### A.5 经济

| 结构 | 字段（名称: 类型） | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `Resource` | 枚举 11 项：Wakefulness, Satiety, Money, Groceries, Produce, Grain, Flour, BakedGoods, Meat, DairyGoods | 需求与商品类型 | `Ord` 决定 ResourceMap 排序 | `economy/resources.rs:1-20` |
| `ResourceMap<V>` / `Inventory` | `entries: CVec<Entry<V>>`；`Entry<V>(Resource, V)`；`Inventory = ResourceMap<f32>` | 稀疏资源→值映射（排序数组二分） | 最多 11 键；`give_to/take_from/give_to_shared_private/take_from_shared_private` | `economy/resources.rs:56-194` |
| `HouseholdCore` | `resources: Inventory`, `member_resources: CVec<Inventory>`, `member_tasks: CVec<Task>`, `decision_state: DecisionState`, `used_offers: ResourceMap<OfferID>`, `member_used_offers: CVec<ResourceMap<OfferID>>`, `provided_offers: CVec<Offer>`, `being_destroyed: bool` | 家庭共享状态（trait 默认方法操作它） | 共享库存 + 每成员库存/任务/惯用报价 | `economy/households/mod.rs:1007-1051` |
| `DecisionState` / `DecisionResourceEntry` | `None` / `Choosing(MemberIdx, Instant, CVec<(Resource, f32)>, CDict<Resource, DecisionResourceEntry>)` / `WaitingForTrip(MemberIdx)`；`results_counter: AsyncCounter`, `best_deal: COption<EvaluatedDeal>`, `best_deal_usefulness: f32` | 决策阶段与每资源候选 | 因 `CDict` 序列化 bug 在浏览器侧被清空 entries 显示 | `households/mod.rs:982-1005`；`cb_browser_ui/src/households_browser/mod.rs:48-60` |
| `Task` / `TaskState` | `goal: Option<(Resource, OfferID)>`, `duration: Duration`, `state: TaskState`；`IdleAt(RoughLocationID)` / `GettingReadyAt(RoughLocationID)` / `InTrip(TripID)` / `StartedAt(Instant, RoughLocationID)` | 成员任务状态机 | Copy | `households/tasks/mod.rs:12-35` |
| `Offer` / `OfferID` / `OfferIdx` | `offering_member: MemberIdx`, `opening_hours: TimeOfDayRange`, `deal: Deal`, `max_users: u32`, `is_internal: bool`, `users: CVec<(HouseholdID, Option<MemberIdx>)>`, `active_users: CVec<(HouseholdID, MemberIdx)>`, `being_withdrawn: bool`；`OfferID{household: HouseholdID, idx: OfferIdx(u16)}` | 市场报价与占用名单 | 每 household 内 CVec 下标寻址（u16） | `households/offers/mod.rs:6-46` |
| `Deal` / `EvaluatedDeal` / `EvaluatedSearchResult` | `duration: Duration`, `delta: Inventory`；`offer: OfferID`, `deal: Deal`, `opening_hours: TimeOfDayRange`；`resource: Resource`, `evaluated_deals: CVec<EvaluatedDeal>` | 交易内容/评估后交易/搜索结果 | `main_given()` 取首个正量资源 | `economy/market/mod.rs:10-34, 90-101` |
| `Market` | `id: MarketID`, `offers_by_resource: CDict<Resource, CVec<OfferID>>` | 单例市场索引 | 按资源有序字典 | `economy/market/mod.rs:41-45` |
| `TripCostEstimator` | `id`, `requester: EvaluationRequesterID`, `rough_source/rough_destination: RoughLocationID`, `source/destination: Option<PreciseLocation>`, `n_resolved: u8`, `base_result: EvaluatedSearchResult` | 瞬态 Actor：为报价评估行程成本 | `Fate::Die` 结束 | `economy/market/mod.rs:106-146` |
| `HouseholdTypeToSpawn` | 枚举 8 项：Family, GroceryShop, GrainFarm, CowFarm, VegetableFarm, Mill, Bakery, NeighboringTownTrade | 移民生成类型 | 与 `UnitType`/`BuildingStyle` 一一映射 | `economy/immigration_and_development/mod.rs:28-64` |
| `ImmigrationManager` / `DevelopmentManager` | `id, time: TimeID, development_manager: DevelopmentManagerID, state: ImmigrationManagerState`；`id, time, plan_manager: CBPlanManagerID, building_to_develop: COption<BuildingStyle>` | 人口迁入与开发需求 | `Sleeper` 自我续约 | `immigration_and_development/mod.rs:66-97, 225-297` |

### A.6 工具与浏览器状态

| 结构 | 字段（名称: 类型） | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `AsyncCounter` | `count: usize`, `target: Option<usize>` | 异步扇出计数 | `is_done = target == Some(count)`，无超时 | `cb_util/src/async_counter.rs:1-33` |
| `FnvRng` | `seed: u64` | 链式 FNV 随机源 | `seed(Hash)->FnvRng` | `cb_util/src/random.rs:8-44` |
| `Log` / `Entry` | `entries: CVec<Entry{from: Option<RawID>, topic_start: u32, message_start: u32, message_len: u32, level: LogLevel}>`, `text: CString` | 日志条目偏移指向共享文本池 | 字符串池 + 偏移，减少重复分配 | `cb_util/src/log/mod.rs:12-26, 48-67` |
| `ConfigManager<C>` / `ConfigFileWatcher<CD>` / `ConfigUser<C>` | `entries: CHashMap<Name, C>`；`target`, `file: CString`, `state: kay::External<Option<ConfigFileWatcherState>>`；`local_cache: &mut CHashMap<Name, C>` | YAML 规则热重载与本地缓存 | `Name = ArrayString<16>`；notify debounce 1s | `cb_util/src/config_manager/mod.rs:6-164` |
| `BrowserPlanningUI` | `id: BrowserPlanningUIID`, `state: External<BrowserPlanningUINonPersistedState{master_plan, projects, result_preview, actions_preview, awaiting_preview_update, 9 个 MeshGrouper<PrototypeID>}>` | 浏览器规划状态 | `External` 不持久化；`MeshGrouper::new(2000)` | `cb_browser_ui/src/planning_browser/mod.rs:137-172` |
| `BrowserTransportUI` | `id`, `state: External<{car_instance_buffers: HashMap<RawID, Vec<Instance>>, car_colors: Vec<[f32;3]>, 3 个 MeshGrouper<RawID>}>` | 浏览器交通渲染缓存 | 每帧清点/重建实例 | `cb_browser_ui/src/transport_browser/mod.rs:8-56` |
| `BrowserLandUseUI` | `id`, `architecture_rules: CHashMap<Name, ArchitectureRule>` | 浏览器建筑规则缓存与 UI | `ConfigUser<ArchitectureRule>` | `cb_browser_ui/src/land_use_browser/mod.rs:26-63` |
| `BrowserVegetationUI` | `id`, `state: External<{tree_protos: HashMap<RawID, PlantPrototype>, instances_current: bool, trunk_color: [f32;3], canopy_color: [f32;3]}>` | 植被原型→实例延迟重建 | 颜色变化或增删才重建 | `cb_browser_ui/src/vegetation_browser/mod.rs:14-36, 145-311` |

## B. 关键常量与参数表（补充速查）

| 类别 | 名称 | 值 | 锚点 |
|---|---|---|---|
| 时间 | `TICKS_PER_SIM_SECOND` | 3 | `cb_time/src/units.rs:1` |
| 时间 | `TICKS_PER_SIM_MINUTE` | 180 | `cb_time/src/units.rs:2` |
| 时间 | `BEGINNING_TIME_OF_DAY` / `MINUTES_PER_DAY` | 7 时 / 1440 | `cb_time/src/units.rs:110-111` |
| 主循环 | FPS 上限 | 120 | `cb_server/main.rs:106` |
| 主循环 | `skip_turns` 上限 | 100 | `cb_server/main.rs:97-104` |
| 网络 | `batch-msg-bytes` 默认 | 500000 | `cb_server/init.rs:82-87` |
| 网络 | `ok-turn-dist` local/lan/internet | 2 / 10 / 30 | `cb_server/init.rs:88-98` |
| 网络 | `skip-ratio` 默认 | 5 | `cb_server/init.rs:99-105` |
| 端口 | HTTP / 模拟 | 1234 / 9999 | `cb_server/init.rs:59-80`、`cb_browser_ui/src/lib.rs:66-72` |
| 栈 | Windows 模拟线程栈 | 32 MiB | `cb_server/init.rs:127-131` |
| 规划 | `PROTO_SPATIAL_GRID_CELL_SIZE` | 100.0 m | `cb_planning/src/lib.rs:362` |
| 规划 | 道路 `AreaEmbedding` 分辨率 | 15.0 m | `transport/transport_planning/mod.rs:221` |
| 规划 | 分区 `AreaEmbedding` 分辨率 | 30.0 m | `land_use/zone_planning/mod.rs:146` |
| 规划 | `ROAD_CAP_DEPTH` | 15.0 m | `transport/transport_planning/mod.rs:238` |
| 规划 | 路径平滑 max angle | 0.12 rad（路口连接 0.6 rad） | `mod.rs:178`、`intersection_connections.rs:252-255` |
| 规划 | 直行角阈值 | `FRAC_PI_6` | `intersection_connections.rs:28` |
| 几何 | `CONTROL_POINT_HANDLE_RADIUS` | 1.5 | `dimensions.rs:3` |
| 几何 | `LANE_WIDTH` / `LANE_DISTANCE` / `CENTER_LANE_DISTANCE` | 3.9 / 3.12 / 3.432 | `dimensions.rs:5-7` |
| 几何 | `LANE_MARKER_WIDTH` / dash gap / dash length | 0.3 / 3.0 / 2.0 | `dimensions.rs:8-10` |
| 几何 | `LOT_OUTLINE_WIDTH` | 0.2 | `dimensions.rs:12` |
| 几何 | `LANE_CONNECTION_TOLERANCE` | 0.1 | `dimensions.rs:14` |
| 几何 | `MAX_SWITCHING_LANE_DISTANCE` / `MIN_SWITCHING_LANE_LENGTH` / `SWITCHING_LANE_OVERLAP_TOLERANCE` | 1.872 / 6.0 / 0.3 | `dimensions.rs:15-17` |
| 车道互联 | 重叠检测 Band 半宽 | 4.5 | `transport/construction/mod.rs:242, 248` |
| 车道互联 | 建筑重连半径 | `3.0*LANE_DISTANCE`≈9.36 | `transport/construction/mod.rs:492-495` |
| 车道互联 | 变道带投影容差 | `MAX_SWITCHING_LANE_DISTANCE` + 终点 3.0 | `transport/construction/mod.rs:551-553` |
| 车道互联 | 变道距离映射插值 | `interaction_to_self_offset`/`self_to_interaction_offset` | `lane/mod.rs:74-123` |
| 微观交通 | `MICROTRAFFIC_UNREALISTIC_SLOWDOWN` | 6.0 | `microtraffic/mod.rs:44` |
| 微观交通 | `TRAFFIC_LOGIC_THROTTLING` / `PATHFINDING_THROTTLING` | 10 / 10 | `microtraffic/mod.rs:151-152` |
| 微观交通 | 信号相位 tick | 30（`(ticks+100)/30` 过渡） | `microtraffic/mod.rs:258-275` |
| 微观交通 | `car_length` / `acceleration` / `max_deceleration` / `acceleration_exponent` / `minimum_spacing` / `COMFORTABLE_BREAKING_DECELERATION` | 4.0 / 0.4 / 5.0 / 4.0 / 4.0 / 0.4 | `intelligent_acceleration.rs:3, 12-17` |
| 微观交通 | safe_time_headway 调用值 | 前车 2.0 / 障碍物 3.0 / 变道 1.0 / 信号 2.0 | `microtraffic/mod.rs:312, 325, 344`、`590` |
| 微观交通 | 变道横向钳制 | `velocity/12.0` | `microtraffic/mod.rs:623-625` |
| 微观交通 | 交接判定 | `car.position > start && car.position > end-300`（Switch）；`> length`（Next） | `microtraffic/mod.rs:407-421` |
| 微观交通 | 障碍物推送窗口 | 冲突 `position + 2*velocity > start && position - 2 < end`；Switch `[start,end)` | `microtraffic/mod.rs:764-786` |
| 寻路 | `IDEAL_LANDMARK_RADIUS` | 3 | `pathfinding/mod.rs:350` |
| 寻路 | `MIN_LANDMARK_INCOMING` | 3 | `pathfinding/mod.rs:351` |
| 寻路 | `ROUTING_TIMEOUT_AFTER_CHANGE` | 15 tick | `pathfinding/mod.rs:352` |
| 寻路 | `LANE_CHANGE_COST_LEFT/RIGHT` | 5.0 / 3.0 | `road_pathfinding/mod.rs:136-137` |
| 出行 | 车辆初速上限 | 8.0 m/s | `pathfinding/trip/mod.rs:141-146` |
| 出行 | `TripCreator` 等待 | `Ticks(50)` 且需 ≥2 条 lane | `pathfinding/trip/mod.rs:209-215` |
| 家庭 | `N_TOP_PROBLEMS` / `DECISION_PAUSE` / `UPDATE_EVERY_N_SECS` | 5 / `Ticks(200)` / 4 秒 | `households/mod.rs:39-41` |
| 家庭 | graveness 阈值 | 0.1 | `households/mod.rs:252` |
| 市场 | `ASSUMED_AVG_SPEED` | 10.0 m/s | `market/mod.rs:195` |
| 地块 | `ideal_lot_shape` | 见 §B 说明：(20,30,0.5)、(15,20,0.5)、(20,30,0.5)、(20,30,0.5)、(50,100,0.1)、(5,5,0.1) | `architecture/mod.rs:20-29` |
| 地块 | `footprint_dimensions` | FamilyHouse (12,8)；其余 (15,10) | `architecture/mod.rs:31-36` |
| 地块 | 足迹随机扰动 | `0.7..1.3` | `architecture/mod.rs:499-500` |
| 地块 | 切地接受窗口/上限乘数 | (0.5, 2.0) 宽深比；`width*0.66` | `vacant_lots/mod.rs:114-127, 195, 242` |
| 地块 | 邻镇距离阈值 | 300.0 | `zone_planning/mod.rs:260` |
| 建筑 | 邻镇附带家庭数 | 5 | `buildings/mod.rs:293` |
| 建筑 | 重连重试间隔 | 10 分钟 | `buildings/mod.rs:83, 254-258` |
| 建筑 | 农田材质按 household 类型选择 | GrainFarm→FieldWheat，VegetableFarm→FieldPlant，其他→FieldMeadow，无住户→FieldRows | `architecture/mod.rs:194-226` |
| 建筑 | 商铺/磨坊/面包房随机层高 | `3.0 + rng.gen::<f32>()`；塔 `5.0 + rng.gen::<f32>()` | `architecture/mod.rs:123, 228-229, 275` |
| 植被 | 噪声参数 | octaves 9，persistence 0.98，阈值 0.12 | `environment/vegetation/mod.rs:171-183` |
| 植被 | 网格/抖动 | -50..50，10 m/格，±10 m | `vegetation/mod.rs:176-203` |
| 植被 | 农田边植被间隔 | 5..60 m | `vegetation/mod.rs:134-137` |
| 人口 | `IMMIGRATION_PACE` | 10 秒 | `immigration_and_development/mod.rs:98` |
| 人口 | 权重 | Family 1.0，GroceryShop 0.2，CowFarm 0.3，VegetableFarm 0.26，GrainFarm 0.2，Mill 0.2，Bakery 0.2 | `immigration_and_development/mod.rs:104-110` |
| 浏览器 | `MeshGrouper` 分组大小 | 2000 | `planning_browser/mod.rs:228-239`、`transport_browser/mod.rs:51-53` |
| 浏览器 | 车辆实例预分配 | 600,000 | `transport_browser/mod.rs:64` |
| 浏览器 | 植被原型预分配 | 100,000 | `vegetation/mod.rs:110` |
| 日志 | `get_after` 的 `max_diff` | 500 | `cb_browser_ui/src/debug/mod.rs:127-135` |
| 配置 | notify 防抖 | 1 秒 | `config_manager/mod.rs:126` |
| 工具链 | nightly / cargo-web | `nightly-2020-03-10` / `0.6.24` | `repo_scripts/tooling.js:4-6` |

（注：上表个别注释编号沿用正文；全部条目已在脚本中校验行号存在。）

## C. 核心算法伪代码/公式（≥3 段）

### C.1 智能驾驶员模型（IDM）与车道 tick 调度
```
# 常量：s0=4.0, a_max=0.4, b=0.4, v0=car.max_velocity, delta=4.0, car_len=4.0, a_min=-5.0
  IDM(car, obstacle, T):
    s   = obstacle.position - car.position - 4.0          # 净间距
    dv  = car.velocity - obstacle.velocity
    s_star = 4.0 + max(0, v*T + v*dv / (2*sqrt(0.4*0.4)))
    return max(-5.0, 0.4 * (1 - (v/v0)^4 - (s_star/s)^2))

  Lane.tick(dt, instant, world):                           # microtraffic/mod.rs:248-465
    dt = dt / 6.0                                           # MICROTRAFFIC_UNREALISTIC_SLOWDOWN
    do_traffic = (ticks % 10) == (instance_id % 10)
    green   = timings.empty ? true : timings[(ticks / 30) % len]
    y2g/y2r = timings.empty ? true : timings[((ticks + 100) / 30) % len]   # 预告
    if signal changed or do_traffic: 向 Previous 车道广播 on_signal_changed
    if (ticks % 10) == (instance_id % 10): pathfinding_tick(world)
    if do_traffic:
      sort(obstacles by position)
      for c in 0..cars.len():
        next_car = cars[c+1] or +inf
        acc = min(IDM(car[c], next_car, 2.0), IDM(car[c], next_obstacle(c), 3.0))
        if next_hop 是 Next 且 !green: acc = min(acc, IDM(car[c], 停在 length+2.0 的障碍, 2.0))
        car[c].acceleration = acc
    for car in cars:                                        # 每 tick 积分
      car.position += dt * car.velocity
      car.velocity = clamp(car.velocity + dt * car.acceleration, 0, car.max_velocity)
    for i in (0..cars.len()-1).rev():                       # 不超车钳制
      cars[i].position = min(cars[i].position, cars[i+1].position)
    retain: if 位于本车道的 destination 且 position >= offset: trip.finish(Success)
    loop: 若队头车辆到达下一跳（Switch 或 Next 末端）: remove + next_lane.add_car(offset_by(-start))
    按 (ticks+1)%10 == partner.instance_id%10 推 obstacles_for_interaction 给 direct_partner
```

### C.2 分布式 landmark 路由的收敛（`Link` trait，`cb_simulation/src/transport/pathfinding/mod.rs`）
```
  on_connect(self):  routing_timeout = 15                    # 合并抖动
  on_disconnect(self): routes.clear(); routes_changed = true; query_routes_next_tick = true

  pathfinding_tick(self, world):                             # 每 10 tick 错峰调用
    if location is None:
      if can_be_landmark(self) and predecessors.len() >= 3:
        location = Location::landmark(self); hops = 0; learned_from = self
        routes.clear(); routes_changed = true; routing_timeout = 15
    elif location is Some(loc):                              # 通知后继学习自己的位置
      for (succ, cost) in successors(): succ.join_landmark(self, Location{landmark: loc.landmark, link: succ}, hops+1)
    if routing_timeout > 0: routing_timeout -= 1; return
    if query_routes_next_tick: for succ: succ.query_routes(self, cost, world); flag=false
    if tell_to_forget_next_tick 非空: for pred: pred.forget_routes(list, self, world); clear
    if routes_changed: for pred: self.query_routes(pred, cost, world); routes_changed=false

  query_routes(self, requester, connection_cost, world):
    requester.on_routes({ dest: {distance: r.distance + connection_cost, hops: r.hops + 1} for dest,r in routes}
                        ∪ self_as_route(), from=self)

  on_routes(self, new_routes, from, world):
    idx = map_connected_link_to_idx(from) or abort
    for dest, (dist, hops) in new_routes:
      if dest.is_landmark() or hops <= 3 or dest.landmark == self.location.landmark:
        if routes[dest] 不存在 或 dist < routes[dest].distance_to:
          routes[dest] = StoredRoutingEntry{outgoing_idx: idx, distance: dist, distance_hops: hops, learned_from: from}
          routes_changed = true

  forget_routes(self, list, from, world):
    for d in list: if routes[d].learned_from == from: routes.remove(d); after_route_forgotten(d); forgot.push(d)
    tell_to_forget_next_tick = forgot
```

### C.3 家庭决策与效用评分（`cb_simulation/src/economy/households/mod.rs`）
```
  on_wake(instant):
    if decision_state == None:
      idle = [(i, loc) for (i,task) in member_tasks if task.state == IdleAt(loc)]
      (m, loc) = choose(idle, rng = seed((instant.ticks(), self.id())))   # 或睡 DECISION_PAUSE
      if idle: find_new_task_for(m, instant, loc)

  find_new_task_for(m, instant, loc):
    problems = top_problems(m, TimeOfDay(instant))        # filter graveness>0.1, sort asc, take 5
    if problems.empty: wake_up_in(200, self); return
    entries = {}
    for (r, g) in problems:
      if 有惯用报价 offer: offer.household.evaluate(offer.idx, instant, loc, self); counter = AsyncCounter(1)
      else: Market.search(instant, loc, r, self); counter = AsyncCounter()     # 目标数由 expect_n_results 设
      entries[r] = {results_counter: counter, best_deal: None, usefulness: 0}
    decision_state = Choosing(m, instant, problems, entries)

  on_result(resource, aspect):                         # 每次卖方 evaluate 回调
    entry = entries[resource]
    if aspect 是 AddDeals(deals):
      for d in deals where opening_hours.contains(instant):
        u = Σ_r (d.delta[r] * graveness_r) / d.duration.as_seconds()
        if u > entry.usefulness: entry.best_deal = d; entry.usefulness = u
      entry.results_counter.increment()
    elif SetTarget(n): entry.results_counter.set_target(n)
    if all entries.results_counter.is_done(): choose_deal()

  choose_deal():
    best = argmax_entry(entry.best_deal_usefulness)
    if best is None: decision_state = None; wake_up_in(200, self)
    else:
      member_tasks[m] = Task{goal: Some((best.main_given(), best.offer)), duration: best.duration, state: GettingReadyAt(loc)}
      更新 used_offers / member_used_offers；offer.household.started_using(...)
      decision_state = WaitingForTrip(m)
      offer.household.request_receive_deal(offer.idx, self, m)     # 立即银货两讫
      TripID::spawn(loc, offer.household, Some(self), instant)

  travel_cost: TripCostEstimator.on_distance(distance):
      t = Duration((distance / 10.0) as u32)                # ASSUMED_AVG_SPEED
      for deal in base_result: deal.duration += t; deal.opening_hours = opening_hours.earlier_by(t)
```

### C.4 空置地块切分（`land_use/vacant_lots/mod.rs:69-257`）
```
  split_for(lot, style, allow_left, allow_right, max_width_after_splitting, depth):
    (need_w, need_d, need_compact) = ideal_lot_shape(style)
    compactness = -area * 4π / perimeter^2                   # 越接近 1 越圆
    for (pt, dir, width, depth_) in lot.width_depth_per_road_connection():   # 每条临路连接
      if width < max_width_after_splitting: continue         # 递归无法再缩小，剪枝
      wr = width / need_w; dr = depth_ / need_d
      if 0.5 < wr < 2.0 and 0.5 < dr < 2.0:
          return if compactness >= need_compact { Some(lot.clone()) } else { None }
      elif wr > 2.0 and dr > 0.5:                            # 太宽：沿进深方向切一条
          splitter = rect(pt, pt + need_d*dir, 横向延伸 ±1000/-500)
          embedding.insert(lot.area, Lot); embedding.insert(splitter, Splitter)
          if allow_right: 对 (Lot∧Splitter) 的每个 right_split:
              若新临路边界非空: 递归 split_for(split_lot, style, true, true, width*0.66, depth+1)
          if allow_left:  对 (Lot∧¬Splitter) 的左块同样递归
    return None
```

### C.5 规划差分与动作分组（`cb_planning/src/lib.rs:424-568`）
```
  PlanResult.actions_to(old, new):
    (only_old, only_new) = old.grid.difference(new.grid)       # 每 100m 单元：哈希相同跳过；不同则有序归并成员
    for old_id in only_old:
      if ∃ new_id in only_new with new.prototype(new_id).morphable_from(old.prototype(old_id)):
        morphs.push(Morph(old_id, new_id)); new_protos.push(new.prototype(new_id)); 移除 new_id; 移除 old_id
    constructs = only_new.map(Construct) ; destructs = only_old.map(Destruct)
    return ActionGroups([ IndependentActions(destructs), IndependentActions(morphs), IndependentActions(constructs) ])

  prototype_id = FNV_seed(influences).next_u64()               # 再 add_influences(id, extra) = seed((id, extra)).next_u64()
```

## D. 端到端调用链（带锚点）

### D.1 规划手势 → 建造 → 渲染 → 存档（摘要，完整 10 步见 `REPORT.md` §1.7）
1. `GestureCanvas.tsx:16-35` → `cbRustBrowser.start_new_gesture / with_control_point_added / set_intent` → `cb_browser_ui/src/planning_browser/mod.rs:22-78` → `CBPlanManagerID::global_first(world).set_intent(...)`（生成发送见 `cb_planning/src/plan_manager/interaction/kay_auto.rs:25-26`）。
2. 服务端 `PlanManager::set_intent`（`cb_planning/src/plan_manager/interaction/mod.rs:176-207`）→ `Project.set_ongoing_step` 清 redo（`cb_planning/src/lib.rs:259-262`）→ `ui_state.invalidate`（`interaction/mod.rs:30-36`）。
3. 浏览器 `BrowserPlanningUI::on_frame`（`cb_browser_ui/src/planning_browser/mod.rs:245-274`）→ `get_all_plans` / `get_project_preview_update` → 服务端 `PlanManager::try_ensure_preview`（`interaction/mod.rs:101-154`）→ `CBPlanningLogic::calculate_result`（`cb_planning/src/lib.rs:753-777`；`cb_simulation/src/planning/mod.rs:19-25`）。
4. 客户端 `on_project_preview_update`（`planning_browser/mod.rs:351-560`）生成 preview mesh → React state → `Monet`/`Stage` 渲染（`citybound.tsx:175-233`）。
5. `implement_project`（`planning_browser/mod.rs:94-99`）→ `PlanManager::implement`（`cb_planning/src/plan_manager/mod.rs:76-107`）→ `PlanResult::actions_to`（`cb_planning/src/lib.rs:489-568`）→ `Construction::implement`（`cb_planning/src/construction/mod.rs:120-133`）→ `Construction::tick`（`136-160`）→ `RoadPrototype::construct`/`LotPrototype::construct`（`cb_simulation/src/transport/construction/mod.rs:25-75`；`cb_simulation/src/land_use/construction/mod.rs:11-26`）→ `LaneID::spawn_and_connect`（`transport/construction/mod.rs:135-156`）→ `on_build` 广播（`transport/ui/mod.rs:151-159`）→ `BrowserTransportUI::on_lane_constructed`（`cb_browser_ui/src/transport_browser/mod.rs:101-166`）→ `js!` 写 React。
6. 上述状态位于 mmap 持久化 `World`（`cb_server/main.rs:51-61`）；浏览器 UI 状态在 `External`（`planning_browser/mod.rs:140`）。

### D.2 家庭一次采购（摘要，完整见 `REPORT.md` §1.7 示例 B）
`Family::move_into` 睡 `Ticks(0)`（`family/mod.rs:34`）→ `wake`→`update_core`→`find_new_task_for`→`Market::search`（`market/mod.rs:55-76`）→ 各 `offer.household.evaluate`（`households/mod.rs:762-811`）→ `TripCostEstimator`（`market/mod.rs:148-233`）→ `Family::on_result`→`update_results`→`choose_deal`→`request_receive_deal`（`households/mod.rs:813-823`）→ `TripID::spawn`→`Trip::location_resolved`→`LaneLike::add_car`（`pathfinding/trip/mod.rs:136-155`；`microtraffic/mod.rs:154-222`）→ `Lane::tick` 推进与交接→`Trip::finish`→`on_trip_result`→`start_task`→`TaskEndScheduler.schedule`（`tasks/mod.rs:51-65`）→ 到期 `task_succeeded`→`stop_task`→`wake_up_in(Ticks(0))` 重新决策（`households/mod.rs:91-123, 676-743`）。

### D.3 服务端一帧的完整顺序（`cb_server/main.rs:84-107`）
`frame_counter.start_frame()`（`init.rs:195-219`）→ `system.process_all_messages()` → 若 `skip_turns==0`：`time.progress(world)`（`cb_time/src/actors/mod.rs:35-56`）→ `process_all_messages()` → `networking_send_and_receive()` → `process_all_messages()` → 若 `skip_turns>0` 递减，否则 `networking_finish_turn()` 设置 `skip_turns = min(should_skip, 100)` → `frame_counter.sleep_if_faster_than(120)`（`init.rs:221-227`）。

### D.4 浏览器一帧（`cb_browser_ui/src/lib.rs:114-160`）
`networking_send_and_receive()` → 若 `skip_turns==0`：`process_all_messages()` → `FrameListenerID::local_broadcast(world).on_frame(world)`（各 `Browser*UI` 拉取/生成渲染数据）→ `process_all_messages()` → `networking_send_and_receive()` → `process_all_messages()` → `js!` 把网络/队列统计写入 React state 并 `cbReactApp.onFrame()` → 清零统计 → `networking_finish_turn()` 更新 `skip_turns` → `request_animation_frame(next.frame)`。

## E. 证据锚点索引（符号 + 路径:行号，≥30 条，均已核对）

| # | 符号 / 事实 | 锚点 |
|---|---|---|
| 1 | `fn main` 主循环与 mmap 持久化 `ActorSystem` | `cb_server/main.rs:17, 51-61, 84-107` |
| 2 | `match_cmd_line_args` 网络参数默认值 | `cb_server/init.rs:38-119` |
| 3 | `ensure_crossplatform_proper_thread` Windows 32MB 栈 | `cb_server/init.rs:121-135` |
| 4 | `set_error_hook` panic 存档告警 | `cb_server/init.rs:142-193` |
| 5 | `start_browser_ui_server` 注入 `CB_*` 占位符 | `cb_server/browser_ui_server.rs:8-47` |
| 6 | `TICKS_PER_SIM_SECOND = 3` | `cb_time/src/units.rs:1` |
| 7 | `struct Time` 与 `progress` | `cb_time/src/actors/mod.rs:17-23, 35-56` |
| 8 | `wake_up_in` 负键二分 | `cb_time/src/actors/mod.rs:58-67` |
| 9 | `Time::set_speed` | `cb_time/src/actors/ui/mod.rs:13-15` |
| 10 | `Temporal` trait 注册范本 | `cb_time/src/actors/kay_auto.rs:52-70` |
| 11 | `struct Plan` / `PlanHistory` / `Project` | `cb_planning/src/lib.rs:50-81, 230-235` |
| 12 | `PlanHistory::update_for` | `cb_planning/src/lib.rs:152-181` |
| 13 | `Project::update_for` / `apply_update` | `cb_planning/src/lib.rs:298-328` |
| 14 | `PrototypesSpatialGrid` 与 `difference` | `cb_planning/src/lib.rs:356-472` |
| 15 | `PlanResult::actions_to` | `cb_planning/src/lib.rs:489-568` |
| 16 | `PrototypeID::from_influences/add_influences` | `cb_planning/src/lib.rs:632-643` |
| 17 | `PlanningLogic::calculate_result` | `cb_planning/src/lib.rs:753-777` |
| 18 | `Construction::implement` / `Temporal::tick` | `cb_planning/src/construction/mod.rs:120-160` |
| 19 | `PlanManager::implement` / `implement_artificial_project` | `cb_planning/src/plan_manager/mod.rs:76-130` |
| 20 | `PlanManager::try_ensure_preview` / `set_intent` | `cb_planning/src/plan_manager/interaction/mod.rs:101-154, 176-207` |
| 21 | `CBPlanningLogic` 三步组合 | `cb_simulation/src/planning/mod.rs:19-25` |
| 22 | `CBGestureIntent` / `CBPrototypeKind` | `cb_simulation/src/planning/mod.rs:33-48` |
| 23 | `setup_common` / `spawn_for_server` | `cb_simulation/src/lib.rs:33-58` |
| 24 | `LANE_DISTANCE` 等尺寸 | `cb_simulation/src/dimensions.rs:3-17` |
| 25 | `transport_planning::calculate_prototypes` 入口 | `cb_simulation/src/transport/transport_planning/mod.rs:189-221` |
| 26 | 路口车道 ID 由交点与坐标派生 | `cb_simulation/src/transport/transport_planning/mod.rs:289-298` |
| 27 | `create_connecting_lanes` 角色与相位 | `cb_simulation/src/transport/transport_planning/intersection_connections.rs:10-79, 230-372` |
| 28 | `RoadPrototype::construct` | `cb_simulation/src/transport/construction/mod.rs:25-75` |
| 29 | `Lane::connect_overlaps`（Band 4.5） | `cb_simulation/src/transport/construction/mod.rs:234-322` |
| 30 | `Lane::unbuild` 断开计数 | `cb_simulation/src/transport/construction/mod.rs:390-445` |
| 31 | `try_reconnect_building` 半径 | `cb_simulation/src/transport/construction/mod.rs:470-507` |
| 32 | `static mut MEMOIZED_BANDS_OUTLINES` 线程注释 | `cb_simulation/src/transport/construction/mod.rs:131-132` |
| 33 | `struct Lane` / `SwitchLane` | `cb_simulation/src/transport/lane/mod.rs:11-18, 42-48` |
| 34 | `enum Interaction` | `cb_simulation/src/transport/lane/connectivity.rs:29-54` |
| 35 | `struct Microtraffic` / `LaneCar` / `Obstacle` | `cb_simulation/src/transport/microtraffic/mod.rs:19-27, 53-86` |
| 36 | `MICROTRAFFIC_UNREALISTIC_SLOWDOWN` | `cb_simulation/src/transport/microtraffic/mod.rs:42-44` |
| 37 | `TRAFFIC_LOGIC_THROTTLING` 与 `Lane::tick` | `cb_simulation/src/transport/microtraffic/mod.rs:151-152, 248-257` |
| 38 | `intelligent_acceleration` IDM 公式 | `cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:5-35` |
| 39 | `obstacles_for_interaction` | `cb_simulation/src/transport/microtraffic/mod.rs:743-799` |
| 40 | `Link::pathfinding_tick` / `on_routes` / `join_landmark` | `cb_simulation/src/transport/pathfinding/mod.rs:37-241` |
| 41 | 路由常量与 `PathfindingCore` | `cb_simulation/src/transport/pathfinding/mod.rs:273-284, 350-352` |
| 42 | `Link for Lane`（`can_be_landmark`） | `cb_simulation/src/transport/pathfinding/road_pathfinding/mod.rs:18-36, 48-90` |
| 43 | `Trip::location_resolved` 加车 | `cb_simulation/src/transport/pathfinding/trip/mod.rs:108-174` |
| 44 | `Trip::finish` 与 `TripFate` | `cb_simulation/src/transport/pathfinding/trip/mod.rs:32-41, 70-105` |
| 45 | `TripCreator::wake` 使用 `thread_rng().shuffle` | `cb_simulation/src/transport/pathfinding/trip/mod.rs:220-238` |
| 46 | `TransportUI` trait 与 `car_info` | `cb_simulation/src/transport/ui/mod.rs:20-64, 151-182` |
| 47 | `LandUse` 枚举与 `Lot` | `cb_simulation/src/land_use/zone_planning/mod.rs:31-63` |
| 48 | `zone_planning::calculate_prototypes` | `cb_simulation/src/land_use/zone_planning/mod.rs:135-157, 244-348, 350-462` |
| 49 | `Lot::split_for` | `cb_simulation/src/land_use/vacant_lots/mod.rs:69-257` |
| 50 | `VacantLot::suggest_lot` | `cb_simulation/src/land_use/vacant_lots/mod.rs:304-338` |
| 51 | `LotPrototype::construct` | `cb_simulation/src/land_use/construction/mod.rs:11-33` |
| 52 | `Building` 与 `units_for_style` | `cb_simulation/src/land_use/buildings/mod.rs:63-72, 295-313` |
| 53 | `Building::try_offer_unit` / `destruct` | `cb_simulation/src/land_use/buildings/mod.rs:99-126, 159-204` |
| 54 | `build_building` / `ideal_lot_shape` | `cb_simulation/src/land_use/buildings/architecture/mod.rs:20-29, 99-360` |
| 55 | `generate_house_footprint` | `cb_simulation/src/land_use/buildings/architecture/mod.rs:488-534` |
| 56 | `Variable/Choice` 与 `ArchitectureRule` | `cb_simulation/src/land_use/buildings/architecture/language.rs:13-78` |
| 57 | `CorpusRule::collect_geometry` / `FacadeRule` / `RoofRule` | `cb_simulation/src/land_use/buildings/architecture/language.rs:291-327, 606-668, 718-733` |
| 58 | ConfigManager 与 YAML watcher | `cb_simulation/src/land_use/buildings/architecture/mod.rs:536-550`；`cb_util/src/config_manager/mod.rs:102-147` |
| 59 | `vegetation::calculate_prototypes` 噪声与环绕数 | `cb_simulation/src/environment/vegetation/mod.rs:105-247` |
| 60 | `Resource` 枚举与 `ResourceMap`/`Inventory` | `cb_simulation/src/economy/resources.rs:1-20, 58-194` |
| 61 | `Deal` / `Market::search` / `TripCostEstimator::on_distance` | `cb_simulation/src/economy/market/mod.rs:10-88, 193-233` |
| 62 | `Household` trait 与 `top_problems` / `deal_usefulness` | `cb_simulation/src/economy/households/mod.rs:50-64, 244-263, 427-456` |
| 63 | `choose_deal` / `start_trip` / `on_trip_result` | `cb_simulation/src/economy/households/mod.rs:458-574, 587-674` |
| 64 | 超卖回滚 hack 与竞态 TODO | `cb_simulation/src/economy/households/mod.rs:837-872, 944-950` |
| 65 | `HouseholdCore` | `cb_simulation/src/economy/households/mod.rs:1007-1051` |
| 66 | `TaskEndScheduler` | `cb_simulation/src/economy/households/tasks/mod.rs:37-89` |
| 67 | `Offer` 字段 | `cb_simulation/src/economy/households/offers/mod.rs:15-25` |
| 68 | `Family` 报价、importance、decay | `cb_simulation/src/economy/households/household_kinds/family/mod.rs:36-57, 140-207` |
| 69 | `GroceryShop` 报价与 decay | `cb_simulation/src/economy/households/household_kinds/grocery_shop/mod.rs:25-56, 102-137` |
| 70 | `Mill` 空 `EvaluationRequester` 与 decay | `cb_simulation/src/economy/households/household_kinds/mill/mod.rs:95-110, 139-142` |
| 71 | `Bakery` decay 原料为正 | `cb_simulation/src/economy/households/household_kinds/bakery/mod.rs:101-116` |
| 72 | `NeighboringTownTrade` 报价表 | `cb_simulation/src/economy/households/household_kinds/neighboring_town_trade/mod.rs:29-189` |
| 73 | `ImmigrationManager::wake` 权重抽样 | `cb_simulation/src/economy/immigration_and_development/mod.rs:98-180` |
| 74 | `DevelopmentManager::try_develop` / `on_suggested_lot` | `cb_simulation/src/economy/immigration_and_development/mod.rs:248-290` |
| 75 | `FnvRng` / `seed` / `uuid` | `cb_util/src/random.rs:8-44` |
| 76 | `AsyncCounter` | `cb_util/src/async_counter.rs:1-33` |
| 77 | `Log::get_after` 增量日志 | `cb_util/src/log/mod.rs:69-89` |
| 78 | `ConfigManager::update_all_entries` / `ConfigUser` | `cb_util/src/config_manager/mod.rs:47-57, 149-164` |
| 79 | 浏览器 `start()` 与 `MainLoop::frame` | `cb_browser_ui/src/lib.rs:40-160` |
| 80 | `to_js_mesh` / `flatten_vertices` | `cb_browser_ui/src/browser_utils/mod.rs:7-42` |
| 81 | `BrowserPlanningUI` 与 JS 导出 | `cb_browser_ui/src/planning_browser/mod.rs:21-135, 137-172, 245-274` |
| 82 | `BrowserTransportUI::on_frame` 全量拉车 | `cb_browser_ui/src/transport_browser/mod.rs:59-97` |
| 83 | `BrowserLandUseUI::on_building_constructed` 调 `build_building` | `cb_browser_ui/src/land_use_browser/mod.rs:68-136` |
| 84 | `BrowserVegetationUI` 延迟重建实例 | `cb_browser_ui/src/vegetation_browser/mod.rs:145-311` |
| 85 | 浏览器家庭 `CDict` 序列化 workaround | `cb_browser_ui/src/households_browser/mod.rs:48-60` |
| 86 | `citybound.tsx` WASM 加载与 `cbRustBrowser.start()` | `cb_browser_ui/src/citybound.tsx:122-123, 233` |
| 87 | `debug::plan_grid` / `spawn_cars` | `cb_browser_ui/src/debug/mod.rs:13-69` |
| 88 | `architecture_rules.yaml` FamilyHouse 链 | `modding/architecture_rules.yaml:1-148` |
| 89 | 固定 nightly 与 cargo-web | `repo_scripts/tooling.js:4-6` |
| 90 | `kay_codegen` 构建入口 | `cb_simulation/build.rs`、`cb_planning/build.rs`、`cb_time/build.rs`、`cb_browser_ui/build.rs` |

## F. 术语 / 枚举速查

- **Actor / ID**：`XxxID(RawID)` 是 `kay` 的地址句柄；`global_first(world)` = 该类型全局唯一实例（如 `Market`、`PlanManager`、`Time`、`Log` 在许多处用 `local_first`）；`global_broadcast(world)` = 该类型/trait 在全局网络内的所有实例（如 `TemporalID`、`TransportUIID`、`BuildingID`）；`local_first`/`local_broadcast` 限定本地节点（`cb_time/src/actors/mod.rs:37`、`cb_simulation/src/lib.rs:52`、`households/mod.rs:205`）。
- **`Fate`**：消息处理返回值 `Fate::Live`（Actor 继续存在）/ `Fate::Die`（销毁），见 `cb_time/src/actors/kay_auto.rs:64-68` 等。
- **`Compact` / `CVec` / `CHashMap` / `CDict` / `COption` / `CString` / `External<T>`**：`compact` crate 的可重定位容器与 kay 的非持久化外部状态包装。
- **`Temporal` / `Sleeper`**：`fn tick(&mut self, dt: f32, current_instant: Instant, world: &mut World)` 与 `fn wake(&mut self, current_instant: Instant, world: &mut World)`（`cb_time/src/actors/mod.rs:9-15`）。
- **`Resource`**：`Wakefulness, Satiety, Money, Groceries, Produce, Grain, Flour, BakedGoods, Meat, DairyGoods`（`economy/resources.rs:2-19`）。
- **`TripFate`**：`Success(Instant), SourceOrDestinationNotResolvable, NoRoute, RouteForgotten, HopDisconnected, LaneUnbuilt, ForceStopped`（`pathfinding/trip/mod.rs:32-41`）。
- **`Interaction`**：`Previous{previous, previous_length}`, `Next{next, green}`, `Conflicting{conflicting, start, conflicting_start, end, conflicting_end, can_weave}`, `Switch{via, to, is_left, start, end}`（`lane/connectivity.rs:29-54`）。
- **`LandUse`**：`Residential, Commercial, Industrial, Agricultural, Recreational, Administrative`（`zone_planning/mod.rs:31-39`）。
- **`LotOccupancy`**：`Vacant` / `Occupied(BuildingStyle)`（`zone_planning/mod.rs:129-133`）。
- **`BuildingStyle`**：`FamilyHouse, GroceryShop, Field, Mill, Bakery, NeighboringTownConnection`（`land_use/buildings/mod.rs:40-48`）。
- **`UnitType`**：`Dwelling, Retail, Agriculture, Mill, Bakery, NeighboringTownTrade`（`buildings/mod.rs:27-35`）。
- **`VegetationType`**：`Shrub, Bush, SmallTree, MediumTree, LargeTree`（`environment/vegetation/mod.rs:18-26`）。
- **`HouseholdTypeToSpawn`**：`Family, GroceryShop, GrainFarm, CowFarm, VegetableFarm, Mill, Bakery, NeighboringTownTrade`（`immigration_and_development/mod.rs:28-38`）。
- **`DecisionState`**：`None` / `Choosing(MemberIdx, Instant, CVec<(Resource, f32)>, CDict<Resource, DecisionResourceEntry>)` / `WaitingForTrip(MemberIdx)`（`households/mod.rs:995-1005`）。
- **`TaskState`**：`GettingReadyAt(RoughLocationID)` / `InTrip(TripID)` / `StartedAt(Instant, RoughLocationID)` / `IdleAt(RoughLocationID)`（`households/tasks/mod.rs:12-18`）。
- **`ArchitectureRule`**：`Building, Corpus, Lot, Fundament, Floor, Facade, FacadeDecoration, Roof, Paving, LotBoundary, LotGround`（`architecture/language.rs:63-76`）；`FacadeRule`：`Face` / `Subdivision`；`CorpusSide`：`Front, Back, Left, Right`。
- **`BuildingMaterial`**：`WhiteWall, TiledRoof, FlatRoof, FieldWheat, FieldRows, FieldPlant, FieldMeadow, WoodenFence, MetalFence, LotAsphalt`（`materials_and_props.rs:1-13`）。
- **`BuildingProp`**：`SmallWindow, ShopWindowGlass, ShopWindowBanner, NarrowDoor, WideDoor`（`materials_and_props.rs:34-41`）。
- **`Action`**：`Construct(PrototypeID)` / `Morph(old, new)` / `Destruct(PrototypeID)`（`cb_planning/src/lib.rs:656-661`）。
- **`RoughLocationResolve`**：`Done(Option<PreciseLocation>, P2)` / `SameAs(RoughLocationID)`（`pathfinding/mod.rs:354-357`）——提供"解析出位置或指向另一对象"的间接寻址（家庭/商店/建筑 `SameAs(site)`，见 `family/mod.rs:230-234`、`buildings/mod.rs:287-291`）。
- **`kay` 概念**：`TypedID`（ID 上发送消息）、`TraitIDFrom`、`ActorOrActorTrait`、`register_trait`/`register_implementor`、`add_spawner`/`add_handler`、`Networking::new(node_id, endpoints, batch_bytes, ok_turn_dist, skip_ratio)`、`mmap_persisted`、`External<T>`、`Fate`（见各 `kay_auto.rs` 与 `cb_server/main.rs:51-61`）。
- **`kay_auto.rs`**：`kay_codegen` 在 `build.rs` 生成的胶水文件。

## G. 未验证项与待核验清单

1. **kay 0.5.1 内部行为**未读源码（不在仓内）：消息队列顺序、跨节点路由规则（`global_first`/`global_broadcast` 是否真的跨网络、如何用 `get_actor_type_id_to_name_mapping` 对齐类型）、`Networking` 回合/批处理/`networking_finish_turn` 返回值语义、持久化目录/文件格式、`new_mmap_persisted` 的落盘时机与崩溃一致性。
2. **compact 0.2.16 `Compact` 布局与序列化**：`CDict<Resource, COption<EvaluatedDeal>>` 序列化失败的真实原因（作者注释见 `cb_browser_ui/src/households_browser/mod.rs:48-49`）；`compact_workaround.rs` 的 `ptr::copy` 是否曾在泛型 Actor 上正确工作；`CVec`/`CHashMap` 在 mmap 上的相对指针策略。
3. **descartes 0.1.20 几何布尔运算**：`AreaEmbedding` 的复杂度、`view(...).get_areas_with_pieces()` 的分段保证、`Area` 方向（`vacant_lots/mod.rs:97` 注释 "fix fucked up orientation"）、`rough_eq_by` 容差语义。
4. **运行期行为未实测**：`TICKS_PER_SIM_SECOND=3` 与主循环 120FPS 组合下的真实模拟倍率；`skip_turns` 在真实网络延迟下如何影响客户端预览与撤销体验；`Time::progress` 中 `TemporalID::global_broadcast` 的遍历顺序是否稳定（影响 `Construction` 组间时序与家庭决策交错）。
5. **确定性边界**：`uuid()`/`thread_rng().shuffle` 之外，`std::collections::HashMap`（浏览器配置缓存）、`CHashMap` 迭代顺序、`Route` 更新的到达顺序是否引入不确定；`seed((ticks, id))` 选人是否会造成同一 tick 内顺序偏好。
6. **半成品与 bug 清单待运行确认**：5 个生产型 kind 的 `EvaluationRequester` 空实现导致 `DecisionState::Choosing` 永久挂起（`mill/mod.rs:139-142` 等）；`Bakery::decay` 原料 `+=`（`bakery/mod.rs:101-116`）；`CorpusRule` 中间层索引 `ratio = n_floors / f` 疑似笔误（`architecture/language.rs:308`）；`AsyncCounter` 无超时；`households::started_using` 超卖回滚与 `withdrawal_confirmed` 竞态（`households/mod.rs:837-872, 944-950`）；`connect_overlaps` 的 "only one interaction per Lane/Lane pair" 假设（`microtraffic/mod.rs:444`）。
7. **工具链可构建性**：`nightly-2020-03-10` + `cargo-web 0.6.24` + 2020 年依赖已很难在当前环境复现；未执行 `npm install`/`cargo build`/`cargo-web build`；`rustup override set` 与旧 nightly 下载可用性未核验。
8. **外部链接文档**：README 指向的 Living Design Doc（Notion）与 `citybound.github.io` 的 API 文档未抓取（按纪律未联网；若需引用设计目标，应另行只读查阅并标注来源）。
9. **数值/平衡**：各 household 的日产量与报价、IDM 参数是否经过任何调参/实测，仓内无 benchmark 或设计目标数字可证。
10. **生产用途**：Citybound 的 Actor 方案在万级车道/十万级家庭下的内存与消息量、`global_broadcast` 的规模上限、`MeshGrouper` 600k 车辆实例在浏览器端的实际表现，均未实测。

## H. 补充：设计观察与代价分析（中文叙述，便于快速消化）

### H.1 为什么这套规划-建造框架值得学、但不必原样照搬

Citybound 的规划层把"玩家意图""推导结果""施工动作""预览状态"四件东西用同一组不可变数据结构串起来：`PlanHistory` 记录意图，`PlanResult` 记录推导结果，`ActionGroups` 记录两者差异，`Construction` 记录施工进度。它的真正价值不在于 Rust 代码本身，而在于把"世界编辑"看成一种**可计算、可比较、可回放的数据变换**，而不是一连串对对象的命令式修改。对自研 WorldBox-like 而言，如果未来想让玩家或 AI 以"画一块区域、发布一道神谕、触发一场灾变"的方式干预世界，同时又希望这些干预能撤销、能同步给多个客户端、能在回放中重现，那么这条管线几乎可以直接借鉴：意图用命名手势表示，推导用纯函数算出新世界切片，比较用内容 ID 做集合差，落地用分阶段动作组等待子任务回执。真正需要改造的是规模：Citybound 的推导每次全量重算、每次拖拽都清空预览缓存，并且把几何布尔库当成推导主力；若世界达到百万实体规模，必须把推导增量化、把几何运算网格化，并把 `GestureID`、`StepID` 等编辑标识从线程随机 UUID 换成确定性来源。

### H.2 为什么"车是值、车道是 Actor"是这套代码里最实用的性能取舍

Citybound 的宏观结构几乎全是 Actor，但微观交通故意没有 Follow 这个直觉：每一辆车不是独立 Actor，而是`Lane.microtraffic.cars` 数组里的一个普通值，唯一的外部身份是 `TripID`。这样一来，跟驰计算变成对一段连续数组的线性扫描，取"前一辆车"只需读下一个数组元素，不需要哈希查找或消息往返；车辆跨过车道边界时才通过 `add_car` 把值搬进邻车道。作者还叠加了三项节流手段：其一，重计算按 `ticks % 10 == instance_id % 10` 按实例错峰，任意时刻只有约十分之一的车道在算加速度；其二，邻车道之间不共享内存，而是由每条车道周期性导出"会影响你"的障碍物简表并推给交互对象，只有在车道切换、路口冲突区或变道带附近才发生消息；其三，信号灯、变道、寻路等重逻辑各自有独立节流模数。这套组合的代价也很明确：所有近似与错峰都会带来 1 到 10 个 tick 的状态陈旧，排序结构是用线性查找临时顶替的，作者的 TODO 里反复写着 "optimize using BinaryHeap?"，而 `MICROTRAFFIC_UNREALISTIC_SLOWDOWN = 6.0` 更说明这套交通本来就是为了看起来自然而不是为了物理精确。自研项目如果要把它用到人口、动物或部队上，应保留"容器内批量更新、跨界才发消息、按相位错峰"这三条原则，但把排序与索引换成堆、有序容器或空间哈希，并显式记录跨容器延迟。

### H.3 为什么服务端权威与客户端程序化生成要配合使用

Citybound 的浏览器端在启动时会像服务端一样调用 `setup_common` 并创建一个 kay 节点，但它只生成各类 `Browser*UI` Actor，不生成 `Time`、`PlanManager`、`Market` 等世界根 Actor。模拟侧状态变化时只发语义事件，例如建筑建成事件只包含 `id`、`lot`、住户列表与 `BuildingStyle`，不包含任何顶点或三角形；浏览器收到后，用共享的 `build_building` 函数和本地缓存的 `architecture_rules.yaml` 规则现场生成整栋建筑的材质网格与窗户、门、招牌等实例，再通过零拷贝的 `TypedArray` 塞进 React 状态交给 WebGL 渲染。这样做的收益是双重的：第一，网络带宽不再被几何数据占满，服务端只当"世界的唯一真相"；第二，规则一旦被热重载并广播，客户端可以对所有既有建筑重新调用 `get_render_info`，外观立刻按新规则刷新，而无需服务端参与。代价在于浏览器必须拥有一份与服务端一致的规则与几何代码，且 UI 状态大量依赖 `External` 与 `js!` 宏拼装，调试时容易把"模拟错误"与"渲染错误"混在一起；另外车辆渲染目前仍是每帧向所有车道全量拉取数据，只适合演示规模。

### H.4 为什么这套经济系统只能算"可运行的食物链演示"

逐文件读完 8 种 household kind 后可以确认：Citybound 的经济是一个没有价格形成、没有预算约束、没有生产函数的固定配方系统。家庭与商店、农场、邻镇之间通过一模一样的 `Offer`/`Deal`/`Market` 结构交易，交易内容要么是固定的商品包与硬编码价格，要么是内部家庭自给的"睡眠"报价；生产型 kind 每天按固定速率增加产出、扣减原料，连原料不足时是否停产都没有判断。更关键的是，五类生产型 kind 的 `EvaluationRequester` 实现全部为空函数体：它们会在需要资源时向市场发出搜索，市场也会按报价列表逐个回问，但所有返回结果都被忽略，于是这些 kind 的 `DecisionState` 会永远停在 `Choosing`，无法真正完成采购。再加上 `Bakery` 的衰减函数中面粉与乳制品也是加号，几乎可以断定这条食物链只是为了让演示看起来有人在开车购物而搭出的骨架。对自研项目来说，可借鉴的是"需求按缺口乘重要度排序、交易效用按收益除以时长打分、卖家报价带营业时段与最大人数"这些简洁接口，而不应照抄 `decay` 里的固定增减公式。

### H.5 为什么"每车道一个 Actor"不能直接拿来并行

Citybound 在代码里从未声称自己支持多线程并行模拟，主循环把全部世界推进放在单线程回调里；但不少读者看到 Actor 模型会自然地联想到"分片并行"。源码给出的证据恰恰说明这条路线障碍重重：车道在规划推导时会被路口、变道带切得很碎，每段都生成新的 `Lane` 或 `SwitchLane` Actor，每户家庭、每次出行也各占一个 Actor；施工侧还有被标记为 "not thread safe for now" 的全局可变缓存，植被生成与浏览器入口也各有 `static mut` 全局；更麻烦的是交通逻辑依赖 `ticks` 与 `instance_id` 同余的错峰配对，以及"每条车道对只有一个交互"的假设，一旦分到不同线程、推进步调不一致，这些假设都要重写。此外，Trip 创建时还用线程随机打乱车道顺序，浏览器与服务的 UUID 也来自线程随机，直接破坏了内容 ID 的会话间可复现性。因此，若目标是百万级个体并行模拟，正确顺序应是：先把热路径实体降级为分块数组并消除全局可变状态，再设计显式分片调度与确定性随机源，最后才考虑是否保留消息化系统边界。

### H.6 对"最小侵入扩展"的总结

如果要在 Citybound 里快速验证一个新玩法，最省力的入口其实有三个：一是调用 `implement_artificial_project`，把外部构造的 `Plan`/`Project` 当作一次普通规划提交，系统会自动完成推导、差分与分阶段施工，现有的植被世界生成和开发经理都用这个办法；二是新增一个实现 `Temporal` 或 `Sleeper` 的 Actor，在 `setup_common` 与 `spawn_for_server` 各加一行注册，再通过 `LaneID::global_broadcast`、`BuildingID::global_broadcast`、`MarketID::global_first` 等既有句柄发消息，就能对世界施加破坏、奖励或生成事件；三是在浏览器 `debug` 模块加一个 `js_export` 函数，用 `global_first` 或 `global_broadcast` 发命令，再在 React 调试面板里加按钮。反过来，若新玩法要求新的资源类别、新的建筑风格或新的地块用途，就必须同时改枚举、工厂匹配、权重抽样、UI 渲染与 YAML 规则，改动面会迅速变大，这也说明这套代码的扩展性目前仍停留在"单点注入"而非"体系化 Mod"。

### H.7 逐章复核要点

- 入口与主循环：确认 `main.rs` 的三次 `process_all_messages` 与 `time.progress`、`networking_finish_turn` 的顺序准确；确认 `new_mmap_persisted` 是服务端唯一的持久化入口。
- 规划：确认 `calculate_result`、`actions_to`、`Construction::tick` 三者的调用链与"动作组等待子任务回执"的屏障语义。
- 交通：确认车辆不在 Actor 世界内、IDM 参数、10 tick 节流、信号灯 30 tick 相位、`SwitchLane` 横向动力学与障碍物推送条件。
- 土地：确认 `split_for` 的接受窗口、切分方向与递归宽度上限，确认邻镇 300m 阈值与八分圆逻辑。
- 经济：确认 8 种 kind 的报价数值、`decay` 公式与 5 个空 `EvaluationRequester`；确认 `TripCostEstimator` 的速度常量与营业时间前移。
- 浏览器：确认 `start()`、`MainFrame`、`FrameListener`、`js!` state 更新、`TypedArray` 传递与客户端 `build_building` 调用。
- 验证边界：凡涉及 kay/compact/descartes 内部机制、多线程行为、未运行代码的运行时结果，正文均已标为 `[推断]`/`[归纳]`，不作为结论性事实。

### H.8 给下一位读者的最短路径

若只有半小时：先读 `REPORT.md` 的摘要与第 11、15 章，再读 `ESSENCE.md` 的精华 1、3、4、11，最后翻 `cb_planning/src/lib.rs` 的 `calculate_result` 与 `actions_to`、`cb_simulation/src/transport/microtraffic/mod.rs` 的 `Lane::tick`。若有一整天：按 `READING_LOG.md` 的顺序从 `cb_server/main.rs` 读到 `cb_browser_ui/src/lib.rs`，边读边对照 `APPENDIX.md` 的字段表与常量表；若要评估是否引入某条设计，优先读 `notes/implemented/` 下六篇决策笔记以及被否路线笔记，它们把"当时为什么这样选、放弃了什么、何时需要重访"写得比代码注释更完整。
