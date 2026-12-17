# Agent Note: 时间队列与模型内双层 tick 调度

Status: implemented

## Problem

KeeperRL 同时存在两种玩法节奏：玩家操控单个冒险者时是回合制，经营地牢时是实时（可暂停、可变速）。生物还有速度差异（`SpeedModifier::SLOW/NORMAL/FAST`）、额外行动、延迟出生，以及多个 `Model`（主地牢与其余大地图站点）同时在 `Game` 中推进。如果没有统一的逻辑时钟，序列化存档、离线模拟非当前模型、以及“玩家一死就停止其他站点推进”这类规则都会失控。

## Decision

时间推进分三层，全部以整数 `TimeInterval`（`_visible` 字面量）为单位，保存在模型内可被 cereal 序列化的容器中。

- **`TimeQueue`（creature 级）**：`map<ExtendedTime, Queue> queue` 按 `LocalTime` 分桶，`ExtendedTime` = `{LocalTime time, bool extraTurn}`（`repos/07-keeperrl/time_queue.h:65-72`）。每个 `Queue` 内部分 `deque<Creature*> players` 与 `deque<Creature*> nonPlayers`，并用 `EntityMap<Creature,int> orderMap` 记录同时间桶的稳定次序（`time_queue.h:46-55`）。`getNextCreature(maxTime)` 只弹出时间 ≤ `maxTime` 的最早桶；若当前桶不是 `extraTurn` 且同时间存在玩家桶，则先返回玩家（`time_queue.cpp:195-216`）。`makeExtraMove()` 首先把生物放入 `extraTurn=true`（`getDouble()` 加 0.5），第二次才推进 `1_visible`（`time_queue.cpp:117-128`、`time_queue.cpp:230-237`）；`postponeMove()` 把生物在该时间桶内移到队尾，`moveNow()` 移到队首（`time_queue.cpp:137-152`）。
- **`Model::update(double totalTime)`（模型级）**：从 `TimeQueue` 取下一个 ≤ `totalTime` 的生物；在它行动前先用 `while (totalTime > lastTick.getDouble()) { lastTick += 1_visible; tick(lastTick); }` 补齐所有错过的整 tick；然后才调用 `creature->makeMove()`，并用 `CHECK` 校验移动前后生物仍在正确 `Level` 且方格的 `Creature*` 自洽（`model.cpp:116-141`）。`Model::tick()` 的固定顺序是：全部 `Creature::tick()` → 全部 `Level::tick()` → 全部 `Collective::tick()` → 清空并重建 `Level::territory` 表 → `ExternalEnemies::update()` → 清空 `stairNavigation` 缓存（`model.cpp:143-163`）。
- **`Game::update(double timeDiff, milliseconds endTime)`（游戏级）**：判断是否回合制用 `isTurnBased() == !getPlayerCreatures().empty()`（`game.cpp:210-212`）；`while (!lastTick || currentTime >= *lastTick + 1)` 驱动 `Game::tick(GlobalTime)`，后者处理 `turnEvents` 埋点、`updateSunlightMovement()`、遍历所有活跃 `Collective::update()` 并 `considerAllianceAttack()`（`game.cpp:388-409`、`game.cpp:462-485`）。`updateModel()` 在一个 20ms 预算内循环调用 `Model::update` 直到模型“没活可干”（`game.cpp:427-441`）。
- **主循环换算**：`MainLoop::playGame` 以 `Intervalometer meter(milliseconds{3})` 把真实帧时间换算成逻辑步长：`gameTimeStep = view->getGameSpeed() / stepTimeMilli.count()`，`step = min(1.0, count * gameTimeStep)`；`getGameSpeed()` 四档为 0.015 / 0.025 / 0.04 / 0.06（`main_loop.cpp:291-320`、`window_view.cpp:1168-1175`）。暂停时 `view->isClockStopped()` 仍允许局部时间推进到小数部分 0.99（`pauseAnimationRemainder`，`game_time.h:96`），以便把生物动画冻结在当前位置（`main_loop.cpp:309-319`）。
- **玩家死亡/换模型**：`Game::updateModel` 在玩家死后立刻返回 `true`（停止该模型），`wasTransfered` 置位时返回 `false`（`game.cpp:427-441`）；`Game::increaseTime` 同步全部模型中所有生物的 `globalTime`（`game.cpp:378-386`）。

## Alternatives considered

- **全局固定步长、所有生物每 tick 各行动一次** — 最直观，且可在 `GlobalTime` 上直接做确定性回放；但它无法自然表达“速度 2 倍 = 隔 tick 多动一次 + 半 tick 抢先”（`extraTurn`）以及 `SLOW` 的 `t *= 2`（`creature.cpp` 的 `spendTime`），也会让寻路与 AI 评分在每个 tick 全量重算。因此采用“按生物下次行动时间分桶”的事件队列。
- **浮点局部时钟 + 统一 priority_queue** — 浮点比较在序列化后可能不稳定，且 `Game` 需要把 `localTime` 存成 `map<LevelId, double>` 与 `TimeQueue` 的 `LocalTime` 对齐；项目选择整数 `LocalTime/GlobalTime` 标签类型（`game_time.h:41-80`）并只在小数位 0.5 上使用 `extraTurn` 半回合。

## Consequences

- **收益**：实时与回合制共用一套调度；`Model` 可独立推进与序列化；`pauseAnimationRemainder` 让暂停不破坏动画状态；`makeExtraMove` 不需要浮点速度字段。
- **代价与已知上限**：`TimeQueue::contains()` 对 `creatures` 线性扫描（`time_queue.cpp:165-170`），`removeCreature()` 也线性查找并 `removeIndexPreserveOrder`（`time_queue.cpp:174-185`）；`map<ExtendedTime, Queue>` 每次 `increaseTime()` 都做 `erase` + `push` 两次容器操作。生物数量很大时这里是热点，`Fighter` 等 AI 每次行动又可能重算可见集合。另一个可见退化是 `game.cpp:361` 的注释表明初始化时曾调用 `c->tick()`，后因“玩家死亡时 tick 崩溃”被注释掉，仅保留用 `getSectors()` 预热缓存——说明 tick 路径对死亡/空位置状态的健壮性仍然脆弱。
