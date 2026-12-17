# 26 Demo 与逻辑验证用例集

> 文档版本: v0.1（R1 初融） | 最近修订: 2026-12-17 R1（R1-CH26；2026-12-18 收口登记 21 章落盘用例）；2026-12-18 R2 早期修订（r2-early-review-0026：V-31/V-33/X-35/X-36/X-41/X-43/X-44/V-34/N-24）；2026-12-18 R2 A 组修复（fix-r2-a：契约/接口一致性）；2026-12-18 R2 D 组修复（fix-r2-d：ONB-T/AUD-T/ART-T27/T-14-SHOT 登记、`--play onboarding_full.ron`、EV-P71–78 行、容差分档、PF-07 10k 抽检档） | 主责: R1-CH26 | 上游: 00（铁律/常量）、01（MUST / `R-01…R-25` / §8 demo 定义）、14（测试策略/编号/门禁/`ScenarioFile`/`MetricsReport`/`TraceEvent` schema）、16（`M0–M9/C1–C6/A1–A3/V0–V4` 唯一 owner）、13（`PB-*`/`bench_*`/EV-P）、12（确定性/存档/回放/`StateHash`/`world_hash`）、21（天气/灾害/神力/信仰，已落盘）、`SHARED_CONTEXT.md` §9–§14（M-01…M-11）及 02–25 各章「验收与测试」节 | 下游: 27（术语/决策索引）、R2 审校、R3 技术验证、`wb_headless`/`wb_app`/CI 实现

## 0. 一句话结论与范围

- **一句话结论**：本章是《新世界盒》全部**可运行用例与 demo 剧本的总索引 + 模板 + 执行入口**——14 章定分层/编号/门禁/报告 schema，16 章定里程碑 `V0–V4`，各 owner 章定测试断言，26 章把它们收口成「一份可执行的剧本清单 + 用例总索引 + 覆盖矩阵 + 基准/截图/内容门/故障注入/输出格式/CI 顺序/失败诊断」，不重复任何章节的理论与参数定义。
- **范围（本章做什么）**：① `wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>` 的 V0–V4 剧本（命令、输入、期望、输出、通过判据、当前状态）；② 26 章旧 `V1–V6` → 16 章 `V0–V4` 的编号映射（M-08-1）；③ 用例编号总表与全量总索引（主文件给摘要 + `26-Demo与逻辑验证用例集.fusion-notes.md` 给全量表）；④ 覆盖矩阵：01 每条 MUST → 用例 ID、每个 GAP → 验收用例、每个新章（19–25）→ ≥3 组三组测试；⑤ 基准与性能用例（引 13 `bench_*` 与已登记 EV-P 原型实测数字并标 `[原型未迁移]`；未登记原型仅列名/路径、不引数）；⑥ 截图矩阵（4 时段 × 3 缩放 × 6 视口 = 72 张）、内容门禁（L1/L2/L3）、故障注入（FT-01…FT-16 + 混沌）、输出 JSON schema、CI 入口顺序、失败诊断与复现。
- **非目标（本章不做什么）**：不重定义测试分层（14 §1）；不重定义 `ScenarioFile`/`MetricsReport`/`TraceEvent` 字段（owner 14 §4.3/§4.4）；不重定义里程碑编号（owner 16 §1）；不重定义预算数字（唯一权威 `〔R0:C-04〕`，执行与引用 owner 13 §1.3）；不改写各章测试 ID 或断言（只登记与索引）；不把 `[未运行]` 写成通过，不以「用例条数/通过率」当行为正确证据。
- **契约遵守**：无「必改 C」（任务卡 §2.27 为「—」）；遵守 C-02（确定性口径）、C-15（`DeathCause`/`kill` 唯一入口）、C-16（预算只引 13）、C-17（LOD 阈值只引 10 §4）、C-19（抽象人口仅压力档）、C-26（存档段 0–22 与字段登记簿一致）；落实 GAP-15（内容量产质量门）、GAP-18（demo 验证与多轮迭代），并承接 GAP-10/11/13/14 的验收用例登记。裁决 M-08-1（V 系列唯一编号）、M-08-2（`StateHash` 与 `world_hash` 口径）已在 §1/§2 落地；M-10（观感与连续缩放）落点见 §5/O-26-10，M-11（多尺度方向性提案）落点见 §1.4/O-26-15（均不推翻 R0 冻结档）。
- **现状诚实**：正式内核 `wb_*` 与 `wb_headless` 已入 main（2026-12-18 深夜快照 `9a12f0e`），全部正式用例与 V0–V4 剧本仍为 `[未运行]`（14 §0/§13.3、13 §13 前言）；仅原型已跑过的条目写 `[原型通过]` 并附路径，一律标 `[原型未迁移]`（DR-06），**不得**当作验收阈值或「已通过」证据（§1.6）。原型已登记 EV-P01–P87（台账 v1.3 §7.2），但均 `[原型未迁移]`，**不得当作验收阈值或「已通过」证据**；`EV-P88+` 预留给 `wb_headless bench` 整机/空闲机复测（R-6；§1.6/§4.2）。

## 1. Demo 剧本（V0–V4）与编号映射

### 1.1 统一协议：`wb_headless scenario`

- **命令形状**（与 01 §8.1、14 §10.1 一致；`--scenario <name>` / `--run <name>` 为别名）：`wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>`（`--size` 写进形状、必填，默认档 1024）；可选 `--style <style>`、`--content C0|C1|C2`、`--threads <n>`、`--batch <n>`、`--asserts <file>`、`--dual`（双实例逐 tick 对照）。**UI 脚本化回放**：`wb_app --play <script.ron>`（ONB §11/`ONB-T17`，样例 `onboarding_full.ron` 走完 ONB-01…ONB-12）与 `--screenshot-script` 同走 §7.6/§1.6 输入路由，只读视图事件、不发 `Command`、不写世界；`--play` 结果以 `metrics.json` + 断言日志入 `docs/evidence/`。场景文件与断言以 14 §4.3 的 `ScenarioFile` 为准（样例见 fusion-notes §7），本章不另造字段。
- **输入**：种子（`rng_seed`，写进 `wb_data/seeds.ron`，测试与长跑不得临时换）+ 地图尺寸/风格 + 内容档 + 初始条件 + **固定顺序的命令序列**（`commands[]`，含 `tick/issuer/CommandKind/params`，语义以 12 §5 与 `〔R0:C-03/TYPE-15〕` 为准）+ 断言文件 `assertions.ron`（引用本章用例 ID）。
- **输出四类产物缺一不可**（owner 14 §4.4）：`trace.jsonl`（逐 tick 阶段与关键状态事件）、`events.jsonl`（`Fact` 事件与断言命中；旧稿 `events.log` 仅作同名别名）、`metrics.json`（必填字段见 14 §4.4 与 fusion-notes §6）、`screenshots/<name>_<tick>_<zoom>.png`（固定相机位置/缩放/时段/画质档/关闭动画随机相位）；另附 `asserts.txt`（逐条通过/失败与第一处分歧）与 `manifest.json`（`build/git_sha/data_hash/fixture_sha256/host`/命令原文）。
- **通过判据**：退出码 0 ⇔ 全部断言通过、四类产物齐全、`metrics.json` 必填字段齐全、截图在容差内；任一缺失视为未通过。**失败输出**：种子、首个分歧 tick/阶段/部件、`FirstDivergence` 五项、两份存档、完整命令；`replay --diff` 定位（14 §4.4、12 §10.3）。
- **诚实规则**：每条剧本的「现状」只能取 `[未运行]`、`[原型通过]`（附日志路径与主机/构建）、`[原型未迁移]`、`[实现后待跑]`、`[人工审看·未做]`；`[设计估算]` 不得写成实测（14 §1.4）。

### 1.2 V0–V4 剧本卡（编号 owner：16 §1.4；测试 ID 前缀：`EV-DEMO-xx`）

> 编号口径（M-08-1；R2 早期统一口径，见 §2.2 与 O-26-01）：里程碑 V 系列**以 16 章 `V0–V4` 为唯一编号**；`EV-DEMO-xx` **仅作用例前缀**，与 V 系列分离。**统一映射（以本章为权威）**：`EV-DEMO-01` = V0、`EV-DEMO-02` = V1、`EV-DEMO-03` = V2、`EV-DEMO-04` = V3、`EV-DEMO-05` = V4；`EV-DEMO-06` = R-SA §6.4 六主题聚合，子项 `06a` 狼追鹿/人避险、`06b` 采集→入仓、`06c` 断桥绕行、`06d` 龙掠城、`06e` 三火种十年、`06f` 内容量产抽检（`06f` 引用 `CN-14`/`R-24`，不重复定义）。旧 `V1–V6` 仅作 §1.3 的历史映射与场景文件名，**不再与 `EV-DEMO` 编号绑定**；14 §10.1/§10.2 括号、16 §1.4、01 X7 的旧表述由主进程转交同步（O-26-01）。所有剧本的「主责章」= 断言 owner；「执行入口」= `wb_headless scenario`。

| 门 | 剧本 / 命令（`wb_headless scenario …`） | 种子 / 地图 | 输入与操作 | 期望与通过判据 | 输出 | 用例 | 现状 |
|---|---|---|---|---|---|---|---|
| **V0 垂直切片门**（V0a：M3 后；V0b：M9 后） | `v0_slice`；`first-minute`；`first-accident`；`first-year`（正式 `wb_app` 入口，禁私有构造器） | 7 / 512²（短窗）；正式入口 | 投放→观察任一人→施放 1 次神力→存档→读档；官方三入口（第一分钟/第一场意外/第一年） | 四类产物齐全；`OE-01…03` 通过；`v0_slice` 退出码 0；`display_count_equals_roster`、`lod_expands_to_ids`、`dead_person_observable` 通过（铁律 2）；`first-minute` 截图入 `docs/evidence/screens/` | trace + events + metrics + 截图 + manifest | `EV-DEMO-01`；`OE-01…03`；`AR-11…13` | `[未运行]` |
| **V1 demo 剧本** | `v1_first_power`（别名 `v1_demo`；样例文件名以 14 §4.3 为准） | 3271 / 1024² | 默认火种开局→观察任一人→施放 1 次神力→存档→读档续跑（样例命令序列见 14 §4.3） | 四类产物齐全；读档续跑与连续跑 `world_hash` 一致（`DA-06`）；神力回执 `Applied`/`PowerRefused` 断言；`metrics.json` 必填字段齐全 | trace + events + metrics + 截图 | `EV-DEMO-02`；`DA-06`；`T-PW-01` | `[未运行]` |
| **V2 数值/故事长跑** | `ignite_to_realm`（S0–S4，0→40,000 tick = 100 年【推算】[依据: 400 tick/年，00 §2；R-HL §5.2]）；`longrun --ticks 20000` × 3 种子；`longrun --ticks 32000 --genealogy` | 3271 / 1024²；135/136/3271 / 512² | S0 三处火种开局，无干预；`--audit-every 400`；半程读档 `--compare-end` | `S-01…S-05` 全过；四本账 + 幽灵人口守卫（`FT-16`）；`audit_violations == 0`；80 年家谱可溯源；观察者一致性（`DA-08`） | 长跑报告 JSON + 事件摘要 + `invariants` | `EV-DEMO-03`；`S-01…S-05`；`SA-01…SA-14` | `[未运行]` |
| **V3 性能/生态/灾害回归** | `wb_headless bench --profile all --content C0|C1|C2 --json`；`--eco-run --seed 135 --size 512 --ticks 10000 --no-towns`；`scenario v3_eco_smoke`；`scenario weather_year` | 135/136/3271 / 512²–2048² | 四档 × 内容档基准；生态长跑；天气/灾害/神力三组脚本；`--threads 1,8`、`--batch 1,2,5` | `BenchReport` 必填字段齐全；`PB-01…PB-04` 达标或写差距（13 §8.7）；`CN-08`；`T-WX-01`、`T-HZ-01/02`；守恒；留种恢复；`T-PF-01…08` | `BenchReport` JSON + 生态长跑报告 + 账本 CSV | `EV-DEMO-04`；`PF-01…PF-17`；`CN-08` | `[未运行]` |
| **V4 美术/截图/跨平台** | `wb_app --screenshot-script shots.toml --out screenshots/`；`wb_headless bench render --json`；`wb_headless replay --verify`；`verify.ps1` | 65537 / 1024²（跨平台像素一致性）；三档 | 72 张截图矩阵（4 时段 × 3 缩放 × 6 视口）；四档基准；跨平台 L2 报告；干净机断网启动 `first-minute` | 截图矩阵容差内（同机逐像素；跨机每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255）；`ART-T01…T26` 全过；`R-20` 报告字段齐全；V4 包可启动；跨平台结论有说明；`CREDITS`/AI 披露齐全 | 截图 + bench JSON + 跨平台报告 + 发布包哈希 | `EV-DEMO-05`；`AR-10`；`R-20`；`R-22` | `[未运行]` |

> 合并口径说明：16 §1.4 与 14 §10.2 已按 M-08-1 合并口径对齐（**V3 = 性能/生态/灾害回归**、**V4 = 美术/截图/跨平台**），两者都执行、不互相替代；本章与 16/14 一致。01 §8.2 的 V3/V4 名称与 00 §5.4 的完成标志由主进程转交同步（O-26-02；00 已在 R2 早期修订补 V3 生态/天气/灾害回归）。V3 的完整基准表见 §4 与 fusion-notes §3。

### 1.3 26 章旧 `V1–V6` → 16 章 `V0–V4` 映射表（M-08-1）

> 26 章种子文档 `DEMO_VALIDATION_PLAN.md` §0.2 使用旧 `V1–V6` 与旧验证门 `M0–M6`。按 M-08-1，旧编号**不再作为门禁名**，仅在本表作为历史别名保留；所有里程碑状态、验收声明与 16 章 `V0–V4` 对齐。脚本名（如 `v1_grid_ca`、`v2_worldgen`、`v3_eco_smoke`、`v4_life_day`、`v6_shots`）保留为**场景文件名**，不表示门号。

| 26 旧 Demo（种子） | 主题 | → 16 章 `V0–V4` 归口 | → 26 场景名（保留） | 对应 16 里程碑 / 旧验证门 | 说明 |
|---|---|---|---|---|---|
| 旧 V1 | 网格/CA 原型基准 | **V0 前置** + V1 冒烟（无独立门） | `v1_grid_ca` | M0/M1；旧 M0 | 网格/CA 基准与 `size_of` 断言是 V0 之前的工程前置；`EV-DEMO-06` 子项 |
| 旧 V2 | 世界生成确定性回放 | **V0 / V1 子项** + V4 回放部分 | `v2_worldgen`、`v2_rehydro`、`climate-season` | M1、M7；旧 M1 | 生成金值与 `rehydro` 是 V1/V2 的输入夹具 |
| 旧 V3 | 生物规则/生态演替 smoke | **V3**（生态/灾害回归）+ V0 前置 | `v3_eco_smoke`、`--eco-run` | M2/M4、C1；旧 M2 | 内容档 C0 门禁与 `CN-08` |
| 旧 V4 | 个体一天/一生可追溯 | **V0 垂直切片门（主）** + V1 | `v4_life_day`、`v4_life_span`、`first-minute`、`first-accident`、`first-year` | M3/M9；旧 M3 | 官方三入口是 V0 的核心；`v0_slice` 并入本行 |
| 旧 V5 | 聚落→经济→国家 1000 年 | **V2 数值/故事长跑（主）** + V3 性能 | `ignite_to_realm`、`v5_three_fates`、`longrun` | M6/M8/M9；旧 M4 | S0–S4（0→40,000 tick）+ 1000 年扩展（400,000 tick，nightly/weekly） [依据: 14 §4.1/16 §1.4] |
| 旧 V6 | 渲染像素/帧率基准 + 美术验收 | **V4 美术/截图/跨平台（主）** + V3 性能 | `v6_shots`、`wb_headless bench render` | A1–A3、M9；旧 M5 | 72 张截图矩阵 + `ART-T01…T26` [依据: 14 §4.1/16 §1.4] |
| 旧复跑门 M6 | 发布收口 | **V4 发布前一致性** | `verify.ps1` 全量 | V4；旧 M6 | 全量复跑 + 跨平台 L2 结论 + 故障注入全集 |

### 1.4 场景清单（`demos/*.ron`）

| 场景名 | 门 | 种子 / 尺寸 | tick 窗口 | 主责章 | 断言（用例） | 现状 |
|---|---|---|---|---|---|---|
| `v0_slice` | V0 | 7 / 512² | 240（一天）+ 读档续跑 | 06/10/11/21 | `EV-DEMO-01`、`DA-06`、`OE-01` | `[未运行]` |
| `first-minute` | V0 | 3271 / 1024² | 240【代码事实】`DAY_TICKS=240` | 10/11/06 | `OE-01`、`AR-11` | `[未运行]` |
| `first-accident` | V0 | 7 / 512²（狼版短窗）；3271 / 1024²（龙版） | 600–2,400 | 05/06/10 | `OE-02`、`AR-17`、`AR-18` | `[未运行]` |
| `first-year` | V0 | 3271 / 1024² | 400【代码事实】400 tick = 1 年 | 06/07/08/22 | `OE-03`、`S-02/S-03` | `[未运行]` |
| `v1_first_power`（别名 `v1_demo`） | V1 | 3271 / 1024² | 1,000 | 01/14/21 | `EV-DEMO-02`、`DA-06` | `[未运行]` |
| `v1_grid_ca` | 前置 | 7、1024 / 1024²、2048² | 200 | 19/13 | `T-WG-01/18…26`、`T-ELEM-01` | `[未运行]`（原型对照 `[原型通过]`，见 §1.6） |
| `v2_worldgen` | 前置/V0 | 3271 / 1024²；135 / 512²；8191 / 2048² | 单次生成 + `rehydro` | 03/04/19 | `T-WG-02/03/11/12`、`DA-04` | `[未运行]` |
| `v2_rehydro` | 前置/V0 | 3271 / 1024² | 堵河→修桥 | 03 | `T-WG-11/12/13` | `[未运行]` |
| `climate-season` | V3 | 3271 / 1024² | 400（一年） | 04 | `T-WG-14/15`、`T-WX-01` | `[未运行]` |
| `v3_eco_smoke` | V3 | 135 / 512²；3271 / 1024² | 10,000 | 04/20 | `CN-08`、`T-WG-17/19` | `[未运行]` |
| `v4_life_day` | V0/V1 | 3271 / 1024² | 240 | 06 | `H-01…H-13`、`T13` | `[未运行]` |
| `v4_life_span` | V2 | 135 / 512² | 32,000 | 06/22 | `T04/T14`、`ST-08` | `[未运行]` |
| `v4_save_replay` | V1 | 3271 / 1024² | 2,000 + 读档 400 | 12 | `DA-06`、`FT-07` | `[未运行]` |
| `v5_three_fates` | V2 | 135/136/3271 / 512² | 4,000 | 08 | `S-01…S-04`、`ST-11` | `[未运行]` |
| `ignite_to_realm` | V2 | 3271 / 1024² | 40,000 | 08/22 | `S-01…S-05`、`ST-10` | `[未运行]` |
| `weather_year` | V3 | 3271 / 1024² | 4,000 | 21 | `T-WX-01…08` | `[未运行]` |
| `hazard-run` | V3 | 3271 / 1024² | 2,000–4,000 | 21 | `T-HZ-01…20`、`T-CV-01…06` | `[未运行]` |
| `faith-run` | V3 | 3271 / 1024² | 4,000 | 21 | `T-MY-01…14` | `[未运行]` |
| `v6_shots` | V4 | 65537 / 1024² | 4,000（固定 tick） | 10/25 | `AR-10`、`ART-T10` | `[未运行]` |
| `onboarding_full`（`wb_app --play onboarding_full.ron`，非 `wb_headless scenario`） | V0/V1（首小时 FHE） | 3271 / 1024²（新手预设「初火界」火种） | ≤3,600 tick（含暂停开挖；step 12） | 11/16/wb_app | `ONB-T01…ONB-T22`（主断言 `ONB-T17`，3 次点击 `ONB-T01`、降雨 `ONB-T22`、`DA-06` 读档一致 `ONB-T18`） | `[未运行]`（完整 12 步链与 `ONB-T17` 按 V0 口径标 `[V1]`，见 `FHE_ONBOARDING_SPEC.md` §0.0） |
| `fhe_first_60s`（可选；`wb_app --play` 或 `wb_headless scenario`） | V0（首小时 FHE） | 3271 / 1024² | 600（60 s @1×） | 11/16/wb_app | `FHE-T01…FHE-T05`、`FHE-T07…FHE-T09`（V0 子集；`FHE-T08` 按 600 tick 游戏时间口径，见 `FHE_ONBOARDING_SPEC.md` §0.0） | `[未运行]` |

