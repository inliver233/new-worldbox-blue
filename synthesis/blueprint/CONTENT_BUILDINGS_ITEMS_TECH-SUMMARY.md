# CONTENT_BUILDINGS_ITEMS_TECH 摘要

主文档：`synthesis/blueprint/CONTENT_BUILDINGS_ITEMS_TECH.md`（约 1.7 万汉字）；样例 `data/items_buildings_tech.sample.ron`（71 条）。

**结论**：5 张 RON 原型表（items/buildings/recipes/tech+eras/jobs）承载内容，挂接 C-01 `Job`、D-05 `GoodMap`+Q12 市场、07 章 `BlueprintDef` 三档建造与 20 章 `CreatureDef.drops`；粮本位 Q12（4096=1.00 粮）、千分比整数效率。

**交付量**：物品 **271**（244 主表+27 战利品，21 类目，双轨 Bulk/Entity，16 Good 全覆盖）；建筑 **105**（11 类目，含 lore 全部圣地与种族特色，四阶段造价+升级链）；配方 **87**（6 条生产链图解：木/矿/麦/药/布/种）；科技 **55**（按代 7/9/8/10/8/7/6；5 固定+2 可选；13 文化变体）；职业 **52**（`JobKind` 28 桶、`JobStep` 8 变体、43 技能、晋升链）。

**Schema 与平衡**：6 张字段表+RON 样例；T0 基准价表 24 商品（16 Good+8 ext）与 T1 弹性/置信度参数（speed 0.02、smoothing 0.0075、conf₀、ε、价带、floor/target/ceiling）；效率 `eff=min(inputs)×tool×skill×tech`、`edelta=max(work×eff/1000,1)`；价格反馈整数化（Q12/Q16）。

**校验**：L1/L2/L3 三层门禁；4 张交叉表（生物掉落↔物品 27/27；26 群系↔资源建筑；天气灾害神力↔建筑物品；12 信仰/12 种族↔圣地/特色）。

**发现**：① 草案 08 `learn_tick` 按 tick 累加会使 20 点科技数刻完成，应按 40 tick 周期调用；② 16 Good 不含 `Potion`（theme 09 P9 曾列），本稿以 8 个 ext 槽解决；③ `CreatureDef.butcher.tool_req="knife"` 映射到 `flint_knife`（`ToolKind::Knife`）；④ 27 战利品与 `drops.rare` 一一对应，默认不进 `Luxury` 槽；⑤ 1 农夫（grain 8/100t）≈养 5–6 人，与成人 5–6 营养单位/年一致。
