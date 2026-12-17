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

---

## 3. 逻辑测试用例目录

### 3.1 字段说明与编号体系

- 列：`来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式`。
- **方式**：`自动` = 脚本化测试（`cargo test`/`wb_headless scenario`/CI 门禁可判定）；`自动+人工` = 自动断言 + 人工抽看截图/观察器；`人工` = 只能走查（可解释性/观感/验收五问），但必须留截图或记录。
- **优先级**：P0 = 阻断架构/确定性/发布；P1 = 影响规模与正确性；P2 = 打磨。
- **三组类别**：用例编号本身已隐含正例/反例/边界（R-WX 表有「组」列，本目录并入名称）；H-xx 用例的正/反/边界见 R-HL §5.1。
- 现有编号**不重排**；新增横切用例见 §3.5。

### 3.2 世界生成 / 气候 / 网格物理（来源：R-WG §6.1，T-WG-01…26）

| 来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-WG §6.1 | T-WG-01 | 注册表尺寸 | 编译期/单测 | `size_of::<CellFields>()==16`；Hot 字节和=16；无重复字段名；每个 Hot 字段 owner 合法 | A-01/D-01；03/04/19 | P0 | 自动 |
| R-WG §6.1 | T-WG-02 | 同种子跨线程哈希 | 1024²×4 style×种子 {0,111,3271}；threads 1 vs 8 | `content_hash` 相同；`GenStats` 逐字段相同 | C-02；03/12 | P0 | 自动 |
| R-WG §6.1 | T-WG-03 | 生成金值 | 1024² Watershed seed 3271 | `content_hash`、`land_cells`、`river_cells`、`biome_cells` 对比 `gen_golden.json` | WG §6.4；03 | P0 | 自动 |
| R-WG §6.1 | T-WG-04 | 河流连通/无环 | 每 style×3 种子 | 每个 RIVER 沿 `flow_dir` 高 3 位 ≤n 步到海或 `LAKE_OUTLET`；无环 | C-03；03 | P0 | 自动 |
| R-WG §6.1 | T-WG-05 | 无孤立积水 | 同上 | 每个 `water>0` 格要么连通海，要么属湖/塘且有 `LAKE_OUTLET` | C-03；03 | P0 | 自动 |
| R-WG §6.1 | T-WG-06 | `flow_dir` 等级与 `RiverClass` | 构造 flux 序列 | T=1833 时 flux 1832→None、1833→Creek、5499→Trunk、16497→Great、49491→Mega；`flux_est` 与 `1<<level` 一致 | C-03；03/04/09 | P1 | 自动 |
| R-WG §6.1 | T-WG-07 | 生境计数 | 统计 `biomes.ron` 规则 | 26 条 = 16 陆地 + 10 水体/冰；每个 `BiomeId` 至少 1 条可达；`biome_cells` 求和 = n | D-07；04 | P0 | 自动 |
| R-WG §6.1 | T-WG-08 | 陆地占比 | 4 style×5 种子 | 与 `land_target` 偏差 ≤3% | 03 | P1 | 自动 |
| R-WG §6.1 | T-WG-09 | 雨影形成/拆山 | 平地西侧抬 20 格山脊 | 东坡 `moist ≤ 西坡−40`；拆后 ±1 回到原值；`shadow` 归 0 | C-03；04 | P1 | 自动 |
| R-WG §6.1 | T-WG-10 | 雨影编辑局部性 | 山脊中段拆 3 格缺口 | 只有缺口及下风带变湿；扫描行数 ≤3；收敛步数 ≤W | C-03；04 | P1 | 自动 |
| R-WG §6.1 | T-WG-11 | 堵河成湖 | 1024² seed 3271 堵 Trunk 河 | 堵点上方形成 `LAKE`；面积随上游 flux 单调增；`hydro=true`；≤2 ms（小编辑） | 03 `rehydro` | P0 | 自动 |
| R-WG §6.1 | T-WG-12 | 修桥湖消 | 移除堵点 | 湖消失；`water/flow_dir/flags` 回原值（±1） | 03 `rehydro` | P0 | 自动 |
| R-WG §6.1 | T-WG-13 | `rehydro` 溢出升级 | 边界附近堵大河 | 半径自动 24→48→96；结果与全图重算逐格一致（同种子） | 03 §2.5 | P1 | 自动 |
| R-WG §6.1 | T-WG-14 | 粗格气候 vs 全分辨率 | 1024² seed 3271 | `temp` 差 ≤2 °C、`moist` 差 ≤8 占 99% 格；`NPP` 非负且季节变化 | 04 `ClimateGrid` | P1 | 自动 |
| R-WG §6.1 | T-WG-15 | 温度直减率 | 同一 (x,y) 抬升 100 m | `base_temp` 降 35 °C（±1）；`lapse_c_per_m` 唯一来源（改 RON 即生效） | 04 | P1 | 自动 |
| R-WG §6.1 | T-WG-16 | 确定性（裁决白名单） | 构造火蔓延/承载量/需求用例 | 所有裁决路径无 `f32`（代码审查+断言）；`world_hash` 不含派生缓存 | C-02/A-03；02/12 | P0 | 自动+人工 |
| R-WG §6.1 | T-WG-17 | `DeathCause`/账本 | 与 06 统一枚举 | 人类/动物死亡都走唯一 `kill`；`Ledger` 11 项与 06 八类映射完整 | C-15；04/06 | P0 | 自动 |
| R-WG §6.1 | T-WG-18 | 元素层确定性 | 同种子、打乱块遍历顺序/线程 | `world_hash` 相同；`ElemChunk` 逐字节相同 | A-02/D-02；19 | P0 | 自动 |
| R-WG §6.1 | T-WG-19 | 元素反应守恒 | 水+熔岩、酸+石、火+木 | 元素计数/质量账本守恒；`Steam`/`Stone` 数量符合反应表 | A-02；19 | P0 | 自动 |
| R-WG §6.1 | T-WG-20 | 火不穿角 | 两块山岩夹住的对角 | 斜角传播被 `corner_passable` 阻止 | 04 §4.3 | P1 | 自动 |
| R-WG §6.1 | T-WG-21 | 空气场零源稳态 | 无元素/无扰动 | 活跃块 0 时 `AirField` 保持背景风；压力/速度残差 <1 | 19 | P1 | 自动 |
| R-WG §6.1 | T-WG-22 | 热传导收敛 | 100 °C 与 0 °C 两格相邻 | 差值单调减小并趋于 0；无越界（i16 不溢出） | 19 | P1 | 自动 |
| R-WG §6.1 | T-WG-23 | 相变不重复处理 | 水→冰→水单 tick | 变类型后本 tick 不再 update/move；下一 tick 正常 | 19 | P1 | 自动 |
| R-WG §6.1 | T-WG-24 | 桥接唯一入口 | 元素酸溶解树 | 只经 `WorldMap::edit`；`revision` 增、`dirty` 置位、`EditLog` 有记录 | A-02；19/03 | P0 | 自动 |
| R-WG §6.1 | T-WG-25 | 存档往返 | 含元素/暖层/气候网格 | 读档后 `world_hash` 相同；`AirField` 由元素重建一致（容差 0） | D-02；12/19 | P0 | 自动 |
| R-WG §6.1 | T-WG-26 | 分频注册表 | 读取 13 §5 表 | 周期与 §3.9 一致；改周期入 `data_hash` | C-11；13 | P1 | 自动 |

**基准项（R-WG §6.2，`wb_headless bench-*`，9 项）**：`bench-gen`（512/1024/2048×1/8 线程×5 次；1024² ≤300/100 ms）；`bench-gen-steps`（每步偏差 ≤50% 记录）；`bench-step`（1024² 2000 具名+2 万统计，10×/25×，P95 ≤4 ms，grid physics ≤0.6 ms）；`bench-elem`（活跃元素 64k+粗格 16k，P95 ≤0.6 ms，`elem_backlog==0`）；`bench-elem-2048`（128k+32k，P95 ≤1.5 ms）；`bench-rehydro`（同步 ≤2 ms 半径 24；分帧 ≤20 tick）；`bench-sweep`（全图 ≤8 ms；单行 ≤0.05 ms）；`bench-climate-grid`（256² 重建+NPP ≤2 ms）；`bench-elem-mem`（1024² 10% 块分配 ≤0.5 MiB）。全部 `[未运行]`（正式内核），指标为 `[设计初值]`。

### 3.3 天气 / 灾害 / 神力 / 神话 / 性能确定性（来源：R-WX，58 条）

