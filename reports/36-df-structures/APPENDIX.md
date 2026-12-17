# 36-df-structures 附录：数据结构、常量、公式、调用链与证据索引（APPENDIX）

> 说明：本附录中所有 `路径:行号` 均相对 `repos/36-df-structures`，已对照源码逐条核对。标 `[推断]` 的是从字段/注释/结构关系推出的行为假设（仓库不含游戏实现代码）；标 `[归纳]` 的是跨结构总结；其余为源码/文档直接陈述。

---

## A. 核心数据结构字段表

### A.1 `map_block`（`df.block.xml:228-326`，地块 16×16×1 层）

| 字段 | 类型/元语言 | 大小/布局（x86-64 下由 C++ 编译器决定） | 容器选型 | 语义 |
|---|---|---|---|---|
| `flags` | `bitfield block_flags`（`uint32_t`） | 4 B | 内联位域 | `designated/update_temperature/update_liquid/update_liquid_twice/repath_on_freeze/repath_on_melt/has_aquifer/check_aquifer/may_have_item_spatter/may_have_material_spatter/has_magma_close/has_magma_far/mas_magma_low/has_river_high/medium/low`（`df.block.xml:2-24`） |
| `block_events` | `stl-vector pointer-type='block_square_event'` | `std::vector<*>`（24 B 典型） | 堆多态对象指针向量 | 矿物/冻结液体/溅射/草/足迹/挖掘优先级/世界建筑等事件层（`df.block.xml:38-211`） |
| `block_burrows` | `df-linked-list type-name='block_burrow_link'` | 节点 `{item*, prev*, next*}` | 侵入式双向链表 | 区域覆盖；每节点持 `burrow_id` + 16×16 `tile_bitmask`（`df.block.xml:213-226`） |
| `local_feature` / `global_feature` / `global_feature_sq` | `int32_t` ×3（`local_feature init-value='-1'`） | 12 B | 内联 | 洞穴/地下特征索引（`local_feature` 注释“index into world_data.region_map”，`df.block.xml:235-237`） |
| `layer_depth` | `int16_t` | 2 B | 内联 | 与 `unit.animal.population.depth` 比较，用于死灵找地图边缘逃离（`df.block.xml:239-241`） |
| `dsgn_check_cooldown` | `int32_t` | 4 B | 内联 | 挖掘指派检查冷却（`df.block.xml:243`） |
| `default_liquid` | `bitfield tile_designation` | 4 B | 内联 | 边缘/默认液体类型（`df.block.xml:244`） |
| `items` | `stl-vector int32_t ref-target='item'` | `std::vector<i32>` | 全局 item id 向量 | 地面物品（`df.block.xml:246`） |
| `flows` / `flow_pool` | `stl-vector pointer-type='flow_info'` + `compound flow_reuse_pool` | 向量 + 内联池 | 指针向量 + 内联对象池 | 流体实例与复用池（注释 `flow_pool actually inline`，`df.block.xml:247-249`、`df.flow.xml:42-45`） |
| `map_pos` / `region_pos` | `coord`（3×i32）/ `coord2d`（2×i16） | 12 B / 4 B | 内联 | 块起点坐标（`df.block.xml:251-252`） |
| `pool_id` | `size_t init-value='-1'` | 8 B | 内联 | 对象池句柄（`df.block.xml:254`） |
| `tiletype` | `static-array [16][16]` of `enum uint16_t tiletype` | 256×2=512 B | 固定二维数组 | 瓦片类型，初值 `OpenSpace`（`df.block.xml:256-260`） |
| `designation` | `static-array [16][16]` of `bitfield uint32_t tile_designation` | 1024 B | 固定二维数组 | 位域（见 A.2） |
| `occupancy` | `static-array [16][16]` of `bitfield uint32_t tile_occupancy` | 1024 B | 固定二维数组 | 位域（见 A.2） |
| `fog_of_war` | `static-array [16][16]` of `uint8_t` | 256 B | 固定数组 | 冒险模式记忆/迷雾（`df.block.xml:272-274`） |
| `path_cost` | `static-array [16][16]` of `int32_t` | 1024 B | 固定数组 | 洪泛寻路代价（直 256×cost，斜 362×cost；`df.block.xml:276-281`） |
| `path_tag` | `static-array [16][16]` of `uint16_t` | 512 B | 固定数组 | 洪泛代次标记（回绕归零；`df.block.xml:282-287`） |
| `walkable` | `static-array [16][16]` of `int32_t` | 1024 B | 固定数组 | 连通域/通行方向标记（`df.block.xml:288-293`） |
| `map_edge_distance` | `static-array [16][16]` of `int16_t` | 512 B | 固定数组 | 到可行走边缘近似距离（`df.block.xml:294-299`） |
| `temperature_1` / `temperature_2` | `static-array [16][16]` of `uint16_t` ×2 | 各 512 B | 固定数组 | 当前温度 / 常温（`df.block.xml:301-310`） |
| `lighting` | `static-array [16][16]` of `uint16_t` | 512 B | 固定数组 | 光照（`df.block.xml:312-316`） |
| `liquid_flow` | `static-array [16][16]` of `bitfield uint16_t tile_liquid_flow` | 512 B | 固定数组 | 液体流动（`df.block.xml:317-321`、`df.d_basics.xml:11090-11095`） |
| `region_offset` | `static-array [9]` of `int8_t` | 9 B | 固定小数组 | 区域偏移（`df.block.xml:323-325`） |

### A.2 `tile_designation` / `tile_occupancy` / `tile_liquid_flow` 位域

- `tile_designation`（`uint32_t`，`df.d_basics.xml:10998-11024`）：`flow_size:3, pile:1, dig:3, smooth:2, hidden:1, geolayer_index:4, light:1, subterranean:1, outside:1, biome:4, liquid_type:1, water_table:1, rained:1, traffic:2, flow_forbid:1, liquid_static:1, feature_local:1, feature_global:1, water_stagnant:1, water_salt:1`（合计 32 位，按声明顺序自低位起 `[归纳]`，由 `Bitfield.pm:34-59` 决定）。
- `tile_occupancy`（`uint32_t`，`df.d_basics.xml:11048-11077`）：`building:3(tile_building_occ), unit:1, unit_grounded:1, item:1, edge_flow_in:1, moss:1, arrow_color:4(DEBRIS), arrow_variant:1, unhide_trigger:1, monster_lair:1, no_grow:1, forced_subterranean_constructions:1, subterranean_light_column:1, carve_track_north:1, carve_track_south:1, carve_track_east:1, carve_track_west:1, spoor:1, eerie_light:1, dig_marked:1, dig_auto:1, heavy_aquifer:1, temp_value:1, vehicle:1`（合计 3+……=32 位）。
- `tile_liquid_flow`（`uint16_t`，`df.d_basics.xml:11090-11095`）：`temp_flow_timer:3, temp_dir:3(tile_liquid_temp_flow_dir), perm_flow_dir:4(tile_liquid_flow_dir), sink_dist:6`。
- 枚举：`tile_liquid`（Water/Magma）、`tile_traffic`（Normal/Low/High/Restricted）、`tile_building_occ`（None/Planned/Passable/Obstacle/Well/Floored/Impassable/Dynamic，`df.d_basics.xml:11036-11046,11079-11088`）；`tile_dig_designation`（No/Default/UpDownStair/Channel/Ramp/DownStair/UpStair，`df.d_basics.xml:11026-11034`）。

### A.3 `unit` 核心字段分组（`df.unit.xml:2606-3153`）

| 分组 | 关键字段（类型） | 说明/锚点 |
|---|---|---|
| 头部/身份 | `name: language_name`；`custom_profession: stl-string`；`profession/profession2: enum int16 profession`；`race: int32 ref=creature_raw`；`caste: int16 ref=caste_raw aux=$$.race`；`sex: enum pronoun_type`；`id: int32` | `df.unit.xml:2608-2621,2652-2655` |
| 位置/路径 | `pos: coord`；`idle_area: coord`；`idle_area_threshold`(init 3)；`idle_area_type`；`follow_distance`；`path{dest: coord, goal: enum unit_path_goal, path: coord_path}` | `df.unit.xml:2623-2643` |
| 状态位 | `flags1..4: bitfield unit_flags1..4`（各 u32） | `df.unit.xml:2645-2648,1319-1481` |
| 所属/ID | `civ_id ref=historical_entity`；`population_id ref=entity_population`；`breed_id ref=breed`；`cultural_identity`；`invasion_id/section/role/plan...`；`hist_figure_id/hist_figure_id2 ref=historical_figure` | `df.unit.xml:2663-2673,3001-3003` |
| 关系 | `relationship_ids[9] index-enum=unit_relationship_type`；`specific_refs/general_refs: stl-vector<ptr>`；`military: squad_infost`；`uniform`；`occupations`；`burrows/inactive_burrows` | `df.unit.xml:2679-2683,2731,3119-3124` |
| 活动/工作 | `individual_drills/social_activities/conversations/activities/ignored_activities: stl-vector<int32 ref=activity_entry>`；`job{current_job: job*, mood_skill, mood_timeout, target..., vision_x/y/z/angle, ...}`；`status.labors[unit_labor]`；`status.recent_job_area/recent_jobs` | `df.unit.xml:2685-2689,2759-2787,2976,2995-2998` |
| 情绪/年龄 | `mood: mood_type`；`moodstage`；`pregnancy_*`；`ghost_info*`；`birth_year/birth_time/curse_year/curse_time/birth_*_bias/old_year/old_time` | `df.unit.xml:2706-2726` |
| 持有物 | `inventory: stl-vector<unit_inventory_item*>`；`owned_items/traded_items/corpse_parts: stl-vector<int32 ref=item>`；`on_item_id`；`used_items` | `df.unit.xml:2750-2757,3049` |
| 身体/健康 | `body.components.{body_part_status, numbered_masks, nonsolid_remaining, layer_status, layer_wound_area, layer_cut/dent/effect_fraction}`；`body.wounds`、`wound_next_id`、`systemic_wound_id`、`body_plan*`、`physical_attrs[physical_attribute_type]`、`size_info`、`blood_max/blood_count`、`infection_level`、`spatters`；`health*: unit_health_info` | `df.unit.xml:2789-2841,3047` |
| 外观 | `appearance.{body_modifiers, bp_modifiers, size_modifier, tissue_style, tissue_style_civ_id/id/type, tissue_length, genes: unit_genes, colors}`；`adjective`；`texpos[3][2]`、`sheet_icon_texpos`、`portrait_texpos` | `df.unit.xml:2843-2871,3126-3131` |
| 动作/计数器 | `actions: stl-vector<unit_action*>` + `next_action_id`；`counters{job_counter, swap_counter, death_cause, death_id, winded, stunned, unconscious, suffocation, webbed, guts_trail, soldier_mood..., pain, nausea, dizziness}`；`counters2{paralysis, numbness, fever, exhaustion, hunger_timer, thirst_timer, sleepiness_timer, stomach_content, stomach_food, vomit_timeout, stored_fat}` | `df.unit.xml:2873-2900,2939-2954` |
| soul/需求/状态 | `status.{misc_traits, eat_history*, demand_timeout, mandate_timeout, attacker_ids, attacker_cntdn, face_direction, artifact_name, souls: stl-vector<unit_soul*>, current_soul*, demands, labors[unit_labor], wrestle_items, observed_traps, complaints, parleys, requests, coin_debts, commands, last_command_received_*, command_gait_index, adv_sleep_timer, recent_job_area, recent_jobs}`；`status2.{limbs_*, body_part_temperature, add_path_flags, liquid_type, liquid_depth, histeventcol_id}` | `df.unit.xml:2956-2999,3005-3021` |
| 症状/报告/敌人 | `syndrome_advancement`；`syndromes.{active: stl-vector<unit_syndrome*>, reinfection_type, reinfection_count}`；`reports.{log[unit_report_type], last_year, last_year_tick}`；`enemy{...数十字段：undead*, were_*, gait_index[gait_type], attack_awareness, detection_info, opinion_info*, travel_log*, caste_flags: df-flagarray, enemy_status_slot, motor_nervenet, sensory_nervenet, body_part_relsize/useable/insulation..., invorder_*}`；`healing_rate/effective_rate/tendons_heal/ligaments_heal`；`weight: massst`；`vision_cone*`；`cache: unit_cache_vars`；`pool_id`；`mtx: stl-mutex` | `df.unit.xml:3023-3139` |
| 虚方法 | `getCreatureTile/getCorpseTile/getGlowTile/getGlowTexture/create_nemesis` | `df.unit.xml:3141-3152` |

