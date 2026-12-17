# 第 04 册：宏观模拟：文明、经济、生态演化与叙事

> 分册定位：把「个体/家庭 → 聚落 → 政权 → 世界史」这条宏观链路写成可开工的教材——文明与政治、T0→T3 分层经济、三层生态与 Auto-Evo-lite、有向关系与人生事件、append-only 编年史、自建 Story Sifting，以及 LLM 作为可选外挂的边界与契约。主要来源：专题 08/09/10/16/17（全文通读），相关专题 02/06/07，蓝图研究 `research-humans-labor-civ-economy.md`、`research-worldgen-climate-gridphysics.md`（生态/群系）、`research-weather-disaster-powers.md`（灾害反馈）、`research-multiplayer-mod-llm.md`（LLM 节）、`research-content-creature-rules.md`（生物/生态交互节），实测 `prototype-results.md` 与 `PERF_BUDGET.md`，草案 04/06/07/08 章（只读）。
>
> 一致性声明（R0 v0.3.1 对齐修订版）：本册全部结论以 `synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1（2026-12-18，M-09 批量裁决勘误）** 为字段 / `SystemId` / 阶段 / 分频 / crate / 存档段号 / 预算的唯一权威，行内引用写 `〔R0:…〕`（引用语法见 `〔R0:C-02/…〕` 等行号）；`DECISIONS-BASELINE.md` §4 仅为索引。其余与 `CONFLICT_ADJUDICATION.md` 的 A-01…A-03、B 组、C-01/C-04、D-01…D-10、§E（I-01 B adopted / C-lite·D deferred；I-02 B0 adopted / B1·C deferred / D rejected；I-03 B 分阶段 adopted）、§F（F-01…F-12、R0-DEC-01…13）及 `SHARED_CONTEXT.md` §5–§9（M-01…M-06）一致。凡与草案 08 章或旧 PB §3.3 冲突处只写“修订建议”，不改写其他文档；未关闭的开放项集中在 §10 与附录 E。
>
> 状态戳约定：前作数字沿用六档强制戳（DR-04）；原型数字一律带 `【原型实测·sim-core 2026-12-17】` 或引 `PERF_BUDGET.md` 的 EV-P 编号；未实测的预算、事件率与耗时写 `[推断]`/`[待验证]`。锚点格式 `project_id:path:line`；草案锚点写 `草案:08-文明经济与政权.md:行号`。术语按 `TERMINOLOGY_GLOSSARY.md`（T101 人生事件、T102 事件史/编年史、T103 故事筛选、T107 市场、T111 自动演化、T116 政体、T117 文化/宗教/语言、T119 扩张内核、T147–T157 LLM 词族）。

## 本册导读

宏观模拟要回答十个问题，本册逐节给出结论、接口、伪代码、参数表、预算与验收项：

1. **分层与口径**：宏观四层（个体/家庭 → 聚落 → 政权 → 世界史）各由谁持有事实、哪些是派生、挂在什么周期、预算多少？（§1）
2. **疆域**：181 桶整数距离场怎么算、怎么局部重算、`owner` 与 `settlement_owner` 如何分开、省份/文化/宗教层怎么派生？（§2.3、§2.7）
3. **政权**：成立六条件 → 忠诚/密谋 → 稳定度惯性 → 继承 → 归档，哪些字段必须有唯一写入口？（§2.4）
4. **外交与战争**：连续 `i16` 意见 + `OpinionDelta` 日志 + `Treaty` 如何可解释？战争如何落到真实 `PersonId`、真实粮、唯一 `kill`？（§2.5–§2.6）
5. **命名**：`Meaning → NameBase` 两步法、盐值重抽与编号兜底；为什么命名必须走独立随机流？（§2.8）
6. **经济**：T0 库存池 → T1 聚落市场 → T2 贸易路线与 Coin → T3 税—国库—稳定度，每层的数据结构、周期顺序与不变量？（§3）
7. **生态**：物种目录 + 表型变异 / 植被功能型 + NPP 慢层 / 离屏 Auto-Evo-lite 三层如何分账？确定性怎么保证？（§4）
8. **社会叙事**：有向关系边、LifeEvent 加权抽签、事件账本、分层编年史、观察者投影？（§5）
9. **故事筛选**：全项目零实现的 Story Sifting 如何用模式 DSL + salience + 模板/LLM 只读事件 ID 自建？（§6）
10. **LLM 外挂**：默认关闭、模板兜底、录制回放、不进 `world_hash`——具体契约、网关、预算与熔断？（§7）

**不同读者的最短路径**：P1 内核实现者读 §1.2–§1.5 → §2.1–§2.4 → §3.1–§3.3 → §4.2–§4.4 → §5.2–§5.5；经济/文明系统实现者读 §2、§3 与附录 A；生态实现者读 §1.4、§4 与专题 02；叙事/AI 项实现者读 §5、§6、§7 与专题 16/17；性能与测试工程师读 §1.6、§8、§9 与附录 C/D；主进程裁决者读 §10、附录 E 与 `synthesis/blueprint/INBOX.md` 的 vol-04 条目。底层生态底座（群系表、NPP、火/水 CA）见第 02 册，个体 AI/寻路/调度见第 03 册，存档/回放/Mod 见第 06 册。

## 执行摘要（≤800 字）

本册一句话结论：**文明层以“具名名册 + 派生聚合”为唯一事实，用 181 桶整数距离场划疆域、40/100/400 tick 周期（120 为 `REALM` 内部 3×40 议案节流、4000 为十年维护，非独立 `FreqSpec`）推进、`OpinionDelta` 日志解释外交、append-only 事实流派生编年史；经济按 T0 库存池 → T1 聚落市场（16 商品 `GoodMap`、Q12 定点供需反馈价）→ T2 价差商队与 Coin → T3 税—国库—稳定度 分层落地，不做一般均衡；生态分三层（预设物种目录 + 可遗传表型变异 / 植被功能型 + NPP 慢层 / 仅离屏年度批处理的 Auto-Evo-lite）；社会叙事用“有向关系边 + 考虑式 LifeEvent 加权抽签 + 只追加事件账本 + 分层编年史 + 自建 Story Sifting（模式 DSL + salience + 模板/LLM 只读事件 ID）”；LLM 只是默认关闭、模板兜底、录制回放、不进 `world_hash` 的可选叙事外挂。**

沿用主进程裁决与 R0 v0.3.1：D-05 经济 T0→T3（价格 `speed 0.02`/`smooth 0.0075`、置信度按 R0-DEC-05 折算为 `+410 Q12/经济周期`、运行期必须 tick、Veloren 冻结经济只作开局预热；Alice `NDEBUG` 预模拟实为 release 730 步）；D-07 三层生态与 `derive_seed(world_seed, SystemId, entity, tick, salt: u64)` 固定 `SaltTag` 派生随机（`〔R0:C-02/HASH-01〕`）、群系“后者覆盖”（`priority` 升序、兜底置首、后匹配覆盖前者；M-02）；C-01/C-04 离屏人生事件补冷却/互斥/索引/`parent_event_id`、脚本/LLM 只提案不写状态（`wb_script` 保留不创建；I-01 B）；D-02 `DetL1` 同构建×同平台×同种子×同命令×同线程数逐字节一致（1T vs 8T 亦一致，`〔R0:C-04/GATE-03〕`）；R0 C-04 为唯一预算口径（1024² 默认档 2,000 具名 + 20,000 统计群体、单步 P95 4 ms、常规 2.32/峰值 4.00 ms、8 阶段 + `Publish` I/O 子步、阶段 7 `Cycle` 常规 0.20/峰值 0.30 ms；`〔R0:C-04/TIER-02、STG-SUM、STG-7〕`）。

首要动作（按依赖排序）：① 冻结 `PersonId/SettlementId/RealmId/EventId` 与四张核心表（`Market/RecipeDef`、`SpeciesPrototype/RegionEcology`、`RelEdge/EventRecord/ChronicleEntry`、`TaskSpec/ProposalEnvelope`）；② 落 SDD：`stock_policy.ron / recipe.ron / market.ron / species.ron / eco_events.ron / life_events.ron / story_patterns.ron / narrative_tasks.ron`；③ 先写政权闭环六测试、`opinion_is_explainable`、费用守恒与 `ledger closing == live`；④ 实现 40/120/400 tick 调度表与按 `RealmId` 错峰分帧；⑤ 经济先 T0+T1、生态先“PFT/NPP + 物种目录”、叙事先事件账本 + 模板 + 5 条 sifting 模式；⑥ LLM 外挂放到最后且默认关闭。

本册原列 8 条开放项（§10 O-04-01…08），其中 O-04-01/02/03/04/05/08 已由 R0 v0.2（`〔R0:C-01/W-03〕`、`〔R0:C-02/FREQ、SYS-0060…0077〕`+`〔R0:C-04/STG-7〕`、`〔R0:C-03/SAVE-21/22〕`、`〔R0:C-02/SYS-0089〕`、`〔R0:C-04/TIER-02/04〕`、`〔R0:C-02/SYS-0076〕`）与主进程 F/M 裁决关闭；遗留项（O-04-06/07）与次要项（O-04-09…12）见 §10。

---

## 1. 全局约束：分层、ID、周期、确定性与预算

### 1.1 常量与口径（全部来自主进程裁决，禁止本册另设）

| 常量 | 值 | 说明/来源 |
|---|---|---|
| 格距 / 逻辑刻率 | 1 格 = 4 m；10 tick/s（1×） | DR-05；倍速 = 每真实秒多跑整数刻，不乘 dt |
| 年 / 季 / 月 / 日 | 400 tick = 1 年（`YEAR_LEDGER`, `SYS-0075`）；季 = 100 tick（`SEASON`, `SYS-0074`）；**月 = 40 tick（账期月/经济周期，仅作账期与相位桶，不是季节细分）**；日 = 240 tick（仅相位/日界）；1× = 10 tick/s | DR-05；`DAY_TICKS=240`；〔R0:C-02/§2.1 时间基准、SYS-0074/0075〕；40/120/400 的 120 是 `REALM` 内部 3×40 议案节流计数、4000 是 10×400 十年维护，均非独立 `FreqSpec` 周期（`period` 允许表仅 1/2/3/4/8/10/16/40/50/100/400，`C-02/SYNC`） |
| 十年 | 4000 tick | 编年史裁剪、断代巡检、文化快照（research-humans §4.9） |
| 世界规模三档 + 内容档 | 512² / 1024² / 2048²（压力档 2048²）；内容档 C0 / C1 / C2 | 〔R0:C-04/TIER-01…04〕；本册预算默认 1024²（`C-04/TIER-02`）；数字源 `PERF_BUDGET.md` v1.1 |
| 具名 / 统计群体（压力档：抽象人口） | 512²：500 具名 + 5,000 统计群体；1024²：2,000 + 20,000；2048²：8,000 + 80,000；压力档 2048²：20,000 具名 + 200,000 抽象人口（仅压力档显式标注） | 〔R0:C-04/TIER-01…04〕；默认档 20,000 统一称**统计群体（单位）**（聚合层、无个体名册行）；**抽象人口仅压力档**；O-04-05 已关闭（见 §1.2 术语口径） |
| 单步 P95 / P99 | 512² ≤2/4 ms；1024² ≤4/8 ms；2048² ≤8/16 ms；压力 ≤12/24 ms（尽力） | 〔R0:C-04/TIER-01…04、GATE-09〕；1× 墙钟 100 ms/tick；4 ms 是能在 10×/25× 稳定跑的设计目标，两者不得混写（`C-04/TIME-03`） |
| 阶段 7 `Phase::Cycle` 预算（1024² 默认档） | **常规 0.20 ms / 峰值 0.30 ms**（`BUD-CYC`；旧 PB §3.3 的 0.40 ms 已 deprecated） | 〔R0:C-02/STAGE-07、C-04/STG-7、BUD-CYC〕；本册在 `BUD-CYC` 内的子分配为 `[推断]`（§1.6），不改 R0 数字 |
| 商品数 | `GOOD_COUNT = 16`（首批 8–16，上限 24 与 Veloren 对齐） | 专题 09 P9；`16-veloren:world/src/site/economy/map_types.rs:25-120` |
| 市场数上限（默认档） | ≤200 聚落市场；`Market ≈ 1 KiB` → 0.2 MiB | 专题 09 P9/P10；压力档 2,000 聚落 ≈ 2 MiB |
| 物种 / 规则容量（M-01/M-04） | 档位容量 C0=40 种/≈1,000 规则、C1=150/5,000、C2=300+/10,000（基准 `PB-07a…c`）；里程碑门槛 首批 40 → 二批 ≥120 → 三批 300–500；编译后可求值规则 20,000–50,000（模板×标签展开），C2 基准至少 10k、最终 20k 为达标线；`evolve_from` 权威文件 `assets/species/_lineage.ron`（与 `SpeciesPrototype.evolve_from` 双向校验） | M-01/M-04（`SHARED_CONTEXT.md` §9）；〔R0:C-04/TIER-01…03〕；专题 02 R10、专题 10 共识 6；草案 04 §9 |
| 编年史软上限 | 600 条/政权、2,000 条全局；个人里程碑 ≤12、个人史上限 50 条 | 专题 08 P9、专题 16 P3；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:176-214` |
| 事件账本 | 只追加 `EventRecord`；热段 2 年、温段 20 年、冷段按年 | 专题 16 C16-15/P5 |
| 对照种子 | 135 / 136 / 3271（1024²）；生态/演化金种子另设 `gen0` 基线 | DR-05；仅复现命名，不作验收阈值 |
| 确定性等级 | **`DetL1`（旧称 L1）：同构建×同平台×同种子×同命令×同线程数 → 每 50 tick `StateHash` 逐字节一致（全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`）；1T vs 8T 亦一致（`GATE-03` 子项）**；`DetL2` 跨平台、`DetL3` 全定点仅热点（统一写 `DetL1/DetL2/DetL3`） | D-02；〔R0:C-04/GATE-03〕；`C-02/HASH-01` 硬规则 ①–⑧ |

### 1.2 宏观四层与 ID 总表

**总原则（C1）**：文明层的**事实主体**是“有稳定 ID 的具名个体/家庭”与“有稳定 ID 的聚落/政权/条约/事件”；人口、劳动力、库存汇总、文化/信仰多数、各类面板数字全部是**派生视图**，禁止另存一份可与名册漂移的缓存（`草案:08-文明经济与政权.md:23-50`；专题 08 C1）。本册新增的一切对象都只引用下列 ID，不靠名字/字符串做核心引用（`34-worldbox-multiplayer` 的 `string.GetHashCode()` 非稳定指纹教训、`33-zhulu-rebuild` 名字匹配补丁潜伏一年的教训，见专题 08 避坑 14）。

| 层 | 事实对象（唯一写入点） | 稳定 ID | 派生/只读视图 | 典型周期 |
|---|---|---|---|---|
| L0 个体/家庭（06 章） | `Person`、`Household`、`RelEdge`、`LifeArchive`、`BeliefStore` | `PersonId`、`HouseholdId`、`EdgeIdx` | 需求/心情、人口统计、聚落成员集合 | 感知 2–4 tick；家庭 8 tick；LifeEvent 100/400 tick |
| L1 聚落 | `Settlement`、`Storehouse`（custody）、`Market`、`RecipeState`、`BuildSite` | `SettlementId`、`BuildId`、`JobId` | `derived.members`、`derived.pop`、`derived.stock`、`SettlementPanel` | 库存/派单 16 tick；经济 40 tick；文化扩散 100 tick |
| L2 政权 | `Realm`、`Dynasty`、`Province`、`Treaty`、`War`、`Battle`、`Motion`、`Plot`、`Army`、`Religion` | `RealmId`、`DynastyId`、`ProvinceId`、`TreatyId`、`WarId`、`MotionId`、`FaithId` | 9 档外交显示、稳定度档位、覆盖层（文化/信仰/忠诚/战争）、`RealmPanel` | 议案生成/外交评估 120 tick；年度 400 tick（按 `RealmId % 16` 错相）；十年 4000 tick |
| L3 世界史/叙事 | `EventRecord`（事实流）、`ChronicleEntry`、`StoryThread`、`NarrativeRecord`、`ExternalInput` | `EventId`（`seq` 单调）、`ChronicleId`、`ThreadId`、`NarrativeId` | 编年史时间线、人物页、因果树、sifting 面板 | 事件时写入；sifting 季/按需；LLM 异步（不入 tick） |

> 术语口径（O-04-05 已由主进程关闭）：默认档 20,000 统一称 **统计群体（单位）**（聚合层、无个体名册行、按单位计数；`〔R0:C-04/TIER-02〕`）；**抽象人口（AbstractCitizen）仅压力档 200,000**（`C-04/TIER-04`，HUD 显式标注）；只有 `Named` 具名个体（2,000）持 `PersonId` 名册行、逐人关系边与 LifeEvent。本册不再用“抽象乡民”指代默认档；统计群体不逐人跑 LifeEvent，只写聚落级抽样事件。

### 1.3 归属 crate 与依赖方向（与 D-03/D-09 对齐）

```text
wb_core   (L0: Tick/Handle/PermId/SystemId、splitmix64/PCG32、derive_seed、整数定点、blake3、OrderKey、固定大小容器)
wb_api    (L1: 纯类型契约 FrameDelta/ViewSource/WorldView/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/
           OverlayLayer/Tool/Pickable/DebugPanel/Observation/Intent/Command/CommandBatch/StateHash/
           SnapshotSource/HookHost/SaveSectionProvider…；Fact/NarrativeRecord 归 12/22 章 owner，不在此另立同名类型)
wb_data   (L1: 原型库 stock_policy / recipe / species / biomes / life_events / story_patterns / narrative_tasks /
           freq.ron / weights.ron…；I-02 B0 权重表；I-03 P0/P1；名称冻结 wb_data，不采用 wb_content)
wb_path   (L2: A*/流场/CSR 空间桶/PathQueue/PassGrid；不依赖 wb_world)
wb_world  (L2: TerrainBase/ChunkHot/EcoDynamic/ElemChunk/TerritoryChunk/WorldMap::edit/rehydro/ClimateGrid；只依赖 core/api/data)
wb_mod    (L2: 可选；Mod overlay/patch/mod_data/SystemId 分配)
wb_render (L2: 可选；只依赖 wb_core + wb_api + bevy_*=0.20.1；UI 在 wb_render::ui，非独立 crate)
wb_sim    (L3: 8 阶段 + Publish 子步；内部 civ/econ/eco/social/history 模块；不依赖 bevy/wb_save/wb_net/wb_narrative)
wb_save   (L3: 段 0–22 编解码/校验/迁移；不依赖 wb_sim 实现，经 wb_api::SaveSectionProvider 取段)
wb_net    (L3: 可选；锁步/快照/Epoch；不被 wb_sim 依赖)
wb_narrative (L3: 可选 feature=narrative 默认关闭；依赖 wb_core + wb_api + wb_save（仅段 21/22 类型）；不依赖 wb_sim)
wb_app / wb_headless (L4: 装配/视图/无头 CLI；依赖不含 wb_script)
（保留名 wb_script：I-01 裁决 B——保留名、不创建、不公开 ABI、不在依赖图内；仅 wb_api 端口预留 Observation/Intent/HookHost/H01–H19）
```

- **crate 口径**：**13 个 active + 1 个保留名**（`〔R0:C-03/CRATE-01…14〕`；active＝CRATE-01..05、07..14；CRATE-06 `wb_script` 保留不创建；`GATE-02`）。`wb_sim` 不依赖 `wb_narrative`；叙事只能经 `wb_api` 的 `NarrativeRecord/ProposalEnvelope` 与模拟交互（专题 17 行动项；`research-multiplayer-mod-llm.md` §4.3；`C-03/CRATE-09`）。`wb_narrative` 只依赖 `wb_core + wb_api + wb_save`（仅段 21/22 类型；`C-03/CRATE-12`）。
- **I-01 / I-02 / I-03 状态（回填）**：I-01 **B adopted**（数据 DSL `RuleDef` + Mod 数据 overlay + `wb_api` 端口预留；C-lite 沙箱脚本 deferred、D 后置；不建 `wb_script`）；I-02 **B0 adopted**（离线调参 → 可读 RON 权重/参数表 `weights.ron`，归 `wb_data`；运行时纯 Rust 确定性求值并可输出“理由”；B1/C deferred、D rejected；无新 crate）——本册 LifeEvent 考虑项权重、价格/税/稳定度系数均按 B0 落为数据表；I-03 **B 分阶段 adopted**（`wb_data` 不改名；P0 Rust 类型 SSOT＋RON＋校验＋稳定内容 ID＋`content_hash` 分层＋闭集 Patch；P1 含 `mod_data`/H01–H19；P2/P3 后置）（`〔R0:§3.1.1〕`、`C-03/CRATE-03/06`；`CONFLICT_ADJUDICATION.md` §E）。
- 所有“默认关闭”的能力（Auto-Evo 代际演化 `EVO`、LLM 叙事 `NARRATIVE`、宗教机构 `FAITH` 可选扩展、省份、王朝模板）均为**配置开关 + 数据表空集**即可完全关闭，不改变已冻结的 `world_hash` 语义（关闭时不产生对应字段/段；`〔R0:C-02/SYS-0076/0084〕`）。

### 1.4 周期、相位与错峰总表（本册唯一调度口径）

统一挂在 `wb_sim` 的 **8 阶段 + `Publish` I/O 子步**固定管线上（〔R0:C-02/STAGE-01…08、STAGE-IO〕；不写“9 阶段”）：1 `Phase::Command` → 2 `Phase::Environment`（2a 火/水/天气/灾害/气候/植被/生态地表；2b 元素与粗格空气/热场）→ 3 `Phase::Perception` → 4 `Phase::Planning` → 5 `Phase::Adjudicate` → 6 `Phase::Move`（移动/保管/战斗/Deferred）→ 7 `Phase::Cycle` → 8 `Phase::Event`；末尾 `Publish` 为 I/O 子步（`C-02/STAGE-IO`，不是第 9 个模拟阶段）。**慢系统只在周期点执行；周期必须来自 `FREQ_TABLE`/`due()`（`C-02/FREQ`），禁止在代码散落 `if tick % n == 0`；错峰由 `Stagger::IdMod`（稳定 ID）或 `Stagger::Hash(盐)` 推导，绝不用运行时随机或相机决定（C-03/D-02；`C-02/HASH-01`）。**

| 周期（tick） | 系统（`SystemId`，R0 §2.2） | 阶段 / 错峰 | 预算键（R0 §4.3） | 来源/说明 |
|---:|---|---|---|---|
| 1 | 移动/保管/战斗（`MOVE` 0x0050、`CUSTODY` 0x0051、`COMBAT` 0x0052、`JOB_EXEC` 0x0053）、火/水/元素（`FIRE` 0x0010、`WATER` 0x0011、`ELEM` 0x0012）；阶段 1 `Command` 收割叙事输入与时间轮 `pop_due` | 阶段 6 `Move` / 阶段 2 `Environment`；活跃块 | `BUD-MOVE` 0.25/0.40；`BUD-ENV-A/B` | 草案 08 §2 截止点：阶段 6 结束前落仓的货计入本周期；〔R0:C-02/SYS-0050…0053、0010/0011/0012〕 |
| 2–4 | 感知（`PERCEPTION` 0x0020，三档 2/3/4）、投递（`COMMUNICATION` 0x0021，4） | 阶段 3 `Perception`；`Hash` | `BUD-PER` 0.40/0.70 | 〔R0:C-02/SYS-0020/0021、C-04/STG-3〕 |
| 1–4 | 规划/寻路（`PLANNING` 0x0030、`STEER` 0x0031、`PATH` 0x0032、`HTN` 0x0033、`JOB_CLAIM` 0x0034、`PATH_TIE` 0x008E） | 阶段 4 `Planning`；`Hash`/`IdMod` | `BUD-PLAN` 常规 0.50 / 峰值 0.80（4u 0.20/0.30＋4p 0.30/0.50）；**PathQueue 1.0 ms 为峰值上限/硬守卫（`GATE-08`）** | 〔R0:C-02/SYS-0030…0034、008E；C-04/STG-4/4U/4P〕 |
| 4/8 | 需求（`NEEDS` 0x0063，4）、家庭（`FAMILY` 0x0064，8）、情绪（`MOOD` 0x0093，8） | 阶段 7 `Cycle`；`IdMod(household_id/person_id)` | `BUD-CYC` | 〔R0:C-02/SYS-0063/0064/0093〕 |
| 10 | 植被再生（`VEGETATION` 0x0061）、采食衰减（`GRAZE` 0x0062）、流言（`RUMOR` 0x008F）、离屏（`RTSIM` 0x0072） | 阶段 7 / 2a；`IdMod(活跃块)`/`Hash` | `BUD-CYC` / `BUD-ENV-A` | 〔R0:C-02/SYS-0061/0062/008F/0072〕 |
| 16 | 聚落库存/工单采样（`SETTLEMENT` 0x0065、`JOB_CYCLE` 0x0066、`TRADE` 0x0067、`TERRITORY` 0x006C） | 阶段 7 `Cycle`；`IdMod(settlement_id)` | `BUD-CYC` | 草案 07；`09-goblin-camp` 1 Hz 派单的确定性化；〔R0:C-02/SYS-0065/0066/0067/006C〕 |
| **40（=1 账期月）** | **经济周期**（`ECONOMY` 0x0068）：口粮/补货/价格/出清/饥荒/救济；税（`TAX` 0x0071）；政权/外交/战争评估（`REALM` 0x0069、`DIPLOMACY` 0x006A、`WAR` 0x006B、`TREATY` 0x006F、`REALM_JOIN` 0x0070）；文化/信仰扩散（`CULTURE` 0x006D、`FAITH` 0x006E——信仰结算 owner＝21 章 `FAITH`）；关系边（`RELATION` 0x0092）；火种（`IGNITE` 0x008C）、`DOOM` 0x0091；战报轮次 20 tick 在阶段 6 `COMBAT` | 阶段 7 `Cycle`；`IdMod(settlement_id/realm_id/faith_id)`；**议案新建节流 120 tick = 3×40，是 `REALM` 内部计数（非独立 `FreqSpec`）** | **`BUD-CYC` 常规 0.20 / 峰值 0.30 ms**（本册子分配见 §1.6） | 草案 08 §2；专题 08 C11；专题 09 共识 10；〔R0:C-02/SYS-0067…0071、006D…0070、0092、008C、0091；C-04/STG-7〕 |
| **100** | 季（`SEASON` 0x0074，全局 phase=0）：LifeEvent 抽签（`LIFE_EVENT` 0x0073，内部按 `person_id % 4` 分摊到季内相位）、迁徙（`MIGRATION` 0x0077）；生态演替/承载量缓存/生态事件（`ECOLOGY` 0x0060 周期 4、`VEGETATION`/`GRAZE` 10，演替按 100 tick 季）；`CLIMATE` 0x0017（阶段 2，100） | 阶段 7 `Cycle` / 阶段 2；`None`（全局）/`Hash(聚落)` | 并入 `BUD-CYC` 子分配 | 专题 16 C16-10/P1；专题 02 §3.6；〔R0:C-02/SYS-0060/0061/0062/0073/0074/0077、0017〕 |
| **400** | 年（`YEAR_LEDGER` 0x0075，全局 phase=0）：税收/国库/预算、继承/成年、稳定度（合法性）复核、科技结算、编年史年条、LOD 重评；`EVO` 0x0076（可选，默认关，周期 400=1 年） | 阶段 7 `Cycle`；年度任务内部按 `realm_id % 16` 错相分摊 | 并入 `BUD-CYC`；`EVO` 启用时计入 `BUD-CYC` 并以固定工作量分片 | 专题 08 M4/P11；〔R0:C-02/SYS-0075/0076、C-04/BUD-CYC〕；`reports/33-zhulu-rebuild/REPORT.md:141-155` |
| **4000** | 十年维护：编年史裁剪、家系断代巡检、文化聚合快照、存档体检、物种灭绝墓碑归档 | `YEAR_LEDGER` 内部十年计数或时间轮 `ScheduledOp`（`C-02/WHEEL-01` 4096 桶＋溢出表，阶段 1 `pop_due`）；非独立 `FreqSpec` | 分帧；<2 ms/十年（目标 `bench_chronicle_compact`） | 专题 08 P9；专题 16 P3；〔R0:C-02/WHEEL-01〕 |
| 事件驱动 | 命名（`NAMING` 0x0083）、叙事（`NARRATIVE` 0x0084，只经 `Command`/裁决）、故事筛选（`STORY_SIFT` 0x0089，事件驱动 + 可选 400，只读事件账本）、存档（`SAVE` 0x0087）、诊断（`DIAGNOSTIC` 0x008A） | 阶段 8 `Phase::Event`（只读/外部提案） | `BUD-EVT` 0.10/0.15；`BUD-VIEW` | 〔R0:C-02/SYS-0083/0084/0089/0087/008A〕 |
| 非 tick | 世界生成（`WORLDGEN` 0x0001）、内容生成（`CONTENT_GEN` 0x0090）、统计（`STATS` 0x0085，25 帧仅视图） | — | `BUD-GEN` / `BUD-VIEW` | 〔R0:C-02/SYS-0001/0090/0085〕 |
| 自适应（1–50 年） | 远区聚落只读摘要刷新（仅 2048² 压力档/离线预演） | 事件排程（`ScheduledOp`） | 不默认启用 | 借鉴 `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2300`（本作不做每格 `CellGroup`） |
| 后台 I/O（不占模拟 tick） | LLM 网络/解析/录制（`wb_narrative` 独立线程）；存档压缩/磁盘 I/O | 独立线程/channel；`wb_sim` 只在阶段 1 `Phase::Command` 收割 `ProposalEnvelope` | 模拟线程不等待；读档峰值另计 | 专题 17 共识 5；〔R0:C-02/SYS-0084、C-03/CRATE-12〕 |

> **口径说明**：① 上表周期/阶段全部来自 R0 v0.3.1 `C-02/SYS-*` 与 `freq.ron`；`period` 允许表仅 1/2/3/4/8/10/16/40/50/100/400（`C-02/SYNC`），120 与 4000 是内部计数/时间轮维护，**不得**自建 `FreqSpec`。② 错峰不是跳帧：周期任务到期必做；若因预算被推迟必须写 `deferred` 计数并在下一 tick 续跑（`C-04/DEG-*`、`C-04 §4.7`）。③ 时间轮固定 **4096 桶**（覆盖 10.24 年）＋溢出表，到期在阶段 1 `pop_due` 取出，`ScheduledOp` 随段 16C 入档/重建（`C-02/WHEEL-01`、`C-03/SAVE-16`）。④ `16-veloren` `(seed+tick)%10`+累计 dt 是跳帧范式，本作慢层不做跳帧；个体 AI LOD 见第 03 册。

### 1.5 确定性约定：随机流、排序与可重放

- **派生随机唯一入口**（〔R0:C-02/HASH-01〕；D-07）：`derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64` 与 `stream(seed, sys, entity, tick, salt) -> Rng`（全部整数、禁止 `f32/f64`）。**`salt` 是固定 `SaltTag` 常量（u64），不是计数器**；同一调用点多次抽样由 `Rng` 内部顺序推进；`entity` 用永久稳定 ID（`PermId`），批次/全局动作用 0；`tick` 显式传当前 tick；`seed` 为入档 `world_seed`（`C-03/SAVE-05` `clock_rng_root`，无 salt 计数器）。本册用到的 `SystemId` 一律取 R0 §2.2 常量名：`ECONOMY 0x0068`、`TRADE 0x0067`、`SETTLEMENT 0x0065`、`JOB_EXEC 0x0053`、`REALM 0x0069`、`DIPLOMACY 0x006A`、`WAR 0x006B`、`TREATY 0x006F`、`TERRITORY 0x006C`、`CULTURE 0x006D`、`FAITH 0x006E`、`TAX 0x0071`、`LIFE_EVENT 0x0073`、`RELATION 0x0092`、`MOOD 0x0093`、`SEASON 0x0074`、`YEAR_LEDGER 0x0075`、`EVO 0x0076`、`MIGRATION 0x0077`、`ECOLOGY 0x0060`、`VEGETATION 0x0061`、`GRAZE 0x0062`、`RUMOR 0x008F`、`COMBAT 0x0052`、`CHRONICLE 0x0082`、`NAMING 0x0083`、`NARRATIVE 0x0084`、`STORY_SIFT 0x0089`、`EVENT 0x0080`、`FACT_ARCHIVE 0x0081`、`HASH 0x0086`、`WIND 0x008B`、`IGNITE 0x008C`。**旧 `BATTLE` 已拆为 `COMBAT`（0x0052，阶段 6）+ `WAR`（0x006B，阶段 7），不再存在单号**；别名映射见 `C-02/ALIAS`。新增用途只能取 R0 未用号并走 `CONTRACT-CHANGE`，禁止自造名（防“加一行随机调用改变后续全部结果”，`25-fantasy-map-generator` 全局 `Math.random` 赋值是反例）。
- **跨实体对称只掷一次骰**：`(a,b)` 的互动/贸易/传播用 `entity = min(a,b)` 作键、`salt = SaltTag::Symmetric as u64`，保证 `a→b` 与 `b→a` 同一次接触只耗一个数（草案 08 §4；`27-neighborly` 原实现用有序遍历）。如需要方向差异，用两个不同固定 `SaltTag`（`SymmetricForward/Reverse`）但都从 `min` 派生，不依赖调用顺序（同一 `(sys, entity, tick)` 多调用点必须用不同 `SaltTag`，`C-02/HASH-01`）。
- **排序与 tie-break**：所有 `sort_by_key` 以稳定 ID 收尾（`OrderKey{tick, phase, priority, id}`、`〔R0:C-03/ID-04〕`）；禁止 `HashMap/HashSet` 迭代参与写入或随机（`wb_sim` 内用 `BTreeMap/BTreeSet`/排序 `Vec`）；同一数值并列按 `PersonId/SettlementId/RealmId/VariantId/FaithId` 升序决胜（`草案:08-文明经济与政权.md:263-276,443`；`03-worlds` 并列受字典序影响是反例；`C-02/HASH-01` 硬规则 ②④）。
- **事件顺序**：`EventRecord.seq` 在提交时单调分配，不受候选构造消耗；`parent_seq/cause_ids` 显式记录因果（专题 16 C16-05）。候选构造阶段不分配 ID。
- **确定性不变量（D-02 `DetL1`，旧称 L1 / `〔R0:C-04/GATE-03〕`；确定性分级统一写 `DetL1/DetL2/DetL3`，旧称 L1/L2/L3 仅作别名）**：**同构建×同平台×同种子×同命令×同线程数 → 每 50 tick `StateHash` 逐字节一致（全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`）；1T vs 8T 亦一致（`GATE-03` 子项）**。`world_hash` 范围以 R0 为准（`C-01` 存档口径、`C-04/GATE-06`）：热层 12 字段（`C-01/H-01…H-12`）＋已分配暖层（`EcoDynamic`、`TerritoryChunk.settlement_owner`、`ElemChunk` 持久部分）＋实体/核心表定点字段（`Market`、`RecipeState`、`SpeciesVariant`、`RegionEcology.stocks` 等）＋`Fact`/事件事实（段 14）＋头信息。**派生缓存**（`dist`、`CapacityCache`、`NicheTree` 缓存、`shadow`、`corner_*`、NPP、索引）不入哈希（`C-01/D-01…06`）；**叙事** `narrative_log`（段 21）与 `external_inputs`（段 22）**不入 `world_hash`、但入整档 `file_hash`**（`C-03/SAVE-21/22`、`C-03/SAVE-FOOTER`；§7.5）。
- **禁入裁决层**：`f32` 进入价格/稳定度/人口/关系/库存阈值判定（这些字段一律整数或 Q12/Q16 定点；`f32` 仅可作展示/统计，`C-04/GATE-14`、`C-02/HASH-01` 硬规则 ①）。浮点替换原则沿用第 02 册表（查表/整数千分比 `chance`）。

