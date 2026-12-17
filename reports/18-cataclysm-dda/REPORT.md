# 18-cataclysm-dda 深度调研报告：Cataclysm: Dark Days Ahead

> 调研对象：`repos/18-cataclysm-dda`（commit `45f787bc50ace164ddb579be5caafea398881d56`，提交时间 `2026-12-16T20:34:42-06:00`）。全文简体中文；路径相对仓库根；`[推断]`/`[归纳]` 为调研者判断，`[自述]` 为项目文档自述；未运行项目代码、未修改仓库。配套材料：`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`EXTRA_INDEX.md` 与 `notes/` 下 8 篇 Agent Note。

## 0. 元信息与仓库速览

- **项目与来源**：Cataclysm: Dark Days Ahead（CDDA），GitHub 开源项目；本地路径 `repos/18-cataclysm-dda`；单快照 commit `45f787bc50ace164ddb579be5caafea398881d56`（2026-12-16）。许可证 `CC BY-SA 3.0`（`LICENSE.txt:1`），另有字体与代码相关许可文件。
- **规模**：非 `.git` 文件约 10,548 个、约 175MB；`data/` 约 120MB、`src/` 约 35MB、`tests/` 约 7.3MB、`doc/` 约 5.6MB、`gfx/` 约 2.9MB。扩展名统计：6,803 个 `.json`、1,337 个 `.gz`、852 个 `.cpp`、767 个 `.h`、179 个 `.py`、165 个 `.md`。核心源码（去掉 `src/third-party`）约 475 个 `.cpp` + 493 个 `.h`，**639,683 行**；`tests/` 278 个 `.cpp`、149,395 行；`doc/` 134 个文件。`data/json` 3,380 个 JSON（54MB），`data/mods` 3,355 个 JSON（48MB，46 个模组目录 + 元数据）。`dir` 顶部还有 `CMakeLists.txt`、`Makefile` 等构建文件。
- **语言/技术栈**：C++（大量 C++17/20 特性：_if constexpr_、`std::optional`、`std::string_view`、模板 traits、`cata::flat_set`、`mdarray`），CMake + Makefile 构建；SDL3 图形/音频与 ncurses 字符界面；Catch2 测试；自研 flexbuffer JSON 前端与 zzip 压缩容器。README 自述有 1000+ 志愿者贡献，属于长期活跃的开源沙盒生存 RPG（`README.md`）。
- **数据规模**：`data/json` 中 `"type"` 出现约 68,252 次；`rg` 统计的主要类型对象数为 ITEM 10,476、mapgen 7,193、item_group 5,653、recipe 5,607、talk_topic 3,403、uncraft 1,433、terrain 1,313、overmap_terrain 1,313、MONSTER 1,250、widget 1,247、effect_on_condition 1,130、mutation 1,078、MIGRATION 884、construction 785、vehicle_part 507、requirement 488、monstergroup 421。注：这些是文本出现次数统计，未区分覆盖与重复行。
- **成熟度**：活跃（最近提交为调研前一日；`src/` 不含 third-party 有约 1,629 处 TODO/FIXME/HACK/XXX/workaround/deprecated 命中；最大文件 `activity_actor.cpp` 16,074 行、`game.cpp` 11,690 行、`vehicle.cpp` 9,271 行、`iuse.cpp` 9,099 行、`character.cpp` 8,596 行、`npcmove.cpp` 8,369 行）。这是一个经过 10 余年迭代、功能极全但技术债明显的巨型单体 C++ 项目。
- **一句话定位**：一个以“现实气泡内逐格/逐秒高保真模拟 + overmap 宏观聚合 + 海量 JSON 定义”为核心的末日生存沙盒 RPG；其架构不是 ECS，而是“巨型 `game`/`Character`/`map` 单例对象 + 模板工厂数据驱动 + 大量多态动作/处理器”的混合 OOP 体系。



### 0.1 证据等级与复核口径

本报告把证据分为三层：**源码与数据（最高优先级）**、**仓库文档（次之，可能滞后）**、**README/宣传文字（最低，仅作定位）**。例如 README 自述“1000+ 志愿者”只作为项目规模背景，不据此推断代码质量（`README.md:1`）；许可证以 `LICENSE.txt:1` 的 CC BY-SA 3.0 为准；JSON 加载顺序以源码 `src/filesystem.cpp:321-365` 与 `data/json/LOADING_ORDER.md:1` 为准，并参考 `data/json/LOADING_ORDER.md:1` 的数据作者说明。凡标 `[推断]`/`[归纳]` 的句子均是基于已读源码结构与调用关系作出的判断，而不是源码直接陈述。复核时请按 `READING_LOG.md` 的锚点表逐文件抽查，或直接运行本报告末尾的锚点校验脚本逻辑（提取 `路径:行号` 并核对文件存在与行号范围）。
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



### 2.6 行动成本实例：一个动作如何跨回合完成

以玩家移动/制作两类动作为例，说明“输入→移动力→跨回合→结算”的实际路径。玩家在输入循环中触发动作后，`handle_action`（`src/handle_action.cpp:3183`）把按键/菜单映射为动作；移动类动作直接消耗 avatar 的移动力并在地图上移动，若跨越 submap 边界则调用 `map::shift`（`src/map.cpp:915-1042`）。制作类动作创建 `craft_activity_actor` 并挂到 `player_activity` 上；`u.process_activity()`（`src/do_turn.cpp:633-634`）在下一回合调用 `Character::process_activity`（`src/character.cpp:5435-5438`），后者在移动力仍有剩余时循环调用 `player_activity::do_turn`（`src/player_activity.cpp:206`），再分派到 `craft_activity_actor::do_turn`（`src/activity_actor.cpp:7043`）。`do_turn` 根据 `activity_type` 的 TIME/SPEED 计费方式扣减 `moves_left` 或消耗移动力，并把制作进度以 `item_counter`（1e7 比例）增量累加；每完成一个 `recipe_step` 就核验工具、材料与熟练度，必要时切换步骤或回退本回合（`rewind_turn`）。当 `moves_left` 耗尽或行动被中断时，`player_activity` 和它的 `actor` 通过 `serialize` 保存进度；玩家下次继续或读档后，`deserialize_functions`（`src/activity_actor.cpp:15905`、`:16061`）按类型名重建 actor 并继续扣进度。

这张账最终归到 `calendar::turn` 与移动力单位上：`time_duration` 内部存整数 turns，`to_moves = turns * 100`（`src/calendar.h:165-290`），而 `batch_time` 等制造/建造函数输出的也是 moves（`src/recipe.cpp:190-255`）。因此整个游戏只需维护一种“时间货币”，所有系统（活动、体温、怪物移动、腐烂）都在同一个回合刻度上结算。代价是：1 回合=1 秒未必符合所有动作的真实时长，超长动作（数小时）靠连续多回合推进与输入中断机制表现，玩家会频繁看到“进度条 + 暂停/继续”的交互。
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

气味：`scent_array` 是 11×11 个 submap 的整数网格，`SCENT_MAP_Z_REACH=1`（`src/scent_map.h:21`），`scent_map::update`（`src/scent_map.cpp:169-260`）用 3×3 两次 Y/X 求和、`diffusivity=100` 定点（×1000）、阻挡/衰减格与 1000 回合停更。**没有风向平流**，也没有完整 3D 垂直扩散——这是明确的简化。声音：`sounds::sound` 记录事件（`src/sounds.cpp:323-347`），`cluster_sounds`（`:374-471`）限制种子数到 `max(min(N,10), log(N))` 并按音量加权质心聚合，避免组合爆炸；`get_signal_for_hordes`（`:448-471`）把微声音转成宏观 horde 信号（天气、地下衰减、最小 60、`ceil(vol/SEEX)`、钳制 8..180）；`process_sounds`（`:474-525`）通知满足 `vol*2 > dist` 的怪物及声音陷阱。两条传播场都把微观事件桥接到宏观代理，是“双尺度反馈”的典型。



### 3.7 现实气泡离线补算：actualize 做了什么

当玩家跨 submap 移动或回到旧区域时，`map::loadn`（`src/map.cpp:1133-1247`）把 submap 从 `MAPBUFFER` 挂回气泡，并逐 Z 设置缓存脏标记、车辆列表、`temp_based_phase_change_at` 等；随后 `map::actualize`（`src/map.cpp:1253` 起）补算“玩家不在时本应发生的变化”。从函数体顺序可见，它处理车辆溢出/刷新、`time_since_last_actualize = turn - last_touched` 的离线时间、活动物品缓存（submap 的 `active_items`，`src/submap.h:308`）、字段（火/烟/酸等）扩散与衰减、漏斗集水、植物生长、果实补充、树汁、辐射焦土、腐烂等，最后更新 `last_touched`。这意味着：

1. **submap 不只是数据容器，也是离线模拟的最小 checkpoint**：`last_touched` 记录它上次被模拟的时间，`actualize` 用当前时间与它做差来“补课”；如果某系统没有在 actualize 中补算，它在离屏期间就会冻结（或只能在进入气泡时瞬间按时间跳跃），造成“玩家一走蔬菜就不长、回来突然全熟”的观感问题。
2. **补算与逐回合模拟是两套实现**：例如体温、怪物 AI 只在气泡内逐回合跑，而植物/腐烂/活动物品在 actualize 中用离线时间差计算；因此同一规则可能有两套代码路径，数值一致性依赖作者同时在 `do_turn` 与 `actualize` 中维护。`[推断]` 这是 CDDA 很多“离线期间变化异常”类问题的结构性来源，也是自研游戏必须提前设计的边界：要么规则是纯时间的（可按 delta 直接补算），要么禁止离线演化。
3. **缓存与引用**：`loadn` 后必须重建车辆缓存、活动物品列表，地图缓存由 `build_map_cache` 重建；`submap` 的 `active_items` 若在离线期间有物品存在，必须能重新挂到物品实体上，这对 `item_location`/安全引用的稳定性提出要求。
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

`get_signal_for_hordes`（`src/sounds.cpp:448-471`）把局部声音转换成 overmap 信号并触发 horde 兴趣；`mission` 可指定目标 OMT/NPC/怪物/物品，成为跨系统的宏观目标。`overmapbuffer::signal_hordes` 在玩家开枪、爆炸等事件时被调用，使宏观 horde 向玩家方向移动——这是**微观行为反馈到宏观代理**的关键耦合点，也是 CDDA 少见的“玩家能感知到远方世界响应”的机制。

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
- **物品**：`item`（`src/item.h:3571-3753`）静态类型指针 + 内容物 + 制作数据 + 能量/温度/腐烂/种子等；`item_location`（`src/item_location.h:48-237`）类型枚举 5 种 + `shared_ptr<impl>`；`item_factory.cpp:4674-4835` 的 `MIGRATION` 迁移。
- **载具**：`vpart_info`（`src/veh_type.h:275-503`）字段极多；`vehicle_prototype` 与 `blueprint`（`:523-569`）；`vehicle` 与 `vehicle_part`（`src/vehicle.h:262`、`:2377-2607`）；`install_part`（`src/vehicle.cpp:1682`）、`refresh`（`:6853`）与活动安装结算（`src/activity_actor.cpp:12270`）。
- **身体**：`body_part_type` 与 `bodypart`（`src/bodypart.h`）；伤口、附魔、命中效果与体温字段见 §4.3/APPENDIX A.8。
- **任务**：`mission`（`src/mission.h:264-330`）字段表见 §4.5。

### 6.5 `generic_factory` 数据工厂结构

`generic_factory<T>` 成员：`DynamicDataLoader::deferred_json deferred`、`int64_t version`、`vector<T> list`、`unordered_map<string_id<T>, int_id<T>> map`、`unordered_map<std::string, T> abstracts`（`src/generic_factory.h:145-165`）。`find_id` 先检查 `id._version == version` 直接返回 `_cid`（`：167-182`），否则哈希查表并回写缓存；`insert` 递增 `version`、覆盖或 push、设置 `_cid/_version`（`:392-415`）；`finalize` 处理延迟、清空 abstracts、递增版本并调用每个对象的 `finalize`（`:418-429`）；`reset` 清空并放行 deferred 的未读成员（`:455-464`）。字段读取 `mandatory/optional` 支持 `copy-from` 的 `was_loaded` 语义：若已加载则缺失字段不覆盖默认值也不报错（`src/generic_factory.h:664-699`、`:948-1019`）。



### 6.6 容器与口袋递归模型

CDDA 的物品容器不是简单“背包数组”，而是递归的 `item_contents`/`item_pocket` 结构。`item_pocket`（`src/item_pocket.h:20-200`）带体积/重量容量、水密/气密、刚性、密封、口袋类型与物品插入/移除规则；`item_contents`（`src/item_contents.h:30-200`）管理多个口袋，提供 `best_pocket`/`can_contain` 等递归查询，允许“物品装在容器里，容器又装在另一个容器里”。`item_location`（`src/item_location.h:48-237`）用 `type`（character/map/vehicle/container）和路径来定位嵌套物品；`active_item_cache::item_reference` 还保存 `parent*` 与 `pocket_chain`（`src/active_item_cache.h:18-50`）以便在嵌套容器中直接定位食物/尸体并处理腐烂。`item_factory` 的 `MIGRATION` 迁移则需处理 contents/variant 等字段（`src/item_factory.cpp:4674-4835`）。

设计洞察：把“容器”做成递归数据模型让玩法表现力极强（车辆储物、冰箱、弹药盒、背包套包），但带来 O(嵌套深度) 的查询成本、路径失效风险与序列化复杂度。对自研 WorldBox-like，若只需要资源计数（木材、食物、矿石），不应照搬此模型；若要做“可搬运/可装载的实体道具”，可复用三层：物品静态定义（itype）+ 运行时物品（含 contents）+ 位置句柄（item_location），并限制嵌套深度（如最多 2 层）以简化存档与 UI。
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
| 新存档兼容 | `MIGRATION` / `vpart_migration` / 版本分支 | `src/item_factory.cpp:4674-4835`、`src/savegame_json.cpp` |
| 新模组 | `data/mods/<id>/modinfo.json` + 数据；`mod_interactions` 供后置覆盖 | `src/game_io.cpp:507-545`、`src/mod_manager.cpp:183-263` |



### 7.4 解耦机制对照与测试影响

| 维度 | 数据驱动解耦 | 多态/插件解耦 | 全局单例耦合 |
|---|---|---|---|
| 典型机制 | `generic_factory` + JSON + `copy-from`；EOC 事件 | `activity_actor` + 注册表；行为树 oracle 表；mapgen 工厂 | `g->`、`get_map()`、`MAPBUFFER`、`overmap_buffer` |
| 扩展成本 | 低（只改数据；但要遵守目录顺序/字段审计） | 中（加 C++ 类/谓词 + JSON + 注册） | 低但风险高（直接改全局状态） |
| 调试/测试 | 数据加载报错明确；但跨模组组合难复现 | 单元可测 actor/谓词；但依赖游戏上下文 | 测试需构造全局状态；并行困难 |
| 主要风险 | 字段拼写/覆盖/依赖循环；数据规模膨胀 | 双轨遗留；注册表遗漏；行为与执行器边界模糊 | 状态污染、隐式顺序依赖、读取/写入跨系统难追踪 |

`[归纳]` CDDA 的解耦并非通过严格分层，而是通过“**把变化最多的东西（内容与数值）外置到 JSON，把变化最少的东西（坐标系、更新循环）固化**”实现的。测试策略也对应：`tests/` 更擅长测试纯函数、数据加载与序列化，而非全系统集成；`check_mod_data` 是对模组组合的折中检查。自研项目可保留这一思路，但建议从第一天起减少全局单例，至少把地图、时间、随机数、数据工厂放进显式 `World`/`SimContext` 对象以便测试与并行。
## 8. 性能优化、并发与 GPU

### 8.1 单线程模拟与有限的并发

源码检索显示模拟主体是**单线程**：`std::thread` 主要出现在音频播放（`src/sounds.cpp:1440` 附近）与 SDL/平台层；`std::atomic` 主要用于 flexbuffer JSON 统计/第三方与 SDL；没有线程池、并行 ECS 系统或任务窃取调度，也没有 GPU 计算路径。`src/cata_allocator.cpp` 在非 sanitizer 构建下使用 snmalloc 并接入 `SDL_SetMemoryFunctions`（`[自述]` 见源码注释/README）以减少分配开销。这种选择让确定性、存档与共享状态简单，但放弃了多核扩展。

### 8.2 已被源码证实的优化手段

1. **空间切片与懒加载**：现实气泡固定 11×11 submap ×21 层（`src/map_scale_constants.h:11-51`）；`map::shift` 只搬边缘并加载新边缘（`src/map.cpp:915-1042`）；`map::loadn` 按 2×2 检查完整性并只生成缺失 OMT（`:1133-1247`）；`MAPBUFFER` 懒反序列化（`src/mapbuffer.cpp:114-138`）；uniform submap 不落盘（`src/submap.h:293-295`）。
2. **缓存与脏标记**：`level_cache` 集中所有光照/FOV/可见性缓存，带 generation 与脏位图（`src/level_cache.h:135-165`）；`build_map_cache` 仅对输入或光源集合变化的层重建（`src/map_cache.cpp:209`）；`update_visibility_cache` 比较 generation（`:82`）；`seen_cache`、`skew_vision_cache`（100,000 项 LRU，`src/map_visibility.cpp:213-330`）；空闲缓存池（`src/map_cache.cpp:55-67`）。
3. **光照分块缓冲**：12×12 块缓冲把 92,160 条射线降到 7,680 条（`src/lightmap.cpp:864-865`）；3×3 模糊代替逐格复杂扩散；`fastexp` 近似。
4. **活动物品时间片**：按 `processing_speed` 分桶并每回合只取 `size()/speed` 条轮转（`src/active_item_cache.h:83-90`、`src/active_item_cache.cpp:115-142`）；`map::process_items` 仅处理 `submaps_with_active_items`（`src/map_items.cpp:1102-1270`）。
5. **宏观摘要与代理**：`map_data_summary` 24×24 可通行位图 + 写时复制（`src/overmap_map_data_cache.h:32-49`）；horde 四桶索引（`src/horde_map.h:39-51`）与轻量代理（`src/horde_entity.h:18-45`）；`mongroup` 群体代替逐怪物。
6. **声音聚类与气味停更**：`cluster_sounds` 限制种子数并聚合（`src/sounds.cpp:374-471`）；`scent_map::update` 在 1000 回合无变化后停更（`src/scent_map.cpp:169-260`）；气味场为 2D 且 Z 半径 1（`src/scent_map.h:21`）。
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



### 8.5 两组“该做/不该照抄”的取舍对照

**对照一：活动物品的“按速度分桶轮转” vs “每回合全量检查”**
- 该做：在物品数量可能上万、且大多数物品不需要每回合处理时，采用 `processing_speed` 分桶 + 每回合取 `ceil(size/speed)` 条轮转（`src/active_item_cache.h:83-90`、`src/active_item_cache.cpp:115-142`、`src/item.cpp:4225-4241`）。它的代价是处理精度离散（食物腐烂按 600 回合检查一次，若期间被取走/吃掉需要增量缓存能安全失效），收益是把每回合物品处理量压到常量级。
- 不该照抄：如果物品数量少或状态变化需要精确到 1 秒（例如多人实时同步中的冷却计时），分桶轮转会让玩家观察到“延迟 10 分钟才腐烂”的怪现象；此时应使用事件优先队列（按下次到期时间 pop）而非固定频率轮转。CDDA 的 `get_for_processing` 是“固定预算轮转”，不是按到期时间优先，这是性能与精度的明确取舍。

**对照二：地图缓存“粗粒度整层重建” vs “细粒度事件增量”**
- 该做：地图透明/光照/视野/可见性集中在 `level_cache`，用 generation 比对与脏位图触发整层或按层重建（`src/level_cache.h:135-165`、`src/map_cache.cpp:82-209`），并用 12×12 块缓冲减少光源射线（`src/lightmap.cpp:864-865`）。简单、可证明、易调试；在典型场景（少量光源、静态墙体）足够快。
- 不该照抄：若自研引擎中地图变化频繁（大量火、爆炸、移动载具灯）且层很大，整层重建会造成帧时间尖峰；应升级为按区块（chunk）脏标记 + 光线/视野局部重算，或者把光照放到 GPU。CDDA 的 `pad=16` 寻路包围盒、`scent_map` 1000 回合停更、`horde_entity` 内存 TODO 都说明它在“实现复杂度 vs 精度/性能”上一贯倾向先保证可运行，后补优化；自研项目若对实时性要求更高，不能照搬这种“先粗后精”的默认值，而应在架构中预留可配置的精度/LOD 档位。
## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档范围与格式

`game::save`（`src/game_io.cpp:734` 起）统一编排：`save_factions_missions_npcs`（`:571`）、`save_dimension_data`（`:579`）、`save_maps`（`:586`，含 `this.save`、`overmap_buffer.save`、`MAPBUFFER.save`）、`save_player_data`（`:601`）与 uistate/world 保存列表。`game::serialize_json`（`src/savegame.cpp:96-160`）以 JSON 写出 `# version`、turn、debug_mode、calendar_start、dimension_prefix、map 位置、scent RLE、active monsters、player、EOC、全局变量、消息、unique NPC；`overmap::serialize`（`src/savegame.cpp:1271` 起）写出地形 RLE、map_data 可通行位图（占位符跳过）、region、怪物群、城市、河流等，`unserialize`（`:443-560` 起）按顺序读回并对无效 `oter_id` 用 `oter_omt_obsolete` 兜底；`mapbuffer::save_quad`（`src/mapbuffer.cpp:233`）保存 submap，支持 zzip 压缩。`zzip` 采用追加式 zstd 帧 + flexbuffer footer，支持字典与 `compact_to`（`src/zzip.h`、`src/mapbuffer.cpp` 引用），适合频繁追加保存。

