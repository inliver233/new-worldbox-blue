# Agent Note: 统一 FlatQueue Dijkstra 扩张 + 预算上限，以及 lock/快照恢复

Status: implemented

## Problem

文化、宗教、国家、省份、市场腹地五类「势力」都要从若干中心出发向邻格生长，各自有不同的地理偏好（河流、海岸、山地、群系、已有道路、异国惩罚），但又必须共享同一套可预测、可调参、可提前终止的算法；否则每类势力各写一张成本表与一个生长循环，成本函数漂移、预算不可控、锁定区的处理也会各说各话。同时，用户重生成时希望保留自己锁定或手工编辑过的国家、河流、据点，而生成管线会整体重写数组。

## Decision

**五类扩张共用「FlatQueue 二叉最小堆 + 每格最佳代价数组 + 边际成本函数 + 预算」的循环。** `FlatQueue<T>` 是移植自 mourner/flatqueue 的二叉最小堆（`src/utils/flat-queue.ts:2, 11, 26`），各生成器以 `priority = 已累计代价 + 10 + 本格边际成本 / 扩张力` 为键，只在 `total < best[next]` 时更新并压队；`total > budget` 时直接剪枝。文化扩张预算为 `cells * 0.6 * growthRate`（`src/model/society/cultures-generator.ts:1870-1947`），国家为 `(cells/2) * sqrt(10000/points) * growthRate` 并以文化、人口、群系、高度、河流、类型六项之和为边际成本（`src/model/political/states-generator.ts:456-522`；成本见 `:431-441, 497-503`），省份预算用 `gauss(20,5,5,100) * max(ratio,1)^0.5 * density`（`src/model/political/provinces-generator.ts:92-370`，预算与成本见 `:118-121, 205`），宗教为 `(cells/20) * density * growthRate` 且 Cult 占 10–40%（`src/model/society/religions-generator.ts:1077-1125, 700`），市场腹地则是带有异国 200、敌国 1000、跨岛 100、水 50 等阶梯代价的另一套 Dijkstra（`src/model/economy/markets-generator.ts:181-241`）。每套扩张结束后都有 `normalize` 一类的后处理，消掉被对手包围、己方邻格过少的飞地（`states-generator.ts:544-560` 附近；`cultures-generator.ts:1870-1947` 的循环尾部）。

**预算与扩张力使「同一种子 + 不同格数」保持相近的势力密度。** 各步的 `growthRate` 来自选项（默认 1），预算与 `cells` 成正比、与格距缩放挂钩；成本函数里的固定值（如人口成本 5000、异文化 100、山地 2200、河流修正、Nomad/Naval 的扩张力 1.5 等）在 `states-generator.ts:431-441, 497-503` 与 `cultures-generator.ts:1740-1749` 集中定义，便于跨势力对照与调参。

**用户锁定与局部重建靠两套机制。** 实体上的 `lock?: boolean`（State/Culture/Religion/Province/Burg/River 等）让重生成跳过它们或只把它们作为种子，如 `cultures-generator.ts:1879-1892`、`states-generator.ts:270-318` 所示；整图重建（高程 Risk 编辑、Resample）则由 `MapRestoration` 的 `snapshot()`（`structuredClone(pack)` + 河锚点 + spacing）、`restore()`（按投影把旧格映射到新格，依次恢复高度、河流、地块、特征、浮雕、区域、道路、文化、据点等）与 `transaction()`（要求重建时必须赋新的 `pack` 对象而非原地修改，见 `src/model/map-restoration.ts:65, 102, 131, 144, 1137`）完成。`LINK_RADIUS=2`（快照格距为单位）决定旧格在新图里找同类型父格时最多看多远（`map-restoration.ts:63`）。

## 机制细节

- 同一种子下优先队列的推入顺序决定平局时的扩张结果，因此代价函数应尽量避免大量完全相等的值；FMG 用连续高度、距离与随机数打破平局。
- `lock` 是数据层语义而非 UI 状态：它写在实体上并随 `.map` 序列化，因此存档再打开后锁定仍有效。
- `MapRestoration` 把用户编辑（`GraphOverride`）作为独立层重新应用，而不是混入快照：`GraphOverride.restore()` 在重建后把仍能对上位置的顶点编辑贴回去（`map-restoration.ts:88`）。
- 扩张的测试放在场景级（如 `map-restoration.scenarios.test.ts`、`regeneration.scenarios.test.ts`），因为单测成本函数不难，难的是「重建后锁定与邻接关系仍成立」。

## Alternatives considered

1. **每个系统自写生长循环**：实现自由，但五套代价函数与剪枝规则会漂移，难以保证「预算—密度」关系与锁定行为一致；FMG 统一为 FlatQueue + 代价函数（`flat-queue.ts` 被多个 generator 引用可证）。
2. **用库（如 priority queue 包、图算法库）实现 Dijkstra**：依赖小、但 FlatQueue 只有 69 行、二叉堆数组连续存储，无额外依赖且更快；项目选择内嵌移植（`flat-queue.ts:1` 注明来源 mourner/flatqueue）。
3. **重生成前整图备份、失败整图回滚**：内存翻倍且会丢掉「用户锁定的对象」与「新种子下其他对象」的混合状态；`MapRestoration` 选择按位置投影恢复 + 锁定实体单独保留，事务契约只约束「必须换新的 pack 对象」（`map-restoration.ts:100-104`）。
4. **锁定时冻结整个系统（不重生成）**：太粗，用户无法只保留一个首都而重抽其他所有国家；FMG 选择锁定粒度到实体（`states-generator.ts:270-318`）。

## Consequences

收益：五类势力共享一套易读、易测、可终止的扩张算法；预算与扩张力提供了清晰而不破坏拓扑密度的调节旋钮；锁定与快照让「重新生成」不再是全有或全无。代价：优先级完全相同或代价函数出现大量相等值时扩张顺序依赖队列细节；`structuredClone(pack)` 的全量快照在 5 万格以上地图上有明显内存与时间成本；`MapRestoration` 的投影/链接逻辑（1137 行）是全仓库最复杂的模块之一，修改 `pack` 结构时必须同步检查恢复路径；lock 的「跳过」规则分散在各 generator，容易出现「锁定了但邻接字段未更新」的边角状态，需靠 `MapRepair`/`MapIntegrity` 兜底（`src/model/map-integrity.ts:15-50`）。重访信号：若改为增量/局部重算或引入 Web Worker，`MapRestoration` 的快照与投影应按区域分片，而不是整图 `structuredClone`。
