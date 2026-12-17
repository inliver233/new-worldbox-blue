# Goblin Camp 子系统深挖（上）：作业链、工人-工作匹配、库存经济、25Hz 分层调度与脏缓存

- **系列**：`DEEP_DIVE_jobs_matching_economy.md`（上，本文件）+ `DEEP_DIVE_jobs_matching_economy_part2.md`（下）+ `DEEP_DIVE_jobs_matching_economy_SUMMARY.md`
- **对象仓库**：`repos/09-goblin-camp`（C++11/17、Boost、libtcod、zlib；GPLv3；单提交快照 `20ab0f8…`）
- **定位**：`REPORT.md`/`ESSENCE.md` 已做整体架构描述。本文是“二次深挖”，只做三件事：对 7 大子系统的**逐行级核实**、补充/纠正主报告中因篇幅被压缩或未展开的细节、提炼可迁移到自研 WorldBox-like 工程的设计与避坑清单。
- **锚点约定**：下文 `Source/...:行号`、`Include/...:行号`、`Library/...:行号` 均相对 `repos/09-goblin-camp/`；行号以快照为准。`[推断]` 表示由代码和常量推导、源码未明写的结论；`[归纳]` 表示对多处代码的汇总判断；未标记者多为源码直述。
- **引用主报告**：文中“主报告”指 `reports/09-goblin-camp/REPORT.md`。

---

## 0. 证据基线与增量结论速览

### 0.1 精读范围（核心文件均按全文精读）

| 文件 | 行数 | 本次用途 |
|---|---|---|
| `Source/Task/JobManager.cpp` / `Include/Goblin/Task/JobManager.hpp` | 589 / 80 | 作业队列、1Hz 解冻、25Hz 匹配调度 |
| `Source/Task/Job.cpp` / `Include/Goblin/Task/Job.hpp` | 471 / 162 | 作业状态、前置链、预留、序列化 |
| `Source/Task/KuhnMunkres.cpp` / `Include/Goblin/Task/KuhnMunkres.hpp` | 147 / 69 | 最大权匈牙利求解器 |
| `Source/Task/Task.cpp` / `Include/Goblin/Task/Task.hpp` | 42 / 42 | 原子任务结构与默认值 |
| `Source/Mechanism/StockManager.cpp` / `Include/.../StockManager.hpp` | 465 / 85 | 最低库存自动派单、生产链反推 |
| `Source/Mechanism/Stockpile.cpp` / `Include/.../Stockpile.hpp` | 898 / 115 | 库存格、容器需求、再平衡、查找 |
| `Source/Mechanism/Construction.cpp` / `Include/.../Construction.hpp` | 1189 / 170 | 建造、生产、维修、拆毁、工坊队列 |
| `Source/Mechanism/Farmplot.cpp`、`SpawningPool.cpp`、`Camp.cpp` | 190 / 380 / 295 | 农业、生殖池、营地水/疾病 |
| `Source/Entity/NPC.cpp` / `Include/.../NPC.hpp` | 3634 / 130 | 思考循环、任务执行、寻路、小队/阵营 AI |
| `Source/Eden/Map.cpp` / `Include/.../Map.hpp` | 853 / 213 | 脏集、缓存刷新、寻路代价、地图存取 |
| `Source/Entity/Tile.cpp` / `Include/.../Tile.hpp` | 528 / 171 | Tile/CacheTile 字段与代价函数 |
| `Source/Mechanism/Squad.cpp`、`Faction.cpp`、`Events.cpp` | 192 / 520 / 414 | 小队轮转订单、阵营目标机、事件生成 |
| `Source/Config/Serialization.cpp`、`Mods.cpp`、`Data.cpp` | 267 / 226 / 290 | 存档头、zlib 载荷、Mod 加载与覆盖 |
| `Source/Util/Game.cpp` / `Include/.../Game.hpp` | 3004 / 464 | 主循环入口、Update 编排、入库决策、放置建造、存读档 |
| `Source/Util/GCamp.cpp` | 182 | 25Hz 主循环与帧预算 |
| `Source/Math/Random.cpp` / `Include/.../Random.hpp` | 315 / 90 | 随机数区间语义（大量概率判定的前提） |
| `Source/Entity/Item.cpp`、`Container.cpp`、`Entity.cpp` | 829 / 280 / 103 | 库存计数钩子、容器、预留布尔 |
| `Source/User/Interface/StockManagerDialog.cpp`、`SquadsDialog.cpp`、`Source/Graphics/UI.cpp` | 113 / 260 / 部分 | 最低库存 UI、小队订单 UI 与 PATROL 改写 |
| `Library/gcamp_core/*.dat` | 7 个文件 | 数据规模：160 item_type、106 category_type、44 construction_type、46 npc_type、5 spell_type、31 wildplant、18 faction_type |

### 0.2 与主报告的 12 条增量/纠正（先读版）

1. **“20×20 匈牙利”并非 20×20**：矩阵是 `N×N` 方阵，`N = max(该类待派作业数, 该类等待 NPC 数)`；只有作业侧在收集时被限 ≤20（`Source/Task/JobManager.cpp:395-405`），等待 NPC 侧无上限（`Source/Task/JobManager.cpp:312-340`、`408-411`）。空闲 NPC 多时矩阵会远超 20 阶。
2. **`Job::Attempts(int value)` 设的是 `attemptMax` 而非 `attempts`**（`Source/Task/Job.cpp:165`）；`RemoveJob(Action,Coordinate)` 恰恰用 `Attempts(0)` 让作业“下一次重试的 `Attempt()` 必然失败”（`Source/Task/JobManager.cpp:538`，`Source/Task/Job.cpp:166-169`）。
3. **前置链的推进是 1Hz 轮询 + 反向唤醒**：`waitingList` 里没有父作业的等待项会把其所有 `preReqs` 逐秒 `Paused(false)`，子作业随后被 `AddJob` 重新入队；`JobManager::Update()` 同时负责清理完成作业、重试可重试作业（`Source/Task/JobManager.cpp:172-249`，尤其 `197-210`）。
4. **匹配的调用频率**：`AssignJobs()` 每 tick（25Hz）调用（`Source/Util/Game.cpp:1187`）；每个优先级只在“等待队列非空且可用作业非空”时构造矩阵。最坏 4 优先级 × 2 类 = **8 次 O(N³) 求解/tick**（`Source/Task/JobManager.cpp:376-518`）。
5. **`Squad::GetOrder` 先自增再取模**：`++orderIndex; if (orderIndex >= size) orderIndex = 0; return orders[orderIndex]`（`Source/Mechanism/Squad.cpp:70-77`）。当命令 ≥2 条时，成员第一次拿到的是 orders[1]，orders[0] 要等轮转绕回才轮到。
6. **缓存是“每 tick 末尾批量刷新 + 显式脏集”**：`Map::UpdateCache()` 持有 `unique_lock<shared_mutex> cacheMutex` 把 `changedTiles` 逐格重算（`Source/Eden/Map.cpp:778-784`），在 `Map::Update()` 末尾执行（`Source/Eden/Map.cpp:748-754`）；`Map::MoveTo/MoveFrom` 不改缓存（`Source/Eden/Map.cpp:149-157`），`WaterNode::Depth` 仅在旧/新深度都 ≤20 时才标脏（`Source/Mechanism/Water.cpp:324-329`）。
7. **`CacheTile::npcCount` 是死字段**：`operator=` 写入 `npcCount = tile.npcList.size()`，但 `GetMoveCost()` 与 `GetMoveCost(void*)` 都不读它（`Source/Entity/Tile.cpp:469-480`、`488-528`）。
8. **寻路线程上限硬编码 12，且非线程池**：`pathingThreadCount < 12` 时起新 `boost::thread`，否则在主循环线程同步执行；每次寻路都 `delete path; new TCODPath(Width,Height,...)`（`Source/Entity/NPC.cpp:1724-1745`）。
9. **`Random::Generate(end)` 是闭区间 `[0,end]`**（`Source/Math/Random.cpp:170-183`，`Include/Goblin/Math/Random.hpp:58-59`）。仓库里很多调用用 `N-1` 凑 1/N，也有漏减 1 的：`Naturify` 的 `Random::Generate(UPDATES_PER_SECOND) == 0` 是 1/26（`Source/Eden/Map.cpp:749`），`NPC::Update` 的 bulk 重算也是 1/26（`Source/Entity/NPC.cpp:421`）。
10. **存档头字节序与注释相反**：`WriteUInt/ReadUInt` 递归地“高半字先写”，落盘是大端；注释写“little endian”。并且注释列的保留字段（1+4+8+8+8 字节）比实际代码（1+2+4+8+8+8 字节）少一个 uint16（`Source/Config/Serialization.cpp:65-93`、`115-145`、`183-188`）。
11. **同名覆盖策略不统一**：Item、Construction 用 `boost::to_upper` 后的键做大小写不敏感重置；NPC 用原样 `name` 作 `NPCTypeNames` 键（大小写敏感）；NatureObject 用 `boost::iequals` 顺序扫表（`Source/Entity/Item.cpp:315-337`、`Source/Mechanism/Construction.cpp:483-504`、`Source/Entity/NPC.cpp:2507-2518`、`Source/Eden/NatureObject.cpp:91-100`）。
12. **工坊生产队列的“自动续杯”来自 `~Job()`**：生产作业 `ConnectToEntity(工坊)`，作业最后一个 shared_ptr 析构时调用 `connectedEntity->CancelJob()`（默认出参 index=0），工坊 `CancelJob(0)` 删 `jobList[0]` 并 `SpawnProductionJob()` 弹下一条（`Source/Task/Job.cpp:64-79`、`Source/Mechanism/Construction.cpp:296-315`、`Use()` 末尾注释 `Source/Mechanism/Construction.cpp:467-469`）。

---

## 1. Job 系统：前置链、显式预留、完成/取消与 JobManager

### 1.1 两级模型与字段表

一个 `Job` 由若干顺序执行的 `Task` 构成。`Task` 只有 5 个字段（`Include/Goblin/Task/Task.hpp:24-31`）：

| Task 字段 | 类型 | 默认 | 说明 | 锚点 |
|---|---|---|---|---|
| `target` | Coordinate | `(-1,-1)` | 目标格；`WAIT` 复用其 X 作计时（见 1.4） | `Task.hpp:24` |
| `entity` | weak_ptr<Entity> | 空 | 目标实体（物品/建筑/树/NPC） | `Task.hpp:25` |
| `action` | Action 枚举 | `NOACTION` | 约 35 种动作（`Enum/Action.hpp:1-40`） | `Task.hpp:26` |
| `item` | ItemCategory | 0 | `FIND` 的类别、`PUTIN` 等 | `Task.hpp:27` |
| `flags` | int | 0 | 查询标志（NOTFULL/EMPTY/MOSTDECAYED… 见 3.5） | `Task.hpp:28` |

`Job` 的字段即“作业控制块”，完整字段与缺省值见 `Include/Goblin/Task/Job.hpp:49-76` 与构造函数 `Source/Task/Job.cpp:37-62`：

