# 分册 R0 v0.2 修订复检（spot-check）：第 01/03/04/05/06/07 册

- 审校对象：`synthesis/volumes/01-overview-reference-architecture.md`、`03-time-entities-ai-pathfinding.md`、`04-macro-civilization-economy-ecology-narrative.md`（含 `…appendix.md`）、`05-architecture-performance-gpu.md`、`06-data-save-modding-reverse-engineering.md`、`07-engineering-pitfalls-project-matrix.md`（02 册仍在修订，跳过）。
- 权威对照：`synthesis/blueprint/CONTRACTS-R0.md` v0.2（880 行，19:11 终稿）、`SHARED_CONTEXT.md` §9（M-01/M-02）、`synthesis/qa/volumes-review-round1.md`（VR-01…VR-25）。
- 性质：只读快速复检（spot-check），未改动任何分册；本报告 + SUMMARY + `INBOX.md` 追加 1 条为唯一写入。
- 日期：2026-12-17。

---

## 0. 总览表

> 判定口径：PASS＝该项无残留（可含已标 deprecated 的历史对照或 P2 备注）；PARTIAL＝存在需回改的残留但非系统性；FAIL＝成片残留。残留数＝需回改条目数（P1 / P2）。

| 册 | 1 旧预算数字 | 2 时间轮 | 3 SystemId | 4 crate 表 | 5 存档段 | 6 16 B/元素层 | 7 口径 | 8 R0 引用/EXTRA_INDEX/notes | 9 锚点/数字抽查 | 残留数 | 结论 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 01 | **FAIL**（L506 旧九行表未标 deprecated；L505 旧 PathQueue 措辞） | PASS（4096；无 1024 桶） | PASS | PASS（13 active + 1 reserved） | PASS | PASS（12 字段零填充、ElemChunk 4 B/格） | PASS（L656 有 1 处旧闸门措辞，P2） | PASS（88 处 `〔R0:…〕`；已登记） | PASS（powdertoy/thrive 锚点已修） | **4**（1 P1 + 3 P2） | **PARTIAL** |
| 03 | PASS | PASS（4096 桶，§1.5 冻结） | PASS（含 PATH_TIE/RELATION/MOOD/REPRO；无自造名） | PASS（13 active + 1 reserved） | PASS（SAVE-07…21 行号引用） | PASS | PASS（M-01 仅容量未复述门槛，P2 备注） | PASS（160 处；已登记） | PASS（锚点准确；多处 basename 缩写，P2） | 0 P0/P1（2 条 P2 备注） | **PASS** |
| 04（含附录） | PASS | PASS（4096 桶） | PASS（含新 10 个中 8 个；BATTLE 注明已拆） | PASS（13 active + 1 reserved） | PASS（段 0–22，23–28 标作废） | PASS | PASS（M-01 全文完整；L637 残留“抽象乡民”1 处，P2） | PASS（102+14 处；已登记） | PASS（锚点 173 条仅 1 条报告路径不在 repos，属正常） | **1**（P2） | **PASS** |
| 05 | PASS | PASS（4096 桶；无 1024） | PASS（含 10 个新名与 74 行） | PASS（13 active + 1 reserved） | PASS（16C 重建） | PASS（12 字段/位域/ElemChunk 全部按 R0） | PASS（L313 月结 40 刻，未明写“月=40 账期月”，P2 备注） | PASS（111 处；已登记） | PASS（`SYS-ALIAS` 写法 P2，应为 `C-02/ALIAS`） | **1**（P2） | **PASS** |
| 06 | PASS | PASS（4096 桶） | PASS（引全表 74 行；未逐列新 10 名，P2 备注） | PASS（13 active + 1 reserved） | PASS（§3.3 全表按 R0 0–22 重写，旧 20–28 标作废） | PASS（引用 18A–D/18C） | PASS | PASS（136 处；已登记） | PASS（锚点多处 basename 缩写，P2） | 0 P0/P1（2 条 P2 备注） | **PASS** |
| 07 | PASS | PASS（4096 桶） | PASS（全表引用；旧名仅别名） | PASS（13 active + 1 reserved） | PASS（SAVE 行号） | PASS（12 字段、无 present、无填充） | PASS（历法/人口/L1/M-01 备注/I 状态均对） | PASS（104 处；已登记） | PASS（250 条 repo 锚点精确命中 250） | 0 | **PASS** |

