# 18-cataclysm-dda 二次深挖专项：地图数据层级 · 环境传播（光照/视野/温度/气味）· 数据驱动与校验 · 存档迁移 · 性能手法

> 本文件为 `reports/18-cataclysm-dda/REPORT.md` 的**独立专项补充**，不修改主报告，也不重复其概览性论述。所有行号来自 `repos/18-cataclysm-dda` 2026-12-17 快照（HEAD `45f787bc`，2026-12-16 20:34:42 -0600）。所有算术推导、内存估算与未直接读到结论处均标 `[推断]`；直接读到的源码事实给出 `路径:行号`。
>
> 读法建议：第 1–3 章是地图结构与生命周期（骨架），第 4–5 章是四个“场”（光照/视野/透明度/气味/温度）的真实更新算法与频率，第 6–7 章是数据驱动/校验与存档迁移，第 8 章把前七章里的性能手法汇成可操作清单并附“代价”，第 9 章是可迁移模式，第 10 章是避坑清单，第 11 章是未验证项。

---

> **快照警告**：本项目上游为高频开发仓库，行号会随提交漂移。本专项所有锚点以 2026-12-17 快照（`git log -1` = `45f787bc50ace164ddb579be5caafea398881d56`，2026-12-16 20:34:42 -0600）为准；复核时先 `git -C repos/18-cataclysm-dda checkout 45f787bc`（只读核对，勿在仓库内改动）或用函数名在 `src/` 中重新检索。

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
- **`tinymap`/`smallmap`/`fake_map`（局域临时地图）**：`tinymap` 私有继承 `map`，只覆盖单个 OMT 或单 Z 层（`src/map.h:2626-2638`，`tinymap() : map(2,false)`）；`smallmap() : tinymap(2,true)` 覆盖一个 OMT 的 2×2 submap × 21 层（`map.h:2883-2886`）。配合 `swap_map`（`src/current_map.h:29-39`，`current_map.cpp:11-20`）在构造期间把 `get_map()` 指向临时地图，用于 OMT 生成/爆炸/建造；`map::loadn` 发现 2×2×21 个 submap 不全时就构造 `smallmap tmp_map; swap_map swap(*tmp_map.cast_to_map()); tmp_map.generate(...)`（`src/map.cpp:1163-1168`）。`fake_map` 用预建的 `temp_submaps_` 撑起一块纯地形测试地图（`map.h:2866-2881`，`map.cpp:1461-1507`）。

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
                 shift_monsters({shift,0})                      src/game.cpp:10339
                 for npc: npc->shift(shift); 出界则 on_unload+从 active_npc 移除  src/game.cpp:10343-10357
                 scent.shift( shift_ms )                        src/game.cpp:10359
                 u.setpos(...)                                  src/game.cpp:10364
                 load_npcs()                                    src/game.cpp:10370
                 for zlev in -10..10: here.invalidate_map_cache(zlev)  src/game.cpp:10373-10375
                 here.build_map_cache( here.get_abs_sub().z() ) src/game.cpp:10376
                 here.spawn_monsters(false); update_overmap_seen()  src/game.cpp:10380-10383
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

**设计要点**：CDDA 的“代数”是**全局单调计数、比较相等**，不是每层自增的局部版本；好处是跨 map 实例（tinymap 与大图）也语义一致，坏处是任何一层的任何变化都会让全局计数前进，跨层的 `sees` 缓存（`last_scene_change`）一次变化全部作废（`skew_vision_scene_stamp`），不做精细分区。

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

---

## 4. 环境“场”之一：透明度、光照、视野、可见性

CDDA 的“光/视野”不是一套算法，而是**五张逐层网格 + 三套投射器 + 两层缓存**：

| 网格/缓存 | 写入者 | 读用途 |
|---|---|---|
| `outside_cache` | `build_outside_cache` | 阳光/雨/温度/透明度惩罚/扇区判定 |
| `floor_cache` | `build_floor_cache` | 上下层视线是否被楼板挡住、阳光能否穿过 |
| `transparency_cache` | `build_transparency_cache` | 灯光投射衰减；`is_transparent()` |
| `sight_cache` | 同上（`TRANSLUCENT` 时置 0） | 3D 视野投射；`is_sight_clear()` |
| `vision_transparency_cache` | `build_vision_transparency_cache` | 玩家 FOV 投射（叠加蹲/趴遮挡覆盖） |
| `seen_cache` / `camera_cache` | `build_seen_cache` 的 `cast_zlight` | `apparent_light_at`、`Creature::sees`、怪物注意 |
| `lm` / `sun_lm` / `sm` / `light_color_cache` | `build_sunlight_cache` + `generate_lightmap` | 每格亮度与颜色、显示 |
| `visibility_cache` | `update_visibility_cache` | 终端/瓦片渲染查询 |

### 4.1 `outside_cache`：三态+padding 技巧（`src/map_architectural.cpp:800-858`）

- 只对 `outside_cache_dirty` 的层执行；z<0 一律全 false（地下不露天，`build_outside_cache` 直接 `uninitialized_fill_n(..., MAPSIZE_X*MAPSIZE_Y, false)` 并清脏，`:816-821`）。
- 建一个比气泡每边大 1 的 `padded_cache(MAPSIZE_X+2, MAPSIZE_Y+2)` 并全填 true（“Make a bigger cache to avoid bounds checking”，`:808-812, 823`）；遍历每个 submap 的 12×12 格，若地形或家具带 `TFLAG_INDOORS`，就把该格在 padded 中的 **3×3 邻域**置 false（`:834-848`）——这样墙/门格本身也因旁边有室内格而被标为“非露天”；最后按列 `std::copy_n(&padded_cache[x+1][1], 144, &outside_cache[x][0])` 拷回（`:853-855`）。置 `outside_rewritten = true` 通知透明度构建“输入变了，需要比对”（`:815`）。

### 4.2 `floor_cache`：楼板/支撑位图（`src/map_architectural.cpp:959-1015`）

- 只对 `floor_cache_dirty` 的层执行；整层先填 true 并置 `no_floor_gaps=true`，然后逐 submap 逐格看当前层地形是否 `has_floor_gap_flag(terrain)`（`NO_FLOOR`、`NO_FLOOR_WATER`、`GOES_DOWN`、`TRANSPARENT_FLOOR` 等，注释在 `level_cache.h:51-57`）：
  - 若有缺口，但**下一层同一格**的家具带 `TFLAG_SUN_ROOF_ABOVE`，则保留 true（`:996-999`）；
  - 否则该格 `floor_cache=false` 且 `no_floor_gaps=false`（`:1000-1002`）。
- 末尾清脏；若 `zlevels` 且确实重新算了，把本层 `seen_cache_dirty = true`，注释：“a floor gates every view across it, wherever a cast reached, so the next cache build recasts however this rebuild was reached”（`:1010-1014`）。这正是 `do_turn.cpp:759` 在怪物移动前单独调用 `build_floor_caches()` 的原因（门/地板被打开后重算）。
- `map::get_inter_level_visibility`（`:936-957`）用 `no_floor_gaps` 位向上下扫描哪些 Z 层可以互相看见；注释希望有性能需求时把它预计算进 `map_cache`（“If this ever shows up on profiling, maybe prepopulate one of these in the map cache for each level”）。

### 4.3 `build_transparency_cache`：按 submap 位图的局部重算（`src/lightmap.cpp:187-302`）

流程：

1. **输入变化检测**：若天气的 `sight_penalty` 与 `built_sight_penalty` 不同 → 整层 `transparency_cache_dirty.set()`（`:201-203`）；否则若 `outside_rewritten` 为真，用 `mark_changed_submaps_dirty(map_cache, outside_cache, transparency_outside, my_MAPSIZE)` 把输入副本与当前数组逐格比较，只把**有差异的 submap** 记脏；`vehicle_opaque_any` 或上次有载具不透明同样比对（`:205-212`）。`mark_changed_submaps_dirty` 先 `memcmp` 整块，相同直接返回；否则按 submap 逐列 `std::equal`（`:166-185`）。这是一个只 O(气泡格数) 的扫描，但只在相应输入被标记重写时才发生。
2. `transparency_cache_dirty.none()` 时直接返回 false（`:216-218`）。
3. 遍历被置脏的 submap（`dirty[smx*MAPSIZE+smy]`，`:242-246`）。每格：
   - 若 `vehicle_opaque` 或地形/家具任一不 `transparent` → `write(p, SOLID, false, SOLID, false)`；
   - 否则 `value = LIGHT_TRANSPARENCY_OPEN_AIR`；若该格 `outside_cache` 为真，`value *= sight_penalty`（雨水/雾/雪造成的能见度衰减折进透明度的方式，`:263-266`）；
   - `value_wo_fields = value`；对格上每种字段：若强度级 `transparent` 则跳过，否则 `value *= i_level.translucency`（多字段累乘，`:268-275`）；
   - `sight_blocked = blocks_sight(ter, furn)`（`TFLAG_TRANSLUCENT` 地形/家具，`:158-162`）；写入 `transparency_cache = value`、`transparent_cache_wo_fields = value_wo_fields > SOLID`、`sight_cache = sight_blocked ? SOLID : value`、`sight_cache_wo_fields = !sight_blocked && value_wo_fields > SOLID`（`:277-280`）。
4. `write` 回调（`:224-239`）负责“是否变了”：只有该格四值任一变化且 `cast_reached(p)`（当前 `seen_cache`/`camera_cache` >0 或被 ledge 隐藏，`map_visibility.cpp:64-69`）成立时才置 `seen_cache_dirty = true`——**变化发生在玩家看不到的地方不会触发重投视野**。
5. 收尾：把当前 `outside_cache`、`vehicle_opaque` 拷进 `transparency_outside`/`transparency_vehicle_opaque` 快照，记录 `built_sight_penalty`；`vision_transparency_dirty |= transparency_cache_dirty`；清空 `transparency_cache_dirty`；若有变化推进 `sight_revision` 并设 `last_scene_change`；若 `transparent_cache_wo_fields` 位图整体变了且是主地图，调用 `get_creature_tracker().invalidate_reachability_cache()`（`:286-300`）。

`build_vision_transparency_cache`（`:328-385`）把 `sight_cache` 按 `vision_transparency_dirty` 拷进 `vision_transparency_cache`，并叠加“观察者姿态遮挡”：`observer_vision_overrides(zlev)`（`:304-326`）——玩家在蹲/趴/四足奔跑时，检查 8 邻格 `coverage>=30`（家具/地形掩体值）的格，把它在 `vision_transparency_cache` 临时置 `SOLID`；离开姿态或移动时按 `vision_observer_overrides` 列表恢复原值。这些覆盖只在“玩家自己那一层”生效，注释特别说明“other observers trace sight_cache, so cover the avatar crouches behind hides nothing from them”（`:314-315`）。

### 4.4 太阳光 `build_sunlight_cache`：三态快速路径（`src/lightmap.cpp:409-551`）

注释直接给出算法：“raytraces starting at the upper limit of the simulated area descending toward the lower limit. Since it's sunlight, the rays are parallel. Each layer consults the next layer up…”（`:409-412`）。

- 起点 `zlev_max = min(calc_max_populated_zlev()+1, OVERMAP_HEIGHT)`；其上所有层直接填 `sun_uniform = g->natural_light_level(0)`（不必逐格，`:420-425`）。
- 状态机：`fully_outside`（此前所有层都完全露天，无楼板、透明度≥空气）与 `fully_inside`（此前光已被完全挡光）。
  - `fully_inside`：整层填 `inside_light_level` 后 `continue`（`:454-457`）；
  - `fully_outside`：整层填 `outside_light_level`，然后**顺带**扫描本层算下一层的 `fully_outside/fully_inside`（注释强调 `&&` 短路语义必须保留，`:461-482`）；
  - 混合态（`:487-549`）：逐格查“自身 + 四邻居”（`cardinals = {zero,north,west,east,south}`），对上层的 `prev_lm` 四象限取 `max()`：
    ```
    if prev_transparency > SOLID && !prev_floor && prev_max_light > 0:
        light_level = clamp( prev_max_light * LIGHT_TRANSPARENCY_OPEN_AIR / prev_transparency,
                             inside_light_level, prev_max_light )
        中心( i=0 )：lm[x][y].fill(light_level)
        方向邻居( i=1..4 )：只写该方向对应的两个象限（dir_quadrants 表）
        fully_inside &= light_level <= inside_light_level
    ```
  其中 `outside_light_level = natural_light_level(0)`，`inside_light_level = (zlev>=0 && outside_light_level > LIGHT_SOURCE_BRIGHT) ? LIGHT_AMBIENT_DIM*0.8 : LIGHT_AMBIENT_LOW`（`:448-451`，即晴天白天室内基线 4.0、夜里/地下 3.5）。`outside_cache` 为真的格会把上层透明度除以 `sight_penalty` 以抵消天气对露天的衰减（`:525-529`）。
- 已知近似与 TODO：`zlev<0` 开放向天时不正确（`:449`）；不做斜射（只做垂直+四方向 1 格平移，`:484-486`）。

### 4.5 人工光 `generate_lightmap`：批量缓冲 + 八分象限投射（`src/lightmap.cpp:581-913`）

