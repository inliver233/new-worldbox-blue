## 10. 表现层与交互 / 网络

### 10.1 发现 1：视图层是“WindowView（窗口/输入/时间）→ GuiBuilder/GuiElem 控件树 → MapGui（地图）+ FXViewManager”的组合

- `WindowView::createDefaultView(params)`（`window_view.cpp:50-104`）把 `Renderer`、`GuiFactory`、`Clock`、`Options`、`SoundLibrary`、`FileSharing`、`userPath`、`installId` 注入视图；构造时建立 `SyncQueue<UserInput> inputQueue` 作为“输入线程/回调 → 游戏线程”的唯一队列（`window_view.cpp:98`、`util.h:1709-1746`）。
- 输入：`WindowView` 在 SDL 事件回调和 GUI 控件的 `onClick/onKeyPressed` 里把动作封装成 `UserInput(UserInputId, payload)` 压入 `inputQueue`（如 `RECT_SELECTION`、`TILE_CLICK`、`CREATURE_DRAG_DROP`、`TEAM_DRAG_DROP`、`WORKSHOP_ADD` 等，`window_view.cpp:146,183,196,1041-1150`）；`Game::updateInput` 非回合制时循环 `view->getAction()` 直到 `IDLE` 并调用 `playerControl->processInput(view, input)`（`game.cpp:328-349`、`window_view.cpp:1158-1166`）。回合制时输入由 `PlayerControl::getMove` 直接在 `Creature::makeMove` 中通过 `View` 的阻塞询问获取（如 `chooseDirection` 使用 `SyncQueue` 返回队列 + `TempClockPause`，`window_view.cpp:624-640`）。
- 快照：`PlayerControl` 实现 `CreatureView::getViewIndex(Vec2, ViewIndex&)`，把 `Square/Furniture/物品/生物` 的 `ViewObject` 按 `ViewLayer` 合成到 `ViewIndex`，并叠加天气/光照（`nightAmount`）、战争迷雾记忆（`mergeFromMemory`）、领地块高亮（`CLICKABLE_FURNITURE/CLICKED_FURNITURE/CREATURE_DROP/INSUFFICIENT_LIGHT/PRISON_NOT_CLOSED/PIGSTY_NOT_CLOSED`）与拖动高亮（`player_control.cpp` `getViewIndex`、`map_gui.cpp:1432-1450`）。
- 渲染：`WindowView::drawMap()` 调 `getAllGuiElems()` 中所有 `GuiElem::render(renderer)`（`window_view.cpp:591-604`），`MapGui::render` 再调 `renderMapObjects`；`Renderer` 把 sprite 延迟到 `drawAndClearBuffer()`（`window_view.cpp:608-622`、`renderer.cpp:837-855`）。`PlayerControl::render(View*)` 负责触发首次教程提示、消息与 `updateView`（`player_control.cpp:399-440`）；实时渲染被 `Game::considerRealTimeRender` 以 10ms 节流（`game.cpp:411-419`）。

### 10.2 发现 2：UI 是数据脚本 + 代码回调的“声明式布局”，调试/作弊入口也在其中

- `ScriptedUI` 把 `data_free/ui/<name>.txt` 解析为 `ScriptedUIData` 树（Record/List/Callback/…），`ScriptedUIInterface` 的 `render/getSize/onClick/onScroll/onKeypressed` 由 `REGISTER_SCRIPTED_UI` 注册的类实现（`scripted_ui.h:27-70`）。调用方只给一个 `Record` 填数据与回调，例如主菜单 `view->scriptedUI("main_menu", data, uiState)`（`main_loop.cpp:1015-1047`）、退出菜单 `exit_menu`（`game.cpp:490-521`）、`multi_choice/yesOrNoPrompt/presentText`（`view.cpp`）。
- 调试/作弊：当 `debug_options`（`appconfig-dev.txt` / `appconfig.txt`）为真时，`WindowView::keyboardAction` 响应 F10 `APPLY_EFFECT`（弹出文本输入框直接输入 Effect 字符串）、F11 `CREATE_ITEM`、F12 `SUMMON_ENEMY`、F9 `CHEAT_ATTRIBUTES`（`window_view.cpp:1117-1134`、`user_input.h:41,103-105`），这些 `UserInputId` 在 `PlayerControl::processInput` 中被解释为直接构造 `Effect`/`ItemType`/`CreatureFactory`。这是“最小侵入加新玩法/上帝能力”的现成通道（见 §15 第 10 题）。
- 其它诊断：`--run_tests`、`--worldgen_test N --worldgen_maps`、`--battle_level/--battle_enemy/--battle_rounds`、`--gen_z_levels`、`--export_translatable_strings`、`--translate_sentences`、`--layout_name/--layout_size`、`--new_game/--quick_game`（`main.cpp:124-170`）；`bugReportSave` 在游戏内“report bug”按钮触发：调用 `saveGame` 写临时存档并上传（含截图 `dungeonScreenshot`，`window_view.cpp:956-1000`、`main_loop.cpp:246-255`）。`Renderer::startMonkey()` 是自动乱点测试模式（`renderer.cpp:998-1000`）。

### 10.3 发现 3：网络/在线能力全部是异步 HTTP 或 Steam Workshop，没有多人同步

