# CONTENT_BUILDINGS_ITEMS_TECH 摘要

主文档：`synthesis/blueprint/CONTENT_BUILDINGS_ITEMS_TECH.md`（约 1.7 万汉字；结构化样例 `synthesis/blueprint/data/items_buildings_tech.sample.ron`，71 条）。

**结论**：以 5 张 RON 原型表（`items.ron / buildings.ron / recipes.ron / tech.ron + eras.ron / jobs.ron`）承载建筑/物品/配方/科技/职业，统一挂接 C-01 `Job` 状态机、D-05 `GoodMap`+Q12 市场、07 章 `BlueprintDef` 三档建造与 20 章 `CreatureDef.drops`；粮本位 Q12（4096 = 1.00 粮）、重量「分载」（100 = 1 人份）、千分比整数效率、确定性派生流副产物。

**交付量**：物品 **271**（244 主表 + 27 战利品，覆盖 21 类目，双轨 Bulk/Entity，16 商品 `Good` 全覆盖）；建筑 **105**（11 类目，含全部 lore 圣地/种族特色建筑，四阶段造价与 `upgrade_to` 链）；配方 **87**（含 6 条生产链图解：木→板→家具/箭；矿→锭→工具/武器；麦→粉→面包；草药→药剂；毛/麻→布→衣；种子→作物→食物/酒）；科技 **55**（E0 7 / E1 9 / E2 8 / E3 10 / E4 8 / E5 7 / E6 6，5 固定 + 2 可选时代，13 文化前后缀变体表）；职业 **52**（`JobKind` 28 粗桶、`JobStep` 8 变体、43 技能、晋升链与产出速率）。

**Schema 与平衡**：ItemDef/BuildingDef/RecipeDef/TechDef/JobDef/EraDef 字段表 + RON 样例；T0 基准价格表 24 商品（16 Good + 8 ext）与 T1 弹性/置信度参数（speed 0.02、smoothing 0.0075、conf₀、ε、价带、floor/target/ceiling）；效率公式 `eff=min(inputs)×tool×skill×tech`、`edelta=max(work×eff/1000,1)`；价格反馈整数化（Q12/Q16）。

**校验与交叉引用**：三层门禁（L1 Schema/规则、L2 引用/数值/覆盖、L3 逻辑/smoke/确定性）；4 张交叉表（生物掉落↔物品/战利品 27/27；26 群系↔资源建筑；天气灾害神力↔建筑物品；12 信仰/12 种族↔圣地/特色）；新增条目最小改动路径（只改 RON）。

**发现（5）**：① 草案 08 `learn_tick` 按 tick 累加会使 20 点科技数刻完成，应按 40 tick 周期调用；② 16 商品 `GoodMap` 不含 `Potion`（theme 09 P9 曾列），本稿用 8 个 ext 扩展槽解决；③ `CreatureDef.butcher.tool_req="knife"` 需映射到物品 `flint_knife`（`ToolKind::Knife`）；④ 27 个战利品与 `creatures.sample.ron` 的 `drops.rare` 一一对应，建议默认不进 `Luxury` 槽只走实体轨；⑤ 1 名农夫（grain 8/100t）≈养 5–6 人，与成人 5–6 营养单位/年一致，可作口粮平衡锚。
