# 26-Demo 与逻辑验证用例集（种子文档 · DEMO_VALIDATION_PLAN · 同步版 v1.1）

> 文档性质：R1 第 26 章融合与 R3 技术验证的**种子输入**，不是蓝图正文；由 **26 章承接（R1 波次 4 在飞）**，供 `26-Demo与逻辑验证用例集.md` 直接取用与改写。
> 版本：v1.1（同步修订，2026-12-17；吸收 2026-12-18 批次 M-07/M-08 与 ai-bench 落盘）。v1.0 作者：Demo 与验证策略汇总子进程。
> 输入（只读）：`CONTRACTS-R0.md` **v0.3**（盘上最新；字段/SystemId/存档段号/预算唯一权威）、`SHARED_CONTEXT.md` §9（M-01…M-06）、§10（M-07）、§11（M-08）、`evidence-ledger.md` **v1.2**（EV-P01…P35）、`PERF_BUDGET.md` **v1.1**、`prototype-results.md` 及追加节/独立分卷（sim-core、script-bench、content-schema、render-demo、pixelfx、mini-sim-demo、save-bench、path-bench、weather-elem-bench、ai-bench）、`synthesis/qa/r2-early-review.md`、`synthesis/qa/volumes-review-round1.md`、R1 章 `14-测试与验证策略.md`（§1/§2/§4/§5/§6/§7/§8/§9/§10）、`16-里程碑路线图.md`（§1.4 V 组）、`synthesis/blueprint/R1_CHAPTER_BRIEFS.md` §2.27、以及新章 19–25 的「验收与测试」节；研究稿 `research-sim-ai-pathfinding-perf.md`、`research-worldgen-climate-gridphysics.md`、`research-weather-disaster-powers.md`、`research-content-creature-rules.md`、`research-humans-labor-civ-economy.md`、`research-prior-lessons.md`、`art-baseline-research.md`、`synthesis/themes/12-save-determinism-replay.md`。
> 纪律：不编造运行结果；`[未运行]` 一律如实标；原型只跑过的标 `[原型通过]`（已登记 EV-P 且单测可复现）或 `[原型实测·开发机]`（含未登记原型），并保留 `[原型未迁移]`（DR-06）；性能数字带来源戳，正式验收以 `evidence-ledger.md` v1.2 与 `PERF_BUDGET.md` v1.1 为唯一实测来源、以 `CONTRACTS-R0.md` v0.3 `C-04` 为唯一预算权威；`[设计初值]`/`[推算]`/`[推断]` 不是实测。

---

## 0. 定位、口径与编号对齐

### 0.1 本章（种子）与 14/16/26 章的分工

- **14 章（测试与验证策略，owner）**：定分层（L0/L0′/L1–L7/L8/L9）、测试 ID 命名空间、门禁原则、四本账、种子库、截图矩阵、故障注入表、`ScenarioFile`/`MetricsReport`/`TraceEvent`/`FirstDivergence` schema、`wb_headless` 命令与四类产物、demo V0–V4 剧本与 26 种子 V1–V6 的映射（§10）。
- **16 章（里程碑路线图，owner）**：定义 `M0–M9 / C1–C6 / A1–A3 / V0–V4` 唯一编号（单线旧 `M0–M14` 已 deprecated）。V 组（§1.4）：**V0 垂直切片门、V1 demo 剧本、V2 数值/故事长跑、V3 性能/生态/灾害回归、V4 美术/截图/跨平台**。
- **26 章（承接本章，R1 波次 4 在飞）**：放**可运行剧本与用例明细总索引 + 执行入口**，不重复各章理论；每个用例给出「来源 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 | 现状」。本章给出的 V0–V4 剧本、用例目录与 Schema 直接供 26 章改写采用。
- **各章「验收与测试」节**：保留各自领域编号（`T-WG-*`、`T-ELEM-*`、`CN-*`、`T-WX/HZ/PW/MY/CV/PF-*`、`H-*`、`T-HS-*`、`P-*`、`T-PERF-*`、`ART-T*`、`MP-T*`/`MOD-T*`/`HK-T*`、`LLM-T*`/`INV-24-*` 等），26 章只汇总不改号；新增横切编号 `DA-*`（确定性）、`CN-*`（内容门）、`AR-*`（美术/演出）、`FT-*`（故障注入）、`S-*`（故事回归）、`OE-*`（官方入口）、`EV-DEMO-*`（demo 聚合）。

