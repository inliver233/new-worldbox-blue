# 18-cataclysm-dda 附录（APPENDIX）

> 配套 `REPORT.md` 与 `ESSENCE.md` 使用；所有锚点均相对 `repos/18-cataclysm-dda/`。证据核验日期：2026-12-17，commit `45f787bc50ace164ddb579be5caafea398881d56`。

## A. 核心数据结构字段表

### A.1 `submap`（局部数据块，`src/submap.h`）

| 字段/类型 | 语义 | 布局与容器选型 | 锚点 |
|---|---|---|---|
| `std::unique_ptr<maptile_soa> m` | 非同质地形的 SoA 覆写层，空表示 uniform | 懒分配，写时 `ensure_nonuniform()` | `src/submap.h:83-92`、`:293-295` |
| `maptile_soa::ter/frn` | 12×12 地形/家具 ID | 并行数组（SoA），按 `SEEX*SEEY` 索引 | `src/submap.h:62-72` |
| `maptile_soa::lum` | 发光/照明相关计数（uint8） | 紧凑字节数组 | `src/submap.h:62-72` |
| `maptile_soa::itm` | 每格物品列表 | `cata::colony<item>`（稳定地址、批量分配） | `src/submap.h:62-72` |
| `maptile_soa::fld/trp/rad` | 字段、陷阱、辐射 | 每格一个值 | `src/submap.h:62-72` |
| `active_item_cache active_items` | 本块活动物品索引 | 按处理速度分桶链表 | `src/submap.h:308` |
| `std::vector<std::unique_ptr<vehicle>> vehicles` | 本块车辆 | 拥有指针列表 | `submap.h` 车辆区段 |
| `partial_constructions` | 未完成建造 | map/映射 | `submap.h` 景区段 |
| `last_touched` / `player_adjusted_map` | 上次激活时间与玩家改动标记 | 时间点/布尔 | `src/submap.h` |
| `temperature_mod` / `original_terrain` | 温度修正、原始地形（用于恢复/转换） | 数组/可选 | `submap.h` |
| `static constexpr int elements = SEEX * SEEY` | 每块 tile 数量 | 编译期常量 144 | `src/submap.h` |

### A.2 `submap_map_t` 与 `MAPBUFFER`（`src/mapbuffer.h`）

| 字段/类型 | 语义 | 选型原因 | 锚点 |
|---|---|---|---|
| `std::map<tripoint_abs_sm, std::unique_ptr<submap>> submaps` | 已加载 submap 缓存 | 有序 map 便于遍历/保存时按区域分组；`unique_ptr` 拥有且地址稳定 | `src/mapbuffer.h:92` |
| `lookup_submap(p)` | 查 cache，未命中则 `unserialize_submaps` 读 quad | 懒加载 | `src/mapbuffer.h:62`、`src/mapbuffer.cpp:114-138` |
| `save_quad(dir, path, om_addr, ...)` | 以 OMT 为单位的 2×2 submap 四联保存 | 一个 OMT 的 4 块共用文件，减少小文件 | `src/mapbuffer.h:88`、`src/mapbuffer.cpp:233` |
| `quad_file_name(om_addr)` | `x.y.z.map` 文件名 | 与 overmap 坐标一一对应 | `src/mapbuffer.cpp:44` |
| `unserialize_submaps(p)` | 读 quad 文件并反序列化 4 块 | 按需从磁盘恢复 | `src/mapbuffer.cpp:365` |
| `remove_submap` 警告 | 删除仍被使用 submap 会崩溃 | 生命周期纪律，未用共享指针 | `src/mapbuffer.h:82-84` |

### A.3 `level_cache` 与缓存 generation（`src/level_cache.h`）

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `lm` / `sun_lm` | 亮度数组 | 当前光照与日光层 | `src/level_cache.h:30-105` |
| `light_color_cache` / `light_source_buffer` | 颜色与光源缓冲 | 3×3 模糊与分块投射 | 同上 |
| `outside_cache` / `floor_cache` | 室外/地板 bool 数组 | 房间、屋顶、Z 连接判定 | 同上 |
| `transparency_cache` | 透明度数组 | 视野与光照共用 | `src/level_cache.h:60` |
| `sight_cache` / `vision_transparency_cache` | 视线缓存 | 避免重复射线 | 同上 |
| `seen_cache` / `camera_cache` / `visibility_cache` | 已见/相机/可见性 | 渲染与 AI 视野 | `src/level_cache.h:101` |
| `map_memory` | 位图/记录 | 记忆地形 | `src/level_cache.h` |
| `field_cache` | 字段存在缓存 | 字段查询加速 | 同上 |
| `sight_revision`、`geometry_revision`、`field_revision`、`lightmap_generation`、`sun_revision`、`visibility_generation` | `uint64_t` | 各类输入版本号，变化才重建 | `src/level_cache.h:135-165` |
| `vehicle_list` / `zone_vehicles` | 集合 | 本层车辆/区域车辆索引 | `src/level_cache.h:110-196` |

### A.4 `horde_entity` 与 `horde_map`（宏观怪物代理）

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `destination` | `tripoint_abs_ms` | 追踪目标（绝对坐标） | `src/horde_entity.h:18-45` |
| `tracking_intensity` | `int` | 追踪强度，>0 时向目的地移动 | 同上 |
| `last_processed` | `time_point` | 上次更新时间（节流/离线） | 同上 |
| `moves` | `int` | 宏观移动力累计，达到 100 执行一步 | 同上 |
| `type_id` | `mtype_int_id` | 怪物类型整数 ID | 同上 |
| `monster_data` | `std::unique_ptr<monster>` | 仅在曾物化时保存完整怪物状态 | 同上 |
| `horde_map` 四桶 | 嵌套 `unordered_map<tripoint_om_sm, unordered_map<tripoint_abs_ms, horde_entity>>` | 按 active/idle/dormant/immobile 分桶以降低日常遍历成本 | `src/horde_map.h:39-51` |