- `FileSharing`（`file_sharing.h:12-100`）构造参数含 `uploadUrl`（`appconfig.txt` 的 `http://keeperrl.com/~retired/37`）、`modVersion`、`saveVersion`、`Options`、`installId`；通过 `CURL` 或 Steam（`steam_ugc.cpp` / `steam_client.cpp`）实现：`uploadSite/downloadSite/listSites`（退休地牢）、`getOnlineMods/downloadMod/uploadMod`（mod）、`getBoardMessages/uploadBoardMessage`（留言板）、`uploadBugReport`、`uploadGameEvent`（分析埋点）、`getPersonalMessage`。`uploadLoop` 是 `AsyncLoop` 后台线程消费 `SyncQueue<function<void()>>`（`file_sharing.h:68-71`）。
- 埋点：`Game::tick` 在 `turnEvents = {0,10,50,100,300,500,1000,2000,…}` 到达时调用 `uploadEvent("campaignStarted"/"turn", …)`（`game.cpp:91-93`、`game.cpp:463-479`）；`addAnalytics` 收集 `retired_villains/biome/alliance/gameAbandoned` 等；是否上传由 `OptionId::GAME_EVENTS`/`ONLINE` 控制（`options.cpp:34-35` 默认均为 1）。
- 服务器端只有 `server/*.php`（`upload_scores.php`、`upload_site.php`、`get_sites.php`、`get_messages.php`、`highscores.php`、`game_event.php`、`upload_scores.html`）与 `tables_alpha19.sql`——一个纯 PHP + 数据库的文件/榜单/留言服务，不运行游戏逻辑。`highscores.cpp:22-40` 的 `Highscores` 用 `CompressedOutput` 存本地高分。`unlocks.cpp:17-28` 同理保存解锁/成就进度到 `userPath/unlocks.txt`。
- **没有**多端同步、预测回滚、锁步或回放文件：`Save`/`Load` 是唯一状态持久化；`Replay` 无实现；`Random` 状态不入档（见 §8.1）。所有“异步世界交互”都靠文件（`.sit`/`.cam`）或服务器列表完成。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 每条：机制 — 为什么 — 落地要点 — 来源锚点 — 适配代价。分组：**Must**（强烈建议第一版就做）、**Should**（第二版/规模上来后）、**Nice**（特定需求）。

### Must

1. **按行动时刻分桶的事件队列 + 整数标签时间**
   - 为什么：实时/回合制/变速/额外行动共用一套写法和存档；避免“固定 60Hz 全量 update”的浪费。
   - 落地：`TimeKey = int64 逻辑 tick`；`map<TimeKey, Bucket>` 按 `(tick, extraFlag)` 排序；每实体 `nextActionTick`；`step` 由真实帧时间 × 速度换算并 clamp 到 1；整数时间避免浮点漂移。
   - 锚点：`time_queue.h:35-85`、`time_queue.cpp:195-237`、`main_loop.cpp:291-320`。
   - 代价：低。需要给“每 N tick 的慢系统”单独挂整 tick 边界（对应 `Game::tick`/`Model::tick`）。

2. **稀疏格网 + 版本号脏表**
   - 为什么：大量未修改格、每回合清缓存、可存档的小体积。
   - 落地：`SparseGrid<T>{ vector<optional<T>> cells; T defaultVal; }` 或 `Table<unique_ptr<T>>` + 共享只读默认；`DirtyTable<T>{ Table<T> val; Table<int> dirty; int counter; }`，`clear()` 只 `++counter`。
   - 锚点：`square_array.h:8-37`、`util.h:1023-1055`、`shortest_path.cpp:34-57`。
   - 代价：低；注意 `getNumTotalSquares()` 口径（`square_array.h:33-35` 实际返回修改数）。

3. **数据驱动内容层 + “文本配置/二进制存档同构”的序列化**
   - 为什么：Mod、快速迭代、避免两套 schema 漂移；错误可定位。
   - 落地：C++ struct 手写 `serialize(Archive&, version)`；`TextArchive` 带行列号、`#` 注释、`Def…End` 宏、`inherit/append`；`readObject` 按目录顺序叠加；加载后 `KeyVerifier` 校验引用并做跨表检查。
   - 锚点：`pretty_archive.cpp:130-290,378-436`、`content_factory.cpp:329-470`、`game_config.h:56-66`。
   - 代价：中。需要自己写约 500 行文本 archive（参考 `pretty_archive.*`），并接受“mod 只能配置既有结构体”。

4. **效用行为栈（每回合评分）+ 惰性任务池（跨回合对象）双层 AI**
   - 为什么：Roguelike 生物多、行为可叠加、任务需要跨回合推进且可存档。
   - 落地：`Behaviour{ getMove()->ScoredAction{score, fn}; itemValue(item); }`，权重必须降序并实现支配剪枝；`Task{ getMove(actor); canPerform; isDone; }`，`TaskMap` 用生物↔任务、位置→任务、活动→任务三层索引；活动到任务用 `generate(actor, activity)` 惰性工厂。
   - 锚点：`monster_ai.cpp:1224-1262`、`monster_ai.cpp:811-1108`、`task_map.cpp:64-123`、`task.cpp:166-2028`。
   - 代价：中；需要团队约束（权重排序 `CHECK`、TaskMap 索引一致性）。

5. **按移动剖面惰性维护的连通分量（Sectors）作为寻路/可达性前置索引**
   - 为什么：WorldBox 的陆军/海军/飞行/架桥/挖洞等多通行剖面若每次寻路现场 BFS 代价大；扇区还能复用为房间/领地/隔离判定。
   - 落地：`MovementProfile = bitset<traits>`；每 `(Level, Profile)` 一个 `unordered_map/CellId → SectorId` + 每扇区位置集；`add/remove` 增量并检测分裂；格子变化时广播“MovementChanged”。
   - 锚点：`sectors.h:15-56`、`sectors.cpp:38-135,198-209`、`level.cpp:661-676`、`position.cpp:1062-1077`。
   - 代价：中；务必用 32 位 SectorId、避免全局暂存表以便未来并行。

6. **带“改造代价”的加权寻路 + 视线/光照模型**
   - 为什么：寻路要体现打墙/架桥/绕人的玩法权衡；Roguelike 需要 FOV 与光照阈值。
   - 落地：`entryCost(cell)`（空地 1/有单位 5/拆墙 1+强度/10/架桥 10/∞）；`getSectors` 剪枝；远距离用误差启发式（乘 2、加道路/传送网络距离），近距精确；FOV 用 `bitset<(2R+1)^2>` 每观察点缓存 + 格子变动失效。
   - 锚点：`position.cpp:1158-1170`、`shortest_path.cpp:259-302`、`field_of_view.cpp:88-142`、`vision.cpp:12-27`。
   - 代价：低-中。

7. **事件总线 + 可序列化事件变体作为跨系统唯一通信方式**
   - 为什么：死亡/偷窃/拆墙/警报影响士气、任务、触发器、UI 与统计；避免互相直接调用导致的网格状依赖。
   - 落地：`variant<Event…>` + `EventBus`（监听者弱引用，同步分发）；事件字段只放 ID/位置/指针（指针由序列化器恢复）；系统在 `onEvent` 用 `visit` 全覆盖（未知分支打日志，不要静默）。
   - 锚点：`game_event.h:143-172`、`event_generator.cpp:5-8`、`event_listener.h:8-46`、`collective.cpp:763-860`。
   - 代价：低-中；注意重入（事件处理里可能触发死亡/新事件）。

