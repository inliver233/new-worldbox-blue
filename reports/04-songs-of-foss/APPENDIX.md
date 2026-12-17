# 04-songs-of-foss 详实附录（APPENDIX）

> 与 REPORT.md 配套：本附录集中放字段表、常量表、伪代码、端到端调用链、证据锚点索引与术语表。所有路径相对 `repos/04-songs-of-foss/`，行号基于 commit `4c9f23e`。

## A. 核心数据结构字段表

### A.1 生成期 SoA 数组（`sote/libsote/world.lua:38-111`）

| 字段 | C 类型 | 语义 | 写入者 |
|---|---|---|---|
| `size` / `seed` | number | 六边形半边长（183）与根种子 | `world:new(world_size, seed)` |
| `tile_count` | number | `size*size*30+2`（1,004,672） | `:46` |
| `neighbors` | `int32_t[tile_count*6]` | 6 邻接索引；五边形第 6 项 -1 | `world-allocator.build_neighbors` |
| `waterbody_id_by_tile` | `uint32_t[tile_count]` | 所属水体 id，0=无 | `add_tile_to_waterbody` 等 |
| `tiles_by_elevation` / `tiles_by_elevation_for_waterflow` | `uint32_t[tile_count]` | 高程排序后的 tile 索引 | `create_elevation_list`（`:469`） |
| `colatitude` / `minus_longitude` | `float[tile_count]` | 余纬、负经度（弧度） | `set_tile_data`（`:244`） |
| `elevation` / `true_elevation` | `float[tile_count]` | 原始高程（米）；供水流/冰川的有效高程 | `set_tile_data`；`update_true_elevation*`（`:451-467`） |
| `hilliness` | `float[tile_count]` | 粗糙度（DLL `rugosity`） | `set_tile_data` |
| `rock_type` / `rock_layer` / `volcanic_activity` / `plate` | `uint8_t` / `uint16_t` / `int16_t` / `uint8_t` | 岩性、基岩层、火山活动、板块 | `set_tile_data`；`gen-rocks` |
| `is_land` | `bool[tile_count]` | 陆地标志；湖泊扩张时会被改写 | `set_tile_data`；`gen-dynamic-lakes` |
| `jan_*` / `jul_*`（rainfall、temperature、humidity、wind_speed、water_movement） | `float[tile_count]` × 10 | 1 月/7 月气候端点与月度水流 | `climate.run` → `cache_climate_data`；`calculate-waterflow` |
| `water_movement` | `float[tile_count]` | 平均/当前地表水流量（“水量单位”非 SI） | `calculate-waterflow`、`gen-dynamic-lakes` |
| `ice` / `ice_age_ice` | `uint16_t` / `uint8_t` | 当前冰厚；冰期冰盖编码（1..250） | `glacial-formation` |
| `snow` | `float[tile_count]` | 积雪水当量 | `calculate-waterflow` |
| `sand` / `silt` / `clay` / `soil_organics` / `mineral_richness` | `uint16_t[tile_count]` × 5 | 土壤质地（整数）、有机质、矿质养分 | `gen-parent-material`、冰川、土壤各阶段 |
| `soil_moisture` | `float[tile_count]` | 土壤水 | `calculate-waterflow`（current 模式） |
| `tmp_float_1..5`、`carry_float_1`、`tmp_bool_1..3`、`tmp_int_1..4` | 混合 | 各阶段复用暂存区（约定见附录 B） | 各阶段自行 `fill_ffi_array` |
| `debug_channels` | 每通道 4 个 `uint8_t[tile_count]` | 调试 RGBA 热图 | `adjust_debug_channels`（`:12-36`） |
| `waterbodies` / `killed_waterbodies` | Lua 数组 / id 栈 | 水体对象与可回收 id | `create_waterbody`/`kill_waterbody`（`:500-534`） |
| `climate_cells` | Lua 数组（tile→格引用，长度 tile_count） | 生成期 tile→气候格映射 | `reset-cell-data.run_hex` |
| `coord` / `coord_by_ti` / `square_to_hex` | Lua 哈希 / 数组 | 坐标↔索引哈希、反向坐标、立方球 tile→六边形 tile | `world-allocator`、`world-gen` 场景 |
| `rng` | `libsote.randomness` 对象 | 生成期随机源（可 get/set state） | `world:new` |

### A.2 运行期容器（`sote/game/entities/world.lua:24-56`、`:65-125`）

| 字段 | 类型 | 语义/布局 |
|---|---|---|
| `tiles` | `Tile[]`（1 基数组，下标 = `tile_id`） | 长度 `6*ws²` = 1,008,600 |
| `plates` / `provinces` / `realms` | table<id, 对象> | id 来自 `entity_counter` |
| `ordered_provinces_list` | `Province[]` | 遍历顺序（渲染/初始纹理） |
| `settled_provinces` | set<Province> | 被王国占据、需月度更新的省 |
| `settled_provinces_by_identifier` | `table<Province,Province>[1..ticks_per_month]` | 经度错峰槽，共 86,400 个 |
| `climate_cells` | `ClimateCell[1..65536]` | 256×256 气候格（行主序 `id = x + y*N + 1`） |
| `tile_to_climate_cell` / `tile_to_province` / `tile_to_plate` | table<Tile, 对象> | 对象身份为键的反查 |
| `entity_counter` | number | 全局自增 id（初值 2） |
| `notification_queue` / `events_queue` / `deferred_events_queue` / `deferred_actions_queue` / `treasury_effects` / `old_treasury_effects` | `Queue` 实例 | 事件、延迟行动、通知、财政记录 |
| `player_character` / `player_province` | 引用 | 玩家控制对象 |
| `pending_player_event_reaction` | boolean | 玩家事件挂起标志 |
| `realms_changed` / `provinces_to_update_on_map` | bool / set | 地图脏标记 |
| `ticks_per_hour` / `ticks_per_month` | 常量 120 / 86,400 | `:772-773` |

### A.3 `Tile`（`sote/game/entities/tile.lua:8-46`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `tile_id` | number 1..N | `coords_to_index(x,y,f)`（`:473-476`） |
| `is_land` / `is_fresh` | boolean | 陆地/淡水 |
| `elevation` / `waterlevel` | number | 高程（米）与水位（加载后水≤-1、陆≥1） |
| `grass/shrub/conifer/broadleaf` + `ideal_*` | number 0..1 | 植被占比与理想目标（月度弛豫） |
| `sand/silt/clay`、`soil_minerals/soil_organics` | number | 土壤质地、矿质、有机质 |
| `january_waterflow/july_waterflow` | number | 地表水流量（`load_maps` 后两月都=年平均） |
| `waterlevel`（再次列出） | number | 加载后固定 0（运行时未用于水文） |
| `has_river` / `has_marsh` | boolean | 河流/沼泽 |
| `ice` / `ice_age_ice` | number | 冰厚 |
| `bedrock` / `biome` / `resource` | 引用 | 指向 raws 单例或 `nil` |
| `real_r/g/b`、`debug_r/g/b` | number 0..1 | 地图模式颜色缓存 |
| `pathfinding_index` | number | 连通域编号 |
| 方法 | — | `province()`、`plate()`、`latlon()`、`perlin(freq,seed)`、`get_neighbor(1..4)`、`iter_neighbors()`、`move_across_face(dir)`、`line_iterator(dir,len)`、`soil_depth()`、`soil_permeability()`、`average_waterflow()`、`get_climate_data()`、`distance_to(other)`、`is_coast()` |

### A.4 `POP` / `Character`（`sote/game/entities/pop.lua:1-60`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `race` / `faith` / `culture` | 引用 | 种族、信仰、文化（`faith` 属 `Religion` 下的 `Faith`） |
| `female` / `age` / `name` / `dna` | bool/number/string/number[] | 性别、年龄、姓名、外貌基因 |
| `savings` | number | 储蓄（消费用） |
| `parent` / `children` | 引用 / set | 家庭关系 |
| `life_needs_satisfaction` / `basic_needs_satisfaction` | 0..1 | 需求满足度；`need_satisfaction[need][use_case] = {consumed, demanded}` |
| `traits` / `rank` / `popularity` | set / 枚举 / table<Realm,number> | 特质、等级、声望 |
| `employer` / `owned_buildings` | 引用 / set | 雇佣建筑、名下建筑 |
| `inventory` / `price_memory` | table<Good, number> | 库存与价格记忆 |
| `forage_ratio` / `work_ratio` | 0..1 | 觅食/工作投入比例 |
| `leading_warband` / `recruiter_for_warband` / `unit_of_warband` | 引用 | 战团关联 |
| `job` / `busy` / `dead` | 枚举/bool/bool | 职业、忙碌、死亡 |
| `province` / `home_province` / `realm` | 引用 | 当前位置、家乡、所属王国 |
| `leader_of` / `current_negotiations` | set / table | 统治的王国、当前谈判对象 |
| `character_flag` / `former_pop` | bool | 是否作为角色（个体）而非普通人口 |

### A.5 `Province` / `Realm`（`province.lua:10-88`、`realm.lua:130`）

| 对象.字段 | 语义 |
|---|---|
| `Province.name / r,g,b / is_land / province_id / size / tiles / neighbors / center` | 基础属性与 tile 集合 |
| `hydration / movement_cost / infrastructure / infrastructure_needed / infrastructure_investment` | 水文、移动成本、基建 |
| `realm / buildings / all_pops / characters / home_to` | 归属与人口 |
| `technologies_present / technologies_researchable / buildable_buildings` | 科技与建筑 |
| `local_production / local_consumption / local_demand / local_storage / local_prices / local_wealth / trade_wealth / local_income / local_building_upkeep` | 本地市场 |
| `foragers / foragers_water / foragers_limit / foragers_targets` | 觅食产出与承载力 |
| `local_resources / local_resources_location / mood / outlaws / unit_types / warbands` | 资源、民心、亡命徒、兵种、战团 |
| `throughput_boosts / input_efficiency_boosts / output_efficiency_boosts` | 生产加成 |
| `on_a_river / on_a_forest` | 生成期标记 |
| `Realm`: `name/r,g,b/capitol/provinces/primary_race/primary_culture/primary_faith/leader/known_provinces/budget/patrols/tax_collected_this_year/explored` 等 | 王国级状态 |

### A.6 `Waterbody` / `ClimateCell`（`libsote/hydrology/waterbody.lua:14-37`、`game/entities/climate-cell.lua`）

