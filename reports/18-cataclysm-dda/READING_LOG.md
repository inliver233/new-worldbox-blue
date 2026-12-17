# 18-cataclysm-dda 逐文件精读台账（READING_LOG）

> 说明：路径均相对 `repos/18-cataclysm-dda/`；“阅读方式”中“全文”表示使用 Read 工具从首行读到末行；“分段”表示使用 Read/`sed` 分多次覆盖核心区段；“检索”表示用 `rg` 定位关键符号后核对上下文。行数来自 `wc -l`。共登记 81 行台账（覆盖 83 个文件，其中两行为双文件合并），其中 27 个全文精读、54 行分段/检索精读。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3 条) | 关键锚点 |
|---|---:|---|---|---|---|
| `src/map_scale_constants.h` | 53 | 全文 | 空间尺度/常量 | `MAPSIZE=11`、`SEEX=12`、`MAX_VIEW_DISTANCE=60`、`OMAPX=180`、`OVERMAP_LAYERS=21` 固化现实气泡与宏观尺度 | `src/map_scale_constants.h:11-51` |
| `src/do_turn.cpp` | 885 | 全文 | 主循环/回合调度 | `game::do_turn` 的固定顺序：天气缓存→任务→mongroup/horde→身体→天气/光照→活动→输入→声音/气味→缓存→怪物→玩家生理；NPC 与怪物按 moves 循环并有防死循环保护 | `src/do_turn.cpp:537`、`:278`、`:332`、`:537-885` |
| `src/submap.h` | 449 | 全文 | 地图数据块 | 12×12 `maptile_soa`；`ensure_nonuniform` 懒分配；uniform 块不落盘；`active_item_cache`、车辆、部分建造、`last_touched` | `src/submap.h:62-72`、`:83-92`、`:293-295`、`:308` |
| `src/mapbuffer.h` | 97 | 全文 | 地图磁盘缓冲 | `std::map<tripoint_abs_sm, unique_ptr<submap>> submaps` 全局缓存；删除在用 submap 会崩溃的警告；`lookup_submap`/`save_quad` 接口 | `src/mapbuffer.h:92`、`:82-84` |
| `src/level_cache.h` | 198 | 全文 | 逐 Z 缓存 | 大量缓存成员可平凡拷贝；脏标记与 `sight_revision/geometry_revision/field_revision/lightmap_generation/visibility_generation` generation 体系 | `src/level_cache.h:30-105`、`:135-165` |
| `src/horde_entity.h` | 47 | 全文 | 宏观怪物代理 | `horde_entity` 只存目的地、追踪强度、移动力、类型 ID 与可选完整 monster；注释承认内存压力与键体积 TODO | `src/horde_entity.h:18-45` |
| `src/horde_map.h` | 154 | 全文 | 宏观怪物索引 | 四桶（active/idle/dormant/immobile）嵌套 `unordered_map<tripoint_om_sm, unordered_map<tripoint_abs_ms, horde_entity>>`，支持过滤迭代 | `src/horde_map.h:39-51` |
| `src/active_item_cache.h` | 102 | 全文 | 活动物品调度 | 按 `processing_speed` 分桶的 `unordered_map<int, list<item_reference>>`；`get_for_processing` 每回合按 `size()/speed` 轮转取前若干 | `src/active_item_cache.h:53-100` |
| `src/weather.h` | 260 | 全文 | 天气/体温常量 | 体温阈值 28/31/34/37/40/43/46℃；湿润与辐照阈值；天气类型与天气发生器接口 | `src/weather.h:32-47` |
| `src/weather_gen.h` | 87 | 全文 | 天气生成接口 | `weather_generator` 参数（温度基线、湿度、风速等）与按时间/季节/时刻生成接口 | `src/weather_gen.h:20-87` |
| `src/overmap_map_data_cache.h` | 51 | 全文 | OMT 可通行摘要 | `map_data_summary` 含 24×24 可通行位图、placeholder 标志与 `was_loaded`；写时复制 | `src/overmap_map_data_cache.h:32-49` |
| `src/overmap_noise.h` | 94 | 全文 | 世界生成噪声 | 森林/洪泛/湖泊/海洋噪声函数声明与种子参数 | `src/overmap_noise.h:20-94` |
| `src/overmap_noise.cpp` | 48 | 全文 | 世界生成噪声 | 多倍频 3D 噪声公式；取平方/立方组合并钳制，使用全局坐标+seed 保证跨 overmap 连续 | `src/overmap_noise.cpp:10-46` |
| `src/behavior.h` | 111 | 全文 | 行为树 | `status_t`、`node_t`（子节点/策略/条件/评分/目标）、树 tick 找最高优先运行中目标 | `src/behavior.h:24-98` |
| `src/behavior_strategy.cpp` | 85 | 全文 | 行为树策略 | sequential/fallback/sequential_until_done/utility 四种策略实现 | `src/behavior_strategy.cpp:26-85` |
| `src/behavior_oracle.h` | 34 | 全文 | 谓词/评分接口 | oracle 以字符串名注册谓词与评分函数 | `src/behavior_oracle.h:12-34` |
| `src/activity_actor.h` | 162 | 全文 | 长动作框架 | `activity_actor` 纯虚接口（start/do_turn/finish/canceled/clone/serialize/deserialize）；动态类型注册表类型别名 | `src/activity_actor.h:18-162` |
| `src/activity_type.h` | 122 | 全文 | 动作元数据 | JSON 定义的 `activity_type`：based_on(TIME/SPEED/NEITHER)、可中断、多动作、消耗、EOC | `src/activity_type.h:20-122` |
| `src/player_activity.h` | 200 | 全文 | 动作状态壳 | 通用字段 + `clone_ptr<activity_actor>`；大量 deprecated 固定字段与遗留构造 TODO | `src/player_activity.h:33-88` |
| `src/item_location.h` | 262 | 全文 | 物品句柄 | 可序列化轻量句柄，type 枚举（character/map/vehicle/container/crafting_inventory）、`shared_ptr<impl>`、失效率语义 | `src/item_location.h:48-237` |
| `src/creature_tracker.h` | 231 | 全文 | 生物索引 | 按位置/名称索引怪物与 NPC；按区域与阵营的可达性缓存及脏标记 | `src/creature_tracker.h:40-230` |
| `src/scent_map.h` | 94 | 全文 | 气味场 | 11×11 submap 网格的整数气味数组；`SCENT_MAP_Z_REACH=1`，气味类型与衰减规则 | `src/scent_map.h:21-94` |
| `src/map_memory.h` | 196 | 全文 | 地图记忆 | 按内存 ID 记录已见 tile 地形，供渲染使用；与实时 FOV 解耦 | `src/map_memory.h:30-196` |
| `src/flexbuffer_cache.h` | 76 | 全文 | JSON 解析缓存 | 按文件 mtime 缓存 `.fb` flexbuffer，避免重复解析 JSON | `src/flexbuffer_cache.h:20-76` |
| `src/generic_factory.h` | 2277 | 全文 | 数据工厂 | `vector list + unordered_map id→int + abstracts`；string_id 缓存与 version；copy-from 延迟队列；extend/delete/relative/proportional traits；finalize/check 契约 | `src/generic_factory.h:139-584`、`:948-1019` |
| `src/veh_type.h` | 599 | 599 | 全文 | 载具类型数据 | `vpart_info` 字段（位标志、安装/拆除/修理需求、slot、power/epower、variant、control 要求）；`vehicle_prototype` 与 `vpart_migration` | `src/veh_type.h:60-127`、`:275-503`、`:523-597` |
| `src/bodypart.h` | 620 | 全文 | 身体部位模型 | 12 个 legacy `body_part`；`body_part_type` 的伤口/命中效果/物品质量/温度/附魔数据；运行时 `bodypart` 的 hp/wetness/temp/frostbite/wounds | `src/bodypart.h:54-97`、`:149-186`、`:449-487` |
| `src/mapbuffer.cpp` | 452 | 分段 | 地图持久化 | quad 文件命名/保存/读取；`lookup_submap` 懒加载；uniform 块跳过；zzip 压缩 | `src/mapbuffer.cpp:44`、`:114-138`、`:233`、`:365` |
| `src/map.cpp` | 1928 | 分段 | 地图切片 | `shift` 只搬边缘；`loadn` 生成 2×2×21 并挂接 submap；`actualize` 离线补算活动物品/字段/生长/腐烂 | `src/map.cpp:915-1042`、`:1133-1247`、`:1253` |
| `src/map_cache.cpp` | 405 | 分段 | 地图缓存 | `build_map_cache`、`update_visibility_cache` generation 比对、自由缓存池、动态光源按层标脏 | `src/map_cache.cpp:55-67`、`:82`、`:201`、`:209` |
| `src/map_visibility.cpp` | 729 | 分段 | 视野/可见性 | `map::sees` 的 100000 项 LRU 缓存与 Bresenham/3D 斜率检查 | `src/map_visibility.cpp:213-330` |
| `src/lightmap.h` | 132 | 分段 | 光照常量 | `LIGHT_TRANSPARENCY_OPEN_AIR=2.3/60`、`LIGHT_RANGE` 公式、亮度级别与颜色结构 | `src/lightmap.h:45-56` |
| `src/lightmap.cpp` | 1932 | 分段 | 光照算法 | 射线累计透明度与 `luminance/(exp(t*d)*d)` 衰减；12×12 块缓冲减少射线；跨 21 Z 阴影投射；3×3 模糊 | `src/lightmap.cpp:581`、`:864-865`、`:1391`、`:1843-1932` |
| `src/overmap.cpp` | 3954 | 分段 | 宏观地图 | `generate` 全流程；`move_hordes` 物化/搬运；`signal_hordes` 兴趣公式；`place_mongroups`；压缩序列化 | `src/overmap.cpp:925-1052`、`:1559`、`:1748`、`:3444`、`:3747-3795` |
| `src/overmapbuffer.cpp` | 2414 | 分段 | overmap 缓存 | `get` 缓存+生成+populate；`process_mongroups`/`move_hordes` 调度；`spawn_monster` 物化整 submap chunk 与 `despawn_monster` | `src/overmapbuffer.cpp:101-124`、`:703`、`:713`、`:2133`、`:2197` |
| `src/savegame.cpp` | 2163 | 分段 | 存档主流程 | `savegame_version=40`；`serialize_json` 字段顺序；`unserialize` 版本检查；overmap 序列化/反序列化与地图数据位图 | `src/savegame.cpp:84`、`:96`、`:220`、`:443`、`:1271` |
| `src/savegame_json.cpp` | 5658 | 分段 | 存档字段与迁移 | 按 `savegame_loading_version` 分支读旧字段；旧制作数据/物品/效果/变量前缀迁移 | `src/savegame_json.cpp:3251`、`:3375`、`:3552` |
| `src/game_io.cpp` | 981 | 分段 | 游戏 IO | `load_world_modfiles` 两阶段加载；`save` 编排；`check_mod_data` 单模组校验 | `src/game_io.cpp:129`、`:507-545`、`:571-601`、`:734` |
| `src/init.cpp` | 1060 | 分段 | 动态数据加载 | `load_object` 按 type 分派；`load_deferred` 重试与循环检测；BFS `load_data_from_path`；`finalize_loaded_data` 手工顺序；`check_consistency` | `src/init.cpp:151`、`:186`、`:523`、`:625`、`:806`、`:955` |
| `src/filesystem.cpp` | 626 | 分段 | 文件遍历 | `find_file_if_bfs` 广度优先 + 同层字典序，构成 JSON 加载深度约定 | `src/filesystem.cpp:321-365` |
| `src/flexbuffer_json.cpp` | 351 | 分段 | JSON 访问审计 | `report_unvisited` 以位图报告未读取字段，注释豁免 | `src/flexbuffer_json.cpp:249-285` |
| `src/mod_manager.cpp` | 562 | 分段 | 模组管理 | 依赖树、重复/非法字符/依赖/冲突/core/obsolete 检查 | `src/mod_manager.cpp:183-263` |
| `src/character_body.cpp` | 1588 | 分段 | 生理/体温 | 湿润平均/蒸发、body 周期更新（5min/30min/12h/1min）、环境温和 19℃/睡眠 31℃、饥饿/睡眠/日光/BMI/风速修正与 `1-exp(-0.002)` 收敛、冻伤 | `src/character_body.cpp:126-217`、`:236-390`、`:418-808`、`:812` |
| `src/character_health.cpp` | 3565 | 分段 | 需求/疾病/健康 | 5min 需求更新、代谢率、极端状态检查、疾病几率 `2^(lifestyle/50)+2+env_resist^0.3`、每日/7日均值健康 | `src/character_health.cpp:1262-1290`、`:1422-1555`、`:1638`、`:1849-1907` |
| `src/character.cpp` | 8596 | 分段 | 角色主类 | `process_turn`、`process_activity`、物品/能力/受伤等主干；活动循环入口 | `src/character.cpp:2221`、`:5435-5438` |
| `src/creature.cpp` | 3947 | 分段 | 生物基类 | `process_turn` 加移动力；`sees` 隐身/红外/心灵/相邻/视线判定 | `src/creature.cpp:496-505`、`:605-780` |
| `src/monmove.cpp` | 2964 | 分段 | 怪物 AI/移动 | `plan` 选目标与可达性节流；`move` 行为树→特殊技能→寻路/气味；`scent_move` 邻域比较 | `src/monmove.cpp:558`、`:976-1260`、`:1658-1750` |
| `src/monster.cpp` | 4517 | 分段 | 怪物实体 | `monster::process_turn` 发射物/冷却/抓取/电场；`special_available` 等 | `src/monster.cpp:3044-3160` |
| `src/pathfinding.h` | 213 | 分段 | 寻路接口 | 32 位 PathfindingFlags 枚举/位集；pathfinding_settings；target 结构；`route_with_grab` | `src/pathfinding.h:22`、`:57`、`:143`、`:198-213` |
| `src/pathfinding.cpp` | 1246 | 分段 | A* 寻路 | `straight_route` 快速路径；A* 包围盒 pad=16、8 邻域、对角+1、额外代价与 z 层跳转；拖车专用 `route_with_grab` | `src/pathfinding.cpp:252`、`:503-740`、`:933` |
| `src/mongroup.h` | 282 | 分段 | 怪物群/进化 | `MonsterGroupEntry`（频率、成本、pack、时段/节日）、`MonsterGroup`（replace/new/time 进化）、`mongroup`（population/target/interest/behaviour） | `src/mongroup.h:60-200` |
| `src/mongroup.cpp` | 628 | 分段 | 刷怪权重 | `GetResultFromGroup` 加权抽取、时间/季节/事件筛选、pack 与子组递归、数量扣减、默认怪兜底 | `src/mongroup.cpp:196-277` |
| `src/item.h` | 3870 | 分段 | 物品模型 | `const itype* type`、`item_contents`、故障、`cata::heap` 热字段、`craft_data_`、能量/温度/腐烂/种子/mission_id | `src/item.h:3571-3753` |
| `src/item.cpp` | 5644 | 分段 | 物品行为 | `processing_speed()`：尸体/食物 600 回合，激活/发光/湿润等 1 回合，其余不处理 | `src/item.cpp:4225-4241` |
| `src/item_factory.cpp` | 5434 | 分段 | 物品数据与迁移 | 读取 `MIGRATION`，`migrate_id` 映射与 `migrate_item/apply_migration` | `src/item_factory.cpp:4630-4835` |
| `src/requirements.h` | 527 | 分段 | 制作需求 | `requirement_data` 用三层 `vector<vector<...>>` 表达 OR 选择；component/tool/quality 需求与库存可用性状态 | `src/requirements.h:69`、`:223-231` |
| `src/recipe.h` | 566 | 分段 | 配方/步骤 | `recipe_step` 字段、`batch_savings` 变体（线性/logistic）、`batch_time` 接口、配方类字段 | `src/recipe.h:117-182`、`:414`、`:531` |
| `src/recipe.cpp` | 2317 | 分段 | 制作公式 | `batch_savings::apply` 两公式；`batch_time` 熟练度/工具速度/助手/批量折扣 | `src/recipe.cpp:166-255` |
| `src/construction.h` | 135 | 分段 | 建造模型 | `partial_con`（counter+组件+construction_id）；`construction`（前后地形/技能/需求/time/回调） | `src/construction.h:32-95` |
| `src/construction.cpp` | 2830 | 分段 | 建造实现 | `adjusted_time` 按帮手/工具缩放（×0.4/0.75 等）；建造回调 | `src/construction.cpp:2553-2572` |
| `src/vehicle.h` | 2730 | 分段 | 载具实体 | `vehicle_part` 字段（mount/precalc/hp/flags/base/tools/colony 物品/crew）；vehicle 的 parts/engines/wheelcache/mass_cache/velocity/face/move | `src/vehicle.h:262`、`:2377-2607` |
| `src/vehicle.cpp` | 9271 | 分段 | 载具逻辑 | `install_part` 校验与装配；`gain_moves` 应用减速/油门/连接车辆/环境/自动炮塔；`refresh` 与活动物品缓存 | `src/vehicle.cpp:1682`、`:6726-6768`、`:6836`、`:6853` |
| `src/vehicle_move.cpp` | 2622 | 分段 | 载具物理 | 空气阻力 `c* mph^2`、滚阻×打滑系数 `1+24|sin(face-move)|`、加速度换算 vmiph/s；`thrust` 推力/刹车/冰面/倒车；碰撞与打滑 | `src/vehicle_move.cpp:90-160`、`:462-610` |
| `src/activity_actor.cpp` | 16074 | 分段 | 动作实现 | `craft_activity_actor::do_turn` 缓存与步骤切换；`vehicle_activity_actor::complete_vehicle` 结算；`deserialize_functions` 注册表 | `src/activity_actor.cpp:7043`、`:12270`、`:15905`、`:16061` |
| `src/activity_actor_definitions.h` | 4548 | 分段 | 动作子类 | 约 124 个 actor；`multi_zone_activity_actor`、`craft_activity_actor`、`vehicle_activity_actor` 接口 | `src/activity_actor_definitions.h:174`、`:2199`、`:3087` |
| `src/player_activity.cpp` | 545 | 分段 | 动作调度 | `do_turn` 公共处理与 actor 调用；打断/恢复判定 | `src/player_activity.cpp:206`、`:422` |
| `src/mission.h` | 467 | 分段 | 任务模型 | mission 字段：类型/状态/目标位置与物品/计数/截止时间/奖励/NPC/派系/后续 | `src/mission.h:264-330` |
| `src/mission.cpp` | 1028 | 分段 | 任务处理 | `process_all` 预计算物品目标与去重；`process` 超时失败与无发布者完成自动收束 | `src/mission.cpp:190-220`、`:856-868` |
| `src/sounds.cpp` | 2119 | 分段 | 声音传播 | `sounds::sound` 记录；`cluster_sounds` 聚类限制种子数并体积加权；`get_signal_for_hordes` 信号公式；`process_sounds` 通知怪物/陷阱 | `src/sounds.cpp:323-525` |
| `src/scent_map.cpp` | 321 | 分段 | 气味扩散 | 3×3 两次求和扩散、`diffusivity=100`（×1000 定点）、阻挡/衰减、1000 回合无变化停更 | `src/scent_map.cpp:169-260` |
| `src/weather_gen.cpp` | 410 | 分段 | 天气计算 | 温度/湿度/风速/气压噪声组合；`get_weather_conditions` 临时覆盖全局的 hack 注释 | `src/weather_gen.cpp:120-330` |
| `src/ui_manager.cpp` | 616 | 分段 | UI 失效重绘 | `ui_adaptor` 脏区域与栈式重绘、ImGui 帧、异常安全中止 | `src/ui_manager.cpp:370-470` |
| `src/cata_tiles.cpp` | 6079 | 分段 | 瓦片渲染 | `cata_tiles::draw` 可见范围、Z 范围、地图记忆与分层绘制 | `src/cata_tiles.cpp:591-700` |
| `src/handle_action.cpp` | 3420 | 分段 | 输入处理 | `handle_action` 输入上下文、自动移动、菜单/查看/鼠标目标与动作分派 | `src/handle_action.cpp:3183` |
| `src/json_loader.cpp` | 172 | 分段 | flexbuffer 缓存 | 多类路径的 flexbuffer 缓存加载 | `src/json_loader.cpp:30-140` |
| `src/map_items.cpp` | 1894 | 分段 | 地图物品处理 | 子地图活动物品遍历、`process_items_in_submap`、车辆物品处理与根窖/不腐特判 | `src/map_items.cpp:1102-1270` |
| `src/behavior_oracle.cpp` + `src/monster_oracle.cpp` | 90 + 125 | 分段 | 行为谓词实现 | NPC 谓词/评分表；怪物 5 个谓词实现 | `src/behavior_oracle.cpp:40-89`、`src/monster_oracle.cpp:1-125` |
| `src/item_pocket.h` + `src/item_contents.h` | 654 + 495 | 检索 | 容器/口袋 | 体积/重量/水密/气密/刚性限制与递归 best_pocket/can_contain | `src/item_pocket.h:20-200`、`src/item_contents.h:30-200` |
| `src/overmap.h` | 1143 | 检索 | 宏观地图结构 | `map_layer`（地形/可见度/探索/共享 map_data_summary）、`zg`、城市、河流、layer[21]、hordes、scents | `src/overmap.h:215-226`、`:623`、`:674`、`:731` |
| `src/overmapbuffer.h` | 757 | 检索 | overmap 管理器 | `get/get_existing/save`、信号、scent、mongroup 接口 | `src/overmapbuffer.h:40-300` |
| `src/main.cpp` | 957 | 检索 | 程序入口 | `main`、`run_game_loop`、`while(!g->do_turn()){}`、随机种子注入 | `src/main.cpp:872-953` |