| 字段 | 类型 | 缺省 | 作用 | 锚点 |
|---|---|---|---|---|
| `_priority` | JobPriority(0..3) | MED | VERYHIGH/HIGH/MED/LOW 四档 | `Job.hpp:51`，`Enum/JobPriority.hpp:6-12` |
| `completion` | JobCompletion | ONGOING | ONGOING/SUCCESS/FAILURE | `Job.hpp:52`，`Job.cpp:39` |
| `preReqs` | list<weak_ptr<Job>> | 空 | 前置作业（子作业） | `Job.hpp:53` |
| `parent` | weak_ptr<Job> | 空 | 父作业 | `Job.hpp:54` |
| `npcUid` | int | -1 | 已指派 NPC 的 uid | `Job.hpp:55`，`Job.cpp:41` |
| `_zone` | int | 0（构造参数） | 区域预留字段，实际未参与调度 | `Job.hpp:56`，`Job.cpp:42` |
| `menial` | bool | true（构造参数） | 杂役(true)/专家(false)分流 | `Job.hpp:57` |
| `paused` | bool | false | 等待/不可派发标志 | `Job.hpp:58` |
| `waitingForRemoval` | bool | false | `Remove()` 置位，完成前置后可清除 | `Job.hpp:59`，`Job.cpp:151-159` |
| `reservedEntities` | list<weak_ptr<Entity>> | 空 | 显式实体预留 | `Job.hpp:60` |
| `reservedSpot` | tuple<weak_ptr<Stockpile>, Coordinate, ItemType> | (空, (0,0), -1) | 货架格预留 | `Job.hpp:61`，`Job.cpp:44-48` |
| `attempts` / `attemptMax` | int/int | 0 / 5 | 失败重试计数/上限 | `Job.hpp:62`，`Job.cpp:49-50` |
| `connectedEntity` | weak_ptr<Entity> | 空 | 挂接的工坊/生殖池/货架等 | `Job.hpp:63` |
| `reservedContainer` / `reservedSpace` | weak_ptr<Container>/int | 空 / 0 | 容器容量预留 | `Job.hpp:64-65` |
| `tool` | ItemCategory | -1（无工具） | 需要的工具类别 | `Job.hpp:66`，`Job.cpp:53` |
| `markedGround` | Coordinate | undefined | 任务期间标记地面（防重复挖掘等） | `Job.hpp:67`，`Job.cpp:54` |
| `obeyTerritory` | bool | true | 是否遵守领地；`DisregardTerritory()` 置 false | `Job.hpp:68`，`Job.cpp:55`，`Job.cpp:291` |
| `mapMarkers` | list<int> | 空 | 地图标记 id；**未序列化** | `Job.hpp:69`，`Job.cpp:416-430` |
| `fireAllowed` | bool | false | 是否允许目标格有火；**未序列化** | `Job.hpp:70`，`Job.cpp:55` |
| `name` / `tasks` / `internal` | string / vector<Task> / bool | — / 空 / false | 展示名、任务序列、内部作业标志（内部作业失败不重入 JobManager） | `Job.hpp:73-75`，`Job.cpp:59-61` |
| `statusEffects` | list<StatusEffectType> | 空 | 执行者附带状态（如 BRAVE） | `Job.hpp:158` |

> 版本：`BOOST_CLASS_VERSION(Job, 1)`；v1 仅新增 `statusEffects`（`Job.hpp:162`，`Job.cpp:463-470`）。

### 1.2 生命周期与状态机（核实版）

```
Job 创建（调用方 shared_ptr）
 │  JobManager::AddJob(job)                 [JobManager.cpp:44-62]
 │    ├─ !job->Attempt()                     → failList.push_back；return    [47-51]
 │    ├─  job->OutsideTerritory()           → failList                       [47-51]
 │    ├─  job->InvalidFireAllowance()       → failList                       [47-51]
 │    ├─  job->PreReqsCompleted()           → availableList[priority]         [53-57]
 │    └─  else  job->Paused(true)           → waitingList                     [58-61]
 │
 │  JobManager::AssignJobs()  每 tick 25Hz   [JobManager.cpp:376-518]
 │    └─ 匈牙利匹配 → job->Assign(npcUid) → NPC::StartJob(job)              [477-494；expert 同构 499-513]
 │         StartJob 先 TaskFinished(TASKOWNDONE)（中止旧作业）              [NPC.cpp:1656-1658]
 │         需要工具且未持有时，在 tasks 头部插入 5 个任务：FIND/MOVE/TAKE/WIELD/FORGET [1660-1672]
 │
 │  NPC::Think() 约 5Hz 推进 taskIndex；TaskFinished()                       [NPC.cpp:655-1654, 208-266]
 │    ├─ TASKSUCCESS：taskIndex 走完 → job->Complete() → pop_front            [221-228]
 │    └─ 失败：剥掉 addedTasksToCurrentJob 个前插任务                           [231-234]
 │             if(!job->internal) JobManager::CancelJob(job, msg, result)    [235]
 │             pop_front；DropItem(carried)；清 foundItem                    [236-243]
 │
 │  JobManager::Update()  1Hz (time % 25 == 0)                              [Game.cpp:1259, JobManager.cpp:172-249]
 │    ├─ waitingList：Removable() → erase                                    [177-180]
 │    │     PreReqs 非空且全完成 → Paused(false)                             [184-187]
 │    │     !Paused() → AddJob(job) + erase                                  [189-193]
 │    │     仍 Paused：无父且 preReqs 非空 → 逐个 preReq->Paused(false)        [197-207]（反向唤醒）
 │    │               无父无 preReqs → Paused(false)                          [208-210]
 │    ├─ availableList：Completed() && PreReqsCompleted() → erase            [215-232]
 │    ├─ toolJobs 清失效 weak_ptr                                           [235-243]
 │    └─ failList：逐项 job->Fail()                                          [245-248]
 │
 │  failure path: CancelJob：Assign(-1), Paused(true), 入 waitingList，
 │                从 availableList 移除，清 toolJobs 登记                  [JobManager.cpp:64-99]
 │  Fail(): completion=FAILURE；递归 parent->Fail()；Remove()                [Job.cpp:221-226]
```

几个容易被忽略、但对正确理解行为很关键的细节：

- **失败重试计数只增不减**：`Attempt()` 是 `if (++attempts > attemptMax) return false;`（`Source/Task/Job.cpp:166-169`）。缺省的 `attemptMax=5` 意味着“首次入队 + 5 次重试 = 最多 6 次入队”；`Attempts(1)`（如入库作业）表示“只有首次机会”；`Attempts(50)`（如砍树，`Source/Mechanism/StockManager.cpp:160`）表示可重试很久；`Attempts(3)`（拆建筑，`Source/Mechanism/Construction.cpp:963`）表示 4 次。`Attempts(int)` 实际写 `attemptMax`，`Attempts()` 读 `attempts`（`Job.cpp:161-165`），命名极具误导性。
- **`RemoveJob(Action,Coordinate)` 的 `Attempts(0)` 技巧**：先找任意 task 匹配 `action&&target==location` 的作业，对在岗的调用 `npc->AbortJob(job)`，不在岗的从两个队列直接 erase；匹配到的作业被 `Attempts(0)`，之后一旦失败被 CancelJob 送回重试队列时 `++attempts > 0` 必然失败（`JobManager.cpp:520-553`，尤其 538-541）。这是“外部标记删除”而非直接析构在岗作业的折中方案。
- **`Fail()` 会递归父作业**：`completion=FAILURE; if(parent) parent->Fail(); Remove();`（`Job.cpp:221-226`）。`Removable()` 要求 `waitingForRemoval && PreReqsCompleted()`（`Job.cpp:156-159`）。由于“已完成或已失败”都算 `Completed()`（`Job.cpp:105-108`），因此父子作业的清理必须等整条前置链都落定；失败会沿 `parent` 链自底向上传染。
- **`OutsideTerritory()` 是“任一任务出界即整单失败”**：只要有一个 task（`target` 不在图内时退回 `entity` 坐标）在领地外就返回 true，`AddJob` 直接送 failList（`Job.cpp:295-313`、`JobManager.cpp:47-51`）。需要越域的作业必须显式 `DisregardTerritory()`（伐木、运水、逃生、Migrate 都这么做）。
- **`InvalidFireAllowance()`**：未 `AllowFire()` 且任一任务目标格上有火 → 拒绝入队（`Job.cpp:321-342`）。这解释了为什么 `CreatePourWaterJob` 会调用 `AllowFire()`（`Job.cpp:389`）。
- **`Job::Remove()` 不是删除**，只是置 `waitingForRemoval`（`Job.cpp:151-154`）；实际 erase 由 1Hz `Update()` 或 `RemoveJob` 完成。因此 UI 上“已取消”和“物理销毁”之间最多有 1 秒延迟。

### 1.3 显式预留体系：五类资源、五种机制

Goblin Camp **没有统一资源锁/预约管理器**，预留散落在 7 处字段与方法中：

| 资源 | 预留表示 | 占用 | 释放 | 锚点 | 备注 |
|---|---|---|---|---|---|
| 任意 Entity（物品/树/建筑/货架） | `Entity::reserved` 单 bool | `Job::ReserveEntity()` | `UnreserveEntities()` / `~Job` | `Source/Entity/Entity.cpp:47,53-54`；`Job.cpp:186-204` | **单布尔，不可重入计数**：两个作业对同一实体各 `Reserve(true)`/`Reserve(false)` 会互相踩，靠“先到先得 + 流程约定”规避 |
| 货架格 | `Stockpile::reserved[Coordinate]` + `Job::reservedSpot` | `ReserveSpot(sp,pos,type)` | `UnreserveSpot()` / `~Job` | `Job.cpp:206-219`；`Stockpile.cpp:531-554` | 只在单 Stockpile 内有效 |
| 容器空间 | `Container::reservedSpace` + `Job::reservedContainer/reservedSpace` | `ReserveSpace(cont,bulk)` | `~Job` 里 `ReserveSpace(false,reservedSpace)` | `Job.cpp:269-280,71-73`；`Container.cpp:133-137` | 与 `reserved` 并用；`Full()` 把 reservedSpace 算进容量 |
| 工具配额（全局） | `JobManager::toolJobs[ItemCategory]` 列表 | `AssignJobs` 匹配成功后 push | `CancelJob`/`Update` 失效清理 | `JobManager.cpp:371-372,480-483,235-243` | 配合 `maxToolJobs[i] = CategoryQuantity - toolJobs[i].size()` 限流（`378-381`） |
| 地图地面标记 | `Map::marks` + `Job::markedGround` | `MarkGround(coord)` | `~Job` 里 `Unmark` | `Job.cpp:286-290,74-76`；`Map.cpp:304-305` | 用于“一块地只能派一个挖/耕作业” |
| 地图标记（UI） | `Map::mapMarkers` + `Job::mapMarkers` | `AddMapMarker` | `~Job` 里 `RemoveMarker` | `Job.cpp:315-318,77-80` | id 列表未存档 |
| 连通实体（工坊/生殖池等） | `Job::connectedEntity` | `ConnectToEntity()` | `~Job` 里 `connectedEntity->CancelJob()` | `Job.cpp:68,263-267` | 析构回调，见 3.8 |

设计要点与坑：

1. **预留是“尽力而为”的单层标志，不是计数信号量**。`Entity::Reserve(bool)` 直接赋值（`Entity.cpp:53`），所以正确的用法约定是“每个实体同时只有一个预留者”，由创建作业时的 `Reserved()` 检查（如 `JobManager.cpp:390`、`Stockpile.cpp:128`、`Game.cpp:1228`）来保证。任何“先检查后预留”的代码若跨 tick 没有原子性，就可能重复占用 `[推断]`。
2. **构造/析构时的自动预留与自动释放**：`Game::StockpileItem` 在创建 `stockJob` 后 `ReserveSpot`、`ReserveSpace`、`ReserveEntity`（`Game.cpp:1435-1445`），`~Job()` 统一释放；所以只要 `std::shared_ptr<Job>` 生命周期受控，预留就不会泄漏。但 `RemoveJob` 的在岗分支绕过析构，靠 `NPCEndJob` 后作业自然从队列移除才析构 `[归纳]`。
3. **`~Job` 的连接回调是双刃剑**：`connectedEntity` 是 `weak_ptr<Entity>`，析构时若仍存活就 `CancelJob()`（默认 index 0）。对工坊这是续杯机制；对 `Stockpile`/`FarmPlot` 等继承 `Construction::CancelJob` 的对象，由于 `jobList` 为空，调用基本无副作用（走 `Condition<=0`/`dismantle` 分支判断，`Construction.cpp:296-315`）；对 `SpawningPool` 会 `--jobCount`（`SpawningPool.cpp:289-291`）。

