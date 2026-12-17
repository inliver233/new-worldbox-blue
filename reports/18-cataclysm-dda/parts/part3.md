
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
   - 落地要点：文件头写 `schema_version`；写入只有最新格式；读取保留有限旧版本分支；`old_id → new_id` 数据表；迁移测试用旧档金样。来源：`src/savegame.cpp:84-160`、`:220`、`src/item_factory.cpp:4630-4835`、`src/veh_type.h:575-597`。代价：旧分支与测试长期维护；Mod 数据迁移需额外约定。
6. **分层 LOD 实体：代理 + 物化/反物化**
   - 为什么：离屏军队/商队/怪物潮若每单位保留完整对象，内存同屏外数量线性增长；WorldBox 尤其需要“远方事件仍在发生”。
   - 落地要点：`MacroEntity{pos, target, strength, type, moves}`；仅进入活跃窗口时物化为完整单位；离开时反物化，丢失字段需明确接受或压缩保存；宏观层按活动度分桶。来源：`src/horde_entity.h:18-45`、`src/horde_map.h:39-51`、`src/overmap.cpp:1559-1658`、`:1748-1805`。代价：两套表示的一致性与精度损失；需要剧情级事件日志时不足。

### 11.2 Should（中期增强）

1. **多级脏标记 + generation 缓存（光照/视野/热力/污染）**
   - 落地：按区块与层缓存，输入版本号变化才重建；共享池复用；修改路径统一标脏。来源 `src/level_cache.h:135-165`、`src/map_cache.cpp:82-209`。代价：漏标脏出现幽灵状态。
2. **光照/传播场的块缓冲与低模板卷积**
   - 落地：12×12 或 16×16 块聚合光源/源点；光射线或 BFS 扩散；3×3 模糊；气味/污染用两次 1D 求和 + 独立衰减 + 阻挡。来源 `src/lightmap.cpp:581-865`、`:1843-1932`、`src/scent_map.cpp:169-260`。代价：有近似与块边界；风向/3D 需扩展。
3. **宏观事件→微观信号的回馈（声音/信仰/声望→军队/怪物目标）**
   - 落地：事件先聚合（聚类/质心/功率），再转成宏观信号，按距离衰减更新代理兴趣/目的地。来源 `src/sounds.cpp:377-525`、`src/overmap.cpp:1748-1805`。代价：聚合丢失精确方向/个体；阈值难调。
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
   - 证据：`doc/JSON_LOADING_ORDER.md` 依赖目录深度；`src/filesystem.cpp:321-365` BFS；`src/init.cpp:806` 一长串手工 `finalize` 调用；`load_deferred` 需要循环依赖检测（`src/init.cpp:186`）。
   - 触发条件：新增数据类型、移动文件到子目录、跨类型引用尚未 finalize 的缓存。表现是“循环依赖”报错或读到未初始化数据，且难以一眼看出。教训：优先显式依赖/两遍解析或至少自动生成 finalize 依赖图；目录约定必须有工具检查；延迟队列要统计重试次数暴露病态依赖。
5. **寻路包围盒过小 / 缓存标脏漏掉**
   - 证据：`src/pathfinding.cpp:503-740` 中 `pad=16` 注释“Should be much bigger - low value makes pathfinders dumb!”；`pathfinding_cache` 的 `dirty/dirty_points`（`src/pathfinding.h`）要求改动通知；`level_cache` 多 generation 与 `ensure_scene_caches`/`build_map_cache` 要求所有修改路径标脏（`src/level_cache.h:135-165`、`src/map_cache.cpp:82-209`）。
   - 触发条件：目标在包围盒外被拒绝、地图变化后视野/光照未刷新、submap 被缓存引用却删除。教训：寻路的失败日志要记录 ABORT 原因（源码已有 `ABORTED max_length` 调试，见 `route_with_grab`）；所有地图写接口统一标脏；删除缓存对象前检查引用计数或弱引用。
6. **主线程无界循环导致卡死**
   - 证据：`process_npc_turn` 9 回合无移动记日志、10 回合 `reboot()`/昏迷（`src/do_turn.cpp:278-328`）；怪物循环 `while(moves>0 && turns<10)`（`:332-428`）；活动/玩家输入循环可能长时间等待（`:657-708`）。`sounds::cluster_sounds` 专门限制种子数 `max(min(N,10), log(N))` 防组合爆炸（`src/sounds.cpp:377-460`）。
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

