# -*- coding: utf-8 -*-
import re
p = '从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.fusion-notes.md'
s = open(p, encoding='utf-8').read()
miss = []
def rep(a, b):
    global s
    if a not in s:
        miss.append(a[:70]); return
    s = s.replace(a, b)

rep('need:Vec<[u16;5]>', 'need:Vec<[u16;4]>')
rep('旁表 `BeliefStore/Wound/Pregnancy/Inventory`；冷页 `LifeArchive`', '旁表 `BeliefStore/Wound/Pregnancy/Inventory` + 06 稀疏组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState`；冷页 `LifeArchive/CompactArchive/CreatureArchive`')
rep('统一枚举（Person/Agent 兼容层；与 04 的 11 项账本映射）', '统一枚举（Person/Agent 兼容层；与 04 的 13 列账本映射，X-01）')
rep('| 17 | `Receipt` | `wb_api`/07 | `Applied{effects,affected,hazard,weather,stale}` / `Refused{reason}` / `Duplicate(u64)` / `Undone(Tick)` | 纯类型 | 11（ops 窗口） | 间接 | R0 v0.1 |',
    '| 17 | `Receipt`（`wb_api` 命令回执） | `wb_api`/07 | `Applied{effects,affected,hazard,weather,stale}` / `Refused{reason}` / `Duplicate(u64)` / `Undone(Tick)`；**≠ 07 保管回执**（见行 50） | 纯类型 | 11（ops 窗口） | 间接 | R0 v0.1 |')
rep('| 33 | `PassGrid`/`Reach`/`Wake`/`BlockedReason`/`RouteCache`/`FlowKey`/`PathRequest` | 09 | 寻路契约；`Reach::{Found,No,Unknown}`；`Wake::Path` | 纯类型 | 不存档（路径缓存可选） | 否 | R0 v0.1 |',
    '| 33 | `PassGrid`/`Reach`/`BlockedReason`/`RouteCache`/`FlowKey`/`PathRequest` | 09 | 寻路契约；`Reach::{Found,No,Unknown}`；**`Wake` 归 07**（见行 50；09 只约定 `Wake::Path(Cell)` 触发） | 纯类型 | 不存档（路径缓存可选） | 否 | R0 v0.1 / R1 |')
