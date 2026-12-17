# 16-veloren 精华提炼卡（ESSENCE）

> 每条结构：`### 精华 N：<名称>` → 机制（带真实锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。锚点相对 `repos/16-veloren/`。共 20 条，按"最值得抄 → 值得抄 → 值得警惕/借鉴"排列。

### 精华 1：双时间尺度——静态世界底盘 + 离屏全图规则层（`rtsim`）

- **机制**：`world` crate 只在启动时（或从缓存地图）生成一次全世界的地形/气候/河流/文明/站点/道路/经济初值，生成后运行期只读——`World::tick(&self, _dt: Duration)` 是空的 `// TODO`（`world/src/lib.rs:169-171`）。所有离屏动态由独立 crate `rtsim` 承担：`RtState { resources, rules, event_handlers }`（`rtsim/src/lib.rs:162-166`）持有 `Data` 并注册 8 条默认 `Rule`（`Migrate/Architect/ReplenishResources/ReportEvents/SyncNpcs/SimulateNpcs/NpcAi/CleanUp`，`rtsim/src/lib.rs:199-209`）；`rtsim` 明确声称管整个世界（含未加载区块），并在文档中划定边界——不管道具/战斗/精细移动/物理/小尺度生成（`rtsim/src/lib.rs:1-25`）。
- **设计洞察**：把"世界是什么"（昂贵、可缓存、几乎不变）与"世界在怎么变"（廉价、高频、需要持久化）拆成两个 crate、两套数据模型、两份存档。底盘用 `DenseSlotMap`/`Vec` 的 AoS 便于重算，动态层只用简单 ID→flat struct 表，便于持久化和迁移。
- **可迁移模式**：`World{static MapGrid, CivGraph, SiteIndex}` 只读；`SimState{ tables: SlotMap<Id, Row>, nature_modifier: Grid<f32> }` 仅存"变化量"（见精华 8）。启动时 `load_or_generate`：无存档则 `generate`，有存档则 `load → migrate → bind to world`。
- **边界与代价**：底盘不能因玩法而在线变形；若玩法需要"神级重塑地形"，必须另设可写的 overlay，而不能直接改底盘（`world` 的 `IndexRef` 是只读）。`rtsim` 的事件 `emit` 同步执行所有 handler（`:298-312`，TODO 承认应排队），重入需谨慎。
- **自研落点**：WorldBox-like 的地图/国家/生物群系静态底盘一次生成；把"历史/人口/资源消耗/迁徙"放进独立 `sim` 模块，每 tick 只 tick 它，而不是 tick 整张地图。

### 精华 2：Loaded / Simulated 双态——按区块加载"提升实体、卸载溶解"

- **机制**：`SimulationMode { Simulated, Loaded }` 定义在 `rtsim/src/data/actor.rs:42-49`。`ChunkStates: Grid<Option<LoadedChunkState{max_res}>>` 由 `hook_load_chunk/hook_unload_chunk` 维护（`server/src/rtsim/mod.rs:190-237,374-379`）。每个 rtsim tick：
  1. 遍历全部 actor，若 `Simulated` 且所在 chunk 已加载且不是乘客，就把 `mode` 改为 `Loaded` 并 emit `CreateNpcEvent`（船则 `CreateShipEvent`，`server/src/rtsim/tick.rs:552-592,653-670`）；坐骑先提升，再把掌舵者作为 rider 一起生成（`:594-651`）。
  2. 把 ECS 的 `Pos/Body` 回写 `Actor`，把 `npc.controller.activity/actions` 复制进 `agent.rtsim_controller`，把 `agent.rtsim_outbox` 追加到 `npc.inbox`（`:673-714`）。
  3. 区块卸载时服务器 tick 删除视野外 ECS 实体（`server/src/lib.rs:979-1042`），删除前调 `hook_rtsim_entity_unload` 把 `mode` 改回 `Simulated`（`server/src/rtsim/mod.rs:246-255`）；下一轮 rtsim 对 `Simulated` 且非玩家的残留实体 emit `DeleteEvent` 兜底（`server/src/rtsim/tick.rs:716-721`）。
- **设计洞察**：世界只有一份"NPC 事实表"（`Actor`），ECS 实体只是它被观察时的"投影/化身"。加载不复制状态，而是从 `Actor` 现场生成 `EntityInfo`（`get_actor_entity_info`，`server/src/rtsim/tick.rs:361-443`），卸载只回写 `wpos/body/presence` 等少量字段。玩家是 `ActorKind::Character`，永不溶解（`:718`）。
- **可迁移模式**：`Actor { mode: Simulated|Loaded, pos, … }` + `ChunkSet`；加载：`for a in actors where a.mode==Simulated && chunk_loaded(a): spawn_entity(a)`；卸载：`delete_entity(e); a.mode=Simulated`。实体尽量由 seed + 配置可重建（veloren 用 `actor.seed` 决定外貌/名字）。
- **边界与代价**：实体↔表字段映射必须手写（`get_actor_entity_info` 中职业→`humanoid_config` 的映射表），新增组件要双向同步；`CreateShipEvent` 与 `DeleteEvent` 同 tick 发出靠事件系统延迟消费；TODO 指出 `presence` 的健康比例写死 1.0（`server/src/rtsim/tick.rs:690-693`）。
- **自研落点**：这是"玩家不在场时世界仍演化"的核心机关：AI/经济在离线表里跑，镜头附近才实例化实体；务必保证玩家的单位/城市不被"溶解"或至少以 Character/持久标志区分。

### 精华 3：错峰分频 + 累积 dt 的离屏 NPC 调度

