
## 7. 架构范式与解耦机制

### 7.1 范式构成：非 ECS 的混合 OOP + 数据驱动

- **不是 ECS**：没有统一的组件数组/系统遍历；不同实体用不同继承层级（`Creature`/`Character`/`monster`）、不同容器（submap 的 SoA、mapbuffer 的 map、overmap 的 vector/set）与不同的更新时间。`[归纳]` 可称为“**面向对象实体 + 全局单例服务 + 原型数据工厂 + 少量行为树/多态策略**”。
- **数据驱动比例高**：物品/配方/地图生成/怪物/任务/进化/对话/事件条件（EOC）/载具部件/身体部位/动作元数据都来自 JSON；代码提供机制与解析器，数据决定内容与数值。粗略看，`data/json` 的 ITEM 10,476、mapgen 7,193、recipe 5,607、MONSTER 1,250 表明绝大部分内容作者无需改 C++。
- **多态解耦点**：长动作用 `activity_actor` 子类 + 序列化注册表；怪物/NPC 行为用行为树节点 + oracle 函数表；制作/建筑等处理器用 tag/工厂；地图生成用 JSON 驱动的 mapgen 与 `mapgen_function`；效果用 `effect_type` 与 EOC。它们是 CDDA 在巨型单体中保持可扩展的主要插件点。
- **紧耦合点**：`game` 全局对象、`get_map()`、`MAPBUFFER`、`overmap_buffer` 全局单例；`do_turn` 的顺序依赖；`player_activity` 遗留字段；`monster::plan/move` 与行为树的混合；物品/载具/角色之间通过裸指针与 safe_reference 混杂。这些是单体架构的明显代价。

### 7.2 如何避免“系统爆炸”

1. **数据继承与覆盖**：`copy-from`、`abstract`、`extend`、`delete`、`relative`、`proportional`（`src/generic_factory.h:245-286`、`:948-1019`）让基础原型（如某类衣服、某类怪物、某个地图模板）可被大量派生对象复用与微调，避免每个对象完整重复。`vpart_info::handle_inheritance` 还为载具部件提供自定义继承（`src/veh_type.h:283-284`）。
2. **统一工厂契约**：所有数据表复用 `generic_factory` 的加载/缓存/延迟/校验，无需每类型重复实现（`src/generic_factory.h:139-584`）；但这不减少类型本身的 C++ `load()` 字段数量。
3. **动态事件/效果**：EOC（effect_on_condition）与对话系统把部分规则放进 JSON 而非 C++（`data/json` 中 EOC 约 1,130 个），配合 `activity_type` 的 JSON 元数据、`vpart_info` 的可选块（engine/wheel/workbench 等）。
4. **子系统边界**：`map`/`overmapbuffer`/`creature_tracker`/`sounds`/`scent_map` 以“服务对象 + 数据容器”分离；`level_cache` 把地图缓存集中；`mapbuffer` 把磁盘持久化从 `map` 剥离；`item_location` 把物品引用与位置解耦。

### 7.3 插件/扩展点与钩子

| 扩展目标 | 扩展方式 | 关键锚点 |
|---|---|---|
| 新物品/怪物/配方/地形/载具部件 | JSON 定义 + `copy-from` + 工厂 `load` | `src/generic_factory.h:245-286`、`src/init.cpp:151` |
| 新长动作 | 继承 `activity_actor` + 注册 `deserialize_functions` + JSON `activity_type` | `src/activity_actor.h:18-162`、`src/activity_actor.cpp:15905` |
| 新主动/被动效果 | EOC JSON、effect_on_condition、字段/效果 JSON | `data/json`、`doc` |
| 新 AI 目标/谓词 | 行为树 JSON 节点 + `behavior_oracle` 注册 C++ 函数 | `src/behavior_oracle.cpp:40-89` |
| 新地图生成 | mapgen JSON + palettes + post-process；必要时 C++ `mapgen_function` | `data/json/mapgen`（918 文件）、`src/mapgen.cpp` |
| 新存档兼容 | `MIGRATION` / `vpart_migration` / 版本分支 | `src/item_factory.cpp:4630-4835`、`src/savegame_json.cpp` |
| 新模组 | `data/mods/<id>/modinfo.json` + 数据；`mod_interactions` 供后置覆盖 | `src/game_io.cpp:507-545`、`src/mod_manager.cpp:183-263` |

## 8. 性能优化、并发与 GPU

### 8.1 单线程模拟与有限的并发

