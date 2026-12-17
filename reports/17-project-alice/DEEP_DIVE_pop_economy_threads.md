# Project Alice 二次深挖：数据容器、POP 系统、经济与多线程调度

- 对象仓库：`repos/17-project-alice/`（下文所有 `路径:行号` 均相对于该仓库根目录；除特别说明外行号已用 `sed -n` / `grep -n` 现场核对）
- 只读参考：`reports/17-project-alice/REPORT.md`（主报告，§16.2 已有价格/就业/建设/POP 量化的第一层摘要，本文不重复其结论，只向下钻到容器、算法与并发契约层）
- 方法：未编译、未运行仓库代码；全部结论来自源码与 `docs/` 阅读。证据等级标注如下：
  - `[实证]` 源码字面可见，可复核；
  - `[源码注释]` 作者在注释/文档中的自述，可能过时；
  - `[推断]` 本文基于上下文推理，仓库中没有直接断言。
- 项目定位：Project Alice 是 Victoria 2 的开源重制，C++20，全局 `sys::state`，数据层为外部库 schombert/DataContainer 的代码生成架构（schema 在 `src/gamestate/dcon_generated.txt`，7490 行），向量化经 `ve::` 抽象（AVX/scalar 双实现），并行经 `concurrency::`（TBB 风格接口，Linux 外部依赖）与 ve 向量化混合。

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
  - `contiguous` 39 个（默认，很少显式写）：数组连续、只增不删，删除时靠逻辑标记/置空字段软删（`[推断]` 例如 `nation` 被吞并后实体仍在池中，只是不再被关系引用）；
  - `erasable` 19 个：允许物理删除，删除时内部做 swap-remove 并compact 关联；
  - `compactable` 3 个：`rebel_faction`、`movement`、`pop`（**仅这 3 个 object 声明 compactable**，见 schema `pop:6206` 附近）。
- relationship 存储策略：
  - 51 个不写 `storage_type`：单向或“unique anchor”关系（如 province→nation ownership、market→province），底层是单值列或紧凑链表，不保证可删；
  - `compactable` 22 个（如 `province_adjacency:1995` 上限 28000、`nation_adjacency:2044` 上限 4000、`local_market:5333` 上限 6000、`trade_route:5352` 上限 80000）；
  - `erasable` 6 个（`regiment:2064` 上限 32000、`army:2342` 上限 8000、`navy:2480` 上限 10000、`land_battle:2919` 上限 1000 等）。
- 字段级：
  - `index_storage{array}` 出现 83 处（宽松匹配空白后的计数；定长小数组，随 object 内联存储，不堆分配）；
  - `type{vector_pool{...}{...}}` 出现 44 处（“池化 vector”，为每个 object 预留下限/上限的缓冲池）；
  - `type{bitfield}` 出现 137 处（全文 “bitfield” 字样 159 次；把所有 bool flag 挤进 1–2 个 64 位字，见 §1.10）；
  - `swappable{demographics}{demographics_alt}` 出现 3 处：`province:1631`、`state_instance:3547`、`nation:4244`。

**为什么要考察这些数字**：它们直接决定了代码的并行安全形状——`contiguous` 的 id 永不失效，`compactable` 的 id 在删除后可能被 swap 换人（`docs/accessing_data.md:99-101` 明确警告 pop id 不稳定，要跨 tick 引用人口必须存 `(province, culture, religion, pop_type)` 四元组而不是 `pop_id`）。主报告 §16 已有概览；这里补充的是**哪些类型可删、删除语义如何影响并行与缓存**。

### 1.3 三种 object 存储语义的实测含义

- `contiguous`（39 个）：`dcon::province_id` 等 id 就是数组下标，数据放进 `std::vector` 一列列铺开，只追加不移动，因此可在 `parallel_for` 里按 id 区间随便切片读，也可以把 id 当“永远有效”的引用存进别的结构。
- `erasable`（19 个，军队、海军、团、战斗、建设等“大量生灭”的实体）：物理删除会做 swap-remove；因此**迭代期间不能删**，代码里相应套路是“打标 `to_delete` → 串行倒序删”（见 `src/economy/trade_network.cpp:117` 的 `static tagged_vector<fixed_bool_t, trade_route_id> to_delete` 先标后倒序删；`src/military/military.cpp:8167-8173` 战斗 `front[0]` 空则标记，串行 `end_battle` :8176-8181）。
- `compactable`（3 个 object + 22 个 relationship）：语义介于二者，删除时同样会移动元素并更新所有它作为“目标”的关系引用。POP 是 compactable——所以大量并行代码对 pop 的写法都是“先按 `pop_id` 规格写向量化 buffer → 串行 apply”，因为并行删 pop 会撕裂下标（`src/economy/demographics.cpp:4127-4188` 的 `fixup_state_only_pops`/`remove_size_zero_pops`/`remove_small_pops` 全是串行收尾，位于每日 tick 尾部 :5120-5122）。

### 1.4 relationship 与 fat handle

- 关系在 schema 里也是双端链接：`relationship { name{province_ownership} ... }` 生成 `province_get_nation_from_province_ownership(pid)` 与 `nation_get_province_ownership(nid)` 两个方向访问器，以及 `for(auto po : nation_get_province_ownership(nid))` 的迭代器。关系本身有上限（如 `province_adjacency` 28000），由 dcon 预分配；`[推断]` 达到上限时新建可能静默失败（未见显式容量检查）。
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

### 1.11 子系统级“全局状态”手写容器的分布

除 dcon 世界数据外，各子系统把“非 dcon、非临时”的运行态放在一组手写 struct 里，集中在 5 个文件（均已全文读取）：

| 文件 | 内容 |
|---|---|
| `src/gamestate/containers_state.hpp`（28 行） | `province::global_provincial_state`（`:15`）：`std::vector<dcon::province_adjacency_id> canals`、`std::vector<dcon::province_id> canal_provinces`、`ankerl::unordered_dense::map<modifier_id, gfx_object_id, modifier_hash>`（`:18`，modifier 到期时的图形对象查找）、`std::vector<bool> connected_region_is_coastal`（bit 压缩 bool） |
| `src/economy/economy_common_api_containers.hpp`（126 行） | `employment_record`（`:9`）、`construction_status`（`:16`）、`building_information`（`:32`，`static_assert(sizeof == 104)`）、`global_economy_state`（`:105`，`building_definitions[max_building_types=5]`、`craftsmen_fraction = 0.8f`）、`gdp::breakdown`（`:118`） |
| `src/military/military_state_containers.hpp`（106 行） | `supply_values`（`:10`，含 `std::vector<province_id> supply_path`）、`unit_definition`（`:25` 继承 `unit_variable_stats`，`:50` static_assert）、`global_military_state`（`:68`，`tagged_vector<unit_definition, unit_type_id>`） |
| `src/nations/nations_state_containers.hpp`（133 行） | `triggered_modifier`（`:8`）、`fixed_event`（`:13`，`int16 chance` + 2 字节 id + `trigger_key` + 2 字节 padding）、`global_national_state`（`:33`，多份 `std::vector<fixed_event>`、`std::vector<dcon::bitfield_type> global_flag_variables`、`std::vector<nation_id> nations_by_rank`） |
| `src/gamestate/diplomatic_messages_containers.hpp`、`src/scripting/events_containers.hpp` | `message` union dtype 与 `pending_human_n_event` 等带 `static_assert` 的定长事件结构（尺寸约束来自序列化/MP 通道） |

另有两个小点：`src/economy/economy.hpp:27-32` 的 `total_stockpile_spendings_by_commodity` 用 `tagged_vector`；`src/gamestate/notifications.hpp` 的 `message` 用 `std::function body` + `char const* title`（后者是**裸指针指向静态字符串**——`docs/game_loop_basics.md` 提醒捕获与生命周期；`[推断]` 若指向临时字符串即悬垂）。

**观察**：作者把“高频大数组”交给 dcon/ve，“小列表、查找表、事件队列”交给标准容器与 `unordered_dense`。这种分层边界清晰，但副作用是**存在两套生命周期语义**（dcon 的序列化/compact 与 std 容器的普通 POD），跨存档/热重载时哪些需要手工重建（如 `nations_by_rank` 的排序缓存）要靠 `regenerate_unsaved_values`/`restore_unsaved_values` 手工维护（`economy.cpp:5987-6030`、`province.cpp:727-758`、`nations.cpp:145` 的 `update_cached_values`、`province.cpp:702-711`）。

### 1.12 内存与缓存友好的四点观察（定性）

1. **关系遍历是随机访问集合**：每个 relationship 生成一个从属对象的“目标 id 列”和一个反向链表，迭代一条关系序列时要在两张表间跳跃；因此热路径（如 economic 每日循环）尽量先用 `ve::contiguous_tags`/`partial_contiguous_tags` 把“连续 id 的一块”交成 SIMD 向量，而不是用关系迭代器逐元素查。`[推断]`
2. **`demographics` 数组的稀疏性**：`province/state/nation` 上的 `demographics` 数组大小 = `26 + 2×N_pop_type + N_culture + N_ideology + N_issue_option + N_religion`（`demographics.cpp:150-154`）——是“每个类别条目一格”的加性布局，而非交叉组合；一个省的 pop 往往只覆盖其中一部分 key，但数组是按 float 全量存的，`alt_copy_demographics`、`sum_over_demographics` 都是全量拷贝/累加。`[实证]`（全量遍历）+ `[推断]`（稀疏浪费）
3. **137 处 `type{bitfield}`**：把布尔 flag 挤进 64 位字减少 `pop`/`province` 的行宽，但每次读都要掩码移位；读代码时 `province_get_is_overseas` 这类访问器本身无成本，调试打印则要小心位域宽度。
4. **并行 scratch 托管到 dcon**：把 `nation_commodity_float_buffer_1/2/3` 等当作 per-tick 复用缓冲，省了每 tick 分配，但也把“全局可变状态”引入了本应无状态的计算函数（§4.5 #3）。`[推断]` 若重写，倾向把 scratch 作为显式参数传入（`scratch&`），而不是藏在 `state.world` 里。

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
- 之后是**加性键段**（不是笛卡尔组合）：`pop_type`（偏移 `count_special_keys`）、`pop_type` 的就业键（`+ pop_type_size`）、`culture`、`ideology`、`issue_option`、`religion` 各占一段连续下标。总长度 `size() = count_special_keys + ideology_size + issue_option_size + 2*pop_type_size + culture_size + religion_size`，`common_size() = count_special_keys + 2*pop_type_size`（`demographics.cpp:128-154`；`count_special_keys=26` 见 `demographics.hpp:86-112`）。每 pop 的 `udemographics` 数组也是同一套键。

因此 `demographics` 的体量 = `26 + 2×N_poptype + N_culture + N_ideology + N_issue + N_religion`，**是“按类别条目开平铺数组”并用 float 全量存的典型案例**（键空间随类别表长度线性增长，而非组合爆炸）。为什么这么做：`update_militancy`/`update_ideologies` 等按 (pop_type 键、ideology 键) 查表需要 O(1) 聚合值，作者宁可以内存换时间。

双缓冲与交换（并行安全的要点）：
- province/state/nation 都有 `demographics` 与 `demographics_alt`，`swappable{demographics}{demographics_alt}`（`dcon_generated.txt:1631/3547/4244`）。
- 单人模式下，`system_state.cpp:5135` 用 `parallel_invoke(主逻辑, alt_regenerate_from_pop_data_daily)`：主逻辑照常读旧 `demographics` 做经济，另一分支把新聚合写入 `*_alt`（`demographics.cpp:2038` 的 `alt_regenerate_from_pop_data_daily`，其内部用 `extra_demo_grouping=8` 按 `current_date.value % 8` 分摊省来做——`demographics.cpp:242`、`:924-1470`），tick 末尾 `swap_demographics_demographics_alt`（`system_state.cpp:5505-5507`）再 `alt_demographics_update_extras`（`:2046-2111`，并行三路：non_colonial_population、non_colonial_bureaucrats、dominant_accepted_culture）。
- 网络模式下则改为串行的 `regenerate_from_pop_data_daily`（`system_state.cpp:5128-5129`），因为 MP 需要逐位一致，不能依赖 `parallel_invoke` 的非确定完成顺序（[推断] 这是 `if(network_mode)` 分支的动机）。
- 聚合函数：`sum_over_demographics`（`demographics.cpp:157-191`）与 `alt_sum_over_demographics`（`:193-228`）都是**串行**的省→州→国四级累加；`sum_over_single_nation_demographics`（`:244`）供单国用；`regenerate_jingoism_support`（`:271`）。

