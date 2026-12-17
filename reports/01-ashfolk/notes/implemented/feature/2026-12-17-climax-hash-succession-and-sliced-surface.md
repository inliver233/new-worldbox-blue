# Agent Note: 顶极群落哈希重算与 32 行切片地表

Status: implemented

## Problem

世界被火、爆炸、清除或建筑破坏后需要“地表慢慢恢复”：焦土淡化、燃料长回、灌木先来、树后到，最后回到该生物群系应有的样子。若为每格保存“演替阶段/目标物种/进度”，会多出多个全图数组并进入存档；若每 tick 遍历全图做恢复，又与火/水/建筑争夺 CPU（10Hz×最多 16 倍速）。同时雪、湿度、焦痕等慢变量每 tick 全图更新同样昂贵，但它们的变化只需要秒级延迟反馈。

## Decision

- **顶极群落不存储，按格哈希重算**：`climaxOf(world, cell)` 用与生成时相同的 `PLANTING_SLOTS[biome]`（`src/generation/vegetation.ts:36-45`）和 `hashToUnit(column, row, salt)` 确定性地产出该格应有的灌木列表与树列表（含高度/朝向/位置/种子，`src/simulation/nature/succession.ts:72-124`）。因此演替只需记录“哪格被扰动过（`WorldState.recovering: CellSet`）与扰动日（`disturbedDay`）”（`src/simulation/world/world-state.ts:212, 451-454`）。
- **预算随机访问**：`Succession.update(days, day, pace)` 把 `days × recovering.size × 2 × pace` 加到 `#visitBudget`，逐次随机挑 `recovering` 里的格子访问（`succession.ts:147-173`）。访问时按 `age = (day - disturbedDay) × ground.regrowth`：>72 天直接算恢复完；<2 天、燃烧中或有建筑则等待；先补灌木（`scorch ≤ 0.55`，概率 `0.3×regrowth`），`age ≥ 4` 且 `scorch ≤ 0.25` 时补树，树概率看 4 格内是否有 8 天以上的成熟树（0.25 vs 0.05），并检查 `TREE_SPACING=5m`；树/灌木先进入 `Nursery` 培育 14/3 天后落位（`succession.ts:175-256`、`src/simulation/nature/vegetation-growth.ts:12, 101-122`）。
- **常规返绿用预算 + 群系门槛**：生长季每帧 `REGrowth visits = days × 76.3 × squareKilometers × rules.nature.forestRegrowth`，随机挑格；仅开阔地、非燃烧、无建筑、`scorch≤0.3`、无树、地面 `holdsTrees`，且群系属于 `{Forest, Swamp, Taiga}`（Meadow 额外 15% 概率）才发芽（`vegetation-growth.ts:14-19, 107-194`）。
- **地表慢变量切片**：`SurfaceSystem` 每 tick 只处理 `ROWS_PER_TICK=32` 行，传给单格的时间与天数乘以 `rowsPerPass=cellsPerSide/32`，所以 20 tick（2 秒游戏时间）等价一圈；行内按 `SEGMENT_CELLS=32` 分段，`#isSettled` 检查“无雪无焦、湿度为 0 或水中恒 1、燃料回满、非雪地/水面”的段整段跳过，降水时整行更新（`src/simulation/nature/surface.ts:8-10, 178-235, 277-316`）。火后恢复 `recoverFromFire` 按 `groundFuel×0.35×days×growthRate` 回燃料、`0.22×days` 淡焦痕（`:108-140`）。
- **浆果按季更新**：`changeBerryFruit` 每 0.05 天批量改所有浆果灌木的 `fruit` 值（`vegetation-growth.ts:33-57, 91-98`）。

## Alternatives considered

- **每格存演替阶段/目标物种索引** — 恢复逻辑最直接（`stage++`），也不依赖种子。但要多出 2–3 个全图数组（640²×2 字节约 1.6MB，大岛 2MB+），要进存档并处理版本迁移，而且顶极群落仍要另一张表。哈希重算方案只需要 `CellSet`+`disturbedDay`，两者在现有 `WorldState` 里已经存在（`disturbedDay` 也用于其它逻辑）。
- **用邻接传播（成熟树向邻格播种）代替哈希顶极** — 生态学上更真实、能体现扩散速度。但需要稳定的访问顺序或额外随机队列，恢复结果对遍历顺序敏感，与“按种子可复现”的目标冲突；且玩家炸平一片森林后，恢复形态会难以预测。当前实现只在“树种子来源”上做了局部邻域检查，其余仍按格哈希。
- **每 tick 全图更新地表** — 实现短、反馈即时。但 40 万格 × 12 条规则的浮点运算在 10Hz 下会成为显性成本，且绝大多数格处于稳态（无雪无焦满燃料）。切片+稳态缓存以“最多 2 秒延迟”换数量级成本下降。

## Consequences

- **收益**：演替与返绿几乎无存储负担、与生成器的植被分布天然一致、正交于存档与随机流（`Succession` 自己的 `random` 状态单独保存，`succession.ts:126-145`）；地表稳态区域几乎零成本，火后只重置受影响段。
- **代价与已知上限**：① 生态没有“动态路径”——最终总是生成时的顶极，不受邻格竞争或土壤变化影响（除 `ground.regrowth`）；② 地表变化最多延迟 2 秒才反映（16× 下≈0.125 真实秒，可接受；1× 下若玩家期待“雨落即湿”会略滞后）；③ `succession.update` 每次调用创建 `new Set<number>()` 与数组（`succession.ts:156`），恢复格很多时会产生 GC 压力；④ `climaxOf` 每次访问都重新计算并检查 `canGrowWild`，访问预算大时成本上升。
- **重访信号**：若玩法需要“入侵物种/土壤退化/邻接扩散”，应把顶极计算改为可缓存/增量的分层模型；若低端设备 GC 抖动明显，把 `recovered` 集合换成可复用缓冲。

## Verification

- 顶极：`src/simulation/nature/succession.ts:72-124`；预算与访问：`:147-256`。
- 地表切片与稳态：`src/simulation/nature/surface.ts:178-235, 277-316`；返绿：`src/simulation/nature/vegetation-growth.ts:107-194`。
- 扰动标记：`src/simulation/world/world-state.ts:451-454`；演替状态进快照：`src/simulation/nature/vegetation-growth.ts:26-31, 72-86`。
- 测试存在性：`src/simulation/nature/succession.test.ts`、`src/simulation/nature/surface.test.ts`、`src/simulation/nature/vegetation-growth.test.ts`（存在，未执行）。