### 1.4 显式预留之外：`internal` 作业与 NPC 本地的“隐性任务链”

NPC 自己还会构造不经过 JobManager 的**内部作业**（`job->internal = true`）：`Idle`（`Source/Entity/NPC.cpp:1628-1652`）、`Flee`（`1601-1626`）、`Huh?`（醉酒，`1589-1600`）、`Leave`（阵营超时，`Source/Mechanism/Faction.cpp:206-213`）、`Follow orders`（小队，`NPC.cpp:1900`）、`Patrol`/`Destroy building`/`Attack settlement`/`Steal`（阵营，`Faction.cpp:215-300`）、`Migrate`（事件，`Source/Mechanism/Events.cpp:370-395`）、饥饿/口渴/疲劳内部作业（`NPC.cpp:268-406`）、`Jump into water` 等。

- `internal` 只影响一件事：失败时**不**调用 `JobManager::CancelJob`（`NPC.cpp:235`），因此不会重试，也不会进 waitingList。
- 内部作业的“WAIT 计时”语义：`case WAIT: if (++timer > currentTarget().X()) { timer=0; TaskFinished(SUCCESS); }`（`NPC.cpp:783-786`）。每执行一次 Think 迭代（约 5Hz）计时 +1，所以 `WAIT(x)` 的实际时长约为 `x/5` 秒。代码里全是 `5*5`（5 秒）、`5*15`（15 秒）这类写法（`NPC.cpp:1960,1966`；`NPC.cpp:1647` 的 `Random::Generate(9)` 是 0..9 → 0..1.8 秒）。
- `NPC::Think()` 的节拍：构造时 `thinkSpeed = UPDATES_PER_SECOND/5 = 5`（`NPC.cpp:109`），每 tick `timeCount += 5`，循环条件为 `timeCount > 25`（严格大于）（`NPC.cpp:664-670`），稳态下每 5 tick 触发一次，即 5Hz；每次触发 `timeCount -= 25`。由于初始为 0，第一次触发在第 6 tick，之后每 5 tick 一次。`while` 内先后做：`React`（50% 概率，`Random::GenerateBool()`，`NPC.cpp:672`）、邻格非友军自动 `Hit`（`674-684`）、KILL 目标丢失判定（1/5 且无 LOS，`686-694`）、若 `!jobBegun` 则 `ValidateCurrentJob()`（`701-705`）、然后 `switch(action)`（`708` 起）。
- `NPC::Move` 的推进与节拍解耦：每 tick 都调用（`NPC.cpp:661`），`nextMove += MOVESPEED`（奔跑）或 `MOVESPEED/3`，每累计 >100 走一步（`NPC.cpp:1675-1722`）。`run` 由“是否在领地内”“是否处于攻击/逃跑/地形修饰”决定；移动速度还会被 `Map::GetMoveModifier(pos)` 与背包 `bulk` 扣减（`NPC.cpp:418-427`）。

### 1.5 重试与“僵尸作业”审计

- **子作业失败后 1–2 秒重试**：子作业失败 → `CancelJob` 入 waitingList 且 `Paused(true)`；它有 `parent`，所以 `JobManager::Update` 的 else 分支不会解冻它。解冻由父作业承担：父作业此时仍在 waitingList，且它是“无父 + preReqs 非空”，因此每次 `Update` 都会遍历其 `preReqs` 并 `Paused(false)`（`JobManager.cpp:197-207`）。下一次 1Hz `Update`（或本轮后续迭代）子作业被 `AddJob` 重试。若子作业 `attempts > attemptMax`，则进 `failList` → `Fail()` → 递归父 `Fail()` → 二者 `Remove()`；因 `Completed()` 为真，`Removable()` 成立后从 waitingList 清除。
- **死 uid 在等待队列里不清理**：`NPCWaiting` 是 O(n) 线性查重后 `push_back`（`JobManager.cpp:312-340`）；`NPCNotWaiting` 也是 O(n) 线性 `erase` 后返回（`342-369`）。`AssignJobs` 应用结果时若 `GetNPC(uid)` 返回空，`if (job && npc)` 为假，**既不 erase NPC uid 也不把 job 放回**（`JobManager.cpp:484-488`、`503-507`）——该 uid 会永久留在 `menialNPCsWaiting/expertNPCsWaiting` 中，每 tick 占矩阵一行，直到被 `NPCNotWaiting` 以同一 uid 调用。而 `NPC::Kill` 与 `Game::RemoveNPC` 都不调用 `NPCNotWaiting`（`NPC.cpp:1794-1831`，`Game.cpp:2174-2183`）；`ClearWaitingNpcs()` 存在但全仓库无调用者（`JobManager.cpp:371-374`）。因此长期运行后，等待向量可能含大量已死 uid，矩阵被无谓放大，且匹配出来的“空位”（值 1）会被占用 `[推断]`。
- **`NPCNotWaiting` 需要 `GetNPC(uid)` 成功才执行**（`JobManager.cpp:344-348`）：如果 NPC 先被 `RemoveNPC` 再调用，同样无效。
- **取消不归还 `attempts`**：`JobManager::CancelJob` 只做 `Assign(-1)`、`Paused(true)`、入 waitingList、移除 availableList 与 toolJobs 登记（`JobManager.cpp:64-99`），`attempts` 不清零；这使 `Attempts(1)` 类作业“一次失败即死”。
- **`GetJob(int)` 是死代码**：全仓库除声明/定义外无调用（`JobManager.cpp:147-170`，`JobManager.hpp:42-44`）；`RemoveJob(Action,Coordinate)` 是唯一按条件删作业的入口，注释自警“Can remove more than was intended, use with caution”（`JobManager.hpp:51`）。
- **`JobManager::Reset()` 与 `JobManager::Inst()`**：`Update` 的处理严格按 waitingList → availableList → toolJobs → failList 的顺序，故“本轮 Fail 的父作业”最早下一轮才被 `Removable()` 清理 `[归纳]`。

### 1.6 端到端示例：玩家放置一座“锯木坑（Saw pit）”

1. UI 调 `Game::PlaceConstruction(target, type)`（`Source/Util/Game.cpp:133-243`）。
2. 先按 `Construction::Presets[type].materials` 逐项调用 `FindItemByCategoryFromStockpiles(cat, target, EMPTY)` 找材料并临时 `Reserve(true)`；找不到任何一项则全部解预留并红字提示，不创建任何作业（`Game.cpp:137-157`）。
3. 找到后创建施工 `buildJob`（expert 类，`menial=false`，`DisregardTerritory`），tasks 为 `MOVEADJACENT` + `BUILD`，并逐材料建 pickup 子作业（`menial=true`，`Parent(buildJob)`，并加入 `buildJob->PreReqs()`；tasks 通常为 `FIND(EMPTY)` + `MOVE` + `TAKE` + `MOVE` + `PUTIN`）（`Game.cpp:217-240`）。
4. 先 `AddJob` 每个子作业，再 `AddJob(buildJob)`。子作业若材料存在则立刻进 availableList；`buildJob` 因 preReqs 未完成而进 waitingList 并 `Paused(true)`（`JobManager.cpp:44-62`）。
5. 下一个 tick 的 `AssignJobs` 把子作业按“距离最近的空闲 NPC”匹配出去（见第 2 节）。NPC 逐 task 执行：`FIND` 找到库存里的材料并 `ReserveEntity`；`TAKE` 拿起；`PUTIN` 放入建筑自带的 `materialsUsed` 容器；`TaskFinished(TASKSUCCESS)` 使子作业 `Complete()`。
6. 1Hz `JobManager::Update`：子作业从 availableList 清除并析构（释放预留）；`buildJob` 的 `PreReqsCompleted()` 变真 → `Paused(false)` → `AddJob` → availableList。
7. `AssignJobs` 把 `buildJob` 分给专家 NPC；NPC 走到相邻格执行 `BUILD`：`Construction::Build()` 令 `condition` 从 `-maxCondition` 逐次 +1，过 0 后一次性扣材料并切换地图（见 3.8），`TaskFinished` 完成，`~Job` 调 `connectedEntity` 无（施工 job 未 Connect），结束。

这条链说明：**预留 + 前置链 + 1Hz 轮询 + 25Hz 匹配**四者缺一不可；其中“施工 job 的 pickup 子作业通过 `Parent` 关联，但作业体本身不保存 child 的 shared_ptr，只保存 weak_ptr，child 的存续完全依赖 `JobManager` 的两张队列”。

---

## 2. 工人—工作匹配：被误称为“20×20”的匈牙利算法

### 2.1 调用位置与频率

- 唯一调用点：`Game::Update()` 中 NPC 遍历之后、清除死亡 NPC 之前，每 tick 无条件执行（`Source/Util/Game.cpp:1187`）。
- `AssignJobs()` 内部按 `i = 0..3`（VERYHIGH→LOW）遍历优先级；只要 `expertNPCsWaiting` 或 `menialNPCsWaiting` 非空就继续（`JobManager.cpp:383`）。每个优先级里，先收集最多 20 个 menial 作业与最多 20 个 expert 作业（`390-405`）；只有“待派作业非空”才建矩阵（`406-411`）。
- 因此最坏情况每 tick 8 次求解（4 优先级 × 2 类），即 200 次/秒；实际因为高级优先作业少、且多数队列为空，通常远低于此 `[推断]`。

### 2.2 候选收集规则

对 `availableList[i]` 顺序扫描（`JobManager.cpp:388-405`）：

- 条件一：`Assigned() == -1 && !Removable()`（未被派且不是待删）。
- 条件二：`!RequiresTool()` 或 `maxToolJobs[cat] > 0`；若需要工具，则占用一格 `maxToolJobs[cat]`。其中 `maxToolJobs[cat] = StockManager::CategoryQuantity(cat) - toolJobs[cat].size()`（`378-381`）——按**库存中的工具类别数量**减去**已被在岗作业占用的工具数**，是粗粒度的“工具够不够”限制。
- 条件三：`Menial()` 进 `menialJobsToAssign`，否则 `expertJobsToAssign`；各自上限 20（`395-405`）。
- 注意 `menial` 是 `Job` 构造参数，默认 `true`（`Job.hpp:57`）；`expert` 类作业在创建时显式传 `false`（如施工 `Game.cpp:217` 附近、生产 `Construction.cpp:835`）。

等待侧 `menialNPCsWaiting/expertNPCsWaiting` 的入队由 `NPCWaiting(uid)` 完成，出队由 `NPCNotWaiting(uid)` 或匹配应用时 `erase` 完成；分类依据是 `npc->Expert()`（`JobManager.cpp:316-339`）。`NPC::Expert()` 是 NPC 的 `expert` 布尔字段，由预设/子类型决定（`NPC.cpp:1780-1781`）。NPC 在什么时候进入等待队列？在 NPC 无当前作业、无小队任务、无阵营任务时 `FindJob` 内部调用 `NPCWaiting(uid)` 后返回 false（`NPC.cpp:2016-2023`，`FindJob` 由阵营/预设 AI 回调）。也就是说，**等待队列本质上是“上一 tick 仍在找活的空闲 NPC 名单”**，每 tick 都可能被重新补齐 `[归纳]`。

### 2.3 代价矩阵构造

矩阵为 `boost::numeric::ublas::matrix<int>(N, N)`，`N = max(待派作业数, 等待 NPC 数)`（`JobManager.cpp:408-411`）。行 = NPC（`x`），列 = 作业（`y`）：

| 条件 | 矩阵值 | 锚点 |
|---|---|---|
| `x >= NPC数` 或 `y >= 作业数`（越界填充） | `1` | `JobManager.cpp:419-422, 434-437` |
| `GetNPC(uid)` 为空，或 `job->tasks` 为空，或首任务 target 为 `(0,0)` | `1`（判为“无目标”） | `423-429, 438-445` |
| 正常格子 | `10000 - Distance(job->tasks[0].target, npc->Position())` | `430-433, 446-449` |
| 作业 `RequiresTool()` 且 NPC 未持该类工具 | 再 `-= 2000` | `451-458, 460-467` |

