# 18-cataclysm-dda 深度调研报告：Cataclysm: Dark Days Ahead

> 调研对象：`repos/18-cataclysm-dda`（commit `45f787bc50ace164ddb579be5caafea398881d56`，提交时间 `2026-12-16T20:34:42-06:00`）。全文简体中文；路径相对仓库根；`[推断]`/`[归纳]` 为调研者判断，`[自述]` 为项目文档自述；未运行项目代码、未修改仓库。配套材料：`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`EXTRA_INDEX.md` 与 `notes/` 下 8 篇 Agent Note。

## 0. 元信息与仓库速览

- **项目与来源**：Cataclysm: Dark Days Ahead（CDDA），GitHub 开源项目；本地路径 `repos/18-cataclysm-dda`；单快照 commit `45f787bc50ace164ddb579be5caafea398881d56`（2026-12-16）。许可证 `CC BY-SA 3.0`（`LICENSE.txt:1`），另有字体与代码相关许可文件。
- **规模**：非 `.git` 文件约 10,548 个、约 175MB；`data/` 约 120MB、`src/` 约 35MB、`tests/` 约 7.3MB、`doc/` 约 5.6MB、`gfx/` 约 2.9MB。扩展名统计：6,803 个 `.json`、1,337 个 `.gz`、852 个 `.cpp`、767 个 `.h`、179 个 `.py`、165 个 `.md`。核心源码（去掉 `src/third-party`）约 475 个 `.cpp` + 493 个 `.h`，**639,683 行**；`tests/` 278 个 `.cpp`、149,395 行；`doc/` 134 个文件。`data/json` 3,380 个 JSON（54MB），`data/mods` 3,355 个 JSON（48MB，46 个模组目录 + 元数据）。`dir` 顶部还有 `CMakeLists.txt`、`Makefile` 等构建文件。
- **语言/技术栈**：C++（大量 C++17/20 特性：_if constexpr_、`std::optional`、`std::string_view`、模板 traits、`cata::flat_set`、`mdarray`），CMake + Makefile 构建；SDL3 图形/音频与 ncurses 字符界面；Catch2 测试；自研 flexbuffer JSON 前端与 zzip 压缩容器。README 自述有 1000+ 志愿者贡献，属于长期活跃的开源沙盒生存 RPG（`README.md`）。
- **数据规模**：`data/json` 中 `"type"` 出现约 68,252 次；`rg` 统计的主要类型对象数为 ITEM 10,476、mapgen 7,193、item_group 5,653、recipe 5,607、talk_topic 3,403、uncraft 1,433、terrain 1,313、overmap_terrain 1,313、MONSTER 1,250、widget 1,247、effect_on_condition 1,130、mutation 1,078、MIGRATION 884、construction 785、vehicle_part 507、requirement 488、monstergroup 421。注：这些是文本出现次数统计，未区分覆盖与重复行。
- **成熟度**：活跃（最近提交为调研前一日；`src/` 不含 third-party 有约 1,629 处 TODO/FIXME/HACK/XXX/workaround/deprecated 命中；最大文件 `activity_actor.cpp` 16,074 行、`game.cpp` 11,690 行、`vehicle.cpp` 9,271 行、`iuse.cpp` 9,099 行、`character.cpp` 8,596 行、`npcmove.cpp` 8,369 行）。这是一个经过 10 余年迭代、功能极全但技术债明显的巨型单体 C++ 项目。
- **一句话定位**：一个以“现实气泡内逐格/逐秒高保真模拟 + overmap 宏观聚合 + 海量 JSON 定义”为核心的末日生存沙盒 RPG；其架构不是 ECS，而是“巨型 `game`/`Character`/`map` 单例对象 + 模板工厂数据驱动 + 大量多态动作/处理器”的混合 OOP 体系。

## 1. 项目定位与架构总览

### 1.1 要解决的问题与设计目标

CDDA 追求“几乎任何东西都能互动”的沙盒深度：物品有重量/体积/温度/腐烂/容器、角色有逐部位伤口/体温/疾病/需求、载具可逐部件组装与物理驾驶、世界有 21 层 Z 轴、建筑可逐格生成与建造、怪物可追踪/演化、Mod 可改一切数据。这些目标决定了两条主线：

1. **模拟量的大与小分离**：玩家周围是 11×11 个 12×12 的 submap、21 个 Z 层（`src/map_scale_constants.h:11-51`），离屏则用 overmap（180×180 OMT）与代理/群体表示（`src/overmap.h:215-226`、`:674`、`:731`；`src/horde_entity.h:18-45`）。
2. **规则/数据分离**：6,783 个 JSON 文件通过统一的 `generic_factory<T>`、`copy-from` 继承、延迟解析、模组覆盖与启动期一致性校验注入（`src/generic_factory.h:139-584`、`src/init.cpp:151-955`、`src/game_io.cpp:507-545`）。

### 1.2 顶层模块覆盖表（每个顶层目录一行）

| 顶层目录/模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/` | 全部游戏 C++ 逻辑：主循环、地图、实体、AI、UI、数据加载、存档 | `do_turn.cpp`、`map.cpp`、`submap.h`、`overmap.cpp`、`generic_factory.h` 等 975 个文件 | **是**（27 个全文 + 大量分段/检索，见 READING_LOG） | 单线程主循环 + 全局单例 + 多态动作/行为树 + 工厂数据 | 分层切片、缓存 generation、活动物品时间片、generic_factory |
| `data/` | JSON 数据：`json/` 主数据与 `mods/` 46 个模组，共 6,783 个 JSON | `data/json/*.json`、`data/mods/`、`data/json/mapgen/`、`data/json/obsoletion_and_migration_0.*/` | 抽样/统计（未逐文件） | 目录深度即加载依赖；`copy-from`/`abstract` 继承；`MIGRATION` 迁移 | 全部玩法数值/定义可 mod；迁移目录显式化 |
| `tests/` | Catch2 测试套件，278 个 `.cpp`、149,395 行 | `tests/*.cpp` | 未逐文件，读 `doc/c++/TESTING.md` | 单元/集成/数据回归测试；测试数据加载 | 把“数据可加载与一致性”纳入测试 |
| `doc/` | 134 个文档：JSON 继承、加载顺序、迁移、mod 兼容、地图生成、测试等 | `doc/JSON_INHERITANCE.md`、`JSON_LOADING_ORDER.md`、`OBSOLETION_AND_MIGRATION.md`、`OVERMAP.md`、`MAPGEN.md`、`c++/TESTING.md` | 部分全文/检索 | 规则文档化，但与代码细节可能漂移 | 加载顺序/迁移/Mod 契约文档化 |
| `tools/` | 数据格式、JSON 工具、对话校验、clang-tidy 插件等 | `tools/format/`、`tools/json_tools/`、`tools/dialogue_validator.py`、`tools/clang-tidy-plugin/` | 检索 | 开发期数据校验与格式化 | 数据 CI 工具链 |
| `src/third-party` | 第三方库 | 头文件/源码 | 未精读 | 平台/压缩/哈希等依赖 | 不迁移 |
| `src/chkjson` | 独立 JSON 检查程序 | `src/chkjson/` | 检索 | 数据一致性检查 | 独立校验入口 |
| `gfx/` | 图形瓦片集与贴图资源 | `gfx/`（约 2.9MB） | 未精读 | tileset 数据驱动显示 | 资源与逻辑解耦 |
| `lang/` | 翻译/国际化文本 | `lang/` | 未精读 | gettext 风格翻译 | 文本与数据分离 |
| `build-data/` | 构建期数据/配置 | `build-data/` | 未精读 | CMake/构建辅助 | — |
| `build-scripts/` | 构建与发布脚本 | `build-scripts/` | 未精读 | 平台打包 | — |
| `CMakeModules/` | CMake 模块 | `CMakeModules/` | 未精读 | 查找依赖与编译选项 | — |
| `android/` | Android 构建/打包 | `android/` | 未精读 | 移动端移植 | — |
| `msvc-full-features/` | MSVC 工程文件 | `msvc-full-features/` | 未精读 | Windows 构建 | — |
| `pch/` | 预编译头 | `pch/` | 未精读 | 加速编译 | — |
| `utilities/` | 辅助脚本/程序 | `utilities/` | 未精读 | 维护工具 | — |
| `doxygen_doc/` | Doxygen 配置/文档 | `doxygen_doc/` | 未精读 | API 文档 | — |
| `lgtm/` | LGTM 静态分析配置 | `lgtm/` | 未精读 | CI 静态分析 | — |
| 根目录构建文件 | `CMakeLists.txt`、`Makefile`、`CMakePresets.json` 等 | 根目录 | 检索 | CMake/Make 双构建；C++ 标准与依赖 | 研究构建成本时参考 |