### 9.2 版本迁移的三条路径

1. **存档头版本 + 读取分支**：`savegame_version=40`（`src/savegame.cpp:84`）；`savegame_json.cpp` 用 `savegame_loading_version` 的 `<=31`、`<=28`、`<36`、`<40`、`<=38` 分支读取旧结构（如 `:3251`、`:3375`、`:3552` 一带），写入永远是最新格式。
2. **数据 ID 迁移表**：物品 `item_factory.cpp:4674-4835` 的 `MIGRATION`、`migrate_id`、`migrate_item/apply_migration`（迁移 flags/charges/contents/variant/vars）；载具部件 `vpart_migration`（`src/veh_type.h:575-597`）支持旧 ID → 新 ID + 变体 + 补充工具；overmap 地形有 `migrate_oter_ids` 与 `oter_omt_obsolete`。`doc/OBSOLETION_AND_MIGRATION.md` 列出物品、载具部件、生化插件、特质、怪物、配方、地形、陷阱、字段、overmap 地形/特殊地点、对话变量、动作、弹药、法术、身体部位等迁移规范，迁移数据放在 `data/json/obsoletion_and_migration_0.I/0.J/0.K` 等目录。
3. **遗留加载器/旧结构桩**：`savegame_json.cpp` 的旧制作数据 `load_legacy_craft_data`、旧物品反序列化、旧效果/变量前缀修正、旧地形记忆等仅在版本闸门下运行。

