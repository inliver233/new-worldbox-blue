# 决策红队审校报告（DECISIONS RED-TEAM REVIEW）

> 审校对象：主进程全部裁决 A-01…A-03、C-01…C-04、D-01…D-10、DR-01…DR-08、§E I-01（含 I-02/I-03 边界）及其关键研究结论。
> 审校时间/快照：2026-12-17 18:48。审校期间 `synthesis/blueprint/CONTRACTS-R0.md`（v0.1，699 行）与 `synthesis/blueprint/DECISIONS-BASELINE.md`（v1.0，1022 行）正由子进程并发写入，本报告按 18:48 落盘快照审查；两份文件均自标“冻结候选/待主进程确认”，尚非主进程正式裁决。
> 只读范围：`synthesis/CONFLICT_ADJUDICATION.md`、`SHARED_CONTEXT.md`、`PERF_BUDGET.md`、`evidence-ledger.md`、`prototype-results.md`、`R1_CHAPTER_BRIEFS.md`、`DEMO_VALIDATION_PLAN.md`、`research-*.md`、`ext-research-*-SUMMARY.md`、`synthesis/themes/*.md`、`synthesis/qa/theme-review-round1.md`、`synthesis/ideas/**`、`synthesis/volumes/*.md`、`INBOX.md`、`CONTRACTS-R0.md`、`DECISIONS-BASELINE.md`、`prototype/` 目录状态。
> 边界声明：本报告只读审查，不修改任何裁决/契约/专题文件；仅写入本文件、`decisions-redteam-review-SUMMARY.md` 并追加 INBOX。

---

## 0. 总体结论与评分

**总体评分：6.8 / 10（“方向正确、证据扎实，但单一口径尚未成立”）**

| 维度 | 评分 | 简评 |
|---|---:|---|
| 方向与架构判断 | 8.5 | 内核 SoA 非 ECS、L1 确定性分级、主机排序锁步、T0–T3 经济、8×8 CSR + 分帧寻路、三层生态、稀疏元素层等大方向均有源码/实测支撑，未见方向性错误。 |
| 证据质量与引用纪律 | 8.0 | 绝大多数裁决能回溯到专题源码锚点或 sim-core 实测；对 Mindustry 流场预算、Alice NDEBUG 预模拟、群系后匹配覆盖等纠错准确。 |
| 内部一致性与单一口径 | 5.5 | 16 B 注册表在 A-01/D-01/theme-01/theme-02/R-WG/PERF_BUDGET/CONTRACTS-R0/DECISIONS-BASELINE 之间仍多口径并存；两份 R0 契约在字段偏移、SystemId、crate 依赖、存档段号、阶段数上互相冲突。 |
| 可施工性与条件闭合 | 6.5 | D-02 积分等价、D-06 路径预算、D-04 锁步门控、D-07 Auto-Evo 默认值与随机源、D-05 价格位宽均有“看似已决、实则条件未闭合”之处，R1 实现者会各自补解释。 |
| 治理与状态同步 | 5.5 | 裁决文件“待裁决队列”未清、I-02/I-03 状态过时、IDEAS_REGISTRY 未更新、EV-P 未入台账、原型戳存在 3 套写法、多份文档互相声称“唯一来源”。 |

**统计**：共审查 28 项裁决/状态条目。**维持或仅补一句边界** 9 项（A-03、C-02、C-03、DR-01、DR-03、DR-07、DR-08、D-08、I-01 主体）；**需补充条件/口径** 12 项；**需修订或重写表述** 7 项（A-01、C-04、D-01、D-02、D-04、D-06、D-07、D-09 中的多数，详见下表）。

**问题分档**：P0 必须处理 8 项（RT-01…RT-08）；P1 建议处理 12 项（RT-09…RT-20）；P2 记录观察 6 项（RT-21…RT-26）。

**一句话结论**：裁决方向可以保留，但**当前状态不应直接进入 R1 波 1**。主进程至少应先完成三件事：①把 `CONTRACTS-R0.md` 与 `DECISIONS-BASELINE.md` 合并为一份主进程确认的 v1.0 契约，消除字段偏移/SystemId/段号/crate 依赖/阶段数的双稿冲突；②发布一次 D-01r/A-01 修订，把 12 字段注册表、`state[7:4]=stage`、`flags.SNOW`、零填充布局写成唯一权威，并同步 theme-01/02/18、R-WG、R-WX、PERF_BUDGET；③对 D-02 积分、D-06 路径预算、D-04 锁步门控、D-09/wb_script、D-07 Auto-Evo 给出明确条件与默认值。

---

## 1. 逐条裁决审校表

> 列说明：结论＝裁决原文要点；支撑证据＝裁决引用来源；红队质疑＝内部矛盾、过度解读或与更新证据冲突；建议＝维持/补充条件/修订/撤销。严重度按“对 R1 施工与跨章一致性的影响”评定。

### 1.1 A 系列（跨专题/字段/尺度）

| 裁决 | 结论（摘要） | 支撑证据（来源） | 红队质疑 | 严重度 | 建议 |
|---|---|---|---|---|---|
| **A-01** | 每格 16 B 热层权威注册表：`state` 为火/冰唯一权威，`flags` 去火/冰位；`grazed/recover` 入暖层；`shadow` 派生；删 `river_flow`；`rsv→state`；1024²=16 MiB、2048²=64 MiB。 | INBOX theme-03 correction；基线 C-01；R-WG §1.1；theme-01 冲突 1。 | ①字段表漏 `flow_dir` 与 `resource`，10 字段实际 14 B，却写“总计 16 B”；②与 R-WG §1.1.2/PERF_BUDGET §3.1 的 12 字段（含 `resource`）不一致；③`state` 只定义位 0–3，未定义位 4–7，而 R-WG §1.1.6 与 CONTRACTS-R0 把位 7:4 用作演替 `stage`；④`flags` 只写“留给其他派生/临时标志”，但 R-WG/CONTRACTS-R0 把 bit2 给 `SNOW` 且入档入哈希，R-WX WX-02 又要 bit7 `FLOOD`、state 位 4–5 雪/6–7 ground_mod；⑤“与 R-WG 结论一致”只在“16 B 数值”上成立，字段与位域并不一致。 | **高** | **修订**：发布 A-01 勘误/并入 D-01r——明确 12 字段含 `resource u8`；`state[1:0]=fire`、`[3:2]=ice`、`[7:4]=stage`；`flags` 位 0–7 按 C-01/FLAG（含 bit2 `SNOW`）；热层零填充 16 B；标注 A-01 原 10 字段清单作废；同步 SHARED_CONTEXT §5。 |
| **A-02** | 主世界不做全图落沙/瓦片级气压；第 19 章稀疏元素覆盖层 4 B/格、仅活跃 32×32 块（4 KiB/块；1024² 全活跃最坏 4 MiB、典型 <0.2 MiB）；crate 归 `wb_world::elem`；经 `HeatSources`/`water`/`Burns` 三接口交互；GPU 仅视觉。 | INBOX theme-03 finding；theme-03 冲突 1/3/7；R-WG §4.10。 | ①“独立 crate `wb_world::elem`”表述矛盾：它是 `wb_world` 内模块（C-03/CRATE-05），不是独立 crate；②`ElemChunk` 布局未冻结：CONTRACTS-R0 为 `kind+aux+temp_cx10`（4 B）+ 瞬态 `moved` 0.125 B/格=4.125 B/格，DECISIONS-BASELINE 为 `kind+aux+temp i16` 4 B 且入段 25，volume-02 为 `kind+life+aux+temp_idx` + present/moved 0.25 B/格=4.25 B/格，theme-03 有 4 套 stamp/state/pad 写法；③“只经三接口交互”与“元素改 tile 必须走 `WorldMap::edit`”及 R-WG 桥接（写 `state.ice`、`flags.SNOW`、`state.fire`）不完全一致；④v1 元素数：theme-03 MVP 为 10 种，R-WG/CONTRACTS-R0/R1 简报为 24 种。 | **中** | **补充条件/修订**：改“独立 crate”为“`wb_world::elem` 模块”；冻结 `ElemChunk` 字段/位图/内存口径与 v1 元素数（建议按 C-01/W-02 的 24 种、4 B 负载 + 瞬态 moved）；明确桥接写入口 = `WorldMap::edit` + 三接口，列全 `state.ice`/`flags.SNOW` 等受控字段。 |
| **A-03** | 1 格=4 m、10 tick/s；瓦片级 CA/流体/火/植被扩散用概率门或冷却换算 `p=v(m/s)/40`（水 2→1/20、熔岩 0.5→1/80、烟 3→1/13）；任何“每 tick 扩散一格”须附换算依据；04 火蔓延 `p=0.08·fuel^1.5·wind_f·…` 为范本。 | INBOX theme-03 finding；theme-03 P1/冲突 7；R-WG §1.3；theme-01。 | ①`p=v/40` 仅对 v<40 m/s 成立，未写 v≥40 m/s（风、爆炸、投射物）时需多格/子步/clamp；②`1/13` 是 `3/40=0.075` 的近似（1/13=0.0769，偏 2.6%），应写 `3/40` 或 `p=3/40`；③概率门给出的是每 tick 几何分布位移，需注明“期望速度=v、瞬时速度有方差”，避免与“恒速”混写；④未说明风向/顺风偏置如何保持守恒。 | **低** | **维持 + 补边界**：补 v≥40 m/s 规则（多格/子步或显式禁止）、把示例写成精确分数（水 1/20、熔岩 1/80、烟 3/40）、注明概率门的统计语义；火蔓延范本保留。 |

### 1.2 DR 系列（前作/证据/治理）

| 裁决 | 结论（摘要） | 支撑证据（来源） | 红队质疑 | 严重度 | 建议 |
|---|---|---|---|---|---|
| **DR-01** | 双层编号：`L-xx` 根因层（15 号新增 §1.5）+ `L01–L36` 规则层互链；规则引用 L03、根因引用 L-xx。 | research-prior-lessons §7.1；R1 简报 15 章。 | DR-03 又新增 `L37–L40`，DR-01 仍写 `L01–L36`，R1 简报 §1.7 也写 `L01–L36`；规则层实际应为 `L01–L40`。 | **低** | **补充**：统一写“规则层 L01–L40（原 L01–L36 + DR-03 新增 L37–L40），不得重排”。 |
| **DR-02** | 以 `evidence-ledger.md` 为唯一数字来源（EV-01…）；旧 V1 标旧构建/旧规则；13/14 前作基线只引 V2 20,000 步（EV-05）；bench 以 `E:/worldbox/docs/bench.md` 那套为唯一历史参照；无依据数字标待验证或删。 | research-prior-lessons §4.2；evidence-ledger v1.0。 | ①**未落实**：EV-P01…P16 只在 `PERF_BUDGET.md` §2.1/§2.4 与 `prototype-results.md`，`evidence-ledger.md` §7 仍是占位示例 EV-P01…P03，§8 尚未合入；当前存在“三处数字”；②`prototype-results.md` 仍保留全部数字，而 evidence-ledger §7.1 要求它只写“详见 EV-Pxx”；③“唯一性能数字来源”与 D-10/PERF_BUDGET/13 章“唯一预算来源”双声明未分层（见 RT-23）；④EV-P 行缺 evidence-ledger §5.4/§6.3 要求的 fixture+test 字段，按 R3 规则会判 `unbound_prototype`。 | **高** | **修订/补充**：主进程指定台账 owner 立即把 EV-P01…P16 按 §2.4 登记进 `evidence-ledger.md` §8（补 fixture/test/report 字段），`prototype-results.md` 改为摘要+链接；明确“PERF_BUDGET=实测数字与口径唯一入口、13 章=预算总表/验收目标唯一入口、evidence-ledger=编号与状态戳唯一台账”的三层关系。 |
| **DR-03** | 新增 L37–L40、重写“复盘记录”状态；由 R1 15 章子进程执行，保留原编号与证据戳。 | research-prior-lessons §7.1；R1 简报 15 章 §2.15。 | R1 简报 15 章已写“新增 L37–L40”，但部分索引仍写 L01–L36；无实质冲突。 | **低** | **维持**；与 DR-01 同步改为 L01–L40。 |
| **DR-04** | 六档强制戳：前作实测·现行/旧构建/推算/代码事实/复盘记录·待复现/未找到依据 + 行内锚点；写入 00 铁律/证据等级；R2/R3 脚本检查。 | research-prior-lessons；evidence-ledger §1.2；00 基线 §6.2。 | ①六档没有“原型实测”位置，导致三套写法：PERF_BUDGET 用 `【原型实测·开发机】`、evidence-ledger §7.1 用 `【原型实测】` 并注“待主进程确认措辞”、R1 简报 §1.6 要求原型数字标 `【代码事实】` + `[原型未迁移]`、volume-05 建议 `【实测·sim-core】`；②`【旧构建】/【旧规则】` 与 `【旧构建·旧规则】` 写法不统一；③“无戳数字视为未验证”但专题 01/03/04/06/12 普遍未用六档戳（theme-review 已注明专题阶段可接受），R1 转引时必须补戳。 | **中** | **补充**：正式增列第七档 `【原型实测·开发机】`（或 `【实测·sim-core】`）并写入 DR-04/00 证据等级，规定必须带主机/构建/负载口径；R1 简报 §1.6 停用“原型=`【代码事实】`”；统一旧构建戳写法。 |
| **DR-05** | 沿用 `1 格=4 m`、`10 tick/s=1×`、`400 tick=1 年`、`DAY_TICKS=240`、对照种子 135/136/3271/1024²；不沿用 5 万–20 万抽象乡民、`MAX_TOWNS=48`、6 texel/格、16×16 营地锁区。 | 00 总纲要；00 基线；theme-05 参数表。 | ①**双历法未说明**：`400 tick=1 年` 且 `DAY_TICKS=240`，一年只有 400/240≈1.67 天；theme-05 解释 DAY_TICKS 仅光照/HUD、YEAR_TICKS=400 用于季节/生日/收成，但 DR-05 原文未写，theme-15 又要求“锁定 1 游戏日=N tick 并同步健康/需求/疾病/腐化速率”，实现者会算出互相矛盾的速率；②“对照种子 135/136/3271/1024²”把地图尺寸混进种子列表，易误读；③“抽象乡民”默认档已由 DECISIONS-BASELINE P0-2 改为“统计群体（20,000）”，DR-05 仍只写“不沿用 5 万–20 万抽象乡民”，未写默认档替代口径。 | **中** | **补充**：写明“DAY_TICKS=240 仅光照/HUD 日；YEAR_TICKS=400、季=100；健康/需求/疾病/经济速率一律以 tick 或季为单位，不得用‘日’混算”；种子写作“135/136/3271（1024² 对照图）”；补默认档“2,000 具名 + 20,000 统计群体”。 |
| **DR-06** | 蓝图引用原型结论须附 fixture+test+差异说明，或标 `[原型未迁移]`；写入 R1 任务书与 R3 门禁。 | research-prior-lessons；PERF_BUDGET §0/§6；evidence-ledger §5.4。 | ①PERF_BUDGET EV-P 行与 prototype-results 未列 fixture/test/report 路径字段（只有“来源 prototype-results.md:行”），不满足 §5.4 报告字段底线；②R1 简报 §1.6 把原型戳写成 `【代码事实】`，与 DR-04 及 evidence-ledger §7.1 不一致；③render-demo/script-bench 未出数，但部分卷册仍引用原型数字作阈值。 | **中** | **补充**：在 PERF_BUDGET §2.4 EV-P 表补 `fixture`/`test`/`report` 列（sim-core 对应 `prototype/sim-core/` 的测试名与 results 路径），否则 R3 会判 `unbound_prototype`；统一原型戳；卷册引用一律带 `[原型未迁移]`。 |
| **DR-07** | 证据等级：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断；闭源机制只写“公开声称/第三方观察”，不得写“内部实现是……”。 | research-prior-lessons；00 基线 §6.2；theme-08/15 INBOX。 | 方向正确；需提醒 R1 08/22 章与 20 章“WorldBox 对照”严格按 theme-08 INBOX 只写对象面/事件面/性能观测；theme-15 对 WorldBox 内部模型自标“中（第三方反射）”，不得升格为规则权威。 | **低** | **维持**；R2/R3 增加“WorldBox 内部实现/规则如何如何”措辞黑名单检查。 |
| **DR-08** | 旧脚本只放 `tools/legacy/` 或 `docs/evidence/legacy/` 作历史对照，不进验收阈值/构建链；新项目 `wb_headless` 用 Rust 重写同口径脚本。 | research-prior-lessons；evidence-ledger §4.1。 | 方向正确；需在 R1 13/14/16 章核对旧 JS bench 命令是否仍在“新基线/验收”语境出现（evidence-ledger §4.1 已列 13 章旧 bench 混引）；旧脚本路径/种子只在 legacy 目录。 | **低** | **维持**；R1 13/14 章按 evidence-ledger §4.1 替换旧 bench 表述。 |

### 1.3 C 系列（专题 06 AI/任务/脚本）