| 来源研究 | 编号 | 名称（组） | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-WX §2.9 | T-WX-01 | 季节分布（触发） | 种子 3271，1024²，各季跑 1 年 | 每季主天气符合 `season_odds`（冬雪>春雪；夏热浪/雷暴>冬）；同种子两次 `world_hash` 相同 | 21；12 | P0 | 自动 |
| R-WX §2.9 | T-WX-02 | 手动晴阻断（阻止） | 雷暴 storm=200 时 `weather.manual=true, kind=Clear` | 无自然雷击、无天气体生成；`WeatherChanged` 不出现 | 21 | P1 | 自动 |
| R-WX §2.9 | T-WX-03 | 雨扑灭（迟到） | 雨 precip=190 覆盖燃烧格 | 扑灭概率 ≈`0.5×precip/255`（±20%）；`moist` 立即 +40 再按 40t 增加 | 21/04 | P1 | 自动 |
| R-WX §2.9 | T-WX-04 | 热浪 vs 晴（触发） | 同草地 1 年对照 | 热浪下 `moist` 低 ≥30、火蔓延概率高 ≥1.5×、`veg` 净减少 | 21/04 | P1 | 自动 |
| R-WX §2.9 | T-WX-05 | 雪阻断引燃（阻止） | 雪位=2 的针叶林点火 | 引燃被阻断；雪融到 0 后恢复可点燃 | 21/04 | P1 | 自动 |
| R-WX §2.9 | T-WX-06 | 活跃/休眠一致（一致性） | 半块活跃半休眠 400 tick vs 全精算 | `moist` 差 ≤1、`snow` 相等；`world_hash` 与全程精算一致（或记录容差并说明） | D-02/D9；13 | P0 | 自动 |
| R-WX §2.9 | T-WX-07 | 去镜头依赖 | 同种子同命令，相机置地图两端 | 雷击落点、天气体坐标、`world_hash` 完全相同 | C-03/D9；21 | P0 | 自动 |
| R-WX §2.9 | T-WX-08 | 天气预算 | 1024²、24 天气体、2000 人、100× | 天气子项 P95 ≤0.13 ms；环境阶段 P95 ≤0.30 ms | 13；21 | P0 | 自动 |
| R-WX §3.14 | T-HZ-01 | 野火蔓延方向（触发） | 1024² 3271；草原 drought=1、风 12 m/s，点火 | 顺/侧/逆风到达时间比 ≈1:2.5:6；上坡更快；`Burns` 按 Cell 升序 | 21/04 | P0 | 自动 |
| R-WX §3.14 | T-HZ-02 | 雨/雪阻止（阻止） | 同 T-HZ-01 先下雨或雪位=2 | 不产生新 `Burns`；已有在 40 tick 内熄灭；`FireOut{reason:Rain}` | 21/04 | P0 | 自动 |
| R-WX §3.14 | T-HZ-03 | 雨后到（迟到） | 火场熄灭后才落雨 | 只产生 `moist+40`；无 `FireOut` 重复、无账本重复死亡 | 15·L25；21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-04 | 火山触发（触发） | 旱地施放火山强度 0.6 | 60 tick 后喷发；舌 2–6；遇水停；400 tick 冷却后 `lava` 空；`ground_mod=1` 2 季后 `veg` 再生 ×1.5 | 21 | P0 | 自动 |
| R-WX §3.14 | T-HZ-05 | 火山选址（阻止） | 选水格/与现有火山过近 | 立即 `Refused`，无副作用 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-06 | 火山中断（迟到） | 喷发中途 `Cancel` 或读档 | `Cooling` 正常完成；`Fact::HazardEnded` 恰一次 | 21/12 | P1 | 自动 |
| R-WX §3.14 | T-HZ-07 | 地震链（触发） | M=8 半径 70，附近有山与海 | `edit` 批只 1 个 revision；陡坡生成滑坡/雪崩链；近海生成海啸链；`Cue::Hazard` 下一 tick 被 05 感知 | 21/05/03 | P0 | 自动 |
| R-WX §3.14 | T-HZ-08 | 地震平地（阻止） | 平地、无海、无陡坡 | 只抖动与倒树/建筑伤，无链式灾害；`rehydro` 不触发或 ≤1 次且 ≤2 ms | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-09 | 海啸（触发） | 震中距岸 60 格 | 60 tick 波前到岸；岸格 `flags.FLOOD`、depth=H；`elev>H` 不受淹；退水后清零 | 21/03 | P0 | 自动 |
| R-WX §3.14 | T-HZ-10 | 海啸湖内（阻止） | 封闭湖/无岸线到海 | 只在湖内传播，不产生岸上洪水；上溯 0 格 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-11 | 龙卷风（触发） | 半径 20、寿命 20 s、风 12 m/s | 路径预生成且偏向下风；核心 0.55R 拔树概率匹配（±20%）；离岛停止；回放路径逐点相同 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-12 | 龙卷风海面（阻止） | 选海面（岛外） | `Refused`；无 `Hazard` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-13 | 陨石陆/海差异 | 草地 vs 深海（>50% 水） | 陆地弹坑 0.3R、倒树 1.45R、碎屑与燃烧碎屑；水上无燃烧碎屑、无 `Fire` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-14 | 瘟疫经商路（触发/阻止） | A 有瘟疫，A–B 商路，C 孤立 | A 每季 pop 下降；B 若干季后感染（经交付回执）；C 不感染；封锁后 B 不再被传 | 21/08/09 | P0 | 自动 |
| R-WX §3.14 | T-HZ-15 | 治愈迟到（迟到） | 瘟疫到达前治愈 A | `cured=true` 当步；A 不再传 B；`Fact::PlagueEndedAt` 一次 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-16 | 蝗灾（触发） | 干旱草原 | 每 4 tick `veg−40`；4 季后 `biome` 退化；入沙漠 `Waning` | 21/04 | P1 | 自动 |
| R-WX §3.14 | T-HZ-17 | 雪崩（触发） | 陡坡 slope≥0.6、积雪 2、暴风雪结束 | 触发雪崩；`∑elev` 守恒；掩埋扣血；沉积雪位=3 | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-18 | 融雪阻止（迟到） | 雪崩前热浪/神力融雪 | 不触发；无 `Hazard` | 21 | P1 | 自动 |
| R-WX §3.14 | T-HZ-19 | 灾害不变量 | 任意灾害序列 2000 tick | `moist∈[0,255]`、`water` 基准不变、`flood/lava` 无越界、`Hazards.list.len()≤32`、账本等式成立 | 21/04 | P0 | 自动 |
| R-WX §3.14 | T-HZ-20 | 灾害回放 | 同种子+同神力脚本（落雷/陨石/龙卷风/火山/瘟疫）threads 1 vs 8 | `world_hash` 相同；`HazardId`/`WeatherId` 序列相同 | 12/21 | P0 | 自动 |
| R-WX §4.8 | T-PW-01 | 神力触发回执 | `PowerOp::Volcano` 旱地 strength=600 | `Applied{affected>0, hazard:Some}`；`History` 根 +1；`Fact::PowerUsed` 恰一条 | 21/12 | P0 | 自动 |
| R-WX §4.8 | T-PW-02 | 神力阻止 | 同命令落水格 | `Refused(NotOnLand)`；无 `Hazard`/History 根；`Fact::PowerRefused{reason}` | 21 | P1 | 自动 |
| R-WX §4.8 | T-PW-03 | 预览一致 | 同世界同 tick 先 `preview()` 再 `apply()` | `preview.affected==receipt.affected`；`preview.bbox==EditLog bbox` | 21 | P0 | 自动 |
| R-WX §4.8 | T-PW-04 | 冷却 | 连续两次 volcano 同 tick | 第二次 `Refused(OnCooldown{until})`；到 `until` 后成功 | 21 | P1 | 自动 |
| R-WX §4.8 | T-PW-05 | 灾害上限 | 连续生成 33 个 `Hazard` | 第 33 个 `Refused(TooManyHazards)`；`len()==32` | 21（MAX_HAZARDS=32） | P1 | 自动 |
| R-WX §4.8 | T-PW-06 | 撤销 | 施放 meteor 落地后 `Undo(1)` | `world_hash` 等于未施放分支；无残留弹坑/火/`Hazard` | 21/12 | P0 | 自动 |
| R-WX §4.8 | T-PW-07 | 撤销边界 | 自然雷击后 `Undo(1)` 到命令前 | 事实回滚到目标 tick 前（`facts.retain(tick<=target)`）；之后一致演化 | 21/12 | P1 | 自动 |
| R-WX §4.8 | T-PW-08 | 神力回放 | 含 10 种神力脚本；threads 1/8、batch 1/2/5 | `world_hash` 相同；首分歧格式 `diverge tick=… phase=… entity=Hazard(id)` | 12/21 | P0 | 自动 |
| R-WX §4.8 | T-PW-09 | 输入校验 | radius=0、strength=0、越界 center、未知 `PowerId`、params 超范围 | 越界 `OutOfBounds`；超范围 `InvalidParams` 或 clamp（写进 validate，默认 InvalidParams） | 21 | P1 | 自动 |
| R-WX §4.8 | T-PW-10 | 参数面板 | 从 `wb_data` 读 `PowerDef` 生成 UI 控件 | 每个 `Range` 有 default/min/max/unit；每个 power 有图标、三组测试 | 21/11 | P1 | 自动+人工 |
| R-WX §5.8 | T-MY-01 | 信仰触发 | 信仰 A 聚落被自然雷击 | `Favor[A]` 上升；`Fact::MiracleWitnessed` 记 1 条 | 21/08 | P1 | 自动 |
| R-WX §5.8 | T-MY-02 | 无 shrine 阻止 | 同样神力作用于无人/无 shrine 聚落 | 无 Favor 变化；不产生 `Miracle`；神力本身仍成功 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-03 | 自动奇迹 | `Favor[A]≥60` 且季切 | 下季在最近圣地发出一次免费 `PowerOp`（origin=Faith{A}），Favor 减半；同季不重复 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-04 | 天谴 | 连续 6 季无 shrine 无仪式 | Favor 降到 40 以下后按 `neglect_curse` 发惩罚 `PowerOp`；下限 −100 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-05 | 改信传播 | 两聚落接触 10 年同工单 | `faith_share` 随 `contact_permille` 变化且仅来自接触事件；`stream` 键取 `min(pid)` | 21/08 | P2 | 自动 |
| R-WX §5.8 | T-MY-06 | 符号对称 | `blessings.ron` 的 `cures` 反向存在；`faith.parent` 无环 | `validate()` 通过；破坏一条时启动 `panic!`（测试） | 21 | P0 | 自动 |
| R-WX §5.8 | T-MY-07 | 神话召唤 | `summon_myth(dragon)` 于悬崖；两次连点 | 第一次 Applied，龙 `hunger=0.45`；第二次 200 tick 内 `Refused(OnCooldown)`；第 2 条龙被 per-kind 上限拒绝 | 21/05 | P1 | 自动 |
| R-WX §5.8 | T-MY-08 | 遗迹/神器 | 地震 M=8 震塌遗迹 | 按 `damage_odds` 掷出 `Rubble`；relic 落地；被拾取后 `Location::Person`；`Fact::RelicFound` 一次 | 21 | P2 | 自动 |
| R-WX §5.8 | T-MY-09 | 祝福传播 | 祝福 `Contact{permille=200,hops=2}` 给 A（4 人+邻居 3 人） | 不超过 2 跳；每跳每季一次判定；同次接触仅消耗一个随机数；`expires` 后全部移除无残留 | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-10 | 诅咒不可逆 | 祝福 `cures` 命中诅咒 | 诅咒 Modifier 移除；`Fact::ModifierEnded` 一次；`effective_stat` 恢复 `base` | 21 | P1 | 自动 |
| R-WX §5.8 | T-MY-11 | 末日 | `doom_start("ragnarok")` 跑完 4 阶段 3000 tick | 每阶段产生对应 `Hazard`/`Weather`；`Fact::DoomEnded` 恰一次；`world_hash` 与重放一致 | 21/12 | P1 | 自动 |
| R-WX §5.8 | T-MY-12 | 末日撤销 | 末日进行中 `Undo` 到启动前 | `Refused(NotAllowedInState)`；`DoomRun` 仍在；世界未回滚 | 21/12 | P2 | 自动 |
| R-WX §5.8 | T-MY-13 | 信仰回放 | 含 Favor 自动奇迹的 4000 tick；threads 1 vs 8 | `world_hash` 相同 | 12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-01 | 性能预算 | 1024²、2000 具名+20000 统计、24 天气体、8 灾害、100×、20000 tick | 环境阶段 P95 ≤0.30 ms；总步 P95 ≤4 ms；`weather_cover_blocked==0`、`hazard_budget_exceeded==0` | 13；21 | P0 | 自动 |
| R-WX §7.5 | T-PF-02 | 线程回放 | 同上 threads 1 vs 8 | `world_hash` 相同；`WeatherCell`/`Hazard` 顺序相同 | 12；21 | P0 | 自动 |
| R-WX §7.5 | T-PF-03 | 分批回放 | `--batch 1,2,5` 同命令脚本 | 三者 `world_hash` 相同 | 12 D2 | P0 | 自动 |
| R-WX §7.5 | T-PF-04 | 相机无关 | 相机移动/缩放/暂停 100 次 | `world_hash` 不变 | D9；12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-05 | 渲染缓存无关 | 改渲染缓存、清 `fx` 队列 | `world_hash` 不变 | D9；12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-06 | 读档续跑 | 读档→再跑 1000 tick vs 连续跑 | `world_hash` 相同；`Hazards`/`Weather` 索引重建正确（flood 格数一致） | D-02；12/21 | P0 | 自动 |
| R-WX §7.5 | T-PF-07 | 上限拒绝 | 超过上限（33 灾害/25 天气体） | `Refused` 原因正确、无静默截断、`Fact::PowerRefused` 有记录 | 21 | P1 | 自动 |

