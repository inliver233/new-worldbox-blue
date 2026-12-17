# 17-project-alice 精华提炼卡（ESSENCE）

> 每条固定五段：机制（带锚点）｜设计洞察｜可迁移模式（数据结构/接口/伪代码）｜适用边界与代价｜对自研 WorldBox-like 的落点。锚点均为 `repos/17-project-alice/` 内相对路径与行号（已逐一核对存在）。

---

### 精华 1：DataContainer + schema 生成整个世界的 SoA 实体存储
- **机制**：`src/gamestate/dcon_generated.txt`（54 objects / 78 relationships / 7490 行 JSON-like 定义）是所有游戏状态的唯一真源；生成器产出 `dcon::*_id` 句柄、`fatten()` 胖句柄、`for_each_*`、`in_*`、`execute_parallel_over_*`、`vectorizable_buffer`、`ve::fp_vector` 运算与存档序列化。存储策略三分：`contiguous`（稳定不可删，如 province `:1472`、state `:3507`、nation 表 `:3983`）、`erasable`（空闲槽复用，如 market `:4891`、factory `:5571`、trade_route `:5353`）、`compactable`（删除后前移紧凑，如 pop `:6207-6290`、province_adjacency `:1996-2040`、diplomatic_relation `:5393-5420`）。字段级 `tag{scenario, save, keep_after_state_reload, mp_checksum_excluded}` 直接控制存档范围与 OOS 校验。
- **设计洞察**：把"数据布局 + 生成代码 + 存档格式 + 并行遍历 + 校验和范围"收拢为一个 schema，使得加字段、改存储策略、调校验范围都是一处改动；实体是行号（整数句柄）而非指针，天然可做二维数组下标和密集 SIMD 处理。
- **可迁移模式**：
  ```
  table province (contiguous, 17000):
    owner: nation_id (save)
    controller: nation_id (scenario, save)
    ...
  relationship province_adjacency (compactable, composite_key):
    province_a: province_id
    province_b: province_id
  -> gen: id 类型 / 关系数组 / get_X_by_pair(a,b) / for_each / execute_parallel_over
  ```
- **适用边界与代价**：需要代码生成器与构建集成（`CMakeLists.txt:618-650` 四条自定义命令）；`compactable` 表删除会令外部句柄失效（`docs/accessing_data.md:99-101` 用"省+文化+宗教+类型"四元组重定位）；表容量硬上限（province 17000、pop 300000、factory 100000）。
- **对自研 WorldBox-like 落点**：若世界实体规模上万（生物/地块/建筑/文明），采用"schema 文件 → 生成 id、列存储、序列化、并行遍历"的最小版（哪怕先用 Python/TS 生成器）；从第一天给每个字段打 `save/mp_checksum` 标签，后续加联机/存档零返工。

---

### 精华 2：单线程只读阶段表 + 确定性 checksum（可回放的世界）
- **机制**：`sys::state::single_game_tick()`（`system_state.cpp:4937-5570`）是硬编码顺序表：日期+1 → 外交消息 → 月摊 POP 计算/应用 → `parallel_invoke` 主块（15 项常规更新 → 损耗/移动 → 经济日更 → 补给 → 建设 → 战斗 → 动员/科研 → 排名/大国/影响力 → 危机/选举 → AI → 事件）→ 周更修正 → 按日号月更（`(day+offset)%days_in_month`）→ 年更（1 月 1 日）→ 预算/年度脉冲 → 单位 AI → GC → Lua 日钩子 → 自动存档。每步注释标明依赖（如 `:5236-5246`"工业分→军事分→排名→大国→影响力"）。三套校验和 `get_save_checksum/get_mp_state_checksum/get_state_checksum`（`:5592-5627`）。
- **设计洞察**：不引入通用 ECS 调度器/依赖图，而是用显式顺序保证行为可解释、可复现；把"需要并行且互不依赖"的项收进 `parallel_invoke` 块，把"有依赖"的放回主块注释说明。联机不是事后加，而是与主循环同时设计。
- **可迁移模式**：
  ```
  tick():
    date += 1
    step_parallel_unordered(POP_monthly_chunk)
    parallel_invoke(
      [](update_flags), [](update_diplo), ... [](economy_daily),
      [](construction_advance), [](resolve_constructions), ...)
    staggered_monthly(day, systems)
    if is_jan_1: yearly()
    lua_on_daily_tick()
  ```