### 9.3 数据驱动加载与校验链路

- **加载入口**：`game::load_world_modfiles`（`src/game_io.cpp:507-545`）去重 `active_mod_order`，要求 core 模组，加载所有模组主数据，再对已加载模组加载 `mod_interactions`，最后 `DynamicDataLoader::finalize_loaded_data`（`src/init.cpp:806`）。
- **目录顺序**：`find_file_if_bfs`（`src/filesystem.cpp:321-365`）广度优先、同层字典序；`data/json/LOADING_ORDER.md` 明确根文件先于子目录，依赖深度编码进目录层级。
- **分派与延迟**：`load_object` 按 `"type"` 分派（`src/init.cpp:151`），`load_all_from_json` 兼容对象/数组（`:625`）；`load_deferred` 反复重试延迟项并检测循环依赖（`:186`）。
- **finalize 与 check**：`finalize_loaded_data` 是按类型手工排序的 finalize 列表（`:806` 起）；`check_consistency` 在加载后统一检查（`:955` 起）；`generic_factory::finalize` 处理 deferred、清空 abstracts 并调用对象 finalize（`src/generic_factory.h:418-429`）。
- **严格字段审计**：`flexbuffer_json.cpp:249-285` 的 `report_unvisited` 用访问位图报告未读成员（`//`、`//~` 注释豁免），使拼写错误的字段直接暴露。
- **模组管理**：`mod_manager.cpp:183-263` 加载模组目录与用户目录、构建依赖树、检查重复 ID/非法 `#`/依赖/冲突/core/obsolete/路径；`game::check_mod_data`（`src/game_io.cpp:129-216`）逐模组加载、finalize、校验，供测试/CI 使用。
- **测试与工具**：`tests/` 278 个 `.cpp`（Catch2）、`doc/c++/TESTING.md`；`tools/json_tools`（keys.py/values.py/lister.py）、`tools/dialogue_validator.py`、`tools/format`、`src/chkjson`、`tools/clang-tidy-plugin`；`doc/JSON_STYLE.md`、`JSON_TOOLS.md`、`JSON_INHERITANCE.md`、`MOD_COMPATIBILITY.md`。`data/json/LOADING_ORDER.md` 说明加载顺序原则。

### 9.4 确定性、快照与回放

- 单线程、全局 RNG、存档保存实体与地图状态，意味着读档后行为大体可复现，但本次阅读没有发现完整 RNG 状态序列化或输入回放记录；`[推断]` 读档后若继续随机事件，结果未必与读档前一致（除非 RNG 种子与消耗顺序也保存）。“快照”就是存档本身，没有独立的事件溯源/回放系统。用于调试的 `debug_mode` 与 `rng_set_engine_seed`（`src/main.cpp:900`）在存档/启动中体现。
- 随机性管理：全局 RNG 在单线程模拟中广泛使用；噪声生成以全局坐标 + seed 保证跨 overmap 连续性（`src/overmap_noise.cpp:10-46`）；`[推断]` WorldBox 式多线程模拟若要确定性，需每区块/每实体 RNG 分类账。



### 9.5 模组兼容与数据演进的实际边界