### A.5 `item_location` / `item`（物品与句柄）

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `item_location::type` | `enum class` | invalid/character/map/vehicle/container/crafting_inventory | `src/item_location.h:51-59` |
| `item_location::ptr` | `std::shared_ptr<impl>` | 定位实现（路径/母对象），可序列化 | `src/item_location.h:48-237` |
| `item::type` | `const itype*` | 静态定义指针（工厂数据） | `src/item.h:3571` |
| `item::contents` | `item_contents` | 容器/口袋树 | `src/item.h:3578` |
| `item::craft_data_` | `cata::value_ptr<craft_data>` | 仅制作中物品持有的扩展数据 | `src/item.h:3620-3698` |
| `item::energy` | `units::energy` | 电池等储能（mJ 量纲） | `src/item.h:3702` |
| `item::last_temp_check` | `time_point` | 温度脏检查时间 | `src/item.h:3753` |
| `item::anchor` / safe_reference | lazy 引用锚点 | 防悬空引用 | `src/item.h:242`、`:3597`、`:1619` |
| 热字段（tags/vars/techniques 等） | `cata::heap` | 不常用字段堆分配 | `src/item.h:3597` 附近 |

### A.6 `activity_actor` 与 `player_activity`

| 字段/方法 | 类型/签名 | 语义 | 锚点 |
|---|---|---|---|
| `activity_actor` 接口 | `start/do_turn/finish/canceled/clone/serialize/deserialize` | 动作逻辑多态对象 | `src/activity_actor.h:18-162` |
| `player_activity::actor` | `clone_ptr<activity_actor>` | 具体动作实例 | `src/player_activity.h:33-88` |
| `type` / `moves_total` / `moves_left` / `flags` | 基础类型 | 元数据、剩余移动力、标志 | 同上 |
| deprecated 字段 | `index/position/name/targets/values/...` | 旧式通用载荷，逐步淘汰 | `src/player_activity.h:54-73` |
| `activity_type` | JSON 定义 | `based_on=TIME/SPEED/NEITHER`、interruptable、multi_activity、EOC 等 | `src/activity_type.h:20-122` |
| `deserialize_functions` | `unordered_map<string, function>` | 读档按类型名恢复 actor | `src/activity_actor.cpp:15905`、`:16061` |

### A.7 `vpart_info` / `vehicle` 渲染与物理字段

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `vpart_info::flags` / `bitflags` | `set<string>` + `bitset<NUM_VPFLAGS>` | 字符串标志 + 高频位标志 | `src/veh_type.h:60-127`、`:358-362` |
| `install_reqs/removal_reqs/repair_reqs` | `vector<pair<requirement_id,int>>` | 需求及倍率 | `src/veh_type.h:364-367` |
| `epower/energy_consumption/power` | `units::power` | 发电、最大功率能耗、输出/消耗 | `src/veh_type.h:456-472` |
| `location` | `vpart_location_id` | 占用的载具槽位 | `src/veh_type.h:447-448` |
| `vehicle_prototype::parts` / `blueprint` | `vector<part_def>` / `shared_ptr_fast<vehicle>` | 原型定义与 finalize 后共享蓝图 | `src/veh_type.h:523-569` |
| `vehicle::parts` / `engines` / `wheelcache` | `vector<vehicle_part>` / `vector<int>` | 运行时部件与索引缓存 | `src/vehicle.h:2377-2607` |
| `mass_cache` / `velocity` / `face` / `move` | 缓存质量、百分之一 mph、朝向/移动方向 | 物理与渲染 | 同上 |
| `vehicle_part::mount/precalc/hp/base/items/tools` | 点/数组/物品/colony | 每部件状态 | `src/vehicle.h:262` 起 |

### A.8 角色、体温与需求（`src/character_body.cpp`、`src/character_health.cpp`、`src/bodypart.h`）

| 字段/常量 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `bodypart::hp_cur/hp_max` | `int` | 部位血量 | `src/bodypart.h:454-455` |
| `wetness` / `temp_cur` / `temp_conv` | `int` / `units::temperature` | 湿润与当前/收敛温度 | `src/bodypart.h:457-459` |
| `frostbite_timer` | `int` | 冻伤计时 | `src/bodypart.h:460` |
| `encum_data` / `mut_drench` / `wounds` | 结构/数组/向量 | 包袱、变异雨水耐受、伤口 | `src/bodypart.h:466-470` |
| `body_part_type::sub_parts/main_part/connected_to/opposite_part` | ID/列表 | 亚部位、主部位、连接与对侧关系 | `src/bodypart.h:198-230` |
| `effects_on_hit` | `vector<bp_onhit_effect>` | 受伤触发的效果与阈值/缩放 | `src/bodypart.h:149-186` |
| `update_body` 频率 | 函数 | 逐回合快变量、5min/30min/12h/1min/每日慢变量 | `src/character_body.cpp:236-390` |
| `update_bodytemp` 环境基准 | 19℃ 醒 / 31℃ 睡 | 收敛目标与修正项 | `src/character_body.cpp:418-808` |
| `get_sick` 疾病稀有度 | 公式 | `2^(lifestyle/50)+2+env_resist^0.3` | `src/character_health.cpp:1849-1907` |

## B. 关键常量与参数表

