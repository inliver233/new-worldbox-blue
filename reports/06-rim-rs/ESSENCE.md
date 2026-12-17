# 06-rim-rs 精华提炼卡（ESSENCE）

> 产出依据：对 `repos/06-rim-rs`（commit `b61b88f`）约 26 个核心源文件的全文/分段精读与跨模块核对。每条格式固定：**机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点**。路径短写约定：`sim.rs` 等指 `crates/rimworld_sim/src/`，`defs/` 指 `crates/rimworld_defs/src/`，`app/` 指 `crates/rimworld_app/src/`；`[推断]`/`[归纳]` 为分析判断。

### 精华 1：引擎无关的确定性模拟核心与“命令进、只读出”边界

- **机制**：`rimworld_sim` 只依赖 `rimworld_defs/thiserror/serde/serde_json`，不依赖 Bevy（`crates/rimworld_sim/Cargo.toml:9-14`）；`Sim` 持有全部状态与 `Arc<GameDefs>`（`sim.rs:138-249`）；前端只通过 `Sim::apply(Command)`（`sim.rs:654`）、`Sim::tick`（`sim.rs:729`）、`save/load`（`sim/save.rs:154`、`199`）等白名单接口交互；Bevy 侧用 `Time::<Fixed>::from_hz(60)`（`app/main.rs:116`）在 `FixedUpdate` 调 `tick_sim`（`app/main.rs:235-241`），以 `ticks_per_step ∈ {1,3,6,15}` 实现倍速（`app/main.rs:151-189`）；渲染只读 `Pawn::visual_position()`（`pawn.rs:171-184`）与 `Map` 的 revision 号（`map.rs:358-400`）。
- **为什么有效/设计洞察**：模拟的确定性、可测试性、帧率解耦与多前端复用被 Cargo 依赖图强制保证；命令入口把校验/计划/状态变更收口到单点，UI 无法绕过规则直接改状态。`[归纳]` 这是全仓最值得抄的架构决策。
- **可迁移模式**：`Sim { state... }` + `apply(cmd) -> Result` + `tick()` + `snapshot()/restore()`；前端仅保留 `Res`/`Component` 视图与输入意图资源；倍速通过“一帧固定步内循环 N 次 tick”而非改变 dt。
- **适用边界与代价**：单线程顺序执行，所有系统共享一个大 `Sim`，模块间耦合靠 `impl Sim` 方法；`sim.rs` 达 4,258 行、`Sim` 60+ 字段。若要按子系统并行或热插拔系统，需要拆分状态所有权。
- **对自研 WorldBox-like 的落点**：把“世界模拟核心”做成纯 Rust crate（或纯模块），定义 `Command` 枚举（造地形/放生物/宣战/赐福等“上帝权能”都走命令），渲染/UI/网络与脚本回放都只访问只读视图 + 命令接口。

### 精华 2：哈希错峰 + 相机分频 LOD：把“每 tick 全量遍历”变成“按相位摊开”

- **机制**：每个实体有 `id_number`；周期任务用 `is_hash_interval_tick(tick, id, interval)`/`is_hash_interval_tick_delta(tick,id,interval,delta)` 触发（`hash.rs:8-39`）；`hash_combine_int` 复刻 32 位混合与 `2654435769` 常数。`interval_part`（`sim.rs:1356-1367`）按 `update_rate`（1–15）或 hash 对齐执行 `tick_interval`（`sim.rs:1370-1460`）；`update_rate` 由相机视野与缩放档决定：视野内 `ZoomRange+1`（1–5），视野外 15，动物恒 15（`crates/rimworld_sim/src/camera.rs:30-42`、`72-89`、`sim.rs:593-596`）；前端把相机换算为 `CameraView` 后 `set_update_rate`（`app/view.rs:154-182`）。周期表：需求 150、身体散热 250、技能 200、出血 60、愈合 600、Hediff comp 200、植物长 tick 2000、物品罕见 tick/腐坏 250、房间温度 120、门温 375/34、热源 60/250。
- **为什么有效**：不同实体不会在同一 tick 集中做昂贵逻辑，tick 成本被摊平；远离视野的单位降频 15 倍，画面上看不出差异却省了大量工作；错峰规则本身是确定性的，不随帧率变化。
- **可迁移模式**：给每个实体分配稳定 `hash_id`；所有周期行为 `if (tick + hash(id)) % period == 0` 且带 `delta` 参数；把“相机/关注区域”暴露为 LOD 级别输入（`update_rate`），由前端而非模拟直接控制。
- **适用边界与代价**：周期逻辑要能处理任意 `delta`（累加/补偿）；hash 对齐使单测需要固定 tick 调度与 `id_number`；动物与关键 NPC 的降频可能影响可观察行为，需要按类别设上限。
- **对自研 WorldBox-like 的落点**：世界有成千上万像素实体（树、动物、村庄、文明），必须用“实体哈希相位 + 关注度 LOD”双层分摊；宏观变量（城市人口/粮食）用 100–250 tick 的慢间隔，微观（战斗/移动）用每 tick 或 2–3 tick。

### 精华 3：数据驱动内容层：先通用 XML 继承，再类型化视图与 `DefId<T>` 句柄

