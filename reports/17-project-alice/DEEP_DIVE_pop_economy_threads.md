# Project Alice 二次深挖：数据容器、POP 系统、经济与多线程调度

- 对象仓库：`repos/17-project-alice/`（下文所有 `路径:行号` 均相对于该仓库根目录；除特别说明外行号已用 `sed -n` / `grep -n` 现场核对）
- 只读参考：`reports/17-project-alice/REPORT.md`（主报告，§16.2 已有价格/就业/建设/POP 量化的第一层摘要，本文不重复其结论，只向下钻到容器、算法与并发契约层）
- 方法：未编译、未运行仓库代码；全部结论来自源码与 `docs/` 阅读。证据等级标注如下：
  - `[实证]` 源码字面可见，可复核；
  - `[源码注释]` 作者在注释/文档中的自述，可能过时；
  - `[推断]` 本文基于上下文推理，仓库中没有直接断言。
- 项目定位：Project Alice 是 Victoria 2 的开源重制，C++20，全局 `sys::state`，数据层为外部库 schombert/DataContainer 的代码生成架构（schema 在 `src/gamestate/dcon_generated.txt`，约 6 千余行），向量化经 `ve::` 抽象（AVX/scalar 双实现），并行经 `concurrency::`（TBB 风格接口，Linux 外部依赖）与 ve 向量化混合。

---

## 1. 数据容器与内存布局

### 1.1 四层容器体系总览

Project Alice 的内存布局不是“在业务代码里直接选 `vector`/`map`”，而是四层叠加：

| 层 | 位置 | 职责 |
|---|---|---|
| L1 代码生成存储层 | `src/gamestate/dcon_generated.txt`（schema）、外部库 DataContainer | 每个“对象类型”（pop、province、market…）生成一组 SoA 列 + 句柄类型（`dcon::province_id` 等），存储策略由 schema 指定 |
| L2 手写包装容器 | `src/common_types/container_types.hpp`、`container_types_dcon.hpp` | `tagged_vector<T,Tag>`、`enum_array<T,N>`、`fixed_size_vector<T,N>`、`commodity_set_base<N>`、`checksum_key`、`merge_sort` |
| L3 向量化与临时缓冲 | `ve::vectorizable_buffer<T,ID>`、`ve::contiguous_tags<ID>`、`ve::partial_contiguous_tags<ID>`、`src/common_types/adaptive_ve.hpp` | 按 id 连续切片做 SIMD 批处理；`concurrency::parallel_for` 把 id 区间切块分给线程 |
| L4 线程安全容器 | `src/common_types/SPSCQueue.h`、`moodycamel::ConcurrentQueue`、`std::mutex`/`std::atomic` | 跨线程（UI 线程 ↔ 游戏线程 ↔ 记录线程）消息与日志 |

理解 L1 是理解整个后端的前提。`sys::state` 中一切世界数据都挂在 `state.world`（`dcon::world`）上，业务代码“取一个 province 的 owner”写的是 `state.world.province_get_nation_from_province_ownership(pid)`——这是关系表的海量内联访问器，底下是列式数组 + 关系链表，不是指针图。

### 1.2 schema 统计（实测）

对 `src/gamestate/dcon_generated.txt` 做行首匹配统计（`^object\s*\{` 与 `^relationship\s*\{`）：

- object 定义 61 个，relationship 定义 79 个。
- object 存储策略：
  - `contiguous` 39 个（默认，很少显式写）：数组连续、只增不删、删除时靠“置空字段”逻辑软删（例如 `nation` 被吞并后保留尸体）；
  - `erasable` 19 个：允许物理删除，删除时内部做 swap-remove 并compact 关联；
  - `compactable` 3 个：`rebel_faction`、`movement`、`pop`（**仅这 3 个 object 声明 compactable**，见 schema `pop:6206` 附近）。
- relationship 存储策略：
  - 51 个不写 `storage_type`：单向或“unique anchor”关系（如 province→nation ownership、market→province），底层是单值列或紧凑链表，不保证可删；
  - `compactable` 22 个（如 `province_adjacency:1995` 上限 28000、`nation_adjacency:2044` 上限 4000、`local_market:5333` 上限 6000、`trade_route:5352` 上限 80000）；
  - `erasable` 6 个（`regiment:2064` 上限 32000、`army:2342` 上限 8000、`navy:2480` 上限 10000、`land_battle:2919` 上限 1000 等）。
- 字段级：
  - `index_storage{array}` 出现 80 处（定长小数组，随 object 内联存储，不堆分配）；
  - `type{vector_pool{...}{...}}` 出现 41 处（“池化 vector”，为每个 object 预留下限/上限的缓冲池）；
  - `bitfield` 出现 136 处（把所有 bool flag 挤进 1–2 个 64 位字，见 §1.10）；
  - `swappable{demographics}{demographics_alt}` 出现 3 处：`province:1631`、`state_instance:3547`、`nation:4244`。

**为什么要考察这些数字**：它们直接决定了代码的并行安全形状——`contiguous` 的 id 永不失效，`compactable` 的 id 在删除后可能被 swap 换人（`docs/accessing_data.md:99-101` 明确警告 pop id 不稳定，要跨 tick 引用人口必须存 `(province, culture, religion, pop_type)` 四元组而不是 `pop_id`）。主报告 §16 已有概览；这里补充的是**哪些类型可删、删除语义如何影响并行与缓存**。

### 1.3 三种 object 存储语义的实测含义

