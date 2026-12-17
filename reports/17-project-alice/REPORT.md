# 17-project-alice 深度调研报告：Project Alice

> 说明：本报告只读 `repos/17-project-alice`。路径均相对该目录。推断性结论标注 `[推断]` 或 `[归纳]`。本仓库为浅克隆，`git rev-list --count HEAD` 仅 1 条记录，无法从提交历史还原演进过程，因此凡涉及"为何如此演化"的判断都只能依据源码注释、docs 与 devlog。

## 0. 元信息与仓库速览

- 项目 / 仓库：Project Alice（`https://github.com/schombert/Project-Alice`），本地 `repos/17-project-alice`，commit `54f1003e2720ecd09144eccc2465008f06bf4e78`（提交时间 `2026-12-13T16:58:12-08:00`，浅克隆）。
- 定位自述：`README.md:3` 写明"Project Alice is a continuation / rewrite of the Open V2 codebase (an open source 'retro clone' of Victoria 2)"；`docs/about.md:31` 明确原则——先尽可能贴紧《维多利亚 2》机制，只有大地图地球仪等极少数 QoL 例外，等 1.0 完成后再做实验。
- 许可证：GPLv3（`LICENSE:1-2`；`docs/about.md:18-21` 说明代码沿用 open v2 的 GPL3，美术资产另议）。
- 规模统计（排除 `.git`）：1510 个文件、约 302MB；顶层目录 `src/` 111MB（639 个文件）、`libs/` 88MB（`LLVM-C.dll` 约 90.6MB、`luajit.dll`）、`docs/` 53MB、`assets/` 50MB。扩展名统计：`.png` 305、`.hpp` 259、`.cpp` 191、`.h` 139、`.md` 127、`.csv` 110、`.glsl` 34。`src/` 下 `*.cpp/*.hpp` 共 398,052 行（含 vendored `random123`、`zstd`、`lunasvg`、`scripting/llvm-c` 等约 4.8 万行；自研主体约 35 万行，其中 `src/gui` 一项 14.4 万行）。
- 文档规模：`docs/rules.md` 1850 行（作者对 Vic2 规则逐条逆向的游戏规则笔记）、`docs/triggers.md` 1255 行（触发器字节码与全量 opcode 表）、`docs/extensions.md` 925 行（Mod 扩展）、另有 `docs/features/*.md` 的 US 验收卡与 20 余篇 2023-03 至 2024-06 devlog、`v1.2.3` changelog（含 `ProvinceTiles.md`）。
- 成熟度判读：活跃开发、可运行的完整重制。v1.2.2/v1.2.3 changelog 列出大量系统重做（经济、劳动力、省界面），`docs/project_alice_modders_suggestions.md:15-38` 给出 GFM、HPM、TGC 等 20 余个 Vic2 Mod 的"可运行/打补丁可运行"兼容表；非半成品演示。核心玩法即《维多利亚 2》的大战略模拟：全球市场—工厂—POP—外交战争—殖民—改革—事件脚本。
- 核心工程卖点（本报告重点）：(1) 用自研外部库 DataContainer + 自写 schema `src/gamestate/dcon_generated.txt` 承载全量世界状态，生成统一的 SoA 字段与 `dcon::*_id` 强类型句柄；(2) 用 `ve::fp_vector` 把标量逻辑写成"标量/向量双态"模板（`src/economy/adaptive_ve.hpp`），再对省/市场/国家/POP 做 SIMD + `globally` 按市场/国并行；(3) 把 Vic2 脚本语言编译为 16 位字节码（触发器/效果），并在 Windows 上把高频 POP 吸引力公式经 FIF 中间表示 JIT 成原生函数（LLVM ORC LLJIT）；(4) 多人采用"全体客户端同跑模拟 + 主机广播命令 + 日期推进锁步 + 校验和 OOS 检测"的 lockstep；(5) 存档由"手写定长段 + DataContainer schema 驱动段"组成，Zstd 压缩。

## 1. 项目定位与架构总览

**设计目标**：在保持与 Vic2 数据文件、Mod 生态兼容的前提下，替换原生闭源引擎。`docs/about.md:28-31` 描述了取舍：宁可先复刻怪癖也不提前改良；`docs/project_alice_modders_suggestions.md:1-13` 列出已知 Mod 痛点，`docs/extensions.md` 则是为可 Mod 性加的新语言特性（比较运算符、`if/else`、lambda 事件、scripted triggers、新 defines 等）。

**顶层目录职责**（基于目录结构与文件职责归纳）：

| 目录 | 职责 | 代表锚点 |
|---|---|---|
| `src/gamestate/` | 全局状态 `sys::state`、主循环、命令、序列化、修正(modifier)、通知 | `system_state.hpp:750`、`system_state.cpp:5701`、`commands.cpp:42`、`serialization.cpp:1280`、`modifiers.cpp:989` |
| `src/economy/` | 市场/价格/生产/就业/POP/建设/贸易路线/政府库存/省高级建筑 | `economy.cpp:2923`、`demographics.cpp:2139`、`trade_network.cpp:95`、`construction.cpp:1181` |
| `src/provinces/`、`src/map/` | 省关系图、连通域、寻路；地图渲染与省份邻接构建 | `province.cpp:101`、`province_templates.hpp:174`、`map_data_loading.cpp:592` |
| `src/military/` | 陆军/海军/战斗/围城/移动/将领/CB/和约 | `military.cpp:8044`、`:9066`、`:9490` |
| `src/nations/`、`src/culture/` | 国家、排名、大国、势力范围、危机、殖民点；政治/选举/科技/叛乱 | `nations.cpp:2504`、`politics.cpp:766`、`rebels.cpp:1032`、`culture.cpp:1104` |
| `src/ai/` | 规则+效用数值的 AI（决策、建设、外交、战争、战役策略） | `ai.cpp:33`、`ai_war.cpp:198`、`ai_campaign.cpp:10` |
| `src/logistics/` | 补给路线与政府库存运输（Alice 1.0 新系统） | `logistics.cpp:1969` |
| `src/parsing/`、`src/scripting/`、`src/gamerule/` | Vic2 脚本解析（生成式 parser）、触发器/效果字节码、FIF+LLVM JIT、Lua 桥 | `parsers.cpp`、`triggers.cpp:5914`、`effects.cpp:5550`、`fif.hpp:47`、`events.cpp:523` |
| `src/gui/`、`src/graphics/`、`src/text/`、`src/window/` | 渲染、字体/本地化、OpenGL 封装、UI 控件与模板 | `system_state.cpp:745`、`system_state.hpp:934` |
| `src/network/` | 多人 lockstep、握手、存档流、OOS | `network.cpp:2299`、`commands.cpp:6130` |
| `src/random123/`、`src/zstd/`、`src/lunasvg/`、`src/scripting/llvm*`、`src/scripting/luajit/`、`src/scripting/llvm-c/` | vendored 随机数/压缩/SVG/LLVM-C/LuaJIT | `CMakeLists.txt:475-489` |
| `dependencies/`、`ParserGenerator/`、`FifInterfaceGenerator/`、`Launcher/`、`SaveEditor/`、`DbgAlice/`、`tests/` | 外部依赖 FetchContent、代码生成器、启动器与存档编辑器、调试、Catch2 测试 | `dependencies/DataContainerGenerator/CMakeLists.txt:3-11`、`CMakeLists.txt:618-650` |

**模块依赖方向**：`common_types`（句柄/容器/日期/数学）← `gamestate`（核心状态与循环）← 各模拟子系统（economy/military/nations/culture/ai/logistics/provinces）← `parsing`/`scripting` 与 `gui`/`map`；`main.cpp` 采用 unity build，把几乎所有 `.cpp` 直接 `#include` 进一个翻译单元（`src/main.cpp:6-117`），并用 `#ifndef INCREMENTAL` 控制；`docs/parser_generator.md:5-11` 回忆了从模板黑魔到代码生成器的历史原因之一就是编译时间。

**外部核心库**：DataContainer 不是仓库内代码，而是 CMake `FetchContent` 从 `https://github.com/schombert/DataContainer` 拉取（`dependencies/DataContainerGenerator/CMakeLists.txt:3-11`）；构建时运行 `DCONGENERATOR`、`DCONINTERFACEGEN`、`DataContainer-Lua`、`DataContainer_OOS_Reporter` 四类生成器，分别从 `dcon_generated.txt` 生成 C++ 容器、FIF 接口、Lua 绑定与 OOS 报告器（`CMakeLists.txt:618-650`）。这解释了为何仓库里找不到 `dcon_generated.hpp`：它属于生成物。

**一次典型运行的数据流/控制流**（文字版，详见 §2 与 APPENDIX D）：

1. `state::on_scenario_load()` 载入场景、Lua 环境，并在 Windows 上启动 LLVM JIT 线程编译 POP 吸引力函数（`src/gamestate/system_state.cpp:4300`、`:4352-4442`）。
2. UI 线程把玩家操作打包成 `command::command_data`：`add_to_command_queue()` → 单机 `singleplayer_commands.try_push()`，联机入客户端/主机的 `ConcurrentQueue`（`src/gamestate/commands.cpp:42-96`）。
3. 独立游戏循环线程 `state::game_loop()` 先 `execute_pending_commands()`（`commands.cpp:8384`），再按速度表决定是否调用 `single_game_tick()`（`system_state.cpp:5701-5750`）。
4. `single_game_tick()` 推进日期并顺序调度：并行 POP 人口计算→主 `parallel_invoke`（15 项常规更新、经济日更、建设、战斗、排名、外交、AI、事件、周/月/年历更新）→Lua 日钩子→写自动存档（`system_state.cpp:4937-5570`）。
5. 每 tick 末 `game_state_updated.store(true)`，UI 线程 `state::render()` 用 `exchange(false)` 取旗标后刷新控件/地图网格（`system_state.cpp:745-770`、`system_state.hpp:941`）。
6. 联机时命令经 `command::advance_tick` 由主机广播，各端执行 `execute_advance_tick()` 后对比 `get_mp_state_checksum()`（`commands.cpp:6120-6165`、`system_state.cpp:5617-5627`）。

## 2. 核心模拟循环与时间调度

**主循环与倍速**：`game_loop()` 定义 5 档速度表（速度 1—4 分别 2000/750/250/125ms，速度 5 为不封顶），数值可被 defines `alice_speed_1..4` 覆盖（`system_state.cpp:5702-5712`、`defines.hpp:663-666`）。暂停或 `internally_paused`/`enforced_pause` 时每 15ms `sleep`（`system_state.cpp:5731-5732`）；非主机分支用 `speed >= 5 || ms_count >= game_speed[speed]` 门控 tick（`:5736`）；主机模式改发 `command::advance_tick` 并广播（`:5738-5739`），客户端在 `send_and_receive_commands` 里等命令（`network.cpp:2299`）。`actual_game_speed`、`ui_pause` 是 `std::atomic`，`game_state_updated` 等旗标是跨线程信号，详见 `system_state.hpp:941-953` 与 `docs/game_loop_basics.md:5-10,11-24`。