### 2.3 POP 每日更新顺序（`src/gamestate/system_state.cpp:4937-5118`）

`system_state.cpp` 的 `single_game_tick()` 从 `:4937` 开始，POP 部分（`current_date` 先 +1 在 `:4940`，随后 `diplomatic_message::update_pending` `:4951`）：

1. **静态人口缓冲准备**（`:4958-4965`）：`static demographics::ideology_buffer idbuf`、`issues_buffer isbuf`、`promotion_buffer promotion_buf/demotion_buf`、`assimilation_buffer abuf`、`migration_buffer mbuf/cmbuf/imbuf`——这些是跨 tick 复用的 `tagged_vector<vector<...>>` 缓冲，支撑下面所有子阶段。
2. **阶段 A：计算（只读旧值，写 buffer）** —— `concurrency::parallel_for(0, 7)`（`:4969-5030`），按 `ymd_date.day` 计算带偏移的 `o = (day + k) mod days_in_month` 再传给更新函数：
   - case 0：`update_ideologies(state, o=day, days_in_month, idbuf)`（`:4974-4979`）
   - case 1：`update_issues(o=day+1, …)`（`:4981-4986`）
   - case 2：`update_type_changes(o=day+6, …, promotion_buf, demotion_buf)`（`:4987-4993`）
   - case 3：`update_assimilation(o=day+7, …, abuf)`（`:4994-4999`）
   - case 4：`update_internal_migration(o=day+8, …, mbuf)`（`:5000-5006`）
   - case 5：`update_colonial_migration(o=day+9, …, cmbuf)`（`:5007-5013`）
   - case 6：`update_immigration(o=day+10, …, imbuf)`（`:5014-5020`）
   即**每件事只在“每月的某一天”真正执行**：偏移量为 0、1、6、7、8、9、10 天，把 7 类操作均匀错开到月内各天；各更新函数以 `offset` 与 `divisions=days_in_month` 做 `if (offset == ...)` 判断（`demographics.cpp` 各函数签名均带这两个参数）。`[实证]`
3. **阶段 B：应用（读 buffer 写 dcon，部分并行）** —— `parallel_for(0, 7)`（`:5033-5086`）：
   - case 0 `apply_ideologies(o=day+0)`、case 1 `apply_issues(o=day+1)`；
   - case 2 `update_militancy(o=day+2)`、case 3 `update_consciousness(o=day+3)`、case 4 `update_growth(o=day+5)`；
   - case 5/6：`ve_for_each_land_province` 把 `province.daily_net_migration` / `daily_net_immigration` 清零（为迁移的写入腾出累加器）。
   - 注意 `apply_ideologies` 单人模式直接 return（`demographics.cpp:2528-2550`，`:2537-2538`），因为阶段 A 单人路径已经把权重直接写进实体了。
4. **阶段 C：串行 apply（会改关系/删改实体）**（`:5088-5118`）：按偏移 `day+6`～`day+10` 依次 `apply_type_changes`、`apply_assimilation`、`apply_internal_migration`、`apply_colonial_migration`、`apply_immigration`——这些会修改 `pop_location` 关系、创建新 pop、合并同属性 pop（`find_or_make_pop`，`demographics.cpp:3887` 起），必须串行。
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
- `ideology_buffer`（`demographics.hpp:131`）是 `tagged_vector<ve::vectorizable_buffer<uint8_t, dcon::pop_id>, dcon::ideology_id>`——**每个意识形态一条按 `pop_id` 索引的 uint8 缓冲**（不是每 pop 一个 vector）；`issues_buffer`（`:139`）同构，按 `issue_option_id` 分条。`update(s)` 只在 `reserved < s` 时重分配并只增不减。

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
  4. `parallel_for` 国家级 `private_investment`/`national_bank` 汇总（`:682-699`，按 nation id 分片、同一国的省在内层串行），并在 `n == local_player_nation` 分支写 `ui_state.last_tick_investment_pool_change += investment`（`:694`）——按国分片意味着同一时刻只有一个线程写它，**不构成并发写**；但“写发生在 worker 线程”这一事实要求读端必须等到 `parallel_for` 结束（当前读点在事后，安全）。见 §4.5 #2；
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

#### 2.4.13 政治倾向、激进主义、运动与叛乱（POP 政治侧的落点）

POP 的“政治倾向”在实体与聚合两层都有落点：实体上是 `upolitical_reform_desire` / `usocial_reform_desire`（`dcon_generated.txt:6265/6270`）、`dominant_ideology:6280`、`dominant_issue_option:6285`；聚合上是 `demographics` 的 `political_reform_desire=6`、`social_reform_desire=7` 以及政党支持度。往上一层是“政治运动（movement）—叛军（rebel_faction）—叛军军队（rebel army）”三段：

- **运动的 radicalism**（`src/culture/rebels.cpp:179-255`，`update_movement_values`）：`execute_serial_over_movement`，公式为 `radicalism = transient + base + ref_effect + host_cradicalism + nat_effect + support_effect`——是若干加法项的组合，串行执行。`[实证]`
- **成员支持权重**（`:257-272`，`add_pop_to_movement`/`remove_pop_to_movement`）：每 pop 对运动的支持权重 = `size × issue_demographics`（有议题支持时）或 1——即**运动动员力直接来自 POP 的议题认同规模**，与 §2.4.4 的议题系统耦合。
- **镇压**（`:274-286`，`suppress_movement`）：叠加 `suppression_radicalisation_hit`、把全体成员 consciousness 设为 1、`remove_all`。`[实证]`
- **转为叛军**（`:288-301`，`turn_movement_into_rebels`）：当 militancy 达到 `mil_on_reb_move` 时把运动升级为 rebel_faction 并删除 movement。
- **成员关系维护**：`update_pop_movement_membership`（`:339`）、`update_movements`（`:463`）、`update_pop_rebel_membership`（`:595`）、`update_factions`（`:864`）——都位于 `rebels.cpp` 串行/分批更新路径。
- **叛军组织度**（`:880-926`，`daily_update_rebel_organization`）：`org_gain_factor = 0.4`（`:878`），`possible_regiments = Σ size / pop_size_per_regiment`，`org += total_change * (1 + rebel_org_mod) * 0.001 / (1 + admin_eff) / reg_count`，clamp 到 1。**国家行政效率直接压低叛军组织度增长速度**；这个任务挂在每日 `parallel_for(0,15)` 的 “admin efficiency + rebel org” 槽（`system_state.cpp:5137-5195` 区间）。
- **爆发与结算**：`rebel_risings_check`（`:1032`）、`execute_province_defections`（`:1185`）、`execute_rebel_victories`（`:1318`）、`update_armies`（`:1468`）。
- **党内/选举侧**（`src/culture/politics.cpp`）：`daily_party_loyalty_update`（`:704-714`，在每日 15 项里与 `party_loyalty` 槽对应）；`update_elections`（`:766` 起，函数内 static `party_votes`/`provincial_party_votes` 向量 `:767-768`）；`recalculate_upper_house`（`:526`，每月 1 日跑，`system_state.cpp:5417-5430`）；改革可执行性 `can_enact_*_reform`（`:110/184/256/276`）；投票权重 `pop_vote_weight`（`:480`）。

**这一层对并行的影响**：运动、叛军、选举全部是“全局共享实体”（一个运动有多个省成员、一次选举汇总全国选票），因此 `rebels.cpp` 与 `politics.cpp` 的主体全是串行或“按日/按块分批”；`daily_update_rebel_organization` 之所以能与其它 14 项同日并行，是因为它只读写本国的 org 字段且按国分片。`[推断]`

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

---

## 3. 经济系统

### 3.1 每日经济管线总览（`src/economy/economy.cpp:2923-5987`，约 3000 行主体）

`economy::daily_update(state, presimulation, presimulation_stage, date_offset)`（声明 `economy.hpp:111`）。函数内部以 47 个 `set_profile_point(...)` 调用（共 48 条匹配含定义行）做阶段标记切分（供外部 profile 抓点），阶段顺序如下（锚点为 `economy.cpp` 内）：

| # | 阶段标记/动作 | 行 | 并行方式 | 说明 |
|---|---|---|---|---|
| 1 | `start` → `init1` | :2926-2986 | `parallel_for(0,10)` | 海军消费、国家库存需求、陆军消费、清 needs_costs×3、`subsidy_token_total=0`、`last_treasury=treasury`、私人建设消费、工厂触发修正 |
| 2 | `create_buffers` | :2996 | 串行 | resize 当日缓冲 |
| 3 | `parallel_for(0,6)` | :2998-3039 | 6 路 | 关税缓冲、沿海首都、market_leader（`get_market_leader`）、政府建设消费、`decay_government_stockpiles` |
| 4 | 补贴 token 计算 | :3050-3112 | 三次 `for_each_nation_owned_province_parallel_over_nation` | 分别算 factory_bank/rgo_bank/artisan_bank 与 `nation subsidy_token_total` |
| 5 | presim 清 bank | :3114-3119 | — | 仅预模拟 |
| 6 | 贸易矩阵缓存刷新 | :3121-3264 | 串行 O(nation²) | `if(trade_route_cached_values_out_of_date)`：nation×nation 平方循环 + 4 个 `unordered_dense::map<int32_t,bool>`（direct_block / trade_closed / direct_no_tariffs / no_tariffs） |
| 7 | `blockade_check` | :3323 | — | 封锁检查 |
| 8 | `land stats and inventions count` | :3368 | — | |
| 9 | 港口容量权重 | :3376-3391 | — | |
| 10 | `update_trade_routes_volume` | :3395 | `execute_parallel_over_trade_route`（在 trade_routes.cpp:780） | |
| 11 | `trade volume` | :3404 | — | |
| 12 | 清 GDP + needs_costs 三阶层循环 | :3408-3694 | `execute_parallel_over_market` + 串行循环 | STEP 0 poor/middle/rich 需求成本 |
| 13 | `needs_costs` → 重置需求 | :3696-3748 | `parallel_for(0,5)` | demand / aggregated_history（presim 0.001/0.999，正常 0.8/0.2，:3705-3707）/ labor demand / 服务需求 / needs scale / 运输需求 |
| 14 | `update_production_consumption` | :3751 | 见 production.cpp:2448 | 中间投入需求 |
| 15 | `production_consumption` | :3753 | | |
| 16 | `commodity_set_actually_exists_in_nature` | :3755-3767 | | 优化：无人生产的商品跳过 |
| 17 | `pops::update_consumption` | :3790-3806 | `execute_parallel_over_pop` 等 | 见 §2.4.10 |
| 18 | `pops_consumption` | :3808 | | |
| 19 | 国家消费 | :3816-3997 | 预算优先级注释 :3816-3834 | |
| 20 | `national_consumption` → `apb_consumption` → `routes_consumption` → `trade_centers_consumption` → `port_demand_conversion` | :3997-4241 | | 高级省建筑、贸易路线、贸易中心、港口 |
| 21 | **市场出清** | :4245-4425 | `parallel_for(0, labor::total)`（省劳动市场 :4262-4284）；`services::match_supply_and_demand`（:4286）；`execute_parallel_over_market`（:4297-4367） | 见 §3.4 |
| 22 | `clear_market` → `refund_nations` → `recalculate_refund_for_services` → `refund_markets` → `refund and profit of advanced province buildings` → `rgo profit` | :4425-4680 | | 退款与利润分配；`update_rgo_profit`（:4679，production.cpp:1824） |
| 23 | satisfaction 更新 | :4911-5030 | `execute_parallel_over_pop` | 旧/新公式（§2.4.10）；literacy 变化（:4995-5005） |
| 24 | `create trade buffers` | :5093-5101 | `fill_trade_buffers`（:5095） | 注释 TODO "split logic so some part could be done in parallel"（:5084） |
| 25 | `stockpile trade` | :5181 | — | |
| 26 | 劳动供给 | :5183-5366 | `execute_parallel_over_province` | 按 `wages²` 平滑 `pop_labor_distribution`（0.1/0.9），写 `labor_supply` 5 档 |
| 27 | `update_pops_employment` | :5368 | `ve_parallel_for_each_land_province`（:1718-1819） | 把劳动供给转成各 pop 就业 |
| 28 | 生产 | :5376-5421 | `update_artisan_production`/`advanced_province_buildings::update_production`/`update_factories_production`/`update_rgo_production`/逐国 `update_production_administration`/运输供给 | |
| 29 | 收入缓冲 | :5427-5493 | 见下 | 静态 `income_buffer`（:5427-5435）初值 `-pop_get_savings`（:5438-5440）；`for_each_market_province_parallel_over_market` 算 factory profit 写 factory_bank/rgo_bank（:5446-5466）；`update_income_national_subsidy`/`non_labor`/`artisans`/`wages`（:5471-5485）；`income_buffer = max(savings + income_buffer, 0)`（:5490） |
| 30 | `taxes` | :5534-5553 | `collect_taxes`（economy_government.cpp:298） | 含 `advance_nation_private_constructions`、presim 时 `emulate_construction_demand`；市场税 `market_tax=0.00001` 从 savings 扣给 market `pop_investments`（:5560-5575） |
| 31 | `tariffs` | :5553-5580 | | tariff_collected 入国库 |
| 32 | `need weights` → `reset prices` | :5673 / :5696 | `rebalance_needs_weights` | |
| 33 | 劳动价格更新 | :5700-5752 | `parallel_for(0,labor::total)` + `ve_for_each_land_province` | 见 §3.2 |
| 34 | 商品价格更新 | :5754-5791 | `parallel_for(1,total_commodities)` + `execute_serial_over_market` | 见 §3.2 |
| 35 | 服务价格 | :5793-5795 | `services::update_price` | |
| 36 | 外交支付 | :5830-5860 | | subject payments、war subsidies（`msg_wsub_end` 通知） |
| 37 | 通胀重算 | :5878-5880 | | presim 时 `presim_stage*0.99 + 0.01`，否则 1 |
| 38 | 每 16 天中位价 | :5886-5898 | `(current_date.value + 16 + (date_offset % 16)) % 16 == 0` | `median_price_slow` 写 `median_price` 与 `price_record` |
| 39 | 每季度 GDP 记录 | :5900-5907 | | `gdp::value_nation_adjusted` → `gdp_record` |
| 40 | ecodump | :5914+ | | 调试输出 |