### Should

8. **`Faction = 共享数据 + 可替换 Control 策略`（玩家与 AI 同一套阵营代码）**
   - 锚点：`collective.h:55-350`、`collective_control.h`、`player_control.h:68-90`、`village_control.h:20-75`、`collective_config.h:60-133`。
   - 落地：`Faction{Territory, Economy, BuildQueue, TaskPool, Technology, Teams}` + `FactionControl` 接口；玩家控制与 AI 控制只提供“本 tick 派什么任务/是否开战/是否接移民”。代价：设计成本高，但避免两套规则长期分叉。
9. **触发器概率生态（无中央导演）**
   - 锚点：`attack_trigger.h:41-72`、`village_behaviour.cpp:73-256`、`village_control.cpp:413-462`、`game.cpp:901-923`。
   - 落地：每派系一组 `Trigger`（Power/Victims/Resource/Stolen/Proximity/Timer/…），`getAttackProbability = max(triggerValue)`，按 `updateFreq` 放大抽样；组队受 `minTeamSize` 与 `minPopulation` 约束；`AggressionLevel` 只加/删触发器。
10. **生产/建造的“计划–任务–债务”闭环**
    - 锚点：`collective.cpp:1328-1343`、`construction_map.h:24-72`、`workshops.cpp:22-133`、`task.cpp:113-252`。
    - 落地：`ConstructionMap{Plans, Built, Debt}`；下达计划即扣资源（记负债务），任务完成时落地家具；取消/销毁时回滚；每 tick `checkDebtConsistency()` 断言。
11. **退休/快照式 UGC 世界**
    - 锚点：`game.cpp:270-322`、`main_loop.cpp:160-189,1284-1343`、`campaign_builder.cpp:201-235`。
    - 落地：只序列化主站点模型 + 内容 schema；`RetiredModelInfo{model, contentFactory}` 存 `.sit`；版本不兼容就丢弃；服务端仅存文件与元数据。
12. **模型内五阶段 tick 顺序 + 每帧时间预算**
    - 锚点：`model.cpp:143-163`、`game.cpp:427-441`、`main_loop.cpp:322`。
    - 落地：固定顺序 `creatures.tick → levels.tick → factions.tick → rebuild derived table → external events`；每帧对当前模型设 `deadline=now+20ms`，避免怪物多时卡死。

### Nice

13. **Effect/Predicate 变体 DSL 作为“神力/事件/祝福”规则层**
    - 锚点：`effect_type.h:435-543`、`effect.h:34-63`、`creature_predicate.h:24-120`、`buff_info.h:28-55`。
    - 落地：`Effect = variant<Damage, Heal, Summon, Lasting, Area, Filter, Chain, Chance, Message, ModifyAttr, SpawnFurniture…>` + `Predicate`；数据表写组合树；执行器提供 `apply(Pos, caster)`/`applyToCreature`、`isOffensive/scale/getColor` 供 AI/UI 用。
14. **布局生成器组合子 DSL + 预设位图布局**
    - 锚点：`layout_generator.h:111-150`、`layout_generator.cpp:56-403`、`content_factory.cpp:228-262`、`level_maker.cpp:2868-2986`。
    - 落地：`LayoutNode = Set/Filter/Margins/Split/Place/NoiseMap/Connect/Repeat`；预置建筑用 PNG 调色板；生成失败抛 `GenerationFailed` 重试。
15. **数据驱动 UI 脚本**
    - 锚点：`scripted_ui.h:27-70`、`data_free/ui/exit_menu.txt`、`game.cpp:490-521`。
    - 落地：UI 定义文本化（布局/图标/文本），回调由代码注入；Mod 可改布局文本。
16. **视图快照接口（`getViewIndex`）与按纹理分批渲染**
    - 锚点：`creature_view.h:35-75`、`map_gui.cpp:1432-1456,1508-1560`、`renderer.cpp:32-93`。
    - 落地：每格 `ViewIndex`（按层 `ViewObject`）+ 脏标记 + 1 秒兜底刷新；精灵按纹理分批画；逻辑坐标整数格 + 插值动画。
17. **构建期/启动期一致性门禁**
    - 锚点：`check_serial.sh`、`content_factory.cpp:150-185,298-327`、`main_loop.cpp:926-948`。
    - 落地：配置加载后做引用/范围/深度覆盖校验；序列化字段集 diff 进 CI；`--run_tests`、`--worldgen_test` 批量回归。

## 12. 避坑、失败教训与未竟之处

### 12.1 真实证据的坏味道