rep('17（Mod 分配表）；`frequencies.ron` 入 `data_hash`', '17（Mod 分配表）；`freq.ron` 入 `data_hash`')
rep('| 43 | `ModelArtifact`/`BehaviorParams` | 05/13（待定） | 仅 I-02 方案 C 采纳时登记；权重不入档本体 | 待定 | 否 | 否 | 待定 |',
    '| 43 | `weights.ron`/`RuleDef` 权重扩展（I-02 B0） | `wb_data` | 20 章；`〔R0:C-03/CRATE-03〕`；`R0-DEC-12` | 行为权重/效用/参数表作为数据机制（离线调参→可读 RON→纯 Rust 确定性求值＋可解释理由）；无新 crate；`ModelArtifact` 不采纳 | 定义不入档 | 否（`data_hash`/`content_hash` 覆盖） | R0 v0.2 |\n'
    '| 44 | `Location::Container(ItemId)` | 07 | 〔R0:C-03/TYPE-23〕 | 容器内物品；≤2 层；`custody::transfer` 唯一写入口 | 9 | ✓ | R0 v0.2 |\n'
    '| 45 | `ItemTrack` / `ToolItem` / `EquipSlot` | 07 | 〔R0:C-03/TYPE-24〕–〔R0:C-03/TYPE-26〕 | 物品双轨 `{Bulk, Entity}`；工具别名；装备槽 | 9/7 | ✓ | R0 v0.2 |\n'
    '| 46 | `BlueprintDef` / `Stockpile`/`AcceptFilter` / `RecipeDef` / `WorkOrderDef` | 07 | 〔R0:C-03/TYPE-27〕–〔R0:C-03/TYPE-30〕 | 内容定义 + 仓储过滤；实例 `BuildSite` 在模拟 | 定义不入档；实例 11/16B/9 | ✓ | R0 v0.2 |\n'
    '| 47 | `JobStep` / `Reservation` | 07 | 〔R0:C-03/TYPE-31〕 | `JobStep` 8 变体；`RESERVE_TTL=400`，16 tick 巡检，`(owner, job_id)` 对称释放 | 11 / 9 | ✓ | R0 v0.2 |\n'
    '| 48 | `Change` / `ChunkDelta` / `EntityDelta` | 10/12 | 〔R0:C-03/TYPE-32〕、〔R0:C-03/TYPE-33〕 | 差量语义标签与编码单元；只含脏 ID；不进 `world_hash` | 否 | 否 | R0 v0.2 |\n'
    '| 49 | `TerritoryField` / `ProminenceCell` | 08 | 〔R0:C-03/TYPE-34〕 | 疆域查询派生（对应 `〔R0:C-01/W-03〕`）；`ProminenceCell` 稀疏可选（M12+） | 派生不落盘 | 否 | R0 v0.2 |\n'
    '| 50 | `Receipt`（保管回执，07 §1.2） / `Wake` | 07 | 07 §1.2 | `{op, lot, accepted, blocked, wake}`；`Wake` 归 07（X-04）；**≠ `wb_api::Receipt`** | 11 / 否 | 间接 | R1 |\n'
    '| 51 | `Persona`/`SkillSet`/`RelGraph`/`MoodState`/`MemorySlots`/`HealthState`/`CompactArchive`/`CreatureArchive` | 06 | 06 章；旁表/冷页 | 稀疏扩展组件与冷档案；`HealthState{parts:[PartHealth;4],conditions,wounds}`；`MOOD` 周期 8 | 7/8/12/14 | ✓ | R1 |\n'
    '| 52 | `SimMode` / `GroupAgent` / `ScheduledOp` | 02/03/13；06（待裁）；21/12 | 〔R0:C-03/SAVE-10〕、〔R0:C-03/SAVE-16〕 | `Loaded/Settled/Periphery/Background`（或 `Active/Integrated{last_tick}`）；统计群体（owner 待裁）；时间轮到期项 16C | 10 / 7/12 / 16C | ✓ | R0 v0.2 |')
rep('| `DECISIONS-BASELINE.md` BL-C-01/02/06/07/24、§4.1–4.10 | 逐条裁决与冻结索引（旧表与 R0 差异见 O-02-01） | 行 59–114、191–235、598–615、723–900 |',
    '| `DECISIONS-BASELINE.md` BL-C-01/02/06/07/24、§4.1–4.10 | 逐条裁决；§4 已改为 R0 索引（`R0-DEC-01`） | 行 59–114、191–235、598–615、723–900 |')
rep('| T-02-01 | crate 依赖门禁 | `cargo tree -p wb_sim` / `-p wb_script` / `-p wb_render`（CI 脚本） | 无禁用 crate（C-03/CRATE-15） | 待实现 |',
    '| T-02-01 | crate 依赖门禁 | `cargo tree -p wb_sim` / `-p wb_render` / `cargo tree --workspace`（确认全仓无 `wb_script`；CI 脚本） | 无禁用 crate、无 `wb_script`（C-03/CRATE-15；`〔R0:C-04/GATE-02〕`/`GATE-13`） | 待实现 |')
rep('| T-02-03 | 8 阶段顺序 | `wb_headless replay` 阶段 checksum/日志顺序 | 与 R0 C-02/STAGE 一致 | 待实现 |',
    '| T-02-03 | 8 阶段顺序 | `wb_headless replay` 阶段 checksum/日志顺序 | 与 `〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕` 一致 | 待实现 |')
