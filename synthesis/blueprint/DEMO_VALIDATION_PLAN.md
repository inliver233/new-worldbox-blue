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

---

## 2. Demo 剧本（V0–V4 与 V0 前置门）

### 2.0 通用协议（与 14 §4.3/§4.4/§10.1 一致）

- **命令形状**（14 §10.1）：`wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>`；`--scenario <name>`、旧 `--run <name>` 保留为别名；扩展形式 `--seed 3271 --map 1024 --ticks 40000 --scenario ignite_to_realm --dump metrics.json --asserts scenario_asserts.ron`（16 章 M6 形状）；里程碑子集用 `--profile m2|m3|m6|c5`（16 章）。
- **其他入口**（14 章 owner；与 16 章 §M 卡一致）：`wb_headless longrun --ticks 20000 --maps 512:135,512:136,512:3271 --audit-every 400 --save-at 10000 --compare-end`；`longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400`；`replay --seed 3271 --ticks 2000 --compare-threads 1,8`；`replay --seed 135 --ticks 2000 --compare-batch 1,2,5`；`replay --verify rec/a.nwrp --strict`；`replay --diff a.bin b.bin`；`replay --seed 3271 --ticks 2000 --save-every 400 --resume`；`wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`；`wb_headless --smoke creature:<id>` / `--smoke myth:<id>`；`wb_headless --rules-test` / `--migrate-check` / `eco-check`；`validate-content --content C0 --lint --report`；`wb_headless bench --profile small|default|large|stress --content C0|C1|C2 --json`；`wb_headless fault --inject <name>` / `--all`；`wb_headless chaos --seed <s> --steps <n>`；`wb_headless net-loopback --peers 2 --seed 3271 --ticks 10000 --script mp_t01.txt`；`wb_headless narrative-dry-run --year`；`wb_app --screenshot-script shots.toml --out screenshots/`。
- **输入**：种子 + 地图尺寸/风格 + 内容档 + 初始条件 + 固定顺序的命令序列（`ScenarioFile`，14 §4.3；字段以 14 为准）+ 断言文件 `assertions.ron`；测试与长跑不得临时换种子。
- **输出目录**（四类产物缺一不可 + 两个附件；14 §4.4）：`<out>/{trace.jsonl, events.jsonl, metrics.json, screenshots/}` + `asserts.txt` + `manifest.json`。`events.log` 为 `events.jsonl` 的旧称别名（O-14-03，26 统一写 `events.jsonl`）；截图命名 `screenshots/<name>_<tick>_<zoom>.png`（驱动族子目录见 §8.1）；`trace.jsonl` 字段 `tick, phase, seq, kind, actor, target, reason, candidates[], denied_reason, parent_event_id, cause_event_id`（`Fact`/`Narrative` 标志分离）；`manifest.json` 含 build/`git_sha`/`data_hash`/`fixture_sha256`/host/命令原文。
- **通过判据（退出码 0）**：① 全部断言通过；② 四类产物齐全；③ `metrics.json` 必填字段齐全（§8.2）且 `invariants` 全真；④ 截图在容差内；⑤ 无 panic/NaN/死锁；⑥ 同种子 `--threads 1,8` 哈希相同（`StateHash` 每 tick/50 tick、`world_hash` 每 400 tick 与实际检查点）；⑦ 三处检查（debug 断言、长跑每 400 tick、基准末尾）均为真。
- **demo 规则**：每个 V 门一个可运行脚本；改架构/内容后必须重跑受影响剧本；demo 通过才允许更新里程碑状态；demo 输出进 `docs/evidence/`；demo 走正式 `World::new` 入口（禁止私有构造器，PL-18）；原型结论引用必须带 fixture+test+差异说明或标 `[原型未迁移]`（DR-06）。
- **失败诊断**：`FirstDivergence { observer, tick, action, event, resource_delta }` 五项（14 §2.3；是否增 `phase`/`field` 见 O-14-04）；阶段级定位用 12 §10.3 `Diverge` 与 `.wbd` 取证包；`replay --diff a.bin b.bin` 输出首个不同 tick/阶段/字段；保留两份存档与完整种子，不得提高容差。

### 2.1 V0 前置门 M0：网格/CA 内核基线（旧 V1；场景 `v1_grid_ca`）

- **目标**：把 `prototype/sim-core` 的网格/CA 结论迁入正式内核（fixture+test+差异说明），证明确定性、守恒与吞吐量级；建立 `TerrainBase` 16 B 注册表尺寸/偏移断言。
- **场景设置**：地图 1024² 与 2048² 空图（沙/水混合初始格）；种子 7（小世界/因果）与 1024（2048² 活跃块，草案 14 种子表）；初始条件三态：① 动态期（静态铺沙/水后自然沉降）；② 稳态 + 顶部降雨（32 水 + 2 沙/tick）；③ 稳态 + 局部笔刷（33×33 区，实注入约 2–3.4 格/tick）；另加元素覆盖层用例（水+熔岩、酸+石、火+木；19 章 `T-ELEM-04/05/11`）。
- **操作步骤**：`wb_headless scenario v1_grid_ca`；`bench ca --size 1024,2048 --threads 1,2,4,8,20 --ticks 200`；`replay --compare-threads 1,8`；`replay --compare-batch 1,2,5`；`cargo test -p wb_world`（`T-WG-01/18–26`、C-01/INV-01 偏移断言）。
- **输入**：`demos/v1_grid_ca.ron`（初始格分布、笔刷命令序列、tick 窗口）、`fixtures/cell_fields_registry.ron`。
- **原型对照值（`[原型通过]`，EV-P01…P16，`prototype-results.md` §sim-core；i7-12700H/20T·Win11，3 次取中位，约 50% 背景负载，`[波动]` 项只按量级；均 `[原型未迁移]`，不作正式阈值，正式金值由 M0 首跑入仓）**：
  - 1024² 全量串行 CA 1.79 ms/tick（p95 2.47–2.71；EV-P01）；脏块跳过动态 0.408 ms（活跃块 161/1024=15.7%；EV-P03）；静止 2.1 µs；局部笔刷 0.080 ms；顶部降雨 0.773 ms。
  - 2048² 全量串行 7.74 ms/tick（p95；EV-P02）；脏块跳过动态 0.982 ms；静止 8.1 µs；局部笔刷 0.124 ms；降雨 1.54 ms。
  - 并行全量（1024²/2048²，EV-P05）：2 线程 1.19/4.42 ms（1.60×）、4 线程 0.696/2.40 ms（2.77×/3.02×）、8 线程 0.404/1.38 ms（4.65×/5.25×）、20 线程 0.295/1.03 ms（6.38×/6.89×），全部与串行逐字节一致（EV-P16）。
  - 守恒校验：1024² `SAND=10132 WATER=105817 OK`（hash `5e78a38d63f5e3cb`，666 tick）；2048² `SAND=20973 WATER=422529 OK`（hash `904b896de7e928d6`，1301 tick）；调度 B/B2/C/D 访问次数与最终状态逐字节一致（checksum `b72cb7484b3f1d7f`；EV-P15/§结果表）。
  - 空间哈希 10 万点查询 1.03–1.11 µs（朴素 O(N²) 74×）、插入 32.9 ns/点、增删移 46.6 ns/op（EV-P07–P09）；A* 短距（8–32 格）median 8.6 µs、p95 27.8 µs、扩展 P50/P95 72/220；长距（约 150 格）median 381 µs、扩展中位 2525（944/1000 超 384）（EV-P10/P11）；流场 256² 建场 1.96 ms、回溯 0.5–0.8 µs（EV-P12）。
  - RNG：PCG32 1.12 ns/u32、xoshiro256** 0.96 ns/u32、白噪声 0.9 ms、4 倍频 fBm 40.5 ms（EV-P13）；存档 10 万实体 5.34 MiB：纯编码 1.22 ms/纯解码 1.38 ms（FNV-1a 校验另 5.52 ms，正式改用 CRC32/blake3；EV-P14）；调度 100 万条：全量 0.705 ms、相位分组 0.103 ms（6.3×；EV-P15）。
  - 补充原型（**未登记 EV-P**，`[原型实测·开发机]` `[原型未迁移]`）：mini-sim-demo 整步 512²/1024² median 0.302/0.376 ms、P95 0.431/0.503（门 2/4 ms PASS），P99 4.66/17.30 ms（因每 50 tick 全图 FNV 哈希 4.72/17.44 ms 导致 FAIL）；save-bench `world_hash` 1024² 23.2 ms / 2048² 93.7 ms；weather-elem-bench 2b 2a 见 §0.4；path-bench CSR/A*/PathQueue 见 §2.6。
- **通过标准**：串行 == 并行 == 脏块跳过逐字节一致；守恒等式成立；`size_of::<TerrainBase>() == 16`、`align_of == 4`、12 字段偏移断言（`C-01/INV-01`）与 `ChunkHot` 16 KiB（`INV-02`）成立；元素反应守恒（`T-WG-19`）；火不穿角（`T-WG-20`）；`alloc_per_step.p95 == 0`；正式内核 2a 环境 ≤ 常规 0.30 ms / 峰值 0.60 ms（`C-04/STG-2A`）；`elem_backlog` 可见且不静默丢；`world_hash` 按 cadence（每 400 tick/检查点）一致。
- **理论指标（R0 v0.3）**：1024² 2a 常规 0.30 / 峰值 0.60 ms、2048² 峰值 0.60 ms（`C-04/STG-2A`）；2b 1024² 常规 0.25 / 峰值 0.50、2048² 1.50（`STG-2B`；活跃元素 ≤64k、粗格 ≤16k/tick，`ENV-02`；GAP-P15 实测不达标待裁）；热层 16 B/格（1024²=16 MiB、2048²=64 MiB，`C-01/K-04`）；`cargo test --release` 11 项单测全过（原型）。
- **对应章节与验收门**：03/04/19/13/12/02；16 章 `M0`（V0 前置）。
- **现状**：`[原型通过]`（sim-core，EV-P01…P16；`prototype/sim-core`，i7-12700H/20T·Win11，3 次运行取中位，run1–run3 全部校验 PASS；`[原型未迁移]`）；正式内核与 `v1_grid_ca` 场景 `[未运行]`。

### 2.2 V0 前置门 M1：世界生成确定性回放（旧 V2；场景 `v2_worldgen`）

- **目标**：17 步生成管线可复现、可单测、可单独重跑；局部重算（`rehydro`，自适应半径 24→48→96→128→全图）与气候/雨影正确；同种子跨线程/跨进程 `content_hash` 与 `world_hash` 一致。
- **场景设置**：主验收 1024² seed 3271 Watershed；512² seed 135 Continent；2048² seed 8191 Continent；生成矩阵 4 style × 种子 {0,111,3271}；退化路径 512² seed 12345 Atoll（无火山/高山/高原）；小图 512² seed 7 Watershed（边界/环面）；1024² seed 4096 Archipelago（岛链/礁/浅海）。初始条件：`WorldHeader { gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, data_hash, content_hash }`，`worldgen.ron` 默认参数（`lapse_c_per_m = 0.35` 单源 `C-01/D-03`）。
- **操作步骤**：`wb_headless scenario v2_worldgen --seed 3271 --size 1024 --threads 1,8`；`gen` 等价子命令；`bench-gen --size 512,1024,2048 --threads 1,8`；`replay --verify`；`rehydro` 脚本（堵 Trunk 河 → 修桥）；`climate-season`；`validate-content`（数据 lint）。
- **输入**：`demos/v2_worldgen.ron`（GenParams + 编辑脚本 + 断言）；`gen_golden.json`（金值）；`fixtures/edits_v2.ron`。
- **预期可观测结果**：
  - 1024² 串行 ≤300 ms、8 线程 ≤100 ms（512² ≤60/25 ms；2048² ≤1200/450 ms；引用 03 生成预算与 13），`GenStats.ms_by_step` 输出 17 步耗时，每步与预算偏差 ≤50%（记录不硬卡）。
  - `content_hash`、`land_cells`、`river_cells`、`biome_cells` 命中 `gen_golden.json`；`GenStats` 跨线程逐字段相同。
  - 河流全部入海或 `LAKE_OUTLET`、无环；无孤立积水；陆地占比与 `land_target` 偏差 ≤3%；26 条生境规则 = 16 陆地 + 10 水体/冰（后者覆盖语义，M-02），每个 `BiomeId` 可达，`biome_cells` 求和 = n。
  - 雨影：平地西侧抬 20 格山脊后东坡 `moist ≤ 西坡 − 40`，拆后 ±1 复原、`shadow` 归 0；拆 3 格缺口只影响缺口及下风带，扫描行数 ≤3。
  - 堵 Trunk 河成 `LAKE`，面积随上游 `flux` 单调增，小编辑同步 ≤2 ms；修桥后 `water/flow_dir/flags` 回原值 ±1；`rehydro` 溢出 24→48→96 时与全图重算逐格一致。
  - 粗格气候（256²）vs 全分辨率：`temp` 差 ≤2 °C、`moist` 差 ≤8 占 99% 格；`NPP` 非负且季节变化；抬升 100 m 降 35 °C（±1）。
  - 元素脚本 `elem-fire`、`elem-water-lava` 期望 JSON 命中；`world_hash` 跨线程/跨块序一致（每 tick `StateHash` + 检查点 `world_hash`）。