其他：`regenerate_unsaved_values`（:5987-6030）、`government_consumption`（:6031）、`estimate_diplomatic_balance`（:6226）、`estimate_diplomatic_income`（:6232）、`estimate_daily_income_ai`（:6452）、`prune_factories`（:6689）、`go_bankrupt`（:6737）。

**顺序依赖链**（读代码得出的硬约束）：
```
POP 期望需求(消费) → 汇总市场 demand → 市场出清(actual_probability、consumption)
→ 退款/利润 → POP satisfaction & literacy → 劳动分配(labor_supply)
→ 就业(update_pops_employment) → 生产(投入消耗→产出→供给)
→ 收入(buffer) → 税/关税/市场税 → 需求权重漂移 → 价格(劳动/商品/服务)
→ 外交支付 → 中位价/纪录
```
任何一步挪动都会改变“价格—需求—就业”的反馈环：例如价格在末尾才更新，所以今天的需求看到的是昨天的价格；就业在价格之前，所以工资预期用旧价。`[实证]`，属于自洽的 Gauss-Seidel 式迭代。

### 3.2 价格模型

`src/economy/price.hpp`（104 行全文）：

- `exp_minus_one(x) = (1 + (0.5 + x/6)*x) * x`（`:14-15`）——用三次多项式逼近 `e^x - 1`，避免 `exp` 调用；
- `common::change`（`:21-22`）：`supply += smoothing * 1.05`，`demand += smoothing`；`p_sell = min(d/s, 1)`、`p_buy = min(s/d, 1)`；`delta = exp_minus_one(p_sell - p_buy)`；返回 `current * delta * speed`（`:49-50`）；
- 商品价格速度 `speed_multiplier = 0.02`、`additive_smoothing = 0.0075`，`change_fast = change × 200`（`:60-72`）；
- 劳动市场 `speed = 0.02`、`additive_smoothing = 1`、`fast × 100`（`:74-88`）；
- 服务（`:89-99`）；
- 价格夹在 `[1e-12, 1e12]`。

**价格信心**（`economy.cpp:5776-5782`）：
```
price_ratio = current / next
confidence = clamp(confidence * min(ratio, 1/ratio) + 1/365 * (presim ? 3 : 1), 1e-4, 1.0)
```
信心每天最多回升 1/365（约一年回满），价格偏离先验越远掉得越快。

**劳动价格更新**（`economy.cpp:5700-5750`，每个 labor 档 × 每块陆地省）：
```
price_control = market 的 life+eve 成本 of secondary worker
              * max(0, expected_ps - 0.8) * 5
              * control_ratio / alice_needs_scaling_factor
              * min_wage_factor
price_control = max(current_price, max(min_wage, price_control))
new_price = price_control * 0.0001 + current * 0.9999   → clamp
```
即“目标价”用 `expected_ps`（预期卖得掉的比例）超过 0.8 的部分做需求压力，然后以 1e-4 的极慢速率逼近当前价；`min_wage_factor` 由 `pop_min_wage_factor`（`:99`）、`farmer_min_wage`（`:119`）、`laborer_min_wage`（`:124`）决定。`presim` 时用 `(1 + 100 * presim_stage)` 加速（:5700 区间）。

**商品价格更新**（`economy.cpp:5754-5789`，按 commodity 并行、市场串行）：
- 正常走 `price::change`；presim 用 `change_fast / (1 + 100*presim_stage)`，且当 `demand <= supply` 时额外乘 `(demand+1e-6)/(supply+2e-6)`（`:5766-5767`）；
- 写 `price`、`price_confidence`（`:5786-5787`）。

**初始价格与 median**：
- `initialize`（`economy.cpp:1164`）把 `price = cost`、`confidence = 1`、pop `satisfaction = 0.4`（:1213）、`labor_price = 0.0001`（:1537-1541），随后 `update_employment(true, 1)`（:1544），国库 1000（:1555）；
- `median_price_slow`（`economy_stats.cpp:287-300`）：每次调用**新建 vector 并排序所有市场价**——分配热点；每 16 天一算。

**预模拟 `presimulate`**（`economy.cpp:1051-1070`）：
- 设 `control_ratio = 0.5`，步数 `alice_economy_presim_days = 730`（`defines.hpp`；`NDEBUG` 下缩减为 2）；
- `employment_gradient_mult = 300 - 299*i/steps`；
- 每步：`update_employment(state, true, mult)` → `daily_update(state, true, min(1, 2i/steps), i - steps)` → `ai::update_budget(true)`；
- 目的：开局前把价格、就业、市场库存“预热”到稳态（730 步约两年）。

### 3.3 消费、需求与预算优先级

- **POP 消费**见 §2.4.10；**国家消费**在 `economy.cpp:3816-3997`（注释 :3816-3834 说明预算优先级）；
- **军队消费**：`populate_army_consumption`（`economy.cpp:1827`，复用 `unit_supply_and_build_commodity_float_buffer_1` :1841）与 `populate_navy_consumption`（`:1909`，复用 buffer_2 :1924，注释 buffer 1 已被陆军占用）；
- **政府库存**：`consume_from_government_stockpiles`（`:524`）、`update_government_stockpile_market_demand_weights`（`:554`，复用 `nation_commodity_float_buffer_1` :558-561）、`decay_government_stockpiles`（`:2901`）、`government_stockpile_spoilage = 0.001`（`economy_constants.hpp`）；
- **高级省建筑**（`advanced_province_buildings.hpp` 63 行全文）：服务 `education=0`、`port_capacity=1`、`urban_housing=2`；建筑 `schools_and_universities=0`、`civilian_ports=1`、`local_cities_and_towns=2`；注释说明“hardcoded as enums … future work should … content files”（:11-16）`[源码注释]`；
  - `update_consumption`（apb.cpp:164）、`update_profit_and_refund`（:313，TODO 注释 “add refund buffer to execute in serial way and then sum it up in parallel over nation/market” :315）、`update_private_size`（:512）、`update_national_size`（:612）、`update_production`（:654）；
  - `local_cities_and_towns` 提供 `urban_size` 供 POP 晋升概率（§2.4.6）。
- **关税/贸易**：`tariff_data`、`trade_and_tariff`（`economy_templates_pure.hpp`）；`merchant_cut_foreign = 0.05`、`merchant_cut_domestic = 0.001`（`economy_constants.hpp`）；`trade_goods_lost_per_km = 0.01/6000`。
- **救济/补贴**：`subsidy_token_total`（`economy.cpp:3050-3112`）、`update_income_national_subsidy`（`economy_pops.cpp:1444`）。

### 3.4 市场出清（`economy.cpp:4245-4425`）

1. 劳动市场：`parallel_for(0, labor::total)` 对每个省算 `labor_actual_probability_to_buy/sell`（:4262-4284）；
2. 服务：`services::match_supply_and_demand`（:4286）；
3. 商品：`execute_parallel_over_market`（:4297-4367）：
   - 海军动量 satisfaction（:4297-4300）；
   - 对每 commodity：`new_actual_probability_to_buy = min(1, supply/demand)`（:4338）；
   - `expected_probability_to_buy` 平滑：`old * alice_sat_delay_factor + new * (1 - alice_sat_delay_factor)`（:4350-4355，默认 0.1）；
   - `consumption = actual_probability_to_buy * demand`（:4367）；
   - 卖侧对称；
4. `refund_*` 阶段把“付了钱没拿到货”的部分退回（:4537-4673）；
5. 高级省建筑利润、RGO 利润。

**买入概率与期望的区分**：`expected_probability` 决定预算是“计划买多少”，`actual_probability` 是今天的真实满足率；POP 的 `satisfaction` 由后者驱动（§2.4.10）。这是 Vic2 “价格不是唯一配给机制”的平滑实现。

### 3.5 生产：RGO / 工厂 / 工匠 / 就业梯度

见 `src/economy/economy_production.cpp`（3310 行；文件头 `:8-12` 说明三职责）。

**就业梯度**（决定 POP 愿不愿意干这个活）：
- `gradient_employment_i`（`:1916-1928`）：
  ```
  earn  = profit_per_worker * power * (1 + sec_emp * sec_power)
  spend = wage + expected_input_cost * power
  diff  = 2 * (earn - spend) / (earn + labor::min)     // clamp ±100
  ```
- `gradient_to_employment_change`（`:2040-2055`）：`(current*0.001 + 1) * gradient * mult`；`mult = gradient > 0 ? max(0, (sat - 0.7)/(1 - 0.7)) : 1`——**正梯度（想招人）受 satisfaction 门槛约束**：satisfaction<0.7 时根本招不到人。

**`update_employment`**（`:2059-2420`）：
- 注释 “markets are independent... parallel over nations but not over provinces”（`:2060-2061`）——并行边界：按国（或按市场）并行，省与省不能并行（同一国工资/银行共享）；
- `workers_optimism = 0.01`（`:2063`）；
- RGO 部分：`parallel_for` over commodity（`:2065`）+ `ve_for_each_land_province`（`:2074`）算 gradient → 新就业，上限 `rgo_profit_to_wage_bound * output_per_worker * price * current_size / wage`（`:2127-2131`）；
- 工厂部分：`execute_serial_over_factory`（`:2139-2337`）——**工厂就业串行**（因写同一工厂的 bank/利润）；三类工人（no/basic/high education），工资含 `(1 + capitalists_greed)`；`primary_employment` 用 `employment_data<2>`；`profit_per_worker = output_per_worker * price_output * sold_expectation * min_expected_input`；`budget = factory_profit_to_wage_bound * size * output_per_worker * price_output`；`labor_supply == 0` 时 `<5 → 0` 否则 `×0.1`（`:2268-2294`）；`scaler = min(1, size/total) * max(0.9999, unstable)`（`:2297-2299`）；写三类 employment（`:2333-2335`）；
- 工匠：`execute_parallel_over_commodity`（`:2347-2419`），`artisans_per_employment_unit = 10000`，`artisan_score` 写目标就业（`:2411`）；
- 常量：`alice_factory_per_level_employment = 10000`、`alice_rgo_per_size_employment = 10000`（`defines.hpp`）。

