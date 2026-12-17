# APPENDIX：35-dfhack 数据表、常量、伪代码、调用链与锚点索引

> 配套 `REPORT.md` 与 `ESSENCE.md`。所有字段名/行号来自只读仓库 `repos/35-dfhack`（含子模块 `library/xml`、`scripts`）。标注 `[推断]` 者为分析结论。

## A. 核心数据结构字段表

### A.1 `df::map_block`（16×16 区块；`library/xml/df.block.xml:228-340`）

| 字段 | 类型 | 语义 | 布局/容器说明 |
|---|---|---|---|
| `flags` | `block_flags`（uint32 位域） | `designated`、`update_temperature`、`update_liquid`、`update_liquid_twice`、`repath_on_freeze/melt`、`has_aquifer`、`check_aquifer`、`may_have_item/material_spatter`、`has_magma_close/far`、`has_river_high/medium/low` | 内嵌标量；位域定义见 `df.block.xml:2-21` |
| `block_events` | `stl-vector<block_square_event*>` | 矿脉/冰/草/泼溅/足迹/世界建筑/设计优先级等块级多态事件 | 指针容器，按 `getType()` 分流 |
| `block_burrows` | `df-linked-list<block_burrow_link>` | 侵入式 burrow 位掩码链表 | `df.block.xml:234`，`block_burrow` 含 `id`+`tile_bitmask`（`199-214`） |
| `local_feature` / `global_feature` / `global_feature_sq` | int32 | 局部地物索引 / 全局地下区域索引 / 平方索引 | `236-238` |
| `layer_depth` | int16 | 层深（注释：未初始化） | `240` |
| `dsgn_check_cooldown` | int32 | 设计任务检查冷却计时 | `241` |
| `default_liquid` | `tile_designation` 位域 | 边缘液体类型 | `242` |
| `items` | `stl-vector<int32_t>` | 地面物品 ID（`ref-target='item'`） | 用 ID 避免指针失效，`244` |
| `flows` | `stl-vector<flow_info*>` | 流动态对象（液体/气体/雾等） | `245` |
| `flow_pool` | `flow_reuse_pool` | 内嵌流对象复用池 | `247` |
| `map_pos` / `region_pos` | `coord` / `coord2d` | 区块瓦片原点 / 所属中观区域格 | `249-250` |
| `pool_id` | `size_t` | 池 ID（初始 -1） | `252` |
| `tiletype[16][16]` | `tiletype`（uint16 枚举） | 地形码，默认 `OpenSpace` | 内嵌 2D 数组，`256-261` |
| `designation[16][16]` | `tile_designation`（uint32 位域） | 挖掘/平滑/隐藏/光照/露天/地下/含水层/生物群系索引/地层次序等 | `262-266` |
| `occupancy[16][16]` | `tile_occupancy`（uint32 位域） | 建筑占位、单位/物品占位等 | `267-271` |
| `fog_of_war[16][16]` | uint8 | 冒险模式迷雾 | `273-277` |
| `path_cost[16][16]` | int32 | 洪泛寻路代价：直行 `256*cost`，对角 `362*cost` | `276-281` |
| `path_tag[16][16]` | uint16 | 洪泛同步标记（与 `path_distance` 同值，每轮自增，回绕清 0） | `282-287` |
| `walkable[16][16]` | int32 | `levelmap`：0 不可走；A/B 同非零值表示 A↔B 可走 | `288-293` |
| `map_edge_distance[16][16]` | int16 | 可走地图边缘=1，向内每 10 格 +1，隧道=0 | `294-299` |
| `temperature_1[16][16]` / `temperature_2[16][16]` | uint16 | 当前温度 / 常态温度 | `301-310` |
| `lighting[16][16]` | uint16 | 光照 | `312-316` |
| `liquid_flow[16][16]` | `tile_liquid_flow`（uint16 位域） | 液流方向 | `317-321` |
| `region_offset[9]` | int8[9] | 9 个邻接生物群系参考（对应 `BiomeOffset`） | `323-326` |

### A.2 单位与单位容器（`library/xml/df.unit.xml:2606-2890,3168-3178`）

| 字段 | 类型 | 语义 | 说明 |
|---|---|---|---|
| `unit.id` | int32 | 全局唯一 ID（`global_id`） | `key-field`，`find(id)` 二分 `units.all` |
| `name` | `language_name` | 组合名（词/语言/部件索引） | 翻译走 `Translation` |
| `race/caste/sex` | int32/int16/enum | 物种 / 亚种（`ref-target='caste_raw'` + `aux-value='$$.race'`） / 性别 | `df.unit.xml:2606+` |
| `pos` | `coord` | 位置；笼中单位需 `Units::getPosition` 解析容器（`Units.cpp:777-785`） | — |
| `profession/profession2` | enum int16 | 当前 / 原职业，默认 `STANDARD` | — |
| `idle_area{,_threshold,_type}` | `coord` / int32 / enum | 闲置站岗点、阈值、类型 | 注释：失业/闲置时的活动范围 |
| `path` | `{dest: coord, goal: unit_path_goal, path: coord_path}` | 当前寻路目标与路径点 | `2637-2642` |
| `flags1..flags4` | 四个位域 | `inactive`（`isActive` 只看此位，`Units.cpp:144-147`）、`caged`、`ghostly` 等 | `df.unit.xml` |
| `meeting` | `unitplotst` | 会面/约定状态 | — |
| `actions` | `stl-vector<unit_action*>` | 动作队列（联合体 + 类型标签，29 种） | `2873`、`1166-1205` |
| `job.current_job` | `job*` | 当前任务指针 | `2782` |
| `counters.job_counter` | int32 | 工作/移动等待计数器（原名 `movewait`） | `2877` |
| `counters.death_cause/death_id` | enum / int32 | 死因 / 事件 ID | `2880-2881` |
| `counters.{winded,stunned,unconscious,suffocation,webbed}` | int16 | 身体状态倒计时 | `2883-2887` |
| `body.{wounds,blood_count,infection_level,...}` | 容器/标量 | 伤口、血液、感染（≥300 导致流血，注释 `2826-2829`） | — |
| `syndromes.active` | `stl-vector<unit_syndrome*>` | 生效病征（带 `year`/`year_time` 起始） | `3030`、`EventManager.cpp:1000-1008` |
| `inventory` | `stl-vector<unit_inventory_item*>` | 物品（`mode/body_part_id/wound_id`） | `EventManager.cpp:1069-1115` |

`unit_handlerst`（`df.unit.xml:3168-3178`）：`all: stl-vector<unit*>`（原名 `global`，有序 ID）；`active: stl-vector<unit*>`（原名 `play`，**未排序，entry 0 为冒险者**）；`other: units_other`（`df-other-vectors-type`，按 `ANY_RIDER/ANY_BABY` 索引）；`adv_unit: unit*`；`temp_save`（`has-bad-pointers='true'`）；`unit_context_block`（`since='v0.44.06'`）。