- **通过标准**：`T-WG-01…16` 全过；5 个无头脚本（`gen`/`v2_worldgen`、`rehydro`、`elem-fire`、`elem-water-lava`、`climate-season`）期望 JSON 命中；金值未变（改生成算法必须同改 `gen_version` 并在 PR 说明）；CI 门禁 6 条（WG §6.4）全绿；`--threads 1` vs `8` 哈希一致。
- **理论指标**：1024² 热层 16 MiB；生成期临时峰值约 20 B/格（约 20 MiB，`C-04/MEM-07`）；`ClimateGrid` 256² 约 590 KiB（`C-04/MEM-02` 约 576 KiB）；17 步预算合计约 160 ms（`[推断]`）。
- **对应章节与验收门**：03/04/19/12/13；16 章 `M1`（V0 前置）。
- **现状**：`[未运行]`（正式内核）；`prototype/worldgen-bench` 目录在盘、**结果未落盘**（`[未运行]`）；`proto/` 其余数字不得引用。

### 2.3 V0 垂直切片门（旧 V4；门 M3/M9；`v0_slice` + 官方三入口）

- **目标**：垂直切片——一个具名个体的**一天**（`DAY_TICKS=240` tick，即 24 s 模拟时间）与**一生**（80 年 = 32,000 tick）可点开查全：需求 → 考虑项 → LifeEvent → Job → 事实 → 编年史；官方三剧本 `first-minute` / `first-accident` / `first-year` 与 `v0_slice` 通过；先于广度（PL-12/L-07）。
- **场景设置**：① 512² seed 7 小世界（一户/一聚落，可控，用于三组因果与 `first-accident`）；② 512² seed 135 80 年家谱（`longrun --ticks 32000 --genealogy`）；③ 1024² seed 3271 三处火种（S0 开局，3 处 × 3–6 户、约 24 成人、每户 2 年口粮）跑 400 tick 一天切片与 4,000 tick 十年冒烟。初始条件：S0 火种开局；无神力干预（`first-accident` 除外：放一条龙）；`--threads 1,8`。`V0a`：M3 后个体短窗（`first-accident --profile m3` 狼/避险版），`V0b`：M9 后完整切片（龙版 + `v0_slice`）。
- **操作步骤**：`wb_headless scenario --run v0_slice`；`wb_headless scenario --run first-minute|first-accident|first-year`（`--profile m3` 子集）；`longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400`；观察器 3 次点击定位出生/婚姻/迁居/死亡；暂停逐步；`scenario v4_life_day`（一天 240 tick）与 `scenario v4_life_span`；`scenario v4_save_replay`（存档→读档→续跑）。
- **输入**：`demos/v0_slice.ron`、`v4_first_minute.ron`、`v4_first_accident.ron`、`v4_first_year.ron`、`v4_life_span.ron`、`v4_life_day.ron`；`assertions.ron`。
- **预期可观测结果**：
  - **一天（240 tick）**：每 tick 可查当前动作、理由、前二候选与首个被拒原因；需求 Q12 0→4096 单调、无浮点进裁决；迟滞（hunger 在 25–55 摆动 1000 tick 只切 Eat 一次）；LifeEvent 冷却/互斥/每角色每季 ≤1、`execute→record→notify`、失败不落史；`Fact` 当 tick 可见。
  - **一生（32,000 tick）**：每个活人可沿父母链追溯到开局始祖或一次有记录出生；无孤儿引用；死者 ID 仍在档案可查；继承总量守恒；婚配 7 约束；跨镇婚配有成婚事实与迁居原因；同一年龄段死亡分布无异常尖峰；内存不随年数线性膨胀（档案分页）。
  - **官方三剧本（OE-01…03）**：`first-minute`——镜头落河谷，能看清一户人劳动；缩小可见无人区、异地家庭、水域生物；截图入 `docs/evidence/screens/`。`first-accident`——放龙可辨认盘旋/休息/觅食/追逐/进食/离去 6 状态；暂停可查到「刺激来源→感知者→决定→目标→结果→失败理由→下一步」；山后的人继续干活；可复现「有人跑/有人观望/有人没察觉」（`first_accident_perception_matrix`）。`first-year`——名字/亲属/死亡/共同经历可追溯；家庭分家/迁居；食物/仓库账平；某人一生可查（≤3 次定位到出生、婚姻、迁居、死亡及原因）。
  - **`v0_slice`**：投放→观察→神力→存档→读档的最小闭环；V0 示范神力集（投放、雨、火、闪电、地震、火山、海啸、治愈、伤害、资助、调停、撤销）与示范神话 `dragon`（05 §6.2 RON 状态表）每项有命中预览截图与可查后果；撤销恢复 revision 与实体；龙掠城可追到具体死亡、损毁与幸存者。
  - **观察器**：`first_divergence` 输出五项；`display_count_equals_roster`、`lod_expands_to_ids`、`dead_person_observable`、`animation_phase_from_distance_not_slot`、`dragon_cross_own_width_under_2s` 通过。
- **通过标准**：`H-01…H-13` 全过；官方三剧本与 `v0_slice` 进 `verify`；三组因果（龙恐/狼鹿）齐全；`--threads 1,8` 哈希相同（每 tick `StateHash` + 检查点 `world_hash`）；观察器可解释第一处分歧；禁止私有构造器（除最小夹具外测试必须经 `World::new`）；无 `town.pop` 直接写入者；`C-04/GATE-14` 零命中。
- **理论指标（R0 v0.3）**：`C-04/STG-4U` 效用/规则 0.20/0.30 ms、`STG-4P` 路径 0.30/0.50 ms、`STG-7` 周期 0.20/0.30 ms（R-HL 旧「06 分配 0.55 ms」为研究稿初值，非 R0 冻结行，不再引用）；`bench_life_event_10k` 摊薄 <0.3 ms/tick（ai-bench 未登记原型：宏观 LifeEvent 20,000 群体 E=100/250/500 = 7.9/19.4/38.9 µs/tick、具名 2,000 人 1/100 错峰 9.6 µs/tick `[原型实测·开发机]` `[原型未迁移]`）；`bench_lod_roundtrip` 人口/物品误差 0、事件误差 ≤1‰；`bench_match_20x20` <0.15 ms；80 年家谱内存有界（档案分页）。
- **对应章节与验收门**：05/06/07/16/22/10/14/01；16 章 **V0**（= 旧 M3/M9 门）。
- **现状**：`[未运行]`。

### 2.4 V1 demo 剧本：投放→观察→神力→存档→读档（门 M3/M7/M9）

- **目标**：默认火种开局 → 观察任一人 → 施放 1 次神力 → 存档 → 读档续跑；把 06/07/08 的个体/保管/存档闭环做成可重复的官方 demo 剧本，且 `EV-DEMO-01…06` 全部可运行、可判定。
- **场景设置**：① 1024² seed 3271 默认开局（样例 `demos/v1_first_power.ron`：`SetSpeed 10` @tick 0、`Power Lightning` @tick 10、`Save` @200、`Load` @201；`ticks=1000`；`checkpoints=[200,400,800,1000]`）；② `v4_jobs`：满仓拒绝有原因并可重试（`Wake`），守恒报告 `v4_conservation`；③ `v4_save_replay`：存档→读档→续跑 400 tick；④ 断桥/沉船/易手等故障剧本走 FT-01…FT-08。初始条件：S0 三处火种；神力 1 次 + save/load；`--threads 1,8`。
- **操作步骤**：`wb_headless scenario v1_first_power`；`wb_headless scenario --run v4_jobs`；`wb_headless scenario --run v4_conservation`；`wb_headless scenario v4_save_replay`；`wb_headless replay --seed 135 --ticks 2000 --save-every 400 --resume`。
- **输入**：`demos/v1_first_power.ron`、`v4_jobs.ron`、`v4_save_replay.ron`、`fixtures/s0_founders.ron`、`assertions.ron`。
- **预期可观测结果**：四类产物齐全；`PowerUsed` 恰 1 条、`PowerRefused` 0 条；读档续跑与连续跑 `world_hash` 逐字节一致（DA-06，检查点每 400 tick）；`ops` 窗口/预留/Chronicle/prominence/市场入档或可重建；工单/保管守恒（`MaterialLedger` 账平）；`StateHash` 每 tick/50 tick 一致、`world_hash` 检查点一致；`audit_violations == 0`。
- **通过标准**：14 §10.2 V1 行全部判据；`DA-06`、`H-14…H-24`、`FT-01/02/05/07` 通过；`EV-DEMO-02` 通过；存档段 0–22 往返、TOC/`file_hash` 校验通过（`C-03/SAVE-*`；`C-04/GATE-05`）。
- **理论指标**：热层 16 B/格、`ChunkHot` 16 KiB；保存/读档走段 0–22；`world_hash` 仅检查点（每 400 tick）计算（默认档 P95 4 ms 不含全图哈希；见 §0.4）。
- **对应章节与验收门**：06/07/08/12/14/16；16 章 **V1**（M3/M7/M9）。
- **现状**：`[未运行]`；原型侧 save-bench（`[原型实测·开发机]`，未登记 EV-P）已证明简化 WBSV 23 段往返 `world_hash`+重编码字节一致 3/3、回放 10,000 tick 0.476 ms/tick、篡改首条命令在首个 StateHash 检查点 `tick=400 part=roster` 报错；`[原型未迁移]`。

### 2.5 V2 数值/故事长跑：聚落→经济→国家 1000 年（旧 V5；门 M4）

- **目标**：05/06/07/08 耦合闭环在 100 年（S0–S4，40,000 tick）必过，并扩展到 **1000 年 = 400,000 tick** 规模，检验经济/政权/编年史/宏观 LOD/规模预算的长期稳定与确定性；16 章 V2 同时覆盖数值平衡长跑与观察者一致性。
- **场景设置**：① 1024² seed 3271 三处合格地（主脚本 `ignite_to_realm`，`--seed 3271 --map 1024 --ticks 40000 --scenario ignite_to_realm --dump metrics.json --asserts scenario_asserts.ron`）；② 512² seed 135/136 对照（三处火种十年 4,000 tick + 20,000 tick 无城镇 `--eco-run`）；③ 2048² seed 8191 大档对照；④ 1000 年扩展：`--ticks 400000 --checkpoints 40000,80000,160000,240000,320000,400000 --save-at 200000 --audit-every 400`，默认档 2000 具名 + 20,000 统计群体（C1，铁律 2：统计群体可展开为成员 ID，默认统计只认具名个体）；⑤ 中途倍速 10×（`speed_requested=10`、`speed_achieved` 如实写）；⑥ 80 年家谱 `longrun --ticks 32000 --maps 512:135 --genealogy`。初始条件：S0 3 处 × 3–6 户、约 24 成人、每户 2 年口粮；无干预；`--audit-every 400`。
- **操作步骤**：分阶段断言 S0–S4；每 40,000 tick 输出 `metrics.json`；半程读档续跑 vs 不读档对比 `world_hash`；`bench --profile default --content C1 --ticks 20000 --json`；`scenario ignite_to_realm`（三火种十年）；`longrun --ticks 20000 --maps 512:135,512:136,512:3271 --audit-every 400 --save-at 10000 --compare-end`。
- **输入**：`demos/v5_ignite_to_realm.ron`、`scenario_asserts.ron`、`fixtures/s0_founders.ron`。
- **预期可观测结果（S0–S4 阶段断言，来自 R-HL §5.2）**：
  - S0 火种（第 0 年）：3 处 × 3–6 户；约 24 成人；每户 2 年口粮；人口守恒、每个 PersonId 可查、`FoundHousehold` = 户数、无 `Birth`；户数 9–18、食物 ≥2×年耗。
  - S1 立足（1–2 年，1–800 tick）：首次采集/狩猎/取水；首座房屋四阶段完工；首个仓；材料守恒、每座房 `work_done` 只增、无负库存、无饿死；完工房 ≥ 户数×0.6、人均粮 ≥3。
  - S2 村落（2–10 年，800–4,000 tick）：首婚、首生、首死；≥3 种 JobKind；首个工坊/配方；技能等级出现；每起死亡有 `LifeArchive`、出生有 `Birth`+母亲、婚配约束通过、`SeasonLabor` 生效；人口 +20%~+80%、技能 ≥1 者 ≥30%、饥荒 ≤1；10 年冒烟 `T-HS-31`（4,000 tick）。
  - S3 集镇（10–40 年，4,000–16,000 tick）：第二聚落（迁居/拓荒）；首条贸易路线；首批科技；首个 `Faith`；首个 `Motion`；首份编年史年条；迁居出发瞬间母城 −n、在途 +n、总数不变；贸易守恒；价格随供需变动；议案有证据；2–4 聚落、贸易量 >0、价格波动 <±50%/周期、科技 ≥2。
  - S4 国家（40–100 年，16,000–40,000 tick）：首个 `Realm` 成立（六条件）；领袖/继承人；疆域 `Chunk.owner` 非零；与邻国建交/宣战/停战至少其一；至少一次灭亡或合并；I1–I10 全过、`RealmFell` 恰一条、幸存者 `SurvivorFate` 数 = 灭亡前成员数、编年史含 Permanent 条目；1–3 政权、领土 >0 格、战争 ≤2 次、人口 200–2,000。
  - **1000 年扩展**（`[设计初值，M4 实测校准]`，不得写成已达标）：每 40,000 tick 审计违规 0；永久编年史条目不丢、软上限 600/国生效；价格有界无 NaN；国库/物料/人口/文化权重守恒；人口不爆炸（≤默认档上限）且不完全灭绝（≥1 政权存活或灭亡已归档）；战争/瘟疫/灾害不产生无界链式；`speed_achieved` 如实；半程读档续跑逐字段一致；无 panic/NaN/死锁；`throughput_sps` 与 P50/P95/P99 写入报告。