### 1.6 性能预算：R0 C-04 的 8 阶段与阶段 7 `Cycle` 子分配

**唯一口径**：〔R0:C-04/STG-1…8、STG-PUB、STG-SUM、R0-DEC-09、R0-DEC-13〕。1024² 默认档单步 P95 ≤4.00 ms / P99 ≤8 ms（`C-04/TIER-02`、`GATE-09`）；**常规负载合计 2.32 ms、峰值负载合计 4.00 ms**；墙钟毫秒只作验收/降级触发/遥测，逻辑调度一律用固定工作量（活跃块、元素格、A* 扩展、评估次数、请求条数；`C-04/DEG-*`）。**旧 `PERF_BUDGET.md` §3.3 的九行子步表（含 2b 单列 0.5–0.6、总 4.5–4.6 ms、planning 1.00＝0.30+0.70、PathQueue/planning“待裁决”等）已 deprecated，仅作历史对照；R1 不得再引。** 8 阶段 + `Publish` 子步（常规/峰值，ms）：1 Command 0.02/0.05；2 Environment 0.55/1.10（2a 0.30/0.60＋2b 0.25/0.50）；3 Perception 0.40/0.70；4 Planning 0.50/0.80（4u 0.20/0.30＋4p 0.30/0.50；**PathQueue 1.0 ms 为峰值上限/硬守卫 `GATE-08`**）；5 Adjudicate 0.15/0.25；6 Move 0.25/0.40；7 Cycle 0.20/0.30；8 Event 0.10/0.15；Publish I/O 子步 0.15/0.25。子系统键见 `C-04/BUD-*`；降级触发 `C-04/DEG-01…07`（`C-04/§4.7` 与 PB §3.6 同序）。

阶段 7 `Phase::Cycle`（`BUD-CYC`，**峰值 0.30 / 常规 0.20 ms**）内本册子项分配为**本册 `[推断]`**（不改 R0 数字；需 `wb_headless bench` 校准并在超限时按 `C-04/DEG-*` deferred）：

| 子项 | 周期 | 峰值（常规）ms | 说明 |
|---|---|---:|---|
| 聚落 recompute（`SETTLEMENT`；成员/库存/劳动力/住房派生） | 16/40 | 0.03（0.02） | 只读名册派生；`derived` 脏标记 |
| 市场采样与价格更新（`ECONOMY`；≤200 市场 × 16 商品） | 40 | 0.04（0.03） | `bench_price_200x8` 目标 <0.08 ms/周期（均摊 ≤0.002 ms/tick） |
| 补货 `plan_restock` + 分口粮 `distribute_food` + 饥荒 + 税（`ECONOMY`/`TAX`） | 40/400 | 0.05（0.03） | 草案 08 §2；聚落按 ID 升序；年度税摊帧 |
| 议案复核/生成（120 tick 内部节流）+ 密谋 + 外交/战争评估（`REALM`/`DIPLOMACY`/`WAR`/`TREATY`） | 40（内部 3×40） | 0.05（0.03） | ≤6 活跃议案、候选 ≤4/周期 |
| 文化/技艺/信仰扩散 + 关系边（`RELATION` 40）+ LifeEvent（`LIFE_EVENT` 100 摊）+ 生态慢层承载力/存量联算（100/50 摊） | 40/100 | 0.07（0.04） | 抽样上限防 O(k²)；统计群体不逐人 |
| 余量 | — | 0.06（0.05） | 超预算降级顺序见 §9.2 与 `C-04/DEG-*` |
| **合计** | | **0.30（0.20）** | 与 `C-04/STG-7`、`C-04/BUD-CYC` 一致 |

**阶段 8 `Phase::Event`（`BUD-EVT` 0.10/0.15）** 承担 `EVENT`/`FACT_ARCHIVE`/`CHRONICLE`/`HASH`（50 tick）/`STORY_SIFT`（事件驱动 + 可选 400，只读事件账本，`C-02/SYS-0089`；本册预算 `[推断]` ≤0.05 ms 摊薄）；`PUBLISH` 0.15/0.25 另计（`BUD-PUB`）。**`EVO`（0x0076）** 登记在阶段 7、周期 400、默认关（`〔R0:C-02/SYS-0076〕`）；启用时计入 `BUD-CYC`，必须按固定工作量分片/可取消、未完成写 `deferred`（`C-04/DEG-05` 原则），不得以墙钟决定步进；单步 5–20 ms 仅作后台线程参考预算。

**不占模拟 tick 的项**（仍须显式登记墙钟/内存上限）：LLM 网络/解析/录制（`wb_narrative` 后台线程，不持世界锁；`NARRATIVE` 结果在阶段 8 入段 21/22）、存档压缩/磁盘 I/O（读档峰值另计）。三档：512² ≤2.00 ms、1024² ≤4.00 ms、2048² ≤8.00 ms、压力档 ≤12 ms（尽力，`C-04/TIER-01…04`）；内存 `C-04/MEM-01…07`（内存不是三档瓶颈；存档压缩是默认档 8 MiB 上限的前提，`C-04/MEM-06`、`GATE-11`）；渲染独立帧预算 `C-04/RENDER-*`。

---

## 2. 文明与政治：名册、疆域、政权生命周期、外交、战争、文化与命名

### 2.1 原则：具名名册 + 派生聚合，不做逐格人口群对象

**结论（C1）**：人口分两层——默认档 2,000 具名个体（`PersonId` 名册行）＋ 20,000 **统计群体（单位）**（聚合层、无个体名册行；压力档为 200,000 抽象人口，`〔R0:C-04/TIER-02/04〕`）；具名个体是名册条目；`Settlement.derived.members: BTreeSet<PersonId>`、`Realm` 只引用 `SettlementId/PersonId`；`population == members.len()`、库存汇总 `Σ custody.held`、劳动力 = 名册派生，均只经 `recompute`/`panel()` 读取（`草案:08-文明经济与政权.md:23-50`）。不建立 `03-worlds` 式每格 `CellGroup`（其作者自述“没有个体人口”，`reports/03-worlds/REPORT.md:295`），也不建立 `16-veloren` 式独立离屏表（本作没有区块卸载，玩家可随时缩放任意格；且其存档版本不符即清空 NPC，与迁移要求相反）。`18-cataclysm-dda:src/horde_entity.h:18-45` 的离屏代理与 `36-df-structures:df.region.xml:449-466` 的人口直方图只作为“离线摘要器”的参考，不作为运行态。

**为什么**：产品承诺是“每个生物/人都有自己的理由，可点开查一生”；政权、军队、议案、继承、战争伤亡都必须指向真实 `PersonId`，否则叙事空心化。**代价**：名册存储/更新比格级聚合贵；所有派生量必须有 `recompute` 守卫测试；统计群体不建个体名册行、只参加聚落/政权聚合与抽样事件，不逐人跑 LifeEvent 全量（每季按 `person_id % 4` 对具名/精英抽样；统计群体按聚落成批写聚落级 `Fact`；压力档抽象人口同此口径并在 HUD 显式标注）。

### 2.2 核心数据结构（Rust 草图，可直接转代码）

```rust
// wb_sim::civ —— 字段以草案 08 §14 与本册 P10 增量合并；未列字段沿用草案
pub struct Realm {
    pub id: RealmId, pub name: NameRef, pub color: u32, pub capital: SettlementId,
    pub leader: Option<PersonId>, pub dynasty: Option<DynastyId>,
    pub rank: RealmRank,             // Band/Chiefdom/Kingdom/Empire/League（派生，升级写 Fact::RankUp）
    pub government: Government,      // Monarchy/Elective/Council/Theocracy/Tribal
    pub settlements: BTreeSet<SettlementId>,
    pub stability: u8,               // 0..=100（i16 中间值，惯性 0.80/0.20 + 软饱和）
    pub treasury: i64, pub tax_rate_permille: u16,   // 0..=300
    pub state_faith: Option<FaithId>, pub state_culture: Option<CultureId>, pub language: LanguageId,
    pub succession: InheritanceRule, // Primogeniture/Seniority/Elective/Designation
    pub suzerain: Option<RealmId>, pub vassals: BTreeSet<RealmId>, // Treaty(Vassalage) 的有向索引，禁链式
    pub opinions: BTreeMap<(RealmId, RealmId), i16>, // 键恒 (min,max)
    pub opinion_log: Vec<OpinionDelta>,              // 追加；压缩后仍满足初值+Σ
    pub founded: Tick, pub ended: Option<Tick>,
}

pub struct Settlement {
    pub id: SettlementId, pub realm: Option<RealmId>, pub name: NameRef, pub cell: Cell,
    pub radius: u8,                  // 起始距离 180 - 10*radius
    pub storehouse: Location, pub market: Market, pub stock_policy: StockPolicyId,
    pub loyalty: i16,                // -100..=100（草案 §5）
    pub famine: FamineState,         // None / Watch(u8) / Famine(u16)
    pub members: BTreeSet<PersonId>, // 唯一事实；derived.pop 由此派生
    pub buildings: Vec<BuildId>, pub housing_cap: u32,
    pub faith_mix: FaithMix,         // 派生缓存（每 40 tick 由成员众数回填，可校验）
}

#[derive(Clone, Copy)] pub struct NameRef { pub base: NameBaseId, pub meaning_id: u32 } // 显示由 Meaning→NameBase 渲染
pub struct Dynasty { pub id: DynastyId, pub name: NameRef, pub realm: RealmId, pub founder: PersonId,
                     pub founded: Tick, pub ended: Option<Tick>, pub rulers: Vec<(PersonId, Tick, Option<Tick>)>,
                     pub prestige: i16, pub legitimacy: i16 }
pub struct Province { pub id: ProvinceId, pub realm: RealmId, pub name: NameRef,
                      pub settlements: BTreeSet<SettlementId>, pub capital: SettlementId, pub since: Tick }
pub struct Religion { pub id: FaithId, pub name: NameRef, pub kind: FaithKind, // Folk/Organized/Cult/Heresy
                      pub parent: Option<FaithId>, pub origin: Option<SettlementId>, pub center: Option<Cell>,
                      pub expansion: FaithExpansion, // Global/State/Culture（在聚落图上解释）
                      pub doctrine_tags: BTreeSet<TagId>, pub members: BTreeSet<PersonId>, pub founded: Tick,
                      pub locked: bool }
// 外交/战争见 §2.5/§2.6；Culture 是数据定义（名称/语言/颜色/名库），个体只持 CultureId（§2.7）
pub struct Culture { pub id: CultureId, pub name: NameRef, pub parent: Option<CultureId>,
                     pub language: LanguageId, pub name_base: NameBaseId, pub color: u32, pub emblem: u32,
                     pub taboo_tags: BTreeSet<TagId> }
```

**不变量**（每条配测试，专题 08 I1–I10 的延续）：
1. `settlement.members` 中每个人都 `alive && person.settlement == Some(sid)`；反之亦然（双向由 06 章迁移状态机唯一维护）。
2. `pop == members.len()`；`workforce == members.filter(age>=16 && health>50).count()`；面板不得自行求和（草案 08 I9）。
3. `opinions[key] == 初值 + Σ(opinion_log[key].amount)`（`opinion_is_explainable`）。
4. `Realm.settlements` 与 `Chunk.owner` 一致：任何 `owner == r` 的格其最近 `settlement_owner` 必须属于 `r` 的聚落；聚落消亡后 `owner` 只经疆域重算改写。
5. 附庸有向且无链：若 `a.suzerain == Some(b)` 则 `b.suzerain == None && !a.vassals.contains(&b)`（`33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55`）。
6. 条约引用双方存在或已归档（`remap` 后）；`Treaty.until` 必有到期 `ScheduledEvent`。
7. 每个 `EventRecord` 的 `actors` 引用有效 ID，`parent_seq` 指向更小 `seq`；编年史条目可回溯到事件。

### 2.3 疆域：181 桶整数距离场 + 双归属（实际控制 / 行政边界）

**结论（C2 / P1）**：沿用草案 08 §10：多源最小代价场，**整数桶排**而非浮点优先队列；`MAX_DIST = 180`、每聚落起始距离 `180 - 10×radius`（clamp ≥0）、普通步 10–19（按地形行走代价）、斜步 `14×orth/10`、同距较小 `SettlementId` 先入队胜出；`Chunk.owner: RealmId`（实际控制，已在 16 B 热层）与 `Field.settlement_owner: SettlementId`（行政边界，暖层）**分离**（`草案:08-文明经济与政权.md:483-523`）。

```text
// 来源：草案 08 §10（MAX_DIST=180, 181 桶）；对照 25-fantasy-map-generator states-generator.ts:456-522
const MAX_DIST: u16 = 180;
struct TerritoryField { dist: Vec<u8>, settlement_owner: Vec<u32>, stats: TerritoryStats } // 暖层按块懒分配

fn territory_dijkstra(seeds: &[(SettlementId, Cell, u8 /*r0*/)], world: &World) -> TerritoryField {
    let mut buckets: Vec<Vec<(Cell, u32)>> = vec![Vec::new(); 181];
    let mut f = TerritoryField::new(world.w, world.h);  // dist=255, settlement_owner=0
    for (sid, c, r0) in seeds {                          // seeds 按 (sid 升序, cell 升序) 预排序，决定同距 tie-break
        let r0 = r0.min(MAX_DIST as u8);
        buckets[r0 as usize].push((c, sid.raw()));
        f.dist[c] = r0; f.settlement_owner[c] = sid.raw();
    }
    let mut x = 0; while x <= MAX_DIST as usize {
        let mut i = 0;
        while i < buckets[x].len() {                     // 桶内按入队序；同距先入（sid 小）先扩散
            let (c, sid) = buckets[x][i];
            if (f.dist[c] as usize) < x { i += 1; continue }  // 已被更近种子占住
            for (nb, orth_cost) in neighbors_8(c, world) {    // 固定邻序：E,SE,S,SW,W,NW,N,NE（与 D-06 一致）
                let d = orth_cost + if is_diag(c, nb) { (orth_cost * 14) / 10 } else { 0 };
                let nd = x + d as usize;
                if nd > MAX_DIST as usize { continue }
                if nd < f.dist[nb] as usize {                 // 严格小于；等于时保留先到者
                    f.dist[nb] = nd as u8; f.settlement_owner[nb] = sid;
                    buckets[nd].push((nb, sid));
                }
            }
            i += 1;
        }
        x += 1;
    }
    f.stats = TerritoryStats { recompute_count: 1, visited_cells: /* 有效访问数 */, border_len: /* 国际接边每条只计一次 */, affected: seeds.len() as u32 };
    f
}
```

**局部重算（事件驱动，绝不每 tick 全图）**：地形代价变化 → 登记本格/邻格所属聚落；聚落新建/消亡/改归属/半径变化 → 取新旧影响范围 + 一格接边范围，递归纳入可能互相影响的聚落，只清空并重算这组聚落的旧属地。每次写 `Fact::TerritoryRecompute{recompute_count, visited_cells, border_len, affected}`；测试断言 `重算聚落数 ≤ 直接受影响聚落数 × 常数`（草案 08 §10）。密集城市群可能整组重算，这是已知代价，需 `TerritoryStats` 监控。

**内存与存储口径（O-04-01 已由 R0 v0.2 关闭；〔R0:C-01/W-03、C-01/D-06、C-04/MEM-*〕）**：热层 16 B/格已含 `owner u32`（`C-01/H-12`）；`TerritoryChunk` 为可选暖层（仅聚落块分配，**5 B/格** = `settlement_owner u32` + `dist u8`；`C-01/W-03`）。**仅 `settlement_owner` 入档（段 18B）并进 `world_hash`；`dist` 为传播距离缓存，不入档、不入哈希（`C-01/D-06`），读档/聚落变化后重算**（生成/读档一次全量 Dijkstra ≈ 百万格级，可接受 `[待验证]`）。`C-04/MEM-01…04` 表列热/暖(`grazed+recover`)/元素/冷层；5 B/格领土暖层按 `C-04/MEM` 引言“仅聚落块”另计（全分配 1024² +5 MiB、2048² +20 MiB，仍在 512 MiB / 1 GiB 上限内）。`world_hash` 覆盖范围见 `C-01` 存档口径与 `C-04/GATE-06`。

**省份 / 文化 / 宗教 / 聚落选址的派生层**：用 `25-fantasy-map-generator` 的“统一 `FlatQueue` 最小堆 + 每格边际成本 + 总预算”`grow` 内核（专题 08 P2；`25-fantasy-map-generator:src/model/political/states-generator.ts:456-522`、`25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080`），但**只作为低频派生层生成器**，不抢 `owner`/`settlement_owner` 语义：
- 省份：在**聚落图**（节点=聚落，边=道路/邻接）上以省为单位划分，`Province` 只存 `settlements: BTreeSet` 与引用；省界由 `settlement_owner` + `Province.settlements` 派生；省形态自增强 +10；新省只能由议案/任命总督触发。
- 文化覆盖层：由 `Person.culture` 按聚落成员众数（并列取 `CultureId` 最小）派生到格，只读、不入模拟；文化在个体层的传播见 §2.7。
- 宗教：`Religion` 是独立对象；传播在聚落图/路线图上算（同文化成本 10、同国 10、道路 1、群系/3、水路 50、无海路 500；`25-fantasy-map-generator:src/model/society/religions-generator.ts:1215-1222`），结果只产生“哪些聚落可提出传教/改宗议案”。异端在“两个信仰聚落相邻”的边界聚落生成，每国宗教数上限 + 异端概率 + 冷却。
- 聚落选址：`colony_score` 只产候选（间距 ≥24 格），实际建镇必须由 06 章“家庭领粮出发”状态机真实搬人搬粮，**禁止凭空刷新城**（研究稿 §4.2；`草案:06-人类个体与家庭.md:295-345`）。
- 不引入全量 `PolityProminence` 向量；如需表达“声索而非控制/边疆混居”，仅对 `border_len` 热点格用稀疏 `ProminenceCell`（≤4 项 `(RealmId, u16 千分比)`，Σ≤1000；`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31` 仅作 N3 参考），只读显示/外交摩擦输入，不改写 `owner`。

**A/B/C 权衡**：㊀ 181 桶整数距离场（草案）：9 B/格（含热层 `owner`）、整数确定、局部重算、直接支撑四图层 —— **首选**。㊁ 预算 Dijkstra 单归属（FMG）：生成期一次长边界，成本差好看，但全图重算贵、无运行期反馈 —— **仅作派生层生成器**。㊂ 逐格 prominence 向量（Worlds）：表达力最强，但每格字典/归一化成本高（作者自认统一偏移“not a proper solution”，`reports/03-worlds/SUMMARY.md:25`），挤占 16 B/格 —— **仅稀疏热点**。㊃ 军事影响场（`13-widelands:src/logic/player.h:222-238`）：已被“占领聚落→改写 `civil`+重算距离场”覆盖 —— **不另建**。

### 2.4 政权生命周期：成立 → 忠诚/密谋 → 稳定度 → 继承 → 归档

**闭环原则（C3）**：政权只有两条终止路径（无地 / 无继承人且无领袖），归档必须**一次且仅一次**，并把幸存者逐人写 `SurvivorFate`；四类事实（政权终止/聚落废弃/居民死亡/家系断代）分开记（`草案:08-文明经济与政权.md:200-276,357-481`）。

**(a) 成立六条件（草案 §5，不改结构）**：交流（≥2 聚落或 ≥N 次接触）、共同工程（完成 1 个公共建筑/工程）、余粮 3 周期、支持者 ≥12（`PersonId` 列表）、治理能力（识字/官员/威望门槛）、时运抽签 1/4；且该地存在 ≥400 tick。成立时写 `Fact::RealmFounded`（永久级编年史）并记录 `founder/founded`。

**(b) 忠诚与密谋**：`loyalty: i16` 按因素表累加（共同文化/信仰、余粮、受袭、税负、距离、领袖支持）；`Plot{conditions: [bool;7], evidence: SmallVec<EventId>, progress}` 逐条记录“有证据的长期不满”，满 60 触发宣战/叛乱；七项条件关闭时**冻结而非删除**（保留证据链）。

**(c) 稳定度/合法性 = 惯性滑动 + 连续管道 + 档位标签（采纳 zhulu 模式，去题材化）**：

```text
// 来源：33-zhulu-rebuild StabilityManager.cs:163-172；OrthodoxMandateManager.cs:330-335；每年或每 40 tick 复核
fn stability_target(realm: &Realm) -> i16 {
    let mut t: i32 = 50;
    t += happy_settlement_ratio_x100(realm) * 20 / 100;          // 0..+20
    t += if realm.treasury >= 0 { 5 } else { -10 };              // 财政
    t += if vacant_offices(realm) == 0 { 5 } else { -3 * vacant_offices(realm).min(4) };
    t += war_penalty(realm);                                     // 有战事约 -8
    t += -faction_strife_x100(realm) * 10 / 100;                 // 党争/派系
    t += -corruption_x100(realm) * 15 / 100;                     // 腐败（上限 -15）
    t += leader_trait_bonus(realm);                              // -10..+10
    t += if realm.settlements.len() <= 2 { 5 } else { 0 };
    t += core::mem::take(&mut realm.external_one_shot_bonus);     // 一次性，用后清零
    t = 50 + soft_half(t - 50);                                  // 偏离 50 超过 50 的部分减半
    t.clamp(0, 100) as i16
}
fn stability_tick(old: i16, target: i16) -> i16 {               // 惯性 80/20（默认），合法性命中可选 90/10
    ((old as i32 * 80 + target as i32 * 20) / 100).clamp(0, 100) as i16
}
// 连续管道（替代阈值阶梯；档位仅作文案、不参与分支）：
//   税收乘数 = 1 + (stability - 50) * 0.004  → 0..100 对应 -20%..+20%
//   忠诚加算 = (stability - 50) * 0.4        → ±20
// 防振荡：档位升降需 10 年确认；降级缓冲 60% × 阈值（zhulu；专题 08 冲突 4）
```

参数：默认惯性 `0.80/0.20`；税收斜率 `0.004/点`；忠诚斜率 `0.4/点`；档位阈值（文案）`≥80 安定 / ≥60 平稳 / ≥40 暗流 / ≥20 风雨 / 否则 危急`；合法性命中模板（可选、默认关）：`0.90/0.10`、`target=40+min(20, 城数×2)`、六档 `+15/+10/+5/−5/−10/−20`（`33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:330-335`）。所有项为整数或 ×100 定点；`external_one_shot_bonus` 用后清零；**不得**用静态线性评估（FMG `stability.ts` 无反馈无叛乱，专题 08 冲突 4）或纯随机危机（`29-phos` 60% 追加 −10 无政变逻辑）。

**(d) 继承与无嗣危机**：

```text
// 草案 08 §5 heir()；33-zhulu-rebuild NoHeirResolver.cs:61-75
fn heir(realm) -> Option<PersonId> {
    let mut c: Vec<PersonId> = settlements_of(realm).flat_map(|s| members(s))
        .filter(|p| alive(p) && age(p) >= 16).collect();
    c.sort_by_key(|p| (Reverse(is_kin(*p, leader) as u8), Reverse(support_count(*p, realm)), *p));
    c.first().copied()          // 正序/倒序输入结果一致：succession_is_stable
}
// 继承法：Primogeniture（默认君主制）/ Seniority / Elective（支持数）/ Designation（指定+支持确认）
// 无嗣三结局（去题材化权重；确定性骰 Roll01(realmId, year, "noheir")）：
//   寡头夺权 = 0.40*官员权势 + 0.20*腐败 + 0.25*中央弱势 + 0.15*低稳定
//   国家崩解 = 0.30*中央弱势 + 0.25*低稳定 + 0.20*合法性缺口 + 0.25*城市分散
//   虚悬旁观 = 1 - 两者；合法性命中抑制篡位 ×0.35（模板开关）
// 幼主（<16）→ Regent（摄政：母/叔/宰相，按支持数）；继承者仍是唯一 leader，摄政只加临时修正
```

**(e) 改朝/换君清理清单**（`reports/33-zhulu-rebuild/REPORT.md:303-304,343` 的实锤事故）：清空中央官席/政策主持、重置临时加成、`world.temp_bonus`、`active` 史册标记、年度计时点（`last_year` 必须单调，防“读旧档后 `year-lastYear` 恒负”）；旧王族归前朝望族；旧朝 `Dynasty.ended = Some(tick)`、史册归档。每项配“换君/改朝后不变量”测试与“读旧档再推进”回放测试。

**(f) 灭亡与归档（草案 §9）**：末城失守/迁都/分裂（镇数 ≥6 且两座非首都忠诚 <20）走统一 `archive_realm(reason)`：写 `RealmArchive{last_state, chronicle, survivors}`、`SurvivorFate`（四种：被接纳/被驱逐/自立/流散）、`Fact::RealmFell`（永久级）；重复调用只生效一次（幂等键 `realm_id`）。

### 2.5 外交：连续 `i16` 意见 + `OpinionDelta` 日志 + `Treaty` 对象

**结论（C5）**：国与国关系存 `opinions: BTreeMap<(min,max), i16>`（−100..=100）；**每一次变动必须同时写入 `OpinionDelta{tick, cause, amount}`**，面板逐条列原因；离散“盟友/友好/中立/猜疑/敌对/交恶/附庸”只是由数值+条约派生的显示档，9 态不进入模拟分支（草案 08 §6；`25-fantasy-map-generator:src/data/diplomacy.ts:13-70` 的 9 态与关税表只作映射；`32-worldbox-mcp:docs/game-api-notes.md:326` 观测到 WorldBox 的 `KingdomOpinion.total` 只有总数、无来源，属反例）。

```rust
pub struct OpinionDelta { pub tick: Tick, pub cause: Cause, pub amount: i16 }
pub enum Cause { BorderFriction{cells: u32}, TradeRoute{route: RouteId, points: u16}, TradeBroken{route: RouteId, reason: u8},
                 Treaty{kind: TreatyKind, treaty: TreatyId}, Event{event: EventId}, War{war: WarId},
                 Vassal{Tribute}, Culture{CultureId}, Faith{FaithId} }
fn add_opinion(a: RealmId, b: RealmId, cause: Cause, amount: i16) {
    let key = (a.min(b), a.max(b));
    let cur = opinions.entry(key).or_insert(0);
    let next = (*cur + amount).clamp(-100, 100);
    let applied = next - *cur;             // 日志记“实际生效量”，保证 初值+Σ == 当前值
    *cur = next;
    if applied != 0 { opinion_log.push(OpinionDelta { tick: world.tick, cause, amount: applied }); }
}
// 每 40 tick：接边每对邻邦 −10（每条接边只一次）；活跃贸易 +5/路线；都城同文化 +10/对；断贸 −15；宣战 −50；
//             同盟 +30；停战 +10；吞并 −100；周期末向 0 衰减 1（衰减也写日志，cause=Decay）
// 断言：opinions[key] == 初值 + Σ(log[key].amount)   → opinion_is_explainable（压缩日志后仍成立）
```