| 对象.字段 | 语义 |
|---|---|
| `Waterbody.id / tiles / type / basin / water_level / river_slope / perimeter / lowest_shore_tile / lake_open / source / drain / tmp_float_1 / sand_load / silt_load / clay_load / mineral_load / organic_load` | 水体几何、类型（0..6）、水位或河流量、上下游拓扑、泥沙负荷 |
| `ClimateCell`: `cell_id`、`elevation`、`water_fraction`、`land_tiles`、`water_tiles`、`distance_to_sea`、`saldo_north/south`、`hadley_influence`、`itcz_january/itcz_july`、`med_influence`、`left_to_right_*`、`right_to_left_*`、`true_rain_shadow`、`true_continentality`、`january/july_rainfall/temperature/humidity/wind_speed`、`cache[1]` | 气候求解全部中间量（← 字段名取自 `calculate-*.lua`、`climate-simulation.lua`、`post-process-tile-data.lua` 的实际访问） |

### A.7 Raw 对象（数据驱动）

| 对象 | 关键字段 | 锚点 |
|---|---|---|
| `Biome` | `name、r,g,b、aquatic、marsh、icy、minimum/maximum_slope/elevation/temperature/summer_temperature/winter_temperature/rain/available_water/trees/grass/shrubs/conifer_fraction/dead_land/soil_depth/soil_richness/sand/clay/silt` | `sote/game/raws/biomes.lua:1-46`、`biomes-loader.lua` |
| `Race` | `name、r,g,b、icon、male_portrait/female_portrait（fallback/child/teen/adult/… 各阶段）、description、males_per_hundred_females、child_age/teen_age/adult_age/middle_age/elder_age/max_age、minimum_comfortable_temperature、required_large_river/forest、carrying_capacity_weight、fecundity、needs 等` | `sote/game/raws/race-loader.lua:44-90` |
| `Event` | `name、event_text、event_background_path、automatic、base_probability、trigger(event,root)、on_trigger、options{text,tooltip,viable,outcome,ai_preference}` | `sote/game/raws/events/template.lua:5-44` |
| `Decision`（Realm/Character/CharacterProvince/CharacterCharacter） | `primary_target、secondary_target、sorting、name、ui_name、tooltip、effect、pretrigger、clickable、available、ai_will_do、ai_targetting_attempts、ai_target、ai_secondary_target、base_probability、get_secondary_targets` | `sote/game/raws/decisions.lua:10-70` |
| `Waterbody` 相关的 `waterbody.TYPES`、`Rock` 类型 `rock.TYPES`（14 项）、`ridge` 等 | 见附录 F | `waterbody.lua:4-12`、`libsote/rock-type.lua:4-18` |

## B. 关键常量与参数表

### B.1 时间/调度/规模

| 常量 | 值 | 锚点/语义 |
|---|---|---|
| `ticks_per_hour` | 120 | `game/entities/world.lua:772` |
| `ticks_per_month` | 30·24·120 = 86,400 | `world.lua:773`；也是 `settled_provinces_by_identifier` 槽位数（`:83`、`:143`） |
| 帧内 tick 触发间隔 | 1/30 秒 | `game.lua:463-464` |
| 单帧计算预算 `timer_threshold` | 1/120 秒 | `game.lua:421`（tick 与地图刷新共用） |
| 速度倍率 | `4^speed` 个 tick/帧，超预算即 break | `game.lua:479-485` |
| turbo 预算 | 1/10 秒 | `game.lua:471-478` |
| `world_size`（运行时） | 410 → 6×410² = 1,008,600 tile | `game/defines.lua:18`、`world.lua:163-165` |
| `WorldSize`（生成期） | 183 → 183²×30+2 = 1,004,672 | `libsote/libsote.lua:18`、`libsote/world.lua:46` |
| `climate_grid_size` | 256 → 65,536 格 | `game/entities/world.lua:94` |
| `VEGETATION_GROWTH` | 0.005 /月 | `main.lua:96`；e 折 ~200 月 |
| 地图纹理尺寸 | `world_size*3 = 1230`（3×2 面图集） | `game.lua:325-336`、`world-gen.lua:68-80` |
| 省份 id 纹理 | 256×256（上限 65,536 省，超出报错） | `game.lua:348-353` |
| 地图模式数 | 44 | `scenes/game/map-modes.lua:18-…` |
| `PRICE_SIGNAL_PER_UNIT` / `PRICE_SIGNAL_PER_STOCKPILED_UNIT` / `PRICE_DIFFUSION` | 0.1 / 0.05 / 0.3 | `main.lua:97-99` |

### B.2 气候（`game/climate/`）

| 常量 | 值 | 锚点 |
|---|---|---|
| `BASE_TEMPERATURE_DEVIATION` / `BASE_RAINFALL_DEVIATION` / `AXIAL_TILT_TEMPERATURE_DEVIATION` | 0 / 0 / 0 | `climate-simulation.lua:4-6` |
| `HADLEY_CONTINENTALITY_DIVISOR` / `HADLEY_TEMPERATURE_IMPACT` | 0.05 / 6.0 | `:7-8` |
| `OROGRAPHIC_LIFT_MULTIPLIER` | 1.0（`extra_deposit` 恒 0，未生效） | `:9`、`:73` |
| `ITCZ_RAINFALL_IMPACT` | 200.0 | `:10` |
| `SEASONALITY_TEMPERATURE_BASE` / `SEASONALITY_RAINFALL_BASE` | 400 / 200 | `:11-12` |
| `AXIAL_TILT_SUMMER/WINTER_TEMPERATURE_DIVISOR` | 30 / 1 | `:13-14` |
| `AXIAL_TILT_SUMMER/WINTER_RAINFALL_DIVISOR` | 10 / 40 | `:15-16` |
| `MEDITERRANEAN_SUBTRACTION_CONSTANT` / `..._COAST_IMPACT_MULTIPLIER` | 0.05 / 1.0 | `:17-18` |
| `HUMIDITY_DISTANCE_TO_SEA_DIVISOR` / `_FACTOR` / `HUMIDITY_RAINFALL_DIVISOR` / `HUMIDITY_TEMPERATURE_DIVISOR` | 25.0 / 0.25 / 350.0 / 50.0 | `:20-23` |
| `WIND_SPEED_ELEVATION_CAP` / `_LATITUDE_DIVISOR` | 4500.0 / 40.0 | `:25-26` |
| `WIND_SPEED_DISTANCE_TO_SEA_FACTOR` / `_RAIN_SHADOW_FACTOR` / `_ELEVATION_FACTOR` / `_LATITUDE_FACTOR` / `_CONTINENTALITY_FACTOR` / `_HADLEY_FACTOR` / `_MULTIPLIED_DISTANCE_AND_LATITUDE_FACTOR` | 1 / 3 / 8 / 1 / 1 / 5 / 2 | `:27-33` |
| 基础降水 | 70 mm/月（两月同） | `:117-118` |
| 降水写回截断 | `[0, 350]` mm | `:234-235` |
| 高程直减率 `TEMP_DELTA_PER_KM` | 4.3 ℃/km | `utils.lua:168` |
| 大陆度扫描常量 | `CONTINENTALITY_INCREASE=0.5, MAX_INC_ELE=10000, RAIN_SHADOW_DECREASE_RATE=30, RAIN_SHADOW_BASE_DECAY=6` | `calculate-continentality.lua:7-10` |
| 大陆度融合纬度缩放 | `scaled = 6*lat/90`；结果 `true_continentality *= 2/3` | `calculate-continentality.lua:105-113` |
| 平滑迭代 | 6 次（3 个量）+ 6 次（hadley）；核为 5 点均值 | `post-process-tile-data.lua:27`、`:56` |
| Hadley 大陆度抑制 | `had *= 1 - clamp(left_to_right_continentality/0.025,0,1)`；`had = sqrt(had)` | `post-process-tile-data.lua:46-53` |
| 经向带（center°, thickness°, saldo_influence, mirror） | Hadley (24,10,6,true)；ITCZ 1 月 (-8,15,3,false)；ITCZ 7 月 (8,15,-3,false)；地中海 (32,8,4,true) | `calculate-saldo-based-zones.lua:43-65` |
| 经向带 saldo 限幅 | `clamp(saldo_north - saldo_south, ±0.22)/0.22` | `:13-15` |
| ITCZ 距海衰减 | `dist_factor = min(N, distance_to_sea/0.1)/N`；地中海 `distance_to_sea/0.05` | `:53-57`、`:63-66` |
| 距海干燥 | `rain *= 1 - min(0.9, max(0, (distance_to_sea-10)/75))` | `climate-simulation.lua:181-182` |
| 内陆干燥 | `rain *= 1 - min(0.9, sqrt(true_continentality))` | `:175-178` |
| Hadley 限制 | `cont_hadley_factor = min(1, true_continentality/0.05)` | `:211-213` |
| 柯本干燥线 | `threshold_b = avgT*20 + (seasons>=0.7 ? 280 : seasons>=0.3 ? 140 : 0)` | `koppen.lua:82-87` |

### B.3 水文

| 常量 | 值 | 锚点 |
|---|---|---|
| `MONTH_OF_FIRST_MELT` | 3（4 月起融冰；北半球 `x = month`，南半球 `(month+5)%12`） | `calculate-waterflow.lua:31`、`:105-108` |
| `SOIL_MOISTURE_MULTIPLIER` | 4 | `:32` |
| 下渗容量乘子 | 5000；土层深度上限 1000 | `:218-220` |
| 蒸发截断 | `water < 6000` 且温度 >0 才蒸发，`evap = sqrt(water)/humidity` | `:290-301` |
| 初始下渗权重 | 砂 0.9、粉砂 0.75、黏土 0.1；容量权重 砂 0.25/粉砂 0.75/黏土 1 | `:216-217`、`:257` |
| 融雪 | `melt_mult = (砂*0.65+粉砂*0.85+黏土*1)/3`；`melt = (T*15 + T*snow*melt_mult)*depth_factor` | `:174-179` |
| 流量分级阈值（rank 0..7） | 100 / 500 / 2000 / 6000 / 15000 / 100000 / 1000000 | `libsote/world-loader.lua:21-38` |
| 海洋/湖泊分类阈值 | tile 数 > 5000 → ocean，否则 saltwater_lake | `gen-initial-waterbodies.lua:6` |
| 湖泊阻尼 `lake_divisor` | 20 | `gen-dynamic-lakes.lua:145` |
| 沙漠降水折减 | 年降水 `jan+jul < 15` 时乘 0.75 | `gen-dynamic-lakes.lua:23-25` |
| 河流源头/盆地阈值 | 源头 `>=6000`；盆地/支流/湿地 `>2000`；河口候选 `>=6000` | `gen-rivers.lua:46`、`:80`、`:150`、`:462` |
| 冰下河删除权重 | `ice>1000:2; >500:1.75; >200:1.5; >100:1.25; >50:1; >25:0.75; >0:0.51`；加权占比 `>0.5` 删除 | `gen-rivers.lua:330-347` |
| 湿地判定 | 非水体、`water_movement > 2000`、≥3 个邻居为水体或 `>2000` | `gen-rivers.lua:455-468` |
| 泥沙分叉上游极限 | 下游链最多 1000 步 | `weather_alluvial_texture.lua:42` |