- **机制**：`loader.rs:45-80` 递归收集并按路径排序 `*.xml`；`xml.rs:100-171` 解析为自有 `XmlNode` 并丢弃不满足 `MayRequire`/`MayRequireAnyOf` 的节点；`inherit.rs:39-131` 解析继承（子从父完整解析树开始，`Name/ParentName/Abstract` 不继承，`Inherit="False"` 替换，`<li>` 追加，文本替换，同名子元素递归合并）；`database.rs:19-77` 以 `(type, defName)` 建索引并保序；`typed.rs:18-60` 定义 serde 存表下标的 `DefId<T>`；`GameDefs` 含 27 张类型化表（`typed.rs:3362-3391`），`from_database` 做引用校验并产出 warnings（`3396+`）。模拟侧只用 `DefId` 取数据，如地形可走性/移动成本（`map.rs:1278-1341`）、`PawnKindDef` 与 `ThingDef.race`（`sim.rs:493-590`）、工作类型与 giver 顺序（`work.rs:129-173`）。
- **为什么有效**：Def 字段成百上千、版本间增删频繁；保留通用树使加载器不随字段变化，类型化视图只读模拟真正要的字段并容忍缺失；`DefId` 避免字符串比较与哈希，把数据关系变成紧凑索引。
- **可迁移模式**：`XmlNode/JsonNode` 树 → `ResolveInheritance` → `DefTable<RawDef>` → `from_def` 构造 `TypedDef` → `DefId<T>(u32)` 句柄；数值用统一的 `parse_float_range` 等解析器；引用校验产出 warnings 而非 panic。
- **适用边界与代价**：加载顺序决定下标，成为存档/Mod 的隐式契约；存档目前保存下标而非 defName（`sim/save.rs:8-10`）；`typed.rs` 4,141 行手写视图维护成本高；继承语义是 RimWorld 专有规则，换 JSON 需自定等价语义。
- **对自研 WorldBox-like 的落点**：把“元素/群系/物种/建筑/科技/事件/生物群系规则”放进数据文件 + 继承模板；运行时用 `TypeId/内容ID`（稳定字符串或命名空间哈希）而非表下标，才能支持 Mod 与热更。

### 精华 4：可解释、可安全降级的 ThinkTree 解释器

- **机制**：`ThinkTreeDef`/`ThinkNodeSpec` 在 defs 层只保存 `class`、`sub_nodes` 与去除 `subNodes` 的原始参数 XML，并为每个节点生成 `save_key = hash(树名稳定hash, 先序下标)`（`defs/think.rs:15-66`、`82-134`）。defs 层读完后的 `rimworld_sim/src/think.rs:222-575` 按 `class` 求值：`Priority`（顺序取第一个非 None）、`Tagger`（附 tag）、`Subtree`（按 `treeDef`）、`SubtreesByTag`（按 `insertTag` 收集、按 `insertPriority` 降序）、`Conditional*`（`condition()` 返回 `Option<bool>`，`invert` 取反，未知条件记 `unsupported` 并返回 None）、`PrioritySorter`（洗牌后按权重循环尝试）、`ChancePerHour_Constant`（2500 tick 冷却 + 独立种子流 + `mtb_event_occurs`）与若干 `JobGiver_*`；未知节点/未实现类走 `_ => { ctx.unsupported.insert(class); None }`（`570-573`），语义等于“该 giver 没找到工作”；每次求值记录 `trail` 供调试（`222-266`）。
- **为什么有效**：决策逻辑由 XML 定义、代码只实现节点语义，Mod/新版本数据可复用；未知内容不会让 AI 崩溃，只会自然落到后续兄弟；`trail` 让“为什么这个 pawn 在发呆/去吃饭”可解释。
- **可迁移模式**：节点类 = 少数组合子（顺序/标签/子树/按标签注入/条件/权重排序/概率）+ 叶子动作（返回任务或 None）；所有参数从节点 XML 读（如 `maxLevelPercentage`、`ticksBetweenWandersRange`、`wanderRadius`，`think.rs:1180-1197`）；条件求值返回三态 `Some(true)/Some(false)/None(未实现)`。
- **适用边界与代价**：解释器是手写 `match`，新增节点必须改代码；未实现节点静默降级需要开发者主动查看 `unsupported`；`ChancePerHour` 的 `save_key` 只是对原游戏 UniqueSaveKey 的近似（`defs/think.rs:22-25`）；`PrioritySorter` 的权重目前只覆盖 4 类 giver（`think.rs:643-644`）。
- **对自研 WorldBox-like 的落点**：为“文明/村庄/生物”分别写一棵数据化决策树（安全→食物→生产→外交→娱乐），事件系统也可复用 `PrioritySorter + ChancePerHour` 做“世界事件抽取器”。

### 精华 5：时间表权重 × 工作优先级 × giver 顺序的确定性调度公式

- **机制**：`WorkSettings::initialize_with_skills`（`work.rs:57-87`）默认只启用“按相关技能均值降序的前 6 个非 always-active 类型 + 全部 always-active 类型”，值 3；`effective()` 在非手动模式把 humanlike 的已启用类型一律视为 3（`96-103`）。`giver_lists`（`129-173`）用 `score = naturalPriority + (4 - priority) × 100_000` 稳定降序排序，`emergency` giver 仅当类型优先级 ≤ 最紧急的非紧急类型时才进 emergency 列表；`work_priority(assignment, ever_work)` 把时间表映射为权重：Work 9.0、Anything 5.5、Sleep 3.0、Joy/Meditate 2.0（`177-187`）；`think.rs:645-662` 的 `priority()` 对 GetRest/GetFood/GetJoy/Work 给出权重。
- **为什么有效**：把“玩家意图（1–4/关闭）”“职业自然顺序”“当前日程”合成为单一可比较的分数；排序稳定（相等保留数据库序）使结果确定；调度无需中央派工即可让每个 pawn 按统一规则行动。
- **可迁移模式**：`priority_effective = manual ? raw : 3`；`score = natural + (MAX - p) * BIG`；按表展开 giver 列表；把“时段/紧急程度”作为权重输入到同一排序器。
- **适用边界与代价**：`priorityInType` 变化中止搜索的规则（`534-545`）是对原游戏报错行为的复刻；未实现 giver 以 `NoWork` 占位（`345-349`）会让权重与候选集偏离原游戏；每类型仅 6 个默认启用类型是原游戏开局规则，规模大时需玩家批量配置或自动策略。
- **对自研 WorldBox-like 的落点**：给村庄居民/工人用“工作类型优先级表 + 职业自然顺序 + 日程权重”的调度；若单位成千，可为每类工作维护候选桶，按 `score` 做堆合并而非每次全扫。

