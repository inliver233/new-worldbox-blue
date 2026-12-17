
## 4. 实体、AI 与任务系统

### 4.1 实体表示：普通对象 + ID 映射 + 全局 ID 池

Ashfolk **不是 ECS**，而是“OOP 实体对象 + 数据目录 + typed-array 网格”的混合体（`docs/plan.md` 的 ECS 调研一节明确写“All of them model entities; Ashfolk's heavy data is a grid of up to millions of cells… We take the ideas… and keep our stores”）。

- 人类 `Person`（`simulation/society/person.ts:47-74`）是普通对象，字段见表 4-1；部落 `Tribe`（`society/tribe.ts:69-98`）、动物 `Animal`（`fauna/fauna.ts:68-90`）、建筑 `Building`（`society/buildings.ts:34-53`）同构。它们存于数组（`#people`、`#animals`、`#buildings`）并辅以 `Map<id, T>` 做 O(1) 查找（`society.ts:145-146`、`fauna.ts:155-156`、`buildings.ts:128-129`）。
- 全局 ID 由单调递增的 `IdentifierSource` 发放（`simulation/identifiers.ts:1-19`），人、动物、建筑、部落、核弹 `dropId` 共用一个序列，快照只存 `identifiers: number`（`simulation.ts:83, 355, 382`）。死亡或销毁不回收 ID，避免悬空引用。
- 每个实体有自己的 `mover: Mover`（`agents/movement.ts:29-50`），字段表见表 4-2。动物与人类共用同一套移动/寻路/跳跃/涉水代码（`fauna.ts` 直接导入 `moveAlong/setDestination`）。
- 未随快照保存的瞬态字段会被显式清洗：`savedPerson` 把 `job` 置空、未跳跃者 `pose="idle"`（`society.ts:72-81`），`savedTribe` 清空 `claimedPlants` 并对每个成员任务调用 `job.cancel?.(saved)`（`:83-93`）；加载后部落的“当前施工地”等由任务系统重建。`savedMover`（`movement.ts:91-111`）默认清空路径与速度（正在跨桥的动物在 `faunaToRestore` 里保留路线并重新寻路，`simulation.ts:132-165`）。

**表 4-1 `Person` 字段（`src/simulation/society/person.ts:47-74`）**

| 字段 | 类型 | 语义 / 取值 |
|---|---|---|
| `id` | number | 全局标识 |
| `tribeId` | number | 所属部落 |
| `age` / `lifespan` | number | 岁；`lifespan = 38 + rand*22`（`:13-14, 103`），`YEARS_PER_DAY = 1`（`:10`） |
| `hunger` / `warmth` / `energy` / `health` | number | 0–1 需求/状态 |
| `isAlive` / `causeOfDeath` / `deathSeconds` | boolean / `DeathCause\|null` / number | 尸体 40 秒后清除（`society.ts:27, 106-108`） |
| `job` | `Job \| null` | 当前岗位（状态机对象，不是枚举） |
| `mover` | `Mover` | 位置、朝向、路径、障碍缓存、跳跃、水花 |
| `carrying` | `{amount, item, resource}` | 手中携带物（一次只带一种资源） |
| `weapon` | `{kind, material} \| null` | 武器 |
| `homeId` | `number \| null` | 床位归属（`housing.ts:23-33`） |
| `name` / `isFemale` / `appearanceSeed` / `phase` / `pose` / `speed` | — | 表现层与动画相位 |
| `dangerCheckSeconds` / `rethinkSeconds` / `strandedDay` / `lastBirthDay` | number | 节流计时器（避免每 tick 全量思考） |

**表 4-2 `Mover` 关键字段（`src/simulation/agents/movement.ts:29-50`）**

| 字段 | 类型 | 说明 |
|---|---|---|
| `x,z` / `heading` | number | 世界坐标（米）与朝向 |
| `path` / `pathIndex` / `goalX,goalZ` / `arrivalDistance` | `Waypoint[]` / number | 路径点序列（区域 A* + 细化后的拐点） |
| `velocityX,velocityZ` | number | 供渲染插值/朝向 |
| `stuckSeconds` | number | 卡住累计，超过 `GIVE_UP_SECONDS=2.5` 触发重规划 |
| `nearbyObstacles` / `scannedX,Z` | `Obstacle[]` / number | 障碍缓存（移动超过 `OBSTACLE_SCAN=4` 才重扫，`movement.ts:408-426`） |
| `futileReplans` / `closestReplanDistance` | number | 重规划无进展计数（上限 `MAXIMUM_FUTILE_REPLANS=3`） |
| `hop` / `hopSpeed` / `splash` | `Hop\|null` / number / `Splash\|null` | 跳跃过溪/沟与落水水花 |
| `radius` | number | 碰撞半径（人 0.3m，动物按种类） |

### 4.2 人的三层 AI：反射 → 岗位状态机 → 周期性重新决策

**第一层：危险反射**（`society/decisions.ts:135-175`）。每 tick 进入 `updateMind` 时先 `reactToDanger`：若当前不是 `flee`，先检查是否站在火里（`isStandingInFire`，`needs.ts:87-101`，取所在格 `fields.fire > 0.2`），是则 `fleeFrom(FIRE_ESCAPE_RADIUS=40)`；否则每 `DANGER_CHECK_SECONDS=0.5` 秒查一次 `hazards.dangerNear(x,z,DANGER_AWARENESS)`（龙卷风/爆炸/地震/核弹等写入的 `DangerZone`）并 `respondToFoes`（`rivalry/responses.ts`），命中则直接 `assignJob(new FleeJob(tick, danger))` 或战斗响应任务。危险区由各神力用 `hazards.addZone({radius, remainingSeconds, x, z})` 写入（如 `tornadoes.ts:121`），`HazardMap` 按秒衰减。

**第二层：岗位状态机**。`advanceJob(tick)`（`decisions.ts:91-113`）调用 `person.job.update(tick)`，用返回值作为下一个 `Job`；`Job` 接口只有 `kind`、`update(tick): Job | null`、可选 `cancel/claimedPlant/isExpedition`（`jobs/job.ts:77-84`），因此“切任务”是返回新对象，不需要全局任务表。任务内常见的两步状态机由 `Errand` 封装（`job.ts:198-256`）：`travel → work（站定、面向目标、累计 workSeconds）→ finished/abandoned`，到达判定 `isAtGoal` 以 `WORKPLACE_TOLERANCE=3` 米容差、`WORK_ARRIVAL_DISTANCE=0.3` 为终点半径。工作位置不是目标本身，而是 `workSpot`（`job.ts:128-140`）：取“植物半径 + reach”的 stand-off 距离上的干燥可站点（`dryStandSpot`），找不到就沿人物→目标方向外推再 `nearestDrySpot`，避免人站进水里/火里。

