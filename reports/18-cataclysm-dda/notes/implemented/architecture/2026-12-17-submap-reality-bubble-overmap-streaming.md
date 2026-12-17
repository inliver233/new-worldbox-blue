# Agent Note: 分块流式世界：submap—现实气泡—overmap 三层切片（本项目最值得抄的架构决策）

Status: implemented

## Problem

项目要同时承载三类彼此冲突的需求：玩家周围需要逐格、逐秒、跨 21 个 Z 层的精细模拟（12×12 小格、物品、字段、陷阱、车辆、光照、视野）；整个世界是 180×180 的 overmap 格、每格 2×2 个 submap、21 层，且不能一次性生成或常驻；玩家离开后世界仍要保留修改、怪物群体与聚落位置，读档后还能继续演化。若把“地图”实现成一张全局稠密网格或始终驻留的完整对象图，内存、读档时间与每帧缓存重建都会不可接受。项目需要一个明确的分层、按需加载、可持久化的空间切片契约。

## Decision

项目把空间切成固定粒度的四层，并让每一层只持有下一层的轻量索引或按需物化：

- **常量层**：`src/map_scale_constants.h:11-51` 固化 `MAPSIZE=11`、`HALF_MAPSIZE=5`、`SEEX=SEEY=12`、`MAPSIZE_X/Y=132`、`MAX_VIEW_DISTANCE=60`、`OMAPX/Y=180`、`SEG_SIZE=32`、`OVERMAP_DEPTH=10`、`OVERMAP_HEIGHT=10`、`OVERMAP_LAYERS=21`。现实气泡因此恒为 11×11 个 submap、每个 submap 12×12 格、共 21 层。
- **submap 层（局部数据块）**：`submap` 持有 `maptile_soa`（`src/submap.h:62-72`：地形、家具、发光计数、物品 colony、字段、陷阱、辐射的 SoA 数组）。只有当该 submap 被修改到非同质时才通过 `ensure_nonuniform()`（`src/submap.h:83-92`）分配 `m`；`is_uniform()`（`src/submap.h:293-295`）表示纯地形块，注释明确说明这类块不落盘、读取时重生成更快。submap 还带 `active_item_cache`（`src/submap.h:308`）、车辆列表、部分建造、营地、spawns 与 `last_touched`。
- **mapbuffer 层（磁盘缓冲）**：全局 `MAPBUFFER` 以 `std::map<tripoint_abs_sm, std::unique_ptr<submap>> submaps`（`src/mapbuffer.h:92`）缓存已加载 submap；`lookup_submap` 按需从 quad 文件反序列化（`src/mapbuffer.cpp:114-138`），`save_quad` 以 overmap 格为单位一次写出 2×2 个 submap 到 `x.y.z.map` 四联文件（`src/mapbuffer.cpp:44`、`src/mapbuffer.cpp:233`），并支持 zzip 压缩。
- **map 层（现实气泡）**：`map::shift` 在玩家跨 submap 时只做最小搬运：卸载边缘、更新绝对坐标、移动陷阱与缓存、复制内部网格、只为新进入的边调用 `loadn`（`src/map.cpp:915-1042`）。`map::loadn` 检查 2×2 submap 是否完整，不完整则生成该 OMT 的 2×2×21 小地图，再逐 Z 挂接 MAPBUFFER 中的 submap、重建缓存与车辆列表（`src/map.cpp:1133-1247`）。`map::actualize` 在网格进入气泡时补算离线期间的活动物品、字段、漏斗、植物生长、腐烂等（`src/map.cpp:1253` 起）。
- **overmap 层（宏观索引）**：`overmap` 的每层 `map_layer`（`src/overmap.h:215-226`）保存 180×180 的地形 ID、可见度枚举（`om_vision_level`：unseen/vague/outlines/details/full）、已探索位、共享的 `map_data_summary`（`src/overmap_map_data_cache.h:32-49`：24×24 可通行位图，占位符按写时复制更新）以及备注/额外信息；大型实体如怪物群、营地、无线电、车辆、城市、河流只存宏观记录。`overmapbuffer::get` 先查内存缓存，未命中再读档或生成并 `populate()`（`src/overmapbuffer.cpp:101-124`）。
- **跨层代理**：overmap 上不常驻完整怪物，而用 `horde_entity` 保存目的地、追踪强度、速度、怪物类型 ID 与可选的 `unique_ptr<monster>`（`src/horde_entity.h:18-45`）；仅当怪物进入现实气泡时才在 `overmap::move_hordes` 中通过 `g->place_critter_around` 物化并移出宏观表（`src/overmap.cpp:1559` 起）。