| 裁决 | 结论（摘要） | 支撑证据（来源） | 红队质疑 | 严重度 | 建议 |
|---|---|---|---|---|---|
| **C-01** | 按“可见性×数量×任务跨度”分层：①可见个体（≤约 2,000）效用/权重+纯数据 Job+阶段枚举+按 JobKind 分桶 driver+声明式预留三件套；②宏观/离屏用注册式人生事件（否决算术平均+≥0.5 阈值+加权抽 1，须补冷却/互斥/候选索引/parent_event_id）或 JSON 事件；③仅英雄/将领可选 HTN（后台 4ms 队列+每 tick ≤128 配额）；④行为树只作局部动作序列壳；⑤ GOAP 零实现、JPS 仅一句建议。工作供给与领取解耦、有界匹配（≤20 匈牙利/代价堆）、先匹配后移除、预留按 (owner, job_id) 释放。 | theme-06 K1–K6、§10；INBOX theme-06；R-WG/R-SA。 | ①“≤20 匈牙利/代价堆”措辞可读成“最多 20 个匈牙利算法”，应为“每轮每桶 ≤20×20 的匈牙利或代价堆贪心”；②“可见个体 ≤约 2,000”与 PERF_BUDGET §3.4 的 2048² “L0 上限 ≤2,000–5,000”、大档 8,000 具名的关系需写明（2,000 是可见 L0 上限，不是总名册上限）；③“后台 4ms 队列”是墙钟预算，HTN 的确定性完成条件应为固定作业数/配额（C-01 已给 ≤128/tick，建议明确 4ms 仅遥测）；④人生事件“加权抽 1”需明确随机源 `derive_seed(seed, LIFE_EVENT, entity, tick, salt)` 与排序归约；⑤未提与 D-09 脚本边界的接口（C-04 四类 vs Intent 输出），见 RT-03。 | **中** | **维持 + 补充**：改写为“每轮每桶 ≤20×20 匈牙利或代价堆贪心”；明确可见 L0 ≤2,000（大档可到 2,000–5,000，但需预算/实测）、总名册 8,000 属 L1/L2；HTN 4ms 仅遥测、完成由 128/tick 固定配额决定；人生事件随机用派生种子+稳定排序；与 D-09/C-04 的脚本边界统一。 |
| **C-02** | 术语纠偏：`07-keeperrl` ByCollective 是固定优先级瀑布（9 步先命中先返回），不是行为树；MonsterAI“效用”是 3–6 行为打分×权重+单调不增支配剪枝+正分兜底，不是 GOAP；SS14 Context Steering 是局部避障，不是 InfluenceMap；`06-rim-rs` ThinkTree 是只读选择树（无 running/success 状态、无跨 tick 节点记忆，仅 think_data 冷却与 next_idle_is_wait）；统一写法“思考树（只读选择器）/行为树（局部动作序列）/效用栈/HTN”。 | theme-06 术语纠偏；theme-04/07；TERMINOLOGY_GLOSSARY T89 等。 | 结论正确且与 glossary 一致；仅需把“影响图保持低置信设计建议”同步到 D-06 与 R1 09 章（D-06 已写“影响图只做打分与 12 向 steering、不进寻路代价”，一致）。 | **低** | **维持**；R1 27 章术语表收录“思考树/行为树/效用栈/HTN”四词与反例。 |
| **C-03** | 每实体 update_rate 与离屏 LOD 档位由逻辑规则固定或随存档保存（可从逻辑刻与实体位置推导），不得由渲染相机临时决定；回放/联机锁定同一档位；错峰用派生种子，概率门配累计 dt/discrete_chance。 | theme-06 K4；theme-02 冲突 4；theme-05 冲突 05-2；theme-12 D9。 | 结论正确；需统一 LOD 分区名称与档位标签：C-03/D-02/CONTRACTS-R0 用 `Loaded/Settled/Periphery/Background`，theme-05/theme-review 提醒 6 用 `Loaded/Settled/Core/Periphery/Aggregated`；PERF_BUDGET 用 L0–L3；CONTRACTS-R0 规则 ⑥ 又写“LOD 档位（L1 `Loaded/Settled/Periphery/Background`）”，与确定性 L1 重名。 | **低** | **维持 + 术语补充**：统一分区枚举为 `Loaded/Settled/Periphery/Background`（若保留 Core/Aggregated 则作为别名并入），LOD 档位统一写 `LOD0–LOD3`，禁止用 `L1` 指 LOD；写进 27 术语表。 |
| **C-04** | I-01 脚本 API 五条硬约束（冻结，纳入 13 章与 I-01 辩论）：①只扩展四类——考虑项/条件纯函数、权重/效用曲线、Effect/任务完成回调（宿主事务内可按 source 回滚）、自定义工作/事件/节点元数据；②每 tick 核心循环不调脚本，只在决策边界/事件/任务完成调用；③不得直接改世界或持实体引用；④宿主提供只读快照、派生 RNG、限时/限调用沙箱、错误告警与降级；⑤ VM 选型蓝图阶段只做离线评估不承诺；LLM 同理仅宏观提案+候选集+规则裁决+模板 fallback+落档。 | theme-06 K7/S6；theme-13；I-01 辩论。 | ①**与 D-09 冲突**：C-04 只允许四类扩展，但 D-09（及 CONTRACTS-R0 C-02/SYS-0004、C-03/CRATE-06、C-04/GATE-13）把 `wb_script` 定义为在 `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 接收 `Observation` 并产出白名单 `Intent` 的决策者；I-01 辩论自述“探索的实体级 think 替代、on_cycle 提案超出 C-04（核心冲突，交锋 4）”；产出 Intent 属于“做决策”而非四类“条件/权重/Effect/元数据”；②C-04 与 I-01 裁决“C-lite deferred、不建 wb_script crate、不公开 ABI”需一致，当前 D-09/CRATE-06 仍把 wb_script 当在建；③“每 tick 核心循环不调脚本”与 `OnThink(interval)` 若 interval=1 tick 等价于每 tick 调用，需规定最小 interval 或明确 OnThink 只在逻辑决策边界且不每 tick。 | **高** | **修订**：把 C-04 与 I-01 的“B adopted / C-lite deferred”写成同一口径：D-09 改为“预留端口/未来 C-lite 边界契约（deferred，不建 crate、不公开 ABI）”；脚本事件集合限定为四类扩展；若未来要 `OnThink→Intent` 需新裁决并说明其超出 C-04 四类的理由；规定 OnThink 最小间隔/调用预算。 |

### 1.4 D 系列（专题阶段裁决）

| 裁决 | 结论（摘要） | 支撑证据（来源） | 红队质疑 | 严重度 | 建议 |
|---|---|---|---|---|---|
| **D-01** | 热层 `TerrainBase` 固定 16 B：`biome u8, elev i16, water u8, moist u8, temp i8, veg u8, tree u8, owner u32, state u8, flags u8, flow_dir u8`（按 R1 重排后凑 16 B，`rsv` 删除/并入）；`state` 位 0–1 火、2–3 冰；`flags` 去火/冰位；`flow_dir` 低 5 位等级、level=0 无下游、方向位清零；`recover/grazed` 入 64×64 懒分配 `EcoDynamic`（2–3 B/格，仅发生块）；`shadow`/`river_flow` 派生；新增字段须改注册表与 `size_of::<CellFields>()` 断言。 | INBOX theme-01/02；theme-01 冲突 1；R-WG §1.1.2/§1.1.6；CONTRACTS-R0 C-01；DECISIONS-BASELINE BL-C-01/§4.1。 | ①**字段表仍不是终稿**：D-01 列 11 字段=15 B，第 16 B 是填充；CONTRACTS-R0/DECISIONS-BASELINE/PERF_BUDGET 补回 `resource u8` 成 12 字段=16 B；theme-01 修订稿（18:35）按 D-01 写成 11 字段+1 B 填充，刚修完又落后于 CONTRACTS-R0；②`state[7:4]`：D-01/A-01/theme-01 写“保留”，CONTRACTS-R0/DECISIONS-BASELINE/R-WG 写“演替 stage（0 稳定/1–7 退化/8–15 恢复）”；R-WX WX-02 又要求 bits 4–5 雪、6–7 ground_mod，并要 flags bit7 FLOOD；③`flags`：D-01 未列位表；CONTRACTS-R0 给 bit2 SNOW、bit4 SPARE4、bit7 SPARE7，R-WX WX-02 要 flags ICE/FIRE 作派生镜像 + bit7 FLOOD；theme-02 仍写 flags.FIRE/ICE（bit2/bit4）与 rsv；④布局：D-01 原字段顺序在 `#[repr(C)]` 下会得 20 B（biome 0、elev 需对齐→偏移 2，owner 需对齐→偏移 12，总 20）；CONTRACTS-R0 重排为零填充 16 B（biome 0、resource 1、elev 2–3、water 4、moist 5、temp 6、veg 7、tree 8、flags 9、flow_dir 10、state 11、owner 12–15）；DECISIONS-BASELINE §4.1 又给 R-WG 的偏移（elev 1–2、owner 8–11），同样不对齐；⑤`EcoDynamic` 懒分配与存档/哈希：CONTRACTS-R0 INV-06 说 allocated 全零与稠密全零等价，但 world_hash 只覆盖“已分配暖层数组”、不含未分配零占位→同一语义状态因分配历史不同哈希可能不同；回收只在阶段 8 DeferredOps、EcoDynamic 全零且无恢复需求才释放，ElemChunk 空块需 400 tick 才回收（volume-02）；⑥D-01 未列 `TerritoryChunk`（5 B/格暖层），而 PERF_BUDGET §3.1/CONTRACTS-R0 W-03/DECISIONS-BASELINE 都把它计入暖层。 | **高** | **修订（发布 D-01r）**：以 CONTRACTS-R0 C-01 的 12 字段/零填充布局为唯一权威，补写 D-01/A-01/SHARED_CONTEXT：`resource u8` 入热层、`state[7:4]=stage`、`flags` 位表（bit2 SNOW、bit4/7 预留）、`TerritoryChunk` 暖层；拒绝/延后 R-WX WX-02 对 state 位 4–7 的占用（雪改 flags.SNOW；ground_mod/flood 走注册表变更）；规定 world_hash 对懒分配层做规范化（空已分配块按未分配处理或在阶段 8 压实），保留位/填充恒 0；同步 theme-01/02/18、R-WG、PERF_BUDGET。 |
| **D-02** | 确定性分级：L1 同构建×同平台×同种子×同命令→逐字节一致（首版硬门禁）；L2 跨平台/跨构建一致（自研 sqrt/acos/sin/cos 查表或 libm 与双实例夹具）；L3 全定点（仅联机锁步/哈希对比失败时对概率、坐标热点启用，不作默认）。**活跃块积分补结（Integrated）必须与逐步精算等价或通过独立等价测试（D12-08），否则不得启用**。LOD 档位由持久模拟状态分区（Loaded/Settled/Periphery/Background）决定，不由镜头决定。 | theme-12 D12-03/D12-08；theme-01 冲突 2；INBOX theme-12；DEMO_VALIDATION_PLAN §4.5；CONTRACTS-R0 C-02/HASH-01 规则⑦；DECISIONS-BASELINE BL-C-02/P0-1。 | ①**条件与预算冲突**：D-10/PERF_BUDGET 把“活跃块精算+远区积分”作为 2048² 8 ms 与 1024² 4 ms 的唯一可行路径（2048² 全图 CA 7.74 ms=96.8% 预算），但 D-02 说积分不通过等价测试不得启用；若严格等价才启用，积分相对全量精算无算力收益；若不可等价，必须有明确 fallback（D12-08 的“延迟结算：每 tick 同函数、分帧执行”），而 D-02 未写 fallback，CONTRACTS-R0 C-02/SYS-0018 与 freq.ron 已把 `INTEGRATE` 列为每 8 tick 活跃系统，未标“默认关/待 DA-11 通过”；②**误差界 vs 哈希相等**：D12-08 说积分可与逐步精算“在误差界内等价（误差界入档）”，DEMO DA-11 说“检查点 world_hash 相等；否则在入档误差界内且不得替代精算”；但 D9 测试要求“同 tick world_hash 必须相等”——近似误差会使哈希不等，二者不能同时成立；③**命名冲突**：D-02 的 L2=跨平台/跨构建（LUT/libm），L3=全定点；theme-12 D12-03 标题把“全定点跨平台”叫 L2；theme-review R1-04 映射“Tier 2 = L2（全定点/自研数学）”且漏掉 L3；④“同构建×同平台”未写“同线程数”（DECISIONS-BASELINE BL-C-02/P0-1 补了“同线程数”，但 D-02 原文没有；并行阶段若线程数变化，必须保证结果与线程数无关，建议写明）；⑤LOD 由持久状态分区决定与 C-03 一致，但分区名称与 theme-05 不同。 | **高** | **修订**：明确 `INTEGRATE` 默认关闭、仅在 DA-11 严格等价测试通过后启用；fallback 写为“DeferredSettlement（每 tick 同函数、固定工作量分帧；不改变语义，只推迟完成）”并据此重算 2048²/1024² 预算或接受降档；删除“误差界”作为哈希等价替代（误差界只可用于非哈希统计/观测，不得用于 world_hash/D9）；统一 L1/L2/L3 定义（L1 同构建×同平台×同线程×同 data_hash；L2 跨平台/跨构建 LUT/libm；L3 全定点热点），同步 theme-12/R1-04/glossary；写“线程数无关”入 L1。 |
| **D-03** | 内核不用 ECS 当数据库：显式 SoA 列+世代槽位+稳定 u64 ID+固定阶段管线+定向事件/命令队列；ECS 仅存在于 `wb_app`（Bevy 视图层）；Actor 仅作未来联机/跨进程外围服务；依赖方向改为“分层表+纯类型契约 crate `wb_api`”（`wb_sim → wb_core/wb_world/wb_path…`；`wb_app → wb_render → wb_api`；`wb_save` 不依赖 `wb_sim` 实现；`wb_script` 只依赖 `wb_core + wb_api`）。表现层：Bevy 0.20.1（或锁 `=0.18.1`）+ 自研像素相机（~150 行）/分块瓦片/单 pass 光照/2D 光照（内置 Sprite 20k 阈值待原型实测）；玩家 UI 用 `bevy_ui`，调试用 `egui`；`wb_app` 只把当前档位可见实体映射为 Bevy 实体；工作线程只产 CPU 顶点数组、主线程创建/上传 GPU 资源；神力 `PowerOp` 命令化可预览回滚。 | theme-04 冲突 1–11；theme-19 冲突 1–8；ext-research-sim-foundations；CONTRACTS-R0 C-03；DECISIONS-BASELINE §4.3；volume-05 §3.5。 | ①**crate 依赖表双稿不一致**：CONTRACTS-R0 C-03 与 DECISIONS-BASELINE §4.3 在 `wb_world→wb_path`（前者禁止、后者允许）、`wb_path` 依赖（前者 wb_core+wb_api+wb_data、后者仅 wb_core）、`wb_save` 依赖（前者含 wb_world、后者不含）、`wb_data` 依赖（前者含 wb_api、后者不含）、`wb_app` 是否可依赖 `wb_sim`（前者允许启动/驱动、后者只写 wb_render+wb_api+装配门面）上不同；②I-03 探索稿（18:42）仍写旧单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_content → wb_core`，与 D-03 分层表直接冲突；③`wb_script` 在 D-03/CRATE-06 中作为正常 crate 列出，与 I-01 “不建 crate、不公开 ABI” 冲突（见 RT-03）；④Bevy 版本仍写“0.20.1（或锁 =0.18.1）”，未给选择规则；theme-19 新分歧 1 明确建议新项目 0.20.1、已动工锁 =0.18.1；DECISIONS-BASELINE BL-C-24 已按此写，D-03 应采纳该规则并关闭 C-24；⑤`wb_app → wb_render → wb_api` 表述易被读成 `wb_app` 只依赖 render，但 `wb_app` 还需驱动 `wb_sim`（通过门面/`wb_engine`）——需写清；⑥与专题 04/06/07 接口：抽查 theme-06 §10、theme-07 §6，均用自研 `u64/PermId`/结构体，未依赖 Bevy ECS，与 D-03 一致；仅需在 05/06/07 章注明“不使用 bevy_ecs 类型”。 | **中** | **修订/补充**：以 CONTRACTS-R0 C-03 为基线合并 DECISIONS-BASELINE §4.3 成一张表（明确 `wb_world` 不依赖 `wb_path`、`wb_path` 依赖 `wb_core+wb_api+wb_data`、`wb_save` 允许 `wb_world/wb_data/wb_api` 但不依赖 `wb_sim`、`wb_app` 可经门面依赖 `wb_sim`）；`wb_script` 标“deferred 预留”；Bevy 规则写成“新仓库 0.20.1；已有 0.18 代码则 `=0.18.1`”；I-03 辩论前修正旧单链。 |
| **D-04** | P0–P1 单机确定性；P2 默认“主机排序的确定性合作锁步”（意图→排序者赋 `seq/commit_tick = host_tick + D (D=2)`→广播 `CommandBatch`→各端同 `step_world` 重算）；断线/中途加入用 `wb_save` 快照+切换标记+缓冲重放+Epoch 门控（独立 lane、48KiB、50,000 缓冲、120s、总大小上限）；状态同步/权威主机镜像仅作备选与观战；不做 P2P 与预测回滚。修正：Mindustry 不是锁步；Widelands SyncEntry 以源码为准。 | theme-14 K1–K10；theme-12 D12-05；volume-05 §4.10；CONTRACTS-R0 C-03/TYPE-15/16；DECISIONS-BASELINE P0-1。 | ①**与 theme-12 D12-05 的路线顺序冲突**：theme-12 建议 P1 联机若进主线先做“权威主机（King/Server 唯一模拟）+事件镜像+按需增量快照+重连快照交接”，P2 锁步仅在“L2 跨平台哈希通过、内容可锁定、已有周期 StateHash 与 .wse 式 dump”后再评估；D-04 采纳 theme-14，把锁步设为 P2 默认、状态同步/权威主机降为“仅备选与观战”，未写 L2/内容锁定/StateHash 门控；②**L1 不足**：D-02 的 L1 是“同构建×同平台”；D-04 各端重算若跨 OS/CPU/构建，必须要求同 `build_hash`+同平台三元组+同 `data_hash`/`rule_hash`，否则需 L2/L3；DECISIONS-BASELINE P0-1 称“联机 P2 锁步用 L1（同构建）即可”过于乐观，需补“同平台/同架构 + 内容/Mod `rule_hash` 一致 + 周期 StateHash + 失步 dump”门控；③**快照尺寸/超时未换算**：48KiB 分块、每 tick ≤2 块（volume-05）→ 960KiB/s；1024² 存档 8MiB≈8.5s、2048² 32MiB≈34s、压力 64MiB≈68s；若每 tick 1 块（480KiB/s），64MiB≈136s>120s 超时；`total_bytes ≤512MiB` 远宽于各档存档上限（volume-05 §11 第 10 条已提醒），应给按档 `max_snapshot_bytes` 与最坏重连时长；④50,000 缓冲/120s 来自 34-worldbox-multiplayer（未实测），应按本作 10Hz、2–8 人、命令率重算并标 `[参考 34/待实测]`；⑤未写 Mod 非确定性/不同 `rule_hash` 房回退权威主机；⑥“D=2”在 10Hz=200ms 输入延迟，合作向可接受，但应写“可配 1–4，默认 2”。 | **高** | **修订**：补 P2 锁步准入门控（同 build_hash+同平台/或 L2 通过；data_hash/rule_hash 一致；周期 StateHash；`.wbd` 失步 dump；Mod 不一致房自动切权威主机状态同步）；把“状态同步/权威主机镜像仅备选”改为“非确定/跨平台/Mod 房/观战的合法回退路线（Authority 可切换）”；按档位定义 `max_snapshot_bytes`（8/32/64MiB 级）并重算 48KiB/每 tick 2 块/120s 超时（建议 2048²/压力档提至 ≥180s 或提高分块/速率）；D=2 可配；修正 P0-1 的“L1 即可”表述。 |
| **D-05** | 经济 T0 库存池+数据配方+最低库存派单（40 tick，floor/target/ceiling/custody）→ T1 每聚落 `Market`（16 商品定长 `GoodMap`）+供需反馈价格（Q12 定点；alice speed 0.02、smoothing 0.0075、置信度 +1/365、期望/实际双概率）→ T2 Coin 即普通商品+价差商队 → T3 税—国库—稳定度；不做一般均衡；价格是平滑反馈环；运行期经济必须 tick（Veloren 经济冻结仅作开局预热）；修正 Alice 预模拟 NDEBUG 实为 release 730 步/debug 2 步。 | theme-09 冲突 1–8、P1–P10；volume-04 §3；research-humans-labor-civ-economy §4；DECISIONS-BASELINE P0-3/P0-4；CONTRACTS-R0 C-02/SYS-0068/0071。 | ①**Q12 位宽冲突**：theme-09 P1 写 `price 用 i64 Q12`、P10 写“Q12 夹 [1, 2^24]”；DECISIONS-BASELINE P0-3 写 `Price(i32)`（i32 Q12 最大 2^31/4096=524,288≈2^19），并称“可表示 ±524,288 倍单位价，远超价格波动范围”，但 2^24=16,777,216 超出 i32 Q12 上限 32 倍——按 P0-3 的 `Price(i32)` + theme-09 的 [1,2^24] 会溢出；②T3 稳定度双写：theme-08 C4/P3 已给“0.80/0.20 惯性、税收 1+(val−50)×0.004、忠诚 (val−50)×0.4、档位阈值”，theme-09 P10 也列同一套参数，D-05 把 T3 归经济但未写“稳定度由 08 章唯一实现、09 只消费”；CONTRACTS-R0 C-02/SYS-0071 `TAX` owner 08，可作统一归属；③与 theme-15 的共享账本：theme-15 INBOX 要求 09/15 共用同一份 `RecipeDef`/`Stock`/账本，D-05 未写此接口，存在经济与制造两套物品账风险；④16 商品有 theme-09 P9 `GOOD_COUNT=16` 与 research-humans §4.7（首批 16 种）支撑，但 theme-09 冲突 3/P2 又写“建议 G≤24”，应明确 16 为 v1、24 为上限；⑤“置信度 +1/365”未写是每 40 tick 周期一次（theme-09 P1 为每周期），需补；⑥“T2 Coin 即普通商品”与 DECISIONS-BASELINE P0-4“粮本位起步、货币不进主线”需统一措辞（Coin 作为商品进 T2，铸币/工资/汇率不进主线）。 | **中** | **补充/修订**：统一价格类型为 `i64 Q12`（或把上限降到 ≤2^19 并全文改 [1,2^24]）；写明“置信度 +1/365 每 40 tick 周期”；明确 T3 稳定度/税由 08 章 `Stability`/`TAX` 唯一实现，09 章只消费接口；补“与 15 章共享 `Stock`/`RecipeDef`/账本”；明确 16 商品 v1、24 上限；P0-4 措辞改“Coin 为 T2 普通商品，铸币/货币工资/汇率不进主线”。 |

| **D-06** | 主索引 8×8 空间桶 CSR+位图+占用表；四叉树/BVH 仅物理宽相位；寻路默认“同模拟线程跨 tick 分帧+发布式只读”，32×32 分区连通+Portal 粗图、A* poll（384/2048）、共享目标流场、`1ms/tick` PathQueue；流场只服务同目标群体；三类失效源分离；影响图只做打分与 12 向 steering、不进寻路代价；JPS/D* Lite 不采用。修正 Mindustry 流场预算 8ms/60Hz（非 12ms/30FPS）。 | theme-07 冲突 1–7、P9；prototype-results A*/流场；PERF_BUDGET §3.3 GAP-P17；CONTRACTS-R0 C-04 §4.2.1；volume-03/05。 | ①**GAP-P17 未闭合**：D-06 写 `1ms/tick PathQueue`，但 PERF_BUDGET §3.3 的 planning 0.80ms（路径 ≤0.50+效用 ≤0.30）与 1.0ms 冲突，PERF_BUDGET §5 GAP-P17 标“待裁决”；CONTRACTS-R0 C-04 单方面改为 planning 1.00ms（效用 0.30+路径 0.70、守卫 1.00ms），并从 perception（1.00→0.75）、commit（0.60→0.40）、cycles（0.40→0.35）、events（0.20→0.15）、publish（0.40→0.25）挪 1.0ms 给 2b 0.50ms+planning+0.20ms，保持 4.00ms——但这是 R0 草案子进程的“设计冻结”，未经主进程裁决，且覆盖 D-10 指定的 PERF_BUDGET；其中 commit 0.40ms < EV-P09 10,000 移动≈0.47ms，perception 0.75ms 落在 0.5–1.1ms 推算上界，均无实测支撑；②**墙钟预算 vs 固定工作量**：D-02/theme-11/PERF_BUDGET §0.3 规则 5 明确“逻辑预算=固定工作量（活跃块、元素格、A* 扩展节点、请求条数），墙钟（1ms/tick、4ms/步、8ms/帧）只做遥测与展示层守卫”；但 D-06 写“1ms/tick PathQueue”，CONTRACTS-R0 C-04/GATE-08 用 `path_ms_p95 ≤ 1.0 ms` 作硬门禁，C-04 §4.7 又写“流场建场 1ms/tick 分片、PathQueue 每 tick 1ms”，与固定工作量原则冲突；③**固定工作量数值三套**：D-06 `A* 384/2048`；CONTRACTS-R0 `SLICE=64`、`MAX_PENDING=4096`、`A* 384/2048`；volume-03/05 用“路径请求 256/tick、单请求 512 扩展（硬上限 2048）、流场 4096 节点/tick、活跃块 ≤64”；C-02/SYS-0032 又写“每请求单片 64 扩展”；④**A* 384/2048 适用域未写清**：prototype 长距（octile≈150、20.2% 障碍）median 扩展 2525、944/1000 超 384、598/1000 超 2048——2048 也不是长距解；D-06 只写“A* poll（384/2048）”，未说“仅局部/短途，长途走流场/32×32 Portal”；⑤流场建场 1.96ms 是 256² BFS，生产 10/14 代价 Dijkstra 更慢 `[待验证]`，1ms/tick 分片 2–3 帧的假设需标注。 | **高** | **修订**：主进程正式裁决 GAP-P17 并更新 D-06/D-10：逻辑调度一律固定工作量——建议 `PATH_REQUESTS_PER_TICK=256`、`ASTAR_EXPANSIONS_DEFAULT=384（局部）/512（一般请求）/硬上限 2048`、`SLICE_EXPANSIONS=64`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`；墙钟 0.70ms/1.00ms/4.00ms 只做遥测与 UI 守卫，不作为完成条件；明确“384/2048 只用于局部 A*；长距必须流场或 32×32 Portal 粗图，`Unknown≠No`”；C-04 预算重分配若保留，须主进程确认并标 `[推算/待实测]`，不得覆盖 PERF_BUDGET 而未登记。 |
| **D-07** | 三层生态：①预设物种目录（`SpeciesPrototype`+`evolve_from` 加权 DAG）承载数百种生物；②植被功能型+顶极/月度弛豫/迟滞相变+区域 NPP/承载力慢层；③仅离屏生态区做年度/代际后台 Auto-Evo-lite（5–8 压力、生态位树硬约束剪枝+相对分、叶能量→人口）。**默认不跑 Auto-Evo，代际演化仅作可选显式种子层**。随机统一 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生+入档 PRNG 子流。群系“后者覆盖”（songs-of-foss 最后匹配生效、`rocky-wasteland` 必须首位；04 草案“第一匹配”写法须改）。 | theme-10 冲突 1/3/5/7；theme-02 冲突 1/3/4/6；R-WG §3；CONTRACTS-R0 C-02/SYS-0076；DECISIONS-BASELINE BL-C-03/§3.2.2。 | ①**内部自相矛盾**：句③“仅离屏生态区做年度/代际后台 Auto-Evo-lite”与末句“默认不跑 Auto-Evo，代际演化仅作可选显式种子层”冲突——默认到底跑不跑？CONTRACTS-R0 C-02/SYS-0076 写“EVO period 400（可选，默认关）”与 theme-02/10 一致，应把句③改为“可选开启时仅在 Background/Periphery 持久分区做年度/代际 Auto-Evo-lite”；②**“离屏”措辞违背 C-03/D-02 镜头无关**：应改为“Background/Periphery 持久模拟分区”，避免被实现为按相机裁剪；③**随机源不完整**：theme-10 要求 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step)`、所有并行/字典结果按 `(speciesId, variantId)` 排序后归约、每区域独立子种子、固定种子跑 100 代金样；D-07 只写 `hash(worldSeed, 用途, 代, 区域, 物种)`，漏 `step`、排序归约、区域子种子；“入档 PRNG 子流”与“无状态哈希”并列但未规定谁用子流、如何避免顺序依赖；④**“后台”与确定性**：若 Auto-Evo 在后台线程按墙钟推进，结果会依赖时序；应规定只在逻辑刻边界（如每 400 tick）以固定工作量批处理/或确定性分帧，完成顺序不改变结果；⑤**grazed 衰减**：CONTRACTS-R0 C-01/W-01/R-WG §1.1.3 写“每 10 tick 衰减 1”，theme-02 INBOX 写“grazed 每 4 tick 衰减 1”，需统一；⑥群系语义与 theme-02/volume-02 的“显式 priority+命中即 break”冲突（见 RT-08）。 | **高** | **修订**：重写 D-07 句③为“可选开启（默认关）时在 Background/Periphery 持久分区、以年度 400 tick 固定工作量批处理”；随机写成 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step, salt)`，规定按 `(speciesId, variantId)` 稳定排序归约、每区域独立子种子、有状态子流仅用于顺序抽样且入档；加“开启必须 `data_hash`/规则版本入档、固定种子 100 代金样”；统一 grazed 衰减 10 tick；群系语义与 D-07 的“后者覆盖”统一（见 RT-08）。 |
| **D-08** | 物理模型“科学宣称”核验：26-worldengine 无雨影；05-stella-dei 温室量纲错/热传导不守恒；02-gaia-maker 无风带洋流；24-alien 细胞类型源码 14 项（README 15）；故蓝图采用轻物理+数据表群系为主，物理宣称须回码核验。`flow_dir` 编码与 04-songs-of-foss 群系语义按 D-01/D-07 修正。 | theme-01 冲突 4；theme-02 冲突 7/回应表；theme-10 冲突 7；research-worldgen；volume-02 §5.4。 | ①核验结论与专题一致；但“24-alien 细胞类型源码 14 项”应补“含 Base/Void，实际功能类型 12 种”（theme-10 冲突 7）；②“02-gaia-maker 无风带洋流”应补“无季节”（theme-02 摘要）；③“轻物理+数据表群系”不等于“可以引用 26/05 的物理公式”：theme-01 的轻物理气候仍用 04-songs-of-foss 的 `sweep_line` 雨影、`wind.dir`、`lapse=0.35` 等我方模型，R1 02/04 章不得把 05 的温室/热传导或 26 的降水当物理正确；volume-02 §5.4 已写“二阶段 EBM 需 SI 单位、守恒断言、量纲测试”，应写入 D-08 适用边界；④“04-songs-of-foss 群系语义按 D-07 修正”与 theme-02/volume-02 的“命中即 break”冲突（见 RT-08）；⑤未提 04 章 `lapse` 0.35 与旧 6.5℃/100m 的统一（DECISIONS-BASELINE BL-C-03 已补，但 D-08 未写，属执行细则）。 | **中** | **维持 + 补充**：补“24-alien 12 功能类型（枚举 14）”“02 无风带/洋流/季节”；写明轻物理为“我方模型、不宣称复现真实物理”，05/26 只作反例，二阶段 EBM/碳氧仅在独立模式且过 SI/守恒/量纲测试；群系语义统一（见 RT-08）；`lapse=0.35` 单源写入 `worldgen.ron`。 |
| **D-09** | 脚本层边界（与 C-04 对齐）：`wb_script` 只依赖 `wb_core + wb_api`；在决策点 `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 接收只读 `Observation`（自身组件视图、半径内感知摘要、所属聚落聚合、订阅事件），只产出白名单 `Intent`（Move/Attack/Flee/…）；失败回退原生 AI；`wb_api` 定义 `FrameDelta/ViewSource/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel` 等纯类型。 | theme-04 冲突 6；theme-06 K7；theme-19；CONTRACTS-R0 C-02/SYS-0004、C-03/CRATE-06/TYPE-13/14/19、C-04/GATE-13；I-01 辩论/裁决。 | ①**与 I-01 裁决直接冲突**：I-01 已裁 B adopted、C-lite deferred，明确“不创建 `wb_script` crate、不公开 ABI、不承诺兼容”；D-09 仍把 `wb_script` 描述为已定义依赖/行为；CONTRACTS-R0 C-03/CRATE-06 仍列 `wb_script` 为 L2 crate（owner 23/20），C-02/SYS-0004 `SCRIPT`、C-04/BUD-SCRIPT/GATE-13 也按已存在写；R1 简报 02 章要求“新增 wb_script”；volume-05 CRATE 表也列 `wb_script`（可选）；②**超出 C-04 四类**：I-01 辩论摘要明确“探索的实体级 think 替代、on_cycle 提案超出 C-04（核心冲突，交锋 4）”；D-09 的 `OnThink(interval)→Intent` 正是实体级 think 替代；C-04 只允许四类扩展（条件纯函数/权重数据/Effect 回调/元数据），产出 `Intent` 是决策权而非扩展点；③`wb_api` 类型清单与 theme-04/volume-05 合并后大体一致（FrameDelta/ViewSource/WorldView/Observation/Intent/CommandBatch/StateHash/SnapshotSource/SaveSectionProvider/HookHost），但 `ViewSource` 与 `SnapshotView`/`Delta`、`FrameDelta` 命名需统一；④`HookHost` 含 `emit_command` 是否允许脚本直接发命令需限定为 Mod 钩子或经宿主校验。 | **高** | **修订**：D-09 改为“**预留端口/未来 C-lite 边界契约（deferred）**：不建 `wb_script` crate、不公开 ABI、不进 P0–P2 主线”；`wb_api` 仅保留纯类型（Observation/Intent/Effect 描述/`HookHost` 接口）供数据 DSL 与未来扩展使用；C-02/SYS-0004、C-03/CRATE-06、C-04/BUD-SCRIPT/GATE-13、R1 02/13/23 章统一标“预留（未启用，预算 0）”；若保留 `OnThink→Intent` 作为未来 C-lite 设计，须明确标注“超出 C-04 四类，需重访裁决（I-01 触发条件满足后）”。 |
| **D-10** | 以 `PERF_BUDGET.md`（由 prototype-results 派生，待产出）为唯一性能数字来源；实测：1024² 全图 CA 1.79ms、2048² 7.74ms（≈8ms 整步预算 96%，必须活跃块精算+远区积分）；脏块跳过 0.002–0.98ms；并行 4/8 线程 2.9×/5.0×；空间哈希查询 1.0µs；A* 短 8.6µs/长 381µs；流场建场 1.96ms；存档 100k 1.22/1.38ms；调度 1M 相位分组 0.103ms。所有蓝图性能数字须引 PERF_BUDGET/EV-P 条目并带状态戳。 | prototype-results.md §结果表/结论；PERF_BUDGET v1.0；INBOX proto-sim-core；CONTRACTS-R0 C-04；DECISIONS-BASELINE §4.4。 | ①**过度解读/缺口径**：D-10 只写“实测”，未带 PERF_BUDGET §1.2 的关键限制——CA 是简化 3 B/格沙/水（非生产 16 B 热层/火温压植被）、约 50% 背景负载、run2 尖峰、`[波动]` 项只按量级、存档 1.22/1.38ms 是纯编解码不含 FNV-1a 5.52ms/磁盘/压缩；作为主进程裁决原文，读者容易把 7.74ms 当生产物理；②**“唯一来源”与 C-16/13 章冲突**：PERF_BUDGET 说“13 章仍是预算总表唯一来源”，D-10 说“PERF_BUDGET 为唯一性能数字来源”，BL-C-16 说“13 §1.3 为唯一预算来源”，C-04 说“数字唯一来源为 PERF_BUDGET”；③**状态过时**：D-10 写“PERF_BUDGET 待产出”，现已产出（v1.0）；PERF_BUDGET §2.2/GAP-P03 写 script-bench“不存在”，实际 `prototype/script-bench/` 已存在（源码/Cargo/结果目录为空）；I-01 verdict 写 script-bench“在飞”；iteration-log 写已完成 script-bench 原型（实际无结果）；④D-10 未提“原型数字不作验收阈值”（DR-06/PERF_BUDGET §0.2），R1 可能误用；⑤D-10 的“2048² 7.74ms≈8ms 96%”应写 96.8%（7.74/8）并注明 `[波动]` 与干净两次 7.45–7.74。 | **中** | **修订/补充**：D-10 改为“以 PERF_BUDGET 为实测数字与口径唯一入口、evidence-ledger 为编号台账；13 章为预算总表/验收目标唯一来源（只引 EV-P 号，不复制数值）”；补全口径限制与“原型数字不作验收阈值”；更新“PERF_BUDGET 已产出、script-bench 源码已建 results 空、render-demo results 空”；把 96% 改 96.8% 并标 `[波动]`。 |

### 1.5 §E I-01/I-02/I-03

| 裁决 | 结论（摘要） | 支撑证据（来源） | 红队质疑 | 严重度 | 建议 |
|---|---|---|---|---|---|
| **I-01** | 方案 B（数据 DSL+Mod 数据 overlay+类型/文档级端口预留）**adopted**；C-lite（可选沙箱脚本 `wb_script`）**deferred**（不建 crate、不公开 ABI，列重访触发条件）；D（编程竞技场）deferred 后置。 | I-01 verdict/exploration/debate；C-04；theme-06/13/19。 | ①**与 D-09/CRATE-06 等冲突**（见 RT-03）：裁决说不建 wb_script，但 D-09/CONTRACTS-R0/volume-05/R1 简报仍把 wb_script 当在建；②**重访条件可操作性不足**：verdict 要求“全部满足才评估”：核心玩法 P1 稳定+数据 DSL schema v1 冻结；≥5 个真实用例；`prototype/script-bench（在飞）`显示 0.2–0.4ms/4ms 预算内且确定性/回放可验证；6–9 人周独立排期。但脚本 bench 在 verdict 时写“在飞”，现源码已建但 `results/` 为空，条件 3 无法验证；缺“谁收集 ≥5 用例、何时评审、谁写 script-bench、失败退出标准”；③**阈值与辩论不一致**：debate 摘要为“≥2–3 个独立需求”“8 次/刻 ≤0.1ms”，verdict 改为“≥5 个用例”“0.2–0.4ms/4ms”——提高门槛是主进程权力，但应记录变更理由，避免辩论与裁决两套数；④C-lite 设计若按 D-09 `OnThink→Intent` 会超出 C-04（辩论已自认），重访时应先解 C-04 解释冲突；⑤“不公开 ABI”与 I-03 探索稿 `mod.ron` 的 `scripts` 段/`rule_hash` 含脚本字节码、`wb_script` 依赖 `wb_content::api` 冲突（I-03 仍在飞，需在辩论前对齐）。 | **中** | **维持 B/deferred + 补充**：在 verdict 补“重访评审由主进程在 M4/M8 里程碑检查；用例清单由 20/23 章 owner 收集；script-bench 出数前条件 3 视为未满足；0.2–0.4ms/4ms 与 ≥5 用例为最终门槛（注明由辩论 2–3/0.1ms 上调）；任何 `OnThink→Intent` 超出 C-04 需新裁决”；同步 D-09/C-03/volume-05/R1 02/13/23 标 wb_script deferred。 |
| **I-02** | 探索在飞，待辩论裁决。 | INBOX idea-02（18:45）；I-02 exploration。 | ①**状态过时**：I-02 exploration 已完成（18:40，约 1.26 万汉字），裁决文件仍写“探索在飞”；②**预算口径错误**：exploration 说“100 ms/tick；2,000 具名+20,000 抽象 1Hz 约 400 次/tick，全 1Hz 2,200 次→N2 AVX2 约 1.1 ms（1.1%）”；1.1 ms 占 1× 墙钟 100 ms 的 1.1%，但默认档单步 P95 是 4 ms（规划阶段 0.80ms、效用 0.30ms），1.1ms/tick 占单步 27.5%，会挤爆 planning；应同时给 4ms 单步口径；③**确定性/架构边界未冻结**：MLP 浮点（AVX2+FMA vs 标量 102–2327ns 不同路径）跨平台/跨构建末位差异与 L1/L2 冲突，应要求定点/量化权重或列入浮点白名单并双实例夹具；权重必须进 `data_hash`/`rule_hash`（“权重不入存档、weights_hash 入档”需明确 weights 属内容资产并版本化）；④方案 C 的 `wb_intuition` 不在 D-03/C-03 crate 表，若采纳须走 crate 变更流程；⑤与 C-01 分层：只能作英雄/领袖/物种原型的直觉打分项，不得替代规则裁决或进每 tick 全量；⑥与 I-03：权重表作为内容资产、schema/校验归 I-03。 | **中** | **待辩论，先补边界**：裁决文件更新为“探索完成，待辩论”；辩论前写入约束：不得每 tick 全量推理、不得在线学习、不得模型直接定合法性与参数、不进 GPU 推理、权重作为内容资产进 `data_hash`/`rule_hash` 且必须确定性（定点或量化+双实例）；预算按 4ms 单步 P95 与 planning 0.80ms 评估（1.1ms 已超 planning 预算，需错峰/限流/仅少量个体）；新增 crate 须走 D-03/C-03 变更。 |
| **I-03** | 探索在飞，待辩论裁决（与 B 方案数据 DSL/overlay 直接衔接）。 | INBOX idea-03（22:25）；I-03 exploration。 | ①**状态过时**：I-03 exploration 已完成（18:42），裁决文件仍写“探索在飞”；I-03 正文称“`synthesis/themes/13-data-driven-modding-reverse.md` 当前不存在”，实际 theme-13 已于 18:36 落盘（INBOX 22:05 有 theme-13 报告），I-03 未与 theme-13 交叉校对；②**crate 方案冲突**：I-03 推荐 `wb_content`（取代/升级 `wb_data`）+`wb_content_gen`+`wb_mod`；theme-13 与 D-03/CONTRACTS-R0 用 `wb_data`+`wb_mod`+`wb_api`（I-03 自己允许保留 `wb_data` 别名）；需主进程裁决命名；③**依赖链冲突**：I-03 §5.3 仍写旧单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_content → wb_core`，与 D-03 分层表（wb_save 不依赖 wb_sim、wb_render 不依赖 wb_save）直接冲突；④**脚本边界冲突**：I-03 方案 D 含“I-01 受控脚本(P3)”、`mod.ron` 统一 content/patches/scripts、`wb_script` 依赖 `wb_content::api`，但 I-01 已裁 C-lite deferred、不建 crate；I-03 应把 `scripts` 段标“预留/deferred”，不进入 P0–P1；⑤I-03 的 `wb_content_gen` 代码生成与 theme-04 冲突 9“首版不写独立生成器，仅 derive 宏；实体类型 >50 或同步点 ≥3 再生成”需协调；⑥I-03 的 `rule_hash`/`data_hash`/`source_hash` 三分与 CONTRACTS-R0 C-03/SAVE-03/04 可对齐（rule_hash 含脚本字节码、data_hash 仅内容）。 | **中** | **待辩论，先补边界**：裁决/登记表更新为“探索完成，待辩论”；辩论前要求 I-03 以 theme-13（已落盘）与 D-03 为基线修订：删除旧单链、采用分层表+`wb_api`；`wb_data` vs `wb_content` 由主进程择一（建议保留 `wb_data`，`wb_content` 作别名或后续重命名）；`scripts` 段标 deferred/不建 `wb_script`；生成器按 theme-04 冲突 9 分阶段；与 I-01 `rule_hash`/`ContentApi` 边界对齐。 |