### A.4 `historical_figure` 与 profile（`df.history_figure.xml`）

| 部分 | 字段 | 锚点 |
|---|---|---|
| 本体 | `profession/race/caste/sex/orientation_flags/appeared_year/born_year/born_seconds/curse_year/curse_seconds/birth_year_bias/birth_time_bias/old_year/old_seconds/died_year/died_seconds/name/civ_id/population_id/breed_id/cultural_identity/family_head_id/flags/unit_id/nemesis_id/id/art_count` | `df.history_figure.xml:1021-1066` |
| 链接 | `entity_links: stl-vector<histfig_entity_link*>`；`site_links: stl-vector<histfig_site_link*>`；`histfig_links: stl-vector<histfig_hf_link*>` | `df.history_figure.xml:1068-1070` |
| 档案指针 | `info*: historical_figure_info`；`vague_relationships*`；`worldgen_site/worldgen_region/worldgen_layer/worldgen_genetics/worldgen_relationships` | `df.history_figure.xml:1072-1079` |
| `historical_figure_info` | `metaphysical/skills/pets/personality/masterpieces/whereabouts/kills/wounds/known_info/curse/books/reputation/relationships`（13 个指针） | `df.history_figure.xml:797-811` |
| `body_profilest` | `events: stl-vector<int32 ref=history_event>`；`status: stl-bit-vector`（缺失部位，`index-refers-to` 到 caste 身体部位）；`childbirth_year/childbirth_tick`；`flag` | `df.history_figure.xml:109-122` |
| `skill_profilest` | `skills: vector<job_skill>`；`points: vector<int32>`；`professions_held: vector<profession>`；`profession_years`；`profession`；`flags`；`account_balance`；`employment_held*` | `df.history_figure.xml:150-160` |
| `state_profilest` | `state: whereabouts_type`；`site_id/subregion_id/feature_layer_id/army_id/cz_id/cz_bld_num/abs_smm_x/abs_smm_y`；`flags`；`body_state/histfig_body_state/body_state_id/body_state_sub_id`；`year/year_tick` | `df.history_figure.xml:75-91` |
| `historical_kills` | `events: vector<history_event id>`；`killed_race/killed_caste/killed_underground_region/killed_region/killed_site/killed_undead/killed_count`（平行向量） | `df.history_figure.xml:41-57` |

### A.5 `job` 与 `job_handler`（`df.job.xml:1690-1806`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `int32_t init='-1'` | 全局 job id（`df.job.xml:1727`） |
| `list_link` | `pointer job_list_link` | 侵入式链表节点（`df.job.xml:1725,1729`） |
| `posting_index` | `int32_t init='-1'` | 指向 `world.job_postings`（`df.job.xml:1731`） |
| `job_type` / `job_subtype` | `enum int16 job_type`（259 项）/ `enum job_subtype_surgery` | `df.job.xml:1733-1734` |
| `pos` | `coord` | 工作位置 |
| `completion_timer` / `maxdur` | `int32`（init -1 / 未初始化） | 进度（`df.job.xml:1737-1738`） |
| `flags` | `bitfield job_flags` | `df.job.xml:1739` |
| `mat_type`/`mat_index`；`item_type`/`item_subtype` | `int16 ref=material aux` + `int32 int32 init -1` 等 | 材料/物品目标（`df.job.xml:1740-1744`） |
| `specflag` / `specdata` | `job_spec_flags`（union：construct/clean_patient/clean_self/place_track_vehicle/gather/drink_item/interrogation/weave_cloth/link_building/carve_track/encrust） / `job_spec_data`（union：hist_figure_id/race/improvement/dye_object_desired_post_dye_color_index） | 按 job 类型重载的 32 位参数（`df.job.xml:1690-1715,1745-1746`） |
| `material_category` | `bitfield job_material_category` | 材料类别过滤（`df.job.xml:1747`） |
| `reaction_name` / `expire_timer` / `recheck_cntdn` / `aux_id` | `stl-string` / `int32` / `int16` / `int32` | `df.job.xml:1748-1753` |
| `items` / `specific_refs` / `general_refs` | `stl-vector<job_item_ref*>` / `stl-vector<specific_ref*>` / `stl-vector<general_ref*>` | `df.job.xml:1755-1758` |
| `job_items` | `job_reqst` | 所需物品/条件（`df.job.xml:1760`） |
| `guide_path` / `cur_path_index` / `spec_loc` | `coord_path` / `int32` / `coord` | 引导路径（`df.job.xml:1762-1765`） |
| `art_spec` / `order_id` | 匿名 compound（type/id/subid）/ `int32 ref=manager_order init -1` | `df.job.xml:1767-1772` |
| `job_handler` | `list: df-linked-list`；`postings: stl-vector<job_postingst*>`（“entries never removed”）；`job_application_heap: job_application_binary_heapst{node[2000], size}` | `df.job.xml:1797-1806,1779-1795` |

### A.6 `world_data` 与 `region_headerst`（`df.region.xml`）

| 结构/字段 | 类型 | 说明/锚点 |
|---|---|---|
| `world_data.next_site_id/next_resource_pile_id/next_resource_allotment_id/next_breed_id/next_battlefield_id/next_region_weather_id` | `int32_t` | 世界级对象 ID 分配器（`df.region.xml:763-768`） |
| `world_width/world_height`；`moon_angle/moon_phase`；`flip_latitude/flip_longitude`；`incoming_temp[3]`；`front_count[3]` | `int32/int16/enum` 等 | 世界尺寸与气候（`df.region.xml:770-778`） |
| `sites/resource_piles/resource_allotments/breeds/battlefields/region_weather/object_data/landmasses/regions/underground_regions/geo_biomes/mountain_peaks/rivers` | `stl-vector<指针>` | 各类世界对象（`df.region.xml:787-800`） |
| `region_map` / `variant_flag` / `corner_variant_flag` / `feature_map_seed` | 二维指针 / `uint16_t*`(dimx×dimy) / `uint8_t*`((dimx+1)(dimy+1)) / `uint32_t*`(((dimx+15)>>4)((dimy+15)>>4)) | 世界瓦片与特征（`df.region.xml:802-807`） |
| `region_block[6]` | `static-array` 嵌套二维指针 | 区域块等级（`df.region.xml:813-817`） |
| `feature_map` | 二维指针 `feature_map_shellst*` | 16×16 瓦片 shell，按焦点流式加载（长注释，`df.region.xml:823-842`） |
| `region_headerst.last_id` | 匿名 compound 下 40+ `max_*_id`（`unit/soul/item/entity/nemesis/artifact/building/machine/hist_figure/hist_event/hist_event_collection/unit_chunk/art_image_chunk/task/squad/formation/activity/interaction_instance/written_content/identity/incident/crime/vehicle/army/army_controller/army_tracking_info/cultural_identity/agreement/poetic_form/musical_form/dance_form/scale/rhythm/occupation/belief_system/image_set/divination_set`） | 读档时 `*_next_id = last_id + 1`（`df.region.xml:485-527`） |
| `region_headerst.world_header` / `filename_noext` / `full_path` / `is_portable` / `timestamp` | `shared_world_headerst` / `stl-string` / `stl-fs-path` / `bool` / `stl-fs-filetime` | 存档头（`df.region.xml:528-532`） |

### A.7 `struct_field_info` 元数据条目（生成物形态，`Common.pm:531-569`、`StructFields.pm:512-629`）

