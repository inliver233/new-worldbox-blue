# Agent Note: 单一 Tile 网格 + TilePreChange/TileChange 双事件驱动全部派生索引

Status: implemented

## Problem

世界中有多套派生数据必须始终与瓦片状态一致：地块/建筑的渲染缓存（`FloorRenderer` 的 `ChunkMesh`、`BlockRenderer` 的 `SpriteCache`）、两套寻路系统的瓦片位图与簇（`Pathfinder.tiles`、`ControlPathfinder`）、AI 用的方块标志索引/损毁列表/矿石象限表（`BlockIndexer`）、建筑之间的邻接贴靠列表（`BuildingComp.proximity`）、以及建造/拆除统计与幽灵重建计划（`Logic` 的 `BlockDestroyEvent/BlockBuildEndEvent` 订阅）。如果每个系统各自在修改方块时手工同步，任何一条路径（玩家建造、爆炸炸毁、逻辑块放置、地图生成、读档、地图编辑器）漏掉一次更新，就会出现“隐形墙”“渲染残影”或“AI 看不见新炮塔”的偏差。反过来，双事件相比“单事件 + 每个订阅者自己比较旧值”能明确区分“撤销旧状态”和“建立新状态”的时机。

## Decision

项目让所有瓦片修改都经过 `Tile` 的统一入口，并在修改前后各发一次事件；各派生系统只订阅事件做增量维护：

- **数据模型**：世界是 `Tiles` 的扁平 `Tile` 数组，索引 `x + y*width`（`core/src/mindustry/world/Tile.java:77-79`）。`Tile` 只持 `data, floorData, overlayData, extraData, build, x, y, block, floor, overlay, changing`（`Tile.java:34-45`）；多方块只在中心格持有真实 `Building`，其余格写同一引用作为代理（`Tile.java:259-293`）。
- **修改入口**：`Tile.setBlock(type, team, rotation, entityprov)`（`Tile.java:240-299`）的顺序是：`changing = true` → 静态块 `recache()/recacheWall()` → `preChanged()` → 赋值并 `changeBuild()` → 多方块两遍（先 `air` 清覆盖格、再写代理）→ `changed()` → `changing = false` → `block.blockChanged(this)`。`setFloor` 同理在改值后 `recache()`、通知建筑 `onProximityUpdate()`、调 `pathfinder.updateTile(this)` 并在非生成期发 `TileFloorChangeEvent`（`Tile.java:309-334`）。
- **双事件**：`preChanged()`（`Tile.java:609-643`）先 `firePreChanged()`（发 `TilePreChangeEvent`，仅当 `!world.isGenerating()`，`701-705`），再对旧建筑 `onRemoved()` + `removeFromProximity()`，多方块其他格手动 `firePreChanged()/fireChanged()`；`changed()`（`672-693`）对自身或邻接建筑 `updateProximity()` 后 `fireChanged()` 发 `TileChangeEvent`（`695-699`），静态块再 `recache()`。
- **订阅者**：
  - `BlockIndexer` 监听 `TilePreChangeEvent` 移除旧标志、`TileChangeEvent` 加入新标志（`flagMap[team][BlockFlag]`、`damagedTiles`、`ores[itemId][qx][qy]` 等），`TileFloorChangeEvent` 维护矿石/地表索引（`core/src/mindustry/ai/BlockIndexer.java:44-80`）；
  - `Pathfinder` 在 `TilePreChangeEvent` 里清除邻格的 `bitMaskNearSolid`，`TileChangeEvent` 调 `updateTile` 重打包该格及受影响的 `LinkedTiles` 并在 `afterGameUpdate` 以 100ms 节流标脏流场（`core/src/mindustry/ai/Pathfinder.java:111, 150-213, 306-320`）；
  - `ControlPathfinder` 监听 `TileChangeEvent` 标脏受影响簇（`core/src/mindustry/ai/ControlPathfinder.java:229-240, 1508-1520`）；
  - `BlockRenderer` 监听 `TilePreChangeEvent/TileChangeEvent` 调 `recache/recacheBuilding` 标脏 30×30 块（`core/src/mindustry/graphics/BlockRenderer.java:94-131, 152-170`）；
  - `Logic` 监听 `BlockDestroyEvent` 把可重建方块加入 `TeamData.plans`（`core/src/mindustry/core/Logic.java:41-51`）。
- **批量抑制**：地图生成/读档阶段 `world.isGenerating()` 为真时 `fireChanged/firePreChanged` 不触发（`Tile.java:673, 696, 702`），避免逐格事件拖慢生成；`Tile.setBlock` 开头若新旧方块为静态则预先 `recache`。

## Alternatives considered

- **单事件 `TileChangeEvent` + 订阅者自己缓存旧值比较** — 最强理由：接口更简单，事件只发一次。被否原因：旧邻接关系、旧索引、旧 `nearSolid` 位等“旧状态”在事件触发时已被覆盖，订阅者必须保留影子副本才能撤销；两事件让撤销发生在改值之前，订阅者只需读当前状态即可。
- **发布-订阅总线之外，再由各系统按需轮询/扫描** — 最强理由：完全解耦，不需要关心谁改了什么。被否原因：`BlockIndexer` 的 `flagMap`、`Pathfinder` 的 `nearSolid` 若靠周期性全图扫描，每次建造/拆除都会产生 O(地图格) 开销；Mindustry 工厂建造频率极高，必须增量。
- **把所有派生数据并入 `Tile`（每格缓存邻居引用/渲染块号等）** — 最强理由：访问局部性好，无事件。被否原因：`Tile` 会显著膨胀（当前已为 8 字节对齐塞 `extraData` 而自豪，`Tile.java:40-41`），且寻路/渲染是平台相关层，不应污染核心网格；因此 `Tile` 只留 `build` 引用与少量数据字节。

## Consequences

- **收益**：任何修改方块的路径只需改 `Tile`，渲染缓存、两套寻路、AI 索引、邻接关系与统计自动一致；`BlockIndexer` 让“找最近敌方核心/己方炮塔/矿石”等查询无需全图扫描（`BlockIndexer.java:314-321, 388-...`）。
- **代价与已知上限**：一次 `setBlock` 会同步触发四个以上订阅者的工作，频繁拆建时（尤其是流场）有尖峰；`Pathfinder` 作者自注任何 tile 变化都迫使流场刷新“super slow”（`Pathfinder.java:201` TODO）；`BlockIndexer`/`ControlPathfinder` 的 `flagMap/clusters` 以 `Team.all.length = 256` 硬编码维度（`Team.java:29`、`ControlPathfinder.java:113`），扩展势力数需改动；事件顺序依赖订阅注册顺序，新增订阅者需理解 `preChanged` 时旧实体仍存活、`changed` 时新实体已初始化。
- **重访信号**：若瓦片修改频率上升一个量级（如 WorldBox-like 的大规模地形改造/物种扩散每帧改大量瓦片），应把 `TileChangeEvent` 改为“收集变更集 → 帧末批量分发”，并对寻路/渲染按块合并重算，而不是逐格同步通知。