**生产消费与产出**：
- `update_production_consumption`（`:2448-2511`）：每 commodity 建 2 个省级 buffer，`ve_parallel_for_each_land_province` 算 artisan + rgo 投入（`:2457-2466`），`parallel_for` market 级工厂投入（`:2468-2491`），`parallel_for` market 汇总 `register_intermediate_demand` 且 `market gdp -= consumed * median_price`（`:2493-2508`）；
- `update_factories_production`（`:1700-1713`，`for_each_factory` 串行；注释 “could be done in parallel over markets???” :1703）；
- `update_rgo_consumption`（`:1718-1764`）、`update_rgo_production`（`:1766-1822`，向量化后 `parallel_for over markets`，注释 “why not commodities” :1798-1799）、`update_rgo_profit`（`:1824-1896`，注释 `#CAUTION# changes nation values!` :1852）、`update_artisan_production`（`:1680`）、`update_production_investement_consumption`（`:1321`）。

### 3.6 收入、税、银行、投资、贷款、破产

- **工资**：`update_income_wages`（`economy_pops.cpp:1694-1811`，static 4 个省缓冲 + `ve_parallel` + `execute_parallel_over_pop` 写 savings）；
- **非劳动收入**：`update_income_non_labor`（`:919-1440`，static 的 `market_rent_tokens` 等 12 个缓冲 `:973-984`，token 经济注释）；
- **工匠收入**：`update_income_artisans`（`:841`）；`market_cut`（`:1689`，`local_market_cut_baseline = 0.01`）；
- **税**：`collect_taxes`（`economy_government.cpp:298` 起）：先 `parallel_for` over 省按 `poor/middle/rich_tax/100 * tax_collection_rate` 对每 pop `savings -= income * effect`，`max(0, savings)`，并写 `province tax_base_*`；再 `parallel_for` over nation 汇总税收进国库并更新 `tax_base`；所有者≠控制者不征税；
- **关税**：`economy.cpp:5553-5580`；
- **贷款/利息**（`economy.cpp:156-185`）：`interest_payment = debt * max(0.01, (loan_interest_mod + 1) * loan_base_interest) / 30`；`max_loan = max(0, (tax_base + national_bank) * (max_loan_mod + 1))`；`can_take_loans`；
- **投资与银行**：`investment_pool_investment_per_day = 0.25`（`economy_constants.hpp`）；`*_greed = 0.1`（:75-78）；`market_savings_target = 1e6`；`run_private_investment`（`economy.cpp:2666`）；`update_private_consumption`（:2255）、`update_national_consumption`（:2279）；
- **破产**：`go_bankrupt`（`economy.cpp:6737`）；`sanity_check`（`:132`）**函数体全部被注释掉**（空函数）——调试卫兵已失效；
- **GDP**：`gdp::value_nation_adjusted` 每季度写 `gdp_record`（`economy.cpp:5900-5907`），`gdp_history_length = 128`。

### 3.7 贸易路线与物流（supply route）

**贸易路线**（`src/economy/economy_trade_routes.cpp`）：
- 交易者区间模型注释（`:148-163`）：`x = (2*EARN - SPEND) / (2*EARN)`，`2*(x - 0.5) = (EARN - SPEND)/EARN`；
- `trade_route_compute_change_multiplier`（`:165-212`）：`hard_limit = transport_availability`，`soft_limit = expected_sell * expected_buy`，`change_multiplier = clamp((hard - 0.9)/0.1) * … * budget 因子`；
- `trade_route_compute_decay`（`:214-257`）：`decay = clamp(0.5 + hard * soft * budget_scale, 0.99, 1)`；
- `trade_route_compute_next_volume`（`:260-312`）：`diff = 2*(earn - pay)/(min + earn)`，`change = 0.01 * (0.1 + 0.001 * vol) * diff`；
- `update_trade_routes_volume`（`:780-892`，`execute_parallel_over_trade_route`，遍历 commodity，判定禁运/封锁/关税生效）；
- `update_trade_routes_consumption`（`:894`）；`fill_trade_buffers`（`:1244`）；
- 常量：`trade_transaction_soft_limit = 1000`、`min_trade_expansion_multiplier = 0.15`、`trade_demand_satisfaction_cutoff = 0.7`、`trade_dividends_rate = 0.001`、`production_dividends_rate = 0.05`（`economy_pops_constants.hpp`）；
- **市场距离**（`src/economy/trade_network.cpp`）：
  - 常量：`world_pop_1836 = 245494464`、`CLASSIFIER_BIG = 500000`、`CLASSIFIER_SMALL = 250000`、`london_to_ny = 3500`、`havana_to_pac = 1600`、`london_pop = 600000`、`ny_pop = 900000`、`havana_pop = 250000`、`pac_pop = 160000`（`:44-52`）——**用 1836 年的历史城市人口作为标定常数**；
  - `recalculate_markets_distance`（`:95-197`）：`parallel_for` over market 设 `max_throughput = 100 + 8000*naval_base + 1000*railroads + pop/50`（`:112`）；`execute_parallel_over_trade_route` 重算 `distance_km`；陆地权 `distance * max(0.1, 1 + local_terrain_mod)`（`:179`），河 `0 mod`（`:175-177`）；
  - `generate_sea_trade_routes`（`:294`）；每月 1 日执行（`system_state.cpp:5417-5430`）与 7 月再算（:5457）。
- **物流供给管线**（`src/logistics/logistics.cpp`，`update_supply_routes_daily` :1969-3072；设计见 `docs/feature_logistics.md` 43 行）：
  - 概念：政府库存是市场本地的（不跨市场调拨）；supply route 有 throughput/volume、efficiency/loss、pathing 规则；
  - 11 步（STEP 1-11）：`:1985-2234` 清缓冲（`parallel_for(0,16)`）→ `:2236-2281` 串行倒序删 route/path 并 compact → `:2282-2369` `military::parallel_for_each_unit` + `economy::parallel_for_each_construction` 找最近 stockpile → `:2370-2546` `parallel_invoke` 分优先级桶 → `:2547-2651` goods satisfaction → `:2652-2726` 调度过期路径 → `:2727-2784` 天数计数 + 应用 throughput（`static std::vector<std::vector<supply_route_path_id>> path_batches` :2733）→ `:2785-2815` 分批路径更新 → `:2816-2826` → `:2827-2874` 扣库存 → `:2875+` 提交运输；
  - 入口声明在 `src/logistics/logistics.hpp:149`，`schedule_*_supply_path_update`（`:98-111`）。

### 3.8 建设、铁路与基建

`src/economy/construction.cpp`（1685 行）与 `economy_templates.hpp`：
- `advance_constructions_progress`（`:1181-1214`）：`parallel_for_each_construction`；`goods_progress = purchased / total`；当 `goods_progress > construction_days_progress` 时 `++construction_days`；
- `resolve_constructions`（`:1216` 起，串行）：cheats instant_army/navy/industry；完工创建 army/regiment/regiment_source；**铁路完工** → `province_set_advanced_province_building_max_private_size(local_cities_and_towns, +2000)`；`state.railroad_built.store(true, release)`（`:1330`）；**海军基地** → `+5000 civilian_ports` / `+5000 towns`（`:1318-1325`）；通知 `notification::post`（`:1279, 1300, 1336, 1346, 1356, 1381`）；
- `parallel_for_each_construction`（`economy_templates.hpp:147`）；
- 成本函数：`for_each_new_factory` / `for_each_upgraded_factory`（`:11-55`）：成本含 `(2 - admin_eff)` 或 `pop_factory_mod` 乘 `factory_mod`，refit 折扣 `alice_factory_refit_cost_modifier = 0.1`；
- `get_estimated_state_stockpile_purchase_price`（`:158`）：`price * goods * percentage_weight * (actual_probability_to_buy if capped)`；
- 建设常量：`alice_province_building_build_time_mult = 0.1`、`alice_factory_build_time_mult = 0.1`；`factories_per_state_required_city_size = 60000`（`economy_constants.hpp`）；
- 日程：每日 `advance_constructions_progress`（`system_state.cpp:5209`）→ `resolve_constructions`（:5211）；
- 6 月/5 月：`update_factory_types_priority` 等（`system_state.cpp:5442-5457` 区域；具体 5 月 `prune_alliances`、`update_factory_types_priority`，7 月再 `update_influence_priorities`+`recalculate_markets_distance`）。

### 3.9 经济更新频率速查

| 频率 | 任务 | 锚点 |
|---|---|---|
| 每日 | 整条 `daily_update`（§3.1） | `economy.cpp:2923` |
| 每日 | `update_employment`（在主 tick 的 `parallel_for(0,15)` 内） | `system_state.cpp:5169` |
| 每日 | `advance_constructions_progress`、`resolve_constructions` | `system_state.cpp:5209-5211` |
| 每日 | `logistics::update_supply_routes_daily` | `system_state.cpp:5207` |
| 每 16 天 | `median_price_slow` + `price_record` | `economy.cpp:5886-5898` |
| 每季度（3/6/9/12 月 1 日） | `quarterly_pulse`；GDP 记录 | `system_state.cpp:5426-5442` 区间；`economy.cpp:5900-5907` |
| 每月 1 日 | `recalculate_upper_house`、`update_influence_priorities`、`generate_sea_trade_routes`、`recalculate_markets_distance` | `system_state.cpp:5417-5430` |
| 每月（按日摊派 switch(day 1..31)） | 月度任务 | `system_state.cpp:5274-5413` |
| 每年 1 月 | `yearly_pulse`、`prune_alliances` 等 | `system_state.cpp:5457` 区域、`:5417` 区域 |
| 每年 4 月（偶数年） | `remove_small_pops`（<20） | `system_state.cpp:5442` |
| 每年 7 月 | `update_influence_priorities`、`recalculate_markets_distance` | `system_state.cpp:5457` |
| 每月第 1 周（`day_of_week==6`） | `update_modifier_effects` | `system_state.cpp:5266-5271` |
| 开局一次 | `initialize` + `presimulate`（730 天） | `economy.cpp:1164`、`:1051-1070` |

### 3.10 与 `docs/economy_design.md` / `docs/rules.md` 的对照

- `docs/economy_design.md` 已明显过时（“little parallelism is possible”），其有效的两条结论是：**daily update 必须顺序执行**（因为价格、需求、就业的反馈依赖）与**“两个价格”问题**（价格与价格信心分离，见 §3.2 的 `price_confidence`）。
- `docs/rules.md` 中经济章节（约 475-664、845-1032）描述的是 Vic2 原始规则（循环比率、价格波动 ±0.01、工厂/工匠 1.15/0.85、RGO 供需比 1.05/1.1/0.9、银行隐形货币等）。Alice 的对应实现（§3.2-3.8）在结构上同构，但数值全部参数化（§6.2）。`[推断]` 两者数值细节并不一致，把 `rules.md` 当“观感设计目标”而非“实现规格”更准确。

### 3.11 统计登记、校验与调试设施