| 列 | 例 | 来源 |
|---|---|---|
| 种类+名字 | `FLD(PRIMITIVE, id)`、`FLD(SUBSTRUCT, x)`、`FLD(POINTER, name)`、`FLD(STATIC_ARRAY, a)`、`FLD(CONTAINER, v)`、`FLD(STL_VECTOR_PTR, v)`、`GFLD(...)`、`METHOD(OBJ_METHOD, n)`、`METHOD(CLASS_METHOD, n)`、`METHOD_N(CLASS_METHOD, func, name)` | `StructFields.pm:575-627,649-663` |
| 类型标识 | `TID(int32_t)`、`&df::foo::_identity`、`identity_traits<T>::get()` | `StructFields.pm:577,596,607,612,614,626` |
| 数量/标志 | 静态数组长度 `count`；指针 `count = (is-array?1:0) | (has-bad-pointers?2:0)` | `StructFields.pm:601-612` |
| 扩展 | `&EXTRA(name)` 指向 `struct_field_info_extra{index_enum, ref_target, union_tag_field, union_tag_attr, original_name}` | `Common.pm:545-561` |
| 终止 | `{ FLD_END }` | `Common.pm:560` |

---

### A.8 `world_history` 与 `historical_entity` 关键字段表

| 结构 | 字段（类型） | 语义与锚点 |
|---|---|---|
| `world_history`（`df.history.xml:233-312`） | `events: stl-vector<history_event*>`；`events_death: stl-vector<history_event*>`；`relationship_events: stl-vector<relationship_event*>`；`relationship_event_supplements`；`figures: stl-vector<historical_figure*>` | 主事件表、死亡索引、关系事件块、历史人物总表（`df.history.xml:236-242`） |
| 同上 | `event_collections.all: stl-vector<history_event_collection*>`；`event_collections.other[18]`（按 `history_event_collection_type`） | 事件集合总表 + 按类型分桶（`df.history.xml:244-249`） |
| 同上 | `eras: stl-vector<history_era*>`；`discovered_art_image_id/subid`；`total_art/total_powers/total_megabeasts/total_semimeabeasts`；`secret_heid` | 纪元、艺术发现索引、总量统计（`df.history.xml:251-261`） |
| 同上 | `knowledge_scholar_flags_0..13`（14 个位域）；`intrigues: stl-vector<intrigue*>` | 各知识领域“首发”标志、阴谋支持事件（`df.history.xml:263-278`） |
| 同上 | `live_megabeasts/live_semimegabeasts/hf_allbeasts/hf_beast_actors/hf_civ_actors/hf_plotters/hf_teachers[goal_type]/hf_artists/hf_poets/hf_bards/hf_dancers/hf_scholars/hf_heros/hf_underbelly/hf_religious/hf_merchant/new_hf_merchant/hf_custodial_prisoner/hf_personal_prisoner`；`deleted_hfid`；`active_event_collections`；`active_mission` | 角色索引向量（检索加速）与活跃任务；`hf_*` 向量均 `pointer-type='historical_figure'`（`df.history.xml:280-311`） |
| `historical_entity`（`df.entity.xml:1406-1605+`） | `type: enum int16 historical_entity_type`；`id`；`entity_raw*`；`source_hfid`；`save_file_id/next_member_idx`；`name`；`race`；`flags: bitfield entity_flag`；`guild_professions`；`entity_links/site_links`；`histfig_ids/populations/nemesis_ids` | 实体头与成员/地点链接（`df.entity.xml:1409-1440`） |
| `resources`（`not a compound`） | 装备类型索引向量（`digger_type/weapon_type/training_weapon_type/armor_type/ammo_type/helm_type/gloves_type/shoes_type/pants_type/shield_type/trapcomp_type/toy_type/instrument_type/siegeammo_type/tool_type`，均 `ref-target=itemdef_*`）；`reaction_idx`；`metal/organic/refuse/misc_mat` 各 `material_vec_ref`；`metals/stones/gems`（`ref-target='inorganic_raw'`）；`fish_races/fish_castes`、`egg_races/egg_castes`、`tree_fruit_plants/growths`、`shrub_fruit_plants/growths`（`aux-value` 平行向量）；`wood_products`；`animals`（pet/wagon/pack/mount/minion/exotic 的 race+caste 平行向量）；`meat_fish_recipes/other_recipes`；`soldier_mats[3]`；`ethic[ethic_type]`；`values[64]`；`scholar_flag`；`permitted_skill[job_skill]`；艺术图像缓存（`art_image_types/ids/subids/char/foreground_color_curses/background_color_curses/bright/foreground_color/background_color`） | 文明资源、材料选择、可养动物、价值观/伦理/技能许可、艺术缓存（`df.entity.xml:1441-1587`） |
| `relations` | `known_sites`；`deities/worship/belief_systems`；`constructions: stl-vector<transport_linkst*>`；`diplomacy: diplomacy_datast`；`search_for_site_timer`；`death_trap_x/y` | 已知地点、信仰、运输、外交（`df.entity.xml:1592-1605`） |

### A.9 其他关键小结构

| 结构 | 字段 | 锚点 |
|---|---|---|
| `entity_population` | `name`；`races: vector<int16 ref=creature_raw>`；`counts: vector<int32>`；`population_cap: vector<int32 init=-1>`；`gene_pool: vector<gene_poolst*>`；`subregion_id/layer_id/id/flags/civ_id` | `df.region.xml:449-466` |
| `region_headerst` | `name`；`display_name`；`permission[region_permission_type]`；`last_id{40+ max_*_id}`；`world_header: shared_world_headerst`；`filename_noext`；`full_path`；`is_portable`；`timestamp` | `df.region.xml:485-533` |
| `activity_event` | `event_id`；`activity_id ref=activity_entry`；`find-instance` 代码助手；`parent_event_id`；`flags(activity_event_flag)`；`item: vector<activity_event_itemst*>`；`building: vector<activity_event_buildingst*>`；虚方法 `getType/write_file/read_file/isEmpty/get_building_id/set_building_id/getParticipantInfo/dismiss/move/removeParticipant/follow_order/checkDrillInvalid/decUniformLock/getSquadEventType/setDemoSkill/setSkillDemoTimers/adjustOrganizeCounter/getOrganizer/getBuilding/isSparring/getUniformType/getName` | `df.activity.xml:101-183` |
| `manager_order_condition_item` | `compare_type(logic_condition_type)`；`compare_val`；`item_type/item_subtype/mat_type/mat_index`；`flags1..5`；`reaction_class`；`has_material_reaction_product`；`metal_ore`；`min_dimension`；`contains: vector<int32>`；`reaction_id`；`has_tool_use`；`dye_color` | `df.workquota.xml:12-32` |
| `world_generatorst` | `state`（内联枚举：None/Initializing/PreparingElevation/SettingTemperature/RunningRivers/FormingLakesAndMinerals/GrowingVegetation/VerifyingTerrain/ImportingWildlife/RecountingLegends/Finalizing/Done）；`num_rejects`；`skip_reject/reject_type[map_reject_type]`；`new_dimx/new_dimy`；`lake_x`；`geoindex/max_geo_index`；`geo_layers[100]`；`placement_freq[100]`；`placement_parent[100]`；`finalized_civ_mats/art/uniforms/sites`；`entities/sites`；`cursor_x/y`；`riverstart/rivers_total/rivers_cur`；`last_param_set/last_seed/last_history_seed/last_name_seed/last_creature_seed`；`prehistory_*` 布尔；`mythical_site/caves/orig_cave`；`civ_count/civs_left_to_place` | `df.region.xml:864-939` |
| `flow_info` | `type: enum int16 flow_type`；`mat_type ref=material aux`；`mat_index init -1`；`density`；`pos`；`dest`；`expanding(canspread) init 1`；`flags(DEAD/FAST/CREEPING)`；`guide_id ref=flow_guide` | `df.flow.xml:26-36` |
| `army_nemesisst` | `nemesis_id init -1`；`hunger_timer/thirst_timer/sleepiness_timer/stored_fat/blood_thirst`；`flags(sleeps/eats/drinks/is_sleeping/on_watch/bloodsucker/do_needs)`；`abs_x/abs_y/abs_z init -1000000`；`tracking_rating/sneak_rating/smell_trigger(init 100)/low_light_vision/odor_level`；`can_sense_by_class: vector<stl-string*>`；`needs_build_up`；`mount_nemid`；`travel_rate`；`section_master_acid/section_index` | `df.army.xml:30-52` |
| `unit_health_info` | `unit_id ref=unit`；`flags(unit_health_flags)`；`body_part_flags: vector<unit_bp_health_flags>`；`try_for_cast_cntdn/immobilize_cntdn/dressing_cntdn/suture_cntdn/crutch_cntdn/get_out_of_traction_diagnosis_timer`；`op_history: vector<unit_patient_profile_completed_jobst*>`；`syndrome_diagnosis: vector<unit_patient_profile_syndrome_diagnosisst*>` | `df.unit.xml:2242-2262` |
| `unit_patient_profile_completed_jobst` | `job_type`；`info`（标记联合：`crutch`/`bed_id`/`bandage`/`surgery`，`union-tag-attr='tag_op_history'`，注释“not actually a union, just five integers”）；`year`；`year_time`；`doctor_id ref=unit` | `df.unit.xml:2168-2202` |

---

## B. 关键常量参数表