源码检索显示模拟主体是**单线程**：`std::thread` 主要出现在音频播放（`src/sounds.cpp:1440` 附近）与 SDL/平台层；`std::atomic` 主要用于 flexbuffer JSON 统计/第三方与 SDL；没有线程池、并行 ECS 系统或任务窃取调度，也没有 GPU 计算路径。`src/cata_allocator.cpp` 在非 sanitizer 构建下使用 snmalloc 并接入 `SDL_SetMemoryFunctions`（`[自述]` 见源码注释/README）以减少分配开销。这种选择让确定性、存档与共享状态简单，但放弃了多核扩展。

### 8.2 已被源码证实的优化手段

1. **空间切片与懒加载**：现实气泡固定 11×11 submap ×21 层（`src/map_scale_constants.h:11-51`）；`map::shift` 只搬边缘并加载新边缘（`src/map.cpp:915-1042`）；`map::loadn` 按 2×2 检查完整性并只生成缺失 OMT（`:1133-1247`）；`MAPBUFFER` 懒反序列化（`src/mapbuffer.cpp:114-138`）；uniform submap 不落盘（`src/submap.h:293-295`）。
2. **缓存与脏标记**：`level_cache` 集中所有光照/FOV/可见性缓存，带 generation 与脏位图（`src/level_cache.h:135-165`）；`build_map_cache` 仅对输入或光源集合变化的层重建（`src/map_cache.cpp:209`）；`update_visibility_cache` 比较 generation（`:82`）；`seen_cache`、`skew_vision_cache`（100,000 项 LRU，`src/map_visibility.cpp:213-330`）；空闲缓存池（`src/map_cache.cpp:55-67`）。
3. **光照分块缓冲**：12×12 块缓冲把 92,160 条射线降到 7,680 条（`src/lightmap.cpp:864-865`）；3×3 模糊代替逐格复杂扩散；`fastexp` 近似。
4. **活动物品时间片**：按 `processing_speed` 分桶并每回合只取 `size()/speed` 条轮转（`src/active_item_cache.h:83-90`、`src/active_item_cache.cpp:115-142`）；`map::process_items` 仅处理 `submaps_with_active_items`（`src/map_items.cpp:1102-1270`）。
5. **宏观摘要与代理**：`map_data_summary` 24×24 可通行位图 + 写时复制（`src/overmap_map_data_cache.h:32-49`）；horde 四桶索引（`src/horde_map.h:39-51`）与轻量代理（`src/horde_entity.h:18-45`）；`mongroup` 群体代替逐怪物。
6. **声音聚类与气味停更**：`cluster_sounds` 限制种子数并聚合（`src/sounds.cpp:377-460`）；`scent_map::update` 在 1000 回合无变化后停更（`src/scent_map.cpp:169-260`）；气味场为 2D 且 Z 半径 1（`src/scent_map.h:21`）。
7. **寻路快速路径与节流**：`straight_route` 直线检查（`src/pathfinding.cpp:252`）；A* 包围盒外扩 16 与启发式（`:503-740`）；怪物可达性查询限频（`src/monmove.cpp:558` 起）。
8. **数据解析缓存**：flexbuffer `.fb` 缓存按 mtime 复用（`src/flexbuffer_cache.h`）与 `json_loader.cpp` 的多路径缓存；`src/mapbuffer.cpp` 注释提到保存时的文件存在检查曾占约 70% 成本（具体措辞见源码注释）。`cata_timer` 包裹 `do_turn` 多处阶段（`src/perf.h`、`do_turn.cpp` 中 33 处使用），用于定位热点。
9. **UI 局部重绘**：`ui_adaptor` 只重绘失效区域（`src/ui_manager.cpp:370-470`）；`cata_tiles::draw` 只绘制可见范围与 Z 层（`src/cata_tiles.cpp:591-700`）。

### 8.3 已知性能瓶颈与源码中的 TODO

- `horde_entity` 注释承认内存压力与键体积待优化（`src/horde_entity.h:16-17,29-30,43`）；`horde_map.h:29-33` TODO 减少键大小。
- `overmap::move_hordes` 无节流、移动成本粗略、实体可能卡住（`src/overmap.cpp:1560-1601` TODO）。
- `pathfinding.cpp` 包围盒 `pad=16` 注释直言“应该大得多——太小会让寻路变笨”，说明寻路正确性/完整性受性能妥协。
- `map::shift` 内对重建车辆缓存的注释质问“building the cache is not free, why are we doing this?”，反映缓存刷新成本；`mapbuffer.h:82-84` 警告删除在用 submap 会崩溃。
- `character_body.cpp` 体温保留 `/5` 与 `bugged_windchill` 兼容；`weather_gen.cpp` 临时覆盖全局 `weather_precise` 的 hack；`scent_map` 无风与停更近似；`monster_goals` 只有 3 个目标；`player_activity.h:54-88` 旧字段/构造；`activity_handlers.cpp` 旧处理器；`mapfield`/`mapgen` 多处 TODO。
- `[推断]` 最大热点可能是：每回合 `build_map_cache`（光照/FOV）、大量怪物 `plan/move` 与 A*、活动物品处理、overmap horde 批处理、以及存档时 submap/overmap 序列化。`cata_timer` 与性能注释集中在这几处，未运行 profiler 无法给出实测定量。

