# 26-Demo 与逻辑验证用例集（种子文档 · DEMO_VALIDATION_PLAN）

> 文档性质：R1 第 26 章融合与 R3 技术验证的**种子输入**，不是蓝图正文；供 `26-Demo与逻辑验证用例集.md` 直接取用与改写。
> 日期：2026-12-17。作者：Demo 与验证策略汇总子进程。
> 输入（只读）：`research-sim-ai-pathfinding-perf.md`（§5–§6，V1–V6、SA-39…46）、`research-worldgen-climate-gridphysics.md`（§6，T-WG-01…26/9 基准/7 回归种子）、`research-weather-disaster-powers.md`（§2.9/§3.14/§4.8/§5.8/§7.5，58 条显式用例）、`research-content-creature-rules.md`（§6.6 三层门禁、§7 性能）、`research-humans-labor-civ-economy.md`（§5 H-01…H-39、S0–S4）、`research-prior-lessons.md`（§2/§3/§6.4）、`art-baseline-research.md`（§6.1/§6.4，10 测试）、`prototype-results.md`、`synthesis/CONFLICT_ADJUDICATION.md`、`SHARED_CONTEXT.md`、`synthesis/themes/12-save-determinism-replay.md`（D1–D9/D12-08）、草案 `14-测试与验证策略.md`、`16-里程碑路线图.md`。
> 纪律：不编造运行结果；未运行一律标 `[未运行]`，原型只跑过的标 `[原型通过]` 并附路径；性能数字带来源戳，正式验收以 `evidence-ledger.md` 与 `PERF_BUDGET.md`（D-10 称待产出，EV-P）为唯一来源；`[设计初值]`/`[推断]` 不是实测。

---

## 0. 定位、口径与编号对齐

### 0.1 本章与 14 章的分工

- **14 章（测试与验证策略）**：定分层、编号规则、门禁原则、四本账、种子集、DoD。
- **26 章（本章）**：放**可运行剧本（V1–V6）与用例明细总索引 + 执行入口**，不重复各章理论；每个用例给出「来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 自动化/人工」。
- **16 章（里程碑）**：定里程碑与回退条件；26 章为每个门提供「最小通过集」和「不算通过的反例」。
- **各章「验收与测试」节**：保留各自领域编号（`T-WG-*`、`T-WX-*`、`T-HZ-*`、`T-PW-*`、`T-MY-*`、`T-PF-*`、`H-*`、`SA-*`），26 章只汇总不改号；新增横切编号 `DA-*`（确定性）、`CN-*`（内容门）、`AR-*`（美术/演出）、`FT-*`（故障注入）、`S-*`（故事回归）、`EV-DEMO-*`（demo）。

### 0.2 Demo 编号对齐（必须由 R1 统一）

本种子按任务要求使用 **V1–V6**（来自 `research-sim-ai-pathfinding-perf.md` §6.4）；而 R1 任务书（`R1_CHAPTER_BRIEFS.md` §2.27）、`research-prior-lessons.md` PL-12/PL-18 与草案 16 使用 **V0–V4**，草案 16 里程碑为 **M0–M14**。三套编号映射如下（R1 在 26 章开头必须放此表并声明以哪套为准；建议以 V1–V6 为 26 章剧本主编号，V0–V4 保留为「验收门别名」）：

| 本种子 Demo | 主题 | 对应 R1 任务书/16 的 V0–V4 | 对应草案 16 里程碑 | 对应门禁 |
|---|---|---|---|---|
| V1 | 网格/CA 原型基准 | （无，V0 前置） | M0 骨架 + `prototype/sim-core` | M0 |
| V2 | 世界生成确定性回放 | V0/V4（生成与跨平台部分） | M1 看得见的世界 | M1 |
| V3 | 生物规则/生态演替 smoke | V3 生态/火/灾害回归 | M6 生态（+M3 一条关系） | M2 |
| V4 | 个体一天/一生可追溯 | V0 垂直切片（first-minute/first-accident/first-year）+ V1 投放→观察→神力→存读档 | M2/M3/M4/M5 的最小闭环 | M3 |
| V5 | 聚落→经济→国家 1000 年规模 | V2 故事回归（S0–S4）+ V1 的聚落/国家部分 + V3 性能压测 | M9/M11/M12/M13 | M4 |
| V6 | 渲染像素/帧率基准 + 美术验收 | V4 美术/截图/性能+跨平台 | M14 打磨与发布 + M1 渲染 | M5 |
| （复跑） | 发布收口 | 全部 | M14 + 跨平台 | M6 |

### 0.3 状态诚实规则

每条 demo/用例的「现状」只能取：`[原型通过]`（附日志路径与构建/硬件）、`[未运行]`、`[实现后待跑]`、`[人工审看·未做]`。禁止写「全部通过」而无运行记录；禁止把 `[原型通过]` 写成正式内核通过（DR-06 原型迁移门：引用原型结论须附 fixture+test+差异说明，否则标 `[原型未迁移]`）；禁止把 `[设计估算]` 写成实测。

### 0.4 输入来源一览

