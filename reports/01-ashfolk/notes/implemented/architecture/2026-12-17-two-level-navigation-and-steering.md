# Agent Note: 两级寻路（40m 区域图 + 格内 A*）与 Steering 兜底

Status: implemented

## Problem

640×640 格（10m/格）的岛屿上有坡地、河流、小溪、桥、树、建筑与水池。人、动物、部落工作、袭击、迁徙、逃跑都需要寻路。全图 8 邻域 A* 每次展开几十万格，在 10Hz 模拟里不可接受；完全不用寻路、只靠“朝目标走+绕障”又会被河流、陡坡、断崖困住。另外，地形会被神力实时修改（抬升/挖低/水淹/架桥/建墙），导航缓存必须能失效且不能每次改一格就全图重算。

## Decision

- **把地图切成 40m 块并在块内洪泛成“区域（area）”**：`AREA_SIZE=40`，`#findAreas` 按块 BFS（`#floodBlock`）把块内可走格聚成 area 并记录 `#areaOfCell`（`src/simulation/agents/land-areas.ts:13, 434-498`）。`#cellCost` 在 `rebuild()` 里对每格按坡度算一次：不可走 0、坡度 >0.9 为 7、>0.55 为 3.4、否则 1（`:44-54, 99-113`）。
- **区域图打包为 CSR 边表**：扫描每格正向 4 邻域、溪跳边 `BrookHops`、桥（`Crossing`）建 area 间边；边权 = 锚点距离 × 两端平均格代价，桥边权 = 到桥头 + 桥长 + 桥尾到锚点（`:499-673`、`#landCost:596-606`、`#crossingCost:629-640`）。`#findRegions` 对区域图 BFS 求连通分量，用于“是否可达”（只有桥能跨水，`:674-700`）。
- **路由三段式**：`NavigationGrid.findPath` 先用 `isClear` 做直线可达性判断（沿线段 `traceHops` 逐格要求 `Passage.Ground`，或过桥时 0.5m 采样全程在桥面；`src/simulation/agents/navigation.ts:133-139`、`land-areas.ts:154-166, 392-406`），可走直接返回单点；否则 `LandAreas.route`：吸附端点 → 区域级 A*（`#searchAreas`，锚点直线启发）→ 按桥切段，每段在“本段允许的 area 集合”内做格级 A*（`#searchCells`，8 邻域+溪跳，octile 启发）→ 每段用 `#straighten`（前视 32 点、`isClear` 拉直）（`land-areas.ts:204-234, 286-391, 705-842`）。
- **只给“走得值”的任务寻路**：`walkLength` 用区域路径估算长度，`isWithinWalk` 要求 `≤ 直线×1.5 + 80m`（`navigation.ts:9-10, 87-95`、`land-areas.ts:168-202`）；不可达时 `nearestInRegion` 按 40/120/300m 找同连通分量替代点（`:140-152`）。
- **岸边回引**：`#measureShores` 从可走岸格与干燥陆地多源 BFS 得 `#shoreSteps` 与 `#leadsToSteepShore`（`navigation.ts:159-208`）；落水后 `stepAshore` 沿步数递减邻格上岸（`:107-127`），移动层在卡住时也会求助它（`src/simulation/agents/movement.ts:291-330`）。
- **移动层 Steering 兜底**：`moveAlong` 沿 waypoint 前进，按地面 `walkSpeed`/水中 0.45 计算速度（`movement.ts:277-290`）；`tryStep` 依次尝试 7 个偏转方向 `[0,±0.6,±1.2,±1.9]`，探测距离 `max(step, 2.5m)`，可跳沟/溪（`planHop`），上坡按 `1/(1+(rise/run)×1.6)` 减速（`:9-27, 352-393, 467-473`）；障碍缓存仅每移动 4m 重扫（`:408-426`、`src/simulation/world/obstacles.ts:57-92`）；卡住 `GIVE_UP_SECONDS=2.5` 后 `replan`，若距目标未改善 `REPLAN_PROGRESS=2m` 则累计 `futileReplans`，3 次后 `giveUp`（`:562-594`）。
- **增量失效**：每 50 tick 检查一次；高度/水位版本未变且 `footingChanges` 为空则跳过；只有高度区域且区域内每格代价未变、水/岸一致时只更新版本号；否则全图 `rebuild()`（`navigation.ts:52-73, 141-157`、`src/simulation/simulation.ts:47, 635-637`）；水位特征变化会立即全量重建（`simulation.ts:785-791`）。

