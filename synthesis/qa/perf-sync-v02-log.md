# 性能/证据台账 R0 v0.2 同步日志（perf-sync-v02-log）

- 日期：2026-12-18（任务派发于 2026-12-17 晚）｜执行：证据/预算台账维护子进程
- 任务：把已落地的原型实测（render-demo / script-bench / content-schema / pixelfx）与 R0 v0.2 契约同步进 `PERF_BUDGET.md`、`prototype-results.md`、`evidence-ledger.md` 及各自 SUMMARY；不改 `CONTRACTS-R0.md` / `SHARED_CONTEXT.md`；冲突写 INBOX。
- 权威快照：`CONTRACTS-R0.md` **v0.2**（HEAD `d84c175`，19:10:37）§4.2/§4.2.1（L628–L655）、§4.3 BUD-*（L672–L690）、§4.4 MEM-*（L691–L707）、§4.5 RENDER-*（L708–L718）、§4.6 GATE-*（L719–L740）、§5 引用/禁止（L755–L760）、变更记录（L814–L835）。

## 一、重要前置发现：R0 v0.2 预算数值在 commit d84c175 被回退（影响同步口径）

- 任务书给出的期望值（“2b 0.50 纳入 2a+2b 0.80；planning 1.00 = 4u 0.30 + 4p 0.70；PathQueue 1.0 ms 硬守卫、典型 0.70”）对应 `CONTRACTS-R0.md` **v0.1/前一次提交 20a9d4d** 的数值口径；当前 HEAD `d84c175`（19:10:37）的 `CONTRACTS-R0.md` 已改为：
  - 1024² 峰值：Command 0.05；2a 0.60 + 2b 0.50 = **1.10**；Perception 0.70；Planning **0.80 = 4u 0.30 + 4p 0.50**（常规 0.50 = 0.20+0.30）；Adjudicate 0.25；Move 0.40；Cycle 0.30；Event 0.15；Publish 0.25；合计 **4.00**；常规 2.32；512² 2.00；2048² 8.00。
  - PathQueue：**1.0 ms/tick P95 为峰值上限/硬守卫**；常规 0.20–0.40 ms 摊销；规划内峰值子预算 0.50。
  - `CONTRACTS-R0.md:650-655,757,829` 明确写：v0.1 的“planning 1.00=0.30+0.70”已被取代，禁止带回；R0 v0.2 §4.2.1 与 R0 变更记录（L829–L830）一致。
- 处置：按“R0 是唯一权威、只引用不改”原则，`PERF_BUDGET.md` v1.1 §3.3–§3.7 与 `evidence-ledger.md` v1.2 §8.5 C2 一律按**当前 HEAD 的 R0 表行**引用（不抄数字）；旧 9 步数值（含 0.30/0.50–0.60/1.00/0.80/…、4.5–4.6 ms）与 v0.1 的 1.00=0.30+0.70 全部标 `deprecated (R0 v0.2)`。未改 `CONTRACTS-R0.md`。
- 已写 INBOX：请主进程确认 R0 当前口径，并让 R2 回改 `synthesis/qa/theme-11-fix-log.md`、专题 11、13 章、INBOX 中 19:09 条按旧版 R0 写的 planning 1.00=0.30+0.70；`CONTRACTS-R0-SUMMARY.md` 仍是 v0.1 数字（未在本次可写范围）。

## 二、改动清单（文件 / 节 / 改了什么 / 依据）

### 1. `synthesis/blueprint/prototype-results.md`（追加式；未改他人小节）
| 节 | 改动 | 依据 |
|---|---|---|
| 第 5 节 `## pixelfx 像素特效库实测（2026-12-17）`（新增，L330–L395） | 新增对象/路径、硬件/运行时（Node 24.11.1、i7-12700H/20T、rustc 1.100.1 对拍）、命令与口径、限制；自检/库存表（244 pass/0 fail/4 warn、3m57.7s、4 个慢帧 4.4–5.3 ms、9 类规则）；21 个代表特效每帧耗时表 + act 段；精灵表体积（2,937.9 MB、均值 12.04 MB、最大 nuke 132.32 MB、16:9 全屏 23 个 979.3 MB、rain 解码 52.73 MB）；Rust 对拍（`[255,102,51,255]`、`1010`）；结论 5 条；`[待验证]` | `prototype/pixelfx-demo/{check-all.log:1-14,bench-out.txt:1-85,port_check.rs:1-67,port_check.out:1-2}`；`synthesis/blueprint/ext-research-pixelfx.md:158-180,212-216,223-235,352-365`；`repos/ext-pixelfx` v0.3.1（仅引用 X-PX，未访问 repos/） |
| 其余节 | 核对：`sim-core`（L7–78）、`script-bench`（L80–171）、`content-schema`（L173–228）已齐；`render-demo` 节由并行子进程于 19:10 追加（L230–328），本次核对数字与 `prototype/render-demo/results/summary_table.md`、`selftest.txt` 一致；其后 `mini-sim-demo` 节（L399–455）由他人追加，非本次登记范围（未分配 EV-P） | 逐文件核对见下 |

