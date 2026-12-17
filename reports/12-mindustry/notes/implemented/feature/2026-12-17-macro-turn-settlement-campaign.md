# Agent Note: 星球战役的“回合结算宏观层”与实时扇区的分层耦合

Status: implemented

## Problem

Mindustry 的战役由一颗星球上的几十个扇区组成，玩家一次只能实时游玩其中一个扇区，但其他已占领/未占领的扇区必须继续“活着”：有基地的扇区持续产出资源、可以向其他扇区出口并被进口、敌人基地会随时间发动入侵、已经占领的扇区要计时并可能被反攻。如果对所有扇区都运行完整实时模拟（方块更新、单位 AI、物流），CPU 与内存不可接受；如果完全不模拟，玩家又失去“经营整颗星球”的宏观体验。更棘手的是：玩家正在游玩的扇区是实时模拟的，它的资源与状态如何与宏观库存对话，避免两套账本不一致。

## Decision

项目把战役分成**宏观回合结算层（`Universe` + `SectorInfo`）**与**微观实时层（普通 `Logic` 模拟）**，并用 `Sector` 作为两者之间的桥：

- **回合驱动**：`Universe.update()` 在非联机时累加 `secondCounter/turnCounter`，`turnCounter >= turnDuration` 时调用 `runTurn()`；`turnDuration = 2 * Time.toMinutes`（7200 tick = 2 分钟，`core/src/mindustry/Vars.java:127`）；每过 10 秒（`seconds % 10 == 1`）自动 `save()`（`core/src/mindustry/game/Universe.java:63-97, 80-84`）。
- **`runTurn()` 结算内容**（`Universe.java:151-267`）：
  - 只处理当前星球及 `updateGroup` 内星球（`158-163`）；
  - 旧发射台模式（`campaignRules.legacyLaunchPads`）下，两遍统计：先清 `lastImported`，再按各扇区 `export.mean * newSecondsPassed`（`newSecondsPassed = (int)(turnDuration / 60)`）把物品加给 `destination` 扇区（`165-190`）；
  - 对有基地的扇区：被攻击则 `minutesCaptured = 0`，否则累加 `turnDuration / 60 / 60`（分钟）；未被攻击且不在游玩中时，按 `production.mean * newSecondsPassed` 给 `info.items` 加库存并截断到 `storageCapacity`，`items.checkNegative()`，`saveInfo()`（`200-229`）；
  - 随机入侵：`invasionGracePeriod = 20` 分钟后，`count = sector.near().count(s -> s.hasEnemyBase() && !s.hasBase() && (s.preset == null || !s.preset.requireUnlock))`，`Mathf.chance(baseInvasionChance * (0.8f + (count - 1) * 0.3f))`（`baseInvasionChance = 1f/100f`，`Vars.java:129`）时，`waveMax = max(当前波, winWave) + Mathf.random(2, 4) * 5`；若该扇区正在游玩则直接改 `state.rules.winWave/waves/attackMode` 并 `planet.campaignRules.apply`、联机时 `Call.setRules`；否则写 `sector.info.winWave/waves/attack` 并 `saveInfo()`；最后 `Events.fire(new SectorInvasionEvent(sector))`（`232-257`）；
  - 发 `TurnEvent` 并 `save()`（`264-266`）。
- **扇区状态持久化与实时层对话**：`Sector.saveInfo()` 用 `Core.settings.putJson(planet.name + "-s-" + id + "-info", info)` 按扇区独立存 JSON（`core/src/mindustry/type/Sector.java:101-103`）；`Sector.addItems(items)` 在“正在游玩”时直接写入默认队核心的 `ItemModule`（受 `storageCapacity` 限制），否则写 `info.items` 并 `saveInfo()`（`Sector.java:188-236`）；`hasBase()/isAttacked()/isBeingPlayed()/isCaptured()` 统一以 `save != null`、`info.waves/attack/hasCore`、`state.rules.sector` 判定（`Sector.java:129-172`）。玩家进入某扇区时用同一套 `Logic`/`Rules` 加载其 `.msav` 存档（扇区本身有独立 `save: SaveSlot`）。
- **光照与时间**：`Universe.update()` 用球面法线与太阳方向点积算扇区光照 `getLight()`，映射为 `rules.ambientLight.a` 并开关 `rules.lighting`（`Universe.java:87-96`；`Sector.java:178-184`）；联机时宏观秒数由服务端 `stateSnapshot` 下发 `universe.updateNetSeconds()`（`Universe.java:269-271`，`NetClient.java:635`）。

## Alternatives considered

- **所有扇区都实时模拟（每个扇区跑简化版工厂）** — 最强理由：结果最真实、玩家无需理解“回合”抽象。被否原因：每个扇区都是完整 `Tiles` 网格 + 上千方块，几十个扇区同时在内存/CPU 中不可行；作者选择“离开即存档，回来再加载”。
- **纯静态数值（只在玩家进入时按离线时长一次性结算）** — 最强理由：实现更简单，不占运行资源。被否原因：无法在玩家游玩当前扇区时触发“其他扇区被入侵”的事件（`SectorInvasionEvent`）与实时提醒；`runTurn` 的定期事件让宏观层在玩家眼前“活着”。
- **把宏观库存放进独立数据库/全局对象，不区分“正在游玩”** — 最强理由：数据结构单一。被否原因：正在游玩的扇区物品在核心 `ItemModule` 中，实时进出；`Sector.items()/addItems()` 显式分流避免了双账本（`Sector.java:188-236`）。

## Consequences

- **收益**：宏观演化成本极低（每 2 分钟遍历几十个扇区做常数运算），资源产出/出口/入侵有了时间维度；扇区状态拆成独立小 JSON，可单独存删（`clearInfo()`，`Sector.java:119-122`）；`SectorInfo` 的 `production/export` 用滑动平均统计，反映玩家工厂的真实产出速率 `[归纳]`。
- **代价与已知上限**：宏观模型线性粗糙（`production.mean * newSeconds` 线性累加、入侵只看邻近敌基数），不模拟物流/劳动力/战斗；`isBeingPlayed()` 在 `net.client()` 下恒为 false（`Sector.java:147-150`），宏观推进只在主机/服务端；`runTurn` 直接写多个 `Core.settings` 项，扇区多时设置文件膨胀 `[推断]`；`save()` 在每回合并每 10 秒都写，频繁 IO。
- **重访信号**：若自研 WorldBox-like 需要“国家/文明级”历史演化，这个骨架可扩展为“区域 = 扇区、production/export = 资源与贸易、invasion = 战争/叛乱、minutesCaptured = 统治时长”；但若要加入人口迁移、文化扩散、技术传播等更复杂宏观变量，应把 `runTurn` 从单一线性累加升级为按区域图（邻接关系）做扩散/竞争模拟，并把状态存储改为按世界分片的独立文件而非全局 `Core.settings`。