`mod_manager` 在刷新时检查重复 ID、依赖缺失、冲突、core/obsolete 与路径合法性（`src/mod_manager.cpp:183-263`）；`game::load_world_modfiles` 去重 `active_mod_order`、要求 core 模组、先加载主数据、后加载 `mod_interactions`（`src/game_io.cpp:507-545`），再 `finalize_loaded_data`（`src/init.cpp:806`）。`doc/MOD_COMPATIBILITY.md` 与 `doc/OBSOLETION_AND_MIGRATION.md` 说明了模组升级的推荐路径。`[推断]` 这套机制能防止“加载顺序错误导致 ID 未定义”，但不能防止两个模组修改同一对象同一字段造成的语义冲突——那由加载顺序（后加载覆盖先加载）与 `mod_interactions` 的后置覆盖决定，冲突检测有限。数据迁移同样如此：`MIGRATION` 解决旧 ID 的改名，无法解决旧字段语义变化；结构变化只能走 `savegame_json.cpp` 的版本分支。

对自研游戏，若计划支持 Mod，建议把“**数据版本**”与“**存档版本**”分开：数据内容版本用于迁移旧 Mod/旧存档中的 ID，存档版本用于结构；并给每次加载输出“对象来源（核心/某模组/交互）”清单，便于排错。CDDA 没有在对象上完整保留来源链（只有 `src` 模组来源列表，如 `visitable`/`mod_tracker::assign_src`），排查覆盖冲突较费劲。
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



### 10.4 表现层与模拟耦合的实际例子

`do_turn` 的输入循环在 `ui_manager::redraw()` 之后等待 `handle_action`（`src/do_turn.cpp:676-708`），这意味着 UI 绘制与输入处理发生在模拟回合的中段：玩家按下移动键前半回合地图已更新、怪物已行动；输入后进入下一回合再重新构建缓存。`cata_tiles::draw`（`src/cata_tiles.cpp:591-700`）读取 `level_cache` 的光照/可见性缓存与 `map_memory` 的地图记忆，若缓存 generation 没有正确更新，玩家会看到旧视野/旧光照——表现层问题实际是模拟层标脏契约的问题。`[推断]` 这种“渲染是模拟状态的纯函数”是好设计点：只要缓存与状态一致，ASCII 与 SDL tiles 两套后端都能复用；但单线程下 UI 阻塞时模拟停止，无法做“UI 打开时的实时世界”。若自研游戏要求实时背景模拟，需要将模拟与渲染/输入分离到不同线程或用时间片。
## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 每条：机制 — 为什么 — 落地要点 — 来源锚点 — 适配代价。按 Must / Should / Nice 分组；“值得抄”不等于“照搬全部代码”。

### 11.1 Must（第一阶段就应具备）

1. **固定粒度的空间切片 + 活跃窗口 + 宏观摘要**
   - 为什么：WorldBox 式大世界不能全图逐格模拟；固定尺寸让 chunk 数据结构与加载边界简单，活跃窗口给出明确性能上限。
   - 落地要点：定义 `Tile → Chunk (如 12×12) → OMT (2×2 chunks) → Region/Overmap`；活跃窗口以观察中心取固定半径；离屏块保存摘要（可通行/生物群系/归属）与变更日志；窗口移动只加载新边缘并 `catch_up`。来源：`src/map_scale_constants.h:11-51`、`src/map.cpp:915-1042`、`:1133-1247`、`src/overmap_map_data_cache.h:32-49`。代价：多套坐标与转换；离线细节精度下降。
2. **统一数据定义工厂 + 继承 + 延迟解析 + 校验**
   - 为什么：WorldBox 的种族/生物群系/建筑/物品/事件/法术数量会爆炸，必须数据驱动；继承与覆盖让 Mod/主题包可行。
   - 落地要点：`Factory<T>{list, id→index, abstracts, deferred}`；`copy-from`/`abstract`；`extend/delete/relative/proportional`（至少实现 extend/delete）；加载后 `finalize` 与 `check`；未读字段审计；目录深度定义加载顺序或使用显式依赖。来源：`src/generic_factory.h:139-584`、`src/init.cpp:151-955`、`src/flexbuffer_json.cpp:249-285`。代价：加载器复杂度与编译/启动时间；小项目可先不做 extend/delete。
3. **时间片/分频调度与有界行动循环**
   - 为什么：数万实体不可能每帧全更新；行动点式回合统一了速度与耗时；无界循环会导致卡死。
   - 落地要点：每 tick 只推进 `next_tick <= now` 的实体（时间轮）；或保留回合 + 移动力但设每帧预算与子循环 guard；长动作按 TIME/SPEED 计费；每个子循环设最大迭代次数与降级。来源：`src/do_turn.cpp:278-428`、`src/calendar.h:165-290`、`src/active_item_cache.h:53-100`、`src/active_item_cache.cpp:115-142`。代价：时间轮需要处理取消/重排；移动力模型需设计单位速度。
4. **可序列化的长动作框架**
   - 为什么：建造、训练、迁徙、研究等天然跨 tick 且需存档恢复；通用壳 + 多态逻辑可避免字段膨胀。
   - 落地要点：`Activity{type, progress, impl}`；`impl` 实现 `start/tick/finish/cancel/serialize`；持久化类型名与进度；前置条件在开始与关键步骤重验；取消时不静默完成。来源：`src/activity_actor.h:18-162`、`src/activity_type.h`、`src/player_activity.cpp:206`、`src/activity_actor.cpp:15905`。代价：每个动作需序列化注册与测试。
5. **存档版本化与 ID 迁移表**
   - 为什么：一旦有玩家存档，破坏性升级代价极高；ID 改名与字段语义变化要用不同机制。
   - 落地要点：文件头写 `schema_version`；写入只有最新格式；读取保留有限旧版本分支；`old_id → new_id` 数据表；迁移测试用旧档金样。来源：`src/savegame.cpp:84-160`、`:220`、`src/item_factory.cpp:4674-4835`、`src/veh_type.h:575-597`。代价：旧分支与测试长期维护；Mod 数据迁移需额外约定。
6. **分层 LOD 实体：代理 + 物化/反物化**
   - 为什么：离屏军队/商队/怪物潮若每单位保留完整对象，内存同屏外数量线性增长；WorldBox 尤其需要“远方事件仍在发生”。
   - 落地要点：`MacroEntity{pos, target, strength, type, moves}`；仅进入活跃窗口时物化为完整单位；离开时反物化，丢失字段需明确接受或压缩保存；宏观层按活动度分桶。来源：`src/horde_entity.h:18-45`、`src/horde_map.h:39-51`、`src/overmap.cpp:1559-1658`、`:1748-1805`。代价：两套表示的一致性与精度损失；需要剧情级事件日志时不足。

### 11.2 Should（中期增强）

1. **多级脏标记 + generation 缓存（光照/视野/热力/污染）**
   - 落地：按区块与层缓存，输入版本号变化才重建；共享池复用；修改路径统一标脏。来源 `src/level_cache.h:135-165`、`src/map_cache.cpp:82-209`。代价：漏标脏出现幽灵状态。
2. **光照/传播场的块缓冲与低模板卷积**
   - 落地：12×12 或 16×16 块聚合光源/源点；光射线或 BFS 扩散；3×3 模糊；气味/污染用两次 1D 求和 + 独立衰减 + 阻挡。来源 `src/lightmap.cpp:581-865`、`:1843-1932`、`src/scent_map.cpp:169-260`。代价：有近似与块边界；风向/3D 需扩展。
3. **宏观事件→微观信号的回馈（声音/信仰/声望→军队/怪物目标）**
   - 落地：事件先聚合（聚类/质心/功率），再转成宏观信号，按距离衰减更新代理兴趣/目的地。来源 `src/sounds.cpp:374-525`、`src/overmap.cpp:1748-1805`。代价：聚合丢失精确方向/个体；阈值难调。
4. **行为树 + 效用评分 + 谓词表混合 AI**
   - 落地：NPC/国家用 utility 在需求/职责/战争间排序；怪物用少量目标树 + 命令式执行；条件谓词注册表。来源 `src/behavior.h:24-98`、`src/behavior_strategy.cpp:26-85`、`src/behavior_oracle.cpp:40-89`、`data/json/npcs/npc_behavior.json`。代价：谓词增加需改代码；多目标后需数据化权重。
5. **分层 OR 需求模型与批量/助手乘数公式**
   - 落地：`Requirement = AND-of-OR`；匹配结果带状态；配方分步；批量折扣用线性/logistic 凸函数；工具/助手乘数外置。来源 `src/requirements.h:223-231`、`src/recipe.h:141-146`、`src/recipe.cpp:166-255`。代价：缓存可用性状态；数值平衡复杂。
6. **快慢分层的居民生理**
   - 落地：逐 tick 一阶收敛（体温/湿润/能量）；分钟级需求；日级健康/幸福均值；疾病概率由长期生活方式驱动。来源 `src/character_body.cpp:126-808`、`src/character_health.cpp:1262-1907`、`src/weather.h:32-47`。代价：公式众多；需要调试可视化，否则黑箱。