- **机制**：`SIMULATED_TICK_SKIP = 10`（`rtsim/src/rule/npc_ai/mod.rs:93-97`）。`NpcAi::start` 每次 `OnTick` 把 `dt` 推进 `VecDeque` 并保留最近 10 个，求和为 `simulated_dt`（`:109-118,147-149`）；筛选 `mode == Loaded || (actor.seed as u64 + tick).is_multiple_of(10)` 的 NPC（`:126-129`）；用 `mem::take` 把 `controller/inbox/sentiments/known_reports/brain` 取出，`par_iter_mut()` 在 Rayon 并行 `tick` 行为树，再写回（`:122-190`）；`Loaded` 用 `dt`，`Simulated` 用 `simulated_dt`（`:177-181`）。概率判定用 `discrete_chance(dt,p)`（`rtsim/src/ai/mod.rs:89-96`）保证 dt 无关。
- **设计洞察**：`seed + tick` 错峰把"每 10 帧一次"摊成"每帧 1/10 的 NPC"；`simulated_dt` 保持时间一致性；`par_iter_mut` 把剩下的计算铺满核。类似模式遍布：`Architect` 32 tick（`rtsim/src/rule/architect.rs:27`）、`CleanUp` 30/100 tick（`rtsim/src/rule/cleanup.rs:5-9`）、`ReplenishResources` 每帧 8192 chunk 轮转（`rtsim/src/rule/replenish_resources.rs:9-15,25-40`）、区块卸载 16 tick 扫 1/16（`server/src/sys/terrain.rs:329-352`）、实体同步距离分频（`server/src/sys/entity_sync.rs:276-296`）。
- **可迁移模式**：`if (seed + tick) % N != 0 { return; }`；`dt_eff = sum(recent N dt)`；`chance = 1 - (1-p_sec).powf(dt_eff)`。
- **边界与代价**：所有逻辑必须对"每 N 帧 + 大 dt"正确（代码注释强调"AI 代码应大致与 dt 无关"，`rtsim/src/rule/npc_ai/mod.rs:93-96`）；同一 `tick` 上的 `seed` 分布不均会造成单帧尖峰；`dt` 在 `Simulated` 下是近似值，精度受限。
- **自研落点**：直接把"错峰哈希 + 环形 dt 缓冲 + 概率离散化"作为 NPC 层的三个标准工具；不要为每个 NPC 建定时器。

### 精华 4：事件驱动规则注册 + 窄钩子接口

- **机制**：rtsim 不做 `update()` 大函数，而是：`trait Rule { fn start(&mut RtState) -> Result<Self, RuleError> }`（`rtsim/src/rule/mod.rs:28-30`）；规则在 `start` 里调用 `rtstate.bind::<Self, E>(closure)` 把 handler 按事件类型存进 `SendSyncAnyMap`（`rtsim/src/lib.rs:165,169-176,236-254`）；`RtState::emit` 同步调用该事件全部 handler（`:298-312`）。服务器通过 `RtSim` 的 9 个 `hook_*` 方法把外部事件（`OnDeath/OnHealthChange/OnHelped/OnTheft/OnMountVolume/OnBlockChange/OnSetup`）注入（`server/src/rtsim/mod.rs:151-308`；`server/src/events/entity_manipulation.rs:283,384,1369`）。规则可被外部 crate 扩展，服务器自己就加了 `DepleteResources` 规则（`server/src/rtsim/rule/mod.rs:6-9`）。
- **设计洞察**：每条规则独立、可禁用、代码短（`DepleteResources` 53 行、`ReplenishResources` 45 行、`ReportEvents` 74 行），世界演化由多条小规则叠加；事件类型是规则的解耦点。
- **可迁移模式**：`struct Bus<E>{ handlers: Vec<Box<dyn Fn(&Ctx,&E)>> }`；每个规则 `fn register(&mut self, bus)`；引擎 tick 只发 `OnTick`，其他由玩家/系统事件触发。
- **边界与代价**：`emit` 立即执行（`rtsim/src/lib.rs:305-306` TODO），在 handler 内再 emit 需防重入/借用冲突；没有事件持久化/丢弃统计；handler 顺序=注册顺序。
- **自研落点**：把"上帝权力、灾难、政策"等写成规则绑到事件上；每局可配置启用哪些规则，规则彼此不依赖具体实现。

### 精华 5：`Action` 组合子 + 优先级抢占的半协程 NPC AI

- **机制**：`trait Action<S=(), R=()> { fn tick(&mut self, ctx, state: &mut S) -> ControlFlow<R>; fn reset; fn on_cancel; }`（`rtsim/src/ai/mod.rs:150-165`）。组合子：`then/and_then/repeat/stop_if/when_cancelled/interrupt_with/map/boxed/with_state/map_state/debug/with_priority`（`:176-424`），自由函数 `just/finish/now/until/seq/choose`（`:468-772,1051`）。`choose(|ctx, state, consider| { consider.casual(...)/important(...)/urgent(...) })` 返回 `Tree`：每 tick 重新决策，只有优先级不低于当前动作（`max(base_priority, override_priority)`）才替换并 `on_cancel` 旧动作（`:661-739`）；`with_priority` 让子动作提升父层 override（`:780-791`）。优先级常量 `URGENT=100, IMPORTANT=50, CASUAL=0`（`:656-658`）。
- **设计洞察**：把"长期行为"表示成可组合对象，把"状态"放在 `state` 参数里而不是散落在 struct；`then` 像顺序 await，`repeat` 像 while，`stop_if` 像条件中断；`choose` 每 tick 重评但通过优先级"倾向承诺"，避免每帧抖动。`humanoid()` 就是 `choose(...).interrupt_with(react_to_events)`（`rtsim/src/rule/npc_ai/mod.rs:1500-1569`）。
- **可迁移模式（伪代码）**：
  ```
  fn villager(site) -> Action {
      choose(move |ctx, state, c| {
          if night(ctx) { c.important(go_home_then_socialize()) }
          if raining(ctx) { c.important(shelter()) }
          match profession(ctx) { Farmer => c.casual(farm()), Guard => c.casual(patrol()), _ => {} }
          c.casual(socialize_at_plaza())     // 兜底动作
      })
  }
  ```
