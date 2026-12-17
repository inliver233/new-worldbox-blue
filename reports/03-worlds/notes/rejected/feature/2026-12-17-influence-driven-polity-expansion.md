# Agent Note: 用“影响力自然溢出”驱动政体扩张（已移除，被核心区域 + 迁徙取代）

Status: rejected — 0.3.4 alpha 2 起移除“通过影响力扩张”，政体只能通过核心区域内的迁徙增长（`changelog.md:14-18`）

## Problem

早期（0.3.3 及以前）政体领土随 `PolityProminence` 数值增长而“自然染色”：某政体在某格的 prominence 一旦超过阈值/成为最高，领土就包含该格。这条路线看起来最省事——不需要单独的扩张决策、UI 或行动——但在实际模拟中会导致：政体无需人口/行动就“瞬间”吞并邻格；扩张速度与历史叙事脱节（玩家看不到“为什么扩张”）；影响力与人口/迁徙解耦后，边界形状由数值噪声决定而不是人类活动；也无法表达“宣称/开拓/殖民”这类有代价的过程。

## Proposal

（历史方案，按 0.3.3 行为与 0.3.4 变更记录重构）

- 扩张规则：不设单独扩张事件；当 `Polity.GroupUpdateEffects`（`Polity.cs:1347-1396`）使某格 `PolityProminence` 达到最高且 `ClosestFaction` 属于该政体时，`Territory` 自动把该格纳入（`Territory.SetCellToAdd`，`Territory.cs:166-194`；`World.UpdateTerritories`，`World.cs:1235-1259`）。
- 人口流动：`CellGroup.ConsiderLandMigration` 只按目标格 `CalculateRelativeMigrationValue`（占用率、承载量、下坡）选择目标，不受核心区域限制（`TerrainCell.cs:632-698`）。
- 玩家/AI 不需要“宣称区域”行动；所有扩张由人口压力 + prominence 动力学隐式产生。

## Alternatives considered

- **保留隐性扩张，只调参数（降低 prominence 增长速率/门槛）**：实现成本最低；但没有解决“扩张与人口/叙事脱节”的根本问题，调参只能让吞并变慢，不能让它可解释；而且领土仍随数值噪声变化。被否。
- **直接在 prominence 规则里加入“需要核心区域/邻接核心”的限制**：改动最小、能抑制远距离瞬间吞并；但仍没有把“宣称”变成可交互的决策，玩家/AI 也无法表达“想往哪扩”。被否。
- **核心区域 + 迁徙（最终方案）**：把扩张拆成两步——先由玩家 Action（`Mods/Base/Actions/actions.json` 的 `expand_toward_region`，通过 `request_selection` 选邻区域）或 AI 事件（`Mods/Base/Events/decisionEvents.json` 的 `expand_toward_region`，条件含 `core_region_saturation`）把相邻 `Region` 加入 `Polity.CoreRegions`（`Polity.AddCoreRegion`，`Polity.cs:201-238`；`Manager.AddedCoreRegion/RemovedCoreRegion`，`Manager.cs:1919-1938`）；再由该核心区域内的人口迁徙实际定居并提高 prominence。迁徙目标价值对“源/目标是否核心区”施加 `×10` 与 `×1/1000` 的权重（`TerrainCell.CalculateRelativeMigrationValue`，`TerrainCell.cs:638-682`），并限制人口只能在核心区域内迁移（`changelog.md:17`）。采纳。

## Consequences

- **收益（最终方案）**：扩张变成可解释、可交互、可叙事的决策；核心区限制给扩张节奏；玩家与 AI 共用同一“加核心区”入口；`CoreRegionSaturation`（`Polity.cs:373-391`）为 AI 扩张倾向提供量化条件。
- **代价与已知上限**：① 核心区之外迁移被惩罚到 1/1000，边疆可能长期无人（`TerrainCell.cs:678-682`）；② 依赖 Mod 事件/Action 与区域划分（`BiomeCellRegionBuilder`），区域切的粒度决定扩张粒度；③ `CoreRegions` 的增删要联动 `RegionAccess`、`RegionAccessibilityUpdate`、`Polity.Contacts`（`Polity.cs:1670-1688`、`Manager.cs:1919-1938`），改动面较大；④ 被移除的“影响力扩张”对未组织人群的吞并语义不再存在，旧 Mod 若依赖该行为会失效。
- **重访信号**：当希望重新支持“无需宣称、自然扩张”的场景（如游牧/无国家社会），应在核心区之外引入独立机制（如“游牧营地/辐射范围”），而不是回退到纯 prominence 阈值；若核心区限制导致地图大片空白，可调整 `sourceIsPartOfCoreRegion` 的惩罚或引入“前沿拓荒”事件。
