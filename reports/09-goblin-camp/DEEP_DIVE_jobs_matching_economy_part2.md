# Goblin Camp 子系统深挖（下）：小队与阵营调度、事件、数据驱动、Mod 覆盖与版本化存档；迁移设计与避坑清单

> 上篇见 `DEEP_DIVE_jobs_matching_economy.md`（作业链、匈牙利匹配、StockManager 经济、25Hz 分层调度与 CacheTile）。本篇继续第 5–7 章，并在末尾给出常量表、端到端调用链索引、迁移建议、避坑清单与未复核项。
> 锚点约定同前：`Source/...:行号` 相对 `repos/09-goblin-camp/`；`[推断]` 表示由代码/常量推导；`[归纳]` 表示多处锚点汇总。

---

## 5. 小队轮转订单、阵营目标机与事件入侵

### 5.1 Squad：字段与成员招募

`Include/Goblin/Mechanism/Squad.hpp:31-103`：`enum Order { NOORDER, GUARD, PATROL, FOLLOW }`（31-36）；字段如下（38-83 与 85-101 方法区）：

| 字段 | 类型 | 默认 | 说明 | 锚点 |
|---|---|---|---|---|
| `name` | string | "Noname nancyboys" | 同时是 `Game::squadList` 的 map 键 | `Squad.hpp:51`，`Squad.cpp:29-42` |
| `memberReq` | int | 构造参数(0) | 编制上限；`MemberLimit()` 可改 | `Squad.hpp:52`，`Squad.cpp:115-116` |
| `members` | list<int> | 空 | 成员 NPC uid 列表 | `Squad.hpp:54` |
| `generalOrder` | Order | NOORDER | 仅用于 UI 高亮按钮（`OrderSelected`） | `Squad.hpp:55`，`SquadsDialog.cpp:248-251` |
| `orders` | vector<Order> | 空 | 命令轮转序列 | `Squad.hpp:56` |
| `targetCoordinates` | vector<Coordinate> | 与 orders 等长 | 每条命令的目标格 | `Squad.hpp:57` |
| `targetEntities` | vector<weak_ptr<Entity>> | 与 orders 等长 | 每条命令的目标实体 | `Squad.hpp:58` |
| `priority` | int | 0 | 只用于 UI/tooltip，未参与任何调度逻辑 | `Squad.hpp:59`，`Squad.cpp:128-129` |
| `weapon` / `armor` | ItemCategory | -1 | 兵种要求的武器/护甲类别 | `Squad.hpp:60-61`，`Squad.cpp:143-160` |

- **成员补充 `UpdateMembers()`**（`Source/Mechanism/Squad.cpp:47-68`，由 `Game::Update` 1Hz 调用，`Game.cpp:1247-1256`）：成员数 `< memberReq` 时调 `Game::FindMilitaryRecruit()`；`>=` 时从尾部裁掉；返回值表示“是否还需要人”。`FindMilitaryRecruit()`（`Game.cpp:2185-2203`）只筛 `npc->type == orc && faction == PLAYERFACTION && !npc->squad.lock()`，并选 `health` 最高的那个——即**小队只收玩家阵营兽人，且优先满血个体**；战士补充速度受 1Hz × 每次最多 1 人的节流约束。
- **`GetOrder(int& orderIndex)` 轮转语义**（`Squad.cpp:70-77`）：`++orderIndex; if (orderIndex < 0 || orderIndex >= orders.size()) orderIndex = 0; return orders.empty() ? NOORDER : orders[orderIndex];`。对 size=1：0→1→越界归 0→恒返回 orders[0]；对 size=2：第一次 0→1 返回 orders[1]，第二次 1→2→0 返回 orders[0]——**第一条命令要第二次调用才轮到**。每个 NPC 有独立 `orderIndex`（`NPC.cpp:87` 附近初始化 0，随 NPC 存档 3495-3633），所以同一小队的不同成员可按各自节奏轮换，而非全队同步。
- **`AddOrder` 同步压三份向量**（`Squad.cpp:78-83`）：`orders.push_back(newOrder); targetCoordinates.push_back((-1,-1)); targetEntities.push_back(空);`。因此调用顺序必须是先 `AddOrder` 再 `AddTargetCoordinate/Entity`（两者写 `back()`，`97-117`），`Game::SetSquadTargetCoordinate/Entity` 均遵守（`Game.cpp:2210-2234`）。
- **`SetGeneralOrder` 与 `ClearOrders`**（`Squad.cpp:85-90`）：`ClearOrders` 清三向量并把 `generalOrder` 置 NOORDER；`SetGeneralOrder` 只写 generalOrder，不碰 orders——UI 的 `SelectOrder` 先 `ClearOrders` 再 `SetGeneralOrder` 再选目标（`SquadsDialog.cpp:223-244`）。

### 5.2 命令的 UI 入口与 PATROL 改写

- `SquadsDialog::SelectOrder(Order)`（`Source/User/Interface/SquadsDialog.cpp:223-244`）：`ClearOrders()` → `SetGeneralOrder(order)` → `GUARD/PATROL/default` 走 `UI::ChooseOrderTargetCoordinate(squad, order)`；`FOLLOW` 走 `UI::ChooseOrderTargetEntity(squad, FOLLOW)`。
- `UI::ChooseOrderTargetCoordinate`（`Source/Graphics/UI.cpp:805-818`）：**若 `order == PATROL` 则 `autoClose = false; order = GUARD;`**，随后把 `Game::SetSquadTargetCoordinate(order, _1, squad, autoClose)` 设为落点回调。所以从 UI 走，**PATROL 永远被改写成 GUARD**，`orders` 里不会出现 PATROL；`GetSquadJob` 的 `case PATROL` 分支（如果有）永远不会从玩家 UI 触发 `[推断]`（PATROL 仅作为阵营 `goals` 里 FACTIONPATROL 的概念存在，与 Squad 的 Order 枚举同名但无关）。
- `Game::SetSquadTargetCoordinate`（`Game.cpp:2210-2219`）：`AddOrder` + `AddTargetCoordinate` + 可选关菜单 + 公告“guarding position (x,y)”（不区分命令类型）+ 在目标格 `AddMarker(FLASHINGMARKER,'X',target,25*5,azure)`。
- `Game::SetSquadTargetEntity`（`Game.cpp:2221-2235`）：仅在目标格在图内且 `NPCList(target)` 非空时生效，`AddOrder(FOLLOW)`，取该格 `*npcList->begin()`（第一个 uid，非最优选择）作目标实体，公告 “following <name>”。
- 玩家可发多条命令（每次 SelectOrder 先 Clear，所以正常 UI 只有一条；API 层 `SetSquadTarget*` 可连续添加多条形成“轮转订单”）。`Squad::orders` 的轮转设计初衷即“巡逻路径点”或“先守后随”，但 UI 每选一次就清空。

### 5.3 NPC 侧的小队作业生成 `NPC::GetSquadJob`

调用时机：`NPC::Think()` 无当前作业时，按 `if (!GetSquadJob(self) && !FindJob(self)) → Idle` 的顺序（`Source/Entity/NPC.cpp:1628-1652`）。`GetSquadJob`（`NPC.cpp:1895-2014`）：

1. 若 `npc->MemberOf().lock()` 为空直接返回 false。
2. `JobManager::NPCNotWaiting(npc->uid)`；`npc->aggressive = true`（小队成员在执勤期间永久转为攻击性，离队后不会自动复原——需注意 `NPC::aggressive` 是否有其它复位点，本次未逐行核实 `[推断]`）。
3. 建内部作业 `"Follow orders"`（`newJob->internal = true`），随后按优先级补装备：
   - **主手武器**：`!mainHand && 玩家阵营 && squad->Weapon() >= 0` 时，只要 `attacks` 中存在 `DAMAGE_WIELDED` 攻击且 `FindItemByCategoryFromStockpiles(squad->Weapon(), pos)` 能找到，就生成 `FIND(类别)`+`MOVE`+`TAKE`+`WIELD` 四任务并立刻 `jobs.push_back`、返回 true（`1906-1927`）。注意它只用 `FindItem...` 做“是否存在”判断，真正取物由后续 FIND 任务重新查询。
   - **箭袋/弹药**：若 `WieldingRangedWeapon()`：无 quiver 则找 `Quiver` 类 → `FIND/MOVE/TAKE/WEAR`；有 quiver 但空则找 `mainHand->GetAttack().Projectile()` 类 → 生成 **20 组** `FIND/MOVE/TAKE/QUIVER`（一次把箭袋塞满，`1929-1953`）。
   - **护甲**：`!armor && 玩家阵营 && squad->Armor() >= 0` → `FindNewArmor()`（`1955-1958`；其内部会直接向 `jobs` 压一个 internal 的 “Grab armor”：`MOVE/TAKE/WEAR`，`NPC.cpp:2755-2780`）。`FindNewWeapon` 同构，`2729-2754`；两者都用 `BETTERTHAN` 标志只换更好的（`RelativeValue()` 比较）。
4. `switch (squad->GetOrder(npc->orderIndex))`（`1960`）：
   - `GUARD`：取 `TargetCoordinate(npc->orderIndex)`（与 GetOrder 后已自增的 orderIndex 对应）；若 `!= undefined`：当小队武器类别等于 `"Ranged weapon"` 且 `map->FindRangedAdvantage(target)` 找到有 `RANGEDADVANTAGE` 标签且无人占的建筑附近格，则 `MOVE(p)` + `WAIT(5*15=75)`；若 tasks 仍空，则 `MOVENEAR(target)` + `WAIT(5*5=25)`。压入 jobs，若当前位置距目标 <10 则 `run=false`（不奔跑），返回 true。**注意任务结束（WAIT 到点）后，下一次 Think 迭代会再次调用 `GetSquadJob` 生成新 `MOVE+WAIT`，形成“驻守循环”**。
   - `FOLLOW`：`TargetEntity(npc->orderIndex).lock()` 存活则 `MOVENEAR(entity pos, entity)` 返回 true。目标消失则返回 false（退回 `FindJob`/Idle）。
   - 其他（NOORDER/PATROL/越界）：break → 函数末 return false → 走 `Faction::FindJob` 或 Idle。