`unit_action`（`df.unit.xml:1166-1205`）：`{type: unit_action_type, id: int32, data: union(tag)}`，`data` 成员含 `move/job/jobrecover/attack/jump/holdterrain/releaseternain/climb/talk/unsteady/parry/block/dodge/recover/standup/liedown/pushobject/suckblood/holditem/releaseitem/mount/dismount/leadanimal/stopleadanimal/loadrangedweapon/shootrangedweapon/throwitem/postshootrecovery`。

### A.3 工作与工作容器（`library/xml/df.job.xml:1462-1475,1726-1807`）

| 字段 | 类型 | 语义 | 说明 |
|---|---|---|---|
| `job.id` | int32 | 全局 ID（初始 -1） | `key-field`；`df.job.xml:1727` |
| `list_link` | `job_list_link*` | 侵入式链表节点 | `1728`、`1725` |
| `posting_index` | int32 | `world.jobs.postings` 槽位索引；`-1` 表示未发布/已分配 | `1731` |
| `job_type/job_subtype` | enum | 工作类型 / 手术子类 | `1733-1734` |
| `pos` | `coord` | 工作位置 | `1736` |
| `completion_timer` | int32 | 完成倒计时；`-1` 当 `unit.counters.job_counter < 0` | `1737` |
| `maxdur` | int32 | 最大时长（未初始化注释） | `1738` |
| `flags` | `job_flags` 位域 | `repeat`、`suspend`、`working`（注释：不用于食物/入库）、`item_lost` 等 | `1462-1475` |
| `mat_type/mat_index` | int16/int32 | 材料（`mat_index` 可为染料颜色联合体） | `1740-1742` |
| `reaction_name` / `order_id` | `stl-string` / int32 | 定制反应名 / 管理订单引用 | `1747`、`1774` |
| `items` | `stl-vector<job_item_ref*>` | 已附加物品引用 | `1752` |
| `specific_refs` / `general_refs` | `stl-vector<specific_ref*>` / `stl-vector<general_ref*>` | 反向引用（建筑/单位/区域/物品/清单等） | `1754-1755` |
| `job_items` | `job_reqst` | 物品/材料过滤器集合 | `1757` |
| `guide_path` / `cur_path_index` | `coord_path` / int32 | 领路路径与进度 | `1759-1760` |
| `spec_loc` / `art_spec{type,id,subid}` | `coord` / 复合体 | 特定位置 / 艺术规格 | `1762-1772` |
| `expire_timer` | int32 | 库存搬运超时（注释：+1/50 tick，20 删除） | `1748` |
| `recheck_cntdn` | int16 | 用于 `process_jobs` 的复查计数 | `1750` |

`job_postingst`（`1779-1787`）：`idx`（等于向量下标）、`job: job*`（dead 标志置位后失效）、`flags.dead`、`rough_number_of_applications`（不保存）。
`job_applicationst`（`1789-1789`）：`applicant: unit*`、`posting_index`、`value`。
`job_application_binary_heapst`（`1791-1796`）：`node: job_applicationst[2000]` 静态数组 + `size: int32`（注释：看起来是优先队列）。
`job_handler`（`1797-1807`）：`list: df-linked-list<job_list_link>`；`postings: stl-vector<job_postingst*>`（注释：条目永不删除）；`job_application_heap`；虚方法 `cancel_job(job* ptr)`。

### A.4 `region_map_entry`（世界格；`library/xml/df.region.xml:278-323`）

| 字段 | 类型 | 数值范围/语义 |
|---|---|---|
| `elevation` | int16 | 0–99 海洋；100–149 其他生物群系；150+ 山脉（注释：PSV 普通群系 100–299，后裁 1/4、山脉下移） |
| `rainfall` / `vegetation` / `drainage` / `volcanism` / `salinity` | int16 | 0–100 |
| `temperature` | int16 | Urists，`10000 = 0°C`，步长同华氏度 |
| `evilness` / `savagery` | int16 | 0–32 Good/Calm；33–65 Neutral；66–100 Evil/Savage |
| `snowfall` | int16 | 0–5000（注释疑为湿度） |
| `air_temp/air_x/air_y` | int16 | 气团温度与速度分量 |
| `clouds` / `wind` | 位域 | `region_weather_bits` / `region_daily_winds` |
| `sites` | `stl-vector<world_site*>` | 该格地点 |
| `flags` | `df-flagarray<region_map_entry_flags>` | 标志数组 |
| `region_id` / `landmass_id` / `geo_index` | int32/int32/int16 | 引用 `world_region` / `world_landmass` / `world_geo_biome` |

### A.5 世界历史与历史人物（`library/xml/df.history.xml:233-320`、`df.history_figure.xml:813-902,1021`）

`world_history` 关键字段：`events`/`events_death`（`stl-vector<history_event*>`）、`relationship_events`/`relationship_event_supplements`（`v0.47.01`）、`figures`（`stl-vector<historical_figure*>`）、`event_collections.all` + `event_collections.other[18]`（按 `history_event_collection_type`）、`eras`、`discovered_art_image_id/subid`、`total_art/total_powers/total_megabeasts/total_semimegabeasts`、`secret_heid`、`knowledge_scholar_flags_0..13`、`intrigues`、`live_megabeasts`/`live_semimegabeasts`/`hf_allbeasts`、`hf_beast_actors/hf_civ_actors/hf_plotters`、`hf_teachers[goal_type]`、`hf_artists/hf_poets/hf_bards/hf_dancers/hf_scholars/hf_heros/hf_underbelly/hf_religious/hf_merchant`。

`historical_figure`：`instance-vector='$global.world.history.figures' key-field='id'`（`1021`）；含 `name`、`race/caste`、`appeared_year`、`born_year`、`died_year`、`death_event`、`info`（`historical_figure_info`：声望、关系档案、知识、旅程等，`797+`）等（字段细节见 XML）。链接类：`histfig_entity_link`（`813-900`）派生 member/former_member/mercenary/former_mercenary/slave/former_slave/prisoner/former_prisoner/enemy/criminal/position/former_position/position_claim/occupation/former_occupation/squad/former_squad；`histfig_site_link`（`902+`）派生巢穴/驻地等。

### A.6 其他关键结构

