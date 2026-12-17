# 18-cataclysm-dda 二次深挖专项：地图数据层级 · 环境传播（光照/视野/温度/气味）· 数据驱动与校验 · 存档迁移 · 性能手法

> 本文件为 `reports/18-cataclysm-dda/REPORT.md` 的**独立专项补充**，不修改主报告，也不重复其概览性论述。所有行号来自 `repos/18-cataclysm-dda` 2026-12-17 快照（HEAD `45f787bc`，2026-12-16 20:34:42 -0600）。所有算术推导、内存估算与未直接读到结论处均标 `[推断]`；直接读到的源码事实给出 `路径:行号`。
>
> 读法建议：第 1–3 章是地图结构与生命周期（骨架），第 4–5 章是四个“场”（光照/视野/透明度/气味/温度）的真实更新算法与频率，第 6–7 章是数据驱动/校验与存档迁移，第 8 章把前七章里的性能手法汇成可操作清单并附“代价”，第 9 章是可迁移模式，第 10 章是避坑清单，第 11 章是未验证项。

---

## 0. 本次精读范围与新增信息点

本次专项精读（全文或逐段通读）的核心文件：`map_scale_constants.h`、`submap.h`、`submap.cpp`、`mapbuffer.h`、`mapbuffer.cpp`、`level_cache.h`、`level_cache.cpp`、`map.h`（成员区与接口区）、`map.cpp`（构造/绘制入口/load/shift/loadn/actualize/on_unload/inbounds/坐标助手）、`map_cache.cpp`、`map_visibility.cpp`、`lightmap.h`、`lightmap.cpp`、`shadowcasting.h`（`four_quadrants`/累加器节选）、`scent_map.h`、`scent_map.cpp`、`weather.h`/`weather.cpp`（温度相关段）、`weather_gen.cpp`（公式段）、`character_body.cpp`（体温收敛段）、`game.cpp`（`get_heat_radiation`/`get_convection_temperature`/`natural_light_level`/`update_map`）、`map_memory.h`、`map_memory.cpp`、`map_architectural.cpp`（outside/floor 缓存）、`map_items.cpp`（`process_items` 段）、`active_item_cache.h/.cpp`、`map_field.cpp`（`process_fields`/`process_fields_in_submap` 头段）、`map_vehicle.cpp`（`vehmove`/`vehproceed`/车辆缓存）、`overmapbuffer.h/.cpp`（`get`/`get_existing`/`save`/horde/scent 段）、`overmap.h`（字段区）、`overmap_map_data_cache.h`、`generic_factory.h`（全文）、`json_loader.cpp`、`init.cpp`（`load_*`/`finalize_loaded_data`/`check_consistency`）、`filesystem.cpp`（BFS 节选）、`mod_tracker.h`、`mod_manager.h/.cpp`（节选）、`savegame.cpp`（版本头/`chkversion`/scent RLE/`overmap::serialize`/视图压缩数组）、`savegame_json.cpp`（`player_activity`/`item`/`vehicle_part`/`submap::store`/`submap::load`）、`savegame_legacy.cpp`、`item_location.h/.cpp`（`impl` 层次/序列化）、`player_activity.h`、`activity_actor.h`、`perf.h`、`perf.cpp`、`current_map.h/.cpp`、`mdarray.h`、`lru_cache.h`。

与主报告相比，本专项**新增/细化了以下内容**：① 真实尺寸常量与索引布局公式（含 `(x + y*MAPSIZE)*OVERMAP_LAYERS + (z+DEPTH)` 的 Z 最快变化布局）；② 一次 `map::shift`/`map::load` 的精确工作量（搬 2100 个指针、`actualize` 最多 2541 次×144 格）；③ `level_cache` 逐字段类型与每层/全气泡内存估算；④ 光照投射公式 `luminance/(fastexp(transparency·d)·d)`、8 象限递归阴影投射的区间传播细节、`build_sunlight_cache` 的“全外/混合/全内”三态快速路径、动态光源集合比对文案；⑤ 透明度缓存的 `memcmp` 输入比对与按 submap 位图脏标记；⑥ 温度 = 天气生成器基线 + 季节/昼夜/4D 噪声 − 地下水恒温 + 热辐射/对流/子图温度修正，以及逐回合清空的位置温度缓存与体温收敛系数 `1−exp(−0.002)`；⑦ 气味场 3×邻域预求和差分公式、1000 回合停更、overmap 气味痕迹；⑧ `generic_factory` 继承/延迟/`was_loaded`/`relative`/`proportional`/`extend`/`delete` 的精确语义与 `string_id` 的 `_cid/_version` 缓存协议；⑨ 存档版本号 `40`、版本头、`savegame_loading_version` 的 16 处分支持点与 submap/overmap 的 RLE 行程编码/压缩序列；⑩ `item_location` 从“idx 定位”迁移到“uid 定位 + 旧存档回退”的演进细节（`#85905`）；⑪ `cata_timer` 层级计时器结构；⑫ 用真实代码佐证的 15 条避坑。

---

## 1. 地图数据层级：真实规格、坐标与容器

### 1.1 全部尺度常量（源码实值）

`src/map_scale_constants.h:11-51` 定义了整棵空间树的全部固定尺寸，没有运行期可调的“世界大小”参数（`map` 构造函数可传入 `mapsize`，但主地图固定为 `MAPSIZE`，`src/map.h:491`）：

| 常量 | 值 | 出处 | 语义 |
|---|---:|---|---|
| `MAPSIZE` | 11 | `map_scale_constants.h:11` | 现实气泡（reality bubble）每边 submap 数，**奇数**，使可见区四周有余量 |
| `HALF_MAPSIZE` | 5 | `:12` | 气泡半径（submap 计） |
| `SEEX`/`SEEY` | 12/12 | `:16-17` | 单个 submap 边长（tile 计，又称 nonant/grid） |
| `MAPSIZE_X`/`MAPSIZE_Y` | 132/132 | `:19-20` | 气泡边长（tile）：`12×11` |
| `HALF_MAPSIZE_X`/`Y` | 60/60 | `:22-23` | 气泡半边长（tile）：`12×5` |
| `MAX_VIEW_DISTANCE` | 60 | `:27` | 视野硬上限 = `SEEX×HALF_MAPSIZE`；同时是 `RANGE_HARD_CAP`（`:30`） |
| `OMAPX`/`OMAPY` | 180/180 | `:37-38` | 单个 overmap 的每边 OMT 数（每 OMT = 2×2 submap = 24×24 tile） |
| `SEG_SIZE` | 32 | `:41` | 存档目录分片：32×32 个 OMT 一个子目录（`maps/<seg.x>.<seg.y>.<seg.z>/`） |
| `MM_REG_SIZE` | 8 | `:44` | 地图记忆区（`mm_region`）每边 submap 数（8×8=64 个 mm_submap 一文件） |
| `OVERMAP_DEPTH` | 10 | `:47` | 0 层以下 Z 层数 |
| `OVERMAP_HEIGHT` | 10 | `:49` | 0 层以上 Z 层数 |
| `OVERMAP_LAYERS` | 21 | `:51` | `1+10+10=21`，Z 合法区间 `[-10, 10]` |