- `Distance` 是曼哈顿距离（`Include/Goblin/Geometry/Coordinate.hpp:305-328`）。权值 = 10000 − 曼哈顿 → 越近越大；最大权匹配等价于“总距离最小”。
- 空位填 **1** 而不是 0：保证“匹配空位”的收益（1）仍大于“严重惩罚后的真实格子”（距离 > 8000 且 −2000 时为负），因此算法宁愿让人/岗空置也不强配坏组合 `[推断]`。10000 的尺度决定了地图尺寸远小于 10000，正常格恒为正（`Game::GenerateMap` 生成的地图远小于 100，`Game.cpp:1555` 起）；工具惩罚 −2000 只是在“同距离量级”内把无工具者排到后面，**并不会阻止**它被派去拿工具（因为 `StartJob` 会前插 FIND/WIELD 任务）。
- 一个一致性问题：`Task` 默认 `target = (-1,-1)`（`Task.hpp:24`），而矩阵用 `(0,0)` 作为“无目标”判定（`JobManager.cpp:428-429`）；若某作业首任务的 target 忘记赋值而保留默认 `(-1,-1)`，会得到 `10000 - Distance((-1,-1), pos)` 的异常高分 `[推断]`。代码中创建任务基本都显式给了 target。
- `tasks[0]` 被当作“作业代表位置”：这意味着如果首任务是 `FIND`（target 常为当前位置或物品位置），匹配距离只按该 FIND 目标算，而非真正的“最终目的地”。“FIND 类作业（如入库/取物）的匹配精度依赖创建者把 target 设成合理值”——入库作业首任务是 `MOVE(item->Position())`（`Game.cpp:1440-1442`），所以按物品位置匹配；生产 pickup 作业首任务 `FIND(Center(), ...)`（`Construction.cpp:842-844`），按工坊中心匹配。

### 2.4 求解器：最大权 Kuhn–Munkres（O(N³)）

`FindBestMatching(boost::numeric::ublas::matrix<int> costs)`（`Source/Task/KuhnMunkres.cpp:19-147`）：

- **按值传参**：矩阵整块拷贝进入函数（每次 AssignJobs 两份：menial、expert），`N×N` 个 int 的拷贝开销随 N 线性平方增长。
- 经典 Hungarian 的“对偶标号 + 增广路”写法：`lx[x]=max_y costs(x,y)`、`ly=0`（20-31）；`xy[x]`、`yx[y]` 为匹配对（20、62-89）；每轮找一个未匹配行 x 作 root，BFS 式扩展等势边（`costs(x,y)==lx[x]+ly[y]`，62），否则以 `delta=min slack` 调整标号（90-110）；找到未匹配列 y 后沿 `prev` 回溯增广（133-140）。
- 返回 `vector<int> xy`：`xy[x]=匹配到的列号`，未匹配为 -1（143-146）。
- 依赖 `costs` 是方阵（`size1()` 即 N）；对负权不敏感（只要 `lx` 初始化为行最大值即可保持可行），因此 −2000 惩罚格也能正确参与。
- 性能：标准 Kuhn–Munkres 每轮增广 O(N²)，共 N 轮 → O(N³)。常数不小（每轮重置 S/T/prev、slack 初始化 N²、内部多次 O(N²) 松弛）。代码在 `while(numMatched < n)` 中每次只增广一个 root（31-33、129），因此最坏 N 次 BFS，每次 O(N²)。

### 2.5 结果应用

对 menial 与 expert 各执行一遍（`JobManager.cpp:477-513`）：

```
for (i = 0, n = 0; n < waitingNPCs.size(); i++, n++):
    jobNum = assignments[i]                         // 第 i 行（第 i 个 NPC）匹配到的列
    if (jobNum < jobsToAssign.size()):
        npcNum = waitingNPCs[n]; job = jobsToAssign[jobNum]; npc = GetNPC(npcNum)
        if (job && npc):
            job->Assign(npcNum)
            waitingNPCs.erase(begin + n); --n       // 原地删除，下一轮同下标
            if (job->RequiresTool()) toolJobs[cat].push_back(job)
            npc->StartJob(job)
```

要点：
- 这里的 `i` 是矩阵行号（=等待 NPC 在向量中的原始位置），`n` 是删除后的当前下标；两者起初相等，每删一个后 `i` 继续 +1 而 `n` 因 `--n` 抵消下一次 `n++`，从而“行号与未删元素对齐” `[归纳]`。这种“倒腾下标”的写法脆弱但正确。
- 匹配到越界列（`jobNum >= jobsToAssign.size()`，即空位/占位列）时不做任何事，NPC 留在等待向量里；由于下一次 `AssignJobs` 还会重算，它下 tick 继续参与（因此**空位 NPC 不会“休息”，而是每 tick 重算**）。
- 一个隐藏假设：匹配结果里，不同行不会映射到同一列（匈牙利保证），所以 `jobsToAssign[jobNum]` 不会被两个 NPC 抢；既有 `job->Assigned() == -1` 过滤在收集时已经完成。
- `GetNPC(npcNum)` 若为空（NPC 已死但 uid 未清）则 `if (job && npc)` 为假，不 erase——即 1.5 所述的“僵尸 uid”问题。

### 2.6 性能与局限（可迁移视角）

- **规模**：真实矩阵 N = max(jobs≤20, waiting NPC 数)。当营地有 150 个空闲平民（常见于后期，`GetNPCCount` 无上限）时，menial 矩阵就是 150×150；最坏每 tick 4 次 × O(150³) ≈ 13.5M 基本操作 × 常数，再乘 25Hz，数量级达到 3×10⁸/s `[推断]`。主循环用 `sleepMilli` 补帧，摆脱不了单线程瓶颈（见第 4 节）。代码里的 20 上限只限制了列，没有限制行。
- **常数**：方阵补齐（即使只有 1 个作业和 100 个 NPC 也建 100×100）；按值拷贝 `matrix<int>`；`ublas::matrix` 索引无内联优化保证 `[推断]`。
- **权重与语义**：仅用曼哈顿距离和“首任务位置”；不考虑路径实际长度、地形代价、工具获取耗时、NPC 当前饥饿/疲劳、领地/危险；工具惩罚 −2000 是经验值。`Distance` 与寻路完全脱钩。
- **空位权重 1 的副作用**：如果某 NPC 距离超过 7999 会被算成 1 以下的负值 → 算法可能让**所有** NPC 都不选该作业（空缺），而不是长途跋涉 `[推断]`。真实地图远小于 8000 时无影响。
- **频率**：每 tick 一次；但“等待队列”由 NPC 的 `FindJob` 每 5Hz 才刷新（`Think` 里），意味着刚空闲的 NPC 最迟约 0.2 秒后才进入匹配 `[推断]`。
- **改进建议（迁移到自研）**：① 行侧也截断（按距离取最近的 K 个 NPC）或改用稀疏匹配；② 用增量距离矩阵/缓存；③ 把“作业侧上限”与“全局上限”分开；④ 用多级策略：先按距离/优先级建候选，再对小规模子矩阵精确求解；⑤ 求解前清除死 uid（`ClearWaitingNpcs` 式重建）。

### 2.7 小结

Hungarian 匹配部分实现正确、能给出“总距离最小”的一对一派单，是 Goblin Camp 作业系统里最“学术”的一段。但工程上它是**固定频率、方阵、无规模上限的 O(N³) 组件**，且与寻路/地形无关。迁移时应保留“最大权二分匹配”的思路，但把规模控制、权重语义和触发频率作为一等公民设计。

---

## 3. StockManager：最低库存自动派单经济

### 3.1 StockManager 字段与数据来源

`Include/Goblin/Mechanism/StockManager.hpp:37-64` 给出核心字段：

| 字段 | 类型 | 作用 | 锚点 |
|---|---|---|---|
| `categoryQuantities` | map<ItemCategory,int> | 按类别计数（玩家阵营物品） | `StockManager.hpp:41` |
| `typeQuantities` | map<ItemType,int> | 按类型计数；-1 表示“未见过” | `StockManager.hpp:42` |
| `minimums` | map<ItemType,int> | 玩家设置的最低库存（默认 0） | `StockManager.hpp:43` |
| `producables` | set<ItemType> | 在库存面板可见/可设下限的物品 | `StockManager.hpp:44` |
| `dumpables` | set<ItemType> | 可倒入生殖池回收的无机物（未存档，见 3.9） | `StockManager.hpp:45` |
| `producers` | map<ItemType,ConstructionType> | 物品→生产建筑 | `StockManager.hpp:46` |
| `workshops` | multimap<ConstructionType,weak_ptr<Construction>> | 已建成工坊索引 | `StockManager.hpp:47` |
| `fromTrees` / `fromEarth` | set<ItemType> | 需砍树/捡沼铁获取的物品 | `StockManager.hpp:48-49` |
| `designatedTrees` | list<weak_ptr<NatureObject>> | 玩家标定的可砍树 | `StockManager.hpp:50` |
| `treeFellingJobs` | list<pair<weak_ptr<Job>, weak_ptr<NatureObject>>> | 活跃伐木 job | `StockManager.hpp:51` |
| `designatedBog` | set<Coordinate> | 玩家标定的沼铁点 | `StockManager.hpp:52` |
| `bogIronJobs` / `barrelWaterJobs` | list<weak_ptr<Job>> | 活跃沼铁/装水桶 job | `StockManager.hpp:53-54` |

`Init()`（`Source/Mechanism/StockManager.cpp:62-128`）在 `StockManager` 构造时执行（`StockManager.cpp:54-57`；由于 `Inst()` 懒构造，`Reset()` 删除实例后首次访问会重新 `Init()`）：

1. `categoryQuantities/typeQuantities` 全部初始化为 `-1`（64-73）。-1 的含义是“未发现/不出现在库存表”，UI 只显示 `TypeQuantity(itemType) > -1` 的行（`Source/User/Interface/StockManagerDialog.cpp:41-46`）。
2. **硬编码特例**：名字为 `Bog iron` 或 `Water` 的物品直接加入 `producables`；`Bog iron` 加入 `fromEarth`；并 `UpdateQuantity(item, 0)` 使其可见（`StockManager.cpp:82-90`）。注释坦承“for now. TODO: Think about this”。
3. 遍历 `Construction::Presets[*].products`：产物→`producables`，登记 `producers[item]=construction`（92-103）。
4. 若仍无生产者，遍历 `NatureObject::Presets` 中 `tree` 的 `components`：作为树成分的物品→`producables` 且 `fromTrees`，并 `UpdateQuantity(item,0)`（105-119）。
5. 不属于 `Misc.` 类别的物品也加入 `producables`（UI 可显示）（120-121）。
6. 非 `organic` 且非 `Seed` 类别的物品加入 `dumpables`（123-126）。

### 3.2 库存计数钩子：由 Item 生命周期增量维护