### 1.3 模块依赖方向与入口

- **入口**：`src/main.cpp:900` 的 `main` 解析 CLI 选项与随机种子，加载配置/数据后进入 `run_game_loop`（`src/main.cpp:872`），循环体是极简的 `while( !g->do_turn() ) {}`（`src/main.cpp:884`）。“回合是否结束/游戏是否退出”由 `game::do_turn` 返回（`src/do_turn.cpp:537`）。
- **全局枢纽**：`game`（`game.cpp`）持有 `map`、玩家 avatar `u`、`overmap_buffer`、`weather`、`UI` 等；`MAPBUFFER` 是全局地图磁盘缓冲；各类 `generic_factory` 是全局数据表。没有统一 ECS World，而是多个全局单例通过 `g->`、`get_map()`、`MAPBUFFER`、`overmap_buffer` 互相访问。
- **依赖方向**：`data JSON → generic_factory<T> → 玩法代码查询 string_id/int_id → map/submap/overmap 实例`；`do_turn` 是唯一主调度器，依次驱动任务、天气、活动、地图缓存、怪物、玩家。数据层不依赖模拟层；模拟层强依赖数据工厂与全局坐标类型 `coordinates.h`。

### 1.4 一次典型运行的数据流

从玩家输入到世界更新与渲染的完整链路见 APPENDIX §D，摘要为：`main → run_game_loop → game::do_turn → 输入/handle_action → 活动/移动 → map::shift/loadn/actualize → build_map_cache（光照/视野）→ monmove/process_turn → ui_manager::redraw / cata_tiles::draw → 存档 game::save`。这条链的关键特征：**地图切片、缓存重建、生物调度、渲染都在同一线程同一回合内顺序执行**，靠缓存与分频让规模可控。

## 2. 核心模拟循环与时间调度

### 2.1 主循环结构与时间单位

