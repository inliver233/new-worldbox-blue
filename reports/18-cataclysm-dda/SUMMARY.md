# 18-cataclysm-dda 精炼摘要

- 项目：Cataclysm: Dark Days Ahead（CDDA） | 来源：GitHub 开源项目 | commit：`45f787bc50ace164ddb579be5caafea398881d56`（2026-12-16） | 许可证：CC BY-SA 3.0（`LICENSE.txt:1`）
- 技术栈：C++（C++17/20 模板特性）+ CMake/Makefile + SDL3/ncurses + Catch2 + 自研 flexbuffer JSON/zzip | 规模：非 `.git` 文件约 10,548 个、约 175MB；核心 C++（不含 third-party）约 639,683 行；`data/json` 3,380 个、`data/mods` 3,355 个 JSON（共 6,783 个）
- 架构范式：非 ECS 的混合 OOP + 全局单例服务 + 多态动作/行为树 + 模板工厂数据驱动（JSON 定义几乎所有玩法数据）
- 一句话定位：现实气泡内逐格逐秒高保真模拟、overmap 宏观聚合与海量 JSON 内容驱动的末日生存沙盒 RPG。
- 成熟度：活跃（最近提交为调研前一日；`src/` 约 1,629 处 TODO/FIXME/HACK/deprecated；最大文件 `activity_actor.cpp` 16,074 行）

## 五大精华
1. **三层空间切片**：12×12 submap（`src/submap.h:62-72`）→ 11×11×21 层现实气泡 `map`（`src/map_scale_constants.h:11-51`、`src/map.cpp:915-1247`）→ 180×180 overmap（`src/overmap.h:215-226`）；MAPBUFFER 按 OMT quad 文件懒加载 submap（`src/mapbuffer.cpp:114-365`），uniform 块不落盘（`src/submap.h:293-295`）。这是全项目最值得抄的架构决策。
2. **双尺度实体代理**：离屏怪物用轻量 `horde_entity`（目的地/追踪强度/moves/类型/可选 monster_data，`src/horde_entity.h:18-45`）与四桶 `horde_map`（`src/horde_map.h:39-51`）；进入气泡才物化，离开即反物化（`src/overmap.cpp:1559-1658`、`src/overmapbuffer.cpp:2133-2235`）。
3. **数据工厂与严格校验**：`generic_factory<T>` 统一 `list + id→index + abstracts` 与 string_id 版本缓存（`src/generic_factory.h:139-584`）；`copy-from` 缺失时进 `deferred` 延迟重试（`:245-286`）；目录深度 BFS 定义加载顺序（`src/filesystem.cpp:321-365`）；未读字段报告（`src/flexbuffer_json.cpp:249-285`）与 `check_consistency`（`src/init.cpp:955`）。
4. **多态长动作**：`activity_actor` 接口 + `player_activity` 壳 + JSON `activity_type`（TIME/SPEED 计费）+ `deserialize_functions` 存档恢复（`src/activity_actor.h:18-162`、`src/activity_actor.cpp:15905`）；制作进度用 1e7 精度 `item_counter`，批量折扣有线性/logistic 公式（`src/recipe.cpp:166-255`）。
5. **缓存与时间片**：`level_cache` 集中光照/视野/可见性并带 generation（`src/level_cache.h:135-165`、`src/map_cache.cpp:82-209`）；光照 12×12 分块缓冲（92,160→7,680 条射线，`src/lightmap.cpp:864-865`）；活动物品按 `processing_speed` 分桶轮转（`src/active_item_cache.h:53-100`、`src/item.cpp:4225-4241`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **空间切片 + 活跃窗口 + 宏观摘要**：固定粒度 chunk/OMT + 窗口外摘要（如 24×24 可通行位图 `src/overmap_map_data_cache.h:32-49`），窗口滑动只加载新边缘（`src/map.cpp:915-1247`）。
- [Must] **统一数据工厂 + 继承延迟 + 启动校验**：`generic_factory` + `copy-from`/`abstract` + deferred + `check` + 未读字段审计（`src/generic_factory.h:139-584`、`src/flexbuffer_json.cpp:249-285`）。
- [Must] **时间片/分频调度与有界行动循环**：移动力货币（1 回合=100 moves，`src/calendar.h:165-290`）+ 按频率更新 + 防死循环 guard（`src/do_turn.cpp:278-428`）。
- [Must] **可序列化的长动作框架**：动作逻辑多态、进度持久化、类型注册表恢复（`src/activity_actor.h:18-162`、`src/player_activity.cpp:206`）。
- [Should] **版本化存档 + ID 迁移表**：`savegame_version=40` + 读取分支 + `MIGRATION`/`vpart_migration`（`src/savegame.cpp:84-160`、`src/item_factory.cpp:4674-4835`、`src/veh_type.h:575-597`）。