---

## 2. 重点风险点专项核查

### 2.1 A-01 vs D-01 字段注册表：16 B 是否凑得下？位分配是否自洽？EcoDynamic 与存档/确定性是否兼容？

**算术核查**：
- A-01 原文 10 字段：`biome u8(1)+elev i16(2)+water u8(1)+moist u8(1)+temp i8(1)+veg u8(1)+tree u8(1)+owner u32(4)+state u8(1)+flags u8(1)` = **14 B**，不是 16 B；它漏列 `flow_dir` 与 `resource`。
- D-01 11 字段 = **15 B**（补 `flow_dir`），第 16 B 是填充；但 D-01 声称“按 R1 重排后凑 16 B”，实际能凑 16 B 的前提是 `#[repr(C)]` 重排或编译器重排；若按 D-01 列出的字段顺序直接 `#[repr(C)]`：`biome@0`、`elev` 需 2 对齐→`@2..3`、`water@4`、`moist@5`、`temp@6`、`veg@7`、`tree@8`、`owner` 需 4 对齐→`@12..15`、`state@16`、`flags@17`、`flow_dir@18`、尾部填充到 4 的倍数→**20 B**，不是 16 B。
- 12 字段（补 `resource u8`）：1+2+1+1+1+1+1+4+1+1+1+1 = **16 B**，无填充但必须重排。CONTRACTS-R0 C-01 给出的零填充布局为：`biome@0, resource@1, elev@2..3, water@4, moist@5, temp@6, veg@7, tree@8, flags@9, flow_dir@10, state@11, owner@12..15`；`size_of=16, align=4`，`offset_of!` 可断言——技术上成立且正确。DECISIONS-BASELINE §4.1 的布局（`elev@1..2, owner@8..11, flags@12, flow_dir@13, resource@14, state@15`）把 `i16` 放在奇数偏移 1，`#[repr(C)]` 下不成立，属**技术错误**，必须让位于 CONTRACTS-R0。
- 位分配：`state` 位 1:0 火（0/1/2/3 保留）、3:2 冰（0/1/2/3 保留）、7:4 `stage`（0 稳定/1–7 退化/8–15 恢复）；`flags` 位 0 FRESH、1 BRACKISH、2 SNOW、3 BRIDGE、4 SPARE4、5 ROAD、6 LAKE_OUTLET、7 SPARE7；`flow_dir` 高 3 位方向 0–7、低 5 位 level（level=0→整字节 0x00）。这套位分配在 CONTRACTS-R0 内自洽，但与 A-01/D-01/theme-01（位 4–7 保留）、R-WX WX-02（位 4–5 雪/6–7 ground_mod、flags bit7 FLOOD、flags ICE/FIRE 镜像）、theme-02（flags bit2 ICE/bit4 FIRE、rsv）冲突。**结论**：16 B 能凑下，但必须采用 12 字段 + 零填充重排 + `state[7:4]=stage`；当前“多套 16 B”必须收口。