- `contiguous`（39 个）：`dcon::province_id` 等 id 就是数组下标，数据放进 `std::vector` 一列列铺开，只追加不移动，因此可在 `parallel_for` 里按 id 区间随便切片读，也可以把 id 当“永远有效”的引用存进别的结构。
- `erasable`（19 个，军队、海军、团、战斗、建设等“大量生灭”的实体）：物理删除会做 swap-remove；因此**迭代期间不能删**，代码里相应套路是“打标 `to_delete` → 串行倒序删”（见 `src/economy/trade_network.cpp:117` 的 `static tagged_vector<fixed_bool_t, trade_route_id> to_delete` 先标后倒序删；`src/military/military.cpp:8167-8173` 战斗 `front[0]` 空则标记，串行 `end_battle` :8176-8181）。
- `compactable`（3 个 object + 22 个 relationship）：语义介于二者，删除时同样会移动元素并更新所有它作为“目标”的关系引用。POP 是 compactable——所以大量并行代码对 pop 的写法都是“先按 `pop_id` 规格写向量化 buffer → 串行 apply”，因为并行删 pop 会撕裂下标（`src/economy/demographics.cpp:4127-4188` 的 `fixup_state_only_pops`/`remove_size_zero_pops`/`remove_small_pops` 全是串行收尾，位于每日 tick 尾部 :5120-5122）。

### 1.4 relationship 与 fat handle

- 关系在 schema 里也是双端链接：`relationship { name{province_ownership} ... }` 生成 `province_get_nation_from_province_ownership(pid)` 与 `nation_get_province_ownership(nid)` 两个方向访问器，以及 `for(auto po : nation_get_province_ownership(nid))` 的迭代器。关系本身有上限（如 `province_adjacency` 28000），达到上限时新建会静默失败——`province.cpp` 连通区构造里就有对应防御。
- `docs/accessing_data.md` 介绍 “fat handle”（`dcon::province_fat_id` 等）：把 id 与其地址上下文绑定的“厚句柄”，用于跨系统暂存“我指的是哪个实体”。`docs/accessing_data.md:1-105` 全文只有 105 行，核心就两点：fat handle 在遍历中能省一次查表；pop_id 不稳定，必须用四元组。
- `docs/datacontainer_serialization_tags.md`（15 行）列出 6 种序列化标签：`save`、`scenario`、`local_save`、`keep_after_state_reload`、`mp_checksum_excluded`、`mp_data`。MP 同步校验（checksum）会排除 `mp_checksum_excluded` 字段，并且**并行 scratch buffer 特意打了 `keep_after_state_reload + mp_checksum_excluded` 标签**（`dcon_generated.txt:4796-4808` 的 `nation_commodity_float_buffer_1/2/3` 等）——这就是“把临时缓冲寄存到 dcon 里以省分配、但又不想进存档和校验和”的做法。

### 1.5 L2 手写容器逐个点评（`src/common_types/container_types.hpp`，484 行）

| 容器/工具 | 位置 | 实现要点 | 评价 |
|---|---|---|---|
| `tagged_vector<T, Tag>` | `container_types.hpp:200-310` | `std::vector<T>` 外加强类型 tag id；`operator[]` 断言 `index < storage.size()`；`emplace_back/push_back` 返回 tag；`safe_get` 按需 resize。**没有代际（generation）、没有 none 语义、不保证稳定地址** | 轻量、适合顺序缓冲；不能当稳定 id 表 |
| `enum_array<T, N>` | `container_types.hpp:177` | `std::array<T, N>` 薄封装，给枚举下标用 | 简单 |
| `fixed_size_vector<T, N>` | `container_types_dcon.hpp:333-508` | 定容数组 + `remove_at` 用 swap+pop；`==` 用 `memcmp` 比较整块含 padding，构造时 `memset` 保证 padding 确定 | **全仓除定义外没有调用点**（grep 仅命中自身）——一个已死设计，探测时别误当主力容器 |
| `commodity_set_base<N>` / `small_commodity_set` | `container_types_dcon.hpp:522` / 约 :540 | 线性 `float[8] + commodity_id[8]`，`small_commodity_set` 为 6 槽；遍历顺序扫到 invalid id 即 break | 商品维度 N 极小（<10）时比 hash/vector 快，内联在 object 里；容量有上限，超限即丢 |
| `checksum_key` | `container_types.hpp:316` | 顺序敏感的 64 位滚动哈希 | 用于 MP 校验 |
| 自定义 `merge_sort` | `container_types.hpp:352-413` | 手写自底向上归并，**堆分配 `new element_type[rng_size]` 每次调用**（见 :397 附近） | 每 tick 可能抛堆分配，是潜在分配热点 |
| 各 `*_hash` | `container_types.hpp:103-172` | 基于 `ankerl::unordered_dense::hash<int32_t>` 的 id 哈希 | 配合 `anker unordered_dense::map` 使用 |
| `full_wg` | `container_types.hpp:415` | 全局 `wg` 数据槽结构 | 与 GUI 相关 |
| `ui::chat_message` | `container_types.hpp:438` | 用 `unique_ptr` 规避 64B 内联上限 | 说明作者在 64 字节上限约束下工作 |

另外 `container_types_dcon.hpp` 内几个“定长小结构”值得单独记：

- `provincial_modifier_definition`（`:144`）：22 个 `{float, offset}` 对；
- `national_modifier_definition`（`:179`）：24 个 `{float, offset}` 对；
- `unit_variable_stats`（`:89`）：单位变量统计基类；
- `player_value<24/64>`：玩家侧数值槽；
- `ship_in_battle`（`:602`）与 `battle_regiment`（`:652`）：**位域打包的战斗状态**——`ship_in_battle` 用 uint16 flags（`distance` 0x03FF 10 位、`mode` 0x1C00、`is_attacking` 0x2000、`type` 0xC000），`battle_regiment` 用 flags 打包 `dig_in`(0x3e0)、`crossing`(0x18)、`type`(0x6)、`is_attacking`(0x1)，整结构 8 字节。这是把“热路径上被数百万次扫描的状态”塞进 cache line 的典型手工 AoS→位域压缩。

### 1.6 schema 中值得注意的字段级容器选择

