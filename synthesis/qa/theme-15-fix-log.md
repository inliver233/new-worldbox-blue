# 专题 15 修订日志（theme-15-fix-log）

> 依据：`synthesis/CONFLICT_ADJUDICATION.md` §C-03（LOD 与确定性）、§D-02（LOD 档位由持久模拟状态分区 `Loaded/Settled/Periphery/Background` 决定，不由镜头决定）；`synthesis/blueprint/SHARED_CONTEXT.md` §7（C-03 摘要）；`synthesis/CONFLICT_PRESCAN.md` G10/G14；`synthesis/qa/theme-review-round2.md` R2-08（P1）、R2-17（P2，顺带）。日期：2026-12-17。

## 改动清单

1. **R2-08（P1）去“镜头内/同屏可见”分档，改为持久模拟状态分区（主报告）**
   - 新增 **§裁决前置：模拟分区（持久状态，入档）与域内 LOD 子档（R2-08 / C-03 / D-02）**（主报告 L176–189）：给出 `SimZone { Loaded, Settled, Periphery, Background }` → 健康/战斗子档映射表（`Loaded` 普通个体 LOD2、`Loaded` + 持久标记/英雄标记 LOD3、`Settled` LOD2、`Periphery` LOD1、`Background` LOD0）；明确“镜头只影响渲染 LOD，不参与任何模拟档位判定”；升降只在逻辑刻边界、用派生种子 + 累计 dt 概率门（`discrete_chance`）；回放/联机锁定同一 `SimZone`；新增 `FocusMark { actor, kind: Selected|InFormation|Pinned, expires }` 持久标记（入档、可回放）；`16-veloren` 的“进入区块才物化”标为**不采纳**（其触发是渲染区块）。引用 `SHARED_CONTEXT.md` §7、`CONFLICT_ADJUDICATION.md` §C-03/§D-02、`CONFLICT_PRESCAN.md` G10/G14。
   - 执行摘要 L13：`LOD0/1 用聚落/军团统计量…；LOD2 可见个体…` 改为“按持久模拟状态分区（`Loaded/Settled/Periphery/Background`，逻辑规则判定并随存档保存，非镜头；C-03/D-02）映射 LOD 子档”，LOD2 限定 `Settled/Loaded` 分区普通个体，LOD3 限定 `Loaded` + 持久标记/英雄/首领。
   - 共识 2 结论 L54：`对可见个体` → `对 Settled/Loaded 分区的普通个体（按持久模拟状态分区，非镜头）`。
   - 冲突 1 适用边界/裁决建议 L195–196：`可见个体数` → `Loaded/Settled 分区的个体数`；`按 LOD 分三档` → `按持久模拟状态分区映射 LOD 子档`，逐档写明对应分区与持久标记；补“镜头只影响渲染 LOD”。
   - 冲突 2 适用边界/裁决建议 L202–203：`同屏 ≤ 数百战斗单位` → `同一 Loaded/Settled 分区内 ≤ 数百战斗单位`；`近景（镜头内、玩家点选、≤200 战斗单位）` → `` `Loaded`/`Settled` 分区且活跃战斗单位 ≤200（被选中/编队/重点标记或聚落近场，均为持久标记、入档；**非镜头**） ``；`远景/大规模会战` → `` `Periphery` 分区或参战规模超过上限 ``；`国家间战争` → `` `Background` 分区/国家间战争 ``；升降仅由 `SimZone` 逻辑边界触发、回放/联机锁定同档；补“镜头移动不得改变任何一方的档位”。
   - G10 回应 L263：`可见个体 LOD2、离屏军团/聚落 LOD1/0` → `Loaded/Settled 分区普通个体 LOD2、Periphery 军团 LOD1、Background 聚落/国家 LOD0、Loaded 分区带持久标记英雄/首领 LOD3`；`16-veloren` 的“进入区块才物化”由渲染区块触发，明确**不采纳**。
   - P5 伪代码 L402–412：新增 `enum SimZone`、`combat_lod(zone, focus)` 映射函数与“镜头不参与判定；档位只在逻辑刻边界更新”注释；`CombatLod` 取值由 `Army(LOD0/1)` 改为 `Army(LOD1)`。
   - 决策树 L559–564：`Q1 可点开查一生` → `Q1 每个个体可追溯一生`；`Q2 同屏可见个体规模？` → `Q2 Loaded/Settled 分区内个体规模（持久模拟分区，入档；非镜头）？`；末行 `仅镜头内/英雄 LOD2/3` → `仅 Loaded/Settled 分区与英雄/选中/编队持久标记 LOD2/3（镜头只影响渲染 LOD）`。
   - 决策矩阵 L581：`⚠️（仅近景）` → `⚠️（仅 Loaded/Settled 分区）`。
   - 共识 8 结论 L102：`对玩家看不清的大规模战争` → `对无法逐个体追踪的大规模战争（Periphery/Background 分区）`。
   - 共识 12 适用条件 L138：`玩家可见的重点建筑` → `玩家关注（持久 Pinned 标记）的重点建筑`。
   - Must 行动项 L621（第 2 条）：补 `SimZone`/`FocusMark` 映射与 C-03/D-02 引用；L626（第 7 条）：`BattleLod::Army` → `CombatLod::Army`（`Periphery` 分区/大规模会战）并补“档位只由 SimZone 逻辑边界触发、回放/联机锁定同档”。

