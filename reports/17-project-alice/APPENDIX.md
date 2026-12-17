# 17-project-alice 附录（APPENDIX）

> 项目：Project Alice（`repos/17-project-alice`，commit `54f1003e2720ecd09144eccc2465008f06bf4e78`，GPLv3）。
> 本附录所有 `路径:行号` 均为仓库内相对路径（`repos/17-project-alice/` 为根），已用 `sed -n`/`grep -n` 逐条核对；标记 `[推断]` 者为基于代码的推理而非代码明示。本附录为 `REPORT.md` 与 `ESSENCE.md` 的查表手册，不重复论述。

---

## A. 核心数据结构字段表

### A.1 DataContainer schema（`src/gamestate/dcon_generated.txt`，54 objects / 78 relationships）

| 对象（schema 行） | 存储策略 | 关键字段（摘录） | 关系/备注 |
|---|---|---|---|
| `province`（`:1472`） | `contiguous`（上限 17000） | `owner`、`controller`、`state_membership`、`is_coastal`、`is_land`、`terrain`、`climate`、`province_definition` 等 | 陆省 0..first_sea_province-1、海省之后（`docs/accessing_data.md:15-17`） |
| `province_adjacency`（`:1996-2040`） | `compactable` | `province_a`、`province_b`（关系列）、`is_coastal`?、`overlord`? 等字段以实际 schema 为准 | `multiple{2}` + `composite_key`，提供 `get_province_adjacency_by_province_adjacency_pair` 类查找；`first`/`second` 双向 |
| `state_instance`（state，`:3507`） | `contiguous` | `province_membership`、`owner`、`capital_province`? 等 | 省份与国家之间的归属层 |
| `nation`（`:3983`） | `erasable`（上限 2000） | `tag`、`capital`、`government`、`ruler`、`culture`、`religion`、`flags`、`unit_stats`（`:4162-4163`，`array{unit_type_id}{sys::unit_variable_stats}`）、`unit_type_flags`（`:4167`） | 关系：持有省、外交关系、科技/发明、修正列表 |
| `market`（`:4891`） | `erasable`（上限 6000） | 所属州/市场中心、市场成员省关系、商品价格/数量数组（价格等大量经济数组存于此或随 economy 容器） | 与 `local_market` 1:1 |
| `local_market`（`:5334-5350`） | 见 schema | 与 `market` 一一对应，保存本地市场特有数据 | 关系 `market`→`local_market` |
| `trade_route`（`:5353`） | `erasable`（上限 80000） | `volume`（`array{commodity_id}{float}`）、起点/终点、类型（陆/海）、所属市场等 | 路线量更新见 `economy_trade_routes.cpp:780-892` |
| `diplomatic_relation`（`:5393-5420`） | `compactable` | `first`、`second`、关系值/状态字段 | `composite_key` → `get_diplomatic_relation_by_diplomatic_pair(a,b)`（`docs/accessing_data.md:45-62`） |
| `factory`（`:5571`） | `erasable`（上限 100000） | `factory_type`、`state`、`province`、`nation`、所有者/雇佣/产出相关数组、`factory_level`? 等 | 生产/雇佣见 `economy_production.cpp` |
| `pop`（`:6207-6290`） | `compactable`（上限 300000） | 省/文化/宗教/类型归属；`uconsciousness`、`umilitancy`、`uliteracy`（uint16 量化）、`uemployment`（uint8）、`udemographics`（`array{pop_demographics_key}{uint8}`）、`size` 等 | 量化见 `demographics.hpp:15-59`；删除后句柄失效 |
| `pop_location`（`:6296-6312`） | 见 schema | POP 在省中的位置/数量关系 | 对应 `pop_location` 关系对象 |
| `commodity`（`:318`） | `contiguous` | `rgo_amount`、`money_rgo`、`is_local`、`cost`、`consumption_category` 等 | 商品参数默认 `price_properties::commodity`（`price.hpp:59-72`） |
| `factory_type`（`:563`） | `contiguous` | 输入/输出商品、基础雇佣、效率等 | 对应 `factory_input/output` 关系 |
| `national_event`（`:6313`） | — | 事件定义/触发/选项 | 另见 `provincial_event`（`:6363`）、`free_national_event`（`:6398`）、`free_provincial_event`（`:6469`） |
| `gamerule`（`:6609`，及 `container_types_dcon.hpp:24-30` 的 `gamerule_option`） | — | 选项名、`on_select_lua_function`、`on_deselect_lua_function`（`container_types_dcon.hpp:27-28`） | 对应 `defines` 里的 gamerule 映射 |
| `unit_type_id`（`make_index`，`:12`） | `uint8_t` 索引 | 属性聚合在 `sys::unit_variable_stats`（`container_types_dcon.hpp:89-130`，重载 `+=`/`-=`/`==`） | 国家按 `unit_type_id` 存 `unit_stats`（`:4162-4163`） |

> 注：表中未逐字段列出全部对象字段（schema 7490 行）；"见 schema"表示该对象属性区未在本附录逐行摘录，只确认其存在与关系。完整字段以 `dcon_generated.txt` 对应行为准。

### A.2 C++ 侧核心结构