> 种子只作**复现命名**，不作验收阈值（DR-05）；新增种子须写入 `wb_data/seeds.ron` 并说明覆盖的退化路径（14 §4.1）。场景库 13 条（全海、孤岛、三片合格地、隔山、断粮、满仓、断桥、拆断供应、三政权十聚落、末城失守、火灾对照、灾后恢复、龙掠城）保留为固定夹具（14 §4.2）。 [依据: 14 §4.1/16 §1.4]
>
> **M-10/M-11 落点**：M-10（观感与连续缩放）不改本表场景与 V0–V4 口径；截图矩阵的固定缩放档位按 `set_lod_tier` 固定（§5），连续缩放/像素完美切换的基准归 10/13 章 R2 与 `render-ext` 原型（§4.2 `EV-P74–P78（render-ext）`）。M-11（多尺度世界与连续缩放）是**方向性提案**（不推翻 R0 冻结的 1024²/2048² 档），其「多尺度 vs 单尺度 demo 用例」待 R3 扩展调研结论后由本章增补（O-26-15）。

### 1.5 demo 通过 ↔ 文档/里程碑更新绑定

1. **绑定规则**（16 §4 DoD 第 7 条、14 §10.5、01 §8.3）：任何里程碑完成声明必须附 demo 命令输出/路径/截图与 `metrics.json`；**demo 不通过不得更新里程碑状态**；架构或内容改动后，受影响的 V 剧本必须重跑并在里程碑卡标记「待重跑」；连续两次 V0b 不过则先缩范围（砍内容/地图/神力），不换技术栈（PL-14）。 [依据: 14 §4.1/16 §1.4]
2. **交付物模板**（每个 M/C/A/V 卡末尾）：`demo 剧本文件（demos/<name>.ron） + 期望观察（玩家看到什么） + 指标 JSON（metrics.json 路径） + 截图路径（docs/evidence/screens/…） + 对应 01 哪条 MUST（PL-12）`。
3. **三轮验证纪律**（01 §8.3）：R1 初审（各章子进程自检 10 项 + `CH-NN`）→ R2 交叉审校（3–5 个只读审校子进程，`synthesis/qa/R2-<group>.md`）→ R3 技术验证（返修 + 脚本门禁：MUST 覆盖零缺口、锚点可解析、确定性/回放/demo 剧本可执行；未运行项全部标 `[未运行]`）。
4. **验收五问**（00 §6，每轮结束回答）：同一人可追溯？两人反应可解释？取消/满仓/桥断/船沉/易手后人和物有去处？画面事件可定位 tick 与状态？只改一个条件能解释第一处分歧？
5. **不算通过的反例**（DEMO_VALIDATION_PLAN §6.2 摘要，逐门适用）：单测全绿但 threads 1 vs 8 哈希不同；只跑 debug 断言；用原型数字冒充正式内核；截图好看但点开查不到原因；`first-accident` 只看到「龙在飞」；demo 走私有构造器；用旧 V1 十年数当基线；1000 年只跑一次不存读续跑；把 `[未运行]` 写成通过；用「测试数」代替 S0–S4 断言；跨机阈值放宽到「看起来差不多」；`verify.ps1` 未在干净 checkout 跑过。

### 1.6 当前状态诚实表（原型 ≠ 正式内核）

| 资产 / 原型 | 现状 | 证据路径与口径 | 可否作验收阈值 |
|---|---|---|---|
| 正式内核 `wb_*` crate、`wb_headless`、`wb_app` | 实现已入 main（`9a12f0e`）；验收 `[未运行]` / `[实现后待跑]` | 14 §0/§13.3、13 §13 前言（实现已入 main，验收未跑） | 否 |
| `prototype/sim-core`（CA/空间/A*/流场/RNG/存档/调度） | `[原型通过]` | `prototype/sim-core/results/run{1,2,3}.txt`；`prototype-results.md` §sim-core；EV-P01…EV-P16；11 单测全过；i7-12700H/20T·Win11，release `lto=thin`，约 50% 背景负载；简化规则（非生产 16 B 热层） | 否；标 `[原型未迁移]`，仅量级 |
| `prototype/render-demo`（自研 wgpu 31 最小 2D 渲染器 + Bevy 0.20.1 内置 Sprite 对照） | `[原型通过]`（selftest 7/7） | `prototype/render-demo/results/`；EV-P17…EV-P24；render-ext（B5/B8–B12/B13–B16 + M-10 缩放）EV-P74–EV-P78（RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy；B10 跨后端 FX 1.2141%、WARP FX 6.9513%、集显 `[未能验证]`）；EV-P76 B16 UI 500 标签 0.426 ms | 否；`[原型未迁移]` |
| `prototype/script-bench`（Rhai/wasmi/wasmtime） | `[原型通过]` | EV-P25…EV-P28；`prototype/script-bench/results/`；`wb_script` 保留不建（I-01 B） | 否；`[原型未迁移]` |
| `prototype/content-schema`（RON 校验/诊断） | `[原型通过]`（部分） | EV-P29…EV-P32；`prototype/content-schema/results/`；53 生物/29 规则 0 error、79 error+2 warning 负例；生产 L3 仍 `[未运行]` | 否；`[原型未迁移]` |
| `prototype/pixelfx`（244 特效/21 类） | `[原型通过]` | EV-P33…EV-P35；`prototype/pixelfx-demo/`；244 pass/0 fail/4 warn | 否；`[原型未迁移]` |
| 第二批已登记原型（EV-P36–P87 已入台账 v1.3 §7.2；`[原型未迁移]`；共 13 原型）：`mini-sim-demo`(EV-P79–P81)、`path-bench`(EV-P36–P40)、`weather-elem-bench`(EV-P41–P45)、`save-bench`(EV-P46–P49)、`ai-bench`(EV-P50–P55)、`economy-bench`(EV-P56–P60)、`worldgen-bench`(EV-P61–P64)、`artqa-pipeline`(EV-P71–P73)、`render-demo` 扩展（render-ext：B5/B8–B12/B13–B16 + M-10 缩放，EV-P74–P78）、`lod-catchup-bench`(EV-P65–P67)、`net-loopback-bench`(EV-P68–P70)、`ecosystem-bench`(EV-P82–P84)、`multiscale-pyramid`(EV-P85–P87) | `[原型实测·开发机]`，EV-P36–P87 已登记（台账 v1.3 §7.2）；EV-P88+ 留给整机/空闲机复测 | 结果路径：`synthesis/blueprint/prototype-results.md` 对应节、`prototype-results-{save,weather-elem,ai,economy,worldgen,render-ext,lod,net,ecosystem,multiscale}.md`、`prototype/artqa-pipeline/results/`；数字只作量级、`[原型未迁移]`，**不得作验收阈值或「已通过」证据**（DR-06；§4.2 有量级行） | 否；`[原型未迁移]` |
| 前作 V2 基线（EV-05） | 历史对照 | 20,000 步三图期末 224/146/174 人、存档 5.2–5.9 MB【前作实测·现行】 | 仅量级参照 |
| 前作 V1 十年数字（EV-04） | `【旧构建·旧规则】` | 不得作基线（C-19、DR-02） | 否 |
| V0–V4 剧本与全部正式用例 | `[未运行]` | 本章 §1–§10 仅定义与登记，不声称通过 | — |

## 2. 用例编号体系与总索引

### 2.1 编号规则（owner 14 §1.3；本章只登记，不改号）

- **总原则**：各章保留自己的编号族（旧号不删、不重排）；跨章横切族由 14/26 定义；同一 ID 不被两章定义；研究稿建议号（R-SA 的 SA-xx、R-WX 的 WX-xx 建议号、R-CR 的 CR-xx）**不是**测试 ID（14 T-14-02）。
- **固定字段**（fusion-notes §2 全量表列头）：`ID | 前置 | 操作（命令行/输入）| 期望（断言/事件/指标）| 三组类别（正/反/边界）| 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状`。
- **现状取值**：`[未运行]` / `[原型通过]`（附路径）/ `[原型未迁移]` / `[实现后待跑]` / `[人工审看·未做]`。

| 族 | 前缀 / 范围 | owner 章 | 含义 | 26 登记位置 |
|---|---|---|---|---|
| 世界生成/网格/元素 | `T-WG-01…40`（含 03 的 01–16、27–40 与 04/19 同号）、`T-ECO-01…29`、`T-ELEM-01…26` | 03/04/19 | 生成、气候、生态、火、元素层 | FN §2.1 |
| 生物 AI | `T05-01…23` | 05 | 感知/效用/神话状态机 | FN §2.2 |
| 内容研究建议号（非测试 ID） | `CR-01…CR-22` | 04/05/20（R-CR §8.1 来源） | 研究稿建议号，**不作测试 ID**（14 T-14-02）；规则/关系执行用例归 20 章 `CN-L3-*`/`T-20-*` 与规则样例 `R-01…R-24`（FN §2.10） | FN §1.2/§2.10 |
| 个体/家庭/劳动/文明 | `T01…T30`（06 落地测试；`T31` 保留给 06 下一可用号，本章不占用）、`H-01…H-39`、`L01…L12`、`M07-01…08`、`M-08-01…18` | 06/07/08 | 身份/生命周期/Job/经济/政权/故事 | FN §2.3 |
| 寻路 | `P-01…P-27`（`P-25…P-27` 为 09 新增：多 job 交错与 `SparseJob`、覆盖层回归与阈值、固定工作量队列确定性；逐条见 FN §2.4） | 09 | 空间索引/A*/流场/队列 | FN §2.4 |
| 渲染/UI/美术 | `R10-*`（14 项）、`ART-T01…T27`、`M-11-01…16`、`M-25-*`、`FX F1–F9`、`Q1–Q17` | 10/11/25 | 渲染契约、图标、素材、特效、全景符号契约（`ART-T27`，I-04 回填） | FN §2.5 |
| 存档/确定性 | `M-12-01…12` + named | 12 | 段 0–22、迁移、回放、撤销 | FN §2.6 |
| 性能 | `T-PERF-01…32`、`bench_*` | 13 | 预算/分频/降级/基准 | FN §2.7 |
| 测试策略 | `T-14-01…31`、`M-14-01…13` | 14 | 元测试（门禁自检） | FN §2.8 |
| 教训/里程碑/资料/启动 | `LS-01…10`、`T-MILE-01…09`（`T-MILE-09` = 确定性命名与哈希节奏，对应 16 `M-16-09`；16 新增）、`T-REF-01…12`、`T-18-01…10` | 15/16/17/18 | 文档级门禁 | FN §2.9 |
| 内容 | `CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`、`T-20-01…12` | 20 | 内容三层门禁 | FN §2.10 |
| 天气/灾害/神力/神话 | `T-WX-01…08`、`T-HZ-01…20`+A1–A3/D1–D2/L1–L2/P1–P4、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（26 登记为 `WX-xx` 族，共 81 条） | 21 | 13 天气、12 类可生成灾害（`HazardKind` 14 判别值）、41 神力、信仰/末日、反馈、性能 | FN §2.11 [依据: 14 §1.3] |
| 历史/叙事 | `T-HS-01…40`（含 `05b`、`16a–l`） | 22 | 事件账本/编年史/投影/筛选/历法 | FN §2.12 |
| 联机/Mod（可选） | `MP-T01…T24`、`MOD-T01…T32`、`HK-T01…T12`、`I-NET-1…9`、`I-HOOK-1…3` | 23 | P2 锁步、overlay、钩子（非 MUST） | FN §2.13 |
| LLM（可选） | `LLM-T01…T24`、`M-24-01…12` | 24 | 叙述层（默认关、非 MUST） | FN §2.14 |
| 需求验收 | `R-01…R-25` | 01 | 01 自有验收族（不重编） | FN §2.15 |
| **横切（26 定义）** | `DA-01…28`（`DA-16…DA-20` 为 26 新增横切族，14 §1.3 已同步；`DA-21…DA-28` 为 I-04/I-06 回填扩展）、`SA-01…14`、`PF-01…17`、`CN-01…14`、`S-01…S-05`+`ST-06…ST-12`、`AR-01…23`（`AR-21…AR-23` 为回填扩展）、`FT-01…FT-16`、`OE-01…03`、`EV-DEMO-01…06` | 14/26 | 确定性、守恒、性能、内容门、故事回归、美术/演出、故障注入、官方入口、demo | FN §2.16–§2.24 |
| **ONB 首小时/教学**（`fix-r2-d` 登记） | `ONB-T01…ONB-T22` | 3 次点击见活物/施放神力、12 步教学可跳过可重开、`P/I/T/F2` keymap 冲突校验、51+1 tooltip、50 帮助、20 toast、12 日志模板、教学不写世界、`world_hash` 一致 | `CONTENT_ONBOARDING_TUTORIAL.md` §9；`wb_app --play onboarding_full.ron`、`--play` UI 自动化 | `[未运行]` |
| **FHE 首小时体验**（`apply-fhe-backfill` 登记） | `FHE-T01…FHE-T20` | 启动可交互（PB-02）/首帧真实世界/首帧见活动/3 次点击投放与降雨/反馈时延/600 tick 首条编年史/无卡顿/速度/提示条观察器/撤销/时间轴存档/存读档续跑/12 步链/5 人走查/音频/本地化无障碍/M9 汇总；V0 子集 `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`，其余 `[V1]` | `FHE_ONBOARDING_SPEC.md` §4；`wb_app --play onboarding_full.ron`、`wb_app --screenshot-script v0`、`wb_app --soak 600` | `[未运行]` |
| **AUD 音频验收**（`fix-r2-d` 登记） | `AUD-T01…AUD-T24` | 事件覆盖 100%、资产存在/格式（OGG 一律 Vorbis）/响度/循环缝、并发 ≤24、限频、`--audio-null` 事件流确定性、开/关音频 `world_hash` 一致、预算、许可/署名、AI 登记、字幕、`audio.lock.json` 门 | `AUDIO_PLAN.md` §7.1；`make audio-check`/`make audio-test`/`make audio-bench` | `[未运行]`（数据层已测项见 AUDIO_PLAN §0.3/`wb_render::audio`；真后端/资产未测，不写已通过） |

### 2.2 横切用例摘要（全量明细见 fusion-notes §2.16–§2.24）