| 名称 | 值 | 位置 | 用途 |
|---|---|---|---|
| `MAPSIZE` | 11 | `src/map_scale_constants.h:11` | 现实气泡边长（submap 数） |
| `HALF_MAPSIZE` | 5 | `:12` | 半径 |
| `SEEX` / `SEEY` | 12 / 12 | `:16-17` | 单个 submap 的格数 |
| `MAPSIZE_X` / `MAPSIZE_Y` | 132 / 132 | `:19-20` | 气泡格数 |
| `MAX_VIEW_DISTANCE` | 60 | `:27` | 最大视距与光照范围基准 |
| `RANGE_HARD_CAP` | 60 | `:30` | 射程硬上限 |
| `OMAPX` / `OMAPY` | 180 / 180 | `:37-38` | 单个 overmap 的 OMT 数 |
| `SEG_SIZE` | 32 | `:41` | mapbuffer 目录分段大小 |
| `MM_REG_SIZE` | 8 | `:44` | 地图记忆区域尺寸 |
| `OVERMAP_DEPTH` / `OVERMAP_HEIGHT` | 10 / 10 | `:47-49` | 地下与地上层数 |
| `OVERMAP_LAYERS` | 21 | `:51` | 层总数（1 地面 + 10 + 10） |
| 1 回合 | 1 秒；100 moves | `src/do_turn.cpp:554`、`src/calendar.h:165-290` | 时间与移动力换算 |
| `LIGHT_TRANSPARENCY_OPEN_AIR` | `2.3 / MAX_VIEW_DISTANCE` | `src/lightmap.h:45` | 空气透明度衰减系数 |
| `LIGHT_AMBIENT_LOW` 等 | 3.5/3.7/5/10（在场阈值，参见 `lightmap.h`） | `src/lightmap.h` | 光照档位阈值 |
| 光照缓冲块 | 12×12（对比 92,160 vs 7,680 条射线） | `src/lightmap.cpp:864-865` | 光源投射优化 |
| `item::processing_speed` 食物/尸体 | 600 回合 | `src/item.cpp:4225-4241` | 活动物品处理频率 |
| 活动物品轮转 | 每桶取 `ceil(size/speed)` | `src/active_item_cache.cpp:115-142` | 降低每回合检查量 |
| `SCENT_MAP_Z_REACH` | 1 | `src/scent_map.h:21` | 气味跨 Z 传播半径 |
| 气味扩散 | `diffusivity=100`（×1000 定点），3×3 两次求和，停更 1000 回合 | `src/scent_map.cpp:169-260` | 气味场更新 |
| 声音信号 | `ceil(vol/SEEX)`，钳制 8..180，最小 60 | `src/sounds.cpp:448-471` | horde 吸引信号 |
| horde 步进成本 | 100 moves | `src/overmap.cpp:1559-1658` | 宏观怪物移动 |
| horde 兴趣范围 | 初始最低 30，最小 15 最大 100 | `src/overmap.cpp:1748-1805`、`mongroup.h` | 追踪强度 |
| 怪物规划节流 | `max_turns_for_rate_limiting=1800`、`max_turns_to_skip=600` | `src/monmove.cpp:558` 起 | 可达性查询限频 |
| 体温档位 | 28/31/34/37/40/43/46℃ | `src/weather.h:32-47` | 寒冷/炎热状态映射 |
| 体温阈值 delta | 1℃ | `src/weather.h:47` | 状态切换滞后 |
| 湿润阈值 | 0.3 / 0.6（`weather.h`） | `src/weather.h` | 潮湿/湿透 |
| 环境温和基准 | 19℃ 醒 / 31℃ 睡 | `src/character_body.cpp:418-808` | 体温收敛目标 |
| 体温收敛 | `1 - exp(-0.002)` 每回合 | `src/character_body.cpp:418-808` | 指数一阶响应 |
| 饥饿体温惩罚 | `4 * min(met_rate,1) - 4` ℃ | `src/character_body.cpp:418-808` | 饥饿降温 |
| 日光增温 | 最高 +3℃ | 同上 | 日照修正 |
| 慢性更新 | 5min 需求/30min 健康/12h 睡眠/1min 循环/每日 | `src/character_body.cpp:236-390` | 多时间尺度 |
| `update_health` | 每日累计，7 日均值成 lifestyle | `src/character_health.cpp:1262-1290` | 慢健康 |
| 疾病基础概率 | 约 3 次感冒/流感每年；潜伏 18–36h | `src/character_health.cpp:1849-1907` | 疾病模型 |
| 存档版本 | 40 | `src/savegame.cpp:84` | 读档迁移闸门 |
| 寻路搜索包围盒 | 原路径外扩 `pad=16` | `src/pathfinding.cpp:503-740` | A* 范围 |
| 寻路附加成本 | 陷阱/危险场 500 | 同上 | 代价函数 |
| 拖车状态空间 | `(pos, grab_dir)` 9 方向 | `src/pathfinding.cpp:933` | route_with_grab |
| 车辆打滑因子 | `1 + 24*|sin(face - move)|` | `src/vehicle_move.cpp:133-134` | 滚阻放大 |
| 车辆制动 | 20 mph/s；厚冰 ×0.25 | `src/vehicle_move.cpp:462` | 物理 |
| 载具安装、拆解时间 | `install_moves=1h`、`repair_moves=1h`、`removal_moves=-1s(默认半安装)` | `src/veh_type.h:474-479` | 活动耗时 |
| 配方批量 logistic | 缩放 `rsize/6`；线性 `reps*offset+batch*(time-offset)` | `src/recipe.cpp:166-190` | 批量折扣 |
| 助手速度系数 | 0.75（少）/ 0.60（多） | `src/recipe.cpp:190-255` | 制作加速 |
| 时钟/移动 | `to_moves = turns*100` | `src/calendar.h:165-290` | 统一计费 |

## C. 核心算法伪代码与公式

### C.1 现实气泡滑动（`map::shift` / `map::loadn`）

```
shift(delta_sm):
    # 1) 卸载离开边缘：写回活动物品/车辆缓存等
    for edge in leaving_edges(delta_sm): unload_and_store(edge)
    abs_sub += delta_sm
    shift_traps(); clear_vehicle_caches(); shift_bitset_caches()
    copy_interior_grids(delta_sm)            # 复用已有 grid
    for z in [-10..10]: loadn(new_edge(z))   # 只为新边缘加载
    rebuild_vehicle_cache(); actualize(new_grids)

loadn(grid, update_vehicles):
    if !all_four_submaps_exist_across_all_z(grid):
        smallmap = generate(grid)            # 2x2 x 21 层生成
        swap_with_smallmap(smallmap)
    for z: pull submap from MAPBUFFER; temp_phase_change(); mark caches dirty
```
锚点：`src/map.cpp:915-1042`、`src/map.cpp:1133-1247`、`src/map.cpp:1253`。

### C.2 光照投射与衰减（`apply_light_ray` / `generate_lightmap`）

```
for block in 12x12 blocks:
    sources = collect_light_sources_reaching(block)
    for src in sources:
        throw_ray(src):
            trans = 0
            for distance = 1..max:
                tile = step(ray)
                trans = cumulative_average_transparency(trans, tile)
                if tile.opaque: break
                lm_val = luminance / (fastexp(trans * distance) * distance)
                add_light(tile, lm_val)
blur_3x3(lightmap)
```
公式：`LIGHT_TRANSPARENCY_OPEN_AIR = 2.3 / MAX_VIEW_DISTANCE`；`LIGHT_RANGE(b) = int(-log(LIGHT_AMBIENT_LOW / b) / LIGHT_TRANSPARENCY_OPEN_AIR)`（`src/lightmap.h:45-56`）；衰减见 `src/lightmap.cpp:1843-1932`；分块对比见 `src/lightmap.cpp:864-865`。