### 精华 6：`WorkGiver` 扫描器契约 + `GenClosest` 的“距离/优先级/可达/区域剪枝”

- **机制**：`WorkGiver` trait（`work.rs:257-342`）统一了 `should_skip / non_scan_job / potential_things / thing_request / region_request / prioritized / allow_unreachable / has_job_on_thing / job_on_thing / thing_priority / potential_cells / has_job_on_cell / job_on_cell / cell_priority / job_on_target`；`try_issue_job`（`534-656`）按列表执行：每个 giver 先 `pawn_can_use`（`352-364`，检查 `non_colonists_can_do`、`required_capacities`、`should_skip`），再非扫描任务，再扫描物品/格子；`closest_thing_global`（`383-421`）按 `priority` 与距离选最优（`approximately` 严格化平局），`closest_thing_reachable`（`486-526`）将候选登记到其“可触及区域”，从 pawn 所在 region BFS，找到首个有候选的区域就停，超过 `MAX_REGIONS_BEFORE_GLOBAL=30` 才回退全局可达搜索；可达性 `can_reach` 直接调用 A*（`211-233`）。
- **为什么有效**：giver 只描述“什么条件下在什么目标上能做什么”，选择/排序/剪枝由调度器统一负责，新增职业不需改调度；region 优先把大多数工作搜索从全图降为局部；`prioritized` giver（如研究 bench 按 `ResearchSpeedFactor`，`research.rs:54-70`）可自定义优先级。
- **可迁移模式**：`trait Scanner { potential_things/things; thing_request; job_on_thing; priority; reachable_policy }` + 统一 dispatcher + “区域优先、限量回退全局”的两级搜索。
- **适用边界与代价**：`potential_things` 返回 None 时每次全量过滤 `map.items`（`562-569`）；非 region 请求且需可达的 giver 会对每个候选跑 A*，是主要热点；region 列表内假设“同区域可达”、门按普通区域处理（`work.rs:482-485`）。`[推断]` 不适合大规模、高动态地图。
- **对自研 WorldBox-like 的落点**：WorldBox 的“村民找资源/找敌人/找建筑”可复用 trait + dispatcher，但候选集合改为按 chunk 的稀疏列表，距离用空间哈希/流场估计，可达性用缓存的连通分量或流场而非逐候选 A*。

### 精华 7：声明式 `Reservation` + `Destination`：无需中央队列的互斥与站位

- **机制**：`Reservation { claimant, job, target, max_pawns, stack_count }`（`reservation.rs:27-67`），`Target ∈ {Item, Cell, Ceiling, Floor, Pawn}`，`STACK_ALL=-1`；`can_reserve`（`84-124`）按目标聚合他人行（同 pawn 去重、`max_pawns` 必须一致、数量不超堆），`can_reserve_stack` 返回剩余可用量（`136-164`）；`reserve`（`170-203`）幂等追加；`Destination { cell, pawn, job: Option<JobId>, obsolete }`（`251-266`）在 job 结束后仍占位，直到被新目标替代；`start_job` 开始先 `cleanup_job` 释放旧 job 预留（`sim.rs:1562-1570`、`1576-1577`），再按 `JobKind` 建立新预留（`1585-1780`），失败返回 false 等下个间隔；`think_for` 对强制工作查询克隆预留表并移除他人占用（`sim.rs:3476-3483`）。
- **为什么有效**：冲突在查询时以纯函数方式解决，不需要全局锁/调度队列；`Target` 的 Ceiling/Floor 分层让“修屋顶/铺地板”与“站人”不冲突；目标行保留特性避免“刚离开就被别人占位”造成的抖动。
- **可迁移模式**：`can_reserve(claimant, target, need, max_claims) -> bool` + `reserve` + job 结束的对称 `release_claimed_by(pawn, job)`；将“站位”与“目标物”拆成两类表；对强制命令提供“忽略他人占用”的视图。
- **适用边界与代价**：所有表是 `Vec` 线性扫描（`O(rows)`）；`start_job` 的按 JobKind 预约大 `match` 与清理必须成对维护，漏一处就产生抢占/泄漏；未实现层级（层叠预留、敌对抢占、物理交互占用，注释 `reservation.rs:11-15`）。
- **对自研 WorldBox-like 的落点**：千级单位时把预留表按 target 哈希/分块索引并设超时；对“建造/搬运/采集/战斗”统一一套 `Claim` 抽象；玩家“神谕”级命令可绕过预留。

### 精华 8：`Job` = 数据 + 阶段枚举状态机 + `JobEvent` 返回值

