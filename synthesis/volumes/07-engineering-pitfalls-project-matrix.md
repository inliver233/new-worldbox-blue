# 第 07 册：工程化、避坑红宝书与项目评测矩阵

> 分册定位：本册是《世界模拟与上帝模拟架构与经验大全》的**工程化与选型收口册**：把专题 20 的工程实践、全部 20 个专题的“避坑/局限/结论/行动项/覆盖缺口”、43 份项目 `SUMMARY.md`、蓝图研究（`research-prior-lessons.md` 的 `L-01…L-18` / `K-01…K-16` / `PL-01…PL-25`、`00-baseline-review.md` 的 `GAP-01…GAP-24` / `C-01…C-27`、`evidence-ledger.md`、`PERF_BUDGET.md`、`prototype-results.md`、`DEMO_VALIDATION_PLAN.md`）与只读草案 `14-测试与验证策略.md` / `15-经验教训清单.md` / `16-里程碑路线图.md`，压缩成四件可直接使用的工具：**工程化施工规范（§1）、43 目标评测矩阵（§2）、分阶段学习路径（§3）、66 条避坑红宝书（§4）**；并给出失败项目复盘（§5）、未解问题清单（§6）与里程碑门禁索引（§7）。
>
> 来源边界：43 份 `SUMMARY.md` 全部读取关键字段（技术栈/规模/架构范式/一句话定位/成熟度/五大精华/避坑 Top3/置信度与精读指数）；专题 20 主文与附录全文通读，其余 19 个专题读取“一句话结论、执行摘要、避坑清单、行动项、覆盖缺口”并按需回查片段；`research-prior-lessons.md` 的 `L-01…L-18`、`K-01…K-16`、`PL-01…PL-25` 与 `DEMO_VALIDATION_PLAN.md` 的 §0–§2、§6–§8 全文通读；`prototype-results.md`、`evidence-ledger-SUMMARY.md`、`PERF_BUDGET-SUMMARY.md` 与 `PERF_BUDGET.md` 实测表通读。本册**未运行任何被调研项目**，也未运行新代码；所有性能数字一律来自 `PERF_BUDGET.md` / `evidence-ledger.md` 的 `EV-P` 条目，所有源码锚点均为 `project_id:path:line`（专题 20 已核验的 92 条锚点优先；仅报告来源的标 `[报告]`）。
>
> 状态戳约定（DR-04 / DR-02）：前作数字使用六档主戳 `【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`（旧规则叠加 `·旧规则`）；原型实测按 `PERF_BUDGET.md` 写 `【原型实测·开发机】` 并带硬件/负载注记（i7-12700H/20T·Win11、rustc 1.100.1 release、测试期约 50% 背景负载，`[波动]` 项只按量级使用）；未实测的预算写 `[推断]` / `[待验证]`；设计建议写 `[设计]`。与裁决一致：`A-01` 16 B/格热层、`A-02` 稀疏元素层、`A-03` `p = v/40` 尺度换算、`D-01` 分层字段注册表、`D-02` L1/L2/L3 确定性分级、`D-03` 内核显式 SoA + Bevy 0.20.1（或锁 `=0.18.1`）视图层、`D-04` P2 主机排序锁步、`D-05` T0–T3 经济、`D-06` 8×8 空间桶与 A*/流场、`D-07` 三层生态、`D-08` 轻物理+数据表、`D-09` 脚本边界、`D-10` 性能数字唯一来源 `PERF_BUDGET.md`；`C-01…C-04`、`DR-01…DR-08`。

## 本册导读

全册围绕十个问题展开，读者可按角色与阶段跳读：

1. **为什么工程化是“玩法能不能长大”的问题，而不是洁癖？** 43 个项目的成熟度两极、前作 18 条根因 `L-01…L-18` 与七条工程铁律 `E-1…E-7`（§1.1–§1.2）。
2. **代码怎么分、依赖怎么锁、profile 怎么开？** 16 个 crate 的职责与单向依赖图、`wb_sim` 零引擎断言、`dev/release/bench` 三套 profile 与工具链锁定（§1.3–§1.4）。
3. **测试怎么分层、属性和快照怎么用、契约怎么驱动？** T0–T9 金字塔、`proptest` / `insta` 规则、契约清单→测试名映射、正式入口纪律（§1.5）。
4. **确定性、存档、回放怎么每次提交都跑？** L1 硬门禁、双实例逐 tick 对拍、`state_hash` 清单、存档中点往返、`replay --verify` 与 `FirstDivergence`（§1.6）。
5. **性能怎么量、基准怎么比、数字怎么不漂？** 四口径分开、PL-17 报告字段、`speed_achieved` 公式、同机同构建 P95 回归门、`PERF_BUDGET` / `evidence-ledger` 唯一来源（§1.7）。
6. **内容校验、`verify` 与 CI 到底要哪些步骤？** 严格/宽松/告警三档校验、未读字段与死配置审计、`verify` 伪代码、提交级/夜间/周与发布三级流水线与预算（§1.8）。
7. **代码规范、文档生成、日志诊断与崩溃上报怎么落地？** `fmt/clippy/forbid unsafe`、`gen-docs --check`、`last_verified_commit`、`tracing`+限频告警+panic hook 崩溃报告、社区治理最小集（§1.9）。
8. **43 个项目各学什么、避什么、先读谁？** 完整 43 行评测矩阵 + 扩展项目简表 + 六桶聚类（§2）；按技术栈（Rust+Bevy / C#+Unity / C++ / TS/JS / Java / Python / Lua/Zig）与按目标（网格物理、AI 调度、宏观历史、数据/Mod、渲染美术、测试治理）的学习路径（§3）。
9. **哪些坑绝不能踩？哪些项目为什么失败？哪些问题还没答案？** 66 条避坑红宝书（8 类，§4）、Citybound / Porcupine / Worlds / LLM 原型 / 前作万象群岛复盘（§5）、18 条未解问题与前沿线索（§6）。
10. **什么时候算过关？现在该做什么？** M0–M6 验证门与验收清单索引（§7）、Must/Should/Nice 落地清单、两篇 Agent Note 草稿与开放冲突（§8–§10）。