- `Item::Item(...)` 构造时不加计数；`~Item()` 若 `faction == PLAYERFACTION` 则 `UpdateQuantity(type, -1)`（`Source/Entity/Item.cpp:119-126`）。
- `Item::SetFaction(int)`：离开玩家阵营 `-1`，进入玩家阵营 `+1`（`Item.cpp:540-547`）。因此建造完成时 `Build()` 对材料 `SetFaction(-1)`（`Construction.cpp:220`）会立即扣减库存；被拆/烧返还 `SetFaction(PLAYERFACTION)` 则恢复计数。
- `StockManager::UpdateQuantity`（`StockManager.cpp:323-351`）：越界保护 → 若 `typeQuantities[type] == -1` 则先置 0 并调用 `Game::UpdateFarmPlotSeedAllowances(type)`（给所有 FarmPlot 的 `allowedSeeds` 增加该种子键，默认 false，`Game.cpp:2683-2695`）→ `typeQuantities[type] += quantity`；再对 `Item::Presets[type].categories`（含父类展开后的集合，见 6.1）逐个更新 `categoryQuantities`。
- **关键隐含前提**：`Item` 的构造/析构与 `SetFaction` 是唯一的计数入口，所以容器内的物品也各自计数（`Container` 里的 Item 是独立对象）；**从存档恢复的物品不会触发构造期计数**（Boost 直接填字段），因此读档后必须靠 `StockManager` 自己存档的 `typeQuantities/categoryQuantities` 恢复（见 6.5）——这正是 `StockManager::save/load` 保存这些 map 的原因（`StockManager.cpp:433-465`）。
- 潜在陷阱：若某物品最初在非玩家阵营存在，后通过 `SetFaction(PLAYERFACTION)` 进入，`typeQuantities[type]` 可能仍是 -1，`UpdateQuantity` 会走“首次发现”路径并置 0；这没问题。但同一物品 `~Item` 若在 `faction != PLAYERFACTION` 下析构则不扣减，与 `SetFaction` 对称。

### 3.3 `StockManager::Update()`：1Hz、按 160 个 ItemType 逐个计算

`Game::Update` 中 `if (time % 25 == 0) StockManager::Inst()->Update();`（`Game.cpp:1257`）。`Update()` 主体（`StockManager.cpp:130-321`）：

对每个 `type`（0..Item::Presets.size()-1，当前 160）：

```
difference = minimums[type] - typeQuantities[type]           // 正数=缺口，负数=过剩
if (type ∈ producables && minimums[type] > 0 && difference > 0):
    difference = max(1, difference / Item::Presets[type].multiplier)   // 按一次生产产出倍数折算
    ├─ fromTrees:  difference -= treeFellingJobs.size()       // ← 全局扣减（未区分树种/物品）
    │              遍历 designatedTrees，若该树 components 含 type：
    │                 建 "Fell tree"(MED, menial)：
    │                  Attempts(50), ConnectToEntity(tree), DisregardTerritory,
    │                  SetRequiredTool(Axe), tasks = MOVEADJACENT + FELL,
    │                 AddJob；--difference；登记 treeFellingJobs；并从 designatedTrees erase
    ├─ fromEarth:  difference -= bogIronJobs.size()
    │              若 designatedBog 非空：
    │                 for (i = bogIronJobs.size(); i < max(1, designatedBog.size()/100) && difference > 0; ++i)
    │                     随机选一个 designatedBog 坐标
    │                     建 "Gather bog iron"(MED, menial)：
    │                       DisregardTerritory, tasks = MOVE + BOGIRON + STOCKPILEITEM,
    │                     AddJob；登记 bogIronJobs；--difference
    ├─ type == "Water": difference -= barrelWaterJobs.size()
    │              若仍有缺口且 FindWater(Camp::Center()) 找到水格：
    │                 建 "Fill barrel"(MED, menial)：
    │                   DisregardTerritory, tasks = FIND(Barrel, EMPTY)+MOVE+TAKE+FORGET
    │                            +MOVEADJACENT(water)+FILL+STOCKPILEITEM,
    │                 AddJob；登记 barrelWaterJobs
    └─ 否则（工坊生产）：
           workshopCount = workshops.equal_range(producers[type]) 的元素个数
           若 >0:
             jobCount = min(max(1, difference / workshopCount), 10)     // 每工坊最多排队 10
             遍历该范围内每个工坊（&& difference > 0）：
                 jobsFound = 该工坊 jobList 中等于 type 的条目数
                 每个匹配条目 --difference
                 若 jobsFound < jobCount:
                     补 (jobCount - jobsFound) 个 AddJob(type)
                     每次 80% 概率 --difference（Random::Generate(9) < 8）
                     // 注释：Adds a bit of inexactness (see orcyness) to production
if (type ∈ dumpables && difference < (minimums[type] <= 0 ? 100 : minimums[type]) * -2):
    if (Random::Generate(59) == 0):                              // 1/60
        if (spawningPool 存活):
            item = FindItemByTypeFromStockpiles(type, spawningPool->Position())
            若找到：
                 建 "Dump <type>"(LOW)，Attempts(1), ReserveEntity(item),
                 tasks = MOVE(item)+TAKE+MOVEADJACENT(pool容器)+PUTIN(pool容器)
```

细节与缺陷核实：

- **`difference` 的整除**：`difference / multiplier` 向下取整，且 `max(1, ...)` 保证至少 1 个作业。所以缺口 1 个而 `multiplier` 为 3 时仍会排 1 次生产（产出 3 个）——过量是常态。
- **`fromTrees` 分支的计数偏差**：`difference -= treeFellingJobs.size()` 用的是所有树产品的伐木 job 总数，而不是“目标为 `type` 的伐木 job 数”（`StockManager.cpp:140`）。若一棵树同时产多种物品（如原木+树枝），一种物品的缺口会被另一种的伐木 job 抵扣 `[推断]`。
- **`designatedTrees` 遍历的迭代器跳跃**：`for (...; treei != designatedTrees.end() && difference > 0; ++treei)` 内部在命中时 `treei = designatedTrees.erase(treei);`（返回下一个），随后 for 自增又跳过一个元素（`StockManager.cpp:142-174`，erase 在 170）。结果每次命中都会“吞掉”后面的一个候选树 `[推断]`；若候选树连续排列可能漏砍。
- **沼铁冷却**：`for (int i = bogIronJobs.size(); i < max(1, designatedBog.size()/100) && difference > 0; ++i)` 决定一次 Update 最多补的 job 数受 `designatedBog.size()/100` 限制，至少 1；但循环体内每次 `--difference`，所以即使缺口巨大，每次也只按 `designatedBog/100` 补（`StockManager.cpp:176-190`）。
- **水桶分支每 Update 至多 1 个 job**（没有循环，只在 `difference > 0` 时 `AddJob` 一个，且 `difference` 未因成功建 job 再减，但靠 `barrelWaterJobs.size()` 抵扣）（`StockManager.cpp:192-211`）。且 `barrelWaterJobs` 每次 Update 都会清理失效 weak_ptr（`311-319`）。
- **工坊分支**：`difference/workshopCount` 是“每工坊目标待产数”，上限 10；`jobsFound` 统计的是**队列里所有该产品条目**（包括正在生产的那条），并逐个 `--difference`。因此“每工时最多排 10 个”本质上是池化限流。`Random::Generate(9) < 8` 给每次加队 20% 概率不扣 `difference`，即有时会多排，制造“兽人效率”的波动（`StockManager.cpp:212-247`，尤其 242）。
- **脆弱点**：`worki->second.lock()->JobList()` 无空检查（`StockManager.cpp:229-236`）；`UpdateWorkshops(false)` 在析构回调里只删“第一个 `!lock()` 的 weak_ptr”就 break（`358-378`）。若 weak_ptr 悬空而未被清理，`Update` 这里可能对空 `shared_ptr` 解引用 `[推断]`。
- **`dumpables` 判定**：`difference < (minimums[type] <= 0 ? 100 : minimums[type]) * -2`，即“最低库存为 0 时数量 > 100，或最低库存 m>0 时数量 > m*2 才考虑倾倒”；每 Update 对每个类型有 1/60 概率尝试，且需要生殖池存在（`StockManager.cpp:251-274`）。生殖池的 `Dump corpse` 作业则是独立路径（3.8）。
- **更新后的 weak_ptr 清理**（`StockManager.cpp:277-321`）：`treeFellingJobs` 失效时若树还在，把树**放回** `designatedTrees`（即“砍树作业被取消则重新标记”，280-291）；`bogIronJobs`、`barrelWaterJobs` 直接 erase 失效项。
- **`AdjustMinimum` 无调用者**；`SetMinimum` clamp 到 ≥0（`StockManager.cpp:382-389`）；UI 用 spinner 直接绑定 `SetMinimum`（`StockManagerDialog.cpp:76-77`）。

### 3.4 物资入库决策 `Game::StockpileItem`

`Game::StockpileItem(item, returnJob, disregardTerritory, reserveItem)`（`Game.cpp:1349-1462`）是“自由物品 → 库存格”的唯一入口：

1. 前置：`(!reserveItem || !item->Reserved()) && item->GetFaction() == PLAYERFACTION`（1353）。
2. 物品类型：若物品是**非空容器**，按容器内“第一个物品”的类型选库（1363-1371）；若是**空容器**，则用 `useDemand = true`（1372）。
3. 遍历全部 `staticConstructionList`，筛出 `stockpile == true`、`Allowed(specificCategories)`、`!Full(itemType)` 的库（1375-1396）：
   - 正常物品：距离 = `Distance(sp->Center(), item->Position())`，取最小（1388-1392）。
   - 空容器：距离 = `(INT_MAX - 2) - sp->GetDemand(category)`，即**需求最高者优先**；并列时再比实际距离（1385-1392）。
4. 优先级（1409-1418）：
   - `Food` 类别恒 `HIGH`。
   - 其他：`stockDeficit = (float)TypeQuantity(itemType) / (float)Minimum(itemType)`：
     - `>= 1.0` → `LOW`（库存已够）；
     - `> 0.25` → `MED`；
     - 否则 `HIGH`（库存很低或最低库存为 0）。
   - **除零陷阱**：`Minimum == 0` 时 0/0 = NaN 或 x/0 = inf；比较结果取决于 IEEE（NaN 全部比较为 false → 落到 `HIGH`；x/0=+inf → `LOW`）`[推断]`。即“未设置最低库存的物品默认 LOW 优先级入库”，这与“只给设了最低库存的物品加速”相比不够直观，但不崩溃。
5. 建 `stockJob`：`Attempts(1)`、`ConnectToEntity(nearest)`、`ReserveSpot(nearest, target, item->Type())`；若 `fitsin >= 0` 则在目标库里 `FindItemByCategory(fitsin, NOTFULL, item->GetBulk())` 找容器，找到则 `ReserveSpace(container, bulk)` 且目标改为容器坐标；否则目标用 `nearest->FreePosition()`（1420-1440）。
6. 任务序列：`MOVE(item pos)` → `TAKE(item pos, item)` → `MOVE(target)` → `PUTIN(target, container 或 nearest->Storage(target))`（1440-1447）。
7. 除非 `returnJob`，立即 `AddJob`；否则返回该 job（`Game::RebalanceStockpiles` 用它做“转库”）（1455-1458）。

触发入库的时机（`Game.cpp:1217-1246`）：每 tick 检查 `Random::Generate(25*5 - 1) == 0`（即 1/125 概率 ≈ 每 5 秒一次）或 `refreshStockpiles` 标志为真；`freeItems.size() < 100` 时检查全部自由物品，否则只检查 `max(100, size/4)` 个随机自由物品。候选条件为 `!Reserved() && 玩家阵营 && Velocity()==0`。每 tick 只触发“一次扫描”，不是固定节拍；因此 5 秒是一个平均值（注释亦如此写）。

### 3.5 Stockpile：库位、库存格容器与需求模型

`Stockpile` 继承 `Construction` + `ContainerListener`（`Include/Goblin/Mechanism/Stockpile.hpp:31`）。构造（`Stockpile.cpp:37-68`）：

- 每个货架格是一个 `Container(target, -1, 1000, -1)`（容量 1000、`specificCategory=-1`），首格直接放入 `containers`；其余格由 `Expand()` 逐步增加（`Stockpile.cpp:349-384`）。
- `amount[cat]`、`allowed[cat]` 全部初始 0/true；对父类名为 `Container` 的类别，`limits[cat]=100`、`demand[cat]=0`、`lastDemandBalance[cat]=0`（`Stockpile.cpp:52-62`）。
- `condition = maxCondition`（直接算“已建成”）；构造时还会 `Camp::UpdateCenter`、`Camp::ConstructionBuilt`、登记统计（`64-67`）。

`ItemAdded/ItemRemoved`（`Stockpile.cpp:596-645`、`647-677`）——**需求模型的全部实现**：