| 结构 | 位置 | 关键成员 | 用途 |
|---|---|---|---|
| `sys::state` | `system_state.hpp` | `dcon::data_container world`（`:750`）、`defines`（`:754`）、`game_seed`（`:890`）、`ugly_ui_game_interaction_hack`（`:912`）、`ui_cache`（`:934`）、原子旗标/SPSC 队列（`:941-953`） | 整个游戏状态与线程共享句柄 |
| `network::host_settings_s` | `network_containers.hpp:53-65` | `alice_lagging_behind_days_to_slow_down=30`、`alice_lagging_behind_days_to_drop=90`、`alice_host_port=1984`、`alice_place_ai_upon_disconnection=1`、`alice_oos_check_interval=monthly`、`oos_debug_mode=false` 等 | 主机规则 |
| `network::host_command_wrapper` | `network_containers.hpp:37-49,79-105` | `cmd_data`、`selector_arg`（union：client/player）、`selector_function`（nullptr=广播）、`host_execute` | 主机转发命令 |
| `network::network_state` | `network_containers.hpp:124-178` | `server_outgoing_commands`/`client_outgoing_commands`（`moodycamel::ConcurrentQueue`，容量 4096）、`receive_buffer[RECV_BUFFER_SIZE]`、`receiving_payload`、`out_of_sync`/`reported_oos`/`handshake`/`finished`、`clients_loading_state_changed`/`any_client_loading_flag` | 网络状态机 |
| `command::cmd_header` | `commands_containers.hpp:10-27` | `type`、`padding`、`player_id`、`payload_size` | 命令帧头（无隐式填充） |
| `command::command_data` | `commands_containers.hpp:29-178` | header + payload 缓冲；`operator<<`/`>>`、`push_span`、`push_string_view`、`get_payload<T>()`、`check_variable_size_payload`、`check_atleast_variable_size_payload` | 命令帧 |
| `scene_properties` | `game_scene.hpp:110-320` | `get_root`、`rbutton_province`、`on_province_selected`、`allow_drag_selection`、`handle_hotkeys_key_down/up`、`render_ui`、`render_map`、`on_game_state_update`、`clean_up`、`borders`、`enforced_pause`、`is_lobby` 等函数指针/标志 | 8 个场景的行为表 |
| `price_properties` | `price.hpp:59-99` | 商品 `speed_multiplier=0.02`、`additive_smoothing=0.0075`、`min`；劳动力/服务 `smoothing=1`；`change_fast` 倍率 200/100 | 价格动力学常数 |
| `sys::unit_variable_stats` | `container_types_dcon.hpp:89-130` | build_time、maximum_speed、attack_or_gun_power、supply_consumption 等并重载 `+=`/`-=`/`==` | 单位属性袋 |
| `sys::gamerule_option` | `container_types_dcon.hpp:24-30` | `name`、`on_select_lua_function`、`on_deselect_lua_function` | 游戏规则选项 |
| `economy_stats` 枚举 | `economy_stats.hpp` | `labor`（`:12-19`：no_education=0..high_education_and_accepted=4, total=5）、`pop_labor`（`:27-43`，10 类）、`economy_reason`（`:45-47`） | 劳动力/统计解释 |
| `province_building_type` 等 | `constants_dcon.hpp:42-46` | `railroad, fort, naval_base, bank, university, last=5, factory...` | 省建筑枚举 |
| `demographics` buffering | `demographics.hpp:131-215` | 意识形态/议题/晋升/同化/迁移等 buffer 字段 | 两阶段计算 |
| `cheap_container` 家族 | `container_types.hpp` | `enum_array`（`:177-198`）、`tagged_vector`（`:200-310`）、`checksum_key`（`:316-337`）、`macro_builder_template`（`:340-350`）、`full_wg`（`:415-426`） | 枚举下标访问、带 tag 线形容器、链式校验和、编译期类型构造 |

### A.3 存储与访问语义补充（读 schema 时最容易踩错的六件事）

1. **句柄稳定性取决于存储策略**：`contiguous` 表的 id 永不复用，适合作为"世界常量"或外部长期引用（省、州、商品、工厂类型）；`erasable` 表删除后槽位可能立刻被新实体占用，老 id 会"指向别人"，因此外部索引（如商店/通知里的引用）必须随删除一起清理；`compactable` 表删除会移动后续行，所有现存 id 都可能变化，仓库约定在跨帧暂存时存业务键而非 id（POP 用省、文化、宗教、类型四元组，`docs/accessing_data.md:99-101`）。
2. **容量上限写在 schema 中**：省 17000、国家 2000、市场 6000、路线 80000、工厂 100000、POP 300000、省邻接 28000（见 `dcon_generated.txt:1472,3983,4891,5353,5571,6207,1996` 附近对象声明）。这些上限同时决定生成容器的定长数组规模与 id 类型宽度，Mod 想突破上限只能重生成。
3. **字段 tag 是跨切面开关**：`scenario` 决定字段是否来自场景文件初始化；`save` 决定是否写入存档；`keep_after_state_reload` 决定场景重载时是否保留运行期值；`mp_checksum_excluded` 决定是否排除在联机校验和之外。新增一个运行期缓存字段时，若忘记排除校验和，可能把"无害的展示派生值"纳入联机比对而产生 OOS；若标成 `save` 则增大存档体积。
4. **关系遍历的方向**：关系定义两端后，生成器在每端生成 `for_each_*`/`in_*` 形式的遍历入口；一对多关系按句柄取集合，双向多对多同时提供按 pair 的查找（如 `diplomatic_relation` 的 `get_*_by_diplomatic_pair`）。遍历集合时不要假设有序，除非 schema 声明了顺序或代码使用排序后的索引存储。
5. **胖句柄不是存储**：`dcon::fatten` 只在栈上把 id 包装成带成员访问的对象；把胖句柄存进容器是低效且易错的，应存 id。同理 `state.world.*_get_*` 返回的值拷贝对基本类型是值，对 id 本身也是值，写入必须调用 `*_set_*` 或经生成的可写访问器。
6. **校验和的范围**：`get_save_checksum` 覆盖所有带 `save` 的字段（用于存读一致性）；`get_mp_state_checksum` 进一步排除 `mp_checksum_excluded` 字段（用于联机比对）；`get_state_checksum` 的覆盖范围与前两者不同（定义在 `system_state.cpp:5592-5627` 一带），测试里对比的是联机校验和，而"fill_unsaved_data 不改变 save checksum"的断言针对存档校验和——两者不能混用。

---

## B. 关键常量参数表