### 3.4 个体 / 劳动 / 文明经济政权（来源：R-HL §5.1，H-01…H-39）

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
| R-HL §5.1 | H-12 | LOD 切换 | L0→L1→L2→L3 往返；升档 `catch_up` 补结 | 人口/物品/事件守恒；聚合展开为真实 PersonId；一直观察 vs 从未观察摘要一致（误差界内） | C-03/C-19；13 | P0 | 自动 |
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
| R-HL §5.1 | H-23 | ops 窗口 | 窗口内重复 op 返回同回执；窗口外非法 | 读档后窗口恢复；回放一致 | C-23；07/12 | P0 | 自动 |
| R-HL §5.1 | H-24 | 调度预算 | 单 tick 匹配组数超预算时延后而非丢单 | 全空闲/全忙边界；工单不丢失 | 07 | P1 | 自动 |
| R-HL §5.1 | H-25 | 价格反馈 | 供<求价升；供>求价降；EMA 平滑 | 零供给/零需求；价格有界、无 NaN；Q16 定点（D-05 为 Q12 定长 GoodMap，R1 统一） | D-05；08 | P0 | 自动 |
| R-HL §5.1 | H-26 | 市场守恒 | 市场库存+在途+消费=期初+产出 | 与 07 守恒对账；跨市场贸易；无凭空 | 08/07 | P0 | 自动 |
| R-HL §5.1 | H-27 | 税收/国库 | 人头/土地/贸易/关税按率征收 | 欠税/欠薪；国库为负边界；账本逐笔可追溯 | 08 | P0 | 自动 |
| R-HL §5.1 | H-28 | 附庸朝贡 | 附庸每年 `transfer` 贡品 | 独立后停止；宗主灭亡边界；贡品守恒；条约清理 | 08 | P1 | 自动 |
| R-HL §5.1 | H-29 | 王朝/继承 | 继承法五选一；幼主摄政；无继承人危机 | 三候选同分；继承稳定（正倒序同结果） | 08 | P1 | 自动 |
| R-HL §5.1 | H-30 | 稳定度 | 目标+惯性 0.8/0.2+软饱和 | 极端值不振荡；低稳定触发密谋；与税收/忠诚管道一致 | 08 | P1 | 自动 |
| R-HL §5.1 | H-31 | 战争分数 | 开战记录基线；胜/占城加分；和谈门槛 | 双方低分白和；`WAR_SETTLED` 防二次赔款；分数可分解显示 | 08 | P1 | 自动 |
| R-HL §5.1 | H-32 | 围城/占领 | 守军清空或断粮 → 占领；prominence 渐变 | 援军解围；只触发一次 | 08 | P1 | 自动 |
| R-HL §5.1 | H-33 | 文化扩散 | 四路径+征服/传教；合并带人口权重 | 不守恒合并应禁止；总文化权重守恒 | 08 | P2 | 自动 |
| R-HL §5.1 | H-34 | 宗教 | Folk→Organized→Cult→Heresy；圣地脱离则迁移/消亡 | 异端冲突；信仰人口一致 | 08/21 | P1 | 自动 |
| R-HL §5.1 | H-35 | 命名 | 同 `base/pattern/tokens/salt` 四元组永远同名 | 改名不扰动模拟；重名 salt 重掷；随机流隔离 | 08；D-07 | P2 | 自动 |
| R-HL §5.1 | H-36 | 疆域 | 181 桶 Dijkstra；稀疏 prominence 归一化；`Chunk.owner` 改写阈值 ≥500‰ | 边疆/被占领边界；`TerritoryStats` 记录重算统计 | 08；D-01 | P1 | 自动 |
| R-HL §5.1 | H-37 | 编年史 | 分层写入；十年裁剪只删 Minor；亡国归档 | 软上限 600；永久条目永不丢；因果链可展开 | 08/22 | P0 | 自动+人工 |
| R-HL §5.1 | H-38 | 宏观 LOD | M1 错相、M2 自适应跨度到期结算 | 激活 `catch_up`；与全程精算误差在界内 | 08/13；D-02 | P1 | 自动 |
| R-HL §5.1 | H-39 | 聚落派生 | 人口=成员去重；面板=派生 | 第二居所假设；沿用 `panel_matches_derived`；I1–I10 全过 | 08；L-03 | P0 | 自动 |

### 3.5 新增横切用例（DA / CN / AR / FT / S / OE / EV-DEMO）