| 名称/含义 | 值 | 依据锚点 |
|---|---|---|
| 地块水平尺寸 | 16×16 | `df.block.xml:256-325` |
| 列高程表 | 16×16 `int16_t`，初值 100 | `df.block.xml:408-410` |
| 洞穴列链表网格 | 16×16 | `df.block.xml:396-400` |
| 区域块等级数 | 6 | `df.region.xml:813-817` |
| 地质层数 | 100 | `df.region.xml:887-889` |
| 中观地图邻域 | 17×17（中心 1 格 + 周围 16 世界瓦片） | `df.region_midmap.xml:107-119` |
| 中观种子网格 | 16×16 `uint32_t` | `df.region_midmap.xml:121-123` |
| 中观旅行方向表 | 48×48 `uint8_t` | `df.region_midmap.xml:245` |
| 世界距离表 | `distance_lookup[53][53]` `int16_t` | `df.world.xml:598-601` |
| 预计算三角 | `approx[40]`（1/40 圆 cos/sin×10）；`cos[181]`（100×cos 度）；`hypot[11][11]`（×100） | `df.world.xml:613-622` |
| 寻路开放堆容量 | 80,000 | `df.world.xml:183-194` |
| 工作申请堆容量 | 2,000 | `df.job.xml:1792-1795` |
| 单位上下文块 | 200 | `df.unit.xml:3155-3158` |
| 单位分块 | 100/块 | `df.unit_chunk.xml:9-12` |
| 单位切换存档阈值 | 100 entries | `df.entity.xml:1416-1417` |
| 每块事件层平面表 | 16×16（多个 `block_square_event_*`） | `df.block.xml:75-126,171-196,207-211` |
| `tile_bitmask` | 16×`uint16_t`（16×16 位） | `df.dfhack.xml:14-21` |
| 记忆环容量 | 短期 8 + 长期 8 | `df.personality.xml:1462-1466` |
| 需求 focus 满足值 / 未满足阈值 | 400 / -999 | `df.personality.xml:1411,1484` |
| 属性默认值/上限 | 1000 / 2000 | `df.creaturebody.xml:2-15` |
| 无压力时长上限 | 806,400 | `df.personality.xml:1504-1505` |
| 一个时间段基数 | 100,800 | `df.event.xml:32` |
| 年历日程槽位 | 336（deaths/pregnancies/births/grown_up/marriage_1/marriage_2 各 336） | `df.world.xml:455-474` |
| 关系事件批大小 | 1024（5 个平行数组） | `df.history.xml:166-174` |
| 历史人物艺术档案同级上限 | 100 | `df.history_figure.xml:100-102` |
| 实体价值观数组 | 64 | `df.entity.xml:1570` |
| 历史集合类型分桶 | 18 | `df.history.xml:246-248`、`df.history_collection.xml:2-22` |
| 天气/降水 | `weather[5][5]`；`cur_rain[1280]`；`cur_snow[256]` | `df.game_v.xml:40-54` |
| 火焰温度 | 内 10508→10708；外 10000→10708 | `df.event.xml:152-159` |
| 海浪可见时长 | 初值 120，随机递减 | `df.event.xml:182` |
| 路径代价系数 | 直 256、斜 362（≈256×1.414） | `df.block.xml:276-281` |
| 温度重算阈值 | 10000（freeze/melt 重算寻路） | `df.block.xml:8-11` |
| 天气步长 | 每 10 ticks 移动/衰减 1 | `df.region_weather.xml:29-31` |
| 演出/竞赛 occasion 观察范围 | occasion 0–11/0–13/0–14/0–14；schedule 0–9/0–10 | `df.history_collection.xml:256-286` |
| 阴谋 roll 观测范围 | -16..315；-141..351；-100..125；-10..12 | `df.history.xml:64-77` |
| 宗教结构批次 | 20 | `df.site.xml:282-285` |
| 流体引导线长 | 15 坐标 | `df.flow.xml:72,87` |
| mod token 映射表 | 23 | `df.world.xml:356-363` |
| 符号表数量 | 10（1 占位 + 4 win + 4 linux + 1 darwin） | `symbols.xml:4,122,126,1240,2354,3491,3495,4624,5751,6893` |
| `global-address` / `vtable-address` 条数 | 1149 / 5605 | `symbols.xml` grep 计数 |

---

### A.10 跨结构引用方式对照表

| 引用方式 | 元语言写法/示例 | 解析方式 | 优点 | 代价/风险 | 锚点 |
|---|---|---|---|---|---|
| 全局 ID 软引用 | `int32_t name='civ_id' ref-target='historical_entity'` | 目标类型的 `instance-vector`+`key-field` 二分查找或 `find-instance` 助手 | 可序列化、8 字节以内（常为 4 B）、跨存档稳定 | 需知道目标类型；id 是全局还是局部依赖约定；-1 表示无效 | `df.unit.xml:2663`、`SYNTAX.rst:267-289` |
| 复合键 ID 引用 | `int16_t name='caste' ref-target='caste_raw' aux-value='$$.race'` | `find-instance` 接收 `(value, aux-value)` | 解决 `(race,caste)` 这类二级索引 | `aux-value` 表达式与字段布局耦合；工具必须理解 `$`/`$$` 语义 | `df.unit.xml:2652`、`df.history_figure.xml:1026` |
| 指针 | `pointer type-name='historical_figure_info' name='info'` | 直接内存解引用 | O(1)、可表达多态/可选子对象 | 8 字节；需同类内存模型；失效指针危险（`has-bad-pointers` 标记） | `df.history_figure.xml:1072`、`SYNTAX.rst:464-476` |
| 指针向量 | `stl-vector pointer-type='unit' name='all'` | `std::vector<T*>` 下标/迭代 | 遍历快、对象地址稳定 | 每元素 8 B 指针 + 堆分配；反序列化需修复指针 | `df.unit.xml:3169`、`df.item.xml:2503` |
| ID 向量 | `stl-vector type-name='int32_t' ref-target='item' name='items'` | 遍历后逐 id 查 | 紧凑（4 B/项）、易序列化、无悬空指针 | 每次访问需查找（可用 cached_index 缓解） | `df.block.xml:246`、`df.unit.xml:2754` |
| 语义超链接（不占布局） | `refers-to='$$._global.map.map_blocks[$]'`、`index-refers-to='...'` | 外部工具/Lua 按表达式解析 | 不改内存布局即可表达派生关系 | 不参与模拟逻辑；表达式复杂时难维护 | `df.world.xml:677`、`df.unit.xml:2792`、`SYNTAX.rst:990-1033` |
| 通用/特定引用对象 | `stl-vector<general_ref*>` / `stl-vector<specific_ref*>` | 虚方法/标记联合解引用 | 任意对象互指 + 反查，不污染源对象字段 | 堆对象 + 虚表，遍历慢；一致性手工维护 | `df.reference.xml:63-229` |
| 侵入式链表 | `df-linked-list type-name='job_list_link'` + `pointer job_list_link name='list_link'` | 三指针 `item/prev/next` | O(1) 插入删除、无额外容器节点 | 指针多（24 B/节点）；遍历缓存差 | `df.job.xml:1725-1729`、`lower-1.xslt:60-73` |
| 按枚举分桶向量 | `df-other-vectors-type type-name='units_other' index-enum='units_other_id' item-type='unit'` | 生成 `DfOtherVectors`，每种枚举一个 `stl-vector` | 分类查询 O(1) 桶选择 | 枚举增项需重生成；桶间对象不互斥 | `df.unit.xml:3160-3166`、`StructType.pm:261-265` |

### A.11 典型规模与字段数（来自实际 grep/wc）

| 项 | 数值 | 依据 |
|---|---|---|
| `df.*.xml` 文件数/行数 | 129 个 / 65,398 行 | `ls df.*.xml \| wc -l`、`wc -l` |
| `struct-type` / `class-type` / `enum-type` / `bitfield-type` | 1,139 / 960 / 672 / 551 | `grep '^    <struct-type'` 等 |
| `global-object` / `df-linked-list-type` / `df-other-vectors-type` | 182 / 4 / 3 | 同上 |
| `enum-item` / `flag-bit` / `enum-attr` / `vmethod` / `cmethod` / `code-helper` | 14,435 / 2,671 / 94 / 855 / 17 / 83 | `grep` 计数 |
| `original-name=` / `since=` 出现次数 | 17,784 / 787 | `grep` 计数 |
| `ref-target` / `aux-value` / `index-refers-to` / `refers-to` / `instance-vector` / `key-field` | 2,553 / 249 / 163 / 131 / 94 / 77 | `grep` 计数 |
| 容器字段：`stl-vector`/`static-array`/`compound`/`pointer`/`enum`/`bitfield`/`stl-string` | 3,427 / 1,569 / 1,230 / 1,198 / 901 / 646 / 574 | `grep -o "<tag[ >]"` |
| `symbols.xml` | 6,906 行；10 个 `symbol-table`；1,149 `global-address`；5,605 `vtable-address` | `wc -l`、`grep -c` |
| `unit` 结构体行数 | 约 548 行（2606–3153） | `df.unit.xml:2606-3153` |
| `building.xml` / `unit.xml` / `item.xml` / `history_event.xml` 大小 | 178 KB / 197 KB / 147 KB / 121 KB | `ls -l` |
| 最大单文件 | `df.d_basics.xml` 672 KB、`df.d_interface.xml` 376 KB、`symbols.xml` 549 KB | `find -printf '%s'` |

---

## C. 算法、伪代码与公式

### C.1 位域生成公式（`Bitfield.pm:34-81`）

对 `flag-bit` 序列按声明顺序累加位偏移 `idx`（初值 0），每个位项宽 `size = count || 1`：

```
idx_i    = Σ_{j<i} size_j
shift_i  = idx_i                         // enum Shift
mask_i   = ((1 << size_i) - 1) << idx_i  // enum Mask : base_type
bit_item_info[]: 首项 {name_i, size_i}，其余 size_i-1 项 {NULL, -1}, {NULL, -2}, ...
whole: base_type                        // union 的整型视图，可整字读写
```
依据：`Bitfield.pm:58-78`（`push @idlist, [ $name, $idx, sprintf('0x%xU',((1<<$size)-1)<<$idx), ',' ]; $idx += $size;`，随后生成 `enum Shift { shift_x = idx }`、`enum Mask : $base { mask_x = ... }`）与 `Bitfield.pm:102-119`（`bitfield_item_info bits[bit_count]`，`bit_count = sizeof(base_type)*8`）。DF 本体用 `bits` 结构访问，DFHack 可用 `whole & mask`/`>> shift` 访问。

### C.2 寻路代价与洪泛标记（`df.block.xml:276-299`）

```
// 每格静态代价（由地形/液体/建筑等推导，DF 内部）
cost_diag = 362 * base_cost      // ≈ 256 * sqrt(2)
cost_straight = 256 * base_cost

// 洪泛距离场（DF 内部，结构字段体现）
flood(block, tick_gen):
    for each cell c in 16x16:
        if walkable[c] == 0: continue
        path_tag[c] = tick_gen         // 代次标记，等于 path_distance 的代
    // 相邻同非零 walkable 值 => 可互达；map_edge_distance: 边缘 1，向内每 10 格 +1，挖通隧道为 0
```
依据：`df.block.xml:276-293` 注释（“flood; 256*cost for straight, 362*cost for diagonal”“same nonzero at A and B = walkable from A to B”“inc per run; reset to 0 on wraparound”）与 `df.block.xml:294-299`（“1 at walkable map edge; then +1 per 10 tiles it seems; 0 in dug tunnels”）。`[推断]` DF 用同一 `walkable` 值表示“方向/连通标签”，用 `path_tag` 递增代次避免每轮清零整块。

