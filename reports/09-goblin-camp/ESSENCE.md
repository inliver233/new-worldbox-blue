# 09-goblin-camp 精华提炼卡（ESSENCE）

> 每条格式：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。锚点均相对 `repos/09-goblin-camp/`。

### 精华 1：Job 前置链 + 显式预留 + 有界匈牙利匹配（本项目最值得抄的架构决策）

- **机制**：`Job` 携带 `std::vector<Task> tasks`、`std::list<weak_ptr<Job>> preReqs`、`weak_ptr<Job> parent`、`reservedEntities/reservedSpot/reservedContainer/reservedSpace/tool/attempts`（`Include/Goblin/Task/Job.hpp:45-160`）。复合流程（工坊生产、建筑建造）把“搬运原料/建材”拆成子作业（Pickup）挂到父作业 `PreReqs()`，前置全部 `Completed()` 后由 `JobManager::Update()` 每秒解冻并重新入队（`Source/Task/JobManager.cpp:172-214`；`Source/Mechanism/Construction.cpp:795-866`；`Source/Util/Game.cpp:133-243`）。每 tick 的 `AssignJobs` 按优先级分层，每类取最多 20 个作业与空闲 NPC 构造 `10000 - Distance(task.target, npc.pos)`（工具类别不符 `-2000`）矩阵，用 O(n³) 匈牙利算法最大权匹配（`Source/Task/JobManager.cpp:376-518`；`Source/Task/KuhnMunkres.cpp:19-147`）。
- **为什么有效/设计洞察**：把“宏观计划”与“微观执行”解耦成同一种 Job 数据；显式预留协议防止多工人抢同一物品或同一堆位；失败/取消统一在 `~Job()` 释放并由 `Fail()` 级联父作业（`Source/Task/Job.cpp:64-79, 221-225`）。任务前插（工具任务 5 步）与回滚靠 `addedTasksToCurrentJob` 计数（`Source/Entity/NPC.cpp:1656-1673, 228-236`）。
- **可迁移模式（伪代码）**：
  ```text
  AddJob(job):
    if !job.Attempt() or job.OutsideTerritory() or job.InvalidFireAllowance(): failList.push(job); return
    if job.PreReqsCompleted(): available[job.priority].push(job) else { job.paused = true; waiting.push(job) }
  each_tick: AssignJobs()  # 分层、≤20、10000-distance、工具-2000、匈牙利
  each_sec:  Update()      # 解冻前置完成者、清 Completed、清失效 toolJobs、处理 failList
  ```
- **适用边界与代价**：每 tick 只匹配 ≤20 个，作业很多时需多 tick 消化；`availableList` 为 `std::list` 线性收集；预留全在 Job 析构里隐式释放，异常路径需小心。需要“全局最优”时可扩大矩阵或改用最小费用流，但本项目证明有界局部最优已足够。
- **对自研落点**：这是 WorldBox-like 中“建造/生产/搬运/军事后勤”的统一底层；建议直接采纳 Job/Task 两级 + 预留协议 + 工具/物品类别计数限流，并把匈牙利算法做成可替换的 Matcher 接口（先贪心，后匈牙利）。

### 精华 2：最低库存驱动的自动派单经济（StockManager）

- **机制**：`StockManager` 维护 `typeQuantities/categoryQuantities`、`minimums`（玩家设定最低保有量）、`producables/producers/workshops`、`fromTrees/fromEarth` 与在途作业弱引用列表（`Include/Goblin/Mechanism/StockManager.hpp:33-84`）。`Init()` 从所有 `Construction::Presets[].products` 与树 `components` 反推可生产物（`Source/Mechanism/StockManager.cpp:62-128`）；`Update()` 每秒对每个可生产类型计算 `difference = minimums[type] - typeQuantities[type]`，按 `difference /= multiplier` 折算批次，分别为树（扣除在途 `treeFellingJobs` 后生成 `Fell tree`）、沼铁、桶装水、工坊（`jobCount = min(max(1, difference/workshopCount), 10)`，8/10 概率递减）派生作业；超量可倾倒物以 1/60 概率生成 `Dump` 作业送刷怪池（`Source/Mechanism/StockManager.cpp:130-322`）。`UpdateQuantity` 由物品构造/销毁/转让阵营时增量调用（`Source/Entity/Item.cpp:123-125, 540-547`）。
- **为什么有效/设计洞察**：玩家只表达“希望保有至少 N 个某物”，系统自动形成稳定的采集—加工—入库闭环；`multiplier` 同时表达批量产出与任务数折算；对在途任务计数避免一次性下达过量作业。
- **可迁移模式**：`ResourceLedger{min, qty, inFlight, producers[], multipliers}`；每 T 秒：`deficit = min - qty; if deficit>0 -> jobs = clamp(ceil(deficit/multiplier/workshops),1,10)`；对采集类 `jobs -= inFlight`；入库/出库事件更新 qty 并解锁依赖（如种子解锁农田，`StockManager.cpp:323-351`）。
- **适用边界与代价**：无价格/市场/贸易，只有“数量阈值”；硬编码特例（Bog iron/Water，`StockManager.cpp:82-92`）；刷怪池倾倒依赖 `Camp::spawningPool` 存在。
- **对自研落点**：作为城市/王国经济最小可行内核（MVP），先在资源层跑通，再叠加区域仓库、价格/税率与商路。