`game::do_turn`（`src/do_turn.cpp:537`）不是“固定步长渲染循环”，而是“**一次调用 = 一个 1 秒游戏回合 + 等待玩家输入**”。回合开始即 `calendar::turn += 1_turns`（`src/do_turn.cpp:554`）；`time_duration` 以整数 turns 存储，`to_moves = turns * 100`（`src/calendar.h:165-290`），即 1 回合 = 100 移动点。`main` 在循环中驱动 `do_turn`，直到返回 true 才退出（`src/main.cpp:884`）。

注意：CDDA 的时间是**事件驱动/行动点式**而非固定渲染帧模拟——玩家输入一次后，所有需要移动力的生物按移动力循环行动，直到玩家再次获得输入机会或活动结束。玩家在行动界面停留不消耗回合；等待/睡眠通过活动或动作消耗移动点/时间。这是 Turn-based roguelike 的典型结构，但它内部有“微回合”分频系统（每日、每 5 分钟、每 30 分钟、每回合）。

### 2.2 `do_turn` 的执行顺序与原因

按 `src/do_turn.cpp:537-885` 的源码顺序：

1. 清天气温度缓存（`:562-563`），处理定时事件（`:569-571`）；
2. `mission::process_all()`（`:575`）推进任务；
3. 每日 `overmap_buffer.process_mongroups()`（`:596-598`）；每回合 `overmap_buffer.move_hordes()`（`:600-601`）；每 2.5 分钟 nemesis 检查（`:602-605`）；
4. `u.update_body()`（`:610-613`）、自动存档（`:615-621`）；
5. `weather.update_weather()`（`:623-626`）、重置/标脏光照（`:628-629`）；
6. `u.process_activity()`（`:633-634`）推进玩家活动；
7. 玩家输入循环（`:657-708`）：`handle_action`（`:687`）直到玩家确认结束行动，期间活动循环（`:701-704`）可被打断；
8. 玩家气味输入/更新（`:745-755`）、`build_floor_caches`（`:756-760`）；
9. 载具移动、字段、物品、爆炸（`:764-778`）；
10. `sounds::process_sounds()`（`:781-785`）；
11. `m.build_map_cache(levz, true)` 重建地图缓存（`:786-792`）；
12. `monmove()`（`:793-797`）；每 5 分钟 `overmap_npc_move()`（`:798-801`）；家具/地形发射（`:803-805`）；
13. `u.process_turn()`（`:809-813`）、`update_bodytemp`/`update_body_wetness`/morale（`:826-847`）、每日创伤（`:849-857`）、重置玩家噪声（`:870-871`）。

顺序原因可从依赖推出：天气与光照必须在怪物 AI 视野/感知前更新；活动推进必须在输入后、怪物行动前让玩家动作生效；地图缓存（含光照、FOV、视野）必须在怪物 `plan/move` 读取可见性之前重建；玩家生理与体温在回合末结算，反映本回合环境与行动结果。`[推断]` 这个顺序是长期演化形成的隐式依赖链，新增系统必须插在“其依赖已更新且依赖它的系统尚未运行”的位置，否则易出现照明/视野/行动不一致。

### 2.3 分频更新机制

CDDA 没有集中式“系统分频调度器”，而是每个系统在函数内部用 `calendar::once_every(...)` 或累计计数器判断。例如：

- 玩家 `update_body` 内按不同频率调用：每回合基础更新、5 分钟 `update_needs/check_needs_extremes`、1 分钟循环、30 分钟健康、12 小时睡眠、每日卡路里/维生素/技能锈蚀（`src/character_body.cpp:236-390`）。
- 每日 `overmap_buffer.process_mongroups()`（`src/do_turn.cpp:596-598`，实现 `src/overmapbuffer.cpp:703` 起）刷新怪物群（繁殖/进化/迁移）。
- 每 5 分钟 `overmap_npc_move()`（`src/do_turn.cpp:798-801`）让离屏 NPC 在 overmap 上移动。
- 每 2.5 分钟检查 nemesis（`src/do_turn.cpp:602-605`）。
- 活动物品按 `processing_speed` 分桶轮转（600 回合或 1 回合一次，见 §6.2）。
- 气味场在无变化 1000 回合后停更（`src/scent_map.cpp:169-260`）。

这种“每个系统自己记得上一次执行时间”的分散式分频避免了统一调度器的复杂性，但代价是频率假设分散在代码各处，无法从单一配置文件查看全部系统周期。

### 2.4 生物调度、移动力循环与防死循环

`do_turn.cpp:278-328` 的 `process_npc_turn`：先 `process_turn`，然后 `while( moves > 0 && turns < 10 )` 内调用 `guy.move()`；跟踪是否移动成功，若连续 9 回合无移动记 debug 日志，10 回合则 `reboot()` 并昏迷（防止 NPC 卡死导致主循环挂起）。`do_turn.cpp:332-428` 的 `monmove()`：遍历 `g->all_monsters()`，对每个 `critter.process_turn()`、每日繁殖/产奶（`:375-381`），再 `while( critter.get_moves() > 0 && ... ) { critter.plan(); critter.move(); critter.process_triggers(); }`（`:382-395`），最后 `despawn_nonlocal_monsters()`（`:421`）与活动 NPC 循环（`:424-426`）。`Creature::process_turn` 只做 `moves += get_speed()`（`src/creature.cpp:496-505`），真正消耗在各自 `move()` 与动作中。

玩家输入循环中的活动循环（`src/do_turn.cpp:701-704`）与 `Character::process_activity`（`src/character.cpp:5435-5438`）也是同一思想：行动以移动力为货币，活动在多回合间延续。`[推断]` 这种循环的关键风险是“速度爆炸 + 反复无进展行动”；NPC 的 10 回合保护和怪物循环条件是对此的明确工程回应，任何自研引擎都需要同类保险。