- `province`（`dcon_generated.txt:1471` 起）：
  - `building_level` `array{uint8_t}{uint8_t}`（`:1516`）：5 种 `province_building_type`（`constants_dcon.hpp:44`：railroad、fort、naval_base、bank、university）× 等级，uint8；
  - `current_modifiers` `vector_pool{90000}{sys::dated_modifier}`（`:1595`）：池化 vector，上限 90k 个带期限的 modifier；
  - `demographics:1624`、`demographics_alt:1628`、`swappable{demographics}{demographics_alt}:1631`（见 §2.2）；
  - 劳动市场字段族（`:1931-1973`）：`labor_price`、`labor_supply`、`labor_demand`、`labor_expected_pb`、`labor_actual_pb`、`labor_expected_ps`、`labor_actual_ps`、`pop_labor_distribution`——**V1.2.x 把 labour 市场下沉到 province 级**（`Devlogs/v1.2.3/README.md` 有说明），每个省 5 档教育水平 × 若干量。
- `factory_type`（`:562`）含 `std::array<production_type_bonus, max_production_type_bonuses=6>`（`:625`）。
- `pop_type`（`:1154`）含 `migration_target:1229`、`life_needs:1284`、`everyday_needs:1289`、`luxury_needs:1294`。
- `land_battle`（`:2919`）：`attacker_front_line/defender_front_line` 等 `std::array<military::battle_regiment, max_combat_width=30>`（`:3011-3026`，`constants_dcon.hpp:52`），`reserves` 用 `vector_pool{5000}{battle_regiment}`（`:3030-3034`）。**30 宽的定长数组 + 池化预备队**：战斗是每 5 天一次、可视化与结算同步扫描的结构，固定小数组最优。
- `market`（`:4891`，erasable 6000）：每商品字段成族——`supply:4918`、`demand:4923`、`intermediate_demand:4928`、`consumption:4933`、`stockpile:4938`、`government_stockpile:4943`、`gdp:4908`、`price:5126`、`price_confidence:5131`、`aggregated_demand_history:5163`、`aggregated_supply_history:5168`、`expected_probability_to_buy:5173`、`actual_probability_to_buy:5178`、`expected_probability_to_sell:5183`、`actual_probability_to_sell:5188`、`life_needs_costs:5195` 等。
- `nation`（`:3982`，erasable 2000）：`demographics:4237`、`swappable:4244`；以及一组并行 scratch：`commodity_float_buffer_1/2/3`（`:4796-4808`）、`unit_supply_and_build_commodity_float_buffer_1/2/3`（`:4814` 起）。
- `pop`（`:6206`，compactable 300000）：全字段见 §2.1。
- `province_adjacency:1995`（compactable 28000）、`nation_adjacency:2044`（compactable 4000）、`trade_route:5352`（compactable 80000）、`factory:5571`（erasable 100000）、`local_market:5333`（compactable 6000，unique-unique）、`war:3219`、`state_instance:3506`。

**规律总结**：
1. 实体的量级决定了 id 宽度和上限：pop/regiment/factory 用 18–20 位索引（上限 30 万/3.2 万/10 万），其他较小；
2. “每商品一组字段”的对象（market、nation buffer）直接把 `commodity_id` 当列下标——即 **market×commodity 是 SoA 中再套一层数组**；
3. 热字段用 uint8/uint16 定标（§2.1），冷字段用 float；
4. 给并行写结果预留的临时列一律放 dcon 里并打 `mp_checksum_excluded`，保证 MP 不同步但被存档保留。

### 1.7 并行临时缓冲与 `ve::vectorizable_buffer`

`dcon::world` 之外，最常用的临时结构是 `ve::vectorizable_buffer<T, ID>`：按 id 连续排布、可被 `ve::contiguous_tags`/`ve::partial_contiguous_tags` 切片向量化，大小随实体池增长（`resize` 后旧值不保证保留）。用法约定是“**先 resize、再并行填、再串行消费**”。

实际代码里更常见的是**复用 dcon 的 nation / market 级 float 缓冲**，并配合作者写的显式契约注释，例如：

- `src/economy/economy.cpp:1839-1841`：`populate_army_consumption` 复用 `unit_supply_and_build_commodity_float_buffer_1`；
- `src/economy/economy.cpp:1922-1928`：`populate_navy_consumption` 复用 buffer_2，并留注释 “Buffer 1 is already used in parallel by populating army demand”；
- `src/logistics/logistics.cpp:43-60`：`local_stockpile_available_goods_get/set` 复用 `market_commodity_float_buffer_1`，`nation_stockpile_...` 复用 `nation_commodity_float_buffer_1`；单位缓冲在 `:62-136`。

**这是一个隐式并行契约**：没有任何类型系统或断言保护“此刻没人在用 buffer 1”。`[推断]` 一旦新加一个使用相同 buffer 的 `parallel_invoke` 分支，就会出现难以复现的跨线程踩踏。第 4 章会把它列为最高优先级的避坑项。

### 1.8 线程安全容器与跨线程通道

- `SPSCQueue<Message, 2048>`（`src/common_types/SPSCQueue.h:44` 定义，`:122-137` 为 `try_emplace`，无锁、仅单生产者单消费者）：`sys::state` 中有 10 个此类队列（见 `src/gamestate/system_state.hpp:946-965`：`new_messages(2048)`、`new_n_event(1024)`、`new_military_events`、`new_ui_events` 等）。
- `moodycamel::ConcurrentQueue`：日志通道（`src/gamestate/system_state.hpp:969`）。
- `std::mutex game_state_resetting_lock`（`system_state.hpp:1017`）：新游戏/读档时挡住 UI 线程。
- `std::mutex ugly_ui_game_interaction_hack`（`system_state.hpp:912`）：主循环与 UI 交互的粗糙互斥（`system_state.cpp:5716`、`:5741` 加锁），名字就是作者的自嘲。
- `ui_cache`（`system_state.hpp:686`，实现 `system_state.cpp:686-740`）：独立线程（`src/gamestate/entry_point_win.cpp:358` 调 `process_update`）定期把游戏线程的只读值拷贝进 `std::atomic`/`ui_cached_vector`（`system_state.hpp:509-572`，用 `try_lock` 返回 `optional` 快照，避免阻塞游戏线程）。
- 原子同步变量：`system_state.hpp:940-954` 有 `game_state_updated`、`actual_game_speed` 等；`docs/game_loop_basics.md` 描述 `actual_game_speed.acquire/release` 与 `game_state_updated.exchange(acq_rel)` 的握手协议。
- `src/gamestate/notifications.cpp`（全文 21 行）：`post` 在 `:13` 调 `state.new_messages.try_emplace(std::move(m))`，即**向单生产者 SPSC 队列投递**；文件 `:8` 有 TODO “pre-filter”。通知 `message` 带 `std::function body`、`char const* title`（`notifications.hpp`）；`docs/game_loop_basics.md` 提醒 lambda 按值捕获别捕 `string`。
- `src/common_types/prng.cpp:8-18`：确定性随机用 Philox4x32 键控：`get_random(state, value_in)` 计数器 `{current_date.value, value_in, 0, 0}`、key `{game_seed, 0x3918CA23}`。