### 精华 3：配方数据化 + `constructedIn` 反向绑定工坊 + 副产物/容器规则

- **机制**：`items.dat` 定义 `category_type(parent, flammable)` 与 `item_type`，其中 `components=[...]`、`constructedin="Saw pit"`、`multiplier`、`fitsin/containerSize/containIn`、`fruits`、`decay/decaySpeed/decayList`（`Library/gcamp_core/items.dat:448-620`；字段解析见 `Source/Entity/Item.cpp:469-522`）。`Item::ResolveContainers()` 把 `containIn` 追加进 `components`（`Item.cpp:524-538`）；`Construction::ResolveProducts()` 遍历物品的 `constructedInRaw`，按名在建筑预设中找到工坊并设置 `producer/tags[WORKSHOP]/products`（`Source/Mechanism/Construction.cpp:761-793`）。`Construction::Use()` 进度满 100 后按类别从 `container` 逐个匹配组件，含 `containIn` 的组件作为成品容器，普通组件消耗并返还其 `fruits`（例：浆果酿酒返还种子），按 `multiplier` 批量 `CreateItem` 并记录 `RegisterNewItemBuilt`（`Construction.cpp:317-474`）。
- **为什么有效/设计洞察**：工坊无需在 C++ 中登记产品，新增配方只改 `.dat`；副产物（种子返还）与容器（酿酒入桶）通过物品自身规则表达，减少业务分支。
- **可迁移模式**：`ItemPreset{categoryIds[], components[], constructedIn, multiplier, containIn, fruits[], decay}`；加载后两遍解析：先建名→索引表，再 `ResolveProducts/ResolveContainers`；生产完成时按组件类别匹配消耗、生成成品并触发库存事件。
- **适用边界与代价**：组件匹配按类别而非精确物品（`Construction.cpp:389, 406`）；`allComponentsFound` 检查只看是否存在类别，数量与预留依赖前置 Pickup 作业；成品类型与工坊预设均按名读档有兜底（`Item.cpp:686-748`；`Construction.cpp:1136-1161`），但 `materials/products/jobList` 等仍是整数索引。
- **对自研落点**：直接作为数据驱动内容管线模板；建议将整数索引改为稳定字符串/哈希 ID 以消除 Mod 增删导致的错位。

### 精华 4：堆积区“需求（demand）/再平衡 + 按需扩容”的容器物流