**固定步长**：游戏时间单位是"天"（`current_date += 1`，`system_state.cpp:4940`），无子日步长；所有模拟在每天一次的 `single_game_tick()` 中完成。`sys::date` 与 `is_playable_date` 检查越界后切结束场景（`:4943-4947`）。

**单日执行顺序（含原因）**：

| 阶段 | 位置 | 内容与理由 |
|---|---|---|
| 人口季度性月更 | `system_state.cpp:4957-5118` | 7 个缓冲区并行 `update_ideologies/issues/type_changes/assimilation/internal_migration/colonial_migration/immigration`，每个按 `(day+偏移) % days_in_month` 分摊到每天；随后并行"应用"（意识形态、议题、好战性、觉醒度、增长）与清空迁移桶；最后**串行**应用会新增 POP 的类型变更/同化/迁移（`:5088-5118`） |
| 主并行块 | `system_state.cpp:5135-5502` | `concurrency::parallel_invoke(主逻辑, alt 人口再生)`：主逻辑内先 `parallel_for(0,15)` 跑 15 项互不依赖的小更新（`:5137-5195`），再顺序跑有数据依赖的环节 |
| 经济日更 | `system_state.cpp:5200` | `economy::daily_update(*this,false,1.f,0)`，内部再做多轮并行（见 §5） |
| 补给与建设 | `:5207-5211` | `logistics::update_supply_routes_daily` → `advance_constructions_progress` → `resolve_constructions` |
| 军事 | `:5196-5227` | 损耗、移动（须早于补给路线）、陆/海战、围城；组织恢复、修船被 `parallel_invoke` 分三路（`:5214-5224`） |
| 宏观日更 | `:5229-5249` | 动员、殖民、CB、科研、工业/军事分、排名、大国、影响力、危机、选举 |
| AI 与事件 | `:5252-5263` | 若 `alice_eval_ai_mil_everyday != 0` 每日跑军事 AI 防守/进攻/舰船；决策 `ai::take_ai_decisions`；`event::update_events` |
| 周更 | `:5266-5271` | `current_date % 7 == 6` 调 `sys::update_modifier_effects`（重建国家级/省级修正袋） |
| 月更（按 `ymd_date.day` 1..31 分摊） | `:5274-5413` | 1 日发月点数与清理工厂；3 日将领月更与 AI 加战争目标；5 日运动/叛乱派系；8 日陆军月损耗；10 日犯罪与政府库存；15 日发明发现；18/19 日 AI 建设与预算；22 日改革；23 日文明化与宣战；26 日和谈；28 日叛乱起义检查；31 日 CB 伪造与执政党等 |
| 年更（1 月 1 日） | `:5417-5430` | 重算上议院、AI 影响力优先级、生成海贸路线、重算市场距离 |
| 季度/年度脉冲事件 | `:5434-5482` | 月份 3/6/9/12 触发 `on_quarterly_pulse`，10 月 `on_yearly_pulse` |
| 收尾 | `:5485-5495` | AI 单位 tick、战役策略、GC、黑旗状态、连通域与缓存值刷新 |
| 单人 alt 人口并行 | `:5498-5510` | `demographics::alt_regenerate_from_pop_data_daily` 与主逻辑同时跑，之后 `nation_swap_demographics_demographics_alt` 等原子互换（单机专属；联机在 `:5128-5129` 走串行回退） |
| Lua 与存档 | `:5514-5569` | 逐个 `lua_on_daily_tick` 回调；按用户设置日/月/年自动存档 |

**为什么这样排**：注释明确写出依赖关系，如"unit movement update should happen before supply routes update"（`:5197`）；排名依赖工业/军事实分、大国依赖排名、影响力依赖大国（`:5236-5246` 的注释链）；建设进度在职业/产出之后结算、月更项故意摊到 1—31 日以削峰。`[归纳]` 整个调度器是"硬编码的阶段表"，优先保证确定性与可读顺序，而非通用任务图。

**离屏/后台模拟**：除单人 alt 人口线程外，还有 `std::thread` 日志线程（`system_state.cpp:5689-5699`）、LLVM 触发编译线程（`:4354` 起）、以及 `ui_cached_data` 所说的独立线程重 UI 更新（`system_state.hpp:934` 注释）。事件队列：`pending_*` 待玩家选择事件超时后自动执行选项 0（`docs/game_loop_basics.md` 与 `events.cpp:638-704`），`future_*` 延迟事件在 `update_future_events` 中以 `alice_max_event_iterations`（默认 8，`defines.hpp:680`）上限迭代触发（`events.cpp:479-521`）。事件的随机触发则按 `(current_date & 31)` 对 32 个块交错扫描（`events.cpp:523-636`），见 §8。

## 3. 世界生成与环境模拟

**结论先行**：Project Alice **不是程序化世界生成器**，也不做地形/气候/侵蚀的细胞自动机；它直接加载《维多利亚 2》的地图与场景资产，把像素图转成省份 ID 网格和邻接图，环境只以"省份修饰符 + 生命值(life_rating) + RGO"的静态形式参与模拟。这是复刻型项目与《WorldBox》式"可生成/可塑世界"的根本差异。

1. **底图加载**：`map_data_loading.cpp` 用自写 BMP 解析器读 `terrain.bmp`/`rivers.bmp`，用 `stb_image` 优先读 `alice_provinces.png`/`alice_terrain.png`/`alice_rivers.png`，不存在时回退 `provinces.png`/`provinces.bmp`/`terrain.png`/`rivers.png`（`src/map/map_data_loading.cpp:362-368`、`:592-606`、`:620-647`）。省份图按图例颜色映射为 `province_id_map`（窗口尺寸不足时在上下补水，`:546-580`），并用每省像素的中位地形算出 `median_terrain_type`（`:475-509`）。
2. **省份图与邻接**：邻接关系存在 DataContainer 的 `province_adjacency`（`storage_type{ compactable } size{ 28000 }`，`dcon_generated.txt:1996-2040`），含两省 `multiple{2}` 复合键、`distance`/`distance_km`、`type` 位标志、`used_supply_throughput`。位标志含义见 `docs/the_map.md:37-60`：`state_bit/national_bit/coastal_bit/impassible_bit/non_adjacent_bit/river_crossing_bit`（海路、运河、不可通行在加载 `adjacencies.csv` 时置位）。`docs/the_map.md:37-75` 还警告：省间距离要调 `acos`，必须用项目自研且跨平台一致的数学函数，不能直接调系统库。
3. **连通域与"海外省"**：`province::update_connected_regions`（`src/provinces/province.cpp:101-200`）仅在 `adjacency_data_out_of_date` 时执行两次洪水填充：一次在"同属一个国家且非沿海、非不可通行"的陆省间扩散，生成 `connected_region_id` 并在跨国相邻时创建 `nation_adjacency`；另一次只沿海岸省扩散生成 `connected_coast_id`。`is_overseas` 用"首都与省不同洲且 `connected_region_id` 不同"（`province_templates.hpp:7-12`），这就是 Vic2 的"海外"判定；`update_connected_regions` 同时让失效的战争目标作废（`province.cpp:156-158`）。
4. **距离与寻路**：相邻省距离直接读关系字段（`province.cpp:2439-2446`），点到点用球面直线 `direct_distance`（`:2450-2466`）；路径统一走模板化的 A* `make_path_to_prov<HeuristicModifier>`（`src/provinces/province_templates.hpp:174-330`），启发式系数从 0.25（精确、慢）到 1.0（快、近似）——贸易/补给用 0.25 或 0.5，AI 用 1.0（`province.cpp:2676,2717,2758,2831` 等）。A* 用 `static thread_local std::vector` 开表和 `tagged_vector<path_node_heuristic>` 做 per-province 缓存，`memset` 清零以免跨次污染（`province_templates.hpp:197-203`）。`make_land_trade_path` 还把铁路（相邻两省都有铁路距离减半，再按较小等级每级减 3%）、过河、湖泊计入代价（`province.cpp:2726-2769`）。
5. **环境参数如何进入模拟**：省对象里 `terrain/climate/continent` 都是 `modifier_id` 外键，`life_rating` 是 `uint8_t`（`dcon_generated.txt:1490-1500`），另有 `is_colonial`、`has_major_river`、`has_minor_river`、`rgo`、`building_level` 等位域/小数组。人口增长按 `life_rating` 计算：`(min(40, life_rating*(1+省修正))-MIN_LIFE_RATING_FOR_GROWTH)*LIFE_RATING_GROWTH_BONUS+BASE_POPGROWTH`（逆向说明见 `docs/rules.md:353-357`，实现见 `province::effective_life_rating_growth`）。`[推断]` 该游戏不存在"地形创造/改造"玩法（`change_terrain` 仅为 Mod 效果，见 `docs/extensions.md:39-113`），所以环境模拟主要是静态数据+事件改写。
6. **海运/贸易网络是唯一"生成式"结构**：`trade_network::generate_sea_trade_routes`（`src/economy/trade_network.cpp:294-...`）每年年初根据各海岸连通域人口、海军基地、铁路重算市场吞吐与海贸距离（`recalculate_markets_distance`，`:95-200`），用硬编码常数（如 `world_pop_1836=245'494'464`、`london_to_ny=3500`、`CLASSIFIER_BIG=500'000`，`:44-51`）构造候选评分，属于"用启发式常数稳定化"的工程手法，不是物理网络生成。

## 4. 实体、AI 与任务系统

**实体表示**：没有类继承体系，也没有 ECS 的 handle+component；实体是 schema 里的"表"，句柄是生成器生成的 `dcon::nation_id/province_id/pop_id/...`（`dcon_generated.txt` 定义 `make_index` 与 `object`）。访问有两档：原始 id 走 `state.world.*_get_*` 的 SoA getter/setter，更易用的是 `fatten(state.world, id)` 得到的"胖句柄"，可直接 `get_life_rating()`/`get_nation_from_province_ownership()`（`docs/accessing_data.md:5-9,9-23`）。无效句柄为假值，可 `if(id)` 判空（`docs/accessing_data.md:19-21,152-158`）。

- `pop` 是 `compactable`（容量 300000，`dcon_generated.txt:6207-6210`）：删除时底层会把后面元素前移以保持紧凑，因此**不能跨天保存 pop_id**；UI 需同时保存所在省+文化+宗教+类型，并在收到 update 后重新查找（`docs/accessing_data.md:99-101`）。这是用"数据紧凑度"换"句柄稳定性"的典型 DOD 取舍。
- 关系表：`pop_location`（pop 端 unique、province 端 many + `index_storage{array}`，`dcon_generated.txt:6296-6312`）、`province_ownership`/`province_control`（`dcon_generated.txt:5686-5710`）、`factory_location`（`:5669`）、`diplomatic_relation`（`multiple{2}` + `composite_key{diplomatic_pair}`，`:5393` 附近）、`local_market`（market 与 state_instance 一对一，`:5334-5350`）。

