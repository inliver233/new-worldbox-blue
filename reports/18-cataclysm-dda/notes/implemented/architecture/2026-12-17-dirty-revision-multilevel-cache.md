# Agent Note: 多级脏标记 + generation 版本号的场景缓存（光照、视野、可见性、地图记忆）

Status: implemented

## Problem

现实气泡为 11×11 个 submap、每个 submap 12×12、共 21 层（`src/map_scale_constants.h:11-51`）。每回合都要处理移动、门开关、车辆灯、天气、昼夜、怪物与 NPC 光照，若每帧对约 3.6 万个 tile 全量重建 FOV、光照、可见性与地图记忆，单回合代价不可接受；但任何地图变化又必须及时反映到视野与光照上。需要一个能精确判断“哪些层、哪些缓存失效”的脏标记系统，并且避免无变化时重建。

## Decision

- **逐 Z 层缓存结构**：`level_cache_default_zero_members`（`src/level_cache.h:30-105`）集中存放 lm/sun_lm/sm、light_color_cache、light_source_buffer、outside_cache、floor_cache、transparency_cache、sight_cache、vision_transparency_cache、seen_cache、camera_cache、visibility_cache、map_memory 位图、field_cache 等，并通过 `static_assert` 保证可平凡拷贝以便 `memset` 式清空；`level_cache` 追加脏位图与 generation 计数（`src/level_cache.h:110-196`）：`sight_revision`、`geometry_revision`、`field_revision`、`lightmap_generation`、`sun_revision`、`visibility_generation` 等。
- **显式重建入口**：`map::build_map_cache`（`src/map_cache.cpp:209` 起）按需重建场景缓存；只有头像/相机输入变化时才重算 FOV；动态光源（角色、NPC、怪物、车灯）重新收集后，仅对“光源集合发生变化”的层标脏光图；`map::update_visibility_cache`（`src/map_cache.cpp:82`）用输入 generation 比对 `visibility_inputs`（`src/map.h:140-165`）决定是否重算；`map::ensure_scene_caches`（`src/map_cache.cpp:201`）懒初始化。缓存对象来自空闲缓存池（`src/map_cache.cpp:55-67`），减少频繁分配。
- **光照压缩与衰减**：`lightmap.h:45-56` 定义 `LIGHT_TRANSPARENCY_OPEN_AIR = 2.3 / MAX_VIEW_DISTANCE`、`LIGHT_RANGE(b) = int(-log(LIGHT_AMBIENT_LOW / b) / LIGHT_TRANSPARENCY_OPEN_AIR)`；`apply_light_ray`（`src/lightmap.cpp:1843-1932`）沿射线累计透明度，按 `lm_val = luminance / (fastexp(transparency * distance) * distance)` 衰减并在不透明格终止；`generate_lightmap`（`src/lightmap.cpp:581` 起）先把光源按 12×12 块缓冲再投射，注释明确对比 12×12 区域全程 92,160 条射线与缓冲后 7,680 条射线的差距（`src/lightmap.cpp:864-865`），另有 3×3 颜色模糊。`build_seen_cache`（`src/lightmap.cpp:1391` 起）跨 21 Z 做阴影投射。
- **可见性与 FOV 缓存**：`map::sees`（`src/map_visibility.cpp:213-330`）使用容量 100,000 的 `skew_vision_cache` LRU，缓存以打包坐标作键，用 Bresenham 与 3D 斜率/地板检查；`Creature::sees`（`src/creature.cpp:605-780`）先处理隐身、红外、心灵视野、相邻特例，再做 `sight_range(ambient_light_at)` 与 `seen_cache` 查询。`do_turn.cpp:537` 每回合先 `m.build_map_cache(levz, true)` 再进入怪物行动（`src/do_turn.cpp:786-797`）。
- **地图记忆解耦**：`map_memory`（`src/map_memory.h`）按 `map_memory_id` 记录已见地形，供离屏与远处渲染使用，不参与即时 FOV 计算。

## Alternatives considered

1. **每回合全量重算 FOV/光照**：实现简单、无脏标记泄漏风险；但 21 层 ×132×132 的视野投射与数万条光源射线每回合跑一遍，在大量怪物/NPC 与车灯场景下 CPU 不可承受。项目选择分块缓冲、按层标脏与缓存复用，故否定。
2. **事件驱动增量更新（门开时只更新局部光线）**：理论上最省；但光源可移动、透明度可被车辆/家具/爆炸改变，且 FOV 的遮挡具有全局性，局部补丁容易漏掉阴影变化。项目用“变化就整层重建 + generation 比对 + 跨调用缓存”的折中，故否定细粒度增量。
3. **GPU 计算视野/光照**：可大规模并行；但游戏以 ASCII/2D 瓦片与 CPU 单线程模拟为主，GPU 读回与确定性保存复杂，且 `src` 中未发现通用 GPU 计算路径。项目保持 CPU 端阴影投射与缓存，故否定。

## Consequences

收益：无变化回合复用缓存；每个 Z 层可独立重建；光照射线数通过 12×12 缓冲大幅下降；`seen_cache` 与 `skew_vision_cache` 避免大量重复射线检测；`map::build_map_cache` 在 `do_turn` 中统一入口便于调优。

代价与已知上限：多处缓存与 generation 字段必须成对维护，任何修改地形的路径忘了标脏就会出现“幽灵视野/残影光”；`map::shift` 的注释还承认车辆缓存重建代价（`src/map.cpp` 内注释）；`level_cache` 每层预分配的巨大数组本身占内存；地图记忆与实时可见性分离，读档/切换地图时要额外同步。`scent_map::update` 在 1000 回合无变化后停止更新也是一种以“近似”换性能的缓存策略（`src/scent_map.cpp:169-260`），说明这些上限是设计接受的。

重访信号：若某类地图修改频繁导致整层重建成为瓶颈，才值得引入以 tile 为中心的脏区域；若出现读回 GPU 的架构，可重估 GPU FOV。