| 来源 | 提供内容 | 本种子落点 |
|---|---|---|
| R-SA（sim-ai）§6 | 分层 L0/L0'/L8/L9、确定性扩展矩阵、demo V1–V6、内容量产质量门 | §1、§2、§4 |
| R-WG（worldgen）§6 | T-WG-01…26、9 基准、7 回归种子、CI 门禁 | §3.2、§4.1、§2.2 |
| R-WX（weather）§2.9/3.14/4.8/5.8/7.5 | 58 条显式用例（T-WX/HZ/PW/MY/PF） | §3.3 |
| R-CR（content）§6.6/§7 | 三层门禁、148 候选生物、规则覆盖、性能估算 | §5.1–5.2、§3.5 |
| R-HL（humans）§5 | H-01…H-39、S0–S4 故事回归、预算、诊断 | §3.4、§2.5 |
| R-PL（prior）§2/§3/§6.4 | L-01…L-18、K-01…K-16、PL-16…22 | §7 |
| ART-B §6.1/6.4 | 量化美术指标、10 条自动测试 | §2.6、§3.5 |
| prototype-results + run1–3 | sim-core 实测与校验项（11 单测全过） | §2.1、§4、§8.5 |
| 裁决/共享/专题 12 | A-01…03、D-01…10、D1–D9、D12-08、常量 | 全文关联列 |

---

## 1. 测试分层金字塔与工具链

### 1.1 分层总表（T0–T9；在草案 14 的 L1–L7 上扩展）

| 层 | 名称 | 目的 | 工具（Rust） | 入口 | 时机 | 耗时预算 | 失败意味着 |
|---|---|---|---|---|---|---|---|
| T0 | 单元 | 纯函数/数据结构：随机流、`Table`、`transfer`、`CellFields` 尺寸、A*、流场 | `cargo test` | `cargo test -p wb_core -p wb_data -p wb_sim` | 每次提交 | ≤60 s | 局部逻辑错 |
| T1 | 属性 | 句柄/世代、空间索引 vs 穷举、A* vs Dijkstra、流场 vs Dijkstra、`OrderKey` 全序、`stream()` 同键同值、`due()` 与逐 tick 等价、规则 `when` 无 panic | `proptest 1.12.0` | `cargo test -p wb_core -p wb_path -p wb_sim --features proptest` | 每次提交（小样本）+ 每晚（大样本） | 提交 ≤30 s；夜间 ≤10 min | 边界/算法错 |
| T2 | 快照 | RON 校验错误文本、事件日志片段、A* 路径、tick trace、存档头/段布局、`world_hash` 稳定值 | `insta 1.49.0`（`INSTA_UPDATE=no`） | `cargo test` | 每次提交 | ≤30 s | 输出意外变化（需显式 `cargo insta review`） |
| T3 | 确定性回归 | threads 1/8、batch 1/2/5、逐步、双实例逐 tick、阶段 checksum、LOD 切换顺序、存读续跑、`data_hash` 失配、跨平台 | `wb_headless replay` + `cargo test` | `wb_headless replay --verify` | 每次提交（快集）+ 每晚（长集）+ 跨平台 nightly | 提交 ≤3 min；夜间 ≤40 min | 确定性被破坏 |
| T4 | 场景集成 | 三组因果成对（触发/阻止/迟到失败）、场景库 13 条、官方三剧本、`FirstDivergence` | `cargo test --test causal_*` + `wb_headless scenario` | `wb_headless scenario <name>` | 每次提交（子集）+ 每晚（全量） | 提交 ≤2 min；全量 ≤20 min | 关系未接通或误触 |
| T5 | 故事回归 | S0–S4「火种→村落→国家」0→40,000 tick；1000 年扩展；80 年家谱；观察者一致性 | `wb_headless scenario --scenario ignite_to_realm` / `longrun` | `wb_headless longrun` | 每晚 + 发布前 | 40,000 tick ≤15 min（默认档预算外）；1000 年 weekly | 长期漂移、耦合断裂 |
| T6 | 内容校验 | Schema、引用完整性、关系一致性、规则健康、数值 lint、三组测试骨架、规则覆盖、未读字段 | `wb_data::validate()` + `wb_headless validate-content` | `cargo run -p wb_headless -- validate-content` | 每次提交 | ≤20 s | 内容配置错误 |
| T7 | 基准回归 | 微基准（criterion/divan）+ 整机 `wb_headless bench-*`；相对上一基线 P95 退化 >10% 失败 | `criterion 0.8.2`（正式）/`divan 0.1.21`（迭代）；可选 `iai-callgrind 0.16.2` | `wb_headless bench --json` | 每次提交（冒烟）+ 每晚（全档） | 冒烟 ≤2 min；全档 ≤60 min | 性能退化 |
| T8 | 混沌/故障注入 | 8 种故障 + 预留泄漏/流场过期/RNG 计数器未入档/迭代中结构修改/乱序/浮点/HashMap 迭代/存档段缺失/幽灵人口；随机命令流 | `wb_headless fault --all`、`chaos --seed --steps` | 同左 | 每晚 + 发布前 | ≤30 min | 未覆盖交互或崩溃 |
| T9 | 性能门禁 | 报告字段齐全、`alloc_per_step.p95==0`、`unknown_rate≤5%`、`rules_evaluated_per_tick` 不异常放大、倍率如实、`invariants` 四项为真 | CI 脚本 + `bench` JSON 校验 | `scripts/ci.ps1` | 每次提交（冒烟档）+ 每晚 | ≤1 min | 口径失守/不达标 |

**可选增强**：`miri`（仅 `wb_core`/`wb_path` 不安全代码，夜间）；`loom`（仅 `Arc<FlowField>` 发布式只读副本的并发模型，夜间，非阻塞）；`cargo llvm-cov` 只用于发现「整块没测过的模块」，不设百分比门槛（草案 14 §9）。