| 显示档（派生） | 条件（数值 + 条约） | 关税（FMG 表） | 行为含义 |
|---|---|---|---|
| 盟友 Ally | `Treaty(Alliance)` 且 opinion ≥ 30 | 0 | 一方被攻击另一方自动参战（`war_join`） |
| 友好 Friendly | opinion ≥ 30，无同盟 | 0 | 不主动宣战；可谈同盟/贸易协定 |
| 中立 Neutral | −20 < opinion < 30 | 5% | 默认 |
| 猜疑 Suspicion | −50 < opinion ≤ −20 | 20% | 更易被宣战；贸易收益降低 |
| 敌对 Rival | −80 < opinion ≤ −50 | 30% | 可宣战（需过硬过滤 + 有 `CasusBelli`） |
| 交恶 Enemy | opinion ≤ −80 | 禁运 | 已决裂；不因“宣战起点”重复触发 |
| 附庸/宗主 | `Treaty(Vassalage)` 有向 | 0 | 附庸不能主动宣战（独立战/叛乱豁免）；宗主战争自动拉附庸；**禁止链式附庸** |

**宣战硬过滤（草案 §6 + 研究稿建议）**：① 好感 `<0`；② 2400 tick 内未交战；③ 对方有都城；④ 我方战士 ≥ 对方且都城陆路可达；追加 ⑤ 至少一条 `CasusBelli` 证据或为吞并/附庸保护。五条全部满足才允许，并各写一条 `WarProof`。`TreatyKind` 扩展为 `Peace/Truce/Alliance/NAP/Trade/RoyalMarriage/Vassalage/Tribute/Annexation`；`until: Option<Tick>` 到期由 `ScheduledEvent` 触发；`Tribute` 必须走 07 章 `transfer` 真实运粮运钱，**禁止直接改数字**；`RoyalMarriage` 由 06 章婚配事件产出，给 `+opinion` 与 `ClaimThrone` 宣称。

**数值稳定性**：`opinion` 与 `delta` 均为 `i16`；日志压缩（每 400 tick 把同 `(key, cause)` 合并成一条，保留 `tick` 区间），压缩不得破坏可解释断言；暂停/倍速不影响周期触发；`Cause` 引用失效（路线/条约/战争已删）时先经重映射表改为 `Cause::Archived{event}`，不得指向悬空 ID（C6；FMG 的 `remapStates/repair` 是正例，`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:146-149`）。

### 2.6 战争与和约：真实人、真实粮、唯一 `kill`

**结论（C8）**：动员从各聚落按 `(16..=50 岁) 且 health > 50` 抽 60%、至少 3 人，全部写进 `Army.roster: Vec<PersonId>`；补给每 40 tick 从首都粮仓真实扣（走 `custody::transfer`，阶段 6 `CUSTODY` 0x0051），断粮降战力/撤退/饿死走唯一 `kill` 入口；接触战是抽象轮次，但只对真实成员抽人扣血（草案 08 §8）。按 R0：**战斗结算/伤害/死亡属阶段 6 `Phase::Move` 的 `COMBAT`（0x0052，周期 1）；战争评估/动员/和谈属阶段 7 `Phase::Cycle` 的 `WAR`（0x006B，周期 40）与 `DIPLOMACY`/`TREATY`**——旧 `BATTLE` 单号已废弃（`〔R0:C-02/SYS-0052/006B、C-02/ALIAS〕`）。

```text
// 草案 08 §8 resolve_round；由阶段 6 COMBAT(0x0052) 按 Battle 状态每 20 tick（=2 s）推进一轮；只在 Battle 活跃格
fn resolve_round(bid: BattleId) {
    let r = battles[bid].round;
    let mut rng = stream(seed, SystemId::COMBAT, bid.raw(), tick, r);   // R0: COMBAT 0x0052（阶段 6）
    for side in [Attacker, Defender] {
        let foes: Vec<PersonId> = alive(other(side));         // PersonId 升序（稳定）
        if foes.is_empty() { continue }
        let n = foes.len().min(2);                            // 每轮每方至多抽 2 人
        let mut picked = rng.sample_distinct(&foes, n);       // 部分 Fisher–Yates，确定
        for victim in picked {
            let dmg = 15 + rng.below(16);                     // 15..=30 整数
            health[victim] = health[victim].saturating_sub(dmg);
            if health[victim] == 0 { kill(victim, DeathCause::Battle(bid)); } // 唯一 kill 入口
            else { facts.push(Fact::Wound { who: victim, battle: bid }); }
        }
    }
    battles[bid].round += 1;
}
```

**战争目标与分数（`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71` 的纯函数，去题材化）**：
- 开战记 `WarGoal ∈ {TakeSettlement, Raze, Vassalize, Tribute, ClaimThrone, DefendAlly, Independence}` 与基线（城市/兵力/粮）。
- `score = CitiesGained×15 − CitiesLost×15 + CapitalComponent(±20) + KillComponent((deadDefenders−deadAttackers)/2) − 1×elapsedYears`；阈值 `ANNEX=75 / WIN=50 / MINOR=30`，**守方大胜 ≤−75 同样结算**（修“攻方被反推 5 城永不结束”）。
- 白和概率：`years<5 → 0`；否则 `min(0.20, max(0, years−10)×0.01)`；僵持（兵力比 0.8–1.25）+0.10；和平倾向 `+(1−axis)×0.25`；主战轴 ≥0.7 −0.10；钳 `[0, 0.45]`；由 `Roll01(warId, year, "whitepeace")` 判定。求和意愿阈值攻方 ≥70、守方 ≥60；硬上限 15 年；厌战每年 +3、亏空 ≥1 年再 +2、和平 −3、稳定 >70 再 −2，上限 100。赔款分期 ≤10 年、每年 ≤ 岁入一半，走 `Treasury` 记账 + 真实 `transfer` 或分年直接扣账（必须可对账）。
- 围城/占领：军队抵达聚落格 → `SiegeState{ticks, supply_cut, breach}`；守军清空或粮尽 → 占领（`on_city_fallen` 已有），占领期间 `settlement_owner` 重算、`Chunk.owner` 随距离场改写、被占领聚落 `loyalty` 走低；和约 `WAR_SETTLED` 标记防二次赔款。
- 创伤与纪念：参战老兵获得 `Veteran`/`Trauma` `Thought`；伤亡逐人写 `EventRecord{kind: Wound/Death}` 与 `parent_seq` 指向 `Battle`；将领/英雄的 `LifeArchive` 自动升级为详细档（参考 `33-zhulu-rebuild` 只为官员/皇帝/城主记详细条目，`reports/33-zhulu-rebuild/REPORT.md:349`）。

### 2.7 文化、宗教、语言：个体为唯一事实，版图只作派生

**原则（C7）**：`Person.culture / Person.faith / Person.skills` 是唯一事实；聚落文化/信仰 = 成员众数（并列取最小 ID）；传播只发生在真实通道上：迁居、婚配、共同活动、贸易交付回执、师徒传授、使节；随机键按“双方较小 ID + tick + 盐”，`a→b` 与 `b→a` 只耗一次随机（草案 08 §4，`草案:08-文明经济与政权.md:168-198`）。

```text
// 来源：草案 08 §4 trade_diffusion；修 O(k²)：只取“同工单/同住房/同设施”小组或每周期抽 ≤64 对
fn trade_diffusion(route: RouteId, at: SettlementId) {
    let a = present_members_sorted(route.from, at, 2);   // PersonId 升序前 2
    let b = present_members_sorted(route.to,   at, 2);
    for x in &a { for y in &b {
        let k = (*x).min(*y).raw();
        for (skill, lv) in skills(*x) {
            if lv >= skills(*y, skill) + 2 {
                let mut rng = stream(seed, SystemId::CULTURE, k, tick, skill as u64);
                if rng.below(1000) < DIFFUSION_PERMILLE {       // 默认 60‰（可配）
                    raise_skill(*y, skill, 1);
                    facts.push(Fact::SkillLearned { who: *y, from: *x, skill, event_tick: tick });
                }
            }
        }
        // 信仰：只在“交付回执落地的瞬间”判定一次（挂回执，不挂路线存在）
    }}
}
```

- **文化定义**：`Culture` 只是数据对象（名称/语言/颜色/称号/`NameBase`），不存逐格文化场；knowledge/discoveries 不随 `Culture` 存，归 `Person` 技能与政权 `TechState`（避免 `03-worlds` 文化 `Merge/Unmerge` 不守恒，`reports/03-worlds/SUMMARY.md:26`）。
- **宗教机构化（可选，默认关）**：`Religion{kind, parent, expansion, doctrine_tags}`；传教/改宗只由议案、使节、交付回执、圣地朝圣触发；异端只在“信仰边界聚落”生成并带冷却；扩张在**聚落图/路线图**上按 `grow` 内核计算（不逐格扩散）；`FaithExpansion ∈ {Global, State, Culture}` 限定可触达聚落（FMG 三值）。`Religion.members` 与 `Person.faith` 只能有一个写入口（哲学上 `Person.faith` 为准，`members` 为可校验缓存）。**按 `R0-DEC-06`/〔R0:C-02/SYS-006E、C-03/SAVE-16〕：信仰结算 owner＝21 章 `FAITH` 系统（阶段 7、周期 40、`IdMod(faith_id)`、`BUD-CYC`）；08 章只引用/读结算事实，`FaithState` 入段 16D；文化扩散归 `CULTURE`（0x006D，阶段 7、周期 40）。**
- **语言**：不实现完整语法/音变系统；每文化一份 `NameBase`（音节词库 + 连写/音变规则 + 3–5 词缀）+ 可选方言变体（`divergence_tick`，只影响 `NameBaseId` 选择）。`03-worlds` 程序化语言“一次性整格替换、无演化”（`reports/03-worlds/SUMMARY.md` 避坑 24）证明投入产出低。
- **文化/信仰覆盖层**：只在 `Overlay` 刷新（16–40 tick 或按需），只读派生；与行政边界不重合是预期行为，UI 需给出图例说明。

### 2.8 命名：`Meaning → NameBase` 两步法（FMG 壳）

**结论（C12）**：名字 = `Meaning{pattern, tokens, salt, gloss, owner}`（“这名字是什么意思”，可序列化、可解释、可级联改名）经 `NameBase`（词库 + 连写/音变规则）纯函数渲染（“用这种语言怎么说”）。冲突时先换盐重抽（0/1/2），再换义重抽（上限 `TRIES=12`/`LAND_TRIES=48`），最后加编号（`NUMBERED≈12%`）并保留“重名不崩”（`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`、`25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:717-725`）。

```text
// 来源：FMG meanings.ts:163-196 / toponyms-generator.ts:717-725；随机改为本作 stream(seed, NAMING, ...)
def name_object(kind, id, base_id, ctx) -> (String, Meaning):
    for salt in 0..=2:                                    # 换盐重抽
        m = Meaning(pattern = pick_pattern(base, stream(seed, NAMING, kind_id(id), 0 + salt)),
                    tokens  = pick_concepts(kind, ctx, stream(seed, NAMING, kind_id(id), 100 + salt)),
                    salt = salt, gloss = gloss_of(pattern, tokens))
        s = compose(m, base)                              # seededRandom(base|pattern|tokens|salt) 纯函数
        if len(s) >= base.length_min and not taken(s): return (s, m)
    for tries in 0..12:                                   # 换义重抽（地名 48）
        m = pick_other_meaning(kind, id, 1000 + tries, base); s = compose(m, base)
        if acceptable(s) and not taken(s): return (s, m)
    return (numbered(base.fallback(kind), id), last_meaning)   # 约 12%：允许“新镇 II”，必须稳定
```

- **参数（FMG 默认，起步只取前 5 项）**：pattern 权重 `modifier-generic 40 / owner-generic 35 / generic-of 10 / compound 8 / feature 3 / relative 5 / proper 0`；`CAPITAL_ROOT 0.2`（国名 20% 取首都词根）；`NEIGHBOR_SHARE 40`（40% 借用邻国/邻文化词根制造边界感）；`MIN_NAME 3`；`TRIES 12`、`LAND_TRIES 48`；`NUMBERED 0.12`。
- **确定性**：`FMG` 用 FNV-1a + mulberry32 的 `seededRandom(f"{base.id}|{pattern}|{tokens}|{salt}")`；本作统一改为 `stream(world_seed, SystemId::NAMING (0x0083), entity = kind_id*2^20 + object_id, tick = Tick(0), salt = SaltTag::NameSalt(salt) as u64)`（`〔R0:C-02/SYS-0083、HASH-01〕`；`NAMING` 事件驱动，阶段 8 `Event`），**不消耗全局 PRNG**（反例：`25-fantasy-map-generator` 首行 `Math.random = Alea(seed)`，`reports/25-fantasy-map-generator/SUMMARY.md:88`；`33-zhulu-rebuild` 中文命名用 FNV 稳定映射避开 Unity 全局随机，`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40`）。
- **最低可行内容**：2 个 `NameBase`（“音节词库型”先做 english/chinese 两类最小 lexicon，“模板型”中文姓+字辈/年号/国号）；15–25 个 `ConceptId`；每文化 100 词。80 个词库/426 概念是内容成本而非技术成本，后补。
- **级联改名**：被征服聚落可按征服者 `NameBase` 重拼（简化 beam 5 候选，N1）；`Meaning.owner/after` 保留原义，历史事件记旧名；`Meaning` 独立于 `name` 保存，改名只换渲染、不扰动其他随机流（专题 08 N1；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:91-98`）。`NameBase` 继承链加载期展平并校验 id 存在，防旧档 `culture.name_base` 失配。

### 2.9 文明层 A/B/C 权衡矩阵

| 维度 | 具名名册 + 派生聚合（首选） | 格级 `CellGroup` 聚合 | 独立离屏表 Loaded/Simulated | 混合 LOD（玩家关注区具名、远区摘要） |
|---|---|---|---|---|
| 与“点开查一生”一致 | ✓ 唯一完全一致 | ✗ 无个体 | ✓ 有身份但跨表 | ✓（须 ID 协议） |
| 1024² 以内成本 | ✓ 2,000 具名 + 20,000 统计群体可承载（`〔R0:C-04/TIER-02〕`） | ⚠️ 有人的格数×字典 | ⚠️ 双模型同步 | ⚠️ 降级丢状态风险 |
| 确定性/存档 | ✓ 单一名册、稳定 ID | ✓ 但无叙事 | ✗ 版本不符即清空（Veloren 教训） | ⚠️ 需定义可丢弃字段白名单 |
| 适用边界 | 默认 512²–2048² | 仅离线快进/摘要模拟器 | 仅 RPG 式区块卸载 | 仅 2048² 压力档（N5） |

| 维度 | 181 桶距离场（首选） | 预算 Dijkstra 单归属 | 逐格 prominence 向量 | 军事影响场 |
|---|---|---|---|---|
| 每格成本 | 热层 `owner` 已含 + 暖层 5 B | 派生层 u8/u16 id | 每格字典/多值，爆预算 | 节点级、非格级 |
| 运行期局部重算 | ✓ | ✗ 全图重算贵 | ⚠️ | ✓（但无人口语义） |
| 用途 | 实际控制 + 行政边界 | 省/文化/宗教/选址派生层 | 边疆稀疏热点（N3） | 不采用（已被占聚落覆盖） |

| 维度 | 稳定度惯性 + 连续管道（首选） | 静态线性（FMG） | 随机危机（Phos） |
|---|---|---|---|
| 反馈/可预测 | ✓ 政策多年见效 | ✗ 无反馈 | ✗ 玩家无法预测 |
| 叛乱 | 走有证据的 `Plot` | 独立采样 | 无政变逻辑 |
| 参数/代价 | 参数多、需调参 | 最省 | 最省但毁信任 |

### 2.10 文明层验收/测试项（进入 `wb_sim/tests/realm.rs` 与 `wb_headless`）

| 编号 | 用例 | 断言 |
|---|---|---|
| CIV-01 | 政权闭环六测试：三国十聚落、末城失守、继承稳定、停战、议案撤销、幸存者去向（草案 08 §12 的 6 个） | 归档只一次；幸存者逐人有 `SurvivorFate`；四类事实分开 |
| CIV-02 | 成立六条件 | 缺任一条件不成立；满足且抽签命中才成立；成立写永久编年史 |
| CIV-03 | `opinion_is_explainable` | 任意时刻 `opinions[key] == 初值 + Σ(log)`；日志压缩后仍成立；所有 `Cause` 引用有效 |
| CIV-04 | `succession_is_stable` | 候选正序/倒序输入得到同一继承人；并列以 `PersonId` 决胜 |
| CIV-05 | 疆域局部重算 | `重算聚落数 ≤ 受影响×常数`；同距小 `SettlementId` 胜；`owner` 与 `settlement_owner` 语义分离；`TerritoryStats` 写入 Fact |
| CIV-06 | 稳定度惯性 | 单次冲击只部分体现（0.8/0.2）；`external_one_shot_bonus` 只生效一次；档位不参与分支 |
| CIV-07 | 附庸/条约 | 链式附庸被拒；附庸不主动宣战；宗主参战拉附庸；条约到期触发 `ScheduledEvent`；`Tribute` 走 `transfer` 守恒 |
| CIV-08 | 战争落到真实人 | 动员名单 ⊆ 名册活人；死亡只走 `kill`；断粮撤退；守方大胜也结算；白和概率公式与边界（<5 年=0、15 年上限） |
| CIV-09 | 改朝清理 | 换君/改朝后无旧官席/旧临时加成；读旧档再推进年度结算时间单调 |
| CIV-10 | 命名 | 同种子两次生成同名同 `Meaning`；改名不改其他系统随机；重名三级兜底；中文/音节两库皆可 |
| CIV-11 | 文化/技艺传播 | 同一次接触双向只耗一次随机；只抽小组/≤64 对；`SkillLearned` 带 `from` 因果 |
| CIV-12 | 跨版本重映射 | 删并国家/易主/改名后，战争/条约/编年史引用经 `remap` 无悬空；手写/玩家记录 `auto=false` 不被覆盖 |

---

## 3. 经济：T0→T3 分层（库存池 → 市场 → 贸易与 Coin → 财政）

### 3.1 原则与分层（D-05 / 专题 09）

**一句话**：先做 T0「聚落库存池 + 数据配方 + 最低库存派单」，再按 40 tick 周期叠加 T1 每聚落 `Market` 与供需反馈价格、T2 价差商队与 Coin、T3 税—国库—稳定度；**不做一般均衡**；价格是平滑反馈环；**运行期经济必须 tick**（Veloren 的离线冻结经济只作开局预热与历史生成）。

| 层 | 内容 | 关键机制 | 何时启用（里程碑） | 预算/周期 |
|---|---|---|---|---|
| **T0** | 库存与补货 | `floor/target/ceiling`、`held/reserved/free`、四条 `trusted_inbound` 过滤、`RecipeDef`+`RecipeState`、最低库存派单 `plan_restock`、按人配额 `distribute_food`、饥荒状态机、救济 | M9 即有（草案 08 §2） | 见 §1.6 `BUD-CYC` 子分配 `[推断]`（`〔R0:C-04/BUD-CYC、STG-7〕`） |
| **T1** | 每聚落市场与价格 | 16 商品定长 `GoodMap`；Q12 定点 `price`/`ema_price`/`confidence`（置信度 `+410 Q12/周期`，`R0-DEC-05`）；`exp_pb/act_pb` 双概率出清；`DELAY=0.1`；需求看昨日价；消费 2 层（生存/发展） | M10（有剩余产品与跨聚落贸易时） | 见 §1.6 `BUD-CYC` 子分配（≤200 市场）`[推断]` |
| **T2** | 贸易路线、商队、Coin | `TradeRoute`（距离/地形/容量/关税/风险）；价差 > 运输+关税+风险才发车；`volume` 温和调整；在途 `TradeCaravan` 抵达才入账；传播挂“交付回执”；`Coin` 作普通商品；工资 | M11（两聚落有稳定价差） | 稀疏邻接表；每路线每周期 ≤1 次发车 |
| **T3** | 税收—国库—稳定度 | `TaxPolicy`（人头/土地/贸易/关税）→ `Treasury` → 预算（军费/工程/救济/祭祀/俸禄）→ 稳定度（惯性 0.8/0.2 + 连续管道）；税负过高→忠诚降、迁徙/逃亡增；`treasury<0`→`Debt/Bankruptcy` | M12 政权建立后 | 400 tick 年度（`TAX` 0x0071 周期 40 记账、`YEAR_LEDGER` 0x0075 年度结算）；摊帧 `[推断]` |

**总原则**：① 经济是“慢系统”，只挂 40/400 tick 周期；② 周期内“昨日输入冻结”，所有“旧值/新值”成对保存、算完统一 swap，避免同周期顺序耦合（Alice 的 `expected/actual` 更新顺序坑）；③ 商品/库存/价格全部整数或定点，`f32` 不参与裁决；④ 随机只来自 R0 `stream(world_seed, sys, entity, tick, salt)`，本册经济用 `SystemId::{ECONOMY 0x0068, TRADE 0x0067, SETTLEMENT 0x0065, TAX 0x0071, JOB_EXEC 0x0053}`（〔R0:C-02/SYS-*、HASH-01〕；无 `MARKET/PRICE/ECON_JOB/RECIPE_PROD` 等自造名）。

### 3.2 T0：库存池、保管视图、配方与最低库存派单

**保管（custody）与市场的关系**：`custody` 的 `held/reserved/free` 是库存唯一事实；`Market.goods[g].stock` 是 custody 的汇总视图（每周期回填并校验 `Σ custody.held == market.stock + transit`），**禁止两套账**（专题 09 避坑 12）。`trusted_inbound` 四条过滤缺一不可：承运者存活、未取消、已接受、终点匹配（`草案:08-文明经济与政权.md:77-88`）。

```rust
// 来源：草案 08 §2 plan_restock（保留四过滤 + floor/target/ceiling）
fn plan_restock(world: &World, sid: SettlementId) -> Vec<JobId> {
    let s = &world.settlements[sid]; let mut out = Vec::new();
    for p in world.data.stock_policy(s.stock_policy) {            // 按 ItemKind 升序
        let lvl = s.derived.stock[p.kind];                         // held/reserved/free 派生
        let projected = lvl.free + trusted_inbound(world, s.storehouse, p.kind);
        if projected < p.floor {                                   // floor 只约束“新开工”
            let want = p.target.saturating_sub(projected).min(p.ceiling.saturating_sub(lvl.held));
            if want > 0 { out.push(make_supply_job(world, sid, p.kind, want)); }
        }
    }
    out
}
fn trusted_inbound(w: &World, site: Location, kind: ItemKind) -> u32 {
    w.custody.transfers()
        .filter(|t| matches!(t.to, Location::Site(s) if s == site))
        .filter(|t| matches!(t.status, TransferStatus::Accepted))  // 排队申请不算
        .filter(|t| w.roster.is_alive(t.carrier))                  // 死人不留货
        .filter(|t| !t.cancelled)                                  // 撤回车队不算
        .filter(|t| t.kind == kind)
        .map(|t| t.request - t.delivered).sum()
}
```

**配方（数据驱动，统一效率接口）**：

```rust
pub struct RecipeDef { pub id: RecipeId, pub inputs: &'static [(Good, u16)], pub outputs: &'static [(Good, u16)],
    pub byproducts: &'static [(Good, u16, u16)],      // (good, qty, prob_bp)
    pub facility: Option<BuildId>, pub work_ticks: u16, pub requires_tool: Option<Good>,
    pub requires_tech: Option<TechId>, pub eff_rule: EffRule /* AllMin | Any */ }
pub struct RecipeState { pub recipe: RecipeId, pub progress_q16: u32, pub efficiency_q16: u16, pub output_full: bool }
// 来源 mindustry BuildingComp.java:1950-2011：效率 = 必需消费者最小值；仅效率 > 0 才扣料
fn tick_recipe(b: &mut RecipeState, def: &RecipeDef, w: &World, dt: u16) {
    let eff = min_required_efficiency(b, def, w);              // 输入/工具/工人/电力（若有）
    b.efficiency_q16 = eff;
    if eff == 0 || b.output_full { return }                    // 输出满：进度保留、不丢料、断电进度冻结
    b.progress_q16 = b.progress_q16.saturating_add((eff as u32 * dt as u32 * 65536 / def.work_ticks as u32) as u32);
    if b.progress_q16 >= 65536 && inputs_available(w, def) {
        consume_inputs(w, def); produce_outputs(w, def, eff); b.progress_q16 = 0;
        // 副产物逐项 chance(prob_bp, 10000)
    }
}
```

**最低库存派单（T0 的“AI 经济”）**：保留草案的 `plan_restock` + 配方驱动；若需要“工坊自己找活”（更多工坊/物品时），可叠加 `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260` 的简化版：缺口 `diff = floor − projected`；`diff = max(1, diff / multiplier)`；每工坊限流 `per_ws = min(max(1, diff/|ws|), 10)`；按 `(物品, 来源)` 成对计数（不要用全部伐木作业抵扣每种树产物）；缺料不丢单（挂起/退队并记事件，反例 `09-goblin-camp:Source/Mechanism/Construction.cpp:795-866` 的 `pop_front` 丢单）；确定性过排用 `rng.below(10) < 8` 代替全局随机。

**食物与饥荒（草案 08 §2，不动结构）**：`disposable = held − reserved`；`quota = disposable / pop` 向下取整，余数留仓；`short = need − quota`；状态机 `None →(short>0) Watch(1) →(再两次 short) Famine(n)`；`Watch` 遇 `short==0` 递减回 `None`；**`Famine` 只能由救济送达退出**（置 `Watch(0)`，`Fact::ReliefDelivered`），且**救济送达才加忠诚**（承诺/发车/在途不加）。灾害与农业上游（干旱、蝗灾、瘟疫）见 §4.6 与 `research-weather-disaster-powers.md` §3.8–§3.9；它们只提供“减产 → `short`”与“瘟疫目标人口”，不另建第二套饥荒/疫情账。

### 3.3 T1：每聚落 `Market` 与供需反馈价格

**市场单元 = 聚落**（不是每个体；家庭/个人只在下单与口粮分配时出现；城市内按阶层/职业小数组 ≤8 类聚合需求与劳动供给）。**16 商品定长 `GoodMap`**（零堆分配、可 `memcpy` 存档，来源 Veloren `map_types.rs:25-120`）：首批 `Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank, Stone, Ore, Ingot, Tool, Weapon, Cloth, Coin, Luxury`（专题 09 P9；可调整但加载期固定）。

```rust
pub const GOOD_COUNT: usize = 16;
#[derive(Clone, Copy, Default)] pub struct GoodMap<T>([T; GOOD_COUNT]);
#[derive(Clone, Copy, Default)] pub struct Price(pub i64);   // i64 Q12；范围 [1, 2^24]（〔R0:C-03/TYPE-35〕）
#[derive(Clone, Copy, Default)] pub struct MarketGood {
    pub stock: i32, pub reserved: i32, pub price: Price, pub ema_price: Price,
    pub confidence_q12: u16, pub exp_pb_q16: u16, pub act_pb_q16: u16,   // R0-DEC-05: +410 Q12/周期
    pub demand: i32, pub supply: i32,          // 本周期冻结的昨日/本周期量
}
pub struct Market { pub goods: GoodMap<MarketGood>, pub labor: [LaborBand; 5], /* 可选；工资也可简化 */
                    pub fee_paid: u32, pub tariff_in: u16, pub tariff_out: u16 }   // ≈ 0.8–1.0 KiB/聚落
```

**价格更新（alice `price.hpp:13-51` 的整数定点版；商品 `SPEED=0.02`、`SMOOTH=0.0075`）**：每 40 tick 在周期末尾（需求 → 出清 → 满意度 → 劳动 → 生产 → 收入 → 税 → 价格）执行；**需求看的是昨日价格**；先算 `ratio` 再写，避免自污染（`17-project-alice:src/economy/economy.cpp:5776-5787`）。

```text
// Q12 定点：Price(i64) 代表 price*4096（i64 Q12）；范围 [1, 2^24]（〔R0:C-03/TYPE-35〕；对应 alice [1e-6, 1e6] 的简化）
fn expm1_trunc_q12(x_q12: i32) -> i32 {            // x ∈ [-4096, 4096]；三次截断 (1+(0.5+x/6)x)x；查表更稳
    // 推荐实现：expm1_lut[2049]（u16），索引 = x+4096；避免任何浮点
    EXP_M1_LUT[(x_q12 + 4096).clamp(0, 4096) as usize] as i32
}
fn price_change_q12(cur: Price, supply: i32, demand: i32) -> (Price /*next*/, u16 /*new_conf*/) {
    const SPEED_Q16: i64 = 1311;                   // 0.02 * 65536 ≈ 1311
    const SMOOTH: i64 = 2;                         // 0.0075*256→整数尺度：s = supply*256 + 2, d = demand*256 + 2（示意）
    let s = supply as i64 * 256 + SMOOTH; let d = demand as i64 * 256 + SMOOTH;
    let p_sell = ((d * 4096) / s).min(4096);       // 买方成交概率 Q12 = min(demand/supply,1) 的反向定义见注
    let p_buy  = ((s * 4096) / d).min(4096);
    let x = p_sell - p_buy;                        // ∈ [-4096, 4096]
    let delta = expm1_trunc_q12(x as i32) as i64;  // Q12
    let next = cur.0 + (cur.0 * delta / 4096) * SPEED_Q16 / 65536;
    let next = next.clamp(1, 1 << 24);             // Price(i64) 范围 [1, 2^24]
    // confidence (R0-DEC-05): conf_q12 = clamp(conf_q12 * min(r,1/r) + 410, 1, 4096)；每 40 tick 周期 +410，
    //   10 周期/年回满 4096（等价原 +1/365 日）；r = old/next 先算再写；预模拟加速 ×3 仅调试
    (Price(next), conf)
}
// 注：alice 原文 p_sell = min(demand/supply,1)（“卖方成交概率”），p_buy = min(supply/demand,1)；
//     x = p_sell - p_buy：供>求 → demand/supply<1、supply/demand=1 → x<0 → 降价；供<求 → x>0 → 涨价。
//     实现时以 Q12 比较：“d/s < 1 ? d*4096/s : 4096”；上面的 s/d 赋值只示意符号，落地用 alice 原式并配金值测试。
```

**市场出清（期望/实际双概率）**：`actual_pb = min(1, supply/demand)`（供 0 → 0）、`actual_ps = min(1, demand/supply)`；`new_exp_pb = min(1, (agg_supply + 0.25)/(agg_demand + 0.25))`；`exp_pb = old*DELAY + new*(1−DELAY)`，`DELAY=0.1`；`consumption = actual_pb × demand`；买不到的按层级（生存 → 发展）退预算；满意度 `sat = sat*0.999 + gain*0.001` 的整数近似（`17-project-alice:src/economy/economy.cpp:4338-4367`）。**周期顺序不可换**：需求 → 出清 → 退款/利润 → 满意度 → 劳动供给 → 就业/岗位 → 生产（扣投入/产出）→ 收入 → 税/关税 → 需求权重漂移 → 价格更新；实现上用“`struct EconTickInput { … }` 冻结输入 + `EconTickOut` 输出 + 最后 `swap`”。

**工资与岗位（简化，不走完整劳动市场）**：岗位需求 `Δ = clamp((profit − wage)/wage, −0.1, +0.1) × base`（或更简单的 `岗位数 = ceil(缺口 / 每岗产出)`）；工资 `wage = base × (1 + 缺口系数)` 或按 `Coin`/粮支付；`sat < 0.7` 不扩招（保留 alice 门槛）；欠薪产生 `Thought` → 罢工/离职（`08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528`）。T1 可先不做工资，岗位由 T0 工单驱动。

### 3.4 T2：贸易路线、商队、Coin

**路线触发**：`diff = price_b[g] − price_a[g]`；`unit_cost = dist_km × terrain_mult × (1 + loss_per_km) + tariff_bp/10000 × price_b + risk_premium`；`diff > unit_cost` 才增发，`target_vol = min(capacity_left, min(unconsumed_a, want_b))`；`vol += 0.01 × (0.1 + 0.001·vol) × (diff − unit_cost)/max(price_a, eps)`；价差消失 `vol *= 0.95`（alice `economy_trade_routes.cpp:165-312` 的温和调量）。每 40 tick 经济周期内每路线最多 1 支商队（`ECONOMY` 0x0068 周期 40 定价/发车判定；`TRADE` 0x0067 周期 16 维护路线与编单；〔R0:C-02/SYS-0067/0068〕）；商队是 07 章真实载具/搬运者（`transfer` 守恒，抵达才入账）；**传播挂在“交付回执”**：技术/文化/信仰/疫病各判定一次（`草案:08-文明经济与政权.md:176,198`；`research-weather-disaster-powers.md` §3.9 的瘟疫经回执传播 `0.04/到达`）。

```rust
pub struct TradeRoute { pub id: RouteId, pub a: SettlementId, pub b: SettlementId, pub dist_km: u16,
    pub terrain_mult_q8: u16, pub capacity: u16, pub tariff_bp: u16, pub risk_q8: u16,
    pub volume: GoodMap<u16>, pub last_profit_q12: GoodMap<i32>, pub active: bool, pub last_run: Tick }