- **适用边界与代价**：顺序表 600 行集中在单函数，维护成本高（增步骤要读懂相邻依赖）；`static` 局部缓冲（`politics.cpp:767`、`events.cpp:715`）在并发下需小心；单机又有 alt 并行路径（`system_state.cpp:5498-5510`）致潜在分叉。
- **对自研 WorldBox-like 落点**：先写一张"日/周/月/年"调度表 + 固定顺序，配 `state_checksum` 每天输出；确认确定性后再逐步并行化块内子系统，而不是一开始上通用任务图。

---

### 精华 3：命令管线作为唯一状态写入口（单机/联机同一路径）
- **机制**：`cmd_header{type, padding, player_id, payload_size}`（`commands_containers.hpp:10-27`，`static_assert` 无隐式填充）+ `command_data` 载荷（`<<`/`>>`/`get_payload<T>`/`check_variable_size_payload`，`:29-178`）。`add_to_command_queue`（`commands.cpp:42-98`）单人走 SPSC 队列、联机走 ConcurrentQueue；`execute_pending_commands`→`try_execute_command`（`:8350-8399`，先 `can_*` 再执行、校验载荷长度）。联机 lockstep：主机 `advance_tick`、客户端 `execute_advance_tick`（`:6120-6165`），主机发 `get_mp_state_checksum` 比对，失配触发 `generate_full_oos_report`（`network.cpp:1583`）。网络层 `host_command_wrapper{cmd_data, selector_arg, selector_function, host_execute}`（`network_containers.hpp:37-49,79-105`）统一"广播/单播 + 是否本机执行"。
- **设计洞察**：用户输入、AI 决策（部分）、Lua/控制台命令都走同一类型化命令总线；先 `can_*` 再执行让作弊/冲突检查集中；命令是纯数据+定长头，天然适合网络与回放。
- **可迁移模式**：
  ```
  struct CmdHeader { uint8 type; uint8 pad; uint16 player; uint32 size; };
  queue.enqueue(Cmd{type, player, payload});
  tick: for c in queue.drain(): if can_##c(state,c): exec_##c(state,c);
  ```
- **适用边界与代价**：命令处理表 8400 行的手写分派；`get_payload<T>` 直接 `reinterpret_cast` 要求发送/接收端同 ABI/字节序；部分系统（人口月更、建设）直接在 tick 内改状态未走命令，命令总线不是 100% 的写入口。
- **对自研 WorldBox-like 落点**：玩家/上帝操作先落成命令对象再统一执行，是为"回放、存档校验、联机、AI 共用玩家接口"留的接口；不必一开始做定长二进制，可先用 JSON 命令 + 版本号。

---