### 1.2 工具与版本口径

- 单元/集成：`cargo test`（Rust 1.100.1，`rust-toolchain.toml` 固定）；`cargo nextest` 可选但不作依赖。
- 属性：`proptest 1.12.0`；快照：`insta 1.49.0`，`.snap` 入仓，CI `INSTA_UPDATE=no`。
- 基准：`criterion 0.8.2` 正式；`divan 0.1.21` 迭代期；`iai-callgrind 0.16.2` Linux CI 可选指令计数（来自 ext-research-sim-foundations §1.2，经 R-SA §5.6 转引）。
- 参考先例：Widelands `regression_test.py`（无头场景 + 随机隔离 homedir + `--fail-on-errors` + 存档重启循环）；Project Alice `tests/determinism_tests.cpp`（双实例逐 tick + `fill_unsaved` 幂等 + 1826 天存读）；Thrive 双测试栈 + 游戏内 benchmark；`06-rim-rs` `--play` 脚本化回放；`33-zhulu-rebuild` 零依赖测试运行器。

### 1.3 CI 门禁与耗时预算

| 阶段 | 命令 | 时机 | 失败处理 | 预算 |
|---|---|---|---|---|
| fmt/clippy | `cargo fmt --check`；`cargo clippy --workspace --all-targets -D warnings` | 每次提交 | 阻断 | ≤2 min |
| 快测 | `cargo test --workspace`（T0–T2、T4 子集、T6 全量） | 每次提交 | 阻断 | ≤5 min |
| 内容门 | `validate-content --content C0` + `--lint` | 每次提交 | 阻断 | ≤30 s |
| 确定性快集 | `replay --seed 3271 --ticks 2000 --compare-threads 1,8`、`replay --seed 135 --ticks 2000 --compare-batch 1,2,5`、双实例逐 tick 200 tick | 每次提交 | 阻断 | ≤3 min |
| 基准冒烟 | `bench --profile small --ticks 2000 --json bench.json` + 报告字段校验 | 每次提交 | 退化 >10% 阻断 | ≤2 min |
| 截图子集 | 6 张（一时段 × 一缩放 × 六视口） | 每次提交 | 阻断并附对比图 | ≤2 min |
| 生成金值 | `gen --seed 3271 --size 1024 --threads 1,8` 对比 `gen_golden.json` | 每次提交 | 阻断 | ≤30 s |
| 笔记/数字戳 | `node scripts/verify-notes.cjs` + 数字口径戳检查 | 每次提交 | 阻断 | ≤10 s |
| 夜间 | T1 大样本、T3 全矩阵、T4 全量、T7 全档、T8 `fault --all` + chaos、longrun 20,000×3 + 32,000 家谱、72 截图全矩阵、跨平台 L2 报告 | 每晚 | 通报；发布前必须绿 | ≤4 h |
| 周/发布前 | S0–S4（40,000 tick）、1000 年（400,000 tick）长跑、压力档、`verify.ps1` 全量、手工走查 | 每周/发布前 | 阻断发布 | 数小时 |

**门禁规则**（R-SA §5.6 + 13 §12）：相对上一已接受基线，P95 退化 >10%、`alloc_per_step.p95` 由 0 变非 0、`unknown_rate` 超 5%、`rules_evaluated_per_tick` 异常放大 → CI 失败；确属必要的退化须同提交附笔记。环境记录：构建哈希、命令、CPU/GPU/RAM/OS/电源模式、线程数、软件渲染标记；每档三次取 P95 中位数并报波动（>10% 标「环境不稳定」）。

### 1.4 覆盖策略（两张清单为零，不用百分比）

1. 《01》每条 MUST 的「验收方式」列 → 至少一个可自动运行的用例 ID 或截图，映射表 `docs/coverage-map.md` 由脚本从 01 表格与测试名生成并校验（草案 14 §9）。
2. 每种关系（物种关系表、工单类型、政权状态转移、神力、规则）各有三组测试（触发/阻止/迟到失败），由 `wb_data` 注册表生成；新增一种关系而未加三组测试时 `cargo test` 直接失败（`every_relation_has_three_groups` 改为按**规则**而非按 9 万对）。
3. 每个 GAP → 验收用例：GAP-15 → CN-01…12；GAP-18 → V1–V6 + EV-DEMO-01…06；GAP-13 → DA-08/DA-11；GAP-02/04 → CN-08/CN-09。

---

## 2. Demo V1–V6 剧本

### 2.0 通用协议

- **命令形状**（与 14 章一致）：`wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>`；`ScenarioFile` 见 §8.2。
- **输入**：种子 + 地图尺寸/风格 + 初始条件 + 固定顺序的命令序列（`commands[]`）+ 断言文件 `assertions.ron`；测试与长跑不得临时换种子。
- **输出目录**（固定）：`trace.jsonl`（逐 tick 事件/意图/原因）、`events.log`、`metrics.json`（必填字段见 §8.2）、`screenshots/`（固定相机/时刻）、`asserts.txt`（逐条通过/失败与第一处分歧）、`manifest.json`（build/git_sha/data_hash/fixture_sha256/host）。
- **通过判据**：① 全部断言通过；② `metrics.json` 必填字段齐全且 `invariants` 四项为真；③ 截图与期望清单一致；④ 无 panic/NaN/死锁；⑤ 同种子 `--threads 1,8` 哈希相同；⑥ 不变量三处检查（debug 断言、长跑每 400 tick、基准末尾）均为真。
- **demo 规则**：每个 demo 一个可运行脚本；改架构/内容后必须重跑；demo 通过才允许更新里程碑状态；demo 输出进 `docs/evidence/`；原型结论引用必须带 fixture+test+差异说明或标 `[原型未迁移]`（DR-06）。
- **失败诊断**：`FirstDivergence { observer, tick, action, event, resource_delta }`（草案 14 §2.3）；`replay --diff a.bin b.bin` 输出首个不同 tick/阶段/字段；保留两份存档与完整种子，不得提高容差。