`map::route`（`src/pathfinding.cpp:503-740`）先 `straight_route`（`:252`）检查直线有无特殊地形标记；否则在输入与目标外扩 16 格的包围盒内做 A*，8 邻域 + 楼梯竖直边，对角代价额外 +1，`extra_cost = pass_cost + avoid_cost`（陷阱/危险场 500、尖锐地形不可通行），启发式 `2*rl_dist`，超 `max_dist` 直接返回空；复杂度约 O(包围盒内可探索节点 log N)，受 `max_length` 与包围盒限制。`pathfinding_cache`（`src/pathfinding.h`）把每格特殊标记缓存在 `special` 数组，带 `dirty/dirty_points` 增量失效。`route_with_grab`（`:933`）把 `(pos, grab_dir)` 并入状态空间（9 方向）拖一格载具，多格载具不支持。空间查询：`map::sees` 用 100,000 项 `skew_vision_cache` LRU（`src/map_visibility.cpp:213-330`）；`creature_tracker` 按区域/阵营可达性缓存（`src/creature_tracker.h`）；怪物可达性查询按 `max_turns_for_rate_limiting=1800` 节流（`src/monmove.cpp:558` 起）。气味/声音等传播场有各自网格缓存（`src/scent_map.h`、`src/sounds.cpp:377-525`）。

### (7) 世界如何生成、随机性/种子如何管理？

overmap 生成入口 `overmap::generate`（`src/overmap.cpp:925-1052`）：相邻 overmap 连接 → 城市度/森林度 → 河流/湖泊/海洋/森林/沼泽/沟壑 → 修河 → 公路 → 城市与公路/城市构建 → 森林小径 → 道路/铁路 → 特殊地点 → 收尾与子 overmap 递归。`overmap_noise.cpp:10-46` 的森林/洪泛/湖泊/海洋噪声使用**全局坐标 + seed** 的多倍频组合（平方/立方/四次方），保证边界连续。`overmapbuffer::get`（`src/overmapbuffer.cpp:101-124`）读档或生成并 `populate()`，再修 mongroup/NPC。地图块生成由 `map::loadn` 在缺失 2×2 submap 时触发 `generate`（`src/map.cpp:1133-1247`），具体模板由 918 个 mapgen JSON 等驱动。随机性：`main` 读取 CLI 种子并 `rng_set_engine_seed`（`src/main.cpp:900` 起）；全局 RNG 用于战斗/战利品/天气/生成等，单线程下按执行顺序消耗；overmap 噪声自身带 seed 参数。本次未发现 RNG 状态保存到存档或每区域独立 RNG 分类账；`[推断]` 读档恢复随机序列需额外保存 RNG 状态/种子与消耗顺序。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

覆盖：全局 `game` 状态（版本、时间、debug、日历起点、维度前缀、地图位置、气味 RLE、活动怪物、玩家、EOC、全局变量、消息、唯一 NPC）（`src/savegame.cpp:96-160`）；派系/任务/NPC（`save_factions_missions_npcs`）、维度数据、地图（当前 map、overmap_buffer、MAPBUFFER quad 文件，支持 zzip；`src/game_io.cpp:571-601`、`:734`；`src/mapbuffer.cpp:233`）；overmap 地形 RLE、地图数据可通行位图、区域、怪物群、城市、河流等（`src/savegame.cpp:1271` 起）。一致性：写入顺序与读取顺序严格对应；`savegame_version=40`，读档先检查版本并按 `savegame_loading_version` 分支迁移（`src/savegame_json.cpp` 中 `<=31/<=28/<36/<=38/<40`，如 `:3251`、`:3375`、`:3552`）；物品 `MIGRATION` 与 `item_factory.cpp:4630-4835` 的 `migrate_id/migrate_item/apply_migration`、载具 `vpart_migration`（`src/veh_type.h:575-597`）、overmap 无效地形 `oter_omt_obsolete`（`src/savegame.cpp:443-560` 起）。一致性靠逻辑顺序、活动物品/车辆缓存重建、`map::actualize` 离线补算、uniform submap 重新生成；没有事务/校验和或存档后验证报告（本次阅读未发现），部分旧数据可能仅在读档路径修正，若漏迁移会出现无效 ID/占位地形。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