- **边界与代价**：每个动作要正确实现 `reset`/`on_cancel`（否则中断时状态泄漏，对话需 `when_cancelled` 发 `dialogue_end`，`rtsim/src/rule/npc_ai/util.rs:25-56`）；`Box<dyn Action>` 有堆分配；每 tick 重决策成本与嵌套深度成正比；类型错误时需 `Either`/`boxed` 抹平。
- **自研落点**：WorldBox-like 的村民/军队/生物行为非常适合这套组合子；不需要引入外部行为树库，几十行 trait + 6 个组合子即可。

### 精华 6：两级导航——站内 tile A* + 站间 `Track` 图 A* + 直线兜底

- **机制**：站内 `path_in_site` 在站点 `TileGrid` 上 4 邻接 `Astar`，`ASTAR_ITERS=1000`，代价=`tile_distance * terrain_cost + building_cost`：`Plaza/Road/Path/Bridge=1.0`、`Empty=3.0`、`Field=8.0`、`Hazard=50.0`、建筑=5.0、非门禁穿建筑=10000（`rtsim/src/rule/npc_ai/movement.rs:3-73`）。站间 `path_between_sites` 在文明站点图上 A*，250 次迭代，边权即 `Track.cost`（`rtsim/src/rule/npc_ai/movement.rs:75-130`；`world/src/civ/mod.rs:736-760`）。`traverse_points` 两级混合：在站点里先走 tile 路径到出口，再沿 `Track` 节点走，取 `get_nearest_path` 微调；无路则直线（`rtsim/src/rule/npc_ai/movement.rs:334-480`）。路径对象 `PathData{ end, path: VecDeque, repoll }` 支持"上次只是 Exhausted"时重算（`rtsim/src/data/actor.rs:51-62`）。
- **设计洞察**：离屏 NPC 不需要体素级避障；"站内网格 + 站间图 + 直线兜底"让全图寻路成本与局部网格大小解耦。道路/广场的低代价自然让 NPC 走大路。
- **可迁移模式**：地图节点图（城市/港口/山口）+ 每个聚落内部小网格；寻路预算按层级分配（站内 1000、站间 250）；失败时直线/航点。
- **边界与代价**：无碰撞与动态障碍；`traverse_points` 在站点边界有"走进站再走出站"的绕行；无路时直线可能穿墙/穿过水面（移动层另有水体检查 `rtsim/src/rule/simulate_npcs.rs:160-173`）；对超大地图/城池需要更细的 tile 或分层寻路。
- **自研落点**：可直接复用这套两级寻路：王国/城市间用道路图 A*，城市内用网格 A*，野外直线+路径修正；配合精华 2 的加载切换，在场时再升级到体素 A*（veloren 正是如此，`common/src/path.rs:825-1072`）。

### 精华 7：死亡 → 配额 → 延迟补员的 `Architect` 闭环

- **机制**：`OnDeath` 时把 `Death{time, body, role, faction}` 推入 `architect.deaths: VecDeque`（`rtsim/src/data/architect.rs:13-19,136-158`；`rtsim/src/rule/architect.rs:45-53`）。每 32 tick：先对 `current < wanted` 的类别循环生成"假死亡"（时间设为 `tod - MIN_SPAWN_DELAY`）凑配额、修正计数（`:55-221`）；再从队列头取死亡，跳过已超额类别，若 `death.time + MIN_SPAWN_DELAY(86400s) > tod` 则塞回并停止，否则 `spawn_npc` 在合适地点生成新 actor（`:226-252`）。`spawn_npc` 优先同阵营未加载站点 → 职业对应 plot（海盗船长保证每站至多一位）→ Wild 按鸟种绑定 `SiteKind` → Monster 按物种选 chunk 过滤（温度/高度/湿度/水下）→ 5 天仍失败则 `spawn_anywhere`（`:421-615`）；同类不足时跳过重生（`:229-235`）。`wanted_population` 由站点 plot 数、世界面积算出（`rtsim/src/generate/mod.rs:26-82`）。
- **设计洞察**：这是"世界不会死寂"的自动平衡器：配额决定长期人口，死亡队列+延迟让重生有节奏且"像回到了世界"，阵营/地理匹配维持生态分布；没有单独的"刷怪器"系统。
- **可迁移模式**：`WantedPopulation: EnumMap<Class,u32>`；`Deaths: VecDeque<Death>`；`on_death`: push；`tick`: 补配额、到期重生、按生态过滤器选点。
- **边界与代价**：重生点选择无法避开已加载区块（源码 TODO：`rtsim/src/rule/architect.rs:304-305,560-561`）；重生的"体型随机化"会改变物种（`randomize_body` 只保留 Humanoid 随机、其它保持原 body，`:254-263`）；职业细节被 `humanoid_config` 硬编码（`server/src/rtsim/tick.rs:173-203`）。
- **自研落点**：WorldBox 的生物/怪物/NPC 可用同一套"配额+死亡队列+生态过滤重生"；把"历史事件导致人口变化"直接改 wanted 或注入死亡即可。

### 精华 8：每 chunk 资源丰度因子（`Nature.res`）——只存变化量的宏观资源