7. **多格复杂实体：原型蓝图 + 部件静态定义 + 运行时部件数组 + 活动结算**
   - 落地：载具/建筑/舰船可共享蓝图；安装/拆除走活动完成时一次性校验与消耗；缓存 mass/索引并显式 refresh。来源 `src/veh_type.h:275-569`、`src/vehicle.h:262,2377-2607`、`src/vehicle.cpp:1682,6853`、`src/activity_actor.cpp:12270`。代价：部件字段与物理经验公式多；小项目可简化物理。
8. **地图生成 mapgen JSON + 调色板 + 后处理 + 噪声**
   - 落地：噪声用全局坐标+seed 保证跨区域连续；城市/道路/特殊地点分阶段；地图模板 `copy-from`。来源 `src/overmap_noise.cpp:10-46`、`src/overmap.cpp:925-1052`、`data/json/mapgen`（918 文件）。代价：mapgen 解释器与验证器成本高；本次未精读 mapgen JSON 细节。

### 11.3 Nice（有余力再做）

1. **物品容器/口袋模型与路径句柄**：`item_location` + `item_contents`/`item_pocket` + `safe_reference`（`src/item_location.h:48-237`、`src/item_pocket.h`）。适合需要“物品可被装进任何东西”的沙盒，但复杂度高；WorldBox 可简化为资源堆栈 + 稳定引用。
2. **多维载具物理**：空气阻力、滚阻、打滑、冰面制动、载重、自动炮塔（`src/vehicle_move.cpp:120-160`、`:462-610`、`src/vehicle.cpp:6726-6768`）。世界观需要时再引入；先做移动速度/地形修正。
3. **结构化疾病/伤口部位与治疗**：`bp_wounds`、`bp_onhit_effect`、`effect`/`disease`（`src/bodypart.h:149-186`、`src/disease.h`）。WorldBox 可先抽象为健康状态条 + 状态效果。
4. **完整声音/SDL 音频**：这是表现层而非模拟核心；WorldBox 可先做无声或简单音效。

## 12. 避坑、失败教训与未竟之处

> 以下均来自仓库内真实证据（TODO/FIXME/HACK/注释/旧字段/性能注释），带触发条件与锚点。

1. **在宏观看角落常驻完整对象 → 内存与键体积恶化**
   - 证据：`horde_entity` 注释承认内存压力与键体积 TODO（`src/horde_entity.h:16-17,29-30,43`）；`horde_map.h:29-33` 的绝对坐标键优化 TODO；`horde_entity::monster_data` 用 `unique_ptr<monster>` 仅曾物化时存在（`src/horde_entity.h:18-45`）。
   - 触发条件：玩家远离后大量全状态怪物常驻 overmap，或同一 OMT 内多怪物导致嵌套 hash 膨胀。教训：代理与完整对象分离，代理字段最小化；大键用局部坐标/整数索引；四桶按活跃度分层。
2. **把新动作字段塞进公共 `player_activity` 结构**
   - 证据：`src/player_activity.h:54-73` 大量 deprecated 通用字段（index/position/name/targets/values/str_values/coords/coord_set/monsters/placement）；`:88` 旧构造函数 TODO；`player_activity.cpp` 与 `activity_handlers` 双轨。
   - 触发条件：只想快速支持一种新动作；一旦多动作共存，字段语义重叠、存档兼容与清理成本指数上升。教训：第一天就采用多态 actor + 序列化注册，不要往公共壳加字段；旧字段用显式弃用与迁移窗口清理。
3. **持久且共享的全局“临时”可变状态**
   - 证据：`weather_gen.cpp:120-330` 的 `get_weather_conditions` 注释承认临时覆盖全局 `weather_precise` 再恢复（“Until it's overhauled, we'll just hack…”）；`character_body.cpp` 保留 `/5` 与 `bugged_windchill` 历史单位混用；`scent_map` 无风且无变化 1000 回合停更（`src/scent_map.cpp:169-260`）。
   - 触发条件：多线程、重入、同时查询多种天气，或测试期望确定性。教训：不要用全局可变状态做“临时参数”；近似缓存必须可失效并记录精度契约；历史 bug 兼容应隔离在显式迁移层，不要渗透到新公式。
4. **在加载阶段只靠目录顺序与手工 finalize 顺序**
   - 证据：`data/json/LOADING_ORDER.md` 依赖目录深度；`src/filesystem.cpp:321-365` BFS；`src/init.cpp:806` 一长串手工 `finalize` 调用；`load_deferred` 需要循环依赖检测（`src/init.cpp:186`）。
   - 触发条件：新增数据类型、移动文件到子目录、跨类型引用尚未 finalize 的缓存。表现是“循环依赖”报错或读到未初始化数据，且难以一眼看出。教训：优先显式依赖/两遍解析或至少自动生成 finalize 依赖图；目录约定必须有工具检查；延迟队列要统计重试次数暴露病态依赖。
5. **寻路包围盒过小 / 缓存标脏漏掉**
   - 证据：`src/pathfinding.cpp:503-740` 中 `pad=16` 注释“Should be much bigger - low value makes pathfinders dumb!”；`pathfinding_cache` 的 `dirty/dirty_points`（`src/pathfinding.h`）要求改动通知；`level_cache` 多 generation 与 `ensure_scene_caches`/`build_map_cache` 要求所有修改路径标脏（`src/level_cache.h:135-165`、`src/map_cache.cpp:82-209`）。
   - 触发条件：目标在包围盒外被拒绝、地图变化后视野/光照未刷新、submap 被缓存引用却删除。教训：寻路的失败日志要记录 ABORT 原因（源码已有 `ABORTED max_length` 调试，见 `route_with_grab`）；所有地图写接口统一标脏；删除缓存对象前检查引用计数或弱引用。
6. **主线程无界循环导致卡死**
   - 证据：`process_npc_turn` 9 回合无移动记日志、10 回合 `reboot()`/昏迷（`src/do_turn.cpp:278-328`）；怪物循环 `while(moves>0 && turns<10)`（`:332-428`）；活动/玩家输入循环可能长时间等待（`:657-708`）。`sounds::cluster_sounds` 专门限制种子数 `max(min(N,10), log(N))` 防组合爆炸（`src/sounds.cpp:374-471`）。
   - 触发条件：AI 卡在障碍、超高速单位、手动输入阻塞。教训：每一个“while 有移动力”都应有迭代上限与降级状态；批量信号聚合做上限或采样。
7. **未读字段 / 无效 ID 静默丢失**
   - 证据：`flexbuffer_json.cpp:249-285` 的 `report_unvisited` 是为了抓未读字段；`generic_factory.h` 大量 `allow_omitted_members()` 放行（如 `:264`、`:802`、`:849`、`:873`、`:913`、`:1594` 等）；`overmap` 反序列化用 `oter_omt_obsolete` 兜底（`src/savegame.cpp:443-560` 起）。
   - 触发条件：字段拼写错误/改名后 JSON 仍留旧字段/加载器漏读。教训：加载器必须审计未读字段；放行需可审计；ID 无效处理要打日志并可查。
8. **旧式 `mapbuffer` 原始指针与生命周期纪律**
   - 证据：`mapbuffer.h:51-52` 旧原始指针重载注释“不要再使用”；`mapbuffer.h:82-84` 警告删除在用 submap 会崩溃；`map.cpp:915-1042` 中车辆缓存重建注释抱怨代价。
   - 触发条件：长期持有 `submap*` 跨越卸载/删除、在 `shift` 中遗漏缓存失效。教训：用句柄/弱引用/稳定 ID；卸载前断言无活跃引用；缓存重建尽量惰性而非每次 shift。
9. **遗留双轨与巨型文件导致的维护成本**
   - 证据：`activity_handlers` 旧动作处理器与 actor 双轨；`player_activity.h:88` TODO 删除旧构造；`activity_actor.cpp` 16,074 行、`activity_actor_definitions.h` 4,548 行、`character.cpp` 8,596 行、`game.cpp` 11,690 行；`src/` 1,629 处 TODO/FIXME/HACK/workaround/deprecated 命中（不含 third-party）。
   - 触发条件：持续在单文件追加功能、旧路径未设退出条件。教训：新架构必须配迁移路径、弃用注解与退出标准；大文件按领域拆分；每个 TODO 要指定触发重访的条件（CDDA 自己也常说 “TODO: ...” 但难清）。
10. **“通用类 + 硬编码特例”杂糅导致行为难预测**
    - 证据：怪物 `monster_goals.json` 仅 3 个目标、oracle 仅 5 个谓词，但 `monster::plan/move` 仍有大量硬编码逻辑（`src/monmove.cpp:558-1260`）；`update_bodytemp` 近 400 行分支与多个经验修正（`src/character_body.cpp:418-808`）；`gain_moves` 把速度、环境、连接载具、自动炮塔混在一处（`src/vehicle.cpp:6726-6768`）。
    - 触发条件：Mod 作者期望改 JSON 即生效，实际行为仍由 C++ 决定；数值平衡只能改代码。教训：对可调规则给出明确“数据/代码边界表”；经验公式集中配置；避免让“数据目标”仅是装饰。

### 12.1 “不要照抄”清单