**最短路径**：

- 只想知道“现在开工要做什么”：读 §1.2 → §1.3 → §1.8 的 `verify` → §7.2 的 M0 检查表 → `## 自研落地清单` 的 Must。
- 内核/模拟实现者：读 §1.5–§1.7、§2 中 `06/16/17/13/20/21` 行、§4 的 B/C/D 类、§7。
- 渲染/美术/工具方向：读 §2 的 `01/02/04/05/25/14` 行、§3.2 渲染美术路径、§4 的 H 类与 A 类。
- Mod/数据/LLM 方向：读 §2 的 `18/14/12/31/33/35/36/28/29/30` 行、§3.2 数据/Mod 路径、§4 的 D/F 类。
- 主进程/裁决者：读 `## 执行摘要`、§8 开放冲突、`## 本册决策记录建议` 与 `## 参考来源索引`。

**与其它分册的衔接**：参考架构总图与 crate 职责的论证见第 01 册；网格/元素/气候的工程细节见第 02 册；时间、AI、寻路的测试预算见第 03 册；文明/经济/生态/叙事见第 04 册；架构范式与性能并发展开见第 05 册；数据/存档/Mod/工具链见第 06 册。本册只保留“验收与避坑所必需”的契约摘要，不重复算法推导。

## 执行摘要（≤800 字）

**一句话结论**：把《新世界盒》的工程化收敛为“**一个分层 workspace + 一条 `verify` 二值门禁 + 三条红线（确定性 L1、存档往返/迁移、内容加载校验）+ 一套带戳的数字与证据台账**”；用 66 条红宝书做设计/评审的负向清单，用 43 项目矩阵做选型与阅读顺序的正向清单，把前作 18 条根因挡在 M0–M6 门禁之外。

**核心判断（均有专题或裁决支撑）**：

