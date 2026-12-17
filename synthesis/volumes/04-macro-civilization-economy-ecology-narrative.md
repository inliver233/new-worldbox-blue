# 第 04 册：宏观模拟：文明、经济、生态演化与叙事

> 分册定位：把「个体/家庭 → 聚落 → 政权 → 世界史」这条宏观链路写成可开工的教材——文明与政治、T0→T3 分层经济、三层生态与 Auto-Evo-lite、有向关系与人生事件、append-only 编年史、自建 Story Sifting，以及 LLM 作为可选外挂的边界与契约。主要来源：专题 08/09/10/16/17（全文通读），相关专题 02/06/07，蓝图研究 `research-humans-labor-civ-economy.md`、`research-worldgen-climate-gridphysics.md`（生态/群系）、`research-weather-disaster-powers.md`（灾害反馈）、`research-multiplayer-mod-llm.md`（LLM 节）、`research-content-creature-rules.md`（生物/生态交互节），实测 `prototype-results.md` 与 `PERF_BUDGET.md`，草案 04/06/07/08 章（只读）。
>
> 一致性声明：本册全部结论与 `CONFLICT_ADJUDICATION.md` 的 A-01…A-03、B 组、C-01/C-04、D-01/D-02/D-03/D-05/D-06/D-07/D-08/D-09/D-10 及 `SHARED_CONTEXT.md` §5–§8 对齐；凡与草案 08 章冲突处只写“修订建议”，不改写其他文档；新冲突集中在 §10 与附录 E，供主进程裁决。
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

本册一句话结论：**文明层以“具名名册 + 派生聚合”为唯一事实，用 181 桶整数距离场划疆域、40/120/400 tick 周期推进、`OpinionDelta` 日志解释外交、append-only 事实流派生编年史；经济按 T0 库存池 → T1 聚落市场（16 商品 `GoodMap`、Q12 定点供需反馈价）→ T2 价差商队与 Coin → T3 税—国库—稳定度 分层落地，不做一般均衡；生态分三层（预设物种目录 + 可遗传表型变异 / 植被功能型 + NPP 慢层 / 仅离屏年度批处理的 Auto-Evo-lite）；社会叙事用“有向关系边 + 考虑式 LifeEvent 加权抽签 + 只追加事件账本 + 分层编年史 + 自建 Story Sifting（模式 DSL + salience + 模板/LLM 只读事件 ID）”；LLM 只是默认关闭、模板兜底、录制回放、不进 `world_hash` 的可选叙事外挂。**

沿用主进程裁决：D-05 经济 T0→T3（价格 `speed 0.02`/`smooth 0.0075`、置信度 `+1/365`、运行期必须 tick、Veloren 冻结经济只作开局预热；Alice `NDEBUG` 预模拟实为 release 730 步）；D-07 三层生态与 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生随机、群系“后者覆盖”；C-01/C-04 离屏人生事件补冷却/互斥/索引/`parent_event_id`、脚本/LLM 只提案不写状态；D-02 L1 同构建同平台逐字节一致；D-10 性能唯一来源 `PERF_BUDGET.md`（1024² 默认档 2000 具名 + 2 万有 ID 抽象乡民、单步 P95 4 ms、阶段 7 `cycles` 0.40 ms）。

首要动作（按依赖排序）：① 冻结 `PersonId/SettlementId/RealmId/EventId` 与四张核心表（`Market/RecipeDef`、`SpeciesPrototype/RegionEcology`、`RelEdge/EventRecord/ChronicleEntry`、`TaskSpec/ProposalEnvelope`）；② 落 SDD：`stock_policy.ron / recipe.ron / market.ron / species.ron / eco_events.ron / life_events.ron / story_patterns.ron / narrative_tasks.ron`；③ 先写政权闭环六测试、`opinion_is_explainable`、费用守恒与 `ledger closing == live`；④ 实现 40/120/400 tick 调度表与按 `RealmId` 错峰分帧；⑤ 经济先 T0+T1、生态先“PFT/NPP + 物种目录”、叙事先事件账本 + 模板 + 5 条 sifting 模式；⑥ LLM 外挂放到最后且默认关闭。

本册给出 8 条开放项（§10）：领土暖层 5 B/格未进 `PERF_BUDGET` 内存列、生态慢层与 Auto-Evo 后台预算未列线、LLM 存档段 21/22 与 12 章段表对齐、sifting 在线/离线时机、“抽象乡民”术语口径、饥荒/瘟疫跨章接口、文化对象 vs 个体事实、科技/时代范围。