1. **扁平根目录 + 巨型文件**：248 个 `.cpp` 全在根目录；`gui_builder.cpp` 5392 行、`player_control.cpp` 4033 行、`gui_elem.cpp` 3393 行、`level_maker.cpp` 3331 行、`creature.cpp` 3061 行、`effect.cpp` 2999 行、`task.cpp` 2118 行、`collective.cpp` 1861 行。没有命名空间/目录边界，编译与代码导航成本高；[归纳] 这是 12 年快速迭代、单作者习惯的直接结果，自研项目第一天就应按 `sim/ worldgen/ render/ content/ net/` 分目录。
2. **god class**：`Collective`（351 行头、1861 行实现、60+ 公有方法）同时管领地、任务、建造、生产、科技、移民、装备、队伍、监狱、士气、舞蹈、自动机、附魔；`PlayerControl`（4033 行）同时管输入、HUD、选区、建造、装备、外交、教程；`Creature`（3061 行）同时管属性、装备、Buff、AI 调用、死亡、随从、决斗、命匣。任何改动都可能触碰不相关行为。
3. **全局可变状态**：`RandomGen Random` 单例（`util.h:888`）按 `time(nullptr)` 播种（`main.cpp:354`）且状态不入档；文件级静态 `distanceTable`/`navigationCostCache`（`shortest_path.cpp:56-57`）、`bfsTable`（`sectors.cpp:98`）、`Level::progressMeter`（`level.cpp:87`）；`TribeId::switchForSerialization` 全局切换（`tribe.h:64-67`、`main_loop.cpp:160-168`）；`Collective::blockingTasks` 无。它们让并行化、重入与确定性回放几乎不可能。
4. **注释掉的代码与“暂时禁用”**：`Level::getPhylacteries()` 主体 30+ 行被 `/* ... */` 注释并直接 `return ret;`（`level.cpp` 文件尾部）；`Game::initializeModels` 注释 `//c->tick(); Ticking crashes if it's a player and it dies. It was most likely only an optimization`（`game.cpp:361`）；`AttackCreatures::getNextCreature` 的可见性判断被 `// Temporarily disabled...`（`task.cpp:807`、`task.cpp:930`）；`testTimeQueue()` 整段断言被注释（`test.cpp:59-82`）；`effect.cpp` 等亦有若干 `TODO`。这类注释说明“当时有问题但没修”，接手者应把它当缺陷而非设计。
5. **未使用的声明与死分支**：`creature.cpp:1765` `const double hitPenalty = 0.95;` 从未使用；`VillageControl::update` 的 `for (auto team : teams.getAll()) { for (...) { if (...) { cancel; break; } } return; }`——`return` 写在 `for` 第一轮内（`village_control.cpp:433-440`），只清理第一个队伍；`Sectors::getDisjoint` 的 `lastNeighbor` 逻辑只在无邻居时提前返回；`Level::getNumTotalSquares()` 名不副实（`square_array.h:33-35`）。
6. **硬编码规则散落在逻辑中**：玩家退休后的 `VillageBehaviour` 完全写死在 `game.cpp:280-291`；`DEMON_DEN` 特判（`village_control.cpp:441-447`）；`VillageBehaviour` 所有概率上界写死在 `village_behaviour.cpp:176-187`；`prodMult = 0.15`（`workshops.cpp:77`）；`sightRange=100` 与 `FOV=30` 两套（`level.h:173`、`field_of_view.h:33`）。mod 无法调整这些。
7. **性能陷阱（带条件）**：
   - `TimeQueue::contains()` 与 `removeCreature()` 线性扫描 `creatures`（`time_queue.cpp:165-185`）——生物数 > 1000 且频繁 `addCreature/landCreature` 时是热点。
   - `TaskMap::getClosestTask()` 对每个活动线性扫描任务并逐个 `canNavigateToOrNeighbor`（`task_map.cpp:64-123`）——仆从/任务数上升时 O(活动×任务×可达性)。
   - `Position::updateConnectivity()` 对所有 `MovementType` 逐个 `add/remove`（`position.cpp:1062-1077`）——每拆一堵墙、每跨一次气体阈值触发；`MovementType` 组合多时放大。
   - `Model::tick` 每 tick `timeQueue->getAllCreatures()`（返回新 `vector`，`time_queue.cpp:187-189`）与 `Level::tick` 每 tick `getAllPositions()`（构造 `vector<Position>`，`level.cpp:561-566`）——大地图/多生物时分配压力大。
   - `Collective::tick` 每 40 tick `getAllItems(ItemIndex::MINION_EQUIPMENT, true)`（`collective.cpp:653-658`）——物品多时全量扫描。
   - `TileGas::tick` 每次对 8 邻域构造 `pos.neighbors8(Random)`（`tile_gas.cpp:68-78`）——大面积持续毒气/烟雾会热。
   - 所有寻路共用静态表与全局 `Random`——任何并行化都会先踩数据竞争。
8. **读档/版本迁移的脆弱性**：`isCompatible` 只认同主版本（`main_loop.cpp:96-98`），每个 Alpha 迭代都换 `save_version`；`serialize()` 内用 `if (version == N)` 手写迁移（`game.cpp:56-60`、`level.cpp:61-64`）；`TribeId::switchForSerialization` 是读退休模型前的全局切换 hack；`check_serial.sh` 只比字段名集合（顺序/类型/条件分支不查）。自研项目应把“存档迁移”做成显式 `migrate_vN_to_vN+1(doc)` 链，并为关键结构保留更长的兼容周期。
9. **随机性/回放不可复现**：`Random` 不序列化、按时间播种（`main.cpp:354`），`fx_manager.cpp:127` 注释 `// TODO: save random state properly?`。若要做“确定性回放/多人同步”，必须把 RNG 状态纳入存档并把所有随机数调用集中到一个可序列化 RNG。
10. **网络信任与明文 URL**：`appconfig.txt` 的 `upload_url` 与 `main.cpp:521` 的 `bugreportSharing("http://retired.keeperrl.com/~bugreports", …)` 都是明文 HTTP；上传内容（退休地牢/Mod/截图）在服务器端的校验未审；`FileSharing` 有 `// TODO: thread safety`（`file_sharing.cpp:439`）。这只是单人异步功能，不能当安全设计参考。
11. **测试腐化与单测盲区**：`testAll()` 是手写列表（`test.cpp:1298` 起），`testTimeQueue` 被注释；`worldgen_test`/`battle_*` 是统计式/无断言回归；没有覆盖 `VillageBehaviour` 概率、`TaskMap` 一致性（仅 `CHECK`）、渲染/输入路径的自动化测试。
12. **文档与代码脱节**：`README.md` 的编译器/依赖版本（gcc-4.8.2、Ubuntu 14.4）与 `CMakeLists.txt`/`Makefile` 中的本机路径（`/home/michal/keeperrl/extern/steamworks/...`、`/home/michal/Downloads/osxcross/...`）表明构建说明长期未整理；`fx_factory.cpp`/`fx_curve.cpp` 等文件保留波兰语 TODO（如 `fx_curve.cpp:10` “TODO: to chyba nie jest poprawne”）。

### 12.2 “不要照抄”清单

- 不要照抄扁平 250 文件根目录与 3000–5000 行单文件；不要照抄 `PlayerControl` 把 HUD/输入/建造/装备/外交塞在一类。
- 不要照抄全局 `Random` 单例 + 静态暂存表；不要照抄“不序列化 RNG 状态”。
- 不要照抄“把规则写死进 `Game::prepareSiteRetirement` / `VillageBehaviour` 常量”；应进数据表。
- 不要照抄 `// Temporarily disabled` 式的禁用与注释掉的测试；应删代码或写 issue/断言。
- 不要照抄 `TribeId::switchForSerialization` 这类全局状态 hack 来迁移存档。
- 不要照抄“只按字段名集合检查序列化”的门禁作为唯一保护；至少加编译期 `static_assert` 或代码生成/反射，或在测试里做一次全字段往返（round-trip）测试。

