# 《21-天气灾害与神话神力》设计研究文档 · 摘要

- 主文档：`synthesis/blueprint/research-weather-disaster-powers.md`（约 2.2 万中文字，1540+ 行；含 13 种天气参数表、12 类灾害算法/参数/恢复、40+ 神力能力表、信仰/神话/末日 RON Schema、8 个 ASCII 状态机、15 段伪代码、60+ 条验收用例、66 条证据锚点）。
- 依据：基线草案 00/01/02/03/04/05/08/10/11/12/13/14；只读核验 Ashfolk、Gaia Maker、Powder Toy、Sandspiel、Sands of Rust、Stella Dei、Songs of FOSS、WorldEngine、worldbox-mcp、Neighborly、FMG 等源码与报告。

## 核心设计（9 条）
1. 天气 = **全局态 `WeatherState`（13 种 `WeatherKind`：晴/多云/阴/雾/雨/雪/暴风雪/雷暴/大风/热浪/寒潮/干旱/沙尘暴）+ ≤24 个局部 `WeatherCell`（圆形 blob，每 8 tick 平流，覆盖块级效果）**；不做逐格流体，1/4 粗格压力场仅可选。
2. 与 04 耦合：天气只改 `moist` 与新增雪位（`state` 保留位），不改 `shadow`/`base`；活跃块 10 tick、半活跃 40 tick、休眠块不做天气；环境预算内 ≤0.13 ms。
3. 灾害统一为稀疏 `Hazard{id,kind,phase,cell,radius,ttl,strength,origin,salt,data}` + `Pending→Warning→Active→Waning→Recover→Done` 通用 FSM；火仍用 04 的 `Burns`，洪水/熔岩用稀疏 `BTreeMap`；地形改动一律 `WorldMap::edit`。
4. 逐灾种给触发/算法/影响/恢复：野火（风向量+坡度+余烬+雪阻断）、洪水/海啸（BFS 波前+上溯+退水）、火山（膨胀 60t→喷发 200+500s t→冷却 400t，2–6 舌，落灰沃土）、地震（edit 批+余震+海啸/滑坡链）、龙卷风/飓风（预生成路径+组合体）、陨石（预警+弹坑+碎屑）、干旱饥荒、瘟疫（聚落级目标人口+商路回执）/蝗灾、雪崩/滑坡。
5. 神力统一为 `CommandKind::Power(PowerOp{power,center,radius,target,strength,aim,params})`；**预览与执行共用纯函数 `resolve`**；41 个能力参数表；冷却/charges/faith_cost 默认关闭；上限 `MAX_HAZARDS=32` 等溢出即 `Refused`。
6. 借 WorldBox `GodPower`（5 委托/全局笔刷/`pulses`/无强度）做映射与取舍；借 Ashfolk/Stella Dei 改场工具（原语公式、参数 schema）；修其墙钟与镜头锚点问题。
7. 神话/信仰数据驱动：`deities/faiths/blessings/relics/ruins/dooms.ron`；信仰 `Folk→Organized→Cult→Heresy→Extinct`；Favor 驱动自动奇迹/天谴（复用同一 PowerOp 通道）；祝福/诅咒 `Modifier` 独立表；末日为分阶段 `PowerOp` 脚本；神话召唤复用 05 六种巨兽。
8. 生态/文明反馈：统一 `disturb(cell,cause)` 演替与 `ground_mod`；`preparedness/resilience` 韧性公式；难民 `InTransit/Homeless` 与目的地评分；饥荒（08 FSM）→战争/袭击输入；瘟疫随贸易回执与难民传播。
9. 确定性：新增 `SystemId` WEATHER 12…DOOM 16；全部 `stream(seed,sys,entity,tick,salt)` 整数；存档新增段 20/21/22；`world_hash` 覆盖天气/灾害/信仰；给出 13 条证据化避坑与 T-PF 测试。

## 对 03/04/05 及相邻章的修改建议
第 8 节列 **WX-01…WX-42**（P0/P1/P2）。P0 要点：03/04 每格预算实为 20 B 而非 16 B（WX-01）；`state`/`flags` 单真相与 `FLOOD` 位（WX-02）；两套雨影统一（WX-03）；`EditKind` 增 `SetState/SetSeaLevel`（WX-04）；大范围 `rehydro` 分帧（WX-05）；04 时间/风向/温度/火/点火源（WX-10–14）；05 `WeatherKind` 未定义、`Cue::Weather(Tsunami/Volcano)` 不合法 → 新增 `Cue::Hazard`（WX-23–25）；01/11/12/13 联动（WX-31–34）。

## 开放问题
Q1–Q14：哈希/回放兼容、海平面与基准水位、16 vs 20 B、信仰粒度、延迟神力暂停语义、神力成本、末日撤销、LLM 叙事接口、多人同步、个体级瘟疫、火山灰温度、雪崩改地形、粗格压力场、powers.ron 与 world-rules 分工。