- `world_data`（`df.region.xml:758-861`）：`next_site_id/next_resource_pile_id/next_resource_allotment_id/next_breed_id/next_battlefield_id/next_region_weather_id`、`world_width/world_height`、`moon_angle/moon_phase/flip_latitude/flip_longitude`、`edge_data`、`midmap_data`、`constructions`、`entity_influence/entity_territory`、`sites/landmasses/regions/underground_regions/geo_biomes/mountain_peaks/rivers/battlefields/region_weather/breeds/resource_piles/object_data`、`region_map`（2D 指针）、`variant_flag`、`corner_variant_flag`、`feature_map_seed`、`active_site`、`feature_map`（16×16 shell 动态加载，注释警示）、`embark_notes`、`region_block[6]`、`smm_pathing_data`、`open_list_binary_heap_2Dst open_list`（`860`）。
- `world`（`df.world.xml:517-760+`）：50 余个处理器与子系统（见 REPORT §5.1）；关键全局量：`frame_counter`（`df.world.xml:717` 附近）、`reindex_pathfinding`（`717`）、`pathfinder.heap`（`723-724`）、`history_rng`（`699`）、`math.approx[40]/cos[181]/hypot[11][11]`、`profession_skills`、`raws`（`642-682`）。
- `worldgen_parms`（`df.region.xml:45-160`）：`title/seed/history_seed/name_seed/creature_seed/has_*_seed`、`dim_x/dim_y`、`embark_points`、`peak_number_min/partial_ocean_edge_min/complete_ocean_edge_min/volcano_min`、`region_counts[3]`、`river_mins[2]`、`subregion_max`、`cavern_layer_count/cavern_layer_openness_min/max/cavern_layer_passage_density_min/max/cavern_layer_water_min/max`、`cave_min_size/cave_max_size/mountain_cave_min/non_mountain_cave_min`、`levels_above_ground/levels_above_layer_1..5/levels_at_bottom`、`mythical_site_num/total_civ_number/site_cap`、`end_year/beast_end_year/beast_end_year_percent/total_civ_population`、`megabeast_cap/semimegabeast_cap/titan_number/demon_number/night_troll_number/bogeyman_number/nightmare_number/vampire_number/werebeast_number/secret_number/regional_interaction_number/disturbance_interaction_number/evil_cloud_number/evil_rain_number`、`titan_attack_trigger[3]/werebeast_attack_trigger[3]`、`mineral_scarcity`、`good_sq_counts_*/evil_sq_counts_*`、`elevation_frequency[6]/rain_frequency[6]/drainage_frequency[6]/savagery_frequency[6]/temperature_frequency[6]/volcanism_frequency[6]`、`ranges[4]`、`ps: worldgen_parms_ps*`。
- `world_generatorst`（`df.region.xml:863-900+`）：`state`（11 阶段枚举）、`num_rejects`、`skip_reject`、`reject_type`、`rejection_reason`、`new_dimx/new_dimy`、`lake_x/geoindex/max_geo_index`、`geo_layers[100]/placement_freq[100]/placement_parent[100]`、`have_logged_parameters`、`finalized_civ_mats/finalized_art/finalized_uniforms/finalized_sites`、`rampage_num`、`entities/sites`、`cursor_x/cursor_y`、`riverstart/rivers_total/rivers_cur`、`last_param_set/last_seed/last_history_seed/last_name_seed/last_creature_seed`、`prehistory_initialized/.../finished_prehistory`、`mythical_site/caves/orig_cave`。
- `block_square_event` 体系：基类虚方法 `getType/write_file/read_file/isEmpty/checkTemperature`（`df.block.xml:38-50`）；子类 `mineralst`（`inorganic_mat`, `tile_bitmask`, `flags`，`53-77`）、`frozen_liquidst`（`tiles[16][16]`，`79-84`）、`grassst`、`material_spatterst`、`item_spatterst`、`spoorst`（`165-217`）、`world_constructionst`（`construction_id`, `tile_bitmask`，`219-222`）、`designation_priorityst`（`priority[16][16]`，`224-226`）。
- `map_block_column`（`df.block.xml:387+`）：列级数据（植物等），`world->map.map_block_columns` + `column_index` 索引（`df.world.xml:629-635` 附近）。
- `unit_syndrome` 起始时间：`year * 403200 + year_time`（`EventManager.cpp:1000-1008`）。

## B. 关键常量与参数表

| 常量/参数 | 值 | 语义与来源 |
|---|---|---|
| 区块尺寸 | 16×16（每块单层），`&15`/`>>4` 换算 | `Maps.h:126-150,370-395`；`df.block.xml:256-330` |
| 1 天 tick 数 | 1200 | `World.cpp:150-156`；`LuaTools.cpp:2010-2020` |
| 1 月 tick 数 | 33600（28 天） | `LuaTools.cpp:2010-2017`；`World.cpp:150` |
| 1 年 tick 数 | 403200（12 月） | `EventManager.cpp:72`、`timestream.cpp:135`、`Units.cpp:1451`、`LuaTools.cpp:2020` |
| 冒险模式时间倍率 | `cur_year_tick_advmode += timeskip * 144` | `timestream.cpp:750` |
| 寻路代价系数 | 直行 256×cost、对角 362×cost | `df.block.xml:276-281` |
| 地图边缘距离步长 | 每 10 格 +1（边缘=1，隧道=0） | `df.block.xml:294-299` |
| `distance_lookup` | 53×53 预计算取整距离 | `df.world.xml`（`map.distance_lookup`） |
| 预计算三角函数 | `approx[40]`（10×cos/sin）、`cos[181]`（100×cos/度）、`hypot[11][11]` | `df.world.xml`（`math` 复合体） |
| 温度基准 | 10000 Urists = 0°C | `df.region.xml:292` |
| 邪恶/野蛮度分档 | 0–32 / 33–65 / 66–100 | `df.region.xml:293-297` |
| 降雨/植被/排水/火山/盐度 | 0–100 | `df.region.xml` `region_map_entry` |
| 降雪 | 0–5000 | `df.region.xml` `snowfall` |
| 高程分档 | 0–99 海洋；100–149 其他；150+ 山脉 | `df.region.xml:288-290` |
| 工作申请堆容量 | 2000（`node[2000]`） | `df.job.xml:1792-1796` |
| 工作坊最大任务数 | 10 | `Job.h:79-80` |
| 工作冷却默认 | `setJobCooldown(..., cooldown = 100)` | `Job.h:56` |
| 设计任务默认优先级 | 4000 | `MapCache.cpp:315-321` |
| 生物群系层上限 | `MAX_LAYERS = 16` | `MapCache.h:58` |
| 情绪超时 | 50000 → 0 发疯 | `df.unit.xml:2780` |
| 感染致流血阈值 | ≥300 | `df.unit.xml:2826-2829` |
| 性能环形历史长度 | `RECENT_TICKS_HISTORY_SIZE = 1000` | `Core.h:118` |
| 条件锁尝试时长 | `try_lock_for(100ms)` | `Core.h:493-505` |
| RPC 最大消息 | `64*1048576` 字节（64MB） | `RemoteClient.h:56` |
| RPC 默认端口 | `RemoteClient::GetDefaultPort()`（文档：5000；`DFHACK_PORT` 覆盖） | `docs/dev/Remote.rst:27-36`、`Core.cpp:1416`、`RemoteServer.cpp:495-496` |
| 建筑事件默认频率 | `freq = 100` ticks | `EventManager.cpp:322-323` |
| `timestream` 周期 | `CYCLE_TICKS = 1`；推荐插件周期示例 1217（约一天，质数） | `timestream.cpp:81`、`persistent_per_save_example.cpp:68-78` |
| `timestream` 触发表 | 10:{0}；50:{25,35,45}；100:{99} | `timestream.cpp:103-116` |
| `timestream` 覆盖槽 | `NUM_COVERAGE_TICKS = 50` | `timestream.cpp:128` |
| `timestream` 赤字上限 | 100.0 | `timestream.cpp:743` |
| Lua 中断钩子 | `lua_sethook(L, interrupt_hook, LUA_MASKCOUNT, 16384)` | `LuaTools.cpp:509`（文档 `performance-plan.rst:102` 写 256，过期） |
| overlay 拦截优先级 | 100 | `overlay.cpp:118-120` |
| dfhooks 优先级 | `dfhooks_priority = 100` | `Hooks.cpp:19` |
| 世界实体 ID | `WORLD_ENTITY_ID = -30000` | `Persistence.h:170` |
| 伪 DF ID 起点 | -101，递减 | `Persistence.cpp:57` |
| 脚本 alias 深度上限 | 10 | `dfhack.lua:1101-1105` |
| Lua 超时换算 | days×1200、months×33600、years×403200 | `LuaTools.cpp:2010-2020` |
| `timeout` 模式 | frames、ticks、days、months、years | `LuaTools.cpp:1976-1978` |
| 每 tick 最大模拟帧预算 | `fps*3`（`inc` 钳制） | `docs/dev/g_src-notes.rst:186-190` |
| 每帧最多 gframe | 3 | `g_src-notes.rst:196-205` |
| 历史事件集合分类数 | 18 | `df.history.xml` `event_collections.other[18]` |
| `unit_action` 数据成员 | 29 个联合体分支 | `df.unit.xml:1172-1204` |
| `worldgen_parms.geo_layers` 上限 | 100 | `df.region.xml:884-887` |