### B.4 冰川（`glaciation/glacial-formation.lua`）

| 参数 | 值 | 锚点 |
|---|---|---|
| `ice_age_factor` | 冰期 -10，现代 +5 | `:57-60` |
| `seed_threshold` | 冰期 0，现代 -15 | `:61-62` |
| 水体阻挡阈值 | `waterbody_size >= 20000` | `:73` |
| 冰种深度公式 | `ice_depth = (janT+julT+factor) * -0.25 * (janR + julR/80)` | `:75`、`open-issues.lua:13-15` |
| 距离扩散 | `elevation_factor=500, base_expansion=100, expansion_threshold=300`；`invasion_modifier = max(500, elev)/500` | `:114-116`、`:137-139` |
| 初始冰深缩放 | `ice_flow *= distance_from_edge / 4` | `open-issues.lua:25-31` |
| 冰流迭代 | 现代 25 轮，冰期 10 轮；前 10% 加 boost | `:268-277` |
| 冰流转移 | 可流条件`陆地 ice>=25` 或 `水面 ice > -elevation`；`ice_available = ice/3`，`max_to_give = diff/2`；向边缘 `+ice/40`（boost），否则 `/3` | `:218-266` |
| 冰期冰编码 | `clamp(floor(ice/100), 1, 250)` 写入 `ice_age_ice` | `:301-304` |
| 冰期化学风化 | `cw = max(1, (janR+julR)/40)`；火山修正 0.3/0.5/0.65；`inhibitor = 1 - ice_age_ice/50` | `:311-330` |
| 磨蚀物 | `texture = ice_moved * mass_conversion * weathering_rate / 100`；`richness = texture * mineral / 100 / 2` | `:347-348` |
| 融冰省 | BFS 50 环；`sample_expansion = floor(total_material^0.25)+5`，>75 后 `75+floor(sqrt(x-75))`；扩张概率 20%（冰期冰）/50%（其他）每 100 | `:410-414`、`:534-545`、`:478-486` |
| 粉砂保留 | `r = min((true_water/60)^2 * slope_retention * temp_factor, 1)`；档位 50/200/1000/5000，指数 0.25/0.75/1/2；上限 10000 后 `^0.8` | `:620-718` |

### B.5 土壤（`libsote/soils/`）

| 参数 | 值 | 锚点 |
|---|---|---|
| 母质风化常量 | `base_weathering=1, base_ice_wedging=3, global_ice_wedging_intensity=15, biological_tuning_factor=200, weathered_volume_tuner=10` | `gen-parent-material.lua:14-21` |
| 冰劈 | `(3 + min(|janT|,|julT|))/15`（跨 0℃ 时） | `:23-29` |
| 流水风化 | `water_movement^(1/3)/10 + rain/100` | `open-issues.lua:4-6`、`gen-parent-material.lua:33-36` |
| 生物风化 | `1 + total_rainfall/200` | `:38-41` |
| 坡度风化 | `max((max_drop/100)^0.5, 0.75)`，乘于非火山岩 `mineral_richness` | `:43-51` |
| 火山灰 | `MAX_ITERATIONS=35`，扩散概率 0.5，`VOLCANO_SPLOOGE_TUNER=50`，`dist_mult = 100*remaining/35` | `gen-volcanic-silt.lua:14-15`、`:17-57` |
| 沙丘 | `DUNE_DEATH_SIZE=8`，`SUPER_DUNE_THRESHOLD=100`，`DUNE_SILT_TUNER=1` | `gen-sand-dunes.lua:21-23` |
| 粉砂减薄 | 年水 `<=60/30/15` 三段幂 | `thinning-silts.lua` |
| 基岩缓冲 | `tiles_to_expand = 100`，每轮给邻 `floor(value/(num_neighs+1))` | `gen-bedrock-buffer.lua:34-90` |
| 有机质 | `floor(100 * (min(true_water,300)/50) * ((mineral_pct/0.6)^0.5 * temp_factor) * irradiance * wetland_mod)` | `gen-sediment-load.lua:35-74` |
| 湿地修饰 | water_movement > 1e6:×3；>1e5:×2；>15000:×1.5；>1500(default):×1.25 | `gen-sediment-load.lua:57-70`、`soils/open-issues.lua:17-20` |
| 可动泥沙 | `gross = Σ water_movement * (Δe/ΣΔe) * (Δe/100)`；`*= slope_weathering * (total/gross)^0.5` | `gen-sediment-load.lua:87-112` |
| 沿途沉积 | 每格存留 5%；沉积上限 20000 后 `^0.8` | `:204-209`、`:234-246` |
| 冲积风化 | `river_slope = ((首-末高程)/#tiles)/10`；`sand_converted = sand * (sand/water_level) * slope / 700` | `weather_alluvial_texture.lua:18-24`、`:62`、`:64-…` |
| 冲积洪水位 | 河 `floor((water_level/100)^0.5)`；湖 `floor((total_material/200)^0.5)`；扩散 20 环；沉积 `1 - penetration/water_height`；总量超 `30000` 用 `^0.8` | `gen-alluvial-soils.lua:94`、`:126`、`:141`、`:157-182` |
| 坡度削薄 | `erosion_factor = min(1, 50/steepest_face)` | `gen-alluvial-soils.lua:20-37` |
| `true_water_for_tile` | `(janR+julR+max(0,sqrt(water_movement)-10)) * wind_factor * permeability`；wind_factor `(1-min(25,wind)/25)*0.65+0.35` | `libsote/world-gen-utils.lua:87-98` |
| 渗透率 | 2.5 起：砂>0.15 扣 2，粉砂>0.85 扣 0.25，黏土>0.2 扣 1.25，`/2.5` | `world-gen-utils.lua:22-48` |

### B.6 植被/群系/经济基础

| 参数 | 值 | 锚点 |
|---|---|---|
| `permafrost_threshold` / `soil_depth_tuner` | -20 ℃ / 0.5 | `plant-simulation.lua:47-48` |
| 四类基础生长 | 灌木 30000、草 40000、针叶 30000、阔叶 50000 | `:190`、`:238`、`:296`、`:371` |
| 水阈值（下限/上限） | 灌木 30/60；草 40/80；针叶 50/100；阔叶 70/140 | `:191-192`、`:239-240`、`:297-298`、`:372-373` |
| 养分阈值（下限/上限） | 灌木 0.15/0.3；草 0.15/0.3；针叶 0.05/0.10；阔叶 0.1/0.2 | `:194-195`、`:242-243`、`:300-301`、`:375-376` |
| 光阈值 | 灌木 3.5/4.0；草 3.0/4.0；针叶 2.0/3.5；阔叶 3.5/4.0 | `:197-198`、`:245-246`、`:303-304`、`:378-379` |
| 温度偏好 | 草 preferred 10℃；针叶 0–15℃、terminal 30℃；阔叶 terminal -20℃、preferred 5–30℃ | `:251`、`:308-310`、`:385-387` |
| 竞争软上限 | 60000（超出部分 `excess ^ (0.025*excess/60000+1)^0.5`） | `:444-465` |
| 群系关键阈值 | `arctic=16.5`（最大夏温）、`forest=0.65`、`woodland=0.4`、`savanna=0.2`、`shrubland=0.65`、`scrubland=0.4`、`tropical=18`、`warm_forest=9`、`desert=0.35`、`moderate/sparse/severe_dead_land=0.15/0.50/0.90` | `biomes-loader.lua:5`、`:57-65`、`:278-280` |
| 荒漠/山坡条件 | 荒漠 `minimum_soil_depth=0.5`、`badlands clay>=0.4`；山坡 `minimum_slope=40`；分低海拔 `maximum_elevation=1000`、高海拔 `minimum_elevation=1800` | `biomes-loader.lua:282-402` |
| 生物温度 | `Te = (18*warmest - 10*coldest)/(warmest - coldest + 8)`；权重 `1/(1+exp(-0.2*(Te-10)))` | `diet-breadth-model.lua:79-90` |
| NPP 权重 | `0.5*grass+0.4*shrub+0.3*broadleaf+0.2*conifer`；木材 `0.3*conifer+0.2*broadleaf+0.1*shrub`；海洋 marsh 0.5/river 0.5/每海邻 0.25 | `:91-100` |
| 觅食效率 | `foragers > CC ? CC/foragers : 2 - exp(-0.7*(CC-foragers)/CC)` | `:65-73` |

### B.7 省份/部落/语言

| 参数 | 值 | 锚点 |
|---|---|---|
| `prov_count` | 5000 | `province-gen.lua:73` |
| 陆地/水域期望省规模 | `tile_count*0.3/5000`（≈60）、`tile_count*2/5000`（≈403） | `:75-78` |
| 沿河/沿海省数量 | `floor(prov_count/8)=625`、`floor(prov_count/5)=1000` | `:272`、`:289` |
| 河道阈值 `water_thre` / `water_seek` | 2000 / 3 | `:98-99` |
| 生长概率/严格高程差/规模上限 | 陆地 0.5（河上 0.3）、水域 0.6；严格 350（陆）/700（水）；`expected*1.1` | `:132-135`、`:149-153`、`:128` |
| 中心重算样本数 | 20 | `:367` |
| 初始王国总数 | 每个种族 `500/#order`（11 种族≈45/族，约 500） | `spawn-tribes.lua:181` |
| 部落准入 | `foragers_limit >= 5*carrying_capacity_weight`；扩张后邻省 `foragers_limit > 8` | `:138`、`:253` |
| 初始人口 | `max(5, foragers_limit/carrying_capacity_weight * fecundity * 0.5)` | `:53` |
| 扩张概率 | `random() > 0.001 + movement_cost/1000`（邻省再乘 river_bonus） | `:226`、`:241` |
| 初始国库/基建/财富 | 国库 `rand*20+100`；基建/本地/贸易财富 `rand*10+10` | `:93-95`、`:102` |
| 语言音素衰减 | `DROPOFF_C=0.96, DROPOFF_V=0.87, DROPOFF_S=0.80`；`MIN_C=6, MIN_V=3, MIN_S=2`；`SAMPLES_ending_province=10, ending_realm=10, ending_adj=5, ranks=2` | `language.lua:8-19` |
| 决策计数（grep） | `Decision.Character` 37、`CharacterProvince` 15、`Realm` 8、`CharacterCharacter` 2；`Event` 65 处 | `sote/game/raws/` |

### B.8 序列化/调试