**AI 总体范式**：规则驱动 + 数值效用 + 触发式脚本评估，没有行为树/GOAP。`ai::take_ai_decisions`（`src/ai/ai.cpp:33-100`）把 `decision` 表按 32 块交错扫描，对每个非玩家且存在的国家用 `trigger::evaluate` 向量化求 `potential/allow/ai_will_do`，收集 `<decision,nation>` 到 `concurrency::combinable`，合并后按（nation, decision）排序以保证确定性，再逐个 `command::can_take_decision`→`nations::take_decision`。这里刻意把"筛选（并行）"与"执行（串行排序）"分离。

- **战役策略**：`ai::update_ai_campaign_strategy` 每 100 天（`v % 100 == 0`）按几何与邻国数给国家贴 `naval/militant/industrious` 标签：非殖民省沿海占比 > 0.5 且 省数/邻国数 ≥ 3 → `naval`；大国或邻国 ≥ 4 → `militant`；否则 `industrious`（`src/ai/ai_campaign.cpp:10-50`）。`update_ai_general_status` 用`上次战败 4 年内安全系数 1.8，否则 1.2`判断受威胁并选宿敌（`:52-115`）。
- **军队目标规模**：`calculate_desired_army_size` 从基数 10 个团起，受受威胁×1.25、在战×1.5、`militant`×1.25/其他×0.75、未来叛军有无×0.9/1.1 影响，再叠加最强邻国（排除盟友、同势力、且兵力 < 自己 10 倍）现有团数（`src/ai/ai_campaign_values.cpp:19-80`）。
- **军事 AI 动作集**：`docs/ai.md:57-76` 与 `ai.cpp` 对应——`distribute_guards`（给闲置军队分配驻防省，`ai.cpp:1013`）、`move_idle_guards`（`:1197`）、`gather_to_battle`（`:1361`）、`assign_targets`（`:1723`）、`make_attacks/make_defense`（`:1942-1959`，并行 over nations）、`update_naval_transport`（`:1303`）、`new_units_and_merging`（`:2390`）、`general_ai_unit_tick`（`:2494`）。`docs/ai.md:263` 说明 `daily_cleanup` 清空合并产生的空军队，从而让"按国家并行合并"安全。
- **战争与外交 AI**：`ai_war.cpp` 有 `probability_of_winning`（`:152`）、`utility_of_offensive_war`（`:198`）、`utility_of_nation/state`（`:274-316`）、`update_cb_fabrication`（`:1573`）、`add_wargoals`（`:1893`）、`make_peace_offers`（`:1922`）、`will_accept_peace_offer`（`:2114`）、`make_war_decs`（`:2193`）；`ai_alliances.cpp`/`ai_influence.cpp`/`ai_economy.cpp` 分别负责结盟、影响力动作与建设预算（如 `update_ai_econ_construction` `ai_economy.cpp:373`、`update_budget` `:750`）。
- **"任务系统"（Battleplanner/Army Group）**：应用层自动化不是通用任务队列，而是 `automated_army_group` 对象（`dcon_generated.txt:2127`）挂教会/防御/渡口/围城订单；枚举 `army_group_regiment_status`（move_to_target/move_to_port/standby/await_transport/is_transported/disembark/embark）与 `army_group_regiment_task`（idle/gather_at_hq/defend_position/siege）定义在 `constants_dcon.hpp:22-40`；调度在 `state::new_army_group`（`system_state.cpp:5752`）、`army_group_update_tasks`（`:6190`）、`army_group_distribute_tasks`（`:6259`）、`army_group_update_regiment_status`（`:6523`）。玩家文档见 `docs/automation.md:5-27`。
- **寻路与空间索引**：空间上无网格空间索引，只有省邻接图；寻路统一 A*（见 §3），`thread_local` 缓冲使 UI 线程与模拟线程可各自安全调用（`province_templates.hpp:197-203`）。军队按省移动、按"到达日期"推进（`military.cpp:9066-9200`），没有连续坐标空间。

## 5. 宏观系统

### 5.1 市场、价格与货币（Alice 1.0 经济核心）

Alice 已把 Vic2 的"全国市场+全球池"重构成"省市场+贸易路线+劳动力市场"（changelog 佐证：`docs/Devlogs/v1.2.3/README.md` "Move labour market, factories and artisans logic to provinces"）。核心对象 `market`（`erasable`，上限 6000，`dcon_generated.txt:4891`）与 `state_instance` 通过 `local_market` 一对一绑定（`:5334-5350`），市场字段含 `supply/demand/intermediate_demand/consumption/stockpile/government_stockpile/stockpile_sales` 等按 `commodity_id` 索引的 `array{commodity_id}{float}`、`price/price_confidence`、`gdp/wealth/income_scale`、`import_spending/export_cut/arbitrage` 等（`:4891-5010`）。省预算里另有三档层级劳动力价格/供需（`province_get_labor_price(ids, i)` 等，见 `economy.cpp:5700-5750`）。

- **价格公式**：`price.hpp` 实现了截断泰勒级数 `exp_minus_one(x) = (1+(1/2+1/6·x)·x)·x`（`src/economy/price.hpp:13-16`）；令 `probability_to_sell=min(demand/supply,1)`、`probability_to_buy=min(supply/demand,1)`，`delta = exp_minus_one(p_sell - p_buy)`，`new_price = current_price * delta * speed_multiplier`（`:49-50`），商品 `speed_multiplier=0.02`、`additive_smoothing=0.0075`、价格夹在 `[1e-12, 1e12]`（`:59-68`），并有 `change_fast` 使用 200 倍速度用于预模拟（`:69-72`）；劳动力与服务的平滑常数不同（`:74-99`）。这是 Alice 对 Vic2 "每天只 ±0.01 或乘 sqrt" 经验规则的数值稳定化替代，规则本身见 `docs/rules.md:187-194`。
- **价格回路**：日更末段用 `market_get_aggregated_supply_history/demand_history` 计算下一价，并维护 `price_confidence`（价格变化越剧烈置信度下降，每天回升 1/365，预模拟回升 3/365，下限 1e-4；`economy.cpp:5760-5788`）；每 16 天（`(current_date+16+date_offset%16)%16==0`）重算 256 天中位价并写 `price_record`（`:5891-5899`；`economy_constants.hpp:30 price_history_length=256`）；每季度记 `gdp_history`（长度 128，`:31`）。
- **预模拟（presimulation）**：场景加载时 `economy::presimulate` 先设 `control_ratio=0.5` 启动国家经济，再执行 `alice_economy_presim_days`（默认 730 天，`defines.hpp:773`）次 `update_employment(ignore_reality=true, 300→1 递减) + daily_update(presimulation=true) + ai::update_budget(true)`（`economy.cpp:1051-1070`；调用点 `system_state.cpp:3798`）。预模拟阶段用 `change_fast/(1+100*stage)` 与 `inflation = stage*0.99+0.01` 逐步逼近平衡（`:5708,5766,5879-5881`），并跳过私人投资（`:5885`）。`docs/Devlogs/2024-06/log_en.md` 称此机制让经济"presimulates itself to find an equilibrium"；这是本仓库对"回合初始化数值稳定"最有迁移价值的一招。
- **日更流水线**：`economy::daily_update`（`economy.cpp:2923-...`）用 `set_profile_point` 标出 30 余个阶段（`:2926-5560`）：初始化（并行 10 项：海军/政府/陆军消费、清空 needs 成本、记录 last_treasury、工厂触发修正）→ 建缓冲（进出口关税、沿海首都、市场领导者、政府建设消费、政府库存衰减）→ 生产补贴 token 发放（按有效产出，`:3050-3112`）→ 贸易缓存与封锁检查 → 生产/消费/库存→ 清理市场与退款 → RGO 利润 → 满意度更新 → 贸易缓冲→ 库存交易 → 劳动力供给与就业 `update_pops_employment`（`:5368`）→ 工匠/工厂/RGO 生产 → 管理/运输生产 → 存钱/补贴/工资 → `collect_taxes`（`:5509`）→ 关税 → 再平衡 needs → 价格更新 → 服务价格 → 外交支出/赔款/补贴 → 私人投资 → 统计采样。`docs/economy_design.md`（早期 1.0 设计稿）给出的"按国家排名顺序购买"旧方案与此已明显不同，见 §12。
- **生产与就业**：三档雇佣（无教育/基础教育/高等教育/行会/高教育且主流文化，`economy_stats.hpp:12-19`）价格作为工资基准；`update_employment`（`economy_production.cpp:2059-...`）先并行 over commodities 算 RGO 目标雇佣，用梯度 `gradient_employment_i(...)` 产生雇佣变化并经 `rgo_profit_to_wage_bound` 约束，再遍工厂按 `employment_data<2,...>` 计算主/副工人供需满足概率；`update_factories_production` 仅把已有产出的 `factory_get_output` 注册进本地市场供给（`:1700-1712`），RGO 产出=实际工人×per_worker，并注明"不能并行 over provinces，因此按 market 并行"（`:1766-1815`）。工厂与 RGO 参数集中在 `economy_constants.hpp`（`alice_factory_per_level_employment=10000`、`alice_rgo_per_size_employment=10000`、`alice_needs_scaling_factor=200000` 等，`defines.hpp:682,715,681`）。
- **建设**：`advance_constructions_progress` 仅当"已购材料占比 > 已计天数进度"才加一天（`construction.cpp:1181-1213`）；`resolve_constructions` 判断天数与全部材料是否到位后生成团/舰/省建筑（`construction.cpp:1216-1360`），并联动高级省建筑容量与 `railroad_built` 原子标志通知渲染。私人投资由 `run_private_investment` 按心态 `courage` 与 `days_prepaid` 预估（`economy.cpp:2666-...`）。

### 5.2 贸易路线、关税与补给

- **贸易路线生成**：`trade_network::generate_sea_trade_routes`（`trade_network.cpp:294-...`）自评注释写明目标："初始路线约 8k 条、不让路线随人口爆炸、随世界发展提升连通性"，用哈瓦那—太子港、纽约—伦敦两组参照物定标（`:10-51`）。`recalculate_markets_distance`（`:95-200`）用 `throughput = 100 + 8000*naval_base + 1000*railroads + population/50` 设每个市场的 `max_throughput`，并为改路/删路标记。
- **贸易量演化**：`update_trade_routes_volume`（`economy_trade_routes.cpp:780-892`）对每条路线逐商品用源/目标价与置信度（`price_import=price_target*confidence_import`、`price_export=price_origin/confidence_export`）、关税、运输成本、损耗（`1 - trade_goods_lost_per_km*distance`，`trade_goods_lost_per_km=0.01/6000`，`economy_constants.hpp:44`）、商人抽成（外贸 5%、内贸 0.1%，`:37-38`）、预算与是否封锁/禁运/开战的布尔量，经 `trade_route_compute_change_multiplier/decay/next_volume` 得到下一日 volume。需求侧 `update_trade_routes_consumption`（`:894-930`）把 volume 注册为源市场需求，并按 `volume*distance` 累加陆/海运运输需求。关税由国家 modifier `disallow_naval_trade/disallow_land_trade` 等控制，验收卡见 `docs/features/trade.md:1-30`（AC1—AC21）。
- **物流与政府库存**：`docs/feature_logistics.md:5-33` 说明 1.0 中政府库存本地化到市场，项目经 `supply route` 从库存运到项目；路线吞吐由省 `supply throughput`/港口容量与 `volume` 的比值决定，沿途取最小效率，另有损耗率；敌陆军、封锁港口、通行权、移动成本修正都会把吞吐乘到 0；实现入口 `logistics::update_supply_routes_daily`（`logistics.cpp:1969-...`），按军队/舰队/陆建/海建/厂建/建筑建造六类路线重置缓冲并更新。`province_adjacency` 里还有 `blocking_prov` 可选链接（`dcon_generated.txt:2008-2013`）。

