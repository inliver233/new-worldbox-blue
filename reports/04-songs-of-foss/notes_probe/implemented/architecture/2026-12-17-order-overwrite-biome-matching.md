# Agent Note: 群系判定采用“顺序覆盖（后者胜出）”而非“首个命中”

Status: implemented

## Problem

群系需要由多组连续阈值（坡度、高程、温度、降水、可用水、土壤质地、植被占比）同时约束，42 个群系的条件相互重叠；若每个群系独立判定会产生冲突，需要一个确定的仲裁规则。`sote/game/raws/biomes-loader.lua:429-472` 把 42 个群系排成一个 `biomes_load_order` 列表，判定代码需要明确“谁优先”。

## Decision

判定在 `sote/game/ecology/recalculate-biomes.lua:11-112` 对每个 tile 按 `biomes_load_order` 正序遍历，条件不满足时 `goto continue`，满足时执行 `t.biome = b`（`:106`）并继续遍历；没有 `break`，也没有优先级数值。因此最终结果是列表中**最后一个**全部阈值都满足的群系，顺序越靠后优先级越高：

- `rocky-wasteland` 排首位（`biomes-loader.lua:430`）且 `Biome:new` 默认阈值为 `±99999999`（`sote/game/raws/biomes.lua:50-94`），扮演“兜底默认值”，先赋给所有 tile 再被更具体的群系覆盖。
- `bog/marsh/swamp` 排在末尾（`biomes-loader.lua:469-471`）并要求 `marsh == has_marsh`；`has_marsh` 只在 `Tile:new` 初始化为 `false`（`sote/game/entities/tile.lua:70`）且全仓无赋值，故三者永不命中。
- `tundra` 排第 2（`:431`），带 `maximum_summer_temperature = 16.5`；寒带森林 tile 会先命中 `tundra`，再被后面的 `coniferous-forest`/`taiga` 覆盖。

同一次遍历还会用 `t:get_climate_data()` 重新做 4 格双线性插值，且对同一 tile 每个群系检查都会重复调用。

## Alternatives considered

- **首个命中即 break（按列表顺序取第一个匹配）** — 最强论据：与多数“规则表”直觉一致，`rocky-wasteland` 作为兜底放最后即可，配置者只需把最具体的群系放最前。未被采用的原因：当前实现把兜底放首位、具体群系放后面，顺序语义是“后写覆盖前写”；若改成 break，整个 `biomes_load_order` 需要反转且所有“兜底/特化”位置都要重排，作者选择了不改判定循环、只调列表顺序的路径。
- **显式 `priority` 数值字段 + 降序取首个命中** — 最强论据：顺序语义与优先级解耦，配置自解释，也便于提前缓存 tile 特征、命中即 break 省掉 42 次重复插值。未被采用的原因：v0.3 的 `Biome:new` 没有 priority 字段（`biomes.lua:50-109`），沿用列表顺序改动最小。

## Consequences

- **收益**：零新增字段、改动群系集合只需增删列表项；兜底群系天然处理“无任何群系匹配”的 tile。
- **代价与已知上限**：顺序语义与“第一个匹配”相反且无注释说明，易被误改（例如把 `rocky-wasteland` 移出首位会清空所有群系）；`marsh` 群系因 `has_marsh` 未接线而不可达；每 tile 最多 42 次 `get_climate_data()` 属于可避免的开销。若重做群系系统或新增沼泽/湿地群系，应改为显式 `priority` + 先缓存特征 + 命中即 break，并重访本决定。

## Verification

`sote/game/ecology/recalculate-biomes.lua:106` 的 `t.biome = b` 之后无 `break`/`return`，循环直到 `:109` 的 `end`；`rg -n "has_marsh\\s*=" sote` 仅命中 `sote/game/entities/tile.lua:70`；`sote/game/raws/biomes-loader.lua:430` 为 `rocky-wasteland`，`:469-471` 为 `bog/marsh/swamp`。