**EcoDynamic 懒分配与存档/确定性**：
- CONTRACTS-R0 C-01/W-01/W-06 已做得较好：64×64 块（2×2 个 32×32 chunk）、基础 2 B/格（grazed+recover）、可选第 3 字节 aux 默认不分配；分配条件为块内任一格非零；全零且无恢复需求时可释放；索引 `(y>>6,x>>6)`，`Vec<Option<Box<...>>>` 行主序或确定性映射；禁止 HashMap 迭代；回收只在阶段 8 DeferredOps，存档前落定。
- **残留风险**：①`world_hash` 口径写“覆盖已分配暖层数组、不含未分配零值占位”，而 INV-06 说“allocated 全零与稠密全零逐字节等价”——同一语义状态若一个块已分配但全零、另一个未分配，哈希会不同；`ElemChunk` 空块要 400 tick 才回收（volume-02），期间“已分配空块”与“未分配”哈希不同；②`flags.SNOW` 是运行期季节写入且入哈希，`flags` 的 SPARE4/SPARE7、`state` 的保留码 3、`flags` 未用位必须强制为 0，否则哈希受脏位影响；③`EcoDynamic` 的 64×64 块跨 4 个 32×32 热层块，dirty/revision/存档压缩以哪个粒度计费要写清（C-01 只说 64×64 分配，C-03 SAVE-18 把暖层放 18B 稀疏；块级元数据 156 B/32×32 块）；④`grazed` 衰减率在 CONTRACTS-R0/R-WG 为 10 tick、theme-02 INBOX 为 4 tick，需统一。
- **建议**：在 C-01/W-06 增补“哈希规范化：空已分配块按未分配处理，或在阶段 8 计算哈希前确定性压实；保留位/填充/SPARE 恒 0”；加测试 `warm_sparse_hash_equiv`（allocated-zero vs unallocated 哈希相等）与 `elem_empty_hash_equiv`；把 EcoDynamic 跨块粒度写入 04/12/13 章。

### 2.2 D-02 L1 确定性 vs D-10 实测预算：2048² CA 7.74 ms 超预算时“活跃块+积分”是否破坏确定性等价（D12-08）？

- 实测事实（`prototype-results.md`）：1024² 全图 CA 1.79 ms（4 ms 默认档 44.8%、环境阶段 0.30 ms 的 6 倍）；2048² 全图 7.74 ms（8 ms 大档 96.8%，`[波动]`，干净两次 7.45–7.74）；脏块跳过 1024² 动态 0.408 ms、笔刷 0.080 ms、静止 2.1 µs；2048² 动态 0.982 ms、笔刷 0.124 ms；并行 8 线程 1024² 0.404 ms、2048² 1.38 ms（逐字节一致）。但原型 CA 是简化沙/水 3 B/格，不是生产 16 B 热层与火/温/植被规则；生产只会更慢（GAP-P07 `[待验证]`）。
- 因此 D-10/PERF_BUDGET 的“必须活跃块精算 + 远区积分”是**预算成立的唯一路径**；而 D-02 规定“活跃块积分补结（Integrated）必须与逐步精算等价或通过独立等价测试（D12-08），否则不得启用”。二者张力：
  1. 若积分必须严格等价，则它要么是同一函数的延迟执行（无算力节省，只把工作推迟），要么是闭式精确解（对带随机门/非线性的火、植被、演替很难成立）；
  2. 若做不到等价，D-02 的“不得启用”会直接使 2048² 8 ms、1024² 4 ms 目标失效（全图 CA 已占 96.8%/44.8%）；
  3. D12-08/DEMO DA-11 允许“误差界内”等价，但 D9 测试要求“同 tick world_hash 必须相等”，误差界与哈希相等不可兼得；
  4. CONTRACTS-R0 C-02/SYS-0018 与 freq.ron 已把 `INTEGRATE`（period 8、Hash 错相）列为活跃系统，未标默认关闭；DEMO DA-11 标 P0 门禁但未写失败时默认关闭哪一层；volume-05 correction 明确建议“默认档 P1 先只启用脏块跳过+分频，把积分层留到 P2”。
- **建议**：①D-02 明确 `INTEGRATE` **默认关闭**，仅在 DA-11（全图常热 vs 默认热块+镜头移动，同 tick `world_hash` 相等）通过后启用；②提供 fallback `DeferredSettlement`（每 tick 仍走同一函数、固定工作量分帧；不改变语义，只把完成推迟到后续 tick），并据此重算 1024²/2048² 预算或接受 2048² 降档；③把“误差界”限制在非哈希统计/观测，不得用于 `world_hash`/D9；④C-02/SYS-0018 加“默认关/待 DA-11 通过”标记；⑤C-04/GATE-04 的“积分补结==逐步精算”应改为“未通过则不得启用”，不要与“部分已激活”混写。

### 2.3 D-03 内核 SoA 非 ECS vs 专题 04/06/07 字段/接口与 crate 依赖表