### 0.2 编号归口（M-08-1 已裁定）

**里程碑 V 系列以 16 章 `V0–V4` 为唯一编号**（`SHARED_CONTEXT.md` §11 M-08-1；16 章 §1.4 owner；01 §8.2、14、26 引用）：

| 编号 | 16 章定义（唯一） | 触发时机 | 通过判据摘要 | 证据产物 |
|---|---|---|---|---|
| **V0** | 垂直切片门（先于广度）：过「第一分钟/第一场意外/第一年」与 `v0_slice`，否则禁止内容量产与多地图/多篇章/多神力（`V0a`：M3 后个体短窗；`V0b`：M9 后、C1 前完整切片） | M3/M9 | `wb_headless scenario --run first-minute|first-accident|first-year|v0_slice` 退出码 0、四类产物齐全；`OE-01…03`；截图入仓 | trace + metrics JSON + events + 截图 |
| **V1** | demo 剧本：默认火种开局 → 观察任一人 → 施放 1 次神力 → 存档 → 读档续跑；`EV-DEMO-01…06` 全过；demo 通过↔文档更新绑定 | V0b 后；每个 M/C/A 完成时重跑受影响剧本 | 四类产物齐全；读档续跑与连续跑 `world_hash` 一致；`EV-DEMO-01…06` 全过 | trace/metrics/events/截图 + `MetricsReport` |
| **V2** | 数值/故事长跑：S0–S4（40,000 tick = 100 年【推算】）；三种子 20,000 tick；80 年家谱；`--eco-run`；观察者一致性 | M6/M8 后起每周；C 组每批后 | `S-01…S-05` 全过；四本账 + 幽灵人口守卫（FT-16）；`audit_violations=0`；观察一致性通过 | 长跑报告 JSON + 事件摘要 + 不变量审计 |
| **V3** | 性能/生态/灾害回归：四档 × 内容档 C0/C1/C2 基准；2048² 与远区积分；10× 稳定、100× 尽力且如实显示；生态长跑与天气/灾害三组测试 | M4/M7 后；C1/C2 后；每里程碑更新基线 | `wb_headless bench --profile all` 字段齐全；`C-04/GATE-07…11`、`GATE-09` 合规；`speed_achieved`/`backlog_ticks` 如实；`CN-*` 生态门与 `T-WX/HZ` 三组通过 | `BenchReport` JSON + 账本 CSV |
| **V4** | 美术/截图/跨平台：跨平台 L2 逻辑一致 + 干净机离线可运行 + 全量截图矩阵 + 回放 + 包与许可（发布前一致性） | 发布前；里程碑 tag 前 | L1 同机逐字节一致；L2 跨平台逻辑一致报告；干净机断网 `first-minute` 通过；截图矩阵（4 时段 × 3 缩放 × 6 视口，沿用 14 §7）；重放通过；`CREDITS`/AI 披露表齐全 | 跨平台报告 + 截图矩阵 + 发布包哈希 |

**旧 26 种子 `V1–V6` 的映射建议（供 26 章直接采用；26 §0.2 必须重放此表并声明 `V0–V4` 为唯一主编号）**：

| 旧 26 种子编号 | 旧主题 | 建议新归属（16 章 V0–V4 / 前置门） | 对应 26 种子验证门（M0–M6） | 建议场景名（16 章口径） |
|---|---|---|---|---|
| 旧 V1 | 网格/CA 原型基准 | **V0 前置**（内核基线，不单列为 V 门；M0 门） | M0 | `v1_grid_ca` |
| 旧 V2 | 世界生成确定性回放 | **V0 前置**（生成/确定性基线；M1 门，V0 切片场景的前置） | M1 | `v2_worldgen` |
| 旧 V3 | 生物规则/生态演替 smoke | **V3**（性能/生态/灾害回归） | M2 | `v3_eco_smoke` |
| 旧 V4 | 个体一天/一生可追溯 | **V0**（垂直切片门 V0a/V0b）+ **V1**（demo 剧本个体/存读档部分） | M3 | `v0_slice`、`first-minute`/`first-accident`/`first-year`、`v4_jobs`、`v4_conservation`、`v4_save_replay`、`v4_life_day`/`v4_life_span` |
| 旧 V5 | 聚落→经济→国家 1000 年 | **V2**（数值/故事长跑）+ **V3**（性能压测） | M4 | `ignite_to_realm`、`longrun` |
| 旧 V6 | 渲染像素/帧率基准 + 美术验收 | **V4**（美术/截图/跨平台）+ **V3**（性能/内容档基准，含 `v6_content_audit`） | M5 | `v6_content_audit`、截图矩阵 |
| （旧 M6 发布复跑） | 发布收口 | **V4**（跨平台/发布前一致性） | M6 | 全部当前 build 复跑 |