- **机制**：`Stockpile` 继承 `Construction` 与 `ContainerListener`（`Include/Goblin/Mechanism/Stockpile.hpp:32-111`），每格一个内部 `Container`（`Stockpile::Expand`，`Source/Mechanism/Stockpile.cpp:349-384`）。`ItemAdded/ItemRemoved` 维护 `amount`、`demand`：放入可装容器类物品 `++demand[fitsin]`，放入一个容器则按 `container` 容量扣减对应类别需求；空容器入格后立即 `Reorganize()` 生成转存作业，需求变化超过 10 时 `Game::RebalanceStockpiles` 扫描其他堆积区转走多余容器（`Stockpile.cpp:596-644`；`Source/Util/Game.cpp:2832-2857`）。`Full()` 把“仍有可扩容格”视作未满，`FreePosition()` 在无空格时随机挑相邻可建格 `Expand` 并返回（`Stockpile.cpp:456-529`）。`Game::StockpileItem` 对空容器优先按 `GetDemand` 排序、普通物品按距离，入库优先级由库存缺口比决定（`Game.cpp:1349-1462`）。
- **为什么有效/设计洞察**：把“存储空间”抽象成带容量账本的格子，容器与可装物品通过需求自动配对，玩家只需放一堆；扩容内建于寻位逻辑，避免手工刷大区域。
- **可迁移模式**：`Store{amount[cat], demand[cat], reserved[pos], containers[pos]→Container}`；`onItemAdded/Removed` 维护账本；`findSlot(item)` 返回可放格或触发扩容；`rebalance(cat, exclude)` 生成转移 Job。
- **适用边界与代价**：查找 `FindItemByCategory/Type` 仅看每格首物品（`Stockpile.cpp:108-229`）；`demand` 假设容器只有一个 specificCategory（源码 TODO，`Stockpile.cpp:547`）；线性遍历所有堆积区（`Game.cpp:942` TODO）。
- **对自研落点**：适合作为网格化仓库/资源点模型；建议改为每格物品线性列表 + 类别哈希索引，避免隐式单物品假设。

### 精华 5：25Hz 固定步长 + 模运算分频 + 概率抽签 + 延迟回调的极简调度

- **机制**：`UPDATES_PER_SECOND=25`、`MONTH_LENGTH=6000`（`Include/Goblin/Util/GCamp.hpp:18`；`Game.hpp:43`）。`MainLoop` 用 `sleepMilli` 补齐 40ms 帧（`Source/Util/GCamp.cpp:144-180`）；`Game::Update` 每 tick 跑 NPC/动态建筑/火/法术，每秒（`time % 25 == 0`）跑小队补员、StockManager、JobManager、营地与进度，每月（`time >= MONTH_LENGTH`）做季节、修理、自动存档、耕种/腐烂（`Game.cpp:1079-1347`）；重活再用概率抽签摊开（水 1/50 + 末尾 10、自由物品约 5 秒一次、Naturify 1/25、NPC 思考 5Hz、敌袭 1/(25·60·15) 或 25 分钟上限）。一次性定时用 `delays` 列表 + `AddDelay`（`Game.cpp:2621-2624`；`Events.cpp:163-164`）。
- **为什么有效/设计洞察**：不引入调度器/协程也能让 50 万格与上千实体在 25Hz 下可玩；月度集中结算与”低频抽样“使成本可预测。
- **可迁移模式**：固定 `UPS`；系统注册表带 `cadence`（tick/秒/月）+ `jitter`（1/N 概率）；全局 `DelayQueue{fireTick, callback}`；在接口上把随机抽签替换为可注入的调度/RNG 以便复现。
- **适用边界与代价**：抽签让事件时间呈几何分布且不可复现；无倍速与确定性回放；[归纳] 高负载下月度结算 + 渲染同帧出现尖刺。
- **对自研落点**：保留分层频率思想，但用显式倒计时/轮转与可序列化 RNG 替代隐式随机，以获得存档确定性与抽帧调试能力。

### 精华 6：脏瓦片 + 只读 `CacheTile` + 多因素行走代价 + 限额异步寻路

- **机制**：`Tile` 为可写 AoS（含 `npcList/itemList` 集合、`water/fire/filth/blood` 指针），写路径把坐标记入 `changedTiles`（`Map.hpp:41-48`；`Map.cpp:115-164`），`Map::UpdateCache` 在 `shared_mutex` 写锁下批量 `cachedTile = tile`（`Map.cpp:778-784`；`Tile.cpp:457-486`）。`CacheTile::GetMoveCost` 组合地形代价、`fire +500`、桥忽略地形、建筑减速、水深 `min(20,depth)`；对 NPC 再处理门（无手 +50）、陷阱（可见 100/不可见 1）、隧道者穿建筑 50（`Tile.cpp:488-528`）。`NPC::findPath` 每次 `new TCODPath`，全局 `pathingThreadCount < 12` 则 `boost::thread(tFindPath)`，否则同步；`tFindPath` 持 `pathMutex` 与 `cacheMutex` 共享读锁并预扫危险格（`NPC.cpp:1724-1746, 1872-1893`）。移动中遇占用格用 `FindEquivalentMoveTarget` 找三点公共邻格绕行（`Map.cpp:417-439`）。
- **为什么有效/设计洞察**：把“路径代价”从可写世界抽成紧凑快照，允许只读并发；规则集中在一处便于调优。
- **可迁移模式**：`Grid[W,H] Tile` + `Grid[W,H] NavCell` + `dirtySet`；寻路回调 `cost(nav, agent)`；阈值/预算队列限制并发并在超限时降级到最近目标。
- **适用边界与代价**：每格两个 `std::set` 内存重；线程按需创建而非池化；超限退化阻塞主线程；[推断] 12 线程在高移动密度下争用 `cacheMutex` 读写锁。
- **对自研落点**：保留“可写世界/只读导航缓存/脏集合同步”的分离；用稀疏实体层取代每格 set，用固定线程池 + 时间片预算替代按需线程。

