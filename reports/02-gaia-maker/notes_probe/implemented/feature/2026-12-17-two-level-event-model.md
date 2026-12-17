# Agent Note: 两级事件模型（格槽位 TileEvent + 全局 PlanetEvent 表）

Status: implemented

## Problem

行星模拟里既有“落在某一格上的瞬时/持续效果”（火、黑尘、核爆、火山、太阳射线、部队、载具），也有“跨多个城市、持续数百到上万周期的过程”（瘟疫、颓废、内战/跨物种战/核战、出埃及）。若为每个事件建 ECS 实体或独立对象表，需要 ID 分配、空间索引、清理队列与存档序列化；若全部塞进全局事件表，则每格事件查询退化为线性扫描。项目需要一种零分配、可序列化、查询 O(1) 的折中。

## Decision

采用两级结构：

1. **格子级 `TileEvent`**：12 个变体（`Fire`、`BlackDust{remaining_cycles}`、`AerosolInjection`、`Plague{i,cured,target_pop}`、`Vehicle{..}`、`Decadence{cured}`、`War{i,offence_str,offence}`、`NuclearExplosion`、`Troop{id,age,dest,str}`、`Exodus`、`VolcanicEruption{remaining_cycles,power}`、`SolarRay`，`src/planet/defs.rs:168-221`），全部 `Copy`，存于 `TileEvents(SmallVec<[TileEvent; 4]>)`（`src/planet/tile_event.rs:4-39`），`insert` 按自动生成的 `TileEventKind` 去重覆盖；绝大多数格零堆分配，序列化用 `smallvec` 的 serde feature。
2. **全球级 `PlanetEvent`**：4 个变体（`Plague`/`Decadence`/`War{kind: CivilWar|InterCity|InterSpecies|NuclearWar}`/`Exodus`，`src/planet/defs.rs:519-570`），存于 `Events(Vec<EventInProgress{event, progress, duration}>)`（`src/planet/event.rs:5-70`）。每周期 `event::advance` 收集进行中事件的 kind 去重排序后**每类只分派一次**（`plague::sim_plague`、`decadence::sim_decadence`、`war::sim_war`、`exodus::sim_exodus`），再统一 `progress += 1` 与 `retain` 过滤（`src/planet/event.rs:72-145`）。
3. **弱关联**：`WarEvent.i` 与 `TileEvent::War.i`、`PlagueEvent.i` 与 `TileEvent::Plague.i`、`DecadenceEvent.id` 与格上定居点 id 通过共享编号/ID 关联；战争编号用 `empty_war_id` 线性找最小空闲值（`src/planet/war.rs:534-546`）。格事件在“格上已非定居点”时统一清掉 `is_settlement_event()` 四类（`src/planet/tile_event.rs:52-54`）。

## Alternatives considered

- **每事件一个 ECS 实体 + 组件**：最符合 Bevy 习惯，可自由挂组件、做系统查询；被否原因是事件本体是模拟数据、需要整体序列化进 `Planet` 存档，逐实体存档要额外写反射/序列化层，且与“模拟不依赖 Bevy”的边界冲突。
- **单一全局事件表 + 每事件带 `Coords`**：只需一张表，清理简单；被否原因是“某格是否有火/黑尘/黑尘反照率覆盖/事件动画优先级”这类每格每周期查询会退化为 O(事件数)，且 128×64 格上每格自带 4 槽内联几乎零成本。
- **事件用 `HashMap<TileEventKind, TileEvent>` 每格一张**：按 kind 查找 O(1) 且天然去重；被否原因是每格一个 HashMap 的堆分配与迭代器开销远大于 `SmallVec<[_;4]>`，而事件种类在单格上几乎不超过 4 个。

## Consequences

- **收益**：`Tile` 无堆分配、`Copy` 语义让事件读写不必 clone 整个 `Tile`；`SmallVec` 内联 4 槽覆盖了 99% 的格子；事件种类与参数集中在 `EventParams`（`src/planet/defs.rs:884-1000`），新增事件只需改枚举 + `tile_event::advance` 分支 + 绘制优先级/动画映射。
- **代价与已知上限**：① 事件分支全部挤在 `tile_event::advance` 一个 140 行函数里，共享 `&mut Planet`，新增事件需同步修改枚举、`advance`、`tile_event_order_key`（`src/draw.rs:562-589`）、`tile_event_texture` 四处；② 弱关联靠“清理路径记得删”，定居点被毁/文明灭亡时靠 `is_settlement_event` 兜底，否则产生孤儿 `War`/`Plague` 标记；③ `completed_events`（`src/planet/event.rs:73,120`）收集后未使用，是死代码；④ 全球事件按 kind 每周期只分派一次，隐含“同一 kind 只能有一个进行中事件”的约束（`cause_plague` 复用已有事件 `i` 正是为此）。**重访信号**：事件种类超过 20 个或需要 Mod 自定义事件时，应把 `match` 分支改为处理器表或独立系统，并把 `TileEventKind` 映射外置到 RON。