**第三层：周期重新决策**。`updateMind`（`decisions.ts:43-69`）：没有任务则立刻 `decideJob`；有任务则每 `RETHINK_SECONDS=5` + `random*4` 秒才考虑打断。打断规则 `shouldInterrupt`（`:185-213`）按硬到软：

1. `UNWAVERING_JOBS = {flee, raid}` 永不打断；
2. `STEADFAST_JOBS = {defend, envoy, fight, hide, migrate}` 只在“快饿死且队里有粮”时打断（`isStarving`：`hunger > 0.75 && (队库存食物≥1 || 随身食物≥1)`，`:177-183`）；
3. 其他任务：快饿死 → 打断；夜晚且任务不在 `NIGHT_JOBS={clay, deliver, eat, mine, sleep, warm}` 且不是远征 → 打断；远征任务但季节不在远征季（`isExpeditionSeason`）→ 打断；`eat/warm` 不打断；最后检查“前往目标途中会冻僵”（`isFreezingOnTheWay`，`:215-223`）→ 打断去取暖。

不在节流期时，每 tick 仍会 `updateNeeds`（`needs.ts:22-41`）：饥饿增长 `(seconds/NEED_SECONDS)*hungerRate*规则`，`NEED_SECONDS=240` 秒，成人 0.95、儿童 0.75；睡眠回精力 +2.8/天，清醒 -1/天；保暖/受冻由 `chillPerDay` 与是否 `isSheltered` 决定；饥饿 >0.95 每日掉血 0.9、体温 <0.06 每日掉血 0.8、吃饱且暖和每天回血 0.5；站在火上每秒掉血 `0.12*(0.5+火强)`；年龄 +`1 岁/天`（`YEARS_PER_DAY=1`，所以一天=一岁，平均寿命 38–60 天）；死亡原因按最弱需求归因（`weakestNeed`，`:115-125`）。

**`decideJob` 优先级链**（`decisions.ts:225-268`）是清晰的“生存 > 交付 > 归营 > 夜晚 > 吃饭 > 保暖 > 儿童 > 劳动”顺序：

```
if 部落正在迁徙: 迁徙中饿 → 就地吃；否则 MigrateJob
if isStarving: EatJob(mealPlace)
if 手里拿着非食物: DeliverJob
if 不在远征季且离营地 > HOMEWARD_DISTANCE(220m): HomewardJob
if 夜晚: 附近有够暖的庇护所 → WarmJob，否则 SleepJob
if hunger > HUNGRY(0.5) 且有粮: EatJob
if 手里有东西: DeliverJob
if 需要取暖: WarmJob
if 儿童: 有 50% 概率且非冬且年龄≥7 且不“不值得找” → 采浆果，否则 WanderJob("play")
成人: chooseWork(tick) → 无可用工作则 WanderJob("idle")
```

### 4.3 工作选择：效用权重 + 加权随机（`society/work-planner.ts`）

成年人的“工作”不是硬优先级，而是把所有**当前可提供的工作**打分后做一次按权重的随机抽取（`WORK_OPTIONS`，`work-planner.ts:38-185`；`chooseWork`，`:216-250`）。权重乘上一个需求紧迫度或短缺度：

| 工作 `kind` | 触发条件（摘要） | 权重 | 锚点 |
|---|---|---|---|
| `build` | 有在建工地；远工地还要求远征季、队伍 <4、粮食够每人 2 份 | 6 | `work-planner.ts:39-67` |
| `tend` | 篝火已建成、燃料 <0.45、库存木 ≥1 | 9 | `:68-84` |
| `gather` | 非冬且 `isWorthIt("berries")` | `4 × foodNeed` | `:85-99` |
| `hunt` | 已掌握 `spear`、有武器、`isWorthIt("game")` | `3.2×foodNeed + (冬?1.5:0)` | `:100-116` |
| `fish` | 已掌握 `fishing` 且 `isWorthIt("fish")` | `2.6 × foodNeed` | `:117-131` |
| `farm` | `neediestField` 返回田与任务 | 收获 3.6 / 播种 2.6 / 照料 1 | `:132-151`、`farming.ts:39` |
| `chop` | `isWorthIt("wood")` | `3.4 × woodNeed` | `:152-166` |
| `pray` | 图腾已建成 | 长者 2 / 其他人 0.4 | `:167-183` |
| `clay` | 掌握 `pottery`、需要黏土、远征季 | `2.2 × (1 - clay/wanted)` | `era-work.ts:22-46` |
| `mine` | 远征季、有已建矿井且该矿种最缺 | `2.4 × need`（目标铜14/铁14/锡9） | `era-work.ts:47-67, 125` |
| `craft` | `chooseCraft` 返回配方 | 工具2.6/铜2.4/青铜2.4/铁2.4/陶2/长矛1/弓0.8/箭0.8 | `era-work.ts:68-84, 129-138` |
| `plant` | 非冬且有种植空位 | 1.3 | `era-work.ts:85-105` |
| `pick` | 果园有熟果 | `3×foodNeed + 0.6` | `era-work.ts:106-122` |
| 长者惩罚 | 对 `chop/hunt/mine` | 权重 ×0.25 | `work-planner.ts:26-27, 229` |

需求函数（`work-needs.ts:30-42`）：`foodNeed = max(0.15, 1 - totalFood / (memberCount × daysOfFood + 6))`，`daysOfFood` 平时 4、冬前（season ≥ 1.6）7；`woodNeed` 类似（基础 6 + 在建所需 + 过冬柴 12 或平时 4 + 制陶 8）。`isWorthIt(resource)` 用 `lastScarcity[resource]` 冷却：浆果 0.3 天、鱼 0.5、兽 0.4、木 0.4、黏土 1 天（`work-needs.ts:12-18`、`tribe.ts:165-171`），防止全族反复去已经被搜空的地方。

**优点**：不同职业的“紧张程度”天然通过权重表达（食物不够时采集/钓鱼/狩猎权重成倍上升；冬天狩猎+1.5；缺木时砍树变重），不需要复杂的计划器；`claimedPlants`（`tribe.ts:75`）和 `isFreePlant`（`job.ts:142-144`）保证同一株果丛/树不会被两个人同时认领，`releaseClaim` 在换任务时释放（`decisions.ts:125-133`）。**代价**：所有工作共享全族库存，没有个体偏好，也没有“职业”持续性；`[推断]` 同一时刻大量同类工作（如同时 10 人砍树）可能都通过 offer 并重复选择同一目标附近区域，只能靠冷却与 `claimedPlants` 部分缓解。

### 4.4 建筑与农田：规划器顺序、随机选点与“整平”

