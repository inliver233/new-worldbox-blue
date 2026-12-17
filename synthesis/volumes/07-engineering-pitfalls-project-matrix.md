# 第 07 册：工程化、避坑红宝书与项目评测矩阵

> 分册定位：本册是《世界模拟与上帝模拟架构与经验大全》的**工程化与选型收口册**：把专题 20 的工程实践、全部 20 个专题的“避坑/局限/结论/行动项/覆盖缺口”、43 份项目 `SUMMARY.md`、蓝图研究（`research-prior-lessons.md` 的 `L-01…L-18` / `K-01…K-16` / `PL-01…PL-25`、`00-baseline-review.md` 的 `GAP-01…GAP-24` / `C-01…C-27`、`evidence-ledger.md`、`PERF_BUDGET.md`、`prototype-results.md`、`DEMO_VALIDATION_PLAN.md`、`CONTRACTS-R0.md` v0.3.1）与只读草案 `14-测试与验证策略.md` / `15-经验教训清单.md` / `16-里程碑路线图.md`，压缩成四件可直接使用的工具：**工程化施工规范（§1）、43 目标评测矩阵（§2）、分阶段学习路径（§3）、66 条避坑红宝书（§4）**；并给出失败项目复盘（§5）、未解问题清单（§6）与里程碑门禁索引（§7）。
>
> 来源边界：43 份 `SUMMARY.md` 全部读取关键字段（技术栈/规模/架构范式/一句话定位/成熟度/五大精华/避坑 Top3/置信度与精读指数）；专题 20 主文与附录全文通读，其余 19 个专题读取“一句话结论、执行摘要、避坑清单、行动项、覆盖缺口”并按需回查片段；`research-prior-lessons.md` 的 `L-01…L-18`、`K-01…K-16`、`PL-01…PL-25` 与 `DEMO_VALIDATION_PLAN.md` 的 §0–§2、§6–§8 全文通读；`prototype-results.md`、`evidence-ledger-SUMMARY.md`、`PERF_BUDGET-SUMMARY.md` 与 `PERF_BUDGET.md` 实测表、`CONTRACTS-R0.md` v0.3.1（2026-12-18，§0/§1.2–1.4/§2.1–2.4/§3.1–3.4/§4.2/§4.2.1/§4.6/§5.1）通读。本册**未运行任何被调研项目**，也未运行新代码；所有性能数字一律来自 `PERF_BUDGET.md` / `evidence-ledger.md` 的 `EV-P` 条目，所有源码锚点均为 `project_id:path:line`（专题 20 已核验的 92 条锚点优先；仅报告来源的标 `[报告]`）。**契约与预算权威**：`CONTRACTS-R0.md` v0.3.1 为唯一真源，本册引用一律写 `〔R0:C-0x/ROW〕`；字段/SystemId/阶段/分频/crate/存档段/预算不另立数值。
>
> 状态戳约定（DR-04 / DR-02）：前作数字使用六档主戳 `【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`（旧规则叠加 `·旧规则`）；原型实测按 `PERF_BUDGET.md` 写 `【原型实测·开发机】` 并带硬件/负载注记（i7-12700H/20T·Win11、rustc 1.100.1 release、测试期约 50% 背景负载，`[波动]` 项只按量级使用）；未实测的预算写 `[推断]` / `[待验证]` / `[待实测 GAP-Pxx]`；设计建议写 `[设计]`。与裁决一致：`A-01` 16 B/格热层（12 字段含 `resource`，`state[7:4]=stage`，〔R0:C-01/H-01..H-12〕）、`A-02` 稀疏元素层（〔R0:C-01/W-02〕）、`A-03` `p = v/40` 尺度换算、`D-01` 分层字段注册表、`D-02` `DetL1/DetL2/DetL3` 确定性分级（旧称 L1/L2/L3；`DetL1` 按 `〔R0:C-04/GATE-03〕`）、`D-03` 内核显式 SoA + Bevy `=0.20.1` 视图层（仅触发条件下锁 `=0.18.1`，〔R0:C-03/BEVY-01〕）、`D-04` P2 主机排序锁步、`D-05` T0–T3 经济、`D-06` 8×8 空间桶与 A*/流场、`D-07` 三层生态与群系“后者覆盖”、`D-08` 轻物理+数据表、`D-09` 脚本边界（`wb_script` 保留名不创建，〔R0:C-03/CRATE-06〕）、`D-10` 性能数字唯一来源 `PERF_BUDGET.md` + 预算口径按 `R0-DEC-09` / `〔R0:C-04/STG-*〕`（1024² 常规 2.32 / 峰值 4.00 ms；旧 PB 九行 deprecated；GAP-P17 已关闭）；`DR-01…DR-08`；`I-01` B / `I-02` B0 / `I-03` 分阶段 B（`WASM`/脚本 deferred）。

## 本册导读

全册围绕十个问题展开，读者可按角色与阶段跳读：

1. **为什么工程化是“玩法能不能长大”的问题，而不是洁癖？** 43 个项目的成熟度两极、前作 18 条根因 `L-01…L-18` 与七条工程铁律 `E-1…E-7`（§1.1–§1.2）。
2. **代码怎么分、依赖怎么锁、profile 怎么开？** 13 个 active crate + 1 个保留名（`wb_script` 不创建；无 `wb_engine`/`wb_replay`/`wb_testkit`）的职责与单向依赖图、`wb_sim` 零引擎断言、`dev/release/bench` 三套 profile 与工具链锁定（§1.3–§1.4；〔R0:C-03/CRATE-01..14〕、〔R0:C-03/ENV-01〕）。
3. **测试怎么分层、属性和快照怎么用、契约怎么驱动？** T0–T9 金字塔、`proptest` / `insta` 规则、契约清单→测试名映射、正式入口纪律（§1.5）。
4. **确定性、存档、回放怎么每次提交都跑？** L1 硬门禁（〔R0:C-04/GATE-03〕）、双实例逐 tick 对拍、`world_hash`/`StateHash` 清单、存档中点往返、`replay --verify` 与 `FirstDivergence`（§1.6）。
5. **性能怎么量、基准怎么比、数字怎么不漂？** 四口径分开、PL-17 报告字段、`speed_achieved` 公式、同机同构建 P95 回归门、`PERF_BUDGET` / `evidence-ledger` 唯一实测来源与 R0-DEC-09 预算口径（§1.7）。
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
2. **内核零引擎、`wb_headless` 与正式入口同源**：`wb_sim` 不得依赖 Bevy/winit/wgpu/wb_render/wb_save/wb_net/wb_script/wb_mod/wb_narrative，`cargo tree` 进 `verify`〔R0:C-03/CRATE-09、CRATE-15〕；`wb_headless` 与 `wb_app` 走同一个 `World::new`（`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`17-project-alice:tests/determinism_tests.cpp:95-119`；D-03）。
3. **确定性首版只承诺 `DetL1`（旧称 L1）**：〔R0:C-04/GATE-03〕同构建×同平台×同种子×同命令×同线程数 → 每 50 tick `StateHash` 逐字节一致（全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`），1T vs 8T 另验亦一致；`DetL2` 是目标，`DetL3` 只给锁步热点。测试矩阵含 threads 1/8、batch 1/2/5、镜头/渲染/UI 无关、LOD 不改哈希（D-02；§1.6）。
4. **性能数字只有一个来源**：`PERF_BUDGET.md` / `evidence-ledger.md` v1.2 的 `EV-P`（EV-P01…P35，已合入 §7.2）；预算按 R0-DEC-09〔R0:C-04/STG-*〕：1024² 常规 2.32 / 峰值 4.00 ms（Planning 峰值 0.80＝4u 0.30＋4p 0.50；PathQueue 1.0 ms 为峰值上限/硬守卫、常规 0.20–0.40 摊销；2b 0.50 并入 Environment；旧 PB 九行 deprecated；GAP-P17 已关闭）。原型实测：1024² 全图 CA 1.79 ms/tick、2048² 7.74 ms/tick（占大档 8 ms 的 96.8%）、脏块 0.080–1.54 ms、8T 4.65–5.25×、空间查询 1.03–1.11 µs、短 A* 8.6 µs/长 A* 381 µs、流场建场 1.96 ms、相位分组 0.103 ms（`【原型实测·开发机】` EV-P01…P16；§1.7）。
5. **内容默认严格失败**：内建 RON 用 `deny_unknown_fields` + 引用完整性 + 处理器覆盖 + 图标唯一 + 未读字段/死配置报告；Mod overlay 可声明 `schema_version` 走迁移，失败则禁用并显示原因，绝不静默半加载（专题 20 冲突 2；§1.8）。
6. **43 项目两极**：工程范本看 `14/13/17/23/33/01/20/36`；机制蓝本看 `06/16/07/09/12/18/25/27`；反面教材看 `10/11/08/19/29/30/05/26`。矩阵给出每项的“精华 Top3 / 避坑 Top3 / 用途 / 难度 / 精读指数”（§2）。
7. **前作死因要变成门禁，而不是口号**：`L-01` 双真源→单一注册表+覆盖测试；`L-02` 多内核镜像→同源入口+只读快照；`L-03` 身份槽位→稳定 u64 ID+名册唯一来源；`L-04` 双轨规则→单一语义+迁移器；`L-07` 广度先于深度→V0 垂直切片门；`L-11/L-12/L-13`→契约测试+证据台账+`verify`；`L-14`→schema 生成；`L-17`→演出诚实性测试；`L-18`→每门 demo 与停止规则（§5；`DEMO_VALIDATION_PLAN.md` §7.1）。
8. **开放问题集中在 5 处**：Story Sifting 零实现、影响图低置信、HPA*/JPS 稀少、LLM 规模化未实测、GPU 权威 CA 无案例；另有 L2 跨平台、2048²×100× 倍率、WorldBox 内部不可见、1000 人以上 LLM 成本、GAP-P15/P18 实测缺口（§6；§8）。

**首要动作（M0 第一周）**：建 workspace 与依赖方向断言〔R0:C-03/CRATE-15〕；落 `verify` 最小流水线；建 `wb_headless` 入口 + 证据包；冻结字段/文案/SystemId 登记与 `evidence-ledger` 样例；把 66 条红宝书转为 PR 评审清单；按 §7.2 的 M0 检查表逐项打勾。**本册已按 R0 v0.3.1 对齐；无未决冲突，遗留 4 项（文案勘误/实测缺口/编号收编/排期）见 §8，供主进程同步。**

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
| E-2 | **内核零引擎、无头与正式入口同源**：`wb_sim` 不依赖 Bevy/winit/wgpu/`wb_render`/`wb_save`/`wb_net`/`wb_mod`/`wb_narrative`/`wb_script`；`wb_headless` 不另写简化内核，与 `wb_app` 共用 `World::new` | 正：`06-rim-rs` 的 `rimworld_sim` 只依赖 `rimworld_defs/thiserror/serde`；`17` headless 与真实对局共用主循环；反：`05-stella-dei` 模拟内嵌 GL 无法无头，`02-gaia-maker` 的 `FixedUpdate` 自门控 | ① `cargo tree -p wb_sim` 禁边零出现（〔R0:C-03/CRATE-15、C-04/GATE-02〕）；② 同种子 `wb_headless` 与 `wb_app` 2000 tick 哈希一致；③ 测试禁止绕过 `World::new`（静态扫描） | `D-03`、`L-02`、`L-08`；〔R0:C-03/CRATE-09、CRATE-14〕；`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14` |
| E-3 | **一条 `verify`，失败二值、证据落盘**：从干净 checkout 一条命令跑完并输出证据包 `{git_sha, data_hash, rustc, host, results}`；失败即阻断，不接受“口头通过” | 正：`13-widelands` `regression_test.py` 随机 homedir + `--fail-on-errors`；`33` `TestRunner`；`23-thrive` `Scripts -- test/check`；反：前作 `L-13` 冒烟=完成、路线图勾选=完成；`32-worldbox-mcp` 0.3.0–0.3.3 DLL 从未加载而日志无异常 | `scripts/verify.ps1` / `scripts/ci.ps1` 退出码=0；每步输出 `out/*.json`；干净 checkout 跑通；证据包含构建哈希与命令原文 | `L-13`、`K-16`、`PL-11`；§1.8 |
| E-4 | **测试打契约，不打数量**：契约清单列出每个模块的不变量并映射到测试名；新增 bug 必须附“先失败后通过”的反例测试 | 正：`33` 的 `ModifierPipelineEquivalenceTests`/`SchemaV5Tests`/`PatchRegistryTests`；`27-neighborly` 的可逆规则漏洞恰是反面；反：`10` 的 `Parameter.ToJson` 往返失败、`11` `NeedState` 死分支、`27` `remove_social_rule` 误调 `add_rule` | 契约→测试映射 CI 检查缺测；测试名包含契约 ID；PR 模板要求“本改动改变了哪条契约” | `L-11`、专题 20 冲突 6；`27-neighborly:src/neighborly/helpers/relationship.py:204-208` |
| E-5 | **确定性/存档/内容三条红线每次提交**：L1 逐字节一致之外不承诺；存档走版本头+迁移链+样例档；内建内容严格失败 | 正：`17` 双实例逐 tick + 存读等价；`13` 同步流 MD5 + `.wse`；`18` `report_unvisited()`；反：`02` RNG 不入档、`07` `Random.init(time(nullptr))`、`30` 无持久化 | ① `wb_headless replay --verify`；② `scenario --save mid --load mid --compare`；③ `validate-content --strict`；④ `migrate-samples` + 8 种损坏变体 | `D-02`、`DR-04`、`C5/C6/C9`；§1.6–§1.8 |
| E-6 | **失败必须可观测**：禁空 catch；错误带系统名、实体/内容 ID、限频告警与可检索 trace；主线程只做游戏调用，阻塞 I/O 留池线程 | 正：`33` `ZhuluGuard`/`ZhuluTrace` 2 MB 截断；`14` Prometheus 指标；`13` `.wse`；反：`08` `catch (Exception) { }`；`32-worldbox-mcp` 排队 deadline 不是看门狗，主线程 `File.ReadAllBytes` 读 FIFO 冻死游戏 | clippy 禁止 `let _ =` 吞错误/空 match 分支告警；测试检查错误路径返回 `Result` 并带 ID；`panic` hook 落盘 | `L-13`、`C7`、`T133`；`08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232` |
| E-7 | **文档/数字/决策带版本与戳**：代码+测试+生成文档是唯一真源；每个数字带六档状态戳与台账行 ID；每个非平凡决定写 Agent Note | 正：`23-thrive` `doc/` 与代码同步；`33` 源码注释事故档案；反：`17` `docs/save_file_formats.md` 写 zlib 实际 Zstd；`35-dfhack` 性能文档写 256 实际 16384；`26-worldengine` README 宣称雨影未实现；前作两套 bench 表 | `check-anchors --ledger evidence-ledger.md`；`verify-agent-note-tree/format`；数字戳脚本（无戳数字视为未验证）；文档头 `last_verified_commit` | `DR-04`、`DR-07`、`L-12`、`K-13`、`K-14`；`35-dfhack:library/LuaTools.cpp:506-512` |

> **版本 A/B/C 权衡（工程规范强度）**：A 版「重型门禁」（SS14/17 式：T0–T9 全量 + 每次提交集成/截图/基准）——最强论据是它支撑了“数百系统、上万原型、多人预测”的复杂度，且 `13` 的 13 条 CI 抓出了自动保存依赖帧率的问题；代价是 M0 前耗时 1–2 周、原型探索被挤压、`02`/`05` 证明无 CI 也能产出研究价值。B 版「原型优先/手测」——最快出玩法，但前作 `L-11/L-13` 与 `10/11` 的 17/22 个测试文件证明“测了但没打契约”更危险。**C 版「分层门禁」（本册推荐，专题 20 冲突 1 裁决建议）**：M0–V0 只强制五件事（E-2/E-3/E-5 的最小集），V0 垂直切片通过后逐级加严；任何门禁只在“它挡住的缺陷类型 ≥2 个项目或前作实锤”时加入。三版共同前提是 E-1（单一真源）与 E-2（内核零引擎），这两条没有妥协空间。

### 1.3 Workspace 与 crate 划分

#### 1.3.1 依赖方向与 13 个 active crate（+ 1 个保留名）

采纳 `D-03`：内核**不用 ECS 当数据库**（显式 SoA 列 + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列；ECS 仅在 `wb_app` 视图层）；依赖方向按 `〔R0:C-03/CRATE-01..14〕` 冻结为 **13 个 active crate + 1 个保留名**（`wb_script` 保留名、不创建；无 `wb_engine` 独立 crate，装配在 `wb_app`；无 `wb_replay` 与 `wb_testkit` 独立 crate；`wb_ui` 不是独立 crate，UI 归 `wb_render::ui`/`wb_app`；`wb_data` 名称冻结不改名 `wb_content`）。M0 先建核心子集 `wb_core/wb_api/wb_data/wb_world/wb_path/wb_sim/wb_save/wb_headless/wb_render/wb_app` 空壳，`wb_mod/wb_net/wb_narrative` 按阶段启用；回放/对拍逻辑归 `wb_save`（段/TOC/`world_hash`/`StateHash`/回放日志与差分）与 `wb_headless replay` CLI（`〔R0:C-03/CRATE-10〕`、`〔R0:C-03/CRATE-14〕`）；测试夹具放各 crate `tests/fixtures/` 与 `wb_headless` fixtures，**不设独立 `wb_testkit` crate、不进正式依赖图**。

```text
允许依赖图（箭头＝依赖；R0 C-03/CRATE，向下不可回指；CI `cargo tree` 双向门禁）
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api / wb_core（+ bevy_* =0.20.1）
  ├─▶ wb_save ─▶ wb_world / wb_data / wb_api / wb_core（wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data / wb_api / wb_core
  ├─▶ wb_net ─▶ wb_save / wb_api / wb_core
  └─▶ wb_narrative ─▶ wb_save / wb_api / wb_core
wb_headless ─▶ wb_sim / wb_save / wb_world / wb_path / wb_data / wb_api / wb_core
              （+ 可选 wb_net / wb_narrative / wb_mod；不含 wb_script）
（保留名 wb_script：不创建、不在依赖图内；当前不得被任何 crate 依赖）
```

| R0 行 | crate | 职责（不变量） | 允许依赖（直接） | 禁止依赖/边界 | 关键检查 | 时点 |
|---|---|---|---|---|---|---|
| `CRATE-01` | `wb_core` | `Tick`、`Handle`、`PermId`、`SystemId`、`splitmix64`/PCG32/xoshiro、`derive_seed`、定点、`blake3` 包装、`OrderKey`、固定容器 | 仅 `std`/`core`（+哈希/序列化基础库，不含引擎） | 一切领域 crate、引擎、网络、存储、IO | 无 `std::time`/`thread_rng`；`hash` 同键同值；`OrderKey` 全序属性测试 | M0 |
| `CRATE-02` | `wb_api` | 纯类型契约：`FrameDelta`、`ViewSource`、`WorldView`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent`、`Command`、`CommandBatch`、`StateHash`、`SnapshotSource`、`HookHost`/`HookId`、`SaveSectionProvider`、`EntityView`/`Cue`、`Aabb`/`Cell`/`TargetRef`；`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}` | `wb_core` | 任何模拟实现/渲染/IO；不得出现 `bevy_*`、`wb_sim` 类型或可变世界引用 | 唯一“内核 ↔ 外围”类型面；`WB_API_VERSION`；公共字段只做加法；**不得再用 `GameCommand` 等自造别名**（`Command{seq, commit_tick, issuer, kind}` 见 `〔R0:C-03/TYPE-15〕`） | M0 |
| `CRATE-03` | `wb_data` | RON 原型库（`CreatureDef`/`SpeciesPrototype`/`RuleDef`/`Reaction`/`PowerDef`/`BiomeDef`/`good/recipe` 等；群系按 D-07 **后者覆盖**——有序表最后匹配生效、`rocky-wasteland` 首位、显式 fallback）、`validate()`、`data_hash`、`freq.ron` 解析、`weights.ron`（I-02 B0）、`seeds.ron`、`worldgen.ron`/`SimParams`；I-03 P0/P1：类型 SSOT + `ContentDiagnostic` + 未读字段审计 + 稳定内容 ID + `schema_version` + 分层 `content_hash` + 闭集 Patch + 加载阶段 0–5 | `wb_core`、`wb_api` | `wb_world`、`wb_sim`、`wb_render`、Bevy；`bevy_asset` 不作内容主加载器；不实现脚本层；**名称冻结 `wb_data`** | `deny_unknown_fields`；未读字段/死配置报告；`content_hash` 覆盖字段值 | M0 |
| `CRATE-04` | `wb_path` | A* poll、流场、8×8 CSR 空间桶、`PassGrid` 契约、`PathQueue`、路线/连通缓存；`PATH`/`PATH_TIE`；`PathQueue` 峰值上限/硬守卫 1.0 ms/tick、常规 0.20–0.40 ms 摊销 | `wb_core`、`wb_api`、`wb_data` | **不依赖 `wb_world`**（以 `PassGrid` 只读适配解耦）；不直接写世界；不依赖渲染/模拟 | 空间索引 vs 暴力属性测试；A* vs Dijkstra；流场 vs Dijkstra；`PathQueue` 超 0.40/0.50 节流、>1.0 ms 峰值上限熔断且不产生非法步〔R0:C-04/GATE-08〕 | M1（可先并入 `wb_world`，稳定后拆） |
| `CRATE-05` | `wb_world` | 32×32 分块热层 `TerrainBase`（16 B/格，12 字段含 `resource`，`state[7:4]=stage`，`flags` 不含火/冰，`flow_dir` 低 5 位等级；〔R0:C-01/H-01..H-12〕）、`EcoDynamic` 暖层（2 B/格 + 可选第 3 字节）、`ElemChunk`（4 B/格：`kind/aux/temp_cx10` + 瞬态 `moved`，无 `present`；〔R0:C-01/W-02〕）、`ClimateGrid` 粗格、17 步 `worldgen`、`WorldMap::edit` 与有界 `rehydro`、`wb_world::elem` | `wb_core`、`wb_api`、`wb_data` | `wb_sim`、`wb_path`、`wb_save`、`wb_render`、`bevy_*`；不读镜头 | `size_of::<TerrainBase>()==16` + `offset_of!`〔R0:C-01/INV-01〕；`p=v/40` 换算；`edit` 唯一写入口；`rehydro` 溢出升级 | M0–M1 |
| `CRATE-06` | `wb_script`（**保留名，不创建**） | I-01 裁决 B adopted、C-lite/D deferred：不建 crate、不公开 ABI；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/H01–H19） | 若未来重访通过：仅 `wb_core`、`wb_api`（+可选 VM 运行时） | **当前不存在**；不得出现在任何 crate 依赖、`wb_sim`/`wb_app`/`wb_headless` 依赖；不直接改世界、不持实体引用、不进每 tick 核心循环 | 保留名门禁：`cargo tree --workspace` 输出不含 `wb_script`；门禁 `GATE-13`（保留门禁部分）已激活〔R0:C-04/GATE-13〕 | 保留（不建） |
| `CRATE-07` | `wb_mod` | Mod 清单/依赖图、内容 overlay 五阶段、补丁、`data_hash`/`content_hash`、`mod_data`（段 20）编解码、SystemId 分配表（0x8000–0xFFFF）、事务式启用、资源覆盖 VFS、配置 schema；新下载默认禁用；不承诺运行期卸载 | `wb_core`、`wb_api`、`wb_data` | `wb_sim` 内部、`bevy_*`；不改世界；不采用 Harmony/私有反射/运行时 C# 编译 | 启用失败回滚；每个钩子至少一个触发测试；manifest/依赖校验；Mod 失败禁用并显示原因 | V0 后（Should） |
| `CRATE-08` | `wb_render` | 自研像素相机（~150 行）/分块瓦片（33×33 角点 mesh + 3×3 角块）/精灵批处理/单 pass 光照/2D 光照/粒子/覆盖层/UI 渲染（`wb_render::ui`）/调试面板；只读 `WorldView`/`FrameDelta`/`FxEvent`；工作线程只产 CPU 顶点，主线程上传 GPU | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（`=0.20.1` 见 `〔R0:C-03/BEVY-01〕`） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；不持可变世界；工作线程不建 GPU 资源 | 模拟哈希与渲染开关无关；`display_count_equals_roster`；主线程上传扫描 | M1 起（V6 验收） |
| `CRATE-09` | `wb_sim` | 8 阶段模拟内核（`Command/Environment/Perception/Planning/Adjudicate/Move/Cycle/Event`，+ `Publish` I/O 子步；〔R0:C-02/STAGE-01..08〕）；AI 效用 + `Job` 阶段枚举 + 预留；T0–T3 经济；聚落/政体/外交/编年史；生态演替；命令队列/4096 桶时间轮/`freq.ron` 分频注册表/固定工作量预算状态机；`power` 命令化；实现 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`HookDispatch` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data` | **不依赖 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`**；不直接做磁盘 IO/网络/LLM | `cargo tree` 断言；同种子 2000 tick 哈希；无整图扫描告警；阶段顺序快照；`GATE-14` 无浮点/无哈希序〔R0:C-04/GATE-14〕 | M0 骨架 → M1–M4 |
| `CRATE-10` | `wb_save` | 段 0–22 编解码（`〔R0:C-03/SAVE-00..22〕` + footer `file_hash`）、TOC/逐段 hash/校验、压缩、迁移链、`world_hash`/`PartsHash`/`StateHash` 实现（由 `wb_api::SaveSectionProvider` 取段）、回放日志与差分；原子写 + 3 代备份；`migrate-samples` | `wb_core`、`wb_api`、`wb_world`、`wb_data`（及序列化/哈希库） | `wb_sim` 实现（只依赖 trait）；不依赖 `bevy_*`；不调用模拟可变接口 | 旧档金样；8 种损坏变体拒绝且原档不变；`encode→decode→encode` 逐字节；`GATE-05`〔R0:C-04/GATE-05〕 | M0 头/往返 → M1 迁移 |
| `CRATE-11` | `wb_net`（P2） | 主机排序的确定性合作锁步：意图→排序者赋 `seq/commit_tick = host_tick + D (D=2)`→广播 `CommandBatch`→各端同 `step_world` 重算；快照 cut-over + 缓冲重放 + Epoch 门控；状态同步/权威主机镜像仅备选与观战；`CommandSequencer`/`SnapshotService`/重连 | `wb_core`、`wb_api`、`wb_save` | `wb_sim` 内部（快照经 `wb_api` trait）；不得被 `wb_sim` 依赖；不依赖 `bevy_*`；P2P/预测回滚不做 | D-04；epoch 不匹配丢弃；`D=2` 可配置；`GATE-15` 回放/loopback 每 50 tick 哈希一致 | P2 |
| `CRATE-12` | `wb_narrative`（P3，默认 feature 关闭） | 叙述层：`TaskSpec` 注册表、`LLMGateway`（分档/并发信号量/超时/重试/预算/审计/鉴权/测试模式 fallback/禁网）、`NarrativeScheduler`、解析校验、模板兜底、录制回放；提案→规则裁决→事件日志；默认关闭 | `wb_core`、`wb_api`、`wb_save` | `wb_sim` 内部、`bevy_*`；只经 `wb_api` 通道交互；不持世界锁；不直接写状态 | 决策边界不持世界锁；模板 fallback；成本熔断；叙事进段 21 不进 `world_hash`〔R0:C-03/SAVE-21〕 | P3 / 可选 |
| `CRATE-13` | `wb_app` | Bevy `=0.20.1`（触发条件下 `=0.18.1`）应用壳；窗口/输入/UI/渲染装配/音频/线程桥；输入带时间戳化为 `Command`（`〔R0:C-03/TYPE-15〕`）；`PowerOp` 预览/回滚；HUD 用 `bevy_ui`、调试用 `egui`；当前档位可见实体映射为 Bevy 实体（ECS 仅视图） | `wb_core`、`wb_api`、`wb_sim`（启动/驱动单模拟线程）、`wb_save`、`wb_render`；按 feature：`wb_mod`、`wb_net`、`wb_narrative`（**不含 `wb_script`**） | 直接改模拟状态；把不可见实体强映射为 Bevy 实体；把镜头状态送入模拟 | 与 `wb_headless` 哈希一致；UI 不消耗模拟随机；截图脚本 `--screenshot-script` | M0 骨架 |
| `CRATE-14` | `wb_headless` | 无头 CLI：`bench`/`replay`/`net-loopback`/`serve`/`scenario`/`longrun`/`fault`/`chaos`/`validate-content`/`gen`/`migrate-samples`；`wb_headless bench` 唯一验收入口；与 `wb_app` 共用 `World::new`；输出 `trace.jsonl`/`events.log`/`metrics.json`/`asserts.txt`/`manifest.json` | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`；可选 `wb_net`、`wb_narrative`、`wb_mod`（**不含 `wb_script`**） | `bevy_*`/`wb_render`/`wb_app`；绕过命令直接改世界（测试夹具除外） | 命令面固定；同种子与 app 哈希一致；缺字段报告无效 | M0 |

**依赖方向的硬断言（进 `verify`，按 `〔R0:C-03/CRATE-15〕` 与 `GATE-02`）**：

```text
cargo tree -p wb_sim | grep -E "bevy|wgpu|winit|wb_render|wb_save|wb_net|wb_script|wb_mod|wb_narrative"   # 必须为空
cargo tree -p wb_render | grep -E "wb_sim|wb_save"     # 必须为空
cargo tree -p wb_path | grep -E "wb_world"             # 必须为空（PassGrid 只读适配）
cargo tree -p wb_save | grep -E "wb_sim "              # 必须为空（只依赖 SaveSectionProvider trait）
cargo tree --workspace | grep -w wb_script             # 必须为空（保留名门禁，I-01 B/C-lite deferred）
cargo tree -p wb_net | grep -E "wb_sim " ; cargo tree -p wb_narrative | grep -E "wb_sim |wb_data"   # 必须为空
cargo metadata 校验 wb_app -> wb_render -> wb_api 单向；无 cycle；13 active + 1 reserved
grep -R "unsafe_code" crates/*/Cargo.toml             # 默认 forbid；白名单逐项 Note
```

- **`#![forbid(unsafe_code)]`** 默认（〔R0:C-03/ENV-01〕）；需要 `unsafe`（SIMD、FFI、`get_unchecked` 热点）的模块逐个 `#[allow(unsafe_code)]` + Note 说明理由与边界（`06-rim-rs` 的 forbid 是正面样板；计数分配器仅 dev harness）。
- **文件行数预警**：单文件 >800 行需在 PR 说明原因；>1500 行必须拆分或写明“热循环例外”；禁止 `Game.cpp` 3004 行 / `NPC.cpp` 3634 行 / `NPC::Think()` 约 1000 行的 god class（`09-goblin-camp:Source/Entity/NPC.cpp:655-662`；`07-keeperrl` 248 个 `.cpp` 全在根目录、`gui_builder.cpp` 5392 行 `[报告]`）。
- **模块边界**：每个 crate 有 `README.md` 写职责/不变量/禁止项；`SystemId` 只在 `wb_core::sys` 定义一次（〔R0:C-02/SYS-0001..0094〕全表；旧 `BATTLE` 拆为 `COMBAT`（阶段 6）+ `WAR`（阶段 7），`WorldGen`/`Elem` 等旧名只作别名）、每格字段只在 `wb_world::chunk` 定义一次（`〔R0:C-01/K-05〕`）、跨 crate 类型只在 `wb_api` 定义一次（`〔R0:C-03/TYPE-01..34〕`）；`PermId` 对外唯一身份、`Handle` 仅内部且绝不入档（〔R0:C-03/ID-01..03〕）；`OrderKey{tick,phase,priority,id}` 全序（〔R0:C-03/ID-04〕）；跨 crate 调用只经 `wb_api` 或少量门面（World/Commands/Events），禁止 `wb_sim` 里出现 2333 个 `System` 互调（`14-space-station-14` 的 `[Dependency]` 教训 `[报告]`）。
- **工作线程规则**：工作线程只产 CPU 顶点/索引与私有缓冲，主线程创建/上传 GPU 资源；GPU 资源绝不跨线程（`08-dwarfcorp` 后台线程 `new GeometricPrimitive` 仅靠 `PrimitiveMutex` 是反例 `[报告]`；`05-stella-dei` 用注释合理化并行写竞争 `05-stella-dei:src/simulation/planet.zig:466-472`）。并行只允许“只读→分区私有缓冲→按 `OrderKey` 串行提交”或“发布式只读副本”（`12-mindustry` 主线程读、寻路线程写是反例 `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131`；D-06）。这与原型实测一致：纯局部规则 + 双缓冲按块并行在所有线程数下与串行逐字节一致（`PERF_BUDGET.md` §2.3 结论 5、EV-P16）。
- **`wb_sim` 阶段顺序**：固定 **8 阶段 + `Publish` I/O 子步**（不是第 9 阶段）：1 `Command`（含 4096 桶时间轮 `pop_due`）、2 `Environment`（2a 火/水/气候/天气/灾害/植被/积分/风场；2b 元素与粗格空气/热）、3 `Perception`、4 `Planning`、5 `Adjudicate`、6 `Move`（移动/保管/战斗）、7 `Cycle`、8 `Event`（末尾 `Publish` 子步）；阶段名与职责逐字见 `〔R0:C-02/STAGE-01..08、STAGE-IO〕`。启动期自检“阶段顺序/声明式依赖冲突抛错”；阶段顺序快照进测试（参考 `14-space-station-14` `EntitySystemManager.cs:244` 的拓扑校验）。任何改阶段/改截止点必须同改事件、计分、存档版本并附测试（`L-05`）。

### 1.4 构建 profile、工具链与依赖纪律

#### 1.4.1 工具链与 `Cargo.toml` / profile 模板

- **工具链锁定**：根 `rust-toolchain.toml` 固定 `channel = "1.100.1"`（与 `prototype-results.md` 实测环境一致；本机 `CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`，C 盘满时工具链在 E 盘）；`Cargo.lock` 入库；CI 用 `cargo build --locked`。依赖升级单独 PR + 锁定文件 diff 审查 + 冒烟（`32-worldbox-mcp` 因 HarmonyX 传递依赖 `MonoMod.Backports` 与 Newtonsoft 重载冲突致 DLL 不加载，`docs/game-api-notes.md:326-336`）。
- **成员划分**：`Cargo.toml` workspace 显式列出 **13 个 active crate**（`wb_script` 为保留名、不入成员；不设 `wb_replay`/`wb_testkit`/`wb_engine`；`wb_ui` 不单列）；禁止 wildcard 路径依赖；共享依赖用 `[workspace.dependencies]` 统一版本；`edition = "2024"`、`rust-version = "1.100"`、`resolver = "3"`（〔R0:C-03/ENV-01〕）。

```toml
# 根 Cargo.toml（示意，M0 落盘；R0 C-03/ENV-01）
[workspace]
resolver = "3"
members = ["crates/wb_core", "crates/wb_api", "crates/wb_data", "crates/wb_world",
           "crates/wb_path", "crates/wb_sim", "crates/wb_save", "crates/wb_render",
           "crates/wb_app", "crates/wb_headless", "crates/wb_mod", "crates/wb_net",
           "crates/wb_narrative"]
# 注：wb_script 为保留名（CRATE-06），不创建、不入 members；wb_ui 不单列（wb_render::ui/wb_app）

[workspace.package]
edition = "2024"
rust-version = "1.100"
license = "…"                     # 代码与素材分开声明（见 §1.9）

[workspace.lints.rust]
unsafe_code = "forbid"           # #![forbid(unsafe_code)]；白名单逐项 Note
missing_docs = "warn"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
disallowed_methods = "deny"      # 禁止 HashMap::iter 进裁决等（GATE-14）

[profile.dev]
opt-level = 0
debug = true
overflow-checks = true           # 核心 crate 早期开启，抓整数回绕类确定性 bug
debug-assertions = true

[profile.dev.package."*"]
opt-level = 2                    # 重依赖（Bevy/wgpu/serde/zstd）在 dev 也开优化，
                                 # 避免 debug 运行 Bevy 极慢（06-rim-rs Cargo.toml:34-39 经验）

[profile.release]
opt-level = 3
lto = "thin"                     # 与 prototype-results 实测一致；fat LTO 需基准验证再换
codegen-units = 1
debug = 1                        # 保留行号给崩溃报告；发布包可 strip
overflow-checks = true           # R0 ENV-01：核心 crate 开；是否全工作区开以基准验证后定
panic = "unwind"                 # 保留 panic hook 写崩溃报告；改 abort 需先测崩溃可观测性
# 禁止 -C target-cpu=native（R0 ENV-01）；Bevy 精确锁 =0.20.1（仅触发条件下 =0.18.1，〔R0:C-03/BEVY-01〕）

[profile.bench]
inherits = "release"
debug = 1
```