### C.3 活动物品轮转（`active_item_cache::get_for_processing`）

```
for (speed, bucket_list) in active_items:
    k = ceil(size(bucket_list) / speed)
    for i in 1..k:
        ref = bucket_list.front(); bucket_list.pop_front(); bucket_list.push_back(ref)
        out.push(ref)
return out
```
锚点：`src/active_item_cache.h:53-100`、`src/active_item_cache.cpp:115-142`、`src/item.cpp:4225-4241`。

### C.4 配方批量时间（`batch_savings::apply` / `recipe::batch_time`）

```
linear:  t = reps * offset + batch * (time - offset)
logistic: let x = i - rsize/2, scale = rsize/6
          factor(x) = 1 - rscale * ((2 / (1 + exp(-x/scale))) - 1)
          t = sum_{i=1..batch} time * factor(i)
```
`recipe::batch_time` 再乘熟练度、除以工具速度系数、按助手数乘 0.75/0.60，并保证不低于单件基础时间。锚点：`src/recipe.cpp:166-255`。

### C.5 寻路（`map::route` / `route_with_grab`）

```
route(from, target, settings):
    if straight_line_clear(from, target): return straight_route(...)
    if rl_dist(from, target) > settings.max_dist: return {}
    box = bbox(from, target) padded by 16
    push (from, g=0); while pq not empty:
        cur = pop_min(f)                    # f = g + 2 * rl_dist(cur, target)
        if cur == target: reconstruct_with_jump_check()
        for dir in 8 neighbors (+ stairs vertical steps):
            extra = pass_cost(tile) + avoid_cost(tile)   # traps/fields=500, sharp=INF
            if extra == INF: continue
            ng = g + step_cost + open/trap costs + (diagonal ? 1 : 0)
            relax cur -> neighbor
```
锚点：`src/pathfinding.cpp:252`、`:503-740`、`:933`；flags 定义在 `src/pathfinding.h:22`、`:57`、`:143`。

### C.6 体温指数收敛

```
target = ambient_norm(19C awake / 31C asleep)
       + hunger_term(4 * min(met_rate, 1) - 4)
       + sleep_penalty + sunlight(up to +3C) + BMI_term
       + homeostasis + windchill/water_temp adjustments
temp_conv = target
temp_cur += (temp_conv - temp_cur) * (1 - exp(-0.002))
state = bucket(temp_cur, 28/31/34/37/40/43/46C)
```
锚点：`src/character_body.cpp:418-808`、`src/weather.h:32-47`。

### C.7 气味扩散（`scent_map::update`）

```
if turns_since_last_change > 1000: return       # 停更
for pass in {Y, X}:
    for each cell:
        sum = cell + neighbors; average with diffusivity=100 (fixed-point x1000)
        if cell.blocks_scent: value = 0
        if cell.reduces_scent: value = value * 20% diffusion
commit back
```
锚点：`src/scent_map.cpp:169-260`、`src/scent_map.h:21`。

## D. 端到端调用链：玩家在现实气泡内移动并引发世界更新

1. **入口**：`main`（`src/main.cpp:900`）→ `run_game_loop`（`:872`）→ `while(!g->do_turn()){}`（`:884`，`g->do_turn` 返回是否退出）。
2. **回合开始**：`game::do_turn`（`src/do_turn.cpp:537`）→ `calendar::turn += 1_turns`（`:554`）→ 清天气缓存（`:562-563`）→ 定时事件（`:569-571`）→ `mission::process_all()`（`:575`）→ 每日 `overmap_buffer.process_mongroups()`（`:596-598`）→ 每回合 `overmap_buffer.move_hordes()`（`:600-601`）→ `u.update_body()`（`:610-613`）→ `weather.update_weather()`（`:623-626`）→ 光照重置/标脏（`:628-629`）→ `u.process_activity()`（`:633-634`）。
3. **输入与动作**：玩家输入循环（`:657-708`）→ `handle_action`（`src/handle_action.cpp:3183`）产生动作或活动；活动进入 `player_activity::do_turn`（`src/player_activity.cpp:206`）→ `craft_activity_actor::do_turn` 等（`src/activity_actor.cpp:7043`）。
4. **移动与气泡切换**：移动动作最终调用 `map::shift`（`src/map.cpp:915-1042`）→ 新边缘 `map::loadn`（`:1133-1247`）→ 必要时 `map::generate` 生成 2×2×21 OMT → 从 `MAPBUFFER.lookup_submap`（`src/mapbuffer.cpp:114-138` 或 `unserialize_submaps` `:365`）取块 → `map::actualize`（`src/map.cpp:1253`）补算离线活动物品/字段/生长。
5. **缓存重建**：`m.build_map_cache(levz, true)`（`src/do_turn.cpp:786-792`，实现 `src/map_cache.cpp:209`）→ 光照/视野/可见性 generation 检查与重建 → `generate_lightmap`（`src/lightmap.cpp:581`）/`build_seen_cache`（`:1391`）。
6. **生物与玩家更新**：`monmove()`（`src/do_turn.cpp:793-797`）遍历 `g->all_monsters()` → `critter.process_turn()` → `plan(); move(); process_triggers()`（`:332-428`）；`u.process_turn()`（`:809-813`）→ `update_bodytemp`/`update_body_wetness`/morale（`:826-847`）；怪物离屏由 `despawn_nonlocal_monsters`（`game.cpp` 约 `:10454-10467`）交回 `overmapbuffer` 迁移为 horde/mongroup。
7. **表现层**：输入前 `ui_manager::redraw()`（`src/do_turn.cpp:676-680`）→ `ui_adaptor::redraw`（`src/ui_manager.cpp:370-470`）仅重绘失效区域 → `cata_tiles::draw`（`src/cata_tiles.cpp:591-700`）读取 `level_cache`/`map_memory` 绘制。
8. **存档**：`game::save()`（`src/game_io.cpp:734`）→ `save_maps`（`:586`）→ `this.save`、`overmap_buffer.save`、`MAPBUFFER.save`（quad 文件）→ `save_player_data`（`:601`）→ `game::serialize_json`（`src/savegame.cpp:96`）。

## E. 证据锚点索引（符号 + 路径:行号，≥30 条）