- 加入物品：对该物品所有 `categories` 的 `amount[cat]++`。
- 若 `Presets[type].fitsin >= 0`（该物品可放入某类容器）：`++demand[fitsin]`——即“多了一个需要容器收纳的物品，对容器容量的需求 +1”。随后若 `|demand - lastDemandBalance| > 10`，调用 `Game::RebalanceStockpiles(fitsin, this)` 并更新基线（600-610）。这就是“某个库积压太多散货 → 让其他库把空容器调过来”的触发阈值（10）。
- 若加入的是 `Container` 类物品：递归 `ItemAdded` 容器内每个物品、`container->AddListener(this)`、`demand[specificCategory] -= Presets[type].container`（容器容量冲抵需求）；若容器为空：`container->Reserve(false)` 后 `Reorganize()`（611-634）。
- 移除物品：对称地递归移除容器内物品、`demand[specificCategory] += container`（注意源码是 `demand[category] = demand[category] - Presets.container`，即减去负数等于加回）、`--demand[fitsin]`、`amount--`（`647-677`）。
- `GetDemand(cat)` 返回 `max(0, demand[cat])`，未登记返回 -1（`809-814`）。`GetAmount(cat)` 直接 `amount[cat]`（`816-818`）。
- 空容器入库会立刻 `Reorganize()`（`821-847`）：扫描每个库格的 `*begin()`，若其可装（`fitsin>=0`）则找该库中 `NOTFULL` 的对应容器，建 `"Reorganize stockpile"`(LOW, `Attempts(1)`) 作业并 `ReserveSpace(container)`，把散货搬进去。

`Stockpile::FindItemByCategory(cat, flags, value)`（`Stockpile.cpp:108-229`）与 `FindItemByType`（`231-347`）是取物查询核心：

- **只看每格容器的第一个物品**（`*conti->second->begin()`，128/234）：这是“每个货架格最多一个物品/一个容器”的假设；若一个格容器里放了多件物品（例如拾取器一次只能放一个？实际 `PUTIN` 会放进同一个货架格容器），后续物品永远不会被扫描到 `[推断]`。对“容器内嵌套物品”则递归到容器内部遍历（152-166）。
- 循环提前结束条件 `itemsFound < amount[cat]`：`itemsFound` 只对匹配物品递增，而 `amount[cat]` 是逻辑库存数。该条件更像“早停提示”，不保证正确终止；若 `amount[cat]==0` 循环直接不执行 `[归纳]`。
- flags（`Include/Goblin/Mechanism/Stockpile.hpp:25-30`）：`NOTFULL`（容器未满且容量≥value）、`BETTERTHAN`（相对价值>value）、`APPLYMINIMUMS`（Seed 类在 `TypeQuantity <= Minimum` 时不取）、`EMPTY`（容器空且无 `reservedSpace`）、`MOSTDECAYED`（遍历全部取 decay 最小者；`AVOIDGARBAGE` 时垃圾类 +100 惩罚）。`MOSTDECAYED` 分支 `continue` 到底，最后返回 `savedItem`。
- 遍历顺序是 `std::map<Coordinate,...>` 的坐标字典序，**不是距离序、不是价值序**；跨库的“最近”由 `Game::FindItemByCategoryFromStockpiles` 决定（945-1005）：它线性遍历**全部** `staticConstructionList`，对每个 Stockpile 调 `FindItemByCategory`（或 `FindItemByType`），用距离（或 `BETTERTHAN` 的值）择优。源码两处 TODO 自承：“this currently checks every stockpile. We could maintain some data structure that allowed us to check the closest stockpile(s)”（`Game.cpp:942`、`970`）。

`ReserveSpot`（`531-554`）：把 `reserved[pos] = val`；`FreePosition()`（`485-529`）随机 1/4 概率找一个空位，找不到就 `Expand` 扩一格；`Full(itemType)`（`456-482`）综合容量与 `limits`；`SwitchAllowed/SetAllAllowed` 会触发 `Game::RebalanceStockpiles`（`561-594`，见 `Stockpile.cpp:580-590` 附近）。`RebalanceStockpiles(requiredCategory, excluded)`（`Game.cpp:2838-2857`）：遍历所有库，若 `amount[cat] > demand[cat]`（该库此类别“散货多于容器需求/为负需求”），找 `FindItemByCategory(cat, EMPTY)` 的 surplus 并 `StockpileItem(surplus, true)`；若新 job 的 `connectedEntity` 仍是原库则不 AddJob。

### 3.6 建筑生产：Build → Use → 工坊队列

**建造**：`Construction::Build()`（`Construction.cpp:201-270`）：

- 每次调用 `++condition`；`condition > 0` 时一次性完成：校验 `materials.size() == materialsUsed->size()`（只比数量，不比类型，源码注释承认），遍历 `materialsUsed`：混色 `color = lerp(color, item->Color(), 0.75)`、`item->SetFaction(-1)`（扣库存）、可燃料 `++flame` 否则 `--flame`；`Random::Generate(9) < 8` 的 80% 材料被销毁并原地生成 `debris`（`217-238`）。
- `condition = maxCondition`；把蓝图覆盖的每格 `SetWalkable/SetBlocksWater/SetBlocksLight`；`WALL/DOOR` 更新图形；若 `producer`：`StockManager::UpdateWorkshops(this, true)` 并把每个产品 `UpdateQuantity(product, 0)` 变可见（`251-258`）；`built = true`；更新营地中心、`Camp::ConstructionBuilt(type)`、登记统计（`259-266`）。
- 施工期间 `condition` 为负，`NPC BUILD` 每 think 调一次 `Build()`，所以一次“Building 进度”就是 `conditions` 从 `-maxCondition` 到 1，约需 `maxCondition` 次 5Hz 迭代。

**生产队列**：`jobList`（`std::deque<ItemType>`）即工坊的排队产品。`Construction::AddJob(item)`：若 `!dismantle` 则 `push_back`，且**仅当队列从 0 变 1 时** `SpawnProductionJob()`（`Construction.cpp:284-294`）。

`SpawnProductionJob()`（`Construction.cpp:795-866`）：

1. 若工坊已 `reserved`（已有生产作业挂接）则直接返回 false。
2. 对队首产品的每个组件类别 `comp`：`FindItemByCategoryFromStockpiles(comp, Center(), APPLYMINIMUMS)` 找一件，临时 `Reserve(true)`。
3. 任何组件找不到：全部解预留、`jobList.pop_front()`（**丢弃队列里的这一个订单**）、返回 false。
4. 全找到后全部解预留（让 pickup 作业自己预留）；建生产作业 `"Produce <product>"(MED, menial=false)`，`ConnectToEntity(this)`、`ReserveEntity(this)`（工坊自身占位）。
5. 对每个组件建一个 pickup 子作业 `"Pickup <cat> for <building>"`：tasks = `FIND(Center, cat, APPLYMINIMUMS|EMPTY)` → `MOVE` → `TAKE` → `MOVE(container pos)` → `PUTIN(container)`；把子作业放进生产作业的 `PreReqs`、设 `Parent`，并 `AddJob` 子作业。
6. 生产作业 tasks = `MOVE(ProductionSpot)` + `USE(ProductionSpot, this)`，`AddJob`，返回 true。

**生产**：`Construction::Use()`（`Construction.cpp:317-474`）每被 NPC 的 `USE` 任务调用一次就 `++progress`（NPC 5Hz 调用，`NPC.cpp:993-1011`；`progress>=100` 时完成）：

- `smoke`/烟囱：若容器里有 `Fuel` 类物品，或队首产品属于 `charcoal` 类，则 `smoke=2`；烟囱存在时每 tick 1/10 概率生成 `smoke` 法术，另有 1/50000 概率生成 `spark`（`Construction.cpp:321-377`）。
- `progress>=100` 时：
  - 先做“组件是否齐全”检查，但代码写成 `allComponentsFound = false;` 在每个组件外层循环里重置，只有**最后一个组件**的检查结果被保留（`379-396`）——这是真 bug，等价于只校验最后一种组件。
  - 再次遍历组件：从容器中**移除**第一件匹配类别物品；若该物品类别等于产品预设的 `containIn` 类别，则当作“产品容器”，否则作为普通 `components`（`398-422`）。
  - 对每个普通组件，若其预设 `fruits` 非空，在当前位置生成每个 fruit（如浆果酿酒返还种子）（`426-436`）。
  - 按 `Presets[product].multiplier` 次数 `CreateItem(ProductionSpot, product, store=(无容器), ownerFaction=0, components, container)`；每次登记统计；最后 `RemoveItem` 所有普通组件（`438-456`）。
  - `progress = 0; return 100;`（注释：`~Job` 会把作业从 jobList 移除）。
- NPC 的 `USE` 分支：`tmp = cons->Use(); if (tmp >= 100) TaskFinished(TASKSUCCESS); else if (tmp < 0) TaskFinished(TASKFAILFATAL);`（`NPC.cpp:993-1011`）。生产作业完成后从 NPC 队列弹出，最终由 1Hz `JobManager::Update` 从 availableList 清除 → `~Job` → `connectedEntity->CancelJob(0)`（`Job.cpp:68`）→ `Construction::CancelJob(0)`（`Construction.cpp:296-315`）：`smoke=0`；`jobList.erase(begin)`；把容器里残余物品（pickup 多放/未用）吐回地面；然后 `while (!jobList.empty() && !reserved && !SpawnProductionJob());`——为下一条订单续杯（若缺料则 `SpawnProductionJob` 会 `pop_front` 并返回 false，循环继续下一条）。
- 其他 `CancelJob` 分支：`index>0 && < jobList.size()` 删指定位置；`condition <= 0` 时移除建筑；`dismantle` 时取消拆解（`296-315`）。
- **生产作业中途失败**：作业 `internal=false`（生产 job 与 pickup job 都是），失败会 `CancelJob` 入 waitingList 重试；pickup 子作业在 `~Job` 时（若最终销毁）`connectedEntity` 为空不触发工坊续杯；生产作业若 `ReserveEntity(this)` 的工坊被拆，`ConnectedEntity()` 等会失效 `[推断]`。

**拆解/维修/动态建筑**：

- `Dismantle`（`Construction.cpp:956-976`）：非永久且未在拆解时置 `dismantle=true`；若 `producer` 则清空 `jobList`；已建成则建 `"Dismantle <name>"(HIGH, expert, Attempts(3))`（`ConnectToEntity`，tasks = `MOVEADJACENT` + `DISMANTLE`）；未建成直接移除。
- `SpawnRepairJob`（`1084-1103`）：每月（`Game.cpp:1090-1094` 对 static+dynamic 全量调用）若 `built && condition<maxCondition && !repairJob.lock()`：按 `Presets[type].materials` 随机选一种从库存取一件，建 `"Repair <name>"`（默认 MED、menial=true）任务 = `MOVE(材料)`+`TAKE`+`MOVEADJACENT(建筑)`+`REPAIR`；材料预留；成功 `Repair()` 每 tick +1 直至满。
- `Update()`（`921-954`，仅 dynamicConstructionList 每 tick 调用）：`spawnCreaturesTag` 存在时每 tick 1/(spawnFrequency-1) 概率（`Random::Generate(spawnFrequency-1)==0`）生成 `DiceToInt(group)` 只生物；`passiveStatusEffects` 给站在该格的第一只 NPC 加效果（若非 FLYING）。

### 3.7 农业、生殖池与营地供水（经济外围）