## C. 核心算法伪代码 / 公式

### C.1 协作式核心锁协议（依据 `Core.h:361-520`、`Core.cpp:1662-1664`、`docs/dev/CoreSuspender.rst`）

```
// 模拟线程（长期持有锁）
InitSimulationThread():
    lock(CoreSuspendMutex)            // 线程局部持有直到关闭

Update():
    if !started: InitSimulationThread()
    unpaused_ms += registerTick(start_ms)
    doUpdate()                        // 状态迁移 + onUpdate
    CoreWakeup.wait(lock_held, pred = (toolCount == 0))
    // wait 在谓词为真时直接返回；否则临时释放锁并睡眠

// 任意外部线程
class CoreSuspender:
    ctor():
        toolCount.fetch_add(+1)       // 先登记意图
        lock(CoreSuspendMutex)        // 等模拟线程在下一次 wait 让出
        prev = ownerThread.exchange(self)
    dtor():
        ownerThread.store(prev)
        if prev == none: Lua::Core::Reset()   // 最外层释放清空共享 Lua 栈
        unlock(CoreSuspendMutex)
        if toolCount.fetch_add(-1) == 1: CoreWakeup.notify_one()

class ConditionalCoreSuspender:
    try_lock_for(100ms); 失败则 toolCount 回退并返回 false
```

### C.2 事件管理器调度与工作完成判定（依据 `EventManager.cpp:427-460,557-780`）

```
manageEvents(out):
    if !gameLoaded or !world: return
    tick = world.frame_counter
    for a in 0..EVENT_MAX-1:
        if handlers[a].empty(): continue
        freq = (a == TICK) ? 1 : min(h.freq for h in handlers[a])
        if tick - eventLastTick[a] < freq: continue
        eventManager[a](out)
        eventLastTick[a] = tick

manageTickEvent(out):
    while tickQueue not empty and tickQueue.begin().key <= tick:
        (when, h) = tickQueue.pop_begin()
        run_handler(TICK, h, tick)
        remove h from handlers[TICK]

manageJobCompletedEvent(out):
    nowJobs = []
    for job in world.jobs.list:
        if job.id in seenJobs:
            s = seenJobs[job.id]
            if s.flags.whole != job.flags.whole
               or s.items.size != job.items.size
               or s.general_refs.size != job.general_refs.size:
                seenJobs[job.id] = clone(job)
        else if job.completion_timer != -1 or job.flags.working:
            seenJobs[job.id] = clone(job)
        if job.completion_timer == -1 and job.flags.working:
            // 记录工人 unit_action_type::Job 的 timer 以支持动作驱动任务
            actionDrivenJobs[job.id] = {workerId, actionTimer}
        nowJobs.append({job.id, job.completion_timer, job.flags})

    merge prevJobs (sorted by id) and nowJobs:
        if prevJob.id absent in nowJobs:
            completed = (prevJob.completion_timer == 0)
                     or (actionDrivenJobs[prevJob.id].actionTimer in [0, tick - eventLastTick[JOB_COMPLETED]]
                         and prevJob.flags.working and !suspend and !item_lost)
            if completed and !prevJob.flags.repeat and prevJob.id in seenJobs:
                emit JOB_COMPLETED(seenJobs[prevJob.id])
                seenJobs.erase(prevJob.id)
        else if prevJob.repeat and prevJob.completion_timer == 0 and nowJob.completion_timer == -1:
            emit JOB_COMPLETED(seenJobs[prevJob.id])

    if seenJobs.size > 2 * nowJobs.size: rebuild seenJobs from nowJobs
    prevJobs = move(nowJobs)
```

### C.3 timestream 时间跳跃（依据 `timestream.cpp:286-340,713-757`）

```
on_each_update(out):
    record_coverage(cur_year_tick % 50)
    if cur_year_tick % 10 == 0:
        season_tick_throttled = false
        if cur_year_tick % 1000 == 0: tick_coverage = {}
        if cur_year_tick == 0: refresh_birthday_triggers()

    real_fps = max(1, perf_counters.getUnpausedFps())
    if real_fps >= target_fps: deficit = 0; return

    desired = target_fps / real_fps - 1 + deficit
    timeskip = max(0, clamp_timeskip(int(desired)))
    timeskip = clamp_coverage(timeskip)          // 不跳过尚未覆盖的 %50 槽位
    timeskip = clamp_by_next_trigger(timeskip)   // 不越过 TICK_TRIGGERS/birthday
    deficit = min(desired - timeskip, 100.0)

    if timeskip <= 0: return
    cur_year_tick += timeskip
    cur_year_tick_advmode += timeskip * 144
    adjust_units(timeskip); adjust_activities(timeskip)
    adjust_buildings(timeskip); adjust_items(timeskip)
```

### C.4 MapCache 区块回写（依据 `MapCache.cpp:247-346,581-810,1354-1384`）

```
Block.setTiletypeAt(pos, tt):
    pos &= 15
    dirty_tiles = true
    tiles.raw_tiles[pos] = tt; tiles.dirty_raw.set(pos)

Block.setDesignationAt(pos, des, priority=0):
    dirty_designations = true
    designated_tiles[pos.x + pos.y*16] = true
    designation[pos] = des
    if des.bits.dig or des.bits.smooth:
        block.flags.bits.designated = true
        if priority <= 0: priority = priorityAt(pos)
        if priority <= 0: priority = 4000
        setPriorityAt(pos, priority)

Block.Write():
    if dirty_designations: block.designation = designation; dirty_designations = false
    if dirty_tiles or dirty_veins:
        if tiles & dirty_tiles: WriteTiles(tiles)   // 含构造 original_tile、冰层覆盖、raw 瓦片
        if vein dirty: WriteVeins(...)              // 位图并/差，空则删事件，新材质集新建事件
        dirty_tiles = dirty_veins = false
    ... (occupancy / temperatures 同理)

MapCache.WriteAll():
    for job in world.jobs.list:
        if job.pos in changed designated tile and job_type is designation:
            Job.removeJob(job)      // 让 DF 下一 tick 重建
    for (coord, block) in blocks: block.Write()
```