## 避坑与不要照抄 Top 3
- **不要往公共动作壳里塞字段**：`player_activity.h:54-73` 的 deprecated 通用字段与双轨处理器是明确历史债；第一天就用多态 actor。
- **不要常驻完整离屏对象**：`horde_entity` 有内存压力与键体积 TODO（`src/horde_entity.h:16-45`、`src/horde_map.h:29-33`），`overmap::move_hordes` 缺节流/卡住处理（`src/overmap.cpp:1560-1601`）；用代理 + 物化。
- **不要用全局可变状态做临时参数 / 照搬近似默认值**：`weather_gen.cpp:241-268` 临时覆盖 `weather_precise` 的 hack；`scent_map` 无风、2D 且 1000 回合停更（`src/scent_map.h:21`、`src/scent_map.cpp:169-260`）；寻路包围盒 `pad=16` 自嘲太小（`src/pathfinding.cpp:503-740`）。

## 独特亮点（其他项目没有的）
- **离屏世界真的在演化**：overmap 每日 `process_mongroups`（`src/overmapbuffer.cpp:703`）、每回合 `move_hordes`、声音信号公式 `ceil(vol/SEEX)` 钳制 8..180（`src/sounds.cpp:448-471`）驱动 horde 向玩家靠近，微观事件能反馈到宏观代理。
- **Mapgen 数据生态**：918 个 mapgen JSON、7,193 个 mapgen 条目与 10,476 个 ITEM 全部通过同一加载/继承/校验体系注入。
- **极高密度的生理/物品/载具模拟**：12 部位独立 hp/温度/湿润/伤口/冻伤，`update_bodytemp` 用 `1-exp(-0.002)` 指数收敛与 28/31/34/37/40/43/46℃ 档位（`src/character_body.cpp:418-808`、`src/weather.h:32-47`）；载具有空气阻力、滚阻、打滑因子与冰面制动（`src/vehicle_move.cpp:120-160,462-610`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 先定 **tile→chunk→region→world 四层与活跃窗口**，离屏用聚合代理/摘要，所有跨层经 `stream_in/out` 与 `catch_up` 两个闸门；不要一开始做全球逐格高保真。
- 数据层先建 **单工厂 + 继承 + 延迟 + 校验 + 未读字段报告**，否则内容增长后补不动；加载顺序用目录分层或显式依赖。
- 模拟核心以 **频率分层 + 时间轮/移动力 + 明确阶段管线** 组织；不要用 `do_turn` 式巨函数把 20 个系统硬编码在同一函数。
- 长动作/存档/迁移第一天就纳入设计：动作多态、进度序列化、文件头版本号、ID 迁移表、旧档金样测试。
- 性能上优先 **粗粒度缓存 generation + 分块传播场 + 活动实体时间轮**；若需实时/多线程，先把 RNG、时钟、世界状态从全局单例抽离，否则 CDDA 的单线程假设会成为移植障碍。

## 局限与未验证项
- 未运行/构建/profiler，性能热点排序为源码与注释推断；`npcmove.cpp`(8,369 行)、`game.cpp`(11,690 行)、`iuse.cpp`(9,099 行)、mapgen JSON 与全部模组数据未精读；行号基于单一快照；业务顺序“原因”与无网络/无 RNG 存档等标注为 `[推断]`。详见 `REPORT.md` §14 与 `APPENDIX.md` §G。

## 关键源码路径
- `src/main.cpp:872-900` — 入口与主循环
- `src/do_turn.cpp:537-885` — 一回合一秒的完整系统顺序
- `src/map_scale_constants.h:11-51` — 空间尺度常量
- `src/submap.h:62-92,293-308` — SoA、uniform、活动物品缓存
- `src/map.cpp:915-1247` — shift/loadn 气泡滑动
- `src/level_cache.h:135-165` 与 `src/map_cache.cpp:82-209` — 缓存 generation
- `src/lightmap.cpp:581-865,1843-1932` — 光照分块与衰减
- `src/overmap.cpp:925-1052,1559-1658,1748-1805,3444-3560` — 世界生成、horde、信号、刷怪
- `src/generic_factory.h:139-584` — 数据工厂
- `src/activity_actor.h:18-162` 与 `src/activity_actor.cpp:7043,12270,15905` — 长动作
- `src/monmove.cpp:558-1260` 与 `src/pathfinding.cpp:503-740` — AI/寻路
- `src/savegame.cpp:84-160,220,1271` — 存档与迁移

## 置信度与推荐精读指数
- 置信度：高（27 个核心文件全文 + 54 行分段/检索精读，282 个去重锚点全部通过存在性与行号范围校验；未运行实测） | 精读指数：★★★★★ | 原文报告：`reports/18-cataclysm-dda/REPORT.md`（约 17,061 中文字符；配套 `ESSENCE.md` 18 条、`APPENDIX.md`、`READING_LOG.md`、`notes/` 8 篇）