**汇总**：6 册中 5 册（03/04/05/06/07）可判 PASS（仅 P2 级文字备注）；**01 册为 PARTIAL**，有 1 条 P1 残留（L506 旧 PB 九行预算表未标 deprecated，且与本册 §3.3 L354“本册不再复述旧分配”自相矛盾）＋3 条 P2。全部 P0/P1 旧口径（planning 1.00=0.30+0.70、4.5–4.6、时间轮 1024、9 阶段、wb_script active、20–28 段、mods=段 12、11 字段/rsv/flags 火冰位/ElemChunk 8 B、BATTLE 单号、wb_engine/wb_replay/wb_testkit）在 6 册中**除 01 L506 外均已清除**，且绝大多数旧数只在“已 deprecated 历史对照”语境出现。

---

## 1. 逐册残留清单

### 01-overview-reference-architecture.md（PARTIAL；残留 4 条：1 P1 + 3 P2）

| # | 位置 | 旧文（摘录） | 应改为 | 级别 |
|---|---|---|---|---|
| 01-1 | `01-…md:506` | “**性能预算（默认档，`PERF_BUDGET.md` §3.3/§3.7）**：…阶段 2a 环境 0.30 ms…＋阶段 2b 元素层 0.50–0.60 ms（新增，待 R1 裁决，会使总预算到 4.5–4.6 ms）；感知 1.00 ms、规划 0.80 ms、裁决 0.25 ms、提交 0.60 ms、周期 0.40 ms、事件 0.20 ms、发布 0.40 ms；…” | 改为 R0 C-04 常规/峰值两列（与 §3.3 表一致）：2a 0.30/0.60、2b 0.25/0.50（合计 0.55/1.10）、3 Perception 0.40/0.70、4 Planning 0.50/0.80（4u 0.20/0.30＋4p 0.30/0.50）、5 Adjudicate 0.15/0.25、6 Move 0.25/0.40、7 Cycle 0.20/0.30、8 Event 0.10/0.15、Publish 0.15/0.25；常规 2.32/峰值 4.00 ms；删除“待 R1 裁决/4.5–4.6”；旧九行仅可作“已 deprecated”一句带过（或直接删） | **P1** |
| 01-2 | `01-…md:505` | “共享目标流场（`PathQueue` 1 ms/tick 预算，D-06）” | 改为“`PathQueue` 1.0 ms/tick P95 为峰值上限/硬守卫（常规 0.20–0.40 ms 摊销，`GATE-08`）” | P2 |
| 01-3 | `01-…md:656` | “**范围闸门**：V0 前禁止扩内容（R-03）；`I-01/I-02/I-03` 未过辩论与裁决前不得进入主路径（§8）。” | I-01/I-02/I-03 已裁决（B / B0 / B 分阶段）；改为“已裁决采纳的路线（I-01 B、I-02 B0、I-03 分阶段 B）按 §8 执行；其 deferred/rejected 子项（C-lite、B1/C、P2/P3、WASM 运行时）重访前不得进入主路径” | P2 |
| 01-4 | `01-…md:36` | “`state[1:0]` 火/冰、`state[7:4]=stage`” | 按 R0 `C-01/STATE-01..03`：`state[1:0]` 火、`state[3:2]` 冰、`state[7:4]=stage`（L165/L996 已写对，仅此处措辞） | P2 |

备注（不计残留）：① L485/L1076 内容档只列 C0/C1/C2 容量（40/150/300 物种、1k/5k/10k 规则），未复述 M-01 门槛 40→≥120→300–500 与规则 20k–50k；② 锚点 `06-rim-rs:sim/save.rs:8-10`、`:92-100` 为缩写路径（实为 `crates/rimworld_sim/src/sim/save.rs`）；③ L354/L1048 的旧九行/旧口径已正确标 deprecated。

### 03-time-entities-ai-pathfinding.md（PASS；0 P0/P1）