1. **快速返回**：若 `light_full && !lightmap_dirty && same_tint && lightmap_sun_revision == sun_revision` 则返回（`:595-600`）。`ddc`（黎明/黄昏与天气色调）= `{max(twilight, weather) 各通道}`（`:586-593`）。
2. `lm = sun_lm`（或整层 `sun_uniform` 填充），`sm`、`light_color_cache` 清零（`:612-620`）。
3. **批量光源缓冲**：`light_source_buffer` 全清。注释给出量化：“a burning hospital can produce significant slowdown… unbuffered: 12^2 × (160×4) = apply_light_ray × 92160；buffered: (12×4) × 160 = × 7680”（`:622-630, 862-866`）。`add_light_source(p, lum, color)` 对每格只保留**最大亮度**（去重）与**按亮度加权累加的颜色**（`:915-928`）。
4. 若 `ddc` 有颜色：扫描 `lm` 中超过室内基线的格（即阳光直射处），写入 `light_color_cache` 并置 `has_colored_lights`（`:649-671`）。
5. 玩家/NPC 光源 `apply_character_light`（onfire 8 / haslight 4 / 手持 `active_light()>3.5`，持有亮度 ≥4 时给添加 `haslight` 1 回合并判是否 > 环境-0.5，`:387-407, 676-684`）。
6. 逐 submap 逐格（`:688-763`）：
   - **建筑外/内交界补光**：对非露天或被上层楼板覆盖的格，查四邻居中露天且无楼板者，取 `min(natural_light, 邻格 lm.max())` 作为“从门口/窗口渗入的光”，按方向做 `apply_directional_light`（不透明邻居写两象限，透明写四象限，`:700-727`）。
   - 若 `submap->get_lum(sx,sy) != 0`（发光物品计数）：遍历该格物品 `add_light_from_items` → `add_item_light_recursive` 递归进入透明容器口袋（`:128-155, 729-739`）；若有任何发光物品置 `light_changes_by_turn=true`（燃烧物可能随时灭）。
   - 地形 `light_emitted`、家具 `light_emitted`、字段各强度级 `light_emitted` → `add_light_source`；字段的 `local_light_override >= 0` 记入 `lm_override` 最后覆盖（`:741-759`）。
7. 怪物（非幻觉）：onfire 8；`luminance()>0` 加光源（`:765-782`）。
8. **载具灯**（`:785-860`）：`vehicle::lights()` 收集灯部件，`cone_light_luminance(lights)` 算锥灯聚合亮度；按标志分派：`VPFLAG_CONE_LIGHT`（45° 弧）、`VPFLAG_WIDE_CONE_LIGHT`（90°）、`VPFLAG_HALF_CIRCLE_LIGHT`（180°，墙挂的向前偏移一格）、`VPFLAG_CIRCLE_LIGHT`（带 `ODDTURN/EVENTURN` 奇偶回合开关，并置 `light_changes_by_turn`）；其余 `add_light_source(bonus)`。载具各 cargo 部件里未遮盖（无 `COVERED`）格上的发光物品也加入。
9. **统一投射缓冲**：对气泡每格，若 `light_source_buffer` 亮度 >0 → `apply_light_source(p, lum)`（`:867-873`）；`lm_override` 覆盖；若 `has_colored_lights` 做一次 **3×3 盒式模糊**（`static` 复用的 `blur_buf`，`:882-910`）以减少象限接缝；最后 `lightmap_generation = next()` 发布。

**衰减公式**（`src/lightmap.cpp:1573-1600`，`shadowcasting.h:109-118`）：
```
fastexp(x)  = Schraudolph 近似指数（两次整数乘加 + 浮点除，无 libm 调用）
light_calc(numerator, transparency, distance) = numerator / ( fastexp(transparency * distance) * distance )
light_check(transparency, intensity) = transparency > SOLID(0) && intensity > LIGHT_AMBIENT_LOW(3.5)
accumulate_transparency(cum, current, distance) = ((distance-1)*cum + current) / distance   # 沿路径的累积平均透明度
```
即**亮度按 `1/d · e^{-t·d}` 衰减**，`t` 是路径上透明度的移动平均（每次 `castLight` 递归带 `accumulate(...)`），而 `LIGHT_TRANSPARENCY_OPEN_AIR = 2.3/60` 保证干净空气里 60 格处 `e^{-2.3}≈0.1`，正好落到 `LIGHT_AMBIENT_LOW` 级别（`lightmap.h:41-45`）。

**八分象限递归投射 `castLight<xx,xy,yx,yy>`**（`lightmap.cpp:1227-1330`）：模板参数是 2×2 变换矩阵，8 个象限各实例化一次（`castLightAll`，`:1332-1359`）。核心是经典递归阴影投射：
- 逐行 `distance = row..radius`（`radius = MAX_VIEW_DISTANCE - offsetDistance`），行内 `delta.x` 从 `-distance + max(ceil(away*(-distance-0.5)),0)` 扫到 0；
- 用 `trailingEdge/leadingEdge` 斜率区间做精确覆盖，`end > trailingEdge` 提前 break；
- 对每格按 `check(new_transparency, last_intensity)` 决定写入 `default_` 象限（可透）还是 `quad` 象限（不透明，给四象限着色）；
- 遇到透明度变化时，若前一段可透则**递归**投射 `(distance+1, start, trailingEdge, accumulate(...))`；用 `start = trailingEdge` 或 `newStart` 更新区间；
- 距离可用 `trigdist`（预计算 2D 欧氏距离 LUT `trig_dist_2d_lut()`，`lightmap.cpp:1188-1215`，注释“Eliminates sqrt calls from the hottest code path”）或 Chebyshev（`max(|dx|,|dy|)`）。
- 带 `with_color` 模板参数时在同一遍历中把 `source_color * last_intensity` 以逐通道 `max` 写入 `light_color_cache`（`:1288-1294`），不额外开一次遍历。
- `apply_light_source` 还有**邻格去重**：若北/南/东/西相邻缓冲光源亮度 ≥ 本格亮度，则跳过投向那个方向的 2 个象限（`north/south/east/west` 四个布尔量，`:1653-1694`），这是 12×12 火场射线从 92,160 降到 7,680 的直接原因。

`apply_light_arc`（`:1747-1841`）用于锥形灯：先 `apply_light_source(p, LIGHT_SOURCE_LOCAL=0.1)` 看点，再把 `[angle-wide/2, angle+wide/2]` 区间按每 45° 拆到 8 个象限，用 `tan/cot` 把角度区间转换成 `castLight` 的 `start/end` 斜率，只投射该扇区。`apply_light_ray`（`:1843-1932`）是另一条**不使用 `castLight` 的手写 Bresenham 直线版**：带 `lit` 位图去重、沿路径累计透明度平均，函数头注释与多处 TODO 表明它是早期实现（“Pull out the common code here rather than duplication”“TODO: clamp coordinates to map bounds before this method is called”，`:1853-1877`）。在当前快照的 `lightmap.cpp` 中检索，`generate_lightmap` 的调用链只调用 `apply_light_source`/`apply_light_arc`（`:135, 803, 810, 822, 826`），`apply_light_ray` 在 `lightmap.cpp` 内没有调用点 `[推断：保留为遗留/测试接口]`。

**查询接口**：`light_at(p)` 用 `sm >= BRIGHT(10)` → BRIGHT；`lm.max() >= LIT(10)` → LIT；`>= LOW(3.5)` → LOW；否则 DARK（`:962-986`）。`ambient_light_at` 返回 `lm.max()`（`:988-995`）。

### 4.6 视野：`cast_zlight`、镜子、摄像头、ledge、`sees`

- `build_seen_cache(origin, target_z, extension_range, camera, penalty, eye_level)`（`lightmap.cpp:1391-1536`）：
  - 先对所有 21 层：把 `seen_caches[z]`（玩家→`seen_cache`；相机→static `camera_scratch[z]`）整块填 `SOLID(0)`，若 `!camera` 清 `seen_cache_dirty`；若 `origin.z()==z && no_floor_gaps` 只向上投；起点 `seen_caches[target_z][origin]=VISIBILITY_FULL(1.0)`（`:1413-1432`）。**每次 casts 都是清空重投整层**，不做“局部 patch”。
  - `cast_zlight<float, sight_calc, sight_check, accumulate_transparency>(...origin, penalty, 1.0, directions_to_cast)`（`:1434-1436`）：3D 变体（`shadowcasting.h` 中 `cast_zlight`），沿 3D 射线跨 Z，遇 `floor_cache` 上层或 `sight_cache` 挡住；`sight_calc` 与 `light_calc` 形式相同但 `check` 用 `sight_check`（阈值 `VISIBILITY_FULL`/`LIGHT_TRANSPARENCY_SOLID`，见 `shadowcasting.h`）。
  - `seen_cache_process_ledges(seen_caches, floor_caches, origin, eye_level)`（`:1538-1570`）：对每个 (smx,smy,sx,sy)，从 `origin.z()-1` 往下直到 `origin.z()-fov_3d_z_range`：若该格 seen 为 0 或已到地板层 → break；若到地板层且 `ledge_coverage(origin, p, eye_level) > 100` → 置 `seen=0` 并记 `ledge_hidden=true`。`ledge_coverage`（`map_visibility.cpp:403-459`）用“楼层高 = 2.0 格”、观察者眼高 `eye_level`（按体型 0.4/0.7/1.0/1.3/1.6 × 蹲 0.5 × 趴 0.275 + 家具 coverage×0.01，`map_visibility.cpp:361-401`）与 Bresenham 找到的第一个地板边缘算“被楼板边缘遮住多高”。
  - 若起点在载具里：再遍历载具部件中带 `VPFLAG_EXTENDS_VISION` 且 `rl_dist(origin, part) <= extension_range` 的镜子/摄像头（`:1465-1533`）；非 `CAMERA` 的镜子必须已在 `out_cache` 看见才生效（`>=SOLID+0.1`）；摄像头 `CAMERA_CONTROL` 在 1 格内且 `veh->camera_on` 才启用；镜子从 `mirror_pos` 以 `offsetDistance = penalty + rl_dist(origin, mirror)` 投 `castLightAll` 到同一 `out_cache`（注释承认“naive solution… sounds reasonable”，TODO 未做反射方向，`:1526-1532`）；摄像头投到 `camera_cache` 并 `MAX_VIEW_DISTANCE - bonus*hp/durability` 当偏移距离。`merge_camera` 把 `camera_scratch` 与各层 `camera_cache` 逐格取 max（`:1445-1463`）。
  - 每次 cast 后推进 `seen_cache_generation = next()`（`:1440, 1535`），`build_map_cache` 用它判断 `level_reached_by_cast` 是否过期。
- **`map::sees(F, T, range, bresenham_slope, with_fields, allow_cached, trace)`**（`map_visibility.cpp:243-326`）：
  - 先 `ensure_scene_caches()`；若 `skew_vision_scene_stamp != last_scene_change` 清空 4 个 LRU；
  - 按 `trace`（optical 用 `is_sight_clear`/`with_fields`；physical 用 `is_transparent`）选透明度判定函数；
  - 超出 `fov_3d_z_range`、距离超 `range`、`!inbounds(T)` 直接 false；
  - 查 `skew_cache` LRU（键见 §3.3），命中即返回；
  - 同层：Bresenham 逐格，除终点外每格必须透（终点可被挡），有阻即停；
  - 跨层：3D Bresenham，若 `new_point.z != last_point.z`，要求“要么 `has_floor_or_support` 挡住视线变化，要么两端所在层的透明度允许通过”（`:302-317`，即上下楼板/开口判定）；
  - 结果插入 LRU（`insert(100000, key, visible?1:0)`）。
- **最终可见性**：`apparent_light_helper`（`lightmap.cpp:1024-1105`）取 `abs_vis = max(seen_cache, camera_cache)`，`vis = dist > unimpaired_range ? camera_cache : abs_vis`；若该格不透明但可见（`p_opaque && vis>0`），要按 8 邻格方向把“从哪几个象限看过来”的 `seen_from` 四象限乘到 `lm[p]` 上取 max（方向性遮挡）；否则直接 `vis * lm[p].max()`。`apparent_light_at`（`:1107-1154`）叠加心灵视界（`u_clairvoyance` 距离内 BRIGHT、`fd_clairvoyant` 字段格 BRIGHT）、超 `unimpaired_range` 但能看见光源 → `BRIGHT_ONLY`、`obstructed` 时 `apparent_light > LIGHT_AMBIENT_LIT` 且 > `g_light_level` → `BRIGHT_ONLY`，并按 `vision_threshold` 判 `LOW`/`BLANK`。
- `update_visibility_cache`（`map_cache.cpp:82-174`）逐层：从 `lowest_vision_level(zlev)` 到 `zlev`（玩家下方 fov 范围）确保光图、比对 `visibility_inputs`；变了则 `visibility_cache[x][y] = apparent_light_at(p, ...)` 填满整层（132×132 次），并统计每 submap 中 `BRIGHT/LIT` 的格数，`>36`（25% 子图）就把对应 OMT `overmap_buffer.set_seen(abs_omt, full)`（`:150-159`）；最后恢复 `visibility_variables_cache` 为请求层的变量。

**一个回合内光/视野的调用顺序总结**（对照 `do_turn.cpp`）：`do_turn` 开头 `reset_light_level()` + `mark_turn_light_dirty()`（只对 `light_changes_by_turn` 的层标光图脏，`:628-629`）→ …… → `m.build_floor_caches()`（`:759`）→ 怪物移动前 `m.build_map_cache(levz, true)`（跳过光图，`do_turn.cpp:791`）→ `monmove()` → 之后 `game::draw_ter`/`view` 调用 `build_map_cache`（不 skip）与 `update_visibility_cache`（`game.cpp:6257, 6332, 3388-3389`）。