## Alternatives considered

- **全图 A* + 二叉堆** — 实现最简单、路径最优。但每次寻路要在大空间展开节点，几十个代理同时远行会使单 tick 成本不可控；即便加流场（flow field），多目标工作/袭击/逃跑各有终点，维护多张 flow field 不划算。区域图把搜索节点数从几十万降到几千 area，再局部细化。
- **Navigation Mesh / 三角剖分** — 对连续空间与复杂障碍更优雅。但世界是规则网格，地形由高度场+坡度阈值定义，可走性天然是“每格代价”；做导航网格需要在每次地形编辑后重剖分并处理桥/溪跳/动态建筑，工程量大且收益有限。
- **不寻路，纯 Steering（朝目标+避障）** — 没有路径缓存与重建成本。但过不了河、上不了陡坡、会卡在 U 形山谷；且 `navigation.isClear`/`isWithinWalk` 这类“值不值得走”的判断也无从算起。当前方案把 Steering 仅作为路径点之间的局部执行与纠偏，两者互补。
- **每格变化都全量重建区域图** — 保证最新，实现简单。但玩家拖动一次 Raise 笔刷会修改上千格并连续触发；项目用 0.7s 水位静默去抖 + 50 tick 节流 + `#keepsFooting` 局部判定来合并重建（`src/simulation/world/water-recomputation.ts:11, 101-117`）。

## Consequences

- **收益**：直线可达时寻路 O(路径格数)；一般情况只在 area 图与局部块内搜索；桥/溪跳是显式边，跨河与“过桥到对岸”一致；移动层对临时障碍（新建筑、倒树）有鲁棒的重规划与放弃机制；水位/地形编辑后导航必然更新。
- **代价与已知上限**：① 全图 `rebuild()` 是 O(格数) 洪泛 + 邻接扫描 + 区域 BFS，水位特征变化或大范围改坡后会卡顿一帧（`[推断]` 在 768² 最明显）；② `#refineLeg` 若在允许的 area 集合内找不到格路径会退化为 `[to]` 直连（`land-areas.ts:350-354`），靠移动层硬绕，可能撞进封闭区后放弃；③ 区域图只按 40m 块切分，长条障碍会让同一块内产生多个 area，增加节点数；④ `walkLength` 只是估算，不等于真实路径长度；⑤ 导航不保存到存档，读档时全量 `rebuild()`（`simulation.ts:378`），读档时间随地图大小增长。
- **重访信号**：若“连续塑形时帧时间尖峰”或“读档慢”成为问题，应把区域图重建改成增量（只重建受影响块与相邻边）或分帧异步；若出现大量“站在封闭区里”的任务失败，需给 `#searchCells` 失败时加入回退到最近同区域点。

## Verification

- 区域图构建：`src/simulation/agents/land-areas.ts:434-541, 641-700`；路由：`:204-234, 341-391, 705-842`。
- 失效判定与岸边：`src/simulation/agents/navigation.ts:52-73, 107-208`；移动层：`src/simulation/agents/movement.ts:174-247, 352-393, 562-594`。
- 水位触发重建：`src/simulation/simulation.ts:778-791`。
- 测试存在性：`src/simulation/agents/navigation.test.ts`、`src/simulation/agents/movement.test.ts`、`src/simulation/agents/hops.test.ts`（存在，未执行；`land-areas.ts` 没有同名测试文件，相关行为由 `navigation` 测试与集成测试覆盖 `[推断]`）。