| 子集 | 用例范围 | 核心断言（摘要） | 主责 / 执行入口 | 现状 |
|---|---|---|---|---|
| **DA 确定性** | `DA-01…DA-20` | 双实例逐 tick、阶段 checksum、跨进程、threads 1 vs 8、batch 1/2/5、存读续跑、LOD 切换顺序、观察者一致性、`data_hash` 失配、跨平台 L2、积分补结等价、意图逆序/槽位交换、逐步=成批、篡改检出、短动作保留、**`StateHash` 每 tick + `world_hash` 每 400 tick cadence（M-08-2）**、速度/暂停不变性、相机/活跃块不变性、回放首个不匹配即停、`--llm-replay`（可选） | 14/12；`wb_headless replay`、`cargo test -p wb_sim --test determinism` | `[未运行]` |
| **SA 守恒四本账** | `SA-01…SA-14` | 人口账、物料账（含 `spoiled`/`wear`）、物种账（04 `Ledger::check` 13 列）、营养账、内部搬运 `sum_held` 不变、`kill` 唯一入口幂等、幽灵人口守卫 9 项、三处检查、迁居/难民守恒、火种开局守恒、建造/材料守恒、继承守恒、水/高程/元素守恒、2048² 压力档守恒 | 14/04/06/07/08；`InvariantReport`、`--audit-every 400` | `[未运行]` |
| **PF 性能基准** | `PF-01…PF-17` | 四档 × C0/C1/C2 基准、8 阶段预算、生成、路径、元素/空气/热、天气/灾害、内容档缩放、零分配、内存、存档体积、渲染独立帧预算、降级链、倍率如实、`BenchReport` 字段、回归门禁、原型迁移门、微基准清单 | 13；`wb_headless bench` | `[未运行]`；原型数字 `[原型未迁移]`（§4） |
| **CN 内容门** | `CN-01…CN-14` | L1 Schema/内容规则、L2 引用/关系/规则健康/数值 lint、L3 三组测试/模拟 smoke/规则覆盖/内容回归、未读字段审计、`data_hash` 稳定、批次门槛、可扩展性演练（R-24） | 20/14；`wb_data --validate --lint --stats --coverage`、`wb_headless validate-content` | `[未运行]`（原型部分 `[原型通过]`） |
| **S / ST 故事回归** | `S-01…S-05`（S0–S4）+ `ST-06…ST-12` | 火种→立足→村落→集镇→国家（0→40,000 tick）；1000 年扩展；10 年冒烟；80 年家谱；三种子 20,000 tick；故事筛选回归；三火种十年；历史断言（`RealmFell` 恰一条等） | 08/22/14；`wb_headless scenario ignite_to_realm`、`longrun` | `[未运行]` |
| **AR 美术/演出/截图** | `AR-01…AR-23`（含 72 张矩阵 `AR-10`；`AR-21…AR-23` 为 I-04/I-06 回填扩展）+ 10/11/25 的 `ART-T01…T27` | 调色板唯一、图集边界、事件帧对齐、步态来自距离、帧数表、图标注册表并集/唯一/24 px、过渡帧 581、`art` 校验、截图矩阵、显示数=名册、聚合可展开、死者可查、龙过自身画宽 ≤2 s、脚锚漂移 ≤1 px、图层/渲染 LOD 不改模拟哈希、演出诚实性、缩放锚点漂移/全景掩码/时间轴 UI 帧预算（`AR-21…23`）、`ART-T27` 全景符号契约 | 10/11/25；`wb_app --screenshot-script`、`make art-check`、`cargo test -p wb_render` | `[未运行]` |
| **ONB 首小时/教学** | `ONB-T01…ONB-T22`（`CONTENT_ONBOARDING_TUTORIAL.md` §9 定义） | `ONB-T01` 3 次点击投放活物（`display_count_equals_roster`）；`ONB-T02` 启用神力 tooltip/图标全覆盖；`ONB-T03` 教学 schema 12 步；`ONB-T04` 跳过/重开不写世界；`ONB-T05` 教学开/关 `world_hash` 一致；`ONB-T06` 零 Mod/LLM 步骤；`ONB-T07` 29 动作 keymap 无冲突（`P/I/T/F2`）；`ONB-T08` 重绑/IME；`ONB-T09` 倍率 1/2/5…；`ONB-T10` 帮助 8 节 50 条；`ONB-T11` 术语一致；`ONB-T12/T14` 伪本地化/对比度/CVD；`ONB-T13` toast 不拦截点击/节流；`ONB-T15` 12 `RefuseReason` 文案；`ONB-T16` 危险神力警示/不可撤销；`ONB-T17` `--play onboarding_full.ron` 走完 12 步 + `first-minute` 截图 + `OE-01`；`ONB-T18` 教学不污染存档 + `DA-06`；`ONB-T19` 日志/toast 模板；`ONB-T20` 新手预设确定；`ONB-T21` tooltip 与 21 §4.2 一致；`ONB-T22` 3 次点击降雨 + `T-PW-01…03` | 16/11/26；`wb_app --play onboarding_full.ron`、`wb_headless scenario` | `[未运行]`（22 条逐行见 `CONTENT_ONBOARDING_TUTORIAL.md` §9；16 M9 验收挂点；`toast 同屏 3 条`见 §0.0 口径） |
| **FHE 首小时体验** | `FHE-T01…FHE-T20`（`FHE_ONBOARDING_SPEC.md` §4 定义） | `FHE-T01` 启动可交互（PB-02）；`FHE-T02` 新世界→真实地形首帧且 Loading 不冻结；`FHE-T03` 首帧 5 s 内可见动作 + `display_count_equals_roster`；`FHE-T04/T05` 3 次点击投放/降雨（=`ONB-T01/T22`）；`FHE-T06` 3 操作「活着」证据链（`[V1]`）；`FHE-T07` 反馈时延；`FHE-T08` 首个 600 tick 内 ≥1 条可读编年史；`FHE-T09` 10 min soak 零 panic/无卡顿；`FHE-T10` 速度/暂停/逐步；`FHE-T11` 提示条/观察器七问；`FHE-T12` `Ctrl+Z` 撤销；`FHE-T13` `--play onboarding_full.ron` 12 步（`[V1]`）；`FHE-T14` 正式入口与新手预设确定；`FHE-T15` 时间轴/存档；`FHE-T16` 存读档续跑 `DA-06`（=`ONB-T18`）；`FHE-T17` 5 人可用性走查（`[V1]`）；`FHE-T18` 音频/`--audio-null`；`FHE-T19` 六视口/无障碍；`FHE-T20` M9 首小时门汇总；V0 子集 `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`，其余 `[V1]`（`FHE_ONBOARDING_SPEC.md` §0.0） | 16/14/26；`wb_app --play onboarding_full.ron`、`wb_app --screenshot-script v0`、`wb_app --soak 600` | `[未运行]`（20 条逐行见 `FHE_ONBOARDING_SPEC.md` §4；16 M9/V0b 验收挂点） |
| **AUD 音频验收** | `AUD-T01…AUD-T24`（`AUDIO_PLAN.md` §7.1 定义） | 覆盖率 100%、资产/格式（48 kHz；OGG 一律 Vorbis；峰值 ≤ -1 dBTP）、响度、循环缝、24 声部/限频、`--audio-null` 确定性、开/关音频 `world_hash` 一致、主线程 ≤0.2 ms/帧、内存 32/56/88 MiB、许可/AI 登记、静音/字幕、音乐状态机、无声卡回退、长稳、预载、总线增益、延迟、`audio.lock.json` 门 | 25/26；`make audio-check`、`make audio-test`、`make audio-bench`、`wb_headless --audio-null` | `[未运行]`（`wb_render::audio` 数据层已测项：T06/T07/T09/T16/T22 等；真后端/资产/基准 T02–T05/T11/T12/T13/T14/T20/T21 待测，不写已通过） |
| **T-14-SHOT 截图容差/渲染实测补充**（`fix-r2-d` 登记） | `T-14-SHOT-01…07`（14 §7.2/附录定义） | 同机零差异、跨后端分阶段报告、基线三维目录键、ΔE76 诊断、UI 字体图集预算、单 pass 光照预算、缩放锚点不漂移；容差按 14 §7.2 分档（scene+lighting ≤2/0.5%/MAD≤2；含 FX ≤4/2%/MAD≤1；WARP 单列） | 14/10/26；`wb_app --screenshot-script`、`wb_headless scenario` | `[未运行]`（原型量级见 EV-P74–P78 `[原型未迁移]`） |
| **FT 故障注入** | `FT-01…FT-16`（+ 混沌 `chaos`） | 断桥、满仓、撤港、沉没、死亡换槽、重复回包、中途读档、损坏存档、预留泄漏、LOD 提升丢身份、流场过期、RNG 计数器未入档、迭代中结构修改、确定性破坏、存档段缺失、幽灵人口注入；每条至少被 1 条不变量/断言捕获（`assert_fault_is_caught`） | 14/12/07/09/06；`wb_headless fault --all`、`chaos --seed --steps` | `[未运行]` |
| **OE 官方入口** | `OE-01…OE-03` | `first-minute`、`first-accident`、`first-year`（正式 `wb_app` 入口，非私有构造器） | 10/11/06/05/22；`wb_headless scenario --run` | `[未运行]` |
| **EV-DEMO** | `EV-DEMO-01…EV-DEMO-06` | 统一口径（R2 早期修订，以本章为权威）：`01`=V0、`02`=V1、`03`=V2、`04`=V3、`05`=V4（五门各一）；`06`=R-SA §6.4 六主题聚合，子项 `06a` 狼追鹿/人避险、`06b` 采集→入仓、`06c` 断桥绕行、`06d` 龙掠城、`06e` 三火种十年、`06f` 内容量产抽检（`06f` 引用 `CN-14`/`R-24`，不重复定义）；旧 `V1–V6` 不再绑定 `EV-DEMO`（O-26-01） | 14/26；`wb_headless scenario` | `[未运行]` |
| **DA/AR 子族扩展 · 多尺度/缩放一致性（I-04 回填）** | `DA-21…DA-24`、`AR-21…AR-22` | `DA-21 zoom_ladder_worldhash_invariance`（连续缩放+全景切换 100 次，`StateHash`@50/`world_hash`@400 不变）；`DA-22 summary_pyramid_equals_full_recompute`（摘要开/关哈希相同）；`DA-23 overview_staleness_bound`（脏块 ≤40 tick 刷新）；`DA-24 overview_symbols_deterministic`（≤350 实例、未发现区不泄露）；`AR-21 zoom_ladder_anchor_drift`（锚点漂移 ≤1 虚拟像素）；`AR-22 overview_region_mask`（全景档格瓦片 = 0、`ppc<1` 不画个体） | 10/11/13/14；`wb_headless replay`、`cargo test -p wb_render`、`wb_app --screenshot-script` | `[未运行]` |
| **DA/AR 子族扩展 · 时间轴回放/分支 diff（I-06 回填）** | `DA-25…DA-28`、`AR-23` | 时间轴 scrub 到 tick == `wb_headless replay --to tick`；`cursor_tick` 不入档/不入哈希；`StateHash`@50/`world_hash`@400 首个分歧定位（`.wbd`）；P1 `DA-28 branch_from_keyframe_deterministic`（同 T 两次分叉 `parts_hash` 相等、原档字节不变；仅在 R0 v0.4 登记 + `prototype/time-machine-branch` 门控后可跑）；`AR-23 timeline_ui_frame_budget`（拖动 UI ≤1 ms、回放只读不改原档） | 11/12/14；`wb_headless replay`、`wb_app` | `[未运行]`（`DA-28` 待 R0 v0.4） |
| **CE 延伸调研候选 · 守恒/确定性/折叠（ext-civ 回填，待主进程裁决，未登记编号）** | 候选名（未入 DA/SA 族）：`conservation_*`（CE-26）、`determinism_process_isolated_replay` / `determinism_split_turn_equiv`（CE-27）、`freq_fold_count_equals_stepwise` / `big_step_deviation_registered`（CE-01） | 守恒账本开闭快照整数对账（delta 带原因码）；进程隔离 + 中途续跑等价 + 每 50/400 tick 摘要；折叠计数 == 逐 tick 触发总和且登记“大步幅 ≠ 精确逐步”偏差；夹具断言与编号归属见 14 §5.7 | 14/08/12/26；待裁决后登记 `wb_headless` | `[未运行]` `[待裁决]` |

> 本章登记 **21 章（已落盘）**：`T-WX-01…08`（天气）、`T-HZ-01…20 + A/D/L/P 子族`（灾害 31 条）、`T-PW-01…14`（神力）、`T-MY-01…14`（神话/信仰/末日）、`T-CV-01…06`（文明反馈）、`T-PF-01…08`（性能/确定性/存档），共 **81 条**（21 章 fusion-notes §6 原表，本章 FN §2.11 逐行登记为 `WX-xx` 族；21 章 owner）。全部 `[未运行]`；21 章 `M-21-01…14` 的 MUST 覆盖见 §3。

## 3. 覆盖矩阵（01 MUST / GAP / 新章 → 用例）

> 门禁口径（14 §9、§11.3）：覆盖看「三张清单为零」——**01 每条 MUST 至少 1 个可运行用例 ID 或截图**、**每个 GAP 至少 1 个验收用例**、**每个新章至少 3 组三组测试**；不设覆盖率百分比，不以用例条数当通过率（L-11）。`docs/coverage-map.md` 由脚本从 01 表格与本章索引生成并校验（`T-14-20`/`T-14-22`）。 [依据: 01 §2/§7]

### 3.1 01 MUST → 用例 ID（W / P / H / C / E）

| 需求 | 验收方式（01 §2 / §7） | 主用例 ID（26 登记） | 补充 / 备注 |
|---|---|---|---|
| W1 | 同种子两次 `gen` 的 `content_hash` 一致；三档合法；河流入海 | `R-01`；`T-WG-02`；`T-WG-03`；`DA-04` | `v2_worldgen` 场景 |
| W2 | 26 生境全出现；`biome_cells` 按 26 个 id 统计 | `R-02`；`T-WG-07`；`AR-08` | 26 = 16 陆地 + 10 水体/冰（C-21） [依据: 01 §2/§7] |
| W3 | 相邻生境有混合带；过渡掩码覆盖 | `R-02`；`AR-08`；`ART-T08` | 过渡帧 581【代码事实】〔25 §4〕 |
| W4 | 四时段截图矩阵；渲染不自建模拟字段 | `R-22`；`AR-10`；`ART-T24` | 2D 法线/昼夜/季节（C-18） |
| W5 | 美术圣经对照；`palette_lint`/`atlas_pack_and_bounds`/`species_art_validate` | `R-22`；`AR-01`；`AR-02`；`AR-05`；`AR-09`；`ART-T01/T02/T05/T09` | 64 色唯一（P60=`#ff3b30`） |
| W6 | 三档缩放截图；`first-minute` 可读；模拟 LOD 非相机决定 | `R-18`；`OE-01`；`AR-10`；`R10-LOD-01` | 渲染 LOD 阈值只引 10 §4（C-17） |
| P1 | 全海/孤岛/三片合格地；户数落区间且与面积独立 | `R-03`；`H-13`；`S-01` | 2–4 处 × 3–6 户【代码事实】〔01 §2.2〕 |
| P2 | 空白/默认/压力三模式；压力档 HUD 标注「抽象」 | `R-04`；`AR-11` | 抽象人口仅压力档（C-19） |
| P3 | 点选可查；跨代追溯；槽位复用后旧 ID 查询 None | `R-10`；`T01`；`T03`；`T07`；`FT-05` | 06 §8 落地测试 |
| P4 | 名册计数 == 渲染计数；聚合可展开 | `R-04`；`AR-11`；`AR-12`；`R10-AGG-01` | `lod_expands_to_ids` |
| P5 | 面板字段检查；幽灵人口守卫 | `R-04`；`SA-07`；`FT-16` | 默认只认具名个体（C-19） |
| H1 | 断粮后觅食/迁居；需求边界 0/4096；无浮点 | `R-05`；`H-01`；`T11`；`T15` | Q12 `u16` 0–4096（C-10） |
| H2 | 隔山不反应；转告链可追踪 | `R-06`；`OE-02`；`belief_never_leaks_to_agent` | 05/06 感知隔离 |
| H3 | 观察器抽查 100 人；`action/reason/target/abandon` 自洽 | `R-07`；`T13`；`OE-02` | 可解释四元组 [依据: 01 §2/§7] |
| H4 | 静止无步行相位；步态按距离；脚点固定 | `R-08`；`AR-04`；`AR-15`；`ART-T04/T14` | 10 fps 默认【代码事实】〔25 §5〕 |
| H5 | 四本账每步成立；长跑每 400 tick 对账 | `R-09`；`SA-01…SA-08`；`FT-02` | `--audit-every 400` [依据: 01 §2/§7] |
| H6 | 80 年长跑家谱完整；无孤儿引用 | `R-10`；`T04`；`T14`；`ST-08` | 32,000 tick = 80 年【推算】〔00 §2〕 |
| H7 | 每类灾害至少 1 组三组测试；经 `Cue::Hazard` 感知 | `R-11`；`T-HZ-01…20`；`T-CV-01…06`；`H-01…H-13` 避险子项 | 21 章 81 条见 FN §2.11 [依据: 01 §2/§7] |
| C1 | 缺前置不可解锁；科技 DAG 无环；S-04 首个科技 | `R-12`；`S-04`；`CN-05`；`CN-06` | 科技 55 条【代码事实】〔M-07-5〕 |
| C2 | 拆断供应进度停滞；首房四阶段完工 | `R-09`；`FT-01`；`S-02`；`L10` | 07 §16 `L10` |
| C3 | 逐级解锁；断桥/撤港/沉没故障注入 | `R-12`；`FT-01`；`FT-03`；`FT-04`；`L06/L07/L12` | 07 §16 |
| C4 | 31 组满仓不丢货；满仓拒绝有原因；首条贸易路线 | `R-13`；`FT-02`；`S-04`；`H-21/H-22` | 07 §16 `L02` |
| C5 | 三政权 vs 十聚落；`Realm` 六条件 | `R-12`；`S-05`；`H-13` | 08 §12/§17 |
| C6 | 末城失守；`RealmFell` 恰一条；遗民去向可查 | `R-12`；`S-05`；`FT-03`；`FT-04`；`T-HS-30` | C-15 统一 `DeathCause::Battle` |
| C7 | 文化/信仰/技艺传播；主信仰字段可读 | `R-12`；`S-04`；`S-05`；`H-33/H-34`；`T-MY-01…14` | 21 `FAITH` 为结算 owner |
| E1 | 批次数量达 X1；三组测试与内容门禁 | `R-14`；`R-21`；`CN-08`；`CN-09`；`CN-13` | 首批 40 → ≥120 → 300–500（M-01） |
| E2 | 物种收支方程；`DeathCause` 唯一枚举 | `R-14`；`T-WG-17`；`SA-03`；`SA-06` | 04 §6.3 `Ledger::check` 13 列 |
| E3 | 关系有向/对称可校验；营养级无环 | `R-14`；`CN-04` | 20 §11 `INV-C03` |
| E4 | 群聚/分离/迁徙/领地/昼夜/避雨/避灾各一组 | `R-14`；`CN-07`；`T-ECO-*` | 三组模板 |
| E5 | 每种神话三组测试；RON 状态表校验；18 种在 12–20 区间 | `R-16`；`CN-07`；`T-MY-07`；`T05-*` | 05 §6.4 18 种【代码事实】 |
| E6 | 灾后长跑；留种恢复；恢复工单 | `R-14`；`T-HZ-02`；`CN-08`；`v3_eco_smoke` | 种子 136 场景 |
| E7 | 季节分布；同种子 `world_hash` 相同；雨/雪阻止火；视觉读 `weather_snapshot` | `R-15`；`T-WX-01…08`；`T-HZ-02`；`T-HZ-05` | 13 种 `WeatherKind`【代码事实】〔21 §2〕 |

### 3.2 01 MUST → 用例 ID（PW / U / S / X）