### 精华 4：市场-劳动力-价格-贸易路线的闭环经济
- **机制**：每州一个 `market` + 1:1 `local_market`（`dcon_generated.txt:4891,5334-5350`），`trade_route` 带 `volume` 商品数组（`:5353`）。价格按 `price.hpp:18-51` 供需比差值驱动（商品 speed 0.02 / smoothing 0.0075；劳动力/服务 smoothing 1），截断泰勒 `exp_minus_one`（`:13-16`）可跑标量或 `ve::fp_vector`（`adaptive_ve.hpp:1-107`）。每日 `economy::daily_update`（`economy.cpp:2923-5900`，含 `set_profile_point` 分段）更新价格/置信度/中位价/补贴/私人投资；`presimulate` 730 天预模拟（`:1051-1070` + `defines.hpp:773`）。劳动力 5 档（`economy_stats.hpp:12-19`），雇佣由期望利润梯度决定（`economy_production.cpp:2059+,2142-2170`），关键常数 `economy_production.hpp:51-59`（rgo 0.8、factory 2.0、unqualified 0.075 等）。贸易路线量更新与消费结算在 `economy_trade_routes.cpp:780-930`，merchant cut 0.05/0.001（`economy_constants.hpp:37-38`）。
- **设计洞察**：价格不是直接均衡求解而是"每 tick 小幅向供需比方向调整 + 置信度 + 中位参考价"的近似反馈环，兼顾平滑与稳定；市场/本地市场两层、商品/劳动/服务三种对象共用同一 `price` 模板，代码复用高；预模拟把开局价格/工资算到稳态，避免前几十年失真。
- **可迁移模式**：
  ```
  p_sell = min(demand/supply, 1); p_buy = min(supply/demand, 1); x = p_sell - p_buy
  delta = (1 + (0.5 + x/6)*x) * x
  price = clamp(price * delta * speed_multiplier, 1e-12, 1e12)
  confidence = clamp(confidence*min(r,1/r) + 1/365, 1e-4, 1)
  ```
- **适用边界与代价**：公式与常数高度调参依赖；历史数组（256 天价格、128 GDP）内存/遍历成本随商品×市场数增长；文档 `docs/economy_design.md` 仍是旧设计，代码已换三代。
- **对自研 WorldBox-like 落点**：若做商品/贸易，先做"每定居点一市场 + 简单供需比平滑 + 参考中位价"三件套即可获得稳定价格信号；批量商品用"类型数组 + 统一公式"避免逐个硬编码。

---

### 精华 5：POP 系统的量化字段 + 两阶段缓冲 + 交错月更
- **机制**：POP 字段被压成 `uconsciousness/umilitancy/uliteracy` uint16、`uemployment` uint8、`udemographics` array{pop_demographics_key}{uint8}（`dcon_generated.txt:6207-6290`；`demographics.hpp:15-59` 的 `to_pu8/to_pu16/to_pmc/from_*`）。月更分"并行计算 7 路写 buffer → 并行应用 buffer → 串行处理新增 POP 类"（`system_state.cpp:4957-5118`），数据在 `demographics.hpp:131-215` 的 buffer 结构中。月更按 `(day+offset)%days_in_month` 分散到每天（`system_state.cpp:5274-5413`），`execute_staggered_blocks` 按 30 万 POP 分块（`demographics.cpp:2113-2137`）。各子系统：好战 `:2139-2237`、觉醒 `:2300`、意识形态 `:2413-2526`、类型转换 `:2848`、同化 `:3028`、迁移 `:3577/3701/3811`、应用 `:4003-4127`；LLVM JIT 编译 POP 吸引力函数并与解释器对照（`demographics.cpp:2441-2456`、`system_state.cpp:4352-4442`，仅 `_WIN64`）。
- **设计洞察**：把"求值"和"写回"拆成两阶段，读阶段只读原始字段、写阶段统一写 buffer，消除顺序依赖 → 可并行、可向量化；量化字段让内存带宽下降一个量级（POP 是 30 万级最大表）；交错月更把单日尖峰分摊 30 倍。
- **可迁移模式**：
  ```
  for block in staggered(POP, day):
      for p in block: buf[p].militancy = f(state.world, p)   // 只读 world
  for block: apply(buf)                                      // 只写
  ```
- **适用边界与代价**：两阶段 buffer 多一份临时内存与"buffer 字段表"维护；quantized 数值有精度上限（`from_*` 还原）；alt 并行路径与主路径并存增加等价性风险。
- **对自研 WorldBox-like 落点**：当单个"居民"数量到几十万，直接抄"只读计算→buffer→写回"与"按 id 块分日交错"两条；字段先 float，待 profiling 证明确实是瓶颈再量化。

---