- 专题 04 冲突 1/2/7 与 D-03 一致：内核显式 SoA+世代槽位+稳定 u64 ID+固定阶段；ECS 只在 `wb_app` 可见精灵/UI 插值层；Actor 只作事务边界/外围服务。抽查 theme-06 §10 核心数据结构（`Job`/`Reservation`/`Destination`/`LifeEvent` 等）与 theme-07 §6 `SpatialIndex`（`ids: Vec<u64>`、`PermId`、`BTreeMap/BTreeSet`）均未依赖 `bevy_ecs` 类型，接口与 D-03/CONTRACTS-R0 C-03/ID-01（`PermId(u64)`）兼容。**结论：D-03 与 06/07 字段/接口一致，无 ECS 泄漏。**
- **crate 依赖表冲突**：CONTRACTS-R0 C-03 与 DECISIONS-BASELINE §4.3 在 6 处不同（见上表 D-03）；`wb_script` 在两表都被列为正常 crate，与 I-01 “不建 crate”冲突；`wb_app` 是否可直接依赖 `wb_sim` 两表不同（C-03/CRATE-13 允许启动/驱动；DECISIONS-BASELINE §4.3 只写 wb_render/wb_api/装配门面）；`wb_world` 是否依赖 `wb_path` 两表相反（C-03 禁止、DECISIONS-BASELINE 允许）；`wb_path` 依赖 C-03 为 `wb_core+wb_api+wb_data`、DECISIONS-BASELINE 为仅 `wb_core`；`wb_save` C-03 允许 `wb_world`、DECISIONS-BASELINE 不允许。另 I-03 探索稿仍写旧单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_content → wb_core`，与 D-03 直接冲突。
- **建议**：主进程二选一（推荐 CONTRACTS-R0 C-03 的分层表，因其满足“wb_save 不依赖 wb_sim、wb_render 不依赖 wb_save、wb_path 不依赖 wb_world”，并用 `PassGrid` 只读适配解耦）；`wb_script` 标 deferred；`wb_app` 明确“经门面/`wb_engine` 驱动 `wb_sim`，不得直接改 `World`”；I-03 辩论前修订旧单链与 `wb_content` 命名。

### 2.4 D-04 联机锁步 vs 价格定点 Q12 与浮点热点；D-05 经济 T0–T3

- D-04 的锁步要求各端 `step_world` 重算逐 tick 一致；D-05 的 Q12 价格只是局部定点，其余经济/文明/需求/坐标仍有 Q12/Q16/千分比/查表（D-02/ BL-C-02 要求裁决白名单），但**跨平台/跨构建**仍有浮点/超越函数（气候生成、光照/渲染、`sqrt` 等）与 `libm` 差异；D-02 的 L1 只保“同构建×同平台”，D-04 没写跨端构建/平台门控；theme-12 D12-05 明确要求 P2 锁步“仅在 L2 跨平台哈希通过、内容可锁定、已有周期 StateHash 与 .wse 式 dump 后再评估”，而 D-04 采纳 theme-14 直接以锁步为 P2 默认、把权威主机/状态同步降为“备选与观战”。这是**路线级冲突**，见 RT-06。
- **快照重连**：D-04 的 48KiB/50,000/120s 来自 34-worldbox-multiplayer，未按本作存档规模换算。按 volume-05 的“48KiB 分块、每 tick ≤2 块”=960KiB/s：默认 8MiB≈8.5s、大档 32MiB≈34s、压力 64MiB≈68s；若每 tick 1 块则 64MiB≈136s>120s。`total_bytes ≤512MiB` 远大于各档存档上限（8/32/64MiB），volume-05 §11 第 10 条已提醒。另断线重连快照须含 RNG 根/子流、`chunks_state`（SimMode/last_tick）、暖层稀疏位图、元素层 18C、mod_data 等；CONTRACTS-R0 C-03/SAVE-10/18 已覆盖，但 D-04 原文未列。
- **D-05 经济**：16 商品 `GoodMap` 有 theme-09 P9 `GOOD_COUNT=16` 与 research-humans §4.7（Grain/Flour/Bread/Meat/Fish/Hide/Wood/Plank/Stone/Ore/Ingot/Tool/Weapon/Cloth/Coin/Luxury）支撑，但 theme-09 冲突 3/P2 又写“建议 G≤24”，应明确 16 为 v1、24 为上限。**Q12 位宽**：theme-09 P1 为 `i64 Q12`、P10 范围 [1,2^24]；DECISIONS-BASELINE P0-3 为 `Price(i32)`（i32 Q12 最大 524,288≈2^19），二者冲突且按 [1,2^24] 会溢出；建议统一 `i64 Q12` 或把上限降为 ≤2^19。**T3 稳定度**：theme-08 C4/P3 与 theme-09 P10 各写一套相同参数（0.80/0.20、税 1+(val−50)×0.004、忠诚 (val−50)×0.4）；CONTRACTS-R0 C-02/SYS-0071 `TAX` owner 08；建议 D-05 明写“稳定度/税由 08 章唯一实现，09 章只消费接口”。**与 theme-15 共享账本**：theme-15 INBOX 要求 09/15 共用 `RecipeDef`/`Stock`/账本，D-05 未写，建议补进 D-05 或 09/15 接口契约。

### 2.5 D-06 寻路预算（PathQueue 1.0 ms vs planning 0.80 ms 的 GAP-P17）

- **冲突链**：09 §10/theme-07 P9 `PATH_TICK_BUDGET_US=1000 µs（P95≤1.0 ms）`；13 §1.4/PERF_BUDGET §3.3 planning 0.80 ms（路径 ≤0.50+效用 ≤0.30）；D-06 写 `1ms/tick PathQueue`；PERF_BUDGET §5 GAP-P17 标“待裁决”；CONTRACTS-R0 C-04 §4.2.1 单方面改 planning 1.00 ms（0.30+0.70，守卫 1.00 ms），并把 perception 1.00→0.75、commit 0.60→0.40、cycles 0.40→0.35、events 0.20→0.15、publish 0.40→0.25，保持 4.00 ms；同时把 2b grid_physics 0.50 ms 纳入。**质疑**：①该重分配没有主进程裁决编号，且覆盖 D-10 指定的 PERF_BUDGET；②commit 0.40 ms 小于 EV-P09 10,000 移动≈0.47 ms（虽然默认档只对具名/可见移动，2,000 移动≈0.093 ms，但大档 8,000 具名/压力 20,000 时可能超过）；perception 0.75 ms 在 2,000 人全查 2.1–2.2 ms、分频 2–4 后 0.5–1.1 ms 的推算上界，无实测；③`path_ms_p95 ≤ 1.0 ms` 作为 GATE-08 硬门禁是墙钟，与 theme-11/PERF_BUDGET §0.3“逻辑预算=固定工作量、墙钟只遥测”冲突；④固定工作量数值三套（D-06 `384/2048`；CONTRACTS-R0 `SLICE=64, MAX_PENDING=4096`；volume-03/05 `256 请求/tick、512 扩展/请求、硬上限 2048、流场 4096 节点/tick`）；⑤A* 384/2048 的适用域：prototype 长距 median 2525 扩展、944/1000 超 384、598/1000 超 2048——2048 不是长距解；D-06 未写“384/2048 仅局部/短途”。
- **建议**：主进程正式裁决 GAP-P17 并更新 D-06/D-10/PERF_BUDGET/C-04/09/13：采用固定工作量完成条件（如 `PATH_REQUESTS_PER_TICK=256`、`ASTAR_EXPANSIONS=384 默认/512 一般/2048 硬上限`、`SLICE_EXPANSIONS=64`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`），墙钟 0.70/1.00/4.00 ms 只做遥测与 UI 守卫；若保留 planning 1.00 ms 预算重分配，须主进程确认并标 `[推算/待实测]`，不得写成已冻结；明确长距走流场或 32×32 Portal 粗图、`Unknown≠No`；流场生产版 10/14 代价 Dijkstra 与分层长途标 `[待验证]`。

### 2.6 D-07 三层生态 vs D-02 L1 确定性、Auto-Evo-lite 随机源

- D-07 内部矛盾：句③“仅离屏生态区做年度/代际后台 Auto-Evo-lite”与末句“默认不跑 Auto-Evo，代际演化仅作可选显式种子层”冲突；CONTRACTS-R0 C-02/SYS-0076 写“EVO period 400（可选，默认关）”，theme-02/10 也默认关闭；应把句③改为“可选开启时仅在 Background/Periphery 持久分区做”。
- “离屏”是相机语义，违反 C-03/D-02“LOD 不由镜头决定”；应改为持久模拟分区（Background/Periphery）。
- 随机源：theme-10 要求 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step)`、按 `(speciesId, variantId)` 排序归约、每区域独立子种子、固定种子 100 代金样；D-07 只写 `hash(worldSeed, 用途, 代, 区域, 物种)`，漏 `step`、排序归约、区域子种子；“入档 PRNG 子流”与无状态哈希并列但未规定边界（建议：Auto-Evo 用无状态哈希+固定排序归约；仅顺序抽样用入档 PRNG 子流，且不跨区域共享）。
- “后台”若指工作线程按墙钟推进，会引入时序依赖；应规定只在逻辑刻边界（如每 400 tick 的 EVO 周期）以固定工作量批处理，完成顺序不影响结果。
- `grazed` 衰减：CONTRACTS-R0/R-WG 为 10 tick，theme-02 INBOX 为 4 tick，需统一。
- 群系语义：D-07 写“后者覆盖、rocky-wasteland 必须首位”，但 theme-02 冲突 2 写“生成期单标签（有序谓词+显式优先+兜底+可达性测试）……命中即 break”，volume-02 摘要也写“自研显式 priority + 命中即 break + 兜底”；若“命中即 break”（first match），兜底应放最后而不是首位。需主进程统一为一种语义：建议保留 D-07 的“后者覆盖”事实（songs-of-foss 原代码无 break、后匹配覆盖前者），自研写成“显式 priority 升序、后者覆盖、默认兜底放首位”或改成“显式 priority 降序、命中即 break、兜底放最后”，二选一并同步 04 章伪代码/测试；不要让 R1 04 章同时看到“后者覆盖”和“命中即 break”。

### 2.7 D-08 物理宣称核验是否影响 02/04 章设计

- 核验结论与专题一致：26-worldengine 无雨影（`precipitation.py` 无 elevation/风向）；05-stella-dei 温室量纲错 10⁹、热传导单 tick ~4×10⁻⁷、O₂ 无消耗；02-gaia-maker 无风带/洋流/季节；24-alien README 15、源码枚举 14（含 Base/Void，实际功能 12 种）。D-08 的“轻物理+数据表群系”与 theme-01 冲突 4、volume-02 §5.4 一致。
- 对 02/04 章的影响：04 章仍可采用我方轻物理气候（纬向基温+`lapse=0.35`+`sweep_line` 雨影+`wind.dir`+数据表群系），但必须写明“这是我方设计模型，不宣称复现真实物理”；不得把 05-stella-dei 的温室/碳氧公式或 26 的降水当正确实现；若做“行星改造”二阶段 EBM，按 volume-02 §5.4 要 SI 单位、守恒断言、量纲测试、粗格（≥128²/256²）且不逐格。D-08 应补“24-alien 12 功能类型（枚举 14）”“02 无风带/洋流/季节”，以及群系语义统一（见上）。

### 2.8 C-04/I-01（B adopted、C-lite deferred）是否有足够重访条件？I-02/I-03 边界

- **重访条件评估**：I-01 verdict 列 4 条“全部满足才评估”：①核心玩法闭环 P1 稳定+数据 DSL schema v1 冻结；②内容/Mod 作者出现 DSL 无法表达的真实需求清单 ≥5 个具体用例；③`prototype/script-bench（在飞）`显示脚本调用可控制在 0.2–0.4ms/4ms 预算内且确定性/回放可验证；④具备 6–9 人周独立排期。**问题**：条件 3 依赖的 script-bench 现在源码已建（`prototype/script-bench/`，18:36）但 `results/` 为空，无法验证；verdict 写“在飞”已过时；缺“谁负责建/出数、何时评审、≥5 用例由谁收集/登记、失败退出标准”；debate 与 verdict 的阈值不同（2–3 需求/0.1ms vs 5 用例/0.2–0.4ms），应注明上调；D-09 的 `OnThink→Intent` 超出 C-04 四类（辩论已自认），重访时须先解 C-04 解释。**建议**：保留 B/deferred，但把重访条件改成可验收的“触发清单+owner+里程碑（M4/M8）”：script-bench 出数并满足 0.2–0.4ms/4ms 且确定性/回放通过；≥5 用例由 20/23 章 owner 登记；数据 DSL schema v1 冻结；C-04 解释冲突解决；独立排期确认。
- **I-02 边界**：I-02 探索已完成（18:40），但裁决仍写“探索在飞”；其预算按 100ms/tick 算“1.1%”，但默认档单步 P95 是 4ms（planning 0.80ms），1.1ms/tick≈27.5% 单步，会挤爆 planning；MLP 浮点/AVX2 vs 标量路径与 L1/L2 冲突；`wb_intuition` 不在 crate 表；建议辩论前冻结：仅英雄/领袖/物种原型、不得每 tick 全量、不得在线学习、不得模型定合法性、权重入 `data_hash`/`rule_hash` 且确定性（定点/量化+双实例）、预算按 4ms 与 planning 0.80ms 评估、新增 crate 走 D-03/C-03 变更；与 I-03 边界：权重表作为内容资产、schema/校验归 I-03。
- **I-03 边界**：I-03 探索已完成（18:42），但裁决仍写“探索在飞”；其推荐 `wb_content`（取代/升级 `wb_data`）+`wb_content_gen`+`wb_mod`，与 theme-13/D-03/CONTRACTS-R0 的 `wb_data`+`wb_mod`+`wb_api` 冲突；仍写旧单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_content → wb_core`；`mod.ron` 的 `scripts` 段与 I-01 C-lite deferred/不建 wb_script 冲突；I-03 称 theme-13 不存在已过时（theme-13 18:36 落盘，INBOX 22:05 有报告）；`wb_content_gen` 与 theme-04 冲突 9“首版不写独立生成器”需协调。建议辩论前要求 I-03 以 theme-13 + D-03 为基线修订，`wb_data`/`wb_content` 由主进程择一，`scripts` 段标 deferred。

### 2.9 DR-02 数字唯一来源是否已被各专题遵循？

- **未完全遵循**：①`evidence-ledger.md` §7 仍只有占位示例 EV-P01…P03，§8 未合入 EV-P01…P16；EV-P 真值只在 `PERF_BUDGET.md` §2.1/§2.4 与 `prototype-results.md`；②`prototype-results.md` 仍保留完整数字，而 evidence-ledger §7.1 要求它只写“详见 EV-Pxx”；③`PERF_BUDGET.md` 与 13 章/`DECISIONS-BASELINE` BL-C-16/C-04 各自声称“唯一来源”；④原型戳三套（`【原型实测·开发机】`/`【原型实测】`/`【代码事实】`+`[原型未迁移]`/`【实测·sim-core】`）；⑤EV-P 行缺 fixture/test/report 字段，R3 按 §6.3 会判 `unbound_prototype`；⑥专题 01/03/04/06/12 未用六档戳（theme-review 已注明专题阶段可接受，但 R1 转引必须补戳）；⑦`evidence-ledger.md` §1.2 六档本身无“原型实测”，与 DR-04 有缺口。
- **建议**：主进程指定台账 owner 立即合入 EV-P01…P16（含 fixture/test/report/口径），`prototype-results.md` 改摘要+链接；DR-04 增第七档原型戳并统一写法；明确三层来源关系（PB=实测数字与口径；13 章=预算总表/验收目标；evidence-ledger=编号/状态戳）；R1 简报 §1.6/§1.7 统一引用语法。

### 2.10 术语一致性（TERMINOLOGY_GLOSSARY 与实际裁决用词）

- **编号重载**：`L1/L2/L3` 同时指确定性等级（D-02）、LOD 档位（L0–L3，PERF_BUDGET/C-04；CONTRACTS-R0 HASH-01 规则⑥甚至写“LOD 档位（L1 Loaded/Settled/Periphery/Background）”）与测试层（R1 14 章 L1–L9；DEMO T0–T9）；`L-xx` 又指根因层。建议：确定性用 `DetL1/DetL2/DetL3` 或始终带“确定性 L1”；LOD 用 `LOD0–LOD3`；测试层用 `T0–T9` 或 `TestL1–L9`；根因 `L-xx` 保留。
- **结构名**：D-01 同时用 `TerrainBase` 与 `CellFields`（`size_of::<CellFields>()`），CONTRACTS-R0 用 `TerrainBase`，DECISIONS-BASELINE 用 `CellFields/TerrainBase`；建议统一 `TerrainBase` 为结构名、`CellFields` 作废弃别名或字段表名，并在 C-01 写死。
- **LOD 分区**：`Loaded/Settled/Periphery/Background`（D-02/CONTRACTS-R0）vs `Loaded/Settled/Core/Periphery/Aggregated`（theme-05/theme-review 提醒 6）；建议统一为前者，`Core` 可并入 `Settled`、`Aggregated` 并入 `Background` 并注别名。
- **“离屏”**：C-01/D-07/volume-04 用“离屏角色/离屏生态区”；glossary T58/T61 定义“离屏代理/离屏模拟（rtsim 层）”，但 C-03/D-02 要求不由镜头决定；建议在裁决与 02/05/13 章改用“Background/Periphery 持久分区/聚合层”，保留“离屏”仅作渲染/同步语境。
- **“帧同步” vs “锁步”**：glossary T37/K2 明确“锁步（Lockstep）”不叫帧同步；theme-review R1-11 已纠 04/12；R1 27 章应把“帧同步”列为禁用词。
- **`wb_world::elem`**：A-02 称“独立 crate”，C-03/CRATE-05 为 `wb_world` 内模块；统一为“模块”。
- **`wb_data` vs `wb_content`**：I-03 推荐 `wb_content` 取代/升级 `wb_data`，theme-13/CONTRACTS-R0 用 `wb_data`；待主进程择一并写别名。
- **Glossary 自身**：头部写“A–I 分组，共 122 条”，实际 T01–T158 共 158 条；缺 `CellFields/TerrainBase`、`EcoDynamic`、`ElemChunk`、`DetL1/L2/L3`、`Loaded/Settled/Periphery/Background`、`Observation/Intent/HookHost`、`FrameDelta/ViewSource` 等新术语；R1 27 章已列候选 T159+，建议 glossary v1.1 追加并修正计数。

---

## 3. 按严重度排序的问题清单（RT-01…RT-26）

> 每条固定：**问题—证据—影响章节/裁决—建议修法**。P0=必须处理（阻塞 R1 波 1 或会导致跨章写错）；P1=建议处理（R1 前/波 1 内）；P2=记录观察。

### P0（必须处理）

**RT-01｜两份 R0 契约互相冲突，且都自称权威**
- **问题**：`CONTRACTS-R0.md` v0.1 与 `DECISIONS-BASELINE.md` v1.0 在四处硬契约上不一致：①`TerrainBase` 字段偏移（C-01：biome@0/resource@1/elev@2–3/…/owner@12–15；BL §4.1：biome@0/elev@1–2/…/owner@8–11，后者 `elev` 不对齐）；②`SystemId`（C-02：0x0001…0x008A 十六进制表，含 COMMAND_INPUT/POWER/SCRIPT/FIRE=0x0010/PERCEPTION=0x0020 等；BL §4.2：1..30 顺序表，FIRE=9/PERCEPTION=1/WORLD_GEN=17 等，两套编号/名称/含义不同）；③crate 依赖表（C-03：14 crate，`wb_world` 不依赖 `wb_path`、`wb_path` 依赖 wb_core+wb_api+wb_data、`wb_save` 允许 wb_world、`wb_app` 允许 wb_sim；BL §4.3：`wb_world` 允许 wb_path、`wb_path` 仅 wb_core、`wb_save` 不含 wb_world、`wb_app` 不含 wb_sim）；④存档段表（C-03：0–22，含 18C 元素、16C 天气、16D 信仰、11 jobs_ops；BL §4.6：0–28，20 mod_data/21 narrative/22 external/23 weather/24 faith/25 elem_layer/26 ops/27 ecology/28 edit_history）；⑤阶段数（C-02：8 阶段 + Publish I/O 子步；BL §4.2：9 阶段含 publish=9）。此外 `DECISIONS-BASELINE.md` §4.0 仍写“CONTRACTS-R0.md 尚不存在”，§7.2 请主进程“建/指定 CONTRACTS-R0.md”，而 CONTRACTS-R0 §0 说“以本文件 v0.1 为准”、DECISIONS-BASELINE §4.0 说“若另存，内容以本节为准”——直接权威冲突。
- **证据**：`CONTRACTS-R0.md:33-56, 161-256, 363-479, 480-605, 684-699`；`DECISIONS-BASELINE.md:727-760, 790-860, 936-1000`。
- **影响**：R1 全部章节；尤其 00/02/03/04/12/13/19/21/23；D-01/D-03/D-06/D-10。
- **建议修法**：主进程在 R1 波 1 前发布唯一 v1.0 契约（建议以 CONTRACTS-R0 的技术表为骨架，吸收 DECISIONS-BASELINE 的 BL-C-01…27 语义与 P0-1…6 结论）：①字段偏移采用 CONTRACTS-R0 C-01 零填充布局；②SystemId 采用 C-02 十六进制表，废弃 BL §4.2 顺序表；③crate 表二选一并写清 `wb_world↔wb_path`、`wb_app` 与 `wb_sim` 门面、`wb_script` deferred；④存档段采用 C-03 的 0–22+子区（或统一采用 0–28，但只能一套），同步 12/13/19/21/23/24；⑤阶段统一“8 阶段主键 + Publish I/O 子步 + 9 行预算映射”；⑥删除 DECISIONS-BASELINE §4.0 的过时“不存在”声明，统一“以主进程确认版为准”。