| # | 符号/主题 | 路径:行号 |
|---:|---|---|
| 1 | `MAPSIZE`/`SEEX`/`OMAPX`/`OVERMAP_LAYERS` | `src/map_scale_constants.h:11-51` |
| 2 | `run_game_loop` / `while( !g->do_turn() )` | `src/main.cpp:872-884` |
| 3 | `main` | `src/main.cpp:900` |
| 4 | `game::do_turn` | `src/do_turn.cpp:537` |
| 5 | `game::process_npc_turn` | `src/do_turn.cpp:278-328` |
| 6 | `game::monmove` | `src/do_turn.cpp:332-428` |
| 7 | `map::shift` | `src/map.cpp:915` |
| 8 | `map::loadn` | `src/map.cpp:1133` |
| 9 | `map::actualize` | `src/map.cpp:1253` |
| 10 | `map::sees` | `src/map_visibility.cpp:213` |
| 11 | `map::build_map_cache` | `src/map_cache.cpp:209` |
| 12 | `map::update_visibility_cache` | `src/map_cache.cpp:82` |
| 13 | `maptile_soa` | `src/submap.h:62-72` |
| 14 | `submap::ensure_nonuniform` / `is_uniform` | `src/submap.h:83-92`、`:293-295` |
| 15 | `mapbuffer::lookup_submap` / `unserialize_submaps` | `src/mapbuffer.cpp:114`、`:365` |
| 16 | `mapbuffer::save_quad` | `src/mapbuffer.cpp:233` |
| 17 | `mapbuffer::submaps` | `src/mapbuffer.h:92` |
| 18 | `level_cache::visibility_generation` 等 | `src/level_cache.h:135-165` |
| 19 | `LIGHT_TRANSPARENCY_OPEN_AIR` / `LIGHT_RANGE` | `src/lightmap.h:45-56` |
| 20 | `generate_lightmap` | `src/lightmap.cpp:581` |
| 21 | `build_seen_cache` | `src/lightmap.cpp:1391` |
| 22 | `apply_light_ray` | `src/lightmap.cpp:1843-1932` |
| 23 | `overmap::generate` | `src/overmap.cpp:925` |
| 24 | `overmap::move_hordes` | `src/overmap.cpp:1559` |
| 25 | `overmap::signal_hordes` | `src/overmap.cpp:1748` |
| 26 | `overmap::place_mongroups` | `src/overmap.cpp:3444` |
| 27 | `overmapbuffer::get` / `process_mongroups` / `move_hordes` | `src/overmapbuffer.cpp:101`、`:703`、`:713` |
| 28 | `overmapbuffer::spawn_monster` / `despawn_monster` | `src/overmapbuffer.cpp:2133`、`:2197` |
| 29 | `horde_entity` | `src/horde_entity.h:18-45` |
| 30 | `horde_map` 四桶 | `src/horde_map.h:39-51` |
| 31 | `map_data_summary` | `src/overmap_map_data_cache.h:32-49` |
| 32 | `active_item_cache::get_for_processing` | `src/active_item_cache.h:83-90`、`src/active_item_cache.cpp:115` |
| 33 | `item::processing_speed` | `src/item.cpp:4225-4241` |
| 34 | `map::process_items` / `process_items_in_submap` | `src/map_items.cpp:1102-1270` |
| 35 | `item_location` | `src/item_location.h:48-237` |
| 36 | `item::craft_data` / `energy` | `src/item.h:3620-3702` |
| 37 | `item_factory` `MIGRATION` | `src/item_factory.cpp:4674-4835` |
| 38 | `scent_map::update` | `src/scent_map.cpp:169-260` |
| 39 | `sounds::cluster_sounds` / `get_signal_for_hordes` | `src/sounds.cpp:377-471` |
| 40 | `Character::update_body` / `update_bodytemp` / `update_body_wetness` | `src/character_body.cpp:126-808` |
| 41 | `Character::update_needs` / `calc_needs_rates` / `get_sick` | `src/character_health.cpp:1422-1555`、`:1849-1907` |
| 42 | `body_part` / `body_part_type` | `src/bodypart.h:54-97`、`:198-397` |
| 43 | `BODYTEMP_*` 常量 | `src/weather.h:32-47` |
| 44 | `behavior::node_t` | `src/behavior.h:24-98` |
| 45 | `behavior_strategy` 四策略 | `src/behavior_strategy.cpp:26-85` |
| 46 | `behavior_oracle` 怪物谓词 | `src/behavior_oracle.cpp:40-89` |
| 47 | `mtype::set_strategy` | `src/mtype.cpp:559-566` |
| 48 | `monster::move` | `src/monmove.cpp:976-1260` |
| 49 | `monster::scent_move` | `src/monmove.cpp:1658-1750` |
| 50 | `map::route` / `route_with_grab` | `src/pathfinding.cpp:503-740`、`:933` |
| 51 | `PathfindingFlags` / `pathfinding_settings` | `src/pathfinding.h:57`、`:143` |
| 52 | `activity_actor` | `src/activity_actor.h:18-162` |
| 53 | `activity_type` | `src/activity_type.h:20-122` |
| 54 | `player_activity::do_turn` | `src/player_activity.cpp:206` |
| 55 | `craft_activity_actor::do_turn` | `src/activity_actor.cpp:7043` |
| 56 | `vehicle_activity_actor::complete_vehicle` | `src/activity_actor.cpp:12270` |
| 57 | `activity_actors::deserialize_functions` | `src/activity_actor.cpp:15905`、`:16061` |
| 58 | `recipe_step` / `batch_savings` | `src/recipe.h:117-146` |
| 59 | `batch_savings::apply` / `recipe::batch_time` | `src/recipe.cpp:166-255` |
| 60 | `requirement_data` | `src/requirements.h:223-231` |
| 61 | `construction::adjusted_time` | `src/construction.cpp:2553-2572` |
| 62 | `vpart_info` | `src/veh_type.h:275-503` |
| 63 | `vehicle_prototype` / `vpart_migration` | `src/veh_type.h:523-597` |
| 64 | `vehicle::thrust` | `src/vehicle_move.cpp:462` |
| 65 | 车辆阻力/打滑公式 | `src/vehicle_move.cpp:120-160` |
| 66 | `vehicle::gain_moves` | `src/vehicle.cpp:6726-6768` |
| 67 | `generic_factory` | `src/generic_factory.h:139-584` |
| 68 | `generic_factory::handle_inheritance` | `src/generic_factory.h:245-286` |
| 69 | `generic_factory::finalize` | `src/generic_factory.h:418-429` |
| 70 | `mandatory/optional` 与 `extend/delete` | `src/generic_factory.h:948-1019` |
| 71 | `DynamicDataLoader::load_object` / `load_deferred` | `src/init.cpp:151`、`:186` |
| 72 | `load_data_from_path` / `finalize_loaded_data` / `check_consistency` | `src/init.cpp:523`、`:806`、`:955` |
| 73 | `find_file_if_bfs` | `src/filesystem.cpp:321-365` |
| 74 | `report_unvisited` | `src/flexbuffer_json.cpp:249-285` |
| 75 | `game::load_world_modfiles` | `src/game_io.cpp:507-545` |
| 76 | `mod_manager` 检查 | `src/mod_manager.cpp:183-263` |
| 77 | `savegame_version` | `src/savegame.cpp:84` |
| 78 | `game::serialize_json` / `unserialize` | `src/savegame.cpp:96`、`:220` |
| 79 | `overmap::serialize` / `unserialize` | `src/savegame.cpp:1271`、`:443` |
| 80 | `game::save` / `save_maps` | `src/game_io.cpp:734`、`:586` |
| 81 | `mission::process_all` / `process` | `src/mission.cpp:190`、`:856` |
| 82 | `ui_adaptor` 重绘 | `src/ui_manager.cpp:370-470` |
| 83 | `cata_tiles::draw` | `src/cata_tiles.cpp:591-700` |
| 84 | `handle_action` | `src/handle_action.cpp:3183` |
| 85 | `overmap_noise.cpp` 噪声公式 | `src/overmap_noise.cpp:10-46` |