**换算链**：1 tile（`ms`）= 1 格；12×12 tile = 1 submap（`sm`）；2×2 submap = 1 OMT（overmap terrain）；180×180 OMT = 1 overmap（`om`）；32×32 OMT = 1 segment（存档子目录；`coordinates.h:47` 用它定义 `seg` 尺度）。`map::inbounds` 对 `abs_omt` 的判断是 `[map_origin, map_origin + HALF_MAPSIZE]`（`src/map.cpp:1409-1418`），即 **6×6 个 OMT**（11 submaps 实际只覆盖 5.5 个 OMT，向上取整到 6）。`fov_3d_z_range = 10`（`src/game_constants.h:30`），与上下各 10 层一致，所以 3D 视野上限恰好是整个 Z 柱。

### 1.2 三层地图对象分工

- **`submap`（细节层，`src/submap.h:74-346`）**：12×12 tile 的最小细节块。核心是 `struct maptile_soa`（`src/submap.h:62-72`）：
  - `cata::mdarray<ter_id, point_sm_ms> ter`（4 字节地形整型 ID）
  - `mdarray<furn_id, point_sm_ms> frn`（4 字节家具 ID）
  - `mdarray<std::uint8_t, point_sm_ms> lum`（发光物品计数，饱和到 255）
  - `mdarray<cata::colony<item>, point_sm_ms> itm`（每格一个稳定地址容器，容纳物品堆）
  - `mdarray<field, point_sm_ms> fld`（每格一个 `field`，内部 `lazy<std::map<field_type_id, field_entry>>`，`src/field.h:201`）
  - `mdarray<trap_id, point_sm_ms> trp`（4 字节陷阱 ID）
  - `mdarray<int, point_sm_ms> rad`（4 字节辐射值）
  - 这 7 个数组是**结构数组拆成 7 张平面（SoA）**，每张都是 12×12 的列主序 `mdarray`（`data_[DimX][DimY]`，`src/mdarray.h:60-100`），所以 `for(x) for(y) m->ter[x][y]` 顺序访问是连续的。
  - **uniform 优化**：私有成员 `std::unique_ptr<maptile_soa> m` 为空时 `is_uniform()` 为真（`src/submap.h:293-295`），只保留 `uniform_ter`；读取走常量分支（`:143-148` 等），任何写入先 `ensure_nonuniform()` 分配并填默认值（`:83-92`）；`get_items/get_field` 在 uniform 时返回函数内 `static` 空对象（`:199-231`）。注释写明“Uniform submaps aren't saved/loaded, because regenerating them is faster”（`:291-292`）。
  - 元数据成员：`cosmetics`（涂鸦/招牌文本）、`active_items`（活动物品缓存）、`field_count`（字段总数，用于跳过空子图）、`last_touched`（上次实际化时间，供离线补算）、`reverted`、`player_adjusted_map`（玩家改过、卸载时需把通行性提升到 overmap 摘要）、`spawns`、`vehicles`（`vector<unique_ptr<vehicle>>`，本 submap 拥有）、`partial_constructions`、`camp`（每 submap 最多一个营地）、私有 `ephemeral_data`（地图损坏）、`computers`、`temperature_mod`（华氏度增量）、`original_terrain`（相位变换前的原地形）。`static constexpr size_t elements = SEEX*SEEY`（`:345`）。
- **`map`（现实气泡：活跃模拟窗口，`src/map.h:480+`）**：持有一个 `std::vector<submap *> grid`（`src/map.h:2372`），长度 `my_MAPSIZE×my_MAPSIZE×OVERMAP_LAYERS`（开启 `zlevels` 时），原始裸指针指向 `MAPBUFFER` 拥有的 submap（`map::setsubmap` 只是写指针，`src/map.cpp:1563-1573`）。下标公式见 `map::get_nonant`（`src/map.cpp:1603-1619`）：
  ```
  if zlevels: index = (z + OVERMAP_DEPTH) + (x + y * my_MAPSIZE) * OVERMAP_LAYERS
  else:       index = x + y * my_MAPSIZE
  ```
  **Z 是最快变化维**（同一 (x,y) 的 21 个 z 连续存放），因为多数遍历都是“对每层 Z 做某事”。注释在 `map_visibility.cpp:624`：“Z outermost, because submaps are flat”。
- **`overmap` / `overmapbuffer`（宏观层）**：`overmap` 是 180×180×21 的 OMT 网格（`OMAPX*OMAPY*OVERMAP_LAYERS = 680,400` 个 OMT 地址），`src/overmap.h:674` 的 `std::array<map_layer, OVERMAP_LAYERS> layer`，每个 `map_layer` 含 `mdarray<oter_id> terrain`、`visible`（`om_vision_level`）、`explored`（bool）、`map_cache`（`shared_ptr<map_data_summary>`，`src/overmap.h:215-222`）。宏观附属索引：`horde_map hordes`（`:731`）、`unordered_map<tripoint_abs_omt, scent_trace> scents`（`:675`）、`multimap<tripoint_om_sm, mongroup> zg`（`:623`）、`cities`、`rivers`、`connections_out`、`mapgen_args_index`、`predecessors_` 等。
- **`mapbuffer`（全局 submap 仓库）**：`std::map<tripoint_abs_sm, std::unique_ptr<submap>> submaps`（`src/mapbuffer.h:71,92`），全局单例 `MAPBUFFER`（`mapbuffer.h:95`）。它是“磁盘 ↔ 气泡”之间的中转缓存：`map::saven` 把 submap 指针所有权交回（`src/map.cpp:1071-1096`），`map::loadn` 再通过 `MAPBUFFER.lookup_submap(pos)` 懒反序列化取回（`src/mapbuffer.cpp:114-130`），`mapbuffer::save` 把四周的 quad 写盘并可选删除（`mapbuffer.cpp:178-231`）。`remove_submap` 私有，注释警告“if not handled carefully, this can erase in-use submaps and crash the game”（`mapbuffer.h:82-84`）。
- **`tinymap`/`smallmap`/`fake_map`（局域临时地图）**：`tinymap` 私有继承 `map`，只覆盖单个 OMT 或单 Z 层（`src/map.h:2626-2638`，`tinymap() : map(2,false)`）；`smallmap() : tinymap(2,true)` 覆盖一个 OMT 的 2×2 submap × 21 层（`map.h:2883-2886`）。配合 `swap_map`（`src/current_map.h:29-37`，`current_map.cpp:11-20`）在构造期间把 `get_map()` 指向临时地图，用于 OMT 生成/爆炸/建造；`map::loadn` 发现 2×2×21 个 submap 不全时就构造 `smallmap tmp_map; swap_map swap(*tmp_map.cast_to_map()); tmp_map.generate(...)`（`src/map.cpp:1163-1168`）。`fake_map` 用预建的 `temp_submaps_` 撑起一块纯地形测试地图（`map.h:2861-2880`，`map.cpp:1461-1507`）。