- **通过标准**：S0–S4 全部 MUST 断言 + `S-01…S-05` + `H-14…H-39` + `T-PF-01…08` + 四本账（物种账 13 列 `Ledger::check`，`closing == census`）+ 幽灵人口守卫 + 观察者一致性（一直观察 vs 从未观察摘要一致）+ 读档续跑逐字段一致；性能门禁（`C-04/TIER-02`：P95 ≤4 ms、P99 ≤8 ms；`C-04/GATE-07…11`；`GATE-09`）与 1× ≥60 FPS（`C-04/TIER-05`）。
- **理论指标与耗时（R0 v0.3）**：默认档 1024² 周期阶段 `C-04/STG-7` 0.20/0.30 ms、规划 0.50/0.80 ms（06/07/08 共享，R-HL 旧 0.55/0.45/0.40 非 R0 冻结行）；大档 2048² P95 ≤8 / P99 ≤16 ms、内存 ≤1 GiB；压力档 P95 ≤12 / P99 ≤24 ms（尽力）、内存 ≤2 GiB（`TIER-03/04`）。耗时：400,000 tick × P95 4 ms ≈ 1,600 s ≈ 26.7 分钟纯模拟预算（默认档【推算】；无头墙钟与并行另计；1× 实时为 40,000 s ≈ 11.1 h），1000 年放 nightly/weekly，不进提交级 CI（O-14-05 仍开放：是否采用「宏观倍速替代口径」须主进程裁决，不得擅设）。
- **对应章节与验收门**：06/07/08/21/22/12/13/14；16 章 **V2**（门 M4）与 V3 性能部分。
- **现状**：`[未运行]`（前作对照只作历史：V2 20,000 步三图期末 224/146/174 人、存档 5.2–5.9 MB，`EV-05`；V1 十年数字标【旧构建·旧规则】不得当基线，EV-04）。原型侧：ai-bench（未登记 EV-P）时间轮 4096 桶空轮 2.5 ns/tick、入轮 33.1 ns/op、25 系统分频 27.2 ns/tick；宏观 LifeEvent 20,000 群体 7.9–38.9 µs/tick；JobClaim 512 槽默认档 156.9 µs/tick（争用 95.3%）；`[原型实测·开发机]` `[原型未迁移]`。

### 2.6 V3 性能/生态/灾害回归（旧 V3 + 16 章 V3 性能压测；门 M2/M4）

- **目标**：C0 内容档（40 物种、≈1,000 规则容量；M-01）加载并通过 `validate()`；生态账本守恒、演替/火/留种、规则覆盖、规则求值性能与规模阀门可用；四档 × 内容档 C0/C1/C2 基准与远区积分/观察者一致性；2048²、10× 稳定、100× 尽力且如实显示。16 章 V3 同时覆盖生态/天气/灾害回归。
- **场景设置**：512² seed 135 Continent，`--eco-run --ticks 10000 --no-towns`（25 年）；512² seed 136 雷击火灾与灾后恢复（四镇，第 2000 步雷击）；动物园沙盒（每群系一图 + 元素场）统计 `rule_hits[id]`；1024² seed 3271 用于 `--creatures 4000 --rules` 压力抽检；`v3_eco_smoke` 场景（16 章 M4/M5 引用）；性能压测四档（512²/1024²/2048²/压力档）× 内容档 C0/C1/C2，含 `v6_content_audit`（全量加载 + 2,000 tick 抽检）。初始条件：无城镇；C0 内容档；物种按 12 群系分布表投放；火/水/植被/物种账本开启。
- **操作步骤**：`wb_headless validate-content --content C0`；`wb_data --validate --lint --stats --coverage`；`wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`；`wb_headless --smoke creature:<id>`；`wb_headless scenario v3_eco_smoke`；`wb_headless scenario --run v6_content_audit`；`wb_headless bench --profile all --content C0|C1|C2 --json`；`wb_headless --rules-test`。
- **输入**：`demos/v3_ecology.ron`（物种投放表、火/雷击命令序列、断言）；`demos/v6_content_audit.ron`；`fixtures/zoo_biomes/`。
- **预期可观测结果**：
  - `validate` 0 error（L1/L2 全过）；每条 Handwritten 规则至少 1 次 `rule_hits`，未触发规则列白名单 `runtime_only` 且为空或逐条有理由；每条 `Hunt/Fear/Myth` 关键关系三组测试齐全。
  - `balance_ok=true`、桶溢出 = 0、`closing == census`（13 列 `Ledger::check`）；每物种收支方程每 1,000 tick 核对为零；无物种爆炸或全灭（三种子 20,000 tick）；火烧尽林地后 ≥1 次留种恢复；火/天气/灾害三组（`T-HZ-01/02`、`T-WX-01`）通过。
  - 无 NaN/panic/死锁；过程指标 `rules_evaluated_per_tick`、`ai_evals_per_tick`、`deferred_evals`、`path_requests_*`、`path_ms_p95`、`active_chunks`、`elem_active_cells`、`elem_backlog`、`alloc_per_step`、`backlog_ticks` 写入报告且在预算/DEG 触发阈值内；LOD2+ ≤2,500、LOD3 ≤24（研究稿初值，`[设计初值]`）；每年输出列（草案 04 §11.2）：人口、物种数、植被量、火次数、恢复次数。
  - 基准报告字段齐全（14 §4.4 必填 + `BenchReport` 同名子集）；`speed_achieved`/`backlog_ticks` 如实；差距写原因不改预算。
- **通过标准**：内容三层门禁（20 章 `CN-L1/L2/L3/SMOKE/DA/REL/PERF` 族，旧 CN-01…12 别名）通过；三组测试齐全；`eco-run` 10000 tick 无 panic；`Ledger` 13 列闭合且与 06 15 变体 `DeathCause` 映射完整（T-WG-17、C-15）；`T-WG-19/24` 等通过；`T-PF-01…08`、`T-WX-01/08`、`T-HZ-01/02/20` 通过；`C-04/GATE-07…11` 达标或差距如实登记；`INTEGRATE` 未过 `DA-11` 时默认关（fallback `DeferredSettlement`）。
- **理论指标与原型证据**：
  - 规则求值：目标 0.35–0.7 ms/tick、P99 ≤1.5 ms（`[设计估算]`，CR §7.2）；`4u` 常规 0.20 / 峰值 0.30 ms（`C-04/STG-4U`）；2,000 次规则查询/tick 目标 ≤0.30 ms。ai-bench 未登记原型：128 条规则 `event×tag` 位集索引 35.8 ns/query（2,000 次/tick 70.3 µs）、1024 条 80.9 ns（162 µs）、4096 条 183.5 ns（367 µs，超 0.30 ms 1.22×）；content-schema（EV-P32）20k 规则朴素查询 44.6 µs/query → 500 事件/tick 22–32 ms → 须复合倒排 + 编译 ID；效用 AI N=2000 think=1 45.1 µs；JobClaim 512 槽 156.9 µs/tick → 三者同 tick 达峰 272 µs（4u 峰值 91%、常规 136%），建议按 `C-04/DEG-05` deferred/错峰。
  - 生态/天气/灾害：2a 常规 0.30 / 峰值 0.60 ms；天气子帽 ≤0.13 ms（错相后 P95 0.135 ms 接近未达标，平均 0.013 ms）；灾害 5 类各 1 个 P50 0.060/P95 0.120 ms、20 个 0.191/0.296 ms；`elem_backlog` 可见；`alloc_per_step.p95 == 0`（`C-04/GATE-07`，待激活）。
  - 性能档：1024² 常规 2.32 / 峰值 4.00 ms；512² 2.00；2048² 8.00；压力 12.00（`C-04/TIER-*`）；`C-04/GATE-08` 固定工作量配额 + `path_ms_p95≤1.0 ms` 峰值上限（path-bench 未登记原型：PathQueue mixed 700 µs tick P95 0.725 ms、1000 µs P95 1.022 ms；固定 4096 扩展/tick 1.52 ms 超 0.70/1.0 → 建议 `PATH_EXPANSIONS_PER_TICK` 2000–2500 或短整跑+长分片，GAP-P17 待 09/13/R0 复核）。
- **对应章节与验收门**：04/05/19/20/21/13/14；16 章 **V3**（门 M2/M4）。
- **现状**：`[未运行]`（正式内核 `wb_data::validate()` / `wb_headless` 未实现）；原型 `content-schema` `[原型通过]`（EV-P29…P32，`[原型未迁移]`）；`weather-elem-bench`/`ai-bench` `[原型实测·开发机]`（未登记 EV-P，`[原型未迁移]`）；`economy-bench`/`artqa-pipeline` 结果未落盘 `[未运行]`。

### 2.7 V4 美术/截图/性能/跨平台（旧 V6；门 M5/M6；`v6_content_audit` + 截图矩阵 + 跨平台 L2）

- **目标**：像素完美缩放与像素一致性、渲染预算、美术量化指标（`M-01…M-28`）、72 张截图矩阵（`ART-T10`/`M-25` 为构建闸的 18 张基准）、演出诚实性（画面即名册）、跨平台逻辑一致与干净机离线可运行、发布前一致性（16 章 V4）。
- **场景设置**：1024² seed 3271 世界 + 截图固定种子 65537（跨平台像素一致性）；固定 tick 4,000、固定相机位置/缩放、画质档「高」、关闭动画随机相位、固定渲染 LOD 档（显式 `set_lod_tier`，避开滞回边界）；矩阵 = 4 时段（白昼/黄昏/夜晚/黎明）× 3 缩放（3.5/14/48 px/格，5 章口径）× 6 视口（1920×1080、1440×900、1024×600、768×1024、390×844、320×568）= 72 张（14 §7 结构计数；25 `M-25`/`ART-T10` 构建闸基准为 4 时段×3 缩放 + 春季/夜灯/雨天 3 张 = 18 张口径）；另加 7 种图层切换（地形、温度、湿度、资源、疆域、威胁、物种分布）与渲染 LOD 档位截图（远/中/近）。初始条件：参考渲染器 + 固定 GPU 驱动族基线目录（≥3 族后复核容差，O-14-08）。
- **操作步骤**：`wb_app --screenshot-script shots.toml --out screenshots/`；`wb_headless bench --profile all --content C0|C1|C2 --json`；`cargo test -p wb_render -p wb_data -p wb_app -- art`；`make art-check` / `make art`（`check_art`/`icon_check`/`artqa`/`fx_check`/`pack_atlas --report`/`palette_lint`）；`wb_headless scenario --run v6_content_audit`；跨平台 CI（windows-latest + ubuntu-latest）同种子 2000 tick 对比 `StateHash` 报告；干净机断网 `first-minute`；人工走查表（可玩/可点/可解释/响应式 + 验收五问）。
- **输入**：`demos/v6_shots.toml`、`fixtures/art_baseline/`、`anims.ron`/`anim_map.ron`、`species_art.ron`、`palette.ron`、`icon_registry.ron`、`toolbar.ron`。
- **预期可观测结果**：
  - 同机同驱动逐像素一致；跨机每通道 ≤2 且差异像素 ≤0.5%；MAD ≤2/255；变化像素 ≤0.5%；避开滞回边界；静止对象帧不变、暂停冻结、水纹随显示时钟（`DisplayClock`）。
  - 调色板：世界素材不透明像素 ∈ P01–P64 100%；唯一色 64（P60 = `#ff3b30`，M-03）；UI/特效/着色器独立调色板；描边 `#2a1a12` 1 px 无抗锯齿；每帧四边透明 ≥1 px（图标 ≥2 px）。
  - 图标：注册表并集全覆盖（`icon_count_equals_registry`，物种/生境/资源/建筑/神力/工具；基线 128 → 16 章 A2 目标 250–320+）；RGBA/轮廓/24 px 三哈希唯一；`icon_unique_rgba_silhouette_24px`、`icons_distinct_at_24px` 通过；工具栏由注册表生成（不手写清单）。
  - 动画：帧数 = `anim_map.ron` ↔ 10 §3.3/25 §5.2 表（10 fps 默认）；锚点帧间一致、脚底漂移 ≤1 屏幕像素（16 px/格）；`fight` 的 `hit` 帧与裁决 tick 100% 对齐（窗口 ≤1 tick）；步态相位 = `floor(dist/stride×6)`，静止 100 tick 不变，100 个随机速度下帧率 ∈[6,15] 或触发降帧；「走过自身画宽」≤2 s。
  - 图集：无重叠、gutter ≥2、anchor ∈ rect、帧名唯一、`anim ⊆ AnimState`；每页占用 ≥80%（25 ART-T19 要求利用率 ≥75% 与预算档 low ≤16 / medium ≤64 / high ≤128 MiB，含法线与字体；high 主图集 `atlas_entities` 4096²、其余 ≤2048²）；过渡用 dual-grid（26×16 + 141 + 24 = **581 帧**；旧 580 近似按 581 计算式；M-08-7/25）；全屏天气与核爆大表**不烘焙**（pixelfx：原始 RGBA 2.94 GB、雨解码 52.7 MB、核爆 132 MB → WGSL pass）。
  - 渲染预算：可见实体起步 ≤5,000（`C-04/RENDER-04`）；过绘 low/medium ≤2.5×、high ≤10×（10 章 §9.4 裁决，D-10-09；R0 `RENDER-04` 尚待同步）；纹理三档（M-03/M-08-7）；主线程快照同步 ≤1.5 ms；UI ≤1 ms；1× 1080p 中端独显 ≥60 FPS、集显 ≥30（`C-04/TIER-05`）；draw call 单批 ≤4096 实例、实体类批次 ≤8、地面批次 ≤128（10 §9.5；不再写旧「≤40/30/20」）；冷启动不写死（引 13）。
  - 演出诚实性：`display_count_equals_roster`（近景 1:1、LOD 展开后相等、压力档标注）、`lod_expands_to_ids`、`dead_person_observable`、`action_pose_mapping`、`first_accident_perception_matrix` 通过；切换图层/渲染 LOD 不改模拟哈希（`T-PF-04/05`、`T-PERF-21`）。
  - 跨平台/发布前：L1 同机逐字节一致；L2 跨平台逻辑一致报告（`DA-10`，`DetL1–L3` 分级）；干净机断网 `first-minute` 通过；全量回放通过；`CREDITS.csv`/`THIRD_PARTY_NOTICES.txt`/AI 披露表齐全（ART-T20/21）。