### 1.9 文档对数据布局的说明（逐篇）

`docs/` 下直接谈内存/布局的文档很少，且部分过时：

| 文档 | 行数 | 有效信息 |
|---|---|---|
| `docs/economy_design.md` | 78 | 旧版经济设计：第 3 行称 “little parallelism is possible”，与今天 `economy.cpp` 里几十处 `parallel_for` 矛盾，**已过时**；仍有效的是“daily update 的步骤顺序”与“两个价格（价格与价格信心）的问题”两节 |
| `docs/demographics_data.md` | 30 | 简述 demographics key 数值化存储 |
| `docs/accessing_data.md` | 105 | fat handle、`is_sea` 用 `index < first_sea_province` 判定、pop_id 不稳定须存四元组 |
| `docs/datacontainer_serialization_tags.md` | 15 | 6 种序列化标签（§1.4） |
| `docs/game_loop_basics.md` | 62 | 游戏线程与 UI 线程握手、SPSC 队列与通知捕获规则 |
| `docs/feature_logistics.md` | 43 | logistics 供给管线（§3.7） |
| `docs/ai.md` | 92 | AI 并行位置（`make_defense`/`make_attacks` 按国并行）与 TODO |
| `docs/multiplayer_technical.md` | 77 | MP 校验与命令流 |
| `docs/map_gamestate_interface.md`、`docs/the_map.md`、`docs/save_file_formats.md`、`docs/scenario_loading_order.md` | 17/56/81/70 | 地图/存档格式，与本文关系小 |
| `docs/extensions.md` | 925 | `alice_*` defines 的权威说明（`:478-544`） |
| `docs/rules.md` | 1850 | Vic2 逆向规则笔记（§5） |

### 1.10 位域结构与 inline 存储的小坑

- `fixed_event`（`src/nations/nations_state_containers.hpp:13`）：`int16 chance` + 2 字节 id + `trigger_key` + 2 字节 padding；`global_national_state`（`:33`）里多份 `std::vector<fixed_event>`，另有 `std::vector<dcon::bitfield_type> global_flag_variables` 与 `std::vector<nation_id> nations_by_rank`。
- `province::global_provincial_state`（`src/gamestate/containers_state.hpp:15`）：唯一用 `std::vector` 的省全局数据是 `canals`（`std::vector<dcon::province_adjacency_id>`）与 `canal_provinces`（`std::vector<dcon::province_id>`），及 `std::vector<bool> connected_region_is_coastal`、`ankerl::unordered_dense::map<modifier_id, gfx_object_id, modifier_hash>`（`:18`）。
- `fixed_size_vector` 的 `memcmp` 比较（`container_types_dcon.hpp:333-508`）意味着**结构体 padding 必须确定性清零**，否则解相等会随机 false——这是自定义定容容器的经典坑。
- `military_state_containers.hpp:10` 的 `supply_values` 含 `std::vector<province_id> supply_path`：这是少数在“每单位结构”里用动态 vector 的字段，也是补给路径运行时分配来源；同文件 `unit_definition:25` 继承 `unit_variable_stats`，`:50` 有 `static_assert` 大小，`global_military_state:68` 用 `tagged_vector<unit_definition, unit_type_id>`。
- `economy_common_api_containers.hpp:32` 的 `building_information` 有 `static_assert(sizeof == 104)`；`employment_record:9`、`construction_status:16`、`global_economy_state:105`（`building_definitions[max_building_types=5]`、`craftsmen_fraction = 0.8f`）、`gdp::breakdown:118`。
- `ship_in_battle`/`battle_regiment` 的位域见 §1.5。

---

## 2. POP 系统

### 2.1 pop 实体字段与量化（`dcon_generated.txt:6206-6295`）

| 字段 | 类型 | 行 | 说明（读写函数在 `src/economy/demographics.cpp:45-121`） |
|---|---|---|---|
| `poptype` | relation→pop_type | 6214 | 职业/类型（farmer、laborer、artisan、clerk、capitalist…） |
| `religion` / `culture` | relation | — | 宗教、文化 |
| `size` | float（以“整数人”为单位的标准化人口） | 6230 | 阈值删除：`<1.0f` 每日删（`:4170-4178`），`<20.0f` 每两年 4 月删（`:4180-4188`、`system_state.cpp:5442`） |
| `savings` | float | 6235 | 储蓄，可为负？实务上被 clamp ≥0（`economy_government.cpp:336-337`） |
| `uconsciousness` | uint16 | 6240 | 觉醒度 0–10，scale = 10/65535（`demographics.hpp:15-18`） |
| `umilitancy` | uint16 | 6245 | 好战度 0–10，同 scale |
| `uliteracy` | uint16 | 6250 | 识字率 0–1，scale 1/65535 |
| `uemployment` | uint8 | 6255 | 就业率 0–1，scale 1/255 |
| `satisfaction` | float | 6259 | **单 float 存三阶层需求满足**（§2.5） |
| `upolitical_reform_desire` | — | 6265 | 政治改革倾向 |
| `usocial_reform_desire` | — | 6270 | 社会改革倾向 |
| `udemographics` | `array{pop_demographics_key}{uint8}` | 6275 | 按“人口人口学键”存的 uint8 数组（§2.2） |
| `dominant_ideology` / `dominant_issue_option` | relation | 6280 / 6285 | 支配意识形态/议题 |
| `is_primary_or_accepted_culture` | bit | 6290 | 是否主体/接受文化 |