- **机制**：`Job { def: Option<DefId<JobDef>>, kind: JobKind, forced: bool, urgency: LocomotionUrgency, start_tick }`；`JobKind` 为覆盖 30+ 种行为的大枚举，每个变体带目标与对应阶段（`job.rs:57-470`）；`tick_job`（`sim.rs:3860-4123`）先依次询问各子系统 `tick_construct/tick_farm/...`，再按 `JobKind` 分派；driver 返回 `JobEvent`（约 50 种，`sim.rs:3743-3801`），`tick()` 的大 `match`（`sim.rs:787-841`）把它翻译成 `Sim` 级动作（到达、完成、失败、路径错误等）；`start_job` 预留失败/路径失败由返回值与 `JobEvent::PatherError` 结束，`end_job` 统一清理并决定“保持姿态 `Wait(1)`”或“立即重新思考”（`sim.rs:1488-1513`）。
- **为什么有效**：每个 driver 的中间状态（到哪一步、工作剩余量、已放置物品）都显式保存在 `JobKind` 或 Pawn 队列中，天然可存档、可重放、可测试；`JobEvent` 让 driver 不直接操作其他 pawn/地图全局规则，由 `Sim` 统一处理副作用。
- **可迁移模式**：`enum TaskKind { Move{..}, Gather{..state}, Build{..state}, Combat{..} }` + `tick_task() -> TaskEvent` + 统一 `handle(event)`；每帧/每 interval 推进状态机；失败路径统一走 `end_job(false)`。
- **适用边界与代价**：`JobKind` 巨枚举 + 分散在 `sim/*.rs` 的 driver 导致新增任务要改多处（枚举、`start_job` 预约、`tick_job` 分派、`JobEvent` 处理、存档兼容）；driver 与 `Sim` 相互依赖紧，单测需构造完整 `Sim`。`[推断]` 任务种类继续增长时应收敛为 trait object/数据驱动脚本或分阶段 Toil 表。
- **对自研 WorldBox-like 的落点**：若任务种类有限（移动/采集/建造/战斗/繁殖/迁徙），可保留“枚举+阶段”；若要做可扩展 Mod 任务，建议改为“任务定义数据 + 通用阶段机 + 命令队列”的混合。

### 精华 9：复刻堆序/邻居序/启发式的确定性 A*

- **机制**：`PathGrid { costs: Grid<u32>, full_buildings: Grid<bool> }`（`path.rs:27-32`）；`MoveCosts::from_move_speed` 用 `60/MoveSpeed`、对角 `×1.41421`、clamp 1..450（`110-125`）；`step_cost = min(base+cell_cost, 450)` 再按 urgency 缩放（`142-158`）；`search`（`332-420+`）使用面积大小 `Vec<Node>`、自写 4 叉最小堆 `Frontier`（`218-266`，严格按原游戏 sift 规则）、固定邻接 `N,S,E,W,NE,SE,SW,NW`、octile 启发式 `((dx+dz)-0.58579004×min(dx,dz))×13×strength`（`349-354`）、Closed 重开余量 `ceil(cardinal×0.8)`（`346-349`）；`find_path_touch` 把终点改为 `chebyshev(target) <= 1 && allowed(c)`（`304-330`）；`Map::build_path_grid` 从地形/建筑/植物/物品/框架（14）与 `fillPercent>0.99` 生成（`map.rs:1278-1341`）。
- **为什么有效**：在相同输入下与原游戏给出**相同路径**（同代价平局的弹出顺序也一致），差分回放才有意义；4 叉堆与固定邻居顺序避免了 std 堆的差异；`fillPercent` 对角阻挡防止“穿墙角”。
- **可迁移模式**：如果不需要逐位对齐，保留 `costs: Grid<u32>`、`can_step` 对角规则、`Path { cells, cost }`、`find_path_touch` 和“重开余量”的思想；需要更高性能时换双向 A*/JPS/流场，但要保持 `PathGrid` 由 `Map` 派生与统一重建入口。
- **适用边界与代价**：每次搜索分配 `area` 个 `Node`（`path.rs:357-368`）；路径被阻挡立即同步重寻路（`sim.rs:4205-4208`）；无分层/流场；`can_reach` 每个候选一次 A*。`[推断]` 地图大、单位多时是首要扩展点。
- **对自研 WorldBox-like 的落点**：WorldBox 单位多、地图大，建议保留“网格代价 + 对角规则 + touch 搜索”的接口，但底层换成流场/分层寻路 + 可复用节点池，并在建筑/地形变更时按 chunk 重建代价。

### 精华 10：Region/Room 图：12×12 分区 + Portal 门 + 多重洪泛

- **机制**：`REGION_SIZE=12`（`region.rs:22`）；每 12×12 块内同 `RegionType` 的 4 连通分量构成 region，生成按地图顺序（z 后 x）BFS、填充顺序南/西/北/东、链接按边界扫描生成（`region.rs:1-16`、`152-377`）；`RegionType ∈ {Normal, Portal, ImpassableFreeAir}`，门为单格 Portal；`assign_rooms`（`181-199`）用同一个 `flood(accept)` 两次：`room_of = flood(Normal | ImpassableFreeAir)`（空气可越过水面/低障碍但不能穿墙，门自成一室），`component_of = flood(passable)`（含门的可通行连通分量）；`traverse(root, entry, processor, max_regions)`（`442-475`）做带上限的 BFS，`connected(a,b)` 判断同 component（`227-231`）；`cells()/random_cell/random_element_by_weight` 提供区域内采样（`478-545`）。
- **为什么有效**：为“房间温度”“工作区域搜索”“随机可达格/逃跑/游荡/安全温度”提供统一的粗粒度索引；水不隔断房间（可做防洪/温度传导的简化）由 `ImpassableFreeAir` 与 `accept` 函数自然表达；每格到 region 是 O(1) 的 `Grid<Option<RegionId>>` 查询。
- **可迁移模式**：`enum Passage { Walk, BlockSight, BlockAir, Door }` 位集合 + `flood(accept_mask)` 生成多层连通分量（房间/空气/光线/水路）；`traverse` 带 `max_regions` 限制，避免大地图全图 BFS。
- **适用边界与代价**：门被当作独立房间导致 `rooms()` 数可能很多；`room_temps` 与 `room_of` 的下标强耦合；重建是整图 `Regions::build`（`sim.rs:3216-3223`）；`ImpassableFreeAir` 的判定依赖 `expected_type`，详细规则在 `region.rs:134-151`。`[推断]` 大世界应按 chunk 局部重建。
- **对自研 WorldBox-like 的落点**：像素/元胞世界可以用“chunk + 位集合洪泛”做区域图；房间/城市边界、洪水可达性、光照/温度分区都可从同一套 `flood` 派生，避免每个系统各写一套扫描。