5. 每个成员每约 5Hz 在 Think 中检查一次，只有“当前无任何作业”才生成新的小队作业，因此小队作业不会抢占正在进行的其他 job `[归纳]`。

### 5.4 Faction：数据、成员、关系、陷阱可见性

字段见 `Include/Goblin/Mechanism/Faction.hpp:47-125`（`members`、`membersAsUids`、`trapVisible`、`friends`、`friendNames`、`name`、`index`、`trapVisibleMutex`、`jobs`、`goals`、`goalSpecifiers`、`currentGoal`、`activeTime`、`maxActiveTime`、`active`、`aggressive`、`coward`）。构造默认值（`Source/Mechanism/Faction.cpp:38-49`）：`currentGoal=0`、`activeTime=0`、`maxActiveTime = MONTH_LENGTH/2`（2 分钟，即“半个游戏月”后自动离场）、`active=false`、`aggressive=false`、`coward=false`。

- **数据驱动 18 个阵营**：`Library/gcamp_core/factions.dat` 定义 `faction_type`（属性 `goals` 列表、`goalSpecifiers` 列表、`activeTime` 浮点、`friends` 列表、标志 `aggressive`/`coward`）。`Faction::LoadPresets`（`Faction.cpp:403-420`）解析；`activeTime < 0` 解释为无限（`maxActiveTime=-1`），否则 `static_cast<int>(activeTime * MONTH_LENGTH)`（`FactionListener::parserProperty` 约 `Faction.cpp:380-386`）；`goalSpecifiers` 先按 `Item::StringToItemCategory` 解析，失败再用 `lexical_cast<int>`（`373-379`）。`LoadPresets` 结尾对所有 faction 调 `TranslateFriends()`（`415-418`）——此时所有 `factions` 已由 `StringToFactionType` 懒注册。
- **懒注册与自友好**：`StringToFactionType(name)`（`Faction.cpp:107-119`）：名字等于 `"Faction name not found"`（大小写不敏感）返回 -1；已存在返回索引；否则 `new Faction(name, index)` 入 `factions` 并入 `factionNames`，随即 `MakeFriendsWith(自身索引)`（“A faction is always friendly with itself”）。这使 `Faction::factions[]` 的下标与 `factions.dat` 的出现顺序绑定，读档时靠 `InitAfterLoad()` 重建名字表（`314-324`）：清空 `factionNames`，按下标重置 `index`、自友好、`TranslateFriends()`。
- **成员与激活**：`AddMember`（`52-60`）：压 weak_ptr；若 `!active` 则 `active=true; activeTime=0`。`RemoveMember`（`62-82`）：按指针相等擦除，若 `active && members.empty()` 则 `active=false`。`Faction::Update()`（`141-145`，非玩家阵营每 tick 调，`Game.cpp:1345`）：`if (active && maxActiveTime >= 0) ++activeTime;`——**只有存在成员且 maxActiveTime≥0 时才计时**。`Reset()`（`130-139`）清成员/陷阱/currentGoal/activeTime/active，但保留 goals/friends/名字（注释说明它们启动时固定）。
- **朋友/陷阱**：`friends` 是 `set<FactionType>`；`IsFriendsWith` 查集合（`306-312`）。`TrapDiscovered(loc, propagate=true)`（`84-93`）写 `trapVisible[loc]=true`，若 `propagate` 则对每个 friend 调 `TrapDiscovered(loc,false)`（只传播一层；friends 的 friends 不再扩散）；`IsTrapVisible` 用 `shared_lock`（`95-100`）；`TrapSet` 用 `unique_lock`（`102-105`）。`TransferTrapInfo`（`343-346`）仅整体拷贝 `trapVisible`，供旧版（v0）存档迁移。
- **`jobs` 向量是死字段**：`Faction::save` 存了它（`451-453`），`FindJob` 从未读写；`CancelJob` 是空函数（`302-304`）——阵营作业（`Destroy/Attack/Steal/Patrol/Leave`）都是 `internal=true`，失败/完成后不会回队列，也不需要阵营追踪。
- **`GetCurrentGoal()`（`147-151`）**：`currentGoal < goals.size() ? goals[currentGoal] : FACTIONIDLE`；`FindJob` 入口还会在 `currentGoal` 越界时归零（`215-217`）。

### 5.5 阵营目标机 `Faction::FindJob`

`Faction::FindJob(npc)`（`Faction.cpp:202-300`）：

```
if (maxActiveTime >= 0 && activeTime >= maxActiveTime):
    "Leave" internal job = [CALMDOWN, FLEEMAP] → npc->StartJob → return true   // 超时离场
if (goals 非空):
    if (currentGoal 越界) currentGoal = 0
    switch (goals[currentGoal]):
      FACTIONDESTROY: "Destroy building"
          GenerateDestroyJob(npc) || GenerateKillJob(job) → StartJob → true
      FACTIONKILL: "Attack settlement" = [GETANGRY, MOVENEAR(Camp::Center)] → true
      FACTIONSTEAL: 若 goalSpecifiers[currentGoal] >= 0:
          item = FindItemByCategoryFromStockpiles(spec, npc pos)
          if item: [MOVE(item), TAKE(item), FLEEMAP] (internal) → true
          else: ++currentGoal      // 找不到就换下一条目标（下一 tick 才生效）
      FACTIONPATROL: 友方 → Camp::GetRandomSpot()；否则随机非领地格（≤100 次尝试）
          if location != undefined: [MOVENEAR(location), WAIT(Random::Generate(5,20))] → true
      FACTIONIDLE: 无动作
返回 false → 调用方退回 Idle
```

- `GenerateDestroyJob`（匿名命名空间，约 `Faction.cpp:155-180`）：从 NPC 位置沿 `TCODLine` 走到 `Camp::Center()`，逐格 `GetConstruction`；只接受“非 PERMANENT 且（WORKSHOP 或 WALL）”；找到则 `MOVEADJACENT`+`KILL`（作用于建筑，`internal=true`）；找不到返回 false，回退到 `GenerateKillJob`（`GETANGRY`+`MOVENEAR(Camp::Center)`）。
- `GenerateKillJob`（约 `181-187`）：`GETANGRY` 让 NPC 进入攻击状态（NPC 的 `GETANGRY` 任务 case，`NPC.cpp:1504-1508`），随后向营地中心移动。
- **FACTIONSTEAL 的 `++currentGoal` 不回绕**：仅递增；下一次 `FindJob` 入口或 `GetCurrentGoal` 会处理越界（`FindJob` 归零、`GetCurrentGoal` 返回 IDLE）。若 `goalSpecifiers.size() <= currentGoal`，该分支什么也不做且不递增，导致卡在 STEAL 上 `[推断]`。
- 超时 `Leave` 只在 `activeTime >= maxActiveTime` 时触发，且 `active` 必须为真；`maxActiveTime=-1` 的阵营永不离场。
- `Faction::InitAfterLoad`/`TranslateMembers` 后 `members` 才恢复（`332-341`）；`TranslateMembers` 遍历 `membersAsUids`，只恢复 `GetNPC(uid)` 存活的成员。

### 5.6 反应系统：谁先动手

- `NPC::PlayerNPCReact(npc)`（`NPC.cpp:2025-2112`）——玩家 NPC 的“自动反应”：
  1. 若手里拿着 `bucket/container` 类且相邻火点：`DumpContainer(threatLocation)` + `TaskFinished(TASKFAILNONFATAL)`（`2027-2041`）。
  2. `coward`：**看到火且带 CHICKENHEART 标签** → 清空所有 jobs，生成 30 个随机 MOVE 的 `"Aaaaaaaah!!"` internal 作业 + `PANIC` 效果（`2046-2063`）；一般 coward 见敌（非友且 aggressive，或当前 aggressor）→ `NPCNotWaiting`，清 jobs，`PANIC`，记 `threatLocation`（`2065-2080`）。
  3. 非 coward 且 `aggressive`：当前无 KILL 任务时 `ScanSurroundings(true)`，若有非友 `nearNpcs` → 清 jobs，生成 `"Kill <name>"` internal 作业（单 `KILL` 任务）（`2083-2104`）。
  4. 不带 `BRAVE` 效果且 `seenFire` → `PANIC` + 清空 jobs。
- `NPC::AnimalReact(animal)`（`2115-2190`）：`aggressive` 动物在 `FACTIONDESTROY` 目标且 `nearConstructions` 非空时，找非 PERMANENT 的 WORKSHOP（或 1/10 概率的 WALL）→ 清 jobs，`"Destroy <name>"`（`MOVEADJACENT`+`KILL`）；否则遍历 `nearNpcs` 找非友 → `"Kill <name>"`。`coward` → 见非友即 `PANIC`+`run=true`。带 `angers` 标签且被攻击（`aggressor` 非空）→ `aggressive=true`、清 PANIC、加 `RAGE`。看到火 → `PANIC` + 清空全部 jobs 并返回。
- `ScanSurroundings`（`NPC.cpp:2928-3012`）：以步长 2 沿矩形边扫描到 `LOS_DISTANCE=12`（`NPC.hpp:38`）；记录 `nearNpcs`（最多 16，`nearNpcs.size()>16` 提前终止）、`nearConstructions`、`seenFire`、`threatLocation`；源码注释坦承“slightly wrong”的威胁定位算法（`2935-2940` 附近）。
- 触发点：`NPC::Think()` 每次迭代 50% 概率 `React()`（`NPC.cpp:672`）；`React` 的实现在 `NPCListener` 解析 `AI` 字段后被 `InitializeAIFunctions()` 据 `ai` 字符串绑定（`NPC.cpp:2694-2702`）；`PlayerNPCReact` 与 `AnimalReact` 是两套预设函数。