- **特性开关纪律**：`dev-debug`（启用 `debug_assert!`、不变量审计与 `--trace` 额外检查）、`strict-content`（默认开；Mod 宽松档显式 `--mods.lax`）、`trace`（事件/阶段 trace，预分配 ring buffer）、`fault-injection`（仅测试与夜跑）。任何 feature 不得改变同种子、同 feature 集合下的规则结果；feature 组合进 CI 矩阵（至少 default、`dev-debug`、`strict-content`）。
- **debug 断言与 release**：`debug_assert!` 只在 dev/测试生效，**不能作为唯一审计**；长跑与基准末尾用显式 `audit()`（四本账、名册一致、工单龄、幽灵人口）在 release 也执行（`DEMO_VALIDATION_PLAN.md` §2.0；`L-11` 的“只在 debug 断言不算通过”）。
- **确定性相关 lint**：禁止 `std::time::Instant/SystemTime` 出现在 `wb_core/wb_data/wb_world/wb_path/wb_sim`（`wb_headless`/`wb_app` 可计时，但不得把墙钟写回模拟状态）；禁止 `thread_rng`/`rand::random`/`HashMap` 迭代顺序进入裁决路径（`HashMap` 可作索引，但遍历前必须按 `OrderKey` 排序或用 `BTreeMap`/`IndexMap`）；禁止在模拟路径用 `f32/f64` 作裁决（L1 允许的浮点位置写进“浮点替换表”）；`Instant` 仅用于遥测。
- **依赖纪律**：优先成熟实现（`serde`、`zstd`、`blake3`/`crc32fast`、`rayon`、`serde_json` 仅工具链）；**`bincode`、`rand` 不进内核**；`wb_save` 明文禁止 `bincode 1.3` 作正式格式（`PERF_BUDGET.md` §2.3 结论 9）；**禁用 `-C target-cpu=native`**（〔R0:C-03/ENV-01〕）；`cargo deny` 检查许可证与重复版本；`cargo tree -d` 进 verify（重复 `wb_sim` 视为错误，前作 `K-14`/`L-14`）；对 git 依赖必须钉 `rev` 并记入台账。
- **可复现构建**：CI 记录 `rustc -Vv`、`cargo -V`、`git_sha`、`data_hash`（内容定义集合哈希）、`Cargo.lock` 哈希进证据包；Windows 开发机路径（E 盘工具链）写进 `CONTRIBUTING.md`，避免新成员在 C 盘已满时卡住。

### 1.5 测试金字塔 T0–T9、属性与快照测试

#### 1.5.1 分层总表（与 `DEMO_VALIDATION_PLAN.md` §1.1 对齐）

| 层 | 名称 | 目的与典型用例 | 工具/入口 | 时机 | 预算 | 失败意味着 |
|---|---|---|---|---|---|---|
| T0 | 单元 | 纯函数/数据结构：随机流、`Table<T>` 世代槽位、`transfer`、`CellFields` 尺寸、A*、流场、`OrderKey` | `cargo test -p wb_core -p wb_data -p wb_sim` | 每次提交 | ≤60 s | 局部逻辑错 |
| T1 | 属性 | 句柄/世代不别名、空间索引 vs 穷举、A* vs Dijkstra、流场 vs Dijkstra、`OrderKey` 全序、`stream()` 同键同值异键低相关、`due()` 与逐 tick 等价、规则 `when` 无 panic、存档/嵌套数据往返 | `proptest 1.12.0`（`cargo test --features proptest`） | 提交（小样本）+ 夜间（大样本） | 提交 ≤30 s；夜间 ≤10 min | 边界/算法错 |
| T2 | 快照 | RON 校验错误文本（含 ID/字段/路径）、事件日志片段、A* 路径、tick trace、存档头/段布局、`world_hash` 稳定值 | `insta 1.49.0`（`INSTA_UPDATE=no`） | 每次提交 | ≤30 s | 输出意外变化（需显式 `cargo insta review` + 说明） |
| T3 | 确定性回归 | threads 1/8、batch 1/2/5、逐步、双实例逐 tick、阶段 checksum、LOD 切换顺序、存读续跑、`data_hash` 失配、跨平台（夜跑） | `wb_headless replay --verify` + `cargo test` | 提交（快集）+ 夜间（全矩阵）+ 跨平台 nightly | 提交 ≤3 min；夜间 ≤40 min | 确定性被破坏 |
| T4 | 场景集成 | 三组因果（触发/阻止/迟到失败）、场景库 13 条、官方三剧本 `first-minute`/`first-accident`/`first-year`、`FirstDivergence` | `cargo test --test causal_*` + `wb_headless scenario` | 提交（子集）+ 夜间（全量） | 提交 ≤2 min；全量 ≤20 min | 关系未接通或误触 |
| T5 | 故事回归 | S0–S4「火种→村落→国家」0→40,000 tick；1000 年扩展（400,000 tick）；80 年家谱（32,000 tick）；观察者一致性 | `wb_headless scenario --scenario ignite_to_realm` / `longrun` | 夜间 + 发布前（1000 年 weekly） | 40,000 tick ≤15 min（默认档预算外） | 长期漂移、耦合断裂 |
| T6 | 内容校验 | Schema、引用完整性、关系一致性、规则健康、数值 lint、三组测试骨架、规则覆盖、未读字段、死配置 | `wb_data::validate()` + `wb_headless validate-content` | 每次提交 | ≤20 s | 内容配置错误 |
| T7 | 基准回归 | 微基准（criterion/divan）+ 整机 `wb_headless bench`；相对上一基线 P95 退化 >10% 失败 | `criterion 0.8.2`（正式）/`divan 0.1.21`（迭代）；`wb_headless bench --json` | 提交（冒烟）+ 夜间（全档） | 冒烟 ≤2 min；全档 ≤60 min | 性能退化 |
| T8 | 混沌/故障注入 | 8 种故障 + 预留泄漏/流场过期/RNG 派生 salt/SaltTag 误用或错误假设计数器/迭代中结构修改/乱序/浮点/HashMap 迭代/存档段缺失/幽灵人口；随机命令流 | `wb_headless fault --all`、`chaos --seed --steps` | 夜间 + 发布前 | ≤30 min | 未覆盖交互或崩溃 |
| T9 | 性能门禁 | 报告字段齐全、`alloc_per_step.p95==0`、`unknown_rate≤5%`、`rules_evaluated_per_tick` 不异常放大、倍率如实、`invariants` 四项为真 | CI 脚本 + `bench` JSON 校验 | 提交（冒烟档）+ 夜间 | ≤1 min | 口径失守/不达标 |

可选中增强：`miri`（仅 `wb_core`/`wb_path` 的不安全代码，夜间）；`loom`（仅 `Arc<FlowField>` 发布式只读副本的并发模型，夜间，不阻塞）；`cargo llvm-cov` 只用于发现“整块没测过的模块”，**不设百分比门槛**（草案 14 §9）。`cargo nextest` 可选但不作依赖（避免锁死工具链）。

#### 1.5.2 属性测试（proptest）清单

属性测试专门打“输入空间大、边界多、手写用例容易漏”的契约。M0 起至少落以下 10 组：

```rust
// 1) 世代槽位不复用别名
proptest! { fn slot_generation_never_aliases(ops in ops_strategy()) {
    let mut t = Table::<u32>::new();
    let mut live: Vec<(u32, u32)> = vec![];               // (index, generation)
    for op in ops { match op { Insert(v) => live.push(t.insert(v)),
        Remove(h) => { if let Some(h)=choose_live(&mut live){ assert!(t.remove(h).is_some()); } }
        Get(h) => { let _ = t.get(h); } } }
    for &(idx, gen) in &live { assert_eq!(t.slot(idx).generation, gen); }
}}
// 2) 空间索引 == 暴力；3) A* 路径合法且代价 == Dijkstra；4) 流场回溯 == Dijkstra
// 5) OrderKey 全序（反对称/传递/可比较）；6) stream(seed, sys, ent, tick, salt) 同键同值、异键不相关
// 7) TimeWheel::due() 与逐 tick 扫描等价；8) RON 往返：参数/嵌套数据全字段保持
// 9) 规则 when 求值无 panic（随机事实+随机数值）；10) 存档往返：任意小世界 encode→decode→encode 逐字节一致
```

来源：`DEMO_VALIDATION_PLAN.md` §1.1 T1 行、`17-project-alice` 的 PRNG/数学函数金值测试、`33-zhulu` 的 SchemaV5/管道等价测试思想、`03-worlds` 的 `hash(Seed, cell, date)`。稳定性注意：属性测试的输入策略要限制规模（如实体数 ≤64、地图 ≤64×64），否则 CI 时间不可控；失败时 proptest 自动保存最小反例种子，必须把该种子转为固定回归测试。

#### 1.5.3 快照测试（insta）规则

- **用途**：锁定“人类可读、易漂移”的输出——RON 校验错误文本（必须含 ID/字段/文件:行）、事件日志片段（`TraceEvent` JSONL 前 N 条）、A* 路径序列、tick trace（`TraceEvent` 前 200 条）、存档头与段目录、`world_hash` 金值。
- **纪律**：`INSTA_UPDATE=no` 进 CI；`.snap` 文件入仓；任何 `cargo insta review` 的接受必须在 PR 描述“改变了哪个契约/为什么”；改了生成算法 → 同 PR 升 `gen_version` + 更新 `gen_golden.json` + 写 Note；改了 `TraceEvent` 结构 → 同 PR 升事件 schema 版本。禁止“全量接受快照”式更新，那等于关掉 T2（`DEMO_VALIDATION_PLAN.md` §6.2：M1 不算通过之“金值靠 `cargo insta` 无脑接受更新”）。
- **稳定性注意**：快照里禁止出现墙钟时间、绝对路径、HashMap 迭代顺序、随机地址；输出前排序并归一化路径（`tests/snapshots/` 相对路径）。

#### 1.5.4 契约清单驱动测试

专题 20 冲突 6 的裁决是“契约清单驱动测试”：每个模块在 `docs/contracts.md`（或由 `wb_data` 的 schema 生成）列出不变量，CI 检查“契约 → 测试名”映射缺测。建议的最小 YAML 结构：

```yaml
# docs/contracts.yaml（示意；由脚本生成 docs/coverage-map.md 与缺口报告）
contracts:
  - id: CT-JOB-01
    module: wb_sim::jobs
    statement: "JobQueue 取出未匹配项时不得移除任务；匹配失败必须回插原优先级"
    tests: [jobs::queue_never_loses_task, jobs::claim_after_remove_keeps_order]
    gate: M3
  - id: CT-SAVE-02
    module: wb_save
    statement: "存档 encode→decode→encode 逐字节一致；未识别段原样保留"
    tests: [save::roundtrip_exact, save::unknown_section_preserved]
    gate: M0
  - id: CT-RULE-03
    module: wb_data::rules
    statement: "社会规则按 source 撤销后，新关系不再套用旧规则"
    tests: [rules::remove_is_inverse_of_add, rules::relationship_after_trait_removed]
    gate: M2
```

- 契约至少覆盖：序列化/存档往返、队列不丢任务、规则可逆、存档字段全覆盖、补丁/钩子登记完整、配置键有调用点、关系对称/有向、需求可达（`demand_is_reachable`）、图标唯一、LOD 展开一致。
- **bug → 反例测试**：每个修复必须附“先失败后通过”的测试，并在测试名或注释里引用缺陷编号；`33-zhulu` 的事故档案注释（`DegenerateCityGuardPatch.cs:9-16` 记录字符串类型名补丁致 5 守卫空枪、人口 3000→300）是该制度的正面样板（`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）。
- **测试入口纪律**：不设独立 `wb_testkit` crate；除各 crate `tests/fixtures/` 的最小夹具（仅用于纯数据结构单测）外，所有测试必须经 `World::new(seed, data_hash, threads)` 或 `wb_headless` 命令；CI 静态扫描禁止测试里出现私有构造器（如 `World::default()`/`World::blank()` 对外可见）。阈值从 `01` 需求读取（如首启 3 处×6 户×2），不沿用前作遗留阈值（前作 `L-11` 的“浏览器测试要求初始乡民超过 5 万，掩盖默认开局错误”）。

### 1.6 确定性回归与回放验证

#### 1.6.1 `DetL1/DetL2/DetL3`（旧称 L1/L2/L3）与首版口径（D-02）

| 等级 | 承诺 | 覆盖范围 | 何时启用 | 检查 |
|---|---|---|---|---|
| **`DetL1`（首版硬门禁；旧称 L1，〔R0:C-04/GATE-03〕）** | 同构建×同平台×同种子×同命令×同 `data_hash`×同线程数：每 50 tick `StateHash` 逐字节一致（全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`）；**1T vs 8T 亦一致**（GAP-P04，另验并作为门禁子项） | 全部模拟状态与 `world_hash`/`StateHash`（不含 `shadow`/UI/槽位顺序/`narrative_log`；`〔R0:C-04/GATE-06〕`） | 每次提交 | `replay --verify`、双实例逐 tick、threads/batch 矩阵 |
| `DetL2`（目标，夜跑；旧称 L2） | 跨平台/跨构建逻辑一致与同构哈希 | 自研 `sqrt/acos/sin/cos` 查表或 `libm`；双实例夹具；量化/定点 | 夜跑/发布前给结论 | 跨平台 L2 报告（`DEMO_VALIDATION_PLAN.md` §4.4） |
| `DetL3`（仅联机锁步/哈希失败热点；旧称 L3） | 全定点 | 概率、坐标热点 | 仅当 `DetL2` 失败且无法用查表解决时，对指定热点启用 | 定点化等价测试；不默认 |

**关键约束**：

- **浮点进裁决必须登记**：`wb_core` 提供浮点替换表（`f32/f64` 允许的位置：渲染、插值、遥测、生成期噪声的 L2 目标），模拟裁决用整数/Q12/Q16 定点或 LUT；火蔓延、转向、需求等公式中的 `powf/cos/sin/normalized` 必须替换（基线 `C-02`；草案 02 §5）。
- **活跃块积分补结（Integrated）必须与逐步精算等价或通过独立等价测试**（`D-02` / `D12-08`），否则不得启用；`DEMO_VALIDATION_PLAN.md` §4.5 给出测试入口。
- **LOD 档位由持久模拟状态分区决定**（`Loaded/Settled/Periphery/Background`），不由渲染相机决定（`C-03`）；回放/联机锁定同一档位；错峰用派生种子 + 累计 dt / 离散概率（`p = 1 − (1 − p0)^(dt)`），避免改变每秒事件率。
- **随机只有模拟可消耗**：唯一入口 `derive_seed(seed, sys, entity, tick, salt)` / `stream(seed, sys, entity, tick, salt)`（全 u64；`〔R0:C-02/HASH-01〕`）；**`salt` 是固定 `SaltTag` 标签而非计数器**；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；**删除“各系统 salt 计数器入档”**（存档段 5 只存 `world_seed`；`〔R0:C-03/SAVE-05〕`）。渲染、镜头、UI、特效、散点不得消耗模拟随机（`K-01`、`PL-06`）；新增随机用途必须登记固定 `SaltTag`/`purpose`，`entity` 用永久 `PermId`（批次/全局动作用 0）。
- **时间与历法口径**（〔R0:C-02/§2.1、C-04/TIME-01/02〕）：`1× = 10 tick/s`（100 ms/tick）；`1 年 = 400 tick`、`1 季 = 100 tick`、**月 = 40 tick（经济账期 40）**、`日 = 240 tick`（相位/光照/HUD，与年不要求整除）；`10×/25×/50×/100× = 10/4/2/1 ms`；120 tick 仅用于议案发起等周期，**不是季**。时间轮固定 **4096 桶**（1 桶 = 1 tick，覆盖 10.24 游戏年；〔R0:C-02/WHEEL-01〕）。
- **人口口径**（〔R0:C-04/TIER-01..04〕）：512² 小档 = 具名 ≤500 + 统计群体 5,000 单位；1024² 默认档 = 具名 ≤2,000 + **统计群体（单位）20,000**；2048² 大档 = 具名 ≤8,000 + 统计群体 80,000；2048² 压力档 = 具名 ≤20,000 + **抽象人口 200,000**（仅压力档显式标注）。默认档不使用“抽象乡民/抽象人口”一词。

#### 1.6.2 双实例逐 tick 对拍与 `world_hash` / `StateHash`

```text
fn determinism_check(seed, ticks, threads_a, threads_b):
    a = World::new(seed, data_hash, threads_a)
    b = World::new(seed, data_hash, threads_b)      # 或两次独立进程（进程级隔离更硬）
    for t in 1..=ticks:
        cmd = script.commands_at(t)                   # 同一命令日志/脚本（含 tick/seq/issuer）
        a.apply(cmd); b.apply(cmd)
        a.tick();     b.tick()
        if t % 50 == 0 or t == ticks:                 # 〔R0:C-04/GATE-03〕每 50 tick StateHash；全图 world_hash 默认 400 tick 或 HashCadence
            ha = a.world_hash(); hb = b.world_hash()   # StateHash{tick, world_hash, parts}
            if ha != hb: return FirstDivergence(t, ha, hb, diff(a, b))
    return Ok

// world_hash / StateHash：只覆盖影响模拟的字段（〔R0:C-03/TYPE-17、C-04/GATE-06〕）；按稳定 ID 排序；f32 不进裁决
world_hash = blake3(
    world_seed || tick || data_hash || content_hash ||
    hash(terrain_hot_chunks_sorted_by_chunk_id) ||        # 18A 热层
    hash(allocated_warm_chunks_sorted) ||                 # 18B 已分配暖层
    hash(elem_chunks_sorted) ||                           # 18C 元素持久部分
    hash(entities_sorted_by_perm_id) ||
    hash(event_facts_bounded) ||                          # 不含 narrative_log（段 21）
    hash(per_system_state) || hash(active_lod_partition) || hash(schedule_registry_phase)
)
```

- **排除清单显式声明**：表现/缓存/临时字段（`shadow`、`river_flow` 派生、路径缓存、渲染实例、覆盖层纹理、`narrative_log`、UI、槽位/容器顺序）不进 `world_hash`/`StateHash`，但必须在 `docs/state-hash.md` 列出“为什么可排除 + 可由什么重建 + 重建幂等测试”（`〔R0:C-04/GATE-06〕`）。`06-rim-rs` 的 `fingerprint` 只含 Def 名字不含字段值是反例（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100`）。
- **场景矩阵**（`DEMO_VALIDATION_PLAN.md` §4.6 `D1–D9`）：threads 1/8；batch 1/2/5；每 tick 后只读查询/差量编码；自动保存与不保存；暂停/倍速（10×）不改状态序列；镜头移动/缩放/图层切换不改哈希；LOD 切换顺序；`data_hash` 失配拒绝；存读中点续跑；同种子 `wb_headless` 与 `wb_app` 2000 tick 哈希一致。
- **回放格式**：`header{magic, format_version, world_gen_version, content_hash, data_hash, rule_hash, seed, size, tick_rate}` + `initial_snapshot` + 命令日志（`CommandBatch`/`Command` 带 `seq/commit_tick/issuer`）+ `external_inputs`（段 22；`〔R0:C-03/SAVE-22〕`）+ `periodic_state_hashes[{tick, hash}]`；`replay --verify` 检查格式与 hash；`replay --diff a b` 输出首个不同 tick/阶段/字段；`{content,rule}` 失配拒载（`〔R0:C-04/GATE-15〕`；`DEMO_VALIDATION_PLAN.md` §4.3）。
- **失败处理**：输出 `FirstDivergence{observer, tick, action, event, resource_delta}` 五项；保留两份存档与完整种子/命令；**不得提高容差**；`[波动]` 只属于性能基准，不属于确定性测试。参考 `17-project-alice:tests/determinism_tests.cpp:95-119` 与 `13-widelands` 的 `.wse`（`13-widelands:src/network/gamehost.cc:2105-2180`）。

### 1.7 基准回归与性能门禁

#### 1.7.1 四口径分开与报告 schema（PL-17）

**四口径**：① 步耗时 `step_ms{p50,p95,p99,max}`（只计模拟执行）；② 渲染帧率 FPS（表现层，独立 GPU/驱动族）；③ 实测倍率 `speed_achieved`（只计已提交步）；④ 吞吐 `throughput_sps`（已提交步/墙钟秒）。**禁止**把“请求 100×”写成“达到 100×”；HUD 与报告只读“已提交步数”，不丢步、欠账可见（前作 `L-10`、`L-21`）。

```json
{
  "git_sha": "…", "data_hash": "…", "content_hash": "…", "seed": 3271,
  "map": "1024x1024", "ticks": 2000, "mode": "bench", "content_tier": "C0",
  "step_ms": {"p50": 1.2, "p95": 2.4, "p99": 3.1, "max": 4.0},
  "throughput_sps": 850.0, "speed_requested": 100, "speed_achieved": 17.3,
  "peak_mib": 64.0, "save_bytes": 1048576,
  "host": {"cpu": "i7-12700H", "ram_gib": 15.8, "os": "Windows 11 10.0.26100",
           "renderer": "…", "software_renderer": false, "threads": 1, "power_mode": "…"},
  "warmup": 60, "batch": 1, "runs": 3,
  "alloc_per_step": {"p50": 0, "p95": 0, "max": 0},
  "invariants": {"population": true, "custody": true, "species": true, "nutrition": true},
  "audit_violations": 0
}
```

公式（前作 `committed-speed` 与 `PL-17` 口径）：

- 实测倍率 `speed_achieved = committed_ticks / (wallclock_seconds × tick_rate)`；`committed_ticks` 只计已提交步；
- 吞吐 `throughput_sps = committed_ticks / wallclock_seconds`；
- 10 tick/s 下 100× 目标 = 每真实秒 1,000 逻辑刻，即平均每步（含传输/提交）`≤ 1 ms`；任何“可达 100×”的宣称必须附 `speed_achieved` 与差距说明；
- 缺任一必填字段视为无效报告（`DEMO_VALIDATION_PLAN.md` §8.2 的 `MetricsReport` 字段更全，至少包含 `fixture_path`/`fixture_sha256`/`test_name` 与过程指标 `ai_evals_per_tick`/`rules_evaluated_per_tick`/`path_requests_*`/`entities_by_tier`/`active_chunks`/`elem_backlog` 等）；
- 同机同构建比较；每档三次取 P95 中位数并报波动，>10% 标“环境不稳定”；软件渲染单列，不与硬件混报；跨机/跨构建结果只作参考不进门禁（`PERF_BUDGET.md` §1 口径：i7-12700H/20T·Win11、rustc 1.100.1 release、3 次运行取中位、测试期约 50% 背景负载）。

#### 1.7.2 性能回归门与阈值

| 门禁 | 阈值 | 依据 | 失败处理 |
|---|---|---|---|
| P95 退化 | 相对上一已接受基线 **>10%** 失败 | `DEMO_VALIDATION_PLAN.md` §1.3；`PL-17` | 阻断；确属必要的退化须同提交附 Note 与差距说明 |
| 热路径分配 | `alloc_per_step.p95` 由 0 变非 0 失败 | T9；零分配门 | 阻断（M0 起） |
| 路径未知率 | `unknown_rate > 5%` 失败 | T9；未知 ≠ 不可达（D-06、09 章口径） | 阻断；检查预算/分层长途 |
| 规则求值放大 | `rules_evaluated_per_tick` 异常放大（相对上一基线/内容档 >20%） | T9；内容量产质量门 | 阻断；查规则表/掩码/缓存 |
| 冒烟档 | 提交级 `bench --profile small --ticks 2000 --json`；`alloc_per_step`、`invariants` 四项、`audit_violations=0` | `DEMO_VALIDATION_PLAN.md` §1.3 | 阻断 |
| 基准完整性 | 必填字段齐全、同机同构建、`speed_requested` 与 `speed_achieved` 均出现 | PL-17 | 报告无效，阻断 |

**原型实测基线（唯一实测来源：`PERF_BUDGET.md` §2.1 / `evidence-ledger.md` v1.2 §7.2 EV-P01…P35；`【原型实测·开发机】`；预算口径见 `R0-DEC-09` / `〔R0:C-04/STG-*〕`）**：

| EV | 项 | 规模 | 实测（中位） | 用法/结论 |
|---|---|---|---|---|
| EV-P01 | CA 全量串行·动态期 | 1024² | **1.79 ms/tick**（p95 2.47–2.71）；1.71 ns/格 | 占 4 ms 峰值整步 44.8%，是 2a 常规 0.30 ms 的 6.0 倍（峰值 0.60 的约 3.0 倍）→ 全图精算禁止常态〔R0:C-04/STG-2A、DEG-01〕 |
| EV-P02 | CA 全量串行·动态期 | 2048² | **7.74 ms/tick**（干净 7.45–7.74）`[波动]` | 占大档 8 ms 的 96.8% |
| EV-P03/04 | 脏块跳过 | 1024² / 2048² | 动态 0.408/0.982 ms；静止 2.1/8.1 µs；顶部降雨 0.773/1.54 ms；局部笔刷 0.080/0.124 ms | 活跃块须压到 ≤约 10%（1024² ≤约 100/1024）才能进 2a 常规 0.30 ms；与全量逐字节一致 |
| EV-P05/06 | 并行 CA（2/4/8/20 线程） | 1024² / 2048² | 1.60× / 2.77–3.02× / 4.65–5.25× / 6.38–6.89×；逐字节一致；降雨+脏块 8T 仅 1.9–2.05× | 8 线程为拐点；工作量 <约 0.3 ms 时 rayon 不划算 |
| EV-P07/08/09 | 空间哈希 | 10 万点/2 万查询/20 万动态 | 构建 3.29 ms（32.9 ns/点）；查询 1.03–1.11 µs（朴素 81.4 µs，约 74×）；动态 46.6 ns/op | 满足 ≤2 µs 查询；生产用固定 8×8 桶 + 池化 CSR 替代 HashMap+Vec |
| EV-P10/11 | A* 短距 / 长距 | 256²、20.2% 障碍 | 短距（8–32 格）median 8.6 µs、p95 27.8 µs、扩展 P50/P95 72/220、超 384 仅 0.5%；长距（约 150 格）median 381 µs、扩展中位 2525、超 384 944/1000 | 384 预算只适合短距；长距走流场/分层 |
| EV-P12 | 流场 BFS 建场 | 256² | median 1.96 ms、p95 2.40 ms；回溯 0.5–0.8 µs | 同目标缓存窗内 ≥5 次查询就走流场；1 ms 分片需 2–3 帧 |
| EV-P13 | RNG 与噪声 | 1e8 u32 / 1024² | PCG32 109.0 ms；xoshiro256** 96.3 ms；白噪声 0.895 ms；4 倍频 fBm 40.5 ms | RNG 不是瓶颈；fBm 不可每 tick 重算 |
| EV-P14 | 存档 10 万实体（56 B/行，5.34 MiB） | 手写列式 vs bincode | 纯编码 1.22 ms / 纯解码 1.38 ms；**FNV-1a 逐字节校验另占 5.52 ms（占含校验编码 80%）** | 禁用 FNV-1a 类慢校验；用 CRC32/xxhash/blake3（`PERF_BUDGET` 标注 >5 GiB/s `[待验证]`） |
| EV-P15 | 调度 100 万条 | 160 tick | 全量 0.705 ms；全量+取模过滤 3.49 ms；位掩码 2.63 ms；预分桶索引 3.09 ms；**按 (period, phase) 分组 0.103 ms（6.3×）** | 分频实体按相位分组连续存储；不要“原槽位 SoA + 到期桶下标列表” |
| EV-P16 | 正确性校验汇总 | 3 次 | 11 单测全过；跳过==全量、并行==串行、守恒、空间哈希==朴素、A* 合法、BFS 可达集==最大连通分量、存档往返、调度 B==C==D | “并行/跳过不改变结果”的直接证据 |

**预算锚点**（唯一预算权威：`R0-DEC-09` 与 `〔R0:C-04/STG-*〕`；实测数字来源 `PERF_BUDGET.md` §2.1 / `evidence-ledger.md` v1.2 §7.2 EV-P01…P35；本册不另立数值）：10 Hz 逻辑刻 = 100 ms/tick；10×/25×/50×/100× = 10/4/2/1 ms（100× 尽力）；1024² 默认档单步上限 P95 4.00 / P99 8 ms，按 **常规负载 2.32 ms / 峰值负载 4.00 ms** 两列分配：1 `Command` 0.02/0.05；2 `Environment` 常规 0.55（2a 0.30 + 2b 0.25）/ 峰值 1.10（2a 0.60 + 2b 0.50；2b 0.50 并入 2a+2b）；3 `Perception` 0.40/0.70；4 `Planning` 0.50/0.80（= 4u 规则/效用 ≤0.30 + 4p 路径峰值 0.50；常规 0.20+0.30）；5 `Adjudicate` 0.15/0.25；6 `Move` 0.25/0.40；7 `Cycle` 0.20/0.30；8 `Event` 0.10/0.15；`Publish` I/O 子步 0.15/0.25（非第 9 阶段）。`PathQueue`：**1.0 ms/tick P95 为峰值上限/硬守卫**，常规 0.20–0.40 ms 摊销，规划内峰值子预算 0.50 ms；>0.40/0.50 节流分帧、>1.0 ms 熔断本 tick 新请求、记 `path_backlog`（〔R0:C-04/STG-4P、GATE-08、DEG-03/04〕）。旧 `PERF_BUDGET.md` §3.3 九行、2b 0.5–0.6 ms 单列、总 4.5–4.6 ms、路径 ≤0.50 均为 **deprecated 历史对照**，不得再作预算依据；**GAP-P17 已由 R0 §4.2.1 关闭**。2b 元素/气候 0.50 峰值 `[推算，待实测 GAP-P15]`；整档 P95/P99、内存与存档体积 `[待实测 GAP-P18]`。内存按 `〔R0:C-04/MEM-01..04〕`：热层 16 B/格（512² 4 MiB / 1024² 16 MiB / 2048² 64 MiB）+ 暖层/元素层/粗格另计，2048² 典型 72–90 MiB、全暖层最坏约 101 MiB；存档目标 1024² ≤8 MiB 以 1024² 热层未压缩 16 MiB 的地形压缩为**必选前提**（`[待实测 GAP-P13]`，〔R0:C-04/MEM-06、GATE-11〕）。

**基准纪律**：`wb_headless bench --seed 3271 --map 1024x1024 --speed 100 --wallclock 60 --json` 输出含 `speed_achieved` 与差距说明；`bench ca`/`bench-gen`/`bench-elem`/`bench-rehydro` 等专项沿用同 schema；render-demo **EV-P17–P24** 已实测登记（RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy，`[原型未迁移]`；B4 内置 20k 未达、自研实例批次达）、script-bench **EV-P25–P28** 已实测登记（0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`；`[原型未迁移]`）；仅 `wb_headless bench`/GAP-P18、B10/B11/集显/端到端呈现/UI 中文/真实阴影待实测，均标 `[待实测]`（`PERF_BUDGET.md` v1.1 §2.2），**不得把未迁移原型数字当验收阈值**。

### 1.8 内容校验 lint 与 `verify` / CI 管线

#### 1.8.1 三档内容校验与 lint 清单

**三档校验**（专题 20 冲突 2 裁决；与 `DEMO_VALIDATION_PLAN.md` §5.1 三层内容门一致）：

1. **内建内容（Builtin）严格失败**：RON 用 `#[serde(deny_unknown_fields)]`；缺必填字段、未知字段、悬空引用、枚举无处理器、图标缺失、重复 ID、非法范围（NaN/负数概率/零分母/越界）一律**启动失败并指出 ID/字段/文件:行**。
2. **Mod overlay 宽松但显式**：manifest 可声明 `schema_version`；旧版走迁移器；失败则**禁用该 Mod 并显示原因**，不半加载；`--mods.lax` 只给玩家手写 define 使用，告警进报告，禁止进入多人严格房（INBOX theme-13 conflict）。
3. **所有加载器输出未读字段报告与死配置报告**：类似 CDDA 的 `report_unvisited()`（`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`）；CI 做“配置键 ↔ 调用点/测试引用”双向核对——“配置存在但无调用点”与“任务名/schema 键无调用点”都报错（`28-cultivation-world-sim` 的 `history_influence` 死配置与 `RelationResolver` 零调用是反例 `[报告]`）。

**lint 检查项（`validate-content --strict` 与 `wb_data::validate()` 共同实现）**：

| 检查 | 内容 | 正例/反例 | 对应 |
|---|---|---|---|
| Schema | 字段类型/必填/未知字段/默认值只在迁移器出现 | `14` YAML Linter 起真实 server/client 校验全部原型（`14-space-station-14:Content.YAMLLinter/Program.cs:81-92`）；`02` RON 冗余项被 serde 忽略 | T6、E-5 |
| 引用完整性 | 每个 `Ref<T>` 指向存在的原型；延迟引用队列可重试（`18` `generic_factory.h:245-286`） | `10` 原型失败仍注册 `[报告]` | T27、C6 |
| 处理器覆盖 | 每个 `PowerId`/`ToolId`/`SpeciesId`/`BiomeId`/`RuleKind` 有对应处理函数或声明式处理；`every_tool_has_handler_and_icon` | `09-goblin-camp` UI 有 Patrol 按钮而 AI 无分支 `[报告]`；`09` `Camp::UpdateTier` 只有声明 | L-01、PL-19 |
| 关系一致性 | 有向关系声明对称/非对称；每类关系有三组测试（触发/阻止/迟到失败）；每条 Handwritten 规则至少 1 次 `rule_hits`（白名单 `runtime_only` 需逐条理由） | `27-neighborly` `remove_social_rule` 误调 `add_rule`；`29-phos` 1544 条关系 714 不对称 `[报告]` | T105、PL-19 |
| 规则健康 | `when` 求值无 panic；冷却/互斥齐全；纯概率阈值不得在候选层恒 ≥0.5；需求可达（`demand_is_reachable`） | `27-neighborly` `GetDivorced` 恒 ≥0.5 `[报告]`；`10` `NeedState` 死分支 `10-project-porcupine:Assets/Scripts/State/NeedState.cs:19-35` | GAP-08、事件 16 |
| 数值 lint | 区间/量纲/单位注释；概率 ∈[0,1]；分母非零；整数回绕检查；上限进数据表 | `02-gaia-maker` `ConstantDist` 上下界相同 `02-gaia-maker:src/planet/misc.rs:118-121`；`21-sandspiel` `rand_int(1)==0` `[报告]` | L-09 |
| 图标/资产唯一 | 图标 RGBA 哈希、轮廓、24 px 三哈希唯一；`icon_count_equals_registry`；工具栏由注册表生成 | 前作 71 支画笔只有 55 种像素结果 `L-11`；`01` README 称音频不随 MIT | L-11、L-17 |
| 未读字段/死配置 | 未读字段报告；配置键 ↔ 调用点双向；`unused_*` 审计 | `02` RON 冗余项；`33` `Offices.json`/`UiLayout.json`/`Traits.json` 零引用 `[报告]`；`26` 8 个 `is_applicable()` 未调用 | GAP-04、L-01 |
| 内容指纹 | `content_hash` 覆盖影响模拟的字段值（不只名字）；`data_schema_version` 入档 | `06` 指纹只含 defName（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100`） | T48、C9 |
| 内容卡片 | 新增物种/建筑/神力/规则必须附：内容卡片 + RON + 三组测试骨架 + 数值期望 + 性能预算 + 美术/图标 | 前作 `PL-19`；GAP-15 | PL-19、V0 后内容门 |

**加载器伪代码**（与专题 20 P4 对齐，改为 Rust 风格）：

```rust
fn load_content(dir: &Path, kind: ContentKind) -> Result<ContentDb, Vec<LoadError>> {
    let raw = parse_ron_dir(dir)?;                     // serde(deny_unknown_fields) + 行号
    let defs = resolve_inheritance(raw)?;              // 单父默认；多父显式顺序；列表整体替换
    let mut db = build_database(defs)?;                // 重复 ID/未知名报错
    let mut errors = vec![];
    for d in db.all() {
        if let Some(m) = d.missing_required() { errors.push(E(d.id(), "missing field", d.span(), m)); }
        if !db.has_handler(d.kind()) { errors.push(E(d.id(), "no handler", d.span(), "")); }
        if let Some(r) = db.first_dangling_ref(d) { errors.push(E(d.id(), "dangling ref", d.span(), r)); }
        if !asset_exists(d.icon()) { errors.push(E(d.id(), "missing icon", d.span(), "")); }
    }
    let unread = audit_unread_fields(&raw, &db);        // 类似 report_unvisited
    let dead = cross_check_config_keys_with_call_sites(&db); // 配置键↔调用点/测试引用
    match kind {
        Builtin if !errors.is_empty() || !unread.is_empty() => Err(errors_with_unread(errors, unread)),
        Mod => Ok(db.with_disabled_reasons(errors, unread)), // 禁用该 Mod 并显示原因
        _ => Ok(db.with_warnings(unread, dead)),
    }
}
```

#### 1.8.2 `verify` 流水线（M0 到发布）

```text
fn verify(mode = "ci" | "nightly" | "release"):
    step("fmt")        : cargo fmt --all -- --check
    step("clippy")     : cargo clippy --workspace --all-targets -- -D warnings
    step("deps")       : cargo tree -p wb_sim | grep -E "bevy|wgpu|winit|wb_render|wb_save|wb_net|wb_script|wb_mod|wb_narrative" == empty
                         && cargo tree -p wb_render | grep -E "wb_sim|wb_save" == empty
                         && cargo tree -p wb_path | grep -E "wb_world" == empty
                         && cargo tree -p wb_save | grep -E "wb_sim " == empty
                         && cargo tree --workspace | grep -w wb_script == empty      # 保留名门禁〔R0:C-03/CRATE-15〕
    step("unit")       : cargo test -p wb_core -p wb_data -p wb_world -p wb_save   # T0–T2
    step("content")    : wb_headless validate-content --strict --report out/content.json
                         && wb_data --lint --report out/lint.json
    step("determinism"): wb_headless replay --seed 3271 --ticks 2000 --compare-threads 1,8
                         && wb_headless replay --seed 135 --ticks 2000 --compare-batch 1,2,5
                         && wb_headless scenario --seed 135 --ticks 2000 --hash out/det.json
    step("save")       : wb_headless scenario --seed 135 --ticks 1000 --save mid --load mid --ticks 1000 --compare out/save.json
    step("golden")     : wb_headless gen --seed 3271 --size 1024 --threads 1,8 --golden fixtures/gen_golden.json
    step("bench-smoke"): wb_headless bench --profile small --ticks 2000 --json out/bench.json && check_report_fields(out/bench.json)
    step("notes")      : verify-agent-note-tree && verify-agent-note-format
    step("docs")       : gen-docs --check && check-anchors --ledger evidence-ledger.md && check-digit-stamps
    if mode in ("nightly", "release"):
        step("prop")      : cargo test -p wb_core -p wb_path -p wb_sim --features proptest   # T1 大样本
        step("scenario")  : wb_headless scenario --script first-minute,first-accident,first-year --json out/demo.json   # T4（V0 后）
        step("longrun")   : wb_headless longrun --seed 135,136,3271 --ticks 20000 --audit-every 400 --json out/long.json
        step("genealogy") : wb_headless longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400
        step("fault")     : wb_headless fault --all && wb_headless chaos --seed 7 --steps 5000
        step("screens")   : wb_app --screenshot-script demos/v6_shots.toml --out screenshots/   # 72 张全矩阵
        step("migrate")   : wb_headless migrate-samples --dir samples/saves --json out/migrate.json
        step("l2")        : cross-platform determinism report (Linux/Windows/macOS)
    if mode == "release":
        step("verify-full"): run V1–V6 + FT-01..16 + stress tier + clean-machine offline smoke
    assert all steps passed; write evidence bundle {git_sha, data_hash, rustc, host, results}