---

## 1. 全局约束：分层、ID、周期、确定性与预算

### 1.1 常量与口径（全部来自主进程裁决，禁止本册另设）

| 常量 | 值 | 说明/来源 |
|---|---|---|
| 格距 / 逻辑刻率 | 1 格 = 4 m；10 tick/s（1×） | DR-05；倍速 = 每真实秒多跑整数刻，不乘 dt |
| 年 / 季 / 月 | 400 tick = 1 年；季 = 100 tick；日 = 240 tick | DR-05；`DAY_TICKS=240`（草案 06/08）；本册所有“年度/季度”以 400/100 tick 为准 |
| 十年 | 4000 tick | 编年史裁剪、断代巡检、文化快照（research-humans §4.9） |
| 世界规模三档 | 512² / 1024² / 2048²（压力档 2048²） | `PERF_BUDGET.md` §3.7；本册预算默认 1024² |
| 具名 / 抽象 | 512²：500/5,000；1024²：2,000/20,000；2048²：8,000/80,000；压力：20,000/200,000 | `PERF_BUDGET.md` §3.7；**口径见 §10 O-04-05**：“抽象乡民”是有稳定 ID 的 SoA 条目，但只参与聚合与抽样事件 |
| 单步 P95 / P99 | 512² ≤2/4 ms；1024² ≤4/8 ms；2048² ≤8/16 ms；压力 ≤12/24 ms（尽力） | `PERF_BUDGET.md` §3.7；1× 墙钟 100 ms/tick，4 ms 是“10× 稳定”的设计目标 |
| 阶段 7 `cycles` 预算 | 0.40 ms（1024² 默认档） | `PERF_BUDGET.md` §3.3；研究稿 §4.10 的 08 分配见 §1.6 |
| 商品数 | `GOOD_COUNT = 16`（首批 8–16，上限 24 与 Veloren 对齐） | 专题 09 P9；`16-veloren:world/src/site/economy/map_types.rs:25-120` |
| 市场数上限（默认档） | ≤200 聚落市场；`Market ≈ 1 KiB` → 0.2 MiB | 专题 09 P9/P10；压力档 2,000 聚落 ≈ 2 MiB |
| 物种 | 首批 40 种，目标 300–500，分三批；`SpeciesPrototype` 数据表 | 专题 02 R10、专题 10 共识 6；草案 04 §9 |
| 编年史软上限 | 600 条/政权、2,000 条全局；个人里程碑 ≤12、个人史上限 50 条 | 专题 08 P9、专题 16 P3；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:176-214` |
| 事件账本 | 只追加 `EventRecord`；热段 2 年、温段 20 年、冷段按年 | 专题 16 C16-15/P5 |
| 对照种子 | 135 / 136 / 3271（1024²）；生态/演化金种子另设 `gen0` 基线 | DR-05；仅复现命名，不作验收阈值 |
| 确定性等级 | L1 同构建×同平台×同种子×同命令 → 逐字节一致（首版硬门禁） | D-02；L2 跨平台、L3 全定点仅热点 |

### 1.2 宏观四层与 ID 总表

**总原则（C1）**：文明层的**事实主体**是“有稳定 ID 的具名个体/家庭”与“有稳定 ID 的聚落/政权/条约/事件”；人口、劳动力、库存汇总、文化/信仰多数、各类面板数字全部是**派生视图**，禁止另存一份可与名册漂移的缓存（`草案:08-文明经济与政权.md:23-50`；专题 08 C1）。本册新增的一切对象都只引用下列 ID，不靠名字/字符串做核心引用（`34-worldbox-multiplayer` 的 `string.GetHashCode()` 非稳定指纹教训、`33-zhulu-rebuild` 名字匹配补丁潜伏一年的教训，见专题 08 避坑 14）。

| 层 | 事实对象（唯一写入点） | 稳定 ID | 派生/只读视图 | 典型周期 |
|---|---|---|---|---|
| L0 个体/家庭（06 章） | `Person`、`Household`、`RelEdge`、`LifeArchive`、`BeliefStore` | `PersonId`、`HouseholdId`、`EdgeIdx` | 需求/心情、人口统计、聚落成员集合 | 感知 2–4 tick；家庭 8 tick；LifeEvent 100/400 tick |
| L1 聚落 | `Settlement`、`Storehouse`（custody）、`Market`、`RecipeState`、`BuildSite` | `SettlementId`、`BuildId`、`JobId` | `derived.members`、`derived.pop`、`derived.stock`、`SettlementPanel` | 库存/派单 16 tick；经济 40 tick；文化扩散 100 tick |
| L2 政权 | `Realm`、`Dynasty`、`Province`、`Treaty`、`War`、`Battle`、`Motion`、`Plot`、`Army`、`Religion` | `RealmId`、`DynastyId`、`ProvinceId`、`TreatyId`、`WarId`、`MotionId`、`FaithId` | 9 档外交显示、稳定度档位、覆盖层（文化/信仰/忠诚/战争）、`RealmPanel` | 议案生成/外交评估 120 tick；年度 400 tick（按 `RealmId % 16` 错相）；十年 4000 tick |
| L3 世界史/叙事 | `EventRecord`（事实流）、`ChronicleEntry`、`StoryThread`、`NarrativeRecord`、`ExternalInput` | `EventId`（`seq` 单调）、`ChronicleId`、`ThreadId`、`NarrativeId` | 编年史时间线、人物页、因果树、sifting 面板 | 事件时写入；sifting 季/按需；LLM 异步（不入 tick） |

> 术语提醒：§1.1 的“抽象乡民”在 `PERF_BUDGET.md` 中写作“统计群体/抽象人口”，在草案 08 中写作“2 万抽象乡民（有 ID 的 SoA 条目）”。本册统一写“**抽象乡民（有 ID、只聚合）**”，与 `Named` 具名个体区分；建议主进程在术语表登记（附录 E O-04-05）。

### 1.3 归属 crate 与依赖方向（与 D-03/D-09 对齐）

```text
wb_core   (ID、时间、RNG 派生、定点/整数工具、事件队列)
wb_world  (地形/区块/元素/领土暖层 TerritoryChunk；提供 cell 视图)
wb_path   (寻路、空间索引、流场、覆盖层烘焙)
wb_data   (原型库：stock_policy / recipe / species / biomes / life_events / story_patterns / narrative_tasks...)
wb_sim    (固定阶段管线)
  ├─ civ      Realm/Settlement/Dynasty/Treaty/War/Motion/Plot/Province/Religion + 疆域重算 + 命名
  ├─ econ     custody/StockPolicy/RecipeState/Market/TradeRoute/Treasury/TaxLedger
  ├─ eco      RegionEcology/SpeciesVariant/NicheTree/CapacityCache/ExternalEffect（Auto-Evo 后台 Job）
  ├─ social   RelEdge/SocialRule/LifeEvent 内核
  └─ history  EventRecord 账本/分层编年史/观察者投影