### 精华 6：修正袋（modifier bag）的 X-Macro 元数据表
- **机制**：`modifiers.hpp` 用两个 X-Macro 表列出 61 个省修正（`:41-104`）与 159 个国家修正（`:106-275`），每项元数据含 `op(add/mul)`、`start_value`、显示/颜色类型（`:25-35`），展开为偏移常量与元数据数组（`:277-304`）。`recreate_national_modifiers`（`modifiers.cpp:429-530`）/`recreate_province_modifiers`（`:923-983`）先并行把全部键重置为默认，再遍历所有修正源（科技/发明/宗教/改革/政府/修正对象等）叠加，国家到省的修正串行应用；`repopulate_modifier_effects`（`:984`）在读档/场景载入后重放；每周 `update_modifier_effects`（`:989`）全量重建。
- **设计洞察**：修正彼此独立且叠加，没必要增量维护依赖图；全量重建简单、无脏标记 bug、天然可并行（先重置可并行，写入按省/国并行）；X-Macro 保证"加一项修正"只改表一处，UI/序列化/重建齐动。
- **可迁移模式**：
  ```
  #define MOD_LIST(F) F(tax_modifier, add, 0.0, ...) F(land_speed, mul, 1.0, ...)
  全量重建：
    parallel_for each scope: fill(scope.mods, default_by_op)
    for each active modifier source: apply_to_scope(target)
  ```
- **适用边界与代价**：每周全量遍历所有国家×159 项（2000×159≈32 万）虽便宜但常数固定；`start_value` 语义要求每个修正的默认值在表里显式写出；国家级修正直接作用于省会破坏省的并行写（故串行）。
- **对自研 WorldBox-like 落点**：世界/文明/地块的"加成/减益"用统一键值袋 + 全量重算，比对象树/监听器简单得多；元数据表同时驱动 UI 文案与缩放，不用另写。

---

### 精华 7：硬编码阶段顺序的"存档 + 手写段 + 确定性"三件套
- **机制**：版本常量 `save_file_version=45`、`scenario_file_version=139+45`（`serialization.hpp:193-194`），头结构含校验和、玩家 tag、政体、日期、存档名（`:196-215`）。序列化 = 手写定长段（单位名、玩家国、种子、危机、通胀、大国、待选事件、未来事件、待发消息、玩家缓存、全局 flag、大战开关等，`serialization.cpp:811-930`）+ DataContainer 全部 `tag{save}` 对象/关系；Zstd 压缩（`:114-140`）。属性按名读写以容忍 schema 增删（`docs/save_file_formats.md:6`）；读档后 `fill_unsaved_data()`（`system_state.cpp:4647`）重算派生值。
- **设计洞察**：把"可推导的临时值"与"真状态"分离（unsaved fields），读档只恢复真状态再重算，减少存档面与不一致；校验和按 `mp_checksum_excluded` 排除不影响模拟的展示字段；测试用"fill_unsaved_data 不得改变 save checksum"与"存读后逐 tick 校验和一致"锁死正确性（`determinism_tests.cpp:240-344`）。
- **可迁移模式**：
  ```
  save: header{version, checksum, player, date} + handwritten_fixed + dcon_tables(tag save) + zstd
  load: check version; read header; dcon deserialize; restore_handwritten; fill_unsaved_data()
  ```
- **适用边界与代价**：手写段与字段/结构绑定，改字段要升版本；文档写 zlib 已过时，压缩算法以 `serialization.cpp:114-140` 为准；旧版本迁移能力有限（直接拒绝不匹配版本）。
- **对自研 WorldBox-like 落点**：存档 = 元数据头 + 实体表 + "读档后重算的派生值清单"；在 CI 加"存→读→继续跑 N tick 与不存读分叉对比"的回归，比任何格式设计都值钱。

---