### 5.3 POP 人口系统

POP 是 Alice 中最大表（`compactable`, 300000，`dcon_generated.txt:6207`），`pop_location` 关联省份。字段与量化：`poptype/religion/culture`（外键）、`size/savings/satisfaction`（float）、`uconsciousness/umilitancy/uliteracy`（uint16 量化）、`uemployment`（uint8）、`upolitical_reform_desire/usocial_reform_desire`（uint8）、`udemographics`（`array{pop_demographics_key}{uint8}`，存对各意识形态/议题选项的支持人数）、`dominant_ideology/dominant_issue_option`（派生）与 `is_primary_or_accepted_culture`（位域）（`dcon_generated.txt:6223-6290`）。量化换算在 `demographics.hpp:15-40`（如 `to_pu8(v)=v*255+0.49`、`from_pu8=u/255`、`pop_mc_scaling=10/65535`），是为省内存/带宽而牺牲精度。

**月度 POP 更新**（`docs/rules.md:337-435` 给出规则，代码在 `demographics.cpp`）用"按 `(day+偏移)%days_in_month` 切块 + 每天连续 id 块 + `16/ve::vector_size` 次 SIMD 执行"的分摊法（`execute_staggered_blocks`，`demographics.cpp:2113-2137`；规则依据 `rules.md:341`："不要取低 N 位分组，要按连续 id 块"）。每天做：意识形态/议题吸引力归一化与向目标靠拢（`update_ideologies:2413-2526`，实现为 `new_weight = alice_ideology_base_change_rate * avalue + (1-rate)*current`，单机直接写 `udemographics`，联机写 `ideology_buffer` 后统一 apply，`:2491-2524`）、好战性（`update_militancy:2139-2237`，逐项对应 `rules.md:398` 的增项并在代码注释中原文列出公式；上限 10，含 `alice_militancy_decay` 衰减）、觉醒度（`:2300-...`，注释抄录 `rules.md:409-413`）、增长（`:2681-...`）、晋升/降职（`update_type_changes:2848-...`，先算 `promotion_buffer`/`demotion_buffer` 再由 `apply_type_changes:4003` 串行改 POP，因为可能新建 POP）、同化（`update_assimilation:3028-...`/`apply_assimilation:4035`）、国内迁徙（`:3577`）、殖民迁徙（`:3701`）、国际移民（`:3811`，`estimate_directed_immigration:3830`），后三者分别用 `migration_buffer` 由 `apply_*` 应用（`:4056-4127`）。每年 4 月（偶数年）调用 `remove_small_pops` 清理过小 POP（`system_state.cpp:5441-5443`）；`remove_size_zero_pops` 每日清（`:5122`）。

**政治倾向**：意识形态/议题支持存于 `udemographics`；人口对政党的投票按 `pop_vote_weight`（规模×阶层投票修正，并按 `primary_culture_voting/culture_voting` 规则折减，`politics.cpp:480-522`）加权；上议院重算（`politics.cpp:526-700`）支持 `same_as_ruling_party/state_vote/population_vote/rich_only` 四种规则（对照 `rules.md:1009-1011`）；选举（`politics.cpp:766-990`）按省逐 POP 计票，议题支持与意识形态支持按 ` ideological_share = consciousness/20` 线性混合，按 `largest_share/dhont/sainte_laque` 汇总，最后按全国平均好战性决定"按意识形态集团赢家"还是"按最大单党"（`:766-900`，与 `rules.md:1013-1027` 一致）。运动/叛乱在 `rebels.cpp`：成员维护 `update_pop_movement_membership:339`、转叛乱派系 `turn_movement_into_rebels:288`、兼容性 `pop_is_compatible_with_rebel_faction:525`、派系组织度 `daily_update_rebel_organization:880`、起义 `rebel_risings_check:1032`、省叛离 `execute_province_defections:1185`、胜利执行 `execute_rebel_victories:1318`、军队生成 `update_armies:1468`。

### 5.4 政治、科技、外交与大国

- 改革/议题：`can_enact_political_reform/social/military/economic`（`politics.cpp:110/184/256/276`），门槛与上议院加权来自 `rules.md:997-1003`。技术/发明：`culture::update_research`（`culture.cpp:1104`）、`discover_inventions`（`:1136`）、`effective_technology_rp_cost`（`:1061`）、研究点 `nations::update_research_points`（`nations.cpp:796`）。
- 影响力：`nations::update_influence`（`nations.cpp:2504-2628`）完整实现了 `rules.md:1066-1075` 的公式：日增 `base_greatpower_daily_influence × (1+influence_modifier) × (1+influence)`，按优先级份额分配（1/2/3 权重），再乘"被抹黑/邻国/势力邻国/异洲/傀儡/关系/外资占比/人口惩罚/实力差"多项乘子；超过 `max_influence` 的溢出从影响力最高的别国扣除（`:2597-2613`）。大国/排名：`update_great_powers:1152`、`update_rankings:960`、`update_rankings_lua:1046`（允许 Mod 用 Lua 覆盖排名，示例脚本见 `assets/lua/game_scripts/great_powers.lua`）。
- 危机：`update_crisis:3183`、`daily_update_flashpoint_tension:2769`、`monthly_flashpoint_update:2731`、`update_flashpoint_tags:2689`；规则对照 `rules.md:1107-1140`。
- 殖民与文明化：`province::update_colonization`（`province.cpp`）、`nations::max_colonial_points:1405`、`can_expand_colony:1417`；`ai::civilize:301`、`ai::take_reforms:309`。

### 5.5 军事、战争与战斗

- 陆军战斗在 `military::update_land_battles`（`military.cpp:8044-8182`）：每 5 天（`(current_date - start_date) % 5 == 4`）掷一次 `make_dice_rolls`，若攻方骰大于守方则削守方 1 级 dig-in（`:8063-8097`）；每 tick 调 `land_battle_process_line_damage`，再跑 `lua_on_battle_tick` 回调，清死兵、压缩槽位、补预备队（`:8142-8173`）；某方前线清空则标结果并在并行块外统一 `end_battle`（`:8167-8181`）。伤害公式与 Modifier 表见 `rules.md:710-785`，新版本把伤害公式抽成独立函数并让守方使用 defense 属性（`docs/Devlogs/v1.2.3/README.md`）。
- 海战 `update_naval_battles`（`military.cpp:8578-...`）实现 seeking/approaching/engaged/retreating 状态机与射程/速度换算（规则 `rules.md:787-828`）；围城 `update_siege_progress`（`:9490`）、移动 `update_movement`（`:9066-9340`，按到达日期推进路径，处理上船、黑旗、海峡封锁、追击、战略再部署等）、损耗 `apply_daily_attrition`/`apply_monthly_attrition`、伤员转 POP 损失 `apply_regiment_damage:6980`。
- 战争/和约：`military::peace_cost:2174`、`cost_of_peace_offer:2305`、`province_point_cost:2138`、`update_cbs:1667`、`cb_infamy:1860`、`joining_war_does_not_violate_constraints:1075`；CB 与和约类型定义在 schema 的 `cb_type`(954)/`wargoal`(3345)/`peace_offer`(3292)/`war`(3220) 对象；规则 `rules.md:475-640`。战争分数/占领分 `share_province_score_for_war_occupation:133`。

### 5.6 宏观—微观耦合点

- POP（微观个体汇总）→ 省/国 `demographics` 数组（固定 26 个特殊键 + 意识形态/议题/POP 类型/文化/宗教键，`demographics.hpp:12-27,88-110`），经济/政治/军事只读汇总值；POP 的经济行为（需求、收入、储蓄、投资）在 `economy_pops.cpp` 以 POP 为粒度的 SIMD 批处理（`update_consumption:525-810`），其工资由工厂/市场劳动力价格驱动（`update_income_wages:1694`）。
- 省/市场 ↔ 国：市场归属省、省归属国；修正袋在每周由 `recreate_national_modifiers`/`recreate_province_modifiers`（`modifiers.cpp:429,923`）全量重建，触发条件含科技、发明、议题、改革、战争/和平、badboy/plurality/war_exhaustion 等按值缩放（`apply_scaled_modifier_values_to_nation`）。
- 军队 ↔ POP：团由 POP 提供/维持（`military.cpp` 中 `regiments_possible_from_pop:1216`、`mobilized_regiments_created_from_province:1198`），战损按 `POP_SIZE_PER_REGIMENT` 回扣 POP 规模（`rules.md:748`，`apply_regiment_damage`）。
- 事件/命令是唯一外部写入口（§7）。

## 6. 关键数据模型与数据结构

### 6.1 DataContainer schema 总览

`src/gamestate/dcon_generated.txt` 是整个游戏状态机的"DDL"：共 54 个 `object`（表）与 78 个 `relationship`（关系表），属性类型包括基本类型、`array{key}{T}`、`bitfield`、`vector_pool`、`composite_key`、`multiple{2}` 等，并带 `tag{ scenario }`/`tag{ save }`/`tag{ keep_after_state_reload }`/`tag{ mp_checksum_excluded }` 决定序列化与校验范围（示例 `dcon_generated.txt:5316-5331`）。存储类型有三类：`contiguous`（稳定索引、按对象数预分配）、`erasable`（可删、产生的空洞由空闲表复用）、`compactable`（删除时后移保持紧凑，代价是句柄不稳定）。

**表 1：核心对象（字段/类型/内存布局/容器选型/用途）**