rep('| T-02-12 | 分频注册表唯一来源 | grep 无散落 `tick % N`；`freq.ron` 与 R0 C-02/SYS 一致；相位分组布局断言 | 0 违规 | 待实现 |',
    '| T-02-12 | 分频注册表唯一来源 | grep 无散落 `tick % N`；`freq.ron` 与 `〔R0:C-02/SYS-0001〕`–`〔R0:C-02/SYS-8000〕` 一致；相位分组布局断言 | 0 违规 | 待实现 |')
rep('| T-02-18 | 内容 `validate()` 性能 | `wb_headless` 加载 600 物种/2–5 万规则的内容包 | 加载耗时入 13 预算 `[待实测]` | `[未运行]` |',
    '| T-02-18 | 内容 `validate()` 性能 | `wb_headless` 加载 600 物种/2–5 万规则的内容包 | 加载耗时入 13 预算 `[待实测]` | `[未运行]` |\n'
    '| T-02-19 | `SystemId` 总表 74 行与保留区 | `cargo test -p wb_core`：含 `SYS-008B..0094` 十行、保留区 `0x0095–0x009F`、`SCRIPT` 保留未启用；`freq.ron` 一致性（`〔R0:C-02/SYNC〕`） | 与 R0 C-02 逐行一致 | 待实现 |\n'
    '| T-02-20 | 类型登记簿补登记口径 | R2 脚本：登记簿含 `TYPE-23..34`、`Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState/SimMode/GroupAgent`、`Wake` owner=07、两个 `Receipt` 区分、`need:[u16;4]`、`Ledger` 13 列 | 全部通过 | 待实现 |')
s = s.replace('frequencies.ron', 'freq.ron')
rep('### E.1 `freq.ron` 节选（逻辑路径 `wb_data/freq.ron`；完整表由 R0 C-02/SYS 生成）',
    '### E.1 `freq.ron` 节选（逻辑路径 `wb_data/freq.ron`；完整表由 `〔R0:C-02/SYS-0001〕`–`〔R0:C-02/SYS-8000〕` 生成）')
rep('### E.2 `CommandBatch` 与 `StateHash` 伪代码（契约示意；字段以 R0 C-03/TYPE-15/16/17 为准）',
    '### E.2 `CommandBatch` 与 `StateHash` 伪代码（契约示意；字段以 `〔R0:C-03/TYPE-15〕`、`〔R0:C-03/TYPE-16〕`、`〔R0:C-03/TYPE-17〕` 为准）')
# wrap remaining R0 C-xx tokens in fusion notes
s = re.sub(r'R0 (C-\d\d/[A-Z0-9]+(?:/[A-Z0-9-]+)?)', lambda m: '〔R0:%s〕' % m.group(1), s)
# fix known ranges
s = s.replace('〔R0:C-01/H-01..H-12〕', '〔R0:C-01/H-01〕–〔R0:C-01/H-12〕')
s = s.replace('〔R0:C-03/TYPE-01..22〕', '〔R0:C-03/TYPE-01〕–〔R0:C-03/TYPE-22〕')
s = s.replace('〔R0:C-02/SYS-*〕', '〔R0:C-02/SYS-0001〕–〔R0:C-02/SYS-8000〕')
s = s.replace('〔R0:C-03/SAVE-*〕', '〔R0:C-03/SAVE-00〕–〔R0:C-03/SAVE-22〕')
s = s.replace('``〔R0:', '`〔R0:').replace('〕``', '〕`')
open(p, 'w', encoding='utf-8', newline='\n').write(s)
print('MISS', len(miss))
for m in miss: print(' -', m.encode('utf-8', 'replace').decode('utf-8'))
r0 = open('synthesis/blueprint/CONTRACTS-R0.md', encoding='utf-8').read()
toks = sorted(set(re.findall(r'〔R0:([^〕]+)〕', s)))
bad = [t for t in toks if t not in r0]
print('tokens', len(toks), 'bad', bad)
print('cjk', len(re.findall(r'[\u4e00-\u9fff]', s)))