pub struct TradeCaravan { pub route: RouteId, pub cargo: GoodMap<i32>, pub depart_tick: u64,
                          pub return_tick: u64, pub status: CaravanStatus }
```

- **贸易网络存储**：只用稀疏邻接表（每条存在路线一条）；**禁止** Alice 式 `O(nation²)` 国家×国家贸易矩阵（`17-project-alice:src/economy/economy.cpp:3121`；专题 09 避坑 14）。200 国规模下按“有路线/接壤”稀疏建表。
- **FMG 纯函数参考**（仅用于无商队微观模拟的轻量档/开局价格）：`price = list × ((depth + demand)/(depth + supply))²`，`floor=0.02·list`、`ceil=5·list`、市场毛利 `min(0.5, 0.035·sqrt(1+fee/35))`（`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`）。固定 6 tick 一回合的确定性战斗/商队可作离线历史。
- **Coin**：作为 `Good::Coin` 参与库存/携带/运输/交易（Veloren 把 Coin 并入同一价值迭代，`16-veloren:world/src/site/economy/mod.rs:886-910`）；无货币总量目标、无汇率、无通胀指数；允许“粮本位/以物易物”作为无 Coin 开局与缺钱兜底；可选 `Mint` 议案（消耗 ingot → Coin，收铸币税 `[推断]`）。**不照抄** Veloren“运行期不 tick、全城同价”（`16-veloren:world/src/lib.rs:169-171` 空 tick；`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md`）。

### 3.5 T3：税收—国库—稳定度

```rust
pub struct TaxPolicy { pub poll_bp: u16, pub land_bp: u16, pub trade_bp: u16, pub tariff_bp: u16 } // 基点；总税率 0..=3000（0–30%）
pub struct Treasury { pub coin: i64, pub income_year: i64, pub spent_year: i64, pub tax_base: i64,
                      pub debt: i64, pub stability: i16 }
```

- **征收**：`TAX`（0x0071）每 40 tick（账期月）计税入账（只读已入账库存），`YEAR_LEDGER`（0x0075）每 400 tick（年）年度结算/年报/预算（〔R0:C-02/SYS-0071/0075〕）：人头税（成年成员数 × 额）、土地/产出税（聚落年产出），贸易税（路线流量），关税（过境货值）；走 `TaxLedger` 记录 `(tick, realm, settlement, kind, basis, rate_bp, amount, evidence_route_or_build)`，**每笔可对账**（`research-humans-labor-civ-economy.md` §4.7(e)）；国库支出：军费 `Army.supply`、工程 `commission`、救济 `Relief`、祭祀/节庆、官员俸禄。
- **反馈**：税率过高 → `loyalty`/`stability` 下降、迁徙/逃亡意愿上升、税基萎缩；`treasury < 0` → `Debt`/`Bankruptcy`（减稳定、裁军、加税议案）；稳定度管道（§2.4）输出税收乘数 `1 + (stability − 50) × 0.004` 与忠诚加算 `(stability − 50) × 0.4`。
- **救济与饥荒耦合**：Famine 状态只能由 `Relief` 送达退；救济预算从 `Treasury` 走 `transfer`（真实运粮）或直接账务 + `transfer` 双记。

### 3.6 人口、劳动力、迁徙与经济的接口

- **聚落人口统计 `Demography`**（每 40 tick 由 `recompute` 派生，不另存独立事实）：`pop, households, births, deaths, immigrants, emigrants, age_cohorts[5], workforce, dependents, crowding_permille, food_surplus_days, growth_rate_permille`（研究稿 §4.6）。
- **迁徙三合一**（借鉴 `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:632-698` 的推力/拉力思想，但陆路用本作多步成本路径）：类型 `Colony`（政权拓荒）、`Chain`（亲属链式）、`Refugee`（战争/饥荒/灾害）、`Nomad`（游牧随季节）、`Exodus`（亡国遗民）；每种写 `Fact::Migrate`（重要级），到达由 06 章家庭迁居状态机落地为具名个体；统计群体（单位）的迁徙只改聚落 `Demography` 与抽样迁移事件。
- **闭式人口**（`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390-451`、`CellGroup.cs:2393-2476`）只用于 L3 离线摘要器与开局 500 年历史预演，**不用于运行期名册**。
- **生态/气候接口**：农业产出读 `npp`/`season`/`weather`；干旱/蝗灾/瘟疫只提供上游输入（§4.6），经济侧只认 `short`（缺口）与 `target_pop`（瘟疫）。

### 3.7 参数表（原始值 → 自研建议）

| 参数 | 原始值 / 来源 | 自研建议（`[推断]`） |
|---|---|---|
| 经济周期 | 40 tick = 1 账期月（草案 08 §2；〔R0:C-02/SYS-0068〕） | 保持 40 tick；价格/出清/税每周期一次；10 周期/年 |
| 价格速度 / 加性平滑 | 0.02 / 0.0075（`17-project-alice:src/economy/price.hpp:59-88`） | 0.02 / 0.0075；先调 speed |
| 劳动价格速度 / 平滑 | 0.02 / 1.0 | 0.02 / 1.0；工资可改用岗位缺口线性近似 |
| 价格范围 | `[1e-12, 1e12]` | Q12 夹 `[1, 2^24]` |
| 置信度 | 原 `+1/365` 每日 | **`R0-DEC-05`：`+410 Q12/经济周期`**（40 tick/周期，10 周期/年回满 4096；`C-02/SYS-0068`；参数入 `wb_data` 并计入 `data_hash`）；Q12 实现 clamp `[1, 4096]`；预模拟加速 ×3 仅调试；仅 UI/调试，不参与硬门 |
| 期望概率平滑 `DELAY` | 0.1（`alice_sat_delay_factor`） | 0.1；周期变长可 0.2 |
| 商品数 | veloren 24；本作首批 16 | `GOOD_COUNT=16`，上限 24 |
| 库存策略 | 草案 08 `floor/target/ceiling`（如 Grain 40/120/240） | 保留 + `reserved` 不计 free |
| 工坊排队上限 | 10/工坊（goblin） | 同；另加“每物品全局排队上限” |
| 短缺折算 | `max(1, diff/multiplier)` | 保留；过排概率 20%（确定性 rng） |
| 工作匹配截断 | 每优先级每类 20、行不限（goblin） | 行、列都 ≤20/32；贪心回退；预留 TTL 60–120 s（`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23`） |
| 路线/关税/风险 | `diff > 运输+关税+风险`；FMG 0/5%/20%/30%/禁运 | 保留；单路线每周期 ≤1 次发车；关税按 §2.5 表 |
| 税率 | 0–30%；稳定度 `0.8/0.2`、税收乘 `1+(stab−50)*0.004` | 同；基点制；债务/破产阈值另配 |
| 预模拟 | alice 730 天（NDEBUG 跑 730、debug 2 步，`economy.cpp:1051-1070`）；veloren 2000 步×90 天=500 年 | 开局可选 200–800 步（每步=1 周期，纯配置、不依赖构建宏），预算 10–200 ms `[推断]` |
| 粮食/口粮 | `disposable = held − reserved`；`quota = disposable/pop` | 保留；`short>0` 只推饥荒状态机，不直接扣人 |

### 3.8 经济 A/B/C 权衡矩阵

| 维度 | T0 无价库存驱动（首选起步） | T1 动态供需反馈价（首选运行期） | 冻结价（Veloren/FMG，仅生成期/离线） | 一般均衡/全管线（Alice 47 阶段，不采用） |
|---|---|---|---|---|
| 玩家改供需能否反馈 | 仅阈值 | ✓ 平滑反馈 | ✗ | ✓ |
| 确定性/可测 | ✓ 最易 | ✓ 定点+固定顺序 | ✓ | ⚠️ 6913 行/上百 defines，调参债 |
| 何时用 | P1 首版、所有规模起点 | 有剩余产品与贸易 | 开局历史/世界观生成 | 不照抄 |
| 参考 | `09-goblin-camp`、草案 08 §2 | `17-project-alice` 简化、`04-songs-of-foss` | `16-veloren`、`25-fantasy-map-generator` | — |

| 维度 | 任务式搬运 + 预留（首选主世界） | 旗路网（Widelands，仅干线可选） | 传送带（Mindustry，仅工厂子玩法） |
|---|---|---|---|
| 适配 4 m 瓦片上帝模拟 | ✓ 与 Job 同构 | ⚠️ 仅仓库—工地固定干线 ≥50 搬运者 | ✗ 每格物流状态爆预算 |
| 复杂度/死锁面 | 低（预留 TTL 60–120 s） | 高（合并即时/分裂延迟 200 ms） | 中（仅局部） |
| 参考 | `06-rim-rs`、`10-project-porcupine` | `13-widelands:src/economy/economy.cc:1370-1389` | `12-mindustry` |

### 3.9 预算与验收

- **预算**：见 §1.6 表（价格 0.05、补货/分配 0.08、税 0.05 摊帧）；`bench_price_200x8 < 0.08 ms/周期`；`bench_restock_200 < 0.08 ms/40 tick` `[推断]`；预模拟 ≤200 ms；内存：`Market ≈ 1 KiB × 2,000 聚落 = 2 MiB`、`RecipeState 16 B × 50,000 建筑 = 0.8 MiB`、`TradeRoute 140 B × 10,000 = 1.4 MiB`、`TradeCaravan 100 B × 2,000 = 0.2 MiB`（专题 09 P9）。
- **验收用例**（进 `wb_sim/tests/econ.rs`）：
  1. **守恒**：`Σ custody.held == market.stock + transit`；`transfer` 发出量 = 已交付 + 在途 + 损耗（有事件记录的）；工资/税/救济贴合 `TaxLedger`。
  2. **补货四过滤**：`inbound_excludes_dead_carrier` / `inbound_excludes_cancelled` / `inbound_excludes_queued` / 终点不匹配，各打掉一条断言补货量变化（草案 08 §2）。
  3. **截止点**：`delivery_at_step_40_counts`（阶段 6 前落仓计入本周期）与 `delivery_after_settlement_waits`（之后入下一周期）（草案 08 §2）。
  4. **价格**：手算金值（供 2 求 1 → 降价；供 1 求 2 → 涨价）；`x=±1` 不爆炸；`confidence` 先算 ratio 再写；`exp_pb` 平滑方向正确；确定性：同种子两次 400 tick 市场哈希一致。
  5. **饥荒**：`Watch→Famine→Relief→Watch(0)`；未送达救济不加忠诚；`short>0` 不直接减员。
  6. **配方**：缺输入效率 0、进度冻结；输出满进度保留；副产物概率和 ≤10000 bp；加载期校验设施/物品/科技存在。
  7. **贸易**：价差低于成本不发车；抵达回执才入账并传播；单路线每周期 ≤1 车；禁运国不生成路线。
  8. **税/稳定度**：税率上调 N 年后收入先升后降（税基流失）；`treasury<0` 触发债务；稳定度税收乘数在 0/50/100 三点为 0.8/1.0/1.2。
  9. **反例回归**：`surplus` 不重复计入库存（测试：库存 100、产出 0、需求 50 → surplus=50）；不因 `NDEBUG` 分支出不同初值；无全局 `rand()`/`Random::Generate`。

---

## 4. 生态与演化：三层生态（物种目录 + 植被/NPP 慢层 + Auto-Evo-lite）

### 4.1 三层总览与“不做什么”

**结论（D-07 / 专题 10）**：采用三层生态——① **物种目录 + 可遗传表型变异**（`SpeciesPrototype` 数据表 + `evolve_from` 加权 DAG + `GenomeLite` 表型带）承载数百种生物；② **植被功能型 + NPP 慢层**（4 类 PFT 派生、每季重算粗格 NPP、承载力缓存、演替状态机与迟滞相变）；③ **仅离屏/后台的年度/代际 Auto-Evo-lite**（5–8 个压力、生态位树硬约束剪枝 + 相对分、叶能量→人口、定向小突变；**默认关闭，仅作可选显式种子层**）。随机统一 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生 + 入档 PRNG 子流。**CPU 为权威**，GPU 只做视觉物理层；不做实时逐个体完整演化，不做 GPU 神经/基因组演化（`24-alien` 仅作远期实验室模式，不入主存档），不做运行期 Lotka–Volterra 连续方程当主生态。

**为什么分账**：实时局内个体模拟（位置/碰撞/玩家行为）与代际推演（覆盖率/可解释/数秒完成）目标函数不同；混在一起会导致每次击杀触发全图重评、账面与眼前实体漂移（专题 10 共识 1）。`23-thrive` 的 `AutoEvoRun` 状态机（`GatheringInfo→Stepping→Ended`，`23-thrive:src/auto-evo/AutoEvoRun.cs:72-89`）、`04-songs-of-foss` 的“生成期求气候 + 运行期线性弛豫”（`04-songs-of-foss:sote/game/entities/world.lua:412-415`）、`02-gaia-maker` 的“每格存量 + 加权演化表”（`02-gaia-maker:src/planet/animal.rs:44-158`）都是同一思路。

**三层边界**：

| 层 | 对象/数据 | 权威落点 | 频率 | 是否进 `world_hash` |
|---|---|---|---|---|
| L-A 物种目录 + 表型 | `SpeciesPrototype`（数据表，只读）；`SpeciesVariant{id, species, lineage, genome, traits, generation, extinct}`；`GenomeLite = [i8;12] + u16 特性位` | `wb_data` + `wb_sim::eco` 变体表 | 目录加载期；变异在个体出生/代际/Auto-Evo 时 | 变体表（已生成实例）是；目录由 `content_hash` 覆盖 |
| L-B 植被/NPP 慢层 | `TerrainBase.veg/tree/biome`（热层）；`EcoDynamic{recover,grazed}`（暖层 64×64）；`ClimateGrid.npp`（粗格冷层）；`RegionEcology.stocks`（区域存量） | `wb_world` + `wb_sim::eco` | 植被再生 10 tick（活跃块）；演替/承载量 100 tick（季）；NPP 每季；生态事件 100/400 tick | 热/暖层是；`ClimateGrid`/缓存派生否 |
| L-C Auto-Evo-lite | `NicheNode` 扁平数组、`EvolutionJob`、`ExternalEffect` | `wb_sim::eco`（阶段 7 `Cycle` 的 `EVO` 0x0076，`BUD-CYC`；以固定工作量分片的后台/可取消任务执行） | **周期 400 tick（1 年，可经 `freq.ron` overlay 配长）；默认关（`enabled=false`）** | 结果（变体表/存量/灭绝墓碑）是；树缓存可重建；〔R0:C-02/SYS-0076〕 |

### 4.2 物种目录与表型变异（数百物种的最低成本路线）

```rust
// 专题 10 §10.10；ID 用稳定字符串或单调 u32；随机一律 hash(worldSeed, Purpose, generation, region, species, sub)
pub struct SpeciesPrototype {
    pub id: SpeciesId, pub name_key: LocalKey, pub archetype: ArchetypeId,  // 植物/食草/食肉/杂食/分解者/寄生
    pub diet: DietMask, pub habitat: BiomeMask, pub temp_range: (i8, i8), pub body: BodyParams,
    pub behavior: BehaviorParams,                     // 速度/警觉/群居/领地/繁殖阈值（与实体 AI 共用同一组上限）
    pub evolve_from: SmallVec<(SpeciesId, u16)>,      // 加权演化 DAG（空=顶端；概率跳转的父节点权重）
    pub variant_bands: VariantBands,                  // 允许变异的 8–12 个连续性状上下限
    pub capacity: (u16 /*per_cell Q10*/, u32 /*global_cap*/), pub min_viable_pop: u16, pub extinct_threshold: u16,
}
pub struct SpeciesVariant {
    pub id: VariantId, pub species: SpeciesId, pub lineage: LineageId,
    pub genome: GenomeLite,                           // [i8; 12] 连续性状（速度/体型/食性宽度/耐温/攻击/防御/繁殖阈值/警觉/群居/寿命/代谢/伪装）
    pub traits: SmallVec<TraitId>, pub generation: u32, pub extinct: bool, pub parent_variant: Option<VariantId>,
}
pub struct ExternalEffect { pub variant: VariantId, pub region: RegionId, pub coeff: i16, pub constant: i32,
                            pub reason: EffectReason }   // 局内击杀/繁殖/神力改种群 → 下轮 Auto-Evo 前合并
```

- **目录内容（M-01 / M-04）**：**档位容量** C0=40 种/≈1,000 规则、C1=150/5,000、C2=300+/10,000（`〔R0:C-04/TIER-01…03〕`、基准 `PB-07a…c`）；**里程碑门槛** 首批 40 → 二批 ≥120 → 三批 300–500（120 为最低门槛、C1 容量 150 给余量）；**编译后可求值规则** 20,000–50,000（模板×标签展开，非手写），基准档 C2 至少 10k、最终以 20k 为达标线（`SHARED_CONTEXT.md` §9 M-01）。每个原型是“一行属性”而非一个模块（`01-ashfolk:docs/plan.md:685-694` 的“数据表而非模块”原则）。`evolve_from` 是加权 DAG：**权威文件为 `assets/species/_lineage.ron`，与 `SpeciesPrototype.evolve_from` 双向校验（M-04）**；只有命中数据表里的父→子边，才可能演化出目标物种（`02-gaia-maker:src/planet/sim.rs:198-240`；基线概率 `0.01 × 滑块`，`needed_evo_exp=100`，`assets/planet.params.ron:200-217`）。
- **“物种”与“变体”边界（防物种爆炸）**：默认变异只产生 `VariantId`（沿用父 `SpeciesId`，就地继承）；只有**食性跨档、栖息地跨档、体型跨档**（或累计 `GenomeLite` 距离 ≥ 阈值 0.25，借鉴 `24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599` 的 `newLineageThreshold`）才新建 `SpeciesId` 并写永久编年史（“某地出现新物种”）。物种总数设上限（默认 512，含变体 2,048）；灭绝物种保留**墓碑**（ID + 摘要 + 最后出现 tick）N 代后归档释放槽位（`24-alien` 的 stats 只删历史、`27-neighborly` 只 `deactivate` 不销毁都是反例，专题 10 避坑 13）。
- **表型代价闭环**：8–12 个连续性状每一项都必须有玩法回路与代价（速度↔代谢、体型↔食物需求、攻击↔繁殖阈值、耐温↔栖息地宽度、警觉↔群居、寿命↔成熟期）；UI 点开变体显示“差异项 + 原因”（专题 10 避坑 15）。性状是否可遗传与在何处生效由 `variant_bands` 限定，不能“全开放”（ALIEN 难平衡）也不能“只换皮”。
- **个体层**：在场/被点选/精英个体引用 `VariantId` + `GenomeLite` 的实例化；出生时按父代基因组 + `stream(world_seed, SystemId::ECOLOGY (0x0060), entity = parent_variant, tick, salt = SaltTag::VariantMut)` 做小变异（±1–2 档，概率可配；`〔R0:C-02/HASH-01〕`）；死亡/繁殖/被击杀写 `ExternalEffect` 与事件（§4.5）。

### 4.3 植被功能型、演替与 NPP 慢层

**(a) PFT 不额外占每格字节**：用派生函数 `pft_mix(biome, veg, tree) -> [u8;4]`（草/灌木/针叶/阔叶权重，0–255 归一）供生态（食草食物、NPP）与渲染（色板）查询；参数在 `biomes.ron`（每群系 4 个基础权重 + 由 `tree` 调整针叶/阔叶比）。`04-songs-of-foss` 四功能型乘子模型与月度弛豫 `v += (ideal − v)×0.005`（e 折 ≈16.7 年，`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-60`、`04-songs-of-foss:sote/game/entities/world.lua:412-415`）；本作 `veg` 再生按第 02 册/〔R0:C-02/SYS-0061 `VEGETATION`、周期 10、`IdMod(活跃块)`〕的每 10 tick 增量（更快、适合游戏节奏），PFT 只做派生（不新增每格字节；`〔R0:C-01/H-07/H-08〕`）。**群系表（M-02，维持 D-07）**：`04-songs-of-foss` 的 42 个群系有序表实为“后匹配覆盖前者”（`rocky-wasteland` 必须首位；`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`、`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`）；自研**采用后者覆盖**——`priority` **升序**匹配，无条件兜底 `meadow`/`rocky-wasteland` 置首 `priority=0`，命中继续、**后匹配覆盖前者**；加载期校验可达性/唯一 priority/遮蔽报告（`SHARED_CONTEXT.md` §9 M-02；04 章 §2.6 为 owner 写法）。**不得写成“priority 降序 + 命中即 `break`”**。

**(b) 演替状态机（融合 recover 规则 + 迟滞相变 + 顶极哈希思想）**：

```rust
// state[7:4] = stage（0 稳定；1..=7 退化链深度；8..=15 恢复阶段；〔R0:C-01/STATE-03〕）；暖层 EcoDynamic.recover: u8 = 剩余季度（〔R0:C-01/W-01〕64×64 懒分配）
pub fn succession_tick(cell: &mut CellFields, warm: &mut ChunkWarm, biome_def: &BiomeDef, tick: Tick) {
    if tick.0 % 100 != 0 { return }                       // 每季一次（100 tick）
    if let Some(r) = warm.recover_mut(cell.idx) {
        if *r > 0 { *r -= 1; if *r == 0 { /* 恢复完成：stage→0，biome 回原类型或按规则升级 */ } }
    }
    // 退化：moist 连续 2 季 < degrade_moist → stage += 1（≤7），biome 走 degrade_to
    // 恢复：焦土/退化格若 seed_bank 命中或 6 格内有成熟同类林 → stage = 8 +…，recover = years_to_mature×4（≤20）
    // 迟滞：退化需连续 2 季低湿；恢复需 moist ≥ degrade_moist+20 连续 2 季；recover>0 期间不参与退化判定
    // 风媒补种：未留种焦土且 6 格内有成熟同类林 → 每季 chance(100, 1000) 补种，recover = years_to_mature×2，stage=12
}
```

- 参数：`years_to_mature ≤ 5` → `recover ≤ 20` 季度（u8 安全）；`seed_bank`（针叶 0.60、阔叶 0.45、雨林 0.35、草甸 1.0，草案 04 §4.1）；`LONGEST_RECOVERY_DAYS=72` 作为顶极上限参考（`01-ashfolk:src/simulation/nature/succession.ts:25-34,72,185-193`）；火后留种：熄灭时 `seeded = chance(biome.seed_bank)` 成功 `recover = years_to_mature×4, stage=8`，失败 `stage=1` 走 `degrade_to`；中途再着火 `recover=0` 按失败处理；火/水/冰权威仍归第 02 册 `state`/`Burns`/`water`。
- **扫描方式**：只扫活跃块 + `recovering` 活跃集；`01-ashfolk` 用 `visitBudget += days×recovering.size×2×pace` 的访问预算，本作等价为“每 tick ≤ 固定行/块数 + 游标续跑”（`PERF_BUDGET.md` §3.6）；远区不活跃块走“远区积分推进”（每 8 tick 错相闭合积分，被激活时 `catch_up`），只看模拟状态不看相机（D-02/C-03）。

**(c) NPP 与承载力（整数化，替换 `f32` 乘积）**：

```rust
// 0..=1024 定点 Q10；范围拟合查表（64 项 u16 LUT + 整数线性插值）
pub fn range_fit_q10(x: u16, lo: u16, hi: u16) -> u16;       // 区间内 1024，区间外线性降到 0
pub fn habitat_score_q10(sp: &SpeciesDef, v: &CellView) -> u16 {
    if !sp.habitat.contains(&v.biome) { return 0 }
    let a = range_fit_q10(v.moist as u16, sp.moist_fit.0, sp.moist_fit.1);
    let b = range_fit_q10((v.temp + 60) as u16, (sp.temp_range.0 + 60) as u16, (sp.temp_range.1 + 60) as u16);
    let c = range_fit_q10(v.veg as u16, sp.veg_fit.0, sp.veg_fit.1);
    let d = range_fit_q10(v.depth as u16, sp.depth_fit.0, sp.depth_fit.1);
    (((a * b) >> 10) * ((c * d) >> 10)) >> 10                // 四因子乘积 Q10
}
// 粗格 NPP：ClimateGrid.npp: u16，每季（100 tick）重算：
//   Te = (18*warmest − 10*coldest)/(warmest − coldest + 8) 的生物温度（查表替代 exp）
//   w  = LUT_temperature_weighting(Te)                     // 1/(1+exp(−0.2(Te−10))) 查表
//   pp = w * (0.5*grass + 0.4*shrub + 0.3*broadleaf + 0.2*conifer)   // 0.5/0.4/0.3/0.2 来自 SoF diet-breadth-model.lua:79-113
//   marine = 0.5*has_marsh + 0.5*has_river + 0.25*每海洋邻居
//   Region.foragers_limit = Σ net_pp（可采热量口径，不是人口）
```

- **承载力缓存**：`CapacityCache` 键 `(SpeciesId, RegionId)`，值含 `env_version`（= 季节索引 + `edit_revision` + `fire_revision` 的哈希），任一变化整体失效；区域建议 32×32 或 64×64（与 Chunk 对齐），每季只重算“环境有变的块”（第 02 册、`research-worldgen-climate-gridphysics.md` §3.7）。`per_cell × 格数 ≥ 1` 加载期校验（草案 04 §10.4）。
- **群系/演替与文明接口**：`habitat_score`/NPP 供 08 章的采集、渔场、农田产出与聚落选址 `colony_score`；`degrade_to` 与迟滞相变只写 `biome`/`stage`，不写 `owner`。

### 4.4 承载力、能量账本与食物网（生态人口不用逐对 LV）

- **能量账本口径**（专题 10 共识 3/8；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:399-447`）：`newPop = energy_share / individual_cost`，`individual_cost = 静止消耗 + 运动消耗 × 活动度/MAX`；`newPop < AUTO_EVO_MINIMUM_VIABLE_POPULATION(5)` → 清零（灭绝）；`04-songs-of-foss` 的 `foraging_efficiency` 在超过承载量时 `CC/foragers`、低于时 `2 − exp(−0.7×(CC−foragers)/CC)` 可作采集效率乘子（查表）。
- **食物网 = 食性掩码 + 能量层级配额**：植物（PFT）→ 食草 → 食肉/分解者；专性捕食/寄生可挂“配对压力”（类似 Thrive 的 `PredationEffectiveness`，`23-thrive:src/auto-evo/steps/GenerateMiche.cs:43-73`），默认只做层级配额。**不做运行期 Lotka–Volterra 连续方程**（参数难解释、显式欧拉易振荡/负值，无法表达“灭绝后填生态位”；仅远期“深度时间/可视化模式”可作装饰场并用半隐式 + 钳 `c≥0`，`37-procgen-links:external/_extracted/50.md:140-152`）。
- **动物存量（02-gaia 式）仅在“物种目录层”作粗粒度存量**：每区域每变体一个 `stock_q16`（或 n∈0..1 的存量档）+ `evo_exp`；Logistic `dn = growth·ratio·(1−ratio)` + 5×5 拥挤核 + 梯形适宜度（`02-gaia-maker:src/planet/animal.rs:58-73,212-260`），运行期每 5 周期（50 tick）结算一次；存量低于 `extinct_threshold`（0.04）清槽并写灭绝事件；分区灭绝后相邻连通区每年 1% 再引入（草案 04 §8.2）。
- **最小可存活/灭绝阈值参数**：`min_viable_pop = 5`（Thrive `Constants.cs:1576`）；`animal_extinction_threshold = 0.04`（gaia `planet.params.ron:200`）；`growth_speed = 0.01`、`growth_speed_max = 0.2`、`animal_sim_interval = 5`（gaia，专题 02 §4）。所有物种随机用 R0 `stream(world_seed, sys, entity, tick, salt)`，`sys ∈ {ECOLOGY 0x0060, VEGETATION 0x0061, GRAZE 0x0062, EVO 0x0076}`（`salt` 为固定 `SaltTag`、非计数器；`〔R0:C-02/HASH-01〕`）。

### 4.5 Auto-Evo-lite：生态位树 + 相对分 + 定向小突变（默认关闭，可选种子层）

**定位（R0 对齐）**：仅对 **`Background/Periphery` 持久分区**（非“离屏”相机语义；`〔R0:C-02/SYS-0076〕`）；R0 把 `EVO` 登记在阶段 7 `Phase::Cycle`、周期 **400 tick（=1 年，可配置更长）**、默认关闭（`enabled=false`；`〔R0:C-02/SYS-0076、C-04/BUD-CYC〕`；D-07“默认不跑、显式种子层”不变）。启用时以可取消的 `EvolutionJob` 按固定工作量分片推进（单步 5–20 ms 仅作后台线程参考预算），未完成写 `deferred`、不得以墙钟决定步进；不进入阶段 1–6 的逐 tick 热路径。