## 未读文件与原因

- `src/third-party/`、`src/sdl/`、`src/wincurses` 等第三方/平台层未精读：非玩法核心，且体积大；只通过目录与构建文件确认其存在。
- `src/activity_actor.cpp`（16,074 行）、`src/game.cpp`（11,690 行）、`src/iuse.cpp`（9,099 行）、`src/npcmove.cpp`（8,369 行）仅按子系统检索与分段读取核心函数：单文件超长，本次聚焦主循环、活动框架、地图/存档/数据管线与 AI 骨架，未逐行通读所有动作与物品使用分支。
- 全部 918 个 mapgen JSON、3,380 个 `data/json` 文件、模组数据 JSON 未逐文件阅读：只做统计与抽样（`"type"` 计数、`monster_goals.json`、`npc_behavior.json`、`LOADING_ORDER.md` 等）。
- `tests/` 278 个测试文件未逐个阅读：只读取 `doc/c++/TESTING.md` 并确认测试规模与测试框架。
- 图形资源、翻译文件（`lang/`、`gfx/`）与构建脚本未精读：与模拟架构关系较弱。
- `src/overmapbuffer.cpp`、`src/overmap.cpp`、`src/savegame_json.cpp`、`src/vehicle.cpp`、`src/character.cpp` 等大文件的分段阅读覆盖核心函数，边角功能（如部分特殊地点生成、某些载具部件效果、全部旧版本迁移分支）未逐行核验，已在 REPORT §14 与 APPENDIX G 登记。