### 精华 11：房间聚合温度 + `diff_adjusted` + `push_heat`

- **机制**：`Climate { tile_temperature }`；`seasonal_amplitude(latitude)` 用 (0→3, 0.1→4, 1→28) 折线随 `|sin(lat)|` 插值，南半球取负；`season_offset` 以第 11 个十二分之一最冷；`sun_offset = cos(2π(p+0.32))×7°C`；总室外温度 = tile + 季节 + 日变化（`climate.rs:16-78`），每 60 tick 刷新（`climate.rs:9`、`sim.rs:687-702`）。房间每 120 tick（`%120==7`）均衡：`uses_outdoor` 直接取室外；`doorway` 跳过；否则 `thin+open+wall`，`diff_adjusted` 对 >100°C 温差把超出部分乘 5（`sim/temperature.rs:48-56`）；`wall_equalization` 循环采样 `ceil(len×0.2)` 个墙外两格（`333-350`）；`push_heat(cell, energy)` 按房间格数平分，无房间时平分给八邻房间（`106-133`）；`tick_heat_pushers` 按 60/250 间隔推送（`sim/lighting.rs:121-158`）；门每 375/34 tick 以速率 1.0 混合两侧空气（`sim/temperature.rs:20-23`、`352+`）。
- **为什么有效**：房间级（而非逐格）热扩散计算量小，却能产生“关门保温/开门漏热/无顶房间随室外/薄顶缓慢传热”的合理涌现；`diff_adjusted` 防止极端天气一步把房间温度拉到不合理值。
- **可迁移模式**：`Room { temps, cells, uses_outdoor, roof_fractions, equalize_cells }` + 固定周期均衡 + 热源事件 `add_heat(energy/cells)`；对“露天/半露天”用面积比例混入室外温度。
- **适用边界与代价**：`remap_room_temps` 在房间形状变化时按旧格平均近似（`sim/temperature.rs:180-212`，注释称游戏通过复用 district/room 承接）；不可通行建筑内格取室外温度（`sim.rs:72-76` 注释）；天气（雨/雪）与日随机温度未建模（`climate.rs:70-72`、`sim/steady.rs:32-34`）。
- **对自研 WorldBox-like 的落点**：WorldBox 若有火灾/熔岩/冰霜，可保留“房间/区域级粗热”作为背景，再用“活跃格事件”叠加局部高温；`diff_adjusted` 式的温差压缩可避免数值爆炸。

### 精华 12：灯光的 Dijkstra 泛洪 + 版本缓存；电网每 tick 能量结算与随机开合

- **机制**：`light::flood`（`light.rs:52-137`）对每个亮灯 glower 在半径内用 `BinaryHeap<Reverse<(dist,x,z)>>` 做 8 邻 Dijkstra（直走 100、斜走 141，单位 0.01 格），墙/挡光建筑阻断，禁止从两相邻阻挡间斜穿；亮度 `f = Lerp(1-d/r, 1/d², 0.4)`；颜色按通道累加后 `project`（>255 同比例缩放）并取最亮通道为 `ground_glow`；`refresh_light` 仅在 `structure_revision` 变化或灯油耗尽时重算（`sim/lighting.rs:88-115`）；`tick_fuel` 每 tick 按 `consumption_rate/60000` 耗油，耗尽置 `light_key=None`（`19-46`）。电网：连接距离 6、最小储能开机 5.0 W·day、每 tick 结算 `gain`（开着的 trader）与 `stored`；够用时每 `max(200/n,30)` tick 以约 5% 随机关机/开机，不足时每 20 tick 关约 5%（`sim/power.rs:577-636`）；电池充放电见 `change_stored_energy`（`638-734`），既有 `shuffle` 均摊也有效率损耗；加热/制冷器在 250 tick 罕见 tick 运行（`tick_temp_control`，`759+`）。
- **为什么有效**：灯光不是每格 BFS 每帧算，而是事件驱动 + 版本键；电网的开/关机带随机性，避免大量设备同时启停造成振荡，且只用“网络级汇总”而非逐线潮流。
- **可迁移模式**：`LampGrid` 用多源 Dijkstra（阻挡/衰减函数可配置）；缓存键 = 影响源的 `revision`；电网 `PowerNet { traders, batteries }` + `energy_per_tick` + 电池效率；随机启停比例做平滑。
- **适用边界与代价**：Dijkstra 每次为每盏灯独立算（灯多时 O(灯数×半径²)）；电网只有一种“网络”层级，无线路电阻/优先级；储能单位是 W·day，换算常数 `1.6666667e-5` 固定。`[推断]` 若要做“电磁/元素反应”，需重图层与拓扑排序支持。
- **对自研 WorldBox-like 的落点**：光照/热/电/魔法场都可用“源 + 衰减 + 阻挡 + 版本缓存”的统一场（field）框架；变化不频繁时重算，频繁时改为局部增量。