| 来源研究 | 编号 | 名称 | 前置 | 预期 | 关联裁决/章节 | 优先级 | 方式 |
|---|---|---|---|---|---|---|---|
| R-SA §6.3/专题 12 | DA-01 | 双实例逐 tick | 同进程两 `World` 同种子 | 每 tick checksum 相同；首个不同 tick/阶段/实体输出 | D-02；12 | P0 | 自动 |
| R-SA §6.3 | DA-02 | 阶段 checksum | 8 阶段每阶段后校验 | 阶段 checksum 可复现；首分歧定位到阶段 | D-02；12 | P0 | 自动 |
| R-SA §6.3 | DA-03 | 跨进程两次 | 同命令跑两次 | `save_hash` 相同 | 12 | P0 | 自动 |
| 草案 14 §5 | DA-04 | threads 1 vs 8 | 2000 tick | 存档哈希相同 | 02 §5；12 | P0 | 自动 |
| 草案 14 §5 | DA-05 | batch 1/2/5 | 2000 tick | 三者哈希相同 | 12 D2 | P0 | 自动 |
| R-HL §5.2 | DA-06 | 存读续跑 | S1/S2/S3/S4 各存档，读档再跑 400 tick | 与不读档连续跑 `world_hash` 逐字节一致；ops 窗口/预留/Chronicle/prominence/市场入档或可重建 | D-02；12 | P0 | 自动 |
| R-SA §6.3 | DA-07 | LOD 切换顺序 | 先激活 A 再 B vs 先 B 再 A；提升/降级次数不同 | 终态哈希相同 | GAP-13；13 | P0 | 自动 |
| R-SA §6.3 | DA-08 | 观察者一致性 | 一直观察 vs 从未观察 | 摘要一致（误差界内）；观察不消耗模拟随机 | GAP-13；13 | P0 | 自动 |
| R-SA §6.3 | DA-09 | `data_hash` 失配 | 内容表改一字段后读旧档 | 拒绝或走迁移；同 `data_hash` 才比较 | 12；rim-rs 反例 | P0 | 自动 |
| 专题 12 S6 | DA-10 | 跨平台 L2 | Windows/Linux 同种子 2000 tick | 逻辑一致并记录差异；达标后 `state_hash` 相同 | D-02；12 | P1 | 自动（nightly） |
| 专题 12 D12-08 | DA-11 | 积分补结等价（D9） | 全图精算 vs 默认热块+正常镜头移动，N tick | 检查点 `world_hash` 相等；否则在入档误差界内且不得替代精算 | D-02；13 | P0 | 自动 |
| 专题 12 M8 | DA-12 | 意图逆序/槽位交换 | D3/D4 构造 | 哈希不变；槽位复用旧句柄失效 | 12 | P1 | 自动 |
| 专题 12 M8 | DA-13 | 逐步=成批 | D5 | 相同 | 12 | P0 | 自动 |
| 专题 12 M8 | DA-14 | 篡改检出 | D7 翻转字节/截断/伪造长度 | 读档失败并指出偏移；原档不被覆盖；进程不 panic | 12 | P0 | 自动 |
| 专题 12 M8 | DA-15 | 短动作保留 | D8 | 存档/读档后短动作不丢 | 12 | P1 | 自动 |
| R-CR §6.6 | CN-01 | L1 Schema | RON 可解析；必填字段；枚举合法；`deny_unknown_fields`；类型/范围 | 错误带 `file:line:col`；一次输出全部错误而非遇首个即停 | 20；GAP-15 | P0 | 自动 |
| R-CR §6.6 | CN-02 | L1 内容规则 | id 唯一；`extends` 无环且父存在；patch 目标存在；变体名唯一；`stages.age` 单调覆盖 [0,1] | 加载期报错并列出全部 | 20 | P0 | 自动 |
| R-CR §6.6 | CN-03 | L2 引用完整性 | `diet.Prey`/`prey_of`/`habitat`/`drops`/`tame.item`/`loc`/`state_table`/ability/buff/trait id | 全部可达；报告「谁引用了不存在的谁」 | 20 | P0 | 自动 |
| R-CR §6.6 | CN-04 | L2 关系一致性 | `Hunt⇔diet`；`Pack`/`Symbiosis` 双向；`Domesticate` 要求 `tame`；营养级无环 ≤6 | 图算法 DFS 找环；与 `trophic` 一致 | 20/05 | P0 | 自动 |
| R-CR §6.6 | CN-05 | L2 规则健康 | 规则 id 唯一；`on.Event` 已注册；`when`/`then` 引用存在；无恒真/恒假；weight/priority/cooldown 范围 | 每条 Handwritten 规则至少被 1 个测试引用；`dead_rule` 检测 | 20 | P0 | 自动 |
| R-CR §6.6 | CN-06 | L2 数值 Lint | 平衡区间、DPS/击杀击数/体速、`litter/gestation` 爆炸检测、本地化键缺失、变体权重和 ≤1 | error 阻断、warning 列表 | 20 | P1 | 自动 |
| R-CR §6.6 | CN-07 | L3 三组测试 | 每条 Hunt/Fear/Myth 关键关系 | 触发/阻止/迟到失败三组夹具存在并跑通 | 20/05 §8.3 | P0 | 自动 |
| R-CR §6.6 | CN-08 | L3 模拟 smoke | `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns` | `balance_ok`、桶溢出=0、`closing==census`、无 panic；每年输出列 | 04 §11；20 | P0 | 自动 |
| R-CR §6.6 | CN-09 | L3 规则覆盖 | 沙盒地图（每群系动物园+元素场）统计 `rule_hits[id]` | 每个规则 id 至少触发一次；未触发列白名单 `runtime_only` | 20；GAP-15 | P0 | 自动 |
| R-CR §6.6 | CN-10 | L3 内容回归 | 新增/改名/删除生物后读旧档；`migration.ron` | 旧档可读；新增物种不改变旧种子生态平衡（快照对比） | 20/12 | P1 | 自动 |
| R-SA §6.1 | CN-11 | 未读字段审计 | 全量内容 | 无未读字段（CDDA `report_unvisited` 思路）；`data_hash` 覆盖字段值 | 20；rim-rs 反例 | P0 | 自动 |
| R-SA §6.1 | CN-12 | `data_hash` 稳定 | 内容表未改 | 同内容两次加载 `data_hash` 相同；改一字段即变 | 12/20 | P0 | 自动 |
| ART-B §6.4 | AR-01 | `palette_lint` | 世界/UI 两作用域 | 唯一色 64（去重后 63 需补）；无 P01–P64 外不透明世界像素 | ART-01；10/11 | P0 | 自动 |
| ART-B §6.4 | AR-02 | `atlas_pack_and_bounds` | 打包图集 | 无重叠、gutter ≥2、anchor∈rect、帧名唯一、`anim⊆AnimState` | 10/25 | P0 | 自动 |
| ART-B §6.4 | AR-03 | `art_events_align_hit` | `fight` 的 `hit` 事件 | 与裁决 tick 对齐（窗口 ≤1 tick） | 10/25 | P1 | 自动 |
| ART-B §6.4 | AR-04 | `gait_phase_from_distance` | 随机速度 100 个；静止 100 tick | 帧率 ∈[6,15] 或触发降帧；静止相位不变；相邻同类相位不同 | 10/25 | P1 | 自动 |
| ART-B §6.4 | AR-05 | `anim_frame_counts_match_table` | `anims.ron` ↔ 10 §3.3 表 | 一致 | 10/25 | P0 | 自动 |
| ART-B §6.4 | AR-06 | `icon_count_equals_registry` | 物种/生境/资源/建筑注册表并集 | 图标数 128/128 覆盖 | 11/25 | P0 | 自动 |
| ART-B §6.4 | AR-07 | `icon_unique_rgba_silhouette_24px` | 全部图标 | RGBA/轮廓/24 px 三哈希唯一；2 px 留白；alpha 二值 | 11/25 | P0 | 自动 |
| ART-B §6.4 | AR-08 | `transitions_cover_biome_pairs` | dual-grid 掩码表 | 任意相邻两生境过渡路径存在；帧数 = 预算表（≈580 帧） | 10/25 | P1 | 自动 |
| ART-B §6.4 | AR-09 | `species_art_validate` | `species.ron` 的 `art` | 未知模板/色系/部件启动失败并报 id | 10/25；L-19 | P0 | 自动 |
| ART-B §6.4 | AR-10 | `screenshot_matrix` | 4 时段×3 缩放×6 视口 + 夜灯 + 春季 + 雨天 | 同机逐像素；跨机每通道 ≤2、差异像素 ≤0.5%；MAD ≤2/255 | 14/25 | P0 | 自动+人工 |
| PL-20 | AR-11 | `display_count_equals_roster` | 近景/中景/LOD 展开/压力档 | 近景 1:1；展开后相等；压力档标注「抽象」 | 铁律 2；10/13 | P0 | 自动 |
| PL-20 | AR-12 | `lod_expands_to_ids` | 聚合体 | 可展开为成员 PersonId 列表 | C-19；06/13 | P0 | 自动 |
| PL-20 | AR-13 | `dead_person_observable` | 死者 | 档案可查、可从事件跳转 | 06/22 | P0 | 自动+人工 |
| PL-20 | AR-14 | `dragon_cross_own_width_under_2s` | 龙移动 | 走过自身画宽 ≤2 s；步速与体长匹配 | 10/05 | P1 | 自动 |
| ART-B §6.1 | AR-15 | `foot_anchor_does_not_move_while_working` | 工作动画 | 脚底纵向漂移 ≤1 屏幕像素（16 px/格） | 10/25 | P1 | 自动 |
| ART-B §6.1 | AR-16 | `icons_distinct_at_24px` | 图标 24 px 缩略 | 二值轮廓哈希两两不同 | 11/25 | P0 | 自动 |
| 草案 14 §8 | FT-01 | 断桥 | 删桥格并 bump revision | 在途者保留货物周期重试；恢复后回仓；物料账不变；无永久滞留地堆 | 07/09 | P0 | 自动 |
| 草案 14 §8 | FT-02 | 满仓 | 目的仓填到容量 | 交付被拒、货留车上/手里、原因可见；`accepted=min(...)`；账平 | 07 | P0 | 自动 |
| 草案 14 §8 | FT-03 | 撤港 | 拆码头 | 待靠岸船改泊/返航；船员有去处；ID 不变；无幽灵乘员 | 08/07 | P1 | 自动 |
| 草案 14 §8 | FT-04 | 沉没 | 船耐久置 0 | 货物记损失；幸存者撤回出发地；死亡有档案；失踪不推定死亡 | 08 | P1 | 自动 |
| 草案 14 §8 | FT-05 | 死亡换槽 | 杀一个具名后立刻出生一个 | 新个体新 ID；旧槽复用且 generation+1；旧 ID 查询 None | 02/06 | P0 | 自动 |
| 草案 14 §8 | FT-06 | 重复回包 | 同命令 seq 发送两次 | 只执行一次；哈希与发送一次相同 | 12 | P0 | 自动 |
| 草案 14 §8 | FT-07 | 中途读档 | 第 10,000 步存档副本续跑 | 期末逐字段一致；存档哈希相同 | 12 | P0 | 自动 |
| 草案 14 §8 | FT-08 | 损坏存档 | 翻转字节/截断/伪造长度 | 读档失败指出偏移；当前世界与原档不覆盖；进程不 panic | 12 | P0 | 自动 |
| R-SA §6.1 | FT-09 | 预留泄漏 | 注入孤儿预留/重复占用 | 不变量报告违规并定位 | 07 | P1 | 自动 |
| R-SA §6.1 | FT-10 | LOD 提升丢身份 | 注入升档丢 ID | 守恒/身份不变量失败 | 06/13 | P1 | 自动 |
| R-SA §6.1 | FT-11 | 流场过期 | 注入缓存键缺项/过期流场 | 路径不变量/绕行断言失败 | 09 | P1 | 自动 |
| R-SA §6.1 | FT-12 | RNG 计数器未入档 | 注入未入档 salt 计数器 | 存读续跑哈希分歧被抓 | 12 | P1 | 自动 |
| R-SA §6.1 | FT-13 | 迭代中结构修改 | 注入增删实体 | `DeferredOps` 断言/不 panic | 02 | P1 | 自动 |
| R-SA §6.1 | FT-14 | 确定性破坏 | 乱序/浮点/`HashMap` 迭代 | 双实例/线程对照失败 | C-02 | P0 | 自动 |
| R-SA §6.1 | FT-15 | 存档段缺失 | 删任一段 | 严格拒绝并报段名；不覆盖原档 | 12 | P0 | 自动 |
| PL-22 | FT-16 | 幽灵人口注入 | 旧代码写 `town.pop` 或一次死亡两次产粮 | 长跑守卫当场抓住并输出第一处分歧 | L-03/L-04；08 | P0 | 自动 |
| R-HL §5.2 | S-01 | 故事回归 S0 火种 | 1024² 3271；`ignite_to_realm` 第 0 年 | 户数 9–18；每户 2 年口粮；无 `Birth`；`FoundHousehold`=户数 | 08/06；V5 | P0 | 自动 |
| R-HL §5.2 | S-02 | 故事回归 S1 立足 | 1–800 tick | 首采/猎/水；首房四阶段完工；材料守恒；完工房 ≥户数×0.6；人均粮 ≥3 | 07；V5 | P0 | 自动 |
| R-HL §5.2 | S-03 | 故事回归 S2 村落 | 800–4000 tick | 首婚/生/死；≥3 JobKind；首工坊；死亡有档案；人口 +20%~+80%；技能≥1 者 ≥30%；饥荒 ≤1 | 06/07；V5 | P0 | 自动 |
| R-HL §5.2 | S-04 | 故事回归 S3 集镇 | 4000–16000 tick | 第二聚落；首条贸易路线；首批科技；首个 Faith/Motion；迁居守恒；价格随供需；2–4 聚落；科技 ≥2 | 08；V5 | P0 | 自动 |
| R-HL §5.2 | S-05 | 故事回归 S4 国家 | 16000–40000 tick | Realm 六条件；疆域非零；建交/宣战/停战之一；灭亡或合并；I1–I10；`RealmFell` 恰一；1–3 政权；战争 ≤2；人口 200–2000 | 08；V5 | P0 | 自动 |
| PL-18 | OE-01 | 官方入口 `first-minute` | 正式 `wb_app` 入口 | 镜头落河谷能看清一户劳动；缩小见无人区/异地家庭/水域生物；截图入仓 | 16 V0；V4 | P0 | 自动+人工 |
| PL-18 | OE-02 | 官方入口 `first-accident` | 放龙 | 6 状态可辨；刺激→感知→决定→目标→结果→失败理由→下一步可查；山后者继续干活 | 16 V0；V4 | P0 | 自动+人工 |
| PL-18 | OE-03 | 官方入口 `first-year` | 一年剧本 | 名字/亲属/死亡/共同经历可追溯；分家/迁居；食物账平；某人一生可查 | 16 V0；V4 | P0 | 自动+人工 |
| R-SA §6.4 | EV-DEMO-01…06 | V1–V6 剧本 | 见 §2 | 见 §2 各 demo 通过标准 | 26；GAP-18 | P0 | 自动+人工 |