---

## 5. 环境“场”之二：气味、温度与冷热传播

### 5.1 气泡内气味场 `scent_map`（`src/scent_map.h`、`scent_map.cpp`）

- **结构**：`std::array<std::array<int, MAPSIZE_Y>, MAPSIZE_X> grscent`（132×132 int，约 68 KiB）；`typescent`（气味类型，全局一种）；`player_last_position` 与 `player_last_moved`（控制停更）；**纯 2D**，不分 Z。`SCENT_MAP_Z_REACH = 1`（`scent_map.h:21`）：上层/下层若与玩家层相差 1 且 `valid_move(p, (p.xy, levz), false, true)`（可飞上去/下来）才可访问气味值；`get_unsafe` 返回 `grscent[x][y] - abs(levz - p.z)`（离玩家层每差一层减 1，`scent_map.cpp:122-125`）。
- **写入**：`do_turn.cpp:750-754` 每回合把玩家气味写入当前格 `scent.set(u.pos_bub(), u.scent, type)`（若玩家没有 `NO_SCENT` 标志），并同步 `overmap_buffer.set_scent(u.pos_abs_omt(), u.scent)`。
- **overmap 气味痕迹**：`overmap` 保存 `unordered_map<tripoint_abs_omt, scent_trace> scents`（`overmap.h:675`），`scent_trace` = `{time_point creation_time; int initial_strength}`，注释“Original strength, doesn't weaken, it's just adjusted by age”（`overmap_types.h:7-17`）；`overmapbuffer::set_scent` 用 `get_om_global` 把 OMT 痕迹写进对应 overmap（`overmapbuffer.cpp:804-809`）；`scents_near(origin)` 查 3×3 OMT（`:780-795`）。这是给怪物/追踪任务用的“宏观气味记忆”，与气泡内扩散场分离。
- **更新 `scent_map::update(center, m)`**（`scent_map.cpp:169-267`）：
  - **停更**：若 `player_last_position` 存在且 `center == *player_last_position` 且 `player_last_moved + 1000_turns < turn` → 直接 `return`（玩家原地不动超过 1000 回合后不再扩散，注释“Once wind is added, need to reset this on wind shifts as well”，`:171-178`）。
  - 只处理以玩家为中心 `SCENT_RADIUS=40` 的 81×81 窗口（`:17, 193-196`）；`diffusivity = 100`（“decimal ×1000，keep under 125 for stability”，`:198-200`）。
  - `m.scent_blockers(blocks_scent, reduces_scent, min-1, max+1)`（`map_visibility.cpp:670-715`）用 `function_over` 扫窗口覆盖的 submap：地形带 `TFLAG_NO_SCENT` → 阻挡；地形/家具带 `TFLAG_REDUCE_SCENT` → 减速；载具部件带 `VPFLAG_OBSTACLE`（门未开）或可开且关闭 → `reduces_scent=true`。
  - **两遍差分**：先做 Y 向预求和（`sum_3_scent_y[y][x]`、`squares_used_y[y][x]`）：对方格 (x,y) 的 y-1..y+1 三格，若可透 `+= 10*grscent`、`+= 10`；若减速 `+= 2*grscent`、`+= 2`（减速格只透 20%）；被阻挡的邻居不计（`:211-229`）。再逐格：
    ```
    squares_used = squares_used_y[y][x-1] + squares_used_y[y][x] + squares_used_y[y][x+1]
    this_diff = reduces_scent[x][y] ? diffusivity/5 : diffusivity
    temp = scent * (10*1000 - squares_used * this_diff)
    temp -= scent * this_diff * (90 - squares_used) / 5        # 邻格减速格吸收
    scent = ( temp + this_diff * (sum_3_scent_y[y][x-1] + [y][x] + [y][x+1]) ) / (1000*10)
    ```
    阻挡格直接 `scent=0`（`:232-266`）。注释说明“in y direction first so each square called 3 times instead of 9”，并承认“Could probably still be better”（`:205-210`）。
- **平移与衰减**：`scent.shift(sm_shift)` 在 `update_map` 里把 132×132 网格按 `sm_shift`（tile）方向搬移，越界补 0（`scent_map.cpp:81-98`，`game.cpp:10359`）。`scent_map::decay()` 每格 `max(0, v-1)`（`:59-66`），由 `map::decay_fields_and_scent(amount)`（`map_contextual.cpp:351-360`）调用；后者只在**下雨/下雪**时被 `handle_weather_effects` 调用（`weather.cpp:489-493`），并同时衰减字段（`decay_time` 按雨量 5/15/45/60 turns）。即干燥天气里气味场没有全局时间衰减，只有扩散稀释与玩家走到新格后的“1000 回合停更”。`map::decay_fields_and_scent` 开头有 `TODO: Make this happen on all z-levels`（`map_contextual.cpp:352`），目前只处理 `abs_sub.z()` 一层。
- **存档**：`scent_map::serialize` 用 RLE：连续相同值输出 `[count] val`（`savegame.cpp:170-197`），`deserialize` 反向展开到 132×132（`:332-353`）；随主存档 JSON 的 `grscent`/`typescent` 两个字段（`savegame.cpp:132-133, 297-302`）。

### 5.2 位置温度 `weather_manager::get_temperature`（`src/weather.cpp:1205-1232`）

```
get_temperature(location):
  if forced_temperature: return *forced_temperature
  if temperature_cache 命中 location: return cached
  temp = (location.z() < 0) ? base_temperature(地下室恒温) : weather.temperature
  if(!new_game && !swapping_dimensions):
      temp += get_heat_radiation(location)          # 半径 6 内的火/热地形辐射
            + get_convection_temperature(location)  # 所在格字段对流/熔岩
            + get_map().get_temperature_mod(location)  # submap 的 temperature_mod（每个 submap 2×2 tile 共用）
            + weather_id->temperature_modifier      # 天气类型的全局修正
  temperature_cache.emplace(location, temp)         # 无序_map<tripoint_bub_ms, temperature>
  return temp
```

- **缓存**：`temperature_cache` 是 `unordered_map<tripoint_bub_ms, units::temperature>`（`weather.h:238-239`），每回合开头 `do_turn.cpp:563` 直接 `.clear()`（注释“starting a new turn, clear out temperature cache”）。所以缓存的生命周期是**单回合内**，用来摊薄“同回合内多格查询/同格多次查询”（如物品腐烂、水体、体温）。
- **天气基线**：`weather_manager::update_weather()`（`weather.cpp:1050-1093`）只在 `weather_id == WEATHER_NULL || turn >= nextweather` 时重算：`w = weather_gen.get_weather(pos_abs, turn, seed)` → `get_weather_conditions(w)` → `temperature = w.temperature`，`nextweather = turn + rng(duration_min, duration_max)`。天气类型的持续时长由 JSON 的 `duration_min/max` 控制。
- **`weather_gen` 温度公式**（`weather_gen.cpp:125-155`）：
  ```
  x = location.x / 2000.0; y = location.y / 2000.0; z = days since turn_zero
  modSEED = seed % SIMPLEX_NOISE_RANDOM_SEED_LIMIT     # 注释：大 seed 会把噪声压平为 0
  seasonality = -cos(2π*(year_fraction - offset))      # -1 隆冬, +1 盛夏
  dayv = cos(2π*(dayFraction + 0.5 - coldest_hour/24)) # 最冷时刻 -1，12 小时后 +1
  baseline = base_temperature + seasonal_temp_mod[season]
           + dayv * ( daily_magnitude_K + daily_seasonal_range_K * (-seasonality + 1)/2 )
           + seasonality * seasonality_magnitude_K
  T = baseline + raw_noise_4d(x, y, z, modSEED) * (1 + (1 + -seasonality) * seasonal_noise_magnitude/2) * noise_magnitude_K
  ```
  常量 `noise_magnitude_K = 6`、`seasonal_noise_magnitude = 0.5`（`weather_gen.cpp:42-45`）。**关键设计**：温度是位置、时间、世界种子的**纯函数**（不存每格温度），只有查询时才按需算；噪声用 4D simplex 并在 2000 tile 尺度上变化 → 大片区域温度平滑连续，不会栅格化。
- **辐射/对流**（`src/game.cpp:1647-1746`）：
  - `get_heat_radiation(location)` 遍历该格**半径 6** 内全部格（`points_in_radius(location,6)`，即 113 格），取 `fd_fire` 字段强度或地形 `heat_radiation`；玩家自己查询时用 `line_to` 检查可透/可通行路径，否则用 `sees(location, dest, -1, physical)` 判断视线；叠加 `from_fahrenheit_delta( 6 * intensity² / fire_dist )`（`fire_dist = max(1, square_dist)`）。注释说明把 `fd_fire.id()` 先转成 `field_type_id` 避免“每回合 139 次”重复转换（`:1652-1653`）。
  - `get_convection_temperature(location)` 只看**当前格**：陷阱带 `CONVECTS_TEMPERATURE`（熔岩）给对流修正；当前格每个字段加 `get_intensity_level().convection_temperature_mod`；有明火字段则抵消熔岩修正（`:1727-1746`）。
- **物体/物资温度**：`item::calc_temp(temp, insulation, time_delta)`（`item.cpp:4242` 起）按环境温度与绝热系数、经过时间更新物品温度；`map_items.cpp:699` 与 `map_contextual.cpp:1685` 用 `get_weather().get_temperature(p)` 取样。`map::get_temperature_mod(p)` 取 submap 的 `temperature_mod`（`map_contextual.cpp:738-767`），四个 submap 象限共享一个值（`map.h:1407-1410`），用于冷库/加热器等静态区域温度修正。
- **体温**：`Character::update_bodytemp()`（`character_body.cpp:418-730`）每回合对每个身体部位计算“目标温度”：
  - `ambient_norm = has_sleep ? 31_C : 19_C`（裸体舒适温度，`:457`）；
  - 公式骨架：`temp_conv = BODYTEMP_NORM(37C) + adjusted_temp + clothing_warmth_adjustment + bp_temp_min + bugged_windchill + hunger_warmth + sleepiness_warmth + mutation + bmi + sunlight_warmth + ...`；
  - `adjusted_temp = (player_local_temp - ambient_norm) / 5.0`——代码注释坦白这是为了**保留旧版 bug 的平衡性**（旧版单位混用 100u=1C vs 体温 500u=1C），`bugged_windchill` 同样是单位混用补偿（`:551-567`）；
  - 穿水/浅水时把气温换成水温、去掉风寒（`:552-557`）；
  - 体温按指数收敛到目标：`convergence_multiplier = 1 - exp(-0.002)`（≈0.001998，即每回合向目标前进约 0.2%），`temp_cur = temp_before + (temp_conv - temp_before) * convergence_multiplier`（`:655, 706`）；
  - 结果对照阈值 `BODYTEMP_FREEZING=28C / VERY_COLD=31 / COLD=34 / NORM=37 / HOT=40 / VERY_HOT=43 / SCORCHING=46`（`weather.h:32-47`）添加冷/热 effect 等级。
- **`get_local_windchill`**（`weather.cpp:673-710`）实现两个风寒公式：气温 <10C 用北美/英式风寒指数 `13.12 + 0.6215T - 11.37 v^0.16 + 0.3965 T v^0.16 - T`，高温段用另一公式（含 `exp(17.27T/(237.7+T))` 的露点/湿热项，注释承认模型是为常温设计的）。
- **降雪深度**（`weather.cpp:1094-1160`）用 `max_snow_catchup = 1_hours` 的追赶上限、`snow_water_ratio = 12.0`、`melt_rate_per_deg_per_hour = 2.0`，按 OMT 粒度存 `snow_depth_map`（z 无关）。

### 5.3 四个“场”的更新频率与预算汇总

| 场 | 频率 | 范围 | 成本关键 | 锚点 |
|---|---|---|---|---|
| 透明度（outside/floor/transparency/sight） | 脏位/输入比对触发；通常每回合 `build_scene_caches` 只是检查 | 21 层 × 121 submap，仅脏 submap 重算 | 每 submap 144 格取 ter/furn/field | `map_cache.cpp:176-199`、`lightmap.cpp:188-302` |
| 太阳光 | 自然光或任何层 `sight_revision/geometry_revision` 变化时 | 从最高被占层+1 到 -10 | 三态快速路径；混合态每格 5 邻 | `map_visibility.cpp:553-573`、`lightmap.cpp:413-551` |
| 人工光 | 层 `lightmap_dirty`（`mark_turn_light_dirty` 或动态光源集合变、或地图变化） | 玩家层 + 可见层 | 12×12 缓冲 × 8 象限递归；`fastexp` | `lightmap.cpp:581-913` |
| 玩家 FOV | 位置/范围/眼高/镜子状态变 或 seen_dirty | 玩家层向下可达层 | `cast_zlight` 清空重投 3D；ledge 后处理 | `lightmap.cpp:1391-1570`；`map_cache.cpp:232-270` |
| 可见性 | `visibility_inputs` 变化 | `lowest_vision_level(zlev)..zlev` | 132×132 次 `apparent_light_at` | `map_cache.cpp:82-174` |
| 气味 | 每回合（玩家 1000 回合不动则停）；雨季额外 `decay` | 玩家中心 81×81 窗口 | 两遍差分，~6.5k 格/回合 | `scent_map.cpp:169-267`、`do_turn.cpp:750-754` |
| 温度 | 查询驱动 + 每回合清缓存；天气每 1–N 回合刷新 | 点查询（半径 6 热辐射） | 113 格扫描 + 视线 | `weather.cpp:1205-1232`、`game.cpp:1647-1688` |
| 字段 | 每回合 `process_fields` 仅含 `field_cache` 置位的 submap | 有字段子图 | `field_count` 计数 | `map_field.cpp:164-184` |