- **建筑规划**（`society/camp-plan.ts:36-49`）：`PLANNERS` 是一个有序函数列表：`campfire → shelter → storehouse → kiln → granary → mine → smelter → totem → upgrade（升级现有住所找到更好的 DWELLING_LADDER）→ workshop → forge → enclosure（木栅/石墙）`。每个规划器检查“是否已解锁科技（`knows(tribe, BUILDINGS[kind].technology)`）、是否在推迟期、是否已有/是否缺”后给出 `BuildingPlan{kind, origin=campPoint, nearest, farthest, depositId, replacesId}`；`shelterPlan` 只在 `housingCapacity < memberCount + 2` 且未超 12 座时要求新建（`camp-plan.ts:89-105`）。
- **计划与省钱**（`society/construction.ts:36-102`）：每 `PLANNING_SECONDS=3` 秒（`tribe-life.ts:23, 164-175`）且当前没有在建工地时执行 `planConstruction`。它同时算出 `savingGoals`（前 `PLANS_TO_SAVE_FOR=3` 个未停滞计划的总成本，供 `constructionNeeds` 告诉伐木工要存多少木/黏土，`:104-112`）并选择第一个**现在就付得起**的计划；付不起时若卡在同一个目标超过 `LONGEST_STALL_DAYS=2.5` 天，就把该建筑 `stalled[kind]=day+1.5` 暂时搁置并去存下一个（`:74-96`），避免因为缺铁永远卡死整个营地升级。
- **选址**（`construction.ts:114-153, 179-201`）：非围墙类建筑在 `[nearest, farthest]` 环带内做最多 `PLACEMENT_ATTEMPTS=36` 次随机采样，要求：中心格可走且 `occupancy === NO_BUILDING`；整个占地圆内每格可走、非水池、坡度 ≤ 该建筑 `steepestSlope`（0.4–0.7）、未占用；与其他建筑圆心距离 ≥ 双方 `footprint + BUILDING_GAP(3m)`（篝火 1m）；且从营地到该点直线路径“干燥”（`isDryWay`）；需要整平的建筑还要在 `planPad` 生成的整平地基上满足高差 ≤ `DEEPEST_LEVELING`。最多 36 次都不满足就挑最平的一个；全都失败则 `postponed[kind] = day+1.5`（`:65-69`）。
- **落成**：`startBuilding`（`:236-264`）先 `buildings.add` 并**一次性扣除全部成本**（`spendResources`），清除占地 + `CLEARING=4m` 内的植物，必要时 `levelPad` 把地基整平并 `markHeightChanges`；`assignSlot` 把新工地写入部落的 `campfireId/shelterIds/totemId/...` 槽位，并给被替换的旧建筑打 `isRetiring`。完工由 `BuildJob` 累计进度触发 `completeConstruction`（`:302-318`）：清空 `constructionSiteId`、写编年史、移除旧建筑、重新分配床位、给部落 +`BUILDING_LEARNING=2` 知识。
- **农田**（`society/farming.ts`）：田数上限 `MAXIMUM_FIELDS=12`，目标数 `min(12, FIRST_FIELDS=2 + (ploughing?2:0) + memberCount*0.5)`（`:23-26, 47-51`）；选址要求可放置、坡度 ≤0.3、非踩踏地、地面肥力 ≥0.4、营地有干路，40 次尝试，每次一半概率紧邻已有田（`:53-109`）；开田把地面换成 `Ground.Farm`、占用地写入 `occupancy=PLOT_GROUND`，并把 `crop/cropCodes` 写入世界字段供渲染（`world.setCrop/setCropCode`）。作物按“季”生长：`growField` 中 `growth += seasons * (1 + tending*0.45) / growSeasons`，冬季停长，过收获季未收则清零（`:186-206`）；6 种作物（小麦/大麦/亚麻/胡萝卜/萝卜/豆）各有播种与收获季窗口、产量与所需科技（`content/crops.ts:24-70`）；`tending` 每次照料衰减 0.5/天，`fieldTask` 优先级 收获 3 > 播种 2 > 照料 1（`farming.ts:39, 265-279`）。
- **制作**（`society/workshops.ts:19, 45-70, 130-140`）：`CRAFT_ORDER = ["tools","pottery","copper","bronze","iron","spears","bows","arrows"]` 固定顺序；`isWanted` 用目标库存判断（陶器 12、金属 10、箭 36、长矛 `2 + 0.25×人口`、弓 `1 + 0.2×人口`、工具需材料升级）；成品站：陶窑 `kiln`、熔炉 `smelter`、锻炉 `forge`、作坊 `workshop`（`content/recipes.ts:19-92`）。带金属头的配方（长矛/箭/工具）会把当前最佳金属额外作为输入（`headedInputs`，`workshops.ts:72-80`）。

### 4.5 科技、时代与知识

- 科技表 19 项（`content/technologies.ts:3-174`）是线性有向无环图，字段 `cost/name/needs/requires`；`nextTechnology(known)` **按数组顺序返回第一个前置已满足且未掌握的科技**（`:188-197`）——也就是说科技发现路径是线性顺序的，但若某科技因 `needs`（材料）被卡住，后面的科技（即使 `requires` 已满足）也不会跳过它，`[归纳]` 这会阻塞整条线直到凑齐铜/锡/铁矿（例如 `copper` 需 6 `copperOre`）。
- 时代 6 个：`wanderers → stoneAge(fire) → neolithic(farming) → copperAge(copper) → bronzeAge(bronze) → ironAge(iron)`（`content/eras.ts:3-45`），`currentEra(known)` 取满足解锁条件的最后一个（`:65-75`）。
- 每日知识产出（`society/tribe-life.ts:17-21, 67-96`）：`learning = 24（基础）+ 4.5×成人 + 5×长者 + faith×0.05 + 4（作坊）+ 2（图腾）`，乘以 `days` 与 `rules.life.learningSpeed`（默认 1，设置里可 0.2–5）。`discoverUpcoming`（`:98-113`）：若 `knowledge ≥ cost` 且材料满足（`isReadyToDiscover`，`progress.ts:18-24`）则扣除 `cost × DISCOVERY_EFFORT=0.15` 并 `discover`：写入 `technologies` Set、发初始装备（长矛 +3、弓 +1 箭 +12，`progress.ts:30-39`）、写编年史、若跨越时代门槛则 `announceEra` 写“进入某时代”（`:52-67`）。材料不够时 `knowledge` 被截留在 `cost`（`tribe-life.ts:104-108`），不会无限累积。
- 特殊发现：闪电劈中 300m 内有部落会直接教会 `fire`（`powers/lightning.ts:51-59`）；营地附近有野火也会触发“saw a wildfire and kept the flame”（`tribe-life.ts:93-95`）。这是“世界事件→科技”的少数硬编码耦合点。
- 目标与 UI：`tribeGoal` 返回下一个科技、是否被材料卡住、所需文本与知识进度（`progress.ts:77-90`），HUD 的 `TribeSummary.goal`（`frame.ts:70-75`）直接消费。