- **FarmPlot**（`Source/Mechanism/Farmplot.cpp:89-185`）：`Update()` 每 tick：`tilled` 为假时图形 176；对每个种植格 `++growth[coord]`；若格非空且 `growth > MONTH_LENGTH*2 && Random::Generate(4) == 0`（1/5）：1/10 概率枯死变 `Dead plant`；否则若 `plant->Growth() > -1` 则换成下一阶段物品；否则（成熟）建 `"Harvest"(HIGH, menial)` 作业（`ReserveEntity(plant)`，tasks = MOVE+TAKE+HARVEST），`growth=0`。`Use()`（`137-185`）被 NPC 调用到 `progress>=100` 时：`tilled=true`，遍历每个空格子，在 `allowedSeeds` 中按顺序找第一个允许且库存有货的种子，建 `"Plant <seed>"` 作业（`ReserveEntity(seed)`、`ReserveSpot(plot, coord, seedType)`，tasks = MOVE(seed)+TAKE+MOVE+PUTIN），并设 `growth = -(MONTH_LENGTH/2) + Random::Generate(MONTH_LENGTH-1)`。`Game::SpawnTillageJobs()` 在春季三季每月建 `TILL` 作业；`DeTillFarmPlots()` 在早冬把未种地块还原（`Game.cpp:1528-1551`；`SpawnTillageJobs` 触发见 `Game.cpp:1119-1121`）。
- **SpawningPool**（`Source/Mechanism/SpawningPool.cpp:88-195`）：`condition>0` 且 `jobCount<4` 时：`dumpFilth` 且 1/100 概率（`Random::Generate(25*4)==0` 是 1/101）生成 `"Dump filth"`(MED，需要 Bucket 工具，Attempts(1)，tasks = MOVEADJACENT(filth)+FILL+MOVEADJACENT(pool)+POUR+STOCKPILEITEM，`ConnectToEntity`)，`++jobCount`；`dumpCorpses` 且库存 `Corpse` 类 >0 且同概率生成 `"Dump corpse"`(MED，tasks = FIND(Corpse)+MOVE+TAKE+FORGET+MOVEADJACENT+MOVE 到 corpseContainer+PUTIN，`ConnectToEntity`)。作业取消/析构时 `SpawningPool::CancelJob(int)` 减 `jobCount`（`289-291`）。污物深度累加 → `filth/corpses` 兑换 `spawnsLeft/expansionLeft/corruptionLeft`；每 5 秒（`Random::Generate(25*5)==0`，1/126）消耗 `expansionLeft/spawnsLeft` 扩展或生成；`burn>5000` 时扩展并点火（`297-302`）。
- **营地供水** `Camp::UpdateWaterJobs()`（`Source/Mechanism/Camp.cpp:166-223`，1Hz 调用）：先清失效 job；`waterZones` 非空时：有火（`fireList.size()>0`）→ 每 Update 补 menial 与 expert 两路 `"Pour water"`（VERYHIGH），各受 `i<=10` 与人口上限约束；无火 → menial 最多 5 个 `"Pour water"`(LOW)。`Job::CreatePourWaterJob`（`Job.cpp:344-394`）：`Attempts(1)`；优先找库存里含水容器（且比水格近）并预留容器及其中所有物品，tasks = MOVE(容器)+TAKE(容器)；否则 `SetRequiredTool(Bucket)`、tasks = MOVEADJACENT(水格)+FILL(水格)；最后都要 `MOVEADJACENT(location)`+`POUR`，有容器时补 `STOCKPILEITEM`；`DisregardTerritory()`、`AllowFire()`、`statusEffects.push_back(BRAVE)`；无水源时 `job.reset()`（调用方用 `if (waterJob)` 判空，`Camp.cpp:184`）。

### 3.8 经济子系统风险点清单（按严重度）

| 编号 | 现象 | 锚点 | 影响 |
|---|---|---|---|
| E1 | 工坊 `SpawnProductionJob` 缺料时直接 `jobList.pop_front()` 丢单 | `Construction.cpp:817-826` | 材料被其他作业抢走时，队列订单被静默取消 |
| E2 | `Use()` 的 `allComponentsFound` 只反映最后一种组件 | `Construction.cpp:379-396` | 缺前序组件时可能错误进入生产，然后把不匹配物当组件扣掉 |
| E3 | `Stockpile::FindItemByCategory` 只看每格 `*begin()` | `Stockpile.cpp:127-128, 231-234` | 一格多物时取物失败/取不到 |
| E4 | `FindItemByCategoryFromStockpiles` 全量线性遍历所有库 | `Game.cpp:942-1005` | O(库数×格数×物品数)，与主循环同步 |
| E5 | `StockManager::Update` 对 `worki->second.lock()` 未判空 | `StockManager.cpp:228-236` | 悬空 weak_ptr 导致空指针解引用 |
| E6 | `UpdateWorkshops(false)` 只删第一个失效项 | `StockManager.cpp:358-378` | 失效工坊残留在 multimap 中，叠加 E5 |
| E7 | `Game::StockpileItem` 的 `TypeQuantity/Minimum` 无最小库存时除零 | `Game.cpp:1413-1414` | NaN/inf 影响入库优先级，不崩溃 |
| E8 | `designatedTrees` erase 后 for 又 ++，跳过相邻树 | `StockManager.cpp:142-174` | 砍树派单遗漏 |
| E9 | 伐木 `difference -= treeFellingJobs.size()` 不区分树/物品 | `StockManager.cpp:140` | 多产品树导致供需计数错误 |
| E10 | `dumpables` 不入存档，`Init` 在每次 `Reset` 后靠实例构造重算 | `StockManager.cpp:433-447` | 读档后依赖 `Inst()` 重新构造；需确认 `Reset` 后确实会重建（`StockManager::Reset` 删实例，`StockManager.cpp:428-431`） |
| E11 | `Stockpile::amount[cat]` 在查询中通过 `operator[]` 隐式插入键 | `Stockpile.cpp:125` | 查询带副作用（单线程下无害） |
| E12 | `Camp::UpdateWaterJobs` 的 `Random::Generate(waterZones.size()-1)` 依赖 size≥1 | `Camp.cpp:187-189` | size==1 时 Generate(0)=0 安全；已由 `size()>0` 保护 |

---

## 4. 25Hz 分层调度、CacheTile 脏缓存与限额寻路

### 4.1 主循环：25Hz + 补帧睡眠 + 半帧渲染

`Source/Util/GCamp.cpp:144-182`：

- `UPDATES_PER_SECOND 25`（`Include/Goblin/Util/GCamp.hpp:18`），`targetMilli = 1000 / 25 = 40ms`。
- 循环：`UI::Update()` → 若未暂停 `game->Update()` + `Announce::Update()` → 视 `halfRendering` 决定本帧是否 `game->Draw()/FlipBuffer()`（开时两帧画一次，`151-152`、`168-172`）→ `elapsedMilli = now - startMilli`；不足 40ms 则 `TCODSystem::sleepMilli(差)`。
- 这是“固定步长、以 sleep 补齐、无追赶累加”的模型：如果 `Game::Update()` 本身超过 40ms，帧率直接下降且没有跳帧补偿 `[推断]`。中文字段 `MONTH_LENGTH = 25*60*4 = 6000` tick = 4 分钟/月（`Include/Goblin/Util/Game.hpp:43`）；游戏年 12 个月 = 48 分钟 `[推断]`。

### 4.2 `Game::Update()` 的时间片分层

`Game::Update()`（`Source/Util/Game.cpp:1079-1346`）每 tick 顺序执行，混杂了每 tick、1Hz、随机稀疏三类频率：

| 顺序 | 内容 | 频率/概率 | 锚点 |
|---|---|---|---|
| 1 | `++time`；月度块（`time >= MONTH_LENGTH`） | 4 分钟 | `1080-1152` |
| 1a | 月：`Stats::AddPoints(10)`、`safeMonths--`、所有建筑 `SpawnRepairJob()`、季节推进、春季三季 `SpawnTillageJobs()`、冬季 `DeTillFarmPlots()`、需要时 `DecayItems()`、EarlySpring 自动存档 | 每月一次 | `1085-1150` |
| 2 | 水：`Random::Generate(49)==0 && water->Update()`（1/50/tick/node），外加 `waterList` 末尾 10 个每 tick 更新 | 平均 2 秒/节点 | `1154-1178` |
| 3 | 所有 NPC `Update()`+`Think()`；死亡/逃跑入待删表 | 每 tick | `1180-1185` |
| 4 | `JobManager::AssignJobs()` | 每 tick（25Hz） | `1187` |
| 5 | 移除死亡 NPC | 每 tick | `1189-1192` |
| 6 | dynamicConstruction `Update()` | 每 tick | `1194-1197` |
| 7 | `stoppedItems` → `flyingItems` 结算、飞行物品 `UpdateVelocity` | 每 tick | `1199-1215` |
| 8 | 自由物品入库扫描（`Random::Generate(125)==0 || refreshStockpiles`） | 平均 5 秒/次 | `1217-1246` |
| 9 | `Squad::UpdateMembers()` | 1Hz | `1247-1256` |
| 10 | `StockManager::Update()` | 1Hz | `1257` |
| 11 | `JobManager::Update()` | 1Hz | `1259` |
| 12 | `events->Update(safeMonths > 0)` | 每 tick（内部再判概率） | `1261` |
| 13 | `Map::Update()`：`Naturify`(1/26)、`UpdateMarkers`、`weather->Update`、`UpdateCache` | 每 tick | `1263`（`Map.cpp:748-754`） |
| 14 | 1Hz：进度等级检查、`Camp::Update()` | 1Hz | `1265-1281` |
| 15 | `delays` 队列（倒计时到 0 执行回调） | 每 tick | `1283-1302` |
| 16 | 游戏结束检测（人口 0） | 每 tick | `1304-1311` |
| 17 | 火：每节点 50% 概率 `fire->Update()`；热量耗尽移除 | 每 tick | `1313-1331` |
| 18 | 法术速度推进/移除 | 每 tick | `1333-1340` |
| 19 | 非玩家阵营 `Faction[i]->Update()`：`++activeTime` | 每 tick | `1342-1345` |

关键点：
- 所有 `time % (UPDATES_PER_SECOND * 1) == 0` 的 1Hz 任务只在 `time` 恰为 25 的倍数时触发，因此 1Hz 是精确 tick 对齐而非平均。
- 自由物品扫描与水的 1/50 是**概率稀疏**的，每次触发只处理一个节点/一次扫描；`Random::Generate(N)==0` 是 1/(N+1)（见下）。
- 月度分支里 `case EarlySpring` 末尾没有 `break`，会顺序贯穿 `Spring/LateSpring`（`SpawnTillageJobs`）再到 `Fall` 等直到 `Winter`（`DecayItems`），然后 `break`（`Game.cpp:1105-1131`）。`switch` 中其他季节也各有 fallthrough 或多 `case` 合并，靠 `break` 控制。这是“早春也会 tillage+decay”的直接原因。

**随机概率偏置表**（`Random::Generate(N) = [0,N]`，所以 `==0` 概率 = 1/(N+1)）：

| 调用 | 源码意图 | 实际概率 | 锚点 |
|---|---|---|---|
| `Random::Generate(49)==0`（水） | 1/50 | 1/50 | `Game.cpp:1165` |
| `Random::Generate(25*5-1)==0`（入库扫描） | 1/125 | 1/125 | `Game.cpp:1220` |
| `Random::Generate(UPDATES_PER_SECOND)==0`（`Naturify`） | 1/25 | **1/26** | `Map.cpp:749` |
| `Random::Generate(UPDATES_PER_SECOND)==0`（bulk 重算） | 1/25 | **1/26** | `NPC.cpp:421` |
| `Random::Generate(59)==0`（dumpables） | 1/60 | 1/60 | `StockManager.cpp:254` |
| `Random::Generate(25*4)==0`（生殖池污物/corpse） | 1/100 | **1/101** | `SpawningPool.cpp:93,113` |
| `Random::Generate(25*5)==0`（生殖池 spawn/expand） | 1/125 | **1/126** | `SpawningPool.cpp:170` |
| `Random::Generate(9)==0`（枯死） | 1/10 | 1/10 | `Farmplot.cpp:103` |
| `Random::Generate(4)==0`（成熟判定） | 1/5 | 1/5 | `Farmplot.cpp:98` |
| `Random::Generate(9)<8`（材料 80% 不可回收） | 80% | 80% | `Construction.cpp:222` |
| `Random::Generate(UPDATES_PER_SECOND*5-1)==0`（口渴/饥饿处理） | 1/125 | 1/125 | `NPC.cpp:445,447` |
| `Random::Generate(UPDATES_PER_SECOND*60*15-1)==0`（入侵随机） | 1/22500 | 1/22500 | `Events.cpp:60` |
| `Random::Generate(UPDATES_PER_SECOND*60*2-1)==0`（良性动物） | 1/3000 | 1/3000 | `Events.cpp:66` |
| `Random::Generate(UPDATES_PER_SECOND*60*30)==0`（移民/迁徙） | 1/45000 | **1/45001** | `Events.cpp:82,89` |
| `Random::Generate(8)<7`（玩家 Idle 回营中心） | 7/8 | 7/8 | `NPC.cpp:1633` |
| `Random::GenerateBool()`（React） | 50% | 50% | `NPC.cpp:672`；`Random.cpp:209-211` |