### 5.7 Events：入侵、良性动物、移民、迁徙

字段（`Include/Goblin/Mechanism/Events.hpp:27-48`）：`hostileSpawningMonsters/peacefulAnimals/migratingAnimals/immigrants` 四个 `vector<int>`（NPCType 列表）、`timeSinceHostileSpawn`、`existingImmigrants`（weak_ptr 列表）。构造（`Source/Mechanism/Events.cpp:35-53`）按**小写标签**分类：`attacksrandomly`、`localwildlife`、`immigrant`、`migratory`（NPC 的 tags 在解析时已 `boost::to_lower_copy`，`NPC.cpp:2579-2583`）。

`Events::Update(bool safe)`（`Events.cpp:55-93`；`safe` 由 `Game.cpp:1261` 传 `safeMonths > 0`）：

| 分支 | 条件/概率 | 行为 | 锚点 |
|---|---|---|---|
| 敌对 | `!safe` 时先 `++timeSinceHostileSpawn`；`Random::Generate(25*60*15 - 1)==0`（1/22500）或累计 > `25*60*25`（25 分钟） | `SpawnHostileMonsters()`，重置计时 | `57-64` |
| 良性动物 | 每 tick `Random::Generate(25*60*2 - 1)==0`（1/3000） | `SpawnBenignFauna()`（内部：`peacefulAnimals` 非空且 `PeacefulFaunaCount()<20`；tier ≤ 营地 tier；`Random::Generate(1,10)` 只；落点需 walkable、距营地≥100、草/雪/泥） | `66-69`、`168-187` |
| 清失效移民 | 每 tick | 清 `existingImmigrants` 中失效 weak_ptr | `71-80` |
| 移民 | `existingImmigrants.size() < OrcCount()/7` 且 `Random::Generate(25*60*30)==0`（1/45001） | `SpawnImmigrants()`：tier≤营地 tier 的 `immigrant` 中选一种，`DiceToInt(group)` 只，在 `GenerateEdgeCoordinates` 的 20×1 边带矩形内随机 `CreateNPC`，加入 `existingImmigrants`（供上面的上限统计） | `82-87`、`189-218` |
| 迁徙 | 季节 ∈ {EarlySpring, Spring, LateSpring, EarlyFall, Fall, LateFall} 且 `Random::Generate(25*60*30)==0` | `SpawnMigratingAnimals()` | `89-92`、`220-414` |

`SpawnHostileMonsters`（`133-166`）：
- 候选池权重按 `Camp::GetTier()`（营地等级）分层：`tier <= T-2` 放 1 份；`tier <= T` 放 2 份；`tier == T+1` 放 1 份——即“同阶及以下”权重是“高一阶”的 2 倍。
- `ChooseElement` → `DiceToInt(group)` 只；`GenerateEdgeCoordinates`（`95-131`）在四条边的 20 格长条中随机一条（`Random::Generate(3)` 为闭区间 [0,3]，四个 case 均匀 1/4，四边都可达），若两端点都是无桥水域则最多重试 100 次。
- 公告为红色并定位到边带中点；`timeSinceHostileSpawn = 0`；若 `pauseOnDanger` 配置为真，`AddDelay(UPDATES_PER_SECOND, Pause)`（25 tick 后暂停）。

`SpawnMigratingAnimals`（`220-414`）：
- 选一种 `migratory` 生物，`count = DiceToInt(group) * 3`；若 0 直接返回。
- 先 `GenerateEdgeCoordinates` 直到起点 `a` 可走；在 `a` 生成 1 只“首只”，据 `a` 所在边（`<5`、`>W-5`、`<5`、`>H-5`）选择对侧边，最多 20 次“尝试”（每次至多 3 个候选点：对面边/底/顶等）调用 `firstNPC->findPath(Coordinate)` + `IsPathWalkable()` 找出口。
  - 细节：`while (tries < 20)` 内每个 `tries++` 后紧跟 `if (IsPathWalkable()) break;`；循环结束后用 `if (tries > 20) return;` 判定失败（未 break 时 `tries` 至少为 20/21/22，`[推断]`实际等价于“20 次都失败则放弃”，与条件写法有细微不符）。
  - `IsPathWalkable()`（`NPC.cpp:1748-1755`）在 `findPath` 启动异步线程后立即遍历 `path`，无锁且可能读到未完成结果（见上篇 4.3）；对空路径返回 true。
- 成功后 `CreateNPCs(count, type, a, b)` 生成大群 + 首只；对每只建 `"Migrate"` 作业：`MOVENEAR(出口±5 随机) + FLEEMAP`，并 `StartJob`（**不走 JobManager 入队**，也**未设 `internal`**，所以一旦失败会按普通作业重试 `[推断]`）。
- 公告为绿色。
- `Events` **整个对象不参与存档**：没有 `save/load`，`Game::Init` 里重建（`Game.cpp:709`），因此 `timeSinceHostileSpawn` 与 `existingImmigrants` 读档后清零/清空——读档会重置“25 分钟强制入侵”计时 `[推断]`。

### 5.8 端到端：一次入侵 → 目标机 → 小队/个体

`Events::SpawnHostileMonsters` 在边带生成 `attacksrandomly` 生物（`hostile` 类 AI 的 faction 由 NPC 预设的 `faction` 字段或 `AI` 类型推断，`NPC.cpp:2600-2616`）→ 生成的 NPC 通过 `AddMember` 加入其阵营（`Faction.cpp:52-60`，`active=true`）→ 该阵营每 tick `++activeTime`（`Game.cpp:1345`）→ 其成员在无小队/无当前 job 时经 `AI` 回调调用 `Faction::FindJob`（`NPC.cpp:2016-2023`）→ 目标循环依次执行 `goals[currentGoal]`（DESTROY/KILL/STEAL/PATROL）→ 超时（`maxActiveTime`）后 `Leave` 撤离。玩家一侧：`Squad` 成员每 Think 迭代调用 `GetSquadJob`（先于阵营 `FindJob`）→ `GUARD`/`FOLLOW` 循环；非小队成员由 `PlayerNPCReact` 处理见敌/见火/怯战。

---

## 6. 数据驱动（TCODParser）、Mod 加载与版本化 zlib 存档

### 6.1 Mod 加载顺序与缺省策略

`Mods::Load()`（`Source/Config/Mods.cpp:209-226`）：

1. **核心包必加载**：`LoadMod(Paths::Get(Paths::GlobalData) / "lib" / "gcamp_core", required=true)`，随后把 `loadedMods.begin()->mod` 改名为 `"Goblin Camp"`（`212-214`）。required=true 时，任一 `LoadFile` 缺失抛 `std::runtime_error` → `Game::Inst()->ErrorScreen()`（`160-163`）。
2. **用户 Mods**：遍历 `Paths::Mods` 目录下所有子目录（`fs::directory_iterator`，**文件系统枚举顺序不稳定，目录间存在加载次序不确定性**），逐个 `LoadMod(path)`（无 required）（`216-220`）。
3. `LoadMod`（`133-186`）：元数据 `mod.dat` 若存在则用 `ModListener` 解析（`name/author/version` 必填，`apiVersion` 可选 int，`Mods.cpp:115-127`；`Mods.cpp:143-147`）；随后按**固定顺序**尝试加载 7 类文件：`spells`、`items`、`constructions`、`wildplants`、`names`、`creatures`、`factions`（`LoadFile` 自动补 `.dat`，不存在且非 required 时静默 `return`，`93-115`）；`LoadFile` 抛出的 runtime_error 被捕获，只有 required 才进 `ErrorScreen()`（`157-163`）。
4. 元数据 `apiVersion`：内部默认 `-1`（非 required），核心包为 `0`；`apiVersion != -1` 时若 `!= 0` 记警告忽略脚本，否则调用被注释掉的 `Script::LoadScript`（`165-179`；第 176 行 `// Script::LoadScript(mod, dir.string());`）。因此**脚本系统在此快照中完全关闭**。
5. 所有 mod 加载完毕后：`Item::ResolveContainers(); Construction::ResolveProducts();`（`223-224`）。
6. 每个 mod 目录额外尝试 `TileSetLoader::LoadTilesetModMetadata` 收集 tileset（`164-167`）。

### 6.2 TCODParser 的用法模式

每个 `*.dat` 的加载器都是“**声明结构 → 注册属性/标志/列表 → 建 Listener → parser.run(file, listener)**”：