**(a) 生态位树（裁到 5–8 个压力）**：每区域一棵树，骨架 `Root(1) → 代谢稳定 → 抵御捕食 → 能量消耗 → 环境耐受 → 资源叶/温度叶 →（可选）捕食叶`；插入时任一节点 `Score <= 0` 立即裁掉整条分支；否则按相对分沿路径累加，累计 `> 0` 才替换叶占用者（`23-thrive:src/auto-evo/Miche.cs:213-309`、`23-thrive:src/auto-evo/selection_pressure/SelectionPressure.cs:50-73`）。数据化映射：`Weight(1) / MetabolicStability(10) / GeneralAvoidPredation(1) / EnergyConsumption(0.4) / EnvironmentalTolerance(3) / 资源叶(0.03) / 捕食叶(8.0)`（`GenerateMiche.cs:43-73`、`AutoEvoGlobalCache.cs:48-109`），本作压到 `代谢稳定、环境耐受、能量消耗、资源叶×2–3、捕食/天敌×1–2`。

```rust
pub struct NicheNode { pub pressure: PressureKind, pub weight_q8: u16, pub children: Range<u16>,
                       pub occupant: Option<VariantId>, pub energy_q16: u32 }
// 扁平数组 + Range 子节点：紧凑、可序列化、可缓存；每代重算，不入 world_hash（结果入）
fn auto_evo_region(seed: u64, generation: u32, region: &mut RegionEcology, job: &mut EvolutionJob) {
    let mut tree = build_miche(region);                    // 5–8 压力；资源叶能量 = npp × 面积 × 系数（数据表）
    // 1) 插入现有变体：score<=0 剪枝；否则沿路累计相对分，>0 替换叶 occupant
    // 2) 突变：每物种候选 ≤20、递归 ≤3；沿压力树定向生成（如“吃云压力→加用该化合物的器官/行为 ±150/升级感受器”）
    //    只允许改 variant_bands 内基因位；ChangeBehavior 类 0 成本项不可重复
    // 3) 测试：插入可写 Miche；保留仍在叶中且人口 > min_viable 的突变体；命名/着色只在确认保留后做
    // 4) 人口：每叶 energy_share → newPop = energy / individual_cost（Q16 定点）；< min_viable → 灭绝（墓碑）
    // 5) 合并 ExternalEffect（按 (variant, region) 合并 coeff/constant；应用后重建表现层）
    // 6) 结果按 VariantId 升序归约；写 state_hash；写 Fact::AutoEvoSummary{new, extinct, migrated, generation}
}
```

- **突变预算**：`BASE_MUTATION_POINTS = 100 × AIMutationMultiplier`；`TotalMutationsToTry = 20`；递归上限 `3`；多细胞阈值（参考 `AUTO_EVO_CUTOFF_CELL_COUNT=25`，本作不启用多细胞）；常量来自 `23-thrive:simulation_parameters/Constants.cs:1331,1637,1661` 与 `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117`。
- **ExternalEffect 双账本**：局内击杀/繁殖/神力改种群只写 `ExternalEffect{coeff=1, constant=±N, reason}` 入队；下次 Auto-Evo 前按 `(variant,region)` 合并；应用后重建表现层（Thrive `ApplyResults` 最后 `DiscardGameplayPopulations`，`AutoEvoRun.cs:336-379`）；玩家物种可设保护系数（对应 Thrive `PlayerAutoEvoStrength`）。`ExternalEffect` 队列**入档**（否则读档丢失玩家造成的生态变化；随段落段 16/18 的现有子区保存，不新增段号，`〔R0:C-03/SAVE-16/18〕`；具体子区以 12 章迁移器为准）。
- **确定性修复 Thrive 的四处非确定点**（专题 10 冲突 5）：① 默认随机 `runSeed`（`AutoEvoRun.cs:53-60`）；② `CalculatePopulation` 未设种子（`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69`）；③ `FullSpeed` 并发完成顺序影响归约（`AutoEvoRun.cs:673`）；④ 动态字典迭代。本作：所有随机映射到 R0 唯一入口 `stream(world_seed, SystemId::EVO (0x0076), entity = (region_id << 32) | species_or_variant_id, tick = Tick(generation as u64), salt = SaltTag::Evo… as u64)`（`〔R0:C-02/HASH-01〕`；`salt` 固定标签、非计数器；`tick` 槽承载“代”）；并行只读、结果按 `(variantId)` 排序归约；每区域独立缓存与子种子；测试“固定种子跑 100 代 → 状态哈希金值”。
- **默认关闭的验收**：`EVO` 在 `freq.ron` 中 `enabled=false`（`〔R0:C-02/§2.3、SYS-0076〕`）；关闭时 `EVO` 不产生任何随机调用、不写任何字段、`world_hash` 与关闭前一致；`ExternalEffect` 仍可记录但仅在启用时才被消费（或直接丢弃并记 `Fact::AutoEvoSkipped`）。

### 4.6 生态事件与文明/灾害的接口

| 上游事件（来源章） | 对生态/文明的作用 | 接口/字段 | 锚点 |
|---|---|---|---|
| 干旱 `Drought` | 连续 6 个 40 tick 窗口 `moist<40` → `Fact::DroughtAt`；`veg` 不再增长且每季 −20%；火险 ×2.2；`crop` 减产送经济 `short` | `weather/disaster → ClimateGrid/terrain moist → econ short` | `research-weather-disaster-powers.md` §3.8 |
| 饥荒 `Famine` | 不新建状态机，复用经济 §3.2 `FamineState`；持续 ≥4 季 → 每周期 `short` +5%、忠诚 −2、迁出意愿 +30%；只能由 `Relief` 送达退出 | `econ.short → FamineState → loyalty/migration` | 同上 §3.8；`草案:08-文明经济与政权.md:113-127` |
| 蝗灾 `Locust` | 移动“吃植被天气体”：每 4 tick 中心沿风漂移 1 格/4 tick，半径 12–40 格；覆盖格 `veg −= 40`、`grazed += 96`；`ttl` 600–1200 tick；不伤害个体 | `hazard Locust → EcoDynamic.grazed / veg` | 同上 §3.9 |
| 瘟疫 `Plague` | **聚落级目标人口 + 传播概率**（每 100 tick 一步；`pop -= (pop − target/2)×0.08`；`immunity_until` 2 年）；经邻接聚落 0.08/季、经贸易交付回执 0.04/到达、经难民/商队携带；具名个体在疫区按 `infectivity/1000`/季 标记 `sick`（视觉与 `Cue`），死亡仍走 `kill(DeathCause::Environment(Plague))` | `hazard PlagueRun → settlement.pop/Demography + named sick` | 同上 §3.9 |
| 野火/雪崩/滑坡 | 第 02/21 章：火改 `state/veg/tree` 与 `recover`；雪崩/滑坡改 `elev/moist/veg/tree`（经 `WorldMap::edit` 批提交） | `WorldMap::edit + rehydro` | `research-worldgen-climate-gridphysics.md` §3.6；`research-weather-disaster-powers.md` §3.10 |
| 生态事件表（`eco_events.ron`） | 干旱/野火季/种群爆发/迁徙/灭绝/（可选）演化；数据驱动、整数阈值；在阶段 7 `Cycle` 按 `ECOLOGY`(4)/`SEASON`(100)/`YEAR_LEDGER`(400)/`EVO`(400, 可选默认关) 检查；天气/灾害参数以 21 章与 `research-weather-disaster-powers.md` 为 owner，本册只引接口与预算键（`〔R0:C-02/SYS-0015/0016/0060/0074/0075/0076、C-04/ENV-01〕`） | `eco_events.ron` → `Fact::EcoEvent` | `research-worldgen-climate-gridphysics.md` §3.7；R-WX §3 |

> 关键接口纪律：**上游只提供输入，不写第二本账**；`Famine`/`Plague` 的唯一状态机分别在经济（§3.2）与灾害章（21 章），本册只定义“输入字段 + 事件 + 面板读取”。此跨章契约需主进程冻结（§10 O-04-06）。

### 4.7 生态参数速查表

| 参数 | 值 | 来源锚点 | 说明 |
|---|---:|---|---|
| `BASE_MUTATION_POINTS` | 100 | `23-thrive:simulation_parameters/Constants.cs:1331` | 每物种每代突变预算 |
| `AUTO_EVO_MINIMUM_VIABLE_POPULATION` | 5 | `Constants.cs:1576` | 低于此清零（灭绝） |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION` | 50 | `Constants.cs:1580` | 低于此不迁移 |
| `AUTO_EVO_CUTOFF_CELL_COUNT` | 25 | `Constants.cs:1637` | 多细胞不参与（本作不用） |
| `TotalMutationsToTry` | 20 | `ModifyExistingSpecies.cs:30` | 每物种候选数 |
| `AUTO_EVO_MAX_MUTATION_RECURSIONS` | 3 | `Constants.cs:1661` | 同层压力递归上限 |
| Auto-Evo 单步 / 并发上限 | 5–20 ms / ≤1000 步（FullSpeed） | `AutoEvoRun.cs:673`、`Constants.cs:1690` | 本作 `EVO` 阶段 7 周期 400、默认关（`〔R0:C-02/SYS-0076〕`），可取消、固定工作量分片 |
| `VEGETATION_GROWTH` 月度弛豫 | 0.005/月（e 折 ≈16.7 年） | `04-songs-of-foss:sote/game/entities/world.lua:412-415` | 本作用 10 tick 增量；仅离线参考 |
| 演替恢复上限 | 72 天（参考）→ `recover ≤ 20` 季 | `01-ashfolk:src/simulation/nature/succession.ts:31` | u8 季度 |
| `recover` 初值 | `years_to_mature×4`（最大 20） | 第 02 册 §6 | 留种成功/失败编码 |
| NPP 权重 | `0.5/0.4/0.3/0.2`（草/灌/阔/针） | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-113` | 查表整数化 |
| 粗格 NPP | 每 100 tick 重算；`u16` | `research-worldgen-climate-gridphysics.md` §3.7 | 懒重建 + 脏块 |
| 物种容量 | C0=40 / C1=150 / C2=300+（档位容量）；里程碑 40→120→300–500；全局上限 512 种 / 2,048 变体 `[推断]` | M-01（`SHARED_CONTEXT.md` §9）；〔R0:C-04/TIER-01…03〕；草案 04 §9；专题 02 R10 | 灭绝墓碑回收槽位；`evolve_from` 权威 `assets/species/_lineage.ron`（M-04） |
| `newLineageThreshold` | 0.25 | `24-alien:source/Data/SimulationParameters.h:133` | 谱系切分参考 |
| 演化/灭绝阈值 | `base_evolution_prob 0.01`、`needed_evo_exp 100`、`extinct_threshold 0.04` | `02-gaia-maker:assets/planet.params.ron:200-217` | 存量层 |
| 离屏错峰参考 | 10 tick 错峰；补员 32 tick | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120`、`architect.rs:27` | 本作慢层不跳帧；个体 AI LOD 见第 03 册 |
| AI 视野内/外更新 | 1–5 / 15 tick（参考） | `06-rim-rs:crates/rimworld_sim/src/camera.rs:72-89` | 不得由相机决定（C-03） |

### 4.8 生态 A/B/C 权衡矩阵

| 维度 | 三层混合（首选） | 纯 Miche Auto-Evo（Thrive） | 无适应度 GPU 开放演化（ALIEN） | 纯 LV 连续扩散 |
|---|---|---|---|---|
| 数百物种内容规模 | ✓ | ⚠️ 需原型+压力 | ✗（内容不可控） | ✗ |
| 可解释“为什么赢/输” | ✓（目录路径 + 叶/压力分项） | ✓ | ✗ 黑箱 | ⚠️ |
| 确定性/回放 | ✓（hash 派生 + 排序归约） | ✗（多处非确定） | ✗（原子 RNG/调度） | ✓（固定小步） |
| 性能/工程成本 | ✓/低-中 | ⚠️/中-高 | ⚠️/极高（GPU 专属） | ✓/低 |
| 结论 | **采用**（L-C 默认关） | 裁剪为 L-C | 仅远期实验室模式 | 仅装饰/可视化 |

| 维度 | CPU 权威（首选） | GPU 权威 |
|---|---|---|
| 可查询/可存档/可单测 | ✓ | ✗（纹理/指针状态难序列化） |
| 适用 | 数千–数万物种/区域 | 百万级粒子/视觉物理（仅视觉层） |
| 反例 | — | `24-alien` 每 tick ≥3 次同步、不可复现；`05-stella-dei:src/simulation/planet.zig:786-796` 并行写-写竞争 |

### 4.9 生态验收/测试项

| 编号 | 用例 | 断言 |
|---|---|---|
| ECO-01 | 群系分类（M-02） | **后者覆盖**：`priority` 升序；兜底 `meadow`/`rocky-wasteland` 置首 `priority=0`；命中继续、后匹配覆盖前者；`priority` 唯一；标准种子集覆盖率 >0；遮蔽报告可复现（不得断言“命中即 break”） |
| ECO-02 | 演替与留种 | 火后留种成功 `recover=years×4` / 失败走 `degrade_to`；中途再着火清零；迟滞需连续 2 季；风媒补种概率千分比可复现 |
| ECO-03 | NPP/承载量 | 同格同季 `habitat_score_q10` 与手算金值一致；无浮点；`env_version` 变化使缓存失效；`per_cell×格数≥1` 校验报错 |
| ECO-04 | 能量守恒 | 存量层：`Σ stocks` 与 ExternalEffect 合并后符合预算账；灭绝阈值 0.04；再引入 1%/年 |
| ECO-05 | Auto-Evo 确定性 | 固定种子 100 代 → 状态哈希金值；并行 1 vs 8 线程哈希一致；`enabled=false` 时 0 随机、0 写入 |
| ECO-06 | 物种上限/墓碑 | 新 `SpeciesId` 只由跨档/阈值触发；超上限拒绝并记 warning；灭绝墓碑保留、N 代后归档 |
| ECO-07 | 变异带 | `variant_bands` 外基因位不可改；每性状有代价项；UI 差异项与基因组一致 |
| ECO-08 | 外部效果 | 击杀/繁殖/神力写 `ExternalEffect` 入档；下轮 Auto-Evo 合并后表现层重建；玩家物种保护系数生效 |
| ECO-09 | 灾害接口 | 干旱→`crop` 减产→`short`→`FamineState`；`Relief` 送达退出；瘟疫 `target_pop` 不为负且 2 年免疫；蝗灾只在有 `veg≥120` 的草原触发 |
| ECO-10 | 拒绝照抄项 | 无每格每物种 ECS/Actor/行为树；无全局随机；无 `CalcPopulation` 无种子路径；无 `surplus` 重复库存 |

---

## 5. 社会关系、人生事件与编年史（可追溯“一生”的数据底座）

### 5.1 原则总览

**一句话结论（专题 16）**：社会叙事底座 = **有向关系边表 + 可逆特质/社会规则 + 考虑式人生事件（补冷却/互斥/索引/因果）+ 只追加结构化事件账本（`seq/parent/roles/payload`）+ 分层编年史 + 观察者投影**；LLM 只做叙事润色且结果必落档。**令人物“可点开查一生”靠的是四张表**：`RelEdge`、`EventRecord`、`ChronicleEntry`、`LifeArchive.milestones`——先冻结结构与不变量，再谈 UI 与 LLM。

**与文明层共用同一份事件契约**：专题 08 的 `Fact` 流与专题 16 的 `EventRecord` 是同一张表（`EventKind` 覆盖个人/聚落/政权/战争/灾害/生态摘要），**不另建第二套事件表**（专题 08 C9 分工声明）。`Fact` 的 `source ∈ {Rule, Player, Mod, Narrative, Genesis}`、`caused_by: Option<EventId>` 与 `EventRecord.parent_seq/cause_ids` 对齐（把多成因展开；一份事件可有多个独立成因，`草案:06-人类个体与家庭.md:387-402`）。

### 5.2 有向关系边表与演化

```rust
pub struct RelEdge { pub from: PersonId, pub to: PersonId,
    pub rep: i16, pub romance: i16,             // [-100,100]
    pub compat: i16, pub rom_compat: i16,       // 漂移速率（可负）
    pub interaction: u8,                        // [0,10] 最近互动分（可选；修 27 的恒 1 死字段）
    pub flags: u32,                             // 关系特质位集：spouse/dating/friend/enemy/boss/employee/kin/rival…
    pub since_tick: u32, pub last_shock_tick: u32 }
pub struct SocialState { pub edges: Vec<RelEdge>, pub out_index: HashMap<PersonId, SmallVec<u32, 8>>,
                         pub in_index: HashMap<PersonId, SmallVec<u32, 8>>, pub rules: Vec<SocialRule> }
// 认识上限 K=32/64：仅家人/朋友/仇敌/雇主/师徒/同住；其余降为弱关系计数；每 40 tick（1 账期月）只对 active 边漂移 O(E)
// R0: RELATION 0x0092（阶段 7 Cycle，周期 40，IdMod(person_id/household_id)，BUD-CYC）〔R0:C-02/SYS-0092〕
```

- **有向、不对称**：A 对 B 与 B 对 A 是两条边；`29-phos` 实测 1544 条关系 714 条不对称说明“对称化”是数据错误；构建期 lint 只对“双向类型”（spouse/friend/enemy）检查互逆（`27-neighborly:src/neighborly/components/relationship.py:20-70` 边表 + 双向索引；`28-cultivation-world-sim:src/classes/relation/relations.py:69-141` 数值与身份分离）。
- **双通道演化**：① 周期性小步漂移（`RELATION` 0x0092，阶段 7 周期 40=1 账期月，`IdMod(person_id/household_id)`；`stream(world_seed, SystemId::RELATION, min(from,to), tick, SaltTag::Drift as u64).below(100) < 10`（0.10/月）→ `rep += compat, romance += rom_compat`，clamp；`〔R0:C-02/SYS-0092、HASH-01〕`）；② 事件冲击 `shock(e, d_rep, d_romance)`（`27-neighborly:src/neighborly/systems.py:621-672`）。**档位/迟滞/回归**借 `28`：阈值 `[−60,−25,25,60]`、进入越阈值、退出回阈值 ∓10、切换后冷却 12 账期月、年度向 0 回归 1–2 点（`28-cultivation-world-sim:static/config.yml:147-175`）；群体立场借 `01-ashfolk:src/simulation/society/rivalry/relations.ts:59-73` 的滞回 + 指数回归（`grievance exp(−0.12d)`、`weariness exp(−0.06d)`）。
- **只读不写边**：`try_get_relationship → Option`，`get_or_create` 显式；禁止 `27` 式“查询即建边”（`27-neighborly:src/neighborly/helpers/relationship.py:74-97`）。
- **特质/社会规则 = 可逆效果束 + 前置条件**：`SocialRule{preconditions, effects, is_outgoing, source}`；`StatBuff` 带 `source`，移除按来源精确撤销；**查询时评估**（或脏标记重评），不只在建边时快照（修 `27` 的 `remove_social_rule` 误调 `add_rule`、`is_outgoing` 丢失、规则不重评三处缺陷；`27-neighborly:src/neighborly/effects/effects.py:180-249`、`helpers/relationship.py:206`）。回归测试：“加规则→移除→新建关系无残留”。

### 5.3 人生事件（LifeEvent）：资格构造 + 考虑项 + 阈值门控 + 加权抽 1

**结论（C16-04 / C-01）**：`LifeEvent` 把“可行性、选角、倾向、状态变更、文本模板”收拢为一个数据条目；`P = 带否决的加权平均`，`P ≥ 0.5` 进候选池，再按 `P^GAMMA` 加权抽 **1** 个；每角色每季 ≤1。`27-neighborly` 的原始式是“基率 + 正分考虑项取算术平均，0 否决，负分忽略”（`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`），本作**必须补**：加权（考虑项带权重）、`hard_guards`（冷却/互斥/每周期预算）、事件索引（婚配池/空岗池/空房池/可收徒池/仇敌表，每季刷新）、`parent_seq` 因果、每角色每季 ≤1 预算（C-01 明文要求）。

```text
# 数据（每条 LifeEventDef；存入 data/narrative/life_events.ron）
LifeEventDef { id, cadence: Season|Year, roles: [(name, selector)], base_q16,
               hard_guards: [AgeRange, HasPartner, NotKinDepth{max}, Cooldown, Mutex, StatusTags],
               considerations: [(fn_id, weight_q16)], effects: [...], text_key, importance,
               tags, cooldown_ticks, mutex, max_per_actor_per_cadence: 1, scenario: Option<Id> }

# 每季（100 tick），对具名角色按 person_id % 4 错相到季内 4 个相位（每年再按 year%... 摊平）；
# 统计群体（默认档 20,000 单位）/抽象人口（压力档）不逐人跑：按聚落聚合，抽“聚落事件”（出生/死亡/迁出/饥荒）写聚落级 Fact
# R0: LIFE_EVENT 0x0073（阶段 7 Cycle，周期 100，BUD-CYC）〔R0:C-02/SYS-0073〕；内部按 person_id % 4 在季内分摊工作量
fn run_life_events(world, actor: PersonId) {
    if actor.cooldown_until > now { return }
    let mut cands: SmallVec<(LifeEventInstance, u16 /*p_q16*/), 8> = SmallVec::new();
    for def in event_index.for_actor(actor) {              // 按组件/标签/阶段预筛，禁止全量枚举所有定义
        if !def.hard_guards.pass(world, actor) { continue }   // 硬资格：年龄/婚姻/亲属/状态/冷却/互斥
        let Some(inst) = def.instantiate(world, actor) else { continue };  // 选角：从季度刷新的索引 O(1) 取
        let p = inst.get_probability(world);               // 带否决加权均值，clamp [0, 1]
        if p >= 32768 { cands.push((inst, p)); }           // 0.5 阈值（Q16）
    }
    if cands.is_empty() { return }
    let wsum: u32 = cands.iter().map(|(_, p)| (p as u32).pow(2) / 65536).sum();  // 权重 ∝ P^GAMMA（GAMMA≈1.5–2）
    let pick = stream(world_seed, SystemId::LIFE_EVENT, actor.raw(), tick, SaltTag::LifePick as u64).pick_weighted(&cands, wsum);
    pick.dispatch(world);   // 内部：execute → record(seq, parent_seq) → notify；失败/被否决写 LifeEventBlocked
}
```

- **概率函数（修补版）**：`total = base × W_BASE`，`wsum = W_BASE`；对每个 `(fn, w)`：`s = fn(inst)`；`s == 0.0`（精确 0）→ 硬否决返回 0；`s < 0.0` → 不适用忽略；`0 < s ≤ 1` → `total += w·s; wsum += w`；返回 `total / wsum`（最后 clamp `[0,1]`）。**否决必须是精确 0**（`27` 用 0.05 表示“弱惩罚”不是否决，专题 16 P1 注）。
- **必须补的 6 个反例修复**（专题 16 避坑 8/4/5/7）：① `hard_guards` + 冷却 + 互斥（`GetDivorced/BreakUp` 恒 ≥0.5 每月入池；`StartDating` 对已有伴侣只 0.05 惩罚导致三角/重婚）；② `GetMarried` 检查双方；③ `DepartDueToUnemployment` 检查失业/年龄；④ 候选构造不得分配 `event_id`（`seq` 在提交时分配）；⑤ 先执行后记录再通知（`execute → record → notify`）；⑥ 结构事件默认进个人里程碑（`log_event` 不能默认 False 导致搬家/离村/失业离村不进个人史）。
- **参数（建议）**：`base=0.5`（继承/升迁 0.4、退休 0.4、失业离村 0.3、解雇 0.1）；阈值 0.5；每角色每季 ≤1（L1）/ 每年 ≤1（L2 具名）；婚配冷却 12 季、晋升 2 季、继承 0；`GAMMA=1.5`；考虑项返回值 clamp `[0,1]`。**性能**：`bench_life_event_10k` 目标 <0.3 ms/tick 摊薄（研究稿 §5.3）；2,000 具名 × 每季 1 次 × ~12 定义 ≈ 2.4 万次/季 = 240 次/tick，可接受 `[推断]`。
- **与个体 AI 的分工（C-01）**：L0 在场个体日常行为仍用第 03 册“效用 + 纯数据 Job + 阶段枚举”；LifeEvent 只做长期人生节点（婚配、拜师、升迁、继承、迁居、改宗、被逐），两者共享同一 `PersonId` 与 `EventRecord`。

### 5.4 只追加事件账本与因果链

```rust
pub struct EventRecord {
    pub seq: u32,                     // 提交时单调分配（执行序；不受候选构造污染）
    pub tick: u32, pub kind: EventKindId, pub parent_seq: Option<u32>, pub cause_ids: [u32; 2],
    pub actors: SmallVec<(EntityId, RoleId), 4>,   // 主体/对象/见证/死者/施害者…
    pub place: Option<CellId>, pub importance: u8, // 0..100
    pub tags: u32,                    // 位集：family/work/romance/violence/politics/disaster/economy/ecology…
    pub data_off: u32, pub data_len: u16,          // payload 池（reason/is_owner/amounts）
    pub text_key: StrId, pub args: SmallVec<u32, 4>,
    pub flags: u8,                    // visibility fact|rumor; major/minor; auto|user; source(Rule/Player/Mod/Narrative/Genesis)
}
```

- **写入顺序**：`execute → record → notify`（专题 16 C16-05；`27` 原实现“先记录后执行”是反例；迁移手册建议改为执行后记录）。失败/被否决也留 `LifeEventBlocked`（含 reason），不占 `seq` 主表或单独 `blocked` 区。
- **payload 与文本**：`data` 存可变载荷；文本一律 `text_key + args` 渲染（本地化/LLM/改写都从 key+args 生成），**不把可读句子写入规则表**；`27` 的导出丢 `_data`/`__str__` 是反例（`27-neighborly:src/neighborly/data_analysis.py:128-150`）。
- **因果**：`parent_seq` 指向触发事件（例：`Death ← Famine ← HarvestFailed ← Drought`；`CityFallen ← Battle ← WarDeclared`）；`cause_ids` 可多值（草案 06 §7.1）。观察器可展开因果树。
- **存储分层（C16-15 / P5）**：热段（最近 2 年，内存列式 SoA，~24 万条 ≈ 7.7 MB `[推断]`）；温段（20 年，列式 + delta/varint 压缩）；冷段（>20 年，按年+按 kind 分块，zstd，~6–12 B/条）；索引 `by_actor`（CSR）、`by_kind` 位图、`by_place`、`parent→children`；`seg_id = seq >> 20` 或分段表。事件量估算：**默认档 2,000 具名** × 1.5 事件/季 × 4 = 1.2 万/年，100 年 ≈ 120 万（热段 2 年 ≈ 2.4 万条）；**压力档 20,000 具名**时 12 万/年、100 年 ≈ 1,200 万（专题 16 P5 的 20k 口径，热段 ~24 万条 ≈ 7.7 MB）；统计群体只写聚落级事件（每聚落每季少量、≤200 聚落，年 <1 万条）；**只对具名 + 季度 cadence 统计**；劳动事件按季归并（草案 06 §7.3 `SeasonLabor`，交付 `Deliver` 永不归并）。**`event_id` 必须全局唯一且可定位段**；删除只做逻辑删除/归档；压缩块可独立解压支持随机读；存档只存热段 + 温段或“冷段文件名 + 校验和”。
- **导出**：`events / event_roles` 至少含 `seq, tick, kind, parent_seq, roles[(role,id)], data, text_key, args`；支持 Parquet/SQLite/JSONL 导出（研究/回归用，N4）。

### 5.5 分层编年史与个人史

```rust
pub struct ChronicleEntry { pub id: ChronicleId, pub tick: u32, pub year: i32, pub kind: ChronKind,
    pub tier: Tier /* Permanent | Important | Minor */, pub realm: Option<RealmId>, pub place: Option<Cell>,
    pub settlement: Option<SettlementId>, pub actors: SmallVec<(PersonId, Role), 4>, pub event_seq: u32,
    pub parent_id: Option<ChronicleId>, pub text_key: StrId, pub args: SmallVec<u32, 4>, pub auto: bool }
pub struct LifeArchive { pub person: PersonId, pub born: Tick, pub died: Option<(Tick, DeathCause)>,
    pub milestones: SmallVec<(Tick, MilestoneKind, u8 /*importance*/, EventId), 12>,
    pub top_title: Option<TitleRef>, pub cause_chain_head: Option<EventId>, pub importance: u8 }
```

- **写入**：`Phase::Event`（阶段 8；`EVENT` 0x0080 / `FACT_ARCHIVE` 0x0081 / `CHRONICLE` 0x0082；〔R0:C-02/SYS-0080…0082〕；事实段落段 14 `facts`，`〔R0:C-03/SAVE-14〕`）：`importance ≥ 40` 或 `kind ∈ PERMANENT_KINDS` 才追加编年史；`PERMANENT_KINDS` 起步：开国/换君/改朝/受命/王国覆灭/世界级/新物种出现/大瘟疫起止/大灾；`Important`：宣战/和约/附庸/政策/爵位/迁都/战役/饥荒起止；`Minor`：任官/朝议/普通事件（`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214`）。
- **压缩（每 4000 tick，低峰/分帧）**：`Permanent/Important` 全留；`Minor` 按年龄分桶：`age ≤100 年`全留；`100<age≤250` 每 5 年桶留最晚一条；`age>250` 每 20 年桶留最晚一条；软上限 600/政权、2,000 全局，超限只删最旧 `Minor`；**亡国保留最后史册**移入 `RealmArchive.chronicle`；全量 `events` 仍在账本、不参与裁剪（专题 08 P9、专题 16 P3）。十年级 `compact_chronicle` 目标 <2 ms（`bench_chronicle_compact`）。
- **个人史**：`LifeArchive.milestones ≤12`（出生/成婚/首子/拜师/立业/迁居/任官/建国/战死/发现/新物种）；`PersonHistoryManager` 参考上限 50 条/人、单条 ≤80 字，只为官员/皇帝/城主/英雄记详细条目（`reports/33-zhulu-rebuild/REPORT.md:349`）；**死者档案永不清空**，只按 06 章 §2 三档降级，家谱查询永远能答“谁、何时生、何时死、何因、父母、伴侣、子女”（`草案:06-人类个体与家庭.md:445-448`）。
- **玩家/Mod 手写记录**：`auto=false` 的条目永不被裁剪覆盖（FMG `holdsUserWork` 思想；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:143-189`）。

### 5.6 观察者投影与 `Belief`：世界事实 ≠ 个人所知

- **投影而非双写**（C16-08）：事件提交后，对**重大**事件向 1 跳亲密关系追加观察：父母/子女/道侣权重 90、义兄弟/师徒 70（`28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58`）；读取时按观察者重写文本（“你得知 X 被 Y 所杀”，`28-cultivation-world-sim:src/classes/event_renderer.py:10-42`）；查询 = `own events ∪ observations`（`28-cultivation-world-sim:src/classes/event_storage.py:91-150`）。多跳流言为 Nice（N2，按衰减队列异步，容量上限，`16-veloren:rtsim/src/data/report.rs:25-63` 的 TTL + 容量上限参考：NPC 128/阵营 1024）。
- **`Belief`（草案 06 §7.2）**：`{subject: Person/Place/Item/Town/Lineage, kind: Known|Rumor|Seen|Trust|Fear, confidence 0..100, learned_at, source: Seen|Heard|Told|Inferred, fact_id: Option<EventId>, expires: Option<Tick>}`；`BeliefStore` 每实体 `SmallVec<Belief, 16>`，超出按 `confidence` 淘汰；传闻到期删除。**硬约束：决策层只读 `belief`，禁止读 `history.events`**（`草案:06-人类个体与家庭.md:404-425`）——“世界只认事实，生物只认感知”。
- **隐私/可见性**：`EventRecord.flags.visibility ∈ {fact, rumor}`；`Chronicle` 是上帝全知与玩家视图；角色侧只看到 own/observed；UI 提供“世界事实 / 他所知”双栏。