## 13. 关键源码导读路径

1. `main.cpp:254-560` — `keeperMain`：命令行、数据目录、`Random.init`、音频线程、`Renderer/WindowView/MainLoop` 的装配。
2. `main_loop.cpp:273-354` — `MainLoop::playGame`：帧循环、step 换算、暂停动画余数、退出/自动存档；再看 `main_loop.cpp:96-98,135-189,215-241` 的存档/退休。
3. `game.cpp:388-485` — `Game::update`/`updateModel`/`increaseTime`/`tick`：全局时间与 active 阵营。
4. `model.cpp:116-163` — `Model::update` 与 `Model::tick` 的五阶段顺序；`model.cpp:76-90` 退休清理。
5. `time_queue.h:35-85`、`time_queue.cpp:117-237` — 时间桶、玩家优先、`extraTurn` 半回合、`getNextCreature`。
6. `level.h:160-234`、`level.cpp:237-271,455-609,661-676` — 关卡字段、光照/可见性、移动与 tick、扇区。
7. `square_array.h:8-37`、`util.h:896-1055` — 稀疏格与 `Table/DirtyTable` 布局。
8. `position.cpp:1062-1077,1158-1170` — 连通性增量更新与寻路代价。
9. `shortest_path.cpp:31-187,259-302` — 误差启发式、反向受限搜索、静态距离表。
10. `field_of_view.h:20-62`、`field_of_view.cpp:58-142` — 四象限 FOV 与缓存失效。
11. `sectors.cpp:38-135,198-209` — 扇区并查集增删与分裂检测。
12. `creature.cpp:390-430,588-608,1167-1278,1389-1438,1708-1815,2033-2090` — 时间/行动/属性/经验/tick/伤害/死亡。
13. `creature_attributes.h:64-189`、`buff_info.h:28-55`、`body.cpp:835-920` — 属性模板、数据 Buff、身体伤势与恢复。
14. `monster_ai.cpp:811-1108,1224-1262,1275-1390` — `ByCollective` 首命链、效用评分剪枝、`MonsterAIFactory`。
15. `task_map.cpp:39-123,131-168`、`task.h:52-137`、`task.cpp:166-252,748-963,1899-1953` — 任务池索引、施工/探索/偷窃/营地/盟军任务。
16. `collective.cpp:327-337,515-660,763-860,1328-1372` — 活动锁定、阵营 tick 周期、事件处理、施工任务生成与危险延迟。
17. `village_behaviour.cpp:73-256`、`village_control.cpp:185-310,380-462` — 触发器概率、组队、突袭/伏击/同盟。
18. `campaign_builder.cpp:68-91,144-249,292-412`、`level_maker.cpp:2868-2986`、`layout_generator.cpp:56-403` — 世界地图、反派放置、地表管线、随机布局 DSL。
19. `content_factory.cpp:228-266,329-492`、`game_config.h:51-66`、`pretty_archive.cpp:130-290,378-436`、`check_serial.sh` — 数据加载、PNG 布局、文本 DSL、构建期门禁。
20. `renderer.cpp:32-93,726-746,837-855`、`map_gui.cpp:1432-1456,1508-1560,1134-1198`、`window_view.cpp:575-622,1168-1175` — 批量渲染、每格视图缓存、帧刷新与速度档。
21. `game_event.h:143-172`、`event_generator.cpp:5-17`、`event_listener.h:8-46` — 事件变体与同步总线。
22. `external_enemies.cpp:25-129`、`attack_trigger.h:41-72`、`game.cpp:901-923` — 无尽波次与联盟总攻。

## 14. 局限与未验证项