| 对象（schema 行） | 存储类型 / 上限 | 关键字段（类型） | 设计意图与代价 |
|---|---|---|---|
| `province`（`dcon_generated.txt:1472`） | contiguous / 17000 | `provid(uint32)`、`name(text_key)`、`continent/climate/terrain(modifier_id)`、`life_rating(uint8)`、`rgo(commodity_id)`、`building_level(array{uint8}{uint8})`、`is_colonial/has_major_river/... (bitfield)`、`crime(crime_id)`、`nationalism`、`modifier_values(array)`、`connected_region_id/connected_coast_id`、`demographics*`、`rgo_size/rgo_efficiency/rgo_output...` | 固定上限 17000 省（Vic2 量级），全部字段按列存；`province_id` 可跨存档稳定引用（非 compactable） |
| `state_instance`（`:3507`） | erasable / 6000 | `definition(state_definition_id)`、`capital(province_id)`、`owner_focus(national_focus_id)`、`demographics*`、`dominant_*`、`production_directive(array{...}{bitfield})`、`last_state_capital_change(date)` | 州是"省份组"的运行时实例；可被征服重组故 erasable |
| `nation`（`:3983`） | erasable / 2000 | `identity_holder`、`treasury`、`capital`、`in_sphere_of`、`overlord_as_subject`、`modifier_values(array)`、`current_modifiers`、`demographics*`、`upper_house(array{ideology_id}{float})`、`ai_strategy` 等（字段极多，跨 3983-4839 行） | 上限 2000 国（含未释放 tag）；政体/tech/issue 用外键或位图 |
| `pop`（`:6207`） | compactable / 300000 | 见 **表 2** | 数量最大，改为紧凑存储；代价是句柄不跨天稳定（`docs/accessing_data.md:99-101`） |
| `market`（`:4891`） | erasable / 6000 | `supply/demand/...`（`array{commodity_id}{float}`）、`price/price_confidence`、`gdp/wealth/income_scale`、`*_transportation_price/demand`、`demographics` 等 | 每州一市场，`commodity×market` 笛卡尔数组，内存换并行与缓存友好 |
| `factory`（`:5571`） | erasable / 100000 | `building_type(factory_type_id)`、`size`、`unqualified_employment/primary_employment/secondary_employment(float)`、`efficiency_level(array{uint8}{float})`、`technology_scale`、`output/output_per_worker/input_cost...`、`priority_low/high/subsidized/unprofitable`（位域） | 每厂 3 类雇佣+规模，用 float 存连续雇佣量而非人数，便于 SIMD |
| `trade_route`（`:5353`） | compactable / 80000 | `origin/target(market_id)`、`owner`、`distance_km`、`is_sea_route/is_trade_forbidden/is_tariff_applied_*`（bitfield）、`volume(array{commodity_id}{float})`、`origin_earn/target_pay/origin_cut_rate/owner_balance` | 路线数可达数万，按 `commodity` 存 volume 数组；compactable 且每 16 天批量重算距离 |
| `province_adjacency`（`:1996`） | compactable / 28000 | `connected_provinces(multiple{2})`、`blocking_prov(optional)`、`distance/distance_km(float)`、`used_supply_throughput(float)`、`type(uint8)` | 无向边表+复合键，位标志存边界属性；`distance` 不存档（需重算以保确定性，见 `docs/the_map.md:73-75` 的警告）[归纳] |

**表 2：`pop` 字段表（`dcon_generated.txt:6207-6290`）**

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `poptype` / `religion` / `culture` | `pop_type_id` / `religion_id` / `culture_id` | 职业、宗教、文化外键 | 每个 POP 单一身份，故不存省份级 demographics 的那些维度（`docs/demographics_data.md:7-9`） |
| `size` | `float` | 人数 | 与 `POP_SIZE_PER_REGIMENT` 等换算团数 |
| `savings` | `float` | 现金/储蓄 | 另有银行分支账目在别处（旧规则 `rules.md:119-121`） |
| `uconsciousness` / `umilitancy` | `uint16_t` | 觉醒度 / 好战性（量化） | 上限约 10，量化精度 1/65535 |
| `uliteracy` | `uint16_t` | 识字率（0—1 量化） | |
| `uemployment` | `uint8_t` | 就业状态/比例（量化） | 与工厂/RGO 雇佣字段联动 |
| `satisfaction` | `float` | 需求满足总评 | `economy_pops.cpp:302-314` 使用 |
| `upolitical_reform_desire` / `usocial_reform_desire` | `uint8_t` | 政治/社会改革意愿 | 量化为 0—1 |
| `udemographics` | `array{pop_demographics_key}{uint8}` | 对各意识形态、议题选项的支持人数（量化） | 键空间由 `pop_demographics::to_key` 映射；总维度受意识形态/议题数影响 |
| `dominant_ideology` / `dominant_issue_option` | 外键 | 派生主意识形态/主议题 | 避免每次遍历整个 `udemographics` |
| `is_primary_or_accepted_culture` | bitfield | 派生：是否主流/接受文化 | 供好战性/同化/投票快速判断（缓存位） |

**SoA 与句柄的额外要点**：DataContainer 为每个属性生成按列存储的数组与按对象 id 索引的 getter/setter，并提供"向量化标记"（`vectorizable_float_buffer`，`market_make_vectorizable_float_buffer()`，`economy.cpp:2990-2994`）与 `for_each_*`/`execute_serial_over_*`/`execute_parallel_over_*` 遍历原语（全仓 46 处 `execute_parallel_over_*`，如 `economy.cpp:319,3408,4887`）。`ve::fp_vector`/`ve::int_vector`/`ve::mask_vector`/`ve::contiguous_tags<Id>` 构成 SIMD/掩码抽象；`adaptive_ve.hpp` 用 C++20 `concept` 让同一段函数模板接受 `float` 或 `ve::fp_vector`（`src/economy/adaptive_ve.hpp:15-80`），因此可同时被标量工具与向量化主循环复用（如 `price_properties::common::change<VALUE,...>`，`price.hpp:18-51`）。`[推断]` 这等价于自研了一套轻量"可串行可向量"的 SoA 内核，是比通用 ECS 更贴合"大表批量数值模拟"的选择。

## 7. 架构范式与解耦机制

**范式配比**（[归纳]）：

- **数据导向（DOD/SoA）为主干**：世界状态 = schema 表 + id；核心热路径（POP 月更、市场日更、价格、交易、触发评估）全部写成"连续 id 块 + 向量"。
- **命名空间"系统"而非 ECS System 调度**：每个子系统是 `namespace economy / military / nations / culture / ai / province / logistics / trade_network / event / trigger / effect` 下的自由函数，显式在 `single_game_tick` 按依赖顺序调用（`system_state.cpp:5135-5502`）。没有通用组件注册表/查询，也没有 ECS 的 archetype 迭代；"系统爆炸"通过统一阶段表+命名空间隔离控制，代价是新增系统必须改 `system_state.cpp` 主流程。
- **数据驱动脚本**：Vic2 的 `country_event`/`decision`/`trigger`/`effect` 语言经 `src/parsing/` 的生成式解析器读入；触发器与效果编译为 16 位字节码（`docs/triggers.md:9-56`），并在 `src/scripting/` 求值；`fif.hpp` 提供一套栈式中间语言（FIF）与解释器/LLVM 编译器；`lua_alice_api.cpp` + `assets/lua` 提供 Lua 侧挂钩。`gamerule` 表（`dcon_generated.txt:6609`）允许在脚本层面切换规则。
- **OOP 仅在 UI/图形/窗口层**：`src/gui` 有 `gui_element_base` 等控件类层次，与模拟内核几乎不共享对象模型；`docs/the_map.md:1-7` 说地图模块"基本自包含"。

**解耦机制**：

1. **命令总闸**：UI 不能直接改状态，只能构造 `command_data`（`cmd_header{type,player_id,payload_size}`+字节载荷，`commands_containers.hpp:11-61`），经 `add_to_command_queue` 入队；游戏循环每轮先 `execute_pending_commands`（`system_state.cpp:5714-5718`、`commands.cpp:8384-8399`）；每条命令拆 `can_*`（校验，供 UI 禁用按钮/提示）与执行函数，并有 `command_type_handlers` 表做主机接/广播属性判定（`commands.cpp:8360-8380`）。`docs/game_loop_basics.md:26-30` 说明了这一约定。
2. **跨线程仅靠原子旗标与 SPSC 队列**：`singleplayer_commands`、`new_n_event*`、`new_requests`、`new_messages`、`naval/land_battle_reports` 都是 `rigtorp::SPSCQueue`（单生产者单消费者，无锁；`system_state.hpp:943-953`）；`game_state_updated` 等为 `std::atomic<bool>`；通知里的 `title/body` 是延迟到 UI 线程执行的 lambda，要求按值捕获且不携带 `std::string`（`docs/game_loop_basics.md:157-175`）。
3. **原型/模板复用**：`nation_identity` + `country_template`（`docs/extensions.md:711-722`）、`government_type`、`rebel_type`、`cb_type`、`event` 都是数据定义；`state_definition`（抽象州）与 `state_instance`（运行时州）分离（`dcon_generated.txt:3444,3507`）。
4. **代码生成替代宏/模板黑魔**：`ParserGenerator` 从 `parser_defs.txt`/`trigger_parser_defs.txt` 等生成解析器（`docs/parser_generator.md:1-27`）；`FifInterfaceGenerator` 从 dcon schema 生成 `fif_dcon_generated.hpp` 以让 FIF 直接访问 DataContainer（`CMakeLists.txt:628-640`）；DataContainer 还生成 Lua 绑定和 OOS 报告器（`:636-650`）。
5. **LLVM JIT 钩子**：`on_scenario_load` 在 `#ifdef USE_LLVM`（`fif.hpp:13-22` 仅在 `_WIN64` 定义）下起后台线程，对所有 `pop_type × issue_option/ideology/promotion` 生成 FIF 函数并 `perform_jit`，再把函数指针存进 `pop_type_*_fns` 字段供热循环直接调用（`system_state.cpp:4352-4564`）；非 Windows 构建走解释路径 `trigger::evaluate_multiplicative_modifier`（见 `demographics.cpp:2441-2456`）。开发版用 `CHECK_LLVM_RESULTS` 宏对照 JIT 与解释器结果（`demographics.cpp:2444-2451`）。

## 8. 性能优化、并发与 GPU

**多线程来源**：`concurrency::parallel_for/parallel_invoke/combinable` 的实现在外部头（本仓库未含），构建在 CMake 链接 TBB（`CMakeLists.txt:489` target_link_libraries `dependency_tbb`）[推断]。使用点分为四类：

