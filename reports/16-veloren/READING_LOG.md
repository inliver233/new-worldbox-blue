# 16-veloren 逐文件精读台账（READING_LOG）

> 仓库：`repos/16-veloren`，commit `d193e7ddfbada636fdba36e3c854a58d77318f66`。行数为 `wc -l` 结果。阅读方式：**全文** = 用 Read 从第 1 行读到文件末行；**分段** = 分段 Read 了核心区间（区间见"关键锚点"或"覆盖"）；**检索** = 仅用 `rg -n`/`sed -n` 定位片段并核对符号。已实际用 Read 通读全文的核心文件共 **42 个**（下表标"全文"者；不含仅检索/分段者）。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `rtsim/src/lib.rs` | 337 | 全文 | rtsim 核心/调度 | 设计哲学：全图低分辨率模拟、明确不管微观；非 ECS 的表+规则+事件；`RtState` 三张 AnyMap；8 条默认规则；`tick` 只发 `OnTick` | `:1-137,162-166,199-209,236-254,298-336` |
| `rtsim/src/event.rs` | 90 | 全文 | rtsim 事件 | 7 个事件：OnSetup/OnTick/OnDeath/OnHelped/OnHealthChange/OnTheft/OnMountVolume；事件只带最小数据，handler 拿 `EventCtx` | `:11-22,24-91` |
| `rtsim/src/ai/mod.rs` | 1200 | 全文 | rtsim NPC AI 框架 | `Action` trait（tick→ControlFlow）+ 组合子（then/and_then/repeat/stop_if/interrupt_with/choose/seq/until/just/now）；`Tree` 优先级抢占 `URGENT=100/IMPORTANT=50/CASUAL=0`；`discrete_chance` 与 dt 无关 | `:61-96,150-424,656-791,764-772` |
| `rtsim/src/rule/mod.rs` | 30 | 全文 | rtsim 规则接口 | `Rule{fn start(&mut RtState)->Result<Self,RuleError>}`；`RuleError::NoSuchRule` | `:13-30` |
| `rtsim/src/rule/simulate_npcs.rs` | 360 | 全文 | rtsim 离屏移动/健康情绪 | 离屏 `Simulated` 仅按 `NpcActivity::Goto/GotoFlying` 直线推进并贴地；飞艇 z 直接设定防卡地；水生物种只能走河流；`new_home`/`quests_to_create`/`job` 落表；Loaded 才保留动作 | `:51-68,87-118,132-183,185-325,329-350` |
| `rtsim/src/rule/sync_npcs.rs` | 159 | 全文 | rtsim 数据同步 | OnSetup 建 `actor_grid`/站点人口/`nearby_sites_by_size`；每 tick 更新 `current_site`、站点流言互通、`actor_grid` 增删；玩家 `last_present_at` 超一 tick 即 `Presence=None` | `:20-67,93-159,148-157` |
| `rtsim/src/rule/cleanup.rs` | 80 | 全文 | rtsim 清理 | 情绪衰减 30 tick、NPC 清理 100 tick、阵营/站点 30 tick，按 `seed+tick` 错峰；移除已死 NPC；报告按时间过期 | `:5-9,19-76` |
| `rtsim/src/rule/replenish_resources.rs` | 45 | 全文 | rtsim 资源恢复 | 目标 1 游戏小时回满；每 tick 只处理 8192 个 chunk，按 `tick % group_count` 轮转；线性 `res += world_area*dt/(3600*8192)` clamp 0..1 | `:9-15,25-40` |
| `rtsim/src/rule/migrate.rs` | 206 | 全文 | rtsim 读档对账 | 按 origin 绑定 world site、删孤儿/补新站、为无家 NPC 重选同阵营有房站点、重配飞艇/船长、重算 architect 人口 | `:21-205,28-71,77-119,146-201` |
| `rtsim/src/rule/report.rs` | 74 | 全文 | rtsim 流言 | 死亡推给周围 32 内 NPC、偷窃 24 内；懒创建 Report 避免无人听说也建对象；TODO 建议改为按 chunk 存而非推 inbox | `:19-74` |
| `rtsim/src/rule/architect.rs` | 615 | 全文 | rtsim 死亡补员 | 32 tick 跳一次；`MIN_SPAWN_DELAY=86400s`；按 wanted 配额生成假死亡；`spawn_npc` 优先同阵营站点→职业对应 plot→按物种挑 chunk 过滤器→5 天超时后 `spawn_anywhere`；注释承认拿不到 ChunkStates 防不住刷在已加载块 | `:24-32,55-252,260-287,329-419,421-615` |
| `rtsim/src/rule/npc_ai/mod.rs` | 1781 | 全文 | rtsim NPC 行为树 | `SIMULATED_TICK_SKIP=10`；按 `(seed+tick)%10` 错峰；取走 brain 后 `par_iter_mut`；`think→humanoid→adventure/villager/pirate/hired`；`villager` 有昼夜/周末/下雨/职业/酒馆完整日程；`check_inbox` 处理流言/雇佣/对话 | `:97-212,584-610,746-1077,1079-1173,1247-1477,1479-1498,1500-1569,1766-1781` |
| `rtsim/src/rule/npc_ai/movement.rs` | 480 | 全文 | rtsim 寻路/旅行 | 站内 tile A*（1000 迭代、tile 代价+建筑 10000 软禁）；站间 track 图 A*（250）；`traverse_points` 两级混合；`travel_to_site` 无路直线兜底；`goto` 每 12 格刷新 waypoint | `:3-73,75-130,157-176,181-234,334-480` |
| `rtsim/src/rule/npc_ai/util.rs` | 189 | 全文 | rtsim 对话动作 | `do_dialogue` 带 600s 兜底超时与 `on_cancel` 收尾；`ask_question` 校验 `DialogueId/tag/response_id` 防伪造；`say_statement` 等 ACK 并带超时 | `:25-56,58-129,49,131-189` |
| `rtsim/src/rule/npc_ai/airship_ai.rs` | 1361 | 分段（1-70 + 检索） | rtsim 飞艇 AI | `AIRSHIP_PROGRESS_UPDATE_INTERVAL=5.0`；`AirshipRouteContext` 维护航段/进近/停靠/公告队列；debug 宏分级日志 | `:40-70` |
| `rtsim/src/rule/npc_ai/quest.rs` | 904 | 分段（1-70） | rtsim 任务 | `create_deposit` 直接经 `ActorSystemData.inventories` 读写 ECS 库存核对押金 | `:12-70` |
| `rtsim/src/rule/npc_ai/dialogue.rs` | 683 | 分段（1-50） | rtsim 对话剧本 | 对话按 `Job`/任务关系生成选项（任务请求、雇佣、取消雇佣、护送等）；本地化 key 驱动 | `:10-50` |
| `rtsim/src/generate/mod.rs` | 208 | 全文 | rtsim 初始生成 | `wanted_population` 由站点 plot 数/世界面积推导；生成 16 阵营+每 world site 一站 rtsim site+每飞艇停靠点一船一人；用世界种子派生 rng | `:26-82,85-164,174-207` |
| `rtsim/src/data/mod.rs` | 166 | 全文 | rtsim 持久根 | `CURRENT_VERSION=11` 仅用于硬清空；`Data` 11 字段；MessagePack `rmp_serde` 读写；`ReadError::VersionMismatch` 保留旧数据；`rugged_ser_enum_map` 省默认值 | `:32-70,99-119,122-166` |
| `rtsim/src/data/actor.rs` | 845 | 全文 | rtsim 核心表 | `SimulationMode{Simulated,Loaded}`；`Controller` 为意图；`Npc` 持久字段仅 known_reports/personality/sentiments/job；`Actor` 含 seed/body/role/home/faction/presence；`Actor::clone` 故意清动态字段；`Actors` slotmap+`ActorLinks`+`actor_grid`，`nearby` 3×3 chunk 且注明半径/复杂度限制 | `:42-49,65-83,273-342,362-394,527-544,582-604,775-834` |
| `rtsim/src/data/site.rs` | 100 | 全文 | rtsim 站点表 | `Site{wpos,faction,known_reports,count_loaded_chunks,world_site,population,nearby_sites_by_size}`；`Sites=DenseSlotMap+world_site_map`；注释说明与 worldgen 站点的脆弱 1:1 链接 | `:15-54,69,73-89` |
| `rtsim/src/data/nature.rs` | 66 | 全文 | rtsim 资源因子 | 只存"变化量"：每 chunk `res: EnumMap<TerrainResource,f32>`（1.0=全量生成）；`Grid<Chunk>`；`chunk_resources(_mut)` 访问器 | `:7-16,28-38,42-66` |
| `rtsim/src/data/sentiment.rs` | 201 | 全文 | rtsim 情绪 | i8 存储 -1..1；`change_by` 饱和+封顶；`decay` 概率随强度变化（28 分钟~47 小时级别）；`cleanup` 超 128/1024 用 BinaryHeap 按绝对值保留重要项 | `:9-14,37-96,109-191` |
| `rtsim/src/data/architect.rs` | 158 | 全文 | rtsim 人口追踪 | `Death{time,body,role,faction}`+`VecDeque`；`TrackedPopulation` 按 body/role 分类；`Population` 用 EnumMap；`Architect` 存 deaths 队列与启动重算的 population/wanted | `:13-47,91-126,136-158` |
| `rtsim/src/data/report.rs` | 86 | 全文 | rtsim 流言数据 | `Report{kind,at_tod}`；`remember_for`：谋杀 15 天/普通死亡 5 天/偷窃 1.5 天；`Reports` slotmap + 时间过期清理 | `:25-47,50-80` |
| `rtsim/src/data/faction.rs` | 43 | 全文 | rtsim 阵营 | `Faction{seed,leader,good_or_evil(TODO 很蠢),sentiments}`；`Factions` slotmap | `:9-17,26-33` |
| `rtsim/src/data/airship.rs` | 230 | 分段（1-80） | rtsim 飞艇数据 | `AirshipSim` 不持久化，只存 `assigned_routes: DHashMap<ActorId,(route,leg)>` 与 `route_pilots`；启动由 `register_airship_captain` 绑定 world 航线 | `:14-24,46-80` |
| `server/src/rtsim/mod.rs` | 383 | 全文 | 服务器 rtsim 宿主 | `RtSim` 含 file_path/last_saved/state/save_thread；`new` 读档逻辑（版本回退、坏档重命名备份、重新生成）；9 个 `hook_*` 事件入口；`save` 克隆整份 Data 交专用线程原子写；`ChunkStates` 网格 | `:33-138,140-149,151-308,310-372,374-383` |
| `server/src/rtsim/tick.rs` | 726 | 全文 | 服务器 rtsim 系统 | 构造 `ActorSystemData` 并 `state.tick`；每 60s 存盘；`trader_loadout` 从站点库存抽样+硬编码补丁；离屏→Loading 的 `CreateNpcEvent/CreateShipEvent`；ECS↔Actor 双向同步；Loaded 下 actions/outbox 交换；Simulated 发 `DeleteEvent` | `:40-141,173-203,445-476,506-547,552-592,594-651,653-724` |
| `server/src/rtsim/event.rs` | 11 | 全文 | 服务器 rtsim 事件 | 只重导出 `OnBlockChange{changes: Vec<BlockDiff>}` | `:1-11` |
| `server/src/rtsim/rule/mod.rs` | 9 | 全文 | 服务器规则注册 | `start_rules` 只启动 `DepleteResources` | `:6-9` |
| `server/src/rtsim/rule/deplete_resources.rs` | 53 | 全文 | 方块改动→资源 | `OnBlockChange` 里按 `max_res` 与方块 damage/required 比例增减 `nature.res`；只对已加载 chunk 生效 | `:7-53` |
| `server/src/lib.rs` | 1935 | 分段（155-195,330-520,790-1042 + 检索） | 服务器主 tick | 9 步 tick 注释与实现；`world.tick(dt)` 空调用；`run_sync_systems`；rtsim 区块卸载钩子；删除视野外 NPC 并回写 rtsim；`MIN_VD=6`；慢作业配置；`PersistenceScheduler::every(10s)`；实验性地形持久化告警 | `:169,258,350-366,403-429,462,792-1042` |
| `server/src/sys/terrain.rs` | 819 | 分段（1-226,270-411,655-819） | 区块生命周期 | 4 步职责；请求→慢作业生成→回收插入→`hook_load_chunk`→刷实体→发给附近玩家；每 16 tick 扫 1/16 chunk 卸载；`convert_to_loaded_vd` MIN_VD/UNLOAD_THRESHOLD=2/MAX_VD=128；presence 列表排序去重 | `:97-175,271-409,661-682,732-819` |
| `server/src/sys/entity_sync.rs` | 592 | 分段（220-399 + 检索） | 实体同步 | 按 region 并行；7 档距离分频 1/2/3/6/8/16/32 tick + `tick+entity.id()` 错峰；voxel collider 始终同步；`Either` 惰性构造；region 内先发实体创建/删除再发组件 | `:107-143,224-244,246-319` |
| `server/src/sys/subscription.rs` | 283 | 分段（1-80） | 区域订阅 | 客户端 chunk 或 view distance 变化时增删 `RegionSubscription.regions`；按模糊阈值避免抖动的注释流程 | `:29-79` |
| `server/src/chunk_generator.rs` | 123 | 分段（1-90） | 区块生成器 | 无界 crossbeam channel；`pending_chunks: HashMap<key, Arc<AtomicBool>>`；生成前取 `rtsim.get_chunk_resources(key)`；取消只通知首个请求者的 FIXME | `:24-31,40-90` |
| `server/src/persistence/mod.rs` | 255 | 全文 | 角色存档 | `PersistedComponents` 9 字段；`refinery` 嵌入迁移；Diesel→rusqlite 一次性迁移；SQLite WAL/busy_timeout/prepared cache；`vacuum_database` | `:30-52,166-192,206-255` |
| `server/src/terrain_persistence.rs` | 478 | 分段（1-90） | 地形持久化（实验） | `MAX_BLOCK_CACHE=64_000_000`；`HashMap`+`LruMap`；`apply_changes` 把改动方块写回新生成 chunk 并重置未变块 | `:20-31,36-89` |
| `server/src/events/trade.rs` | 913 | 分段（1-70） | 玩家交易 | `notify_agent_prices` 用站点 `get_site_prices` 更新交易 UI；`Trades` 资源与 `ProcessTradeActionEvent` | `:35-66` |
| `server/src/events/mod.rs` | 243 | 检索（45-80） | 服务器事件框架 | `ServerEvent{handle(events, data)}`；`EventHandler<T>` 作为 ECS System 消费 `EventBus<T>` | `:45-80` |
| `server/src/events/entity_manipulation.rs` | 3674 | 检索 | 实体事件 | `hook_rtsim_actor_hp_change`（:283）、`hooked_actor_helped`（:384）、`hook_rtsim_actor_death`（:1369）调用点 | `:283,384,1369` |
| `server/src/sys/agent/mod.rs` | 272 | 分段（1-120） | 在场 agent 调度 | `sys::agent::Sys` 用 `par_join` 并行遍历所有 Agent 并跑行为树；依赖 `server_agent` 的 `action_nodes`/`attack`/`data` | `:1-120` |
| `server/src/sys/agent/behavior_tree/mod.rs` | 1036 | 分段（1-130,580-660） | 在场行为树 | 根树 7 个节点顺序；`BehaviorTree{tree: Vec<BehaviorFn>}` 短路；`handle_rtsim_actions` 把 Say/Attack/Dialogue 转 ECS 动作 | `:47-84,598-660` |
| `server/agent/src/action_nodes.rs` | 2509 | 分段（92-175,255-395） | 在场动作节点 | `path_toward_target`：分离力→`in_loaded_chunk` 判断→`Chaser::chase`；`Goto` 节点用 PID 控高、5 条射线避障；无 rtsim 目标节点按 `NpcActivity` 分派 | `:94-170,273-388,562-640` |
| `server-cli/src/main.rs` | 442 | 分段（47-50,285-442） | 服务器入口/时钟 | `const TPS: u64 = 30`；`Clock::new(1/TPS)`；`server.tick`；每 1000 tick keepalive；TUI/Web 消息处理；`clock.tick()` | `:49,287-442` |
| `world/src/lib.rs` | 802 | 全文 | 世界总装/区块生成 | `World{sim,civs}`；`generate` 四阶段；`World::tick` 为空；`generate_chunk`：40×40 z-cache→填体素→9 层装饰→site render→waypoint/wildlife supplement→defragment→rtsim 资源掷骰；`get_lod_zone` 导出树与建筑实例 | `:102-171,339-614,617-794` |
| `world/src/sim/mod.rs` | 2860 | 分段（多段通读，见下） | 地形生成 | 默认 1024×1024 chunk；噪声配置；高程公式；侵蚀 100 步与各物理参数（θ=0.4、kf=1e-6、kd=1e-2/4、ε₀ 5.3e-5..2.078e-3、α 1.6e-2..4.2e-2）；湖泊/汇流/河流；温度湿度 Irwin-Hall；群系阈值；沙丘/土壤起伏；`SimChunk` 21 字段；`generate_cliffs/seed_elements` | `:88-93,147-165,759-841,1018-1089,1146-1330,1474-1564,1694-1714,2503-2528,2577-2736,2793-2824` |
| `world/src/sim/erosion.rs` | 2683 | 分段（1-300,699-790,2510-2590） | 侵蚀/水文算法 | `RiverData`；`get_multi_drainage` 汇流面积；`get_rivers` 体积流量公式；`erode` SPL+泥石流常数；`do_erosion` 并行初始化 | `:25-27,62-90,152-187,219-269,699-750,2522-2590` |
| `world/src/sim2.rs` | 7 | 全文 | 经济入口 | 世界生成期唯一调用点：`sim2::simulate → simulate_economy` | `:4-7` |
| `world/src/config.rs` | 102 | 全文 | 世界常量 | `CONFIG`：sea_level=140、mountain_scale=2048、snow=-0.8、desert_temp=0.8、rainfall=1/(512·32·32)、river_roughness=0.06125 等；`Features` 开关 | `:11-58,60-94,96-102` |
| `world/src/column.rs` | 1326 | 分段（1-90 + 检索） | 列采样 | `ColumnGen` 插值 `WorldSim` 的 chaos/temp/humidity/rockiness/tree_density/spawn_rate；`ColumnSample`；`Colors` 表 | `:23-66,1274` |
| `world/src/block.rs` | 505 | 分段（1-70） | 方块生成 | `BlockGen` 用 `SmallCache` 缓列采样；`ZCache{sample, calendar}`；`get_with_z_cache` 按列信息决定 z 层方块 | `:28-70` |
| `world/src/pathfinding.rs` | 36 | 全文 | world 寻路 | 仅有 `Searcher`/`SearchCfg` 骨架，`search()` 直接返回 `None`（`TODO: implement this function`），标注 `dead_code` | `:11-36` |
| `world/src/index.rs` | 159 | 分段（1-60） | 世界索引 | `Index{seed,time,noise,sites,trade,wildlife_spawns,colors,features}`；`IndexOwned` 带热重载 watcher；`IndexRef` 是 Copy | `:18-60,67` |
| `world/src/site/mod.rs` | 3411 | 分段（195-305 + 检索） | 站点模型 | `Site{origin,name,tiles,plots,plazas,roads,economy,kind}`；`economy_mut/trade_information/do_economic_simulation`；`spawn_rules/apply_supplement/render` | `:107-200,203-242,268,3173,3328` |
| `world/src/site/economy/mod.rs` | 1424 | 全文 | 站点经济模型 | `Economy` 16 字段；`MINIMUM_PRICE=0.1/STARTING_COIN=1000`；价值 `2^(1-surplus/demand)` + EMA 0.8；劳动 EMA 0.8；生产率=min(stock/demand)；生育 0.05/死亡 0.005；贸易 `plan_trade_for_site/trade_at_site/collect_deliveries`；FIXME 同价问题 | `:27-30,69-112,147-163,272-346,352-792,793-1169` |
| `world/src/site/economy/context.rs` | 570 | 分段（1-399；测试段未读） | 经济历史循环 | `TICK_PERIOD=3 个月`、`HISTORY_DAYS=500 年`→2000 步；每步先派发 delivery→站点 `par_iter_mut` tick→汇总订单→`trade_at_site`；调试 CSV 输出 | `:37-38,151-236` |
| `world/src/site/economy/map_types.rs` | 364 | 分段（1-330） | 经济类型 | `GoodIndex::VALUES` 24 种 Good（GenericIndex<Good,24>）；`GoodMap` 定长数组；`Labor`/`LaborMap`；`default_professions` 从 RON 读；`NaturalResources{per_area,chunks_per_resource,average_yield_per_chunk}` | `:25-56,69-120,180-270,285-316` |
| `world/src/civ/mod.rs` | 2054 | 分段（30-120,215-300,640-800,1730-1800） | 文明/站点/路网 | `initial_civ_count=(3<<(x+y))>>16`（默认 48）；`Civs{civs,places,pois,tracks,track_map,bridges,sites,airships}`；生成阶段枚举；经济邻居来自 track_map；chunk 资源归最近站点；`Track{cost,path}`；`track_between/neighbors` | `:34-59,222-300,654-710,736-760,1736-1745` |
| `world/src/civ/airship_travel.rs` | 2652 | 分段（1-60） | 飞艇航线 | 用 `delaunator::triangulate` 生成飞艇航线/停靠点；`AirshipDockPlatform`/`AirshipDockingSide`/`AirshipFlightPhase` 类型 | `:11-60` |
| `world/src/layer/mod.rs` | 636 | 分段（1-80） | 装饰层 | 层模块：cave/rock/scatter/shrub/spot/tree/wildlife；`PathLocals` 计算路径处桥高/深度 | `:1-80` |
| `common/state/src/state.rs` | 975 | 全文 | 双端状态/主循环 | `State{ecs,thread_pool,dispatcher}`；`MAX_DELTA_TIME=1.0`；`pools` 线程优先级/命名；`setup_ecs_world` 注册 60+ 组件与资源、慢作业池、插件；`State::tick` 时间推进→dispatch→maintain→地形→LocalEvent；`apply_terrain_changes_internal` 方块修改+邻接精灵失效 | `:52-59,135-201,241-442,660-844,847-930` |
| `common/state/src/plugin/mod.rs` | 378 | 分段（1-90） | 插件管理 | `PluginData{name,modules,dependencies}`；sha256 缓存 `*.plugin.tar`；`Plugin{modules,hash,path}`；`store_server_plugin/find_cached` | `:20-90` |
| `common/state/src/plugin/module.rs` | 520 | 分段（1-80） | 插件加载器 | `wasmtime::component::bindgen!` 绑定 `veloren.wit`（plugin/animation/server 三个 world）；`PluginWrapper` 区分 Full/Animation/Server | `:31-80` |
| `common/state/src/plugin/memory_manager.rs` | 117 | 分段（1-60） | 插件 ECS 访问 | `EcsWorld` 仅暴露 entities/health/uid/player/id_maps；`EcsAccessManager` 用 `AtomicRefCell<Option<NonNull<…>>>` 守卫借用 | `:13-56` |
| `common/ecs/src/system.rs` | 488 | 全文 | ECS 系统包装 | `ParMode`/`Phase`/`Origin`；`CpuTimeline`/`CpuTimeStats` 与 `gen_stats`；`System` trait 带 NAME/PHASE/ORIGIN；`dispatch` 加依赖；`Job<T>` 计时且 >500ms 告警；单测验证线程占用估算 | `:5-31,44-213,239-306,340-488` |
| `common/systems/src/lib.rs` | 46 | 全文 | 本地系统接线 | `add_local_systems`：14 个系统的依赖组网（phys 依赖 interpolation/controller/mount/stats；projectile 等依赖 phys） | `:24-46` |
| `common/src/event.rs` | 743 | 分段（1-160,580-660） | 事件总线/构建器 | `EventBus<E>{inner: Mutex<EventBusInner<E>>}`，队列 `VecDeque`；`Emitter` 批量 emit；`LocalEvent` 4 种；`NpcBuilder` 与 `with_rtsim` | `:36-48,55-160,581-640` |
| `common/src/rtsim.rs` | 497 | 全文 | rtsim 桥接类型 | `slotmap::new_key_type!` 生成 ActorId/SiteId/FactionId/ReportId；`Personality` 大五 u8 + 16 特质判定；`RtSimController{activity,actions,personality,heading_to,look_dir}`；`NpcActivity/NpcAction/Dialogue/NpcInput/NpcMsg`；`TerrainResource` 11 种；`Role` 4 种、`Profession` 12 种 | `:30-42,44-204,215-223,235-358,387-411,444-484` |
| `common/src/astar.rs` | 280 | 全文 | 通用 A* | `PathResult{None,Exhausted,Path,Pending}`；`Astar{potential_nodes: BinaryHeap, visited_nodes: HashMap, closest_node}`；`poll(iters, heuristic, neighbors, satisfied)` 可续跑；`PathEntry` 反向排序适配最小堆 | `:43-82,101-111,158-280` |
| `common/src/path.rs` | 1484 | 分段（770-890,1015-1085） | 体素寻路 | `TraversalConfig{is_target_loaded,…}`；`walkable`（未知块视为可走）；`find_path` 9 邻接+方向/跳跃罚；max_iters/poll 预算表；`Chaser` 缓存最多 10 状态；rrt 路径 feature 开关 | `:84-108,513,606-760,825-1072` |
| `common/src/region.rs` | 325 | 分段（1-120） | 区域索引 | `Region` 用 `specs::BitSet`+事件；`TETHER_LENGTH=16`；`REGION_LOG2=9`→512 方块（16×16 chunk）；`RegionMap{regions: IndexMap, tracked_entities: BitSet, entity_to_region: Vec}` | `:19-48,51-64,74-115` |
| `common/src/clock.rs` | 180 | 全文 | 时钟/步长 | `SMOOTH_WEIGHT=0.05`、`NUDGE_RATE=0.05`、`MAX_GAME_DT=0.2`；`tick()` 计算平均 busy/dt/方差，`spin_sleep` 补足，game_time≤real_time，缓动对齐；真时/游戏时 delta | `:48-58,97-179` |
| `common/src/slowjob.rs` | 842 | 分段（1-160） | 慢作业池 | 独立 Rayon 池（避免 work-steal 卡主 tick）；降优先级 15；按名称的 local_limit 与轮转/比例调度；JobMetrics | `:10-71,91-160` |
| `common/src/lod.rs` | 69 | 全文 | LOD 类型 | `ZONE_SIZE=32` chunk；`ObjectKind` 26 种；`Object{kind,pos: Vec3<i16>,flags: InstFlags,color}`；`Zone{objects}`；`to_wpos/from_wpos` | `:7-69` |
| `common/src/trade.rs` | 480 | 分段（320-400） | 交易/商品 | `Good` 枚举 15 变体；`sell_discount` 按品质 1.0/0.9/0.8/0.6/0.5；`SiteInformation{id,unconsumed_stock}`；`SitePrices` | `:320-406` |
| `common/src/terrain/mod.rs` | 574 | 分段（25-115） | 体素/chunk 常量 | `TERRAIN_CHUNK_BLOCKS_LG=5`（32×32）；`TerrainChunkSize::RECT_SIZE`；`CoordinateConversions` wpos↔cpos | `:30-130` |
| `common/src/terrain/block.rs` | 820 | 检索 | 方块属性 | `Block::get_rtsim_resource()` 在 :335 把方块映射为 `TerrainResource`（与 rtsim 持久枚举解耦） | `:335` |
| `common/src/comp/agent.rs` | 1245 | 分段（610-720） | Agent 组件 | `Agent{rtsim_controller,rtsim_outbox,patrol_origin,target,chaser,behavior,psyche,inbox,combat_state,behavior_state,timer,bearing,sounds_heard,multi_pid_controllers,mark,flee_from_pos,awareness,stay_pos}`；`Awareness` 0..1 分档 | `:632-655,663-720` |
| `common/src/uid.rs` | 192 | 检索 | 实体 ID 映射 | `IdMaps` 维护 uid/entity/character/rtsim 多向映射（`rtsim_entity` 在 rtsim quest/tick 使用） | `:1-60`（检索） |
| `client/src/lib.rs` | 3572 | 分段（1-70,2251-2450,3490-3572） | 客户端主 tick | `Client::tick` 7 步（输入写 `Controller` 并上行→收消息→本地更新→`state.tick`→地形→上报物理→事件）；`tick_terrain` 按 view_distance±缓冲请求/移除 chunk；`constant_api_test` 以 `SPT=1/60` 做外部 API 兼容测试 | `:2251-2415,2427-2450,3499` |
| `voxygen/src/run.rs` | 297 | 分段（1-80） | 客户端事件循环 | winit `EventLoop::Poll` + 手写状态栈 `Vec<Box<dyn PlayState>>`（主菜单→游戏）；UI 事件先过滤再分发 | `:13-80` |
| `voxygen/src/mesh/greedy.rs` | 901 | 检索 | 渲染网格 | `GreedyMesh` 贪婪合批体素面，`greedy_mesh(...)` | `:391` |
| `voxygen/src/scene/terrain/mod.rs` | 1863 | 检索 | 地形网格线程 | `ChunkMeshState`/`MeshWorkerResponse`；`mesh_worker` 在独立线程生成 opaque/fluid/shadow mesh | `:124-152,239-289` |
| `voxygen/src/render/pipelines/lod_terrain.rs` | 292 | 分段（1-40） | LOD 地形管线 | `wgpu` 顶点仅 `Vec2`；`LodData{map,alt,horizon,tgt_detail}` 纹理采样实现远景地形 | `:1-40` |
| `plugin/README.md` | 28 | 全文 | 插件说明 | tar 插件 + WASM component（WASI 0.2）+ wasmtime；`plugin.toml` 声明依赖/代码；服务器把插件发给客户端缓存后按需加载；WIP 项 | `:1-28` |
| `plugin/wit/veloren.wit` | 141 | 分段（1-80） | 插件接口契约 | `package veloren:plugin@0.0.1`；types（health/join-result/transform/character-state/error）；animation/events 等 interface | `:1-80` |
| `Cargo.toml` | 251 | 分段（1-120） | 构建配置 | 25 个 workspace 成员；version 0.18.0；GPL-3.0-or-later；dev/release/no_overflow/debuginfo profile 及 `veloren-world` 的 `opt-level=3`/no overflow 特化 | `:3-29,36-37,62-110` |