### C.3 ID 分配、查找与缓存（`StructType.pm:43-102`、`df.game_v.xml:284-324`、`df.region.xml:485-527`）

```
// 分配（DF 侧 [归纳]）
new_id(kind):  id = global_<kind>_next_id++;  return id

// 生成代码（StructType.pm:87-97）
T* T::find(key_type id_):
    vec = get_vector_ptr()                    // &world.units.all 等
    if (!vec) return NULL
    if (key-field): return binsearch_in_vector(*vec, id_)   // 按 &T::keyfield 二分
    else: return (size_t(id_) < vec->size()) ? (*vec)[id_] : NULL

int T::binsearch_index(vec, key, exact):
    return ::binsearch_index(vec, &T::keyfield, key, exact)

// 引用方（general_ref_unit / item）
lookup(ref):
    if ref.cached_index >= 0 && vec[ref.cached_index]->id == ref.id: return vec[cached_index]
    idx = binsearch_index(vec, ref.id)
    ref.cached_index = idx
    return idx >= 0 ? vec[idx] : NULL
```
依据：`StructType.pm:59-69,78-97`；`df.reference.xml:368-372,422-426`（`cached_index` 注释“lookup optimization, tries before binary search”）；`df.region.xml:489-527`（`last_id` 重设 `next_id = max+1`）。`[推断]` 缓存命中判断的具体条件在 DFHack 侧实现，此处按注释语义还原。

### C.4 需求/情绪/记忆更新（按字段语义归纳 `[归纳]`，锚点见右）

```
// 每 tick/每步（DF 内部实际公式不在仓库）
for need in unit.personality.needs:                  // df.personality.xml:1408-1413,1510
    need.focus_level -= need.need_level              // below 0 时按 need_level 加速下降
    if need_satisfied(need): need.focus_level = 400  // 注释 "goes to 400"
    if need.focus_level < -999: flag has_unmet_needs = true   // df.personality.xml:1484

for mood in unit.personality.emotions:               // df.personality.xml:1326-1337
    mood.strength *= decay(strength, next_overcome_timer, flags)
    if expired: remove

// 思想事件 -> 情绪（thought 表来自 unit_thought_type 282 项，emotion 参数来自 emotion_type）
emit_thought(u, thought_type, subthought, severity):
    emo = emotion_table[thought_type]                // [推断] 映射规则在 DF
    add_mood(u, emo.type, strength = severity * emo.divider, thought_type, subthought, severity)
    remember(u, mood)                                // 写入短期环（8）；重要则进长期（8）/核心（vector）
    if flags.mood_succeeded: mood_copy = mood; ...
```
依据：`df.personality.xml:1326-1337,1372-1413,1438-1466,1482-1526`；`df.d_basics.xml:685-729`（`emotion_type` 的 `color/divider` 属性，如 `AGITATION divider=4`、`ACCEPTANCE divider=-8`）。`[推断]` `divider` 正负/大小与情绪正负强度相关，具体公式不在仓库。

### C.5 年历日程与时间轮（`df.world.xml:455-474`）

```
// [推断：336 = 12月 × 28天]
schedule[6 kinds][336] = vector<nemesis_id>
// 推进：
advance_day(day_of_year, year):
    for kind in {deaths, pregnancies, births, grown_up, marriage_1, marriage_2}:
        for nemid in schedule[kind][day_of_year]:
            trigger(kind, nemid)
    day_of_year = (day_of_year + 1) % 336
```
依据：`df.world.xml:455-474`（`static-array count='336'` 的 `stl-vector<int32_t ref-target='nemesis_record'>`，字段名 `scheduled_nemid_death/conception/birth/growing_up/marriage_1/marriage_2`）与 `df.world.xml:719`（`frame_counter` 注释“increases by 1 every time . is pressed”）。具体由哪个函数在何时推进不在仓库。

### C.6 代码生成流水线（`codegen.pl` 主流程伪代码）

```
for fn in sorted(glob("df.*.xml")):
    doc = XML::LibXML.parse(fn)
    doc = lower-1.xslt(doc)          // 统一 ld:field / ld:global-type，展开 DF 专用容器
    doc = lower-2.xslt(doc)          // 折叠 ld:item，校验字段层级
    for t in doc./ld:data-definition/ld:global-type: add_type_to_hash(t)     // 重名 die
    for g in doc./ld:data-definition/ld:global-object: add_global_to_hash(g)
for t in sorted(%types): preprocess_struct_type(t)   // 记录 class 字段反向引用
for t in sorted(%types):
    with_header_file(render_{enum,bitfield,struct}_type(t)) -> outputs/<t>.h
with_header_file:
    emit "void InitGlobals(); extern DEPT *global_name;"
    generate_field_table("global", globals) -> static.fields.inc
    emit "namespace global { T* name = NULL; void InitGlobals(){ INIT_GLOBAL_FUNCTION_ITEM(...) } }"
write headers/static*.inc only if changed; delete stale generated files; write codegen.out.xml
```
依据：`codegen.pl:43-163,166-253`、`StructFields.pm:667-793`、`Common.pm:298-350,531-569`。

---

### C.7 枚举属性表生成（`Enum.pm:101-152,225-317`）

```
// 声明：<enum-attr name='a' type-name='T' default-value='d' use-key-name='?' is-list='?'/>
attr_names[] = ['key'] + declared attrs          // key 为内置字符串属性（aidx{'key'}=-1）
for attr: avals[i] = type? ((T)d or (T)0) : (d? "d" : NULL)
for each enum-item:
    evals = copy(avals)
    if use-key-name: evals[i] = item.name
    apply item-attr overrides（列表属性追加到 list[idx]）
    if is-list: emit static const T _list_items_N[] = { ... }; evals[idx] = {count, ptr}
attr_table[count+1] = { item0_row, ..., item_last_row, default_row }
attrs(value) = is_valid(value) ? attr_table[value - first_item_value] : attr_table[count]
// key_table[i] = item.name（无名为 NULL）
```
依据：`Enum.pm:103-152`（属性解析、默认值、列表属性）、`Enum.pm:242-292`（行装配与越界回退）、`Enum.pm:193-201`（`key_table`）。`aids` 还有 `is_valid(value)` 为 `value >= first_item_value && value <= last_item_value`（`Enum.pm:163-167`），越界读默认行避免崩溃。

### C.8 生产订单条件评估（`df.workquota.xml:2-48,64-101`）

```
evaluate(order):
    ok = true
    for c in order.item_conditions:              // manager_order_condition_item
        val = count_available(c.item_type, c.item_subtype, c.mat_type, c.mat_index,
                              c.flags1..5, c.reaction_class, c.metal_ore, c.contains, ...)
        ok &= compare(c.compare_type, val, c.compare_val)
    for oc in order.order_conditions:            // manager_order_condition_order
        target = orders[oc.order_id]
        cond_ok = (oc.condition == Activated) ? target.flags.active
                                               : (target.amount_left == 0)   // [推断] Completed 判定
        oc.flags.satisfied = cond_ok
        ok &= cond_ok
    return ok
// logic_condition_type: AtLeast(>=), AtMost(<=), GreaterThan(>), LessThan(<), Exactly(==), Not(!=)
```
依据：`df.workquota.xml:2-10`（比较类型枚举）、`df.workquota.xml:12-32`（物品条件字段）、`df.workquota.xml:34-48`（订单条件 `Activated/Completed` 与 `satisfied` 标志）、`df.workquota.xml:64-101`（`manager_order` 的 `amount_left/amount_total/frequency/workshop_id/max_workshops/item_conditions/order_conditions`）。`Completed` 的具体判据（`amount_left==0` 或 `amount_total`）不在仓库，标 `[推断]`。

### C.9 属性/技能成长与衰变（`df.creaturebody.xml:2-15`、`df.unit.xml:1557-1569`）

```
// unit_attribute: 8 个 int32，默认 value=1000, max=2000
on_use(attr):
    attr.improve_counter += 1
    if attr.improve_counter >= PHYS_ATT_RATES[improve]:   // 常量表在 DF 内，不在仓库
        attr.improve_counter = 0; attr.value = min(attr.value+1, attr.max_value)
tick_unused(attr):
    if attr.soft_demotion == 0:
        attr.unused_counter += 1
        if attr.unused_counter >= PHYS_ATT_RATES[unused]:
            attr.unused_counter = 0; attr.rust_counter += 1
            if attr.rust_counter >= PHYS_ATT_RATES[rust]:
                attr.demotion_counter += 1 ... -> value--, soft_demotion++
    // 注释：effective = value - soft_demotion（df.creaturebody.xml:3）
// unit_skill: {id, rating, experience, unused_counter, rusty, rust_counter, demotion_counter, natural_skill_lvl}
// natural_skill_lvl：caste 自然技能下限，低于该值不再因生锈下降（注释 df.unit.xml:1568）
```
依据：`df.creaturebody.xml:2-15` 的字段注释（“counts to PHYS_ATT_RATES improve cost; then value++”“soft_demotion 0-100; when not 0 blocks improve_counter”“counts to PHYS_ATT_RATES demotion; then value--; soft_demotion++”）与 `df.unit.xml:1557-1569`。`PHYS_ATT_RATES` 数值不在仓库，标 `[推断]` 其存在。

### C.10 位域解码（自研伪代码建议）

```
decode_tile(block, x, y):
    d = block.designation[y][x]   // u32
    flow_size   = bits(d, 0, 3)
    pile        = bit(d, 3)
    dig         = bits(d, 4, 3)   // enum tile_dig_designation
    smooth      = bits(d, 7, 2)
    hidden      = bit(d, 9)
    geolayer    = bits(d, 10, 4)
    light       = bit(d, 14); subterranean = bit(d, 15); outside = bit(d, 16)
    biome       = bits(d, 17, 4)
    liquid_type = bit(d, 21)      // 0 water / 1 magma
    water_table = bit(d, 22); rained = bit(d, 23)
    traffic     = bits(d, 24, 2)
    flow_forbid = bit(d, 26); liquid_static = bit(d, 27)
    feature_local = bit(d, 28); feature_global = bit(d, 29)
    water_stagnant = bit(d, 30); water_salt = bit(d, 31)
```
位偏移由 `Bitfield.pm:34-63` 的声明顺序累加规则得出；具体语义见 `df.d_basics.xml:10998-11024` 每个 `flag-bit` 的 `name`/`count`/`original-name`。