### C.5 增量哈希同步（RFR，依据 `remotefortressreader.cpp:651-700`）

```
hash_block(pos):
    block = Maps.getBlock(pos)
    h = block ? fletcher16(block.tiletype, 16*16*sizeof(tiletype)) : 0
    changed = (hashes[pos] != h)
    hashes[pos] = h
    return changed

// designations: fletcher16(block.designation) 同理
// buildings: 遍历 16×16 occupancy.bits.building 与 buildingHashes[pos] 对比
// spatter: 对 SortBlockEvents 得到的 material/item spatter 结构体哈希异或
// item: fletcher16((uint8_t*)item, sizeof(df::item))
ResetMapHashes(): 清空 hashes/waterHashes/buildingHashes/spatterHashes/itemHashes/engravingHashes
```

## D. 端到端调用链

### D.1 控制台命令修改地图并回写到 DF 下一帧（带锚点）

1. **输入**：玩家在 DFHack 控制台输入命令（如 `reveal`、`autodump`、`tiletypes` 等），IO 线程 `fIOthread` 的 `con.lineedit("[DFHack]# ", command, main_history)` 返回字符串（`library/Core.cpp:985-997`）。
2. **命令分发**：`core->runCommand(con, command)`（`Core.cpp:355-369`）→ 分词后 `Core::runCommand(con, first, parts)`（`Core.cpp:715-867`）：先匹配内建命令（`Core.cpp:737-800`）→ 别名 `RunAlias`（`806`）→ `plug_mgr->InvokeCommand(con, first, parts)`（`810`）；若 `CR_NOT_IMPLEMENTED` 则 `findScript(first + ".lua")` 执行 Lua 脚本（`821-831`）。
3. **插件命令执行**：`PluginManager::InvokeCommand` 查 `command_map`（`library/PluginManager.cpp:1100-1104`）→ `Plugin::invoke`（`533-578`）在默认 `CoreSuspender` 内调用命令函数（异常被 try/catch 捕获为 `CR_FAILURE`）。
4. **地图修改**：以 `MapCache` 为例（`tiletypes`、`liquids` 等脚本/插件使用），命令或 Lua 脚本通过 `dfhack.maps.*`/`df.*`/`Maps::` 把改动写入 `MapExtras::MapCache` 的区块副本（`library/modules/MapCache.cpp:247-434`）；随后 `WriteAll()` 清理失效的 designation 任务并回写所有脏块（`MapCache.cpp:1354-1384`、`782-810`）。
5. **DF 下一帧**：模拟线程 `mainloop()` 读取 `world->map.block_index` 所指区块，按新的 `tiletype/designation/block_events` 推进模拟（如寻路 `path_cost/walkable` 重建、设计任务重新生成）；`render_things()` 把结果写入 `gps` 缓冲，主线程 `display()` 呈现。
6. **观察者反应**：下一次 `Core::Update` → `doUpdate` → `onUpdate` → `EventManager::manageEvents` 通过轮询发现变化（如 `BUILDING`/`CONSTRUCTION` 或新任务事件），经 `eventful` 桥到 Lua 的 `onJobInitiated` 等回调（`plugins/eventful.cpp:80-120`）。

### D.2 单位死亡从 DF 模拟到 Lua/插件回调

1. DF `mainloop()` 内部结算战斗/伤病，将单位置为非活跃/死亡（`df.unit.xml` 的 `flags1`/`counters.death_*`，闭源逻辑）。
2. 模拟线程本轮结束调用 `hooks_update()`（`enabler.cpp:812` 经 `docs/dev/g_src-notes.rst:288-298`）→ `Hooks.cpp:88-93` → `Core::Update`（`Core.cpp:1631`）→ `doUpdate`（`1519`）→ `onUpdate`（`1675`）。
3. `EventManager::manageEvents(out)`（`Core.cpp:1680`）遍历事件类型，到 `EventType::UNIT_DEATH` 若到达 `eventLastTick + freq` 则调用 `manageUnitDeathEvent`（`EventManager.cpp:819-844`）。
4. `manageUnitDeathEvent` 遍历 `world->units.all`：`Units::isActive(unit)` 为真的加入 `livingUnits`；否则若 `Units::isDead(unit)`（`Units.cpp:231+`）且此前在 `livingUnits` 中，则收集 `unit_id` 并从 `livingUnits` 移除；对每个 `unit_id` 调用 `run_handler(EventType::UNIT_DEATH, handle, id)`（`EventManager.cpp:307-315` 附近）。
5. 监听者：C++ 侧通过 `EventManager::registerListener(EventType::UNIT_DEATH, handler)` 注册（`EventManager.h:137-143`）；Lua 侧 `eventful` 插件以 `DEFINE_LUA_EVENT_NH_1(onUnitDeath, int32_t)` 与事件表导出（`plugins/eventful.cpp:80-120`），`plugins/lua/eventful.lua` 的事件表提供 `eventType`；Mod 脚本在 `onUnitDeath` 回调中查询 `df.unit.find(id)` 执行逻辑。
6. 若 Mod 修改了世界（如生成物品/改变单位），写入发生在 `EventManager` 的 `CoreSuspender` 内（`EventManager.cpp:435`），DF 下一帧读取生效。

### D.3 保存触发与旁路持久化写入

`doUpdate` 检测手动保存/自动保存/保存界面（`Core.cpp:1552-1556`）→ `plug_mgr->doSaveData(out)`（对每个插件调 `save_site_data`/`save_world_data`，`PluginManager.cpp:1165-1181`）→ `Persistence::Internal::save(out)`（`Core.cpp:1564`）→ `Persistence.cpp:202-251` 写 `dfhack-status.dat`、`dfhack-world.dat`、`dfhack-entity-<id>.dat`、`dfhack-perf-counters.dat`。

## E. 证据锚点索引（符号 + 路径:行号）