## F. 项目专有术语与枚举速查

| 术语 | 含义 | 锚点/备注 |
|---|---|---|
| OMT | Overmap Terrain，overmap 的一个格，含 2×2 submap、24×24 tile、21 Z 层 | `src/map_scale_constants.h`、`src/overmap_map_data_cache.h` |
| submap / SM | 12×12 tile 的数据块，MAPBUFFER 的单位 | `src/submap.h` |
| reality bubble | 玩家周围 11×11 submap ×21 层的活跃模拟区 | `src/map_scale_constants.h:11-51` |
| `tripoint_abs_sm` / `tripoint_abs_ms` / `tripoint_abs_omt` 等 | 强类型坐标：绝对 submap、绝对地图格、绝对 OMT | `src/coordinates.h`、全项目 |
| uniform submap | `m == nullptr`，只含 `uniform_ter`，不落盘 | `src/submap.h:293-295` |
| chunk/quad | 一个 OMT 对应的 4 个 submap 的存档文件 `x.y.z.map` | `src/mapbuffer.cpp:44` |
| `MIGRATION` | JSON 定义的物品 ID 迁移记录 | `src/item_factory.cpp:4674-4835` |
| `MIGRATION`/obsoletion | 已废弃数据与迁移折叠的目录 | `doc/OBSOLETION_AND_MIGRATION.md`、`data/json/obsoletion_and_migration_0.*` |
| `abstract` / `copy-from` | JSON 继承原型与继承指令 | `src/generic_factory.h:245-286` |
| `extend`/`delete`/`relative`/`proportional` | JSON 字段扩展、删除、相对加减、比例乘法 | `src/generic_factory.h:948-1019` |
| `flexbuffer` | 项目自有的值树/JSON 解析前端与 `.fb` 缓存 | `src/flexbuffer_cache.h`、`src/flexbuffer_json.cpp` |
| `activity_actor` | 可中断长动作的多态实现对象 | `src/activity_actor.h` |
| `moves` / `moves_left` | 移动力（1 回合约 100 moves），用于行动计费 | `src/calendar.h:165-290` |
| `overmap_terrain` / `oter_id` | overmap 地形定义与 ID | `data/json`、`src/overmap.h` |
| `mongroup` | 宏观怪物群：类型、数量、位置、目标、兴趣、行为 | `src/mongroup.h` |
| `horde_entity` | 尸潮/追踪中的宏观单体代理 | `src/horde_entity.h` |
| `interest` | 怪物群受声/事件吸引的强度，范围 15..100 | `src/overmap.cpp:1748-1805` |
| `om_vision_level` | unseen/vague/outlines/details/full 五档可见度 | `src/overmap.h:215-226` 附近 |
| `field` | 地图上的场（火、烟、酸、辐射等） | `src/submap.h`、`src/map_field.cpp` |
| `emit_id` | 触发场的发射器定义 | `src/veh_type.h:408-417`、`data/json` |
| `terrain`/`furniture`/`trap` id | 地图静态物、家具、陷阱 | `src/submap.h:62-72` |
| `itype` / `item` / `item_location` | 物品静态定义、运行时实例、定位句柄 | `src/item.h`、`src/item_location.h` |
| `pocket` / `item_contents` | 物品容器与口袋模型 | `src/item_pocket.h`、`src/item_contents.h` |
| `vpart_info` / `vehicle_prototype` / `vehicle_part` | 部件定义、载具原型、运行时部件实例 | `src/veh_type.h`、`src/vehicle.h` |
| `bodypart` / `body_part_type` | 运行时身体部位与 JSON 部位定义 | `src/bodypart.h` |
| `effect` / `efftype_id` | 状态效果实例与类型 | `src/effect.h` |
| `limb_score` / `wound_type_id` | 肢体评分与伤口类型 | `src/bodypart.h:113-155` |
| `activity_type` | JSON 定义的动作类型元数据（TIME/SPEED/NEITHER） | `src/activity_type.h` |
| `EOC`（effect_on_condition） | 数据驱动事件-效果条件 | `data/json`、`src/effect_on_condition*` |
| `scent` / `scent_map` | 2D 气味标量场，Z 半径 1 | `src/scent_map.h` |
| `sound` / `recent_sounds` | 声音事件与聚类 | `src/sounds.cpp:323-525` |
| `pathfinding_settings` | 寻路参数配置 | `src/pathfinding.h:143` |
| `PathfindingFlags` | 32 位特殊地形标记集 | `src/pathfinding.h:57` |
| `behavior::node_t` | 行为树节点（目标/条件/策略） | `src/behavior.h:24-98` |
| `oracle` | 谓词/评分函数注册表 | `src/behavior_oracle.cpp` |
| `savegame_version` | 存档格式版本（当前 40） | `src/savegame.cpp:84` |
| `zzip` | 追加式 zstd 帧 + flexbuffer footer 的压缩容器 | `src/zzip.h`、`src/mapbuffer.cpp` |
| `map_memory` | 已见地形记忆 | `src/map_memory.h` |