---

## 6. 数据驱动与校验：`generic_factory`、`json_loader`、`init`、模组加载链

### 6.1 `DynamicDataLoader`：按 `"type"` 分派的中央注册表（`src/init.cpp`）

- 单例 `DynamicDataLoader::get_instance()`（`init.cpp:138-149`）。构造即 `initialize()`（`:263-521`），把上百个 `"type"` 字符串映射到 4 种签名的函数指针/`std::function` 重载之一（`load_object`，`init.cpp:151-161`）：`(jo, src, base_path, full_path)`、`(jo, src, base_path_str, full_path_str)`、`(jo, src)`、`(jo)`。`add()` 重复注册同一 type 会 `debugmsg`（`:225-233`）。
- 读 JSON 的入口只有 `load_all_from_json`（`init.cpp:625-643`）：根是对象→单对象；根是数组→逐对象；其它直接抛错；每对象调 `load_object`，按 `jo.get_string("type")` 查表，未识别类型抛 `throw_error_at("type", "unrecognized JSON object")`。每读完一对象 `inp_mngr.pump_events()`（处理 UI 事件，防止加载长文件时窗口无响应）。
- **目录加载 = BFS**：`load_data_from_path(path, src)`（`init.cpp:523-551`）对目录用 `get_files_from_path(".json", path, true, true)`。该函数底层是 `find_file_if_bfs`（`src/filesystem.cpp:313-368`，模板版 `:370-428`）：用 `std::deque` 当队列，每弹出目录遍历条目：子目录入队、匹配谓词的文件入结果，然后把“本次新增段”按字典序 `std::sort`（`:359-363`）。因此 **`data/json/x.json` 总在 `data/json/subdir/x.json` 之前，同深度按文件名码点序**；`data/json/LOADING_ORDER.md:9-12, 31-35` 把这条约定写给数据作者，并说明依赖靠目录深度编码（skills.json → professions/ → scenarios/）。注释也说了遍历结果“ordering depth-first with directories searched in lexical order”，名称是 bfs 但结果按层展开（层内有序）。
- 模组数据入口 `load_mod_data_from_path`（`init.cpp:553-584`）用 `get_files_from_path_with_path_exclusion(".json", "mod_interactions", ...)`——排除任何路径含 `mod_interactions` 的文件，留到第二阶段。
- **延迟加载 `load_deferred`**（`init.cpp:186-215`）：轮询 `deferred_json` 队列，每轮尝试 `load_object`，成功/失败的都从队列移除，`catch (JsonError)` 只 `debugmsg` 不中断；若一整轮一个都没减少（`data.size() == n`），对剩余对象逐个 `throw_error("JSON contains circular dependency, this object is discarded")` 并清空返回。即**循环依赖检测靠“无进展”判定**，不是显式依赖图。
- **`finalize_loaded_data`**（`init.cpp:806-953`）：是一个按跨类型依赖手工排好序的 `vector<pair<名称, std::function<void()>>>` 大表（约 115 项，`:817-942`），逐项 `loading_ui::show(...)` 并执行。顺序要点：Flags/Options/Addictions/… → Items → Crafting requirements → Vehicle parts → Traps → Terrain/Furniture（`set_ter_ids`/`set_furn_ids`/`finalize_terrain`/`finalize_furniture` 分开出现两次）→ Overmap terrain/specials/locations → Monster types → Recipes → … → Scent Types → Zones → Tileset → Math expressions。表最后若未设 `SKIP_VERIFICATION` 选项就调用 `check_consistency()`（`:949-951`）。`finalize` 期间启用 `cached_streams`（LRU 缓存 8 份 `istringstream`，`init.cpp:163-184`），供需要重读原 JSON 的 `finalize()` 使用——这解释了为什么很多类型的 `finalize` 可以二次读原始文件而不重复 I/O 解析。
- **`check_consistency`**（`init.cpp:955-1059`）同样是约 100 项的手工表（Flags、Items、Vehicle parts、Mapgen definitions、Monster types、Recipes、Terrain migrations、Scent types…），任何一项失败通常 `debugmsg`（开发模式报错）而不是直接崩溃；配合上面“未读字段审计”（见 6.4）。

### 6.2 `generic_factory<T>` 的契约与机制（`src/generic_factory.h`）

- **类型要求**（`:56-75` 类注释）：`T` 有默认构造、`load(JsonObject&, src)`、`id`（`string_id<T>`）、`was_loaded`（bool，首次加载前 false）；可选 `finalize()`/`check()`；`load` 返回 bool 时可返回 false 表示“暂缓”（`:72-75, 288-351`）。`load` 失败应 `throw_error`。
- **存储**（`:146-165`）：`std::vector<T> list`（整数下标连续内存，`int_id<T>` 就是该下标）、`std::unordered_map<string_id<T>, int_id<T>> map`、`std::unordered_map<std::string, T> abstracts`、`DynamicDataLoader::deferred_json deferred`、`int64_t version`（每次 `insert/finalize/reset` 递增；跳过 `INVALID_VERSION=-1`，`string_id.h:14-15`）。
- **查找缓存协议**（`find_id`，`:167-182`）：若 `id._version == version` 直接返回 `int_id<T>(id._cid)`（并检查 `< list.size()`）；否则哈希查 `map`，命中则 `id.set_cid_version(cid, version)`，未命中则写入 `INVALID_CID` 也带 version。`string_id` 的 `_cid/_version` 是 `mutable`（`src/string_id.h:350-360`）。因此热路径上 `ter_id.obj()` 这类调用在“工厂定型后”是**一次 int 比较 + 数组下标**，不碰哈希表；但每 `insert` 一个对象就让全表缓存作废一次（注释承认：`insert` 递增版本“invalidates `_cid` cache for all previously added string_ids, but! it's necessary to invalidate cache for all possibly cached 'missed' lookups”，`:393-397`）——加载期因此是 O(n²) 最坏（每次都作废），但加载完成后 `finalize` 会一次性把所有 id 的缓存填满（`:423-428`）。
- **继承 `copy-from` 与 `abstract`**（`handle_inheritance`，`:245-286`）：
  1. 若 `jo` 有 `"copy-from"`：先查 `map`（已加载的真实对象），再查 `abstracts`；命中就 `handle_inheritance_on_T(def, base_obj)`（若 `T` 定义了 `handle_inheritance(copy_from, abstracts)` 成员就用它——目前 `vpart_info` 使用，`:201-225`；否则直接赋值拷贝）；都不命中则 `def.was_loaded=false; deferred.emplace_back(jo, src); jo.allow_omitted_members(); return false`。命中后 `def.was_loaded = true`。
  2. 若 `jo` 有 `"abstract"`：不允许同时有 `id`（`throw_error("cannot specify both ...")`）；`def.id = abstract_id; def.load(jo,src); abstracts[abstract_id] = def`。
  3. 返回值 true 表示可继续正常加载。
- **`load` 的三种 id 形态**（`:311-386`）：`"id"` 为字符串 → 单个；`"id"` 为数组 → 同一对象体循环生成多个 `T`（每个都重新做一遍继承拷贝，`:330-345`）；既无 `id` 也无 `abstract` → `throw_error("must specify either 'abstract' or 'id'")`。
- **`insert` 覆盖语义**（`:392-415`）：同 id 已存在 → 调 `mod_tracker::check_duplicate_entries(obj, 旧对象)`（同一来源重复定义同一 id 抛 `mod_error`，不同来源视为“后加载模组覆盖先加载模组”，`src/mod_tracker.h:73-82`），然后 `list[idx] = obj`；新 id → `push_back` 并写 `map`。`mod_tracker::assign_src(def, src)` 在每个加载对象 `src` 向量里追加 `(id, mod_id)`（`mod_tracker.h:49-57`），使每个对象知道自己被哪些模组定义/修改过（用于 `get_origin` 调试显示与重复检测）。
- **`finalize`**（`:418-429`）：先 `DynamicDataLoader::get_instance().load_deferred(deferred)`，再 `abstracts.clear()`（抽象体只用于加载期继承），`inc_version()`，遍历所有对象写回 `_cid/_version` 并对有 `finalize()` 的调用之。`reset`（`:455-464`）放行 deferred 里未读成员（避免析构时报未访问成员）、清空三容器并 `inc_version()`。
- **字段读取 `mandatory` / `optional`**（`:590-1019`）：
  - `mandatory(jo, was_loaded, name, member)`：`jo.read(name, member)` 成功则完；失败且 `!was_loaded` → `throw_error("missing mandatory member" 或 "failed to read mandatory member")`；`was_loaded==true` 时缺字段**不报错也不改默认值**（因为 `copy-from` 已经拷贝了基类值）。`mandatory` 还会对 `extend/delete/relative/proportional` 报“disabled for mandatory”警告（`:668-671`）。
  - `optional(jo, was_loaded, name, member[, default])`：先 `jo.read`；失败再试 `handle_proportional`（乘标量，要求 `0<scalar≠1`，适用于支持 `*=` 或定义了 `handle_proportional` 的类型，`:796-861`）→ `handle_relative`（同类型相加，`+=`，对 bool/string/string_id 显式禁用，`:866-906`）；都没命中且 `!was_loaded` 才赋默认值；无论是否命中都再调 `handle_extend`/`handle_delete`（对读进容器的元素做增删；若类型没有 `handle_extend` 就提示“does not use reader”，`:908-944`）。无 `copy-from`（`was_loaded==false`）时用了 relative/proportional/extend/delete 会报“no copy-from”警告（`:951-956`）。
  - 这套设计使**模组覆盖**只需写差异字段：`{"id":"x","copy-from":"base","relative":{"weight":"+100 g"},"extend":{"flags":["MYFLAG"]},"delete":{"flags":["OLD"]}}`。文档 `doc/JSON/JSON_INHERITANCE.md:15, 21, 54, 81, 155, 185` 明确：“继承并非对所有 type 完全一致；是否支持 `copy-from` 取决于该类型是否用 `generic_factory`”；`abstract` 缺必填字段不报错是因为“abstract 在加载完成后被丢弃”（`:155`）。

### 6.3 模组系统：加载顺序、依赖、冲突、迁移、交互文件

- **发现模组**：`mod_manager` 在 `mods/` 下搜 `modinfo.json`（`MOD_SEARCH_FILE`，`src/mod_manager.cpp:31`），`refresh_mod_list()` 解析每个 mod 的 `MOD_INFORMATION`（`ident` 即 `id`、`path`、`dependencies`、`conflicts`、`core`、`obsolete`、`category`，`src/mod_manager.h:36-84`），并用 `dependencies` 构建 `dependency_tree`（`mod_dependency_map`，`mod_manager.cpp:191-207`）；`load_modfile` 拒绝含 `#` 的 id（`#` 用于 `mod_interactions` 的 `src` 合成名，`:269`）。
- **mod 迁移**：`mod_migrations::load` 把旧 id 映射到新 id 或记录移除原因（`mod_manager.cpp:119-133`），`mod_manager::check_mods_list(world)` 在存档/读档时替换旧模组 id（`:477+`）；`data/core/mod_migrations.json` 提供数据。
- **世界启动加载链**（`src/game_io.cpp:507-568`）：
  1. `load_world_modfiles()`：取 `active_world->active_mod_order`，用 `std::set` 去重并保序（`:511-520`）；若没有任何 `core` 模组则把 `dda` 插到最前（`:522-527`）——`data/mods/dda/modinfo.json` 的 `"core": true, "path": "../../json"` 表明“核心内容 = 直接加载 `data/json`”；
  2. `load_packs("Loading files", mods)`：先对每个模组 `load_mod_data_from_dir(mod->path, mod.str())`（**顺序即 `active_mod_order`**，后加载者可覆盖前者、可用 `extend/delete` 修改前者，`mac` 重复定义抛错），全部主数据加载完，再第二轮对每个模组加载 `mod->path / "mod_interactions"` 下的 JSON（用 `load_mod_interaction_files_from_path`，`src/init.cpp:586-623`，只加载 `mod_interactions/<已激活 mod id>/` 子目录，`src` 写成 `"<src>#<mod>"`）（`game_io.cpp:544-568`）；
  3. 再加载存档目录内的 `mods/` 与 `mods/mod_interactions/` 下的世界自定义数据（`src="custom"`，`game_io.cpp:537-539`）；
  4. 最后 `finalize_loaded_data()`（`game_io.cpp:541`）。