| 需求 | 验收方式（01 §2 / §7） | 主用例 ID（26 登记） | 补充 / 备注 |
|---|---|---|---|
| PW1 | `Applied{affected>0}`；投放后守恒账平；非法地形 `Refused` + `Fact::PowerRefused` | `R-17`；`T-PW-01`；`T-PW-02`；`SA-02` | 投放计入 `released` 账本 |
| PW2 | `WeatherCell` 生成/清除；`moist`/雪位按表变化；`Refused` 记录 | `R-17`；`T-PW-01`；`T-WX-02`；`T-WX-03` | 天气只改 `moist`/`SNOW` |
| PW3 | 每项 ≥1 条三组测试；地形改动走 `WorldMap::edit`；超上限 `TooManyHazards` | `R-17`；`T-PW-01`；`T-HZ-01/07/09`；`T-PW-05` | 41 项必装 + E 组 10 项 [依据: 01 §2/§7] |
| PW4 | 回执含 `affected` 与 `RefuseReason`；`fund`/`mediate` 记事实 | `R-17`；`T-PW-01`；`T-MY-07`；`T-PW-10` | 21 §4 |
| PW5 | `FaithState`/`Favor` 变化入档与哈希；末日各阶段为 `PowerOp` 序列 | `R-17`；`T-MY-01`；`T-MY-11`；`T-MY-12` | 末日不可撤销 |
| PW6 | HUD 实测倍率 = `committed/due`；撤销/重做只撤销玩家命令 | `R-17`；`R-20`；`T-PW-06/07`；`DA-17`；`PF-13` | 撤销走 12 §9 |
| U1 | 图标由注册表并集生成；RGBA/轮廓/24 px 唯一 | `R-18`；`AR-06`；`AR-07`；`AR-16`；`ART-T06/T07/T22` | 11 §12 [依据: 01 §2/§7] |
| U2 | 观察器：刺激→感知→决定→目标→结果→失败理由→下一步可查 | `R-07`；`OE-02`；`AR-17`；`AR-18` | `first-accident` |
| U3 | 面板字段对照 08 字段表无缺项；S-04/S-05 可渲染 | `R-18`；`S-04`；`panel_fields_match_owner_08` | 财政/稳定/文化字段（C-12） |
| U4 | 切换任一图层前后 `world_hash` 相同 | `R-18`；`AR-10`；`T-PF-04/05`；`layer_toggles_never_change_world_hash` | 图层总表 owner 11（C-13） |
| U5 | `--speed` 报告 `speed_requested/achieved`；不丢步、欠账可见 | `R-20`；`T-PF-01`；`PF-13`；`T-PERF-28` | 10× 稳定档【代码事实】〔01 §2.7〕 |
| U6 | 手工走查表；`first-minute` | `R-18`；`OE-01` | 人工走查 L7 |
| U7 | 4 时段 × 3 缩放 × 6 视口截图矩阵无重叠/裁剪 | `R-18`；`AR-10`；`hud_does_not_overlap_in_six_viewports` | 72 张 = 4×3×6【代码事实】〔14 §7〕 |
| S1 | `DA-06` 存读续跑一致；自动存档节奏可查 | `R-19`；`DA-06`；`T-PERF-29` | 自动存档只在时间轮（`SYS-0078`） |
| S2 | 存档往返逐字段一致；`FT-07` 中途读档 | `R-19`；`FT-07`；`DA-06` | 12 §6/§13 |
| S3 | `FT-08`/`FT-15`/`DA-09`/`DA-14`：损坏/缺段/失配严格拒绝并指出偏移/段名 | `R-19`；`FT-08`；`FT-15`；`DA-09`；`DA-14` | 8 种 `LoadError` [依据: 01 §2/§7] |
| S4 | L1 同构建×同平台×同线程×同 `data_hash` 逐字节一致 | `R-19`；`DA-01`；`DA-04`；`DA-05`；`DA-16` | 跨平台 L2 `DA-10` |
| S5 | 断网启动 `first-minute`；`--no-llm` 默认 | `R-19`；`OE-01`；`no_llm_default_run`；`LLM-T21` | 模板 fallback |
| S6 | 发布前 DoD 清单；V4 跨平台包可启动 | `R-19`；`EV-DEMO-05`；`verify.ps1` | 16 V4 |
| X1 | 各批次数量达标；CN 全过；每个物种三组测试骨架 | `R-21`；`CN-13`；`CN-08`；`CN-09`；`CN-12` | 40→≥120→300–500 |
| X2 | `rules_evaluated_per_tick` 入 bench；`CN-05`/`CN-09` | `R-21`；`CN-05`；`CN-09`；`PF-07` | 20,000–50,000 可求值；C2 基准 ≥10k、20k 达标线 [依据: 01 §2/§7] |
| X3 | 每种三组测试；RON 状态表校验；`summon_myth`/信仰/遗迹引用可解析 | `R-16`；`CN-07`；`T-MY-07`；`T05-*` | 18 种神话 [依据: 01 §2/§7] |
| X4 | 文化双缓冲守恒；主信仰可读；首个 Faith/Dynasty 事件 | `R-12`；`S-04`；`S-05`；`H-33/H-34` | 08 §4 |
| X5 | 价格随供需；税率/国库/年收支/稳定度可渲染 | `R-13`；`S-04`；`H-25/H-26/H-27`；`bench_price_200x8` | 08 §2 |
| X6 | `palette_lint` 64 色唯一；图集/`species_art`；截图 MAD ≤2/255 且变化像素 ≤0.5% | `R-22`；`AR-01`；`AR-10`；`AR-16`；`ART-T01/T10/T19` | 16 px/格基线、不默认 2× [依据: 01 §2/§7] |
| X7 | 每个 V 剧本有可执行命令与通过判据；`EV-DEMO-01…05`；未实现前 `[未运行]` | `R-23`；`EV-DEMO-01…05`；`OE-01…03` | 绑定规则见 §1.5 |
| X8（非 MUST） | 不进 01 MUST 覆盖矩阵；P2 启用时跑 `net-loopback`；`--no-llm`/`--llm-replay` | `R-25`；`MP-T*`；`MOD-T*`；`LLM-T*` | SHOULD/可选（D-01-08） |

### 3.3 GAP → 验收用例（GAP-01…GAP-24）

| GAP | 主责落点（任务卡 §2.0） | 26 验收用例 / 门禁（摘要） | 状态 |
|---|---|---|---|
| GAP-01 | 17/27/00/各章调研依据 | 26 §11 调研依据表 + `T-REF-01…12` + `T-14-28` 数字戳扫描 + 锚点抽检（R2/R3） | 已登记 |
| GAP-02 | 01/04/05/20 | `CN-13`、`PF-07`、`R-21`、`CN-08/09/12` | 已登记 |
| GAP-03 | 16 | `T-MILE-01…09`、`EV-DEMO-01…06`、§1.2 V0–V4 卡、§1.3 映射 | 已登记 |
| GAP-04 | 02/20/23 | `CN-01`、`CN-02`、`CN-11`、`CN-12`、`CN-L1-*`/`CN-L2-*` | 已登记 |
| GAP-05 | 05/20/21 | `CN-07`、`T-MY-07`、`R-16`、`T05-*` | 已登记 |
| GAP-06 | 06/08/21/22 | `H-33/H-34/H-35`、`S-04/S-05`、`T-HS-21` | 已登记 |
| GAP-07 | 08 | `H-25/H-26/H-27/H-28`、`S-04`、`bench_price_200x8` | 已登记 |
| GAP-08 | 05 | `R-16`、`T-MY-07`、`CN-07` | 已登记 |
| GAP-09 | 09 | `PF-04`、`T-PERF-07/24`、`FT-11`、`bench --path-bench` | 已登记 |
| GAP-10 | 06 + 08 + 26 | `H-01…H-13`、`T28`（健康/伤害/温度/疾病）、`T-HZ-14…15`（瘟疫）、`FT-16` | 已登记 |
| GAP-11 | 03 §7 + 26 | `T-WG-13`、`v2_rehydro`、`R-01/R-02`（地图工具/导入导出接口） | 已登记 |
| GAP-12 | 21/04 | `T-WX-01…08`、`T-HZ-01…20`+子族、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（81 条） | 已登记（21 已落盘） [依据: 01 §2/§7] |
| GAP-13 | 13/04 | `DA-07/08/11`、`T-PERF-13…18`、`SA-07`、`observer_consistency_100t` | 已登记 |
| GAP-14 | 10/11/25 | `AR-01…AR-23`、`ART-T01…T27`、`R-22`、`M-25-*` | 已登记 |
| GAP-15 | 14/20/26 | `CN-01…CN-14`、`R-21/R-24`、`CN-L1/L2/L3`、`CN-PERF-*` | 已登记 |
| GAP-16 | 24 | `LLM-T01…T24`、`M-24-01…12`（可选、非 MUST） | 已登记 |
| GAP-17 | 10/25 | `R10-FC-01/02`、`R10-CACHE-01`、`ART-T01/T19`、`AR-01/AR-02` | 已登记 |
| GAP-18 | 16/14/26 | V0–V4 剧本、`EV-DEMO-01…06`、`OE-01…03`、`T-14-25/26`、`FT-16` | 已登记 |
| GAP-19 | 12 | `DA-09`、`FT-07/08/15`、`migrate_all_samples`、`M-12-06/07` | 已登记 |
| GAP-20 | 22 | `T-HS-01…40`、`S-01…S-05`、`ST-10` | 已登记 |
| GAP-21 | 17/18 | `T-REF-01…12`、`T-18-01…10` | 已登记 |
| GAP-22 | 15/27 | `LS-01…10`、`T-14-28` | 已登记 |
| GAP-23 | 00/27 | 00 变更记录/owner 表 + 本章索引（26 §2.1） | 已登记 |
| GAP-24 | 23 | `MP-T*`、`MOD-T*`、`HK-T*`（可选、非 MUST） | 已登记 |

### 3.4 新章（19–25）→ 三组测试登记（每组 ≥3 类：正/反/边界）

| 新章 | 测试族（owner） | 正 / 反 / 边界组 | 基准 / 回归 | 现状 |
|---|---|---|---|---|
| 19 元素与网格物理 | `T-ELEM-01…26`（26 条） | 正 01–18；反 19–23；边界 24–26 | 9 项 `bench-elem-*` + `bench-step`（`environment_2b`）；7 种子 3271/135/136/4096/8191/12345/7 | `[未运行]`（原型 `weather-elem-bench` 见 §4，EV-P41–P45） |
| 20 内容数据大全 | `CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`、`T-20-01…12` | 12 条关键规则各触发/阻止/迟到失败（20 §11.2）；`T-20-*` 含反例/边界 | 内容档缩放 `bench --content c0/c1/c2`；`CN-PERF-*` | `[未运行]`（`content-schema` 部分 `[原型通过]`，EV-P29…P32） |
| 21 天气灾害与神话神力 | `T-WX-01…08`、`T-HZ-01…20`+A/D/L/P、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（81 条） | 每 `PowerId`/`HazardKind` 三组（触发/阻止/迟到失败）；不变量与回放 | `T-PF-01…08`；`hazard-run`/`faith-run`；种子 135/136/3271 + `HZ_SEED_BASE` | `[未运行]`（`weather-elem-bench` 原型，EV-P41–P45） |
| 22 宏观历史与涌现叙事 | `T-HS-01…40`（含 `05b`、`16a–l`） | 各条含正/反/边界；12 条故事模式正/反/边界夹具 | `bench_chronicle_compact` 等；S0–S4（`S-01…S-05`） | `[未运行]` |
| 23 多人联机与 Mod | `MP-T01…T24`、`MOD-T01…T32`、`HK-T01…T12`、`I-NET-1…9`、`I-HOOK-1…3` | 联机/Mod 各自三组；`net-loopback` | 不新增预算行；`C-04/GATE-15`（可选，非 MUST） | `[未运行]` |
| 24 LLM 叙述层 | `LLM-T01…T24`、`M-24-01…12` | `LLM-T01…T24` 含录制回放/`test_mode`/schema 违规/超时 fallback/预算熔断/并发 | `--llm-replay`；`no_llm_default_run`（可选，非 MUST） | `[未运行]` |
| 25 美术素材规格 | `ART-T01…T27`、`M-25-pos-01…05`、`M-25-neg-01…07`、`M-25-edge-01…07`、`M-25-baseline-01`、`M-25-fx-01…04`、`M-25-artgen-01…05`、`M-25-artqa-01…06`、`FX F1–F9`、`Q1–Q17` | 正 5 / 反 7 / 边界 7（25 §13.2）；`ART-T27` 全景符号契约（I-04 回填）；`artqa` Q17 = manifest↔files/动画帧数硬门（原型新增，25 §6.6 已并入） | `make art-check`/`make art`/`make art-accept`；`pack_atlas --report` | `[未运行]`（`pixelfx` EV-P33…P35、`render-demo` EV-P17…P24、`artqa-pipeline` EV-P71…P73 `[原型未迁移]`） |
| 11 UI / 16 里程碑 · 首小时教学（`fix-r2-d`） | `ONB-T01…ONB-T22`（`CONTENT_ONBOARDING_TUTORIAL.md` §9） | 12 步教学正/反/边界（跳过/重开/读档/六视口伪本地化）；`ONB-T17` 首小时全路径（`--play onboarding_full.ron`） | `wb_app --play onboarding_full.ron`；`first-minute`（OE-01）；`DA-06` | `[未运行]`（22 条全 `[未运行]`；详见 §2.2 与 ONB §9） |
| 11 UI / 16 里程碑 · 首小时体验 FHE（`apply-fhe-backfill`） | `FHE-T01…FHE-T20`（`FHE_ONBOARDING_SPEC.md` §4） | 正/反/边界：合法+非法操作反馈、读档续跑 `DA-06`、5 人走查、六视口无障碍；V0 子集 `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`，`FHE-T06/T13/T14/T17/T18/T19/T20` 标 `[V1]` | `wb_app --play onboarding_full.ron`、`wb_app --screenshot-script v0`、`wb_app --soak 600` | `[未运行]`（20 条全 `[未运行]`；详见 §2.2 与 `FHE_ONBOARDING_SPEC.md` §4） |
| 25 音频（`AUDIO_PLAN` 附录，`fix-r2-d`） | `AUD-T01…AUD-T24`（`AUDIO_PLAN.md` §7.1） | 静态/资产/响度/循环/并发/确定性/预算/许可/字幕/状态机/锁文件各类正/反/边界；默认 `--audio-null` 可无声运行 | `make audio-check`/`make audio-test`/`make audio-bench`；`wb_headless --audio-null` | `[未运行]`（数据层已测项 != 整机音频通过；资产/真后端未实现） |

## 4. 基准与性能用例

> 数字唯一权威：预算与分配 = `〔R0:C-04〕`（`PB-01…PB-10` 与 `STG-*`/`BUD-*`/`TIER-*`/`GATE-*`）；实测与口径 = `PERF_BUDGET.md` v1.2 与 `evidence-ledger.md` v1.3（EV-P01…P87）；执行 owner = 13 §8。**本章不复制第二套预算数字**，下表只给「用例 ID → 命令 → 判据（引行号）→ 现状」。1024² 默认档单步 P95 ≤4.00 ms / P99 ≤8 ms、常规 2.32 ms / 峰值 4.00 ms【代码事实】〔R0:C-04/STG-SUM、TIER-02〕；512² 峰值 2.00 ms、2048² 峰值 8.00 ms、压力档 P95 ≤12 ms（尽力）【代码事实】〔R0:C-04/TIER-01..04〕。

### 4.1 基准用例表（`PF-01…PF-17`）

| ID | 基准 / 用例 | 命令 | 判据（引 R0/13） | 现状 |
|---|---|---|---|---|
| PF-01 | 四档 × 内容档基准 | `wb_headless bench --profile all --content C0|C1|C2 --json` | `TIER-01…04`、`GATE-09`；3 次取 P95 中位并报波动 | `[未运行]` |
| PF-02 | 8 阶段预算分解 | `bench --profile default --json`（`phase_ms_p95`） | `STG-1…8`+`STG-PUB`：2a 0.30/0.60、2b 0.25/0.50、per 0.40/0.70、plan 0.50/0.80（4u 0.20/0.30 + 4p 0.30/0.50）、adj 0.15/0.25、move 0.25/0.40、cycle 0.20/0.30、event 0.10/0.15、pub 0.15/0.25 ms【代码事实】〔R0:C-04/§4.2〕 | `[未运行]` |
| PF-03 | 生成基准 | `wb_headless gen --seed 3271 --size 512,1024,2048 --threads 1,8`（与 13 §8.1 `gen` 子命令、§9 步骤 6 自洽） | `BUD-GEN`：1024² 串行 ≤300 ms / 8T ≤100 ms；512² ≤60/25；2048² ≤1200/450【代码事实】〔R0:C-04/BUD-GEN〕 | `[未运行]`；生成期 fBm 40.5 ms 为 EV-P13 原型，`[原型未迁移]` |
| PF-04 | 路径基准 | `wb_headless bench --path-bench` | `PATH-01` 固定工作量配额（256/64/384/512/2048/4096/8）；`path_ms_p95 ≤1.0 ms` 为峰值上限/硬守卫，常规 0.20–0.40 ms、规划内峰值子预算 0.50 ms；`GATE-08`、`DEG-03/04`【代码事实】〔R0:C-04/PATH-01〕 | `[未运行]`；原型 `path-bench`（`EV-P36–P40（path-bench）`，§4.2） |
| PF-05 | 元素/空气/热基准 | `wb_headless bench --profile default --json`（`phase_ms_p95` 的 2b 阶段分解 + `elem_active_cells`/`elem_backlog` 过程指标；专用 `--elem` 开关已在 13 §8.1/§8.2 登记（R-6/C-22）） | `STG-2B` 0.25/0.50 ms；活跃元素 ≤64k/tick、粗格 ≤16k/tick（`ENV-02`）；超限走 `elem_backlog`（`DEG-02`）【代码事实】〔R0:C-04/STG-2B、ENV-02〕 | `[未运行]`；原型 `weather-elem-bench`（`EV-P41–P45（weather-elem-bench）`，§4.2） |
| PF-06 | 天气/灾害基准 | `wb_headless bench --profile default --json`（`weather_cover_blocked`/`hazard_budget_exceeded` 过程指标 + 2a 阶段；专用 `--weather` 开关已在 13 §8.1/§8.2 登记（R-6/C-22）） | 天气子帽 ≤0.13 ms【设计】〔R0:C-04/ENV-01〕；2a 0.30/0.60；`weather_cover_blocked==0`、`hazard_budget_exceeded==0` | `[未运行]` |
| PF-07 | 内容档缩放基准 | `bench --content C0|C1|C2 --species 40|150|300 --rules 1000|5000|10000|20000`（10k = C2 基准抽检档；20k = 终验达标线；13 §8.1 O-13-10） | `PB-07a…c`；`rules_evaluated_per_tick` 随实际求值线性；`ai_evals_per_tick`；C2 基准 ≥10k、20k 达标线（M-01） | `[未运行]` |
| PF-08 | 热路径零分配 | debug `Counting` 分配器 + `bench --json` | `alloc_per_step.p95 == 0`；`GATE-07`（GAP-P11） | `[未运行]` |
| PF-09 | 内存分项 | `bench --mem-sample-ms` | `MEM-01…04` 稳态上限 512²≤192 MiB / 1024²≤512 MiB / 2048²≤1 GiB / 压力≤2 GiB；热层 16 B/格（1024²=16 MiB、2048²=64 MiB）【代码事实】〔R0:C-01/K-04〕；`GATE-10` | `[未运行]` |
| PF-10 | 存档体积 | `wb_headless bench --profile all --json`（`save_bytes` 字段 + 存档阶段；专用 `--save` 开关已在 13 §8.1/§8.2 登记（R-6/C-22）） | `MEM-06` / `GATE-11`：512²≤2 / 1024²≤8 / 2048²≤32 / 压力≤64 MiB；以地形 18A 压缩为前提（GAP-P13） | `[未运行]`；原型 `save-bench`（`EV-P46–P49（save-bench）`，§4.2；不引数） |
| PF-11 | 渲染独立帧预算 | `wb_headless bench render --json`；`wb_app` 帧计时 | `RENDER-01…06` / `PB-10`：16.6 ms/帧 @60 FPS（集显 ≥30 FPS）；快照同步 ≤1.5 ms；UI ≤1 ms；纹理 low≤16 / medium≤64 / high≤128 MiB（M-03）；可见实体 ≤5,000、过绘 ≤2.5×（high ≤10×，T-04） | `[未运行]`；render-demo EV-P17…P24 `[原型未迁移]` |
| PF-12 | 降级链触发 | `bench --json` + 遥测 | `DEG-01…07`：墙钟仅验收/降级触发与遥测；逻辑调度用固定工作量；不静默丢步（`deferred/backlog` 可见） | `[未运行]` |
| PF-13 | 倍率如实 | `wb_headless bench --speed 10|100 --wallclock 60` | `speed_achieved = committed/due`；`backlog_ticks` 可见；1×=10 tick/s、100 ms/tick【代码事实】〔R0:C-04/TIME-01〕 | `[未运行]` |
| PF-14 | 报告字段齐全 | `bench --json` + CI 校验 | `BenchReport` 字段见 13 §8.3；缺一视为无效报告，不得登记 EV-P | `[未运行]` |
| PF-15 | 回归门禁 | CI 对比上一已接受基线 | 13 §8.6：P95 退化 >10%、`alloc_per_step.p95` 0→非 0、`unknown_rate >5%`、`rules_evaluated_per_tick` 异常放大 → 失败；3 次取 P95 中位 | `[未运行]` |
| PF-16 | 原型迁移门 | `T-14-30` 扫描 | 每个原型引用有 fixture+test+差异说明，或标 `[原型未迁移]` 且未写入验收阈值（DR-06） | `[未运行]`（文档扫描可先行） |
| PF-17 | 微基准清单 | `bench_*` 微基准 | `bench_life_event_10k`、`bench_match_20x20`、`bench_price_200x8`、`bench_chronicle_compact`、`bench_lod_roundtrip`、`bench_rule_eval`、`bench_path_queue`、`bench_weather_cover`、`bench_elem_active`、`bench_sched_phase_group`（13 §8.1/§13.3） | `[未运行]` |