### 精华 7：需求驱动的内部作业与抢占（吃喝睡、找药、着火、恐慌、狂暴）

- **机制**：玩家 NPC 在 `NPC::Update` 累计 `thirst/hunger/weariness`，超阈值以约 1/125 概率触发 `HandleThirst/HandleHunger/HandleWeariness`（`NPC.cpp:435-459, 268-406`），生成 `internal=true` 的 `Drink/Eat/Sleep/Get rid of <effect>/Jump into water` 作业直接 `jobs.push_back`，并 `NPCNotWaiting(uid)` 从 JobManager 空闲表摘除；`hunger > 48000` 时直接 `TaskFinished(TASKFAILNONFATAL)` 打断当前工作，甚至攻击并吃掉周围最弱 NPC（`NPC.cpp:314-356`）。`UpdateStatusEffects` 每秒重算属性倍率、疾病修正与持续伤害，并按月为负面效果寻找 `Item::EffectRemovers` 物品生成“吃药”作业（`NPC.cpp:528-651`）。着火/见火/见敌时 `while (!jobs.empty()) TaskFinished(...)` 清空队列并切换 `PANIC` 或 `Kill`（`NPC.cpp:498-523, 2025-2110`）。
- **为什么有效/设计洞察**：生存需求与紧急状态通过“高优先级内部作业 + 抢占”接入同一执行器，不需要单独的效用 AI 框架；`internal` 标志保证这些作业不回流 JobManager。
- **可迁移模式**：需求阈值 → 内部 Job（`internal=true`，插入 `jobs` 前端）→ 若当前作业非同类则 `Abort/Cancel` 回等待表；状态效果表驱动“找解药”物品检索（`Item::EffectRemovers` multimap，`Item.cpp:661-679`）。
- **适用边界与代价**：`jobs` 是 `std::deque` 且多处在中间插队（`NPC.cpp:1313-1329`），状态复杂；状态表硬编码；`TaskFinished` 依赖 `addedTasksToCurrentJob` 与首元素假设；反复抢占会耗尽作业 `attempts`（默认 5，`Job.cpp:50, 166-169`）。
- **对自研落点**：可借鉴“需求→内部任务→抢占”，但建议把紧急程度做成可比较的优先级/效用值，并把内部任务与公共任务统一到同一队列模型以减少特例。

### 精华 8：小队“轮转订单数组” + 装备类别自动补给（附 PATROL 缺口）

- **机制**：`Squad` 以 `members(list<int>)`、`orders(vector<Order>)`、`targetCoordinates/targetEntities` 并行数组存命令、`priority/weapon/armor` 存配置（`Include/Goblin/Mechanism/Squad.hpp:31-101`）。`GetOrder(int& orderIndex)` 自增越界回 0（`Source/Mechanism/Squad.cpp:70-75`），`NPC::GetSquadJob` 每轮思考先按小队 `weapon/armor` 类别从库存补装备（含远程武器补 Quiver 与 20 次弹药 `QUIVER`），再按订单生成 `MOVENEAR→WAIT`、远程找 `RANGEDADVANTAGE` 格（`NPC.cpp:1895-2014`；`Map::FindRangedAdvantage`，`Map.cpp:757-776`）。`UpdateMembers` 每秒按健康度从玩家兽人中补员（`Squad.cpp:47-68`；`Game.cpp:2185-2203`）。
- **为什么有效/设计洞察**：小队不是独立实体，而是“给成员下发的共享命令表 + 轮转索引”，实现代价极低；装备类别（ItemCategory）让“换装/换武器”只改一个枚举值。
- **可迁移模式**：`Squad{name, memberReq, members[], orders[], targets[], priority, weaponCat, armorCat}`；成员 `orderIndex` 轮转；每轮先 `ensureEquipment()` 再 `executeOrder()`；`FindRangedAdvantage` 提供地形加成位。
- **适用边界与代价**：`PATROL` 在 `GetSquadJob` 中无分支（`NPC.cpp:1970-2011`），落入 `default` 后成员退化为 `Idle`；`hostileSquadList` 为死字段（`Game.hpp:157`）；订单与目标三数组需同步维护。
- **对自研落点**：作为“小队/军团命令”原型可直接采用；必须补齐所有 Order 分支并为 UI 按钮与 AI 分支建立同一枚举表的编译期/测试期一致性检查。

