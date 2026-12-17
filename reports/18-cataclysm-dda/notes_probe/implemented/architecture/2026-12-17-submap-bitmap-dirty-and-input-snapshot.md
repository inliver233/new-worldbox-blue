# Agent Note: 场景缓存以 submap 脏位图为主、输入快照比对为辅的失效协议

Status: implemented

## Problem

现实气泡固定为 11×11 个 12×12 submap、共 21 个 Z 层（`src/map_scale_constants.h:11-51`），每层 `level_cache` 同时缓存透明度、视线透明度、玩家视野、相机视野、太阳光与人工光、可见性等级等约 1.5 MiB 级数组（`src/level_cache.h:30-105`）。门开关、车辆部件移动、爆炸改墙、天气能见度变化、角色/怪物/车灯移动都在改变这些缓存的输入。若要求所有修改点都正确调用标脏函数，数百处写路径必然漏标；若每回合全量重建，21 层 FOV 与光源投射的代价不可接受。

## Decision

- **主通道是显式 submap 级脏位图**：`transparency_cache_dirty` 与 `vision_transparency_dirty` 是 `bitset<MAPSIZE*MAPSIZE>`（`src/level_cache.h:118-121`），索引为 `smx*MAPSIZE+smy`；`build_transparency_cache` 只遍历被置位的 submap（`src/lightmap.cpp:242-246`），`map::invalidate_map_cache`、`map::loadn` 等在几何/加载变化处统一置位（`src/map_cache.cpp:70-80`、`src/map.cpp:1187-1192`）。
- **无法在写入口挂钩的输入用“快照 + 比对”兜底**：`outside_cache` 与 `vehicle_opaque_cache` 的输入每次重建后拷入 `transparency_outside`、`transparency_vehicle_opaque`；下次构建先 `memcmp` 整块，若有差异按 submap 逐列 `std::equal` 只置脏变化的 submap（`src/lightmap.cpp:166-213, 286-288`）。天气的 `sight_penalty` 与 `built_sight_penalty` 不等则整层置脏（`:201-203`）。
- **动态光源用值列表比对**：`build_map_cache` 每回合收集玩家、NPC、怪物、`level_cache::vehicle_list` 中车辆灯为 `vector<light_source_state>{light, pos, dir}`，与上次 `cached_light_sources` 比较，只对集合发生变化的 Z 层调用 `set_lightmap_cache_dirty`（`src/map_cache.cpp:281-357`、`src/map.h:2487-2496`）。注释说明为何改用 `level_cache::vehicle_list` 而非遍历 submap：后者代价超过静止构建其余部分（`src/map_cache.cpp:311-312`）。
- **视野/可见性用 generation 比对**：每次 `cast_zlight` 后推进全局单调 `seen_cache_generation`；`update_visibility_cache` 把位置、光照代数、视线代数、字段代数、瞄准、阈值、心灵视界等打包成 `visibility_inputs`，与该层上次的 `visibility_keys[z+10]` 相等即跳过（`src/map_cache.cpp:100-127`、`src/map.h:142-167`）；`update_sunlight` 比对自然光与各层 `sight_revision/geometry_revision` 快照（`src/map_visibility.cpp:553-573`）。
- **代价控制**：只有四值任一变化且 `cast_reached(p)`（该格当前在 seen/camera 缓存中被看到）才置 `seen_cache_dirty`（`src/lightmap.cpp:224-239`、`src/map_visibility.cpp:64-69`）。

## Alternatives considered

1. **所有输入都用输入快照比对（不设显式脏位）**：最强论据是“没有修改点需要记着标脏，永远不会漏”，并且对天气、车辆这类无法集中挂钩的输入已验证有效。否定原因是：透明度与视线依赖地形、家具、字段三层数据，修改点分散在数百个函数里，要维护一份与 `transparency_cache` 等价大小的输入快照（每格 ter/furn/field 的透明性）意味着每次构建都要全图逐格重读输入，成本等于重建本身；因此只对 outside/vehicle_opaque 这类“别处已有现成 bool 数组”的输入使用快照。
2. **全图逐格脏位图（132×132 位）而不是 submap 位图**：论据是精度更高，只重算真正变化的那一格。否定原因是重算路径按 submap 组织（取 submap 内 ter/furn/obj 对象有固定开销），12×12 的粒度与数据布局匹配；视野缓存 `seen_cache` 本身是整层清空重投，格级脏位无法转化为局部 FOV 更新（`src/lightmap.cpp:1413-1432`）。
3. **不缓存，每次绘制/查询时按需计算透明度与光照**：`src/lightmap.cpp:187` 有 TODO 记录过这个念头（“make this just clear the cache and dynamically fill it in as is_transparent() is called”）。论据是消除失效状态。否定原因是 FOV 投射与 `apparent_light_at` 会反复读取同一格透明度，懒填会让一次投射变成大量树状重入，也失去整块重算的缓存局部性。

## Consequences

收益：静止回合只付“指针向量构造 + 比较”的固定小成本；地图改动的代价与改动 submap 数成正比；玩家看不到的改动不触发 FOV 重投；`shift`/`loadn` 只需对受影响层置位即可。

代价与边界：地形/家具/字段的修改路径必须自行标脏，漏一处会出现“幽灵视野/穿墙光”而不崩溃（`src/level_cache.h:133-148` 注释把每个 revision 的语义都写在字段上方，正是为了提醒维护者）；`visibility_inputs` 新加字段必须同步更新 `operator==`（`src/map.h:158-166`）；输入快照多占两份 132×132 bool 数组。`build_map_cache` 的每回合动态光源向量在大量 NPC/怪物/车辆时仍是固定开销。

重访信号：若某类地图修改（如大范围火灾同时烧毁大量地形）导致整层重建成为帧时间尖峰，可把脏位图改为两倍分辨率的半 submap（6×6）或按视野半径裁剪重算；若引入多线程，需把“脏位图 + generation”改为每 worker 私有副本再合并。