1. **任务级并行**：`parallel_invoke` 把互不依赖的子系统并行：主逻辑 vs alt 人口（`system_state.cpp:5498-5502`）；组织恢复/修船三路（`:5214-5224`）；周更中清理国家/省过期修正并行（`modifiers.cpp:989-995`）。
2. **数据并行**：`parallel_for(0,15)` 跑 15 项常规更新（`:5137-5195`）；价格/劳动力价格按 `parallel_for(1,total_commodities)`（`economy.cpp:5700,5754`）；陆地省常规用 `province::ve_parallel_for_each_land_province`（`province_templates.hpp:39-42`）；市场/国家/商品/人口用 DataContainer 的 `execute_parallel_over_market/nation/pop/commodity/province`。
3. **SIMD 向量化**：`ve::vector_size` 驱动的连续块（`executions_per_block = 16 / ve::vector_size`，`demographics.cpp:2113`），`ve::fp_vector` 运算、`ve::apply` 把标量 lambda 向量化、`ve::select/compress_mask` 做掩码分支（如 `demographics.cpp:2169-2234`、`economy_pops.cpp:556-610`）。
4. **分摊与缓存**：把"每 POP 每月一次"的更新分成 `days_in_month` 份并按天交错（`system_state.cpp:4969-5026` 的 `+0..+10` 偏移），月更项摊到 `day 1..31`（`:5274-5413`），事件按 `date & 31` 分 32 块（`events.cpp:524-636`），决策与贸易缓存同理；`update_connected_regions`/`update_cached_values` 由 `*_out_of_date` 布尔旗标懒刷新（`province.cpp:101-105,702-711`）。`[归纳]` 这是把峰值负载均摊到月/日/帧的"时间分片 + 脏标记"策略。
5. **两阶段计算-应用**：人口更新先并行算到 `ideology_buffer/issues_buffer/promotion_buffer/assimilation_buffer/migration_buffer`（只有前 5 类并行 apply，涉及新增 POP 的 5 类串行 apply，`system_state.cpp:5088-5118`）；单人模式把汇总 demographics 的重算放到并行 alt 路径再交换结果（`:5504-5510`）。
6. **确定性并行**：并行结果先收集到 `concurrency::combinable` 的局部容器，再**排序后串行执行**（`events.cpp:571-581`、`ai.cpp:86-99`），避免线程调度影响事件/决策顺序。随机数用 `rng::get_random(state, key)` 以（日期、对象 id 等）为键——例如事件判定 `rng::get_random(state, uint32_t((i<<1) ^ n.index()))`（`events.cpp:559`），不依赖全局序列，天然可并行又跨端一致（测试 `tests/determinism_tests.cpp:13-24`）。
7. **其他**：`price_confidence` 与 256 天价格史作为平滑（`economy.cpp:5776-5787`, `economy_constants.hpp:30`）；A* 用 `thread_local` 复用开表与 per-province 缓存（`province_templates.hpp:197-203`）；`economy::daily_update` 内置 `set_profile_point` 分段计时刻度（`economy.cpp:2800`），`docs/super_console.md:22-60` 与测试 `tests/profiling_tests.cpp` 佐证其性能导向；`get_mp_state_checksum` 与 OOS dump 用于排障（`system_state.cpp:5617-5687`）。
8. **GPU**：仅用于渲染，没有计算着色器。地图是水/陆两张网格各配 GLSL 片元着色器（`docs/the_map.md:1-7`），边界重建在 `map_borders.cpp`（2866 行），贸易流量线在 `flow_map.cpp`（1044 行）；有 `railroad_built`、`sprawl_update_requested` 原子标志驱动网格更新（`system_state.cpp:5419`、`construction.cpp:1330`）。`[归纳]` 模拟完全在 CPU，GPU 不参与游戏逻辑。

**性能陷阱/上界提示**：`docs/economy_design.md:1-3`（早期）称"little parallelism is possible"，但现行代码大量并行，文档已滞后；`system_state.hpp:912` 自嘲的 `ugly_ui_game_interaction_hack` 把"命令执行"和"tick"用一把全局 `std::mutex` 与 UI 隔开（`system_state.cpp:5716,5741`），这是为正确性牺牲 UI/模拟并行度的明证；`static` 局部缓冲（`events.cpp:715`、`politics.cpp:767-768`）与 `static` 人口缓冲（`system_state.cpp:4958-4965`）说明若干路径默认单线程调用。

## 9. 存档、序列化、数据驱动与 Mod

**存档 vs 场景**：`docs/save_file_formats.md:1-6` 定义两种文件——scenario 文件包含"该 Mod 组合下的起始世界（地图、文本、初始状态）"，save 只存相对 scenario 的可变量；读档 = 先加载对应 scenario 再加载 save。二进制布局 `docs/save_file_formats.md:31-78`（头+压缩段），实际实现已从 zlib 换为 Zstd：`write_compressed_section` 写"原始长度+压缩长度+Zstd 数据"（`serialization.cpp:114-125`），读取 `with_decompressed_section`（`:127-140`）。

- **版本与头**：`save_file_version = 45`、`scenario_file_version = 139 + 45 = 184`（`serialization.hpp:193-194`）；`scenario_header{version,count,timestamp,checksum,mod_save_dir[128]}`、`save_header{version,count,timestamp,checksum,tag,cgov,d,save_name[64]}`（`:196-215`）。版本不等直接拒绝（`try_read_save_file` `serialization.cpp:1420-1422`；scenario 同理 `:1135`）。
- **两段式载荷**：`write_save_section` 先写手写定长段（`write_handwritten_save_section` `serialization.cpp:875-917`：单位名表、玩家国、日期、随机种子、危机状态/参与国/温度/战争目标、`inflation`、大国列表、待选与未来事件、`pending_messages`、玩家数据缓存、全局 flag、大战/世界大战开关），再 `world.serialize(... make_serialize_record_store_save())` 写 DataContainer 全表（`:920-930`）；读取逆序（`read_handwritten_save_section:811-853` + `world.deserialize` `:857-866`）。联机时读档使用 `loadmask = make_serialize_record_store_save()` 只覆盖需同步的字段（`:860-866`）。新增手写字段的步骤与递增版本号的规定见 `docs/save_file_formats.md:12-30`。
- **校验和**：场景在写出时对临时缓冲计算 `blake2b` 存入 header（`serialization.cpp:1098-1101`）；`state::get_save_checksum()`/`get_scenario_checksum()`/`get_mp_state_checksum()` 分别对 save/scenario/整个 MP 状态（排除 `mp_checksum_excluded` 字段）求 BLAKE2 摘要（`system_state.cpp:5592-5627`）。DataContainer 的字段 tag 控制每属性是否进存/是否进 MP 校验（`dcon_generated.txt:5316-5331` 的 `keep_after_state_reload`、`mp_checksum_excluded`）。
- **载入后重建**：`fill_unsaved_data`（`system_state.cpp:4647`）与 `province::restore_unsaved_values`、`military::restore_unsaved_values`、`nations::restore_unsaved_values`、`sys::repopulate_modifier_effects`（`modifiers.cpp:984-987`）负责重建不存档的派生值（如连通域、封锁、修正袋）。这要求"派生值可完全由存档字段重算"，也是 DataContainer 能容忍加字段/改类型的基础。
- **Mod 与数据驱动**：数据文件是 Vic2 的 Paradox 文本格式；解析器生成器支持 `<,>,>=,<=,!=,==,<>` 关联符与自由值/自由组等全部历史形态（`docs/parser_generator.md:13-27`），也支持 Alice 的解析扩展（如 `@` 变量等见 `src/parsing/parsers.cpp`）。`docs/extensions.md` 列出：比较运算符、统一 `yes/no`、大量新效果/触发器、`FROM bounce`/`THIS bounce`、随机按修正器、Lambda 事件（`:273-318`）、脚本触发器（`:319-336`）、`if/else`（`:337-416`）、UI 扩展与缩写 `.gui`、新 defines（135 个 `alice_*`，`defines.hpp:663-800` 左右）、改革/政党扩展、dense CSV 清单、国家模板、多 RGO 产出、工厂潜力、宗教与 gamerule（`:860-...`）。`docs/extensions.md:532` 直接为 `alice_economy_presim_days` 等性能/平衡开关提供 Mod 入口。
- **Lua 层**：`lua_alice_api.cpp` 把 `sys::state` 暴露给 LuaJIT（`assets/lua/game_scripts/*.lua`、`loader_ui.lua`），可替换排名（`nations::init_rankings_lua/update_rankings_lua:998,1046`）、注册日钩子（`state.lua_on_daily_tick`，`system_state.cpp:5514`）与战斗 tick 钩子（`state.lua_on_battle_tick`，`military.cpp:8145-8154`）；`lua_game_loop_script` 在场景加载时执行（`system_state.cpp:4327-4342`）。`[推断]` Lua 是刻意保留的 Mod 逃生舱，让国家排名、自定义规则等无需改 C++ 即可覆盖。
- **超级控制台**：`docs/super_console.md:1-60` 描述 1.1.3 起的内置栈式脚本语言，可直接读写 DataContainer（如 `10.0 TAG plurality !`）、`dump-oos`、`dump-econ`、作弊开关等，是数据驱动调试的一部分。

## 10. 表现层与交互/网络

- **渲染与模拟解耦**：`state::render()`（`system_state.cpp:745-1190`）每帧先 `game_state_updated.exchange(false, acq_rel)`，仅在旗标为真时向 UI 根节点推 update（`docs/game_loop_basics.md:11-24`）；同时消费 `ui_state.queued_invocations`、`province_ownership_changed` 触发 `update_borders_mesh()`、地图标签按 idle→generate_text→commit→load_glyphs→update 状态机分帧执行（`system_state.cpp:760-800`）。重 UI 数据在 `ui_cache ui_cached_data`（`system_state.hpp:934` 注释"heavy UI updates in separate thread"）。`province_ownership_changed`、`save_list_updated`、`railroad_built`、`sprawl_update_requested` 等原子旗标构成 模拟→渲染 的单向信号。
- **地图渲染**：OpenGL，水/陆两网格两套 shader（`docs/the_map.md:1-7`），边界/海岸/河流/铁路/贸易流为独立 VBO 与着色器（`src/map/map_borders.cpp`、`src/map/flow_map.cpp`），有“Shores/Rivers/Globe/Smoother map movement”待办（`docs/the_map.md:26-35`）；`[推断]` 地图不是 tile 网格而是整图纹理+省边界多边形。
- **GUI/本地化**：`.gui`/`.aui` 模板 + `src/gui` 控件（14.4 万行）；文本本地化与多语言（2024-06 devlog 列中文/俄文/阿拉伯文/RTL）；`docs/new_localization_guide.md`、`docs/uitemplate`（`uitemplate.hpp`）；v1.2.3 的 `ProvinceTiles.md` 说明每省 8×8 格展示 RGO/工厂/建筑图标。
- **多人（lockstep）**：`docs/multiplayer_technical.md:1-12` 说明架构——所有人跑同一模拟，服务器只广播命令并给"放行 tick"；`network.cpp:2299-2350` 的 `send_and_receive_commands` 主机 `receive_from_clients/process_server_outgoing_queue/server_send_to_clients`，客户端收命令即 `command::try_execute_command`。命令体含 type/player_id/payload_size，载荷是定长标准布局结构体，文档强调 min/max 载荷校验以防越界与未初始化内存读（`docs/multiplayer_technical.md:23-31`；`commands_containers.hpp:42-120` 的 `operator<<`/`>>` 与 `push_span`）。
- **tick 推进与 OOS**：主机在 `game_loop` 调 `command::advance_tick`（`system_state.cpp:5738-5740`），其载荷带 `speed` 与 `date`（`commands.cpp:6120-6128`）；客户端 `execute_advance_tick` 先 `single_game_tick()` 再（若 `should_do_oos_check`）对比 `get_mp_state_checksum()`，不等则置 `out_of_sync` 并 `debug_save_oos_dump()`（`commands.cpp:6130-6165`）；`network.cpp:2320-2335` 在 OOS 时发 `notify_player_oos`/可选 `notify_oos_gamestate`。`docs/multiplayer_technical.md:57-75` 还描述了存档流（超压缩发给客户端）、重同步（主机发 `notify_save_loaded`/`notify_reload`）、热加入与发牌国机制；客户端命令经 `client_outgoing_commands` 发主机、主机 `add_to_command_queue` 统一广播（`commands.cpp:42-98`），`notify_*` 类命令不改游戏状态而不触发 `is_new_game=false`（`:44-65`）。
- **确定性的非显然代价**：跨平台 `sin/cos/acos` 等自研实现以避免 libm 差异（`docs/multiplayer_technical.md:14-22`），测试 `tests/determinism_tests.cpp` 对 PRNG、浮点结合律与数学函数做回归；`game_seed` 注明"do *not* alter this value, ever"（`system_state.hpp:890`）；`province_adjacency.distance` 等不存档字段需重算（`docs/the_map.md:73-75`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：Alice 是"国家/省/POP"级大战略，WorldBox-like 是"网格/实体"级沙盒。可迁移的主要是**数据布局与调度思想**，不是 Vic2 规则本身。落地要点给到数据结构/伪代码级别。