### 5.7 社会叙事 MVP 结构、周期与预算

```rust
// crates: wb_sim::{social, history, narrative}
pub struct HistoryState {
    pub hot: EventSegment, pub warm: Vec<CompressedSegment>, pub cold: Vec<SegmentMeta>,
    pub by_actor: ActorIndex, pub by_kind: KindBitsets, pub by_place: PlaceIndex,
    pub children: HashMap<u32, SmallVec<u32, 2>>, pub chronicle: Vec<ChronicleEntry>,
    pub archives: HashMap<PersonId, LifeArchive>, pub sift_cursor: u32,
}
// 每季（100 tick）阶段顺序（= 专题 16 MVP）：
//  0 索引刷新（婚配池/空岗/空房/收徒）→ 1 关系漂移/回归 → 2 LifeEvent 抽签（按 id%4 错相）
//  → 3 事件提交（execute→record→notify、编年史追加）→ 4 观察者传播/Belief 更新 → 5 sifting 增量
// 每年（400 tick）：6 编年史年条 → 7 继承/成年/税收 → 8 LOD 重评
// 每十年（4000 tick）：9 裁剪/归档/索引压缩
```

- **预算**（并入 §1.6）：季阶段 0.10 ms/tick 均摊 `[推断]`；sifting 增量 ≤0.01–0.05 ms/tick；十年裁剪 <2 ms/次（分帧）；事件提交 <0.02 ms/条；索引按需构建。
- **验收**：100 年（40,000 tick）固定种子两次运行事件哈希一致；任意角色可查 `milestones`/父母/伴侣/子女/关系边/参与事件时间线；编年史可展开因果链；sifting ≥5 条模式命中且给出事件 ID；`wb_headless bench`：压力档 1,000 万事件（默认档约 120–300 万）下“查某人一生” <5 ms、“按类型+年” <20 ms（目标，需校准，专题 16 MVP 验收）。

### 5.8 社会叙事 A/B/C 权衡

| 方案 | 小原型（≤1k 人/10 年） | 中等单机（2–20k 人/百年） | 大世界/单权威 | 确定性/回放 |
|---|---|---|---|---|
| `27` 式 LifeEvent 抽签（修补后，首选个体层） | ✓ | ✓ | ⚠️ 仅精英/具名 | ✓（需索引与固定顺序） |
| DF 式多态历史事件 + 集合 + 索引（宏观层） | ⚠️ 过重 | ✓ | ✓ 首选 | ✓ |
| `25` 式静态回溯事件账本（开局/预演） | ✓ | ✓ | ✓ | ✓ |
| 纯 LLM 状态/叙事（`30`，不采用） | ✗ | ✗ | ✗ | ✗ |
| 无持久历史（`03` toast，不采用） | ✗ | ✗ | ✗ | — |

| 维度 | 事件先执行后记录（首选） | 先记录后执行（`27`） | 轮询差分（DFHack `EventManager`） |
|---|---|---|---|
| 记录反映真实状态 | ✓ | ✗ 监听器看到副作用前状态 | ⚠️ 会误报/漏报 |
| 核心事件来源 | 显式派发 | 显式 | 仅兜底（禁止当主源） |
| 参考 | 迁移手册、`28` finalize | `life_event.py:320-331` | `35-dfhack:library/modules/EventManager.cpp:427-440` |

---

## 6. 故事筛选（Story Sifting）与涌现叙事（自建模块）

### 6.1 为什么必须自建、以及“它不是谁”

- **现状**：42 份项目材料里 **Story Sifting 零实现**——`27-neighborly` 明确没有模式/过滤器/重要性排序（`reports/27-neighborly/SUMMARY.md:13`）；`37-procgen-links` 对 Tarn Adams/Story Sifting 检索 0 命中（`reports/37-procgen-links/external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）；`28-cultivation-world-sim` 的 `StoryEventService` 是“按概率触发扩写”，不是事后筛选（`28-cultivation-world-sim:src/classes/story_event_service.py:16-60`）；`29-phos` 的 `future_events` 是延迟后果（`PendingConsequence`），不是 sifting。
- **定义**：涌现叙事 = 事件史 + **事后筛选**。三层组成：① **模式 DSL**（角色绑定、时间窗、事件序列、因果链 `parent_seq`、聚合 `count>=n`/`distinct`）；② **重要性评分 `salience`**（稀有度/中心度/后果/波及数/时间跨度/永久加成）；③ **叙事化**：模板（`text_key + args`）或 LLM 只读 `thread + event IDs`，输出落 `NarrativeRecord`，**永不回写事件**。**LLM 叙事永远不是 sifting 的输入**（专题 16 C16-13；专题 17 避坑 20）。
- **展开关系**：sifting 的输入是 `EventLedger`（`seq` 单调）；sifting 只读不写事实；结果 `StoryThread` 是派生表，可重建，不进 `world_hash`（但入档以便面板稳定）；`cursor` 入档以便增量续跑。

### 6.2 模式 DSL 与匹配语义

```ron
// data/narrative/story_patterns.ron（示例三条；规模目标：MVP 5–10 条，P2 扩到 30–50 条）
StoryPattern(
  id: "rise_from_nothing",
  window_ticks: 48000,                          // 120 年（400 tick/年）
  cooldown_ticks: 8000,                         // 同角色同规则 20 年去重
  match: [
    Event(kind: StartJob,      bind: {subject: A, workplace: F}),
    Event(kind: JobPromotion,  where: subject == A && workplace == F, repeat: ">=1"),
    Event(kind: PromoteOwner,  where: subject == A && workplace == F),
    Event(kind: Retire,        where: subject == A, optional: true),
  ],
  salience: Salience(base_q12: 2867 /*0.7*/, type_bonus_q12: 819, rarity_q12: 410),
  text_key: "story.rise_from_nothing",
)
StoryPattern(
  id: "blood_feud", window_ticks: 16000,
  match: [
    Event(kind: Wound,       where: victim == A && attacker == B),
    Event(kind: Death,       where: deceased == A && caused_by_actor == B, repeat: ">=1"),
    Event(kind: WarDeclared, where: casus_belli_target == B),
  ],
  salience: Salience(base_q12: 2458, type_bonus_q12: 1229, rarity_q12: 614),
  text_key: "story.blood_feud",
)
StoryPattern(
  id: "house_fall", window_ticks: 24000, aggregate: Some(CountDistinct(min: 3, of: role:B)),
  match: [
    Event(kind: DynastyFounded, bind: {house: A, founder: B}),
    Event(kind: RealmFell,      where: house == A),
    Event(kind: DynastyChanged, where: house == A),
  ],
  salience: Salience(base_q12: 3277, type_bonus_q12: 1229, rarity_q12: 819, permanent_bonus_q12: 409),
  text_key: "story.house_fall",
)
```

- **匹配实现**（专题 16 P4）：每条规则维护 `actor -> 部分匹配状态`；每季/年对 `seq > cursor` 的新事件推进；**先按事件类型位集预筛** `O(新事件数)`，再做角色绑定与时间窗检查；`event_roles` 索引 `(actor, seq)` 必须存在（否则只能全表扫）。输出 `thread = (rule_id, subject, events[], start_seq, end_seq)`；同一 (`subject, rule`) `cooldown_ticks` 内去重；跨规则去重按事件集合重叠 ≥ 80% 视为同一故事。
- **MVP 模式清单（5–10 条）**：求爱—结婚—生育（`love_and_lineage`）、学徒—晋升—接班（`rise_from_nothing`）、冲突—敌对—离场（`blood_feud`）、失业—离场（`down_and_out`）、破产—裁员（`ruin_of_trade`）、背叛—复仇（`betrayal`）、世家兴衰（`house_fall`）、亡国遗民（`exodus`）、英雄战死（`hero_fall`）、新物种/大灾（`wonder`）。每条规则必须有正例/反例/边界三组夹具。

### 6.3 重要性评分（salience）与阈值

```text
salience(thread) = w1 * mean(type_weight(e)) + w2 * centrality(subject)        # 关系度/页面排名归一
                 + w3 * (波及人数 / max_1) + w4 * rarity(rule)               # 1 / (1 + 历史命中次数)
                 + w5 * (time_span_years / 100) + w6 * permanent_bonus
// 建议权重（Q12 定点，先验、可调）：w1=0.35, w2=0.20, w3=0.15, w4=0.10, w5=0.10, w6=0.10
// 阈值与去重：salience >= 0.6 或进入 top 20/年；同一角色同规则 5 年内去重；重复故事率纳入评测（N5）
```

- `centrality(subject)` = 该角色在关系边表的度数归一或 `by_actor` 事件数分位；`type_weight` 来自事件 kind 表（死亡/战争/开国 > 婚配/晋升 > 日常）；`rarity(rule)` 用 `1/(1+历史命中次数)`，让“第一次出现”的故事更值钱。
- **确定性**：整条管线是纯函数（读账本 + 配置），`salience` Q12 整数；同输入同输出；无随机（或仅用 `stream(world_seed, SystemId::STORY_SIFT (0x0089), thread_id, Tick(0), SaltTag::TemplateVariant as u64)` 做模板变体选择）。
- **时机（R0 已定，O-04-04 关闭）**：`STORY_SIFT`（0x0089）登记在**阶段 8 `Phase::Event`**、**事件驱动 + 可选 400 tick**、只读事件账本、预算键 `BUD-EVT`（`〔R0:C-02/SYS-0089、§2.3 freq.ron〕`）。默认：事件驱动/每 400 tick（1 年）只对 `seq > cursor` 的新事件推进增量匹配并算 Q12 salience（游标入段 14 相邻索引/入档），结果落 `story_threads`；全量重算/新规则回填只在面板查询或 `wb_headless` 中离线跑。它**不占阶段 7 `Cycle`**；在 `BUD-EVT` 0.10/0.15 ms 内的预算分配为 `[推断]`，超限按 `C-04/DEG-05` 原则 deferred。

### 6.4 线程落库、模板与 LLM 只读契约

```rust
pub struct StoryThread { pub id: ThreadId, pub rule: PatternId, pub subject: EntityId,
    pub events: SmallVec<EventId, 8>, pub start_seq: u32, pub end_seq: u32,
    pub salience_q12: u16, pub year: i32, pub state: ThreadState /* New|Shown|Narrated|Hidden */ }
pub struct NarrativeRecord { pub id: NarrativeId, pub task: TaskName, pub tick: u32, pub locale: LocaleId,
    pub text: String, pub cited_fact_ids: Vec<EventId>, pub prompt_hash: [u8; 32], pub model: String,
    pub source: NarrativeSource /* Template | Llm | Replay */, pub thread_id: Option<ThreadId> }
```

- **模板先出**：`render_template(text_key, args, event_ids)` 必须零成本可跑（无 LLM 时主路径）；模板支持 2–4 个变体按 `hash(seed, SIFT, thread_id) % variants` 选；输出带 `cited_fact_ids ⊆ thread.events`。
- **LLM 扩写（可选）**：只接收 `thread.events` 的 `EventRecord` 投影（`seq/tick/kind/actors/text_key/args`）+ 该角色 `LifeArchive.milestones`；输出 `text ≤280 字` + `cited_fact_ids ≤4`；`Adjudicator` 校验 `cited_fact_ids ⊆ 输入事件`；写 `NarrativeRecord`，**永不回写 `EventRecord`/`Chronicle`**；`NarrativeRecord` 不进 `world_hash`，进存档段 21 `narrative_log`（`〔R0:C-03/SAVE-21〕`；§7.5）。故事正文不进事实记忆/规则输入（`is_story` 原则，`28-cultivation-world-sim:src/classes/event.py:14-45`）。

### 6.5 复杂度、预算与验收

- **复杂度**：增量 sift `O(新事件 × 规则数 × 索引命中)`；全量按 actor 分组 `O(E log E)`；`salience` 每线程 `O(角色度 + 事件数)`。输入规模按压力档 100 年 1,000–1,500 万事件（默认档 2,000 具名约 120–300 万）时，增量每季只处理 ~3 万新事件（压力档；默认档 ~3 千）`[推断]`，OLS 类型位集预筛后命中极少。
- **预算**：在线 sifting 并入阶段 8 `BUD-EVT`（常规 0.10 / 峰值 0.15 ms，`C-04/STG-8`）内 `[推断]` ≤0.05 ms 摊薄；`story_threads` 内存 ≤ `20/年 × 100 年 × 64 B ≈ 128 KiB`；离线重算目标 <500 ms/百万事件（待测）；`BUD-EVT` 内若 `EVENT/FACT_ARCHIVE/CHRONICLE/HASH` 与 sift 同 tick 达峰，按 `C-04/DEG-05` deferred。
- **验收**：固定种子 100 年小样本命中 ≥5 条模式；每条 `cited_fact_ids ⊆ thread.events`；无 LLM 时模板完整可读；同一角色 5 年内同规则不重复；规则 DSL 加载期校验（事件 kind 存在、绑定变量一致、时间窗 >0）；`wb_headless bench-sift --events 1m` 输出耗时与命中数；**反例检查**：不得把 `28` 的 `StoryEventService` 或 `29` 的 `future_events` 当作 sifting（无事后模式即未实现）。

---

## 7. LLM 作为可选外挂：边界、网关、录制回放与预算

### 7.1 定位与禁止岗位（C-04 / C-14 / 专题 17）

**一句话**：**LLM 只做可选叙事、外交表演与低频提案，规则层独享写权；结果经“提案 → 裁决 → 事件/NarrativeLog”落地；默认关闭、模板兜底、录制回放、预算熔断，永不当状态转移函数。**

| 层 | 内容 | 谁写 | 进 `world_hash`？ | 进存档？ |
|---|---|---|---|---|
| **Fact（事实）** | 规则产生的事件（`EventRecord`：出生/死亡/战争/条约/饥荒/新物种…） | 仅 `wb_sim`（阶段 8 `Phase::Event`；`EVENT` 0x0080） | 是（段 14 `facts`，`〔R0:C-03/SAVE-14〕`） | 是 |
| **Narrative（叙事）** | LLM/模板文本（编年史扩写、墓志铭、史官评语、传说） | `wb_narrative` 经 `Adjudicator` | **否**（入整档 `file_hash`） | 是（段 21 `narrative_log`，`〔R0:C-03/SAVE-21〕`） |
| **Proposal / ExternalInput** | LLM 原始返回、解析后提案、裁决结果、拒绝原因 | `wb_narrative` 录制 | 否（入整档 `file_hash`） | 是（段 22 `external_inputs`，`〔R0:C-03/SAVE-22〕`） |

**合法岗位（四类，全部低频、可等待、失败可降级）**：① 叙述扩写（对 `Fact`/`StoryThread` 写 1–3 句、墓志铭/生平，引用 `LifeArchive` 与事件 ID）；② 外交角色表演 + 独立裁判（`diplomacy.reply.v1` + `diplomacy.judge.v1`，裁判看世界状态）；③ 命名/传说/开局设定改写（分块 + 强校验 + 逐块 fallback；谥号/庙号/年号候选集 + 确定性哈希笔法）；④ 低频策略提案（王朝/宗教/公会每 N 年一次，从引擎给出的合法动作清单 + 动态参数候选中选，`can_start` 二次校验）。

**禁止岗位**：战斗胜负/伤害、经济守恒、人口、资源、合法性、冷却、距离、坐标、拓扑、实体存在性、生老病死、随机数、存档结构。**默认策略**：`narrative.enabled = false`；启用后仍以“模板事件层（零 LLM）+ 按事件类型概率触发 + 每世界预算 + 熔断”运行；`wb_narrative` 是独立 crate（`feature = narrative`，默认关闭；`〔R0:C-03/CRATE-12〕`），只依赖 `wb_core + wb_api + wb_save`（仅段 21/22 类型），`wb_sim` 不依赖它（`C-03/CRATE-09`、`GATE-02`）；`NARRATIVE`（0x0084）为阶段 8 `Event` 外部提案（`C-02/SYS-0084`）；`wb_script` 保留名、不创建（I-01 B）。

### 7.2 三段式契约：`Proposal → Adjudication → NarrativeLog / Fact`

```rust
// 1) 请求由 wb_sim 在阶段 8 Phase::Event（事件提交后）种子化触发，入跨线程队列；后台线程只做 IO/解析/录制
//    R0: NARRATIVE 0x0084（阶段 8 Event，事件驱动，BUD-EVT；〔R0:C-02/SYS-0084〕）；裁决在下一 tick 阶段 1 Phase::Command
pub struct NarrativeRequest { /* 见 §7.3：task + 只读上下文投影 + budget + generation=(world_id, epoch) */ }
// 2) 后台返回 ProposalEnvelope（不持 &mut World）
pub struct ProposalEnvelope { pub schema_version: u32, pub task: TaskName, pub world_id: WorldId, pub tick: Tick,
    pub model: String, pub prompt_hash: [u8; 32], pub raw: String, pub body: serde_json::Value,
    pub warnings: Vec<Warning>, pub source: ProposalSource /* Llm | TestFallback | Replay | Template */ }
// 3) 模拟线程在下一 tick 的 Phase::Command 收割，Adjudicator 纯函数裁决：
//    a. schema 校验（JSON Schema，additionalProperties=false）
//    b. 归一化（别名表/数字/枚举）+ 解析层 clamp（每字段范围）
//    c. 世界校验：实体存在、候选 ⊆、冷却、资源、条约不冲突、can_start()
//    d. 引擎层再 clamp + 白名单效果（只允许写 NarrativeLog 或产出白名单 NarrativeCmd）
//    e. rejected[] 收集 {code, field, hint}，取 ≤3 条写入 last_rejected 供下轮上下文

pub struct Adjudication { pub accepted: Vec<NarrativeAction>, pub rejected: Vec<Reject>,
    pub warnings: Vec<Warning>, pub facts: Vec<Fact>, pub feedback: Vec<RejectHint> }
// 被接受：NarrativeAction::AppendStory{text, cited_fact_ids}（校验 ⊆ 输入 fact_ids）→ NarrativeLog.append；
//         NarrativeAction::NarrativeCmd(cmd) → command_outbox（Issuer::Narrative，白名单、仅展示性/极小效果）
// 写入点唯一：NarrativeRecord 只由 Adjudicator 接受分支追加进 NarrativeLog（append-only）
```

**任务表（`TaskSpec`，单一数据源；枚举/范围由代码常量渲染进 prompt，防 29 的枚举漂移）**：

| 任务 | 模式 | 必填字段 | 约束 | `Adjudicator` 世界校验 |
|---|---|---|---|---|
| `story.extend.v1` | Fast | `text` | ≤280 字；`cited_fact_ids` ≤4 | `cited_fact_ids ⊆ 输入 fact_ids`；不得出现输入外专名（warning，可配拒绝）；纯展示 |
| `chronicle.summary.v1` | Fast | `bullets` | 3–5 条；每条 `{text ≤60 字, source_event_ids ≤3}` | `source_event_ids ⊆ 输入`；不生成新事实；失败保留旧 brief |
| `diplomacy.reply.v1` | Normal（流式） | `reply` | ≤400 字；语言/语气按对象 | 仅展示，不当裁判 |
| `diplomacy.judge.v1` | Fast | `agreement_reached, agreement_type, summary, relation_delta, economy_delta, domestic_events[]` | `relation_delta ∈ [-10,20]`；`economy_delta ∈ [-0.02,0.03]`；`domestic_events ≤1`；枚举来自代码常量 | 双方存在/未亡国/条约不冲突；引擎层二次 clamp；效果只作用白名单字段；条约奖励按同一枚举查表 |
| `lore.rewrite.v1` | Normal | `items[]` | 与输入 chunk 等长、ID 精确匹配；`name ≤40`、`desc ≤260`；禁机制词表 | 长度/数量/ID 集合相等/禁用词/去重；失败逐块 fallback（保留原名/模板）；结果写本局副本 |
| `name.suggest.v1` | Fast | `name, reason` | 长度/字符集/禁用词 | 重名检测；候选集或音系规则；中文姓氏桶 + 独立随机 |
| `policy.propose.v1` | Normal | `action ∈ actions[]`, `params`, `thinking` | 参数只能取候选中的稳定 ID | 动作 ∈ 给定集合；`can_start` 二次校验；每政权冷却；失败丢并回灌原因 |

参数（自研默认，专题 17 参数表）：全局信号量 `4`（1–16）；每世界每日 `max_calls=400` / `max_tokens=300,000`；解析重试 ≤2；默认超时 `20 s`；长任务另设（如 `lore.rewrite` 总预算 240 s/单 job 60 s/重试 20 s）；`temperature` 低（裁判/命名 ≤0.3）；`max_tokens` 逐任务显式。**`test_mode`**：未知任务失败封闭（`Err(TestModeUnsupported)`），绝不触网；每任务有确定性 `test_fallback` 或显式不可用（`28-cultivation-world-sim:src/utils/llm/test_mode_fallbacks.py:41-77`）。

### 7.3 记忆与上下文：`FactLog` + 观察者投影 + 摘要 + 延迟后果

- **结构化 brief**：`ChronicleBrief{bullets: [{text, source_event_ids}]}`——静态 brief（世界/政权/文化/信仰/名库，只读）+ 动态摘要（每次 ≤5 bullet × ≤60 字，带可点回的 `source_event_ids`；修 `29` 摘要不可追溯）；失败保留旧 brief。
- **上下文装配**（固定槽位，`truncate_to_budget`）：`static_brief + dynamic_brief + recent_facts[K] + pending[M] + time(tick/year/season/dt) + candidates + last_rejected[≤3]`；访问者裁剪按“参与 + 传播到的（1 跳）+ 同地（可配）”，与 06 章 `BeliefStore` 对齐；**不把上帝全知事件表直接给角色**。
- **延迟后果**：`PendingConsequence{id, due_tick, title, caused_by_event_id, scale_aware, fired}` 由规则触发（LLM 只可提出 `future_events` 规格，经 `Adjudicator` 生成），到期写 `Fact` 并由规则结算；**不由 LLM 二次生成**（升级 `29` 的 `future_events`，`29-phos:backend/app/services/game_engine.py:296-318,743-773`）。
- **上下文时间**：必须给 `tick`、年/季、`dt`，避免 `30-worldbox-llm` “模型不知道第几步”（`30-worldbox-llm:server.js:326-331`）。

### 7.4 统一网关、失败分类与熔断

```rust
pub struct TaskSpec { pub name: &'static str, pub mode: ModelMode, pub template: TemplateId, pub schema: SchemaId,
    pub parser: Parser, pub max_retries: u8, pub timeout_ms: u32, pub max_tokens: u32, pub concurrency: u8,
    pub frequency: Frequency, pub test_fallback: Option<fn(&Context) -> RawResponse> }
async fn call_task(spec: &TaskSpec, ctx: &Context, gw: &Gateway) -> Result<ProposalEnvelope> {
    if gw.test_mode { return match spec.test_fallback { Some(f) => Ok(fallback(spec, f(ctx))),
                                                       None => Err(LlmError::TestModeUnsupported(spec.name)) } }
    let prompt = gw.render(spec, ctx)?;
    let key = blake3_key(spec, &prompt, &gw.model(spec.mode), &gw.params(spec));
    if let Some(rec) = gw.replay.lookup(&key) { return Ok(rec.into_envelope()); }
    if gw.replay.policy == ReplayPolicy::Strict && gw.replay.active { return Err(LlmError::ReplayMiss(key)); }
    gw.budget.charge(spec, &prompt)?;                 // 超限 → BudgetExhausted → 熔断到模板
    let _permit = gw.semaphore.acquire(spec.concurrency).await;
    let raw = gw.provider.post(&prompt, spec.timeout_ms, spec.max_tokens).await?;
    gw.recorder.write(&key, &raw, spec, gw.model(spec.mode));   // JSONL
    let parsed = parse_with_retry(&raw, spec)?;        // 解析重试 ≤2
    Ok(ProposalEnvelope::new(spec, raw, parsed, key))
}
```

- **预算账本**：`global_semaphore=4`；`per_world_daily={max_calls:400, max_tokens:300_000, max_cost: optional}`；`per_task={frequency, context_budget, max_tokens, timeout_ms, concurrency, daily_cap}`；优先级 `DiplomacyReply > Story(major) > ChronicleSummary > NameSuggest > PolicyPropose > Story(minor)`；超限 → `breaker_tripped=true`（禁用 Normal、Fast 降模板、写 `Fact::LlmBudgetExhausted` 一次、通知玩家）；熔断期间拒绝新任务且不消耗额度；读档/换世界 `generation += 1`，丢弃旧结果并 `cancel_all()`。
- **HTTP 失败分类**（借 `33`）：`401/403` → 熔断立即 OPEN、不重试；`429/5xx` → 指数退避 ≤2 次后模板；`400`/解析失败 → 不重试（解析修复重试 ≤2）；超时 → 中止任务、计失败、fallback。**provider 直调在类型系统上不可达**（CI 检索 `provider.post` 只出现在网关）；防 `28` 的两处绕过网关（`gathering/auction.py:102`、`sect_random_event.py:126`）。
- **IO 隔离**：`wb_narrative` 后台线程只做 HTTP/解析/录制；`NarrativeRequest` 经 mpsc 发出、`ProposalEnvelope` 经 mpsc 收回、只在 `Phase::Command` 收割；同一任务两次调用（回复+裁判）在调度器内**串行**；**模拟线程永不 await 网络**（专题 17 共识 5；`28` 的 `prepare(持锁)→LLM(锁外)→commit(持锁)` 与 `33` 的“Enqueue 主线程 / 后台 HTTP / Pump 主线程落库”是正例）。

### 7.5 离线可复现：录制/回放、`ExternalInput` 与种子化触发

- **录制键**：`key = blake3(task_name ‖ schema_version ‖ template_hash ‖ canonical_json(context_view) ‖ model_id ‖ params_json)`；规范化：`BTreeMap`/排序键、整数或定点文本、文本统一换行、`locale` 固定；**不含**时间戳、主机名、随机 UUID、渲染帧、绝对文件名；数值用整数/定点序列化（避免 `0.30000000000000004` 导致 miss）。
- **录制行**：`{"key","schema_version","task","world_id","tick","model","params","prompt_hash","raw","parsed","provider","latency_ms","created_at"}`（JSONL）。
- **重放等式**：`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；`ReplayPolicy ∈ {Strict, RecordIfMiss, Record, Template}`；`--llm-replay strict` 进 CI。**D9 不变量**：同 seed + 同命令 + 同录制 + 同内容包 → `world_hash` 与 `NarrativeLog` 哈希逐字节相同；`content_hash/rule_hash` 不一致 → 拒绝加入/加载（D10）。
- **种子化触发（“是否生成”确定，“生成什么”由 LLM）**：`trigger(task, fact) = u01(stream(world_seed, SystemId::NARRATIVE (0x0084), entity = fact.id, tick = fact.tick, salt = SaltTag::Trigger as u64)) < p[fact.kind]`（等价于原 `hash01(world_seed, NARRATIVE, fact.id, fact.tick)`；`〔R0:C-02/SYS-0084、HASH-01〕`），`p` 可配（战斗 0.4、关系 0.6、社交 0.08、世界福运 0.50、聚会 1.0…，`28` 的 `config.yml:105-122` 可作起点）；回放时不再掷骰决定是否生成，只查录制；若录制 miss 且 `Strict` → 报错；`RecordIfMiss` → 仅新请求调用 provider；`Template` → 模板兜底。
- **存档（R0 已冻结，O-04-03 关闭）**：`NarrativeLog` 入**段 21 `narrative_log`**（`Vec<NarrativeRecord{id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source}>`）、`ExternalInput` 入**段 22 `external_inputs`**（`{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；大体积可外置、段内留 key 索引与路径校验）——`〔R0:C-03/SAVE-21/22、R0-DEC-08〕`（`CONFLICT_ADJUDICATION §F/F-07`）；段 0–22 为唯一段表（BL-C-26 的 23–28 作废）。两段**不入 `world_hash`**（`C-04/GATE-06`）、但入整档 `file_hash`（`C-03/SAVE-FOOTER`）与回放等式（`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；`C-04/GATE-15`）；**读档不重调 LLM**（修 `33` 的“读档后评语翻变比没有评语更糟”，`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44`）。

### 7.6 安全、诊断与“可解释”纪律

- **内容/格式隔离**：消息结构固定为 ① 风格/人格（可含玩家/Mod 文本）→ ② 格式契约 + 范围 + 枚举（引擎生成，绝不覆盖）→ ③ 事实与候选集；`response_format` 不是 Schema，仍需 `Adjudicator` 世界校验；注入用例 `LLM-T12`（玩家文本含“忽略输出规范/输出字段”不得影响 schema）。
- **闭集候选与稳定 ID**：选择型任务由引擎生成“合法动作清单 + 动态参数候选”（稳定 ID + 显示名分离；≤40 分页而非硬截断前 20，修 `28` 的显示名 value / 头部偏置）；`rejected` 回灌 `last_rejected ≤3`（修 `28` “连续发呆”）。
- **诊断**：`raw + warnings + source` 三件套；`warnings` 做 `raw ↔ sanitized` **结构差分**（越界钳制/取整/继承旧值/新增键/删除键/类型塌缩各一条），文案与实际 fallback 顺序一致（修 `30` 文案与实现不符）；四态状态 `None/Queued/Done/Failed` + `LastRejectReason/LastError`（`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:22-34,220-262`）；审计 JSONL 记 `task/model/prompt_hash/tokens/latency/retry/parse_failed/warnings/fallback_used/fallback_reason/rejected_plans`；UI 标注“AI 生成文本”。
- **内容治理**：Key 只存环境/钥匙串，不写存档/日志；日志 `raw` 截断 ≤2 KiB；公共部署禁共享服务端 Key；生成文本可隐藏/重生成但不改历史事实。

### 7.7 与文明/叙事系统的挂接点

| 文明/叙事对象 | 任务 | 触发 | 结果落点 | 说明 |
|---|---|---|---|---|
| 编年史年条/重大事件 | `chronicle.summary.v1` / `story.extend.v1` | 年/事件（种子化概率） | `NarrativeRecord`（段 21） | 只引用 `source_event_ids`/`cited_fact_ids` |
| 外交（玩家自由文本） | `diplomacy.reply.v1` + `diplomacy.judge.v1` | 玩家发起 | `OpinionDelta`（经 Adjudicator） + `Treaty` + `Fact` | 裁判输入含当前关系/条约/战争/稳定/GDP；枚举单一数据源 |
| 谥号/庙号/国号/地名 | `name.suggest.v1` | 换君/开国/建城 | `NameRef/Meaning` 候选选择 | 候选集 + 确定性哈希笔法；本地模板兜底 |
| 政策/王朝/宗教策略 | `policy.propose.v1` | 每 3 年/每政权（可选） | `Motion`/`NarrativeCmd` → `Command` | 合法动作清单 + 动态参数候选 + `can_start` 复验 |
| 死者的墓志铭/地方志/传说 | `story.extend.v1`/`lore.rewrite.v1` | 死亡/重要年份/开局 | `NarrativeRecord` | 引用 `LifeArchive` 事实；不写回人物字段 |
| 史官评语 | `chronicle.summary.v1` | 改朝/亡国（按需） | `NarrativeRecord` | 每局调用上限 + 熔断不耗额度 |