### 精华 9：阵营目标机（goals + goalSpecifiers + activeTime）与陷阱信息共享

- **机制**：`factions.dat` 的 `faction_type` 可配置有序 `goals`（`destroy/kill/steal/patrol/idle`）、`goalSpecifiers`（物品类别或数字）、`activeTime`（月，负值无限）、`friends`、`aggressive/coward`（`Library/gcamp_core/factions.dat`；解析在 `Source/Mechanism/Faction.cpp:403-421`）。`Faction::FindJob` 为每个成员按 `goals[currentGoal]` 生成 `Destroy building`（沿射线找非永久非墙/工坊建筑）、`Attack settlement`（`GETANGRY→MOVENEAR(营地中心)`）、`Steal`（`TAKE→FLEEMAP`，失败推进 `currentGoal`）、`Patrol`；`activeTime` 到期改出 `CALMDOWN→FLEEMAP` 撤退（`Faction.cpp:203-318, 432-435`）。陷阱可见性存 `std::map<Coordinate,bool>` + `shared_mutex`，发现时递归通知友方（`Faction.cpp:84-105`）。
- **为什么有效/设计洞察**：用几十行数据生成有侵略性、目标感与时限的敌对势力；`activeTime` 天然避免敌人无限滞留；友方共享陷阱可见性形成“阵营记忆”。
- **可迁移模式**：`Faction{goals: [(goal, specifier)], currentGoal, activeTimeLeft, friends[], membersUids[]}`；每成员 `findJob(npc)` 按当前 goal 生成模板作业；`currentGoal` 顺序推进；关系图与阵营知识（trapVisible）按阵营存。
- **适用边界与代价**：无阵营级共享任务池（`Faction::jobs` 未被使用，`Faction.hpp:66`），每个成员独立选择目标；`FACTIONPATROL` 的 `WAIT` 用编码 hack；目标选择简单随机/射线，无战略评估。
- **对自研落点**：可直接作为“怪物派系/国家行为目标机”的低成本起点；后续可在其上叠加共享任务板（黑板上报目标）与威胁评估。

### 精华 10：`FlightPath` 统一弹道框架（物品/法术/击飞/喷血/抛散材料）

- **机制**：`Entity` 含 `velocity/nextVelocityMove/velocityTarget/flightPath(list<FlightPath{coord,height}>)`（`Include/Goblin/Entity/Entity.hpp:33-37, 50-52`），`CalculateFlightPath(target, speed, initialHeight)` 生成离散抛物线路径；`Item::UpdateVelocity` 与 `Spell::UpdateVelocity` 以 `nextMove += velocity; while (>100) 步进` 推进（`Item.cpp:591-639`；`Spell.cpp:85-149`）。当 `height < ENTITYHEIGHT(5)` 时判定碰撞：建筑受 Attack 伤害、NPC 按 `Random(max(1,height)-1) < 2 + 格上NPC数` 命中；`immaterial` 法术穿障碍。着火时 `spark/smoke` 顺风飞溅（`Fire.cpp:89-137`），建筑爆炸把材料抛散（`Construction.cpp:1016-1032`），重击把目标击飞（`NPC.cpp:2288-2296`）。
- **为什么有效/设计洞察**：同一套数据/推进/命中规则服务箭矢、法术、烟、被击飞与散落建材，表现丰富但代码集中；高度决定命中概率形成“抛物线越远/越高越难命中”。
- **可迁移模式**：`Projectile{pos, velocity, path[(x,y,h)], payload(attack/kind), owner}`；`simulateProjectiles(dt)` 固定比例步进，逐段下降高度并按高度概率命中；低碰撞层（ITEM/SPELL）共享。
- **适用边界与代价**：`per-tick` 比例 `velocity/100` 与 25Hz 绑定；高度阈值硬编码 `ENTITYHEIGHT=5`；`Item::Impact` 落地不 walkable 时半径 9 内找空格瞬移（`Item.cpp:569-586`，源码自嘲“跳过 9 堵墙”）。
- **对自研落点**：适合 WorldBox-like 的投射物/法术/抛掷表现层；建议改为连续时间 + 空间分区碰撞查询，并限制落点修正半径。