- **通过标准**：`ART-T01…T26`（25 §10.1；至少自动闸 + 构建闸全绿）+ 演出诚实性测试 + 72 张截图矩阵（提交级 6 张子集）+ 人工走查表；`palette_lint`/`atlas_pack_and_bounds`/`icon_*`/`screenshot_matrix`/`fx_check` 进 CI；六视口响应式验收；跨平台 L2 结论（通过或差距说明）。
- **理论指标与原型证据**：13 §7 与 `C-04/RENDER-01…06`；1× 60 FPS；默认档内存 ≤512 MiB（`C-04/MEM-02`）。原型 render-demo（EV-P17…P24，`[原型通过]` 已登记，`[原型未迁移]`；RTX 3060 Laptop/Vulkan/wgpu 31.0.1·离屏无呈现·非 Bevy）：rt640 实例化单页 Y 排序 5 draw，20k 精灵串行 P50/P95 0.741/0.933 ms、GPU 场景 0.136/0.138 ms、流水线 0.189 ms/帧、1% low 806 FPS；20k 逐精灵 20,004 draw 串行 P95 2.74 ms；Bevy 0.20.1 内置 `Sprite` 20k 最乐观 P50 18.69/P95 21.19 ms（1% low 41.9 FPS，不达 60）→ 20k 压测须自研 48 B 实例批或 LOD 压到 2k–5k；软渲染 20k@640×360 19.15 ms（52 FPS）→ 软渲染仅 ≤5k 可见兜底；纹理 9 MiB（4×4096² 不可行）。pixelfx（EV-P33…P35，已登记）：`check.mjs` 244 pass/0 fail/4 warn；320×180 全屏 2–4 ms；原始资产 2.94 GB 不入库。
- **对应章节与验收门**：10/11/25/19/13/14/01；16 章 **V4**（A1–A3 + M9 + V4；M5/M6 门）。
- **现状**：`[未运行]`（正式 `wb_app`/`wb_render`）；原型 render-demo/pixelfx `[原型通过]`（EV-P17–P24 / EV-P33–P35，`[原型未迁移]`）；`artqa-pipeline` 目录在盘、结果未落盘 `[未运行]`。

### 2.8 Demo 汇总矩阵（V0–V4 + V0 前置门）

| 16 章编号 | 种子/旧编号 | 主种子/地图 | 规模 | 必过用例族 | 种子门 | 提交级 CI | 耗时量级 |
|---|---|---|---|---|---|---|---|
| V0 前置 A | 旧 V1 `v1_grid_ca` | 7、1024 / 1024²、2048² | 200–1301 tick | T-WG-01/18–26、T-ELEM-01…26、DA-01…05、PF-CA | M0 | 冒烟 1024² | 分钟 |
| V0 前置 B | 旧 V2 `v2_worldgen` | 3271/1024²、135/512²、8191/2048²、0/111/4096/12345/7 | 单次生成 + rehydro | T-WG-01…16、DA-04/05/09 | M1 | 是（金值） | 分钟 |
| **V0** 垂直切片门 | 旧 V4 `v0_slice` / `first-minute` / `first-accident` / `first-year` | 7、135、3271 | 240 / 4,000 / 32,000 tick | H-01…H-13、OE-01…03、AR-11…14、DA-06 | M3/M9 | 子集（三剧本短窗） | 分钟–小时 |
| **V1** demo 剧本 | 旧 V4 存读档部分 `v1_first_power`/`v4_jobs`/`v4_conservation`/`v4_save_replay` | 3271 / 1024² | 1,000–4,000 tick | DA-06、H-14…H-24、FT-01/02/05/07、EV-DEMO-02 | M3/M7/M9 | 子集 | 分钟 |
| **V2** 数值/故事长跑 | 旧 V5 `ignite_to_realm`/`longrun` | 3271/1024²、135/136/512²、8191/2048² | 40,000 / 400,000 tick | H-14…H-39、S0–S4、S-01…S-05、T-HS-01…40、T-PF-01…08、DA-06/08/11、FT-16 | M4 | 否（夜间/weekly） | 分钟–小时 |
| **V3** 性能/生态/灾害回归 | 旧 V3 `v3_eco_smoke` + `v6_content_audit` + `bench --profile all` | 135/136/3271、四档 | 10,000–20,000 tick | CN-* 族、T-WG-17/19/24、T-WX/HZ、T-PERF-*、DA-11、FT-16 | M2/M4 | 子集（`validate-content` + `v3_eco_smoke` 短窗） | 分钟–小时 |
| **V4** 美术/截图/跨平台 | 旧 V6 截图 + 跨平台 L2 | 3271、65537 / 1024² | 固定 tick 4,000 + 四档 bench | ART-T01…26、M-01…M-28、M-25/AR-10、T-PF-04/05、DA-10 | M5/M6 | 6 张子集 + `make art-check` | 分钟–数小时 |
| （复跑） | 旧 M6 发布复跑 | 全部 | 全部 | V0–V4 全量 + FT-01…16 + 跨平台 L2 | M6 | 发布前 | 数小时 |

---

## 3. 逻辑测试用例目录

### 3.1 字段说明与编号体系

- 列：`来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 | 现状（新增列，26 章必填）`。
- **方式**：`自动` = 脚本化测试（`cargo test`/`wb_headless scenario`/CI 门禁可判定）；`自动+人工` = 自动断言 + 人工抽看截图/观察器；`人工` = 只能走查（可解释性/观感/验收五问），但必须留截图或记录。
- **优先级**：P0 = 阻断架构/确定性/发布；P1 = 影响规模与正确性；P2 = 打磨。
- **三组类别**：用例编号本身已隐含正例/反例/边界（R-WX 表有「组」列，本目录并入名称）；H-xx 用例的正/反/边界见 R-HL §5.1。
- 现有编号**不重排**；新增横切用例见 §3.5（含本次同步新增 `DA-16…18`）；新章（19–25）用例族见 §3.7（只索引不改号）。
- 命名空间 owner：`T-WG-*`（03/04/19）、`T-ELEM-*`（19）、`CN-*`（20）、`WX-xx` 族=21（`T-WX/HZ/PW/MY/CV/PF-*`）、`H-*`（06/07/08）、`T-HS-*`（22）、`P-*`（09）、`T05-*`（05）、`T-ECO-*`（04）、`R10-*`（11）、`ART-T01…26`/`M-01…M-28`（10/11/25）、`T-PERF-*`（13）、`MP-T*`/`MOD-T*`/`HK-T*`（23）、`LLM-T*`/`INV-24-*`（24）、`R-*`（01）；横切：`DA-*`、`CN-*`、`AR-*`、`FT-*`、`S-*`/`S0–S4`、`OE-*`、`EV-DEMO-*`（owner 14/26）。

### 3.2 世界生成 / 气候 / 网格物理（来源：R-WG §6.1，T-WG-01…26；owner 03/04/19）

| 来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-WG §6.1 | T-WG-01 | 注册表尺寸 | 编译期/单测 | `size_of::<TerrainBase>()==16`、`align_of==4`、12 字段偏移断言（`C-01/INV-01`）；`ChunkHot`=16 KiB（`INV-02`）；无重复字段名；每个 Hot 字段 owner 合法 | A-01/R0 v0.3；03/04/19 | P0 | 自动 |
| R-WG §6.1 | T-WG-02 | 同种子跨线程哈希 | 1024²×4 style×种子 {0,111,3271}；threads 1 vs 8 | `content_hash` 相同；`GenStats` 逐字段相同；每 tick `StateHash` 相同 | C-02；03/12 | P0 | 自动 |
| R-WG §6.1 | T-WG-03 | 生成金值 | 1024² Watershed seed 3271 | `content_hash`、`land_cells`、`river_cells`、`biome_cells` 对比 `gen_golden.json` | WG §6.4；03 | P0 | 自动 |
| R-WG §6.1 | T-WG-04 | 河流连通/无环 | 每 style×3 种子 | 每个 RIVER 沿 `flow_dir` 高 3 位 ≤n 步到海或 `LAKE_OUTLET`；无环；`flow_level==0 → dir==0` | C-03/R0 C-01/H-10A；03 | P0 | 自动 |
| R-WG §6.1 | T-WG-05 | 无孤立积水 | 同上 | 每个 `water>0` 格要么连通海，要么属湖/塘且有 `LAKE_OUTLET` | C-03；03 | P0 | 自动 |
| R-WG §6.1 | T-WG-06 | `flow_dir` 等级与 `RiverClass` | 构造 flux 序列 | T=1833 时 flux 1832→None、1833→Creek、5499→Trunk、16497→Great、49491→Mega；`flux_est` 与 `1<<level` 一致；`river_class()` 按 `C-01/H-10A` | C-03；03/04/09 | P1 | 自动 |
| R-WG §6.1 | T-WG-07 | 生境计数 | 统计 `biomes.ron` 规则 | 26 条 = 16 陆地 + 10 水体/冰；每个 `BiomeId` 至少 1 条可达；后者覆盖语义（M-02）；`biome_cells` 求和 = n | D-07/M-02；04 | P0 | 自动 |
| R-WG §6.1 | T-WG-08 | 陆地占比 | 4 style×5 种子 | 与 `land_target` 偏差 ≤3% | 03 | P1 | 自动 |
| R-WG §6.1 | T-WG-09 | 雨影形成/拆山 | 平地西侧抬 20 格山脊 | 东坡 `moist ≤ 西坡−40`；拆后 ±1 回到原值；`shadow` 归 0 | C-03；04 | P1 | 自动 |
| R-WG §6.1 | T-WG-10 | 雨影编辑局部性 | 山脊中段拆 3 格缺口 | 只有缺口及下风带变湿；扫描行数 ≤3；收敛步数 ≤W | C-03；04 | P1 | 自动 |
| R-WG §6.1 | T-WG-11 | 堵河成湖 | 1024² seed 3271 堵 Trunk 河 | 堵点上方形成 `LAKE`；面积随上游 flux 单调增；`hydro=true`；≤2 ms（小编辑） | 03 `rehydro` | P0 | 自动 |
| R-WG §6.1 | T-WG-12 | 修桥湖消 | 移除堵点 | 湖消失；`water/flow_dir/flags` 回原值（±1） | 03 `rehydro` | P0 | 自动 |
| R-WG §6.1 | T-WG-13 | `rehydro` 溢出升级 | 边界附近堵大河 | 半径自动 24→48→96→128→全图；结果与全图重算逐格一致（同种子） | 03 §2.5 | P1 | 自动 |
| R-WG §6.1 | T-WG-14 | 粗格气候 vs 全分辨率 | 1024² seed 3271 | `temp` 差 ≤2 °C、`moist` 差 ≤8 占 99% 格；`NPP` 非负且季节变化 | 04 `ClimateGrid` | P1 | 自动 |
| R-WG §6.1 | T-WG-15 | 温度直减率 | 同一 (x,y) 抬升 100 m | `base_temp` 降 35 °C（±1）；`lapse_c_per_m=0.35` 唯一来源 `worldgen.ron`（D-08r） | 04/R0 C-01/D-03 | P1 | 自动 |
| R-WG §6.1 | T-WG-16 | 确定性（裁决白名单） | 构造火蔓延/承载量/需求用例 | 所有裁决路径无 `f32`（代码审查+断言，`C-04/GATE-14`）；`world_hash` 不含派生缓存；每 tick `StateHash` 一致 + 检查点 `world_hash` 一致 | C-02/A-03；02/12 | P0 | 自动+人工 |
| R-WG §6.1 | T-WG-17 | `DeathCause`/账本 | 与 06 统一枚举（15 变体） | 人类/动物死亡都走唯一 `kill`；`Ledger` **13 列**闭合且与 06 八类/15 变体 `DeathCause` 映射完整，`closing == census` | C-15；04/06 | P0 | 自动 |
| R-WG §6.1 | T-WG-18 | 元素层确定性 | 同种子、打乱块遍历顺序/线程 | `world_hash` 相同；`ElemChunk` 逐字节相同（`ElemMoved` 瞬态不入哈希） | A-02/D-02；19 | P0 | 自动 |
| R-WG §6.1 | T-WG-19 | 元素反应守恒 | 水+熔岩、酸+石、火+木 | 元素计数/质量账本守恒；`Steam`/`Stone` 数量符合反应表（19 章 `T-ELEM-04/05`） | A-02；19 | P0 | 自动 |
| R-WG §6.1 | T-WG-20 | 火不穿角 | 两块山岩夹住的对角 | 斜角传播被 `corner_passable` 阻止 | 04 §4.3 | P1 | 自动 |
| R-WG §6.1 | T-WG-21 | 空气场零源稳态 | 无元素/无扰动 | 活跃块 0 时 `AirField` 保持背景风；压力/速度残差 <1 | 19 | P1 | 自动 |
| R-WG §6.1 | T-WG-22 | 热传导收敛 | 100 °C 与 0 °C 两格相邻 | 差值单调减小并趋于 0；无越界（i16 不溢出；19 `T-ELEM-08/25`） | 19 | P1 | 自动 |
| R-WG §6.1 | T-WG-23 | 相变不重复处理 | 水→冰→水单 tick | 变类型后本 tick 不再 update/move；下一 tick 正常（19 `T-ELEM-09`） | 19 | P1 | 自动 |
| R-WG §6.1 | T-WG-24 | 桥接唯一入口 | 元素酸溶解树 | 只经 `WorldMap::edit`；`revision` 增、`dirty` 置位、`EditLog` 有记录（19 `T-ELEM-11/20`） | A-02；19/03 | P0 | 自动 |
| R-WG §6.1 | T-WG-25 | 存档往返 | 含元素/暖层/气候网格 | 读档后 `world_hash` 相同；`AirField` 由元素重建一致（容差 0）；元素层从段 18C 独立恢复（19 `T-ELEM-15`） | D-02；12/19 | P0 | 自动 |
| R-WG §6.1 | T-WG-26 | 分频注册表 | 读取 13 §5 表 / `freq.ron` | 周期与 R0 `C-02/SYS-*` 一致；时间轮 4096 桶；改周期入 `data_hash` | C-11；13 | P1 | 自动 |