### 精华 8：确定性随机：种子 + 调用方键，而不是全局流
- **机制**：`game_seed` 注释"do *not* alter this value, ever"（`system_state.hpp:890`）；随机调用形如 `rng::get_random(state, key)`，key 通常为日期、对象 id、事件 id 的组合（`events.cpp:559` 的 `(i<<1)^n.index()`、`ai_campaign.cpp:186-188` 的 `id*pt.id.value` 与 `id`）。测试验证同 seed 同 key 可复现且低熵输入仍有区分度（`determinism_tests.cpp:12-28`）；跨平台数学函数自研并在测试中对 libm 做误差界（`:77-91`）。
- **设计洞察**：无状态 PRNG（hash(seed, key)）天然并行安全、与遍历顺序/线程数无关；这是"分块并行 + 联机 lockstep + 可回放"能共存的前提。
- **可迁移模式**：
  ```
  rand(key) = hash(seed ^ key)   // 调用处必须自己组合唯一 key（含 tick/对象 id/子系统盐）
  ```
- **适用边界与代价**：每个调用点必须保证 key 唯一且与并发无关，否则并行下碰撞或顺序依赖；键用错难发现（需双实例确定性测试兜底）。
- **对自研 WorldBox-like 落点**：直接采用 hash(seed, key) 随机，禁用全局 `rand()`/共享 RNG 对象；为每个子系统定义 key 盐值规范，并写入 lint/代码评审清单。

---

### 精华 9：脚本层：16 位字节码触发器 + 标量/向量双态求值 + LLVM JIT 可选加速
- **机制**：Vic2 触发器/效果由解析器编译成 16 位 opcode（`docs/triggers.md` 1255 行、`triggers.cpp:5914-5960` 的 `trigger::evaluate`），`triggers.hpp:1-195` 提供 `to_generic/to_prov` 转换与 `evaluate` 标量/向量重载；效果入口 `effects.cpp:5550`；事件调度 `events.cpp:479-707`（32 块扫描 + 确定性随机键）与固定事件 `:714`。FIF 中间语言 + LLVM ORC LLJIT（`_WIN64`，`src/scripting/fif.hpp:13-22`、`system_state.cpp:4352-4442`）把热点 POP 吸引力函数编译成 `pop_type_*_fns`，`CHECK_LLVM_RESULTS` 时与解释器对拍；Lua 绑定 `lua_alice_api.cpp`，`great_powers.lua` 经 `update_rankings_lua`（`nations.cpp:1046`）接入，每日 tick 钩子 `system_state.cpp:5514-5522`。
- **设计洞察**：脚本是数据驱动的 mod 接口，但执行层尽量编译成紧凑字节码并向量化；JIT 是可选加速而非正确性依赖（始终有解释器参照），可开关、可对照。
- **可迁移模式**：
  ```
  trigger -> opcode stream [op, arg16]; evaluate(ctx) -> bool | mask_vector
  event: candidate nations scanned in blocks; rand key = (block<<1) ^ nation_idx ^ date
  ```
- **适用边界与代价**：Vic2 语法兼容带来大量遗留语义与 1255 行触发文档；JIT 仅 Windows 启用，跨平台行为靠解释器兜底；Lua 只有少量高层入口（大国排名）而非全系统脚本化。
- **对自研 WorldBox-like 落点**：规则脚本先做成小型 AST/flat 指令解释器并保证可向量化/批处理调用；只有在 profiling 证明脚本求值是瓶颈时才考虑 JIT，并保留解释器对拍测试。

---

### 精华 10：邻接图上的模板 A*/Dijkstra + 线程局部缓存
- **机制**：世界空间=省份邻接图；`province_adjacency` 关系表（`dcon_generated.txt:1996-2040`）。寻路模板 `make_path_to_prov<HeuristicModifier>`（`province_templates.hpp:174-322`）：二叉堆 `open_queue` + 启发式 `direct_distance(state, other, end) * HeuristicModifier`（`:294`），支持邻接谓词/目标谓词/运动代价/初始化回调；系数 0.25 精确~1.0 快（`province.cpp:2676-2978` 多处调用）；fast 版用 `vectorizable_buffer<parent>`，不重入堆（`:376-439,584-643`）；Dijkstra 版 `make_path_to_expression`（`:470-574`）。缓存是 `static thread_local` 开表，每次 `memset` 清零（`:197-203`）。距离用球面 `direct_distance`（`province.cpp:2439-2466`）。陆省在前、海省在后以 `first_sea_province` 分界（`docs/accessing_data.md:15-17`、`province_templates.hpp:29-38`）。
- **设计洞察**：图很小（≤17000 顶点、度低），A* + 惰性/快速变体足够；模板参数把"目标省 vs 目标表达式"、"代价函数"、"启发系数"解耦成编译期组合，避免重复写堆逻辑；线程局部缓存避免锁。
- **可迁移模式**：
  ```
  path = make_path_to_prov<Heuristic>(state, start, end,
            is_adjacent_pred, is_end_pred, cost_fn, init_a, init_b,
            weight_expr, Heuristic{0.5f});
  ```
