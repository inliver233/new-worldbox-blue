# KeeperRL AI/生态/小队 深挖摘要

对象：个体 AI、任务、小队与敌对生态、时间调度、Z 层/建造/生产/装备/属性 Buff。架构为“效用行为栈+任务黑板+任务树+触发器式村庄侵略+同步事件总线+三层时钟”，数据驱动强（生物 268/敌人 128/Buff 76/法术 117），但生态很薄：野怪固定上限刷新、移民按需求×吸引力、外部波次为预生成时间表、部落关系静态+单向恶化，无食物链/繁殖/迁徙。细节与 30+ 条坏味道见 `DEEP_DIVE_ai_ecology_squads.md` 与 `_part2.md`。

## 10 条核心发现

1. 术语纠偏：无 `EventTrigger`/`Invasion`/`Retreat`/`collectCreatures` 类；对应为 `GameEvent`+`EventListener`、`AttackTrigger` 13 种、`launchAttack`+`FLEE`+`RETREAT`、`TimeQueue::getAllCreatures`。
2. `MonsterAI::makeMove`：行为分 0..1×权重取最大，权重单调不增，高分支配剪枝；`CHECK(winner>0)` 靠兜底行为（monster_ai.cpp:1224-1266）。
3. `Fighter`：攻击力 5 倍差则不追；追击后 20 tick 冻结、`lastSeen` 20 tick 超时；阵型 3 值（monster_ai.cpp:384-694）。
4. `ByCollective` 九步瀑布；34 种 `MinionActivity` 由 `MinionActivityMap::isAvailable` 门控。
5. `TaskMap` 黑板：活动桶+位置索引，可抢更近且可转移任务（dist≤6），释放后 50 tick 冷却；`serialize` 有副作用。
6. 村庄：13 种 `AttackTrigger` 各有概率上界（1/10000~1/20）取最大，受侵略上限闸门与 `Random.chance(0.1)` 节流。
7. 小队：队长=成员[0]，`STAND_GROUND/FLEE` 互斥；`DuelTask` 500 tick 超时、`CampAndSpawnTask` 30-60 tick 后 3-7 波；联盟攻击 1/1000 且全体 MAIN 就绪。
8. 地图 100×65；影响圈=玩家圈+邻接已击败站点（多源 Dijkstra+固定种子 2134 噪声，边权 3×noise）；侵略上限差 10；退休村庄行为硬编码。
9. 调度：整 tick 批处理+`TimeQueue` 分桶（玩家优先、额外行动+0.5）；`Model::tick` 五阶段；`Collective::tick` 以 `Random.roll(5/40)` 分帧。
10. 缺陷：`VillageControl` 队伍循环提前 `return`、`Immigration` 的 `available[idCnt]` 越界风险、触发器计数不重置、`RoomTrigger` 未 clamp、`modifyDamageAttr` 在伤害后调用、`Tribe` 无 `addFriend`/standing 不衰减。可迁移：行为栈+剪枝、任务黑板、小队任务树、触发器+闸门+编队、影响圈+上限、`shouldAIApply` 意图协议、LastingEffect(61)+Buff 双轨。
