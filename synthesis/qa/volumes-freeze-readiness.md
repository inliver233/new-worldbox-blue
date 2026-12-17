# 分册冻结就绪检查（volumes-freeze-readiness）

- 日期：2026-12-18｜任务：`fix-volumes-final` 自查｜依据：`volumes-final-signoff.md` §4.3、`CONTRACTS-R0.md` v0.3.1、`fix-volumes-final-log.md`。
- 对象：`synthesis/volumes/01…07*.md`（04 附录单列）、`EXTRA_INDEX.md`、`synthesis/volumes/notes/`（14 篇）。
- 结论：**残留 P1 = 0；七册 + 04 附录 + EXTRA_INDEX 可冻结**（严格口径；无需 R2-04 豁免）。所有非零命中均为否定句/作废更正注/别名注/照抄 R0 GATE-03 原文/sim-core 专属 EV-P 语境/历史句，逐条列于 §3。

---

## §1 全量 grep 计数（行级正则命中数；2026-12-18 修复后实测）

| 扫描项（应改为 / 口径） | 01 | 02 | 03 | 04 | 04 附录 | 05 | 06 | 07 | EXTRA_INDEX | 结论 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `96 B/chunk`（应 768 B/chunk） | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 05:499/877/934 全为“旧 96 B 口径作废/更正”说明 → 可容忍 |
| `\bctr\b`（应 `salt` 固定标签） | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0） |
| `CommandKind{Player,Mod,Narrative,Net}` 旧枚举 | 1 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 01:431、05:189/313/761 全为禁止句（“不得再用/不得用”） → 可容忍 |
| `Issuer::Host` | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 05:189 为禁止句（“不得新增 `Issuer::Host`”） → 可容忍 |
| `每 50 tick world_hash`（应 StateHash@50 / world_hash@400） | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 05:665/777/845 照抄 R0 L747 GATE-03 原文（`world_hash`/`StateHash` 并列） → 可容忍；05:679 已改（0 命中） |
| `H=50` / `H = 50` | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 06:512 已注明“＝`StateHash` 间隔” → 可容忍（已按 F-20 注明） |
| `3×2048²` / `3×2048` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0） |
| `planning 1.00`（旧预算） | 0 | 0 | 0 | 1 | 0 | 2 | 0 | 0 | 0 | 04:131、05:167/923 全在 deprecated 注 → 可容忍 |
| `1024 桶`（时间轮旧口径） | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 02:39 “1024 桶口径作废”注；02:1078 Widelands 直方图（非时间轮） → 可容忍 |
| `〔R0-DEC` 缺 `R0:` 前缀 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0；12 处已补） |
| `STAGE-2B` 非 R0 行号 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0；02:695 已改 `C-04/STG-2B`） |
| `price_q12` / `ema_price_q12` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0；04 已改 `Price(i64)`） |
| `owner 06/16`（`06/16` 文本） | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 全为假阳性：01:1183 专题 `06/16/20`、07:27/45 项目编号 `06/16`；06 真正 owner 已改 06/22（`owner 06/16` 0 命中） |
| `F-06`/`F-07` 混入 `〔R0:…〕` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0；6 处已移出并标 `CONFLICT_ADJUDICATION §F`） |
| `L1/L2/L3` 未加别名注 | 2 | 4 | 1 | 1 | 0 | 4 | 2 | 3 | 2 | 全部为别名注/引用列表：01:38/785、02:26/177/1010/1026、03:199、04:126、05:7/659/669/1022、06:49/1131、07:7/297/1242、EXTRA_INDEX:4/16 描述 → 可容忍 |
| `EV-P01…P16`（旧全集口径） | 2 | 1 | 0 | 1 | 0 | 2 | 0 | 1 | 0 | 全部为 sim-core 专属语境：01:1197/1199、02:945、04:1290、05:5/862、07:43 → 可容忍 |
| render-demo/script-bench 过期状态（尚未/为空/不存在/未出数） | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0） |
| `R0 v0.2` / `CONTRACTS-R0 v0.2` 现行引用 | 6 | 3 | 0 | 4 | 1 | 1 | 0 | 0 | 0 | 全部为历史句（“v0.2 补登”“已由 R0 v0.2 关闭”“v0.2 冻结”“R0 v0.2→v0.3.1”“deprecated（R0 v0.2/v0.3/v0.3.1）”） → 可容忍 |
| `PERF_BUDGET v1.0` / `evidence-ledger v1.1` 现行引用 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | PASS（全 0） |