- **适用边界与代价**：`thread_local` 静态缓冲在"递归寻路/重入"与"多线程共享状态"下有限制；`memset` 全表清零在超大地图上为 O(V) 每次；fast 版不保证最优。
- **对自研 WorldBox-like 落点**：如果世界的移动在格点/地块图上，用"邻接数组 + 二叉堆 A* + 模板代价/启发 + thread_local 缓冲"即可；把寻路目标做成谓词以同时支持"到某点"和"到最近满足条件的点"。

---

### 精华 11：按省/按国/按 id 块的梯度并行 + 向量化封装
- **机制**：并行原语层：`execute_parallel_over_province/nation/market/pop/...`（46 处）、`parallel_for` 索引任务、`province::ve_parallel_for_each_land_province`；`ve::fp_vector/int_vector/mask_vector`，`vector_size` 决定每块处理多少，`executions_per_block = 16 / ve::vector_size`，`execute_staggered_blocks`（`demographics.cpp:2113-2137`）。标量/向量双态由 `adaptive_ve.hpp:1-107` 与 `triggers` 的 evaluate 重载统一。`parallel_invoke` 在 `single_game_tick` 中并发多个独立阶段（`system_state.cpp:5135` 起）。
- **设计洞察**：数据布局连续（id=下标）使得"并行=按范围切块"没有任何间接寻址；块大小与 SIMD 宽度挂钩；标量/向量同一模板让代码既能读又能跑快。
- **可迁移模式**：
  ```
  for block in execute_staggered_blocks(container, i):
      ve::fp_vector v = load(row[i]); v = v * c + b; store(...)
  ```
- **适用边界与代价**：并行阶段必须真正无写冲突（作者靠串行段处理"新增 POP 类"等边角，`system_state.cpp:5110-5118`）；向量化带来浮点结合律差异，跨平台一致性需自研数学与测试。
- **对自研 WorldBox-like 落点**：当实体上万，先把数据做 SoA 连续数组，再用"按 id 块并行 + 每块内可选 SIMD"；先用 JS/WASM 或 C# 的 SIMD/SIMD.js 类库验证收益。

---

### 精华 12：事件/AI 的"块并行 + 确定性 tie-break + 两段式执行"
- **机制**：`ai::take_ai_decisions` 按 32 块交错（`ai.cpp:33-100`），每块用 `combinable` 收集，排序后执行；`ai_campaign.cpp:117-200` 在 `parallel_for(0,nation_size)` 内为每国筛选科技，权重 `基础×策略加成 / max(1,cost)^2`，`rval` 做半随机 tie-break；事件 `events.cpp:479-707` 同样按 32 块扫描国家随机事件，再统一触发。AI 结构：策略标签每 100 天（`ai_campaign.cpp:10-49`）、科研（`:117-200`）、影响力优先级每年两次（`ai_influence.cpp:9-156`，同文化×4000、邻国×10、不可达归零，前 2/4/6 名给 priority 3/2/1）、结盟（`ai_alliances.cpp:56-83,182-240`，`ally_overestimate=2`）；战术链 `make_defense/make_attacks`（`ai.cpp:1951,1942`）→ `distribute_guards`（`:1013`）→ `assign_targets`（`:1723`）→ `gather_to_battle`（`:1361`）→ `move_gathered_attackers`（`:1960`）。
- **设计洞察**：AI 和事件都不直接改状态，而是"并行产出有序候选表 → 串行按优先级执行"，从而并行安全且可确定性复现；优先级/权重完全由数据表与常量控制，易调。
- **可迁移模式**：
  ```
  comb = make_combinable<vector<Action>>();
  parallel_for_blocks(nations, [&](auto b){ for n in b: if want(n): comb.local.push(score_action(n)); });
  sort by (score desc, tie-break rng(id)); for a in merged: execute(a);
  ```