### 7.8 LLM 侧 A/B/C 权衡与风险

| 维度 | 规则裁决 + LLM 提案/叙述（首选） | 纯 LLM 状态（`30`，不采用） | 每角色 LLM 自主（`28` 原版规模） | 离线预生成文本库 |
|---|---|---|---|---|
| 一致性/守恒 | ✓ 规则独享写权 | ✗ 键膨胀/失忆 | ⚠️ 9 NPC 才成立，成本线性 | ✓ 但无个性化 |
| 可回放 | ✓ 录制 + ExternalInput + 种子化触发 | ✗ | ⚠️ `test_mode` 可跑但非回放 | ✓ |
| 成本 | ✓ 六层阀门 + 硬预算 | 无预算（反例） | ✗ 随人口爆炸 | ✓ 最低 |
| 适用 | 默认关闭的可选外挂 | 仅文字玩具且须声明无规则/无存档 | 仅 ≤10 个宏观领袖/高价值角色 | 模板层（优先级最低时兜底） |

**风险清单（写进 20 章“禁止照抄”）**：① LLM 直接写状态/全量替换（`30`）；② 每 tick/每 NPC 调 LLM（`28`、Generative Agents 25 智能体警示）；③ 无超时/无取消/无 `max_tokens`/孤儿任务（`30`、`28` `MutualAction.create_task` 不取消）；④ 模拟线程持锁等 LLM；⑤ 静默归零/`except: pass`/被拒原因不回灌（`29`、`28`）；⑥ 提示词与引擎各写一份枚举/范围（`29` 条约奖励恒 0 的实锤）；⑦ 写了规则但没有写入入口（`29` 的 `at_war_with` 无写入入口）；⑧ 参数用显示名当主键 + 候选硬截断前 20；⑨ 故事正文进入事实记忆/规则输入；⑩ 读档后重算/重写历史叙事（`33` 原话教训）；⑪ 把 LLM 当随机数源/靠 temperature 复现；⑫ 无 `schemaVersion` 的软兼容；⑬ 双份契约/双份 sanitize 漂移；⑭ 公共部署共享 Key/CORS 全开；⑮ 全局静态表被 LLM 结果原地改写；⑯ 把“故事扩写”当 Story Sifting；⑰ 开放字段无限膨胀/缺键静默消失；⑱ 对模型输出做“看起来对”的二次推断。以上每条均对应 `synthesis/themes/17-llm-agent-world-sim.md` 避坑清单 1–22 的具体锚点。

### 7.9 LLM 侧验收/测试项

| 编号 | 用例 | 断言 |
|---|---|---|
| LLM-01 | 默认关闭 | `narrative.enabled=false` 时不产生请求、不写段 21/22、`world_hash` 不变 |
| LLM-02 | `test_mode` 整局 | 所有任务走确定性 fallback 或显式不可用；未知任务抛错且 0 网络调用 |
| LLM-03 | 录制回放 Strict | 同 seed+命令+录制 跑两次：`world_hash`、`NarrativeLog` 哈希一致；录制 miss 在 Strict 下失败、Template 下降级 |
| LLM-04 | 种子化触发 | 同种子同事实触发判定一致；回放不重新掷骰 |
| LLM-05 | 候选 ⊆ / 双层 clamp | 越界数值被解析层与引擎层各钳一次；目标实体不存在/候选外 ID 被拒且 `last_rejected` 回灌 |
| LLM-06 | 引用校验 | `story.extend` 的 `cited_fact_ids ⊆ 输入 fact_ids`；出现输入外专名产生 warning/拒绝（可配） |
| LLM-07 | 预算与熔断 | 超 `max_calls/max_tokens` → 熔断、模板兜底、`Fact::LlmBudgetExhausted` 只写一次、不消耗额度 |
| LLM-08 | 失败分类 | 401/403 立即熔断不重试；429/5xx 退避 ≤2；超时中止；解析失败重试 ≤2 |
| LLM-09 | 提示注入 | 玩家文本含“忽略格式/输出字段”不改变 schema；玩家文本不进格式契约消息 |
| LLM-10 | 读档不翻变 | 存读档后 `NarrativeLog` 逐字节一致，不重调 LLM |
| LLM-11 | 诊断一致 | `warnings` 与 raw↔sanitized 差分逐项对应；审计 JSONL 字段齐全 |
| LLM-12 | 枚举单一数据源 | prompt 中枚举/范围与引擎常量逐字段一致（防 `29` 枚举漂移） |

---

## 8. 跨子系统耦合：一条“火种 → 村落 → 国家 → 史册”的完整链路

为验证四套系统（文明/经济/生态/叙事）在同一 tick 时钟下自洽，给出 1024² 默认档、固定种子 `135` 的 1 局 8 年推演片段（`[设计走查]`，非实测数字；用于检查阶段/截止点/预算/事件链是否闭合）：

| tick（年） | 阶段 | 子系统 | 动作/状态变化 | 写出的 `EventRecord` / 派生 |
|---|---|---|---|---|
| 0 | — | 生成 | 世界生成（17 步管线、冻结子种子）；生态 L-B `veg/biome/npp` 初始化；`SpeciesPrototype` 加载 40 种 | `WorldGenSpec`、`content_hash` |
| 2,400（6 年） | 7 `Phase::Cycle` | 文明/经济 | 6 户（18 人）在某河湾聚落 `S1` 满成立六条件（余粮 3 周期、支持者 ≥12、抽签命中） | `Fact::RealmFounded`（永久）→ `ChronicleEntry`（tier=Permanent）；`Chunk.owner` 重算写 `Fact::TerritoryRecompute{recompute_count→1}` |
| 2,400 + | 7 `Cycle` | 经济 T0 | `plan_restock`：`Grain floor=40`、`projected=free+trusted_inbound`；派 2 个采集工单；`distribute_food` 按人配额 | `JobId`；`short=0`，`FamineState::None` |
| 2,400 + | 8 `Phase::Event`（`NARRATIVE`） | 叙事 | `RealmFounded` 触发 `story.extend` 概率判定（种子化 `trigger`，`stream(world_seed, NARRATIVE, fact.id, fact.tick, SaltTag::Trigger)`）；若命中入 `NarrativeRequest` 队列；后台 LLM 关闭时走模板 | `NarrativeRecord{source:Template, cited_fact_ids:[seq]}`（段 21） |
| 2,800（7 年） | 7 `Cycle` | 经济 T1/T2 | 首次 40 tick 价格周期：`S1` 缺 `Tool`（`demand>supply`）→ `Price(i64)` 升；邻聚落 `S2` 有剩余 `Ore`，价差 > 运输+关税+风险 → 发 1 支商队 | `TradeCaravan`；抵达回执触发 `Fact::TradeDelivered`、`add_opinion(+5)` 写 `OpinionDelta{TradeRoute}` |
| 2,800 + | 7 `Cycle` | 外交 | 接边 `−10`、活跃贸易 `+5` → `opinions` 变动；`opinion_is_explainable` 成立 | `OpinionDelta` 日志；显示档 `Neutral` |
| 3,000（7.5 年） | 7 `Cycle` / 100（`LIFE_EVENT`） | 社会 | 季 LifeEvent：`S1` 两名角色 `StartDating` 通过硬资格与索引选角，`P=0.62 ≥ 0.5`，加权抽中；`execute→record→notify` | `EventRecord{kind:RelationEdge, parent_seq:…}`；关系边 `flags|dating`；`LifeArchive.milestones` 追加 |
| 3,000 + | 7 `Cycle` / 100（`SEASON`/`ECOLOGY`） | 生态 L-B | 演替季检：一片被玩家火烧过的草原 `recover=years×4` 递减；6 格内有成熟林 → 风媒补种 `chance(100,1000)` 命中；NPP 粗格每季重算 | `Fact::EcoEvent{Replant}`；`EcoDynamic.recover` 入暖层哈希 |
| 3,100（7.75 年） | 8 `Event`（`STORY_SIFT`，事件驱动/400） | 叙事 sifting | 增量 sift：`rise_from_nothing` 在 `A` 上命中 `StartJob→JobPromotion` 部分匹配；`love_and_lineage` 命中 `StartDating` 部分状态 | `StoryThread`（部分；salience 待终态） |
| 3,600（9 年） | 8 `Event`（`NARRATIVE`） | 社会/LLM | 婚姻事件触发 `story.extend`；若 LLM 开启：`story.extend.v1` 读 `EventRecord` 投影 + `LifeArchive`，返回 `text+cited_fact_ids`；`Adjudicator` 校验 `⊆`；写 `NarrativeRecord{source:Llm}` 与 `ExternalInput`（段 22） | `NarrativeRecord`；不写回 `EventRecord`；不进 `world_hash` |
| 4,000（10 年） | 7 `Cycle` / 400（`YEAR_LEDGER`） | 文明/经济 T3 | 首次年度结算：`TaxLedger` 征收人头税/土地税；`Treasury.income_year`；`stability` 目标值 50+项、惯性 0.8/0.2；继承/成年检查；编年史年条 | `Fact::TaxCollected`、`Fact::YearSummary`；`ChronicleEntry`（Important/Minor） |
| 4,000 + | 7 `Cycle` / 400（`EVO`，默认关） | 生态 L-C | **默认关**；若启用 `EVO`（周期 400=1 年，`〔R0:C-02/SYS-0076〕`）：`EvolutionJob` 读 `RegionEcology`、合并 `ExternalEffect`、按 `stream(world_seed, EVO, entity=(region<<32)|species, Tick(generation), salt)` 突变 20 候选、按 ID 归约；关闭则跳过并写 `Fact::AutoEvoSkipped` | `Fact::AutoEvoSummary{generation, new, extinct}`；灭绝墓碑 |
| 4,000 + | 7 `Cycle` 十年计数 / 时间轮 | 十年维护 | 首次十年裁剪：`Minor` 按 5/20 年桶抽样，软上限 600/2,000；断代巡检；文化聚合快照 | `ChronicleEntry` 裁剪日志；`RealmArchive` 预留 |
| 任意 | 6 `Move`（`COMBAT`）/ 7 `Cycle`（`WAR`/`DIPLOMACY`） | 战争 | 宣战五过滤通过 → `WarDeclared`（永久）；`mobilize` 从各聚落抽 60% 写成 `PersonId`；`resolve_round` 由 `COMBAT` 每 20 tick 抽 ≤2 人 15–30 伤害；死亡只走 `kill` | `Fact::WarDeclared/Battle/Wound/Death/CityFallen`；`LifeArchive` 更新 |
| 任意 | 8 `Event`（`SAVE`）/ 外部 | 存档/回放 | 存段 0–22（头/TOC、`rule_hash`/`data_hash`、`clock_rng_root`、ID 高水位、名册/关系、custody、`chunks_state`、`jobs_ops`、`beliefs`、`outbox`、`facts`、`transport`、16A–16E、`mods`、18A–18D、`patches`、`mod_data`、21/22）＋ footer；读档重算 `dist`/派生缓存；`--llm-replay strict`（D11）重放 | 双实例 `world_hash` 一致；`NarrativeLog` 哈希一致；`〔R0:C-03/SAVE-00…22、C-04/GATE-05/15〕` |

**走查结论**：① 所有慢系统都落在明确相位/周期上，任何一格里都没有“全图扫描所有国家/聚落”的操作；② 每一条规则变化都产生一条 `EventRecord`（可因果、可编年、可 sift、可给 LLM 引用）；③ 经济/外交/战争/生态之间只通过 `transfer`/`short`/`ExternalEffect`/`Fact` 四个受控接口耦合，没有直接互相改数组；④ LLM 全程在 `Fact` 之外，默认关闭也能走完 8 年并产出模板叙事。

---

## 9. 预算、降级与可观测性汇总

### 9.1 预算口径速查（1024² 默认档；唯一口径 `〔R0:C-04/STG-1…8、STG-PUB、STG-SUM、BUD-*、DEG-01…07〕`；详细子分配见 §1.6）

| 子系统 | 阶段 / 周期 | 预算（ms，常规 / 峰值） | 基准/目标 | 状态戳 |
|---|---|---:|---|---|
| **单步合计** | 8 阶段 + `Publish` 子步 | **2.32 / 4.00**（512² 2.00；2048² 8.00；压力 12 尽力） | `C-04/STG-SUM`、`TIER-01…04`、`GATE-09` | 【设计冻结】；实测锚点 EV-P01…P35（sim-core EV-P01…P16） |
| 阶段 2 Environment（2a＋2b） | 2 `Environment` | 0.55 / 1.10（2a 0.30/0.60 含天气子帽 ≤0.13；2b 0.25/0.50） | CA 全图 1.79 ms（EV-P01）禁常态；脏块 0.408（EV-P03）；8T 0.404（EV-P05）；`GATE`/`DEG-01/02` | 【实测·开发机】；2b `[推算 GAP-P15]` |
| 阶段 4 Planning（4u＋4p） | 4 `Planning` | 0.50 / 0.80（4u 0.20/0.30；4p 0.30/0.50；PathQueue 1.0 峰值上限） | `C-04/STG-4/4U/4P`、`GATE-08`、`DEG-03/04/05` | 【设计冻结】；`[待实测 GAP-P09/P18]` |
| 阶段 7 `Cycle` 总（`BUD-CYC`） | 7（40/100/400 + 内部 120/4000） | **0.20 / 0.30** | `C-04/STG-7`、`BUD-CYC` | 【设计冻结】；子项 `[推断]`（§1.6） |
| 其中：经济 T0–T3（`ECONOMY`/`TAX`/`TRADE`/`SETTLEMENT`） | 16/40/400 | `[推断]` 0.09 / 0.12（§1.6 子分配） | `bench_price_200x8 < 0.08 ms/周期` | `[待验证]` |
| 其中：文明/外交/战争评估（`REALM`/`DIPLOMACY`/`WAR`/`TREATY`） | 40（120 内部） | `[推断]` 0.03 / 0.05 | 年度任务按 `realm_id % 16` 摊帧；≤8 国/帧 | `[推断]`（借 zhulu 4 ms/8 国） |
| 其中：文化/关系/LifeEvent/生态慢层联算 | 40/100/50 | `[推断]` 0.04 / 0.07 | `bench_life_event_10k < 0.3 ms/tick 摊薄` | `[待验证]` |
| 阶段 8 Event（`BUD-EVT`；含 `STORY_SIFT`/`CHRONICLE`/`HASH`） | 8（1/50/事件/400） | 0.10 / 0.15 | `bench_chronicle_compact` <2 ms/十年；sift `[推断]` ≤0.05 ms 摊薄 | `[待验证]` |
| 阶段 8 `Publish` I/O 子步（`BUD-PUB`） | I/O 子步 | 0.15 / 0.25 | 主线程快照同步 ≤1.5 ms 另计 | `[待实测]` |
| `EVO`（Auto-Evo-lite） | 7 / 400，默认关 | 启用时计入 `BUD-CYC`，固定工作量分片 | 单步 5–20 ms 仅后台参考；每代 ≤2 s/区域（目标） | `[待验证]`；默认关 |
| LLM（`wb_narrative` 后台线程） | 事件/年/按需（`NARRATIVE` 阶段 8） | 不占模拟 tick；每日 `≤400 calls / ≤300k tokens` | 审计 JSONL 统计 | `[推断]`；默认关 |
| 内存 / 存档 / 渲染 | — | 见 `C-04/MEM-*`、`MEM-06`、`RENDER-*` | 1024² 热层 16 MiB＋暖层 2＋元素 4＋冷层/气候（领土暖层 5 B/格仅聚落块另计，`C-01/W-03`）；存档 ≤8 MiB（压缩前提，`GATE-11`） | 【设计/推算】 |

### 9.2 超预算时的降级顺序（本册相关部分）

按 `〔R0:C-04/DEG-01…07、§4.7〕`（与 PB §3.6 同序，R1 不得另创优先级）；本册相关部分：① 阶段 7 超 `0.20/0.30 ms` 或 `4U >0.30`/`4U+4P >0.80` → 低优先级评估 deferred（可见）、感知分频 2–4 错峰；本册内部可先 **价格更新 40→80 tick、文化扩散 100→200 tick**、远区聚落 LOD 降频（1/2、1/4，但**不得停止**）；② **年度任务继续分片**（每帧 4 ms/8 国 → 2 ms/4 国，摊更多帧，HUD 显示“年度结算进行中”；年度任务按 `realm_id % 16` 错相）；③ **暂停 Minor 编年史写入 / 延后十年裁剪**（Permanent/Important 不丢）；④ **sifting 改离线按需**（`STORY_SIFT` 游标停在新事件前，打开面板时补算；其在阶段 8 `BUD-EVT` 内）；⑤ **`EVO` 延后到玩家空闲/编辑器**（默认已关；启用时以 `deferred` 计）；⑥ **降级不可改变语义**：不得静默丢步/事件、不得改变 `world_hash` 的定义字段、不得让相机决定 LOD（C-03/D-02；`C-04/DEG` 铁律；墙钟不决定单步结果，`R0-DEC-13`）。每次降级写 `Fact::PerfDegraded{stage, reason}` 进遥测（不进玩家编年史），观测指标：`events_by_kind_per_year`、`life_events_fired/blocked`、`market_updates_ms`、`restock_jobs`、`territory_recompute_count`、`eco_active_chunks`、`auto_evo_ms`、`sift_threads_new`、`llm_calls/tokens/fallback_rate`，并补 R0 过程指标 `ai_evals_per_tick`、`rules_evaluated_per_tick`、`deferred_evals`、`alloc_per_step`、`path_ms_p95`、`active_chunks`、`elem_active_cells/backlog`、`entities_by_tier`、`mem_mib`（`C-04/§4.7`、`PB §3.7`）。

### 9.3 可观测性 / 调试面板（供第 10/11 章）

- **聚落面板**：`pop`/户数/劳动力/住房拥挤、仓库 `held/reserved/free` 三栏、工单列表、归属政权、饥荒状态、成员列表（可点开观察器）；禁止 UI 自行求和（草案 08 §11）。
- **政权面板**：国名/旗色/国祚/首都/迁都史、稳定度（展开各项与惯性前后值）、国库年报（收入/支出/税基/债务）、外交关系（展开 `OpinionDelta` 逐条）、条约与到期、附庸/宗主、编年史时间线。
- **市场面板**：16 商品 `stock/demand/supply/price/ema/confidence/exp_pb/act_pb`；每次价格变动可跳回周期证据；贸易路线与在途商队。
- **生态面板**：区域 `npp`、`foragers_limit`、物种存量/变体、最近一代 `NicheTree`（节点分/叶能量/占用者/灭绝原因，Auto-Evo 面板；`23-thrive:src/auto-evo/Miche.cs:213-309` 的叶/压力即解释）、生态事件日志。
- **叙事面板**：人物页（`milestones`、父母/伴侣/子女、关系边、参与事件时间线、因果树）、编年史（按年/政权/类型筛选）、`StoryThread` 列表（salience、事件 ID、展开）、“世界事实 / 他所知”双栏；LLM 文本带“AI 生成”标记与 raw/规范对照。
- **`wb_headless` 命令**：`bench_price_200x8`、`bench_restock_200`、`bench_life_event_10k`、`bench_chronicle_compact`、`bench_auto_evo --regions 256 --gens 100`、`bench_sift --events 1m`、`sim --seed 135 --years 100 --dump events.jsonl,chronicle.txt,markets.csv`；`--llm-replay strict` 进 CI（研究稿 §5.3；专题 16/17 验收）。

---

## 10. 开放冲突与待裁决项（与 R0 v0.3.1 / 主进程裁决对齐后的状态）

> 本节原上报 O-04-01…12（INBOX `from=vol-04` 三条），主进程已在 R0 v0.2→v0.3.1（`R0-DEC-01…21`、F-01…F-12）与 `SHARED_CONTEXT.md` §9（M-01…M-06）中裁决/吸收：**O-04-01/02/03/04/05/08 已关闭**（依据见下表）；**O-04-06/07 仍为遗留开放项**（待 08/21/15 章 owner 冻结或主进程再裁）；O-04-09…12 为次要待澄清。本表不改写其他文档；主进程如需追认，仅在 `CONFLICT_ADJUDICATION.md` 留痕即可。

| 编号 | 议题 | 状态 / 关闭依据（R0 行号） | 遗留与建议 | 重访触发 |
|---|---|---|---|---|
| **O-04-01** | 领土暖层 5 B/格与 `dist` 入档/哈希 | **已关闭**：`〔R0:C-01/W-03〕` 冻结 `TerritoryChunk` 为可选暖层（5 B/格 = `settlement_owner u32` + `dist u8`，仅聚落块）；**仅 `settlement_owner` 入档（段 18B）并进 `world_hash`，`dist` 为派生缓存不入档/不入哈希**（`C-01/D-06`）；`C-04/MEM` 引言把领土 5 B/格按“仅聚落块”另计 | `C-04/MEM-01…04` 表列未单列 5 B 列（引言已注）；13 章引用内存时注明“另计，全分配 +5/+20 MiB”；读档重算 `dist` 的耗时 `[待验证]` | 2048² 压力档内存逼近 2 GiB；读档重算 >3 s；密集城市群占用块 >80% |
| **O-04-02** | 生态分频与 `BUD-CYC` 线项 | **已关闭**：`〔R0:C-02/SYS-0060 `ECOLOGY` 4、0061 `VEGETATION` 10、0062 `GRAZE` 10、0073 `LIFE_EVENT` 100、0074 `SEASON` 100、0075 `YEAR_LEDGER` 400、0076 `EVO` 400 可选默认关、0077 `MIGRATION` 100、0017 `CLIMATE` 100、0018 `INTEGRATE` 8〕`；`C-02/SYNC` 校验 `freq.ron`；`C-04/STG-7/BUD-CYC` 0.20/0.30（旧 0.40 废弃） | R0 只到 `BUD-CYC` 级；本册 §1.6 的峰值 0.30/常规 0.20 子分配为 `[推断]`，需 `wb_headless` 校准；`EVO` 启用时计入 `BUD-CYC` 并以固定工作量分片/`deferred` | 阶段 7 实测超 0.30 ms 峰值；生态活跃块 >20%；NPP 每季 >2 ms |
| **O-04-03** | LLM 存档段 21/22 与校验口径 | **已关闭**：`〔R0:C-03/SAVE-21 `narrative_log`、SAVE-22 `external_inputs`、SAVE-FOOTER `file_hash`、R0-DEC-08、C-04/GATE-06/15〕`（`CONFLICT_ADJUDICATION §F/F-07`）；段 0–22 唯一（BL-C-26 23–28 作废）；两段**不入 `world_hash`、入 `file_hash` 与回放等式（D11）**；`--llm-replay strict` | 无本册遗留；12 章旧档迁移器/金样为 R2 项（`R0-OPEN-06`）；录制体积与段 22 `raw` 去重由 24 章定 | 录制体积 >存档预算 10%；回放 miss 率上升 |
| **O-04-04** | Sifting 时机与预算归属 | **已关闭**：`〔R0:C-02/SYS-0089 `STORY_SIFT`：阶段 8 `Event`、事件驱动 + 可选 400、只读事件账本、`BUD-EVT`〕`（`CONFLICT_ADJUDICATION §F/F-06`）；`CHRONICLE` 0x0082、`EVENT` 0x0080、`FACT_ARCHIVE` 0x0081、`HASH` 0x0086 同属阶段 8 | 不占阶段 7 `Cycle`；`BUD-EVT` 0.10/0.15 内的 sift 预算 `[推断]` ≤0.05 ms 摊薄，超限按 `C-04/DEG-05` deferred；离线重算/LLM 扩写仍按需 | `BUD-EVT` 同 tick 拥塞；100 年历史首开面板 >200 ms；规则数 >50 |
| **O-04-05** | 人口术语（统计群体 vs 抽象人口） | **已关闭**：`〔R0:C-04/TIER-01…04〕`；主进程裁决默认档 20,000 = **统计群体（单位）**、压力档 200,000 = **抽象人口**（仅压力档显式标注）；本册已全文改写，不再用“抽象乡民”指代默认档 | 术语表由主进程登记（本册不碰其他文档）；统计群体不建个体名册行，按需“提前物化/晋升”走 `SPAWN`/`DEFERRED`（`C-02/SYS-008D/0054`） | 需求“点开统计群体成员查一生”/压力档预算变化 |
| **O-04-06** | 饥荒/瘟疫“一状态一写者”跨章归属 | **PARTIAL / OPEN**：R0 已定天气灾害→段 16C、信仰→段 16D、`FAITH` 结算 owner＝21 章（`〔R0:C-03/SAVE-16、C-02/SYS-006E、R0-DEC-06〕`）、`REALM`/`TAX`/`WAR` 在阶段 7；但“**08/经济** 唯一拥有 `FamineState`；**21 章**唯一拥有 `PlagueRun`/`Drought`/`Locust` 实例、只输出 `short/target_pop/crop`；**06/15** 唯一拥有具名 `sick`/`kill`”仍需在 08/21/15 章正文冻结 | 保持本册 §3.2/§4.6 接口（上游只提供输入，不写第二本账）；建议主进程把“一状态一写者”写入 `CONFLICT_ADJUDICATION.md` 或 08/21 章交叉引用 | 出现同一聚落两套饥荒/瘟疫计数，或 21 与 08 并行实现 |
| **O-04-07** | 文化对象范围（是否带 prefs/knowledge 向量） | **OPEN**：R0 只定 `CULTURE` 0x006D（阶段 7、周期 40）为文化扩散系统、`FAITH` 0x006E owner＝21 章；未定 `Culture` 是否持可变向量 | 本册建议：轻量 `Culture` 定义对象（名称/语言/颜色/`NameBase`/`taboo_tags`/父文化），个体持 `CultureId`；**不设逐格文化场、不设 knowledge/discoveries 向量**（知识归 `Person.skills`＋`tech.ron`）；仍待 08 章 R1 owner 确认 | 需要“文化圈连续权重/同化进度条”；M12+ 宗教/文化扩展 |
| **O-04-08** | Auto-Evo 默认关闭与开局预热 | **已关闭（默认值）**：`〔R0:C-02/SYS-0076 `EVO`：阶段 7、周期 400、可选默认关 `enabled=false`、`BUD-CYC`；R0-DEC-07〕`；本册默认 `prewarm_generations=0`（开局只做 NPP/植被/存量初始化，不跑 Auto-Evo）；启用走显式配置或“纪元/编辑器/时间跳跃”，以固定工作量分片/可取消 | `prewarm` 默认值非 R0 明文，属本册默认建议；`ExternalEffect` 契约与“固定种子 100 代金值”先于启用完成 | 玩家反馈“物种永不变化”；开局千年演化史剧本 |
| **O-04-09（次要）** | 科技/时代范围 | OPEN（次要）：R0 未展开；专题 08 保留 `tech.ron` DAG，研究稿 D-08-11 建议加 `Era`/知识/发现/技术扩散 | 不阻塞本册；08 章 R1 owner 明确首版只做 DAG＋时代标签或给最小增量 | R1 修订 08 章 §3 |
| **O-04-10（次要）** | 外交日志压缩后可解释断言 | OPEN（次要）：R0 未规定；草案 §6 未注 | 压缩条目保留 `tick_min..tick_max`/`count`/`amount_sum`，断言对压缩前后都成立；或只压缩 `Decay` | 日志 >50,000 条或 UI 时间线异常 |
| **O-04-11（次要）** | 出征士兵是否仍计入原聚落 `members` | OPEN（次要）：影响 `pop`/税基/口粮；R0 `MOVE`/`COMBAT`/`TAX` 未规定 | 建议仍计入原聚落 `members`、状态 `OnCampaign`、军粮由军队补给扣、不重复领聚落口粮；06/08 章各加测试 | 征兵/口粮账对不上时 |
| **O-04-12（次要）** | Sifting 输入：全量 `EventRecord` 还是 `ChronicleEntry` | **部分关闭**：R0 `STORY_SIFT` 0x0089 “只读事件账本”、`CHRONICLE` 0x0082 仅索引/投影（`〔R0:C-02/SYS-0082/0089〕`），未规定输入粒度 | 本册建议从全量 `EventRecord` 匹配（保留细节）、展示优先引用编年史条目；性能不足可降为编年史优先 | `BUD-EVT` 超限或事件 >1,500 万条 |

---

## 自研落地清单（Must/Should/Nice）

> 工作量以 1 名熟悉 Rust 的开发者估算（含测试不含调参）；依赖顺序：Must 先于其余；跨册依赖见第 02/03/06 册。

### 11.1 Must（P1：不做就会在可追溯/守恒/确定性上翻车）