### 2. `synthesis/blueprint/prototype-results-SUMMARY.md`
- 重写为 v2（6 节摘要）：原文件已被并行子进程更新出 render-demo 与 mini-sim-demo；本次保留其内容，并补齐/核对 **script-bench**（16.17/0.418/0.149 µs；N=4000 73.50/1.474/0.573 ms；wasm per-entity 69.6/79.2 KiB 不可行；wasmi 首调 +2905 fuel）、**pixelfx**（244/0/4；全屏 2–4 ms、nuke 5.05/15.59 ms；2.94 GB 不可入库；Rust 对拍）、content-schema 大小写与 EV-P 号段标注。依据：PR 五节 + `script-bench/results/summary.txt` + `pixelfx-demo/*`。

### 3. `synthesis/blueprint/evidence-ledger.md`（v1.1 → **v1.2**）
| 节 | 改动 | 依据 |
|---|---|---|
| 头部（L3–L4） | 版本升 v1.2；补上游（PR 六节/台账、PERF_BUDGET v1.1、R0 v0.2、perf-sync 日志）；加 v1.2 结构变更说明 | 任务书；实际改动 |
| §1.1（L17） | EV-P 号段：已分配 EV-P01–P16 sim-core、P17–P24 render-demo、P25–P28 script-bench、P29–P32 content-schema、P33–P35 pixelfx；预留 EV-P36+（wb_headless/空闲机复测/mini-sim-demo/path-bench 等未登记） | 任务书“EV-P17… 起” |
| §4 R1 状态总览（13 行） | 13 章状态加“若现文写 planning 1.00=0.30+0.70 须按当前 R0 回改” | R0:640-642/650-655 |
| §7 标题/§7.1 | 改为 EV-P01…P35；五组主机/口径（不得跨原型混用）；迁移门扩展至 EV-P01–P35 全部 `[原型未迁移]`；PR 六节行号 | PR 现行行号 |
| §7.2 → 分小节 | 7.2.1 sim-core（原表，注“本小节适用”）；新增 **7.2.2 render-demo EV-P17–P24（8 行）**、**7.2.3 script-bench EV-P25–P28（4 行）**、**7.2.4 content-schema EV-P29–P32（4 行）**、**7.2.5 pixelfx EV-P33–P35（3 行）**；每行 7 列 + `【原型实测·开发机】` + 主机/口径/来源行号/允许章节/`[原型未迁移]` | `prototype-results.md`；各 `results/` 文件行号；`ext-research-pixelfx.md` |
| §7.2.1 锚点修复 | EV-P01–P16 的来源 `PERF_BUDGET.md:NN`/`:MM` 行号因本文件改版失效 → 统一改为 `PERF_BUDGET.md §2.1/§2.4`；EV-P01 备注旧“0.30 ms 预算”改为 `〔R0:C-04/STG-2A〕` | 锚点可定位性 §6.4 |
| §7.3 | 登记流程第 2 步更新：v1.2 已合入四原型；尚未登记 = wb_headless/空闲机复测/mini-sim-demo/path-bench（预留 EV-P36+） | 实际 |
| §7.4 | 缺口改为 EV-P01–P35 均无逐项 fixture/test 映射，五组差异要点 | PR |
| §7.5 | 引用规则/各章映射表更新（13 引全部 EV-P01–P35；05 加 EV-P25–P28/P32；02 加渲染/脚本内存；10/25/11 引 EV-P17–P24、P33–P35；20 引 EV-P25–P32；新增禁止跨原型混口径） | 五组口径 |
| §8.5 C1–C8 | C1 锚点改到 `CONTRACTS-R0.md:619-626,648,733`；**C2 按当前 R0 v0.2 重写**（2a 0.60+2b 0.50=1.10；Perception 0.70；Planning 0.80=0.30+0.50；Adjudicate 0.25；Move 0.40；Cycle 0.30；Event 0.15；Publish 0.25；Command 0.05；合计 4.00/常规 2.32；PathQueue 1.0 峰值守卫/常规 0.20–0.40；注明 d84c175 回退）并标“已同步 PERF_BUDGET v1.1、残余 Move 0.40 vs 0.47 ms”；C4 渲染实测已登记/残余 GATE-12 措辞+B10/B11；C5 script-bench 已登记、0.4 ms 非契约值、当前 BUD-SCRIPT=0；C6/C7/C8 锚点刷新 | R0 当前行号；任务书 |
| §9.1 | 增 v1.2 修订记录；v1.2（待）改 v1.3（待） | 实际 |
| §9.2（≤10 条） | #1 部分解决（PERF_BUDGET 已改 §7.2）；**#2 script-bench 已解决**（残余 GATE-13 措辞/0.1–0.2 vs 0.4）；**#3 render-demo 已解决**（残余 GATE-12 措辞/B10/B11/集显/端到端/过绘分档）；**#4 GAP-P17/预算同步已解决**（残余 Move 0.40 vs 0.47、13/专题 11 回改、R0-SUMMARY）；#5–#10 保持并更新“未变/部分” | 本轮同步结果 |
| §9.3 | #12/#13/#14 标主体已关闭并留残余；#15 扩为 EV-P01–P35 绑定；#16 加 R0 GATE-12/13；新增 **#17 R0 预算回退后的章节回改**、**#18 content-schema/pixelfx 锚点补强**、**#19 未登记原型/整机基准（含 mini-sim-demo 合同冲突）** | 本轮发现 |
| 页脚 | 改 v1.2 完 + 改动范围声明 | 实际 |

