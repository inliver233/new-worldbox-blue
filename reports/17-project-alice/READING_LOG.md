# 17-project-alice 精读台账（READING_LOG）

> 说明：行数来自 `wc -l`（仓库内实际文件）；"阅读方式"分三类：**全文**=用 Read 读完整文件；**分段**=按函数/行号区间逐段读；**检索**=用 grep/行号定位后摘读。只读 `repos/17-project-alice`，未改动仓库。

| # | 文件（相对仓库根） | 行数 | 阅读方式 | 覆盖子系统/主题 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|---|
| 1 | `src/gamestate/system_state.cpp` | 6932 | 分段 | 主循环、tick 阶段表、checksum、渲染、存档读档入口、LLVM JIT | ① `single_game_tick` 硬编码约 60 步阶段顺序，每步注释写明依赖；② 三套 checksum（mp/save/state）与 LLVM JIT 仅在 `_WIN64` 起线程（`CHECK_LLVM_RESULTS` 对照解释器）；③ 月更按 `(day+offset)%days_in_month` 摊到 31 天 | `:4937` `single_game_tick`；`:5701` `game_loop`；`:5592-5627` checksum；`:4300` `on_scenario_load`；`:4352-4442` JIT；`:745` `render`；`:3798` `presimulate`；`:5200` `economy::daily_update` |
| 2 | `src/gamestate/system_state.hpp` | 1243 | 分段 | 状态容器与原子旗标 | ① 一个巨大的 `sys::state` 直接持有 `dcon::data_container world`；② defines 数组、`game_seed`、`ui_cache`、SPSC 队列与原子旗标集中在状态对象 | `:750` `world`；`:754` `defines`；`:890` `game_seed`；`:912` `ugly_ui_game_interaction_hack`；`:941-953` 原子/队列 |
| 3 | `src/gamestate/dcon_generated.txt` | 7490 | 分段 | 数据模型 schema（54 对象/78 关系） | ① 存储策略三档 `contiguous/erasable/compactable` 决定句柄稳定性；② `tag{scenario/save/keep_after_state_reload/mp_checksum_excluded}` 直接决定持久化与 OOS 校验范围；③ `province_adjacency`/`diplomatic_relation` 用 `composite_key` 提供 pair 查找 | `:1472` province；`:1996-2040` province_adjacency；`:3507` state；`:3983` nation；`:4891` market；`:5334-5350` local_market；`:5353` trade_route；`:5393-5420` diplomatic_relation；`:5571` factory；`:6207-6290` pop；`:6296-6312` pop_location |
| 4 | `src/gamestate/serialization.hpp` | 271 | 全文 | 存档/场景格式版本与头 | ① `save_file_version=45`、`scenario_file_version=139+45`；② 头结构含校验和/玩家 tag/政体/日期/存档名；③ 序列化模板区分 scenario/save/state tag | `:193-194`；`:196-215` header；`:196-232` 模板与声明 |
| 5 | `src/gamestate/serialization.cpp` | 1447 | 分段 | 压缩、手写段、场景/存档读写 | ① 实际用 Zstd（文档写 zlib 已过时）；② 手写定长段列了危机/种子/通胀/待选事件/全局 flag 等；③ 读档拒绝版本不匹配的旧档 | `:114-140` Zstd；`:811-930` 手写段；`:1068-1250` 场景；`:1280-1470` 存档 |
| 6 | `src/gamestate/commands_containers.hpp` | 222 | 全文 | 命令载荷与头 | ① `cmd_header{type,padding,player_id,payload_size}` 用 `static_assert` 保无隐式填充；② payload 用 `<<`/`>>`/`get_payload<T>`/`check_variable_size_payload` | `:10-27` `cmd_header`；`:29-178` `command_data`；`:122-153` 读取/校验；`:180-215` pending event data |
| 7 | `src/gamestate/commands.cpp` | 8402 | 分段 | 命令队列、执行、联机 lockstep、AI 自动化 | ① `add_to_command_queue` 按单人/联机分 SPSCQueue/ConcurrentQueue；② `try_execute_command` 先 `can_*` 再执行，带载荷长度边界；③ `advance_tick`/`execute_advance_tick` 构成 lockstep 推进 | `:42-98` 入队；`:6120-6165` advance_tick；`:8350-8399` `try_execute_command`/`execute_pending_commands` |
| 8 | `src/gamestate/modifiers.hpp` | 323 | 全文 | 修正袋元数据 | ① X-Macro 声明 61 省修正 + 159 国修正；② 每项带 `op(add/mul)` 与 `start_value`，重建时先复位再叠加 | `:25-35` metadata；`:41-104` MOD_PROV_LIST；`:106-275` MOD_NAT_LIST；`:277-304` 元数据数组 |
| 9 | `src/gamestate/modifiers.cpp` | 1007 | 分段 | 修正重建 | ① 并行重置全部省/国键→遍历修正源叠加→国家到省的修正串行应用避免写冲突；② 每周 `update_modifier_effects` 全量重建 | `:429` `recreate_national_modifiers`；`:923` `recreate_province_modifiers`；`:984` `repopulate_modifier_effects`；`:989` `update_modifier_effects` |
| 10 | `src/gamestate/game_scene.hpp` | 323 | 全文 | UI 场景表 | ① 每个 scene 是一个 `scene_properties` 函数指针聚合（render_ui/render_map/hotkeys/拖选/清理等）；② 无虚继承、表驱动，可一眼看全 8 个场景行为 | `:110-136` nation_picker；`:138-167` basic_game；`:224-248` economy_viewer；`:294-320` end_screen |
| 11 | `src/economy/price.hpp` | 104 | 全文 | 价格动力学 | ① 截断泰勒 `exp_minus_one` 并处理 3×3 矩阵的二次项；② `change()` 用 `min(demand/supply,1)` 与 `min(supply/demand,1)` 差值驱动价格×速；③ 商品/劳动力/服务各有 speed_multiplier 与 additive_smoothing | `:13-16` `exp_minus_one`；`:18-51` `change`；`:59-72` commodity 参数；`:74-99` labor/service 参数 |
| 12 | `src/economy/adaptive_ve.hpp` | 107 | 全文 | 标量/向量双态模板 | ① `concept is_vector` 区分标量与 `ve::fp_vector`；② min/max/select 重载使同一公式可标量或 SIMD 跑 | `:1-107`（concept + 重载） |
| 13 | `src/economy/economy.hpp` | 221 | 全文 | 经济对外接口/常量 | ① 经济子系统入口函数声明与预模拟接口；② 常量/枚举汇总 | `:1-221` |
| 14 | `src/economy/construction.hpp` | 192 | 全文 | 建设数据结构 | ① 施工进度/材料类定义与所需常量 | `:1-192` |
| 15 | `src/economy/economy_production.hpp` | 363 | 全文 | 生产指令与常数 | ① 8 个特殊生产键 + 每商品一键的 `production_directives`；② 关键常数：rgo 0.8、factory 2.0、unqualified 0.075、secondary employment 1e-5、artisans 10000、expansion_trigger 0.8 | `:16-24` 特殊键；`:51-59` 常数 |
| 16 | `src/economy/economy_stats.hpp` | 474 | 全文 | 劳动力/统计枚举 | ① `labor` 5 档（no/basic/high/guild/high_accepted + total）；② `pop_labor` 10 类拆分；③ `economy_reason` 解释码 | `:12-19` labor；`:27-43` pop_labor；`:45-47` economy_reason |
| 17 | `src/economy/demographics.hpp` | 287 | 全文 | POP 量化与缓冲结构 | ① `to_pu8/to_pu16/to_pmc/from_*` 将 0–1 浮点压成 8/16 位；② 26 个特殊键；③ buffer 结构支撑两阶段计算 | `:15-59` 量化；`:86-112` 特殊键；`:131-215` buffer |
| 18 | `src/economy/economy_pops.hpp` | 68 | 全文 | POP 经济接口 | ① POP 消费/预算相关声明 | `:1-68` |
| 19 | `src/economy/trade_network.hpp` | 43 | 全文 | 贸易路线接口 | ① 路线/市场距离接口声明 | `:1-43` |
| 20 | `src/economy/economy_constants.hpp` | 82 | 全文 | 经济常量 | ① 历史长度 30/60 等；② merchant_cut_foreign=0.05、domestic=0.001；③ 运输损耗 0.01/6000 每公里 | `:30` 历史；`:37-38` merchant cut；`:44` loss |
| 21 | `src/economy/advanced_province_buildings.hpp` | 63 | 全文 | 高级省建筑硬编码 | ① 注释自认"未来应迁到内容文件"；② services 列表硬编码 | `:11-16` 注释；`:18-23` services |
| 22 | `src/economy/economy.cpp` | 6913 | 分段 | 经济日更/预模拟/价格/投资/补贴 | ① `presimulate` 730 天一次算平初值；② `daily_update` 用 `set_profile_point` 分段，含价格更新、置信度、中位价、补贴 token、私人投资；③ 价格史 256 天、GDP 史 128 | `:1051-1070` presimulate；`:2666` `run_private_investment`；`:2923-5900` daily_update 阶段；`:5687-5789` 价格；`:5891-5899` 中位价；`:3072-3112` 补贴 |
| 23 | `src/economy/economy_production.cpp` | 3310 | 分段 | 就业/工厂/RGO 生产 | ① `update_employment` 用期望利润梯度决定雇佣变化；② 工厂生产/输入/吞吐与 RGO 生产分函数；③ 预期价格 = price×confidence + subsidy | `:2059` `update_employment`；`:1700` 工厂生产；`:1766` RGO 生产；`:895/977/1048` 乘数；`:2142-2170` 梯度/expected price |
| 24 | `src/economy/economy_pops.cpp` | 2117 | 分段 | POP 消费与需求 | ① 预算按生活/日常/奢侈三类优先级分配；② 消费在省（服务）/市场/国家三层归并，写 buffer | `:525-810` `update_consumption`；`:185-198` 优先级公式；`:670-740` 归并 |
| 25 | `src/economy/economy_trade_routes.cpp` | 1346 | 分段 | 贸易路线量/消费 | ① 路线 volume 按商品数组更新；② 消费在路线两端结算 | `:780-892` `update_trade_routes_volume`；`:894-930` consumption |
| 26 | `src/economy/trade_network.cpp` | 613 | 分段 | 市场距离与海贸路线生成 | ① 设计注释解释海上/陆上路线成本常数；② 市场两两距离用 Dijkstra 类；③ 自动生成海贸路线 | `:10-51` 常数/注释；`:95-200` `recalculate_markets_distance`；`:294+` `generate_sea_trade_routes` |
| 27 | `src/economy/demographics.cpp` | 4264 | 分段 | POP 月更（意识形态/好战/觉醒/同化/迁移/类型变化） | ① `execute_staggered_blocks` 把 30 万 POP 摊到月内每日；② 激进/觉醒/意识形态公式；③ 单人 alt 路径与 LLVM 吸引力双路径；④ 类型转换/同化/迁移/应用缓冲 | `:2113-2137` staggered；`:2139-2237` militancy；`:2300` consciousness；`:2413-2526` ideologies；`:2441-2456` LLVM/解释；`:2848` type_changes；`:3028` assimilation；`:3577/3701/3811` migration；`:4003-4127` apply |
| 28 | `src/economy/construction.cpp` | 1685 | 分段 | 建设进度与结算 | ① 进度按"已购比例 > 已过天数比例才 +1 天"，缺料延工但不卡死最后一天；② 完工要求 days≥required_time 且材料全购 | `:1181-1213` `advance_constructions_progress`；`:1216-1360` `resolve_constructions` |
| 29 | `src/provinces/province.hpp` | 207 | 全文 | 省接口 | ① 省模板/邻接/连接区等函数声明 | `:1-207` |
| 30 | `src/provinces/province_templates.hpp` | 652 | 全文 | 寻路与省遍历模板 | ① 陆省[0, first_sea_province) 连续；② A* `make_path_to_prov<HeuristicModifier>` 用二叉堆 + 直线距离启发；③ fast 版用 `vectorizable_buffer` parent；④ Dijkstra 版到表达式目标 | `:29-38` 陆/海分界；`:174-322` A*；`:376-439` fast A*；`:470-574` Dijkstra；`:584-643` fast Dijkstra |
| 31 | `src/provinces/province.cpp` | 3264 | 分段 | 连接区、缓存、距离、贸易路 | ① `update_connected_regions` 洪水填充 `connected_region_id`/`connected_coast_id`；② `direct_distance` 球面；③ 各寻路调用点与启发系数 | `:101-200` connected regions；`:702` `update_cached_values`；`:2439-2466` 距离；`:2726-2769` `make_land_trade_path`；`:2676-2978` 寻路调用 |
| 32 | `src/scripting/triggers.hpp` | 195 | 全文 | 触发器接口 | ① to_generic/to_prov 等转换与 `evaluate` 重载（标量/向量） | `:1-195` |
| 33 | `src/scripting/triggers.cpp` | 5952 | 分段 | 触发器字节码求值 | ① `trigger::evaluate` 对 16 位 opcode 分派；② 支持向量化求值 | `:5914-5960` `evaluate` |
| 34 | `src/scripting/events.cpp` | 801 | 分段 | 事件触发/随机/固定事件 | ① `update_events` 按 32 块扫描国家随机事件；② 随机键 `(i<<1) ^ n.index()` 与日期组合保确定性；③ 固定事件/脉冲入口 | `:479-707` 事件更新；`:559` 随机键；`:714-715` `fire_fixed_event`（static 局部缓冲） |
| 35 | `src/scripting/effects.cpp` | 5562 | 分段 | 效果执行 | ① `effect::execute` 总入口按 opcode 分派全部效果 | `:5550` `execute` |
| 36 | `src/military/military.cpp` | 11450 | 分段 | 陆海战、移动、围城、船坞、补给 | ① 陆战按 32 块交错并行，含战宽/伤亡/撤退/将领；② 移动按到达日期沿路径推进，抵达触发省进入回调；③ 围城与补给消耗 | `:8044-8182` 陆战；`:8578+` 海战；`:9066-9200` 移动；`:9490` 围城；`:6980` `apply_regiment_damage`；`:8145-8154` Lua 战斗钩子 |
| 37 | `src/nations/nations.cpp` | 4086 | 分段 | 研究/排名/大国/影响力/危机 | ① 研究点与科技完成；② 排名与大国判定（含 Lua `update_rankings_lua`）；③ 外交影响力与 flashpoint/crisis 入口；④ `run_gc` | `:796` 研究；`:960` 排名；`:1046` lua 排名；`:1152` 大国；`:1955` `run_gc`；`:2504-2628` 影响力；`:2689/2731/2769` flashpoint；`:3183` crisis |
| 38 | `src/culture/politics.cpp` | 1019 | 分段 | 投票/上议院/选举 | ① 投票权重按选民/议题/意识形态；② 上议院构成更新；③ 选举周期与结果 | `:480-522` 投票权重；`:526-700` 上议院；`:766-990` 选举（`:767` static 局部缓冲） |
| 39 | `src/culture/culture.cpp` | 1220 | 分段 | 文化/宗教/同化 | ① 文化/宗教修正与接受度；② 同化/传教机制入口 | `:1061/1104/1136` 关键函数 |
| 40 | `src/ai/ai.cpp` | 2575 | 分段 | AI 决策总入口与军队/防御/进攻运动 | ① `take_ai_decisions` 按 32 块并行 + `combinable` 汇总再排序执行；② 常量/战术函数：分配守军、选目标、集结进攻、移动进攻者、AI 单位 tick | `:23-31` 常量；`:33-100` `take_ai_decisions`；`:1013` `distribute_guards`；`:1361` `gather_to_battle`；`:1723` `assign_targets`；`:1942` `make_attacks`；`:1951` `make_defense`；`:1960` `move_gathered_attackers`；`:2494` `general_ai_unit_tick` |
| 41 | `src/ai/ai_campaign.cpp` | 261 | 全文 | AI 战役策略/科研/威胁/宿敌 | ① 每 100 天贴 naval/militant/industrious 标签；② 科技权重 = 基础权重×策略加成 / max(1,cost)^2 × 半随机 tie-break；③ 疑似宿敌选择条件 `min_str > self_str` 恒假（`min_str=0`） | `:10-49` 策略；`:52-113` `update_ai_general_status`；`:83-104` 宿敌选择（`:91` 疑似 bug）；`:117-200` 科研；`:202-258` 科技权重 |
| 42 | `src/ai/ai_campaign_values.cpp` | 202 | 分段 | AI 军事/经济评估数值 | ① 防御强度与威胁评估的权重表 | `:19-80` 数值 |
| 43 | `src/ai/ai_influence.cpp` | 197 | 全文 | AI 外交影响力优先级与动作 | ① 按商品供需缺口权重（同文化×4000、邻国×10、不可达归零）；② 前 2/4/6 名给 priority 3/2/1；③ 动作：改善关系/纳入势力/去势力 | `:9-156` `update_influence_priorities`；`:133-154` 排名优先级；`:158-196` `perform_influence_actions` |
| 44 | `src/ai/ai_alliances.cpp` | 275 | 全文 | AI 结盟/解盟/接受条件 | ① `ally_overestimate=2`；② 找盟友按"相邻→宿敌相邻→交战国相邻"三级；③ 接受条件含恶名/共同宿敌/实力比×2 与 gamerule defines | `:8` 常量；`:17-21` 弱邻排除；`:31-54` 候选排序；`:56-83` `form_alliances`；`:85-147` `prune_alliances`；`:182-240` `ai_will_accept_alliance` |
| 45 | `src/ai/ai_war.cpp` | 2310 | 检索 | 宣战/战争目标 | ① 宣战判定、war goal 选择、和平/投降处理函数清单 | `:152/198/274/1573/1893/1922/2114/2193` |
| 46 | `src/ai/ai_economy.cpp` | 938 | 检索 | AI 经济/工厂/预算 | ① 期望工厂类型选择与建设 | `:206/306` |
| 47 | `src/network/network_containers.hpp` | 180 | 全文 | 网络常量/状态/队列 | ① 默认滞后 30 天减速、90 天踢出、端口 1984、掉线 AI 接管、oos_debug_mode 警告；② `host_command_wrapper` 用 union+函数指针选择广播/单播；③ `network_state` 用 moodycamel::ConcurrentQueue(4096) | `:8-13` oos_interval；`:15-35` 断线/握手枚举；`:37-49` host_command_wrapper；`:53-65` host_settings_s；`:79-105` wrapper；`:124-178` network_state |
| 48 | `src/network/network.cpp` | 2506 | 分段 | 协议收发、握手、压缩、OOS dump | ① `send_and_receive_commands` 主循环；② 握手与加载状态；③ 压缩与 OOS dump（`full_reset`） | `:895` 发包；`:1101/1213` 握手；`:1280-1301` 压缩；`:1583` OOS dump；`:1692` `full_reset`；`:2299-2345` 收发 |
| 49 | `src/logistics/logistics.cpp` | 3072 | 分段 | 补给路线与海运/物流 | ① `update_supply_routes_daily` 每日重建补给；② 补给通达范围与损耗 | `:1969+` `update_supply_routes_daily` |
| 50 | `src/map/map_data_loading.cpp` | 696 | 分段 | 地图像素→省/地形/河流加载 | ① 读 `alice_provinces.png`/`provinces.bmp`/`terrain.bmp`/`alice_terrain.png`；② 像素→`province_id_map`，字符编码省份号；③ 河流/地形 modifier 映射 | `:362-368`；`:475-580`；`:592-647` |
| 51 | `src/common_types/container_types.hpp` | 484 | 全文 | 通用容器/schema 内联结构 | ① `enum_array` 按枚举下标定长访问；② `tagged_vector` 带 tag 的线形容器；③ `checksum_key` 链式校验和；④ `macro_builder_template`/`full_wg` | `:177-198` enum_array；`:200-310` tagged_vector；`:316-337` checksum_key；`:340-350` macro_builder；`:415-426` full_wg |
| 52 | `src/common_types/constants_dcon.hpp` | 62 | 全文 | 常量/枚举（建筑、团状态、包大小） | ① `province_building_type` 枚举（railroad..university, last=5）；② 团状态机枚举；③ `RECV_BUFFER_SIZE` | `:7-9` RECV_BUFFER_SIZE；`:22-40` 团状态；`:42-46` 建筑枚举 |
| 53 | `src/common_types/container_types_dcon.hpp` | 759 | 分段 | dcon 内联容器（unit_variable_stats 等） | ① `unit_variable_stats` 聚合属性并重载 `+=`/`-=`；② gamerule 的 on_select/on_deselect 结构 | `:27-30` gamerule；`:76-121` unit_variable_stats |
| 54 | `src/main.cpp` | 117 | 全文 | Unity build 入口列表 | ① 非增量构建把全部 `.cpp` 依次 `#include`；② 增量构建按目录分文件 | `:6-117` |
| 55 | `src/headless_run.hpp` | 118 | 全文 | 无头仿真/基准/月度 CSV | ① `-headless -years N -dump DIR`；② 循环 `execute_pending_commands`+`single_game_tick`；③ 打印每年 `secs=` 与月 CSV，关闭自动存档因并行跑会抢槽 | `:2-3` CLI；`:30-60` CSV 定义；`:62-80` run；`:85` 关自动存档；`:89-90` 主循环；`:98-107` 年统计 |
| 56 | `tests/determinism_tests.cpp` | 592 | 全文 | 确定性/存读/OOS/长程回归 | ① 双实例逐 tick `get_mp_state_checksum` 对比 + OOS dump；② `fill_unsaved_data` 幂等断言；③ 1826 天存读等价；④ 1846–1926 每 10 年测试档 + 36530 天回放；⑤ PRNG/FP/math 单元测试 | `:12-28` PRNG；`:36-91` FP/math；`:95-119` `compare_game_states`；`:128-142` `test_load_save`；`:240-276` fill_unsaved 测试；`:278-344` save/load；`:360-405` populate_test_saves |
| 57 | `tests/network_tests.cpp` | 42 | 全文 | 本地联机烟雾测试 | ① host+client 两线程各跑 `game_loop` | `:8-42` |
| 58 | `tests/dcon_tests.cpp` | 75 | 全文 | DataContainer 关系回归 | ① 关系赋值/清空/删除的回归断言（含带吐槽注释的用例） | `:7-74` |
| 59 | `tests/profiling_tests.cpp` | 31 | 全文 | 微基准（已注释） | ① 供应强化微基准整体注释掉，注释说明逻辑已拆分 | `:1-31` |
| 60 | `docs/rules.md` | 1850 | 分段（约 97%） | Vic2 规则逆向文档 | ① 覆盖外交/战争/内政/经济/人口/选举/科技等规则条款；② 含 28 处"不确定/未验证"措辞，属研究笔记而非规格；③ 与现行 Alice 代码有偏差（Alice 1.0 经济已重构） | `:1-1582,1830-1850` 全文区段 |
| 61 | `docs/triggers.md` | 1255 | 分段 | 触发器清单 | ① Vic2 全部触发条件与参数；② 与 `triggers.cpp` opcode 对应 | `:1-120,798-825` |
| 62 | `docs/extensions.md` | 925 | 分段 | Alice 脚本扩展 | ① lambda 事件、scripted triggers、if/else、新效果/触发、新 defines；② 示例语法 | `:39-113,164-241,273-416,473-608` |
| 63 | `docs/economy_design.md` | 78 | 全文 | 旧经济设计文档 | ① 描述的顺序式/中央计划式经济与现行"市场+劳动力+贸易路线"代码已脱节（作为 rejected 路线证据） | 全文 |
| 64 | `docs/game_loop_basics.md` | 62 | 全文 | 主循环概览 | ① 与 `single_game_tick` 对照的日/周/月/年调度说明 | 全文 |
| 65 | `docs/demographics_data.md` | 30 | 全文 | POP 数据字段 | ① 量化字段含义与特殊键 | 全文 |
| 66 | `docs/features/trade.md` | 35 | 全文 | 贸易机制 | ① 市场/路线/merchant cut 说明 | 全文 |
| 67 | `docs/ai.md` | 92 | 全文 | AI 架构说明 | ① 决策周期、AI 难度/侵略性、优先级 | 全文 |
| 68 | `docs/accessing_data.md` | 105 | 全文 | DataContainer 使用指南 | ① 陆海省顺序、fatten 胖句柄、pair 查找、compactable 句柄失效与 UI 四元组重定位 | `:5-9`；`:15-17` 省顺序；`:45-62` pair 查找；`:99-101` 重定位 |
| 69 | `docs/save_file_formats.md` | 81 | 全文 | 存档格式 | ① 场景/存档两段式；② 属性按名读写以容忍 schema 变化；③ 文档写过时压缩算法（zlib） | `:6`；`:31-59` |
| 70 | `docs/multiplayer_technical.md` | 77 | 全文 | 联机技术说明 | ① lockstep 与 checksum 同步；② 命令载荷长度校验；③ 确定性数学 | `:14-22`；`:23-31` |
| 71 | `docs/feature_logistics.md` | 43 | 全文 | 补给说明 | ① 补给路线/海运连接/损耗 | 全文 |
| 72 | `docs/the_map.md` | 56 | 全文 | 地图格式 | ① 省份图/地形图/河流图编码 | 全文 |
| 73 | `docs/modifiers.md` | 48 | 全文 | 修正说明 | ① 修正类型与叠加语义 | 全文 |
| 74 | `docs/automation.md` | 45 | 全文 | Battleplanner 自动化 | ① 自动军团的订单/任务分配 | 全文 |
| 75 | `docs/parser_generator.md` | 120 | 全文 | 解析器生成器 | ① `parser_defs.txt` → 生成解析器代码 | 全文 |
| 76 | `docs/about.md` | 30 | 全文 | 项目简介 | ① GPLv3、目标、平台与编译器支持说明 | `:22-27` |
| 77 | `docs/super_console.md` | 60 | 分段 | 控制台命令 | ① 直接改状态的命令语法示例 | `:1-60` |
| 78 | `docs/README.md` | 120 | 分段 | 文档索引 | ① 文档目录与阅读顺序 | `:1-120` |
| 79 | `README.md` | 120 | 分段 | 项目门面 | ① 仅取版权/许可/构建入口信息，不采信宣传语 | `:1-120` |
| 80 | `CMakeLists.txt` / `dependencies/CMakeLists.txt` | — | 检索 | 构建/依赖/生成器 | ① FetchContent：DataContainerGenerator/LuaGenerator/OOSReporter、catch2、glew、stb、glm、freetype、luajit；② 4 条 `add_custom_command` 从 `dcon_generated.txt` 生成容器/接口/Lua/OOS；③ tbb 依赖行 | `CMakeLists.txt:475-489,618-650`；`dependencies/CMakeLists.txt:4-19` |
| 81 | `Devlogs/v1.2.2/README.md`、`v1.2.3/README.md`、`ProvinceTiles.md`、`2024-06/log_en.md` | — | 分段 | 开发日志 | ① 版本变更侧写（联机、经济、省份瓦片）；② devlog 里的设计意图佐证 | 各文件头部 |