量化函数（`demographics.hpp:15-59`）：`to_pu8/16/pmc` 都做 `+0.49` 的四舍五入再截断；`pop_mc_scaling = 10/65535`、`pop_u16_scaling = 1/65535`、`pop_u8_scaling = 1/255`。**这套定标把 POP 实体压到很小（存 uint8/uint16 而非 float），代价是每次读改写都要乘除 scale，以及 0.001 级的变化会被量化掉**。

与 POP 相关的动态结构：
- `pop_location:6295`：pop ↔ 省 的定位关系（pop 不在省内即“在移动/未安置”，daily migration 两阶段用 `province` 作为来源、destination 写在 buffer 里而不是立刻改关系）。
- 每日迁移等字段：`daily_net_migration` 等（由 `apply_*` 系列写回，见 §2.3）。

### 2.2 demographics 聚合数组：键空间、双缓冲与 `swappable`

`demographics` 不是按 pop 存的，而是**在每个 province / state_instance / nation 上挂一个 float 数组**，键由 `pop_demographics_key` 编码（`demographics.cpp:19-28` 的 `to_key`；布局 `:128-152`）：

- 固定键 0..25（`demographics.hpp:86-112`）：`total=0`、`employable=1`、`employed=2`、`consciousness=3`、`militancy=4`、`literacy=5`、`political_reform_desire=6`、`social_reform_desire=7`、`poor/middle/rich_militancy=8-10`、poor/middle/rich 的 `life_needs=11-13`、`everyday=14-16`、`luxury=17-19`、`poor/middle/rich_total=20-22`、`non_colonial_literacy=23`、`non_colonial_total=24`、`primary_or_accepted=25`、`count_special_keys=26`。
- 之后按 `pop_type × culture × religion × ideology × issue_option` 组合展开（`common_size = 26 + 2 × pop_type_size` 见 `demographics.cpp:153`；`to_key` 偏移布局见 `:128-148`）。每 pop 的 `udemographics` 数组也是同一套键。

因此 `demographics` 的体量 = `(26 + 2×N_poptype) + 高基数组合`，**是高维稀疏数组用 float 全量存的典型案例**。为什么这么做：`update_militancy`/`update_ideologies` 等按 (pop_type × ideology) 查表需要 O(1) 聚合值，作者宁可以内存换时间。

双缓冲与交换（并行安全的要点）：
- province/state/nation 都有 `demographics` 与 `demographics_alt`，`swappable{demographics}{demographics_alt}`（`dcon_generated.txt:1631/3547/4244`）。
- 单人模式下，`system_state.cpp:5135` 用 `parallel_invoke(主逻辑, alt_regenerate_from_pop_data_daily)`：主逻辑照常读旧 `demographics` 做经济，另一分支把新聚合写入 `*_alt`（`demographics.cpp:2038` 的 `alt_regenerate_from_pop_data_daily`，其内部用 `extra_demo_grouping=8` 按 `current_date.value % 8` 分摊省来做——`demographics.cpp:242`、`:924-1470`），tick 末尾 `swap_demographics_demographics_alt`（`system_state.cpp:5505-5507`）再 `alt_demographics_update_extras`（`:2046-2111`，并行三路：non_colonial_population、non_colonial_bureaucrats、dominant_accepted_culture）。
- 网络模式下则改为串行的 `regenerate_from_pop_data_daily`（`system_state.cpp:5128-5129`），因为 MP 需要逐位一致，不能依赖 `parallel_invoke` 的非确定完成顺序（[推断] 这是 `if(network_mode)` 分支的动机）。
- 聚合函数：`sum_over_demographics`（`demographics.cpp:157-191`）与 `alt_sum_over_demographics`（`:193-228`）都是**串行**的省→州→国四级累加；`sum_over_single_nation_demographics`（`:244`）供单国用；`regenerate_jingoism_support`（`:271`）。

### 2.3 POP 每日更新顺序（`src/gamestate/system_state.cpp:4937-5118`）

`system_state.cpp` 的 `single_game_tick()` 从 `:4937` 开始，POP 部分（`current_date` 先 +1 在 `:4940`，随后 `diplomatic_message::update_pending` `:4951`）：

1. **静态人口缓冲准备**（`:4958-4965`）：`static` 一批 `ve::vectorizable_buffer` 按当前 pop_size 调整，支撑下面所有子阶段。
2. **阶段 A：计算（只读旧值，写 buffer）** —— `concurrency::parallel_for(0, 7)`（`:4969-5030`），7 个任务按“日序偏移”调度：
   - `update_ideologies`
   - `update_issues`
   - `get_estimated_promotion_demotion`（晋升/降级估算）
   - `update_assimilation`
   - `update_internal_migration`
   - `update_colonial_migration`
   - `update_immigration`
   每个都会检查该任务今天是否轮到（`(day + k) % days_in_month` 之类的交错的实现位于各函数入口，见 §2.4 的“按日分摊”）——即**同一 tick 内的 7 件事不是每天都做，而是“交错到每月的不同天”**，而 `parallel_for(0,7)` 只是把“今天轮到的那几件”并排跑。`[推断]` 具体各任务的轮转偏移由 `offset` 参数计算，逻辑在函数内部 `if ((...) % ...)`；本段只保证顺序与并行结构。
3. **阶段 B：应用（读 buffer 写 dcon，部分并行）** —— `parallel_for(0, 7)`（`:5033-5086`）：`apply_ideologies`、`apply_issues`、militancy、consciousness、growth，并清 `daily_net_migration`/`immigration`。
   - 注意 `apply_ideologies` 单人模式直接 return（`demographics.cpp:2528-2550`，`:2537-2538`），因为阶段 A 单人路径已经把权重直接写进实体了。