- **机制**：`Nature { chunks: Grid<Chunk> }`，`Chunk { res: EnumMap<TerrainResource, f32> }` 初始全 1.0（`rtsim/src/data/nature.rs:14-16,42-66`）。文档明确：该值不是资源总量，而是"生成时资源是否出现的比例/消耗因子"（`:46-59`）。生成区块时，`world.generate_chunk` 接收 `rtsim_resources: EnumMap<TerrainResource, f32>`，对每个候选资源方块 `dynamic_rng.random_bool(res.clamp(0,1))` 决定是否保留，同时累加 `rtsim_max_resources[res]`（`world/src/lib.rs:578-611`）；服务器 `ChunkGenerator` 在生成前取 `rtsim.get_chunk_resources(key)` 传入（`server/src/chunk_generator.rs:58-66`）。玩家挖矿/破坏产生 `BlockDiff`，`RtSim::hook_block_update` 只在 `old.get_rtsim_resource() != new.get_rtsim_resource()` 时触发 `OnBlockChange`（`server/src/lib.rs:858-870`）；`DepleteResources` 按 `(res*max_res ± damage_ratio)/max_res` clamp 更新（`server/src/rtsim/rule/deplete_resources.rs:7-53`）。`ReplenishResources` 每 tick 轮转 8192 chunk，线性补回，目标 1 小时回满（`rtsim/src/rule/replenish_resources.rs:9-40`）。
- **设计洞察**：宏观层不需要逐方块记账。用一个 0..1 的 chunk 级系数同时承担"已采空程度""下次生成是否出现""自然恢复"，与区块生成解耦；`TerrainResource` 仅 11 种抽象（`common/src/rtsim.rs:387-411`）避免把 `BlockKind/SpriteKind` 塞进持久枚举。
- **可迁移模式**：`chunk.resource_factor: EnumMap<Res,f32>`；采掘事件 `factor -= amount / chunk_capacity`；区块生成 `if rng < factor { spawn }`；定时 `factor = min(1, factor + dt/3600)`。
- **边界与代价**：掷骰导致"资源数量有随机误差"（源码 TODO：改为精确数量，`world/src/lib.rs:599-601`）；`max_res` 依赖首次加载时统计，卸载重载后可能变化；恢复时间是全局统一 1 小时，未区分可再生/不可再生（TODO，`rtsim/src/rule/replenish_resources.rs:7-8`）。
- **自研落点**：WorldBox 的矿/林/鱼群若不需要逐格追踪，用 chunk 级因子最省；若需要精确采集可把 `max_res` 的掷骰换成配额分配。

### 精华 9：流言 `Report` + i8 情绪 `Sentiment` 的轻量社会记忆

- **机制**：`Report { kind: Death{actor,killer}|Theft{thief,site,sprite}, at_tod }`，`remember_for`：谋杀 15 天、普通死亡 5 天、偷窃 1.5 天（`rtsim/src/data/report.rs:25-63`）。`ReportEvents` 规则把死亡推给 32 格内、偷窃推给 24 格内 NPC 的 `inbox`（`rtsim/src/rule/report.rs:19-74`）。`SyncNpcs` 每 tick 让在家乡的 NPC 把 `known_reports` 并入站点 `site.known_reports`，并把站点知道而自己不知道的报告回灌 inbox（`rtsim/src/rule/sync_npcs.rs:108-124`）→ 实现消息沿"回家/回站"扩散。`Sentiment { positivity: i8 }` 语义 -1..1，`change_by` 带 saturating 与封顶、预置常量 `ENEMY=-0.6/FRIEND=0.6/VILLAIN=-0.8`（`rtsim/src/data/sentiment.rs:109-156`）；`decay` 用概率式随机衰减，越强越慢（`DECAY_TIME_FACTOR=2500`，平均 ~26 分钟到 ~47 小时，`:12-14,69-75,173-187`）；`cleanup` 上限 NPC 128/阵营 1024，超限时 BinaryHeap 保留绝对值最大的（`:9-10,77-96`）。`SimulateNpcs` 在受伤/被帮助事件上直接改情绪（`rtsim/src/rule/simulate_npcs.rs:51-85`）；`check_inbox` 在收到死亡/偷窃报告时按关系改情绪并喊话（`rtsim/src/rule/npc_ai/mod.rs:1247-1477`）。
- **设计洞察**：记忆分两层：事实型（Report，带过期）与态度型（Sentiment，带衰减与容量）；两者都只存小对象/小整数；传播靠 NPC 移动与站点合流，而非全局广播。
- **可迁移模式**：`ReportId` slotmap + `known_reports: HashSet<ReportId>`；`Sentiments: HashMap<Target, i8>` + `cleanup(max)`；站点作为"公告板"聚合。
- **边界与代价**：代码自承"不要硬编码情绪变化量"（`rtsim/src/rule/npc_ai/mod.rs:1350,1406` TODO）；报告推送为遍历附近 NPC 的 TODO（`rtsim/src/rule/report.rs:35-37` 建议按 chunk 查询）；`Report` 只支持两种类型；`nearby` 半径上限 32 的注意事项（`rtsim/src/data/actor.rs:811-813`）。
- **自研落点**：国家/宗教/民怨可以直接借"事件报告 + 带衰减的整数态度 + 站点聚合"；WorldBox 的"愤怒/恐惧"数值可映射为这种有上限、会遗忘的 Sentiment。

### 精华 10：站点经济的 Lange-Lerner 历史模拟与跨站贸易