### 4.2 原型实测数字（仅量级参照，`[原型未迁移]`；不作验收阈值）

| 原型 / 数字 | 来源（EV-P） | 与蓝图预算的关系 | 说明 |
|---|---|---|---|
| CA 1024² 串行全量 1.79 ms/tick；2048² 7.74 ms/tick | EV-P01/P02【原型实测·开发机】 | 1024² 全图扫描禁止常态（`〔R0:C-04/§4.2.1〕`） | 简化 3 B/格规则，非生产 16 B 热层 |
| 脏块跳过 1024² 动态 0.408 ms；静止 2.1 µs；笔刷 0.080 ms；8T 全量 0.404 ms | EV-P03/P05 | 2a 常规 0.30 / 峰值 0.60 ms 的量级依据 | 活跃块占比须 ≤10% 触发阈值 |
| A* 短距 median 8.6 µs / 长距 381 µs；流场 256² 建场 1.96 ms | EV-P10/P11/P12 | 路径常规 0.20–0.40 ms、峰值子预算 0.50、上限 1.0 ms | 原型 `path-bench`（EV-P36–P40，`prototype-results.md`「path-bench 寻路原型」节）仅列名/量级，`[原型未迁移]` |
| RNG xoshiro256** 0.96 ns/个；PCG32 1.12 ns/个；fBm 40.5 ms | EV-P13 | 生成期预算 | — |
| 存档 10 万实体 5.34 MiB 编码 1.22 ms / 解码 1.38 ms；FNV-1a 5.52 ms | EV-P14 | 正式禁用 FNV-1a，用 CRC32/blake3 | 原型 `save-bench`（EV-P46–P49，`prototype-results-save.md`）仅列名/量级，`[原型未迁移]` |
| 调度 100 万条：全量 0.705 ms；相位分组 0.103 ms | EV-P15 | 分频分组存储依据 | — |
| render-demo：rt640 20k 实例化串行 P95 0.933 ms；Bevy 内置 Sprite 20k 最乐观 P95 21.19 ms（41.9 FPS，未达 B4） | EV-P17/P23【原型实测·开发机】 | B4 20k 走自研 48 B 实例批或 LOD ≤2k–5k；`GATE-12` 待实测 | RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy |
| script-bench：Rhai 16.17 µs/次；wasmi 0.418 µs；wasmtime 0.149 µs；N=4000/tick Rhai 73.50 ms、wasmi 1.474 ms | EV-P25/P26 | `wb_script` 保留不建；P3 条件预留 ≤0.4 ms（M-05） | 不进 13/23 主线预算 |
| content-schema：53 生物/29 规则 0 error；1,000 生物/20,000 规则总 372.6 ms；随机查询 44.6 µs | EV-P29…P32 | 内容加载/查询量级；规则求值 0.35–0.7 ms/tick 仍 `[设计估算]` | 生产 L3 仍 `[未运行]` |
| pixelfx：244 特效/21 类 244 pass / 0 fail / 4 warn；原始精灵表 ≈2.94 GB | EV-P33…P35 | 全屏特效走 WGSL、不入库（PF-17；13 §13.3） | — |
| artqa-pipeline：4,060 帧全链路 生成 68.9 ms / PNG 190.2 ms / artqa 107.4 ms / skyline@2048 87.0 ms（端到端 471.0 ms）；2048² 1 页 47.5% 16 MiB；1024² 3 页 12 MiB ≤ low 16；4096² 1 页 11.9%；300 帧 CI 446.6 ms；17/17 坏夹具检出；Q17 原型新增 | EV-P71–P73【原型实测·开发机】 | 素材/图集管线量级；`tools/artqa` 生产版仍 `[未运行]` | Node v24；`prototype/artqa-pipeline/`；`[原型未迁移]`（25 §6.6/§13.4 `Q1–Q17`） |
| render-ext：B5 48 B `WbInstance` 20k GPU P95 0.188 ms（串行 2.239）；B8 640×360 全场景 GPU 0.281 / 串行 P95 2.027 ms、5k 1.073 ms、DX12 2.347 ms、WARP 381.5/410.4 ms、集显 `[未能验证]`；B11 光照 0.009 ms / 含 MRT +0.119 ms；B12 天气 0.009–0.010 ms；B16 UI 500 标签 0.426 ms（GPU 0.025 ms，位图 1 页 0.188 MiB）；B10 跨后端 FX 1.2141%（>0.5%）、WARP FX 6.9513%；U24 缩放 0.25×–8× GPU ≤0.12 ms、锚点吸附漂移 1.070 虚拟像素 | EV-P74–P78【原型实测·开发机】 | 渲染/截图容差分档（14 §7.2）、UI/光照/缩放预算量级；不构成 `ART-T*` 通过 | RTX 3060 Laptop·Vulkan；`[原型未迁移]`；真实 CJK 字体图集 `[待验证]` |
| EV-P36–P87 已登记原型（台账 v1.3 §7.2；`[原型未迁移]`）：`mini-sim-demo`(EV-P79–P81)、`path-bench`(EV-P36–P40)、`weather-elem-bench`(EV-P41–P45)、`save-bench`(EV-P46–P49)、`ai-bench`(EV-P50–P55)、`economy-bench`(EV-P56–P60)、`worldgen-bench`(EV-P61–P64)、`artqa-pipeline`(EV-P71–P73)、`render-demo` 扩展（render-ext：B5/B8–B12/B13–B16 + M-10 缩放，EV-P74–P78）、`lod-catchup-bench`(EV-P65–P67)、`net-loopback-bench`(EV-P68–P70)、`ecosystem-bench`(EV-P82–P84)、`multiscale-pyramid`(EV-P85–P87)（共 13 批） | EV-P36–P87 已登记（台账 v1.3 §7.2）；EV-P88+ 预留整机/空闲机复测 | **原型数字不得作验收阈值或「已通过」证据**（DR-06 `[原型未迁移]`）；本章仅列名/路径、不引数、不作阈值 | 结果见 `prototype-results.md` 对应节、`prototype-results-{save,weather-elem,ai,economy,worldgen,render-ext,lod,net}.md`、`prototype/artqa-pipeline/results/`、`prototype/ecosystem-bench/results/summary.txt`；其中 `weather-elem-bench` 2b 预算不达标、`path-bench` PathQueue 固定工作量超预算的定性结论见 O-26-08（待 R0 重裁） |

> 原型总口径：i7-12700H（14 核/20 线程）/ 15.8 GiB / Win11 10.0.26100；`rustc 1.100.1`、release（`lto=thin`、`codegen-units=1`，个别原型 `lto=false`）；3 次取中位；约 50% 背景负载（部分 `[波动]`）。任何引用须带 fixture/配置/主机/差异说明或 `[原型未迁移]`（DR-06；14 §1.4）。

## 5. 截图回归矩阵

- **矩阵口径**（14 §7、10 §13.2 `ART-T10`、25 §13.4）：**4 时段（白昼/黄昏/夜晚/黎明）× 3 缩放（3.5 / 14 / 48 px/格）× 6 视口（1920×1080、1440×900、1024×600、768×1024、390×844、320×568）= 72 张**；另加夜灯、春季、雨天（及 high 档冬季雪盖/夜雨/雷暴闪白/浓雾）各 1 张与 7 种图层切换截图（地形、温度、湿度、资源、疆域、威胁、物种分布）。 [依据: 14 §7]
- **固定条件**：固定种子 65537 / 1024²（跨平台像素一致性）、固定 tick、固定相机位置与缩放、固定画质档、关闭动画随机相位、固定 `display_time`、固定渲染 LOD 档（`set_lod_tier`；缩放集合 {3.5, 14, 48} 不在 4.0/16.0 **切换门槛**上，但 3.5 落在滞回带宽 [3.2, 4.0] 内、14 落在 [12.8, 16.0] 内，故截图/基准前必须 `set_lod_tier` 固定档位、不依赖历史缩放状态，`R10-SHOT-01`；与 10 §4/§9.3 一致）。 [依据: 14 §7；10 §4]
- **容差**（14 §7.2 分档表；`fix-r2-d` 并入 render-ext 实测；EV-P77）：**同机同 GPU 同后端同驱动同构建**逐像素一致（3 次独立进程 PNG 哈希相同）；**同 GPU 跨后端/驱动族跨版本**按 `(gpu_name, backend, driver_version)` 三维分目录比较——scene+lighting 每通道 ≤2、超阈值像素 ≤0.5%、MAD ≤2/255、maxΔE76 ≤4；**含程序化 FX 的帧**每通道 ≤4、超阈值像素 ≤2%、MAD ≤1/255、maxΔE76 ≤8（或 FX pass 排除逐像素门禁仅做统计）；**跨 GPU 厂商**沿用 scene+lighting 档 + ΔE76 诊断（`[未能验证]` 无第二硬件）；**软件渲染** `software_renderer: true` 写入 `software/` 单列、仅 scene+lighting 放宽到每通道 ≤1、含 FX 不做逐像素门禁。差异像素 = 任一 RGB 通道差 > 通道阈值、忽略 alpha；变化像素 ≤0.5%（旧单值口径仅保留给 scene+lighting 档）。 [依据: 14 §7.2；EV-P77]
- **提交级子集**：6 张（一时段 × 一缩放 × 六视口）进每次提交 CI；72 张全矩阵 nightly；发布前 V4 全量（16 §2.4 V4）。 [依据: 14 §7]
- **附加断言**：图层切换/渲染 LOD 切换/画质档切换前后 `world_hash` 不变（`T-14-17`、`AR-20`）；`palette_lint` 64 色唯一；图集无重叠、gutter ≥2；图标 128/128 覆盖（扩展后随注册表并集）；`display_count_equals_roster`（画面数=名册数）。
- **完整 72 格索引**（时段 × 缩放 × 视口 × 文件名模板 × 驱动族目录 × 基线更新流程）见 fusion-notes §4；现状全部 `[未运行]`（`render-demo` selftest 7/7 仅证明像素管线/RT/排序/光照量级，`[原型未迁移]`，不构成 `ART-T10` 通过证据）。

## 6. 内容门禁用例（L1 / L2 / L3）

- **策略 owner**：14 §9（三层门禁 + 内容量产质量门）；**schema/诊断 owner**：20 §8/§11/§14；**用例登记 owner**：26（本节 + FN §2.10）。执行入口：`wb_data --validate --lint --stats --coverage`、`wb_headless validate-content --content C0|C1|C2 --lint`、`wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`。

| ID | 门 | 断言（摘要） | 对应 20 章 ID | 现状 |
|---|---|---|---|---|
| CN-01 | L1 Schema | RON 可解析；必填字段；枚举合法；`deny_unknown_fields`；类型/范围；错误带 `file:line:col` 且一次报全 | `CN-L1-01…04` | `[未运行]`（原型 `content-schema` 部分 `[原型通过]`，EV-P29…P32） |
| CN-02 | L1 内容规则 | `id` 唯一；`extends` 无环且父存在；patch 目标存在；变体名唯一；`stages.age` 单调覆盖 [0,1] | `CN-L1-01/02`；`INV-C01` | `[未运行]` |
| CN-03 | L2 引用完整性 | `diet.Prey`/`prey_of`/`habitat`/`drops`/`tame.item`/`loc`/`state_table`/ability/buff/trait id 全部可达；报告「谁引用了不存在的谁」 | `CN-L2-01…09`；`INV-C02` | `[未运行]` |
| CN-04 | L2 关系一致性 | `Hunt⇔diet`；`Pack`/`Symbiosis` 双向；`Domesticate` 要求 `tame`；营养级无环 ≤6 | `CN-L2-03/04`；`INV-C03` | `[未运行]` |
| CN-05 | L2 规则健康 | 规则 id 唯一；`on.Event` 已注册；`when`/`then` 引用存在；无恒真/恒假；`weight/priority/cooldown` 范围；`dead_rule` 检测 | `CN-L2-*`；`INV-C07` | `[未运行]` |
| CN-06 | L2 数值 Lint | 平衡区间、DPS/击杀击数/体速、`litter/gestation` 爆炸检测、本地化键缺失、变体权重和 ≤1 | `CN-L2-*` | `[未运行]` |
| CN-07 | L3 三组测试 | 每条 `Hunt/Fear/Myth` 关键关系附触发/阻止/迟到失败三组夹具 | `CN-L3-01…13`（12 条关键规则见 20 §11.2） | `[未运行]` |
| CN-08 | L3 模拟 smoke | `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns`：`balance_ok=true`、桶溢出=0、`closing==census`、无 panic；每年输出列 | `CN-SMOKE-01…03` | `[未运行]` |
| CN-09 | L3 规则覆盖 | 动物园沙盒（每群系一图 + 元素场）统计 `rule_hits[id]`；每条 Handwritten 规则至少触发一次或进白名单 `runtime_only` | `CN-L3-*`；20 §11.4 | `[未运行]` |
| CN-10 | L3 内容回归 | 新增/改名/删除物种后旧档可读（`migration.ron`）；新增物种不改变旧种子生态平衡（快照对比） | `CN-REL-01…03` | `[未运行]` |
| CN-11 | 未读字段审计 | 全量内容无未读字段（`serde_ignored`/`serde_path_to_error` 思路）；`data_hash` 覆盖字段值 | 20 §8.2；`CN-L1-*` | `[未运行]` |
| CN-12 | `data_hash` 稳定 | 同内容两次加载 `data_hash` 相同；改一字段即变；`content_hash` 分层（source/data/rule） | `CN-DA-01…04`；`INV-C08` | `[未运行]` |
| CN-13 | 批次门槛（M-01） | 首批 40 → 二批 ≥120 → 三批 300–500；可求值规则 20,000–50,000；C2 基准 ≥10k、20k 达标线 | `wb_data --stats --content-tier c2` | `[未运行]` |
| CN-14 | 可扩展性演练（R-24） | 新增 1 普通物种 ≤4 文件 / 0 行 Rust / ≤0.5 人日【推算】；1 规则 ≤2 文件 / ≤1 小时 [本稿推断，待验证]；1 建筑 ≤3 文件 / ≤1 人日 [本稿推断，待验证] | 01 §7.2；`R-24` | `[未运行]` |

> **内容门禁命令顺序**（20 §14.3、14 §9）：`validate` → `--lint` → `--smoke creature:<id>` → 三组测试 → `eco-run` 5,000–10,000 tick；退出码非 0 阻断合并。`CN-*` 与 20 章 `CN-L1/L2/L3-*` 为**别名层次**：`CN-01…14` 是跨章门级摘要，20 章细项为执行单元（FN §2.10 给出逐条映射）。原型 `content-schema` 的 79 error + 2 warning 负例（EV-P29）只作诊断格式参照，不作生产金样（生产金样由 20 章重定）。

## 7. 故障注入与混沌（FT-01…FT-16）

> 定义与注入方式 owner 14 §8；不变量 owner 各章。每条须绑定：注入点（阶段/tick）、被观察的不变量名、期望失败文本（含 `FirstDivergence` 或 `InvariantReport.details`）；`wb_headless fault --inject <name>` 可独立运行，`fault --all` 跑全集；`assert_fault_is_caught` 保证至少一条不变量能捕获它——**注入未被捕获说明断言无效，不得当作世界正确**（14 §8.1）。

| ID | 故障 | 注入方式 | 期望 | 断言 / 不变量（26 登记） | 现状 |
|---|---|---|---|---|---|
| FT-01 | 断桥 | 删除桥格并 bump 块 revision | 在途者原地保留货物，周期重试；恢复后回仓入账 | `SA-02` 物料账不变；无永久滞留地堆（或生成取回工单） | `[未运行]` |
| FT-02 | 满仓 | 把目的仓填到容量 | 交付被拒，货物留在车上或手里，原因可见 | `SA-02`；`accepted = min(...)`，账本平衡（`L02`） | `[未运行]` |
| FT-03 | 撤港 | 拆除码头 | 待靠岸船改泊或返航；船员有去处 | `SA-01` 船员 ID 不变；无幽灵乘员（`L06`） | `[未运行]` |
| FT-04 | 沉没 | 船只耐久置 0 | 货物清空并记损失；幸存者撤回出发地；失踪不推定死亡 | `SA-02` 记损失；死亡有档案（`L07`） | `[未运行]` |
| FT-05 | 死亡换槽 | 杀死一个具名个体后立刻出生一个 | 新个体拿新 ID；旧槽位复用且 generation +1 | `P3`/`T07`：旧 ID 查询返回 None（`T08`） | `[未运行]` |
| FT-06 | 重复回包 | 同一命令 seq 发送两次 | 只执行一次 | `DA-01`：世界哈希与发送一次相同（`Duplicate(seq)`，`L03`） | `[未运行]` |
| FT-07 | 中途读档 | 第 10,000 步保存并从副本续跑 | 期末与原世界逐字段一致 | `DA-06`：存档哈希相同（`L08`） | `[未运行]` |
| FT-08 | 损坏存档 | 翻转任一字节、截断、伪造长度 | 读档失败并指出偏移；当前世界与原档不被覆盖 | `DA-14`/`S3`：文件字节不变；进程不 panic | `[未运行]` |
| FT-09 | 预留泄漏 | 注入孤儿预留/重复占用 | 不变量报告违规并定位 | `reservation` 不变量失败；`SA-08` | `[未运行]` |
| FT-10 | LOD 提升丢身份 | 注入升档丢 ID | 守恒/身份不变量失败 | `identity`/聚合展开失败；`AR-12` `lod_expands_to_ids` | `[未运行]` |
| FT-11 | 流场过期/缓存缺键 | 注入缓存键缺项或过期流场 | 路径不变量/绕行断言失败 | `DA-07`；不产生非法步；`get_valid`/`validate_remaining` 失败 | `[未运行]` |
| FT-12 | RNG 计数器未入档 | 注入未入档的 salt 计数器 | 存读续跑哈希分歧被抓 | `DA-06`/`DA-01`：`replay`/双实例失败（C-09 已删计数器入档，此条守门） | `[未运行]` |
| FT-13 | 迭代中结构修改 | 注入阶段 3/4/6 增删实体 | `DeferredOps` 断言；不 panic | `〔R0:C-02/STAGE-01..08〕` 阶段边界规则 | `[未运行]` |
| FT-14 | 确定性破坏 | 注入乱序/浮点/`HashMap` 迭代 | 双实例/线程对照失败 | `DA-01`/`DA-04`；`GATE-14` 静态扫描 | `[未运行]` |
| FT-15 | 存档段缺失 | 删任一段（段 0–22） | 严格拒绝并报段名；不覆盖原档 | `S3`/`DA-14`：`LoadError` 具体错误；`.wbd`/日志 | `[未运行]` |
| FT-16 | 幽灵人口注入 | 旧代码写 `town.pop` 或一次死亡两次产粮 | 长跑守卫当场抓住并输出第一处分歧 | `SA-07` 幽灵人口守卫 9 项；`audit_violations > 0`；`T-14-25` | `[未运行]` |