> 注：04 主册与 04 附录分列；`owner 06/16` 与 `06/16` 项目编号在 `07:27/45` 为“项目 06/16”的假阳性，非 owner 字段。

---

## §2 关键 P1 关闭复核（逐项 grep）

| 检查项 | 结果 | 证据（现盘） |
|---|---|---|
| 05 `world_hash` 采样 | PASS | 05:679 `StateHash` 每 50 tick 或批次后；全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图（1024²≈23.2 ms、2048²≈93.7 ms，不计入 GATE-09 P99）；05:376 `HASH`（`StateHash` 50 tick / `world_hash` 400） |
| 04 `Price(i64)` | PASS | 04:566 `pub struct Price(pub i64)`；04:567 `price: Price, ema_price: Price`；04:584 `fn price_change_q12(cur: Price, …) -> (Price, u16)`；04:1268 `Price(i64)` 升；`price_q12` 0 命中 |
| 02/03 `INTEGRATE` 默认关 + fallback | PASS | 02:170/612、03:138 均含“默认关闭（`enabled=false`）/仅 DA-11 严格等价通过后启用/未通过 fallback=`DeferredSettlement`（同函数固定工作量分帧）”并引 `C-02/SYS-0018、C-04/GATE-04` |
| 06 `SAVE-08` owner | PASS | 06:272 `owner 06/22` |
| 06 `INV-09` 全零规范化 | PASS | 06:194 覆盖表新增行（暖层/元素层全零块按未分配处理或阶段 8 确定性压实；`SPARE4/SPARE7` 恒 0；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`；引 `C-01/INV-09`） |
| 01 版本/实测状态 | PASS | 01:9/34/158/266/321/335/506/758/1012/1035/1037/1050/1075/1081/1095/1134–1136/1144/1199 统一 v0.3.1/PB v1.1/ledger v1.2（EV-P01…P35）；01:39/620/1039/1076/1144 render-demo EV-P17–P24、script-bench EV-P25–P28 已实测登记（`[原型未迁移]`），仅 `wb_headless bench`/GAP-P18 待实测 |
| 07 实测状态 | PASS | 07:405/1050/1065/1125/1194/1221 同步 EV-P17–P28 已实测登记；仅 `wb_headless bench`/GAP-P18、B10/B11/集显/端到端呈现/UI 中文/真实阴影待实测；Q-09 标题/内容按 M-01 同步 |
| 04 `Background/Periphery` | PASS | 04:791 “仅对 `Background/Periphery` 持久分区（非“离屏”相机语义；〔R0:C-02/SYS-0076〕）” |
| `DetL1–3` 别名注 | PASS | 01:38/785；02:26/177/183–185；03:199；04:57/126；05:7/659/669；06:49/82；07:7/42/297/301–303 |
| 02 `STAGE-2B` / `R0-DEC` 前缀 | PASS | 02:695 `〔R0:C-02/STAGE-02、C-04/STG-2B〕`；02/03 共 12 处 `〔R0:R0-DEC-…〕`；`〔R0-DEC` 0 命中 |
| 04 附录锚点计数 | PASS | 附录:333 “合计 155 条”，与附录:510 与 EXTRA_INDEX:13 一致 |
| 04 附录 `F-06/F-07` 移出 R0 括号 | PASS | 附录:137/289/296 与主册 1208/1326/1327 均改括号外 `（CONFLICT_ADJUDICATION §F/F-06|F-07）` |
| EXTRA_INDEX 描述 | PASS | EXTRA_INDEX:11 “13 active crate + 1 reserved（`wb_script` 不创建）”；L19 “13 active + 1 reserved crate 依赖图与 profile” |

---

## §3 非零命中逐条解释（全部可容忍）

- **05 `96 B/chunk` ×3**：05:499/877/934 均写“更正 PB/13 旧 96 B/chunk 口径 / 旧 96 B 口径作废 / PB §3.1 待同步”，非有效口径。
- **01:431、05:189/313/761 `CommandKind{Player,Mod,Narrative,Net}`**：均为禁止句（“不得再用…复制来源”），说明现行 `Issuer` 承载来源。
- **05:189 `Issuer::Host`**：禁止句（“不得新增 `Issuer::Host`——会话控制命令由 `Issuer::Player(host_peer)` 产生并广播”）。
- **05:665/777/845 每 50 tick `world_hash`/`StateHash`**：照抄 R0 L747 GATE-03 原文（`DetL1` 每 50 tick `world_hash`/`StateHash` 逐字节一致），signoff §1.3 明示可容忍；05:679 独立采样行已按 R0 L253/L545 改写。
- **06:512 `H=50`**：已注明“＝`StateHash` 间隔”（F-20 要求）。
- **04:131、05:167/923 `planning 1.00`**：均为 deprecated 历史对照注。
- **02:39/1078 `1024 桶`**：02:39 为“1024 桶口径作废”注；02:1078 为 Widelands 直方图算法（非时间轮）。
- **01:1183、07:27/45 `06/16`**：专题编号/项目编号假阳性，非 `SAVE-08 owner`。
- **`L1/L2/L3` 非零**：均为“旧称 L1/L2/L3 仅作别名”注、引用列表或 EXTRA_INDEX 描述；确定性分级正文均写 `DetL1/DetL2/DetL3`。
- **`EV-P01…P16` 非零**：均为 sim-core 专属分组（01:1197/1199 附录 D、02:945 GAP-P15 行、04:1290 单步合计行、05:5/862 sim-core 分组、07:43 sim-core 数字），并与“全套 EV-P01…P35 / ledger v1.2”并注。
- **`R0 v0.2` / `CONTRACTS-R0 v0.2` 非零**：01:333（v0.2 补登）、01:506（deprecated R0 v0.2/v0.3/v0.3.1）、01:1037/1081/1134/1144（R0 v0.2→v0.3.1 / v0.2/v0.3.1 重分配）、02:39（v0.2 冻结）、02:952/1013（R0 v0.2 已解决/已关闭原开放项）、04:34/258（已由 R0 v0.2 关闭）、04:1320/1395（v0.2→v0.3.1）、04 附录:270（v0.2→v0.3.1）、05:120（v0.2 补登）——均为历史事实或版本演进表述，保留原义。

---

## §4 notes verify（实跑）

```text
AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
→ ok: 14 note(s) tree and relative links verified   (exit 0)
AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
→ ok: 14 note(s) verified                           (exit 0)
```

- 14 篇 Note 文件全部存在（01/02/03/04/05/06/07 各 2 篇）；12 篇做了版本/状态/DetL/StateHash/Price(i64)/术语同步，2 篇无需改。

---

## §5 冻结判定

| 册 | 残留 P1 | 残留 P2（有效） | 可冻结 |
|---|---:|---:|---|
| 01 总论与参考架构 | 0 | 0 | 是 |
| 02 网格·物理·气候 | 0 | 0 | 是 |
| 03 时间·实体·AI·寻路 | 0 | 0 | 是 |
| 04 宏观·文明·经济·生态·叙事（+附录） | 0 | 0 | 是 |
| 05 架构·性能·并发·GPU | 0 | 0 | 是 |
| 06 数据·存档·Mod·工具链·逆向 | 0 | 0 | 是 |
| 07 工程化·避坑·项目矩阵 | 0 | 0 | 是 |

- 七册 + 04 附录 + EXTRA_INDEX 均满足严格口径（P1=0；P2 有效项=0；notes verify 通过；每册附修订记录行）。**建议主进程直接冻结，无需启用 R2-04 豁免。**
- 冻结后如再发现与 R0 冲突，按 signoff §4.2 约定以 `CONTRACTS-R0.md` v0.3.1 为准走 `[CONTRACT-CHANGE]`，不回写分册。