### 4. `synthesis/blueprint/evidence-ledger-SUMMARY.md`
- 重写为 v1.2 摘要（EV-P17–P35、C2 当前 R0 值、销账与 3 项残余冲突、待办）。

### 5. `synthesis/blueprint/PERF_BUDGET.md`（v1.0 → **v1.1**）
| 节 | 改动 | 依据 |
|---|---|---|
| 头部（L1–L5） | 版本 v1.1；定位加“预算数字权威在 R0 v0.2 §C-04，本文件只引用”；上游补 PR 六节、EV-P01–P35、R0 v0.2、X-PX、perf-sync 日志；状态声明更新为五原型已测已登记、wb_headless 不存在、mini-sim-demo/path-bench 未登记 | 任务书；实际 |
| §0.2/§0.3 | 数字等级补 EV-P 分组与台账 v1.2；硬规则 5→6 条，新增“不得复制改写预算数字，引 `〔R0:C-04/…〕`，旧 9 步数字 deprecated” | 任务书；R0 §5.1 |
| §1.1/§1.2 | 新增其余四原型硬件/工具链表（render-demo RTX 3060 Laptop/Vulkan/wgpu 31.0.1/离屏/Bevy 对照；script-bench；content-schema；pixelfx）与各自口径/覆盖边界 | PR 各节 |
| §2 标题/§2.1 | 标题改 EV-P01…P35；原表标为 §2.1 sim-core；新增 **§2.1.2 render-demo（EV-P17–P24）**、**§2.1.3 script-bench（EV-P25–P28）**、**§2.1.4 content-schema（EV-P29–P32）**、**§2.1.5 pixelfx（EV-P33–P35）** 实测总表 | PR 各节；台账 v1.2 |
| §2.2 | “未出原型”改为“原型状态（已测与未测边界）”：render-demo/script-bench/content-schema/pixelfx 已测+剩余未测；wb_headless 仍不存在；补 mini-sim-demo 未登记行（不引用其数字，列合同冲突类型） | PR；任务书 |
| §2.3 | 十条结论 1/2 的旧 0.30 ms 表述改为 R0 行引用；新增 **§2.3b 新原型补充结论 11–18**（渲染/合批/模式/过绘/Bevy/脚本 VM/内容与规则匹配/pixelfx/确定性边界/R0 口径） | PR；R0 |
| §2.4 | 标题注明 EV-P01–P16 已合入台账 v1.2 §7.2.1；EV-P17–P35 在 §7.2.2–§7.2.5；号段规则更新；新增 **§2.5 原型实测汇总索引（EV-P01…P35；真源=evidence-ledger §7.2）**（号段→原型→主题→台账节→原始结果→PR 节→口径要点） | 任务书“加一节原型实测汇总（EV-P01…Pxx）指向 evidence-ledger” |
| §3.2/§3.3 | 标题改“8 阶段单步预算（R0 v0.2 权威）vs 实测”；新增同步声明（旧 9 步表 deprecated (R0 v0.2)；R0 为唯一权威；不复制数字；8 阶段 + Publish 子步；1024² 4.00/2.32、512² 2.00、2048² 8.00）；预算表改为“阶段（R0 行）| 可并行 | 预算=见〔R0:C-04/STG-x〕| 实测/推算 | 判定”；**旧 9 步数字表（含 0.30/0.50–0.60/1.00/0.80/0.25/0.60/0.40/0.20/0.40、4.5–4.6 ms）逐行标 `deprecated (R0 v0.2)` 并保留 PB 行标签**；加 R0 d84c175 回退说明 | 任务书；R0 当前 §4.2/§4.2.1 |
| §3.4 | 各子系统预算列改为 R0 行引用（CA/环境、AI、PathQueue、经济/文明、事件/发布、渲染均引 `〔R0:C-04/…〕`），旧值标 deprecated；渲染行补 EV-P17–P24 实测与过绘冲突/Bevy 未达 B4/软渲染；AI 行补 EV-P32 规则匹配与 EV-P25–P28 脚本 | R0；PR |
| §3.5 | 可行性矩阵更新：CA/环境/规划引 R0 行；“2a 0.30 + 2b 0.5–0.6 → 4.5–4.6”行改为“已由 R0 v0.2 重分配吸收（峰值 4.00）”；新增 20k 渲染可行性行（自研达标、Bevy 不达标、集显待测、过绘冲突） | R0；PR |
| §3.6 | 标题/首行锚定 R0 §4.2.3 `DEG-01…07` 与 §4.7；条目 4/6 改 R0 参数（PathQueue 峰值 1.0 守卫、常规 0.20–0.40 摊销）；条目 7 补渲染实测旁证（软渲染 ≤5k、Bevy 不达标、自研路径）；条目 8 `DEG-07` | R0；PR |
| §3.7 | 改为“档位预算索引（权威=R0 v0.2 §4.4–§4.6；本表不复制预算数字）”，四档各列指向 `〔R0:C-04/TIER-0x/MEM-0x/MEM-06/GATE-09/10/11〕`；保留过程指标段 | 任务书“不得复制改写预算数字” |
| §4 | 修订 #2/#3/#10/#11/#13/#14/#16 更新为已关闭/已补实测状态；新增 **#17（渲染实测）/#18（脚本 VM）/#19（内容加载与规则匹配）/#20（pixelfx 资产与门禁）** | 任务书；PR |
| §5 | GAP-P01 扩为全部原型；GAP-P02/03/04/05/07/08/09/15/16/20 更新状态与 R0 引用；**GAP-P17 标已关闭**；新增 **GAP-P21（Move 0.40 vs EV-P09 10k≈0.47 ms）**、**GAP-P22（过绘分档+B10/B11/集显/端到端）**、**GAP-P23（五原型迁移+fixture/test 绑定）**；GAP-P18 预留 EV-P36+ | R0；PR；本轮发现 |
| §6.1–§6.5 | 引用语法补 EV-P17–P35 与 `〔R0:…〕`；各章映射更新（13/05/02/10·25/11/20/12/16/14）；禁止清单 7→9 条（加禁抄旧预算、禁跨原型混口径）；迁移门自检补 render-demo/pixelfx 口径；§6.5 改“合并状态（已闭合）”并列出残余冲突 | 本轮同步 |
| §7 | 增 v1.1 变更记录 | 实际 |