**基准项（R-WG §6.2，`wb_headless bench-*`，9 项）**：`bench-gen`（512/1024/2048×1/8 线程×5 次；1024² ≤300/100 ms）；`bench-gen-steps`（每步偏差 ≤50% 记录）；`bench-step`（1024² 2000 具名+2 万统计，10×/25×，整步 P95 ≤4.00 ms（常规 2.32）；2a 常规 ≤0.30/峰值 ≤0.60 ms）；`bench-elem`（2b：活跃元素 64k+粗格 16k，R0 常规 0.25/峰值 0.50 ms、`elem_backlog` 可见；**原型 weather-elem 实测 dense 64k 4.956 ms → 不达标，GAP-P15 待裁**）；`bench-elem-2048`（128k+32k，峰值 1.50 ms）；`bench-rehydro`（同步 ≤2 ms 半径 24；分帧 ≤20 tick）；`bench-sweep`（全图 ≤8 ms；单行 ≤0.05 ms）；`bench-climate-grid`（256² 重建+NPP ≤2 ms）；`bench-elem-mem`（1024² 10% 块分配 ≤0.5 MiB）。正式内核 `[未运行]`；指标为 R0 设计冻结/待实测 GAP-P15/P18；原型对照见 §2.1 与 §0.4。

### 3.3 天气 / 灾害 / 神力 / 神话 / 性能确定性（来源：R-WX，60+ 条；owner 21，26 登记为 `WX-xx` 族）