- 旧预算数字：全部为 v0.2 口径（§1.3 表 0.02/0.05…0.10/0.15＋Publish 0.15/0.25；常规 2.32/峰值 4.00）；旧口径仅出现在 L892/L903“已废弃/不得再引”句中。
- 时间轮：§1.5 L153–158 `WHEEL_BUCKETS = 4096`（覆盖 10.24 年）、16C `ScheduledOp` 重建；无 1024 桶。
- SystemId：只引 R0 常量（`PATH_TIE` 0x008E 等），BATTLE 仅注明已拆；无自造名。
- crate：13 active＋1 reserved（L285）。
- 存档段：SAVE-07/08/09/10/11/12/14/16/18/20/21 行号引用；无旧段号。
- 16 B/元素层：L51/L283 与 R0 一致（12 字段、`state` 位、`ElemChunk` 4 B/格＋瞬态 `moved`）。
- 口径：历法/人口/L1/I-01 B / I-02 B0 均正确。
- R0 引用 160 处，行号可解析（脚本核验 0 未知）。
- P2 备注：① L894 “C2（300+/10,000+）”可补 M-01 门槛（40→≥120→300–500）与规则 20k–50k；② 锚点大量使用 basename 缩写（如 `20-powder-toy:STKM.cpp:527-1262` 实为 `src/simulation/elements/STKM.cpp`、`15-ss14-docs:prediction-guide.md`、`09-goblin-camp:NPC.cpp`），行号经抽检均在文件范围内，`check-anchors` 若按精确路径会报 warning。

### 04-macro-civilization-economy-ecology-narrative.md + appendix（PASS；残留 1 条 P2）

| # | 位置 | 旧文 | 应改为 | 级别 |
|---|---|---|---|---|
| 04-1 | `04-…md:637` | “抽象乡民的迁徙只改聚落 `Demography` 与抽样迁移事件。” | 改为“统计群体（单位）的迁徙只改聚落 `Demography` 与抽样迁移事件（压力档抽象人口同理，HUD 显式标注）”——与 L70/L1327“不再用抽象乡民指代默认档”一致 | P2 |

- 其余全部 PASS：预算两列（L131 唯一口径，旧九行已标 deprecated；附录 L197/L264 正确）；时间轮 4096；SystemId 列 33 个 R0 常量并注明 BATTLE 已拆；crate 13 active＋1 reserved（L93，`wb_narrative` 依赖 core+api+save）；存档段（附录 L137 全表按 R0，23–28 标作废）；M-01/M-02 全文完整（L53/L70/L729/L736/L870/附录 L185/L303）；历法/L1/I 状态正确。
- R0 引用 102 处（附录 14 处）；锚点 173+134 条，仅 `37-procgen-links:external/_extracted/50.md` 属报告路径（实际在 `reports/37-procgen-links/external/_extracted/50.md`，存在）。
- P2 备注：附录 L463 锚点写成 `37-procgen-links:reports/37-procgen-links/...`（双重前缀，可简化为 `reports/37-procgen-links/...`）。

### 05-architecture-performance-gpu.md（PASS；残留 1 条 P2）

| # | 位置 | 旧文 | 应改为 | 级别 |
|---|---|---|---|---|
| 05-1 | `05-…md:120` | “旧名映射见 〔R0:C-02/SYS-ALIAS〕” | 应为 〔R0:C-02/ALIAS〕（R0 §2.2.1 行号前缀为 `C-02/ALIAS`；`SYS-ALIAS` 非 R0 行名） | P2 |

- 其余 PASS：预算两列（L167/L443/L836/L908–909，旧九行/planning 1.00/commit 0.60/cycles 0.40 仅在“deprecated 历史对照”）；时间轮 4096（L390–403）；SystemId 74 行＋新 10 名＋SCRIPT 保留（L120）；crate 表 13 active＋1 reserved（L197–212）；16 B 字段逐偏移正确、`ElemChunk` 4 B/格＋`moved` 128 B、`EcoDynamic` 2 B＋可选 `aux`（L116）；L480 已改 16 KiB/块（Round 1 VR-13 修复）；L653/GATE-03 L1 口径正确。
- R0 引用 111 处。
- P2 备注：L313 “月结可按 `slot = hash(region_id) % 40` 摊到 40 刻”未明写“月=40 tick（账期月，非季节细分）”，建议补半句。

### 06-data-save-modding-reverse-engineering.md（PASS；0 残留）