- `load_core_data()`（`game_io.cpp:218-225`）先 `unload_data()` 再 `load_data_from_path(PATH_INFO::jsondir(), "core")`。`check_mod_data`（`:127-211`）为每个 mod 建临时世界，先加载 core 再加载其依赖（`tree.get_dependencies_of_X_as_strings` 去重）再加载自身，`finalize` 检查数据错误，然后删世界清 MAPBUFFER——这是开发期“模组数据校验”的入口。
- 模组冲突与实际数据规模：`data/mods/` 48 个目录，如 `No_Hope/modinfo.json` 声明 `dependencies:["dda"]` 与一串 `conflicts`；`Magiclysm` 依赖 `dda` 与 `no_npc_food`。`data/json/` 有 3,380 个 `.json`、`data/mods/` 3,355 个 `.json`；`data/json` 里 `"type":"ITEM"` 出现 10,476 次、`MONSTER` 1,250 次、`MIGRATION` 884 次。
- **加载顺序由世界创建设定的 `active_mod_order` 决定**，源码注释明说：“this code does not care about mod dependencies, it assumes that those dependencies are static and are resolved during the creation of the world. That means world->active_mod_order contains a list of mods in the correct order.”（`game_io.cpp:529-534`）。`overmap_special`、`city_building` 只部分支持 `copy-from`（`doc/JSON/JSON_INHERITANCE.md:182`）。

### 6.4 JSON 后端：flexbuffer 缓存、错误定位、未读字段审计

- **解析后端**：`json_loader.cpp` 通过 `flexbuffer_cache`（`src/flexbuffer_cache.h`、`src/flexbuffer_cache.cpp`）把 JSON 一次性解析成 FlatBuffers 风格的 FlexBuffer 二进制并**可 mmap**；文件按来源根（base/config/data/memorial/user/save）各自一个缓存目录（`json_loader.cpp:14-43, 70-92`；存档数据用“每个世界一个内存缓存，不落盘”，`:46-68`）。磁盘缓存文件名格式 `<输入文件名>.<mtime>.fb`（`flexbuffer_cache.cpp:260`），启动时扫描 `.fb` 清理损坏/过期项（`:246-300`），加载时比较源文件 mtime 与缓存 mtime（`:324-360`），“命中则 mmap 直接读，未命中解析并写 `.fb`”。这把数千 JSON 的二次启动降到接近 mmap 开销；注释提醒“there's no measurable need to persist flatbuffers for save data”（`json_loader.cpp:46-47`）。
- **`from_path_at_offset` 支持“跳过 `# version` 文本头”**：`savegame.cpp:199-214` 的 `chkversion` 读第一行 `# version N` 并设 `savegame_loading_version`，返回偏移量；`json_loader::from_path_at_offset(path, offset)` 从该字节偏移解析剩余 JSON（`json_loader.cpp:117-150`）。这是“人类可读版本头 + 二进制 JSON 体”的兼容手法。
- **错误定位**：`JsonError` 由 `throw_error_at(member, msg)` 抛出，带 `src` 行与成员名（`src/json.h:108-171`、`flexbuffer_json.h:97-99`）；`load_data_from_path` 捕获 `JsonError` 转 `std::runtime_error`（`init.cpp:547-549`）。
- **未读字段审计**：`JsonObject` 维护 `visited_fields_bitset_`，析构时若 `report_unvisited_members` 为真、没有异常在栈、且仍有未访问字段，就 `report_unvisited()` 报错（`flexbuffer_json.cpp:249-285`；文本版 `json.cpp:143-189`）。`allow_omitted_members()` 把该对象的审计关掉（`flexbuffer_json.h:678`）。`//`、`//~` 字段豁免（`json.cpp:157-167`）。这条机制迫使每个新字段要么被读取、要么显式放行，是数据模式演进时的第一道防线；也带来“旧字段/动态字段必须记得放行”的成本。

---

## 7. 存档与版本迁移

### 7.1 版本模型

- `const int savegame_version = 40;`（`src/savegame.cpp:84`），注释“Changes that break backwards compatibility should bump this number, so the game can load a legacy format loader”。`int savegame_loading_version = savegame_version;` 全局，被“从 .sav / maps.txt / overmap 的版本头检测到”的版本覆盖（`:86-91`）。全仓 `savegame_loading_version` 出现 16 次（`savegame.cpp` 9 处、`savegame_json.cpp` 5 处、`game.cpp`、`worldfactory.cpp` 各 1 处），可见版本分支是**稀疏的定点补丁**而不是每版一个 loader。
- **版本头**：`.sav` / 主文件 / 视图文件第一行写 `# version 40`（`savegame.cpp:1147, 1273, 1843, 1872, 2158`）；`game::serialize_json` 同时把 `savegame_loading_version` 作为 JSON 成员写入（`:107`）。压缩存档转换时 `worldfactory.cpp:2261-2282` 会把旧文本头手术式改成 JSON 成员。
- **读取检测**：`chkversion` 读 `# version`（`savegame.cpp:199-214`）；`game::unserialize` 先 `chkversion` 再读 JSON，若 JSON 内有 `savegame_loading_version` 则以它为准（`:220-233`）。

### 7.2 四条迁移手法（源码实例）

1. **数据驱动 `MIGRATION` JSON**：`data/json` 中 `"type":"MIGRATION"` 884 条；`doc/JSON/OBSOLETION_AND_MIGRATION.md:41-43, 397` 规定移除物品用 `{type:"MIGRATION", id:旧, replace:新, variant, flags, charges, contents, sealed}`，放在 `data/json/obsoletion_and_migration_<当前稳定版>/`。读档时 `item_controller->migrate_id(old)`（`savegame_json.cpp:326-331`、`:3248-3255`）与 `item_factory.cpp:4630-4835` 的 `MIGRATION` 处理。地形/家具/陷阱/字段/怪物/配方/技能/专长/车辆部件/法术都有各自的 migration 表（`doc/JSON/OBSOLETION_AND_MIGRATION.md` 目录 24 节）。
2. **版本号分支**：例如 `if( savegame_loading_version <= 31 ) stored_calories *= 1000;`（`savegame_json.cpp:721-723`，卡路里单位从 kcal 改为 cal）；`if( savegame_loading_version <= 28 )`（`:947`）；`if( savegame_loading_version < 36 )`（`:3296`，旧物品字段）；`if( savegame_loading_version < 40 )`（`:2180` NPC 字段）；`if( savegame_loading_version <= 38 )`（`:2218-2228` NPC 任务/阵营迁移）；`overmap::unserialize_view` 里 `if( savegame_loading_version < 34 )` 把旧的 bool `visible` 位图转成 `om_vision_level`（`savegame.cpp:1011-1020`）；`game::legacy_migrate_npctalk_var_prefix` 对 `<36` 去掉 `npctalk_var_` 前缀（`game.cpp:766-786`）。每个分支都有“remove after 0.J / remove in 0.K”之类的待删注释，显示这是被接受为**技术债**的过渡代码。
3. **遗留格式/旧类型的专用加载器**：`savegame_legacy.cpp`（245 行）只有两个函数：`convert_talk_topic(talk_topic_enum)` 把旧枚举映射成字符串话题（大表，`:36-185`）与 `player_activity::deserialize_legacy_type(int legacy_type, activity_id&)` 把旧的整型活动类型映射到 `activity_id` 或 `NULL_ID`（`:188-245`，表里标注哪些已变成 actor、哪些已废弃）。`mongroup::deserialize_legacy` 手写解析旧字段名（`savegame.cpp:1572-1609`）。`player_activity::deserialize` 先判断 `type` 是字符串还是整型（旧存档），并对已废弃的 8 个活动名置 `is_obsolete`；若该活动需要 actor 但存档没有 actor，就用 `migration_cancel_activity_actor` 兜底并改成 `ACT_MIGRATION_CANCEL`（`savegame_json.cpp:412-477`）。
4. **按 id 查找的迁移/兜底**：车辆部件 `vehicle_part::deserialize` 查 `vpart_migration::find_migration(pid)`，命中就换成新部件 id/variant、把 base item 重建为 `part_id_new->base_item`、并追加 `add_veh_tools`（`savegame_json.cpp:3650-3676`）；字段强度级、陷阱、家具在 `submap::load` 里查 `field_migrations`/`trap_migrations`/`furn_migrations`（`savegame_json.cpp:5380-5480`）；专长迁移 `mutation_branch::trait_migration`（`savegame_json.cpp:800-825`）；无效地形 id 回退 `t_dirt` 并 `debugmsg`（`:5390-5395`）。
   - `item::deserialize`（`savegame_json.cpp:3552-3629`）除 `io()` 外还要做：旧 `contents` 迁移（`SOFTWARE` 口袋 → `E_FILE_STORAGE`；相机/手机类把配方/照片搬进新 e-file 物品，`:3563-3620`）；`itype_variant` 缺失时补齐（`:3621-3627`）；`update_inherited_flags()`。

### 7.3 序列化布局：紧凑编码 + 流式读取

- **`submap::store` / `load`**（`savegame_json.cpp:5106-5336` / `:5338-5600+`）：
  - `turn_last_touched`、`temperature`；`terrain` 用 RLE：`"id"` 或 `["id", count]`（uniform 直接 `[uniform_ter, 144]` 后 `return`，`:5112-5143`）；`radiation` 用 `[count, val]` 交替对；`furniture` 稀疏三元组 `[i, j, "id"]`；`items` 流式 `[i, j, itemJSON...]`；`traps` `[i, j, "trap", optional item_type]`；`fields` `[i, j, [type, intensity, age, (version>=39 时 source)]...]`；`graffiti`/`cosmetics`（兼容旧 map 形式）；`phase_reverts`、`spawns`。加载时先 `ensure_nonuniform()`（所以哪怕全同质写回也会变成非 uniform 的普通子图，`:5340`）；`version < 22` 的 `rubble/wreckage/ash` 等旧地形做逐格替换并直接生成掉落物（`:5342-5385`）。注释“TODO: try block around this to error out if we come up short?”承认 RLE 解析对损坏数据不设防（`:5361`）。
  - `mapbuffer::deserialize` 先读 `version` 再循环成员（注释：JSON 成员迭代顺序未定义，必须先取 version，`mapbuffer.cpp:433-436`），逐成员调 `submap::load(jv, member_name, version)`——**流式按成员分派**而不是把整个 submap 读成对象再逐个 get，减少临时对象。
- **overmap 的紧凑编码**（`savegame.cpp:1271-...`）：`layers` 每层是 RLE 行程序列 `[ [ter_id, count], ... ]`（`:1279-1309`）；`map_data` 只写非 placeholder 的 `map_data_summary` 的 24×24 `passable` 位图（base64，`base64_encode_bitset`，`:1315-1331`）；视图文件 `visible`/`explored` 用 `serialize_enum_array_to_compacted_sequence`/`serialize_array_to_compacted_sequence` 做“值+连续计数”压缩（`:1090-1145`），读取端对应 `unserialize_array_from_compacted_sequence`（`:974-993`）。`horde_map` 每个条目写位置、类型或完整 `monster_data`、`destination`、`tracking_intensity`、`last_processed`、`moves`（`:1361-1376`）。
- **RLE 的气味场**（`savegame.cpp:170-197`）：`grscent` 与 `typescent` 两个字符串成员。
- **单文件/压缩**：非压缩为明文 JSON（`o.x.y`、`<omt_x.omt_y.omt_z>.map`、`.mm1/<mmr>.mmr`）；压缩存档用 `zzip`/`zzip_stack` 把多个文件塞进一个归档并用词典压缩（`maps.dict`、`overmaps.dict`、`mmr.dict`，`map_memory.cpp:383-401, 497-521`，`overmap.cpp:3747-3790`）。
- **`weather_manager` 存档**（`savegame.cpp:1705-1772`）：`lightning`、`weather_id`、`next_weather`、`temperature`（华氏）、`winddirection`、`windspeed`、可选 `forced_temperature`、`snow_depth` 稀疏数组（`x,y,depth_mm,last_update`，旧格式的 `z` 被读出并忽略、同 xy 取更深的条目，`:1751-1770`）。
- **`item_location` 的序列化演进**（`src/item_location.cpp:1064-1150`）：5 种 `type` 字符串（`"map"`, `"character"`, `"vehicle"`, `"in_container"`, `"null"`，注意容器类型名是 `"in_container"` 而非枚举的 `container`）。`item_on_map::serialize` 写 `position`（绝对坐标）+ `idx`（`find_index` 遍历该点所有物品计数）+ 可选 `uid`（`target()->uid()`，新机制）；`deserialize` 时若 `position` 缺失则回退读旧字段 `pos`（相对气泡坐标）再用 `here.get_abs(pos_)` 转换（“Save compatibility for change made 2025-02-19”，`:1082-1086`）；`"character"` 缺 `character` 字段时默认玩家（`:1090-1096`）；`"in_container"` 优先按 `uid` 在父容器顶层物品中查找，`uid==0` 时回退 `idx`（`:1124-1141`）；`impl` 的延迟解包 `ensure_unpacked()` 先按 `uid_hint` 查 `unpack_by_uid`，失败且 `uid_hint==0` 才用旧 `idx` `unpack`，都失败 `debugmsg("item_location lost its target item during a save/load cycle")`（`:164-181`）。`item_on_vehicle::serialize` 里载具 base item 用 `idx=-1` 哨兵表示（注释：`#85905` 之后仅保留给旧存档与 base item，`:52-58, 594-618`）。

### 7.4 存档写读入口链

```
game::save()  src/game_io.cpp:734
 ├─ save_player_data() → serialize_json(fout) → # version 头 + JSON       src/savegame.cpp:96-168
 ├─ save_factions_missions_npcs() → master.gsav                           src/savegame.cpp:1841-1868
 ├─ save_dimension_data() → 维度数据（天气、overmapbuffer 全局状态）        src/savegame.cpp:1870-1889
 ├─ save_maps() → map::save() → saven(11×11×21) → MAPBUFFER.add_submap     src/game_io.cpp:586-599
 │               → overmap_buffer.save() → 每 overmap: 视图 + 地形(zzip)   src/overmapbuffer.cpp:247-253
 │               → MAPBUFFER.save() → save_quad → zzip.add_file + compact  src/mapbuffer.cpp:178-361
 └─ save_map_memory() → map_memory::save(pos) → 按 mm_region(8×8) 写 .mmr   src/map_memory.cpp:470-559
```