> 说明：本表 v1.0 为 58 条种子粒度；21 章 R1 已扩为 `T-WX-01…08`、`T-HZ-01…20` + `T-HZ-A1…A3`/`T-HZ-D1/D2`/`T-HZ-L1/L2`/`T-HZ-P1…P4`、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`，完整步骤见 21 章 fusion-notes §6；26 章登记时补 `T-PW-11…14`、`T-MY-14`、`T-PF-08`、`T-CV-01…06` 与 `T-HZ-A/D/L/P` 变体。**存量编号不重排**，下述 58 条保留为聚合/别名，修订项已按 21 章 R1 口径就地同步。

| 来源研究 | 编号 | 名称（组） | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-WX §2.9 | T-WX-01 | 季节分布（触发） | 种子 3271，1024²，各季跑 1 年 | 每季主天气符合 `season_odds`（冬雪>春雪；夏热浪/雷暴>冬）；同种子两次 `world_hash` 相同 | 21；12 | P0 | 自动 |
| R-WX §2.9 | T-WX-02 | 手动晴阻断（阻止） | 雷暴 storm=200 时 `weather.manual=true, kind=Clear` | 无自然雷击、无天气体生成；`WeatherChanged` 不出现 | 21 | P1 | 自动 |
| R-WX §2.9 | T-WX-03 | 雨扑灭（迟到） | 雨 precip=190 覆盖燃烧格 | 扑灭概率 ≈`0.5×precip/255`（±20%）；`moist` 立即 +40 再按 40t 增加 | 21/04 | P1 | 自动 |
| R-WX §2.9 | T-WX-04 | 热浪 vs 晴（触发） | 同草地 1 年对照 | 热浪下 `moist` 低 ≥30、火蔓延概率高 ≥1.5×、`veg` 净减少 | 21/04 | P1 | 自动 |
| R-WX §2.9 | T-WX-05 | 雪阻断引燃（阻止） | 雪位=2 的针叶林点火 | 引燃被阻断；雪融到 0 后恢复可点燃（`flags.SNOW` + `SnowPack`） | 21/04 | P1 | 自动 |
| R-WX §2.9 | T-WX-06 | 活跃/半活跃一致（一致性） | 半块活跃半休眠 400 tick vs 全精算 | `moist` 差 ≤1、`snow` 相等；**`INTEGRATE` 默认关（D-02r）**：启用须与全程精算同 tick `world_hash` 相等（DA-11），否则走 `DeferredSettlement`；误差界只作观测、不得替代哈希相等 | D-02r/D9；13；R0-DEC-15 | P0 | 自动 |
| R-WX §2.9 | T-WX-07 | 去镜头依赖 | 同种子同命令，相机置地图两端 | 雷击落点、天气体坐标、`world_hash` 完全相同 | C-03/D9；21 | P0 | 自动 |
| R-WX §2.9 | T-WX-08 | 天气预算 | 1024²、24 天气体、2000 人、100× | 天气子项 ≤0.13 ms（错相后 P95/摊销口径；原型错相 P95 0.135 ms、平均 0.013 ms 接近未严格达标）；2a 常规 ≤0.30/峰值 ≤0.60 ms；`weather_cover_blocked==0` | 13/R0 C-04/ENV-01；21（M-21-13） | P0 | 自动 |
| R-WX §3.14 | T-HZ-01 | 野火蔓延方向（触发） | 1024² 3271；草原 drought=1、风 12 m/s，点火 | 顺/侧/逆风到达时间比 ≈1:2.5:6；上坡更快；`Burns` 按 Cell 升序 | 21/04 | P0 | 自动 |
| R-WX §3.14 | T-HZ-02 | 雨/雪阻止（阻止） | 同 T-HZ-01 先下雨或雪位=2 | 不产生新 `Burns`；已有在 40 tick 内熄灭；`FireOut{reason:Rain}` | 21/04 | P0 | 自动 |
| R-WX §3.14 | T-HZ-03 | 雨后到（迟到） | 火场熄灭后才落雨 | 只产生 `moist+40`；无 `FireOut` 重复、无账本重复死亡 | 15·L25；21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-04 | 火山触发（触发） | 旱地施放火山强度 0.6 | 60 tick 后喷发；舌 2–6；遇水停；400 tick 冷却后 `lava` 空；`ground_mod=1` 2 季后更早返绿 | 21 | P0 | 自动 |
| R-WX §3.14 | T-HZ-05 | 火山选址（阻止） | 选水格/与现有火山过近 | 立即 `Refused(NotOnLand/TooCloseToExisting)`，无副作用 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-06 | 火山中断（迟到） | 喷发中途 `cancel_hazard` 或读档 | `Cooling` 正常完成；`Fact::HazardEnded` 恰一次 | 21/12 | P1 | 自动 |
| R-WX §3.14 | T-HZ-07 | 地震链（触发） | M=8 半径 70，附近有山与海 | `edit` 批只 1 个 revision；陡坡生成滑坡/雪崩链；近海生成海啸链；`Cue::Hazard` 下一 tick 被 05 感知 | 21/05/03 | P0 | 自动 |
| R-WX §3.14 | T-HZ-08 | 地震平地（阻止） | 平地、无海、无陡坡 | 只抖动与倒树/建筑伤，无链式灾害；`rehydro` 不触发或 ≤1 次且 ≤2 ms | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-09 | 海啸（触发） | 震中距岸 60 格 | 60 tick 波前到岸；岸格 `flood_depth(cell)=H`（**不写 `flags.FLOOD`**，`C-01/FLAG-07` 为预留位）；`elev>H` 不受淹；退水后 `flood` 清零、`sum(water)` 基准不变 | 21/03 | P0 | 自动 |
| R-WX §3.14 | T-HZ-10 | 海啸湖内（阻止） | 封闭湖/无岸线到海 | 只在湖内传播，不产生岸上洪水；上溯 0 格 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-11 | 龙卷风（触发） | 半径 20、寿命 20 s、风 12 m/s | 路径预生成且偏向下风；核心 0.55R 拔树概率匹配（±20%）；离岛停止；回放路径逐点相同 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-12 | 龙卷风海面（阻止） | 选海面（岛外） | `Refused(NotOnLand/OutOfBounds)`；无 `Hazard` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-13 | 陨石陆/海差异 | 草地 vs 深海（>50% 水） | 陆地弹坑 0.3R、倒树 1.45R、碎屑与燃烧碎屑；水上无燃烧碎屑、无 `Fire` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-14 | 瘟疫经商路（触发/阻止） | A 有瘟疫，A–B 商路，C 孤立 | A 每季 pop 下降；B 若干季后感染（经交付回执）；C 不感染；封锁后 B 不再被传 | 21/08/09 | P0 | 自动 |
| R-WX §3.14 | T-HZ-15 | 治愈迟到（迟到） | 瘟疫到达前治愈 A | `cured=true` 当步；A 不再传 B；`Fact::PlagueEndedAt` 一次 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-16 | 蝗灾（触发） | 干旱草原 | 每 4 tick `veg−40`；4 季后 `biome` 退化；入沙漠 `Waning` | 21/04 | P1 | 自动 |
| R-WX §3.14 | T-HZ-17 | 雪崩（触发） | 陡坡 slope≥0.6、`SnowPack≥2`、暴风雪结束 | 触发雪崩；`∑elev` 守恒；掩埋扣血；沉积 `SnowPack=3` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-18 | 融雪阻止（迟到） | 雪崩前热浪/神力融雪 | 不触发；无 `Hazard` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-19 | 灾害不变量 | 任意灾害序列 2000 tick | `moist∈[0,255]`、`water` 基准不变（陨石落水 `SetWater` 除外）、`flood/lava/ground_mods/snow_pack` 无越界、`Hazards.list.len()≤32`、账本等式成立 | 21/04 | P0 | 自动 |
| R-WX §3.14 | T-HZ-20 | 灾害回放 | 同种子+同神力脚本（落雷/陨石/龙卷风/火山/瘟疫）threads 1 vs 8 | `world_hash` 相同；`HazardId`/`WeatherId` 序列相同 | 12/21 | P0 | 自动 |
| R-WX §4.8 | T-PW-01 | 神力触发回执 | `PowerOp::Volcano` 旱地 strength=600 | `Applied{affected>0, hazard:Some, stale:false}`；`History` 根 +1；`Fact::PowerUsed` 恰一条 | 21/12 | P0 | 自动 |
| R-WX §4.8 | T-PW-02 | 神力阻止 | 同命令落水格 | `Refused(NotOnLand)`；无 `Hazard`/History 根；`Fact::PowerRefused{reason}` 恰一条 | 21 | P1 | 自动 |
| R-WX §4.8 | T-PW-03 | 预览一致 | 同世界同 tick 先 `preview()` 再 `apply()` | `preview.affected==receipt.affected`；`preview.bbox==EditLog bbox` | 21 | P0 | 自动 |
| R-WX §4.8 | T-PW-04 | 冷却 | 连续两次 volcano 同 tick | 第二次 `Refused(OnCooldown{until})`；到 `until` 后成功 | 21 | P1 | 自动 |
| R-WX §4.8 | T-PW-05 | 灾害上限 | 连续生成 33 个 `Hazard` | 第 33 个 `Refused(TooManyHazards)`；`len()==32` | 21（MAX_HAZARDS=32） | P1 | 自动 |
| R-WX §4.8 | T-PW-06 | 撤销（修订，21 章 §4.7） | 施放 `meteor` 待其落地后 `Undo(1)` | 命令的 `TerrainEdit` 页与仍活跃的 `Hazard`/`ScheduledOp` 被回滚、`tick` 不回退、已计入 `Ledger` 的死亡不回滚、无新残留；对照“未施放分支”走重放（T-PW-08） | 21/12 | P0 | 自动 |
| R-WX §4.8 | T-PW-07 | 撤销边界（修订） | 自然雷击后 `Undo(1)` 到较早玩家根 | 只回滚玩家编辑，自然事实按 12 `on_undo` 清理，不产生第二套撤销 | 21/12 | P1 | 自动 |
| R-WX §4.8 | T-PW-08 | 神力回放 | 含 10 种神力脚本；threads 1/8、batch 1/2/5 | `world_hash` 相同；首分歧格式 `diverge tick=… phase=… entity=Hazard(id)` | 12/21 | P0 | 自动 |
| R-WX §4.8 | T-PW-09 | 输入校验 | radius=0、strength=0、越界 center、未知 `PowerId`、params 超范围 | radius=0 用默认；越界 `OutOfBounds`；未知 `PowerId` 加载期拒绝；超范围 `InvalidParams`（默认不 clamp） | 21 | P1 | 自动 |
| R-WX §4.8 | T-PW-10 | 参数面板 | 从 `wb_data` 读 `PowerDef` 生成 UI 控件 | 每个 `Range` 有 default/min/max/unit；每个 power 有图标、三组测试 | 21/11 | P1 | 自动+人工 |
| R-WX §5.8 | T-MY-01 | 信仰触发 | 信仰 A 聚落被自然雷击 | `Favor[A]` 上升；`Fact::MiracleWitnessed` 记 1 条 | 21/08 | P1 | 自动 |
| R-WX §5.8 | T-MY-02 | 无 shrine 阻止 | 同样神力作用于无人/无 shrine 聚落 | 无 Favor 变化；不产生 `Miracle`；神力本身仍成功 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-03 | 自动奇迹 | `Favor[A]≥60` 且季切 | 下季在最近圣地发出一次免费 `PowerOp`（origin=Faith{A}），Favor 减半；同季不重复（`last_auto`） | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-04 | 天谴 | 连续 6 季无 shrine 无仪式 | Favor 降到 40 以下后按 `neglect_curse` 发惩罚 `PowerOp`；下限 −100 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-05 | 改信传播 | 两聚落接触 10 年同工单 | `faith_share` 随 `contact_permille` 变化且仅来自接触事件；`stream` 键取 `min(pid)` | 21/08 | P2 | 自动 |
| R-WX §5.8 | T-MY-06 | 符号对称 | `blessings.ron` 的 `cures` 反向存在；`faith.parent` 无环 | `validate()` 通过；破坏一条时启动 `panic!`（测试） | 21 | P0 | 自动 |
| R-WX §5.8 | T-MY-07 | 神话召唤 | `summon_myth(dragon)` 于悬崖；两次连点 | 第一次 Applied，龙 `hunger_start=1843`（Q12）；第二次 200 tick 内 `Refused(OnCooldown)`；第 2 条龙被 per-kind 上限拒绝 | 21/05 | P1 | 自动 |
| R-WX §5.8 | T-MY-08 | 遗迹/神器 | 地震 M=8 震塌遗迹 | 按 `damage_odds` 掷出 `Rubble`；relic 落地；被拾取后 `Location::Person`；`Fact::RelicFound` 一次 | 21 | P2 | 自动 |
| R-WX §5.8 | T-MY-09 | 祝福传播 | 祝福 `Contact{permille=200,hops=2}` 给 A（4 人+邻居 3 人） | 不超过 2 跳；每跳每季一次判定；同次接触仅消耗一个随机数；`expires` 后全部移除无残留 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-10 | 诅咒不可逆 | 祝福 `cures` 命中诅咒 | 诅咒 Modifier 移除；`Fact::ModifierEnded` 一次；`effective_stat` 恢复 `base` | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-11 | 末日 | `doom_start("ragnarok")` 跑完 4 阶段 3000 tick | 每阶段产生对应 `Hazard`/`Weather`；`Fact::DoomEnded` 恰一次；`world_hash` 与重放一致 | 21/12 | P1 | 自动 |
| R-WX §5.8 | T-MY-12 | 末日撤销 | 末日进行中 `Undo` 到启动前 | `Refused(NotAllowedInState)`；`DoomRun` 仍在；世界未回滚 | 21/12 | P2 | 自动 |
| R-WX §5.8 | T-MY-13 | 信仰回放 | 含 Favor 自动奇迹的 4000 tick；threads 1 vs 8 | `world_hash` 相同 | 12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-01 | 性能预算 | 1024²、2000 具名+20000 统计、24 天气体、8 灾害、100×、20000 tick | 2a 常规 ≤0.30/峰值 ≤0.60 ms；整步 P95 ≤4.00 ms（`C-04/GATE-09`）；`weather_cover_blocked==0`、`hazard_budget_exceeded==0` | 13/R0 C-04/STG-2A；21 | P0 | 自动 |
| R-WX §7.5 | T-PF-02 | 线程回放 | 同上 threads 1 vs 8 | `world_hash` 相同；`WeatherCell`/`Hazard` 顺序相同；每 tick `StateHash` 相同 | 12；21 | P0 | 自动 |
| R-WX §7.5 | T-PF-03 | 分批回放 | `--batch 1,2,5` 同命令脚本 | 三者 `world_hash` 相同 | 12 D2 | P0 | 自动 |
| R-WX §7.5 | T-PF-04 | 相机无关 | 相机移动/缩放/暂停 100 次 | `world_hash` 不变 | D9；12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-05 | 渲染缓存无关 | 改渲染缓存、清 `fx` 队列 | `world_hash` 不变 | D9；12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-06 | 读档续跑 | 读档→再跑 1000 tick vs 连续跑 | `world_hash` 相同；从段 16C/16D 独立恢复（`T-PF-08`）；`Hazards`/`flood` 重建一致 | D-02；12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-07 | 上限拒绝 | 超过上限（33 灾害/25 天气体） | `Refused` 原因正确、无静默截断、`Fact::PowerRefused` 有记录 | 21 | P1 | 自动 |

**原型对照（21 章相关，均 `[原型实测·开发机]` `[原型未迁移]`，未登记 EV-P，不作阈值）**：weather-elem-bench（46 测试全过；i7-12700H/20T·Win11，3 次中位）——天气 24 天气体错相后 P50 0.0003 ms / P95 0.1352 ms / 平均 0.013 ms、`cover_blocked=0`、`refused=2`（若集中一 tick 尖峰 ≈1.3 ms）；灾害 5 类各 1 个 P50 0.060/P95 0.120 ms（cells/tick 2,474，`budget_exceeded=0`）、20 个 P50 0.191/P95 0.296 ms（3,077 格/tick，8 次/tick 被截断，`flood` 12.3k 格、`lava` 838 格）；确定性 600 tick 双实例逐 tick 哈希 0 不一致、三次独立进程最终哈希同为 `0xd90cc1b67cbb9f67`。ai-bench——4096 桶时间轮空轮 2.5 ns/tick、入轮 33.1 ns/op、稳态 10k pending 4.25 µs/tick；双实例 10,000 tick 逐 tick 状态哈希 10000/10000 逐字节一致（末态 `f11f33f158841583`）、阶段序 `[1..8]`、0 浮点/0 HashMap/0 unsafe。**整合建议**：按 21 章 O-21-01 由 13/R0 复核 `ENV-01/02` 与 `HAZARD_BUDGET_CELLS_PER_TICK`（降 4096→~1200–1500 或子预算调 0.20–0.30 ms）；天气 `EFFECT_EVERY` 可选 20。

### 3.4 个体 / 劳动 / 文明经济政权（来源：R-HL §5.1，H-01…H-39；owner 05/06/07/08）

| 来源研究 | 编号 | 名称 | 前置 | 预期（正例；反例/边界） | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-HL §5.1 | H-01 | 需求尺度 | hunger Q12 0→4096；`urgency` 查表 | 单调非降；越界 clamp；无浮点进裁决；同输入同输出 | 06；C-02 | P0 | 自动 |
| R-HL §5.1 | H-02 | 迟滞 | hunger 在 25–55 摆动 1000 tick | 只切 Eat 一次；恰好等于阈值不抖动 | 06 | P0 | 自动 |
| R-HL §5.1 | H-03 | 人生事件概率 | 考虑项 >0 累加、=0 否决、<0 忽略；p≥0.5 命中 | 与手算一致；全否决 p=0；无候选；加权抽签可复现 | 06 LifeEvent；C-01 | P0 | 自动 |
| R-HL §5.1 | H-04 | 冷却/互斥 | `marry` 冷却 1600 tick；`mutex` 互斥 | 冷却内不再触发；恰好到期可触发；每角色每季 ≤1 事件 | 06 | P0 | 自动 |
| R-HL §5.1 | H-05 | 事件顺序 | `execute→record→notify` | 监听器读到变更后状态；execute 失败不落史 | 06 | P0 | 自动 |
| R-HL §5.1 | H-06 | 婚配约束 | 7 条约束顺序；`kin_depth` 预计算 vs BFS | 一致；表亲/年龄差 20/已有伴侣被拒；返回枚举与顺序一致 | 06 | P1 | 自动 |
| R-HL §5.1 | H-07 | 继承 | 三子女按 `Primogeniture/Equal` 分配 | 总量守恒；无子女/配偶死亡/债务>资产边界；无人继承归公 | 06/07 | P0 | 自动 |
| R-HL §5.1 | H-08 | 成长 | 12 岁接学徒单、16 岁成人 | 技能随在岗/师徒增长；童年不接重工单；`can_claim` 与 `LifeStage` 一致 | 06/07 | P1 | 自动 |
| R-HL §5.1 | H-09 | 死亡级联 | 五段顺序；关系反向边清理；岗位释放；继承；家系断代 | 复用槽位后旧句柄失效；沿用 T08/T09/T10 | 06/02 C-15 | P0 | 自动 |
| R-HL §5.1 | H-10 | 情绪 | 想法分组均值×堆叠幂；`seek` 每 150 tick 靠近；崩溃阈值+MTB | 与手算一致；无想法/过期边界；崩溃不立即触发 | 06 | P1 | 自动 |
| R-HL §5.1 | H-11 | 记忆/流言 | Report 过期；Sentiment 衰减与上限淘汰 | 超 128 条保留绝对值最大；内存有界 | 06 | P2 | 自动 |
| R-HL §5.1 | H-12 | LOD 切换 | L0→L1→L2→L3 往返；升档 `catch_up` 补结；`--threads 1,8` | 人口/物品/事件守恒；聚合展开为真实 PersonId；一直观察 vs 从未观察摘要一致（误差界内）；**每 tick `StateHash` 一致，每 400 tick 检查点 `world_hash` 一致**（M-08-2 cadence）；`INTEGRATE` 未过 DA-11 默认关 | C-03/C-19；13；M-08-2 | P0 | 自动 |
| R-HL §5.1 | H-13 | 火种开局 | 3 处 × 3–6 户；推定年龄负 born；初始食物 2 年 | 选址重叠/无食物边界；人口守恒；每户可查 | 08；01 | P0 | 自动 |
| R-HL §5.1 | H-14 | Job 生命周期 | 11 态合法迁移；`Done/Cancelled` 终态 | 非法迁移 panic；状态表覆盖 | 07 | P0 | 自动 |
| R-HL §5.1 | H-15 | 前置链 | 父 BuildJob 等全部 Haul 子作业 | 子失败级联；超 attempts 不卡死；`ChildFailed` 记录 | 07 | P0 | 自动 |
| R-HL §5.1 | H-16 | 预留互斥 | 两人抢同一施工位/同一把斧 | 恰一人成功；超时自动回收；无死锁；释放对称 | 07；C-01 | P0 | 自动 |
| R-HL §5.1 | H-17 | 20×20 匹配 | 20 job × 20 worker 匈牙利 vs 暴力最优（随机 100 组） | 不可行/工具不符 −2000；结果确定、同分按 ID | 07；C-01 | P0 | 自动 |
| R-HL §5.1 | H-18 | 抢占冷却 | 硬抢占保留 work_done/carrying | 60 tick 内不重复抢占同一单；火/兽/溺水；与 06 硬触发表一致 | 06/07 | P1 | 自动 |
| R-HL §5.1 | H-19 | 蓝图多格 | 2×2 房屋占格预留；旋转；依赖未完成不推进 | 重叠/不可建地形边界；材料送达才推进 | 07 | P0 | 自动 |
| R-HL §5.1 | H-20 | 配方/效率 | `Consume` 两级效率取最小；副产物概率可复现 | 缺料停工、腐败；守恒含 spoiled 栏 | 07 | P0 | 自动 |
| R-HL §5.1 | H-21 | 运输两档 | A 档任务搬运；B 档旗网合并即时/拆路 200 ms 后分裂 | 拆路不误分裂；两档总量守恒一致 | 07 | P1 | 自动 |
| R-HL §5.1 | H-22 | 补货/在途 | floor/ceiling 双阈值；四条在途过滤 | 承运者死亡/取消/排队边界；沿用 08 三条 inbound 测试 | 07/08 | P0 | 自动 |
| R-HL §5.1 | H-23 | ops 窗口 | 窗口内重复 op 返回同回执；窗口外非法 | 读档后窗口恢复（段 11 `jobs_ops`，W=4096/硬顶 65536）；回放一致 | C-23；07/12；R0 `C-03/SAVE-11` | P0 | 自动 |
| R-HL §5.1 | H-24 | 调度预算 | 单 tick 匹配组数超预算时延后而非丢单 | 全空闲/全忙边界；工单不丢失 | 07 | P1 | 自动 |
| R-HL §5.1 | H-25 | 价格反馈 | 供<求价升；供>求价降；EMA 平滑 | 零供给/零需求；价格有界、无 NaN；**Q12 定点**（D-05；R0 `Price(i64)` 为 T3 账务口径，R2 统一表述） | D-05；08 | P0 | 自动 |
| R-HL §5.1 | H-26 | 市场守恒 | 市场库存+在途+消费=期初+产出 | 与 07 守恒对账；跨市场贸易；无凭空 | 08/07 | P0 | 自动 |
| R-HL §5.1 | H-27 | 税收/国库 | 人头/土地/贸易/关税按率征收 | 欠税/欠薪；国库为负边界；账本逐笔可追溯 | 08 | P0 | 自动 |
| R-HL §5.1 | H-28 | 附庸朝贡 | 附庸每年 `transfer` 贡品 | 独立后停止；宗主灭亡边界；贡品守恒；条约清理 | 08 | P1 | 自动 |
| R-HL §5.1 | H-29 | 王朝/继承 | 继承法五选一；幼主摄政；无继承人危机 | 三候选同分；继承稳定（正倒序同结果） | 08 | P1 | 自动 |
| R-HL §5.1 | H-30 | 稳定度 | 目标+惯性 0.8/0.2+软饱和 | 极端值不振荡；低稳定触发密谋；与税收/忠诚管道一致 | 08 | P1 | 自动 |
| R-HL §5.1 | H-31 | 战争分数 | 开战记录基线；胜/占城加分；和谈门槛 | 双方低分白和；`WAR_SETTLED` 防二次赔款；分数可分解显示 | 08 | P1 | 自动 |
| R-HL §5.1 | H-32 | 围城/占领 | 守军清空或断粮 → 占领；prominence 渐变 | 援军解围；只触发一次 | 08 | P1 | 自动 |
| R-HL §5.1 | H-33 | 文化扩散 | 四路径+征服/传教；合并带人口权重 | 不守恒合并应禁止；总文化权重守恒 | 08 | P2 | 自动 |
| R-HL §5.1 | H-34 | 宗教 | Folk→Organized→Cult→Heresy；圣地脱离则迁移/消亡 | 异端冲突；信仰人口一致；结算 owner=21 `FAITH`（R0-DEC-06） | 08/21 | P1 | 自动 |
| R-HL §5.1 | H-35 | 命名 | 同 `base/pattern/tokens/salt` 四元组永远同名 | 改名不扰动模拟；重名 salt 重掷；随机流隔离 | 08；D-07 | P2 | 自动 |
| R-HL §5.1 | H-36 | 疆域 | 181 桶 Dijkstra；稀疏 prominence 归一化；`Chunk.owner` 改写阈值 ≥500‰ | 边疆/被占领边界；`TerritoryStats` 记录重算统计 | 08；D-01 | P1 | 自动 |
| R-HL §5.1 | H-37 | 编年史 | 分层写入；十年裁剪只删 Minor；亡国归档 | 软上限 600；永久条目永不丢；因果链可展开（22 `T-HS-06…10`） | 08/22 | P0 | 自动+人工 |
| R-HL §5.1 | H-38 | 宏观 LOD | M1 错相、M2 自适应跨度到期结算；`--threads 1,8` | 激活 `catch_up`；与全程精算误差在界内；**每 tick `StateHash` 一致 + 每 400 tick `world_hash` 一致**（M-08-2）；`INTEGRATE` 默认关 | 08/13；D-02/M-08-2 | P1 | 自动 |
| R-HL §5.1 | H-39 | 聚落派生 | 人口=成员去重；面板=派生 | 第二居所假设；沿用 `panel_matches_derived`；I1–I10 全过 | 08；L-03 | P0 | 自动 |

### 3.5 新增横切用例（DA / CN / AR / FT / S / OE / EV-DEMO）与本次同步新增

> 现状列（26 章必填）：除注明外全部 `[未运行]`；原型证据只作 `[原型实测·开发机]`/`[原型通过]` 参照，不替代正式内核。**本次同步新增 3 条 `DA-16…DA-18`**（M-08-2 哈希口径、INV-09 懒层规范化）——26 章须登记并同步 14 章。

| 来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-SA §6.3/专题 12 | DA-01 | 双实例逐 tick | 同进程两 `World` 同种子 | **每 tick `StateHash` 相同**；每 400 tick（或声明的检查点）`world_hash` 相同；首个不同 tick/阶段/实体输出（12 §10.3 `Diverge`） | D-02/M-08-2；12 | P0 | 自动 |
| R-SA §6.3 | DA-02 | 阶段 checksum | 8 阶段（+`Publish` 子步）每阶段后校验 | 阶段 checksum（`StateHash`）可复现；首分歧定位到阶段 | D-02；12；R0 `C-02/STAGE-01…08` | P0 | 自动 |
| R-SA §6.3 | DA-03 | 跨进程两次 | 同命令跑两次 | `world_hash`/`save_hash` 相同 | 12 | P0 | 自动 |
| 草案 14 §5 | DA-04 | threads 1 vs 8 | 2000 tick | 每 tick `StateHash` 相同；检查点 `world_hash` 相同 | 02 §5；12；`T-PERF-08` | P0 | 自动 |
| 草案 14 §5 | DA-05 | batch 1/2/5 | 2000 tick | 三者 `world_hash` 相同 | 12 D2 | P0 | 自动 |
| R-HL §5.2 | DA-06 | 存读续跑 | S1/S2/S3/S4 各存档，读档再跑 400 tick | 与不读档连续跑 `world_hash` 逐字节一致；ops 窗口/预留/Chronicle/prominence/市场入档或可重建；段 0–22/TOC/`file_hash` 校验通过 | D-02；12；`C-03/SAVE-*` | P0 | 自动 |
| R-SA §6.3 | DA-07 | LOD 切换顺序 | 先激活 A 再 B vs 先 B 再 A；提升/降级次数不同 | 终态 `world_hash` 相同；人口/物品误差 0、事件率 ≤1‰ | GAP-13；13；`T-PERF-14/17/18` | P0 | 自动 |
| R-SA §6.3 | DA-08 | 观察者一致性 | 一直观察 vs 从未观察 | 摘要一致（误差界内）；观察不消耗模拟随机；相机移动不改 hash | GAP-13；13；`T-PERF-15/16` | P0 | 自动 |
| R-SA §6.3 | DA-09 | `data_hash` 失配 | 内容表改一字段后读旧档 | 拒绝或走迁移（`content_mismatch_rejected`）；同 `data_hash` 才比较 | 12；`C-04/GATE-15` | P0 | 自动 |
| 专题 12 S6 | DA-10 | 跨平台 L2 | Windows/Linux 同种子 2000 tick | 逻辑一致并记录差异（`DetL2`）；达标后 `StateHash`/`world_hash` 相同 | D-02；12 | P1 | 自动（nightly） |
| 专题 12 D12-08 | DA-11 | 积分补结等价（D9） | 全图精算 vs 默认热块+正常镜头移动，N tick | 同 tick 检查点 `world_hash` 相等（**严格等价才允许启用 `INTEGRATE`；默认 `enabled=false`，未过则 `DeferredSettlement`**）；误差界只作观测 | D-02r；13；R0-DEC-15；`C-04/GATE-04` | P0 | 自动 |
| 专题 12 M8 | DA-12 | 意图逆序/槽位交换 | D3/D4 构造 | 哈希不变；槽位复用旧句柄失效 | 12 | P1 | 自动 |
| 专题 12 M8 | DA-13 | 逐步=成批 | D5 | 相同 | 12 | P0 | 自动 |
| 专题 12 M8 | DA-14 | 篡改检出 | D7 翻转字节/截断/伪造长度 | 读档失败并指出偏移；原档不被覆盖；进程不 panic（`save-bench` 原型：篡改首条命令在 tick=400 `part=roster` 检出） | 12；`C-03/SAVE-*` | P0 | 自动 |
| 专题 12 M8 | DA-15 | 短动作保留 | D8 | 存档/读档后短动作不丢 | 12 | P1 | 自动 |
| **M-08-2 新增** | **DA-16** | **`StateHash` 每 tick 一致（H4/H12 类）** | 双实例同种子/同命令跑 10,000 tick（`--threads 1,8`；LOD 切换/观察者路径同测） | **每 tick `StateHash` 逐字节一致**（轻量增量哈希，覆盖 tick 头、热层/暖层/元素层/实体/事实的规范增量；每阶段可校验）；`HASH` 系统每 50 tick 记录的 `StateHash` 一致（`C-04/GATE-03`）；ai-bench 原型双实例 10,000 tick 逐 tick 状态哈希 10000/10000 一致（`[原型实测·开发机]` `[原型未迁移]`，未登记 EV-P） | M-08-2；`C-04/GATE-03`；12 章 `HashCadence` | P0 | 自动 |
| **M-08-2 新增** | **DA-17** | **`world_hash` cadence 400（H12/H38 类）** | 同种子双实例 + 存档/读档/读档续跑；`HashCadence` 默认 400 tick（1 世界年）或命令驱动 | **每 400 tick（检查点）`world_hash` 逐字节一致**；存档点/回放检查点/失步诊断处一致；**默认档不得每 50 tick 计算全图 `world_hash`**（实测 1024² 23.2 ms / 2048² 93.7 ms，`[原型实测·开发机]` save-bench，未登记 EV-P；12 章 `HashCadence` 可配，超预算走分帧/按块 Merkle，不改哈希覆盖）；叙事/诊断类 Fact、`narrative_log`、`shadow`、UI 不进 `world_hash` | M-08-2；`C-04/GATE-06`；`C-03/SAVE-21`；12 §10 | P0 | 自动 |
| **R0 v0.3 新增** | **DA-18** | **懒分配层哈希规范化（INV-09）** | 构造 allocated-全零 vs 未分配暖层/元素层块；`warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv` | 语义等价状态 `world_hash` 相等；保留位/`SPARE4`/`SPARE7` 恒 0（写入即断言失败）；暖层分配位图入段 10 `chunks_state` 但不直接入 `world_hash`；属性测试覆盖 | `C-01/INV-09`/`W-06`；R0-DEC-19 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-01 | L1 Schema（聚合别名） | RON 可解析；必填字段；枚举合法；`deny_unknown_fields`；类型/范围 | 错误带 `file:line:col`；一次输出全部错误而非遇首个即停；**20 章正式 ID：`CN-L1-01…04`** | 20；GAP-15 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-02 | L1 内容规则（聚合别名） | id 唯一；`extends` 无环且父存在；patch 目标存在；变体名唯一；`stages.age` 单调覆盖 [0,1]；`_lineage.ron` 无环/权重和 ≤1000/与 `evolve_from` 双向一致 | 加载期报错并列出全部；**20 章正式 ID：`CN-L1-02`/`CN-L2-02/05`** | 20；M-04 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-03 | L2 引用完整性（聚合别名） | `diet.Prey`/`prey_of`/`habitat`/`drops`/`tame.item`/`loc`/`state_table`/ability/buff/trait id | 全部可达；报告「谁引用了不存在的谁」；**20 章正式 ID：`CN-L2-01`** | 20 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-04 | L2 关系一致性（聚合别名） | `Hunt⇔diet`；`Pack`/`Symbiosis` 双向；`Domesticate` 要求 `tame`；营养级无环 ≤6 | 图算法 DFS 找环；与 `trophic` 一致；**20 章正式 ID：`CN-L2-03/04`** | 20/05 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-05 | L2 规则健康（聚合别名） | 规则 id 唯一；`on.Event` 已注册；`when`/`then` 引用存在；无恒真/恒假；weight/priority/cooldown 范围 | 每条 Handwritten 规则至少被 1 个测试引用；`dead_rule` 检测；**20 章正式 ID：`CN-L2-08`** | 20 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-06 | L2 数值 Lint（聚合别名） | 平衡区间、DPS/击杀击数/体速、`litter/gestation` 爆炸检测、本地化键缺失、变体权重和 ≤1 | error 阻断、warning 列表；**20 章正式 ID：`CN-L2-07`** | 20 | P1 | 自动 |
| R-CR §6.6 / 20 章 | CN-07 | L3 三组测试（聚合别名） | 每条 Hunt/Fear/Myth 关键关系 | 触发/阻止/迟到失败三组夹具存在并跑通；**20 章正式 ID：`CN-L3-01…13`** | 20/05 §8.3 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-08 | L3 模拟 smoke（聚合别名） | `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns` | `balance_ok`、桶溢出=0、`closing==census`（13 列 `Ledger`）、无 panic；每年输出列；**20 章正式 ID：`CN-SMOKE-01`**（动物园覆盖 `CN-SMOKE-02`、批次存活 `CN-SMOKE-03`） | 04 §11；20 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-09 | L3 规则覆盖（聚合别名） | 沙盒地图（每群系动物园+元素场）统计 `rule_hits[id]` | 每个规则 id 至少触发一次；未触发列白名单 `runtime_only`；**20 章正式 ID：`CN-SMOKE-02`** | 20；GAP-15 | P0 | 自动 |
| R-CR §6.6 / 20 章 | CN-10 | L3 内容回归（聚合别名） | 新增/改名/删除生物后读旧档；`migration.ron` | 旧档可读；新增物种不改变旧种子生态平衡（快照对比）；**20 章正式 ID：`CN-REL-01…03`** | 20/12 | P1 | 自动 |
| R-SA §6.1 / 20 章 | CN-11 | 未读字段审计（聚合别名） | 全量内容 | 无未读字段（CDDA `report_unvisited` 思路）；`data_hash` 覆盖字段值；**20 章正式 ID：`CN-L2-09`** | 20；rim-rs 反例 | P0 | 自动 |
| R-SA §6.1 / 20 章 | CN-12 | `data_hash` 稳定（聚合别名） | 内容表未改 | 同内容两次加载 `data_hash` 相同；改一字段即变；**20 章正式 ID：`CN-DA-03`（另有 `CN-DA-01/02/04`、`CN-PERF-01…04`）** | 12/20 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-01 | `palette_lint` | 世界/UI 两作用域 | 唯一色 64（P60=`#ff3b30`，M-03）；无 P01–P64 外不透明世界像素；对应 `ART-T01`/`ART-T17` | ART-01/17；10/11/25 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-02 | `atlas_pack_and_bounds` | 打包图集 | 无重叠、gutter ≥2、anchor∈rect、anchor.y≥内容最高点、帧名唯一、`anim⊆AnimState`、`trimmed=false`、`rotated=false`；对应 `ART-T02` | 10/25 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-03 | `art_events_align_hit` | `fight` 的 `hit` 事件 | 与裁决 tick 对齐（窗口 ≤1 tick）；对应 `ART-T03` | 10/25 | P1 | 自动 |
| ART-B §6.4 / 25 章 | AR-04 | `gait_phase_from_distance` | 随机速度 100 个；静止 100 tick | 帧率 ∈[6,15] 或触发降帧；静止相位不变；相邻同类相位不同；对应 `ART-T04` | 10/25 | P1 | 自动 |
| ART-B §6.4 / 25 章 | AR-05 | `anim_frame_counts_match_table` | `anim_map.ron`/`anim_sets.ron` ↔ `atlas_*.ron` ↔ 10 §3.3/25 §5.2 表 | 一致；对应 `ART-T05` | 10/25 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-06 | `icon_count_equals_registry` | 物种/生境/资源/建筑/神力/工具注册表并集 | 图标数全覆盖、无孤儿、无重复；对应 `ART-T06`（基线 128 → 16 章 A2 目标 250–320+） | 11/25 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-07 | `icon_unique_rgba_silhouette_24px` | 全部图标 | RGBA/轮廓/24 px 三哈希唯一；2 px 留白；alpha 二值；连通域 ≤3；对应 `ART-T07` | 11/25 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-08 | `transitions_cover_biome_pairs` | dual-grid 掩码表 | 任意相邻两生境过渡路径存在；帧数 = 预算式 `26×16 + 141 + 24 = 581`；对应 `ART-T08` | 10/25 | P1 | 自动 |
| ART-B §6.4 / 25 章 | AR-09 | `species_art_validate` | `species_art.ron`/`species.ron` | 未知模板/色系/部件/动画/图集/图标启动失败并报 id+字段名；双向覆盖；对应 `ART-T09` | 10/25；L-19 | P0 | 自动 |
| ART-B §6.4 / 25 章 | AR-10 | `screenshot_matrix`（= `ART-T10` = `M-25`） | 4 时段×3 缩放×6 视口（72 张结构计数）+ 构建闸 18 张基准 + 夜灯/春季/雨天 | 同机逐像素；跨机每通道 ≤2、差异像素 ≤0.5%；MAD ≤2/255；变化像素 ≤0.5%；连续 3 次逐像素一致 | 14/25/10 | P0 | 自动+人工 |
| PL-20 | AR-11 | `display_count_equals_roster` | 近景/中景/LOD 展开/压力档 | 近景 1:1；展开后相等；压力档标注「抽象」 | 铁律 2；10/13 | P0 | 自动 |
| PL-20 | AR-12 | `lod_expands_to_ids` | 聚合体 | 可展开为成员 PersonId 列表 | C-19；06/13 | P0 | 自动 |
| PL-20 | AR-13 | `dead_person_observable` | 死者 | 档案可查、可从事件跳转 | 06/22 | P0 | 自动+人工 |
| PL-20 | AR-14 | `dragon_cross_own_width_under_2s` | 龙移动 | 走过自身画宽 ≤2 s；步速与体长匹配 | 10/05 | P1 | 自动 |
| ART-B §6.1 / 25 章 | AR-15 | `foot_anchor_drift`（= `ART-T14`） | 工作/站立动画 | 脚底纵向漂移 ≤1 px；`anchor` 全帧同一像素且在 rect 内 | 10/25 | P1 | 自动 |
| ART-B §6.1 / 25 章 | AR-16 | `icons_distinct_at_24px`（= `ART-T07` 子项） | 图标 24 px 缩略 | 二值轮廓哈希两两不同 | 11/25 | P0 | 自动 |
| 草案 14 §8 | FT-01 | 断桥 | 删桥格并 bump revision | 在途者保留货物周期重试；恢复后回仓；物料账不变；无永久滞留地堆 | 07/09 | P0 | 自动 |
| 草案 14 §8 | FT-02 | 满仓 | 目的仓填到容量 | 交付被拒、货留车上/手里、原因可见；`accepted=min(...)`；账平 | 07 | P0 | 自动 |
| 草案 14 §8 | FT-03 | 撤港 | 拆码头 | 待靠岸船改泊/返航；船员有去处；ID 不变；无幽灵乘员 | 08/07 | P1 | 自动 |
| 草案 14 §8 | FT-04 | 沉没 | 船耐久置 0 | 货物记损失；幸存者撤回出发地；死亡有档案；失踪不推定死亡 | 08 | P1 | 自动 |
| 草案 14 §8 | FT-05 | 死亡换槽 | 杀一个具名后立刻出生一个 | 新个体新 ID；旧槽复用且 generation+1；旧 ID 查询 None | 02/06 | P0 | 自动 |
| 草案 14 §8 | FT-06 | 重复回包 | 同命令 seq 发送两次 | 只执行一次；哈希与发送一次相同 | 12 | P0 | 自动 |
| 草案 14 §8 | FT-07 | 中途读档 | 第 10,000 步存档副本续跑 | 期末逐字段一致；存档哈希相同 | 12 | P0 | 自动 |
| 草案 14 §8 | FT-08 | 损坏存档 | 翻转字节/截断/伪造长度 | 读档失败指出偏移；当前世界与原档不覆盖；进程不 panic；8 类损坏变体均拒载 | 12 | P0 | 自动 |
| R-SA §6.1 | FT-09 | 预留泄漏 | 注入孤儿预留/重复占用 | 不变量报告违规并定位 | 07 | P1 | 自动 |
| R-SA §6.1 | FT-10 | LOD 提升丢身份 | 注入升档丢 ID | 守恒/身份不变量失败 | 06/13 | P1 | 自动 |
| R-SA §6.1 | FT-11 | 流场过期 | 注入缓存键缺项/过期流场 | 路径不变量/绕行断言失败 | 09 | P1 | 自动 |
| R-SA §6.1 | FT-12 | 计数/随机未入档 | 注入未入档随机状态（按 R0 段 5 无 salt 计数器口径用未入档状态） | 存读续跑哈希分歧被抓 | 12；R0 `C-03/SAVE-05` | P1 | 自动 |
| R-SA §6.1 | FT-13 | 迭代中结构修改 | 注入增删实体 | `DeferredOps` 断言/不 panic | 02 | P1 | 自动 |
| R-SA §6.1 | FT-14 | 确定性破坏 | 乱序/浮点/`HashMap` 迭代 | 双实例/线程对照失败 | C-02；`C-04/GATE-14` | P0 | 自动 |
| R-SA §6.1 | FT-15 | 存档段缺失 | 删任一段（0–22） | 严格拒绝并报段名；不覆盖原档 | 12；`C-03/SAVE-*` | P0 | 自动 |
| PL-22 | FT-16 | 幽灵人口注入 | 旧代码写 `town.pop` 或一次死亡两次产粮 | 长跑守卫当场抓住并输出第一处分歧 | L-03/L-04；08 | P0 | 自动 |
| R-HL §5.2 | S-01 | 故事回归 S0 火种 | 1024² 3271；`ignite_to_realm` 第 0 年 | 户数 9–18；每户 2 年口粮；无 `Birth`；`FoundHousehold`=户数 | 08/06；V2 | P0 | 自动 |
| R-HL §5.2 | S-02 | 故事回归 S1 立足 | 1–800 tick | 首采/猎/水；首房四阶段完工；材料守恒；完工房 ≥户数×0.6；人均粮 ≥3 | 07；V2 | P0 | 自动 |
| R-HL §5.2 | S-03 | 故事回归 S2 村落 | 800–4000 tick | 首婚/生/死；≥3 JobKind；首工坊；死亡有档案；人口 +20%~+80%；技能≥1 者 ≥30%；饥荒 ≤1 | 06/07；V2 | P0 | 自动 |
| R-HL §5.2 | S-04 | 故事回归 S3 集镇 | 4000–16000 tick | 第二聚落；首条贸易路线；首批科技；首个 Faith/Motion；迁居守恒；价格随供需；2–4 聚落；科技 ≥2 | 08；V2 | P0 | 自动 |
| R-HL §5.2 | S-05 | 故事回归 S4 国家 | 16000–40000 tick | Realm 六条件；疆域非零；建交/宣战/停战之一；灭亡或合并；I1–I10；`RealmFell` 恰一；1–3 政权；战争 ≤2；人口 200–2000 | 08；V2 | P0 | 自动 |
| PL-18 | OE-01 | 官方入口 `first-minute` | 正式 `wb_app` 入口 | 镜头落河谷能看清一户劳动；缩小见无人区/异地家庭/水域生物；截图入仓 | 16 V0；`first-minute` | P0 | 自动+人工 |
| PL-18 | OE-02 | 官方入口 `first-accident` | 放龙 | 6 状态可辨；刺激→感知→决定→目标→结果→失败理由→下一步可查；山后者继续干活 | 16 V0；`first-accident` | P0 | 自动+人工 |
| PL-18 | OE-03 | 官方入口 `first-year` | 一年剧本 | 名字/亲属/死亡/共同经历可追溯；分家/迁居；食物账平；某人一生可查 | 16 V0；`first-year` | P0 | 自动+人工 |
| R-SA §6.4 / 14 §10.2 | EV-DEMO-01…06 | Demo 聚合用例（仅用例前缀） | 见 §2；`01`→V0、`02`→V1、`03`→V2、`04`→V3、`05`→V4、`06`→内容量产抽检/发布复跑 | 见 §2 各 V 门通过判据；六主题对应 R-SA §6.4（狼追鹿/人避险、采集→入仓、断桥绕行、龙掠城、三火种十年、内容量产抽检） | 26 承接；GAP-18；14 §10.2 | P0 | 自动+人工 |