| 常量/参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| 速度档 1–4（ms/tick） | 2000 / 750 / 250 / 125 | `src/parsing/defines.hpp:663-666` | 速度 5 为不封顶；`game_loop` 读取 |
| `alice_economy_presim_days` | 730.0 | `src/parsing/defines.hpp:773` | 场景加载时预模拟天数（`economy.cpp:1051-1070`） |
| `alice_needs_scaling_factor` | 200000.0 | `src/parsing/defines.hpp:681` | POP 需求缩放分母 |
| `alice_eval_ai_mil_everyday` | 0.0 | `src/parsing/defines.hpp:717` | AI 军力评估是否每日（默认按周） |
| `alice_rgo_per_size_employment` | 10000.0 | `src/parsing/defines.hpp:715` | RGO 单位规模雇佣基准 |
| `alice_rgo_generate_distribution` | 1.0 | `src/parsing/defines.hpp:716` | RGO 产出分配开关 |
| `alice_research_points_on_conquer_base` | 0.75 | `src/parsing/defines.hpp:719` | 征服获得研究点系数 |
| 商品价格 `speed_multiplier` | 0.02 | `price.hpp:59-72` | 每 tick 价格变化速率 |
| 商品价格 `additive_smoothing` | 0.0075 | `price.hpp:59-72` | 供需比平滑项 |
| 商品预模拟快进倍率 | 200× | `price.hpp:59-72` | `change_fast` |
| 劳动力价格 `smoothing` | 1 | `price.hpp:74-88` | 劳动力快进倍率 100× |
| 价格置信度增量 | 1/365（预模拟 3/365），下限 1e-4、上限 1 | `economy.cpp:5776-5787` | 置信度更新 |
| 价格绝对值夹取 | [1e-12, 1e12] | `economy.cpp`（`:5776-5787` 一带） | 防溢出 |
| 历史长度 | 256 天价格史 / 128 GDP 史 | `economy_constants.hpp:30` 附近及 `economy.cpp` | 与经济统计相关 |
| `merchant_cut_foreign` | 0.05 | `economy_constants.hpp:37-38` | 外贸抽成 |
| `merchant_cut_domestic` | 0.001 | `economy_constants.hpp:37-38` | 内贸抽成 |
| 贸易运输损耗 | 0.01 / 6000 每公里 | `economy_constants.hpp:44` | 路线损耗系数 |
| `rgo_profit_to_wage_bound` | 0.8 | `economy_production.hpp:51-59` | RGO 工资/利润边界 |
| `factory_profit_to_wage_bound` | 2.0 | `economy_production.hpp:51-59` | 工厂工资/利润边界 |
| `unqualified_throughput_multiplier` | 0.075 | `economy_production.hpp:51-59` | 无资格工人产出系数 |
| `secondary_employment_output_bonus` | 1/100000 | `economy_production.hpp:51-59` | 次级就业产出加成 |
| `artisans_per_employment_unit` | 10000 | `economy_production.hpp:51-59` | 工匠就业单位 |
| `expansion_trigger` | 0.8 | `economy_production.hpp:51-59` | 工厂扩产触发 |
| 省修正项数 / 国修正项数 | 61 / 159 | `modifiers.hpp:41-104,106-275` | X-Macro 元数据表 |
| `ally_overestimate` | 2 | `ai_alliances.cpp:8` | AI 对盟友实力估计倍率 |
| 敌对宿敌实力窗口 | 0.5×~1.5× 本国军力分 | `ai_campaign.cpp:83-104` | `min_str=0.0f` 疑似 bug（`:91`） |
| 影响力排名优先级 | 前 2/4/6 名 → priority 3/2/1 | `ai_influence.cpp:133-154` | 每半年重算 |
| 影响力同文化加成 | +1 后 ×4000；同文化组 ×4；邻国 ×10；已有势力 ÷4 | `ai_influence.cpp:65-121` | 见 `:81-87` |
| 结盟弱邻门槛 | 兵力 < 己方 20% 排除 | `ai_alliances.cpp:17-21` | |
| 结盟接受实力比 | 请求方实力×2 ≥ 自方 | `ai_alliances.cpp:182-240` | 另含恶名 < 0.75×badboy_limit |
| 主机端口 / 队列容量 / 接收缓冲 | 1984 / 4096 / 262144 字节 | `network_containers.hpp:53-65,124-131`；`constants_dcon.hpp:7-9` | 联机 |
| 滞后减速/踢出阈值 | 30 天 / 90 天 | `network_containers.hpp:53-65` | 主机设置 |
| `save_file_version` / `scenario_file_version` | 45 / 139+45=184 | `serialization.hpp:193-194` | 存档/场景格式 |
| 位置哈希模数 | `days_in_month`（随月） | `system_state.cpp:5274-5413` | 月更交错分日 |
| 块并行数 | 32 块（AI 决策、事件、陆战等） | `ai.cpp:33-100`、`events.cpp:479-707`、`military.cpp:8044-8182` | `execute_staggered_blocks` |
| 每块执行次数 | `executions_per_block = 16 / ve::vector_size` | `src/economy/demographics.cpp:2113` | 向量化调度（staggered blocks 使用点 `:2123,2133`） |

> 未逐一核对所有 `alice_*` defines（`src/parsing/defines.hpp` 663–800 行共约百项），上表仅摘取本报告正文引用过的项；完整表以源文件为准。

---

## C. 算法伪代码/公式（≥3 段）

### C.1 价格更新（`price.hpp:13-51,59-99`）

```
输入: demand, supply, current_price, speed_multiplier
p_sell = min(demand / (supply + smoothing), 1)
p_buy  = min(supply / (demand + smoothing), 1)
x = p_sell - p_buy                       // x ∈ [-1, 1]
// 截断泰勒展开的 exp(x)-1 近似，三阶精度：
delta = 1 + x * (0.5 + x / 6)            // 等价于 1 + 0.5x + x²/6
new_price = clamp(current_price * delta * speed_multiplier, 1e-12, 1e12)
```

预模拟时 `speed_multiplier` 乘以 200（商品）或 100（劳动力），其余相同。

### C.2 价格置信度（`economy.cpp:5776-5787`）

```
r = current_price / next_price
confidence = clamp(confidence * min(r, 1/r) + 1/365, 1e-4, 1)
// 预模拟阶段 +3/365 回升
// 使用时：expected_price = price * confidence + subsidy
```

### C.3 建设进度（`construction.cpp:1181-1213,1216-1360`）

```
total_required = Σ_i cost[i]
purchased      = Σ_i min(purchased[i], cost[i])
goods_progress = purchased / max(total_required, eps)
if goods_progress > construction_days_progress:
    construction_days_progress += 1        // 每天最多推进 1 天
if construction_days_progress >= required_time
   and ∀i purchased[i] >= cost[i]:
       resolve_construction(...)           // 完工/生效
```

### C.4 就业梯度（`economy_production.cpp:2059-2170` 描述性伪码）

