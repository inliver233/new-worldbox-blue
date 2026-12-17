# Agent Note: 以 PolityProminence 向量统一人口份额、政体影响、领土与文化/语言归属

Status: implemented

## Problem

一格土地上可能同时存在多个政体的人群（边疆、飞地、征服地的旧民、迁徙而来的异族）。若用“一格属于某个国家”的硬归属，就表达不了：① 同一格多个政体并存与比例；② 未组织人群（无主人口）；③ 迁徙时“一部分人带着份额迁走”；④ 文化与语言如何按影响力加权传播；⑤ 领土/外交接触如何从同一数据派生。需要一种统一、可归一化、可增量维护的量。

## Decision

- **每格每政体一个 `PolityProminence`**：`Value ∈ [0,1]`、`FactionCoreDistance`、`PolityCoreDistance`、`ClosestFactionId`、`PolityId`（`Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31`）。`CellGroup._polityProminences: Dictionary<Identifier, PolityProminence>`（`Assets/Scripts/WorldEngine/Groups/CellGroup.cs:227-228`）。
- **总和 ≤ 1，余量为未组织人群**：`TotalPolityProminenceValueFloat` 是各政体份额之和（setter 夹 `Clamp01` 并 `RoundToSixDecimals`，`CellGroup.cs:75-76`、`:142-152`）；`GetUBandsProminenceValue() = 1 - TotalPolityProminenceValue`（`CellGroup.cs:2835-2838`）。
- **写入只用 delta，结算在固定阶段**：`AddPolityProminenceValueDelta(polity, delta, ignoreRemoval)` 累加到 `_polityPromDeltas`（`CellGroup.cs:2856-2901`）；`PostUpdate_BeforePolityUpdates_Step1()` 末尾调 `PostUpdatePolityProminences()`（`:1030-1059`、`:2675-2712`）→ `CalculateNewPolityProminenceValues()`（`:3094-3124`）做“加当前值 → 取所有 delta 的最小负值作统一偏移 → 应用 deltas → `NormalizeProminenceValues(total)` 归一化并 `RoundToSixDecimals`（`:3052-3086`）→ 移除被标记项”。
- **驱动规则**：`Polity.GroupUpdateEffects(group, prominenceValue, totalPolityProminenceValue, timeSpan)` 计算 `distanceFactor = 10000 / (coreFactionDistance + 10000)`、`minTargetValue = 0.8 * total`、`targetValue = (1 - minTarget) * random * distanceFactor + minTarget`，得到 delta 并 `AddPolityProminenceValueDelta`（`Assets/Scripts/WorldEngine/Polities/Polity.cs:1347-1396`）；`CellGroup.EvaluateAcculturation` 让多个上位文化按核心距离相互蚕食（`CellGroup.cs:1919-2006`）；不含 `CanFormPolity` 属性的组被标记移除（`Polity.cs:1359-1364`）。
- **派生投影**：① 领土：`CellGroup.AddPolityProminence`/`RemovePolityProminence` 按最高 prominence 的 `ClosestFaction` 是否属于本政体调用 `Territory.SetCellToAdd/SetCellToRemove`（`Assets/Scripts/WorldEngine/Territory.cs:166-268`），`World.UpdateTerritories()` 先全删再全加再调整（`Assets/Scripts/WorldEngine/World.cs:1235-1259`）；② 文化/语言：`CellGroup.UpdateProminenceCulturalProperties` 把政体文化按 prominence 拉向格文化（`CellCulture.cs:411-509`），`PostUpdateProminenceCulturalProperties` 在 `(Language == null || prominence.Value >= HighestPolityProminence.Value)` 时把格语言替换为政体语言（`CellCulture.cs:493-509`）；③ 迁徙：`SplitFromSourceGroup` 迁出对应比例的 prominence（`MigratingPopulation.cs:142-156`、`MigratingPolityPopulation.cs:86-93`），`MergeIntoGroup` 按 `Population/(target.Population+Population)` 加回目标格（`MigratingPolityPopulation.cs:110-139`）。
- **多簇聚合**：同一 Region 内的 prominence 归入 `PolityProminenceCluster`（`MaxSize=50`、`MinSplitSize=25`，`PolityProminenceCluster.cs:11-12`），`Polity.RunCensus()` 汇总总人口/行政成本/面积/核心区饱和度（`Polity.cs:921-969`），供决策条件（如 `target.polity.core_region_saturation`、`dominant_faction.administrative_load`）与 UI 使用。

## 不变量与边界

- 一个格上的政体份额在结算后应归一化到 1（若总和 > 0）。`CalculateProminenceDeltaOffset` 用统一偏移避免任何 delta 使值为负，但源码注释明确写 “This is not a proper solution. A better one would require for every prominence value transfer between polities to be recorded as a transaction...”（`CellGroup.cs:2936-2956`）。因此当前实现是近似守恒，不是严格事务。
- `PolityProminenceCluster.RunCensus()` 的 `TotalAdministrativeCost` 写法为赋值而非累加（`PolityProminenceCluster.cs:78-88`）。

## Alternatives considered

- **硬归属（每格一个 owner polity，其余字段为空）**：数据模型最简单、UI 与外交判断都是 O(1)，也是多数格子模拟游戏的做法；但无法表达共治/边疆/被征服旧民/多民族混居，迁徙时只能整格搬或“人口清零再换色”，文化与语言也无从按比例混合。被否。
- **每格保存“人口列表（每个政体一条记录，带人数）”替代归一化 prominence**：更直觉、可直接显示人数；但“未组织人群”无归属、政体边界与核心区/领土/接触的计算需要额外派生，且各子系统要各自归一化。prominence 归一化向量把“份额”变成唯一真值，UI 需要时乘 `Group.Population` 即可（`PolityProminenceCluster.cs:83` 即如此做）。被否。
- **保留“影响力自然溢出扩张领土”（0.3.0–0.3.3 路线）**：见 [被否路线：影响力扩张](../../rejected/feature/2026-12-17-influence-driven-polity-expansion.md)；0.3.4 alpha 2 改为“核心区域 + 迁徙”增长（`changelog.md:14-18`），prominence 仍保留但不再直接决定扩张。

## Consequences

- **收益**：领土、语言图、文化混合、外交接触、迁徙、核心区约束都从同一数据派生；新增“多民族帝国/边疆”机制不需要改数据结构；`CellGroup` 成为唯一的格级状态容器。
- **代价与已知上限**：① 统一偏移法会平行移动所有 prominence（包括未组织人群）的份额，长期可能漂移；② 归一化 + 六位小数舍入使数值可序列化但会累计误差；③ 每个 prominence 带多个引用与懒算成本（`AdministrativeCost`、`NeighborProminences`），每格更新要遍历；④ `PolityProminenceCluster` 的行政成本覆盖 bug 会让 cluster 级别统计偏低（`PolityProminenceCluster.cs:80-81`），影响依赖 `administrative_load` 的 Mod 阈值；⑤ 与 [事件驱动惰性调度](../architecture/2026-12-17-event-driven-lazy-scheduling.md) 强耦合：prominence 的 delta 只能在 `PostUpdate...Step1` 结算，其他阶段写入要小心。
- **重访信号**：若要把“征服/同化”做成可审计的账本（谁在何时把份额转给谁），应改为成对 transaction delta；若要支持“每格多政体共治/联邦”，需把 `TotalPolityProminenceValue` 上限从 1 放开或引入“第二位阶”。