### 2.5 事件/延迟任务/离线补算

- **定时事件**：`do_turn` 开头的 timed events（`src/do_turn.cpp:569-571`）；任务每日/超时由 `mission::process_all/process` 处理（`src/mission.cpp:190-220`、`:856-868`）。
- **长动作**：`activity_actor` 多态对象随 `player_activity` 存档并在每回合 `do_turn` 中推进（§6.4、§9.1）。
- **离屏演化**：overmap 上每日 `process_mongroups`（繁殖/进化/迁移）与每回合 `move_hordes`（聚合代理移动/物化）构成粗粒度离线模拟；`map::actualize`（`src/map.cpp:1253`）在 submap 进入气泡时一次性补算活动物品、字段、漏斗、植物生长、果实、汁液、辐射、腐烂等（代码注释与调用顺序见函数体）。
- **随机性**：`main` 读取 CLI 种子并 `rng_set_engine_seed`（`src/main.cpp:900` 起）；全局 RNG 在单线程模拟中使用，存档不保存 RNG 状态（至少在本次阅读范围内未见），所以读档后若继续随机调用可能不完全可复现。[推断]

## 3. 世界生成与环境模拟

### 3.1 overmap 生成管线

`overmap::generate`（`src/overmap.cpp:925-1052`）先生成/连接相邻 overmap，再进行 `calculate_urbanity`、`calculate_forestosity`，然后依次处理河流、湖泊、海洋、森林、沼泽、沟壑，修整河流，放置公路，`place_cities`/`place_highways`/`build_cities`，森林小径、道路/铁路、`place_specials`，最后完成公路/林道并递归生成所需 sub-overmap。入口代码中有对 Android 的预生成 omap 特例注释（HACK 性质）。`overmapbuffer::get`（`src/overmapbuffer.cpp:101-124`）在缓存未命中时从磁盘读取或触发 `generate`，随后 `populate()` 与 `fix_mongroups/fix_npcs`；生成与加载共用同一对象。

### 3.2 噪声公式与跨边界连续性

`src/overmap_noise.cpp:10-46`：

- 森林：`scaled_octave_noise_3d(4, 0.5, 0.03, 0, 1, x, y, seed)^2 - 0.5 * scaled_octave_noise_3d(6, 0.5, 0.07, ...)^3`，结果钳制为非负；
- 洪泛平原：4 倍频、频率 0.05、取平方；
- 湖泊/海洋：8 倍频、频率 0.002、取四次方。

噪声使用**全局坐标 + 种子**，因此相邻 overmap 边界处同一种子会得到连续带宽，不需要边界拼接。`[推断]` 这是程序化世界跨块连续的关键：所有宏观噪声必须取全局整数坐标，而非块内局部坐标；不同倍频/指数组合用来塑造不同地形的锐利度与频率。

### 3.3 区域、城市与道路

`overmap` 的 `map_layer`（`src/overmap.h:215-226`）保存每层 180×180 的 `oter_id` 地形、`om_vision_level` 可见度、`explored` 位、共享 `map_data_summary`（24×24 可通行位图）与备注/额外信息。城市、河流、连接、营地、无线电、车辆、气味、怪物群存放在 overmap 各专属容器（`src/overmap.cpp` 与 `src/overmap.h`）。`place_cities`（`src/overmap_city.cpp` 与 `overmap.cpp` 调用）、公路与铁路、`place_specials` 的具体算法未逐行读，但生成管线与 `place_mongroups`（`src/overmap.cpp:3444-3560`）显示城市规模决定怪物供给：`desired_zombies = size * 80 * spawn_density`，并在城市道路范围与沼泽/河流/湖泊周边按规则放置怪物群。

### 3.4 天气与温度环境

`weather_gen.h/cpp` 生成温度、湿度、风、气压等参数；`weather.h:32-47` 定义体温阈值：`BODYTEMP_FREEZING=28℃`、`VERY_COLD=31℃`、`COLD=34℃`、`NORM=37℃`、`HOT=40℃`、`VERY_HOT=43℃`、`SCORCHING=46℃`、`THRESHOLD=1℃`，湿身阈值 0.3/0.6。天气与季节通过 `weather.update_weather()` 每回合进入缓存；`get_weather_conditions` 中有一段注释承认临时覆盖全局 `weather_precise` 再恢复的 hack（`src/weather_gen.cpp:120-330`），属于典型“先能用”的遗留。环境温度在角色体温计算中作为收敛目标基准（§4.3）。

### 3.5 光照、视野与可见性

- **光照模型**：`lightmap.h:45-56` 定义空气透明度 `2.3 / MAX_VIEW_DISTANCE` 与 `LIGHT_RANGE(b)`；`apply_light_ray`（`src/lightmap.cpp:1843-1932`）沿射线累计透明度，按 `luminance / (fastexp(transparency * distance) * distance)` 衰减，不透明格终止；`generate_lightmap`（`:581` 起）先把光源缓冲到 12×12 块再投射，注释对比 92,160 条与 7,680 条射线（`:864-865`），再做 3×3 颜色模糊；`build_seen_cache`（`:1391` 起）跨 21 Z 做阴影投射并处理镜像/摄像头。
- **视野/可见性**：`map::sees`（`src/map_visibility.cpp:213-330`）用容量 100,000 的 `skew_vision_cache` LRU 与 Bresenham、3D 斜率/地板判定；`Creature::sees`（`src/creature.cpp:605-780`）处理隐身、红外、心灵视野、相邻特例后用 `sight_range(ambient_light_at)` 与 `seen_cache`；`Creature::sees(tile)` 进一步检查目标 tile。
- **地图记忆**：`map_memory.h` 记录已见地形，供远离当前视野与渲染使用，不与实时 FOV 混存。