**RT-02｜16 B 热层注册表多口径并存，且 state/flags 位分配被多个专题争用**
- **问题**：A-01（10 字段/14 B，写 16 B）与 D-01（11 字段/15 B，无 resource，state 位 4–7 保留）已落后于 R-WG §1.1.2/§1.1.6、PERF_BUDGET §3.1、CONTRACTS-R0 C-01、DECISIONS-BASELINE §4.1 的 12 字段（含 resource）与 `state[7:4]=stage`；theme-01 修订稿（18:35，按 A-01/D-01）又写回 11 字段/保留位；theme-02 L207/210/297/482 仍写 `flags.FIRE/ICE`、`rsv`，且 L482 的 R1 修订指令是“state 火/冰位并入 flags（bit2 ICE、bit4 FIRE）”，与 A-01/D-01 完全相反；theme-02 L208/theme-18 L199 仍写 `flow_dir` 0..7 或 8=无下游；R-WG §1.1.2 表仍写“高 3 位方向（0–7，8=无下游）”；R-WX WX-02 要 `state` 位 4–5 雪/6–7 ground_mod、`flags` bit7 FLOOD、flags ICE/FIRE 派生镜像、rsv 填 RUIN——与 C-01 `state[7:4]=stage`、flags SPARE4/SPARE7、无火/冰镜像冲突。另 PERF_BUDGET §3.1 含 `resource` 但不含 stage，DECISIONS-BASELINE §4.1 偏移不对齐（elev@1–2），D-01 未列 `TerritoryChunk` 暖层。
- **证据**：`CONFLICT_ADJUDICATION.md:5-10, 59`；`theme-01:13, 67-76, 318-324`；`theme-01.appendix.md:28, 42-49`；`theme-02:117, 207-212, 297, 482`；`theme-18:199`；`research-worldgen-climate-gridphysics.md:52-58, 95-118`；`research-weather-disaster-powers.md:1385`（WX-02）；`PERF_BUDGET.md:122`；`CONTRACTS-R0.md:33-104`；`DECISIONS-BASELINE.md:735-760`；`INBOX.md:516`（vol-02 decision-request ①④⑤）。
- **影响**：A-01/D-01/D-08；02/03/04/08/12/13/19/21 章；PERF_BUDGET 内存口径；world_hash/存档。
- **建议修法**：发布 D-01r（或 A-01 修订）并同步所有文件：①12 字段含 `resource u8`，零填充布局按 CONTRACTS-R0 C-01（biome 0, resource 1, elev 2–3, water 4, moist 5, temp 6, veg 7, tree 8, flags 9, flow_dir 10, state 11, owner 12–15）；②`state[1:0]=fire`、`[3:2]=ice`、`[7:4]=stage`；③`flags` 位表 bit0 FRESH、1 BRACKISH、2 SNOW、3 BRIDGE、4 SPARE4、5 ROAD、6 LAKE_OUTLET、7 SPARE7；④R-WX 21 章改为：雪=`flags.SNOW`，ground_mod/盐碱/污染/码头等若需占用 SPARE4/SPARE7 必须走 C-01 变更流程，不得复制火/冰到 flags，不得占用 state[7:4]；⑤`flow_dir` 统一“低 5 位 level、level=0 整字节 0、高 3 位方向仅 level>0 有效”，废弃“8=无下游”；⑥D-01/A-01/SHARED_CONTEXT/theme-01/02/18/R-WG/PERF_BUDGET 全部改引 C-01；⑦`TerritoryChunk` 5 B/格暖层写入 D-01；⑧`grazed` 衰减统一 10 tick（或 4 tick，但只能一个）。

**RT-03｜D-09/C-04 与 I-01 裁决冲突：`wb_script` 到底建不建？`OnThink→Intent` 是否超出 C-04？**
- **问题**：I-01 verdict 明确“B adopted；C-lite deferred（不建 `wb_script` crate、不公开 ABI、不承诺兼容）；D 后置”；但 D-09 仍按“已存在”描述 `wb_script` 依赖与行为；CONTRACTS-R0 C-02/SYS-0004 `SCRIPT`、C-03/CRATE-06 `wb_script`（L2 crate，owner 23/20）、C-04/BUD-SCRIPT/GATE-13 都把它当在建；volume-05 CRATE 表列 `wb_script`（可选）；R1 简报 02 章要求“新增 wb_script”；I-03 探索稿也把 `scripts` 段/`wb_script` 纳入方案 D。且 C-04 只允许四类扩展（条件纯函数/权重数据/Effect 回调/元数据），D-09 的 `OnThink(interval)→Intent` 是实体级决策替代，I-01 辩论摘要自认“探索的实体级 think 替代、on_cycle 提案超出 C-04（核心冲突，交锋 4）”。
- **证据**：`synthesis/ideas/I-01-scriptable-creature-api/verdict.md:4, 13-18, 34`；`debate-SUMMARY.md`（“核心冲突，交锋 4”）；`CONFLICT_ADJUDICATION.md:55, 67`；`CONTRACTS-R0.md:193, 381-389, 504-509`；`R1_CHAPTER_BRIEFS.md:221, 413`；`volume-05:197-207`；`I-03 exploration.md:492-495, 588-590`。
- **影响**：C-04、D-09、I-01、I-03；02/05/13/20/23 章；`wb_api`/`wb_script` crate 边界；预算 BUD-SCRIPT。
- **建议修法**：统一为“I-01 B adopted；C-lite deferred，不建 `wb_script` crate、不公开 ABI、预算 0”；D-09 改为“预留端口/未来 C-lite 边界契约（deferred）”；CONTRACTS-R0 C-02/SYS-0004 标“预留（未启用）”、C-03/CRATE-06 标“deferred（不在 M0–M1 建）”、C-04/BUD-SCRIPT 标“未启用=0”、GATE-13 标“待激活（未来）”；R1 02/13/23 章写“端口预留，不建 crate”；若保留 `OnThink→Intent` 作为未来设计，须注明“超出 C-04 四类，需 I-01 重访条件满足后新裁决”；`wb_api` 只保留 Observation/Intent/Effect 纯类型与 `HookHost` 接口，并明确 `emit_command` 仅限 Mod 钩子/宿主校验。

**RT-04｜D-02 积分等价条件与 D-10/PERF_BUDGET/CONTRACTS-R0/DEMO 冲突，且无 fallback/默认关闭**
- **问题**：D-02 要求 Integrated 与逐步精算等价或过独立等价测试，否则不得启用；但 D-10/PERF_BUDGET 把“活跃块精算+远区积分”作为 2048² 8 ms（全图 CA 7.74 ms=96.8%）与 1024² 4 ms 的唯一可行路径；CONTRACTS-R0 C-02/SYS-0018 与 freq.ron 已把 `INTEGRATE` 列为每 8 tick 活跃系统，未标默认关；D12-08/DEMO DA-11 允许“误差界内”，而 D9 要求同 tick `world_hash` 相等；原型只验证了脏块跳过/并行/全量逐字节一致（EV-P16），未验证积分补结；D-02 未写 fallback（D12-08 的“延迟结算”）；volume-05 correction 建议默认档 P1 先只启用脏块跳过+分频，把积分留到 P2。
- **证据**：`CONFLICT_ADJUDICATION.md:60, 68`；`theme-12:225-232`；`DEMO_VALIDATION_PLAN.md:399, 514-519`；`CONTRACTS-R0.md:202, 300-310, 506-509`；`prototype-results.md:20-34, 57-66`；`INBOX.md:514`。
- **影响**：D-02、D-10、C-02、C-04、13 章、26 章 DA-11、12 章 D9。
- **建议修法**：D-02 增补：①`INTEGRATE` 默认关闭，仅在 DA-11 严格等价（同 tick `world_hash` 相等）通过后启用；②fallback=`DeferredSettlement`（每 tick 同函数、固定工作量分帧；不改变语义，只推迟完成），并据此重算 2048²/1024² 预算或接受降档；③删除“误差界”作为哈希等价替代（误差界只用于非哈希统计/观测）；④C-02/SYS-0018 标“默认关/待 DA-11”；C-04/GATE-04 把“积分补结==逐步精算”标“未通过则禁用”；⑤DEMO DA-11 失败分支写明“禁用积分，切 DeferredSettlement 或降档”。

**RT-05｜D-06/D-10 路径预算 GAP-P17 未闭合 + 墙钟预算违反固定工作量原则 + C-04 擅改 PB 预算**
- **问题**：D-06 写 `1ms/tick PathQueue`、`A* 384/2048`；PERF_BUDGET §3.3 planning 0.80 ms（路径 ≤0.50+效用 ≤0.30）与 1.0 ms 冲突，GAP-P17 仍开放；CONTRACTS-R0 C-04 §4.2.1 单方面改为 planning 1.00 ms（0.30+0.70，守卫 1.00 ms），并把 perception 1.00→0.75、commit 0.60→0.40、cycles 0.40→0.35、events 0.20→0.15、publish 0.40→0.25，纳入 2b 0.50 ms 后保持 4.00 ms；commit 0.40 ms < EV-P09 10,000 移动≈0.47 ms，perception 0.75 ms 落在 0.5–1.1 ms 推算上界，均无实测；C-04/GATE-08 用墙钟 `path_ms_p95≤1.0 ms` 作硬门禁，与 D-02/theme-11/PERF_BUDGET §0.3“逻辑预算=固定工作量、墙钟只遥测”冲突；固定工作量数值三套（D-06 384/2048；C-04 SLICE=64/MAX_PENDING=4096；volume-03/05 256 请求/tick、512 扩展/请求、硬上限 2048、流场 4096 节点/tick）；A* 长距 prototype 944/1000 超 384、598/1000 超 2048，2048 不是长距解，D-06 未写适用范围。
- **证据**：`CONFLICT_ADJUDICATION.md:64, 68`；`PERF_BUDGET.md:156, 171, 255`；`CONTRACTS-R0.md:480-605`（C-04 §4.2.1/§4.3/§4.6）；`prototype-results.md:39-42`；`volume-05:386-391`；`INBOX.md:518`。
- **影响**：D-06、D-10、GAP-P17、GAP-P15；09/13/14/26 章；PERF_BUDGET §3.3。
- **建议修法**：主进程正式裁决 GAP-P17/P15 并更新 D-06/D-10/PERF_BUDGET：①逻辑调度用固定工作量：`PATH_REQUESTS_PER_TICK=256`、`ASTAR_EXPANSIONS=384（局部）/512（一般）/硬上限 2048`、`SLICE_EXPANSIONS=64`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`；②墙钟 0.70/1.00/4.00 ms 只做遥测与 UI 守卫，不作为完成条件；③明确 384/2048 仅局部/短途，长途走流场或 32×32 Portal 粗图、`Unknown≠No`；④C-04 的预算重分配（perception/commit/cycles/events/publish 下调）须主进程确认并标 `[推算/待实测]`，不得写成已冻结/覆盖 PERF_BUDGET 而未登记；⑤若保留 planning 1.00 ms，写明“Path 0.70 典型/1.00 硬守卫”与借用规则，并重算 2b 0.50 ms 的总账。

**RT-06｜D-04 锁步缺少 L2/内容哈希门控，照搬 34 常数且与 theme-12 D12-05 路线冲突**
- **问题**：theme-12 D12-05 建议 P1 联机若进主线先做权威主机+事件镜像+按需增量快照，P2 锁步仅在“L2 跨平台哈希通过、内容可锁定、已有周期 StateHash 与 .wse 式 dump”后再评估；D-04 采纳 theme-14 把锁步设为 P2 默认、状态同步/权威主机镜像降为“仅备选与观战”，未写 L2/内容锁定/StateHash 门控；D-02 L1 是“同构建×同平台”，D-04 各端重算若跨 OS/CPU/构建需 L2/L3 或同平台/同 build_hash；DECISIONS-BASELINE P0-1 称“联机 P2 锁步用 L1（同构建）即可”过于乐观；D-04 的 48KiB/50,000/120s/总大小上限来自 34-worldbox-multiplayer，未按本作存档规模换算（48KiB×2/tick=960KiB/s：8/32/64MiB≈8.5/34/68s；若每 tick 1 块则 64MiB≈136s>120s；`total_bytes≤512MiB` 远宽于 8/32/64MiB 存档上限，volume-05 §11 第 10 条已提醒）；未写 Mod 非确定/不同 `rule_hash` 房回退权威主机。
- **证据**：`CONFLICT_ADJUDICATION.md:62`；`theme-12:199-207`；`theme-14:132-193`；`CONTRACTS-R0.md:420-430`（TYPE-15/16）；`volume-05:690, 863`；`DECISIONS-BASELINE.md:926-930`。
- **影响**：D-04、D-02、P0-1；12/14/23 章；联机快照/重连。
- **建议修法**：D-04 增补：①P2 锁步准入门控——同 `build_hash`+同平台/架构或 L2 通过；`data_hash`/`rule_hash` 一致；周期 `StateHash`；`.wbd` 失步 dump；Mod 不一致房自动切权威主机状态同步；②状态同步/权威主机镜像改为“非确定/跨平台/Mod 房/观战的合法回退路线（`Authority` 可切换）”；③按档位定义 `max_snapshot_bytes`（默认 8MiB/大档 32MiB/压力 64MiB 级），重算 48KiB/每 tick 2 块/120s 最坏重连时长（2048²/压力档提至 ≥180s 或提高分块/速率）；④D=2 可配 1–4；⑤快照必含 RNG 根/子流、`chunks_state`（SimMode/last_tick）、暖层/元素层稀疏位图、mod_data；⑥P0-1 改为“锁步需同平台同构建或 L2，跨平台用 L2/L3 或回退权威主机”。

**RT-07｜D-07 内部自相矛盾、Auto-Evo 随机/调度未闭合、“离屏”违背镜头无关、grazed 衰减冲突**
- **问题**：D-07 句③“仅离屏生态区做年度/代际后台 Auto-Evo-lite”与末句“默认不跑 Auto-Evo，代际演化仅作可选显式种子层”冲突；CONTRACTS-R0 C-02/SYS-0076 写“EVO period 400（可选，默认关）”；“离屏”是相机语义，违背 C-03/D-02“LOD 不由镜头决定”；随机只写 `hash(worldSeed, 用途, 代, 区域, 物种)`，漏 `step`、按 `(speciesId,variantId)` 排序归约、区域子种子（theme-10 冲突 5 要求）；“入档 PRNG 子流”与无状态哈希并列未定边界；“后台”若按墙钟线程推进会产生时序依赖；`grazed` 衰减 CONTRACTS-R0/R-WG 为 10 tick、theme-02 INBOX 为 4 tick；群系语义与 theme-02/volume-02 的“命中即 break”冲突（见 RT-08）。
- **证据**：`CONFLICT_ADJUDICATION.md:65`；`theme-10:132-187`；`theme-02:123-192`；`CONTRACTS-R0.md:109, 242`；`INBOX.md:225-228, 516`；`volume-02:26`。
- **影响**：D-07、D-02、C-03；02/04/10/12/13 章；Auto-Evo 确定性。
- **建议修法**：重写 D-07：①默认关；可选开启时仅在 `Background/Periphery` 持久分区、每 400 tick 固定工作量批处理（EVO SYS-0076）；②随机 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step, salt)` + 按 `(speciesId,variantId)` 稳定排序归约 + 每区域独立子种子；有状态子流仅用于顺序抽样且入档；③开启须 `data_hash`/规则版本入档、固定种子 100 代金样；④删“离屏”改“持久分区/聚合层”；⑤统一 `grazed` 衰减 10 tick（或 4 tick，只一个）；⑥群系语义统一见 RT-08。

**RT-08｜群系匹配语义冲突：D-07“后者覆盖” vs theme-02/volume-02“显式 priority + 命中即 break”**
- **问题**：D-07 与 DECISIONS-BASELINE §3.2.2 定“后者覆盖（songs-of-foss 最后匹配生效、`rocky-wasteland` 必须首位；04 草案‘第一匹配’写法须改）”；theme-02 冲突 2 却裁“生成期单标签（有序谓词+显式优先+兜底+可达性测试）……04 的 recalculate-biomes 必须改成显式 priority、命中即 break”；volume-02 摘要写“自研显式 `priority` + 命中即 `break` + 兜底”并称“D-07 已录”——若“命中即 break”（first match），兜底必须最后而非首位；两套语义相反，R1 04 章/26 章测试会写出不同结果。
- **证据**：`CONFLICT_ADJUDICATION.md:65-66`；`DECISIONS-BASELINE.md:713`；`theme-02:133-140`；`volume-02:26`；`theme-01:123-130`；`R1_CHAPTER_BRIEFS.md` 04 章（“注意 04-songs-of-foss 实为后匹配覆盖”）。
- **影响**：D-07、D-08；04 章、26 章群系测试、theme-02/volume-02。
- **建议修法**：主进程二选一并写入 D-07/04 章：**案 A（保留 D-07 事实）**——有序表按优先级升序、后者覆盖（无 break），`rocky-wasteland` 为首位兜底，显式 priority 用“越后越高”并配可达性测试；**案 B（自研重写）**——显式 priority 降序、命中即 break、兜底放最后，并在文档中明确“这是自研新语义，不是 songs-of-foss 原语义”。无论哪案，同步 theme-02、volume-02、D-08、R1 04 章伪代码/测试，删除“D-07 已录 priority+break”的错误表述。

### P1（建议处理）