### 4.6 人口、迁徙、分家与信仰

- **出生**（`tribe-life.ts:177-267`）：每 0.25 天检查一次；条件包括有 15–45 岁女性且距上次生育 >2 天、有 >16 岁男性、食物 > 人口×2.5、有空床位（`housingCapacity` = 4 基础 + 各住所 `capacity`，`housing.ts:17-21`）、儿童数不超过成人数；概率 `odds = elapsedDays × (0.4 + faith×0.004) × min(4, 母亲数) × rules.life.birthRate`，随机抽一位母亲在附近可走点生成婴儿。
- **信仰** `faith`：初始 30，上限 100，每日按 `0.05` 速率向 30 漂移（`tribe-life.ts:269-273`），被 `abundance` 神力、图腾祈祷等提升；影响学习与出生概率。
- **迁徙**（`society/settlement.ts:80-177`）：每 0.5 天 `considerMoving`：若营地被水淹、营火不在且地面焦黑 >0.8、或断粮且浆果/猎物都“不值得找”，立即在 900m 内找新营地；否则 `prospect` 朝最近的未开发矿藏（铜/铁/锡/黏土，`prospecting.ts`）方向寻找更近的营地；搬家会放弃全部建筑与田地、清空认领植物、把所有人切到 `MigrateJob`，`updateMigration` 在 70% 成员抵达 60m 内或超时后结束迁徙（`:36-53`）。`settleWhereTheyStand` 对超时者取成员质心附近的人作为新营地（`:55-78`）。
- **分家**（`settlement.ts:179-245+`）：人口 ≥16、成人 ≥8、部落数 <10、季节 ≤2.3 时按概率分出约 40% 成员（含 2 男 2 女创始人），带走 35% 食物、30% 木、40% 长矛、50% 知识，新部落 `originId` 指向母部落（这也是“亲属关系”判定来源，`relations.ts:52-57`）。初始 `populate()` 在世界生成后用 `STARTING_SPOTS` 13 个坐标尝试放 3 个各 7 人的部落，并按其领地面积放牧群与小型猎物（`simulation.ts:52-68, 314-338`；`HERDS_PER_SQUARE_KILOMETER=0.49`、`SMALL_GAME_GROUPS_PER_SQUARE_KILOMETER=0.74`）。
- **动物群**（`fauna/fauna.ts`）：`ANIMALS` 表定义 5 种（鹿、猛犸、羱羊、狼、野兔）的 `abundance/favoriteBiomes/herdSizeRange/runSpeed/walkSpeed/hitChance/huntingPartySize/breeding` 等（`content/animals.ts:42-153`）；`FaunaSystem.update` 每 tick 调 `#steerHerd`（群目标每 25–65 秒换）、`#updateAnimal`（吃草/逃跑/繁殖/受火伤）、`#breed`（春季产仔，上限 `maximumHerdSize`）、`#disperse`（每天 0.8 概率拆分 2 只另立群）；狼有 `BeastInstincts` 的群猎（`beast-instincts.ts:11-59, 92-105`），会追踪、扑咬、被猎人反击；所有动物共享 `FaunaThreats`（危险区、猎人位置、人作为 `PeopleSense` 猎物）（`simulation.ts:692-712`）。
- **世仇与袭击**（`society/rivalry/`）：`RelationBook` 为每对部落维护 `Relation{first, second, standing(-100..100), stance, isKin, envoyId, truceUntilDay, lastGrudge}`（`relations.ts:25-42`），立场阈值带滞回：≤-50 敌对、≤-15 警惕、≥30 友好，回退到 -35/-8/22 才离开（`:59-73`）；`settle` 用指数衰减使 `standing` 回归基线（亲属 25、陌生人 -5、停战 20），grievance/weariness 分别以每天 0.12/0.06 衰减（`:105-116`）。`RaidCampaigns.consider`（`raid-campaigns.ts:273-299`）：仅 `hostile` 且非停战、无使节；按 `urgency = clamp((grievance-18)/40,0,1)+clamp((-60-standing)/80,0,0.5)` 再乘 `(1-weariness/70)`；概率 `1 - exp(-2.2 × urgency × rivalry规则 × days)`，按日触发。可袭击条件（`#canRaid`，`:331-359`）：双方不在迁徙、防御方人口 ≥8 且粮够、攻击方人口 ≥9、季节 <2.5、无进行中的袭击、不在休整/哀悼期、营地距离 <1600m。宣战先 `takeFood` 扣全队口粮（按距离算 `rations × 战士数 × 0.5`），再 `armForHunt` 发武器、给每个战士 `RaidJob`（`launch`，`:197-272`）；袭击分阶段（整队/进军/劫掠/焚屋/撤退，`raid-phases.ts`），结束按战利品、烧毁建筑、阵亡人数给关系加 grievance/weariness，并给双方戴孝（4 名近处成员 `MournJob`，`#grieve`，`:416-447`）。和平路线由 `peace.ts` 的 `peacePressure/sendEnvoy/agreeTruce` 与 `envoy` 任务承担；`relations.ts` 的停战与 `stanza` 变更写编年史（`stories.ts`）。

### 4.7 寻路与运动：层次化 A* + 转向/偏转 + 涉水/跳跃

**导航结构**（`simulation/agents/navigation.ts` 与 `land-areas.ts`）：