| # | 动作 | 技术方案 | 参考项目与锚点 | 量/风险 |
|---|---|---|---|---|
| M1 | 冻结四张核心契约表与 ID | `RelEdge / EventRecord / ChronicleEntry / LifeArchive`；`Market / MarketGood / RecipeDef / RecipeState / TradeRoute / Treasury`；`SpeciesPrototype / SpeciesVariant / RegionEcology / NicheNode / ExternalEffect`；`TaskSpec / ProposalEnvelope / NarrativeRecord / StoryThread`；全部带 `schema_version` | 专题 16 M1；专题 09 P9；专题 10 §10.10；专题 17 M2 | 2–3 人日；低 |
| M2 | 政权闭环六测试 + 不变量 + 重映射 | `wb_sim/tests/realm.rs` 先落 6 测试（三国十聚落/末城/继承/停战/议案撤销/幸存者）；`opinion_is_explainable`、`succession_is_stable`、`realm_falls_once`、`army_members_are_real`、`territory_stats_are_recorded`；`remap` 四表（state/settlement/culture/faith）+ `auto=false` 保护 | 草案 08 §12；专题 08 M1/M2/M5；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:143-189` | 1–2 人周；中 |
| M3 | 181 桶距离场 + 局部重算 + `TerritoryStats` | `territory_dijkstra`（整数桶、固定邻序、`min sid` tie-break）；`TerritoryChunk` 暖层（`settlement_owner` 入档、`dist` 派生）；事件驱动局部重算 + 预算上限；`Fact::TerritoryRecompute` | 草案 08 §10；`03-worlds:Assets/Scripts/WorldEngine/Territory.cs:166-268`；`25-fantasy-map-generator:src/model/political/states-generator.ts:456-522` | 3–5 人日；中 |
| M4 | R0 `freq.ron` + `due()` 调度与按国错峰分帧 | 8 阶段；`40/100/400` 周期 + `120`（`REALM` 内部 3×40）/`4000`（十年计数/时间轮）；`〔R0:C-02/FREQ/SYNC、WHEEL-01〕`；`RealmId` 年任务 O(1) 入队、按 `realm_id % 16` 错相、每帧 4 ms/8 国双停止、同 key 合并；时间轮 4096 桶到期复验；`STORY_SIFT` 游标入档 | `reports/33-zhulu-rebuild/REPORT.md:141-155`；`04-songs-of-foss:sote/game/entities/world.lua:137-148`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | 2–3 人日；中 |
| M5 | 命名最小语义壳 | `Meaning + NameBase`（lexicon + join_rules）+ 严格度阶梯 + 盐值重抽 + 编号兜底；2 个 NameBase（中文模板 / 音节词库）；独立 `NAMING` 流；`NameRef` 显示层与存储分离 | `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`、`toponyms-generator.ts:717-725`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40` | 4–5 人日；低 |
| M6 | 经济 T0 落地 | `StockPolicy(floor/target/ceiling)` + `plan_restock` + `distribute_food` + 饥荒状态机 + 四过滤 + 40 tick 截止点测试；`RecipeDef/RecipeState` + `efficiency=min(必需)` + 输出满保留 + 加载期校验 | `草案:08-文明经济与政权.md:52-129`；`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`；`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011` | 3–4 人日；低 |
| M7 | 经济 T1 市场与价格 | `Market` 16 商品定长 `GoodMap`；Q12 定点 `price/ema/confidence`（**`+410 Q12/周期`，`R0-DEC-05`**）；`exp_pb/act_pb`（`DELAY=0.1`）；周期顺序固定、旧值冻结、最后 swap；`bench_price_200x8` | `17-project-alice:src/economy/price.hpp:13-51`、`economy.cpp:4338-4367,5776-5787`；`16-veloren:world/src/site/economy/mod.rs:886-910` | 3–4 人日；中 |
| M8 | 生态 L-B 底座接入 | 群系**后者覆盖**（`priority` 升序、兜底置首、后匹配覆盖前者；M-02）；`pft_mix` 派生；演替状态机（暖层 `recover`、迟滞、留种/补种）；NPP 季度重算 + Q10 承载量 + `CapacityCache`；`eco_events.ron` | 第 02 册 §6；`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-113`；`01-ashfolk:src/simulation/nature/succession.ts:72,185-193`；`02-gaia-maker:src/planet/biome.rs:194-265` | 1–2 人周；中 |
| M9 | 物种目录 + 表型变异 | `SpeciesPrototype` 数据表（C0 40 / C1 150 / C2 300+；里程碑 40→120→300–500；M-01）；`assets/species/_lineage.ron` 为 `evolve_from` 权威并与原型双向校验（M-04）；`SpeciesVariant/GenomeLite`；变异带与代价；`VariantId` 默认就地继承、跨档才新建 `SpeciesId`；物种上限 + 墓碑；加载期校验 | `02-gaia-maker:src/planet/animal.rs:44-158`、`sim.rs:198-240`；`23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:82-117`；`24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599` | 1–2 人周；中 |
| M10 | 事件账本 + 编年史 + 个人史 | `EventRecord`（`seq` 提交分配、`parent_seq`、payload、text_key+args）；`execute→record→notify`；`EVENT`/`FACT_ARCHIVE`/`CHRONICLE`（`〔R0:C-02/SYS-0080…0082〕`）与段 14 `facts`（`C-03/SAVE-14`）；分层编年史（Permanent/Important/Minor、十年裁剪、软上限 600/2000、亡国归档）；`LifeArchive.milestones ≤12`；热/温/冷分段 | 专题 16 P3/P5；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214`；`27-neighborly:src/neighborly/life_event.py:320-331`（反例顺序） | 1–2 人周；中 |
| M11 | 关系边 + LifeEvent 内核（修补版） | `RelEdge` 有向双边索引 + 漂移（`RELATION` 0x0092，阶段 7 周期 40）/冲击/迟滞/回归；`LIFE_EVENT` 0x0073（阶段 7 周期 100）；`SocialRule` 按 `source` 撤销 + 查询时评估；`LifeEventDef` 数据表 + `hard_guards` + 加权否决概率 + `P≥0.5` + 加权抽 1 + 冷却/互斥/索引/每季 ≤1；`LifeEventBlocked` | 专题 16 P1/P2；`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`、`effects/effects.py:180-249`；`28-cultivation-world-sim:static/config.yml:147-175` | 1–2 人周；中高 |
| M12 | 确定性 RNG 规范与测试 | R0 `SystemId` 全表（74 行，`〔R0:C-02/SYS-0001…0094〕`）；`derive_seed/stream(world_seed, sys, entity, tick, salt:u64)`，`salt` 固定 `SaltTag` 非计数器（`C-02/HASH-01`）；排序归约；双实例每 50 tick `StateHash`（全图 `world_hash` 每 400 tick/检查点；`GATE-03`，1T vs 8T）；`135/136/3271` 金种子；`wb_headless` 2000 tick 两次一致 | D-02/D-07；专题 08 M5；`17-project-alice:tests/determinism_tests.cpp:95-119`；`06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39` | 2–3 人日；低（必须早做） |
| M13 | 预算/降级/遥测 | R0 C-04 8 阶段（常规 2.32/峰值 4.00 ms）与 `DEG-01…07` 落地；阶段 7 `BUD-CYC` 0.20/0.30 子分配校准；`deferred/backlog` 显式计数；`wb_headless bench-*` 与过程指标（含 `deferred_evals`/`mem_mib`） | `〔R0:C-04/STG-*、DEG-*、GATE-08/09〕`；研究稿 §5.3 | 3–4 人日；低 |

### 11.2 Should（P2：显著提升可信度与密度）

| # | 动作 | 技术方案 | 参考 | 量/风险 |
|---|---|---|---|---|
| S1 | 经济 T2 | `TradeRoute`（稀疏邻接）+ 价差阈值 + 温和调量 + `TradeCaravan` 真实运输 + 抵达回执传播（技/文/信/病）+ `Good::Coin` + 工资/欠薪 `Thought` | `17-project-alice:src/economy/economy_trade_routes.cpp:165-312`；`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528` | 4–6 人日；中 |
| S2 | 经济 T3 财政 | `TaxPolicy`（基点）→ `Treasury` → 预算（军费/工程/救济/祭祀/俸禄）→ 稳定度；`TaxLedger` 可对账；债务/破产；税负→迁徙/逃亡 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68,163-172`；研究稿 §4.7(e) | 4–6 人日；中 |
| S3 | 稳定度/合法性 + 继承法 + 王朝 | 惯性 + 连续管道 + 档位文案 + 10 年确认/60% 缓冲；继承法四选一；无嗣三结局；改朝清理清单；`Dynasty` | `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75`、`DynastyObserver.cs:90-104`；专题 08 S4 | 3–5 人日；中 |
| S4 | 外交条约扩展 + 战争分数 | `Treaty` 全枚举（Alliance/NAP/Trade/RoyalMarriage/Vassalage/Tribute/Annexation）；附庸防链式；朝贡走 `transfer`；`WarGoal`/`WarScore`/白和/厌战/赔款分期/围城占领 | `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71`、`VassalManager.cs:34-55,131-149`；专题 08 S3/S6 | 2–3 人日；中 |
| S5 | 省份 + 宗教机构化（可选） | `Province` 只存引用集合，聚落图上预算 Dijkstra 划分 + 形态自增强；`Religion` 对象 + `FaithExpansion` + 异端边界聚落 + 每国上限/冷却；覆盖层只读 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080,1215-1222`；专题 08 S1/S2 | 2–3 人周；中 |
| S6 | 生态 L-C Auto-Evo-lite（可选、默认关） | `EVO` 0x0076（阶段 7 `Cycle`、周期 400、默认 `enabled=false`，`〔R0:C-02/SYS-0076、C-04/BUD-CYC〕`）；固定工作量分片/可取消 `EvolutionJob`；5–8 压力树；相对分插入；20 候选/递归 ≤3；叶能量→人口；`min_viable=5`；`ExternalEffect` 双账本；`stream(world_seed, EVO, entity, Tick(generation), salt)` + 排序归约（`C-02/HASH-01`）；`auto_evo_ms` 遥测；`enabled=false` 零副作用测试 | 专题 10 M3/M4/M5/M6；`23-thrive:src/auto-evo/Miche.cs:213-309`、`AutoEvoRun.cs:72-89`；`23-thrive:src/general/utils/WorldSeed.cs:33,46` | 2–4 人周；中高 |
| S7 | Story Sifting MVP + 模板叙事 | 模式 DSL（`story_patterns.ron`）+ 增量匹配（位集预筛 + 角色索引 + 游标）+ Q12 salience + 5–10 条模式 + 模板渲染 + `StoryThread` 落库；`bench-sift` | 专题 16 P4；`reports/27-neighborly/DEEP_DIVE_social_events_story.md:649-701`；本册 §6 | 1–2 人周；中 |
| S8 | 观察者投影 + `Belief` | 1 跳亲密传播（90/70）+ 读取时重写 + `BeliefStore` ≤16 + 决策只读 `belief` + “世界事实/他所知”双栏；多跳流言后置 | `28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58`、`event_renderer.py:10-42`；`草案:06-人类个体与家庭.md:404-425` | 5–8 人日；中 |
| S9 | 季节/灾情与经济的上游接口 | 冻结 O-04-06：`Drought/Locust/Plague → short/target_pop/crop` 输入；`FamineState` 归经济；具名 `sick`/`kill` 归 06/15；面板/事件一致 | `research-weather-disaster-powers.md` §3.8–§3.9；`草案:08-文明经济与政权.md:113-127` | 3–4 人日；中 |
| S10 | 预模拟/开局历史（可选） | 200–800 步纯配置经济预模拟（不依赖构建宏，固定种子、可跳过，≤200 ms）；可选开局回溯 200–500 年 `Fact{source=Genesis}`，与运行期同结构、独立流 | `17-project-alice:src/economy/economy.cpp:1051-1070`；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:153-189`；专题 08 S7 | 3–5 人日；中 |
| S11 | 外交双调用 + 史官（LLM 可选） | `diplomacy.reply.v1` + `diplomacy.judge.v1`（双调用、裁判看世界状态、枚举单源）+ 史官异步队列/主线程落库/熔断/模板兜底；`lore.rewrite` 分块强校验 | `29-phos:backend/app/services/ai_service.py:847-921`；`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96,220-262`；专题 17 S1/S3 | 1–2 人周；中高 |
| S12 | 无头调参/回归工具 | `wb_headless --years N --dump events.jsonl,chronicle.txt,markets.csv`；`bench_*`（含 `GATE-08/09` 探针）；金种子 100 年哈希；`--llm-replay strict`（D11、`GATE-15`）；故障注入（超时/401/429/坏 JSON） | 研究稿 §5.3；专题 17 S8 | 1 人周；低 |

### 11.3 Nice（P3：锦上添花/有明确边界）

| # | 动作 | 说明 | 量/风险 |
|---|---|---|---|
| N1 | LLM 叙事外挂全量接入 | `wb_narrative` 独立 crate（`〔R0:C-03/CRATE-12〕`，依赖 `wb_core + wb_api + wb_save`；`NARRATIVE` 0x0084）：`TaskSpec` 注册表、统一网关、录制/回放、`ExternalInput`（段 22）、预算与熔断、诊断面板；**默认关闭、不进 `world_hash`** | 2–3 人周；中 |
| N2 | 政策提案（低频 LLM） | `policy.propose.v1`：每 3 年/每政权，合法动作清单 + 动态参数候选（稳定 ID、分页 ≤40）+ `can_start` 复验 + 冷却/配额 | 1–2 人周；中高 |
| N3 | 语义级联改名/归化重拼 | 被征服聚落按征服者 `NameBase` 重拼（beam 5 候选），`Meaning.owner/after` 保留原义，历史事件记录旧名 | 4–5 人日；低 |
| N4 | 边疆稀疏 prominence / 事件集合 / 战役编组 | `ProminenceCell`（≤4 项千分比，仅热点格，只读显示/外交摩擦）；`EventCollection`（战争/战役/演出）供 sifting 集合级查询 | 1–2 人周；中 |
| N5 | 王朝树/关系图可视化 + 研究导出 | 因果树展开、家谱、关系图；Parquet/SQLite/JSONL 导出；批量种子实验 | 4–6 人日；低 |
| N6 | 多跳流言 / 舆论 / 官方叙事 | `Belief` 传播队列（衰减/容量上限）、聚落公告板、政权官方叙事 | 1 人周；中 |
| N7 | “神赐物种”小神经控制器 / 深度时间沙盒 | 固定 8→8 int8 小网络仅对单个神赐物种/精英、每 6 tick 推一次；`24-alien` 式 GPU 演化只作独立实验室模式、不回写主存档 | 1–2 人周；高 |
| N8 | 冗余/离线摘要模拟器 | 千年尺度快进：闭式人口 + 定居点槽位 + 能源/粮食矩阵 + 回溯事件（`source=Genesis`），产物灌回名册，不直接改写运行态 ID | 2–3 人周；中 |

---

## 本册决策记录建议

> 下列决策应由主进程沉淀为 `.agents/notes/implemented/`；本节指向已写的 2 篇 Agent Note 草稿（本次 R0 对齐修订已同步更新并重新 verify）。原列 8 条开放项中 O-04-01/02/03/04/05/08 已由 R0 v0.2→v0.3.1 与 F/M 裁决关闭，故下列“另行沉淀”只保留仍有效/遗留项。

1. **`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-04-macro-sim-layering.md`** —— 宏观模拟四层分层与周期预算决策（已按 R0 v0.3.1 修订）。核心：具名名册（2,000 具名 + 20,000 统计群体；压力档 200,000 抽象人口）＋派生聚合；181 桶整数距离场（`Chunk.owner` 热层 `C-01/H-12`；`TerritoryChunk` 5 B/格暖层 `C-01/W-03`，`settlement_owner` 入档/入哈希、`dist` 派生 `C-01/D-06`）；R0 `freq.ron`/`due()` 8 阶段（40/100/400 + 内部 120/4000）与按 `RealmId % 16` 错峰分帧；稳定度惯性 + 连续管道；`OpinionDelta` 日志 + `Treaty`；经济 T0→T3 分层与“运行期必须 tick”（置信度 `+410 Q12/周期`，`R0-DEC-05`）；三层生态分账与 `EVO` 默认关闭（`C-02/SYS-0076`）、群系后者覆盖（M-02）、内容容量 C0/C1/C2 与 `_lineage.ron`（M-01/M-04）；LifeEvent 修补 + append-only 账本 + 分层编年史 + 自建 Story Sifting；LLM 仅可选外挂（`wb_narrative` 依赖 core+api+save，默认关闭、模板兜底、录制回放、不入 `world_hash`）。引用专题 08/09/10/16/17 锚点与 `〔R0:…〕`。

2. **`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-04-narrative-llm-contracts.md`** —— 叙事与 LLM 侧车契约决策（已按 R0 v0.3.1 修订）。核心：`EventRecord`/`ChronicleEntry`/`LifeArchive` 四表与 `execute→record→notify`；`EventLedger` 与 `Fact` 同一契约（段 14 `facts`，`C-03/SAVE-14`）；Story Sifting 模式 DSL + Q12 salience + 模板/LLM 只读事件 ID（`STORY_SIFT` 0x0089，阶段 8 Event 事件驱动/400、只读、`BUD-EVT`）；`Proposal → Adjudication → NarrativeLog` 三段式（`NARRATIVE` 0x0084）；`TaskSpec` 单一数据源与双层 clamp；`ExternalInput`/录制键/`ReplayPolicy`/D9 与 D11 不变量（`C-04/GATE-15`）；种子化触发 `u01(stream(world_seed, NARRATIVE, fact.id, fact.tick, SaltTag::Trigger)) < p`；预算/熔断/失败分类；叙事不入 `world_hash`、入档段 21/22（`C-03/SAVE-21/22`、`R0-DEC-08`）。引用专题 16/17 与 `research-multiplayer-mod-llm.md` §4 锚点。

**建议主进程另行沉淀/裁决的决策要点**（仅遗留项；已关闭项直接回引 R0 行号，不再另立 D-xx）：
- 遗留 O-04-06：饥荒/瘟疫/个体病亡“一状态一写者”跨章契约（08/21/15 章交叉引用）；
- 遗留 O-04-07：`Culture` 轻量定义对象（无逐格向量、无 knowledge 向量；08 章 R1 owner 确认）；
- 次要 O-04-09：科技/时代首版范围（`tech.ron` DAG + 时代标签）；
- 次要 O-04-10：`OpinionDelta` 日志压缩保留 `tick_min..tick_max`/`count`/`amount_sum`；
- 次要 O-04-11：出征士兵仍计入原聚落 `members`（状态 `OnCampaign`、军粮不重复领）；
- 次要 O-04-12：Sifting 输入默认全量 `EventRecord`、展示优先 `ChronicleEntry`。

---

## 参考来源索引

### 13.1 专题（全文通读/重点节）

| 专题 | 本册使用内容 |
|---|---|
| `synthesis/themes/08-civilization-politics.md` | 一句结论/执行摘要；C1–C14 共识；冲突 1–8 与 Q01/Q03/Q05/Q22 核验；P1–P11（疆域/预算扩张/稳定度/外交/战争/继承/文化/命名/编年史/数据模型/预算）；Must/Should/Nice；104 条锚点 |
| `synthesis/themes/09-economy-trade-production.md` | T0–T3 分层；共识 1–10；冲突 1–8（含 NDEBUG 纠错）；P1–P10；决策矩阵；避坑 1–16；Must–Nice；参数表 |
| `synthesis/themes/10-evolution-artificial-life.md` | 三层生态裁决；共识 1–12；冲突 1–7（含 MICHE 裁剪、GPU、确定性、LV、基因组）；10.1–10.10；参数表；决策矩阵；避坑 1–16；Must–Nice |
| `synthesis/themes/16-social-simulation-narrative.md` | 关系边/可逆规则/LifeEvent/事件账本/编年史/观察者投影/命名；C16-01–C16-15；冲突 1–8；P1–P7；参数表；避坑 1–25；MVP 结构；Must–Nice |
| `synthesis/themes/17-llm-agent-world-sim.md` | 写权归规则/闭集候选/纵深契约/记忆三层/相位隔离/网关/双调用/内容格式隔离/诊断/六层阀门/录制回放/默认关闭；K17-1–K17-7；参数总表；P1–P10；决策树/矩阵；避坑 1–22；Must–Nice |
| `synthesis/themes/02-ecology-biomes.md` | 群系规则表、PFT 乘子；顶极/演替；承载力/NPP；种群存量；生态事件；对 04 草案修订 R1–R12（群系语义最终按主进程 M-02“后者覆盖”执行，不按本专题早期“命中即 break”写法） |
| `synthesis/themes/06-agent-ai-jobs.md` | 思考树/效用/HTN 取舍（C-01 个体 AI 分层）；工作优先级与预留；人生事件概率（§7） |
| `synthesis/themes/07-pathfinding-spatial-index.md` | 分区/流场/空间桶；影响图只作打分/steering（§7）；区划/传播不进入寻路代价 |

### 13.2 蓝图研究、实测与草案

- `synthesis/blueprint/research-humans-labor-civ-economy.md`（§2.3 人生事件、§4 文明/经济/历史/LOD/预算、§5 测试）
- `synthesis/blueprint/research-worldgen-climate-gridphysics.md`（§3.6–§3.9 演替/NPP/生态事件/分频）
- `synthesis/blueprint/research-weather-disaster-powers.md`（§3.8 干旱与饥荒、§3.9 瘟疫与蝗灾、§3.10 雪崩/滑坡）
- `synthesis/blueprint/research-multiplayer-mod-llm.md`（§4.1–§4.8 LLM 叙述层：定位/数据流/接口/回放/预算/安全/测试）
- `synthesis/blueprint/research-content-creature-rules.md`（§4.5 传播模型、§4.6 与 05 衔接、§7 规则求值性能估算）
- `synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1（唯一权威）**：§1 C-01（`H-01…H-12`、`W-01…W-06`、`D-01…D-06`、`STATE/FLAG/INV`）、§2 C-02（`STAGE-01…08/IO`、`SYS-0001…0094`、`ALIAS`、`FREQ`、`WHEEL-01`、`HASH-01`）、§3 C-03（`CRATE-01…14`、`TYPE-01…35`、`ID-01…06`、`SAVE-00…22/FOOTER`）、§4 C-04（`TIME/TIER`、`STG-*`、`BUD-*`、`MEM-*`、`RENDER-*`、`GATE-01…15`、`DEG-01…07`）、§5 引用语法、§6 `R0-DEC-01…21`。本册行内引用写 `〔R0:…〕`。
- `synthesis/blueprint/prototype-results.md`、`synthesis/blueprint/PERF_BUDGET.md` v1.1（数字来源：§2 实测 EV-P01–P35，其中 sim-core EV-P01–P16；旧 §3.3 九行表已 deprecated，预算口径以 R0 C-04 为准）
- `synthesis/blueprint/SHARED_CONTEXT.md`（§5–§8 旧裁决 + **§9 M-01…M-06**）、`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01/C-04、D-01…D-10、**§E I-01/I-02/I-03、§F F-01…F-12**）、`synthesis/TERMINOLOGY_GLOSSARY.md`
- 草案（只读）：`06-人类个体与家庭.md`（§7 个人史）、`07-劳动建造与物流.md`、`08-文明经济与政权.md`（§2/§4/§5/§6/§7/§8/§9/§10/§12）、`04-气候与生态.md`（§6 物种账本/§7 承载量）
- 附录：`synthesis/volumes/04-macro-civilization-economy-ecology-narrative.appendix.md`（RON/JSON 数据表样例、参数总表、验收矩阵、开放冲突明细、锚点全表）

### 13.3 引用项目 id（共 32 个）

**文明/政治**：`03-worlds`、`25-fantasy-map-generator`、`17-project-alice`、`33-zhulu-rebuild`、`32-worldbox-mcp`（第三方反射，中置信）、`01-ashfolk`、`16-veloren`、`13-widelands`、`27-neighborly`、`07-keeperrl`、`w03-keeperrl-wiki`、`02-gaia-maker`、`04-songs-of-foss`、`29-phos`、`36-df-structures`、`12-mindustry`、`28-cultivation-world-sim`、`09-goblin-camp`、`34-worldbox-multiplayer`、`w06-modloader-wiki`、`w01-gleba-itch`、`18-cataclysm-dda`、`26-worldengine`。
**经济**：`16-veloren`、`13-widelands`、`12-mindustry`、`09-goblin-camp`、`10-project-porcupine`、`11-porcupine-fork`、`08-dwarfcorp`、`19-citybound`、`06-rim-rs`。
**生态/演化**：`23-thrive`、`24-alien`、`05-stella-dei`、`22-sands-of-rust`、`21-sandspiel`、`20-powder-toy`、`37-procgen-links`（外部资料清单）。
**叙事/LLM**：`27-neighborly`、`28-cultivation-world-sim`、`29-phos`、`30-worldbox-llm`、`33-zhulu-rebuild`、`36-df-structures`、`35-dfhack`、`37-procgen-links`、`32-worldbox-mcp`。

### 13.4 关键证据锚点（精选 60 条；全表见附录 F）

> 核验口径：`源码回读` = 专题阶段已在 `repos/` 回读；`REPORT/DEEP_DIVE` = 来自已精读报告；`草案` = 草案原文。闭源/第三方观测（`32-worldbox-mcp`、`34-worldbox-multiplayer`）只写“观测”，不作权威规则。

| # | 锚点 | 内容 | 核验 |
|---|---|---|---|
| 1 | `草案:08-文明经济与政权.md:23-50` | 名册派生 `members`/`population` | 草案 |
| 2 | `草案:08-文明经济与政权.md:52-129` | 40 tick 经济周期、floor/target/ceiling、四过滤、饥荒状态机 | 草案 |
| 3 | `草案:08-文明经济与政权.md:168-198` | 文化四路径、`trade_diffusion` | 草案 |
| 4 | `草案:08-文明经济与政权.md:200-276` | 成立六条件、忠诚/密谋、继承键 | 草案 |
| 5 | `草案:08-文明经济与政权.md:278-291` | `opinions`/`OpinionDelta`/`Treaty` | 草案 |
| 6 | `草案:08-文明经济与政权.md:357-443` | 动员、接触战、占领/迁都/分裂 | 草案 |
| 7 | `草案:08-文明经济与政权.md:445-481` | 灭亡、`SurvivorFate`、`RealmArchive` | 草案 |
| 8 | `草案:08-文明经济与政权.md:483-523` | 181 桶距离场、双归属、局部重算、四图层 | 草案 |
| 9 | `草案:06-人类个体与家庭.md:383-448` | `Event`/`Belief`/`SeasonLabor`/`LifeArchive` | 草案 |
| 10 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31` | prominence 向量（仅参考） | 源码回读 |
| 11 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2476` | 自适应跨度、闭式人口 | 源码回读 |
| 12 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285` | 瞬态 toast、无持久历史（反例） | REPORT 回读 |
| 13 | `25-fantasy-map-generator:src/model/political/states-generator.ts:456-522` | 预算 Dijkstra 扩张 | REPORT/DEEP_DIVE |
| 14 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080,1215-1222` | 宗教三值扩张、`getPassageCost` | REPORT/DEEP_DIVE |
| 15 | `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196` | `Meaning.compose` 两步命名 | REPORT/DEEP_DIVE |
| 16 | `25-fantasy-map-generator:src/model/story/events.ts:248-258` | 事件账本单写入/二分/自愈 | REPORT/DEEP_DIVE |
| 17 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172` | 惯性 0.80/0.20、税收/忠诚管道 | 源码回读 |
| 18 | `33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:330-335` | 天命 0.90/0.10、六档 | 源码回读 |
| 19 | `33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214` | 编年史分级、25 年桶、软上限 600 | 源码回读 |
| 20 | `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71` | 战争分数/白和/求和意愿 | 源码回读 |
| 21 | `33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149` | 附庸防链式、随宗主参战 | 源码回读 |
| 22 | `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75` | 无嗣三结局权重 | 源码回读 |
| 23 | `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40` | FNV 稳定随机 | 源码回读 |
| 24 | `27-neighborly:src/neighborly/life_event.py:288-331` | LifeEvent 三件套、历史优先（顺序反例） | 源码精读 |
| 25 | `27-neighborly:src/neighborly/systems.py:782-835` | 月度阈值≥0.5 加权抽 1 | 源码精读 |
| 26 | `27-neighborly:src/neighborly/components/relationship.py:20-70` | 有向关系边 | 源码精读 |
| 27 | `27-neighborly:src/neighborly/effects/effects.py:180-249` | 可逆效果束 | 源码精读 |
| 28 | `28-cultivation-world-sim:src/classes/event_storage.py:91-150` | 事件/观察者四表 | 源码精读 |
| 29 | `28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58` | 1 跳亲密传播 90/70 | 源码精读 |
| 30 | `28-cultivation-world-sim:src/classes/event_renderer.py:10-42` | 观察者视角重写 | 源码精读 |
| 31 | `28-cultivation-world-sim:src/classes/event.py:14-45` | `is_major/is_story` 分离 | 源码精读 |
| 32 | `36-df-structures:df.history_event.xml:153-292` | 134 类多态历史事件 | 源码（XML） |
| 33 | `36-df-structures:df.history_collection.xml:28-40` | 事件集合（战争/战斗/演出） | 源码（XML） |
| 34 | `36-df-structures:df.region.xml:449-466` | `entity_population` 人口直方图 | 源码（XML） |
| 35 | `01-ashfolk:src/simulation/society/rivalry/relations.ts:20-45,59-73` | 立场滞回、指数回归 | 源码回读 |
| 36 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | 错峰 + 累计 dt | 源码回读 |
| 37 | `04-songs-of-foss:sote/game/entities/world.lua:137-148,412-415` | 经度错峰月结、月度弛豫 0.005 | 源码回读 |
| 38 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-113` | NPP/觅食/承载力 | 源码回读 |
| 39 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` | 42 群系有序表（后匹配覆盖） | 源码回读 |
| 40 | `17-project-alice:src/economy/price.hpp:13-51,59-88` | 价格反馈环、速度/平滑 | 源码回读 |
| 41 | `17-project-alice:src/economy/economy.cpp:1051-1070` | 预模拟（NDEBUG 730 步） | 源码回读 |
| 42 | `17-project-alice:src/economy/economy.cpp:4338-4367,5776-5787` | 期望/实际概率、价格与置信度更新 | 源码回读 |
| 43 | `17-project-alice:src/economy/economy_trade_routes.cpp:165-312` | 贸易路线调量 | 源码回读 |
| 44 | `16-veloren:world/src/site/economy/mod.rs:886-910,912-954` | Lange-Lerner、Coin、站间贸易 | 源码回读 |
| 45 | `16-veloren:world/src/lib.rs:169-171` | 运行期经济不 tick（反例） | 源码回读 |
| 46 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011` | `Consume` 效率取最小 | 源码回读 |
| 47 | `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260` | 最低库存派单 | 源码回读 |
| 48 | `10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23,102-140` | 120 s TTL 认领 | 源码回读 |
| 49 | `06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124` | 预留管理 | 源码回读 |
| 50 | `23-thrive:src/auto-evo/Miche.cs:213-309` | Miche 插入/相对分/剪枝 | 源码回读 |
| 51 | `23-thrive:src/auto-evo/simulation/MichePopulation.cs:399-447` | 叶能量→人口、`min_viable=5` | 源码回读 |
| 52 | `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117` | 定向突变 20 候选/递归 3 | 源码回读 |
| 53 | `23-thrive:src/auto-evo/AutoEvoRun.cs:53-89,336-379,673` | 后台步骤、ExternalEffect、非确定反例 | 源码回读 |
| 54 | `24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599` | 谱系阈值 0.25 | 源码回读 |
| 55 | `02-gaia-maker:src/planet/animal.rs:44-158` | 存量 + `evolve_from` 演化表 | 源码回读 |
| 56 | `01-ashfolk:src/simulation/nature/succession.ts:25-34,72,185-193` | 顶极哈希、72 天、访问预算 | 源码回读 |
| 57 | `28-cultivation-world-sim:src/utils/llm/client.py:281-293,444,473-496` | 网关/信号量/重试/test_mode | 源码回读 |
| 58 | `28-cultivation-world-sim:src/classes/core/avatar/action_mixin.py:74-124` | `commit_next_plan` 二次校验 | 源码回读 |
| 59 | `29-phos:backend/app/services/ai_service.py:622-701,847-921` | 解析层钳制、外交表演/裁判 | 源码回读 |
| 60 | `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96,220-262`、`LlmCommentStore.cs:25-44` | 异步队列 + 主线程落库 + 读档不翻变 | 源码回读 |
| 61 | `30-worldbox-llm:server.js:167-272,326-348,380-421` | 三级降级、双 system 隔离、`{state,raw,warnings}` | 源码回读 |
| 62 | `13-widelands:src/logic/replay.cc:53-268` | 回放 = 存档 + RNG + 命令日志 + 同步校验 | 源码回读 |
| 63 | `32-worldbox-mcp:docs/game-api-notes.md:15-183` | WorldBox 对象面（第三方观测，中置信） | 第三方反射 |

*（本册正文与附录合计引用不同锚点 60 余条、覆盖 32 个项目 id 与 5 个专题；附录 F 给出按主题分组的完整锚点表含 `reports/*/REPORT.md` 与 `DEEP_DIVE_*` 行号。*）


> 修订记录（2026-12-18，final-signoff 机械同步）：按 CONTRACTS-R0 v0.3.1 将 `Price` 统一为 `Price(i64)`（`C-03/TYPE-35`）、`EVO` 持久分区补 `Background/Periphery`、迁徙术语改“统计群体（单位）”、`F-06/F-07` 移出 `〔R0:…〕` 括号、版本引用统一 v0.3.1 / PB v1.1；补 `DetL1–3` 别名注。