这一决策的硬边界是：玩家附近的精细模拟只在 11×11 submaps 内发生；外部世界用 OMT/overmap 粒度与代理对象表示；跨边界时通过“物化/反物化”和 `actualize` 的离线补算保持一致性。

## Alternatives considered

1. **全局稠密世界网格 + 对象常驻**：实现最简单，所有查询都是直接索引，也无需物化/反物化与存档分层。问题是 180×180×21 的格网约 68 万个 OMT、数亿 tile，加上每格物品/字段/光照缓存，内存与初始化时间都不可接受；即使只存地形，也丢失了“离线演化靠聚合而非逐格”的 LOD 价值。项目以固定粒度切片换取常驻内存上限，故否定。
2. **按 chunk 无限流式、无宏观层的纯 Minecraft 方案**：靠近加载、远离卸载很直接，但玩家离开后怪物群体、城市与事件无法低成本演化，也无法做“远方的僵尸潮正逼近”这类宏观信号。项目保留 overmap（`OMAPX=180`）与 horde 聚合，专门解决离屏宏观演化，故否定纯 chunk 方案。
3. **让 submap 始终完整分配（取消 uniform 懒分配）**：可避免 `ensure_nonuniform` 分支与加载时重建，但大量未改动的地形块（尤其地下岩层、开阔水面）会浪费 12×12 全字段内存并拖慢保存。项目选择 uniform 不落盘的取舍（`src/submap.h:291-295` 注释称重新生成更快），故否定。
4. **在 overmap 上常驻完整 `monster` 对象**：见 rejected 笔记 [overmap 常驻完整怪物对象](../../rejected/architecture/2026-12-17-resident-monster-objects-on-overmap.md)，因内存与 hash key 体积不可控而被否，改为 `horde_entity` 代理。

## Consequences

收益：常驻内存被限制在现实气泡 + 少量 overmap 缓存 + 已加载 submap 缓冲；`shift` 每跨一个 submap 只加载新边缘，避免整图重建；uniform 块不落盘减少存档体积；overmap 的 24×24 位图与 horde 代理让宏观演化保持 O(实体数) 而非 O(格数)。

代价与已知上限：多层坐标换算（bub/abs_sm/abs_omt/abs_ms 等强类型）显著增加代码复杂度；物化/反物化必须补齐全部状态（`horde_entity` 的 `monster_data` 仅在被物化后存在，说明部分怪物状态在宏观层会丢失细节，见 `src/horde_entity.h:29-30` 与 TODO）；`map::shift` 里重建车辆缓存的注释承认“有点疯狂”；`MAPBUFFER::remove_submap` 警告删除仍被引用的 submap 会导致崩溃（`src/mapbuffer.h:82-84`），说明生命周期仍靠调用者纪律。[推断] 这类设计适合可局部分块、且允许离屏降精度的世界模拟；若游戏要求全球逐格确定性，需额外保存降精度期间的事件日志或每格 RNG 状态。

重访信号：当离屏事件需要精确到 tile（如全图火灾蔓延）时，当前 overmap 聚合不足，需要新的中间 LOD 或事件队列；当 `submaps` 的全局 map 查找成为热点时，按 `tripoint_abs_sm` 分片或加入 LRU 上限是下一步。