**统计**：本目录共 **26（T-WG）+ 58（T-WX/HZ/PW/MY/PF）+ 39（H）+ 15（DA）+ 12（CN）+ 16（AR）+ 16（FT）+ 5（S）+ 3（OE）+ 6（EV-DEMO）= 196 条**登记项（189 条独立编号 + EV-DEMO 6 条 demo 聚合）。需脚本化（自动）：约 168 条；需人工审看或自动+人工：OE-01…03、T-PW-10、H-37、AR-10/13、EV-DEMO-01…06 等约 20 条。**不得用本数字当「通过率」**（L-11：测试数量 ≠ 行为正确）。

### 3.6 自动化/人工分派规则

- 一切**可判定**的断言（数值、哈希、守恒、事件存在、集合相等）必须脚本化，禁止只写在清单里。
- 只能**人工**的：观感（像素是否「像」）、可解释性（观察器是否说人话）、验收五问、六视口响应式走查；人工结论必须附截图路径/记录，进 `docs/evidence/walkthrough/`。
- 每章「验收与测试」节新增用例，须在 26 章登记一行并注明方式与优先级；未登记视为未定义（R1 验收）。

---

## 4. 确定性回归套件

### 4.1 种子清单（写进 `wb_data/seeds.ron`；测试与长跑不得临时换）

| 种子 | 尺寸 / style | 用途 | 来源 |
|---:|---|---|---|
| 135 | 512² Continent | 主长跑图；生态长跑（25 年无城镇）；火灾/猎获/捕鱼样本 | 草案 14 + R-WG §6.3 |
| 136 | 512² | 雷击火灾与灾后恢复图（第 2000 步雷击） | 草案 14 + 场景库 |
| 3271 | 1024² Watershed | 默认图主验收；三档基准固定种子；生成金值；V2/V3/V5 | 草案 14 + R-WG §6.3 |
| 7 | 512² Watershed | 因果测试默认小世界；小图边界/环面；V1/V4 | 草案 14 + R-WG §6.3 |
| 42 | 定制 | 全海与孤岛生成（开局拒绝/岛内发展） | 草案 14 |
| 256 | 512² | 并发与重放 | 草案 14 |
| 777 | 1024² | 生态长跑 | 草案 14 |
| 1024 | 2048² | 活跃块与 LOD | 草案 14 |
| 31337 | 压力档 | 乡民 200,000（仅压力档显式标注） | 草案 14（DR-05：不作验收阈值） |
| 65537 | 1024² | 跨平台像素一致性截图 | 草案 14 |
| 0 / 111 / 3271 | 4 style | 生成矩阵（跨线程哈希） | R-WG §6.3（新增 0/111） |
| 4096 | 1024² Archipelago | 岛链/礁/浅海 | R-WG §6.3（新增） |
| 8191 | 2048² Continent | 大图性能与粗格气候 | R-WG §6.3（新增） |
| 12345 | 512² Atoll | 无火山/高山/高原的退化路径 | R-WG §6.3（新增） |

**规则**：135/136/3271/1024² 只作「复现命名」，不作验收阈值（DR-05）；前作基线只引 V2 20,000 步 `EV-05`（224/146/174 人、存档 5.2–5.9 MB），V1 数字标【旧构建】；新增种子须入 `seeds.ron` 并说明覆盖的退化路径。场景库（草案 14 §4.2 的 13 条：全海、孤岛、三片合格地、隔山、断粮、满仓、断桥、拆断供应、三政权十聚落、末城失守、火灾对照、灾后恢复、龙掠城）保留并作为 `wb_headless scenario --run <name>` 的固定夹具。

### 4.2 逐字节哈希规范

- **确定性分级**（D-02，采纳 theme-12）：`L1` 同构建×同平台×同线程数×同 `data_hash`×同种子×同命令 → **逐字节一致**（首版硬门禁）；`L2` 跨平台/跨构建逻辑一致（自研 sqrt/acos/sin/cos 查表或 libm 与双实例夹具）；`L3` 全定点（仅联机锁步/哈希对比失败时对概率、坐标热点启用，不作默认）。
- **`world_hash` 覆盖**：热层 11 个权威数组（`biome/elev/water/moist/temp/veg/tree/owner/state/flags/flow_dir/resource` 中入注册表者）+ 实体权威列（名册/物品/工单/事件/编年史/市场/疆域/天气/灾害/信仰）+ 各系统随机计数器/`salt` 游标；**不含**：派生缓存（`shadow`、`river_flow`、`settlement_owner/dist`）、渲染/镜头/UI/`fx` 队列、寻路场/空间索引/候选列表（读档按固定顺序重建并断言重建前后哈希不变）、`NarrativeLog`/LLM 外部输入（只进存档段，不进 `world_hash`，专题 17）。
- **算法**：`blake3` 全文件 + 每段 CRC32/段哈希（12 §6）；禁止逐字节 FNV-1a（原型实测 5.52 ms/5.6 MB，占编码 80%）；`content_hash` 只哈希热层 11 数组 + `gen_version`。
- **禁止**：`f32` 进裁决与 `world_hash`（C-02/A-03 白名单：`+ − × ÷ floor round sqrt` 仅生成期；裁决只许整数/定点/查表）；`HashMap` 迭代顺序参与裁决；浮点归约；`serde(default)` 当迁移（只在 `migrate()` 显式补并记 `Assumption`）；`Math.random`/`thread_rng`；相机/帧率/墙钟进规则。
- **输出**：每阶段 checksum（8 阶段）；`FirstDivergence` 五项；首分歧定位格式 `diverge tick=… phase=… entity=… field=… expected=… actual=…`；长跑每 400 tick、基准每 1,000 tick 调 `check`，任何一项为 false 以非零码退出并打印 details。

### 4.3 回放文件格式检查

- 回放 = 初始存档/生成参数 + `Rng` 状态（含 `salt` 计数器）+ 命令序列（`CommandBatch`，含 `seq/issuer/tick`）+ 每 N tick checksum（建议 200 tick，对应 20 s 模拟）；可选 `ExternalInput`（LLM/Mod 录制）单列段。
- 头部必填：`format_major/minor`、`gen_version`、`data_hash`、`content_hash`、`seed`、`size`、`style`、`build/git_sha`、`schema` 版本；`wb_headless replay --verify` 校验：头部完整、段哈希、每 N tick checksum、`data_hash` 一致（不一致直接拒绝并提示迁移，DA-09）、命令 seq 单调、窗口化 `ops` 在档内、`chunks_state`（`SimMode/last_tick`）存在（D12-08）。
- 回放校验在**首个不匹配处停止**并 dump 双方状态（OpenFront 教训）；`replay --diff a.bin b.bin` 输出首个不同 tick/阶段/字段；保留两份存档；损坏/截断/高版本/缺段 8 类注入必须拒绝且不覆盖原档（FT-08/FT-15/DA-14）。
- 命令与回放：速度档/暂停/倍速只改何时 hash 不改 hash（D12-04）；跨进程两次 `save_hash` 相同；`--compare-threads`、`--compare-batch`、`--step-callback` 均进 CI。

### 4.4 跨平台 L2 方案（D-02 / 专题 12 S6）

1. **模拟内禁用超越函数**：`sin/cos/atan2/exp/pow/log` 不进模拟与裁决；方向用 `DIR8` 表、曲线用 `SPREAD_LUT`/查表、需求用 Q12 `u16`（WG 浮点替换表）。
2. **需要时自研/查表 + 与 libm 误差界测试**：`sqrt` 等用查表或定点实现，测试断言与 libm 误差在声明界内（参考 Project Alice `tests/determinism_tests.cpp` 的 `sqrt/acos/sin/cos` 误差界）。
3. **双实例夹具**：同进程两 `World` 逐 tick 对照 + 阶段 checksum；跨平台 CI（windows-latest + ubuntu-latest）跑同种子 2000 tick 对比 `state_hash` 并记录差异；差异未清零前只声明「逻辑一致」，不声明逐字节一致。
4. **升 L3 触发条件**：仅当联机锁步/哈希对比失败时，对概率、坐标热点定点化；不作默认（D-02）。跨平台 nightly 报告不阻塞主线，发布前必须给出结论（通过或差距说明）。
5. 平台相关输入隔离：电源模式、线程数、墙钟、帧率、渲染器只进报告不进模拟；软件渲染（SwiftShader 等）单独列不与硬件合并（EV-24）。

### 4.5 积分补结等价测试（D9 / D12-08）