---

## D. 端到端调用链

### D.1 工具链端到端（XML 定义 → 运行时按 ID 查找）

1. `df.unit.xml:2606-2607`：`<class-type type-name='unit' key-field='id' instance-vector='$global.world.units.all'>`。
2. `codegen.pl:43-54`：读 `df.*.xml`，应用 `lower-1.xslt`（`lower-1.xslt:51-58` 类型统一）与 `lower-2.xslt`（`lower-2.xslt:56-79` 容器 `ld:item` 折叠）。
3. `Common.pm:96-108`：`add_type_to_hash` 登记类型并查重；`StructType.pm:194-209` 预处理反向引用。
4. `codegen.pl:87-105` → `StructType.pm:211-347`：渲染 `unit`；`StructType.pm:43-102` 生成 `find(id)`/`get_vector()`；`StructFields.pm:667-793` 生成字段、构造与 `_identity`；`StructFields.pm:512-664` + `Common.pm:531-569` 生成 `unit_fields[]`。
5. `codegen.pl:200-253`：写出 `unit.h`、`static*.inc`、`codegen.out.xml`。
6. 运行时：`symbols.xml:126-145` 提供 `global-address name='world' value='0x1423f3970'`（win64 STEAM 表）；`codegen.pl:142-162` 生成的 `InitGlobals()` 填 `df::global::world`；调用 `unit::find(id)` 即 `binsearch_in_vector(world->units.all, id)`（`StructType.pm:91-93`）返回 `unit*`，直接读 `unit->id` 等字段。

### D.2 模拟事件端到端（战斗伤害 → 健康/情绪/历史 → 表现 → 存档）`[归纳]`

1. **输入/动作**：`unit.actions`（`stl-vector<unit_action*>` + `next_action_id`，`df.unit.xml:2873-2874`）中 `unit_action_data_attack`（`df.unit.xml:949`）等动作执行。
2. **伤害落账**：`unit.body.components.layer_cut_fraction/layer_dent_fraction/layer_effect_fraction`（0–10000 / 0–1000000000，`df.unit.xml:2806-2811`）与 `unit.body.wounds`（`unit_wound`，`df.unit.xml:2089-2112`）生成 `unit_wound_layerst`（`contact_area/strain/bleeding/pain/nausea/dizziness/paralysis/numbness/swelling/impaired/cur_penetration_perc`，`df.unit.xml:1972-2026`）。
3. **部位状态与医疗**：`body_part_status` 位域（`on_fire/missing/organ_loss/bone_loss/skin_damage/...`，`df.unit.xml:1853-1882`）写入 `unit.body.components.body_part_status`（`df.unit.xml:2791-2792`）；`unit_flags3.compute_health` 触发 `unit.health`（`unit_health_info`，`df.unit.xml:1413,3047`）；`unit_health_info.body_part_flags` 生成 `rq_diagnosis/rq_immobilize/rq_dressing/rq_surgery/...`（`df.unit.xml:2211-2227,2246`）；总体 `counters.pain/nausea/dizziness`（`df.unit.xml:2897-2899`）。
4. **情绪/人格**：写入 `personality_moodst{type: emotion_type, strength, relative_strength, thought: unit_thought_type, subthought, severity, flags, next_overcome_timer, year, year_tick}`（`df.personality.xml:1326-1337`）到 `unit_personality.emotions`（`df.personality.xml:1490`）；`unit_flags3.injury_thought`（`df.unit.xml:1452`）防重复触发；`stress/time_without_distress` 更新（`df.personality.xml:1503-1505`）；记忆写 `personality_memory_handlerst.shortterm/longterm[8]` 或 `core_memories`（`df.personality.xml:1462-1466`）；需求 `focus_level` 汇总 `current_focus/undistracted_focus` 与 `has_unmet_needs`（`df.personality.xml:1411,1484,1522-1523`）。
5. **历史记录**：若为历史人物，创建 `history_event_hist_figure_woundedst`（`df.history_event.xml:597` 起，flag 见 `df.history_event.xml:593`）→ 加入 `world.history.events`（`df.history.xml:236`）；`history_event.categorize` 维护 `events_death`（`df.history_event.xml:277-278`）；`add_to_classes` 写双方 `historical_entity.diplomacy`（`df.history_event.xml:289`）；`historical_figure.info->wounds`/`kills` 记录（`df.history_figure.xml:109-122,41-57`）。
6. **表现**：`unit.vmethod getCreatureTile/getCorpseTile/getGlowTile/getGlowTexture`（`df.unit.xml:3142-3145`）决定符号；`map_block.tiletype/occupancy`（`df.block.xml:256-270`）与 `wound_curse_info.display_tile/display_f/.../flash_*`（`df.unit.xml:2052-2061`）参与显示；`unit.enemy.undead`（`df.unit.xml:3055`）等特殊动画。
7. **存档**：`world.save_version`（`df.world.xml:735`）；`history_event.write_file(filecompressorst*)/read_file(filecompressorst*, int32_t loadversion)`（`df.history_event.xml:284-288`）、`building.write_file/read_file`（`df.building.xml:490-494`）、`general_ref.write_file/read_file`（`df.reference.xml:164-168`）、`activity_event.write_file/read_file`（`df.activity.xml:119-123`）、`world_construction`（`df.world_construction.xml:70-74`）、`flow_guide`（`df.flow.xml:61-65`）；`event_handlerst.temp_save_*`（`df.event.xml:234-244`）用于站点读写；读档后 `region_headerst.last_id` 重设 `*_next_id = max+1`（`df.region.xml:489-527`）。

### D.3 物品创建/并行向量端到端（`created_item_*` → 新物品）

`df.game_v.xml:226-246` 定义五个平行全局向量：`created_item_type`（`item_type`）、`created_item_subtype`（`int16_t`，`refers-to='(item-subtype-target $global.created_item_type[$$._key] $)'`）、`created_item_mattype`（`int16_t ref-target='material' aux-value='$global.created_item_matindex[$._key]'`）、`created_item_matindex`（`int16_t`）、`created_item_count`（`int32_t`）。`[归纳]` 新物品生成时先把类型/子类型/材料/数量写入这些“暂存队列”，随后由物品创建流程消费并实例化 `item`（`df.item.xml:459-489`）并加入 `world.items.all`（`df.item.xml:460`）与所在 `map_block.items`（`df.block.xml:246`）或 `unit.inventory`（`df.unit.xml:2752`/`1291-1303`）。这是“跨线程/跨阶段传递创建请求”的典型无锁平行队列布局 `[推断]`。

---

## E. 证据锚点索引（符号 + 路径:行号，≥30 条）