- **机制**：`Economy` 字段见 `world/src/site/economy/mod.rs:69-112`；`DAYS_PER_MONTH=30, DAYS_PER_YEAR=360, TICK_PERIOD=3*30, HISTORY_DAYS=500*360`（`:27-30`、`world/src/site/economy/context.rs:37-38`），`simulate_return` 循环 2000 步：每步先派发上一轮 `deliveries` → `index.sites.par_iter_mut()` 并行 `economy.tick(site_id, dt)` → 把各站 `orders` 汇到 `index.trade.orders` → 逐站点 `trade_at_site` 撮合并产出 `TradeDelivery`（`world/src/site/economy/context.rs:197-236`）。核心公式：`surplus = supply + stocks - demand`；`val = 2^(1 - old_surplus/demand)`，`values = 0.8*old + 0.2*val`（`world/src/site/economy/mod.rs:899-909`）；`labor_ratios = value * productivity`，`labors = 0.8*old + 0.2*(ratio/sum)`，每行业下限 `sum/1000`（`:922-954`）；`labor_productivity = min_g(stocks/demand)`（`:980-999`）；每年出生 `0.05`、死亡 `0.005`，仅食物有余时增长（`:1125-1141`）；`direct_use_goods` 不能储存（`:960-964`）；`unconsumed_stock = stocks - next_demand`（`:1159-1168`）。跨站贸易：`plan_trade_for_site` 用运输能力 `stocks[Transportation]` 拆成 `collect_capacity/dispatch_capacity`，对每个邻站按 `last_values/last_supplies` 规划买卖订单（`:352-573`）；`trade_at_site` 按本地价先卖低价、买高价，以物易物+Coin 结算（`:576-720`）；`collect_deliveries` 更新邻居价格/供给快照并入账（`:723-765`）。商品 24 种定长 `GoodMap`（`world/src/site/economy/map_types.rs:25-120`），职业表从 RON 加载（`:285-316`）。
- **设计洞察**：不需要拍卖行或个体商人微观模型，只用"价格=稀缺度指数 + 指数平滑 + 劳动再配置 + 投入限制"就能跑出稳定的多城多商品经济；阻尼 0.8 与行业下限是防振荡/防死锁的关键设计（注释 `:767-792` 把这点说得很透）。历史模拟让世界一开局就带着"已经演化了 500 年"的痕迹。
- **可迁移模式（伪代码）**：
  ```
  monthly(site):
    supply[g] = stocks[g] + Σ_labor yield[l]*job_share[l]*pop
    demand[g] = Σ_labor input[l][g]*job_share[l]*pop + base_use[g]*pop
    surplus[g] = supply[g] - demand[g]
    value[g] = ema(value[g], 2^(1 - surplus[g]/demand[g]), 0.8)
    job_share[l] = ema(job_share[l], norm(value[out(l)] * productivity[l]), 0.8)
    productivity[l] = min_g(stocks[g]/demand[g])
  ```
- **边界与代价**：运行期不 tick（`World::tick` 为空、`sim2` 只在生成期调用），服务器里站点价格是快照；所有城市同价（FIXME，`world/src/site/economy/mod.rs:147-160`）；`trade_at_site` 里有 `assert!` 与 `BUG` 日志（`:674-685,985-986`）；没有真实商人网络——商品是"瞬移交割"到下一 tick；`trader_loadout` 仍靠硬编码补丁保证商人有货（`server/src/rtsim/tick.rs:57-96`）。
- **自研落点**：适合做"开局 500 年历史生成器"和静态世界背景；若要在线经济，把 `tick(dt)` 改成事件驱动（贸易/收获/灾荒时更新）或每若干游戏月跑一次，并把同价 FIXME 与运输延迟补上。

### 精华 11：数据驱动的内容表——`GoodMap` 定长数组与 RON 职业表

- **机制**：`Good` 是 `common/src/trade.rs:328-345` 的枚举（Flour/Meat/Food/Wood/Stone/Tools/Armor/Ingredients/Potions/Transportation/Recipe/Coin/RoadSecurity/Territory/Terrain 等）；`world/src/site/economy/map_types.rs:25-56` 用 `GenericIndex<Good, 24>` 把 24 个槽位映射到 `GoodIndex(usize)`；`GoodMap<V>{ data: [V; 24] }` 是 `Copy` 定长数组（`:69-120`），所有 `Economy` 的 stocks/values/labors 等都用它，无哈希、无堆分配；`LaborMap<V>{ data: Vec<V> }` 按 `common.professions` RON 的职业数动态定长（`:180-270,285-316`）。`lazy_static` 缓存职业 orders/products 表（`world/src/site/economy/mod.rs:234-270`）。实体方面 `EntityConfig`/`ItemDef`/`RecipeBookManifest` 等都从 assets RON 加载（`server/src/lib.rs:444-457`；`world/src/config.rs:96-102` 的 `Features` 也是 RON）。
- **设计洞察**：把"编译期固定的商品维度"压成数组，把"内容可变的部分"放 RON；数据表是唯一事实源，代码只消费名册。
- **可迁移模式**：`enum Res` + `struct ResArray<T>([T; N])`；`professions.ron` 声明 `orders/products`；加载时 `Ron::<Vec<RawProfession>>::load_expect("common.professions")`。
- **边界与代价**：`GoodMap` 只能放 24 个槽位，加商品要改 `VALUES` 与 `Good` 枚举并重跑经济平衡；`Labor` 是 u8 索引加 `PhantomData`；部分 `lazy_static` 导致无法在运行期热改职业表；`Good` 枚举里仍混有 `Territory/Terrain` 这种非实体"抽象商品"。
- **自研落点**：WorldBox-like 的资源种类少且固定时用定长数组；政策/建筑/生物/事件配置放 RON/JSON + 代码枚举双写会累，可考虑以字符串 ID 为主、编译期表为辅。

### 精华 12：版本化整块快照 + 启动对账 `Migrate`——可回退重建的持久化