**RT-09｜DR-02/DR-04/DR-06 数字治理未落地：EV-P 未入台账、原型戳三套、缺 fixture/test 字段**
- **问题**：EV-P01…P16 只在 `PERF_BUDGET.md` §2.1/§2.4 与 `prototype-results.md`；`evidence-ledger.md` §7 仍为占位示例 EV-P01…P03，§8 未合入；`prototype-results.md` 未按 §7.1 改为“详见 EV-Pxx”；DR-04 六档无“原型实测”，导致 `【原型实测·开发机】`/`【原型实测】`/`【代码事实】+[原型未迁移]`/`【实测·sim-core】` 多套写法；EV-P 行缺 fixture/test/report 字段，R3 按 §6.3 会判 `unbound_prototype`。
- **证据**：`evidence-ledger.md:356-377, 307`；`PERF_BUDGET.md:93-115, 297`；`R1_CHAPTER_BRIEFS.md:101`；`prototype-results.md:1-78`；`volume-05` correction。
- **影响**：DR-02/DR-04/DR-06；R1 全部数字引用；R2/R3 检查。
- **建议修法**：台账 owner 合入 EV-P01…P16（补 fixture/test/report/口径）；DR-04 增第七档 `【原型实测·开发机】` 并统一；`prototype-results.md` 改摘要+链接；R1 简报 §1.6/§1.7 同步。

**RT-10｜专题稿旧口径回填未完成（theme-02/18/01/03/R-WX/R-WG）**
- **问题**：theme-review Round1 只修了 theme-01 的 R1-01（A-01 冲突），但 theme-02 L207/210/297/482 仍以 flags.FIRE/ICE、rsv 为准且 L482 指示 R1 把 state 并入 flags；theme-18 L199 仍 flow_dir 0..7/8=无；theme-01 修订稿按 A-01/D-01 写 11 字段/保留位，与 CONTRACTS-R0 12 字段/stage 不一致；theme-03 的 ElemChunk 仍有 4 套写法（R1-02）；R-WG §1.1.2 仍“8=无下游”、§5.5 CellFields 偏移不对齐；R-WX WX-02 与 C-01 位表冲突。R1 04/19/21/23 章若直接读专题稿会带错口径。
- **证据**：`theme-02:207-212, 297, 482`；`theme-18:199`；`theme-01:67-76, 318-324`；`theme-03:158, 215, 479, 510-522`；`research-worldgen-climate-gridphysics.md:52-58, 95-118, 911-920`；`research-weather-disaster-powers.md:1385`。
- **影响**：A-01/A-02/D-01/D-07；02/03/04/18/19/21 章。
- **建议修法**：主进程在 R1 前发一次“专题回填清单”：theme-01 改 12 字段/stage/SNOW；theme-02 删除 flags.FIRE/ICE/rsv 与 L482 反向指令，改引 C-01；theme-18 改 flow_dir 新编码；theme-03 按 C-01/W-02 冻结 ElemChunk；R-WX 21 章按 C-01 改位表；R-WG 加“已由 C-01 取代”的勘误注。

**RT-11｜ElemChunk 字段/内存/v1 数量与粗格空气场分辨率冲突**
- **问题**：`ElemChunk`：CONTRACTS-R0 W-02 `kind+aux+temp_cx10` 4 B + 瞬态 `moved` 128 B（4.125 B/格）；DECISIONS-BASELINE §4.1 `kind+aux+temp i16` 4 B 入段 25；volume-02 `kind+life+aux+temp_idx` + `present` 128 B + `moved` 128 B（4.25 B/格）；theme-03 有 `{kind,state,aux,pad}`、`stamp u8/u16`、块级 generation 四套；PERF_BUDGET 写 4.125 B/格；v1 元素数 theme-03 MVP 10 种 vs R-WG/CONTRACTS-R0/R1 简报 24 种。粗格空气/热场：CONTRACTS-R0 C-02/SYS-0013/R-WG §4.5 用 `CELL=4`（1024²→256²，PERF_BUDGET 冷层 3 MiB）；theme-03 冲突 3/volume-02 建议 16×16 瓦片粗格（1024²→64×64，约 64 KiB）且 volume-02 明确请主进程裁决。
- **证据**：`CONTRACTS-R0.md:27, 110, 197-198`；`DECISIONS-BASELINE.md:752`；`theme-03:158, 215, 391-400, 479, 510-522`；`volume-02:99, 114, 516`；`PERF_BUDGET.md:122`；`R1_CHAPTER_BRIEFS.md:374-376`。
- **影响**：A-02、D-01、D-10；19 章、13 章内存/预算、12 章存档。
- **建议修法**：主进程裁决：①冻结 ElemChunk 为 CONTRACTS-R0 W-02 或 volume-02 方案（建议 `kind+aux+temp_cx10` 4 B + 瞬态 `moved`，或 `kind+life+aux+temp_idx` 4 B + present/moved；二选一并同步 memory 4.125/4.25 B/格）；②v1 元素数统一为 24（theme-03 MVP 10 作为里程碑子集）；③粗格空气/热场：MVP 不做，Phase 2 采用 16×16 瓦片（64×64）或 `CELL=4`（256²）之一，并据此改 PERF_BUDGET 冷层内存与 C-04/ENV-02 的 `field_cells` 上限（若 256²，16,000/tick 只覆盖 1/4 格，需说明活跃子集）。

**RT-12｜world_hash 对懒分配层（EcoDynamic/ElemChunk/TerritoryChunk）的规范化未定义**
- **问题**：C-01 INV-06 说 allocated 全零与稠密全零等价；但 §1.7 存档口径说 world_hash 覆盖“已分配暖层数组”，不含“未分配暖层零值占位”；ElemChunk 空块要 `present` 全 0 持续 400 tick 才回收（volume-02），EcoDynamic 全零且无恢复需求才释放；同一语义状态因分配历史不同哈希可能不同，破坏 D9 镜头/活跃块无关与存读档哈希相等；另 flags/state 保留位、SPARE4/SPARE7、填充位若未强制 0，也会污染哈希。
- **证据**：`CONTRACTS-R0.md:109-115, 144-158`；`DECISIONS-BASELINE.md:756-760`；`volume-02:232`；`theme-12:225-232, 328-368`；`DEMO_VALIDATION_PLAN.md:399, 533`。
- **影响**：D-01、D-02；12 章 world_hash/D9、13 章、19 章。
- **建议修法**：C-01/W-06 增补“哈希规范化”：空已分配块按未分配处理，或在阶段 8 计算哈希/存档前确定性压实；保留位/填充/SPARE 恒 0 并断言；增加 `warm_sparse_hash_equiv`（allocated-zero vs unallocated 哈希相等）、`elem_empty_hash_equiv`、`save_load_hash_equiv` 测试；明确暖层分配位图是否入档/入哈希。