- **需求登记的断言**（`src/economy/economy_stats.cpp:37-49`）：`register_demand` 断言 `amount >= 0` 且 `std::isfinite(amount)`；`t_register_demand`（`:51`）、`register_domestic_supply`（`:169`）、`ve_register_domestic_supply`（`:192`）为向量化变体。**这些断言只在 debug 生效**——release 下若某个公式产生 NaN/负需求，会静默写进市场数组，再经 `parallel_for` 扩散到全市场随后几天的价格。`[实证]`（对 assert 的语义）+ `[推断]`（后果）
- **中位价**：`median_price_slow`（`:287-300`），每 16 天对所有市场价排序取中位，写入 `median_price` 与 `price_record`，影响 `gdp::value_nation_adjusted` 与 `register_intermediate_demand` 里的 `gdp -= consumed * median_price`。
- **经济数据导出**：`economy.cpp:5914+` 的 ecodump（调试转储），格式与触发条件未在本轮深挖。
- **MP 校验**：`docs/multiplayer_technical.md` 描述每 tick 的 checksum；`mp_checksum_excluded` 标签让并行 scratch buffer 不参与校验，意味着**任何并行不确定性若只污染 scratch，不会被 checksum 抓到**，但会被下一日计算读取，造成后续分歧。`[推断]`
- **UI 显示的统计**：`player_data_cache`（`system_state.cpp:5528-5541`）每日记录给前端；`ui_state.last_tick_investment_pool_change`（§4.5 #2）虽在 worker 线程里被写，但因按国分片目前单写者、且读点在并行域之后，**不是**已知的坏值来源——§4.5 #2 已据此更正。
- **`alice_economy_presim_days` 的双重默认**：`defines.hpp` 默认 730，但 `economy.cpp:1051-1070` 的 `NDEBUG` 分支把步数压到 2——**发布版不跑完整预模拟**，所以新开局的价格冷启动在 release 与 debug 下不同；这是作者有意的性能取舍，也意味着“预模拟期才暴露的数值漂移”不会被 CI 的 release 跑出来。`[实证]`（分支）+ `[推断]`（后果）

---

## 4. 多线程与性能

### 4.1 并行原语

- `concurrency::parallel_for(begin, end, lambda)`、`concurrency::parallel_invoke(lambdas...)`、`concurrency::combinable<T>`——接口为 TBB 风格，但**`concurrency::` 的实现不在本仓**（`CMakeLists.txt:489` 仅非 WIN32 链接 `dependency_tbb`；`dependencies/CMakeLists.txt:16` 仅 WIN32 `add_subdirectory(tbb)`）`[实证]` + `[推断]`：Windows 构建用自带实现或 DataContainer 的 CommonIncludes 提供。
- `ve::` 向量化：`src/common_types/adaptive_ve.hpp`（107 行）给泛型 min/max/select/ceil/abs/constant_value；`ve::apply`、`ve::select`、`ve::compress_mask`；标量扩展 `src/scripting/ve_scalar_extensions.hpp`；`ve::vectorizable_buffer<T,ID>`、`ve::contiguous_tags`/`partial_contiguous_tags`、`ve::tagged_vector`。
- `parallel_for` 的常见粒度：独立任务用 `parallel_for(0, 6/7/10/15/16)` 把“一小组异构阶段”并行；实体遍历用 `parallel_for(begin, end)` 按 id 切片；市场遍历用 `execute_parallel_over_market`；省遍历用 `ve_parallel_for_each_land_province`（`province_templates.hpp:19-38`，仅 `index < first_sea_province` 的陆地省）。
- 其余遍历模板（`src/provinces/province_templates.hpp`）：`for_each_province_in_state_instance`（:59-67）、`for_each_market_province_parallel_over_market`（:77-85）、`for_each_nation_owned_province_parallel_over_nation`（:88-95）、`for_each_nation_controlled_province_parallel_over_nation`（:98-105）；军队：`military_templates.hpp:491-510` 的 `parallel_for_each_unit`/`ve_parallel_for_each_unit`；国家：`nations_templates.hpp:163-170` 的 `parallel_for_each_existing_nation`。

### 4.2 并行边界的设计规律（读代码归纳）

1. **按市场并行**（`execute_parallel_over_market`）是经济的主力粒度——市场之内的省、pop、生产共享价格/需求数组，市场之间相互独立。作者在 `update_employment` 注释里明说 “markets are independent... parallel over nations but not over provinces”（`economy_production.cpp:2060-2061`）。
2. **按国并行**（`for_each_nation_owned_province_parallel_over_nation`）用于只有“国+其省”依赖的任务（补贴 token、行政效率、税率等）。
3. **按省并行**只在任务完全不触碰共享国级/市场级数值时使用（如 `update_connected_regions` 的 flood-fill 局部、`update_artisan_production` 的 commodity 维度）。
4. **按 pop 并行**（`execute_parallel_over_pop`）写“每 pop 独立结果”或按 pop 的 buffer；聚合到国/市场时改为“先 buffer、后归约”。
5. **串行的硬骨头**：工厂就业（`execute_serial_over_factory`）、`resolve_constructions`、`apply_*` 人口落地、战斗结算尾段、AI 决策执行（`take_ai_decisions` 是“并行评估 → 串行执行”）。
6. **`parallel_invoke` 组合**：`system_state.cpp:5214-5224` 三路（recover_land_org / recover_naval_org / repair_ships）；`system_state.cpp:5135` 主逻辑 与 `alt_regenerate_from_pop_data_daily` 两路；`logistics.cpp:2370-2546` 分桶；`system_state.cpp:5430` 附近还有 `parallel_invoke` 组合每日任务。
7. **`combinable` 聚合 → 排序 → 串行执行**：
   - `ai.cpp:33-100` `take_ai_decisions`：32 个块按日轮转（注释 `:41-42` 说分日逻辑被注释掉了），`combinable<vector<pair>>` 收集各线程决策，排序后串行执行；
   - `events.cpp:523-600` `update_events`：`block_index = date.value & 31`，`combinable` 收集触发的 free national/provincial events，`rng::get_random(state, uint32_t((i<<1) ^ n.index()))` 保证确定性，排序后串行 `trigger_national_event`；
   - 这是“并行评估、串行提交”的标准确定性模式。

### 4.3 确定性并行中的随机数

- `rng::get_random(state, value_in)` 用 Philox4x32（`prng.cpp:8-18`），计数器含 `current_date.value`；调用方传入“实体标识 + 场景盐”（如迁移 `(p.index() << 2) | 1`、`| 2`、`| 3`、事件 `(i<<1) ^ n.index()`）。
- 效果：线程划分方式变了，随机数结果不变。**但前提是“同一实体每天调用的随机值序列长度”不能依赖并行调度**——因此必须串行/排序后执行（见 §4.2.7）。
- `[推断]` 全仓没有全局可变的 PRNG 状态，这是它能安全并行评估的根本。

### 4.4 两阶段缓冲与“今日输入冻结”

由 `update_employment`（gradient → buffer → 串行 apply）与 POP 每日更新的 A/B/C 三阶段推广出的通用模式是：

```
旧数据（只读）→ 并行计算（写 per-entity buffer 或 dcon scratch）
→ 串行归约/校验 → 并行或串行 apply 回实体
```

对应地，几乎所有“今日只算一次”的前置量（needs_costs、demand、市场出清 prob、模型权重）都固定在管线前段，后段不再回读被修改的值。

### 4.5 已知/可疑的数据竞争与并发隐患清单

> 下表“等级”为本文按影响估计：**高**=可能产生错误结果或崩溃；**中**=依赖隐式时序或罕见路径；**低**=可疑但影响有限。除标注 `[实证]` 外均为 `[推断]`（未运行复现）。

| # | 隐患 | 锚点 | 证据 | 等级 |
|---|---|---|---|---|
| 1 | **SPSC 队列被并行内投递**：`update_land_battles` 的 `parallel_for` 里调用 `notify_on_new_land_battle` → `notification::post` → `state.new_messages.try_emplace`（单生产者队列）；海战同理。若同日产生多个新战斗（同一线程池多生产者）即踩踏 | `military.cpp:8044-8057` → `:7974/:8003` → `notifications.cpp:13`；`military.cpp:8578-8594` → `:8483/:8514` | `[实证]` 调用链，`[推断]` 触发 | 高 |
| 2 | **worker 线程写 UI 共享变量（按国分片、当前单写者）**：`ui_state.last_tick_investment_pool_change += investment` 位于按 nation 分片的 `parallel_for` 内、仅当 `n == local_player_nation`（`:694`）；一个国只被一个线程处理，**无并发写**。隐患是读端必须等并行域结束（现读点在事后）；若外循环改为按省分片即变真竞态 | `economy_pops.cpp:682-699`（`:694`）；字段 `src/gui/ui_state.hpp:196` | `[实证]` 语句与分片结构；`[推断]` 改法风险 | 低（更正：原判“竞态”有误） |
| 2b | **通知队列满时静默丢弃**：`notification::post` 写 `bool v = state.new_messages.try_emplace(...)` 但 `v` 未被使用（队列容量 2048） | `notifications.cpp:13`；`system_state.hpp:946-965` | `[实证]` | 低（UI 事件丢失，无崩溃） |
| 3 | **dcon scratch buffer 隐式复用契约**：没有任何断言/锁保护 “buffer 1 此刻没人在用”；约定只存在于注释 | `economy.cpp:978`、`:1839-1841`、`:1922-1928`；`construction.cpp:962`；`logistics.cpp:43-60`；`dcon_generated.txt:4796-4814` | `[实证]` 注释 + `[推断]` | 高（改并行就爆） |
| 4 | **函数内 `static` 缓冲被“假定串行”**：`system_state.cpp:4958-4965`、`economy.cpp:279-281`、`:3335`、`:5427-5435`、`economy_pops.cpp:973-984`、`:1696-1699`、`politics.cpp:767-768`、`ai.cpp:1961` 起、`province.cpp:111`/`:162`、`trade_network.cpp:117`、`logistics.cpp:2733`、`demographics.cpp:3917`、`economy.cpp:1828`/`:1911` | `[实证]` | 中——只要这些函数被两个线程同时调用就坏了；目前调用点都在串行段，属于“靠纪律” |
| 5 | **`parallel_invoke(main, alt_regenerate_from_pop_data_daily)` 并发读旧 `demographics`**：主逻辑（`economy::daily_update` 等）读旧 demographics，同时 alt 分支 `alt_regenerate_from_pop_data_daily` 只写 `*_alt`；但 `alt_mt_regenerate_from_pop_data` 会遍历 pop 并读其属性，而主逻辑同日是否改 pop？ | `system_state.cpp:5135`、`:5505-5510`；`demographics.cpp:924-1470`、`:2038` | `[实证]` 结构；`[推断]` 风险 | 中——设计意图安全（一读一写另一份），但 `demographics_alt` 的写者不止一人 |
| 6 | 作者自己在注释里标记的“潜在 OOS”（out-of-sync）：`estimate_diplomatic_income`（“potential OOS in subject_payments (if parallelizing over nations while changing tax levels)”）、`estimate_daily_income_ai`、`fill_trade_buffers` 的 TODO、`update_factories_production` 的 “could be done in parallel over markets???”、`advanced_province_buildings.cpp:315` 的 TODO | `economy.cpp:6233`、`:6451`、`:5084`；`economy_production.cpp:1703`、`:1798-1799`、`:1831` | `[实证]` | 中——**这些是作者亲手标出的“还不能并行”清单**，迁移时要读 |
| 7 | **`update_rgo_profit` 修改 nation 值**（`#CAUTION# changes nation values!`），若外层按商品并行而多个省同国就会同国竞态 | `economy_production.cpp:1852`；调用 `economy.cpp:4679` | `[实证]` 注释 | 中 |
| 8 | 战斗并行段内写 `army/navy` 的 `dig_in`、front line、reserves 等，但每场战斗索引独立：`parallel_for(0, isize)` 按 land_battle 分片 | `military.cpp:8044-8181` | 结构安全 `[推断]` | 低 |
| 9 | `land_battle_process_line_damage` 的 `accumulate_line_damage` lambda 是否写共享 `land_battle` 之外的数据（`war_exhaustion` 在全量 apply 后才加） | `military.cpp:7472` 起；`apply_regiment_damage` 串行 `:6980-7050` | `[实证]` 串行 apply | 低 |
| 10 | `notification::post` 也从串行代码调用（建设完工、事件）：单生产者假设只在“串行阶段”成立 | 见 #1 | `[实证]` | 中 |

**结论**：作者用三条纪律维持并行安全——（a）“并行只读、串行写关系”；（b）“聚合用 buffer 后归约”；（c）“scratch buffer 命名 + 注释约定”。纪律没有被类型系统/调试断言强化，因此 #1、#3 是两个真正的“纸面契约”破口。

### 4.6 性能热点与分配点（源码可见）