### 4.3 NPC 寻路限额：12 线程、非池化、同步回退

`NPC::findPath(Coordinate target)`（`Source/Entity/NPC.cpp:1726-1746`）：

```
pathMutex.lock(); findPathWorking=true; pathIsDangerous=false; pathIndex=0;
delete path; path = new TCODPath(map->Width(), map->Height(), map, (void*)this);
threadCountMutex.lock();
if (pathingThreadCount < 12) { ++pathingThreadCount; unlock; unlock;
    boost::thread(tFindPath, path, pos.x, pos.y, target.x, target.y, this, true); }
else { unlock; unlock; tFindPath(path, ..., false); }      // 主线程同步
```

`tFindPath`（`1872-1893`）：先 `scoped_lock pathMutex` 与 `shared_lock cacheMutex`；`nopath = !path->compute(x0,y0,x1,y1)`；然后沿全路径逐格 `IsDangerousCache(p, faction)`，任一格危险则 `pathIsDangerous=true`；`findPathWorking=false`；若 `threaded` 则减 `pathingThreadCount`（`1885-1891`）。`~NPC` 会先 `pathMutex.lock()` 等寻路线程结束（`NPC.cpp:158-170` 中 `pathMutex`/`delete path` 部分）。

- **不是线程池**：每次 `findPath` 都 new 一个 `boost::thread` 并 new 一个 `TCODPath`（A* 网格对象），路径线程执行完自动退出；`path` 对象本身挂在 `NPC::path` 上复用（下一次 findPath 先 delete）。线程创建/销毁开销与内存分配都在主循环路径上 `[推断]`。
- **同步回退会阻塞主循环**：超过 12 个并发寻路（如迁徙事件一次性 `CreateNPCs` 后大量 `findPath`，`Events.cpp:252-390`）时，第 13 个起的 `tFindPath` 在主线程执行，可能把一帧拖到远超 40ms。
- **`Move` 用 `scoped_try_lock(pathMutex)`**（`NPC.cpp:1682-1683`）：拿不到锁就本 tick 不移动、返回旧结果，避免主循环被寻路线程阻塞；但路径未算完且 `nopath` 为 false 时 `Move` 会一直“稍后重试”，对应 `if (pathIndex >= size) if (!findPathWorking) return PATHEMPTY`（`NPC.cpp:1712-1714`）。
- **`IsPathWalkable()` 无锁读 `path`**（`NPC.cpp:1748-1755`）：被迁徙事件用于“首只动物能否走到对侧”，此时 `findPath` 可能刚启动异步线程（`tFindPath` 持 `pathMutex` 计算），读 `path->size()/get` 存在数据竞争 `[推断]`。另外迁徙循环 `while(tries<20)` 每次 `findPath` 不等待完成就 `IsPathWalkable`，第一次调用几乎必然读到未算完（size 可能为 0 或旧路径）的结果——`IsPathWalkable` 对空路径返回 true，等于“第一次尝试总是成功” `[推断]`，值得在迁移设计中避免。
- **寻路回调与地形代价**：`Map` 实现 `ITCODPathCallback`，`getWalkCost`（`Source/Eden/Map.cpp:84-90`）对 `to` 取 `cachedTile(to).GetMoveCost(ptr)`；飞行返回 1（`Map.cpp:65-71` 附近的 `getWalkCost` 初段）。`IsWalkable(p, ptr)`（`Map.cpp:97-113`）结合 `cachedTile.walkable`、门/陷阱/隧道者等规则。

### 4.4 CacheTile：字段、刷新与失效审计

`Include/Goblin/Entity/Tile.hpp:153-171`：

| 字段 | 类型 | 含义 | 使用处 |
|---|---|---|---|
| `walkable` | bool | 是否可走 | `IsWalkable`（`Map.cpp:97-113`） |
| `moveCost` | int | 地形基础代价 | `GetMoveCost()`（`Tile.cpp:511-528`） |
| `construction` / `door` / `trap` / `bridge` | bool | 建筑存在、门、陷阱、桥 | `GetMoveCost(void*)`（`Tile.cpp:488-509`） |
| `moveSpeedModifier` | int | 建筑加减速 | `CacheTile.cpp` 赋值；`GetMoveCost` |
| `waterDepth` | int | 水深（0..20 有效，超过截断为 20） | `GetMoveCost` |
| `npcCount` | int | **死字段**，赋值后无人读 | `Tile.cpp:480`；对比 `GetMoveCost` 两重载 |
| `fire` | bool | 有火 | `GetMoveCost()` +500；`IsDangerousCache` |
| `x` / `y` | int | 坐标（`operator=` 未赋值，仍为 0） | `CacheTile()` 初始化 0；`GetMoveCost(void*)` 用它查 `IsTrapVisible(Coordinate(x,y))` —— **实际 `operator=` 没写 x/y，若有人读就是 (0,0)** `[推断]` |

`CacheTile::operator=(const Tile&)`（`Source/Entity/Tile.cpp:457-486`）：从 `Game::Inst()->GetConstruction(tile.construction).lock()` 取建筑，填 `construction/door/trap/bridge/moveSpeedModifier`；`waterDepth = tile.water ? tile.water->Depth() : 0`；`npcCount = tile.npcList.size()`；`fire = bool(tile.fire)`。**注意它不拷贝 `x/y`**（构造函数置 0）。

`GetMoveCost()`（`Tile.cpp:511-528`）：
```
if (!walkable) return 0;
cost = moveCost;
if (fire) cost += 500;
if (bridge) cost -= (moveCost - 1);       // 桥忽略地形
cost += moveSpeedModifier;
if (!bridge) cost += min(20, waterDepth);
return cost;
```
`GetMoveCost(void* ptr)`（`488-509`）：仅当 base cost `< 100` 时才应用 NPC 修正（注释“over 100 明显不适合走”）：`door && !npc->HasHands()` → `+50`；`trap` → **直接覆盖**为 100（该阵营可见）或 1（不可见）；`cost==0 && construction && npc->IsTunneler()` → 50（隧道者挖建筑）。陷阱覆盖意味着陷阱格的 `moveSpeedModifier/waterDepth` 全被忽略。

**脏集写入点**（`Map::changedTiles`，`boost::unordered_set<Coordinate>`，`Map.cpp:795-799`；`Map.hpp:48`）——全仓库仅 9 处插入：

| 写入点 | 行为 | 锚点 |
|---|---|---|
| `SetWalkable` | 写 tile + 标脏 | `Map.cpp:115-120` |
| `ResetType` | 写 tile + 标脏 | `131-140` |
| `ChangeType` | 写 tile + 标脏 | `142-147` |
| `SetConstruction` | 写 tile + 标脏 | `159-164` |
| `SetWater` | 写 tile + 标脏 | `176-183` |
| `SetFilth` | 写 tile + 标脏（CacheTile 并不存 filth，属多余标脏） | `247-255` |
| `SetFire` | 写 tile + 标脏 | `273-280` |
| `Map::load`（version ≥2） | 全图所有格插脏集 | `847-851` |
| `WaterNode::Depth(int)` | 仅当 `depth<=20 && newDepth<=20 && depth!=newDepth` 时标脏 | `Water.cpp:324-329` |

**不标脏的变更**（重点）：
- `Map::MoveTo/MoveFrom`（NPC 进出格，`Map.cpp:149-157`）不标脏：`CacheTile.npcCount` 永不刷新（但该字段是死字段，所以无实际影响）。
- `Tile::SetFilth` 之外的 `Filth/Blood` 变更：`SetBlood` 不标脏（`Map.cpp:260-265`）——CacheTile 无相关字段，无影响。
- 门/陷阱的开关（`Door::`、`Trap` 的状态改变）若只改 `Construction` 内部状态而不调 `SetConstruction`/`SetWalkable`，缓存里的 `door/trap` 不会变——需检查各动态建筑 `Update`（`Door.cpp` 58 行全文：门的开关由 NPC 动作直接改 walkable？详见 `Door.cpp`；本次未逐行复核其是否调 `SetWalkable`，将记入“未完全复核项”）。
- 建筑 `Construction::Build()` 成功时通过 `map->SetWalkable/SetBlocksWater/SetBlocksLight` 更新（`Construction.cpp:239-247`）→ 前两者不在 `CacheTile` 中；`SetWalkable` 标脏，因此建筑的 `construction/door/trap/bridge` 字段是在建成后由下一次 `UpdateCache` 生效。
- `SetBlocksWater/SetBlocksLight/SetBuildable/SetLow` 不标脏（CacheTile 无对应字段，无影响）。

**刷新与读取的锁**：

- `Map::UpdateCache()`：`unique_lock<shared_mutex> cacheMutex`，遍历 `changedTiles`，`cachedTile(p) = tile(p)`（调用 `CacheTile::operator=`），erase；`Map.cpp:778-784`。每 tick 末尾在 `Map::Update()` 内调用（`748-754`）。
- `tFindPath` 持有 `shared_lock cacheMutex` 读缓存；`UpdateCache` 的 `unique_lock` 会与寻路线程互斥（短暂）。
- 主线程上的 `IsWalkable/getWalkCost/IsDangerousCache` 等**不取得 `cacheMutex`**，只读缓存；因为主线程本身是唯一写者（`UpdateCache` 也在主线程），与寻路线程是“写者-读者”关系，`shared_lock` 保护了寻路线程一侧，主线程侧读取时没有锁，但在单主线程模型下安全 `[推断]`。
- 时间顺序风险：`Game::Update` 中 NPC Think（1180-1185）在 `Map::Update`（1263）之前，所以 NPC 当 tick 对地形的修改（建/拆/火/水）要到 tick 末才进缓存；同一 tick 后面的 NPC 走 `cachedTile` 看到的是旧值 `[归纳]`。另外 `Map::Update()` 本身在 NPC 之后也调用 `Naturify` 等可能导致下一 tick 才生效。

### 4.5 时间预算现实评估 `[推断]`

- 固定 40ms 步长、单线程、无预算拆分；重活集中在：`AssignJobs`（N 大时 O(N³)×8）、`NPC::Think`（全体 NPC × 5Hz 分摊，但 `React/ScanSurroundings` 内可能有 O(邻居) 操作）、`Event::Update` 的每 tick 概率判定、`Map::Update` 的 `UpdateCache`（脏集大时，如建大货架或 map load 后全图）。
- `UpdateCache` 在 `Map::load` v≥2 时把整张地图（例如 128×128 = 16384 格）入脏集，但每个 tick 才处理一次，若 map 很大，单帧要重算全部缓存 `[推断]`。
- 水循环：每 tick 1/50 概率更新一个水节点 + 末尾 10 个节点，水节点多时主线程负担随 `waterList` 数量线性增长（末尾 10 个固定 + 随机 1/50）。
- 火：每节点每 tick 50% 概率更新；火多时（大火灾）主线程明显变重。