- 不要把全部世界对象放进全局可变单例并让玩法代码直接 `get_map()`（难测试、难并行）。至少用依赖注入或显式上下文。
- 不要在没有未读字段审计与一致性检查时上线 `copy-from` 数据驱动；否则静默覆盖会让你怀疑人生。
- 不要用每秒全量重建 FOV/光照/热力；先做脏标记与分块，再谈更细优化。
- 不要照搬 CDDA 的 `player_activity` 固定大字段；直接用多态动作对象。
- 不要在没有存档版本号时发布可保存的沙盒；版本分支比事后逆推容易。
- 不要把离屏实体完整常驻；代理 + 物化是更稳的默认值，除非世界规模极小。
- 不要相信“只有 3 个 JSON 目标就代表怪物 AI 全是数据驱动”；读 C++ 的 `plan/move` 才知道真相。



### 12.2 更多带锚点的风险点

- **声音传播没有对所有声源做聚类后的精确方向**：`cluster_sounds` 以质心代表一簇声音（`src/sounds.cpp:374-471`），当怪物需要“朝具体枪声方向走”时只能得到簇中心；触发条件是同一回合大量声源或声源相互靠近。自研时若 AI 依赖声音方向，应保留最大声源/最近声源或每个簇的方向向量。
- **气味场是 2D 且无风**：`scent_array` 为 11×11 submap 的二维数组、`SCENT_MAP_Z_REACH=1`（`src/scent_map.h:21`），`scent_map::update` 无风向项并在 1000 回合无变化后停更（`src/scent_map.cpp:169-260`）。触发条件是玩家依赖“上风口/下风口”潜行或跨层追踪：CDDA 的气味模拟无法满足，且长时间不动后场会冻结。教训：若要做风向/污染扩散，需把场设计成带平流项的 3D 或分层 2D 场，并明确停更条件与重激活。
- **载具缓存重建成本被源码点名**：`map::shift` 注释“building the cache is not free, why are we doing this?”与 `refresh/refresh_active_item_cache`（`src/vehicle.cpp:6836,6853`）表明车辆部件/缓存每次 shift/restore 都可能被重建；触发条件是大规模载具/频繁跨块。自研时车辆状态应通过空间索引增量维护，避免每次区块切换全量重算。
- **旧式 raw pointer 接口与“删除在用 submap 会崩溃”**：`src/mapbuffer.h:51-52` 的旧原始指针重载注释“不要再使用”；`src/mapbuffer.h:82-84` 警告删除在用 submap 可能导致崩溃；`horde_entity` 的 `monster_data` 在物化/反物化时需移动所有权（`src/horde_entity.h:18-45`）。触发条件是缓存对象在外部仍被持有时被卸载/删除。教训：跨层边界对象必须用句柄/引用计数/稳定 ID，并在删除路径加断言或 debug 检查；不要依赖“调用者不会留着指针”的口头约定。
- **`mapgen` 与 mapgen JSON 的规模与校验负担**：`data/json/mapgen` 有 918 个文件（约 14MB），`src/mapgen.cpp` 中 TODO 数量不少（本次检索到 32 处）；大量模板/调色板/后处理规则意味着数据错误很难靠人工审查发现。触发条件是新增地形或大改 mapgen 模板；教训是像 CDDA 一样把 mapgen 纳入加载期 check 与测试（`chkjson`、`check_consistency`），并为模板提供最小可运行的样例。
## 13. 关键源码导读路径

1. `src/main.cpp:872-900` — `run_game_loop` / `main` / 主循环唯一入口；看 CLI 种子与 `while(!g->do_turn())`。
2. `src/do_turn.cpp:537-885` — `game::do_turn` 全流程；标出各系统顺序、分频与活动/输入循环。
3. `src/do_turn.cpp:278-428` — NPC/怪物回合循环与防死循环保护。
4. `src/map_scale_constants.h:11-51` — 所有空间尺度常量；先读它再读地图。
5. `src/submap.h:62-92,293-308` — SoA `maptile_soa`、uniform 懒分配、活动物品缓存。
6. `src/mapbuffer.h:62-92` 与 `src/mapbuffer.cpp:114-365` — submap 缓存、quad 文件、按需反序列化、保存。
7. `src/map.cpp:915-1042,1133-1247,1253` — `shift/loadn/actualize` 三件套；理解气泡滑动的全部开销。
8. `src/level_cache.h:30-196` 与 `src/map_cache.cpp:82-209` — 多级缓存、generation、光源按层标脏。
9. `src/lightmap.h:45-56` 与 `src/lightmap.cpp:581-865,1391,1843-1932` — 光照公式、分块射线、阴影投射。
10. `src/overmap.cpp:925-1052,1443-1472,1559-1658,1748-1805,3444-3560` — 世界生成、mongroup 漂移、horde 物化、信号兴趣、刷怪。
11. `src/overmapbuffer.cpp:101-124,703-726,2133-2235` — overmap 缓存加载、每日/每回合宏观推进、怪物物化/反物化。
12. `src/horde_entity.h:18-45` 与 `src/horde_map.h:39-51` — 轻量代理与四桶索引；读注释里的 TODO。
13. `src/active_item_cache.h:53-100` 与 `src/item.cpp:4225-4241`、`src/map_items.cpp:1102-1270` — 活动物品按速度分桶与轮转。
14. `src/item_location.h:48-237` 与 `src/item.h:3571-3753` — 可序列化句柄与物品字段。
15. `src/generic_factory.h:139-584,948-1019` — 数据工厂、版本缓存、继承/延迟、extend/delete。
16. `src/init.cpp:151-186,523-625,806-955` 与 `src/filesystem.cpp:321-365` — 加载分派、BFS、finalize、check。
17. `src/activity_actor.h:18-162`、`src/activity_actor_definitions.h:2199-2244`、`src/activity_actor.cpp:7043,12270,15905` — 长动作多态与制作/装车结算。
18. `src/behavior.h:24-98`、`src/behavior_strategy.cpp:26-85`、`src/behavior_oracle.cpp:40-89`、`src/monmove.cpp:558-1260,1658-1750` — 行为树 + oracle + 怪物计划/移动。
19. `src/pathfinding.h:22-213` 与 `src/pathfinding.cpp:252-740,933` — 寻路标志、快速直线、A*、拖车专用搜索。
20. `src/character_body.cpp:126-808`、`src/character_health.cpp:1262-1907`、`src/weather.h:32-47` — 体温/湿润/需求/疾病/健康。
21. `src/recipe.cpp:166-255` 与 `src/requirements.h:223-231` — 批量时间公式与 OR 需求。
22. `src/vehicle_move.cpp:120-160,462-610` 与 `src/vehicle.cpp:1682,6726-6768` — 载具物理与安装/增益。
23. `src/savegame.cpp:84-160,220,443-560,1271`、`src/game_io.cpp:507-545,571-601,734`、`src/savegame_json.cpp` 版本分支 — 存档与迁移。
24. `src/ui_manager.cpp:370-470`、`src/cata_tiles.cpp:591-700`、`src/handle_action.cpp:3183` — UI 失效重绘、瓦片绘制、输入分派。
25. `src/sounds.cpp:323-525`、`src/scent_map.cpp:169-260` — 声音聚类/信号与气味扩散。

## 14. 局限与未验证项

- **未运行代码**：没有构建、启动或 profiler 实测；性能讨论来自源码结构、缓存设计、注释中的数字（如射线数对比、保存成本注释）与经验；未验证实际 CPU/内存瓶颈排序。
- **未精读的大子系统**：`npcmove.cpp`（8,369 行）、`game.cpp`（11,690 行）、`iuse.cpp`（9,099 行）、`activity_actor.cpp` 除关键函数外的分支、`mapgen.cpp` 与 918 个 mapgen JSON、`overmap_city.cpp`、对话系统/任务完整逻辑、EOC 解释器、物品 pocket 递归规则、载具碰撞与所有 vpart 效果、怪物 `plan` 后半段（集群/破坏/攻击）、所有模组数据。REPORT 中相关结论是建立在已读核心函数与调用关系上的局部结论。
- **版本漂移**：行号基于单一快照 commit；大文件的行号区间仅核对了函数起始与关键行，区间内未逐行引用；若用户对照不同版本，需重新定位符号。
- **文档与代码不一致处**：`LOADING_ORDER.md` 与 `find_file_if_bfs` 的顺序原则一致，但模组 `mod_interactions` 与用户数据目录叠加时的具体先后依赖 `load_world_modfiles` 与 `mod_manager` 全路径，未对所有模组做端到端加载验证；`doc/OBSOLETION_AND_MIGRATION.md` 的迁移清单与具体 JSON 条目只抽样核对。
- **统计口径**：文件数、扩展名、JSON 类型计数用 `find`/`wc`/`rg` 统计，可能包含测试数据、注释/字符串中的 `"type"`、重复定义与占位；核心源码行数 639,683 是排除 `src/third-party` 的 `.cpp/.h` 总和。总文件 10,548 为非 `.git` 文件数。
- **推断标记**：§2.2 的系统执行顺序“原因”、§3.2 噪声连续性的设计意图、§5.5 经济/文明缺失判断、§8.3 瓶颈排序、§9.4 RNG 存档推断、§10.3 无网络层判断等均为 `[推断]`/`[归纳]`，非源码明示。
- **未验证清单**：详见 `APPENDIX.md` §G，含 10 项待核验条目。
- **无关/未读目录**：`gfx/`、`lang/`、`android/`、`build-*`、`CMakeModules/`、`msvc-full-features/`、`pch/`、`utilities/`、`doxygen_doc/`、`lgtm/` 未精读，仅确认存在与职责；第三方库未读。