### 精华 11：数据驱动 Mod 覆盖（TCODParser `.dat` + 同名覆写 + 解析后处理）

- **机制**：`TCODParser` 逐个解析 `spells/items/constructions/wildplants/names/creatures/factions` 七类 `.dat`（`Source/Config/Mods.cpp:151-157, 210-226`）。各 Listener 用 `boost::unordered_map<string, int>` 名称表判断新增或覆写：同名时重置预设并保留索引（`Construction.cpp:483-502`；`Spell.cpp:163-179`；`Item.cpp` 的 `translateNames` 两遍解析，`Item.cpp:233-350`）。加载完所有文件后再 `Item::ResolveContainers()`、`Construction::ResolveProducts()` 把字符串引用解析为索引（`Mods.cpp:223-224`）。`mod.dat` 读取 `mod/name/author/version/apiVersion`（`Mods.cpp:115-147`）。
- **为什么有效/设计洞察**：核心内容与 mod 走同一加载管线，mod 只需提供同名条目覆盖；两遍解析避免文件间/文件内顺序依赖（物品可先引用后定义的类别/工坊）。
- **可迁移模式**：`loadCore(); for modDir: loadAll(modDir); resolveCrossReferences();`；预设表支持 `upsertByName`；对外元数据带 `apiVersion`。
- **适用边界与代价**：构建系统里仍残留 Python 2.7 依赖与 `Script::LoadScript` 注释（`Mods.cpp:167-178`）；mod 无法卸载（`GCamp.cpp:800` `// Possible TODO`）；覆写重置索引使旧存档中引用的索引可能指向变化后的条目（只有实体名读档兜底）。
- **对自研落点**：强烈推荐“核心即 mod 0”的同管线思路与两遍解析；用稳定 ID（字符串/哈希）替代数组下标，并保留 `apiVersion` 协商。

### 精华 12：存档格式头 + 逐类版本迁移 + 读档后弱引用重连

- **机制**：文件头 = 魔术字 `0x47434d50`（'GCMP' 反转）+ 1 字节格式版本 `0x01` + 1 字节压缩标志 + 保留字段（`Source/Config/Serialization.cpp:64-97, 169-204`）；payload 以 `boost::archive::binary_oarchive` 顺序写 `Entity::uids, *Game, *JobManager, *Camp, *StockManager, *Map`（`Serialization.cpp:148-166`）；压缩使用 `boost::iostreams::zlib` level 6（191-194）。每个类手写 `save/load` + `BOOST_CLASS_VERSION`，`load` 按 `version` 分支兼容旧字段（例：`Map.cpp:822-853`；`JobManager.cpp:568-589`；`Camp.cpp:266-289`；`NPC.cpp:3629-3633`；`Job.cpp:467-469`；`StatusEffect.cpp:473-476`）；读档后 `TranslateContainerListeners()`、`ProvideMap()`（`Serialization.cpp:255-258`）、`Faction::InitAfterLoad/TranslateMembers`（`Game.cpp:2956-2984`）。
- **为什么有效/设计洞察**：在无 schema 框架年代给出清晰纪律（注释 45-62 行：不重排字段、只追加、删除字段保留旧读取、魔术字不变）；读档后统一“再水化”所有指针关系。
- **可迁移模式**：`magic + formatVersion + flags + reserved`；`write(archive, world)` 固定根对象顺序；每类 `version` 分支；`postLoadRehydrate()` 重建观察者/地图指针/索引。若迁移到新格式可用显式 DTO + 版本迁移函数。
- **适用边界与代价**：二进制 Boost 归档对编译器/Boost 版本/类布局敏感；大量裸指针/`weak_ptr`/`boost::tuple` 手拆（`Job.cpp:414-416, 449-455`）；预设整数索引仍半耦合；不能跨语言/工具读取。
- **对自研落点**：保留“魔术字+格式版本+压缩标志+读档后重连”的骨架；数据层改用自描述（JSON/MessagePack/CBOR）或固定 schema 的二进制，写 golden 存档回归测试。