2. **R2-08 同步（附录）**
   - `15-combat-health-items-building.appendix.md` §B（L159–168）：标题改为“LOD 预算表（持久模拟分区；[设计估算]）”，表头新增“持久模拟分区（入档）”列：LOD0=`Background`、LOD1=`Periphery`、LOD2=`Settled`/`Loaded`、LOD3=`Loaded` + 持久标记（`FocusMark`/英雄标记）；LOD2 代表对象 `可见个体` → `普通个体`；LOD3 代表对象 `英雄/首领/巨兽/被点开个体` → `英雄/首领/巨兽/被选中/被编队/重点标记个体`，数量预算 `8–24（同屏）` → `8–24（Loaded 分区内）`；表前加 C-03/D-02 口径说明（镜头只影响渲染 LOD）。

3. **R2-08 同步（Agent Note）**
   - `synthesis/themes/notes/implemented/architecture/2026-12-17-theme-15-combat-health-items-building.md`：Decision 第 2 条 L22–25 改为“按持久模拟分区（C-03/D-02）”并重写三档分区映射、补 `SHARED_CONTEXT.md` §7 与 `CONFLICT_ADJUDICATION.md` §C-03/§D-02 引用；第 5 条 L30–32 的 `LOD2 近景（镜头内、玩家点选…）` 改为 `Loaded/Settled 分区 + 持久标记（非镜头）`，LOD1/LOD0 分别绑定 `Periphery`/`Background`；Consequences L64/L72/L75/L80 的“可见个体/同屏/点开普通个体”改为分区表述（`Settled/Loaded`、`Loaded` 分区、`Pinned` 持久标记）。

4. **R2-17（P2，顺带）`exposure: u8` 归属明确**
   - 主报告 L238：`exposure: u8 在元素层或状态效果里` → `exposure: u8 明确放状态效果/旁表——按 64×64 块懒分配或作为个体状态槽计数，不扩 03 的 4 B ElemCell（A-01/D-01）`。
   - Agent Note L37 同步同一口径。

5. **Mindustry 错误数字核查（R2-22 同类）**
   - 对主报告、附录、Agent Note 三文件检索 `12 ms`/`12ms`/`30 FPS`/`30FPS`/`30 fps`/`30 Hz` 及 `Mindustry` 上下文：**0 处命中**（专题 15 仅引用 Mindustry 的 `Consume`、`BuildingComp.updateConsumption`、`PowerGraph`、`Schematic`、`EntityIO` 等机制与路径，未引用流场/更新率计时数字）。无需改数；特此记录。

## 验证

- 残留扫描：主报告/附录/Note 中 `镜头内|仅镜头|同屏|可见个体|可见普通|被点开|被玩家点开|视野内` 命中 **0**（仅保留“非镜头/镜头只影响渲染 LOD/镜头不参与判定”及项目原始描述“离屏代理”“昼夜视野”“可见敌人”等非 LOD 用语）。
- 表格列数一致性：主报告与附录全部 Markdown 表 `tables_bad=[]`（无未转义 `|` 破坏列）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`（exit 0）
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`（exit 0）
- 规模：主报告 18,520 中文字（91,749 字符）；附录 2,531 中文字（26,001 字符）；Agent Note 通过格式校验。