## G. 未验证项与待核验清单

1. **动态库/模板细节未逐一验证**：`generic_factory.h` 中 `T_has_handle_inheritance`、`supports_relative` 等 traits 对全部数百个类型的实际生效范围未逐一测试；仅确认模板实现与 `vpart_info` 的自定义继承示例。
2. **源码行号随版本漂移**：本台账基于 commit `45f787bc50ace164ddb579be5caafea398881d56`；少量大文件仅按区间核实开头行号，区间内可能因上下文包含未逐行列出的代码。
3. **地图生成细节**：`overmap::generate` 的完整子步骤（河流、森林、城市、特殊地点、道路等）只读取了函数主干与关键子函数，许多 `place_*`/`build_*` 内部算法未逐行展开；mapgen（918 文件）的 JSON 解释器与 post-process 规则未深入。
4. **AI 全貌**：`monster::plan` 后半段（集群、破坏、攻击目标选择）、`npcmove.cpp`（8,369 行）与 NPC 行为树全部动作未精读；怪物仅 3 个目标的结论来自 `monster_goals.json` 与 `mtype::set_strategy`，不排除运行时硬编码补充目标。
5. **性能实测缺失**：没有运行游戏或 profiler，所有性能讨论来自源码结构、注释（如 92,160→7,680 射线、70% 保存成本注释）与缓存设计；`cata_timer` 使用点（`perf.h`）未系统性测量。
6. **存档迁移全覆盖未验证**：`savegame_json.cpp` 仅分段查看版本分支与典型迁移点；`MIGRATION` 机制在物品之外（载具部件、地形、陷阱等）的具体 JSON 条目未逐类核对。
7. **并发/平台层**：仅通过 `rg` 确认模拟基本单线程、`sounds.cpp` 有音频线程、`cata_allocator` 使用 snmalloc（非 sanitizer）；未审查 SDL3/图形线程模型。
8. **UI/渲染细节**：`ui_manager` 与 `cata_tiles` 只读核心绘制/失效区域，完整窗口栈、ImGui 集成与文本/瓦片性能未验证。
9. **文档 vs 代码差异**：`data/json/LOADING_ORDER.md` 说明 BFS 深度顺序，但实际 `find_file_if_bfs` 的排序细节与模块交互文件加载顺序仍需结合 `mod_manager` 全量路径验证；`data/json/LOADING_ORDER.md` 仅说明原则。
10. **未读数据抽样偏差**：10,476 个物品与 7,193 个 mapgen 的类型计数来自 `rg` 对快照的统计，未区分被覆盖/重复行；`data/json` 与 `data/mods` 的 JSON 文件计数为文件数，不代表有效定义数。

## H. 源码精读延伸笔记（跨模块机制串联）

### H.1 为什么“现实气泡”不是简单的加载半径

初读容易把 CDDA 的地图理解为“以玩家为中心的 11×11 submap 加载半径”，但源码里现实气泡是一个同时约束**生成、缓存、调度、存档**的复合契约。第一，生成粒度与气泡粒度不同：`map::loadn` 每次检查的是 2×2 个 submap（即一个 OMT）在所有 Z 层是否齐全（`src/map.cpp:1133-1247`），缺一块就生成整个 OMT 的 2×2×21 小地图，而不是逐 submap 生成；这与 `SEEX=12`、`OMAPX=180` 的常量体系配合（`src/map_scale_constants.h:11-51`）。第二，缓存按 Z 层独立存在（`src/level_cache.h:30-196`）：即便玩家只在地面活动，21 层的 submap 结构仍会被挂接，但只有被访问/标脏的层重建光照与视野。第三，`map::shift` 只允许一次移动一个 submap，若调用者一次要求跳多个 submap，源码会 `debugmsg` 报警；这避免了绕过逐步卸载/加载导致大范围缓存与实错位（`src/map.cpp:915-1042`）。第四，存档也是以 OMT 为 quad 单位写出（`src/mapbuffer.cpp:233`），与生成粒度对齐，减少小文件与目录碎片。可见“粒度统一”是这套设计最关键的隐含约束：生成、加载、保存、气泡滑动都围绕 2×2 submap 的 OMT 展开；任何自研项目若让生成粒度、加载粒度、存档粒度三者不一致，就会产生大量特殊分支。[推断]

### H.2 为什么物品处理要分“速度桶”而不是按需回调

活动物品缓存（`src/active_item_cache.h:53-100`）把物品按 `processing_speed`（1、600 等）放进不同链表，每回合从每个桶取 `ceil(size/speed)` 条轮转到队尾。该设计的有效性来自两个前提：一是 `processing_speed()` 对同一物品是**常量**（源码注释明确写着依赖这一点，`src/active_item_cache.h:62`），二是物品腐烂/充能/发光等事件的触发延迟对玩家而言可接受离散化（10 分钟一次检查）。与“每个物品注册定时器/堆”相比，桶轮转的优点是零堆分配、缓存友好、每回合工作量可预测；缺点是新增/移除物品要维护索引，物品状态变化导致处理速度变化时要重新入桶，且最后一批检查时间可能延后一个周期。`item_reference` 用 `safe_reference<item>`、父指针和 `pocket_chain` 定位嵌套物品（`src/active_item_cache.h:18-50`），说明它同时兼顾了容器递归与失效安全；这提示自研实现在做时间轮时必须一并设计“对象移动/删除时的索引更新协议”，否则就会出现“腐烂的食物被吃掉后仍被处理”的悬空引用。[推断]

### H.3 为什么光照与视野共享一部分数据但生命周期不同