| 热点 | 锚点 | 说明 |
|---|---|---|
| `merge_sort` 每次 `new element_type[rng_size]` | `container_types.hpp:352-413` | 每 tick 被 AI/事件使用，可改成线程局部复用缓冲 |
| `median_price_slow` 每次新建 vector 并排序所有市场价 | `economy_stats.cpp:287-300` | 16 天一次 |
| 贸易矩阵 `nation × nation` 平方循环 + 4 张 `unordered_dense::map` | `economy.cpp:3121-3264` | 仅在 `trade_route_cached_values_out_of_date` 时；国数一多就是 O(n²) |
| `recalculate_markets_distance` 全市场×路线 | `trade_network.cpp:95-197` | 每月两次 |
| A* 路径：`thread_local` 的 `open_queue`、`path_node_heuristic` 向量 + `memset` 重置 | `province_templates.hpp:174-210`、`:474-477` | 避免每次分配；注意是 `thread_local` 而非 static，正是为并行准备 |
| 连通区 flood-fill 用 `static std::vector<dcon::province_id> to_fill_list`（TODO 自注 “better allocator”） | `province.cpp:111`、`:162` | 串行调用 |
| 人口聚合数组 `demographics` 按类别条目全量 float 存（长度随类别表线性增长） | §2.2 | 内存大户；`extra_demo_grouping = 8` 把并行按 8 组切 |
| `ideology_buffer`/`issues_buffer`：每意识形态/议题选项一条按 pop 索引的 uint8 缓冲（`ve::vectorizable_buffer`），`reserved` 只增不减 | `demographics.hpp:131`、`:139` | 宽度是 `ideology数/issue选项数 × pop数` 字节，30 万 pop × 64 意识形态 ≈ 19 MB 量级（[推断] 按声明类型估算） |
| 单位 `supply_values::supply_path` 的 `std::vector<province_id>` | `military_state_containers.hpp:10` | 少数 per-unit 动态数组 |
| `trade_route_compute_*` 每路线×commodity | `economy_trade_routes.cpp:165-312` | 按 `execute_parallel_over_trade_route` 并行 |

### 4.7 每日主 tick 全调度表（`system_state.cpp:4937-5570`）

| 顺序 | 动作 | 行 | 并行 |
|---|---|---|---|
| 0 | `current_date` +1 | :4940 | — |
| 1 | `diplomatic_message::update_pending` | :4951 | — |
| 2 | 静态人口缓冲准备 | :4958-4965 | — |
| 3 | POP 计算 7 项（ideology / issues / type_changes / assimilation / internal / colonial / immigration，偏移 day+0/+1/+6/+7/+8/+9/+10） | :4969-5030 | `parallel_for(0,7)`，按日交错 |
| 4 | POP 应用（apply_ideologies/apply_issues/militancy/consciousness/growth，清迁移计数） | :5033-5086 | `parallel_for(0,7)` |
| 5 | 串行 apply type_changes / assimilation / migrations | :5088-5118 | 串行 |
| 6 | `fixup_state_only_pops<false>`、`remove_size_zero_pops` | :5120-5122 | 串行 |
| 7 | 网络模式 `regenerate_from_pop_data_daily` | :5128-5129 | 串行（MP） |
| 8 | `parallel_invoke(主逻辑, alt_regenerate_from_pop_data_daily)` | :5135 | 两路 |
| 8a | 主逻辑内 `parallel_for(0,15)`：15 项（见下） | :5137-5195 | 15 路 |
| 8b | `apply_daily_attrition` | :5196 | |
| 8c | `update_movement` | :5198 | |
| 8d | `economy::daily_update` | :5200 | 内部并行（§3.1） |
| 8e | `logistics::update_supply_routes_daily` | :5207 | 内部 16 路等 |
| 8f | `advance_constructions_progress`、`resolve_constructions` | :5209-5211 | 前者并行、后者串行 |
| 8g | `parallel_invoke` 三路：recover_land_org / recover_naval_org / repair_ships | :5214-5224 | 三路 |
| 8h | 攻城 → 海战 → 陆战 | :5225-5227 | 战斗内部并行 |
| 8i | `advance_mobilizations`、`update_colonization`、`update_cbs`、`culture::update_research`、工业/军事分数、排名、列强、影响力、危机、选举 | 其后至 :5255 前 | 各自 |
| 8j | `if (current_date.value % 4 == 0) ai::update_ai_colonial_investment` | 约 :5250 | |
| 8k | 军事 AI：`alice_eval_ai_mil_everyday`（默认 0.0）决定是否每日 `make_defense`/`make_attacks`/`update_ships` | :5255-5259 | 并行 over nation |
| 8l | `take_ai_decisions`；`update_events` | :5260 后 | combinable 并行评估 |
| 8m | 每月第 1 周（`day_of_week == 6`）`update_modifier_effects` | :5266-5271 | |
| 8n | `switch(day 1..31)` 月度摊派 | :5274-5413 | |
| 8o | `apply_regiment_damage` | :5415 | 串行倒序 |
| 8p | 每月 1 日：1 月 `recalculate_upper_house`/`update_influence_priorities`/`generate_sea_trade_routes`/`recalculate_markets_distance`；4 月偶数年 `remove_small_pops`；5 月 `prune_alliances`/`update_factory_types_priority`；7 月 `update_influence_priorities`+`recalculate_markets_distance`；10 月 `yearly_pulse`；3/6/9/12 月 `quarterly_pulse` | :5417-5457 | |
| 8q | `general_ai_unit_tick`、`update_ai_campaign_strategy`、`run_gc`、`blackflag`、`daily_cleanup`、`update_connected_regions` | :5460-5493 | |
| 8r | province / nation `update_cached_values` | :5494-5495 | |
| 9 | 单人：`swap_demographics_demographics_alt` + `alt_demographics_update_extras` | :5505-5509 | 三路并行 |
| 10 | Lua `lua_on_daily_tick` | :5514-5522 | |
| 11 | `player_data_cache` 记录 | :5528-5541 | |
| 12 | autosave | :5553-5568 | |

`parallel_for(0,15)` 的 15 项（`:5137-5195`）：`ai::refresh_home_ports`、research_points、land_unit_average、ship_scores、naval_supply_points、recruitable_regiments、total_regiment_counts、**update_employment**（:5169）、admin efficiency + rebel org、daily_leaders_update、party_loyalty、flashpoint_tension、ticking_war_score、dig_in、blockade_status。

### 4.8 主循环与 UI 线程握手

`game_loop()`（`system_state.cpp:5701-5750`）：速度常量 `{0, alice_speed_1..4}`；轮询 15ms sleep；host 走 `command::advance_tick`；每 tick 前后一把 `ugly_ui_game_interaction_hack`（`:5716`、`:5741`）；`start_logger_thread`（`:5689`）启动日志线程消费 `ConcurrentQueue`；UI 线程 `ui_cache::process_update`（`system_state.cpp:686-740`）在 `ui_cache` 线程跑，靠 `ui_cached_vector` 的 try_lock 与 `game_state_resetting_lock` 与游戏线程解耦。设计文档 `docs/game_loop_basics.md` 描述了 `actual_game_speed.acquire/release` 与 `game_state_updated.exchange(acq_rel)` 的握手。

### 4.9 并发设计的可迁移总结

- 该项目的并行度建立在“**世界被切成互不共享的可变小格（market/province/nation）+ 少量只读全局**”之上；
- 没有锁、没有原子化的 per-cell 锁——全靠粒度与阶段划分；
- 代价：跨格汇总必须显式 buffer + 归约，代码里到处是“阶段标记 + buffer 命名”的仪式；
- 换来的是：几乎线性扩展的每日经济 tick 与确定性的 MP。

### 4.10 并行扇出的层级结构（文字调用图）

```
game thread: single_game_tick()
├─ parallel_for(0,7)        POP 计算（ideology/issues/type_changes/assimilation/migration×3）
├─ parallel_for(0,7)        POP 应用（militancy/consciousness/growth/...）
├─ [串行] apply_* + compact
└─ parallel_invoke
   ├─ 主逻辑
   │  ├─ parallel_for(0,15)  15 项每日任务（含 update_employment）
   │  ├─ economy::daily_update
   │  │  ├─ parallel_for(0,10) / parallel_for(0,6) / parallel_for(0,5)（阶段并行）
   │  │  ├─ parallel_for(0,labor::total)
   │  │  ├─ parallel_for(1,total_commodities)
   │  │  ├─ execute_parallel_over_market
   │  │  ├─ execute_parallel_over_pop
   │  │  ├─ execute_parallel_over_province
   │  │  ├─ for_each_nation_owned_province_parallel_over_nation ×3
   │  │  └─ execute_serial_over_factory / execute_serial_over_market（串行点）
   │  ├─ logistics::update_supply_routes_daily（parallel_for(0,16) + parallel_invoke 分桶）
   │  └─ parallel_invoke ×3（recover_land_org / recover_naval_org / repair_ships）
   └─ alt_regenerate_from_pop_data_daily
      └─ alt_mt_regenerate_from_pop_data（按 current_date % 8 分组并行）
```

**读图要点**：并行层级只有“一层任务级 + 一层实体级”，没有嵌套的实体级并行（内层函数内部不再 `parallel_for` 实体切片）；唯一的嵌套是 `parallel_invoke` 包 `parallel_for`（`system_state.cpp:5135`）。`[推断]` 作者是在规避 TBB 的嵌套分区开销与线程超额分配——一个 8 核机器上 7+2 层的扇出刚好铺满，再多层只会让工作窃取争抢。

### 4.11 为什么是 `parallel_for(0,15)` 而不是 15 个 `parallel_invoke`

每日 15 项任务（§4.7）写成一次 `parallel_for(0, 15)` + `switch(i)`，而不是 15 个 lambda 的 `parallel_invoke`。`[推断]` 动机有二：

1. **给动态调度留口子**：`parallel_for` 的区间可以被切成块，任一完成即可取下一个，避免长任务（如 `update_employment`）成为 straggler；
2. **避免 lambda 捕获膨胀**：`parallel_invoke` 需要捕获 `state` 与局部量 15 次，`parallel_for` 只有一份 lambda。

代价是可读性差，且调试器/原生栈里都看不到“第几项”的名字；`set_profile_point` 的 47 个点也说明作者是靠 profile 工具而非栈来定位阶段的。另一个后果是**这 15 项必须在语义上彼此独立**：它们不能有先后依赖，否则 `parallel_for` 的乱序完成会让结果不确定。实际检查 15 项（`system_state.cpp:5137-5195`）：`ai::refresh_home_ports`、`research_points`、`land_unit_average`、`ship_scores`、`naval_supply_points`、`recruitable_regiments`、`total_regiment_counts`、`update_employment`、`admin efficiency + rebel org`、`daily_leaders_update`、`party_loyalty`、`flashpoint_tension`、`ticking_war_score`、`dig_in`、`blockade_status`——表面上互不相干，但 `update_employment` 与其它项都读 `labor` 相关量，因此 `update_employment` 写入的字段必须不被同日其它 14 项读取；若新增任务依赖其中任何一项，就需要把它挪到 `parallel_for` 之外。`[实证]`（列表）+ `[推断]`（依赖分析）

### 4.12 线程数与负载均衡

仓库未见显式的线程池大小配置（`concurrency::` 在外部实现里）；`parallel_for` 传入的都是逻辑区间，块大小由实现决定。两个可见的“分块”线索：
- `demographics.cpp:2113` 的 `executions_per_block = 16 / ve::vector_size` 与 `pexecute_staggered_blocks` 把 `16 * divisions` 作为 stride，等于假设向量宽 × 4～16 块的粒度；
- `events.cpp` 与 `ai.cpp` 的 32 块按日轮转（`block_index = date.value & 31`），块数 32 与典型核数相匹配。
`[推断]` 该项目默认在 4–16 核桌面上运行，粒度按“每核几十到几百个实体”设计，不是服务器级 NUMA 优化。

---

## 5. `docs/rules.md` 关键规则摘要（1850 行逆向笔记）

**性质提醒**：`docs/rules.md` 是 Vic2 行为的逆向笔记，行文频繁出现 “I think / maybe / possibly”，句式多为假设；它不是 Alice 的实现规格，本文摘要用于理解“Alice 想模仿什么”。以下按主题归纳（行号为 `docs/rules.md` 的大致区间；引用时建议以原文为准）：

