# -*- coding: utf-8 -*-
p = 'synthesis/blueprint/r1-changes/CH-02.md'
s = open(p, encoding='utf-8').read()
add = '''

---

## 7. R2 早期审校 P0/P1 修订记录（2026-12-17 晚；依据 `synthesis/qa/r2-early-review.md` 与 CONTRACTS-R0 v0.2 19:14 盘上终稿）

> 修订后主文件中文字数：约 17,185（CJK，不含 fusion-notes；fusion-notes 约 1,935）；`〔R0:…〕` 引用 359 处、192 个唯一行号，全部可在 R0 v0.2 中逐字解析。

| # | 审校项 | 改了什么（到小节） | 依据 |
|---:|---|---|---|
| 1 | V-03（P0） | `wb_script` 改为**保留名、不创建**：§2.1 CRATE-06 行重写；§2.1 计数改"13 active + 1 reserved（共 14 个编号），无 `wb_engine`/`wb_replay`/`wb_testkit`"；依赖图删 `wb_script` 边并加保留名注；`wb_app`/`wb_headless` feature 去掉 `wb_script`；CI 规则改"全仓不出现 `wb_script`（保留名门禁 GATE-02/GATE-13）"；§2.3/§3.6 行 61/§4.2 线程表/§7.1/§8.2 ADR 8/§9.1 members/§9.2/§9.3/§11 D-02-07/§12 A-02-01/§13/问答同步；关闭 O-02-06 | `〔R0:C-03/CRATE-06〕`、`〔R0:C-02/SYS-0004〕`、`〔R0:C-04/GATE-02〕`/`GATE-13`、`R0-DEC-03`；I-01 B adopted |
| 2 | V-04（P0） | §5.4 `SystemId` 总表补 10 行：`WIND 0x008B`、`IGNITE 0x008C`、`SPAWN 0x008D`、`PATH_TIE 0x008E`、`RUMOR 0x008F`、`CONTENT_GEN 0x0090`、`DOOM 0x0091`、`RELATION 0x0092`、`MOOD 0x0093`、`REPRO 0x0094`（常量/十六进制/R0 行/阶段/周期/owner 照抄 R0）；`SCRIPT` 注"保留未启用"；`COMBAT`/`WAR` 注旧 `BATTLE` 拆分；`FAITH` 注"信仰结算 owner=21"；保留区改 `0x0095–0x009F`、总 74 行；补别名与旧十进制作废说明；关闭 O-02-16 | `〔R0:C-02/SYS-008B〕`–`〔R0:C-02/SYS-0094〕`、`R0-DEC-07` |
| 3 | V-07（P1） | "9 个固定阶段"→"8 个固定阶段（+ `Publish` I/O 子步）"（§3.1）；§4.1 标题/表/正文统一 8 阶段 + `Publish`（R0 行号逐行 `〔R0:C-02/STAGE-01〕`–`STAGE-08`/`STAGE-IO`） | `〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`、`〔R0:C-02/STAGE-IO〕` |
| 4 | X-01（P1） | `Ledger` 由"11 项"改 **13 列**（`opening/births/released/immigrated/closing/harvested/predated/starved/aged/environment/culled/accident/emigrated`，04 为准）；主文件 §3.6 行 23 与 fusion-notes 行 14 同步 | 04 章；BL-C-15 |
| 5 | X-03（P1） | §3.6 类型登记簿补 `TYPE-23..34`（`Location::Container`、`ItemTrack`、`ToolItem`、`EquipSlot`、`BlueprintDef`、`Stockpile/AcceptFilter`、`RecipeDef`、`WorkOrderDef`、`JobStep/Reservation`、`Change`、`ChunkDelta/EntityDelta`、`TerritoryField/ProminenceCell`）与 06 稀疏组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState`、`LifeArchive/CompactArchive/CreatureArchive`、`SimMode`、`GroupAgent`（owner 待裁）、`ScheduledOp`、保管 `Receipt`；主表由 61 行扩到 70 行（另合并/改写原 29–34、42–43、51、61 行）；fusion-notes 表 A 扩到 52 行 | `〔R0:C-03/TYPE-23〕`–`〔R0:C-03/TYPE-34〕`、`〔R0:C-03/SAVE-10〕`、`〔R0:C-03/SAVE-16〕`；06/07 章 |
| 6 | X-04（P1） | `Wake` 从 09 行拆出，owner=**07**（07/09 已会签；09 只约定 `Wake::Path(Cell)` 触发）；登记簿行 51/63 与 §3.5 同步 | 报告 §1 X-04「权威/裁决」列；07 §1.2 |
| 7 | X-05（P1） | §3.5 区分两个同名 `Receipt`：`wb_api::Receipt`（`〔R0:C-03/TYPE-06〕`，命令回执）与 07 §1.2 保管回执 `{op, lot, accepted, blocked, wake}`；登记簿行 30/62 与 fusion-notes 同步 | 报告 §1 X-05；07:65；`〔R0:C-03/TYPE-06〕` |
| 8 | X-06（P2） | `Roster.need` 由 `[u16; 5]` 改 `[u16; 4]`（`hunger/energy/health/social`，`safety` 派生不存）；§3.3 与 fusion-notes 行 11 同步 | 05/06；C-10 |
| 9 | X-15（P2） | 全章 `frequencies.ron` → `freq.ron`（主文件 8 处、fusion-notes 3 处） | `〔R0:C-02/FREQ〕`；`〔R0:C-03/SAVE-04〕` |
| 10 | V-12 / 引用语法 | 全章补 `〔R0:…〕` 引用至 359 处（192 个唯一行号，全部在 R0 v0.2 逐字可解析）；覆盖 §5.2 必引表：`C-03` 全表（CRATE/TYPE/ID/SAVE）、`C-02/STAGE`、`C-01/K/H/W/D/INV`、`C-04/STG/BUD/MEM/GATE`、`C-02/SYS/FREQ/HASH/WHEEL`、`C-03/BEVY-01`/`ENV-01` | R0 §5.1–5.2 |
| 11 | V-18 / 已裁 open 项 | I-03 改"B 分阶段 adopted（`R0-DEC-04`）、`wb_data` 名称冻结"；I-02 改"B0 adopted（`R0-DEC-12`、`weights.ron` 数据机制、无新 crate）"；关闭 O-02-01/02/03/04/05/06/09/10(P17)/13/14/16 并在 §13 列"已关闭"表；仍开放 9 项（O-02-01…09） | R0 v0.2 `R0-DEC-01..13`；M-01…M-06 |
| 12 | 版本/ADR/构建 | Bevy 改"默认冻结 `=0.20.1`、触发条件 `=0.18.1`"（§1.2 表、ADR-10、D-02-02、§9.1 注释、问答）；ADR-8/17 与 D-02-07/08/12/13 更新；§9.1 members 去掉 `wb_script`；§9.2 依赖门禁改 `cargo tree --workspace` 确认无 `wb_script`；§9.3 补 GATE-01/02/13/14 与 `freq.ron`↔`SystemId` 一致性；§12 增 A-02-17/18（T-02-19/20） | `〔R0:C-03/BEVY-01〕`、`〔R0:C-03/ENV-01〕`、`〔R0:C-04/GATE-*〕`、`〔R0:C-02/SYNC〕` |

**修订后自检 10 项（复跑）**：① 头信息块 5 行齐全——通过；② 四节齐全——通过；③ C/GAP 处置与 R0 v0.2 一致——通过（V-03/V-04/X-01/03/04/05/06/15/V-07/V-18 全落文，关闭项列 §13）；④ 数字六档戳 + 锚点——通过（原型数字仍标 `【原型实测·开发机】`+`[原型未迁移]`；未测 `[待实测]`/`[待验证]`）；⑤ 锚点抽检 ≥10——通过（`〔R0:…〕` 192 个唯一行号全部可在 R0 v0.2 逐字解析，192/192）；⑥ 字段/枚举/常量只在 owner 章定义一次——通过（`SystemId` 数值引 R0 C-02、类型字段引 R0 C-03/TYPE 或 owner 章）；⑦ 每条新增落到结构/伪代码/参数/测试——通过；⑧ MUST 有测试 ID——通过（A-02-01…18 ↔ T-02-01…20）；⑨ 旧决策保留、改名全章替换——通过（`freq.ron`、`need[4]`、`wb_script` 保留、`Wake`→07、两个 `Receipt`）；⑩ 字数达标——通过（主文件约 17,185 中文字 ≥ 5,000）。
'''
if '## 7. R2 早期审校 P0/P1 修订记录' not in s:
    s = s.rstrip() + add
    open(p, 'w', encoding='utf-8', newline='\n').write(s)
    print('appended')
else:
    print('already appended')