- **要求**：任何积分（植被、湿度、饥饿、焦土恢复、活跃块远区推进）必须是 `(authoritative_state_at_last_tick, last_tick, now_tick, chunk_params)` 的纯函数，并与逐步精算语义等价（误差界入档为规则版本）；激活/休眠只影响「何时算」，不影响「算什么」；随机用 `hash(seed, system, chunk_id, tick, salt)`，不依赖激活顺序；存档持久化每块 `SimMode/last_tick`。
- **测试 DA-11**：同种子两条路径——A「全图精算（所有块常热）」、B「默认热块 + 正常镜头移动 + 随机 LOD 切换」跑 N tick；在同一检查点断言 `world_hash` 相等。做不到严格相等时：必须在声明的误差界内（误差界写入规则版本与报告），且**不得用积分替代精算**，改为「按预算分帧但每 tick 仍走同一函数」的延迟结算（SS14 3 ms 预算+游标模式）。
- **性质测试（proptest）**：随机切换热/冷状态、随机切换顺序、随机读档点；检查点哈希相等或在误差界内；`SimMode/last_tick` 往返一致。
- **T-WX-06、H-12、H-38、DA-07、DA-08** 与本测试互为交叉；任一失败即阻断启用积分路径（M4 门禁）。

### 4.6 确定性矩阵 D1–D9 与新增维度

| 维度 | 变化 | 断言 | 依据 |
|---|---|---|---|
| D1 | 线程数 1 vs 8 | 存档哈希相同 | 02 §5；12 |
| D2 | 分批 1/2/5 tick 发布 | 相同 | 14 §5 |
| D3 | 意图逆序 | 相同 | 12 |
| D4 | 槽位交换/复用 | 相同；旧句柄失效 | 12 |
| D5 | 逐步回调 = 成批 | 相同 | 12 |
| D6 | 存读续跑 | 逐字段一致 | 12 |
| D7 | 篡改/截断/伪造长度 | 检出并拒绝，原档不覆盖 | 12 |
| D8 | 短动作保留 | 不丢 | 12 |
| D9 | 镜头/活跃块/渲染 LOD 切换 | `world_hash` 不变；积分补结等价 | D12-08；GAP-13 |
| 新增 | 双实例逐 tick；阶段 checksum；跨进程；LOD 顺序；`data_hash` 失配；观察者一致性；跨平台 L2 | 见 DA-01…11 | R-SA §6.3；专题 12 |

---

## 5. 内容与平衡验证

### 5.1 三层内容校验门（R-CR §6.6）

- **L1 Schema**：RON 可解析；必填字段；枚举合法；`deny_unknown_fields`；类型/范围；错误带 `file:line:col`；一次输出全部错误。**L1 内容规则**：`id` 唯一；`extends` 无环且父存在；`patch` 目标存在；`variants.name` 唯一；`stages.age` 单调覆盖 `[0,1]`。
- **L2 引用完整性**：`diet.Prey`、`prey_of`、`habitat`（`biome.ron`）、`drops`（`item.ron`）、`tame.item`、`loc` 键（zh+en）、`state_table`、ability/buff/trait id 全部可达；报告「谁引用了不存在的谁」。**L2 关系一致性**：`Hunt(A→B)⇔diet[A]` 含 `Prey(B)`；`Pack`/`Symbiosis` 双向；`Domesticate` 要求 `tame`；`Fear` 无需反向；营养级无环且 ≤6。**L2 规则健康**：规则 id 唯一；`on.Event` 已注册；`when`/`then` 引用存在；无恒真/恒假；`weight/priority/cooldown` 范围；每条 `Handwritten` 规则至少被 1 个测试引用；`dead_rule` 静态近似。**L2 数值 Lint**：平衡区间、DPS/击杀击数/体速、`litter/gestation` 爆炸检测、本地化键缺失、变体权重和 ≤1（error 阻断、warning 列表）。
- **L3 三组测试**：每条 `Hunt/Fear/Myth` 关键关系附触发/阻止/迟到失败三组夹具（YAML/JSON，给定种子、初始布局、tick、断言事件）。**L3 模拟 smoke**：`wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`，`balance_ok`、桶溢出=0、`closing==census`、P99 tick 时间、无 panic；每年输出列。**L3 规则覆盖**：沙盒「动物园+元素场」统计 `rule_hits[id]`；未触发列白名单 `runtime_only`。**L3 回归/确定**：同种子 1 vs 8 线程、golden replay、`data_hash` 变化提示。**L3 内容回归**：`migration.ron` 映射；新增物种不得改变旧种子生态平衡（快照对比）。
- **入口**：`cargo run -p wb_data -- validate` → `--lint` → `--smoke creature:<id>` → 三组测试 → `eco-run` 5000 tick（R-CR §6.7 新增一个生物的最小路径）。

### 5.2 内容覆盖报告（脚本生成，不手写）

- **规模目标**：C0 基线 40 物种/约 1,000 规则（草案现状）→ C1 150 物种/5,000 规则 → C2 300+ 物种/10,000+ 规则（R-SA §5.1）；148 个候选生物清单（含 14 龙/海怪、8 神祇/半神、20 幻想、10 亡灵、10 元素、8 巨兽、8 恶魔、11 智慧种族，R-CR §6.3）为 C1/C2 内容池；26 条生境规则（16 陆 + 10 水/冰）；24 元素 v1（目标 64）；41 项神力；128 图标（物种/生境/资源/建筑注册表并集）。
- **报告字段**：`content_tier`、物种总数/各类目数、规则总数/按载体（Handwritten/Derived/Template/Label/Event）分布、`rules_evaluated_per_tick`、`rule_hits` 覆盖率（已触发/白名单/未覆盖清单）、三组测试覆盖（有/缺）、图标覆盖（128/128）、本地化键覆盖、`data_hash`、未读字段数、`dead_rule` 清单、数值 lint 结果。
- **门槛**：每条 Handwritten 规则 100% 被引用且被触发或进白名单；每个物种有 3 组测试（关键关系）或标 `runtime_only` 理由；`validate` 0 error；`data_hash` 变化必须解释；报告由 `validate-content --report` 生成并进 `reports/content/`，**不得手写覆盖数字**。
- **性能按内容量缩放**：C0/C1/C2 三档基准（`--content C0|C1|C2`），报告 `ai_evals_per_tick`、`rules_evaluated_per_tick`、`deferred_evals`；成本应随「每 tick 实际求值条数」线性增长，而非随规则表总条数（R-SA §5.1）；C2 门：300 物种/10,000 规则全量加载跑 2,000 tick，`validate` 通过、`ai_evals_per_tick` 在预算内、无未读字段（R-SA V6）。

### 5.3 模拟 smoke 守则（无 NaN / 崩溃 / 死锁）

- **无 NaN**：裁决路径无 `f32`（T-WG-16 代码审查+断言）；`metrics.json` 中所有数值字段扫描 `is_finite`；价格/稳定度/需求/权重有界；定点溢出断言（i16/u16/Q12/Q16 范围检查）；`debug_assert!` 在 debug 构建全开。
- **无崩溃**：`--eco-run`、长跑、混沌、故障注入无 panic；`catch_unwind` 仅用于「断言故障被捕获」的测试；损坏存档只报错不 panic。
- **无死锁/卡死**：预留超时自动回收（H-16）；工单「承接超 800 步未完成 = 0」（PL-22）；路径请求在途 ≤1/实体、退避 5–60、黑名单 180；预算耗尽必须产出 `Found/No/Unknown` 三态之一并记录；`Hazard`/`WeatherCell` 上限溢出 `Refused` 不静默丢弃；长跑 `audit_violations=0`。
- **无爆炸**：人口/物种/价格/编年史有界（物种不爆炸/不全灭；价格有界；编年史软上限 600/国）；`loot`/`litter`/`gestation` 数值 lint；单步 > 预算连续 30 步触发降级并如实显示（R-HL §5.3）。
- **三处检查**：debug 断言（每步）、长跑每 400 步、基准末尾；`InvariantReport { population, custody, species, nutrition }` 四项布尔 + `details` 写入报告 JSON。

### 5.4 幽灵人口守卫（PL-22 / L-03 / L-04）

- 每 400 步：`roster alive == roster/rendered/ledger`；`town.pop` 由名册派生且无直接写入者（单写者静态检查 + 运行时断言）；`world.rules` 单一语义（或迁移器）无 V1/V2 双写入者；四本账（人口/物料/物种/营养）平衡；工单「承接超 800 步未完成 = 0」；死亡原因分布/寿终检查；存档中点与期末逐字段一致；长跑输出 `audit_violations=0`。
- 注入测试 FT-16：人为注入「旧代码写 `town.pop`」或「一次死亡两次产粮」必须被长跑守卫当场抓住并输出第一处分歧；测试 `roster_render_count_equal`、`lod_expands_to_ids`、`dead_person_observable`、`icon_uniqueness`、`tool_count_equals_handler_count` 进 CI（PL-08）。
- 压力档抽象人口：仅压力模式存在、HUD 显式标注「抽象」、不进 `LifeArchive`、可确定性展开为 `PersonId`（C-19）；默认档不启用（2000 具名 + 野生动物统计群体）。

### 5.5 数字口径戳检查脚本（DR-04 / PL-09 / PL-17）

- **六档戳**：`【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】` + 行内 `[依据: …]`；原型用 `EV-Pxx（【原型实测】）`；蓝图正文每个数字（≥2 位）必须带戳或 `EV-xx`/`EV-Pxx` 行 ID，例外仅公式内常量；无戳数字视为未验证。
- **脚本检查**（`scripts/check_numbers.cjs` + `verify-notes.cjs`）：① 正文中 `EV-\d{2}`/`EV-P\d{2}` 必须存在于 `evidence-ledger.md`（悬空 → `dangling_ev`；EV-P 缺 fixture/test → `unbound_prototype`）；② 禁用旧数字黑名单（如「9600 万」「SwiftShader 掉帧」未核实项；V1 十年表作基线）；③ 报告字段底线：`git_sha`、`data_hash`、`seed`、`map`、`ticks`、`mode`、`step_ms{p50,p95,p99,max}`、`throughput_sps`、`speed_requested`、`speed_achieved`、`peak_mib`、`save_bytes`、`host.renderer`、`software_renderer`、`warmup`、`batch/threads`、`fixture_path`、`fixture_sha256`、`test_name`；缺任一字段视为无效报告，不得登记 EV-Pxx；④ 文档中 `[待验证]`/`[原型未迁移]` 标签不得删除；⑤ `PERF_BUDGET.md` 与 `evidence-ledger.md` 为唯一数字来源，章节不得自造第二套预算表。
- **验收**：脚本对报告与蓝图正文做检查，CI fail 即阻断；人为把一个数字改成无戳或删一个报告字段应被抓住（自测）。