### 精华 13：共享 `flow` 场统一水/污物/物品迁移；风向统一火/烟/蒸汽扩散

- **机制**：`Map::CalculateFlow` 用优先队列 BFS 沿河道给水格定向，再用高度图对全图求“最低邻居方向”（平地朝随机水格）（`Source/Eden/Map.cpp:510-726`）。`WaterNode::Update` 按 `flow` 方向传递污物并让物品顺流漂移（`Source/Mechanism/Water.cpp:140-296`）；`Game::CreateFilth/CreateBlood` 按 `flow` 溅射溢出（`Game.cpp:1974-2051`）；`Weather` 给出主导风向与当前风向（`Weather.cpp:35-54`）；`FireNode::Update`、`Construct::Use` 烟囱、`spark/smoke/steam` 均按 `GetWindDirection()` 决定主轴方向（`Fire.cpp:89-137`；`Construction.cpp:338-376`）。
- **为什么有效/设计洞察**：环境场（flow、wind）是廉价全局向量场，多个机制共享后行为自然一致（污物顺河入海、火灾顺风蔓延、炊烟飘向）。
- **可迁移模式**：生成/变更时预计算 `flowDir[W,H]` 与 `windDir` 两个方向场；流体/污物/漂浮物只读 `flowDir`；火/烟/气味只读 `windDir`；平地无坡度时朝最近水系定向。
- **适用边界与代价**：流向在 `Tile::ResetType` 里会清空 `TILEDITCH/TILERIVERBED` 的 flow（`Tile.cpp:102`），挖掘/填沟后需重算；风向每月才随机游走（`Weather.cpp:71`）；所有传播仍用概率抽签。
- **对自研落点**：在网格世界中维护“水向/风向”两张低成本场，可同时驱动生态、污染、火灾、烟雾与迁移，性价比极高。

### 精华 14：反例精华——全局单例 + 厚实体 + 半断线功能带来的系统腐化

- **机制**：所有系统为 `Inst()` 单例（`Game.cpp:110-119`；`Map.cpp:66-69`；`JobManager.cpp:38-42`；`Camp.cpp:57-61`），`Game` 是 3,004 行上帝类，`NPC` 3,634 行且 `Think()` 约 1,000 行（`NPC.cpp:655-1654`），`Job.cpp` 直接 include 多个具体机制类（`Job.cpp:30-34`）；`Source/Scripting` 整套 Python 桥未纳入构建且所有调用点被注释（`GCamp.cpp:78, 127, 179, 327`；`Mods.cpp:176`；`Game.cpp:283, 763, 841`）；`Camp::UpdateTier()` 无实现、`Statistics::workshops` 无写入导致 tier/进度系统失效（`Camp.hpp:67`；`Statistics.cpp:185-205`）；UI 的 Patrol 按钮无 AI 分支（`SquadsDialog.cpp:71`；`NPC.cpp:1970-2011`）；`Entity::uid` 不回收（`Entity.cpp:36` FIXME）；`Tile` 每格两个 `std::set`（`Tile.hpp:62-63`）。
- **为什么值得记录**：这些不是孤立 bug，而是“核心代码长期无人维护 + 重构无回归验证 + 全局可变状态难测试”的系统性结果；唯一的单测仅覆盖 `Coordinate`（`Test/Unit/TestCoordinate.cpp`）。
- **可迁移的反面清单**：不要全局单例承载世界状态；不要把 UI 枚举与 AI 分支分散在两处；不要留下注释掉一半的可选引擎；不要让存档依赖类布局与数组下标；不要用“每格重容器”表示稀疏实体；不要用隐式随机做核心规则。
- **对自研落点**：用显式 `World` 上下文注入系统；为枚举/数据表/存档建立表驱动测试；功能要么完整接入并有集成测试，要么删除。