**其他编号登记口径（26 章统一采用，不另编）**：

- **`EV-DEMO-01…06` 仅是用例聚合前缀，与 V 系列分离**（14 §10.2：`EV-DEMO-01`→V0、`02`→V1、`03`→V2、`04`→V3、`05`→V4；`EV-DEMO-06` 保留给内容量产抽检 `v6_content_audit` / 发布复跑聚合，归 V3/V4 内容档基准子项，以 26 落盘为准）。旧种子「`EV-DEMO-01…06` = V1–V6」的对应关系作废。
- **`S0–S4` / `S-01…S-05`**：故事回归阶段（R-HL §5.2；22 章 §11.3）与 5 条阶段记录用例 `S-01…S-05`（14/26 登记；22 章只引用不改号）；归 V2（16 章）、22 章 owner。
- **`T-HS-01…40`**：22 章历史/编年史测试族（22 §11 / FN-22 §9；含 `T-HS-05b`），26 登记不改号；与 21 章 `T-HZ-*`（灾害）以大小写区分，不得混写。
- **`T-PERF-01…32`**：13 章性能/基准/预算门禁族（13 §13；含 13 §13.2 的 GATE 对照）；DA/FT 用例中引用 `T-PERF-*` 只作交叉索引。
- **`WX-*` 登记族**：21 章测试族在 26 的登记名（21 章 §「测试族与登记」：`T-WX-01…08`、`T-HZ-01…20` + `T-HZ-A1…A3`/`T-HZ-D1/D2`/`T-HZ-L1/L2`/`T-HZ-P1…P4`、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`，统称 `WX-xx` 族；`WX-01…42` 是 21 章对 03/04/05 的修改建议编号，**不是测试 ID**）。
- **`CR-*`**：`CR-01…CR-22` 是研究稿 `research-content-creature-rules.md` 的修改建议编号，**不是测试 ID**；20 章内容门测试的正式前缀是 **`CN-*` 族**（`CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`；14 §9 以 `CN-*` 族登记）。本章 §3.5 旧 `CN-01…CN-12` 为种子粒度，26 章映射到 20 章细分 ID 或保留为聚合别名（以 20 章为准）。
- **`M-25`**：25 章量化验收指标表中的「截图回归」条目（MAD ≤2/255、变化像素 ≤0.5%，4 时段×3 缩放 + 3 补充张），实现测试为 `ART-T10`（25 §10.1 / 10 §13.2）；登记为 26 的 `AR-10` 同一断言，不另立编号。25 章指标族 `M-01…M-28` 与 10 章的 M-xx 同名者以 25 章为准。
- **`ART-T01…ART-T26`**：25/10 章美术验收族（25 §10.1 全表；10 §13.2 同源）；26 保留 `AR-01…AR-16` 为横切聚合/别名（AR-01→ART-T01/ART-T17、AR-02→ART-T02、AR-03→ART-T03、AR-04→ART-T04、AR-05→ART-T05、AR-06→ART-T06、AR-07→ART-T07、AR-08→ART-T08、AR-09→ART-T09、AR-10→ART-T10/M-25、AR-11…16 为演出诚实性/脚点/24px 专项）；另登记 25 章 `fx_check` F1–F9（9 条）、`artqa` Q1–Q16、`M25-*` 小项。
- **19/20/23/24 章新族**：`T-ELEM-01…26`（19 章）、20 章 `CN-*` 细分族（见上）、`MP-T01…24`/`MOD-T01…32`/`HK-T01…12`（23 章）、`LLM-T01…24` + `INV-24-01…15`（24 章）；26 章 §3.7 统一索引，不重复编号。
- **`HR-*`**：当前盘面 R1 各章（01–25）**未定义 `HR-*` 前缀**；若原意指 06/07/08 的个体/劳动/文明用例，则登记为 **`H-01…H-39`**（历史别名 `HR-*` 不得新造）；若指 01 章的验收条目则为 **`R-01…R-25`**。26 章须删去 `HR-*` 或注明为旧称。

### 0.3 状态诚实规则

每条 demo/用例的「现状」只能取：`[原型通过]`（已登记 EV-P 且单测/结果落盘，附路径与硬件；仍然 `[原型未迁移]`）、`[原型实测·开发机]`（原型已出数但未登记 EV-P，**不得当验收阈值**）、`[未运行]`、`[实现后待跑]`、`[人工审看·未做]`。禁止写「全部通过」而无运行记录；禁止把 `[原型通过]`/`[原型实测]` 写成正式内核通过（DR-06 原型迁移门：引用原型结论须附 fixture+test+差异说明，否则标 `[原型未迁移]`）；禁止把 `[设计估算]/[推算]` 写成实测。EV-P 登记状态以 `evidence-ledger.md` v1.2 为准（已登记 EV-P01…P35；mini-sim-demo、save-bench、path-bench、weather-elem-bench、ai-bench 等**尚未登记 EV-P**，预留 EV-P36+）。

### 0.4 预算与数字口径速查（R0 v0.3 `C-04` / PB v1.1 / evidence-ledger v1.2）

| 口径 | 权威值 | 来源（引用行） |
|---|---|---|
| 逻辑刻 / 倍速 | 1×＝10 tick/s；1 年＝400 tick、1 季＝100 tick、`DAY_TICKS=240`、`1 格=4 m` | `C-02/STAGE`、`C-04/TIME-01`；DR-05 |
| 默认档 1024² 单步 | **常规 2.32 ms / 峰值 4.00 ms**（P95 目标 ≤4.00、P99 ≤8 ms）；512² 峰值 2.00；2048² 峰值 8.00；压力档 P95≤12/P99≤24（尽力） | `C-04/TIER-01…04`、`C-04/STG-SUM`、`C-04/GATE-09` |
| 8 阶段（+`Publish` I/O 子步） | 常规/峰值：1 Cmd 0.02/0.05；2a Env 0.30/0.60；2b 0.25/0.50；2 合计 0.55/1.10；3 Per 0.40/0.70；4 Plan 0.50/0.80（4u 0.20/0.30＋4p 0.30/0.50）；5 Adj 0.15/0.25；6 Move 0.25/0.40；7 Cycle 0.20/0.30；8 Event 0.10/0.15；Pub 0.15/0.25 | `C-04/STG-1…8`、`C-04/STG-PUB/SUM` |
| 规划/路径 | 规划峰值 **0.80＝4u 0.30＋4p 0.50**；**PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫**，常规 **0.20–0.40 ms 摊销**；逻辑调度用固定工作量配额 `PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE=8` | `C-04/STG-4U/4P`、`C-04/PATH-01`、`C-04/GATE-08`、`C-04/DEG-03/04` |
| 2a CA/环境 | 活跃块 ~0.3–0.6 ms；全图 1024² 1.79 ms（EV-P01）/2048² 7.74 ms（EV-P02）**禁止常态**；>0.60 ms 触发 DEG-01 | `C-04/STG-2A`、`C-04/ENV-06` |
| 2b 元素+粗格场 | R0 v0.3 冻结 **1024² 常规 0.25 / 峰值 0.50**（512² 0.25；2048² 1.50）；活跃元素 ≤64k/tick、粗格 ≤16k/tick（`C-04/ENV-02`）。**原型实测（未登记 EV-P）**：dense 64k 元素 1024² P50 **4.956 ms**/P95 5.987、2048² 5.468；13.7k→1.487 ms；粗格 16k→0.260 ms、64k→1.055 ms；分散 64k→8.78/20.1 ms → **2b 0.50 ms 不达标，活跃上限/DEG 与分项待裁**（GAP-P15；建议 1024² 上限 ~8k–12k 或调 STG-2B，19/13/R0 复核） | `C-04/STG-2B`、`C-04/ENV-02/04`、`prototype-results-weather-elem.md`（`[原型实测·开发机]` `[原型未迁移]`） |
| 天气子帽 | ≤0.13 ms（`C-04/ENV-01`，设计）；原型错相后 P95 0.135 ms、平均 0.013 ms（集中一 tick 尖峰 ≈1.3 ms）→ 21 章按错相口径采用，接近未严格达标（O-21-01） | `C-04/ENV-01`；EB §7.1 备注 |
| 时间轮 | **4096 桶**（覆盖 10.24 游戏年）＋溢出表；到期在阶段 1 `pop_due`；`ScheduledOp` 随段 16C 入档/重建 | `C-02/WHEEL-01`、`R0-DEC-11` |
| 存档段 | **0–22**：0 magic、1 header_toc、2 world_id、3 rule_hash、4 data_hash/content_hash、5 clock_rng_root、6 id_highwater、7 roster、8 kin_edges、9 custody_reservations、10 chunks_state、11 jobs_ops（含 `ops` 窗口 W=4096/硬顶 65536）、12 beliefs、13 outbox、14 facts、15 transport、16 world_state（16A 政权/16B 聚落经济/16C 天气灾害/16D 信仰神话/16E 世界规则）、17 mods、18 terrain（18A 热层/18B 暖层/18C 元素层/18D edit_log）、19 patches、20 mod_data、21 narrative_log、22 external_inputs；footer `file_hash`=blake3 覆盖 0–22 | `C-03/SAVE-00…22`、`SAVE-FOOTER`；BL-C-26 的 23–28 作废 |
| 内存 / 存档体积 | 稳态 RSS：512²≤192 MiB、1024²≤512 MiB、2048²≤1 GiB、压力档≤2 GiB；存档：512²≤2 MiB、1024²≤8 MiB、2048²≤32 MiB、压力≤64 MiB（压缩后；原型 save-bench RLE-only 1024²/20k=13.13 MiB、2048²/100k=53.36 MiB → zstd 必选、raw 回退） | `C-04/MEM-01…06`、`C-04/GATE-10/11`；`prototype-results-save.md` |
| 纹理 / 渲染 | 纹理 **low ≤16 / medium ≤64 / high ≤128 MiB**（含法线与字体；high 仅 `atlas_entities` 4096²，其余 ≤2048²）；可见实体起步 ≤5,000；过绘 low/medium ≤2.5×、high ≤10×；1× ≥60 FPS（集显 ≥30）；主线程快照同步 ≤1.5 ms、UI ≤1 ms | M-03/M-08-7；`C-04/RENDER-01…06`、`C-04/MEM-08`、`C-04/TIER-05` |
| 哈希口径 | **`StateHash`**（轻量增量，每 tick/每阶段可用；`HASH` 系统每 50 tick 记录，用于双实例/回放检查点）**≠ `world_hash`**（全图事实哈希：热层 12 字段+暖层已分配+元素层+实体+事实/编年史索引+市场/疆域/天气/灾害/信仰；不含叙事/派生/诊断/UI/槽位顺序）。**`world_hash` 只在存档、回放检查点、失步诊断等低频点计算，默认每 400 tick（1 世界年）或命令驱动**；实测 1024² 23.2 ms、2048² 93.7 ms → **禁止每 50 tick 全图** | M-08-2；`C-04/GATE-03/06`；`prototype-results-save.md`；12 章 `HashCadence` |
| 原型实测索引 | 已登记 EV-P01…P35（sim-core P01–P16、render-demo P17–P24、script-bench P25–P28、content-schema P29–P32、pixelfx P33–P35）；未登记（`[原型实测·开发机]`，不作阈值）：mini-sim-demo、save-bench、path-bench、weather-elem-bench、ai-bench；`economy-bench`/`worldgen-bench`/`artqa-pipeline` 目录在盘、**结果未落盘**（`[未运行]`） | `evidence-ledger.md` v1.2 §7.2；PB v1.1 §2.1；`prototype-results.md` 追加节 |

### 0.5 输入来源一览

| 来源 | 提供内容 | 本种子落点 |
|---|---|---|
| R-SA（sim-ai）§6 | 分层 L0/L0′/L8/L9、确定性扩展矩阵、demo 主题、内容量产质量门 | §1、§3、§4 |
| R-WG（worldgen）§6 | T-WG-01…26、9 基准、7 回归种子、CI 门禁 | §3.2、§2.2 |
| R-WX（weather）§2.9/3.14/4.8/5.8/7.5 | 60+ 用例（21 章 R1 扩为 T-WX/HZ/PW/MY/CV/PF） | §3.3、§3.7 |
| R-CR（content）§6.6/§7 | 三层门禁、148 候选 → 20 章 201 清单、规则覆盖、性能估算 | §5.1–5.2、§3.7 |
| R-HL（humans）§5 | H-01…H-39、S0–S4 故事回归、预算、诊断 | §3.4、§2.5 |
| R-PL（prior）§2/§3/§6.4 | L-01…L-18、K-01…K-16、PL-16…22 | §7 |
| ART-B §6.1/6.4 + 25 章 | 量化指标 `M-01…M-28`、`ART-T01…T26`、`fx_check` F1–F9、`artqa` Q1–Q16 | §2.7、§3.7 |
| 原型结果 | sim-core EV-P01–P16、render-demo EV-P17–P24、script-bench EV-P25–P28、content-schema EV-P29–P32、pixelfx EV-P33–P35；未登记：mini-sim-demo、save-bench、path-bench、weather-elem-bench、ai-bench | §0.4、§2、§8.5 |
| 裁决/共享/契约/台账 | A-01…03、DR-01…08、C-01…04、D-01…10、D-10、M-01…M-08、R0 v0.3、PB v1.1、台账 v1.2、14/16 R1 稿 | 全文关联列 |

---

## 1. 测试分层金字塔与工具链

### 1.1 分层总表（T0–T9 种子别名 ↔ 14 章 L0–L9；owner 14）

| 种子别名 | 14 章层 | 目的 | 工具（Rust） | 入口 | 时机 | 耗时预算 | 失败意味着 |
|---|---|---|---|---|---|---|---|
| T0 | L1 单元（含 L3 单元部分） | 纯函数/数据结构：随机流、`derive_seed/stream`、`TerrainBase` 16 B、`transfer`、`ElemChunk` 4096 B、A*、流场 | `cargo test` | `cargo test -p wb_core -p wb_world -p wb_data -p wb_sim` | 每次提交 | ≤60 s | 局部逻辑错 |
| T1 | L0 属性 | 句柄/世代、空间索引 vs 穷举、A* vs Dijkstra、流场 vs Dijkstra、`OrderKey` 全序、`stream()` 同键同值、`due()` 与逐 tick 等价、规则 `when` 无 panic | `proptest 1.12.0` | `cargo test -p wb_core -p wb_path -p wb_sim --features proptest` | 每次提交（小样本）+ 每晚（大样本） | 提交 ≤30 s；夜间 ≤10 min | 边界/算法错 |
| T2 | L0′ 快照 | RON 校验错误文本、事件日志片段、A* 路径、tick trace、存档头/TOC/段布局、`StateHash`/`world_hash` 稳定值 | `insta 1.49.0`（`INSTA_UPDATE=no`） | `cargo test` | 每次提交 | ≤30 s | 输出意外变化（需显式 `cargo insta review`） |
| T3 | L4 确定性回归 | threads 1 vs 8、batch 1/2/5、逐步、双实例逐 tick `StateHash`、阶段 checksum、LOD 切换顺序、存读续跑、`data_hash` 失配、跨平台、`world_hash` 每 400 tick/检查点一致 | `wb_headless replay` + `cargo test` | `wb_headless replay --verify` / `--compare-threads` / `--compare-batch` | 每次提交（快集）+ 每晚（长集）+ 跨平台 nightly | 提交 ≤3 min；夜间 ≤40 min | 确定性被破坏 |
| T4 | L2 场景集成（+L5 场景） | 三组因果成对（触发/阻止/迟到失败）、场景库 13 条、官方三剧本、`v0_slice`、`FirstDivergence` | `cargo test --test causal_*` + `wb_headless scenario` | `wb_headless scenario <name> --seed --ticks --out` | 每次提交（子集）+ 每晚（全量） | 提交 ≤2 min；全量 ≤20 min | 关系未接通或误触 |
| T5 | L5 长跑 | S0–S4「火种→村落→国家」0→40,000 tick；1000 年扩展；80 年家谱；三种子 20,000 tick；观察者一致性；半程读档 | `wb_headless scenario --scenario ignite_to_realm` / `longrun` | `wb_headless longrun` | 每晚 + 发布前（S0–S4/1000 年 weekly） | 40,000 tick ≤15 min（默认档预算外）；1000 年 weekly | 长期漂移、耦合断裂 |
| T6 | L9 内容校验 | Schema（L1）、引用完整性/关系一致性/规则健康/数值 lint（L2）、三组测试骨架/规则覆盖/未读字段（L3） | `wb_data::validate()` + `wb_data --validate/--lint/--stats/--coverage` + `wb_headless validate-content` | `cargo run -p wb_headless -- validate-content` | 每次提交 | ≤20 s | 内容配置错误 |
| T7 | 基准回归 | 微基准 + 整机 `wb_headless bench --profile small|default|large|stress --content C0|C1|C2`；相对基线 P95 退化 >10% 失败 | `criterion 0.8.2`（正式）/`divan 0.1.21`（迭代）；可选 `iai-callgrind 0.16.2` | `wb_headless bench --json` | 每次提交（冒烟）+ 每晚（全档） | 冒烟 ≤2 min；全档 ≤60 min | 性能退化 |
| T8 | L8 混沌/故障注入 | 16 条故障 `FT-01…FT-16` + 混沌随机命令流（`chaos --seed --steps`） | `wb_headless fault --inject <name>`、`fault --all`、`chaos` | 同左 | 每晚 + 发布前 | ≤30 min | 未覆盖交互或崩溃 |
| T9 | 性能门禁（13 §13.2 GATE 对照） | 报告字段齐全、`alloc_per_step.p95==0`、`unknown_rate≤5%`、`rules_evaluated_per_tick` 不异常放大、倍率如实、`invariants` 全真 | CI 脚本 + `bench` JSON 校验 | `scripts/ci.ps1` / `verify` | 每次提交（冒烟档）+ 每晚 | ≤1 min | 口径失守/不达标 |

**可选增强**：`miri`（仅 `wb_core`/`wb_path` 不安全代码，夜间；仓库 `#![forbid(unsafe_code)]`）；`loom`（仅 `Arc<FlowField>` 发布式只读副本的并发模型，夜间，非阻塞）；`cargo llvm-cov` 只用于发现「整块没测过的模块」，不设百分比门槛（14 §9）。`T-WX-06` 等验收口径以 14 章为准；不得用「测试总数」当行为正确证据（L-11）。