```

**CI 三级预算**（`DEMO_VALIDATION_PLAN.md` §1.3）：

| 阶段 | 命令/内容 | 失败处理 | 预算 |
|---|---|---|---|
| 提交级必跑 | fmt/clippy（≤2 min）；快测 T0–T2+T4 子集+T6（≤5 min）；内容门 `validate-content`+`--lint`（≤30 s）；确定性快集（≤3 min）；基准冒烟 + 报告字段（≤2 min）；截图子集 6 张（≤2 min）；生成金值（≤30 s）；笔记/数字戳（≤10 s） | 任一步失败阻断 | 合计约 15 min 内 |
| 夜间 | T1 大样本、T3 全矩阵、T4 全量、T7 全档、T8 `fault --all`+chaos、longrun 20,000×3 + 32,000 家谱、72 截图全矩阵、跨平台 L2 报告 | 通报；发布前必须绿 | ≤4 h |
| 周/发布前 | S0–S4（40,000 tick）、1000 年（400,000 tick）长跑、压力档、`verify.ps1` 全量、手工走查（验收五问 + 六视口 + 三剧本） | 阻断发布 | 数小时 |

**M0 最小检查表**（专题 20 附录 D1；与 §7.2 一致）：

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo tree -p wb_sim` 无 `bevy/wgpu/winit/wb_render/wb_save/wb_net/wb_script/wb_mod/wb_narrative`；`cargo tree -p wb_render` 无 `wb_sim/wb_save`；`cargo tree -p wb_path` 无 `wb_world`；`cargo tree --workspace | grep -w wb_script` 为空；`cargo tree -d` 无重复 `wb_sim`（〔R0:C-03/CRATE-15、C-04/GATE-02〕）
- [ ] `cargo test -p wb_core -p wb_data -p wb_world -p wb_save`（含 T-WG-01 尺寸断言）
- [ ] `wb_headless validate-content --strict`（内建内容 0 error、0 unread）
- [ ] `wb_headless replay --seed 3271 --ticks 2000 --compare-threads 1,8` 每 50 tick `StateHash` 一致（全图 `world_hash` 每 400 tick/检查点；1T vs 8T 同哈希；〔R0:C-04/GATE-03〕）
- [ ] `wb_headless scenario --seed 135 --ticks 1000 --save mid --load mid --ticks 1000` 逐字段一致
- [ ] `verify-agent-note-tree` 与 `verify-agent-note-format` 通过
- [ ] `gen-docs --check` 无脏 diff；`check-anchors --ledger evidence-ledger.md` 全部锚点存在
- [ ] 同种子 `wb_headless` 与 `wb_app` 2000 tick 哈希一致
- [ ] 证据包 `{git_sha, data_hash, rustc, host, results}` 落盘

**夜跑/发布检查表**（专题 20 附录 D2 摘要）：`longrun` 四账平衡、工单龄 0、幽灵人口 0；`bench` PL-17 全字段且 P95 不回退；`migrate-samples` 旧档金样通过、8 种损坏变体拒绝且原档字节不变；官方三剧本通过并出截图/指标；干净机器/无网启动、真实 GPU 冒烟、兼容矩阵更新；依赖升级单独 PR + 冒烟 + 许可证扫描；文档数字与 `evidence-ledger` 一致、新 Agent Note 通过校验。

**PR 评审清单**（专题 20 附录 D3，逐条勾选）：

- [ ] 是否改变模拟结果/遍历顺序/阶段顺序/随机消耗？若是，附确定性/回放测试。
- [ ] 是否新增字段/配置/枚举？是否同时更新 schema、存档迁移、`validate-content`、测试？
- [ ] 是否新增全局可变状态/静态缓存/`unsafe`/`unwrap`？说明理由与边界。
- [ ] 是否新增空 catch/静默降级？改为限频告警或显式错误。
- [ ] 是否有性能预算评估（每 tick 成本、内存、分配）？
- [ ] 是否新增素材/音频/字体？许可证与来源已登记，符合 AI 政策。
- [ ] 是否更新 CHANGELOG/文档/Agent Note？
- [ ] 是否运行 `verify` 并附证据（日志/哈希/截图）？

### 1.9 代码规范、文档生成、日志诊断与崩溃上报

#### 1.9.1 代码规范与模块边界

- **格式与静态检查**：`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets -- -D warnings`；`unsafe` 默认禁止、白名单逐项审查；`unwrap()/expect()` 禁止出现在可恢复路径（用 `Result` + `thiserror` 上下文错误，错误消息带实体/内容 ID 或路径）；`panic!` 只允许在“不可恢复的不变量破坏”且必须带诊断信息。
- **序列化规则**：内容与存档结构统一 `#[serde(deny_unknown_fields)]`；迁移期可显式 `#[serde(default)]`，但只能出现在 `migrate_vN_to_vN+1` 的中间结构里，且配迁移函数与旧档金样（`T47`、`C9`）；`serde(default)` 不是迁移（`06-rim-rs` 教训）。
- **模块边界**：单向依赖（〔R0:C-03/CRATE-15〕）；每个 crate `README` 写职责/不变量/禁止项；`SystemId` 只在 `wb_core::sys`（〔R0:C-02/SYS-0001..0094〕）、每格字段只在 `wb_world::chunk`（〔R0:C-01/K-05〕）、跨 crate 类型只在 `wb_api`（〔R0:C-03/TYPE-01..34〕）定义一次；禁止可变全局（`static mut`/`OnceLock<Mutex<World>>`）；随机只经登记 `derive_seed`/`stream` + 固定 `SaltTag`；新增 `SystemId` 或改阶段顺序必须同 PR 改 `freq.ron` + 快照 + 测试；禁止系统间 2333 个 `System` 字段式互调（用 `wb_api` 门面/命令/事件）。
- **命名与文件组织**：`crates/wb_<domain>/src/<module>/mod.rs` 按领域拆；`mod.rs` 只做导出，逻辑在子模块；单文件 >800 行预警、>1500 行需说明；禁止 `Game.cpp`/`NPC.cpp` 式 god class（`09-goblin-camp:Source/Util/Game.cpp:1-3`、`09-goblin-camp:Source/Entity/NPC.cpp:655-662`）；禁止把规则/持久化/叙事/视图塞进同一个 Manager（`33-zhulu` `OrthodoxMandateManager` 2951 行 `[报告]`）。
- **提交与发布**：小步提交、每阶段打 tag/记录构建哈希；CHANGELOG 按“破坏性变更/迁移/修复/内容”分类；发布产物带哈希与 `--version`；禁止把“能编译”当“能加载”（`32-worldbox-mcp` 0.3.0–0.3.3 事故，`docs/game-api-notes.md:326-336`）；每个里程碑结束提交一次基线（分支/commit/构建哈希），交付物以仓库文件而非聊天为准（`L-16`）。

#### 1.9.2 文档生成与防漂移

- **唯一真源**：代码 + 测试 + 由 schema 生成的文档 > 手写文档；规格/契约文档必须与代码同步（最好由代码生成或测试锁定）；设计说明/复盘允许带日期与“过时”标记；外部资料/百科只作线索（专题 20 冲突 8）。
- **生成与校验**：`gen-docs --check`（工具清单/字段清单/能力清单/API 文档/枚举表/图标注册表）无脏 diff；`check-anchors --ledger evidence-ledger.md` 检查锚点存在；`docs/coverage-map.md` 由 01 的 MUST 表与测试名生成并校验；`scripts/gen-docs.py --check` 的教训来自 `32-worldbox-mcp` 工具数手写 6 处漂移 3 次（`[报告]`）。
- **文档头**：`last_verified_commit: <sha>` 或“基于 <版本/日期>”；引用外部项目必须回代码核对，未回读标 `[待验证]`；`17-project-alice` 文档写 zlib 实际 Zstd、`35-dfhack` 文档写 256 实际 16384、`26-worldengine` README 宣称雨影未实现，是 `D-05` 的三大实锤（`35-dfhack:library/LuaTools.cpp:506-512`、`26-worldengine:worldengine/simulations/precipitation.py:31-45`）。
- **证据台账**：`evidence-ledger.md` 每行 `ID | 值 | 口径 | 构建(git/data_hash) | 种子/步数 | 来源锚点 | 状态`；蓝图/文档只引用行 ID；旧数字保留并标 `【旧构建】/【旧规则】`，禁止当基线（`DR-02`、`PL-03`）；`check-digit-stamps` 扫描正文中无戳数字（公式内常量除外），无戳视为未验证（`DR-04`、`PL-09`）。
- **Agent Note 制度**：每个非平凡决定写 `Problem / Decision / Alternatives considered / Consequences`，`verify-agent-note-tree` + `verify-agent-note-format` 进 `verify`；每条 `L-xx` 根因至少映射 1 条规则、1 个反例测试名、1 个里程碑门禁（`PL-01`、`K-13`）；决策被推翻时新开一篇并互链，不把旧 Decision 改写成反面。

#### 1.9.3 日志、诊断、trace 与崩溃上报

- **日志**：`tracing` 结构化字段（`system`/`entity_id`/`content_id`/`tick`/`phase`/`error_code`）；级别 `error/warn/info/debug/trace`；限频告警（同类每 N 秒最多一条 + 计数）；默认脱敏，不记录用户路径/密钥/完整存档；模拟侧日志不得影响结果（日志不是随机源、不改变排序）。
- **禁止静默失败**：空 catch/`let _ =` 吞错误/`catch(Exception ignored)` 一律禁止（`08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232`、`12-mindustry` `catch(Exception ignored)` `[报告]`、`33-zhulu` 约 570 处空 catch `[报告]`）；替代做法：`warn!` 限频 + 计数器 + `DebugPanel` 可见；Mod/脚本边界隔离并限频告警，不拖垮模拟（`C7`）。
- **关键路径守护**：`wb_headless` 与 `wb_app` 都有“关键路径守护”（参考 `33-zhulu` 的 `ZhuluGuard`/`ZhuluTrace` 2 MB 截断 trace）：读档、内容加载、Mod 启用、补丁/钩子回查、存档写入失败必须可观测并拒绝半状态；`read/write/validate` 失败不覆盖当前世界与原档（`E-5`、`PL-07`）。
- **trace 与回放**：`TraceEvent { tick, phase, seq, kind, actor, target, reason, candidates[], denied_reason, parent_event_id }` 只追加；`Fact` 与 `Narrative` 标志分离（`DEMO_VALIDATION_PLAN.md` §8.2）；预分配 ring buffer 保留最近 N tick；`wb_headless --trace` 输出 `trace.jsonl`；`--play`/`trajectory` 式 UI 脚本回放（`06-rim-rs` `--play` + 差分 trace 是正面样板 `[报告]`）。
- **崩溃上报**：`std::panic::set_hook` 写本地崩溃报告：`{build, git_sha, data_hash, content_hash, tick, last_commands[16], last_phase, backtrace, thread, host}` 到 `crash/` 目录；默认只本地落盘，用户可选上传；`panic = "unwind"` 保留以写报告；`debug_assert!` 触发时区分“开发断言”与“玩家崩溃”；发布版把可恢复不变量降级为 `error!` + 拒绝对话（不继续写坏档）。
- **运行时诊断工具**：`egui` 调试面板（帧时间/阶段耗时/实体数/活跃块/`elem_backlog`/`alloc_per_step`/路径队列/流场数）；只读 inspector（ViewVariables/Toolshed 式的“按 ID 查实体/组件/字段”，不提供写入口）；数据视图覆盖层；`--trace`/`FirstDivergence`；`replay --diff`；`wb_headless fault/chaos`；浏览器/桌面截图脚本 `--screenshot-script shots.toml --out screenshots/`（V6 验收，`DEMO_VALIDATION_PLAN.md` §2.6）。
- **暂停与看门狗**：暂停用引用计数/作用域令牌（PauseToken），不用全局 bool（`14-space-station-14` `NodeGroupSystem.PauseUpdating` 单 bool 并发天灾竞态是反例 `[报告]`）；外部工具/控制面（如 MCP 桥）的 deadline 是排队 deadline，不是看门狗；阻塞 I/O 留池线程，主线程只做游戏调用（`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40`；`NICE-3`）；需要时用协作式暂停点（`35-dfhack` `CoreWakeup` 思路）而非粗粒度世界锁。

#### 1.9.4 社区治理最小集与 AI 政策

| 治理项 | 最小要求 | 正例/反例 | 锚点 |
|---|---|---|---|
| LICENSE | 代码与原创素材分开声明；第三方素材逐项登记来源与许可 | `36-df-structures`/`22-sands-of-rust`/`33-zhulu`/`37-procgen-links` 仓库根无 LICENSE（本地核验）；`01-ashfolk` README 称音频不随 MIT | 专题 20 C12 |
| README | 版本/构建/验证/已知限制/目录导航；数字由脚本生成 | `23-thrive` `doc/` 与代码同步；`17` 文档写 zlib 实际 Zstd | `D-05`、`K-13` |
| CONTRIBUTING + PR 模板 | 必读规范、测试要求、证据要求、审查清单、行为准则 | `14-space-station-14:CONTRIBUTING.md:1-9`；`13-widelands` 13 条 CI | 专题 20 C12 |
| AI 政策（分级） | 禁止未声明的整包生成与版权风险素材；允许有测试/锚点/人工审查的 AI 辅助；PR 模板勾选“已运行 verify、已读改动、已附测试/证据”；生成物注明来源与许可；维护者保留关闭低质量 PR 的权利；翻译/衍生 Mod 放 fork | `14-space-station-14:README.md:35-39` 拒收整包 AI；`13-widelands:README.md:169-175`；`32` `TODOS.md`/`33` 事故档案注释证明“有锚点+测试+人工审查”的 AI 辅助能提高质量 | 专题 20 冲突 7 |
| 版本与兼容矩阵 | SemVer + CHANGELOG；宿主要素/引擎/OS/渲染后端/数据版本写入 `docs/compatibility.md`；未验证版本显式标注；依赖升级后真实冒烟 | `32-worldbox-mcp` `docs/compatibility.md` 标 0.3.0–0.3.3 “shipped DLLs that never loaded”；`31-neomodloader` 依赖只有 UID 无版本约束 | `32-worldbox-mcp:docs/game-api-notes.md:326-336` |
| Mod 治理 | 事务式启用 + 依赖图 + 三色 DFS 检环 + 版本约束 + Commit/Rollback；新下载默认禁用 + 首次安全确认；下载队列串行/超时/失败回滚；明确不支持运行期卸载 | `31-neomodloader` 的 `ModEnablePlan`/`ModDepenSolveService`/`ModDownloadService`/`WorkshopDownloadQueue`（`[报告]`）；`InstalledMod.cs:80-84` 明确“不能卸载，禁用下次启动生效” | `31-neomodloader:services/InstalledMod.cs:80-84`、`31-neomodloader:api/ModFeatureManager.cs:80-90`；§1.3 `wb_mod` |
| 安全披露 | 漏洞/存档损坏/Mod 沙箱逃逸的报告渠道与响应时限 | 无现成项目样本 `[设计]` | 专题 20 C12 |

> **版本 A/B/C 权衡（社区 AI 政策）**：A 版「拒收一切 AI 生成」——`14`/`13` 的立场，理由是最稀缺资源是维护者评审时间；对自有团队不现实，且会挡掉有测试的辅助贡献。B 版「不设政策」——低质量 PR 淹没、版权风险高。**C 版「分级政策」（本册推荐，专题 20 冲突 7 裁决建议）**：对外部 PR 拒收整包低投入生成，对内部/受信任协作者允许辅助但要求复现、测试、锚点、人工审查与许可证声明。重访信号：外部 PR 量增长导致评审积压，或 AI 生成素材的许可证风险出现真实纠纷。

---

## 2. 43 项目评测矩阵

### 2.1 读表说明与评分口径

- **范围**：37 个 git 仓库目标（`01`–`37`）+ 6 个网页/百科目标（`w01`–`w06`）= 43 行；扩展项目另见 §2.3。每行字段来自 `reports/<id>/SUMMARY.md` 的“技术栈/规模/架构范式/一句话定位/成熟度/五大精华/避坑 Top3/置信度与推荐精读指数”，不做二次发挥。
- **精华 Top3 / 避坑 Top3**：均为该 `SUMMARY.md` 的缩略；完整条目见 `reports/<id>/SUMMARY.md` 与 `ESSENCE.md`/`REPORT.md`。避坑条目是“不要照抄”的负面素材，不是推荐做法。
- **学习价值**：对《新世界盒》（2D 瓦片、个体可追溯、上帝沙盒、Rust+Bevy、Mod/联机/LLM 可选）的**直接相关度 × 可迁移性**。高 = 机制/架构可直接作蓝本或核心对照；中 = 借局部思想或作反例；低 = 仅作线索/文档旁证。
- **难度**：读懂并复用其核心机制的门槛（★ = 几百行小项目或文档；★★★★★ = 十万行级以上、需要领域先验）。**精读指数**：各 `SUMMARY.md` 的“推荐精读指数”，表示原报告建议的投入强度（不是难度）。
- **未运行声明**：43 个项目全部为静态阅读/源码回读，没有任何一个被构建、运行或实测；性能数字均为源码常量或作者注释（`PERF_BUDGET.md` 的 sim-core 原型实测除外）。标 `[报告]` 的锚点未在专题 20 回读源码。

### 2.2 完整 43 行评测矩阵

| # | id / 项目 | 语言/引擎 | 规模（摘要） | 架构范式 | 精华 Top3 | 避坑 Top3 | 学习价值 | 难度 | 精读指数 | 对本项目用途 |
|---:|---|---|---|---|---|---|---|---|---|---|
| 1 | `01-ashfolk` Ashfolk | TS/Three.js/React/WebGPU | 1282 文件；src 9.96 万行+测试 4.52 万行 | Worker SoA typed-array+活跃集+对象实体+固定序 | ①单向帧契约+时间戳命令批 ②CellSet/脏区/行位图 ③种子+稀疏差分+生成指纹 | ①每格强对象/全图扫（改火山 35 文件） ②帧字段三处同步 ③生成器变更坏旧档 | 高：TS 全栈上帝模拟蓝本 | ★★★ | ★★★★★ | 交互/差分存档/优化反例；测试结构 |
| 2 | `02-gaia-maker` Gaia Maker | Rust/Bevy 0.15 | 309 文件；74 rs/1.75 万行 | 单大 Resource+过程管线；ECS 仅壳 | ①EBM 能量平衡气候 ②碳—生物量—氧闭环查表 ③6 时代文明+事件叙事 | ①FixedUpdate 用 Time<Real> 自门控 ②ConstantDist 区间相同/OnceLock 误用 ③RON 静默忽略+0 测试+RNG 不入档 | 高：Rust+Bevy 上帝模拟骨架/气候查表 | ★★★ | ★★★★☆ | Bevy 壳与模拟分离；气候/生态近似；测试反例 |
| 3 | `03-worlds` Worlds | C#/Unity 6000 | 1326 文件；C# 7.1 万行 | 事件驱动离散时间+格级聚合 OOP+表达式 DSL Mod | ①事件排程+跳日期+局部 RNG ②PolityProminence 向量 ③闭式人口增长+自适应周期 | ①行政成本赋值覆盖 ②文化 Merge 不守恒 ③无真语言演化；事件 10 秒淡出不入档 | 高：宏观历史/聚合代理 | ★★★★ | ★★★★★ | 宏观代理/外交/文化正反例；历史必须持久化 |
| 4 | `04-songs-of-foss` Songs of the Eons | Lua/LÖVE2D+FFI C++ | 714 文件；322 Lua/6.7 万行 | 生成期 FFI SoA 定长数组+阶段管线；运行期 Lua 表 OOP+RAWS | ①分层世界生成管线 ②256² 粗格气候/Hadley/雨影 ③高程降序单趟汇流+河网 | ①README 与代码不一致/DLL 固定地址 ②隐式暂存区污染 ③性能陷阱（百万 Lua 表/线性 min） | 高：世界生成/气候/生态 | ★★★★★ | ★★★★★ | 生成管线/气候/群系/植被蓝本 + 性能反例 |
| 5 | `05-stella-dei` Stella Dei | Zig+OpenGL | 527 文件；src 6033 行 Zig | 过程式 OOP+编译期反射+SoA；模拟耦合 GL | ①测地 icosphere 网格 ②Arena+双缓冲物理层 ③有成体系的气候公式 | ①并行写竞争被合理化 ②锁重入/遍历中 remove ③O(N) 最近点/模拟嵌 GL/107 TODO | 中高：网格/气候/并行反例 | ★★★★ | ★★★★☆ | 球面/热传导公式参考；并行与无头反例 |
| 6 | `06-rim-rs` rim-rs | Rust/Bevy 0.19 | 173 rs/7.7 万行；414 test | 无引擎 Sim 状态机+job 阶段枚举+XML Def；Bevy 仅前端 | ①零 Bevy 模拟 crate+命令入口 ②哈希错峰+相机分频 LOD+固定顺序 ③XML Def 继承+DefId<T> | ①巨 Sim/线性表/每 think 重建 Vec ②DefId 存表下标+serde(default) ③魔数/同步重寻路 | 高：Rust+Bevy/Def/确定性 | ★★★ | ★★★★☆ | 依赖方向样板、Def/错峰、反例清单 |
| 7 | `07-keeperrl` KeeperRL | C++14/SDL2/OpenGL | 248 cpp+372 h/11 万行；38 配置 3.7 万行 | OOP 对象图+数据表+回调；无 ECS/VM，单线程 | ①TimeQueue 整数时间队列 ②效用行为栈+惰性任务池 ③稀疏地图+DirtyTable+惰性扇区 | ①扁平根目录/god file ②全局 Random(time) 不入档 ③静态表/注释掉测试/无测试 | 高：AI/调度/时间轮 | ★★★★ | ★★★★★ | 任务池/效用/时间队列；内容规模参考 |
| 8 | `08-dwarfcorp` DwarfCorp | C#/XNA-FNA | 2364 文件；915 cs/11.6 万行 | OOP+组件树+协程行为树+全局任务队列+Library | ①Task+Act 两级 AI ②体素 SoA+缓存句柄+切片网格 ③能力表加权 A* 服务 | ①后台线程建 GPU 网格 ②空 catch/Time.Milliseconds/Name 当 ID ③静态全局+TypeNameHandling | 中高：协程行为树/体素 | ★★★ | ★★★★ | 行为树/任务/体素；工程反例 |
| 9 | `09-goblin-camp` Goblin Camp | C++/libtcod | 445 文件；C++ 4.2 万行 | 旧式 OOP+全局单例+.dat 预设+函数指针 | ①Job 前置链+显式预留+有界匈牙利 ②最低库存自动派单 ③25Hz 分层调度+抽样节流 | ①全局单例/上帝类/无测试 ②半断线脚本桥 ③隐式编码/重容器/每 tick 线性堆区 | 高：工作匹配/库存经济 | ★★★★ | ★★★★☆ | Job/预留/匈牙利/最低库存派单蓝本 |
| 10 | `10-project-porcupine` Project Porcupine | C#/Unity 5.4+Lua | 1413 文件；3.8 万行/253 cs | OOP 管理器+XML 原型+组件+字符串事件钩子 | ①房间级环境模型 BFS ②XML 原型+参数树+可组合组件 ③三路 JobQueue+链式 State | ①JobQueue 先删后判 ②Parameter.ToJson 只写首键/存档丢字段 ③无加载校验/原型失败仍注册/死分支 | 中：教学骨架/反面教材 | ★★ | ★★★★☆ | 反面教材与教学结构对照 |
| 11 | `11-porcupine-fork` Porcupine Fork | C#/Unity 2017+Lua | 1483 文件；3.95 万行 | OOP+C# 事件+JSON 原型+Lua/C# 回调+全局单例 | ①房间大气/温度稀疏矩阵扩散 ②数据组件化家具反射发现 ③统一 Job/OrderAction | ①Parameter 同源缺陷 ②半成品/死代码 ③运行时 C# 编译+事件首参路由+原型不重置 | 中：反例为主 | ★★ | ★★★☆ | 反面教材：分叉未清旧债、可逆/接线测试 |
| 12 | `12-mindustry` Mindustry | Java17/libGDX | 4265 文件；17.3 万行 | 编译期组件拼装实体+注解生成+事件总线 | ①编译期组件/IO/同步/分组生成 ②revision JSON 字段级迁移 ③服务端权威快照+输入校验+插值 | ①主线程读寻路线程写 ②同步种子≠确定性 ③legacy writeBase/readBase 分支堆叠 | 高：代码生成/迁移/网络 | ★★★★ | ★★★★★ | revision 迁移、字段/IO 生成、权威同步/寻路预算 |
| 13 | `13-widelands` Widelands | C++17/SDL2/Lua | 725 h/cc 30.2 万行+data 11.3 万行 | 确定性锁步 RTS：Lua 数据+OOP 模拟+时间轮命令队列 | ①65536 桶时间轮命令队列 ②双经济+延迟分裂旗路网 ③Request/Supply/Transfer+优先级；无头回归 | ①粗粒度锁 ②自动保存依赖帧率 ③退回全局堆/另开经济线程 | 高：RTS/经济/确定性/测试 | ★★★★★ | ★★★★★ | 时间轮/经济物流/确定性回归/无头回归样板 |
| 14 | `14-space-station-14` Space Station 14 | C#/.NET10/RobustToolbox | 4.3 万文件；C# ~100 万行/YAML 35.2 万行 | ECS+定向/广播事件总线+DI+原型+预测回滚 | ①定向事件分发表 ②时间片预算跨帧状态机 ③顺序无关 LINDA 扩散；YAML Linter/310 集成测 | ①字典枚举查询/每 tick 全量 ②热路径每瓦片 new/全局 bool 暂停 ③系统互调 2333 依赖/事件链 | 高：ECS/内容管线/测试/事件 | ★★★★★ | ★★★★★ | 事件总线设计、内容 lint、集成测试范本；非内核直接照抄 |
| 15 | `15-ss14-docs` SS14 Docs | Markdown/mdBook | 611 文件；340 md/4.9 万行 | 文档仓（ECS+DI+YAML+预测） | ①ECS 硬边界与事件范式 ②预测与网络体系 ③YAML 继承+partial 覆盖 | ①预测陷阱（IsFirstTimePredicted/Dirty） ②旧更新循环/每 tick Dirty ③YAML 列表替换非合并；文档 Outdated | 高：官方规范一手 | ★★ | ★★★★★ | 文档规范/内容继承语义/预测反例 |
| 16 | `16-veloren` Veloren | Rust workspace 25 crates | 1.19 万文件；1026 rs/41 万行 | 静态生成+独立 rtsim 离屏表+在场 ECS 三层 | ①rtsim 离屏模拟层 ②Loaded/Simulated 双模式+ActorId ③错峰跳帧+累计 dt+并行 | ①未加载 NPC 常驻 ECS 被否 ②rtsim 版本不符硬清空 ③运行期经济冻结不 tick | 高：Rust 架构/LOD/离屏 | ★★★★★ | ★★★★☆ | 离屏/LOD、错峰并行、Rust workspace 样例 |
| 17 | `17-project-alice` Project Alice | C++20/CMake | 1510 文件/302MB | 数据导向 SoA+schema 代码生成+固定 tick+命令总线 | ①dcon schema 生成 SoA ②单线程固定 tick+三套 checksum ③市场-劳动力-价格-贸易闭环 | ①文档与代码代差 ②硬编码容量上限/compactable 句柄 ③复杂 AI 缺测试/宿敌条件恒假 | 高：SoA/确定性/经济 | ★★★★★ | ★★★★★ | 单一 schema 生成、确定性矩阵、经济模型 |
| 18 | `18-cataclysm-dda` CDDA | C++17/SDL3/Catch2 | 1.05 万文件；C++ 63.9 万行 | OOP+全局单例+多态长动作+行为树+工厂 | ①三层空间切片 submap ②双尺度代理/物化 ③统一数据工厂+延迟引用 | ①新动作字段塞公共结构 ②宏观常驻完整对象 ③全局临时状态/过粗近似（A* 包围盒） | 高：数据工厂/存档迁移/地图 | ★★★★★ | ★★★★★ | 数据校验/未读字段/旧档金样/子地图 LOD |
| 19 | `19-citybound` Citybound | Rust nightly(2020)+WASM/React | 212 文件；Rust 2.2 万行 | 纯 Actor 单线程+声明式规划差分+YAML 规则 | ①Gesture→Plan 纯函数差分 ②KnownState 增量+同构 WASM UI Actor ③车道 Actor 聚合车辆 | ①static mut/每实体 Actor ②半成品决策链空实现 ③thread_rng/线性插入 O(n²) | 中：规划/Actor 反面 | ★★★★ | ★★★★☆ | 规划差分思想；Actor/半成品反面教材 |
| 20 | `20-powder-toy` The Powder Toy | C++20/SDL2/Lua | 859 文件；9.57 万行/195 元素 | 单线程确定性顺序粒子+粗格连续场+Element 表+Lua | ①双网格分层 CELL=4 ②56B Particle AoS+空闲链表 ③三阶段+四阈值相变+概率门 | ①legacy 双轨物理 ②热路径整图堆分配 ③跨元素硬编码反应网 | 高：CA/场/元素表 | ★★★★★ | ★★★★★ | 元素表/相变/顺序确定性、性能反例 |
| 21 | `21-sandspiel` Sandspiel | Rust/WASM/WebGL2 | 108 文件；Rust 1790 行 | 内存契约：CPU CA+GPU 流体，三数组互通 | ①4B Cell 全状态 ②两遍 tick+写戳+奇偶扫描 ③17 邻域 match 规则 | ①unsafe transmute 当枚举 ②Math.random/存档缺 winds/burns/rng ③rand_int(1)==0/u8 回绕/纹理格式错配 | 高：极简 CA/写戳 | ★★★ | ★★★★★ | 元素层 4B/写戳/更新顺序；反例（确定性/边界） |
| 22 | `22-sands-of-rust` sands-of-rust | Rust/WASM/WebGL1 | 27 文件/~850 行 | 块 CA 四相位 GPU 片元着色器 | ①BCA 消除顺序依赖 ②四相位步进网格 ③规则纹理化 mat4 取列 | ①浮点相等匹配+规则上限 255 ②CPU/GPU 布局语义错位 ③浮点 timeStep mod 4 失真/无回读无存档 | 中：GPU CA 入门 | ★★★ | ★★★★☆ | GPU BCA 思路；仅视觉层候选，不进权威 |
| 23 | `23-thrive` Thrive | C#/Godot4/Arch ECS | 8789 文件；1803 cs | 混合：ECS+属性声明系统+OOP 领域+JSON 注册 | ①纯模拟 ECS+表现投影 ②属性声明+代码生成时间表 ③Miche 生态位树+选择压力 | ①更新中增删实体/Godot 节点承载状态 ②Auto-Evo 显式种子仍不确定 ③ulong 缓存键/硬编码压力表 | 高：ECS/生态/Auto-Evo | ★★★★ | ★★★★★ | 模拟/表现分离、系统时间表、Auto-Evo-lite |
| 24 | `24-alien` ALIEN | C++23/CUDA/Vulkan | 1051 文件 | GPU 数据并行标签联合+处理器内核+Facade+Desc | ①Desc/TO/GPU 三层+稳定 ID ②指针数组+32B 堆+tick 压缩 GC ③固定步长+分频+CUDA Graph | ①每 tick 同步 GC 读回 ②静默失败/未检查返回 ③主机 rand 不可复现 | 中高：GPU 大规模/数据分层 | ★★★★★ | ★★★★★ | Desc/Runtime 分层思想；GPU 仅视觉，随机可复现 |
| 25 | `25-fantasy-map-generator` Azgaar FMG | TS/Vite/Vitest | 1984 文件；TS 21.7 万行/245 测试 | 分层数据驱动 46 步管线+渲染器 | ①两级 Voronoi grid→pack ②46 步声明式生成管线 ③统一 FlatQueue Dijkstra 扩张+预算 | ①SVG 当数据库/.map 固定下标 ②全局 Math.random 替换/多重建路径 ③无 Worker 占主线程 | 高：世界生成/命名/测试 | ★★★ | ★★★★★ | 步骤管线、扩张内核、命名、测试组织 |
| 26 | `26-worldengine` WorldEngine | Python/NumPy/PyPlatec | 80 文件/6.2 千行 | 离线顺序管线+图层字典+numpy | ①9 阶段+100 冻结子种子 ②分位阈值世界观 ③气候公式 | ①开关与死代码/参数不持久化 ②全局 RNG 跨平台不一致 ③性能/文档陷阱（无雨影/彩色模式画湿度） | 中：生成器对照 | ★★ | ★★★★☆ | 子种子/分位阈值；文档-代码核对反例 |
| 27 | `27-neighborly` Neighborly | Python/esper/Pydantic | 125 文件；src 1.4 万行 | 自研 ECS+数据 Pydantic 定义+可逆效果+同步事件 | ①概率考虑式人生事件 ②有向关系图+可逆特质/社会规则 ③历史优先事件流 | ①声明字段不接线（requirements=[]） ②remove_social_rule 误调 add_rule ③纯概率无冷却互斥 | 高：社会叙事/关系/事件史 | ★★★ | ★★★★☆ | LifeEvent/关系图/事件史；可逆与接线测试 |
| 28 | `28-cultivation-world-sim` Cultivation World Sim | Python/FastAPI+Vue3+PixiJS | 3618 文件/602 py | 数据驱动 OOP+月度 29 相位管线+LLM | ①LLM 只提案规则裁决 ②29 相位+单步快照可中断 ③事实/小故事双层记忆+LLM 网关 | ①死代码死配置/空壳相位 ②互动 Task 不取消 ③全局原型原地改写/测试 mock 死路径 | 高：LLM 边界/相位/网关 | ★★★ | ★★★★☆ | LLM 网关/测试模式/提案裁决/双层记忆 |
| 29 | `29-phos` Phos | Python/FastAPI+React | 79 文件/1.2 万行 | 过程式规则引擎+无状态 LLM 提示服务 | ①LLM 增量+双层钳制 ②PendingConsequence+两级记忆前缀 ③外交表演/裁判双调用 | ①旧 action 坏/枚举契约漂移 ②大量只展示不生效 ③无测试无 CI/数据质量（714 不对称） | 中：LLM 规则边界+反例 | ★★ | ★★★ | 延迟后果/双调用；数据 lint 反例 |
| 30 | `30-worldbox-llm` HaveCake/worldbox | Node/Express+纯 JS | 13 文件/1661 行 | 无状态 BFF+单端点 RPC+提示词配置表 | ①两层嵌套数值态契约 ②内容/格式双 System 隔离 ③三级降级解析链 | ①无持久化/历史/超时 ②公共部署共享 Key 消耗器 ③双端 sanitize 漂移/死参数 | 中：LLM 前端/提示词隔离 | ★★ | ★★☆ | 提示词隔离/降级链；反面：LLM 直接写状态 |
| 31 | `31-neomodloader` NeoModLoader | C#/.NET/Unity/BepInEx | 283 文件/170 cs/2.57 万行 | OOP 插件宿主+运行时编译+事务启用+特征 DAG+资源覆盖+补丁 | ①事务式启用计划 ②运行时 Roslyn 编译+缓存 ③全链路资源/资产覆盖；新下载默认禁用 | ①硬编码 UI 路径/publicized 无 ABI ②不可卸载/依赖无版本 ③遗留注释陷阱 | 高：Mod 加载器/治理 | ★★★★ | ★★★★★ | Mod 启用事务/依赖求解/下载治理；不学反射补丁 |
| 32 | `32-worldbox-mcp` worldbox-mcp | C# BepInEx+Python MCP | 187 文件；C# 1.15 万行+Py 3.5 千行 | 外部控制面（命令+反射适配+策略+多智能体会话） | ①PlayerLoop 主线程调度器 ②三原语+运行时资产发现 ③WorldBox 内部对象模型笔记 | ①deadline 非看门狗/主线程阻塞 IO ②HttpListener 静默不绑定 ③依赖升级 DLL 不加载 | 高：外部控制面/AI 桥 | ★★★ | ★★★★☆ | 调试/MCP 桥、权限/回合门；看门狗与依赖教训 |
| 33 | `33-zhulu-rebuild` ZhuluRebuild | C#/.NET/Unity/Harmony | 352 文件/175 cs/6.1 万行 | Manager 单例+适配器补丁+数值管道+注册表快照 v5 | ①补丁治理层+启动回查 ②两级分帧年度驱动（4ms+8 国） ③统一数值修正管道/写时复制快照 | ①custom_data 当权威串档 ②字符串类型名补丁空枪（3000→300） ③热路径反射/配置静默失败/死配置 | 高：Mod 化大型玩法/治理/数值管道 | ★★★★ | ★★★★★ | 补丁登记/快照/管道/契约测试；自研用公开钩子替代 |
| 34 | `34-worldbox-multiplayer` WorldBox True Multiplayer | C#/Unity/LiteNetLib | 202 文件/自有 C# 1.26 万行 | 闭源 OOP+Harmony 钩子+MirrorManager+中继 | ①权威主机镜像 ②三层同步（事件+分档差分+对账） ③Actor 字段 patch+轮转预算 | ①周期快照整世界重载 ②Follower 只关 AI ③服务端不校验/GetHashCode 当指纹 | 高：联机镜像/同步工程 | ★★★★ | ★★★★★ | 权威主机/镜像/状态同步反例；P2 锁步对照 |
| 35 | `35-dfhack` DFHack | C++17+Lua5.3 | 2389 文件；lib 3.4 万行+插件 5.4 万行 | 进程内钩子+结构 IDL 反射+协作暂停锁+轮询事件 | ①结构 IDL 单一事实源 ②协作式核心锁 ③VTableInterpose 优先级链 | ①轮询启发式误报/find 未比 npos ②文档漂移（256 vs 16384） ③脆弱的闭源内存改造 | 中高：工具链/调试/结构 IDL | ★★★★ | ★★★★★ | 调试/暂停点/结构 IDL；自研以显式接口替代内存依赖 |
| 36 | `36-df-structures` df-structures | XML/Perl | 166 文件/129 xml/6.5 万行 | 元数据编译：XML→XSLT→C++/Lua/反射/符号 | ①字段顺序即布局+单一 XML 生成 ②16×16 分块+32 位位压缩 ③脏位/惰性重算+预计算表 | ①假 compound/假 union/位段复用 ②字段顺序直接 memcpy 无迁移 ③巨型多态对象+手工索引 | 中：逆向 IDL/LOD 位压缩 | ★★★ | ★★★★★ | 结构 IDL/尺寸 CI/位压缩；逆向方法学 |
| 37 | `37-procgen-links` procgen_links | Markdown | 1 文件/42 URL | 无代码：三层手工分类资料索引 | ①分类即检索路径 ②球面 Voronoi 改输入不改算法 ③环境公式（侵蚀/风/生态） | ①围绕 bug 调参/不加 jitter ②加物理≠更好 ③纯纬度/本地近似不可靠 | 中：资料索引 | ★ | ★★★☆☆ | 资料入口/公式来源；仅线索 |
| 38 | `w01-gleba-itch` Gleba | Godot+Rust（Mod Lua）闭源 | 无源码/安装包 215–232MB | 生成式一次性管线+拓扑无关 tile 图+define Lua | ①地转风近似+12 采样/年 ②拓扑无关 tile 图 ③三条互斥地图导入工作流 | ①调参换速度/行星半径上限 ②气候分类不能纯纬度/2 采样不足 ③别把 SotE 能力当 Gleba 已有 | 中：气候/生成方向 | ★★★ | ★★★★☆ | 气候风带/拓扑无关/高度图导入方向；闭源，证据中 |
| 39 | `w02-stella-dei-itch` Stella Dei (itch) | Zig/OpenGL（页面+源码） | 619 项/src 29 文件 275KB | 过程式 SoA+双缓冲+状态机 | ①球面六邻域 ②有量纲热力学 ③水循环+0 维大气 | ①模拟时间用实际耗时 ②半死路径/无读档/Load 空壳 ③愿景写进商店页 | 中：设计意图/反例 | ★★ | ★★★ | 与 05 源码对照设计意图；反面：商店页≠实现 |
| 40 | `w03-keeperrl-wiki` KeeperRL Wiki | Jekyll Markdown | 620 md/636 页 | 命名条目表+继承+Effect 链+谓词 DSL | ①实时/回合共用对象数据 ②俘虏—转化—逃逸闭环 ③移民多条件加权吸引 | ①新旧口径混写 ②Bestiary 2018 过时 ③半回合历史包袱 | 中：规则/数值参考 | ★ | ★★★★☆ | 数据化规则示例；数值需回源码 |
| 41 | `w04-widelands-site` Widelands 官网 | 静态 Wiki+Sphinx | 92 页快照 | 确定性并行模拟+Lua 内容+Add-on | ①旗路搬运工+委派指挥 ②Request/Supply/Transfer+目标库存 ③工人工具+请求合成+经验晋升 | ①指针序/地址不做逻辑 ②Lua 不做重计算 ③循环依赖死锁；Wiki 过时 | 中：设计意图/规则 | ★★ | ★★★★☆ | 与 13 源码互补；避免循环依赖的开局包 |
| 42 | `w05-ss14-docs-site` SS14 文档站 | mdBook | 325 链接/82 正文页 | ECS+事件+IoC+YAML+服务端权威+预测 | ①ECS 契约 ②网络复制与预测 Dirty ③时间调度 NextUpdate/AutoPausedField | ①旧 AppearanceVisualizer/StyleNano ②预测陷阱 ③多页 Outdated | 中：与 15 互补 | ★★ | ★★★☆☆ | 预测/时间调度补充；以 15 源仓为准 |
| 43 | `w06-modloader-wiki` NML Wiki | Markdown | 44 md/约 2.7 万字符（仅 20 篇正文） | OOP+Asset/Instance 注册表+Harmony Listener/Handler | ①Listener/Handler 事件枢纽 ②Asset 原型+data 注册表 ③mod.json 依赖宏 | ①ItemAsset 多库共用 ②实例强引可热替换原型 ③oppositeArr 单向/birth [0,100]/Reload 重复 Add | 低中：仅二手线索 | ★ | ★★☆☆☆ | NML 插件/事件/资源设计二手线索；核心模拟无内容 |