```
// 对每一类劳动力/工厂岗位：
satisfaction = workers_optimism + (1 - workers_optimism) * workers_availability
expected_value = satisfaction * output_per_worker * price * sales_expected_rate
gradient = gradient_employment(expected_value, 0, 1, wage * (1 + aristocrats_greed))
delta_employment = gradient_to_employment_change(gradient, wage, ...)
// RGO: 单位 1 处用 rgo_profit_to_wage_bound=0.8；工厂: factory_profit_to_wage_bound=2.0
```

### C.5 确定性随机键（`events.cpp:559`、`ai_campaign.cpp:186-188`、`determinism_tests.cpp:12-28`）

```
random(key) = hash(game_seed, key)          // 无状态；同 seed 同 key 必同值
事件扫描键  = (block_id << 1) ^ nation_index ^ date_key
AI 科技键   = nation_id * option_id.value 或 nation_id
```

### C.6 市场距离与海贸路线（`trade_network.cpp:10-51,95-200,294+`）

```
recalculate_markets_distance(state):
    以每个 market 的省成员为源，沿 province_adjacency 做多源最短路（含陆/海代价）
    写 market_pair 距离表，供路线产生与损耗计算使用
generate_sea_trade_routes(state):
    对跨海且满足条件的市场对，按距离/商品参数生成/更新 trade_route
贸易损耗成本 = 0.01 / 6000 * 距离（economy_constants.hpp:44）
```

> 注：`trade_network.cpp` 的最短路具体代价函数与阈值常数未逐行核对，C.6 是结构级伪码[归纳]。

### C.7 省份 A*（`province_templates.hpp:174-322`）

```
make_path_to_prov<H>(state, start, end, adjacent_pred, end_pred, cost_fn, init_a, init_b, weight, H):
    open = min-heap(order by f = g + H * direct_distance(p, end))
    push(start, g=0)
    while open not empty:
        p = pop_min()
        if end_pred(p): return reconstruct(p)
        for q in adjacency(p):
            if not adjacent_pred(p, q): continue
            ng = g[p] + cost_fn(p, q)
            if ng < g[q] and q not closed:
                parent[q] = p; g[q] = ng; push(q)
    return empty
// fast 变体：用 vectorizable_buffer parent，不维护完整堆序（可能非最优）
```

### C.8 省份连通区缓存（`province.cpp:101-200`）

```
update_connected_regions(state):
    for each land province p: connected_region_id[p] = 未标记
    for each land province p:
        if connected_region_id[p] == 未标记:
            rid = 新编号
            BFS/队列: 沿陆上邻接把同连通块全部标记为 rid
    // 海岸连通区同理得到 connected_coast_id
    // 结果写回省派生缓存，供 is_overseas（不同洲且不同 connected_region_id）等判定使用
```

该算法是整图级重算，不为单省增量更新；地图/省份归属改动后由调用方负责使缓存失效（缓存有效性标志与 `update_cached_values` 在 `province.cpp:702` 一带）。

### C.9 AI 影响力优先级权重（`ai_influence.cpp:9-156`，每年 1 月 1 日与 7 月 1 日执行）

```
for each AI great power G:
    if G 已在某势力内: priority(G) = priority_one
    for each candidate C:
        w = Σ_commodity [ min(1, supply/demand) * (1 - demand_satisfaction) ]   // 商品缺口权重
        if C 已有势力归属: w /= 4
        if C.culture == G.culture: w = (w + 1) * 4000
        if C 与 G 同文化组:        w *= 4
        if C 可被 G 宣战且已有势力: w *= 1000
        if C 与 G 相邻:             w *= 10
        if C 不可达（不相邻、非海岸、无邻国在 G 势力内）: w = 0
    按 w 降序排序，前 2 名 priority_three，3–4 名 priority_two，5–6 名 priority_one
```

动作阶段 `perform_influence_actions`（`:158-196`）根据当前影响力与关系等级，在改善关系、移除对方势力、纳入势力、对可宣战对象去势力等选项中做选择，并受恶名上限约束。上式为按源码分支整理的结构级伪码[归纳]，阈值常数与所有特例分支以源文件为准。

### C.10 确定性检查的完整闭环（`determinism_tests.cpp:95-119,240-276`）

```
每 tick 结束:
    c1 = A.get_mp_state_checksum()
    c2 = B.get_mp_state_checksum()
    if c1 != c2:
        generate_full_oos_report(A, B) -> OOS_TEST.log + A_OOS_SAVE_STATE.bin + B_OOS_SAVE_STATE.bin
        fail("diverged at tick t")
    // 额外不变量：读档/派生值重建不得改变 save checksum
    before = A.get_save_checksum()
    A.fill_unsaved_data()
    assert(before == A.get_save_checksum())
```

### C.11 月更交错分日（`system_state.cpp:5274-5413`）

```
for each monthly_system with offset off:
    if (day_of_month(state.current_date) + off) % days_in_month(state.current_date) == 0:
        run(monthly_system)
```

每个子系统用不同 `offset`，把约 30 个 POP 月更子系统均匀摊到一个月内每一天，避免"月初头一天"出现单日尖峰，同时保证"同一天内执行顺序固定"，这是确定性仍成立的关键。

---

## D. 端到端调用链（≥1 条）

### D.1 从进程启动到第一帧模拟（`main.cpp` → `single_game_tick`）

1. `src/main.cpp:6-117`（非增量构建）：逐个 `#include` 各子系统 `.cpp`（unity build），编译为单一翻译单元；平台入口（`src/entry_point_win.cpp` / `entry_point_nix.cpp`）创建 `sys::state`（`system_state.cpp:49` 构造函数）、窗口与渲染上下文。
2. `state::on_create()`（`system_state.cpp:1191`）初始化 UI/渲染/声音/配置；`state::load_scenario_data(...)`（`:1916`）读场景，调用 `map_state.load_map_data`（`:2119`，实现于 `map/map_data_loading.cpp:362-368,475-580,592-647`）从像素图构建 `province_id_map` 与地形/河流 modifier。
3. 场景加载完成：`state::on_scenario_load()`（`system_state.cpp:4300`）建立 gamerule 映射、初始化 Lua 并执行组合脚本与游戏循环脚本（`:4326-4342`）；`#ifdef USE_LLVM`（`src/scripting/fif.hpp:13-22` 仅 `_WIN64`）起线程做 POP 吸引力函数 JIT（`:4352-4442`）；随后 `economy::presimulate(*this)`（`:3798` 调用，实现 `economy.cpp:1051-1070`）预跑 730 天。
4. 主循环：`state::game_loop()`（`system_state.cpp:5701`）在独立线程中按速度表（`src/parsing/defines.hpp:663-666`）循环：
   `command::execute_pending_commands(state)`（`:5714-5718` → `commands.cpp:8384-8399`：出队 → `try_execute_command` `commands.cpp:8350` → `can_*` 检查 → 执行）；
   满足节拍时调用 `state::single_game_tick()`（`:5742` → `:4937`）。