### 3.6 气味与声音的传播场

气味：`scent_array` 是 11×11 个 submap 的整数网格，`SCENT_MAP_Z_REACH=1`（`src/scent_map.h:21`），`scent_map::update`（`src/scent_map.cpp:169-260`）用 3×3 两次 Y/X 求和、`diffusivity=100` 定点（×1000）、阻挡/衰减格与 1000 回合停更。**没有风向平流**，也没有完整 3D 垂直扩散——这是明确的简化。声音：`sounds::sound` 记录事件（`src/sounds.cpp:323-347`），`cluster_sounds`（`:377-460`）限制种子数到 `max(min(N,10), log(N))` 并按音量加权质心聚合，避免组合爆炸；`get_signal_for_hordes`（`:441-471`）把微声音转成宏观 horde 信号（天气、地下衰减、最小 60、`ceil(vol/SEEX)`、钳制 8..180）；`process_sounds`（`:474-525`）通知满足 `vol*2 > dist` 的怪物及声音陷阱。两条传播场都把微观事件桥接到宏观代理，是“双尺度反馈”的典型。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：OOP 层级 + 全局单例 + 稳定 ID

- **生物层级**：`Creature` 基类（`creature.cpp`）→ `Character`（玩家与 NPC，`character.cpp`）→ `avatar`/`npc`；`monster` 直接继承 `Creature`（`monster.cpp`）。`Creature::process_turn` 加移动力（`src/creature.cpp:496-505`）；`Character::process_turn`（`src/character.cpp:2221-2270`）与 `monster::process_turn`（`src/monster.cpp:3044-3160`）处理各自状态（怪物包括发射、特殊冷却、抓取持续与电场）。
- **物品**：静态定义 `itype` 在工厂中，运行时 `item` 持有 `const itype* type`、`item_contents`、`craft_data_`、能量/温度等（`src/item.h:3571-3753`）；定位用可序列化 `item_location`（`src/item_location.h:48-237`），防止裸指针悬空。
- **载具**：`vehicle_prototype` 定义部件位置/类型/弹药/燃料/工具（`src/veh_type.h:523-569`），finalize 生成共享 `blueprint` 车辆；运行时 `vehicle` 持 `vector<vehicle_part> parts`、engines/wheelcache/mass_cache/velocity/face/move（`src/vehicle.h:2377-2607`）；`vpart_info` 是部件静态数据（`src/veh_type.h:275-503`）。
- **实体索引**：`creature_tracker`（`src/creature_tracker.h`）提供按位置/名字查怪物与 NPC，并按区域与阵营维护可达性缓存（`flood_fill_zone` 与 `dirty_` 失效）；overmap 侧 `horde_map` 按活动性四桶嵌套哈希索引（`src/horde_map.h:39-51`），`mapbuffer` 用 `std::map<tripoint_abs_sm, unique_ptr<submap>>`（`src/mapbuffer.h:92`）。
- **销毁/离屏**：怪物离开气泡由 `despawn_nonlocal_monsters`（`src/game.cpp` 约 `:10454-10467`，基于气泡外 1/6 边距判定）交给 `overmapbuffer::despawn_monster`（`src/overmapbuffer.cpp:2197`）存为 horde 代理/群体；进入气泡由 `overmap::move_hordes` 或 `overmapbuffer::spawn_monster`（`:2133`）物化。

### 4.2 感知到行动：怪物与 NPC 的决策链

- **怪物**：`monster::plan`（`src/monmove.cpp:558` 起）在每个行动周期选目标：用 `sees` 感知、评分与愤怒/恐惧/士气、可达性 `creature_tracker::for_each_reachable`，并做时间节流（`max_turns_for_rate_limiting=1800`、`max_turns_to_skip=600`、按 `turns_since_target` 跳过查询）；考虑敌对阵营与车辆目标；必要时选择逃跑。`monster::move()`（`src/monmove.cpp:976-1260`）先执行行为树目标动作或特殊攻击，再做移动效果、骑乘/载具、气味/游荡兜底；有目标时优先 `here.route` 寻路，失败则 `straight_route`，无目标则 `scent_move()`（`:1658-1750`）比较 3×3 邻域气味（阈值 200，敏锐嗅觉 400）并加随机性。
- **NPC**：行为树 `npc_decision` 在 `npc_combat`、`npc_investigate`、`npc_priorities` 间回退；`npc_priorities` 用效用策略对 needs/duty/follow/orders/camp/free time 等评分（`data/json/npcs/npc_behavior.json`，注册见 `behavior_oracle.cpp:40-89`）。`npcmove.cpp` 8,369 行的执行细节未精读，只确认其由 `process_npc_turn` 驱动（`src/do_turn.cpp:278-328`）。
- **怪物行为树极简**：`data/json/monsters/monster_goals.json` 只定义 `SPLIT`、`ABSORB_ITEMS`、`EAT_CROP`，`mtype::set_strategy` 设为 `sequential_until_done`（`src/mtype.cpp:559-566`）；怪物 oracle 只有 5 个谓词（`src/behavior_oracle.cpp:66-70`）。这说明 CDDA 的怪物 AI 主要是硬编码 `plan/move` + 少量数据目标，而非完全行为树驱动。