1. **格子代价**：`walkingCost(slope)`（`land-areas.ts:44-54`）——不可走（`world.walkableSlope` 为 null：非岛、水、坡度 ≥1.15）返回 0；坡度 >0.9 返回 `1+6`；>0.55 返回 `1+2.4`；否则 1。`rebuild()` 对全图每格写一次 `#cellCost`（`:99-113`）。
2. **区域图**（`#findAreas`，`:434-463`）：把世界按 `AREA_SIZE=40m`（即 `#cellsPerArea = round(40/cellSize) = 4` 格）分块，每块内用 BFS（`#floodBlock`，`:464-498`）把本块内可走格聚成若干“区域”（area，不跨块），并记录每格所属 area；`#cellCost` 也在重建时算好，所以重建主要是 O(格数) 的洪泛 + 边扫描。
3. **区域边与桥边**（`#linkAreas`，`:499-541`；`#packEdges`，`:641-673`）：扫描每个可走格的正向 4 邻域与 `BrookHops`（小溪对岸跳跃，`brook-hops.ts:6-40`），把相邻 area 连边，边权为两 area 锚点距离 × 两端平均格代价（`#landCost`，`:596-606`）；桥（`Crossing`）连接两岸 area，`#crossingCost` = 到桥头 + 桥长 + 桥尾到对岸锚点（`:629-640`）。边打包为 CSR 式 `edgeStart/edgeTarget/edgeCost/edgeCrossing` typed array。`#findRegions`（`:674-700`）对区域图做 BFS 连通分量，判断“是否同岛可达”（跨水只需桥）。
4. **查询**：`findPath(from,to)`（`navigation.ts:133-139`）先 `isClear(from,to)`——沿线段 `traceHops` 逐格检查 `Passage.Ground`（或在桥面上 `#staysOnDeck` 采样 0.5m 间隔全在桥上，`land-areas.ts:392-406`）——若直线可走直接返回单点；否则 `LandAreas.route`（`:204-234`）：先把起点/终点吸附到可走点（`nearestWalkableSpot`，半径 `SNAP_RADIUS=120`），用 area 级 A*（`#searchAreas`，`:705-735`，`MinHeap`，启发式锚点直线距离 `:701-704`）得 area 序列，再逐段 `#refineLeg`（`:341-362`）在“本段 area 集合”内做 cell 级 A*（`#searchCells`，`:766-816`，8 邻域 + 溪跳边，代价为距离×平均格代价，启发式为八方向 octile 距离 `:834-842`），最后 `#straighten`（`:363-391`，`STRAIGHTENING_LOOKAHEAD=32`）用 `isClear` 尽量拉直；跨桥的段必须以桥头/桥尾为衔接（`#routeOnLand`，`:286-330`）。`walkLength`（`:168-202`）用 area 路径估算长度，供 `isWithinWalk`（`<= 直线×1.5 + 80m`，`navigation.ts:91-95`）判断“这份工作是否值得走”。
5. **岸边回引**：`#measureShores`（`navigation.ts:159-208`）从“可走岸格”和“干燥陆地”分别做多源 BFS 得 `#shoreSteps`（到岸步数）与 `#leadsToSteepShore`；`stepAshore(x,z)`（`:107-127`）让落水者沿步数递减的邻格上岸。`LandAreas.nearestInRegion`（`:140-152`）在目标不可达时按 40/120/300m 半径在同连通分量找替代点，再不行就沿回退点方向 `#retreatToward`（`:853-868`）。
6. **重建时机**：`NavigationGrid.rebuildIfChanged()`（`navigation.ts:52-73`）每 50 tick 被调一次：若 `footingChanges` 为空且 `heightVersion/waterVersion` 未变直接返回；若只有高度区域且该区域内每格“代价未变”且水/岸一致（`#keepsFooting`，`:141-157`），只更新版本号不重建；否则整图重建。水位变化（`features`）会立即触发全量 `rebuild()`（`simulation.ts:785-791`）。
7. **运动**（`agents/movement.ts:174-247`）：`moveAlong` 每 tick 沿当前 waypoint 前进 `min(距离, 速度×地形速度因子×dt)`；地形速度因子是地面 `walkSpeed` 或水中 0.45（`:277-290`）；到达判定 `hasReachedWaypoint`（`:249-275`）：最后一点用 `arrivalDistance`（默认 1.2m），中间点 <0.4m 必到、或 <6m 且当前位置/下一点都不在桥上且 `navigation.isClear(mover,next)`（提前切点）。`tryStep`（`:291-311`）依次尝试 `DEFLECTIONS = [0, ±0.6, ±1.2, ±1.9]` 七个方向绕障，探测距离 `max(step, 2.5)`；若被挡且偏转 ≤0.7 且不在逃水中，尝试 `startHop` 跳过小沟/溪（`planHop`）；向上坡走会按 `1/(1+(rise/run)*1.6)` 减速（`uphillSlowdown`，`:467-473`）；障碍缓存每移动超过 4m 才向 `ObstacleMap.near` 重询（建筑圆 + 树半径 `radiusPerMeter×height`，`world/obstacles.ts:57-92`）。卡住 2.5 秒 `replan`：若距目标比历史最近距离少 2m 以上才清零 `futileReplans`，否则累计，3 次无进展就 `giveUp`（`:562-594`）。

**复杂度与取舍**：area 级 A* 节点数约为 `(640/4)² ≈ 25,600` 个块内的可走连通片（通常几千），cell 级 A* 只在一到数个相邻 40m 块内展开，因此单次寻路通常远小于全图 A*。代价是 `route()` 的 `#refineLeg` 用 `allowedStamp` 限制搜索区域（`:341-350`），如果区域内被新障碍（如新建建筑占格）堵死，需要依赖 area 边的重建或 `replan` 重新搜索；`#searchCells` 可能返回 null 时退化为 `[to]` 直连（`#refineLeg:352-354`），人物再靠 steering 硬绕。

### 4.8 取放与神力（“上帝之手”）