1. `codegen.pl:27-31` — 入口参数：输入目录、输出目录、主命名空间。
2. `codegen.pl:43-50` — `bsd_glob "df.*.xml"` 与两遍 XSLT（`lower-1.xslt`、`lower-2.xslt`）。
3. `codegen.pl:109-163` — 全局对象头文件与 `InitGlobals()` 生成。
4. `codegen.pl:166-179` — `replace_file` 仅内容变化时重写。
5. `codegen.pl:248-253` — 删除上次存在本次未生成的文件。
6. `Common.pm:70-77` — `check_bad_attrs` 禁止普通字段 offset/size/alignment。
7. `Common.pm:225-270` — `register_ref` weak/strong 与 `decode_type_name_ref`。
8. `Common.pm:298-350` — `with_header_file` 前向声明弱引用类型。
9. `Common.pm:531-569` — `generate_field_table` 输出 `struct_field_info[]` 与 `FLD_END`。
10. `Enum.pm:77-152` — 枚举属性（`enum-attr`/`item-attr`）表生成。
11. `Enum.pm:189-317` — `key_table`、`attr_table`、`ComplexData` 与 identity。
12. `Bitfield.pm:34-81` — `whole/bits`、`Shift`/`Mask`、mask 公式。
13. `Bitfield.pm:86-119` — `bitfield_item_info bits[bit_count]`。
14. `StructFields.pm:152-248` — 容器到 `std::*`、`BitArray`、`DfArray`、`DfOtherVectors` 映射。
15. `StructFields.pm:272-385` — 字段类型分派与 `enum_field` 强制尺寸。
16. `StructFields.pm:425-497` — 构造初值（有符号引用默认 -1 等）。
17. `StructFields.pm:512-629` — 字段元数据宏与 `EXTRA`。
18. `StructFields.pm:667-793` — `emit_struct_fields`、`_identity`、26 分片。
19. `StructType.pm:43-102` — `emit_find_instance`（`binsearch_index`/`find`）。
20. `StructType.pm:104-192` — 虚表继承合并与 protected 占位。
21. `lower-1.xslt:51-58` — 类型定义统一为 `ld:global-type`。
22. `lower-1.xslt:60-139` — `df-linked-list-type` 展开与 `df-other-vectors-type` 分桶。
23. `lower-2.xslt:20-79` — 层级校验、`ld:item` 折叠/聚合。
24. `df.world.xml:517-564` — `world` 的 48+ handler 聚合。
25. `df.world.xml:572-601` — `world.map`、`map_blocks`、三维 `block_index`、`distance_lookup[53][53]`。
26. `df.world.xml:613-622` — `math.approx/cos/hypot` 预计算表。
27. `df.world.xml:455-474` — `world_yearly_schedulest[336]` 年度日程。
28. `df.world.xml:642-663` — `world.raws` 各定义 handler。
29. `df.world.xml:717` — `reindex_pathfinding`（`stale_levelmap`）注释。
30. `df.block.xml:2-24` — `block_flags` 脏位。
31. `df.block.xml:38-55` — `block_square_event` 类与虚方法。
32. `df.block.xml:228-326` — `map_block` 全字段。
33. `df.block.xml:276-299` — `path_cost/path_tag/walkable/map_edge_distance` 公式注释。
34. `df.block.xml:387-418` — `map_block_column`（`cave_columns`、`elevation`、`plants`）。
35. `df.d_basics.xml:10998-11024` — `tile_designation` 32 位布局。
36. `df.d_basics.xml:11048-11077` — `tile_occupancy` 位布局。
37. `df.d_basics.xml:11090-11095` — `tile_liquid_flow` 位布局。
38. `df.d_basics.xml:6146-6155` — `tiletype` 枚举与 6 个属性声明。
39. `df.d_basics.xml:685-729` — `emotion_type` 与 `color/divider` 属性。
40. `df.d_basics.xml:11147` — `unit_labor`（95 项、`caption/category`）。
41. `df.unit.xml:1319-1481` — `unit_flags1..4`。
42. `df.unit.xml:1557-1569` — `unit_skill`（经验/等级/锈蚀/降级/自然下限）。
43. `df.unit.xml:1853-1882` — `body_part_status` 位域。
44. `df.unit.xml:1972-2026` — `unit_wound_layerst`（contact_area/strain/penetration）。
45. `df.unit.xml:2089-2112` — `unit_wound` 与 `attacker_*`。
46. `df.unit.xml:2211-2240` — `unit_health_flags`（含高位垃圾注释）与 `unit_bp_health_flags`。
47. `df.unit.xml:2242-2262` — `unit_health_info`。
48. `df.unit.xml:2606-3153` — `unit` 类全字段与虚方法。
49. `df.unit.xml:3168-3180` — `unit_handlerst`（`all/active/other/adv_unit/temp_save/unit_context_block`）。
50. `df.unit.xml:3155-3158` — `unit_context_block[200]`。
51. `df.unit_chunk.xml:3-13` — `unit_chunk.units[100]`。
52. `df.personality.xml:119` — `unit_thought_type`（`circumstance_type`）。
53. `df.personality.xml:1326-1337` — `personality_moodst`。
54. `df.personality.xml:1374-1413` — `need_type` 与 `personality_needst`（focus 400）。
55. `df.personality.xml:1438-1466` — 情绪记忆与 `shortterm[8]/longterm[8]/core_memories`。
56. `df.personality.xml:1482-1526` — `unit_personality`（stress/needs/current_focus）。
57. `df.reference.xml:2-81` — `specific_ref_type`（`union_field`）与 `specific_ref`。
58. `df.reference.xml:83-229` — `general_ref_type` 与 `general_ref` 虚方法。
59. `df.reference.xml:368-372` — `general_ref_unit{unit_id, cached_index}`。
60. `df.reference.xml:422-426` — `general_ref_item{item_id, cached_index}`。
61. `df.job.xml:71-1459` — `job_type`（259 项）。
62. `df.job.xml:1690-1715` — `job_spec_flags` / `job_spec_data` 联合。
63. `df.job.xml:1725-1773` — `job` 结构。
64. `df.job.xml:1775-1806` — `job_postingst`、`job_applicationst`、`job_application_binary_heapst[2000]`、`job_handler`。
65. `df.history.xml:16-37` — `negotiation_resultst`（谈判 roll 与难度修正平行向量）。
66. `df.history.xml:166-174` — `relationship_event`（5×1024 平行数组）。
67. `df.history.xml:191-231` — `era_type`/`era_infost`/`history_era`。
68. `df.history.xml:233-312` — `world_history`。
69. `df.history_event.xml:2-145` — `history_event_type`（134 项）。
70. `df.history_event.xml:153-292` — `history_event` 基类与虚方法。
71. `df.history_event.xml:284-288` — `write_file/read_file(loadversion)`。
72. `df.history_event.xml:346-398` — 战争攻击/被毁/被劫掠/纳贡子类（含 enum size mismatch 注释）。
73. `df.history_figure.xml:41-57` — `historical_kills`；`df.history_figure.xml:75-91` — `state_profilest`。
74. `df.history_figure.xml:109-122` — `body_profilest`（缺失部位位向量）。
75. `df.history_figure.xml:797-811` — `historical_figure_info` 13 个 profile 指针。
76. `df.history_figure.xml:1021-1087` — `historical_figure`。
77. `df.history_collection.xml:2-22` — `history_event_collection_type`（18 类）。
78. `df.history_collection.xml:28-66` — `history_event_collection` 基类。
79. `df.history_collection.xml:90-128` — `_battlest` 平行向量。
80. `df.history_collection.xml:204-209` — `_theftst` 被盗物品平行向量。
81. `df.region.xml:449-466` — `entity_population`（4 个等长向量）。
82. `df.region.xml:485-533` — `region_headerst.last_id`（40+ max_id）与 header。
83. `df.region.xml:758-861` — `world_data`。
84. `df.region.xml:863-939` — `world_generatorst`（阶段、种子、史前）。
85. `df.region_midmap.xml:107-123` — `world_region_details` 17×17 biome/elevation/seed。
86. `df.region_midmap.xml:125-193` — 边缘生物群系归属数组与长注释。
87. `df.region_midmap.xml:237-278` — features[16][16]、`region_midmap_datast`、`midmap_place`（stl-map，不存档）。
88. `df.region_weather.xml:14-33` — `region_weather`（每 10 ticks）。
89. `df.flow.xml:26-45` — `flow_info` 与 `flow_reuse_pool`。
90. `df.flow.xml:52-93` — `flow_guide` 子类与 handler。
91. `df.event.xml:152-159` — `fire` 温度常量。
92. `df.event.xml:215-245` — `event_handlerst` 与 `temp_save_*`。
93. `df.army.xml:30-52` — `army_nemesisst` 抽象成员。
94. `df.army.xml:54-96` — `army`（两段路径、感知）。
95. `df.entity.xml:1406-1605` — `historical_entity`（resources/values[64]/relations）。
96. `df.site.xml:208-229` — `site_construction_blueprintst` 16×16 蓝图。
97. `df.site.xml:306-410` — `world_site`。
98. `df.material.xml:765-878` — `material`。
99. `df.creature.xml:1487-1601` — `creature_raw` 与 `creature_handler`。
100. `df.activity.xml:65-99` — `activity_event_type`（26 项）。
101. `df.activity.xml:101-183` — `activity_event` 基类与虚方法。
102. `df.workquota.xml:2-48` — 条件类型与 `manager_order_condition_item/order`。
103. `df.workquota.xml:64-109` — `manager_order` 与 `workquota_handlerst`。
104. `df.world_construction.xml:60-105` — `world_construction` 与 `world_construction_datast`。
105. `df.game_v.xml:21-26` — `jobvalue[job_type]` 与 `jobvalue_setter[job_type]`。
106. `df.game_v.xml:36-64` — `cur_season/cur_year/cur_year_tick/process_dig/process_jobs`。
107. `df.game_v.xml:175` — `pause_state`。
108. `df.game_v.xml:226-246` — `created_item_*` 平行全局向量。
109. `df.game_v.xml:284-324` — 41 个全局 `*_next_id`。
110. `df.storage.xml:3-16` — `hauler_type` 与 `storage_handlerst` 开头。
111. `df.storage.xml:16-72` — `storage_handlerst` 全字段。
112. `df.wilderpop.xml:2-30` — `wilderpop_flag` 与 `local_population`。
113. `df.regionpop.xml:14-64` — `world_population` 与 `world_population_ref`。
114. `df.descriptor.xml:193-203` — `viewport_wall_flag`/`viewport_ramp_flag` TODO 占位。
115. `df.dfhack.xml:14-21` — `tile_bitmask`。
116. `df.dfhack.xml:578-582` — `coord2d` 仅参考、不被 codegen 使用。
117. `StructFields.pm:196-210` — `stl-function`/`stl-variant` 的 TODO 限制。
118. `tools/generate-type-size-comment.py:20-24` — “全为新增类型则忽略”特例。
119. `new-release.pl:68` — 调用仓库外 `make-scans.sh`。
120. `.github/workflows/build.yml:12-34` — schema 校验 + codegen + list.pl 一致性。
121. `.github/workflows/check-type-sizes.yml:28-90` — 新旧尺寸编译与比对流程。
122. `symbols.xml:122-126,145,311-313,3495,6893` — 符号表、world 地址、vtable 地址、linux/darwin 表。
123. `data-definition.xsd:17-80` — XSD 顶层元素与 TypeDef 基础类型。
124. `changelog.txt:24-60` — 版本变更条目（codegen override、std::array 等）。

---

## F. 术语与枚举速查