**统计**：本目录 v1.0 共 **26（T-WG）+ 58（T-WX/HZ/PW/MY/PF）+ 39（H）+ 15（DA）+ 12（CN）+ 16（AR）+ 16（FT）+ 5（S）+ 3（OE）+ 6（EV-DEMO）= 196 条**登记项（189 条独立编号 + EV-DEMO 6 条 demo 聚合）；本次同步新增 **DA-16/DA-17/DA-18 共 3 条** → 199 条登记项（26 章落盘时以 26 正文与 14 §9 对齐为准，14 §9 引用「196 条」处应同步注「+3 条 M-08-2/R0 v0.3 同步新增」）。另有 19–25 新章用例族（§3.7）只索引不重复计数。需脚本化（自动）：约 170 条；需人工审看或自动+人工：OE-01…03、T-PW-10、H-37、AR-10/13、EV-DEMO-01…06 等约 20 条。**不得用本数字当「通过率」**（L-11：测试数量 ≠ 行为正确）。

### 3.6 自动化/人工分派规则

- 一切**可判定**的断言（数值、哈希、守恒、事件存在、集合相等）必须脚本化，禁止只写在清单里。
- 只能**人工**的：观感（像素是否「像」）、可解释性（观察器是否说人话）、验收五问、六视口响应式走查；人工结论必须附截图路径/记录，进 `docs/evidence/walkthrough/`。
- 每章「验收与测试」节新增用例，须在 26 章登记一行并注明方式与优先级；未登记视为未定义（14 §1.3 / R1 验收）。