- **抓取**（`simulation/hand/`）：可抓种类 `GRABBABLE_KINDS = ["animal","person","plant"]`（`hand/grab-target.ts:4`）；`GRAB_HANDLERS[kind]` 提供 `lift/carry/canPlace/place/putBack`（`simulation.ts:467-530`）；被抓的对象在 `SocietySystem.#heldId`/`FaunaSystem.#heldId` 中记录并从 AI 更新中跳过（`society.ts:554-556`、`fauna.ts:176-178`）。`held` 状态随帧发给渲染端显示放置圈/阻塞色（`world-renderer.ts:287-298`）。神庙/泉眼/桥面格被 `occupancy` 预留为负数常量（`NO_BUILDING=-1`、`MONUMENT_GROUND=-2`、`SPRING_GROUND=-3`、`PLOT_GROUND=-4`、`CROSSING_GROUND=-5`，`world-state.ts:35-39`），防止建筑与植物侵占。
- **神力注册**（`powers/power-registry.ts:36-77`、`content/powers.ts`）：29 个神力 ID 映射到类型化处理器 `PowerHandler<Id>(target, parameters, services) → PowerOutcome`（`powers/power-handler.ts:25-31`）；参数由 zod schema 定义并携带默认值/范围/单位/标签，供参数面板自动生成 UI（`content/parameters.ts`、`features/powers/power-settings.tsx`）。`PowerTarget{seconds, strokeStartHeight, x, z}` 中 `seconds` 是本次调用覆盖的真实时长（点按为 0、笔刷为帧 dt），因此 `raise/lower` 的抬升量 = `(14 + 0.25×radius) × (strength/0.6) × seconds`（`land-powers.ts:20-24, 63-78`）。
- **笔刷**：`beginStroke` 在起点立即施加 `FIRST_STROKE_SECONDS = 1/30` 秒，之后每个 `#applyStroke(wallSeconds)` 用当前指针位置；`moveStroke` 只改坐标（`simulation.ts:49, 434-465, 732-742`）。因为 `#advanceClocks` 用墙钟秒驱动，暂停时拖笔刷仍会持续塑形。
- **地形编辑原语**（`simulation/world/terrain-editing.ts`）：`cellsInArea` 枚举圆内格（含 `column/row/distance`）；`brushFalloff = 0.5+0.5cos(d/R·π)`（`:74-76`）；`raiseTerrain` 对每格 `setHeight(h + amount×falloff)` 并把旱湖沙地变成泥土（`firmUpDriedLakebed`，`:91-142`）；`flattenTerrain` 向 `targetHeight`（笔刷开始高度）插值并衰减 `carving`（`:144-164`）；`smoothTerrain`、`levelGround`、`carveCrater`、`swellCone` 同类。每次编辑后 `world.finishHeightEdit(region)` 递增 `heightVersion`、标记 `heightChanges/footingChanges`（`world-state.ts:523-534`）。`setHeight` 会把 `baseTemperature` 按 `altitudeChill(旧)-altitudeChill(新)` 同步修正（`:510-521`），且下挖深度受 `minimumEditHeight` 保护（低于原始最低点不超过 60m + 岸边余量，`:45, 504-508`）。
- **灾害循环系统**（除即时 `explode/carveCrater` 外，多为跨 tick 状态机）：
  - **龙卷风** `TornadoSystem`：`chartPath` 预生成以风速为偏向的随机游走折线（`tornado-path.ts` 的 `tornadoPositionAt` 按时间采样），每 tick `rage`（`tornadoes.ts:99-122`）：核心半径 `0.55R` 内拔树（概率 `2.4×force×(1-d/core)`）、整半径内吹灭火焰（`blowOut`）、卷人卷动物、核心伤害（人 0.45/s、动物 0.9/s、建筑 60/s）、吓跑 4R 内动物、写 `DangerZone` 1.2R。路径点不落地为网格，存档只需 `{age, path[], radius, strength}`（`saved-world.ts:173-187`）。
  - **火山** `VolcanoSystem`（`powers/volcanoes.ts:9-45, 114-120`）：前 `SWELL_SECONDS=6` 秒按 `smoothstep` 抬升锥体（`swellCone`）；喷发时长 `20 + 50×strength` 秒，2–6 条熔岩舌沿坡推进；熔岩遇水止步并记 `quenchedCell`、产生蒸汽；冷却 `COOLING_SECONDS=40` 秒；喷发中还会抛射火山弹（`bombBudget`、`BOMBS_PER_SECOND=1.6`）。熔岩格子以 `Map<cell, heat>` 保存在 `Volcano` 内并随快照保存（`saved-world.ts:97`）。
  - **黑洞** `BlackHoleSystem`（`powers/black-holes.ts:17-50`）：吸入人群/动物的引力速度随距离在“核心 1.3×半径/秒 到 边缘 0.55×半径/秒”线性插值，进核心 14% 半径即被吞噬（死亡原因 `gravity`，不生成尸体）；地形按 `EROSION_STAGES=5` 阶段崩解下沉，最后汇水成盆地；水体/建筑/植被分阶段清除（`consumeCell`，`:73-90`），并把被吸入物作为 `BlackHoleInflowEffect.sources`（≤32）发给渲染层做螺旋流特效（`effects.ts:29-51`）。
  - **下落核弹** `FallingBombs`（`powers/falling-bombs.ts:6-80`）：用模拟 tick 计时 `BOMB_FALL_TICKS=44`（4.4 秒游戏时间），暂停时冻结、中途可存档（`durationTicks/remainingTicks`），每 tick 递减，到 0 调 `explode({catastrophe:"nuclear", power:3, radius,...})`。旧存档缺 `durationTicks` 时按 `ORIGINAL_BOMB_FALL_TICKS=28` 兼容（`:7, 20`）。
  - **爆炸/陨石/核爆统一** `explode`（`powers/explosions.ts:37-130`）：`reachScale = 0.85+0.15×power`，陨石/爆炸/核爆共用弹坑深度 `radius×0.3`（power>1.5 再×1.25）、核心 `85%` 半径内水多则视为“水上爆炸”（`isMostlyWater`），植被拔倒/烧焦、四散火种按远近给 0.9→0.12 的点燃概率，并对纪念碑/建筑/人/动物施加范围伤害与 `DangerZone`。
  - **闪电** `strikeLightning`（`powers/lightning.ts:89-114`）：半径 20m 内按 `ignitionChance` 点燃并加 `scorch=0.5`；14m 内人伤害 3、动物 6；18m 内建筑点燃；200m 内动物受惊；自然闪电（`isNatural`）落在湿格（>0.5）时以降水概率被雨浇灭（`:35-41`）。

## 5. 宏观系统

Ashfolk 的“宏观”介于 WorldBox 的国家/文明模拟与 RimWorld 式小社群之间：**没有国家、文化、宗教机构、贸易或外交条约体系**，宏观由 10 个以内的部落（`MAXIMUM_TRIBES=10`）的库存、知识、人口、建筑、领地摩擦、双边关系与袭击构成，所有宏观量都落实为具体的人/建筑/格子。