### 精华 13：多部件健康 + 能力聚合 + `state_key` 脏检查 + 护甲/过杀保护

- **机制**：`Hediff{def, part, severity, age_ticks, comps}`（`health.rs:30-55`）挂在 `BodyDef` 部件树；`part_health` = `max_health - Σ injury.severity`（不低于 0，不可摧毁部件 ≥1，`193-211`），`part_efficiency` 对“外层且有父”部位做 `inverse_lerp(0.1,1.0,frac)`（`213-229`），`limb_efficiency` 逐肢体核心乘 segment 效率、对 digit 按权重混合（`281-333`）；`worker_level` 计算 Consciousness/Moving/Manipulation/Sight/Hearing/Eating/Breathing/BloodFiltration 等（`492-569`），`capacity()` 叠加 hediff stage 的 `capMods`（offset、postFactor、setMax）并四舍五入到 0.01（`571-593`）；`should_be_down` = 疼痛≥阈值 或 不能醒（Consciousness<0.3）或 不能移动（`611-618`）；`should_be_dead` = 致死 severity、lethal_flesh 能力丧失、核心部位效率≤0.0001、或总伤 ≥ 150×health_scale（`620-646`）。`state_key`（`924-952`）只在 hediff 的 定义/部位/阶段/伤害 severity/致死标记 变化时触发 `check_health_state`（`sim.rs:1164-1213`）。伤害流程（`apply_damage`，`health.rs:773-922`）含部位加权选择、护甲层逆序判定（`apply_armor`，`1161-1180`）、过杀保护（外层部位不被轻易摧毁）、`harm_all_layers_until_outside` 父部位传导；温度伤用 `OVERAGE_CURVE` 与 `6.45e-5` 系数（`1008-1085`）；包扎按 `tend_priority` 用 `netsort` 选伤（`1086-1130`）。
- **为什么有效**：同一套部件/能力模型自然产生断肢、失明、疼痛休克、失温、出血死等涌现；`state_key` 把昂贵的 downed/dead 重算降为“变化时才做”；过杀保护避免随机一击必杀。
- **可迁移模式**：`BodyPartTree + Hediff(part, severity) + CapacityDef{min, lethal} + capMods`；`state_key` 做脏检查；伤害 = 选部位 → 护甲 → 过杀 → 加 hediff → 可能摧毁部位 → 父传导 → 重算状态。
- **适用边界与代价**：大量 `COMPATIBILITY TODO`（护甲耐久/品质、多部位传播、永久伤、感染/疤痕、prosthetics、社会斗殴等未建模，`health.rs:95-135`、`211-213`、`768-772`、`1005-1007`、`1083-1085`、`1186-1188`）；`Vector` 部件遍历与 hediff 扫描在单位多时开销上升；所有系数都是 RimWorld 数据驱动，迁移需定义自己的 Def。
- **对自研 WorldBox-like 的落点**：若单位数量极大，可以只对英雄/关键单位启用部件健康，普通单位保留简化 HP；对“神谕/疾病/环境”事件可复用 `Hediff` 式状态修饰器与 `capMods` 影响城市产能。

### 精华 14：心情/想法/精神崩溃：分组均值 × 堆叠幂、`seek` 追随、阈值计数 + MTB + `Reservoir`

- **机制**：`MoodState { level, memories: Vec<Memory>, situational(skip), instant_cache(skip)... }`（`mood.rs:121-156`）；`Memory { def, stage, age, mood_power_factor, mood_offset, permanent, duration_override }`（`34-60`）；`total_mood_offset`（`319-349`）按 `groups()` 把想法分组、组内求均值后乘 `stacked_effect_multiplier` 的累次幂；`instant_level` 每次 tick 缓存一次，`= clamp(base + offset/100 + colonistOffset, 0, 1)`（`351-373`）；`seek()` 每 150 tick 向即时值靠近 `rise×0.06`/`fall×0.06`（`380-395`）；`gain_memory`（`397-466`）按 `stackLimit/stackLimitForSameOtherPawn` 合并最老或追加，处理 `nextThought/replaceThoughts`；`memory_interval` 每 150 tick 老化并删除过期项（`469-493`）。`MentalBreaker`（`554-653`）：阈值 `(t/7, t×0.5714286, t)`，低于阈值每 150 tick 累加 150，`>=2000` 才想要对应强度崩溃，`cooldown=15000`，`test_mood_break` 用 MTB 0.5/0.8/4 天掷一次，`select_break` 用 `Reservoir` 按 `commonality` 抽取（若目标强度无可用则降级）；`MentalState::tick_should_recover`（`678-704`）每 30 tick 判定恢复。`sim/mood.rs:280-400` 把这些挂到 150 需求间隔 / 30 hash 间隔上。
- **为什么有效**：心情不是单一数值，而是可解释的“想法加减项”；分组均值+堆叠倍率避免同类想法无限叠加；延迟阈值+MTB 避免一低于阈值立刻崩溃；`Reservoir` 让抽取顺序与权重可复现。
- **可迁移模式**：`Thought { def, stage, age, duration, stackLimit }` + `group -> mean × ΣstackedPower`；`seek` 一阶滞后；阈值计数器 + MTB 触发 + 权重抽取。
- **适用边界与代价**：`sim/mood.rs:311-313` 注释自述未实现观察附近尸体/pawn 的想法、只有 reschedule 抽签；生命阶段不参与崩溃（`sim/mood.rs:369-370`）；情景想法缓存、气泡等不建模（`mood.rs:412-415`）；`total_mood_offset` 每次全量重算分组（单位少可行）。
- **对自研 WorldBox-like 的落点**：把“城市/文明士气/信仰”做成同类模型：事件产生记忆（带时限），情境想法周期性计算，落到 `level` 用一阶逼近，跨阈值+持续时间触发“暴动/迁徙/改革”，具体事件用权重表抽取；这套结构可直接从 `mood.rs` 移植（去 RimWorld 字段）。