- 预算（L670/L1087 均按 R0-DEC-09；旧 PB 九行标作废）；时间轮 4096（L1087）；SystemId 引总表 74 行 `C-02/SYS-0001…0094`、Mod 分配段 17、`SYS-0004 SCRIPT` 保留；crate 13 active＋1 reserved（L92–102）；存档 §3.3 全表 0–22 按 R0 重写并明示“不是独立权威”（L259）、`mods` 段 17“取代旧段 12 mods”、O-06-1 已关闭（L1100）；I-01/I-02/I-03/WASM deferred 均正确（L49/L73/L541）；L1 口径正确（L61/L82）。
- R0 引用 136 处。
- P2 备注：① 未逐名列出 v0.2 新补 10 个 SystemId（只引全表与 `SYS-0004`，不冲突；R2 如需可补一行）；② 锚点多用 basename 缩写（`33-zhulu-rebuild:ZhuluSaveCore.cs` 等，约 51 条非精确路径，行号抽检有效）。

### 07-engineering-pitfalls-project-matrix.md（PASS；0 残留）

- 全部 9 项 PASS：预算（L43/L403/L1056，旧九行仅 deprecated；GAP-P15/P18 编号已改对）；时间轮 4096；SystemId（L7/L155/L1214，旧名仅作别名）；crate（L104–164，13 active＋1 reserved，无 wb_engine/wb_replay/wb_testkit）；存档段（SAVE-00..22）；16 B 注册表（L129 12 字段、`state[7:4]=stage`、`flags` 不含火冰、`ElemChunk` 无 `present`）；历法/人口/L1/M-01 备注/I 状态（L7/L301–312/L1214/L1221）；R0 引用 104 处；锚点 250 条 repo 锚点精确解析 250/250（powdertoy 692–702 已修、thrive 路径完整）。

---

## 2. 建议

1. **可进入卷审 Round 2 的条件**：03/04/05/06/07 五册可直接进入 Round 2（各自只有 P2 级文字备注，不阻塞）。**01 册打回作者修 4 行**（L506 必改 P1；L505、L656、L36 建议同批修），改动局部、无跨册影响，修完重跑一次本报告 §3 命令即可放行；建议与 Round 2 并行、不单独阻塞整波。
2. **打回清单（仅 01 作者）**：
   - `01-…md:506`：删除/重写旧 PB §3.3 九行预算表为 R0 C-04 常规/峰值两列（见 §1 表 01-1）。
   - `01-…md:505`：`PathQueue` 1 ms/tick 标注“峰值上限/硬守卫、常规 0.20–0.40 摊销”。
   - `01-…md:656`：I-01/I-02/I-03 闸门措辞按已裁决状态更新。
   - `01-…md:36`：`state` 位域补 `state[3:2]` 冰。
3. **可选 P2 顺手修**（不阻塞 Round 2）：04 L637“抽象乡民”；05 L120 `SYS-ALIAS`→`ALIAS`；05 L313 补“月=40 账期月”；01/03 补 M-01 门槛与 20k–50k 规则一行；01 `06-rim-rs:sim/save.rs` 补全 `crates/rimworld_sim/src/sim/`；03/06 锚点缩写若 `check-anchors` 报 warning 可按需补全。
4. **已核实无问题（供 Round 2 直接跳过）**：六册均无 `planning 1.00`/`0.30+0.70`/`4.5–4.6`/旧九行/`1024 桶`/`9 阶段`/`wb_engine`/`wb_replay`/`wb_testkit`/`wb_script active`/`20–28 段`/`mods=段12`/`11 字段`/`rsv`/`flags 火冰位`/`ElemChunk 8 B`/`BATTLE 单号` 等旧口径的未标 deprecated 残留（唯一例外 01 L506）；`〔R0:…〕` 行号引用 0 未知 ID；EXTRA_INDEX 已登记 01–04 主文（第 22–25 行）及全部 14 篇 Note；notes tree/format verify 均 ok。
5. **INBOX**：已按“发现 P0/P1 残留追加 1 条”要求，在 `synthesis/blueprint/INBOX.md` 末尾追加 `from=volumes-spotcheck` 条目（01 L506 P1 + 3 P2）。

---

## 3. 复核命令摘要