5. `single_game_tick()` 内首步：`current_date += 1`（`:4940`）→ 日期翻转触发场景切换检查（`:4943-4945`）→ 外交消息（`:4951`）→ POP 月更并行块（`:4957-5118`）→ `parallel_invoke` 主块（`:5135`）→ `economy::daily_update`（`:5200`）→ 建设（`:5209-5211`）→ 军事（陆/海战 `military.cpp:8044-8182,8578`；移动 `:9066-9200`；围城 `:9490`）→ 排名/大国/影响力（`:5236-5246`）→ AI（`:5251-5261`，`ai::take_ai_decisions` `ai.cpp:33-100`）→ 事件（`:5263`，`events.cpp:479-707`）→ 修正更新（`:5266-5271`，`modifiers.cpp:989`）→ 月更交错（`:5274-5413`）→ 年更（`:5417-5430`）→ Lua 日钩子（`:5514-5522`）→ 自动存档（`:5553-5569`）。
6. 渲染线程：`state::render()`（`:745`）等待/消费 `game_state_updated` 原子旗标（`:756`，定义 `system_state.hpp:941`），执行 `ui_state.queued_invocations`，若 `province_ownership_changed` 更新边界网格（`:760-769`），按当前场景的 `scene_properties` 函数表调用 `render_ui`/`render_map`（`game_scene.hpp:110-320`）。

### D.2 玩家命令端到端（以"宣战"为代表）

```
UI 按钮点击
  -> command::add_to_command_queue(state, cmd_data{type=declare_war, payload=...})   // commands.cpp:42-98
  -> [单人] SPSCQueue / [联机] ConcurrentQueue；主机另发 host_command_wrapper 广播（network_containers.hpp:79-105）
  -> game_loop 循环: execute_pending_commands(state)                                  // system_state.cpp:5714; commands.cpp:8384
  -> try_execute_command(state, cmd)                                                   // commands.cpp:8350
       if (!command::can_declare_war(state, ...)) return false;
       command::execute_declare_war(state, ...);   // 改 diplomatic_relation/war 表、发通知
  -> 下次 single_game_tick 中 nations::update 与 AI/事件读取新状态
  -> 联机: 两端分别算 get_mp_state_checksum() (system_state.cpp:5592 之后) 并比对；
     失配 -> network::generate_full_oos_report (determinism_tests.cpp:95-119; network.cpp:1583)
```

---

## E. 证据锚点索引（符号 + 路径:行号，≥30 条）

> 每条均在 `repos/17-project-alice/` 下核对存在；`✓` 表示已用 `sed -n` 确认该行内容匹配符号。