### 4.3 角色身体、体温、需求与疾病

- **身体部位**：legacy `body_part` 枚举 12 个（`src/bodypart.h:54-68`），数据驱动的 `body_part_type`（`src/bodypart.h:198-397`）定义亚部位、主部位/连接/对侧、命中难度、伤口 `bp_wounds`、命中效果 `bp_onhit_effect`、附魔/温度/保护/技能；运行时 `bodypart`（`src/bodypart.h:449-587`）保存 hp/wetness/temp_cur/temp_conv/frostbite_timer/encumbrance/wounds。
- **体温**：`Character::update_bodytemp`（`src/character_body.cpp:418-808`）基准环境温和 19℃（醒）/31℃（睡）；修正项包括饥饿 `4 * min(met_rate,1) - 4`℃、困倦、日光最多 +3℃、BMI 项、稳态、风寒与水温（水中用体温替代气温）；按 `1 - exp(-0.002)` 向 `temp_conv` 一阶收敛，映射到 28/31/34/37/40/43/46℃ 档位并产生冷/热效果与冻伤 `update_frostbite`（`:812` 起）。代码明确保留 `adjusted_temp /= 5`、`bugged_windchill` 这类历史单位混用兼容。
- **湿润**：`update_body_wetness`（`src/character_body.cpp:126-217`）按 30 分钟平均、特质/天气/温度/衣物与速率调整干燥，蒸发造成每回合约 -0.008℃ 降温。
- **需求与健康**：`update_needs`（`src/character_health.cpp:1422-1555`）每 5 分钟更新睡眠/精神/疼痛等；`calc_needs_rates`（`:1558-1605`）以代谢率为基础；`check_needs_extremes`（`:1638` 起）处理过剂量、饥饿、脱水；`get_sick`（`:1849-1907`）用 `disease_rarity = 2^(lifestyle/50) + 2 + env_resist^0.3`，约每年 3 次感冒/流感，潜伏 18–36 小时，流感 3–10 天、感冒 1–14 天，排队施加效果；`update_health`（`:1262-1290`）每日累计健康、7 日均值形成 lifestyle。`disease.h`/`effect.h` 定义疾病类型与效果映射（`effects_map = map<efftype_id, map<bodypart_id, effect>>`）。
- **设计洞察**：快变量逐回合平滑（体温收敛、湿润蒸发），慢变量按分钟/小时/天批处理；结果是简单稳定的指数滤波 + 阈值档位，而不是求解生理微分方程。`[推断]` 对 WorldBox 式居民，可把饥饿/体温/疾病拆成快/慢两层，并用均值驱动的长期状态（lifestyle）影响寿命与疾病概率。

### 4.4 寻路与空间查询

`pathfinding.h` 定义 32 位 `PathfindingFlags`（最多 32 个标志）与 `pathfinding_settings`（`src/pathfinding.h:22`、`:57`、`:143`）；`map::route`（`src/pathfinding.cpp:503-740`）先走 `straight_route`（`:252`）直线检查，若直线有特殊标记再进入 A*；拒绝 `rl_dist > max_dist` 的请求；在包围盒外扩 `pad=16`（源码注释自嘲应更大）内做 8 邻域 A*，对角额外 +1，`extra_cost = pass_cost + avoid_cost`（陷阱/危险场 500、尖锐地形不可通行），跨 Z 用楼梯特殊竖直边，启发式为 `2*rl_dist`，路径重建检查 `max_length` 与跳转合法性。`route_with_grab`（`:933`）把 `(pos, grab_dir)` 作为状态空间以支持拖一格载具，多格载具直接跳过。`creature_tracker` 的可达性查询有缓存与 `dirty_` 失效；怪物 `plan` 还按时间节流。

### 4.5 任务与活动系统

- **任务**：`mission`（`src/mission.h:264-330`）字段覆盖类型、状态、价值、奖励、uid、目标 OMT、维度、物品/数量、目标 ID、招募职业、NPC ID、怪物类型/物种/击杀目标、截止时间、发布派系、步骤、后续任务等。`mission::process_all`（`src/mission.cpp:190-220`）预计算物品目标并跳过重复检查；`mission::process`（`:856-868`）在截止时间失败、无发布者且完成时自动收束。
- **活动**：`activity_actor` 多态机制见 §6.4 与 ESSENCE 11；`player_activity` 是壳，`activity_type` 是 JSON 元数据，`do_turn` 公共处理 + actor；`craft_activity_actor::do_turn` 缓存上下文并用 `item_counter`（1e7 精度）推进；`vehicle_activity_actor::complete_vehicle` 结算安装；`multi_zone_activity_actor` 通用区域循环；`deserialize_functions` 恢复存档中的 actor。旧 `player_activity` 固定字段与 `activity_handlers` 仍在，形成新老双轨（`src/player_activity.h:54-73`、`:88`）。

### 4.6 行为树与 Oracle 混合

见 §4.2 与 ESSENCE 14：`behavior::node_t`（`src/behavior.h:24-98`）按策略组合，`behavior_strategy.cpp:26-85` 实现四种策略；oracle 注册谓词/评分（`src/behavior_oracle.cpp:40-89`）。NPC 使用 utility 做需求/职责排序，怪物只用 3 个数据目标 + 5 个谓词；目标选择（`plan`）与执行（`move`）分离但边界不完全清晰。`[推断]` 适合“智能体目标数量少但状态复杂”的模拟游戏，不建议直接上 GOAP。