### 1.3 强类型坐标与转换

`map` 只保存一个锚点 `abs_sub`（气泡 `grid[0]` 的绝对 submap 坐标）与缓存的 `abs_ms = project_to<ms>(abs_sub.xy())`（`map.h:2190-2192`，`map.cpp:1519-1523`）。`get_abs(bub)` 与 `get_bub(abs)` 只是一次加减（`map.cpp:1509-1517`）。所有坐标都带 `coords::origin`（`abs`/`bub`/`rel`/`om`/`omt`/`sm`/`ms`/`seg`）与 `coords::scale` 的类型，编译期阻止跨尺度误用；代价是每个 stdexpr 都要 `project_to<coords::omt>`、`rebase_rel`、`project_remain` 等几行模板转换（`coordinates.h`），也是许多 `// TODO: fix point types` 与 `offsets_offset.raw()`（`mapbuffer.cpp:270`）的来源。

### 1.4 多 Z 层（zlevels）的真实处理

- 主地图 `map() : map(MAPSIZE, true)`（`map.h:491`），始终开启 zlevels；`inbounds_z(z)` 为 `[-10, 10]`（`map.h:1977-1979`）；`inbounds(bub)` 同时检查 x/y 在 `[0, 132)` 与 z 在 `[-10, 10]`（`map.cpp:1398-1407`）。注释说明特意**不**按 `zlevels` 收窄 z 检查，因为测试依赖越界 z 读取返回 `t_null`、写入落到当前层的语义（`map.cpp:1403-1406`）。
- **加载单位是整根 Z 柱**：`map::loadn` 检查缺失时遍历 `gridx,gridy∈{0,1} × gridz∈[-10,10]`（`map.cpp:1151-1161`），生成用一个 `smallmap`（2×2×21）一次性生成整个 OMT 柱；随后按 `z = -10..10` 逐层挂接 submap（`map.cpp:1185-1250`），并对每层做：标脏五类缓存、记录活动物品子图、field 位、修复/登记车辆、`add_tree_tops`、以及对 144 格逐格 `temp_based_phase_change_at`（`:1245-1249`）。因此**现实气泡里 2541 个 submap 槽位全部有指针**，只是绝大多数高层/低层是 uniform 空壳（`src/map.cpp:1138-1194`）。
- **太阳光沿 Z 自上而下传播**：`build_sunlight_cache` 从 `calc_max_populated_zlev()+1` 往下逐层，按“全外/混合/全内”三态快速填充（详见 §4.3）。
- **跨层视野**：`cast_zlight` 做 3D 投射、`seen_cache_process_ledges` 逐层向下处理“楼层边缘遮挡”（`lightmap.cpp:1434-1437`、`:1538-1570`）；`map::no_floor_gaps` 位表示该层无开口，可以走 `UP` 单方向投射（`lightmap.cpp:1426-1428`）。
- **最高被占层缓存**：`calc_max_populated_zlev()` 从 z=1 往上找第一个存在非 uniform submap 的层，结果与 `abs_sub` 一起缓存在 `max_populated_zlev`（`map.cpp:1832-1873`，`map.h:2500`）；任何 `set_all_ter` 让 submap 从 uniform 变非 uniform 时通过 `invalidate_max_populated_zlev(zlev)` 只向上放宽（`map.cpp:1868-1873`）。

### 1.5 关于 “active / inactive 区域” 的真实含义

源码里**没有**名为 active/inactive 区域的地图 API；“活跃/非活跃”由四套彼此独立的机制表达：

1. **现实气泡 vs 气泡外（`mapbuffer`）**：`mapbuffer::save(delete_after_save)` 对气泡内 submap 传 `delete_after_save=false`、气泡外传 `true`（`src/mapbuffer.cpp:221-225`），即每次保存会**卸载不在气泡内的已缓存 submap**；气泡内 121×21 个 submap 常驻 `MAPBUFFER` 直到 shift 边缘 `on_unload`/`saven` 归还。`mapbuffer::clear_outside_reality_bubble` 只给测试省内存用（`mapbuffer.cpp:68-79`，`mapbuffer.h:33-38`）。
2. **overmap 层永驻**：`overmapbuffer::overmaps` 是 `unordered_map<point_abs_om, unique_ptr<overmap>>`（`overmapbuffer.h:671`），`get()` 加载或生成后**不提供驱逐**，只在 `save()` 时序列化（`overmapbuffer.cpp:247-253`），`reset()`/`clear()` 仅测试或退出时调用（`:255-268`）。`known_non_existing` 缓存“磁盘上不存在”的 overmap 坐标避免反复 stat（`:328-371`），`last_requested_overmap` 做单槽缓存（`:101-110`）。[推断] 长时间向一个方向探索时，已加载 overmap 会线性增长（一个 overmap 的 terrain/visible/explored 数组与 `map_cache` 指针表本身就不小）。
3. **horde 代理由活跃度分桶**：`horde_map` 用四个并列 `unordered_map<tripoint_om_sm, unordered_map<tripoint_abs_ms, horde_entity>>`：`active_monster_map`、`idle_monster_map`、`dormant_monster_map`、`immobile_monster_map`（`src/horde_map.h:39-49`，flavors 位标志 `:17-25`），`move_hordes` 只迭代 `active` 视图（`overmap.cpp:1565-1567`）。
4. **活动物品子图集合**：`map::submaps_with_active_items` 与 `_dirty` 两个 `std::set<tripoint_abs_sm>`（`map.h:2406-2407`），加载时把 `!active_items.empty()` 的 submap 放入 dirty（`map.cpp:1195-1197`），处理时只遍历这两个集合里还在气泡内的子图（`map_items.cpp:1102-1140`）。