1. **工程化不是堆 CI，而是让四类失败在最早阶段二值失败**：契约漂移、确定性破坏、存档破坏、内容静默错误。M0 只强制五件事（fmt+clippy、纯函数单测、确定性双实例 2000 tick、存档往返、内容加载校验），V0 垂直切片后再加场景/长跑/迁移/基准/契约（专题 20 冲突 1；§1.1）。`02-gaia-maker` 的 CI 跑 `cargo test` 却 0 测试、`10-project-porcupine` 17 个测试文件仍有 `Parameter.ToJson` 只写首键，证明“有测试文件/有 CI 配置”不是质量（`02-gaia-maker:.github/workflows/ci.yml:20-28`、`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`）。
2. **内核零引擎、`wb_headless` 与正式入口同源**：`wb_sim` 不得依赖 Bevy/winit/wgpu，`cargo tree` 进 `verify`；`wb_headless scenario/longrun/bench/replay` 必须走同一个 `World::new`（`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`17-project-alice:tests/determinism_tests.cpp:95-119`；D-03）。
3. **确定性首版只承诺 L1**：同构建×同平台×同种子×同命令 → 逐字节一致；L2 跨平台是目标而非首版门禁；L3 全定点只给锁步热点。测试矩阵固定 threads 1/8、batch 1/2/5、镜头/渲染/UI 无关、LOD 切换不改哈希（D-02；§1.6）。
4. **性能数字只有一个来源**：`PERF_BUDGET.md` / `evidence-ledger.md` 的 `EV-P`。原型实测 1024² 全图 CA 1.79 ms/tick、2048² 7.74 ms/tick（占大档 8 ms 整步预算 96.8%），脏块跳过 0.080–1.54 ms，8 线程 4.65–5.25×，空间查询 1.03–1.11 µs，短 A* 8.6 µs/长 A* 381 µs，流场建场 1.96 ms，相位分组调度 0.103 ms（`【原型实测·开发机】` EV-P01…P16；§1.7）。结论：全图精算不可行，必须活跃块 + 远区积分；`bench` 四口径分开、请求倍率≠达成倍率。
5. **内容默认严格失败**：内建 RON 用 `deny_unknown_fields` + 引用完整性 + 处理器覆盖 + 图标唯一 + 未读字段/死配置报告；Mod overlay 可声明 `schema_version` 走迁移，失败则禁用并显示原因，绝不静默半加载（专题 20 冲突 2；§1.8）。
6. **43 项目两极**：工程范本看 `14/13/17/23/33/01/20/36`；机制蓝本看 `06/16/07/09/12/18/25/27`；反面教材看 `10/11/08/19/29/30/05/26`。矩阵给出每项的“精华 Top3 / 避坑 Top3 / 用途 / 难度 / 精读指数”（§2）。
7. **前作死因要变成门禁，而不是口号**：`L-01` 双真源→单一注册表+覆盖测试；`L-02` 多内核镜像→同源入口+只读快照；`L-03` 身份槽位→稳定 u64 ID+名册唯一来源；`L-04` 双轨规则→单一语义+迁移器；`L-07` 广度先于深度→V0 垂直切片门；`L-11/L-12/L-13`→契约测试+证据台账+`verify`；`L-14`→schema 生成；`L-17`→演出诚实性测试；`L-18`→每门 demo 与停止规则（§5；`DEMO_VALIDATION_PLAN.md` §7.1）。
8. **开放问题集中在 5 处**：Story Sifting 零实现、影响图低置信、HPA*/JPS 稀少、LLM 规模化未实测、GPU 权威 CA 无案例；另有 L2 跨平台、2048²×100× 倍率、WorldBox 内部不可见、1000 人以上 LLM 成本、PathQueue 预算冲突（§6；§8）。

**首要动作（M0 第一周）**：建 workspace 与依赖方向断言；落 `verify` 最小流水线；建 `wb_headless` 三入口 + 证据包；冻结字段/文案/SystemId 登记与 `evidence-ledger` 样例；把 66 条红宝书转为 PR 评审清单；按 §7.2 的 M0 检查表逐项打勾。**本册开放冲突 7 条见 §8，供主进程裁决，不自行改写其他文档。**

---

## 1. 工程化：把纪律做成机器门禁

### 1.1 成熟度的两极与工程化的目标

43 个被调研项目在工程成熟度上呈明显两极，这不是“大项目才有工程”的问题，而是“是否把纪律固化成机器可检查物”的问题：

| 阵营 | 代表项目 | 可复制的工程事实 | 锚点 |
|---|---|---|---|
| 工程范本 | `14-space-station-14` | 20+ CI、YAML Linter 起真实 server/client 校验全部原型、310 个集成测试、BenchmarkDotNet、分析器/源码生成 | `14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`14-space-station-14:.github/workflows/build-test-debug.yml:53-61` |
| 工程范本 | `13-widelands` | 13 条 CI；`regression_test.py` 用随机 `--homedir` + `--fail-on-errors` 跑场景地图与存读循环；同步流 200 ms MD5 + `.wse` 失步报告 | `13-widelands:regression_test.py:178-181`、`13-widelands:src/logic/game.h:67-107` |
| 工程范本 | `17-project-alice` | 单一 `dcon_generated.txt` 生成 SoA/序列化/校验/checksum 标签；双实例逐 tick 对拍；1826 天存读等价 | `17-project-alice:tests/determinism_tests.cpp:95-119` |
| 工程范本 | `23-thrive` | xUnit 纯 C# 快测 + gdUnit4 引擎内测双栈；更新期禁止创建实体；内建 benchmark 不进默认测试 | `23-thrive:doc/testing.md:12-21`、`23-thrive:src/general/base_stage/WorldSimulation.cs:358-367` |
| 工程范本 | `33-zhulu-rebuild` | 零依赖 41 套件控制台测试；补丁登记表 + 启动 `Harmony.GetPatchInfo` 回查；v5 分区快照 + 原子写 + 3 代备份 | `33-zhulu-rebuild:Tests/TestRunner.cs:38-50`、`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70` |
| 工程范本 | `01-ashfolk` | 370 测试文件/2089 个 `it` + Playwright；zod 边界；生成指纹 + 知情 UI；作者自述痛点（三处手工同步） | `01-ashfolk:docs/plan.md:67-68`、`01-ashfolk:src/generation/generation-fingerprint.ts:45-60` |
| 实锤反例 | `02-gaia-maker` | CI 跑 `cargo test` 但源码 0 测试；`FixedUpdate` 用 `Time<Real>` 自门控；RON 冗余项被 serde 静默忽略；`RandomRange(mean-d..=mean-d)` | `02-gaia-maker:.github/workflows/ci.yml:20-28`、`02-gaia-maker:src/planet/misc.rs:118-121` |
| 实锤反例 | `08-dwarfcorp` | `catch (Exception) { }` 吞整个更新系统异常；`ElapsedGameTime.Milliseconds` 取毫秒余数驱动世界钟；后台线程建 GPU 网格 | `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232`、`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71` |
| 实锤反例 | `10-project-porcupine` / `11-porcupine-fork` | 17/22 个测试文件仍掩盖 `Parameter.ToJson` 首键即返回、`JobQueue` 先删后判、`NeedState` 死分支、`TemperatureDiffusion` 恒真重建 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`、`11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160` |
| 实锤反例 | `29-phos` / `30-worldbox-llm` | 无测试无 CI；提示词枚举与引擎枚举两套名；LLM 直接写状态；无持久化/超时/鉴权，公共部署成共享 Key 消耗器 | `29-phos:backend/app/services/ai_service.py:866-870`、`30-worldbox-llm:server.js:288-295` |
| 实锤反例 | `05-stella-dei` / `26-worldengine` | 并行写-写竞争被注释“几乎看不出”合理化；README 宣称雨影而代码未实现；8 个 `is_applicable()` 未调用 | `05-stella-dei:src/simulation/planet.zig:466-472`、`26-worldengine:worldengine/simulations/precipitation.py:31-45` |

**工程化的目标**：不是把所有项目都做成 SS14，而是让四类最贵的失败在**最早可发现的阶段二值失败**，并把“怎么证明做对了”固化成可重跑的证据：

1. **契约漂移**（加字段/改枚举/改事件顺序/改存档段）：在编译期或加载期失败；
2. **确定性破坏**（并行写、遍历顺序、随机消耗、浮点、镜头/LOD 耦合）：在每次提交的 `replay --verify` / 双实例对拍失败；
3. **存档/迁移破坏**：在样例档往返与 8 种损坏变体测试失败；
4. **内容/配置静默错误**（缺字段、悬空引用、无处理器、图标缺失、死配置、未读字段）：在 `validate-content --strict` 失败。

**分层门禁（采纳专题 20 冲突 1 的裁决建议，与 `DEMO_VALIDATION_PLAN.md` §1.3 一致）**：

- **M0–V0 前只强制五件事**：`cargo fmt --check` + `clippy -D warnings`、纯函数单测、确定性双实例 2000 tick 哈希一致、存档往返、内容加载校验。理由是 `23-thrive` 的快测可在秒级反馈、`17-project-alice` 的确定性矩阵是性价比最高的两件套，而 `02-gaia-maker`/`05-stella-dei` 证明小原型不靠重 CI 也能产出研究价值——但一旦进入产品线（要 Mod、要回放、要联机、要长跑），门禁收益随复杂度指数上升。
- **V0 垂直切片通过后再加**：T4 官方入口三剧本场景集成、T5 长跑守恒、样例档迁移、T7 基准回归、契约测试映射；**夜跑/周跑**跑全矩阵；**发布门**跑干净机器冒烟。
- **不用测试总数当质量指标**：指标只有两个——`01` 每条 MUST 的“验收方式”都能映射到至少一个用例 ID 或截图（`docs/coverage-map.md` 由脚本生成），以及“未覆盖清单为零”。`10-project-porcupine` 的 17 个测试文件、`11-porcupine-fork` 的 22 个测试文件、`22-sands-of-rust` 的 `1+1=2` 占位证明测试数量与契约覆盖无关（`DEMO_VALIDATION_PLAN.md` §1.4；专题 20 冲突 6）。

### 1.2 七条工程铁律（E-1…E-7）

以下七条把专题 20 的 14 条共识（C1–C14）压缩为可检查的规则。每条给“规则—反例—机器检查点—对应裁决/章节”。

| # | 铁律 | 正例与反例 | 机器检查点（进 `verify` 或 CI） | 对应裁决/章节 |
|---|---|---|---|---|
| E-1 | **单一真源与生成式契约**：凡是“多处必须一致”的东西（帧字段、存档段、枚举、协议、工具清单、钩子表）只允许一份定义，其余由生成或启动断言产生 | 正：`17-project-alice` 的 `dcon_generated.txt`、`12-mindustry` 注解生成、`36-df-structures` XML IDL、`33` 补丁登记；反：`01-ashfolk` 帧字段要改 `frame.ts`/`FrameBuilder`/`frameBuffers` 三处，漏一处即 detached buffer；`32-worldbox-mcp` 工具数手写 6 处漂移 3 次 | `gen-docs --check` 无脏 diff；`check-anchors`；字段/枚举登记表出现次数=1；改生成物必须同 PR 改源；`docs/coverage-map.md` 生成 | `L-14`、`L-01`、`C1`；专题 20 §共识 C1；§1.3 登记表 |
| E-2 | **内核零引擎、无头与正式入口同源**：`wb_sim` 不依赖 Bevy/winit/wgpu/IO/脚本/网络；`wb_headless` 不另写简化内核，与 `wb_app` 共用 `World::new` | 正：`06-rim-rs` 的 `rimworld_sim` 只依赖 `rimworld_defs/thiserror/serde`；`17` headless 与真实对局共用主循环；反：`05-stella-dei` 模拟内嵌 GL 无法无头，`02-gaia-maker` 的 `FixedUpdate` 自门控 | ① `cargo tree -p wb_sim` 不得出现 `bevy/wgpu/winit`；② 同种子 `wb_headless` 与 `wb_app` 2000 tick 哈希一致；③ 测试禁止绕过 `World::new`（静态扫描） | `D-03`、`L-02`、`L-08`；`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14` |
| E-3 | **一条 `verify`，失败二值、证据落盘**：从干净 checkout 一条命令跑完并输出证据包 `{git_sha, data_hash, rustc, host, results}`；失败即阻断，不接受“口头通过” | 正：`13-widelands` `regression_test.py` 随机 homedir + `--fail-on-errors`；`33` `TestRunner`；`23-thrive` `Scripts -- test/check`；反：前作 `L-13` 冒烟=完成、路线图勾选=完成；`32-worldbox-mcp` 0.3.0–0.3.3 DLL 从未加载而日志无异常 | `scripts/verify.ps1` / `scripts/ci.ps1` 退出码=0；每步输出 `out/*.json`；干净 checkout 跑通；证据包含构建哈希与命令原文 | `L-13`、`K-16`、`PL-11`；§1.8 |
| E-4 | **测试打契约，不打数量**：契约清单列出每个模块的不变量并映射到测试名；新增 bug 必须附“先失败后通过”的反例测试 | 正：`33` 的 `ModifierPipelineEquivalenceTests`/`SchemaV5Tests`/`PatchRegistryTests`；`27-neighborly` 的可逆规则漏洞恰是反面；反：`10` 的 `Parameter.ToJson` 往返失败、`11` `NeedState` 死分支、`27` `remove_social_rule` 误调 `add_rule` | 契约→测试映射 CI 检查缺测；测试名包含契约 ID；PR 模板要求“本改动改变了哪条契约” | `L-11`、专题 20 冲突 6；`27-neighborly:src/neighborly/helpers/relationship.py:204-208` |
| E-5 | **确定性/存档/内容三条红线每次提交**：L1 逐字节一致之外不承诺；存档走版本头+迁移链+样例档；内建内容严格失败 | 正：`17` 双实例逐 tick + 存读等价；`13` 同步流 MD5 + `.wse`；`18` `report_unvisited()`；反：`02` RNG 不入档、`07` `Random.init(time(nullptr))`、`30` 无持久化 | ① `wb_headless replay --verify`；② `scenario --save mid --load mid --compare`；③ `validate-content --strict`；④ `migrate-samples` + 8 种损坏变体 | `D-02`、`DR-04`、`C5/C6/C9`；§1.6–§1.8 |
| E-6 | **失败必须可观测**：禁空 catch；错误带系统名、实体/内容 ID、限频告警与可检索 trace；主线程只做游戏调用，阻塞 I/O 留池线程 | 正：`33` `ZhuluGuard`/`ZhuluTrace` 2 MB 截断；`14` Prometheus 指标；`13` `.wse`；反：`08` `catch (Exception) { }`；`32-worldbox-mcp` 排队 deadline 不是看门狗，主线程 `File.ReadAllBytes` 读 FIFO 冻死游戏 | clippy 禁止 `let _ =` 吞错误/空 match 分支告警；测试检查错误路径返回 `Result` 并带 ID；`panic` hook 落盘 | `L-13`、`C7`、`T133`；`08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232` |
| E-7 | **文档/数字/决策带版本与戳**：代码+测试+生成文档是唯一真源；每个数字带六档状态戳与台账行 ID；每个非平凡决定写 Agent Note | 正：`23-thrive` `doc/` 与代码同步；`33` 源码注释事故档案；反：`17` `docs/save_file_formats.md` 写 zlib 实际 Zstd；`35-dfhack` 性能文档写 256 实际 16384；`26-worldengine` README 宣称雨影未实现；前作两套 bench 表 | `check-anchors --ledger evidence-ledger.md`；`verify-agent-note-tree/format`；数字戳脚本（无戳数字视为未验证）；文档头 `last_verified_commit` | `DR-04`、`DR-07`、`L-12`、`K-13`、`K-14`；`35-dfhack:library/LuaTools.cpp:506-512` |

> **版本 A/B/C 权衡（工程规范强度）**：A 版「重型门禁」（SS14/17 式：T0–T9 全量 + 每次提交集成/截图/基准）——最强论据是它支撑了“数百系统、上万原型、多人预测”的复杂度，且 `13` 的 13 条 CI 抓出了自动保存依赖帧率的问题；代价是 M0 前耗时 1–2 周、原型探索被挤压、`02`/`05` 证明无 CI 也能产出研究价值。B 版「原型优先/手测」——最快出玩法，但前作 `L-11/L-13` 与 `10/11` 的 17/22 个测试文件证明“测了但没打契约”更危险。**C 版「分层门禁」（本册推荐，专题 20 冲突 1 裁决建议）**：M0–V0 只强制五件事（E-2/E-3/E-5 的最小集），V0 垂直切片通过后逐级加严；任何门禁只在“它挡住的缺陷类型 ≥2 个项目或前作实锤”时加入。三版共同前提是 E-1（单一真源）与 E-2（内核零引擎），这两条没有妥协空间。

### 1.3 Workspace 与 crate 划分

#### 1.3.1 依赖方向与 16 个 crate

采纳 `D-03`：内核**不用 ECS 当数据库**（显式 SoA 列 + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列；ECS 仅在 `wb_app` 视图层）；依赖方向为“分层表 + 纯类型契约 crate `wb_api`”。完整划分如下（M0 建前 9 个，其余按阶段启用）：

```text
                         ┌──────────────────────────────────────────────┐
                         │                 wb_app (Bevy 0.20.1)          │
                         │  输入/相机/UI(bevy_ui,egui 调试)/PowerOp 预览  │
                         └───────────────┬──────────────────────────────┘
                                         │ 只读帧契约 + 命令
                         ┌───────────────▼──────────────────────────────┐
                         │              wb_render (像素相机/分块瓦片)     │
                         └───────────────┬──────────────────────────────┘
                                         │
      ┌──────────────────────────────────▼───────────────────────────────────┐
      │                        wb_api（纯类型契约，无实现）                    │
      │ FrameDelta/ViewSource/PowerOp/PowerHandler/Receipt/RefuseReason/      │
      │ FxEvent/OverlayLayer/Tool/Pickable/DebugPanel/GameCommand            │
      └───▲────────────▲──────────────▲──────────────▲──────────────▲────────┘
          │            │              │              │              │
 ┌────────┴───┐ ┌──────┴──────┐ ┌─────┴──────┐ ┌─────┴──────┐ ┌─────┴──────┐
 │ wb_script  │ │   wb_mod    │ │  wb_save   │ │ wb_replay  │ │  wb_net(P2)│
 │(deferred)  │ │(overlay/钩子)│ │(版本/迁移) │ │(回放/对拍) │ │(锁步/快照) │
 └─────┬──────┘ └──────┬──────┘ └─────┬──────┘ └─────┬──────┘ └─────┬──────┘
       │               │              │              │              │
       └───────────────┴──────┬───────┴──────────────┴──────────────┘
                              │ 只依赖 wb_core + wb_api（wb_save 不依赖 wb_sim 实现）
 ┌────────────────────────────▼─────────────────────────────────────────────┐
 │                              wb_sim                                      │
 │  固定阶段管线（8 阶段）· AI 效用/Job/预留 · 经济 T0–T3 · 聚落/政体/外交   │
 │  生态演替/事件 · 编年史 · 命令队列 · 时间轮 · 分频注册表 · 预算状态机      │
 └───┬─────────────────┬─────────────────┬─────────────────┬───────────────┘
     │                 │                 │                 │
 ┌───▼────┐      ┌─────▼─────┐     ┌─────▼─────┐     ┌─────▼─────┐
 │ wb_path│      │ wb_world  │     │  wb_data  │     │  wb_core  │
 │空间桶/A*│      │16B热层/暖层│     │RON/校验/   │     │ID/哈希/RNG│
 │流场/队列│      │元素/气候   │     │seeds/分频表│     │OrderKey/数学│
 └───┬────┘      └─────┬─────┘     └─────┬─────┘     └─────┬─────┘
     └─────────────────┴─────────────────┴─────────────────┘
              （全部单向向下：wb_core 无内部依赖）
 ┌──────────────────────────────────────────────────────────────────────────┐
 │ wb_headless（scenario/longrun/bench/replay/fault/chaos/validate-content） │
 │ 与 wb_app 共用 World::new；零渲染依赖；输出 trace/metrics/asserts/manifest│
 └──────────────────────────────────────────────────────────────────────────┘
 ┌──────────────────────────────────────────────────────────────────────────┐
 │ wb_testkit（仅测试/夹具；唯一允许构造最小 World 的 crate）                  │
 └──────────────────────────────────────────────────────────────────────────┘
```

| crate | 职责（不变量） | 允许依赖 | 禁止依赖 | 关键检查 | 建成时点 |
|---|---|---|---|---|---|
| `wb_core` | 稳定 u64 `PersonId`/`EntityRef`、世代槽位 `Table<T>`、`OrderKey` 全序、无状态哈希 `hash(worldSeed, 用途, …)`、`RngStream`、确定性数学（L2 查表/LUT）、`SystemId`/`EventKind` 登记 | 仅 `serde`（可选）与 `std`；无内部依赖 | 一切引擎/IO/时间 | 无 `std::time`；无 `thread_rng`；`hash` 同键同值；`OrderKey` 全序属性测试 | M0 |
| `wb_api` | 纯类型契约：`FrameDelta/ViewSource/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel/GameCommand`；版本号 `api_version` | `wb_core` | 任何模拟实现/渲染/IO | 唯一“内核 ↔ 外围”类型面；`api_version` 变更需 Note | M0 |
| `wb_data` | RON 原型库（Species/Item/Building/Power/Recipe/Rule/Biome/GodPower…）、继承/变体/标签、`validate()`、`content_hash`、`seeds.ron`、分频注册表、`worldgen.ron`/`SimParams` | `wb_core`、`wb_api` | `wb_sim`、`wb_render`、Bevy | `deny_unknown_fields`；未读字段/死配置报告；`content_hash` 覆盖字段值 | M0 |
| `wb_world` | 32×32 分块热层 `TerrainBase`（16 B/格，`state` 火/冰唯一权威，`flow_dir` 低 5 位等级，见 A-01/D-01）、`EcoDynamic` 暖层、`ClimateGrid` 粗格、`worldgen` 17 步阶段、`elem` 稀疏元素覆盖层（A-02：4 B/格×活跃 32×32 块）、`edit` 单一写入口与有界 `rehydro` | `wb_core`、`wb_data`、`wb_api` | `wb_sim`、渲染、脚本 | `size_of::<CellFields>()==16` 断言；`p=v/40` 换算；`edit` 唯一写入口；`rehydro` 溢出升级 | M0–M1 |
| `wb_path` | 8×8 空间桶 CSR + 位图 + 占用表；32×32 分区连通 + Portal 粗图；A* poll（384/2048）；共享目标流场；`PathQueue` 1 ms/tick 预算；`Reach::{Reachable,Unknown,Unreachable}` | `wb_core`、`wb_data`、`wb_api` | `wb_sim`、渲染、线程库（可并行但发布式只读） | 空间索引 vs 暴力属性测试；A* vs Dijkstra；流场 vs Dijkstra；`Unknown≠No`（D-06） | M1（可先并入 `wb_world`，稳定后拆） |
| `wb_sim` | 8 阶段管线（感知/规划/裁决/移动/经济/政体/战斗/生态等固定顺序，见 D-03）；AI 效用 + `Job` 阶段枚举 + 预留；T0–T3 经济；聚落/政体/外交/编年史；生态演替；命令队列/时间轮/分频注册表/预算状态机；`power` 命令化 | `wb_core`、`wb_data`、`wb_world`、`wb_path`、`wb_api` | `bevy*`/`wgpu`/`winit`/`wb_render`/`wb_app`/`wb_script` 实现/网络/`std::time` | `cargo tree` 断言；同种子 2000 tick 哈希；无整图扫描告警；阶段顺序快照 | M0 骨架 → M1–M4 |
| `wb_save` | `SaveHeader{magic, format_version, world_gen_version, content_hash, data_schema_version, tick, world_seed, sections}`；版本头+段目录+分段 blake3/CRC（禁用逐字节 FNV-1a）+ zstd；全量分区快照 + 派生物重建；迁移链纯函数；原子写 + 3 代备份；`migrate-samples` | `wb_core`、`wb_api`（以及序列化库） | `wb_sim` 实现（只依赖登记的类型/快照访问 trait） | 旧档金样；8 种损坏变体拒绝且原档不变；存档往返逐字段一致 | M0 头/往返 → M1 迁移 |
| `wb_replay` | 初始快照 + 带 tick/seq 的命令日志 + 周期 `StateHash`；`replay --verify`；`replay --diff a b` 输出首个不同 tick/阶段/字段；`FirstDivergence{observer,tick,action,event,resource_delta}` | `wb_core`、`wb_api`、`wb_save` | `wb_render`、`wb_app`、网络 | 回放格式检查；双实例逐 tick；threads/batch/镜头无关 | M0 |
| `wb_headless` | `scenario/longrun/bench/replay/fault/chaos/validate-content/gen/migrate-samples`；与 `wb_app` 共用 `World::new`；输出 `trace.jsonl`/`events.log`/`metrics.json`/`asserts.txt`/`manifest.json` | `wb_sim`、`wb_save`、`wb_replay`、`wb_data` | 渲染/引擎 | 命令面固定；同种子与 app 哈希一致；缺字段报告无效 | M0 |
| `wb_render` | 自研像素相机（~150 行）/分块瓦片（33×33 角点 mesh + 3×3 角块）/精灵批处理/单 pass 光照/2D 光照；只读 `FrameDelta`/`ViewSource`；工作线程只产 CPU 顶点，主线程上传 GPU | `wb_api`、`wb_core`、Bevy（`bevy_sprite` 等）、`wgpu` 经 Bevy | `wb_sim`、`wb_save`、`wb_world` 可变访问 | 模拟哈希与渲染开关无关；`display_count_equals_roster`；主线程上传扫描 | M1 起（V6 验收） |
| `wb_app` | Bevy 0.20.1（或锁 `=0.18.1`）应用壳；输入带时间戳化为 `GameCommand`；`PowerOp` 预览/回滚；HUD 用 `bevy_ui`、调试用 `egui`；当前档位可见实体映射为 Bevy 实体 | `wb_api`、`wb_render`、Bevy、`egui` | `wb_sim` 内部可变访问；直接写世界列 | 与 `wb_headless` 哈希一致；UI 不消耗模拟随机；截图脚本 `--screenshot-script` | M0 骨架 |
| `wb_mod` | `mod.json` 清单、`ModEnablePlan`（依赖图/三色 DFS 检环/版本约束/冲突/Commit-Rollback）、RON overlay 五阶段（Register→Load→Patch→Finalize→Hash）、受控钩子注册表（H01–H19）、资源覆盖 VFS、配置 schema；新下载默认禁用；不承诺运行期卸载 | `wb_core`、`wb_data`、`wb_api` | 反射/Harmony/运行时 C# 编译 | 启用失败回滚；每个钩子至少一个触发测试；manifest/依赖校验；Mod 失败禁用并显示原因 | V0 后（Should） |
| `wb_script`（deferred） | 可选沙箱脚本：只读 `Observation` → 白名单 `Intent`（Move/Attack/Flee…），失败回退原生 AI；只依赖 `wb_core + wb_api`，不进每 tick 热路径；WM 选型只做离线评估 | `wb_core`、`wb_api` | `wb_sim` 实现、渲染、网络、世界写引用 | C-04 五条硬约束；脚本只在决策边界/事件/任务完成调用；限时/限调用；`script-bench` 未建前不承诺预算 | 暂缓（I-01 deferred） |
| `wb_net`（P2） | 主机排序的确定性合作锁步：意图→排序者赋 `seq/commit_tick = host_tick + D (D=2)`→广播 `CommandBatch`→各端同 `step_world` 重算；快照 cut-over + 缓冲重放 + Epoch 门控；状态同步/权威主机镜像仅备选与观战 | `wb_api`、`wb_save`、`wb_replay` | P2P/预测回滚（不做） | D-04 裁决；epoch 不匹配丢弃；`D=2` 可配置 | P2 |
| `wb_narrative`（P3，可选） | LLM 网关（分档/并发信号量/超时/重试/预算/审计/鉴权/测试模式 fallback/禁网）、提案→规则裁决→事件日志、记忆前缀、模板兜底、录制回放；默认关闭 | `wb_api`、`wb_data` | `wb_sim` 写入口；主循环同步调用 | 决策边界不持世界锁；LLM 不直接写状态；模板 fallback；成本熔断 | P3 / 可选 |
| `wb_testkit` | 最小夹具、`TestWorld`、确定性命令脚本、故障注入器、截图辅助；**唯一允许绕过 `World::new` 的最小构造**（且仅用于测试纯数据结构） | 全部（仅 dev-dependency） | 进正式二进制依赖图 | 发布构建不链接；测试静态扫描禁止 `World::default()`/私有构造器 | M0 |

**依赖方向的硬断言（进 `verify`）**：

```text
cargo tree -p wb_sim | grep -E "bevy|wgpu|winit"   # 必须为空
cargo tree -p wb_script | grep -vE "^wb_(script|core|api) "  # 仅 core+api
cargo tree -p wb_save | grep -E "wb_sim "          # 必须为空（不依赖 wb_sim 实现）
cargo metadata 校验 wb_app -> wb_render -> wb_api 单向；无 cyle
grep -R "unsafe_code" crates/*/Cargo.toml          # 默认 forbid；白名单逐项 Note
```

- **`unsafe_code = "forbid"`** 默认；需要 `unsafe`（SIMD、FFI、`get_unchecked` 热点）的模块逐个 `#[allow(unsafe_code)]` + Note 说明理由与边界（`06-rim-rs` 的 forbid 是正面样板）。
- **文件行数预警**：单文件 >800 行需在 PR 说明原因；>1500 行必须拆分或写明“热循环例外”；禁止 `Game.cpp` 3004 行 / `NPC.cpp` 3634 行 / `NPC::Think()` 约 1000 行的 god class（`09-goblin-camp:Source/Entity/NPC.cpp:655-662`；`07-keeperrl` 248 个 `.cpp` 全在根目录、`gui_builder.cpp` 5392 行 `[报告]`）。
- **模块边界**：每个 crate 有 `README.md` 写职责/不变量/禁止项；`SystemId`/`EventKind`/`Chunk` 字段/每格注册表只在登记簿定义一次（`GAP-23`、`PL-05`）；跨 crate 调用只经 `wb_api` 或少量门面（World/Commands/Events），禁止 `wb_sim` 里出现 2333 个 `System` 互调（`14-space-station-14` 的 `[Dependency]` 教训 `[报告]`）。
- **工作线程规则**：工作线程只产 CPU 顶点/索引与私有缓冲，主线程创建/上传 GPU 资源；GPU 资源绝不跨线程（`08-dwarfcorp` 后台线程 `new GeometricPrimitive` 仅靠 `PrimitiveMutex` 是反例 `[报告]`；`05-stella-dei` 用注释合理化并行写竞争 `05-stella-dei:src/simulation/planet.zig:466-472`）。并行只允许“只读→分区私有缓冲→按 `OrderKey` 串行提交”或“发布式只读副本”（`12-mindustry` 主线程读、寻路线程写是反例 `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131`；D-06）。这与原型实测一致：纯局部规则 + 双缓冲按块并行在所有线程数下与串行逐字节一致（`PERF_BUDGET.md` §2.3 结论 5、EV-P16）。
- **`wb_sim` 阶段顺序**：固定 8 阶段 + 阶段内固定子序；启动期自检“声明式依赖/阶段表冲突抛错”；阶段顺序快照进测试（参考 `14-space-station-14` `EntitySystemManager.cs:244` 的拓扑校验）。任何改阶段/改截止点必须同改事件、计分、存档版本并附测试（`L-05`）。