- **部落（`Tribe`）** 是唯一的宏观主体（`tribe.ts:69-98`）：`stock`（19 种资源）、`technologies`（Set）、`eraIndex`、`knowledge`、`faith`、`memberCount/births/deaths`、`fields/plots`、`buildings` 索引、`lastScarcity`（5 种搜寻资源冷却）、`postponed/stalled`（建筑搁置）、`timers`（出生/作物/每日/规划计时）、`isMigrating/migrationStartDay`、`originId`（亲属关系）、`tools/armory`（工具与武器材质）。这些字段整体 `structuredClone` 进快照（`society.ts:83-93`）。
- **经济闭环**：资源来自采集（浆果/果/鱼/猎/农/矿/采黏土），经 `DeliverJob` 搬回营地入 `stock`（`jobs/deliver-job.ts`）；消耗于建造（一次性扣成本）、制作（配方输入）、吃（`takeFood` 按 `EATING_ORDER` 优先吃鱼/肉/浆果等易腐食物，`stock.ts:10, 56-71`）、袭击口粮与分家携带。仓储决定腐烂：基础容量 40，`storehouse` 与 `granary` 提供额外容量并分别把腐烂系数乘 0.35/0.4；`pottery` 每 10 件把系数向 0.75 拉近；超容量腐烂 ×4（`stock.ts:11-15, 114-139`、`tribe-life.ts:115-148`）。
- **职业与科技耦合**：科技解锁新工作选项（钓鱼/狩猎/农耕/制陶/采矿/制作/种植/采摘），新工作产出资源又满足下一科技的 `needs` 与建筑成本，形成“知识 → 科技 → 新工作/建筑 → 更多资源 → 更多知识”的正反馈；知识上限被材料门槛截留（`tribe-life.ts:101-109`）是防止“先点满科技再补资源”的关键闸门。
- **领地与摩擦**：`rivalry/territory.ts` 的 `Claim` 由部落已完成建筑生成；`land-friction.ts` 的 `chafeAtBorders/watchTrespass` 在有人越界或营地过近时给关系加 grievance；`relations.ts` 的 `aggrieve` 同时扣 `standing` 并记录 `lastGrudge` 类型（`blood/burning/hunting/land/plunder/trespass`，`relations.ts:23, 91-95`）。这些 grievance 正是 `raidUrgency` 的输入。
- **宏观-微观耦合点**：`SocietyContext`（`society-context.ts:23-38`）把 `buildings/chronicle/effects/environment/fauna/fire/hazards/identifiers/navigation/people/random/rivalry/rules/world` 一次性注入；`PersonTick{context, person, seconds, tribe}` 是每 tick 微决策的唯一入参（`:40-45`）。宏观的“知识/库存/关系”只通过工作可用性（`offer`）与任务生成影响个人，个人只通过 `stock` 增减、`addPerson/kill`、`completeConstruction` 等函数回写宏观。
- **编年史 `Chronicle`**（`simulation/chronicle.ts`）：18 个分类（`arrival/beast/birth/building/death/discovery/era/feud/fire/food/gift/hunt/migration/peace/raid/split/warning/weather`，`:1-20`），每条 `{category, text, tribeId, x, z, day, id}`；worker 每帧 `takeEntries()` 交给主线程，主线程保留最近 `CHRONICLE_HISTORY_LIMIT=300` 条（`game-session.ts:13, 260-269`），并以“通知”形式把部分类别弹到 HUD（`world-store.ts:12-22, 108-125`）。这是“历史叙事”层的最小实现，没有事件因果图或统计曲线。
- **升级方向（未实现，`docs/roadmap.md` “Next: Deeper tribes”）**：疾病在营地与兽群传播、医者；外交（同盟/贸易协定/联姻/朝贡）；信仰塑造选择与对神力的反应。也就是说**宏观深度是该项目明确的短板与路线图项**，并非被遗漏。

## 6. 关键数据模型与数据结构

### 6.1 世界状态 `WorldState`（`simulation/world/world-state.ts:150-230`）

`WorldState` 是全模拟共享的“网格单例”，构造自 `GeneratedWorld`：

| 字段 | 类型 / 布局 | 说明 |
|---|---|---|
| `grid` | `WorldGrid` | 网格尺寸与坐标换算（640×640） |
| `terrain` | `TerrainData`（12 个 typed array，`world/terrain-data.ts:19-32`） | 高度 `Float32Array`（米）、`waterSurface`（`NO_WATER=-10000` 表示无水）、`baseTemperature`、`ground`/`biome`/`riverStrength`（Uint8）、`carving`、`coastDistance`、`dryness`、`moisture`、`variation`、`woodland` |
| `fields` | `SurfaceFields`（8 个 Float32Array） | `crop, fire, fuel, heat, scorch, snow, trodden, wetness`（`world-state.ts:61-70`） |
| `canopyFuel` / `initialCanopyFuel` | `Float32Array` | 每格树冠燃料与着火前基准（用于冠火比例判定与演替） |
| `disturbedDay` | `Float32Array` | 最近被火/爆炸/清除扰动的日期（演替年龄） |
| `occupancy` | `Int32Array` | `NO_BUILDING=-1` 或建筑 ID / 负常量（遗迹/泉/田/桥） |
| `cropCodes` | `Uint8Array` | 作物种类 + 围栏位编码（渲染用） |
| `recovering` | `CellSet` | 正在等待演替的格子 |
| `vegetation` | `VegetationStore` | SoA 植物存储（§6.2） |
| `water` | `WaterFeatures` | `lakes/rivers/springs/waterfalls` 对象列表（非逐格） |
| `crossings` | `readonly Crossing[]` | 桥/浅滩；`CrossingIndex` 加速点查询 |
| `monuments` / `monumentConditions` | 数组 | 遗迹与损坏/淹没状态 |
| `deposits` | `readonly Deposit[]` | 矿藏/黏土点 |
| `obstacles` | `ObstacleMap` | 建筑 + 树障碍查询 |
| 变更追踪器 | `RowChangeTracker`/`RegionChangeTracker` | `surfaceChanges, surfaceEdits, groundChanges, heightChanges, waterLevelChanges, footingChanges`（`world/change-tracking.ts:54-133`） |
| 版本号 | `heightVersion/waterVersion` | 地形/水位每次修改递增，驱动掩码缓存与导航增量判定 |
| `generationFingerprint` / `legacyFingerprint` | number | 生成指纹（§9） |

**快照策略：对“重新生成的基础层”存稀疏差分**。`WorldSnapshot`（`world-state.ts:85-100`）中 `terrain` 的 6 个可编辑层（`baseTemperature, carving, ground, height, riverStrength, waterSurface`，`SAVED_TERRAIN_LAYERS`，`:52-59`）以 `sparseDifference(current, generated)` 存为 `SparseValues`；`fields` 中 `crop/fire/fuel/heat/scorch/trodden` 为稀疏差分，`snow/wetness` 为稠密全量（`DENSE_FIELDS`），`occupancy/cropCodes/canopyFuel/initialCanopyFuel/disturbedDay` 也存稀疏差分（`:232-272`）。加载时先 `generateWorld` 重建基础世界，再 `WorldState.restore` 逐层 `applySparse` 覆盖差异（`:274-331`）。原因（`docs/plan.md` “Saves come first”）：整张 640² 地图的 12+8 个 float 数组全量存要数十 MB/档，而玩家实际改动通常只有几块；代价是**存档正确性强依赖生成器不变**，因此引入生成指纹（§9）。

### 6.2 植被存储 `VegetationStore`（`world/vegetation-store.ts`）