### 6. `synthesis/blueprint/PERF_BUDGET-SUMMARY.md`
- 重写为 v1.1 摘要（五原型关键实测、R0 同步要点、GAP 状态、残余冲突）。

### 7. `synthesis/blueprint/INBOX.md`（仅追加）
- 追加 `from=perf-sync-v02 type=deliverable`：交付摘要 + 冲突清单（见下）。

### 8. `synthesis/qa/perf-sync-v02-log.md`（本文件，新建）
- 本日志。

## 三、数字溯源核对（抽样）

- script-bench：16.166 µs / 0.4178 µs / 0.1488 µs（`prototype/script-bench/results/summary.txt:7,23,39`，n=1000 中位；PR L92–L104）；N=4000 批量 73.4950 / 1.4742 / 0.5733 ms（summary.txt:63,69,75）；实例内存 69,587–69,657 B / 78,930–79,380 B（summary.txt:110,121,135,141,151,157）；首调 +2905 fuel（`probe.txt` 末段；summary.txt:112 max=3699）。
- content-schema：500/5000 管线中位 156.5 ms（run1/2/3 `[median of 3 runs]` 段：161.79/156.52/143.70 → 156.5；PR L199）；1000/20000 372.6 ms（395.85/362.29/372.59 → 372.6；PR L205）；匹配 7.30/44.6 µs（7.70/7.30/7.30；45.00/40.10/44.60）；手写 validate.txt:2-6。
- render-demo：`results/summary_table.md:5,13,21,23,25,26,27,29,30,39-41,47-52`；`selftest.txt:1-8`；`results/bevy_20k_run{1..5}.json`；PR L230–L328（并行子进程已落盘，本次核对一致）。
- pixelfx：`check-all.log:10,12`；`bench-out.txt:2-12,50-70,75-84`；`port_check.out:1-2`；`sheetsize.mjs` 输出数字取自 `ext-research-pixelfx.md:216,352-365`（脚本只打印不落盘，R3 如需锚点可重定向输出）。
- R0：所有 `〔R0:C-04/…〕` 行号按当前 `CONTRACTS-R0.md`（HEAD d84c175）：§4.2 表 L628–L648；§4.2.1 L650–L655；§4.2.3 L659–L671；BUD L672–L690；MEM L691–L707；RENDER L708–L718；GATE L719–L740；变更记录 L814–L835。