4. **阶段 C：串行 apply（会改关系/删改实体）**（`:5088-5118`）：`apply_type_changes`、`apply_assimilation`、`apply_internal_migration`、`apply_colonial_migration`、`apply_immigration`——这些会修改 `pop_location` 关系、创建新 pop、合并同属性 pop（`find_or_make_pop`，`demographics.cpp:3887` 起），必须串行。
5. `fixup_state_only_pops<false>`（`:5120`，`demographics.cpp:4127-4166`）：把 `state_capital_only` 的 pop 迁回省会并搬 `regiment_source`/`land_construction` 关系。
6. `remove_size_zero_pops`（`:5122`，`<1.0f` 删）。
7. 网络模式才 `regenerate_from_pop_data_daily`（`:5128-5129`）。

之后主逻辑启动（`:5135` `parallel_invoke`），而 POP 的“非每日”部分（势力范围、额外聚合等）在 tick 末尾以 `alt_` 分支与 swap 完成（`:5505-5510`）。**POP 的日更先于经济日更（`:5200` `economy::daily_update`）**——经济看到的是今日更新后的 POP 规模/就业期望；而经济内部的 employment 更新（`:5169`）在 `parallel_for(0,15)` 里先跑 `update_employment`，再进入 `economy::daily_update` 的消费/生产/工资闭环。

### 2.4 核心算法

#### 2.4.1 好战度 militancy（`demographics.cpp:2139-2237`）

函数头有长篇推导注释（`[源码注释]` 记录了 Vic2 公式的逆向过程），实现要点：

- 输入项（均来自 demographics 聚合 + 省/国修正）：
  - `lx_mod = max(luxury_sat - 0.5, 0) * mil_has_luxury_need`（奢侈品满足度超过一半才有惩罚项）
  - `con_sup`（保守派支持度）、`ruling_sup`（执政党支持度）、`ref_mod`（改革修正）、`overseas_mil`（海外殖民地惩罚，define 默认 `alice_overseas_mil=0.035`）、`sep_mod`（分离主义）、`ln_mod`（生活需求不足）
  - `en_mod_a/b`（教育修正）、`war_exhaustion = war_exh * mil_war_exhaustion`
  - 全局 `mil_ideology = -0.1`（`defines.hpp:570`）
- 新值：`new_mil = clamp(old_mil * (1 - alice_militancy_decay) + 上述项之和, 0, 10)`——注意**先对旧值施加衰减** `old_mil * (1 - alice_militancy_decay)`，`alice_militancy_decay` 默认 0.015（`defines.hpp`）。`[实证]` 衰减在 `:2222` 附近。
- 结果 clamp 到 `[0,10]` 后经 `set_militancy` 量化回 uint16。

#### 2.4.2 觉醒度 consciousness（`demographics.cpp:2300-2343`）

`new_con = clamp(old_con * 0.99 + lx + clergy + literacy … , 0, 10)`。与 militancy 不同，这里衰减是硬编码 0.99；识字率、神职、奢侈品项线性累加。`update_militancy`/`update_consciousness` 都是 `execute_staggered_blocks` 家族（见 §2.4.7）的消费者。

#### 2.4.3 意识形态 ideology（`demographics.cpp:2413-2526`）

- 调用前 `assert(ideology_size <= 64)`（`:2422`），栈上开 `ve::fp_vector iopt_weights[64]`（`:2427`）——**上限 64 是编译期硬编码**。
- 若启用 LLVM 原生代码生成（`USE_LLVM`），走 `pop_type_get_ideology_fns`（`:2441-2452`）批量求权重，并用 `CHECK_LLVM_RESULTS` 与解释路径对照。
- 权重更新：`new_weight = alice_ideology_base_change_rate * avalue + (1 - rate) * current`（单人路径直接写回，`:2501`）；非单人写 `ibuf` 临时缓冲（`:2520`），由 `apply_ideologies` 落地。
- `ideology_buffer`（`demographics.hpp:131`）是 `tagged_vector<std::vector<uint8_t>>` 按 `pop_id` 索引（每 pop 一个向量）——**每 pop 一个堆 vector**，为并行写各 pop 的意识形态权重服务。

#### 2.4.4 议题 issue（`demographics.cpp:2554-2655`）

- `issues_change_rate = 0.20`（`:2552`）；`assert(issue_option_size <= 720)`、栈 `iopt_weights[720]`（`:2565`、`:2568`）——**720 是硬上限**，超了直接 assert。
- `owner_rate_modifier = clamp(issue_change_speed + 1, 0, 5)`（`:2631`），乘以议题变化速度。
- `issues_buffer`（`demographics.hpp:139`）与 ideology_buffer 同构。

#### 2.4.5 成长 growth（`demographics.cpp:2681-2737`）

- `modified_life_rating = min(base_rating * (1 + life_rating_mod), 40)`；
- `lr_factor = max((rating - min_life_rating_for_growth) * life_rating_growth_bonus, 0)`；
- `modifiers = lr_factor + base_popgrowth + prov/nat growth`，奴隶减半；
- **饥荒**：`ln_penalty_scale = max(modifiers + alice_max_starvation_degrowth, max_degrowth)`，`alice_max_starvation_degrowth = 0.0012`；`ln_factor = min((life_need_sat - limit) / limit, 0)`；
- `total = ln_factor * scale + modifiers`；`new_size = old_size * (1 + total)`，且**只对 owned 省生效**。
- 负增长存在，但只有 `<1.0f` 才被删（`remove_size_zero_pops`）。

#### 2.4.6 晋升/降级、工种变化（`demographics.cpp:2848-2961`、`demographics_templates.hpp`）