`level_cache` 把光照（lm/sun_lm）、透明度（transparency_cache）、视线（sight_cache/seen_cache）、可见性（visibility_cache）放在同一个按 Z 层的结构里（`src/level_cache.h:30-105`），但更新时机不同：透明度随地图几何变化；光照随光源、天气、昼夜与透明度变化；视野随观察者位置、视线与透明度变化；可见性还受相机/摄像头影响。因此源码用不同的 generation 计数（`geometry_revision`、`lightmap_generation`、`sun_revision`、`sight_revision`、`visibility_generation` 等，`src/level_cache.h:135-165`）让 `build_map_cache` 与 `update_visibility_cache` 只重建必要部分（`src/map_cache.cpp:82-209`）。这也解释了为什么修改地图的 API 必须同时标脏多个缓存：一次开门既改变透明度（影响光照与视野），又可能改变几何/视线，若只更新其中一个，玩家会看到“光线穿过关闭的门”或“怪物看不见开着的门”。对自研项目，建议把“地图写操作 → 需要标脏哪些缓存”做成一张显式表，而不是依赖每个调用者记得调用多个 `mark_*_dirty`；这样比 CDDA 分散的标脏调用更容易验证。

### H.4 数据工厂的版本缓存与热路径

`generic_factory` 最精妙的一处在于 `string_id` 自带 `_cid` 与 `_version`，`find_id` 先比较版本，命中则直接返回整数下标，连哈希都不查（`src/generic_factory.h:167-182`）；任何 `insert` 都递增版本使所有缓存的 `_cid` 失效（`:392-415`），因为一次覆盖可能让原本“未找到”的 ID 变为有效，若不全局失效会留下负缓存错误。`finalize` 再次递增版本并重建全部映射（`:418-429`），之后运行时几乎全部是“命中缓存 + 数组下标”的零哈希查找。这比在每次查询时查 `unordered_map` 快得多，代价是：工厂一旦在运行时被修改（Mod 热加载/动态生成对象），所有缓存立即失效并可能引起抖动；因此 CDDA 的数据基本是启动期一次性加载、finalize 后只读。自研项目若需要运行时动态注册类型（例如玩家自定义法术），应为动态对象单独建表或采用更高版本号分段，避免让所有静态 ID 缓存频繁失效。[推断]

### H.5 行为树、计划与移动的分层以及“数据化程度”的真实边界

CDDA 经常被误认为“AI 完全由 JSON 行为树驱动”，但读完 `behavior.h`、`behavior_strategy.cpp`、`behavior_oracle.cpp`、`data/json/monsters/monster_goals.json` 与 `monmove.cpp` 后可以看到：数据驱动的只是“目标选择”一层，且怪物侧只有 3 个目标、5 个谓词；真正复杂的选目标（威胁评分、逃跑、敌对派系、车辆目标、可达性节流）、移动（寻路、气味追踪、特殊攻击、骑乘）都写在 `monster::plan/move` 里（`src/monmove.cpp:558-1260`、`:1658-1750`）。NPC 侧则更像“行为树骨架 + 效用评分表 + 大量命令式移动”，`npc_behavior.json` 只给出优先级树，执行逻辑仍在 `npcmove.cpp`。这种混合架构的优点是数据作者可以调整目标优先级而不用改 C++；缺点是当需要新增行为维度时，常常同时要改 JSON、oracle 注册表、`plan/move` 三处，且行为表现取决于 `plan` 与 `move` 的隐式交互，难以单靠数据推断。自研时应明确画出“决策（数据可配）/ 条件（可注册）/ 执行（代码）”三层边界，并把执行器做成对目标类型可扩展的分派，而不是让 `plan` 返回一个只有枚举含义的目标再由 `move` 里的大 if/switch 解释。

### H.6 从“系统顺序”看主循环的可测试性

`game::do_turn` 把 20 多个系统顺序写在 300 多行里（`src/do_turn.cpp:537-885`），且各系统直接读写全局 `game`/`map`/`avatar`。这种结构对调试单个回合很直观（读一个函数就知道一回合发生什么），但对测试与扩展不友好：测试无法替换时间/地图/随机源，新增系统必须插进函数体中间并理解前后依赖，难以对顺序做单元测试。CDDA 的应对方式是把纯函数与数据结构抽出来测试，以及用 `check_consistency` 保证数据层；主循环本身缺乏结构化管线。自研项目即使不用 ECS，也建议把 `do_turn` 拆成显式的系统阶段列表（`for phase in phases: phase.run(world)`），每个阶段声明读/写依赖，既保留顺序透明度，又能按需禁用/重排/测试；同时把 RNG 与时钟作为 `World` 的成员注入，而不是全局变量。[推断]

## I. 对 WorldBox-like 的迁移映射表（浓缩）

| 自研模块 | 先不抄的 CDDA 复杂度 | 建议先抄的最小实现 | 参考锚点 |
|---|---|---|---|
| 世界地图 | 21 层 Z、真实 180×180 OMT、918 个 mapgen | tile→chunk(如 16×16)→region；活跃窗口 + 离屏摘要；1-2 层高度 | `src/map_scale_constants.h:11-51`、`src/overmap_map_data_cache.h:32-49` |
| 模拟时钟 | 精确到 1 秒 + 移动力 1/100 回合 | 固定 tick（如 0.1 秒）或回合 + 时间轮；每系统声明频率 | `src/do_turn.cpp:537-885`、`src/calendar.h:165-290` |
| 实体 | 数百种部件/物品/疾病 | 单位/建筑/资源三类实体；稳定 ID + 稀疏属性；离屏代理 | `src/horde_entity.h:18-45`、`src/horde_map.h:39-51` |
| AI | 行为树 + 效用 + oracle + 大量命令式 | 需求/任务效用评分；少量状态机；每实体每帧预算 | `src/behavior.h:24-98`、`src/behavior_strategy.cpp:26-85` |
| 数据 | 全量 extend/delete、flexbuffer 审计 | 单一 `Factory<T>` + JSON + 继承；启动期校验与未读字段报告 | `src/generic_factory.h:139-584`、`src/flexbuffer_json.cpp:249-285` |
| 存档 | 40 个版本分支、三种迁移 | 文件头版本号 + 有限读取分支 + ID 迁移表；存档金样测试 | `src/savegame.cpp:84-160`、`:220`、`src/item_factory.cpp:4674-4835` |
| 性能 | 逐 Z 层大缓存、光线投射 | 脏区块 + 简单扩散场；活动实体时间轮；对象池 | `src/level_cache.h:135-165`、`src/active_item_cache.h:53-100` |
| 运行形态 | 单线程 + 事件驱动输入 | 先单线程确定性，再按模拟/渲染分线程或分区并行 | `src/main.cpp:872-900`、`src/do_turn.cpp:278-428` |