## 四、遗留冲突/待裁决（已同步写入 INBOX）

1. **R0 预算数值回退 vs 旧文**：当前 R0 v0.2 为 planning 0.80=0.30+0.50 / 环境 1.10（2a 0.60+2b 0.50）/ 感知 0.70 / 周期 0.30；`theme-11-fix-log.md`、专题 11、13 章（若已按 1.00=0.30+0.70 写）与 INBOX 19:09 条目需 R2 按 R0 §4.2.1/§5.1 回改；`CONTRACTS-R0-SUMMARY.md` 仍是 v0.1 数字。（主进程/R2）
2. **R0 GATE 措辞滞后**：`GATE-12`（`:736`）仍写 render-demo results 为空；`GATE-13`（`:737`）仍写 script-bench 不存在/GAP-P03。R0 只读，未改，建议按 §5.3 变更流程更新。（主进程/R0 owner）
3. **Move 预算 0.40 ms vs EV-P09 外推 10,000 移动≈0.47 ms**：2,000 具名≈0.093 ms 安全；10,000/tick 超 Move 峰值约 0.07 ms。需主进程裁决口径或回写 R0（`R0:644,683` 已注明只对具名/可见）。（主进程 + 13 owner）
4. **R0 GATE-12/13 之外的 R0-SUMMARY 与只读卷旧文**：卷 01/06“§8 EV-P”、卷 05“PERF_BUDGET 缺失”、卷 01 §11 #1 GAP-P17“待裁决”仍为只读卷旧文；`CONTRACTS-R0-SUMMARY.md` v0.1。（主进程勘误）
5. **mini-sim-demo（未登记，PR L399–L455）暴露的合同冲突**：全图 FNV 哈希 tick 17.44 ms@1024²（远超 `STG-8` 0.15 ms，且哈希 tick 使 P99 4.66/17.30 ms 败 `GATE-09`）；512² 活跃块 28.2/64=44% 违反 `ENV-06` ≤10%；CHUNK 32×32 vs 64×64；任务书阶段序 vs C-02；2b/PUB 预算归属；稀疏 EcoDynamic 全零≡未分配与 `world_hash` 不等价；计数预算缺轮转/欠载规则；`resource` 只写不读；季节占位。需主进程裁决并派 owner 登记 EV-P36+（登记前不得引用其数字）。（主进程 + R0/13/02 owner）
6. **脚本预算口径**：契约起点 0.10–0.20 ms（`BUD-SCRIPT` 保留键当前恒 0） vs script-bench 容量换算假设 0.4 ms；0.4 非契约值，待 C-lite 重访时裁决；当前不阻塞。（主进程/I-01）

## 五、未做/边界

- 未改 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`CHANGES-R1.md`、`iteration-log.md`、任何卷/蓝图正文；未访问 `repos/`（pixelfx 数字取自 PR/`ext-research-pixelfx.md` 与 `prototype/pixelfx-demo/` 既有产物）。
- 未重新运行任何基准；未创建 `evidence-ledger-additions.md`；未分配 `EV-R-xx`（R1 收口时由维护者分配）。
- `prototype-results.md` 的 `mini-sim-demo` 节与 SUMMARY 中相应条目由并行子进程写入；本次未登记其 EV-P，按未登记处理。