> **表注**：`w01`–`w06` 为网页/百科/文档目标，难度栏降一级（读文档而非读万行源码）；`★` 数为人工判读，用于排序不用于验收。所有“避坑 Top3”中的“无测试/0 测试”等为原报告结论，不代表本调研运行过这些测试。

### 2.3 扩展项目简表（43 目标之外的高价值补充）

来源：`synthesis/blueprint/ext-research-worldsim-projects.md` 与 `ext-research-worldsim-projects-SUMMARY.md`（2026-12-17）；标注“公开文档级”的项目无源码可核。

| 项目 | 形态与关键事实 | 对本项目的启示 | 证据级别 |
|---|---|---|---|
| **Sandboxels** | 源码精读：`index.html` 21,523 行；**509 元素**；48 个行为预设；1,320 条 reaction；540 个 `.js` Mod；`maxPixelCount=13861` 上限纪律；R74n 非 OSI 许可 | 内容规模 = 属性表 + 行为预设 + 3×3 网格 DSL + 声明式反应 + 脚本 Mod 的“预设层”；但随机/顺序是**确定性反例**，不能照抄 | 源码精读 |
| **OpenFront.io** | engine 三包 166 `.ts`/55,486 行（AGPL-3.0）；core 零依赖纯 TS、测试强制包边界；每 10 tick 发状态哈希；回放逐 tick 校验并在首个不匹配处停止；`Uint8 terrain + Uint16 state` 位打包地图 | 确定性工程化（包边界 + 周期哈希 + 回放校验）+ 位打包地图；对应 `WS-06`、`WS-19` | 源码精读 |
| **The Bibites** | 公开文档/Wiki 46 页；34 基因；33 输入/15 输出神经元；`.bb8` 存档 | 个体神经-感官生态的公开设计资料；对应 I-02 小模型“直觉层”的外部参照（不进核心） | 公开文档级 |
| **Songs of Syx** | 公开文档/Wiki 15 页；8 种族；每城 10,000 居民 + 大部分自动化；道路连通外交 | “万人级与名册铁律可共存”：L2/L3 定义为“名册仍在、低频更新、聚合渲染”，新增“聚合视图 ↔ 名册抽样一致”测试（`WS-14`） | 公开文档级 |
| **Dwarf Fortress** | 公开文档/DF-structures：世界生成 → 校验 → 拒绝重试；Legends；历史 = 零玩家策略游戏日志 | 历史/编年史持久化；生成后验验收 + 拒绝重试（`WS-03`）；拒绝重试与 `Aevum` 因果锥对照 | 公开文档 + 结构 XML |
| **Noita** | Wikipedia + GDC 2019：像素 CA + 刚体分层；GPU 计算 | 像素 CA + 刚体分层路线；GPU 只作视觉层或独立子模式，不污染主世界（A-02） | 公开文档级 |
| **Sovereign** | TS/MIT；2000²、26 群系、22 资源；golden hash + 无头 CLI | 契约包 + golden hash + 无头 CLI 的最小样板 | 本地只读源码 |
| **Aevum** | 全局事件时间线 + 因果锥 + “观察即提交” | 远区 LOD 的替代思路：起因处预约事件 vs 分频近似（`WS-09`、Q-WS-02）；与 D-02/D-07 的“分频 + 积分”对照 | 公开材料 |
| **sim-rs** | `state.json` 含随机流/编辑日志/hash | 存档自描述（随机流 + 编辑日志 + hash）的最小清单 | 发现扫描级 |
| **WorldBox 本地拆解（wb-distillation）** | 0.51.2 build 719；2,906 类型/21,566 方法/132 枚举/430 Behaviour/209 Library | 内容规模是 Asset×Library×Trait×Behaviour 相乘；蓝图应补 preset 层、TraitGroup 两级与每类条目上限（`WS-01/02`） | 本地只读统计 |
| **PoliticalWorld** | WorldBox 政治 Mod；公共 API 门面 + 错峰管线 | 公共 API 门面 + 错峰（不反射私有成员）的正面思路 | 本地只读源码 |
| **sandengine** | GPU compute + Box2D | 像素 CA + 刚体分层；GPU 视觉层候选 | 本地只读源码 |
| **HerzMapper / ClassicalEconomics** | `.wbox`=zlib JSON、1 格=64px；节奏/难度/性能三组预设 | 存档格式与预设参数的外部参照；仅作线索 | 本地只读源码 |

### 2.4 六桶聚类：43 个项目怎么用

| 桶 | 项目（id） | 用法 |
|---|---|---|
| **直接蓝本**（机制/契约可直接抄） | `06-rim-rs`、`13-widelands`、`17-project-alice`、`20-powder-toy`、`16-veloren`、`09-goblin-camp`、`14-space-station-14`（事件/内容/测试）、`07-keeperrl`（时间队列/效用/任务池）、`23-thrive`（模拟/表现分离、系统时间表） | 先读 `REPORT.md` 的核心机制节，再回源码；写 1 页“可迁移契约”Note |
| **机制库**（局部思想/公式） | `04-songs-of-foss`（气候/水文/植被）、`25-fantasy-map-generator`（管线/扩张/命名/测试）、`21-sandspiel`（4B Cell/写戳）、`22-sands-of-rust`（BCA/四相位）、`24-alien`（Desc/TO 分层/守恒账本）、`27-neighborly`（LifeEvent/关系/事件史）、`28-cultivation-world-sim`（LLM 网关/相位/双层记忆）、`03-worlds`（prominence/闭式人口）、`12-mindustry`（revision 迁移/代码生成）、`01-ashfolk`（帧契约/差分指纹）、`02-gaia-maker`（EBM/碳循环查表）、`18-cataclysm-dda`（数据工厂/未读审计/submap） | 只取与自身模块相关的 1–2 个机制；其余跳过 |
| **反面教材**（实锤缺陷/失败模式） | `10-project-porcupine`、`11-porcupine-fork`、`08-dwarfcorp`、`19-citybound`、`29-phos`、`30-worldbox-llm`、`05-stella-dei`、`26-worldengine`、`31-neomodloader`（仅学治理不学反射）、`34-worldbox-multiplayer`（仅学工程教训） | 逐条对照 §4 红宝书；在评审中当“反例卡” |
| **内容量产与数据** | `14-space-station-14`、`18-cataclysm-dda`、`12-mindustry`、`31-neomodloader`、`33-zhulu-rebuild`、`35-dfhack`、`36-df-structures`、`w06-modloader-wiki`、`w03-keeperrl-wiki` | 设计 RON schema、继承/变体/标签、Mod 启用事务、数据 lint 时读 |
| **工具链/调试/外部控制面** | `32-worldbox-mcp`、`35-dfhack`、`36-df-structures`、`14-space-station-14`（Toolshed/ViewVariables）、`06-rim-rs`（`--play` 回放） | 设计调试面板/MCP 桥/结构 IDL/暂停点时读；注意看门狗与依赖教训 |
| **仅线索/设计意图** | `37-procgen-links`、`w01-gleba-itch`、`w02-stella-dei-itch`、`w04-widelands-site`、`w05-ss14-docs-site`、`w06-modloader-wiki`、`15-ss14-docs` | 只作入口与旁证；任何“实现如此”的断言必须回源码或官方文档核对（`DR-07`） |

### 2.5 三条阅读警告

1. **区分证据级别**：`SUMMARY.md` 是导航摘要；参数/公式/边界条件必须读 `REPORT.md` 或回源码；本矩阵的“精华/避坑”只保证忠实于 SUMMARY，不替代原报告。专题 20 已回读 92 条锚点；其余标 `[报告]` 的条目不得作为裁决依据。
2. **闭源边界**：`WorldBox` 本体（`32/34/31/w06/33` 的宿主）的内部规则不可见；`32-worldbox-mcp` 的 `docs/game-api-notes.md` 是第三方反编译笔记（0.51.2），`34` 是 Harmony 插件；只能写“公开声称/第三方观察”，不得写“WorldBox 内部实现是……”。
3. **未运行**：所有性能/并发/崩溃结论都是静态阅读或作者注释；`PERF_BUDGET.md` 的 sim-core 实测是唯一一手性能数据；引用任何“某项目每秒 X 步”前先看是否标了 `[自述]`/`[推断]`。

---

## 3. 分阶段学习路径

> 原则：**先读“能直接改你的代码”的项目，再读“能改你的判断”的项目**；每个项目都按“读什么 → 不读什么 → 练什么 → 交付什么”闭环，避免前作 `L-16` 的“读不完的字/上下文耗尽”。建议每读完一个项目写 1 页 Note（3 条可迁移 + 2 条不可照抄 + 1 条待验证锚点）。

### 3.1 按技术栈的学习顺序

#### 3.1.1 Rust + Bevy / Rust workspace（本项目主栈）

**顺序：`06-rim-rs` → `02-gaia-maker` → `16-veloren` → `23-thrive`（C# 但思想关键）→ `19-citybound`（反面）→ `21-sandspiel`/`22-sands-of-rust`（Rust CA）→ `17-project-alice`（C++ 但数据导向必读）**

| 阶段 | 读什么（精确到节/锚点） | 不读什么 | 练什么 | 交付物 |
|---|---|---|---|---|
| 第 1 周 | `06-rim-rs`：`crates/rimworld_sim/Cargo.toml:9-14`（零 Bevy 依赖）、`sim.rs:138-249`（Sim 状态）、`sim/save.rs:8-10,92-100`（DefId 下标/指纹反例）、`hash.rs:8-39`（哈希错峰）；`02-gaia-maker`：`src/planet/mod.rs`（单 Resource）、`manage_planet.rs:79,160-245`（Time<Real> 反例）、`misc.rs:118-121` | `06` 的 308 处 `COMPATIBILITY TODO`、Bevy UI；`02` 的 UI 20 个非核心文件 | 建 4-crate workspace（core/sim/save/app），跑通 `cargo tree -p sim` 断言、`unsafe_code=forbid`、dev 重依赖优化 profile | 1 页 Note：依赖方向 + 反例；`verify` 空壳可跑 |
| 第 2 周 | `16-veloren`：`rtsim/src/data/mod.rs:35-70`、`rtsim/src/data/actor.rs:43`（双模式）、`common/src/slowjob.rs:44-52`、`rtsim/src/rule/npc_ai/mod.rs:97-120`（错峰+累计 dt）；`23-thrive`：`doc/testing.md:12-21`、`WorldSimulation.cs:358-367`、`AutoEvoRun.cs:57-60` | `16` 的渲染/网络/specs 细节；`23` 的微生物数值 | 写一个 1 万实体的 `(seed+tick)%N` 错峰微基准，对比全量与相位分组（对照 EV-P15） | Note：离屏/LOD 与错峰；微基准 JSON（PL-17 字段） |
| 第 3 周 | `19-citybound`：`cb_planning/src/lib.rs:489-568`（Plan 差分）、`cb_server/main.rs:36-50`、`cb_util/src/random.rs:42-44`（反例）；`21-sandspiel`：`crate/src/lib.rs:28-36,180-231`（4B Cell/写戳）；`22-sands-of-rust`：`src/rules.rs:14-61`、`shaders/compute.frag:46-122` | `19` 的外部 kay crate 内部（不可见）；`22` 的 hist 细节 | 实现一个“双缓冲 + 活跃块”的 256² 沙/水 CA 原型，并与串行全量逐字节对拍 | Note：为什么不用 Actor、为什么 GPU 只做视觉；对拍测试 |
| 第 4 周 | `17-project-alice`：`docs`/`dcon_generated.txt`（54 对象/78 关系）、`system_state.cpp:4937-5570`（固定顺序）、`tests/determinism_tests.cpp:95-119`；回看 `06-rim-rs` `app/script.rs`（`--play`） | `17` 的 1.0 经济重写、LuaJIT/LLVM JIT 细节 | 写一个“单一 schema → Rust 生成/宏”的最小例子（3 个类型 + 序列化 + hash），并做 2000 tick 双实例对拍 | Note：为什么单一 schema；对拍脚本与证据包 |
| 第 5 周+ | `13-widelands` 的 `cmd_queue.h:28-96`/`economy`（第 4 册再深读）；`07-keeperrl` 的 `time_queue.h:35-76`、`monster_ai.cpp:1224-1262`；`09-goblin-camp` 的 `Job.hpp:45-160`、`JobManager.cpp:172-249` | `13` 的双线程粗锁（只作反例）；`07` 的 GUI/Steam | 时间轮 + Job 阶段机 + 预留三件套的最小实现 | Note：时间轮 vs 时间桶 vs 定时事件 |

**Rust 栈的三个“先读”理由**：`06-rim-rs` 是唯一同时具备“Rust workspace + 零 Bevy 模拟 + 自研 Def + 大量注释坑”的项目，读完能同时建立正反两套直觉；`02-gaia-maker` 是 Rust+Bevy 上帝模拟的直接姐妹项目（尽管有 0 测试与 FixedUpdate 缺陷，边界可看清）；`16-veloren` 展示 Rust 大工程如何做离屏表与错峰，但不要抄它的 rtsim 硬清空（`16-veloren:rtsim/src/data/mod.rs:35-40`）。

#### 3.1.2 C# + Unity / Godot

**顺序：`03-worlds` → `10-project-porcupine` → `11-porcupine-fork` → `08-dwarfcorp` → `23-thrive`（Godot）→ `14-space-station-14` → `31-neomodloader` → `33-zhulu-rebuild` → `34-worldbox-multiplayer` → `32-worldbox-mcp`**

| 阶段 | 重点读什么 | 学到什么 | 明确不学 |
|---|---|---|---|
| 宏观先导 | `03-worlds` 的 `PolityProminence.cs:12-31`、`CellGroup.cs:2393-2476`、`World.cs:2272-2280` | 格级聚合/闭式人口；事件消息不入档的反例 | 每格 `CellGroup` 作默认模型；无持久历史 |
| 教学骨架与反面 | `10` 的 `Parameter.cs:242-255`、`JobQueue.cs:114-153`、`NeedState.cs:19-35`；`11` 的 `TemperatureDiffusion.cs:152-160`、`PrototypeManager.cs:135-143` | “测试文件多 ≠ 正确”；可逆/接线/加载校验的反例 | 字符串参数树、运行时 C# 编译、事件首参路由、每瓦片 GameObject |
| 行为树/体素 | `08` 的 `Task.cs:9-55`、`Act.cs:20-70`、`VoxelData.cs:12-41`、`AStarPlanner.cs:343,713-719` | Task+Act 两级、体素 SoA 与缓存句柄、能力表加权 A* | 静态全局、`TypeNameHandling.Auto`、后台线程建 GPU 网格、空 catch |
| ECS/工程上限 | `23` 的 `WorldSimulation.cs:358-367`、`doc/testing.md:12-21`；`14` 的 `Content.YAMLLinter/Program.cs:81-92`、`AtmosphereSystem.LINDA.cs:117-124`、`build-test-debug.yml:53-61` | 模拟/表现分离、生命期守卫、内容 Linter、时间片预算状态机、定向事件 | 每 tick 全量查询、每瓦片 `new GasMixture`、2333 个 `[Dependency] System` 互调 |
| Mod/联机/工具 | `31` 的 `ModEnablePlan`、`ModFeatureManager.cs:80-90`、`InstalledMod.cs:80-84`；`33` 的 `ZhuluPatchRegistry.cs:56-70`、`DegenerateCityGuardPatch.cs:9-16`、`ZhuluSaveCore.cs:55-70`；`34` 的 `MirrorManager.cs:155-159`、`GameHooks.cs:618-625`；`32` 的 `MainThreadDispatcher.cs:30-40`、`game-api-notes.md:326-336` | 事务式启用、补丁登记/回查、分区快照、权威主机镜像的教训（不是锁步）、外部控制面 | 反射/Harmony/私有成员作长期契约；周期快照当兜底；Follower 只关 AI |

#### 3.1.3 C++

**顺序：`07-keeperrl` → `09-goblin-camp` → `20-powder-toy` → `13-widelands` → `18-cataclysm-dda` → `17-project-alice` → `24-alien` → `35-dfhack` → `36-df-structures`**

- **第 1 层（小体量，机制清晰）**：`07`（时间队列、效用行为栈、惰性任务池、DirtyTable 0.1 万行）与 `09`（Job/预留/匈牙利、最低库存派单、25Hz 分层调度）。注意 `07` 的全局 `Random(time)` 与 `09` 的上帝类/无测试反例（`07-keeperrl:main.cpp:354`、`09-goblin-camp:Source/Entity/NPC.cpp:655-662`）。
- **第 2 层（数据/工厂/确定性）**：`18`（三层 submap、`generic_factory`、延迟引用、`report_unvisited()`、旧档迁移）、`17`（Single schema → SoA + 固定 tick + 三套 checksum + 双实例对拍）、`13`（时间轮命令队列、双经济延迟分裂、`regression_test.py` 无头回归）。`13` 的粗锁与自动保存依赖 fps 只作反例（`13-widelands:src/logic/game.cc:883-886`）。
- **第 3 层（物理/GPU/工具）**：`20`（像素网格 + 粗格场、56B AoS、三阶段四阈值、快照差分与 RNG 入快照）、`24`（Desc/TO/GPU 三层、CUDA Graph、守恒账本；注意主机 rand 与每 tick 同步 GC 读回）、`35`/`36`（结构 IDL、协作暂停锁、尺寸 CI）。`35` 的文档漂移（`35-dfhack:library/LuaTools.cpp:506-512`）与 `36` 的“字段顺序即布局”只作方法学，不用于自研数据格式。

#### 3.1.4 TypeScript / JavaScript（含 Web 运行时）

**顺序：`01-ashfolk` → `25-fantasy-map-generator` → `19-citybound`（浏览器层）→ `37-procgen-links` → 扩展 `Sandboxels`/`OpenFront.io`**

- `01`：Worker 单向帧契约 + 时间戳命令批 + typed-array 活跃集 + `generationFingerprint`；同时读它的自述痛点（帧字段三处同步、每格强对象）作为我们 E-1/E-2 的反向注脚（`01-ashfolk:docs/plan.md:67-68`、`docs/plan.md:48-79`）。
- `25`：46 步声明式生成管线、两级 Voronoi grid→pack、统一 FlatQueue Dijkstra 扩张、245 个测试文件 + Playwright；反面是全局 `Math.random = Alea(seed)` 替换（`25-fantasy-map-generator:src/model/graph/grid-generator.ts:30-34`）与无 Worker 边界。
- `19`：声明式 `Gesture→Plan→PlanHistory→Project` 纯函数差分与 `KnownState` 增量、同构 WASM UI Actor；仅取规划/差分思想，不取每实体 Actor、`static mut`、`thread_rng`。
- 扩展：`Sandboxels`（内容预设层/反应表/上限纪律；确定性反例）、`OpenFront.io`（零依赖 core、周期哈希、回放首个不匹配停止）。

#### 3.1.5 Java（单点必读）

`12-mindustry`：只读四块——注解处理器生成实体/IO/Groups（`EntityIO.java:47-60` 的 revision 迁移）、服务端权威快照 + 输入校验 + 字段插值、后台流场预算（源码 `maxUpdate = 8 ms`、`updateFPS = 60`，不是报告写的 12 ms/30 FPS；D-06 已修正）、`BuildingComp.java:184-188` 的自认 legacy mess。不读 498 方块内容与 UI；不抄 `ControlPathfinder.java:124-131` 的跨线程无锁读写与 `catch(Exception ignored)`。

#### 3.1.6 Python（LLM/社会/生成）

**顺序：`26-worldengine` → `27-neighborly` → `28-cultivation-world-sim` → `29-phos` → `30-worldbox-llm`**

- `26`：9 阶段 + 100 冻结子种子 + 分位阈值世界观；同时看“README 宣称雨影未实现”“`is_applicable()` 未调用”的反例（`26-worldengine:worldengine/simulations/precipitation.py:31-45`）。
- `27`：概率考虑式 `LifeEvent`、有向关系图、可逆特质/社会规则、历史优先事件流、Pydantic 定义编译器；注意 `requirements=[]` 硬编码、`remove_social_rule` 误调 `add_rule`、纯概率无冷却（`27-neighborly:src/neighborly/defs/defaults.py:758-762`、`src/neighborly/helpers/relationship.py:204-208`）。
- `28`：LLM 只提案、规则裁决；29 相位月度管线 + 单步快照可中断；事实/小故事双层记忆；LLM 网关 + 测试模式（`client.py:281-496` 的 `[报告]`）；反面是空壳相位（`phases/social.py:7-14`）、死配置、全局原型原地改写、跨月 Task 不取消。
- `29`/`30`：只看“该避免什么”——枚举契约漂移（`29-phos:backend/app/services/ai_service.py:866-870`）、只展示不生效、无测试/CI；LLM 直接写状态、无超时/持久化/鉴权（`30-worldbox-llm:server.js:288-295`）；`30` 的唯一正面是内容/格式双 System 隔离（`server.js:333-344`）。

#### 3.1.7 Lua / Zig / 文档类

- `04-songs-of-foss`：生成管线与气候/水文/植被/群系/省份月度弛豫；忽略 DLL 固定地址与隐式暂存区（`04-songs-of-foss:sote/libsote/libsote.lua:125-140`）。
- `05-stella-dei`：icosphere/热传导/水循环公式参考；并行竞争与嵌 GL 是反例（`05-stella-dei:src/simulation/planet.zig:466-472`）。
- `15-ss14-docs`/`w05`：ECS 契约、YAML 继承、预测陷阱、时间调度；`w03` KeeperRL 规则手册；`w04` Widelands 设计意图；`w06` NML 二手线索；`w01`/`w02` 设计愿景与反例（商店页≠实现）。文档类一律“查证用”，不作为实现规则的一手依据。

### 3.2 按目标的学习路径

| 目标 | 第一梯队（先读，1–2 周） | 第二梯队（按需） | 反面/注意 | 产出物 | 对应专题/分册 |
|---|---|---|---|---|---|
| **网格物理/元胞/元素** | `20-powder-toy`、`21-sandspiel`、`22-sands-of-rust` | `24-alien`、`01-ashfolk`、`05-stella-dei`、`04-songs-of-foss`（水文/气候） | `22` 的浮点相等匹配与规则上限；`21` 的 `Math.random`/写戳回绕；`05` 并行写竞争 | 4 B/格元素覆盖层 + `p=v/40` 概率门 + 反应表 + 活跃块基准 | 专题 03/11；第 02 册 |
| **AI 调度/工作/寻路** | `06-rim-rs`、`07-keeperrl`、`09-goblin-camp` | `08-dwarfcorp`、`14-space-station-14`（HTN/Context Steering）、`16-veloren`、`27-neighborly`、`28-cultivation-world-sim` | `06` 巨 Sim/线性表/每 think 重建；`09` 上帝类；`10` 先删后判；GOAP/JPS 零实现，不得写成已有 | 效用 + Job 阶段机 + 预留三件套；8×8 空间桶；A* 短距 + 流场 + 降级状态机 | 专题 06/07；第 03 册 |
| **宏观历史/文明/经济** | `03-worlds`、`17-project-alice`、`13-widelands`、`25-fantasy-map-generator` | `04-songs-of-foss`、`16-veloren`、`33-zhulu-rebuild`、`28/29/30`（LLM 叙事） | `03` 事件不入档/文化不守恒；`17` 文档代差与硬编码上限；`16` 经济冻结；`29` 只展示不生效 | 事件账本 + 编年史 + T0→T3 经济 + 命名/扩张内核 + 观察者一致性 | 专题 08/09/10/16/17；第 04 册 |
| **数据/Mod/存档/逆向** | `18-cataclysm-dda`、`14-space-station-14`、`12-mindustry`、`31-neomodloader` | `33-zhulu-rebuild`、`13-widelands`、`06-rim-rs`、`35-dfhack`、`36-df-structures`、`32-worldbox-mcp`、`w06` | `10/11` 原型失败仍注册；`06` `DefId` 下标；`33` 字符串类型名补丁/custom_data；`31` 不可卸载/无版本约束 | RON 原型库 + 继承/变体/标签 + 未读字段/死配置审计 + 版本头/迁移链/旧档金样 + Mod 启用事务 | 专题 12/13；第 06 册 |
| **渲染/美术/工具** | `01-ashfolk`、`02-gaia-maker`、`25-fantasy-map-generator`、`05-stella-dei` | `14-space-station-14`（UI/调试）、`32-worldbox-mcp`、`35-dfhack`、`w04` | `08` 后台线程建 GPU 资源；`05` 模拟嵌 GL；`10` 每瓦片 GameObject；`31/w06` 热替换引用失效 | 像素相机 + 分块瓦片 + 覆盖层注册表 + 截图矩阵 + 调色板/图集 lint + 调试面板 | 专题 19；`art-baseline-research.md`；第 05 册 |
| **测试/工程治理** | `14-space-station-14`、`17-project-alice`、`13-widelands`、`23-thrive` | `33-zhulu-rebuild`、`01-ashfolk`、`20-powder-toy`、`36-df-structures`、`02-gaia-maker`（反例）、`07-keeperrl`（反例） | `02` CI 0 测试；`07` `check_serial.sh`/注释测试；`10/11` 17/22 测试文件仍有核心缺陷；`35` 文档漂移 | `verify` + T0–T9 + 契约映射 + 确定性对拍 + 证据台账 + M0–M6 门禁 | 专题 20；本册 §1/§7；第 06 册 |

### 3.3 六周“从 0 到 M0”的最小学习与产出计划

> 假设每周 8–12 小时；目标是让团队在 M0 评审前同时具备“工程手感 + 反例直觉 + 可运行骨架”。每个交付物都对应 §7.2 的 M0 检查项。

| 周 | 读（≤3 个来源，配 1 个专题小节） | 练 | 交付物（进仓库） |
|---|---|---|---|
| 第 1 周 | `06-rim-rs`（Cargo/Sim/save 反例）、`02-gaia-maker`（单 Resource/FixedUpdate 反例）、专题 20 §1–§3 | 建 workspace（`wb_core/wb_api/wb_data/wb_sim/wb_save/wb_headless/wb_render/wb_app`），跑 `cargo tree` 断言、profile 落盘 | `Cargo.toml` + `rust-toolchain.toml` + 依赖断言脚本 + 1 篇 Note |
| 第 2 周 | `17-project-alice`（determinism_tests）、`13-widelands`（regression_test/同步流）、专题 12 §1–§3 | 实现 `world_hash`/`StateHash` 清单 + 双实例逐 tick（每 50 tick）对拍 + `replay --verify`/`--diff` 骨架；写 8 种损坏档夹具 | `wb_headless replay` 最小命令 + 对拍输出 + 损坏档测试 |
| 第 3 周 | `20-powder-toy`（快照/RNG/三阶段）、`21-sandspiel`（4B Cell/写戳）、`04-songs-of-foss`（生成管线/气候） | 落 16 B 热层 `CellFields` 与 `size_of` 断言；256²/1024² 活跃块 CA 微基准；按 PL-17 输出 JSON | `bench ca` 报告 + `EV-P` 对照说明（`[原型未迁移]` 或 fixture+test） |
| 第 4 周 | `14-space-station-14`（YAML Linter/CI）、`18-cataclysm-dda`（report_unvisited/旧档）、`12-mindustry`（revision 迁移） | 写 RON schema + `validate()` 最小集（未知字段/悬空引用/无处理器/图标缺失）；写 `migrate-samples` 骨架 | `validate-content --strict` 报告 + 死配置/未读字段审计脚本 |
| 第 5 周 | `33-zhulu-rebuild`（TestRunner/契约测试/快照）、`23-thrive`（双测试栈/系统守卫）、`01-ashfolk`（测试结构与帧字段反例） | 落 T0–T2 + T6；proptest 5 组；insta 快照 5 个；`contracts.yaml` → 测试映射脚本 | `docs/contracts.yaml` + `docs/coverage-map.md` + 缺测为零报告 |
| 第 6 周 | `07-keeperrl`（时间队列/任务池）、`09-goblin-camp`（Job/预留/匹配）、`16-veloren`（离屏/错峰） | 把 66 条红宝书转为 PR 评审清单；按 §7.2 做 M0 干跑；补 `evidence-ledger` 样例与 2 篇决策 Note | M0 证据包 + 红宝书评审清单 + 复盘记录 |

### 3.4 阅读深度分级与记录法

| 级别 | 时间 | 做什么 | 产出 |
|---|---|---|---|
| L0 摘要级 | 10–15 min | 读 `SUMMARY.md` 的一句话定位/架构范式/五大精华/避坑 Top3/置信度 | 矩阵行 + “是否纳入第一梯队”判断 |
| L1 报告级 | 1–2 h | 读 `REPORT.md` 的“一句话/架构/核心机制/避坑/局限”节，跳过附录与全文代码 | 3 条可迁移 + 2 条不可照抄 |
| L2 锚点级 | 半天 | 回 `repos/<id>` 核对 3–6 条 `path:line`；记录是否与 SUMMARY 一致 | 锚点表（标“已核验/仅报告”） |
| L3 精读级 | 1–3 天 | 全文/大段读目标文件，能复述数据结构与失败模式 | 专题片段/Note/原型夹具 |

**记录模板**（放 `docs/reading-log.md` 或项目知识库）：

```text
[日期] project_id | 级别 L0–L3 | 读了哪些文件:行 | 可迁移 3 条 | 不可照抄 2 条 | 待验证 1 条 | 与本项目哪章/哪个 crate 相关
```

**反模式**：为了“读全”而通读 43 份 `REPORT.md`（前作 `L-16` 的上下文耗尽）；只读 SUMMARY 就下“某项目实现了 X”的结论（必须回源码或 REPORT）；把闭源项目 wiki 的数值当现行版本（`w03` 新旧口径混写、`w06` 半数占位页）。

---

## 4. 避坑红宝书（66 条）

> 本红宝书在专题 20 的 48 条（8 类）+ 附录 12 条（49–60）基础上，合并各专题避坑清单与前作根因 `L-01…L-18`、有效做法 `K-01…K-16`，重组为 **8 类 66 条**：性能 P-01…P-10、正确性 C-01…C-10、架构 A-01…A-09、数据 D-01…D-09、多人 M-01…M-06、LLM LLM-01…LLM-07、工程 ENG-01…ENG-09、美术/表现 ART-01…ART-06。每条给：**坑 → 后果 — 证据锚点 — 规避做法 — 对应裁决/章节**。锚点优先用专题 20 已回读的 `project_id:path:line`；只有报告来源的标 `[报告]`，不得作为裁决依据。
>
> 使用方式：设计评审时按类别过一遍；PR 模板里引用编号（如“本改动规避 P-02/ENG-06”）；每个新增的坑必须附“项目/锚点 + 规避 + 门禁”，否则不进红宝书。**编号约定**：本册 §4 表内的短编号（P-/C-/A-/D-/M-/LLM-/ENG-/ART-）只在本册内使用；跨文档、Note、PR 引用时一律加 `RB-` 前缀（如 `RB-P-01`、`RB-D-03`、`RB-ENG-06`），避免与 `CONFLICT_ADJUDICATION.md` 的 `A-01…A-03`/`D-01…D-10`、`00-baseline-review.md` 的 `C-01…C-27`、里程碑 `M0–M6` 以及前作 `L-xx`/`K-xx` 冲突。本册“对应裁决/章节”列的 `A-01`/`D-01` 等均指裁决或基线编号，不是红宝书编号。

