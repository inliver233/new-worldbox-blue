# 《21-天气灾害与神话神力》设计研究文档 · 摘要

- 主文档：`synthesis/blueprint/research-weather-disaster-powers.md`（约 2.2 万中文字；含天气/灾害参数表、40+ 神力表、8 个 ASCII 状态机、15 段伪代码、60+ 验收用例、66 条锚点）。
- 依据：基线草案 03/04/05/08/10/11/12/13/14；只读核验 Ashfolk、Gaia Maker、Powder Toy、Sandspiel、Sands of Rust、Stella Dei、Songs of FOSS、WorldEngine、worldbox-mcp、Neighborly、FMG。

## 核心设计
1. 天气：全局 `WeatherState`（13 种 `WeatherKind`）+ ≤24 个局部 `WeatherCell`（8 tick 平流、覆盖块级效果），不做逐格流体，1/4 粗格压力场仅可选；天气只改 `moist` 与雪位，不改 `shadow`/`base`；环境预算 ≤0.13 ms。
2. 灾害：统一稀疏 `Hazard` + `Pending→Warning→Active→Waning→Recover→Done` FSM；逐种给触发/算法/影响/恢复：野火增量（风向量/坡度/余烬/雪阻断）、洪水/海啸、火山、地震、龙卷风/飓风、陨石、干旱饥荒、瘟疫/蝗灾、雪崩/滑坡；地形改动全走 `WorldMap::edit`。
3. 神力：`CommandKind::Power(PowerOp{power,center,radius,target,strength,aim,params})`，预览与执行共用纯 `resolve`；41 项能力参数、冷却/上限/回执；借 WorldBox `GodPower` 与 Ashfolk/Stella Dei 工具并给取舍。
4. 神话：`deities/faiths/blessings/relics/ruins/dooms.ron`；`Folk→Organized→Cult→Heresy`；Favor 驱动自动奇迹/天谴（同一 PowerOp 通道）；Modifier 祝福/诅咒传播；末日为分阶段 PowerOp 脚本；神话召唤复用 05 六种巨兽。
5. 反馈：`disturb(cell,cause)` 演替与 `ground_mod`；`preparedness/resilience`；难民 `InTransit/Homeless`；饥荒→战争输入；瘟疫经贸易回执与难民传播。
6. 确定性：新增 `SystemId` 12–16，全 `stream(seed,sys,entity,tick,salt)` 整数；存档增段 20/21/22；`world_hash` 覆盖天气/灾害/信仰；13 条证据化避坑。

## 修改建议与开放问题
第 8 节 WX-01…WX-42（P0 要点：03/04 每格预算实为 20 B 非 16 B；`state`/`flags` 单真相与 `FLOOD`；两套雨影统一；`EditKind` 增补；大 `rehydro` 分帧；04 风向/温度/火/点火源；05 `WeatherKind` 未定义、`Cue::Weather(Tsunami/Volcano)` 非法→新增 `Cue::Hazard`；01/11/12/13 联动）。开放问题 Q1–Q14（哈希兼容、海平面、16 vs 20 B、信仰粒度、暂停语义、神力成本、末日撤销、LLM 接口、多人同步、个体级瘟疫、火山灰温度、雪崩改地形、粗格压力场、规则分工）。