> 对 WorldBox-like 的启示：**“活跃区”不是一种区域类型，而是一组按需加载列表的并集**。把“谁在缓存里”“谁被每帧模拟”“谁是宏观代理”分开成独立数据结构，比给地图区块打一个 `active/inactive` 布尔标记更灵活——同一块地可以“在内存里但不逐帧模拟”（气泡内远处的 uniform submap、dormant horde），也可以“不出现在内存里但每天被宏观规则推进”（overmap 的 `zg` 怪物群、`move_hordes`）。

---

## 2. 生命周期：`shift` / `load` / `unload` / `saven` / `vehproceed` / `mapbuffer` 存档

### 2.1 触发链：玩家移动 → 气泡滑动

真实调用链（端到端，带锚点）：

```
game::handle_action()                       src/handle_action.cpp:3183
  └─ avatar_action::move()                  src/avatar_action.cpp:171
       └─ g->update_map( you )              src/avatar_action.cpp:717
            └─ game::update_map(int&,int&)  src/game.cpp:10293
                 while x<HALF_MAPSIZE_X: x+=SEEX; shift.x--   (src/game.cpp:10299-10313)
                 while remaining_shift != 0:
                     this_shift = clamp(remaining_shift, {-1,-1},{1,1})
                     here.shift( this_shift )                   src/game.cpp:10332-10335
                 shift_monsters({shift,0})                      src/game.cpp:10338
                 for npc: npc->shift(shift); 出界则 on_unload+从 active_npc 移除  src/game.cpp:10343-10356
                 scent.shift( shift_ms )                        src/game.cpp:10359
                 load_npcs()                                    src/game.cpp:10366
                 for zlev in -10..10: here.invalidate_map_cache(zlev)  src/game.cpp:10373-10375
                 here.build_map_cache( here.get_abs_sub().z() ) src/game.cpp:10376
                 here.spawn_monsters(false); update_overmap_seen()  src/game.cpp:10379-10382
  └─ (回到 game::do_turn) ... m.vehmove()   src/do_turn.cpp:765
```

注意 `this_shift` 每步最多 ±1 submap：`map::shift` 在 `abs(sp.x)>1 || abs(sp.y)>1` 时直接 `debugmsg` 并返回（`src/map.cpp:927-930`），所以大步跳跃由 `update_map` 的 `while` 拆成多次 1-submap 滑动。

### 2.2 `map::shift`（`src/map.cpp:915-1042`）逐步拆解

伪代码（按源码顺序）：

```
shift(sp):                                   # sp ∈ {-1,0,1}²，不能为 0
  if !zlevels: debugmsg; return
  if |sp.x|>1 or |sp.y|>1: debugmsg; return
  # 1. 在改 abs_sub 之前，对即将离开的边缘调用 on_unload（注释：必须先于 abs_sub 变更）
  for edge cells on the leaving side (由 x_start/x_stop/y_start/y_stop 决定方向):
      for z in -10..10: on_unload( rel_grid )          # map.cpp:947-959
  # 2. 更新锚点与外部联动
  set_abs_sub(abs + sp)                                # :960 同时刷新 abs_ms
  g->shift_destination_preview(-sp.x*SEEX, -sp.y*SEEY)
  shift_traps(sp)
  for z: level_cache* cache = get_cache_lazy(z); if cache: for veh in cache->vehicle_list: veh->zones_dirty = true
  # 3. 清空并平移位图缓存
  clear_vehicle_level_caches()
  for z in -10..10:
      clear_vehicle_list(z)                            # 注释质疑：building the cache is not free (:985-986)
      if cache: shift_bitset_cache<MAPSIZE_X,SEEX>(cache->map_memory_cache_dec, sp)
                shift_bitset_cache<MAPSIZE_X,SEEX>(cache->map_memory_cache_ter, sp)
                cache->map_memory_sweep_pending = true
                shift_bitset_cache<MAPSIZE,1>(cache->field_cache, sp)
  # 4. 搬运指针或加载新边缘
  for grid cells (x 按 sp.x 方向遍历, y 同理):
      if grid+sp 不是新边缘（即还在气泡内）:
          for z: copy_grid(grid, grid+sp)              # 指针搬移 + 车辆 sm_pos 重算 (:1379-1391)
                 update_vehicle_list(get_submap_at_grid(grid), z)
      else:
          loadn(grid, true)                            # 新边缘，一次 2x2x21 懒加载/生成 (:1012)
          记录 loaded_grids(grid, z) 到列表
  # 5. 重建车辆层缓存
  rebuild_vehicle_level_caches()                       # :1021
  g->setremoteveh(remoteveh)
  平移 support_cache_dirty 集合的坐标
  # 6. 对刚加载进来的边缘格做 actualize（离线补算），并刷新冲锋（craft）占用
  for loaded_grid: actualize(loaded_grid)              # :1034-1036
  if loaded_grids 非空: reconcile_loaded_items(additive)  # :1040
```

关键细节与工作量：