### 14.1 未验证项的锚点与复核方式

- **“无网络/多人层”**：通过全仓库 `rg` 未发现网络同步/服务器架构，主要证据是 `src/main.cpp` 的本地入口与 `run_game_loop` 单机循环（`src/main.cpp:872-900`）、存档/UI/RNG 均为本地状态；但仍可能存在于未读的 Mod 或工具目录，标为 `[推断]`。
- **“无 GPU/SIMD 计算”**：仅在已读的渲染/地图/AI 文件中未见 GPU 计算；`cata_tiles` 是 CPU 绘制瓦片（`src/cata_tiles.cpp:591-700`），线程只在音频等少数位置（`src/sounds.cpp:1440` 附近）。未审计全部第三方库。
- **“RNG 未完整保存”**：已读 `serialize_json`（`src/savegame.cpp:96-160`）、`savegame_json.cpp` 的版本迁移片段与 `main` 的 `rng_set_engine_seed`（`src/main.cpp:900` 起），未见 RNG 引擎状态序列化；但未对存档相关所有文件做全量搜索，标为 `[推断]`。
- **文档与代码可能漂移**：`data/json/LOADING_ORDER.md`（`:1`）与 `src/filesystem.cpp:321-365` 的 BFS 原则一致，但加载器还合并了 core 数据、模组、用户目录与 `mod_interactions`（`src/game_io.cpp:507-545`），完整顺序应以代码为准；`doc/OVERMAP.md`、`doc/REGION_SETTINGS.md`、`doc/MAPGEN.md` 仅部分核读，未逐条对照代码。
- **数据计数偏差**：`data/json` 的 JSON 类型计数由 `rg` 统计 `"type"` 字面量，可能把注释/嵌套字段/字符串中的同形文本计入；文件数用 `find` 统计，未排除空文件/归档。复核可用 `tools/json_tools` 或 `src/chkjson`，本次未运行仓库脚本。
## 15. 架构自测：十个必须能回答的问题

### (1) 入口到第一帧模拟的完整调用链？

`main`（`src/main.cpp:900`）解析参数、设随机种子（`rng_set_engine_seed`）与加载配置/数据后调用 `run_game_loop`（`src/main.cpp:872`），循环执行 `while( !g->do_turn() ) {}`（`src/main.cpp:884`）。`game::do_turn`（`src/do_turn.cpp:537`）开始一回合：`calendar::turn += 1_turns`（`:554`）→ 天气缓存清空、定时事件、任务 `mission::process_all`（`:575`）→ 每日/每回合 overmap 更新 → `u.update_body`（`:610-613`）→ `weather.update_weather`（`:623-626`）→ 光照重置/标脏 → `u.process_activity`（`:633-634`）→ 输入循环 `handle_action`（`:687`、`src/handle_action.cpp:3183`）→ 气味/缓存/载具/字段/物品/爆炸 → `sounds::process_sounds`（`:781-785`）→ `m.build_map_cache(levz, true)`（`:786-792`）→ `monmove()`（`:793-797`）→ 玩家 `u.process_turn` 与生理（`:809-847`）。“第一帧”在 CDDA 中并没有独立渲染帧；渲染由输入循环前后的 `ui_manager::redraw`/`cata_tiles::draw`（`src/do_turn.cpp:676-680`、`src/cata_tiles.cpp:591-700`）完成。

### (2) 一次 tick/step 的状态变化顺序与系统依赖？

一回合（1 秒）顺序固定写在 `do_turn.cpp:537-885`：天气/光照（影响视野/感知）→ 任务与宏观 overmap（每日/每回合，独立于微观）→ 玩家活动（玩家行动在怪物前生效）→ 玩家输入/动作（可改变地图、移动）→ 气味、地板缓存 → 载具、字段、物品、爆炸（改变地图状态）→ 声音处理（基于本回合声音事件）→ 地图缓存重建（`build_map_cache`，必须在怪物 `plan/move` 读可见性之前）→ 怪物 `monmove()`（读取最新地图/光照/声音/气味）→ 玩家 `process_turn` 与体温/湿润/morale 结算。依赖链要点：**地图修改（动作/物品/爆炸）→ 重新标脏并 `build_map_cache` → 怪物感知/行动**；**声音事件在本回合产生后于 `process_sounds` 传播并通知怪物/horde**；**天气/光照缓存必须在光图前更新**。活动物品处理在 `do_turn` 中间按 `map::process_items` 分频进行（`src/map_items.cpp:1102-1270`）。

### (3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

数据优先：在 `data/json/`（或模组目录）添加 JSON 对象，指定 `"type"`（如 `ITEM`、`MONSTER`、`recipe`、`construction`、`mapgen`、`terrain`、`vehicle_part`、`effect_on_condition` 等）。加载时 `DynamicDataLoader::load_object`（`src/init.cpp:151`）按类型分派到对应 `string_id<T>::load` → `generic_factory<T>::load` → `handle_inheritance` 处理 `copy-from`/`abstract`，缺失依赖进 `deferred`，`finalize_loaded_data`（`src/init.cpp:806`）中按类型 finalize，`check_consistency`（`:955`）校验；文件顺序由 `find_file_if_bfs`（`src/filesystem.cpp:321-365`）按目录深度 BFS 决定；模组主体先加载、`mod_interactions` 后加载（`src/game_io.cpp:507-545`）。**需要改 C++ 的情况**：新 `"type"` 需要注册 loader、工厂、finalize/check；新长动作继承 `activity_actor` 并加入 `deserialize_functions`（`src/activity_actor.cpp:15905`）；新 AI 谓词加入 `behavior_oracle`（`src/behavior_oracle.cpp:40-89`）；新字段需要在对应 `T::load` 与 `check` 中读取；新存档状态需要版本/迁移。

### (4) 典型智能体从感知到行动/完成任务的完整决策链？

以怪物为例：`monmove()` 在 `do_turn` 中为每个怪物执行 `process_turn()` 加移动力（`src/creature.cpp:496-505`）→ 在 `moves>0` 循环中 `monster::plan()`（`src/monmove.cpp:558` 起）用 `sees`（`src/creature.cpp:605-780`）与 `seen_cache` 感知，结合威胁评分、愤怒/恐惧/士气、可达性 `creature_tracker::for_each_reachable`（带节流）选出目标/逃跑/游荡 → `monster::move()`（`src/monmove.cpp:976-1260`）先执行行为树目标（`behavior.h` 节点与 `behavior_oracle` 谓词，如 SPLIT/ABSORB_ITEMS/EAT_CROP）或特殊技能，再走 `here.route` A*（`src/pathfinding.cpp:503-740`；失败用 `straight_route`；无目标用 `scent_move` `src/monmove.cpp:1658-1750`）→ 执行移动/攻击 → `process_triggers()`。NPC 则由 `process_npc_turn`（`src/do_turn.cpp:278-328`）驱动，目标由行为树 `npc_decision` 回退到 `npc_priorities` utility 评分（`data/json/npcs/npc_behavior.json`、`behavior_oracle.cpp:40-89`）。玩家任务由 `mission::process_all/process`（`src/mission.cpp:190`、`:856`）每日/周期检查条件并在完成时发奖/切换步骤。

### (5) 实体如何存储、索引、查找、销毁？

- **玩家/NPC/怪物**：对象由 `game`/`creature_tracker` 管理（`src/creature_tracker.h`）；在气泡内 `creature_tracker` 按位置索引，`g->all_monsters()` 供回合遍历；怪物离开气泡由 `despawn_nonlocal_monsters`（`src/game.cpp` 约 `:10454-10467`）→ `overmapbuffer::despawn_monster`（`src/overmapbuffer.cpp:2197`）转成 horde/群体；进入气泡由 `overmap::move_hordes`（`src/overmap.cpp:1559-1658`）或 `overmapbuffer::spawn_monster`（`:2133`）物化。
- **物品**：静态 `itype` 在 `generic_factory<itype>`；运行时 `item` 存于 submap 的 `cata::colony<item>`、角色/容器、车辆 `vehicle_part::items` 等；通过 `item_location`（`src/item_location.h:48-237`）或 `safe_reference` 引用；地图物品通过 `active_item_cache`（`src/active_item_cache.h:53-100`）索引；销毁由容器移除/腐烂/用尽触发，句柄失效。
- **地图**：submap 在 `MAPBUFFER` 的 `std::map<tripoint_abs_sm, unique_ptr<submap>>` 中（`src/mapbuffer.h:92`），`lookup_submap` 按需加载（`src/mapbuffer.cpp:114-138`）；overmap 通过 `overmapbuffer::get` 按 `point_abs_om` 缓存（`src/overmapbuffer.cpp:101-124`）；OMT 元数据在 `overmap::layer[21]`。
- **载具**：`submap::vehicles` 与 map 的 `level_cache` 车辆列表；`vehicle_prototype` 蓝图共享。删除/缓存警告见 `src/mapbuffer.h:82-84`。
- **查找**：ID 查询走工厂 `string_id` 缓存（`src/generic_factory.h:167-182`）；creature 查询走 `creature_tracker`；物品查询用 `map::i_at`/句柄；overmap 用坐标索引。