- `Construction::LoadPresets`（`Source/Mechanism/Construction.cpp:707-755`）是字段最全的样例：声明 `construction_type`，`graphicLength`(int,必填)、`graphic`(int 列表,必填)、`materials`(字符串列表,必填)、`category`(字符串,必填)、`maxCondition`(int,必填)，其余如 `productionx/y`、`spawnsCreatures`、`spawnFrequency`、`placementType`、`tileReqs`、`tier`、`description`、`chimneyx/y`、`slowMovement`、`passiveStatusEffects` 为可选；标志 `walkable/stockpile/farmplot/wall/door/bed/permanent/furniture/blocksLight/unique/centersCamp/spawningPool/bridge`；还嵌套注册 `attack` 结构（`type` 为受控值列表 `slashing/piercing/blunt/magic/fire/cold/poison`，`damage` 为 `TCOD_TYPE_DICE`、`statusEffects`、`effectChances`、`reloadItem`）。
- `ConstructionListener`（`479-705`）把属性写入 `Construction::Presets[constructionIndex]`，标志映射到 `tags[ConstructionTag]`（如 `wall` 同时写 graphic 与 `tags[WALL]`、`door` 同时 `FURNITURE`、`farmplot/door/spawningPool` 必设 `dynamic=true`、`unique` 把 `AllowedAmount` 设为 1、`bridge` 把 `moveSpeedModifier` 设 0，`506-545`）；`properties` 部分（`547-660`）处理 `materials`（按 `Item::StringToItemType`）、`category`、`constructedin`（存到 `constructedInRaw` 的问题实际在 Item 侧，见 6.4）、以及 `animation` 等。
- `Item` 的解析最复杂：`ItemListener` 维护 `presetCategoryParent/presetGrowth/presetFruits/presetDecay/presetProjectile` 等原始字符串缓存，`LoadPresets` 结束后调用 `translateNames()`（`Source/Entity/Item.cpp:469-523`，`translateNames` 在 `246-296`）统一解析名称、展开类别父类（把父类递归加入 `categories` 集合）、转换水果/衰变/投射物；最后 `UpdateEffectItems()`（`521`，实现 `660-678`）建立“效果→物品”索引。`translateNames` 对类别父类的展开是在**遍历 `presetGrowth` 的循环里**顺带做的（`253-266`），因此只有带 `growth` 键的 item 才会做父类展开！`[推断]`：实际 `presetGrowth` 为每个 item 都插了空串条目（`Item.cpp:322-337` 新建时 `insert(size, "")`；覆盖时也重置），所以所有物品都会走到这段逻辑——依赖“每条 item 都有 growth 条目”的隐式约定。
- `NPC::LoadPresets`（`Source/Entity/NPC.cpp:2625-2678`）内嵌 `attack`、`resistances`（按名称匹配）、`tags` lower-case 插入、`equipOneOf`、`faction`（调用 `Faction::StringToFactionType` 懒注册）等；`parserEndStruct` 做默认值补全（plural、faction 按 AI 类型推断，`2600-2616`）。
- `Faction::LoadPresets` 见 5.4；`Faction::StringToFactionGoal` 的字符串映射为 `destroy/kill/steal/patrol/idle`（`Faction.cpp:421-435`），未知一律返回 `FACTIONIDLE`。
- 通用约定：属性/标志名多数用 `boost::iequals` 比较（大小写不敏感）；**但结构体内的实体名（`name`）如何作为键则各监听器不同**（见 6.3）。

### 6.3 同名覆盖矩阵（Mod 复用原版 ID 的方式）

| 数据类型 | 判重键 | 大小写 | 覆盖时重置内容 | 锚点 |
|---|---|---|---|---|
| Item | `item_type` 名的 `boost::to_upper` | 不敏感 | `Item::Presets[idx] = ItemPreset(); name=name; presetGrowth="" ; presetFruits/Decay=空; presetProjectile=""` | `Item.cpp:315-337` |
| ItemCategory | `category_type` 名 `to_upper` | 不敏感 | `Categories[idx] = ItemCat(); name=name; presetCategoryParent[idx]=""` | `Item.cpp:301-314` |
| Construction | `construction_type` 名 `to_upper` | 不敏感 | `Presets[idx] = ConstructionPreset(); name=name; AllowedAmount[idx] = -1`（解除 unique 限制） | `Construction.cpp:483-504` |
| NPC | 原样 `name` 作为 `NPCTypeNames` 键 | **敏感** | `Presets[idx] = NPCPreset(name)` | `NPC.cpp:2507-2518` |
| NatureObject | 遍历全部 preset 用 `boost::iequals(Presets[i].name, name)` | 不敏感（但线性扫描） | `Presets[i] = NatureObjectPreset()`（保留原 `name` 再赋） | `NatureObject.cpp:91-100` |
| Faction | 原样 `name` 作为 `factionNames` 键 | **敏感** | 不重置，属性追加/覆盖到既有对象 | `Faction.cpp:107-119, 351-356` |
| Spell | （本次未逐行重读，主报告记载为原样 name） | 敏感 `[推断]` | — | 未复核 |

**直接后果**：Item/Construction 的“覆盖”是“**整个 Preset 归零后重填**”，所以 mod 若要改原版物品的一个字段必须把 `item_type` 的全部必填属性重新写一遍，否则缺省值（如 `graphic=0`）会破坏显示；NPC 则用 `NPCPreset(name)` 重建（同样要把必填项写全）；NatureObject 也是整结构体清零。Faction 则是**累积**——mod 里重定义 `faction_type` 会把 `goals` 再 `push_back` 一遍而不清空，可能造成目标重复 `[推断]`（`Faction.cpp:368-372`）。

**`UpdateEffectItems()` 不清空旧映射**：每 `LoadPresets` 末尾调一次（`Item.cpp:521`），`EffectRemovers/GoodEffectAdders` 只 `insert` 不 `clear`（`660-678`）。若某 mod 覆盖物品后不再声明某效果，旧的效果→物品索引仍保留，导致“找解药/找增益物品”查到已不存在的映射 `[推断]`。同时重复 insert 的键值相同（multimap? 需确认容器类型）`[推断]`。

### 6.4 跨文件/跨 Mod 的解析顺序约束

1. **物品类别与容器**：`items.dat` 解析时 `categories` 以字符串记录，`fitsInRaw/containInRaw/constructedInRaw` 也只是字符串；`Item::ResolveContainers()`（`Item.cpp:524-535`）在所有 mod 的 items 加载完后才把 `fitsInRaw → fitsin`、`containInRaw → containIn` 并 `components.push_back(containIn)`（`containIn` 会成为产品组件之一，`Use()` 据此识别“产品容器”）。若物品引用了更晚加载的类别，只要其出现在任一 mod 的 items 中就能解析；但 `StringToItemCategory` 对于未出现名字会**新建**类别（参见 `Item::StringToItemCategory` 行为），所以拼写错误不会报错而是静默新建 `[推断]`。
2. **工坊产物**：`Item` 的 `constructedin` 存在 `constructedInRaw`；`Construction::ResolveProducts()`（`Construction.cpp:761-793`）遍历所有 ItemPreset，对 `constructedInRaw` 非空的用 `_ConstructionNameEquals`（`boost::iequals` 比较 construction 名）找建筑 → 置 `conPreset.producer = conPreset.tags[WORKSHOP] = true`、`conPreset.products.push_back(itemType)`、清空 `constructedInRaw`；找不到则 `LOG` 而不抛异常。**因此工坊“是不是 producer”由物品反推**，而不是建筑自行声明；`StockManager::Init()` 又从 `Construction::Presets[*].products` 反推 `producers`（`StockManager.cpp:92-103`），链条为 “item.constructedin → construction.products → stockmanager.producers/workshop 索引”。
3. **Faction 与 NPC**：`NPC::LoadPresets` 里 `faction` 字段调用 `Faction::StringToFactionType` 懒注册；若 faction 数据在 creatures 之后加载（Mods.cpp 的顺序是 creatures → factions），NPC 仍能先建出同名阵营；随后 `factions` 加载时 `FactionListener` 用同一名字取到该索引再填 goals。`Faction::LoadPresets` 在所有字段解析后对全部阵营 `TranslateFriends()`（`415-418`），所以 `friends` 中引用的阵营名可以晚于引用者出现。
4. **tier 依赖**：`StockManager::Init`（在 `Inst()` 首次被调用时）与 `Events` 构造（`Game::Init`）都晚于所有 Mod 加载，因此能读到完整预设。但 `StockManager::Reset()` 后重新 `Inst()` 会再次 `Init()`（`StockManager.cpp:54-57`），这既是读档后重建 `dumpables` 的路径，也是“每次重置耗时随 160 物品 × 44 建筑”的固定成本 `[推断]`。

### 6.5 存档格式：37 字节头 + Boost binary + 可选 zlib

`Source/Config/Serialization.cpp`：

- 规范注释（`45-92`）给出格式意图；`saveMagicConst = 0x47434d50`（“反转 fourcc `GCMP`”，`94`），`fileFormatConst = 0x01`（`97`）。
- `WriteUInt<T>`/`ReadUInt<T>`（`115-145`）：递归地以“高半字先写/先读”序列化，`uint64→uint32→uint16→uint8`。**落盘是大端**，与注释里的“little endian”相反：0x47434d50 落盘字节为 `47 43 4d 50` 即 ASCII “GCMP”（注释称“hex 查看可见 GCMP”是对的，因此注释的字节序描述自相矛盾）。
- 头字段实际写入顺序（`169-204`）：`magic u32`、`format u8`、`compress u8 (0/1)`、`reserved u8=0`、`reserved u16=0`、`reserved u32=0`、`reserved u64=0`×3 → 共 4+1+1+1+2+4+24 = **37 字节**。注释（`82-90`）列出的是 1+4+8+8+8 的保留序列，**漏写 u16**，与实现不一致——外部工具解析将错位 2 字节。
- 读侧对每个保留值逐字节校验必须为 0，否则抛 `"Forward compatibility: reserved value #N ..."`（`228-247`）。“前向兼容”策略=把保留区非零视为未来版本文件并拒绝。
- 压缩：读取 `compressSaves` 配置；为 1 时 `io::zlib_compressor(io::zlib_params(6))`（level 6）（`191-195`）。头不压缩，载荷经 zlib 流。
- 载荷 `WritePayload`：`boost::archive::binary_oarchive` 顺序写 `Entity::uids`、`*Game`、`*JobManager`、`*Camp`、`*StockManager`、`*Map`（`148-155`；读侧对称 `157-166`）。由于每类内 `ar &` 顺序即 Boost 版本化字段顺序，规则要求“新字段只能追加在末尾并用 version 区分”（`45-58`）。
- `Game::LoadGame` 流程（`206-267`）：校验头 → `Game::Inst()->Reset()`（删旧单例）→ 若压缩则 `zlib_decompressor` → `LoadingScreen(ReadPayload)` → `TranslateContainerListeners()` → `ProvideMap()` → `Pause()`。
- 保存：`Game::SaveGame`（`169-204`）→ `SavingScreen`；`Data::SaveGame`（`Source/Config/Data.cpp:268-290`）拼接 `Paths::Saves`、检查重名弹确认框、`SanitizeFilename`（`Data.cpp:106` 标注 TODO，实际不做任何清洗/替换），`DoSave` 调 `Game::SaveGame`（`Data.cpp:131-140`）。`Data::LoadGame`（`248-260`）读文件并 `Game::LoadGame`。
- 保存/加载进度画面 `Game::ProgressScreen`（`Game.cpp:613-652`）：`boost::promise/future` + 新线程跑 `blockingCall`，主线程每 500ms 轮询 `timed_wait` 并 `DrawProgressScreen(spin++)`；注释自称 “XXX heavily experimental”，并警告 `blockingCall` 访问 `TCODConsole::root` 必须先锁 `Game::loadingScreenMutex`（`617-621`）。`SavingScreen/LoadingScreen` 包装在 `Game.hpp:222-230`。