| 项 | 值 | 锚点 |
|---|---|---|
| bitser 小整数范围 | -27..100（单字节 0..127） | `bitser.lua:155-172` |
| 短字符串 | 长度 <32（标签 192..223） | `:178-187` |
| 小引用 | `seen` 编号 <64（标签 128..191） | `:320-330` |
| 异步让出粒度 | 编码每 1000 个 `Tile`；解码每 10000 个 `Tile` | `:431-438`、`:551-554` |
| lovebird 调试端口 | 127.0.0.1:8000 | `engine/lovebird.lua:22-26` |
| `dump_maps_from` 输出尺寸 | 2000×1000 | `libsote/world-loader.lua:276-277` |

## C. 核心算法伪代码/公式

### C.1 单格气候合成（`climate-simulation.lua:35-275` 简化）

```
for each cell (x,y) in 256x256:
    lat = -((y+0.5)/256 - 0.5) * pi            # 北纬为正
    had = sqrt(sqrt(cell.hadley_influence))
    rs  = max(0, 1 - cell.true_rain_shadow)
    itcz_jan = cell.itcz_january * rs ; itcz_jul = cell.itcz_july * rs
    (low, high) = piecewise_lat_temp(abs(lat_deg))     # 7 段线性, 80° 以上到赤道
    jan_T, jul_T = (lat>0 ? (low, high) : (high, low))
    jan_R = 70 + itcz_jan*200 ; jul_R = 70 + itcz_jul*200
    f = 16 * cell.true_continentality^2
    if |lat|<30: f *= |lat|/30 ; if |lat|>75: f *= ((90-|lat|)/15)^3
    is_temp = 1 - (sigmoid(7*lat)^6 + sigmoid(-7*lat)^6)
    dT = clamp(f*400*is_temp, 0, 40) * (1 - had)
    dR = f*200*is_temp
    # 北半球: 1 月为冬
    T_winter -= dT/1 ; T_summer -= dT/30 ; R_winter -= dR/40 ; R_summer -= dR/10
    R *= 1 - min(0.9, sqrt(true_continentality))          # 内陆干燥
    R *= 1 - min(0.9, max(0,(distance_to_sea-10)/75))      # 距海干燥
    (we, ew) = med_adjust(med_influence, left_to_right_continentality)
    R_winter *= 1 + (we-ew) ; R_summer *= 1 - (we-ew)
    had = had * (1-water_fraction) * (1-max(0,itcz_jan+itcz_jul)) * min(1, true_continentality/0.05)
    T += had*6 ; R *= 1 - had^0.25 ; R *= rs ; R *= rs
    jan_R, jul_R = clamp(R, 0, 350)
    # humidity: 0.25*dist_factor + 0.75*max(R/350, min(1, 1-T/50))
    # wind: base_wind * (1 - 0.9*(itcz_jan+itcz_jul)/2)^2
```

### C.2 单格水量平衡与汇流（`calculate-waterflow.lua:51-367`，按高程降序）

```
for ti in tiles_by_elevation_desc:
    input = precipitation_release(ti, flow_type, month)   # 冰盖月/雪/融雪/降雨
    if is_land:
        if ice[ti] > 0: surface[ti] += input ; goto evap_route
        capacity = ((sand*0.25+silt*0.75+clay*1)*min(soil_depth,1000)/1000) * 5000
        loss = soil_moisture * (1 - depth_factor*(sand_f+silt_f+clay_f)) * permafrost_factor
        soil_moisture -= min(loss, soil_moisture)
        infil = (sand*0.9 + silt*0.75 + clay*0.1) * (1 - 0)
        add = input*infil*4 + (surface^0.6/4)*infil*4
        if soil_moisture + add < capacity: soil_moisture += add ; surface += input - add/4
        else: surface += input + (add - (capacity-soil_moisture))/4 ; soil_moisture = capacity
    else:  # water tile
        if lake_open: surface[lowest_shore_tile] += surface[ti] + input ; body.flow += ...
        elif lake: body.flow += surface[ti] + input
    evap_route:
        if surface < 6000 and T_month > 0: surface -= min(surface, sqrt(surface)/humidity)
        if is_land:
            total = Σ_{低邻} (elev[ti] - elev[n])
            for n in 低邻: surface[n] += (elev[ti]-elev[n])/total * surface[ti]
# 仅 current 模式：湖泊初始化土壤水；soil_waterflow 向饱和度更低的邻居按亏缺占比转移一半
```

### C.3 动态湖泊溢流/合并（`gen-dynamic-lakes.lua:171-254` 简化）

```
for each lake wb with water = wb.tmp_float_1/20:
    loop while water > 0:
        shore_elev = true_elevation[wb.lowest_shore_tile]
        volume = (shore_elev - wb.water_level) * wb:size()
        if water < volume: wb.water_level += water / wb:size() ; break
        water -= volume ; wb.water_level = shore_elev
        if 邻格存在同水位水体 b: merge_waterbodies(wb, b) ; absorb(lowest_shore_tile) ; continue
        if 邻格存在更低格 (按 elevation 或 water_level):
            wb.lake_open = true ; wb.type = freshwater_lake
            下游岸格 tmp_float_2 += water*20 ; water_movement += water*20 ; 入下一轮边界 ; break
        else: absorb(lowest_shore_tile)   # 湖面扩大，继续用剩余水量
```

### C.4 冰川冰流与粉砂保留（`glacial-formation.lua:218-266`、`:620-718`）

```
冰流（每轮，sorted_glacial_seeds 按 distance_from_edge 降序）:
  if not (陆地 ice>=25 或 水面 ice > -elev): return
  U = true_elev + ice
  for 邻居 in 随机起点轮转:
      U_n = true_elev[n] + ice[n]
      if U <= U_n: continue
      give = min(ice[ti]/3, (U - U_n)/2)
      if dist[ti] > dist[n]: give += (boost ? ice[ti]/40 : 0) else give /= 3
      ice[n] += give ; ice[ti] -= give ; ice_moved[n] += give ; 新格加入种子表

粉砂保留:
  r = min( (true_water/60)^2 * min((10/steepest_face)^2, 1) * temp_factor, 1 )
  if silt > 5000: new = Σ_{段} 段宽 * r^exp  (exp: 2, 1, 0.75, 0.25)
  elif silt > 1000: ... (1, 0.75, 0.25) ; >200: (0.75, 0.25) ; >50: (0.25) ; ≤50: 不变
  if new > 10000: new = (new - 10000)^0.8 + 10000
  mineral *= new / old_silt
```

### C.5 植被与群系（`plant-simulation.lua`、`recalculate-biomes.lua` 简化）

```
tilePerm = permeability(sand, silt, clay) ; W = (janR+julR) * tilePerm
soil_org = 0.015 * aeration_factor * sunlight_factor * (W/60) * T_soil_factor * (depth/3)^0.75
nutrient = minerals * T_soil_factor + soil_org
for type in {shrub, grass, conifer, broadleaf}:
    v[type] = base[type] * water_mult[type](W) * nutrient_mult[type](nutrient)
             * light_mult[type](sunlight) * depth_mult[type](depth) * temp_mult[type](avg_T)
             (* seasonal_rain_extreme_factor for conifer/broadleaf)
normalize with soft cap 60000 -> tile.grass/shrub/conifer/broadleaf = ideal_*
# 每月: v += (ideal - v) * 0.005

biome = first b in biomes_load_order satisfying all b.min/max ranges on:
  slope, aquatic, marsh, icy, elevation, rain=(janR+julR)/2, available_water=rain*2*soil_permeability,
  avg/summer/winter temperature, soil_depth, soil_minerals, sand, clay, silt, shrubs, grass, trees,
  dead_land=1-sum(veg), conifer_frac=conifer/trees
```

## D. 端到端调用链

### D.1 新游戏：种子 → 生成 → 预览渲染

1. 主菜单选择新游戏 → `scene-manager.transition("world-loader")`（`sote/game/scene-manager.lua:57`）；`wl.draw()` 依据 `DEFINES`（`sote/game/defines.lua:16-23`）以 `coroutine.create` 进入 `wl.generate`/world-gen 场景。
2. `wg.init()`（`sote/game/scenes/world-gen.lua:57-85`）创建行星网格 `planet.get_planet_mesh()`、着色器、`tile_color_image_data`（1230²）。
3. `wg.generate_coro()`（`:90-135`）：`seed = random(1,100000)`（`debug.fixed_seed` 可覆盖）→ `world_generator.get_gen_coro(seed)`（`sote/libsote/world-generator.lua:242-286`）。
4. `wg.get_gen_coro`：`state=phase_01` → `libsote.init()`（`libsote.lua:156-185`：windows 检查、`VirtualAlloc(0x8000000000,…)`、加载 `libSOTE.dll`、`LIBSOTE_Init`）→ `libsote.worldgen_phase01_coro(seed)`（`libsote.lua:318-353`：`set_sote_params` 写 50 个参数 → `LIBSOTE_StartTask(1)` → 每帧 `yield` 轮询 `LIBSOTE_IsRunning`/进度）→ `libsote.generate_world(seed)`（`libsote.lua:355-395`：`world-allocator.allocate(183, seed)` → 遍历 (q,r,face) 调 `LIBSOTE_GetVar` 取 `latitude/longitude/elevation/rugosity/rock_type/volcanic_activity/plate` → `world:set_tile_data`）→ `clean_up_coro` → `wg.state=post_tectonic` → `post-tectonic.run`（`post-tectonic.lua:28-32`，消平）→ `wg.state=phase_02`。
5. `world-gen.lua:103-120` 捕获 `phase_02` 状态：`require "game.raws.raws"(false)`、`game.entities.world.empty()`（建立运行期 `WORLD` 与 65,536 个 `ClimateCell`）、`cache_cube_world_tiles()`（`world-gen.lua:36-46`，逐 tile `hex.latlon_to_hex_coords` 建立映射）。
6. 回到 `get_gen_coro` 继续 `gen_phase_02()`（`world-generator.lua:171-227`）：`gen-rocks` → `gen-climate`（256² 气候管线 + `cache_climate_data`）→ 初始水体 → 初始水流 → `glaciers()`（母质 + 冰川）→ 动态湖泊 → 河流 → 火山灰/沙丘/粉砂减薄/基岩缓冲/泥沙负荷/冲积质地/冲积土 → `recalc_waterflow`。
7. 生成结束 → `wg.state = STATES.load_maps` → `libsote.world-loader.load_maps_from(wg.world)`（`:169-232`，把 elevation/is_land/bedrock/waterflow/ice 搬到 `WORLD.tiles`）→ `refresh_map_mode()`（`world-gen.lua:357-385`，调用地图模式颜色函数写 `tile.real_r/g/b` 并以 FFI 指针写 `tile_color_image_data`，新建纹理）。
8. 期间 `wg.update(dt)`（`:141-146`）每帧 resume 一次生成协程；`wg.draw()`（`:266-355`）用行星着色器绘制球体，支持 WASD/鼠标与 `e/r/t/k/Shift+w` 预览切换（`:160-263`）。完成后按“继续”进入 `game` 场景（`world-loader` 的下一步）。若走 `wl.load_default` 路径，则在 `game` 场景前已完成 `climate-simulation.run`、`plant-simulation.run`、`recalculate-biomes.run`、`province-gen.run`、`resource-gen.run`、`province-movement-cost`、`province-hydration`、`determine-pathfinding-index`、`carrying-capacity`、`spawn-tribes`、`initialize_education`（`sote/game/scenes/world-loader.lua:321-410`）。

