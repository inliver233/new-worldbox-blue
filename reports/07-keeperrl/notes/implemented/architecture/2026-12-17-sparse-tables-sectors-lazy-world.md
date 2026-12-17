# Agent Note: 最值得抄的架构决策——稀疏 Table、版本号脏表与按 MovementType 惰性分桶的地图层

Status: implemented

## Problem

KeeperRL 的地图上限是 `360×360`（`Level::getMaxBounds()`，`level.cpp:175-177`），一张地图有多层（Z 层上下延伸），每格有方格物品、四层家具、气体、光照、领地、记忆、渲染脏标记等十余种属性；同时“可通行性”不是单一布尔值——飞行、游泳、挖墙、架桥、囚犯、家畜各有不同的可通过集合（`MovementType` 由多个 `MovementTrait` 组合）。如果直接 `360×360×层数×属性数` 全量稠密分配，空地图与初期加载会浪费大量内存；而若每次通行判定都现场做 BFS，则每个仆从每回合的寻路会被重复的连通性计算拖垮。

## Decision

地图表示选择“固定上界 + 稀疏/版本化容器 + 按需派生索引”三件套。

- **稀疏方格 `SquareArray`**：`Table<PSquare> modified` 只在实际被写过的格子分配 `Square`；所有未写格子共享一个 `readOnly` 默认实例（`square_array.h:8-37`）。读路径 `getReadonly(pos)` 永不分配，写路径 `getWritable(pos)` 才 `make_unique` 并递增 `numModified`。家具同理用 `ReadWriteArray<Furniture, FurnitureParams>` 每层存 built，另有 `HashMap<Vec2, Construction>` 存施工中计划（`furniture_array.h:12-37`）。
- **版本号脏表 `DirtyTable<T>`**：`val: Table<T>` + `dirty: Table<int>` + `counter`，`clear()` 只 `++counter`，`getValue(v)` 在 `dirty[v] < counter` 时返回默认值 `dirtyVal`（`util.h:1023-1050`）。寻路用文件级 `DistanceTable`（自带 counter 的 `Table<double>`，`shortest_path.cpp:34-53`）与 `navigationCostCache: DirtyTable<double>`（`shortest_path.cpp:57`），每次寻路 `clear()` 是 O(1) 而不是 O(360²) 清零。
- **静态复用、按上界预分配**：寻路距离表、扇区 BFS 用的 `bfsTable`（`sectors.cpp:98`）、`FieldOfView` 的 `blocking` 表都基于 `Level::getMaxBounds()` 静态分配；`FieldOfView` 在加载时只重建 `visibility` 表（`field_of_view.cpp:22-26`）。
- **按 `MovementType` 惰性维护 `Sectors`**：`Level::sectors` 是 `mutable HashMap<MovementType, Sectors>`，首次请求某移动类型时才遍历全图建连通分量（`level.cpp:661-676`），并为传送门加 `extraConnections`。`Sectors` 用 `Table<SectorId>`（`short`）+ `vector<PosSet> allPos` 做并查集式增量维护：`add(pos)` 看 8 邻居扇区，无则新建、一则继承、多则 `join` 到最大扇区；`remove(pos)` 用多源 BFS + `DisjointSets` 判断是否分裂，分裂时把不连通部分 `join` 到新扇区（`sectors.cpp:38-135`、`sectors.cpp:198-209`）。格子变动时 `Position::updateConnectivity()` 遍历**所有**已存在的 sector 做 `add/remove`，并比较 `WALK` 连通性变化来广播 `MovementChanged` 事件（`position.cpp:1062-1077`）。寻路入口 `entryFun` 用 `sectors.contains(v)` 做 O(1) 剪枝（`shortest_path.cpp:265-274`）。
- **显式脏标记驱动渲染**：`Level::renderUpdates: Table<bool>` 不序列化、初值全 `true`（`level.h:187`）；`MapGui::updateObjects()` 只重算 `needsRenderUpdate(pos)` 或超过 1 秒未刷新的屏幕格（`map_gui.cpp:1547-1556`）。`memoryUpdates` 则参与序列化（`level.h:186`），用于战争迷雾记忆的增量更新。

## Alternatives considered

- **稠密数组 + 全量重建索引** — 代码最简单、缓存局部性最好；但 `360×360` 多属性 × 多层 × 多种 `MovementType` 会把存档与初始化都放大，且“未修改格”是绝对多数。稀疏方格让空图/未探索区域几乎零成本，`numModified` 也提供了地图“已被改造面积”的度量（`Level::getNumTotalSquares()`，`level.cpp:700-702`）。
- **每次寻路现场 BFS 或使用整图流场** — 现场 BFS 把连通性成本乘到每个生物；整图流场对多目标任务（每个建造/拾取点不同）内存与失效成本高。按 `MovementType` 增量维护的 `Sectors` 把“可达性”从每回合问题变成每变动问题，且 `Sectors::same(v,w)` 可直接回答同扇区判定。
- **ECS + archetype 存储** — 能把“组件”按类型连续排列；但本作实体数量相对小（单图几百生物）、对象间引用图复杂（`Position` 持有 `Level*`、`Collective` 持有 `Creature*`、`Task` 回调 `Collective`），且需要整套对象图可 cereal 序列化。团队选择带 `OwnerPointer(shared_ptr)` 的 OOP 对象图 + `UniqueEntity::Id` 哈希索引（`EntityMap/EntitySet`），并用 `Table`/`PositionMap` 做空间层。

## Consequences

- **收益**：未改动区域零分配；寻路与连通性查询有近 O(1) 的扇区剪枝；`DirtyTable::clear()` O(1) 让“每回合清缓存”变得可负担；渲染只重算脏格。
- **代价与已知上限**：`Sectors` 的 `remove()` 最坏要扫整个连通分量，且 `Position::updateConnectivity()` 对所有 `MovementType` 逐一更新——若 mod/玩法引入大量 `MovementType` 组合，每次拆墙/架桥会变慢；`Sectors::SectorId = short`，扇区数超过 `numeric_limits<short>::max()` 会 `CHECK` 失败（`sectors.cpp:68`）。`SquareArray::getNumTotalSquares()` 实际返回 `numModified`（`square_array.h:33-35`），统计口径名不副实。静态 `DistanceTable`/`bfsTable` 使寻路与扇区维护不可重入，任何并行化改造必须先去掉这些全局表（与 rejected 笔记 [exact-realtime-pathfinding](../../rejected/architecture/2026-12-17-exact-realtime-pathfinding.md) 呼应）。