### 2.1 V1 网格/CA 原型基准（门 M0）

- **目标**：把 `prototype/sim-core` 的网格/CA 结论迁入正式内核（fixture+test+差异说明），证明确定性、守恒与吞吐量级；建立字段注册表尺寸断言。
- **场景设置**：地图 1024² 与 2048² 空图（沙/水混合初始格）；种子 7（小世界/因果）与 1024（2048² 活跃块，来自草案 14 种子表）；初始条件三态：① 动态期（静态铺沙/水后自然沉降）；② 稳态 + 顶部降雨（32 水 + 2 沙/tick）；③ 稳态 + 局部笔刷（33×33 区，实注入约 2–3.4 格/tick）；另加元素覆盖层用例（水+熔岩、酸+石、火+木）。
- **操作步骤**：`bench ca --size 1024,2048 --threads 1,2,4,8,20 --ticks 200`；`replay --compare-threads 1,8`；`replay --compare-batch 1,2,5`；`wb_headless scenario v1_ca_grid`；`cargo test -p wb_world`（T-WG-01/18–26）。
- **输入**：`demos/v1_ca_grid.ron`（初始格分布、笔刷命令序列、tick 窗口）、`fixtures/cell_fields_registry.ron`。
- **预期可观测结果**（原型对照值，来自 `prototype-results.md` 与 `results/run1.txt`，`[原型通过]`；仅作量级与等价性参照，不作正式验收阈值，正式金值由 M0 首跑入仓）：
  - 1024² 全量串行 CA 1.79 ms/tick（p95 2.71）；脏块跳过动态 0.41 ms（活跃块 161/1024）；静止 2.1 µs；局部笔刷 0.080 ms；顶部降雨 0.773 ms。
  - 2048² 全量串行 7.74 ms/tick（p95 11.19）；脏块跳过动态 0.98 ms；静止 8.1 µs；局部笔刷 0.124 ms；降雨 1.54 ms。
  - 并行全量（1024²/2048²）：2 线程 1.19/4.42 ms（1.60×）、4 线程 0.696/2.40 ms（2.77×/3.02×）、8 线程 0.404/1.38 ms（4.65×/5.25×）、20 线程 0.295/1.03 ms（6.38×/6.89×），全部与串行逐字节一致。
  - 守恒校验：1024² `SAND=10132 WATER=105817 OK`（hash `5e78a38d63f5e3cb`，666 tick）；2048² `SAND=20973 WATER=422529 OK`（hash `904b896de7e928d6`，1301 tick）；调度 B/B2/C/D 访问次数与最终状态逐字节一致（checksum `b72cb7484b3f1d7f`）。
  - 空间哈希 10 万点查询 1.0–1.1 µs（朴素 O(N²) 74×）、插入 32.9 ns/点、增删移 46.6 ns/op；A* 短距（8–32 格）median 8.6 µs、p95 27.8 µs、扩展 P50/P95 72/220；长距（约 150 格）median 381 µs、扩展中位 2525（944/1000 超 384）；流场 256² 建场 1.96 ms、回溯 0.5–0.8 µs。
  - RNG：PCG32 1.12 ns/u32、xoshiro256** 0.96 ns/u32、白噪声 0.9 ms、4 倍频 fBm 40.5 ms；存档 10 万实体 5.34 MiB：纯编码 1.22 ms/纯解码 1.38 ms（FNV-1a 校验另 5.52 ms，正式改用 CRC32/blake3）；调度 100 万条：全量 0.705 ms、相位分组 0.103 ms（6.3×）。
- **通过标准**：串行 == 并行 == 脏块跳过逐字节一致；守恒等式成立；`size_of::<CellFields>() == 16` 且 Hot 字段和 = 16；元素反应守恒（T-WG-19）；火不穿角（T-WG-20）；`alloc_per_step.p95 == 0`；正式内核 1024² 活跃块 ≤10% 时网格物理 ≤0.6 ms；`elem_backlog == 0`。
- **理论指标**：网格物理 1024² 0.5–0.6 ms、2048² 1.5 ms（`[设计初值]`，WG §4.10）；活跃元素 ≤64k、粗格场 ≤16k/tick；热层 16 B/格（1024²=16 MiB、2048²=64 MiB，A-01/D-01）；`cargo test --release` 11 项单测全过（原型）。
- **对应章节与验收门**：03/04/19/13/12/02；门 **M0**。
- **现状**：`[原型通过]`（`prototype/sim-core`，i7-12700H/20T·Win11，3 次运行取中位，run1–run3 全部校验 PASS；测试期间约 50% 背景负载，`[波动]` 项只按量级用）；正式内核 `[未运行]`。

### 2.2 V2 世界生成确定性回放（门 M1）