### 6.6 版本化：`BOOST_CLASS_VERSION` 全表与已实现的分支

| 类 | 版本 | 加载侧版本分支要点 | 锚点 |
|---|---|---|---|
| `Map` | 2 | v0 旧 `Direction`；v1 `weather`；v2 高度图与全图 `changedTiles` 标脏 | `Map.hpp:213`，`Map.cpp:801-853` |
| `Game` | 1 | v1 增加 `Stats` 单例与注册 `Ice/Stats/WaterItem`；v0 时 `oldFactionData` 迁移 `TransferTrapInfo` | `Game.hpp:464`，`Game.cpp:2882-3004` |
| `Camp` | 2 | v1 跳过废弃 int/v1 加 `spawningPool`；v2 加 `diseaseModifier`（以字节差分） | `Camp.hpp:100`，`Camp.cpp:245-295` |
| `Faction` | 1 | v0 读 `unusedList`（旧成员表），v1 才读 `jobs/goals/.../membersAsUids/aggressive/coward` | `Faction.hpp:127`，`Faction.cpp:486-520` |
| `Job` | 1 | v1 加 `statusEffects` | `Job.hpp:162`，`Job.cpp:463-470` |
| `JobManager` | 1 | v0 兼容 3 级优先级（读时映射到 4 级） | `JobManager.hpp:66`，`JobManager.cpp:568-589` |
| `StockManager` | 1 | v1 加 `barrelWaterJobs` | `StockManager.hpp:86`，`StockManager.cpp:449-465` |
| `Stockpile` | 1 | v1 加 `demand`/`lastDemandBalance` | `Stockpile.hpp:114`，`Stockpile.cpp:891-897` |
| `NPC` | 1 | v1 加 `jobBegun`；load 末尾 `SetFaction + InitializeAIFunctions` | `NPC.hpp:385`，`NPC.cpp:3559-3633` |
| `FireNode` | 1 | 版本位已声明（本次未逐行核对分支） | `Fire.hpp:53` |
| `StatusEffect` | 1 | 版本位已声明（未核对分支） | `StatusEffect.hpp:103` |
| `NatureObject` | 1 | 版本位已声明（未核对分支） | `NatureObject.hpp:84` |
| 其余（Tile、Task、Squad、Construction、Entity、Item、Container、Spell、SpawningPool、FarmPlot、Door、Trap、Attack、WaterNode、Weather、Coordinate、MapMarker、Stats 等） | 0 | 无版本分支 | 各头文件（由 `grep BOOST_CLASS_VERSION` 汇总） |

> 观察：只有 10 个类真正升过版本；读档兼容逻辑集中在 “聚合根” `Map/Game/Camp/Faction/Job/JobManager/StockManager/Stockpile/NPC`。`Squad` 版本 0 意味着 `orders/targetCoordinates/targetEntities` 任何改序都会破坏旧档；`Construction` 版本 0 且其 `save` 用类型名而非索引（见下）。

### 6.7 读档后处理与指针修复（详见各锚点）

1. `Game::Reset()`（`Game.cpp:2305-2341`）：`npcList/natureList/itemList` 清空（先清 nature 再清 item 的注释：`Ice` 衰变时依赖），随后清空 `staticConstructionList/dynamicConstructionList`（先 item 后做是为了避免 `~Construction` 尝试入库），`Map::Reset()`、`JobManager::Reset()`、`StockManager::Reset()`、`Announce::Reset()`、`Camp::Reset()`、每个 `Faction::Reset()`、`Stats::Reset()`，删除 `StockManagerDialog`/`Menu`、`UI::Reset()`，最后 `delete instance`。
2. `Game::TranslateContainerListeners()`（`Game.cpp:2375-2400`）：遍历 `itemList` 对 `Container` 调 `TranslateContainerListeners()`（把 `listenersAsUids` 还原为裸指针监听者）；遍历 static+dynamic 建筑中的 `Stockpile` 调 `TranslateInternalContainerListeners()`（`Stockpile.cpp:747-753`）。
3. `Game::ProvideMap()`（`Game.cpp:2859-2880`）：给 `npcList`、`staticConstructionList`、`dynamicConstructionList`、`natureList`、`itemList`、`Map` 等重新注入 `Map*`（反序列化后成员 `map` 指针悬空）。
4. `Faction::InitAfterLoad()`（`Faction.cpp:314-324`）在 `Game::load` 中、读 `npcList` 之前调用（`Game.cpp:2974`）；`Faction::TranslateMembers()`（`Faction.cpp:332-341`）在读完 `npcList` 之后（`Game.cpp:2984`）。
5. `NPC::load` 末尾根据 `typeName` 字符串还原类型（`NPC.cpp:3559-3633` 中 `StringToNPCType(typeName)`）并 `SetFaction(faction); InitializeAIFunctions();`（`3632-3633`）。
6. `Map::load` 在版本 ≥2 时把所有坐标塞入 `changedTiles`（`Map.cpp:847-851`），下一次 `Map::Update → UpdateCache` 时重算全部 `CacheTile`——这是读档后缓存的一致性保障（代价是一次全图 O(W×H)）。

### 6.8 未持久化字段与“重置即忘”清单（迁移必看）

| 对象 | 未保存/丢失内容 | 影响 | 锚点 |
|---|---|---|---|
| `Game` | `events`、`delays`、`gameOver`、`refreshStockpiles`、`currentProgressionLevel`、`Statistics` 的 `itemsBuilt/constructionsBuilt` 累积（只保存 `GetOrcs/GetGoblins`，读侧 `RaiseOrcs/RaiseGoblins`） | 读档后入侵计时清零、待执行 delay 清空、进度提示重头、统计部分缺失 | `Game.cpp:2882-3004` |
| `Events` | 整个对象（含 `timeSinceHostileSpawn`、`existingImmigrants`） | 读档重置敌对生成计时 | `Events.hpp:27-36`（无 save/load） |
| `Job` | `mapMarkers`、`fireAllowed` | 读档后尸体/标记可能重复；火焰作业可能被 `InvalidFireAllowance` 拒绝 | `Job.cpp:396-470` |
| `StockManager` | `dumpables`（`Init()` 重算） | 依赖读档后 `StockManager::Inst()` 的重新构造 | `StockManager.cpp:433-447` |
| `JobManager` | `waitingList` 的 `Paused` 状态是存的，但 `failList`、`toolJobs`（由弱引用恢复/清理）、`menialNPCsWaiting/expertNPCsWaiting` 的具体内容随存档 | `AssignJobs` 依赖等待队列；读档后 NPC 需重新 `NPCWaiting` | `JobManager.cpp:555-589` |
| `Squad` | 版本 0，全部字段直存；`NPC::orderIndex` 存于 NPC | — | `Squad.cpp:168-192` |
| `Item` | 读档直接填字段不走构造/析构钩子，库存计数依赖 `StockManager` 存档 | 若 v1 前旧档缺 `typeQuantities` 会走 `operator[]` 默认 0 | `Item.cpp:119-126`，`StockManager.cpp:433-465` |
| `Map` | `CacheTile` 不算存档字段（由 `UpdateCache` 重建） | 读档后首帧缓存为空，需全图标脏重建 | `Map.cpp:847-851` |

### 6.9 存档兼容设计的可迁移结论

- 头部“魔数 + 格式版本 + 压缩标志 + 保留区”的思路值得照搬，但**必须实现与注释一致并配一个外部校验脚本**；保留区建议以“总长度 + 逐项零校验”方式管理，且留一个“向后兼容跳过未知尾部”的机制（Boost 版本机制做不到）。
- 字段顺序敏感 + 版本号追加字段：可用，但应把每个类的 `save/load` 放在同一文件相邻位置，并在 CI 里比对 `BOOST_CLASS_VERSION` 表与 `save/load` 分支（本次即发现 FireNode/StatusEffect/NatureObject 有版本却未核对到分支结构）。
- 指针恢复（监听者、`Map*`、成员 uid）是 Boost 序列化 weak_ptr/裸指针的固有问题；建议迁移到“整数 ID 引用 + 显式 Fixup 阶段”（Goblin Camp 对 `membersAsUids`、`listenersAsUids` 已是这一思路，但仍混杂 weak_ptr 序列化）。
- 存档进度 UI 用线程 + promise 轮询是可行的轻量方案，但需保证 `blockingCall` 不触碰未加锁的渲染资源（现有注释已警告）。

---