`map_memory::save` 先把所有已加载的 `mm_submap` 按 `mm_region` 归组、清空 `submaps`，只把距离玩家 `MM_SIZE/2 = 11` 个 submap 内的 `mm_region` 重新装回内存（`rect_keep`，`map_memory.cpp:489-550`）；`load` 时环绕玩家抓取 `MM_SIZE×MM_SIZE = 22×22` 个 submap（`:455-468`），`fetch_submap` 先查缓存、再读盘、否则 `allocate_submap` **整区 8×8 一次分配**（注释“all save/load operations are done on regions of submaps, we need to allocate the whole region at once”，`:333-354`）。`mm_submap::tiles` 懒分配：只有被写过才 `reserve(144)` 并 resize（`:88-96`），读空返回 `default_tile`（`:80-86`）。

---

## 8. 性能手法清单与取舍（逐条带代价）

### 8.1 已由源码证实的 14 条手法

| # | 手法 | 源码锚点 | 收益 | 代价/边界 |
|---|---|---|---|---|
| 1 | **固定尺度分层 + 只对气泡高精度模拟** | `map_scale_constants.h:11-51`；`map.cpp:915-1042` | 世界任意大，活跃集恒定 11×11×21 | 跨层坐标转换与边界摘要维护；离屏降精度 |
| 2 | **uniform submap 懒分配，不写盘** | `submap.h:83-92, 293-295`；`mapbuffer.cpp:246-297` | 海洋/岩层/高空零内存零 IO；保存成本从“全 quad”降为“非 uniform quad” | 写路径都要 `ensure_nonuniform`；uniform 子图载入后仍需 `generate_uniform_omt` 才能补齐缺失项 |
| 3 | **SoA `maptile_soa` + `mdarray` 列主序** | `submap.h:62-72`；`mdarray.h:60-105`；`map.cpp:1603-1619` | 按列扫描连续缓存行，Z 最快变化便于逐层处理 | 多维坐标类型各异，`get_ter({x,y})` 等要构造 `point_sm_ms` |
| 4 | **`cata::colony<item>` 稳定地址容器** | `submap.h:66` | 物品句柄（`safe_reference<item>`、`item_location`）在增删邻居时保持有效 | 非连续内存，遍历比 vector 慢；`active_item_cache` 需额外 `active_items_index` 反查 |
| 5 | **物品列/字段按格懒分配** | `mdarray<colony<item>>`（`submap.h:66`）、`field` 的 `lazy<std::map<...>>`（`field.h:201`）、`mm_submap::tiles` 空 vector（`map_memory.cpp:80-96`） | 大多数空格零堆分配 | `colony` 每个空格自身仍是对象（非零尺寸） |
| 6 | **逐 submap 脏位图 + 输入快照比对** | `level_cache.transparency_cache_dirty`（`level_cache.h:118`）、`mark_changed_submaps_dirty` memcmp（`lightmap.cpp:166-213`）、`outside_rewritten` | 不动的一大片 submap 不重算不重投 | 只覆盖 `outside`/`vehicle_opaque`/天气；地形/家具修改点必须自己 `set_transparency_cache_dirty` |
| 7 | **全局 generation 比对跳过重建** | `level_cache.cpp:10-14`；`map_cache.cpp:82-174`；`map_visibility.cpp:553-573`；`lightmap.cpp:595-600` | O(1) 判定无变化；跨 map 实例一致 | 一改全表作废 `skew_vision` LRU；漏标脏即出现幽灵视野 |
| 8 | **12×12 块光源缓冲 + 邻格去重 + 8 象限实例化投射** | `lightmap.cpp:622-630, 862-873, 1653-1694` | 注释量化：火场从 92,160 条射线到 7,680 条；8 象限编译期展开 | 仍近似（四象限 max + 3×3 模糊）；每层光源多时仍需标脏重建 |
| 9 | **`fastexp` + 2D 距离 LUT + `std::exp` 仅用于视野** | `lightmap.cpp:1573-1588, 1188-1215`；`shadowcasting.h:97-100` | 去掉最热路径的 `sqrt`/`exp` 调用（视野 `sight_calc` 仍用 `std::exp`） | Schraudolph 近似精度有限（相对误差 ~3% 量级 `[推断]`） |
| 10 | **3D 视野用 span 列表 + 斜率整数比较** | `shadowcasting.cpp:14-162` | 斜率 `int_least8_t` 交叉相乘比较，避免浮点；span 分割精确处理不同透明度 | 注释自承“radius 120 definitely will not fit”8 位；`skip_first_row/column` 是防死循环/性能的补丁，逻辑脆弱 |
| 11 | **FOV/光照按“可见层列表”裁剪** | `map_visibility.cpp:535-546` `refresh_vision_levels`；`map_cache.cpp:362-376` | 只给玩家层与其下被 cast 到达的层建光图/做最终可见性；其余层只填太阳光 | `level_reached_by_cast` 需每次 cast 后全层扫描（132×132）一次，有 generation 缓存 |
| 12 | **活动物品按 `processing_speed` 分桶 + 轮转** | `active_item_cache.cpp:45-89, 115-142` | 每回合处理量约 `Σ bucket_size/speed`，大量食物按 600 回合检查一次 | 精度离散；速度必须常量；物品被移出容器时 `safe_reference` 失效靠轮到时清理 |
| 13 | **字段/陷阱/活动物品/车辆用“索引集合”代替全图扫描** | `field_count`+`field_cache`（`map_field.cpp:164-184`）；`traplocs`、`field_furn_locs`、`field_ter_locs`（`map.h:2379-2387`）；`submaps_with_active_items`（`map.h:2406`）；`level_cache::vehicle_list`（`level_cache.h:178-179`） | 只访问有内容的子图/点 | 集合需在加载/修改点同步维护，漏删会留悬挂或多余迭代 |
| 14 | **缓存对象池 + `nullcache` 空对象 + `null_submap`** | `map_cache.cpp:53-68`；`map.h:2391-2396`；`map.cpp:103-121` | 避免反复分配 1.5 MiB 的 `level_cache`；越界读写有安全兜底 | 池中对象不释放内存，会常驻峰值；`nullcache` 永远“全零”，越界访问会被静默当无光/不透明 |
| 15 | **`level_cache` 可平凡拷贝 + `memset` 清空** | `level_cache.h:106-108`；`level_cache.cpp:16-27` | MSVC 下避免标量清零循环（注释：“This murders map test performance”） | 任何新字段都必须保持可平凡拷贝且全零合法，否则 `static_assert` 编译失败；不能放 `std::vector`/`std::set` 等非平凡成员于基础块中（必须另放 `level_cache` 派生部分） |
| 16 | **JSON → FlexBuffer mmap 缓存（按 mtime）** | `flexbuffer_cache.cpp:246-360`；`json_loader.cpp:14-92` | 二次启动几乎免解析；6,783 个 JSON 的加载显著下降 `[推断]` | 首启需写 `.fb`；磁盘空间换时间；缓存与源文件 mtime 强耦合 |
| 17 | **存档 RLE / 压缩序列 + zzip 归档** | `savegame_json.cpp:5106-5210`；`savegame.cpp:1090-1145`；`mapbuffer.cpp:337-360` | 第一次读盘/写盘 I/O 体积缩小；`submap` 全同质只需 `["t",144]` | 压缩开启后 `save_quad` 每个 quad 都 `compact_to(tmp,2.0)`（zstd 帧合并）再改名——I/O 与 CPU 折中；关闭压缩时明文文件多（每 OMT 一文件），注释称“文件存在检查曾占保存 Mapbuffer 总成本近 70%”（`mapbuffer.cpp:253-255`） |
| 18 | **层级计时器 `cata_timer`（33 处 `do_turn` 计时）** | `perf.h:18-122`；`perf.cpp`；`do_turn.cpp`（统计到 33 处 `cata_timer`） | 每个回合自动累计每段耗时、父段/子段/等待时间、次数，`print_stats()` 以树状输出（`perf.h:32-64`）；日志级别 `D_WARNING`、`D_MAIN`（`perf.h:52`） | 每回合约 30+ 次 `steady_clock::now()` 与 map 查找；`wait=true` 用于排除阻塞等待时间并向上冒泡（`perf.h:96-108`） |

### 8.2 源码自认的瓶颈与 TODO（逐条可引用）

| 位置 | 原文要点 | 含义 |
|---|---|---|
| `mapbuffer.cpp:253-255` | “The number of uniform submaps is so enormous that the filesystem overhead for this step of just checking if the quad exists approaches 70% of the total cost of saving the mapbuffer, in one test save I had.” | 存档最贵不是序列化而是**每次检查文件是否存在**；对策是 uniform 跳过 + zzip 内查名 |
| `mapbuffer.cpp:134` | “Could do with a second check against a std::unordered_set<tripoint_abs_sm> of already checked existing but not loaded submaps before resorting to unserializing?” | `submap_exists` 未命中会触发**反序列化整个 quad**，存在重复读盘；热路径应缓存“已知存在”集合 |
| `map.cpp:985-986` | “mlangsdorf 2020 - this is kind of insane, building the cache is not free, why are we doing this?” | `shift` 每步 `clear_vehicle_level_caches` + 重建 `vehicle_list`（21 层），作者自己质疑成本 |
| `map.cpp:946` | `TODO: can probably skip a bunch of iteration here.`（`on_unload` 边缘循环） | `shift` 第一次循环遍历 `11×11` 的所有格子只为找离开的边缘（实际只有一行/列）`[推断]` |
| `map.cpp:1360-1375` | “What is there a better option than this manual check?”、“TODO: minimize copying?” | `on_unload` 构造新 `map_data_summary` 拷贝 `bitset<576>` 再逐格 `passable` 更新 |
| `lightmap.cpp:187` | `TODO: Consider making this just clear the cache and dynamically fill it in as is_transparent() is called` | 透明度整 submap 重算 vs 懒填 |
| `lightmap.cpp:276` | `TODO: [lightmap] Have glass reduce light as well.` | 透明地形不衰减光（玻璃透光=空气） |
| `lightmap.cpp:449` | `TODO: if zlev < 0 is open to sunlight, this won't calculate correct light` | 地下室天窗/天坑的太阳光近似错误 |
| `lightmap.cpp:774-776` | `TODO: [lightmap] Attach natural light brightness to creatures / Allow creatures to have light attacks / facing and arc lights` | 怪物光照只有单点 `luminance()` |
| `lightmap.cpp:1526` | `TODO: Factor in the mirror facing and only cast in the directions ... The naive solution of making the mirrors act like a second player at an offset appears to give reasonable results though.` | 后视镜视野是“第二个玩家”近似，能看到不该看的 |
| `lightmap.cpp:1853-1877` | `apply_light_ray` 的 4 处 TODO（z 比较反转、公共代码重复、坐标裁剪） | 旧射线实现维护质量低 |
| `scent_map.cpp:145-147` | `HACK: This weird long check here is a hack around the fact that scentmap is 2D` | 气味场只有一层，上下 1 层靠“可飞行到达”特判 |
| `scent_map.cpp:171-172` | `Stop updating scent after X turns of the player not moving. Once wind is added, need to reset this on wind shifts as well.` | 无风模型；停更阈值 1000 |
| `map_contextual.cpp:352, 359` | `TODO: Make this happen on all z-levels` | 雨季字段/气味衰减只作用在当前层 |
| `overmap.cpp:1560-1601` | `TODO: throttle processing of monsters.`、`TODO: try to wander to get around obstacles, or smash.`、`TODO: nuanced move costs.` | horde 每回合全量遍历 active 桶，无分片、无绕障、成本恒定 100 |
| `overmapbuffer.cpp:1665` | `TODO: this is an arbitrary radius, replace with something sane.` | 同伴任务 NPC 查询半径拍脑袋 |
| `level_cache.cpp:18-20` | “Some compilers, looking at you msvc, aren't smart enough to turn this into a single fused memset… This murders map test performance.” | 缓存清零实现敏感于编译器 |
| `overmap_map_data_cache.h:23-31` | summary 的 `placeholder` → 写时复制约定（`overmap.cpp:862-865` “overmap pinky promises to never write to this map_data_summary”） | 以注释/纪律维持的共享只读不变量，无语言级保障 |
| `map_items.cpp:1151-1153` | “Get a COPY of the active item list… If more are added as a side effect of processing, they are ignored this turn. If they are destroyed before processing, they don't get processed.” | 迭代期间修改集合的安全模式：快照 + 每次校验 `safe_reference` |
| `mapbuffer.h:82-84` | “There's a very good reason this is private, if not handled carefully, this can erase in-use submaps and crash the game.” | submap 裸指针生命周期靠封装与纪律 |

### 8.3 注释中的“性能哲学”归纳 `[归纳]`

0. **“近似与输入快照”各有边界**：`build_map_cache` 一带的代码说明这套“输入快照判脏”只用在**无法在修改点 hook** 的输入（天气、车辆、动态光源、相机），地形/家具改动仍由调用方显式调 `set_transparency_cache_dirty`（`map_cache.cpp:70-80` 的 `invalidate_map_cache` 是兜底）。自研时应明确区分“可钩住写入口的输入”与“只能采样比对的输入”，而不是指望一套机制通吃。