### 3.7 新章验收用例族索引（19–25 章；只索引不改号，26 章统一登记）

| 章（owner） | 测试 ID 前缀/族 | 范围/条数 | 26 登记口径 | 现状（诚实） |
|---|---|---|---|---|
| 19 元素与网格物理 | `T-ELEM-01…26` | 26 条（正/反/边界：反应、相变、守恒、桥接、18C 往返、确定性、cap/欠账、热场） | 原样登记；与 `T-WG-18…25` 互引不重号 | `[未运行]`；原型 weather-elem-bench 仅覆盖 24 元素子集（`[原型实测·开发机]` `[原型未迁移]`，未登记 EV-P） |
| 20 内容数据大全 | `CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`；`MUST-20-01…12` | 约 42 条 + 12 MUST | 原样登记；旧 `CN-01…12` 为聚合别名（§3.5） | L1/L2 部分 `[原型通过]`（content-schema EV-P29…P32，`[原型未迁移]`）；L3/回归/性能 `[未运行]` |
| 21 天气灾害与神话神力 | `WX-xx` 族：`T-WX-01…08`、`T-HZ-01…20` + `A1…A3`/`D1/D2`/`L1/L2`/`P1…P4`、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08` | 60+ 条（21 §2.7/3.12/4.7/5.8/7.6；完整表 fusion-notes §6） | 原样登记为 `WX-xx` 族；§3.3 58 条为种子粒度别名 | `[未运行]`；weather-elem-bench 原型对照见 §3.3（未登记 EV-P，`[原型未迁移]`） |
| 22 宏观历史与涌现叙事 | `T-HS-01…40`（含 `T-HS-05b`，避免与 `T-HZ-*` 冲突）；`S0–S4`；`S-01…S-05` | 40 条（FN-22 §9 全表；22 §11.2 摘要） | 原样登记；`S-01…S-05` 归 `S-*` 横切族 | 全部 `[未运行]` |
| 23 多人联机与 Mod | `MP-T01…24`、`MOD-T01…32`、`HK-T01…12` | 68 条（23 §8.2–8.4；完整步骤 fusion-notes §H） | 原样登记；P2 启用时 `MP-T01/03/05/06/07/11/13/18` 进 CI（DoD） | 全部 `[未运行]`（P2 门控，R0-DEC-16 `C-03/NET-01`） |
| 24 LLM 叙述层 | `LLM-T01…24`、`INV-24-01…15` | 24 条 + 15 不变量（24 §9.1–9.2） | 原样登记；`INV-24-01/15` 与 `C-03/SAVE-21`（`narrative_log` 不进 `world_hash` 但进 `file_hash`）互引 | 全部 `[未运行]`；`effects_enabled` 默认关（M-08-5）；`NarrativeCmd` 归 24 章定义 |
| 25 美术素材规格与管线 | `ART-T01…26`、`M-01…M-28`、`M-25`（=ART-T10）、`fx_check` F1–F9、`artqa` Q1–Q16、`M25-*` | 26 + 28 + 9 + 16 项 | 原样登记；`AR-01…16` 为横切聚合/别名（§0.2、§3.5）；三道闸（自动/构建/人工）与 10 §13.2 同源 | 全部 `[未运行]`；pixelfx 原型 `check.mjs` 244 pass/0 fail/4 warn（EV-P33…P35，`[原型未迁移]`）；artqa-pipeline 未落盘 |
| 10 / 11 / 13 章（补充） | `ART-T*` 子集、`R10-*`、`T-PERF-01…32` | 按各自 §13/§12/§13 | 原样引 13/14，不改号 | `[未运行]` |