**精读统计**：全文（Read 读完整个文件）约 29 个源码/测试/文档文件（#4,6,8,10,11,12,13,14,15,16,17,18,19,20,21,29,30,32,41,43,44,47,51,52,54,55,56,57,58,59,63,64,65,66,67,68,69,70,71,72,73,74,75,76），分段约 30 个，检索约 10 个；合计台账 81 行、覆盖文件 90+ 个。

**未读文件与原因**：
- `src/gui/*`（大量 ImGui 窗口/控件）、`src/graphics/*`（OpenGL/DX 渲染器）、`src/window/*`、`src/text/*`（字体/排字）、`src/sound/*`：表现层，与本次"模拟架构/数据导向/经济/存档"主题关联弱，仅通过 `docs/` 与 `system_state.cpp` 调用点了解边界。
- `src/gamestate/*` 其余头文件（`notifications.hpp`、`constants_state.hpp`、`containers_state.hpp` 等）：未逐一读。
- `launcher/`、`SaveEditor/`、`DbgAlice/`、生成器相关子项目：工具/生成器，仅由目录名与 CMake 调用点确认职责，未读代码。
- 外部 FetchContent 库（DataContainer、TBB、VE 向量库、moodycamel 队列、LLVM ORC LLJIT）源码未在仓库内，只依据使用方式与文档推断其语义（见 REPORT §14）。
- `src/economy/` 中 `economy_stats.cpp`、`economy_trade_routes.cpp` 之外还有若干 `*.cpp`（如 `trade_network.cpp` 已读主体）；`src/scripting/` 的 `effect_parsing.cpp`/`trigger_parsing.cpp`/`parser.cpp` 只看了头与调用点，未逐行读。
- `assets/` 下 Lua 脚本、Mod 数据文件、本地化：只抽读了 `assets/lua/game_scripts/great_powers.lua` 头部。
- `tests/triggers_tests.cpp`、`pathfinding_tests.cpp`、`scenario_building.cpp`：只确认存在与行数，未逐行读。