| # | 符号/主题 | 路径:行号 | 核对 |
|---|---|---|---|
| 1 | `sys::state::single_game_tick` | `src/gamestate/system_state.cpp:4937` | ✓ |
| 2 | `sys::state::game_loop` | `src/gamestate/system_state.cpp:5701` | ✓ |
| 3 | `get_save_checksum` | `src/gamestate/system_state.cpp:5592` | ✓ |
| 4 | `state::fill_unsaved_data` | `src/gamestate/system_state.cpp:4647` | ✓ |
| 5 | `state::on_scenario_load` | `src/gamestate/system_state.cpp:4300` | ✓ |
| 6 | LLVM JIT 线程 | `src/gamestate/system_state.cpp:4352-4442` | ✓ |
| 7 | `state::render` | `src/gamestate/system_state.cpp:745` | ✓ |
| 8 | `economy::presimulate` 调用点 | `src/gamestate/system_state.cpp:3798` | ✓ |
| 9 | `economy::daily_update` 调用点 | `src/gamestate/system_state.cpp:5200` | ✓ |
| 10 | `lua_on_daily_tick` 循环 | `src/gamestate/system_state.cpp:5514` | ✓ |
| 11 | 场景切换判定 | `src/gamestate/system_state.cpp:4943` | ✓ |
| 12 | `parallel_invoke` 主块 | `src/gamestate/system_state.cpp:5135` | ✓ |
| 13 | `army_group_update_tasks` / `distribute_tasks` | `src/gamestate/system_state.cpp:6190,6259` | ✓ |
| 14 | 影响力优先级半年调用 | `src/gamestate/system_state.cpp:5427,5456` | ✓ |
| 15 | AI 建设/预算月更日 18/19 | `src/gamestate/system_state.cpp:5353,5356` | ✓ |
| 16 | `world` 成员 | `src/gamestate/system_state.hpp:750` | ✓ |
| 17 | `game_seed` | `src/gamestate/system_state.hpp:890` | ✓ |
| 18 | `ugly_ui_game_interaction_hack` | `src/gamestate/system_state.hpp:912` | ✓ |
| 19 | 原子旗标/SPSC 队列 | `src/gamestate/system_state.hpp:941-953` | ✓ |
| 20 | schema province | `src/gamestate/dcon_generated.txt:1472` | ✓ |
| 21 | schema province_adjacency | `src/gamestate/dcon_generated.txt:1996-2040` | ✓ |
| 22 | schema nation / unit_stats | `src/gamestate/dcon_generated.txt:3983,4162-4163` | ✓ |
| 23 | schema market / local_market / trade_route | `src/gamestate/dcon_generated.txt:4891,5334-5350,5353` | ✓ |
| 24 | schema factory / pop | `src/gamestate/dcon_generated.txt:5571,6207-6290` | ✓ |
| 25 | schema `diplomatic_relation` | `src/gamestate/dcon_generated.txt:5393-5420` | ✓ |
| 26 | `make_index{unit_type_id}` | `src/gamestate/dcon_generated.txt:12` | ✓ |
| 27 | `save_file_version` 常量 | `src/gamestate/serialization.hpp:193-194` | ✓ |
| 28 | 存档 Zstd 压缩 | `src/gamestate/serialization.cpp:114-140` | ✓ |
| 29 | 手写定长段 | `src/gamestate/serialization.cpp:811-930` | ✓ |
| 30 | 命令头 `cmd_header` | `src/gamestate/commands_containers.hpp:10-27` | ✓ |
| 31 | `command_data` 载荷读写 | `src/gamestate/commands_containers.hpp:29-178` | ✓ |
| 32 | `add_to_command_queue` | `src/gamestate/commands.cpp:42-98` | ✓ |
| 33 | `advance_tick` / `execute_advance_tick` | `src/gamestate/commands.cpp:6120-6165` | ✓ |
| 34 | `try_execute_command` | `src/gamestate/commands.cpp:8350-8399` | ✓ |
| 35 | 修正类别枚举/元数据表 | `src/gamestate/modifiers.hpp:25-35,41-104,106-275` | ✓ |
| 36 | `update_modifier_effects` | `src/gamestate/modifiers.cpp:989` | ✓ |
| 37 | `scene_properties` 场景表 | `src/gamestate/game_scene.hpp:110-320` | ✓ |
| 38 | `price_properties::change` | `src/economy/price.hpp:18-51` | ✓ |
| 39 | 商品/劳动力参数 | `src/economy/price.hpp:59-99` | ✓ |
| 40 | `economy_production` 常数 | `src/economy/economy_production.hpp:51-59` | ✓ |
| 41 | 生产指令特殊键 | `src/economy/economy_production.hpp:16-24` | ✓ |
| 42 | 劳动力枚举 | `src/economy/economy_stats.hpp:12-19` | ✓ |
| 43 | `pop_demographics` 量化 | `src/economy/demographics.hpp:15-59` | ✓ |
| 44 | `presimulate` 实现 | `src/economy/economy.cpp:1051-1070` | ✓ |
| 45 | 价格/置信度更新 | `src/economy/economy.cpp:5687-5789` | ✓ |
| 46 | `update_employment` | `src/economy/economy_production.cpp:2059` | ✓ |
| 47 | 工厂/RGO 生产 | `src/economy/economy_production.cpp:1700,1766` | ✓ |
| 48 | 工厂输入/吞吐/产出乘数 | `src/economy/economy_production.cpp:895,977,1048` | ✓ |
| 49 | `update_consumption` | `src/economy/economy_pops.cpp:525` | ✓ |
| 50 | 贸易路线量/消费 | `src/economy/economy_trade_routes.cpp:780-930` | ✓ |
| 51 | 市场距离重算 | `src/economy/trade_network.cpp:95-200` | ✓ |
| 52 | POP 月更 staggered blocks | `src/economy/demographics.cpp:2113-2137` | ✓ |
| 53 | 好战/觉醒/意识形态 | `src/economy/demographics.cpp:2139,2300,2413` | ✓ |
| 54 | LLVM/解释双路径吸引力 | `src/economy/demographics.cpp:2441-2456` | ✓ |
| 55 | 建设进度 `advance_constructions_progress` | `src/economy/construction.cpp:1181-1213` | ✓ |
| 56 | `resolve_constructions` | `src/economy/construction.cpp:1216-1360` | ✓ |
| 57 | 省连通区 `update_connected_regions` | `src/provinces/province.cpp:101-200` | ✓ |
| 58 | 寻路模板 `make_path_to_prov` | `src/provinces/province_templates.hpp:174-322` | ✓ |
| 59 | 寻路调用点 | `src/provinces/province.cpp:2676` | ✓ |
| 60 | `trigger::evaluate` | `src/scripting/triggers.cpp:5914-5960` | ✓ |
| 61 | 事件扫描 `update_events` | `src/scripting/events.cpp:479-707` | ✓ |
| 62 | `effect::execute` | `src/scripting/effects.cpp:5550` | ✓ |
| 63 | 陆战 `update_land_battles` | `src/military/military.cpp:8044-8182` | ✓ |
| 64 | 移动 `update_movement` | `src/military/military.cpp:9066-9200` | ✓ |
| 65 | `reset_unit_stats`/`apply_base_unit_stat_modifiers` | `src/military/military.cpp:509,518` | ✓ |
| 66 | Lua 战斗钩子 | `src/military/military.cpp:8145` | ✓ |
| 67 | 排名/大国/影响力 | `src/nations/nations.cpp:960,1152,2504-2628` | ✓ |
| 68 | `run_gc` | `src/nations/nations.cpp:1955` | ✓ |
| 69 | 投票/上议院/选举 | `src/culture/politics.cpp:480-522,526-700,766-990` | ✓ |
| 70 | `ai::take_ai_decisions` | `src/ai/ai.cpp:33-100` | ✓ |
| 71 | AI 战术链函数 | `src/ai/ai.cpp:1013,1361,1723,1942,1951,1960,2494` | ✓ |
| 72 | AI 策略/宿敌/科研 | `src/ai/ai_campaign.cpp:10-49,52-113,117-200` | ✓ |
| 73 | 疑似恒假条件 `min_str > self_str` | `src/ai/ai_campaign.cpp:91` | ✓ |
| 74 | 影响力优先级/动作 | `src/ai/ai_influence.cpp:9-156,133-154,158-196` | ✓ |
| 75 | 结盟/解盟/接受 | `src/ai/ai_alliances.cpp:8,56-83,85-147,182-240` | ✓ |
| 76 | AI 工厂选择/建设 | `src/ai/ai_economy.cpp:206,306` | ✓ |
| 77 | 主机设置 `host_settings_s` | `src/network/network_containers.hpp:53-65` | ✓ |
| 78 | `host_command_wrapper` | `src/network/network_containers.hpp:37-49,79-105` | ✓ |
| 79 | `network_state` 队列/缓冲 | `src/network/network_containers.hpp:124-178` | ✓ |
| 80 | OOS dump / `full_reset` | `src/network/network.cpp:1583,1692` | ✓ |
| 81 | 收发主循环 | `src/network/network.cpp:2299-2345` | ✓ |
| 82 | 补给路线日更 | `src/logistics/logistics.cpp:1969+` | ✓ |
| 83 | 地图像素加载 | `src/map/map_data_loading.cpp:362-368,475-580,592-647` | ✓ |
| 84 | `enum_array`/`tagged_vector`/`checksum_key` | `src/common_types/container_types.hpp:177-198,200-310,316-337` | ✓ |
| 85 | `unit_variable_stats` / gamerule 选项 | `src/common_types/container_types_dcon.hpp:89-130,24-30` | ✓ |
| 86 | `province_building_type` / `RECV_BUFFER_SIZE` | `src/common_types/constants_dcon.hpp:42-46,7-9` | ✓ |
| 87 | unity build 入口 | `src/main.cpp:6-117` | ✓ |
| 88 | `headless::run` | `src/headless_run.hpp:62-116`（`-headless` 说明 `:2-3`；循环 `:89-90`；年统计 `:98-107`） | ✓ |
| 89 | `compare_game_states` | `tests/determinism_tests.cpp:95-119` | ✓ |
| 90 | `test_load_save` / `do_fill_unsaved_values_test` | `tests/determinism_tests.cpp:128-142,240-276` | ✓ |
| 91 | 存读等价 / 10 年测试档 | `tests/determinism_tests.cpp:278-344,360-405` | ✓ |
| 92 | 速度/经济/AI defines | `src/parsing/defines.hpp:663-666,681,715-719,773` | ✓ |
| 93 | `USE_LLVM` 仅 `_WIN64` | `src/scripting/fif.hpp:13-22` | ✓ |
| 94 | `economy_design.md`（旧设计） | `docs/economy_design.md:1-78` | ✓ |
| 95 | `accessing_data.md` 省顺序/胖句柄/重定位 | `docs/accessing_data.md:5-9,15-17,45-62,99-101` | ✓ |
| 96 | 存档格式文档 | `docs/save_file_formats.md:6,31-59` | ✓ |
| 97 | 联机技术文档 | `docs/multiplayer_technical.md:14-22,23-31` | ✓ |
| 98 | 规则逆向文档 `rules.md` | `docs/rules.md:1-1582,1830-1850` | ✓ |
| 99 | 扩展语法文档 | `docs/extensions.md:39-113,273-416,473-608` | ✓ |
| 100 | CMake 生成器/依赖 | `CMakeLists.txt:475-489,618-650`；`dependencies/CMakeLists.txt:4-19` | ✓ |