### D.2 月度结算 → 地图刷新 → 存档

1. `love.update(dt)`（`main.lua:229`）→ `scene-manager.update`（`scene-manager.lua:46`）→ `gam.update(dt)`（`game.lua:442`）→ `WORLD:tick()`（`world.lua:368-689`）。
2. tick 内：`events_queue` 消费 → `current_tick_in_month` +1 → 若 `settled_provinces_by_identifier[slot]` 非空：植被弛豫 → `prerun` → `employ`/`buildings-updates`/`production-and-consumption`/`upkeep`/`wealth-decay`/`province-infrastructure`/`research`/`recruitment`/`pop-growth` → 王国 AI/建设/宫廷/教育/经济/事件/巡逻 → `decide.run_character`（修改省/王国的库存、价格、人口、建筑、科技等）。
3. 每日 tick 推进 `deferred_actions_queue`（行动到期的 `on_trigger` 修改状态）。
4. `day==31` 时 `month+1`、`current_tick_in_month=0`；若 `month==12` 则 `year+1` + `pop-aging.age` 全部省份；月末若 `OPTIONS.update_map` 为真调用 `game.refresh_map_mode()`（`world.lua:678-681`、`game.lua:2332-2386`）。
5. `refresh_map_mode` 按当前 `gam.map_mode` 的粒度（TILE/PROVINCE/MIXED）创建协程 `update_function`：调用 `dat.recalculation(gam.clicked_tile_id)` 写 `tile.real_r/g/b`（或 `province.center.real_r/g/b`）→ 按省遍历把颜色写入 `tile_color_image_data_temp` 的 FFI 指针（每 1000 格 `yield`）→ `love.graphics.newImage` 新纹理（`game.lua:2533-2642`）。
6. 下一帧 `gam.draw()`（`game.lua:650-800`）把 `tile_color_texture`/`province_color_texture`/`fog_of_war`/`tile_province_id_texture` 等 uniform 发给 `planet_shader` 绘制球体。
7. 存档：主菜单/暂停菜单调用 `scene-manager.transition("world-saver")` → `ws.draw()`（`world-saver.lua:25-30`）创建协程 `bitser.dumpLoveFile_async(DEFINES.world_to_load, WORLD)`，每 1000 个 Tile `yield` 一次返回进度更新加载条；序列化完成后 `clearBuffer()` 并返回 `game` 场景。

### D.3 读档

`wl.load_save()`（`world-loader.lua:470-501`）→ `world.empty()` → `raws.load()` → `bitser-world-loading()`：协程 `bs.loadLoveFile_async(file, WORLD_PROGRESS)` 逐帧推进 `deserialize` 状态机（每 10000 个 Tile 报告进度），完成后 `WORLD = data`；再 `options.load/verify`。随后进入 `game` 场景（`gam.init` 重建着色器、纹理缓存、地图模式缓存并按 `ordered_provinces_list` 重建省份纹理）。

## E. 证据锚点索引（符号 + 路径:行号）