- **目标**：17 步生成管线可复现、可单测、可单独重跑；局部重算（`rehydro`）与气候/雨影正确；同种子跨线程/跨进程 `content_hash` 与 `world_hash` 一致。
- **场景设置**：主验收 1024² seed 3271 Watershed；512² seed 135 Continent；2048² seed 8191 Continent；生成矩阵 4 style × 种子 {0,111,3271}；退化路径 512² seed 12345 Atoll（无火山/高山/高原）；小图 512² seed 7 Watershed（边界/环面）；1024² seed 4096 Archipelago（岛链/礁/浅海）。初始条件：`WorldHeader { gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, data_hash, content_hash }`，`worldgen.ron` 默认参数。
- **操作步骤**：`wb_headless gen --seed 3271 --size 1024 --style watershed --threads 1,8`；`bench-gen --size 512,1024,2048 --threads 1,8`；`replay --verify`；`scenario v2_rehydro`（堵 Trunk 河 → 修桥）；`scenario climate-season`；`validate-content`（数据 lint）。
- **输入**：`demos/v2_worldgen.ron`（GenParams + 编辑脚本 + 断言）；`gen_golden.json`（金值）；`fixtures/edits_v2.ron`。
- **预期可观测结果**：
  - 1024² 串行 ≤300 ms、8 线程 ≤100 ms（512² ≤60/25 ms；2048² ≤1200/450 ms），`GenStats.ms_by_step` 输出 17 步耗时，每步与预算偏差 ≤50%（记录不硬卡）。
  - `content_hash`、`land_cells`、`river_cells`、`biome_cells` 命中 `gen_golden.json`；`GenStats` 跨线程逐字段相同。
  - 河流全部入海或 `LAKE_OUTLET`、无环；无孤立积水；陆地占比与 `land_target` 偏差 ≤3%；26 条生境规则 = 16 陆地 + 10 水体/冰，每个 `BiomeId` 可达，`biome_cells` 求和 = n。
  - 雨影：平地西侧抬 20 格山脊后东坡 `moist ≤ 西坡 − 40`，拆后 ±1 复原、`shadow` 归 0；拆 3 格缺口只影响缺口及下风带，扫描行数 ≤3。
  - 堵 Trunk 河成 `LAKE`，面积随上游 `flux` 单调增，小编辑同步 ≤2 ms；修桥后 `water/flow_dir/flags` 回原值 ±1；`rehydro` 溢出 24→48→96 时与全图重算逐格一致。
  - 粗格气候（256²）vs 全分辨率：`temp` 差 ≤2 °C、`moist` 差 ≤8 占 99% 格；`NPP` 非负且季节变化；抬升 100 m 降 35 °C（±1）。
  - 元素脚本 `elem-fire`、`elem-water-lava` 期望 JSON 命中；`world_hash` 跨线程/跨块序一致。
- **通过标准**：T-WG-01…16 全过；5 个无头脚本（`gen`、`rehydro`、`elem-fire`、`elem-water-lava`、`climate-season`）期望 JSON 命中；金值未变（改生成算法必须同改 `gen_version` 并在 PR 说明）；CI 门禁 6 条（WG §6.4）全绿；`--threads 1` vs `8` 哈希一致。
- **理论指标**：1024² 热层 16 MiB；生成期临时峰值约 20 MiB；`ClimateGrid` 256² 约 590 KiB；17 步预算合计约 160 ms（`[推断]`，留 ~140 ms 余量）。
- **对应章节与验收门**：03/04/19/12/13；门 **M1**。
- **现状**：`[未运行]`。

### 2.3 V3 生物规则/生态演替 smoke（门 M2）

- **目标**：C0 内容档（40 物种、约 1,000 条规则，对应草案现状）加载并通过 `validate()`；生态账本守恒、演替/火/留种、规则覆盖、性能与规模阀门可用。
- **场景设置**：512² seed 135 Continent，`--eco-run --ticks 10000 --no-towns`（25 年，草案 14 长跑口径）；512² seed 136 雷击火灾与灾后恢复（四镇，第 2000 步雷击）；动物园沙盒（每群系一图 + 元素场）统计 `rule_hits[id]`；1024² seed 3271 用于 `--creatures 4000 --rules` 压力抽检。初始条件：无城镇；C0 内容档；物种按 12 群系分布表投放；火/水/植被/物种账本开启。
- **操作步骤**：`wb_headless validate-content --content C0`；`wb_data --lint`；`wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`；`wb_headless --smoke creature:<id>`；`wb_headless bench --content C0 --creatures 4000 --rules --json`；`scenario v3_succession`。
- **输入**：`demos/v3_ecology.ron`（物种投放表、火/雷击命令序列、断言）；`fixtures/zoo_biomes/`。
- **预期可观测结果**：
  - `validate` 0 error（L1/L2 全过）；每条 Handwritten 规则至少 1 次 `rule_hits`，未触发规则列白名单 `runtime_only` 且为空或逐条有理由；每条 `Hunt/Fear/Myth` 关键关系三组测试齐全。
  - `balance_ok=true`、桶溢出 = 0、`closing == census`；每物种收支方程每 1,000 tick 核对为零；无物种爆炸或全灭（三种子 20,000 tick）；火烧尽林地后 ≥1 次留种恢复。
  - 无 NaN/panic/死锁；规则求值 `rules_evaluated_per_tick`、`ai_evals_per_tick`、`deferred_evals` 写入报告且在预算内；LOD2+ ≤2,500、LOD3 ≤24。
  - 每年输出列（草案 04 §11.2）：人口、物种数、植被量、火次数、恢复次数。