- **混沌（L8）**：`wb_headless chaos --seed <s> --steps <n>`：随机命令流、随机地形编辑（拆桥/点火/筑墙/堵河）、随机死亡/出生、随机读档续跑、随机 LOD 切换、请求风暴；同种子两次终态 `world_hash` 相同（`T-14-19`）；只放 nightly 与发布前，不进提交级；失败保留失败前最近检查点、命令与完整种子，**不得提高容差**（14 §8.3）。
- **损坏存档 8 类**（12 §13.2：翻转 1 字节/截断/伪造段长/改 RLE run/重复 ID/悬空引用/高版本/缺段）与 FT-08/FT-15 互引；损坏档进 `quarantine`，原档字节不变、进程不 panic。 [依据: 14 §8]
- **提交级建议子集**（[设计估算]，14 O-14-10）：P0 的 `FT-01…08/14/15/16` 进提交级，其余 nightly；实测 `fault --all` 耗时后定稿。

## 8. 输出格式与目录约定

- **Schema owner**：`ScenarioFile`（14 §4.3）、`MetricsReport`/`TraceEvent`/`FirstDivergence`（14 §4.4/§2.3）为唯一真源；本章只引用并给出**样例与最小必填清单**（完整 JSON schema、字段表与样例见 fusion-notes §6）。**不另造第二套**。
- **目录约定**（项目根，R1 任务卡 §2.27 + 14 §4.4）：

```text
demos/                 # ScenarioFile（V0–V4、官方三入口、S0–S4、各 scenario 名）
cases/                 # 用例夹具（三组因果、T-WG/WX/H 数据驱动夹具）
fixtures/              # 固定种子/初始条件/编辑脚本/gen_golden.json/art_baseline
screenshots/           # 72 张截图矩阵 + 提交级子集 + 按 GPU 驱动族子目录
reports/bench/         # BenchReport JSON（含 host/toolchain/data_hash/content_tier/invariants）
reports/content/       # validate-content --report 输出（不得手写覆盖数字）
docs/evidence/         # demo 输出（trace.jsonl/events.jsonl/metrics.json/asserts.txt/manifest.json/screenshots/）
docs/evidence/screens/ # 官方入口三剧本与里程碑证据截图
docs/evidence/legacy/  # 前作历史对照脚本与数字（DR-08，不进构建链）
docs/coverage-map.md   # 01 MUST ↔ 用例 ID 映射（脚本生成）
```

- **四类产物**（`wb_headless scenario --out <dir>`）：`<out>/trace.jsonl`、`<out>/events.jsonl`、`<out>/metrics.json`、`<out>/screenshots/<name>_<tick>_<zoom>.png`；另附 `asserts.txt`、`manifest.json`。`trace.jsonl` 行字段：`tick, phase, seq, kind, actor, target, reason, candidates[], denied_reason, parent_event_id, cause_event_id`（`Fact` 与 `Narrative` 标志分离，只追加）。`FirstDivergence` 五项：`observer, tick, action, event, resource_delta`；阶段/部件级取证见 12 §10.3 `.wbd` 包（`meta.json` 字段 `tick/phase/part/entity/a_hash/b_hash`，另有 `world_id/seed/rule_hash/content_hash/build_hash/proto`；字段级差异见 `hash_reports.jsonl` 与 `replay --diff` 工具输出）。
- **`MetricsReport` 必填字段**（14 §4.4；缺一视为无效报告，不得登记 EV-P）：`schema_version, git_sha, data_hash, content_hash, rule_hash, seed, map, ticks, mode, content_tier, step_ms{p50,p95,p99,max}, throughput_sps, speed_requested, speed_achieved, peak_mib, save_bytes, host{renderer,gpu,cpu}, software_renderer, warmup, batch, threads, fixture_path, fixture_sha256, test_name`；过程指标 `process{ai_evals_per_tick, rules_evaluated_per_tick, path_requests_*, path_ms_p95, flow_fields_built, entities_by_tier{L0,L1,L2,L3}, active_chunks, spatial_rebuilds, deferred_evals, elem_active_cells, elem_backlog, weather_cover_blocked, hazard_budget_exceeded, alloc_per_step}`；`invariants{population, custody, species, nutrition, reservation, spatial, identity, details}`；`audit_violations`。所有数值字段扫描 `is_finite`（无 NaN/Inf）。
- **`HashCadence`（M-08-2）**：`StateHash` 为每 tick/每阶段可用的轻量增量哈希（`tick, world_hash/part_hash` 轻量摘要；周期 `StateHash` 每 50 tick 由 `HASH` 系统计算，`〔R0:C-02/SYS-0086〕`）；`world_hash` 为全图事实哈希（覆盖热层/已分配暖层/元素层/实体/事件事实，排除叙事/派生/诊断），**默认每 400 tick 或命令/存档/检查点驱动**（`HashCadence` 可配），**禁止每 50 tick 全图 `world_hash`**（未登记原型 `save-bench` 已实测全图 `world_hash` 成本高，`EV-P46–P49（save-bench）`、`[原型未迁移]`，不引数字；12 §13.3）。`world_hash` 不进 `narrative_log`（段 21）与 `external_inputs`（段 22）。

## 9. CI 入口与执行顺序

> 与 14 §11 完全一致，本章只列顺序与「何时跑什么」；所有时间预算为 `[设计估算]`（14 §11.1）。CI 用 GitHub Actions（矩阵 `windows-latest` + `ubuntu-latest`）；本地一键 `scripts/verify.ps1`（发布前，干净 checkout 可跑）。

| 顺序 | 阶段 | 命令（`wb_headless` 子命令） | 时机 | 阻断 | 对应门/用例 |
|---:|---|---|---|---|---|
| 1 | fmt/clippy | `cargo fmt --check`；`cargo clippy --workspace --all-targets -D warnings` | 每次提交 | 是 | — |
| 2 | 快测 | `cargo test --workspace`（L0/L0'/L1–L3，含 `T-WG-01` 尺寸断言、注册表覆盖） | 每次提交 | 是 | `DA-01`、`SA-06`、`T-WG-01` |
| 3 | 内容门 | `wb_headless validate-content --content C0 --lint` + 未读字段审计 | 每次提交 | 是 | `CN-01…CN-12` |
| 4 | 确定性快集 | `wb_headless replay --seed 3271 --ticks 2000 --compare-threads 1,8`；`replay --seed 135 --ticks 2000 --compare-batch 1,2,5`；双实例逐 tick 200 tick；阶段 checksum 子集 | 每次提交 | 是 | `DA-01/02/04/05/16` [依据: 14 §11] |
| 5 | 基准冒烟 | `wb_headless bench --profile small --ticks 2000 --json bench.json` + 字段校验（13 §8.3）+ `invariants` 四项 | 每次提交 | 退化 >10% | `PF-01/14/15` [依据: 14 §11] |
| 6 | 生成金值 | `wb_headless gen --seed 3271 --size 1024 --threads 1,8` 对比 `gen_golden.json` | 每次提交 | 是 | `T-WG-03`；`R-01` |
| 7 | 截图子集 | `wb_app --screenshot-script shots.toml`（6 张：一时段 × 一缩放 × 六视口） | 每次提交 | 是（附对比图） | `AR-10` [依据: 14 §11] |
| 8 | 笔记/数字戳 | `node scripts/verify-notes.cjs` + 数字口径戳检查（DR-04） | 每次提交 | 是 | `T-14-28` |
| 9 | 夜间 | L0 大样本、L4 全矩阵、L2 全量、`fault --all` + `chaos`、`longrun` 20,000×3 + 32,000 家谱、72 截图全矩阵、跨平台 L2 报告、`bench` 全档 | 每晚 | 通报；发布前必须绿 | `FT-01…16`、`SA-01…14`、`ST-08/09`、`AR-10`、`DA-10`、`PF-01` [依据: 14 §11] |
| 10 | 周/发布前 | S0–S4（40,000 tick）、1000 年（400,000 tick，若采纳）、压力档、`verify.ps1` 全量、手工走查 L7、`migrate_all_samples` | 每周/发布前 | 阻断发布 | `S-01…S-05`、`ST-06`、`EV-DEMO-01…05`、`OE-01…03`、`FHE-T01…T16`（V0 子集） [依据: 14 §11] |

- **`verify.ps1` 顺序**（14 §11.1）：fmt → clippy → test → validate-content → replay（threads/batch）→ longrun 20,000 → longrun 32,000 genealogy → `fault --all` → `scenario first-minute/first-accident/first-year` → `wb_app --screenshot-script` → `verify-notes`。 [依据: 14 §11]
- **门禁规则**（唯一来源 13 §8.6）：相对上一已接受基线 P95 退化 >10%、`alloc_per_step.p95` 由 0 变非 0、`unknown_rate >5%`、`rules_evaluated_per_tick` 异常放大 → CI 失败；必要退化须同提交附笔记；每档 3 次取 P95 中位并报波动（>10% 标「环境不稳定」）；环境记录 `git_sha`/`data_hash`/`content_hash`/`rule_hash`/CPU/GPU/RAM/OS/电源模式/线程数/`software_renderer`。 [依据: 14 §11]
- **CI 不跑**：原型（`prototype/`）与历史脚本（`docs/evidence/legacy/`）不进构建链（DR-08）；原型（EV-P01–P87，`[原型未迁移]`）不得写成已通过（14 §1.4；已登记 EV-P17…P35 的 render-demo/script-bench/content-schema/pixelfx 仍只作量级、`[原型未迁移]`）。

## 10. 失败诊断与复现

- **失败即输出**（14 §4.4/§2.3）：种子、首个分歧 tick/阶段/部件、`FirstDivergence` 五项、两份存档、完整命令；`replay --diff a.bin b.bin` 输出首个不同 tick/阶段/部件；保留失败前最近检查点；复现命令写进 `asserts.txt` 与 CI 日志；**不得「提高容差」了事**。
- **两级定位**：① 断言级 → `FirstDivergence{observer, tick, action, event, resource_delta}`（14 §2.3）；② 阶段/部件级 → 12 §10.3 `.wbd` 取证包（`meta.json` 的 `tick/phase/part/entity/a_hash/b_hash` + `a.state`/`b.state` + `hash_reports.jsonl`；字段级差异见 `hash_reports`/`diff` 工具输出）。
- **复现三件套**：固定种子（`wb_data/seeds.ron`）+ 命令序列（`demos/<name>.ron`，含 `scenario_salt` 与 `world_seed` 分离）+ 构建戳（`git_sha`/`data_hash`/`content_hash`/`rule_hash`）；`--threads 1` 与 `--batch 1` 可作最小复现；双实例 `--dual` 可在同进程复现确定性分歧。
- **回放校验**：`wb_headless replay --verify` 校验头部完整、段哈希、检查点 checksum、`data_hash` 一致（不一致直接拒绝并提示迁移，`DA-09`）、命令 seq 单调、`ops` 窗口在档内、`chunks_state`（`SimMode/last_tick`）存在；**在首个不匹配处停止并 dump 双方状态**（OpenFront 教训，12 §10.1/14 §5.4）。
- **长跑守卫**：每 400 tick 审计（`--audit-every 400`）：`roster alive == roster/rendered/ledger`、`town.pop` 派生且无直接写入者、四本账平衡、工单承接超 800 步未完成 = 0、死亡原因分布检查、存档中点与期末逐字段一致；`audit_violations == 0`（14 §3.4）。 [依据: 14 §4.4]
- **环境不稳定处理**：`[波动]` 项标注环境不稳定并复测三次取 P95 中位数；不得把不稳定样本当回归基线（13 §8.2）。
- **失败归因分类**（建议）：`fault_not_caught`（断言无效）/`determinism`（DA 族）/`conservation`（SA 族）/`content`（CN 族）/`perf_regression`（PF 族）/`harness`（夹具漂移，修夹具并记录原因，不改断言）/`unrun`（未运行）。

## 11. 调研依据

> 外置长表与全量索引：[26-Demo与逻辑验证用例集.fusion-notes.md](26-Demo与逻辑验证用例集.fusion-notes.md)（§1 编号映射全表；§2 用例总索引全量（含 21 章 81 条逐行）；§3 基准与 EV-P 表；§4 截图矩阵 72 格；§5 覆盖矩阵全表；§6 输出 JSON schema 与样例；§7 `ScenarioFile` RON 样例；§8 故障注入明细；§9 改动清单；§10 锚点抽检）。本章不重复各章理论，只登记与索引。 [依据: 14 §1.3]