### 1.2 工具与版本口径

- 单元/集成：`cargo test`（Rust 1.100.1，`rust-toolchain.toml` 固定）；`cargo nextest` 可选但不作依赖；`#![forbid(unsafe_code)]`。
- 属性：`proptest 1.12.0`；快照：`insta 1.49.0`，`.snap` 入仓，CI `INSTA_UPDATE=no`。
- 基准：`criterion 0.8.2` 正式；`divan 0.1.21` 迭代期；`iai-callgrind 0.16.2` Linux CI 可选指令计数（ext-research-sim-foundations §1.2 → R-SA §5.6）。
- 参考先例：Widelands `regression_test.py`；Project Alice `tests/determinism_tests.cpp`；Thrive 双测试栈 + benchmark；`06-rim-rs` `--play`；`33-zhulu-rebuild` 零依赖测试运行器。

### 1.3 CI 门禁与耗时预算

| 阶段 | 命令 | 时机 | 失败处理 | 预算 |
|---|---|---|---|---|
| fmt/clippy | `cargo fmt --check`；`cargo clippy --workspace --all-targets -D warnings` | 每次提交 | 阻断 | ≤2 min |
| 快测 | `cargo test --workspace`（T0–T2、T4 子集、T6 全量） | 每次提交 | 阻断 | ≤5 min |
| 内容门 | `wb_headless validate-content --content C0` + `--lint`（`wb_data --validate --lint --stats --coverage`） | 每次提交 | 阻断 | ≤30 s |
| 确定性快集 | `replay --seed 3271 --ticks 2000 --compare-threads 1,8`；`replay --seed 135 --ticks 2000 --compare-batch 1,2,5`；`replay --seed 135 --ticks 500 --step-callback`；双实例逐 tick 200 tick（每 tick `StateHash`） | 每次提交 | 阻断 | ≤3 min |
| 基准冒烟 | `bench --profile small --content C0 --ticks 2000 --json bench.json` + 报告字段校验 | 每次提交 | 退化 >10% 阻断 | ≤2 min |
| 截图子集 | 6 张（一时段 × 一缩放 × 六视口；构建闸另跑 `ART-T10`/`M-25` 18 张基准） | 每次提交 | 阻断并附对比图 | ≤2 min |
| 生成金值 | `scenario v2_worldgen --seed 3271 --size 1024 --threads 1,8` 对比 `gen_golden.json` | 每次提交 | 阻断 | ≤30 s |
| 笔记/数字戳 | `node scripts/verify-notes.cjs` + 数字口径戳检查（`scripts/check_numbers.cjs`） | 每次提交 | 阻断 | ≤10 s |
| 门禁命令 | `wb_headless scenario --run v0_slice`、`first-minute`、`first-accident`、`first-year` 进 `verify`（V0 关闭后） | 每次提交（V0b 后） | 阻断 | — |
| 夜间 | T1 大样本、T3 全矩阵、T4 全量、T7 全档、T8 `fault --all` + chaos、longrun 20,000×3 + 32,000 家谱、72 截图全矩阵、跨平台 L2 报告、`wb_headless net-loopback --peers 2`（P2 后）、`narrative-dry-run --year`（可选） | 每晚 | 通报；发布前必须绿 | ≤4 h |
| 周/发布前 | S0–S4（40,000 tick）、1000 年（400,000 tick）长跑、压力档、`verify` 全量（`verify.ps1`）、手工走查 | 每周/发布前 | 阻断发布 | 数小时 |

