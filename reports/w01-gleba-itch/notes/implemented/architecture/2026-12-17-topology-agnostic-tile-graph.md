# Agent Note: 世界生成算法采用拓扑无关的 tile 图抽象

Status: implemented

## Problem

为自研《WorldBox》式世界模拟器选网格时，六边形（6 邻）、方形（4/8 邻）、不规则 Voronoi 各有取舍，过早把生成算法（板块扩散、水文流量累积、气候平流、侵蚀邻域）写死在某种网格的索引算术里，后续换网格或做形状对照就要重写全部算法。Gleba（Songs of the Eons 作者 Calandiel 的续作，闭源）在其社区帖中给出的做法是：算法只依赖"tile 图 + 邻接关系"，不依赖 tile 的几何形状（`web_refs/w01-gleba-itch/thread-13.body.txt:26-27` 作者自述）。

## Decision

自研世界生成管线采用一层 tile 图接口作为唯一几何依赖：

- 生成算法只调用 `TileGraph.neighbors(tile)` 与 `TileGraph.latlon(tile)`，不直接计算六边形坐标或方形行列索引。Gleba 暴露给 Lua 的 `game.topo`（tile 邻居与经纬度）正是这一接口的最小形态（`web_refs/w01-gleba-itch/page-8.txt:32`）。
- 网格实现（六边形、方形 4 邻、方形 8 邻、Voronoi）作为可替换后端；气候、水文、侵蚀、区域聚类只接收图接口。
- Lua/脚本模组层只读暴露该接口，用于自定义地图模式（Gleba v0.3.2 起支持 Lua 注册地图模式，`web_refs/w01-gleba-itch/page-9.txt:38`）。
- 球面坐标（经纬度）是 tile 的固有属性，由后端提供，保证导入 crustmap/platemap（等距圆柱图像）时可按经纬度采样（`web_refs/w01-gleba-itch/thread-15.body.txt:5-10`）。

本决定与 [互斥的地图导入工作流与 define 版本容错](../../implemented/feature/2026-12-17-mutually-exclusive-world-import-workflows.md)、[地转风近似驱动的季节气候管线](../../implemented/architecture/2026-12-17-geostrophic-climate-pipeline.md) 配套：前者依赖经纬度采样，后者依赖邻接关系做水汽/风场平流。

## Alternatives considered

- **固定六边形网格并直接写索引算术** — 最强理由：邻域偏移是常数表，性能最好、代码最短，WorldBox 类项目普遍如此。被否原因：Gleba 作者明确把"可替换 tile 形状与邻域并互相对照"作为架构目标（`thread-13.body.txt:26-27`），自研也需在原型阶段比较六边形与 Voronoi 的观感；一旦写死，换网格等于重写。
- **ECS 式组件存邻接表（每 tile 一份变长邻居数组）** — 最强理由：天然支持不规则 Voronoi 与任意度数。被否原因：等迭代遍历时需要额外间接寻址，且方形/六边形场景下浪费内存；用接口方法 + 后端内部常表可同时保留规则网格的紧致布局与不规则网格的通用性。

## Consequences

- **收益**：网格选型可延后并可用同一组世界种子做形状对照；模组只依赖 `neighbors/latlon` 两个原语即可写地图模式。
- **代价与已知上限**：所有对邻域的循环多一层间接调用，编译器能否内联取决于后端是否用泛型/模板；Gleba 自己在 v0.1.1 也为 subtile 拓扑做了专门的内存优化（`page-13.txt:38`），说明抽象层仍需针对性优化。若性能分析显示接口调用成为热点，可在保持接口语义的前提下为规则网格加特化快路径。

## Verification

- `web_refs/w01-gleba-itch/thread-13.body.txt:26-27`：作者原话"world topology is just the shape of the graph of tiles and their neighborhoods… hexagons with 6 neighbors… squares with 4 neighbors… voronoi graph"。
- `web_refs/w01-gleba-itch/page-8.txt:32`：`Exposed lua bindings for tile neighbors and latlon (game.topo)`。