| 项目 / 专题 / 研究稿 / 契约 | 结论（本章采纳/引用） | 落点本节 | 证据等级 |
|---|---|---|---|
| `DEMO_VALIDATION_PLAN.md`（26 种子，196 条登记：189 独立 + 6 EV-DEMO 聚合） | 采纳：T0–T9 分层别名、V1–V6 剧本（按 M-08-1 映射到 V0–V4）、196 条用例目录（编号不重编）、确定性套件、内容/平衡验证、`ScenarioFile`/`MetricsReport`/`TraceEvent`、门禁 M0–M6 与反例；**不采纳**其「以 V1–V6 为 26 章主编号」的建议（以 16 章 V0–V4 为准） | §1、§2、§3、§4、§8 | 种子文档（R1 收口） [依据: 14 §1.3] |
| `14-测试与验证策略.md` §1/§4/§5/§8/§9/§10/§11/§14 | 引用（owner）：分层 L0…L9、测试 ID 命名空间、种子集与场景库、`ScenarioFile`/`MetricsReport`/`TraceEvent`、确定性矩阵 D1–D11、故障注入 FT-01…FT-16、内容质量门、Demo V0–V4、CI/DoD、`T-14-01…31`/`M-14-01…13` | 全文 | 蓝图 R1 稿（owner） |
| `16-里程碑路线图.md` §1.4/§2.4/§4/§9 | 引用（owner）：`V0–V4` 定义（V0a/V0b）、`M0–M9/C1–C6/A1–A3` 里程碑、通用 DoD（10 条）、`T-MILE-01…09`、`M-16-01…09`、Demo 行挂接 | §1.2、§1.3、§1.5、§3.3 | 蓝图 R1 稿（owner） [依据: 14 §1.3] |
| `01-需求与约束.md` §2/§7/§8/§11 | 引用：W/P/H/C/E/PW/U/S/X 需求编号、`R-01…R-25`、demo 定义与三轮验证纪律、MUST 覆盖零缺口门禁 | §1.1、§3.1–§3.2 | 蓝图 R1 稿（owner） |
| `CONTRACTS-R0.md` v0.3.1（C-01/C-02/C-03/C-04、`GATE-01…15`、`PATH-01`、`SAVE-00..22`、`HASH-01`、`WHEEL-01`、`R0-OPEN-11`） | 引用：8 阶段 + `Publish`、SystemId 74 行、分频、段 0–22、预算两列（1024² 常规 2.32 / 峰值 4.00 ms）、`StateHash`/`world_hash`、门禁；不复制第二套数字 | §4、§8、§9 | 冻结契约（强制） [依据: 14 §1.3] |
| `CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、D-01…D-10、C-01…C-04、§F F-13…F-19） | 遵守：A-03 尺度换算、DR-04 数字戳、DR-06 原型迁移门、DR-07 证据等级、C-15 统一死亡入口、D-02 确定性分级、D-10 性能数字唯一来源 | §1.6、§4.2、§6、§7 | 裁决（强制） |
| `SHARED_CONTEXT.md` §9 M-01 / §10 M-07 / §11 M-08-1、M-08-2 / §12 M-09（T-31 保留、T-32 软件渲染不纳入发布矩阵）/ §13 M-10（观感与缩放）/ §14 M-11（多尺度方向性提案） | 采纳：M-01 内容规模口径（40→≥120→300–500；规则 20k–50k、C2 ≥10k、20k 达标线）；M-08-1 V 系列唯一编号 + 26 旧 V1–V6 映射；M-08-2 `StateHash` 每 tick/阶段 + `world_hash` 每 400 tick cadence；T-31 保留；M-10 连续缩放/锚点/像素完美（不改 V0–V4，截图固定档位按 `set_lod_tier`）；M-11 仅作方向性提案（多尺度 demo 用例列 O-26-15，不推翻 R0 冻结档） | §1.3、§1.4、§2.1、§3.2、§4.1、§5、§8、§14 | 主进程裁决（强制） [依据: 14 §1.3] |
| `evidence-ledger.md` v1.3（EV-01/02/04/05/18/24/25/26；EV-P01…EV-P87，EV-P88+ 预留整机复测）与 `PERF_BUDGET.md` v1.2 | 引用：前作现行基线只引 EV-05（V2 20,000 步 224/146/174 人）；V1 十年数标【旧构建·旧规则】；原型数字带 `[原型未迁移]` 与主机/配置；v1.3 登记 13 原型 52 行（EV-P36–P87）；未登记 EV-P88+ 仅列名不引数（`R0-OPEN-11`） | §1.6、§4.2 | 台账（六档戳） |
| `prototype-results.md` 及 `prototype-results-{save,weather-elem,ai,economy,worldgen,render-ext,lod,net,ecosystem,multiscale}.md`、`prototype/artqa-pipeline/` | 引用（量级/诚实）：sim-core EV-P01…P16；render-demo EV-P17…P24；script-bench EV-P25…P28；content-schema EV-P29…P32；pixelfx EV-P33…P35；EV-P36–P87 十三原型（path-bench/weather-elem/save/ai/economy/worldgen/lod/net/artqa-pipeline/render-ext/mini-sim/ecosystem/multiscale）已登记，§4.2 给量级行并标 `[原型未迁移]` | §1.6、§4.2 | 原型实测（`[原型未迁移]`） |
| 19–25 各章「验收与测试」节（19 §11/§14；20 §11/§14；21 §验收与测试 + FN §6；22 §11/§14；23 §8/§12；24 §9/§13；25 §10/§13） | 登记（不改号）：`T-ELEM-01…26`；`CN-L1/L2/L3-*` + `T-20-01…12`；21 章 81 条（`T-WX/T-HZ/T-PW/T-MY/T-CV/T-PF`）；`T-HS-01…40`；`MP-T*/MOD-T*/HK-T*`；`LLM-T01…T24`；`ART-T01…T27`/`M-25-*`/`Q1–Q17` | §2.1、§2.2、§3.4、FN §2 | 蓝图 R1 稿（owner） [依据: 14 §1.3] |
| 02–18 各章「验收与测试」节（03 §11；04 §验收；05 §8/§12；06 §8/§12；07 §16；08 §12/§17；09 §验收；10 §13；11 §12；12 §13；13 §13；15 §6；16 §9；17 §10；18 §9） | 登记（不改号）：`T-WG-*`/`T-ECO-*`/`T05-*`/`T01…T30`+`H-01…H-39`+`L01…L12`/`P-01…P27`/`R10-*`/`M-11-*`/`M-12-*`/`T-PERF-*`/`LS-*`/`T-MILE-01…09`/`T-REF-*`/`T-18-*` | §2.1、FN §2 | 蓝图 R1 稿（owner） |
| `CONTENT_ONBOARDING_TUTORIAL.md` v1.0（首小时/教学/帮助/快捷键/神力 tooltip）与 `AUDIO_PLAN.md` v1.0（音频方案/验收） | 登记（不改号；`fix-r2-d`）：`ONB-T01…ONB-T22`（首小时/教学/帮助/键位/toast）、`AUD-T01…AUD-T24`（音频验收）、`--play onboarding_full.ron`；落点 §1.1/§1.4/§2.1/§2.2/§3.4，均 `[未运行]` | §1.1、§1.4、§2.1、§2.2、§3.4 | 内容/音频设计稿（owner 11/16/25） |
| 项目证据（`13-widelands` 无头场景回归、`17-project-alice` 双实例逐 tick、`06-rim-rs` `--play`、`33-zhulu-rebuild` 零依赖测试运行器、`23-thrive` benchmark、`14-space-station-14`、`18-cataclysm-dda`） | 参考先例（经 14 §1.2/§5/§6 转引）：无头场景 + 随机隔离 homedir + 存档重启；双实例逐 tick + 每日 checksum；脚本化回放；契约测试；内置 benchmark | §9、§10 | 公开源码（经研究稿/14 转引） |
| `r2-early-review.md`、`r2-early-review-0026.md`、`volumes-review-round1.md` | 口径参考：§4.1 脚本化检查项（头信息/四节/锚点/戳/唯一 owner/C-GAP/MUST↔测试/跨章差异/字数/禁词/原型/链接/回执）；`r2-early-review-0026.md` 的 V-31/V-33/X-35/X-36/X-41/X-43/X-44/V-34/N-24 已在本轮就地修订（见 §13.3） | §13.3 | QA 审校记录 |
| `ext-research-civ-evolution-sim.md`（CE-01…CE-36，§7.2；X-CE） | 引用（候选，待主进程裁决/登记）：CE-26 守恒门禁测试族、CE-27 进程隔离/续跑/每回合摘要确定性测试族、CE-01 周期折叠等价夹具 + “大步幅 ≠ 精确逐步”已知偏差登记；候选名与断言见 14 §5.7，未占 26 编号 | §2.2、§11；14 §5.7 | 扩展调研（6 仓只读，`[待裁决]`；`synthesis/blueprint/ext-research-civ-evolution-sim.md:453-454`、§7.2 `synthesis/blueprint/ext-research-civ-evolution-sim.md:500-506`） |

> **主文件路径锚点**（N-24：可定位锚点，审计脚本校验）：`synthesis/blueprint/DEMO_VALIDATION_PLAN.md:19`（§0.2 编号归口）、`synthesis/blueprint/CONTRACTS-R0.md:625`（§4 `C-04` 预算总表）、`synthesis/blueprint/CONTRACTS-R0.md:943`（`R0-OPEN-11` 未登记原型）、`synthesis/blueprint/evidence-ledger.md:399`（§7.2 EV-P 登记表）、`synthesis/blueprint/SHARED_CONTEXT.md:147`（§13 M-10）、`synthesis/blueprint/prototype-results-SUMMARY.md:9`（mini-sim-demo 节）。 [依据: 14 §1.3]

## 12. 决策记录

| 编号 | 决定 | 被否方案及最强论据 | 重访触发条件 | 来源 |
|---|---|---|---|---|
| D-26-01 | 26 章主编号采用 16 章 `V0–V4`（M-08-1）；26 旧 `V1–V6` 只作历史别名 + 场景文件名（`v1_grid_ca` 等）保留；`EV-DEMO-01…05` 挂 V0–V4、`EV-DEMO-06` 挂 R-SA §6.4 六主题聚合（子项 `06a` 狼追鹿/人避险、`06b` 采集→入仓、`06c` 断桥绕行、`06d` 龙掠城、`06e` 三火种十年、`06f` 内容量产抽检）；R2 早期修订明确以本章映射为统一口径 | 被否：沿用 26 种子「以 V1–V6 为主编号、V0–V4 作别名」或「`EV-DEMO-01…06` ↔ 旧 V1–V6」。最强论据：种子 196 条目录与场景名已按 V1–V6 写好，迁移成本低。否决理由：16 章为里程碑 ID 唯一 owner（C-27/§1.4），M-08-1 已裁；两套主编号并存会重演 14 O-14-01。 | 16 章改号或 14/16 会签改以 26 种子编号（须同步 01 §8.2、14 §10.3、16 §1.4） | M-08-1；16 §1.4；14 D-14-04；r2-early-review-0026 X-37；O-26-01 [依据: 14 §1.3] |
| D-26-02 | V3 与 V4 采用「合并口径」：V3 = 性能压测 + 生态/天气/灾害回归；V4 = 美术/截图/跨平台/发布前一致性；两者都执行、不互相替代 | 被否：只按 16 §1.4 把 V3 写「性能压测」、V4 写「跨平台」。最强论据：与 16 字面一致、无歧义。否决理由：14 §10.2/01 §8.2 的 V3 含生态/天气/灾害回归、V4 含美术/截图；M-08-1 摘要即合并写法；若只执行一边会漏生态回归或美术验收。 | 14/16 会签统一 V3/V4 名称与交付物（写入 16 §1.4 与 14 §10.2） | M-08-1；16 §1.4；14 §10.2；O-26-02 |
| D-26-03 | 确定性测试按 M-08-2 分两级：`StateHash` 轻量增量每 tick/阶段可用（周期 `StateHash` 每 50 tick，`SYS-0086`）；全图 `world_hash` 默认每 400 tick 或命令/存档/检查点驱动（`HashCadence`），禁止每 50 tick 全图 `world_hash` | 被否：沿用旧稿「每 50 tick `world_hash` 比对」（`HASH` 系统默认周期）。最强论据：与 `C-02/SYS-0086` 字面一致、实现简单。否决理由：原型 `save-bench`（EV-P46–P49）实测全图 `world_hash` 23.22 ms（1024²/20k，不引数为阈值），每 50 tick 会造成帧尖峰；M-08-2 已裁分两级。 | 12 章 `HashCadence` 定稿或 `HASH` 系统周期修订（走 R0 变更）；性能实测显示全图哈希可 <2 ms 时 | M-08-2；12 §13.3；R0-OPEN-11；O-26-03 [依据: 14 §1.3] |
| D-26-04 | `SA-xx` 定义为 26 章「守恒四本账」横切用例族，与 R-SA 研究稿的 SA-39…SA-46 建议号无关（后者不作测试 ID） | 被否：不设 SA 族，把守恒并入 DA 或各章。最强论据：少一套前缀、避免与 R-SA 混淆。否决理由：任务卡 §2.27 要求必含 SA 子集；守恒断言跨 04/06/07/08/14，需独立编号便于覆盖矩阵引用。 | 14 §1.3 命名空间调整或 SA 前缀与既有族冲突 | 任务卡 §2.27；14 T-14-02；O-26-04 |
| D-26-05 | 输出文件名统一按 14 §4.4：`events.jsonl` 为规范名，`events.log` 仅别名；`asserts.txt` + `manifest.json` 为附产物；`screenshots/<name>_<tick>_<zoom>.png` | 被否：保留 26 种子的 `events.log` 与 `asserts.txt` 自由格式。最强论据：种子已写 `events.log`，兼容旧脚本。否决理由：14 D-14-10 已定规范名；两套文件名会让 `T-14-10` 断言分叉。 | 14 章改输出名或 CI 统一脚本要求别名（须保留兼容读取） | 14 D-14-10；O-14-03；O-26-05 [依据: 14 §1.3] |
| D-26-06 | 本章不复制 `ScenarioFile`/`MetricsReport`/`TraceEvent`/`FirstDivergence` 的字段定义，只引用 14 §4.3/§4.4 与 14 §2.3，并在 fusion-notes 给样例与最小必填清单 | 被否：在 26 章重列一份完整 schema 便于单页阅读。最强论据：剧本作者只看 26 即可写场景。否决理由：违反 C-07「类型只在一处定义」与 §1.11 自检⑥；schema 漂移是前作 L-12 教训。 | 14 章 schema 迁移或拆分到 27 索引 | 任务卡 §2.27；14 §4.3/§4.4；C-07 |
| D-26-07 | 覆盖矩阵以「三张清单为零」为门禁（01 MUST / GAP / 新章三组测试），不设覆盖率百分比；`docs/coverage-map.md` 脚本生成 | 被否：设 80% 用例覆盖率门槛。最强论据：量化直观、易汇报。否决理由：L-11「测试数量 ≠ 行为正确」；14 D-14-12 已裁。 | 三张清单稳定后重新评估覆盖率指标 | 14 D-14-12；L-11；§3 [依据: 14 §1.3] |
| D-26-08 | 基准表只引 13 §1.3/`PB-*`/`〔R0:C-04〕` 与 EV-P，已登记原型数字单列 §4.2 并标 `[原型未迁移]`；未登记原型（`EV-P88+`；EV-P36–P87 已于 ledger v1.3 登记）**只列名与路径、不引数** | 被否：把原型实测数字直接填进验收阈值列。最强论据：已有可信实测、省复测成本。否决理由：DR-06 原型迁移门；`R0-OPEN-11` 明令未登记原型不得引用数字。 | 原型迁移到正式内核并获新 EV-P 行；`GATE-09` 激活 | DR-06；14 D-14-09；R0-OPEN-11；§4.2；r2-early-review-0026 V-31 |
| D-26-09 | 21 章 81 条用例以 `WX-xx` 族在 26 章全量登记（保留 `T-WX/T-HZ/T-PW/T-MY/T-CV/T-PF` 原号），并登记 `M-21-01…14` MUST 覆盖 | 被否：只登记 21 章摘要、不逐条展开。最强论据：减少重复维护。否决理由：任务卡要求「每章验收与测试节登记入 26」，21 章已落盘且有 81 条可索引；覆盖矩阵需逐条可回指。 | 21 章改号或拆族（须同步 26 FN §2.11 与覆盖矩阵） | 任务卡 §2.27；21 §验收与测试；主进程 2026-12-18 提示；§2.2 [依据: 14 §1.3] |
| D-26-10 | 故障注入按 14 §8 的 FT-01…FT-16 全量登记（不沿用种子只列 8 种的口径），并纳入混沌与 `assert_fault_is_caught` 自检 | 被否：只登记旧 8 种故障。最强论据：够用且便宜。否决理由：14 D-14-08 已扩为 16 条；8 种无法覆盖预留/身份/缓存/存档段等新增不变量。 | 试玩/线上发现新故障类 → 追加 FT-17+ 并登记 | 14 D-14-08；§7 [依据: 14 §1.3] |
| D-26-11 | 故事回归以 `S-01…S-05` 为 S0–S4 五段（owner 08/22/14），26 章扩展 `ST-06…ST-12`；`ignite_to_realm` 为唯一主场景，1000 年扩展放 nightly/weekly | 被否：把 1000 年放进提交级 CI 作为 V2 必过项。最强论据：直接证明长期稳定。否决理由：400,000 tick × 4 ms ≈ 26.7 分钟纯模拟预算【推算】[依据: 14 O-14-05；R-HL §5.2]，提交级不可行；O-14-05 未裁前保留 nightly/weekly 原口径。 | 主进程裁 1000 年替代口径或 CI 机时预算上调 | 14 §6/§10.2；O-14-05；O-26-06 |
| D-26-12 | 截图矩阵沿用 72 张口径（4 时段 × 3 缩放 × 6 视口），缩放取 3.5/14/48 px/格；提交级 6 张、nightly 全量；3.5/14 落在滞回带宽内，故截图前必须 `set_lod_tier` 固定渲染 LOD 档 | 被否：缩减为 4 时段 × 2 缩放 × 3 视口。最强论据：CI 时间短。否决理由：14 §7/01 U7/10 ART-T10 已冻结 72 张口径；六视口响应式是 01 U7 的验收方式。 | 14/10/25 会签调整截图矩阵或跨驱动族失败率 >20%；M-10 连续缩放基准（10/13 R2）定稿时复核 | 14 §7；10 §13.2；M-10；O-14-08；O-26-10；§5 [依据: 14 §1.3] |

## 13. 验收与测试

### 13.1 本章 MUST 验收（`M-26-01…M-26-12` ↔ `T-26-01…T-26-12`）

| 编号 | MUST 验收 | 测试 ID / 验收方式 | 状态 |
|---|---|---|---|
| M-26-01 | 统一骨架 + 头信息 5 字段 + 四节齐全；中文字数 ≥5,500（不含 fusion-notes）；无 emoji；UTF-8 无 BOM | `T-26-01`（文档脚本：`audit_blueprint.mjs --doc 26 --strict`） | 通过（本稿） [依据: 14 §1.3] |
| M-26-02 | V0–V4 五剧本各含命令、输入、期望、输出、通过判据、当前状态；`wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>` 命令名与 14 §10.1 一致；`EV-DEMO-xx` 仅作前缀 | `T-26-02`（脚本检查五卡字段 + grep 命令形状） | 文档通过；运行 `[未运行]` |
| M-26-03 | 26 旧 `V1–V6` → `V0–V4` 映射表齐全（M-08-1），每个旧编号有归口与场景名；`EV-DEMO-01…05` 与 V0–V4 一一对应、`EV-DEMO-06` 为六主题聚合（`06a…06f`）并写明映射（§1.2/§2.2） | `T-26-03`（脚本核对 6 行旧号 + 5 行新门 + EV-DEMO 映射） | 通过（R2 早期统一口径） |
| M-26-04 | 用例编号总表覆盖 `T/L`、`H-xx`、`WG-xx`、`WX-xx`、`CR-xx`、`SA-xx`、`AT-xx`/`M-xx`、`EV-DEMO-xx`、`S-xx`、`R-01…R-25`、`T-HS-01…40`、`M-25`/PF；固定字段十列齐全；`T-31` 保留 | `T-26-04`（脚本：族表 + FN 全量表列头；`T-31` 保留说明存在） | 通过（文档）；FN 全量见 §2 |
| M-26-05 | 必含子集齐全：DA（双实例逐 tick、阶段 checksum、LOD 切换、观察者一致性、`StateHash` 每 50 tick + `world_hash` 每 400 tick cadence）、SA（四本账）、PF（基准+阈值+content tier）、CN（L1/L2/L3）、ST（S0–S4）、AR（72 张矩阵）、FT（故障注入 16 条） | `T-26-05`（脚本：7 个子集各有 ≥1 表与编号范围） | 通过（文档） [依据: 14 §1.3] |
| M-26-06 | 覆盖矩阵：01 每条 MUST（W1–W6/P1–P5/H1–H7/C1–C7/E1–E7/PW1–PW6/U1–U7/S1–S6/X1–X7，X8 标非 MUST）→ ≥1 个用例 ID；GAP-01…24 → 验收用例；新章 19–25 → ≥3 组三组测试 | `T-26-06`（`T-14-20`/`T-14-22` 的 26 侧输入；脚本统计「MUST 无用例」= 0） | 通过（文档）；脚本待 R2 落 `docs/coverage-map.md` [依据: 14 §1.3] |
| M-26-07 | 基准用例表引 13 `bench_*` 与 EV-P，含**已登记**原型实测数字并标 `[原型未迁移]`；不写第二套预算数字；EV-P36–P87 的 13 原型只列名/路径与量级、不引作阈值 | `T-26-07`（grep：`PB-`/`〔R0:C-04〕` 引用；`[原型未迁移]`；EV-P36–P87 已登记原型标签；原型数字不作阈值；13 批均列名/路径） | 通过（R2 早期修订后复核；`fix-r2-d` §4.2 增 EV-P71–78 量级行） |
| M-26-08 | 21 章 81 条用例（`T-WX-01…08`、`T-HZ-01…20`+子族、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`）在 FN §2.11 逐行登记；`M-21-01…14` 在覆盖矩阵有落点 | `T-26-08`（脚本计数 81 行 + 14 条 M-21 引用） | 通过（文档）；全部 `[未运行]` |
| M-26-09 | 截图矩阵 4 时段 × 3 缩放 × 6 视口 = 72 张（FN §4 逐格）；故障注入 FT-01…FT-16 全量；输出 JSON schema 与 14 §4.4 一致（字段名逐字） | `T-26-09`（脚本核对 72 行、16 行、字段集相等） | 通过（文档） [依据: 14 §1.3] |
| M-26-10 | CI 入口顺序与 14 §11 一致；`verify.ps1` 顺序列出；失败诊断含 `FirstDivergence` 五项 + 12 §10.3 `.wbd` `meta.json`（`a_hash/b_hash`）+ 复现三件套 | `T-26-10`（脚本/人工比对 14 §11） | 通过（文档） |
| M-26-11 | 诚实性：正式用例全部 `[未运行]`；原型只标 `[原型通过]` + 路径 + `[原型未迁移]`；未登记 EV-P 的原型仅列名/路径、不引数；无「全部通过」无记录；不以用例数/通过率当证据；前作 V1 十年数标【旧构建·旧规则】；数据层已测项（`wb_render::audio`）不写成整机音频通过 | `T-26-11`（`T-14-31` 状态标签 lint + 人工抽检） | 通过（文档；R2 早期修订复核） |
| M-26-12 | 数字戳与锚点：新增数字带六档戳/`[原型未迁移]`/`[未运行]`/`[设计估算]`/`[依据: …]`；锚点 ≥10 条可定位（FN §10 + 主文件 §11 路径锚点 6 条）；无 `【未找到依据】` 当事实；无禁用表述 | `T-26-12`（`T-14-28` 数字戳扫描 + 锚点抽检 + `audit_blueprint.mjs --doc 26 --strict`） | 通过（见 §13.3） |

### 13.2 C / GAP 处置对照（本章 owner 范围）