- `compute_promotion_demotion` 在 `demographics_templates.hpp:130-216`：
  - 降级到 artisan 有 ×10 权重（`:146-148`）；
  - 有 national focus（国家焦点）时优先、否则按权重用 `rng::get_random(state, p.index()) & 0xFFFF` 取 16 位随机，再**倒序遍历** `for (i = size; i-- > 0;)` 决定落点（`:202-210`）；
  - 只允许同阶层或更高阶层晋升（`get_single_promotion_demotion_target_weight<PROMOTION_TYPE>`，`:73-111`）。
- `update_type_changes`（`demographics.cpp:2848-2961`）用 `pexecute_staggered_blocks`：
  - `chance_multiplier = min(1, urban_size / (pop + epsilon))`，`urban_size` 来自 advanced_province_buildings 的 `local_cities_and_towns`；
  - national focus 的 `promotion_type/promotion_amount` 生效，focus pop 不可 promote out（`:2930-2932`）；
  - 产出 `promotion_buffer`（`demographics.hpp:168`：amounts + types），后由 `apply_type_changes`（`:4003-4033`）落盘。

#### 2.4.7 staggered blocks（按日分摊的向量化）

`demographics.cpp:2113-2137`：
- `executions_per_block = 16 / ve::vector_size`；
- `execute_staggered_blocks`（`:2116`）与 `pexecute_staggered_blocks`（`:2131`，把 stride = `16 * divisions` 传给 `parallel_for`）。
- 设计意图：把 30 万 pop 按 `current_date` 轮转分批，每块 16 个向量宽，避免每天全量扫；`[推断]` 这同时带来“同一分量连续几天没被更新”的语义，与 Vic2 的按日轮转一致。

#### 2.4.8 同化 assimilation（`demographics.cpp:3028-3120`）

- 排除：owner==0、奴隶、已接受文化、海外殖民地、与 dominant culture 相同；
- `anti_spam_measure = max(0, 0.04 - culture_size / (total + 1)) * 50`（`:3077`）——防“小文化被秒吞”；
- `base = (anti_spam_measure + assimilation_scale * prov_mod * nat_mod * chance) * size`；
- 非 overseas 文化组再 `/10`（`:3092-3094`）；每个同文化 core 再 `/100`（`:3101-3105`）；
- 只有 `>= 0.001` 才 `ceil` 并做转移（`:3113-3116`），产出 `assimilation_buffer`（`demographics.hpp:185`）。

#### 2.4.9 迁移（内部 / 殖民 / 移民）

- `wage_based_multiplier`（`:3189-3203`）：origin wage==0 → 1000，否则 `clamp(w_target / w_origin, 1e6)`；
- `culture_based_multiplier`（`:3205-3218`）：有 core → 1，否则 `max(0.01, share - 0.04)`；
- `signature_labor_type`（`:3220-3247`）；
- 目标选择：
  - `get_province_target_in_nation`（`:3305-3379`）：建省权重 buffer，rng key `(p.index() << 2) | 1`；
  - `get_colonial_province_target_in_nation`（`:3380-3459`）：key `| 2`；
  - `get_immigration_target`（`:3461-3538`）：仅异洲或邻国，取 top3，rng key 含 `day.value` 且 `| 3`；
- `calculate_emigration_amount`（`:3542-3572`）；
- `update_internal_migration`（`:3577-3652`，行政官 `administration_base_push = 0.9`、`administration_additional_province_weight = 0.1`，`demographics.hpp:233-234`；`province_migration_weight_explanation` 在 `:236`）；
- `update_colonial_migration`（`:3701-3769`，排除 rich / factory worker / slave）；
- `update_immigration`（`:3811-3828`）；`estimate_directed_immigration`（`:3830-3875`）用 `std::atomic_ref<float>` 累加 `national_amounts`（`:3863`、`:3868`）——**全仓少数显式用 `atomic_ref` 做并行 float 累加的地方**；
- 落地：`apply_internal_migration`（`:4056-4077`）、`apply_colonial_migration`（`:4079-4100`）、`apply_immigration`（`:4102-4126`，写 `daily_net_immigration`/`last_immigration`）；
- `find_or_make_pop`（`:3887` 起）：按 `mine` 属性把 farmer↔laborer 互换（`:3889-3894`），新建 pop 的初始 ideology 用 static buf（`:3917`）；
- `migration_buffer`（`demographics.hpp:200`：amounts + destinations）。

#### 2.4.10 需求与满意 satisfaction：单 float 三段映射

`demographics_templates.hpp:48-61`：POP 的 `satisfaction` 只有**一个 float**，按“满足度”分段解释：
- `life` 段用 `sat * 3`；
- `everyday` 段用 `sat * 3 - 1`；
- `luxury` 段用 `sat * 3 - 2`。
取值 0..3，落在 [0,1) 表示 tier1 满足度、[1,2) 表示 tier1 满了、tier2 的进度、[2,3) 表示前两层满了、tier3 的进度。`get_*_satisfaction` 在 `economy.cpp:4911-4984` 的 `execute_parallel_over_pop` 里更新：
- 旧公式：`satisfaction = satisfaction*0.999f + satisfaction_gain*0.001f/3.f`（`:4966`）；
- 新 consumption_category 路径：`satisfaction*0.999f + total*0.001f`（`:4983`）。
`alice_sat_delay_factor=0.1` 控制期望概率平滑（`economy.cpp:4350-4355`）。