---

## F. 术语/枚举速查

| 术语/枚举 | 含义 | 出处 |
|---|---|---|
| DataContainer / dcon | 外部生成式 SoA 实体容器库；schema 驱动生成 id、关系、序列化、并行遍历 | `dcon_generated.txt`、`docs/accessing_data.md` |
| contiguous / erasable / compactable | 表存储策略：稳定不删 / 删后槽位复用 / 删后前移紧凑（外部句柄失效） | `dcon_generated.txt` 各对象 `storage_type`；`docs/accessing_data.md:99-101` |
| fatten | 由 id 构造胖句柄，提供成员访问语法糖 | `docs/accessing_data.md:5-9` |
| `tag{scenario/save/keep_after_state_reload/mp_checksum_excluded}` | 字段参与场景/存档/状态重载/联机校验和的开关 | `dcon_generated.txt` 各字段 |
| FIF | 项目自研中间语言（用于 POP 吸引力等），可解释或 LLVM JIT | `src/scripting/fif.hpp:13-22`；`system_state.cpp:4352-4442` |
| `USE_LLVM` | 仅 `_WIN64` 定义，开启 JIT | `src/scripting/fif.hpp:13-22` |
| `labor` 枚举 | 0 no_education、1 basic_education、2 high_education、3 guild_education、4 high_education_and_accepted、5 total | `src/economy/economy_stats.hpp:12-19` |
| `pop_labor` | 10 类工人拆分（用于工资/就业统计） | `economy_stats.hpp:27-43` |
| `economy_reason` | 经济数值变动原因编码（UI 解释用） | `economy_stats.hpp:45-47` |
| `province_building_type` | railroad、fort、naval_base、bank、university（last=5）、factory… | `src/common_types/constants_dcon.hpp:42-46` |
| `local_market` | 与 market 1:1 的本地市场 | `dcon_generated.txt:5334-5350` |
| `trade_route.volume` | 按 `commodity_id` 索引的 `float` 数组，记录路线运量 | `dcon_generated.txt:5353` |
| `alice_speed_1..4` | 游戏速度档（2000/750/250/125 ms） | `src/parsing/defines.hpp:663-666` |
| `alice_economy_presim_days` | 预模拟天数（730） | `src/parsing/defines.hpp:773` |
| `alice_needs_scaling_factor` | 需求缩放分母（200000） | `src/parsing/defines.hpp:681` |
| `mp_checksum_excluded` | 不参与联机校验和的字段标签 | `dcon_generated.txt`（多字段） |
| lockstep `advance_tick` | 联机每周/回合推进同步命令 | `commands.cpp:6120-6165` |
| OOS | Out Of Sync；失配时生成报告与状态 dump | `determinism_tests.cpp:95-119`；`network.cpp:1583` |
| `host_settings_s.alice_lagging_behind_days_to_drop` | 客户端落后 90 天踢出 | `network_containers.hpp:53-65` |
| Battleplanner / `automated_army_group` | 玩家可用的自动化军团任务系统 | `system_state.cpp:6190,6259`；`docs/automation.md` |
| `gamerule_option.on_select_lua_function` | 规则选项选择时触发的 Lua 函数名 | `container_types_dcon.hpp:27` |
| `trigger_key` / `effect_key` / `value_modifier_key` | 16 位脚本字节码索引（`make_index` uint16） | `dcon_generated.txt:17-19`；`triggers.hpp` |
| `pop_type_*_fns` | JIT 编译后的 POP 吸引力函数句柄 | `demographics.cpp:2441-2456`；`system_state.cpp:4352-4442` |
| `first_sea_province` | 海省起始索引（陆省在前） | `docs/accessing_data.md:15-17` |
| `connected_region_id` / `connected_coast_id` | 省份连通区/海岸区洪水填充结果 | `province.cpp:101-200` |
| `ve::fp_vector` / `mask_vector` / `vectorizable_buffer` | 向量库类型；标量/向量双态 | `adaptive_ve.hpp:1-107`；`province_templates.hpp` |
| `genesis` / `scenario` / `save` 文件 | 三类持久化入口：原始场景构建、Mod 场景文件、运行存档；版本号见 `serialization.hpp:193-194` | `serialization.cpp:1068-1470` |
| `presimulate`（预模拟） | 场景加载后离线推进 730 天经济，使价格/就业接近稳态 | `economy.cpp:1051-1070`；`system_state.cpp:3798` |
| `price_confidence`（价格置信度） | 衡量当前价格可信度的 0–1 因子，用于消费/投资/生产的预期价格折算 | `economy.cpp:5776-5787` |
| `production_directives`（生产指令） | 8 个特殊键加每商品一键，控制生产优先级 | `economy_production.hpp:16-24` |
| `labor` 分档与 `pop_labor` | 前者是劳动力市场 5 档，后者是统计用的 10 类工人拆分 | `economy_stats.hpp:12-19,27-43` |
| `ruling_party` / 上议院 / 选举 | 政治制度模块：投票权重、上议院构成、选举周期 | `politics.cpp:480-522,526-700,766-990` |
| `influence`（影响力/势力范围） | AI 与玩家可用的外交机制，按商品缺口与地理/文化亲疏打分 | `nations.cpp:2504-2628`；`ai_influence.cpp:9-156` |
| `flashpoint` / `crisis` | 外交危机链：事件触发 → 升级 → 解决/战争 | `nations.cpp:2689,2731,2769,3183` |
| `national_event` / `free_*_event` / `provincial_event` | 事件定义四类对象（国家级/省级，带/不带触发条件或随机池） | `dcon_generated.txt:6313,6363,6398,6469` |
| `on_action` / `fire_fixed_event` | 固定事件（脉冲/日期触发）的派发入口 | `events.cpp:714`；`system_state.cpp:5434-5482` |
| `Battleplanner` / `automated_army_group` | 玩家可用的自动军团与任务订单系统 | `system_state.cpp:6190,6259`；`docs/automation.md` |
| `set_profile_point` | 经济日更内的分段计时打点 | `economy.cpp:2923-5900` |
| `staggered blocks`（交错块） | 按 id 分块并把不同块摊到月内不同天执行，兼顾向量化与负载均衡 | `demographics.cpp:2113-2137`；`system_state.cpp:5274-5413` |