## 5. 宏观系统

### 5.1 overmap 与 LOD 抽象

`overmap` 是 180×180 OMT、21 层的宏观地图（`src/map_scale_constants.h:37-51`），`overmapbuffer` 管理多个 overmap 的加载/生成/保存（`src/overmapbuffer.cpp:101-124`、`:247-255`、`:328`）。每层 `map_layer`（`src/overmap.h:215-226`）保存地形、可见度五档、已探索位与共享 `map_data_summary`；`map_data_summary`（`src/overmap_map_data_cache.h:32-49`）用 `bitset<24*24>` 存 OMT 可通行性，支持占位符与写时复制，仅存非占位摘要。城市、河流、道路连接、营地、无线电、车辆、气味、怪物群（`zg`/`hordes`）按宏观记录存放（`src/overmap.h:623`、`:674`、`:731`）。这种“**可见度五档 + 可通行位图 + 实体宏观列表**”是典型的策略级地图 LOD。

### 5.2 怪物群、进化与刷怪

`mongroup.h` 定义 `MonsterGroupEntry`（怪兽或子组、频率、成本倍率、pack 大小、起止时段、节日）与 `MonsterGroup`（默认怪、`replace_monster_group`/`new_monster_group`/`monster_group_time` 进化、`freq_total` 等）。`MonsterGroupManager::GetResultFromGroup`（`src/mongroup.cpp:196-277`）按权重抽取，检查时间/季节/事件有效性，处理 pack 与子组递归，数量扣减 `max(1, cost_multiplier*pack_size)`，无可用时退回默认怪。`place_mongroups`（`src/overmap.cpp:3444-3560`）按城市规模、道路、沼泽/河流/湖泊生成群体；`mongroup::wander`（`src/overmap.cpp:1443-1472`）令群体朝最近城市漂移（半径 `size*2`，兴趣 100）或随机 ±10；`overmapbuffer::process_mongroups`（`src/overmapbuffer.cpp:703`）每日推进。这是“**加权表 + 时间/季节门控 + 进化替换 + 群体漂移**”的生态宏观模型。

### 5.3 Horde 代理与追踪

`horde_entity`（`src/horde_entity.h:18-45`）只存目的地、追踪强度、上次处理时间、moves、类型 ID 与可选完整怪物；`horde_map`（`src/horde_map.h:39-51`）按 active/idle/dormant/immobile 四桶索引。`overmap::move_hordes`（`src/overmap.cpp:1559-1658`）对 `tracking_intensity>0` 的实体向目的地取 `squares_closer_to` 且同 Z 可通行的候选；若候选在现实气泡内则 `g->place_critter_around` 物化并擦除代理（或恢复 `monster_data`），否则抽出节点移入相邻 overmap 的 horde 表。`overmap::signal_hordes`（`:1748-1805`）按 `(sig_power + 1 - dist) * 15` 计算兴趣并夹到 15..100，初始最低 30，城市 horde 另有目标。`overmapbuffer::move_hordes`（`src/overmapbuffer.cpp:713-726`）遍历玩家周围 `MAPSIZE*2` 的 overmap。`spawn_monster`（`:2133`）物化整个 submap chunk 并按位置排序，`despawn_monster`（`:2197`）反向保存（nemesis 特殊处理）。源码在 `overmap.cpp:1560-1601` 留有未做节流、卡住处理与精细移动成本的 TODO；`horde_map.h:29-33` 留有键体积 TODO；`horde_entity.h:16-17,29-30,43` 留有内存压力 TODO。

### 5.4 声音→信号、任务→宏观

`get_signal_for_hordes`（`src/sounds.cpp:441-471`）把局部声音转换成 overmap 信号并触发 horde 兴趣；`mission` 可指定目标 OMT/NPC/怪物/物品，成为跨系统的宏观目标。`overmapbuffer::signal_hordes` 在玩家开枪、爆炸等事件时被调用，使宏观 horde 向玩家方向移动——这是**微观行为反馈到宏观代理**的关键耦合点，也是 CDDA 少见的“玩家能感知到远方世界响应”的机制。

### 5.5 天气、季节、派系与经济的边界

天气/季节影响体温、作物、视野与声音传播；派系/任务/NPC 存在 overmap；经济/贸易主要以 NPC 交易与物品价值实现，但未发现全局市场/贸易网络模拟。README 与文档的宣传点不应扩大为“完整文明模拟”：CDDA 的宏观层主要是怪物生态、城市/道路/特殊地点与 NPC 任务，缺少 WorldBox 式的国家外交/人口迁移/文化扩散。[推断]

## 6. 关键数据模型与数据结构

### 6.1 地图与空间层级

- `maptile_soa`（`src/submap.h:62-72`）用 SoA 存储 12×12 的 ter/frn/lum/itm/fld/trp/rad；`itm` 用 `cata::colony<item>`（类似 deque 的稳定地址容器，适合批量分配与稳定引用）；`submap::m` 懒分配，`is_uniform` 时不落盘（`src/submap.h:83-92`、`:293-295`）；`active_items`（`:308`）、车辆、部分建造、营地等挂在 submap 上。
- `MAPBUFFER` 的 `std::map<tripoint_abs_sm, std::unique_ptr<submap>> submaps`（`src/mapbuffer.h:92`）以绝对 submap 坐标为键；`lookup_submap` 懒反序列化（`src/mapbuffer.cpp:114-138`）；`save_quad` 按 OMT 写 2×2 个 submap 到 `x.y.z.map`（`src/mapbuffer.cpp:44`、`:233`）；支持 zzip（追加 zstd 帧 + flexbuffer footer，字典压缩）与 uniform 跳过。
- `level_cache`（`src/level_cache.h:30-196`）是逐 Z 层的大结构，集中光照/视野/可见性/地图记忆/字段缓存，带脏位图与 generation；`static_assert` 保证可平凡拷贝以便清空。