- **`on_unload` 先于 `set_abs_sub`**：因为 `on_unload` 内部用 `get_abs_sub().xy() + loc` 计算绝对坐标（`map.cpp:1323`）。`on_unload` 的职责是：若该 OMT 的 `map_data_summary` 还是 placeholder，则检查 2×2 submap 的 `player_adjusted_map`；如被玩家改过，就新建一个 `map_data_summary` 副本、拷贝 24×24 的 `passable` 位图、把本 submap 的 12×12 tile 逐格 `passable()` 写入对应象限，再 `overmap_buffer.set_passable`（`map.cpp:1319-1377`，`overmap_map_data_cache.h:32-49`）。代码里三处 TODO 直指这里可优化：“where is there a better option than this manual check?”“TODO: minimize copying?”（`map.cpp:1343,1374`）。
- **`shift_bitset_cache<SIZE,MULTIPLIER>`**（`map.cpp:885-907`）：把 `bitset<SIZE*SIZE>` 整体左右移 `s.x()*MULTIPLIER + s.y()*SIZE*MULTIPLIER` 位；Y 方向移入的 0 天然正确；X 方向移位会从下一行“回卷”过来，所以要循环把新空出的一列（`SIZE-MULTIPLIER` 或 0 起每行 `MULTIPLIER` 位）`reset`。对 `map_memory_cache_dec/ter`（132×132 位）与 `field_cache`（11×11 位）各 21 层都做一次，代价是 21×2×17,424 位 ≈ 73K 位的移动，可忽略。
- **`copy_grid` 不拷贝 submap，只搬指针**：因为 `grid` 里是指向 `MAPBUFFER` 中稳定对象的裸指针，滑动气泡只是重排指针表；被挤出去的最外一行已先被 `on_unload` 更新摘要，其所有权早已归还 `MAPBUFFER`（`saven` 在每次保存时把指针所有权交回，见 §2.5）。真正昂贵的是对每个新边缘 `loadn` 与 `actualize`。
- **`shift` 的实际工作规模 `[推断]`**：每次滑动搬移 `(11-1)×(11-1)×21 = 2100` 个 grid 指针（其中 `copy_grid` 一次，`update_vehicle_list` 一次），`on_unload` `21×21 = 441` 个 submap，`loadn` 对 11 或 21 个新边缘格（直移 11 格、斜移 21 格）各做一次“检查 2×2×21 是否存在 → 若缺则整柱 OMT 生成 → 逐层挂接”，并 `actualize` 最多 `21×21 = 441` 个 submap，每个 `actualize` 扫 144 格并处理物品/车辆/爆炸（见 §2.4）。`vehproceed` 与 `shift` 无关，在每回合 `vehmove` 里。

### 2.3 `map::load`（`src/map.cpp:832-883`）

整张地图读档（`game::load_map` → `here.load(pos_sm, true, pump_events)`，`src/game_io.cpp:241-247`）的顺序：

1. 清空 `traplocs`（按陷阱类型分桶的位置表）、`field_furn_locs`、`field_ter_locs`、`submaps_with_active_items(_dirty)`；`set_abs_sub(w)`；`clear_vehicle_level_caches()`（`:843-851`）。
2. 对 11×11 个 grid 调 `loadn({x,y}, update_vehicle)`，可期间泵事件以维持读档进度条（`:852-859`）。
3. `rebuild_vehicle_level_caches()`（`:860`）。
4. 若不在爆炸处理中：对每个 `gridx,gridy ∈ [0,11)` × `gridz ∈ [-10,10]` 调 `actualize`（最多 2541 次，含 uniform 空壳层）（`:862-877`）。
5. `reconcile_loaded_items(full_rebuild 或 additive)`（`:880-882`）：给读回来的地图/载具物品重新对账（冲锋占用等）。

### 2.4 `loadn` 与 `actualize`（`src/map.cpp:1133-1317`）

`loadn(grid, update_vehicles)`：

- 把气泡内 grid 坐标换为 `grid_abs_sub`、`grid_abs_omt`、`grid_sm_base`（该 OMT 的 (0,0) submap）。
- **完整性子图检查**：双层循环 `gridx,gridy∈{0,1}` 与 `gridz∈[-10,10]` 调 `MAPBUFFER.submap_exists(grid_sm_base.xy() + grid_pos)`，任一缺失置 `map_incomplete`（`:1151-1161`）。`submap_exists` 本身是 O(log n) 的 `std::map::find`，未命中会尝试反序列化（`mapbuffer.cpp:132-146`）。
- 不完整则用 `smallmap`+`swap_map` 生成整个 OMT（`:1163-1168`），生成后再次检查并报 `debugmsg`。
- 逐 Z 层（`zlevels ? -10..10 : abs_sub.z()`）：
  - 标脏 `transparency/seen/outside/floor/pathfinding` 五类缓存（`:1188-1192`）；
  - `MAPBUFFER.lookup_submap(pos)` 取 submap 并 `setsubmap(get_nonant(...))`；
  - `!active_items.empty()` → 记入 `submaps_with_active_items_dirty`；`field_count>0` → 置 `field_cache` 位；
  - 清理无部件的“坏车辆”，否则修正 `veh->sm_pos` 并置 `_main_requires_cleanup`（供析构时重建车辆缓存/重载 NPC）；
  - `update_vehicles` 时把车辆指针加入该层 `level_cache::vehicle_list`（有 loot zone 的也加入 `zone_vehicles`）；
  - `zlevels` 时 `add_tree_tops`；
  - 对 12×12 每一格调用 `temp_based_phase_change_at(p, wgen)`（读档瞬间按当前温度做相变：水/冰等）。

`actualize(grid)`（`:1253-1317`）是“离线补算闸门”：submap 进入气泡时把离线期间状态补到 `calendar::turn`。动作：

- 遍历载具：对每个 part 的 base item `overflow()` 溢出掉落、`veh->refresh()`（`:1261-1268`）；
- `process_items_in_vehicles(*tmpsub)` 与 `process_items_in_submap(*tmpsub, grid)`（把离线期间的腐烂/充能按 `last_touched` 到当前时间补算，见 `map_items.cpp`），随后 `query : explosion_handler::process_explosions()`；
- 逐格 12×12：收集 `furn.emissions` / `terr.emissions` 的位置，登记陷阱到 `traplocs`，`fill_funnels`（z≥0 时），`grow_plant`、`restock_fruits`、`produce_sap`、`rad_scorch`、`decay_cosmetic_fields`（均带 `time_since_last_actualize = turn - tmpsub->last_touched`，`:1270`）；
- 最后 `tmpsub->last_touched = calendar::turn`。

**代价 `[推断]`**：`actualize` 无条件对每个 submap（包括 uniform 空壳层）跑 144 格循环与若干函数调用。读档时最多 `11×11×21=2541` 次、shift 新边缘最多 441 次，每回合约 36.6 万次格点函数调用在读档瞬间一次性释放——这是读档卡顿与滑动边缘卡顿的最可能来源之一；`grow_plant/restock_fruits/produce_sap/rad_scorch` 内部先判地形/标志，但调用本身与取 `furn/ter` 对象仍要做。可优化方向：对 `is_uniform()` 且 `field_count==0` 且无载具的 submap 跳过大部分循环（但必须确保 uniform 层确实没有 `terr.emissions`/陷阱——uniform 只可能是“全同质”地形，若该地形本身有 emission 则不能跳过；`loadn` 生成时 `generate_uniform` 只在 `get_uniform_terrain()` 存在时使用，所以可以据此判定）。

### 2.5 `saven`、`on_unload` 与 `MAPBUFFER.save`