- **机制**：`Data` 的持久化：`CURRENT_VERSION=11`（`rtsim/src/data/mod.rs:37`）；`Data::from_reader` 用 `rmp_serde` 解码并比较版本，不等则返回 `ReadError::VersionMismatch(Box<Data>)`（`:99-109`）；`server/src/rtsim/mod.rs:50-121`：版本不匹配且未设 `RTSIM_IGNORE_VERSION` → 告警并 `Data::generate` 重建；解析失败 → 旧文件重命名 `*.ron_backup[_N]`；`should_purge` 标志可强制重建。保存：`RtSim::save` 把整份 `Data` 克隆送进专用保存线程，用 `AtomicFile` 覆盖 `data.dat`（`:310-372`），每 60 秒一次（`server/src/rtsim/tick.rs:540-547`）。读档后 `Migrate`（`rtsim/src/rule/migrate.rs:21-205`）做世界-存档对账：按 `origin` 绑定站点、删孤儿、补新站、无家 NPC 就近同阵营有房站点、重建飞艇/船长航线、重算人口并回放死亡。
- **设计洞察**：与其写复杂 schema 迁移，不如"尽力兼容 + 不行就体面地重建"；易变的运行时对象（`brain/controller/inbox/airship_sim/actor_grid`）不持久化，读档后由规则重新生成；"世界底盘可重建"是这一设计的前提。
- **可迁移模式**：`#[derive(Serialize,Deserialize)] struct Data { version, #[serde(default)] fields…, #[serde(skip)] runtime }`；`on_load: match version { current => use, _ => regenerate }`；`OnSetup` 里 `reconcile(world)`。
- **边界与代价**：版本一升就是全服世界重置（`CURRENT_VERSION` 注释明确只用于"hard purge"）；字段语义变化只能靠新增字段；`save` 60 秒一次意味着崩溃最多丢 1 分钟状态；`Data` 很大时克隆成本高（源码未提供增量保存）。
- **自研落点**：WorldBox-like 的"存档即世界"也适合"版本 + 快照 + 失败重建 + OnLoad 对账"；把易变对象标 `skip`，用 seed 重生成（rtsim 的 `Actor.seed` 即此用途）。

### 精华 13：只缓存昂贵中间量的版本化地图（`WorldFile` / `LoadOrGenerate`）

- **机制**：`world/src/sim/mod.rs:521-668` 定义 `WorldFile` 版本化枚举（`Veloren0_5_0`/`Veloren0_7_0`）与链式 `into_modern()`，只存 `map_size_lg`、`continent_scale_hack`、`alt`、`basement` 两个高程数组（bincode）；`FileOpts::{Generate, Save, LoadOrGenerate, LoadLegacy, Load, LoadAsset}`（`:167-198`）；生成时若没加载到地图文件，做完侵蚀后 `if fresh { world_file.save(&map) }`（`:1424-1434`）；默认地图资产 `DEFAULT_WORLD_MAP="world.map.veloren_0_18_0_0"` 与 `DEFAULT_WORLD_SEED=130626853`（`:580-586`）。
- **设计洞察**：侵蚀是最贵步骤（100 步全图），所以只缓存它的结果（高程/基岩）；气候/群系/河流/文明/经济仍每次从噪声与缓存高程快速重建。这样既省时间又允许改气候/群系算法而不废档（`continent_scale_hack` 就是为 "varying map size 近似正确 seed" 的 hack，注释坦承 `FIXME: This is a hack!`，`:217-227`）。
- **可迁移模式**：`enum WorldFile { V1(MapV1)=0, V2(MapV2)=1 }` 配 `into_modern`；只缓存 `alt/basement`；`LoadOrGenerate{name, opts, overwrite}` 避免重复生成。
- **边界与代价**：`WorldFile` 文档自承"仅用于开发，不保证与 noise-rs 版本同步"（`:521-543`）；`continent_scale_hack` 是经验 hack；缓存不包含文明/经济结果（每次重启都会重新跑 2000 步经济历史）；`FileOpts::LoadLegacy` 仍在代码中（遗留）。
- **自研落点**：地形高度图缓存成独立版本化二进制；把"可重算的派生数据"（气候/生物群系/聚落）留给每次启动重建。

### 精华 14：可中断、分帧、有预算的通用 A*（`Astar::poll`）

- **机制**：`common/src/astar.rs`：`Astar{ iter, max_iters, max_cost, potential_nodes: BinaryHeap<PathEntry<S>>, visited_nodes: HashMap<S, NodeEntry<S>, Hasher>, closest_node }`（`:101-111`）；`poll(iters, heuristic, neighbors, satisfied) -> PathResult<S>` 每次最多展开 `iters` 个节点，可达 `max_iters` 或 `max_cost`；返回 `Path(s, cost) | Exhausted(closest_path) | None(closest_path) | Pending`（`:43-62,158-264`）；`reconstruct_path_to` 沿 `came_from` 回溯（`:266-279`）；`PathEntry` 的 `Ord` 反向实现以适配 `BinaryHeap` 当最小堆（`:10-42`）。
- **设计洞察**：AI 寻路在单帧不能阻塞——`poll` 把 A* 变成可暂停的迭代器，调用方控制每帧预算，失败时也给出"最接近目标"的路径而不是空。
- **可迁移模式**：`find_path` 的调用处按 `PathLength::{Small,Medium,Long,Longest}` 设 `max_iters=500/5,000/25,000/75,000`、每帧 `poll 250/400/500/750`（`common/src/path.rs:1035-1069`）；`Chaser` 缓存搜索状态最多 10 个（`:513`）。
- **边界与代价**：启发式必须可采纳才有最优性（注释 `:156-157`）；`potential_nodes` 可能推入重复节点（`visited_nodes` 防止重复入堆，但更新旧节点不会重排旧项）；`closest_node` 记录的是"已访问节点中启发值最小者"，返回路径可能到不了目标；诊断信息有限。
- **自研落点**：这是所有 WorldBox-like 大地图/单位寻路的低成本基座；直接用 `Astar::poll` 思路即可，无需外部库。

### 精华 15：`RegionMap` bitset + 距离七档降频的实体同步