## 7. 汇总：字段表、可迁移设计、避坑清单

### 7.1 关键数据结构字段表（速查；详细见上篇各节）

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `Job` | `_priority, completion, preReqs, parent, npcUid, menial, paused, waitingForRemoval, reservedEntities, reservedSpot, attempts, attemptMax, connectedEntity, reservedContainer, reservedSpace, tool, markedGround, obeyTerritory, mapMarkers, fireAllowed, name, tasks, internal, statusEffects` | `Include/Goblin/Task/Job.hpp:49-76, 158` |
| `Task` | `target, entity, action, item, flags` | `Include/Goblin/Task/Task.hpp:24-31` |
| `JobManager` | `availableList[4], waitingList, menialNPCsWaiting, expertNPCsWaiting, toolJobs, failList` | `Include/Goblin/Task/JobManager.hpp:34-41` |
| `StockManager` | 见 3.1（`categoryQuantities/typeQuantities/minimums/producables/dumpables/producers/workshops/fromTrees/fromEarth/designatedTrees/treeFellingJobs/designatedBog/bogIronJobs/barrelWaterJobs`） | `StockManager.hpp:41-54` |
| `Stockpile` | `symbol, a, b, capacity, amount, allowed, reserved, containers, colors, limits, demand, lastDemandBalance` | `Stockpile.hpp:38-52` |
| `CacheTile` | `walkable, moveCost, construction, door, trap, bridge, moveSpeedModifier, waterDepth, npcCount(死), fire, x, y` | `Tile.hpp:153-171` |
| `Map` | `tileMap, cachedTileMap, extent, waterlevel, overlayFlags, mapMarkers, markerids, changedTiles, cacheMutex` | `Map.hpp:37-48, 206-210` |
| `Squad` | `name, memberReq, members, generalOrder, orders, targetCoordinates, targetEntities, priority, weapon, armor` | `Squad.hpp:51-61` |
| `Faction` | `members, membersAsUids, trapVisible, friends, friendNames, name, index, jobs(死), goals, goalSpecifiers, currentGoal, activeTime, maxActiveTime, active, aggressive, coward` | `Faction.hpp:50-72` |
| `Events` | `hostileSpawningMonsters, timeSinceHostileSpawn, peacefulAnimals, migratingAnimals, immigrants, existingImmigrants` | `Events.hpp:30-36` |
| `NPC` 关键常量 | `LOS_DISTANCE 12, MAXIMUM_JOB_ATTEMPTS 5, THIRST_THRESHOLD 15000, HUNGER_THRESHOLD 36000, WEARY_THRESHOLD 18000, DRINKABLE_WATER_DEPTH 2, WALKABLE_WATER_DEPTH 1` | `NPC.hpp:38-44` |
| `Game` 关键字段 | `time, season, age, safeMonths, paused, staticConstructionList, dynamicConstructionList, npcList, itemList, freeItems, flyingItems, stoppedItems, natureList, waterList, fireList, spellList, squadList, hostileSquadList, events, delays, statistics, peacefulFaunaCount, refreshStockpiles, marks` | `Game.hpp:95-161` |

### 7.2 可迁移到自研 WorldBox-like 的子设计

**A. 作业前置链 + 显式预留（保留思路，修正实现）**

- 保留“父子作业 + 前置弱引用 + 1Hz 轮询唤醒”的简洁模型；把 `Attempts(int)` 改名 `SetAttemptMax(int)`、把 `attempts` 重置策略显式化（成功重置、手动取消不重置、永久失败单独标记）。
- 预留改为**引用计数 + 所有者 id**：`reserve(entityId, ownerJobId)` / `release(entityId, ownerJobId)`，重复预留返回 false 而不是覆盖布尔；对容器容量用“已预留量”数值累加；对地图格用 `markMask` 位集而非列表 `Find`。
- `connectedEntity` 的析构回调用显式 `JobCompleted/JobCancelled` 事件替代，避免“工坊队列靠 `~Job` 续杯”这种生命周期耦合。

**B. 工人-工作匹配（保留算法，控制规模与语义）**

- 触发：从“每 tick 全员重算”改为“等待 NPC 集合或待派作业集合变化时重算 + 每 0.5s 兜底”；用版本号去重。
- 规模：行侧也截断（每作业只取距离最近的 K 个 NPC，或每 NPC 只取最近的 K 个作业），构建稀疏候选边；当 `max(rows, cols) > 40` 时先用 KD-tree/网格分桶按距离筛选，再在 ≤30 阶子矩阵上跑 Kuhn–Munkres。
- 权重：`W = 基础分 − w1*曼哈顿距离 − w2*地形代价(粗估) − w3*(工具不匹配) − w4*(技能/专长不匹配)`；用 `W` 归一化到整数并显式设置空位权重（如 0），**不要让“空位”与“合法匹配”共用同一数值语义**；负权/超长距离单独处理（直接不允许匹配）。
- 实现：提前在 `AssignJobs` 前 `erase` 无效 NPC uid（不要依赖 `NPCNotWaiting` 事后清理）；矩阵用 `int32` 扁平数组复用；增量维护 `toolJobs` 计数。
- 频率与线程：把匹配与寻路都放到工作线程/任务队列，帧内只收集结果与发起请求；设置每帧预算（ms）与回退节奏。

**C. 最低库存自动派单经济（保留模型，补齐闭环）**

- 保留“`minimums` + `quantities` → `difference = max(0, min - q)` → 按 multiplier 折算 → 分配到树/矿/水/工坊”的闭环；把它从 `StockManager::Update` 的巨型 if-else 拆成每类“生产策略对象”（`IProducerStrategy: ComputeDemand(type, diff) → jobs`）。
- 数量计数：保留 Item 生命周期钩子，但读档时**重建计数**或在保存时校验；计数变更走事件队列或直接以“物品容器全局扫描”兜底（建议每日一次全量对账）。
- 需求/库存格模型：`demand` 建议改为显式“容量缺口 = 散货数 − 容器容量和”，不再用同一个 `demand[cat]` 既表示正缺口又表示负容量；`GetDemand` 单独暴露 `CapacitySpare`。
- 查询：为每个 Stockpile 维护 `category → set<itemId>`（或按坐标/类别双索引），`FindItemByCategory` 走索引 + 距离优先队列；对“每格一个容器”的假设改为显式“格内可堆叠”的数据结构。
- 生产工坊：订单缺料时保留订单而不是 `pop_front`；把“组件齐全检查”做完整（逐组件计数）；用 `Order` 对象（含 `reservedComponentIds`）表达一次生产；完成/取消通过明确接口 `OnProductionDone/OnProductionAborted` 回调。
- 优先级：`StockpileItem` 的 `TypeQuantity / Minimum` 先判 `Minimum <= 0` 分支；食物仍强制 HIGH。

**D. 25Hz 分层调度 + 脏缓存 + 限额寻路（保留时基，重做调度与缓存）**

- 时基：保留“固定 tick + 概率稀疏 + 1Hz/月级”的分层；把 `Random::Generate(N)==0` 统一改为 `Random::Range(0,N) == 0` 或封装 `chance(1,N)` 消除 off-by-one；把每类工作写进“频率表”并在启动时自检（如 `Naturify` 期望 1/25 vs 实际 1/26）。
- 调度预算：用“每 tick 时间预算（ms）+ 分帧队列”替代单帧全量；例如 `AssignJobs` 可每 4 tick 一次或按需；`UpdateCache` 分批（每帧最多 K 格）。
- 缓存：把 `CacheTile.x/y` 补全或移除；缓存刷新改为“写时标脏 + 读时校验版本号”或“每 tick 只重算脏格并记账”；所有影响缓存字段的 setter 统一走一个 `SetTileState(tileId, mask)`；`WaterNode::Depth` 的 ≤20 截断语义写进常量；`MoveTo/MoveFrom` 若将来读取 `npcCount` 必须标脏。
- 寻路：引入固定大小的寻路线程池/任务队列（如 4–8 线程），任务带优先级与超时；每个 NPC 只保留一个待处理请求（新目标覆盖旧请求）；路径用 `shared_ptr<Path>` 双缓冲，`Move` 读快照而不是 `try_lock`；迁徙/刷怪等批量寻路放到任务队列，避免主线程同步回退；`IsPathWalkable` 等接口要么等待结果要么返回三元状态（未知/可走/不可走），不要对空路径返回 true。
- 缓存一致性：路径计算期间地图变化导致路径失效是常见问题——用 `Map::version`（脏集计数器）在路径上记录“生成时版本”，`Move` 时若版本变化则请求重算（比现有“逐格危险检测”更全面）。

**E. 小队轮转订单与阵营目标机（保留数据，修正语义）**

- `GetOrder` 改为“取当前 order 再自增”：`Order o = orders.empty()?NOORDER:orders[orderIndex]; orderIndex=(orderIndex+1)%orders.size(); return o;`，或在支持多命令时显式定义“从 0 开始”。
- 把 `generalOrder` 与 `orders` 的关系定义清楚（UI 的 `ClearOrders` 已避免历史残留）；PATROL 要么在 `GetSquadJob` 真正实现，要么从 UI 与枚举中移除；`UI::ChooseOrderTargetCoordinate` 中的改写逻辑不应静默把 PATROL 变 GUARD，至少给出提示。
- `NPC::aggressive=true` 的副作用：离队时恢复原值（记录 `wasAggressive`）或改为“小队在场”条件判断。
- 阵营目标机可迁移为“Goal 对象列表，每个 Goal 自带 FindJob/IsComplete/Timeout”；`currentGoal` 越界自动归一；`FACTIONSTEAL` 找不到物品时按 `goals` 轮换而不是无界递增；`Faction::CancelJob` 空实现要补（否则若以后有非 internal 阵营 job，失败时无处理）。
- 事件：把“生成计时器”序列化；`Events::Update` 的概率表集中化；迁徙时先完成寻路再开刷（不要边刷边 `IsPathWalkable`）；`SpawningPool`/`SpawnHostileMonsters` 的 `AddDelay(Pause)` 行为做成可配置。