- `map::saven(grid)`（`map.cpp:1071-1096`）：算 `nonant` 下标，取指针；先 `on_unload(relative_origin)`（更新 overmap 摘要）；把 `submap->last_touched = calendar::turn`；`MAPBUFFER.add_submap(abs, submap_to_save)`——**指针版重载**把裸指针包成 `unique_ptr` 再 `release()` 归还所有权（`mapbuffer.cpp:92-102`，`FIXME: get rid of this overload and make submap ownership semantics sane`）。`map::save()` 对 11×11×21 全部调用（`map.cpp:817-830`）。
- `game::save_maps()` 顺序：`here.save()`（全部归还给 MAPBUFFER）→ `overmap_buffer.save()` → `MAPBUFFER.save()`（`src/game_io.cpp:586-599`）；`MAPBUFFER.save()` 把气泡外已归还的 submap 写完即删，气泡内保留（`mapbuffer.cpp:221-225`），每 500ms 泵一次 UI 事件刷新“Please wait as the map saves [x/y]”（`:191-203`）。
- `mapbuffer::save_quad`（`mapbuffer.cpp:233-361`）：
  - 一个 OMT 对应的 4 个 submap（`zero,south,east,south_east`）写成 `maps/<seg_x.seg_y.seg_z>/<omt_x.omt_y.omt_z>.map` 的 JSON 数组，每项含 `version`、`coordinates` 与 `submap::store`；
  - 若 4 个全是 uniform：直接跳过写盘（`if( delete_after_save )` 则标记删除），除非它是 `reverted`（曾从非 uniform 退回 uniform，必须落盘以覆盖旧文件/触发删文件）；
  - 注释给出关键量化：“The number of uniform submaps is so enormous that the filesystem overhead for this step of just checking if the quad exists approaches 70% of the total cost of saving the mapbuffer, in one test save I had.”（`:253-255`）；
  - 压缩存档开启时使用 `zzip`（`maps/<seg>.zzip` + 全局字典 `maps.dict`），每 quad `add_file` 后 `compact_to(tmp, 2.0)`（zstd 帧合并）再原子改名（`:337-360`）。
- `mapbuffer::unserialize_submaps`（`mapbuffer.cpp:365-425`）：先算 OMT 找 quad 文件，读 JSON（流式 API，注释说明“reading in way too many entities… using json streaming API”，`:363-364`），`deserialize` 逐 submap 读 `version` 后按成员名分派 `submap::load`（`mapbuffer.cpp:427-452`）；读完对缺失的 uniform 子图调用 `generate_uniform_omt(project_to<sm>(om_addr), oter_id)` 补齐（`:417-418`），再返回请求的 submap。
- `mapbuffer::submap_exists` 与 `_approx`：`_approx` 只检查文件是否存在而不把 4 个 submap 读进内存（压缩时打开 zzip 查文件名，`mapbuffer.cpp:148-176`），供 overmap UI 用（`overmap_ui.cpp:942`）。

### 2.6 `map::vehmove` 与 `vehproceed`（载具的回合内推进）

`map::vehmove()`（`src/map_vehicle.cpp:423-501`）：

1. 逐层把 `level_cache::vehicle_list` 里的车收进 `vehicle_list`，先处理跟随/巡逻 AI、`gain_moves`、`slow_leak`（`:430-448`）；
2. **有界推进循环**：`for( int count = 0; count < 100; count++ ) if( !vehproceed( vehicle_list ) ) break;`（`:450-456`）。注释解释 15 只够 3 辆 >50mph 车或 15 辆慢车，“But 15 is too low for V12 death-bikes, let's put 100 here”。
3. `vehproceed(vehicle_list)`（`:503-536`）：第一遍挑 `of_turn`（剩余行动点）最大的车；若没有，再找正在下落或旋翼机且 z 变化非 0 的车；没有则返回 false。选中后调用 `cur_veh->v->act_on_map(*this)`，若车辆被摧毁/移除（`act_on_map` 返回 nullptr）则整套 `vehicle_list = get_vehicles()` 重建（`:530-533`）——典型的“集合在迭代中被外部修改”的处理：用返回值判空并重置列表。
4. 之后：对 `dirty_vehicle_list` 副本逐辆 `part_removal_cleanup`；把所有车与其连接车（跨车连接、拖车）去重后排序，逐辆 `process_effects/recalculate_enchantment_cache/idle(on_map)`；`resolve_off_map_grid_generation`、`resolve_appliance_grid_power`、`zone_manager::cache_vzones`（`:457-500`）。

对自研的映射：这是一个**“按行动点最大者优先、有界次数、每次可能修改列表”**的确定性调度器，和 `do_turn` 对怪物/ NPC 的“moves>0 且 guard<10”子循环同构（主报告 §2.4）。WorldBox-like 若要让“载具/军队”在一帧内移动多格，可直接用 `of_turn` 这种“剩余时间片”字段 + 每帧最多 N 次的循环。

---

## 3. 缓存体系：`level_cache` 字段表、脏标记、generation 与内存预算

### 3.1 `level_cache` 结构（`src/level_cache.h:30-197`）

`level_cache` 每 Z 层一份，放在 `map::caches`（`std::array<std::unique_ptr<level_cache, level_cache_free>, 21>`，`map.h:2400`），按需由 `get_cache(z)`/`access_cache(z)` 分配（`map_cache.cpp:379-405`），空槽懒分配且来自空闲池：

- `level_cache_default_zero_members`（`level_cache.h:30-105`）：可平凡拷贝的“全零即合法”字段块，`static_assert(std::is_trivially_copyable_v<...>)`（`:106-108`）。`level_cache::clear()` 用一次 `std::memset` 清零，并点名 MSVC：“Some compilers, looking at you msvc, aren't smart enough to turn this into a single fused memset… This murders map test performance.”（`level_cache.cpp:16-27`）。
- `level_cache` 追加脏位图与代数（`:110-196`）。

字段表（类型/语义/尺寸；尺寸按 `MAPSIZE_X=MAPSIZE_Y=132` 推算，`[推断]` 仅指字节估算，类型均为源码原文）：