### Must

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| M1. 单一声明式 schema + 代码生成 SoA 表（对象/关系/字段/存储类型/存读 tag） | 避免手写海量 getter；统一 SoA 与序列化/校验/Lua/调试生成，热路径天然向量化 | 写 `schema.txt`（如 `pop{compactable, fields}`、`relationship{unique/many, composite_key}`），生成 `id` 强类型句柄、`get/set`、`for_each/execute_parallel_over_*`；给每字段标 `save/scenario/mp_checksum_excluded` | `dcon_generated.txt:1-35,1472,6207`；`CMakeLists.txt:618-650` | 中：需造生成器或直接采用 DataContainer；小世界（几千实体）可退化为 std::vector 列存 |
| M2. "连续 id 块 + SIMD 批处理 + 标量/向量双态函数模板" | 人口/商品/市场的每天全量数值计算是主成本；连续块缓存友好、可向量化，同时保留标量路径用于 UI/工具 | 核心规则写成 `template<class V> V f(V x, …)` 并用 `std::conditional`/`concept` 兼容 `float` 与 `vecN`；遍历 `ve::contiguous_tags<Id>`；用 `select/mask` 代替分支 | `adaptive_ve.hpp:15-80`；`price.hpp:18-51`；`demographics.cpp:2113-2137`；`province_templates.hpp:29-42` | 中：C++ 模板/`std::experimental::simd` 或手写 8-wide 结构 |
| M3. 把"每实体每月一次"分摊到每天，并用两阶段 buffer 避免顺序/线程依赖 | 单日峰值可降一个数量级；并行算、串行应用保证确定性 | 用 `(day + offset) % days_in_month == 0` 选片；对会新增实体的操作（晋升/同化/迁移/繁殖）先写 `*_buffer`（按目标 id 存 delta），主循环末串行 apply；文档明确"不要按低位取模分组，要连续 id 块" | `system_state.cpp:4957-5118`；`rules.md:341`；`demographics.cpp:2113-2137,2848-3027,4003-4127` | 低-中：需为每类"产生新实体"的操作设计 buffer 结构 |
| M4. 预设/启动时"预模拟到平衡"（presimulation） | 直接开局往往价格/工资/就业剧烈震荡；Alice 用 730 天离线预跑抹平初值 | 场景初始化后循环 N 天：`daily_update(presim=true, stage=i/N)`，步长用 `change_fast/(1+100·stage)`，通胀/置信度按 stage 渐变，跳过真实投资与仅计一次的事件；可存回"平衡初值"场景 | `economy.cpp:1051-1070,5708,5766,5879-5881`；`defines.hpp:773` | 中：WorldBox 可对"生态/经济"做 30—365 天快速预跑 |
| M5. 命令队列作为唯一外部写入通道（校验/执行分离，载荷标准布局+边界检查） | 保证 UI/脚本/AI/联机共用一条路径，便于回放、联机广播、校验与测试 | `struct cmd{type; player; uint32 size; bytes[]}`；每类命令一对 `can_*`(纯函数) 与 `execute_*`；UI 只读 `can_*` 决定按钮禁用；主机/客户端都执行同一 `try_execute`；记录载荷 min/max | `commands.cpp:42-98,8350-8399`；`commands_containers.hpp:11-61`；`docs/game_loop_basics.md:26-30` | 低：单机也保留此结构，回报是重放/联机/测试 |
| M6. 并行结果的"收集→排序→串行提交" + 键控 PRNG | 多线程遍历必然乱序；随机若用全局流则不可复现。键控随机使"事件/决策/战斗"与线程数无关 | `combinable<std::vector<pair>>` 收集，按 (id, type) 排序后单线程执行；随机 `hash(seed, day, entity_id, salt)` 取代 `rand()` | `events.cpp:523-636`；`ai.cpp:33-100`；`tests/determinism_tests.cpp:13-24`；`system_state.hpp:890` | 低：立即可以做到 |

### Should

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| S1. 两段式存档（scenario 基础 + save 增量）+ 字段级 tag + 压缩 + 全局校验和 | 新开局快、版本迁移可控、联机校验细粒度；Mod 组合对应 scenario | 手写字段定长段追加在末尾并递增 `save_version`；数据表按 schema tag 序列化；Zstd + BLAKE2/BLAKE3 校验；读档后统一 `restore_*` 重建派生值 | `serialization.hpp:193-215`；`serialization.cpp:114-140,811-930,1280-1470`；`system_state.cpp:5592-5627`；`docs/save_file_formats.md:1-78` | 中：需审计所有派生字段可重算 |
| S2. 数据驱动规则脚本（触发器/效果减为"表达式树或字节码"+ 预编译/JIT 热表达式） | Mod/事件/决策数量大，解释执行是瓶颈；Alice 对高频 POP 吸引力公式做 LLVM JIT | 先做字节码+解释器保证正确，再把 top-K 热函数（纯函数、输入标量/向量）编译为原生代码；用调试断言对照两条路径 | `docs/triggers.md:9-56,800-818`；`system_state.cpp:4352-4564`；`demographics.cpp:2441-2456` | 高：跨平台需 LLVM/asmjit 或先只用解释器 |
| S3. 关系表带复合键与 multiple{2} 表达无向/双向关系 | 邻接、外交、条约等"成对关系"天然需要 O(1) 查询与迭代两端 | `relationship{links{object,multiple:2,index_storage:array}, composite_key}`，提供 `get_A_by_pair(a,b)` 与 `A_get_rel(a)` 迭代；无关系返回无效句柄 | `dcon_generated.txt:1996-2015,5359-5408`；`docs/accessing_data.md:45-62` | 中：同 M1 |
| S4. 修正袋(modifier bag)按"周/月"全量重建而非增量维护 | Tom'/Vic2 的增量修正极易漏掉所有权变更等边界；Alice 选择每周重建+按值缩放，正确性优先 | 每国/省 `float mods[K]`；重建时先写各键默认值，再叠加 tech/issue/事件/战争等；缩放类修正（badboy/plurality/war_exhaustion/literacy）单独 `apply_scaled_*` | `modifiers.cpp:429-530,923-983,989-1004`；`docs/rules.md:3-57` | 低：每 N 天全量重算对小世界开销可接受 |
| S5. 按价值/概率的效用 AI（不是状态机集合） | 便于扩展与调参；复用触发器做条件判断 | AI 候选=数据表行，`potential/allow/will_do` 由同一脚本求值器并行筛选，结果收集后串行执行；决策/战争/建设各一组"效用分"函数 | `ai.cpp:33-100`；`ai_war.cpp:152-316`；`ai_campaign_values.cpp:19-80` | 中：需先有统一条件求值器 |
| S6. 物流/补给路线：At×邻接图上的 A* + 路径瓶颈取 min + 损耗 | 大国/大军队需要"补给线"玩法；A* 可复用到贸易/迁徙/寻路 | `path = a_star(start,end, cost_fn)`；路线日吞吐=沿途 `throughput/volume` 最小值；因造价不存档需重算以保证联机一致（自定义确定性 acos 等） | `logistics.cpp:1969-...`；`province_templates.hpp:174-330`；`docs/feature_logistics.md:16-52` | 中-高 |

### Nice

- **N1. 影子人口/双缓冲并行再生**：单机用 `alt_demographics` 在独立任务里重算汇总，帧末 swap；联机关掉（`system_state.cpp:5498-5510`、`5128-5129`）。WorldBox 可在"人口/生态汇总"上照做。适配代价中。
- **N2. Lua 逃生舱**：把可 Mod 的全局规则（排名、事件钩子、日 tick）暴露给 Lua，保留 C++ 热路径（`nations.cpp:1046`、`system_state.cpp:5514`、`military.cpp:8145`）。代价：性能与 ABI 约束需边界。
- **N3. 统一"胖句柄"访问器**：`fatten(world,id).get_x()` 方便脚本/UI；热循环仍用裸 SoA getter（`docs/accessing_data.md:5-9`）。适配代价低。
- **N4. 内置栈式调试控制台 + 经济/价格 dump**：`docs/super_console.md:1-60`、`economy.cpp:5801-5824` 的 `ecodump` 与 `write_save_file` 里的 economy_dump/spending_dump；对平衡调参极有用。适配代价低-中。

## 12. 避坑、失败教训与未竟之处

以下均为源码/文档中的真实依据，并给出触发条件。