**F. 数据驱动 + 版本化存档（保留分层，统一约定）**

- 同名覆盖：统一“按规范化键（统一小写/大写）与稳定排序后的 mod 优先级”决定覆盖；覆盖时**基于原预设副本改字段**（Mod 可只写差异字段）而不是整结构清零；对 `UpdateEffectItems` 做“清空重建”。
- .dat 加载顺序：在加载阶段建立依赖图（物品类别→物品→建筑→阵营→生物），两遍解析（先收集名字/ID，再解析引用），避免 `StringToItemCategory` 对未知名静默新建。
- 存档：保留魔数+格式版本+压缩+保留区，但头部写明实际字节序并与实现一致；类版本表自动生成校验；JSON/SQLite/自定义二进制均可，关键是“ID 引用 + fixup 阶段 + 类型名而非运行时索引存储”（如 `Construction::save` 用类型名，`NPC` 用 `typeName`，值得保留）；对未持久化字段（`events`、`Job.mapMarkers`、`dumpables`）显式列清单并默认初始化为确定的初值。

### 7.3 避坑清单（证据化，按主题编号）

| 编号 | 坑 | 锚点 | 规避 |
|---|---|---|---|
| P01 | `Attempts(int)` 写的是 `attemptMax` | `Job.cpp:161-169` | 改名并单测“Attempts(1) = 只给一次机会” |
| P02 | `Attempts(0)` 用作“标记删除” | `JobManager.cpp:538` | 引入 `CancelAndBlock` 显式状态 |
| P03 | `preReqs` 用 weak_ptr，child 存续完全依赖 JobManager 队列 | `Job.hpp:53`、`JobManager.cpp:44-62` | 父子双向持有 shared_ptr 或集中 JobStore |
| P04 | 1Hz 父子唤醒遍历 `waitingList`，无 parent 且 preReqs 非空时每秒把 preReqs 全 `Paused(false)` | `JobManager.cpp:197-207` | 明确唤醒事件，避免“反复唤醒” |
| P05 | 死 uid 永久留在等待向量（`GetNPC` 空时不 erase、Kill/RemoveNPC 不调 NPCNotWaiting、`ClearWaitingNpcs` 无调用者） | `JobManager.cpp:312-374, 484-488`；`NPC.cpp:1794-1831`；`Game.cpp:2174-2183` | 等待队列用 `unordered_set` + 死亡钩子清理 |
| P06 | 矩阵行数=NPC 数无上限；jobs 侧 20 上限 | `JobManager.cpp:395-411` | 行侧也截断/分桶 |
| P07 | 矩阵按值拷贝 + 方阵补齐 + ublas 索引 | `KuhnMunkres.cpp:19`；`JobManager.cpp:408-411` | 扁平数组、复用缓冲、稀疏 |
| P08 | 矩阵用 `(0,0)` 判“无目标”，而 Task 默认 `(-1,-1)` | `JobManager.cpp:428-429`；`Task.hpp:24` | 统一哨兵 `undefined` |
| P09 | 权重上限假设地图 < 8000（10000−曼哈顿） | `JobManager.cpp:430-433` | 归一化权重 |
| P10 | 匹配只按 `tasks[0].target`，与寻路无关 | `JobManager.cpp:431-432` | 用终点/粗估代价 |
| P11 | 入库 `stockDeficit` 除零（Minimum==0） | `Game.cpp:1413-1414` | 先判 Minimum<=0，定义明确优先级 |
| P12 | `FindItemByCategory` 只看各格 `*begin()`，且循环上界 `itemsFound<amount[cat]` | `Stockpile.cpp:118-128` | 维护格内索引或改用多物品容器 |
| P13 | 跨库查找线性遍历全部库（TODO 自承） | `Game.cpp:942,945-1005` | 空间索引 |
| P14 | 工坊缺料 `jobList.pop_front()` 丢单 | `Construction.cpp:817-826` | 保留订单，重试/等待 |
| P15 | `Use()` 组件齐全检查只反映最后一种组件 | `Construction.cpp:379-396` | 每个组件独立校验 |
| P16 | `StockManager::Update` 对 `worki->second.lock()` 未判空 | `StockManager.cpp:228-236` | 先 lock 判空 |
| P17 | `UpdateWorkshops(false)` 只删首个失效项 | `StockManager.cpp:358-378` | 全量清理或 `erase_if` |
| P18 | 树指定 erase 后 for 又 ++，漏掉相邻树 | `StockManager.cpp:142-174` | erase 返回迭代器后不再自增 |
| P19 | `difference -= treeFellingJobs.size()` 不区分树种/物品 | `StockManager.cpp:140` | 按 type 统计 |
| P20 | 概率 `Generate(N)==0` 是 1/(N+1)；`Naturify`、bulk 重算、水桶/生殖池、移民/迁徙多处未减 1 | 上篇 4.2 表；`Map.cpp:749`；`NPC.cpp:423`；`Events.cpp:82,89` | 封装 `chance(1,N)` 并写单测 |
| P21 | `CacheTile.npcCount` 死字段；`operator=` 不写 `x/y` 却被 `GetMoveCost(void*)` 读取 | `Tile.cpp:457-509` | 移除或补全 |
| P22 | `MoveTo/MoveFrom` 不标脏；`WaterNode::Depth` 只在 ≤20 标脏 | `Map.cpp:149-157`；`Water.cpp:324-329` | 与缓存字段同源更新 |
| P23 | `UpdateCache` 在 tick 末才刷新；同 tick 后续 NPC 读旧缓存 | `Map.cpp:778-784`；`Game.cpp:1180-1263` | 统一写入路径/立即标脏+读时校验 |
| P24 | `findPath` 每次 new TCODPath；线程达 12 回退主线程同步 | `NPC.cpp:1726-1745` | 线程池/队列、路径对象复用 |
| P25 | `IsPathWalkable()` 无锁读 `path`；对空路径返回 true（迁徙首试可能误判成功） | `NPC.cpp:1748-1755`；`Events.cpp:252-390` | 状态机等待结果 |
| P26 | `Squad::GetOrder` 先 ++ 导致 orders[0] 首轮跳过 | `Squad.cpp:70-77` | 先取后增 |
| P27 | UI 把 PATROL 静默改写成 GUARD；`GetSquadJob` 未实现 PATROL | `UI.cpp:810-815`；`NPC.cpp:1970-2012` | 明确支持或移除 |
| P28 | 小队成员 `aggressive=true` 的持久副作用 | `NPC.cpp:1900` | 记录/恢复原值 |
| P29 | `Faction::StringToFactionType` 懒注册（名字写错会新建阵营）；`Faction::jobs` 死字段；`CancelJob` 空实现；`Normal`/`PATROL` 常量 | `Faction.cpp:107-119, 302-304`；`Faction.hpp:64` | 启动期校验名字、对齐 ID |
| P30 | `FACTIONSTEAL` `++currentGoal` 越界后靠入口归零；`goalSpecifiers` 短于 `goals` 时卡死 | `Faction.cpp:246-263` | 环状游标 + 长度校验 |
| P31 | `Events` 不存档（`timeSinceHostileSpawn` 读档清零）；`existingImmigrants` 上限按 `OrcCount()/7` | `Events.cpp:55-93`；`Events.hpp` | 序列化或读档后延迟启动 |
| P32 | 迁徙 `tries>20` 边界与 `while(tries<20)` 组合易错 | `Events.cpp:252-362` | 用 `for (attempt=0; attempt<20; ++attempt)` |
| P33 | `Mods::Load` 用 `directory_iterator` 无排序；Mod 顺序不确定 | `Mods.cpp:216-220` | 读取 `mod.dat` 的优先级/名称排序 |
| P34 | Mod 覆盖大小写不一致（Item/Construction 不敏感，NPC/Faction 敏感，NatureObject iequals 线性） | 6.3 表 | 统一规范化键 |
| P35 | `Item::UpdateEffectItems` 不 `clear` 旧映射 | `Item.cpp:521, 660-678` | 清空重建 |
| P36 | 覆盖时整结构清零，只写差异字段的 Mod 会破坏缺省 | `Item.cpp:322-327`；`Construction.cpp:490-494`；`NPC.cpp:2510-2513` | 保留原 preset 作底稿 |
| P37 | 注释与实现不一致：存档字节序（注释 little endian vs 实现大端）、保留字段漏 uint16 | `Serialization.cpp:65-93, 115-145, 183-188` | 生成规范文档并做兼容测试 |
| P38 | `Job::mapMarkers/fireAllowed`、`StockManager.dumpables`、`Game.events` 等不落盘 | 6.8 表 | 明确“可重现/需重建”字段清单 |
| P39 | `JobManager::Update` 先处理 waiting 再清 available，Fail 传播有 1 拍延迟 | `JobManager.cpp:172-249` | 允许一拍延迟或显式事件 |
| P40 | `OutsideTerritory` 任一 task 在领地外即全单失败；需要 `DisregardTerritory` | `Job.cpp:295-313` | 明确“领地策略 = 任务级还是作业级” |
| P41 | `Random::Generate(3)` 的 4-case 用法与“闭区间”约定强耦合 | `Events.cpp:99-130` | 禁止依赖隐式闭区间 |
| P42 | `FindMilitaryRecruit` 只收 “orc” 类型名（硬编码字符串） | `Game.cpp:2185-2203` | 用标签而非类型名 |
| P43 | `StockpileItem` 用 `std::dynamic_pointer_cast` 判断空容器后取 `GetFirstItem()`；若容器内首个物品为空则 itemType 保持容器自身类型 | `Game.cpp:1363-1372` | 防御空元素 |
| P44 | `Item::SetFaction` 与 `~Item` 双路径改库存计数，重复调用/异常路径可能漏计 | `Item.cpp:119-126, 540-547` | 计数集中到 Store 层并在读档重建 |