### 6.2 活动物品缓存字段表（详见 APPENDIX A.1、A.2）

`active_item_cache` 用 `unordered_map<int, list<item_reference>> active_items` 按 `item::processing_speed()` 分桶（`src/active_item_cache.h:53-100`）；`item_reference` 含 `point_rel_ms location`、`safe_reference<item>`、`parent*`、`vector<item_pocket const*> pocket_chain`（`src/active_item_cache.h:18-50`）。`item::processing_speed()`（`src/item.cpp:4225-4241`）中，尸体/可食用食物返回 600 回合，激活/虚幻/湿润/链接/收音机/遗物/枪热/故障等返回 1，否则 `NO_PROCESSING`。`get_for_processing()` 每桶取 `ceil(size()/speed)` 条并把它们轮转到队尾（`src/active_item_cache.cpp:115-142`），因此每回合处理总量有限且每个物品按频率得到一次机会。`map::process_items` 先处理车辆再 `submaps_with_active_items`（`src/map_items.cpp:1102-1270`），对根窖温度、`NO_SPOIL`、`DONT_REMOVE_ROTTEN` 等有特判。时间片轮转是 CDDA 面对数万物品腐烂/充能/腐烂检查时最直接的性能手段。

### 6.3 坐标、时间与 ID 体系

- **坐标**：多套强类型 `tripoint`：绝对 `abs_sm/abs_omt/abs_ms`、气泡内 `bub_sm/bub_ms`、相对 `rel_sm` 等（`src/coordinates.h`）。`tripoint_abs_sm` 是 MAPBUFFER 的键，`tripoint_abs_ms` 是 horde 目的地的键，`tripoint_abs_omt` 是 OMT 地址。强类型防止跨尺度坐标误用，但转换代码多。
- **时间**：`time_point`/`time_duration`，整数 turns（秒），`from_seconds` 与 `to_moves`（×100）（`src/calendar.h:165-290`）；`do_turn.cpp:554` 每回合 `calendar::turn += 1_turns`；各种 `once_every` 按 turns 判断。
- **ID**：`string_id<T>` 持字符串与 `_cid/_version` 缓存，`int_id<T>` 是工厂内整数下标；`generic_factory` 维护双向映射（`src/generic_factory.h:167-182`）。载具部件用 `vpart_id`、物品用 `itype_id`、地形/家具/陷阱/字段等各自工厂；`mtype_int_id` 用于 horde 代理节省空间（`src/horde_entity.h:18-45`）。ID 迁移由 `MIGRATION`、`vpart_migration` 等处理。

### 6.4 动作、物品、载具与角色结构要点

- **动作**：`player_activity` + `activity_actor` + `activity_type` 三层（§4.5）；`player_activity.h:54-73` 的旧字段标 deprecated，`:88` 旧构造函数 TODO；`activity_actor_definitions.h` 有约 124 个 actor；`deserialize_functions` 在 `activity_actor.cpp:15905`。
- **物品**：`item`（`src/item.h:3571-3753`）静态类型指针 + 内容物 + 制作数据 + 能量/温度/腐烂/种子等；`item_location`（`src/item_location.h:48-237`）类型枚举 5 种 + `shared_ptr<impl>`；`item_factory.cpp:4630-4835` 的 `MIGRATION` 迁移。
- **载具**：`vpart_info`（`src/veh_type.h:275-503`）字段极多；`vehicle_prototype` 与 `blueprint`（`:523-569`）；`vehicle` 与 `vehicle_part`（`src/vehicle.h:262`、`:2377-2607`）；`install_part`（`src/vehicle.cpp:1682`）、`refresh`（`:6853`）与活动安装结算（`src/activity_actor.cpp:12270`）。
- **身体**：`body_part_type` 与 `bodypart`（`src/bodypart.h`）；伤口、附魔、命中效果与体温字段见 §4.3/APPENDIX A.8。
- **任务**：`mission`（`src/mission.h:264-330`）字段表见 §4.5。

### 6.5 `generic_factory` 数据工厂结构

`generic_factory<T>` 成员：`DynamicDataLoader::deferred_json deferred`、`int64_t version`、`vector<T> list`、`unordered_map<string_id<T>, int_id<T>> map`、`unordered_map<std::string, T> abstracts`（`src/generic_factory.h:145-165`）。`find_id` 先检查 `id._version == version` 直接返回 `_cid`（`：167-182`），否则哈希查表并回写缓存；`insert` 递增 `version`、覆盖或 push、设置 `_cid/_version`（`:392-415`）；`finalize` 处理延迟、清空 abstracts、递增版本并调用每个对象的 `finalize`（`:418-429`）；`reset` 清空并放行 deferred 的未读成员（`:455-464`）。字段读取 `mandatory/optional` 支持 `copy-from` 的 `was_loaded` 语义：若已加载则缺失字段不覆盖默认值也不报错（`src/generic_factory.h:664-699`、`:948-1019`）。