1. `dfhooks_priority` — `library/Hooks.cpp:19`
2. `dfhooks_preinit` — `library/Hooks.cpp:43`
3. `dfhooks_init` — `library/Hooks.cpp:50`
4. `dfhooks_update` — `library/Hooks.cpp:88`
5. `dfhooks_prerender` — `library/Hooks.cpp:96`
6. `dfhooks_sdl_event` — `library/Hooks.cpp:106`
7. `dfhooks_sdl_loop` — `library/Hooks.cpp:114`
8. `Core::InitMainThread` — `library/Core.cpp:1089`
9. `Core::InitSimulationThread` — `library/Core.cpp:1265`
10. `Core::doUpdate` — `library/Core.cpp:1519`
11. `doSaveData` / `Persistence::Internal::save` 调用 — `library/Core.cpp:1563-1564`
12. `SC_MAP_LOADED` 派发 — `library/Core.cpp:1594`
13. `Core::Update` — `library/Core.cpp:1631`
14. `CoreWakeup.wait(... toolCount == 0)` — `library/Core.cpp:1663-1664`
15. `Core::onUpdate` — `library/Core.cpp:1675`
16. `Gui::clearFocusStringCache` 调用 — `library/Core.cpp:1677`
17. `EventManager::manageEvents` 调用 — `library/Core.cpp:1680`
18. `buildings_onUpdate` 每两帧 — `library/Core.cpp:1684-1685`
19. `plug_mgr->OnUpdate` — `library/Core.cpp:1689`
20. `Lua::Core::onUpdate` — `library/Core.cpp:1694`
21. `Core::handleLoadAndUnloadScripts` — `library/Core.cpp:1776`
22. `Core::onStateChange` — `library/Core.cpp:1817`
23. `Core::runCommand`（内建/别名/插件/脚本） — `library/Core.cpp:715`
24. `run_dfhack_init` — `library/Core.cpp:922`
25. `loadModScriptPaths` — `library/Core.cpp:569`
26. `CoreSuspendMutex` / `toolCount` — `library/include/Core.h:361-366`
27. `CoreSuspender` — `library/include/Core.h:475-530`
28. `Core::getLuaState` 断言 — `library/include/Core.h:242-245`
29. `PerfCounters` — `library/include/Core.h:83-131`
30. `Plugin::load` — `library/PluginManager.cpp:244`
31. ABI/版本检查 — `library/PluginManager.cpp:310-326`
32. `plugin_globals` 缺失全局检查 — `library/PluginManager.cpp:351-365`
33. `Plugin::invoke` — `library/PluginManager.cpp:533`
34. `Plugin::on_update` — `library/PluginManager.cpp:605`
35. `Plugin::index_lua` — `library/PluginManager.cpp:743`
36. `PluginManager::init` → `loadAll` — `library/PluginManager.cpp:934-936`
37. `PluginManager::OnUpdate` — `library/PluginManager.cpp:1112`
38. `EventManager::manageEvents` — `library/modules/EventManager.cpp:427`
39. `manageTickEvent` — `library/modules/EventManager.cpp:463`
40. `manageJobInitiatedEvent` — `library/modules/EventManager.cpp:492`
41. `manageJobStartedEvent` — `library/modules/EventManager.cpp:521`
42. `manageJobCompletedEvent` — `library/modules/EventManager.cpp:557`
43. `ActionDrivenJobData` 注释 — `library/modules/EventManager.cpp:228-239`
44. `manageUnitDeathEvent` — `library/modules/EventManager.cpp:819`
45. `manageItemCreationEvent` — `library/modules/EventManager.cpp:846`
46. `manageSyndromeEvent` — `library/modules/EventManager.cpp:986`
47. `manageInvasionEvent` — `library/modules/EventManager.cpp:1020`
48. `manageEquipmentEvent` — `library/modules/EventManager.cpp:1035`
49. `manageReportEvent` — `library/modules/EventManager.cpp:1165`
50. `manageUnitAttackEvent` — `library/modules/EventManager.cpp:1196`
51. `manageInteractionEvent` — `library/modules/EventManager.cpp:1487`
52. `EventManager::EventType` — `library/include/modules/EventManager.h:27-47`
53. `MapExtras::Block::Block` — `library/modules/MapCache.cpp:99`
54. `Block::setTiletypeAt` — `library/modules/MapCache.cpp:273`
55. `Block::setDesignationAt` — `library/modules/MapCache.cpp:306`
56. `Block::WriteTiles` — `library/modules/MapCache.cpp:581`
57. `Block::WriteVeins` — `library/modules/MapCache.cpp:685`
58. `Block::Write` — `library/modules/MapCache.cpp:782`
59. `MapCache::MapCache` — `library/modules/MapCache.cpp:1248`
60. `MapCache::WriteAll` — `library/modules/MapCache.cpp:1354`
61. `MapCache::propagateVerticalFlags` — `library/modules/MapCache.cpp:1415`
62. `Units::isActive` — `library/modules/Units.cpp:144`
63. `Units::getUnitsInBox` — `library/modules/Units.cpp:697`
64. `Units::getPosition` — `library/modules/Units.cpp:777`
65. `Units::teleport` — `library/modules/Units.cpp:786`
66. `Buildings::findAtTile` — `library/modules/Buildings.cpp:368`
67. `cacheBuilding` — `library/modules/Buildings.cpp:417`
68. `Buildings::updateBuildings` — `library/modules/Buildings.cpp:1479`
69. `Gui::matchFocusString` — `library/modules/Gui.cpp:925`
70. `cached_focus_strings` — `library/modules/Gui.cpp:919`
71. `Gui::getFocusStrings` — `library/modules/Gui.cpp:949`
72. `Screen::paintTile` — `library/modules/Screen.cpp:247`
73. `doSetTile_map` — `library/modules/Screen.cpp:119`
74. `GUI_HOOK_DEFINE(Screen::Hooks::set_tile, ...)` — `library/modules/Screen.cpp:241`
75. `Persistence::Internal::save` — `library/modules/Persistence.cpp:202`
76. `Persistence::Internal::load` — `library/modules/Persistence.cpp:296`
77. `next_fake_df_id = -101` — `library/modules/Persistence.cpp:57`
78. `World::getPersistentTilemask` — `library/modules/World.cpp:306`
79. `World::ReadPauseState` — `library/modules/World.cpp:59`
80. `World::ReadCurrentMonth/Day` — `library/modules/World.cpp:148-156`
81. `VMethodInterposeLinkBase::apply` — `library/VTableInterpose.cpp:418`
82. `virtual_identity::set_vmethod_ptr` — `library/VTableInterpose.cpp:219`
83. `Lua::Open` — `library/LuaTools.cpp:1836`
84. `interrupt_init` — `library/LuaTools.cpp:507-510`
85. `dfhack_timeout` — `library/LuaTools.cpp:1987`
86. `Lua::Core::onStateChange` — `library/LuaTools.cpp:2111`
87. `Lua::Core::onUpdate` — `library/LuaTools.cpp:2151`
88. `Lua::RunCoreQueryLoop` — `library/LuaTools.cpp:1241`
89. `OpenDFHackApi` — `library/LuaApi.cpp:4795`
90. `internal_getPerfCounters` — `library/LuaApi.cpp:4714`
91. `meta_struct_index` — `library/LuaTypes.cpp:558`
92. `find_field` — `library/LuaTypes.cpp:361`
93. `RPCService::finalize` — `library/RemoteServer.cpp:145`
94. `ServerMainImpl::ServerMainImpl` — `library/RemoteServer.cpp:470`
95. `RPCMessageHeader` — `library/include/RemoteClient.h:56`
96. `CoreRunLuaRequest` — `library/proto/CoreProtocol.proto:85-91`
97. `dfhack-run main` — `library/dfhack-run.cpp:60`
98. `Script:get_flags` — `library/lua/dfhack.lua:988`
99. `dfhack.run_script_with_env` — `library/lua/dfhack.lua:1078`
100. `DFHACK_PER_SAVE` — `library/lua/dfhack.lua:1228`
101. `scheduleEvery` — `library/lua/repeat-util.lua:36`
102. `get_mod_script_paths` 搜索根 — `library/lua/script-manager.lua:90-100`
103. `map_block` — `library/xml/df.block.xml:228`
104. `block_square_event` — `library/xml/df.block.xml:38`
105. `tiletype_shape` 属性表 — `library/xml/df.d_basics.xml:5855`
106. `tiletype` 枚举 — `library/xml/df.d_basics.xml:6146`
107. `map_reject_type` — `library/xml/df.d_basics.xml:3164`
108. `world` 结构 — `library/xml/df.world.xml:517`
109. `pathfinder` — `library/xml/df.world.xml:723`
110. `reindex_pathfinding` — `library/xml/df.world.xml:717`
111. `worldgen_parms` — `library/xml/df.region.xml:45`
112. `region_map_entry` — `library/xml/df.region.xml:278`
113. `world_region` — `library/xml/df.region.xml:328`
114. `world_data` — `library/xml/df.region.xml:758`
115. `world_generatorst` — `library/xml/df.region.xml:863`
116. `world_region_details` — `library/xml/df.region_midmap.xml:107`
117. `unit` — `library/xml/df.unit.xml:2606`
118. `unit_action` — `library/xml/df.unit.xml:1166`
119. `unit_handlerst` — `library/xml/df.unit.xml:3168`
120. `job` — `library/xml/df.job.xml:1726`
121. `job_postingst` — `library/xml/df.job.xml:1779`
122. `job_application_binary_heapst` — `library/xml/df.job.xml:1792`
123. `job_handler` — `library/xml/df.job.xml:1797`
124. `activity_entry` — `library/xml/df.activity.xml:944`
125. `world_history` — `library/xml/df.history.xml:233`
126. `historical_figure` — `library/xml/df.history_figure.xml:1021`
127. `histfig_entity_link` — `library/xml/df.history_figure.xml:813`
128. `StructType.pm find()` 生成 — `library/xml/StructType.pm:72-100`
129. `codegen.pl` — `library/xml/codegen.pl:1`
130. `overlay viewscreen_overlay` — `plugins/overlay.cpp:77`
131. `overlay plugin_enable` — `plugins/overlay.cpp:153`
132. `overlay plugin_onupdate` — `plugins/overlay.cpp:220`
133. `timestream TICK_TRIGGERS` — `plugins/timestream.cpp:103`
134. `timestream do_cycle` — `plugins/timestream.cpp:713`
135. `timestream plugin_onupdate` — `plugins/timestream.cpp:249`
136. `eventful DEFINE_LUA_EVENT_NH_2(...)` — `plugins/eventful.cpp:80`
137. `RFR plugin_rpcconnect` — `plugins/remotefortressreader/remotefortressreader.cpp:248`
138. `IsTiletypeChanged / fletcher16` — `plugins/remotefortressreader/remotefortressreader.cpp:651-670`
139. `RFR GetBlockList` — `plugins/remotefortressreader/remotefortressreader.cpp:1378`
140. `skeleton plugin_init` — `plugins/examples/skeleton.cpp:44`
141. `persistent_per_save_example CYCLE_TICKS` — `plugins/examples/persistent_per_save_example.cpp:68-78`
142. `CoreSuspender 文档：线程模型` — `docs/dev/CoreSuspender.rst:26-40`
143. `CoreSuspender 文档：RPC batching` — `docs/dev/CoreSuspender.rst:301-311`
144. `g_src 双线程` — `docs/dev/g_src-notes.rst:118-168`
145. `g_src dfhooks 调用点` — `docs/dev/g_src-notes.rst:260-320`
146. `performance-plan VTune 基线` — `docs/dev/performance-plan.rst:13-44`
147. `performance-plan 被否路线` — `docs/dev/performance-plan.rst:52-70`