### 4.1 性能（P-01…P-10）

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| P-01 | **每 tick 全量扫描/每系统全图遍历** → 10 Hz 下扫 40 万格不可行；新增一个火山要改 35 个文件，扩展成本线性上升 | `01-ashfolk:docs/plan.md:48-79`；`14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:290-294`（每 tick 查询全部电力组件 TODO） | 活跃集/脏块 + 分频 + 哈希错峰 + 时间轮；新系统注册到分频表而不是塞进主循环 | `L-09`、`K-06`；D-06/D-10；专题 05/11；§1.3 |
| P-02 | **热路径分配大缓冲或每瓦片 `new` 对象** → 每秒数百次大块分配，GC/分配器抖动，帧时间尖刺 | `20-powder-toy:src/simulation/Simulation.cpp:692-702`（`new char[XRES*YRES]` 在 700–702 行，235,008 B；3132–3136 为 `flood_water` 调用点；默认关）；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117-124`（每瓦片 `new GasMixture` 占约 1/5 耗时） | 池化/复用 `Scratch` 缓冲/值类型/`InlineArray`；分帧；`alloc_per_step.p95==0` 进 T9 | D-03/D-10；T13；§1.5/§1.7 |
| P-03 | **后台线程创建/销毁 GPU 资源** → 驱动层竞态/崩溃，且只在真机偶发 | `08-dwarfcorp:DwarfCorp/World/Voxels/ChunkManager.cs:178`（`[报告]`，仅靠 `PrimitiveMutex`）；`05-stella-dei:src/simulation/planet.zig:466-472`（并发上传/写入用注释合理化） | 工作线程只产 CPU 顶点/索引数组，主线程创建/上传 GPU 资源；GPU 资源绝不跨线程 | D-03；T145；§1.3 |
| P-04 | **线性表/无索引的 `id→实体` 与预留表** → 每 tick O(N) 查找；10 万实体时寻路/工作匹配卡死 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:469-485`（`pawn(id)`/预留表线性扫描 `[报告]`）；`19-citybound` `SwitchLane` O(n²)、`add_car` 线性插入 `[报告]` | `id→idx` 映射 + 8×8 空间桶 CSR + 位图/占用表 + 交换删除；预留表按 `(owner, job_id)` 索引 | D-06；C-01；§1.3 `wb_path` |
| P-05 | **每帧整份模拟拷贝给渲染/镜像** → 数 MB/帧的拷贝与序列化，帧率与吞吐双杀 | `20-powder-toy` `*rendererThreadSim = *sim`（`GameView.cpp:2821` `[报告]`）；`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2320`（每秒全量 Actor JSON 打满通道） | 双缓冲/三缓冲交换、区块增量、只读帧契约、分档差分 + 轮转预算 | D-03/D-04；T136/T137；§1.6 |
| P-06 | **未度量先并行、并行后主线程裸读** → 非确定性、偶发崩溃、`catch(ignored)` 掩盖；先串行基线被跳过 | `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131`（主线程读、寻路线程写，注释自认 “very dangerous usage”） | 先串行基线 + 对拍，再只读→分区私有缓冲→按 `OrderKey` 串行提交（或发布式不可变副本）；原型实测 8 线程 4.65–5.25× 且逐字节一致 | D-02/D-06/D-10；EV-P05/16；§1.6 |
| P-07 | **写死的上限/魔法常数/静态数组长度** → 规模一变即溢出或静默截断；“为跑通写的常量变成架构” | `12-mindustry` `Team.all = new Team[256]`、`Flowfield[256][][]` `[报告]`；`17-project-alice` 省 17000/POP 300000 写死 schema `[报告]`；`09-goblin-camp` `WAIT` 用 `Coordinate.x/5` 秒 `[报告]`；`09` `Entity::uid` 不回收 `[报告]` | 上限进数据表 + 启动断言 + 显式报错（不静默截断）；容量边界测试（同桶第 65 个对象、同格 1000 人、2048² 生成/存档/读档） | `L-09`、DR-05；D-06；§1.8 lint |
| P-08 | **自动保存/计时依赖帧率与机器速度** → 保存时机不可复现，回归测试只能轮询；暂停/倍速下计时漂移 | `13-widelands:src/logic/game.cc:883-886`（TODO 自认自动保存取决于电脑速度与 fps）；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71`（用 `ElapsedGameTime.Milliseconds`） | 固定 10 Hz tick + 世界钟/墙钟分离；保存/自动保存排成固定 gametime 的 `Command`（〔R0:C-03/TYPE-15〕）与 `AUTO_SAVE` 400 tick 时间轮项〔R0:C-02/FREQ〕；暂停期间不丢计时（累加 `frameTime` 的计时器禁用） | `T05/T06/T49`；D-02；§1.6 |
| P-09 | **慢校验/每帧整图重算/热路径新建容器** → 看似小项吃掉 80% 时间：FNV-1a 逐字节校验 5.52 ms，占含校验编码 80%；每 tick 重算 fBm 40.5 ms | `PERF_BUDGET.md` §2.1 EV-P14（`prototype-results.md` 存档段）；EV-P13（fBm）；`20-powder-toy` `flood_water`（同 P-02） | 用 CRC32/blake3/xxhash（量级 >5 GiB/s `[待验证]`），禁用逐字节 FNV-1a；噪声/粗格只缓存/增量更新；对象池/固定缓冲 | D-10；`PERF_BUDGET.md` §2.3 结论 6/9；§1.7 |
| P-10 | **活跃集/分频只改“过滤”不改存储布局** → “原槽位 SoA + 到期桶下标列表”比全扫慢 4×（3.09 ms vs 0.705 ms）；错峰过滤分支误预测 | `PERF_BUDGET.md` §2.1 EV-P15（100 万条：全量 0.705 ms、预分桶 3.09 ms、相位分组 0.103 ms）；`prototype-results.md` 表 7 | 分频实体按 `(period, phase)` 分组连续存储，或接受顺序全扫+无分支位掩码（约 0.7 ms/百万）；活跃块规则对变化块 2-tick 保留 + 3×3 邻块唤醒的放大需单独评估 | D-10、D-02；`PERF_BUDGET.md` §2.3 结论 2/10；§1.7 |

### 4.2 正确性（C-01…C-10）

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| C-01 | **随机/条件/边界写错**：`rand_int(1)==0` 恒真、条件写反、优先级错、u8 回绕、`Time.Milliseconds` 取余 → 功能静默失效或偶发；例如天气/着火条件永不触发 | `21-sandspiel:crate/src/species.rs:136,762,1179-1183`（`[报告]`：`rand_int(1)==0`、u8 回绕）；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71`；`11-porcupine-fork` `Random.Range(0, Count-1)` `[报告]`；`09-goblin-camp` `NPC::Damage:2409` `[报告]` | 边界值/属性测试；`overflow-checks=true`；重大 `if` 必附反例测试；`clippy` 告警 + 代码审查清单 | `L-05`、`K-02`；§1.4/§1.5 |
| C-02 | **声明字段/配置但不接线**（死字段、死配置、空壳函数）→ 作者以为改了有效，玩家看到不一致；测试仍 mock 死路径，造成“仍在运行”假象 | `27-neighborly:src/neighborly/defs/defaults.py:758-762`（`requirements=[]`）；`10-project-porcupine:Assets/Scripts/State/NeedState.cs:19-35`（`needPercent` 从不赋值）；`28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-14`（空相位）；`02-gaia-maker` 空瘟疫函数 `[报告]`；`28` 的 `RelationResolver` 零调用 `[报告]` | 字段唯一写入口 + 端到端测试（每个配置键至少一个调用点/测试引用）；加载期未读字段 + 死配置双向核对；`Prioritize` 用 `unused_variables` 显式 `_` 前缀 | `L-01`；G21 裁决；§1.8；`PL-19` |
| C-03 | **用帧间隔/实际耗时驱动规则** → 不同帧率/机器得到不同世界；暂停/倍速失真 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71`；`02-gaia-maker:src/manage_planet.rs:79,160-245`（`FixedUpdate` 内用 `Time<Real>` 自门控）；`w02-stella-dei-itch` `gameTime += updateTime*timeScale` `[报告]` | 固定步长内核 + 世界钟；倍速=每帧多跑 tick（不放大 dt）；表现层插值用可变 dt；暂停用 PauseToken | `T03/T05/T06`；D-02；§1.6 |
| C-04 | **预留/共享资源无协议**：先删后判、双重占用、丢任务、无超时 → 任务静默消失、工人空转、物品被两人同时搬走 | `10-project-porcupine` `JobQueue.cs:114-153`（先 `RemoveAt` 再判断 `[报告]`）；`19-citybound` `AsyncCounter` 无超时 `[报告]`；`11-porcupine-fork` `Inventory.Claim` 120 秒 TTL 可作正例（`[报告]`） | 先匹配后移除 + 显式预留状态机（`Free→Reserved→InTransit→Consumed`）+ TTL + 按 `(owner, job_id)` 释放；不足时回滚并告警 | `C-01`、`K-11`；T90；§1.5 契约 `CT-JOB-01` |
| C-05 | **存档/读档丢字段或不恢复派生** → 玩家读档后装备/需求/属性丢失；重进世界原型不刷新；旧档错位 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`（首键即 return）；`11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208`（同源）；`11-porcupine-fork:Assets/Scripts/Models/Prototypes/PrototypeManager.cs:135-143`（`isInitialized` 守卫阻止刷新）；`10-profile Character.ToJSon` 把 stats 写进 needs `[报告]` | 单一序列化通道（不为文件写第二套 `ToJson`）；全字段往返测试（`encode→decode→encode` 逐字节一致）；读档后重建派生缓存且重建幂等；存档字段注册表生成 | `T47`、`L-06`；§1.5 契约 `CT-SAVE-02`；§1.6 |
| C-06 | **双份逻辑/双份枚举漂移**：服务端/客户端、提示词/引擎各写一套 → 枚举不匹配导致奖励永不触发；双端 sanitize 结果不同 | `29-phos:backend/app/services/ai_service.py:866-870`（提示词 `trade/military/diplomatic` vs 引擎 `commercial/diplomatique/militaire`）；`30-worldbox-llm` `sanitizeState` 双端不一致 `[报告]`；`07-keeperrl` 两套视野 `sightRange=100` 与 `FOV=30` `[报告]` | 共享模块/单一常量表/由代码生成 prompt 与枚举；双端契约测试；客户端只消费 `wb_api` 类型 | D-05/D-09；T107/T148；§1.9 |
| C-07 | **可逆规则/生命周期漏洞**：`remove_social_rule` 误调 `add_rule`；死者只 `deactivate` 不销毁 → 关系图/内存线性增长，新关系套用旧规则 | `27-neighborly:src/neighborly/helpers/relationship.py:204-208`（误调 `add_rule`）；`27` 业主死亡不触发 `BusinessClosedEvent`、死者只 `deactivate` `[报告]`；`27` 儿童离村/重婚 `[报告]` | 按 `source` 撤销 + 可逆性属性测试（`add` 后 `remove` 恢复原状）；死亡清理 + 历史冷存储/归档页；长跑内存/实体数审计 | 专题 16 共识；`K-03`/`K-11`；`R-12`；§1.5 |
| C-08 | **恒真条件/无效保护/短路写反** → 热路径守卫形同虚设或每次重建；`find` 返回值未与 `npos` 比较导致分支恒真 | `11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160`（`Count != diffusion.Length` 几乎恒真）；`11` `Furniture.HasComponents` 用逻辑或 `\|\|` 恒真 `[报告]`；`35-dfhack:library/modules/EventManager.cpp:1304-1308`（`find("severed part")` 未比 `npos`） | 热路径守卫必须单测（覆盖“应重建/不应重建”两侧）；启用 `-Wunused`/clippy 级 lint；`bool` 条件代码评审必看 | `L-11`；§1.5；专题 20 §B16 |
| C-09 | **非确定随机混入核心**：`thread_rng`/`Math.random`/主机 `rand()`/`time(nullptr)` → 同种子不同结果，回放/联机/平衡研究全废 | `19-citybound:cb_util/src/random.rs:42-44`（`Uuid::from_random_bytes(thread_rng().gen())`）；`02-gaia-maker:src/planet/sim.rs:95-99`（`Sim.rng` 不存档）；`07-keeperrl:main.cpp:354`（`Random.init(time(nullptr))`）；`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69`；`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:112-130`（主机 `rand()` + GPU 原子游标） | 显式种子 PRNG 或 `derive_seed(world_seed, sys, entity, tick, salt)`/`stream(...)`（`salt` 为固定 `SaltTag`、非计数器；〔R0:C-02/HASH-01〕）；`world_seed` 入档（段 5；〔R0:C-03/SAVE-05〕）；禁止 `thread_rng`/`Math.random`/全局替换；`rand` 不进内核（〔R0:C-03/ENV-01〕） | D-02、K-01；T43/T44；§1.4 lint；§1.6 |
| C-10 | **事务顺序/批内可观察性**：第 40 步交付赶不上当步饥荒判定；批内短动作从未出现在快照；事件消息 10 秒淡出不入档 → 因果不可复盘 | 前作 `L-05`（`current-architecture.md:31-39`）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2280`（`AddEventMessage` 淡出不入档）；`03` `EventMessagePanelScript.cs:15-47` | 单步阶段表 + 每系统读写集/截止点；事实流独立于快照（开始/结束/转移都记 tick/op/from/to）；批内取放可查；为“交付 vs 饥荒”“批内短动作”“商路退粮”各留反例测试 | `L-05`、`K-10`；T12/T102；§1.3 阶段表；第 03 册 |

### 4.3 架构（A-01…A-09）

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| A-01 | **把 ECS 当模拟数据库/依赖遍历顺序** → 查询枚举按组件字典/构件型分块，顺序受存储实现影响；多线程执行器下不确定；调试要穿透组件 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698-2705`（`EntityQueryEnumerator` 仍是字典枚举，作者注释“将来用 Arch” `[报告]`） | 显式 SoA 列 + 世代槽位 + 稳定 u64 ID + 固定阶段 + `OrderKey`；ECS 只在 `wb_app` 视图层 | D-03；T17–T24；§1.3；第 05 册 |
| A-02 | **模拟—视图耦合/多内核镜像**：一份世界复制成多份可写数据；模拟内嵌 GL 无法无头；帧字段三处同步漏一处即 detached buffer | `05-stella-dei:src/simulation/planet.zig:466-472`（模拟内嵌 GL/并发注释）；`01-ashfolk:docs/plan.md:67-68`（`frame.ts`/`FrameBuilder`/`frameBuffers` 三处）；`23-thrive:src/general/base_stage/WorldSimulation.cs:358-367`/`doc/architecture.md:26-29` | `wb_sim` 零引擎；只读帧契约 `wb_api`；`wb_headless` 与 `wb_app` 同源；字段表/传输/存档由单一 schema 生成 | `L-02`、`L-14`；D-03；E-1/E-2；§1.3 |
| A-03 | **上帝类/巨型文件/扁平根目录** → 规则/持久化/叙事/视图混在一个类，改动半径失控，并行协作冲突 | `09-goblin-camp:Source/Entity/NPC.cpp:655-662`（`NPC::Think` 约 1000 行，文件 3634 行；`Game.cpp` 3004 行）；`07-keeperrl` 248 个 `.cpp` 全在根目录、`gui_builder.cpp` 5392 行 `[报告]`；`33-zhulu` `OrthodoxMandateManager` 2951 行 `[报告]`；`20-powder-toy` `Simulation.cpp` 3988 行 `[报告]` | 按领域分 crate/模块；文件行数预警（>800 说明、>1500 拆分或热循环例外）；god class 按规则/持久化/叙事/视图拆；禁止把 20 个系统塞进巨函数 | 专题 20 冲突 9；L-14；§1.3 |
| A-04 | **全局单例 + 静态暂存表** → 不可多实例、难单测、并行/重入失效、确定性回放难 | `07-keeperrl:util.h:888`（`extern RandomGen Random`）+ `main.cpp:354`（`time(nullptr)`）；`08-dwarfcorp` `Library`/`GameSettings.Current`/`EntityFactory.World` 静态 `[报告]`；`09` 全局 `Game` 单例；`04-songs-of-foss` 隐式暂存区 `tmp_bool_1/tmp_float_*` 复用 `[报告]` | 显式 `World`/`Sim` 上下文注入；静态只保留不可变常量；测试不得依赖进程全局；用参数/`Scratch` 代替暂存变量 | `L-02`；`K-13`；§1.3/§1.9 |
| A-05 | **多入口手工同步**（加模块改四处、加字段改六处）→ 编译期看不见，运行期以 detached buffer/缺字段/协议不一致爆发 | `01-ashfolk:docs/plan.md:67-68`；`01-ashfolk` 自述加模块四处可能出错 `[报告]`；`32-worldbox-mcp` 工具数手写 6 处漂移 3 次 `[报告]`；正例：`17-project-alice` 单一 `dcon_generated.txt`、`12-mindustry` 注解生成、`36` XML IDL | schema/宏/代码生成；生成物与源同 PR 更新 + CI 脏 diff 检查；`gen-docs --check`；每个字段/枚举登记只出现一次 | `L-14`、`C1`；E-1；§1.3/§1.9 |
| A-06 | **双轨规则/legacy 分支长期留在主路径** → 两套规则共享可变状态，旧写入者制造幽灵人口；维护成本随年份指数上升 | `20-powder-toy` `legacy_enable` 保留整套 `legacyUpdate`/`run_stickman_legacy` `[报告]`；`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:184-188`（注释自认 legacy mess）；`18-cataclysm-dda:src/player_activity.h:54-73`（废弃成员块 + 旧处理器双轨） | 一个构建只有一套规则语义；旧规则只经“旧存档→迁移器→新世界”单向转换；feature flag 设到期日；新规则上线用迁移样本 + 影子对账验收 | `L-04`、`L-38`；DR-03；§1.6/§1.8；专题 12 |
| A-07 | **把宿主容器/反射当长期契约**：字符串类型名补丁、publicized 私有成员、`custom_data` 当权威 → 宿主一升级就静默失效/串档 | `33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`（`HarmonyPatch("Docks",…)` 解析到 0Harmony → 5 守卫空枪 → 城市每帧 NRE、人口 3000→300）；`31-neomodloader:services/InstalledMod.cs:80-84`（不能卸载）；`33` `custom_data` 曾致天命消失/串档 `[报告]` | 自有引擎用公开稳定 API + 版本号 + 登记/回查；反射/补丁只限移植期；Mod 只经 `wb_api` 与钩子注册表；`wb_mod` 不支持运行期卸载要写明 | `C-11`、G09 裁决；D-09；§1.3 `wb_mod`；第 06 册 |
| A-08 | **把系统—系统依赖当解耦**：`[Dependency] System` 满天飞；系统互调 2333 处 → 形成隐式调用图，难替换、难测试、易循环 | `14-space-station-14` Content.Server 有 2,233 个 `[Dependency] ...System` 字段 `[报告]`（如 `RespiratorSystem`） | 跨系统调用收敛到少量门面（World/Commands/Events）；其余只依赖组件存储与定向事件/命令队列；启动期检测循环/冲突 | 专题 04；T28/T29；§1.3；第 05 册 |
| A-09 | **每瓦片一个 GameObject/每格重容器** → 内存与更新开销爆炸，10 万格即不可用；渲染与模拟耦合 | `10-project-porcupine` `TileSpriteController` 每瓦片 GameObject `[报告]`；`09-goblin-camp` 每格两个 `std::set`（`Tile.hpp:62-63` `[报告]`） | 分块 + 稀疏层 + 批处理网格/实例化渲染；每格只存紧凑定长字段（A-01 16 B/格）；实体/物品用 SoA 而非每格容器 | D-01/D-03/D-06；T53–T56；§1.3；第 02 册 |

### 4.4 数据（D-01…D-09）

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| D-01 | **数据驱动缺加载期校验**：原型失败仍注册、字符串函数名契约无校验、文件名拼写错 → 半成品进入运行期，玩家看到空功能 | `10-project-porcupine` 原型失败仍注册、`ModsManager.cs:127` 文件名拼写错 `[报告]`；`27-neighborly:src/neighborly/defs/defaults.py:758-762`；正例 `14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`、`36-df-structures` 生成器非法 XML 直接 die | 严格 schema + 引用完整性 + 枚举处理器覆盖 + 图标存在性；加载失败即停并指出 ID/字段/文件:行；内建严格、Mod 禁用并显示原因 | G21 裁决；C6；§1.8；PL-19 |
| D-02 | **字符串弱类型参数树当长期数据层** → 多键只写首键、每次 `TryParse`、缺键自动插入、类型错误运行时才爆 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`；`11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208`；`11` `Parameter.ToFloat` 每次 `TryParse` `[报告]` | 强类型 RON/结构体 + schema 版本 + 往返属性测试；热路径不解析字符串；序列化走 `serde`/生成的编解码 | `T124`；C-05；T-05 契约；§1.5 |
| D-03 | **用数组下标/表下标当稳定 ID** → 增删/排序/内容更新后旧档引用错位；`DefId` 存下标导致存档不能跨 Def 数据迁移 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`（“saves cannot be moved between different Def data”）；`10` `Room.ID` 为列表下标 `[报告]`；`08` 任务以 `Name` 当 ID `[报告]`；正例 `31`/`w06` 稳定字符串 ID + 实例/原型分离 | 单调 u64 `PersonId`/`EntityRef` + 稳定字符串内容 ID；读档按名重映射；`Table<T>` 世代槽位；内容 ID 变更走迁移表 | `L-03`、T31/T51；DR-06；§1.3 `wb_core` |
| D-04 | **`serde(default)`/缺字段静默忽略当迁移；未读字段不审计** → 配置项被静默丢弃、旧档缺字段悄悄变默认；作者以为改了有效 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100`（指纹只含 defName）；`02-gaia-maker` RON 冗余项被忽略 `[报告]`；正例 `18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`（`report_unvisited()`） | 段 0–22 + TOC/逐段 hash + footer `file_hash` + 显式 `migrate_vN_to_vN+1` 链 + 旧档金样（〔R0:C-03/SAVE-00..22〕）；未读字段报告；`#[serde(default)]` 只在迁移中间结构；`data_hash`/`content_hash` 入段 4（〔R0:C-03/SAVE-04〕） | `L-06`、C9；T47/T48；DR-04；§1.6/§1.8 |
| D-05 | **表格/模型/文档漂移**：文档写 zlib 实际 Zstd、文档写 256 实际 16384、README 宣称雨影未实现、资源字段与模型不匹配 | `17-project-alice` `docs/save_file_formats.md` 写 zlib 实际 Zstd `[报告]`；`35-dfhack:library/LuaTools.cpp:506-512`（实际 16384 文档写 256）；`26-worldengine:worldengine/simulations/precipitation.py:31-45`（降水只读温度与噪声）；`11` `default.json` 资源字段不匹配 `[报告]` | 数据与模型同源生成；文档头 `last_verified_commit`；关键数字进 `evidence-ledger` 带构建戳；引用前回代码核对；`check-anchors` 进 verify | `L-12`、`DR-07`；E-7；§1.9 |
| D-06 | **零引用配置/设计表与“看起来存在”的死代码** → 改了无效果、测试仍绿、快照分区数与自检期望不一致 | `33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:41-44`（期望 23 分区，注册 25 `[报告]`；`Offices.json`/`UiLayout.json`/`Traits.json` 零引用 `[报告]`）；`28-cultivation-world-sim` `history_influence` 死配置 `[报告]`；`26-worldengine` 8 个 `is_applicable()` 未调用 `[报告]` | CI 配置键 ↔ 调用点/测试引用双向核对；死代码要么接入要么删除；注册表 vs 期望值一致性门禁；删除/禁用需 Note | `L-01`、C-02；`PL-19`；§1.8；§6 Q-09 |
| D-07 | **内容指纹只含名字不含字段值 / 生成器变更坏旧档** → 改了字段值指纹不变，旧档“看起来兼容”实际错位；生成器改动让旧档编辑恢复到新地形 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100`（指纹只含 defName）；`01-ashfolk:src/generation/generation-fingerprint.ts:45-60`（32 位生成指纹 + 知情 UI；0.6.4 河流改造坏旧档 `[报告]`） | 指纹至少覆盖“影响模拟的字段值”；`world_gen_version` + `content_hash` + `data_schema_version` 入头；指纹不符提供“旧生成器副本/拒绝并保留原档”两条路，不静默修补 | T48；`L-06`；专题 12；§1.8 |
| D-08 | **单文件多版本号并存/白名单漏字段** → World V1/Agents V5/Population V3 各自演进，旧档缺字段靠默认值补；读档后部分场消失 | 前作 `L-06`（审查 `00-architecture.md:76-84,91,103`）；`06-rim-rs` `SAVE_VERSION=1` 无迁移 `[报告]`；`16-veloren:rtsim/src/data/mod.rs:35-40`（`CURRENT_VERSION=11` 不符硬清空） | `〔R0:C-03/SAVE-00..22〕` 段表 + `header_toc` + 逐段 `section_hash` + footer `file_hash` + 显式迁移链；未知/禁用 Mod pin 保留（段 17/19）；旧档（草案 12 编号）必须经迁移器重编号；样例档库进 CI（每个历史版本 + 恰好达上限 + 8 种损坏变体）；读档完整校验、失败不覆盖原档 | `L-06`、C9；`K-04`；§1.3 `wb_save`；§7 M0 |
| D-09 | **实例强引用可热替换原型/静态原型被原地改写** → 热重载后旧实例仍指旧原型；多局并存互相污染；字段覆写不更新引用 | `w06-modloader-wiki` `AssetLibrary<T>::Add` 覆写不更新既有引用 `[报告]`；`28-cultivation-world-sim` `world_lore_rewrite/apply.py` 原地改全局原型表 `[报告]`；`02-gaia-maker` `OnceLock` 双 `get_or_init` `[报告]` | 句柄/稳定 ID 间接引用；原型只读；热重载后重建引用或重建运行时实例；全局静态表按世界隔离（`wb_narrative` 的静态原型只读） | `T127`、T96；专题 13/17；§1.8（Mod 热重载默认 `NewWorldOnly`） |

### 4.5 多人（M-01…M-06）

> 总原则（D-04）：P0–P1 单机确定性；P2 才是“主机排序的确定性合作锁步”；状态同步/权威主机镜像只作备选与观战；不做 P2P 与预测回滚。以下多为 `34-worldbox-multiplayer` 的镜像同步教训，用于反衬“为什么不是锁步”。

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| M-01 | **Follower/被动端只关 AI 不封全部写入口** → 本地溺水/饿死/爆炸/火/地形仍会改世界，各端分叉；玩家看到不同世界 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:618-625`（`Terraform_Prefix`）；`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:687-702`（`SuppressFollowerDie_Prefix`） | 写权限表 + 逐写入口拦截 + 启动自检（不是“只关 AI”）；权威主机（King）跑唯一真实模拟，Follower 只镜像 | D-04；T50；§1.3 `wb_net`；专题 14 |
| M-02 | **周期性全量快照当兜底** → 每次快照是整世界重载，破坏性大到作者把 `PeriodicSnapshotSeconds` 设 0；每秒全量 Actor JSON 打满通道 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-159`（周期快照禁用）；`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2320`（每秒全量 JSON 教训） | 增量事件 + 分档差分 + 快照仅入房/手动/换世界；Actor 字段 patch + 轮转预算；状态同步是备选不是默认 | D-04；T41/T42；§1.6 |
| M-03 | **服务端不校验载荷/无限流/无持久化** → 任意客户端可伪造；世界不落盘、房间空即删；公共房间易被刷爆 | `34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-340`（`OnMirror` 只查会话/房间/King，不解析 Payload） | 命令权限/频率/范围校验（`maxMove = elapsed/1000*60*maxSpeed*1.1` 式上限）；世界落盘；限流与登录审计；服务端权威校验或锁步校验和 | D-04；T38；专题 14；第 06 册 |
| M-04 | **用字符串哈希/进程内哈希当跨端稳定指纹** → 不同进程/运行时哈希不同，内容/状态比对误判 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:731-734`（`string.GetHashCode()` 只适合同进程基线 `[报告]`） | FNV-1a/SHA-256/blake3 等稳定哈希 + 版本化协议字段；`content_hash` 用于握手与 Mod 严格模式 | T43/T48；D-04；§1.8 |
| M-05 | **同步随机种子当确定性帧同步** → 作者自己注释 “far from a guarantee”；全局 RNG 调用次数成脆弱契约，任一端多抽一次即分叉 | `12-mindustry` `NetClient.java:630-633` 作者注释 `[报告]`；`12` `Team.setSeed(8)+3 次 random` 补丁 `[报告]`；`34` 明确不是确定性帧同步 | 二选一：确定性锁步（固定步长 + 显式 RNG 流 + 命令日志 + 周期 StateHash）或服务端权威状态同步；不混用、不把“同步种子”当锁步 | D-02/D-04；T36/T37/T38；§1.6；专题 12/14 |
| M-06 | **快照切换无标记/乱序/重复应用** → 断线重连/中途加入时旧 epoch 包污染新世界；快照与命令缓冲错位 | `34-worldbox-multiplayer` `Packets.cs:267-279`（Epoch 不匹配丢弃、`_appliedEpoch=0` 不应用镜像 `[报告/术语表]`） | `SnapshotMark` + 缓冲重放 + Epoch 门控（独立 lane、48 KiB、50,000 缓冲、120 s、总大小上限）；切换期间双缓冲旧世界直到确认；权威镜像仅作观战备选 | D-04；T41/T51；专题 14 `research-multiplayer-mod-llm.md` |

### 4.6 LLM（LLM-01…LLM-07）

> 总原则（专题 17、C-04、T147）：LLM **只做可选叙事、外交表演与低频提案**；规则层独享写权；提案→规则裁决→事件日志；默认关闭、模板兜底、录制回放、预算熔断；永不当状态转移函数。

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| LLM-01 | **LLM 直接写状态/全量替换** → 键膨胀/失忆/漏写键消失、改键名即丢失；模型幻觉直接进世界 | `30-worldbox-llm` 以 LLM 输出为下一状态、`sanitizeState` 只遍历新键 `[报告]`；`29-phos` 部分状态由 LLM 裁定但双 clamp `[报告]` | LLM 只提案（从合法候选集选）+ 规则裁决 + 双层钳制 + 模板 fallback；叙事与事实分表；提案落档 | T147/T148/T156；C-04；专题 17；第 04 册 |
| LLM-02 | **无超时/无持久化/无鉴权/无 `max_tokens`** → 挂起请求锁死循环、刷新归零、`DEFAULT_API_KEY` 被任意调用者借用；公共部署成共享 Key 消耗器 | `30-worldbox-llm:server.js:288-295`（省略 `apiKey` 回退 `DEFAULT_API_KEY`、无鉴权）；`30` 无 `AbortController`/`max_tokens` `[报告]` | 统一 LLM 网关（任务分档/并发信号量/超时/重试/预算/审计/鉴权/测试模式 fallback/禁网）；世界状态持久化；API key 不落前端 | T152；专题 17；`28` `client.py:281-496` 正例 `[报告]` |
| LLM-03 | **提示词/引擎枚举与阈值各写一份** → 裁判输出 `trade/military/diplomatic` 而引擎按 `commercial/diplomatique/militaire` 发奖励 → 奖励永不触发；关系阈值前后端两套 | `29-phos:backend/app/services/ai_service.py:866-870`（裁判提示词枚举）；`29-phos` `game_engine.py:624-625` 引擎枚举 `[报告]` | 由代码常量/共享枚举生成 prompt；契约测试对比“提示词允许值 ⊆ 引擎枚举”；阈值单一来源 | T147/T148；C-06；§1.8 |
| LLM-04 | **双端 sanitize/逻辑漂移与死参数**：服务端与客户端规范化结果不一致；`fallbackKeys` 从未被传；模板路径在 import 时绑定 | `30-worldbox-llm` 服务端/客户端 `sanitizeState` 不一致 `[报告]`；`28-cultivation-world-sim` `RelationDeltaService.TEMPLATE_PATH` import 时绑定 `[报告]` | 单一规范化实现 + 双端契约测试；模板/资源路径运行时解析；死参数删除或接线 | T149；C-06；§1.5 契约 |
| LLM-05 | **忽略世界状态/无记忆/无回放**：事件生成忽略传入 `world_state`、裁定只看前 12 国；只存最后一条响应 → 叙事与事实脱节、不可复盘 | `29-phos` 月事件生成忽略 `world_state` `[报告]`；`30-worldbox-llm` 无历史仅最后一条响应 `[报告]`；正例 `29-phos` `PendingConsequence`/`future_events`（`game_engine.py:745-771` `[报告]`） | 记忆前缀（静态 brief + 动态摘要，随快照入档）；事实/叙事/提案三层分离；录制键（模型/种子/提示词/响应/裁决）可回放；延迟后果入时间轮 | T150/T154/T156；专题 17；第 04 册 |
| LLM-06 | **LLM 持世界锁/阻塞主循环/规模随人口线性** → 一次请求卡住整个模拟；成本随 NPC 数线性爆炸；多人下每用户调用无配额 | `28-cultivation-world-sim` 默认 9 NPC/3 宗门、规模上限由 LLM 预算决定 `[报告]`；`28` `DecisionBoundaryGateway` 三边界 `[报告]`；`33-zhulu-rebuild` AI 史官后台队列 `[摘要]` | 决策边界 `prepare（持锁）→ LLM（不持锁）→ commit（持锁）`；后台任务队列 + 超时/熔断（401/403 不重试）+ 模板兜底；仅对宏观领袖/外交/编年史调用，高频路人走模板/C SV；每用户配额 | T151/T153；专题 17；§1.3 `wb_narrative`（P3 可选） |
| LLM-07 | **把 LLM 叙事/小故事当事实或 Story Sifting** → 把概率触发的“小故事扩写”误称故事筛选；LLM 文本进入事实账本污染因果 | `28-cultivation-world-sim` `StoryEventService` 是概率触发扩写而非 sifting `[报告]`；`27-neighborly` 明确无 Story Sifting `[报告]`；`29-phos` `future_events` 是延迟后果不是 LifeEvent | 事实（`Fact`）与叙事（`Narrative`/`LLM`）分表；LLM 只写叙事层/提案；Story Sifting 自建模块（模式 DSL + 重要性评分 + 事件 ID 引用），不冒充已有实现 | T103/T156；专题 16/17；§6 Q-01 |

### 4.7 工程（ENG-01…ENG-09）

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| ENG-01 | **用意志力/文档约定代替机器门禁**：`check_serial.sh` 只比字段名集合、`testTimeQueue` 被整段注释、CI 跑 `cargo test` 但 0 测试 → 缺陷长期潜伏 | `07-keeperrl:check_serial.sh:1-20`；`07-keeperrl:test.cpp:59-82`；`02-gaia-maker:.github/workflows/ci.yml:20-28` | 真实契约/集成测试 + 数据 lint + 序列化往返 + 门禁二值化；`verify` 从干净 checkout；禁“Temporarily disabled” | `L-11`、`L-13`；E-3/E-4；专题 20 §G41；§1.8 |
| ENG-02 | **空 catch/静默失败吞异常**：一个子系统抛异常被吞后整系统悄悄停摆；日志无异常只是“没跑” | `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232`（`catch (Exception) { }`）；`33-zhulu` 约 570 处空 catch `[报告]`；`12-mindustry` `catch(Exception ignored)` `[报告]`；`24-alien` 未检查返回 `[报告]` | 禁止空 catch/`let _ =` 吞错误；命名+耗时 `try`；限频告警 + 计数器 + 关键路径守护（`ZhuluGuard`）；错误码/ID 可观测；Mod/脚本边界隔离限频 | `C7`；`L-13`；E-6；§1.9.3 |
| ENG-03 | **依赖升级/宿主 API 误用导致 DLL 不加载**：HarmonyX 传递依赖 `MonoMod.Backports` 与 Newtonsoft 重载冲突致 0.3.0–0.3.3 根本不加载，`LogOutput.log` 正常只在 `Player.log` 报错；`HttpListener` 在 Unity Mono 静默不绑定 | `32-worldbox-mcp:docs/game-api-notes.md:326-336`（依赖事故）；`32-worldbox-mcp` `MainThreadDispatcher`/HttpListener 笔记 `[报告]` | 钉死依赖版本 + lockfile；依赖升级单独 PR + 真实冒烟（`/capabilities` 式）；兼容矩阵显式标未验证版本；平台 API 真机验证 | `C12`；T133；§1.9.4 |
| ENG-04 | **无许可证/贡献流程/版本策略** → 别人不能合法复用/贡献；低质量 PR 淹没；依赖只有 UID 无版本约束；文档版本冲突发布时间表失真 | `36-df-structures`/`22-sands-of-rust`/`33-zhulu-rebuild`/`37-procgen-links` 仓库根无 LICENSE（本地核验）；`11-porcupine-fork` 文档写 Unity 5.6.2 而 README 要 2017.4.22 `[报告]`；`31-neomodloader:api/ModDeclare.cs:225-230`（`IncompatibleWith` 注释与实现矛盾） | LICENSE（代码/素材分开）+ CONTRIBUTING + PR 模板 + AI 分级政策 + SemVer/CHANGELOG + 兼容矩阵；依赖显式版本范围（`depends: [{id, range}]` 是自研新增设计）；CHANGELOG 分类 | `C12`；专题 20 冲突 7；§1.9.4 |
| ENG-05 | **单提交压缩快照/浅克隆/注释掉的测试/“Temporarily disabled”** → 无法评估演化与回归；被注释的测试等于删掉却没人知道；功能 API 仍暴露但内核体全注释 | `07-keeperrl:task.cpp:807`（`Temporarily disabled` `[报告]`）；`01/02/04/07/19/20/24/27` 等仅 1 条提交 `[报告]`；`24-alien` `applyCataclysm` 内核体全注释仍暴露 | 每阶段提交并记录基线（分支/commit/构建哈希）；功能要么接入要么删除；禁用代码写 issue/断言；提交说明含“改了什么契约/跑了什么门禁” | `L-16`、`K-12`/`K-13`；§1.9.1；§7 |
| ENG-06 | **测试数量繁荣但契约未覆盖** → 17/22 个测试文件仍有首键丢键、死分支、恒真守卫；测试只测纯函数/私有构造 | `10-project-porcupine` 17 个 NUnit 文件 + `Parameter.cs:242-255`；`11-porcupine-fork` 22 个单测文件 + `NeedState` 死分支；`22-sands-of-rust` 测试仅 `1+1=2` 占位 `[报告]`；`07` 注释测试 `07-keeperrl:test.cpp:59-82` | 契约清单→测试名映射（`docs/contracts.yaml`），CI 查缺测；新增 bug 必附“先失败后通过”测试；评审看“是否打到契约”不看文件数；不报通过率 | `L-11`；专题 20 冲突 6；§1.5.4 |
| ENG-07 | **测试绕过正式入口/阈值抄旧行为**：浏览器测试要求初始乡民 >5 万掩盖默认开局错误；用旧 Worker 验证新世界；测试经私有构造器跳过 `World::new` | 前作 `L-11`（`founders-release-checks` 笔记；`verification.md:51-55`）；`01-ashfolk` 旧版 Worker 浏览器测试 `[报告]` | 除最小夹具外测试经 `World::new`；静态扫描禁止私有构造器；阈值从 `01` 需求读取；同种子 `wb_headless` 与 `wb_app` 2000 tick 哈希一致；官方三剧本进 verify | `PL-18`、`K-15`；`L-11`；§1.5.4/§1.8.2 |
| ENG-08 | **文档/数字/旧构建漂移**：文档写 zlib 实际 Zstd；性能文档写 256 实际 16384；README 宣称雨影未实现；前作两套 bench 表互不一致、旧 V1 十年数字当基线 | `17-project-alice` `docs/save_file_formats.md` `[报告]`；`35-dfhack:library/LuaTools.cpp:506-512`；`26-worldengine:worldengine/simulations/precipitation.py:31-45`；`research-prior-lessons.md` §4（两套 bench 表、EV-01…EV-30） | `evidence-ledger.md` 唯一数字来源 + 六档状态戳 + `check-digit-stamps`；`check-anchors`；文档头 `last_verified_commit`；`gen-docs --check`；引用前回代码 | `DR-02/DR-04`、`L-12`；E-7；§1.9.2 |
| ENG-09 | **把“能编译/冒烟通过/路线图勾选”当完成**：`LogOutput.log` 正常但 DLL 从未加载；`index.html` 引用不存在的模块仍发布；六步退出条件只勾 1 步 | 前作 `L-13`（`00-architecture.md:21`、`strata-roadmap.md:24-29`）；`32-worldbox-mcp` 0.3.0–0.3.3 `docs/game-api-notes.md:326-336`；`01-ashfolk` `docs/plan.md` 自述 `[报告]` | `verify` 从干净 checkout；demo 通过 ↔ 里程碑状态绑定；M6 复跑当前 build；离线成品/真机冒烟（`/capabilities`、`--screenshot-script`）；冒烟只证明“能启动”不证明“已迁移” | `L-13`、`K-16`、`PL-11`；E-3；§7 |