- **未编译/未运行**：只读分析；所有性能判断来自源码结构（循环、容器、注释），没有实测帧耗时/内存数据。`CMakeLists.txt` 含开发者本机路径与 Steamworks 依赖，能否在当前环境构建未验证。
- **未精读的大文件**：`effect.cpp`(2999)、`fx_*`(约 3000+)、`gui_builder.cpp`(5392)、`gui_elem.cpp`(3393)、`scripted_ui.cpp`(1397)、`body.cpp`(1083)、`position.cpp`(1374) 只做分段/检索；`effect.cpp` 里各效果的具体数值与边界未逐条核实。
- **未审服务器/Steam 代码**：`server/*.php`、`steam_ugc.cpp`、`file_sharing.cpp` 只读头文件与关键调用点；上传校验、鉴权、数据库表（`tables_alpha19.sql`）未分析。
- **git 历史缺失**：仓库只有 1 个压缩提交，无法验证哪些设计是“演化/被否/重构”的产物；`Remove after alpha 27`、`Save version 8104` 等只能说明存在版本化迭代，不能给出时间线。
- **付费数据缺失**：`data/` 不在仓库，地图布局/贴图/音乐总数与最终内容平衡无法评估；`data_free` 的统计仅代表开源部分。
- **推断项**：如 `getGameSpeed` 与 `Intervalometer` 配合下“每秒可见时间单位”的换算、`Collective` 与 `Level` 之间“领地重建成本随地图尺寸”的量级、`TaskMap::getClosestTask` 的最坏复杂度上界，均为基于代码的 `[推断]`，未经 profiling 验证。
- **文档不一致**：`README.md` 的编译说明过期；`Sectors::getDisjoint` 的 `lastNeighbor` 等细节逻辑只做了静态阅读；`test.cpp` 有被注释的用例，`testAll()` 实际通过率未运行确认。
- **数据文件抽样为主**：`creatures.txt`/`enemies.txt`/`items.txt`/`furniture.txt` 只读了开头与典型条目；`grep -c '^"'` 的计数是顶层定义数，不等于继承后实际可生成条目数。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`main()` → `keeperMain(flags)`（`main.cpp:254`）：解析命令行/数据目录（`main.cpp:283-290`）、`Random.init(int(time(nullptr)))`（`main.cpp:354`）、`Renderer` 构造并 `initOpenGL`（`renderer.cpp:700-718`）、`GuiFactory/TileSet/WindowView` 创建（`main.cpp:505-533`）、`MainLoop` 构造（`main.cpp:525-527`）→ `MainLoop::start(true)`（`main_loop.cpp:1001`）：播放开场视频、创建 vanilla 内容、用 `view->scriptedUI("main_menu", …)` 循环；用户点“play” → `loadOrNewGame()`（`main_loop.cpp:1390`）→ 读档 `loadGame()` 或 `prepareCampaign()`（`main_loop.cpp:449`：`createContentFactory` → `CampaignBuilder::prepareCampaign` → `prepareCampaignModels` → `Game::campaignGame`，`game.cpp:156`）→ `playGame(std::move(game), true, false)`（`main_loop.cpp:273`）：`game->initialize(...)` → `game->initializeModels(meter)`（`game.cpp:354`，对非当前模型先跑 `updateModel`）→ `while(1)` 中首次 `game->update(step, now+20ms)`（`game.cpp:388`）→ `Game::tick(GlobalTime)`（首次 `lastTick` 为空时设为当前 `currentTime` 再 `tick`）→ `updateModel(currentModel, …)` → `Model::update` 从 `TimeQueue` 取首个生物并 `while totalTime > lastTick` 补 `Model::tick` → 生物 `makeMove()` → 帧尾 `view->refreshView()` → `WindowView::refreshScreen` → `MapGui::render` → `Renderer::drawAndClearBuffer`。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
`Game::tick`（`game.cpp:462-485`）：(a) 处理到期的 `turnEvents`（上报 `campaignStarted`/`turn`）；(b) `updateSunlightMovement()`：`SunlightInfo` 状态变化 → 每模型 `updateSunlightMovement()`（清受阳光影响的 `sectors`）→ `PlayerControl::onSunlightVisibilityChanged()`；(c) 对每个 `isVillainActive` 的 `Collective` 调 `update(col->getModel() == getCurrentModel())`：`updateTeamExperience()` → 升级 Keeper 视图 → `control->update(currentlyActive)` →（player 且 `hasImmigrantion`）`immigration->update()`；(d) `considerAllianceAttack()`。`Model::tick`（`model.cpp:143-163`）：全部 `Creature::tick()`（永久 Buff 入列、命匣、私敌过期、`vision->update`、`equipment->tick`、`tickCompanions`、按 `ENUM_ALL(LastingEffect)` 超时/`tick`、`processBuffs`、`updateViewObject`、`Body::tick`、坐骑 tick）→ 全部 `Level::tick()`（`tickingSquares` → `tickingFurniture`（概率缓存）→ `burningFurniture` → `addedWildlife` 过滤与 1/50 生成 → 上层 Z 层 ROOF 补全）→ 全部 `Collective::tick()`（边界、叛乱、守卫、晋升、`control->tick`、`zones/taskMap` tick、警告/敌人位置/抓取/装备的抽样、`updateConstructions`、工坊 `updateState`、自动机、坐骑分配）→ 重建 `territory` 表 → `externalEnemies->update()` → `stairNavigation.clear()`。依赖：生物先于 Level（时限效果可改格子/死亡）；Collective 在 Level 后（可用本 tick 变化的格子）；领地重建最后（用本 tick 的 claim）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新物种/NPC**：在 `data_free/game_config/creatures.txt` 加 `"ID" {…}`（`viewId`、`body`、`attr`、`permanentEffects`、`aiType`、`spellSchools/spells`、`inventory`、`maxLevelIncrease` 等；可用 `inherit`/`Def` 宏，`creatures.txt:1-120`），并确保 `viewId` 在 `tiles.txt` 定义、所需 `CreatureId`/`SpellId`/`Item` 存在（`KeyVerifier` 在加载后校验）；若放进某村庄/敌人组，改 `enemies.txt` 或 `immigration.txt`/`keeper_creatures.txt`/`build_menu` 引用；若需新 AI 模板则改 `MonsterAIFactory`（C++）。
- **新建筑/家具**：`furniture.txt` 加定义（层、`tickType`、`usageType`、`storageIds`、`maxTraining`、`workshopSpeedBoost` 等），在 `build_menu.txt` 加 `BuildInfo`（成本/前置科技/高亮），必要在 `technology.txt` 加科技，在 `furniture_lists.txt`/`item_lists.txt` 引用；`data_free/game_config/workshops_menu.txt`/`workshop_info.txt` 决定工坊产出。若要让仆从使用，把家具类型映射进 `MinionActivity`（`minion_activity.cpp` 的 `MinionActivities` 构造，`minion_activity.cpp:196-220`）并可能新增 `MinionActivity` 枚举值（`minion_activity.h:8-42`）与 `CollectiveConfig::getActivityInfo` 分支。
- **新物品**：`items.txt`（`ItemAttributes`）、`item_lists.txt`（生成列表/概率），可选 `equipment_groups.txt`、`workshops_menu.txt` 的 `WorkshopItemCfg`（`cost/work/tech/requireIngredient`）。
- **新法术/Buff**：`spells.txt`（`effect` 直接写 Effect DSL，`cooldown`/`range`/`targetSelf`，`upgrade` 成链）、`buffs.txt`（`startEffect/tickEffect/endEffect`）、`spell_schools.txt`/`attributes.txt`（新属性需 `attrInfo`，`isAttackAttr` 决定是否参与 `getBestAttack`）。
- **新事件/效果/触发器（改 C++）**：事件加到 `game_event.h` 的 `VARIANT_TYPES_LIST`（如 `X(NewEvent, 24)`，`game_event.h:143-172`），在产生处 `game->addEvent(EventInfo::NewEvent{...})`，在 `Collective::onEvent`/`PlayerControl::onEvent` 等 `visit` 中处理；效果加到 `effect_type.h` 的 `EFFECT_TYPES_LIST`（`effect_type.h:435-543`）并实现结构体、`effect.cpp` 的 `apply` 与 `serialize`；触发器加到 `attack_trigger.h` 的 `ATTACK_TRIGGERS_LIST`（`attack_trigger.h:41-55`）并在 `VillageBehaviour::getTriggerValue` 加分支。新增后运行 `check_serial.sh` 校验 `SERIAL/HASH`。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
`Creature::tick()` 中 `vision->update(this, time)` 更新视野类型/夜视（`creature.cpp:1411`、`vision.cpp:18-27`）→ `makeMove()` 再 `vision->update` 后调控制器（`creature.cpp:588-608`）→ `MonsterAI::makeMove()` 调各 `Behaviour::getMove()`（`monster_ai.cpp:1224-1262`）→ 仆从进入 `ByCollective::getMove()` 首命链（装备→战斗→骑乘→跟队长→priorityTask→警报→normalTask→新装备任务→新标准任务，`monster_ai.cpp:1081-1096`）→ `TaskMap::getClosestTask` 选任务（距离/优先级/可达/冷却，`task_map.cpp:64-123`）或 `MinionActivities::generate` 新生成（`minion_activity.cpp:261`）→ `Task::getMove`/`Creature::moveTowards` 触发 `LevelShortestPath` 寻路（`shortest_path.cpp:259`）→ `CreatureAction::perform` 执行 → `spendTime()` 推进时间（`creature.cpp:390`）→ 完成时 `Collective::onEvent`（如 `FurnitureRemoved`/`CreatureKilled`）或任务回调 `TaskCallback::onConstructed` 更新 `ConstructionMap`/资源/士气/触发器等 → `Level::placeCreature/setFurniture` 置 `renderUpdates`。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`PCreature`（`OwnerPointer<Creature>`）由 `TimeQueue::creatures`（`time_queue.cpp:38-41`）与 `Level::creatures`/`Collective::creatures` 等分别持有引用；`Creature` 有 `UniqueEntity<Id>`（`unique_entity.h`）。索引：`Level::creatureIds: EntitySet<Creature>`、`bucketMap: CreatureBucketMap`（矩形范围）；`TimeQueue::timeMap`（ID→ExtendedTime）；`Collective::byTrait`（`MinionTrait`→列表）与 `EntityMap<Creature, CurrentActivity>`；`TaskMap::taskByCreature/creatureByTask`；`Square::creature` 指针（格→生物）。查找：`Position::getCreature()` 走 `Square`；`Creature::getVisibleEnemies/getVisibleCreatures` 以 `(moveCounter, LevelId)` 缓存（`creature.h:451-453`）；`Game::getPlayerCreatures` 等为向量查找。销毁：`Creature::dieWithAttacker`（`creature.cpp:2033-2090`）→ 掉落/尸体/事件/部落回调 → `getLevel()->killCreature(this)` → `Level::eraseCreature`（`creatures.removeElement`, `unplaceCreature`, `creatureIds.erase`，`level.cpp:428-432`）→ `Model::killCreature` 把 `PCreature` 从 `TimeQueue` 移除（`time_queue.cpp:174-185`）并 `landCreature` 到 `cemetery`，或存入 `deadCreatures`（`model.cpp:359-366`）；`setController(DoNothingController)` 防止悬挂控制。`UniqueEntity::Id` 冲突通过 `offsetForSerialization` 在退休模型上处理。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路：`LevelShortestPath` → `ShortestPath` 从目标出发的 A*（二叉堆 `priority_queue`，每次弹出最小 `dist+length`）；`entryFun` 用 `Sectors` 做 O(1) 不可达剪枝、`getNavigationCost` 编码改造代价；`lengthFun` 是加权启发式（`2*min(dist8+0.01*distD, 到传送门距离和)`）；`mult != 0` 时先限定 `revShortestLimit=15` 再反向搜索并裁剪 `margin=15`；`DistanceTable` 版本号 O(1) 清零；`Creature::shortestPath` 缓存路径，`getNextMove` 弹栈式推进并在目标变化/`shortestPath.clear()` 时重算。空间查询：`bucketMap`（分桶矩形查询）、`Territory`（`PositionSet` + 扩展半径缓存）、`Sectors::getWholeSector/getLargest`、`PositionMap`（按 `LevelId` 的 `Table<heap_optional<T>>`）、`Level::getClosestLanding`（多源 BFS）。视野：`FieldOfView` 每观察点 61×61 bitset + `visibleTiles` 缓存，O(1) 查询，格子变化时失效周围 30 格内可见该格的缓存。复杂度：A* 最坏 O(V log V)，但因扇区/边界裁剪通常远小；`TaskMap::getClosestTask` 是 O(任务数 × 可达性检查)；`Sectors::remove` 最坏 O(扇区大小)。