---

## G. 未验证项与存疑点

**证据分级说明**：本附录把结论分成四类并分别标注。第一类是"代码直接可见事实"——给出 `路径:行号` 且在本次调研中用读取工具核对过该行或该段内容，正文不作任何"可能/大概"的限定，例如 `single_game_tick` 位于 `system_state.cpp:4937`。第二类是"文档自述"——来自仓库 `docs/` 或 README 的描述，可能与代码有代差，引用时以代码为准并在正文中提示（例如 `docs/save_file_formats.md` 写 zlib 而 `serialization.cpp:114-140` 用 Zstd）。第三类是"归纳/推断"——由多段代码的结构与调用方式推出、但代码中没有一句直接陈述的内容，正文用 `[归纳]` 或 `[推断]` 标出，例如关于作者为何选择平滑价格而非均衡求解的动机分析。第四类是"未验证/存疑"——本次只读调研无法确认或没有运行验证的内容，集中列在下面。这样做的目的是让后续读者能一眼分辨哪些可以直接拿去用、哪些需要自己再到源码里确认；凡是没有把握的句子，本附录宁可写成存疑也不写成断言。

1. **DataContainer、concurrency（parallel_for/parallel_invoke/ConcurrentQueue）、`ve::` 向量库、moodycamel 队列、LLVM ORC**：均为 FetchContent 外部依赖（`CMakeLists.txt:475-489`；`dependencies/CMakeLists.txt:4-19`），仓库内无实现源码；本报告关于其内部行为（如 `execute_staggered_blocks` 切块细节、`parallel_for` 线程池）均为基于调用方式的描述性归纳，未读库源码。
2. **`ai_campaign.cpp:91` 疑似 bug**：`min_str` 初值 0.0f 且条件 `min_str > self_str` 恒假；是否存在其他途径写 `ai_rival` 未在本次阅读中完全确认；未运行代码验证。
3. **单人 alt 人口并行路径**：`system_state.cpp:5498-5510` 与 `demographics.cpp:924-2111` 的 `alt_*` 函数与主路径是否完全等价未逐行核对，存在潜在行为分叉风险。
4. **`docs/rules.md` 的可靠性**：全文约 1850 行，含约 28 处不确定/未验证措辞；其中所述经济规则与 Alice 1.0 现行"市场+劳动力+贸易路线"实现存在代差（对照 `docs/economy_design.md` 与 `economy.cpp:2923-5900`），不能当作现行规格。
5. **`docs/save_file_formats.md` 与实现不一致**：文档称 zlib，代码实际 Zstd（`serialization.cpp:114-140`），以代码为准；文档其余细节未逐条复核。
6. **`trade_network.cpp` 与 `economy.cpp` 的全量常量**：`trade_network.cpp:44-51` 存在如 `world_pop_1836`、`london_to_ny` 等硬编码校准值；仅读到引用，未系统提取全部"魔法常数"。
7. **建筑/单位/商品的完整数据表**：`assets/` 不含 Vic2 的 `common/`、`history/`、`map/` 数据文件，无法核对实际 goods/省模板数值；仅依据 schema 与代码枚举。
8. **GUI/渲染/声音/字体子系统**：`src/gui/*`、`src/graphics/*`、`src/window/*`、`src/text/*`、`src/sound/*` 未逐文件精读，只通过调用点确认边界。
9. **性能数字**：未运行任何基准（仓库脚本未执行、约束只读）；`headless_run.hpp` 能输出 `secs/year` 但无实测数据；`tests/profiling_tests.cpp` 微基准已被注释。
10. **测试集其余大文件**：`tests/triggers_tests.cpp`、`tests/pathfinding_tests.cpp`、`tests/scenario_building.cpp` 只确认存在与行数，未逐行读其用例。
11. **工具与外部程序**：`launcher/`、`SaveEditor/`、`DbgAlice/`、生成器子项目未读源码；其对主流程的影响为基于目录名与 CMake 的推测[推断]。
12. **存档旧版本迁移能力**：`serialization.cpp:1420-1422` 显示读档在版本不匹配时拒绝（`load_game` 开头校验），跨版本迁移是否完全不存在未进一步核查所有分支。