### 8.4 并发、SIMD 与 GPU 结论

无 SIMD/GPU 计算证据；并发仅限音频/平台。世界模拟选择单线程带来的确定性便于存档、调试与行为可预测；代价是性能只能靠算法、缓存与 LOD。CDDA 的世界尺度（小气泡 + 宏观聚合）使单线程仍可运行，但若自研 WorldBox-like 追求大世界/多单位并行，需要重新设计作业系统或确定性分区并行。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档范围与格式

`game::save`（`src/game_io.cpp:734` 起）统一编排：`save_factions_missions_npcs`（`:571`）、`save_dimension_data`（`:579`）、`save_maps`（`:586`，含 `this.save`、`overmap_buffer.save`、`MAPBUFFER.save`）、`save_player_data`（`:601`）与 uistate/world 保存列表。`game::serialize_json`（`src/savegame.cpp:96-160`）以 JSON 写出 `# version`、turn、debug_mode、calendar_start、dimension_prefix、map 位置、scent RLE、active monsters、player、EOC、全局变量、消息、unique NPC；`overmap::serialize`（`src/savegame.cpp:1271` 起）写出地形 RLE、map_data 可通行位图（占位符跳过）、region、怪物群、城市、河流等，`unserialize`（`:443-560` 起）按顺序读回并对无效 `oter_id` 用 `oter_omt_obsolete` 兜底；`mapbuffer::save_quad`（`src/mapbuffer.cpp:233`）保存 submap，支持 zzip 压缩。`zzip` 采用追加式 zstd 帧 + flexbuffer footer，支持字典与 `compact_to`（`src/zzip.h`、`src/mapbuffer.cpp` 引用），适合频繁追加保存。

### 9.2 版本迁移的三条路径

1. **存档头版本 + 读取分支**：`savegame_version=40`（`src/savegame.cpp:84`）；`savegame_json.cpp` 用 `savegame_loading_version` 的 `<=31`、`<=28`、`<36`、`<40`、`<=38` 分支读取旧结构（如 `:3251`、`:3375`、`:3552` 一带），写入永远是最新格式。
2. **数据 ID 迁移表**：物品 `item_factory.cpp:4630-4835` 的 `MIGRATION`、`migrate_id`、`migrate_item/apply_migration`（迁移 flags/charges/contents/variant/vars）；载具部件 `vpart_migration`（`src/veh_type.h:575-597`）支持旧 ID → 新 ID + 变体 + 补充工具；overmap 地形有 `migrate_oter_ids` 与 `oter_omt_obsolete`。`doc/OBSOLETION_AND_MIGRATION.md` 列出物品、载具部件、生化插件、特质、怪物、配方、地形、陷阱、字段、overmap 地形/特殊地点、对话变量、动作、弹药、法术、身体部位等迁移规范，迁移数据放在 `data/json/obsoletion_and_migration_0.I/0.J/0.K` 等目录。
3. **遗留加载器/旧结构桩**：`savegame_json.cpp` 的旧制作数据 `load_legacy_craft_data`、旧物品反序列化、旧效果/变量前缀修正、旧地形记忆等仅在版本闸门下运行。

### 9.3 数据驱动加载与校验链路