### 4.8 美术/表现（ART-01…ART-06）

| # | 坑 → 后果 | 证据锚点 | 规避做法 | 对应裁决/章节 |
|---|---|---|---|---|
| ART-01 | **呈现“看起来像”而非“就是”**：比例 <2 用 4×4 密度图不画人；队伍 1 个精灵代表 `headcount`；两帧动画相位 = 时间×6 + 槽位奇偶；静止者仍在走 | 前作 `L-17`（`audit-life-behavior.md:14-15,298-327`；`开发文档详细版.md:113` P07）；`27-neighborly` 死者只 `deactivate` `[报告]` | 近景 1:1；远景 LOD 必须可展开为成员 ID；HUD 显示“具名/抽象”两个数并标明；动画相位来自语义动作/累计距离；`display_count_equals_roster`/`lod_expands_to_ids`/`dead_person_observable` 进测试 | `L-17`、`PL-20`；`PL-08`；§7 M3/M5；本册 ART-06 |
| ART-02 | **实例强引用可热替换原型/静态原型被原地改写** → 热重载后既有实例仍指旧原型；多局并存污染 | `w06-modloader-wiki` `AssetLibrary<T>::Add` 覆写不更新既有引用 `[报告]`；`28-cultivation-world-sim` `world_lore_rewrite/apply.py` 原地改全局表 `[报告]` | 句柄/稳定 ID 间接引用；原型只读；热重载后重建引用；`wb_render` 只读 `FrameDelta`，不持有可写原型引用 | T127；专题 13；§1.8 |
| ART-03 | **图标/素材清单手写与资产许可不清**：71 支画笔只有 55 种像素结果；清单漏项但检查全绿；音频不随 MIT；仓库无 LICENSE | 前作 `L-11`（`tool-icons.md:7,28`）；`01-ashfolk` README 称音频不随 MIT `[报告]`；`36-df-structures` 无 LICENSE（本地核验） | 图标/资产清单由注册表生成（`icon_count_equals_registry`）；RGBA/轮廓/24 px 三哈希唯一（`icons_distinct_at_24px`）；素材来源与许可逐项登记；工具栏由注册表生成 | `PL-19`/`PL-20`；`L-11`；§1.9.4；`DEMO_VALIDATION_PLAN.md` §2.6 |
| ART-04 | **调色板/图集/像素规格漂移**：调色板去重后 63 色却宣称 64；描边/透明边距不统一；图集重叠/锚点越界；UI 样式与游戏素材混用调色板 | 草案 10 §7.4（`#318a99` 重复，C-21）；`art-baseline-research.md` §6；`02-gaia-maker:src/overlay.rs:38-106`（64 级叠加层思路） | 单一调色板文件 + `palette_lint`（世界/UI 两作用域）；`pack_atlas --report`（无重叠、gutter≥2、anchor∈rect、帧名唯一）；72 张截图矩阵 + 提交级 6 张；`screenshot_matrix` 进 CI | `DEMO_VALIDATION_PLAN.md` §2.6/§1.3；§7 M5；`art-baseline-research.md` |
| ART-05 | **模拟内嵌渲染调用/无法无头**：模拟代码里直接调 GL/上传纹理；后台线程建网格靠互斥锁“看起来安全” → 无法无头测试、真机偶发崩溃 | `05-stella-dei:src/simulation/planet.zig:466-472`（并发上传/写被注释合理化）；`08-dwarfcorp:DwarfCorp/World/Voxels/ChunkManager.cs:178`（后台线程建 GPU 资源 `[报告]`） | 模拟-表现分离：`wb_sim` 零引擎；渲染是已提交快照的纯函数；工作线程只产 CPU 顶点/索引；GPU 上传主线程；`wb_headless` 与 `wb_app` 同源 | `D-03`、T135/T145；§1.3；第 05 册 |
| ART-06 | **动画相位随机/步态与位移脱节/高帧率掩盖倍率**：相位由槽位奇偶决定；龙走过自身画宽约 21.4 秒；FPS 198 但倍率不达标仍宣称“性能好” | 前作 `L-17`（`motion-and-light.md:3`、`creature-interaction-audit.md:29`）；前作 `L-10`（`docs/bench.md:42`、`committed-speed` 笔记） | 步态相位 = `floor(dist/stride×6)`；静止者 100 tick 不变；速度与体长匹配（`dragon_cross_own_width_under_2s`）；四口径分开报告（步耗时/帧率/实测倍率/吞吐）；`speed_achieved` 如实显示 | `L-10`/`L-17`、`PL-20`；T137；§1.7；§7 M5 |

### 4.9 前作根因 L-xx → 红宝书条目 → 门禁

> 本表与 `DEMO_VALIDATION_PLAN.md` §7.1 对齐，补充本册红宝书编号；每条根因至少映射 1 条规则红宝书与 1 个门禁（`PL-01` 验收）。

| 根因 | 前作表现（30 字） | 本册红宝书条目 | 门禁/用例 | 对应门 |
|---|---|---|---|---|
| `L-01` 双真源/注册未接线 | 规则/数据/界面三套账；加地形改 6 处 | C-02、D-06、D-01、A-05、ENG-06 | `validate-content --strict`、死配置双向核对、图标/工具注册表生成测试 | M0/M2/M5 |
| `L-02` 模拟—视图边界/多内核镜像 | 世界被复制成多份可写；帧字段三处同步 | A-02、A-04、P-05、ENG-07 | `cargo tree -p wb_sim`；headless/app 同哈希；帧契约单一来源 | M0/M3 |
| `L-03` 身份模型/两套人口账 | 人=槽位/数字/代表；`town.pop` 直接写 | D-03、A-09、ART-01、C-07 | 幽灵人口守卫；`identity_survives_regroup`；`display_count_equals_roster` | M4 |
| `L-04` 规则双轨/幽灵人口 | V1/V2 同构建、旧写入者制造幽灵人口 | A-06、D-08、C-09 | `world.rules` 单一语义；FT-16；DA-09；迁移器 | M2/M4 |
| `L-05` 时序/截止点/批次可观察性 | 第 40 步先吃粮还是先到货 | C-10、P-08、C-01 | 阶段表+读写集；`FirstDivergence`；阶段 checksum；DA-02；T-PF-03 | M1/M3 |
| `L-06` 存档/数据契约 | 白名单、硬上限、多版本并存 | D-04、D-08、D-07、C-05 | 样例档迁移；8 种损坏变体；`replay --verify`；`migrate()` 显式补默认 | M1/M4 |
| `L-07` 广度先于深度 | 核心“查一个人一生”未先做垂直切片 | ART-01、ENG-07 | V4/M3 垂直切片门先于内容量产；OE-01…03；V3 只到 C0 | M3 |
| `L-08` 研究原型与产品实现脱节 | 实验证明的东西没变成代码约束 | ENG-06、ENG-08、D-05 | DR-06 原型迁移门：fixture+test+差异说明或 `[原型未迁移]` | M0 |
| `L-09` 写死上限/规模天花板 | 为跑通写的常量变成架构 | P-07、P-01、P-10 | 四档预算表；压力档；容量边界测试；`bench --content` | M4 |
| `L-10` 性能口径混淆/测量缺口 | FPS 高不代表倍率达标；旧成绩不是当前结果 | P-09、ENG-08、ART-06、P-06 | 四口径分开；`speed_achieved`；T9 报告字段；P95 退化 >10% 阻断 | M4/M5/M6 |
| `L-11` 测试数量 ≠ 行为正确 | 497 项测试全绿仍分不清画笔 | ENG-06、ENG-07、C-08、ART-03 | 契约→测试映射；注册表生成测试；FT-01…16 必须被不变量捕获 | 全部 |
| `L-12` 数字/文档/结论漂移 | 旧构建/旧规则/旧口径继续引用；两套 bench | ENG-08、D-05、D-07 | `evidence-ledger` 唯一来源；六档戳；数字戳检查；DR-02/DR-04 | M6 |
| `L-13` 验证/发布/交接链断裂 | 能打开/冒烟通过/路线图勾选=完成 | ENG-09、ENG-01、ENG-05 | `verify` 干净 checkout；demo↔里程碑；M6 复跑；DoD 六条 | M6 |
| `L-14` 多入口手工同步 | 加模块改四处、加字段改六处 | A-05、A-02、D-03 | 注册表派生测试/图标/工具栏；`SystemId`/字段注册表唯一来源 | M2/M5 |
| `L-15` 规则散落硬编码 | 扩展成本随内容线性上升 | D-01、D-02、A-05、C-02 | 数据 DSL + 内容卡片 + 三组测试骨架；新增物种 0 行 Rust | M2 |
| `L-16` 多智能体并行协作/文档过载 | 写作用域、提交基线、“读不完的字” | ENG-05、ENG-08 | 一页 demo 卡 + 机器可读 JSON；目录约定；单点融合 | — |
| `L-17` 呈现“看起来像”优先于“就是” | 密度图、乘数、槽位相位、看不见的龙 | ART-01、ART-06、ART-02 | AR-11…16；演出诚实性测试；`first_accident_perception_matrix`；截图矩阵 | M3/M5 |
| `L-18` 反馈回路滞后/验收标准未校订 | 做完很多之后才第一次当裁判 | ENG-07、ENG-09、ART-01 | 每门 demo 剧本 + 验收五问 + 三剧本进 verify；连续两门不过先缩范围（PL-14） | 全部 |

### 4.10 前作有效做法 K-01…K-16 的继承方式

> 保留的是机制与纪律，不是前作实现细节（字节数/硬上限/周期已过时，DR-05）。

| K | 做法 | 在《新世界盒》的落地 | 对应章节/门禁 |
|---|---|---|---|
| `K-01` | 派生随机键：随机由 `(seed, purpose/subject, tick)` 纯函数决定，只有模拟消耗随机 | `stream(seed, sys, entity, tick, salt)` + 入档子流；镜头/渲染/UI 不得消耗；新增随机用途登记 `purpose` | §1.6；T1 属性测试；DA-01；M0 |
| `K-02` | 成对因果实验与正对照：同一存档分叉、只改一个条件、记录“第一处分歧” | 三组因果（触发/阻止/迟到失败）+ `FirstDivergence` 五项；记录反事实限制；禁止单种子/期末存量当因果证据 | T4；`DEMO_VALIDATION_PLAN.md` §3；M3 |
| `K-03` | 长跑对账与守恒恒等式：每 400 步核对名册/政权/物种/工单/四账 | 四本账（人口/物料/物种/营养）+ 每 400 tick + `audit_violations=0`；工单龄 >800 tick = 0；死亡原因分布 | T5；§5.4；M4 |
| `K-04` | 中途存读/重启逐字段比较 | 中点 `--save mid --load mid` 续跑逐字段一致；覆盖死亡/换槽/交付/撤港/政变时刻；失败输出第一处不同字段/偏移 | T4/DA-06；H-12；M0/M4 |
| `K-05` | 固定种子/命令序列复跑脚本 | `wb_headless scenario/longrun/bench` + `seeds.ron`（135/136/3271/1024² 仅复现命名，不作验收阈值）；长跑与基准分开 | §1.7/§1.8；DA-03；M0 |
| `K-06` | 分块/活跃集/LRU/RLE 的工程手法（与身份解耦后保留） | 活跃块/脏块跳过（EV-P03/04）；分频相位分组（EV-P15）；RLE 只用于派生/地形层；名册/事实不可压缩丢字段；空间索引增量维护 | §1.7；DA-11；H-11；M0/M4 |
| `K-07` | 多源整数桶 Dijkstra 疆域 + 局部重算 + version | 08/09 章既有骨架 + 整数距离场疆域；局部重算带 version；与 `rehydro` 溢出升级一致 | 第 04 册；H-36；M4 |
| `K-08` | 分层寻路：短途 A* + 32×32 分区走廊 + 共享路径缓存 + 编辑失效 | 8×8 空间桶；同模拟线程跨 tick 分帧 A*（384/2048，单片 64 扩展）；流场共享目标；未知 ≠ 不可达（09 章 `Reach` 口径）；断桥/修桥/改岸重验 | D-06；§1.6/§1.7；EV-P10…12；M3/M4 |
| `K-09` | 观察者“原因可查”：动作、理由、候选、被拒、所知、家庭、一生 | 个人史 `Event` 带 `cause_ids`；观察器两栏“所知 vs 世界事实”；候选/被拒/失败理由为强制事实；死者可查；可解释 UI | 第 04 册；V4/OE-01…03；AR-13；M3 |
| `K-10` | V2 统一循环与关系表：事实→线索→观察→判断→意图→可行性→裁决→提交→事实 | 8 阶段管线 + 关系表 `when`（冷却/互斥/候选索引）；感知/决策/裁决/提交固定顺序；三组测试 | §1.3；H-03/05；M2/M3 |
| `K-11` | 实物保管事务与工单状态机：唯一写入者、Receipt、Claim/Phase、地面货堆 | 07 章 `transfer` 七步事务 + `Receipt{accepted,blocked,wake}` + 工单 10 阶段；`Location::Ground` 有取回工单；取消/拆毁落残料 | 第 04 册；H-14…H-24；M3/M4 |
| `K-12` | 冻结基线与可复现实验：SHA-256 输入清单、`--check` 深相等、旧基线原样保留 | `gen_golden.json`、`evidence-ledger`、`EV-P` fixture+test；实验复制到新目录另立输入清单；旧基线只加不改 | §1.7/§1.8；M0/M6 |
| `K-13` | 决策笔记制度：proposed→implemented、Alternatives、Consequences、机械校验 | `verify-agent-note-*` 进 `verify`；每个非平凡决定一篇；每条 `L-xx` 有映射；被推翻新开篇并互链 | §1.9.2；E-7；M0 |
| `K-14` | 独立审查报告 +“逐条裁决”：以代码锚点和实证回应批评 | R2 交叉审校 + R3 技术验证 + R4 一致性检查；审查固定 commit、留“未核实项”；每条结论带行号 | §5/§6；`00-baseline-review.md` §6.3 |
| `K-15` | “验收五问”与叙事化验收：第一分钟/第一场意外/第一年到数代之后 | 每门手工走查表 + 三剧本 + V5 S0–S4 叙事；评审引用“五问第几条”打回 | §7；PL-12/PL-18；M3/M4 |
| `K-16` | 离线可复现交付与浏览器/真机回归：单文件、哈希、无网打开、真实 Worker | `cargo build --release` + 单二进制/资源内嵌 + 无网/干净环境启动 + 版本/哈希写报告；渲染器与软件渲染分开报；CI 无头 + 至少一个真实 GPU 冒烟 | §1.8；M6；`/capabilities` 式冒烟 |

---

## 5. 失败/停滞项目复盘

> 复盘的目的不是嘲笑项目，而是回答“同样的死因在《新世界盒》会在哪一步重演、门禁能否挡住”。每条给：**事实—做对了什么—死因/停滞原因—如果重来/对自研的禁令—对应根因与红宝书**。

### 5.1 Citybound（`19-citybound`）：宏大架构 + 空壳决策链

- **事实**：Rust 单线程纯 Actor 事件驱动 + 声明式规划差分 + 浏览器 WASM UI；最后提交 2020-11；CONTRIBUTING 自述 master 可能坏；多处 `unreachable!()`/空实现/被注释模块；无测试；作者自承忽视技术债（`[报告]`）。外部 `kay`/`compact`/`descartes` 源码不在仓库。
- **做对了什么**：`Gesture→Plan→PlanHistory→Project` 的纯函数规划推导与内容哈希（`cb_planning/src/lib.rs:489-568,632-643`）；`KnownState` 增量同步 + 服务端/浏览器同构 WASM UI Actor；`Lane.microtraffic.cars` 值数组聚合车辆 + IDM 跟驰。这些是 `T32` 编辑计划与 `T142` 语义下行/本地生成的早期原型。
- **死因**：① **广度先于深度**：道路/分区/建筑/家庭/出行/市场都在，但 `Bakery/CowFarm/GrainFarm/Mill/VegetableFarm` 的 `EvaluationRequester` 全为空函数，生产决策链发起市场搜索后停在 `Choosing`（`mill/mod.rs:139-142` 等 `[报告]`）；② **确定性与性能后置**：`cb_server/main.rs:36-50` 全模拟在单回调、`static mut`、`uuid()`/`TripCreator` 用 `thread_rng` 破坏跨会话内容 ID（`cb_util/src/random.rs:42-44`）、`SwitchLane` O(n²)、`add_car` 线性插入；③ **无测试**：没有机制能阻止“空壳函数/半成品系统”进入主干；④ **“每实体一个 Actor”没有规模证明**（被否方案 `per-lane-thread-sharding` 也说明作者在并发模型上摇摆）。
- **如果重来/对自研的禁令**：不要把 Actor 模型当默认（`T24`；D-03 内核用显式 SoA + 固定阶段，Actor 只作未来外围服务）；不允许“空函数占位”进入里程碑（L-07；§4 C-02）；规划差分可以抄，但必须是纯函数 + 内容哈希 + 可测试的 diff 动作（`T32`）；确定性随机从第一天入档（K-01、C-09）。
- **对应**：`L-07`、`L-02`、`L-09`；红宝书 C-02、C-09、A-04、ENG-06、ENG-09；§7 M3 垂直切片门。

### 5.2 Project Porcupine 原版（`10`）与分叉（`11`）：教学骨架没有清债

- **事实**：quill18 发起的教学型“太空基地/Dwarf Fortress-RimWorld 风”骨架；Unity 5.4.2 + MoonSharp Lua + Mono.CSharp 运行时编译；README 声明迁往 `OrderOfThePorcupine`；原版 17 个 NUnit 文件、分叉 22 个单测文件；分叉 67 TODO / 22 FIXME / 3 HACK（仅 `Assets/Scripts`），`GameVersion` 占位，git 压缩为单提交，无法区分“分叉新增 vs 原版已有”。
- **做对了什么**：房间级环境模型（BFS 围合识别 + 房间对稀疏矩阵的温度扩散）；“XML 原型 + 字符串参数树 + 可组合组件 + Lua 事件钩子”四件套，家具无需专属 C# 类；统一 `Job/OrderAction` 体系与链式 State；对教学读者非常友好。
- **死因**：① **序列化/参数树实锤缺陷未清**：`Parameter.ToJson` 首键即返回（`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`；`11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208`）；`Character.ToJSon` 把 stats 写进 needs 且读档不恢复属性/需求（`[报告]`）；② **队列与状态机缺陷**：`JobQueue.GetJob` 先 `RemoveAt(i)` 再判断（`10` `JobQueue.cs:114-153` `[报告]`）；分叉 `TemperatureDiffusion` 重建条件 `Count != diffusion.Length` 恒真（`11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160`）；`PrototypeManager.Initialize` 的 `isInitialized` 守卫阻止重进世界刷新（`11-porcupine-fork:Assets/Scripts/Models/Prototypes/PrototypeManager.cs:135-143`）；③ **数据驱动缺校验**：原型失败仍注册、字符串函数名无加载期校验、`ModsManager` 文件名拼写错（`[报告]`）；④ **半成品/死代码长期滞留**：`NeedState` 的 `needPercent` 从不赋值（`10` `NeedState.cs:19-35`）、`RoomBehavior.Update`/`QuestController.Update` 无人调用（`[报告]`）；⑤ **运行时 C# 编译 + 事件首参类型路由**（`11` `CSharpFunctions.cs:72-126`、`EventActions.Trigger` `[报告]`）：安全/兼容/性能风险；⑥ **测试打了纯函数，没打契约**：17/22 个测试文件仍掩盖上述缺陷。
- **如果重来/对自研的禁令**：分叉不等于清债——继承前先做“缺陷清单 + 回归测试”，否则旧债+新债叠加（`11` 的温度扩散恒真与原型守卫）；序列化只留一条通道，拒绝“为文件另写 `ToJson`”；数据加载严格失败；每个“声明字段/行为”必须有接线测试；Mod 脚本只学 `31` 的事务启用/登记/资源覆盖，**不学**运行时 C# 编译与私有成员补丁（A-07、D-01、D-02、C-05、ENG-06）。
- **对应**：`L-01`、`L-11`、`L-06`、`L-15`；红宝书 D-01/D-02/C-05/C-02/ENG-06/A-07；§1.8 内容门。

### 5.3 Worlds（`03-worlds`）：事件驱动与聚合代理的半成品

- **事实**：C# + Unity 6000.2.7f2；400×200 球面经纬格；事件驱动离散时间 + 格级聚合（`CellGroup`）+ `PolityProminence` 向量 + 表达式 DSL Mod；changelog 到 0.3.4 alpha 2，readme 仍写 0.3.2.2；仓库残留 `mono_crash*.json`、`Logs/`、备份 JSON、`Mods/Base_033` 旧栈；事件消息 10 秒淡出且不入档。
- **做对了什么**：无事件跳日期 + 局部确定性 RNG（`hash(Seed, cell, date, RngOffsets)`）；`PolityProminence` 用单一 `Value∈[0,1]`（Σ≤1，余量为未组织人群）统一人口份额/政体影响/领土/语言；`CellGroup.ExactPopulation` 闭式增长/衰减 + 自适应更新周期（`TerrainCell.cs:390-451`）；程序化语言命名与区域约束短语模板（`Language.cs:265-340`）。
- **死因/停滞原因**：① **守恒与正确性缺陷**：`PolityProminenceCluster.RunCensus` 行政成本写成赋值而非累加（`PolityProminenceCluster.cs:78-88` `[报告]`）；文化 `Merge/Unmerge` 直接改 `_newValue` 不守恒（`CellCulturalPreference.cs:50-52` 等多文件 TODO `[报告]`）；② **没有持久历史**：只有 10 秒 toast，无编年史 → “世界史模拟器”的核心承诺落空（`03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2280`）；③ **没有真正语言演化**：语言只在 `PolityCulture.GenerateNewLanguage` 生成一次并整格传播；④ **双栈 Mod 债务**：`Mods/Base_033` 旧栈与新版并存；⑤ **工程面**：大量硬编码、单提交无法评估演化、未运行 Unity；“1000 年/秒”未实测；⑥ **范围 vs 深度**：世界史宏大但个体/事件不可点开追溯，属于“宽度大于可验收体验”。
- **如果重来/对自研的禁令**：事件驱动/跳日期只可用于宏观层与离线，**在场微观层不得跳**（`T14`）；历史事实必须只追加持久化（`T102`），toast 不是历史；任何 Merge/Unmerge/行政成本必须有守恒账本与单测；宏观层按 D-05/D-07 用 40/120/400 tick 周期 + 事件账本，不建 `CellGroup` 默认模型（INBOX theme-08 裁决）。
- **对应**：`L-05`、`L-01`、`L-03`、`L-09`；红宝书 C-10、C-02、D-07、C-07；§4.9；`K-03`。

### 5.4 LLM 原型群（`30`、`29`、`28`、`27`）：从“纯 LLM 写状态”到“提案—裁决—叙事”

- **`30-worldbox-llm`（教学反面）**：LLM 直接输出下一状态，`sanitizeState` 只遍历新键 → 漏写/改键即消失；刷新归零；运行日志只存最后一条响应；无 `max_tokens`/`AbortController`；`cors()` 全开、`/evolve` 无鉴权限流、`DEFAULT_API_KEY` 可被任意调用者借用（`30-worldbox-llm:server.js:288-295`）；双端 sanitize 不一致、`fallbackKeys` 从未被传；52 个后端单测没有双端一致性。**唯一正面**：内容/格式双 System 消息隔离（`server.js:333-344`）。**教训**：LLM 不能当状态转移函数；公共部署必须有鉴权/限流/超时；规范化只留一份。
- **`29-phos`（规则+LLM 的半成品）**：LLM 出结构化增量 + 解析层/引擎层双重钳制；`PendingConsequence`/`future_events`（1–4 月后）与两级记忆前缀；外交“表演/裁判”双调用是正面想法。但无测试无 CI；旧 `/action` 把 dict 传 `consequences: str`；裁判枚举与引擎枚举漂移（`29-phos:backend/app/services/ai_service.py:866-870`）；战争/制裁/事件/装备/通胀/失业/债务大量“只展示、不生效”；`at_war_with` 无写入入口（`game_engine.py:852-856`）；数据质量差：1544 条关系 714 不对称、38 悬空、13 国缺 brief（`[报告]`）。**教训**：数据 lint 必须进门禁；每个展示字段必须可写、可结算、有测试；“双钳制”要配告警可观测。
- **`28-cultivation-world-sim`（较成熟的 LLM 边界参考）**：LLM 只提案、规则裁决；29 相位月度管线 + 单步快照可中断；事实/小故事双层记忆；LLM 网关（任务分档、并发信号量、json5 重试、`test_mode` 确定性 fallback、未知任务失败封闭、绝不触网）。但：空壳相位占位（`phases/social.py:7-14`）；`RelationResolver` 零调用仍被测试 mock、`history_influence` 死配置；`MutualAction.step()` 用 `create_task` 跨月轮询，抢占/死亡/读档不取消；`world_lore_rewrite/apply.py` 原地改全局原型表；规模上限由 LLM 预算决定（默认 9 NPC/3 宗门/84×60 网格）。**教训**：LLM 网关/测试模式值得抄；相位不能空壳；任务取消/幂等必须进设计；成本按人口线性增长 → 只给宏观/低频角色。
- **`27-neighborly`（已归档的社会模拟）**：概率考虑式 `LifeEvent`、有向关系图、可逆特质/社会规则、历史优先事件流、Pydantic 定义编译器与 `to_json`/SQLite 导出是正面蓝本；但 2026-04-07 起不再维护，`requirements=[]` 硬编码使技能门槛失效（`src/neighborly/defs/defaults.py:758-762`）、`remove_social_rule` 误调 `add_rule`（`src/neighborly/helpers/relationship.py:204-208`）、`GetDivorced`/`BreakUp` 恒 ≥0.5 且无冷却/互斥（`[报告]`）、业主死亡不触发 `BusinessClosedEvent`、死者不销毁导致关系图/内存增长。**教训**：纯概率必须补冷却/互斥/候选索引/`parent_event_id`（C-01）；可逆按 `source` 撤销并测试；归档项目的“设计”比“代码”更可复用。
- **对应**：专题 17、C-01/C-04；红宝书 LLM-01…LLM-07、C-07、D-06、C-02；§1.3 `wb_narrative`（P3 可选）。

### 5.5 前作《万象群岛》（V1 JS + `strata` Go）与 18 条根因

- **事实**（`research-prior-lessons.md` §1）：第一轮 JS 2026-12-14 03:07—12-15 14:34：V1 面积配额 50k–200k 抽象乡民 → V2 火种名册；600 项 Node 测试 + 36 故事；20,000 步三图期末 224/146/174 人；第二轮 `strata` 12-15 17:32—21:13：Go 单权威世界 + Three.js；6 步退出条件仅勾 1 步，停在切片；12-17 提出 Rust 2D 蓝图。审查结论：“美术与交互完成度明显高于模拟深度”“模拟层停留在 48 个聚落的数字对撞”；玩家反馈“和过家家一样”。
- **做对了什么（K-01…K-16）**：派生随机键、成对因果实验与正对照、每 400 步长跑对账/守恒恒等式、中途存读逐字段比较、固定种子复跑、分块/活跃集/LRU/RLE、多源整数桶 Dijkstra 疆域、分层寻路、观察者“原因可查”、V2 统一循环与关系表、实物保管事务与工单状态机、冻结基线与可复现实验、决策笔记制度、独立审查与逐条裁决、验收五问、离线可复现交付。已全部映射到 §4.10 与 `DEMO_VALIDATION_PLAN.md` §7.2。
- **18 条根因速查**（证据与前作锚点见 `research-prior-lessons.md` §2）：

| 维度 | 根因 | 一句话死法 | 本册红宝书/门禁 |
|---|---|---|---|
| 架构 | `L-01` 双真源/注册未接线 | 规则/数据/界面三套账，加地形改 6 处 | C-02、D-06、D-01；M2/M5 |
| 架构 | `L-02` 模拟—视图边界/多内核镜像 | 一份世界被复制多份可写；帧字段三处同步 | A-02、A-04、ENG-07；M0/M3 |
| 架构 | `L-03` 身份与两套人口账 | 人=槽位/数字/代表；`town.pop` 直接写 | D-03、ART-01；幽灵人口守卫；M4 |
| 架构 | `L-04` 规则双轨 | V1/V2 同构建，旧写入者制造幽灵人口 | A-06、D-08、C-09；M2/M4 |
| 架构 | `L-05` 时序/截止点/批内可观察 | 第 40 步先吃粮还是先到货；批内短动作丢失 | C-10、P-08；M1/M3 |
| 架构 | `L-06` 存档/数据契约 | 白名单、硬上限、多版本并存 | D-04/D-08/D-07；M1/M4 |
| 范围 | `L-07` 广度先于深度 | 核心“查一生”未先做成垂直切片 | V4/M3；ART-01；M3 |
| 规划 | `L-08` 研究原型与产品脱节 | 实验证明的东西没变成代码约束 | DR-06 迁移门；ENG-06/ENG-08；M0 |
| 性能 | `L-09` 写死上限/规模天花板 | 为跑通写的常量变成架构 | P-07、P-01；M4 |
| 性能 | `L-10` 性能口径混淆 | FPS 高不代表倍率达标；旧成绩不是当前结果 | P-09、ENG-08、ART-06；M4/M5/M6 |
| 验证 | `L-11` 测试数量≠行为正确 | 497 项测试全绿仍分不清画笔 | ENG-06/ENG-07；§1.5.4；全部 |
| 验证 | `L-12` 数字/文档/结论漂移 | 旧构建/旧规则/旧口径继续引用；两套 bench | ENG-08、D-05；DR-02/DR-04；M6 |
| 验证 | `L-13` 验证/发布/交接链断裂 | 能打开/冒烟通过/勾选=完成 | ENG-09；M6 |
| 工程 | `L-14` 多入口手工同步 | 加模块改四处、加字段改六处 | A-05、A-02；E-1；M2/M5 |
| 工程 | `L-15` 规则散落硬编码 | 扩展成本随内容线性上升 | D-01/D-02/C-02；M2 |
| 工程 | `L-16` 多智能体并行/文档过载 | 写作用域、提交基线、读不完的字 | ENG-05/ENG-08；§1.9.1 |
| 美术 | `L-17` 看到的不等于实际 | 密度图、乘数、槽位相位、看不见的龙 | ART-01、ART-06；M3/M5 |
| 规划 | `L-18` 反馈滞后/验收未校订 | 做完很多才第一次当裁判 | ENG-07/ENG-09；每门 demo + 停止规则 |

- **如果重来/对自研的禁令**：① 垂直切片先于广度：M0–M5（骨架→一个人→一条关系→一家人→一条劳动链）未过 V0 前禁止多地图/多篇章/大批神力；② 一个构建一套规则语义；③ 显示诚实性（近景 1:1、LOD 可展开 ID、相位来自语义/距离、死者可查）；④ 玩家反馈必须变成场景库与回归测试；⑤ 停止规则：连续两个里程碑未过 V0 或规模基线，先缩范围/砍内容，不换技术栈；换栈必须提交证据笔记（性能/美术成本/迁移代价对比，如 `blueprint-2d-rust.md` 的写法）。（`L-37…L-40` 的规则层对应；`PL-04`/`PL-12`/`PL-14`。）

### 5.6 其他停滞/半成品速览

| 项目 | 停滞/未完成证据 | 可迁移教训 | 红宝书/根因 |
|---|---|---|---|
| `05-stella-dei` | “highly experimental prototype”；最后推送 2024-11；107 处 TODO；地质/陨石/OpenCL 死代码；存档硬编码 `saves/abc`、无读档；Load/Settings 空壳；商店页写“civilizations”源码零实现 | 生态/气候公式可借，但“模拟嵌 GL + 并行竞争 + 半死路径”是阻断级问题；商店页≠实现 | ART-05、C-09、A-02；`L-07` |
| `22-sands-of-rust` | 唯一提交 2022-04；依赖未发布 crate 无法独立构建；无 readback/存档/实体耦合；CPU 参考与 GPU 实现已漂移；测试占位 | GPU CA 的思想密度高，但“无参考对拍/无存档/无回读” = 演示品；若做 GPU，必须 CPU 参考 + 共享规则定义 | `T84`、ART-05；§6 Q-05 |
| `04-songs-of-foss` | 实验性半成品；README 放弃多人/Wiki/动物 POP/地图编辑器/Mac；无 CI；运行期未种子化随机；存档无 RNG/版本 | 世界生成/气候/水文可精读；工程与确定性不可抄 | C-09、D-08、ENG-01；`L-04` |
| `16-veloren` | `rtsim` 版本不符直接清空全部 NPC/关系/资源丰度；在线价格/人口不随玩家交易变化（生成期冻结） | 离屏表/双模式/错峰极好；但存档升级不能“硬清空”；经济必须 tick（D-05） | D-08、D-04；`L-06` |
| `26-worldengine` | README 宣称雨影未实现；8 个 `is_applicable()` 未调用；参数不持久化；全局 RNG；PyPlatec 跨平台不一致 | 生成管线/子种子/分位阈值可借；“文档先行”风险 | D-05、ENG-08；`L-12` |
| `31-neomodloader` | 不能卸载；依赖只有 UID 无版本约束；publicized 无 ABI；遗留注释与实现矛盾；无独立测试工程 | 事务启用/特征 DAG/资源覆盖/新下载默认禁用可抄；反射/私有成员不可当长期契约 | A-07、ENG-04；`G09` |
| `34-worldbox-multiplayer` | 世界不持久化、房间空即删、服务端不校验、无登录限流、无自动化测试；文档写 net8/Mongo 实际 net10/SQLite、端口不一致 | 权威主机镜像/三层同步/逐写入口拦截的工程教训是真；不能当“锁步”样板 | M-01…M-06、ENG-08；`D-04` |
| `06-rim-rs` | “experimental and incomplete”：无 storyteller/袭击/世界地图/派系/贸易/DLC/Mod；308 处 `COMPATIBILITY TODO`；无基准数据；`DefId` 下标 | 依赖方向/Def/哈希错峰/无头是正面样板；但“不完整的第二实现”证明不要另起内核（`L-08`） | A-02、D-03；`L-08` |
| `27-neighborly` | 2026-04-07 归档；推倒重写移除 Goal/网格/服务器；多处字段不接线/文档漂移；无回归测试 | 事件史/关系/可逆蓝本；归档后只借设计不借代码 | C-02/C-07、LLM-07 |
| `23-thrive` | 宏观/文明阶段多为原型（`DummyWorldSimulation`）；Auto-Evo 非确定；JSON 注册表强但压力表硬编码 | 模拟/表现分离与系统时间表可抄；Auto-Evo 若进 P2 必须先修确定性 | `T82`、C-09；§6 Q-04 |
| `03-worlds` / `10`/`11` / `19` / `28`/`29`/`30` | 见 §5.1–§5.4 | 见上 | 见上 |