源码与注释指向：光照/FOV 每回合重建（`map_cache.cpp:209`、`level_cache.h:135-165`、`lightmap.cpp:864-865`）；大量怪物 `plan/move` 与 A*（`monmove.cpp:558-1260`、`pathfinding.cpp:503-740`）；活动物品处理（`active_item_cache.cpp:115-142`、`item.cpp:4225-4241`、`map_items.cpp:1102-1270`）；宏观 horde/overmap 批处理（`overmap.cpp:1559-1658` TODO 提到节流；`horde_entity.h` 内存压力 TODO）；存档 submap/overmap 序列化（`mapbuffer.cpp` 注释提到文件存在检查占约 70% 保存成本）；UI/瓦片绘制（`ui_manager.cpp:370-470` 局部重绘、`cata_tiles.cpp:591-700` 裁剪）。作者手段：空间切片与懒加载（`map.cpp:915-1247`、`mapbuffer.cpp:114-365`）；缓存与脏标记 generation（`level_cache.h:135-165`、`map_cache.cpp:82-209`）；光源 12×12 块缓冲（`lightmap.cpp:864-865`）；活动物品按速度分桶轮转（`active_item_cache.h:83-90`）；声音聚类（`sounds.cpp:377-460`）；气味 2D/停更（`scent_map.cpp:169-260`）；宏观位图与代理（`overmap_map_data_cache.h:32-49`、`horde_entity.h:18-45`）；flexbuffer 解析缓存（`flexbuffer_cache.h`）；空闲缓存池（`map_cache.cpp:55-67`）；`cata_timer` 性能计时（`perf.h`、`do_turn.cpp` 多处）；单线程避免锁与竞争。未实测，故不知各热点实际占比。

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

- **纯数据层**：新增物品、怪物、配方、建筑/建造、地形、地图生成模板、EOC 事件、对话、载具部件等，只需在 `data/json/` 或模组目录添加 JSON 并遵守 `copy-from`/加载顺序；不需要改 C++（`src/generic_factory.h:139-584`、`src/init.cpp:151`）。
- **行为/长动作**：新“上帝技能/法则”若为瞬时效果可用 EOC 或 `iuse`/动作处理器；若是持续进程（如“降下神罚持续 N 回合”“迁移整座城市”），新增 `activity_actor` 子类并注册 `deserialize_functions`（`src/activity_actor.h:18-162`、`src/activity_actor.cpp:15905`），或新增 `activity_type` 元数据。
- **地图/世界改变**：调用 `map` 的公开修改 API（`set_ter`/`furn_set`/`add_field`/`spawn_creature` 等）会走脏标记与缓存；跨气泡改变需用 overmap/mapbuffer API，不要直接持有 submap 指针；大范围改造可通过 `mapgen` 或 overmap 编辑工具。
- **AI 扩展**：给怪物/ NPC 新目标，优先在 JSON 行为树添加节点并用已有 `behavior_oracle` 谓词；若需新条件，在 `behavior_oracle.cpp:40-89` 注册谓词与评分函数，或在 `monster::plan`/`move`（`src/monmove.cpp:558-1260`）加专门分支（侵入较大）。
- **UI/交互**：通过 `handle_action`（`src/handle_action.cpp:3183`）添加动作或在 `action.cpp` 扩展动作枚举与键位；新面板用 `ui_adaptor`（`src/ui_manager.cpp:370-470`）。上帝模式的“点击地图施法”可复用鼠标目标选择与 `map` 修改 API。
- **存档兼容**：任何新状态必须同时更新 `serialize_json`/`unserialize` 与版本号/迁移（`src/savegame.cpp:84-160`、`:220`、`src/savegame_json.cpp` 版本分支）。
- **风险提示**：`do_turn` 顺序是隐式依赖，新系统要选对插入点；若改变离屏世界，必须同时理解 overmap/horde 代理与 `map::actualize` 的离线补算；全局单例使“沙盒模式/上帝模式”容易通过 `g->` 访问，但也容易破坏状态一致性（记得标脏缓存与验证 ID）。