- **通过标准**：内容三层门禁（CN-01…12）通过；三组测试齐全；`eco-run` 10000 tick 无 panic；`Ledger` 11 项闭合且与 06 八类死亡映射完整（T-WG-17）；T-WG-19/24 等通过；性能估算与实测差距如实记录（不把 `[设计估算]` 当实测）。
- **理论指标**：规则求值优化后 0.35–0.7 ms/tick、P99 ≤1.5 ms（`[设计估算]`，CR §7.2）；朴素做法 15–35 ms/tick 禁止；`ai_evals_per_tick` 在 C0 档不超默认档 0.30 ms 子预算（R-SA §5.1）；每 400 tick 审计。
- **对应章节与验收门**：04/05/20/19/13/14；门 **M2**。
- **现状**：`[未运行]`（C0 内容与 `wb_data::validate()` 尚未实现，CR §10 列为下一步）。

### 2.4 V4 个体一天/一生可追溯（垂直切片门 M3）

- **目标**：垂直切片——一个具名个体的**一天**（`DAY_TICKS=240` tick，即 24 s 模拟时间）与**一生**（80 年 = 32,000 tick）可点开查全：需求 → 考虑项 → LifeEvent → Job → 事实 → 编年史；官方三剧本 `first-minute` / `first-accident` / `first-year` 通过；先于广度（PL-12/L-07）。
- **场景设置**：① 512² seed 7 小世界（一户/一聚落，可控，用于三组因果与 first-accident）；② 512² seed 135 80 年家谱（`longrun --ticks 32000 --genealogy`）；③ 1024² seed 3271 三处火种（S0 开局，3 处 × 3–6 户、约 24 成人、每户 2 年口粮）跑 400 tick 一天切片与 4,000 tick 十年冒烟。初始条件：S0 火种开局；无神力干预（`first-accident` 除外：放一条龙）；`--threads 1,8`。
- **操作步骤**：`wb_headless scenario first-minute|first-accident|first-year`；`longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400`；观察器 3 次点击定位出生/婚姻/迁居/死亡；暂停逐步；`scenario v4_life_day`（一天 240 tick）与 `scenario v4_life_span`。
- **输入**：`demos/v4_first_minute.ron`、`v4_first_accident.ron`、`v4_first_year.ron`、`v4_life_span.ron`；`assertions.ron`。
- **预期可观测结果**：
  - **一天（240 tick）**：每 tick 可查当前动作、理由、前二候选与首个被拒原因；需求 Q12 0→4096 单调、无浮点进裁决；迟滞（hunger 在 25–55 摆动 1000 tick 只切 Eat 一次）；LifeEvent 冷却/互斥/每角色每季 ≤1、`execute→record→notify`、失败不落史；`Fact` 当 tick 可见。
  - **一生（32,000 tick）**：每个活人可沿父母链追溯到开局始祖或一次有记录出生；无孤儿引用；死者 ID 仍在档案可查；继承总量守恒；婚配 7 约束；跨镇婚配有成婚事实与迁居原因；同一年龄段死亡分布无异常尖峰；内存不随年数线性膨胀（档案分页）。
  - **官方三剧本**：`first-minute`——镜头落河谷，能看清一户人劳动；缩小可见无人区、异地家庭、水域生物；截图入 `docs/evidence/screens/`。`first-accident`——放龙可辨认盘旋/休息/觅食/追逐/进食/离去 6 状态；暂停可查到「刺激来源→感知者→决定→目标→结果→失败理由→下一步」；山后的人继续干活；可复现「有人跑/有人观望/有人没察觉」。`first-year`——名字/亲属/死亡/共同经历可追溯；家庭分家/迁居；食物/仓库账平；某人一生可查。
  - **观察器**：`first_divergence` 输出五项；`display_count_equals_roster`、`lod_expands_to_ids`、`dead_person_observable`、`animation_phase_from_distance_not_slot`、`dragon_cross_own_width_under_2s` 通过。
- **通过标准**：H-01…H-13 全过；官方三剧本进 `verify`；三组因果（龙恐/狼鹿）齐全；`--threads 1,8` 哈希相同；观察器可解释第一处分歧；禁止私有构造器（除最小夹具外测试必须经 `World::new`）；无 `town.pop` 直接写入者。
- **理论指标**：默认档 06 分配 0.55 ms；`bench_life_event_10k` 摊薄 <0.3 ms/tick；`bench_lod_roundtrip` 人口/物品误差 0、事件误差 ≤1‰；`bench_match_20x20` <0.15 ms；80 年家谱内存有界（档案分页）。
- **对应章节与验收门**：05/06/07/16/22/10/14/01；门 **M3**（= R1 的 V0 垂直切片门）。
- **现状**：`[未运行]`。

### 2.5 V5 聚落→经济→国家 1000 年规模（门 M4）