### 5.6 平衡回归基线

- 每个内容里程碑冻结数值基线表：人口曲线（每 400 tick 采样）、物种存活率、经济指标（价格波动、贸易量、饥荒次数）、政权数、编年史条数、`rules_evaluated_per_tick`；偏离阈值（`[设计初值]`：人口 ±30%、物种存活 ±20%、价格波动 ±25%，M2/M4 校准）需评审并附笔记，不得静默改阈值。
- 前作对照：V2 20,000 步三图期末 224/146/174 人（`EV-05`）仅作历史量级参照，不作阈值；V1 十年 9,958+3,153 人等标【旧构建】。

---

## 6. 里程碑门禁 M0–M6（对应 V1–V6）

> 说明：本种子的 M0–M6 是**验证门**编号（7 个门，M6 为发布复跑门），与草案 16 的 M0–M14 不是同一套；映射见 §6.3。每个门「进入下一阶段」必须通过最小集合；反例即「不算通过」。

### 6.1 门禁总表

| 门 | 对应 Demo | 主题 | 进入下一阶段的最小通过集（命令级） | 关联 16 章里程碑 |
|---|---|---|---|---|
| M0 | V1 | 网格/内核骨架 | `cargo test --workspace`（含 T-WG-01 尺寸断言）+ `bench ca 1024²/2048² --threads 1,8` 逐字节一致 + 守恒 + `alloc_per_step.p95==0` + `verify` 干净 checkout 通过 + 同种子 `wb_headless`/`wb_app` 2000 tick 哈希一致 | M0 骨架 |
| M1 | V2 | 世界生成/确定性回放 | `gen` 金值（1024² 3271、512² 135、2048² 8191、4 style×{0,111,3271}）+ `threads 1 vs 8` + `rehydro` 堵河/修桥 + 5 个脚本 + `bench-gen` 预算 + 数据 lint + `replay --verify` 格式检查 | M1 看得见的世界 |
| M2 | V3 | 生态/内容门 | `validate-content --content C0` 0 error + `--lint` + `eco-run` 10,000 tick（135/136/3271）+ 规则覆盖 + 三组测试 + 内容档性能 + 留种恢复 + 无 NaN/panic/死锁 | M6 生态（+M3） |
| M3 | V4 | 垂直切片门 | 官方三剧本（first-minute/first-accident/first-year）+ 80 年家谱 + H-01…H-13 + 观察器/第一处分歧 + 演出诚实性测试 + `--threads 1,8` + 正式入口（`World::new`） | M2/M3/M4/M5 最小闭环 |
| M4 | V5 | 规模/文明门 | S0–S4 全部 MUST + 1000 年（400,000 tick）长跑审计 0 + 半程读档 + 确定性矩阵 + T-PF-01…07 + 性能门禁 + 幽灵人口守卫 + 倍率如实 | M9/M11/M12/M13 |
| M5 | V6 | 美术/渲染门 | 72 张截图 + 10 条自动测试 + 演出诚实性 + 调色板/图集/图标 + 帧率 + 图层/渲染 LOD 不改哈希 + 人工走查表 | M14 打磨 + M1 渲染 |
| M6 | 复跑 | 发布收口 | V1–V6 在当前 build+`data_hash` 全部重跑 + `verify.ps1` + 跨平台 L2 结论 + FT-01…16 全过 + 压力档 + 数字戳检查 + 证据台账一致 | M14 发布 |

### 6.2 各门「不算通过」的反例

- **M0 不算通过**：单测全绿但 threads 1 vs 8 哈希不同；只在 debug 断言、release 长跑无显式审计；用原型数字冒充正式内核结果（未带 fixture+test+差异说明）；删掉/绕过 `size_of::<CellFields>()==16` 断言；只在 512² 通过。
- **M1 不算通过**：改了生成算法不升 `gen_version`；金值靠 `cargo insta` 无脑接受更新；只跑 1 线程；只测 512² 不测 1024²/2048²；只比期末哈希不看 `GenStats.ms_by_step`；堵河不测修桥；雨影只测生成不测编辑。
- **M2 不算通过**：测试数量多但新规则无 `rule_hits`；用白名单掩盖大量未触发规则；只跑 1,000 tick；没有留种恢复；把 `[设计估算]` 当实测；内容卡片缺字段但 `validate` 未拦；`eco-run` 有 panic 但被 `catch` 吞掉；只有 C0 却宣称 C2 达标。
- **M3 不算通过**：497 项测试全绿但玩家分不清画笔（前作）；截图好看但点开查不到原因；`first-accident` 只能看到「龙在飞」看不到 6 状态与失败理由；只跑 headless 不跑正式入口；demo 走私有构造器绕过 `World::new`；用 V1 旧数当基线；一生只能看到期末状态、死者不可查。
- **M4 不算通过**：只跑 4,000 tick 十年就当「国家」；放宽容差/阈值到通过；只用 1 个种子；`speed_achieved` 不如实显示；只期末核对不每 400 步；把「抽象乡民」进默认统计；1000 年只跑一次不存读续跑；用「测试数」代替 S0–S4 断言；只报 FPS 不报步耗时。
- **M5 不算通过**：截图缺视口/时段/缩放；用密度图/乘数冒充人数；图标由手写清单而非注册表；跨机阈值放宽到「看起来差不多」；帧率高但倍率不达标仍宣称达标；切换图层改变模拟哈希；只跑一种 GPU 驱动不记驱动族。
- **M6 不算通过**：引用旧构建数字；demo 未在当前 build 重跑；只过提交级子集；把 `[未运行]` 写成通过；测试数/通过率作为交付证据；`verify.ps1` 未在干净 checkout 跑过；跨平台差异无结论说明；数字戳/证据台账有悬空引用。

### 6.3 与 16 章里程碑（草案 M0–M14 / R1 任务书 M0–M9+C/A/V）的映射

| 本种子门 | 草案 16 | R1 任务书（§16 章必改） |
|---|---|---|
| M0 | M0 骨架 | M0 骨架 + M1 网格/元素/气候（部分） |
| M1 | M1 看得见的世界 | M1 世界生成 + M7 存读档/确定性/回放（部分） |
| M2 | M6 生态（+M3 一条关系） | M2 网格/元素/气候 + M4 生态账本 + C1 物种 40→120 |
| M3 | M2/M3/M4/M5 | M3 具名个体 + M5 劳动/建造/物流 + V0 垂直切片门 |
| M4 | M9/M11/M12/M13 | M6 聚落/政权/外交 + M8 文化/宗教/历史 + M9 最小可玩闭环 + C2–C4 |
| M5 | M14 打磨与发布 + M1 渲染 | A1–A3 美术 + M9 渲染/UI + V4 跨平台 |
| M6 | M14 发布 | V4 发布前一致性 + C6 Mod/编辑器（可选后置） |

> R1 须二选一：① 以本表 V1–V6/M0–M6 作为 26 章主编号，16 章 V0–V4/M0–M14 保留并在 26 章映射；② 以 16 章为准并反向映射本表。**不得两套编号并存而不给映射**（R1 任务书 §2.27 已要求「若不一致以 16 为准并在本章映射表对齐」）。

---

## 7. 与 research-prior-lessons 的教训映射

### 7.1 根因 L-xx → 本方案对应门禁/用例

| 根因（R-PL §2） | 前作表现（证据摘要） | 本方案对应 | 门禁 |
|---|---|---|---|
| L-01 双真源/「注册了没接线」 | 规则、数据、界面三套账本；手写清单漏 16 项共用图标入口 | CN-03/05/09/11；AR-06/07/16；注册表生成测试（`every_relation_has_three_groups`、`icon_count_equals_registry`） | M2/M5 |
| L-02 模拟—视图边界/多内核镜像 | 一份世界被复制成多份可写数据 | 正式入口 `World::new` 唯一；`wb_headless` 与 `wb_app` 同源同哈希；DA-01/04 | M0/M3 |
| L-03 身份模型/两套人口账 | 人变成槽位/数字/代表人物；`town.pop` 直接写 | 幽灵人口守卫（§5.4）；FT-16；H-39；AR-11/12/13；FT-05 槽位复用 | M4 |
| L-04 规则双轨/幽灵人口 | V1/V2 同构建、旧写入者制造幽灵人口 | `world.rules` 单一语义；CN-10 迁移；FT-16；DA-09 | M2/M4 |
| L-05 时序/截止点/批次可观察性 | 正确性藏在「第 40 步先吃粮还是先到货」 | `FirstDivergence` 五项；阶段 checksum；DA-02；T-PF-03；H-05/H-23 | M1/M3 |
| L-06 存档/数据契约 | 白名单、硬上限、多版本并存代价 | DA-06/09/14/15；FT-07/08/15；`replay --verify`；`migrate()` 显式补默认 | M1/M4 |
| L-07 广度先于深度 | 核心「查一个人一生」未先做垂直切片 | V4/M3 垂直切片门先于内容量产；OE-01…03；V3 只到 C0 | M3 |
| L-08 研究原型与产品实现脱节 | 实验证明的东西没变成代码约束 | DR-06 原型迁移门：fixture+test+差异说明或 `[原型未迁移]`；V1 原型对照值不作阈值 | M0 |
| L-09 写死上限/规模天花板 | 为跑通写的常量变成架构 | 四档预算表（C0/C1/C2 × 小/默认/大/压力）；压力档；`bench --content`；V5 1000 年 | M4 |
| L-10 性能口径混淆/测量缺口 | FPS 高不代表倍率达标；旧成绩不是当前结果 | 四口径分开报（步耗时/帧率/实测倍率/吞吐）；`speed_requested/achieved`；T9 报告字段；P95 退化 >10% 阻断 | M4/M5/M6 |
| L-11 测试数量 ≠ 行为正确 | 497 项测试全绿仍分不清画笔；阈值/清单失真 | 两张清单为零（§1.4）；注册表生成测试；三组因果；FT-01…16 必须被不变量捕获；`assert_fault_is_caught`；不报通过率 | 全部 |
| L-12 数字/文档/结论漂移 | 旧构建、旧规则、旧口径继续引用；两套 bench 表 | `evidence-ledger.md` 唯一来源；六档戳 + EV-P；§5.5 数字口径戳检查脚本；DR-02/DR-04 | M6 |
| L-13 验证/发布/交接链断裂 | 「能打开」「冒烟通过」「路线图勾选」被当成完成 | `verify.ps1` 干净 checkout；demo 通过 ↔ 里程碑状态绑定；M6 复跑；DoD 六条 | M6 |
| L-14 多入口手工同步 | 加模块改四处、加字段改六处 | 注册表派生测试/图标/工具栏/参数面板（T-PW-10、AR-06）；`SystemId`/字段注册表唯一来源 | M2/M5 |
| L-15 规则散落硬编码 | 扩展成本随内容线性上升 | 数据 DSL + 内容卡片 + 三组测试骨架 + CN-01…12；新增物种 0 行 Rust | M2 |
| L-16 多智能体并行协作/文档过载 | 写作用域、提交基线、「读不完的字」 | 本种子一页 demo 卡 + 机器可读 JSON；目录约定 §8.1；R1 单点融合 | — |
| L-17 呈现层「看起来像」优先于「就是」 | 密度图、乘数、槽位相位、看不见的龙 | AR-11…16；演出诚实性测试（PL-20）；`first_accident_perception_matrix`；截图矩阵 | M3/M5 |
| L-18 反馈回路滞后/验收标准未校订 | 玩家在「做完很多」之后才第一次当裁判 | 每门 demo 剧本 + 验收五问 + 三剧本进 verify；连续两门不过先缩范围（PL-14） | 全部 |