- **适用边界与代价**：`combinable` 合并与排序有开销；AI 权重黑箱，文档少（`docs/ai.md` 仅 92 行）；代码里存在疑似恒假条件（`ai_campaign.cpp:91`，见 REPORT §16.5），说明复杂 AI 逻辑缺少测试。
- **对自研 WorldBox-like 落点**：NPC/文明 AI 用"每周期评估 → 候选列表 → 排序/去重 → 执行"流水线，候选带独立随机 tie-break 键；优先做可解释的权重表而不是行为树。

---

### 精华 13：无头仿真工具 + 双实例确定性测试矩阵（作者真正的开发基建）
- **机制**：`src/headless_run.hpp`（118 行）提供 `-headless -years N -dump DIR`（`:2-3`）：循环 `execute_pending_commands`+`single_game_tick`（`:89-90`），每月写 `nations.csv/prices.csv/provinces.csv`（`:30-75`），每年打印 `YEAR <y> secs=... pops=... wars=...`（`:98-107`），并关闭自动存档以免并行跑抢槽（`:85`）。`tests/determinism_tests.cpp`（592 行）：PRNG/浮点/数学单测（`:12-91`）、`compare_game_states` 双实例并行算 `get_mp_state_checksum` 并写 OOS 报告（`:95-119`）、`test_load_save`（`:128-142`）、`fill_unsaved_data` 幂等（`:240-276`）、1826 天存读等价（`:278-344`）、100 年/10 年测试档回放（`:360-405`）。另有 `tests/network_tests.cpp:8-42` 本地 host+client 烟雾、`tests/dcon_tests.cpp:7-74` 容器关系回归、`tests/profiling_tests.cpp:1-31` 已注释的微基准。
- **设计洞察**：把"确定性"从口号变成每个 tick 的硬断言与可自动生成的 OOS 快照；无头跑年+CSV 是调经济平衡的唯一现实方法；测试用例自带"每 10 年一档"数据集可重现历史回归。
- **可迁移模式**：
  ```
  assert(compare_checksum(simA, simB) == 0) every tick
  save->load; run 1826 ticks; assert(checksum(A)==checksum(A_relaoded))
  fill_unsaved_data(); assert(save_checksum unchanged)
  ```
- **适用边界与代价**：双实例测试耗时 36530 天×多组，CI 成本高（需筛选/夜间）；profiling 基准被注释，性能回归无自动门禁。
- **对自研 WorldBox-like 落点**：第一天就写 `--headless --years N --dump`，每月导出文明/价格/人口 CSV，并把"双实例逐 tick checksum"作为重构回归门；这是本仓库对自研项目最有性价比的借鉴。

---

### 精华 14：函数指针表驱动的 UI 场景 + 原子旗标通知渲染线程
- **机制**：`game_scene.hpp` 的 `scene_properties` 聚合全是函数指针/标志：`render_ui`、`render_map`、`rbutton_province`、`on_province_selected`、热键、拖选、`on_game_state_update`、`clean_up`、`borders` 粒度、`enforced_pause`、`is_lobby` 等，8 个场景实例（`:110-320`）。场景切换在 `single_game_tick` 日期翻转处 `switch_scene`（`system_state.cpp:4943-4945`）。渲染线程 `state::render()`（`:745-`）用 `game_state_updated.exchange(false)`、`ui_state.queued_invocations` 延迟 lambda、`province_ownership_changed` 更新边界网格；UI 与模拟共享状态用 `ugly_ui_game_interaction_hack` 互斥（`system_state.hpp:912`）。
- **设计洞察**：不把每个场景做成多态类层次，而是"每场景一个静态填充的结构体"，调用点同一行 `scene->render_ui(...)`，热路径无虚调用、代码即配置；UI 通知采用"消费队列 + 原子旗标"简单可靠。
- **可迁移模式**：
  ```
  struct Scene { Root(*get_root)(); void(*render_ui)(state&); void(*render_map)(state&); bool accept_events; ... };
  switch_scene(new_id);
  ```