**小计**：上表登记 **89 个文件**、`wc -l` 合计 **62,644 行**；其中标"全文"的 **42 个文件**共 **13,890 行**；其余为分段/检索。另以 `rg -n`/`sed -n` 批量核对了 `world/src/site/plot/*`、`world/src/layer/*`、`common/systems/*` 的目录结构与关键符号（未逐行计入上表）。

## 未读文件与原因

1. `voxygen/`（443 个 `.rs`、166,312 行）：渲染/动画/UI/音频/单人模式实现，与"世界模拟架构"关系较弱；仅读了 `run.rs`、`mesh/greedy.rs`、`scene/terrain/mod.rs`、`render/pipelines/lod_terrain.rs` 的头部/关键片段，用于确认"渲染与模拟解耦 + greedy meshing + LOD 管线"这一层事实；未读 shader（`.glsl` 67 个）。
2. `network/` 与 `network/protocol/`（`api.rs`、`participant.rs`、`quic.rs`、`channel.rs`、`scheduler.rs` 等约 1.1 万行）：只读了目录、文件规模与 `common/net/src/sync/*` 的同步包/插值/追踪逻辑；QUIC 状态机与拥塞/调度细节未逐行阅读，故报告不对传输层协议作细节结论。
3. `common/systems/src/phys/*`（`mod.rs` 1486 行 + `collision.rs` 954 行 + `weather.rs`）、`common/src/combat.rs`（2440 行）、`server/agent/src/attack.rs`（9077 行）：物理/战斗是"在场微观模拟"，本次只通过接线、接口与注释了解其与主循环/rtsim 的边界，未系统精读其算法。
4. `server/src/cmd.rs`（6650 行）：仅检索了 `do_command` 及若干 `handle_*` 命令名，用于回答"上帝权力扩展点"；未逐条阅读全部管理命令。
5. `world/src/site/plot/*`（40 余种建筑生成器，单个 400–3400 行）与 `world/src/site/generation.rs`、`world/src/sim/util.rs`：仅读 `Site::render/apply_supplement` 的调用关系与目录；未读每种建筑的几何生成细节。
6. `world/src/sim/mod.rs` 若干中间段（如 `generate_cliffs`/`seed_elements` 实现体、`get_map` 的后半段）、`world/src/civ/mod.rs` 的站点选址/路网 A* 完整实现、`world/src/sim/erosion.rs` 的 `erode` 主体逐行公式：采用分段读取，只对报告用到的公式/参数/接口做了核对。
7. `common/state/src/plugin/module.rs` 后半与 `plugin/examples/*`：插件 WIT 绑定细节与示例实现未全读。
8. `rtsim/src/rule/npc_ai/airship_ai.rs`（1361 行）、`quest.rs`（904 行）、`dialogue.rs`（683 行）：只读头部/关键函数，飞艇状态机与全部任务/对话分支未逐行精读。
9. `assets/`：仅统计类型数量与按 specifier 抽样引用（`common.professions`、`common.entity.*`、`world.map.veloren_0_18_0_0` 等），未逐个资产阅读。