### 1.4 构建 profile、工具链与依赖纪律

#### 1.4.1 工具链与 `Cargo.toml` / profile 模板

- **工具链锁定**：根 `rust-toolchain.toml` 固定 `channel = "1.100.1"`（与 `prototype-results.md` 实测环境一致；本机 `CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`，C 盘满时工具链在 E 盘）；`Cargo.lock` 入库；CI 用 `cargo build --locked`。依赖升级单独 PR + 锁定文件 diff 审查 + 冒烟（`32-worldbox-mcp` 因 HarmonyX 传递依赖 `MonoMod.Backports` 与 Newtonsoft 重载冲突致 DLL 不加载，`docs/game-api-notes.md:326-336`）。
- **成员划分**：`Cargo.toml` workspace 显式列出 16 个成员；禁止 wildcard 路径依赖；共享依赖用 `[workspace.dependencies]` 统一版本；`edition = "2024"`（或与工具链匹配的稳定 edition，由 M0 定并且写进 Note）。

```toml
# 根 Cargo.toml（示意，M0 落盘）
[workspace]
resolver = "2"
members = ["crates/wb_core", "crates/wb_api", "crates/wb_data", "crates/wb_world",
           "crates/wb_path", "crates/wb_sim", "crates/wb_save", "crates/wb_replay",
           "crates/wb_headless", "crates/wb_render", "crates/wb_app", "crates/wb_testkit"]

[workspace.package]
edition = "2024"
rust-version = "1.100"
license = "…"                     # 代码与素材分开声明（见 §1.9）
unsafe_code = "forbid"           # 子 crate 用 [lints.rust] 统一

[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }

[profile.dev]
opt-level = 0
debug = true
overflow-checks = true           # 早期开启，抓整数回绕类确定性 bug
debug-assertions = true

[profile.dev.package."*"]
opt-level = 2                    # 重依赖（Bevy/wgpu/serde/zstd）在 dev 也开优化，
                                 # 避免 debug 运行 Bevy 极慢（06-rim-rs Cargo.toml:34-39 经验）

[profile.release]
opt-level = 3
lto = "thin"                     # 与 prototype-results 实测一致；fat LTO 需基准验证再换
codegen-units = 1
debug = 1                        # 保留行号给崩溃报告；发布包可 strip
overflow-checks = true           # 与 dev 行为一致；实测成本后可在 bench 中评估
panic = "unwind"                 # 保留 panic hook 写崩溃报告；改 abort 需先测崩溃可观测性

[profile.bench]
inherits = "release"
debug = 1
```

