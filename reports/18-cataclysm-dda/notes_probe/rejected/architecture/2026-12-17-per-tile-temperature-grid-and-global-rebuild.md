# Agent Note: 逐格温度网格与每回合全图重建环境缓存（被否）

Status: rejected — 逐格温度让“时间推进”变成全图写入，全量重建在 21 层×132×132×多投射器下成本不可接受；项目改用纯函数温度查询 + 点缓存与分层脏位图

## Problem

环境系统（温度、光照、视野、气味、透明度）需要被物品腐烂、角色体温、怪物感知、植物生长与建造规则以任意位置、任意时刻读取。最直观的设计是给每个 tile 存一份当前值（温度数组、光照数组、视野数组），每回合统一推进或重建，这样任何查询是 O(1) 数组下标，任何写入也都是 O(1)。问题是：世界尺度、Z 层数、以及“时间每回合前进”与“玩家只在局部观测”之间的错配，使全网格维护的代价与需要的信息量不成比例。

## Proposal

1. **逐格温度网格**：`std::vector<temperature> tile_temp[MAPSIZE_X*MAPSIZE_Y*OVERMAP_LAYERS]`，每回合按天气、昼夜、季节、火源、时间推进所有格，物体与角色直接读数组。
2. **每回合全量重建环境缓存**：每回合对 21 层全部 121 个 submap 重建 `transparency_cache/sight_cache`，对每层整张 132×132 重投 `cast_zlight` 与 `generate_lightmap`，`update_visibility_cache` 对每层填满 `visibility_cache`，不再维护 `*_dirty` 位图与 `*_revision`。

## Why rejected（依据源码事实）

- **温度不是逐格状态而是平滑函数**：`weather_gen` 的温度是 `location.x/y`（2000 tile 尺度）、日期时间（4D simplex 噪声）与世界种子的纯函数（`src/weather_gen.cpp:125-155`），`weather_manager::update_weather` 只在天气到期时重算一次标量 `temperature`（`src/weather.cpp:1050-1093`），位置温度 `get_temperature` 按需加 `get_heat_radiation`（半径 6 扫描 113 格）、`get_convection_temperature`、submap 的 `temperature_mod` 与天气修正，并放进单回合缓存 `temperature_cache`，每回合开头 `clear()`（`src/weather.cpp:1205-1232`、`src/do_turn.cpp:563`）。若改为逐格数组，每回合要对 36 万格写一遍温度，仅仅为了少数被查询的点；且天气/季节变化的时刻还要全图刷新，和“只在查询点算”相比是把 O(查询数) 变成 O(气泡体积)。
- **光/视野的全量重建成本被源码量化并已被优化掉**：`build_map_cache` 只有在玩家/相机/镜子输入变化时才清空重投 FOV，且只对 `vision_levels_list`（玩家层 + 被 cast 到达的下层）生成光图，其余层用 `set_sunlight_only` 填太阳光（`src/map_cache.cpp:232-270, 362-376`、`src/map_visibility.cpp:535-546`）。`generate_lightmap` 注释给出“未缓冲 92,160 条射线 vs 12×12 缓冲 7,680 条”的量化，以及 `lightmap_dirty`/`same_tint`/`sun_revision` 的快速返回（`src/lightmap.cpp:595-630, 862-866`）。每回合对 21 层整张重投等于主动放弃这些收益，并且还要对 `outside/floor/vehicle` 21 层逐格重建（`src/map_cache.cpp:176-199`）。
- **“每回合全图重建”也没有消除缓存**：`seen_cache` 的 `cast_zlight` 本身每次就是整层清空重投（`src/lightmap.cpp:1413-1432`），说明作者已经把“视野是真重建”和“场景输入是真缓存”区分开；真正能省的是输入没变时的不重建，这只能靠脏位图/generation/输入快照实现。

## Alternatives considered

1. **保留逐格温度网格但只做增量更新（稀疏火源/温差驱动）**：最强论据是查询仍是 O(1)，且对“同一格被多次查询”（大量燃烧物品、体温、腐烂）省掉半径 6 的重复扫描。否定的现实原因是 CDDA 的查询密度远低于气泡格数（`get_heat_radiation` 只在有查询时扫描 113 格，且单回合结果会被 `temperature_cache` 复用），而时间/天气/季节每变一次就要求全图写入或版本化全图失效；预先写满 36 万格只为少数查询不值得。
2. **每回合全量重建但把重建放到后台线程/分帧**：论据是逻辑最简单、没有脏位漏标风险，且现代多核可摊销成本。否定原因是 CDDA 明确采用单线程确定性模拟（见主报告 §8.1），后台重建会与主线程读写 21 层的共享 `level_cache` 产生数据竞争与结果不确定性，并破坏“同一存档逐回合可复现”的前提。

## 若重访需要满足的前提

- 若自研世界是真正的小网格（如单层 128×128 且无活动窗口概念），逐格温度数组的简单性可能胜过纯函数查询，只要温度更新能写成“整体线性推进 + 局部火源修正”的稀疏更新。
- 若要全量重建但仍希望可接受，需要把光照 FOV 移到 GPU 或分帧摊销，且无需精确的确定性存档——这与 CDDA 的单线程确定性存档目标冲突。