**(7) 世界如何生成、随机性/种子如何管理？**
生成：`CampaignBuilder::prepareCampaign` 用 `getTerrain`（`LayoutGenerator` 生成世界地图 token：`blocked`/`viewId`/`BiomeId`）→ `Campaign(terrain, type, worldName, getExpIncrease(options))` → 选玩家起点 → `placeVillains` 分层放反派/盟友/退休站点 → 用户菜单重掷/调选项 → `CampaignSetup`。站点模型在 `MainLoop::prepareCampaignModels`（`main_loop.cpp:1284-1343`）中构建：`ModelBuilder::campaignSiteModel(...)`（`model_builder.cpp`）调 `LevelMaker::topLevel`/`getFullZLevel`/`upLevel` 等生成 `Level`；地表管线顺序见 §3.1；地下用 `getFullZLevel` → `underground()`（洞穴 `UniformBlob`、河/湖、水生物）→ 定居点/资源；Z 层由 `zlevels.txt` 与 `resources.txt` 按深度选择。随机性：全局 `RandomGen Random`（`util.h:888`），`main.cpp:354` 用 `int(time(nullptr))` 播种；生成过程中 `RandomLocations`、`MakerQueue`、`LayoutGenerator` 直接使用全局 `Random`；失败通过 `LevelGenException`/`failGen()` 传播，`Connector`/`Place` 内部有重试上限（`Connector` 30 次、`Place` 100000 次）；`--worldgen_test N` 可批量统计生成失败率（`main.cpp:369-379`）。`UpLevelMaker` 复用 `ground->mountainLevel` 保持上下层地形一致。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：`Game` 的 `models/models表/visited/localTime/baseModel/villainsByType/collectives/statistics/campaign/players/turnEvents/sunlightTimeOffset/allianceAttackPossible/contentFactory/enemyAggressionLevel/…`（`game.h:138-181`、`game.cpp:52-68`）；每个 `Model` 的全部 `levels/collectives/timeQueue/deadCreatures/currentTime/lastTick/stairNavigation/eventGenerator/externalEnemies/portals`（`model.cpp:66-72`）；每个 `Level` 的 `squares/landingSquares/tickingSquares/creatures/fieldOfView/sunlight/bucketMap/lightAmount/unavailable/swarmMaps/territory/furniture/covered/name/depth/wildlife/addedWildlife/mainDungeon`（`level.cpp:53-90`），**不存**派生数据 `renderUpdates`、`visibility`（加载重建）、`sectors`（`mutable` 非序列化，加载时建 `WALK`）、`navigationCostCache/distanceTable`；`Collective` 全部字段（`collective.cpp:59-72`）与 `Task`/`TaskMap`/`Workshops`/`Immigration`/`Technology` 等；`Creature` 的属性/装备/Buff/队伍/控制器栈/随从/生平等（`creature.h:360-480`）；`ContentFactory` 整个数据注册表与 `PrettyInputArchive` 解析出的内容（存档携带内容，支持退休模型/Mod）。一致性：加载后 `Level::serialize` 重建 `WALK` sectors 与 `updateTickingFurniture()`（`level.cpp:79-84`）；`FieldOfView::serialize` 重建 `visibility`（`field_of_view.cpp:22-26`）；`Game::serialize` 刷新 `sunlightInfo`（`game.cpp:63-64`）；`TaskMap::serialize` 合并/重建活动索引（`task_map.cpp:16-34`）；`Game::initializeModels` 为每个模型补 `localTime` 并预热 sectors。迁移：`CEREAL_CLASS_VERSION` + `serialize` 内 `version` 分支（`game.cpp:56-60`、`level.cpp:61-64`）+ `isCompatible` 主版本窗口 + `check_serial.sh` 门禁。**不一致点**：`Random` 状态不入档；`renderUpdates` 不存（加载后为全 `true` 可接受）；`FieldOfView::visibility` 首次查询懒重建；`TribeId::switchForSerialization` 在退休模型加载时做全局 ID 映射。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
候选瓶颈（按证据）：(a) 任务/AI 调度——`TaskMap::getClosestTask` 线性扫描 + 逐任务可达性检查（`task_map.cpp:64-123`），`MonsterAI::makeMove` 每生物每回合重新评分；作者用权重剪枝（`monster_ai.cpp:1234-1240`）、`getClosestTask` 的 priority 快速路径与 `canTransfer` 距离 ≤6 的局部抢夺、`TaskMap::tick` 维护 `canPerformByAnyone` 分组来缓解，但没有空间索引。(b) 地图变更——`Position::updateConnectivity` 对所有 `MovementType` 全量 `Sectors::add/remove`（`position.cpp:1062-1077`），每次拆墙/架桥/气体跨阈值；作者用“按需生成 sectors”减少剖面数，且 `Sectors` 用 `short` + 并查集避免全图重算。(c) 寻路——全图 A* 不可承受，采用误差启发式、反向 15 步、边距 15 裁剪、传送门项与 `DirtyTable` O(1) 重置（`shortest_path.cpp:31,56-57,283-300`），注释明确“suboptimal, but faster”。(d) 渲染——每帧重绘全部屏幕格太贵，采用 `ViewIndex` 每格缓存 + `needsRenderUpdate` + 1 秒兜底刷新（`map_gui.cpp:1550-1556`）+ 按纹理批处理 `deferredSprites`（`renderer.cpp:32-93`）。(e) 单线程——模拟完全单线程，靠 `Game::updateModel` 的 20ms 截止时间（`main_loop.cpp:322`、`game.cpp:440`）与 `step` 上限 1 保帧；`PROFILE/PROFILE_BLOCK`（`profiler.h`）与 `MEASURE` 用于定位；(f) 分配压力——`Model::tick` 每 tick 取 `getAllCreatures()` 返回的新 `vector`（`time_queue.cpp:187-189`）、`Level::getAllPositions()` 每次新建 `vector`（`level.cpp:561-566`），没有对象池；作者用稀疏格与版本号表减少重置成本，但没有解决每 tick 临时容器分配。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **零 C++ 改动**：新增 Effect 组合进现有数据——在 `buffs.txt`/`spells.txt`/`furniture.txt`/`tile_gas_types.txt` 里写 `Chain/Area/Filter/Chance/Summon/Lasting/IncreaseAttr/Message` 等组合（`effect_type.h:435-543`）；新物品/家具/生物走 `.txt`（`content_factory.cpp:329-470`）；新触发器数值走 `enemies.txt`/`campaign_villains.txt` 的 `VillageBehaviour` 字段（`village_behaviour.h:18-33`）；新随机布局走 `random_layouts.txt` 并挂到 `biome`/`world_maps`。
- **小 C++ 改动**：加一个 `UserInputId` 分支到 `PlayerControl::processInput`（`player_control.cpp:2667-…`、`user_input.h`）并复用 `WindowView` 的 `debugOptions` 快捷键（`window_view.cpp:1117-1134` 的 `APPLY_EFFECT/CREATE_ITEM/SUMMON_ENEMY/CHEAT_ATTRIBUTES` 已是现成“神力通道”）；加一个 `Effect` 变体到 `EFFECT_TYPES_LIST`（`effect_type.h:435-543`）；加一个 `GameEvent` 到 `game_event.h:143-172`；加一个 `MinionActivity`/`MinionActivityMap` 映射；加一个 `Task` 工厂到 `task.h:52-135` 并在 `MinionActivities::generate` 分派；在 `Game::tick`（`game.cpp:462-485`）加全局周期系统，在 `Game::updateInput`/`PlayerControl::processInput` 加按键与面板回调（`scripted_ui` 在 `data_free/ui/*.txt` 加按钮、在 `Game::exitAction` 式代码里注入回调）。
- **不建议**：直接在 `Creature::dieWithAttacker`/`Level::placeCreature`/`PlayerControl::getViewIndex` 里堆规则——这些是耦合热点（§7.4）。若要“上帝视角但可撤销/可回放”，还需先把 `Random` 入档并把全局静态暂存表改为可实例化对象（§8.1、§12.1）。