### 精华 15：最小可用确定性存档：只存权威状态 + 派生重建 + Def 指纹 + `forget_unsaved_state`

- **机制**：`SaveGame`（`sim/save.rs:40-90`）保存 `version, defs_fingerprint, tick, map, pawns, next_pawn_id, rng, reservations, destinations, next_job_id, ingest_order, use_work_priorities, enroute, wander, default_update_rate, latitude, outdoor_temperature, wild, start_day_of_year, climate, longitude, next_temperature_refresh, room_signatures, queued_roof_rooms, roof_collapse, steady_cycle, steady_seed, room_temps, corpses, power, research, projectiles, bills`；`SAVE_VERSION=1`（`28`）；`load`（`199-253`）校验版本与指纹后重建 `path_grid/regions/job_defs` 再覆盖状态并 `update_resource_counts`；`save()`（`154-195`）序列化 `serde_json::to_string`；`forget_unsaved_state`（`133-152`）在保存前重置不保存的缓存（账单 `next_search_tick`、心情 memories、joy `last_gain_tick`），保证“继续运行 == 读档继续”；`fingerprint`（`92-124`）是 16 张 Def 表 defName 的 FNV-1a。
- **为什么有效**：不保存可从权威状态重建的网格/索引，文件小、加载快且不会出现“派生状态与权威状态不一致”；随机流状态随档保存使后续随机序列可复现；指纹防止“同存档配错 Def”悄悄产生错误模拟。
- **可迁移模式**：`Snapshot { version, content_hash, time, entities, world }` + `restore()` 重建派生；`forget_volatile_caches()`；版本迁移链 `migrate_v1_to_v2`。
- **适用边界与代价**：`DefId` 存表下标，换 Def 数据就失效（`sim/save.rs:8-10`）；无迁移代码；`SaveGame` 字段增加靠 `#[serde(default)]` 而不是正式迁移；JSON 体积与加载性能未知（无基准）。`room_temps`、`mood` 缓存等仍有少量读档近似。
- **对自研 WorldBox-like 的落点**：采用“二进制/JSON 快照 + 内容哈希 + 版本迁移函数 + 读档重建派生 + 保存前清易失缓存”；ID 用稳定内容名（如 `namespace:defName`），以便 Mod 与版本升级。

### 精华 16：计数器式 RNG、抽签次数语义与 .NET 排序复刻

- **机制**：`Rand { seed: u32, iterations: u32, stack: Vec<(u32,u32)> }`，`int()` = `murmur_hash(seed, iterations)` 后 `iterations+=1`（`rand.rs:11-25`、`30-91`）；`value()` 用 `(int as f64 + 2^31)/(2^32-1)`（`94-98`）；`range` 在 `max<=min` 时不抽签、宽度 1 仍抽一次；`chance` 对 p<=0 / >=1 不抽签；`shuffle` 降序 Fisher-Yates（`n-1` 次）；`mtb_event_occurs` 在极小概率时按 8 倍缩放并加 `gate` 抽签（`158-186`）；`push_state_seeded(hash(...))` 做独立子流；`Reservoir` 按权重懒选（`197-232`）。测试固定 6 组种子与位级输出（`233-262`）。`netsort.rs:1-27` 完整复刻 .NET 内省排序（≤16 插入、三数取中快排、深度耗尽堆排），用于让平局顺序与游戏一致；`hash.rs` 复刻 `Gen.HashCombineInt`。
- **为什么有效**：计数器式哈希可以任意跳转/保存状态；确保“每次抽签的数量与顺序”与原游戏一致，才能让包含随机性的规则逐步对齐；`push_state_seeded` 让一次性随机事件不干扰主流。
- **可迁移模式**：`Rand { seed, counter }` + 子流栈；把“不抽签的提前返回”写成显式规则；把需要复现的平局排序封装为 `stable_tie_sort()`；`Reservoir` 用于权重抽取。
- **适用边界与代价**：过度追求“抽签次数对齐”会产生像 `sim/combat.rs:177-180` 那样没有直接作用的抽签和难以理解的代码；`rand.rs` 输出分布是游戏特定的（不是通用 PRNG 统计性质）；`netsort` 只服务对拍，大规模排序性能非最优。
- **对自研 WorldBox-like 的落点**：若要联机/回放/可复现，选计数器式或显式子流 RNG，并规定“随机只在模拟层、按明确顺序调用”；`Reservoir` 与 `mtb_event_occurs` 可直接用于“每小时/每天按 MTB 触发事件”。若不需要与某个实现逐位一致，**不要**加入无玩法意义的抽签。

### 精华 17：录制—回放—差分对拍 + 脚本化 UI 回放作为测试基础设施