1. **经济循环（≈:183-337、:475-664、:845-1032）**
   - 价格：每轮有 ±0.01 档的循环调整、供需比驱动；商品买卖按“先到先得+概率”；
   - 工厂：内部利润率、就业调整速度、关闭与删厂条件；工匠有 1.15/0.85 档产出/需求波动；RGO 供需比 1.05/1.1/0.9 档；
   - 银行“隐形货币”：国家借贷并非真实资金转移；
   - 贷款利息、破产条件。
2. **POP（≈:1033-1232）**
   - 月度更新：成长、迁移、晋升、同化；好战、觉醒、识字率、意识形态、议题的更新方向与“影响量”清单；生活需求不满导致的饥荒死亡。
3. **政治（≈:1233-1272）**
   - 选举、上院按人口权重投票、改革条件（`can_enact_*_reform` 对应物）、政党忠诚、国家焦点。
4. **军事与战争（≈:664-845 与后续）**
   - CB 制造、宣战/停战、盟友加入、和谈与 15 种 `po_*` 战争目标、战争分数、动员、征服、围城表、陆战/海战、补给上限、单位日更、月补员、修船、月损耗、移动、编制；
   - 叛乱：运动 radicalism、镇压、叛军成立、胜率、省份叛离、叛军胜利。
5. **事件（≈:1330+ 区域）**
   - quarterly/yearly pulse 在 1–90/1–365 天内均匀分布；随机事件每日检查；省事件倍率 2；最大触发次数；
   - Alice 实现对应 `events.cpp:523-600`（32 块按日）、`alice_max_event_iterations = 8`。
6. **其它**
   - 科技/发明、分数排名、列强/影响力、危机、殖民、外交、犯罪、月度关系调整、plurality 等。

**可用性评估**：适合做“**设计意图目录**”（系统有哪些规则、规则之间如何互相牵制），不适合做数值参考。项目里真正自洽的数值来源是 `src/parsing/defines.hpp` 的 `alice_*` 与 `economy_constants.hpp` / `economy_pops_constants.hpp` / `military_constants.hpp`。

---

## 6. 关键数据结构字段表与常量表

### 6.1 核心实体字段速查（schema 行号见 §1.6 / §2.1）

| 实体（storage） | 关键字段 | 备注 |
|---|---|---|
| `pop`（compactable 300000） | size、savings、uconsciousness、umilitancy、uliteracy、uemployment、satisfaction、udemographics[]、dominant_ideology、dominant_issue_option、is_primary_or_accepted_culture、poptype、religion、culture | 量化见 §2.1；id 不稳定 |
| `province`（contiguous） | owner / controller、building_level[5]、current_modifiers(vector_pool 90000)、demographics/demographics_alt、labor_{price,supply,demand,expected_pb,actual_pb,expected_ps,actual_ps}、pop_labor_distribution、tax_base_{poor,middle,rich} | 另有 bitfield 标志（is_overseas 等） |
| `market`（erasable 6000） | supply/demand/intermediate_demand/consumption/stockpile/government_stockpile、price、price_confidence、expected_/actual_probability_to_{buy,sell}、aggregated_{demand,supply}_history、life_needs_costs、gdp、pop_investments | 每商品一列 |
| `nation`（erasable 2000） | demographics/demographics_alt、poor/middle/rich_tax、treasury、debt、national_bank、subsidy_token_total、commodity_float_buffer_1..3、unit_supply_and_build_commodity_float_buffer_1..3、global_flag_variables、nations_by_rank | 预算/税/补贴/缓冲 |
| `factory`（erasable 100000） | size、employment（三类）各 float、factory_bank、production type | 串行就业更新 |
| `trade_route`（compactable 80000） | volume、distance_km、max_throughput、各 commodity 中间量 | 每路线×commodity |
| `land_battle`（erasable 1000） | attacker/defender front/back line `array<battle_regiment, 30>`、reserves `vector_pool{5000}`、start_date、dig_in、war | 每 5 天结算 |
| `regiment`（erasable 32000）/`army`（8000）/`navy`（10000） | unit_variable_stats、organization、strength、supply_values(`supply_path` vector)、mobilization_order、ship flags | `unit_priority` low/normal/high |
| 其它 | `local_market`（compactable 6000，unique-unique）、`province_adjacency`/`nation_adjacency`、`state_instance`（swappable demographics） | |

### 6.2 常量表（按文件）

**`src/economy/economy_constants.hpp`（82 行）**：
`factories_per_state_required_city_size = 60000`；`stockpile_targets_demand_mult = 0.05`；`stockpile_to_supply = 1/365/3`；`stockpile_spoilage = 1/3650`；`stockpile_expected_spending_per_commodity = 1000`；`market_savings_target = 1e6`；`trade_transaction_soft_limit = 1000`；`subsistence_factor = 5`；`payouts_spending_multiplier = 10`；`investment_pool_investment_per_day = 0.25`；`*_greed = 0.1`（:75-78）；`government_stockpile_spoilage = 0.001`；`price_history_length = 256`；`gdp_history_length = 128`；`unit_reinforcement_demand_divisor = 28`；`merchant_cut_foreign = 0.05`；`merchant_cut_domestic = 0.001`；`trade_goods_lost_per_km = 0.01/6000`；`min_trade_expansion_multiplier = 0.15`；`trade_demand_satisfaction_cutoff = 0.7`；`base_qol = 0.75`（:50）。

**`src/economy/economy_pops_constants.hpp`**：`trade_dividends_rate = 0.001`、`production_dividends_rate = 0.05`、`market_tax = 0.00001`。

**`src/economy/price.hpp`**：商品 speed 0.02/smoothing 0.0075/fast×200；劳动 speed 0.02/smoothing 1/fast×100；价格范围 [1e-12, 1e12]。

**`src/parsing/defines.hpp` 的 `alice_*`（默认值，文档见 `docs/extensions.md:478-544`）**：

| 分类 | 关键项 |
|---|---|
| 需求/消费 | `alice_lf_needs_scale=4.0`、`alice_ev_needs_scale=1.0`、`alice_lx_needs_scale=1.0`、`alice_needs_scaling_factor=200000`、`alice_needs_lf_spend=0.05`、`alice_needs_ev_spend=0.45`、`alice_needs_lx_spend=0.50`、`alice_need_drift_speed=0.0001`、`alice_sat_delay_factor=0.1` |
| 就业/工厂 | `alice_factory_per_level_employment=10000`、`alice_rgo_per_size_employment=10000`、`alice_factory_refit_cost_modifier=0.1`、`alice_factory_build_time_mult=0.1`、`alice_province_building_build_time_mult=0.1` |
| 投资/储蓄 | `alice_invest_capitalist=0.25`、`alice_invest_aristocrat=0.0125`、`alice_invest_middle=0.0125`、`alice_invest_farmer=0`、`alice_save_capitalist=0.01`、`alice_save_aristocrat=0.01`、`alice_save_middle=0`、`alice_save_farmer=0` |
| POP 动态 | `alice_ideology_base_change_rate=1.0`、`alice_militancy_decay=0.015`、`alice_max_starvation_degrowth=0.0012`、`alice_overseas_mil=0.035`、`mil_ideology=-0.1`（:570） |
| 经济预模拟 | `alice_economy_presim_days=730` |
| 外交/军事 | `alice_substate_subject_money_transfer=40`、`alice_puppet=30`、`alice_reg_move_to_reserve_org=0.1`、`alice_combat_min_dice_roll=0`、`alice_combat_max_dice_roll=9`、`alice_eval_ai_mil_everyday=0.0` |
| 事件 | `alice_max_event_iterations=8` |

**`src/military/military_constants.hpp`（109 行全文）**：`min_combat_width = 2`（:44）；`naval_battle_distance_to_center = 1000`（×0.1 定点）、`total_distance = 2000`、`speed_mult = 1000`；`river_crossing_modifier = -1`、`strait = -2`；`days_before_retreat = 11`；海军脱战损耗 0.01/月 + 0.02/月；`unit_priority {low=-1, normal=0, high=1}`；`battle_role`/`battle_line` 枚举。

**`src/common_types/constants_dcon.hpp`**：`max_combat_width = 30`（:52）、`max_building_types = 5`（:47）、`max_production_type_bonuses = 6`、`province_building_type {railroad, fort, naval_base, bank, university}`（:44）。

### 6.3 劳动市场五档与统计枚举（`src/economy/economy_stats.hpp`）

- `labor::{no_education=0, basic_education=1, high_education=2, guild_education=3, high_education_and_accepted=4, total=5}`（`:13-18`）——**省劳动市场按 5 档教育水平分别有 price/supply/demand/expected/actual 列**（§1.6 的 province labor 字段族按此展开），因此 `parallel_for(0, labor::total)` 是“每省 × 5 档”。
- `pop_labor` 细分 10 类（`:28-42`），描述 POP 的“劳动类型”（农民、无教育劳工、接受文化的高教育……）；与 `signature_labor_type`（`demographics.cpp:3220-3247`）配合把 POP 映射到 5 档之一。
- `economy_reason`（`:45`）枚举，用于标记经济数值变化原因（调试/统计用）。
- 登记接口：`register_demand` / `register_intermediate_demand` / `register_domestic_supply` 各有标量与 vector 三态重载（`economy_stats.hpp` 的函数声明族；实现见 `economy_stats.cpp:37-49`、`:51`、`:169`、`:192`）。`[实证]`

### 6.4 与 POP 相关的阈值/周期速查

| 项 | 值 | 锚点 |
|---|---|---|
| 每日删除 POP 下限 | `size < 1.0f` | `demographics.cpp:4170-4178` |
| 两年一次（4 月偶数年）删除小区块 | `size < 20.0f` | `demographics.cpp:4180-4188`；`system_state.cpp:5442` |
| POP 量化 | 觉醒/好战 uint16(÷65535×10)、识字 uint16(÷65535)、就业 uint8(÷255) | `demographics.hpp:15-59` |
| 满意度单 float 三段 | sat×3 / sat×3−1 / sat×3−2 | `demographics_templates.hpp:48-61` |
| 好战衰减 | `alice_militancy_decay = 0.015` | `defines.hpp`；`demographics.cpp:2222` |
| 觉醒衰减 | 硬编码 `×0.99` | `demographics.cpp:2300-2343` |
| 议题变化率 | `issues_change_rate = 0.20` | `demographics.cpp:2552` |
| 意识形态上限 / 议题上限 | 64 / 720 | `demographics.cpp:2422`、`:2565` |
| 同化最小落盘量 | `0.001` | `demographics.cpp:3113-3116` |
| 饥荒最大衰减 | `alice_max_starvation_degrowth = 0.0012` | `defines.hpp`；`demographics.cpp:2681-2737` |
| 海外好战加成 | `alice_overseas_mil = 0.035` | `defines.hpp` |
| 职业转换 urbanization 系数 | `min(1, urban_size/(pop+eps))` | `demographics.cpp:2848-2961` |
| 焦点国 promotion 优先 | national focus | `demographics.cpp:2930-2932` |
| 行政推动迁移基数 | `administration_base_push = 0.9` / `additional_province_weight = 0.1` | `demographics.hpp:233-234` |
| 士兵人口转化 | `pop_size_per_regiment` | `military.cpp:6980-7050` |
| 叛乱组织增长基数 | `org_gain_factor = 0.4` | `rebels.cpp:878-926` |
| 升级为叛军的 militancy 门槛 | `mil_on_reb_move` | `rebels.cpp:288-301` |

---

## 7. 可迁移到自研 WorldBox-like 的模式

> 前提差异：Project Alice 是“回合 = 日”的 19 世纪大战略，实体量级为 30 万 pop / 数千省 / 数百国。WorldBox-like 是瓦片世界 + 小实体（单位/城市/王国），“天”为 tick。因此下列模式按“是否值得借鉴”排序，并给出适配建议。