## F. 术语 / 枚举速查

| 术语 | 含义 | 出处 |
|---|---|---|
| `dfhooks` | DF 开源侧提供的加载/每帧钩子分发机制；DFHack 导出同名函数并由链加载器按优先级调用 | `library/include/Hooks.h:29-36`、`docs/dev/g_src-notes.rst:260-320` |
| `CoreSuspender` | 外部线程获取 DF 内存与核心 Lua 独占访问的 RAII 锁 | `library/include/Core.h:475-530` |
| `state_change_event` | `SC_WORLD_LOADED=0, SC_WORLD_UNLOADED=1, SC_MAP_LOADED=2, SC_MAP_UNLOADED=3, SC_VIEWSCREEN_CHANGED=4, SC_CORE_INITIALIZED=5, SC_BEGIN_UNLOAD=6, SC_PAUSED=7, SC_UNPAUSED=8` | `library/include/CoreDefs.h:23-34` |
| `command_result` | `CR_LINK_FAILURE=-3, CR_NEEDS_CONSOLE=-2, CR_NOT_IMPLEMENTED=-1, CR_OK=0, CR_FAILURE=1, CR_WRONG_USAGE=2, CR_NOT_FOUND=3` | `library/include/CoreDefs.h:11-21` |
| `EventType` | `TICK, JOB_INITIATED, JOB_STARTED, JOB_COMPLETED, UNIT_NEW_ACTIVE, UNIT_DEATH, ITEM_CREATED, BUILDING, CONSTRUCTION, SYNDROME, INVASION, INVENTORY_CHANGE, REPORT, UNIT_ATTACK, UNLOAD, INTERACTION, EVENT_MAX` | `library/include/modules/EventManager.h:27-47` |
| `tiletype_shape` | `NONE, EMPTY, FLOOR, BOULDER, PEBBLES, WALL, FORTIFICATION, STAIR_UP, STAIR_DOWN, STAIR_UPDOWN, RAMP, RAMP_TOP, BROOK_BED, BROOK_TOP, TREE_SHAPE, SAPLING, SHRUB, ENDLESS_PIT, BRANCH, TRUNK_BRANCH, TWIG`（RFR 枚举展示；XML 中另有属性 `basic_shape/passable_low/walkable/...`） | `plugins/remotefortressreader/proto/RemoteFortressReader.proto:50-73`、`library/xml/df.d_basics.xml:5855-5910` |
| `tiletype_special` | `NO_SPECIAL, NORMAL, RIVER_SOURCE, WATERFALL, SMOOTH, FURROWED, WET, DEAD, WORN_1, WORN_2, WORN_3, TRACK, SMOOTH_DEAD` 等 | `RemoteFortressReader.proto:75-89` |
| `block_flags` | `designated, update_temperature, update_liquid, update_liquid_twice, repath_on_freeze, repath_on_melt, has_aquifer, check_aquifer, may_have_item_spatter, may_have_material_spatter, has_magma_close, has_magma_far, has_magma_low, has_river_high/medium/low` | `library/xml/df.block.xml:2-21` |
| `job_flags` | 含 `repeat`、`suspend`、`working`、`item_lost` 等 | `library/xml/df.job.xml:1462-1475` |
| `units_other_id` | `ANY_RIDER`、`ANY_BABY` | `library/xml/df.unit.xml:3160-3166` |
| `map_reject_type` | 世界生成验收失败类别（NO_PEAK、NO_MED_ALT、…、SWAMP_REGION_1、RIVER、TOO_MANY_SUBS、MED_ALT_ERO 等） | `library/xml/df.d_basics.xml:3164-3205` |
| `BiomeOffset` | `eNorthWest, eNorth, eNorthEast, eWest, eHere, eEast, eSouthWest, eSouth, eSouthEast`（9 个） | `library/include/modules/Maps.h:~104-115` |
| `Pen` | 屏幕绘制单元（`ch/fg/bg/bold/tile/tile_mode/tile_fg/tile_bg/...`） | `library/include/modules/Screen.h:71-124` |
| `focus 字符串` | 视屏层级路径（如 `dwarfmode/Info/JOBS`），由每屏 handler 生成并用前缀匹配 | `library/modules/Gui.cpp:153-170,919-1000` |
| `posting` | 工作招工槽位（永久条目），`job_postingst` | `library/xml/df.job.xml:1779-1787` |
| `HF` | Historical Figure，历史人物；世界历史与微观单位经 `nemesis`/身份/链接关联 | `df.history_figure.xml:1021` |
| `site` | 世界地点（`world_site`），`world_data.sites`/`region_map_entry.sites` | `df.region.xml`、`df.site.xml:306` |
| `activity` | 社会活动（训练/冲突/交谈/研究等）容器与事件 | `df.activity.xml:944-952` |
| `spatter` | 材质/物品泼溅（血、泥、呕吐物等）块级事件 | `df.block.xml`、`MapCache.cpp:485-580` |
| `syndrome` | 病症/交互效果（带起始年与季节 tick） | `df.unit.xml:3030`、`EventManager.cpp:986-1019` |
| `burrow` | 限定活动区域（按瓦片位掩码） | `df.block.xml:199-226`、`df.burrow.xml:7` |
| `designation` | 玩家设计指令位域（挖掘/平滑/砍伐/隐藏/光照等） | `df.block.xml:262-266` |
| `occupancy` | 建筑/单位/物品占位位域 | `df.block.xml:267-271` |
| `levelmap/walkable` | 区块级可达性缓存（A/B 同值互通） | `df.block.xml:288-293` |
| `overlay` | 在原 DF 视屏上叠加 Lua 控件的框架 | `plugins/overlay.cpp`、`plugins/lua/overlay.lua` |
| `RFR` | RemoteFortressReader 插件，为 Armok Vision 提供远程可视化 RPC | `docs/plugins/RemoteFortressReader.rst`、`plugins/remotefortressreader/` |
| `Sidecar / 旁路持久化` | DFHack 写的 `save/current/dfhack-*.dat` JSON 文件 | `library/modules/Persistence.cpp:188-254` |
| `fake_df_id` | 分配负数 ID（-101 起）用于在位图中借用 DF 对象 ID 空间 | `Persistence.cpp:57`、`World.cpp:306-336` |
| `tile_bitmask` | 16×16 位图（256 位），用于矿脉/建筑/世界构造等遮罩 | `df.block.xml`、`MapCache.cpp:685-764` |
| `TICK_TRIGGERS` | timestream 维护的 `cur_year_tick` 余数触发表 | `plugins/timestream.cpp:103-116` |