- **机制**：`differential.rs:1-60` 读取录制原游戏 trace（`tick,x,z,next_x,next_z,cost_left,cost_total,job,move_speed`），缺失时 skip；`ranged.rs:742-880`、`mood.rs:731-1050`、`rand.rs` 用固定种子做位级断言；`docs/status.md:9-17` 定义 `STATIC VERIFIED` / `DIFFERENTIAL VERIFIED` 标签与 `COMPATIBILITY TODO` 约定；`app/script.rs:1-60` 定义 `--play` 脚本（key/hover/click/drag/uiclick/tick/shot/quit 等），`ScriptPlugin` 在 `PreUpdate` 注入输入（`app/script.rs:242-250`）；`app/autotest.rs:38-48` 注入合成点击、等待 tick、截图后退出。
- **为什么有效**：把“行为兼容”从主观声明变成可执行的逐 tick 对拍；录制物不入库（`tests/differential.rs:1-11`），避免版权问题又保留本地研究流程；脚本化 UI 回放能测到“点击→设计器→命令→渲染”的整条链路。
- **可迁移模式**：**黄金回放（golden replay）**：录输入事件/随机种子/关键状态摘要，CI 中无头回放比对；固定随机种子的位级单测；带 `--play` 的终止式 UI 测试与截图对比。
- **适用边界与代价**：录制件与 `docs/research.md` 不在仓库，公开 CI 实际跳过差分测试；`DIFFERENTIAL VERIFIED` 仅 6 处，大量规则仍是静态/近似；脚本依赖固定 UI 元素名与帧数，脆弱。
- **对自研 WorldBox-like 的落点**：从第一天建立“固定 seed + 命令日志 + 周期性世界哈希”的回放测试；对确定性敏感的模块（寻路、抽取、排序、存档）写位级/半字节级固定用例；UI 用脚本化驱动做端到端冒烟。

### 精华 18：设备无关输入意图 + 自绘 UI 的 SystemSet 管线

- **机制**：`CameraIntent { pan_screen, zoom, zoom_anchor }` 与 `PointerClicks { primary, secondary, primary_drag, primary_drag_end, primary_held }` 是输入意图资源（`app/camera.rs:38-62`）；`CameraInputSet`（`app/camera.rs:83-100`）把 `mouse_input/keyboard_input/apply_camera_intent` 链起来；UI 自绘：`UiSet::{Begin, Widgets, End}`（`app/ui/mod.rs:633-638`）按 `.chain()` 顺序运行 11 个 widget 系统（`686-702`），`Painter`/`UiFrame` 收批绘制（`242-260`、`98-150`）；之后 `DesignatorSet`（`app/ui/designator.rs:722-733`）、`SelectSet`（`app/ui/select.rs:497-513`）、`InteractSet`（`app/interact.rs:33-62`）依次运行；`AutoTest`/`Script` 在输入与 UI 之间注入（`autotest.rs:38-48`、`script.rs:242-250`）。
- **为什么有效**：输入设备（鼠标/键盘/触屏/脚本）只产生统一意图，相机/UI/工具代码不关心来源；UI 命中测试在最上层优先，地图点击只在没有 UI 消费时到达设计器/选择器；自绘 UI 让界面与模拟都脱离 Bevy UI 节点树，便于按层批绘制与截图测试。
- **可迁移模式**：`InputIntent { pan, zoom, clicks, keys, cursor }` + 单消费者；`SystemSet` 表达“输入→UI→工具→选择→调试”的帧内优先级；`UiSet::{Begin,Widgets,End}` 把即时 UI 拆成清帧/收集/提交。
- **适用边界与代价**：自绘 UI（`app/ui/mod.rs` 1,031 行 + 各页）需要自己实现命中、裁剪、字体度量与可访问性；`load_font` 硬编码系统字体路径（`app/ui/mod.rs:716-727`）；无触屏/手柄实现；`UiSet::Widgets` 的 `.chain()` 让 UI 系统不能并行。`[推断]` 原型阶段收益大，产品化需改为保留模式 UI 或至少统一布局/输入框架。
- **对自研 WorldBox-like 的落点**：先定义与引擎无关的 `InputIntent`/`UiCommand`，让触屏、手柄、脚本回放共享；若用 Godot/Bevy 可在其 UI 之上做薄封装，不必自绘全部控件。

### 精华 19：资产边界、provenance 与工程闸门

- **机制**：README 声明不包含任何 RimWorld 文件，运行时从用户安装读取（`README.md:12-20`）；`docs/provenance.md:13-31` 定义可提交/禁止内容，白名单式 `.gitignore:1-30` 默认忽略一切；`tools/git-hooks/pre-commit`、`pre-push` 调用 `tools/asset-guard/guard.sh` 做路径/扩展名/大小/签名与可选的字节比对；`Cargo.toml:28-32` 禁用 `unsafe`；`docs/status.md:9-17` 用统一标签标注验证等级与近似项；代码中 308 处 `COMPATIBILITY TODO: currently approximate` 是“已知缺口”的单一事实来源。
- **为什么有效**：研究型/兼容型项目最大法律与维护风险来自“把参考游戏的资产或反编译产物带进仓库”；把闸门写成脚本（而非口头约定）能真正阻止误提交；统一的近似标记便于审计“哪些行为不可信”。
- **可迁移模式**：白名单 `.gitignore` + pre-commit 守卫 + 来源清单（provenance）；“内容只读自外部安装、运行时解码、不落盘”；`STATIC/DIFFERENTIAL VERIFIED` 与 `TODO: approximate` 标签体系。
- **适用边界与代价**：`guard.sh` 依赖用户本地安装与 Git hooks 是否启用（`git config core.hooksPath tools/git-hooks`）；注释标签靠人维护；`docs/research.md` 未发布导致部分结论无法复核。`[推断]` 需要额外维护脚本与文档，但对商业/开源合规是低成本高回报。
- **对自研 WorldBox-like 的落点**：若你读取任何第三方/版权素材（字体、音效、地图、Mod 数据），用同样的“运行时读取用户资产 + 白名单仓库 + 提交闸门 + provenance 文档”策略；自己的数据/规则则放进自有许可的数据包，避免许可证污染。