- **特性开关纪律**：`dev-debug`（启用 `debug_assert!`、不变量审计与 `--trace` 额外检查）、`strict-content`（默认开；Mod 宽松档显式 `--mods.lax`）、`trace`（事件/阶段 trace，预分配 ring buffer）、`fault-injection`（仅测试与夜跑）。任何 feature 不得改变同种子、同 feature 集合下的规则结果；feature 组合进 CI 矩阵（至少 default、`dev-debug`、`strict-content`）。
- **debug 断言与 release**：`debug_assert!` 只在 dev/测试生效，**不能作为唯一审计**；长跑与基准末尾用显式 `audit()`（四本账、名册一致、工单龄、幽灵人口）在 release 也执行（`DEMO_VALIDATION_PLAN.md` §2.0；`L-11` 的“只在 debug 断言不算通过”）。
- **确定性相关 lint**：禁止 `std::time::Instant/SystemTime` 出现在 `wb_core/wb_data/wb_world/wb_path/wb_sim`（`wb_headless`/`wb_app` 可计时，但不得把墙钟写回模拟状态）；禁止 `thread_rng`/`rand::random`/`HashMap` 迭代顺序进入裁决路径（`HashMap` 可作索引，但遍历前必须按 `OrderKey` 排序或用 `BTreeMap`/`IndexMap`）；禁止在模拟路径用 `f32/f64` 作裁决（L1 允许的浮点位置写进“浮点替换表”）；`Instant` 仅用于遥测。
- **依赖纪律**：优先成熟实现（`serde`、`bincode` 仅作对照不进 `wb_save`；`zstd`、`blake3`/`crc32fast`、`rayon`、`serde_json` 仅工具链）；`wb_save` 明文禁止 `bincode 1.3` 作正式格式（`PERF_BUDGET.md` §2.3 结论 9）；`cargo deny` 检查许可证与重复版本；`cargo tree -d` 进 verify（重复 `wb_sim` 视为错误，前作 `K-14`/`L-14`）；对 git 依赖必须钉 `rev` 并记入台账。
- **可复现构建**：CI 记录 `rustc -Vv`、`cargo -V`、`git_sha`、`data_hash`（内容定义集合哈希）、`Cargo.lock` 哈希进证据包；Windows 开发机路径（E 盘工具链）写进 `CONTRIBUTING.md`，避免新成员在 C 盘已满时卡住。
