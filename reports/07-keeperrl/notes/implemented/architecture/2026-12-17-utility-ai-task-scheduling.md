# Agent Note: 权重排序的效用行为栈与惰性任务调度

Status: implemented

## Problem

KeeperRL 中同一套生物代码要服务三类完全不同的决策：野外怪物与野兽的反应式战斗（看见敌人、着火逃跑、贪财、随机游走）；玩家仆从的长周期工作（建造、挖掘、搬运、训练、进食、实验、守卫）；敌对村庄的战役级行为（按触发器集结队伍、跨模型突袭、绑架、伏击、营地召唤）。如果为每类写状态机或全局规划器，模板化行为与任务的状态爆炸、以及存档兼容都会成为负担。

## Decision

决策拆成“行为栈（每回合重新评分，无状态或轻状态）”与“任务（跨多回合、惰性求 Move）”两层。

**1) MonsterAI 行为栈**：`MonsterAI::makeMove()` 依次调用每个 `Behaviour::getMove()`，把返回值 clamp 到 `[0,1]` 后乘 `weights[i]`；`weights` 必须降序，若当前最高分 `moves.back().getValue() > weights[i+1]`，则直接跳过余下行为（单调剪枝）；同时每个行为还能通过 `itemValue(item)` 为地面物品拾取贡献评分（`monster_ai.cpp:1224-1262`）。行为种类包括 `AvoidFire`、`EffectsAI`、`Fighter`、`GoldLust`、`MoveRandomly`、`Rest`、`Wildlife`、`GuardArea`、`ByCollective`、`SingleTask`、`WarlordBehaviour`、`Summoned`、`BirdFlyAway` 等（`monster_ai.cpp:145-1166`）。角色模板由 `MonsterAIFactory` 组装并赋权重：`monster()` = AvoidFire 10 / EffectsAI 5 / Fighter 3 / GoldLust 1 / MoveRandomly 1（`monster_ai.cpp:1275-1289`）；`collective()` 把第 4 位换成 `ByCollective(c, col, Fighter)` 权重 2；`singleTask()` 把 `SingleTask` 权重 2、`FighterStandGround` 5；`wildlifeNonPredator()` = Wildlife 6 / FighterStandGround 5 / MoveRandomly 1（`monster_ai.cpp:1290-1348`）。

**2) 仆从任务调度**：`ByCollective::priorityTask()` 先看 `TaskMap` 中是否有该生物的 priority task；否则遍历 `ENUM_ALL(MinionActivity)`，用 `MinionActivityMap::isAvailable()` 过滤，再用 `TaskMap::getClosestTask()` 选择：先优先 priority 任务，再比 `dist8` 距离；对他人拥有的可转移任务，若距离新生物更近且 `dist ≤ 6` 允许抢夺；还要求 `canPerform(creature, movementType)`、目标 `canNavigateToOrNeighbor`、且未处于 `delayedTasks` 冷却（`monster_ai.cpp:817-835`、`task_map.cpp` 的 `TaskMap::getClosestTask`）。`Task` 是返回 `MoveInfo` 的虚基类，组合子包括 `chain`、`withTeam`、`allianceAttack`、`duelTask`、`alwaysDone`、`doneWhen`，原子任务覆盖 `construction`、`destruction`、`applySquare`、`pickUpItem`、`explore`、`stealFrom`、`campAndSpawn`、`killFighters`、`abuseMinion`、`sleepIn`/`goToAndWait` 等（`task.h:44-132`、`task.cpp:166-2028`）。`TaskMap` 用 8 个索引同步维护：`taskByCreature`、`creatureByTask`、`positionMap`、`reversePositions`、`tasks`、`taskById`、`completionCost`、`delayedTasks`、`priorityTasks`、`taskByActivity`（`task_map.h:60-69`）。