- **机制**：`RegionMap`（`common/src/region.rs:51-115`）把世界按 512×512 方块（`REGION_LOG2=9`，16×16 个 32 方块 chunk）分 region；每个 `Region { bitset: specs::BitSet, events: Vec<RegionEvent> }`；实体跨 region 需移动超过 `TETHER_LENGTH=16` 方块（滞回），`tracked_entities: BitSet` 跟踪未归档实体，`entity_to_region: Vec<Vec2<i32>>` 按实体 id 索引。客户端用 `RegionSubscription.regions: HashSet` 订阅（`server/src/sys/subscription.rs:29-79`）。`entity_sync::Sys` 按 region 并行，对每个 client 对每个实体计算 `send_now`：距离平方 >500²→每 32 tick，>300²→16，>200²→8，>120²→6，>64²→3，>24²→2，否则每 tick，并用 `tick + entity.id() as u64` 错峰；voxel collider（飞艇等）始终发送（`server/src/sys/entity_sync.rs:246-297`）。包分 `EntitySyncPackage{created,deleted}` 与 `CompSyncPackage`，按 `UpdateTracker<C>` 的变更集发送（`common/net/src/sync/sync_ext.rs:12-70`、`common/net/src/sync/packet.rs:104-135`）；客户端用 `InterpBuffer<Pos/Vel/Ori>` 插值（`common/net/src/sync/interpolation.rs:11-71`）。
- **设计洞察**："粗粒度订阅（region）+ 细粒度降频（距离+错峰）"两层把带宽与 CPU 压下来；region 用 `specs::BitSet` 可 join、可并行；滞回防边界抖动。
- **可迁移模式**：`RegionKey = pos >> 9`；`EntityBitset`；`should_send(distance2, tick, eid)` 查表；仅发送 tracked 变更组件。
- **边界与代价**：region 粒度对小块视距客户端偏粗（注释自承，`common/src/region.rs:53-60`）；region 按 region 划分客户端列表，region 内实体多时单 region 工作量大；`EntitySyncPackage` 与 `CompSync` 每 client 每 region 各发一份，注释说 force_update 计数可能重复发（`server/src/sys/entity_sync.rs:310-314`）。
- **自研落点**：主机/多人 WorldBox 类通常没有 veloren 这种量级，但"订阅集合 + 距离分频 + 变更追踪"仍可直接简化搬用。

### 精华 16：区块生成流水线——边框 z-cache、9 层装饰、defragment 与可取消慢作业

- **机制**：`ChunkGenerator::generate_chunk` 把任务投到 `SlowJobPool` 的 `"CHUNK_GENERATOR"`，保存 `Arc<AtomicBool>` 取消标志，生成结果经 crossbeam channel 回主线程（`server/src/chunk_generator.rs:40-90`）；`world.generate_chunk` 先取 `(32+2*4)²` 的 `zcache_grid`（`grid_border=4`，`world/src/lib.rs:354-358`），逐列填石头+BlockGen 采样方块（`:421-449`），按顺序应用 `train_tracks→caverns→caves→rocks→shrubs→trees→scatter→paths→spots`（`:478-506`），`site.render`（`:509-512`），收集 waypoint/实体/资源，`wildlife` 补充（`:537-569`），`chunk.defragment()`（`:572`），rtsim 资源按概率保留（`:578-611`）。`sys::terrain` 接收后插入 `TerrainGrid`、调 `hook_load_chunk`、把 `ChunkSupplement` 里的 `EntitySpawn` 用 `CreateNpcEvent/CreateSpecialEntityEvent` 刷出并打 `Anchor::Chunk(key)`（`server/src/sys/terrain.rs:136-226`）。
- **设计洞察**：生成是纯函数式分层的（每层独立可开关，`Features` RON），主线程只做回收和实体化；"先采样 40×40 再生成 32×32"避免方块之间依赖越界；`defragment` 压缩稀疏体素存储。
- **可迁移模式**：`chunk pipeline = [base terrain] → [layer1..layerN] → [structures] → [entities/resources] → [compact]`；带 `AtomicBool` 取消；每层接受 `&mut chunk, &mut rng, info`。
- **边界与代价**：取消只通知首个请求者，其他客户端等最多 3 秒（FIXME，`server/src/chunk_generator.rs:66-74`）；`dynamic_rng` 非确定性使重载同一区块实体/容器不同；`should_continue` 每方块检查一次（`world/src/lib.rs:423-425`）；生成结果依赖 world 的 `IndexOwned` 与线程间共享的 `Arc<World>`。
- **自研落点**：若做分块 WorldBox，同样"按需生成 + 缓存 + 取消"；把每层做成数据开关便于调试/Mod。

### 精华 17：慢作业池——独立 Rayon 池、降优先级与按名限流

- **机制**：`SlowJobPool::new(global_limit, jobs_metrics_cnt, threadpool)` 实际**忽略**传入的 `threadpool`，另建一个 `num_threads(global_limit)` 的 Rayon 池，线程名 `slowjob-{i}`，优先级 15（低于主线），原因是"共用池会让 ECS 任务 work-steal 慢作业导致卡顿"（`common/src/slowjob.rs:123-159`）。按名字维护 `queue: HashMap<String, VecDeque<Queue>>`、`Config{local_limit, local_spawned_and_running}`，轮转分配剩余容量（`:16-32,60-83`）；服务器配置：`CHUNK_DROP`=1、`CHUNK_GENERATOR`=n/2+n/4、`CHUNK_SERIALIZER`=n/2、`RTSIM_SAVE`=1、`WEATHER`=1（`server/src/lib.rs:422-429`）；全局上限 `num_cpu/2+num_cpu/4`（`common/state/src/state.rs:409-412`）。
- **设计洞察**：把"本帧必须完成的 ECS 工作"和"可以晚几帧的 CPU 重活"物理隔离；同一池内再按作业类别限流，防止一个种类占满。
- **可迁移模式**：两个线程池（tick 临界 + 后台）；后台按 `name` 给配额；每任务包 `JobMetrics{queue_created, execution_start, execution_end}` 统计等待/执行。
- **边界与代价**：IO 阻塞任务不应放这里（文档警告 `common/src/slowjob.rs:10-12`）——rtsim 保存因此另开 `std::thread`（`server/src/rtsim/mod.rs:313-317`）；按名限流是静态的，不能动态升降；队列无优先级。
- **自研落点**：MVP 可只用两池；但把"区块生成/卸载/AI 批处理"与"必须当帧完成的更新"分开，是保持 tick 稳定的关键。

### 精华 18：统一 `BlockDiff` 与事件总线——把"世界被改动"变成可订阅事实