**门禁规则**（R-SA §5.6 + 13 §12 + `C-04/GATE-*` + `C-04/DEG-*`）：相对上一已接受基线，P95 退化 >10%、`alloc_per_step.p95` 由 0 变非 0、`unknown_rate` 超 5%、`rules_evaluated_per_tick` 异常放大 → CI 失败；确属必要的退化须同提交附笔记。降级顺序按 `C-04/DEG-01…07`（脏块跳过→并行→分帧/欠账），墙钟仅验收/降级触发阈值，逻辑调度用固定工作量（`C-04/PATH-01`）；任何降级不得静默丢步。环境记录：构建哈希、命令、CPU/GPU/RAM/OS/电源模式、线程数、软件渲染标记；每档三次取 P95 中位数并报波动（>10% 标「环境不稳定」）。

### 1.4 覆盖策略（两张清单为零，不用百分比）

1. 《01》每条 MUST 的「验收方式」列 → 至少一个可自动运行的用例 ID 或截图，映射表 `docs/coverage-map.md` 由脚本从 01 表格与测试名生成并校验（14 §9）。01 自有验收目录为 `R-01…R-25`；各章 MUST 为 `M-<NN>-xx`（如 `MUST-20-xx`、`M-21-xx`）。
2. 每种关系（物种关系表、工单类型、政权状态转移、神力、规则、灾害）各有三组测试（触发/阻止/迟到失败），由 `wb_data` 注册表生成；新增一种关系而未加三组测试时 `cargo test` 直接失败（`every_relation_has_three_groups` 改为按**规则**而非按 9 万对）。
3. 每个 GAP → 验收用例：GAP-15 → 20 章 `CN-*` 族（旧 `CN-01…12` 映射见 §3.7）；GAP-18 → V0–V4 + `EV-DEMO-01…06`；GAP-13 → DA-07/DA-08/DA-11 + `T-PERF-13/15/17/18`；GAP-02/04 → `CN-L2-*`/`CN-SMOKE-01`/`CN-DA-*`（旧 CN-08/09/11/12）；GAP-19 → 12 章迁移/样例档。