| 术语/枚举 | 含义 | 锚点 |
|---|---|---|
| `block_square_event_*` | 块内 16×16 事件层子类（矿物、冻结液体、材料/物品溅射、草、足迹、世界建筑、挖掘优先级） | `df.block.xml:38-211` |
| `tile_designation` / `tile_occupancy` / `tile_liquid_flow` | 瓦片 32/32/16 位状态位域 | `df.d_basics.xml:10998-11095` |
| `df-flagarray` | 按枚举索引的位数组（`BitArray<E>`） | `StructFields.pm:221-224`、`SYNTAX.rst:524-536` |
| `df-static-flagarray` | 固定字节数位数组（`StaticBitArray<N,E>`） | `StructFields.pm:225-229` |
| `df-linked-list-type` | 展开为 `{item*, prev*, next*}` 的三指针节点 | `lower-1.xslt:60-73` |
| `df-other-vectors-type` | 按枚举键展开为多个 `stl-vector` 字段（如 `units_other`） | `lower-1.xslt:75-139`、`df.unit.xml:3160-3166` |
| `instance-vector` / `key-field` | 类型的规范全局向量与主键字段，用于生成 `find()` | `SYNTAX.rst:170-176`、`StructType.pm:43-102` |
| `ref-target` / `refers-to` / `aux-value` / `index-refers-to` | 引用语义标注（ID 目标/超链接/二级键/索引映射） | `SYNTAX.rst:267-289,483-495` |
| `union-tag-field` / `union-tag-attr` | 标记联合的 tag 字段与枚举属性 | `SYNTAX.rst:311-327`、`df.reference.xml:63-81` |
| `has-bad-pointers` | 指示工具跳过扫描该指针容器（可能含无效指针） | `SYNTAX.rst:456-462`、`df.unit.xml:3177` |
| `since` / `original-name` | 字段/类型自某版本引入；DF 原符号名 | `Common.pm:467-524`、`df.world.xml:549-563` |
| `tiletype` | 697 项瓦片枚举，6 属性 | `df.d_basics.xml:6146-6155` |
| `emotion_type`（170 项，`color/divider`） | 情绪类型及参数 | `df.d_basics.xml:685-729` |
| `unit_thought_type`（282 项） | 思想/情境类型 | `df.personality.xml:119` |
| `need_type`（30 项） | 需求类型 | `df.personality.xml:1374-1406` |
| `job_type`（259 项） | 工作类型 | `df.job.xml:71-1459` |
| `unit_labor`（95 项） | 劳工类型，`unit.status.labors` 索引 | `df.d_basics.xml:11147`、`df.unit.xml:2976` |
| `profession`（136 项） | 职业；`world.profession_skills` 索引 | `df.d_basics.xml:5031`、`df.world.xml:604-611` |
| `history_event_type`（134 项） | 事件类型 | `df.history_event.xml:2-145` |
| `history_event_collection_type`（18 项） | 事件集合类型 | `df.history_collection.xml:2-22` |
| `activity_event_type`（26 项） | 活动事件类型 | `df.activity.xml:65-99` |
| `flow_type`（14 项） | 流体/雾/火/物品云 | `df.flow.xml:2-18` |
| `world_population_type`（9 项） | 世界种群类型（Animal/Vermin/…/Bush） | `df.regionpop.xml:2-12` |
| `physical_attribute_type`（6 项） / `mental_attribute_type`（13 项） | 身体/精神属性 | `df.d_basics.xml:11122-11145` |
| `era_type`（13 项） | 纪元类型 | `df.history.xml:191-206` |
| `hash_rngst` | `{splitmix64_state, s[2]}` | `df.d_basics.xml:2-6` |
| `language_name` | 语言生成的名字复合字段 | 多处（`df.unit.xml:2608` 等） |
| `coord` / `coord2d` / `coord_path` / `coord2d_path` | 3D/2D 坐标与路径 | `df.dfhack.xml:578-582` 等 |
| `massst` | 质量/重量缓存（`weight`） | `df.unit.xml:3117`、`df.item.xml:488` |
| `material_vec_ref` | 材料引用对（`mat_type/mat_index` 的向量化形式） | `df.entity.xml:1461`、`df.site.xml:243` 等 |
| `language_name` | 语言生成的名字（多词形） | `df.unit.xml:2608`、`df.history_figure.xml:1045` |
| `unit_relationship_type` | 单位关系槽类型（PetOwner/Spouse/Mother/…/NUM/…） | `df.unit.xml:1571-1620` |
| `job_spec_flags` | 按 `job_type` 重载的 32 位联合（construct/clean/gather/...） | `df.job.xml:1690-1707` |
| `job_spec_data` | 按 `job_type` 重载的 32 位数据联合 | `df.job.xml:1710-1715` |
| `entity_influence_sheetst` | 16×16 字节、每实体 1 bit 的影响力位图 | `df.region.xml:549-554` |
| `region_weather_type` | 邪恶天气类型（CreepingGas/Vapor/Dust/FallingMaterial） | `df.region_weather.xml:6-12` |
| `spoor_type` / `spoor_flag` / `spoor_flag_dir` / `spoor_flag_level` | 足迹事件类型/标志/方向/清晰度 | `df.block.xml:128-161` |
| `world_flags`（8 项） | 世界处理标志（process_columns/entity 职位相关/realized_site 等） | `df.world.xml:506-515` |
| `block_square_event_type` | 块事件类型（mineral/frozen_liquid/world_construction/material_spatter/grass/spoor/item_spatter/designation_priority） | `df.block.xml:26-36` |
| `building_occupancy` / `tile_building_occ` | 建筑占用等级（None/Planned/Passable/Obstacle/Well/Floored/Impassable/Dynamic） | `df.d_basics.xml:11079-11088` |
| `interaction_effect`（类） | 交互效果基类与几十个子类（疼痛/外观/感染等） | `df.material.xml`（`creature_interaction_effect*`） |
| `main_interface_settings` / `interfacest` | UI 设置/界面大对象（在 `df.d_interface.xml`） | `df.d_interface.xml` |
| `d_init` | 初始化选项（显示/冒险/矮人/特性/公告等） | `df.d_init.xml:184` |
| `hash_rngst` / `world.history_rng` / `play_rng` | 分域随机数状态（splitmix64） | `df.d_basics.xml:2-6`、`df.world.xml:699`、`df.game_g.xml:11-12` |

### F.1 枚举属性表清单（`enum-attr` 声明位置）

| 枚举 | 属性 | 用途 | 锚点 |
|---|---|---|---|
| `tiletype` | `caption`(str), `shape`, `material`, `variant`, `special`, `direction`(默认 `'--------'`) | 瓦片显示/物理/渲染元数据 | `df.d_basics.xml:6149-6154` |
| `emotion_type` | `color`(int8 默认 7), `divider`(int8 默认 0) | 情绪强度/配色参数 | `df.d_basics.xml:686-687` |
| `unit_labor` | `caption`(str), `category`(unit_labor_category 默认 None) | 劳工显示与分类 | `df.d_basics.xml:11148-11149` |
| `tiletype` 之外还有 `dfhack_room_quality_level` | `min_value`(int32), `office`, `bedroom`, `dining_room`, `burial` | 房间品质阈值与各房型名称 | `df.dfhack.xml:23-100` |
| `lever_target_type` | `building_type`(枚举，`use-key-name='true'` 默认) | 杠杆目标到建筑类型映射 | `df.game_v.xml:94-96` |
| `specific_ref_type` | `union_field`(str) | 标记联合成员名映射 | `df.reference.xml:2-4` |
| `history_event_type`/`item_type` 等 | 部分事件/物品枚举带属性（见各 XML） | 工具显示/分类 | `grep enum-attr df.*.xml` 共 94 处 |

---

## G. 未验证项与推断声明

1. 仓库不含游戏可执行代码，所有“DF 内部如何调度/计算”的说法（如 dirty 处理顺序、`job_application_heap` 比较函数、需求 focus 衰减公式、情绪 `divider` 用法、336=12×28 年历、`created_item_*` 的消费流程）均为基于字段名、注释与结构关系的 `[推断]`/`[归纳]`，未运行 DF 验证。
2. 未运行 `codegen.pl`，生成头文件的实际文本、编译结果与生成物大小均未实测；对 `StructFields.pm`/`StructType.pm` 的输出描述基于源码静态阅读。
3. 未逐行阅读约 129 个 `df.*.xml` 中的 UI/冒险/次级子系统文件（详见 `READING_LOG.md` 末尾“未读文件与原因”）；类型计数由 `grep '^    <struct-type'` 等近似匹配得到。
4. 许可证：仓库根无 `LICENSE`/`COPYING`，`README.md` 未声明；无法从本仓库确认授权条款。
5. `new-release.pl:68` 调用的 `make-scans.sh` 不在仓库内，推断依赖外部 df_misc 仓库；`symbols_gen_linux.sh` 未逐行阅读。
6. 版本/时间：`symbols.xml` 最新到 `v0.53.17`（2026 年），`since` 最高 `v0.50.01`；本地 git 为单提交浅克隆，无法统计历史提交与演进频率。
7. 文档与实现差异：`SYNTAX.rst:500-506` 仍写 `<static-array>` 为 C 数组，而 `changelog.txt:45-48`（53.15-r3）说明已改 `std::array`；`SYNTAX.rst` 若干行号/示例可能与当前 XML 略有偏移，引用以 XML 源码为准。
8. 数据表数值：`tiletype` 的 697 个成员值（`0x000` 起的编号）与各 `item-attr`、`emotion_type` 的 170 项的完整 `color/divider` 表、`job_type` 259 项、`unit_thought_type` 282 项、`unit_labor` 95 项均未逐条抄录；本附录只记录其规模、属性机制与代表项。若自研要直接对照具体枚举值，应回到对应 XML 逐条读取。
9. 符号与地址：`symbols.xml` 中 `v0.53.17` 的 `world` 地址 `0x1423f3970` 等仅作为格式示例；不同版本/渠道/平台的地址不同，不可跨版本复用（`symbols.xml:126,145`）。
10. 生成器边界：未验证 `df.d_interface.xml`（376 KB）与 `df.g_src.*.xml` 中的 UI/图形结构是否全部能被当前 `codegen.pl` 无错生成；仓库本身在 CI 中执行 `perl ./codegen.pl` 并要求零错误（`.github/workflows/build.yml:24-28`），但本报告未在本地运行。
11. 平台差异：`StructFields.pm:119` 的 `padding` 对齐表（`char/short/int`）与 `size_t`/`long` 等类型在不同架构（32/64 位、LP64/LLP64）下大小不同；`tools/compare-sizes.py` 分平台保存，说明布局结论依赖目标平台（`tools/compare-sizes.py:13-38`、`.github/workflows/check-type-sizes.yml` 的 windows/ubuntu 矩阵）。
12. 外部行为：`world.cur_savegame`、`world.rod_loader`、`world.object_loader` 的加载阶段枚举只说明阶段名与顺序，不能据此宣称各阶段内部算法；`prepare_rod_stage_type`（`df.world.xml:366-430`）与 `load_object_stage_type`（`df.world.xml:313-337`）的具体语义需读 DF 本体或 DFHack 文档。

---

## H. 推荐精读顺序（给后续复用者）

1. 先读 `README.md:13-27` 与 `SYNTAX.rst:16-53,155-176,267-327`，理解“字段顺序即布局”“引用表达式”。
2. 读 `codegen.pl` 全文 → `lower-1.xslt`/`lower-2.xslt` → `Common.pm` → `StructFields.pm` → `StructType.pm` → `Enum.pm`/`Bitfield.pm`，约 2 小时可掌握生成体系。
3. 读 `df.world.xml` 全文建立对象图总览，再按需下钻 `df.block.xml`（地图）、`df.unit.xml`（单位）、`df.item.xml`/`df.building.xml`（物件）、`df.job.xml`/`df.activity.xml`（任务）、`df.history*.xml`（历史）、`df.entity.xml`（文明）。
4. 最后看 `symbols.xml` 结构与 `.github/workflows/*.yml`、`tools/*`，理解版本维护与 CI 防线。
5. 对照本报告第 11 节与 `ESSENCE.md` 的“对自研落点”，把可迁移项落到自己项目的 schema/生成器与数据模型设计中。