| 字段 | 类型 | 语义 | 每层占用 `[推断]` |
|---|---|---|---|
| `lm` | `mdarray<four_quadrants, point_bub_ms>` | 每格四象限光强（`four_quadrants` = `float[4]`，`shadowcasting.h:38-66`） | 132×132×16 B ≈ 279 KB |
| `sun_lm` | `mdarray<four_quadrants>` | 仅太阳光，每层 `lm` 的起点（`lightmap.cpp:607-617` 复制） | 279 KB |
| `sm` | `mdarray<float>` | 每格最强光源原始亮度（判断 `lit_level::BRIGHT`） | 70 KB |
| `light_color_cache` | `mdarray<light_color_rgb>` | 每格 RGB 光色能量（`light_color_rgb` = 3 float，`lightmap.h:61-89`） | 209 KB |
| `light_source_buffer` | `mdarray<buffered_light_source>` | 批量光源暂存：`float luminance` + `light_color_rgb color` | 279 KB |
| `outside_cache` | `mdarray<bool>` | 是否露天（受阳光/雨）；室内为 false | 17 KB |
| `floor_cache` | `mdarray<bool>` | 是否有“地板/支撑”阻断上下层视线（`no floor gap` 时为 false） | 17 KB |
| `transparency_cache` | `mdarray<float>` | 光透明度，单位见 `lightmap.h:27-45`（空气 `2.3/60≈0.0383`） | 70 KB |
| `transparent_cache_wo_fields` | `array<bitset<132>,132>` | 不考虑字段的“是否透光”位图（物种寻路可达性缓存失效用） | ≈ 2.2 KB |
| `sight_cache` | `mdarray<float>` | 视线透明度：`TRANSLUCENT` 地形/家具挡视线但不挡光 | 70 KB |
| `sight_cache_wo_fields` | `array<bitset<132>,132>` | 不考虑字段的“是否通视”位图 | ≈ 2.2 KB |
| `vehicle_opaque_cache` | `mdarray<bool>` | 不透明载具部件覆盖格 | 17 KB |
| `transparency_outside` / `transparency_vehicle_opaque` | `mdarray<bool>` | 上次透明度构建时读到的输入快照，用于差异比对 | 各 17 KB |
| `vision_transparency_cache` | `mdarray<float>` | 给视野投射用：通常等于 `sight_cache`，再叠加“蹲/趴遮挡”覆盖层 | 70 KB |
| `seen_cache` | `mdarray<float>` | 玩家（与镜面）视野可见度 0..1；`VISIBILITY_FULL=1.0` | 70 KB |
| `camera_cache` | `mdarray<float>` | 怪物/载具摄像头视野（各自投射后按 `max` 合并） | 70 KB |
| `ledge_hidden` | `array<bitset<132>,132>` | 被楼层边缘遮挡的格（每次 cast 前清空） | ≈ 2.2 KB |
| `visibility_cache` | `mdarray<lit_level>` | 最终每格可见等级（`uint8` 枚举，`lightmap.h:96-104`） | 17 KB |
| `map_memory_cache_dec` / `_ter` | `bitset<132*132>` | 待写入地图记忆的装饰/地形脏位（1=干净，取反使用于 `is_dirty`） | 各 ≈ 2.2 KB |
| `field_cache` | `bitset<11*11>` | 哪些 submap 有字段，`process_fields` 只看置位子图 | 16 B |
| 脏位/代数 | `bitset<121> transparency_cache_dirty`、`vision_transparency_dirty` | submap 级脏位图（索引 `smx*MAPSIZE+smy`） | 16 B×2 |
| `sight_revision` / `geometry_revision` / `field_revision` / `lightmap_generation` / `sun_revision` / `visibility_generation` / `lightmap_sun_revision` | `uint64_t` | 进程全局单调代数（`next_cache_generation()`，`level_cache.cpp:10-14`），用于“输入是否变化”比对 | 56 B |
| `built_sight_penalty`、`outside_rewritten`、`outside_cache_dirty`、`floor_cache_dirty`、`seen_cache_dirty`、`lightmap_dirty`、`light_full`、`light_changes_by_turn`、`light_tint`、`sun_uniform`、`map_memory_sweep_pending`、`has_colored_lights`、`no_floor_gaps`、`natural_light_level_cache` | 标量 | 见 `level_cache.h:126-176` 注释 | 少量 |
| `vision_observer_overrides` | `vector<pair<point_bub_ms,float>>` | 玩家蹲/趴时遮挡的 8 邻格覆盖及其恢复值 | 动态 |
| `vehicle_list` / `zone_vehicles` | `set<vehicle*>` | 本层载具索引 | 动态 |
| `veh_cache_cleared` / `veh_exists_at` / `veh_cached_parts` | bool / `bitset<132*132>` / `unordered_map<tripoint_bub_ms,pair<vehicle*,int>>` | 载具部件查询缓存（`get_veh_exists_at`、`get_veh_cached_parts`） | ≈ 2.2 KB+动态 |

**内存估算 `[推断]`**：单层 mdarray 合计约 `279+279+70+209+279+17+17+70+70+17+17+70+70+70+17 ≈ 1,491 KB ≈ 1.46 MiB`，加位图/小项约 1.5 MiB。21 层若全部分配（读档或 shift 后每个 z 都会被 `set_*_cache_dirty`/`build_*` 触碰）约 **32–33 MiB**。`pathfinding_caches` 同样是 21 份 `pathfinding_cache`（`map.h:2402`），每份含 132×132 的 `PathfindingFlags` 数组（`src/pathfinding.h:134-141`），若 `PathfindingFlags` 为 1–4 字节则合计约 0.4–1.5 MiB。`scent_map::grscent` 是 132×132 `int` = 69,696 B ≈ 68 KiB（`scent_map.h:51-53`）。`lru_cache<point,char>` 4 个、上限各 100,000 条（见 §3.3）。

### 3.2 generation 协议（全局单调版本号）

`next_cache_generation()` 是进程级 `static uint64_t last = 0; return ++last;`（`level_cache.cpp:10-14`），注释：“process wide count: equal generations mean the same cache state, even across map instances. 64 bits do not wrap in practice”（`level_cache.h:23-25`）。各文件用它维护“输入是否变化”：

- 场景层：`build_transparency_cache` 结束时若结果有变→ `sight_revision = next(); last_scene_change = sight_revision`（`lightmap.cpp:292-295`）。`geometry_revision`（地形/家具/地板/载具变化）、`field_revision`（字段变化）在别处写入（`level_cache.h:136-140` 注释）。
- 视野：`build_scene_caches`/`build_map_cache` 之后，`update_visibility_cache` 为每层拼一个 `visibility_inputs`（`pos, fov_generation, lightmap_generation, sight_revision, field_revision, forced, aim_generation, vision_threshold, clairvoyance, unimpaired_range, g_light_level, boomered, aiming`，`map.h:142-167`），与该层上次的 `visibility_keys[z+10]` 比对，若相等直接 `continue`（`map_cache.cpp:100-127`）。
- 太阳光：`update_sunlight` 把 0..10 层的自然光与每层 `sight_revision/geometry_revision` 组成 vector，与上次快照相等则跳过 `build_sunlight_cache`（`map_visibility.cpp:553-573`）。
- 光照：`generate_lightmap` 在 `light_full && !lightmap_dirty && same_tint && lightmap_sun_revision == sun_revision` 时直接返回（`lightmap.cpp:597-600`），成功后 `lightmap_generation = next()`（`:912`）。
- 视野可达：`level_reached_by_cast` 用 `level_reached_generation == seen_cache_generation` 缓存“该层是否有任何 cast 到达”（`map_visibility.cpp:512-533`）。
- `skew_vision_caches`：`sees()` 用 `skew_vision_scene_stamp != last_scene_change` 判定场景是否变过，变了就清空全部 4 个 LRU（`map_visibility.cpp:247-252`）。