### 5.7 五个共性死因与《新世界盒》的“反死法”

| 共性死因 | 典型项目 | 在新世界盒的“反死法” | 由哪个门禁保证 |
|---|---|---|---|
| **骨架没有接线**：接口/空函数/数据表都在，行为链断掉 | Citybound 空 `EvaluationRequester`；Porcupine `NeedState`/`RoomBehavior`；Cultivation 空相位；Gaia 空瘟疫；Goblin `Camp::UpdateTier` | 每个里程碑只交付“可观察闭环”；空函数/未接线字段进 lint；内容卡片 + 三组测试 | V0/M3 垂直切片门；`validate-content`；§4 C-02/ENG-06 |
| **测试打了数量没打契约** | Porcupine 17/22 测试；sands-of-rust `1+1=2`；LLM 原型 52 单测无双端一致性 | `docs/contracts.yaml` → 测试名映射；bug 必附先失败测试；注册表派生测试 | M0–M6 全部；T0–T6；L-11 |
| **确定性与性能当事后补丁** | Citybound `thread_rng`/`static mut`；02 RNG 不入档/`Time<Real>`；05 并行写竞争；24 主机 rand | 固定 tick + 显式 RNG 流 + L1 对拍从 M0 起；活跃块/零分配/预算从 M1 起；`PERF_BUDGET` 唯一来源 | M0/M1/M4；T3/T7/T9；D-02/D-10 |
| **没有单一真源** | 前作双真源；01 帧三处同步；32 工具数六处手写；33 配置零引用 | schema/宏/代码生成 + CI 脏 diff；`evidence-ledger` 六档戳；`gen-docs --check` | E-1/E-7；§1.3/§1.9 |
| **反馈回路滞后**：做完很多才第一次试玩/验收 | 前作 V1/V2；Citybound；29/30 无真实用户验收；w02 商店页愿景 | 每门 demo 剧本 + 验收五问 + 三剧本进 verify；每两门一次真实试玩；连续两门不过先缩范围不换栈 | §7；PL-12/PL-14/PL-18；L-18 |

---

## 6. 未解问题与前沿线索

> 本表 20 条，按“问题—现状/证据—置信度与缺口—下一步实验/重访触发”组织；与专题“覆盖缺口”和 `PERF_BUDGET` 的 `GAP-P01…P20` 对齐，不把未验证写成结论。

| # | 问题/线索 | 现状与已知证据 | 置信度/缺口 | 下一步实验 / 重访触发 |
|---:|---|---|---|---|
| Q-01 | **Story Sifting 零实现** | 42 份 SUMMARY 零实现；`27-neighborly` 明确无模式/过滤器/重要性排序；`37-procgen-links` 检索 0 条；`28` 的 `StoryEventService` 是概率扩写不是 sifting（专题 16；`T103`） | 设计置信度中（自研 P4/P5 为 `[设计]`）；无任何现成实现/性能数据 | 在事件账本上原型“模式 DSL + 重要性评分（稀有度/中心度/后果/波及数）”；触发：M4 编年史 + 玩家对“值得讲的故事”有反馈 |
| Q-02 | **影响图/势场低置信** | 无完整“AI 影响图”实现；仅 `12-mindustry` 避让势场（双缓冲）、`14`/`15` Context Steering（局部避障，不是影响图）、`18` 气味场（无风且千回合停更）作旁证（`T69`；专题 07） | 低—中；只作“打分/12 向 steering”，不进寻路代价（D-06）；4×4–8×8 `i16` 设计未实测 | 在 M3 龙/兽群避让场景做 4×4–8×8 影响图原型，只进 AI 打分；触发：M3 战斗/群体行为需要空间威胁评分 |
| Q-03 | **HPA*/JPS 稀少** | HPA* 仅 `12-mindustry` 的 12×12 簇（`ControlPathfinder.java:88,1130-1212`）；JPS 仅 `06-rim-rs` ESSENCE 一句“可选”，D* Lite 零实现；`01` 区域图、`06` Regions 不是严格 HPA*（`T70`；专题 07） | 高（零实现事实）；分层长途（32×32 分区+走廊）未在 sim-core 原型实现 `[待验证]` | 在 `wb_path` 用 32×32 分区 + Portal 粗图测长距 A* 的 `Unknown` 率与误差（1.5×/1.2× CI）；触发：长距 `unknown_rate>5%` 或 M4 规模 |
| Q-04 | **LLM 规模化未实测** | `28` 默认 9 NPC/3 宗门/84×60；`29` 单玩家单国；`30` 单世界无实体；`33` 只给皇帝；Generative Agents 仅 README 级 25 人；成本/延迟/失败重试放大无实测；多人/多租户 LLM 权威未验证（专题 17） | 设计模式高；成本/规模化低—中；`O-07` 仍开放 | 用 `wb_headless` 做“叙事批处理”伪调用基准（token 估算/突发/超时比例）；触发：P3 评估 `wb_narrative` 或 M4 编年史批量生成 |
| Q-05 | **GPU 权威 CA 无成熟案例** | `22-sands-of-rust` BCA 原型：浮点相等匹配、规则上限约 255、无 readback/存档、CPU 参考已漂移；`24-alien` 全 GPU 但主机 `rand()` 不可复现、每 tick 同步 GC 读回致不能入 Graph；`21` GPU 流体有回读/格式问题；A-02 裁决 GPU 仅视觉（专题 03/11） | 高（裁决已定）；GPU 仅视觉的渲染/回读预算未实测（render-demo 已实测登记 EV-P17–P24，仅离屏视觉原型、`[原型未迁移]`，不覆盖 GPU 权威 CA） | 只做“视觉层元素/烟/光”原型（`[设计]`）；触发：若玩法需要“真正沙盒玩具”模式，作为独立子模式切换而非污染主世界（A-02 重访信号） |
| Q-06 | **L2 跨平台确定性** | 首版只承诺 L1；`sqrt/acos/sin/cos` 查表或 libm、量化/定点 L2 方案未实测（D-02；`DEMO_VALIDATION_PLAN.md` §4.4） | 中；跨平台差异未测 | 三平台 nightly 对拍报告；触发：P2 锁步联机或跨平台回放共享 |
| Q-07 | **2048² / 100× 真实倍率** | EV-P01/02：1024² 1.79 ms、2048² 7.74 ms（约占 8 ms 整步 96.8%）；EV-P03/04：降雨活跃块 15–29% 只有 2.6–4.8×；EV-P05：8 线程 4.65–5.25×；原型测试期约 50% 背景负载，`[波动]` 只按量级；100× 需平均每步 ≤1 ms（含传输/提交） | 原型量级高；正式内核/真实倍率未测；`wb_headless bench` 尚未建 | M1/M3 建 `wb_headless bench`，空闲机复测三次取 P95 中位数；触发：M4 性能门禁 |
| Q-08 | **1000 年长跑与百万/千万事件存储** | 400,000 tick × P95 4 ms ≈ 26.7 分钟纯模拟（`DEMO_VALIDATION_PLAN.md` §2.5）；事件热/冷存储、压缩率、查询延迟仅算术推导（专题 16） | 中；未跑 | M4 weekly 长跑 + `bench_chronicle_compact`；触发：M4 |
| Q-09 | **内容规模 300–500 物种 / 20k–50k 可求值规则 / 148 候选生物（M-01）** | M-01 门槛：物种 40→≥120→300–500、可求值规则 20k–50k；C0 基线 40 物种/1000 规则；Sandboxels 509 元素靠 48 行为预设+1320 reaction；WorldBox 209 Library/430 Behaviour；内容卡片/三组测试骨架未在真实规模跑过（GAP-02/15） | 中；量产管线未验证 | M2 用 C0→C1（≥120 物种）实测 `rules_evaluated_per_tick`/`validate` 耗时/图标唯一性；触发：M2 内容门 |
| Q-10 | **货币总量/通胀/汇率/市场失效** | 42 份材料无任何项目实现央行/通胀/汇率；`17-project-alice` 固定货币存量+贷款/税收；市场失效/套利/泡沫无现成实现（专题 09） | 高（空白）；D-05 只做 T0–T3，不做一般均衡 | 若 T3 税—国库—稳定度不足再评估；触发：经济玩法反馈“价格无反馈/国库无意义” |
| Q-11 | **预算冲突已关闭，遗留三处实测缺口（2b/整档/存档压缩）** | **GAP-P17 已由 R0 §4.2.1 / R0-DEC-09 关闭**：1024² 常规 2.32 / 峰值 4.00 ms；Planning 峰值 0.80＝4u 0.30＋4p 0.50（常规 0.50＝0.20＋0.30）；`PathQueue` 1.0 ms 为峰值上限/硬守卫、常规 0.20–0.40 ms 摊销、规划内峰值子预算 0.50；2b 0.50 并入 Environment（2a 0.60＋2b 0.50＝1.10 峰值）；旧 PB 九行 deprecated（〔R0:C-04/STG-2A/2B/4/4P、GATE-08〕）。遗留：`GAP-P15`（2b 元素/气候 0.50 峰值 `[推算，待实测]`）、`GAP-P18`（GATE-09 整档步耗时/内存/文件大小 `[待实测]`）、`GAP-P13`（1024² 热层未压缩 16 MiB 压到 ≤8 MiB 存档上限的压缩前提 `[待实测]`，〔R0:C-04/MEM-06、GATE-11〕） | 口径已裁（高）；三处实测缺口为中 | `wb_headless bench` 实测回填 `PERF_BUDGET`/`evidence-ledger` 与 `〔R0:C-04/GATE-09/10/11〕`；触发：M1 生成/存档预算、M3/M4 整机基准 |
| Q-12 | **远区 LOD：起因处预约事件 vs 分频+积分** | `Aevum` 全局事件时间线 + 因果锥 + “观察即提交”（`WS-09`、Q-WS-02）；`03-worlds` 无事件跳日期未实测；D-02：积分补结必须与逐步精算等价或通过独立等价测试，否则不启用（D12-08） | 中；等价测试未做 | 在 1024² 尾区做“预约事件 + 物化”原型与分频积分对比；触发：远区占比 >70% 且活跃块预算不足 |
| Q-13 | **球面/拓扑无关世界** | `05-stella-dei` icosphere、`37` cube-sphere、`w01-gleba` 拓扑无关 tile 图；首版 1024² 方形瓦片（专题 18）；v1 不追 Voronoi/球面 | 中；球面成本未测 | Phase 2 用 `wb_api` 邻域接口做 cube-sphere 试验；触发：v1 世界生成/地块稳定后 |
| Q-14 | **存档：种子+差分 vs 全量快照 + Mod 状态** | `01-ashfolk` 种子+稀疏差分+生成指纹（无按版本迁移，仅拒绝）；`14` 只存与原型差异；`33` 分区快照 v5；`31/33` 宿主 `custom_data` 曾串档。R0 裁决：段 **0–22** 唯一权威（`jobs_ops` 段 11；`mod_data` 段 20、`narrative_log` 21、`external_inputs` 22；元素层 18C、天气/灾害 16C；旧 23–28 作废），地形层可选种子差分；`〔R0:C-03/SAVE-00..22、R0-DEC-08〕` | 高（方向已裁）；段 20 `mod_data`/段 21/22 与未知段保留在正式内核中未实现 | M1 生成/存档金值 + M4 迁移样本；按 `〔R0:C-03/SAVE-00..22〕` 建 TOC/逐段 hash/footer `file_hash`；触发：存档体积超 8 MiB（GAP-P13）或生成器升级 |
| Q-15 | **WorldBox 内部机制不可见** | `32-worldbox-mcp` 只有 0.51.2 第三方反编译笔记与反射字段；`34`/`31`/`w06`/`33` 都是外部观测；WorldBox 的模拟 tick、AI、任务、寻路、生成、文化/宗教规则不可见；`wb-distillation` 给 2,906 类型/21,566 方法/430 Behaviour | 对“对象面/事件面”中；对“规则”低；只能写“公开声称/第三方观察” | 只把 WorldBox 当需求与对象面参照；触发：官方公开 API 或规则文档 |
| Q-16 | **社区 AI 政策与外部贡献实践** | `14`/`13` 拒收整包 AI；`research-prior-lessons` 与本项目大量使用 AI 子进程；分级政策为裁决建议（专题 20 冲突 7）；真实外部 PR 效果未知 | 中 | 写进 `CONTRIBUTING.md` 与 PR 模板；触发：外部 PR 量增长或出现版权争议 |
| Q-17 | **性能看板与历史趋势** | 原型/项目均无长期基准趋势库；`14` 有 BenchmarkDotNet 但只在仓库内；`PERF_BUDGET` 是单次基线；前作两套 bench 表漂移 | 高（缺口） | 夜跑 `bench` JSON 入库 + 按 commit 画趋势；触发：M3 起每里程碑对比 |
| Q-18 | **观察者视角传播成本与关系剪枝上限** | `28` 重大事件只向 1 跳亲密关系追加观察（父母/子女/道侣 90、义兄弟/师徒 70），读取时重写文本；多跳成本、关系剪枝 32/64 对叙事丰富度影响未测（专题 16） | 中；设计为 `[设计]` | M4 编年史/个人史实测事件量与内存；触发：M4 或玩家反馈“历史里没有我关心的人” |
| Q-19 | **宏观事件驱动/跳日期能否作运行时** | `03-worlds` 无事件跳日期，自述“1000 年/秒”未实测（Q01）；D-05/INBOX theme-08 裁决运行时主循环不跳日期，只 40/120/400 tick 周期 + `ScheduledEvent`；`12-mindustry` 2 分钟/回合仅作宏观对照 | 中；运行时收益未测 | M4 实测 400,000 tick 可行后，再评估“无事件加速”作为 UI 倍速伴生（不改变规则）；触发：M4 长跑耗时超每周预算 |
| Q-20 | **脚本沙箱与小模型“直觉层”** | I-01 **B adopted**（数据 DSL + overlay + 类型预留；C-lite/D deferred，不建 `wb_script`、不公开 ABI）；I-02 **B0 adopted**（离线调参→可读 `weights.ron`/`RuleDef` 权重表→纯 Rust 确定性求值→可解释理由；B1/C deferred、D rejected，无新 crate）；I-03 **分阶段 B adopted**（P0/P1 先行、P2 后置、C rejected、D 仅吸收编辑体验），WASM/脚本 deferred；script-bench 已实测 EV-P25–P28（`[原型未迁移]`；0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`，〔R0:C-04/BUD-SCRIPT〕） | 中；I 裁决已回填；B0 权重表未实测 | 按 I-02 B0 在 `wb_data` 落 `weights.ron` 并接 `wb_sim` 纯 Rust 求值（05/10/13/20 章回填）；`script-bench`/WASM 重访问 `C-04/BUD-SCRIPT` 与 I-01 触发条件 |

---

## 7. 里程碑门禁（M0–M6）与验收清单索引

### 7.1 编号口径与对齐（先读这一节）

`DEMO_VALIDATION_PLAN.md` 的 **M0–M6 是“验证门”编号**（7 个门，分别对应 Demo V1–V6 + 发布复跑），与草案 `16-里程碑路线图.md` 的 **M0–M14**（开发里程碑）不是同一套，也与 R1 任务书的 **M0–M9 + C/A/V** 不同。本册按 `DEMO_VALIDATION_PLAN.md` §0.2/§6.3 使用验证门 M0–M6，并给出三套映射；**R1 必须二选一并声明主编号，不得两套并存而不给映射**。

| 验证门（本册） | Demo | 主题 | 草案 16 里程碑 | R1 任务书（§16 必改） | 别名（V0–V4） |
|---|---|---|---|---|---|
| **M0** | V1 | 网格/内核骨架 | M0 骨架 | M0 骨架 + M1 网格/元素/气候（部分） | V0 前置 |
| **M1** | V2 | 世界生成/确定性回放 | M1 看得见的世界 | M1 世界生成 + M7 存读档/确定性/回放（部分） | V0/V4 的生成与跨平台部分 |
| **M2** | V3 | 生态/内容门 | M6 生态（+M3 一条关系） | M2 网格/元素/气候 + M4 生态账本 + C1 物种 40→120 | V3 生态/火/灾害回归 |
| **M3** | V4 | 垂直切片门 | M2/M3/M4/M5 最小闭环 | M3 具名个体 + M5 劳动/建造/物流 + V0 垂直切片门 | V0 垂直切片 + V1 投放→观察→神力→存读档 |
| **M4** | V5 | 规模/文明门 | M9/M11/M12/M13 | M6 聚落/政权/外交 + M8 文化/宗教/历史 + M9 最小可玩闭环 + C2–C4 | V2 故事回归 + V3 性能压测 |
| **M5** | V6 | 美术/渲染门 | M14 打磨与发布 + M1 渲染 | A1–A3 美术 + M9 渲染/UI + V4 跨平台 | V4 美术/截图/性能+跨平台 |
| **M6** | 复跑 | 发布收口 | M14 发布 | V4 发布前一致性 + C6 Mod/编辑器（可选后置） | 全部 |

> 说明：本册 §7 的“M0–M6 门”与 §1 的“M0 第一周”（工程骨架起点）同源但不同粒度：§1 说“M0 门要交付什么工程件”，§7 说“M0 门以哪些命令/反例判定通过”。两者都以 `DEMO_VALIDATION_PLAN.md` 为准。

### 7.2 M0–M6 门禁总表（二值、可复跑、附反例）

| 门 | 主题 | 进入下一阶段的最小通过集（命令级） | 证据（落盘） | 不算通过的反例（摘要） | 失败时的回退/停止 |
|---|---|---|---|---|---|
| **M0** | 网格/内核骨架 | `cargo test --workspace`（含 T-WG-01 尺寸断言/〔R0:C-01/INV-01〕）+ `bench ca 1024²/2048² --threads 1,8` 逐字节一致 + 守恒 + `alloc_per_step.p95==0` + `verify` 干净 checkout 通过 + 同种子 `wb_headless`/`wb_app` 2000 tick 哈希一致 + 依赖禁边零出现（〔R0:C-03/CRATE-15〕）+ 每 50 tick `StateHash`（全图 `world_hash` 每 400 tick/检查点）1T/8T 一致（〔R0:C-04/GATE-03〕）+ §1.8.2 的 M0 检查表全勾 | CI 日志、`out/bench.json`、证据包 `{git_sha, data_hash, rustc, host, results}`、`replay --verify` 输出 | 单测全绿但 threads 1 vs 8 哈希不同；只在 debug 断言；用原型数字冒充正式内核结果（未带 fixture+test+差异说明）；删/绕过 `size_of::<CellFields>()==16`；只在 512² 通过 | 不进入 M1；只修工程/确定性基础设施，不堆玩法内容；连续两门不过先缩范围（见 §7.5） |
| **M1** | 世界生成/确定性回放 | `gen` 金值（1024²/3271、512²/135、2048²/8191、4 style×{0,111,3271}）+ `threads 1 vs 8` + `rehydro` 堵河/修桥 + 5 个脚本 + `bench-gen` 预算 + 数据 lint + `replay --verify` 格式检查 | `gen_golden.json`、`GenStats.ms_by_step`、`out/det.json`、`out/content.json`、`trace.jsonl`/`metrics.json`/`manifest.json` | 改生成算法不升 `gen_version`；金值靠 `cargo insta` 无脑接受；只跑 1 线程；只测 512²；只比期末哈希不看 `GenStats`；堵河不测修桥；雨影只测生成不测编辑 | 回到 M0 不改生成器；生成器变更必须同 PR 升 `gen_version` + 重跑金值 + Note |
| **M2** | 生态/内容门 | `validate-content --content C0` 0 error + `--lint` + `eco-run` 10,000 tick（135/136/3271）+ 规则覆盖 + 三组测试 + 内容档性能 + 留种恢复 + 无 NaN/panic/死锁 | `reports/content/*`、`validate-content --report`、eco 长跑 metrics、`rule_hits` 覆盖报告（脚本生成） | 测试数量多但新规则无 `rule_hits`；白名单掩盖大量未触发规则；只跑 1,000 tick；没有留种恢复；把 `[设计估算]` 当实测；内容卡片缺字段但 `validate` 未拦；`eco-run` 有 panic 但被 catch 吞掉；只有 C0 却宣称 C2 达标 | 回退到 C0 内容档；砍新增内容直到 `validate` 与规则覆盖全绿；不换栈 |
| **M3** | 垂直切片门 | 官方三剧本（`first-minute`/`first-accident`/`first-year`）+ 80 年家谱（32,000 tick）+ H-01…H-13 + 观察器/`FirstDivergence` + 演出诚实性测试 + `--threads 1,8` + 正式入口（`World::new`） | `docs/evidence/` 下 trace/events/metrics/asserts/manifest + `docs/evidence/screens/` 截图 + 家谱 longrun metrics | 497 项测试全绿但玩家分不清画笔（前作）；截图好看但点开查不到原因；`first-accident` 只能看到“龙在飞”看不到 6 状态与失败理由；只跑 headless 不跑正式入口；demo 走私有构造器绕过 `World::new`；用 V1 旧数当基线；一生只能看到期末状态、死者不可查 | 停止扩内容/地图/神力（L-07/PL-12）；回退到“一个人一天”最小切片修可解释性 |
| **M4** | 规模/文明门 | S0–S4 全部 MUST + 1000 年（400,000 tick）长跑审计 0 + 半程读档 + 确定性矩阵 + T-PF-01…07 + 性能门禁（默认档 P95 ≤4 ms、P99 ≤8 ms、≥60 FPS、≤512 MiB；1024² 常规 2.32 / 峰值 4.00 ms，`〔R0:C-04/TIER-02、GATE-09/10〕`）+ 幽灵人口守卫 + 倍率如实 | 分阶段 metrics（每 40,000 tick）+ 半程存读对比 `world_hash` + `bench --tier default/content C1` JSON + 幽灵人口审计 + 编年史/事件账本样本 | 只跑 4,000 tick 十年就当“国家”；放宽容差/阈值到通过；只用 1 个种子；`speed_achieved` 不如实显示；只期末核对不每 400 步；把“抽象乡民”进默认统计；1000 年只跑一次不存读续跑；用“测试数”代替 S0–S4 断言；只报 FPS 不报步耗时 | 回退到上一内容档 S 阶段；先修守恒/幽灵人口/预算；禁止用“加机器/换栈”掩盖（PL-14） |
| **M5** | 美术/渲染门 | 72 张截图 + 10 条自动测试 + 演出诚实性 + 调色板/图集/图标 + 帧率 + 图层/渲染 LOD 不改哈希 + 人工走查表 | `screenshots/` 72 张（+提交级 6 张 + 驱动族目录）+ `bench render --json` + `pack_atlas --report` + `palette_lint` + 人工走查记录 | 截图缺视口/时段/缩放；用密度图/乘数冒充人数；图标由手写清单而非注册表；跨机阈值放宽到“看起来差不多”；帧率高但倍率不达标仍宣称达标；切换图层改变模拟哈希；只跑一种 GPU 驱动不记驱动族 | 回退到 ART 基线；渲染问题不得通过放宽“演出诚实性”测试解决；render-demo 未迁移前只标 `[原型未迁移]` |
| **M6** | 发布收口 | V1–V6 在当前 build+`data_hash` 全部重跑 + `verify.ps1` 全量 + 跨平台 L2 结论 + FT-01…16 全过 + 压力档 + 数字戳检查 + 证据台账一致 + 干净机器/无网启动 + 真实 GPU 冒烟 | 发布证据包（含 `git_sha`/`data_hash`/`rustc`/`host`/`results`）、`verify-full` 日志、兼容矩阵、CHANGELOG、旧档金样迁移报告 | 引用旧构建数字；demo 未在当前 build 重跑；只过提交级子集；把 `[未运行]` 写成通过；测试数/通过率作为交付证据；`verify.ps1` 未在干净 checkout 跑过；跨平台差异无结论；数字戳/台账有悬空引用 | 阻断发布；回退到最近绿色门；只修回归/迁移/文档，不新增范围 |

**每个门的共同 DoD 六条**（对应 `DEMO_VALIDATION_PLAN.md` §2.0/§8.5）：① 全部断言通过；② `metrics.json` 必填字段齐全且 `invariants` 四项为真；③ 截图与期望清单一致（涉及表现的门）；④ 无 panic/NaN/死锁；⑤ 同种子 `--threads 1,8` 哈希相同；⑥ 不变量三处检查（debug 断言、长跑每 400 tick、基准末尾）均为真。**状态诚实规则**（§0.3）：每条 demo/用例的现状只能取 `[原型通过]`（附日志路径与构建/硬件）、`[未运行]`、`[实现后待跑]`、`[人工审看·未做]`；禁止写“全部通过”而无运行记录；禁止把 `[原型通过]` 写成正式内核通过；禁止把 `[设计估算]` 写成实测。

### 7.3 验收清单索引（按 `DEMO_VALIDATION_PLAN.md` 节号）

| 类别 | 内容/编号 | 来源（`synthesis/blueprint/DEMO_VALIDATION_PLAN.md`） | 用在哪 |
|---|---|---|---|
| 测试分层与工具口径 | T0–T9 分层、`proptest 1.12.0`、`insta 1.49.0`、`criterion 0.8.2`/`divan`/`iai-callgrind`；可选 miri/loom | §1.1–§1.2 | §1.5；M0–M6 |
| CI 三级门禁与预算 | 提交级 ≤约 15 min；夜间 ≤4 h；周/发布数小时；退化 >10%、`alloc_per_step`、`unknown_rate`、`rules_evaluated` 规则 | §1.3 | §1.7/§1.8；M0/M6 |
| 覆盖策略（两张清单为零） | `01` MUST→用例/截图映射 `docs/coverage-map.md`；每种关系三组测试；每个 GAP→用例 | §1.4 | §1.5.4；M2/M3 |
| Demo V1–V6 | V1 网格/CA、V2 生成确定性、V3 生态 smoke、V4 个体一天/一生、V5 聚落→国家 1000 年、V6 渲染/美术；含场景、输入、预期、通过标准、状态 | §2.1–§2.7 | §7.2；M0–M5 |
| 世界生成/气候/网格物理 | `T-WG-01…26`、9 个基准、7 个回归种子 | §3.2 | M0/M1/M2 |
| 天气/灾害/神力/神话/性能确定性 | 58 条显式用例（`T-WX-*`/`T-HZ-*`/`T-PW-*`/`T-MY-*`/`T-PF-*`） | §3.3 | M1/M3/M4 |
| 个体/劳动/文明经济政权 | `H-01…H-39`、S0–S4 故事回归 | §3.4 | M3/M4 |
| 横切用例 | `DA-*`（确定性）、`CN-*`（内容门）、`AR-*`（美术/演出）、`FT-*`（故障注入）、`S-*`（故事回归）、`OE-*`（官方入口）、`EV-DEMO-*` | §3.5 | 全部 |
| 确定性回归套件 | 种子清单 `seeds.ron`、逐字节哈希规范、回放文件格式检查、跨平台 L2 方案、积分补结等价测试、D1–D9 矩阵 | §4.1–§4.6 | §1.6；M0/M1/M4 |
| 内容与平衡验证 | 三层内容校验门、内容覆盖报告（脚本生成）、模拟 smoke 守则、幽灵人口守卫（PL-22/L-03/L-04）、数字口径戳检查脚本（DR-04/PL-09/PL-17）、平衡回归基线 | §5.1–§5.6 | §1.8；M2/M4 |
| 里程碑门禁 | M0–M6 总表、各门“不算通过”反例、与 16 章/任务书映射 | §6.1–§6.3 | §7.1–§7.2 |
| 教训映射 | 根因 `L-xx` → 门禁/用例；保留做法 `K-01…K-16` 落地 | §7.1–§7.2 | §4.9–§4.10 |
| 目录、Schema 与诊断 | `demos/`/`cases/`/`fixtures/`/`screenshots/`/`reports/`/`docs/evidence/`；`ScenarioFile`/`MetricsReport`/`TraceEvent`/`FirstDivergence`；失败诊断与复现 | §8.1–§8.3 | §1.7/§1.8；M0–M6 |
| 开放问题与诚实表 | 编号冲突、1000 年可行性、压力档、`PERF_BUDGET`、C0 基线、`T-WX-06` 容差、人工走查、render-demo；当前状态诚实表；给 R1 的最小动作 | §8.4–§8.6 | §6；§8 开放冲突 |

**当前状态诚实表（沿用 `DEMO_VALIDATION_PLAN.md` §8.5，2026-12-17 快照）**：

| 资产 | 状态 | 证据 |
|---|---|---|
| `prototype/sim-core`（CA/空间/A*/流场/RNG/存档/调度） | `[原型通过]` | `prototype-results.md`；`results/run1–3.txt`；11 单测全过；所有校验 PASS；i7-12700H/20T·Win11，3 次取中位，约 50% 背景负载 |
| `prototype/render-demo`、`prototype/script-bench` | `[原型未迁移]` | render-demo **EV-P17–P24** 已实测登记（RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy；B4 内置 20k 未达、自研实例批次达）；script-bench **EV-P25–P28** 已实测登记（0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`）；仅 `wb_headless bench`/GAP-P18、B10/B11/集显/端到端呈现/UI 中文/真实阴影待实测；`PERF_BUDGET.md` v1.1 §2.2 |
| 正式内核 `wb_*` crate | `[未运行]` | 尚未实现 |
| V1–V6、T-WG/T-WX/H/DA/CN/AR/FT/S/OE 用例 | `[未运行]`（V1 的对照值除外） | 只做登记与定义，不声称通过 |
| 前作 V2 基线（EV-05） | 历史对照 | 224/146/174 人、5.2–5.9 MB；仅作量级参照 |
| 前作 V1 十年数字 | 【旧构建】 | 不得作基线（DR-02/C-19） |

### 7.4 M0 第一周“最小开工”清单（把 §1 落成动作）

1. **D1**：建 workspace 与 13 个 active crate 的 M0 核心子集空壳（`wb_core/wb_api/wb_data/wb_world/wb_path/wb_sim/wb_save/wb_render/wb_app/wb_headless`；`wb_mod/wb_net/wb_narrative` 后置；保留名 `wb_script` 不创建）；`[workspace.lints]` + `[profile.*]` 落盘；依赖方向断言脚本〔R0:C-03/CRATE-15〕；1 篇 Note（crate 边界与依赖方向）。
2. **D2**：`scripts/verify.ps1` 最小版（fmt/clippy/deps/unit/notes）；`wb_headless` 命令骨架（`--help` 列出 `scenario/longrun/bench/replay/validate-content/gen/migrate-samples`）。
3. **D3**：`wb_core` 的 `PersonId`/`EntityRef`/`Table<T>`/`OrderKey`/`stream()`；5 组 proptest 骨架。
4. **D4**：`wb_world` 的 16 B `TerrainBase`（12 字段含 `resource`、`state[7:4]=stage`，`〔R0:C-01/H-01..H-12、INV-01〕`）与 `size_of`/`offset_of!` 断言；`wb_headless bench ca` 最小读数（即使只跑简化沙/水也要按 PL-17 输出字段并标 `[原型未迁移]`）。
5. **D5**：`wb_save` 按 `〔R0:C-03/SAVE-00..22〕` 落 `magic/header_toc` + 段目录 TOC + `file_hash` footer + `encode/decode/encode` 往返 + 8 种损坏档夹具；`migrate-samples` 骨架。
6. **D6**：`wb_data` 的 RON 最小原型集 + `validate()`（未知字段/悬空引用/无处理器/图标缺失/未读字段/死配置）+ `validate-content --strict` 报告。
7. **D7**：`wb_save` 的 `world_hash`/`StateHash` 与回放日志/差分 + `wb_headless replay` 的 `--verify/--diff` 骨架 + 双实例每 50 tick 对拍；`wb_headless` 与 `wb_app` 同种子 2000 tick 哈希一致的最小场景（无独立 `wb_replay` crate）。
8. **D8**：`evidence-ledger.md` 样例 2–3 行（EV-P01/02/16）+ `check-digit-stamps`/`check-anchors` 最小脚本 + `docs/contracts.yaml` 3 条样例。
9. **D9**：按 §1.8.2 的 M0 检查表干跑一次，输出证据包；写 2 篇决策 Note（本册草稿可作起点）；把 §4 红宝书转成 PR 模板勾选项。
10. **D10**：M0 门评审（二值）：全绿则进入 M1，任一红则只修不扩范围。

### 7.5 停止/回退规则（写入 16 章/评审规则）

- **缩范围优先于换栈**：连续两个里程碑未过 V0 或规模基线，先砍内容/地图/神力/子系统，**不得更换技术栈**；若确需换栈，必须提交证据笔记（性能/美术成本/迁移代价对比，格式参考 `blueprint-2d-rust.md`），并经主进程裁决（PL-14、L-18）。
- **回退到最近绿色门**：任一回归（确定性/存档/内容/基准）出现，先回退到最近通过的门，再二分定位；不得“提高容差/跳过测试/只跑子集”放行。
- **Feature flag 有到期日**：任何兼容/实验开关（如 Mod 宽松档、双轨规则过渡、旧协议）必须写到期日与删除 PR；到期未删视为缺陷（A-06、L-04）。
- **数据与内容降级**：内容扩量（C0→C1→C2）按 `M2` 的 `rules_evaluated_per_tick`/`validate` 耗时/图标唯一性与性能预算门逐级放行；任一项超预算先停在当前内容档。
- **“停止”不是失败**：若某方向（如 GPU 权威 CA、LLM 大规模 NPC、全 3D）被实验证伪，记录为 `[被否]` 与重访触发条件（§6），比硬撑到发布更便宜。

---

## 自研落地清单（Must/Should/Nice）

> 工作量按 1 人周 ≈ 5 人日估算；“参考锚点”为证据来源；与专题 20 的 MUST-1…9/SHOULD-1…8/NICE-1…5 合并去重，并补充本册新增项。

### Must（M0，决定工程是否返工）

| # | 动作 | 技术方案 | 参考锚点/依据 | 预估/风险 |
|---:|---|---|---|---|
| MUST-01 | Workspace、依赖方向、profile 与工具链锁定 | 13 个 active crate（M0 核心子集先建；`wb_script` 保留名不创建；不设 `wb_replay`/`wb_testkit`/`wb_engine`）；`cargo tree` 断言按〔R0:C-03/CRATE-15〕（`wb_sim` 禁边零出现、`wb_render` 不依赖 `wb_sim/wb_save`、`wb_path` 不依赖 `wb_world`、`wb_save` 不依赖 `wb_sim`、`wb_script` 不出现在任何依赖）；`#![forbid(unsafe_code)]`；`rust-toolchain.toml`、`Cargo.lock`、resolver 3、dev 重依赖 `opt-level=2`、release thin LTO/cgu=1/panic=unwind/核心 crate overflow-checks、禁 `-C target-cpu=native`、`bincode`/`rand` 不进内核；文件行数预警 | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`；`23-thrive` 模拟/表现分离；D-03；§1.3–§1.4；〔R0:C-03/CRATE-01..14、ENV-01、BEVY-01〕 | 1–2 人日；风险低 |
| MUST-02 | `verify` 最小流水线 + `wb_headless` 命令骨架 + 证据包 | fmt/clippy/deps/unit/content/determinism/save/golden/bench-smoke/notes/docs；`wb_headless scenario/longrun/bench/replay/validate-content/gen/migrate-samples` 与 `wb_app` 共用 `World::new`；证据包 `{git_sha,data_hash,rustc,host,results}` | `13-widelands:regression_test.py:178-181`；`33-zhulu-rebuild:Tests/TestRunner.cs:38-50`；E-2/E-3；§1.8.2 | 2–4 人日；风险中（入口分叉用 2000 tick 同哈希测试锁死） |
| MUST-03 | 确定性三件套（`DetL1`，旧称 L1）与回放验证 | 固定 10 Hz；`world_hash`/`StateHash` 覆盖清单与排除清单（`docs/state-hash.md`）；双实例每 50 tick 逐 tick 对拍（threads 1/8、batch 1/2/5；1T vs 8T 另验）；`replay` 格式 + `--verify`/`--diff` + `FirstDivergence` 五项；`seeds.ron`；按〔R0:C-04/GATE-03、GATE-15〕 | `17-project-alice:tests/determinism_tests.cpp:95-119`；`13-widelands:src/logic/game.h:67-107`；D-02；§1.6 | 3–5 人日；风险中（浮点/`HashMap` 迭代/镜头耦合） |
| MUST-04 | 存档段 0–22、TOC、往返、损坏变体与迁移骨架 | 按 `〔R0:C-03/SAVE-00..22〕` 落 `magic`(0)、`header_toc`(1)、`world_id`(2)、`rule_hash`(3)、`data_hash/content_hash`(4)、`clock_rng_root`(5，无 salt 计数器)、`id_highwater`(6)、`roster`(7)…`mod_data`(20)、`narrative_log`(21)、`external_inputs`(22) + footer `file_hash`；逐段 `section_hash` + 分段 CRC32/blake3（禁 FNV-1a）+ zstd；`encode→decode→encode` 逐字节；8 种损坏档拒绝且原档不变；`migrate-samples`；旧档（草案 12 编号）经迁移器重编号 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70`；`12-mindustry:...EntityIO.java:47-60`；`PERF_BUDGET.md` EV-P14；§1.6/§1.8；〔R0:C-03/SAVE-00..22、C-04/GATE-05〕 | 3–5 人日；风险中（尽早冻结核心 schema） |
| MUST-05 | 内容 schema、严格校验与未读字段/死配置审计 | RON + 继承/变体/标签；`deny_unknown_fields`；引用完整性、处理器覆盖、图标存在、重复 ID、数值范围；未读字段 + 配置键↔调用点双向核对；`validate-content --strict` 进 verify；Mod 宽松档显式 | `14-space-station-14:Content.YAMLLinter/Program.cs:81-92`；`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`；`27-neighborly:src/neighborly/defs/defaults.py:758-762`；§1.8.1 | 3–5 人日；风险中（旧数据迁移窗口） |
| MUST-06 | 数字唯一来源、六档戳与文档防漂移检查 | `evidence-ledger.md` v1.2（EV-P01…P35 已合入 §7.2）样例引用；预算/字段/段号/类型引用 `〔R0:…〕`；`check-digit-stamps`、`check-anchors`、`gen-docs --check`、`verify-agent-note-*` 进 verify；文档头 `last_verified_commit` | `DR-04`、`PL-09`、`PL-17`；`35-dfhack:library/LuaTools.cpp:506-512`；`26-worldengine:worldengine/simulations/precipitation.py:31-45`；§1.9.2 | 1–2 人日；风险低 |
| MUST-07 | 契约清单驱动测试 + 属性/快照最小集 | `docs/contracts.yaml`（≥12 条：存档往返、队列不丢任务、规则可逆、配置键有调用点、需求可达、图标唯一…）；proptest 5–10 组；insta 快照 5 个 + `INSTA_UPDATE=no`；缺测 CI 检查；测试禁私有构造器 | `33-zhulu-rebuild` 契约测试；`27-neighborly:src/neighborly/helpers/relationship.py:204-208`；`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`；§1.5 | 2–4 人日；风险中（契约要写到“可失败”） |
| MUST-08 | 红宝书进 PR 模板 + M0 干跑 + 停止规则/诚实表 | 66 条 RB 编号进 `CONTRIBUTING`/PR 模板；M0 检查表逐项勾选并出证据包；§7.5 停止/回退规则写入 16 章评审规则；当前状态诚实表进 `docs/evidence/` | 本册 §4/§7；`DEMO_VALIDATION_PLAN.md` §8.5；`L-13`/`L-18`；`K-15` | 1 人日；风险低 |
| MUST-09 | 43 矩阵与学习路径作为 onboarding 资产 | 03 行矩阵摘要 + §3.3 六周计划进 `docs/onboarding.md`；每读完一项写 L0–L3 记录；每季度更新矩阵 | 本册 §2/§3；43 份 `SUMMARY.md`；`README` 的 `last_verified_commit` | 0.5 人日；风险低 |

### Should（V0 之后、Beta 之前）

| # | 动作 | 技术方案 | 参考锚点/依据 | 预估/风险 |
|---:|---|---|---|---|
| SHOULD-01 | 官方三剧本进 `verify` + 截图子集 | `first-minute`/`first-accident`/`first-year` 固定种子 + 期望观察 + 指标 JSON + 截图路径；提交级 6 张截图；三组因果（龙恐/狼鹿）与 `FirstDivergence` | `DEMO_VALIDATION_PLAN.md` §2.4；`PL-18`；`K-15`；`13-widelands` 场景回归 | 3–5 人日；风险中（剧本易“摆拍”） |
| SHOULD-02 | 长跑四账 + 幽灵人口守卫 + 故障注入 | 每 400 tick 审计人口/物料/物种/营养；`roster alive==rendered==ledger`；工单龄 >800 tick = 0；死亡原因分布；人为注入“旧代码写 town.pop/一次死亡两次产粮”必须被抓；`fault/chaos` | `PL-22`、`K-03`/`K-04`；`DEMO_VALIDATION_PLAN.md` §5.4；专题 20 P9 | 3–5 人日；风险中 |
| SHOULD-03 | 全档基准 + PL-17 报告比较器 + 性能趋势 | `wb_headless bench --tier default/stress --content C0/C1 --json`；字段校验；同机同构建 P95 退化 >10% 阻断；`alloc_per_step`/`unknown_rate`/`rules_evaluated` 门；bench JSON 入库按 commit 画趋势 | `PERF_BUDGET.md` §2；`PL-17`；`14-space-station-14` Benchmarks；`23-thrive` MicrobeBenchmark | 2–4 人日；风险中（环境噪声） |
| SHOULD-04 | 内容量产质量门 | 内容卡片 + RON + 三组测试骨架 + 数值期望 + 性能预算 + 美术/图标；关系对称/有向、`rule_hits` 覆盖、`demand_is_reachable`、图标 RGBA/轮廓/24 px 唯一、工具栏注册表生成 | `PL-19`；`DEMO_VALIDATION_PLAN.md` §5.1–5.2；`L-01`/`L-15` | 3–5 人日；风险中 |
| SHOULD-05 | Mod 启用事务、RON overlay 与钩子登记表 | `ModEnablePlan`（三色 DFS 检环/版本约束/冲突/Commit-Rollback）；overlay 五阶段（Register→Load→Patch→Finalize→Hash）；受控钩子注册表（H01–H19，每个钩子至少一个触发测试）；新下载默认禁用；不支持运行期卸载写明 | `31-neomodloader:api/ModFeatureManager.cs:80-90`、`services/InstalledMod.cs:80-84`；`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`；专题 13 | 5–8 人日；风险中高（范围膨胀） |
| SHOULD-06 | 契约覆盖全量化与注册表派生测试 | 每个模块的不变量→测试名映射；`docs/coverage-map.md` 由 01 表与测试名生成；新增关系/规则/内容自动生成三组测试；“bug 必附先失败测试”进 PR 模板 | 专题 20 冲突 6；`DEMO_VALIDATION_PLAN.md` §1.4；`33-zhulu` 契约测试 | 3–5 人日；风险中 |
| SHOULD-07 | 仓库治理最小集与 AI 分级政策 | LICENSE（代码/素材分开）+ README（数字生成）+ CONTRIBUTING + PR 模板 + AI 政策分级 + CHANGELOG + 安全披露 + `docs/compatibility.md` | `14-space-station-14:README.md:35-39`；`13-widelands:README.md:169-175`；`32-worldbox-mcp:docs/game-api-notes.md:326-336`；§1.9.4 | 1–2 人日；风险低 |
| SHOULD-08 | 文档生成与本地化检查 | `gen-docs --check`（工具/字段/能力清单）；`check-anchors`；`last_verified_commit`；扁平本地化键 + 缺键告警；`README` 统计由脚本生成 | `31-neomodloader` `LM.cs`；`32` `gen-docs.py --check`；`w06` 缺键报错；§1.9.2 | 2–3 人日；风险低 |
| SHOULD-09 | 崩溃报告、结构化日志与诊断面板 | `tracing` 字段化 + 限频告警；panic hook 本地崩溃报告（`{build,git_sha,data_hash,tick,last_commands,last_phase,backtrace}`）；trace ring buffer；`egui` DebugPanel + 只读 inspector；不变量 `error!` 降级 | `33` `ZhuluGuard`/`ZhuluTrace`；`14` Prometheus/Toolshed/ViewVariables；`06-rim-rs` `--play`；§1.9.3 | 3–5 人日；风险中 |
| SHOULD-10 | 兼容矩阵与真机冒烟 | 记录宿主/引擎/OS/渲染后端/数据版本；未验证版本显式标；依赖升级后真实冒烟（`/capabilities` 式）；离线成品哈希；干净机器/无网启动 | `32-worldbox-mcp` `docs/compatibility.md`；`K-16`；§1.9.4 | 1–2 人日；风险低 |

### Nice（有余力再做）

| # | 动作 | 技术方案 | 参考锚点/依据 | 预估/风险 |
|---:|---|---|---|---|
| NICE-01 | 每里程碑独立审查轮次 | 固定 commit 的审查报告；逐条裁决（成立/部分成立/不成立 + 行号）；留“未核实项”；结论进决策记录 | `K-14`；`00-baseline-review.md` §6.3；`research-prior-lessons` R2/R3 | 1–2 人日/轮；风险低 |
| NICE-02 | 故障注入与混沌测试全量 | 磁盘满、损坏档、断点、超时、并发命令、Mod 半加载、预留泄漏、流场过期、RNG 派生 salt/SaltTag 误用、迭代中结构修改、乱序、浮点、HashMap 迭代、存档段缺失、幽灵人口 | `DEMO_VALIDATION_PLAN.md` §5/§3.5 FT-01…16；前作 8 种故障注入 | 3–5 人日；风险中 |
| NICE-03 | 外部调试/MCP 桥 | 只读快照 + 有界命令 + 权限/回合门（准入前 `Require`）+ 主线程调度器（阻塞 I/O 离帧）+ 看门狗（deadline 不是看门狗）+ 协作暂停点 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40`；`35-dfhack` `CoreWakeup`；专题 20 NICE-3 | 5–8 人日；风险中高（安全/冻结） |
| NICE-04 | 脚本沙箱（deferred）与 `script-bench` | WASM + WIT + fuel 限时；只读 Observation→白名单 Intent；失败回退原生 AI；只在决策边界/事件/任务完成调用；`prototype/script-bench` 已实测 EV-P25–P28（`[原型未迁移]`；`BUD-SCRIPT=0`，0.4 ms 仅 M-05 P3 条件预留） | I-01 B/C-lite 裁决；C-04 五条硬约束；`PERF_BUDGET.md` v1.1 §2.2 | 6–9 人周；风险高（不要提前） |
| NICE-05 | 前沿原型：Story Sifting / 影响图 / HPA* 分层长途 | 事件模式 DSL + 重要性评分；4×4–8×8 `i16` 影响图只进 AI 打分；32×32 分区 + Portal 粗图长距 A*（Portal ≤4、1.5×/1.2× CI） | 专题 07/16；§6 Q-01/Q-02/Q-03；`L-07` 垂直切片约束 | 各 1–2 人周；风险中高（先做最小实验） |
| NICE-06 | 性能看板与历史趋势 | 夜跑 bench JSON 入库；按 commit 画 P50/P95/P99、吞吐、峰值内存、存档字节；软件渲染单列；波动 >10% 标记 | `14` BenchmarkDotNet；`23` 内建 benchmark；§6 Q-17 | 2–3 人日；风险低 |
| NICE-07 | 评测矩阵与学习路径季度更新 | 每季度重读 43 `SUMMARY`/关键 `REPORT` 变更；新增项目补入扩展表；红宝书新增条目必须带锚点/规避/门禁；更新 `last_verified_commit` | 本册 §2/§3/§4；`DR-07`；`R-01` | 0.5 人日/季；风险低 |