| 编号 | 处置 | 落点 | 验收/说明 |
|---|---|---|---|
| **GAP-15** 内容量产质量门 | **已处置（登记侧）**：`CN-01…CN-14` 门级摘要 + 20 章 `CN-L1/L2/L3-*` 细项映射 + 内容档缩放/回归门禁 | §6、§3.3、FN §2.10 | `T-26-05/06`；`CN-01…CN-14`；`R-21/R-24` |
| **GAP-18** demo 验证与多轮迭代 | **已处置（登记侧）**：V0–V4 剧本卡、`EV-DEMO-01…06`、官方三入口 `OE-01…03`、绑定规则、三轮验证、反例清单、`ScenarioFile` 样例 | §1、§8、§9、FN §7 | `T-26-02/03/10`；`EV-DEMO-01…06`；`OE-01…03` |
| **GAP-13** 远区积分/观察者/LOD（测试侧） | 已登记：`DA-07/DA-08/DA-11`、`T-PERF-13…18`、`SA-07`、`observer_consistency_100t` | §2.2、§3.3、FN §2.16 | 形式化归 13 §4；未过 `DA-11` 不启用积分（D-02r） |
| **GAP-10** 健康/战争（用例侧） | 已登记：`H-01…H-13`、`T28`、`T-HZ-14/15`、`T-CV-01…06`、`FT-16` | §3.3、§2.1 | owner 06/08/21 |
| **GAP-11** 地图工具/编辑器（用例侧） | 已登记：`T-WG-13`、`v2_rehydro`、`R-01/R-02` | §3.3 | owner 03 §7 |
| **GAP-14** 美术标杆（用例侧） | 已登记：`AR-01…AR-23`、`ART-T01…T27`、`M-25-*`、`R-22`、`Q1–Q17` | §2.2、§3.4 | owner 10/11/25 |
| C-15 / C-16 / C-17 / C-19 | 遵守并引用：`DeathCause`/`kill` 唯一入口（`SA-06`、`T-WG-17`）；预算只引 13/R0（§4）；LOD 阈值只引 10 §4（`R10-LOD-01`）；抽象人口仅压力档（`R-04`、`AR-11`） | §2.2、§4、§6 | 不重定义 |
| M-08-1 / M-08-2 / M-10 / M-11 | 已落地：V 系列唯一编号 + 映射表 + `EV-DEMO` 统一映射；`StateHash`/`world_hash` 分级与 cadence；M-10 连续缩放不改 V0–V4（截图固定档位 `set_lod_tier`）；M-11 仅方向性提案（O-26-15，不推翻 R0 冻结档） | §1.2、§1.4、§5、§8、D-26-01/03/12 | `DA-16`、`T-26-03` |
| 任务卡禁止项 | ① 不重复抄各章理论（全文只登记/索引/引用）；② 不以「测试数」当覆盖（§3 三张清单为零）；③ 不写「全部通过」无运行记录（§1.6）；④ 不新增与 14 冲突的编号体系（`DA/SA/PF/CN/ST/AR/FT/OE/EV-DEMO` 为 26 横切，14 已列）；⑤ 不把 `[未运行]` 写成通过；⑥ 不遗漏 01 MUST 覆盖矩阵（§3.1–§3.2） | 全文 | 自检 10 项见 §13.3 |

### 13.3 自检 10 项（R1 任务书 §1.11）

1. 头信息块 5 行齐全（文档版本/最近修订/主责/上游/下游）— 通过（首 5 行；最近修订含 `2026-12-17 R1`）。
2. 四节齐全（§11 调研依据、§12 决策记录、§13 验收与测试、§14 开放问题 + 读完必须能回答）— 通过。
3. 每条 C/GAP 有处置或「不做 + 理由」— 通过（GAP-15/18 主责；GAP-10/11/13/14 登记；C-15/16/17/19 遵守；无「不做」需列）。
4. 新数字有六档/原型戳 + 锚点；13 原型（EV-P36–P87）已登记并只作量级/`[原型未迁移]`，EV-P88+ 未登记仅列名/路径不引数；无 `【未找到依据】` 当事实 — 通过（§4.2、§1.6、FN §3.3；`fix-r2-d` 补 EV-P71–78 行与 14 §7.2 容差分档）。
5. 锚点抽检 ≥10 条可定位 — 通过（FN §10 列 20 条 + 主文件 §11 路径锚点 6 条：`DEMO_VALIDATION_PLAN.md:19`、`CONTRACTS-R0.md:625/943`、`evidence-ledger.md:399`、`SHARED_CONTEXT.md:147`、`prototype-results-SUMMARY.md:9`）。 [依据: 14 §1.3]
6. 字段/枚举/常量只在 owner 章定义一次 — 通过（`ScenarioFile`/`MetricsReport`/`TraceEvent`/`FirstDivergence` 引 14；V0–V4 引 16；预算引 13/R0；`SystemId`/段号引 R0；用例断言引 owner 章；本章只定义横切用例 ID 与 `T-26-*`/`M-26-*`）。
7. 每条新增条款落到数据结构/伪代码/参数/测试至少一项 — 通过（§1 剧本卡/场景清单；§2 族表与字段；§3 覆盖矩阵；§4 基准表；§5 矩阵；§6 门表；§7 FT 表；§8 schema/目录；§9 CI 表；§10 诊断结构；FN 全量）。 [依据: 14 §1.3]
8. 每条 MUST 有测试 ID/验收方式 — 通过（`M-26-01…12` ↔ `T-26-01…12`；01 MUST 全覆盖 §3.1–§3.2）。
9. 旧决策保留、改名全章搜索替换 — 通过（旧 V1–V6 仅出现在 §1.3 映射表与场景名；`events.log` 仅作别名；旧 9 阶段/1024 桶/旧预算口径未出现；`Diverge{field,expected,actual}` 已改引 12 §10.3 `.wbd` `meta.json` 字段）。
10. 字数达到下限（≥5,500，不含 fusion-notes）— 通过（见回执 `words=`；中文字符统计）。 [依据: 14 §1.3]
11. **R2 早期修订记录（r2-early-review-0026，2026-12-18）**：V-31（未登记原型数字全部删除，改列名/路径 + `EV-P36–P87`；M-26-07 判据与判值改正）、V-33（FN `T-WG-17` `Ledger` 11 项→13 列）、X-35（`Diverge`→12 §10.3 `.wbd meta.json` `a_hash/b_hash`）、X-36（PF-03→`gen`；PF-05/06/10→13 现有 `--profile` 选项并注专用开关未登记；`--size` 写入 scenario 形状；场景名统一 `v1_first_power` 别名 `v1_demo`）、X-41（补 `T-MILE-09`/`P-25…P-27`；`DA-16…DA-20` 标 26 新增横切族）、X-43（滞回措辞改为「不在切换门槛、落在滞回带内，必须 `set_lod_tier`」）、X-44（补 6 个新原型批次共 12 批）、X-37（`EV-DEMO` 统一映射）、V-34（R0 v0.3→v0.3.1）、N-24（主文件补 6 条路径锚点）。
12. **R2 D 组修复记录（fix-r2-d，2026-12-18）**：D-T01（§1.1 `wb_app --play onboarding_full.ron`、§1.4 `onboarding_full` 场景、§2.1/§2.2/§3.4 登记 `ONB-T01…T22`）；D-U02（§2.1/§2.2/§3.4 登记 `AUD-T01…T24`，注明数据层已测 ≠ 整机通过）；D-A02/A07（`ART-T01…T27`、`Q1–Q17`）；D-T04（§5 容差改 14 §7.2 分档 + `T-14-SHOT-01…07` 行）；D-T06（PF-07 增 `10000` 基准抽检档）；D-A04/D-T03/D-T05/D-T07（§1.6/§4.2 回填 EV-P71–78 量级行、台账 v1.3、13 原型清单；§11/§13 同步）。

## 14. 开放问题

| 编号 | 问题 | 类型 | owner | 验证方式 / 关闭条件 |
|---|---|---|---|---|
| O-26-01 | `EV-DEMO-06` 口径：14 §10.1/§10.2、16 §1.4、01 X7 旧表述不一。**R2 早期统一口径（以本章为权威）**：`EV-DEMO-01…05` = V0–V4、`EV-DEMO-06` = R-SA §6.4 六主题聚合（子项 `06a` 狼追鹿/人避险、`06b` 采集→入仓、`06c` 断桥绕行、`06d` 龙掠城、`06e` 三火种十年、`06f` 内容量产抽检）；旧 `V1–V6` 仅作 26 §1.3 映射、不再绑 `EV-DEMO` | `[已裁·R2 早期统一口径]` | 14 / 16 / 01（主进程转交） | 14 §10.1 括号/§10.3 已按 26 口径改；16 §1.4/§2.4 已改；01 X7 待同步；同步后关闭 |
| O-26-02 | V3/V4 名称差异：16 §1.4 与 14 §10.2 已按 M-08-1 合并口径对齐（V3=性能/生态/灾害回归；V4=美术/截图/跨平台）；00 §5.4 已在 R2 早期修订补 V3 生态/天气/灾害回归；01 §8.2 待同步 | `[已裁·待 01 同步]` | 16 / 14 / 01 | 主进程转交 01 §8.2 改 V3 名并删 V4「性能」（D-26-02）；R2 审校核对一致 |
| O-26-03 | `HashCadence` 具体配置值（`StateHash` 每 tick 轻量、周期 50 tick、全图 `world_hash` 每 400 tick/命令驱动）需 12 章 owner 写入 §8/§13 并给 `HashCadence` 结构；`HASH` 系统默认周期 50 是否改为仅算 `StateHash` | **已关闭（2026-12-18 R2 A 组）**：12 §8 已落 `HashCadence` 结构与常量、§13.2 已加 `hash_cadence_config_valid`；`HASH` 周期 50 只算 `StateHash` | 12 | 12 章 R2 定稿 `HashCadence`；`DA-16` 断言；`T-PERF-*` 复核 |
| O-26-04 | `SA-xx` 前缀与 R-SA 研究稿 SA-39…SA-46 同字母不同义；是否改用 `CON-xx` 或在 27 章登记别名 | `[待裁决]` | 14 / 27 | 27 章术语/ID 台账登记；14 §1.3 命名空间注明「SA-xx 仅 26 横切族」；本章 FN §2.17 已声明 |
| O-26-05 | 输出文件名与目录细节：`events.jsonl` vs `events.log`、`asserts.txt` 格式、`screenshots/` 子目录（`<name>_<tick>_<zoom>.png` vs 驱动族子目录）需 14/26 最终写死 | `[待验证]` | 14 / 26 / 10 | 14 O-14-03/O-14-14 关闭；本章 §8 与 FN §6 跟随 |
| O-26-06 | 1000 年长跑（400,000 tick）的 CI 可行性/替代口径（「宏观倍速」未定义，不得擅设）；`O-14-05` 未关闭前保留 nightly/weekly 原口径 | `[待裁决]` | 16 / 主进程 | 主进程裁决；写入 16 §2.4 V2 与本章 §1.2/§9 |
| O-26-07 | 原型 EV-P 登记：原 12 批（ledger v1.3 已扩为 13 原型含 multiscale-pyramid；均已登记，原列名：`mini-sim-demo`、`path-bench`、`weather-elem-bench`、`save-bench`、`ai-bench`、`economy-bench`、`worldgen-bench`、`artqa-pipeline`、`render-ext`、`lod-catchup-bench`、`net-loopback-bench`、`ecosystem-bench`）待台账 owner 分配 EV-P36+ 并附 fixture/test/差异说明；`R0-OPEN-11` 未关闭前本章只列名不引数（`EV-P36–P87（已登记）`） | **已关闭 2026-12-18（R-6：ledger v1.3 已登记 EV-P36–P87；EV-P88+ 整机复测）** | 台账 owner / 13 | `evidence-ledger.md` §7.2 追加 EV-P 行（v1.3）；本章 §1.6/§4.2/FN §3.3 升级数字与 EV-P 号 |
| O-26-08 | 未登记原型的预算冲突（`weather-elem-bench` 2b 与 `path-bench` PathQueue 固定工作量配额实测超预算；具体数字见原型报告，登记 EV-P 前不引用）待 R0 v0.3.1 变更裁决；裁决前 `PF-04/PF-05` 判据只写 R0 现行行号，不写实测数字为阈值 | `[待裁决]` | 13 / 19 / 09 / 主进程 | R0 变更流程；`GATE-08`/`DEG-02` 更新；本章 §4.1 跟随 |
| O-26-09 | 故障注入 `fault --all` 耗时与提交级子集（建议 P0 的 FT-01…08/14/15/16 进提交级）；`chaos` 最小种子集/步数未定（O-14-10/O-14-12） | `[待验证]` | 14 / 26 | 实测耗时后定稿；写入本章 §7 与 14 §8.3 |
| O-26-10 | 截图缩放 3.5/14/48 px/格与 10 §4 滞回边界、16 px/格基线关系：3.5/14 不在 4.0/16.0 切换门槛上但落在滞回带宽 [3.2,4.0]/[12.8,16.0] 内，截图/基准前必须 `set_lod_tier` 固定档位；M-10 连续缩放（非整档跳变/锚点/像素完美）在 10/13 R2 对齐、本矩阵仍按固定档位；跨 GPU 驱动族样本不足（O-14-08）；`ART-T10` 跨机容差待 ≥3 驱动族复核 | `[待验证]` | 10 / 25 | 10 §13 `R10-SHOT-01` 与本章 `AR-10` 回填；驱动族采样后复核 |
| O-26-11 | 内容回归偏离阈值初值（人口 ±30%、物种存活 ±20%、价格波动 ±25%，`[设计初值]`）与 `[EV-R 待分配]`；`CN-*` 与 `CN-L1/L2/L3-*` 的最终映射由 20 章 R2 确认 | `[待验证]` | 20 / 14 / 26 | M2/M4 实测校准；20 章 R2 核对 FN §2.10 映射表 |
| O-26-12 | 21 章 81 条用例的 `WX-xx` 登记名与 `T-*` 原号并存：是否在 27 章建立 `WX-xx → T-WX/T-HZ/...` 别名表（本章 FN §2.11 保留原号） | `[待验证]` | 27 / 21 | 27 章术语/ID 台账登记别名；R2 审校核对无重号 |
| O-26-13 | `T-31` 保留（06 章下一可用 T 编号）与 `T-14-31`（14 章元测试）同数字不同族，易混淆；是否在 14 §1.3 增加「族前缀 + 两位序号」消歧说明 | `[待验证]` | 14 / 06 | 14 §1.3 补充说明；R2 审校核对测试 ID 唯一性脚本（`T-14-02`） |
| O-26-14 | `R-25`（联机/Mod/LLM 可选回归）不进 MUST 门禁，但 `EV-DEMO-06` 的「内容量产抽检」子项与 `CN-14`（R-24 可扩展性演练）存在重叠，需界定由谁执行 | `[待验证]` | 01 / 14 / 26 | 14/01 会签：`EV-DEMO-06f` 引用 `CN-14`/`R-24`，不重复定义（R2 早期已在 §1.2/§2.2 写明） |
| O-26-15 | M-11 多尺度世界/连续缩放方向性提案在 26 的落点：「多尺度 vs 单尺度 demo 用例」（如单尺度 1024² 与多尺度金字塔/流式层对照、不可见点积分一致性、缩放锚点/像素完美切换截图）；性质为方向性提案，不推翻 R0 冻结档。**I-04/I-06 裁决已回填（2026-12-18）**：多尺度/缩放一致性与时间轴回放/分支用例已在 §2.2 以 DA/AR 子族扩展登记（`DA-21…DA-24`/`AR-21…AR-22` 与 `DA-25…DA-28`/`AR-23`，全部 `[未运行]`），不新起 `MS-*` 族；P1 分支 `DA-28` 待 R0 v0.4 与 `prototype/time-machine-branch` 门控；I-06 P2 项（影片/相册/导览等）延后不登记 | `[已回填·待 FN 落表]` | 主进程 / 10 / 13 / 26 | FN 全量表补字段行并与 14 §5.6 会签；R3 复核命令形状（`DA-28` 随 R0 v0.4） |
| O-26-16 | ONB（首小时/教学）与 AUD（音频）验收登记：`ONB-T01…T22`、`AUD-T01…AUD-T24` 未入 26/14；`--play onboarding_full.ron` 未入 §1.1 | **已关闭（`fix-r2-d`，2026-12-18）**：§1.1/§1.4/§2.1/§2.2/§3.4 已登记 ONB-T 与 AUD-T，14 §1.3 同步；`ONB-T` 22 条与 `AUD-T` 24 条全部 `[未运行]`；`AUD-T` 数据层已测项不写成通过；11 §5.4.2 `icon_power_cancel_hazard` 与 11 §7.3 `P/I/T/F2` 已回填 | 11 / 14 / 16 / 25 / 26 | R3 复核 26 与 14 §1.3 / ONB §9 / AUDIO_PLAN §7.1 编号一致 |

## 读完必须能回答

- 26 章和 14 章的分工是什么？为什么 26 章不定义 `ScenarioFile`/`MetricsReport` 字段？
- `wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>` 的输入是什么？四类必出产物与两个附产物分别是什么？退出码 0 的充要条件是什么？
- V0–V4 各自的目标、种子/地图、通过判据与对应用例前缀是什么？V0a 与 V0b 的区别是什么？
- 26 章旧 V1–V6 分别归口到哪个 V 门？旧 `M0–M6` 验证门去哪里了？`EV-DEMO-xx` 是门号还是用例前缀？`EV-DEMO-01…05` 与 `EV-DEMO-06`（`06a…06f`）分别是什么？
- 「demo 通过 ↔ 文档更新」的绑定规则具体是什么？连续两次 V0b 不过怎么办？
- 确定性用例 DA 族包含哪些维度？`StateHash` 与 `world_hash` 的区别是什么？为什么不能每 50 tick 算一次全图 `world_hash`？ [依据: 14 §4.1]
- 守恒四本账（SA 族）是哪四本？物种账为什么只引 04 `Ledger::check` 13 列恒等式与 `kill` 唯一入口？
- 性能基准 PF 族引哪一行的预算数字？1024² 默认档常规/峰值与 512²/2048²/压力档的判据分别在哪？原型实测数字为什么不能当验收阈值？
- 内容门禁 L1/L2/L3 各查什么？`CN-01…14` 与 20 章 `CN-L1/L2/L3-*` 是什么关系？
- 故事回归 S0–S4 的时间窗口与必发事件是什么？1000 年扩展为什么只放 nightly/weekly？ [依据: 14 §4.1]
- 截图矩阵为什么是 72 张？三个缩放值为什么选 3.5/14/48 px/格？为什么 3.5/14 仍落在滞回带内、必须 `set_lod_tier`？跨机容差与驱动族目录规则是什么？ [依据: 14 §4.1]
- 故障注入 16 条分别注入什么？`assert_fault_is_caught` 失败说明什么？混沌与损坏存档 8 类如何与 FT-08/FT-15 互引？ [依据: 14 §4.1]
- 失败诊断的两级定位结构是什么？`FirstDivergence` 五项是什么？复现三件套是什么？
- 覆盖矩阵的「三张清单为零」是哪三张？为什么不用覆盖率百分比或用例条数当通过率？
- 当前哪些资产是 `[原型通过]`、哪些是 `[未运行]`、哪些原型 EV-P 已登记（13 原型 EV-P36–P87）／尚未登记（EV-P88+）且只列名不引数？