- **SoA 通道**：`bornDay, fruit, height, rotation, seed, x, z`（Float32Array）+ `species, state`（Uint8Array），容量 `round(cellCount*1.25)`（默认约 512,000 槽），`#count` 为最高占用水位，空的槽通过 `#freeSlots` 栈复用（`:86-129, 543-560`）。
- **每格链表**：`#firstInCell: Int32Array(cellCount)` + `#nextInCell: Int32Array(capacity)`，`add/remove` 时 `#linkToCell/#unlinkFromCell`（`:638-673`）；因此查询“某格植物”是 O(该格植物数)，而不是扫描全表；`canopyFuelInCell` 通过遍历链表累加 `canopyFuel`（`:308-319`），写回 `WorldState.canopyFuel[cell]`。
- **状态机**：`PlantState = {Alive:0, Burnt:1, Removed:2, Fallen:3}`（`:5-10`）；`burn` 记 `#burntDay` 并入 `#burntQueue`（`{day,index}` 数组，按天有序，`takeBurntBefore` 用过界扫描 + 定期压缩 `BURNT_QUEUE_COMPACTION=1024`，`:260-280, 500-508`）；`fell` 记倒伏朝向与天数，`detach/attach` 用于“手持植物”。
- **变更导出**：所有写操作把索引加入 `#changed: Set<number>`；`takeChanges()`（`:386-407`）若有变化则构造 `VegetationPatch`：`indices: Int32Array` + 每个通道按索引紧缩的 `Float32Array`/`Uint8Array`（`count = indices.length`），通过 Comlink 转移给主线程；`WorldMirror` 的 `MirroredVegetation.apply(patch)` 按索引写回镜像数组并按 `GROWTH_FACTOR` 扩容（`game/world-mirror.ts:44-112`）。这是“增量同步”在实体层的体现。
- **快照**：`snapshot()`（`:423-441`）保存所有通道的**完整数组**（`Float32Array.slice()` 等）+ `cell/nextInCell/freeSlots/nextInCell` 结构 + `aliveCount/burntQueue`；因为植物不是从生成确定性重建的（可能被玩家改变物种/位置），所以不走稀疏差分。`restore` 重新 `#relinkCells()` 与 `#rebuildBerryBushes()`（`:443-480`）。

### 6.3 活跃集合 `CellSet`（`world/cell-set.ts:1-87`）

`CellSet` 是一个 O(1) 增删、无重复、可原地压缩的整数集合：`#cells: Int32Array(cellCount)` 紧密存储成员、`#isMember: Uint8Array(cellCount)` 去重标记、`#size` 计数。`retain(keeps)` 双指针原地保留（先遍历旧区间，再把遍历中新增的成员搬到末尾）；`sort()` 在小集合（<10% 容量）时直接对数组排序（`LARGEST_SORTED_SHARE=0.1`），大集合时线性扫描 `#isMember` 重建；`values()` 返回 `subarray(0,size)` 避免复制。它被 `FireSystem.#burning/#heated`、`WorldState.recovering` 等使用；`fire.update` 以 `retain` 完成“边更新边剔除熄灭格”并返回空数组时快速退出（无活跃格时 O(1)）。

### 6.4 变更追踪与帧打包（`world/change-tracking.ts`、`simulation/frame-packing.ts`）

- `RowChangeTracker` 只有 `Uint8Array(rowCount)` 一位/行；`takeRuns()` 把连续置位行合并为 `{firstRow, rowCount}` 并清零（`change-tracking.ts:81-105`）。供地表/地面/地面编辑使用（一行 640 格，按整行传输虽粗但实现简单）。
- `RegionChangeTracker` 把多次 `markRegion` 合并为一个最小包围盒 `{firstColumn, firstRow, lastColumn, lastRow}`（`:108-133`）；供高度/水位补丁使用，但 `[推断]` 若玩家在岛对角两次小编辑，包围盒会退化为接近全图，此时 `packRegion` 会传输整个包围盒（无稀疏跳过）。
- 帧格式（`frame-packing.ts:44-160`）：每格地表 4 字节（`SURFACE_CHANNELS=4`：Snow/Wetness/Scorch/Fire 按 0–255 量化，`world/terrain-data.ts:1-8`）；每格地面 4 字节（Ground/Crop/Trodden/CropKind）；`packChangedSurfaceRows` 把本帧行与上次发送的缓冲区逐字节比较，只输出真正变化的子行段（`:58-86`）。人物与动物以 `Float32Array` 打包（`world/agent-buffers.ts` 定义 `PERSON_STRIDE/ANIMAL_STRIDE` 与字段位置，`frame-packing.ts:55-58`）。因此“常态帧”通常只有几百字节到几 KB 的数值变化。

**内存量级估算 `[推断]`**：640² = 409,600 格；一个 `Float32Array` 约 1.56 MiB、`Uint8Array` 约 0.39 MiB。按 `TerrainData` 约 8 个 Float 层（12.5 MiB）+ 4 个字节层（1.56 MiB）、`SurfaceFields` 8 个 Float（12.5 MiB）、`canopyFuel/initialCanopyFuel/disturbedDay`（4.7 MiB）、`occupancy`（1.56 MiB）、`CellSet` 两个（≈3.1 MiB 每个，Fire 有 2 个）、`recovering`、`NavigationGrid` 的 `cellCost(Float32)/cellScore(Float64)/多组记录 Array`（约 1.56+3.1+若干 MiB）以及 `LandAreas` 数组，worker 常驻内存在 **数十 MB 量级**；768² 大岛约为其 1.44 倍。植被 512k 槽 ×（7 Float + 2 Byte）≈ 15 MiB；加上 `#firstInCell/#nextInCell/cell` 约 5 MiB。这也解释了为什么“大数组保留在 typed array、实体用对象”是项目的核心取舍。

### 6.5 数据目录与类型约束（`src/content/`）

- `BUILDING_KINDS` 15 种（`content/buildings.ts:4-20`），`BUILDINGS: Record<BuildingKind, BuildingDefinition>` 字段：`burnTime, capacity, cost, footprint, health, name, role, steepestSlope, storage, technology, work`（`:30-42`）；`role ∈ {craft, dwelling, enclosure, fire, mine, shrine, store}`。用 `Record<Kind, …>` 保证新增枚举成员时 TypeScript 报错（`docs/plan.md:22-23`）。
- `TECHNOLOGIES` 19 项（`content/technologies.ts:40-174`）、19 种资源（`content/resources.ts:1-24`，含 `spoilagePerDay` 与 `isKeptInGranary`）、8 个配方（`content/recipes.ts:19-92`）、6 种作物、4 种矿藏（`content/deposits.ts:23-60`）、5 种动物、13 个生物群系、18 种地面（含 `fuel/flammability/fertility/regrowth/walkSpeed/grass/holdsTrees` 及四季颜色，`content/grounds.ts:32-130`）、9 种天气、6 个时代、29 个神力、世界规则 5 组 16 个可调乘数（`content/world-rules.ts:4-59`）。
- 世界规则用 zod 定义并带 `multiplier(label, description, max, min)` 元数据，UI 设置面板按 `worldRulesSchema.keyof().options` 自动分组生成（`features/world/world-store.ts:24-26`、`features/settings/world-rules-section.tsx`）；`readWorldRules` 校验失败回退默认值（`content/world-rules.ts:69-79`）。这是“数据驱动参数”的轻量做法，不是完整的编辑器/Mod 系统。