1. **`docs/rules.md` 不是规格书，是逆向笔记**。文中高频出现不确定措辞（`I think/I believe/not sure/maybe/probably/my notes` 共 28 处，如 `rules.md:26,71,462,850,855,952,1022`），并自认抄录了"怪行为"——例如银行利息按州顺序分配导致结果依赖顺序（`rules.md:119`）、工厂优先级高者先抢工人（`:146`）、势力成员股票回补 bug "More investigation may be required"（`:288`）。触发条件：任何人想"照 rules.md 逐条实现"。教训：把每条当待验证假设，配对照录像/测试，而不是照抄。
2. **旧设计文档 `docs/economy_design.md` 已与代码脱节**。它声称 1.0 经济"little parallelism is possible"（`:1-3`）、"We iterate over nations, in order of rank"（`:13`）、用上一日需求估"两种价格"（`:27-41`）；但现行 `economy.cpp:2923` 已改为市场维度+`parallel_for`+`price_confidence`+730 天预模拟，且 `daily_update` 的步骤完全不同。触发条件：依据文档改经济。教训：文档要带版本/日期；以代码为准。
3. **`ugly_ui_game_interaction_hack` 全局互斥锁**（`system_state.hpp:912`，用在 `system_state.cpp:5716,5741`）：为防 UI 命令与 tick 交错，单机每轮循环都锁住整个 tick。触发条件：想提升"UI 可操作延迟/大世界吞吐"。代价：tick 期间 UI 命令被阻塞；正确做法是把命令队列做成确定性事件流在 tick 边界批量消费（联机路径已是这样）。
4. **函数内 `static` 可变缓冲**：`politics.cpp:767-768` 的 `static std::vector<party_vote> party_votes/provincial_party_votes`、`events.cpp:715` 的 `static std::vector<internal_n_epair> valid_list`、`system_state.cpp:4958-4965` 的 `static demographics::*_buffer`、`economy.cpp:2703` 的 `static std::vector provinces_in_order`。触发条件：同一函数被多线程重入或嵌套调用 → 数据竞争/踩内存。教训：要么保持严格单线程调度，要么移入局部/线程本地。
5. **触发器/效果字节码位置敏感且脆弱**：`docs/triggers.md:9-27` 明言"every child within the trigger scope will need to be parsed individually - this makes the bytecode very fragile so it's important to double check that it's being read from a valid position"；浮点载荷用 `union` 打包成两个 `uint16_t`（`docs/triggers.md:51-56`）。触发条件：新增 opcode/改编码。教训：二进制脚本格式必须有版本号与单元测试（仓库有 `tests/triggers_tests.cpp` 但未跑）。
6. **同一语义三条执行路径**：字节码解释器（`triggers.cpp:5914`）、FIF 解释器、LLVM JIT（`system_state.cpp:4352-4564`）；开发版靠 `CHECK_LLVM_RESULTS` 宏对照（`demographics.cpp:2444-2451`）。且 `USE_LLVM` 只在 `_WIN64` 生效（`fif.hpp:13-22`），`libs/LLVM-C.dll` 是预编译二进制（`libs/`）。触发条件：Linux/ARM 或 JIT 有 bug 时行为分叉。教训：要么统一一条路径，要么在 CI 双路径对拍。
7. **固定上限写死在 schema**：`pop` 300000、`factory` 100000、`province` 17000、`province_adjacency` 28000、`trade_route` 80000（`dcon_generated.txt:170,172,1473,1997,5354,5573,6208`）。触发条件：世界规模/MOD 超上限即静默失败或崩溃。WorldBox-like 应改为按需扩容/分块或至少显式报错。
8. **`compactable` 句柄失效**：POP 删除会移动元素，旧 `pop_id` 指向错误对象（`docs/accessing_data.md:99-101`）。触发条件：UI/脚本跨 tick 缓存 id，或 AI 保存目标 pop。教训：句柄分"稳定代际句柄"与"位置索引"两套；Alice 用"省+文化+宗教+类型"四元组兜底，代价是 UI 每次 update 要重新查找。
9. **未完成/硬编码的占位**：高级省建筑与服务的枚举与定义"currently hardcoded as enums with properties; future work should be directed toward moving their definitions into content files"（`advanced_province_buildings.hpp:11-16`，服务仅见 education/port_capacity/urban_housing 三项 `:18-23`）；通知预过滤 TODO（`notifications.cpp:8`）；序列化里遗留的 `// TODO: allocate memory for decompression`（`serialization.cpp:134`）；`commands.cpp:6136` 的 OOS 通知 TODO；`ai::daily_cleanup` 与 `docs/ai.md:265` 的 `TODO: reinforce battles`；`docs/automation.md:29-46` 多个特性 "TODO: explain how feature works"；玩家国缓存 `nations_by_rank.resize(2000); // TODO`（`system_state.cpp:3382,4704`）；`enable` 债务 TODO（`modifiers.cpp:722`）。触发条件：把这些当成"已完成能力"写进设计。
10. **Mod 兼容性长尾**：`docs/project_alice_modders_suggestions.md:1-13` 自列问题（无动态本地化、贸易窗口商品数上限、不可见/不一致修正、每科技目录需占位科技、调用盟友时无法选战争、无 unicode 等——部分已在后续版本解决）；兼容表里多个 MOD 需补丁、BAI 运行崩溃（`:15-38`）。教训：读 Vic2 脚本的"方言"比想象中脏；`docs/extensions.md:5-38` 的宽松语法是为了吃下这些方言。
11. **性能相关硬编码采样与魔法常数**：`trade_network.cpp:44-51` 的 `world_pop_1836`、`london_to_ny`、各类 `CLASSIFIER`；`economy_constants.hpp:60-72` 的 `aristocrats_greed=0.1` 等；`defines.hpp` 135 个 `alice_*` 调参项。触发条件：换题材/换时代规模。教训：集中到配置并做敏感性测试。
12. **不要照抄的 Vic2 怪癖**（`rules.md` 明示或暗示的）：顺序依赖的银行利息分发（`:119`）、议题默认战耗为 1 而非 0 的注释（`:402`）、工厂无投入 10 天自动关闭的"lassiez faire"条件（`:149`）、`pop_size<100` 几乎立即同化/迁徙的"instant assimilation"（`:351`、`:377`、mod 讨论 `:78-89`）、补给/损耗只对玩家海军生效（`:850`）、战争名拼写 `AGRESION_`（`:508`）。这些会与"可读、可调、可解释"的沙盒设计直接冲突。

## 13. 关键源码导读路径

1. `src/gamestate/system_state.cpp:5701-5750` — `state::game_loop`：速度表、atom 旗标、`execute_pending_commands`、主机 `advance_tick`/单机 `single_game_tick` 分支。
2. `src/gamestate/system_state.cpp:4937-5570` — `state::single_game_tick`：完整的一天；POP 并行缓冲→`parallel_invoke` 主块→周/月/年历→Lua→自动存档。
3. `src/gamestate/system_state.hpp:750-960` — `dcon::data_container world`、`parsing::defines`、原子旗标、`SPSCQueue` 列表与线程模型。
4. `src/gamestate/dcon_generated.txt:1472-1720,3983,4891-5000,5353-5420,5571-5690,6207-6312` — 省/国/市场/贸易路线/工厂/POP 的表结构，做字段表时以此为准。
5. `src/economy/price.hpp:9-103` — 价格变化公式 `exp_minus_one` 与商品/劳动力/服务三档参数。
6. `src/economy/economy.cpp:1051-1070`（`presimulate`）、`:2923-3300`（日更初始化与阶段表）、`:5680-5795`（价格与置信度）、`:5891-5900`（中位价/价格史采样）。
7. `src/economy/economy_production.cpp:2059-2200`（`update_employment` 梯度模型）、`:1700-1815`（工厂/RGO 产出注册与并行粒度理由）。
8. `src/economy/demographics.cpp:2113-2237`（`execute_staggered_blocks` + 好战性）、`:2413-2526`（意识形态+双路径写回）、`:2848-3027`（晋升/降职计算）。
9. `src/economy/trade_network.cpp:10-200`（海贸网络目标/常数、`recalculate_markets_distance`）、`src/economy/economy_trade_routes.cpp:780-930`（路线 volume 与运输需求）。
10. `src/construction.cpp:1181-1360` — 建设"材料进度追天数"与完工派发（团/舰/建筑/通知）。
11. `src/military/military.cpp:8044-8182`（陆战日更与骰子/挖壕）、`:9066-9200`（移动与到达）、`:9490+`（围城）。
12. `src/ai/ai.cpp:33-100`（决策并行筛选+排序）、`src/ai/ai_campaign.cpp:10-115`（策略/威胁）、`src/ai/ai_campaign_values.cpp:19-80`（目标军力）。
13. `src/nations/nations.cpp:2504-2628`（影响力完整公式）、`src/culture/politics.cpp:480-522,766-900`（投票权重、选举）。
14. `src/provinces/province.cpp:101-200`（连通域洪水填充）、`:2726-2769`（带铁路/河流修正的贸易路径）、`src/provinces/province_templates.hpp:174-330`（模板 A*）。
15. `src/scripting/events.cpp:479-707`（未来事件/随机事件 32 块并行/超时自动选 0）、`src/scripting/triggers.cpp:5914-5960`（标量/向量两态 `evaluate`）。
16. `src/gamestate/commands.cpp:42-98,6120-6165,8350-8399` — 命令入队、`advance_tick`+OOS 校验、`try_execute_command`/`execute_pending_commands`。
17. `src/gamestate/serialization.cpp:811-930,1068-1250,1280-1468` 与 `src/gamestate/serialization.hpp:193-215` — 存档/场景读写、版本、Zstd 段、头结构。
18. `src/gamestate/modifiers.cpp:429-530,923-1004` — 国家/省修正袋全量重建与周更入口。

## 14. 局限与未验证项

- **外部库未读**：DataContainer 本体与 `concurrency::parallel_for/combinable`、`ve::` 的实现位于 FetchContent 拉取的外部仓库（`dependencies/DataContainerGenerator/CMakeLists.txt:3-11`），本仓库没有其源码，因此句柄内部位宽、`execute_parallel_over_*` 的线程切分粒度、`vector_size` 的具体值（推测为 AVX2 的 8 个 float）均未验证。
- **数据资产缺失**：`assets/` 只有 UI/Flags/本地化/Lua/shader 等，没有 Vic2 的 `common/`、`history/`、`map/` 数据文件，无法核对 goods、defines 原始数值与事件脚本规模；`defines.hpp` 中 `LUA_DEFINES_LIST_ELEMENT` 的默认值可读，但实际游戏数值由外部文件覆盖。
- **GUI 未精读**：`src/gui` 14.4 万行只抽查了入口与几个关键点（地图/提示/输入）；UI 模板 `uitemplate.hpp`、`.aui` 解释器未逐行阅读。
- **测试未运行**：`tests/` 有 16 个文件（含 `determinism_tests.cpp`、`pathfinding_tests.cpp`、`triggers_tests.cpp`、`network_tests.cpp`），受任务约束未构建执行；仅作为"作者重视确定性/寻路/触发器测试"的证据。
- **存档二进制细节**：只核对了手写段字段与 DataContainer 序列化调用方式，未逐字段追踪 `sizeof_save_section`、压缩段格式与 `dcon::load_record` 位图内容；`docs/save_file_formats.md` 的布局描述（zlib、header TBD）已落后于实现（Zstd、带 checksum）。
- **数值性能**：仓库没有给出帧耗时/profile 数值（`set_profile_point` 只是埋点，`tests/profiling_tests.cpp` 未读/未跑）；"并行/向量化带来 X 倍"之类的量化结论无法从仓库验证，本报告只陈述机制。
- **文档与代码不一致**：`docs/economy_design.md` 与现行经济明显不同；`docs/save_file_formats.md` 写 zlib 而代码用 Zstd；`docs/rules.md` 是个人逆向笔记且含不确定词（见 §12）。本报告对规则公式的引用优先指向代码实现位置，文档仅作对照。
- **时间/演进推断**：浅克隆无法验证 v1.2.x 之前的设计意图；`docs/Devlogs` 早于 2024-06 的日志只抽查了目录名与 v1.2.2/v1.2.3/2024-06。
- **单人 `alt` 人口路径的边界**：`alt_*` 系列函数（`demographics.cpp:924-2111`）仅确认存在与交换点，未逐行核对它与主路径公式是否完全等价（代码中单人与联机分别走不同 regenerate 函数，见 `system_state.cpp:5128-5129,5498-5510`），存在行为分叉风险，列为待验证。