- **适用边界与代价**：函数指针表无编译期接口检查（签名改错靠编译器逐一报错）；共享可变状态的互斥锁命名自嘲，说明是妥协。
- **对自研 WorldBox-like 落点**：小团队做多界面（选择器/游戏中/经济视图/结算）用"场景表 + 共享状态"而非复杂框架；UI 通知先走队列/旗标，避免跨线程回调死锁。

---

### 精华 15：地图像素驱动的省份/地形加载与连接区缓存
- **机制**：`map_data_loading.cpp:362-368,475-580,592-647` 用 `stb_image` 读 `alice_provinces.png/provinces.png/provinces.bmp` 等生成 `province_id_map`，地形图映射到地形 modifier，河流单独读取；`province::update_connected_regions`（`province.cpp:101-200`）洪水填充得到 `connected_region_id`/`connected_coast_id`，`is_overseas` 判定=不同洲且不同 connected_region（`province.cpp:702` 附近缓存派生值）；省顺序固定陆省 0..first_sea_province-1、海省之后（`province_templates.hpp:29-38`）。
- **设计洞察**：地图是内容资产（"像素即世界"），引擎只负责解释；连通区/海岸区等拓扑缓存按需惰性重算（`update_cached_values`）；把海陆顺序做成全局不变量，让遍历陆省只需一个范围。
- **可迁移模式**：
  ```
  id_map[pixel] = color_to_province_id(pixel)
  for each land province: if not visited: flood_fill -> connected_region_id
  first_sea_province = #land provinces
  ```
- **适用边界与代价**：省份号编码依赖特定颜色/char 编码图，资产制作有门槛；`update_connected_regions` 为整图级重算，地图修改后需触发标志。
- **对自研 WorldBox-like 落点**：若用像素/瓦片图做地图，仿照"像素→id_map + 连通区洪水填充 + 缓存失效旗标"；把"陆地在数组前段"这种不变量写进文档并让遍历 API 依赖它。

---

### 精华 16：审计与可调试性：OOS 报告、控制台、Lua 钩子、Lint/测试资产
- **机制**：联机失配生成 full OOS 报告并在 `host_settings_s.oos_debug_mode` 下要求客户端上传整份状态（`network_containers.hpp:53-65`）；`network.cpp:1583` OOS dump、`:1690` `full_reset`；控制台支持直接改状态的超级语法（`docs/super_console.md:1-60`）；Lua 日钩子（`system_state.cpp:5514-5522`）、战斗钩子（`military.cpp:8145-8154`）、排名脚本（`nations.cpp:1046`）；`trigger/effect` 文档化 1255 行；测试资产约 30 万行（`tests/` 各文件）。
- **设计洞察**：大规模模拟最贵的不是写功能而是"定位不一致"；作者把"确定性证据链"（checksum→OOS dump→回放测试档）和"热修入口"（控制台/Lua）做进引擎，而非依赖外部调试器。
- **可迁移模式**：每日/每事件后输出 `checksum`（按字段 tag 排除无关项）；不一致时导出完整状态快照；提供脚本钩子与状态注入控制台。
- **适用边界与代价**：控制台/超级语法几乎无权限模型（单机工具导向）；`oos_debug_mode` 明示不安全；文档中较多"未验证/不确定"内容（`docs/rules.md` 约 28 处），说明逆向知识仍需人工校对。
- **对自研 WorldBox-like 落点**：把"快照导出 + 每日 checksum + 控制台注入 + 脚本钩子"当基础设施先做；它们会在后续每个 bug 上回本。