- **目标**：05/06/07/08 耦合闭环在 100 年（S0–S4，40,000 tick）必过，并扩展到 **1000 年 = 400,000 tick** 规模，检验经济/政权/编年史/宏观 LOD/规模预算的长期稳定与确定性。
- **场景设置**：① 1024² seed 3271 三处合格地（主脚本 `ignite_to_realm`，`--ticks 40000 --scenario ignite_to_realm --dump metrics.json --asserts scenario_asserts.ron`）；② 512² seed 135/136 对照（三处火种十年 4,000 tick + 20,000 tick 长跑）；③ 2048² seed 8191 大档对照；④ 1000 年扩展：`--ticks 400000 --checkpoints 40000,80000,160000,240000,320000,400000 --save-at 200000 --audit-every 400`，默认档 2000 具名 + 20,000 统计群体（C1，铁律 2：统计群体可展开为成员 ID，默认统计只认具名个体）；⑤ 中途倍速 10×（`speed_requested=10`、`speed_achieved` 如实写）。初始条件：S0 3 处 × 3–6 户、约 24 成人、每户 2 年口粮；无干预；`--audit-every 400`。
- **操作步骤**：分阶段断言 S0–S4；每 40,000 tick 输出 `metrics.json`；半程读档续跑 vs 不读档对比 `world_hash`；`bench --tier default --content C1 --ticks 20000 --json`；`scenario v5_three_fates`（三火种十年）；`longrun --ticks 20000 --maps 512:135,512:136,512:3271 --audit-every 400 --save-at 10000 --compare-end`。
- **输入**：`demos/v5_ignite_to_realm.ron`、`scenario_asserts.ron`、`fixtures/s0_founders.ron`。
- **预期可观测结果（S0–S4 阶段断言，来自 R-HL §5.2）**：
  - S0 火种（第 0 年）：3 处 × 3–6 户；约 24 成人；每户 2 年口粮；人口守恒、每个 PersonId 可查、`FoundHousehold` = 户数、无 `Birth`；户数 9–18、食物 ≥2×年耗。
  - S1 立足（1–2 年，1–800 tick）：首次采集/狩猎/取水；首座房屋四阶段完工；首个仓；材料守恒、每座房 `work_done` 只增、无负库存、无饿死；完工房 ≥ 户数×0.6、人均粮 ≥3。
  - S2 村落（2–10 年，800–4,000 tick）：首婚、首生、首死；≥3 种 JobKind；首个工坊/配方；技能等级出现；每起死亡有 `LifeArchive`、出生有 `Birth`+母亲、婚配约束通过、`SeasonLabor` 生效；人口 +20%~+80%、技能 ≥1 者 ≥30%、饥荒 ≤1。
  - S3 集镇（10–40 年，4,000–16,000 tick）：第二聚落（迁居/拓荒）；首条贸易路线；首批科技；首个 `Faith`；首个 `Motion`；首份编年史年条；迁居出发瞬间母城 −n、在途 +n、总数不变；贸易守恒；价格随供需变动；议案有证据；2–4 聚落、贸易量 >0、价格波动 <±50%/周期、科技 ≥2。
  - S4 国家（40–100 年，16,000–40,000 tick）：首个 `Realm` 成立（六条件）；领袖/继承人；疆域 `Chunk.owner` 非零；与邻国建交/宣战/停战至少其一；至少一次灭亡或合并；I1–I10 全过、`RealmFell` 恰一条、幸存者 `SurvivorFate` 数 = 灭亡前成员数、编年史含 Permanent 条目；1–3 政权、领土 >0 格、战争 ≤2 次、人口 200–2,000。
  - **1000 年扩展**（`[设计初值，M4 实测校准]`，不得写成已达标）：每 40,000 tick 审计违规 0；永久编年史条目不丢、软上限 600/国生效；价格有界无 NaN；国库/物料/人口/文化权重守恒；人口不爆炸（≤默认档上限）且不完全灭绝（≥1 政权存活或灭亡已归档）；战争/瘟疫/灾害不产生无界链式；`speed_achieved` 如实；半程读档续跑逐字段一致；无 panic/NaN/死锁；`throughput_sps` 与 P50/P95/P99 写入报告。
- **通过标准**：S0–S4 全部 MUST 断言 + H-14…H-39 + T-PF-01…07 + 四本账 + 幽灵人口守卫 + 观察者一致性（一直观察 vs 从未观察摘要一致）+ 读档续跑逐字段一致；性能门禁（默认档 P95 ≤4 ms、P99 ≤8 ms、≥60 FPS、≤512 MiB）。
- **理论指标与耗时**：默认档 06/07/08 分配 0.55/0.45/0.40 ms；大档 P95 ≤8 ms/≤1 GiB；压力档 P95 ≤12 ms（尽力）/≤2 GiB；`bench_price_200x8` <0.08 ms、`bench_chronicle_compact` <2 ms/十年。耗时：400,000 tick × P95 4 ms ≈ 1,600 s ≈ 26.7 分钟纯模拟预算（默认档；无头墙钟与并行另计；1× 实时为 40,000 s ≈ 11.1 h），因此 1000 年放 nightly/weekly，不进提交级 CI。
- **对应章节与验收门**：06/07/08/21/22/12/13/14；门 **M4**。
- **现状**：`[未运行]`（前作对照只作历史：V2 20,000 步三图期末 224/146/174 人、存档 5.2–5.9 MB，`EV-05`；V1 十年数字标【旧构建】不得当基线）。

### 2.6 V6 渲染像素/帧率基准 + 美术验收（门 M5）