1. **先活下来，再精确**：多处接受“近似/保留旧 bug”（体温单位混用、后视镜当作第二玩家、气味停更、horde 粗成本、太阳光不做斜射），并把取舍写进注释。
2. **缓存判定靠“输入快照相等”而非“修改者记得打标记”**：`cached_light_sources`、`visibility_inputs`、`sunlight_scene_revisions`、`transparency_outside` 的 `memcmp` 都是这个思路；只有几何/地形这类修改点太分散的才要求显式脏位。
3. **按类型/子图而非按格做簿记**：脏位是 submap 粒度（`bitset<121>`）、字段是 submap 粒度（`field_cache`）、活动物品是 submap 集合、光图是层粒度。格粒度只用于 `seen_cache` 这类要精确挡光的后处理。
4. **全局单调代数**统一“什么变了”，用比较相等 O(1) 判断；这与 ECS 的 revision/change tick 同构。
5. **池化 + 空对象**（`free_cache_pool`、`nullcache`、`null_submap`、`static noitems`、`static nofield`）消除越界与生命周期的分支成本。

### 8.4 三组“该抄 / 不该照抄”的对照

**对照 A：按 submap 位图脏 + 整层重建 vs 按 tile 增量补丁**
- 该抄：透明度/光/视野全部以 submap（12×12）或层为脏单位、整块重算（`lightmap.cpp:188-302`、`1391-1436`）；对于“光源可移动、门可开关、爆炸可改墙”的沙盒，局部补丁的正确性证明远难于整块重算，且 12×12 块重算在 132×132 气泡里成本可控。
- 不该照抄：把整层 21 个 Z 柱每次全重建（`cast_zlight` 清空 21 层 `seen_cache`）；CDDA 靠 `vision_levels_list` 与 `no_floor_gaps` 只重算可达层，但若自研世界没有这种“层间无开口”的典型结构（比如开放世界 2D 无 Z 或所有层都可达），应改为按视野半径内 chunk 重建，或把光照放进更小的 tile chunk（如 8×8/16×16），不必固定 12×12。
- 代价：CDDA 的每个修改路径都必须记住调 `set_transparency_cache_dirty(z)` 等（`map_cache.cpp:70-80` 的 `invalidate_map_cache` 是兜底，但 `loadn`/`shift`/`build_map_cache` 中仍有多处手动标脏）；漏一处不崩但出现“看得见幽灵墙”。

**对照 B：全图统一 `level_cache` 大数组 vs 稀疏/按需结构**
- 该抄：把热字段塞满固定大小的 `mdarray`（`level_cache.h:30-105`），用 `memset` 清空、`static_assert` 可平凡拷贝、每层懒分配 + 空闲池复用（`map_cache.cpp:57-68`）。对固定 132×132 气泡这使所有格内循环没有分支、没有哈希查找。
- 不该照抄：照搬“每层都预分配 ~1.5 MiB × 21 层 ≈ 32 MiB 常驻”（见 §3.1 估算）到更大世界的 chunk 上；对 1000×1000 的 WorldBox 全图对每个 chunk 都挂 5 个 float mdarray + 4 个 bitset 不现实。应把“有实体/有光/已探索”的 chunk 才分配，或沿用 uniform chunk 全零/默认填充（CDDA 的 `sun_uniform` 负值就表示“该层全是均匀天光，无需整数组”，`level_cache.h:158-160`）。
- 代价：CDDA 的 `level_cache` 构造/清空耗内存带宽；读档时 21 层都要 `set_*_dirty` 并 `build_*`，首帧可见性更新代价高。

**对照 C：`string_id` 内联 `_cid/_version` 缓存 vs 每次哈希查找，以及“单一 `int` 下标”vs ECS 句柄**
- 该抄：`string_id<T>` 里 `mutable int _cid; mutable int64_t _version`（`string_id.h:350-360`），`find_id` 版本相等直接解引用数组（`generic_factory.h:167-182`）。这是把“字符串枚举 → 整数下标”的热路径降到两条比较的经典手法；配合 `int_id<T>` 在 `submap::ter`/`frn` 等紧凑存储里只占 4 字节。
- 不该照抄：全局单例工厂 + 每个 `insert` 让全表缓存失效的“加载期 O(n²) 风险”与“不支持多份数据实例（模组切换靠全量 `unload_data` + 重载）”（`init.cpp:645+`、`game_io.cpp:218-225`）。自研若需要热重载/多规则集并存，应把工厂做成**可替换的版本化容器**（如 `shared_ptr<const DefTable>` + 代际号），或在 `insert` 时只递增“版本”而不使已解析的 `_cid` 失效（因为 `unordered_map` 节点地址稳定，但 `list` 是 `vector` 会被 `push_back` 重分配——这就是 CDDA 必须让所有 `cid` 失效的原因 `[推断]`：若 `list` 改用 `deque`/稳定块，则可以在追加时不失效旧 cid）。

---

## 9. 可迁移到自研 WorldBox-like 的模式

### 9.1 空间与流式加载
1. **四层固定尺度**：tile → chunk（推荐 16×16 或 12×12）→ region（如 32×32 chunk 的段目录）→ world；尺度常量一律 `constexpr`，坐标用强类型（`origin + scale`），避免“这个 int 是格还是块”的 bug（CDDA 以 `tripoint_bub_ms/tripoint_abs_omt` 等模板解决，`coordinates.h`）。
2. **chunk 两态**：`uniform`（只存 `base_terrain`）与 `materialized`（分配 SoA 数组）。写接口只暴露 `set_*`，内部自动 copy-on-write（CDDA `ensure_nonuniform`）。对“海洋/沙漠/空天空”这样的大面积统一地形，内存和存档体积直接省掉。
3. **活跃窗口（bubble）固定大小、只搬边缘**：`shift(dx,dy)` 先更新离开边缘的摘要（`on_unload`），再搬指针，再只加载新边缘（`loadn`），最后对两处做离线补算（`actualize`）。把“气泡内/外”与“每帧模拟/宏观代理”分开成两个维度。
4. **三级存档粒度**：chunk 写盘以 region 为单位一个文件（CDDA `seg` 32×32 OMT 的目录分片）；chunk 内用 RLE/稀疏三元组；全局用 zzip/压缩归档并带字典；uniform chunk 不写盘、读时按 overmap 地形再生（`generate_uniform_omt`）。
5. **宏观层摘要**：overmap 每个大格保存一个可写时复制的 `map_data_summary`（24×24 可通行位图，占位版来自地形表、被玩家改动后才变为真实数据），供宏观寻路/怪物潮使用，不读细节地图（`overmap_map_data_cache.h:32-49`，`map.cpp:1319-1377`）。

### 9.2 环境“场”
6. **把“场”当独立网格层而非 tile 属性**：`outside_cache`、`floor_cache`、`transparency_cache`、`sight_cache`、`seen_cache`、`lm` 各一张 `mdarray`，每个都有自己的构建函数与脏判定；不要塞进 `Tile` 结构体里（会破坏 SoA 并让任何改动都要动大结构）。
7. **光源/视野统一公式**：亮度 `I(d)=I0 / (e^{t̄·d}·d)`，`t̄` 是路径平均透明度；`LIGHT_TRANSPARENCY_OPEN_AIR = 2.3 / MAX_VIEW_DISTANCE` 让“空气在最大视距处衰减到约 10%”自动成立（`lightmap.h:41-45`）。2D 游戏可直接使用 `castLight` 八象限（`lightmap.cpp:1227-1359`）或 span 列表（`shadowcasting.cpp`），两者均无浮点斜率（前者浮点、后者 8 位整数）。
8. **批量光源缓冲**：先 `add_light_source` 只记录每格最大亮度 + 颜色累积，再统一投射并在相邻更亮时跳过对应方向（`lightmap.cpp:1653-1694`）。对火灾/爆炸多发场景效果显著（注释 92,160→7,680 射线）。
9. **太阳/天气按纯函数 + 噪声**：温度 = 纬度/季节/昼夜相位 + 4D simplex 噪声（2000 tile 尺度）；光强 = 日月周期 × 天气乘子 + 修正（`weather_gen.cpp:125-155`，`game.cpp:3623-3682`）。**不要**为每个 tile 存温度，用“查询时按需算 + 单回合缓存”。
10. **气味/污染/热度等扩散场**：选择“以观察者为中心固定半径窗口 + 两遍差分（先沿一维预求和再正交方向合成）+ 阻挡/减速标志缓存”，而不是全图迭代；并对玩家静止后停更（CDDA 1000 回合）；对宏观层只保留稀疏“痕迹点”（`overmap::scents`）。

### 9.3 数据驱动与模组
11. **单一注册表 + 类型模板工厂**：`"type" → loader` 的 `DynamicDataLoader`（`init.cpp:263-521`）+ 每类型一个 `generic_factory<T>`；对象统一具备 `id`、`was_loaded`、`load()`、可选 `finalize()/check()`。
12. **继承与覆盖语法**：`copy-from`（单继承，来源可为真实对象或 `abstract`）+ `relative`（加法）+ `proportional`（乘法）+ `extend`/`delete`（集合/容器增删）+ `was_loaded` 语义（继承对象缺字段不报错）。这是**模组生态可维护性**的关键，值得直接借语法。
13. **目录深度即加载顺序（BFS + 字典序）**，把跨类型依赖变成目录布局约定（`LOADING_ORDER.md`）；循环/后向引用进 `deferred` 队列，`finalize()` 统一重试并检测无进展（`init.cpp:186-215`）。
14. **两阶段模组加载**：所有模组主数据按 `active_mod_order` 依次加载（后覆盖前），再统一加载 `mod_interactions`（只对已激活模组），最后 `finalize`。来源跟踪 `src` 向量用于重复定义报错与调试显示（`mod_tracker.h`）。
15. **严格审计**：未读 JSON 字段审计（`report_unvisited`）、每类型 `check_consistency` 在 `finalize` 后统一跑、JSON 错误带文件与成员名、`allow_omitted_members()` 显式豁免。加载期 `loading_ui::show` 显示当前类型，并 `pump_events`。

### 9.4 存档与迁移
16. **版本号在文件头 + 全局 `savegame_loading_version`**：读档先解析版本，各类型读取代码按版本分支（只保留稀疏的“<= N”判断，不维护 N 个 loader）；`# version N` 文本头 + 二进制/JSON 体的“偏移解析”让旧存档可读（`savegame.cpp:199-214`，`json_loader.cpp:117-150`）。
17. **数据驱动迁移表**：`MIGRATION`（旧 id → 新 id + 字段映射）放独立目录按稳定版本命名；运行时再加少量硬编码分支（单位换算、旧枚举→新字符串、活动类型整型→字符串）。删除任何 jsons 实体前必须先迁移。
18. **紧凑编码**：地形 RLE `[id,count]`、辐射 `[count,val]`、稀疏家具/物品三元组；overmap 层与视图用紧凑序列 `[value,count]`；气味用 RLE 字符串。
19. **句柄的 uid + 旧 idx 回退**：物品/实体引用序列化为 `{type, position, idx, uid}`，读取优先 uid、找不到再按 idx，`uid_hint==0` 才走旧 idx（`item_location.cpp:164-181, 1088-1141`）。迁移期保留双通道。

### 9.5 性能工程
20. **层级计时器**（`cata_timer`）以 RAII 在每回合关键阶段埋点，按父子关系输出耗时/次数/自耗时/等待时间；默认日志级别 WARNING，不增加发布噪声。
21. **输入快照判脏**：把“不可见的变化源”（动态光源列表、相机列表、镜子状态、天气能见度）整理成值可比的小结构体向量，与上次比较决定是否重建（`map_cache.cpp:221-357`）。
22. **长列表时间轮**：对大量低频率实体（食物腐烂、尸体复生、充能、作物）按 `processing_speed` 分桶 + 每回合取 `size/speed` 条轮转；`safe_reference` 处理失效。
23. **有界行动子循环 + 行动点最大者优先**（`vehproceed`、怪物 `moves`）防止一帧内单个实体无限行动。
24. **`lru_cache` 对昂贵查询做记忆化**（`sees(F,T)` 上限 100,000，键打包为两个整数；场景 revision 变化即清空）。

---

## 10. 避坑清单（证据化）