```bash
# 1) 旧预算/时间轮/9 阶段/SystemId/crate/存档段/16B 残留 grep（6 册 + 04 附录）
cd "E:/新worldbox项目调查/参考项目/synthesis/volumes"
F="01-overview-reference-architecture.md 03-time-entities-ai-pathfinding.md \
   04-macro-civilization-economy-ecology-narrative.md \
   04-macro-civilization-economy-ecology-narrative.appendix.md \
   05-architecture-performance-gpu.md 06-data-save-modding-reverse-engineering.md \
   07-engineering-pitfalls-project-matrix.md"
grep -nE 'planning[^0-9]{0,6}1\.00|0\.30 ?\+ ?0\.70|4\.5[–-]4\.6|1024 ?桶|1024 ?bucket|9 ?阶段|九行|wb_engine|wb_replay|wb_testkit|20[–-]28|mods ?= ?段 ?12|11 ?字段|rsv|ElemChunk.*8 ?B|present|temp_idx|SystemId::(WorldGen|Elem|BATTLE|LIFE|Rule)' $F
# → 仅命中 01:354（deprecated 对照）、01:506（未标 deprecated = 残留）、04:131/03:892/05:167/07:403（均 deprecated 语境）

# 2) 〔R0:…〕引用计数 + 行号可解析（Python，避免 grep 多字节漏计）
python - <<'PY'
import re
r0=open("synthesis/blueprint/CONTRACTS-R0.md",encoding="utf-8").read()
for fn in ["01-overview-reference-architecture.md","03-time-entities-ai-pathfinding.md","04-macro-civilization-economy-ecology-narrative.md","04-macro-civilization-economy-ecology-narrative.appendix.md","05-architecture-performance-gpu.md","06-data-save-modding-reverse-engineering.md","07-engineering-pitfalls-project-matrix.md"]:
    t=open("synthesis/volumes/"+fn,encoding="utf-8").read()
    print(fn, "refs=", len(re.findall(r'〔R0:[^〕]*〕', t)))
PY
# → 01=88, 03=160, 04=102(+附录14), 05=111, 06=136, 07=104；显式行 ID（SYS/SAVE/STG/GATE/TYPE/CRATE/BUD/DEG/MEM/H/W/K…）0 未知（唯一近似写法 05:120 `SYS-ALIAS`）

# 3) 锚点解析（Python：抽取 project:path:line，核对 repos/<id>/<path> 存在与行号上界）
# → 01: 35 条 3 条为缩写路径（sim/save.rs×2、修订记录中旧路径）；03: 179 条 118 条为 basename 缩写；
#    04: 173 条 1 条为 reports/ 路径；附录: 134 条 2 条（reports/ 路径与含空格路径）；05: 103 条 1 条缩写；
#    06: 127 条 51 条缩写；07: 250 条 0 缺失（精确命中 250/250）

# 4) EXTRA_INDEX 登记 + notes verify
grep -nE '^- synthesis/volumes/0[1-7]-.*第 0[1-7] 册$' synthesis/volumes/EXTRA_INDEX.md
# → 第 22–25 行登记 01/02/03/04 主文；04 附录第 13 行；14 篇 Note 均已登记
AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
# → ok: 14 note(s) tree and relative links verified
AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
# → ok: 14 note(s) verified

# 5) 锚点内容抽检（10+ 条，均通过）
# 01-ashfolk simulation.ts:45-46（MAXIMUM_REAL_SECONDS/MAXIMUM_TICKS_PER_ADVANCE）
# 06-rim-rs Cargo.toml:9-14（[dependencies]）；07-keeperrl time_queue.h:49-74；monster_ai.cpp:1085-1101（ByCollective）
# 23-thrive MichePopulation.cs:399-447、GenerateMiche.cs:43-73、AutoEvoRun.cs:53-60（XoShiRo256starstar）
# 16-veloren common/src/astar.rs:53；20-powder-toy Simulation.h:38（class Parts）、Simulation.cpp:692-702（new char[XRES*YRES] 在 700 行）、Snapshot.cpp:3-45
# 25-fantasy-map-generator meanings.ts:163-196（seededRandom）；13-widelands cmd_queue.cc:73-129；28-cultivation-world-sim static/config.yml:147-175
# 03-worlds Decisions/Decision Generation/ModDecision.cs:191-294；09-goblin-camp Source/Entity/NPC.cpp:655-1654；13-widelands bob.h:77-211
```

> 完。结论：**5/6 册 PASS，01 册 PARTIAL（仅 L506 一处 P1 残留 + 3 处 P2）**；打回 01 作者修 4 行后可整体进入卷审 Round 2。