- **目标**：像素完美缩放与像素一致性、渲染预算、美术量化指标、72 张截图矩阵、演出诚实性（画面即名册）。
- **场景设置**：1024² seed 3271 世界 + 截图固定种子 65537（跨平台像素一致性）；固定 tick 4,000、固定相机位置/缩放、画质档「高」、关闭动画随机相位、固定渲染 LOD 档；矩阵 = 4 时段（白昼/黄昏/夜晚/黎明）× 3 缩放（3.5/14/48 px/格，建议值）× 6 视口（1920×1080、1440×900、1024×600、768×1024、390×844、320×568）= 72 张；另加夜灯、春季、雨天各 1 张与 7 种图层切换（地形、温度、湿度、资源、疆域、威胁、物种分布）。初始条件：参考渲染器 + 固定 GPU 驱动族基线目录。
- **操作步骤**：`wb_app --screenshot-script shots.toml --out screenshots/`；`wb_headless bench render --json`；`cargo test -p wb_render -p wb_data -p wb_app -- art`；`pack_atlas --report`；`palette_lint`（世界/UI 两作用域）；人工走查表（可玩/可点/可解释/响应式 + 验收五问）。
- **输入**：`demos/v6_shots.toml`、`fixtures/art_baseline/`、`anims.ron`、`species.ron`、`toolbar.ron`。
- **预期可观测结果**：
  - 同机同驱动逐像素一致；跨机每通道 ≤2 且差异像素 ≤0.5%；MAD ≤2/255；变化像素 ≤0.5%；避开滞回边界；静止对象帧不变、暂停冻结、水纹随显示时钟。
  - 调色板：世界素材不透明像素 ∈ P01–P64 100%；唯一色 64（当前去重后 63，ART-01 需补 1）；UI/特效/着色器独立调色板；描边 `#2a1a12` 1 px 无抗锯齿；每帧四边透明 ≥1 px（图标 ≥2 px）。
  - 图标：128/128 覆盖（物种/生境/资源/建筑注册表并集）；RGBA/轮廓/24 px 三哈希唯一；`icon_count_equals_registry`、`icons_distinct_at_24px` 通过；工具栏由注册表生成（不手写清单）。
  - 动画：帧数 = 修订后 10 §3.3 表；锚点帧间一致、脚底漂移 ≤1 屏幕像素（16 px/格）；`fight` 的 `hit` 帧与裁决 tick 100% 对齐（窗口 ≤1 tick）；步态相位 = `floor(dist/stride×6)`，静止 100 tick 不变，100 个随机速度下帧率 ∈[6,15] 或触发降帧；「走过自身画宽」≤2 s。
  - 图集：无重叠、gutter ≥2、anchor ∈ rect、帧名唯一、`anim ⊆ AnimState`；每页占用 ≥80%；过渡用 dual-grid（16 帧/生境=416）+ 水/岸/崖 blob 141 + 高频 24 ≈ 580 帧。
  - 渲染预算：draw call ≤40/30/20；过绘 地形 1×、精灵 ≤1.5×；纹理 ≤64/48/32 MiB；可见地形块 mesh ≤80；精灵实例 ≤6000/4000；快照同步 ≤1.5 ms；UI ≤1 ms；1080p 中端独显 ≥60 FPS、集显 ≥30；冷启动 ≤3 s。
  - 演出诚实性：`display_count_equals_roster`（近景 1:1、LOD 展开后相等、压力档标注）、`lod_expands_to_ids`、`dead_person_observable`、`action_pose_mapping`、`first_accident_perception_matrix` 通过；切换图层/渲染 LOD 不改模拟哈希。
- **通过标准**：ART-B §6.4 的 10 条自动测试全过 + 演出诚实性测试 + 72 张截图（提交级 6 张子集）+ 人工走查表；`palette_lint`/`atlas_pack_and_bounds`/`icon_*`/`screenshot_matrix` 进 CI；六视口响应式验收。
- **理论指标**：13 §7 渲染预算；1× 60 FPS；默认档内存 ≤512 MiB；截图差异阈值见上。
- **对应章节与验收门**：10/11/25/19/13/14/01；门 **M5**。
- **现状**：`[未运行]`；`prototype/render-demo/` 存在源码但 `prototype-results.md` 未回填结果，按 DR-06 标 `[原型未迁移]`。

### 2.7 Demo 汇总矩阵

| Demo | 主种子/地图 | 规模 | 必过用例族 | 门 | 提交级 CI | 耗时量级 |
|---|---|---|---|---|---|---|
| V1 网格/CA | 7、1024 / 1024²、2048² | 200–1301 tick | T-WG-01/18–26、DA-01…05、PF-CA | M0 | 冒烟 1024² | 分钟 |
| V2 世界生成 | 3271/1024²、135/512²、8191/2048²、0/111/4096/12345/7 | 单次生成 + rehydro | T-WG-01…16、DA-04/05/09 | M1 | 是（金值） | 分钟 |
| V3 生态 smoke | 135、136 / 512²；3271/1024² | 10,000–20,000 tick | CN-01…12、T-WG-17/19/24、H-14/16/20 | M2 | 子集（validate） | 分钟–小时 |
| V4 个体一天/一生 | 7、135、3271 | 240 / 4,000 / 32,000 tick | H-01…H-13、OE-01…03、AR-11…14 | M3 | 子集（三剧本短窗） | 分钟–小时 |
| V5 聚落→国家 1000 年 | 3271/1024²、135/136/512²、8191/2048² | 40,000 / 400,000 tick | H-14…H-39、S0–S4、T-PF-01…07、DA-06/08/11、FT-16 | M4 | 否（夜间/weekly） | 分钟–小时 |
| V6 渲染/美术 | 3271、65537 / 1024² | 固定 tick 4,000 | AR-01…16、T-PF-04/05、screenshot_matrix | M5 | 6 张子集 | 分钟 |
| M6 发布复跑 | 全部 | 全部 | V1–V6 全量 + FT-01…16 + 跨平台 L2 | M6 | 发布前 | 数小时 |