POP 的消费预算（`economy_pops.cpp:125-520` 模板 `prepare_pop_budget_templated<VALUE, POPS>`）：
- 收入先转储蓄，再按需求层级 life → everyday → luxury 依次扣减；
- 每层权重 `1/(costs+min)*savings_positive - 0.01`（`:185-198`）；
- `investment_rate`（`:18`）/`bank_saving_rate`（`:70`）按 `alice_invest_*`、`alice_save_*` defines（`defines.hpp`：capitalist 0.25/0.01，aristocrat 0.0125/0.01，middle 0.0125/0，farmer 0/0）；
- `vectorized_pops_budget<VALUE>`（`economy_templates_pure.hpp`）为向量化版本；
- `update_consumption`（`economy_pops.cpp:525-810`）流程：
  1. `execute_parallel_over_pop`（`:562`）逐 pop 预算并写一堆 buffer（life/housing/everyday/luxury/education_private/public、subsistence_ratio、各 demand、to_bank/to_investments），末尾 `pop_set_savings`（`:617`）；
  2. `parallel_for` 省服务需求汇总（`:622-639`）；
  3. `parallel_for` 市场级 `needs_scale`/`demand_per_consumption_category` 汇总（`:643-678`）；
  4. `parallel_for` 国家级 `private_investment`/`national_bank` 汇总（`:682-702`），**同时执行 `ui_state.last_tick_investment_pool_change += investment`（`:682-694` 区间）——非原子 float 在并行循环里累加，见 §4.5**；
  5. `execute_parallel_over_market` 计算最终 demand：`base_life * scale_life * life_mul[strata] * life_weight * alice_lf_needs_scale` 等（`:735-783`），新 `consumption_category` 权重路径在 `:785-809`。
- 需求权重漂移：`rebalance_needs_weights`（`economy.cpp:278`，static 的 `average_*_need` 缓冲 `:279-281`）与 `need_weight_change`（`economy_templates_pure.hpp:97-112`）：
  `10*max(0, 2*avail² - 1) + cost_life/total_cost - price*base/(cost_life*10000) - 1.5*total_count*base*price/total_cost`；另有 `alice_need_drift_speed=0.0001`。
- 常量：`alice_needs_scaling_factor=200000`、`alice_lf_needs_scale=4.0`、`alice_ev_needs_scale=1.0`、`alice_lx_needs_scale=1.0`（`defines.hpp`）；`economy_constants.hpp:50` `base_qol=0.75`。

#### 2.4.11 人口与军队统计

- `regiments_possible_from_pop`（`military.cpp:1216`）、`can_pop_form_regiment`（`:1373-1390`：`amount = size/divisor + 1`，与已有 `regiment_source` + `land_construction` 数比较）；
- `pop_size_per_regiment` 是战斗中人口扣减的单位（`apply_regiment_damage`，`military.cpp:6980-7050`）；
- `apply_regiment_damage`：串行倒序处理 `pending_combat_damage` → 增加 `war_exhaustion`、`pop_set_size(psize - pop_size_per_regiment * damage * max(soldier_to_pop_damage - soldier_to_pop_loss, 0))`；若 backing_pop 缺失或 `psize <= 1` 则 `find_available_soldier_anywhere` 或 `delete_regiment_safe_wrapper`；
- `mobilized_regiments_possible_from_province`（`:1415`）、`update_recruitable_regiments`（`:1453`）、`update_all_recruitable_regiments`（`:1460` 串行累加到 nation）、`regenerate_total_regiment_counts`（`:1470`）在每日 `parallel_for(0,15)` 中出现（`system_state.cpp:5137-5195`）；
- POP 的 `satisfaction` 与岗位、工资共同决定 `update_employment` 的梯度（§3.5）。

#### 2.4.12 POP 统计值结算与全国汇总

- `calculate_nation_sol`（`demographics.cpp:4190-4215`）；`reduce_pop_size_safe`（`:4217`）；`modify_militancy`（`:4225`）；`ideology_buffer`/`issues_buffer` 的构造与 `update`（`:4235-4262`）；
- 政党的 POP 支持：`estimate_pop_party_support`（`ai.cpp:102-112`）在 AI 决策前估算；
- `pop_vote_weight`（`politics.cpp:480`）、`recalculate_upper_house`（`politics.cpp:526`，每月 1 日执行，见 `system_state.cpp:5417-5430`）；
- 国家焦点（national focus）通过 `promotion_type/promotion_amount` 影响晋升（§2.4.6）。

### 2.5 POP 系统与 rules.md 的差异要点

`docs/rules.md`（Vic2 逆向）描述的 POP 月度更新、成长、迁移、晋升、同化、好战、觉醒、识字率等规则，与 Alice 实现的结构一一对应（尤其 `update_militancy` 里几乎逐项列出的项名），但 Alice 改成了**每日 + 交错 + 向量化**，并引入 `alice_*` defines 与 consumption_category 新路径。`rules.md` 里许多“大概是这个系数”的猜测在 Alice 源码里已经变成可配置常量（§6 常量表）。差异的工程意义：**Alice 的“公式正确性”是靠 `alice_*` 可调参数逼近 Vic2 的观感，而不是复刻其浮点数值**。

### 2.6 POP 生命周期与失败模式汇总

- **id 不稳定**：pop 是 compactable + 每日 `remove_size_zero_pops`，所以跨 tick 的引用必须用四元组（`docs/accessing_data.md:99-101`）。
- **删除时机**：`<1.0f` 每日、`<20.0f` 每两年 4 月（`system_state.cpp:5442` → `remove_small_pops`）。
- **两阶段**：所有“会改关系/新建/删除”的迁移与类型变化都是“并行算 buffer → 串行 apply”，buffer 按 `pop_size` reserve 并只增不减（`demographics.hpp:175-182/191-197/207-214`），`apply_*` 用 `min(pop_size, pbuf.size)` 防越界。
- **类型上限 hard assert**：ideology ≤ 64、issue_option ≤ 720（`demographics.cpp:2422`、`:2565`）——MOD 化硬约束。
- **量化精度**：`uconsciousness`/`umilitancy` 用 16 位（0–10，分辨率约 1.5e-4），`uemployment` 用 8 位（分辨率 0.004，就业率低时被量化）。
- **单 float satisfaction** 复用三层语义：任何一处代码若把 `satisfaction` 当作“总满意度”读，都会得到 0–3 的内部尺度——必须经 `get_*_satisfaction` 解释（`demographics_templates.hpp:48-61`）。
- **`is_primary_or_accepted_culture` 是缓存 bit**：需随文化/owner 变化重建（`alt_demographics_update_extras` 里的 dominant_accepted_culture 分支，`system_state.cpp:5509`）。