**RT-13｜D-03 crate 依赖表双稿 + Bevy 版本规则 + I-03 旧单链/`wb_content`**
- **问题**：CONTRACTS-R0 C-03 与 DECISIONS-BASELINE §4.3 crate 表多处不同（见 RT-01/D-03）；D-03 仍写“Bevy 0.20.1（或锁 =0.18.1）”未给选择规则；I-03 探索稿仍写旧单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_content → wb_core`，与 D-03 冲突；I-03 推荐 `wb_content` 取代/升级 `wb_data` + `wb_content_gen`，与 theme-13/D-03/CONTRACTS-R0 的 `wb_data` 冲突；I-03 称 theme-13 不存在已过时（theme-13 18:36 落盘）。
- **证据**：`CONFLICTS` 见 `CONTRACTS-R0.md:363-402`、`DECISIONS-BASELINE.md:790-815`；`CONFLICT_ADJUDICATION.md:61`；`theme-19:164-180`；`I-03 exploration.md:495`；`INBOX.md:492-498`。
- **影响**：D-03、I-03；02/13/20/23 章；crate 门禁。
- **建议修法**：合并 crate 表为一套（推荐 C-03 分层表）；D-03 补“新仓库 Bevy 0.20.1；已有 0.18 代码锁 =0.18.1；0.19 不推荐；升级独立 PR 重跑截图回归”；I-03 辩论前按 theme-13+D-03 修订，`wb_data`/`wb_content` 由主进程择一（建议保留 `wb_data`，`wb_content` 作别名），`wb_content_gen` 按 theme-04 冲突 9 分阶段。

**RT-14｜D-05 价格 Q12 i32 溢出、T3 稳定度双 owner、与 theme-15 共享账本未写**
- **问题**：theme-09 P1 用 `i64 Q12`、P10 范围 [1,2^24]；DECISIONS-BASELINE P0-3 用 `Price(i32)`（i32 Q12 最大 524,288≈2^19），按 [1,2^24] 会溢出；T3 稳定度/税公式在 theme-08 C4/P3 与 theme-09 P10 各写一套；CONTRACTS-R0 C-02/SYS-0071 `TAX` owner 08；D-05 未写 09/15 共享 `RecipeDef`/`Stock`/账本（theme-15 INBOX 要求）；16 商品 vs G≤24 需明确 16 为 v1。
- **证据**：`theme-09:121-165, 325-348`；`DECISIONS-BASELINE.md:936-946`；`theme-08:171-180, 297-326`；`CONTRACTS-R0.md:242`；`INBOX.md:406-423`。
- **影响**：D-05；08/09/11/15 章；经济数值确定性。
- **建议修法**：D-05 增补：①价格统一 `i64 Q12`（或上限降为 ≤2^19 并全文改）；②置信度 +1/365 每 40 tick；③T3 稳定度/税由 08 章唯一实现，09 只消费接口；④09/15 共享 `Stock`/`RecipeDef`/账本；⑤16 商品 v1、24 上限；⑥P0-4 措辞“Coin 为 T2 普通商品，铸币/货币工资/汇率不进主线”。

**RT-15｜确定性等级命名与 L2/L3 映射混乱，且与 LOD/测试层重名**
- **问题**：D-02 定义 L1=同构建/同平台/同种子/同命令；L2=跨平台/跨构建（LUT/libm）；L3=全定点热点；但 theme-12 D12-03 标题把“全定点跨平台”叫 L2；theme-review R1-04 映射“Tier 2 = L2（全定点/自研数学）”且漏 L3；theme-review §6 提醒 9 同；PERF_BUDGET/C-04 用 L0–L3 表 LOD；R1 14 章用 L1–L9 表测试层；CONTRACTS-R0 HASH-01 规则⑥写“LOD 档位（L1 Loaded/Settled/Periphery/Background）”，与确定性 L1 重名；glossary 无 DetL1/L2/L3 条目。
- **证据**：`CONFLICT_ADJUDICATION.md:60`；`theme-12:180-190`；`theme-review-round1.md:198`（R1-04）、§6 提醒 9；`PERF_BUDGET.md:193`；`CONTRACTS-R0.md:355-360`。
- **影响**：D-02、D-04、C-03；02/05/12/13/14/27 章。
- **建议修法**：统一为“确定性 DetL1/DetL2/DetL3（或写作‘确定性 L1/L2/L3’）”；LOD 用 `LOD0–LOD3`；测试层用 `T0–T9` 或 `TestL1–L9`；根因 `L-xx` 保留；修改 theme-12 D12-03 标题、R1-04 映射、CONTRACTS-R0 规则⑥；glossary 增 T159+ 条目。

**RT-16｜D-08 物理宣称与 02/04 章影响需写清边界**
- **问题**：D-08 结论正确但表述不完整：24-alien 应写“12 功能类型（枚举 14 含 Base/Void）”；02-gaia-maker 应写“无风带/洋流/季节”；“轻物理+数据表群系”不等于可引用 26/05 的物理公式；04 章的 `lapse=0.35`、`sweep_line` 雨影、`wind.dir` 是我方设计模型，05 的温室/热传导只作反例，二阶段 EBM 需 SI 单位/守恒/量纲测试（volume-02 §5.4）；群系语义与 D-07/theme-02 冲突见 RT-08。
- **证据**：`CONFLICT_ADJUDICATION.md:66`；`theme-01:95-101`；`theme-02:172-177`；`theme-10:180-186`；`volume-02:488`；`INBOX.md:514`。
- **影响**：D-08；02/04/21 章；世界生成与气候研究引用。
- **建议修法**：D-08 补全三点；02/04 章写“轻物理为我方设计、非物理复现”；05/26 只作反例；二阶段 EBM/碳氧仅在独立模式且过 SI/守恒/量纲测试；`lapse=0.35` 单源写入 `worldgen.ron`；群系语义按 RT-08 统一。

**RT-17｜D-01/A-02 暖层/元素层接口与 C-01/C-03 未对齐**
- **问题**：D-01 未列 `TerritoryChunk`（5 B/格暖层，settlement_owner 入档、dist 派生）而 PERF_BUDGET/CONTRACTS-R0 W-03 已计入；A-02 称“独立 crate `wb_world::elem`”实为模块；A-02“只经 HeatSources/water/Burns 三接口”与 R-WG 桥接写 `state.ice`、`flags.SNOW`、`state.fire` 及“元素改 tile 走 `WorldMap::edit`”不完全一致；C-03/CRATE-05 把 `wb_world::elem` 作为 `wb_world` 模块；C-01/W-02 的 ElemChunk 与 C-01/W-03 的 TerritoryChunk 需在 D-01/A-02 中引用。
- **证据**：`CONFLICT_ADJUDICATION.md:15, 59`；`CONTRACTS-R0.md:105-115, 373-380`；`research-worldgen-climate-gridphysics.md:525-540`；`PERF_BUDGET.md:122`；`DECISIONS-BASELINE.md:752-756`。
- **影响**：A-02、D-01；19/04/12/13 章；world_hash/存档。
- **建议修法**：D-01 增列暖层 `EcoDynamic`/`ElemChunk`/`TerritoryChunk`（均引用 C-01/W-*）；A-02 改“`wb_world::elem` 模块”；把交互接口写成“三接口 + `WorldMap::edit` 桥接（state.ice/flags.SNOW/state.fire 等受控字段）”；统一 ElemChunk/TerritoryChunk 字段与段号（见 RT-01/RT-11）。

**RT-18｜I-02/I-03 状态与边界治理（预算口径错误、crate 命名、脚本段）**
- **问题**：裁决文件仍写 I-02/I-03“探索在飞”，实际 exploration 均已完成（18:40/18:42）；I-02 用 100 ms/tick 算“1.1%”，但默认档单步 P95 4 ms（planning 0.80 ms），1.1 ms/tick≈27.5% 单步，会挤爆 planning；I-02 的 `wb_intuition` 不在 crate 表；MLP 浮点/AVX2 vs 标量路径与 L1/L2 冲突；I-03 推荐 `wb_content`/`wb_content_gen`、`mod.ron` 的 `scripts` 段、旧单链依赖，均与 theme-13/D-03/I-01 冲突；I-03 称 theme-13 不存在已过时；IDEAS_REGISTRY 仍标 I-01 open。
- **证据**：`CONFLICT_ADJUDICATION.md:73-74`；`INBOX.md:480-498`；`I-02 exploration-SUMMARY.md`；`I-03 exploration.md:492-495, 588-590, 625-634`；`IDEAS_REGISTRY.md:5-7`。
- **影响**：I-01/I-02/I-03；02/05/13/20/23 章；crate 表。
- **建议修法**：更新裁决/登记表状态为“探索完成，待辩论”；I-02 辩论前冻结约束（不得每 tick 全量、不得在线学习、不得模型定合法性、不进 GPU、权重入 `data_hash`/`rule_hash` 且确定性、按 4ms 与 planning 0.80ms 评估、新增 crate 走变更）；I-03 辩论前按 theme-13+D-03 修订（删旧单链、`wb_data`/`wb_content` 择一、`scripts` 段 deferred、生成器分阶段）；更新 IDEAS_REGISTRY 与裁决文件“待裁决队列”。

**RT-19｜I-01 重访条件可操作性不足、阈值与辩论不一致、script-bench 状态过时**
- **问题**：I-01 verdict 的 4 条重访条件要求“全部满足才评估”，但条件 3 依赖 `prototype/script-bench（在飞）`，现源码已建（18:36）但 `results/` 为空；缺“谁收集 ≥5 用例、谁写 script-bench、何时评审（M4/M8）、失败退出标准”；debate 摘要为“≥2–3 个独立需求”“8 次/刻 ≤0.1ms”，verdict 改为“≥5 个用例”“0.2–0.4ms/4ms”，未记录变更理由；D-09 的 `OnThink→Intent` 超出 C-04，重访时需先解 C-04 解释；I-01 verdict 写“不建 crate、不公开 ABI”，与 D-09/CRATE-06 冲突（见 RT-03）。
- **证据**：`I-01 verdict.md:13-18, 28-34`；`debate-SUMMARY.md`（升级触发/硬约束）；`PERF_BUDGET.md:78, 241`；`CONTRACTS-R0.md:193, 381-389, 504-509`；`prototype/script-bench/`（results 空）。
- **影响**：I-01、C-04、D-09；02/13/23 章。
- **建议修法**：verdict 增补可验收重访清单：`M4/M8` 里程碑检查；script-bench 出数且 ≤0.2–0.4 ms/4 ms（或按 4 ms 预算重定）、确定性/回放通过；≥5 用例由 20/23 章 owner 登记；数据 DSL schema v1 冻结；C-04 解释冲突解决；独立排期确认；注明阈值由辩论 2–3/0.1 ms 上调；与 D-09/C-03/volume-05/R1 02/13/23 标 wb_script deferred 对齐。

**RT-20｜阶段数 8 vs 9 与 Publish 归属未统一**
- **问题**：CONTRACTS-R0 C-02 用“8 阶段 + Publish I/O 子步”（C-02/STAGE-01..08、STAGE-IO）；DECISIONS-BASELINE §4.2 用 9 阶段（1..8 + 9 publish）；volume-05 用 8 阶段 + 发布为阶段 8 I/O 子步、预算保留 9 行；PERF_BUDGET/R1 简报/草案 13 用 9 行；C-04/STG 用 8 阶段 + STG-PUB；D-03 只说“固定阶段管线”未定编号。
- **证据**：`CONTRACTS-R0.md:165-182`；`DECISIONS-BASELINE.md:775-788`；`volume-05:151-164, 855`；`PERF_BUDGET.md:149-162`；`R1_CHAPTER_BRIEFS.md:248-258`。
- **影响**：D-03；02/05/12/13/26 章；阶段预算/哈希/测试。
- **建议修法**：统一表述为“8 个模拟阶段（1 Command…8 Event）+ Publish 作为阶段 8 末尾 I/O 子步（不编第 9 模拟阶段）；预算表保留 9 行映射（publish 0.25 ms）”；同步 DECISIONS-BASELINE/volume-05/PERF_BUDGET/13 章/CONTRACTS-R0。

### P2（记录观察）

**RT-21｜D-06 A* 384/2048 的适用范围与降级梯需在裁决中写明**
- **问题**：prototype 长距（octile≈150、20.2% 障碍）median 扩展 2525、944/1000 超 384、598/1000 超 2048；2048 硬上限仍会让约 60% 长距查询返回 Unknown；D-06 只写“A* poll（384/2048）”，未写“仅局部/短途，长途走流场或 32×32 Portal 粗图”；未写 `No` 与 `Unknown` 严格区分（R1 简报 09 章已要求）；降级梯（重试/换目标/放弃/直线/等待）在 D-06 中未列。
- **证据**：`prototype-results.md:39-42`；`CONFLICT_ADJUDICATION.md:64`；`theme-07:187-225, 313-351`；`R1_CHAPTER_BRIEFS.md:284-287`；`volume-05:391`。
- **影响**：D-06；09 章、13 章 BUD-PATH。
- **建议修法**：D-06 增补“384 默认/512 一般/2048 硬上限只用于局部 A*；长距必须流场/32×32 Portal；`Unknown≠No`；降级梯按 09 章”；标注 2048 对长距不足、生产 Dijkstra 更慢 `[待验证]`。

**RT-22｜常量与历法冲突：DAY_TICKS=240 vs 400 tick/年、种子写法、L01–L40、grazed 衰减、时间轮桶数**
- **问题**：DR-05 同时沿用 `400 tick=1 年` 与 `DAY_TICKS=240`，一年只有 400/240≈1.67 天；theme-05 解释 DAY_TICKS 仅光照/HUD，但 DR-05 原文未写，theme-15 要求锁定“1 游戏日=N tick”并同步健康/需求/疾病/腐化速率；DR-05“对照种子 135/136/3271/1024²”把地图尺寸混进种子；DR-01 写 L01–L36 而 DR-03 新增 L37–L40；grazed 衰减 10 tick（C-01/W-01/R-WG）vs 4 tick（theme-02 INBOX）；时间轮桶数 theme-05 P3 4096（volume-03 确认）vs volume-05 M5 写“1024 桶”vs 研究稿旧值 1024。
- **证据**：`CONFLICT_ADJUDICATION.md:41, 43, 45`；`theme-05:155, 366`；`CONTRACTS-R0.md:109`；`theme-02` INBOX 225-228；`volume-03`/`volume-05:879`。
- **影响**：DR-01/DR-03/DR-05；05/06/13/15/21 章；速率一致性。
- **建议修法**：DR-05 写明“DAY_TICKS=240 仅光照/HUD；YEAR_TICKS=400、季=100；健康/需求/疾病/经济速率一律 tick/季，不得用‘日’混算；若必须日速率，先统一历法”；种子写“135/136/3271（1024² 对照图）”；DR-01 改 L01–L40；统一 grazed 衰减与时间轮 4096 桶。

**RT-23｜“唯一数字来源”双层声明未分层（D-10/PERF_BUDGET/13 章/C-04/BL-C-16）**
- **问题**：D-10 说 PERF_BUDGET 为唯一性能数字来源；PERF_BUDGET §0 说“13 章仍是预算总表唯一来源（C-16）”；BL-C-16 说“13 §1.3 为唯一预算来源”；C-04 说“数字唯一来源为 PERF_BUDGET”；R1 简报 §2.13 要求 13 章把 EV-P01…P16 进 §1.5 表——若 13 章复制数值，会形成第二份数字；若不复制，只引 EV-P 号，则与“13 章唯一预算表”不冲突。
- **证据**：`CONFLICT_ADJUDICATION.md:68`；`PERF_BUDGET.md:1-5, 262-291`；`CONTRACTS-R0.md:480-484`；`DECISIONS-BASELINE.md:40, 433-454`；`R1_CHAPTER_BRIEFS.md:273`。
- **影响**：DR-02、D-10；13 章、PERF_BUDGET、evidence-ledger。
- **建议修法**：写三层：`PERF_BUDGET`=实测数字/口径/EV-P 引用唯一入口；`13 章`=预算总表/验收目标唯一来源（只引 EV-P 号，不复制数值，或明确“数值以 PB 为准”）；`evidence-ledger`=编号与状态戳唯一台账；C-04/BL-C-16 同步措辞。

**RT-24｜并发写入造成的过时/矛盾状态需一次性对账**
- **问题**：`DECISIONS-BASELINE.md` §4.0 仍写“CONTRACTS-R0.md 尚不存在”、§7.2 请主进程创建它；I-03 称 theme-13 不存在（theme-13 已落盘）；volume-05 称 PERF_BUDGET 未产出（已产出）；iteration-log 称 script-bench 原型已完成（仅源码、results 空）；CONFLICT_ADJUDICATION“待裁决队列”仍列架构/循环/确定性/联机/LLM/寻路/性能等已在 D-01…D-10 裁决的事项，且 I-02/I-03 仍写“探索在飞”；IDEAS_REGISTRY I-01 仍 open；glossary 头写 122 条实为 158；PERF_BUDGET/verdict 对 script-bench 状态不一致（不存在/在飞/已完成）。
- **证据**：`DECISIONS-BASELINE.md:727, 1000`；`I-03 exploration.md:17`；`volume-05` correction；`iteration-log.md:7`；`CONFLICT_ADJUDICATION.md:26-37, 73-74`；`IDEAS_REGISTRY.md`；`TERMINOLOGY_GLOSSARY.md` 头/尾；`PERF_BUDGET.md:5, 78`；`I-01 verdict.md:16`；`prototype/script-bench/`。
- **影响**：全局治理；R1 子进程读取到过时状态。
- **建议修法**：主进程在 R1 前做一次“状态对账”：更新 CONFLICT_ADJUDICATION 待裁决队列（只留 GAP-P13/15/17、I-02/I-03、C-24 等真开放项）；更新 I-01/I-02/I-03 状态与 IDEAS_REGISTRY；统一 script-bench/render-demo/PB/ledger 状态；glossary 计数修正；所有文档加“最后更新/快照”并避免互相引用“不存在”。

**RT-25｜术语/命名一致性清单（供 27 章与 glossary v1.1）**
- **问题**：见 §2.10：`L1/L2/L3` 重载；`TerrainBase` vs `CellFields`；`Loaded/Settled/Periphery/Background` vs `Core/Aggregated`；`离屏` vs Background；`帧同步` vs 锁步；`wb_data` vs `wb_content`；`wb_world::elem` 模块被称独立 crate；glossary 头 122 条/实 158 条且缺新术语（CellFields/TerrainBase/EcoDynamic/ElemChunk/DetL1–L3/Loaded…/Observation/Intent/HookHost/FrameDelta/ViewSource 等）；`WX-02` 的 `rsv` 旧词仍在；`wb_script` 术语与 deferred 状态不一致。
- **证据**：`TERMINOLOGY_GLOSSARY.md:1-20, 末页`；`CONTRACTS-R0.md:33-56, 355-360`；`theme-05:88-93`；`theme-review-round1.md` R1-11/§6 提醒 6/9；`R1_CHAPTER_BRIEFS.md:447`。
- **影响**：C-02/C-03/D-01/D-03；27 章、各章用词。
- **建议修法**：glossary v1.1 追加 T159+（R1 简报 27 章候选清单已列），修正计数；27 章建“禁用/易混词对”补“确定性 L1/L2/L3 vs LOD L0–L3 vs 测试 T0–T9”“帧同步→锁步”“离屏→Background/聚合层”“wb_world::elem=模块”。

**RT-26｜跨专题遗留接口（theme-15 共享账本、theme-08 稳定度、theme-13 G20/G21、WorldBox 证据等级、旧脚本路径）**
- **问题**：theme-15 INBOX 要求 09/15 共享 `RecipeDef`/`Stock`/账本、随机 `stream(seed,sys,entity,tick,salt)`、疾病聚落+个体双层桥接，D-05/09/15 章尚未写入统一契约；theme-08 与 theme-09 各写一套稳定度/税公式（见 RT-14）；theme-13 G20/G21 与 C-03/SAVE-20 `mod_data` 已对齐（段 20），但 theme-12 旧段表（chunks_state=11 等）与 C-03 新段表不同，需 12 章迁移器/旧档金样；theme-14 的 `Authority` 抽象在 D-04 未展开；WorldBox 内部规则只可写“公开声称/第三方观察”（theme-08 INBOX 已提醒），R1 08/22/20 章需检查；DR-08 旧 JS bench 脚本路径需在 13/14/16 章清理。
- **证据**：`INBOX.md:406-423`（theme-15）、`424-446`（theme-08）、`448-465`（theme-13）；`theme-08:171-180`；`theme-09:325-348`；`CONTRACTS-R0.md:445-479`；`DECISIONS-BASELINE.md:840-860`；`theme-12:368-413`；`theme-14:132-193`。
- **影响**：D-04/D-05/D-08；08/09/12/14/15/20/22/23 章。
- **建议修法**：在 R1 简报或 D-05/D-04 增补接口条目：09/15 共用 `Stock`/`RecipeDef`/账本；稳定度/税归 08；12 章按 C-03 新段表写迁移器与旧档金样；D-04 增 `Authority` 角色/回退；R2/R3 增加 DR-07/DR-08 检查。

---

## 4. 主进程处置清单

### 4.1 必须处理（P0，8 项）

| 编号 | 一句话 | 建议完成时点 |
|---|---|---|
| RT-01 | 合并 CONTRACTS-R0 与 DECISIONS-BASELINE 为唯一 v1.0 契约（字段偏移/SystemId/crate 表/段号/阶段数） | R1 波 1 前 |
| RT-02 | 发布 D-01r/A-01 修订：12 字段含 resource、`state[7:4]=stage`、`flags.SNOW`、零填充布局、TerritoryChunk；拒/延 R-WX WX-02 位占用 | R1 波 1 前 |
| RT-03 | 统一 I-01 与 D-09/C-04：C-lite deferred、不建 `wb_script` crate；D-09 改预留端口；`OnThink→Intent` 标“超出 C-04 待新裁决” | R1 波 1 前 |
| RT-04 | D-02 明确 `INTEGRATE` 默认关/DA-11 严格等价才启用、fallback=DeferredSettlement、删“误差界”哈希替代 | R1 波 1 前 |
| RT-05 | 正式裁决 GAP-P17/P15：固定工作量配额；墙钟仅遥测；A* 384/2048 仅局部；C-04 预算重分配须确认 | R1 波 1 前 |
| RT-06 | D-04 补 P2 锁步门控（同 build_hash/平台或 L2、data_hash/rule_hash、StateHash、dump、Mod 回退）；按档算 `max_snapshot_bytes`/超时 | R1 波 1 前 |
| RT-07 | D-07 改写：默认关、可选 Background/Periphery、随机含 step/排序归约/区域子种子、400 tick 固定工作量、统一 grazed 10 tick | R1 波 1 前 |
| RT-08 | 群系语义二选一（后者覆盖+rocky-wasteland 首位，或 priority 降序+命中即 break+兜底最后）并同步 D-07/D-08/theme-02/volume-02/04 章 | R1 波 1 前 |

### 4.2 建议处理（P1，12 项）

| 编号 | 一句话 | 建议完成时点 |
|---|---|---|
| RT-09 | 台账 owner 合入 EV-P01…P16（fixture/test/report）；DR-04 增原型戳；prototype-results 改摘要+链接 | R1 波 1 前 |
| RT-10 | 专题旧口径回填：theme-01/02/18/03、R-WG、R-WX 按 C-01 修订 | R1 波 1 前 |
| RT-11 | 冻结 ElemChunk 布局/内存/v1 24 元素；粗格空气场 CELL=4 vs 16×16 裁决 | R1 波 1 前 |
| RT-12 | world_hash 懒分配层规范化（空已分配=未分配/阶段 8 压实；保留位恒 0）+ 测试 | R1 波 1 前 |
| RT-13 | crate 表合一；Bevy 规则（新 0.20.1/旧 =0.18.1）；I-03 删旧单链；`wb_data`/`wb_content` 择一 | R1 波 1 前 |
| RT-14 | D-05：价格统一 i64 Q12（或降上限）；置信度每 40 tick；T3 稳定度归 08；09/15 共享账本；16 商品 v1 | R1 波 1 前 |
| RT-15 | 确定性等级命名 DetL1–3；LOD LOD0–3；测试 T0–T9；修 theme-12 D12-03/R1-04/glossary | R1 波 1 内 |
| RT-16 | D-08 补 12 功能类型、02 无季节、轻物理边界、二阶段 EBM 条件、lapse 单源 | R1 波 1 内 |
| RT-17 | D-01/A-02 增 TerritoryChunk/ElemChunk 暖层引用、模块措辞、桥接字段 | R1 波 1 前 |
| RT-18 | 更新 I-02/I-03 状态；冻结 I-02 预算/确定性/crate 边界；I-03 与 theme-13/D-03 对齐 | 辩论前 |
| RT-19 | I-01 重访条件可验收化（owner/里程碑/script-bench 出数/阈值上调说明） | 辩论前 |
| RT-20 | 统一 8 阶段+Publish 子步/9 行预算映射 | R1 波 1 前 |

### 4.3 记录观察（P2，6 项）

| 编号 | 一句话 |
|---|---|
| RT-21 | D-06 写明 A* 384/2048 仅局部、长距走流场/Portal、`Unknown≠No`、降级梯 |
| RT-22 | DAY_TICKS=240 vs 400 tick/年双历法说明；种子写法；L01–L40；grazed 衰减；时间轮 4096 桶 |
| RT-23 | 三层数字来源（PB 实测/13 章预算/ledger 台账）措辞统一 |
| RT-24 | 并发写入造成过时状态一次性对账（待裁决队列/I-01–03/IDEAS_REGISTRY/glossary 计数/script-bench 状态） |
| RT-25 | 术语/命名一致性清单交 27 章与 glossary v1.1 |
| RT-26 | 跨专题遗留接口：09/15 共享账本、08 稳定度、12 旧段迁移、D-04 Authority、DR-07/DR-08 检查 |

---

## 5. 总体结论、评分与审校局限

### 5.1 裁决质量评分

| 维度 | 分数（10 分制） | 说明 |
|---|---:|---|
| 方向正确性 | 8.5 | 无方向性错误；各裁决与专题最强论据大体一致。 |
| 证据与引用 | 8.0 | 源码/实测锚点扎实；少数表述过度（D-10 简化 CA/背景负载、D-08 细胞类型 12 功能类型、I-02 100ms 预算口径）。 |
| 内部一致性 | 5.5 | R0 双契约冲突、16 B 多口径、wb_script 与 I-01 冲突、阶段/段号/SystemId 双表、群系语义冲突。 |
| 可施工性 | 6.5 | 关键条件（积分等价/fallback、锁步门控、固定工作量、Auto-Evo 默认值、价格位宽）未闭合，R1 会各自解释。 |
| 治理与同步 | 5.5 | EV-P 未入台账、戳三套、待裁决队列未清、I-02/I-03/IDEAS_REGISTRY 过时、多份“唯一来源”声明。 |
| **综合** | **6.8** | **方向可保留；先做 P0 合并/修订，再进 R1 波 1。** |

### 5.2 总体判断

1. **裁决方向总体正确**：内核非 ECS、L1 确定性分级、主机排序锁步、T0–T3 经济、8×8 CSR+分帧寻路、三层生态、稀疏元素层、数据 DSL/Mod overlay 等均与专题证据一致；对 Mindustry 流场预算、Alice NDEBUG、群系后匹配、Mindustry 非锁步等纠错准确。
2. **最大风险不是“选错方向”，而是“口径分裂”**：当前至少有 5 处“同一概念两套权威”——①16 B 注册表（11 vs 12 字段、state 位 4–7 保留 vs stage、flags bit2 SNOW vs 火/冰位）；②R0 契约（CONTRACTS-R0 vs DECISIONS-BASELINE 的偏移/SystemId/crate/段号/阶段数）；③脚本层（I-01 不建 wb_script vs D-09/C-03/C-04/R1 简报在建）；④预算（PERF_BUDGET/13 章/C-04 三套 planning/perception/commit/cycles 数）；⑤群系语义（后者覆盖 vs 命中即 break）。R1 各章若同时引用这些文档，必然写出互不兼容的字段偏移、SystemId、段号、预算与测试。
3. **条件闭合不足**：D-02 的积分、D-04 的锁步、D-06 的 PathQueue、D-07 的 Auto-Evo、D-05 的 Q12 位宽都属于“原则已定、执行条件未定/自相矛盾”；建议主进程在 R1 前用一次“裁决修订包（D-01r/D-02r/D-04r/D-06r/D-07r + R0 v1.0 契约）”收口，而不是让 R1 子进程各自写 `[待裁决]`。
4. **数字治理需先于写作**：EV-P01…P16 未入 evidence-ledger、原型戳三套、fixture/test 字段缺失，R2/R3 会大量报 `unbound_prototype`/戳不一致；建议把“EV-P 合入 + 第七档戳 + R1 简报 §1.6 修正”列为 R1 开工门禁。
5. **治理卫生**：裁决文件“待裁决队列”已过时、I-02/I-03 探索已完成但状态仍“在飞”、IDEAS_REGISTRY I-01 仍 open、glossary 计数 122 vs 158；建议一次性对账。

### 5.3 审校局限

- 审校期间 `CONTRACTS-R0.md`、`DECISIONS-BASELINE.md`、`INBOX.md` 仍在被其他子进程并发写入；本报告基于 18:48 快照，若后续版本已修正某条，请以最新版本为准并保留本报告编号用于追踪。
- 未运行任何原型（sim-core/script-bench/render-demo）或项目代码；性能/确定性结论基于 `prototype-results.md`/`PERF_BUDGET.md` 的实测记录与源码文本核对。
- 未逐行通读 43 份项目 REPORT/APPENDIX；专题结论以 themes/volumes/INBOX 摘要与抽查锚点为准。
- 本报告不修改任何裁决/契约/专题文件；建议的“修订文本”只给口径与落点，最终由主进程裁决并写入 `CONFLICT_ADJUDICATION.md`/`SHARED_CONTEXT.md`/R0 契约。

---

*报告完。审校者：决策红队审校子进程；日期：2026-12-17。*