| # | 符号/机制 | 路径:行号 | 说明 |
|---|---|---|---|
| 1 | `VERSION_STRING` | `sote/main.lua:31` | `v0.3.0 (Midgard)` |
| 2 | `PROFILER.start_timer` | `sote/main.lua:61` | 性能打点入口 |
| 3 | `VEGETATION_GROWTH` | `sote/main.lua:96` | 月度植被弛豫率 0.005 |
| 4 | `PRICE_SIGNAL_PER_UNIT` / `_STOCKPILED_UNIT` / `PRICE_DIFFUSION` | `sote/main.lua:97-99` | 价格动态常量 |
| 5 | `bs.registerClass` | `sote/main.lua:101-131` | 存档类注册（Queue+raws+entities） |
| 6 | `love.load` / `love.update` / `love.draw` | `sote/main.lua:138` / `:229` / `:238` | LÖVE 入口 |
| 7 | `love.keypressed`（F9/F12 热重载） | `sote/main.lua:245-280` | 开发热键 |
| 8 | `love.mousepressed` | `sote/main.lua:286` | 输入转发 |
| 9 | `scene_manager.update` | `sote/game/scene-manager.lua:46` | 场景更新转发 |
| 10 | `sote_params` | `sote/libsote/libsote.lua:16-67` | 50 项原版世界生成参数 |
| 11 | `WorldSize` | `sote/libsote/libsote.lua:18` | 生成期六边形尺寸 183 |
| 12 | `sote_vals` | `sote/libsote/libsote.lua:76-86` | DLL 输出字段编码 |
| 13 | `init_mem_reserve` | `sote/libsote/libsote.lua:125-154` | `VirtualAlloc` 固定地址保留 |
| 14 | `libsote.init` | `sote/libsote/libsote.lua:156-185` | Windows 检查 + 加载 DLL |
| 15 | `hex_coord_to_hex_number` | `sote/libsote/libsote.lua:202-213` | 坐标位打包 |
| 16 | `libsote.worldgen_phase01_coro` | `sote/libsote/libsote.lua:318-353` | DLL 任务轮询 |
| 17 | `libsote.generate_world` | `sote/libsote/libsote.lua:355-395` | 逐格取数 |
| 18 | `wg.states` | `sote/libsote/world-generator.lua:4-17` | 生成状态枚举 |
| 19 | `gen_phase_02` | `sote/libsote/world-generator.lua:171-227` | 阶段 02 顺序 |
| 20 | `wg.get_gen_coro` | `sote/libsote/world-generator.lua:242-286` | 生成协程主流程 |
| 21 | `wa.allocate` | `sote/libsote/world-allocator.lua:477-524` | 高德堡网格分配 |
| 22 | `build_neighbors` | `sote/libsote/world-allocator.lua:417-474` | 邻接表构建 |
| 23 | `resolve_index_for_penta` | `sote/libsote/world-allocator.lua:100-116` | 五边形共享索引 |
| 24 | `world:new`（libsote） | `sote/libsote/world.lua:38-111` | 45 个 FFI SoA 数组 |
| 25 | `obj.tile_count` | `sote/libsote/world.lua:46` | `30s²+2` |
| 26 | `world:neighbors_count` | `sote/libsote/world.lua:205-207` | 5 邻/6 邻判定 |
| 27 | `world:get_temperature_for` | `sote/libsote/world.lua:408-410` | 双月线性插值 |
| 28 | `world:true_elevation_for_waterflow` | `sote/libsote/world.lua:432-438` | 陆 elev+ice / 水 elev*0.001+ice |
| 29 | `world:create_elevation_list` | `sote/libsote/world.lua:469-472` | 高程堆排序索引 |
| 30 | `world:create_waterbody` | `sote/libsote/world.lua:500-514` | 水体 id 回收复用 |
| 31 | `fix_elevation` / `pt.run` | `sote/libsote/post-tectonic.lua:5-27` / `:28-32` | 消平等高微扰 |
| 32 | `def.init` | `sote/game/defines.lua:16-23` | 默认 `world_size=410, world_gen=true` |
| 33 | `world.World:new` | `sote/game/entities/world.lua:65-125` | 运行期世界容器 |
| 34 | `climate_grid_size` | `sote/game/entities/world.lua:94` | 256 |
| 35 | `set_settled_province` | `sote/game/entities/world.lua:137-148` | 经度错峰槽登记 |
| 36 | `world.World:tick` | `sote/game/entities/world.lua:368-689` | 单 tick 全流程 |
| 37 | `world.ticks_per_hour` | `sote/game/entities/world.lua:772-773` | 120 / 86400 |
| 38 | `Tile:new` | `sote/game/entities/tile.lua:46-79` | tile 字段初始化 |
| 39 | `Tile:get_neighbor` | `sote/game/entities/tile.lua:187-337` | 立方球跨面邻接 |
| 40 | `Tile:soil_permeability` | `sote/game/entities/tile.lua:437-442` | 质地→渗透率 |
| 41 | `tile.index_to_coords` | `sote/game/entities/tile.lua:458-471` | tile_id → (x,y,f) |
| 42 | `Tile:distance_to` | `sote/game/entities/tile.lua:540-565` | 球面 Vincenty ×6371 |
| 43 | `POP:new` | `sote/game/entities/pop.lua:60-…` | 人口/角色构造 |
| 44 | `giw.run` | `sote/libsote/hydrology/gen-initial-waterbodies.lua:34` | 初始水体 BFS |
| 45 | `dpw.run` | `sote/libsote/hydrology/def-prelim-waterbodies.lua:3-19` | 海洋/湖泊分类 5000 |
| 46 | `waterbody.TYPES` | `sote/libsote/hydrology/waterbody.lua:4-12` | 7 种水体类型 |
| 47 | `process_tile_waterflow` | `sote/libsote/hydrology/calculate-waterflow.lua:51-367` | 单格水量平衡 |
| 48 | `cwf.run` | `sote/libsote/hydrology/calculate-waterflow.lua:489-517` | 水文入口 |
| 49 | `dl.run` | `sote/libsote/hydrology/gen-dynamic-lakes.lua:317-405` | 动态湖泊入口 |
| 50 | `water_flow_from_tile_to_tile` | `sote/libsote/hydrology/gen-dynamic-lakes.lua:47-145` | 前沿配水/建湖 |
| 51 | `manage_expansion_and_drainage` | `sote/libsote/hydrology/gen-dynamic-lakes.lua:171-254` | 湖泊蓄水/溢流/合并 |
| 52 | `rivers.run` | `sote/libsote/hydrology/gen-rivers.lua:517-537` | 河网 10 阶段入口 |
| 53 | `construct_start_locations` | `sote/libsote/hydrology/gen-rivers.lua:41-57` | 河口候选（≥6000） |
| 54 | `process_drainage_basins` | `sote/libsote/hydrology/gen-rivers.lua:59-102` | 上游盆地 BFS |
| 55 | `tag_and_prep_all_tributaries` | `sote/libsote/hydrology/gen-rivers.lua:145-211` | 源头识别 + fork 计数 |
| 56 | `process_tributary` | `sote/libsote/hydrology/gen-rivers.lua:270-294` | 拆支流为独立水体 |
| 57 | `connect_all_waterbodies` | `sote/libsote/hydrology/gen-rivers.lua:353-439` | source/drain 拓扑 |
| 58 | `construct_wetlands` | `sote/libsote/hydrology/gen-rivers.lua:448-515` | 湿地成体 |
| 59 | `create_glacial_start_locations` | `sote/libsote/glaciation/glacial-formation.lua:57-85` | 冰川种子 |
| 60 | `find_distance_of_each_glacier_tile_from_edge` | `sote/libsote/glaciation/glacial-formation.lua:113-171` | 高程惩罚距离扩散 |
| 61 | `process_ice_expansion` | `sote/libsote/glaciation/glacial-formation.lua:218-266` | 冰流转移 |
| 62 | `ice_expansion_loops` | `sote/libsote/glaciation/glacial-formation.lua:268-287` | 25/10 轮迭代 |
| 63 | `set_permanent_ice_variables` | `sote/libsote/glaciation/glacial-formation.lua:289-335` | 冰厚写回 + 化学风化 |
| 64 | `construct_glacial_melt_provinces_and_disperse_silt` | `sote/libsote/glaciation/glacial-formation.lua:504-583` | 融冰省粉砂分配 |
| 65 | `process_age` / `gf.run` | `sote/libsote/glaciation/glacial-formation.lua:600-618` / `:731-793` | 冰川 14 步 |
| 66 | `cull_back_silt_based_on_moisture_and_slope` | `sote/libsote/glaciation/glacial-formation.lua:620-718` | 粉砂四档保留率 |
| 67 | `gpm.run` | `sote/libsote/soils/gen-parent-material.lua:110-120` | 母质风化入口 |
| 68 | `expand_from_tile` / `gvc.run` | `sote/libsote/soils/gen-volcanic-silt.lua:17-57` / `:82-117` | 火山灰 35 轮扩散 |
| 69 | `gsd.run` | `sote/libsote/soils/gen-sand-dunes.lua:284-…` | 沙丘 |
| 70 | `prepare_waterbodies` / `wat.run` | `sote/libsote/soils/weather_alluvial_texture.lua:9-58` / `:96-…` | 河流坡度与下游链 |
| 71 | `gsl.run` | `sote/libsote/soils/gen-sediment-load.lua:255-333` | 有机质/泥沙入口 |
| 72 | `thin_soils` / `gas.run` | `sote/libsote/soils/gen-alluvial-soils.lua:20-37` / `:215-251` | 冲积土入口 |
| 73 | `gbm.run` | `sote/libsote/soils/gen-bias-matrix.lua:50-53` | 占位偏置矩阵（全 1） |
| 74 | `gen.run`（植被） | `sote/game/ecology/plant-simulation.lua:38-500` | 四类植被功能型 |
| 75 | `re.run`（群系） | `sote/game/ecology/recalculate-biomes.lua:3-118` | 有序范围匹配 |
| 76 | `dbm.total_production` / `net_foraging_production` | `sote/game/economy/diet-breadth-model.lua:79-113` / `:116-148` | 生物温度 NPP |
| 77 | `dbm.cultural_foragable_targets` | `sote/game/economy/diet-breadth-model.lua:261-392` | 饮食广度模型 |
| 78 | `de.run` / `de.run_character` | `sote/game/ai/decide.lua:5-54` / `:59-118` | 概率决策链 |
| 79 | `ev.run` | `sote/game/ai/events.lua:4-18` | 自动事件 |
| 80 | `pa.pathfind` | `sote/game/ai/pathfinding.lua:34-118` | 省份图 Dijkstra（线性取最小） |
| 81 | `pro.run` | `sote/game/world-gen/province-gen.lua:71-583` | 省份生成 |
| 82 | `make_new_realm` / `st.run` | `sote/game/world-gen/spawn-tribes.lua:21-131` / `:151-282` | 初始王国与扩张 |
| 83 | `dpi.determine` | `sote/game/world-gen/determine-pathfinding-index.lua:4-28` | 连通域编号 |
| 84 | `ge.run` | `sote/game/world-gen/resource-gen.lua:5-60` | 资源概率放置 |
| 85 | `gam.update` / `gam.draw` | `sote/game/scenes/game.lua:442-495` / `:650-…` | 主更新/渲染 |
| 86 | `gam.refresh_map_mode` | `sote/game/scenes/game.lua:2332-2386` | 地图刷新协程调度 |
| 87 | `gam._refresh_map_mode` | `sote/game/scenes/game.lua:2533-2642` | tile 色写入纹理 |
| 88 | `gam._refresh_provincial_map_mode` | `sote/game/scenes/game.lua:2429-2529` | 省级色写入纹理 |
| 89 | `gam._refresh_fog_of_war` | `sote/game/scenes/game.lua:2644-2694` | 战争迷雾 |
| 90 | `gam.tile_id_to_color_coords` | `sote/game/scenes/game.lua:1846-1877` | tile→图集坐标 |
| 91 | `handle_map_refresh` / `timer_threshold` | `sote/game/scenes/game.lua:421-439` | 帧预算 1/120s |
| 92 | `wg.generate_coro` | `sote/game/scenes/world-gen.lua:90-135` | 生成主协程 |
| 93 | `wg.handle_keyboard_input` | `sote/game/scenes/world-gen.lua:247-263` | 预览键位 |
| 94 | `wl.load_default` | `sote/game/scenes/world-loader.lua:103-415` | PNG 世界导入协议 |
| 95 | `get_ice` 重复读 | `sote/game/scenes/world-loader.lua:296-298` | 疑似 bug（两处都读 ice 图） |
| 96 | `wl.load_maps_from` | `sote/libsote/world-loader.lua:169-232` | libsote→WORLD 搬运 |
| 97 | `wl.dump_maps_from` | `sote/libsote/world-loader.lua:261-…` | 2000×1000 等距导出 |
| 98 | `gen_water_movement_rank` | `sote/libsote/world-loader.lua:21-38` | 流量等级色 |
| 99 | `write_number` / `write_table` / `serialize_value` | `sote/engine/bitser.lua:155` / `:210` / `:318` | bitser 编码 |
| 100 | `deserialize` / `registerClass` | `sote/engine/bitser.lua:544` / `:962-1008` | bitser 解码/类注册 |
| 101 | `mm.set_up_map_modes` | `sote/game/scenes/game/map-modes.lua:18-…` | 44 个地图模式注册 |
| 102 | `pla.get_shader` / `get_face_offset` / `sample_value_from_sphere` | `sote/game/scenes/game/planet-shader.lua:3` / `:48-66` / `:170-184` | 行星着色器关键函数 |
| 103 | `pla.get_planet_mesh` | `sote/game/scenes/game/planet.lua:5-…` | 立方球网格 |
| 104 | `hs.heap_sort_indices_with_lambdas2` | `sote/libsote/heap-sort.lua:111-…` | FFI 索引堆排 |
| 105 | `rand:new` / `pcg_hash` | `sote/libsote/randomness.lua:10-16` / `:75-80` | 可保存 RNG / 确定哈希 |
| 106 | `wgu.permiation_calc` / `true_water_for_tile` | `sote/libsote/world-gen-utils.lua:22-48` / `:87-98` | 土壤水文工具 |
| 107 | `assign_to_rock_layer` | `sote/libsote/rock-layers.lua:45-73` | 基岩归类到 14 层 |
| 108 | `assign_rock_layer_to_tile` | `sote/libsote/gen-rocks.lua:14-20` | PCG 选岩层 |
| 109 | 群系载入顺序 `biomes_load_order` | `sote/game/raws/biomes-loader.lua:429-472` | 42 个群系优先级 |
| 110 | 群系阈值 | `sote/game/raws/biomes-loader.lua:5`、`:57-65`、`:278-280` | arctic/forest/desert 等 |
| 111 | `raws.load` | `sote/game/raws/raws.lua:5-80` | 数据加载顺序与回填 |
| 112 | `Decision` 字段契约 | `sote/game/raws/decisions.lua:9-70` | 决策 schema |
| 113 | 事件模板 | `sote/game/raws/events/template.lua:5-44` | Event schema |
| 114 | 语言音素常量 | `sote/game/entities/language.lua:8-19` | 语言生成参数 |
| 115 | `oi.rainfall_contrib_to_ice_depth` / `calculate_temp_factor_for_retention_mult` | `sote/libsote/glaciation/open-issues.lua:13-15` / `:149-170` | 移植口径隔离 |
| 116 | `oi.lowest_wetland_thresh` | `sote/libsote/soils/open-issues.lua:17-20` | 湿地阈值修正 1500 |
| 117 | `oi.add_sea_ice` / `current_saturation` | `sote/libsote/hydrology/open-issues.lua:10-12` / `:15-18` | 未实现占位 |
| 118 | `test_c2` 黄金值断言 | `sote/libsote/hydrology/test-waterflow.lua:28-50` | 单格水文回归测试 |

## F. 项目专有术语/枚举速查

| 术语/枚举 | 含义 | 出处 |
|---|---|---|
| `WorldState`（`wg.states`） | `idle=0, init=1, phase_01=10, cleanup=11, post_tectonic=12, phase_02=13, constraints_failed=99, error=999, completed=1000` | `libsote/world-generator.lua:4-17` |
| `flow_type` / `cwf.TYPES` | `january=1, july=2, current=3, world_gen=4` | `hydrology/calculate-waterflow.lua:4-9` |
| `waterbody_type` | `ocean=0, sea=1, saltwater_lake=2, freshwater_lake=3, river=4, wetland=5, invalid=6` | `hydrology/waterbody.lua:4-12` |
| `rock.TYPES` | `no_type=0, acid_plutonics=3, sandstone=4, siltstone=5, mudstone=7, limestone=10, limestone_reef=12, basic_volcanics=22, basic_plutonics=23, mixed_volcanics=24, mixed_plutonics=25, acid_volcanics=26, slate=27, marble=28` | `libsote/rock-type.lua:4-18` |
| `AGE_TYPES` | `ice_age=0, game_age=1`（冰川两趟） | `glaciation/glacial-formation.lua:7-10` |
| `ForageResource` | `Water=0, Fruit=1, Grain=2, Game=3, Fungi=4, Shell=5, Fish=6, Wood=7` | `economy/diet-breadth-model.lua:7-16` |
| `ForageActionWord` | 各 JOBTYPE 对应的“行为词”（foraging/farming/…） | `:26-35` |
| `KOPPEN` | 28 个柯本码 + 水/错误：`BWh…EF, W, R` | `climate/koppen.lua:6-37` |
| `Tile` 四级色 | `real_r/g/b`（当前地图模式）、`debug_r/g/b` | `entities/tile.lua:31-39` |
| `MAP_MODE_GRANULARITY` | `TILE` / `PROVINCE` / `MIXED` | `map-modes/utils.lua`（被 `map-modes.lua` 引用） |
| `MAP_MODE_UPDATES_TYPE` | `STATIC` / `DYNAMIC` / `DYNAMIC_PROVINCE_STATIC_TILE` | 同上 |
| `true_elevation` | 供水流/冰川的“有效高程”：陆 `elev+ice`，水 `elev*0.001+ice`，湖/海 `water_level+ice+0.0001` | `libsote/world.lua:432-449` |
| `tile_id` / `coords` | 1 基 tile_id ↔ (x,y,f)，f∈0..5 立方六面 | `entities/tile.lua:458-476` |
| `water_movement` | 单位粗粒度“水量/流量”，与 `distance_to_sea` 同属抽象单位而非 SI | 多处 |
| `settled_province` | 被王国占据并纳入月度更新的省 | `entities/world.lua:137-161` |
| `lineage`：`POP` vs `Character` | 同一类的两种用法：`character_flag` 标个体（角色），否则人口 | `entities/pop.lua:60-80` |
| “Nile”规则 | `water >= 6000` 的河道不蒸发 | `calculate-waterflow.lua:292` |
| `open issues` | 移植期“原版与修正”的隔离模块 | `libsote/*/open-issues.lua` |
| `guardian`/`harmony` | README 声称存在但代码未见实现（原 Unity 生态概念） | `README.md`、第 12 章第 15 条 |