- **加载入口**：`game::load_world_modfiles`（`src/game_io.cpp:507-545`）去重 `active_mod_order`，要求 core 模组，加载所有模组主数据，再对已加载模组加载 `mod_interactions`，最后 `DynamicDataLoader::finalize_loaded_data`（`src/init.cpp:806`）。
- **目录顺序**：`find_file_if_bfs`（`src/filesystem.cpp:321-365`）广度优先、同层字典序；`doc/JSON_LOADING_ORDER.md` 明确根文件先于子目录，依赖深度编码进目录层级。
- **分派与延迟**：`load_object` 按 `"type"` 分派（`src/init.cpp:151`），`load_all_from_json` 兼容对象/数组（`:625`）；`load_deferred` 反复重试延迟项并检测循环依赖（`:186`）。
- **finalize 与 check**：`finalize_loaded_data` 是按类型手工排序的 finalize 列表（`:806` 起）；`check_consistency` 在加载后统一检查（`:955` 起）；`generic_factory::finalize` 处理 deferred、清空 abstracts 并调用对象 finalize（`src/generic_factory.h:418-429`）。
- **严格字段审计**：`flexbuffer_json.cpp:249-285` 的 `report_unvisited` 用访问位图报告未读成员（`//`、`//~` 注释豁免），使拼写错误的字段直接暴露。
- **模组管理**：`mod_manager.cpp:183-263` 加载模组目录与用户目录、构建依赖树、检查重复 ID/非法 `#`/依赖/冲突/core/obsolete/路径；`game::check_mod_data`（`src/game_io.cpp:129-216`）逐模组加载、finalize、校验，供测试/CI 使用。
- **测试与工具**：`tests/` 278 个 `.cpp`（Catch2）、`doc/c++/TESTING.md`；`tools/json_tools`（keys.py/values.py/lister.py）、`tools/dialogue_validator.py`、`tools/format`、`src/chkjson`、`tools/clang-tidy-plugin`；`doc/JSON_STYLE.md`、`JSON_TOOLS.md`、`JSON_INHERITANCE.md`、`MOD_COMPATIBILITY.md`。`data/json/LOADING_ORDER.md` 说明加载顺序原则。

### 9.4 确定性、快照与回放

- 单线程、全局 RNG、存档保存实体与地图状态，意味着读档后行为大体可复现，但本次阅读没有发现完整 RNG 状态序列化或输入回放记录；`[推断]` 读档后若继续随机事件，结果未必与读档前一致（除非 RNG 种子与消耗顺序也保存）。“快照”就是存档本身，没有独立的事件溯源/回放系统。用于调试的 `debug_mode` 与 `rng_set_engine_seed`（`src/main.cpp:900`）在存档/启动中体现。
- 随机性管理：全局 RNG 在单线程模拟中广泛使用；噪声生成以全局坐标 + seed 保证跨 overmap 连续性（`src/overmap_noise.cpp:10-46`）；`[推断]` WorldBox 式多线程模拟若要确定性，需每区块/每实体 RNG 分类账。

## 10. 表现层与交互/网络

### 10.1 渲染与模拟的解耦

- **UI 重绘**：`ui_adaptor`（`src/ui_manager.h:28-75` 文档；实现 `src/ui_manager.cpp:370-470+`）管理窗口栈与失效区域，`redraw` 标脏、`redraw_invalidated` 只重绘栈中失效区域，处理 ImGui 帧、延迟 resize 与异常安全中止。`do_turn` 在输入前调用 `ui_manager::redraw()`（`src/do_turn.cpp:676-680`），进度弹窗也局部重绘。
- **瓦片渲染**：`cata_tiles::draw`（`src/cata_tiles.cpp:591-700+`）清屏、裁剪、计算以玩家为中心的 121×121 最大可见范围与 Z 范围，准备地图记忆，分层绘制地形/家具/物品/生物；数据（tileset）驱动图形映射。`map_memory` 与 `seen_cache` 解耦，远处用记忆。
- **模拟→渲染接口**：渲染读取 `level_cache`（lightmap/seen/visibility）、`map`/`submap`、`Creature` 可见性与 `ui_adaptor` 状态；模拟不依赖具体渲染后端（ASCII/ncurses/SDL tiles 共存）。渲染不在 `do_turn` 主循环中持续跑，而是事件/输入驱动重绘。

### 10.2 输入与交互

`handle_action`（`src/handle_action.cpp:3183` 起）按输入上下文处理动作：自动移动、打开菜单、查看动作、鼠标目标与动作分派。玩家输入发生在 `do_turn` 的输入循环中（`src/do_turn.cpp:657-708`），`handle_action` 可阻塞等待按键/选择，期间活动循环与 UI 进度更新交织。这种“输入驱动回合”让 UI 与模拟在单线程里交错，但也意味着长时间输入/菜单会暂停模拟推进，且输入逻辑与模拟通过 `game`/`avatar` 全局状态强耦合。

### 10.3 音频、平台与网络

- **音频**：`sounds.cpp` 既做游戏内声音传播逻辑（§3.6），也通过 SDL3 音频异步播放（`src/sounds.cpp:1440` 附近有 `std::thread`）；音频线程与模拟单线程通过消息/数据交互。
- **网络/多人**：未发现网络联机、预测回滚或服务器同步；README 与文档定位为单人游戏（可能有多人 Mod，但不在核心仓库架构中）。`[推断]` 无网络层。
- **调试/工具**：`cata_timer`（`src/perf.h`）、`debugmsg`/`dbg` 日志、`debug_mode` 存档标记、`chkjson` 与 clang-tidy 插件、测试套件构成主要调试手段；`ui_manager` 和 `cata_tiles` 提供游戏内调试菜单（本次未精读）。