**设计要点**：CDDA 的“代数”是**全局单调计数、比较相等**，不是每层自增的局部版本；好处是跨 map 实例（tinymap 与大图）也语义一致，坏处是任何一层的任何变化都会让全局计数前进，跨层的 `sees` 缓存（`last_scene_change`）一次变化全部作废（`skew_vision_scenes_stamp`），不做精细分区。

### 3.3 `lru_cache` 与视野缓存

`src/lru_cache.h` 是 `std::list<pair<K,V>>` + `unordered_map<K, list::iterator>` 的经典 LRU：`get` 命中后 `splice` 到队尾，`insert(limit, k, v)` 超出 `limit` 从队头驱逐。`map` 拥有 4 个 `skew_vision_caches`（`trace ∈ {optical, physical}` × `with_fields ∈ {true,false}`），`sees()` 每次结果以 `sees_cache_key(F,T)` 为键插入，**上限 100,000**（`map_visibility.cpp:287-289, 322-324`）。键是 `point(min.x<<20 | min.y<<10 | (min.z+10), max.x<<20 | ...)`（`:227-238`），即把起止三角点规范化后各压进一个 `int`；上方注释承认这不是哈希函数，“account for the complete lack of entropy in the top 16 bits”（`:225-226`）。

### 3.4 场景缓存构建顺序（`map::build_map_cache`，`src/map_cache.cpp:209-377`）

每次进入主循环后段（`do_turn.cpp:791` 调用 `m.build_map_cache(levz, true)`，**跳过光图**）或绘制/切换 Z 时调用。步骤：

1. `build_scene_caches()`（`:176-199`）：对全部 Z 层依次 `build_outside_cache(z)`、`build_floor_cache(z)`（仅当 `*_dirty`，见 §4.1/§4.2），清除 `vehicle_opaque_cache`；第二遍 `do_vehicle_caching(z)`（车辆部件标记室内/不透明，并影响相邻层 `floor_cache`）；第三遍 `build_transparency_cache(z)`。之所以分三遍，注释：“needs a separate pass as it changes the caches on neighbour z-levels (e.g. floor_cache); otherwise such changes might be overwritten by main cache-building logic”（`:189-190`）。
2. 对所有 Z 层：`build_vision_transparency_cache(z)` 并把 `seen_cache_dirty` 汇总（`:214-219`）。
3. **相机输入**：从 `avatar.get_active_moncams()` 构造 `moncams`，与上次比对置 `camera_cache_dirty`（`:221-231`）。
4. **玩家 FOV 输入**：`p = 玩家绝对位置`、`sr = unimpaired_range()`、`eye = eye_level(u)`、`vision_parts_key(...)`（载具镜子/摄像头/控制器的状态摘要向量）；只要 `avatar_fov_pos/range/eye_level/vision_parts` 任一变化或 `seen_cache_dirty` 或 `camera_cache_dirty`，就清空所有层的 `camera_cache` 与 `ledge_hidden`、推进 `seen_cache_generation`、调用 `build_seen_cache(...)`（`:232-270`）。
5. **动态光源集合比对**（`:281-357`）：每帧把玩家、所有 NPC（`active_light()` + onfire 8 / haslight 4）、所有非虚幻怪物（`luminance()` + onfire 8）、以及各层 `vehicle_list` 的 `lights()`（含锥形灯按 `cone_light_luminance` 聚合、方向取整度数）收集成 `vector<light_source_state>{light, pos, dir}`。与上次 `cached_light_sources` 不相等时，只对“集合有变化的层”调用 `set_lightmap_cache_dirty(z)`。注释说明为何用 `level_cache` 的车辆列表而不是每个 submap：“walking every submap costs more than the rest of a stationary build”（`:311-312`）。
6. `seen_cache_dirty` 时 `refresh_vision_levels()`（计算 `vision_levels_list`：玩家层 + 下方可达层，`map_visibility.cpp:535-546`）。
7. 若 `!skip_lightmap`：`update_sunlight()` → `generate_lightmap(zlev)` → 对 `vision_levels_list` 里其余 z 也 `generate_lightmap(z)` → 对“不在本层也不在 vision_levels_list 但 `light_full`”的层调用 `set_sunlight_only(z)`（`map_cache.cpp:362-376`）。

**成本模型 `[推断]`**：这是每回合都会走的“固定预算”：无变化回合的代价是：构建 `moncams`、`vision_parts`、动态光源向量（遍历所有 NPC/怪物/车辆灯）、比较两个 `vector<light_source_state>`（线性逐项 `==`）。在怪物数量上千或车辆多的场景，仅“向量构造 + 比较”就不便宜；但比起全层重算它便宜得多。值得借鉴的是**把“外部不可见状态”编码成可比较的小结构体列表**来判脏，而不是要求每个修改点都记得调 `mark_dirty`（对比 `outside_cache/vehicle_opaque` 用 `memcmp` 整块比对，`lightmap.cpp:166-185`）。

### 3.5 空闲缓存池与空对象

- `map::free_cache_pool`：`static std::list<std::unique_ptr<level_cache>>`，`level_cache_free` 删除器把对象放回池子而不归还 OS（`map.h:2391-2396`），`alloc_cache()` 复用并 `clear()`（`map_cache.cpp:55-68`）。这避免了 tinymap/生成临时 map 反复分配 1.5 MiB 级缓存造成的抖动。
- `static level_cache nullcache`（`map_cache.cpp:53`）用于越界 Z：`access_cache` 越界时 `debugmsg` 并返回它，保证不崩。
- `static submap null_submap`（`map.cpp:103`）：`maptile_at` 越界时返回指向它的 `maptile`（`map.cpp:105-121`），让上层可以用统一调用链处理越界格而不必处处判空。