## G. 未验证项与待核验清单

1. **闭源算法**：DF 世界生成的噪声/侵蚀/水文公式，`worldgen_parms` 各阈值到最终地形的具体映射；工作申请堆的 `value` 计算公式；单位 AI 的目标选择逻辑；均不在仓库内，只能推断。
2. **运行时行为**：未编译/运行 DFHack；`VTableInterpose` 在具体 DF 版本上的实际虚表索引与 `apply()` 成功率、`CoreSuspender` 的真实延迟、`EventManager` 各启发式的实际误报率均未实测。
3. **生成的代码**：`library/include/df/*.h`、`df/static.inc` 由 `codegen.pl` 生成且不在仓库；`find()`/`binsearch_index()` 的具体生成代码只读了 `StructType.pm` 模板段，未对照生成结果；`df::allocate<T>()` 的行为基于调用点推断。
4. **空子模块**：`depends/dfhooks`（链加载器实现与优先级/错误处理）、`plugins/stonesense`（渲染与通信）、`depends/clsocket`、`depends/lua`（定制 Lua 5.3 补丁）未读；相关描述依据 `docs/dev/g_src-notes.rst` 与 `docs/plugins/stonesense.rst`。
5. **文档过期点**：`docs/dev/performance-plan.rst:101-102` 的 `LUA_MASKCOUNT, 256` 与 `library/LuaTools.cpp:509` 的 `16384` 不一致；`docs/dev/g_src-notes.rst` 基于 DF 53.16 Linux Classic，可能与当前 XML 存在版本差；`CoreSuspender.rst:355-360` 自承 Lua API 文档中 suspend 建议已过时。
6. **疑似缺陷未复现**：`EventManager.cpp:1306` 的 `if (reportStr.find("severed part"))` 大概率恒真（`npos` 非零），`MapCache.cpp:329` `return false` 作 int32；`Maps.cpp:690` 临时 assert；均只做静态判断，未在运行环境验证影响范围。
7. **数据一致性假设**：`units.all`/`items.all`/`status.reports` 按 ID 有序这一前提来自 `binsearch_in_vector` 与 `binsearch_index` 的使用；XML 未显式声明排序不变量；外部插入的顺序要求未验证。
8. **持久化稳定性**：`fake_df_id` 负 ID 在 DF 保存/加载往返后的保留情况、`dfhack-*.dat` 与 DF 存档目录同步（`current` 目录命名）在手动备份/迁移时的行为未实测；`Persistence` 无 schema 版本。
9. **安全面**：RFR 各 `SF_ALLOW_REMOTE` 方法的输入校验、`dfhack.internal.patchMemory/patchBytes` 等底层接口的滥用面、Lua 沙箱绕过路径未做系统审计。
10. **性能数字**：`performance-plan.rst` 的 21%/11% 为单次 VTune 采样结论（2026-01，特定硬件/存档），不能外推到其他环境；`overlay` 主导每 tick 预算为“believed but not proven”（原文）。
11. **世界事件文本解析**：`EventManager` 对 `INTERACTION_*`/`COMBAT_STRIKE_DETAILS` 的解析依赖玩家语言/文本模板，非英文或未来文本改动下的行为未验证。
12. **未读文件**：约 90 个 C++ 插件实现、442 个 Lua 脚本中的绝大多数、`library/modules/` 的 Items/Materials/Textures/Military/Translation 等实现、`docs/dev/Lua API.rst` 全文（仅读关键段）；这些部分的结论仅用于概览或归类，未作为核心论断依据。
