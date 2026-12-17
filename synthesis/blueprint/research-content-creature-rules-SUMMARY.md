# research-content-creature-rules 摘要

主文档：`synthesis/blueprint/research-content-creature-rules.md`（约 1.8 万汉字，80+ 条 `project_id:路径:行号` 锚点）。

**结论**：以 `CreatureDef`（继承+标签+变体）为单一内容源，以 trigger→when→then 闭合变体 DSL 为规则语言，以编译期展开 + 标签倒排/事件总线为执行内核，以 LOD 0–3 为规模阀门、三层门禁为质量底线，可支撑 300+ 生物、2 万–5 万条可求值规则。

**核验数字**：WorldBox ~322 `ActorAsset`；CDDA 1,213 个 `MONSTER`（827 个 `copy-from`）；KeeperRL 268 生物/111 `inherit`/76 buff/117 法术；Goblin Camp 46 `npc_type`；DwarfCorp 33 类/13 群系/10 种族；Thrive 15 化合物/29 代谢/32 细胞器；SS14 2,218 个 `.yml` 原型/1,250 `.ftl`；Ashfolk 5 物种；Neighborly 51 特质。

**交付物**：① 分类学：六轴 + 十一大类目 × LOD 0–3 × 数量预算（1024² 世界 LOD2+ ≤2,500、LOD3 ≤24）。② Schema：定义头 + 12 组字段表；RON 主格式（示例）+ TOML/JSON 导出；变体换色、成长阶段、本地化。③ DSL：`RuleDef(on, when, then, priority, weight, cooldown, tags, source)` + EBNF + 24 条示例 R-01…R-24。④ 交互矩阵：六类关系、物种级稀疏行 + 标签倒排 + u64 位集 + `pair_cache` + 事件总线 + 空间桶、`SpreadDef`。⑤ 证据总表 E-01…E-60（KeeperRL/CDDA/SS14/rim-rs/DwarfCorp/Goblin Camp/Neighborly/Thrive/Ashfolk/SongsOfFOSS/FMG/WorldBox-MCP/DF/Porcupine/Veloren/Gaia 等）。⑥ 内容管线：**148 个候选生物清单**（含 14 龙/海怪、8 神祇半神、20 幻想、10 亡灵、10 元素、8 巨兽、8 恶魔、11 智慧种族）；稀有度权重、12 群系分布表、平衡区间、L1/L2/L3 测试门禁、新增物种路径。⑦ 性能：朴素 15–35 ms/tick → 优化后 0.35–0.7 ms/tick，七件套优化。⑧ **CR-01…CR-22** 修改建议 + **OQ-01…OQ-12**。

**关键决定**：RON 主格式；不用 Lua 作主线（可校验优先）；“数万规则”靠模板×标签展开而非手写；LOD 是性能阀门。

**置信度/缺口**：数据层高（直接读 `repos/`）；性能与规模为 `[设计估算]`；WorldBox 内部模型来自第三方反射笔记（中）；未展开 RimWorld 本体、Goblin Camp `NPC::Think`、CDDA 全量怪物数据。

**下一步**：实现 `wb_data::CreatureDef`+`validate()` 最小原型；`wb_headless --bench` 校核 §7；请主进程裁决 OQ-01/02/04。