- **机制**：`State::set_block` 只把 `(pos, block)` 放进 `BlockChange`（`common/state/src/state.rs:580-582`）；`apply_terrain_changes_internal` 轮询 `ScheduledBlockChange` 的 TimerQueue，然后对 `BlockChange` 逐项 `terrain.map` 生成 `BlockDiff{wpos, old, new}` 列表（`:660-757`），并处理"邻接精灵失效"（邻块被拆后要求支撑的精灵变空/触发 `BonkEvent`，`:764-841`）；最后把 `BlockDiff` 列表写入 `TerrainChanges.modified_blocks` 并回调 `block_update`（`:756,843`）。服务器在 `on_block_update` 回调里检查 `old.get_rtsim_resource() != new.get_rtsim_resource()` 才调 `rtsim.hook_block_update`（`server/src/lib.rs:858-870`）→ `DepleteResources` 消费 `OnBlockChange`。ECS 通用事件 `EventBus<E> { inner: Mutex<EventBusInner<E>>{ queue: VecDeque<E> } }`（`common/src/event.rs:581-640`）；`LocalEvent` 在 `State::tick` 末尾统一消费（`common/state/src/state.rs:891-923`）。
- **设计洞察**：所有方块改动（玩家挖掘、法术、爆炸、调度方块）都汇聚到一个 diff 点，保证邻接更新、网络同步（`TerrainChanges`）、存档与 rtsim 都看到一致的变化；订阅方只关心自己需要的字段。
- **可迁移模式**：`apply_changes: Vec<Diff> → { terrain, events, persistence, sim_hooks }`；系统不要直接改 terrain，而是写 `BlockChange`。
- **边界与代价**：`apply_terrain_changes` 在服务器是在 `state.tick` **之后**调用，而客户端是在 `tick` 内（`update_terrain=true`），两条路径的"新旧值语义"不同（代码专门处理 `during_tick`，`:723-729`）；每 tick 可能重算大量邻接检查；Server 端 `block_update` 回调在删除实体/事件处理之后才生效，存在一 tick 延迟。
- **自研落点**：WorldBox 的"改变地形/放置方块"也建议走单一 diff 队列，便于触发世界规则（如神罚、生态变化）与增量存档。

### 精华 19：基于 WIT 的 WASM 插件边界与受控 ECS 借用

- **机制**：插件是 tar 包，`plugin.toml` + `plugin/wit/veloren.wit` 描述的 WASM component（WASI 0.2），`common/state/src/plugin/module.rs:31-66` 用 `wasmtime::component::bindgen!` 生成绑定；`Plugin { data, modules: Vec<PluginModule>, hash, path, data_buf }`（`common/state/src/plugin/mod.rs:73-80`），`compute_hash` 用 sha256 作为缓存名（`common/state/src/plugin/mod.rs:26-39`）；服务器可把插件发给客户端缓存（`plugin/README.md:1-28`）；插件访问 ECS 通过 `EcsWorld{ entities, health, uid, player, id_maps }`（`common/state/src/plugin/memory_manager.rs:12-19`），借用由 `AtomicRefCell<Option<NonNull<EcsWorld<'static,'static>>>>` 的 `EcsAccessManager` 守卫（`:54-56`）。
- **设计洞察**：用 WASM + WIT 接口把 Mod 能力限制在显式 schema 内，避免动态库的 ABI/安全性问题；把 ECS 视图收窄到几个组件，防止插件污染。
- **可迁移模式**：`plugin.toml` 声明依赖/模块；宿主只暴露 `health/uid/player` 等只读组件 + 少数 action；`hash` 缓存与版本化。
- **边界与代价**：README 明确依赖排序/资产 RON 扩展/登录事件 WIP；当前就绪能力很窄；WASM 调用开销与异步状态机增加复杂度；插件访问组件是"借出"的（只能短期持有）。
- **自研落点**：若 WorldBox-like 要 Mod 生态，早期用数据表（RON/JSON）+ 事件脚本即可；WASM 方案等核心 API 稳定后再上。

### 精华 20：固定 30 TPS 的时钟缓动与 `MAX_DELTA_TIME` 滞后策略

- **机制**：服务器 `const TPS: u64 = 30`（`server-cli/src/main.rs:49`），`Clock::tick` 每帧用 `spin_sleep` 补足到 target_dt，统计 `average_busy/average_dt/average_variance`（`common/src/clock.rs:97-179`）；`last_game_dt = (average_dt + (real_time - game_time) * NUDGE_RATE).min(MAX_GAME_DT)`，`NUDGE_RATE=0.05`、`MAX_GAME_DT=0.2`（`:48-58,162-176`），且 game_time 永不超越 real_time；`State::tick` 对 `dt * TimeScale` 以 `MAX_DELTA_TIME=1.0` 截断（`common/state/src/state.rs:52-57,866-877`）。
- **设计洞察**：单 tick 卡顿不产生"追帧 dt 暴增"（避免物理穿透），而是把补偿摊到后续若干 tick；`TimeScale`（资源）统一缩放游戏内 `Time/TimeOfDay/DeltaTime` 实现暂停/倍速，而 `ProgramTime` 不缩放用于真实统计。
- **可迁移模式**：`dt_game = clamp(average + (real-game)*0.05, 0, 0.2)`；`dt_sim = min(dt_game*scale, 1.0)`；`ProgramTime += dt_real`。
- **边界与代价**：`Tick` 计数和 `tick % N` 分频不受 `TimeScale` 影响（`server/src/lib.rs:171-174` 注释），倍速时定时规则变慢；物理滞后意味着高负载时游戏世界变慢而非追上；`Tick` 是 u64 无溢出保护（现实无碍）。
- **自研落点**：Godot/自研引擎里直接照搬"固定目标帧长 + 缓动 game dt + 上限截断 + 独立 TimeScale"；注意所有 `tick % N` 调度要与倍速语义一致（要么按游戏时间计时，要么明确其为真实帧）。