### 7.2 保留做法 K-01…K-16 的落地

- K-01 派生随机键 → `stream(seed, sys, entity, tick, salt)` + 计数器入档；T1 属性测试 `stream()` 同键同值异键低相关。
- K-02 成对因果实验与正对照 → 三组因果（触发/阻止/迟到失败）+ `FirstDivergence`；T-WX/T-HZ 的「组」列。
- K-03 长跑对账/守恒 → 四本账 + 每 400 步 + `audit_violations=0`；DA-06。
- K-04 中途存读逐字段比较 → FT-07、DA-06、H-12、T-PF-06。
- K-05 固定种子/命令复跑 → `seeds.ron` + `wb_headless scenario/longrun/bench`；DA-03。
- K-06 分块/活跃集/LRU/RLE → V1 脏块跳过逐字节一致；DA-11 积分等价；H-11 有界。
- K-07 疆域局部重算 + version → T-WG-13 `rehydro` 溢出升级；H-36。
- K-08 分层寻路 → V1 A*/流场基准；T-PF 路径指标；FT-01/FT-11。
- K-09 观察者「原因可查」 → V4 观察器 3 次点击；OE-01…03；AR-13。
- K-10 统一循环与关系表 → H-03/05；三组测试；阶段 checksum。
- K-11 实物保管事务与工单状态机 → H-14…H-24；FT-01/02/06。
- K-12 冻结基线/可复现实验 → `gen_golden.json`、`evidence-ledger.md`、EV-P fixture+test。
- K-13 决策笔记 → R1 每章决策记录；demo 通过附测试输出/基准数字/截图路径。
- K-14 独立审查 + 逐条裁决 → R3 技术验证按本种子逐条核验；反例清单 §6.2。
- K-15 验收五问/叙事化验收 → 每门手工走查表 + 三剧本 + V5 S0–S4 叙事。
- K-16 离线可复现交付 → `verify.ps1` 干净 checkout；跨平台 L2 结论；截图按 GPU 驱动族分目录。

---

## 8. 目录约定、输出 Schema 与开放问题

### 8.1 目录约定（R1 任务书 §2.27 要求）

```text
demos/                 # ScenarioFile（V1–V6、三剧本、S0–S4 脚本）
cases/                 # 用例夹具（三组因果、T-WG/WX/H 数据驱动夹具）
fixtures/              # 固定种子/初始条件/编辑脚本/gen_golden.json/art_baseline
screenshots/           # 72 张截图矩阵 + 提交级子集 + 驱动族目录
reports/bench/         # bench JSON（含必填字段与 invariants）
reports/content/       # validate-content --report 输出
docs/evidence/         # demo 输出（trace/events/metrics/asserts/manifest）与 walkthrough
docs/evidence/legacy/  # 前作历史对照脚本与数字（DR-08，不进构建链）
docs/coverage-map.md   # 01 MUST ↔ 用例 ID 映射（脚本生成）
```

### 8.2 ScenarioFile / MetricsReport / TraceEvent

- `ScenarioFile { rng_seed, size, style, content_tier, commands[], ticks, assertions[], expect_events[], metrics[], screenshots[], checkpoints[] }`（RON；`commands[]` 固定顺序，含 `tick/issuer/CommandKind`；`assertions[]` 引用用例 ID）。
- `MetricsReport` 必填：`git_sha`、`data_hash`、`content_hash`、`seed`、`map`、`ticks`、`mode`、`content_tier`、`step_ms{p50,p95,p99,max}`、`throughput_sps`、`speed_requested`、`speed_achieved`、`peak_mib`、`save_bytes`、`host.renderer`、`software_renderer`、`warmup`、`batch/threads`、`fixture_path`、`fixture_sha256`、`test_name`；过程指标：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier{L0,L1,L2,L3}`、`active_chunks`、`spatial_rebuilds`、`deferred_evals`、`elem_backlog`、`weather_cover_blocked`、`hazard_budget_exceeded`；不变量：`invariants{population,custody,species,nutrition,details}`；`audit_violations`。
- `TraceEvent { tick, phase, seq, kind, actor, target, reason, candidates[], denied_reason, parent_event_id }`（只追加；`Fact` 与 `Narrative` 标志分离）；`FirstDivergence { observer, tick, action, event, resource_delta }`。
- 输出目录结构：`<out>/{trace.jsonl, events.log, metrics.json, asserts.txt, manifest.json, screenshots/}`；`manifest.json` 含 build/`git_sha`/`data_hash`/`fixture_sha256`/host/命令原文，供复现。

### 8.3 失败诊断与复现

- 失败即输出：种子、首个分歧 tick/阶段/字段、`FirstDivergence` 五项、两份存档、完整命令；`replay --diff` 定位；保留失败前最近检查点（草案 14 §0.7）。
- 复现命令写进 `asserts.txt` 与 CI 日志；不得「提高容差」了事；`[波动]` 项标注环境不稳定并复测三次取 P95 中位数。

### 8.4 开放问题（建议主进程/R1 写入 INBOX 或裁决）

1. **编号冲突**：V1–V6（本种子/R-SA）vs V0–V4（R1 任务书/PL-12/草案 16）vs M0–M14（草案 16）vs M0–M9+C/A/V（R1 §16）——须在 R1 前冻结一套主编号与映射（§0.2/§6.3）。
2. **1000 年长跑可行性**：400,000 tick × P95 4 ms ≈ 26.7 分钟纯模拟预算（默认档），加 2048² 对照与存读对比，weekly 是否可接受；是否需要「宏观 1000 年 = 40,000 tick × 10 倍时间步」的替代口径（当前未定义，不得擅设）。
3. **种子 31337 压力档**：DR-05 不沿用 20 万抽象乡民作默认；压力档是否保留、如何显式标注与展开。
4. **`PERF_BUDGET.md` 尚未产出**（D-10）：本种子所有性能数字为 `[设计初值]` 或原型对照；R1 须在 13 章定稿后回填 EV-P。
5. **C0 内容基线**：40 物种/1,000 规则为草案现状；148 候选生物与 26 生境/24 元素/41 神力/128 图标的 C0→C1→C2 排期由 16 章内容里程碑定。
6. **`T-WX-06` 容差**：活跃/休眠 vs 全精算要求「`world_hash` 一致或记录容差并说明」，与 D9 严格等价存在张力；建议按 D12-08：能做到严格等价才启用积分，否则延迟结算。
7. **人工走查人力**：每门手工走查（验收五问 + 六视口 + 三剧本）需排期与记录模板。
8. **`prototype/render-demo`** 结果未回填：需按 DR-06 补 fixture+test+差异说明或标 `[原型未迁移]`。

### 8.5 当前状态诚实表

| 资产 | 状态 | 证据 |
|---|---|---|
| `prototype/sim-core`（CA/空间/A*/流场/RNG/存档/调度） | `[原型通过]` | `prototype-results.md`；`results/run1–3.txt`；11 单测全过；全部校验 PASS；i7-12700H/20T·Win11，3 次取中位，约 50% 背景负载 |
| `prototype/render-demo`、`prototype/script-bench` | `[原型未迁移]` | 源码存在，`prototype-results.md` 未回填结果 |
| 正式内核 `wb_*` crate | `[未运行]` | 尚未实现 |
| V1–V6、T-WG/T-WX/H/DA/CN/AR/FT/S/OE 用例 | `[未运行]`（V1 的对照值除外） | 本种子只做登记与定义，不声称通过 |
| 前作 V2 基线（EV-05） | 历史对照 | 224/146/174 人、5.2–5.9 MB；仅作量级参照 |
| 前作 V1 十年数字 | 【旧构建】 | 不得作基线（DR-02/C-19） |

### 8.6 给 R1 融合者的最小动作清单

1. 在 26 章开头放 §0.2 与 §6.3 的编号映射表，声明主编号；与 14/16 对齐命令名（`wb_headless scenario/longrun/bench/replay/fault/chaos/validate-content`）。
2. 把 §1 分层表并入 14 章（L0/L0'/L8/L9 与工具/耗时预算）；把 §3 用例目录作为 26 章主表或 fusion-notes 附表（保留全部编号与「自动/人工」列）。
3. 把 §2 的 V1–V6 写成 26 章 §1 主节（每个含命令、输入、期望、输出、通过判据、当前状态）；把 §6 的门禁表与反例写成 §「里程碑门禁」。
4. 把 §5.5 数字口径戳检查、§5.4 幽灵人口守卫、§4 确定性套件写成可执行门禁条目；把 §8.1–8.2 目录与 Schema 写成接口契约。
5. 把 §7 教训映射做成 15/14/16 的交叉索引列（每条 L-xx 至少 1 个门禁 + 1 个用例名）。
6. 把 §8.4 开放问题写入 INBOX 并请主进程裁决；**不得**把 `[未运行]` 写成通过，不得删 `[原型未迁移]` 标签。