### 7.4 常量与概率参数表（速查）

| 常量 | 值 | 定义/锚点 |
|---|---|---|
| `UPDATES_PER_SECOND` | 25 | `Include/Goblin/Util/GCamp.hpp:18` |
| MainLoop 目标周期 | 40ms | `Source/Util/GCamp.cpp:153` |
| `MONTH_LENGTH` | 6000 tick（4 分钟） | `Include/Goblin/Util/Game.hpp:43` |
| `Job::attemptMax` 默认 | 5 | `Source/Task/Job.cpp:50` |
| 匹配每类作业上限 | 20 | `Source/Task/JobManager.cpp:398-405` |
| 寻路并发上限 | 12 | `Source/Entity/NPC.cpp:1736` |
| `thinkSpeed` | 5（≈5Hz） | `Source/Entity/NPC.cpp:109`，循环 `664-705` |
| `LOS_DISTANCE` | 12 | `Include/Goblin/Entity/NPC.hpp:38` |
| `THIRST_THRESHOLD` / 死亡线 | 15000 / >30000（`*2`） | `NPC.hpp:41-43`；`NPC.cpp:445-452` |
| `HUNGER_THRESHOLD` / 饿死线 | 36000 / >72000 | `NPC.hpp:42`；`NPC.cpp:456-461` |
| `WEARY_THRESHOLD` | 18000 | `NPC.hpp:43` |
| 自由物品入库扫描 | 1/125 每 tick；≥100 件抽样 `max(100,size/4)` | `Game.cpp:1220-1245` |
| 水更新 | 1/50 + 末 10 节点 | `Game.cpp:1154-1178` |
| 火更新 | 每节点每 tick 50% | `Game.cpp:1313-1331` |
| 敌对入侵 | 1/22500 每 tick 或 25 分钟强制 | `Events.cpp:58-64` |
| 良性动物 | 1/3000 每 tick，上限 20，距营地≥100 | `Events.cpp:66-69, 168-187` |
| 移民 | 1/45001 每 tick 且 `existingImmigrants < OrcCount()/7` | `Events.cpp:82-87` |
| 迁徙 | 春秋 6 季，1/45001 每 tick | `Events.cpp:89-92` |
| 肥/尸倾倒（SpawningPool） | 1/101 每 tick，`jobCount<4` | `SpawningPool.cpp:90-130` |
| `SpawningPool` 扩展/生成 | 1/126 每 tick | `SpawningPool.cpp:170-180` |
| 材料回收率 | 80%（`Generate(9)<8`） | `Construction.cpp:220-224` |
| 生产进度阈值 | 100 次 USE（≈20 秒） | `Construction.cpp:379,467-469`；`NPC.cpp:993-1011` |
| 需求再平衡阈值 | 10 | `Stockpile.cpp:610-615` |
| 饥渴/疲劳处理抽检 | 1/125 每 tick（30 秒） | `NPC.cpp:445-447` |
| `Naturify` | 1/26 每 tick | `Map.cpp:749` |
| 默认小队兵源 | 仅玩家阵营 orc，最高 health | `Game.cpp:2185-2203` |
| `Faction::maxActiveTime` 默认 | `MONTH_LENGTH/2 = 3000` tick（数据可覆盖；<0 为无限） | `Faction.cpp:44`；`Faction.cpp:380-386` |

### 7.5 端到端调用链索引（≥3 条）

1. **“设置最低库存 → 自动生产 → 入库”**：UI `StockManagerDialog` spinner 绑 `SetMinimum`（`StockManagerDialog.cpp:76-77`）→ `StockManager::Update` 1Hz 读 `minimums` 计算 `difference`（`StockManager.cpp:130-249`）→ 工坊 `Construction::AddJob(type)`（`284-294`）→ `SpawnProductionJob` 预留组件、建 pickup+生产作业（`795-866`）→ `AssignJobs` 配对（`JobManager.cpp:376-518`）→ NPC `Think` 执行 FIND/MOVE/TAKE/PUTIN/USE（`NPC.cpp:978-1011` 等）→ `Construction::Use` 至 100 产出（`Construction.cpp:317-469`）→ 生产作业 `Complete` → 1Hz 清除 → `~Job` → `CancelJob(0)` 续杯（`Job.cpp:64-79`；`Construction.cpp:296-315`）→ 产品 `CreateItem` 在 `ProductionSpot` 成为自由物品 → 下次入库扫描（1/125）或 `refreshStockpiles` 触发 `StockpileItem`（`Game.cpp:1217-1246, 1349-1462`）→ `Stockpile::FindItemByCategory` 找容器/`FreePosition` → 入库 `Container::AddItem` → `Stockpile::ItemAdded` 计数/需求/再平衡（`Stockpile.cpp:596-645`）。
2. **“建造建筑”**：`PlaceConstruction`（`Game.cpp:133-243`）→ 材料预留 + buildJob + pickup 子作业（Parent/PreReqs）→ `AddJob` → 1Hz `JobManager::Update` 解冻 → `AssignJobs` → NPC `MOVEADJACENT/BUILD`（`NPC.cpp:788-811`）→ `Construction::Build`（`Construction.cpp:201-270`）→ 注册工坊 + `UpdateQuantity(prod,0)` → 完成。
3. **“砍树 → 原木 → 生产”**：玩家 `DesignateTree` → `StockManager::UpdateTreeDesignations`（`Game.cpp:1760`；`StockManager.cpp:391-417`）→ `StockManager::Update` 的 fromTrees 分支建 “Fell tree”（`143-174`）→ NPC FELL/HARVEST → 原木入自由物品 → 入库扫描 → 库存 `typeQuantities[Log]++` → 下次 `Update` 触发工坊生产（同链 1）。
4. **“敌对入侵”**：`Events::Update` → `SpawnHostileMonsters`（`Events.cpp:58-64, 133-166`）→ `CreateNPCs`（`Game.cpp:2239`）→ `NPC` 构造时 `AddMember` 到其 faction（`Faction.cpp:52-60`）→ 每 tick `Faction::Update` 计时（`Game.cpp:1345`；`Faction.cpp:141-145`）→ 无 job 时 `GetSquadJob`→`FindJob`（`NPC.cpp:1628-1652, 1895-2014`；`Faction.cpp:202-300`）→ `StartJob` → `Think` 执行（GETANGRY / MOVENEAR / KILL / FLEEMAP…）→ `TaskFinished`（`NPC.cpp:208-266`）→ 成功/失败回 JobManager 或直接丢弃（internal）。
5. **“小队命令”**：`SquadsDialog::SelectOrder`（`SquadsDialog.cpp:223-244`）→ `UI::ChooseOrderTargetCoordinate`（`UI.cpp:805-818`）→ 点击目标 → `Game::SetSquadTargetCoordinate`（`Game.cpp:2210-2219`）→ `Squad::AddOrder/AddTargetCoordinate`（`Squad.cpp:78-100`）→ 小队成员空闲时 `GetSquadJob`（`NPC.cpp:1895-2014`）→ `GetOrder` 轮转取命令 → 生成 `Follow orders` internal job → `GET` 执行 → WAIT 到点后循环。

### 7.6 本次未完全复核/未读清单（供后续探针）

- `Door.cpp`（58 行）门开关是否调用 `SetWalkable`/标脏：未逐行复核，故 4.4 只列“待查”。
- `Fire.cpp`、`Water.cpp`（除 `Depth` 外）、`Weather.cpp`、`Spell.cpp`、`StatusEffect.cpp`（版本 1 分支）、`Trap.cpp`、`Ice`、`NatureObject.cpp`（除监听器）、`Stats.cpp`、`Scripting/*`（本快照脚本关闭）、`vendor/libtcod` 内部 `TCODPath::compute`（A* 实现与代价回调频率未读）。
- `NPC::FindJob` 的死代码/回调注册（`2016-2023` 从 `Presets[type].ai` 查表），及各 `AI` 字符串对应的实际函数映射细节。
- 主报告已覆盖而不重复的 UI/渲染/地图生成算法细节。
- 部分 `ConstructionListener` 的属性解析（`547-660`）仅抽样阅读；`ItemListener` 的其余属性分发未逐行抄录。

### 7.7 结论

Goblin Camp 的“作业—匹配—经济—调度”是一条自洽但**强耦合于单主线程、固定频率与全局单例**的设计：Job 的前置链/预留/重试语义完整且精妙（也埋了命名与生命周期坑），Hungarian 匹配思想正确但规模控制粗糙，StockManager 的“最低库存即派单”把生产链完全数据驱动化（物品 `constructedin` 反推工坊），25Hz 分层 + 贪心概率稀疏 + 脏缓存 + 12 线程寻路在早期规模下可行，但缓存字段不完整、寻路非池化与 1Hz/25Hz 全量扫描在规模放大时成为瓶颈。数据驱动与存档的版本化骨架（TCODParser + Boost 版本 + zlib 头）清楚，但注释与实现脱节、Mod 覆盖规则不统一、若干字段不落盘。迁移到自研 WorldBox-like 时，建议**保留其“作业前置链 + 最大权匹配 + 最低库存策略 + 脏集缓存 + 数据驱动”的思想，重写规模控制、预留计数、缓存一致性与存档规范**——本文件第 7.2 节给出可直接照搬/改造的设计要点，第 7.3 节给出 44 条带锚点的避坑清单。