---

## 本册决策记录建议

以下两篇 Agent Note 草稿已按 `write-notes-like-deepseek` 格式写入 `synthesis/volumes/notes/implemented/architecture/` 并通过 `verify-agent-note-tree` / `verify-agent-note-format` 校验，建议主进程审阅后择优晋升到 `.agents/notes/implemented/architecture/`：

1. [`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-07-layered-verify-gate.md`](notes/implemented/architecture/2026-12-17-vol-07-layered-verify-gate.md)——记录：**分层门禁（M0 五件事 → V0 后逐级加严）、T0–T9 测试金字塔与 `verify` 流水线、契约清单驱动测试、L1 确定性硬门禁与双实例/存读往返/回放验证、PL-17 基准报告与四口径、三档内容校验（内建严格/Mod 显式/告警审计）、单一真源与 `evidence-ledger` 六档戳、`gen-docs/check-anchors/verify-agent-note` 文档防漂移、AI 分级贡献政策**。应沉淀的决策要点：E-1…E-7 七条工程铁律；“测试数量≠契约覆盖”；“无戳数字视为未验证”；“同机同构建才比较性能”；“M0 只强制五件事、不提前上重 CI”。
2. [`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-07-redbook-and-project-matrix.md`](notes/implemented/architecture/2026-12-17-vol-07-redbook-and-project-matrix.md)——记录：**66 条避坑红宝书（RB- 前缀跨文档引用）与 8 类分组、43 项目评测矩阵作为选型/阅读证据、六桶聚类与三条阅读警告、前作 `L-01…L-18`/`K-01…K-16` 的映射、失败项目复盘五条共性死因、停止规则（连续两门不过先缩范围不换栈）、“自有引擎不采用反射/补丁作长期契约”“LLM 只提案/规则裁决”“GPU 仅视觉层”**。应沉淀的决策要点：评审用红宝书编号（RB-P-01 等）；新增坑必须带“锚点+规避+门禁”；阅读深度 L0–L3 与记录模板；43 矩阵每季度刷新；未解问题以 `Q-01…Q-20` 跟踪并注明重访触发。

另建议主进程把 §8 的 4 项遗留（文案勘误、实测缺口、编号/收编口径、排期）转记 `iteration-log.md`，并对主题 20 的两处过期表述（Mindustry 12 ms、`prototype-results.md` 未产出）做一次勘误同步。

---

## 开放冲突与遗留事项

> 经主进程裁决（`CONTRACTS-R0.md` v0.3.1，2026-12-18）与本册 Round 1 修订：**无未决冲突**。原 7 条开放项已闭环——预算口径按 `R0-DEC-09` / `〔R0:C-04/STG-*〕`（GAP-P17 关闭；旧 PB 九行 deprecated）；存档段按 `〔R0:C-03/SAVE-00..22〕`；crate 按 `〔R0:C-03/CRATE-01..14〕`（13 active + `wb_script` 保留名）；SystemId 按 `〔R0:C-02/SYS-0001..0094〕`；阶段按 `〔R0:C-02/STAGE-01..08〕`；L1 按 `〔R0:C-04/GATE-03〕`；I-01/I-02/I-03 状态已回填；锚点与 GAP 编号（P-02 powdertoy、GAP-P15/P18）已修正。下列 4 项为**遗留事项**（非本册可自行裁决，供主进程同步/排期）：

| # | 遗留事项 | 现状 | 本册处理 | 建议动作 |
|---:|---|---|---|---|
| L-1 | **主题 20 过期表述**（跨文档文案） | 专题 20 主文仍写“后台 12ms 寻路流场预算”（§冲突 5），源码与 D-06/R0 口径为 `Pathfinder` 流场 8 ms（`ControlPathfinder` 12×12 簇为 12 ms）；专题 20/07/11 的覆盖缺口仍写 `prototype-results.md` 尚未产出（现已产出并被 `PERF_BUDGET.md`/`evidence-ledger` 引用） | 本册以 D-06（8 ms）、`PERF_BUDGET.md` 与 `CONTRACTS-R0` v0.3.1 为准 | 主进程对专题 20/07/11 作一次勘误同步（只改过期表述，不改结论），并在 D-06 备注中区分 `Pathfinder` 8 ms 与 `ControlPathfinder` 12 ms |
| L-2 | **三处实测缺口（预算/存档）** | GAP-P17 已按 R0 §4.2.1 关闭；遗留 `GAP-P15`（2b 元素/气候峰值 0.50 `[推算，待实测]`）、`GAP-P18`（`GATE-09/10/11` 整档步耗时/内存/存档体积 `[待实测]`）、`GAP-P13`（1024² 热层未压缩 16 MiB → 存档 ≤8 MiB 的地形压缩前提 `[待实测]`） | 本册 §1.7、§6 Q-11、§7 门禁均按 `[待实测 GAP-P15/P18/P13]` 标注，不写成已达标 | `wb_headless bench`（M1 生成/存档预算、M3/M4 整机）实测后回填 `PERF_BUDGET.md`/`evidence-ledger.md` 与 `〔R0:C-04/GATE-09/10/11〕`；R0 v0.3.1 的 `[设计冻结]` 不等于已达标 |
| L-3 | **编号与收编口径** | 验证门 M0–M6（`DEMO_VALIDATION_PLAN.md`，对应 V1–V6）vs 草案 16 的 M0–M14 vs R1 任务书的 M0–M9 + C/A/V 三套编号并存；专题 20 的 9 组裁决建议（G21/G22/G09/G12/G20/G14/G16、冲突 6/7/8/9）未逐条进 `CONFLICT_ADJUDICATION.md`；本册 66 条红宝书用 `RB-` 前缀，是否收编进 15 章附录未定 | 本册按验证门 M0–M6 写并在 §7.1 给三套映射；红宝书跨文档统一 `RB-` 前缀（如 `RB-P-01`、`RB-D-03`、`RB-ENG-06`），与裁决 `A-01…D-10`/基线 `C-01…C-27` 隔离 | R1 在 26 章/16 章开头二选一并给映射；主进程把专题 20 冲突 1–9 合入或否决；15 章/PR 模板统一 `RB-` 引用，若收编保留 RB 编号与 8 类分组 |
| L-4 | **排期（I-03 P2/WASM 重访、R0 开放项）** | I-03 为分阶段 B adopted（P0/P1 先行，P2 的 lint/单向 CSV/AST 迁移链/`SafeFields` 离线原型与 P3 可视化编辑器后置）；WASM/脚本重访条件见 I-01 verdict（`script-bench` 已实测 EV-P25–P28，WASM/脚本运行时仍 deferred）；R0 `OPEN-01/08` 等由主进程跟踪 | 本册 §6 Q-20、§4.10 已回填 I-01 B / I-02 B0 / I-03 分阶段 B；`wb_script` 标保留名不创建 | 主进程排期 I-03 P2/P3 与 I-02 B0 在 05/10/13/20 章回填；R0 变更一律走 `〔R0:…〕` 版本与变更记录 |

---

## 参考来源索引

### 专题（`synthesis/themes/`，全部 20 个主文与 4 个附录读取/检索）

| 专题 | 本册使用内容 |
|---|---|
| `01-worldgen-terrain.md` | 一句话结论、每格注册表/生成管线、避坑与覆盖缺口（全图 CA 不可行/子种子/16 B 热层） |
| `02-ecology-biomes.md` | 生态三层/演替/承载力、避坑（Auto-Evo 非确定、群系优先级）、覆盖缺口 |
| `03-cellular-automata-grid-physics.md` | 稀疏元素层、`p=v/40`、三阶段/写戳、GPU 边界、避坑与覆盖缺口 |
| `04-architecture-paradigms.md` | 内核不用 ECS 当数据库、SoA/阶段/定向事件、crate 依赖、避坑、覆盖缺口 |
| `05-simulation-loop-scheduling.md` | 固定 10 Hz、分频注册表、时间轮、预算状态机、Mindustry 8 ms 勘误、避坑 |
| `06-agent-ai-jobs.md` | 效用+Job+预留、思考树/行为树/HTN/GOAP 术语纠偏、避坑与覆盖缺口（GOAP/JPS 零实现） |
| `07-pathfinding-spatial-index.md` | 8×8 空间桶 CSR、A* 384/2048、流场、影响图低置信、HPA*/JPS 稀少、避坑 |
| `08-civilization-politics.md` | 具名名册+整数距离场+周期+事件账本、prominence、避坑与覆盖缺口 |
| `09-economy-trade-production.md` | T0–T3 经济、市场/价格、物流、货币总量空白、避坑 |
| `10-evolution-artificial-life.md` | 三层生态、Auto-Evo-lite、Thrive/ALIEN 确定性反例、避坑与覆盖缺口 |
| `11-performance-parallel-gpu.md` | 单线程确定性+分频+预算、GPU 仅视觉、原型实测缺口与版本漂移 |
| `12-save-determinism-replay.md` | `DetL1–3`（旧称 L1/L2/L3）、SplitMix64/`stream`、存档容器/迁移/回放、避坑与覆盖缺口 |
| `13-data-driven-modding-reverse.md` | RON 强类型+闭集 Patch+钩子+从 `L-XX` 转录、Mod 五阶段、避坑与覆盖缺口 |
| `14-multiplayer-networking.md` | 主机排序确定性锁步、快照 cut-over/epoch、状态同步备选、避坑与覆盖缺口 |
| `15-combat-health-items-building.md` | LOD 分层健康/四段伤害管线/个体军团双轨、避坑、WorldBox 内部低置信 |
| `16-social-simulation-narrative.md` | 有向关系边表+可逆特质+LifeEvent+事件账本+编年史+自建 Story Sifting、避坑与覆盖缺口 |
| `17-llm-agent-world-sim.md` | LLM 提案/裁决、双层钳制、DecisionBoundary、LLM 网关、Story Sifting 空白、规模化未测 |
| `18-map-generators-editors.md` | 方形瓦片+粗格气候+步骤表+编辑重算、覆盖层、避坑 |
| `19-rendering-ui-god-tools.md` | 内核零引擎、Bevy 0.20.1、像素相机/分块瓦片、神力命令化、截图/演出诚实性 |
| `20-engineering-pitfalls-community.md`（+ `.appendix.md`，全文通读） | 主依据：C1–C14 共识、冲突 1–9、P1–P9 模板、48+12 条红宝书、92 条核验锚点、MUST/SHOULD/NICE、里程碑门禁、风险清单 R-01…R-14、附录 A–E |

> 另参考各专题的 Agent Note（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-01…20-*.md`）的主题口径；本册未逐篇通读，仅以主文/附录为准。

### 蓝图研究与证据（`synthesis/blueprint/`）

- `research-prior-lessons.md`（§1 时间线、§2 `L-01…L-18` 全读、§3 `K-01…K-16` 全读、§4 数字审计、§6 `PL-01…PL-25` 全读、§7 `DR-01…DR-08`）；`research-prior-lessons-SUMMARY.md`。
- `00-baseline-review.md`（`C-01…C-27`、`GAP-01…GAP-24`、§6.3 审校流程）；`00-baseline-review-SUMMARY.md`。
- `evidence-ledger.md`（v1.2；EV-01…EV-30、7 列格式、六档戳；**EV-P01…P35 已合入 §7.2**）；`evidence-ledger-SUMMARY.md`。
- `PERF_BUDGET.md`（v1.1；§1 口径、§2.1 实测表 EV-P01…P35、§2.2 未出原型、§2.3 十条结论、§2.4 EV-P 登记行、§4/§5 修订与缺口；**§3.3 旧九行/2b 0.5–0.6 单列/总 4.5–4.6/路径 ≤0.50 已被 R0 C-04/§4.2.1 取代，仅作 deprecated 历史对照**）；`PERF_BUDGET-SUMMARY.md`。
- `CONTRACTS-R0.md` v0.3.1（2026-12-18，本册契约/预算唯一权威）：§0 使用总则与 `〔R0:…〕` 引用语法；§1 C-01 每格注册表（12 字段含 `resource`、`state[7:4]=stage`、`EcoDynamic` 2B+可选第 3 字节、`ElemChunk` `kind/aux/temp_cx10`+瞬态 `moved` 无 `present`、INV-01…09）；§2 C-02 8 阶段（+`Publish` I/O 子步）/`SystemId` 全表 0x0001–0x0094/`freq.ron`/4096 桶时间轮/HASH-01；§3 C-03 13 active + `wb_script` 保留名/CRATE-15 禁边/TYPE-01..35/ID-01..06/SAVE-00..22 + footer/BEVY-01/ENV-01；§4 C-04 常规/峰值两列预算（1024² 2.32/4.00 ms）、§4.2.1 GAP-P17 关闭、§4.2.3 DEG-01..07、§4.6 GATE-01…15；§5 引用映射与变更流程。
- `prototype-results.md`（sim-core 硬件/口径/结果表/结论/[待验证]）；`prototype-results-SUMMARY.md`。
- `DEMO_VALIDATION_PLAN.md`（§0.1–0.4、§1.1–1.4、§2.0–2.7、§4.1–4.6、§5.1–5.6、§6.1–6.3、§7.1–7.2、§8.1–8.6）。
- `ext-research-worldsim-projects.md` / `ext-research-worldsim-projects-SUMMARY.md`（§2.3 扩展项目表：Sandboxels/OpenFront/The Bibites/Songs of Syx/DF/Noita/Sovereign/Aevum/sim-rs/WorldBox 拆解/PoliticalWorld 等）。
- `CONFLICT_ADJUDICATION.md`（A-01…A-03、B 组 DR-01…DR-08、C-01…C-04、D-01…D-10、I-01）；`SHARED_CONTEXT.md`（§1–§8）；`TERMINOLOGY_GLOSSARY.md`（T01–T158、K1/K2 禁止词对）；`INBOX.md`（theme-13/theme-08/perf-budget 等条目）；`synthesis/MASTER_OUTLINE.md`（分册 07 大纲）。
- `workspace/manifest.json`（43 目标元数据：tier、category、语言、规模）。

### 43 份项目摘要与报告（`reports/<id>/`）

- `SUMMARY.md` 43 份全部读取：`01-ashfolk`、`02-gaia-maker`、`03-worlds`、`04-songs-of-foss`、`05-stella-dei`、`06-rim-rs`、`07-keeperrl`、`08-dwarfcorp`、`09-goblin-camp`、`10-project-porcupine`、`11-porcupine-fork`、`12-mindustry`、`13-widelands`、`14-space-station-14`、`15-ss14-docs`、`16-veloren`、`17-project-alice`、`18-cataclysm-dda`、`19-citybound`、`20-powder-toy`、`21-sandspiel`、`22-sands-of-rust`、`23-thrive`、`24-alien`、`25-fantasy-map-generator`、`26-worldengine`、`27-neighborly`、`28-cultivation-world-sim`、`29-phos`、`30-worldbox-llm`、`31-neomodloader`、`32-worldbox-mcp`、`33-zhulu-rebuild`、`34-worldbox-multiplayer`、`35-dfhack`、`36-df-structures`、`37-procgen-links`、`w01-gleba-itch`、`w02-stella-dei-itch`、`w03-keeperrl-wiki`、`w04-widelands-site`、`w05-ss14-docs-site`、`w06-modloader-wiki`。
- 回查/深读的 `REPORT.md` 以专题 20 已列 22 份为主（13/14/23/18/07/19/08/10/11/29/30/31/33/34/32/36/27/28/01/02/04/05/06/12/17/20）；本册通过专题 20 与各专题转引，不声称逐行回读全部 REPORT。
- 扩展项目：`repos/ext-worldsim/{sandboxels,openfront}` 与 `web_refs/ext-worldsim/`（经 `ext-research-worldsim-projects.md` 转引）。

### 只读草案（`从零开始的全新worldbox文档大全（也是最初的草案）/`）

- `14-测试与验证策略.md`（测试分层/因果成对/守恒/种子/回放/截图/故障注入/覆盖/CI/DoD）；
- `15-经验教训清单.md`（`L01–L36` 规则层、复盘记录状态）；
- `16-里程碑路线图.md`（M0–M14 开发里程碑与依赖顺序）；
- 校核用的 `02-技术栈与架构.md`、`03-世界生成与地形.md`、`04-气候与生态.md`、`13-性能工程与基准.md` 的冲突/旧数字由 `00-baseline-review.md` / `PERF_BUDGET.md` 转引。

### 本册 Agent Note 草稿（待主进程晋升）

- `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-07-layered-verify-gate.md`
- `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-07-redbook-and-project-matrix.md`

### 关键证据锚点（本册引用 ≥40 条，均为专题 20 已核验或术语表/SUMMARY 关键路径；格式 `project_id:path:line`）

| # | 锚点 | 本册用途（红宝书/章节） |
|---:|---|---|
| 1 | `13-widelands:src/commands/cmd_queue.h:28-46` | 时间轮命令队列；P-01/§1.3 |
| 2 | `13-widelands:src/logic/game.cc:883-886` | 自动保存依赖 fps；P-08/C-03 |
| 3 | `13-widelands:regression_test.py:178-181` | 无头回归；E-3/MUST-02/SHOULD-01 |
| 4 | `13-widelands:README.md:169-175` | AI 政策；§1.9.4/SHOULD-07 |
| 5 | `14-space-station-14:Content.YAMLLinter/Program.cs:81-92` | 内容 Linter；D-01/MUST-05 |
| 6 | `14-space-station-14:.github/workflows/build-test-debug.yml:53-61` | CI 集成测试；§1.8 |
| 7 | `14-space-station-14:README.md:35-39` | AI 贡献声明；§1.9.4 |
| 8 | `14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:162-222` | 固定步长累加器；§1.6 |
| 9 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117-124` | 热路径分配；P-02 |
| 10 | `14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:290-294` | 每 tick 全量查询；P-01 |
| 11 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698-2705` | 字典枚举查询；A-01 |
| 12 | `23-thrive:doc/testing.md:12-21` | 双测试栈；§1.5 |
| 13 | `23-thrive:src/general/base_stage/WorldSimulation.cs:358-367` | 更新期禁创建实体；A-02 |
| 14 | `23-thrive:src/auto-evo/AutoEvoRun.cs:57-60` | Auto-Evo 非确定；C-09 |
| 15 | `23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69` | 显式种子仍不确定；C-09/§5.6 |
| 16 | `18-cataclysm-dda:src/flexbuffer_json.cpp:249-262` | 未读字段报告；D-04/MUST-05 |
| 17 | `18-cataclysm-dda:src/player_activity.h:54-73` | 废弃成员双轨；A-06 |
| 18 | `07-keeperrl:check_serial.sh:1-20` | 弱序列化门禁；ENG-01 |
| 19 | `07-keeperrl:test.cpp:59-82` | 注释掉的测试；ENG-01/ENG-05 |
| 20 | `07-keeperrl:util.h:888` / `07-keeperrl:main.cpp:354` | 全局 Random/time 播种；C-09/A-04 |
| 21 | `19-citybound:cb_server/main.rs:36-50` | 单线程回调主循环；§5.1 |
| 22 | `19-citybound:cb_util/src/random.rs:42-44` | `thread_rng` 破坏稳定 ID；C-09 |
| 23 | `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232` | 空 catch；ENG-02 |
| 24 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71` | `ElapsedGameTime.Milliseconds`；C-03/P-08 |
| 25 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255` | `ToJson` 只写首键；C-05/D-02 |
| 26 | `10-project-porcupine:Assets/Scripts/State/NeedState.cs:19-35` | 需求死分支；C-02 |
| 27 | `11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208` | 同源缺陷延续；C-05/§5.2 |
| 28 | `11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160` | 恒真重建条件；C-08 |
| 29 | `11-porcupine-fork:Assets/Scripts/Models/Prototypes/PrototypeManager.cs:135-143` | 原型刷新守卫；C-05 |
| 30 | `29-phos:backend/app/services/ai_service.py:866-870` | 枚举契约漂移；C-06/LLM-03 |
| 31 | `29-phos:backend/app/services/game_engine.py:852-856` | `at_war_with` 无写入入口；§5.4 |
| 32 | `30-worldbox-llm:server.js:288-295` | 共享 Key/无鉴权；LLM-02 |
| 33 | `30-worldbox-llm:server.js:333-344` | 内容/格式双 System 隔离；§5.4 |
| 34 | `31-neomodloader:services/InstalledMod.cs:80-84` | 不能卸载；A-07/SHOULD-05 |
| 35 | `31-neomodloader:api/ModFeatureManager.cs:80-90` | 特征 DAG；SHOULD-05 |
| 36 | `33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70` | 补丁登记表；A-07/SHOULD-05 |
| 37 | `33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16` | 字符串类型名补丁空枪；A-07/§5.2 |
| 38 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70` | 分区快照/原子写；MUST-04 |
| 39 | `33-zhulu-rebuild:Tests/TestRunner.cs:38-50` | 零依赖测试运行器；E-3/MUST-02 |
| 40 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-159` | 周期快照禁用；MUST-02 |
| 41 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2320` | 全量 JSON 打满通道；P-05/MUST-02 |
| 42 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:618-625` / `:687-702` | Follower 逐写入口拦截；MUST-01 |
| 43 | `34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-340` | 服务端不校验载荷；MUST-03 |
| 44 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40` | deadline 非看门狗；ENG-02/NICE-03 |
| 45 | `32-worldbox-mcp:docs/game-api-notes.md:326-336` | 依赖事故/DLL 不加载；ENG-03/ENG-09 |
| 46 | `36-df-structures:.github/workflows/check-type-sizes.yml:1-15` | 尺寸 CI；§1.8 |
| 47 | `27-neighborly:src/neighborly/defs/defaults.py:758-762` | `requirements=[]` 硬编码；C-02 |
| 48 | `27-neighborly:src/neighborly/helpers/relationship.py:204-208` | `remove_social_rule` 误调 `add_rule`；C-07 |
| 49 | `28-cultivation-world-sim:src/utils/llm/client.py:281-292` | LLM 并发信号量/网关；LLM-02 |
| 50 | `28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-14` | 空壳相位；C-02/§5.4 |
| 51 | `01-ashfolk:docs/plan.md:67-68` | 帧字段三处同步；A-02/A-05 |
| 52 | `01-ashfolk:docs/plan.md:685-694` | 无按版本存档迁移（治理选择）；D-08/§1.6 |
| 53 | `01-ashfolk:src/generation/generation-fingerprint.ts:45-60` | 生成指纹；D-07 |
| 54 | `02-gaia-maker:.github/workflows/ci.yml:20-28` | CI 0 测试；ENG-01 |
| 55 | `02-gaia-maker:src/planet/misc.rs:118-121` | `ConstantDist` 上下界相同；C-01/§1.8 lint |
| 56 | `04-songs-of-foss:sote/libsote/libsote.lua:125-140` | 固定地址 VirtualAlloc；§3.1.7/§5.6 |
| 57 | `05-stella-dei:src/simulation/planet.zig:466-472` | 并行写竞争被合理化/模拟嵌 GL；A-02/ART-05 |
| 58 | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14` | 模拟 crate 零 Bevy；E-2/§1.3 |
| 59 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10` | `DefId` 存表下标；D-03 |
| 60 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100` | 指纹只含 defName；D-04/D-07 |
| 61 | `09-goblin-camp:Source/Entity/NPC.cpp:655-662` | 上帝类/千行状态机；A-03 |
| 62 | `09-goblin-camp:Source/Util/Game.cpp:1-3` | 3004 行主文件；A-03 |
| 63 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60` | revision 迁移；MUST-04/§3.1.5 |
| 64 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:184-188` | legacy mess；A-06 |
| 65 | `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131` | 跨线程无锁读；P-06 |
| 66 | `16-veloren:rtsim/src/data/mod.rs:35-40` | rtsim 版本硬清空；D-08/§5.6 |
| 67 | `17-project-alice:tests/determinism_tests.cpp:95-119` | 双实例逐 tick 对拍；MUST-03 |
| 68 | `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-25` | 快照差分；§1.6 |
| 69 | `20-powder-toy:src/common/tpt-rand.cpp:10-24` | RNG 入快照；C-09 |
| 70 | `20-powder-toy:src/simulation/Simulation.cpp:692-702`（调用点 3132–3136） | 热路径 `new char[235KB]`；P-02 |
| 71 | `24-alien:source/Engine/Impl/GarbageCollectorKernelsService.cu:25-32` | 每 tick 同步 GC 读回；§6 Q-05 |
| 72 | `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:112-130` | 主机 rand 不可复现；C-09 |
| 73 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:30-34` | 全局替换 `Math.random`；C-09/§3.1.4 |
| 74 | `26-worldengine:worldengine/simulations/precipitation.py:31-45` | 降水无雨影（README 超卖）；D-05/ENG-08 |
| 75 | `35-dfhack:library/LuaTools.cpp:506-512` | 文档 256 实际 16384；D-05/ENG-08 |
| 76 | `35-dfhack:library/modules/EventManager.cpp:1304-1308` | `find` 未比 `npos`；C-08 |
| 77 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2280` | 事件消息不入档；C-10/§5.3 |
| 78 | `21-sandspiel:crate/src/lib.rs:28-36` | 4 B Cell 全状态；§3.1.1 |
| 79 | `22-sands-of-rust:src/rules.rs:14-61` | BCA 规则/对称镜像；§3.1.1 |
| 80 | `28-cultivation-world-sim:src/classes/core/avatar/action_mixin.py:74-90` | `commit_next_plan` 二次 `can_start` 校验；LLM-01/§5.4 |

> 统计：本册正文引用的项目锚点超过 80 处（上表 79 行去重后），其中 60+ 为专题 20 已回读核验的锚点；`[报告]` 标记条目仅作旁证。非项目来源的唯一数字来源为 `PERF_BUDGET.md` §2.1 的 `EV-P01…EV-P35`（`prototype-results.md`，`【原型实测·开发机】`）与前作 `evidence-ledger.md`（`EV-05` 等，历史对照）。

---

**本册结束。** 读者若只带走五句话：① 先建 `verify` 与 `DetL1`（旧称 L1）确定性，再谈玩法；② 43 个项目是“选型证据库”，不是“读完清单”，按桶与矩阵读；③ 66 条 RB 红宝书是评审的负向清单，每条都有锚点与门禁；④ 前作与失败项目的死因都已被翻译成 M0–M6 门禁，未过门不得进入下一步；⑤ 所有数字只认 `evidence-ledger.md` / `PERF_BUDGET.md`，所有结论先问“这是代码事实、报告转引，还是未运行的推断”。

> 修订记录（2026-12-18，final-signoff 机械同步）：render-demo EV-P17–P24、script-bench EV-P25–P28 状态更新为已实测登记（`[原型未迁移]`）；`HASH` 区分 `StateHash`（50 tick）/`world_hash`（400 tick 或 `HashCadence`）；Q-09 标题/内容按 M-01 同步（300–500 物种、20k–50k 可求值规则）；`DetL1–3` 别名注；版本引用统一 R0 v0.3.1 / PB v1.1 / ledger v1.2（EV-P01…P35）。