1. **列式存储 + 稳定句柄（SoA）**：世界实体全部 SoA（不是 `vector<City>` 的 AoS），句柄即 `id(index, generation)`。Alice 用“contiguous 永不失效 + compactable 需慎缓存”两档；WorldBox-like 建议直接给所有可删实体加 generation，彻底避免 pop_id 问题。借鉴意义：★★★★★。
2. **“热字段压缩 + 冷字段 float”的字段分级**：Alice 的 militancy/consciousness/literacy/employment 用 uint8/uint16 定标，热循环按向量切片；WorldBox-like 可对“每单位 0–100 的心情/饥饿/士气”用 uint8，对世界规则用 float。
3. **两阶段更新（compute → buffer → apply）**：所有“会创建/删除/改关系”的变化必须缓冲后串行 apply；并行只做纯计算。这是 Alice POP 系统最值得抄的骨架（§2.3）。
4. **按日交错（staggered blocks）**：把 30 万实体按 `date` 轮转分批，每天只更新 1/N，既削峰又模拟“异步生活”。WorldBox-like 可直接用 `tick % K` 分批城市/单位。
5. **子市场独立并行（market-cell 分区）**：Alice 以“市场”为并行单位，市场之间不共享可变数据；等价到 WorldBox 可以是“每个王国/区域独立结算经济与人口，再用贸易层连接”。★★★★★。
6. **聚合数组（demographics key）**：把按 pop_type、culture、religion、ideology、issue 各自分段的聚合量预计算成数组，供 AI 与修正快速查询。WorldBox-like 可简化为“按种族/职业/宗教的固定小数组”，不必用这种随类别表线性增长的键空间。
7. **单 float 存多段满意度**：用 0–3 的连续量表达“三层需求满足度”，省字段、省内存、平滑过渡（§2.4.10）。可迁移但可读性差，建议配 `get_*` 访问器。
8. **价格与价格信心分离**：市场同时有“价格”和“对价格的信心”，信心的均值回归防止价格被一次性冲击打飞。★★★★。
9. **期望概率 vs 实际概率**：需求计划（expected）与实际满足（actual）分离，并做指数平滑（`alice_sat_delay_factor`），是“配给制 + 价格”的廉价替代。★★★★。
10. **确定性键控 RNG**：Philox/PCG 以 `(seed, tick, entity_id, salt)` 为键，不共享可变状态；并行评估顺序无关。★★★★★（多人/回放必备）。
11. **combinable → 排序 → 串行提交**：并行评估 AI/事件，结果按实体 id 排序后串行落地，保证确定性。★★★★。
12. **“并行读旧值、另路写 alt、末尾 swap”**：两个版本 alternation 避免读写冲突（§2.2）。适合有大量“统计聚合”的模拟，但要注意只有一份数据是 authoritative。
13. **小上限硬编码 + static_assert**：`max_combat_width=30`、ideology ≤ 64、issue ≤ 720、`building_information` 104 字节——在 SIMD/序列化/内存预算里是优点，在 MOD 化里是缺点；WorldBox-like 若做社区模组建议改为配置上限 + 运行期检查。
14. **define 驱动的可调系数**：所有玩法系数放 `defines`（`alice_*`），源码不写死。★★★★★。
15. **序列化标签（save/scenario/mp_checksum_excluded）**：给字段标“进存档”“进剧本”“不进校验和”，能把临时缓冲直接登记在 schema 里。★★★。
16. **热结构位域打包**（`battle_regiment` 8 字节、`ship_in_battle` 16 位 flags）与**定长小数组**（`array<battle_regiment,30>`）：战斗这类被高频扫描的结构受益明显。
17. **UI 缓存线程 + 快照**（`ui_cache` + try_lock 返回快照）：模拟线程从不等 UI；UI 拿到“最近一次快照”并在更新前用 dirty flag 判断。★★★★。
18. **A* 等临时容器 `thread_local`**：路径搜索不每次分配。★★★。

---

## 8. 避坑清单（针对借鉴/复刻者）

1. **不要把 `pop_id` 当稳定引用**。Alice 的 pop 是 compactable，跨 tick 需存 `(province, culture, religion, pop_type)`（`docs/accessing_data.md:99-101`）；WorldBox-like 若沿用“删除即 swap”，要么加 generation，要么存不可变复合键。
2. **单生产者队列的“单生产者”会被并行循环打破**。`SPSCQueue::try_emplace` 在 `parallel_for` 内被调用（§4.5 #1）。任何“并行评估、可能发通知”的代码都必须把通知收集到本地，串行后统一 `post`。
3. **区分“在并行循环里写共享变量”与“多线程写同一变量”**：`economy_pops.cpp:694` 的 `ui_state.last_tick_investment_pool_change += investment` 看似竞态，实际因外层按 nation 分片且只对 `local_player_nation` 命中而有单一写者（§4.5 #2）；但它仍是写在 worker 线程里的主线程共享字段，读端必须等并行域结束（当前读点在事后），一旦分片方式改为按省并行就会真的竞态。真正要防的是“多个迭代写同一变量/同一实体”。同时注意 `notification::post` 的 `try_emplace` 返回值被忽略：队列满（2048）时静默丢消息（`notifications.cpp:13`）。
4. **scratch buffer 的“此缓冲当前空闲”注释不是契约**。给每个缓冲建“使用清单”，或改用 `thread_local`/函数局部；Alice 的 `nation_commodity_float_buffer_*` 体系非常脆弱（§1.7）。
5. **函数内 `static` 集合 = 隐式“仅串行调用”标记**。给这类函数加 `assert` 或改 `thread_local`；否则某天有人把它挪进 `parallel_for` 就随机坏。
6. **`update_*` 的调用顺序是语义的一部分**，不是优化。经济管线（§3.1）中价格在末尾更新，所以需求看的是昨日价格；把价格提前会改变反馈环并可能发散。改顺序必须一起改 presim 与测试。
7. **`parallel_invoke` 两路共享同一批数据时，必须确认只写 alt 或在末尾合并**。`system_state.cpp:5135` 的“主逻辑 + alt_demographics”分工是设计出来的，不是随便能加第三路。
8. **presim/加速分支会遮蔽正常路径的 bug**。`presimulate` 在 `NDEBUG` 下只跑 2 步（`economy.cpp:1051-1070` 附近），所以 release 构建根本不会暴露 730 步预模拟里才出现的数值问题；同理 `alice_economy_presim_days` 只用于 debug。
9. **空的安全检查最危险**：`sanity_check` 的函数体被整体注释掉（`economy.cpp:132`），别误以为它有校验。
10. **定容/位域/`memcmp` 的 padding 陷阱**：`fixed_size_vector` 的比较依赖构造时 `memset` 清零 padding（`container_types_dcon.hpp:333-508`）；位域打包要小心无符号扩展与端序。
11. **硬上限（64/720/30/5/6）在任何“MOD/扩展”场景下都会变成事故**；要么 assert+文档，要么动态化。
12. **“已死容器”不要误用**：`fixed_size_vector` 全仓无调用点（§1.5）；不要把它当“官方推荐容器”。
13. **每次 `merge_sort` 都堆分配**（`container_types.hpp:397` 附近），`median_price_slow` 每次新建 vector 排序（`economy_stats.cpp:287-300`）；在热循环里复刻这两种写法会触发分配压力，WorldBox-like（可能用托管语言）更应直接复用缓冲。
14. **交易矩阵 O(nation²)**（`economy.cpp:3121-3264`）在 200 国时约 4 万格×4 张 map；如果 WorldBox-like 的“王国数”可能上千，应换成稀疏表。
15. **`docs/economy_design.md` 是过时文档**（称“parallelism impossible”）；`docs/rules.md` 是“猜测性逆向笔记”。引用文档时先核对代码。
16. **不要在 `parallel_for` 里读写 `dcon` 的同一对象列**，即使“看起来每个省都独立”：同一个 nation 的 `tax_base`、同一个 market 的 `needs_scale` 都是共享列。Alice 的 `for_each_nation_owned_province_parallel_over_nation` 保证“同一国同一线程”，用的是“按国分组”的遍历模板而不是裸 `parallel_for`（§4.2）。
17. **输入冻结**：`pop get_savings()` 在 `daily_update` 里被 `income_buffer` 多处读，若中途某个并行段改了 savings，后面读到的就是新值——Alice 通过“收入汇总在收入阶段、税在税阶段”来保证；新加逻辑要确认自己在哪个阶段。
18. **`expected` 与 `actual` 同时更新时先算 ratio 再写**，否则会读到已更新的另一侧（§3.4 的价格信心、§3.2 的 `price_ratio` 都是先把 current/next 存下再写）。
19. **不要给一个市场内并行的同时再并行省**（嵌套）；Alice 的并行扇出固定为“外层任务级 parallel_for → 内层函数自己决定”，没有嵌套并行，以免 TBB 过度分包。
20. **`ui_cache` 的 try_lock 返回 optional**：拿不到快照时 UI 必须容忍“这一帧没数据”，不要退化成阻塞锁。
21. **`register_demand` 的 `assert(amount >= 0 && isfinite)` 在 release 下不存在**（`economy_stats.cpp:37-49`）：debug 里能当场抓到的 NaN/负需求，发布版会静默污染市场数组并传播到后续多日。`[推断]` 要长期维护，应把这类断言改成 clamp + 计数（或 at least debug-only 统计上报）。
22. **`NDEBUG` 改变模拟行为**：`presimulate` 在 release 下只跑 2 步、debug 跑 730 步（`economy.cpp:1051-1070` 分支）——**“同一存档在 debug 和 release 下经济初值不同”**。这会让“只在 release 复现”的问题变成常态；复刻者若照搬这一手，务必把差异写进文档，或把步数改为纯配置、不依赖构建宏。
23. **用“并行写另一个版本 + swap”的 alt 缓冲时，确保没有第三方也在写它**：`demographics_alt` 在 `parallel_invoke` 的 alt 分支被写（`system_state.cpp:5135`、`demographics.cpp:2038`），但 `alt_mt_regenerate_from_pop_data` 与 `alt_demographics_update_extras` 分属两个不同阶段（前者在 `parallel_invoke` 内，后者在 `swap` 之后 `system_state.cpp:5509`）——日程表一旦挪动就会变成双写者。
24. **别把“分段并行”当成“随便拆”**：`system_state.cpp:5214-5224` 的 `parallel_invoke(recover_land_org, recover_naval_org, repair_ships)` 之所以安全，是三者的写入集合（陆军 org、海军 org、舰船 hp）不相交；新加一路前先列写入集合，而不是看名字是否“听起来无关”。
25. **“非 dcon 的 std 容器状态”在存档/热重载时需要显式重建**：`nations_by_rank`、`connected_region_is_coastal`、各类 cached values 都在 `regenerate_unsaved_values`/`restore_unsaved_values`/`update_cached_values` 里手工维护（§1.11）；新增缓存字段时最容易漏掉这条。

---

## 9. 未验证项与后续调查建议

- `concurrency::parallel_for` 的实际实现与调度策略不在本仓（`CMakeLists.txt:489` 只对非 WIN32 链接 TBB）`[推断]`；因此“Windows 上并发行为与 Linux 是否一致”未验证。
- `USE_LLVM` 路径（意识形态/晋升的 LLVM 函数）未阅读；仅确认 `CHECK_LLVM_RESULTS` 存在。
- `update_issues`/`update_ideologies` 的“按日交错”具体轮转公式仅从调用结构与 `offset` 参数推断，未逐行核对其 `if (day % N)` 条件（`[推断]`）。
- `alt_regenerate_from_pop_data_daily` 与主逻辑并行的读写集合只做了结构性阅读（§4.5 #5），未穷举主逻辑中所有读 `demographics` 的点。
- 战斗系统（`military.cpp` 11450 行）只精读了 `update_land_battles`/`apply_regiment_damage`/`notify_on_*`/`process_line_damage` 入口；海战内部公式、围城表、`update_movement` 与动员未展开。
- `ai/ai.cpp` 只读了决策汇总与 `take_ai_decisions` 结构；AI 预算/军事策略细节未展开。
- `terms.hpp`/`terms_pure.hpp` 未读；`politics.cpp` 的选举与改革只核对到 `update_elections`/`recalculate_upper_house`/`can_enact_*` 的行号。
- `docs/rules.md` 只按主题摘读约 1100 行（1-180、183-337、337-445、475-664、845-1032、1033-1142、1142-1232、1253-1272），剩余约 700 行（事件、殖民、危机等后半部）未逐行。
- 所有并发隐患均未通过运行/TSAN 复现，等级为文本分析估计。

（全文完）