## G. 未验证项与待核验清单

1. `libSOTE.dll` 内部：板块生成、板块运动、热点/火山链、原始地形（山带回转）、原始气候求解（`evaporationConstant` 等 50 个参数如何被使用）——仅能确认参数表与输出字段，**公式不可读**。
2. `drawio` 流程图：`waterflow_01.drawio`、`glacial_formation_01.drawio` 未解码文本，可能含作者原始步骤图。
3. 疑似缺陷（静态推断，未运行）：`calculate-grid-elevation.lua:29/38` 覆盖赋值；`calculate-distance-to-sea.lua:84/92` 邻居重复；`calculate-continentality.lua:46` 死分支；`plant-simulation.lua:155-157` 的 `sand`/`clay` 条件及 `:229/:343` 土层变量；`world-loader.lua:296-298` 重复读 `ice`；`spawn-tribes.lua:142-143` 温度/降水字段混用。需最小复现用例确认。
4. 数值范围与单位：`water_movement`、`sand/silt/clay`（uint16）、`soil_organics`、`mineral_richness` 没有形式化单位说明，本报告按代码注释与用法描述，未做量纲校核。
5. 性能断言（内存 ~120MB、生成耗时、纹理 6MB）为按维度估算，未实测；`PROFILER` 输出未采集。
6. 未通读的玩法/UI 代码：`production-and-consumption.lua`（后 1,100 行）、`raws/events|decisions|effects` 全量条目、`inspectors/*`、`widgets/*`、`ui.lua`、`cpml/*`、`planet-shader.lua` 200 行以后、`planet.lua` 后半、`soils/gen-sand-dunes.lua` 与 `gen-sediment-load.lua` 中段部分分支。
7. 确定性/多人：README 提到的校验和、失步检测、Ocean Currents 静态模型在 Lua 代码中未找到对应实现；需断言为“FOSS 版未包含”还是“在别处”。
8. 存档迁移：未找到版本号/迁移代码；旧档在新字段下的兼容性需以实际文件验证。
9. 外部资料：未访问官方 Wiki、itch 页面、历史 C#/Rust 仓库；所有对比均为仓库内自洽。

## H. 生成阶段输入/输出与数据依赖明细（补充）