wb_api    (纯类型契约：FrameDelta/ViewSource/PowerOp/Receipt/RefuseReason/FxEvent/OverlayLayer/Fact/NarrativeRecord/ProposalEnvelope)
wb_narrative (可选 feature = narrative，默认关闭；只依赖 wb_core + wb_api，不依赖 wb_sim)
wb_save   (分段存档；不依赖 wb_sim 实现)
wb_app / wb_render / wb_script
```

- `wb_sim` 不依赖 `wb_narrative`；叙事只能经 `wb_api` 的 `NarrativeRecord/ProposalEnvelope` 与模拟交互（专题 17 行动项；`research-multiplayer-mod-llm.md` §4.3）。
- 所有“默认关闭”的能力（Auto-Evo 代际演化、LLM 叙事、宗教机构、省份、王朝模板）均为**配置开关 + 数据表空集**即可完全关闭，不改变已冻结的 `world_hash` 语义（关闭时不产生对应字段/段）。

### 1.4 周期、相位与错峰总表（本册唯一调度口径）

统一挂在 `wb_sim` 的固定阶段管线上：阶段 2 `environment`、阶段 4 `planning`、阶段 5 `adjudicate`、阶段 6 `commit`、阶段 7 `cycles`、阶段 8 `events`（D-03；`PERF_BUDGET.md` §3.3）。**慢系统只在周期点执行；错峰相位由稳定 ID 推导，绝不用运行时随机或相机决定（C-03/D-02）。**

| 周期（tick） | 系统 | 相位/错峰 | 预算（1024² 默认档） | 来源/说明 |
|---:|---|---|---|---|
| 1 | 移动/战斗/火/水/元素 CA；`Phase::Command` 收割叙事输入 | 活跃块 | 见第 02 册；叙事裁决 <0.02 ms | 草案 08 §2 截止点：阶段 6 结束前落仓的货计入本周期 |
| 8 | 家庭需求/情绪、LOD 切换 | `household_id % 8` | 并入 06 分配（0.55 ms） | research-humans §4.9 |
| 16 | 聚落库存/工单生成/派工采样 | `settlement_id % 16` | 并入 07/08 分配 | 草案 07；`09-goblin-camp` 1 Hz 派单的确定性化 |
| **40** | **经济周期**：口粮/补货/价格/出清/饥荒/救济/军队补给/外交衰减/接边贸易/议案复核；文化/技艺传播；战报轮次（20 tick） | `tick % 40 == 0`；按 `SettlementId/RealmId` 升序 | **0.40 ms**（阶段 7 总预算，细分见 §1.6） | 草案 08 §2；专题 08 C11；专题 09 共识 10 |
| **100** | 季：关系漂移/回归、LifeEvent 抽签（按 `person_id % 4` 错相到季内 4 个月）、文化扩散、忠诚趋势、植被演替/承载量缓存失效、sifting 增量 | `tick % 100 == 0` | 0.10 ms（关系 0.05 + LifeEvent 0.04 + sifting 0.01）`[推断]` | 专题 16 C16-10/P1；专题 02 §3.6 |
| **120** | 议案新建节流、外交评估、密谋推进、远征/殖民选址评估 | `tick % 120 == 0` | 0.05 ms（并入 40 tick 的议案 0.10 中） | 草案 08 §7；专题 08 P11 |
| **400** | 年：税收/国库/预算、继承/成年、稳定度（合法性）复核、科技结算、编年史年条、LOD 重评、Auto-Evo-lite 批次（可选） | `realm_id % 16` 错相入 16 个 tick 内；每帧 4 ms/8 国双停止（借 zhulu） | 0.30 ms × 摊帧；Auto-Evo 走后台 Job 不计 tick | 专题 08 M4/P11；`reports/33-zhulu-rebuild/REPORT.md:141-155` |
| **4000** | 十年：编年史裁剪、家系断代巡检、文化聚合快照、存档体检、物种灭绝墓碑归档 | 分帧队列（低峰） | <2 ms/十年（目标，`bench_chronicle_compact`） | 专题 08 P9；专题 16 P3 |
| 自适应（1–50 年） | 远区聚落只读摘要刷新（仅 2048² 压力档/离线预演） | 事件排程 | 不默认启用 | 借鉴 `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2300`（本作不做每格 `CellGroup`） |
| 后台（墙钟） | Auto-Evo-lite 单步 5–20 ms；LLM 网络 IO；LLM 录制/审计 | 独立线程/channel；`wb_sim` 只在 `Phase::Command` 收割 | 模拟线程不等待 | 专题 10 冲突 3；专题 17 共识 5 |

> **错峰不是跳帧**：错峰是相位错开；周期任务是“每 100 tick 必做一次”。若某 tick 因为预算被推迟，必须写 `deferred` 计数并在下一 tick 续跑，禁止静默丢弃（`PERF_BUDGET.md` §3.6）。`16-veloren` 的 `(seed+tick)%10` + 累计 dt 是“跳帧”范式，本作慢层不做跳帧；个体 AI 的 LOD 分频见第 03 册。

### 1.5 确定性约定：随机流、排序与可重放

- **派生随机统一签名**（专题 08 P10/研究稿 §5.4；D-07）：`stream(seed, SystemId, key, tick, salt) -> Rng`；无状态用法 `hash01(seed, purpose, ...)`。`SystemId` 至少登记：`LIFE, REL_DRIFT, REL_EDGE, MARKET, PRICE, ECON_JOB, CULTURE, FAITH, NAMING, CHRONICLE, DIPLOMACY, TERRITORY, ECO_SUCCESSION, ECO_NPP, AUTO_EVO, SIFT, NARRATIVE, RECIPE_PROD, TAX`。新增用途必须登记，否则 CI 拒绝（防“加一行随机调用改变后续全部结果”，`25-fantasy-map-generator` 全局 `Math.random` 赋值是反例）。
- **跨实体对称只掷一次骰**：`(a,b)` 的互动/贸易/传播用 `min(a,b)` 作键，保证 `a→b` 与 `b→a` 同一次接触只耗一个数（草案 08 §4；`27-neighborly` 原实现用有序遍历）。如需要方向差异，用 `(min,max,salt_dir)` 两个独立派生值但都从 `min` 派生，不依赖调用顺序。
- **排序与 tie-break**：所有 `sort_by_key` 以稳定 ID 收尾；禁止 `HashMap/HashSet` 迭代参与写入或随机；同一数值并列按 `PersonId/SettlementId/RealmId/VariantId/FaithId` 升序决胜（`草案:08-文明经济与政权.md:263-276,443`；`03-worlds` 并列受字典序影响是反例）。
- **事件顺序**：`EventRecord.seq` 在提交时单调分配，不受候选构造消耗；`parent_seq/cause_ids` 显式记录因果（专题 16 C16-05）。候选构造阶段不分配 ID。
- **确定性不变量（D-02 L1）**：同构建×同平台×同种子×同命令 → `world_hash` 逐字节一致；`world_hash` 范围 = 热层 12 列 + 暖层已分配块（`EcoDynamic`、`TerritoryChunk` 的 `settlement_owner`、`ElemChunk`）+ 实体表定点字段 + 核心经济/政治/生态表（`Market`、`RecipeState`、`SpeciesVariant`、`RegionEcology.stocks`）+ `EventLedger` 热段 + `WorldHeader`。**派生缓存**（`dist`、`CapacityCache`、`NicheTree` 缓存、`shadow`、索引）不入哈希；**叙事**（`NarrativeRecord`、`ExternalInput`）不入 `world_hash` 但进存档与整档校验（§7.5）。
- **禁入裁决层**：`f32` 进入价格/稳定度/人口/关系/库存阈值判定（这些字段一律整数或 Q12/Q16 定点；`f32` 仅可作展示/统计）。浮点替换原则沿用第 02 册表（查表/整数千分比 `chance`）。

### 1.6 性能预算：1024² 默认档的阶段 7 细分

`PERF_BUDGET.md` §3.3 给出 9 阶段总预算 4.00 ms；阶段 7 `cycles` 0.40 ms 是 08 章（文明/经济/社会）的主要落点，生态慢层与叙事增量也在此分摊。下表为**分配建议**（来自研究稿 §4.10 并补本册线项；标注 `[推断]`，需 `wb_headless` 校准后回填 `PERF_BUDGET.md`）：

| 子项 | 周期 | 预算（ms/tick 均摊） | 说明 |
|---|---|---:|---|
| 聚落 recompute（成员/库存/劳动力/住房派生） | 40 | 0.05 | 只读名册派生；`derived` 脏标记 |
| 市场采样与价格更新（≤200 市场 × 16 商品） | 40 | 0.05 | `bench_price_200x8` 目标 <0.08 ms/周期（即均摊 ≤0.002 ms/tick） |
| 补货规划 `plan_restock` + 分口粮 `distribute_food` + 饥荒状态机 | 40 | 0.08 | 草案 08 §2；聚落按 ID 升序 |
| 议案复核/生成 + 密谋 + 外交/战争评估 | 40/120 | 0.07 | ≤6 活跃议案、候选 ≤4/周期 |
| 文化/技艺/信仰传播（同住房/同工单/同设施小组） | 100（预算按 40 摊） | 0.05 | 抽对上限，防 O(k²) |
| 编年史写入/年条/索引增量 | 事件时/400 | 0.03 | 稀疏；十年裁剪走 4000 tick 分帧 |
| 关系漂移/回归 + LifeEvent 抽签 + sifting 增量（季） | 100 | 0.05 `[推断]` | 2,000 具名 + 2 万抽象：只对具名/精英；`bench_life_event_10k` 目标 <0.3 ms/tick 摊薄 |
| 生态慢层增量（植被再生/演替/采食衰减） | 10/100 | 0.10 `[推断]` | 大部分在阶段 2a `environment`，本册线项只计 `cycles` 内的承载力/存量联算 |
| 余量 | — | 0.02 | 超预算降级顺序见 §9.2 |
| **合计** | | **0.40** | 与 `PERF_BUDGET.md` §3.4 “经济/文明：cycles 0.40 ms”一致；若加生态线项需在 2a/7 间调平（O-04-02） |

**不占 tick 预算的三项**（必须显式登记墙钟/内存上限，否则会“看起来免费”）：Auto-Evo-lite 后台 Job（单步 5–20 ms、可取消、默认关闭；每代总预算目标 ≤2 s/区域，超时保存游标）、LLM 网络 IO（后台线程，不持世界锁）、存档/回放编码（读档峰值另计）。三档预算见 `PERF_BUDGET.md` §3.7：小档 512² ≤2 ms、大档 2048² ≤8 ms、压力档 ≤12 ms（尽力，允许 100× 降级并如实显示倍率）。

<!-- VOL04_CONTINUE -->