1. **别把 `submap` 裸指针传来传去**：CDDA 在 `mapbuffer.h:82-84` 明确警告“删除在用 submap 会崩”，并把 `remove_submap` 设为私有；`map::shift` 与 `map::saven` 的指针所有权交接（`add_submap(abs, submap*)` 重载）连作者都留 `FIXME: make submap ownership semantics sane`（`mapbuffer.cpp:94`）。→ 自研用 `shared_ptr`/稳定 ID 或“气泡只借、仓库独占”的显式契约。
2. **别让 uniform 优化半途而废**：`submap::load` 开头无条件 `ensure_nonuniform()`（`savegame_json.cpp:5340`），意味着**从磁盘读回的空旷子图也会被展开成非 uniform**；而 `mapbuffer::save_quad` 只在 4 个全 uniform 时跳过。结果：走过并保存过的海洋/山地再也不会是 uniform，存档体积与内存会回升。→ 自研读回后若全同质应主动 `revert_to_uniform()`。
3. **别按“格子”存温度**：CDDA 只在 `weather_manager::temperature_cache` 里按回合缓存点查询（`weather.cpp:1211-1230`、`do_turn.cpp:563`），温度是位置+时间+种子的纯函数；逐格温度数组会让“时间变了要全图刷新”变成噩梦。
4. **别把 `conditional` 标脏漏点当小事**：`build_transparency_cache` 依赖 `transparency_outside`、`transparency_vehicle_opaque` 快照 vs 当前数组的 memcmp（`lightmap.cpp:166-213`），但地形/家具修改没有快照比对，只能靠调用方 `set_transparency_cache_dirty`；一旦某条新修改路径忘调，玩家会看到穿墙光或幽灵视野。→ 把 `set_*` 收进 `map::set_ter/set_furn` 等唯一写入口。
5. **别把 `vector` 当“只追加不会移动”的存储**：`generic_factory::list` 是 `vector<T>`，`insert` 递增 `version` 使所有 `string_id::_cid` 缓存失效（`generic_factory.h:392-398` 注释：invalidate “all possibly cached missed lookups”）。若改成 `deque` 或稳定块数组，可避免追加就让全表缓存作废 `[推断]`。
6. **别把 LUT/8 位斜率用在超出规格的范围**：`shadowcasting.cpp:14-16` 的 `slope` 用 `int_least8_t` rise/run，注释明说半径 60 够用、半径 120 “definitely will not fit”；若把视野半径调大到 120 会静默溢出。同样 `lru_cache` 键把坐标压进 `x<<20|y<<10|z`（`map_visibility.cpp:235-236`）也假设坐标 < 1024。
7. **`temperature_cache.clear()` 是 O(entries) 而非 O(1)**：`unordered_map::clear` 逐节点释放；每回合若缓存了几千个格（例如大量燃烧物品各自算温度），每天/每回合都会分配再释放。→ 自研应使用 `vector` 复用 + 时间戳版本，或用 `flat_hash_map`。
8. **别照抄“每回合重建所有 21 层场景缓存”**：`build_scene_caches()` 每回合一进就扫 21 层的 `outside/floor/vehicle`（虽然每个函数对 dirty 位有快速返回），`build_map_cache` 还构造 `moncams`/`vision_parts`/`light_sources` 等多份 `std::vector`，在大量 NPC/怪物/车辆下会产生每回合固定分配。→ 预分配成员 vector 并复用、按“变化层”增量处理。
9. **`shift` 的 11×11×21 `update_vehicle_list` 与 `rebuild_vehicle_level_caches` 是每步滑动的固定税**：作者自己留注“building the cache is not free, why are we doing this?”（`map.cpp:985-986`）。→ 把载具索引做成可增删的单链表/哈希，而不是清空重建。
10. **`on_unload` 每次都会新建 `map_data_summary` 并拷贝 576 bitset（`map.cpp:1362-1375`）**，哪怕只改了 1 格可通行性。→ 用 COW + in-place 写并只在真正需要时复制。
11. **`scent_map` 是 2D 的、且有 `HACK`**（`scent_map.cpp:145-147`），上下楼靠“能飞到下一层”特判；若自研游戏有飞行/多层，设计阶段就要决定气味/热度是 2.5D（每层一套）还是 2D 投影。
12. **别在需求里依赖“mod 加载顺序自动解决依赖”**：CDDA 的 `active_mod_order` 必须在建世界时由依赖树排好（`game_io.cpp:529-534`），运行时不做拓扑排序；且在测试/开发工具里 `check_mod_data` 是另写一套循环（`game_io.cpp:127-211`）。→ 自研若做模组，应在加载前拓扑排序并给出环检测。
13. **`json` 未读字段审计要求“显式豁免”**：新字段若只由 `finalize()` 二次读，或刻意忽略，必须 `allow_omitted_members()`；`generic_factory.h:264`、`:327`、`:343`、`init.cpp:222` 等处都有。→ 自研若采用同机制，要提供清晰报错与豁免 API，否则开发者会习惯性全局关闭审计。
14. **别把“压缩存档”当零成本**：`save_quad` 对每个 quad `compact_to(tmp, 2.0)` 后 rename（`mapbuffer.cpp:354-360`），`worldfactory.cpp:2240-2290` 的存档转换要把每份 `.sav` 读出、改文本头、塞进 zzip；压缩带来 CPU 与临时文件开销。
15. **`item_location` 的兼容包袱**：`idx` 定位到 `uid` 定位迁移期保留了 `find_index`（线性遍历该点/容器全部物品，`item_location.cpp:60-73`）和 `uid_hint==0` 回退；`item_location` 的 `impl` 5 个子类有 `mutable safe_reference` 和 `needs_unpacking` 延迟解包（`:164-185`）。若自研物品/实体句柄从一开始就用稳定 uid，就无需这条技术债。
16. **`vehproceed` 列表失效处理**：`cur_veh->v = cur_veh->v->act_on_map(*this); if(!v) vehicle_list = get_vehicles();`（`map_vehicle.cpp:530-533`）——处理“迭代过程中车辆被摧毁”的务实手法：检测返回值后重建列表。自研遍历实体列表做可能删除的更新时，要么用索引/句柄校验（`process_items_in_vehicles` 的 `contains_vehicle` 检查，`map_items.cpp:1216-1236`），要么快照后重建。

---

## 11. 未验证项与复核方式

| 项 | 现状 | 复核方式 |
|---|---|---|
| `level_cache` 单层/全气泡精确字节数 | 按字段类型手工累加估算（§3.1），未编译 `sizeof` | 在测试中 `sizeof(level_cache_default_zero_members)` 及 21 层合计；或用 `cata_timer` 实测 |
| `pathfinding_cache` 实际大小 | 仅确认含 132×132 的 `PathfindingFlags` 数组（`pathfinding.h:134-141`），未读 `PathfindingFlags` 定义 | 读 `pathfinding.h` 中 `enum class PathfindingFlags` 或 `sizeof` |
| `fastexp` 相对误差 | 仅注“Schraudolph 近似”，未数值验证 | 写小测试对比 `std::exp` |
| 实际性能热点排序（build_map_cache / monmove / A* / overmap 批处理 / 存档） | 主报告与本文均为 `[推断]`；环境无法运行游戏 | 在构建后开 `cata_timer` 的 `print_stats()` 日志或 perf 采样 |
| `mapbuffer::submap_exists` 的重复反序列化次数 | 逻辑上未命中即读整个 quad（`mapbuffer.cpp:132-146`），未量化 | 加计数打点或看 `D_INFO` 日志 |
| `weather_gen` 各常量（`daily_magnitude_K` 等）取值 | 未逐一定位行号，仅引用公式结构（`weather_gen.cpp:125-155`） | 读 `weather_gen.cpp:30-90` 与 `data/json/region_settings.json` 中 `base_temperature` 等 |
| `item_location` 的 `uid` 分配与恢复机制 | 仅见 `target()->uid().is_valid()`（`item_location.cpp:288-289`），未读 `item::uid()` | 查 `item.h` 的 `uid()`/`set_uid` 与 `savegame_json.cpp` 的 `item::io` |
| 模组 `dependency_tree` 的环检测细节 | 未读 `mod_manager.cpp` 内 `dependency_tree` 实现（部分在模板/头文件） | 读 `mod_manager.cpp:183-212` 与其包含的 `dependency_tree.h` |
| `activity_actors::deserialize_functions` 全部条目数 | 仅确认注册表存在（`activity_actor.cpp:15905`） | 统计 `activity_actor.cpp:15905` 到表尾的空格缩进条目 |

---

## 12. 核心锚点索引（本次精读新增/复核）

- 尺度：`src/map_scale_constants.h:11,12,16,17,19,20,27,30,37,41,44,47,49,51`
- submap：`src/submap.h:62-72`（SoA）、`:83-92`（ensure_nonuniform）、`:155-164`（set_all_ter/uniform_ok）、`:199-231`（static noitems/nofield）、`:293-295`（is_uniform）、`:306-337`（元数据成员）、`:345`（elements）；`src/submap.cpp:21-30`（swap_soa_tile）、`:204-279`（rotate）、`:391-495`（merge_submaps）
- 气泡：`src/map.cpp:71-87`（构造）、`:105-121`（maptile_at 越界回落 null_submap）、`:817-830`（save）、`:832-883`（load）、`:885-907`（shift_bitset_cache）、`:915-1042`（shift）、`:1071-1096`（saven）、`:1133-1251`（loadn）、`:1253-1317`（actualize）、`:1319-1377`（on_unload）、`:1393-1418`（inbounds）、`:1603-1619`（get_nonant）、`:1832-1873`（max_populated_zlev）
- 缓存：`src/level_cache.h:30-105,106-108,110-197`；`src/level_cache.cpp:10-27`；`src/map_cache.cpp:53-68`（pool）、`:82-174`（update_visibility_cache）、`:176-199`（build_scene_caches）、`:209-377`（build_map_cache）
- 光照：`src/lightmap.h:15-57,61-89,96-104`；`src/lightmap.cpp:128-155`（物品光）、`:166-302`（transparency）、`:304-385`（vision transparency/overrides）、`:387-407`（character light）、`:413-551`（sunlight）、`:581-913`（lightmap）、`:915-928`（add_light_source）、`:1024-1154`（apparent light）、`:1188-1215`（trig LUT）、`:1218-1359`（castLight/castLightAll）、`:1391-1570`（seen cache/ledges/mirrors）、`:1573-1600`（fastexp/light_calc/light_check）、`:1602-1695`（apply_light_source）、`:1747-1841`（arc）、`:1843-1932`（ray）
- 视野：`src/shadowcasting.h:24-30,38-90,97-117,140-145`；`src/shadowcasting.cpp:14-66`（slope/span）、`:72-162`（split_span）、`:168-360`（horizontal segments）、`:536-666`（cast_zlight）；`src/map_visibility.cpp:64-69`（cast_reached）、`:148-164`（level_reads_as_blank）、`:213-326`（sees+LRU）、`:328-459`（coverage/ledge）、`:512-546`（level_reached/refresh_vision_levels）、`:553-605`（sunlight/rebuild）、`:670-715`（scent_blockers）
- 建筑缓存：`src/map_architectural.cpp:800-858`（outside）、`:936-1015`（inter-level/floor）
- 气味：`src/scent_map.h:21,47-90`；`src/scent_map.cpp:59-66`（decay）、`:81-98`（shift）、`:100-157`（get/set/inbounds）、`:169-267`（update）；`src/map_contextual.cpp:351-360`（decay_fields_and_scent）；`src/overmapbuffer.cpp:780-809`（scents_near/set_scent）；`src/overmap_types.h:7-17`（scent_trace）
- 温度：`src/weather.h:32-47,204-252`；`src/weather.cpp:673-710`（windchill）、`:1050-1093`（update_weather）、`:1205-1242`（get_temperature）、`:489-493`（rain decay）；`src/weather_gen.cpp:42-45,96-155`；`src/game.cpp:1647-1746`（heat radiation/convection）、`:3623-3685`（natural light）；`src/character_body.cpp:418-470,524-567,655-730`（bodytemp）
- 物品处理：`src/active_item_cache.h:18-58,62-100`；`src/active_item_cache.cpp:45-89,115-142`；`src/map_items.cpp:1102-1140`（process_items）、`:1148-1190`（submap）、`:1238-1300`（vehicle）；`src/item.cpp:4225-4241`（processing_speed）；`src/map_field.cpp:164-184,440-520`
- 载具：`src/map_vehicle.cpp:198-225`（vehicle list/cache）、`:423-501`（vehmove）、`:503-536`（vehproceed）
- 数据驱动：`src/init.cpp:151-215,263-521,523-623,625-643,806-953,955-1059`；`src/generic_factory.h:139-584,590-1019`；`src/json_loader.cpp:14-150`；`src/flexbuffer_cache.h:50-74`；`src/filesystem.cpp:313-368`；`src/mod_tracker.h:34-84`；`src/mod_manager.cpp:119-145,183-212,253-328,477+`；`src/game_io.cpp:218-247,507-568`；`data/json/LOADING_ORDER.md:9-35`；`doc/JSON/JSON_INHERITANCE.md:15,21,155,182`；`doc/JSON/OBSOLETION_AND_MIGRATION.md:41-43`
- 存档：`src/savegame.cpp:84-91,96-168,170-214,220-330,974-1145,1271-1380,1545-1610,1705-1772,1841-1889`；`src/savegame_json.cpp:385-477,5106-5336,5338-5600+,3552-3642,3650-3733`；`src/savegame_legacy.cpp:36-245`；`src/map_memory.h:22-96,101-194`；`src/map_memory.cpp:280-354,455-559`；`src/overmapbuffer.cpp:101-123,247-268,328-371`；`src/overmap_map_data_cache.h:32-49`
- 句柄/活动：`src/item_location.h:48-238`；`src/item_location.cpp:60-100,104-191,264-382,569-630,1064-1150`；`src/player_activity.h:37-100`；`src/activity_actor.h:16-160`；`src/activity_actor.cpp:15905,16061-16062`
- 性能工具：`src/perf.h:18-122`；`src/perf.cpp:1-14`；`src/lru_cache.h:1-90`；`src/shadowcasting.cpp`（slope 注释）
- 时间线：`src/do_turn.cpp:554,563,625,628-629,753-754,759,765,769,773,791,796`；`src/game.cpp:880-901,10293-10382`；`src/game_io.cpp:241-247,586-599`；`src/handle_action.cpp:3183`；`src/avatar_action.cpp:171,717`