**3) Collective 的周期性维护**：`Collective::tick()` 每 tick 更新边界、叛乱概率、守卫任务、晋升、`control->tick()`、`zones->tick()`、`taskMap->tick()`；每 5 tick 计算敌人位置并 `delayDangerousTasks()`（半径 10 的 BFS，把危险区内的任务推迟 `localTime + 20_visible`），每 5 tick 从领地/区域抓取地面物品；每 40 tick 做一次 `minionEquipment->updateOwners/updateItems` 并丢弃不可用装备（`collective.cpp:616-660`、`collective.cpp:1345-1372`）。`TaskMap::tick()` 移除 `isDone()` 任务，并把 `canPerformByAnyone()` 变假的任务移入 `cantPerformByAnyone`，变真时再放回（`task_map.cpp` `TaskMap::tick`）。

**4) 敌对村庄的触发器驱动攻击**：`VillageBehaviour::getTriggerValue()` 对 `AttackTrigger` 变体逐一给概率上界：Power 1/10000、SelfVictims 1/500、EnemyPopulation 1/500、Resource 1/1000、StolenItems 1/300、MiningInProximity 1/20、FinishOff 1/1000、Proximity 1/5000、Timer 1/3000、NumConquered 1/3000、AggravatingMinions 1/5000、RoomTrigger 则 `probPerSquare × 已建数量`（`village_behaviour.cpp:150-235`）；总概率取各触发器最大值。`VillageControl::update()` 以 `updateFreq = 0.1` 抽帧，把概率放大 `1/updateFreq` 后 `Random.chance` 判定，选中后 `getAttackers()` 按 `minTeamSize`/`minPopulation` 从空闲战士中随机组队，`launchAttack()` 跨模型 `transferCreature`、建 `TeamId`、给每人 `priorityTask`（`village_control.cpp:413-462`、`village_control.cpp:185-217`、`village_control.cpp:380-397`）。`Game::considerAllianceAttack()` 每 tick 以 1/1000 机会检查所有 MAIN 反派是否已触发且可攻击，若除至多一个外全部触发则协同总攻（`game.cpp:901-923`）。

## Alternatives considered

- **行为树 / GOAP / 完整规划器** — 行为树能显式表达优先级，但需要在数据中为每个生物编写树，且大量行为是“这一回合谁分高谁执行”；GOAP 对建造/搬运这类长任务的规划成本高，且结果不易序列化成可回放的确定性状态。分层的“效用行为栈 + 惰性任务”让普通怪物只需权重向量，而复杂任务交给 `PTask`，状态可 cereal 化。
- **让 AI 主动 push 任务到生物（黑板/消息）** — 项目反过来让生物在 `ByCollective` 里**拉取** `TaskMap` 中 `getClosestTask` 的结果，并按距离与优先级竞争；这样新增活动只需注册 `MinionActivity` 与生成规则，不需要维护订阅关系。

## Consequences

- **收益**：权重降序剪枝使大多数回合只调用 1–2 个行为；`MinionActivity` 枚举 + `MinionActivityMap` 数据驱动让新家具默认成为新活动；`TaskMap` 的 priority 任务可被 `Collective::setPriorityTask` 直接抢占。
- **代价与已知上限**：`TaskMap` 索引多，任何漏同步都会触发 `CHECK(taskByCreature.getSize() == creatureByTask.getSize())`（`task_map.cpp` `freeTask`）；`getClosestTask` 对每个活动线性扫描任务表并逐个 `canNavigateToOrNeighbor`（每次可能做 BFS/最短路），在仆从与任务很多时是 CPU 热点。`task.cpp:807`、`task.cpp:930` 还留有“Temporarily disabled”的注释（`AttackCreatures` 不检查目标可见性），说明任务层仍有未收尾的行为缺口。`VillageControl::update` 中 `for (auto team : ...) { ... return; }` 在第一个队伍处就 `return`（`village_control.cpp:433-440`），使守卫队伍清理只处理一队——属于长期未被注意的逻辑疏漏。