### (6) 寻路/空间查询怎么做、复杂度与缓存？

`map::route`（`src/pathfinding.cpp:503-740`）先 `straight_route`（`:252`）检查直线有无特殊地形标记；否则在输入与目标外扩 16 格的包围盒内做 A*，8 邻域 + 楼梯竖直边，对角代价额外 +1，`extra_cost = pass_cost + avoid_cost`（陷阱/危险场 500、尖锐地形不可通行），启发式 `2*rl_dist`，超 `max_dist` 直接返回空；复杂度约 O(包围盒内可探索节点 log N)，受 `max_length` 与包围盒限制。`pathfinding_cache`（`src/pathfinding.h`）把每格特殊标记缓存在 `special` 数组，带 `dirty/dirty_points` 增量失效。`route_with_grab`（`:933`）把 `(pos, grab_dir)` 并入状态空间（9 方向）拖一格载具，多格载具不支持。空间查询：`map::sees` 用 100,000 项 `skew_vision_cache` LRU（`src/map_visibility.cpp:213-330`）；`creature_tracker` 按区域/阵营可达性缓存（`src/creature_tracker.h`）；怪物可达性查询按 `max_turns_for_rate_limiting=1800` 节流（`src/monmove.cpp:558` 起）。气味/声音等传播场有各自网格缓存（`src/scent_map.h`、`src/sounds.cpp:374-525`）。

### (7) 世界如何生成、随机性/种子如何管理？

overmap 生成入口 `overmap::generate`（`src/overmap.cpp:925-1052`）：相邻 overmap 连接 → 城市度/森林度 → 河流/湖泊/海洋/森林/沼泽/沟壑 → 修河 → 公路 → 城市与公路/城市构建 → 森林小径 → 道路/铁路 → 特殊地点 → 收尾与子 overmap 递归。`overmap_noise.cpp:10-46` 的森林/洪泛/湖泊/海洋噪声使用**全局坐标 + seed** 的多倍频组合（平方/立方/四次方），保证边界连续。`overmapbuffer::get`（`src/overmapbuffer.cpp:101-124`）读档或生成并 `populate()`，再修 mongroup/NPC。地图块生成由 `map::loadn` 在缺失 2×2 submap 时触发 `generate`（`src/map.cpp:1133-1247`），具体模板由 918 个 mapgen JSON 等驱动。随机性：`main` 读取 CLI 种子并 `rng_set_engine_seed`（`src/main.cpp:900` 起）；全局 RNG 用于战斗/战利品/天气/生成等，单线程下按执行顺序消耗；overmap 噪声自身带 seed 参数。本次未发现 RNG 状态保存到存档或每区域独立 RNG 分类账；`[推断]` 读档恢复随机序列需额外保存 RNG 状态/种子与消耗顺序。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

覆盖：全局 `game` 状态（版本、时间、debug、日历起点、维度前缀、地图位置、气味 RLE、活动怪物、玩家、EOC、全局变量、消息、唯一 NPC）（`src/savegame.cpp:96-160`）；派系/任务/NPC（`save_factions_missions_npcs`）、维度数据、地图（当前 map、overmap_buffer、MAPBUFFER quad 文件，支持 zzip；`src/game_io.cpp:571-601`、`:734`；`src/mapbuffer.cpp:233`）；overmap 地形 RLE、地图数据可通行位图、区域、怪物群、城市、河流等（`src/savegame.cpp:1271` 起）。一致性：写入顺序与读取顺序严格对应；`savegame_version=40`，读档先检查版本并按 `savegame_loading_version` 分支迁移（`src/savegame_json.cpp` 中 `<=31/<=28/<36/<=38/<40`，如 `:3251`、`:3375`、`:3552`）；物品 `MIGRATION` 与 `item_factory.cpp:4674-4835` 的 `migrate_id/migrate_item/apply_migration`、载具 `vpart_migration`（`src/veh_type.h:575-597`）、overmap 无效地形 `oter_omt_obsolete`（`src/savegame.cpp:443-560` 起）。一致性靠逻辑顺序、活动物品/车辆缓存重建、`map::actualize` 离线补算、uniform submap 重新生成；没有事务/校验和或存档后验证报告（本次阅读未发现），部分旧数据可能仅在读档路径修正，若漏迁移会出现无效 ID/占位地形。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

源码与注释指向：光照/FOV 每回合重建（`map_cache.cpp:209`、`level_cache.h:135-165`、`lightmap.cpp:864-865`）；大量怪物 `plan/move` 与 A*（`monmove.cpp:558-1260`、`pathfinding.cpp:503-740`）；活动物品处理（`active_item_cache.cpp:115-142`、`item.cpp:4225-4241`、`map_items.cpp:1102-1270`）；宏观 horde/overmap 批处理（`overmap.cpp:1559-1658` TODO 提到节流；`horde_entity.h` 内存压力 TODO）；存档 submap/overmap 序列化（`mapbuffer.cpp` 注释提到文件存在检查占约 70% 保存成本）；UI/瓦片绘制（`ui_manager.cpp:370-470` 局部重绘、`cata_tiles.cpp:591-700` 裁剪）。作者手段：空间切片与懒加载（`map.cpp:915-1247`、`mapbuffer.cpp:114-365`）；缓存与脏标记 generation（`level_cache.h:135-165`、`map_cache.cpp:82-209`）；光源 12×12 块缓冲（`lightmap.cpp:864-865`）；活动物品按速度分桶轮转（`active_item_cache.h:83-90`）；声音聚类（`sounds.cpp:374-471`）；气味 2D/停更（`scent_map.cpp:169-260`）；宏观位图与代理（`overmap_map_data_cache.h:32-49`、`horde_entity.h:18-45`）；flexbuffer 解析缓存（`flexbuffer_cache.h`）；空闲缓存池（`map_cache.cpp:55-67`）；`cata_timer` 性能计时（`perf.h`、`do_turn.cpp` 多处）；单线程避免锁与竞争。未实测，故不知各热点实际占比。

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

- **纯数据层**：新增物品、怪物、配方、建筑/建造、地形、地图生成模板、EOC 事件、对话、载具部件等，只需在 `data/json/` 或模组目录添加 JSON 并遵守 `copy-from`/加载顺序；不需要改 C++（`src/generic_factory.h:139-584`、`src/init.cpp:151`）。
- **行为/长动作**：新“上帝技能/法则”若为瞬时效果可用 EOC 或 `iuse`/动作处理器；若是持续进程（如“降下神罚持续 N 回合”“迁移整座城市”），新增 `activity_actor` 子类并注册 `deserialize_functions`（`src/activity_actor.h:18-162`、`src/activity_actor.cpp:15905`），或新增 `activity_type` 元数据。
- **地图/世界改变**：调用 `map` 的公开修改 API（`set_ter`/`furn_set`/`add_field`/`spawn_creature` 等）会走脏标记与缓存；跨气泡改变需用 overmap/mapbuffer API，不要直接持有 submap 指针；大范围改造可通过 `mapgen` 或 overmap 编辑工具。
- **AI 扩展**：给怪物/ NPC 新目标，优先在 JSON 行为树添加节点并用已有 `behavior_oracle` 谓词；若需新条件，在 `behavior_oracle.cpp:40-89` 注册谓词与评分函数，或在 `monster::plan`/`move`（`src/monmove.cpp:558-1260`）加专门分支（侵入较大）。
- **UI/交互**：通过 `handle_action`（`src/handle_action.cpp:3183`）添加动作或在 `action.cpp` 扩展动作枚举与键位；新面板用 `ui_adaptor`（`src/ui_manager.cpp:370-470`）。上帝模式的“点击地图施法”可复用鼠标目标选择与 `map` 修改 API。
- **存档兼容**：任何新状态必须同时更新 `serialize_json`/`unserialize` 与版本号/迁移（`src/savegame.cpp:84-160`、`:220`、`src/savegame_json.cpp` 版本分支）。
- **风险提示**：`do_turn` 顺序是隐式依赖，新系统要选对插入点；若改变离屏世界，必须同时理解 overmap/horde 代理与 `map::actualize` 的离线补算；全局单例使“沙盒模式/上帝模式”容易通过 `g->` 访问，但也容易破坏状态一致性（记得标脏缓存与验证 ID）。