| 阶段（函数） | 读取 | 写入/修改 | 借用的暂存区 | 随机源 | 迭代/复杂度特征 |
|---|---|---|---|---|---|
| `gen-rocks.run` | `rock_type`、`plate`、`seed`、`is_land` | `rock_type`（陆地补 acid_volcanics）、`rock_layer` | 无 | `pcg_hash`（确定） | O(tile) |
| `gen-climate.run` → `climate-simulation.run_hex` | `elevation`、`is_land`、经纬度 | 65,536 气候格全部字段；随后 `cache_climate_data` 写 tile 的 `jan_*/jul_*` | 无（Lua 表） | 无 | O(256²) + 6 次平滑 + O(tile) 双线性 |
| `gen-initial-waterbodies`、`def-prelim-waterbodies` | `is_land` | `waterbody_id_by_tile`、`waterbodies`、perimeter、lowest_shore_tile | 无 | 无 | O(水体格 × 6) |
| `waterflow.run(world_gen)` | `elevation/true_elevation`、`is_land`、气候、临时质地 333/334/333 | `water_movement`、`snow`、`soil_moisture`（少量） | `tmp_float_1..4`、`tmp_bool_1` | 无 | O(N log N) 排序 + O(N×6) |
| `gen-parent-material.run` | 气候、`water_movement`、`rock_type`、`elevation`、偏置 `tmp_float_2/3`（=1） | `sand/silt/clay`、`mineral_richness` | 无 | 无 | O(tile) |
| `glacial-formation.run`（冰期 + 现代两趟） | 气候、`true_elevation`、`is_land`、`rock_type`、水体规模、`rng` | `ice`、`ice_age_ice`、`silt`、`mineral_richness` | `tmp_bool_1..2`、`tmp_float_2..5`、`tmp_int_1..4`、`carry_float_1` | `world.rng`（可 align） | 前沿扩散 + 25/10 轮冰流 + 融冰省 BFS（50 环） |
| `gen-dynamic-lakes.run` | 气候降水/湿度、`true_elevation`、`elevation`、水体 | 湖泊水体、`water_level`、`lake_open`、`is_land`、`water_movement` | `tmp_bool_1`、`tmp_float_2/3` | 无 | 多轮前沿推进 + 湖泊循环（每轮 `lake_divisor=20`） |
| `gen-rivers.run` | `water_movement`、`true_elevation`、`ice`、水体、湖出口 | `river/wetland` 水体、`source/drain`、`basin`、`water_movement` 清零 | `tmp_bool_1/2`、`tmp_int_1` | 无 | 10 阶段 BFS/路径行走，O(N log N) 排序 |
| `gen-volcanic-silt.run` | 火山活动格、`slope_retention_factor`、`rock-qualities` | `silt`、`mineral_richness` | `tmp_bool_1`、`tmp_int_1`、`carry_float_1` | `world.rng` | ≤35 轮随机扩散 |
| `gen-sand-dunes.run` | `rock_type`、气候、地形 | `sand`、`mineral_richness` | 多个 `tmp_*` | `world.rng` | 沙丘生长/修剪/扩散 |
| `thinning-silts.run` | `true_water_for_tile` | `silt`、`mineral_richness` | 无 | 无 | O(tile) |
| `gen-bedrock-buffer.run` | `sand/silt/clay/mineral_richness` | 同上（平滑扩散） | `tmp_int_1..4` | 无 | 100 轮 × O(陆地格 × 6) |
| `gen-sediment-load.run` | 气候、`water_movement`、地形、土壤、`soil_organics` | `soil_organics`、`sand/silt/clay`、矿物、水体 load | `tmp_bool_1`、`tmp_float_1..5`、`tmp_int_1..4` | 无 | 前沿多轮（按地形深度） |
| `weather_alluvial_texture.run` | 水体拓扑、`river_slope`、`water_level`（流量）、load | `wb.sand_load/silt_load/...`、`river_slope` | 无 | 无 | 按下游链长排序，O(#水体×#tile) |
| `gen-alluvial-soils.run` | 水体 load、`water_level`、`true_elevation`、`is_land` | `sand/silt/clay/mineral_richness` | `tmp_bool_1/2`、`tmp_float_1..4`、`tmp_int_1/2` | `world.rng` | 每水体 ≤20 环洪水扩张 |
| `recalc_waterflow` | 最终地形/土壤/水体 | `water_movement`、`jan/jul_water_movement`、`soil_moisture` | 同 `calculate-waterflow` | 无 | 3 次全量单趟 + 1 次土壤水 |

**说明**：上表“借用暂存区”一栏是读懂 `libsote` 阶段间隐式依赖的关键——同一个 `tmp_bool_1` 在不同阶段分别表示“未处理”“冰川种子”“已加入边界”“是否融冰格”等完全不同的语义，正确性完全依赖各阶段入口的 `fill_ffi_array` 与管线调用顺序（见 REPORT 第 12 章第 6 条）。

## I. 源码片段摘录（≤30 行/段）

### I.1 气候单格核心（`sote/game/climate/climate-simulation.lua:61-76` 与 `:175-182`）

```lua
local jan_temp_base -- C
local jul_temp_base -- C
local jan_rain_base -- mm
local jul_rain_base -- m
local lat = ut.latitude_degrees(y) -- degrees
local lat_rad = ut.latitude(y)
local hadley_influence = cell.hadley_influence -- 0 - 1
hadley_influence = math.sqrt(math.sqrt(hadley_influence))
local med_influence = cell.med_influence --  0 - 1
local land_in_cell = 1 - cell.water_fraction
local extra_deposit = 0.0
local rain_shadow_drying_impact_multiplier = math.max(0.0, 1.0 - cell.true_rain_shadow)
local itcz_jan_influence = cell.itcz_january * rain_shadow_drying_impact_multiplier -- 0 - 1
local itcz_jul_influence = cell.itcz_july * rain_shadow_drying_impact_multiplier --  0 - 1
-- ...
local cont_dryness = math.sqrt(cell.true_continentality)
jan_rain_base = jan_rain_base * (1.0 - math.min(0.9, cont_dryness))
jul_rain_base = jul_rain_base * (1.0 - math.min(0.9, cont_dryness))
-- For drying out areas based only on distance to sea
jan_rain_base = jan_rain_base * (1.0 - math.min(0.9, math.max(0, (cell.distance_to_sea - 10.0) / 75.0)))
jul_rain_base = jul_rain_base * (1.0 - math.min(0.9, math.max(0, (cell.distance_to_sea - 10.0) / 75.0)))
```

### I.2 湖泊蓄水/溢流核心（`sote/libsote/hydrology/gen-dynamic-lakes.lua:171-199` 摘录）

```lua
local function manage_expansion_and_drainage(wb, water_to_disburse)
	local lowest_shore_ti = wb.lowest_shore_tile
	local true_elevation_for_waterflow = world.true_elevation[lowest_shore_ti]
	local volume_to_fill = (true_elevation_for_waterflow - wb.water_level) * wb:size()
	if water_to_disburse < volume_to_fill then
		wb.water_level = wb.water_level + water_to_disburse / wb:size()
		return 0
	end
	water_to_disburse = water_to_disburse - volume_to_fill
	wb.water_level = true_elevation_for_waterflow
	local body_to_kill = nil
	local has_lower_neigh = false
	for i = 0, world:neighbors_count(lowest_shore_ti) - 1 do
		local nti = world.neighbors[lowest_shore_ti * 6 + i]
		local nwb = world:get_waterbody_by_tile(nti)
		if nwb and nwb.id == wb.id then goto cont_loop3 end
		local elevation_to_check = world.true_elevation[nti]
		if nwb and nwb.id > 0 then
			elevation_to_check = nwb.water_level
			if wb.water_level == nwb.water_level then
				body_to_kill = nwb
			end
		end
		if true_elevation_for_waterflow > elevation_to_check then
			has_lower_neigh = true
		end
		::cont_loop3::
	end
```

### I.3 决策概率链（`sote/game/ai/decide.lua:11-35` 摘录）

```lua
for _, decision in pairs(RAWS_MANAGER.decisions_characters_by_name) do
	local d = decision
	PROFILER:start_timer(d.name)
	if love.math.random() < d.base_probability then
		if d.pretrigger(character) then
			local fails = 0
			while fails < d.ai_targetting_attempts do
				local target, success = d.ai_target(character)
				if success then
					if d.clickable(character, target) then
						local secondary_target, secondary_success = d.ai_secondary_target(character, target)
						if secondary_success then
							if d.available(character, target, secondary_target) then
								if love.math.random() < d.ai_will_do(character, target, secondary_target) then
									d.effect(character, target, secondary_target)
									break
								end
							else goto CONTINUE end
						else goto CONTINUE end
					else goto CONTINUE end
				else goto CONTINUE end
				::CONTINUE::
				fails = fails + 1
			end
		end
	end
	PROFILER:end_timer(d.name)
end
```

## J. 作者注释与自述摘录（避坑证据）

| 注释/自述 | 位置 | 解读 |
|---|---|---|
| “don't ask me why” | `sote/game/climate/calculate-continentality.lua:113` | `true_continentality *= 2/3` 是经验标定，原作者自己也说不清；调整气候时不要把它当物理量 |
| “Don't evaporate big rivers — we don't want to kill our Niles!” | `sote/libsote/hydrology/calculate-waterflow.lua:292` | `>=6000` 的水流不蒸发是刻意的保河规则 |
| “TODO: use an actual min heap” | `sote/game/ai/pathfinding.lua:1` | 省份图 Dijkstra 的取最小仍是线性扫描 |
| “TODO: rewrite to ffi” | `sote/game/economy/production-and-consumption.lua:64` | 经济核心循环尚未迁到 FFI 数组，是运行期性能债 |
| “TODO: this file needs to be split up into smaller, more managable files.” | `sote/game/scenes/game/tile-inspector.lua:1` | UI 检查器巨型文件 |
| “TODO figure out beter way to keep character count lower” | `sote/game/society/pop-growth.lua:97` | 角色（个体 POP）数量膨胀是已知问题 |
| “suspicious, as it does not follow the pattern, but Demian seems to remember it was on purpose, to 'skew toward a specific outcome for silt'” | `sote/libsote/glaciation/glacial-formation.lua:680-682`（约） | 粉砂保留四档公式里有一项故意不按规律 |
| “odd thing to do, wiping out water movement that was calculated in 'calculate-waterflow'” | `sote/libsote/hydrology/open-issues.lua:20-25` | 湖泊扩展前把盐湖/咸水湖的 `water_movement` 清零，破坏了前一阶段结果（作者也困惑） |
| “the formula in the original is overriden by 0, for as yet unknown reasons” | `sote/libsote/hydrology/open-issues.lua:15-18` | `current_saturation` 恒 0，土壤入渗未考虑当前饱和度 |
| “the bias matrix was not finalized by the original author” | `sote/libsote/soils/open-issues.lua:8-10` | `gen-bias-matrix` 是占位函数（全 1），砂/黏偏置恒为中性 |
| “original repeats the previous threshold of 15000, which is probably a copy paste mistake” | `sote/libsote/soils/open-issues.lua:17-20` | `lowest_wetland_thresh` 取 1500（Demian 确认） |
| “the original code happily divides by zero if it chances on a flat piece of terrain” | `sote/libsote/glaciation/glacial-formation.lua:645`（约） | 粉砂坡度保留率对平地做了除零保护 |
| “In order to distinguish between the original comments and the new ones, the original ones are marked with --*” | `sote/libsote/glaciation/glacial-formation.lua:3`、`soils/gen-parent-material.lua:3` | 2024 年移植工作留下了原版注释与移植注释的区分约定 |
| “we want the game to be able to run on Linux”（README 路线图声称 Linux support 已完成） | `README.md`（“Version 0.5 (Alfheim)” 节） | 实际 `libsote.init()` 在非 Windows 直接失败（`sote/libsote/libsote.lua:157-160`），世界生成不可用 |
| “Includes the game part of the project, notably not including the original world generator” | `README.md` 首段 | 与仓库内 `libSOTE.dll` + `libsote/` 生成后处理管线并存不符，精确说法见 REPORT 第 0 章辨析 |
| “Ocean Currents - a static model was implemented for the purposes of world generation, will be revisited and improved in future updates” | `README.md`（“Version 0.2 (Niflheim)” 节） | Lua 版未找到洋流实现，可能仅存在于 C++ DLL 内部 |
| “Abandoned features” 清单 | `README.md`（“Abandoned features” 节） | 多人、Wiki、动物 POP 与迁徙、地图编辑器、边疆、Mac 支持均已放弃 |

## K. 精读文件清单速查（与 READING_LOG.md 对应）

| 文件 | 行数 | 阅读方式 | 主要收获 |
|---|---|---|---|
| `sote/main.lua` | 约 300 | 全文 | 入口、类注册、PROFILER、热键 |
| `sote/libsote/libsote.lua` | 420 | 全文 | 50 项 DLL 参数、FFI 内存保留、任务协议 |
| `sote/libsote/world-generator.lua` | 286 | 全文 | 阶段状态机、phase_02 顺序、CSV 覆盖 |
| `sote/libsote/world-allocator.lua` | 524 | 全文（分两段） | 高德堡多面体分配与邻接 |
| `sote/libsote/world.lua` | 760 | 全文 | SoA 字段表、高程排序、水体系接口 |
| `sote/libsote/post-tectonic.lua` | 32 | 全文 | 等高微扰消平 |
| `sote/game/scenes/world-gen.lua` | 420 | 全文 | 生成协程、预览键位、地图模式刷新 |
| `sote/game/scenes/world-loader.lua` | 501 | 全文（两段） | 四种加载路径、default PNG 协议 |
| `sote/game/entities/world.lua` | 775 | 全文（多段 Read） | 运行期容器、tick 分层、经度错峰 |
| `sote/game/entities/tile.lua` | 587 | 全文（多段 Read） | Tile 字段、立方球跨面邻接、球面距离 |
| `sote/game/climate/climate-simulation.lua` | 286 | 全文 | 气候合成公式与常量 |
| `sote/game/climate/utils.lua` | 196 | 全文 | 格网索引、经纬度、双线性采样与高程递减 |
| `sote/game/climate/calculate-continentality.lua` | 118 | 全文 | 双向扫描大陆度/雨影 |
| `sote/game/climate/calculate-distance-to-sea.lua` | 102 | 全文 | 多源 BFS 距海 |
| `sote/game/climate/calculate-saldo-based-zones.lua` | 68 | 全文 | 经向带移动 |
| `sote/game/climate/post-process-tile-data.lua` | 65 | 全文 | 5 点平滑、Hadley 抑制 |
| `sote/game/climate/koppen.lua` | 194 | 全文 | 两季柯本分类 |
| `sote/libsote/hydrology/calculate-waterflow.lua` | 522 | 全文 | 单格水量平衡、蒸发、汇流、土壤水 |
| `sote/libsote/hydrology/gen-dynamic-lakes.lua` | 428 | 全文 | 湖泊蓄水/溢流/合并 |
| `sote/libsote/hydrology/gen-rivers.lua` | 575 | 全文 | 河网 10 阶段 |
| `sote/libsote/hydrology/waterbody.lua` | 约 150 | 全文 | 水体类型与字段 |
| `sote/libsote/hydrology/gen-initial-waterbodies.lua`、`def-prelim-waterbodies.lua` | 约 40 / 18 | 全文 | 初始水体与分类 |
| `sote/libsote/glaciation/glacial-formation.lua` | 793 | 全文（三段） | 冰川两趟过程与粉砂保留 |
| `sote/libsote/glaciation/open-issues.lua` | 170 | 全文（两段） | 移植口径与温度档 |
| `sote/game/ecology/plant-simulation.lua` | 577 | 全文（两段） | 植被功能型乘子模型 |
| `sote/game/ecology/recalculate-biomes.lua` | 约 135 | 全文 | 群系有序匹配 |
| `sote/game/economy/diet-breadth-model.lua` | 393 | 全文（两段） | NPP、觅食资源、饮食广度模型 |
| `sote/game/ai/decide.lua`、`events.lua`、`pathfinding.lua` | 118 / 18 / 118 | 全文 | 概率决策链、自动事件、Dijkstra |
| `sote/game/world-gen/province-gen.lua`、`spawn-tribes.lua` | 586 / 约 290 | 全文（两段） | 省份生成、初始部落与扩张 |
| `sote/libsote/soils/gen-parent-material.lua`、`gen-sediment-load.lua`、`gen-alluvial-soils.lua` | 159 / 354 / 268 | 全文（分段） | 母质风化、泥沙搬运、冲积土 |
| `sote/libsote/soils/gen-bias-matrix.lua`、`thinning-silts.lua`、`gen-bedrock-buffer.lua`、`weather_alluvial_texture.lua`、`gen-volcanic-silt.lua`、`gen-sand-dunes.lua` | 70 / 30 / 98 / 135 / 118 / 373 | 全文或前 90 行 + 函数表 | 土壤各辅助阶段 |
| `sote/engine/bitser.lua` | 1018 | 分段 Read（编码/解码/API） | 类型标签、共享引用、协程分帧、类注册 |
| `sote/game/scenes/game.lua` | 2696 | 关键段 Read（init/update/draw/间隙/刷新） | 帧预算、加速、渲染、地图模式刷新 |
| `sote/game/scenes/game/planet-shader.lua`、`planet.lua`、`map-modes.lua` | 783 / 约 300 / 428 | 前 200 行 + 关键函数；注册表全文 | 行星着色器、网格、44 个地图模式 |
| `sote/game/raws/biomes-loader.lua`、`raws.lua`、`decisions.lua`、`events/template.lua` | 475 / 约 80 / 约 430 / 约 45 | 全文或字段契约段 | 数据驱动范式 |
| `sote/libsote/world-gen-utils.lua`、`heap-sort.lua`、`randomness.lua`、`rock-qualities.lua`、`rock-layers.lua`、`gen-rocks.lua` | 约 140 / 约 160 / 约 80 / 约 130 / 95 / 约 35 | 全文或函数段 | 公共工具、排序、RNG、岩石特性 |

